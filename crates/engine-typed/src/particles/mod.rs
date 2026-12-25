//! The particles family (the update half's second group, stage 1): a particle system's update, from
//! its update controller down to the modifiers that move, age, turn, size, colour and bound the
//! particles. The systems sit in the actors' and the world's scene graphs: their controllers run in
//! the downward update pass (the typed controller walk calls the update controller directly), most of
//! them from the queued node updates main runs after the frame is shown. About 20 systems a frame in
//! the crowded Goodsprings street, a few hundred particles each (the profile of 2026-11-10).
//!
//! - [`system`]: `NiPSysUpdateCtlr::Update`, `NiParticleSystem::UpdateSystem` and `Do_UpdateSystem`,
//!   which runs each active modifier's `Update` (vtable +0x8c) with the time and the particle data;
//! - [`modifiers`]: the modifiers' `Update`s typed here (bomb, position, age and death with the data's
//!   particle removal, rotation, grow and fade, bound update, Bethesda's simple colour). Another
//!   modifier (gravity, a mesh or strip one, a mod's) goes through its vtable as before.
//! - [`emitter_ctlr`]: the emission's controllers: `NiPSysEmitterCtlr::Update` (how many particles were
//!   born since the last update, from the birth-rate and emitter-active interpolators) and
//!   `EmitParticles` with its interpolator getters, and the modifier on/off controller;
//! - [`emitters`]: `NiPSysEmitter::EmitParticles` (each new particle set up), the volume emitters' box,
//!   sphere and cylinder placement, `InitializeNewParticle` and the rotation modifier's `Initialize`;
//! - [`mesh_emitter`]: the mesh emitter's placement on a random face, edge or vertex of its geometries
//!   and the step into the system's space (the skinned emissions stay translated);
//! - [`data`]: the particle data's slots (`AddParticle`, `ResolveAddedParticles`, the particle removal,
//!   the change mark, a strip triangle's corners) and the getters the walks answer directly.
//!
//! The controller walks of the scene family's passes call this family's controllers directly
//! (`emitter_ctlr::update_known`).
//!
//! Stage 1: the objects stay in guest memory where the game made them. Each function stays registered
//! at its exe address; a call the exe makes through a vtable slot is a `typed_call!` when the slot holds
//! the typed function ([`crate::slot_target`]), and goes through the vtable otherwise.
//!
//! **Floats.** The systems update inside the scene graph's downward pass, so they run wherever the
//! scene family's pass runs (the main thread, and the AI threads for the actors' animated scenes): the
//! row is [`Threads::Both`]. The family's float maths is native (ADR-0014; [`crate::native::Real`]): each
//! function is written once and chosen once per call from the thread's control word: on the AI threads as
//! `f64` locals rounded at each float store (53 bits: the exe's own arithmetic, bit for bit); on main the
//! modifiers as plain `f32` (the exe's 24-bit precision there rounds every operation to a float) and the
//! emission ([`emitter_ctlr`], [`emitters`], [`mesh_emitter`]) through `main24::Main24`, engine-core's
//! x87 steps (each rounded at the control word's precision with the x87's wide exponent kept, so a step
//! that leaves the float's range gives the exe's value too). The position
//! modifier, every step of which is one operation on two floats stored as a float, is plain `f32` on every
//! thread: one operation rounds to the same float at either precision. Operations stay
//! in the exe's order; the square roots are `FSQRT`'s, not the CRT's; comparisons are NaN-aware as the
//! exe's flag tests; floats the exe only moves through the x87 are copied plain in the modifiers (only a
//! signalling NaN's payload could show the difference) and quiet in the emission. Float fields are declared as
//! their bits, as the code moves them.

use crate::culling::layout::{
    NiBound, NiBoundImage, NiGeometry, NiGeometryImage, NiPoint3, NiPoint3Image,
};
use crate::image;
use engine_core::ptr::{Inline, Ptr};
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::types::NiTArray;
use engine_core::{entry, AbiFn};

pub mod age_death;
pub mod air_field;
pub mod air_field_ctlrs;
pub mod array_emitter;
pub mod array_tags;
pub mod bomb_modifier;
pub mod bound_update;
pub mod box_emitter;
pub mod collider;
pub mod collider_base;
pub mod collider_manager;
pub mod color_modifier;
pub mod cylinder_emitter;
pub mod data;
pub mod drag_field;
pub mod drag_modifier;
pub mod emitter_base;
pub mod emitter_ctlr;
pub mod emitter_ctlr_data;
pub mod emitter_ctlr_ops;
pub mod emitter_float_ctlrs;
pub mod emitters;
pub mod factories;
pub mod field_and_rot_ctlrs;
pub mod field_modifier;
pub mod gravity_field;
pub mod gravity_modifier;
pub mod grow_fade;
mod main24;
pub mod manager;
pub mod mesh_data;
pub mod mesh_emitter;
pub mod mesh_emitter_ops;
pub mod mesh_system;
pub mod mesh_update;
pub mod modifier_active_ctlr;
pub mod modifier_base;
pub mod modifier_bool_ctlr;
pub mod modifier_ctlr;
pub mod modifier_float_ctlr;
pub mod modifiers;
pub mod motion;
pub mod objects;
pub mod particle_info;
pub mod particle_system;
pub mod planar_collider;
pub mod position_modifier;
pub mod psys_data;
pub mod radial_field;
pub mod reset_on_loop;
pub mod rotation;
mod shared;
pub mod spawn;
pub mod sphere_emitter;
pub mod strip_data;
pub mod strip_system;
pub mod system;
pub mod turbulence;
pub mod update_ctlr;
pub mod update_task;
pub mod volume_emitter;
pub mod vortex;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(20);

