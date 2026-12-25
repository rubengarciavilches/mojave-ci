//! BSShader: manager.
use super::FAMILY;
use engine_core::prelude::*;

const SHADOW_SCENE_NODES: u32 = 0x011f_91c8;

const ACCUMULATOR: u32 = 0x011f_95ec;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const TLS_CONTEXT: u32 = 0x2b4;

const SET_UP_DONE: u32 = 0x011f_91c6;

const HOLDER: u32 = 0x011f_94bc;

const FLOATS: u32 = 0x011f_a090;

const HOLDER_NAME: u32 = 0x010a_da3c;

const ACCUMULATOR_COUNT: u32 = 0x011f_916c;

const ACCUMULATOR_ARRAY: u32 = 0x011f_9170;

const GLOBAL: u32 = 0x011a_9608;

const CLEARED_WORDS: [u32; 32] = [
    0x011f_9f40,
    0x011f_9f68,
    0x011f_9f70,
    0x011f_9f74,
    0x011f_9f78,
    0x011f_9f80,
    0x011f_9fa0,
    0x011f_9fa4,
    0x011f_9fa8,
    0x011f_9fac,
    0x011f_9fb4,
    0x011f_9fb8,
    0x011f_9f44,
    0x011f_9f48,
    0x011f_9f4c,
    0x011f_9f50,
    0x011f_9f54,
    0x011f_9f58,
    0x011f_9f5c,
    0x011f_9f60,
    0x011f_9f64,
    0x011f_9f6c,
    0x011f_9f7c,
    0x011f_9f84,
    0x011f_9f88,
    0x011f_9f8c,
    0x011f_9f90,
    0x011f_9f94,
    0x011f_9f98,
    0x011f_9f9c,
    0x011f_9fb0,
    0x011f_9fbc,
];

const FUNCTION_WORDS: [(u32, u32); 14] = [
    (0x011f_9f80, 0x00b6_4020),
    (0x011f_9f3c, 0x00b6_4020),
    (0x011f_9fa8, 0x00b6_5a90),
    (0x011f_9fac, 0x00b6_06e0),
    (0x011f_9fb4, 0x00b6_3f90),
    (0x011f_9fa4, 0x00b6_4440),
    (0x011f_9fb8, 0x00b6_44b0),
    (0x011f_9fa0, 0x00b6_4490),
    (0x011f_9f40, 0x00b6_65a0),
    (0x011f_9f70, 0x00b6_5dc0),
    (0x011f_9f68, 0x00b6_5e80),
    (0x011f_9f74, 0x00a2_9680),
    (0x011f_9f78, 0x00b6_4530),
    (0x011f_9f38, 0x00b6_65a0),
];

const SHADER_TABLE: u32 = 0x011f_9548;

const LAST_SHADER_INDEX: u32 = 0x22;

const SHADER_1D_SELECT: u32 = 0x011f_94a6;

const STREAMABLES: [(u32, u32); 20] = [
    // "BSShaderProperty"
    (0x010a_93a0, 0x00ba_9250),
    // "BSShaderLightingProperty"
    (0x010a_9384, 0x00b7_1920),
    // "BSShaderPPLightingProperty"
    (0x010a_9368, 0x00b6_8d50),
    // "Lighting30ShaderProperty"
    (0x010a_934c, 0x00bb_45d0),
    // "HairShaderProperty"
    (0x010a_9338, 0x00bc_4340),
    // "NoFaderShaderProperty"
    (0x010a_9320, 0x00bb_45d0),
    // "WaterShaderProperty"
    (0x010a_930c, 0x00b6_ae60),
    // "BSShaderNoLightingProperty"
    (0x010a_92f0, 0x00b6_fe80),
    // "VolumetricFogShaderProperty"
    (0x010a_92d4, 0x00bc_38c0),
    // "SkyShaderProperty"
    (0x010a_92c0, 0x00ba_ee40),
    // "TallGrassShaderProperty"
    (0x010a_92a8, 0x00b6_0f50),
    // "BSTextureData"
    (0x010a_9298, 0x00c5_eed0),
    // "BSShaderTextureSet"
    (0x010a_9284, 0x00ba_8a00),
    // "BSRefractionStrengthController"
    (0x010a_9264, 0x00bc_36a0),
    // "BSRefractionFirePeriodController"
    (0x010a_9240, 0x00bc_33f0),
    // "TileShaderProperty"
    (0x010a_922c, 0x00bb_7ef0),
    // "BSMaterialEmittanceMultController"
    (0x010a_9208, 0x00bc_3190),
    // "BSFadeNode"
    (0x010a_9194, 0x00b4_eaa0),
    // "BSOrderedNode"
    (0x010a_91f8, 0x00bc_2cb0),
    // "BSDistantTreeShaderProperty"
    (0x010a_91dc, 0x00bb_7300),
];

const FOG_DISTANCE: u32 = 0x010a_d6e0;

const PIXELS: u32 = 0x50;

const OFFSETS_IN_BYTES: u32 = 0x5c;

const MIPMAP_LEVELS: u32 = 0x60;

const REVISION: u32 = 0x68;

const NO_CONVERT: u32 = 0x70;

const CUBE_PIXEL_FORMAT: u32 = 0x011a_aac8;

const PIXEL_FORMAT: u32 = 0x011a_a2a0;

const FORMAT_PREFS: u32 = 0x011a_9598;

const FIXED_STRING_MAKE: u32 = 0x00a5_b690;

const FIXED_STRING_NONE: u32 = 0x0109_b220;

const CUBE_HALF_SIZE: u32 = 0x0102_40c0;

const CUBE_MINUS_HALF_SIZE: u32 = 0x0106_b9f0;

const CUBE_DEPTH_SQUARED: u32 = 0x0101_7a10;

const HALF: u32 = 0x0101_1588;

const BYTE_SCALE: u32 = 0x0101_e568;

const ATTENUATION_CENTRE: u32 = 0x010a_d890;

const ZERO: u32 = 0x0101_2060;

const LOOP_END: u32 = 0x0101_e704;

const TEXTURE: u32 = 0x011f_9510;

const FRAME_NAME: u32 = 0x20;

const FRAME_PREFS: u32 = 0x44;

const FRAME_PIXEL_FORMAT: u32 = 0x6c;

const FRAME_BUFFER: u32 = 0xb4;

const FRAME_SIZE: u32 = 0x1b8;

const EFFECTS_FOLDER: u32 = 0x010a_d924;

const FILE_FINDER: u32 = 0x011f_81dc;

const RTTI_RECORD: u32 = 0x011f_444c;

const NO_MIPMAPS_MESSAGE: u32 = 0x010a_d830;

const NO_MIPMAPS_PLAIN_MESSAGE: u32 = 0x010a_d7d8;

const MESSAGE_BYTES: u32 = 500;

const PROFILE_SETTING: u32 = 0x011f_91bc;

const PS_1_3: u32 = 0x010a_93d4;

const PS_2_0: u32 = 0x010a_93cc;

const PS_2_A: u32 = 0x010a_93c4;

const PS_2_B: u32 = 0x010a_93bc;

const PS_3_0: u32 = 0x010a_93b4;

const VS_1_1: u32 = 0x010a_93ec;

const VS_2_0: u32 = 0x010a_93e4;

const VS_3_0: u32 = 0x010a_93dc;

const SHADER_LEVEL_NAMES: [u32; 8] = [
    0x010a_9454, // "BSSM_SV_NONE"
    0x010a_9448, // "BSSM_SV_1_X"
    0x010a_943c, // "BSSM_SV_2_0"
    0x010a_942c, // "BSSM_SV_2_A96"
    0x010a_941c, // "BSSM_SV_2_B96"
    0x010a_9410, // "BSSM_SV_2_A"
    0x010a_9404, // "BSSM_SV_2_B"
    0x010a_93f8, // "BSSM_SV_3_0"
];

const SHADER_LEVEL_UNKNOWN: u32 = 0x010a_93f4;

const SHADER_FLAGS: u32 = 0x011f_91d8;

const VERSION_3_BOTH: u32 = 0x011f_94a4;

const BELOW_LEVEL_2_FLAG: u32 = 0x011f_941e;

const VENDOR_SETTING: u32 = 0x011a_d870;

const VENDOR: u32 = 0x011f_94b8;

const FLOAT_TARGET: u32 = 0x0120_0458;

const FLOAT_SOURCE: u32 = 0x010a_9478;

const KEPT_FLAG: u32 = 0x011a_d80e;

const REQUIRED_FLAG: u32 = 0x011f_94d8;

const COPIED_FLAG: u32 = 0x011f_91a4;

const COPY_SOURCE: u32 = 0x011f_94e4;

const PREFIX_ATI: u32 = 0x010a_9484;

const PREFIX_NV: u32 = 0x010a_9480;

const PREFIX_IG: u32 = 0x010a_947c;

const VIEWPORT_CENTRE_X: u32 = 0x011f_95f4;

const VIEWPORT_CENTRE_Y: u32 = 0x011f_95f8;

const VIEWPORT_HALF_WIDTH: u32 = 0x011f_95fc;

const VIEWPORT_HALF_HEIGHT: u32 = 0x011f_9600;

const SECOND_ACCUMULATOR: u32 = 0x011f_95f0;

const DATA_PREFIX: u32 = 0x010a_9470;

const DATA_FORMAT: u32 = 0x010a_9464;

const PLAIN_FORMAT: u32 = 0x0104_f208;

const ACCUMULATOR_INDEX: u32 = 0x011f_9168;

const OBJECT_TYPE_FUNCTION: u32 = 0x011f_91ec;

const DEBUG_SHADER: u32 = 0x011f_956c;

const RENDERER_OBJECT: u32 = 0x011f_4748;

const SHADER_RTTI: u32 = 0x0120_0508;

const NO_SHADER_PROPERTY: u32 = 0x010a_da44;

const DEFAULT_VALUE: u32 = 0x0102_f0f8;

const SHADER_LEAKING: u32 = 0x010a_d6e8;

const RENDER_THREADS: u32 = 0x0120_0088;

const SHADER_TABLE_END: u32 = 0x011f_95d4;

const RTTI: u32 = 0x0126_f554;

const SLOT_IS_GEOMETRY: u32 = 0x18;

const SLOT_IS_NODE: u32 = 0x0c;

const MATERIAL_PROPERTY_TYPE: u32 = 2;

const SHADER_PROPERTY_TYPE: u32 = 3;

const PASS_NAME_FORMAT: u32 = 0x010a_9488;

const PASS_NAME_UNKNOWN: u32 = 0x010a_93f4;
pub(super) fn allocate(e: &mut Engine, size: u32) -> u32 {
    e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32()
}

fn release_object(e: &mut Engine, object: u32) {
    typed_call!(
        FAMILY,
        0x00b7_fd50,
        crate::shader::package::destroy(e, crate::word_as(object))
    );
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, object]);
    e.set_global(0x011f_9498u32, 0u32);
}

fn create_shader(e: &mut Engine, index: u32) -> Option<u32> {
    let shader = match index {
        1 => {
            return Some(
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00b7_a380,
                    crate::dispatch::unplaced_b_g4_a::fn_00b7a380(e)
                )
                .addr(),
            )
        }
        2 => typed_call!(FAMILY, 0x00ba_cf00, super::grass_programs::create(e)),
        3 => typed_call!(FAMILY, 0x00bd_5920, super::lod_passes::create(e)),
        5 => typed_call!(FAMILY, 0x00bd_2e70, super::frond::create(e)),
        6 => typed_call!(FAMILY, 0x00bb_2c00, super::leaf_programs::create(e)),
        7 => typed_call!(FAMILY, 0x00b8_0e70, super::splatter::create(e)),
        8 => typed_call!(FAMILY, 0x00bb_6e30, super::tree_programs::create(e)),
        9 => typed_call!(FAMILY, 0x00bd_23f0, super::debug_passes::create(e)),
        0xa => typed_call!(FAMILY, 0x00b8_a390, super::sky_programs::create(e)),
        0xd => typed_call!(FAMILY, 0x00bd_14b0, super::materials::create_hair(e)),
        0xe => typed_call!(FAMILY, 0x00bc_fb00, super::materials::create_skin(e)),
        0xf => typed_call!(FAMILY, 0x00bc_d680, super::materials::create_parallax(e)),
        0x10 => typed_call!(FAMILY, 0x00bc_c0a0, super::decal::create(e)),
        0x11 => typed_call!(FAMILY, 0x00b8_6de0, super::water_programs::create(e)),
        0x18 => typed_call!(FAMILY, 0x00ba_58b0, super::creators::make_shader_18(e)),
        0x19 => typed_call!(FAMILY, 0x00bc_10e0, super::bolt::create(e)),
        0x1a => typed_call!(FAMILY, 0x00bc_4af0, super::beam::create(e)),
        0x1e => typed_call!(FAMILY, 0x00bb_0660, super::bs_shader::make_shader_1e(e)),
        0x20 => typed_call!(FAMILY, 0x00bc_ae90, super::tile::create(e)),
        0x21 => typed_call!(FAMILY, 0x00bc_93c0, super::unlit_shader::create(e)),
        0x22 => typed_call!(FAMILY, 0x00bc_59b0, super::volume_fog::create(e)),
        _ => return None,
    };
    Some(shader.addr())
}

