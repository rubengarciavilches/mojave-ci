//! Script commands for inventory, scene inspection, actor state and numeric queries.

use super::commands::{
    cast_to_actor, console_print, echo_enabled, on_off, parse, player, ScriptArgs,
};
use super::run::{list_is_empty, list_item as node_item};
use crate::native::to_float;
use engine_core::args;
use engine_core::prelude::*;
use engine_core::x87::x87_step;
struct LocalMapFrame {
    node: u32,

    use_seen_values: bool,

    player: u32,

    position: u32,

    grid: i32,

    extent: i32,

    scale: f32,
}
const ACTIVATE_DEPTH_LIMIT: u32 = 5;
const ACTOR_AI_FLAG: u32 = 0xbc;
const ACTOR_SET_REFRACTION_SLOT: u32 = 0x384;
const ADD_ITEM_FLOAT: u32 = 0x0102_31e0;
const ALL_AI_FLAG: u32 = 0x011f_1220;
const BLOCK_LIMIT: u32 = 0x28;
const BS_FILE_OPEN: u32 = 0x00af_f300;
const BS_FILE_SIZE: u32 = 0x160;
const CATEGORY_ACTOR: u32 = 0x0103_95c8;
const CATEGORY_EFFECTS: u32 = 0x0103_9590;
const CATEGORY_LOD: u32 = 0x0103_9578;
const CATEGORY_MENUS: u32 = 0x0103_95ac;
const CATEGORY_MISCREF: u32 = 0x0103_9568;
const CATEGORY_SKY: u32 = 0x0103_9584;
const CATEGORY_SYSTEM: u32 = 0x0103_962c;
const CATEGORY_WATER: u32 = 0x0102_3014;
const CONSOLE_PRINT: u32 = 0x0070_3c00;
const CUSTOM_INI_NAME: u32 = 0x011a_2ff4;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DEBUG_OBJECT_SECONDS: u32 = 0x0101_8f5c;
const DEFAULT_ARCHIVE_PROFILE: u32 = 0x0103_9790;
const DEFAULT_MEM_STATS: u32 = 0x0103_96b0;
const DEFAULT_PERCENT: u32 = 0x0101_6410;
const DEFAULT_TEXTURE_USE_MAP: u32 = 0x0103_9728;
const DEFAULT_TILE_COLOUR: u32 = 0x011a_9be0;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const DEPTH_BIAS_FLAG: u32 = 0x011a_d80f;
const DETECTION_STATS_FLAG: u32 = 0x011f_1222;
const DETECTION_STATS_VALUE: u32 = 0x011f_1224;
const DOUBLE_4096: u32 = 0x0101_7a10;
const DOUBLE_DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const DOUBLE_FOUR: u32 = 0x0101_db80;
const DOUBLE_MEGABYTE: u32 = 0x0101_ece0;
const DOUBLE_MINUS_ONE: u32 = 0x0101_a6b0;
const DOUBLE_TEN: u32 = 0x0102_0758;
const DOUBLE_TWO: u32 = 0x0101_1590;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const EULER_NUMBER: u32 = 0x0103_d018;
const EXPRESSION_NAME: u32 = 0x005d_d830;
const EXTENSION_TXT: u32 = 0x0103_9788;
const DEFAULT_INTERFACE_DURATION: u32 = 0x0101_3d84;
const FLOAT_HALF: u32 = 0x0101_6248;
const DEFAULT_INTERFACE_FREQUENCY: u32 = 0x0101_81bc;
const DEFAULT_MARKER_SIZE: u32 = 0x0101_b268;
const DEFAULT_INTERFACE_AMPLITUDE: u32 = 0x0101_e2bc;
const DEFAULT_INTERFACE_SECONDS: u32 = 0x0101_e580;
const FACE_GEN_COORD_VALUE: u32 = 0x011d_59f0;
const FALLOFF_BASE_COLOUR: u32 = 0x011a_9be0;
const FALLOFF_MAX_ANGLE: u32 = 0x0102_49d8;
const FALLOUT_INI_NAME: u32 = 0x011a_2ff0;
const FALLOUT_PREFS_INI_NAME: u32 = 0x011a_2ff8;
const DEBUG_MARKER_ENABLED: u32 = 0x011c_ae47;
const FLAG_SET_BY_LOOP: u32 = 0x0010_0000;
const FLOAT_HALF_PI: u32 = 0x0103_9f00;
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
const CONTAINER_SET_HEALTH: u32 = 0x0048_2090;
const PLAYER_SET_MODE: u32 = 0x0096_1e30;
const FORMAT_BYTES: u32 = 0x0103_96d8;
const FORMAT_IS_CODE_REDEEMED: u32 = 0x0103_d0e0;
const FORMAT_ITEM: u32 = 0x0103_d07c;
const FORMAT_ITEM_COUNT_MESSAGE: u32 = 0x0101_c178;
const FORMAT_ITEM_MESSAGE: u32 = 0x0101_2058;
const FORMAT_KB: u32 = 0x0103_96e4;
const FORMAT_MB: u32 = 0x0103_96ec;
const FORMAT_MEM_STATS: u32 = 0x0103_96a0;
const FORMAT_MODEL_DUMP: u32 = 0x0103_9690;
const FORMAT_NAME_LAST: u32 = 0x0103_d0cc;
const FORMAT_NAME_MORE: u32 = 0x0103_d0c0;
const FORMAT_RENDERED_TEXTURE: u32 = 0x0103_964c;
const FORMAT_STAGE: u32 = 0x0103_d08c;
const FORMAT_TEXTURE_DUMP: u32 = 0x0103_967c;
const FORMAT_TEXTURE_LINE: u32 = 0x0103_952c;
const GET_INVENTORY_CHANGES: u32 = 0x004b_f220;
const MAIN_SINGLETON: u32 = 0x011d_ea0c;
const TES_SINGLETON: u32 = 0x011d_ea10;
const INTERFACE_FLOAT_SETTING: u32 = 0x011e_090c;
const PERSISTENT_REFERENCE_MAP: u32 = 0x011c_54c0;
const HUNDRED: u32 = 0x0101_7a40;
const ICON_VAULT_BOY: u32 = 0x0102_08e0;
const KEYWORD_COORD: u32 = 0x0103_d0a4;
const KEYWORD_EXPRESSION: u32 = 0x0103_d0d4;
const KEYWORD_MODIFIER: u32 = 0x0103_d0ac;
const KEYWORD_PHONEME: u32 = 0x0103_d0b8;
const KEYWORD_RESET: u32 = 0x0103_d09c;
const LOCAL_MAP_QUADS_PER_SIDE: i32 = 0x10;
const LOCAL_MAP_QUAD_COUNT: i32 = LOCAL_MAP_QUADS_PER_SIDE * LOCAL_MAP_QUADS_PER_SIDE;
const LOCAL_MAP_QUAD_SIZE: i32 = LOCAL_MAP_TILE_SIZE / LOCAL_MAP_QUADS_PER_SIDE;
const LOCAL_MAP_TILE_SIZE: i32 = 0x40;
const LOCAL_MAP_VERTEX_COUNT: u32 =
    (LOCAL_MAP_VERTICES_PER_SIDE * LOCAL_MAP_VERTICES_PER_SIDE) as u32;
const LOCAL_MAP_VERTICES_PER_SIDE: i32 = 0x11;
const LOD_LAND_OBJECT: u32 = 0x004e_a9a0;
const LOD_OBJECTS_OBJECT: u32 = 0x004e_a9c0;
const LOD_TREES_OBJECT: u32 = 0x004e_a9e0;
const LOD_WATER_OBJECT: u32 = 0x0043_b230;
const LOG_STUB: u32 = 0x005b_5e40;
const MARKER_BOTTOM: u32 = 0x0102_295c;
const MARKER_RIGHT_X: u32 = 0x0101_6248;
const MARKER_TOP_Y: u32 = 0x0101_6088;
const IDENTITY_MATRIX: u32 = 0x011a_9448;
const MESSAGE_PART_A: u32 = 0x011d_3db4;
const MESSAGE_PART_B: u32 = 0x011d_3114;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MODIFIER_NAME: u32 = 0x005d_d840;
const MSG_ADD_ITEM_FAILED: u32 = 0x0103_9358;
const MSG_ALL_AI_PROCESSING_IS: u32 = 0x0103_9f70;
const MSG_ARCHIVE_PROFILE_DISABLED: u32 = 0x0103_973c;
const MSG_ARCHIVE_PROFILE_OUTPUT: u32 = 0x0103_9760;
const MSG_CHECKING_DLC: u32 = 0x0103_d290;
const MSG_COLLISION: u32 = 0x0103_9ad0;
const MSG_DEPTH_BIAS: u32 = 0x0103_d01c;
const MSG_DETECTION_STATS: u32 = 0x0103_9b1c;
const MSG_DLC_COUNT: u32 = 0x0103_d250;
const MSG_EXAMINING_DLC: u32 = 0x0103_d274;
const MSG_IMAGE_SPACE_ACTIVE: u32 = 0x0103_d174;
const MSG_IMAGE_SPACE_NOT_ACTIVE: u32 = 0x0103_d158;
const MSG_INI_REFRESHED: u32 = 0x0103_98f0;
const MSG_IS_ACTION_REF: u32 = 0x0103_9394;
const MSG_LOADED_AREA_MEGABYTES: u32 = 0x0103_994c;
const MSG_LOD_INVALID_PARAMETER: u32 = 0x0103_9e38;
const MSG_MAP_MARKERS: u32 = 0x0103_97ac;
const MSG_MAP_WRITE_FAILED: u32 = 0x0103_96f4;
const MSG_MAP_WRITTEN: u32 = 0x0103_970c;
const MSG_NO_HUMAN_GORE: u32 = 0x0103_d350;
const MSG_NO_REFERENCE: u32 = 0x0103_9b98;
const MSG_PERSISTENT_REF_COUNT: u32 = 0x0103_d36c;
const MSG_PLAYER_ACTIVATE: u32 = 0x0103_93b0;
const MSG_PROCESSING_IS: u32 = 0x0103_9f58;
const MSG_REFRACTION_FIRE_SET: u32 = 0x0103_9b64;
const MSG_REFRACTION_SET: u32 = 0x0103_9b40;
const MSG_REF_COLLISION: u32 = 0x0103_9ae0;
const MSG_SET_GLOBAL_RADIAL_BLUR_USAGE: u32 = 0x0103_9f04;
const MSG_SET_MINIMAL_USE: u32 = 0x0103_d03c;
const MSG_TOGGLING_ALL_LOD: u32 = 0x0103_9ee8;
const MSG_TOGGLING_LAND: u32 = 0x0103_9ec0;
const MSG_TOGGLING_OBJECTS: u32 = 0x0103_9e80;
const MSG_TOGGLING_TREES: u32 = 0x0103_9ea8;
const MSG_TOGGLING_WATER: u32 = 0x0103_9ed8;
const MSG_VIEWER_NEEDS_REFERENCE: u32 = 0x0103_9dd0;
const MSG_VIEWER_NODE_WITHOUT_CHILDREN: u32 = 0x0103_9e08;
const NI_ALLOC_SHORTS: u32 = 0x00aa_1070;
const NI_COLOR_A_CONSTRUCT: u32 = 0x0041_4430;
const NI_COLOR_A_ZERO_CONSTRUCT: u32 = 0x004a_7800;
const NI_MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const NI_POINTER_CONSTRUCT: u32 = 0x0066_94e0;
const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
const NODE_ATTACH_CHILD_SLOT: u32 = 0xdc;
const OBJECT_MARK_SETTING: u32 = 0x011d_e29c;
const OBJECT_COLLECT_STRINGS_SLOT: u32 = 0x60;
const OBJECT_IS_NODE_SLOT: u32 = 0xc;
const SCRIPT_MARK_OBJECT: u32 = 0x011d_96c0;
const ONE_DOUBLE: u32 = 0x0101_2070;
const PATH_ARMOR: u32 = 0x0103_9624;
const PATH_CHARACTERS: u32 = 0x0103_9608;
const PATH_CREATURES: u32 = 0x0103_9618;
const PATH_DECALS: u32 = 0x0103_95e0;
const PATH_EFFECTS: u32 = 0x0103_95a0;
const PATH_FONTS: u32 = 0x0103_95c0;
const PATH_GORE: u32 = 0x0103_9598;
const PATH_INTERFACE: u32 = 0x0103_95b4;
const PATH_LOD: u32 = 0x0103_957c;
const PATH_PIPBOY: u32 = 0x0103_95f8;
const PATH_PROJECTILES: u32 = 0x0103_95d0;
const PATH_SKY: u32 = 0x0103_9588;
const PATH_WATER: u32 = 0x0103_9570;
const PATH_WEAPONS: u32 = 0x0103_95ec;
const PERSISTENT_BIT: u32 = 0x400;
const PHONEME_NAME: u32 = 0x005d_d850;
const PICKUP_VOLUME: u32 = 0x0101_62c0;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_GET_PERSON_OBJECT: u32 = 0x0095_0bb0;
const PLAYER_LAST_EXT_DOOR: u32 = 0x604;
const PLAYER_POSITION_SLOT: u32 = 0x1f4;
const OBJECT_MARK_TARGET: u32 = 0x011d_e134;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const QUARTER: u32 = 0x0102_90b0;
const QUERY_PLAYER: u32 = 0x011d_ea3c;
const QUERY_SPRINTF_S: u32 = 0x0040_6d00;
const QUERY_TEXT_OFF: u32 = 0x0103_d034;
const QUERY_TEXT_ON: u32 = 0x0103_d038;
const RADIAL_BLUR_INSTANCE: u32 = 0x011c_ae48;
const RADIANS_TO_DEGREES: u32 = 0x0102_f248;
const REFERENCE_LIST_OWNER: u32 = 0x011e_0e80;
const REFR_GET_TARGET_SLOT: u32 = 0x1d0;
const RTTI_ACTOR: u32 = 0x0118_46d4;
const RTTI_BGS_TALKING_ACTIVATOR: u32 = 0x0118_9e04;
const RTTI_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const SCENE_GRAPH_CALLBACK: u32 = 0x004d_78c0;
const SEEN_DATA_DRAW_SLOT: u32 = 0x4;
const SETTING_GRIDS_TO_LOAD: u32 = 0x011c_63cc;
const SETTING_H_FILE: u32 = 0x0101_608c;
const SETTING_INT_VALUE_ADDRESS: u32 = 0x0043_d4d0;
const SETTING_LOD_DISTANCE_FAR: u32 = 0x011d_877c;
const SETTING_LOD_DISTANCE_NEAR: u32 = 0x011d_8724;
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const SKY_DEFAULT_WEATHER: u32 = 0x18;
const SKY_OVERRIDE_WEATHER: u32 = 0x1c;
const SPRINTF_S: u32 = 0x0040_6d00;
const START_VECTOR: u32 = 0x011f_426c;
const STRICMP: u32 = 0x0040_4dc0;
const TES_GET_GRID_CELL_SLOT: u32 = 0x0045_7050;
const TEXTURE_CLASS: u32 = 0x011f_444c;
const TEXTURE_SLOTS: u32 = 0x800;
const TEXT_ALL: u32 = 0x0103_9efc;
const TEXT_BUILDINGS: u32 = 0x0103_9e94;
const TEXT_CLOSE_PAREN: u32 = 0x0103_d078;
const TEXT_CUSTOM_INI: u32 = 0x0103_9c8c;
const TEXT_H: u32 = 0x0103_9560;
const TEXT_HIDDEN: u32 = 0x0103_97c0;
const TEXT_KEY_DEBUG_TEXT: u32 = 0x0103_9c80;
const TEXT_L: u32 = 0x0103_9564;
const TEXT_LAND: u32 = 0x0103_9ed0;
const TEXT_NO: u32 = 0x0103_abc4;
const TEXT_OBJECTS: u32 = 0x0103_9ea0;
const TEXT_OPEN_PAREN: u32 = 0x0103_d088;
const TEXT_RENDERED_TEXTURE_NONE: u32 = 0x0103_9634;
const TEXT_SECTION_DISPLAY: u32 = 0x0103_9c78;
const TEXT_SEPARATOR: u32 = 0x0101_2630;
const TEXT_SHOWN: u32 = 0x0103_97c8;
const TEXT_TEXTURES_IN_USE: u32 = 0x0103_96c4;
const TEXT_TREES: u32 = 0x0103_9eb8;
const TEXT_UNNAMED_SOURCE_TEXTURE: u32 = 0x0103_9664;
const TEXT_WATER: u32 = 0x0102_36fc;
const TEXT_YES: u32 = 0x0103_abc8;
const TITLE_INTERFACE: u32 = 0x0103_9d2c;
const TITLE_INTERFACE_3D_OBJECT: u32 = 0x0103_9d04;
const TITLE_MENU_OBJECT_3D: u32 = 0x0103_9ce0;
const TITLE_MENU_PLAYER_3D: u32 = 0x0103_9cbc;
const TITLE_PLAYER_FIRST_PERSON: u32 = 0x0103_9d80;
const TITLE_PLAYER_INVENTORY_MENU: u32 = 0x0103_9d68;
const TITLE_PLAYER_THIRD_PERSON: u32 = 0x0103_9d94;
const TITLE_RENDERED_MENU_3D: u32 = 0x0103_9da8;
const TITLE_SPLATTER_SCENE: u32 = 0x0103_9c98;
const TITLE_WORLD: u32 = 0x0103_9d4c;
const TLS_ACTIVATE_DEPTH: u32 = 0x28c;
const TLS_ECHO: u32 = 0x268;
const TRIVIAL_CONSTRUCT: u32 = 0x0068_15c0;
const COLLISION_OBJECT_TYPE: u32 = 0x0120_43f8;
const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const VSLOT_ANIMATION: u32 = 0x1e4;
const VSLOT_BASE_DATA: u32 = 0x1e8;
const VSLOT_ENTRY_94: u32 = 0x94;
const VSLOT_FACE_GEN_TARGET: u32 = 0x1b8;
const VSLOT_FLAG_218: u32 = 0x218;
const VSLOT_FLAG_F0: u32 = 0xf0;
const VSLOT_FLAG_FC: u32 = 0xfc;
const VSLOT_GET_PHONEME: u32 = 0xa4;
const VSLOT_IS_ACTOR: u32 = 0x100;
const VSLOT_NAME: u32 = 0x130;
const VSLOT_NODE: u32 = 0x1d0;
const VSLOT_NODE_DATA: u32 = 0xc;
const VSLOT_NODE_E8: u32 = 0xe8;
const VSLOT_OBJECT_1AC: u32 = 0x1ac;
const VSLOT_OBJECT_1B0: u32 = 0x1b0;
const VSLOT_PROCESS_148: u32 = 0x148;
const VSLOT_PROCESS_58: u32 = 0x58;
const VSLOT_PROCESS_794: u32 = 0x794;
const VSLOT_PROCESS_79C: u32 = 0x79c;
const VSLOT_PROCESS_7A4: u32 = 0x7a4;
const VSLOT_REFERENCE_1A4: u32 = 0x1a4;
const VSLOT_REFERENCE_224: u32 = 0x224;
const VSLOT_REFERENCE_318: u32 = 0x318;
const VSLOT_REFERENCE_320: u32 = 0x320;
const VSLOT_RESET: u32 = 0xb4;
const VSLOT_SETTING_1C: u32 = 0x1c;
const VSLOT_SETTING_24: u32 = 0x24;
const VSLOT_SET_EXPRESSION: u32 = 0x114;
const VSLOT_SET_MODIFIERS: u32 = 0xf0;
const VSLOT_SET_PHONEMES: u32 = 0xec;
const WORLD_SPACE_GET_TERRAIN_MANAGER: u32 = 0x0058_6170;
const WRITE_PRIVATE_PROFILE_STRING: u32 = 0x00fd_f0bc;

fn add_interface_scenes(e: &mut Engine, window: u32, menu_title: u32) {
    let object = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_ac60,
        crate::scripts::operations::ni_pointer_read_global_slot_interface_scene(e)
    );
    scene_graph_add(e, window, object, TITLE_INTERFACE);
    let object = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_ac70,
        crate::scripts::operations::ni_pointer_read_global_slot_interface_3d_scene(e)
    );
    scene_graph_add(e, window, object, TITLE_INTERFACE_3D_OBJECT);
    if engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 1u32)
    ) != 0
    {
        let object = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, 1u32)
        );
        scene_graph_add(e, window, object, menu_title);
    }
}

fn add_splatter_scene(e: &mut Engine, window: u32) {
    if engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_ac20,
        crate::scripts::operations::ni_pointer_read_global(e)
    ) {
        let object = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005b_ac50,
            crate::scripts::operations::ni_pointer_read_global_slot_splatter_scene(e)
        );
        scene_graph_add(e, window, object, TITLE_SPLATTER_SCENE);
    }
}

fn attach_face_gen_object(e: &mut Engine, query_reference: u32, on: bool) {
    let query_object = e
        .vcall(query_reference, VSLOT_OBJECT_1B0, &args![0u32])
        .u32();
    e.mem.set_u32(query_object + 0xe8, query_reference);
    e.mem.set_u8(query_object + 0xec, on as u8);
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_d520, crate::scripts::fields::tesscriptfunctions_write_u8_at_d4(e, crate::word_as(Ptr::<()>::new(query_object)), crate::word_as(on as u8)); words Ptr::<()>::new(query_object), on as u8);
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_d540, crate::scripts::fields::tesscriptfunctions_write_u8_at_e3(e, crate::word_as(Ptr::<()>::new(query_object)), crate::word_as(on as u8)); words Ptr::<()>::new(query_object), on as u8);
}

