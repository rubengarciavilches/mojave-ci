//! The shader family (F7 of the migration plan, stage 1): the shader set-up and batch renderer layer
//! the main thread spends the most time in once threads run. A visible geometry is registered with
//! the accumulator (`RegisterObject`, the render mode's register function), which files each of its
//! render passes with the thread's batch renderer by pass type ([`batch`]); the batch renderer then
//! draws the groups type by type, beginning each shader pass and drawing each geometry, while the
//! render state setters keep the device's states behind lock counters and a cache ([`state`]); the
//! shaders' per-geometry set-ups (world matrix, light colour, blend states) are in [`accumulator`], the
//! shadow light shader's per-geometry constants (`SetupGeometryConstants` and the sixteen constant
//! set-ups it calls) in [`geometry`], its per-geometry textures in [`textures`], the per-light set-up its
//! light loop runs in [`lighting`], a constant map's upload of its entries for each draw in [`constants`], the shadow maps the shadow
//! lights take and give back in [`shadow_maps`].
//!
//! Stage 1: the objects stay in guest memory where the game made them and are read through their
//! [`layout`]. Each function stays registered at its exe address; a call inside the family is a
//! `typed_call!`, and a function pointer that names one of them (the register function, the alpha
//! sort's comparison) is called directly when it does.
//!
//! **Floats** (ADR-0014's float rule). The per-thread census (`t3/threads.tsv`) has this layer on the
//! main thread, a few of its functions also on another game thread (about 1 call in 2,000 for the stage
//! caches and the transform). So the family is [`Threads::Both`], and each function's maths follows
//! where it runs, in the exe's order: the world matrix ([`accumulator::make_matrix`],
//! [`accumulator::set_world_transform`]) and the range ([`state::set_range`]) in `f64` locals rounded
//! where the exe stores a float ([`crate::anim_keys::wide`], [`crate::anim_keys::narrow`]), the exe's
//! own arithmetic at the other thread's 53-bit precision; what only the main thread runs (the constant
//! set-ups in [`geometry`] and [`lighting`], the alpha sort's [`batch::compare_by_depth`], the light
//! direction, colour and alpha in [`accumulator`]) in plain `f32`, the exe's own rounding at the main
//! thread's 24-bit precision while the values stay inside the float range (the x87 keeps a wider
//! exponent), with a step that has a `double` operand done by [`mul_d`] and its kin. A float the exe copies
//! through the x87 stack is copied as it is (a signalling NaN keeps its payload), but for the depth bias
//! (`00b98320`), which the exe reloads through the x87 so that a signalling NaN comes out quiet
//! (`x87_quiet_bits`, the one x87 helper left in the family).

use engine_core::abi::Unread;
use engine_core::ptr::{Field, Ptr};
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::x87::x87_step;
use engine_core::{entry, AbiFn};

pub mod accumulator;
pub mod accumulator_passes;
pub mod base_property;
pub mod batch;
pub mod batch_lists;
pub mod beam;
pub mod bolt;
pub mod bolt_effect;
pub mod bolt_property;
pub mod bound_pass;
pub mod bounded_effect;
pub mod branch;
pub mod bs_shader;
pub mod constant_map;
pub mod constants;
pub mod creators;
pub mod cube_camera;
pub mod cube_entries;
pub mod culling_node;
pub mod d3d_default_shader;
pub mod d3d_dx9_render_state;
pub mod d3d_dx9_textures;
pub mod d3d_fragment_shader;
pub mod d3d_geometry_buffers;
pub mod d3d_geometry_group;
pub mod d3d_hlsl_shaders;
pub mod d3d_index_buffers;
pub mod d3d_light_manager;
pub mod d3d_pass;
pub mod d3d_program_cache;
pub mod d3d_program_creators;
pub mod d3d_render_state;
pub mod d3d_render_state_group;
pub mod d3d_renderer_helpers;
pub mod d3d_renderer_lifecycle;
pub mod d3d_renderer_misc;
pub mod d3d_shader;
pub mod d3d_shader_declaration;
pub mod d3d_shader_factory;
pub mod d3d_shader_interface;
pub mod d3d_stage_state_pool;
pub mod d3d_static_geometry;
pub mod d3d_system_desc;
pub mod d3d_texture_data;
pub mod d3d_vb_blocks;
pub mod d3d_vertex_packers;
pub mod d3d_xenon_decl;
pub mod debug_passes;
pub mod decal;
pub mod decal_passes;
pub mod displacement;
pub mod displacement_pass;
pub mod distant;
pub mod distant_tree;
pub mod distant_tree_property;
pub mod dx9_renderer;
pub mod dx9_renderer_ops;
pub mod effect_base;
pub mod effect_node;
pub mod effect_parameters;
pub mod effect_passes;
pub mod effect_texture;
pub mod effects;
pub mod fog_effect;
pub mod fog_property;
pub mod fog_stages;
pub mod frond;
pub mod frond_maps;
pub mod geometry;
pub mod grass;
pub mod grass_passes;
pub mod grass_programs;
pub mod group_storage;
pub mod hair_passes;
pub mod hdr;
pub mod image_manager;
pub mod image_setup;
pub mod image_space;
pub mod layout;
pub mod leaf_programs;
pub mod lighting;
pub mod lighting_links;
pub mod lighting_programs;
pub mod lighting_slots;
pub mod lighting_textures;
pub mod loaders;
pub mod lod_geometry;
pub mod lod_maps;
pub mod lod_passes;
pub mod lod_stream;
pub mod manager;
pub mod materials;
pub mod menu_link;
pub mod menu_unpack;
pub mod misc;
pub mod node_factory;
pub mod noise_passes;
pub mod package;
pub mod particle_data;
pub mod particle_programs;
pub mod particle_property;
pub mod pass_list;
pub mod pass_reset;
pub mod pass_settings;
pub mod pass_storage;
pub mod passes_1x;
pub mod passes_2x;
pub mod post_process;
pub mod pp_lighting;
pub mod program_creator_hlsl;
pub mod program_factory;
pub mod projection;
pub mod property;
pub mod reloads;
pub mod render_targets;
pub mod render_workers;
pub mod rendered_group;
pub mod scissor_state;
pub mod screen_quad;
pub mod shader_base;
pub mod shader_data;
pub mod shader_flags;
mod shader_inline;
pub mod shader_slot;
pub mod shader_util;
pub mod shadow_maps;
pub mod shadow_programs;
pub mod shadow_rooms;
pub mod sky;
pub mod sky_blend;
pub mod sky_constants;
pub mod sky_programs;
pub mod sky_property;
pub mod software_renderer;
pub mod splatter;
pub mod splatter_property;
pub mod state;
pub mod static_pass;
pub mod tall_grass;
pub mod target_stack;
pub mod tasks;
pub mod texture_kinds;
pub mod texture_lists;
pub mod texture_pool;
pub mod texture_set;
pub mod textures;
pub mod tile;
pub mod tile_clone;
pub mod tile_maps;
pub mod tile_property;
pub mod tree_constants;
pub mod tree_pass;
pub mod tree_programs;
pub mod tree_property;
pub mod unlit;
pub mod unlit_shader;
pub mod unlit_slots;
pub mod unplaced_b_014;
pub mod unplaced_b_015;
pub mod unplaced_b_015_passes;
pub mod variants;
pub mod volume_fog;
pub mod water_delete;
pub mod water_fft;
pub mod water_init;
pub mod water_programs;
pub mod water_property;

use effects::forward_to_effect_0;
use geometry::{eye_pos_words, lights_words};

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(17);