fn release_ni_pointer(e: &mut Engine, object: u32) {
    let left = e
        .call(IMPORT_INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32();
    if left == 0 {
        e.vcall(object, 4, &args![]);
    }
}

use engine_core::x87::fistp_chop as fistp_truncate;

fn cube_byte(value_bits: u32, one_first: bool, half: f64, scale: f64) -> u8 {
    let value = x87_load32(value_bits);
    let sum = if one_first {
        x87_add(1.0, value)
    } else {
        x87_add(value, 1.0)
    };
    fistp_truncate(x87_mul(x87_mul(sum, half), scale)).to_le_bytes()[0]
}

struct CubeConstants {
    half_size: f64,
    minus_half_size: f64,
    depth_squared: f64,
    half: f64,
    scale: f64,
}

fn normal_cube_face(e: &mut Engine, face: u32, mut pixel: u32, k: &CubeConstants) {
    let k64 = k.half_size;
    let mut row = 0i32;
    let mut row_bits = x87_store32(0.0);
    loop {
        let y = x87_load32(row_bits);

        let row_value = match face {
            2 => x87_store32(x87_sub(y, k64)),
            _ => x87_store32(x87_sub(k64, y)),
        };
        let mut column = 0i32;
        let mut column_bits = x87_store32(0.0);
        loop {
            let x = x87_load32(column_bits);
            let column_value = match face {
                0 | 5 => x87_store32(x87_sub(k64, x)),
                _ => x87_store32(x87_sub(x, k64)),
            };
            let row_copy = x87_quiet_bits(row_value);

            let (first, second) = match face {
                0 | 1 | 4 | 5 => (row_copy, column_value),
                _ => (column_value, row_copy),
            };
            let first_value = x87_load32(first);
            let second_value = x87_load32(second);
            let first_square = x87_mul(first_value, first_value);
            let second_square = x87_mul(second_value, second_value);
            let length_squared = if face >= 4 {
                x87_add(x87_add(first_square, second_square), k.depth_squared)
            } else {
                x87_add(second_square, x87_add(first_square, k.depth_squared))
            };
            let length_squared = x87_store32(length_squared);
            let length = typed_call!(
                crate::crt::FAMILY,
                0x00ec_6040,
                crate::crt::math::ci_sqrt(e, x87_load32(length_squared))
            );
            let length = x87_load32(x87_store32(length));
            let reciprocal = x87_load32(x87_store32(x87_div(1.0, length)));
            let depth = x87_store32(match face {
                1 | 3 => x87_mul(k.minus_half_size, reciprocal),
                5 => x87_mul(reciprocal, k.minus_half_size),
                _ => x87_mul(reciprocal, k64),
            });
            let first_scaled = x87_store32(x87_mul(reciprocal, first_value));
            let second_scaled = x87_store32(x87_mul(reciprocal, second_value));
            let bytes = match face {
                0 | 1 => [second_scaled, first_scaled, depth],
                2 | 3 => [second_scaled, depth, first_scaled],
                _ => [depth, first_scaled, second_scaled],
            };
            for (index, value) in bytes.iter().enumerate() {
                let byte = cube_byte(*value, index == 2, k.half, k.scale);
                e.mem
                    .set_u8(pixel.wrapping_add(u32::try_from(index).unwrap()), byte);
            }
            e.mem.set_u8(pixel.wrapping_add(3), 0);
            pixel = pixel.wrapping_add(4);
            column = column.wrapping_add(1);
            column_bits = x87_store32(f64::from(column));
            if x87_load32(column_bits).partial_cmp(&x87_m32(e.global::<u32>(LOOP_END)))
                != Some(std::cmp::Ordering::Less)
            {
                break;
            }
        }
        row = row.wrapping_add(1);
        row_bits = x87_store32(f64::from(row));
        if x87_load32(row_bits).partial_cmp(&x87_m32(e.global::<u32>(LOOP_END)))
            != Some(std::cmp::Ordering::Less)
        {
            break;
        }
    }
}

fn cube_face_pixels(e: &Engine, pixel_data: u32, face: u32) -> u32 {
    let offsets = e.mem.u32(pixel_data.wrapping_add(OFFSETS_IN_BYTES));
    let first = e.mem.u32(offsets);
    let pixels = e.mem.u32(pixel_data.wrapping_add(PIXELS));
    if face == 0 {
        return first.wrapping_add(pixels);
    }
    let levels = e.mem.u32(pixel_data.wrapping_add(MIPMAP_LEVELS));
    let face_size = e.mem.u32(offsets.wrapping_add(levels.wrapping_mul(4)));
    pixels
        .wrapping_add(first)
        .wrapping_add(face_size.wrapping_mul(face))
}

fn new_pixel_data(e: &mut Engine, width: u32, height: u32, format: u32) -> u32 {
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x74)
    );
    let pixel_data = if memory != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_c190,
            crate::nimain::pixel_data::sized_constructor(
                e,
                crate::word_as(memory),
                crate::word_as(width),
                crate::word_as(height),
                crate::word_as(format),
                1,
                1
            )
        )
        .addr()
    } else {
        0
    };
    if pixel_data != 0 {
        e.call(
            IMPORT_INTERLOCKED_INCREMENT,
            &args![pixel_data.wrapping_add(4)],
        );
    }
    pixel_data
}

fn fill_pixels(e: &mut Engine, pixel_data: u32, width: u32, height: u32, pattern: &[u8]) {
    let offsets = e.mem.u32(pixel_data.wrapping_add(OFFSETS_IN_BYTES));
    let mut pixel = e
        .mem
        .u32(offsets)
        .wrapping_add(e.mem.u32(pixel_data.wrapping_add(PIXELS)));
    for _ in 0..height {
        for _ in 0..width {
            for byte in pattern {
                e.mem.set_u8(pixel, *byte);
                pixel = pixel.wrapping_add(1);
            }
        }
    }
}

fn mark_pixels_changed(e: &mut Engine, pixel_data: u32, revision_first: bool) {
    let revision = pixel_data.wrapping_add(REVISION);
    if revision_first {
        let value = e.mem.u32(revision).wrapping_add(1);
        e.mem.set_u32(revision, value);
        e.mem.set_u8(pixel_data.wrapping_add(NO_CONVERT), 1);
    } else {
        e.mem.set_u8(pixel_data.wrapping_add(NO_CONVERT), 1);
        let value = e.mem.u32(revision).wrapping_add(1);
        e.mem.set_u32(revision, value);
    }
}

fn assign_global(e: &mut Engine, global: u32, object: u32) {
    let old = e.global::<u32>(global);
    if old != object {
        if old != 0 {
            release_ni_pointer(e, old);
        }
        e.set_global(global, object);
        if object != 0 {
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
        }
    }
}

fn release_fixed_string(e: &mut Engine, name: u32) {
    if name != e.global::<u32>(FIXED_STRING_NONE) {
        e.call(IMPORT_INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
    }
}

fn texture_from_pixels(e: &mut Engine, pixel_data: u32, text: u32, prefs: u32, global: u32) {
    let name = e.call(FIXED_STRING_MAKE, &args![text]).u32();
    let texture = typed_call!(
        crate::nimain::FAMILY,
        0x00a5_ff10,
        crate::nimain::source_texture::create_from_pixel_data(
            e,
            crate::word_as(pixel_data),
            crate::word_as(name),
            crate::word_as(prefs)
        )
    )
    .addr();
    assign_global(e, global, texture);
    release_fixed_string(e, name);
}

fn solid_texture(
    e: &mut Engine,
    size: u32,
    format: u32,
    pattern: &[u8],
    revision_first: bool,
    text: u32,
    global: u32,
) -> u32 {
    let pixel_data = new_pixel_data(e, size, size, format);
    fill_pixels(e, pixel_data, size, size, pattern);
    mark_pixels_changed(e, pixel_data, revision_first);
    texture_from_pixels(e, pixel_data, text, FORMAT_PREFS, global);
    pixel_data
}

fn format_effects_path(e: &mut Engine, frame: u32, format: u32) {
    typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![frame.wrapping_add(FRAME_BUFFER), 0x104u32, format, EFFECTS_FOLDER]); words frame.wrapping_add(FRAME_BUFFER), 0x104u32, format, EFFECTS_FOLDER);
}

fn attenuation_pixels(e: &mut Engine, pixel_data: u32) {
    let offsets = e.mem.u32(pixel_data.wrapping_add(OFFSETS_IN_BYTES));
    let mut pixel = e
        .mem
        .u32(offsets)
        .wrapping_add(e.mem.u32(pixel_data.wrapping_add(PIXELS)));

    let distance = |value: f64, centre: f64| -> u32 {
        if value < centre {
            x87_store32(x87_sub(1.0, x87_div(value, centre)))
        } else {
            x87_store32(x87_div(x87_sub(value, centre), centre))
        }
    };
    let mut row = 0i32;
    loop {
        let row_bits = x87_store32(f64::from(row));
        let mut column = 0i32;
        loop {
            let centre = e.global::<f64>(ATTENUATION_CENTRE);
            let column_bits = x87_store32(f64::from(column));
            let across = distance(x87_load32(column_bits), centre);
            let down = distance(x87_load32(row_bits), centre);
            let across = x87_load32(across);
            let down = x87_load32(down);
            let sum = x87_add(x87_mul(down, down), x87_mul(across, across));
            let sum = x87_load32(x87_store32(sum));

            let capped = if sum > 1.0 { 1.0 } else { sum };
            let capped = x87_load32(x87_store32(capped));
            let zero = e.global::<f64>(ZERO);
            let floored = if capped < zero { 0.0 } else { capped };
            let stored = x87_store32(floored);
            let inverted = u32::from_ne_bytes(typed_call!(crate::cell_refs::FAMILY, 0x004d_c060, crate::cell_refs::methods::renderer_get_value_when_set(e, crate::word_as(0u32)); words 0u32).to_ne_bytes());
            let value = x87_load32(stored);
            let value = if inverted == 1 {
                x87_sub(1.0, value)
            } else {
                value
            };
            let value = x87_store32(value);
            let scale = e.global::<f64>(BYTE_SCALE);
            let scaled = x87_store32(x87_mul(x87_load32(value), scale));
            let result = typed_call!(
                crate::crt::FAMILY,
                0x00ec_6940,
                crate::crt::math::floor(e, x87_load32(scaled))
            );
            let result = x87_load32(x87_store32(result));
            let byte = fistp_truncate(result).to_le_bytes()[0];
            for index in 0..3u32 {
                e.mem.set_u8(pixel.wrapping_add(index), byte);
            }
            pixel = pixel.wrapping_add(3);
            column += 1;
            if column >= 0x80 {
                break;
            }
        }
        row += 1;
        if row >= 0x80 {
            break;
        }
    }
}

fn release_global(e: &mut Engine, global: u32) {
    let object = e.global::<u32>(global);
    if object != 0 {
        release_ni_pointer(e, object);
        e.set_global(global, 0u32);
    }
}

fn image_space_in(e: &mut Engine, index: u32, second: u32, third: u32) {
    e.with_stack(8, |e, slots| {
        e.mem.set_u32(slots.addr(), second);
        e.mem.set_u32(slots.addr() + 4, third);
        let object = e.global::<u32>(0x011f_91acu32);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b9_7900,
            crate::shader::image_setup::render_chain(
                e,
                crate::word_as(object),
                crate::word_as(index),
                crate::word_as(slots.addr()),
                crate::word_as(slots.addr() + 4)
            )
        );
    });
    for stage in 0..8u32 {
        let renderer = e.global::<u32>(0x011f_9508u32);
        let state = e.mem.u32(renderer + 0x8b8);
        e.vcall(state, 0xdc, &args![stage, 0u32]);
    }
}

fn object_type(e: &mut Engine, object: u32) -> u32 {
    let function = e.global::<u32>(OBJECT_TYPE_FUNCTION);
    if function != 0 {
        e.call(function, &args![object]).u32()
    } else {
        0
    }
}
// Typed from 0070b760
pub fn set_shadow_node(e: &mut Engine, this: Ptr, index: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x120), index);
    typed_call!(
        FAMILY,
        0x00b4_f2f0,
        store_shadow_node(e, u32::from(index), this)
    );
}

// Typed from 00b4f1a0
pub fn register_streamables(e: &mut Engine) {
    for (name, loader) in STREAMABLES {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_4900,
            crate::nimain::stream::register_loader(e, name, loader)
        );
    }
}

// Typed from 00b4f2e0
pub fn open_file(e: &mut Engine, name: u32, mode: u32, buffer_size: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1a20,
        crate::crt::ni_file::get_file(
            e,
            crate::word_as(name),
            crate::word_as(mode),
            crate::word_as(buffer_size)
        )
    )
}

// Typed from 00b4f2f0
pub fn store_shadow_node(e: &mut Engine, index: u32, node: Ptr) {
    e.mem.set_u32(
        SHADOW_SCENE_NODES.wrapping_add(index.wrapping_mul(4)),
        node.addr(),
    );
}

// Typed from 00b4f300
pub fn set_viewport(e: &mut Engine, rect: u32) {
    let left = e.mem.i32(rect);
    let half_width = e.mem.i32(rect + 8).wrapping_sub(left) / 2;
    let half_height = e.mem.i32(rect + 4).wrapping_sub(e.mem.i32(rect + 0xc)) / 2;
    let width_bits = x87_store32(f64::from(half_width));
    let centre_x = x87_add(f64::from(left), x87_load32(width_bits));
    e.set_global(VIEWPORT_CENTRE_X, x87_store32(centre_x));
    let height_bits = x87_store32(f64::from(half_height));
    let bottom = f64::from(e.mem.i32(rect + 0xc));
    let centre_y = x87_add(bottom, x87_load32(height_bits));
    e.set_global(VIEWPORT_CENTRE_Y, x87_store32(centre_y));
    e.set_global(VIEWPORT_HALF_WIDTH, width_bits);
    e.set_global(VIEWPORT_HALF_HEIGHT, height_bits);
}

// Typed from 00b4f380
pub fn pixel_profile(e: &mut Engine, first_setting: u8) -> u32 {
    let mut setting = e.global::<u32>(PROFILE_SETTING);
    if first_setting == 0 {
        setting = e.global::<u32>(0x011f_91c0u32);
    }
    match setting.wrapping_sub(1) {
        0 => PS_1_3,
        1 => PS_2_0,
        2 | 4 => PS_2_A,
        3 | 5 => PS_2_B,
        6 => PS_3_0,
        _ => 0,
    }
}

// Typed from 00b4f3e0
pub fn vertex_profile(e: &mut Engine) -> u32 {
    match e.global::<u32>(0x011f_91c0u32).wrapping_sub(1) {
        0 => VS_1_1,
        1..=5 => VS_2_0,
        6 => VS_3_0,
        _ => 0,
    }
}