fn clamp_to_unit(e: &mut Engine, mut value: f32) -> f32 {
    if (value as f64) < e.global::<f64>(MINUS_ONE_DOUBLE) {
        value = e.global::<f32>(MINUS_ONE_FLOAT);
    }
    if (value as f64) > e.global::<f64>(ONE_DOUBLE) {
        value = 1.0;
    }
    value
}

fn copy_matrix(e: &mut Engine, from: u32, to: u32) {
    let bytes = e.mem.bytes(from, 36);
    e.mem.write(to, &bytes);
}

fn store_point_words(e: &mut Engine, address: u32, words: &[u32; 3]) {
    for (i, word) in (0u32..).zip(words) {
        e.mem.set_u32(address + 4 * i, *word);
    }
}

pub(crate) fn float_from_int(value: i32) -> f32 {
    value as f32
}

pub(crate) fn float_to_int(e: &mut Engine, value: f32) -> i32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d90,
        crate::crt::game_wrappers::round_to_int(e, crate::word_as(value))
    )
}

fn for_each_player_entry(e: &mut Engine, target: u32, mut visit: impl FnMut(&mut Engine, u32)) {
    let player = e.global::<u32>(QUERY_PLAYER);
    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005a_6260,
        crate::forms::globals::player_list(e, crate::word_as(player))
    );
    while node != 0 {
        let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(cell) == 0 {
            break;
        }
        let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(cell);
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, target));
        if e.mem.u32(entry) == form_id {
            visit(e, node);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

pub(crate) fn form_type(e: &mut Engine, form: u32) -> u32 {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32()
}

pub(crate) fn grids_to_load(e: &mut Engine) -> u32 {
    let value = e
        .call(SETTING_INT_VALUE_ADDRESS, &args![SETTING_GRIDS_TO_LOAD])
        .u32();
    e.mem.u32(value)
}

fn limit_unit(e: &mut Engine, value: f32) -> f32 {
    let limited = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, crate::word_as(value), 1.0f32)
    );
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(limited), 0.0f32)
    )
}

pub(crate) fn list_append(e: &mut Engine, list: Ptr, element: u32) {
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), element);
        crate::forms::unplaced_a_005::prepend(e, list, cell);
    });
}

fn local_map_tile(e: &mut Engine, frame: &LocalMapFrame, index: i32) {
    let grid = frame.grid;
    let player = frame.player;
    let divisor = grids_to_load(e);
    let tile_x = index as u32 % divisor;
    let divisor = grids_to_load(e);
    let tile_y = index as u32 / divisor;

    let texture_slot = e.mem.alloc(4);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(texture_slot),
            engine_core::Ptr::new(0)
        )
    );

    let origin = e.mem.alloc(12);
    for i in 0..3 {
        let word = e.global::<u32>(START_VECTOR + 4 * i);
        e.mem.set_u32(origin + 4 * i, word);
    }
    let half_grid = grid >> 1;
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d10,
        crate::cell_refs::reference_streams::tes_object_refr_get_interior(
            e,
            crate::word_as(player)
        )
    ))
    .bool()
    {
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        );
        if cell != 0 {
            let adjusted = e.mem.alloc(12);
            for i in 0..3 {
                let word = e.mem.u32(frame.position + 4 * i);
                e.mem.set_u32(adjusted + 4 * i, word);
            }
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_5b10, crate::cell_refs::reference_queries::tes_object_cell_adjust_coord_for_north_rotation(e, crate::word_as(cell), crate::word_as(frame.position), crate::word_as(adjusted), crate::word_as(1u32)); words cell, frame.position, adjusted, 1u32);
            let adjusted_x = e.mem.f32(adjusted);
            let base_x = (float_to_int(e, adjusted_x).wrapping_sub(0x800)) >> 12;
            let adjusted_y = e.mem.f32(adjusted + 4);
            let base_y = (float_to_int(e, adjusted_y).wrapping_sub(0x800)) >> 12;
            e.mem.free(adjusted);
            let cell_x = base_x.wrapping_add(tile_x as i32).wrapping_sub(half_grid);
            let cell_y = base_y.wrapping_add(tile_y as i32).wrapping_sub(half_grid);
            let start = make_point(
                e,
                float_from_int(cell_x.wrapping_shl(12).wrapping_add(0x800)),
                float_from_int(cell_y.wrapping_shl(12).wrapping_add(0x800)),
                0.0,
            );
            store_point_words(e, origin, &start);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_6ef0,
                crate::cell_refs::reference_streams::tes_object_cell_get_int_seen_section(
                    e,
                    crate::word_as(cell),
                    crate::word_as(cell_x),
                    crate::word_as(cell_y),
                    crate::word_as(0u32)
                )
            ; words cell, cell_x, cell_y, 0u32);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_e750,
                crate::cell_refs::local_map::interior_local_map_texture(
                    e,
                    crate::word_as(cell),
                    crate::word_as(cell_x),
                    crate::word_as(cell_y),
                    crate::word_as(texture_slot)
                )
            );
        }
    } else {
        let world = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(player)
            )
        ))
        .u32();
        let position_x = e.mem.f32(frame.position);
        let base_x = float_to_int(e, position_x) >> 12;
        let position_y = e.mem.f32(frame.position + 4);
        let base_y = float_to_int(e, position_y) >> 12;
        let cell_x = base_x.wrapping_add(tile_x as i32).wrapping_sub(half_grid);
        let cell_y = base_y.wrapping_add(tile_y as i32).wrapping_sub(half_grid);
        let start = make_point(
            e,
            float_from_int(cell_x.wrapping_shl(12)),
            float_from_int(cell_y.wrapping_shl(12)),
            0.0,
        );
        store_point_words(e, origin, &start);
        let mut cell = 0;
        if world != 0 {
            cell = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_75a0,
                crate::cell_refs::world_terrain::get_cell_from_cell_coord(
                    e,
                    crate::word_as(world),
                    crate::word_as(cell_x),
                    crate::word_as(cell_y)
                )
            ))
            .u32();
        }
        if cell != 0 {
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0055_5bc0,
                crate::extra_data::more_setters::seen_data_at_28(e, crate::word_as(cell))
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_e640,
                crate::cell_refs::local_map::exterior_local_map_texture(
                    e,
                    crate::word_as(cell),
                    crate::word_as(texture_slot)
                )
            );
        }
    }

    let positions = new_element_array(e, LOCAL_MAP_VERTEX_COUNT, 12, TRIVIAL_CONSTRUCT);
    let normals = new_element_array(e, LOCAL_MAP_VERTEX_COUNT, 12, TRIVIAL_CONSTRUCT);
    let uvs = new_element_array(e, LOCAL_MAP_VERTEX_COUNT, 8, TRIVIAL_CONSTRUCT);
    let colours = new_element_array(e, LOCAL_MAP_VERTEX_COUNT, 0x10, NI_COLOR_A_ZERO_CONSTRUCT);
    let indices = e
        .call(
            NI_ALLOC_SHORTS,
            &args![((LOCAL_MAP_QUAD_COUNT << 1) * 3) << 1],
        )
        .u32();

    let half_tile =
        (x87_step(f64::from(LOCAL_MAP_TILE_SIZE)) / e.global::<f64>(DOUBLE_TWO)).value();
    let side = LOCAL_MAP_VERTICES_PER_SIDE;
    let mut vertex = 0u32;
    for row in 0..side {
        for column in 0..side {
            let x = (x87_step(f64::from(column * LOCAL_MAP_QUAD_SIZE)) - half_tile).single();
            let y = (x87_step(f64::from(row * LOCAL_MAP_QUAD_SIZE)) - half_tile).single();
            let point = make_point(e, x, y, 0.0);
            store_point_words(e, positions + 12 * vertex, &point);
            vertex += 1;
        }
    }
    let mut vertex = 0u32;
    for row in 0..side {
        for column in 0..side {
            let up = make_point(e, 0.0, 0.0, 1.0);
            store_point_words(e, normals + 12 * vertex, &up);
            let v = (x87_step(1.0) - x87_step(f64::from(row)) / f64::from(side)).single();
            let u = to_float(f64::from(column) / f64::from(side));
            let uv = e.with_stack(8, |e, block| {
                let result = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_2dc0,
                    crate::dispatch::math::point2_new(
                        e,
                        crate::word_as(block),
                        crate::word_as(u),
                        crate::word_as(v)
                    )
                )
                .addr();
                [e.mem.u32(result), e.mem.u32(result + 4)]
            });
            e.mem.set_u32(uvs + 8 * vertex, uv[0]);
            e.mem.set_u32(uvs + 8 * vertex + 4, uv[1]);
            if !frame.use_seen_values {
                for i in 0..4 {
                    let word = e.global::<u32>(DEFAULT_TILE_COLOUR + 4 * i);
                    e.mem.set_u32(colours + 16 * vertex + 4 * i, word);
                }
            } else {
                let sample_x = to_float(f64::from(column) * f64::from(frame.scale));
                let sample_y = to_float(f64::from(row) * f64::from(frame.scale));
                let seen = e.with_stack(12, |e, sample| {
                    typed_call!(
                        leaf::FAMILY,
                        0x0041_6870,
                        leaf::point3_new(e, sample, sample_x, sample_y, 0.0f32)
                    );
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x0063_c8a0,
                        crate::pathing::point::add_to(
                            e,
                            crate::word_as(sample),
                            crate::word_as(origin)
                        )
                    );
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_6870, crate::cell_refs::cell_state::tes_object_cell_get_seen_value(e, crate::word_as(sample)); registers sample).i32()
                });
                let value = float_from_int(seen);
                let shade = (x87_step(f64::from(value)) / e.global::<f64>(DOUBLE_FOUR)).single();
                let colour = e.with_stack(16, |e, block| {
                    let result = e
                        .call(
                            NI_COLOR_A_CONSTRUCT,
                            &args![block, shade, shade, shade, 0.0f32],
                        )
                        .u32();
                    [
                        e.mem.u32(result),
                        e.mem.u32(result + 4),
                        e.mem.u32(result + 8),
                        e.mem.u32(result + 12),
                    ]
                });
                for (i, word) in (0u32..).zip(colour) {
                    e.mem.set_u32(colours + 16 * vertex + 4 * i, word);
                }
            }
            vertex += 1;
        }
    }

    let mut at = 0u32;
    for row in 0..LOCAL_MAP_QUADS_PER_SIDE {
        for column in 0..LOCAL_MAP_QUADS_PER_SIDE {
            let below = (row + 1) * side;
            let this_row = row * side;
            let corners: [i32; 6] = if row % 2 == column % 2 {
                [
                    below + column + 1,
                    below + column,
                    this_row + column,
                    this_row + column,
                    this_row + column + 1,
                    below + column + 1,
                ]
            } else {
                [
                    below + column,
                    this_row + column,
                    this_row + column + 1,
                    this_row + column + 1,
                    below + column + 1,
                    below + column,
                ]
            };
            for corner in corners {
                e.mem
                    .set_u16(indices + 2 * at, u16::try_from(corner).unwrap());
                at += 1;
            }
        }
    }

    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4u32)
    );
    let shape = if block == 0 {
        0
    } else {
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_4410, crate::nimain::tri_shape::construct_from_arrays(e, crate::word_as(block), crate::word_as(LOCAL_MAP_VERTEX_COUNT & 0xffff), crate::word_as(positions), crate::word_as(normals), crate::word_as(colours), crate::word_as(uvs), crate::word_as(1u32), crate::word_as(0u32), crate::word_as((LOCAL_MAP_QUAD_COUNT << 1) as u32), crate::word_as(indices)); registers block, LOCAL_MAP_VERTEX_COUNT & 0xffff, positions, normals, colours, uvs, 1u32, 0u32, (LOCAL_MAP_QUAD_COUNT << 1) as u32, indices)
        .u32()
    };
    e.vcall(frame.node, NODE_ATTACH_CHILD_SLOT, &args![shape, 1u32]);
    let half_extent = (x87_step(f64::from(frame.extent)) / e.global::<f64>(DOUBLE_TWO)).value();
    let offset = |tile: u32, e: &Engine| {
        let tile_offset = f64::from(LOCAL_MAP_TILE_SIZE.wrapping_mul(tile as i32));
        ((x87_step(tile_offset)
            + x87_step(f64::from(LOCAL_MAP_TILE_SIZE)) / e.global::<f64>(DOUBLE_TWO))
            - half_extent)
            .single()
    };
    let y = offset(tile_y, e);
    let x = offset(tile_x, e);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c1f0,
        crate::forms::run_004baf10::fn_004bc1f0(
            e,
            crate::word_as(shape),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(0.0f32)
        )
    );

    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture_slot)) != 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x30u32)
        );
        let property = if block == 0 {
            0
        } else {
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_aa40, crate::nimain::texturing_property::construct(e, crate::word_as(block)); registers block).u32()
        };
        let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture_slot));
        e.inline_helper().call(
            0x005b_8fc0,
            &engine_core::args![Ptr::<()>::new(property), texture],
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_3200,
            crate::forms::region::set_base_clamp_mode(e, crate::word_as(property), 0u32)
        );
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_3fb0, crate::cell_refs::tesland::fn_00533fb0(e, crate::word_as(property), crate::word_as(2u32)); words property, 2u32);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9410,
            crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
                e,
                crate::word_as(shape),
                crate::word_as(property)
            )
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(texture_slot),
                engine_core::Ptr::new(0)
            )
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(texture_slot))
    );
    e.mem.free(texture_slot);
    e.mem.free(origin);
}

pub(crate) fn make_point(e: &mut Engine, x: f32, y: f32, z: f32) -> [u32; 3] {
    e.with_stack(12, |e, block| {
        let point = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, block, x, y, z)
        );
        [e.mem.u32(point), e.mem.u32(point + 4), e.mem.u32(point + 8)]
    })
}

fn modify_face_gen(e: &mut Engine, a: ScriptArgs, keyword: u32, index: i32, value: i32) {
    if e.mem.i8(keyword) == 0 {
        console_print(e, &args![KEYWORD_EXPRESSION]);
        return;
    }
    let target = if a.this_obj.is_null() {
        0
    } else {
        e.vcall(a.this_obj.addr(), VSLOT_FACE_GEN_TARGET, &args![0u32])
            .u32()
    };
    if target == 0 {
        return;
    }
    let is_keyword = |e: &mut Engine, text: u32| e.call(STRICMP, &args![keyword, text]).i32() == 0;
    if is_keyword(e, KEYWORD_EXPRESSION) {
        if index == -1 {
            print_name_list(e, EXPRESSION_NAME, 15);
        } else {
            let weight = percent(e, value);
            e.vcall(target, VSLOT_SET_EXPRESSION, &args![index, weight]);
        }
    } else if is_keyword(e, KEYWORD_PHONEME) {
        if index == -1 {
            print_name_list(e, PHONEME_NAME, 16);
        } else {
            let values = e.mem.alloc(0x40);
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(values),
                    crate::word_as(0u32),
                    0x40u32
                )
            );
            for i in 0..16 {
                let element = if i == index {
                    percent(e, value)
                } else {
                    e.vcall(target, VSLOT_GET_PHONEME, &args![i]).f32()
                };
                e.mem.set_f32(values + 4 * i as u32, element);
            }
            e.vcall(target, VSLOT_SET_PHONEMES, &args![values, 1.0f32]);
            e.mem.free(values);
        }
    } else if is_keyword(e, KEYWORD_MODIFIER) {
        if index == -1 {
            print_name_list(e, MODIFIER_NAME, 17);
        } else {
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_d860, crate::scripts::fields::tesscriptfunctions_write_face_gen_mode_byte(e, 0u8); words 0u32);
            let values = e.mem.alloc(0x44);
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(values),
                    crate::word_as(0u32),
                    0x44u32
                )
            );
            for i in 0..17 {
                let element = if i == index {
                    percent(e, value)
                } else {
                    typed_call!(crate::facegen::FAMILY,0x005d_d4a0,crate::facegen::apply::modifier_value(e,Ptr::new(target),i); inline)
                };
                e.mem.set_f32(values + 4 * i as u32, element);
            }
            e.vcall(target, VSLOT_SET_MODIFIERS, &args![values, 1.0f32]);
            e.mem.free(values);
        }
    } else if is_keyword(e, KEYWORD_COORD) {
        match index {
            -1 => attach_face_gen_object(e, a.this_obj.addr(), false),
            0 => rebuild_head(e, a.this_obj.addr()),
            1 => {
                attach_face_gen_object(e, a.this_obj.addr(), true);
                e.set_global(FACE_GEN_COORD_VALUE, value);
            }
            _ => {}
        }
    } else if is_keyword(e, KEYWORD_RESET) {
        e.vcall(
            target,
            VSLOT_RESET,
            &args![1.0f32, 1u32, 1u32, 1u32, 1u32, 0u32],
        );
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_d860, crate::scripts::fields::tesscriptfunctions_write_face_gen_mode_byte(e, 1u8); words 1u32);
    }
}

pub(crate) fn new_element_array(e: &mut Engine, count: u32, size: u32, constructor: u32) -> u32 {
    let bytes = count.saturating_mul(size);
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
    )
    .addr();
    if block != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(block),
                crate::word_as(size),
                crate::word_as(count),
                crate::word_as(constructor)
            )
        );
    }
    block
}

pub(crate) fn new_ni_node(e: &mut Engine) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xacu32)
    );
    if block == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_ecb0,
            crate::scene::node::node_new(e, crate::word_as(block), 0u32)
        )
        .addr()
    }
}

fn new_scene_graph_window(e: &mut Engine, inputs: impl FnOnce(&mut Engine) -> (u32, u32)) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x30u32)
    )
    .addr();
    if block == 0 {
        return 0;
    }
    let (title, root) = inputs(e);
    let singleton = e.global::<u32>(MAIN_SINGLETON);
    let field_8 = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, singleton));
    let singleton = e.global::<u32>(MAIN_SINGLETON);
    let field_c = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, singleton));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_61b0,
        crate::forms::components::construct(
            e,
            crate::word_as(block),
            crate::word_as(field_c),
            crate::word_as(field_8),
            crate::word_as(root),
            crate::word_as(title),
            0x8000_0000u32,
            0x8000_0000u32,
            800u32,
            600u32
        )
    )
    .addr()
}

pub(crate) fn ni_pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

fn parse_locals<const N: usize>(e: &mut Engine, a: ScriptArgs, init: [u32; N]) -> (bool, [u32; N]) {
    let block = e.mem.alloc(4 * u32::try_from(N).unwrap());
    let mut outs = [0u32; N];
    for (i, value) in init.iter().enumerate() {
        outs[i] = block + 4 * u32::try_from(i).unwrap();
        e.mem.set_u32(outs[i], *value);
    }
    let ok = parse(e, a, &outs);
    let mut values = init;
    for (i, value) in values.iter_mut().enumerate() {
        *value = e.mem.u32(outs[i]);
    }
    e.mem.free(block);
    (ok, values)
}

fn parse_params<const N: usize>(e: &mut Engine, a: ScriptArgs, init: [u32; N]) -> Option<[u32; N]> {
    let (ok, values) = parse_locals(e, a, init);
    ok.then_some(values)
}

fn parse_text(e: &mut Engine, a: ScriptArgs) -> Option<u32> {
    let text = e.mem.alloc(0x100);
    if parse(e, a, &[text]) {
        Some(text)
    } else {
        e.mem.free(text);
        None
    }
}

fn percent(e: &mut Engine, value: i32) -> f32 {
    (x87_step(value as f64) / e.global::<f64>(HUNDRED)).single()
}

fn player_removed_message(e: &mut Engine, item: u32, count: i32, silent: u32) {
    let text = e.mem.alloc(8);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
    );
    if count > 1 {
        let part_a = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(MESSAGE_PART_A))
        );
        let part_b = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(MESSAGE_PART_B))
        );
        let name = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_2720,
            crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(item))
        )
        .addr();
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, FORMAT_ITEM_COUNT_MESSAGE, count, name, part_b, part_a]); words text, FORMAT_ITEM_COUNT_MESSAGE, count, name, part_b, part_a);
    } else {
        let part_a = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(MESSAGE_PART_A))
        );
        let name = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_2720,
            crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(item))
        )
        .addr();
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, FORMAT_ITEM_MESSAGE, name, part_a]); words text, FORMAT_ITEM_MESSAGE, name, part_a);
    }

    if matches!(
        form_type(e, item),
        0x18 | 0x19 | 0x1e | 0x1f | 0x28 | 0x29 | 0x2e | 0x2f | 0x32 | 0x67 | 0x6c | 0x73 | 0x74
    ) {
        let sound = if silent != 0 {
            0
        } else {
            let player = player(e).addr();
            engine_core::typed_call!(crate::ai::FAMILY, 0x008a_dcf0, crate::ai::actor_life_state::pick_up_sound_name(e, crate::word_as(player), crate::word_as(item), 0u8, 0u8); words player, item, 0u32, 0u32)
        };
        let volume: f32 = e.global(PICKUP_VOLUME);
        let string = ni_pointer_get(e, text);
        e.call(
            SHOW_MESSAGE,
            &args![string, 0u32, ICON_VAULT_BOY, sound, volume, 0u32],
        );
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(text))
    );
    e.mem.free(text);
}

fn print_actor_processing(e: &mut Engine, actor: u32) {
    if echo_enabled(e) {
        let state = on_off(e.mem.u8(actor + ACTOR_AI_FLAG) != 0);
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
        );
        console_print(e, &args![MSG_PROCESSING_IS, name, state]);
    }
}

fn print_collected_strings(e: &mut Engine, collector: u32) {
    let mut index = 0u32;
    while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(collector)); registers collector).u32() {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, collector, index)
        );
        let text = e.mem.u32(slot);
        console_print(e, &args![text]);
        index += 1;
    }
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_03d0,
        crate::scripts::reputation_commands::clear_pointer_array(e, crate::word_as(collector))
    );
}