/// `NV_TYPED=shader`. Past its speed gate (2026-11-08, together with the other five families of this crate: real
/// threads, the fixes preset, the same exe off and on, BAAB): Goodsprings 55.0 to 60.1 fps (+9.3%), the crowded
/// street at 2560x1440 8x AA 52.3 to 57.7 fps (+10.3%), the sky above it 117 to 134 fps (+14%). On unless
/// `NV_TYPED` says otherwise (`NV_TYPED=off` or `shader:off`).
pub static SHADER: Family = Family {
    name: "shader",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The guest address of element `i` of an array field, `stride` bytes apart.
#[inline(always)]
pub(crate) fn elem_addr<S, A>(p: Ptr<S>, f: Field<S, A>, i: u32, stride: u32) -> u32 {
    p.addr()
        .wrapping_add(f.off)
        .wrapping_add(i.wrapping_mul(stride))
}

/// The low byte of a word (a `bool` or `char` argument the exe pushes as a word).
#[inline(always)]
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn low8(word: u32) -> u8 {
    word as u8
}

// A step of main-thread code with a `double` operand (an exe constant, or a value a callee leaves in
// ST0): done in `f64` and rounded to a float once. The x87 rounds the exact result once at 24-bit
// precision; the `f64` rounds it to 53 bits first, which changes the float only where that lands
// exactly halfway between two floats.

/// `a * b` for a float and a `double` (`FMUL qword`, or ST0 times a float), rounded to a float once.
#[inline(always)]
pub(crate) fn mul_d(a: f32, b: f64) -> f32 {
    crate::anim_keys::narrow((x87_step(f64::from(a)) * b).value())
}

/// `a / b` for a float and a `double` (`FDIV qword`), rounded to a float once.
#[inline(always)]
pub(crate) fn div_d(a: f32, b: f64) -> f32 {
    crate::anim_keys::narrow((x87_step(f64::from(a)) / b).value())
}

/// `a + b` for a float and a `double` (`FADD qword`), rounded to a float once.
#[inline(always)]
pub(crate) fn add_d(a: f32, b: f64) -> f32 {
    crate::anim_keys::narrow((x87_step(f64::from(a)) + b).value())
}

/// `a - b` for a float and a `double` (`FSUB qword`), rounded to a float once.
#[inline(always)]
pub(crate) fn sub_d(a: f32, b: f64) -> f32 {
    crate::anim_keys::narrow((x87_step(f64::from(a)) - b).value())
}

/// The family's functions, by exe address.
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = vec![
        // The render state setters.
        entry!(0x00be_0b30, shader_base::construct_vertex(Ptr, Ptr) -> Ptr),
        entry!(0x00be_0c00, shader_base::make_path(Ptr, Ptr)),
        entry!(
            0x00be_0cf0,
            shader_base::setup_stage(Ptr, u32, u32, u32, bool)
        ),
        entry!(0x00be_0dc0, shader_base::compile(Ptr, Ptr, Ptr, u32)),
        entry!(0x00be_0f10, shader_base::destroy(Ptr)),
        entry!(0x00be_0fb0, shader_base::reset(Ptr, u32)),
        entry!(0x00be_1eb0, shader_base::include(u32, u32, u32, u32, Ptr, Ptr) -> u32),
        entry!(0x00be_2200, shader_base::construct(Ptr) -> Ptr),
        entry!(0x00e8_0420, decal_passes::setup(Ptr, u32)),
        entry!(0x00e8_04d0, decal_passes::new_pass(Ptr)),
        entry!(0x00bb_96f0, lighting_programs::load_vertex(Ptr)),
        entry!(0x00bb_a5d0, lighting_programs::load_pixel(Ptr)),
        entry!(0x00bb_b7f0, lighting_programs::release_passes(Ptr)),
        entry!(0x00bb_b820, lighting_programs::choose_pass(Ptr, u32, u32) -> Ret),
        entry!(
            0x00bb_c0a4,
            lighting_programs::setup_lights(Ptr, u32, Ptr, u32, Ptr, u32, u32, Ptr)
        ),
        entry!(
            0x00bb_c610,
            lighting_programs::clear_textures(Ptr, Ptr, u32)
        ),
        entry!(0x00bb_c640, lighting_programs::construct(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00bb_c9c0, lighting_programs::destroy(Ptr)),
        entry!(0x00bb_ce70, lighting_programs::load_passes(Ptr) -> bool),
        entry!(0x00bb_d0d0, lighting_programs::create() -> Ptr),
        entry!(0x00bb_d820, lighting_programs::setup_geometry(Ptr, Ptr, Ptr) -> u32),
        entry!(0x00bb_d880, lighting_programs::select_pass(u32)),
        entry!(0x00bb_dcd0, lighting_programs::bind_diffuse(Ptr, Ptr, Ptr)),
        entry!(0x00bb_dda0, lighting_programs::bind_normal(Ptr, Ptr, Ptr)),
        entry!(0x00bb_de20, lighting_programs::bind(Ptr, u32, Ptr, u32)),
        entry!(0x00bb_f5a0, lighting_programs::create_maps(Ptr)),
        entry!(0x00b7_1bf0, shadow_programs::load_vertex(Ptr)),
        entry!(0x00b7_4210, shadow_programs::load_pixel(Ptr)),
        entry!(0x00b7_8980, shadow_programs::load(Ptr)),
        entry!(0x00b7_8a40, shadow_programs::reload(Ptr)),
        entry!(0x00b7_8a70, shadow_programs::reset()),
        entry!(
            0x00b7_ad00,
            shadow_programs::setup_geometry(Ptr, u32, u32, u32)
        ),
        entry!(0x00b7_c850, shadow_programs::set_constants(u32, u32)),
        entry!(
            0x00b7_cb00,
            shadow_programs::set_light_constants(u32, u32, u32)
        ),
        entry!(0x00b7_ce30, shadow_programs::delete_pointers(u32)),
        entry!(0x00b7_ce90, shadow_programs::bind(Ptr, u32, u32, u32)),
        entry!(0x00b7_e430, shadow_programs::create_maps(Ptr)),
        entry!(0x00bb_41e0, tree_pass::update(Ptr, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00bb_2f50, tree_constants::set(Ptr, u32)),
        entry!(0x00bb_1c10, leaf_programs::destroy(Ptr)),
        entry!(0x00bb_1d40, leaf_programs::load_passes(Ptr)),
        entry!(
            0x00bb_1f60,
            leaf_programs::update_pipeline(Ptr, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00bb_2580, leaf_programs::bind(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00bb_2a00, leaf_programs::construct(Ptr) -> Ptr),
        entry!(0x00bb_2be0, leaf_programs::reload(Ptr)),
        entry!(0x00bb_2c00, leaf_programs::create() -> Ptr),
        entry!(0x00bb_2d10, leaf_programs::create_maps(Ptr)),
        entry!(0x00b6_0790, grass_passes::passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ba_a570, grass_programs::destroy(Ptr)),
        entry!(0x00ba_afc0, grass_programs::load(Ptr)),
        entry!(0x00ba_c160, grass_programs::setup_pass(Ptr)),
        entry!(0x00ba_c8b0, grass_programs::reload(Ptr)),
        entry!(0x00ba_cd00, grass_programs::construct(Ptr, Ptr) -> Ptr),
        entry!(0x00ba_cf00, grass_programs::create() -> Ptr),
        entry!(0x00ba_d060, grass_programs::load_passes(Ptr) -> bool),
        entry!(0x00ba_d100, grass_programs::create_maps(Ptr)),
        entry!(
            0x00bb_7170,
            distant_tree_property::construct(
                Ptr<distant_tree_property::BSDistantTreeShaderProperty>,
            ) -> Ptr<
                distant_tree_property::BSDistantTreeShaderProperty,
            >
        ),
        entry!(0x00bb_6030, tree_programs::max_instances() -> u32),
        entry!(0x00bb_6060, tree_programs::load(Ptr)),
        entry!(0x00bb_62b0, tree_programs::select_pass(Ptr, u32) -> Ret),
        entry!(0x00bb_6300, tree_programs::destroy(Ptr)),
        entry!(0x00bb_64a0, tree_programs::load_passes(Ptr) -> bool),
        entry!(0x00bb_66b0, tree_programs::reload(Ptr) -> bool),
        entry!(0x00bb_66c0, tree_programs::set_constants(Ptr, u32)),
        entry!(0x00bb_6700, tree_programs::fade(Ptr, u32)),
        entry!(0x00bb_6a80, tree_programs::setup_geometry(Ptr, Ptr)),
        entry!(0x00bb_6b60, tree_programs::choose_pass(Ptr, Ptr)),
        entry!(0x00bb_6b90, tree_programs::copy_instances(Ptr, Ptr)),
        entry!(0x00bb_6c30, tree_programs::construct(Ptr, Ptr) -> Ptr),
        entry!(0x00bb_6e30, tree_programs::create() -> Ptr),
        entry!(0x00bb_6f40, tree_programs::create_maps(Ptr)),
        entry!(0x00b5_87c0, lod_geometry::cached_geometry(Ptr) -> u32),
        entry!(0x00b8_1730, shader_slot::apply(Ptr)),
        entry!(0x00bb_79e0, menu_link::post_link(Ptr, u32)),
        entry!(
            0x00ba_6e00,
            particle_data::init(Ptr<particle_data::Particles>, f32)
        ),
        entry!(
            0x00ba_71d0,
            particle_data::emit_second(Ptr<particle_data::Particles>, u32)
        ),
        entry!(0x00ba_73a0, particle_data::instance_index() -> u32),
        entry!(
            0x00ba_7420,
            particle_data::update_geometry(
                Ptr<layout::BSShaderProperty>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> u32
        ),
        entry!(
            0x00ba_74a0,
            particle_data::copy_streams(Ptr<particle_data::Particles>, u32)
        ),
        entry!(
            0x00ba_7860,
            particle_data::emit_first(Ptr<particle_data::Particles>, u32)
        ),
        entry!(
            0x00ba_7b60,
            particle_data::update(Ptr<particle_data::Particles>, f32, u8, u8)
        ),
        entry!(
            0x00ba_7df0,
            particle_data::destroy(Ptr<particle_data::Particles>)
        ),
        entry!(
            0x00ba_7f20,
            particle_data::viewer_strings(Ptr<particle_data::Particles>, u32)
        ),
        entry!(
            0x00ba_7f70,
            particle_data::construct(
                Ptr<particle_data::Particles>,
            ) -> Ptr<particle_data::Particles>
        ),
        entry!(
            0x00ba_8270,
            particle_data::delete(
                Ptr<particle_data::Particles>,
                u8,
            ) -> Ptr<particle_data::Particles>
        ),
        entry!(
            0x00ba_82a0,
            particle_data::clone_property(Ptr<particle_data::Particles>, u32) -> u32
        ),
        entry!(
            0x00ba_8320,
            particle_data::collect_geometry(Ptr<particle_data::Particles>, u32)
        ),
        entry!(
            0x00ba_8480,
            particle_data::collect_target(Ptr<particle_data::Particles>, u32)
        ),
        entry!(
            0x00ba_8560,
            particle_data::collect_targets(Ptr<particle_data::Particles>, u32)
        ),
        entry!(0x00ba_5740, particle_programs::destroy(Ptr)),
        entry!(0x00ba_59e0, particle_programs::setup_pass(Ptr)),
        entry!(
            0x00ba_5de0,
            particle_programs::setup_geometry(Ptr, Ptr, u32)
        ),
        entry!(0x00ba_5e60, particle_programs::bind(Ptr, Ptr)),
        entry!(0x00ba_5ee0, particle_programs::update(Ptr, Ptr)),
        entry!(0x00ba_6240, particle_programs::clear(Ptr, Ptr)),
        entry!(0x00ba_6290, particle_programs::stop(u32, u32)),
        entry!(0x00ba_63a0, particle_programs::load_pass(Ptr) -> bool),
        entry!(
            0x00ba_63e0,
            particle_programs::additional_data(
                Ptr<particle_programs::NiAdditionalGeometryData>,
                u16,
                u32,
            )
                -> Ptr<particle_programs::NiAdditionalGeometryData>
        ),
        entry!(0x00ba_64e0, particle_programs::geometry() -> u32),
        entry!(0x00ba_68d0, particle_programs::start(u32, u32) -> u32),
        entry!(0x00ba_69f0, particle_programs::create_maps(Ptr)),
        entry!(0x00b8_a480, sky_constants::set_constants(Ptr)),
        entry!(
            0x00ba_e930,
            sky_blend::set_texture(Ptr<sky::SkyShaderProperty>, u32)
        ),
        entry!(0x00b8_74f0, sky_programs::load(Ptr)),
        entry!(0x00b8_84b0, sky_programs::setup(Ptr)),
        entry!(0x00b8_8670, sky_programs::destroy(Ptr)),
        entry!(0x00b8_87c0, sky_programs::load_passes(Ptr) -> bool),
        entry!(0x00b8_9960, sky_programs::reload(Ptr) -> bool),
        entry!(0x00b8_9970, sky_programs::bind(Ptr) -> bool),
        entry!(0x00b8_99a0, sky_programs::create_maps(u32)),
        entry!(0x00b8_a1f0, sky_programs::construct(Ptr) -> Ptr),
        entry!(0x00b8_a390, sky_programs::create() -> Ptr),
        entry!(0x00b8_24b0, water_programs::destroy(Ptr)),
        entry!(0x00b8_27c0, water_programs::load(Ptr)),
        entry!(0x00b8_3dd0, water_programs::load_passes(Ptr) -> bool),
        entry!(0x00b8_61c0, water_programs::reload(Ptr) -> bool),
        entry!(0x00b8_61d0, water_programs::setup(Ptr) -> bool),
        entry!(0x00b8_6bd0, water_programs::construct(Ptr) -> Ptr),
        entry!(0x00b8_6de0, water_programs::create() -> Ptr),
        entry!(0x00b8_6f20, water_programs::create_maps(Ptr)),
        entry!(0x00ba_1250, water_fft::free_texture_memory(Ptr)),
        entry!(0x00ba_12d0, water_fft::destroy(Ptr)),
        entry!(0x00ba_13b0, water_fft::active(Ptr, u32) -> bool),
        entry!(0x00ba_13d0, water_fft::random(f32, f32) -> f32),
        entry!(0x00ba_1480, water_fft::spectrum(Ptr, f32, f32) -> f32),
        entry!(0x00ba_15e0, water_fft::construct(Ptr) -> Ptr),
        entry!(0x00ba_1770, water_fft::setup(Ptr, u32, u32)),
        entry!(0x00ba_1ac0, water_fft::fill_utility(Ptr, u32, u32)),
        entry!(0x00ba_1f20, water_fft::copy_spectrum(Ptr, Ptr)),
        entry!(0x00ba_20e0, water_fft::update_constants(Ptr)),
        entry!(0x00ba_2590, water_fft::update_buffers(Ptr)),
        entry!(0x00ba_26f0, water_fft::initialize(Ptr)),
        entry!(0x00ba_2760, water_fft::render(Ptr, u32, u32, u32, u32)),
        entry!(0x00ba_11e0, water_delete::delete(Ptr, u8) -> Ptr),
        entry!(
            0x00ba_0900,
            displacement_pass::render(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x00ba_02f0, displacement::construct(Ptr) -> Ptr),
        entry!(0x00ba_0400, displacement::destroy(Ptr)),
        entry!(0x00ba_04c0, displacement::setup(Ptr, u32, u32)),
        entry!(0x00bb_7530, menu_unpack::render(Ptr, u32, u32, u32, u32)),
        entry!(0x00ba_d400, hdr::destroy(Ptr)),
        entry!(0x00ba_d4a0, hdr::clear_adapted_light()),
        entry!(0x00ba_d500, hdr::construct(Ptr) -> Ptr),
        entry!(0x00ba_d580, hdr::setup(Ptr, u32, u32)),
        entry!(0x00ba_db90, hdr::render(Ptr, u32, u32, u32, u32)),
        entry!(0x00b9_b400, noise_passes::seed(Ptr, u32)),
        entry!(0x00b9_b450, noise_passes::destroy(Ptr)),
        entry!(0x00b9_b540, noise_passes::update(Ptr, u32, u32, u32, u32)),
        entry!(0x00b9_b7f0, noise_passes::active(Ptr)),
        entry!(0x00b9_b830, noise_passes::construct(Ptr) -> Ptr),
        entry!(0x00b9_b950, noise_passes::setup(Ptr, u32, u32)),
        entry!(0x00b9_bac0, noise_passes::render(Ptr, u32) -> bool),
        entry!(0x00b9_84f0, scissor_state::enable(u8, i32)),
        entry!(0x00b9_7900, image_setup::render_chain(Ptr, u32, Ptr, Ptr)),
        entry!(0x00b9_7a80, image_setup::construct(Ptr) -> Ptr),
        entry!(0x00b9_7c10, image_setup::initialize()),
        entry!(0x00b9_7d20, image_setup::scissor(u32, u32, u32, u32, i32)),
        entry!(0x00b8_ad00, image_manager::endian(Ptr)),
        entry!(0x00b8_ad70, image_manager::reset()),
        entry!(0x00b8_b1c0, image_manager::project(u32, u32, u32)),
        entry!(
            0x00b8_b760,
            image_manager::radial_blur(Ptr, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00b8_b7d0,
            image_manager::depth_blur(Ptr, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00b8_b8d0,
            image_manager::set_parameters(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x00b8_bb70, image_manager::set_distance(u32, u32, u32)),
        entry!(0x00b8_bc80, image_manager::set_flags(Ptr)),
        entry!(0x00b8_c170, image_manager::init_geometry(Ptr)),
        entry!(
            0x00b8_c3b0,
            image_manager::partial_screen(Ptr, u32, u32, u32)
        ),
        entry!(
            0x00b8_c730,
            image_manager::render_effect(Ptr, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00b8_c830,
            image_manager::render_second(Ptr, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00b8_c980,
            image_manager::render_pair(Ptr, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00b9_4520, image_manager::build_effects(Ptr)),
        entry!(
            0x00b9_7550,
            image_manager::render_indexed(Ptr, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00b9_75f0,
            image_manager::render_indexed_pair(Ptr, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00b9_7690, image_manager::destroy(Ptr)),
        entry!(0x00b9_77d0, image_manager::initialize(Ptr)),
        entry!(0x00b9_8e20, batch_lists::push_front(Ptr, Ptr)),
        entry!(
            0x00b9_98e0,
            batch_lists::reset(Ptr<engine_core::types::NiTPointerList>) -> u32
        ),
        entry!(0x00b9_98f0, batch_lists::clear(Ptr)),
        entry!(0x00b9_9b70, batch_lists::delete(Ptr, u32) -> Ptr),
        entry!(0x00b9_9bb0, batch_lists::destroy(Ptr) -> u32),
        entry!(0x00b9_a410, batch_lists::destroy_group(Ptr)),
        entry!(0x00b9_a530, batch_lists::construct_lists(Ptr) -> Ptr),
        entry!(0x00b9_a560, batch_lists::construct_list(Ptr, u32) -> Ptr),
        entry!(
            0x00b9_a5b0,
            batch_lists::construct_group(
                Ptr<batch_lists::BSBatchRenderer>,
                u32,
                i32,
            ) -> Ptr<batch_lists::BSBatchRenderer>
        ),
        entry!(
            0x00b9_aa80,
            batch_lists::destroy_renderer(Ptr<batch_lists::BSBatchRenderer>)
        ),
        entry!(
            0x00b9_ac80,
            batch_lists::start_grouping(Ptr<batch_lists::BSBatchRenderer>, Ptr, u8, Ptr, u8)
        ),
        entry!(
            0x00b9_aec0,
            batch_lists::stop_grouping(Ptr<batch_lists::BSBatchRenderer>)
        ),
        entry!(0x00b6_68b0, group_storage::construct(Ptr) -> Ptr),
        entry!(0x00b6_4d60, bound_pass::update(Ptr)),
        entry!(0x00b6_1980, pass_storage::find(u32) -> u32),
        entry!(0x00b6_2bd0, pass_storage::allocate_group(u32, u32, u32, u32, u32) -> u32),
        entry!(
            0x00b6_2de0,
            pass_storage::allocate_pass(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00b6_3090,
            accumulator_passes::stop_grouping(Ptr<accumulator_passes::BSShaderAccumulator>)
        ),
        entry!(0x00b6_3420, accumulator_passes::create_tree() -> u32),
        entry!(
            0x00b6_3500,
            accumulator_passes::start_grouping(
                Ptr<accumulator_passes::BSShaderAccumulator>,
                u32,
                u32,
            )
        ),
        entry!(
            0x00b6_3540,
            accumulator_passes::collect_query(Ptr<accumulator_passes::BSShaderAccumulator>, u32)
        ),
        entry!(
            0x00b6_3620,
            accumulator_passes::render_groups(Ptr<accumulator_passes::BSShaderAccumulator>)
        ),
        entry!(
            0x00b6_3b10,
            accumulator_passes::find_group(
                Ptr<accumulator_passes::BSShaderAccumulator>,
                u32,
            ) -> bool
        ),
        entry!(
            0x00b6_3b90,
            accumulator_passes::reset_groups(Ptr<accumulator_passes::BSShaderAccumulator>, u32)
        ),
        entry!(0x00b6_3bf0, accumulator_passes::add_group(u32, u32)),
        entry!(0x00b6_3c60, accumulator_passes::release_groups(Ptr) -> u32),
        entry!(0x00b6_3d10, accumulator_passes::return_fog_texture(Ptr)),
        entry!(
            0x00b6_3d60,
            accumulator_passes::init_room(Ptr<engine_core::types::NiTPointerMap>)
        ),
        entry!(
            0x00b6_3d80,
            accumulator_passes::destroy_room(Ptr<engine_core::types::NiTPointerMap>)
        ),
        entry!(0x00b6_3df0, accumulator_passes::release_room(u32, u32)),
        entry!(
            0x00b6_3e30,
            accumulator_passes::delete_room(
                Ptr<engine_core::types::NiTPointerMap>,
                u32,
            ) -> Ptr<engine_core::types::NiTPointerMap>
        ),
        entry!(
            0x00b6_3f90,
            accumulator_passes::register_mode_13(
                Ptr<accumulator_passes::BSShaderAccumulator>,
                u32,
                u32,
                u32,
                u32,
            ) -> bool
        ),
        entry!(0x00b6_4440, accumulator_passes::register_depth(u32, u32, u32, u32, u32) -> bool),
        entry!(0x00b6_4490, accumulator_passes::register_color(u32, u32, u32, u32, u32) -> bool),
        entry!(0x00b6_44b0, accumulator_passes::register_normal(u32, u32, u32, u32, u32) -> bool),
        entry!(
            0x00b6_4530,
            accumulator_passes::apply_mode(Ptr<accumulator_passes::BSShaderAccumulator>)
        ),
        entry!(
            0x00b6_4570,
            accumulator_passes::normals(
                Ptr<accumulator_passes::BSShaderAccumulator>,
                u32,
                u32,
            ) -> bool
        ),
        entry!(
            0x00b6_4a00,
            accumulator_passes::render_group(
                Ptr<accumulator_passes::BSShaderAccumulator>,
                u32,
                u32,
            )
        ),
        entry!(
            0x00b6_4bf0,
            accumulator_passes::sun_occlusion(
                Ptr<accumulator_passes::BSShaderAccumulator>,
                u32,
                u32,
                u32,
            )
        ),
        entry!(
            0x00b6_51e0,
            accumulator_passes::draw_scene(
                Ptr<accumulator_passes::BSShaderAccumulator>,
                u32,
                u32,
            ) -> u32
        ),
        entry!(
            0x00b6_5550,
            accumulator_passes::register_object(
                Ptr<accumulator_passes::BSShaderAccumulator>,
                u32,
                u32,
                u32,
            )
        ),
        entry!(
            0x00b6_5570,
            accumulator_passes::remove_all(Ptr<accumulator_passes::BSShaderAccumulator>)
        ),
        entry!(
            0x00b6_55b0,
            accumulator_passes::clear_volumes(Ptr<accumulator_passes::BSShaderAccumulator>)
        ),
        entry!(
            0x00b6_5660,
            accumulator_passes::clear_caches(Ptr<accumulator_passes::BSShaderAccumulator>)
        ),
        entry!(0x00b6_56b0, accumulator_passes::destroy_cache(Ptr) -> u32),
        entry!(
            0x00b6_56e0,
            accumulator_passes::destroy(Ptr<accumulator_passes::BSShaderAccumulator>)
        ),
        entry!(
            0x00b6_5dc0,
            accumulator_passes::render_mode(Ptr<accumulator_passes::BSShaderAccumulator>)
        ),
        entry!(
            0x00b6_5ec0,
            accumulator_passes::add_pass(Ptr<accumulator_passes::BSShaderAccumulator>)
        ),
        entry!(
            0x00b6_5f60,
            accumulator_passes::add_reference(
                Ptr<accumulator_passes::BSShaderAccumulator>,
                u32,
                u32,
                u8,
            )
        ),
        entry!(
            0x00b6_6050,
            accumulator_passes::remove_reference(Ptr<accumulator_passes::BSShaderAccumulator>, u32)
        ),
        entry!(
            0x00b6_60d0,
            accumulator_passes::construct(
                Ptr<accumulator_passes::BSShaderAccumulator>,
                u32,
                u32,
                u32,
            )
                -> Ptr<accumulator_passes::BSShaderAccumulator>
        ),
        entry!(
            0x00b5_b610,
            shadow_rooms::clip_edge(
                Ptr<layout::ShadowSceneNode>,
                u32,
                u32,
                u32,
                Ptr,
                Ptr,
                Ptr,
                u32,
                u32,
                u32,
                u32,
            ) -> f32
        ),
        entry!(
            0x00b5_c7d0,
            shadow_rooms::viewer_strings(Ptr<layout::ShadowSceneNode>, Ptr)
        ),
        entry!(
            0x00b5_e0f0,
            shadow_rooms::construct(Ptr<layout::ShadowSceneNode>) -> Ptr<layout::ShadowSceneNode>
        ),
        entry!(
            0x00b5_f170,
            shadow_rooms::visit_rooms(Ptr<layout::ShadowSceneNode>, u32, u32, u32, u32)
        ),
        entry!(0x00b5_aa00, shader_flags::pack(Ptr) -> u32),
        entry!(0x00b5_95b0, projection::destroy_entries(Ptr)),
        entry!(0x00b5_96a0, projection::insert(Ptr, u32, Ptr, u32) -> u32),
        entry!(0x00b5_9890, projection::clear()),
        entry!(0x00b5_9940, projection::update_entries()),
        entry!(
            0x00b5_9ae0,
            projection::append(u32, u32, u32, Ptr, u32, u32, u32)
        ),
        entry!(0x00b5_9c20, projection::destroy(Ptr)),
        entry!(0x00b5_9cb0, projection::update(Ptr, u32) -> bool),
        entry!(0x00b5_9d10, projection::active(Ptr) -> u32),
        entry!(0x00b5_9d30, projection::project(Ptr, Ptr, Ptr)),
        entry!(0x00b5_a110, projection::destroy_pair(Ptr)),
        entry!(0x00b5_a220, projection::update_pair(Ptr, u32) -> bool),
        entry!(0x00b5_a340, projection::borrow(Ptr, u32)),
        entry!(0x00b5_a3a0, projection::give_back(Ptr)),
        entry!(0x00b5_a3f0, projection::active_pair(Ptr) -> u32),
        entry!(0x00b5_a410, projection::construct(Ptr) -> Ptr),
        entry!(0x00b5_a4a0, projection::setup(Ptr, u32, u32)),
        entry!(0x00b5_a590, projection::construct_pair(Ptr) -> Ptr),
        entry!(0x00b5_a720, projection::setup_pair(Ptr, u32, u32)),
        entry!(
            0x00b5_a8c0,
            projection::unused(Ptr, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00b6_dd00, texture_lists::trim(Ptr, u32, u8)),
        entry!(0x00b6_dd80, texture_lists::construct(Ptr) -> Ptr),
        entry!(0x00b6_e110, texture_lists::by_kind(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00b6_e450, texture_lists::warm_up(Ptr, u32)),
        entry!(0x00b6_ee70, texture_lists::resize(Ptr, u32, u32)),
        entry!(0x00b6_f0b0, texture_lists::destroy(Ptr)),
        entry!(0x00b6_f460, texture_lists::link(Ptr, u32)),
        entry!(0x00b6_f470, texture_lists::enabled(Ptr) -> u32),
        entry!(0x00b6_f480, texture_lists::update(Ptr, u32)),
        entry!(0x00b6_c130, texture_kinds::free_blocks()),
        entry!(0x00b6_c1a0, texture_kinds::width(Ptr) -> u32),
        entry!(0x00b6_c1d0, texture_kinds::height(Ptr) -> u32),
        entry!(0x00b6_c200, texture_kinds::samples(i32) -> u32),
        entry!(
            0x00b6_c2c0,
            texture_kinds::describe(Ptr, u32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00b6_d130, texture_kinds::release(Ptr)),
        entry!(0x00b6_d170, texture_kinds::make_target(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00b6_d370, texture_kinds::acquire(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00b6_d5e0, texture_pool::borrow(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00b6_da10, texture_pool::give_back(Ptr, Ptr)),
        entry!(0x00b6_b2a0, rendered_group::begin(Ptr, u32, u32) -> u8),
        entry!(0x00bd_3000, frond_maps::create_maps(Ptr)),
        entry!(0x00bd_2730, frond::load(Ptr)),
        entry!(0x00bd_2b60, frond::construct(Ptr) -> Ptr),
        entry!(0x00bd_2c40, frond::destroy(Ptr)),
        entry!(0x00bd_2d50, frond::load_pass(Ptr)),
        entry!(0x00bd_2e70, frond::create() -> Ptr),
        entry!(0x00bc_aff0, tile_maps::create_maps(Ptr)),
        entry!(0x00bc_3e40, hair_passes::passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(
            0x00bc_1b90,
            bolt_property::setup_geometry(Ptr<bolt_property::BoltShaderProperty>, u32) -> u32
        ),
        entry!(
            0x00bc_1ba0,
            bolt_property::shift_segments(Ptr<bolt_property::BoltShaderProperty>, f32)
        ),
        entry!(
            0x00bc_1c10,
            bolt_property::cut_back(Ptr<bolt_property::BoltShaderProperty>, i32) -> i32
        ),
        entry!(
            0x00bc_1c70,
            bolt_property::drop_front(Ptr<bolt_property::BoltShaderProperty>, i32)
        ),
        entry!(
            0x00bc_1cc0,
            bolt_property::timed_drop(Ptr<bolt_property::BoltShaderProperty>, f32, f32)
        ),
        entry!(
            0x00bc_1d40,
            bolt_property::construct(
                Ptr<bolt_property::BoltShaderProperty>,
            ) -> Ptr<bolt_property::BoltShaderProperty>
        ),
        entry!(
            0x00bc_1fa0,
            bolt_property::destroy(Ptr<bolt_property::BoltShaderProperty>)
        ),
        entry!(
            0x00bc_2020,
            bolt_property::clone_property(Ptr<bolt_property::BoltShaderProperty>, u32) -> u32
        ),
        entry!(
            0x00bc_20a0,
            bolt_property::place_segment(
                Ptr<bolt_property::BoltShaderProperty>,
                i32,
                i32,
                i32,
                i32,
            )
        ),
        entry!(
            0x00bc_2360,
            bolt_property::reset(Ptr<bolt_property::BoltShaderProperty>)
        ),
        entry!(
            0x00bc_2510,
            bolt_property::delete(
                Ptr<bolt_property::BoltShaderProperty>,
                u8,
            ) -> Ptr<bolt_property::BoltShaderProperty>
        ),
        entry!(
            0x00bc_2540,
            bolt_property::passes(
                Ptr<bolt_property::BoltShaderProperty>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> u32
        ),
        entry!(
            0x00bc_2590,
            bolt_property::grow(Ptr<bolt_property::BoltShaderProperty>, i32)
        ),
        entry!(
            0x00bc_2660,
            bolt_property::grow_by_distance(Ptr<bolt_property::BoltShaderProperty>, f32, f32)
        ),
        entry!(
            0x00bc_2740,
            bolt_property::update(Ptr<bolt_property::BoltShaderProperty>, f32, f32, f32, u32)
        ),
        entry!(
            0x00bc_28b0,
            bolt_property::dispatch(Ptr<bolt_property::BoltShaderProperty>, f32, f32, f32, u32)
        ),
        entry!(
            0x00bc_28f0,
            bolt_property::viewer_strings(Ptr<bolt_property::BoltShaderProperty>, u32)
        ),
        entry!(0x00bc_0b70, bolt::segment_indices() -> u32),
        entry!(0x00bc_0c90, bolt::construct(Ptr, Ptr) -> Ptr),
        entry!(0x00bc_0f80, bolt::destroy(Ptr)),
        entry!(0x00bc_10e0, bolt::create() -> Ptr),
        entry!(0x00bc_1210, bolt::setup_pass(Ptr)),
        entry!(0x00bc_1470, bolt::stop(u32, u32)),
        entry!(0x00bc_1570, bolt::load_pass(Ptr) -> bool),
        entry!(0x00bc_15a0, bolt::geometry() -> u32),
        entry!(0x00bc_18d0, bolt::start(u32) -> u32),
        entry!(0x00bc_1950, bolt::create_maps(Ptr)),
        entry!(0x00b6_abb0, water_init::construct(Ptr) -> Ptr),
        entry!(0x00b6_9e10, water_property::visit_textures(Ptr, u32, u32)),
        entry!(0x00b6_9f30, water_property::second_pass(Ptr, u32) -> u32),
        entry!(0x00b6_9ff0, water_property::passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00b6_a520, water_property::destroy(Ptr)),
        entry!(0x00b6_a670, water_property::viewer_strings(Ptr, u32)),
        entry!(0x00b6_a6c0, water_property::copy_members(Ptr, u32, u32)),
        entry!(0x00b6_ab20, water_property::clone_property(Ptr, u32)),
        entry!(0x0065_03b0, shader_util::update_bounds(Ptr)),
        entry!(0x00b6_b910, shader_util::wireframe(Ptr, u32)),
        entry!(0x00b6_b940, shader_util::pixels(u32)),
        entry!(0x00b6_ba70, shader_util::init_sdm()),
        entry!(0x00b6_bb30, shader_util::fade_alpha(Ptr, f32)),
        entry!(0x00b6_bbd0, shader_util::sample_texture(u32, u32) -> u32),
        entry!(0x00b6_bee0, shader_util::accumulate_scene(u32, u32, Ptr)),
        entry!(0x00b6_bfc0, shader_util::accumulate_list(u32, Ptr, Ptr)),
        entry!(0x00bd_84b0, cube_entries::click(Ptr, u32)),
        entry!(0x00bd_8550, cube_entries::append(Ptr, u32, u32) -> u32),
        entry!(0x00bd_85b0, cube_entries::remove(Ptr, u32) -> u16),
        entry!(0x00bd_8670, cube_entries::remove_word(Ptr, u32) -> u16),
        entry!(0x00bd_86a0, cube_entries::set_settings(Ptr, u32)),
        entry!(0x00bd_8750, cube_entries::update_bound(Ptr)),
        entry!(0x00bd_8a70, cube_entries::clear(Ptr)),
        entry!(0x00bd_8ae0, cube_entries::construct(Ptr, u32, u32, u32, u8) -> Ptr),
        entry!(0x00bd_8f90, cube_entries::destroy(Ptr)),
        entry!(0x00bd_9120, cube_entries::construct_word(Ptr) -> Ptr),
        entry!(0x00bd_7200, cube_camera::set_face(Ptr, u32)),
        entry!(0x00bd_74a0, cube_camera::destroy(Ptr)),
        entry!(0x00bd_7620, cube_camera::accumulate(Ptr, u32)),
        entry!(0x00bd_77c0, cube_camera::render_faces(Ptr)),
        entry!(0x00bd_7bb0, cube_camera::render_selected(Ptr, u32)),
        entry!(0x00bd_8290, cube_camera::construct(Ptr, u32) -> Ptr),
        entry!(0x00bd_5d70, bounded_effect::append(Ptr, u32, u32) -> u32),
        entry!(0x00bd_5dd0, bounded_effect::set_center(Ptr, u32)),
        entry!(0x00bd_5e40, bounded_effect::update_bound(Ptr)),
        entry!(0x00bd_6150, bounded_effect::clear(Ptr)),
        entry!(0x00bd_6190, bounded_effect::construct_entries(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00bd_6570, bounded_effect::destroy_entries(Ptr)),
        entry!(0x00bd_66c0, bounded_effect::update(Ptr, u32) -> bool),
        entry!(0x00bd_6980, bounded_effect::borrow(Ptr, u32)),
        entry!(0x00bd_6a30, bounded_effect::release(Ptr)),
        entry!(0x00bd_6ab0, bounded_effect::active(Ptr) -> bool),
        entry!(0x00bd_6ae0, bounded_effect::resize(Ptr, u32)),
        entry!(0x00bd_6bb0, bounded_effect::setup(Ptr, Ptr, u32)),
        entry!(0x00bd_6ec0, bounded_effect::construct_base(Ptr) -> Ptr),
        entry!(0x00bd_6f30, bounded_effect::destroy_base(Ptr)),
        entry!(0x00bd_6fc0, bounded_effect::destroy(Ptr)),
        entry!(0x00bd_7120, bounded_effect::construct(Ptr) -> Ptr),
        entry!(0x00bd_5a60, lod_maps::create_maps(Ptr)),
        entry!(0x00bd_4d30, lod_passes::create_branch_maps(Ptr)),
        entry!(0x00bd_4ed0, lod_passes::bind(Ptr)),
        entry!(0x00bd_4f30, lod_passes::load(Ptr)),
        entry!(0x00bd_5330, lod_passes::destroy(Ptr)),
        entry!(0x00bd_5490, lod_passes::setup_pass(Ptr)),
        entry!(0x00bd_5670, lod_passes::construct(Ptr, Ptr) -> Ptr),
        entry!(0x00bd_5920, lod_passes::create() -> Ptr),
        entry!(0x00bd_5a40, lod_passes::load_pass(Ptr) -> bool),
        entry!(0x00bd_3270, branch::setup_constants(Ptr, u32) -> u32),
        entry!(0x00bd_3280, branch::load_vertex(Ptr)),
        entry!(0x00bd_3c60, branch::load_pixel(Ptr)),
        entry!(0x00bd_3f80, branch::load(Ptr)),
        entry!(0x00bd_3fc0, branch::setup_geometry(Ptr, Ptr) -> bool),
        entry!(0x00bd_4000, branch::load_table(Ptr)),
        entry!(0x00bd_44c0, branch::construct(Ptr, Ptr) -> Ptr),
        entry!(0x00bd_4570, branch::destroy(Ptr)),
        entry!(0x00bd_46a0, branch::reset(Ptr) -> bool),
        entry!(0x00bd_4750, branch::create() -> Ptr),
        entry!(0x00bd_16f0, debug_passes::load(Ptr)),
        entry!(0x00bd_1940, debug_passes::reload(Ptr)),
        entry!(0x00bd_1950, debug_passes::construct(Ptr) -> Ptr),
        entry!(0x00bd_1ab0, debug_passes::destroy(Ptr)),
        entry!(0x00bd_1c50, debug_passes::bind_texture(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00bd_1cf0, debug_passes::select_target(Ptr, Ptr)),
        entry!(0x00bd_20e0, debug_passes::load_passes(Ptr) -> bool),
        entry!(0x00bd_22c0, debug_passes::set_texture(Ptr, Ptr)),
        entry!(0x00bd_23f0, debug_passes::create() -> Ptr),
        entry!(0x00bd_24c0, debug_passes::initialize(Ptr) -> bool),
        entry!(0x00bc_5450, fog_stages::stop(Ptr) -> u8),
        entry!(0x00bc_5510, fog_stages::setup(Ptr) -> bool),
        entry!(0x00bc_5320, volume_fog::reset(Ptr)),
        entry!(0x00bc_58a0, volume_fog::construct(Ptr) -> Ptr),
        entry!(0x00bc_59b0, volume_fog::create() -> Ptr),
        entry!(0x00bc_4340, beam::create_property() -> u32),
        entry!(0x00bc_43b0, beam::clone_property(Ptr, u32) -> u32),
        entry!(0x00bc_4460, beam::viewer_strings(Ptr, u32)),
        entry!(0x00bc_45d0, beam::setup_geometry(Ptr, u32) -> bool),
        entry!(0x00bc_4610, beam::clear_global()),
        entry!(0x00bc_4640, beam::reset(Ptr)),
        entry!(0x00bc_4680, beam::compile(Ptr)),
        entry!(0x00bc_4830, beam::construct(Ptr, Ptr) -> Ptr),
        entry!(0x00bc_49a0, beam::destroy(Ptr)),
        entry!(0x00bc_4af0, beam::create() -> Ptr),
        entry!(0x00bc_4c00, beam::create_pass(Ptr)),
        entry!(0x00bc_4ea0, beam::setup(Ptr) -> bool),
        entry!(0x00bc_4ed0, beam::create_maps(Ptr)),
        entry!(0x00bc_5070, beam::load_fog_vertex(Ptr)),
        entry!(0x00bc_51a0, beam::load_fog_pixel(Ptr)),
        entry!(0x00bc_52f0, beam::bind_fog_passes(Ptr)),
        entry!(0x00bc_2960, culling_node::flush()),
        entry!(0x00bc_2980, culling_node::construct(Ptr) -> Ptr),
        entry!(0x00bc_29c0, culling_node::viewer_strings(Ptr, u32)),
        entry!(0x00bc_29e0, culling_node::delete(Ptr, u32) -> Ptr),
        entry!(0x00bc_2a30, culling_node::clone_node(Ptr, u32) -> Ptr),
        entry!(0x00bc_2ae0, culling_node::cull(Ptr, u32)),
        entry!(0x00bc_0360, bolt_effect::destroy(Ptr)),
        entry!(0x00bc_0500, bolt_effect::release_textures(Ptr)),
        entry!(0x00bc_0550, bolt_effect::supply(Ptr, u32) -> bool),
        entry!(0x00bc_0600, bolt_effect::construct(Ptr) -> Ptr),
        entry!(0x00bc_06c0, bolt_effect::setup(Ptr, Ptr, u32)),
        entry!(0x00bc_0940, bolt_effect::clear_global()),
        entry!(0x00bc_0970, bolt_effect::reset(Ptr)),
        entry!(0x00bc_09b0, bolt_effect::compile(Ptr)),
        entry!(0x00bc_0b40, bolt_effect::segment_count() -> u32),
        entry!(0x00bb_8250, fog_effect::delete_property(Ptr, u32) -> Ptr),
        entry!(0x00bb_8280, fog_effect::clone_property(Ptr, u32) -> u32),
        entry!(0x00bb_8300, fog_effect::viewer_strings(Ptr, u32)),
        entry!(0x00bb_83d0, fog_effect::destroy(Ptr)),
        entry!(0x00bb_8590, fog_effect::release_textures(Ptr)),
        entry!(0x00bb_85e0, fog_effect::supply(Ptr, u32) -> bool),
        entry!(0x00bb_8890, fog_effect::render(Ptr, u32, u32, u32, u32)),
        entry!(0x00bb_8900, fog_effect::construct(Ptr) -> Ptr),
        entry!(0x00bb_89b0, fog_effect::setup(Ptr, Ptr, u32)),
        entry!(0x00bb_8ea0, fog_effect::destroy_overlay(Ptr)),
        entry!(0x00bb_9010, fog_effect::release_overlay(Ptr)),
        entry!(0x00bb_9020, fog_effect::update_overlay(Ptr, u32) -> u32),
        entry!(0x00bb_9180, fog_effect::construct_overlay(Ptr) -> Ptr),
        entry!(0x00bb_9200, fog_effect::setup_overlay(Ptr, Ptr, u32)),
        entry!(0x00bb_9560, fog_effect::allocate_passes(Ptr) -> bool),
        entry!(0x00bb_9590, fog_effect::initialize(Ptr)),
        entry!(0x00bb_9640, fog_effect::set_stage(Ptr, u32, Ptr)),
        entry!(0x00bb_9660, fog_effect::reset(Ptr)),
        entry!(0x00bb_7d70, tile_clone::destroy(Ptr)),
        entry!(0x00bb_7e70, tile_clone::clone_property(Ptr, u32) -> u32),
        entry!(0x00bb_7ef0, tile_clone::create() -> u32),
        entry!(0x00bb_7f90, tile_clone::viewer_strings(Ptr, u32)),
        entry!(0x00bb_8140, tile_clone::scale_depth(Ptr, f32)),
        entry!(0x00b7_1b90, pass_reset::reset(Ptr)),
        entry!(0x00b7_1920, pass_settings::create_lighting() -> u32),
        entry!(0x00b7_19c0, pass_settings::minimum(f64, f64) -> f64),
        entry!(0x00b7_19e0, pass_settings::intensity(Ptr) -> f32),
        entry!(
            0x00b7_1a10,
            pass_settings::set_render_state(Ptr, u32, u32, u32)
        ),
        entry!(0x00c0_4030, screen_quad::create_declaration(Ptr)),
        entry!(0x00c0_4090, screen_quad::assign_parameters(Ptr, u32)),
        entry!(0x00c0_4120, screen_quad::create_pass(Ptr) -> bool),
        entry!(0x00c0_4310, screen_quad::bind_stages(Ptr, u32)),
        entry!(0x00c0_43f0, screen_quad::configure_stage(Ptr, u32)),
        entry!(0x00c0_4490, screen_quad::clear_stages(Ptr, u32)),
        entry!(0x00c0_4570, screen_quad::construct(Ptr) -> Ptr),
        entry!(0x00c0_4600, screen_quad::construct_effect(Ptr) -> Ptr),
        entry!(0x00c0_4620, screen_quad::destroy_effect(Ptr)),
        entry!(0x00c0_46e0, screen_quad::update(Ptr, u32) -> bool),
        entry!(0x00c0_2ce0, post_process::select_pass(u32)),
        entry!(0x00c0_2d40, post_process::inverse_size(Ptr) -> f32),
        entry!(0x00c0_2e20, post_process::clear_stages(Ptr, u32, u32)),
        entry!(0x00c0_2f30, post_process::update_accumulator(u32, u32) -> u32),
        entry!(0x00c0_2f70, post_process::set_masks(u32)),
        entry!(0x00c0_3260, post_process::return_texture(Ptr)),
        entry!(0x00c0_3270, post_process::destroy(Ptr)),
        entry!(0x00c0_3350, post_process::update(Ptr, u32) -> bool),
        entry!(0x00c0_3390, post_process::borrow(Ptr, u32)),
        entry!(0x00c0_33c0, post_process::construct(Ptr) -> Ptr),
        entry!(0x00c0_3410, post_process::setup(Ptr, u32, u32)),
        entry!(0x00c0_3580, post_process::destroy_pair(Ptr)),
        entry!(0x00c0_36b0, post_process::active(Ptr) -> u32),
        entry!(0x00c0_36f0, post_process::borrow_pair(Ptr, u32)),
        entry!(0x00c0_3740, post_process::update_pair(Ptr, u32) -> bool),
        entry!(0x00c0_3810, post_process::construct_pair(Ptr) -> Ptr),
        entry!(0x00c0_38b0, post_process::setup_pair(Ptr, u32, u32)),
        entry!(0x0070_b760, manager::set_shadow_node(Ptr, u8)),
        entry!(0x00b4_f1a0, manager::register_streamables()),
        entry!(0x00b4_f2e0, manager::open_file(u32, u32, u32) -> u32),
        entry!(0x00b4_f2f0, manager::store_shadow_node(u32, Ptr)),
        entry!(0x00b4_f300, manager::set_viewport(u32)),
        entry!(0x00b4_f380, manager::pixel_profile(u8) -> u32),
        entry!(0x00b4_f3e0, manager::vertex_profile() -> u32),
        entry!(0x00b4_f430, manager::update_image_space(u32)),
        entry!(0x00b4_f4a0, manager::shader_level_string() -> u32),
        entry!(
            0x00b4_f5e0,
            manager::modified_texture_filename(u32, u32, u32, u8)
        ),
        entry!(
            0x00b4_f710,
            manager::configure_device(u32, u32, u8, Ptr, Ptr, i32)
        ),
        entry!(0x00b4_f9a0, manager::notify_shaders()),
        entry!(0x00b4_f9d0, manager::pass_name(u32) -> u32),
        entry!(0x00b5_40b0, manager::return_depth_texture() -> u32),
        entry!(0x00b5_40f0, manager::next_accumulator() -> u32),
        entry!(0x00b5_4110, manager::set_scene_fog(Ptr, Ptr)),
        entry!(0x00b5_4280, manager::reset(Ptr) -> Ptr),
        entry!(0x00b5_4630, manager::shutdown(u8)),
        entry!(0x00b5_5360, manager::set_object_type_recurse(u32, u32)),
        entry!(0x00b5_53d0, manager::set_emittance_recurse(u32, u32)),
        entry!(0x00b5_5480, manager::update_material_recurse(u32, u32)),
        entry!(0x00b5_5540, manager::set_fog_property(u32, Ptr)),
        entry!(0x00b5_5560, manager::get_shader(u32) -> Ptr),
        entry!(0x00b5_57d0, manager::refresh_shaders()),
        entry!(
            0x00b5_5840,
            manager::get_texture(Ptr, bool, Ptr, bool, bool)
        ),
        entry!(0x00b5_5a10, manager::create_debug_shader()),
        entry!(0x00b5_5ac0, manager::select_effect(u32, u32, u32)),
        entry!(0x00b5_5b00, manager::set_forced_darkness(u32, u32)),
        entry!(0x00b5_5b80, manager::set_object_type(u32)),
        entry!(0x00b5_5bb0, manager::create_textures()),
        entry!(0x00b5_7420, manager::initialize()),
        entry!(0x00b5_78a0, manager::restore_device()),
        entry!(0x00b5_79e0, manager::prepare_geometry(u32, u32, u8, u8)),
        entry!(
            0x00b5_7bd0,
            manager::prepare_object_recurse(u32, u32, u8, u8)
        ),
        entry!(0x00b5_7c60, manager::clone_material_recurse(u32)),
        entry!(0x00b5_7e30, manager::prepare_object(u32, u8, u8)),
        entry!(0x00b6_6850, lighting_textures::destroy_arrays(Ptr)),
        entry!(0x00b6_69f0, lighting_textures::destroy_effect_data(Ptr)),
        entry!(
            0x00b6_6ad0,
            lighting_textures::load_texture_set(Ptr, u32, u32)
        ),
        entry!(0x00b6_6db0, lighting_textures::release_textures(Ptr)),
        entry!(0x00b6_6e20, lighting_textures::depth_pass(Ptr, u32) -> u32),
        entry!(0x00b6_6f20, lighting_textures::destroy_pointer(Ptr)),
        entry!(0x00b6_6f50, lighting_textures::construct(Ptr) -> Ptr),
        entry!(
            0x00b6_7200,
            lighting_textures::set_texture(Ptr, u32, u32, u32)
        ),
        entry!(0x00b6_7290, lighting_textures::set_diffuse(Ptr, u32, u32)),
        entry!(0x00b6_72e0, lighting_textures::set_normal(Ptr, u32, u32)),
        entry!(0x00b6_7330, lighting_textures::set_glow(Ptr, u32, u32)),
        entry!(0x00b6_7380, lighting_textures::destroy(Ptr)),
        entry!(0x00b6_75c0, lighting_textures::set_effect_data(Ptr, u32)),
        entry!(0x00b6_7610, lighting_textures::clone_property(Ptr, u32) -> u32),
        entry!(0x00b6_76a0, lighting_textures::copy_members(Ptr, Ptr)),
        entry!(0x00b6_7a40, lighting_textures::setup_geometry(Ptr, u32) -> bool),
        entry!(0x00b6_83e0, lighting_textures::pass_count(Ptr, u32) -> u16),
        entry!(0x00b6_8450, lighting_textures::grow(Ptr)),
        entry!(0x00b6_8660, lighting_textures::load_set_at(Ptr, u32, u32)),
        entry!(
            0x00b6_8770,
            lighting_textures::set_refraction(u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00b6_8880, lighting_textures::choose_pass(Ptr, u32, u32, u32) -> u32),
        entry!(0x00b6_8b10, lighting_textures::update_flags(Ptr)),
        entry!(0x00b6_8c10, lighting_textures::passes(Ptr, u32) -> u32),
        entry!(0x00b6_8d30, lighting_textures::load_normal(Ptr)),
        entry!(0x00b6_8d50, lighting_textures::create() -> u32),
        entry!(0x00b6_8dc0, lighting_textures::load(Ptr, u32)),
        entry!(0x00b6_8ed0, lighting_textures::save(Ptr, u32)),
        entry!(0x00b6_8fe0, lighting_textures::post_link(Ptr, u32)),
        entry!(0x00b6_90d0, lighting_textures::viewer_strings(Ptr, u32)),
        entry!(0x00b6_9be0, lighting_textures::create_renderer_property(Ptr, u32) -> u32),
        entry!(
            0x00b6_f5c0,
            unlit_slots::passes(Ptr<layout::BSShaderProperty>, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00b6_f8d0, unlit_slots::visit_textures(Ptr, u32, u32)),
        entry!(
            0x00b6_f930,
            unlit_slots::fog_passes(Ptr<layout::BSShaderProperty>, u32) -> u32
        ),
        entry!(0x00a9_9f40, fog_property::delete(Ptr, u32) -> Ptr),
        entry!(
            0x00bb_8180,
            fog_property::construct(
                Ptr<fog_property::BSFogProperty>,
            ) -> Ptr<fog_property::BSFogProperty>
        ),
        entry!(
            0x00bb_7a10,
            tile_property::set_texture(Ptr<tile_property::TileShaderProperty>, u32)
        ),
        entry!(
            0x00bb_7a60,
            tile_property::passes(
                Ptr<tile_property::TileShaderProperty>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> u32
        ),
        entry!(
            0x00bb_7ac0,
            tile_property::copy_members(
                Ptr<tile_property::TileShaderProperty>,
                Ptr<tile_property::TileShaderProperty>,
                u32,
            )
        ),
        entry!(
            0x00bb_7b60,
            tile_property::load(Ptr<tile_property::TileShaderProperty>, u32)
        ),
        entry!(
            0x00bb_7be0,
            tile_property::save(Ptr<tile_property::TileShaderProperty>, u32)
        ),
        entry!(
            0x00bb_7c30,
            tile_property::construct(
                Ptr<tile_property::TileShaderProperty>,
                u8,
            ) -> Ptr<tile_property::TileShaderProperty>
        ),
        entry!(0x00b6_6780, lighting_links::link(Ptr, Ptr)),
        entry!(0x00b6_67e0, lighting_links::register_streamables(Ptr, u32) -> bool),
        entry!(0x00b6_6810, lighting_links::construct(Ptr, u8) -> Ptr),
        entry!(0x00b6_64f0, lighting_slots::delete_accumulator(Ptr, u8) -> Ptr),
        entry!(0x00b6_65a0, lighting_slots::draw_default(u32)),
        entry!(0x00b6_65c0, lighting_slots::equal(Ptr, u32) -> bool),
        entry!(0x00b6_65d0, lighting_slots::copy_and_apply(Ptr, u32, u32)),
        entry!(0x00b6_6600, lighting_slots::load(Ptr, u32)),
        entry!(0x00b6_6620, lighting_slots::reset_texture(Ptr, u32)),
        entry!(
            0x00b6_6640,
            lighting_slots::set_channels(Ptr, u8, u8, u8, u8, u8, u8, u8, u8, u8, u32)
        ),
        entry!(0x00b6_66d0, lighting_slots::visit_textures(Ptr, u32)),
        entry!(0x00b6_6700, lighting_slots::set_strength(Ptr, f32)),
        entry!(
            0x00b8_1110,
            splatter_property::reset_clamp(Ptr<splatter_property::Splatter>, u32)
        ),
        entry!(
            0x00b8_1130,
            splatter_property::destroy(Ptr<splatter_property::Splatter>)
        ),
        entry!(
            0x00b8_11f0,
            splatter_property::set_clamp(Ptr<splatter_property::Splatter>, u32)
        ),
        entry!(
            0x00b8_1200,
            splatter_property::construct(
                Ptr<splatter_property::Splatter>,
            ) -> Ptr<splatter_property::Splatter>
        ),
        entry!(
            0x00b8_1290,
            splatter_property::delete(
                Ptr<splatter_property::Splatter>,
                u8,
            ) -> Ptr<splatter_property::Splatter>
        ),
        entry!(
            0x00b8_12b0,
            splatter_property::copy_members(Ptr<splatter_property::Splatter>, u32, u32)
        ),
        entry!(
            0x00b8_1330,
            splatter_property::passes(
                Ptr<layout::BSShaderProperty>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> u32
        ),
        entry!(
            0x00b8_13b0,
            splatter_property::visit_textures(Ptr<splatter_property::Splatter>, u32, u32)
        ),
        entry!(0x00b8_1420, splatter_property::set_fade(u32, u32)),
        entry!(
            0x00b8_14a0,
            splatter_property::clone_property(Ptr<splatter_property::Splatter>, u32) -> u32
        ),
        entry!(0x00b7_fa40, package::init_entry(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00b7_fac0, package::lookup(Ptr, u32) -> u32),
        entry!(0x00b7_faf0, package::index() -> u32),
        entry!(0x00b7_fbe0, package::destroy_base(Ptr) -> u32),
        entry!(0x00b7_fc50, package::destroy_map(Ptr) -> u32),
        entry!(0x00b7_fce0, package::keys_equal(Ptr, u32, u32) -> bool),
        entry!(0x00b7_fd00, package::delete_base(Ptr, u8) -> Ptr),
        entry!(0x00b7_fd20, package::delete_map(Ptr, u8) -> Ptr),
        entry!(0x00b7_fd50, package::destroy(Ptr) -> u32),
        entry!(0x00b7_fd90, package::append(Ptr, u32, u32, u32)),
        entry!(0x00b7_fe40, package::load(Ptr, Ptr) -> bool),
        entry!(0x00b7_ff40, package::construct(Ptr, i32) -> Ptr),
        entry!(0x00b8_0040, package::set_blend(Ptr, u32, u32, u32)),
        entry!(0x00ba_3e30, effect_passes::supply_inputs(Ptr, u32)),
        entry!(0x00ba_3f20, effect_passes::render(Ptr, u32, u32, u32, u32)),
        entry!(0x00ba_3f90, effect_passes::resize(Ptr, u32)),
        entry!(
            0x00ba_3fd0,
            effect_passes::render_active(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x00ba_4050, effect_passes::delete_buffer(Ptr, u32) -> Ptr),
        entry!(0x00ba_4080, effect_passes::construct(Ptr) -> Ptr),
        entry!(0x00ba_4170, effect_passes::delete(Ptr, u32) -> Ptr),
        entry!(0x00ba_4190, effect_passes::destroy_pair(Ptr)),
        entry!(0x00ba_4270, effect_passes::interpolate(Ptr, u32) -> u32),
        entry!(0x00ba_4480, effect_passes::destroy_composite(Ptr)),
        entry!(0x00ba_4530, effect_passes::borrow_textures(Ptr, u32)),
        entry!(0x00ba_4580, effect_passes::return_textures(Ptr)),
        entry!(0x00ba_45d0, effect_passes::active(Ptr) -> u32),
        entry!(0x00ba_4640, effect_passes::construct_pair(Ptr) -> Ptr),
        entry!(0x00ba_46c0, effect_passes::setup_pair(Ptr, Ptr, u32)),
        entry!(0x00ba_4880, effect_passes::construct_composite(Ptr) -> Ptr),
        entry!(0x00ba_4940, effect_passes::setup_composite(Ptr, Ptr, u32)),
        entry!(
            0x00ba_4d20,
            effect_passes::render_blur(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x00ba_4ee0, effect_passes::inverse_size(Ptr, u32) -> u32),
        entry!(0x00ba_5060, effect_passes::map_index(u32) -> u32),
        entry!(0x00ba_50d0, effect_passes::release_global()),
        entry!(0x00ba_5100, effect_passes::restore(Ptr) -> Ret),
        entry!(0x00ba_5130, effect_passes::compile(Ptr)),
        entry!(0x00ba_52b0, effect_passes::select_pass(Ptr, u32)),
        entry!(0x00ba_52d0, effect_passes::element_count() -> u32),
        entry!(0x00ba_52f0, effect_passes::init_constants(Ptr)),
        entry!(0x00ba_5320, effect_passes::set_aspect()),
        entry!(0x00ba_53c0, effect_passes::assign_pass(Ptr, Ptr) -> Ptr),
        entry!(0x00ba_53f0, effect_passes::construct_shader(Ptr, Ptr) -> Ptr),
        entry!(
            0x00ba_2e00,
            render_workers::add_thread(Ptr, i32, u32, u32, u32, u32)
        ),
        entry!(0x00ba_2ff0, render_workers::delete(Ptr, u8) -> Ptr),
        entry!(0x00ba_3190, render_workers::run()),
        entry!(0x00ba_3620, render_workers::destroy_arrays(Ptr)),
        entry!(0x00ba_3690, render_workers::construct(Ptr) -> Ptr),
        entry!(0x00ba_3720, render_workers::create_threads(Ptr)),
        entry!(
            0x00b8_a6e0,
            effect_parameters::texel_offset(Ptr, i32, u32, u32)
        ),
        entry!(
            0x00b8_a760,
            effect_parameters::set_vertex(Ptr, u32, f32, f32, f32, f32)
        ),
        entry!(
            0x00b8_a790,
            effect_parameters::set_pixel(Ptr, u32, f32, f32, f32, f32)
        ),
        entry!(0x00b8_a7c0, effect_parameters::select_map(Ptr)),
        entry!(0x00b8_a7e0, effect_parameters::destroy(Ptr)),
        entry!(0x00b8_a860, effect_parameters::copy_pixel(Ptr, u32, u32)),
        entry!(
            0x00b8_a8b0,
            effect_parameters::copy_range(Ptr, u32, u32, u32)
        ),
        entry!(0x00b8_a8d0, effect_parameters::set_entry(Ptr, u32, u32)),
        entry!(0x00b8_a8e0, effect_parameters::delete(Ptr)),
        entry!(0x00b8_a9e0, effect_parameters::construct(Ptr) -> Ptr),
        entry!(0x00b8_ab10, effect_parameters::init_map(Ptr, u32, u32)),
        entry!(0x00bc_2cb0, node_factory::create() -> Ptr),
        entry!(0x00bc_2d20, node_factory::equal(Ptr, Ptr) -> bool),
        entry!(0x00bc_2bd0, effect_node::construct(Ptr) -> Ptr),
        entry!(0x00bc_2c20, effect_node::delete(Ptr, u32) -> Ptr),
        entry!(0x00b7_0260, lod_stream::load(Ptr, Ptr)),
        entry!(0x00b7_0270, lod_stream::equal(Ptr, u32) -> bool),
        entry!(0x00b7_0290, lod_stream::apply(Ptr, u32)),
        entry!(0x00b7_02b0, lod_stream::copy(Ptr, u32, u32)),
        entry!(
            0x00ba_3ce0,
            effect_base::delete_array(
                Ptr<engine_core::types::NiTArray>,
                u32,
            ) -> Ptr<engine_core::types::NiTArray>
        ),
        entry!(
            0x00ba_3d30,
            effect_base::destroy(Ptr<effect_base::ImageSpaceEffect>)
        ),
        entry!(
            0x00ba_3780,
            effect_texture::texture(Ptr<effect_texture::ImageSpaceTexture>) -> u32
        ),
        entry!(
            0x00ba_37f0,
            effect_texture::set_texture(Ptr<effect_texture::ImageSpaceTexture>, u32)
        ),
        entry!(
            0x00ba_3840,
            effect_texture::borrow(Ptr<effect_texture::ImageSpaceTexture>, u32)
        ),
        entry!(
            0x00ba_38b0,
            effect_texture::clear(Ptr<effect_texture::ImageSpaceTexture>)
        ),
        entry!(
            0x00ba_38f0,
            effect_texture::bind(Ptr<effect_texture::ImageSpaceTexture>, u32)
        ),
        entry!(
            0x00ba_3940,
            effect_texture::assign(
                Ptr<effect_texture::ImageSpaceTexture>,
                Ptr<effect_texture::ImageSpaceTexture>,
            ) -> Ptr<effect_texture::ImageSpaceTexture>
        ),
        entry!(0x00b6_b330, render_targets::leave_section(Ptr) -> bool),
        entry!(0x00b6_b380, render_targets::construct(Ptr, Ptr, u8, u32) -> Ptr),
        entry!(0x00b6_b610, render_targets::create(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00b6_b6c0, render_targets::release_all()),
        entry!(0x00b6_b730, render_targets::switch_mode()),
        entry!(0x00b6_b790, render_targets::leave_mode()),
        entry!(0x00b6_b7d0, render_targets::begin(u32, u32)),
        entry!(0x00b6_b840, render_targets::begin_held()),
        entry!(0x00b6_b890, render_targets::begin_group(u32, u32)),
        entry!(0x00b6_b8d0, render_targets::begin_default(u32, u32)),
        entry!(0x00b6_ade0, target_stack::clone_water(Ptr, u32) -> u32),
        entry!(0x00b6_ae60, target_stack::create_water() -> u32),
        entry!(0x00b6_aed0, target_stack::hold(Ptr, u32) -> Ptr),
        entry!(0x00b6_aef0, target_stack::destroy(Ptr)),
        entry!(0x00b6_b050, target_stack::push(u32)),
        entry!(0x00b6_b0b0, target_stack::pop()),
        entry!(0x00b6_b100, target_stack::top() -> u32),
        entry!(0x00b6_b180, target_stack::select_target(Ptr, Ptr) -> u32),
        entry!(0x00b9_7de0, state::set_z_enable(u8, u32)),
        entry!(0x00b9_7e30, state::set_z_write_enable(u8, u32)),
        entry!(0x00b9_7ed0, state::set_alpha_test_enable(u8, u32)),
        entry!(0x00b9_7fa0, state::set_alpha_blend_enable(u8, u32)),
        entry!(0x00b9_8380, state::set_color_write(u32, u32)),
        entry!(0x00b9_8070, state::set_stencil_enable(u8, u32)),
        entry!(0x00b9_8480, state::set_fill_mode(u8, u32)),
        entry!(
            0x00b9_80c0,
            state::set_stencil_operations(u32, u32, u32, u32)
        ),
        entry!(0x00b9_8180, state::set_stencil_function(u32, u32, u32, u32)),
        entry!(0x00b9_8230, state::set_stencil_write_mask(u32, u32)),
        entry!(0x00b9_83d0, state::set_color_writes(u32, u32, u32, u32)),
        entry!(
            0x00b9_8280,
            state::set_clip_planes(u8, u8, u8, u8, u8, u8, u32)
        ),
        entry!(0x00b9_8320, state::set_depth_bias(u32, u32)),
        entry!(0x00b9_7e80, state::set_z_function(u32, u32)),
        entry!(0x00b9_7f20, state::set_alpha_function(u32, u32, u32)),
        entry!(0x00b9_7ff0, state::set_blend(u32, u32, u32)),
        entry!(0x00b9_7d90, state::set_state(u32, u32, u32)),
        entry!(0x00b9_8540, state::set_alpha_to_coverage(u8, u32)),
        entry!(0x00b9_84d0, state::set_cull_mode_of_renderer(u32, u32)),
        // The renderer's state cache.
        entry!(0x00e8_79b0, state::set_cull_mode(Ptr<_>, u32, u32)),
        entry!(
            0x00e8_8780,
            state::set_render_state(Ptr<_>, u32, u32, u32, u8)
        ),
        entry!(
            0x00e8_8930,
            state::set_stage_state(Ptr<_>, u32, u32, u32, u32)
        ),
        entry!(
            0x00e9_10a0,
            state::set_sampler_state(Ptr<_>, u32, u32, u32, u32)
        ),
        entry!(0x00e8_8a20, state::set_texture(Ptr<_>, u32, u32)),
        entry!(0x00e9_0e00, state::set_vertex_shader(Ptr<_>, u32, u8)),
        entry!(0x00e8_8870, state::set_pixel_shader(Ptr<_>, u32, u8)),
        entry!(0x00e9_0fc0, state::set_declaration(Ptr<_>, u32, u8)),
        entry!(0x00e8_79e0, state::set_alpha_test_of(Ptr<_>, u32)),
        entry!(0x00e8_8730, state::set_range(Ptr<_>, f32, f32)),
        entry!(0x00e8_8750, state::cull_side_set(Ptr<_>) -> bool),
        entry!(0x00e8_8690, state::set_vertex_blend(Ptr<_>, u32)),
        entry!(0x00e8_8ad0, state::set_byte_10f5(Ptr<_>, u8)),
        // The texture stage caches.
        entry!(
            0x00e8_9060,
            state::cached_stage_state(Ptr<_>, u32, u32, u32) -> bool
        ),
        entry!(0x00e8_9250, state::apply_stage_states(Ptr<_>, u32) -> u32),
        entry!(0x00e8_92d0, state::apply_sampler_states(Ptr<_>, u32) -> u32),
        entry!(0x00e8_9410, state::apply_states(Ptr<_>, u32) -> u32),
        entry!(0x00e7_de90, state::set_address_modes(Ptr<_>, u32)),
        entry!(0x00e7_def0, state::set_filter_mode(Ptr<_>, u32)),
        // Geometry buffers and groups, constant maps.
        entry!(0x00e8_eeb0, state::has_streams(Ptr<_>) -> bool),
        entry!(
            0x00e8_8dc0,
            state::add_object_to_group(u32, u32, Ptr<_>, Ptr<_>, u8, u32, u32) -> bool
        ),
        entry!(0x00e8_6f40, state::array_set_at(Ptr<_>, u32, u32)),
        entry!(0x00e8_70c0, state::sort_entries_by_enabled(u32, Ptr<_>)),
        entry!(0x00e8_7200, state::sort_by_enabled(Ptr<_>)),
        entry!(
            0x00e8_26d0,
            constants::set_shader_constants(
                Ptr<_>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> bool
        ),
        // The batch renderer.
        entry!(0x00b9_8ae0, batch::first_list(Ptr<_>, u32, u32) -> bool),
        entry!(0x00b9_9730, batch::pop_active(Ptr<_>)),
        entry!(0x00b9_9900, batch::next_active(Ptr<_>, u32, u32) -> bool),
        entry!(
            0x00b9_a090,
            batch::next_group(Ptr<_>, u32, u32, u32) -> bool
        ),
        entry!(
            0x00b9_a120,
            batch::render_group(Ptr<_>, u32, u32, u32, u32) -> bool
        ),
        entry!(0x00b9_94f0, batch::render_pass(Ptr<_>, u32, u32, u32, u32)),
        entry!(0x00b9_8e80, batch::render_standard(Ptr<_>, u32, u32, u32)),
        entry!(0x00b9_9110, batch::render_skinned(Ptr<_>, u32, u32, u32)),
        entry!(0x00b9_9390, batch::begin_pass(u32, u32)),
        entry!(0x00b9_88e0, batch::end_pass()),
        entry!(0x00b9_8b20, batch::compare_by_depth(u32, u32) -> i32),
        entry!(0x00b9_9a10, batch::sort_alphas(Ptr<_>, u32, u8)),
        entry!(0x00b9_9630, batch::sort_list(Ptr<_>, u32)),
        entry!(0x00b9_9840, batch::list_append(Ptr<_>, u32)),
        entry!(0x00b9_9890, batch::list_prepend(Ptr<_>, u32)),
        entry!(0x00b9_abc0, batch::add_pass(Ptr<_>, Ptr<_>, u32)),
        entry!(
            0x00b9_b3b0,
            batch::register_pass(Ptr<_>, Ptr<_>, u32, u32) -> u32
        ),
        entry!(
            0x00b9_b3d0,
            batch::register_alpha(Ptr<_>, Ptr<_>, u32) -> u32
        ),
        entry!(0x00b9_a490, batch::clear_holder(Ptr<_>)),
        entry!(0x00b9_9a50, batch::clear_group(Ptr<_>, u32)),
        entry!(0x00b9_9bc0, batch::clear_renderer(Ptr<_>, u32)),
        entry!(0x00b6_3e90, batch::release_spare(Ptr<_>) -> u32),
        entry!(0x00b9_9c90, batch::add_to_group(Ptr<_>, Ptr<_>, u32)),
        entry!(0x00b9_88a0, batch::compare_pass_types(u32, u32) -> i32),
        entry!(0x00b9_9770, batch::insert_active(Ptr<_>, u32, u32)),
        entry!(0x00b9_9a90, batch::group_prepend(Ptr<_>, u32, Ptr<_>)),
        entry!(0x00b9_9b00, batch::group_append(Ptr<_>, u32, Ptr<_>)),
        // The accumulator and the shaders' per-geometry set-ups.
        entry!(
            0x00b6_4020,
            accumulator::process_commands(Ptr<_>, Ptr<_>, u32, Ptr<_>, u32) -> bool
        ),
        entry!(
            0x00b6_3f10,
            accumulator::register_object(Ptr<_>, Ptr<_>) -> bool
        ),
        entry!(0x00b6_5e80, accumulator::finish(Ptr<_>)),
        entry!(0x00b6_4f90, accumulator::draw_sorted(Ptr<_>)),
        entry!(0x00be_1ff0, accumulator::set_blend_of(u32, u32)),
        entry!(
            0x00b7_1a40,
            accumulator::make_matrix(u32, Ptr<_>, Ptr<_>, f32)
        ),
        entry!(
            0x00e6_fbb0,
            accumulator::set_world_transform(Ptr<_>, Ptr<_>, u8)
        ),
        entry!(
            0x00b7_c750,
            accumulator::set_world_view_constants(u32, u32, u32)
        ),
        entry!(0x00b7_c7b0, accumulator::set_light_direction(u32)),
        entry!(
            0x00b7_dab0,
            geometry::setup_geometry_constants(Ptr<_>, Ptr<_>)
        ),
        // The constant set-ups SetupGeometryConstants calls (plain Rust calls there, as in the exe).
        entry!(0x00b7_9050, geometry::vertex_entry_12(Ptr<_>, u32)),
        entry!(0x00b7_90d0, geometry::vertex_entry_15(Ptr<_>, Ptr<_>)),
        entry!(0x00b7_9100, geometry::vertex_entry_16(Ptr<_>, u32)),
        entry!(0x00b7_9180, geometry::vertex_entry_17(Ptr<_>, Ptr<_>)),
        entry!(
            0x00b7_91f0,
            geometry::vertex_entry_21(Ptr<_>, u32, Ptr<_>, Ptr<_>)
        ),
        entry!(0x00b7_9410, geometry::pixel_entry_2(Ptr<_>, u32, Ptr<_>)),
        entry!(
            0x00b7_95b0,
            geometry::toggles(Ptr<_>, u32, u32, Ptr<_>, u32, u32, Ptr<_>)
        ),
        entry!(0x00b7_96f0, geometry::pixel_entry_16(Ptr<_>, Ptr<_>)),
        entry!(0x00b7_9730, geometry::pixel_entry_19()),
        entry!(0x00b7_98c0, geometry::pixel_entry_20(Ptr<_>, Ptr<_>)),
        (0x00b7_8ef0, eye_pos_words as AbiFn),
        entry!(
            0x00b7_b930,
            geometry::shadow_proj(Ptr<_>, Ptr<_>, u32, Ptr<_>)
        ),
        entry!(
            0x00b7_b730,
            geometry::obj_to_cube(Ptr<_>, Ptr<_>, u32, u32, u32)
        ),
        entry!(
            0x00b7_be00,
            geometry::simple_shadow_clip_planes(Ptr<_>, u32)
        ),
        (0x00b7_8a90, lights_words as AbiFn),
        entry!(
            0x00b7_ba70,
            geometry::ambient_emittance(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, u32)
        ),
        // The shadow light shader's per-geometry textures and the stage set-ups it calls (plain Rust calls
        // there, as in the exe), and the per-light set-up of the light loop.
        entry!(
            0x00b7_d200,
            textures::setup_geometry_textures(Ptr<_>, Ptr<_>)
        ),
        entry!(0x00b7_c0a0, textures::stage_texture(Ptr<_>, u32, u32)),
        entry!(
            0x00b7_c0e0,
            textures::stage_second_texture(Ptr<_>, u32, u32)
        ),
        entry!(0x00b7_c120, textures::stage_light_texture(u32)),
        entry!(0x00b7_c190, textures::stage_shared_texture(u32)),
        entry!(0x00b7_c290, textures::stage_fourth_texture(u32, u32, u32)),
        entry!(0x00b7_c2c0, textures::stage_fifth_texture(Ptr<_>, u32, u32)),
        entry!(0x00b7_1b10, textures::stage_clamp(Ptr<_>, u32, u32)),
        entry!(0x00b7_04c0, lighting::reset_lights(i32)),
        entry!(0x00bc_2940, initialize()),
        entry!(0x00b7_0820, lighting::light_setup(u32, Ptr<_>, f32)),
        entry!(
            0x00c0_3230,
            accumulator::texture_by_index(Ptr<_>, u32) -> u32
        ),
        entry!(0x00c0_3010, accumulator::accumulate_light_color(Ptr<_>)),
        entry!(0x00c0_2d90, accumulator::set_tint(u32, Ptr<_>, u32, u32)),
        entry!(
            0x00ba_95e0,
            accumulator::check_create_pass_array(Ptr<_>, i32)
        ),
        entry!(0x00ba_8ab0, accumulator::set_alpha(Ptr<_>, f32)),
        entry!(0x00b5_ac20, accumulator::light_at(Ptr<_>, u32) -> u32),
        entry!(0x00b7_cfb0, accumulator::set_pair_textures(u32, u32)),
        entry!(0x00b7_c320, accumulator::restore_states(u32, u32)),
        // The frame's set-up: the rendering system's tasks and threads' stages, the shader manager's
        // accumulator, counters and field of view, the accumulator's lists.
        entry!(0x00ba_2f30, tasks::start_threads(Ptr)),
        entry!(0x00ba_2fa0, tasks::wait_threads(Ptr)),
        entry!(0x00ba_2d30, tasks::holder_slot_call(Ptr<_>) -> u32),
        entry!(0x00ba_2d40, tasks::semaphore_holder_new(Ptr<_>) -> Ptr<_>),
        entry!(0x00ba_2d70, tasks::semaphore_holder_destroy(Ptr<_>) -> u32),
        entry!(0x00ba_2d80, tasks::stop_threads(Ptr<_>)),
        entry!(0x00ba_3750, misc::set_borrowed_byte(Ptr<_>, u32)),
        entry!(0x00ba_3760, misc::set_word_at_c(Ptr<_>, u32)),
        entry!(0x00bb_7160, misc::shader_property_save_binary(Ptr<_>, u32)),
        entry!(
            0x00ba_6ce0,
            particle_property::set_geometry(Ptr<_>, u32) -> bool
        ),
        entry!(
            0x00ba_6cf0,
            particle_property::shift_birth_times(Ptr<_>, f32)
        ),
        // Image-space effects.
        entry!(0x00bd_93d0, effects::refraction_new(Ptr) -> Ptr),
        entry!(0x00bd_9160, effects::refraction_destroy(Ptr)),
        entry!(0x00bd_9400, effects::refraction_delete(Ptr, u32) -> Ptr),
        entry!(0x00bd_9230, effects::has_normals(Ptr) -> u32),
        entry!(0x00bd_9380, effects::normals_texture(Ptr, bool) -> u32),
        entry!(0x00bd_9420, effects::refraction_setup(Ptr, u32, u32)),
        entry!(0x00c0_4730, effects::menu_setup(Ptr, u32, u32)),
        entry!(0x00bd_9240, effects::refraction_update(Ptr, u32) -> bool),
        entry!(
            0x00bd_92b0,
            effects::refraction_render(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x00ba_a160, effects::effect_new(Ptr<_>) -> Ptr<_>),
        entry!(0x00ba_a0e0, effects::property_destroy(Ptr<_>)),
        entry!(0x00ba_a180, effects::effect_destroy(Ptr<_>)),
        entry!(0x00ba_a220, effects::effect_delete(Ptr<_>, u32) -> Ptr<_>),
        entry!(0x00ba_a140, effects::property_delete(Ptr<_>, u32) -> Ptr<_>),
        entry!(0x00ba_a240, effects::effect_setup(Ptr<_>, u32, u32)),
        (0x00ba_a210, forward_to_effect_0 as AbiFn),
        entry!(0x00ba_a330, effects::update_params(Ptr<_>, u32) -> bool),
        entry!(0x00ba_a3c0, effects::pass_each(Ptr<_>)),
        entry!(0x00ba_3b10, effects::set_one_input(Ptr<_>, u32, u32, u32)),
        entry!(
            0x00ba_3b50,
            effects::set_two_inputs(Ptr<_>, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00ba_3ba0,
            effects::set_three_inputs(Ptr<_>, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00ba_3c00,
            effects::set_four_inputs(Ptr<_>, u32, u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00ba_3c70,
            effects::set_effect_words(Ptr<_>, u32, u32, u32, u32)
        ),
        // The tall grass shader property.
        entry!(0x00ba_a630, tall_grass::tall_grass_get_rtti() -> Ptr<_>),
        entry!(
            0x00ba_a660,
            tall_grass::tall_grass_initialize(Ptr<_>) -> bool
        ),
        entry!(
            0x00ba_a640,
            tall_grass::tall_grass_set_fields(Ptr<_>, u32, u8)
        ),
        entry!(
            0x00ba_a700,
            tall_grass::tall_grass_pass_word(Ptr<_>, u32, u32, u32, Ptr<_>, u32, u32, u32) -> u32
        ),
        // The distant tree shader property.
        entry!(0x00bb_7200, distant_tree::get_rtti(Ptr<_>) -> u32),
        entry!(0x00bb_7210, distant_tree::create_clone(Ptr<_>, u32) -> u32),
        entry!(
            0x00bb_7290,
            distant_tree::fill_instance(Ptr<_>, u32, f32, f32, f32, f32, f32)
        ),
        entry!(0x00bb_7300, distant_tree::create_object() -> u32),
        entry!(
            0x00bb_7370,
            distant_tree::delete_object(Ptr<_>, u8) -> Ptr<_>
        ),
        entry!(
            0x00bb_73f0,
            distant_tree::get_render_passes(Ptr<_>, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00bb_74e0, distant_tree::get_viewer_strings(Ptr<_>, u32)),
        // The HDR effect's update and the sky shader property's slots.
        entry!(0x00ba_e710, sky::is_equal(Ptr<_>, u32) -> u32),
        entry!(0x00ba_e720, sky::set_clamp_mode(Ptr<_>, u32)),
        entry!(0x00ba_e560, sky::hdr_update_params(Ptr<_>, u32) -> bool),
        entry!(0x00ba_e740, sky::post_link_object(Ptr<_>, u32)),
        entry!(0x00ba_e780, sky::setup_geometry(Ptr<_>, u32) -> bool),
        entry!(
            0x00ba_e7b0,
            sky::get_render_passes(Ptr<_>, u32, u32, u32, u32, u32, u32) -> u32
        ),
        // The sky shader property's own methods.
        entry!(0x00ba_ea50, sky_property::load_binary(Ptr<_>, u32)),
        entry!(0x00ba_eb80, sky_property::construct(Ptr<_>) -> Ptr<_>),
        entry!(0x00ba_ec70, sky_property::get_rtti(Ptr<_>) -> u32),
        entry!(0x00ba_ec90, sky_property::destroy(Ptr<_>)),
        entry!(0x00ba_ee40, sky_property::create_object() -> u32),
        entry!(
            0x00ba_eeb0,
            sky_property::delete_object(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(0x00ba_e980, sky_property::copy_members(Ptr<_>, u32, u32)),
        entry!(0x00ba_eb00, sky_property::save_binary(Ptr<_>, u32)),
        entry!(0x00ba_ec80, sky_property::set_clamp_mode(Ptr<_>, u32)),
        entry!(0x00ba_edc0, sky_property::create_clone(Ptr<_>, u32) -> u32),
        entry!(0x00ba_eee0, sky_property::get_viewer_strings(Ptr<_>, u32)),
        // The shader property's own slots (run_00bb04b0).
        entry!(0x00bb_0490, property::start_pass(Ptr<_>)),
        entry!(0x00bb_0540, property::record_c0(Ptr<_>) -> Ptr<_>),
        entry!(0x00bb_0cf0, property::set_clamp_d3d(Ptr<_>, u32)),
        entry!(0x00bb_0d10, property::rtti(Ptr<_>) -> Ptr<_>),
        entry!(0x00bb_0d20, property::get_word_94(Ptr<_>) -> u32),
        entry!(0x00bb_0d30, property::set_word_94(Ptr<_>, u32)),
        entry!(
            0x00bb_0d40,
            property::construct(Ptr<_>, u32, u32, u32, u32, u32, u32, u32) -> Ptr<_>
        ),
        entry!(0x00bb_0de0, property::destroy(Ptr<_>)),
        entry!(0x00bb_0e90, property::get_reference(Ptr<_>) -> u32),
        entry!(0x00bb_0ea0, property::delete_object(Ptr<_>, u32) -> Ptr<_>),
        entry!(0x00bb_0ed0, property::copy_into(Ptr<_>, u32, u32)),
        entry!(
            0x00bb_0fc0,
            property::rebuild_passes(Ptr<_>, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00bb_1080, property::create_clone(Ptr<_>, u32) -> u32),
        entry!(0x00bb_1160, property::get_viewer_strings(Ptr<_>, u32)),
        entry!(0x00bb_12e0, property::take_texture(Ptr<_>, u32) -> bool),
        entry!(0x00bb_0a80, property::create_constant_maps(Ptr<_>)),
        // The precipitation shader and two small shader slots (run_00bb04b0).
        entry!(0x00bb_04b0, bs_shader::shader_construct(Ptr<_>) -> Ptr<_>),
        entry!(0x00bb_0660, bs_shader::make_shader_1e() -> Ptr<_>),
        entry!(0x00bb_0550, bs_shader::shader_destroy(Ptr<_>)),
        entry!(0x00bb_09b0, bs_shader::shader_release(Ptr<_>) -> bool),
        entry!(0x00bb_0a50, bs_shader::shader_delete(Ptr<_>, u32) -> Ptr<_>),
        entry!(
            0x00bb_1390,
            bs_shader::set_global_floats(f32, f32, f32, f32)
        ),
        entry!(0x00bb_1a70, bs_shader::start_pass_384(Ptr<_>)),
        entry!(0x00bb_0770, bs_shader::precipitation_pass(Ptr<_>) -> bool),
        entry!(0x00bb_01c0, loaders::precipitation_vertex_shaders(Ptr<_>)),
        entry!(0x00bb_0360, loaders::precipitation_pixel_shaders(Ptr<_>)),
        entry!(0x00bb_13d0, loaders::leaf_shaders(Ptr<_>)),
        // The PP lighting property's derived class (run_00bb4520).
        entry!(0x00bb_44f0, pp_lighting::jump_68dc0(Ptr<_>, u32)),
        entry!(0x00bb_4500, pp_lighting::jump_667e0(Ptr<_>, u32) -> bool),
        entry!(0x00bb_4510, pp_lighting::post_link_object(Ptr<_>, u32)),
        entry!(0x00bb_4520, pp_lighting::construct(Ptr<_>) -> Ptr<_>),
        entry!(0x00bb_45b0, pp_lighting::destroy(Ptr<_>)),
        entry!(0x00bb_45c0, pp_lighting::rtti(Ptr<_>) -> Ptr<_>),
        entry!(0x00bb_45d0, pp_lighting::create_object() -> u32),
        entry!(0x00bb_5c90, pp_lighting::setup_passes(Ptr<_>, u32) -> u32),
        entry!(0x00bb_5fa0, pp_lighting::get_viewer_strings(Ptr<_>, u32)),
        entry!(
            0x00bb_4540,
            pp_lighting::construct_with_object(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(
            0x00bb_4650,
            pp_lighting::delete_object(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(
            0x00bb_4680,
            pp_lighting::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
        ),
        entry!(0x00bb_5dd0, pp_lighting::own_pass(Ptr<_>, u32) -> u32),
        entry!(
            0x00bb_5ff0,
            pp_lighting::setup_geometry(Ptr<_>, u32) -> bool
        ),
        // The shader manager's creators and the pass-on slots.
        entry!(0x00ba_58b0, creators::make_shader_18() -> Ptr<_>),
        entry!(0x00ba_8a00, creators::texture_set_create_object() -> u32),
        entry!(0x00ba_8a70, creators::link_object(Ptr<_>, u32)),
        entry!(
            0x00ba_8a80,
            creators::register_streamables(Ptr<_>, u32) -> u32
        ),
        entry!(
            0x00ba_8a90,
            creators::get_render_passes(
                Ptr<_>,
                Unread,
                Unread,
                Unread,
                Unread,
                Unread,
                Unread,
            ) -> u32
        ),
        entry!(0x00ba_8aa0, creators::copy_to(Ptr<_>, u32)),
        entry!(0x00ba_3030, tasks::task_destroy(Ptr)),
        entry!(0x00ba_30e0, tasks::task_new(Ptr) -> Ptr),
        entry!(0x00ba_30f0, tasks::set_thread_stage(Ptr, i32, u32)),
        entry!(0x00ba_3130, tasks::wait_thread_stage(Ptr, i32, i32)),
        entry!(
            0x00ba_3390,
            tasks::add_accum_task(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00b5_4ac0, tasks::set_accumulator(u32)),
        entry!(0x00b5_40d0, tasks::lower_counters()),
        entry!(0x00b5_4000, tasks::fov_ratio(f32)),
        entry!(0x00b6_5a90, tasks::append_item(u32, u32, u32, u32, u32) -> bool),
        entry!(0x00b6_30c0, tasks::clear_passes(Ptr)),
        entry!(0x00b6_3a90, tasks::group_items(Ptr) -> u32),
        entry!(0x00b6_3b60, tasks::clear_rooms(Ptr)),
        entry!(0x00b6_3680, tasks::occlusion_result(Ptr, u32, u32) -> u8),
        entry!(0x00b6_d3f0, shadow_maps::take_map(Ptr) -> u32),
        entry!(0x00b6_d4c0, shadow_maps::give_back_map(Ptr, u32)),
        // NiDX9Renderer core setup, capabilities, textures, streams and helpers (gamebryo-056).
        entry!(
            0x00a5_f200,
            dx9_renderer::vertex_color_property_rtti(Ptr) -> u32
        ),
        entry!(
            0x00a5_f4f0,
            dx9_renderer::z_buffer_property_rtti(Ptr) -> u32
        ),
        entry!(
            0x00a5_f500,
            dx9_renderer::z_buffer_property_type(Ptr) -> u32
        ),
        entry!(
            0x00a7_65c0,
            dx9_renderer::pixel_format_not_equal(Ptr, Ptr) -> bool
        ),
        entry!(
            0x00a9_50f0,
            dx9_renderer::vertex_color_property_delete(Ptr, u32) -> Ptr
        ),
        entry!(0x00b7_99a0, dx9_renderer::get_d3d_from_ni(u32, Ptr)),
        entry!(0x00e6_9410, dx9_renderer::load_direct3d_library() -> bool),
        entry!(0x00e6_9460, dx9_renderer::create_direct3d9(u8) -> i32),
        entry!(
            0x00e6_9510,
            dx9_renderer::select_device_type_and_behavior(u32, Ptr, Ptr) -> u8
        ),
        entry!(
            0x00e6_95c0,
            dx9_renderer::find_closest_pixel_format(Ptr<_>, u32) -> u32
        ),
        entry!(0x00e6_95e0, dx9_renderer::max_vertex_count(Ptr<_>) -> u32),
        entry!(0x00e6_95f0, dx9_renderer::flag_8a4(Ptr<_>) -> u8),
        entry!(
            0x00e6_9600,
            dx9_renderer::default_render_target_group(Ptr<_>) -> u32
        ),
        entry!(
            0x00e6_9610,
            dx9_renderer::default_target_back_buffer_count(Ptr<_>) -> u32
        ),
        entry!(
            0x00e6_9620,
            dx9_renderer::default_target_buffer(Ptr<_>) -> u32
        ),
        entry!(
            0x00e6_9640,
            dx9_renderer::create_texture_from_manager(Ptr<_>, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e6_9650,
            dx9_renderer::purge_texture_data(Ptr<_>, u32) -> bool
        ),
        entry!(0x00e6_9660, dx9_renderer::end_frame(Ptr<_>) -> bool),
        entry!(
            0x00e6_98a0,
            dx9_renderer::draw_indexed_triangles(Ptr<_>, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e6_98d0,
            dx9_renderer::draw_indexed_strips(Ptr<_>, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00e6_9900, dx9_renderer::set_batch_words(Ptr<_>, u32, u32)),
        entry!(0x00e6_9920, dx9_renderer::release_batched_nodes(Ptr<_>)),
        entry!(
            0x00e6_9960,
            dx9_renderer::set_render_state_mode(Ptr<_>, u32) -> u32
        ),
        entry!(
            0x00e6_9970,
            dx9_renderer::purge_vertex_shader(Ptr<_>, u32) -> u32
        ),
        entry!(
            0x00e6_99c0,
            dx9_renderer::purge_pixel_shader(Ptr<_>, u32) -> u32
        ),
        entry!(
            0x00e6_9a00,
            dx9_renderer::create_geometry_group(Ptr<_>, u32) -> u32
        ),
        entry!(
            0x00e6_9a20,
            dx9_renderer::set_device_property(Ptr<_>, u32, u32, u32) -> bool
        ),
        entry!(0x00e6_9a60, dx9_renderer::get_system_desc() -> u32),
        entry!(0x00e6_9ad0, dx9_renderer::set_last_error_string(Ptr) -> u32),
        entry!(0x00e6_9b00, dx9_renderer::cast_by_rtti(Ptr, u32) -> u32),
        entry!(0x00e6_9b40, dx9_renderer::stream_chip_at(Ptr, u32) -> u32),
        entry!(
            0x00e6_9b60,
            dx9_renderer::write_packed_vertex(Ptr, Ptr, Ptr, Ptr, u32, u32, u32, u32) -> Ptr
        ),
        entry!(
            0x00e6_9c00,
            dx9_renderer::format_behavior_flags(Ptr<_>) -> u32
        ),
        entry!(
            0x00e6_9c90,
            dx9_renderer::framebuffer_index_to_d3d_format(u32) -> u32
        ),
        entry!(
            0x00e6_9d00,
            dx9_renderer::d3d_format_to_framebuffer_index(u32) -> u32
        ),
        entry!(
            0x00e6_9e50,
            dx9_renderer::presentation_interval_flag(u32) -> u32
        ),
        entry!(
            0x00e6_b8f0,
            dx9_renderer::make_row_major_matrix(Ptr, Ptr, Ptr, f32)
        ),
        entry!(0x00e6_b990, dx9_renderer::init_default_fields(Ptr<_>)),
        entry!(
            0x00e6_bdc0,
            dx9_renderer::create_gpu_program_caches(Ptr<_>, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e6_bf50,
            dx9_renderer::build_present_parameters(
                Ptr<_>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                Ptr,
            ) -> u8
        ),
        entry!(
            0x00e6_c240,
            dx9_renderer::query_device_caps(Ptr<_>, u32) -> u8
        ),
        entry!(
            0x00e6_c550,
            dx9_renderer::create_default_pixel_data(Ptr<_>) -> u8
        ),
        entry!(
            0x00e6_c690,
            dx9_renderer::build_driver_description(Ptr<_>) -> u32
        ),
        entry!(
            0x00e6_c760,
            dx9_renderer::set_global_renderer_word(Ptr<_>, u32) -> bool
        ),
        entry!(
            0x00e6_c770,
            dx9_renderer::global_renderer_word(Ptr<_>) -> u32
        ),
        entry!(
            0x00e6_cf40,
            dx9_renderer::set_screen_space_camera_data(Ptr<_>, Ptr)
        ),
        entry!(
            0x00e6_d710,
            dx9_renderer::purge_geometry_data(Ptr<_>, u32) -> u32
        ),
        entry!(0x00e6_d740, dx9_renderer::free_skin_bone_buffer(Ptr, Ptr)),
        entry!(
            0x00e6_da60,
            dx9_renderer::prepare_geometry_streams(Ptr<_>, Ptr, Ptr, u32, u32) -> bool
        ),
        entry!(
            0x00e6_dc80,
            dx9_renderer::create_rendered_texture_data(Ptr<_>, Ptr, u32) -> bool
        ),
        entry!(
            0x00e6_dcc0,
            dx9_renderer::create_source_cube_map_data(Ptr<_>, Ptr) -> bool
        ),
        entry!(
            0x00e6_dd00,
            dx9_renderer::create_dynamic_texture_data(Ptr<_>, u32) -> bool
        ),
        entry!(
            0x00e6_dd40,
            dx9_renderer::create_rendered_cube_map_data(Ptr<_>, u32) -> bool
        ),
        entry!(
            0x00e6_dd90,
            dx9_renderer::lock_dynamic_texture(Ptr<_>, u32, Ptr) -> u32
        ),
        entry!(
            0x00e6_de70,
            dx9_renderer::unlock_dynamic_texture(Ptr<_>, u32) -> bool
        ),
        entry!(
            0x00e6_df60,
            dx9_renderer::remove_dynamic_texture_data(Ptr<_>, u32) -> bool
        ),
        entry!(
            0x00e6_df80,
            dx9_renderer::remove_rendered_texture_data(Ptr<_>, Ptr) -> bool
        ),
        entry!(
            0x00e6_dfa0,
            dx9_renderer_ops::remove_rendered_cube_map_data(Ptr<_>, u32) -> bool
        ),
        entry!(0x00e6_e6e0, dx9_renderer_ops::set_default_shader(Ptr, u32)),
        entry!(
            0x00e6_ec90,
            dx9_renderer_ops::init_texture_defaults(Ptr<_>) -> u8
        ),
        entry!(
            0x00e6_ee00,
            dx9_renderer_ops::find_or_create_depth_stencil_format(Ptr<_>, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e6_eea0,
            dx9_renderer_ops::begin_using_render_target_group(Ptr<_>, u32, u32) -> bool
        ),
        entry!(
            0x00e6_f100,
            dx9_renderer_ops::validate_render_target_group(Ptr<_>, u32) -> bool
        ),
        entry!(
            0x00e6_f260,
            dx9_renderer_ops::match_depth_stencil_buffer(Ptr<_>, u32, u32) -> bool
        ),
        entry!(
            0x00e6_f310,
            dx9_renderer_ops::clear_buffer(Ptr<_>, u32, u32)
        ),
        entry!(
            0x00e6_f4e0,
            dx9_renderer_ops::take_screenshot_pixel_data(Ptr<_>, Ptr, u32) -> u32
        ),
        entry!(
            0x00e6_f6e0,
            dx9_renderer_ops::fast_copy(Ptr<_>, u32, u32, Ptr, u32, u32) -> bool
        ),
        entry!(
            0x00e6_f840,
            dx9_renderer_ops::copy(Ptr<_>, u32, u32, Ptr, Ptr, u32) -> bool
        ),
        entry!(
            0x00e6_f9b0,
            dx9_renderer_ops::purge_texture_renderer_data(Ptr<_>, u32) -> bool
        ),
        entry!(
            0x00e6_fa90,
            dx9_renderer_ops::release_packed_geometry_arrays(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00e7_0720,
            dx9_renderer_ops::render_strip_particles(Ptr<_>, Ptr)
        ),
        entry!(0x00e7_0be0, dx9_renderer_ops::render_lines(Ptr<_>, Ptr)),
        entry!(0x00e7_11e0, dx9_renderer_ops::end_batch_render(Ptr<_>)),
        entry!(
            0x00e7_18a0,
            dx9_renderer_ops::render_skinned_partitions(Ptr<_>, Ptr, u32, u32, Ptr, Ptr)
        ),
        entry!(
            0x00e7_1cc0,
            dx9_renderer_ops::purge_effect_object(Ptr<_>, u32)
        ),
        entry!(
            0x00e7_1cf0,
            dx9_renderer_ops::purge_geometry_prepack_records(Ptr<_>, u32)
        ),
        entry!(
            0x00e7_1e40,
            dx9_renderer_ops::purge_skin_partition_records(Ptr<_>, u32)
        ),
        entry!(
            0x00e7_23a0,
            dx9_renderer_ops::build_screen_texture_quads(Ptr<_>, Ptr, u32)
        ),
        entry!(
            0x00e7_2980,
            dx9_renderer_ops::precache_unskinned_geometry(
                Ptr<_>,
                u32,
                Ptr,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> bool
        ),
        entry!(
            0x00e7_2aa0,
            dx9_renderer_ops::precache_skinned_partitions(
                Ptr<_>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> bool
        ),
        entry!(
            0x00e7_2cf0,
            dx9_renderer_ops::set_window_target_group(Ptr, u32, u32)
        ),
        entry!(
            0x00e7_2df0,
            dx9_renderer_ops::reset_callback_array_delete(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00e7_2e20,
            dx9_renderer_ops::lost_callback_array_delete(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00e7_2e50,
            dx9_renderer_ops::allocate_shader_list_node(Ptr) -> u32
        ),
        entry!(
            0x00e7_2e60,
            dx9_renderer_ops::initialize(
                Ptr<_>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> u8
        ),
        entry!(0x00e7_36b0, dx9_renderer_ops::reset_device(Ptr<_>) -> bool),
        entry!(
            0x00e7_3eb0,
            dx9_renderer_ops::recreate(Ptr<_>, u32, u32) -> u32
        ),
        entry!(
            0x00e7_3f60,
            dx9_renderer_ops::precache_geometry(Ptr<_>, u32, u32, u32, u32) -> bool
        ),
        entry!(0x00e7_4120, dx9_renderer_ops::perform_precache(Ptr<_>)),
        entry!(
            0x00e7_44b0,
            dx9_renderer_ops::render_geometry_now(Ptr<_>, Ptr)
        ),
        entry!(0x00e7_4a40, dx9_renderer_ops::add_to_batch(Ptr<_>, Ptr)),
        entry!(
            0x00e7_52b0,
            dx9_renderer_ops::register_d3d_shader(Ptr<_>, u32)
        ),
        entry!(
            0x00e7_5310,
            dx9_renderer_ops::unregister_d3d_shader(Ptr<_>, u32)
        ),
        entry!(
            0x00e7_5340,
            dx9_renderer_ops::purge_and_unregister_d3d_shader(Ptr<_>, u32)
        ),
        entry!(0x00e7_5380, dx9_renderer_ops::purge_all_d3d_shaders(Ptr<_>)),
        entry!(0x00e7_57b0, dx9_renderer_ops::renderer_rtti(Ptr<_>) -> u32),
        entry!(
            0x00e7_57c0,
            dx9_renderer_ops::is_widescreen_aspect(Ptr<_>) -> u8
        ),
        entry!(0x00e7_57d0, dx9_renderer_ops::renderer_flags(Ptr<_>) -> u32),
        entry!(
            0x00e7_57e0,
            dx9_renderer_ops::render_state_cull_side(Ptr<_>) -> u32
        ),
        entry!(
            0x00e7_57f0,
            dx9_renderer_ops::render_state_set_slot_50(Ptr<_>, u32) -> bool
        ),
        entry!(
            0x00e7_5810,
            dx9_renderer_ops::current_render_target_group(Ptr<_>) -> u32
        ),
        entry!(0x00e7_5820, dx9_renderer_ops::set_depth_clear(Ptr<_>, f32)),
        entry!(0x00e7_5830, dx9_renderer_ops::depth_clear(Ptr<_>) -> f64),
        entry!(
            0x00e7_5840,
            dx9_renderer_ops::set_background_color_rgb(Ptr<_>, Ptr)
        ),
        entry!(
            0x00e7_58f0,
            dx9_renderer_ops::set_background_color_rgba(Ptr<_>, Ptr)
        ),
        entry!(
            0x00e7_59c0,
            dx9_renderer_ops::get_background_color_rgba(Ptr<_>, Ptr)
        ),
        entry!(
            0x00e7_5a20,
            dx9_renderer_ops::set_stencil_clear(Ptr<_>, u32)
        ),
        entry!(0x00e7_5a30, dx9_renderer_ops::stencil_clear(Ptr<_>) -> u32),
        entry!(
            0x00e7_5a40,
            dx9_renderer_ops::render_state_get_float_38(Ptr<_>) -> f64
        ),
        entry!(
            0x00e7_5a50,
            dx9_renderer_ops::render_state_set_float_40(Ptr<_>, f32) -> u32
        ),
        entry!(
            0x00e7_62f0,
            dx9_renderer_ops::renderer_delete(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(
            0x00e7_a9a0,
            dx9_renderer_ops::get_d3d_format_string(i32) -> u32
        ),
        entry!(
            0x00e7_aed0,
            dx9_renderer_ops::find_device_framebuffer_format(Ptr, u8, u32) -> u32
        ),
        entry!(
            0x00e7_b190,
            dx9_renderer_ops::match_adapter_fullscreen_mode(Ptr, u32, u32, u32, Ptr) -> u32
        ),
        entry!(
            0x00e7_bc90,
            dx9_renderer_ops::construct_adapter_info(Ptr, u32, u32) -> Ptr
        ),
    ];
    all.extend(program_factory::funcs());
    all.extend(program_creator_hlsl::funcs());
    all.extend(constant_map::funcs());
    all.extend(d3d_default_shader::funcs());
    all.extend(d3d_dx9_render_state::funcs());
    all.extend(d3d_dx9_textures::funcs());
    all.extend(d3d_fragment_shader::funcs());
    all.extend(d3d_geometry_buffers::funcs());
    all.extend(d3d_geometry_group::funcs());
    all.extend(d3d_hlsl_shaders::funcs());
    all.extend(d3d_index_buffers::funcs());
    all.extend(d3d_light_manager::funcs());
    all.extend(d3d_pass::funcs());
    all.extend(d3d_program_cache::funcs());
    all.extend(d3d_program_creators::funcs());
    all.extend(d3d_render_state::funcs());
    all.extend(d3d_render_state_group::funcs());
    all.extend(d3d_renderer_helpers::funcs());
    all.extend(d3d_renderer_lifecycle::funcs());
    all.extend(d3d_renderer_misc::funcs());
    all.extend(d3d_shader::funcs());
    all.extend(d3d_shader_declaration::funcs());
    all.extend(d3d_shader_factory::funcs());
    all.extend(d3d_shader_interface::funcs());
    all.extend(d3d_stage_state_pool::funcs());
    all.extend(d3d_static_geometry::funcs());
    all.extend(d3d_system_desc::funcs());
    all.extend(d3d_texture_data::funcs());
    all.extend(d3d_vb_blocks::funcs());
    all.extend(d3d_vertex_packers::funcs());
    all.extend(d3d_xenon_decl::funcs());
    all.extend(decal::funcs());
    all.extend(distant::funcs());
    all.extend(grass::funcs());
    all.extend(image_space::funcs());
    all.extend(materials::funcs());
    all.extend(base_property::funcs());
    all.extend(pass_list::funcs());
    all.extend(passes_1x::funcs());
    all.extend(passes_2x::funcs());
    all.extend(shader_data::funcs());
    all.extend(splatter::funcs());
    all.extend(static_pass::funcs());
    all.extend(texture_set::funcs());
    all.extend(tile::funcs());
    all.extend(tree_property::funcs());
    all.extend(unlit::funcs());
    all.extend(unlit_shader::funcs());
    all.extend(reloads::funcs());
    all.extend(variants::funcs());
    all.extend(unplaced_b_014::funcs());
    all.extend(unplaced_b_015::funcs());
    all.extend(unplaced_b_015_passes::funcs());
    all
}

// Typed from 00bc2940
pub fn initialize(e: &mut engine_core::Engine) {
    const INITIALIZED: u32 = 0x0120_1f70;
    if e.global::<u8>(INITIALIZED) == 0 {
        engine_core::typed_call!(
            crate::culling::FAMILY,
            0x00b4_e270,
            crate::culling::fade::init_sdm(e)
        );
        engine_core::typed_call!(FAMILY, 0x00b6_ba70, shader_util::init_sdm(e));
        e.set_global(INITIALIZED, 1u8);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The double-operand steps round once from the exact result where the `f64` holds it, to
    /// nearest, ties to even.
    #[test]
    fn double_steps_round_once() {
        assert_eq!(mul_d(3.0, 0.5), 1.5);
        assert_eq!(mul_d(1.0, 1.0 + 2f64.powi(-24)), 1.0);
        assert_eq!(mul_d(1.0, 1.0 + 3.0 * 2f64.powi(-24)), 1.0 + 2f32.powi(-22));
        // 3 (1 + 2^-24 + 2^-50) is 0.75 ulp above 3: one rounding gives 3 + 2^-22. Rounding the double
        // to a float first (1 + 2^-23) would give 3 + 1.5 ulp, then 3 + 2^-21.
        assert_eq!(
            mul_d(3.0, 1.0 + 2f64.powi(-24) + 2f64.powi(-50)),
            3.0 + 2f32.powi(-22)
        );
        assert_eq!(div_d(1.0, 3.0), 1.0 / 3.0);
        assert_eq!(div_d(3.0, 2.0), 1.5);
        assert_eq!(add_d(1.0, 0.5), 1.5);
        assert_eq!(add_d(1.0, 2f64.powi(-30)), 1.0);
        assert_eq!(sub_d(1.0, 0.25), 0.75);
        assert_eq!(sub_d(1.0, 2f64.powi(-30)), 1.0);
    }
}