// Typed from 00b4f430
pub fn update_image_space(e: &mut Engine, word: u32) {
    let object = e.global::<u32>(0x011f_91acu32);
    typed_call!(
        FAMILY,
        0x00b8_cad0,
        crate::shader::image_space::set_primary_override(
            e,
            crate::word_as(object),
            crate::word_as(word)
        )
    );
}

// Typed from 00b4f4a0
pub fn shader_level_string(e: &mut Engine) -> u32 {
    let level = e.global::<u32>(0x011f_91c0u32);
    match SHADER_LEVEL_NAMES.get(level as usize) {
        Some(name) => *name,
        None => SHADER_LEVEL_UNKNOWN,
    }
}

// Typed from 00b4f5e0
pub fn modified_texture_filename(
    e: &mut Engine,
    destination: u32,
    source: u32,
    suffix: u32,
    prefix_data: u8,
) {
    e.with_stack(0x114, |e, locals| {
        let base = locals.addr();
        let extension = base + 4;
        let name = base + 0x10;
        typed_call!(crate::crt::FAMILY, 0x00ec_65a6, crate::crt::string_b::strcpy_s(e, crate::word_as(name), 0x104, crate::word_as(source)));
        e.mem.set_u32(base, suffix);
        e.mem.set_u8(destination, 0);
        let dot = (engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6e30, crate::crt::unplaced_b_g5::strrchr(e, crate::word_as(name), crate::word_as(0x2eu32)))).addr();
        let slash = (engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6e30, crate::crt::unplaced_b_g5::strrchr(e, crate::word_as(name), crate::word_as(0x5cu32)))).addr();
        let mut underscore = (engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6e30, crate::crt::unplaced_b_g5::strrchr(e, crate::word_as(name), crate::word_as(0x5fu32)))).addr();
        if slash != 0 && underscore != 0 && underscore < slash {
            underscore = 0;
        }
        if dot == 0 {
            return;
        }
        typed_call!(crate::crt::FAMILY, 0x00ec_65a6, crate::crt::string_b::strcpy_s(e, crate::word_as(extension), 0xa, crate::word_as(dot)));
        if underscore != 0 {
            e.mem.set_u8(underscore, 0);
        }
        e.mem.set_u8(dot, 0);
        let format = if prefix_data != 0
            && e.mem.u8(name) != 0x5c
            && e.mem.u8(name + 1) != 0x3a
            && u32::from_ne_bytes(typed_call!(crate::crt::FAMILY, 0x00ec_7ec0, crate::crt::string::strnicmp(e, crate::word_as(name), crate::word_as(DATA_PREFIX), 4)).to_ne_bytes())
                != 0
        {
            DATA_FORMAT
        } else {
            PLAIN_FORMAT
        };
        let suffix = e.mem.u32(base);
        typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![destination, 0x104u32, format, name, suffix, extension]); words destination, 0x104u32, format, name, suffix, extension);
    });
}

// Typed from 00b4f710
pub fn configure_device(
    e: &mut Engine,
    pixel_shader_version: u32,
    vertex_shader_version: u32,
    force_1x_shaders: u8,
    device_name: Ptr,
    driver_name: Ptr,
    max_ps_instructions: i32,
) {
    let pixel_major = (pixel_shader_version >> 8).to_le_bytes()[0];
    let vertex_major = (vertex_shader_version >> 8).to_le_bytes()[0];

    let mut level: u32;
    if pixel_major >= 2 && vertex_major >= 2 {
        level = 2;
        e.set_global(0x011f_91c0u32, level);
        e.set_global(SHADER_FLAGS, 0x2fu32);
        if pixel_major >= 3 && vertex_major >= 3 {
            e.set_global(VERSION_3_BOTH, 1u8);
        }
        if !device_name.is_null() && !driver_name.is_null() {
            let driver = driver_name.addr();
            let has_prefix = |e: &mut Engine, prefix: u32, count: u32| {
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_7ec0,
                    crate::crt::string::strnicmp(
                        e,
                        crate::word_as(driver),
                        crate::word_as(prefix),
                        crate::word_as(count)
                    )
                ) == 0
            };

            let vendor = if has_prefix(e, PREFIX_ATI, 3) {
                Some((4u32, 6u32, 2u32))
            } else if has_prefix(e, PREFIX_NV, 2) {
                Some((3, 5, 1))
            } else if has_prefix(e, PREFIX_IG, 2)
                || false && super::software_renderer::warp_as_intel(e, driver, max_ps_instructions)
            {
                Some((3, 5, 3))
            } else {
                None
            };
            match vendor {
                Some((low_level, high_level, vendor_word)) => {
                    level = e.global::<u32>(0x011f_91c0u32);
                    if max_ps_instructions > 0x60 {
                        if level == 2 {
                            level = high_level;
                            e.set_global(0x011f_91c0u32, level);
                        }
                        e.set_global(PROFILE_SETTING, high_level);
                        if max_ps_instructions > 0xff {
                            e.set_global(SHADER_1D_SELECT, 1u8);
                        }
                    } else {
                        if level == 2 {
                            level = low_level;
                            e.set_global(0x011f_91c0u32, level);
                        }
                        e.set_global(PROFILE_SETTING, high_level);
                    }
                    if vendor_word == 2 {
                        e.set_global(VENDOR_SETTING, 0x15u32);
                    }
                    e.set_global(VENDOR, vendor_word);
                }
                None => {
                    level = 2;
                    e.set_global(0x011f_91c0u32, level);
                    e.set_global(PROFILE_SETTING, level);
                }
            }
            let copied = x87_quiet_bits(e.global::<u32>(FLOAT_SOURCE));
            e.set_global(FLOAT_TARGET, copied);
            if (i32::from_ne_bytes(level.to_ne_bytes())) < 2 {
                let flags = e.global::<u32>(SHADER_FLAGS) & 0xffff_ffef;
                e.set_global(SHADER_FLAGS, flags);
            }
        }
    } else {
        if pixel_major >= 1 && vertex_major >= 1 {
            level = 1;
            e.set_global(0x011f_91c0u32, level);
            e.set_global(BELOW_LEVEL_2_FLAG, 0u8);
            e.set_global(SHADER_FLAGS, 0xfu32);
        } else {
            level = 0;
            e.set_global(0x011f_91c0u32, level);
            e.set_global(BELOW_LEVEL_2_FLAG, 0u8);
        }
        let flags = e.global::<u32>(SHADER_FLAGS) & 0xffff_ffef;
        e.set_global(SHADER_FLAGS, flags);
    }
    if force_1x_shaders != 0 && level != 0 {
        e.set_global(0x011f_91c0u32, 1u32);
    }
    let copied = e.global::<u8>(COPY_SOURCE);
    let keep = e.global::<u8>(KEPT_FLAG) != 0
        && e.global::<u8>(VERSION_3_BOTH) != 0
        && e.global::<u8>(REQUIRED_FLAG) != 0;
    e.set_global(KEPT_FLAG, u8::from(keep));
    e.set_global(COPIED_FLAG, copied);
}

// Typed from 00b4f9a0
pub fn notify_shaders(e: &mut Engine) {
    let mut slot = SHADER_TABLE;
    while slot < SHADER_TABLE_END {
        let shader = e.mem.u32(slot);
        if shader != 0 {
            e.vcall(shader, 0x124, &args![]);
        }
        slot = slot.wrapping_add(4);
    }
}