fn print_line(e: &mut Engine, string: u32) {
    let (first, second) = e.with_stack(8, |e, copy| {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_47f0,
            crate::magic::methods::effectitem_query_in_order(
                e,
                crate::word_as(copy),
                crate::word_as(string)
            )
        );
        (e.mem.u32(copy.addr()), e.mem.u32(copy.addr() + 4))
    });
    typed_call!(crate::interface::FAMILY,0x0070_3c80,crate::interface::interface_cpp::interface_print_line(e,&args![first,second]); words first,second);
}

fn print_name_list(e: &mut Engine, name_function: u32, count: i32) {
    let string = e.mem.alloc(8);
    let buffer = e.mem.alloc(0x200);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(string))
    );
    for index in 0..count {
        let name = e.call(name_function, &args![index]).u32();
        let format = if index == count - 1 {
            FORMAT_NAME_LAST
        } else {
            FORMAT_NAME_MORE
        };
        e.call(
            QUERY_SPRINTF_S,
            &args![buffer, 0x200u32, format, index, name],
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_4820,
            crate::magic::operations::bs_string_append(
                e,
                crate::word_as(string),
                crate::word_as(buffer)
            )
        );
    }
    print_line(e, string);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(string))
    );
    e.mem.free(buffer);
    e.mem.free(string);
}

fn read_vector(e: &Engine, address: u32) -> [u32; 3] {
    [
        e.mem.u32(address),
        e.mem.u32(address + 4),
        e.mem.u32(address + 8),
    ]
}

fn rebuild_head(e: &mut Engine, query_reference: u32) {
    if query_reference == 0 || !e.vcall(query_reference, VSLOT_FLAG_218, &args![]).bool() {
        return;
    }
    let base_form = typed_call!(
        leaf::FAMILY,
        0x007a_f430,
        leaf::word_at_20(e, query_reference)
    );
    let node = e.vcall(query_reference, VSLOT_NODE, &args![]).u32();
    let node_data = if node != 0 {
        e.vcall(node, VSLOT_NODE_DATA, &args![]).u32()
    } else {
        0
    };
    if node_data != 0 {
        let mut skeleton = 0;
        if e.vcall(query_reference, VSLOT_ANIMATION, &args![]).u32() != 0 {
            let animation = e.vcall(query_reference, VSLOT_ANIMATION, &args![]).u32();
            if engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_6940,
                crate::animation::helpers::manager_of(e, crate::word_as(animation))
            ) != 0
            {
                let animation = e.vcall(query_reference, VSLOT_ANIMATION, &args![]).u32();
                let inner = engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0049_6940,
                    crate::animation::helpers::manager_of(e, crate::word_as(animation))
                );
                skeleton = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0053_7bd0,
                    crate::cell_refs::tesland::fn_00537bd0(e, crate::word_as(inner))
                );
            }
        }
        let query_object = e
            .vcall(query_reference, VSLOT_OBJECT_1B0, &args![0u32])
            .u32();
        if query_object != 0
            && engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(query_object))
            ) != 0
        {
            {
                let arg0 = query_object;
                let arg1 = skeleton;
                engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_e8e0, crate::nimain::default_av_object_palette::recurse_and_remove_objects(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
            };
            let process = typed_call!(
                leaf::FAMILY,
                0x008d_8520,
                leaf::word_at_68(e, query_reference)
            );
            e.vcall(process, VSLOT_PROCESS_79C, &args![0u32]);
            let owner = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(query_object))
            );
            e.vcall(owner, VSLOT_NODE_E8, &args![query_object]);
        }
        let query_object = e
            .vcall(query_reference, VSLOT_OBJECT_1AC, &args![0u32])
            .u32();
        if query_object != 0
            && engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(query_object))
            ) != 0
        {
            {
                let arg0 = query_object;
                let arg1 = skeleton;
                engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_e8e0, crate::nimain::default_av_object_palette::recurse_and_remove_objects(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
            };
            let process = typed_call!(
                leaf::FAMILY,
                0x008d_8520,
                leaf::word_at_68(e, query_reference)
            );
            e.vcall(process, VSLOT_PROCESS_794, &args![0u32]);
            let process = typed_call!(
                leaf::FAMILY,
                0x008d_8520,
                leaf::word_at_68(e, query_reference)
            );
            e.vcall(process, VSLOT_PROCESS_7A4, &args![0u32]);
            let owner = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(query_object))
            );
            e.vcall(owner, VSLOT_NODE_E8, &args![query_object]);
        }
    }
    let process = typed_call!(
        leaf::FAMILY,
        0x008d_8520,
        leaf::word_at_68(e, query_reference)
    );
    e.vcall(process, VSLOT_PROCESS_58, &args![]);
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_d560,
        crate::scripts::lifecycle::tes_npc_clear_head(e, crate::word_as(Ptr::<()>::new(base_form)))
    );
    e.with_stack(8, |e, outputs| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_7370,
            crate::forms::methods::tesnpc_init_head(
                e,
                crate::word_as(base_form),
                crate::word_as(outputs),
                crate::word_as(outputs.addr() + 4)
            )
        );
        let first = e.mem.u32(outputs.addr());
        let second = e.mem.u32(outputs.addr() + 4);
        let data = e.vcall(query_reference, VSLOT_BASE_DATA, &args![]).u32();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_7420,
            crate::forms::component_queries::tesnpc_invoke_log_message(
                e,
                crate::word_as(base_form),
                crate::word_as(query_reference),
                crate::word_as(data),
                crate::word_as(first),
                crate::word_as(second)
            )
        );
    });
    e.with_stack(0xf0, |e, face_gen| {
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_d590, crate::scripts::lifecycle::tesscriptfunctions_construct_2(e, crate::word_as(face_gen)));
        let race = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_c110, crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(base_form)));
        engine_core::typed_call!(crate::forms::FAMILY, 0x0061_41f0, crate::forms::impact_records::tes_race_get_face_gen_data(e, crate::word_as(race), crate::word_as(base_form), crate::word_as(face_gen), crate::word_as(0u32), crate::word_as(0u32)); registers race, base_form, face_gen, 0u32, 0u32);
        e.with_stack(16, |e, scratch| {
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(scratch), 0.0f32, 0u8, 0u8); words scratch, 0.0f32, 0u32, 0u32);
            engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(node), crate::word_as(scratch)));
        });
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_d6f0, crate::scripts::operations::tesscriptfunctions_destruct(e, crate::word_as(face_gen)));
    });
}

fn reload_form_from_file(e: &mut Engine, form: u32) -> bool {
    let file = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4e60,
        crate::forms::tesform::get_file(e, crate::word_as(form), crate::word_as(u32::MAX))
    );
    if file == 0 {
        return false;
    }
    let file = typed_call!(
        crate::forms::FAMILY,
        0x0047_39b0,
        crate::forms::file_records::tes_file_get_thread_safe_file(e, crate::word_as(file))
    )
    .addr();
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_0c70, crate::forms::operations::tes_file_open_tes(e, crate::word_as(file), 0u32, 0u8); words file, 0u32, 0u32);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_34d0, crate::forms::plugin_loading::find_form(e, crate::word_as(file), crate::word_as(form)); registers file, form);
    e.vcall(form, 0x18, &args![]);
    e.vcall(form, 0x20, &args![file]);
    true
}

fn scene_graph_add(e: &mut Engine, window: u32, object: u32, title: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x004d_64c0,
        crate::forms::file_records::tvm_setimagelist_update_item_text(
            e,
            crate::word_as(window),
            object,
            title
        )
    );
}

fn set_interface_object_word(e: &mut Engine, value: u32) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), value);
        let target = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5910,
            crate::interface::interface_cpp::fn_00705910(e)
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_ac20,
            crate::forms::word_vector::copy_one_word(
                e,
                crate::word_as(target),
                crate::word_as(local)
            )
        );
    });
}

pub(crate) fn show_debug_node(e: &mut Engine, node: u32) {
    e.with_stack(12, |e, data| {
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(data), 0.0f32, 0u8, 0u8); words data, 0.0f32, 0u32, 0u32);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(node), crate::word_as(data)));
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_a040, crate::scene::properties::update_properties(e, crate::word_as(node)));
        let seconds = e.global::<f32>(DEBUG_OBJECT_SECONDS);
        let tes = e.global::<u32>(TES_SINGLETON);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8e20, crate::cell_refs::tes_p2::tes_add_temp_debug_object(e, crate::word_as(tes), crate::word_as(node), crate::word_as(seconds)));
    });
}

fn text_is(e: &mut Engine, text: u32, word: u32) -> bool {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_8b20,
        crate::dispatch::forward::forward_strcmp(e, crate::word_as(text), crate::word_as(word))
    ))
    .u32()
        == 0
}

fn to_radians(e: &mut Engine, degrees: f32) -> f32 {
    (x87_step(degrees as f64) * e.global::<f64>(DEGREES_TO_RADIANS)).single()
}

fn toggle_lod_object(e: &mut Engine, terrain: u32, getter: u32, selected: bool) {
    if e.call(getter, &args![terrain]).u32() != 0 && selected {
        let object = e.call(getter, &args![terrain]).u32();
        let flag = engine_core::typed_call!(crate::forms::FAMILY, 0x0045_6610, crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(object)); registers object).u8();
        let object = e.call(getter, &args![terrain]).u32();
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(object), crate::word_as(u32::from(flag == 0))); words object, u32::from(flag == 0));
    }
}

fn visit_reference(e: &mut Engine, this_obj: u32, query_reference: u32) {
    if query_reference != 0
        && typed_call!(
            leaf::FAMILY,
            0x0057_6d30,
            leaf::form_flag_200000(e, query_reference)
        )
    {
        return;
    }
    if !e
        .vcall(query_reference, VSLOT_REFERENCE_224, &args![])
        .bool()
    {
        return;
    }
    if engine_core::typed_call!(
        crate::setup::FAMILY,
        0x0087_4480,
        crate::setup::pass::word_fc(e, crate::word_as(query_reference))
    ) != this_obj
    {
        let owner = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(query_reference))
        );
        let wanted = e.vcall(this_obj, VSLOT_REFERENCE_1A4, &args![]).u32();
        if owner != wanted {
            return;
        }
    }
    let base_form = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(query_reference))
    );
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005d_e080,
        crate::dispatch::forward::tesscriptfunctions_forward_form_flag_test(
            e,
            crate::word_as(Ptr::<()>::new(base_form))
        )
    ) {
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_e0a0, crate::scripts::methods::tesscriptfunctions_clear_offset_2(e, crate::word_as(Ptr::<()>::new(query_reference)), crate::word_as(FLAG_SET_BY_LOOP), crate::word_as(1u8)); words Ptr::<()>::new(query_reference), FLAG_SET_BY_LOOP, 1u8);
    }
}

pub(crate) fn with_point<R>(
    e: &mut Engine,
    x: f32,
    y: f32,
    z: f32,
    f: impl FnOnce(&mut Engine, u32) -> R,
) -> R {
    e.with_stack(12, |e, block| {
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, block, x, y, z)
        );
        f(e, block.addr())
    })
}

// Typed from 005b4be0
pub fn add_item(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([form, count, flag]) = a.parse_into(e, [0, 0, 0]) else {
        return false;
    };
    if a.this_obj.is_null() {
        return true;
    }
    let level = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_7e10, crate::cell_refs::refr_ownership::calc_level(e, crate::word_as(a.this_obj), 0u8); words a.this_obj, 0u32);
    e.with_stack(0x10, |e, container| {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_1610, crate::forms::lifecycle::tes_container_tes_container(e, crate::word_as(container)));
        let mut leveled_list = 0u32;
        let mut form_list = 0u32;
        let mut item = 0u32;
        let mut type_0x28 = false;
        let mut check_item = false;
        match form_type(e, form) {
            0x28 => {
                type_0x28 = true;
                check_item = true;
            }
            0x34 => leveled_list = form,
            0x55 => form_list = form,
            _ => check_item = true,
        }
        if check_item && e.vcall(form, 0xe4, &args![]).bool() {
            item = form;
        }
        if leveled_list != 0 {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_7f70, crate::forms::leveled_list::add_to_container(e, crate::word_as(leveled_list + 0x30), crate::word_as(level & 0xffff), crate::word_as(count & 0xffff), crate::word_as(container), crate::word_as(0u32)); words leveled_list + 0x30, level & 0xffff, count & 0xffff, container, 0u32);
        } else if form_list != 0 && count != 0 {
            let mut node = engine_core::typed_call!(crate::scripts::FAMILY, 0x0050_0940, crate::scripts::run::plus_18(e, crate::word_as(form_list)));
            while node != 0 && !list_is_empty(e, node) {
                let element = node_item(e, node);
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                if e.vcall(element, 0xe4, &args![]).bool() {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_18e0, crate::forms::actor_inventory::merge_container_item(e, crate::word_as(container), crate::word_as(element), crate::word_as(count), crate::word_as(0u32)); registers container, element, count, 0u32);
                }
            }
        } else if item != 0 && count != 0 {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_18e0, crate::forms::actor_inventory::merge_container_item(e, crate::word_as(container), crate::word_as(item), crate::word_as(count), crate::word_as(0u32)); registers container, item, count, 0u32);
        } else {


            let _name = e.vcall(a.script_obj.addr(), 0x130, &args![]).u32();
            let _ = MSG_ADD_ITEM_FAILED;
            e.call(0x005b_5e40, &[]);
        }

        if type_0x28 && engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_6390, crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(form))) < 10 {
            let value: f32 = e.global(ADD_ITEM_FLOAT);
            e.call(CONTAINER_SET_HEALTH, &args![container, value]);
        }
        let arg0 = a.this_obj;
        let arg1 = flag == 1;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_21a0, crate::forms::actor_inventory::give_items(e, crate::word_as(container), crate::word_as(arg0), crate::word_as(arg1)); registers container, arg0, arg1);
        if e.vcall(a.this_obj.addr(), 0x100, &args![]).bool()
            && a.this_obj.addr() != player(e).addr()
            && e.vcall(a.this_obj.addr(), 0x218, &args![]).bool()
        {
            let extra = e.vcall(a.this_obj.addr(), 0x1e8, &args![]).u32();
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, a.this_obj));
            engine_core::typed_call!(crate::forms::FAMILY, 0x0060_6540, crate::forms::npc::fn_00606540(e, crate::word_as(base), crate::word_as(a.this_obj), crate::word_as(extra), crate::word_as(1u32)));
        }
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_1680, crate::forms::operations::tescontainer_destruct(e, crate::word_as(container)));
    });
    true
}

// Typed from 005b4e90
pub fn remove_item(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([form, count, silent]) = a.parse_into(e, [0, 0, 0]) else {
        return false;
    };
    if a.this_obj.is_null() || form == 0 {
        return true;
    }
    e.with_stack(8, |e, list| {
        engine_core::typed_call!(crate::ai::FAMILY, 0x0096_a2d0, crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list)));
        let mut item = 0u32;
        if e.vcall(form, 0xe4, &args![]).bool() {
            item = form;
        }
        if form_type(e, form) == 0x34 {
            let extra = engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_43c0, crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(a.this_obj)));
            let changes = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8520, crate::extra_data::access::container_changes(e, crate::word_as(extra)));
            if changes != 0 {
                item = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004c_ba70, crate::forms::inventory_stacks::leveled_item_form(e, crate::word_as(changes), crate::word_as(form)))).u32();
            }
        }
        if item != 0 {
            list_append(e, list, item);
        } else if form_type(e, form) == 0x55 {
            let mut node = engine_core::typed_call!(crate::scripts::FAMILY, 0x0050_0940, crate::scripts::run::plus_18(e, crate::word_as(form)));
            while node != 0 && !list_is_empty(e, node) {
                let element = node_item(e, node);
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                if e.vcall(element, 0xe4, &args![]).bool() {
                    list_append(e, list, element);
                }
            }
        }
        while !list_is_empty(e, list.addr()) {
            let item = node_item(e, list.addr());
            engine_core::typed_call!(crate::sky::FAMILY, 0x0063_f7b0, crate::sky::runs::pop_first_node(e, crate::word_as(list)));
            let mut count = count;
            let actor = e
                .call(
                    DYNAMIC_CAST,
                    &args![a.this_obj, 0u32, RTTI_TES_OBJECT_REFR, RTTI_ACTOR, 0u32],
                )
                .u32();
            if actor == 0 {
                e.vcall(
                    a.this_obj.addr(),
                    0x17c,
                    &args![item, 0u32, count, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
                );
                continue;
            }

            let carried = e.with_stack(8, |e, have| {
                e.mem.set_f64(have.addr(), count as i32 as f64);
                engine_core::typed_call!(crate::scripts::FAMILY, 0x0059_d8e0, crate::scripts::conditions::script_get_item_count_condition_function(e, crate::word_as(a.this_obj), crate::word_as(item), 0u32, crate::word_as(have)));
                e.mem.f64(have.addr())
            });
            if (count as i32 as f64) > carried {
                count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, carried))).u32();
            }
            let mut worn = 0u32;
            if engine_core::typed_call!(crate::forms::FAMILY, 0x0057_5400, crate::forms::unplaced_a_005::inventory::ref_is_wearing_object(e, crate::word_as(actor), crate::word_as(item))) {
                let changes = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_f220, crate::forms::component_queries::inventory_changes_get_inventory_changes(e, crate::word_as(a.this_obj)))).u32();
                if changes != 0 {
                    worn = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_fda0, crate::forms::inventory_stacks::inventory_changes_wearing_object(e, crate::word_as(changes), crate::word_as(item), crate::word_as(0u32)); words changes, item, 0u32)).u32();
                    if worn != 0 {
                        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_ab70, crate::extra_data::setters::set_can_not_wear(e, crate::word_as(worn), false); words worn, 0u32);
                    }
                }
            }
            if (count as i32) <= 0 {
                continue;
            }
            let wearable = engine_core::typed_call!(crate::forms::FAMILY, 0x0057_5400, crate::forms::unplaced_a_005::inventory::ref_is_wearing_object(e, crate::word_as(actor), crate::word_as(item)));
            if wearable {
                engine_core::typed_call!(crate::magic::FAMILY, 0x0082_48e0, crate::magic::magic_target::dispel_source(e, crate::word_as(actor + 0x94), crate::word_as(item), true); words actor + 0x94, item, 1u32);
            }
            e.vcall(
                actor,
                0x17c,
                &args![item, worn, count, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
            );
            if actor == player(e).addr() {
                if silent == 0 {
                    player_removed_message(e, item, count as i32, silent);
                }
                engine_core::typed_call!(crate::interface::FAMILY, 0x0070_4af0, crate::interface::interface_cpp::fn_00704af0(e));
            } else if wearable {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                if process != 0 && e.vcall(actor, 0x1d0, &args![]).u32() != 0 {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    e.vcall(process, 0xc4, &args![actor, 0u32]);
                }
            }
        }
        engine_core::typed_call!(crate::scene::FAMILY, 0x0046_ffb0, crate::scene::containers::list_destruct(e, crate::word_as(list)));
    });
    true
}

// Typed from 005b53d0
pub fn transfer_items(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([extra]) = a.parse_into(e, [0]) else {
        return false;
    };
    if a.this_obj.is_null() || a.containing_obj.is_null() {
        return true;
    }
    let actor = e
        .call(
            DYNAMIC_CAST,
            &args![
                a.containing_obj,
                0u32,
                RTTI_TES_OBJECT_REFR,
                RTTI_ACTOR,
                0u32
            ],
        )
        .u32();
    let mut worn = 0u32;
    if actor != 0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, a.this_obj));
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0057_5400,
            crate::forms::unplaced_a_005::inventory::ref_is_wearing_object(
                e,
                crate::word_as(actor),
                crate::word_as(base)
            )
        ) {
            let changes = e
                .call(GET_INVENTORY_CHANGES, &args![a.containing_obj])
                .u32();
            if changes != 0 {
                let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, a.this_obj));
                worn = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_fda0,
                    crate::forms::inventory_stacks::inventory_changes_wearing_object(
                        e,
                        crate::word_as(changes),
                        crate::word_as(base),
                        crate::word_as(0u32)
                    )
                ; words changes, base, 0u32))
                .u32();
            }
        }
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, a.this_obj));
    e.vcall(
        a.containing_obj.addr(),
        0x17c,
        &args![base, worn, 1u32, 0u32, 0u32, extra, 0u32, 0u32, 1u32, 0u32],
    );
    let player = player(e).addr();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0095_2c30,
        crate::ai::player_character_p2::player_character_check_for_quest_target_update(
            e,
            crate::word_as(player),
            crate::word_as(a.this_obj)
        )
    );
    if a.containing_obj.addr() == player {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_4af0,
            crate::interface::interface_cpp::fn_00704af0(e)
        );
    }
    false
}

// Typed from 005b5760
pub fn query_base_form(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let Some([form]) = a.parse_into(e, [0]) else {
        return false;
    };
    let form = if form == 0 {
        let player = player(e).addr();
        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player))
    } else {
        form
    };
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_2e20,
        crate::scripts::conditions_p2::fn_005a2e20(
            e,
            crate::word_as(a.this_obj),
            crate::word_as(form),
            0u32,
            crate::word_as(a.result)
        )
    );
    true
}

// Typed from 005b57e0
pub fn append_base_form(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([form]) = a.parse_into(e, [0]) else {
        return false;
    };
    let form = if form == 0 {
        let player = player(e).addr();
        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player))
    } else {
        form
    };
    if !a.this_obj.is_null() {
        let list = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(a.this_obj)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_9700,
            crate::extra_data::access::set_ownership(e, crate::word_as(list), crate::word_as(form))
        );
        e.vcall(a.this_obj.addr(), 0x48, &args![0x40u32]);
    }
    true
}

