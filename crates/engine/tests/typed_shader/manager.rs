use super::configure::Configure;
use engine as _;
use engine_core::native_draw::pass_now;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{manager, SHADER};

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const SHADOW_SCENE_NODES: u32 = 0x011f_91c8;

const SHADOW_SCENE_NODE_SET_FOG_PROPERTY: u32 = 0x00b5_4110;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const NEW_OBJECT: u32 = 0x00aa_13e0;

const TLS_CONTEXT: u32 = 0x2b4;

const SET_UP_DONE_011F91C6: u32 = 0x011f_91c6;

const GLOBAL_011F9508: u32 = 0x011f_9508;

const HALF_01016248: u32 = 0x0101_6248;

const ACCUMULATOR_COUNT_011F916C: u32 = 0x011f_916c;

const GLOBAL_011F94F0: u32 = 0x011f_94f0;

fn set_up_rig(e: &mut Engine, old: u32) {
    for page in [
        0x0101_6000,
        0x010a_d000,
        0x011a_9000,
        0x011f_9000,
        0x011f_a000,
        0x011f_f000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(HALF_01016248, 0.5f32);
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1].max(8)).into_ret());
    e.register(NEW_OBJECT, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
    for this_returning in [0x00b6_dd80u32, 0x00b9_7a80, 0x00b6_60d0] {
        e.register(this_returning, |_, a| a[0].into_ret());
    }

    e.register(0x00b7_ff40, |e, a| {
        e.mem.set_u32(a[0] + 4, 1);
        a[0].into_ret()
    });
    e.register(0x00b7_faf0, |_, _| 7u32.into_ret());
    e.register(0x00a5_b690, |_, _| 0x0777_0000u32.into_ret());
    for plain in [
        0x00b7_fe40u32,
        0x00b7_fd50,
        0x00b5_5bb0,
        0x00b5_5560,
        0x00b4_f1a0,
        0x00b6_e450,
        0x00ba_3720,
        0x00b9_7c10,
    ] {
        e.register(plain, |_, _| Ret::default());
    }
    e.register_double(0x00ec_782f, move |e, a| {
        for i in 0..a[2] {
            e.mem.set_u32(a[0] + 4 * i, old);
        }
        Ret::default()
    });
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
}

const FORMAT_00406D00: u32 = 0x0040_6d00;

const SHADER_TABLE_011F9548: u32 = 0x011f_9548;

const LAST_SHADER_INDEX: u32 = 0x22;

const SHADER_1D_SELECT_011F94A6: u32 = 0x011f_94a6;

const NI_POINTER_ASSIGN_00A5F860: u32 = 0x00a5_f860;

const SHADER_4_CREATE: u32 = 0x00bd_4750;

const SHADER_1D_CREATE: u32 = 0x00bb_d0d0;

const NI_STREAM_REGISTER_LOADER: u32 = 0x00a6_4900;

const BS_FOG_PROPERTY_CONSTRUCT: u32 = 0x00bb_8180;

const FOG_DISTANCE_010AD6E0: u32 = 0x010a_d6e0;

const NI_PIXEL_DATA_CONSTRUCT: u32 = 0x00a7_c190;

const PIXELS: u32 = 0x50;

const OFFSETS_IN_BYTES: u32 = 0x5c;

const MIPMAP_LEVELS: u32 = 0x60;

const CUBE_PIXEL_FORMAT_011AAAC8: u32 = 0x011a_aac8;

const FORMAT_PREFS_011A9598: u32 = 0x011a_9598;

const FIXED_STRING_MAKE: u32 = 0x00a5_b690;

const SOURCE_TEXTURE_FROM_PIXELS: u32 = 0x00a5_ff10;

const SOURCE_TEXTURE_FROM_FILE: u32 = 0x00a5_fd70;

const BS_SHADER_MANAGER_GET_TEXTURE: u32 = 0x00b5_5840;

const SOURCE_CUBE_MAP_CREATE: u32 = 0x00a6_1120;

const CRT_SQRT_00EC6040: u32 = 0x00ec_6040;

const CRT_00EC6940: u32 = 0x00ec_6940;

const RENDERER_QUERY_004DC060: u32 = 0x004d_c060;

const CUBE_HALF_SIZE_010240C0: u32 = 0x0102_40c0;

const CUBE_MINUS_HALF_SIZE_0106B9F0: u32 = 0x0106_b9f0;

const CUBE_DEPTH_SQUARED_01017A10: u32 = 0x0101_7a10;

const HALF_01011588: u32 = 0x0101_1588;

const BYTE_SCALE_0101E568: u32 = 0x0101_e568;

const ATTENUATION_CENTRE_010AD890: u32 = 0x010a_d890;

const ZERO_01012060: u32 = 0x0101_2060;

const LOOP_END_0101E704: u32 = 0x0101_e704;

fn counting(e: &mut Engine) {
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
}

fn shader_rig(e: &mut Engine) {
    e.map(0x011f_9000, 0x1000);
    e.set_global(GLOBAL_011F9508, 1u32);
    e.register(0x00b7_a380, |_, _| 0x5001u32.into_ret());
    e.register(0x00bc_59b0, |_, _| 0x5022u32.into_ret());
    e.register(SHADER_4_CREATE, |_, _| 0x5004u32.into_ret());
    e.register(SHADER_1D_CREATE, |_, _| 0x501du32.into_ret());
    e.register(NI_POINTER_ASSIGN_00A5F860, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
}

const PIXEL_DATA_VTABLE: u32 = 0x0f00_7000;

const PIXEL_DATA_DELETE: u32 = 0x0f00_7004;

const TEXTURE_VTABLE: u32 = 0x0f00_8000;

const TEXTURE_DELETE: u32 = 0x0f00_8004;

fn object(e: &mut Engine, vtable: u32, size: u32) -> u32 {
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, vtable);
    object
}

fn textures_rig(e: &mut Engine, inverted: u32) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_7000,
        0x0101_e000,
        0x0102_4000,
        0x0106_b000,
        0x0109_b000,
        0x010a_d000,
        0x011a_a000,
        0x011f_9000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(CUBE_HALF_SIZE_010240C0, 64.0f64);
    e.set_global(CUBE_MINUS_HALF_SIZE_0106B9F0, -64.0f64);
    e.set_global(CUBE_DEPTH_SQUARED_01017A10, 4096.0f64);
    e.set_global(HALF_01011588, 0.5f64);
    e.set_global(BYTE_SCALE_0101E568, 255.0f64);
    e.set_global(ATTENUATION_CENTRE_010AD890, 63.5f64);
    e.set_global(ZERO_01012060, 0.0f64);
    e.set_global(LOOP_END_0101E704, 128.0f32);
    e.set_global(GLOBAL_011F9508, 0x0777_0000u32);
    for word in 0..0x11u32 {
        e.set_global(CUBE_PIXEL_FORMAT_011AAAC8 + 4 * word, 0x100 + word);
    }
    counting(e);
    e.put_vtable(PIXEL_DATA_VTABLE, &[0, PIXEL_DATA_DELETE]);
    e.put_vtable(TEXTURE_VTABLE, &[0, TEXTURE_DELETE]);
    e.register(PIXEL_DATA_DELETE, |_, _| Ret::default());
    e.register(TEXTURE_DELETE, |_, _| Ret::default());
    e.register(NEW_OBJECT, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(NI_PIXEL_DATA_CONSTRUCT, |e, a| {
        let (this, face) = (a[0], a[1] * a[2] * 4);
        let pixels = e.mem.alloc(face * a[5]);
        let offsets = e.mem.alloc(8);
        e.mem.set_u32(offsets + 4, face);
        e.mem.set_u32(this, PIXEL_DATA_VTABLE);
        e.mem.set_u32(this + PIXELS, pixels);
        e.mem.set_u32(this + OFFSETS_IN_BYTES, offsets);
        e.mem.set_u32(this + MIPMAP_LEVELS, a[4]);
        this.into_ret()
    });
    e.register(CRT_SQRT_00EC6040, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
        ..Ret::default()
    });
    e.register(CRT_00EC6940, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32),
        ..Ret::default()
    });
    e.register_double(RENDERER_QUERY_004DC060, move |_, _| inverted.into_ret());

    e.register(FIXED_STRING_MAKE, |e, _| {
        let block = e.mem.alloc(16);
        e.mem.set_u32(block, 1);
        (block + 8).into_ret()
    });
    for maker in [
        SOURCE_TEXTURE_FROM_PIXELS,
        SOURCE_TEXTURE_FROM_FILE,
        SOURCE_CUBE_MAP_CREATE,
    ] {
        e.register(maker, |e, _| object(e, TEXTURE_VTABLE, 8).into_ret());
    }
    e.register(BS_SHADER_MANAGER_GET_TEXTURE, |_, _| Ret::default());
    e.register(FORMAT_00406D00, |_, _| Ret::default());
}