// Typed from 00b4f9d0
pub fn pass_name(e: &mut Engine, pass: u32) -> u32 {
    let name = match pass {
        0x001 => 0x010a_d6c8,
        0x002 => 0x010a_d6b8,
        0x003 => 0x010a_d6a8,
        0x004 => 0x010a_d690,
        0x005 => 0x010a_d678,
        0x006 => 0x010a_d668,
        0x007 => 0x010a_d654,
        0x008 => 0x010a_d640,
        0x009 => 0x010a_d628,
        0x00a => 0x010a_afc4,
        0x00b => 0x010a_afb4,
        0x00c => 0x010a_afa4,
        0x00d => 0x010a_af90,
        0x00e => 0x010a_af78,
        0x00f => 0x010a_af5c,
        0x010 => 0x010a_d618,
        0x011 => 0x010a_d604,
        0x012 => 0x010a_d5f4,
        0x013 => 0x010a_d5e0,
        0x014 => 0x010a_95e0,
        0x015 => 0x010a_95c4,
        0x016 => 0x010a_d13c,
        0x017 => 0x010a_d11c,
        0x018 => 0x010a_d0fc,
        0x019 => 0x010a_d0dc,
        0x01a => 0x010a_d0bc,
        0x01b => 0x010a_d09c,
        0x01c => 0x010a_d07c,
        0x01d => 0x010a_d05c,
        0x01e => 0x010a_d038,
        0x01f => 0x010a_d014,
        0x020 => 0x010a_cff0,
        0x021 => 0x010a_cfcc,
        0x022 => 0x010a_cfa8,
        0x023 => 0x010a_cf84,
        0x024 => 0x010a_cf60,
        0x025 => 0x010a_cf3c,
        0x026 => 0x010a_cf1c,
        0x027 => 0x010a_cefc,
        0x028 => 0x010a_cedc,
        0x029 => 0x010a_ceb8,
        0x02a => 0x010a_ce98,
        0x02b => 0x010a_ce78,
        0x02c => 0x010a_ce58,
        0x02d => 0x010a_ce38,
        0x02e => 0x010a_ce18,
        0x02f => 0x010a_cdf8,
        0x030 => 0x010a_cdd8,
        0x031 => 0x010a_cdb8,
        0x032 => 0x010a_cd98,
        0x033 => 0x010a_cd78,
        0x034 => 0x010a_cd54,
        0x035 => 0x010a_cd30,
        0x036 => 0x010a_cd0c,
        0x037 => 0x010a_cce8,
        0x038 => 0x010a_ccc4,
        0x039 => 0x010a_cca0,
        0x03a => 0x010a_cc80,
        0x03b => 0x010a_cc60,
        0x03c => 0x010a_cc40,
        0x03d => 0x010a_cc20,
        0x03e => 0x010a_cc10,
        0x03f => 0x010a_cbfc,
        0x040 => 0x010a_cbf0,
        0x041 => 0x010a_cbd8,
        0x042 => 0x010a_cbc8,
        0x043 => 0x010a_cbb4,
        0x044 => 0x010a_cb9c,
        0x045 => 0x010a_cb88,
        0x046 => 0x010a_cb04,
        0x047 => 0x010a_caec,
        0x048 => 0x010a_cad4,
        0x049 => 0x010a_cabc,
        0x04a => 0x010a_cb70,
        0x04b => 0x010a_cb54,
        0x04c => 0x010a_cb34,
        0x04d => 0x010a_cb18,
        0x04e => 0x010a_caa0,
        0x04f => 0x010a_ca80,
        0x050 => 0x010a_ca60,
        0x051 => 0x010a_ca40,
        0x052 => 0x010a_ca28,
        0x053 => 0x010a_ca04,
        0x054 => 0x010a_c9e0,
        0x055 => 0x010a_c9ac,
        0x056 => 0x010a_c990,
        0x057 => 0x010a_c96c,
        0x058 => 0x010a_c95c,
        0x059 => 0x010a_c94c,
        0x05a => 0x010a_c93c,
        0x05b => 0x010a_c928,
        0x05c => 0x010a_c918,
        0x05d => 0x010a_c908,
        0x05e => 0x010a_c8f4,
        0x05f => 0x010a_c8e0,
        0x060 => 0x010a_c8d0,
        0x061 => 0x010a_c8c0,
        0x062 => 0x010a_c8b0,
        0x063 => 0x010a_c89c,
        0x064 => 0x010a_c88c,
        0x065 => 0x010a_c878,
        0x066 => 0x010a_c83c,
        0x067 => 0x010a_c828,
        0x068 => 0x010a_c7e8,
        0x069 => 0x010a_c7d4,
        0x06a => 0x010a_c7c0,
        0x06b => 0x010a_c780,
        0x06c => 0x010a_c768,
        0x06d => 0x010a_c754,
        0x06e => 0x010a_c6fc,
        0x06f => 0x010a_c6d0,
        0x070 => 0x010a_c6bc,
        0x071 => 0x010a_c67c,
        0x072 => 0x010a_c664,
        0x073 => 0x010a_c624,
        0x074 => 0x010a_c5f8,
        0x075 => 0x010a_c5e0,
        0x076 => 0x010a_c5a0,
        0x077 => 0x010a_c588,
        0x078 => 0x010a_c570,
        0x079 => 0x010a_c528,
        0x07a => 0x010a_c4fc,
        0x07b => 0x010a_c4e8,
        0x07c => 0x010a_c4d0,
        0x07d => 0x010a_c4b8,
        0x07e => 0x010a_c4a0,
        0x07f => 0x010a_c864,
        0x080 => 0x010a_c850,
        0x081 => 0x010a_c814,
        0x082 => 0x010a_c7fc,
        0x083 => 0x010a_c7ac,
        0x084 => 0x010a_c794,
        0x085 => 0x010a_c740,
        0x086 => 0x010a_c72c,
        0x087 => 0x010a_c714,
        0x088 => 0x010a_c6e4,
        0x089 => 0x010a_c6a8,
        0x08a => 0x010a_c690,
        0x08b => 0x010a_c650,
        0x08c => 0x010a_c638,
        0x08d => 0x010a_c5cc,
        0x08e => 0x010a_c5b4,
        0x08f => 0x010a_c60c,
        0x090 => 0x010a_c558,
        0x091 => 0x010a_c540,
        0x092 => 0x010a_c510,
        0x093 => 0x010a_c494,
        0x094 => 0x010a_b540,
        0x095 => 0x010a_bfa0,
        0x096 => 0x010a_bf94,
        0x097 => 0x010a_bf88,
        0x098 => 0x010a_bf78,
        0x099 => 0x010a_bf68,
        0x09a => 0x010a_bf58,
        0x09b => 0x010a_bf4c,
        0x09c => 0x010a_bf3c,
        0x09d => 0x010a_bf2c,
        0x09e => 0x010a_bf1c,
        0x09f => 0x010a_bf0c,
        0x0a0 => 0x010a_befc,
        0x0a1 => 0x010a_beec,
        0x0a2 => 0x010a_bedc,
        0x0a3 => 0x010a_becc,
        0x0a4 => 0x010a_bebc,
        0x0a5 => 0x010a_bea8,
        0x0a6 => 0x010a_be98,
        0x0a7 => 0x010a_be88,
        0x0a8 => 0x010a_be78,
        0x0a9 => 0x010a_be64,
        0x0aa => 0x010a_be54,
        0x0ab => 0x010a_be48,
        0x0ac => 0x010a_be38,
        0x0ad => 0x010a_be28,
        0x0ae => 0x010a_be18,
        0x0af => 0x010a_be08,
        0x0b0 => 0x010a_bdf8,
        0x0b1 => 0x010a_bde8,
        0x0b2 => 0x010a_bdd8,
        0x0b3 => 0x010a_bdc8,
        0x0b4 => 0x010a_bdb8,
        0x0b5 => 0x010a_bda8,
        0x0b6 => 0x010a_bd98,
        0x0b7 => 0x010a_bd88,
        0x0b8 => 0x010a_bd78,
        0x0b9 => 0x010a_bd64,
        0x0ba => 0x010a_bd50,
        0x0bb => 0x010a_bd3c,
        0x0bc => 0x010a_bd2c,
        0x0bd => 0x010a_bd18,
        0x0be => 0x010a_bd04,
        0x0bf => 0x010a_bcf0,
        0x0c0 => 0x010a_bcdc,
        0x0c1 => 0x010a_bcc8,
        0x0c2 => 0x010a_bcb4,
        0x0c3 => 0x010a_bca8,
        0x0c4 => 0x010a_bc98,
        0x0c5 => 0x010a_bc88,
        0x0c6 => 0x010a_bc78,
        0x0c7 => 0x010a_bc68,
        0x0c8 => 0x010a_bc58,
        0x0c9 => 0x010a_bc4c,
        0x0ca => 0x010a_bc3c,
        0x0cb => 0x010a_bc30,
        0x0cc => 0x010a_bc20,
        0x0cd => 0x010a_bc14,
        0x0ce => 0x010a_bc04,
        0x0cf => 0x010a_bbf4,
        0x0d0 => 0x010a_bbe8,
        0x0d1 => 0x010a_bbd8,
        0x0d2 => 0x010a_bbc8,
        0x0d3 => 0x010a_bbb8,
        0x0d4 => 0x010a_bba8,
        0x0d5 => 0x010a_bb98,
        0x0d6 => 0x010a_bb88,
        0x0d7 => 0x010a_c488,
        0x0d8 => 0x010a_c47c,
        0x0d9 => 0x010a_c470,
        0x0da => 0x010a_c460,
        0x0db => 0x010a_c454,
        0x0dc => 0x010a_c448,
        0x0dd => 0x010a_c43c,
        0x0de => 0x010a_c42c,
        0x0df => 0x010a_c420,
        0x0e0 => 0x010a_c410,
        0x0e1 => 0x010a_c400,
        0x0e2 => 0x010a_c3f0,
        0x0e3 => 0x010a_c3e0,
        0x0e4 => 0x010a_c3d0,
        0x0e5 => 0x010a_c3c0,
        0x0e6 => 0x010a_c3b0,
        0x0e7 => 0x010a_c3a0,
        0x0e8 => 0x010a_c390,
        0x0e9 => 0x010a_c384,
        0x0ea => 0x010a_c378,
        0x0eb => 0x010a_c36c,
        0x0ec => 0x010a_c35c,
        0x0ed => 0x010a_c350,
        0x0ee => 0x010a_c344,
        0x0ef => 0x010a_c338,
        0x0f0 => 0x010a_c328,
        0x0f1 => 0x010a_c31c,
        0x0f2 => 0x010a_c30c,
        0x0f3 => 0x010a_c2fc,
        0x0f4 => 0x010a_c2ec,
        0x0f5 => 0x010a_c2dc,
        0x0f6 => 0x010a_c2cc,
        0x0f7 => 0x010a_c2bc,
        0x0f8 => 0x010a_c2ac,
        0x0f9 => 0x010a_c29c,
        0x0fa => 0x010a_c28c,
        0x0fb => 0x010a_c280,
        0x0fc => 0x010a_c270,
        0x0fd => 0x010a_c260,
        0x0fe => 0x010a_c254,
        0x0ff => 0x010a_c248,
        0x100 => 0x010a_c23c,
        0x101 => 0x010a_c230,
        0x102 => 0x010a_c220,
        0x103 => 0x010a_c210,
        0x104 => 0x010a_c204,
        0x105 => 0x010a_c1f8,
        0x106 => 0x010a_c1ec,
        0x107 => 0x010a_c1dc,
        0x108 => 0x010a_c1d0,
        0x109 => 0x010a_c1c4,
        0x10a => 0x010a_c1b4,
        0x10b => 0x010a_c1a4,
        0x10c => 0x010a_c194,
        0x10d => 0x010a_c184,
        0x10e => 0x010a_c174,
        0x10f => 0x010a_c164,
        0x110 => 0x010a_c154,
        0x111 => 0x010a_c144,
        0x112 => 0x010a_c134,
        0x113 => 0x010a_c124,
        0x114 => 0x010a_c114,
        0x115 => 0x010a_c104,
        0x116 => 0x010a_c0f8,
        0x117 => 0x010a_c0ec,
        0x118 => 0x010a_c0dc,
        0x119 => 0x010a_c0cc,
        0x11a => 0x010a_c0bc,
        0x11b => 0x010a_c0b0,
        0x11c => 0x010a_c0a4,
        0x11d => 0x010a_c094,
        0x11e => 0x010a_c084,
        0x11f => 0x010a_c074,
        0x120 => 0x010a_c064,
        0x121 => 0x010a_c054,
        0x122 => 0x010a_c044,
        0x123 => 0x010a_c034,
        0x124 => 0x010a_c024,
        0x125 => 0x010a_c010,
        0x126 => 0x010a_c000,
        0x127 => 0x010a_bff0,
        0x128 => 0x010a_bfe0,
        0x129 => 0x010a_bfcc,
        0x12a => 0x010a_bfbc,
        0x12b => 0x010a_bfac,
        0x12c => 0x010a_bb78,
        0x12d => 0x010a_bb68,
        0x12e => 0x010a_bb54,
        0x12f => 0x010a_bb40,
        0x130 => 0x010a_bb2c,
        0x131 => 0x010a_bb18,
        0x132 => 0x010a_bb08,
        0x133 => 0x010a_baf4,
        0x134 => 0x010a_bae0,
        0x135 => 0x010a_bacc,
        0x136 => 0x010a_bab8,
        0x137 => 0x010a_baa4,
        0x138 => 0x010a_ba90,
        0x139 => 0x010a_ba78,
        0x13a => 0x010a_ba60,
        0x13b => 0x010a_ba48,
        0x13c => 0x010a_ba30,
        0x13d => 0x010a_ba18,
        0x13e => 0x010a_ba08,
        0x13f => 0x010a_b9f4,
        0x140 => 0x010a_b9e0,
        0x141 => 0x010a_b9cc,
        0x142 => 0x010a_b9b8,
        0x143 => 0x010a_b9a4,
        0x144 => 0x010a_b990,
        0x145 => 0x010a_b978,
        0x146 => 0x010a_b960,
        0x147 => 0x010a_b948,
        0x148 => 0x010a_b930,
        0x149 => 0x010a_b918,
        0x14a => 0x010a_b908,
        0x14b => 0x010a_b8f8,
        0x14c => 0x010a_b8e8,
        0x14d => 0x010a_b8d8,
        0x14e => 0x010a_b8c8,
        0x14f => 0x010a_b8b4,
        0x150 => 0x010a_b8a0,
        0x151 => 0x010a_b890,
        0x152 => 0x010a_b880,
        0x153 => 0x010a_b870,
        0x154 => 0x010a_b85c,
        0x155 => 0x010a_b84c,
        0x156 => 0x010a_b838,
        0x157 => 0x010a_b824,
        0x15a => 0x010a_b810,
        0x15b => 0x010a_b7f8,
        0x15c => 0x010a_b7e0,
        0x15d => 0x010a_b7c8,
        0x15e => 0x010a_b7b0,
        0x15f => 0x010a_b798,
        0x160 => 0x010a_b780,
        0x161 => 0x010a_b764,
        0x162 => 0x010a_b748,
        0x163 => 0x010a_b72c,
        0x164 => 0x010a_b710,
        0x165 => 0x010a_b6f4,
        0x166 => 0x010a_b6e0,
        0x167 => 0x010a_b6c8,
        0x168 => 0x010a_b6b0,
        0x169 => 0x010a_b698,
        0x16a => 0x010a_b680,
        0x16b => 0x010a_b668,
        0x16c => 0x010a_b654,
        0x16d => 0x010a_b63c,
        0x16e => 0x010a_b624,
        0x16f => 0x010a_b60c,
        0x170 => 0x010a_b5f4,
        0x171 => 0x010a_b5dc,
        0x172 => 0x010a_b5c8,
        0x173 => 0x010a_b5b0,
        0x174 => 0x010a_b598,
        0x175 => 0x010a_b580,
        0x176 => 0x010a_b568,
        0x177 => 0x010a_b550,
        0x178 => 0x010a_afd4,
        0x17f => 0x010a_af4c,
        0x180 => 0x010a_af38,
        0x181 => 0x010a_af24,
        0x182 => 0x010a_af10,
        0x183 => 0x010a_aefc,
        0x184 => 0x010a_aee8,
        0x185 => 0x010a_aed4,
        0x186 => 0x010a_aec0,
        0x187 => 0x010a_aeac,
        0x188 => 0x010a_ae98,
        0x189 => 0x010a_ae84,
        0x18a => 0x010a_ae6c,
        0x18b => 0x010a_ae54,
        0x18c => 0x010a_ae40,
        0x18d => 0x010a_ae28,
        0x18e => 0x010a_ae14,
        0x18f => 0x010a_adfc,
        0x190 => 0x010a_ade4,
        0x191 => 0x010a_adcc,
        0x192 => 0x010a_adb4,
        0x193 => 0x010a_ad9c,
        0x194 => 0x010a_ad84,
        0x195 => 0x010a_ad6c,
        0x196 => 0x010a_ad54,
        0x197 => 0x010a_ad3c,
        0x198 => 0x010a_ad24,
        0x199 => 0x010a_ad0c,
        0x19a => 0x010a_acf0,
        0x19b => 0x010a_acd8,
        0x19c => 0x010a_acc0,
        0x19d => 0x010a_acac,
        0x19e => 0x010a_ac94,
        0x19f => 0x010a_ac7c,
        0x1a0 => 0x010a_ac64,
        0x1a1 => 0x010a_ac4c,
        0x1a2 => 0x010a_ac34,
        0x1a3 => 0x010a_ac1c,
        0x1a4 => 0x010a_ac04,
        0x1a5 => 0x010a_abec,
        0x1a6 => 0x010a_abd4,
        0x1a7 => 0x010a_abbc,
        0x1a8 => 0x010a_aba4,
        0x1a9 => 0x010a_ab88,
        0x1aa => 0x010a_ab70,
        0x1ab => 0x010a_ab58,
        0x1ac => 0x010a_ab40,
        0x1ad => 0x010a_ab28,
        0x1ae => 0x010a_ab10,
        0x1af => 0x010a_aaf4,
        0x1b0 => 0x010a_aad8,
        0x1b1 => 0x010a_aabc,
        0x1b2 => 0x010a_aaa0,
        0x1b3 => 0x010a_aa88,
        0x1b4 => 0x010a_aa6c,
        0x1b5 => 0x010a_aa50,
        0x1b6 => 0x010a_aa34,
        0x1b7 => 0x010a_aa18,
        0x1b8 => 0x010a_a9fc,
        0x1b9 => 0x010a_a9e0,
        0x1ba => 0x010a_a9c4,
        0x1bb => 0x010a_a74c,
        0x1bc => 0x010a_a734,
        0x1bd => 0x010a_a9b4,
        0x1be => 0x010a_a9a4,
        0x1bf => 0x010a_a990,
        0x1c0 => 0x010a_a97c,
        0x1c1 => 0x010a_a96c,
        0x1c2 => 0x010a_a958,
        0x1c3 => 0x010a_a944,
        0x1c4 => 0x010a_a924,
        0x1c5 => 0x010a_a904,
        0x1c6 => 0x010a_a8e4,
        0x1c7 => 0x010a_a8c0,
        0x1c8 => 0x010a_a8b0,
        0x1c9 => 0x010a_a89c,
        0x1ca => 0x010a_a888,
        0x1cb => 0x010a_a874,
        0x1cc => 0x010a_a804,
        0x1cd => 0x010a_a7ec,
        0x1ce => 0x010a_a7d4,
        0x1cf => 0x010a_a7b8,
        0x1d0 => 0x010a_a79c,
        0x1d1 => 0x010a_a780,
        0x1d2 => 0x010a_a760,
        0x1d3 => 0x010a_a860,
        0x1d4 => 0x010a_a848,
        0x1d5 => 0x010a_a834,
        0x1d6 => 0x010a_a81c,
        0x1d7 => 0x010a_a67c,
        0x1d8 => 0x010a_a66c,
        0x1d9 => 0x010a_a65c,
        0x1da => 0x010a_a648,
        0x1db => 0x010a_a6a0,
        0x1dc => 0x010a_a68c,
        0x1dd => 0x010a_a724,
        0x1de => 0x010a_a710,
        0x1df => 0x010a_a6f8,
        0x1e0 => 0x010a_a6e4,
        0x1e1 => 0x010a_a6d0,
        0x1e2 => 0x010a_9568,
        0x1e3 => 0x010a_9550,
        0x1e4 => 0x010a_9538,
        0x1e5 => 0x010a_951c,
        0x1e6 => 0x010a_9500,
        0x1e7 => 0x010a_d5d4,
        0x1e8 => 0x010a_d5c4,
        0x1e9 => 0x010a_d5b4,
        0x1ea => 0x010a_a6c0,
        0x1eb => 0x010a_a6b0,
        0x1ec => 0x010a_94f0,
        0x1ed => 0x010a_94e0,
        0x1ee => 0x010a_94cc,
        0x1ef => 0x010a_b530,
        0x1f0 => 0x010a_b520,
        0x1f1 => 0x010a_b514,
        0x1f2 => 0x010a_b504,
        0x1f3 => 0x010a_b4f0,
        0x1f4 => 0x010a_b4e0,
        0x1f5 => 0x010a_b4d0,
        0x1f6 => 0x010a_b4bc,
        0x1f7 => 0x010a_b4b0,
        0x1f8 => 0x010a_b4a0,
        0x1f9 => 0x010a_b48c,
        0x1fa => 0x010a_b474,
        0x1fb => 0x010a_b464,
        0x1fc => 0x010a_b450,
        0x1fd => 0x010a_b43c,
        0x1fe => 0x010a_b424,
        0x1ff => 0x010a_b418,
        0x200 => 0x010a_b408,
        0x201 => 0x010a_b3f4,
        0x202 => 0x010a_b3dc,
        0x203 => 0x010a_b3cc,
        0x204 => 0x010a_b3b8,
        0x205 => 0x010a_b3a4,
        0x206 => 0x010a_b38c,
        0x207 => 0x010a_b380,
        0x208 => 0x010a_b370,
        0x209 => 0x010a_b35c,
        0x20a => 0x010a_b344,
        0x20b => 0x010a_b334,
        0x20c => 0x010a_b320,
        0x20d => 0x010a_b30c,
        0x20e => 0x010a_b2f4,
        0x20f => 0x010a_b2e8,
        0x210 => 0x010a_b2d8,
        0x211 => 0x010a_b2c4,
        0x212 => 0x010a_b2ac,
        0x213 => 0x010a_b29c,
        0x214 => 0x010a_b288,
        0x215 => 0x010a_b274,
        0x216 => 0x010a_b25c,
        0x217 => 0x010a_b250,
        0x218 => 0x010a_b240,
        0x219 => 0x010a_b22c,
        0x21a => 0x010a_b214,
        0x21b => 0x010a_b204,
        0x21c => 0x010a_b1f0,
        0x21d => 0x010a_b1dc,
        0x21e => 0x010a_b1c4,
        0x21f => 0x010a_b1b8,
        0x220 => 0x010a_b1a8,
        0x221 => 0x010a_b194,
        0x222 => 0x010a_b17c,
        0x223 => 0x010a_b16c,
        0x224 => 0x010a_b158,
        0x225 => 0x010a_b144,
        0x226 => 0x010a_b12c,
        0x227 => 0x010a_b120,
        0x228 => 0x010a_b110,
        0x229 => 0x010a_b0fc,
        0x22a => 0x010a_b0e4,
        0x22b => 0x010a_b0d4,
        0x22c => 0x010a_b0c0,
        0x22d => 0x010a_b0ac,
        0x22e => 0x010a_b094,
        0x22f => 0x010a_b084,
        0x230 => 0x010a_b074,
        0x231 => 0x010a_b05c,
        0x232 => 0x010a_b044,
        0x233 => 0x010a_b028,
        0x234 => 0x010a_b010,
        0x235 => 0x010a_b000,
        0x236 => 0x010a_afe8,
        0x238 => 0x010a_a638,
        0x239 => 0x010a_a62c,
        0x23a => 0x010a_a5fc,
        0x23b => 0x010a_a5d8,
        0x23c => 0x010a_a618,
        0x23d => 0x010a_a5ac,
        0x23e => 0x010a_a5bc,
        0x23f => 0x010a_9a14,
        0x240 => 0x010a_99f4,
        0x241 => 0x010a_99cc,
        0x242 => 0x010a_99c0,
        0x243 => 0x010a_99b4,
        0x244 => 0x010a_99a8,
        0x245 => 0x010a_9998,
        0x246 => 0x010a_9988,
        0x247 => 0x010a_9978,
        0x248 => 0x010a_9968,
        0x249 => 0x010a_9954,
        0x24a => 0x010a_9940,
        0x24b => 0x010a_992c,
        0x24c => 0x010a_98d0,
        0x24d => 0x010a_98bc,
        0x24e => 0x010a_991c,
        0x24f => 0x010a_9908,
        0x250 => 0x010a_98f4,
        0x251 => 0x010a_98e0,
        0x252 => 0x010a_98b0,
        0x253 => 0x010a_98a4,
        0x254 => 0x010a_9898,
        0x255 => 0x010a_988c,
        0x256 => 0x010a_9880,
        0x25c => 0x010a_d59c,
        0x25d => 0x010a_d584,
        0x25e => 0x010a_d56c,
        0x25f => 0x010a_d554,
        0x260 => 0x010a_d53c,
        0x261 => 0x010a_d524,
        0x262 => 0x010a_d50c,
        0x263 => 0x010a_d4f4,
        0x264 => 0x010a_d4d8,
        0x265 => 0x010a_d4bc,
        0x266 => 0x010a_d4a0,
        0x267 => 0x010a_d484,
        0x268 => 0x010a_d468,
        0x269 => 0x010a_d44c,
        0x26a => 0x010a_d430,
        0x26b => 0x010a_d414,
        0x26c => 0x010a_d3fc,
        0x26d => 0x010a_d3e4,
        0x26e => 0x010a_d3cc,
        0x26f => 0x010a_d3b0,
        0x270 => 0x010a_d398,
        0x271 => 0x010a_d380,
        0x272 => 0x010a_d368,
        0x273 => 0x010a_d350,
        0x274 => 0x010a_d338,
        0x275 => 0x010a_d320,
        0x276 => 0x010a_d308,
        0x277 => 0x010a_d2f0,
        0x278 => 0x010a_d2d8,
        0x279 => 0x010a_d2c0,
        0x27a => 0x010a_d2a4,
        0x27b => 0x010a_d288,
        0x27c => 0x010a_d26c,
        0x27d => 0x010a_d250,
        0x27e => 0x010a_d234,
        0x27f => 0x010a_d218,
        0x280 => 0x010a_d200,
        0x281 => 0x010a_d1e8,
        0x282 => 0x010a_d1d0,
        0x283 => 0x010a_d1b8,
        0x284 => 0x010a_d1a4,
        0x285 => 0x010a_d18c,
        0x286 => 0x010a_d174,
        0x287 => 0x010a_d15c,
        0x288 => 0x010a_a024,
        0x289 => 0x010a_9a44,
        0x28a => 0x010a_a548,
        0x28b => 0x010a_a518,
        0x28c => 0x010a_a4f4,
        0x28d => 0x010a_a4d0,
        0x28e => 0x010a_a4b4,
        0x28f => 0x010a_a478,
        0x290 => 0x010a_a44c,
        0x291 => 0x010a_a420,
        0x292 => 0x010a_a404,
        0x293 => 0x010a_a3c8,
        0x294 => 0x010a_a39c,
        0x295 => 0x010a_a370,
        0x296 => 0x010a_a34c,
        0x297 => 0x010a_a308,
        0x298 => 0x010a_a2d0,
        0x299 => 0x010a_a29c,
        0x29a => 0x010a_a278,
        0x29b => 0x010a_9fd4,
        0x29c => 0x010a_9f58,
        0x29d => 0x010a_9f7c,
        0x29e => 0x010a_9fa0,
        0x29f => 0x010a_9f38,
        0x2a0 => 0x010a_9f08,
        0x2a1 => 0x010a_9ed8,
        0x2a2 => 0x010a_9e9c,
        0x2a3 => 0x010a_9e7c,
        0x2a4 => 0x010a_9de0,
        0x2a5 => 0x010a_9e10,
        0x2a6 => 0x010a_9e40,
        0x2a7 => 0x010a_9db8,
        0x2a8 => 0x010a_9d80,
        0x2a9 => 0x010a_9d48,
        0x2aa => 0x010a_9d00,
        0x2ab => 0x010a_9cd4,
        0x2ac => 0x010a_a26c,
        0x2ad => 0x010a_a240,
        0x2ae => 0x010a_a224,
        0x2af => 0x010a_a208,
        0x2b0 => 0x010a_a1f4,
        0x2b1 => 0x010a_a1c0,
        0x2b2 => 0x010a_a19c,
        0x2b3 => 0x010a_a178,
        0x2b4 => 0x010a_a164,
        0x2b5 => 0x010a_a140,
        0x2b6 => 0x010a_a11c,
        0x2b7 => 0x010a_a0e8,
        0x2b8 => 0x010a_a0cc,
        0x2b9 => 0x010a_a090,
        0x2ba => 0x010a_a064,
        0x2bb => 0x010a_a038,
        0x2bc => 0x010a_a004,
        0x2bd => 0x010a_9fec,
        0x2be => 0x010a_9cc4,
        0x2bf => 0x010a_9c98,
        0x2c0 => 0x010a_9c78,
        0x2c1 => 0x010a_9c58,
        0x2c2 => 0x010a_9c40,
        0x2c3 => 0x010a_9c08,
        0x2c4 => 0x010a_9be0,
        0x2c5 => 0x010a_9bb8,
        0x2c6 => 0x010a_9ba0,
        0x2c7 => 0x010a_9b78,
        0x2c8 => 0x010a_9b50,
        0x2c9 => 0x010a_9b1c,
        0x2ca => 0x010a_9afc,
        0x2cb => 0x010a_9abc,
        0x2cc => 0x010a_9a8c,
        0x2cd => 0x010a_9a5c,
        0x2ce => 0x010a_9a24,
        0x2cf => 0x010a_99dc,
        0x2d0 => 0x010a_963c,
        0x2d1 => 0x010a_9628,
        0x2d2 => 0x010a_a5e8,
        0x2d3 => 0x010a_a594,
        0x2d4 => 0x010a_a55c,
        0x2d5 => 0x010a_a578,
        0x2d6 => 0x010a_9614,
        0x2d7 => 0x010a_95fc,
        0x2d8 => 0x010a_986c,
        0x2d9 => 0x010a_9858,
        0x2da => 0x010a_9844,
        0x2db => 0x010a_982c,
        0x2dc => 0x010a_9818,
        0x2dd => 0x010a_9800,
        0x2de => 0x010a_97ec,
        0x2df => 0x010a_97d4,
        0x2e0 => 0x010a_97bc,
        0x2e1 => 0x010a_97a4,
        0x2e2 => 0x010a_978c,
        0x2e3 => 0x010a_9774,
        0x2e4 => 0x010a_9760,
        0x2e5 => 0x010a_9748,
        0x2e6 => 0x010a_9730,
        0x2e7 => 0x010a_9718,
        0x2e8 => 0x010a_9700,
        0x2e9 => 0x010a_96e8,
        0x2ea => 0x010a_96d0,
        0x2eb => 0x010a_96b8,
        0x2ec => 0x010a_96a0,
        0x2ed => 0x010a_9684,
        0x2ee => 0x010a_966c,
        0x2ef => 0x010a_9650,
        0x2f0 => 0x010a_949c,
        0x2f1 => 0x010a_94b8,
        0x2f2 => 0x010a_95ac,
        0x2f3 => 0x010a_9594,
        0x2f4 => 0x010a_957c,
        0x2f5 => 0x010a_9490,
        _ => 0,
    };
    if name != 0 {
        return name;
    }
    e.with_stack(0xc, |e, buffer| {
        typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![buffer, 0xau32, PASS_NAME_FORMAT, pass]); words buffer, 0xau32, PASS_NAME_FORMAT, pass);
    });
    PASS_NAME_UNKNOWN
}