// Typed from 005b5950
pub fn script_is_action_ref_function(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let Some([reference]) = a.parse_into(e, [0]) else {
        return false;
    };
    if !a.this_obj.is_null() && reference != 0 {
        let action_ref = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_2e30,
            crate::cell_refs::components::tes_object_refr_get_action_ref(
                e,
                crate::word_as(a.this_obj)
            )
        );
        if reference == action_ref {
            e.mem.set_f64(a.result.addr(), 1.0);
        }
    }
    let tls = e.tls();
    if e.mem.u8(tls + TLS_ECHO) != 0 {
        let value = e.mem.f64(a.result.addr());
        console_print(e, &args![MSG_IS_ACTION_REF, value]);
    }
    true
}

// Typed from 005b59f0
pub fn script_activate_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if player(e).addr() == a.this_obj.addr() {
        let _ = MSG_PLAYER_ACTIVATE;
        e.call(0x005b_5e40, &[]);
        return false;
    }
    let Some([target, direct]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    if a.this_obj.is_null() {
        return true;
    }
    let tls = e.tls();
    let depth = e.mem.u32(tls + TLS_ACTIVATE_DEPTH);
    if depth > ACTIVATE_DEPTH_LIMIT {
        return true;
    }
    e.mem
        .set_u32(tls + TLS_ACTIVATE_DEPTH, depth.wrapping_add(1));
    let target = if target == 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_2e30,
            crate::cell_refs::components::tes_object_refr_get_action_ref(
                e,
                crate::word_as(a.this_obj)
            )
        )
    } else {
        target
    };
    if target != 0 && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, target)) {
        if direct == 0 {
            let had_action = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0057_2d30,
                crate::game_update::script_blocks::has_action(e, crate::word_as(a.this_obj), 1u32)
            );
            if !had_action {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_2d50,
                    crate::cell_refs::object_refr_p4::fn_00572d50(
                        e,
                        crate::word_as(a.this_obj),
                        crate::word_as(1u32)
                    )
                );
            }
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_2d50,
                crate::cell_refs::object_refr_p4::fn_00572d50(
                    e,
                    crate::word_as(a.this_obj),
                    crate::word_as(2u32)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3170,
                crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                    e,
                    crate::word_as(a.this_obj),
                    crate::word_as(target),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
            engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0057_2db0,
                crate::game_update::script_blocks::clear_action(
                    e,
                    crate::word_as(a.this_obj),
                    2u32
                )
            );
            if !had_action {
                engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0057_2db0,
                    crate::game_update::script_blocks::clear_action(
                        e,
                        crate::word_as(a.this_obj),
                        1u32
                    )
                );
            }
        } else {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3170,
                crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                    e,
                    crate::word_as(a.this_obj),
                    crate::word_as(target),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
        }
    }
    let depth = e.mem.u32(tls + TLS_ACTIVATE_DEPTH);
    e.mem
        .set_u32(tls + TLS_ACTIVATE_DEPTH, depth.wrapping_sub(1));
    true
}

// Typed from 005b5e60
pub fn script_output_mem_stats(e: &mut Engine, a: ScriptArgs) -> bool {
    let path = e.mem.alloc(0x200);
    let name = e.mem.alloc(0x104);
    let description = e.mem.alloc(0x104);
    let line = e.mem.alloc(0x200);
    let heap_dump = e.mem.alloc(0x18);
    let model_file = e.mem.alloc(BS_FILE_SIZE);
    let texture_file = e.mem.alloc(BS_FILE_SIZE);
    let table = e.mem.alloc(4 * TEXTURE_SLOTS);

    e.mem.set_u8(path, 0);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(path + 1), 0u32, 0x1ffu32)
    );
    if a.parse(e, &[path]) {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(name),
                0x104u32,
                crate::word_as(path)
            )
        );
        e.call(SPRINTF_S, &args![path, 0x200u32, FORMAT_MEM_STATS, name]);
    } else {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(path),
                0x200u32,
                crate::word_as(DEFAULT_MEM_STATS)
            )
        );
    }
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0087_83c0,
        crate::main_unit::misc_018::fn_008783c0(e, crate::word_as(heap_dump), crate::word_as(path))
    );

    let output = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1020,
        crate::draw_f::memory::memory_manager(e)
    )
    .addr();
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_47c0,
        crate::bs_core::heap_lookup::fn_00aa47c0(
            e,
            crate::word_as(output),
            crate::word_as(heap_dump),
            crate::word_as(0u32)
        )
    );

    e.call(SPRINTF_S, &args![path, 0x200u32, FORMAT_MODEL_DUMP, name]);
    engine_core::typed_call!(crate::archives::FAMILY, 0x00b0_0260, crate::archives::files::construct(e, crate::word_as(model_file), crate::word_as(path), 1u32, 0x4000u32, 0u8); words model_file, path, 1u32, 0x4000u32, 0u32);
    e.call(BS_FILE_OPEN, &args![model_file, 0u32, 0u32]);
    let model_loader = e.global::<u32>(MODEL_LOADER);
    if model_loader != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_3270,
            crate::cell_refs::model_loader_tasks::model_loader_output_model_map_contents(
                e,
                crate::word_as(model_loader),
                crate::word_as(model_file),
                crate::word_as(0u32)
            )
        );
    }
    if engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_2110,
        crate::facegen::manager::get_model_cache(e)
    ) != 0
    {
        let cache = engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0065_2110,
            crate::facegen::manager::get_model_cache(e)
        );
        engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0064_fe80,
            crate::facegen::manager::output_model_map_contents(
                e,
                crate::word_as(cache),
                crate::word_as(model_file)
            )
        );
    }
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_fd10,
        crate::archives::files::close(e, crate::word_as(model_file))
    );

    e.call(SPRINTF_S, &args![path, 0x200u32, FORMAT_TEXTURE_DUMP, name]);
    engine_core::typed_call!(crate::archives::FAMILY, 0x00b0_0260, crate::archives::files::construct(e, crate::word_as(texture_file), crate::word_as(path), 1u32, 0x4000u32, 0u8); words texture_file, path, 1u32, 0x4000u32, 0u32);
    e.call(BS_FILE_OPEN, &args![texture_file, 0u32, 0u32]);
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            table,
            4u32,
            TEXTURE_SLOTS,
            NI_POINTER_CONSTRUCT,
            NI_POINTER_DESTRUCT
        ],
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(table),
            crate::word_as(0u32),
            crate::word_as(4 * TEXTURE_SLOTS)
        )
    );

    let mut texture = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_6510,
        crate::game_update::tes_helpers::dump_word(e)
    );
    while texture != 0 {
        if crate::forms::unplaced_a_005::read_word_24(e, texture) != 0 {
            let size = e.call(0x005b_5e40, &[]).u32();
            let mut insert_at = -1i32;
            let mut i = 0i32;
            while i < TEXTURE_SLOTS as i32 && insert_at == -1 {
                let slot = table + 4 * i as u32;
                if ni_pointer_get(e, slot) == 0 {
                    insert_at = i;
                } else {
                    let _other = ni_pointer_get(e, slot);
                    if e.call(0x005b_5e40, &[]).u32() < size {
                        insert_at = i;
                    }
                }
                i += 1;
            }
            if insert_at != -1 {
                let mut j = TEXTURE_SLOTS as i32 - 1;
                while j > insert_at {
                    let to = table + 4 * j as u32;
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x006e_5cc0,
                        crate::ai::movement::ni_pointer_assign(
                            e,
                            crate::word_as(to),
                            crate::word_as(to - 4)
                        )
                    );
                    j -= 1;
                }
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(
                        e,
                        crate::word_as(table + 4 * insert_at as u32),
                        crate::word_as(texture)
                    )
                );
            }
        }
        texture = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(texture))
        );
    }

    for i in 0..TEXTURE_SLOTS {
        let slot = table + 4 * i;
        if ni_pointer_get(e, slot) == 0 {
            continue;
        }
        let mut rendered = false;
        let candidate = ni_pointer_get(e, slot);
        if engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(TEXTURE_CLASS),
                crate::word_as(candidate)
            )
        ) {
            let texture = ni_pointer_get(e, slot);
            let source = e.vcall(texture, 0x9c, &args![]).u32();
            let mut text = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b1b0,
                crate::dispatch::forward::modelloader_forward(e, crate::word_as(source))
            );
            if text == 0 || e.mem.i8(text) == 0 {
                let texture = ni_pointer_get(e, slot);
                let source = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_3f40,
                    crate::extra_data::records::plane_center(e, crate::word_as(texture))
                );
                text = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b1b0,
                    crate::dispatch::forward::modelloader_forward(e, crate::word_as(source))
                );
            }
            if text == 0 || e.mem.i8(text) == 0 {
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(description),
                        0x104u32,
                        crate::word_as(TEXT_UNNAMED_SOURCE_TEXTURE)
                    )
                );
            } else {
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(description),
                        0x104u32,
                        crate::word_as(text)
                    )
                );
            }
        } else {
            rendered = true;
            let texture = ni_pointer_get(e, slot);
            let source = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_3f40,
                crate::extra_data::records::plane_center(e, crate::word_as(texture))
            );
            let text = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b1b0,
                crate::dispatch::forward::modelloader_forward(e, crate::word_as(source))
            );
            if text != 0 && e.mem.i8(text) != 0 {
                e.call(
                    SPRINTF_S,
                    &args![description, 0x104u32, FORMAT_RENDERED_TEXTURE, text],
                );
            } else {
                e.call(
                    SPRINTF_S,
                    &args![description, 0x104u32, TEXT_RENDERED_TEXTURE_NONE],
                );
            }
        }
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_fb00,
            crate::dispatch::forward::bipedanim_forward_strlwr_s(
                e,
                crate::word_as(description),
                0x104u32
            )
        );
        let mut category = CATEGORY_SYSTEM;
        if !rendered {
            let contains = |e: &mut Engine, needle: u32| {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_12f0,
                    crate::forms::component_members::find_substring(
                        e,
                        crate::word_as(description),
                        crate::word_as(needle)
                    )
                ) != 0
            };
            category = if [
                PATH_ARMOR,
                PATH_CREATURES,
                PATH_CHARACTERS,
                PATH_PIPBOY,
                PATH_WEAPONS,
                PATH_DECALS,
                PATH_PROJECTILES,
            ]
            .into_iter()
            .any(|needle| contains(e, needle))
            {
                CATEGORY_ACTOR
            } else if contains(e, PATH_FONTS) || contains(e, PATH_INTERFACE) {
                CATEGORY_MENUS
            } else if contains(e, PATH_EFFECTS) || contains(e, PATH_GORE) {
                CATEGORY_EFFECTS
            } else if contains(e, PATH_SKY) {
                CATEGORY_SKY
            } else if contains(e, PATH_LOD) {
                CATEGORY_LOD
            } else if contains(e, PATH_WATER) {
                CATEGORY_WATER
            } else {
                CATEGORY_MISCREF
            };
        }

        let _size_argument = ni_pointer_get(e, slot);
        let size = e.call(0x005b_5e40, &[]).u32();
        let texture = ni_pointer_get(e, slot);
        let d3d_texture = crate::forms::unplaced_a_005::read_word_24(e, texture);
        let surface = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x007d_6bb0,
            crate::scene::frame::member_at_14(e, crate::word_as(d3d_texture))
        )
        .addr();
        let format_id = engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e7_bd20,
            crate::shader::d3d_system_desc::d3d_format_from_pixel_format(e, Ptr::new(surface))
        );
        let format_name = engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e7_a9a0,
            crate::shader::dx9_renderer_ops::get_d3d_format_string(e, crate::word_as(format_id))
        );
        let texture = ni_pointer_get(e, slot);
        let owner = e.vcall(texture, 8, &args![]).u32();
        let owner_name = ni_pointer_get(e, owner);
        let texture = ni_pointer_get(e, slot);
        let flag_text = if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c430,
            crate::cell_refs::methods::modelloader_query_texture_get_surface(
                e,
                crate::word_as(texture)
            )
        ) == 3
        {
            TEXT_L
        } else {
            TEXT_H
        };
        let for_height = ni_pointer_get(e, slot);
        let for_width = ni_pointer_get(e, slot);
        let texture = ni_pointer_get(e, slot);
        let references =
            typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, texture)).wrapping_sub(1);
        let height = e.vcall(for_height, 0x98, &args![]).u32();
        let width = e.vcall(for_width, 0x94, &args![]).u32();
        e.call(
            SPRINTF_S,
            &args![
                line,
                0x200u32,
                FORMAT_TEXTURE_LINE,
                i + 1,
                category,
                description,
                width,
                height,
                size >> 10,
                format_name,
                references,
                flag_text,
                owner_name
            ],
        );
        e.call(0x005b_5e40, &[]);
        let length = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(line))
        );
        engine_core::typed_call!(
            crate::archives::FAMILY,
            0x00af_f950,
            crate::archives::files::write_f(
                e,
                crate::word_as(texture_file),
                crate::word_as(line),
                crate::word_as(length + 1)
            )
        );
    }

    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_fd10,
        crate::archives::files::close(e, crate::word_as(texture_file))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(table),
            4u32,
            crate::word_as(TEXTURE_SLOTS),
            crate::word_as(NI_POINTER_DESTRUCT)
        )
    );
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_f240,
        crate::archives::files::destruct(e, crate::word_as(texture_file))
    );
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_f240,
        crate::archives::files::destruct(e, crate::word_as(model_file))
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0087_84d0,
        crate::save::memory::fn_008784d0(e, crate::word_as(heap_dump))
    );

    for block in [
        path,
        name,
        description,
        line,
        heap_dump,
        model_file,
        texture_file,
        table,
    ] {
        e.mem.free(block);
    }
    true
}

// Typed from 005b6800
pub fn script_output_texture_use_map(e: &mut Engine, a: ScriptArgs) -> bool {
    let path = e.mem.alloc(0x200);
    let map = e.mem.alloc(0x14);
    e.mem.set_u8(path, 0);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(path + 1), 0u32, 0x1ffu32)
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(path),
            0x200u32,
            crate::word_as(DEFAULT_TEXTURE_USE_MAP)
        )
    );
    if !a.parse(e, &[path]) {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(path),
                0x200u32,
                crate::word_as(DEFAULT_TEXTURE_USE_MAP)
            )
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8f50,
        crate::forms::lifecycle::ni_t_map_construct(e, crate::word_as(map))
    );
    if !a.this_obj.is_null() && e.vcall(a.this_obj.addr(), 0x1d0, &args![]).u32() != 0 {
        let node = e.vcall(a.this_obj.addr(), 0x1d0, &args![]).u32();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_a3d0,
            crate::forms::run_004aa340::fn_004aa3d0(
                e,
                crate::word_as(map),
                crate::word_as(node),
                crate::word_as(1u32)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_abb0,
            crate::forms::run_004aabb0::fn_004aabb0(e, crate::word_as(map), crate::word_as(1u32))
        );
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004aa900,
        crate::forms::forms_016::bgs_texture_use_map_write_to_file(
            e,
            crate::word_as(map),
            crate::word_as(path)
        )
    ) {
        console_print(e, &args![MSG_MAP_WRITTEN, path]);
    } else {
        console_print(e, &args![MSG_MAP_WRITE_FAILED, path]);
    }
    let text = e.mem.alloc(8);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
    );
    let mut size = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_a890,
        crate::forms::run_004aa340::fn_004aa890(e, crate::word_as(map))
    );
    if size > 0x10_0000 {
        size >>= 20;
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, FORMAT_MB, size]); words text, FORMAT_MB, size);
    } else if size > 0x400 {
        size >>= 10;
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, FORMAT_KB, size]); words text, FORMAT_KB, size);
    } else {
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, FORMAT_BYTES, size]); words text, FORMAT_BYTES, size);
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4820,
        crate::magic::operations::bs_string_append(
            e,
            crate::word_as(text),
            crate::word_as(TEXT_TEXTURES_IN_USE)
        )
    );
    let message = ni_pointer_get(e, text);
    console_print(e, &args![message]);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(text))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_a340,
        crate::forms::operations::tex_user_data_destruct(e, crate::word_as(map))
    );
    e.mem.free(text);
    e.mem.free(map);
    e.mem.free(path);
    true
}

// Typed from 005b6a30
pub fn dump_memory(e: &mut Engine, a: ScriptArgs) -> bool {
    let path = e.mem.alloc(0x200);
    let heap_dump = e.mem.alloc(0x18);
    e.mem.set_u8(path, 0);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(path + 1), 0u32, 0x1ffu32)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_dd50,
        crate::dispatch::forward::bipedanim_forward_to_member_strncpy_s(
            e,
            crate::word_as(path),
            crate::word_as(DEFAULT_MEM_STATS),
            0x1ffu32
        )
    );
    if !a.parse(e, &[path]) {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_dd50,
            crate::dispatch::forward::bipedanim_forward_to_member_strncpy_s(
                e,
                crate::word_as(path),
                crate::word_as(DEFAULT_MEM_STATS),
                0x1ffu32
            )
        );
    }
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0087_83c0,
        crate::main_unit::misc_018::fn_008783c0(e, crate::word_as(heap_dump), crate::word_as(path))
    );

    let output = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1020,
        crate::draw_f::memory::memory_manager(e)
    )
    .addr();
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_47c0,
        crate::bs_core::heap_lookup::fn_00aa47c0(
            e,
            crate::word_as(output),
            crate::word_as(heap_dump),
            crate::word_as(1u32)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0087_84d0,
        crate::save::memory::fn_008784d0(e, crate::word_as(heap_dump))
    );
    e.mem.free(heap_dump);
    e.mem.free(path);
    true
}

// Typed from 005b6b50
pub fn script_output_archive_profile(e: &mut Engine, a: ScriptArgs) -> bool {
    let path = e.mem.alloc(0x200);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(path),
            0x200u32,
            crate::word_as(DEFAULT_ARCHIVE_PROFILE)
        )
    );
    if !a.parse(e, &[path]) {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(path),
                0x200u32,
                crate::word_as(DEFAULT_ARCHIVE_PROFILE)
            )
        );
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_12f0,
        crate::forms::component_members::find_substring(
            e,
            crate::word_as(path),
            crate::word_as(EXTENSION_TXT)
        )
    ) == 0
    {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(path),
                0x200u32,
                crate::word_as(EXTENSION_TXT)
            )
        );
    }
    if engine_core::typed_call!(crate::archives::FAMILY, 0x00af_4390, crate::archives::settings::profiling(e); words path)
    {
        console_print(e, &args![MSG_ARCHIVE_PROFILE_OUTPUT, path]);
    } else {
        console_print(e, &args![MSG_ARCHIVE_PROFILE_DISABLED]);
    }
    e.mem.free(path);
    true
}

// Typed from 005b6c50
pub fn refresh_singletons(e: &mut Engine) -> bool {
    for preferences in [false, true] {
        let singleton = ini_collection(e, preferences);
        let plus_4 = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, singleton)
        );
        let singleton = ini_collection(e, preferences);
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005e_01b0,
            crate::scripts::components::tesscriptfunctions_test_setting_step(
                e,
                crate::word_as(singleton),
                crate::word_as(plus_4)
            )
        );
    }
    true
}

// Typed from 005b6d40
pub fn script_toggle_map_markers_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([visible, travel, skip_hidden]) = a.parse_into(e, [1, 1, 1]) else {
        return false;
    };
    let handler = e.global::<u32>(DATA_HANDLER);
    let mut world_node = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(handler))
    )
    .addr();
    while world_node != 0 && !list_is_empty(e, world_node) {
        let world = node_item(e, world_node);
        world_node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, world_node));
        let markers = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_82a0, crate::cell_refs::world_terrain::build_map_marker_list(e, crate::word_as(world), crate::word_as(0u32)); registers world, 0u32).u32();
        if markers == 0 {
            continue;
        }
        while !list_is_empty(e, markers) {
            let marker = node_item(e, markers);
            engine_core::typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(markers))
            );
            let data = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9060,
                crate::cell_refs::reference_streams::tes_object_refr_get_map_marker_data(
                    e,
                    crate::word_as(marker)
                )
            ))
            .u32();
            if skip_hidden != 0
                && engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_8f10,
                    crate::cell_refs::operations::map_marker_data_get_hidden(
                        e,
                        crate::word_as(data)
                    )
                )
            {
                continue;
            }
            if visible == 0 {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_de40, crate::cell_refs::components::map_marker_data_set_visible(e, crate::word_as(data), false); words data, 0u32);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_de80, crate::cell_refs::components::map_marker_data_set_travel_loc(e, crate::word_as(data), false); words data, 0u32);
            } else {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_de40, crate::cell_refs::components::map_marker_data_set_visible(e, crate::word_as(data), true); words data, 1u32);
                if !engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_8ef0,
                    crate::cell_refs::operations::map_marker_data_get_travel_loc(
                        e,
                        crate::word_as(data)
                    )
                ) {
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_de80, crate::cell_refs::components::map_marker_data_set_travel_loc(e, crate::word_as(data), crate::word_as(travel != 0)); words data, travel != 0);
                }
            }
            e.vcall(marker, 0x48, &args![0x8000_0000u32]);
        }
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(markers), 1u32)
        );
    }
    let tls = e.tls();
    if e.mem.u8(tls + TLS_ECHO) != 0 {
        let state = if (visible as i32) > 0 {
            TEXT_SHOWN
        } else {
            TEXT_HIDDEN
        };
        console_print(e, &args![MSG_MAP_MARKERS, state]);
    }
    true
}