fn fog_rig(e: &mut Engine) {
    e.map(0x010a_d000, 0x1000);
    e.map(0x0101_6000, 0x1000);
    e.set_global(FOG_DISTANCE_010AD6E0, 500_000.0f32);
    e.set_global(HALF_01016248, 0.5f32);
    counting(e);
    e.register(NEW_OBJECT, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(BS_FOG_PROPERTY_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(0x0f00_2000, |_, _| Ret::default());
    e.put_vtable(0x0f00_1000, &[0, 0x0f00_2000]);
}

fn held(e: &mut Engine, count: u32) -> u32 {
    let object = e.mem.alloc(0x64);
    e.mem.set_u32(object, 0x0f00_1000);
    e.mem.set_u32(object + 4, count);
    object
}

const TEXTURE_PALETTE_GET_TEXTURE: u32 = 0x00a6_1b90;

const TEXTURE_PALETTE_SET_TEXTURE: u32 = 0x00a6_1c50;

const FILE_FINDER_011F81DC: u32 = 0x011f_81dc;

const FILE_FINDER_FIND_00AFE0D0: u32 = 0x00af_e0d0;

const NAME_MAKE_00438170: u32 = 0x0043_8170;

const NAME_CLEAN_UP_004381B0: u32 = 0x0043_81b0;

const SOURCE_CUBE_MAP_FROM_FILE_00A60F60: u32 = 0x00a6_0f60;

const NI_POINTER_ASSIGN_0066B0D0: u32 = 0x0066_b0d0;

const KIND_TEST_00653290: u32 = 0x0065_3290;

const DELETE: u32 = 0x0f00_2004;

const LEVELS: u32 = 0x0f00_2098;

fn texture(e: &mut Engine, count: u32, with_data: bool) -> u32 {
    let mut slots = vec![0u32; 0x27];
    slots[1] = DELETE;
    slots[0x26] = LEVELS;
    e.put_vtable(0x0f00_1000, &slots);
    let object = e.mem.alloc(0x40);
    e.mem.set_u32(object, 0x0f00_1000);
    e.mem.set_u32(object + 4, count);
    if with_data {
        let data = e.mem.alloc(8);
        e.mem.set_u32(data, 0x0f00_1000);
        e.mem.set_u32(object + 0x24, data);
    }
    e.mem.set_u32(object + 0x34, 0x5150);
    object
}

fn rig(e: &mut Engine, found: u32, made: u32, levels: u32, kind_ok: bool) {
    e.map(0x011f_8000, 0x2000);
    e.set_global(FILE_FINDER_011F81DC, 0x0f00_9000u32);
    e.set_global(GLOBAL_011F9508, 0x0f00_9100u32);
    e.register(TEXTURE_PALETTE_GET_TEXTURE, |_, _| Ret::default());
    e.register(TEXTURE_PALETTE_SET_TEXTURE, |_, _| Ret::default());
    e.register_double(FILE_FINDER_FIND_00AFE0D0, move |_, _| found.into_ret());
    e.register(NAME_MAKE_00438170, |_, a| (a[0] + 0x100).into_ret());
    e.register(NAME_CLEAN_UP_004381B0, |_, _| Ret::default());
    e.register_double(SOURCE_CUBE_MAP_FROM_FILE_00A60F60, move |_, _| {
        made.into_ret()
    });
    e.register_double(SOURCE_TEXTURE_FROM_FILE, move |_, _| made.into_ret());
    e.register(NI_POINTER_ASSIGN_0066B0D0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(KIND_TEST_00653290, move |_, a| {
        if kind_ok { a[0] } else { 0 }.into_ret()
    });
    e.register_double(LEVELS, move |_, _| levels.into_ret());
    e.register(FORMAT_00406D00, |_, _| Ret::default());
    e.register(DELETE, |_, _| Ret::default());
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
}

const PROFILE_SETTING_011F91BC: u32 = 0x011f_91bc;

const PROFILE_SETTING_011F91C0: u32 = 0x011f_91c0;

fn engine(e: &mut Engine, first: u32, second: u32) {
    e.map(0x011f_9000, 0x1000);
    e.set_global(PROFILE_SETTING_011F91BC, first);
    e.set_global(PROFILE_SETTING_011F91C0, second);
}

const FLOAT_TARGET_01200458: u32 = 0x0120_0458;

const FLOAT_SOURCE_010A9478: u32 = 0x010a_9478;

const STRNICMP: u32 = 0x00ec_7ec0;

const PREFIX_ATI_010A9484: u32 = 0x010a_9484;

const PREFIX_NV_010A9480: u32 = 0x010a_9480;

const PREFIX_IG_010A947C: u32 = 0x010a_947c;

const ATI: u32 = 0x5100;

const NV: u32 = 0x5200;

const IG: u32 = 0x5300;

fn b000s_rig(e: &mut Engine) {
    e.map(0x011f_9180, 0x80);
    e.map(0x011f_9400, 0x100);
    e.map(0x011a_d800, 0x80);
    e.map(FLOAT_TARGET_01200458, 4);
    e.map(FLOAT_SOURCE_010A9478, 4);
    e.set_global(FLOAT_SOURCE_010A9478, 0xb7a7_c5acu32);

    e.register(STRNICMP, |_, a| {
        let hit = matches!(
            (a[0], a[1]),
            (ATI, PREFIX_ATI_010A9484) | (NV, PREFIX_NV_010A9480) | (IG, PREFIX_IG_010A947C)
        );
        u32::from(!hit).into_ret()
    });
}

const CRT_SIN: u32 = 0x00ec_a0a0;

const CRT_COS: u32 = 0x00ec_9f70;

const FIRST_FACTOR: u32 = 0x0101_1588;

const SECOND_FACTOR: u32 = 0x0102_3128;

const REFERENCE_ANGLE: u32 = 0x010a_d6d8;

const ACCUMULATOR: u32 = 0x011f_95ec;

const OBJECT_011F91AC: u32 = 0x011f_91ac;

const HOLDER_011F94BC: u32 = 0x011f_94bc;

const ACCUMULATOR_ARRAY_011F9170: u32 = 0x011f_9170;

const TEXTURE_011F9510: u32 = 0x011f_9510;

const KEEP_VALUE_00B8CAD0: u32 = 0x00b8_cad0;

const SECOND_ACCUMULATOR_011F95F0: u32 = 0x011f_95f0;

const STRCPY_S: u32 = 0x00ec_65a6;

const STRRCHR: u32 = 0x00ec_6e30;

const IMAGE_SPACE_TEXTURE_GET_TEXTURE: u32 = 0x00ba_3780;

const IMAGE_SPACE_TEXTURE_RETURN_RENDERED: u32 = 0x00ba_39a0;

const ACCUMULATOR_INDEX_011F9168: u32 = 0x011f_9168;

const GET_PROPERTY: u32 = 0x00a5_9d30;

const REMOVE_PROPERTY: u32 = 0x00a5_b230;

const ATTACH_PROPERTY: u32 = 0x0043_9410;

const UPDATE_PROPERTIES: u32 = 0x00a5_a040;

const OBJECT_TYPE_FUNCTION_011F91EC: u32 = 0x011f_91ec;

const DEBUG_SHADER_011F956C: u32 = 0x011f_956c;

const DEBUG_SHADER_CREATE: u32 = 0x00bd_23f0;

const DEBUG_SHADER_00BD1CF0: u32 = 0x00bd_1cf0;

const QUERY_00B97900: u32 = 0x00b9_7900;

const RENDERER_OBJECT_011F4748: u32 = 0x011f_4748;

const SHADER_RTTI_012021B8: u32 = 0x0120_21b8;

const SHADER_RTTI_01202040: u32 = 0x0120_2040;

const DEFAULT_VALUE_0102F0F8: u32 = 0x0102_f0f8;

const STOP_RENDER_THREADS: u32 = 0x00ba_2d80;

const MATERIAL_PROPERTY_CONSTRUCT: u32 = 0x00a7_5650;

const OBJECT_00654640: u32 = 0x0065_4640;

const SCOPE_CONSTRUCT_004AD0C0: u32 = 0x004a_d0c0;

fn eax(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn stub(e: &mut Engine, addrs: &[u32]) {
    for &addr in addrs {
        e.register(addr, |_, _| Ret::default());
    }
}

fn b047_engine(e: &mut Engine) {
    for page in [
        0x011f_9000u32,
        0x011f_a000,
        0x011a_d000,
        0x0102_f000,
        0x0109_b000,
        0x0120_0000,
        0x011f_4000,
        0x0101_1000,
        0x0102_3000,
        0x010a_d000,
    ] {
        e.map(page, 0x1000);
    }
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], value);
        eax(value)
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        eax(value)
    });
    e.register(MEMORY_ALLOCATE, |e, a| eax(e.mem.alloc(a[1].max(4))));
    stub(e, &[MEMORY_DEALLOCATE]);
}