// Typed from 00b540b0
pub fn return_depth_texture(e: &mut Engine) -> u32 {
    let object = e.global::<u32>(0x011f_91acu32);
    typed_call!(crate::scene::FAMILY, 0x00ba_39a0, crate::scene::frame::return_rendered_texture(e, crate::word_as(object.wrapping_add(0x204))); registers object.wrapping_add(0x204))
    .u32()
}

// Typed from 00b540f0
pub fn next_accumulator(e: &mut Engine) -> u32 {
    let index = e.global::<u32>(ACCUMULATOR_INDEX);
    let array = e.global::<u32>(ACCUMULATOR_ARRAY);
    let slot = array.wrapping_add(index.wrapping_mul(4));
    e.set_global(ACCUMULATOR_INDEX, index.wrapping_add(1));
    e.mem.u32(slot)
}

// Typed from 00b54110
pub fn set_scene_fog(e: &mut Engine, this: Ptr, fog: Ptr) {
    use super::fog_property::BSFogProperty;

    let field = this.addr().wrapping_add(0x134);
    let fog = fog.addr();
    if fog != 0 {
        let old = e.mem.u32(field);
        if old != fog {
            if old != 0 {
                release_ni_pointer(e, old);
            }
            e.mem.set_u32(field, fog);
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![fog.wrapping_add(4)]);
        }
        return;
    }
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x64)
    );
    let made = if memory != 0 {
        typed_call!(
            FAMILY,
            0x00bb_8180,
            crate::shader::fog_property::construct(e, crate::word_as(memory))
        )
        .addr()
    } else {
        0
    };
    let old = e.mem.u32(field);
    if old != made {
        if old != 0 {
            release_ni_pointer(e, old);
        }
        e.mem.set_u32(field, made);
        if made != 0 {
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![made.wrapping_add(4)]);
        }
    }
    let property = Ptr::<BSFogProperty>::new(e.mem.u32(field));
    let distance = f32::from_bits(x87_quiet_bits(e.global::<u32>(FOG_DISTANCE)));
    e.set(property, BSFogProperty::fStartDistance, distance);
    e.set(property, BSFogProperty::fEndDistance, distance);
    e.set(
        property,
        BSFogProperty::fPower,
        f32::from_bits(x87_store32(1.0)),
    );

    e.mem.set_f32(property.addr().wrapping_add(0x34), distance);
    e.mem.set_f32(property.addr().wrapping_add(0x38), distance);
    let half = x87_quiet_bits(e.global::<u32>(0x0101_6248u32));

    for word in 0..3u32 {
        e.mem
            .set_u32(property.addr().wrapping_add(0x20 + 4 * word), half);
    }

    let property = e.mem.u32(field);
    for word in 0..3u32 {
        e.mem.set_u32(property.wrapping_add(0x54 + 4 * word), half);
    }
}