// Typed from 005b72f0
pub fn reload_ini_files(e: &mut Engine) -> bool {
    for (name_pointer, preferences) in [
        (FALLOUT_INI_NAME, false),
        (CUSTOM_INI_NAME, false),
        (FALLOUT_PREFS_INI_NAME, true),
    ] {
        let name = e.global::<u32>(name_pointer);
        if name != 0 {
            e.with_stack(0x104, |e, path| {
                let directory = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004d_c110,
                    crate::cell_refs::fields::renderer_return_constant_1(e)
                );
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(path),
                        0x104u32,
                        crate::word_as(directory)
                    )
                );
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(path),
                        0x104u32,
                        crate::word_as(name)
                    )
                );
                let collection = ini_collection(e, preferences);
                engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x005e_0200,
                    crate::scripts::command_queries::guarded_step(
                        e,
                        crate::word_as(collection),
                        crate::word_as(path)
                    )
                );
            });
        }
    }
    console_print(e, &args![MSG_INI_REFRESHED]);
    true
}

// Typed from 005b7490
pub fn script_reload_current_climate(e: &mut Engine) -> bool {
    let sky = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0046_dd00,
        crate::game_update::cell_frame::sky_instance(e)
    );
    let climate = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sky));
    if reload_form_from_file(e, climate) {
        let sky = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0046_dd00,
            crate::game_update::cell_frame::sky_instance(e)
        );
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_c8f0,
            crate::sky::state::set_climate(e, crate::word_as(sky), crate::word_as(climate), true)
        );
    }
    true
}

// Typed from 005b7520
pub fn reload_weather(e: &mut Engine) -> bool {
    let sky = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0046_dd00,
        crate::game_update::cell_frame::sky_instance(e)
    );
    let weather = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(sky))
    );
    reload_form_from_file(e, weather);
    true
}

// Typed from 005b7590
pub fn set_weather(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([weather, override_flag]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    let sky = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0046_dd00,
        crate::game_update::cell_frame::sky_instance(e)
    );
    if engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(sky))
    ) != 0
    {
        if override_flag != 0 {
            e.mem.set_u32(sky + SKY_OVERRIDE_WEATHER, weather);
        } else {
            e.mem.set_u32(sky + SKY_DEFAULT_WEATHER, weather);
            let player = player(e).addr();
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0093_a7a0,
                crate::ai::records::set_player_character_p_occupied_region(
                    e,
                    crate::word_as(player),
                    engine_core::Ptr::new(0)
                )
            );
        }
        if !echo_enabled(e) {
            engine_core::typed_call!(
                crate::sky::FAMILY,
                0x0063_e860,
                crate::sky::state::accelerate(e, sky, true)
            );
        }
    } else {
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_d0e0,
            crate::sky::state::force_weather(e, sky, weather, override_flag != 0)
        );
    }
    true
}

// Typed from 005b78a0
pub fn toggle_seen_data(e: &mut Engine) -> bool {
    let node = new_ni_node(e);
    let player = player(e).addr();
    let parent_cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    );
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(parent_cell))
    ) {
        let seen = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0055_5bc0,
            crate::extra_data::more_setters::seen_data_at_28(e, crate::word_as(parent_cell))
        );
        if seen != 0 {
            let position = e.vcall(player, PLAYER_POSITION_SLOT, &args![]).u32();
            let z = e.mem.f32(position + 8);
            with_point(e, 0.0, 0.0, z, |e, point| {
                e.vcall(seen, SEEN_DATA_DRAW_SLOT, &args![node, point, 1u32]);
            });
            let rotation = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_5ad0,
                crate::cell_refs::reference_streams::tesobjectcell_query_cell_is_interior(
                    e,
                    crate::word_as(parent_cell)
                )
            ))
            .f64();
            let angle = (x87_step(rotation) * e.global::<f64>(DOUBLE_MINUS_ONE)).single();
            if f64::from(angle) != e.global::<f64>(DOUBLE_ZERO) {
                e.with_stack(36, |e, matrix| {
                    let identity = e.mem.bytes(IDENTITY_MATRIX, 36);
                    e.mem.write(matrix.addr(), &identity);
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_0c90,
                        crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                            e,
                            crate::word_as(matrix),
                            crate::word_as(angle)
                        )
                    );
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_fa80,
                        crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                            e,
                            crate::word_as(node),
                            matrix
                        )
                    );
                });
            }
        }
    } else {
        let mut outer = 0u32;
        while outer < grids_to_load(e) {
            let mut inner = 0u32;
            while inner < grids_to_load(e) {
                let tes = e.global::<u32>(TES_SINGLETON);
                let slot = e
                    .call(TES_GET_GRID_CELL_SLOT, &args![tes, outer, inner])
                    .u32();
                let cell = e.mem.u32(slot);
                let seen = if cell != 0 {
                    engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0055_5bc0,
                        crate::extra_data::more_setters::seen_data_at_28(e, crate::word_as(cell))
                    )
                } else {
                    0
                };
                if seen != 0 {
                    let position = e.vcall(player, PLAYER_POSITION_SLOT, &args![]).u32();
                    let z = e.mem.f32(position + 8);
                    let y = engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x0054_4c60,
                        crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
                    );
                    let y = float_from_int(y.wrapping_shl(12));
                    let x = engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x0054_4c30,
                        crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
                    );
                    let x = float_from_int(x.wrapping_shl(12));
                    with_point(e, x, y, z, |e, point| {
                        e.vcall(seen, SEEN_DATA_DRAW_SLOT, &args![node, point, 1u32]);
                    });
                }
                inner += 1;
            }
            outer += 1;
        }
    }
    show_debug_node(e, node);
    true
}

// Typed from 005b7b40
pub fn script_test_local_map(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([use_seen_values]) = a.parse_into(e, [0]) else {
        return false;
    };
    let node = new_ni_node(e);
    let player = player(e).addr();

    let position = e.mem.alloc(12);
    let source = e.vcall(player, PLAYER_POSITION_SLOT, &args![]).u32();
    for i in 0..3 {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(position + 4 * i, word);
    }
    let raised =
        (x87_step(f64::from(e.mem.f32(position + 8))) + e.global::<f64>(DOUBLE_TEN)).single();
    e.mem.set_f32(position + 8, raised);

    let grid = grids_to_load(e) as i32;
    let frame = LocalMapFrame {
        node,
        use_seen_values: use_seen_values != 0,
        player,
        position,
        grid,
        extent: LOCAL_MAP_TILE_SIZE.wrapping_mul(grid),
        scale: engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0087_9d90,
            crate::dispatch::misc_018::fn_00879d90(e)
        ),
    };
    let mut index = 0i32;
    while index < grid.wrapping_mul(grid) {
        local_map_tile(e, &frame, index);
        index += 1;
    }

    let marker_centre = e.mem.alloc(12);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, marker_centre));
    let source = e.vcall(player, PLAYER_POSITION_SLOT, &args![]).u32();
    let player_position = e.mem.alloc(12);
    for i in 0..3 {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(player_position + 4 * i, word);
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d10,
        crate::cell_refs::reference_streams::tes_object_refr_get_interior(
            e,
            crate::word_as(player)
        )
    ))
    .bool()
    {
        let adjusted = e.mem.alloc(12);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, adjusted));
        let source = e.vcall(player, PLAYER_POSITION_SLOT, &args![]).u32();
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_5b10,
            crate::cell_refs::reference_queries::tes_object_cell_adjust_coord_for_north_rotation(
                e,
                crate::word_as(cell),
                crate::word_as(source),
                crate::word_as(adjusted),
                crate::word_as(1u32)
            )
        ; words cell, source, adjusted, 1u32);
        let adjusted_x = e.mem.f32(adjusted);
        let cell_x = (float_to_int(e, adjusted_x).wrapping_sub(0x800)) >> 12;
        let adjusted_y = e.mem.f32(adjusted + 4);
        let cell_y = (float_to_int(e, adjusted_y).wrapping_sub(0x800)) >> 12;
        let centre = make_point(
            e,
            float_from_int(cell_x.wrapping_shl(12).wrapping_add(0x1000)),
            float_from_int(cell_y.wrapping_shl(12).wrapping_add(0x1000)),
            0.0,
        );
        store_point_words(e, marker_centre, &centre);
        for i in 0..3 {
            let word = e.mem.u32(adjusted + 4 * i);
            e.mem.set_u32(player_position + 4 * i, word);
        }
        e.mem.free(adjusted);
    } else {
        let source = e.vcall(player, PLAYER_POSITION_SLOT, &args![]).u32();
        let source_x = e.mem.f32(source);
        let cell_x = float_to_int(e, source_x) >> 12;
        let source = e.vcall(player, PLAYER_POSITION_SLOT, &args![]).u32();
        let source_y = e.mem.f32(source + 4);
        let cell_y = float_to_int(e, source_y) >> 12;
        let centre = make_point(
            e,
            float_from_int(cell_x.wrapping_shl(12).wrapping_add(0x800)),
            float_from_int(cell_y.wrapping_shl(12).wrapping_add(0x800)),
            0.0,
        );
        store_point_words(e, marker_centre, &centre);
    }
    e.mem.set_f32(player_position + 8, 0.0);

    let offset = e.mem.alloc(12);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(player_position),
            crate::word_as(offset),
            crate::word_as(marker_centre)
        )
    );
    let unit = (x87_step(f64::from(LOCAL_MAP_TILE_SIZE)) / e.global::<f64>(DOUBLE_4096)).single();
    for i in 0..2 {
        let scaled = to_float(f64::from(e.mem.f32(offset + 4 * i)) * f64::from(unit));
        e.mem.set_f32(offset + 4 * i, scaled);
    }
    e.mem.set_f32(offset + 8, 0.0);
    let (marker_top, marker_right, marker_bottom) = (
        e.global::<f32>(MARKER_TOP_Y),
        e.global::<f32>(MARKER_RIGHT_X),
        e.global::<f32>(MARKER_BOTTOM),
    );
    let top = make_point(e, 0.0, marker_top, 1.0);
    let right = make_point(e, marker_right, marker_bottom, 1.0);
    let left = make_point(e, marker_bottom, marker_bottom, 1.0);
    let colour_block = e.mem.alloc(16);
    let red = e
        .call(
            NI_COLOR_A_CONSTRUCT,
            &args![colour_block, 1.0f32, 0.0f32, 0.0f32, 0.0f32],
        )
        .u32();
    let triangle = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_3570,
        crate::forms::impact_records::make_triangle(
            e,
            crate::word_as(top[0]),
            crate::word_as(top[1]),
            crate::word_as(top[2]),
            crate::word_as(right[0]),
            crate::word_as(right[1]),
            crate::word_as(right[2]),
            crate::word_as(left[0]),
            crate::word_as(left[1]),
            crate::word_as(left[2]),
            crate::word_as(red),
            crate::word_as(1u32)
        )
    ; words top[0], top[1], top[2], right[0], right[1], right[2], left[0], left[1], left[2], red, 1u32))
    .u32();
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(triangle), crate::word_as(offset))
    );
    e.with_stack(36, |e, matrix| {
        let identity = e.mem.bytes(IDENTITY_MATRIX, 36);
        e.mem.write(matrix.addr(), &identity);
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        );
        let north = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_5ad0,
            crate::cell_refs::reference_streams::tesobjectcell_query_cell_is_interior(
                e,
                crate::word_as(cell)
            )
        ))
        .f64();
        let data = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(player))
        );
        let angle = (x87_step(f64::from(e.mem.f32(data + 8))) + north).single();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(matrix),
                crate::word_as(angle)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(triangle),
                matrix
            )
        );
    });
    e.vcall(node, NODE_ATTACH_CHILD_SLOT, &args![triangle, 1u32]);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(position))
    );
    show_debug_node(e, node);
    for block in [
        position,
        marker_centre,
        player_position,
        offset,
        colour_block,
    ] {
        e.mem.free(block);
    }
    true
}

// Typed from 005b9070
pub fn script_test_code(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.parse_into(e, [0]).is_none() {
        return false;
    }
    e.with_stack(8, |e, outputs| {
        let size = outputs.addr() + 4;
        e.mem.set_f32(outputs.addr(), 0.0);
        e.mem.set_f32(size, 0.0);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_8bb0,
            crate::forms::run_004a8b00::fn_004a8bb0(
                e,
                crate::word_as(outputs),
                crate::word_as(size),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
        let bytes = e.mem.f32(size);
        let megabytes = (x87_step(f64::from(bytes)) / e.global::<f64>(DOUBLE_MEGABYTE)).single();
        e.mem.set_f32(size, megabytes);
        console_print(e, &args![MSG_LOADED_AREA_MEGABYTES, f64::from(megabytes)]);
    });
    true
}

// Typed from 005b9300
pub fn send_text_to_world(e: &mut Engine, a: ScriptArgs) -> bool {
    e.with_stack(0x204, |e, buffer| {
        if !a.parse(e, &[buffer.addr()]) {
            return false;
        }
        let tes = e.global::<u32>(TES_SINGLETON);
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_6b10,
            crate::game_update::tes_helpers::save_world(
                e,
                crate::word_as(tes),
                crate::word_as(buffer)
            )
        );
        true
    })
}

// Typed from 005b9640
pub fn script_toggle_collision_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if !a.this_obj.is_null() {
        let was_set = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0050_d4a0,
            crate::game_update::readers::flag_10(e, crate::word_as(a.this_obj))
        );
        let now_set = !was_set;
        engine_core::typed_call!(crate::pathing::FAMILY, 0x0069_3ef0, crate::pathing::navmesh_loadsave::info_flag_10(e, crate::word_as(a.this_obj), crate::word_as(u32::from(now_set))); words a.this_obj, u32::from(now_set));
        if echo_enabled(e) {
            let state = on_off(!now_set);
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(a.this_obj))
            );
            console_print(e, &args![MSG_REF_COLLISION, name, state]);
        }
    } else {
        let tes = e.global::<u32>(TES_SINGLETON);
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_6be0,
            crate::game_update::tes_helpers::toggle_world(e, crate::word_as(tes))
        );
        if echo_enabled(e) {
            let flag = (engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_6c70,
                crate::game_update::readers::world_flag(e)
            ) != 0);
            console_print(e, &args![MSG_COLLISION, on_off(!flag)]);
        }
    }
    true
}

// Typed from 005b98a0
pub fn script_toggle_detection_stats(e: &mut Engine, a: ScriptArgs) -> bool {
    let flag = e.global::<u8>(DETECTION_STATS_FLAG);
    e.set_global(DETECTION_STATS_FLAG, u8::from(flag == 0));
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    e.set_global(DETECTION_STATS_VALUE, value);
    if echo_enabled(e) {
        let state = on_off(e.global::<u8>(DETECTION_STATS_FLAG) != 0);
        console_print(e, &args![MSG_DETECTION_STATS, state]);
    }
    true
}

// Typed from 005b9950
pub fn script_set_target_refraction(e: &mut Engine, a: ScriptArgs) -> bool {
    if !engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_9b00,
        crate::scripts::methods::tesscriptfunctions_test_limit(e)
    ) {
        return true;
    }
    let Some([power]) = a.parse_into(e, [0.0f32.to_bits()]) else {
        return false;
    };
    let mut this_obj = a.this_obj;
    if this_obj.is_null() {
        this_obj = Ptr::new(player(e).addr());
    }
    let power = limit_unit(e, f32::from_bits(power));
    let enable = f64::from(power) > e.global::<f64>(DOUBLE_ZERO);
    let actor = e
        .call(
            DYNAMIC_CAST,
            &args![this_obj, 0u32, RTTI_TES_OBJECT_REFR, RTTI_ACTOR, 0u32],
        )
        .u32();
    if actor != 0 {
        e.vcall(actor, ACTOR_SET_REFRACTION_SLOT, &args![enable, power]);
    } else {
        let property = e
            .vcall(this_obj.addr(), REFR_GET_TARGET_SLOT, &args![])
            .u32();
        if property != 0 {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_8770,
                crate::shader::lighting_textures::set_refraction(
                    e,
                    crate::word_as(property),
                    0,
                    crate::word_as(0.0f32),
                    0,
                    crate::word_as(0.0f32),
                    0
                )
            );
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_8770,
                crate::shader::lighting_textures::set_refraction(
                    e,
                    crate::word_as(property),
                    0,
                    crate::word_as(0.0f32),
                    1,
                    crate::word_as(0.0f32),
                    0
                )
            );
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_8770,
                crate::shader::lighting_textures::set_refraction(
                    e,
                    crate::word_as(property),
                    crate::word_as(enable),
                    crate::word_as(power),
                    0,
                    crate::word_as(0.0f32),
                    0
                )
            );
        }
    }
    if echo_enabled(e) {
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this_obj))
        );
        console_print(e, &args![MSG_REFRACTION_SET, name, f64::from(power)]);
    }
    true
}

// Typed from 005b9b40
pub fn script_set_target_refraction_fire(e: &mut Engine, a: ScriptArgs) -> bool {
    if !engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_9b00,
        crate::scripts::methods::tesscriptfunctions_test_limit(e)
    ) {
        return true;
    }
    let Some([power, period]) = a.parse_into(e, [0.0f32.to_bits(), 0]) else {
        return false;
    };
    let actor = e
        .call(
            DYNAMIC_CAST,
            &args![a.this_obj, 0u32, RTTI_TES_OBJECT_REFR, RTTI_ACTOR, 0u32],
        )
        .u32();
    if actor == 0 {
        let power = limit_unit(e, f32::from_bits(power));
        let enable = f64::from(power) > e.global::<f64>(DOUBLE_ZERO);
        let property = e
            .vcall(a.this_obj.addr(), REFR_GET_TARGET_SLOT, &args![])
            .u32();
        if property != 0 {
            let fire_period = float_from_int(period as i32);
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_8770,
                crate::shader::lighting_textures::set_refraction(
                    e,
                    crate::word_as(property),
                    crate::word_as(enable),
                    crate::word_as(power),
                    1,
                    crate::word_as(fire_period),
                    0
                )
            );
            if echo_enabled(e) {
                let name = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_d520,
                    crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(a.this_obj))
                );
                console_print(
                    e,
                    &args![MSG_REFRACTION_FIRE_SET, name, f64::from(power), period],
                );
            }
        }
    }
    true
}

// Typed from 005b9c90
pub fn script_set_target_falloff(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        if echo_enabled(e) {
            console_print(e, &args![MSG_NO_REFERENCE]);
        }
        return true;
    }
    let scalar = e.global::<f32>(FLOAT_MINUS_ONE);
    e.with_stack(16, |e, colour| {
        let base = colour.addr();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0053_2f60,
            crate::forms::fallout_shared::multiply_four(
                e,
                crate::word_as(FALLOFF_BASE_COLOUR),
                crate::word_as(colour),
                crate::word_as(scalar)
            )
        );
        if !a.parse(e, &[base, base + 4, base + 8, base + 12]) {
            return false;
        }
        for channel in 0..4u32 {
            let address = base + 4 * channel;
            let value = e.mem.f32(address);
            if f64::from(value) == e.global::<f64>(DOUBLE_MINUS_ONE) {
                continue;
            }
            let is_angle = channel < 2;
            let upper = if is_angle {
                e.global::<f32>(FALLOFF_MAX_ANGLE)
            } else {
                1.0
            };
            let limited = engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(e, crate::word_as(value), crate::word_as(upper))
            );
            let mut result = engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(e, crate::word_as(limited), 0.0f32)
            );
            if is_angle {
                let factor = e.global::<f64>(DOUBLE_DEGREES_TO_RADIANS);
                let radians = (x87_step(f64::from(result)) * factor).single();
                result = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x005b_9e80,
                    crate::dispatch::forward::tesscriptfunctions_forward(
                        e,
                        crate::word_as(radians)
                    )
                );
            }
            e.mem.set_f32(address, result);
        }
        let property = e
            .vcall(a.this_obj.addr(), REFR_GET_TARGET_SLOT, &args![])
            .u32();
        if property != 0 {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_fa40,
                crate::shader::unlit::falloff_tree(e, property, base)
            );
        }
        true
    })
}

// Typed from 005b9ef0
pub fn set_image_space_value(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0.0f32.to_bits()]) else {
        return false;
    };
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004e_3270,
        crate::game_update::image_space::image_space_manager(e)
    );
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_9f50,
        crate::scripts::operations::tesscriptfunctions_invoke_image_space_array_get(
            e,
            crate::word_as(Ptr::<()>::new(manager)),
            crate::word_as(f32::from_bits(value))
        )
    );
    true
}

// Typed from 005ba5d0
pub fn script_set_vel_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([axis, value]) = a.parse_into(e, [0, 0.0f32.to_bits()]) else {
        return false;
    };
    if !a.this_obj.is_null() {
        with_point(e, 0.0, 0.0, 0.0, |e, vector| {
            match axis.to_le_bytes()[0] {
                b'X' => e.mem.set_u32(vector, value),
                b'Y' => e.mem.set_u32(vector + 4, value),
                b'Z' => e.mem.set_u32(vector + 8, value),
                _ => {}
            }
            let target = e
                .vcall(a.this_obj.addr(), REFR_GET_TARGET_SLOT, &args![])
                .u32();
            engine_core::typed_call!(
                crate::env::FAMILY,
                0x0062_b8d0,
                crate::env::velocity::change_linear(
                    e,
                    crate::word_as(target),
                    crate::word_as(vector),
                    true
                )
            );
        });
    }
    true
}