/// `NV_TYPED=particles`. Proved by its differential tests (each planted mutant caught) and the
/// byte-identical recorded street run in both presets (on against `NV_TYPED=particles:off,scene:off`,
/// the queued node updates being the scene family's), so on unless `NV_TYPED` says otherwise.
pub static PARTICLES: Family = Family {
    name: "particles",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

image! {
    /// `NiTimeController` (Xbox PDB), 0x34 bytes on PC as on the Xbox.
    pub struct NiTimeController / NiTimeControllerImage: 0x34 {
        0x00 vtable: u32,
        /// `NiRefObject::m_uiRefCount` (Xbox PDB).
        0x04 m_uiRefCount: u32,
        /// `m_uFlags` (Xbox PDB).
        0x08 m_uFlags: u16,
        0x0a padding_0a: u16,
        /// `m_fFrequency` (Xbox PDB), the float's bits; and so the times after it.
        0x0c m_fFrequency: u32,
        /// `m_fPhase` (Xbox PDB).
        0x10 m_fPhase: u32,
        /// `m_fLoKeyTime` (Xbox PDB).
        0x14 m_fLoKeyTime: u32,
        /// `m_fHiKeyTime` (Xbox PDB).
        0x18 m_fHiKeyTime: u32,
        /// `m_fStartTime` (Xbox PDB).
        0x1c m_fStartTime: u32,
        /// `m_fLastTime` (Xbox PDB).
        0x20 m_fLastTime: u32,
        /// `m_fWeightedLastTime` (Xbox PDB).
        0x24 m_fWeightedLastTime: u32,
        /// `m_fScaledTime` (Xbox PDB).
        0x28 m_fScaledTime: u32,
        /// `m_pkTarget` (Xbox PDB): the controlled `NiObjectNET`.
        0x2c m_pkTarget: u32,
        /// `m_spNext` (Xbox PDB): the next controller.
        0x30 m_spNext: u32,
    }

    /// `NiParticleSystem` (Xbox PDB), as far as its update reads it (0x110 bytes on PC).
    pub struct NiParticleSystem / NiParticleSystemImage: 0xdc {
        0x00 base: Inline<NiGeometry> = NiGeometryImage,
        0xc0 unknown_c0: u32,
        /// `m_bWorldSpace` (Xbox PDB).
        0xc4 m_bWorldSpace: u8,
        0xc5 padding_c5: [u8; 3],
        /// `m_kModifierList` (Xbox PDB): an `NiTPointerList`, its first item at +0 (each item: the
        /// next at +0, the modifier at +8).
        0xc8 m_kModifierList: [u32; 3],
        /// `m_fLastTime` (Xbox PDB), the float's bits.
        0xd4 m_fLastTime: u32,
        /// `m_bResetSystem` (Xbox PDB).
        0xd8 m_bResetSystem: u8,
        /// `m_bDynamicBounds` (Xbox PDB).
        0xd9 m_bDynamicBounds: u8,
        0xda padding_da: [u8; 2],
    }

    /// `NiPSysData` (Xbox PDB), 0x7c bytes: `NiGeometryData`'s fields to +0x40, then
    /// `NiParticlesData`'s, then its own.
    pub struct NiPSysData / NiPSysDataImage: 0x7c {
        0x00 vtable: u32,
        0x04 m_uiRefCount: u32,
        /// `NiGeometryData::m_usVertices` (Xbox PDB): the particle capacity.
        0x08 m_usVertices: u16,
        0x0a unknown_0a: u16,
        0x0c unknown_0c: u32,
        /// `NiGeometryData::m_kBound` (Xbox PDB): the model-space bound.
        0x10 m_kBound: Inline<NiBound> = NiBoundImage,
        /// `NiGeometryData::m_pkVertex` (Xbox PDB): the particles' positions (`NiPoint3`s).
        0x20 m_pkVertex: u32,
        /// `NiGeometryData::m_pkNormal` (Xbox PDB).
        0x24 m_pkNormal: u32,
        /// `NiGeometryData::m_pkColor` (Xbox PDB): `NiColorA`s, 16 bytes each.
        0x28 m_pkColor: u32,
        0x2c unknown_2c: [u32; 8],
        /// `NiParticlesData::m_pfRadii` (Xbox PDB).
        0x4c m_pfRadii: u32,
        /// `NiParticlesData::m_usActive` (Xbox PDB): the live particles.
        0x50 m_usActive: u16,
        0x52 unknown_52: u16,
        /// `NiParticlesData::m_pfSizes` (Xbox PDB).
        0x54 m_pfSizes: u32,
        /// `NiParticlesData::m_pkRotations` (Xbox PDB).
        0x58 m_pkRotations: u32,
        /// `NiParticlesData::m_pfRotationAngles` (Xbox PDB).
        0x5c m_pfRotationAngles: u32,
        /// `NiParticlesData::m_pkRotationAxes` (Xbox PDB).
        0x60 m_pkRotationAxes: u32,
        /// `NiParticlesData::m_pucTextureIndices` (Xbox PDB).
        0x64 m_pucTextureIndices: u32,
        /// `NiParticlesData::m_pkSubTextureOffsets` (Xbox PDB).
        0x68 m_pkSubTextureOffsets: u32,
        /// `NiParticlesData::m_ucSubTextureOffsetCount` (Xbox PDB).
        0x6c m_ucSubTextureOffsetCount: u8,
        0x6d padding_6d: [u8; 3],
        /// `m_pkParticleInfo` (Xbox PDB): an [`NiParticleInfo`] per particle.
        0x70 m_pkParticleInfo: u32,
        /// `m_pfRotationSpeeds` (Xbox PDB).
        0x74 m_pfRotationSpeeds: u32,
        /// `m_usNumAddedParticles` (Xbox PDB).
        0x78 m_usNumAddedParticles: u16,
        /// `m_usAddedParticlesBase` (Xbox PDB).
        0x7a m_usAddedParticlesBase: u16,
    }

    /// `NiParticleInfo` (Xbox PDB), 0x1c bytes, one per particle; floats as their bits.
    pub struct NiParticleInfo / NiParticleInfoImage: 0x1c {
        /// `m_kVelocity` (Xbox PDB).
        0x00 m_kVelocity: [u32; 3],
        /// `m_fAge` (Xbox PDB).
        0x0c m_fAge: u32,
        /// `m_fLifeSpan` (Xbox PDB).
        0x10 m_fLifeSpan: u32,
        /// `m_fLastUpdate` (Xbox PDB).
        0x14 m_fLastUpdate: u32,
        /// `m_usGeneration` (Xbox PDB).
        0x18 m_usGeneration: u16,
        /// `m_usCode` (Xbox PDB).
        0x1a m_usCode: u16,
    }

    /// `NiPSysModifier` (Xbox PDB), 0x18 bytes.
    pub struct NiPSysModifier / NiPSysModifierImage: 0x18 {
        0x00 vtable: u32,
        0x04 m_uiRefCount: u32,
        /// `m_kName` (Xbox PDB): an `NiFixedString` handle.
        0x08 m_kName: u32,
        /// `m_uiOrder` (Xbox PDB).
        0x0c m_uiOrder: u32,
        /// `m_pkTarget` (Xbox PDB): the `NiParticleSystem`.
        0x10 m_pkTarget: u32,
        /// `m_bActive` (Xbox PDB).
        0x14 m_bActive: u8,
        0x15 padding_15: [u8; 3],
    }

    /// `NiPSysBombModifier` (Xbox PDB), 0x38 bytes.
    pub struct NiPSysBombModifier / NiPSysBombModifierImage: 0x38 {
        0x00 base: Inline<NiPSysModifier> = NiPSysModifierImage,
        /// `m_pkBombObj` (Xbox PDB): an `NiAVObject`.
        0x18 m_pkBombObj: u32,
        /// `m_kBombAxis` (Xbox PDB).
        0x1c m_kBombAxis: Inline<NiPoint3> = NiPoint3Image,
        /// `m_fDecay` (Xbox PDB).
        0x28 m_fDecay: u32,
        /// `m_fDeltaV` (Xbox PDB).
        0x2c m_fDeltaV: u32,
        /// `m_eDecayType` (Xbox PDB): 0 none, 1 linear, 2 exponential.
        0x30 m_eDecayType: u32,
        /// `m_eSymmType` (Xbox PDB): 0 spherical, 1 cylindrical, 2 planar.
        0x34 m_eSymmType: u32,
    }

    /// `NiPSysAgeDeathModifier` (Xbox PDB), 0x20 bytes.
    pub struct NiPSysAgeDeathModifier / NiPSysAgeDeathModifierImage: 0x20 {
        0x00 base: Inline<NiPSysModifier> = NiPSysModifierImage,
        /// `m_bSpawnOnDeath` (Xbox PDB).
        0x18 m_bSpawnOnDeath: u8,
        0x19 padding_19: [u8; 3],
        /// `m_pkSpawnModifier` (Xbox PDB).
        0x1c m_pkSpawnModifier: u32,
    }

    /// `NiPSysGrowFadeModifier` (Xbox PDB), 0x2c bytes.
    pub struct NiPSysGrowFadeModifier / NiPSysGrowFadeModifierImage: 0x2c {
        0x00 base: Inline<NiPSysModifier> = NiPSysModifierImage,
        /// `m_fGrowTime` (Xbox PDB).
        0x18 m_fGrowTime: u32,
        /// `m_usGrowGeneration` (Xbox PDB).
        0x1c m_usGrowGeneration: u16,
        0x1e padding_1e: u16,
        /// `m_fFadeTime` (Xbox PDB).
        0x20 m_fFadeTime: u32,
        /// `m_usFadeGeneration` (Xbox PDB).
        0x24 m_usFadeGeneration: u16,
        0x26 padding_26: u16,
        /// `m_fBaseScale` (Xbox PDB).
        0x28 m_fBaseScale: u32,
    }

    /// `NiPSysBoundUpdateModifier` (Xbox PDB), 0x20 bytes.
    pub struct NiPSysBoundUpdateModifier / NiPSysBoundUpdateModifierImage: 0x20 {
        0x00 base: Inline<NiPSysModifier> = NiPSysModifierImage,
        /// `m_sUpdateSkip` (Xbox PDB).
        0x18 m_sUpdateSkip: i16,
        /// `m_usUpdateCount` (Xbox PDB).
        0x1a m_usUpdateCount: u16,
        /// `m_pkSkipBounds` (Xbox PDB): an `NiBound` per skip step.
        0x1c m_pkSkipBounds: u32,
    }

    /// `BSPSysSimpleColorModifier` (Xbox PDB), 0x60 bytes: three colours (`NiColorA`) and the age
    /// fractions where they start and end.
    pub struct BSPSysSimpleColorModifier / BSPSysSimpleColorModifierImage: 0x60 {
        0x00 base: Inline<NiPSysModifier> = NiPSysModifierImage,
        /// The three colours, red, green, blue and alpha each.
        0x18 colors: [u32; 12],
        /// The fade-in and fade-out fractions.
        0x48 fade_in: u32,
        0x4c fade_out: u32,
        /// Where colour 1 ends, colour 2 starts and ends, colour 3 starts.
        0x50 color1_end: u32,
        0x54 color2_start: u32,
        0x58 color2_end: u32,
        0x5c color3_start: u32,
    }
}

/// The family's functions, by exe address.
#[rustfmt::skip]
pub mod bsmasterparticlesystem;
pub mod bspsysmultitargetemitterctlr;
pub mod bspsyssimplecolormodifier;
pub mod bspsysstripupdatemodifier;

fn funcs() -> Vec<(u32, AbiFn)> {
    let mut functions = vec![
        entry!(0x00c4_65a0, motion::wind_construct(Ptr) -> Ptr),
        entry!(0x00c4_65e0, motion::wind_update(Ptr, f32, Ptr<NiPSysData>)),
        entry!(0x00c4_6670, motion::wind_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c4_6700, motion::wind_copy(Ptr, Ptr, Ptr)),
        entry!(0x00c4_6740, motion::wind_create() -> Ptr),
        entry!(0x00c4_67c0, motion::wind_load(Ptr, Ptr)),
        entry!(0x00c4_67f0, motion::wind_link(Ptr, Ptr)),
        entry!(0x00c4_6810, motion::wind_register(Ptr, Ptr) -> u8),
        entry!(0x00c4_6830, motion::wind_save(Ptr, Ptr)),
        entry!(0x00c4_6860, motion::wind_equal(Ptr, Ptr) -> bool),
        entry!(0x00c4_68c0, motion::set_wind(f32, f32)),
        entry!(0x00c4_6930, motion::wind_delete(Ptr, u32) -> Ptr),
        entry!(0x00c6_3330, motion::parent_construct(Ptr) -> Ptr),
        entry!(
            0x00c6_34b0,
            motion::parent_initialize(Ptr, Ptr<NiPSysData>, u16)
        ),
        entry!(
            0x00c6_3520,
            motion::parent_update(Ptr, f32, Ptr<NiPSysData>)
        ),
        entry!(0x00c6_3780, motion::parent_reset(Ptr)),
        entry!(0x00c6_37b0, motion::parent_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c6_3840, motion::parent_copy(Ptr, Ptr, Ptr)),
        entry!(0x00c6_3880, motion::parent_create() -> Ptr),
        entry!(0x00c6_3900, motion::parent_load(Ptr, Ptr)),
        entry!(0x00c6_3930, motion::parent_link(Ptr, Ptr)),
        entry!(0x00c6_3950, motion::parent_register(Ptr, Ptr) -> u8),
        entry!(0x00c6_3970, motion::parent_save(Ptr, Ptr)),
        entry!(0x00c6_39a0, motion::parent_equal(Ptr, Ptr) -> bool),
        entry!(0x00c6_3a00, motion::parent_viewer(Ptr, Ptr)),
        entry!(0x00c6_3a70, motion::parent_delete(Ptr, u32) -> Ptr),
        entry!(0x00c5_03d0, manager::construct(Ptr) -> Ptr),
        entry!(0x00c5_04e0, manager::destruct(Ptr)),
        entry!(0x00c5_05c0, manager::add_emitter(Ptr, u32, Ptr)),
        entry!(0x00c5_0610, manager::update(Ptr, u32)),
        entry!(0x00c5_0930, manager::reset(Ptr)),
        entry!(0x00c5_09a0, manager::remove(Ptr, u32)),
        entry!(0x00c5_09f0, manager::attach(Ptr, Ptr, u32)),
        entry!(0x00c5_0b80, manager::detach(Ptr, Ptr)),
        entry!(0x00c5_0c30, manager::detach_into(Ptr, Ptr, Ptr)),
        entry!(0x00c5_0d20, manager::detach_at(Ptr, u32)),
        entry!(0x00c5_0dd0, manager::detach_at_into(Ptr, u32, Ptr) -> u32),
        entry!(0x00c5_0df0, manager::set_at(Ptr, u32, Ptr)),
        entry!(0x00c5_0ea0, manager::set_at_into(Ptr, u32, Ptr, Ptr) -> u32),
        entry!(0x00c5_0f30, manager::lookup(Ptr, u32) -> u32),
        entry!(0x00c5_0f90, manager::check_emitter(Ptr, u32) -> bool),
        entry!(0x00c5_11f0, manager::check_master(Ptr) -> bool),
        entry!(0x00c5_1250, manager::link_emitter(Ptr, u32) -> bool),
        entry!(0x00c5_13f0, manager::make_master(Ptr) -> u32),
        entry!(0x00c5_14c0, manager::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c5_1550, manager::copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00c5_1570, manager::viewer(Ptr, Ptr)),
        entry!(0x00c5_15d0, manager::delete_task(Ptr, u32) -> u32),
        entry!(0x00c5_1640, manager::construct_task(Ptr) -> Ptr),
        entry!(0x00c5_16a0, manager::process_task(Ptr)),
        entry!(0x00c5_1700, manager::remove_child(Ptr, u32)),
        entry!(0x00c6_12b0, array_tags::construct(Ptr) -> Ptr),
        entry!(0x00c6_1330, array_tags::construct_with_values(Ptr, u32, u32) -> Ptr),
        entry!(0x00c6_13a0, array_tags::destruct(Ptr)),
        entry!(0x00c6_1430, array_tags::copy_weights(Ptr, Ptr, Ptr)),
        entry!(0x00c6_1470, array_tags::link(Ptr, Ptr)),
        entry!(0x00c6_1490, array_tags::register(Ptr, Ptr) -> bool),
        entry!(0x00c6_14c0, array_tags::save(Ptr, Ptr)),
        entry!(0x00c6_14e0, array_tags::equal(Ptr, Ptr) -> u8),
        entry!(0x00c6_1510, array_tags::create_weights() -> u32),
        entry!(0x00c6_1610, array_tags::name_weights(Ptr)),
        entry!(0x00c6_1630, array_tags::find_weights(Ptr) -> Ptr),
        entry!(0x00c6_16c0, array_tags::init_weights()),
        entry!(0x00c6_1760, array_tags::release_weights()),
        entry!(0x00c6_1830, array_tags::copy_point_marker(Ptr, Ptr, u32)),
        entry!(0x00c6_1850, array_tags::create_point_marker() -> Ptr),
        entry!(0x00c6_18f0, array_tags::init_points()),
        entry!(0x00c6_1990, array_tags::release_points()),
        entry!(0x00c6_1a10, array_emitter::construct_with_settings(Ptr, u32, u32, u32, f32, f32, f32, f32, f32, f32, u32, u32, u32, u32, f32, f32, f32, f32) -> Ptr),
        entry!(0x00c6_1b10, array_emitter::construct(Ptr) -> Ptr),
        entry!(
            0x00c6_1ba0,
            array_emitter::compute_volume_initial_position_and_velocity(Ptr, u32, u32, u32)
        ),
        entry!(0x00c6_1bc0, array_emitter::create_clone(Ptr, u32) -> Ptr),
        entry!(0x00c6_1c50, array_emitter::copy_members(Ptr, Ptr, u32)),
        entry!(0x00c6_1cc0, array_emitter::process_clone(Ptr, u32)),
        entry!(0x00c6_1e70, array_emitter::create() -> Ptr),
        entry!(0x00c6_1ef0, array_emitter::load_binary(Ptr, Ptr)),
        entry!(0x00c6_1f30, array_emitter::post_link_object(Ptr, Ptr)),
        entry!(0x00c6_1fc0, array_emitter::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c6_2090, array_emitter::get_viewer_string(Ptr, u32, u32) -> u32),
        entry!(0x00c6_2140, array_emitter::setup_array(Ptr)),
        entry!(0x00c6_2200, array_emitter::set_object_pointers(Ptr, u32)),
        entry!(0x00c6_2390, array_emitter::get_a_point(Ptr, u32, u32)),
        entry!(0x00c6_2470, array_emitter::object_point(Ptr, u32, u32, u32)),
        entry!(0x00c6_25f0, array_emitter::vertex_point(Ptr, u32, u32, u32)),
        entry!(0x00c6_27e0, array_emitter::set_emitter_obj(Ptr, u32)),
        entry!(0x00c6_2800, array_emitter::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c6_2890, array_emitter::destroy_array(Ptr<NiTArray>)),
        entry!(
            0x00c6_28c0,
            array_emitter::resize_objects(Ptr<NiTArray>, u32)
        ),
        entry!(0x00c6_2b90, array_emitter::set_at(Ptr<NiTArray>, u32, u32)),
        entry!(
            0x00c6_2cc0,
            array_emitter::append(Ptr<NiTArray>, u32) -> u32
        ),
        entry!(
            0x00c6_2d10,
            array_emitter::remove_at(Ptr<NiTArray>, u32, u32) -> u32
        ),
        entry!(
            0x00c6_2f40,
            array_emitter::ni_t_array_remove_all(Ptr<NiTArray>)
        ),
        entry!(0x00c6_3030, array_emitter::compact(Ptr<NiTArray>)),
        entry!(
            0x00c6_3210,
            array_emitter::ni_t_primitive_array_scalar_deleting_destructor(
                Ptr<NiTArray>,
                u32,
            )
                -> Ptr<NiTArray>
        ),
        entry!(
            0x00c6_3260,
            array_emitter::init_array(Ptr<NiTArray>, u16, u16) -> Ptr<NiTArray>
        ),
        entry!(0x00c6_32f0, array_emitter::delete_extra(Ptr, u32) -> Ptr),
        entry!(0x00c6_32e0, array_emitter::extra_rtti(Ptr) -> u32),
        entry!(0x00c6_3320, array_emitter::emitter_rtti(Ptr) -> u32),
        entry!(0x00c6_1f10, array_emitter::link_object(Ptr, Ptr)),
        entry!(0x00c6_1f60, array_emitter::register_streamables(Ptr, Ptr) -> u8),
        entry!(0x00c6_1f80, array_emitter::save_binary(Ptr, Ptr)),
        entry!(0x00c6_1fa0, array_emitter::is_equal(Ptr, Ptr) -> u8),
        entry!(0x00c2_71c0, system::update_ctlr(Ptr<NiTimeController>, Ptr)),
        entry!(
            0x00c1_ae40,
            system::update_system(Ptr<NiParticleSystem>, f32)
        ),
        entry!(
            0x00c1_b260,
            system::do_update_system(Ptr<NiParticleSystem>, f32)
        ),
        entry!(
            0x00c2_e670,
            modifiers::bomb(Ptr<NiPSysBombModifier>, f32, Ptr<NiPSysData>)
        ),
        entry!(0x00c2_8bc0, modifiers::position(Ptr, f32, Ptr<NiPSysData>)),
        entry!(
            0x00c2_f010,
            modifiers::age_death(Ptr<NiPSysAgeDeathModifier>, f32, Ptr<NiPSysData>)
        ),
        entry!(
            0x00c2_4cc0,
            modifiers::remove_particle(Ptr<NiPSysData>, u32)
        ),
        entry!(0x00c2_06b0, modifiers::rotation(Ptr, f32, Ptr<NiPSysData>)),
        entry!(
            0x00c2_a390,
            modifiers::grow_fade(Ptr<NiPSysGrowFadeModifier>, f32, Ptr<NiPSysData>)
        ),
        entry!(
            0x00c2_df20,
            modifiers::bound_update(Ptr<NiPSysBoundUpdateModifier>, f32, Ptr<NiPSysData>)
        ),
        entry!(
            0x00c2_d720,
            modifiers::set_update_skip(Ptr<NiPSysBoundUpdateModifier>, u32)
        ),
        entry!(
            0x00c6_02e0,
            modifiers::simple_color(Ptr<BSPSysSimpleColorModifier>, u32, Ptr<NiPSysData>)
        ),
        entry!(
            0x00c1_c630,
            emitter_ctlr::update(Ptr<NiTimeController>, Ptr)
        ),
        entry!(
            0x00c1_c3c0,
            emitter_ctlr::emit(Ptr, f32, f32, f32, f32, f32, f32)
        ),
        entry!(0x00c1_bf90, emitter_ctlr::emitter_active_interpolator(Ptr) -> Ptr),
        entry!(0x00c1_bb90, emitter_ctlr::blend_item_time(Ptr, u8) -> f32),
        entry!(0x0063_9b60, emitter_ctlr::birth_rate_interpolator(Ptr) -> u32),
        entry!(0x00c1_c2f0, emitter_ctlr::emitter_ctlr_rtti(Ptr) -> Ptr),
        entry!(0x00c2_9d40, emitter_ctlr::active_ctlr_rtti() -> u32),
        entry!(
            0x00c3_2cb0,
            emitter_ctlr::bool_ctlr_update(Ptr<NiTimeController>, Ptr)
        ),
        entry!(0x00c2_9d60, emitter_ctlr::set_target_bool(Ptr, u32)),
        entry!(0x00c2_20c0, emitters::emit_particles(Ptr, f32, u32, Ptr)),
        entry!(0x00c1_aee0, emitters::initialize_new_particle(Ptr, u32)),
        entry!(
            0x00c2_07a0,
            emitters::rotation_initialize(Ptr, Ptr<NiPSysData>, u32)
        ),
        entry!(
            0x00c3_1cf0,
            emitters::volume_position_velocity(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00c2_01d0,
            emitters::box_position_velocity(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00c1_fe20,
            emitters::sphere_position_velocity(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00c1_fa50,
            emitters::cylinder_position_velocity(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00c1_f5f0, mesh_emitter::position_velocity(Ptr, Ptr, Ptr)),
        entry!(0x00c1_eb20, mesh_emitter::face_emit(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00c1_d9e0, mesh_emitter::vertex_emit(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00c1_dae0, mesh_emitter::edge_emit(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00c1_cf50, mesh_emitter::into_system(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00c1_ced0, mesh_emitter::fast_sqrt(f32) -> f32),
        entry!(0x00c1_d170, mesh_emitter::skinned_refresh(Ptr, Ptr) -> bool),
        entry!(0x00c2_4ea0, data::add_particle(Ptr<NiPSysData>) -> u16),
        entry!(0x00c2_4d20, data::resolve_added(Ptr<NiPSysData>)),
        entry!(0x00c2_4e90, data::data_rtti() -> Ptr),
        entry!(
            0x00a9_64c0,
            data::particles_remove_particle(Ptr<NiPSysData>, u32)
        ),
        entry!(0x00a6_7090, data::mark_as_changed(Ptr, u32)),
        entry!(
            0x00a7_5e40,
            data::strips_triangle_indices(Ptr, u32, Ptr, Ptr, Ptr)
        ),
        entry!(0x00ee_8990, data::answer_false(Ptr) -> bool),
        entry!(0x00c2_8410, reset_on_loop::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_8430, reset_on_loop::create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c2_8490,
            reset_on_loop::update(Ptr<NiTimeController>, Ptr)
        ),
        entry!(
            0x00c2_84f0,
            reset_on_loop::target_is_required_type(Ptr<NiTimeController>) -> bool
        ),
        entry!(0x00c2_8520, reset_on_loop::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c28400, reset_on_loop::get_rtti() -> u32),
        entry!(0x00a2_f8b0, reset_on_loop::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00c2_7120, reset_on_loop::save_binary(Ptr, Ptr)),
        entry!(0x00c2_83e0, reset_on_loop::load_binary(Ptr, Ptr)),
        entry!(0x00c2_83f0, reset_on_loop::is_equal(Ptr, Ptr) -> bool),
        // update_ctlr.rs
        entry!(0x00c27130, update_ctlr::get_rtti() -> u32),
        entry!(0x00c27140, update_ctlr::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_7160, update_ctlr::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_7290, update_ctlr::set_target(Ptr, Ptr)),
        entry!(0x00c2_7300, update_ctlr::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c2_70f0, update_ctlr::factory() -> Ptr),
        // update_task.rs
        entry!(0x00c25870, update_task::get_rtti() -> u32),
        entry!(0x00c2_5880, update_task::destructor(Ptr)),
        entry!(0x00c2_58e0, update_task::set_system_and_time(Ptr, Ptr, u32)),
        entry!(0x00c2_5930, update_task::do_task(Ptr)),
        entry!(0x00c2_5990, update_task::array_new(u32) -> u32),
        entry!(0x00c2_59f0, update_task::vector_deleting_destructor(Ptr, u32) -> u32),
        entry!(0x00c2_5ac0, update_task::pool_cleanup()),
        entry!(0x00c2_5b30, update_task::pool_refill(Ptr, u32)),
        entry!(0x00c2_5be0, update_task::clear(Ptr) -> bool),
        entry!(0x00c2_5820, update_task::strip_particle_system() -> Ptr),
        entry!(0x00c2_5850, update_task::update_task_constructor(Ptr) -> Ptr),
        entry!(0x00c2_5c40, update_task::take_from_pool() -> u32),
        entry!(0x00c2_5ca0, update_task::strip_psys_data() -> Ptr),
        // objects.rs
        entry!(0x00c2_1910, objects::update_wrapper(Ptr, Ptr, u32)),
        entry!(0x00c2_1f00, objects::emitter_constructor(Ptr) -> Ptr),
        entry!(0x00c2_1f60, objects::emitter_copy_members(Ptr, Ptr, Ptr)),
        entry!(
            0x00c2_4c90,
            objects::psys_data_constructor(Ptr<NiPSysData>) -> Ptr<NiPSysData>
        ),
        // volume_emitter.rs
        entry!(0x00c3_1c70, volume_emitter::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c31bc0, volume_emitter::get_rtti() -> u32),
        entry!(0x00c3_1b20, volume_emitter::load_binary(Ptr, Ptr)),
        entry!(0x00c3_1b40, volume_emitter::link_object(Ptr, Ptr)),
        entry!(0x00c3_1c90, volume_emitter::process_clone(Ptr, Ptr)),
        entry!(0x00c3_1b60, volume_emitter::save_binary(Ptr, Ptr)),
        entry!(0x00c3_1b80, volume_emitter::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c3_1bd0, volume_emitter::constructor(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00c3_1db0, volume_emitter::get_viewer_strings(Ptr, Ptr)),
        // sphere_emitter.rs
        entry!(0x00c20020, sphere_emitter::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c1fe10, sphere_emitter::get_rtti() -> u32),
        entry!(0x00c1_ffa0, sphere_emitter::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c1_fff0, sphere_emitter::factory() -> Ptr),
        entry!(0x00c2_0040, sphere_emitter::load_binary(Ptr, Ptr)),
        entry!(0x00c1_fde0, sphere_emitter::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_0080, sphere_emitter::save_binary(Ptr, Ptr)),
        entry!(0x00c2_00c0, sphere_emitter::get_viewer_strings(Ptr, Ptr)),
        // rotation.rs
        entry!(0x00c206a0, rotation::get_rtti() -> u32),
        entry!(0x00c2_05e0, rotation::copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00c2_0640, rotation::factory() -> Ptr),
        entry!(0x00c2_0980, rotation::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_0a00, rotation::post_link_object(Ptr, Ptr)),
        entry!(0x00c2_0a60, rotation::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_0ae0, rotation::load_binary(Ptr, Ptr)),
        entry!(0x00c2_0c00, rotation::save_binary(Ptr, Ptr)),
        entry!(0x00c2_0d00, rotation::get_viewer_strings(Ptr, Ptr)),
        // spawn.rs
        entry!(0x00c23ce0, spawn::get_rtti() -> u32),
        entry!(0x00c2_3b20, spawn::factory() -> Ptr),
        entry!(0x00c2_3b70, spawn::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_3c00, spawn::matrix3_add(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00c2_3c70, spawn::matrix3_subtract(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00c2_3d10, spawn::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_3db0, spawn::spawn_particles(Ptr, u32, u32, u32, Ptr)),
        entry!(0x00c2_3ee0, spawn::spawn_particle(Ptr, u32, u32, u32, Ptr)),
        entry!(0x00c2_47f0, spawn::load_binary(Ptr, Ptr)),
        entry!(0x00c2_4920, spawn::save_binary(Ptr, Ptr)),
        entry!(0x00c2_4a50, spawn::get_viewer_strings(Ptr, Ptr)),
        // turbulence.rs
        entry!(0x00c2_6920, turbulence::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c273c0, turbulence::get_rtti() -> u32),
        entry!(0x00c2_7390, turbulence::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_73d0, turbulence::update_no_field(Ptr, u32, Ptr)),
        entry!(0x00c2_74c0, turbulence::upate_no_attenuation(Ptr, u32, Ptr)),
        entry!(0x00c2_7670, turbulence::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_7700, turbulence::load_binary(Ptr, Ptr)),
        entry!(0x00c2_77b0, turbulence::update(Ptr, u32, Ptr)),
        entry!(0x00c2_7a30, turbulence::get_viewer_strings(Ptr, Ptr)),
        // vortex.rs
        entry!(0x00c26810, vortex::get_rtti() -> u32),
        entry!(0x00c2_6790, vortex::factory() -> Ptr),
        entry!(0x00c2_67d0, vortex::load_binary(Ptr, Ptr)),
        entry!(0x00c2_6820, vortex::vortex_direction(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00c2_6940, vortex::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_69b0, vortex::update_with_max_distance(Ptr, u32, Ptr)),
        entry!(0x00c2_6c00, vortex::update_no_attenuation(Ptr, u32, Ptr)),
        entry!(0x00c2_6de0, vortex::update(Ptr, u32, Ptr)),
        entry!(0x00c2_7060, vortex::get_viewer_strings(Ptr, Ptr)),
        // collider.rs
        entry!(0x00c281f0, collider::get_rtti() -> u32),
        entry!(0x00c2_7ae0, collider::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_7b40, collider::resolve(Ptr, u32, Ptr, Ptr, u32) -> u32),
        entry!(0x00c2_7e20, collider::update(Ptr, u32, Ptr, u32)),
        entry!(0x00c2_7f60, collider::set_resolve_constants(Ptr)),
        entry!(0x00c2_8070, collider::load_binary(Ptr, Ptr)),
        entry!(0x00c2_80c0, collider::save_binary(Ptr, Ptr)),
        entry!(0x00c2_8110, collider::constructor(Ptr, u32, u32, u32, Ptr, Ptr, u32) -> Ptr),
        entry!(0x00c2_8200, collider::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_8250, collider::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_82a0, collider::factory() -> Ptr),
        entry!(0x00c2_82d0, collider::get_viewer_strings(Ptr, Ptr)),
        // strip_system.rs (gamebryo-041)
        entry!(0x00c2_57c0, strip_system::get_rtti() -> u32),
        entry!(0x00c1_b9b0, strip_system::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_1940, strip_system::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00c2_1950, strip_system::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_56f0, strip_system::on_visible(Ptr, Ptr)),
        entry!(0x00c2_5700, strip_system::load_binary(Ptr, Ptr)),
        entry!(0x00c2_5710, strip_system::link_object(Ptr, Ptr)),
        entry!(0x00c2_5720, strip_system::save_binary(Ptr, Ptr)),
        entry!(0x00c2_5730, strip_system::render_immediate(Ptr, Ptr)),
        entry!(0x00c2_5770, strip_system::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c2_57d0, strip_system::create_clone(Ptr, u32) -> u32),
        // strip_data.rs (gamebryo-041)
        entry!(0x00c2_5ee0, strip_data::get_rtti() -> u32),
        entry!(0x00a8_17a0, strip_data::link_object(Ptr, Ptr)),
        entry!(0x00a8_17b0, strip_data::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00c2_5cd0, strip_data::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_5d40, strip_data::initialize_point(Ptr, u32)),
        entry!(0x00c2_5db0, strip_data::point_count(Ptr, u32) -> u16),
        entry!(0x00c2_5dd0, strip_data::max_point_count(Ptr) -> u16),
        entry!(0x00c2_5de0, strip_data::last_time(Ptr, u32) -> f64),
        entry!(0x00c2_5e00, strip_data::point_at(Ptr, u32, u32) -> u32),
        entry!(0x00c2_5e20, strip_data::point_size(Ptr, u32, u32) -> f64),
        entry!(0x00c2_5e40, strip_data::point_radius(Ptr, u32, u32) -> f64),
        entry!(0x00c2_5e70, strip_data::point_vertex(Ptr, u32, u32) -> u32),
        entry!(0x00c2_5e90, strip_data::point_normal(Ptr, u32, u32) -> u32),
        entry!(0x00c2_5eb0, strip_data::highest_point_step(Ptr, u32) -> f64),
        entry!(0x00c2_5ef0, strip_data::destruct(Ptr)),
        entry!(0x00c2_5f40, strip_data::remove_particle(Ptr, u32)),
        entry!(0x00c2_6000, strip_data::copy_members(Ptr, Ptr, u32)),
        entry!(0x00c2_6120, strip_data::add_point(Ptr, u32, u32)),
        entry!(0x00c2_6350, strip_data::point_color(Ptr, u32, u32) -> u32),
        entry!(0x00c2_6380, strip_data::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_63b0, strip_data::create_clone(Ptr, u32) -> u32),
        entry!(0x00c2_6410, strip_data::load_binary(Ptr, Ptr)),
        entry!(0x00c2_6570, strip_data::save_binary(Ptr, Ptr)),
        entry!(0x00c2_6630, strip_data::get_viewer_strings(Ptr, Ptr)),
        // mesh_system.rs (gamebryo-041)
        entry!(0x00c2_1e10, mesh_system::get_rtti() -> u32),
        entry!(0x00c2_1900, mesh_system::set_model_data(Ptr, Ptr)),
        entry!(0x00c2_1960, mesh_system::load_binary(Ptr, Ptr)),
        entry!(
            0x00c2_1a10,
            mesh_system::purge_renderer_data_for_pools(Ptr, u32)
        ),
        entry!(
            0x00c2_1a80,
            mesh_system::update_downward_pass(Ptr, Ptr, u32)
        ),
        entry!(
            0x00c2_1b60,
            mesh_system::update_properties_downward(Ptr, u32)
        ),
        entry!(0x00c2_1b90, mesh_system::on_visible(Ptr, u32)),
        entry!(
            0x00c2_1bb0,
            mesh_system::set_selective_update_flags(Ptr, u32, u32, u32)
        ),
        entry!(0x00c2_1bf0, mesh_system::update_world_data(Ptr, u32)),
        entry!(0x00c2_1c60, mesh_system::update_world_bound(Ptr)),
        entry!(0x00c2_1cb0, mesh_system::purge_renderer_data(Ptr, u32)),
        entry!(0x00c2_1dc0, mesh_system::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c2_1e20, mesh_system::create_clone(Ptr, u32) -> u32),
        entry!(0x00c2_1e90, mesh_system::factory() -> u32),
        entry!(0x00c2_1ed0, mesh_system::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        // mesh_data.rs (gamebryo-041)
        entry!(0x00c3_0a80, mesh_data::get_rtti() -> u32),
        entry!(0x00c3_0bd0, mesh_data::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c3_08d0, mesh_data::set_active_vertex_count(Ptr, u32)),
        entry!(0x00c3_0920, mesh_data::process_clone(Ptr, u32)),
        entry!(0x00c3_0940, mesh_data::register_streamables(Ptr, u32) -> bool),
        entry!(0x00c3_0970, mesh_data::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c3_09a0, mesh_data::pool_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c3_09d0, mesh_data::destruct(Ptr)),
        entry!(0x00c3_0a90, mesh_data::resolve_added_particles(Ptr)),
        entry!(0x00c3_0ae0, mesh_data::copy_members(Ptr, Ptr, u32)),
        entry!(0x00c3_0b70, mesh_data::link_object(Ptr, u32)),
        entry!(0x00c3_0c00, mesh_data::construct(Ptr) -> Ptr),
        entry!(0x00c3_0c50, mesh_data::create_clone(Ptr, u32) -> u32),
        entry!(0x00c3_0ca0, mesh_data::factory() -> u32),
        entry!(0x00c3_0cc0, mesh_data::save_binary(Ptr, Ptr)),
        entry!(0x00c3_0df0, mesh_data::return_to_pool(Ptr, u32, u32)),
        entry!(0x00c3_0e80, mesh_data::remove_particle(Ptr, u32)),
        entry!(0x00c3_0f90, mesh_data::set_num_generations(Ptr, u32)),
        entry!(0x00c3_1090, mesh_data::load_binary(Ptr, Ptr)),
        entry!(0x00c3_1210, mesh_data::get_viewer_strings(Ptr, Ptr)),
        // particle_info.rs (gamebryo-041)
        entry!(0x00c3_1e90, particle_info::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c3_1f10, particle_info::load_binary(Ptr, Ptr)),
        // particle_system.rs (gamebryo-041)
        entry!(0x00c1_ad80, particle_system::set_model_data(Ptr, Ptr)),
        entry!(
            0x00c1_b060,
            particle_system::process_clone(Ptr<NiParticleSystem>, Ptr)
        ),
        entry!(
            0x00c1_b0b0,
            particle_system::register_streamables(Ptr<NiParticleSystem>, Ptr) -> bool
        ),
        entry!(
            0x00c1_b0f0,
            particle_system::find_modifier_by_name(Ptr<NiParticleSystem>, Ptr) -> u32
        ),
        entry!(
            0x00c1_b120,
            particle_system::perform_system_reset(Ptr<NiParticleSystem>)
        ),
        entry!(
            0x00c1_b1d0,
            particle_system::is_equal(Ptr<NiParticleSystem>, Ptr<NiParticleSystem>) -> bool
        ),
        entry!(
            0x00c1_b3a0,
            particle_system::load_binary(Ptr<NiParticleSystem>, Ptr)
        ),
        entry!(
            0x00c1_b400,
            particle_system::save_binary(Ptr<NiParticleSystem>, Ptr)
        ),
        entry!(
            0x00c1_b520,
            particle_system::list_insert_before(
                Ptr<engine_core::types::NiTPointerList>,
                Ptr<engine_core::types::NiTListItem>,
                Ptr,
            )
                -> Ptr<engine_core::types::NiTListItem>
        ),
        entry!(
            0x00c1_b5c0,
            particle_system::construct(Ptr<NiParticleSystem>) -> Ptr<NiParticleSystem>
        ),
        entry!(
            0x00c1_b610,
            particle_system::add_modifier(Ptr<NiParticleSystem>, Ptr)
        ),
        entry!(
            0x00c1_b6f0,
            particle_system::copy_members(Ptr<NiParticleSystem>, Ptr<NiParticleSystem>, Ptr)
        ),
        entry!(0x00c1_b7f0, particle_system::factory() -> Ptr<NiParticleSystem>),
        entry!(
            0x00c1_b810,
            particle_system::link_object(Ptr<NiParticleSystem>, Ptr)
        ),
        entry!(
            0x00c1_b850,
            particle_system::get_viewer_strings(Ptr<NiParticleSystem>, Ptr)
        ),
        entry!(
            0x00c1_b9e0,
            particle_system::create_clone(Ptr<NiParticleSystem>, Ptr) -> Ptr<NiParticleSystem>
        ),
        // age_death.rs (gamebryo-041)
        entry!(0x00c2_8b60, age_death::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00c2_efe0, age_death::get_rtti() -> u32),
        entry!(
            0x00c2_ef60,
            age_death::link_object(Ptr<NiPSysAgeDeathModifier>, Ptr)
        ),
        entry!(
            0x00c2_eff0,
            age_death::scalar_deleting_destructor(
                Ptr<NiPSysAgeDeathModifier>,
                u32,
            ) -> Ptr<NiPSysAgeDeathModifier>
        ),
        entry!(
            0x00c2_f150,
            age_death::create_clone(
                Ptr<NiPSysAgeDeathModifier>,
                Ptr,
            ) -> Ptr<NiPSysAgeDeathModifier>
        ),
        entry!(
            0x00c2_f1a0,
            age_death::process_clone(Ptr<NiPSysAgeDeathModifier>, Ptr)
        ),
        entry!(
            0x00c2_f200,
            age_death::load_binary(Ptr<NiPSysAgeDeathModifier>, Ptr)
        ),
        entry!(
            0x00c2_ef80,
            age_death::is_equal(Ptr<NiPSysAgeDeathModifier>, Ptr<NiPSysAgeDeathModifier>) -> bool
        ),
        entry!(
            0x00c2_f260,
            age_death::save_binary(Ptr<NiPSysAgeDeathModifier>, Ptr)
        ),
        entry!(
            0x00c2_f2c0,
            age_death::get_viewer_strings(Ptr<NiPSysAgeDeathModifier>, Ptr)
        ),
        // modifier_base.rs (gamebryo-046)
        entry!(0x00c3_1710, modifier_base::get_rtti() -> u32),
        entry!(
            0x00c3_1650,
            modifier_base::link_object(Ptr<NiPSysModifier>, Ptr)
        ),
        entry!(
            0x00c3_1670,
            modifier_base::register_streamables(Ptr<NiPSysModifier>, Ptr) -> bool
        ),
        entry!(
            0x00c3_16a0,
            modifier_base::construct_named(Ptr<NiPSysModifier>, Ptr, u32) -> Ptr<NiPSysModifier>
        ),
        entry!(
            0x00c3_1720,
            modifier_base::construct(Ptr<NiPSysModifier>) -> Ptr<NiPSysModifier>
        ),
        entry!(0x00c3_1750, modifier_base::destruct(Ptr<NiPSysModifier>)),
        entry!(
            0x00c3_1780,
            modifier_base::copy_members(Ptr<NiPSysModifier>, Ptr<NiPSysModifier>, Ptr)
        ),
        entry!(
            0x00c3_17e0,
            modifier_base::process_clone(Ptr<NiPSysModifier>, Ptr)
        ),
        entry!(
            0x00c3_1830,
            modifier_base::is_equal(Ptr<NiPSysModifier>, Ptr<NiPSysModifier>) -> bool
        ),
        entry!(
            0x00c3_1870,
            modifier_base::scalar_deleting_destructor(
                Ptr<NiPSysModifier>,
                u32,
            ) -> Ptr<NiPSysModifier>
        ),
        entry!(
            0x00c3_18b0,
            modifier_base::load_binary(Ptr<NiPSysModifier>, Ptr)
        ),
        entry!(
            0x00c3_1950,
            modifier_base::save_binary(Ptr<NiPSysModifier>, Ptr)
        ),
        entry!(
            0x00c3_19e0,
            modifier_base::get_viewer_strings(Ptr<NiPSysModifier>, Ptr)
        ),
        // modifier_ctlr.rs (gamebryo-046)
        entry!(0x00c3_1290, modifier_ctlr::get_rtti() -> u32),
        entry!(0x00a5_7630, modifier_ctlr::link_object(Ptr, Ptr)),
        entry!(0x00a5_7780, modifier_ctlr::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a3_8ef0, modifier_ctlr::copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00a5_7130, modifier_ctlr::save_binary(Ptr, Ptr)),
        entry!(0x00a5_71a0, modifier_ctlr::load_binary(Ptr, Ptr)),
        entry!(0x00c3_1340, modifier_ctlr::process_clone(Ptr, Ptr)),
        entry!(0x00c3_13a0, modifier_ctlr::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c3_1400, modifier_ctlr::find_modifier(Ptr)),
        entry!(0x00c3_1440, modifier_ctlr::construct_named(Ptr, Ptr) -> Ptr),
        entry!(0x00c3_14a0, modifier_ctlr::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c3_1500, modifier_ctlr::set_target(Ptr, Ptr)),
        entry!(0x00c3_1530, modifier_ctlr::interp_target_is_correct_type(Ptr, Ptr) -> bool),
        entry!(0x00c3_1590, modifier_ctlr::post_link_object(Ptr, Ptr)),
        entry!(0x00c3_15b0, modifier_ctlr::get_viewer_strings(Ptr, Ptr)),
        // modifier_active_ctlr.rs (gamebryo-046)
        entry!(0x00c2_9d30, modifier_active_ctlr::link_object(Ptr, Ptr)),
        entry!(
            0x00c2_9d50,
            modifier_active_ctlr::get_target_bool_value(Ptr, Ptr)
        ),
        entry!(0x00c2_9d80, modifier_active_ctlr::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_9dd0, modifier_active_ctlr::interp_target_is_correct_type(Ptr, Ptr) -> bool),
        entry!(
            0x00c2_9e00,
            modifier_active_ctlr::get_viewer_strings(Ptr, Ptr)
        ),
        // modifier_bool_ctlr.rs (gamebryo-046)
        entry!(0x00c3_2be0, modifier_bool_ctlr::get_rtti() -> u32),
        entry!(0x00a4_1220, modifier_bool_ctlr::save_binary(Ptr, Ptr)),
        entry!(0x00a4_4cd0, modifier_bool_ctlr::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00c3_2df0, modifier_bool_ctlr::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a4_fbd0, modifier_bool_ctlr::load_binary(Ptr, Ptr)),
        entry!(0x00c3_2bf0, modifier_bool_ctlr::link_object(Ptr, Ptr)),
        entry!(0x00c3_2b80, modifier_bool_ctlr::create_pose_interpolator(Ptr, u32) -> u32),
        entry!(0x00c3_2bc0, modifier_bool_ctlr::interpolator_is_correct_type(Ptr, Ptr, u32) -> u32),
        entry!(
            0x00c3_2c70,
            modifier_bool_ctlr::synchronize_pose_interpolator(Ptr, Ptr, u32)
        ),
        entry!(
            0x00c3_2d30,
            modifier_bool_ctlr::get_viewer_strings(Ptr, Ptr)
        ),
        // modifier_float_ctlr.rs (gamebryo-046)
        entry!(0x00c3_2e00, modifier_float_ctlr::get_rtti() -> u32),
        entry!(0x00a3_a710, modifier_float_ctlr::interpolator_is_correct_type(Ptr, Ptr, u32) -> u32),
        entry!(0x00c3_2da0, modifier_float_ctlr::create_pose_interpolator(Ptr, u32) -> u32),
        entry!(0x00c3_2e10, modifier_float_ctlr::link_object(Ptr, Ptr)),
        entry!(
            0x00c3_2e90,
            modifier_float_ctlr::synchronize_pose_interpolator(Ptr, Ptr, u32)
        ),
        entry!(0x00c3_2ee0, modifier_float_ctlr::update(Ptr, Ptr)),
        entry!(
            0x00c3_2f60,
            modifier_float_ctlr::get_viewer_strings(Ptr, Ptr)
        ),
        // position_modifier.rs (gamebryo-046)
        entry!(0x00c2_8b90, position_modifier::get_rtti() -> u32),
        entry!(0x00c2_8b50, position_modifier::load_binary(Ptr, Ptr)),
        entry!(0x00c2_8b70, position_modifier::save_binary(Ptr, Ptr)),
        entry!(0x00c2_8b80, position_modifier::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_8ba0, position_modifier::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_8c60, position_modifier::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_8cb0, position_modifier::get_viewer_strings(Ptr, Ptr)),
        // radial_field.rs (gamebryo-046)
        entry!(0x00c2_85c0, radial_field::get_rtti() -> u32),
        entry!(0x00c2_7770, radial_field::save_binary(Ptr, Ptr)),
        entry!(0x00c2_85a0, radial_field::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_85d0, radial_field::create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c2_8620,
            radial_field::update_no_attenuation_no_dir_no_dist(Ptr, f32, Ptr<NiPSysData>)
        ),
        entry!(0x00c2_8760, radial_field::load_binary(Ptr, Ptr)),
        entry!(0x00c2_87a0, radial_field::update(Ptr, f32, Ptr<NiPSysData>)),
        entry!(0x00c2_8a90, radial_field::get_viewer_strings(Ptr, Ptr)),
        // planar_collider.rs (gamebryo-046)
        entry!(0x00c2_99d0, planar_collider::get_rtti() -> u32),
        entry!(0x00c2_8d00, planar_collider::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00c2_7ac0, planar_collider::link_object(Ptr, Ptr)),
        entry!(0x00c2_9450, planar_collider::process_clone(Ptr, Ptr)),
        entry!(0x00c2_9770, planar_collider::load_binary(Ptr, Ptr)),
        entry!(0x00c2_9900, planar_collider::construct(Ptr, f32, u32, u32, u32, u32, f32, f32, u32, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00c2_99e0, planar_collider::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_9a30, planar_collider::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_9af0, planar_collider::factory() -> Ptr),
        entry!(0x00c2_9320, planar_collider::update(Ptr, f32, Ptr, u32)),
        entry!(0x00c2_94b0, planar_collider::set_resolve_constants(Ptr)),
        entry!(0x00c2_97f0, planar_collider::save_binary(Ptr, Ptr)),
        entry!(0x00c2_9870, planar_collider::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_9b70, planar_collider::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c2_8d10, planar_collider::resolve(Ptr, f32, Ptr, Ptr, u32) -> u32),
        // mesh_update.rs (gamebryo-046)
        entry!(0x00c2_1720, mesh_update::get_rtti() -> u32),
        entry!(0x00c2_1840, mesh_update::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c2_0f00, mesh_update::load_binary(Ptr, Ptr)),
        entry!(0x00c2_0f30, mesh_update::process_clone(Ptr, Ptr)),
        entry!(0x00c2_0f80, mesh_update::register_streamables(Ptr, Ptr) -> bool),
        entry!(
            0x00c2_0fd0,
            mesh_update::array_pop_back(Ptr<NiTArray>, Ptr) -> Ptr
        ),
        entry!(0x00c2_1080, mesh_update::update(Ptr, f32, Ptr)),
        entry!(0x00c2_11c0, mesh_update::save_binary(Ptr, Ptr)),
        entry!(0x00c2_1230, mesh_update::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_12b0, mesh_update::fill_pool(Ptr, u32, Ptr)),
        entry!(0x00c2_1340, mesh_update::remove_from_pool(Ptr, u32, Ptr)),
        entry!(0x00c2_1400, mesh_update::initialize(Ptr, Ptr, u32)),
        entry!(0x00c2_14c0, mesh_update::link_object(Ptr, Ptr)),
        entry!(0x00c2_1550, mesh_update::post_link_object(Ptr, Ptr)),
        entry!(0x00c2_15d0, mesh_update::set_mesh_at(Ptr, u32, Ptr, Ptr)),
        entry!(0x00c2_1730, mesh_update::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_1770, mesh_update::copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00c2_17f0, mesh_update::factory() -> Ptr),
        entry!(0x00c2_1890, mesh_update::create_clone(Ptr, Ptr) -> Ptr),
        // emitter_ctlr_ops.rs (gamebryo-043)
        entry!(0x00c1_ba30, emitter_ctlr_ops::stop(Ptr)),
        entry!(0x00c1_ba40, emitter_ctlr_ops::get_interpolator_count(Ptr) -> u32),
        entry!(0x00c1_ba50, emitter_ctlr_ops::get_interpolator_id(Ptr, u16) -> u32),
        entry!(0x00c1_ba80, emitter_ctlr_ops::get_interpolator_index(Ptr, Ptr) -> u16),
        entry!(0x00c1_bad0, emitter_ctlr_ops::create_pose_interpolator(Ptr, u16) -> Ptr),
        entry!(0x00c1_bb20, emitter_ctlr_ops::create_blend_interpolator(Ptr, u16, u32, u32, f32, u32) -> Ptr),
        entry!(
            0x00c1_bbc0,
            emitter_ctlr_ops::guarantee_time_range(Ptr, f32, f32)
        ),
        entry!(0x00c1_bc10, emitter_ctlr_ops::reset_time_extrema(Ptr)),
        entry!(0x00c1_bc90, emitter_ctlr_ops::get_interpolator(Ptr, u16) -> Ptr),
        entry!(
            0x00c1_bcc0,
            emitter_ctlr_ops::set_interpolator(Ptr, Ptr, u16)
        ),
        entry!(0x00c1_bd30, emitter_ctlr_ops::copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00c1_bdc0, emitter_ctlr_ops::process_clone(Ptr, Ptr)),
        entry!(0x00c1_bdf0, emitter_ctlr_ops::load_binary(Ptr, Ptr)),
        entry!(0x00c1_be10, emitter_ctlr_ops::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00c1_be40, emitter_ctlr_ops::save_binary(Ptr, Ptr)),
        entry!(0x00c1_be60, emitter_ctlr_ops::is_equal(Ptr, Ptr) -> bool),
        entry!(
            0x00c1_bf10,
            emitter_ctlr_ops::bool_interpolator_replace_keys(Ptr, u32, u32, u32)
        ),
        entry!(0x00c1_bff0, emitter_ctlr_ops::target_is_required_type(Ptr) -> bool),
        entry!(0x00c1_c040, emitter_ctlr_ops::interpolator_is_correct_type(Ptr, Ptr, u16) -> bool),
        entry!(0x00c1_c0e0, emitter_ctlr_ops::link_object(Ptr, Ptr)),
        entry!(0x00c1_c240, emitter_ctlr_ops::primitive_set_add(Ptr, Ptr)),
        entry!(0x00c1_c280, emitter_ctlr_ops::construct_named(Ptr, u32) -> Ptr),
        entry!(0x00c1_c300, emitter_ctlr_ops::destruct(Ptr)),
        entry!(0x00c1_c340, emitter_ctlr_ops::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c1_c390, emitter_ctlr_ops::construct(Ptr) -> Ptr),
        entry!(0x00c1_c570, emitter_ctlr_ops::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c1_c5e0, emitter_ctlr_ops::factory() -> Ptr),
        entry!(0x00c1_ce70, emitter_ctlr_ops::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c2_b7d0, emitter_ctlr_ops::interp_target_is_correct_type(Ptr, Ptr) -> bool),
        // color_modifier.rs (gamebryo-044)
        entry!(0x00c2_cfb0, color_modifier::update(Ptr, f32, Ptr)),
        entry!(0x00c2_d0d0, color_modifier::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_d100, color_modifier::set_color_data(Ptr, u32)),
        entry!(0x00c2_d170, color_modifier::get_rtti() -> u32),
        entry!(0x00c2_d180, color_modifier::factory() -> Ptr),
        entry!(0x00c2_d1c0, color_modifier::link_object(Ptr, Ptr)),
        entry!(0x00c2_d1f0, color_modifier::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_d240, color_modifier::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_d2a0, color_modifier::get_viewer_strings(Ptr, Ptr)),
        // cylinder_emitter.rs (gamebryo-044)
        entry!(0x00c1_f9e0, cylinder_emitter::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c1_fa30, cylinder_emitter::set_emitter_obj(Ptr, u32)),
        entry!(0x00c1_fa40, cylinder_emitter::get_rtti() -> u32),
        entry!(0x00c1_fba0, cylinder_emitter::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c1_fbf0, cylinder_emitter::factory() -> Ptr),
        entry!(0x00c1_fc20, cylinder_emitter::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c1_fc40, cylinder_emitter::load_binary(Ptr, Ptr)),
        entry!(0x00c1_fca0, cylinder_emitter::save_binary(Ptr, Ptr)),
        entry!(0x00c1_fd00, cylinder_emitter::get_viewer_strings(Ptr, Ptr)),
        // psys_data.rs (gamebryo-044)
        entry!(0x00a7_5f00, psys_data::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a7_b7d0, psys_data::link_object(Ptr, Ptr)),
        entry!(0x00a9_67e0, psys_data::set_active_vertex_count(Ptr, u16)),
        entry!(0x00a9_68a0, psys_data::set_rotations(Ptr, u32)),
        entry!(0x00a9_68c0, psys_data::set_rotation_axes(Ptr, u32)),
        entry!(
            0x00a9_68e0,
            psys_data::set_sub_texture_offsets(Ptr, u32, u8)
        ),
        entry!(0x00c2_4da0, psys_data::factory() -> Ptr),
        entry!(0x00c2_4de0, psys_data::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_4ef0, psys_data::destruct(Ptr)),
        entry!(0x00c2_4f20, psys_data::copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00c2_5280, psys_data::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_52d0, psys_data::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_5340, psys_data::load_binary(Ptr, Ptr)),
        entry!(0x00c2_5560, psys_data::save_binary(Ptr, Ptr)),
        entry!(0x00c2_55b0, psys_data::get_viewer_strings(Ptr, Ptr)),
        // drag_field.rs (gamebryo-044)
        entry!(0x00c2_c800, drag_field::get_rtti() -> u32),
        entry!(0x00c2_c810, drag_field::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x00c2_c830,
            drag_field::update_unbounded_no_dir(Ptr, f32, Ptr)
        ),
        entry!(0x00c2_c8d0, drag_field::create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c2_c950,
            drag_field::update_no_attenuation_no_dir(Ptr, f32, Ptr)
        ),
        entry!(0x00c2_cae0, drag_field::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_cb20, drag_field::update(Ptr, f32, Ptr)),
        entry!(0x00c2_ce10, drag_field::load_binary(Ptr, Ptr)),
        entry!(0x00c2_ce70, drag_field::save_binary(Ptr, Ptr)),
        entry!(0x00c2_cec0, drag_field::get_viewer_strings(Ptr, Ptr)),
        // drag_modifier.rs (gamebryo-044)
        entry!(0x00c2_3cf0, drag_modifier::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_c030, drag_modifier::construct(Ptr) -> Ptr),
        entry!(0x00c2_c080, drag_modifier::factory() -> Ptr),
        entry!(0x00c2_c0a0, drag_modifier::get_rtti() -> u32),
        entry!(0x00c2_c0b0, drag_modifier::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_c170, drag_modifier::update(Ptr, f32, Ptr)),
        entry!(0x00c2_c450, drag_modifier::load_binary(Ptr, Ptr)),
        entry!(0x00c2_c4f0, drag_modifier::save_binary(Ptr, Ptr)),
        entry!(0x00c2_c590, drag_modifier::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_c620, drag_modifier::get_viewer_strings(Ptr, Ptr)),
        // emitter_base.rs (gamebryo-044)
        entry!(0x00c2_1fd0, emitter_base::get_rtti() -> u32),
        entry!(
            0x00c2_1fe0,
            emitter_base::construct_with_settings(
                Ptr, u32, u32, f32, f32, f32, f32, f32, f32, u32, u32, u32, u32, f32, f32, f32,
                f32,
            ) -> Ptr
        ),
        entry!(0x00c2_20a0, emitter_base::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_23b0, emitter_base::load_binary(Ptr, Ptr)),
        entry!(0x00c2_2530, emitter_base::save_binary(Ptr, Ptr)),
        entry!(0x00c2_26a0, emitter_base::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_2780, emitter_base::get_viewer_strings(Ptr, Ptr)),
        // emitter_ctlr_data.rs (gamebryo-044)
        entry!(0x00a7_24d0, emitter_ctlr_data::link_object(Ptr, Ptr)),
        entry!(0x00c2_baa0, emitter_ctlr_data::get_rtti() -> u32),
        entry!(0x00c2_bab0, emitter_ctlr_data::is_equal(Ptr, Ptr) -> bool),
        entry!(
            0x00c2_bb70,
            emitter_ctlr_data::replace_birth_rate_keys(Ptr, u32, u32, u32)
        ),
        entry!(
            0x00c2_bbd0,
            emitter_ctlr_data::replace_emitter_active_keys(Ptr, u32, u32, u32)
        ),
        entry!(0x00c2_bc30, emitter_ctlr_data::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_bc90, emitter_ctlr_data::load_binary(Ptr, Ptr)),
        entry!(0x00c2_bdf0, emitter_ctlr_data::save_binary(Ptr, Ptr)),
        entry!(0x00c2_bf00, emitter_ctlr_data::get_viewer_strings(Ptr, Ptr)),
        // emitter_float_ctlrs.rs (gamebryo-044)
        entry!(0x00c2_b9a0, emitter_float_ctlrs::declination_get_rtti() -> u32),
        entry!(
            0x00c2_a1b0,
            emitter_float_ctlrs::declination_get_target_float(Ptr, Ptr)
        ),
        entry!(
            0x00c2_b9b0,
            emitter_float_ctlrs::declination_set_target_float(Ptr, f32)
        ),
        entry!(0x00c2_b9c0, emitter_float_ctlrs::declination_create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c2_ba10,
            emitter_float_ctlrs::declination_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c2_b8b0, emitter_float_ctlrs::declination_var_get_rtti() -> u32),
        entry!(
            0x00c2_b8c0,
            emitter_float_ctlrs::declination_var_get_target_float(Ptr, Ptr)
        ),
        entry!(
            0x00c2_a0b0,
            emitter_float_ctlrs::declination_var_set_target_float(Ptr, f32)
        ),
        entry!(0x00c2_b8d0, emitter_float_ctlrs::declination_var_create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c2_b920,
            emitter_float_ctlrs::declination_var_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c2_b750, emitter_float_ctlrs::initial_radius_get_rtti() -> u32),
        entry!(
            0x00c2_b760,
            emitter_float_ctlrs::initial_radius_get_target_float(Ptr, Ptr)
        ),
        entry!(
            0x00c2_b770,
            emitter_float_ctlrs::initial_radius_set_target_float(Ptr, f32)
        ),
        entry!(0x00c2_b780, emitter_float_ctlrs::initial_radius_create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c2_b820,
            emitter_float_ctlrs::initial_radius_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c2_b650, emitter_float_ctlrs::life_span_get_rtti() -> u32),
        entry!(
            0x00c2_b660,
            emitter_float_ctlrs::life_span_get_target_float(Ptr, Ptr)
        ),
        entry!(
            0x00c2_b670,
            emitter_float_ctlrs::life_span_set_target_float(Ptr, f32)
        ),
        entry!(0x00c2_b680, emitter_float_ctlrs::life_span_create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c2_b6d0,
            emitter_float_ctlrs::life_span_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c2_b550, emitter_float_ctlrs::planar_angle_get_rtti() -> u32),
        entry!(
            0x00c2_b560,
            emitter_float_ctlrs::planar_angle_get_target_float(Ptr, Ptr)
        ),
        entry!(
            0x00c2_b570,
            emitter_float_ctlrs::planar_angle_set_target_float(Ptr, f32)
        ),
        entry!(0x00c2_b580, emitter_float_ctlrs::planar_angle_create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c2_b5d0,
            emitter_float_ctlrs::planar_angle_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c2_b460, emitter_float_ctlrs::planar_angle_var_get_rtti() -> u32),
        entry!(
            0x00c2_a8b0,
            emitter_float_ctlrs::planar_angle_var_get_target_float(Ptr, Ptr)
        ),
        entry!(
            0x00c2_b470,
            emitter_float_ctlrs::planar_angle_var_set_target_float(Ptr, f32)
        ),
        entry!(0x00c2_b480, emitter_float_ctlrs::planar_angle_var_create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c2_b4d0,
            emitter_float_ctlrs::planar_angle_var_get_viewer_strings(Ptr, Ptr)
        ),
        // gamebryo-048: base constructors, helpers, CopyMembers thunks and 29 factories
        entry!(0x00c2_a090, modifier_float_ctlr::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c3_1260, modifier_ctlr::construct(Ptr) -> Ptr),
        entry!(
            0x00c3_1640,
            modifier_base::set_system_pointer(Ptr<NiPSysModifier>, u32)
        ),
        entry!(0x00c3_1af0, volume_emitter::construct(Ptr) -> Ptr),
        entry!(0x00c3_1b10, volume_emitter::copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00c3_1e50, particle_info::construct(Ptr) -> Ptr),
        entry!(0x00c3_1ff0, field_modifier::construct(Ptr) -> Ptr),
        entry!(0x00c3_2020, field_modifier::copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00c3_2b60, modifier_bool_ctlr::construct(Ptr) -> Ptr),
        entry!(0x00c3_2d80, modifier_float_ctlr::construct(Ptr) -> Ptr),
        entry!(
            0x00c3_2de0,
            modifier_float_ctlr::copy_members(Ptr, Ptr, Ptr)
        ),
        entry!(0x00c2_7350, factories::create_turbulence_field() -> Ptr),
        entry!(0x00c2_83b0, factories::create_reset_on_loop_ctlr() -> Ptr),
        entry!(0x00c2_8570, factories::create_radial_field() -> Ptr),
        entry!(0x00c2_8b20, factories::create_position_modifier() -> Ptr),
        entry!(0x00c2_9d00, factories::create_modifier_active_ctlr() -> Ptr),
        entry!(0x00c2_9e50, factories::create_initial_rot_speed_var_ctlr() -> Ptr),
        entry!(0x00c2_9f50, factories::create_initial_rot_speed_ctlr() -> Ptr),
        entry!(0x00c2_a050, factories::create_initial_rot_angle_var_ctlr() -> Ptr),
        entry!(0x00c2_a160, factories::create_initial_rot_angle_ctlr() -> Ptr),
        entry!(0x00c2_a2b0, factories::create_grow_fade_modifier() -> Ptr<NiPSysGrowFadeModifier>),
        entry!(0x00c2_a870, factories::create_gravity_strength_ctlr() -> Ptr),
        entry!(0x00c2_b010, factories::create_field_max_distance_ctlr() -> Ptr),
        entry!(0x00c2_b110, factories::create_field_magnitude_ctlr() -> Ptr),
        entry!(0x00c2_b200, factories::create_field_attenuation_ctlr() -> Ptr),
        entry!(0x00c2_b330, factories::create_emitter_speed_ctlr() -> Ptr),
        entry!(0x00c2_b420, factories::create_emitter_planar_angle_var_ctlr() -> Ptr),
        entry!(0x00c2_b520, factories::create_emitter_planar_angle_ctlr() -> Ptr),
        entry!(0x00c2_b620, factories::create_emitter_life_span_ctlr() -> Ptr),
        entry!(0x00c2_b720, factories::create_emitter_initial_radius_ctlr() -> Ptr),
        entry!(0x00c2_b870, factories::create_emitter_declination_var_ctlr() -> Ptr),
        entry!(0x00c2_b970, factories::create_emitter_declination_ctlr() -> Ptr),
        entry!(0x00c2_ba60, factories::create_emitter_ctlr_data() -> Ptr),
        entry!(0x00c2_c7b0, factories::create_drag_field() -> Ptr),
        entry!(0x00c2_d690, factories::create_bound_update_modifier() -> Ptr<NiPSysBoundUpdateModifier>),
        entry!(0x00c2_e4c0, factories::create_bomb_modifier() -> Ptr<NiPSysBombModifier>),
        entry!(0x00c2_ef20, factories::create_age_death_modifier() -> Ptr<NiPSysAgeDeathModifier>),
        entry!(0x00c2_f3a0, factories::create_air_field_spread_ctlr() -> Ptr),
        entry!(0x00c3_0600, factories::create_air_field_inherit_velocity_ctlr() -> Ptr),
        entry!(0x00c3_0790, factories::create_air_field_air_friction_ctlr() -> Ptr),
        // gamebryo-042: air-field controllers (21), air field (16), bomb (9), bound update (11),
        // box emitter (11), collider base (13), collider manager (13)
        entry!(
            0x00c2_9e80,
            air_field_ctlrs::air_friction_load_binary(Ptr, Ptr)
        ),
        entry!(0x00c2_9f80, air_field_ctlrs::air_friction_register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00c2_a190, air_field_ctlrs::air_friction_is_equal(Ptr, Ptr) -> bool),
        entry!(
            0x00c2_b450,
            air_field_ctlrs::air_friction_link_object(Ptr, Ptr)
        ),
        entry!(
            0x00c2_b8a0,
            air_field_ctlrs::air_friction_save_binary(Ptr, Ptr)
        ),
        entry!(0x00c3_06f0, air_field_ctlrs::air_friction_interp_target_is_correct_type(Ptr, Ptr) -> bool),
        entry!(0x00c3_07c0, air_field_ctlrs::air_friction_get_rtti() -> u32),
        entry!(
            0x00c3_07d0,
            air_field_ctlrs::air_friction_get_target_float(Ptr, Ptr)
        ),
        entry!(
            0x00c3_07e0,
            air_field_ctlrs::air_friction_set_target_float(Ptr, f32)
        ),
        entry!(0x00c3_0830, air_field_ctlrs::air_friction_create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c3_0880,
            air_field_ctlrs::air_friction_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c3_0630, air_field_ctlrs::inherit_velocity_get_rtti() -> u32),
        entry!(
            0x00c3_0640,
            air_field_ctlrs::inherit_velocity_get_target_float(Ptr, Ptr)
        ),
        entry!(
            0x00c3_0650,
            air_field_ctlrs::inherit_velocity_set_target_float(Ptr, f32)
        ),
        entry!(0x00c3_06a0, air_field_ctlrs::inherit_velocity_create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c3_0740,
            air_field_ctlrs::inherit_velocity_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c2_f3d0, air_field_ctlrs::spread_get_rtti() -> u32),
        entry!(
            0x00c2_f3e0,
            air_field_ctlrs::spread_get_target_float(Ptr, Ptr)
        ),
        entry!(
            0x00c2_f3f0,
            air_field_ctlrs::spread_set_target_float(Ptr, f32)
        ),
        entry!(0x00c2_f440, air_field_ctlrs::spread_create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c2_f490,
            air_field_ctlrs::spread_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c2_c110, air_field::process_clone(Ptr, Ptr)),
        entry!(0x00c2_f4e0, air_field::link_object(Ptr, Ptr)),
        entry!(0x00c2_f4f0, air_field::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00c2_f500, air_field::set_direction(Ptr, u32)),
        entry!(0x00c2_f590, air_field::get_rtti() -> u32),
        entry!(0x00c2_f5a0, air_field::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_f5c0, air_field::construct(Ptr) -> Ptr),
        entry!(0x00c2_f630, air_field::factory() -> Ptr),
        entry!(0x00c2_f650, air_field::update_limited(Ptr, f32, Ptr)),
        entry!(0x00c2_f8d0, air_field::update_unbounded(Ptr, f32, Ptr)),
        entry!(0x00c2_fad0, air_field::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_fb10, air_field::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_fb40, air_field::update(Ptr, f32, Ptr)),
        entry!(0x00c3_0170, air_field::load_binary(Ptr, Ptr)),
        entry!(0x00c3_02a0, air_field::save_binary(Ptr, Ptr)),
        entry!(0x00c3_03c0, air_field::get_viewer_strings(Ptr, Ptr)),
        entry!(
            0x00c2_e520,
            bomb_modifier::link_object(Ptr<NiPSysBombModifier>, Ptr)
        ),
        entry!(0x00c2_e540, bomb_modifier::get_rtti() -> u32),
        entry!(0x00c2_e550, bomb_modifier::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x00c2_e570,
            bomb_modifier::create_clone(Ptr<NiPSysBombModifier>, Ptr) -> Ptr<NiPSysBombModifier>
        ),
        entry!(
            0x00c2_e610,
            bomb_modifier::process_clone(Ptr<NiPSysBombModifier>, Ptr)
        ),
        entry!(
            0x00c2_eaf0,
            bomb_modifier::is_equal(Ptr<NiPSysBombModifier>, Ptr<NiPSysBombModifier>) -> bool
        ),
        entry!(
            0x00c2_eb80,
            bomb_modifier::load_binary(Ptr<NiPSysBombModifier>, Ptr)
        ),
        entry!(
            0x00c2_ec40,
            bomb_modifier::save_binary(Ptr<NiPSysBombModifier>, Ptr)
        ),
        entry!(
            0x00c2_ed00,
            bomb_modifier::get_viewer_strings(Ptr<NiPSysBombModifier>, Ptr)
        ),
        entry!(0x00c2_d6d0, bound_update::link_object(Ptr, Ptr)),
        entry!(
            0x00c2_d6e0,
            bound_update::is_equal(
                Ptr<NiPSysBoundUpdateModifier>,
                Ptr<NiPSysBoundUpdateModifier>,
            ) -> bool
        ),
        entry!(0x00c2_d710, bound_update::get_rtti() -> u32),
        entry!(
            0x00c2_d880,
            bound_update::strip_bound_update(Ptr<NiPSysBoundUpdateModifier>, f32, Ptr<NiPSysData>)
        ),
        entry!(
            0x00c2_dc70,
            bound_update::set_system_pointer(Ptr<NiPSysBoundUpdateModifier>, u32)
        ),
        entry!(
            0x00c2_dca0,
            bound_update::scalar_deleting_destructor(
                Ptr<NiPSysBoundUpdateModifier>,
                u32,
            ) -> Ptr<NiPSysBoundUpdateModifier>
        ),
        entry!(
            0x00c2_dce0,
            bound_update::mesh_bound_update(Ptr<NiPSysBoundUpdateModifier>, f32, Ptr<NiPSysData>)
        ),
        entry!(
            0x00c2_dec0,
            bound_update::create_clone(
                Ptr<NiPSysBoundUpdateModifier>,
                Ptr,
            ) -> Ptr<NiPSysBoundUpdateModifier>
        ),
        entry!(
            0x00c2_e370,
            bound_update::load_binary(Ptr<NiPSysBoundUpdateModifier>, Ptr)
        ),
        entry!(
            0x00c2_e3f0,
            bound_update::save_binary(Ptr<NiPSysBoundUpdateModifier>, Ptr)
        ),
        entry!(
            0x00c2_e430,
            bound_update::get_viewer_strings(Ptr<NiPSysBoundUpdateModifier>, Ptr)
        ),
        entry!(0x00c1_fdd0, box_emitter::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00c2_0150, box_emitter::process_clone(Ptr, Ptr)),
        entry!(0x00c2_0160, box_emitter::link_object(Ptr, Ptr)),
        entry!(0x00c2_0170, box_emitter::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_01c0, box_emitter::get_rtti() -> u32),
        entry!(0x00c2_02f0, box_emitter::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_0350, box_emitter::factory() -> Ptr),
        entry!(0x00c2_0390, box_emitter::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_03b0, box_emitter::load_binary(Ptr, Ptr)),
        entry!(0x00c2_0440, box_emitter::save_binary(Ptr, Ptr)),
        entry!(0x00c2_04d0, box_emitter::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c3_2450, collider_base::resolve(Ptr, f32, u32, u32, u32) -> u32),
        entry!(0x00c3_2490, collider_base::update(Ptr, f32, u32, u32)),
        entry!(0x00c3_2510, collider_base::copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00c3_2580, collider_base::process_clone(Ptr, Ptr)),
        entry!(0x00c3_2610, collider_base::link_object(Ptr, Ptr)),
        entry!(0x00c3_2680, collider_base::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00c3_26b0, collider_base::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c3_2780, collider_base::construct(Ptr, f32, u8, u8, u32) -> Ptr),
        entry!(0x00c3_27e0, collider_base::get_rtti() -> u32),
        entry!(0x00c3_27f0, collider_base::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c3_2840, collider_base::load_binary(Ptr, Ptr)),
        entry!(0x00c3_2900, collider_base::save_binary(Ptr, Ptr)),
        entry!(0x00c3_29c0, collider_base::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c2_cf90, collider_manager::load_binary(Ptr, Ptr)),
        entry!(0x00c2_d300, collider_manager::update(Ptr, f32, Ptr)),
        entry!(0x00c2_d3b0, collider_manager::copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00c2_d410, collider_manager::process_clone(Ptr, Ptr)),
        entry!(0x00c2_d440, collider_manager::link_object(Ptr, Ptr)),
        entry!(0x00c2_d4a0, collider_manager::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00c2_d4d0, collider_manager::save_binary(Ptr, Ptr)),
        entry!(0x00c2_d4f0, collider_manager::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_d540, collider_manager::get_rtti() -> u32),
        entry!(0x00c2_d550, collider_manager::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_d5b0, collider_manager::factory() -> Ptr),
        entry!(0x00c2_d5e0, collider_manager::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_d630, collider_manager::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c2_9e90, field_and_rot_ctlrs::initial_rot_speed_var_get_rtti() -> u32),
        entry!(
            0x00c2_9ea0,
            field_and_rot_ctlrs::field_magnitude_get_target_float(Ptr, Ptr)
        ),
        entry!(0x00c2_9eb0, field_and_rot_ctlrs::initial_rot_speed_var_create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c2_9f00,
            field_and_rot_ctlrs::initial_rot_speed_var_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c2_9f90, field_and_rot_ctlrs::initial_rot_speed_get_rtti() -> u32),
        entry!(
            0x00c2_9fa0,
            field_and_rot_ctlrs::emitter_speed_set_target_float(Ptr, f32)
        ),
        entry!(0x00c2_9fb0, field_and_rot_ctlrs::initial_rot_speed_create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c2_a000,
            field_and_rot_ctlrs::initial_rot_speed_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c2_a080, field_and_rot_ctlrs::initial_rot_angle_var_get_rtti() -> u32),
        entry!(0x00c2_a0c0, field_and_rot_ctlrs::initial_rot_angle_var_create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c2_a110,
            field_and_rot_ctlrs::initial_rot_angle_var_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c2_a1a0, field_and_rot_ctlrs::initial_rot_angle_get_rtti() -> u32),
        entry!(0x00c2_a1c0, field_and_rot_ctlrs::initial_rot_angle_create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_a210, field_and_rot_ctlrs::initial_rot_angle_interp_target_is_correct_type(Ptr, Ptr) -> bool),
        entry!(
            0x00c2_a260,
            field_and_rot_ctlrs::initial_rot_angle_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c2_a8a0, field_and_rot_ctlrs::gravity_strength_get_rtti() -> u32),
        entry!(0x00c2_a8c0, field_and_rot_ctlrs::gravity_strength_create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_a910, field_and_rot_ctlrs::gravity_strength_interp_target_is_correct_type(Ptr, Ptr) -> bool),
        entry!(
            0x00c2_a960,
            field_and_rot_ctlrs::gravity_strength_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c2_b040, field_and_rot_ctlrs::field_max_distance_get_rtti() -> u32),
        entry!(
            0x00c2_b050,
            field_and_rot_ctlrs::field_max_distance_set_target_float(Ptr, f32)
        ),
        entry!(0x00c2_b070, field_and_rot_ctlrs::field_max_distance_create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c2_b0c0,
            field_and_rot_ctlrs::field_max_distance_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c2_b140, field_and_rot_ctlrs::field_magnitude_get_rtti() -> u32),
        entry!(
            0x00c2_b150,
            field_and_rot_ctlrs::field_magnitude_set_target_float(Ptr, f32)
        ),
        entry!(0x00c2_b160, field_and_rot_ctlrs::field_magnitude_create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c2_b1b0,
            field_and_rot_ctlrs::field_magnitude_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c2_b230, field_and_rot_ctlrs::field_attenuation_get_rtti() -> u32),
        entry!(0x00c2_b240, field_and_rot_ctlrs::field_attenuation_create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_b290, field_and_rot_ctlrs::field_attenuation_interp_target_is_correct_type(Ptr, Ptr) -> bool),
        entry!(
            0x00c2_b2e0,
            field_and_rot_ctlrs::field_attenuation_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c2_b360, field_and_rot_ctlrs::emitter_speed_get_rtti() -> u32),
        entry!(
            0x00c2_b370,
            field_and_rot_ctlrs::emitter_speed_get_target_float(Ptr, Ptr)
        ),
        entry!(0x00c2_b380, field_and_rot_ctlrs::emitter_speed_create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c2_b3d0,
            field_and_rot_ctlrs::emitter_speed_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c3_2060, field_modifier::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c3_20f0, field_modifier::get_rtti() -> u32),
        entry!(0x00c3_2100, field_modifier::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c3_2120, field_modifier::load_binary(Ptr, Ptr)),
        entry!(0x00c3_21f0, field_modifier::save_binary(Ptr, Ptr)),
        entry!(0x00c3_22b0, field_modifier::get_viewer_strings(Ptr, Ptr)),
        entry!(
            0x00c2_a2f0,
            grow_fade::is_equal(Ptr<NiPSysGrowFadeModifier>, Ptr<NiPSysGrowFadeModifier>) -> bool
        ),
        entry!(0x00c2_a360, grow_fade::get_rtti() -> u32),
        entry!(0x00c2_a370, grow_fade::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x00c2_a4b0,
            grow_fade::create_clone(
                Ptr<NiPSysGrowFadeModifier>,
                Ptr,
            ) -> Ptr<NiPSysGrowFadeModifier>
        ),
        entry!(
            0x00c2_a530,
            grow_fade::load_binary(Ptr<NiPSysGrowFadeModifier>, Ptr)
        ),
        entry!(
            0x00c2_a610,
            grow_fade::save_binary(Ptr<NiPSysGrowFadeModifier>, Ptr)
        ),
        entry!(
            0x00c2_a6e0,
            grow_fade::get_viewer_strings(Ptr<NiPSysGrowFadeModifier>, Ptr)
        ),
        entry!(0x00c2_67f0, gravity_field::save_binary(Ptr, Ptr)),
        entry!(0x00c2_6db0, gravity_field::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_a9b0, gravity_field::get_rtti() -> u32),
        entry!(0x00c2_a9c0, gravity_field::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_a9e0, gravity_field::construct(Ptr) -> Ptr),
        entry!(0x00c2_aa50, gravity_field::factory() -> u32),
        entry!(0x00c2_aa70, gravity_field::load_binary(Ptr, Ptr)),
        entry!(
            0x00c2_aac0,
            gravity_field::update_no_attenuation_no_dist(Ptr, f32, Ptr<NiPSysData>)
        ),
        entry!(0x00c2_ac50, gravity_field::create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c2_acb0,
            gravity_field::update(Ptr, f32, Ptr<NiPSysData>)
        ),
        entry!(0x00c2_af80, gravity_field::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c2_2a80, gravity_modifier::construct(Ptr) -> Ptr),
        entry!(0x00c2_2ad0, gravity_modifier::factory() -> Ptr),
        entry!(0x00c2_2af0, gravity_modifier::get_rtti() -> u32),
        entry!(0x00c2_2b00, gravity_modifier::create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c2_2b70,
            gravity_modifier::update(Ptr, f32, Ptr<NiPSysData>)
        ),
        entry!(0x00c2_35f0, gravity_modifier::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_36b0, gravity_modifier::load_binary(Ptr, Ptr)),
        entry!(0x00c2_37c0, gravity_modifier::save_binary(Ptr, Ptr)),
        entry!(0x00c2_38c0, gravity_modifier::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c1_cf20, mesh_emitter_ops::skinned_data_construct(Ptr) -> Ptr),
        entry!(
            0x00c1_d230,
            mesh_emitter_ops::skin_vertex(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(0x00c1_d660, mesh_emitter_ops::skinned_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c1_d6b0, mesh_emitter_ops::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c1_d740, mesh_emitter_ops::alloc_geom_array_elements(u32) -> Ptr),
        entry!(0x00c1_d790, mesh_emitter_ops::alloc_ref_array_elements(u32) -> Ptr),
        entry!(
            0x00c1_d7e0,
            mesh_emitter_ops::geom_array_set_at(Ptr, u32, Ptr)
        ),
        entry!(
            0x00c1_d8b0,
            mesh_emitter_ops::skinned_array_set_at(Ptr, u32, Ptr)
        ),
        entry!(0x00c1_d980, mesh_emitter_ops::geom_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c1_d9b0, mesh_emitter_ops::skinned_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c1_dec0, mesh_emitter_ops::skinned_vertex_emit(Ptr, Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00c1_e080, mesh_emitter_ops::skinned_face_emit(Ptr, Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00c1_e4e0, mesh_emitter_ops::skinned_edge_emit(Ptr, Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00c1_e850, mesh_emitter_ops::load_binary(Ptr, Ptr)),
        entry!(0x00c1_e8e0, mesh_emitter_ops::save_binary(Ptr, Ptr)),
        entry!(0x00c1_e9a0, mesh_emitter_ops::geom_array_set_size(Ptr, u32)),
        entry!(0x00c1_f050, mesh_emitter_ops::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c1_f360, mesh_emitter_ops::geom_array_add_first_empty(Ptr, Ptr) -> u32),
        entry!(0x00c1_f420, mesh_emitter_ops::skinned_array_add_first_empty(Ptr, Ptr) -> u32),
        entry!(0x00c1_f4f0, mesh_emitter_ops::get_rtti() -> Ptr),
        entry!(0x00c1_f500, mesh_emitter_ops::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c1_f550, mesh_emitter_ops::construct(Ptr) -> Ptr),
        entry!(
            0x00c1_f790,
            mesh_emitter_ops::add_geometry_emitter(Ptr, Ptr)
        ),
        entry!(0x00c1_f880, mesh_emitter_ops::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c1_f8f0, mesh_emitter_ops::process_clone(Ptr, Ptr)),
        entry!(0x00c1_f970, mesh_emitter_ops::factory() -> Ptr),
        entry!(0x00c1_f990, mesh_emitter_ops::link_object(Ptr, Ptr)),
    ];
    functions.extend(bsmasterparticlesystem::registrations());
    functions.extend(bspsysmultitargetemitterctlr::registrations());
    functions.extend(bspsyssimplecolormodifier::registrations());
    functions.extend(bspsysstripupdatemodifier::registrations());
    functions
}