// Typed from 00b54280
pub fn reset(e: &mut Engine, this: Ptr) -> Ptr {
    for (address, value) in [(0x011f_9308u32, 0u8), (0x011f_9200, 0), (0x011f_91df, 1)] {
        e.set_global(address, value);
    }
    e.set_global(0x011f_91e4u32, 0u32);
    e.set_global(0x011f_91e0u32, 0u32);
    e.set_global(0x011f_91deu32, 1u8);
    e.set_global(0x011f_91ddu32, 0u8);
    e.set_global(SHADER_FLAGS, 0x2fu32);
    e.set_global(0x011f_91f8u32, 0x00b4_f2e0u32);
    e.set_global(0x011f_91f0u32, 0u32);
    e.set_global(OBJECT_TYPE_FUNCTION, 0u32);
    e.set_global(0x011f_91c7u32, 1u8);
    e.set_global(SET_UP_DONE, 0u8);
    e.set_global(0x011f_91c5u32, 0u8);
    e.set_global(0x011f_91a7u32, 0u8);
    e.set_global(0x011f_91c0u32, 0u32);
    e.set_global(PROFILE_SETTING, 0u32);
    e.set_global(0x011f_91a5u32, 1u8);
    let mut slot = SHADER_TABLE;
    while (i32::from_ne_bytes(slot.to_ne_bytes()))
        < (i32::from_ne_bytes(0x011f_95d4u32.to_ne_bytes()))
    {
        let shader = e.mem.u32(slot);
        if shader != 0 {
            release_ni_pointer(e, shader);
            e.mem.set_u32(slot, 0);
        }
        slot += 4;
    }
    for global in [
        0x011f_950c,
        0x011f_9514u32,
        TEXTURE,
        0x011f_9518u32,
        0x011f_951cu32,
        0x011f_9520u32,
        0x011f_9524u32,
        0x011f_9528u32,
        0x011f_952cu32,
        0x011f_9530u32,
        0x011f_9534u32,
        0x011f_9538u32,
        0x011f_953cu32,
        0x011f_9540u32,
        0x011f_9544u32,
        0x011f_95d4u32,
    ] {
        release_global(e, global);
    }
    e.set_global(0x011f_91c4u32, 0u8);
    e.set_global(0x011a_d80cu32, 1u8);
    e.set_global(0x011f_91dcu32, 0u8);
    e.set_global(COPIED_FLAG, 1u8);
    e.set_global(0x011f_9178u32, 0u32);
    release_global(e, ACCUMULATOR);
    e.set_global(0x011f_9181u32, 0u8);
    let value = x87_quiet_bits(e.global::<u32>(DEFAULT_VALUE));
    typed_call!(
        FAMILY,
        0x00b5_4000,
        crate::shader::tasks::fov_ratio(e, f32::from_bits(value))
    );
    for address in [0x011f_9190u32, 0x011f_918c, 0x011f_9188, 0x011f_9184] {
        e.set_global(address, 1.0f32);
    }
    e.set_global(0x011f_91a3u32, 0u8);
    e.set_global(0x011f_9182u32, 0u8);
    e.set_global(0x011f_9180u32, 0u8);
    e.set_global(0x011f_917cu32, 0u32);
    e.set_global(VERSION_3_BOTH, 0u8);
    e.set_global(SHADER_1D_SELECT, 0u8);
    e.set_global(0x011f_91acu32, 0u32);
    this
}

// Typed from 00b54630
pub fn shutdown(e: &mut Engine, full: u8) {
    if full != 0 {
        typed_call!(FAMILY, 0x00b6_2a20, super::grass::clear_caches(e));
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b5_9940,
            crate::shader::projection::update_entries(e)
        );
        typed_call!(FAMILY, 0x00ba_50d0, super::effect_passes::release_global(e));
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00bc_0940,
            crate::shader::bolt_effect::clear_global(e)
        );
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00bc_4610,
            crate::shader::beam::clear_global(e)
        );
        for global in [
            0x011f_950c,
            TEXTURE,
            0x011f_9514u32,
            0x011f_9518u32,
            0x011f_951cu32,
            0x011f_9520u32,
            0x011f_9524u32,
            0x011f_9528u32,
            0x011f_952cu32,
            0x011f_9530u32,
            0x011f_9534u32,
            0x011f_9538u32,
            0x011f_953cu32,
            0x011f_9540u32,
            0x011f_9544u32,
            0x011f_95d4u32,
        ] {
            release_global(e, global);
        }
        e.set_global(0x011f_917cu32, 0u32);
        let object = e.global::<u32>(0x011f_91acu32);
        if object != 0 {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b9_7690,
                crate::shader::image_manager::destroy(e, crate::word_as(object))
            );
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, object]);
            e.set_global(0x011f_91acu32, 0u32);
        }
        let object = e.global::<u32>(0x011f_91a8u32);
        if object != 0 {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_f0b0,
                crate::shader::texture_lists::destroy(e, crate::word_as(object))
            );
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, object]);
            e.set_global(0x011f_91a8u32, 0u32);
        }
        release_global(e, ACCUMULATOR);
        e.with_stack(0x100, |e, buffer| {
            for index in 0..0x23u32 {
                let slot = SHADER_TABLE + 4 * index;
                let shader = e.mem.u32(slot);
                if shader == 0 {
                    continue;
                }
                let count = e.mem.u32(shader + 4);
                if count > 1 {
                    typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![buffer, 0xffu32, SHADER_LEAKING, index, count]); words buffer, 0xffu32, SHADER_LEAKING, index, count);
                }
                let shader = e.mem.u32(slot);
                if shader != 0 {
                    release_ni_pointer(e, shader);
                    e.mem.set_u32(slot, 0);
                }
            }
        });
        let holder = e.global::<u32>(HOLDER);
        if holder != 0 {
            let name = e.mem.u32(holder);
            if name != e.global::<u32>(FIXED_STRING_NONE) {
                e.call(IMPORT_INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
            }
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, holder]);
        }
        e.set_global(HOLDER, 0u32);
        e.set_global(SET_UP_DONE, 0u8);
        typed_call!(
            FAMILY,
            0x00ba_2d80,
            crate::shader::tasks::stop_threads(e, crate::word_as(RENDER_THREADS))
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00a2_9680,
            crate::crt::ni_alloc::empty(e)
        );
        release_global(e, SECOND_ACCUMULATOR);
    }
    release_global(e, 0x011f_9508u32);
    e.set_global(0x011f_91e0u32, 0u32);
    release_global(e, 0x011f_95d8);
    let mut array = e.global::<u32>(ACCUMULATOR_ARRAY);
    let mut index = 0u32;
    while index < e.global::<u32>(ACCUMULATOR_COUNT) {
        let slot = array.wrapping_add(4 * index);
        let accumulator = e.mem.u32(slot);
        if accumulator != 0 {
            release_ni_pointer(e, accumulator);
            e.mem.set_u32(slot, 0);
            array = e.global::<u32>(ACCUMULATOR_ARRAY);
        }
        index += 1;
    }
    if array != 0 {
        let count = e.mem.u32(array - 4);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(array),
                4,
                crate::word_as(count),
                0x0045_cec0
            )
        );
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, array - 4]);
    }
}

// Typed from 00b55360
pub fn set_object_type_recurse(e: &mut Engine, object: u32, object_type: u32) {
    if object == 0 {
        return;
    }
    if e.vcall(object, 0x18, &args![]).u32() != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(object),
                crate::word_as(3u32)
            )
        );
        return;
    }
    if e.vcall(object, 0xc, &args![]).u32() == 0 {
        return;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(object + 0xa6)) {
        let children = e.mem.u32(object + 0xa0);
        let child = e.mem.u32(children + 4 * index);
        if child != 0 {
            typed_call!(
                FAMILY,
                0x00b5_5360,
                set_object_type_recurse(e, child, object_type)
            );
        }
        index += 1;
    }
}

// Typed from 00b553d0
pub fn set_emittance_recurse(e: &mut Engine, object: u32, color: u32) {
    if object == 0 {
        return;
    }
    if e.vcall(object, SLOT_IS_GEOMETRY, &args![]).u32() != 0 {
        let material = typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(object),
                crate::word_as(MATERIAL_PROPERTY_TYPE)
            )
        );
        let shader = typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(object),
                crate::word_as(SHADER_PROPERTY_TYPE)
            )
        );
        if material == 0 || shader == 0 {
            return;
        }
        if e.mem.u32(shader.wrapping_add(0x20)) & 0x2000_0000 == 0 {
            return;
        }
        let v = e.mem.u32(color);
        e.mem.set_u32(material.wrapping_add(0x28), v);
        let v = e.mem.u32(color.wrapping_add(4));
        e.mem.set_u32(material.wrapping_add(0x2c), v);
        let v = e.mem.u32(color.wrapping_add(8));
        let revision = e.mem.u32(material.wrapping_add(0x44));
        e.mem
            .set_u32(material.wrapping_add(0x44), revision.wrapping_add(1));
        e.mem.set_u32(material.wrapping_add(0x30), v);
        return;
    }
    let node = e.vcall(object, SLOT_IS_NODE, &args![]).u32();
    if node == 0 {
        return;
    }
    let count = u32::from(e.mem.u16(node.wrapping_add(0xa6)));
    let mut index = 0u32;
    while index < count {
        let buffer = e.mem.u32(node.wrapping_add(0xa0));
        let child = e.mem.u32(buffer.wrapping_add(index.wrapping_mul(4)));
        if child != 0 {
            typed_call!(FAMILY, 0x00b5_53d0, set_emittance_recurse(e, child, color));
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00b55480
pub fn update_material_recurse(e: &mut Engine, object: u32, value: u32) {
    if object == 0 {
        return;
    }
    if e.vcall(object, 0x18, &args![]).u32() != 0 {
        let first = typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(object),
                crate::word_as(2u32)
            )
        );
        let shader_property = typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(object),
                crate::word_as(3u32)
            )
        );
        if first != 0
            && shader_property != 0
            && e.mem.u32(shader_property + 0x20) & 0x2000_0000 != 0
        {
            e.mem.set_u32(first + 0x34, value);
        }
        return;
    }
    let node = e.vcall(object, 0xc, &args![]).u32();
    if node == 0 {
        return;
    }
    let count = u32::from(e.mem.u16(node + 0xa6));
    for index in 0..count {
        let children = e.mem.u32(node + 0xa0);
        let child = e.mem.u32(children + 4 * index);
        if child != 0 {
            typed_call!(
                FAMILY,
                0x00b5_5480,
                update_material_recurse(e, child, value)
            );
        }
    }
}

// Typed from 00b55540
pub fn set_fog_property(e: &mut Engine, index: u32, fog: Ptr) {
    let node = e
        .mem
        .u32(SHADOW_SCENE_NODES.wrapping_add(index.wrapping_mul(4)));
    typed_call!(
        FAMILY,
        0x00b5_4110,
        crate::shader::manager::set_scene_fog(e, crate::word_as(node), crate::word_as(fog))
    );
}

// Typed from 00b55560
pub fn get_shader(e: &mut Engine, index: u32) -> Ptr {
    if e.global::<u32>(0x011f_9508u32) == 0 || index > LAST_SHADER_INDEX {
        return Ptr::new(0);
    }
    let slot = SHADER_TABLE.wrapping_add(index.wrapping_mul(4));
    if e.mem.u32(slot) != 0 {
        return Ptr::new(e.mem.u32(slot));
    }
    let tls = e.tls();
    let saved_context = e.mem.u32(tls.wrapping_add(TLS_CONTEXT));
    e.mem.set_u32(tls.wrapping_add(TLS_CONTEXT), 5);
    let created = match index {
        4 => {
            typed_call!(FAMILY, 0x00b5_5560, get_shader(e, 1));
            Some(
                engine_core::typed_call!(
                    crate::shader::FAMILY,
                    0x00bd_4750,
                    crate::shader::branch::create(e)
                )
                .addr(),
            )
        }
        0x1d => {
            if e.global::<u8>(SHADER_1D_SELECT) != 0 {
                Some(
                    engine_core::typed_call!(
                        crate::shader::FAMILY,
                        0x00bb_d0d0,
                        crate::shader::lighting_programs::create(e)
                    )
                    .addr(),
                )
            } else {
                let held = e.mem.u32(slot);
                if held != 0 {
                    release_ni_pointer(e, held);
                    e.mem.set_u32(slot, 0);
                    let shader = e.mem.u32(slot);
                    e.mem.set_u32(tls.wrapping_add(TLS_CONTEXT), saved_context);
                    return Ptr::new(shader);
                }
                None
            }
        }
        _ => create_shader(e, index),
    };
    if let Some(shader) = created {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a5_f860,
            crate::dispatch::methods::interlocked_decrement_initialize(
                e,
                crate::word_as(slot),
                crate::word_as(shader)
            )
        );
    }
    e.mem.set_u32(tls.wrapping_add(TLS_CONTEXT), saved_context);
    Ptr::new(e.mem.u32(slot))
}

// Typed from 00b557d0
pub fn refresh_shaders(e: &mut Engine) {
    let mut slot = SHADER_TABLE;
    while slot < SHADER_TABLE_END {
        let shader = e.mem.u32(slot);
        if shader != 0 {
            let mut rtti = e.vcall(shader, 8, &args![]).u32();
            let mut found = false;
            while rtti != 0 {
                if rtti == RTTI {
                    found = true;
                    break;
                }
                rtti = e.mem.u32(rtti.wrapping_add(4));
            }
            if found {
                e.vcall(shader, 0x120, &args![]);
            }
        }
        slot = slot.wrapping_add(4);
    }
    let manager = e.global::<u32>(0x011f_91acu32);
    typed_call!(
        FAMILY,
        0x00b8_b3b0,
        crate::shader::image_space::reload_effects(e, crate::word_as(manager))
    );
}