// Typed from 005ba7c0
pub fn select_debug_text(e: &mut Engine, a: ScriptArgs) -> bool {
    e.with_stack(0x200, |e, name| {
        e.with_stack(4, |e, value| {
            if !a.parse(e, &[name.addr(), value.addr()]) {
                return false;
            }
            let table = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005b_a8d0,
                crate::scripts::methods::tesscriptfunctions_read_global(e)
            );
            if e.mem.u8(name.addr()) == 0 {
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0080_2880,
                    crate::dispatch::unplaced_b_g1::vats_camera::debug_table_list_names(
                        e,
                        Ptr::new(table),
                        CONSOLE_PRINT
                    )
                );
            } else {
                let value = e.mem.u32(value.addr());
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0080_29c0,
                    crate::dispatch::operations::test_offset(
                        e,
                        crate::word_as(table),
                        crate::word_as(name),
                        crate::word_as(value)
                    )
                );
                e.with_stack(0x104, |e, path| {
                    let directory = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004d_c110,
                        crate::cell_refs::fields::renderer_return_constant_1(e)
                    );
                    engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d30,
                        crate::crt::game_wrappers::strcpy_s(
                            e,
                            crate::word_as(path),
                            0x104u32,
                            crate::word_as(directory)
                        )
                    );
                    engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            crate::word_as(path),
                            0x104u32,
                            crate::word_as(TEXT_CUSTOM_INI)
                        )
                    );
                    e.call(
                        WRITE_PRIVATE_PROFILE_STRING,
                        &args![TEXT_SECTION_DISPLAY, TEXT_KEY_DEBUG_TEXT, name, path],
                    );
                });
            }
            true
        })
    })
}

// Typed from 005ba8f0
pub fn show_reference_graph(e: &mut Engine, a: ScriptArgs) -> bool {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_ac80,
        crate::scripts::fields::tesscriptfunctions_write_scene_graph_callback_global(
            e,
            crate::word_as(SCENE_GRAPH_CALLBACK)
        )
    );
    let object = if a.this_obj.is_null() {
        0
    } else {
        e.vcall(a.this_obj.addr(), REFR_GET_TARGET_SLOT, &args![])
            .u32()
    };
    if object == 0 {
        let window = new_scene_graph_window(e, |e| {
            let world = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_c670,
                crate::game_update::readers::world_root(e)
            );
            (TITLE_WORLD, world)
        });
        add_interface_scenes(e, window, TITLE_MENU_OBJECT_3D);
        if engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, 3u32)
        ) != 0
        {
            let object = engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x0045_0b80,
                crate::multibound::getters::shadow_scene_node(e, 3u32)
            );
            scene_graph_add(e, window, object, TITLE_MENU_PLAYER_3D);
        }
        add_splatter_scene(e, window);
        return true;
    }
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(a.this_obj))
    );
    let player = e.global::<u32>(PLAYER);
    if a.this_obj.addr() == player {
        let window = new_scene_graph_window(e, |e| {
            let player = e.global::<u32>(PLAYER);
            let third = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x004e_af60,
                crate::game_update::readers::third_person(e, crate::word_as(player))
            );
            let title = if third != 0 {
                TITLE_PLAYER_THIRD_PERSON
            } else {
                TITLE_PLAYER_FIRST_PERSON
            };
            let root = e
                .vcall(a.this_obj.addr(), REFR_GET_TARGET_SLOT, &args![])
                .u32();
            (title, root)
        });
        let player = e.global::<u32>(PLAYER);
        let third = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004e_af60,
            crate::game_update::readers::third_person(e, crate::word_as(player))
        );
        let title = if third != 0 {
            TITLE_PLAYER_FIRST_PERSON
        } else {
            TITLE_PLAYER_THIRD_PERSON
        };
        let player = e.global::<u32>(PLAYER);
        let third = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004e_af60,
            crate::game_update::readers::third_person(e, crate::word_as(player))
        );
        let player = e.global::<u32>(PLAYER);
        let other = e
            .call(PLAYER_GET_PERSON_OBJECT, &args![player, u32::from(third)])
            .u32();
        scene_graph_add(e, window, other, title);
        let player = e.global::<u32>(PLAYER);
        if engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_0f80,
            crate::animation::anim_object::player_pointer_at_69c(e, crate::word_as(player))
        )
        .addr()
            != 0
        {
            let player = e.global::<u32>(PLAYER);
            let menu = engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_0f80,
                crate::animation::anim_object::player_pointer_at_69c(e, crate::word_as(player))
            )
            .addr();
            scene_graph_add(e, window, menu, TITLE_PLAYER_INVENTORY_MENU);
        }
    } else {
        new_scene_graph_window(e, |e| {
            let root = e
                .vcall(a.this_obj.addr(), REFR_GET_TARGET_SLOT, &args![])
                .u32();
            (name, root)
        });
    }
    true
}

// Typed from 005bac90
pub fn show_world_graph(e: &mut Engine, a: ScriptArgs) -> bool {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_ac80,
        crate::scripts::fields::tesscriptfunctions_write_scene_graph_callback_global(
            e,
            crate::word_as(SCENE_GRAPH_CALLBACK)
        )
    );
    let window = new_scene_graph_window(e, |e| {
        let world = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_c670,
            crate::game_update::readers::world_root(e)
        );
        (TITLE_WORLD, world)
    });
    if !a.this_obj.is_null() {
        let object = e
            .vcall(a.this_obj.addr(), REFR_GET_TARGET_SLOT, &args![])
            .u32();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_65a0,
            crate::forms::run_004d61b0::fn_004d65a0(
                e,
                crate::word_as(window),
                crate::word_as(object)
            )
        );
    }
    add_interface_scenes(e, window, TITLE_RENDERED_MENU_3D);
    add_splatter_scene(e, window);
    true
}

// Typed from 005bade0
pub fn script_show_viewer_strings_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let has_object = !a.this_obj.is_null()
        && e.vcall(a.this_obj.addr(), REFR_GET_TARGET_SLOT, &args![])
            .u32()
            != 0;
    if !has_object {
        console_print(e, &args![MSG_VIEWER_NEEDS_REFERENCE]);
        return true;
    }
    let mut object = e
        .vcall(a.this_obj.addr(), REFR_GET_TARGET_SLOT, &args![])
        .u32();
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x10u32)
    )
    .addr();
    let collector = if block != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_9100,
            crate::forms::operations::construct_4(e, crate::word_as(block), 0u32, 1u32)
        )
        .addr()
    } else {
        0
    };
    if object != 0 && e.vcall(object, OBJECT_IS_NODE_SLOT, &args![]).u32() != 0 {
        let node = object;
        object = 0;
        let mut index = 0u32;
        while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(node)); registers node).u32() && object == 0 {
            object = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(index))).addr();
            index += 1;
        }
    }
    if object == 0 {
        console_print(e, &args![MSG_VIEWER_NODE_WITHOUT_CHILDREN]);
        return true;
    }
    e.vcall(object, OBJECT_COLLECT_STRINGS_SLOT, &args![collector]);
    print_collected_strings(e, collector);
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0068_38b0,
        crate::dispatch::scene::collision_word(e, crate::word_as(object))
    ) != 0
    {
        let attached = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0068_38b0,
            crate::dispatch::scene::collision_word(e, crate::word_as(object))
        );
        let converted = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3270,
            crate::dispatch::scene::cast_if(
                e,
                crate::word_as(COLLISION_OBJECT_TYPE),
                crate::word_as(attached)
            )
        );
        if converted != 0 {
            let target = engine_core::typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_a820,
                crate::distant_terrain::runs::held_at_10(e, crate::word_as(converted))
            );
            e.vcall(target, OBJECT_COLLECT_STRINGS_SLOT, &args![collector]);
            print_collected_strings(e, collector);
        }
    }
    if collector != 0 {
        e.vcall(collector, 0, &args![1u32]);
    }
    true
}

// Typed from 005bb030
pub fn script_toggle_lod_land_function(e: &mut Engine, a: ScriptArgs) -> bool {
    e.with_stack(0x200, |e, text| {
        let text = text.addr();
        if a.param_info != 0 && !a.parse(e, &[text]) {
            return false;
        }
        let tes = e.global::<u32>(TES_SINGLETON);
        let world_space = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(tes))
        );
        let terrain = e
            .call(WORLD_SPACE_GET_TERRAIN_MANAGER, &args![world_space])
            .u32();
        if terrain == 0 {
            return true;
        }
        let (mut objects, mut trees, mut land, mut water) = (false, false, false, false);
        if e.mem.u8(text) == 0 || text_is(e, text, TEXT_ALL) {
            console_print(e, &args![MSG_TOGGLING_ALL_LOD]);
            objects = true;
            trees = true;
            land = true;
            water = true;
        }
        if text_is(e, text, TEXT_WATER) {
            console_print(e, &args![MSG_TOGGLING_WATER]);
            water = true;
        }
        if text_is(e, text, TEXT_LAND) {
            console_print(e, &args![MSG_TOGGLING_LAND]);
            land = true;
        }
        if text_is(e, text, TEXT_TREES) {
            console_print(e, &args![MSG_TOGGLING_TREES]);
            trees = true;
        }
        if text_is(e, text, TEXT_OBJECTS) || text_is(e, text, TEXT_BUILDINGS) {
            console_print(e, &args![MSG_TOGGLING_OBJECTS]);
            objects = true;
        }
        if !(water || land || trees || objects) {
            console_print(e, &args![MSG_LOD_INVALID_PARAMETER]);
            return true;
        }
        toggle_lod_object(e, terrain, LOD_TREES_OBJECT, trees);
        toggle_lod_object(e, terrain, LOD_LAND_OBJECT, land);
        toggle_lod_object(e, terrain, LOD_OBJECTS_OBJECT, objects);
        toggle_lod_object(e, terrain, LOD_WATER_OBJECT, water);
        true
    })
}

// Typed from 005bb390
pub fn script_set_lod_object_distance_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let (near, far) = if a.param_info == 0 {
        (0, 0)
    } else {
        let Some([near, far]) = a.parse_into(e, [0, 0]) else {
            return false;
        };
        (near, far)
    };
    let tes = e.global::<u32>(TES_SINGLETON);
    let world_space = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(tes))
    );
    let terrain = e
        .call(WORLD_SPACE_GET_TERRAIN_MANAGER, &args![world_space])
        .u32();
    if terrain == 0 {
        return true;
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_d780,
        crate::cell_refs::lifecycle::teswater_query_setting_store_float(
            e,
            crate::word_as(SETTING_LOD_DISTANCE_NEAR),
            crate::word_as(near)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_d780,
        crate::cell_refs::lifecycle::teswater_query_setting_store_float(
            e,
            crate::word_as(SETTING_LOD_DISTANCE_FAR),
            crate::word_as(far)
        )
    );
    let singleton = e.global::<u32>(MAIN_SINGLETON);
    if engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_b4d0,
        crate::scripts::fields::tesscriptfunctions_read_u8_at_6(
            e,
            crate::word_as(Ptr::<()>::new(singleton))
        )
    ) != 0
    {
        let world = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_c670,
            crate::game_update::readers::world_root(e)
        );
        let cell = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0055_8310,
            crate::game_update::readers::first_child(e, crate::word_as(world))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(cell))
        );
    } else {
        let player = e.global::<u32>(PLAYER);
        e.vcall(player, PLAYER_POSITION_SLOT, &args![]);
    }
    let player = e.global::<u32>(PLAYER);
    let position = e.vcall(player, PLAYER_POSITION_SLOT, &args![]).u32();
    engine_core::typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_ca90,
        crate::distant_terrain::terrain_manager::update(
            e,
            crate::word_as(terrain),
            crate::word_as(position),
            1u32
        )
    );
    true
}

// Typed from 005bb570
pub fn set_timed_object(e: &mut Engine, a: ScriptArgs) -> bool {
    let default = e.global::<u32>(DEFAULT_INTERFACE_SECONDS);
    let Some([value, _, _, _]) = a.parse_into(e, [default, 0, 0, 0]) else {
        return false;
    };
    if !a.this_obj.is_null()
        && e.vcall(a.this_obj.addr(), REFR_GET_TARGET_SLOT, &args![])
            .u32()
            != 0
    {
        let ticks = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, f64::from(f32::from_bits(value)))
        ))
        .u32();
        let target = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5910,
            crate::interface::interface_cpp::fn_00705910(e)
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0080_0ac0,
            crate::dispatch::unplaced_b_g1::vats_camera::vats_set_target(
                e,
                Ptr::new(target),
                a.this_obj.addr(),
                ticks,
                0u8
            )
        );
        set_interface_object_word(e, 0);
    }
    true
}

// Typed from 005bb610
pub fn set_interface_object(e: &mut Engine, a: ScriptArgs) -> bool {
    let default = e.global::<u32>(DEFAULT_INTERFACE_SECONDS);
    if a.parse_into(e, [default, 0, 0, 0]).is_none() {
        return false;
    }
    if !a.this_obj.is_null()
        && e.vcall(a.this_obj.addr(), REFR_GET_TARGET_SLOT, &args![])
            .u32()
            != 0
    {
        let target = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5910,
            crate::interface::interface_cpp::fn_00705910(e)
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0080_0d50,
            crate::dispatch::unplaced_b_g1::vats_camera::vats_add_actor(
                e,
                Ptr::new(target),
                a.this_obj
            )
        );
        let target = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5910,
            crate::interface::interface_cpp::fn_00705910(e)
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0080_0e50,
            crate::dispatch::unplaced_b_g1::vats_camera::vats_select_actor(
                e,
                Ptr::new(target),
                a.this_obj
            )
        );
        set_interface_object_word(e, 1);
    }
    true
}

// Typed from 005bb6c0
pub fn clear_interface_object(e: &mut Engine, a: ScriptArgs) -> bool {
    let default = e.global::<u32>(DEFAULT_INTERFACE_SECONDS);
    if a.parse_into(e, [default, 0, 0, 0]).is_none() {
        return false;
    }
    if !a.this_obj.is_null()
        && e.vcall(a.this_obj.addr(), REFR_GET_TARGET_SLOT, &args![])
            .u32()
            != 0
    {
        let target = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5910,
            crate::interface::interface_cpp::fn_00705910(e)
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0080_0ac0,
            crate::dispatch::unplaced_b_g1::vats_camera::vats_set_target(
                e,
                Ptr::new(target),
                0u32,
                0u32,
                0u8
            )
        );
        let target = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5910,
            crate::interface::interface_cpp::fn_00705910(e)
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0080_0ed0,
            crate::dispatch::object_callbacks::update_set_pointer(e, crate::word_as(target))
        );
        set_interface_object_word(e, 0);
    }
    true
}

// Typed from 005bb770
pub fn set_interface_floats(e: &mut Engine, a: ScriptArgs) -> bool {
    let defaults = [
        e.global::<u32>(DEFAULT_INTERFACE_DURATION),
        e.global::<u32>(DEFAULT_INTERFACE_AMPLITUDE),
        e.global::<u32>(DEFAULT_INTERFACE_FREQUENCY),
        0,
    ];
    let Some([first, second, third, _]) = a.parse_into(e, defaults) else {
        return false;
    };
    let target = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_5950,
        crate::interface::interface_cpp::fn_00705950(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_7880,
        crate::interface::control::update_offset(
            e,
            crate::word_as(target),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(third)
        )
    );
    true
}

// Typed from 005bb870
pub fn set_float_setting(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    let address = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(INTERFACE_FLOAT_SETTING))
    );
    e.mem.set_f32(address, f32::from_bits(value));
    true
}

// Typed from 005bb8c0
pub fn toggle_debug_marker(e: &mut Engine, a: ScriptArgs) -> bool {
    let unset = e.global::<u32>(FLOAT_MINUS_ONE);
    let Some([first, second]) = a.parse_into(e, [unset, unset]) else {
        return false;
    };
    let zero = e.global::<f64>(DOUBLE_ZERO);
    let (first_value, second_value) = (
        f64::from(f32::from_bits(first)),
        f64::from(f32::from_bits(second)),
    );

    let above = |value: f64| value > zero || value.is_nan();
    if above(first_value) || above(second_value) {
        e.set_global(DEBUG_MARKER_ENABLED, 1u8);
    } else {
        let flag = e.global::<u8>(DEBUG_MARKER_ENABLED);
        e.set_global(DEBUG_MARKER_ENABLED, u8::from(flag == 0));
    }
    let object = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    let vector = e.with_stack(12, |e, vector| {
        typed_call!(crate::render::FAMILY,0x005b_b9b0,crate::render::passes::camera_position(e,object,vector.addr()); inline);
        read_vector(e, vector.addr())
    });
    let flag = e.global::<u8>(DEBUG_MARKER_ENABLED);
    let object = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b5_a8c0,
        crate::shader::projection::unused(
            e,
            crate::word_as(object),
            crate::word_as(u32::from(flag)),
            crate::word_as(vector[0]),
            crate::word_as(vector[1]),
            crate::word_as(vector[2]),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    true
}

// Typed from 005bb9e0
pub fn create_marker(e: &mut Engine, a: ScriptArgs) -> bool {
    e.with_stack(8, |e, point| {
        let point = point.addr();
        let unset = e.global::<f32>(FLOAT_MINUS_ONE);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_2dc0, crate::dispatch::math::point2_new(e, crate::word_as(point), crate::word_as(unset), crate::word_as(unset)));
        if !a.parse(e, &[point + 4, point]) {
            return false;
        }
        let (x, y) = (e.mem.f32(point), e.mem.f32(point + 4));
        let zero = e.global::<f64>(DOUBLE_ZERO);
        if f64::from(x) == zero || f64::from(y) == zero {
            let object = engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, 0u32));
            let list = engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_4b30, crate::multibound::getters::portal_graph(e, crate::word_as(object)));
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x005b_bc10, crate::dispatch::forward::tesscriptfunctions_forward_to_member(e, crate::word_as(Ptr::<()>::new(list))));
            return true;
        }
        let default = e.global::<f32>(DEFAULT_MARKER_SIZE);
        if f64::from(x) <= zero {
            e.mem.set_f32(point, default);
        }
        if f64::from(y) <= zero {
            e.mem.set_f32(point + 4, default);
        }
        let object = engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, 0u32));
        e.with_stack(12, |e, position| {
            typed_call!(crate::render::FAMILY,0x005b_b9b0,crate::render::passes::camera_position(e,object,position.addr()); inline);
            let world = engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_c670, crate::game_update::readers::world_root(e));
            let animation = engine_core::typed_call!(crate::multibound::FAMILY, 0x0066_29f0, crate::multibound::getters::multibound_of(e, crate::word_as(world)));
            let source = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1130, crate::forms::unplaced_members::member_68(e, crate::word_as(animation)));
            e.with_stack(36, |e, matrix| {
                copy_matrix(e, source, matrix.addr());
                e.with_stack(36, |e, rotation| {
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
                    let angle = e.global::<f32>(FLOAT_HALF_PI);
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_0c90, crate::cell_refs::bgsdecalmanager::fn_004a0c90(e, crate::word_as(rotation), crate::word_as(angle)));
                    e.with_stack(36, |e, product| {
                        let result = e
                            .call(NI_MATRIX_MULTIPLY, &args![matrix, product, rotation])
                            .u32();
                        copy_matrix(e, result, matrix.addr());
                    });
                });
                let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0xfcu32));
                let created = if block != 0 {
                    typed_call!(crate::cell_refs::FAMILY, 0x004a_5ff0, crate::cell_refs::reference_lifecycle::ni_object_construct(e, crate::word_as(block), crate::word_as(position), crate::word_as(point), matrix)).addr()
                } else {
                    0
                };
                e.with_stack(4, |e, held| {
                    engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(held), crate::word_as(created)));
                    let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, held));
                    let owner = engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, 0u32));
                    let list = engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_4b30, crate::multibound::getters::portal_graph(e, crate::word_as(owner)));
                    engine_core::typed_call!(crate::multibound::FAMILY,0x00c5_ae70,crate::multibound::portals::add_occluder(e,crate::word_as(list),crate::word_as(object)));
                    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(held)));
                });
            });
        });
        true
    })
}

// Typed from 005bbc50
pub fn script_set_global_radial_blur(e: &mut Engine, a: ScriptArgs) -> bool {
    let instance = e.global::<u32>(RADIAL_BLUR_INSTANCE);
    if instance != 0 {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0052_93f0, crate::cell_refs::scene_effects::image_space_modifier_instance_stop(e, crate::word_as(instance)); registers instance);
        e.set_global(RADIAL_BLUR_INSTANCE, 0u32);
    }
    let Some([strength, ramp_up, start, ramp_down, down_start]) = a.parse_into(e, [0; 5]) else {
        if echo_enabled(e) {
            console_print(e, &args![MSG_SET_GLOBAL_RADIAL_BLUR_USAGE]);
        }
        return false;
    };
    let instance = e.with_stack(8, |e, point| {
        let half = e.global::<f32>(FLOAT_HALF);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_2dc0,
            crate::dispatch::math::point2_new(
                e,
                crate::word_as(point),
                crate::word_as(half),
                crate::word_as(half)
            )
        );
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_a440,
            crate::cell_refs::reference_queries::rb_trigger(
                e,
                crate::word_as(strength),
                crate::word_as(ramp_up),
                crate::word_as(start),
                crate::word_as(ramp_down),
                crate::word_as(down_start),
                crate::word_as(point),
                crate::word_as(0.0f32)
            )
        ))
        .u32()
    });
    e.set_global(RADIAL_BLUR_INSTANCE, instance);
    if instance != 0 {
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005b_bd60, crate::scripts::methods::tesscriptfunctions_clear_offset(e, crate::word_as(Ptr::<()>::new(instance)), crate::word_as(1u8)); words Ptr::<()>::new(instance), 1u8);
    }
    true
}

// Typed from 005bbe10
pub fn toggle_actor_processing(e: &mut Engine, a: ScriptArgs) -> bool {
    let actor = cast_to_actor(e, a.this_obj);
    if actor != 0 {
        let flag = e.mem.u8(actor + ACTOR_AI_FLAG);
        e.mem.set_u8(actor + ACTOR_AI_FLAG, u8::from(flag == 0));
        print_actor_processing(e, actor);
    }
    true
}