fn b047_object(e: &mut Engine, count: u32) -> u32 {
    let slots: Vec<u32> = (0..0x50).map(|slot| 0x0000_7000 + 4 * slot).collect();
    e.put_vtable(0x0f00_0000, &slots);
    let b047_object = e.mem.alloc(0x100);
    e.mem.set_u32(b047_object, 0x0f00_0000);
    e.mem.set_u32(b047_object + 4, count);
    b047_object
}

fn filename_engine(e: &mut Engine) {
    b047_engine(e);
    e.register(STRCPY_S, |e, a| {
        let text = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    e.register(STRRCHR, |e, a| {
        let text = e.mem.cstr(a[0]);
        let found = text.iter().rposition(|&c| u32::from(c) == a[1]);
        eax(found.map_or(0, |at| a[0] + at as u32))
    });
    e.register(STRNICMP, |e, a| {
        let text = e.mem.cstr(a[0]);
        eax(u32::from(!text.to_ascii_lowercase().starts_with(b"data")))
    });
    e.register(FORMAT_00406D00, |_, _| Ret::default());
}

fn node(e: &mut Engine, children: &[u32]) -> u32 {
    let node = b047_object(e, 1);
    let list = e.mem.alloc(4 * children.len() as u32 + 4);
    for (index, &child) in children.iter().enumerate() {
        e.mem.set_u32(list + 4 * index as u32, child);
    }
    e.mem.set_u32(node + 0xa0, list);
    e.mem.set_u16(node + 0xa6, children.len() as u16);
    node
}

fn kind_slots(e: &mut Engine) {
    e.register(0x0000_700c, |e, a| {
        eax(if e.mem.u32(a[0] + 0xf0) != 0 { a[0] } else { 0 })
    });
    e.register(0x0000_7018, |e, a| eax(e.mem.u32(a[0] + 0xf4)));
}

fn geometry(e: &mut Engine) -> u32 {
    let geometry = b047_object(e, 1);
    e.mem.set_u32(geometry + 0xf4, 1);
    geometry
}

fn shader(e: &mut Engine, class: u32) -> u32 {
    let slots: Vec<u32> = (0..0x50).map(|slot| 0x0000_8000 + 4 * slot).collect();
    e.put_vtable(0x0f10_0000 + class % 0x100 * 0x400, &slots);
    let shader = e.mem.alloc(0x10);
    e.mem.set_u32(shader, 0x0f10_0000 + class % 0x100 * 0x400);
    e.mem.set_u32(shader + 4, class);
    shader
}

fn prepare_engine(e: &mut Engine) {
    b047_engine(e);
    e.register(0x0000_8008, |e, a| eax(e.mem.u32(a[0] + 4)));
    e.register(0x0000_8118, |_, _| eax(0x5555));
    stub(
        e,
        &[
            0x0000_8050,
            REMOVE_PROPERTY,
            ATTACH_PROPERTY,
            FORMAT_00406D00,
        ],
    );
    e.register(0x0000_7030, |_, _| eax(0));
    e.register(0x0000_70b0, |_, _| eax(0));
    e.register(0x0000_7f00, |_, _| Ret::default());
}

const OBJECT_011F91A8: u32 = 0x011f_91a8;

const NI_FILE_GET_FILE: u32 = 0x00aa_1a20;

const RTTI_0126F554: u32 = 0x0126_f554;

const IMAGE_SPACE_MANAGER_00B8B3B0: u32 = 0x00b8_b3b0;

const RESET_00BA50D0: u32 = 0x00ba_50d0;

const RESET_00BC0940: u32 = 0x00bc_0940;

const RESET_00BC4610: u32 = 0x00bc_4610;

const DESTRUCTOR_00B97690: u32 = 0x00b9_7690;

const DESTRUCTOR_00B6F0B0: u32 = 0x00b6_f0b0;

const CONSTRUCTOR_00B97A80: u32 = 0x00b9_7a80;

const CONSTRUCTOR_00B6DD80: u32 = 0x00b6_dd80;

const METHOD_00B6E450: u32 = 0x00b6_e450;

const GLOBAL_011F91E0: u32 = 0x011f_91e0;

const SLOT_IS_GEOMETRY: u32 = 0x18;

const SLOT_IS_NODE: u32 = 0x0c;

const SPRINTF_S_00406D00: u32 = 0x0040_6d00;

fn n012_rig(e: &mut Engine) {
    e.map(0x011f_9000, 0x2000);
}

fn scene_object(e: &mut Engine, geometry: bool, node: bool) -> u32 {
    let mut slots = [0u32; 8];
    slots[SLOT_IS_NODE as usize / 4] = 0x0f00_e000;
    slots[SLOT_IS_GEOMETRY as usize / 4] = 0x0f00_e010;
    e.put_vtable(0x0f00_e100, &slots);
    e.register(0x0f00_e000, |e, a| e.mem.u32(a[0] + 0x14).into_ret());
    e.register(0x0f00_e010, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
    let object = e.mem.alloc(0xb0);
    e.mem.set_u32(object, 0x0f00_e100);
    e.mem.set_u32(object + 0x10, u32::from(geometry));
    if node {
        e.mem.set_u32(object + 0x14, object);
    }
    object
}

fn children(e: &mut Engine, node: u32, items: &[u32]) {
    let buffer = e.mem.alloc(4 * items.len() as u32);
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(buffer + 4 * i as u32, *item);
    }
    e.mem.set_u32(node + 0xa0, buffer);
    e.mem.set_u16(node + 0xa6, items.len() as u16);
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::archives::ARCHIVES)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::render::RENDER)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn set_shadow_node() {
    Diff::new(entry!(0x0070_b760, manager::set_shadow_node(Ptr, u8)))
        .with(check)
        .setup(|e, _| {
            e.map(SHADOW_SCENE_NODES, 0x40);
            let node = e.mem.alloc(0x130);
            args![node, 0xffff_ff03u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn store_shadow_node() {
    Diff::new(entry!(0x00b4_f2f0, manager::store_shadow_node(u32, Ptr)))
        .with(check)
        .setup(|e, _| {
            e.map(SHADOW_SCENE_NODES, 0x40);
            args![2u32, 0x1234_5678u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_fog_property() {
    Diff::new(entry!(0x00b5_5540, manager::set_fog_property(u32, Ptr)))
        .with(check)
        .setup(|e, _| {
            e.map(SHADOW_SCENE_NODES, 0x40);
            e.mem.set_u32(SHADOW_SCENE_NODES + 4, 0x5000);
            e.register(SHADOW_SCENE_NODE_SET_FOG_PROPERTY, |_, _| Ret::default());
            args![1u32, 0x6000u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn initialize() {
    Diff::new(entry!(0x00b5_7420, manager::initialize()))
        .with(check)
        .setup(|e, _| {
            set_up_rig(e, 0);
            e.set_global(GLOBAL_011F9508, 1u32);
            e.set_global(ACCUMULATOR_COUNT_011F916C, 2u32);
            e.set_global(GLOBAL_011F94F0, 0x4444u32);
            let tls = e.tls();
            e.mem.set_u32(tls + TLS_CONTEXT, 9);
            e.register_double(0x00b5_5bb0, move |e, _| {
                assert_eq!(e.mem.u32(tls + TLS_CONTEXT), 5);
                Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_7420, manager::initialize()))
        .with(check)
        .setup(|e, _| {
            set_up_rig(e, 0);
            e.register(0x00b7_ff40, |_, a| a[0].into_ret());
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_7420, manager::initialize()))
        .with(check)
        .setup(|e, _| {
            set_up_rig(e, 0);
            let old = e.mem.alloc(8);
            e.put_vtable(0x0f00_1000, &[0, 0x0f00_2000]);
            e.mem.set_u32(old, 0x0f00_1000);
            e.mem.set_u32(old + 4, 1);
            e.register(0x0f00_2000, |_, _| Ret::default());
            e.register_double(0x00ec_782f, move |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u32(a[0] + 4 * i, old);
                }
                Ret::default()
            });
            e.set_global(SET_UP_DONE_011F91C6, 1u8);
            e.set_global(ACCUMULATOR_COUNT_011F916C, 1u32);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn get_shader() {
    for (index, creator) in [
        (2u32, 0x00ba_cf00),
        (3, 0x00bd_5920),
        (5, 0x00bd_2e70),
        (6, 0x00bb_2c00),
        (7, 0x00b8_0e70),
        (8, 0x00bb_6e30),
        (9, 0x00bd_23f0),
        (0xa, 0x00b8_a390),
        (0xd, 0x00bd_14b0),
        (0xe, 0x00bc_fb00),
        (0xf, 0x00bc_d680),
        (0x10, 0x00bc_c0a0),
        (0x11, 0x00b8_6de0),
        (0x18, 0x00ba_58b0),
        (0x19, 0x00bc_10e0),
        (0x1a, 0x00bc_4af0),
        (0x1e, 0x00bb_0660),
        (0x20, 0x00bc_ae90),
        (0x21, 0x00bc_93c0),
    ] {
        Diff::new(entry!(0x00b5_5560, manager::get_shader(u32) -> Ptr))
            .with(check)
            .setup(move |e, _| {
                shader_rig(e);
                e.register_double(creator, move |_, _| (0x5000 + index).into_ret());
                vec![index]
            })
            .run()
            .assert_same();
    }
    Diff::new(entry!(0x00b5_5560, manager::get_shader(u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            shader_rig(e);
            let tls = e.tls();
            e.mem.set_u32(tls + TLS_CONTEXT, 9);
            e.register_double(0x00b7_a380, move |e, _| {
                assert_eq!(e.mem.u32(tls + TLS_CONTEXT), 5);
                0x5001u32.into_ret()
            });
            args![1u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_5560, manager::get_shader(u32) -> Ptr))
        .with(check)
        .inputs(&[Input::Of(&[
            0,
            4,
            LAST_SHADER_INDEX,
            LAST_SHADER_INDEX + 1,
            u32::MAX,
        ])])
        .setup(|e, c| {
            shader_rig(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_5560, manager::get_shader(u32) -> Ptr))
        .with(check)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            shader_rig(e);
            let tls = e.tls();
            e.mem.set_u32(tls + TLS_CONTEXT, 9);
            e.mem.set_u32(SHADER_TABLE_011F9548 + 4, 0x7777);
            e.set_global(GLOBAL_011F9508, c.word(0));
            args![1u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_5560, manager::get_shader(u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            shader_rig(e);
            args![0x1du32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_5560, manager::get_shader(u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            shader_rig(e);
            e.set_global(SHADER_1D_SELECT_011F94A6, 1u8);
            args![0x1du32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn create_textures() {
    // Six 128×128 cube faces and a separate 128×128 attenuation map.
    let texture_calls = 10 * 128 * 128;
    Diff::new(entry!(0x00b5_5bb0, manager::create_textures()))
        .with(check)
        .max_calls(texture_calls)
        .setup(|e, _| {
            textures_rig(e, 0);
            e.register(SOURCE_TEXTURE_FROM_PIXELS, |e, a| {
                if a[2] != FORMAT_PREFS_011A9598 {
                    assert_eq!(e.mem.bytes(a[2], 12), [2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
                }
                object(e, TEXTURE_VTABLE, 8).into_ret()
            });
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_5bb0, manager::create_textures()))
        .with(check)
        .max_calls(texture_calls)
        .setup(|e, _| {
            textures_rig(e, 1);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn register_streamables() {
    Diff::new(entry!(0x00b4_f1a0, manager::register_streamables()))
        .with(check)
        .setup(|e, _| {
            e.register(NI_STREAM_REGISTER_LOADER, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn set_scene_fog() {
    Diff::new(entry!(0x00b5_4110, manager::set_scene_fog(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            fog_rig(e);
            let node = e.mem.alloc(0x200);
            let old = held(e, 1);
            e.mem.set_u32(node + 0x134, old);
            args![node, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_4110, manager::set_scene_fog(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            fog_rig(e);
            let node = e.mem.alloc(0x200);
            let fog = held(e, 0);
            args![node, fog].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_4110, manager::set_scene_fog(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            fog_rig(e);
            let node = e.mem.alloc(0x200);
            let _fog = held(e, 0);
            let other = held(e, 0);
            args![node, other].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn get_texture() {
    Diff::new(entry!(
        0x00b5_5840,
        manager::get_texture(Ptr, bool, Ptr, bool, bool)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 1, 0, 0, true);
        let held = texture(e, 1, true);
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, held);
        args![0x7000u32, 0u32, slot, 1u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b5_5840,
        manager::get_texture(Ptr, bool, Ptr, bool, bool)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 1, 0, 0, true);
        let slot = e.mem.alloc(4);
        args![0x7000u32, 1u32, slot, 1u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b5_5840,
        manager::get_texture(Ptr, bool, Ptr, bool, bool)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 1, 0, 0, true);
        let held = texture(e, 2, true);
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, held);
        args![0u32, 1u32, slot, 1u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn pixel_profile() {
    Diff::new(entry!(0x00b4_f380,manager::pixel_profile(u8) -> u32))
        .with(check)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
            Input::Of(&[0x100, 0x101]),
        ])
        .setup(|e, c| {
            engine(e, 8 - c.word(0), c.word(0));
            vec![c.word(1)]
        })
        .run()
        .assert_same();
}
#[test]
fn vertex_profile() {
    Diff::new(entry!(0x00b4_f3e0,manager::vertex_profile() -> u32))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, c| {
            engine(e, 8 - c.word(0), c.word(0));
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn shader_level_string() {
    Diff::new(entry!(0x00b4_f4a0,manager::shader_level_string() -> u32))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, c| {
            engine(e, 8 - c.word(0), c.word(0));
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn configure_device() {
    for (pixel, vertex, force, device, driver, limit) in [
        (0x200, 0x200, 0, 0, ATI, 0x200),
        (0x200, 0x200, 0, 0x5000, 0, 0x200),
        (0x300, 0x300, 0, 0x5000, ATI, 0x60),
        (0x300, 0x200, 0, 0x5000, ATI, 0x61),
        (0x200, 0x300, 0, 0x5000, NV, 0xff),
        (0x300, 0x300, 0, 0x5000, NV, 0x100),
        (0x200, 0x200, 0, 0x5000, IG, u32::MAX),
        (0x300, 0x300, 1, 0x5000, IG, 0x100),
        (0x200, 0x200, 0, 0x5000, 0x5400, 0x100),
        (0x100, 0x200, 0, 0x5000, NV, 0x100),
        (0x200, 0x100, 0, 0x5000, ATI, 0x100),
        (0, 0x200, 1, 0x5000, IG, 0x100),
        (0x200, 0, 0, 0x5000, NV, 0x100),
    ] {
        Diff::new(entry!(
            0x00b4_f710,
            manager::configure_device(u32, u32, u8, Ptr, Ptr, i32)
        ))
        .with(check)
        .setup(move |e, _| {
            b000s_rig(e);
            e.set_global(PROFILE_SETTING_011F91BC, 9u32);
            e.set_global(0x011f_91d8, 0x51u32);
            e.set_global(0x011f_941e, 1u8);
            e.set_global(0x011a_d80e, 1u8);
            e.set_global(0x011f_94d8, 1u8);
            e.set_global(0x011f_94e4, 0x55u8);
            if driver == ATI {
                e.set_global(FLOAT_SOURCE_010A9478, 0x7f80_0123u32);
            }
            vec![pixel, vertex, force, device, driver, limit]
        })
        .run()
        .assert_same();
    }
}
#[test]
fn set_viewport() {
    Diff::new(entry!(0x00b4_f300, manager::set_viewport(u32)))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            let rect = e.mem.alloc(0x10);
            for (offset, value) in [(0, 10i32), (4, 50), (8, 31), (0xc, 7)] {
                e.mem.set_i32(rect + offset, value);
            }
            args![rect].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_f300, manager::set_viewport(u32)))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            let rect = e.mem.alloc(0x10);
            for (offset, value) in [(0, 10i32), (4, 50), (8, 31), (0xc, 7)] {
                e.mem.set_i32(rect + offset, value);
            }
            e.mem.set_i32(rect + 8, 5);
            args![rect].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn update_image_space() {
    Diff::new(entry!(0x00b4_f430, manager::update_image_space(u32)))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            stub(e, &[KEEP_VALUE_00B8CAD0]);
            e.set_global(OBJECT_011F91AC, 0x4400u32);
            args![9u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn next_accumulator() {
    Diff::new(entry!(0x00b5_40f0, manager::next_accumulator() -> u32))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            e.set_global(SECOND_ACCUMULATOR_011F95F0, 0x55u32);
            let node = e.mem.alloc(0x140);
            e.mem.set_u32(node + 0x134, 0x77);
            e.set_global(SHADOW_SCENE_NODES + 8, node);
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(array + 4, 0x88);
            e.set_global(ACCUMULATOR_ARRAY_011F9170, array);
            e.set_global(ACCUMULATOR_INDEX_011F9168, 1u32);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn return_depth_texture() {
    Diff::new(entry!(0x00b5_40b0, manager::return_depth_texture() -> u32))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            e.register(IMAGE_SPACE_TEXTURE_GET_TEXTURE, |_, _| eax(0x66));
            e.register(IMAGE_SPACE_TEXTURE_RETURN_RENDERED, |_, _| eax(1));
            e.set_global(OBJECT_011F91AC, 0x4000u32);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn modified_texture_filename() {
    Diff::new(entry!(
        0x00b4_f5e0,
        manager::modified_texture_filename(u32, u32, u32, u8)
    ))
    .with(check)
    .setup(|e, _| {
        filename_engine(e);
        let destination = e.mem.alloc(0x104);
        let source = e.mem.alloc(0x40);
        e.mem.set_cstr(source, b"textures\\rock_d.dds");
        e.mem.set_u8(destination, 0x41);
        args![destination, source, 0x5000u32, 1u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b4_f5e0,
        manager::modified_texture_filename(u32, u32, u32, u8)
    ))
    .with(check)
    .setup(|e, _| {
        filename_engine(e);
        let destination = e.mem.alloc(0x104);
        let source = e.mem.alloc(0x40);
        e.mem.set_u8(destination, 0x41);
        e.mem.set_cstr(source, b"Data\\a.dds");
        args![destination, source, 0x5000u32, 1u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b4_f5e0,
        manager::modified_texture_filename(u32, u32, u32, u8)
    ))
    .with(check)
    .setup(|e, _| {
        filename_engine(e);
        let destination = e.mem.alloc(0x104);
        let source = e.mem.alloc(0x40);
        e.mem.set_u8(destination, 0x41);
        e.mem.set_cstr(source, b"x\\a_b.dds");
        args![destination, source, 0x5000u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b4_f5e0,
        manager::modified_texture_filename(u32, u32, u32, u8)
    ))
    .with(check)
    .setup(|e, _| {
        filename_engine(e);
        let destination = e.mem.alloc(0x104);
        let source = e.mem.alloc(0x40);
        e.mem.set_u8(destination, 0x41);
        e.mem.set_cstr(source, b"a_b\\c.dds");
        args![destination, source, 0x5000u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b4_f5e0,
        manager::modified_texture_filename(u32, u32, u32, u8)
    ))
    .with(check)
    .setup(|e, _| {
        filename_engine(e);
        let destination = e.mem.alloc(0x104);
        let source = e.mem.alloc(0x40);
        e.mem.set_u8(destination, 0x41);
        e.mem.set_cstr(source, b"plain");
        args![destination, source, 0x5000u32, 1u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn reset() {
    Diff::new(entry!(0x00b5_4280, manager::reset(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            e.map(FIRST_FACTOR, 8);
            e.map(REFERENCE_ANGLE, 8);
            e.set_global(FIRST_FACTOR, 0.5f64);
            e.set_global(SECOND_FACTOR, 2.0f64);
            e.set_global(REFERENCE_ANGLE, 3.0f64);
            e.register(CRT_SIN, |_, _| Ret {
                st0: 1.0,
                ..Ret::default()
            });
            e.register(CRT_COS, |_, _| Ret {
                st0: 1.0,
                ..Ret::default()
            });
            stub(e, &[0x0000_7004]);
            let shader = b047_object(e, 1);
            let texture = b047_object(e, 3);
            e.set_global(SHADER_TABLE_011F9548 + 0x10, shader);
            e.set_global(TEXTURE_011F9510, texture);
            e.set_global(ACCUMULATOR, texture);
            e.set_global(OBJECT_011F91AC, 0x99u32);
            e.set_global(DEFAULT_VALUE_0102F0F8, 0.25f32);
            let this = e.mem.alloc(4);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn shutdown() {
    Diff::new(entry!(0x00b5_4630, manager::shutdown(u8)))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            let simple = [
                0x00b6_2a20u32,
                0x00b5_9940,
                0x00ba_50d0,
                0x00bc_0940,
                0x00bc_4610,
                0x00b9_7690,
                0x00b6_f0b0,
                FORMAT_00406D00,
                STOP_RENDER_THREADS,
                0x00a2_9680,
                0x00ec_5fce,
                0x0000_7004,
            ];
            stub(e, &simple);
            let leaking = b047_object(e, 3);
            e.set_global(SHADER_TABLE_011F9548 + 4, leaking);
            e.set_global(OBJECT_011F91AC, 0x4400u32);
            let holder = e.mem.alloc(4);
            e.mem.set_u32(holder, 0x8008);
            e.mem.map(0x8000, 0x10);
            e.mem.set_u32(0x8000, 2);
            e.set_global(HOLDER_011F94BC, holder);
            let renderer = b047_object(e, 1);
            e.set_global(GLOBAL_011F9508, renderer);
            let accumulators = e.mem.alloc(0xc) + 4;
            e.mem.set_u32(accumulators - 4, 2);
            let accumulator = b047_object(e, 1);
            e.mem.set_u32(accumulators + 4, accumulator);
            e.set_global(ACCUMULATOR_ARRAY_011F9170, accumulators);
            e.set_global(ACCUMULATOR_COUNT_011F916C, 2u32);
            args![1u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_4630, manager::shutdown(u8)))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            let simple = [
                0x00b6_2a20u32,
                0x00b5_9940,
                0x00ba_50d0,
                0x00bc_0940,
                0x00bc_4610,
                0x00b9_7690,
                0x00b6_f0b0,
                FORMAT_00406D00,
                STOP_RENDER_THREADS,
                0x00a2_9680,
                0x00ec_5fce,
                0x0000_7004,
            ];
            stub(e, &simple);
            let leaking = b047_object(e, 3);
            e.set_global(SHADER_TABLE_011F9548 + 4, leaking);
            e.set_global(OBJECT_011F91AC, 0x4400u32);
            let holder = e.mem.alloc(4);
            e.mem.set_u32(holder, 0x8008);
            e.mem.map(0x8000, 0x10);
            e.mem.set_u32(0x8000, 2);
            e.set_global(HOLDER_011F94BC, holder);
            let renderer = b047_object(e, 1);
            e.set_global(GLOBAL_011F9508, renderer);
            let accumulators = e.mem.alloc(0xc) + 4;
            e.mem.set_u32(accumulators - 4, 2);
            let accumulator = b047_object(e, 1);
            e.mem.set_u32(accumulators + 4, accumulator);
            e.set_global(ACCUMULATOR_ARRAY_011F9170, 0u32);
            e.set_global(ACCUMULATOR_COUNT_011F916C, 0u32);
            args![0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_object_type() {
    Diff::new(entry!(0x00b5_5b80, manager::set_object_type(u32)))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            kind_slots(e);
            e.register(GET_PROPERTY, |_, _| eax(0));
            let leaf = geometry(e);
            let root = node(e, &[0, leaf]);
            e.mem.set_u32(root + 0xf0, 1);
            e.register(0x0000_9000, |_, _| eax(4));
            e.set_global(OBJECT_TYPE_FUNCTION_011F91EC, 0x0000_9000u32);
            args![root].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_5b80, manager::set_object_type(u32)))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            kind_slots(e);
            e.register(GET_PROPERTY, |_, _| eax(0));
            let leaf = geometry(e);
            let root = node(e, &[0, leaf]);
            e.mem.set_u32(root + 0xf0, 1);
            e.register(0x0000_9000, |_, _| eax(4));
            e.set_global(OBJECT_TYPE_FUNCTION_011F91EC, 0x0000_9000u32);
            args![0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_5b80, manager::set_object_type(u32)))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            kind_slots(e);
            e.register(GET_PROPERTY, |_, _| eax(0));
            let leaf = geometry(e);
            let root = node(e, &[0, leaf]);
            e.mem.set_u32(root + 0xf0, 1);
            e.register(0x0000_9000, |_, _| eax(4));
            e.set_global(OBJECT_TYPE_FUNCTION_011F91EC, 0u32);
            let other = b047_object(e, 1);
            args![other].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_object_type_recurse() {
    Diff::new(entry!(
        0x00b5_5360,
        manager::set_object_type_recurse(u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        b047_engine(e);
        kind_slots(e);
        e.register(GET_PROPERTY, |_, _| eax(0));
        let leaf = geometry(e);
        let root = node(e, &[0, leaf]);
        e.mem.set_u32(root + 0xf0, 1);
        e.register(0x0000_9000, |_, _| eax(4));
        e.set_global(OBJECT_TYPE_FUNCTION_011F91EC, 0u32);
        let other = b047_object(e, 1);
        args![other, 9u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn update_material_recurse() {
    Diff::new(entry!(
        0x00b5_5480,
        manager::update_material_recurse(u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        b047_engine(e);
        kind_slots(e);
        let first = e.mem.alloc(0x40);
        let shader_property = e.mem.alloc(0x40);
        e.mem.set_u32(shader_property + 0x20, 0x2000_0000);
        e.register_double(GET_PROPERTY, move |_, a| {
            eax(if a[1] == 2 { first } else { shader_property })
        });
        let leaf = geometry(e);
        let root = node(e, &[leaf, 0]);
        e.mem.set_u32(root + 0xf0, 1);
        args![root, 0x1234u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b5_5480,
        manager::update_material_recurse(u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        b047_engine(e);
        kind_slots(e);
        let first = e.mem.alloc(0x40);
        let shader_property = e.mem.alloc(0x40);
        e.register_double(GET_PROPERTY, move |_, a| {
            eax(if a[1] == 2 { first } else { shader_property })
        });
        let leaf = geometry(e);
        let root = node(e, &[leaf, 0]);
        e.mem.set_u32(root + 0xf0, 1);
        e.mem.set_u32(shader_property + 0x20, 0);
        args![leaf, 0x99u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn create_debug_shader() {
    Diff::new(entry!(0x00b5_5a10, manager::create_debug_shader()))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            e.register(DEBUG_SHADER_CREATE, |e, _| {
                let context = e.tls() + TLS_CONTEXT;
                assert_eq!(e.mem.u32(context), 5);
                eax(0x4400)
            });
            e.register(NI_POINTER_ASSIGN_00A5F860, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            stub(e, &[DEBUG_SHADER_00BD1CF0]);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_5a10, manager::create_debug_shader()))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            e.register(DEBUG_SHADER_CREATE, |e, _| {
                let context = e.tls() + TLS_CONTEXT;
                assert_eq!(e.mem.u32(context), 5);
                eax(0x4400)
            });
            e.register(NI_POINTER_ASSIGN_00A5F860, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            stub(e, &[DEBUG_SHADER_00BD1CF0]);
            e.set_global(GLOBAL_011F9508, 1u32);
            let context = e.tls() + TLS_CONTEXT;
            e.mem.set_u32(context, 3);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_5a10, manager::create_debug_shader()))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            e.register(NI_POINTER_ASSIGN_00A5F860, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            stub(e, &[DEBUG_SHADER_00BD1CF0]);
            e.set_global(GLOBAL_011F9508, 1u32);
            let context = e.tls() + TLS_CONTEXT;
            e.mem.set_u32(context, 3);
            e.set_global(DEBUG_SHADER_011F956C, 0u32);
            e.register(DEBUG_SHADER_CREATE, |_, _| eax(0));
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn select_effect() {
    Diff::new(entry!(0x00b5_5ac0, manager::select_effect(u32, u32, u32)))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            e.register(QUERY_00B97900, |e, a| {
                assert_eq!((e.mem.u32(a[2]), e.mem.u32(a[3])), (7, 8));
                Ret::default()
            });
            stub(e, &[0x0000_70dc]);
            let state = b047_object(e, 1);
            let renderer = e.mem.alloc(0x900);
            e.mem.set_u32(renderer + 0x8b8, state);
            e.set_global(GLOBAL_011F9508, renderer);
            e.set_global(OBJECT_011F91AC, 0x4400u32);
            args![2u32, 7u32, 8u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_5ac0, manager::select_effect(u32, u32, u32)))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            let seen = e.mem.alloc(8);
            e.register_double(QUERY_00B97900, move |e, _| {
                let pass = pass_now().map_or(0, |p| p.index() as u32 + 1);
                e.mem.set_u32(seen, pass);
                Ret::default()
            });
            e.register_double(0x0000_70dc, move |e, _| {
                let pass = pass_now().map_or(0, |p| p.index() as u32 + 1);
                let sum = e.mem.u32(seen + 4) + pass;
                e.mem.set_u32(seen + 4, sum);
                Ret::default()
            });
            let state = b047_object(e, 1);
            let renderer = e.mem.alloc(0x900);
            e.mem.set_u32(renderer + 0x8b8, state);
            e.set_global(GLOBAL_011F9508, renderer);
            e.set_global(OBJECT_011F91AC, 0x4400u32);
            args![2u32, 7u32, 8u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn prepare_geometry() {
    Diff::new(entry!(
        0x00b5_79e0,
        manager::prepare_geometry(u32, u32, u8, u8)
    ))
    .with(check)
    .inputs(&[
        Input::Of(&[SHADER_RTTI_01202040, 0x0120_0508, 0]),
        Input::Flag,
    ])
    .setup(|e, c| {
        prepare_engine(e);
        let slot30 = c.word(1);
        e.register_double(0x0000_7030, move |_, _| eax(slot30));
        let property = b047_object(e, 1);
        e.mem.set_u32(property + 0x58, 3);
        e.register_double(GET_PROPERTY, move |_, _| eax(property));
        let first = shader(e, c.word(0));
        e.set_global(GLOBAL_011F9508, 1u32);
        e.set_global(SHADER_TABLE_011F9548 + 12, first);
        let geometry = b047_object(e, 1);
        let properties = e.mem.alloc(0x40);
        e.mem.set_u8(properties + 0x38, 0x80);
        e.mem.set_u32(geometry + 0xb8, properties);
        let renderer = e.mem.alloc(4);
        e.put_vtable(0x0f20_0000, &[0x0000_7f00u32; 0x3c]);
        e.mem.set_u32(renderer, 0x0f20_0000);
        e.set_global(RENDERER_OBJECT_011F4748, renderer);
        args![geometry, 0u32, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b5_79e0,
        manager::prepare_geometry(u32, u32, u8, u8)
    ))
    .with(check)
    .setup(|e, _| {
        prepare_engine(e);
        let property = b047_object(e, 1);
        e.mem.set_u32(property + 0x58, 3);
        e.register_double(GET_PROPERTY, move |_, _| eax(property));
        let first = shader(e, SHADER_RTTI_01202040);
        e.set_global(GLOBAL_011F9508, 1u32);
        e.set_global(SHADER_TABLE_011F9548 + 12, first);
        let geometry = b047_object(e, 1);
        let properties = e.mem.alloc(0x40);
        e.mem.set_u8(properties + 0x38, 0x80);
        e.mem.set_u32(geometry + 0xb8, properties);
        let renderer = e.mem.alloc(4);
        e.put_vtable(0x0f20_0000, &[0x0000_7f00u32; 0x3c]);
        e.mem.set_u32(renderer, 0x0f20_0000);
        e.set_global(RENDERER_OBJECT_011F4748, renderer);
        args![geometry, 0u32, 1u32, 1u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b5_79e0,
        manager::prepare_geometry(u32, u32, u8, u8)
    ))
    .with(check)
    .setup(|e, _| {
        prepare_engine(e);
        let property = b047_object(e, 1);
        e.mem.set_u32(property + 0x58, 3);
        e.register_double(GET_PROPERTY, move |_, _| eax(property));
        let _first = shader(e, SHADER_RTTI_01202040);
        e.set_global(GLOBAL_011F9508, 1u32);
        let geometry = b047_object(e, 1);
        let properties = e.mem.alloc(0x40);
        e.mem.set_u32(geometry + 0xb8, properties);
        let renderer = e.mem.alloc(4);
        e.put_vtable(0x0f20_0000, &[0x0000_7f00u32; 0x3c]);
        e.mem.set_u32(renderer, 0x0f20_0000);
        e.set_global(RENDERER_OBJECT_011F4748, renderer);
        let skipping = shader(e, SHADER_RTTI_012021B8);
        e.set_global(SHADER_TABLE_011F9548 + 12, skipping);
        e.mem.set_u8(properties + 0x38, 0);
        args![geometry, 0u32, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b5_79e0,
        manager::prepare_geometry(u32, u32, u8, u8)
    ))
    .with(check)
    .inputs(&[Input::Of(&[2, 7, 8, u32::MAX])])
    .setup(|e, c| {
        prepare_engine(e);
        let property = b047_object(e, 1);
        let replacement = b047_object(e, 1);
        e.mem.set_u32(property + 0x58, 0);
        e.register_double(GET_PROPERTY, move |_, _| eax(property));
        e.register_double(0x0000_70b0, move |_, _| eax(replacement));
        let slot = c.word(0);
        e.register_double(0x0000_708c, move |_, _| eax(slot));
        e.register(NI_POINTER_ASSIGN_0066B0D0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        let geometry = b047_object(e, 1);
        args![geometry, 0u32, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b5_79e0,
        manager::prepare_geometry(u32, u32, u8, u8)
    ))
    .with(check)
    .setup(|e, _| {
        prepare_engine(e);
        let property = b047_object(e, 1);
        let replacement = b047_object(e, 1);
        e.mem.set_u32(property + 0x58, 0);
        e.register_double(GET_PROPERTY, move |_, _| eax(property));
        e.register_double(0x0000_70b0, move |_, _| eax(replacement));
        e.register(0x0000_708c, |_, _| eax(2));
        stub(e, &[NI_POINTER_ASSIGN_0066B0D0]);
        let geometry = b047_object(e, 1);
        e.mem.set_u32(property + 0x1c, 0xffff_ffff);
        args![geometry, 0u32, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn prepare_object() {
    Diff::new(entry!(0x00b5_7e30, manager::prepare_object(u32, u8, u8)))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            kind_slots(e);
            stub(e, &[UPDATE_PROPERTIES, FORMAT_00406D00]);
            e.register(GET_PROPERTY, |_, _| eax(0));
            let leaf = geometry(e);
            let root = node(e, &[leaf]);
            e.mem.set_u32(root + 0xf0, 1);
            args![root, 1u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn prepare_object_recurse() {
    Diff::new(entry!(
        0x00b5_7bd0,
        manager::prepare_object_recurse(u32, u32, u8, u8)
    ))
    .with(check)
    .setup(|e, _| {
        b047_engine(e);
        kind_slots(e);
        stub(e, &[UPDATE_PROPERTIES, FORMAT_00406D00]);
        e.register(GET_PROPERTY, |_, _| eax(0));
        let leaf = geometry(e);
        let root = node(e, &[leaf]);
        e.mem.set_u32(root + 0xf0, 1);
        let other = b047_object(e, 1);
        args![other, 0u32, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn clone_material_recurse() {
    Diff::new(entry!(0x00b5_7c60, manager::clone_material_recurse(u32)))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            kind_slots(e);
            let property = b047_object(e, 1);
            for (offset, value) in [
                (0x1c, 1u32),
                (0x20, 2),
                (0x24, 3),
                (0x28, 4),
                (0x2c, 5),
                (0x30, 6),
            ] {
                e.mem.set_u32(property + offset, value);
            }
            for (offset, value) in [(0x38, 0.5f32), (0x3c, 0.75), (0x40, 2.0)] {
                e.mem.set_f32(property + offset, value);
            }
            let leaf = b047_object(e, 1);
            e.register_double(GET_PROPERTY, move |_, a| {
                eax(if a[0] == leaf { property } else { 0 })
            });
            e.register(NEW_OBJECT, |e, a| eax(e.mem.alloc(a[0])));
            e.register(MATERIAL_PROPERTY_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 0x44, 10);
                eax(a[0])
            });
            stub(e, &[OBJECT_00654640, ATTACH_PROPERTY]);
            let held = b047_object(e, 1);
            e.register_double(SCOPE_CONSTRUCT_004AD0C0, move |e, a| {
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + 4, held);
                Ret::default()
            });
            stub(e, &[0x0000_7000]);
            let root = node(e, &[leaf]);
            e.mem.set_u32(root + 0xf0, 1);
            args![root].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_7c60, manager::clone_material_recurse(u32)))
        .with(check)
        .setup(|e, _| {
            b047_engine(e);
            kind_slots(e);
            let property = b047_object(e, 1);
            for (offset, value) in [
                (0x1c, 1u32),
                (0x20, 2),
                (0x24, 3),
                (0x28, 4),
                (0x2c, 5),
                (0x30, 6),
            ] {
                e.mem.set_u32(property + offset, value);
            }
            for (offset, value) in [(0x38, 0.5f32), (0x3c, 0.75), (0x40, 2.0)] {
                e.mem.set_f32(property + offset, value);
            }
            let leaf = b047_object(e, 1);
            e.register_double(GET_PROPERTY, move |_, a| {
                eax(if a[0] == leaf { property } else { 0 })
            });
            e.register(NEW_OBJECT, |e, a| eax(e.mem.alloc(a[0])));
            e.register(MATERIAL_PROPERTY_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 0x44, 10);
                eax(a[0])
            });
            stub(e, &[OBJECT_00654640, ATTACH_PROPERTY]);
            let held = b047_object(e, 1);
            e.register_double(SCOPE_CONSTRUCT_004AD0C0, move |e, a| {
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + 4, held);
                Ret::default()
            });
            stub(e, &[0x0000_7000]);
            let root = node(e, &[leaf]);
            e.mem.set_u32(root + 0xf0, 1);
            e.mem.set_u32(property + 0xc, 1);
            args![leaf].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn open_file() {
    Diff::new(entry!(0x00b4_f2e0, manager::open_file(u32, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            n012_rig(e);
            e.register(NI_FILE_GET_FILE, |_, a| (a[0] + a[1] + a[2]).into_ret());
            args![0x100u32, 2u32, 3u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn notify_shaders() {
    Diff::new(entry!(0x00b4_f9a0, manager::notify_shaders()))
        .with(check)
        .setup(|e, _| {
            n012_rig(e);
            let mut slots = [0u32; 0x4a];
            slots[0x124 / 4] = 0x0f00_0124;
            e.put_vtable(0x0f00_1000, &slots);
            e.register(0x0f00_0124, |_, _| Ret::default());
            let first = e.mem.alloc(8);
            let last = e.mem.alloc(8);
            e.mem.set_u32(first, 0x0f00_1000);
            e.mem.set_u32(last, 0x0f00_1000);
            e.set_global(SHADER_TABLE_011F9548, first);
            e.set_global(SHADER_TABLE_011F9548 + 4 * 0x22, last);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn pass_name() {
    Diff::new(entry!(0x00b4_f9d0, manager::pass_name(u32) -> u32))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 0x157, 0x2f5, 0x2f6, u32::MAX])])
        .setup(|e, c| {
            n012_rig(e);
            e.register(SPRINTF_S_00406D00, |_, _| Ret::default());
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn set_emittance_recurse() {
    Diff::new(entry!(
        0x00b5_53d0,
        manager::set_emittance_recurse(u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n012_rig(e);
        e.register(GET_PROPERTY, |e, a| {
            e.mem.u32(a[0] + 0x20 + 4 * (a[1] - 2)).into_ret()
        });
        let material = e.mem.alloc(0x50);
        e.mem.set_u32(material + 0x44, 7);
        let flagged = e.mem.alloc(0x60);
        e.mem.set_u32(flagged + 0x20, 0x2000_0000);
        let plain = e.mem.alloc(0x60);
        let lit = scene_object(e, true, false);
        e.mem.set_u32(lit + 0x20, material);
        e.mem.set_u32(lit + 0x24, flagged);
        let unlit = scene_object(e, true, false);
        let other = e.mem.alloc(0x50);
        e.mem.set_u32(unlit + 0x20, other);
        e.mem.set_u32(unlit + 0x24, plain);
        let node = scene_object(e, false, true);
        children(e, node, &[lit, 0, unlit]);
        let color = e.mem.alloc(12);
        e.mem.set_f32(color, 0.25);
        e.mem.set_f32(color + 4, 0.5);
        e.mem.set_f32(color + 8, 0.75);
        args![node, color].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b5_53d0,
        manager::set_emittance_recurse(u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n012_rig(e);
        e.register(GET_PROPERTY, |e, a| {
            e.mem.u32(a[0] + 0x20 + 4 * (a[1] - 2)).into_ret()
        });
        let material = e.mem.alloc(0x50);
        e.mem.set_u32(material + 0x44, 7);
        let flagged = e.mem.alloc(0x60);
        e.mem.set_u32(flagged + 0x20, 0x2000_0000);
        let plain = e.mem.alloc(0x60);
        let lit = scene_object(e, true, false);
        e.mem.set_u32(lit + 0x20, material);
        e.mem.set_u32(lit + 0x24, flagged);
        let unlit = scene_object(e, true, false);
        let other = e.mem.alloc(0x50);
        e.mem.set_u32(unlit + 0x20, other);
        e.mem.set_u32(unlit + 0x24, plain);
        let node = scene_object(e, false, true);
        children(e, node, &[lit, 0, unlit]);
        let color = e.mem.alloc(12);
        e.mem.set_f32(color, 0.25);
        e.mem.set_f32(color + 4, 0.5);
        e.mem.set_f32(color + 8, 0.75);
        args![0u32, color].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn refresh_shaders() {
    Diff::new(entry!(0x00b5_57d0, manager::refresh_shaders()))
        .with(check)
        .setup(|e, _| {
            n012_rig(e);
            e.map(0x0126_f000, 0x1000);
            let mut slots = [0u32; 0x49];
            slots[2] = 0x0f00_0008;
            slots[0x120 / 4] = 0x0f00_0120;
            e.put_vtable(0x0f00_1000, &slots);
            e.register(0x0f00_0008, |e, a| e.mem.u32(a[0] + 4).into_ret());
            e.register(0x0f00_0120, |_, _| Ret::default());
            e.register(IMAGE_SPACE_MANAGER_00B8B3B0, |_, _| Ret::default());
            let derived = e.mem.alloc(8);
            e.mem.set_u32(derived + 4, RTTI_0126F554);
            let unrelated = e.mem.alloc(8);
            let shader = |e: &mut Engine, rtti: u32| {
                let s = e.mem.alloc(8);
                e.mem.set_u32(s, 0x0f00_1000);
                e.mem.set_u32(s + 4, rtti);
                s
            };
            let hit = shader(e, derived);
            let miss = shader(e, unrelated);
            let direct = shader(e, RTTI_0126F554);
            e.set_global(SHADER_TABLE_011F9548 + 4, hit);
            e.set_global(SHADER_TABLE_011F9548 + 8, miss);
            e.set_global(SHADER_TABLE_011F9548 + 0x40, direct);
            e.set_global(OBJECT_011F91AC, 0x4444u32);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn set_forced_darkness() {
    Diff::new(entry!(0x00b5_5b00, manager::set_forced_darkness(u32, u32)))
        .with(check)
        .setup(|e, _| {
            n012_rig(e);
            e.register(GET_PROPERTY, |e, a| {
                assert_eq!(a[1], 3);
                e.mem.u32(a[0] + 0x24).into_ret()
            });
            let property = |e: &mut Engine, kind: u32| {
                let p = e.mem.alloc(0x80);
                e.mem.set_u32(p + 0x1c, kind);
                p
            };
            let first = property(e, 1);
            let twelfth = property(e, 12);
            let zero = property(e, 0);
            let thirteenth = property(e, 13);
            let leaf = |e: &mut Engine, p: u32| {
                let o = scene_object(e, true, false);
                e.mem.set_u32(o + 0x24, p);
                o
            };
            let a = leaf(e, first);
            let b = leaf(e, zero);
            let c = leaf(e, thirteenth);
            let node = scene_object(e, false, true);
            e.mem.set_u32(node + 0x24, twelfth);
            children(e, node, &[a, 0, b, c]);
            args![node, 0x7f80_0001u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn restore_device() {
    Diff::new(entry!(0x00b5_78a0, manager::restore_device()))
        .with(check)
        .setup(|e, _| {
            set_up_rig(e, 0);
            e.register(0x00b7_ff40, |_, a| a[0].into_ret());
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_78a0, manager::restore_device()))
        .with(check)
        .setup(|e, _| {
            n012_rig(e);
            for addr in [
                RESET_00BA50D0,
                RESET_00BC0940,
                RESET_00BC4610,
                DESTRUCTOR_00B97690,
                DESTRUCTOR_00B6F0B0,
                METHOD_00B6E450,
                MEMORY_DEALLOCATE,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(CONSTRUCTOR_00B6DD80, |_, a| a[0].into_ret());
            e.register(CONSTRUCTOR_00B97A80, |_, a| a[0].into_ret());
            e.set_global(SET_UP_DONE_011F91C6, 1u8);
            e.set_global(OBJECT_011F91AC, 0x5000u32);
            e.set_global(OBJECT_011F91A8, 0x6000u32);
            e.set_global(GLOBAL_011F91E0, 9u32);
            e.set_global(GLOBAL_011F9508, 0x7000u32);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_78a0, manager::restore_device()))
        .with(check)
        .setup(|e, _| {
            n012_rig(e);
            for addr in [
                RESET_00BA50D0,
                RESET_00BC0940,
                RESET_00BC4610,
                DESTRUCTOR_00B97690,
                DESTRUCTOR_00B6F0B0,
                METHOD_00B6E450,
                MEMORY_DEALLOCATE,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register(CONSTRUCTOR_00B6DD80, |_, a| a[0].into_ret());
            e.register(CONSTRUCTOR_00B97A80, |_, a| a[0].into_ret());
            e.set_global(SET_UP_DONE_011F91C6, 1u8);
            e.set_global(OBJECT_011F91A8, 0x6000u32);
            e.set_global(GLOBAL_011F91E0, 9u32);
            let _small = e.global::<u32>(OBJECT_011F91A8);
            let _large = e.global::<u32>(OBJECT_011F91AC);
            e.register(MEMORY_ALLOCATE, |_, _| Ret::default());
            e.set_global(GLOBAL_011F9508, 0u32);
            e.set_global(OBJECT_011F91AC, 0u32);
            vec![]
        })
        .run()
        .assert_same();
}

/// The fixes row "shaders on the software renderer" (`engine_typed::shader::software_renderer`):
/// the set-up (`00b4f710`, typed) with a device's driver name, then `GetShader(0x1d)` (`00b55560`,
/// typed) asked for the hair shader. With the row on, `d3d10warp.dll` (any case) with more than
/// 0xff pixel shader instructions gets the exe's Intel set-up and the shader is made; at 0xff, with
/// the row off, for any other unknown name, or without a name it stays as in the exe (no shader 0x1d).
/// A known driver keeps its own set-up.
#[test]
fn the_software_renderer_row_makes_the_hair_shader() {
    use engine_typed::shader::software_renderer;
    const VENDOR_011F94B8: u32 = 0x011f_94b8;
    const UNTOUCHED: u32 = 0x55;
    const WARP: &str = "d3d10warp.dll";
    // (row, driver name or none, pixel shader instructions, shader 0x1d made, vendor word).
    let cases: [(bool, Option<&str>, i32, bool, u32); 10] = [
        (false, Some(WARP), 0x100, false, UNTOUCHED),
        (true, Some(WARP), 0x100, true, 3),
        (true, Some("D3D10WARP.DLL"), 0x200, true, 3),
        (true, Some(WARP), 0xff, false, UNTOUCHED),
        (true, Some("d3d10warp.dllx"), 0x100, false, UNTOUCHED),
        (true, Some("d3d10warp"), 0x100, false, UNTOUCHED),
        (true, Some("vm3dum.dll"), 0x100, false, UNTOUCHED),
        (true, None, 0x100, false, UNTOUCHED),
        (true, Some("nvd3dum.dll"), 0x100, true, 1),
        (false, Some("igdumdim32.dll"), 0x100, true, 3),
    ];
    for (row, driver, instructions, made, vendor) in cases {
        let mut e = Engine::new();
        b000s_rig(&mut e);
        shader_rig(&mut e);
        e.map(0x010a_9000, 0x1000);
        for (at, prefix) in [
            (PREFIX_ATI_010A9484, "ati"),
            (PREFIX_NV_010A9480, "nv"),
            (PREFIX_IG_010A947C, "ig"),
        ] {
            e.mem.set_cstr(at, prefix.as_bytes());
        }
        // `_strnicmp` over the guest's bytes, at most `count`.
        e.register(STRNICMP, |e, a| {
            for i in 0..a[2] {
                let (x, y) = (e.mem.u8(a[0] + i), e.mem.u8(a[1] + i));
                if !x.eq_ignore_ascii_case(&y) {
                    return 1u32.into_ret();
                }
                if x == 0 {
                    break;
                }
            }
            0u32.into_ret()
        });
        e.set_global(VENDOR_011F94B8, UNTOUCHED);
        let device = e.mem.alloc(0x10);
        let name = driver.map_or(0, |text| {
            let at = e.mem.alloc(0x20);
            e.mem.set_cstr(at, text.as_bytes());
            at
        });
        software_renderer::set_guard(&e, row);
        manager::configure_device(
            &mut e,
            0x300,
            0x300,
            0,
            Ptr::new(device),
            Ptr::new(name),
            instructions,
        );
        let shader = manager::get_shader(&mut e, 0x1d).addr();
        software_renderer::set_guard(&e, false);
        let case = (row, driver, instructions);
        assert_eq!(shader, if made { 0x501d } else { 0 }, "{case:?}");
        assert_eq!(e.global::<u32>(VENDOR_011F94B8), vendor, "{case:?}");
        let level = e.global::<u32>(PROFILE_SETTING_011F91C0);
        assert_eq!(level, if vendor == UNTOUCHED { 2 } else { 5 }, "{case:?}");
    }
}