// Typed from 00b55840
pub fn get_texture(
    e: &mut Engine,
    name: Ptr,
    load_missing: bool,
    texture: Ptr,
    refuse_without_mipmaps: bool,
    cube: bool,
) {
    let slot = texture.addr();
    if !name.is_null() {
        typed_call!(
            crate::render::FAMILY,
            0x00a6_1b90,
            crate::render::texture_palette::get_texture_by_path(
                e,
                crate::word_as(name),
                crate::word_as(texture)
            )
        );
        if !load_missing {
            return;
        }
        let finder = e.global::<u32>(FILE_FINDER);
        if e.mem.u32(slot) == 0
            && finder != 0
            && typed_call!(
                crate::archives::FAMILY,
                0x00af_e0d0,
                crate::archives::finder::find(
                    e,
                    crate::word_as(finder),
                    crate::word_as(name),
                    Ptr::new(0),
                    6,
                    2
                )
            ) != 0
        {
            e.with_stack(4, |e, local| {
                let made = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_8170,
                    crate::cell_refs::methods::fixed_string_construct(
                        e,
                        crate::word_as(local),
                        crate::word_as(name)
                    )
                )
                .addr();
                let object = if cube {
                    let renderer = e.global::<u32>(0x011f_9508u32);
                    typed_call!(
                        crate::nimain::FAMILY,
                        0x00a6_0f60,
                        crate::nimain::source_cube_map::create_from_file(
                            e,
                            crate::word_as(made),
                            crate::word_as(renderer),
                            crate::word_as(FORMAT_PREFS)
                        )
                    )
                    .addr()
                } else {
                    typed_call!(
                        crate::nimain::FAMILY,
                        0x00a5_fd70,
                        crate::nimain::source_texture::create(
                            e,
                            crate::word_as(made),
                            crate::word_as(FORMAT_PREFS),
                            1,
                            0
                        )
                    )
                    .addr()
                };
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(
                        e,
                        crate::word_as(texture),
                        crate::word_as(object)
                    )
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_81b0,
                    crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(local))
                );
            });
            let held = e.mem.u32(slot);
            if held != 0 {
                typed_call!(
                    crate::render::FAMILY,
                    0x00a6_1c50,
                    crate::render::texture_palette::set_texture(e, crate::word_as(held), 0)
                );
            }
        }
        if !refuse_without_mipmaps || e.mem.u32(slot) == 0 {
            return;
        }
        let held = e.mem.u32(slot);
        let source = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(e, crate::word_as(held), crate::word_as(RTTI_RECORD))
        )
        .addr();
        let renderer_data = e.mem.u32(e.mem.u32(slot).wrapping_add(0x24));
        if renderer_data == 0 {
            return;
        }
        if e.vcall(renderer_data, 0x98, &args![]).u32() > 1 {
            return;
        }
        e.with_stack(MESSAGE_BYTES, |e, buffer| {
            if source != 0 {
                let text = e.mem.u32(source.wrapping_add(0x34));
                typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![buffer, MESSAGE_BYTES, NO_MIPMAPS_MESSAGE, text]); words buffer, MESSAGE_BYTES, NO_MIPMAPS_MESSAGE, text);
            } else {
                typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![buffer, MESSAGE_BYTES, NO_MIPMAPS_PLAIN_MESSAGE]); words buffer, MESSAGE_BYTES, NO_MIPMAPS_PLAIN_MESSAGE);
            }
        });
    }
    let held = e.mem.u32(slot);
    if held != 0 {
        release_ni_pointer(e, held);
        e.mem.set_u32(slot, 0);
    }
}

// Typed from 00b55a10
pub fn create_debug_shader(e: &mut Engine) {
    if e.global::<u32>(0x011f_9508u32) == 0 {
        return;
    }
    if e.global::<u32>(DEBUG_SHADER) == 0 {
        let context = e.tls() + TLS_CONTEXT;
        let saved = e.mem.u32(context);
        e.mem.set_u32(context, 5);
        let shader = engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00bd_23f0,
            crate::shader::debug_passes::create(e)
        )
        .addr();
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a5_f860,
            crate::dispatch::methods::interlocked_decrement_initialize(
                e,
                crate::word_as(DEBUG_SHADER),
                crate::word_as(shader)
            )
        );
        e.mem.set_u32(context, saved);
        if e.global::<u32>(DEBUG_SHADER) == 0 {
            return;
        }
    }
    let shader = e.global::<u32>(DEBUG_SHADER);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bd_1cf0,
        crate::shader::debug_passes::select_target(e, crate::word_as(shader), Ptr::new(0))
    );
}

// Typed from 00b55ac0
pub fn select_effect(e: &mut Engine, index: u32, second: u32, third: u32) {
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::ImageSpace, |e| {
        image_space_in(e, index, second, third)
    });
}

// Typed from 00b55b00
pub fn set_forced_darkness(e: &mut Engine, object: u32, darkness: u32) {
    let property = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(object),
            crate::word_as(SHADER_PROPERTY_TYPE)
        )
    );
    if property != 0 {
        let kind = e.mem.u32(property.wrapping_add(0x1c));
        if kind.wrapping_sub(1) <= 0xb {
            e.mem
                .set_u32(property.wrapping_add(0x6c), x87_quiet_bits(darkness));
        }
    }
    let node = e.vcall(object, SLOT_IS_NODE, &args![]).u32();
    if node == 0 {
        return;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(object.wrapping_add(0xa6))) {
        let buffer = e.mem.u32(object.wrapping_add(0xa0));
        let child = e.mem.u32(buffer.wrapping_add(index.wrapping_mul(4)));
        if child != 0 {
            typed_call!(
                FAMILY,
                0x00b5_5b00,
                set_forced_darkness(e, child, x87_quiet_bits(darkness))
            );
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00b55b80
pub fn set_object_type(e: &mut Engine, object: u32) {
    if object != 0 {
        let kind = object_type(e, object);
        typed_call!(
            FAMILY,
            0x00b5_5360,
            set_object_type_recurse(e, object, kind)
        );
    }
}

// Typed from 00b55bb0
pub fn create_textures(e: &mut Engine) {
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        for word in 0..0x11u32 {
            let value = e.global::<u32>(CUBE_PIXEL_FORMAT + 4 * word);
            e.mem
                .set_u32(frame.wrapping_add(FRAME_PIXEL_FORMAT + 4 * word), value);
        }
        let memory = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0x74));
        let cube = if memory != 0 {
            typed_call!(crate::nimain::FAMILY, 0x00a7_c190, crate::nimain::pixel_data::sized_constructor(e, crate::word_as(memory), 0x80, 0x80, crate::word_as(frame.wrapping_add(FRAME_PIXEL_FORMAT)), 1, 6)).addr()
        } else {
            0
        };
        if cube != 0 {
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![cube.wrapping_add(4)]);
        }
        let revision = e.mem.u32(cube.wrapping_add(REVISION)).wrapping_add(1);
        e.mem.set_u32(cube.wrapping_add(REVISION), revision);
        let constants = CubeConstants {
            half_size: e.global::<f64>(CUBE_HALF_SIZE),
            minus_half_size: e.global::<f64>(CUBE_MINUS_HALF_SIZE),
            depth_squared: e.global::<f64>(CUBE_DEPTH_SQUARED),
            half: e.global::<f64>(HALF),
            scale: e.global::<f64>(BYTE_SCALE),
        };
        for face in 0..6u32 {
            let pixels = cube_face_pixels(e, cube, face);
            normal_cube_face(e, face, pixels, &constants);
        }

        let prefs = frame.wrapping_add(FRAME_PREFS);
        e.mem.set_u32(prefs, 2);
        e.mem.set_u32(prefs.wrapping_add(8), 0);
        e.mem.set_u32(prefs.wrapping_add(4), 0);

        let error_map = solid_texture(
            e,
            0x10,
            PIXEL_FORMAT,
            &[0xff, 0, 0, 0xff],
            false,
            0x010a_da24,
            0x011f_9514u32,
        );
        let normal_map = solid_texture(
            e,
            0x10,
            0x011a_a2e8u32,
            &[0x80, 0x80, 0xff],
            false,
            0x010a_da0c,
            TEXTURE,
        );
        let gloss_map = solid_texture(
            e,
            0x10,
            PIXEL_FORMAT,
            &[0x80, 0x80, 0xff, 0x40],
            false,
            0x010a_d9f0,
            0x011f_9518u32,
        );


        let memory = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0x74));
        let made = if memory != 0 {
            typed_call!(crate::nimain::FAMILY, 0x00a7_c190, crate::nimain::pixel_data::sized_constructor(e, crate::word_as(memory), 0x10, 0x10, crate::word_as(0x011a_a2e8u32), 1, 1)).addr()
        } else {
            0
        };
        let held = if normal_map != made {
            release_ni_pointer(e, normal_map);
            if made != 0 {
                e.call(IMPORT_INTERLOCKED_INCREMENT, &args![made.wrapping_add(4)]);
            }
            made
        } else {
            normal_map
        };
        fill_pixels(e, held, 0x10, 0x10, &[0, 0, 0]);
        mark_pixels_changed(e, held, false);
        texture_from_pixels(
            e,
            held,
            0x010a_d9d8,
            FORMAT_PREFS,
            0x011f_951cu32,
        );

        typed_call!(FAMILY, 0x00b5_5840, crate::shader::manager::get_texture(e, Ptr::new(0x010a_d9a4), crate::word_as(1u32), crate::word_as(0x011f_9520u32), crate::word_as(1u32), crate::word_as(0u32)); words 0x010a_d9a4u32, 1u32, 0x011f_9520u32, 1u32, 0u32);
        typed_call!(FAMILY, 0x00b5_5840, crate::shader::manager::get_texture(e, Ptr::new(0x010a_d970), crate::word_as(1u32), crate::word_as(0x011f_9524u32), crate::word_as(1u32), crate::word_as(0u32)); words 0x010a_d970u32, 1u32, 0x011f_9524u32, 1u32, 0u32);

        let hide_secret_map = solid_texture(
            e,
            4,
            PIXEL_FORMAT,
            &[0, 0, 0, 0x40],
            true,
            0x010a_d958,
            0x011f_9528u32,
        );
        let effect_map = solid_texture(
            e,
            4,
            PIXEL_FORMAT,
            &[0, 0, 0, 0xff],
            false,
            0x010a_d93c,
            0x011f_952cu32,
        );

        let name_slot = frame.wrapping_add(FRAME_NAME);
        let buffer = frame.wrapping_add(FRAME_BUFFER);
        for (format, text, global) in [

            (0x010a_d910u32, 0x010a_d8f8u32, 0x011f_9544u32),

            (0x010a_d8e4, 0x010a_d8cc, 0x011f_95d4u32),
        ] {
            format_effects_path(e, frame, format);
            let name = e.call(FIXED_STRING_MAKE, &args![text]).u32();
            e.mem.set_u32(name_slot, name);
            let renderer = e.global::<u32>(0x011f_9508u32);
            let cube_map = typed_call!(crate::nimain::FAMILY, 0x00a6_1120, crate::nimain::source_cube_map::create_from_files(e, crate::word_as(buffer), crate::word_as(buffer), crate::word_as(buffer), crate::word_as(buffer), crate::word_as(buffer), crate::word_as(buffer), crate::word_as(renderer), crate::word_as(name_slot), crate::word_as(FORMAT_PREFS))).addr();
            assign_global(e, global, cube_map);
            let name = e.mem.u32(name_slot);
            release_fixed_string(e, name);
        }
        for (format, global) in [

            (0x010a_d8c0u32, 0x011f_9530u32),

            (0x010a_d8b0, 0x011f_953cu32),
        ] {
            format_effects_path(e, frame, format);
            let name = e.call(FIXED_STRING_MAKE, &args![buffer]).u32();
            e.mem.set_u32(name_slot, name);
            let texture = typed_call!(crate::nimain::FAMILY, 0x00a5_fd70, crate::nimain::source_texture::create(e, crate::word_as(name_slot), crate::word_as(FORMAT_PREFS), 1, 0)).addr();
            assign_global(e, global, texture);
            let name = e.mem.u32(name_slot);
            release_fixed_string(e, name);
        }

        let empty_noise_map = solid_texture(
            e,
            4,
            PIXEL_FORMAT,
            &[0x8f, 0x8f, 0x8f, 0xff],
            false,
            0x010a_d898,
            0x011f_9540u32,
        );

        let attenuation = new_pixel_data(e, 0x80, 0x80, 0x011a_a2e8u32);
        attenuation_pixels(e, attenuation);
        e.mem.set_u32(prefs, 2);
        e.mem.set_u32(prefs.wrapping_add(8), 0);
        e.mem.set_u32(prefs.wrapping_add(4), 0);
        mark_pixels_changed(e, attenuation, false);
        texture_from_pixels(
            e,
            attenuation,
            0x010a_d874,
            prefs,
            0x011f_9534u32,
        );
        let texture = e.global::<u32>(0x011f_9534u32);
        assign_global(e, 0x011f_9538u32, texture);

        for pixel_data in [
            attenuation,
            empty_noise_map,
            effect_map,
            hide_secret_map,
            gloss_map,
            held,
            error_map,
            cube,
        ] {
            release_ni_pointer(e, pixel_data);
        }
    });
}