// Typed from 005bbec0
pub fn query_actor_processing(e: &mut Engine, a: ScriptArgs) -> bool {
    let actor = cast_to_actor(e, a.this_obj);
    if actor != 0 {
        let flag = e.mem.u8(actor + ACTOR_AI_FLAG);
        e.mem
            .set_f64(a.result.addr(), if flag == 0 { 1.0 } else { 0.0 });
        print_actor_processing(e, actor);
    }
    true
}

// Typed from 005bbf70
pub fn script_toggle_ai(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([parsed]) = a.parse_into(e, [0]) else {
        return false;
    };
    let actor = if parsed == 0 {
        cast_to_actor(e, a.this_obj)
    } else {
        parsed
    };
    if actor != 0 {
        let flag = e.mem.u8(actor + ACTOR_AI_FLAG);
        e.mem.set_u8(actor + ACTOR_AI_FLAG, u8::from(flag == 0));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0087_faa0,
            crate::ai::actor_core_values::end_movement(e, crate::word_as(actor))
        );
        print_actor_processing(e, actor);
    } else {
        let flag = e.global::<u8>(ALL_AI_FLAG);
        e.set_global(ALL_AI_FLAG, u8::from(flag == 0));
        if echo_enabled(e) {
            let flag = e.global::<u8>(ALL_AI_FLAG);
            console_print(e, &args![MSG_ALL_AI_PROCESSING_IS, on_off(flag != 0)]);
        }
        if e.global::<u8>(ALL_AI_FLAG) == 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0097_1ba0,
                crate::ai::process_lists::turn_off_movement_in_high(
                    e,
                    crate::word_as(PROCESS_LISTS)
                )
            );
        }
    }
    true
}

// Typed from 005bc260
pub fn query_player_mode(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([mode]) = a.parse_into(e, [0]) else {
        return false;
    };
    let mode = mode as i32;
    let mut answer = 0u8;
    if mode != 4 {
        let flag = (1..=2).contains(&mode) || mode == 5;
        let player = e.global::<u32>(PLAYER);
        answer = e
            .call(PLAYER_SET_MODE, &args![player, u32::from(flag)])
            .u8();
    }
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_8b60,
        crate::shader::base_property::set_player_mode(
            e,
            crate::word_as(u32::from(answer != 0 && mode >= 1))
        )
    );
    true
}

// Typed from 005dbe60
pub fn store_interpolation(e: &mut Engine, this: Ptr, output: Ptr) {
    e.with_stack(16, |e, result| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, result));
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_bec0,
            crate::scripts::command_queries::blend_vectors(e, this, result)
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(
                e,
                crate::word_as(output),
                crate::word_as(result)
            )
        );
    });
}

// Typed from 005dbec0
pub fn blend_vectors(e: &mut Engine, this: Ptr, output: Ptr) {
    e.with_stack(16, |e, weight| {
        let t = e.mem.f32(this.addr() + 0x40);
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_bf20,
            crate::scripts::command_queries::axis_vector(e, weight, t)
        );
        const SECOND_VECTOR: u32 = 0x10;
        e.inline_helper().call(
            0x005d_bf70,
            &args![
                output,
                this,
                Ptr::<()>::new(this.addr() + SECOND_VECTOR),
                weight
            ],
        );
    });
}

// Typed from 005dbf20
pub fn axis_vector(e: &mut Engine, this: Ptr, x: f32) -> Ptr {
    e.mem.set_f32(this.addr(), x);
    for lane in 1..4 {
        e.mem.set_f32(this.addr() + 4 * lane, 0.0);
    }
    this
}

// Typed from 005dc0f0
pub fn sine_or_inverse(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value_bits, flag]) = parse_params(e, a, [0.0f32.to_bits(), 0]) else {
        return false;
    };
    let value = f32::from_bits(value_bits);
    if flag != 0 {
        let value = clamp_to_unit(e, value);
        let result = f64::from(engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_5510,
            crate::scene::unplaced_a_004::asinf_outer(e, crate::word_as(value))
        ));
        let degrees = (x87_step(result) * e.global::<f64>(RADIANS_TO_DEGREES)).value();
        e.mem.set_f64(a.result.addr(), degrees);
    } else {
        let radians = to_radians(e, value);
        let result = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004e_44b0, crate::cell_refs::operations::sin_f32(e, crate::word_as(radians)); registers radians).f64();
        e.mem.set_f64(a.result.addr(), result);
    }
    true
}

// Typed from 005dc1b0
pub fn cosine_or_inverse(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value_bits, flag]) = parse_params(e, a, [0.0f32.to_bits(), 0]) else {
        return false;
    };
    let value = f32::from_bits(value_bits);
    if flag != 0 {
        let value = clamp_to_unit(e, value);
        let result = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x005d_c270,
            crate::dispatch::forward::tesscriptfunctions_forward_3(e, crate::word_as(value))
        ) as f64;
        let degrees = (x87_step(result) * e.global::<f64>(RADIANS_TO_DEGREES)).value();
        e.mem.set_f64(a.result.addr(), degrees);
    } else {
        let radians = to_radians(e, value);
        let result = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004e_4470, crate::cell_refs::operations::cos_f32(e, crate::word_as(radians)); registers radians).f64();
        e.mem.set_f64(a.result.addr(), result);
    }
    true
}

// Typed from 005dc290
pub fn tangent_or_inverse(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value_bits, flag]) = parse_params(e, a, [0.0f32.to_bits(), 0]) else {
        return false;
    };
    let value = f32::from_bits(value_bits);
    if flag != 0 {
        let result = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x005d_c330,
            crate::dispatch::forward::tesscriptfunctions_forward_4(e, crate::word_as(value))
        ) as f64;
        let degrees = (x87_step(result) * e.global::<f64>(RADIANS_TO_DEGREES)).value();
        e.mem.set_f64(a.result.addr(), degrees);
    } else {
        let radians = to_radians(e, value);
        let result = engine_core::typed_call!(crate::forms::FAMILY, 0x0057_dd70, crate::forms::fallout_shared::sqrt_estimate(e, crate::word_as(radians)); registers radians).f64();
        e.mem.set_f64(a.result.addr(), result);
    }
    true
}

// Typed from 005dc3b0
pub fn logarithm(e: &mut Engine, a: ScriptArgs) -> bool {
    let euler = e.global::<f32>(EULER_NUMBER);
    let Some([value_bits, base_bits]) = parse_params(e, a, [0.0f32.to_bits(), euler.to_bits()])
    else {
        return false;
    };
    let value = f32::from_bits(value_bits);
    let base = f32::from_bits(base_bits);

    if base as f64 == e.global::<f64>(ONE_DOUBLE) {
        e.mem.set_f64(a.result.addr(), 0.0);
    } else {
        let numerator = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_c440,
            crate::scripts::operations::tesscriptfunctions_query(e, crate::word_as(value))
        ) as f64;
        let denominator = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_c440,
            crate::scripts::operations::tesscriptfunctions_query(e, crate::word_as(base))
        ) as f64;
        e.mem
            .set_f64(a.result.addr(), (x87_step(numerator) / denominator).value());
    }
    true
}

// Typed from 005dc4e0
pub fn script_force_terminal_back_function(e: &mut Engine, _a: ScriptArgs) -> bool {
    let tile = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(0x421u32))
    );
    let menu = if tile != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
        )
        .addr()
    } else {
        0
    };
    if menu != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0075_8a80,
            crate::interface::operations::computers_menu_display_previous_terminal(
                e,
                crate::word_as(menu)
            )
        );
    }
    true
}

// Typed from 005dc530
pub fn script_toggle_depth_bias_function(e: &mut Engine, _a: ScriptArgs) -> bool {
    let enabled = e.global::<u8>(DEPTH_BIAS_FLAG) == 0;
    e.set_global(DEPTH_BIAS_FLAG, enabled as u8);
    let text = if enabled {
        QUERY_TEXT_ON
    } else {
        QUERY_TEXT_OFF
    };
    console_print(e, &args![MSG_DEPTH_BIAS, text]);
    true
}

// Typed from 005dc580
pub fn disable_radio(e: &mut Engine, _a: ScriptArgs) -> bool {
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x0083_24e0,
        crate::audio::radio::fallout_radio_pipboy_radio_enable(e, 0u32)
    );
    true
}

// Typed from 005dc5e0
pub fn script_set_minimal_use_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([flag]) = parse_params(e, a, [0]) else {
        return false;
    };
    if !a.this_obj.is_null()
        && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, a.this_obj)) != 0
    {
        let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, a.this_obj));
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base_form)); registers base_form).u32() == 0x1c {
            let door = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, a.this_obj));
            engine_core::typed_call!(crate::forms::FAMILY, 0x0051_8030, crate::forms::methods::tesobjectdoor_clear_offset(e, crate::word_as(door), crate::word_as((flag != 0) as u32)); words door, (flag != 0) as u32);
            let player = e.global::<u32>(QUERY_PLAYER);
            engine_core::typed_call!(crate::ai::FAMILY, 0x0095_2c30, crate::ai::player_character_p2::player_character_check_for_quest_target_update(e, crate::word_as(player), crate::word_as(player)));
            return true;
        }
    }
    let name = e.vcall(a.script_obj.addr(), VSLOT_NAME, &args![]).u32();
    e.call(LOG_STUB, &args![MSG_SET_MINIMAL_USE, name]);
    true
}

// Typed from 005dc730
pub fn script_show_quest_stages_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([quest]) = parse_params(e, a, [0]) else {
        return false;
    };
    let string = e.mem.alloc(8);
    let buffer = e.mem.alloc(0x20);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(string))
    );
    if echo_enabled(e) {
        let mut node = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(quest)
            )
        );
        while node != 0 {
            let item_cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(item_cell) == 0 {
                break;
            }
            let stage_cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let stage = e.mem.u32(stage_cell);
            let stage_flag = e
                .call(0x005d_c960, &engine_core::args![Ptr::<()>::new(stage)])
                .u8()
                != 0;
            let index = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0093_73f0,
                crate::ai::movement::byte_at_0(e, crate::word_as(stage))
            );
            e.call(
                QUERY_SPRINTF_S,
                &args![
                    buffer,
                    0x1fu32,
                    FORMAT_STAGE,
                    index as u32,
                    stage_flag as u32
                ],
            );
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0043_8390,
                crate::extra_data::object_templates::fn_00438390(
                    e,
                    crate::word_as(string),
                    crate::word_as(buffer)
                )
            );
            if engine_core::typed_call!(
                engine_core::typed::shared::FAMILY,
                0x0071_7e50,
                engine_core::typed::shared::address_plus_4(e, stage)
            ) != 0
            {
                let items = engine_core::typed_call!(
                    engine_core::typed::shared::FAMILY,
                    0x0071_7e50,
                    engine_core::typed::shared::address_plus_4(e, stage)
                );
                if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, items)) != 0 {
                    engine_core::typed_call!(
                        crate::magic::FAMILY,
                        0x0040_4820,
                        crate::magic::operations::bs_string_append(
                            e,
                            crate::word_as(string),
                            crate::word_as(TEXT_OPEN_PAREN)
                        )
                    );
                    let mut item_node = engine_core::typed_call!(
                        engine_core::typed::shared::FAMILY,
                        0x0071_7e50,
                        engine_core::typed::shared::address_plus_4(e, stage)
                    );
                    while item_node != 0 {
                        let cell =
                            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, item_node));
                        if e.mem.u32(cell) == 0 {
                            break;
                        }
                        let cell =
                            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, item_node));
                        let item = e.mem.u32(cell);
                        let has_process =
                            typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, item)) != 0;
                        let value = e
                            .call(0x005d_c980, &engine_core::args![Ptr::<()>::new(item)])
                            .u8();
                        e.call(
                            QUERY_SPRINTF_S,
                            &args![
                                buffer,
                                0x1fu32,
                                FORMAT_ITEM,
                                value as u32,
                                has_process as u32
                            ],
                        );
                        engine_core::typed_call!(
                            crate::magic::FAMILY,
                            0x0040_4820,
                            crate::magic::operations::bs_string_append(
                                e,
                                crate::word_as(string),
                                crate::word_as(buffer)
                            )
                        );
                        if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item_node))
                            != 0
                        {
                            engine_core::typed_call!(
                                crate::magic::FAMILY,
                                0x0040_4820,
                                crate::magic::operations::bs_string_append(
                                    e,
                                    crate::word_as(string),
                                    crate::word_as(TEXT_SEPARATOR)
                                )
                            );
                        }
                        item_node =
                            typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item_node));
                    }
                    engine_core::typed_call!(
                        crate::magic::FAMILY,
                        0x0040_4820,
                        crate::magic::operations::bs_string_append(
                            e,
                            crate::word_as(string),
                            crate::word_as(TEXT_CLOSE_PAREN)
                        )
                    );
                }
            }
            print_line(e, string);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(string))
    );
    e.mem.free(buffer);
    e.mem.free(string);
    true
}

// Typed from 005dc9a0
pub fn script_modify_face_gen(e: &mut Engine, a: ScriptArgs) -> bool {
    let keyword = e.mem.alloc(0x200);
    e.mem.set_u8(keyword, 0);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(keyword + 1), 0u32, 0x1ffu32)
    );
    let numbers = e.mem.alloc(8);
    e.mem.set_i32(numbers, -1);
    e.mem.set_i32(numbers + 4, 0);
    let parsed = parse(e, a, &[keyword, numbers, numbers + 4]);
    let index = e.mem.i32(numbers);
    let value = e.mem.i32(numbers + 4);
    if parsed {
        modify_face_gen(e, a, keyword, index, value);
    }
    e.mem.free(numbers);
    e.mem.free(keyword);
    parsed
}

// Typed from 005dd870
pub fn script_is_code_redeemed_function(e: &mut Engine, a: ScriptArgs) -> u8 {
    let Some(text) = parse_text(e, a) else {
        return 0;
    };
    let records = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_5920,
        crate::dispatch::operations::initialize_globals_3(e)
    );
    // The branch checks for nonzero, but the caller returns the original low byte.
    let redeemed = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_6020,
        crate::dispatch::unplaced_b_g1::input_rumble::redeemed_content_is_set(e, records, text); registers records, text
    ).u8();
    let answer = if redeemed != 0 { TEXT_YES } else { TEXT_NO };
    let line = e.mem.alloc(200);
    e.call(
        QUERY_SPRINTF_S,
        &args![line, 200u32, FORMAT_IS_CODE_REDEEMED, text, answer],
    );
    console_print(e, &args![line]);
    e.mem
        .set_f64(a.result.addr(), if redeemed != 0 { 1.0 } else { 0.0 });
    e.mem.free(line);
    e.mem.free(text);
    redeemed
}

// Typed from 005dd960
pub fn set_command_code(e: &mut Engine, a: ScriptArgs) -> u8 {
    let Some(text) = parse_text(e, a) else {
        return 0;
    };
    let records = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_5920,
        crate::dispatch::operations::initialize_globals_3(e)
    );
    let known = u8::from(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_6090,
        crate::dispatch::unplaced_b_g1::input_rumble::redeemed_content_set(e, records, text)
    ));
    e.mem
        .set_f64(a.result.addr(), if known != 0 { 1.0 } else { 0.0 });
    e.mem.free(text);
    known
}

// Typed from 005dda00
pub fn clear_command_code(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some(text) = parse_text(e, a) else {
        return false;
    };
    let records = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_5920,
        crate::dispatch::operations::initialize_globals_3(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_6120,
        crate::dispatch::unplaced_b_g1::input_rumble::redeemed_content_clear(e, records, text)
    );
    e.mem.free(text);
    true
}

// Typed from 005ddae0
pub fn set_mod_slot(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([_first, slot]) = parse_params(e, a, [0, 0]) else {
        return false;
    };
    let slot = slot as i32;
    if e.vcall(a.this_obj.addr(), VSLOT_IS_ACTOR, &args![]).bool() && slot > 0 && slot < 4 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, a.this_obj));
        let holder = e.vcall(process, VSLOT_PROCESS_148, &args![]).u32();
        let pointer = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, pointer));
        let extra_data_list = e.mem.u32(item);
        let mask = 1u32 << ((slot as u32).wrapping_sub(1) & 0x1f);
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_e380, crate::extra_data::more_setters::set_weapon_mod_slot(e, crate::word_as(extra_data_list), crate::word_as(mask)); words extra_data_list, mask);
    }
    true
}

// Typed from 005ddf90
pub fn mark_matching_references(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    let list = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, REFERENCE_LIST_OWNER)
    );
    let mut index = typed_call!(crate::process::FAMILY,0x005d_e0f0,crate::process::array::level_head(e,Ptr::new(list),0u32); inline);
    while index
        < engine_core::typed_call!(
            crate::process::FAMILY,
            0x005b_e5c0,
            crate::process::array::level_tail(e, crate::word_as(list), 0u32)
        )
    {
        let query_reference = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0096_8670,
            crate::dispatch::refs::array_item(e, crate::word_as(list), crate::word_as(index))
        );
        visit_reference(e, a.this_obj.addr(), query_reference);
        index = index.wrapping_add(1);
    }
    true
}

// Typed from 005de110
pub fn visit_matching_references(e: &mut Engine, _a: ScriptArgs) -> bool {
    let mut index = 0u32;
    loop {
        let list = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, REFERENCE_LIST_OWNER)
        );
        if index
            >= engine_core::typed_call!(
                crate::process::FAMILY,
                0x005b_e5c0,
                crate::process::array::level_tail(e, crate::word_as(list), 0u32)
            )
        {
            break;
        }
        let list = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, REFERENCE_LIST_OWNER)
        );
        let query_reference = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0096_8670,
            crate::dispatch::refs::array_item(e, crate::word_as(list), crate::word_as(index))
        );
        if query_reference != 0
            && e.vcall(query_reference, VSLOT_REFERENCE_224, &args![])
                .bool()
            && e.vcall(query_reference, VSLOT_REFERENCE_318, &args![])
                .bool()
        {
            let player = e.global::<u32>(QUERY_PLAYER);
            e.vcall(query_reference, VSLOT_REFERENCE_320, &args![player, 1u32]);
        }
        index = index.wrapping_add(1);
    }
    true
}

// Typed from 005de2d0
pub fn script_set_last_ext_door_activated(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([query_reference]) = parse_params(e, a, [0]) else {
        return false;
    };
    let player = e.global::<u32>(QUERY_PLAYER);
    e.mem
        .set_u32(player + PLAYER_LAST_EXT_DOOR, query_reference);
    if query_reference != 0
        && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(query_reference)
            )
        ))
        .u32()
            != 0
    {
        let world_space = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(query_reference)
            )
        ))
        .u32();
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_9d20,
            crate::interface::interface_cpp_p3::interface_set_root_map_space(
                e,
                crate::word_as(world_space)
            )
        );
    }
    true
}

// Typed from 005de350
pub fn mark_global_object(e: &mut Engine, _a: ScriptArgs) -> bool {
    let query_object = e.global::<u32>(SCRIPT_MARK_OBJECT);
    if query_object != 0 {
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_e380,
            crate::scripts::methods::tesscriptfunctions_set_object_pointer(
                e,
                crate::word_as(Ptr::<()>::new(query_object))
            )
        );
    }
    true
}

// Typed from 005de4a0
pub fn script_is_image_space_active_function(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let Some([wanted, _unused_float]) = parse_params(e, a, [0, 1.0f32.to_bits()]) else {
        return false;
    };
    let owner = e.global::<u32>(TES_SINGLETON);
    let mut node = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b5d0,
        crate::dispatch::scene::loaded_lock(e, crate::word_as(owner))
    )
    .addr();
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let found = e.with_stack(4, |e, copy| {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0055_9a40,
                crate::scene::helpers::pointer_copy(e, crate::word_as(copy), crate::word_as(item))
            );
            let query_object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, copy));
            let mut found = false;
            if query_object != 0 {
                let entry = e.vcall(query_object, VSLOT_ENTRY_94, &args![]).u32();
                found = entry != 0
                    && engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x0044_1110,
                        crate::pathing::location::world_space(e, crate::word_as(entry))
                    ) == wanted;
            }
            if found {
                e.mem.set_f64(a.result.addr(), 1.0);
            } else {
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(copy))
            );
            found
        });
        if found {
            break;
        }
    }
    let text = if e.mem.f64(a.result.addr()) == 0.0 {
        MSG_IMAGE_SPACE_NOT_ACTIVE
    } else {
        MSG_IMAGE_SPACE_ACTIVE
    };
    console_print(e, &args![text]);
    true
}

// Typed from 005de700
pub fn script_add_item_to_leveled_list_function(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let percent = e.global::<u32>(DEFAULT_PERCENT);
    let Some([list, item, first_number, second_number, percent]) =
        parse_params(e, a, [0, 0, 0, 0, percent])
    else {
        return false;
    };
    if list != 0 && item != 0 && second_number != 0 {
        let weight = (x87_step(f32::from_bits(percent) as f64) / e.global::<f64>(HUNDRED)).single();
        let memory = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0xcu32)
        )
        .addr();
        let extra = if memory != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0040_e690,
                crate::forms::container_item_extra::construct(e, crate::word_as(memory))
            )
        } else {
            0
        };
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_eb90,
            crate::forms::inventory_updates::container_item_extra_update_float_larger(
                e,
                crate::word_as(extra),
                crate::word_as(weight)
            )
        );
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_7a00, crate::forms::leveled_list::add_script_object(e, crate::word_as(list + 0x30), crate::word_as(list), crate::word_as(first_number & 0xffff), crate::word_as(second_number & 0xffff), crate::word_as(item), crate::word_as(extra)); words list + 0x30, list, first_number & 0xffff, second_number & 0xffff, item, extra);
    }
    true
}

// Typed from 005de9d0
pub fn clear_player_flag(e: &mut Engine, _a: ScriptArgs) -> bool {
    let player = e.global::<u32>(QUERY_PLAYER);
    if player != 0 {
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_e9b0,
            crate::scripts::fields::tesscriptfunctions_write_u8_at_e38(
                e,
                crate::word_as(Ptr::<()>::new(player))
            )
        );
    }
    true
}

// Typed from 005deaa0
/// `GetOwnerLastTarget`: asks about `containingObj` (`[ebp+0x14]`), not `thisObj`.
pub fn actor_record_id(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    if !a.containing_obj.is_null()
        && e.vcall(a.containing_obj.addr(), VSLOT_IS_ACTOR, &args![])
            .bool()
    {
        let record = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008a_51a0,
            crate::ai::actor_alert::process_slot_77c(e, crate::word_as(a.containing_obj))
        );
        if record != 0 {
            let form = e.mem.u32(record + 4);
            if form != 0 {
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), id);
                    engine_core::typed_call!(
                        crate::scripts::FAMILY,
                        0x005a_cc70,
                        crate::scripts::tesscript::script_put_numeric_id_in_double(
                            e,
                            crate::word_as(slot),
                            crate::word_as(a.result)
                        )
                    );
                });
            }
        }
    }
    true
}

// Typed from 005deb10
pub fn show_activator_menu(e: &mut Engine, a: ScriptArgs) -> bool {
    let (_, [value]) = parse_locals(e, a, [0]);
    if a.this_obj.is_null() {
        return true;
    }
    let this_obj = a.this_obj.addr();
    let mut candidate = 0u32;
    let mut query_reference = 0u32;
    if e.vcall(this_obj, VSLOT_FLAG_FC, &args![]).bool() {
        candidate = this_obj;
    } else {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this_obj));
        let cast = e
            .call(
                DYNAMIC_CAST,
                &args![
                    base,
                    0u32,
                    RTTI_TES_BOUND_OBJECT,
                    RTTI_BGS_TALKING_ACTIVATOR,
                    0u32
                ],
            )
            .u32();
        query_reference = if cast != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0051_6bf0,
                crate::forms::fields::tesobjectcont_read_u32_at_90(e, crate::word_as(cast))
            )
        } else {
            0
        };
    }
    if candidate != 0 {
        if e.vcall(candidate, VSLOT_IS_ACTOR, &args![]).bool() {
            query_reference = candidate;
        } else if crate::forms::unplaced_a_005::read_byte_81(e, candidate) != 0 {
            let inner = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_3fa0,
                crate::forms::run_005e::explosion_id(e, crate::word_as(candidate))
            );
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, inner));
            query_reference = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0051_6bf0,
                crate::forms::fields::tesobjectcont_read_u32_at_90(e, crate::word_as(base))
            );
        }
    }
    if query_reference != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_4fc0,
            crate::interface::interface_cpp::fn_00704fc0(
                e,
                crate::word_as(query_reference),
                crate::word_as(value)
            )
        );
    }
    true
}

// Typed from 005dec30
pub fn quarter_count(e: &mut Engine, a: ScriptArgs) -> bool {
    let (_, [target]) = parse_locals(e, a, [0]);
    if target == 0 {
        return false;
    }
    for_each_player_entry(e, target, |e, node| {
        let block = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_4e60,
            crate::forms::fields::member_address_at_1e8(e, crate::word_as(target))
        );
        let limit = e.mem.i32(block + BLOCK_LIMIT);
        let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let value = e.mem.i32(e.mem.u32(cell) + 4);
        e.mem.set_f64(a.result.addr(), 0.0);
        for level in 0..4 {
            let quarter = e.global::<f64>(QUARTER);
            let threshold =
                (x87_step(limit as f64) * (x87_step((level + 1) as f64) * quarter)).value();
            if threshold <= value as f64 {
                e.mem.set_f64(a.result.addr(), (level + 1) as f64);
            }
        }
    });
    true
}

// Typed from 005ded40
pub fn set_quarter_level(e: &mut Engine, a: ScriptArgs) -> bool {
    let (_, [target, level]) = parse_locals(e, a, [0, 0]);
    if target == 0 {
        return false;
    }
    let level = level as i32;
    for_each_player_entry(e, target, |e, node| {
        if !(0..=4).contains(&level) {
            return;
        }
        let block = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_4e60,
            crate::forms::fields::member_address_at_1e8(e, crate::word_as(target))
        );
        let limit = e.mem.i32(block + BLOCK_LIMIT);
        let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(cell);
        e.mem.set_u16(entry + 8, u16::try_from(level).unwrap());
        let quarter = e.global::<f64>(QUARTER);
        let scaled = ((x87_step(level as f64) * quarter) * limit as f64).value();
        let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, scaled)
        ))
        .u32();
        let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(cell);
        e.mem.set_u32(entry + 4, value);
    });
    true
}

// Typed from 005dee30
pub fn apply_object_action(e: &mut Engine, a: ScriptArgs) -> bool {
    let (_, [query_object]) = parse_locals(e, a, [0]);
    if query_object == 0 {
        return false;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_64f0,
        crate::forms::actor_forms::test_form_kind(e, crate::word_as(query_object))
    );
    true
}

// Typed from 005dee90
pub fn store_first_flag(e: &mut Engine, a: ScriptArgs) -> bool {
    let (_, [query_object]) = parse_locals(e, a, [0]);
    if query_object == 0 {
        return false;
    }
    let bit = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_60d0,
        crate::scripts::conditions_p2b::fn_005a60d0(e, crate::word_as(query_object))
    ))
    .i32();
    e.mem.set_f64(a.result.addr(), bit as f64);
    true
}

// Typed from 005deef0
pub fn test_flag_pair(e: &mut Engine, a: ScriptArgs) -> bool {
    let (_, [query_object]) = parse_locals(e, a, [0]);
    if query_object == 0 {
        return false;
    }
    let set = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005a_6150,
        crate::forms::globals::flag_2(e, crate::word_as(query_object))
    ) != 0
        || engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_ef70,
            crate::scripts::fields::tesscriptfunctions_read_u32_at_70(
                e,
                crate::word_as(Ptr::<()>::new(query_object))
            )
        ) != 0;
    e.mem.set_f64(a.result.addr(), set as i32 as f64);
    true
}

// Typed from 005def90
pub fn set_object_flag(e: &mut Engine, a: ScriptArgs) -> bool {
    let (_, [query_object]) = parse_locals(e, a, [0]);
    if query_object == 0 {
        return false;
    }
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_efe0, crate::scripts::methods::tesscriptfunctions_clear(e, crate::word_as(Ptr::<()>::new(query_object)), crate::word_as(1u8)); words Ptr::<()>::new(query_object), 1u8);
    true
}

// Typed from 005df510
pub fn write_element_vector(e: &mut Engine, this: Ptr, index: i32, source: Ptr) {
    let element = this.addr().wrapping_add((index as u32).wrapping_mul(12));
    for lane in 0..3 {
        let value = e.mem.f32(source.addr() + 4 * lane);
        e.mem.set_f32(element + 4 * lane, value);
    }
}

// Typed from 005df560
pub fn read_element_vector(e: &mut Engine, this: Ptr, index: i32, x: Ptr, y: Ptr, z: Ptr) {
    let element = this.addr().wrapping_add((index as u32).wrapping_mul(12));
    for (lane, out) in (0u32..).zip([x, y, z]) {
        let value = e.mem.f32(element + 4 * lane);
        e.mem.set_f32(out.addr(), value);
    }
}

// Typed from 005df930
pub fn script_get_dlc_count_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if !parse(e, a, &[0]) {
        e.mem.set_f64(a.result.addr(), 0.0);
        return false;
    }
    let utility = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00af_2640,
        crate::crt::platform::system_utility(e)
    )
    .addr();
    let dlc = e
        .call(0x005d_fa10, &engine_core::args![Ptr::<()>::new(utility)])
        .u32();
    let list = engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_d150,
        crate::animation::transform::rotate_of(e, crate::word_as(dlc))
    )
    .addr();
    let count = if list != 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(list))
        ))
        .u32() as f64
    } else {
        0.0
    };
    e.mem.set_f64(a.result.addr(), count);

    let [low, second, third, high, ..] =
        engine_core::x87::fistp_chop64(e.mem.f64(a.result.addr())).to_le_bytes();
    let printed = u32::from_le_bytes([low, second, third, high]);
    e.with_stack(0x40, |e, text| {
        e.call(
            QUERY_SPRINTF_S,
            &args![text, 0x40u32, MSG_DLC_COUNT, printed],
        );
        console_print(e, &args![text]);
    });
    true
}

// Typed from 005dfa20
pub fn script_is_dlc_installed_function(e: &mut Engine, a: ScriptArgs) -> bool {
    e.with_stack(0x200, |e, name| {
        if !parse(e, a, &[name.addr()]) {
            e.mem.set_f64(a.result.addr(), 0.0);
            return false;
        }
        let utility = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00af_2640,
            crate::crt::platform::system_utility(e)
        )
        .addr();
        let dlc = e
            .call(0x005d_fa10, &engine_core::args![Ptr::<()>::new(utility)])
            .u32();
        let mut node = engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0048_d150,
            crate::animation::transform::rotate_of(e, crate::word_as(dlc))
        )
        .addr();
        e.with_stack(200, |e, text| {
            e.call(
                QUERY_SPRINTF_S,
                &args![text, 200u32, MSG_CHECKING_DLC, name],
            );
            while node != 0 {
                let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let package = e.mem.u32(cell);
                if package != 0 {
                    let tag = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00b0_08e0,
                        crate::dispatch::answers::package_tag(e, Ptr::new(package))
                    );
                    let wide_name = engine_core::typed_call!(
                        crate::archives::FAMILY,
                        0x00b0_08d0,
                        crate::archives::file_cache::package_name(e, crate::word_as(package))
                    );
                    e.call(
                        QUERY_SPRINTF_S,
                        &args![text, 200u32, MSG_EXAMINING_DLC, wide_name, tag],
                    );
                    e.with_stack(4, |e, converted| {
                        e.mem.set_u32(converted.addr(), 0);
                        let source = engine_core::typed_call!(
                            crate::archives::FAMILY,
                            0x00b0_08d0,
                            crate::archives::file_cache::package_name(e, crate::word_as(package))
                        );
                        engine_core::typed_call!(
                            crate::crt::FAMILY,
                            0x00ec_ad86,
                            crate::crt::misc2::wcstombs_s(
                                e,
                                crate::word_as(converted),
                                crate::word_as(text),
                                200u32,
                                crate::word_as(source),
                                200u32
                            )
                        );
                    });
                    if e.call(STRICMP, &args![text, name]).u32() == 0 {
                        e.mem.set_f64(a.result.addr(), 1.0);
                        return true;
                    }
                }
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            e.mem.set_f64(a.result.addr(), 0.0);
            true
        })
    })
}

// Typed from 005dfde0
pub fn script_is_no_human_gore_exe(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    if echo_enabled(e) {
        let value = e.mem.f64(a.result.addr());
        console_print(e, &args![MSG_NO_HUMAN_GORE, value]);
    }
    true
}

// Typed from 005dfe90
pub fn script_persistent_ref_count_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let table = e.global::<u32>(PERSISTENT_REFERENCE_MAP);
    if table == 0 {
        return true;
    }
    let mut count = 0u32;
    e.with_stack(12, |e, locals| {
        let (node, key, value) = (locals.addr(), locals.addr() + 4, locals.addr() + 8);
        let first = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(table))
        );
        e.mem.set_u32(node, first);
        e.mem.set_f64(a.result.addr(), 0.0);
        while e.mem.u32(node) != 0 {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(table),
                    crate::word_as(node),
                    crate::word_as(key),
                    crate::word_as(value)
                )
            );
            let item = e.mem.u32(value);
            if item != 0
                && e.vcall(item, VSLOT_FLAG_F0, &args![]).bool()
                && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item)) & PERSISTENT_BIT
                    != 0
            {
                count += 1;
            }
        }
    });
    e.mem.set_f64(a.result.addr(), count as f64);
    if echo_enabled(e) {
        console_print(e, &args![MSG_PERSISTENT_REF_COUNT, count]);
    }
    true
}

// Typed from 005e0160
pub fn update_object_mark(e: &mut Engine, _a: ScriptArgs) -> bool {
    let flag_address = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(OBJECT_MARK_SETTING))
    );
    if e.mem.u8(flag_address) != 0 {
        let target = e.global::<u32>(OBJECT_MARK_TARGET);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0085_1d70,
            crate::save::manager::fn_00851d70(e, crate::word_as(target))
        );
    }
    true
}

// Typed from 005e0200
pub fn guarded_step(e: &mut Engine, this: Ptr, arg: u32) -> bool {
    e.with_stack(4, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), 9u32, 1u8, crate::word_as(SETTING_H_FILE), 0x19du32); words guard, 9u32, 1u32, SETTING_H_FILE, 0x19du32);
        let result = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x005e_0830, crate::forms::run_005e::set_name_then_slot(e, crate::word_as(this), crate::word_as(arg), 0u8); registers this, arg, 0u32)).bool();
        if result {
            e.vcall(this.addr(), VSLOT_SETTING_24, &args![]);
            e.vcall(this.addr(), VSLOT_SETTING_1C, &args![]);
        }
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
        result
    })
}

// Typed from 005e02b0
pub fn find_entry(e: &mut Engine, this: Ptr, arg: u32) -> u32 {
    e.with_stack(4, |e, found| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_0860,
            crate::forms::run_005e::find_item_by_name(
                e,
                crate::word_as(this),
                crate::word_as(arg),
                crate::word_as(found)
            )
        );
        e.mem.u32(found.addr())
    })
}
fn ini_collection(e: &mut Engine, preferences: bool) -> u32 {
    if preferences {
        typed_call!(
            crate::forms::FAMILY,
            0x004d_e490,
            crate::forms::operations::ini_pref_setting_collection_read_global(e)
        )
        .addr()
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_f560,
            crate::cell_refs::operations::modelloader_read_global_5(e)
        )
        .addr()
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005b_4be0, add_item(ScriptArgs) -> bool),
        entry!(0x005b_4e90, remove_item(ScriptArgs) -> bool),
        entry!(0x005b_53d0, transfer_items(ScriptArgs) -> bool),
        entry!(0x005b_5760, query_base_form(ScriptArgs) -> bool),
        entry!(0x005b_57e0, append_base_form(ScriptArgs) -> bool),
        entry!(0x005b_5950, script_is_action_ref_function(ScriptArgs) -> bool),
        entry!(0x005b_59f0, script_activate_function(ScriptArgs) -> bool),
        entry!(0x005b_5e60, script_output_mem_stats(ScriptArgs) -> bool),
        entry!(0x005b_6800, script_output_texture_use_map(ScriptArgs) -> bool),
        entry!(0x005b_6a30, dump_memory(ScriptArgs) -> bool),
        entry!(0x005b_6b50, script_output_archive_profile(ScriptArgs) -> bool),
        entry!(0x005b_6c50, refresh_singletons() -> bool),
        entry!(0x005b_6d40, script_toggle_map_markers_function(ScriptArgs) -> bool),
        entry!(0x005b_72f0, reload_ini_files() -> bool),
        entry!(0x005b_7490, script_reload_current_climate() -> bool),
        entry!(0x005b_7520, reload_weather() -> bool),
        entry!(0x005b_7590, set_weather(ScriptArgs) -> bool),
        entry!(0x005b_78a0, toggle_seen_data() -> bool),
        entry!(0x005b_7b40, script_test_local_map(ScriptArgs) -> bool),
        entry!(0x005b_9070, script_test_code(ScriptArgs) -> bool),
        entry!(0x005b_9300, send_text_to_world(ScriptArgs) -> bool),
        entry!(0x005b_9640, script_toggle_collision_function(ScriptArgs) -> bool),
        entry!(0x005b_98a0, script_toggle_detection_stats(ScriptArgs) -> bool),
        entry!(0x005b_9950, script_set_target_refraction(ScriptArgs) -> bool),
        entry!(0x005b_9b40, script_set_target_refraction_fire(ScriptArgs) -> bool),
        entry!(0x005b_9c90, script_set_target_falloff(ScriptArgs) -> bool),
        entry!(0x005b_9ef0, set_image_space_value(ScriptArgs) -> bool),
        entry!(0x005b_a5d0, script_set_vel_function(ScriptArgs) -> bool),
        entry!(0x005b_a7c0, select_debug_text(ScriptArgs) -> bool),
        entry!(0x005b_a8f0, show_reference_graph(ScriptArgs) -> bool),
        entry!(0x005b_ac90, show_world_graph(ScriptArgs) -> bool),
        entry!(0x005b_ade0, script_show_viewer_strings_function(ScriptArgs) -> bool),
        entry!(0x005b_b030, script_toggle_lod_land_function(ScriptArgs) -> bool),
        entry!(0x005b_b390, script_set_lod_object_distance_function(ScriptArgs) -> bool),
        entry!(0x005b_b570, set_timed_object(ScriptArgs) -> bool),
        entry!(0x005b_b610, set_interface_object(ScriptArgs) -> bool),
        entry!(0x005b_b6c0, clear_interface_object(ScriptArgs) -> bool),
        entry!(0x005b_b770, set_interface_floats(ScriptArgs) -> bool),
        entry!(0x005b_b870, set_float_setting(ScriptArgs) -> bool),
        entry!(0x005b_b8c0, toggle_debug_marker(ScriptArgs) -> bool),
        entry!(0x005b_b9e0, create_marker(ScriptArgs) -> bool),
        entry!(0x005b_bc50, script_set_global_radial_blur(ScriptArgs) -> bool),
        entry!(0x005b_be10, toggle_actor_processing(ScriptArgs) -> bool),
        entry!(0x005b_bec0, query_actor_processing(ScriptArgs) -> bool),
        entry!(0x005b_bf70, script_toggle_ai(ScriptArgs) -> bool),
        entry!(0x005b_c260, query_player_mode(ScriptArgs) -> bool),
        entry!(0x005d_be60, store_interpolation(Ptr, Ptr)),
        entry!(0x005d_bec0, blend_vectors(Ptr, Ptr)),
        entry!(0x005d_bf20, axis_vector(Ptr, f32) -> Ptr),
        entry!(0x005d_c0f0, sine_or_inverse(ScriptArgs) -> bool),
        entry!(0x005d_c1b0, cosine_or_inverse(ScriptArgs) -> bool),
        entry!(0x005d_c290, tangent_or_inverse(ScriptArgs) -> bool),
        entry!(0x005d_c3b0, logarithm(ScriptArgs) -> bool),
        entry!(0x005d_c4e0, script_force_terminal_back_function(ScriptArgs) -> bool),
        entry!(0x005d_c530, script_toggle_depth_bias_function(ScriptArgs) -> bool),
        entry!(0x005d_c580, disable_radio(ScriptArgs) -> bool),
        entry!(0x005d_c5e0, script_set_minimal_use_function(ScriptArgs) -> bool),
        entry!(0x005d_c730, script_show_quest_stages_function(ScriptArgs) -> bool),
        entry!(0x005d_c9a0, script_modify_face_gen(ScriptArgs) -> bool),
        entry!(0x005d_d870, script_is_code_redeemed_function(ScriptArgs) -> u8),
        entry!(0x005d_d960, set_command_code(ScriptArgs) -> u8),
        entry!(0x005d_da00, clear_command_code(ScriptArgs) -> bool),
        entry!(0x005d_dae0, set_mod_slot(ScriptArgs) -> bool),
        entry!(0x005d_df90, mark_matching_references(ScriptArgs) -> bool),
        entry!(0x005d_e110, visit_matching_references(ScriptArgs) -> bool),
        entry!(0x005d_e2d0, script_set_last_ext_door_activated(ScriptArgs) -> bool),
        entry!(0x005d_e350, mark_global_object(ScriptArgs) -> bool),
        entry!(0x005d_e4a0, script_is_image_space_active_function(ScriptArgs) -> bool),
        entry!(0x005d_e700, script_add_item_to_leveled_list_function(ScriptArgs) -> bool),
        entry!(0x005d_e9d0, clear_player_flag(ScriptArgs) -> bool),
        entry!(0x005d_eaa0, actor_record_id(ScriptArgs) -> bool),
        entry!(0x005d_eb10, show_activator_menu(ScriptArgs) -> bool),
        entry!(0x005d_ec30, quarter_count(ScriptArgs) -> bool),
        entry!(0x005d_ed40, set_quarter_level(ScriptArgs) -> bool),
        entry!(0x005d_ee30, apply_object_action(ScriptArgs) -> bool),
        entry!(0x005d_ee90, store_first_flag(ScriptArgs) -> bool),
        entry!(0x005d_eef0, test_flag_pair(ScriptArgs) -> bool),
        entry!(0x005d_ef90, set_object_flag(ScriptArgs) -> bool),
        entry!(0x005d_f510, write_element_vector(Ptr, i32, Ptr)),
        entry!(0x005d_f560, read_element_vector(Ptr, i32, Ptr, Ptr, Ptr)),
        entry!(0x005d_f930, script_get_dlc_count_function(ScriptArgs) -> bool),
        entry!(0x005d_fa20, script_is_dlc_installed_function(ScriptArgs) -> bool),
        entry!(0x005d_fde0, script_is_no_human_gore_exe(ScriptArgs) -> bool),
        entry!(0x005d_fe90, script_persistent_ref_count_function(ScriptArgs) -> bool),
        entry!(0x005e_0160, update_object_mark(ScriptArgs) -> bool),
        entry!(0x005e_0200, guarded_step(Ptr, u32) -> bool),
        entry!(0x005e_02b0, find_entry(Ptr, u32) -> u32),
    ]
}