// Typed from 00b57420
pub fn initialize(e: &mut Engine) {
    let tls = e.tls();
    let saved_context = e.mem.u32(tls.wrapping_add(TLS_CONTEXT));
    e.mem.set_u32(tls.wrapping_add(TLS_CONTEXT), 5);

    if e.global::<u8>(SET_UP_DONE) == 0 {
        let memory = allocate(e, 0xb0);
        let object = if memory != 0 {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_dd80,
                crate::shader::texture_lists::construct(e, crate::word_as(memory))
            )
            .addr()
        } else {
            0
        };
        e.set_global(0x011f_91a8u32, object);

        let memory = allocate(e, 0x1c);
        let object = if memory != 0 {
            let value = typed_call!(FAMILY, 0x00b7_faf0, crate::shader::package::index(e));
            typed_call!(
                FAMILY,
                0x00b7_ff40,
                crate::shader::package::construct(e, crate::word_as(memory), crate::word_as(value))
            )
            .addr()
        } else {
            0
        };
        e.set_global(0x011f_9498u32, object);
        let first = e.mem.u32(object);
        typed_call!(
            FAMILY,
            0x00b7_fe40,
            crate::shader::package::load(e, crate::word_as(object), crate::word_as(first))
        );
        let object = e.global::<u32>(0x011f_9498u32);
        if e.mem.u32(object.wrapping_add(4)) == 0 {
            release_object(e, object);
        }

        typed_call!(
            FAMILY,
            0x00b5_5bb0,
            crate::shader::manager::create_textures(e)
        );
        let half = x87_quiet_bits(e.global::<u32>(0x0101_6248u32));
        e.set_global(FLOATS, half);
        e.set_global(FLOATS + 4, half);
        e.set_global(FLOATS + 8, half);
        e.set_global(FLOATS + 0xc, 1.0f32.to_bits());

        if e.global::<u32>(0x011f_9508u32) != 0 {
            for shader in 1u32..0x23 {
                typed_call!(
                    FAMILY,
                    0x00b5_5560,
                    crate::shader::manager::get_shader(e, crate::word_as(shader))
                );
            }
            let memory = allocate(e, 0x31c);
            let object = if memory != 0 {
                engine_core::typed_call!(
                    crate::shader::FAMILY,
                    0x00b9_7a80,
                    crate::shader::image_setup::construct(e, crate::word_as(memory))
                )
                .addr()
            } else {
                0
            };
            e.set_global(0x011f_91acu32, object);
            let object = e.global::<u32>(0x011f_9498u32);
            if object != 0 {
                release_object(e, object);
            }
        }

        typed_call!(
            FAMILY,
            0x00b4_f1a0,
            crate::shader::manager::register_streamables(e)
        );
        let word = e.global::<u32>(0x011f_9508u32);
        let object = e.global::<u32>(0x011f_91a8u32);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_e450,
            crate::shader::texture_lists::warm_up(e, crate::word_as(object), crate::word_as(word))
        );

        let holder = allocate(e, 4);
        let holder = if holder != 0 {
            let text = e.call(0x00a5_b690, &args![HOLDER_NAME]).u32();
            e.mem.set_u32(holder, text);
            holder
        } else {
            0
        };
        e.set_global(HOLDER, holder);
        e.set_global(SET_UP_DONE, 1u8);
    }

    for word in CLEARED_WORDS {
        e.set_global(word, 0u32);
    }
    for (word, code) in FUNCTION_WORDS {
        e.set_global(word, code);
    }
    e.set_global(0x011f_fe2cu32, 0u32);
    e.set_global(0x011f_fe30u32, 0u32);

    typed_call!(
        FAMILY,
        0x00ba_3720,
        crate::shader::render_workers::create_threads(e, Ptr::new(0x0120_0088))
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b9_7c10,
        crate::shader::image_setup::initialize(e)
    );
    let copied = e.global::<u32>(0x011f_94f0u32);
    let count = e.global::<u32>(ACCUMULATOR_COUNT);
    e.set_global(GLOBAL, copied);

    let size = count.saturating_mul(4).saturating_add(4);
    let memory = allocate(e, size);
    let array = if memory != 0 {
        e.mem.set_u32(memory, count);
        let elements = memory.wrapping_add(4);
        e.call(
            0x00ec_782f,
            &args![elements, 4u32, count, 0x00b5_4620u32, 0x0045_cec0u32],
        );
        elements
    } else {
        0
    };
    e.set_global(ACCUMULATOR_ARRAY, array);

    let mut index = 0u32;
    if e.global::<u32>(ACCUMULATOR_COUNT) != 0 {
        loop {
            let memory = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x280)
            );
            let accumulator = if memory != 0 {
                engine_core::typed_call!(
                    crate::shader::FAMILY,
                    0x00b6_60d0,
                    crate::shader::accumulator_passes::construct(
                        e,
                        crate::word_as(memory),
                        0x63,
                        1,
                        0x2f7
                    )
                )
                .addr()
            } else {
                0
            };
            let array = e.global::<u32>(ACCUMULATOR_ARRAY);
            let slot = array.wrapping_add(index.wrapping_mul(4));
            let old = e.mem.u32(slot);
            if old != accumulator {
                if old != 0 {
                    let left = e
                        .call(IMPORT_INTERLOCKED_DECREMENT, &args![old.wrapping_add(4)])
                        .u32();
                    if left == 0 {
                        e.vcall(old, 4, &args![]);
                    }
                }
                e.mem.set_u32(slot, accumulator);
                if accumulator != 0 {
                    e.call(
                        IMPORT_INTERLOCKED_INCREMENT,
                        &args![accumulator.wrapping_add(4)],
                    );
                }
            }
            index = index.wrapping_add(1);
            if index >= e.global::<u32>(ACCUMULATOR_COUNT) {
                break;
            }
        }
    }
    e.mem.set_u32(tls.wrapping_add(TLS_CONTEXT), saved_context);
    e.set_global(0x011f_9168u32, 0u32);
}

// Typed from 00b578a0
pub fn restore_device(e: &mut Engine) {
    if e.global::<u8>(SET_UP_DONE) == 0 {
        typed_call!(FAMILY, 0x00b5_7420, initialize(e));
        return;
    }
    typed_call!(FAMILY, 0x00b4_f9a0, notify_shaders(e));
    typed_call!(
        FAMILY,
        0x00ba_50d0,
        crate::shader::effect_passes::release_global(e)
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bc_0940,
        crate::shader::bolt_effect::clear_global(e)
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bc_4610,
        crate::shader::beam::clear_global(e)
    );
    let object = e.global::<u32>(0x011f_91acu32);
    if object != 0 {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b9_7690,
            crate::shader::image_manager::destroy(e, crate::word_as(object))
        );
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, object]);
        e.set_global(0x011f_91acu32, 0u32);
    }
    let object = e.global::<u32>(0x011f_91a8u32);
    if object != 0 {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_f0b0,
            crate::shader::texture_lists::destroy(e, crate::word_as(object))
        );
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, object]);
        e.set_global(0x011f_91a8u32, 0u32);
    }
    e.set_global(0x011f_91e0u32, 0u32);
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0xb0u32])
        .u32();
    let object = if block != 0 {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_dd80,
            crate::shader::texture_lists::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.set_global(0x011f_91a8u32, object);
    if e.global::<u32>(0x011f_9508u32) != 0 {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x31cu32])
            .u32();
        let object = if block != 0 {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b9_7a80,
                crate::shader::image_setup::construct(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        e.set_global(0x011f_91acu32, object);
    }
    let source = e.global::<u32>(0x011f_9508u32);
    let object = e.global::<u32>(0x011f_91a8u32);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_e450,
        crate::shader::texture_lists::warm_up(e, crate::word_as(object), crate::word_as(source))
    );
}

// Typed from 00b579e0
pub fn prepare_geometry(e: &mut Engine, geometry: u32, _unused_2: u32, force: u8, skip: u8) {
    let mut skip = skip;
    let found = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(geometry),
            crate::word_as(3u32)
        )
    );
    let mut property = if found != 0 && e.mem.u32(found + 0x1c).wrapping_add(1) != 0 {
        found
    } else {
        0
    };
    if property == 0 {
        let name = e.mem.u32(geometry + 8);
        e.with_stack(0x3e8, |e, buffer| {
            typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![buffer, 0x3e8u32, NO_SHADER_PROPERTY, name]); words buffer, 0x3e8u32, NO_SHADER_PROPERTY, name);
        });
        return;
    }
    let replacement = e.vcall(property, 0xb0, &args![geometry, 0u32, 1u32]).u32();
    if replacement != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b230,
            crate::nimain::av_object::remove_property_discard(
                e,
                crate::word_as(geometry),
                crate::word_as(3u32)
            )
        );
        property = replacement;
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9410,
            crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
                e,
                crate::word_as(geometry),
                crate::word_as(replacement)
            )
        );
        if e.vcall(replacement, 0x8c, &args![]).i32() <= 7 {
            let slot = e.vcall(replacement, 0x8c, &args![]).u32();
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(
                        geometry
                            .wrapping_add(slot.wrapping_mul(4))
                            .wrapping_add(0x9c)
                    ),
                    crate::word_as(replacement)
                )
            );
        }
    }
    let shader_number = e.mem.u32(property + 0x58);
    if shader_number == 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b230,
            crate::nimain::av_object::remove_property_discard(
                e,
                crate::word_as(geometry),
                crate::word_as(3u32)
            )
        );
        return;
    }
    let shader = typed_call!(FAMILY, 0x00b5_5560, get_shader(e, shader_number)).addr();
    e.mem.set_u32(geometry + 0xc0, shader);
    e.vcall(shader, 0x50, &args![geometry]);
    let first_class = e.vcall(shader, 8, &args![]).u32() == 0x0120_21b8u32;
    let second_class = e.vcall(shader, 8, &args![]).u32() == SHADER_RTTI;
    let flag = if second_class || first_class {
        1
    } else {
        u8::from(e.vcall(geometry, 0x30, &args![]).u32() != 0)
    };
    skip |= flag;
    let third_class = e.vcall(shader, 8, &args![]).u32() == 0x0120_2040u32;
    let properties = e.mem.u32(geometry + 0xb8);
    let low = e.mem.u8(properties + 0x38) | 0x33;
    let forced = if force != 0 || third_class { 8 } else { 0 };
    let class_bit = if third_class { 4 } else { 0 };
    e.mem.set_u8(properties + 0x38, class_bit | forced | low);
    if skip != 0 {
        return;
    }
    let renderer = e.global::<u32>(RENDERER_OBJECT);
    let renderer_vtable = e.mem.u32(renderer);
    let state = e.vcall(shader, 0x118, &args![geometry, property]).u32();
    let target = e.mem.u32(renderer_vtable + 0xec);
    e.call(target, &args![renderer, geometry, 0x12u32, 4u32, state]);
}

// Typed from 00b57bd0
pub fn prepare_object_recurse(e: &mut Engine, object: u32, object_type: u32, force: u8, skip: u8) {
    if e.vcall(object, 0xc, &args![]).u32() == 0 && e.vcall(object, 0x18, &args![]).u32() == 0 {
        return;
    }
    if e.vcall(object, 0x18, &args![]).u32() != 0 {
        typed_call!(
            FAMILY,
            0x00b5_79e0,
            prepare_geometry(e, object, object_type, force, skip)
        );
        return;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(object + 0xa6)) {
        let children = e.mem.u32(object + 0xa0);
        let child = e.mem.u32(children + 4 * index);
        if child != 0 {
            typed_call!(
                FAMILY,
                0x00b5_7bd0,
                prepare_object_recurse(e, child, object_type, force, skip)
            );
        }
        index += 1;
    }
}

// Typed from 00b57c60
pub fn clone_material_recurse(e: &mut Engine, object: u32) {
    if object == 0 {
        return;
    }
    let property = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(object), crate::word_as(2u32))
    );
    if property != 0 {
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![property + 4]);
        engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0065_4640,
            crate::facegen::unplaced_a_009::replace_property_holder(
                e,
                crate::word_as(object),
                crate::word_as(property)
            )
        );
        e.with_stack(0x10, |e, scope| {
            let scope = scope.addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_d0c0,
                crate::cell_refs::methods::bipedanim_initialize(e, crate::word_as(scope), 0x101)
            );
            let attached = if e.mem.u32(property + 0xc) != 0 {
                property
            } else {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_13e0,
                    crate::crt::ni_file::allocate(e, 0x4c)
                );
                let copy = if block != 0 {
                    typed_call!(
                        crate::nimain::FAMILY,
                        0x00a7_5650,
                        crate::nimain::material_property::construct(e, crate::word_as(block))
                    )
                    .addr()
                } else {
                    0
                };
                for offset in [0x1c, 0x20] {
                    let word = e.mem.u32(property + offset);
                    e.mem.set_u32(copy + offset, word);
                }
                let word = e.mem.u32(property + 0x24);
                let revision = e.mem.u32(copy + 0x44).wrapping_add(1);
                e.mem.set_u32(copy + 0x44, revision);
                e.mem.set_u32(copy + 0x24, word);
                let emissive = if e.mem.u32(property + 0x34) != 0 {
                    e.mem.u32(property + 0x34)
                } else {
                    property + 0x28
                };
                for word in 0..3 {
                    let value = e.mem.u32(emissive + 4 * word);
                    e.mem.set_u32(copy + 0x28 + 4 * word, value);
                }
                let mut revision = revision.wrapping_add(1);
                e.mem.set_u32(copy + 0x44, revision);
                for offset in [0x40, 0x38, 0x3c] {
                    let value = x87_quiet_bits(e.mem.u32(property + offset));
                    revision = revision.wrapping_add(1);
                    e.mem.set_u32(copy + 0x44, revision);
                    e.mem.set_u32(copy + offset, value);
                }
                copy
            };
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_9410,
                crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
                    e,
                    crate::word_as(object),
                    crate::word_as(attached)
                )
            );
            for offset in [0, 4] {
                let held = e.mem.u32(scope + offset);
                if held != 0 {
                    e.vcall(held, 0, &args![1u32]);
                }
            }
        });
    }
    let node = e.vcall(object, 0xc, &args![]).u32();
    if node != 0 {
        let count = u32::from(e.mem.u16(node + 0xa6));
        for index in 0..count {
            let children = e.mem.u32(node + 0xa0);
            let child = e.mem.u32(children + 4 * index);
            if child != 0 {
                typed_call!(FAMILY, 0x00b5_7c60, clone_material_recurse(e, child));
            }
        }
    }
    if property != 0 {
        release_ni_pointer(e, property);
    }
}

// Typed from 00b57e30
pub fn prepare_object(e: &mut Engine, object: u32, force: u8, skip: u8) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(object))
    );
    let kind = object_type(e, object);
    typed_call!(
        FAMILY,
        0x00b5_7bd0,
        prepare_object_recurse(e, object, kind, force, skip)
    );
}
