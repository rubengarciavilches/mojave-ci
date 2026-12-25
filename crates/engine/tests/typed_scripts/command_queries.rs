use engine_core::abi::{Arg, RetVal};
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::scripts::command_queries;
use engine_typed::scripts::script_args::ScriptArgs;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ACTIVATE: u32 = 0x0057_3170;
const ACTOR_END_MOVEMENT: u32 = 0x0087_faa0;
const ACTOR_RECORD: u32 = 0x008a_51a0;
const ADD_ITEM_00487A00: u32 = 0x0048_7a00;
const ADD_ITEM_FLOAT: u32 = 0x0102_31e0;
const ADD_VELOCITY: u32 = 0x0062_b8d0;
const ARCHIVE_PROFILE_START: u32 = 0x00af_4390;
const ARRAY_94_CONSTRUCT: u32 = 0x005e_0370;
const ARRAY_94_DESTRUCT: u32 = 0x005e_0340;
const ARRAY_A4_CONSTRUCT: u32 = 0x005e_0430;
const ARRAY_A4_DESTRUCT: u32 = 0x005e_03a0;
const ARRAY_B4_CONSTRUCT: u32 = 0x005e_0490;
const ARRAY_B4_DESTRUCT_WRAPPER: u32 = 0x005d_d7f0;
const ARRAY_C4_CONSTRUCT: u32 = 0x005e_0310;
const ARRAY_C4_DESTRUCT_WRAPPER: u32 = 0x005d_d810;
const ARRAY_ELEMENT_ADDRESS: u32 = 0x0087_7a30;
const ARRAY_RESET: u32 = 0x005e_03d0;
const ARRAY_SET_ELEMENT: u32 = 0x0096_ae90;
const BS_FILE_CLOSE: u32 = 0x00af_fd10;
const BS_FILE_CONSTRUCT: u32 = 0x00b0_0260;
const BS_FILE_DESTRUCT: u32 = 0x00af_f240;
const BS_FILE_OPEN: u32 = 0x00af_f300;
const BS_FILE_WRITE: u32 = 0x00af_f950;
const BS_STRING_APPEND: u32 = 0x0040_4820;
const BS_STRING_ASSIGN: u32 = 0x0043_8390;
const BS_STRING_CONSTRUCT: u32 = 0x0040_37b0;
const BS_STRING_COPY_CONSTRUCT: u32 = 0x0040_47f0;
const BS_STRING_DESTRUCT: u32 = 0x0040_37d0;
const BS_STRING_FORMAT: u32 = 0x0040_6f60;
const BS_STRING_TEXT: u32 = 0x0040_3df0;
const BUILD_MAP_MARKER_LIST: u32 = 0x0058_82a0;
const BYTE_AT_81: u32 = 0x0057_4900;
const CELL_ADJUST_COORD_FOR_NORTH_ROTATION: u32 = 0x0055_5b10;
const CELL_GET_DATA_X: u32 = 0x0054_4c30;
const CELL_GET_DATA_Y: u32 = 0x0054_4c60;
const CELL_GET_INTERIOR_LOCAL_MAP_TEXTURE: u32 = 0x0054_e750;
const CELL_GET_INT_SEEN_SECTION: u32 = 0x0055_6ef0;
const CELL_GET_NORTH_ROTATION: u32 = 0x0055_5ad0;
const CELL_GET_SEEN_DATA: u32 = 0x0055_5bc0;
const CELL_GET_SEEN_VALUE: u32 = 0x0055_6870;
const CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
const CHECK_QUEST_TARGET_UPDATE: u32 = 0x0095_2c30;
const CLEAR_ACTION: u32 = 0x0057_2db0;
const CODE_CLEAR_REDEEMED: u32 = 0x00a2_6120;
const CODE_IS_REDEEMED: u32 = 0x00a2_6020;
const CODE_RECORDS: u32 = 0x00a2_5920;
const CODE_SET_REDEEMED: u32 = 0x00a2_6090;
const COLOUR_SCALE: u32 = 0x0053_2f60;
const COMPARE_STRINGS_NO_CASE: u32 = 0x0040_8b20;
const CONSOLE_PRINT: u32 = 0x0070_3c00;
const CONTAINER_ITEM_EXTRA_CONSTRUCT: u32 = 0x0040_e690;
const CONTAINER_ITEM_EXTRA_SET_FLOAT: u32 = 0x0040_eb90;
const CRT_DOUBLE_FN_00ECA920: u32 = 0x00ec_a920;
const CUSTOM_INI_NAME: u32 = 0x011a_2ff4;
const D3D_FORMAT_ID: u32 = 0x00e7_bd20;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DATA_HANDLER_WORLD_SPACES: u32 = 0x0046_0140;
const DEBUG_OBJECT_SECONDS: u32 = 0x0101_8f5c;
const DEBUG_TEXT_TABLE: u32 = 0x011d_b800;
const DEBUG_TEXT_TABLE_LIST: u32 = 0x0080_2880;
const DEBUG_TEXT_TABLE_SELECT: u32 = 0x0080_29c0;
const DEFAULT_ARCHIVE_PROFILE: u32 = 0x0103_9790;
const DEFAULT_MEM_STATS: u32 = 0x0103_96b0;
const DEFAULT_PERCENT: u32 = 0x0101_6410;
const DEFAULT_TEXTURE_USE_MAP: u32 = 0x0103_9728;
const DEFAULT_TILE_COLOUR: u32 = 0x011a_9be0;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const DEPTH_BIAS_FLAG: u32 = 0x011a_d80f;
const DISPLAY_PREVIOUS_TERMINAL: u32 = 0x0075_8a80;
const DLC_LIST_HEAD: u32 = 0x0048_d150;
const DLC_PACKAGE_NAME: u32 = 0x00b0_08d0;
const DLC_PACKAGE_TAG: u32 = 0x00b0_08e0;
const DLC_SYSTEM_UTILITY_INSTANCE: u32 = 0x00af_26c0;
const DOOR_SET_MINIMAL_USE: u32 = 0x0051_8030;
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
const EXTRA_DATA_LIST: u32 = 0x005d_43c0;
const F32_01013D84: u32 = 0x0101_3d84;
const F32_01016248: u32 = 0x0101_6248;
const F32_010181BC: u32 = 0x0101_81bc;
const F32_0101B268: u32 = 0x0101_b268;
const F32_0101E2BC: u32 = 0x0101_e2bc;
const F32_0101E580: u32 = 0x0101_e580;
const FACE_GEN_COORD_VALUE: u32 = 0x011d_59f0;
const FACE_GEN_OUTPUT_MODEL_MAP: u32 = 0x0064_fe80;
const FALLOFF_BASE_COLOUR: u32 = 0x011a_9be0;
const FALLOFF_MAX_ANGLE: u32 = 0x0102_49d8;
const FALLOUT_INI_NAME: u32 = 0x011a_2ff0;
const FALLOUT_PREFS_INI_NAME: u32 = 0x011a_2ff8;
const FIELD_18: u32 = 0x0096_11e0;
const FIELD_1C: u32 = 0x0044_1110;
const FIELD_6C: u32 = 0x005e_3fa0;
const FIELD_8: u32 = 0x0044_ddc0;
const FIELD_90: u32 = 0x0051_6bf0;
const FIELD_FC: u32 = 0x0087_4480;
const FILE_FIND_FORM: u32 = 0x0047_34d0;
const FILE_GET_THREAD_SAFE_FILE: u32 = 0x0047_39b0;
const FILE_OPEN_TES: u32 = 0x0047_0c70;
const FIND_SUBSTRING: u32 = 0x0048_12f0;
const FIRST_TEXTURE: u32 = 0x0045_6510;
const FIX_PATH: u32 = 0x004a_fb00;
const FLAG_011CAE47: u32 = 0x011c_ae47;
const FLAG_200000: u32 = 0x0057_6d30;
const FLAG_ADDRESS: u32 = 0x0040_8d60;
const FLAG_BIT_1: u32 = 0x005a_60d0;
const FLAG_BIT_2: u32 = 0x005a_6150;
const FLOAT_AND_FLAGS_CONSTRUCT: u32 = 0x0043_d410;
const FLOAT_FN_004B1460: u32 = 0x004b_1460;
const FLOAT_FN_004B5510: u32 = 0x004b_5510;
const FLOAT_FN_004E4470: u32 = 0x004e_4470;
const FLOAT_FN_004E44B0: u32 = 0x004e_44b0;
const FLOAT_FN_004F6E40: u32 = 0x004f_6e40;
const FLOAT_FN_0057DD70: u32 = 0x0057_dd70;
const FLOAT_HALF_PI: u32 = 0x0103_9f00;
const FLOAT_MAX: u32 = 0x0040_4010;
const FLOAT_MIN: u32 = 0x0040_ebd0;
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
const FLOAT_TO_INT: u32 = 0x0040_6d90;
const FLOAT_VALUE_ADDRESS: u32 = 0x0040_3e20;
const FN_00413F40: u32 = 0x0041_3f40;
const FN_00419700: u32 = 0x0041_9700;
const FN_00430830: u32 = 0x0043_0830;
const FN_0043C490: u32 = 0x0043_c490;
const FN_00440DA0: u32 = 0x0044_0da0;
const FN_00446390: u32 = 0x0044_6390;
const FN_0044AC20: u32 = 0x0044_ac20;
const FN_0044DDC0: u32 = 0x0044_ddc0;
const FN_0044F560: u32 = 0x0044_f560;
const FN_00450B80: u32 = 0x0045_0b80;
const FN_00450F90: u32 = 0x0045_0f90;
const FN_00453470: u32 = 0x0045_3470;
const FN_00454B30: u32 = 0x0045_4b30;
const FN_00456610: u32 = 0x0045_6610;
const FN_00456B10: u32 = 0x0045_6b10;
const FN_00456BE0: u32 = 0x0045_6be0;
const FN_00456C70: u32 = 0x0045_6c70;
const FN_0045C670: u32 = 0x0045_c670;
const FN_00461130: u32 = 0x0046_1130;
const FN_004818E0: u32 = 0x0048_18e0;
const FN_00482090: u32 = 0x0048_2090;
const FN_004821A0: u32 = 0x0048_21a0;
const FN_00487F70: u32 = 0x0048_7f70;
const FN_004A5FF0: u32 = 0x004a_5ff0;
const FN_004A8BB0: u32 = 0x004a_8bb0;
const FN_004CBA70: u32 = 0x004c_ba70;
const FN_004DC060: u32 = 0x004d_c060;
const FN_004DC0A0: u32 = 0x004d_c0a0;
const FN_004DC110: u32 = 0x004d_c110;
const FN_004DE490: u32 = 0x004d_e490;
const FN_004E4470: u32 = 0x004e_4470;
const FN_004ED900: u32 = 0x004e_d900;
const FN_00533FB0: u32 = 0x0053_3fb0;
const FN_0054E640: u32 = 0x0054_e640;
const FN_00558310: u32 = 0x0055_8310;
const FN_00575400: u32 = 0x0057_5400;
const FN_005A2E20: u32 = 0x005a_2e20;
const FN_005E01B0: u32 = 0x005e_01b0;
const FN_005E0200: u32 = 0x005e_0200;
const FN_00606540: u32 = 0x0060_6540;
const FN_0063E860: u32 = 0x0063_e860;
const FN_00653270: u32 = 0x0065_3270;
const FN_006629F0: u32 = 0x0066_29f0;
const FN_006FA820: u32 = 0x006f_a820;
const FN_00704AF0: u32 = 0x0070_4af0;
const FN_007D6BB0: u32 = 0x007d_6bb0;
const FN_007F7880: u32 = 0x007f_7880;
const FN_00800AC0: u32 = 0x0080_0ac0;
const FN_00800D50: u32 = 0x0080_0d50;
const FN_00800E50: u32 = 0x0080_0e50;
const FN_00800ED0: u32 = 0x0080_0ed0;
const FN_008248E0: u32 = 0x0082_48e0;
const FN_0084E3A0: u32 = 0x0084_e3a0;
const FN_0093A7A0: u32 = 0x0093_a7a0;
const FN_00961E30: u32 = 0x0096_1e30;
const FN_00B5A8C0: u32 = 0x00b5_a8c0;
const FN_00BA8B60: u32 = 0x00ba_8b60;
const FN_00C5AE70: u32 = 0x00c5_ae70;
const FORMAT_BYTES: u32 = 0x0103_96d8;
const FORMAT_KB: u32 = 0x0103_96e4;
const FORMAT_MB: u32 = 0x0103_96ec;
const FORM_BLOCK_1E8: u32 = 0x0050_4e60;
const FORM_FLAG_TEST: u32 = 0x004f_d420;
const FORM_GET_FILE: u32 = 0x0048_4e60;
const FORM_ID: u32 = 0x0084_e3a0;
const FORM_LIST_ITEMS: u32 = 0x0050_0940;
const FORM_SET_FLAG_10: u32 = 0x0069_3ef0;
const FORM_TEST_FLAG_10: u32 = 0x0050_d4a0;
const FORM_TYPE: u32 = 0x0040_1170;
const FTOL: u32 = 0x00ec_62c0;
const GET_ACTION_REF: u32 = 0x0057_2e30;
const GET_BASE_FORM: u32 = 0x007a_f430;
const GET_CALC_LEVEL: u32 = 0x0056_7e10;
const GET_CONTAINER_CHANGES: u32 = 0x0041_8520;
const GET_D3D_FORMAT_STRING: u32 = 0x00e7_a9a0;
const GET_D3D_TEXTURE: u32 = 0x0059_bb30;
const GET_FULL_NAME: u32 = 0x0048_2720;
const GET_IMAGE_SPACE_MANAGER: u32 = 0x004e_3270;
const GET_INVENTORY_CHANGES: u32 = 0x004b_f220;
const GET_ITEM_COUNT_CONDITION: u32 = 0x0059_d8e0;
const GET_LOCAL_MAP_SCALE: u32 = 0x0087_9d90;
const GET_MAP_MARKER_DATA: u32 = 0x0056_9060;
const GET_MODEL_CACHE: u32 = 0x0065_2110;
const GET_OWNER: u32 = 0x0056_7790;
const GET_PICK_UP_SOUND_NAME: u32 = 0x008a_dcf0;
const GET_PROCESS: u32 = 0x008d_8520;
const GET_WORLD_SPACE: u32 = 0x0057_5d70;
const GLOBAL_0011DEA0C: u32 = 0x011d_ea0c;
const GLOBAL_0011DEA10: u32 = 0x011d_ea10;
const GLOBAL_011E090C: u32 = 0x011e_090c;
const GUARD_CONSTRUCT: u32 = 0x0040_4eb0;
const GUARD_DESTRUCT: u32 = 0x0040_4ee0;
const HASH_TABLE_011C54C0: u32 = 0x011c_54c0;
const HASH_TABLE_FIRST: u32 = 0x004b_9ba0;
const HASH_TABLE_NEXT: u32 = 0x006b_7f20;
const HAS_ACTION: u32 = 0x0057_2d30;
const HUNDRED: u32 = 0x0101_7a40;
const IMAGE_SPACE_ARRAY_GET: u32 = 0x004e_bbc0;
const IMAGE_SPACE_MODIFIER_INSTANCE_STOP: u32 = 0x0052_93f0;
const INTERFACE_GET_178_OBJECT: u32 = 0x0070_5950;
const INTERFACE_GET_1DC_OBJECT: u32 = 0x0070_5910;
const INTERFACE_GET_PIPBOY: u32 = 0x0070_5990;
const KEYWORD_COORD: u32 = 0x0103_d0a4;
const KEYWORD_EXPRESSION: u32 = 0x0103_d0d4;
const KEYWORD_MODIFIER: u32 = 0x0103_d0ac;
const KEYWORD_PHONEME: u32 = 0x0103_d0b8;
const KEYWORD_RESET: u32 = 0x0103_d09c;
const LIST_APPEND: u32 = 0x005a_e3d0;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_COUNT: u32 = 0x005a_e380;
const LIST_COUNT_NON_NULL: u32 = 0x005a_e380;
const LIST_DELETE: u32 = 0x0047_02f0;
const LIST_DESTRUCT: u32 = 0x0046_ffb0;
const LIST_GET: u32 = 0x0096_8670;
const LIST_HEAD_AT_6C: u32 = 0x0043_b5d0;
const LIST_IS_EMPTY: u32 = 0x0082_56d0;
const LIST_ITEM_PTR: u32 = 0x0068_15c0;
const LIST_NEXT: u32 = 0x0072_6070;
const LIST_OWNER_011DEA10: u32 = 0x011d_ea10;
const LIST_POP_FRONT: u32 = 0x0063_f7b0;
const LIST_PRE_DESTRUCT: u32 = 0x0047_0470;
const LOD_LAND_OBJECT: u32 = 0x004e_a9a0;
const LOD_OBJECTS_OBJECT: u32 = 0x004e_a9c0;
const LOD_OBJECT_GET_FLAG: u32 = FN_00456610;
const LOD_OBJECT_SET_FLAG: u32 = FN_00450F90;
const LOD_TREES_OBJECT: u32 = 0x004e_a9e0;
const LOD_WATER_OBJECT: u32 = 0x0043_b230;
const LOG_STUB: u32 = 0x005b_5e40;
const LOOKUP_005E0860: u32 = 0x005e_0860;
const MAKE_TRIANGLE: u32 = 0x004b_3570;
const MAP_MARKER_GET_HIDDEN: u32 = 0x0043_8f10;
const MAP_MARKER_GET_TRAVEL_LOC: u32 = 0x0043_8ef0;
const MAP_MARKER_SET_TRAVEL_LOC: u32 = 0x0044_de80;
const MAP_MARKER_SET_VISIBLE: u32 = 0x0044_de40;
const MARKER_BOTTOM: u32 = 0x0102_295c;
const MARKER_RIGHT_X: u32 = 0x0101_6248;
const MARKER_TOP_Y: u32 = 0x0101_6088;
const MATRIX_011A9448: u32 = 0x011a_9448;
const MEMSET: u32 = 0x00ec_61c0;
const MEM_STATS_FILE_CONSTRUCT: u32 = 0x0087_83c0;
const MEM_STATS_FILE_DESTRUCT: u32 = 0x0087_84d0;
const MEM_STATS_OUTPUT_GET: u32 = 0x0040_1020;
const MEM_STATS_OUTPUT_SET: u32 = 0x00aa_47c0;
const MIDDLE_HIGH_PROCESS_SAVED_ACQUIRE: u32 = 0x008d_8520;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_LOADER_OUTPUT_MODEL_MAP: u32 = 0x0044_3270;
const MODIFIER_NAME: u32 = 0x005d_d840;
const MSG_LOADED_AREA_MEGABYTES: u32 = 0x0103_994c;
const NAME_TEXT: u32 = 0x0043_b1b0;
const NEXT_TEXTURE: u32 = 0x0055_b980;
const NI_ALLOC: u32 = 0x00aa_13e0;
const NI_ALLOC_SHORTS: u32 = 0x00aa_1070;
const NI_AV_OBJECT_ATTACH_PROPERTY: u32 = 0x0043_9410;
const NI_COLOR_A_CONSTRUCT: u32 = 0x0041_4430;
const NI_MATRIX_FROM_Z_ANGLE: u32 = 0x004a_0c90;
const NI_MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const NI_NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const NI_POINT2_CONSTRUCT: u32 = 0x0045_2dc0;
const NI_POINT3_CONSTRUCT: u32 = 0x0041_6870;
const NI_POINTER_ASSIGN: u32 = 0x006e_5cc0;
const NI_POINTER_COPY_CONSTRUCT: u32 = 0x0055_9a40;
const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
const NI_POINTER_GET: u32 = 0x0055_9450;
const NI_POINTER_INIT: u32 = 0x0063_3c90;
const NI_POINTER_SET: u32 = 0x0066_b0d0;
const NI_TEXTURING_PROPERTY_CONSTRUCT: u32 = 0x00a6_aa40;
const NI_TEXTURING_PROPERTY_SET_BASE_CLAMP_MODE: u32 = 0x004f_3200;
const NI_TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4410;
const NODE_APPLY: u32 = 0x00a5_9c60;
const NODE_CHILD_AT: u32 = 0x0043_b4a0;
const NODE_CHILD_COUNT: u32 = 0x0043_b480;
const NODE_GET_ATTACHED_OBJECT: u32 = 0x0068_38b0;
const NODE_SET_LOCAL_ROTATE: u32 = 0x0043_fa80;
const NODE_SET_LOCAL_TRANSLATE: u32 = 0x0044_0460;
const NODE_SET_LOCAL_TRANSLATE_XYZ: u32 = 0x004b_c1f0;
const NODE_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const NODE_UPDATE_WITH_DATA: u32 = 0x00a5_9c60;
const NODE_VTABLE: u32 = 0x0950_0000;
const OBJECT_ACTION_005F64F0: u32 = 0x005f_64f0;
const OBJECT_FLAGS_CHANGED: u32 = 0x005f_5800;
const OBJECT_POINTER_011D96C0: u32 = 0x011d_96c0;
const ONE_DOUBLE: u32 = 0x0101_2070;
const OPERATOR_NEW: u32 = 0x0040_1000;
const PARSE_PARAMETERS: u32 = 0x005a_ccb0;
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
const PHONEME_NAME: u32 = 0x005d_d850;
const PICKUP_VOLUME: u32 = 0x0101_62c0;
const PIPBOY_RADIO_ENABLE: u32 = 0x0083_24e0;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_GET_INVENTORY_MENU_OBJECT: u32 = 0x0049_0f80;
const PLAYER_GET_PERSON_OBJECT: u32 = 0x0095_0bb0;
const PLAYER_IS_THIRD_PERSON: u32 = 0x004e_af60;
const PLAYER_LAST_EXT_DOOR: u32 = 0x604;
const PLAYER_LIST_HEAD: u32 = 0x005a_6260;
const PLAYER_POSITION_SLOT: u32 = 0x1f4;
const PLUS_4: u32 = 0x0071_7e50;
const POINT3_ADD_ASSIGN: u32 = 0x0063_c8a0;
const POINT3_SUBTRACT: u32 = 0x0043_9ef0;
const POINTER_011DE134: u32 = 0x011d_e134;
const POINTER_AT_78: u32 = 0x0053_7bd0;
const POINTER_AT_D8: u32 = 0x0049_6940;
const PRINT_LINE: u32 = 0x0070_3c80;
const PROCESS_LISTS_TURN_OFF_MOVEMENT_IN_HIGH: u32 = 0x0097_1ba0;
const PUT_NUMERIC_ID_IN_DOUBLE: u32 = 0x005a_cc70;
const QUARTER: u32 = 0x0102_90b0;
const QUERY_BS_STRING_APPEND: u32 = 0x0040_4820;
const QUERY_BS_STRING_CONSTRUCT: u32 = 0x0040_37b0;
const QUERY_BS_STRING_DESTRUCT: u32 = 0x0040_37d0;
const QUERY_CHECK_QUEST_TARGET_UPDATE: u32 = 0x0095_2c30;
const QUERY_CONSOLE_PRINT: u32 = 0x0070_3c00;
const QUERY_FORM_TYPE: u32 = 0x0040_1170;
const QUERY_GET_BASE_FORM: u32 = 0x007a_f430;
const QUERY_LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const QUERY_LIST_COUNT: u32 = 0x005b_e5c0;
const QUERY_LIST_DESTRUCT: u32 = 0x0046_ffb0;
const QUERY_LIST_ITEM_PTR: u32 = 0x0068_15c0;
const QUERY_LIST_NEXT: u32 = 0x0072_6070;
const QUERY_MEMSET: u32 = 0x00ec_61c0;
const QUERY_NI_POINTER_ASSIGN: u32 = 0x006e_5cc0;
const QUERY_NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
const QUERY_NI_POINTER_SET: u32 = 0x0066_b0d0;
const QUERY_OPERATOR_NEW: u32 = 0x0040_1000;
const QUERY_PARSE_PARAMETERS: u32 = 0x005a_ccb0;
const QUERY_PLAYER: u32 = 0x011d_ea3c;
const QUERY_PLUS_4: u32 = 0x0071_7e50;
const QUERY_SPRINTF_S: u32 = 0x0040_6d00;
const QUERY_TLS_ECHO: u32 = 0x268;
const QUERY_VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const QUERY_VECTOR_DESTRUCT: u32 = 0x00ec_5fce;
const QUERY_ZERO_FILL: u32 = 0x0040_3d30;
const QUEST_STAGE_LIST: u32 = 0x005d_43c0;
const RADIAL_BLUR_INSTANCE: u32 = 0x011c_ae48;
const RADIAL_BLUR_TRIGGER: u32 = 0x0052_a440;
const RADIANS_TO_DEGREES: u32 = 0x0102_f248;
const READ_POINTER: u32 = 0x0055_9450;
const RECURSE_REMOVE_FROM_PALETTE: u32 = 0x00a6_e8e0;
const REFERENCE_BASE_FORM: u32 = 0x0041_81e0;
const REFR_GET_INTERIOR: u32 = 0x0057_5d10;
const REFR_GET_NAME_TEXT: u32 = 0x0055_d520;
const REFR_GET_PARENT_CELL: u32 = 0x008d_6f30;
const REFR_GET_WORLD_SPACE: u32 = 0x0057_5d70;
const REF_ANIMATION: u32 = 0x308;
const REF_FLAG_218: u32 = 0x300;
const REF_NODE: u32 = 0x304;
const REF_OBJECT_1AC: u32 = 0x314;
const REF_OBJECT_1B0: u32 = 0x310;
const REF_TARGET: u32 = 0x30c;
const RTTI_ACTOR: u32 = 0x0118_46d4;
const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const SCENE_GRAPH_WINDOW_ADD_OBJECT: u32 = 0x004d_64c0;
const SCENE_GRAPH_WINDOW_CONSTRUCT: u32 = 0x004d_61b0;
const SCENE_GRAPH_WINDOW_FILL: u32 = 0x004d_65a0;
const SEEN_DATA_DRAW_SLOT: u32 = 0x4;
const SETTING_INT_VALUE_ADDRESS: u32 = 0x0043_d4d0;
const SETTING_SET_FLOAT: u32 = 0x004e_d780;
const SETTING_STEP: u32 = 0x005e_0830;
const SET_ACTION: u32 = 0x0057_2d50;
const SET_BYTE_11: u32 = 0x0085_1d70;
const SET_CAN_NOT_WEAR: u32 = 0x0041_ab70;
const SET_FACE_GEN_MODE_BYTE: u32 = 0x005d_d860;
const SET_FALLOFF_RECURSE: u32 = 0x00b6_fa40;
const SET_REFRACTION_RECURSE: u32 = 0x00b6_8770;
const SET_ROOT_MAP_SPACE: u32 = 0x0070_9d20;
const SET_WEAPON_MOD_SLOT: u32 = 0x0042_e380;
const SHOW_MENU_FOR_00704FC0: u32 = 0x0070_4fc0;
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const SKY_CLEAR_OVERRIDE_WEATHER: u32 = 0x0081_bc50;
const SKY_FORCE_WEATHER: u32 = 0x0063_d0e0;
const SKY_GET_CURRENT_CLIMATE: u32 = 0x0084_e3a0;
const SKY_GET_CURRENT_WEATHER: u32 = 0x0044_edb0;
const SKY_GET_INSTANCE: u32 = 0x0046_dd00;
const SKY_SET_CURRENT_CLIMATE: u32 = 0x0063_c8f0;
const SLOT_INTERFACE_3D_SCENE: u32 = 0x011d_eca4;
const SLOT_INTERFACE_SCENE: u32 = 0x011d_ee84;
const SLOT_SPLATTER_SCENE: u32 = 0x011c_786c;
const SPRINTF_S: u32 = 0x0040_6d00;
const STAGE_INDEX: u32 = 0x0093_73f0;
const STRCAT_S: u32 = 0x0040_6d50;
const STRCPY_S: u32 = 0x0040_6d30;
const STRICMP: u32 = 0x0040_4dc0;
const STRING_COLLECTOR_CLEAR: u32 = 0x005e_03d0;
const STRING_COLLECTOR_CONSTRUCT: u32 = 0x004d_9100;
const STRING_COLLECTOR_COUNT: u32 = 0x0065_8930;
const STRING_COLLECTOR_STRING_ADDRESS: u32 = 0x0087_7a30;
const STRLEN: u32 = 0x00ec_6130;
const STRNCPY_S: u32 = 0x004a_dd50;
const SYSTEM_UTILITY_INSTANCE: u32 = 0x00af_2640;
const TARGET_MODIFIERS: u32 = 0x500;
const TARGET_PHONEMES: u32 = 0x400;
const TERRAIN_MANAGER_UPDATE: u32 = 0x006f_ca90;
const TES_ADD_TEMP_DEBUG_OBJECT: u32 = 0x0045_8e20;
const TES_CONTAINER_CONSTRUCT: u32 = 0x0048_1610;
const TES_CONTAINER_DESTRUCT: u32 = 0x0048_1680;
const TES_GET_GRID_CELL_SLOT: u32 = 0x0045_7050;
const TES_GET_WORLD_SPACE: u32 = 0x004f_d3e0;
const TES_NPC_GET_RACE: u32 = 0x004a_c110;
const TES_NPC_INIT_HEAD: u32 = 0x0060_7370;
const TES_NPC_UPDATE_HEAD: u32 = 0x0060_7420;
const TES_RACE_GET_FACE_GEN_DATA: u32 = 0x0061_41f0;
const TEXTURE_IS_SOURCE: u32 = 0x0043_b300;
const TEXTURE_KIND: u32 = 0x0043_c430;
const TEXTURE_MAP_CONSTRUCT: u32 = 0x00a6_9dd0;
const TEXTURE_MAP_SET_TEXTURE: u32 = 0x004d_c540;
const TEXTURE_USE_MAP_ADD_NODE: u32 = 0x004a_a3d0;
const TEXTURE_USE_MAP_ADD_SCENE: u32 = 0x004a_abb0;
const TEXTURE_USE_MAP_CONSTRUCT: u32 = 0x004a_8f50;
const TEXTURE_USE_MAP_DESTRUCT: u32 = 0x004a_a340;
const TEXTURE_USE_MAP_TOTAL_SIZE: u32 = 0x004a_a890;
const TEXTURE_USE_MAP_WRITE_TO_FILE: u32 = 0x004a_a900;
const TEXT_ALL: u32 = 0x0103_9efc;
const TEXT_BUILDINGS: u32 = 0x0103_9e94;
const TEXT_CUSTOM_INI: u32 = 0x0103_9c8c;
const TEXT_LAND: u32 = 0x0103_9ed0;
const TEXT_OBJECTS: u32 = 0x0103_9ea0;
const TEXT_TREES: u32 = 0x0103_9eb8;
const TEXT_WATER: u32 = 0x0102_36fc;
const TILE_GET_MENU: u32 = 0x00a0_3c90;
const TILE_GET_MENU_BY_CLASS: u32 = 0x00a0_9030;
const TITLE_PLAYER_FIRST_PERSON: u32 = 0x0103_9d80;
const TITLE_PLAYER_THIRD_PERSON: u32 = 0x0103_9d94;
const TLS_ACTIVATE_DEPTH: u32 = 0x28c;
const TLS_ECHO: u32 = 0x268;
const TRIVIAL_CONSTRUCT: u32 = 0x0068_15c0;
const UPDATE_DATA_CONSTRUCT: u32 = 0x0043_d410;
const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const VECTOR_CONSTRUCT_NOOP: u32 = 0x0068_15c0;
const VECTOR_CONSTRUCT_SIMPLE: u32 = 0x0040_1050;
const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;
const VECTOR_ONES: u32 = 0x010e_c7f0;
const VECTOR_SPLAT_X: u32 = 0x0056_1240;
const VECTOR_STORE_THREE: u32 = 0x0045_8620;
const V_ANIMATION: u32 = 0x0900_01e4;
const V_ATTACH: u32 = 0x0900_0022;
const V_BASE_DATA: u32 = 0x0900_01e8;
const V_COLLECTOR_DELETE: u32 = 0x0900_0060;
const V_DRAW: u32 = 0x0900_0021;
const V_ENTRY_94: u32 = 0x0900_0094;
const V_FALSE: u32 = 0x0900_0002;
const V_FLAG_218: u32 = 0x0900_0218;
const V_FLAG_F0: u32 = 0x0900_00f0;
const V_FLAG_FC: u32 = 0x0900_00fc;
const V_GET_PHONEME: u32 = 0x0900_00a4;
const V_IS_ACTOR: u32 = 0x0900_0100;
const V_KIND: u32 = 0x0900_0010;
const V_NAME: u32 = 0x0900_0130;
const V_NINE: u32 = 0x0900_0003;
const V_NODE: u32 = 0x0900_01d0;
const V_NODE_DATA: u32 = 0x0900_000c;
const V_NODE_E8: u32 = 0x0900_00e8;
const V_OBJECT_1AC: u32 = 0x0900_01ac;
const V_OBJECT_1B0: u32 = 0x0900_01b0;
const V_POSITION: u32 = 0x0900_0020;
const V_PROCESS_58: u32 = 0x0900_0058;
const V_PROCESS_794: u32 = 0x0900_0794;
const V_PROCESS_79C: u32 = 0x0900_079c;
const V_PROCESS_7A4: u32 = 0x0900_07a4;
const V_RECORD: u32 = 0x0900_0004;
const V_REFERENCE_1A4: u32 = 0x0900_01a4;
const V_REFERENCE_224: u32 = 0x0900_0224;
const V_REFERENCE_318: u32 = 0x0900_0318;
const V_REFERENCE_320: u32 = 0x0900_0320;
const V_RESET: u32 = 0x0900_00b4;
const V_SETTING_1C: u32 = 0x0900_001c;
const V_SETTING_20: u32 = 0x0900_0020;
const V_SETTING_24: u32 = 0x0900_0024;
const V_SET_EXPRESSION: u32 = 0x0900_0114;
const V_SET_MODIFIERS: u32 = 0x0900_00f0;
const V_SET_PHONEMES: u32 = 0x0900_00ec;
const V_TARGET: u32 = 0x0900_01b8;
const V_TRUE: u32 = 0x0900_0001;
const WCSTOMBS_S: u32 = 0x00ec_ad86;
const WEARING_OBJECT: u32 = 0x004b_fda0;
const WORLD_SPACE_GET_CELL_FROM_CELL_COORD: u32 = 0x0058_75a0;
const WORLD_SPACE_GET_TERRAIN_MANAGER: u32 = 0x0058_6170;
const WRITE_PRIVATE_PROFILE_STRING: u32 = 0x00fd_f0bc;
const ZERO_FILL: u32 = 0x0040_3d30;

type Record = std::rc::Rc<std::cell::RefCell<Vec<Vec<u32>>>>;
struct LocalMapRecords {
    shapes: Record,

    tile_moves: Record,

    node_moves: Record,

    seen_points: Record,

    triangles: Record,
}
struct FaceGen {
    a: ScriptArgs,
    query_reference: u32,
    holder_1b0: u32,
}
fn accept(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register_double(*addr, |_, _| Ret::default());
    }
}

fn actor_cast_double(e: &mut Engine) {
    e.register_double(DYNAMIC_CAST, |e, a| {
        assert_eq!(a[1..], [0, RTTI_TES_OBJECT_REFR, RTTI_ACTOR, 0]);
        (if a[0] != 0 && e.mem.u8(a[0] + 0xf0) != 0 {
            a[0]
        } else {
            0
        })
        .into_ret()
    });
    e.register_double(REFR_GET_NAME_TEXT, |_, a| (a[0] + 0x1000).into_ret());
}

fn add_item_engine(e: &mut Engine) {
    engine(e);
    e.register_double(GET_CALC_LEVEL, |_, _| 0x0001_0007u32.into_ret());
    accept(
        e,
        &[
            TES_CONTAINER_CONSTRUCT,
            TES_CONTAINER_DESTRUCT,
            FN_00487F70,
            FN_004818E0,
            FN_00482090,
            FN_004821A0,
            FN_00606540,
        ],
    );
    e.register_double(FN_00446390, |_, _| 5u32.into_ret());
    e.set_global(ADD_ITEM_FLOAT, 3.5f32);
}

fn answer(e: &mut Engine, address: u32, value: u32) {
    e.register_double(address, move |_, _| value.into_ret());
}

fn assert_debug_node_shown(e: &Engine, node: u32) {
    assert_eq!(calls(e, UPDATE_DATA_CONSTRUCT).len(), 1);
    assert_eq!(calls(e, UPDATE_DATA_CONSTRUCT)[0][1..], [0, 0, 0]);
    assert_eq!(calls(e, NODE_UPDATE_WITH_DATA)[0][0], node);
    assert_eq!(calls(e, NODE_UPDATE_PROPERTIES), vec![vec![node]]);
    assert_eq!(
        calls(e, TES_ADD_TEMP_DEBUG_OBJECT),
        vec![vec![0x7000, node, 30.0f32.to_bits()]]
    );
}

fn big_player(e: &mut Engine) -> u32 {
    let player = e.mem.alloc(0x1000);
    e.set_global(QUERY_PLAYER, player);
    player
}

fn bool_double(e: &mut Engine, address: u32, value: bool) {
    e.register_double(address, move |_, _| value.into_ret());
}

fn calls(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == addr)
        .map(|(_, words)| words.clone())
        .collect()
}

fn cast_double(e: &mut Engine) {
    e.register_double(DYNAMIC_CAST, |e, a| {
        assert_eq!(a[1..], [0, RTTI_TES_OBJECT_REFR, RTTI_ACTOR, 0]);
        (if e.mem.u8(a[0] + 0xf0) != 0 { a[0] } else { 0 }).into_ret()
    });
}

fn code_record_doubles(e: &mut Engine, method: u32, answer_byte: u32) {
    answer(e, CODE_RECORDS, 0x5000);
    answer(e, method, answer_byte);
    nothing(e, QUERY_SPRINTF_S);
}

fn command(e: &mut Engine, this_obj: u32) -> ScriptArgs {
    let result = e.mem.alloc(8);
    ScriptArgs {
        param_info: 1,
        script_data: 2,
        this_obj: Ptr::new(this_obj),
        containing_obj: Ptr::NULL,
        script_obj: Ptr::new(5),
        event_list: 6,
        result: Ptr::new(result),
        opcode_offset: 8,
    }
}

fn debug_world(e: &mut Engine, position: [f32; 3]) -> (u32, u32) {
    let at = e.mem.alloc(12);
    for (i, v) in position.iter().enumerate() {
        e.mem.set_f32(at + 4 * i as u32, *v);
    }
    e.register_double(V_POSITION, move |_, _| at.into_ret());
    let player = object_with(e, &[(PLAYER_POSITION_SLOT, V_POSITION)]);
    e.set_global(PLAYER, player);
    e.set_global(GLOBAL_0011DEA10, 0x7000u32);
    e.set_global(DEBUG_OBJECT_SECONDS, 30.0f32);
    e.set_global(DOUBLE_MINUS_ONE, -1.0f64);
    e.set_global(DOUBLE_ZERO, 0.0f64);
    e.set_global(DOUBLE_TWO, 2.0f64);
    e.set_global(DOUBLE_FOUR, 4.0f64);
    e.set_global(DOUBLE_TEN, 10.0f64);
    e.set_global(DOUBLE_4096, 4096.0f64);
    for i in 0..9u32 {
        e.set_global(
            MATRIX_011A9448 + 4 * i,
            [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0][i as usize],
        );
    }
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(NI_ALLOC, |e, a| e.mem.alloc(a[0]).into_ret());
    e.put_vtable(NODE_VTABLE, &[0; 56]);
    e.mem.set_u32(NODE_VTABLE + 0xdc, V_ATTACH);
    e.register_double(V_ATTACH, |_, _| Ret::default());
    e.register_double(NI_NODE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], NODE_VTABLE);
        a[0].into_ret()
    });
    e.register_double(NI_POINT3_CONSTRUCT, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
        }
        a[0].into_ret()
    });
    accept(
        e,
        &[
            UPDATE_DATA_CONSTRUCT,
            NODE_UPDATE_WITH_DATA,
            NODE_UPDATE_PROPERTIES,
            TES_ADD_TEMP_DEBUG_OBJECT,
            NODE_SET_LOCAL_ROTATE,
        ],
    );
    e.register_double(NI_MATRIX_FROM_Z_ANGLE, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    (player, at)
}

fn dlc_doubles(e: &mut Engine, list: u32) {
    e.register_double(SYSTEM_UTILITY_INSTANCE, |_, _| 0x500u32.into_ret());
    e.register_double(DLC_SYSTEM_UTILITY_INSTANCE, |_, a| {
        (a[0] + 0x100).into_ret()
    });
    e.register_double(DLC_LIST_HEAD, move |_, a| {
        assert_eq!(a, [0x600]);
        list.into_ret()
    });
}

fn dlc_installed_world(e: &mut Engine, packages: &[Option<&str>]) -> u32 {
    query_list_doubles(e);
    e.register_double(DLC_PACKAGE_TAG, |_, _| 0xaaaau32.into_ret());
    e.register_double(DLC_PACKAGE_NAME, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(WCSTOMBS_S, |e, a| {
        let text = e.mem.cstr(a[3]);
        e.mem.write(a[1], &text);
        e.mem.set_u8(a[1] + text.len() as u32, 0);
        Ret::default()
    });
    e.register_double(STRICMP, |e, a| {
        let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
        (!first.eq_ignore_ascii_case(&second) as u32).into_ret()
    });
    nothing(e, QUERY_SPRINTF_S);
    e.register_double(QUERY_PARSE_PARAMETERS, |e, a| {
        e.mem.write(a[7], b"NVDLC03\0");
        true.into_ret()
    });
    let mut next = 0;
    for package in packages.iter().rev() {
        let item = match package {
            Some(name) => {
                let text = e.mem.alloc(32);
                e.mem.write(text, name.as_bytes());
                let query_object = e.mem.alloc(8);
                e.mem.set_u32(query_object, text);
                query_object
            }
            None => 0,
        };
        next = list_node(e, item, next);
    }
    next
}

fn engine(e: &mut Engine) {
    for page in [
        0x0101_2000,
        0x0101_6000,
        0x0102_3000,
        0x0103_9000,
        0x011c_3000,
        0x011d_d000,
        0x011d_e000,
        0x011e_0000,
        0x011f_1000,
        0x011f_6000,
        0x011f_9000,
    ] {
        e.map(page, 0x1000);
    }
    e.register_double(V_TRUE, |_, _| true.into_ret());
    e.register_double(V_FALSE, |_, _| false.into_ret());
    e.register_double(V_NINE, |_, _| 9u32.into_ret());
    e.register_double(V_RECORD, |_, _| Ret::default());
    for k in 0..4u32 {
        e.register_double(V_KIND + k, move |_, _| k.into_ret());
    }
    e.register_double(FORM_TYPE, |e, a| (e.mem.u8(a[0] + 4) as u32).into_ret());
    e.register_double(GET_BASE_FORM, |e, a| e.mem.u32(a[0] + 0x20).into_ret());
    e.register_double(EXTRA_DATA_LIST, |_, a| (a[0] + 0x44).into_ret());
    e.register_double(NI_POINTER_GET, |e, a| e.mem.u32(a[0]).into_ret());
    list_doubles(e);
}

fn engine_b(e: &mut Engine) {
    engine(e);
    for page in [
        0x0101_1000,
        0x0101_7000,
        0x0101_8000,
        0x0101_a000,
        0x0101_d000,
        0x0101_e000,
        0x0102_0000,
        0x0102_2000,
        0x0118_c000,
        0x0119_b000,
        0x011a_2000,
        0x011a_9000,
        0x011c_6000,
        0x011c_a000,
        0x011c_b000,
        0x011f_2000,
        0x011f_4000,
        0x0126_8000,
    ] {
        e.map(page, 0x1000);
    }
}

fn engine_c(e: &mut Engine) {
    engine_b(e);
    for page in [0x0102_4000, 0x0126_7000] {
        e.map(page, 0x1000);
    }
}

fn engine_d(e: &mut Engine) {
    engine_c(e);
    for page in [
        0x011a_4000,
        0x011a_d000,
        0x011c_6000,
        0x011c_7000,
        0x011c_a000,
        0x011d_8000,
        0x011d_b000,
        0x011d_f000,
        0x011f_4000,
        0x0120_4000,
        0x0126_8000,
        0x0101_3000,
        0x0101_8000,
        0x0101_b000,
        0x0101_e000,
        0x0107_8000,
    ] {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
}

fn f(bits: u32) -> f32 {
    f32::from_bits(bits)
}

fn f64_words(value: f64) -> [u32; 2] {
    let bits = value.to_bits();
    [bits as u32, (bits >> 32) as u32]
}

fn face_gen_data_doubles(e: &mut Engine) {
    for address in [
        QUERY_VECTOR_CONSTRUCT,
        QUERY_VECTOR_DESTRUCT,
        ARRAY_94_CONSTRUCT,
        ARRAY_A4_CONSTRUCT,
        ARRAY_B4_CONSTRUCT,
        ARRAY_C4_CONSTRUCT,
        QUERY_LIST_CONSTRUCT,
        QUERY_LIST_DESTRUCT,
        LIST_PRE_DESTRUCT,
        ARRAY_RESET,
        ARRAY_94_DESTRUCT,
        ARRAY_A4_DESTRUCT,
        ARRAY_B4_DESTRUCT_WRAPPER,
        ARRAY_C4_DESTRUCT_WRAPPER,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
}

fn face_gen_setup(e: &mut Engine) -> FaceGen {
    query_engine(e);
    put_keywords(e);
    e.register_double(QUERY_MEMSET, |_, a| a[0].into_ret());
    e.register_double(QUERY_ZERO_FILL, |_, _| Ret::default());
    e.register_double(STRICMP, |e, a| {
        let first = e.mem.cstr(a[0]).to_ascii_lowercase();
        let second = e.mem.cstr(a[1]).to_ascii_lowercase();
        (first.cmp(&second) as i32 as u32).into_ret()
    });
    e.register_double(QUERY_SPRINTF_S, |_, _| Ret::default());
    e.register_double(QUERY_BS_STRING_CONSTRUCT, |_, _| Ret::default());
    e.register_double(QUERY_BS_STRING_DESTRUCT, |_, _| Ret::default());
    e.register_double(QUERY_BS_STRING_APPEND, |_, _| Ret::default());
    e.register_double(BS_STRING_COPY_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0xc0c0);
        e.mem.set_u32(a[0] + 4, 0x0505);
        a[0].into_ret()
    });
    e.register_double(PRINT_LINE, |_, _| Ret::default());
    e.register_double(EXPRESSION_NAME, |_, a| (0x5000 + a[0]).into_ret());
    e.register_double(PHONEME_NAME, |_, a| (0x6000 + a[0]).into_ret());
    e.register_double(MODIFIER_NAME, |_, a| (0x7000 + a[0]).into_ret());
    e.register_double(SET_FACE_GEN_MODE_BYTE, |_, _| Ret::default());

    e.register_double(V_TARGET, |e, a| e.mem.u32(a[0] + REF_TARGET).into_ret());
    e.register_double(V_OBJECT_1B0, |e, a| {
        e.mem.u32(a[0] + REF_OBJECT_1B0).into_ret()
    });
    e.register_double(V_OBJECT_1AC, |e, a| {
        e.mem.u32(a[0] + REF_OBJECT_1AC).into_ret()
    });
    e.register_double(V_FLAG_218, |e, a| e.mem.u32(a[0] + REF_FLAG_218).into_ret());
    e.register_double(V_NODE, |e, a| e.mem.u32(a[0] + REF_NODE).into_ret());
    e.register_double(V_ANIMATION, |e, a| {
        e.mem.u32(a[0] + REF_ANIMATION).into_ret()
    });
    e.register_double(V_BASE_DATA, |_, _| 0xda7a.into_ret());

    e.register_double(V_SET_EXPRESSION, |_, _| Ret::default());
    e.register_double(V_GET_PHONEME, |_, a| (a[1] as f32 / 10.0).into_ret());
    e.register_double(V_SET_PHONEMES, |e, a| {
        for i in 0..16 {
            let word = e.mem.u32(a[1] + 4 * i);
            e.mem.set_u32(a[0] + TARGET_PHONEMES + 4 * i, word);
        }
        Ret::default()
    });
    e.register_double(V_SET_MODIFIERS, |e, a| {
        for i in 0..17 {
            let word = e.mem.u32(a[1] + 4 * i);
            e.mem.set_u32(a[0] + TARGET_MODIFIERS + 4 * i, word);
        }
        Ret::default()
    });
    e.register_double(V_RESET, |_, _| Ret::default());
    let target = query_object_with(
        e,
        &[
            (0x114, V_SET_EXPRESSION),
            (0xa4, V_GET_PHONEME),
            (0xec, V_SET_PHONEMES),
            (0xf0, V_SET_MODIFIERS),
            (0xb4, V_RESET),
        ],
    );

    let values = e.mem.alloc(17 * 4);
    for i in 0..17 {
        e.mem.set_f32(values + 4 * i, 0.5 * i as f32);
    }
    e.mem.set_u32(target + 0xa8 + 0xc, values);
    e.mem.set_u32(target + 0xa8 + 0x10, 17);
    let holder_1b0 = query_object(e);
    let holder_1ac = query_object(e);
    let query_reference = query_object_with(
        e,
        &[
            (0x1b8, V_TARGET),
            (0x1b0, V_OBJECT_1B0),
            (0x1ac, V_OBJECT_1AC),
            (0x218, V_FLAG_218),
            (0x1d0, V_NODE),
            (0x1e4, V_ANIMATION),
            (0x1e8, V_BASE_DATA),
        ],
    );
    e.mem.set_u32(query_reference + REF_TARGET, target);
    e.mem.set_u32(query_reference + REF_OBJECT_1B0, holder_1b0);
    e.mem.set_u32(query_reference + REF_OBJECT_1AC, holder_1ac);
    let a = command(e, query_reference);
    FaceGen {
        a,
        query_reference,
        holder_1b0,
    }
}

fn fill_holder(e: &mut Engine, holder: u32) {
    e.mem.set_u8(holder + 0xec, 0xaa);
    e.mem.set_u8(holder + 0xd4, 0xaa);
    e.mem.set_u8(holder + 0xe3, 0xaa);
}

fn float_doubles(e: &mut Engine) {
    e.register_double(FLOAT_MIN, |_, a| {
        let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        (if y <= x { y } else { x }).into_ret()
    });
    e.register_double(FLOAT_MAX, |_, a| {
        let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        (if y < x { x } else { y }).into_ret()
    });
}

fn image_space_list(e: &mut Engine, worlds: &[Option<Option<u32>>]) -> Vec<u32> {
    let owner = e.mem.alloc(0x100);
    e.set_global(LIST_OWNER_011DEA10, owner);
    let mut nodes = vec![];
    for world in worlds {
        let node = e.mem.alloc(8);
        let query_object = match world {
            None => 0,
            Some(world) => {
                let query_object = query_object_with(e, &[(0x94, V_ENTRY_94)]);
                if let Some(world) = world {
                    let entry = e.mem.alloc(0x40);
                    e.mem.set_u32(entry + 0x1c, *world);
                    e.mem.set_u32(query_object + 0x10, entry);
                }
                query_object
            }
        };
        e.mem.set_u32(node, query_object);
        nodes.push(node);
    }
    for pair in nodes.windows(2) {
        e.mem.set_u32(pair[0] + 4, pair[1]);
    }
    let head = nodes.first().copied().unwrap_or(0);
    e.register_double(LIST_HEAD_AT_6C, move |_, _| head.into_ret());
    e.register_double(QUERY_LIST_ITEM_PTR, |_, a| a[0].into_ret());
    e.register_double(QUERY_LIST_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(NI_POINTER_COPY_CONSTRUCT, |e, a| {
        let source = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], source);
        a[0].into_ret()
    });
    e.register_double(READ_POINTER, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(V_ENTRY_94, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
    e.register_double(FIELD_1C, |e, a| e.mem.u32(a[0] + 0x1c).into_ret());
    nothing(e, QUERY_NI_POINTER_DESTRUCT);
    nodes
}

fn interface_doubles(e: &mut Engine) {
    e.map(0x7000, 0x1000);
    e.register_double(INTERFACE_GET_1DC_OBJECT, |_, _| 0x7100u32.into_ret());
    e.register_double(INTERFACE_GET_178_OBJECT, |_, _| 0x7200u32.into_ret());
    e.register_double(INTERFACE_GET_PIPBOY, |_, _| 0x7300u32.into_ret());
    e.register_double(FN_0044AC20, |e, a| {
        let word = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], word);
        Ret::default()
    });
}

fn leveled_list_doubles(e: &mut Engine) {
    answer(e, QUERY_OPERATOR_NEW, 0x9000);
    e.register_double(CONTAINER_ITEM_EXTRA_CONSTRUCT, |_, a| a[0].into_ret());
    nothing(e, CONTAINER_ITEM_EXTRA_SET_FLOAT);
    nothing(e, ADD_ITEM_00487A00);
}

fn list_doubles(e: &mut Engine) {
    e.register_double(LIST_IS_EMPTY, |e, a| {
        (e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0).into_ret()
    });
    e.register_double(LIST_ITEM_PTR, |_, a| a[0].into_ret());
    e.register_double(LIST_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(LIST_POP_FRONT, |e, a| {
        let head = a[0];
        let next = e.mem.u32(head + 4);
        if next != 0 {
            let item = e.mem.u32(next);
            let after = e.mem.u32(next + 4);
            e.mem.set_u32(head, item);
            e.mem.set_u32(head + 4, after);
        } else {
            e.mem.set_u32(head, 0);
        }
        Ret::default()
    });
    e.register_double(LIST_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        Ret::default()
    });
    e.register_double(LIST_APPEND, |e, a| {
        let item = e.mem.u32(a[1]);
        if item != 0 {
            let head = a[0];
            if e.mem.u32(head) == 0 {
                e.mem.set_u32(head, item);
            } else {
                let mut tail = head;
                while e.mem.u32(tail + 4) != 0 {
                    tail = e.mem.u32(tail + 4);
                }
                let node = e.mem.alloc(8);
                e.mem.set_u32(node, item);
                e.mem.set_u32(tail + 4, node);
            }
        }
        Ret::default()
    });
    e.register_double(LIST_DESTRUCT, |_, _| Ret::default());
    e.register_double(LIST_DELETE, |_, _| Ret::default());
    e.register_double(LIST_COUNT, |e, a| {
        let mut n = 0u32;
        let mut node = a[0];
        while node != 0 {
            if e.mem.u32(node) != 0 {
                n += 1;
            }
            node = e.mem.u32(node + 4);
        }
        n.into_ret()
    });
}

fn list_node(e: &mut Engine, item: u32, next: u32) -> u32 {
    let node = e.mem.alloc(8);
    e.mem.set_u32(node, item);
    e.mem.set_u32(node + 4, next);
    node
}

fn list_of(e: &mut Engine, items: &[u32]) -> u32 {
    let mut next = 0;
    for item in items.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, *item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    next
}

fn ln_engine(e: &mut Engine) {
    query_engine(e);
    e.register_double(CRT_DOUBLE_FN_00ECA920, |_, a| {
        let x = f64::from_bits(a[0] as u64 | (a[1] as u64) << 32);
        Ret {
            st0: x.ln(),
            ..Ret::default()
        }
    });
}

fn local_map_world(e: &mut Engine, position: [f32; 3], grid: u32) -> LocalMapRecords {
    let (_, _) = debug_world(e, position);
    let grid_value = e.mem.alloc(4);
    e.mem.set_u32(grid_value, grid);
    e.register_double(SETTING_INT_VALUE_ADDRESS, move |_, _| grid_value.into_ret());
    e.register_double(GET_LOCAL_MAP_SCALE, |_, _| 2.0f32.into_ret());
    e.register_double(REFR_GET_INTERIOR, |_, _| false.into_ret());
    e.register_double(REFR_GET_WORLD_SPACE, |_, _| 0x3000u32.into_ret());
    e.register_double(REFR_GET_PARENT_CELL, |_, _| 0x8000u32.into_ret());
    e.register_double(WORLD_SPACE_GET_CELL_FROM_CELL_COORD, |_, _| {
        0x3100u32.into_ret()
    });
    e.register_double(CELL_GET_SEEN_DATA, |_, _| 0u32.into_ret());
    e.register_double(FN_0054E640, |e, a| {
        e.mem.set_u32(a[1], 0x5555);
        Ret::default()
    });
    e.register_double(FLOAT_TO_INT, |_, a| {
        engine_core::x87::fistp(f64::from(f32::from_bits(a[0]))).into_ret()
    });
    e.register_double(NI_POINT2_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        a[0].into_ret()
    });
    e.register_double(NI_COLOR_A_CONSTRUCT, |e, a| {
        for i in 0..4 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
        }
        a[0].into_ret()
    });
    accept(e, &[VECTOR_CONSTRUCT_SIMPLE]);
    e.register_double(NI_ALLOC_SHORTS, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(TRIVIAL_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(NI_POINTER_INIT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(NI_POINTER_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    accept(
        e,
        &[
            NI_POINTER_DESTRUCT,
            TEXTURE_MAP_SET_TEXTURE,
            NI_TEXTURING_PROPERTY_SET_BASE_CLAMP_MODE,
            FN_00533FB0,
            NI_AV_OBJECT_ATTACH_PROPERTY,
        ],
    );
    e.register_double(NI_TEXTURING_PROPERTY_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(ARRAY_ELEMENT_ADDRESS, |_, a| (a[0] + 4 * a[1]).into_ret());
    e.register_double(TEXTURE_MAP_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(ARRAY_SET_ELEMENT, |e, a| {
        let value = e.mem.u32(a[2]);
        e.mem.set_u32(a[0] + 4 * a[1], value);
        Ret::default()
    });
    e.register_double(POINT3_ADD_ASSIGN, |e, a| {
        for i in 0..3 {
            let sum = e.mem.f32(a[0] + 4 * i) + e.mem.f32(a[1] + 4 * i);
            e.mem.set_f32(a[0] + 4 * i, sum);
        }
        Ret::default()
    });
    e.register_double(POINT3_SUBTRACT, |e, a| {
        for i in 0..3 {
            let difference = e.mem.f32(a[0] + 4 * i) - e.mem.f32(a[2] + 4 * i);
            e.mem.set_f32(a[1] + 4 * i, difference);
        }
        a[1].into_ret()
    });
    e.register_double(CELL_ADJUST_COORD_FOR_NORTH_ROTATION, |e, a| {
        assert_eq!(a[3], 1);
        for i in 0..3 {
            let shift = [100.0f32, 200.0, 0.0][i as usize];
            let value = e.mem.f32(a[1] + 4 * i) + shift;
            e.mem.set_f32(a[2] + 4 * i, value);
        }
        Ret::default()
    });
    e.register_double(CELL_GET_NORTH_ROTATION, |_, _| 0.25f32.into_ret());
    let data = e.mem.alloc(16);
    e.mem.set_f32(data + 8, 1.5);
    e.register_double(FN_00430830, move |_, _| data.into_ret());
    for (addr, value) in [
        (MARKER_TOP_Y, 1.5f32),
        (MARKER_RIGHT_X, 0.5),
        (MARKER_BOTTOM, -0.5),
    ] {
        e.set_global(addr, value);
    }
    for (i, value) in [0.1f32, 0.2, 0.3, 0.4].iter().enumerate() {
        e.set_global(DEFAULT_TILE_COLOUR + 4 * i as u32, *value);
    }
    let records = LocalMapRecords {
        shapes: Record::default(),
        tile_moves: Record::default(),
        node_moves: Record::default(),
        seen_points: Record::default(),
        triangles: Record::default(),
    };
    let record = records.shapes.clone();
    e.register_double(NI_TRI_SHAPE_CONSTRUCT, move |_, a| {
        record.borrow_mut().push(a.to_vec());
        a[0].into_ret()
    });
    let record = records.tile_moves.clone();
    e.register_double(NODE_SET_LOCAL_TRANSLATE_XYZ, move |_, a| {
        record.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    let record = records.node_moves.clone();
    e.register_double(NODE_SET_LOCAL_TRANSLATE, move |e, a| {
        record.borrow_mut().push(vec![
            a[0],
            e.mem.u32(a[1]),
            e.mem.u32(a[1] + 4),
            e.mem.u32(a[1] + 8),
        ]);
        Ret::default()
    });
    let record = records.seen_points.clone();
    e.register_double(CELL_GET_SEEN_VALUE, move |e, a| {
        record.borrow_mut().push(vec![
            e.mem.u32(a[0]),
            e.mem.u32(a[0] + 4),
            e.mem.u32(a[0] + 8),
        ]);
        8u32.into_ret()
    });
    let record = records.triangles.clone();
    e.register_double(MAKE_TRIANGLE, move |_, a| {
        record.borrow_mut().push(a.to_vec());
        0x6000u32.into_ret()
    });
    records
}

fn lod_doubles(e: &mut Engine, terrain: u32) {
    e.map(0x7000, 0x1000);
    e.set_global(GLOBAL_0011DEA10, 0x7000u32);
    e.register_double(TES_GET_WORLD_SPACE, |_, a| (a[0] + 1).into_ret());
    for (address, text) in [
        (TEXT_ALL, &b"all"[..]),
        (TEXT_WATER, b"water"),
        (TEXT_LAND, b"land"),
        (TEXT_TREES, b"trees"),
        (TEXT_OBJECTS, b"objects"),
        (TEXT_BUILDINGS, b"buildings"),
    ] {
        e.mem.set_cstr(address, text);
    }
    e.register_double(WORLD_SPACE_GET_TERRAIN_MANAGER, move |_, a| {
        assert_eq!(a, [0x7001]);
        terrain.into_ret()
    });
    e.register_double(COMPARE_STRINGS_NO_CASE, |e, a| {
        let (x, y) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
        (x.eq_ignore_ascii_case(&y) as u32 ^ 1).into_ret()
    });
    for (getter, object) in [
        (LOD_TREES_OBJECT, 0x7100u32),
        (LOD_LAND_OBJECT, 0x7200),
        (LOD_OBJECTS_OBJECT, 0x7300),
        (LOD_WATER_OBJECT, 0x7400),
    ] {
        e.register_double(getter, move |_, _| object.into_ret());
    }
    e.register_double(LOD_OBJECT_GET_FLAG, |e, a| e.mem.u8(a[0]).into_ret());
    e.register_double(LOD_OBJECT_SET_FLAG, |e, a| {
        e.mem.set_u8(a[0], a[1] as u8);
        Ret::default()
    });
}

fn loop_doubles(e: &mut Engine) {
    e.register_double(V_REFERENCE_224, |e, a| {
        (e.mem.u32(a[0] + 0x10) != 0).into_ret()
    });
    e.register_double(FLAG_200000, |e, a| {
        (e.mem.u32(a[0] + 8) & 0x20_0000 != 0).into_ret()
    });
    e.register_double(FIELD_FC, |e, a| e.mem.u32(a[0] + 0x14).into_ret());
    e.register_double(GET_OWNER, |e, a| e.mem.u32(a[0] + 0x18).into_ret());
    e.register_double(REFERENCE_BASE_FORM, |_, a| a[0].into_ret());
    e.register_double(FORM_FLAG_TEST, |e, a| {
        (e.mem.u32(a[0] + 0x30) & a[1] != 0).into_ret()
    });
    e.register_double(V_REFERENCE_1A4, |_, _| 0xaaaa_u32.into_ret());
}

fn make_quest(e: &mut Engine, stages: &[u32]) -> u32 {
    let quest = e.mem.alloc(0x80);
    let mut previous_next_cell = quest + 0x48;
    for (position, stage) in stages.iter().enumerate() {
        if position == 0 {
            e.mem.set_u32(quest + 0x44, *stage);
        } else {
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, *stage);
            e.mem.set_u32(previous_next_cell, node);
            previous_next_cell = node + 4;
        }
    }
    quest
}

fn make_stage(e: &mut Engine, index: u8, flag: u8, items: &[(u8, bool)]) -> u32 {
    let stage = e.mem.alloc(0x40);
    e.mem.set_u8(stage, index);
    e.mem.set_u8(stage + 1, flag);
    let mut previous_next_cell = stage + 8;
    for (position, (value, has_process)) in items.iter().enumerate() {
        let item = e.mem.alloc(0x80);
        e.mem.set_u8(item + 100, *value);
        e.mem
            .set_u32(item + 0x68, if *has_process { 0x9999 } else { 0 });
        if position == 0 {
            e.mem.set_u32(stage + 4, item);
        } else {
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, item);
            e.mem.set_u32(previous_next_cell, node);
            previous_next_cell = node + 4;
        }
    }
    stage
}

fn map_marker_world(e: &mut Engine) -> [u32; 2] {
    engine(e);
    let m1 = object_with(e, &[(0x48, V_RECORD)]);
    let m2 = object_with(e, &[(0x48, V_RECORD)]);
    e.mem.set_u8(m1 + 0x10, 1);
    let w1 = e.mem.alloc(8);
    let w2 = e.mem.alloc(8);
    let worlds = list_of(e, &[w1, w2]);
    e.set_global(DATA_HANDLER, 0x5000u32);
    e.register_double(DATA_HANDLER_WORLD_SPACES, move |_, a| {
        assert_eq!(a[0], 0x5000);
        worlds.into_ret()
    });
    e.register_double(BUILD_MAP_MARKER_LIST, move |e, a| {
        assert_eq!(a[1], 0);
        if a[0] == w1 {
            list_of(e, &[m1, m2]).into_ret()
        } else {
            0u32.into_ret()
        }
    });
    e.register_double(GET_MAP_MARKER_DATA, |_, a| (a[0] + 0x10).into_ret());
    e.register_double(MAP_MARKER_GET_HIDDEN, |e, a| {
        (e.mem.u8(a[0]) != 0).into_ret()
    });
    e.register_double(MAP_MARKER_GET_TRAVEL_LOC, |e, a| {
        (e.mem.u8(a[0] + 1) != 0).into_ret()
    });
    accept(e, &[MAP_MARKER_SET_VISIBLE, MAP_MARKER_SET_TRAVEL_LOC]);
    [m1, m2]
}

fn marker_doubles(e: &mut Engine) -> u32 {
    e.set_global(FLOAT_MINUS_ONE, -1.0f32);
    e.set_global(F32_0101B268, 50.0f32);
    e.set_global(FLOAT_HALF_PI, std::f32::consts::FRAC_PI_2);
    let owner = e.mem.alloc(0x210);
    for (i, word) in [1.5f32, 2.5, 3.5].iter().enumerate() {
        e.mem.set_f32(owner + 0x1f0 + 4 * i as u32, *word);
    }
    e.mem.set_u32(0x0126_8500, owner);
    e.register_double(NI_POINT2_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        a[0].into_ret()
    });
    e.register_double(FN_00450B80, |e, a| {
        assert_eq!(a, [0]);
        e.mem.u32(0x0126_8500).into_ret()
    });
    e.register_double(FN_00454B30, |_, a| (a[0] + 0x10).into_ret());
    accept(
        e,
        &[
            FN_004ED900,
            TRIVIAL_CONSTRUCT,
            NI_MATRIX_FROM_Z_ANGLE,
            NI_POINTER_DESTRUCT,
            FN_00C5AE70,
        ],
    );
    e.register_double(FN_0045C670, |_, _| 0x7600u32.into_ret());
    e.register_double(FN_006629F0, |_, a| {
        assert_eq!(a, [0x7600]);
        0x7700u32.into_ret()
    });

    e.map(0x7000, 0x1000);
    e.register_double(FN_00461130, |_, a| {
        assert_eq!(a, [0x7700]);
        0x7770u32.into_ret()
    });
    for i in 0..9u32 {
        e.mem.set_u32(0x7770 + 4 * i, i + 1);
    }

    e.register_double(NI_MATRIX_MULTIPLY, |e, a| {
        for i in 0..9u32 {
            e.mem.set_u32(a[1] + 4 * i, 100 + i);
        }
        a[1].into_ret()
    });
    e.register_double(NI_ALLOC, |e, a| {
        assert_eq!(a, [0xfc]);
        e.mem.alloc(0xfc).into_ret()
    });

    e.register_double(FN_004A5FF0, |e, a| {
        e.mem.set_u32(0x0126_8600, a[0]);
        for i in 0..3u32 {
            let word = e.mem.u32(a[1] + 4 * i);
            e.mem.set_u32(0x0126_8610 + 4 * i, word);
        }
        for i in 0..2u32 {
            let word = e.mem.u32(a[2] + 4 * i);
            e.mem.set_u32(0x0126_8620 + 4 * i, word);
        }
        for i in 0..9u32 {
            let word = e.mem.u32(a[3] + 4 * i);
            e.mem.set_u32(0x0126_8630 + 4 * i, word);
        }
        a[0].into_ret()
    });
    e.register_double(NI_POINTER_INIT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    owner
}

fn minimal_use_engine(e: &mut Engine) {
    query_engine(e);
    e.register_double(QUERY_GET_BASE_FORM, |e, a| {
        e.mem.u32(a[0] + 0x20).into_ret()
    });
    e.register_double(QUERY_FORM_TYPE, |e, a| {
        (e.mem.u8(a[0] + 4) as u32).into_ret()
    });
    e.register_double(DOOR_SET_MINIMAL_USE, |_, _| Ret::default());
    e.register_double(QUERY_CHECK_QUEST_TARGET_UPDATE, |_, _| Ret::default());
    e.register_double(LOG_STUB, |_, _| Ret::default());
    e.register_double(V_NAME, |_, _| 0x4e41.into_ret());
}

fn nothing(e: &mut Engine, address: u32) {
    e.register_double(address, |_, _| Ret::default());
}

fn object_answering(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let mut table = vec![];
    for (slot, value) in slots {
        let function = e.mem.alloc(4);
        let value = *value;
        e.register_double(function, move |_, _| value.into_ret());
        table.push((*slot, function));
    }
    object_with(e, &table)
}

fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x400);
    for (offset, function) in slots {
        e.mem.set_u32(vtable + offset, *function);
    }
    let object = e.mem.alloc(0x100);
    e.mem.set_u32(object, vtable);
    object
}

fn output_engine(e: &mut Engine) {
    engine(e);
    e.register_double(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        Ret::default()
    });
    e.register_double(STRCPY_S, |e, a| {
        let text = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    e.register_double(STRNCPY_S, |e, a| {
        let text = e.mem.cstr(a[1]);
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    e.register_double(STRCAT_S, |e, a| {
        let mut text = e.mem.cstr(a[0]);
        text.extend(e.mem.cstr(a[2]));
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    e.register_double(SPRINTF_S, |_, _| Ret::default());
    e.register_double(STRLEN, |e, a| (e.mem.cstr(a[0]).len() as u32).into_ret());
    e.register_double(FIND_SUBSTRING, |e, a| {
        let haystack = e.mem.cstr(a[0]);
        let needle = e.mem.cstr(a[1]);
        let found = !needle.is_empty()
            && haystack
                .windows(needle.len())
                .any(|window| window == needle.as_slice());
        (found as u32).into_ret()
    });
    accept(
        e,
        &[
            MEM_STATS_FILE_CONSTRUCT,
            MEM_STATS_FILE_DESTRUCT,
            MEM_STATS_OUTPUT_SET,
            BS_FILE_CONSTRUCT,
            BS_FILE_OPEN,
            BS_FILE_CLOSE,
            BS_FILE_DESTRUCT,
            BS_FILE_WRITE,
            MODEL_LOADER_OUTPUT_MODEL_MAP,
            FACE_GEN_OUTPUT_MODEL_MAP,
            VECTOR_CONSTRUCT,
            VECTOR_DESTRUCT,
            ZERO_FILL,
            FIX_PATH,
            CONSOLE_PRINT,
        ],
    );
    e.register_double(MEM_STATS_OUTPUT_GET, |_, _| 0x11f_6238u32.into_ret());
    e.register_double(GET_MODEL_CACHE, |_, _| 0u32.into_ret());
    e.register_double(FIRST_TEXTURE, |_, _| 0u32.into_ret());
}

fn parse_angle(e: &mut Engine, value: f32, flag: u32) {
    query_parse_gives(e, true, &[value.to_bits(), flag]);
}

fn parse_face_gen(e: &mut Engine, ok: bool, keyword: &str, index: i32, value: i32) {
    let keyword = keyword.as_bytes().to_vec();
    e.register_double(QUERY_PARSE_PARAMETERS, move |e, a| {
        e.mem.set_cstr(a[7], &keyword);
        e.mem.set_i32(a[8], index);
        e.mem.set_i32(a[9], value);
        ok.into_ret()
    });
}

fn parse_gives(e: &mut Engine, ok: bool, outs: &[u32]) {
    let outs = outs.to_vec();
    e.register_double(PARSE_PARAMETERS, move |e, a| {
        for (i, value) in outs.iter().enumerate() {
            e.mem.set_u32(a[7 + i], *value);
        }
        ok.into_ret()
    });
}

fn parse_gives_floats(e: &mut Engine, values: &[f32]) {
    let bits: Vec<u32> = values.iter().map(|v| v.to_bits()).collect();
    parse_gives(e, true, &bits);
}

fn parse_gives_text(e: &mut Engine, text: &'static [u8], value: u32) {
    e.register_double(PARSE_PARAMETERS, move |e, a| {
        e.mem.set_cstr(a[7], text);
        e.mem.set_u32(a[8], value);
        true.into_ret()
    });
}

fn parsed_one(e: &mut Engine, this_obj: u32, value: u32) -> ScriptArgs {
    let a = command(e, this_obj);
    query_parse_gives(e, true, &[value]);
    a
}

fn put_keywords(e: &mut Engine) {
    e.mem.set_cstr(KEYWORD_EXPRESSION, b"expression");
    e.mem.set_cstr(KEYWORD_PHONEME, b"phoneme");
    e.mem.set_cstr(KEYWORD_MODIFIER, b"modifier");
    e.mem.set_cstr(KEYWORD_COORD, b"coord");
    e.mem.set_cstr(KEYWORD_RESET, b"reset");
}

fn put_str(e: &mut Engine, addr: u32, text: &str) {
    e.mem.set_cstr(addr, text.as_bytes());
}

fn put_vector(e: &mut Engine, at: u32, lanes: [f32; 4]) {
    for (i, lane) in lanes.iter().enumerate() {
        e.mem.set_f32(at + 4 * i as u32, *lane);
    }
}

fn quarter_world(
    e: &mut Engine,
    form_id: u32,
    limit: i32,
    entries: &[(u32, i32)],
) -> (u32, Vec<u32>) {
    set_player(e);
    e.set_global(QUARTER, 0.25f64);
    query_list_doubles(e);
    e.register_double(FORM_ID, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
    e.register_double(FORM_BLOCK_1E8, |_, a| (a[0] + 0x1e8).into_ret());
    e.register_double(FTOL, |_, a| {
        let value = f64::from_bits(a[0] as u64 | (a[1] as u64) << 32);
        (value as i32 as u32).into_ret()
    });
    let form = e.mem.alloc(0x400);
    e.mem.set_u32(form + 0xc, form_id);
    e.mem.set_i32(form + 0x1e8 + 0x28, limit);
    let mut next = 0;
    let mut records = vec![];
    for (id, value) in entries.iter().rev() {
        let record = e.mem.alloc(12);
        e.mem.set_u32(record, *id);
        e.mem.set_i32(record + 4, *value);

        let item = if *id == 0xffff_ffff { 0 } else { record };
        next = list_node(e, item, next);
        records.insert(0, record);
    }
    e.register_double(PLAYER_LIST_HEAD, move |_, _| next.into_ret());
    (form, records)
}

fn query_calls(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == addr)
        .map(|(_, words)| words.clone())
        .collect()
}

fn query_engine(e: &mut Engine) {
    for page in [
        0x0101_2000u32,
        0x0101_7000,
        0x0101_a000,
        0x0102_3000,
        0x0102_f000,
        0x0103_d000,
        0x010e_c000,
        0x011a_d000,
        0x011b_0000,
        0x011d_5000,
        0x011d_e000,
        0x0119_b000,
        0x011a_e000,
        0x011a_f000,
        0x011d_9000,
        0x0101_6000,
        0x0102_9000,
        0x011c_5000,
        0x011d_d000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(MINUS_ONE_DOUBLE, -1.0f64);
    e.set_global(MINUS_ONE_FLOAT, -1.0f32);
    e.set_global(ONE_DOUBLE, 1.0f64);
    e.set_global(RADIANS_TO_DEGREES, 57.2957763671875f64);
    e.set_global(DEGREES_TO_RADIANS, f64::from_bits(0x3f91_df46_a000_0000));
    e.set_global(EULER_NUMBER, 2.7182817f32);
    e.set_global(HUNDRED, 100.0f64);
    e.set_global(DEFAULT_PERCENT, 100.0f32);
    for lane in 0..4 {
        e.set_global(VECTOR_ONES + 4 * lane, 1.0f32);
    }
    e.register_double(QUERY_CONSOLE_PRINT, |_, _| Ret::default());
}

fn query_list_doubles(e: &mut Engine) {
    e.register_double(QUERY_LIST_ITEM_PTR, |_, a| a[0].into_ret());
    e.register_double(QUERY_LIST_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
}

fn query_object(e: &mut Engine) -> u32 {
    query_object_with(e, &[])
}

fn query_object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x800);
    for (offset, function) in slots {
        e.mem.set_u32(vtable + offset, *function);
    }
    let query_object = e.mem.alloc(0x800);
    e.mem.set_u32(query_object, vtable);
    query_object
}

fn query_parse_gives(e: &mut Engine, ok: bool, outs: &[u32]) {
    let outs = outs.to_vec();
    e.register_double(QUERY_PARSE_PARAMETERS, move |e, a| {
        for (i, value) in outs.iter().enumerate() {
            e.mem.set_u32(a[7 + i], *value);
        }
        ok.into_ret()
    });
}

fn query_reference(e: &mut Engine) -> u32 {
    query_object_with(
        e,
        &[
            (0x224, V_REFERENCE_224),
            (0x318, V_REFERENCE_318),
            (0x320, V_REFERENCE_320),
        ],
    )
}

fn query_set_echo(e: &mut Engine, on: bool) {
    let tls = e.tls();
    e.mem.set_u8(tls + QUERY_TLS_ECHO, on as u8);
}

fn query_start_log(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn radians_of(degrees: f32) -> f32 {
    (degrees as f64 * f64::from_bits(0x3f91_df46_a000_0000)) as f32
}

fn rebuild_setup(e: &mut Engine) -> (FaceGen, u32, u32) {
    let g = face_gen_setup(e);
    let base_form = query_object(e);
    e.mem.set_u32(g.query_reference + 0x20, base_form);
    e.register_double(QUERY_GET_BASE_FORM, |e, a| {
        e.mem.u32(a[0] + 0x20).into_ret()
    });
    e.mem.set_u32(g.query_reference + REF_FLAG_218, 1);
    let node = query_object_with(e, &[(0xc, V_NODE_DATA)]);
    e.register_double(V_NODE_DATA, |_, _| 0x1111.into_ret());
    e.mem.set_u32(g.query_reference + REF_NODE, node);
    e.mem.set_u32(g.query_reference + REF_ANIMATION, 0xa11);
    e.register_double(POINTER_AT_D8, |_, _| 0xd8d8.into_ret());
    e.register_double(POINTER_AT_78, |_, _| 0x7878.into_ret());

    let owner = query_object_with(e, &[(0xe8, V_NODE_E8)]);
    e.register_double(V_NODE_E8, |_, _| Ret::default());
    e.register_double(FIELD_18, move |_, _| owner.into_ret());
    e.register_double(RECURSE_REMOVE_FROM_PALETTE, |_, _| Ret::default());
    let process = query_object_with(
        e,
        &[
            (0x79c, V_PROCESS_79C),
            (0x794, V_PROCESS_794),
            (0x7a4, V_PROCESS_7A4),
            (0x58, V_PROCESS_58),
        ],
    );
    e.register_double(V_PROCESS_79C, |_, _| Ret::default());
    e.register_double(V_PROCESS_794, |_, _| Ret::default());
    e.register_double(V_PROCESS_7A4, |_, _| Ret::default());
    e.register_double(V_PROCESS_58, |_, _| Ret::default());
    e.register_double(GET_PROCESS, move |_, _| process.into_ret());
    e.register_double(QUERY_NI_POINTER_SET, |_, a| a[0].into_ret());
    e.register_double(QUERY_NI_POINTER_ASSIGN, |_, _| Ret::default());
    e.register_double(TES_NPC_INIT_HEAD, |e, a| {
        e.mem.set_u32(a[1], 11);
        e.mem.set_u32(a[2], 22);
        Ret::default()
    });
    e.register_double(TES_NPC_UPDATE_HEAD, |_, _| Ret::default());
    e.register_double(TES_NPC_GET_RACE, |_, _| 0x4ace.into_ret());
    e.register_double(TES_RACE_GET_FACE_GEN_DATA, |_, _| Ret::default());
    e.register_double(FLOAT_AND_FLAGS_CONSTRUCT, |_, _| Ret::default());
    e.register_double(NODE_APPLY, |_, _| Ret::default());
    face_gen_data_doubles(e);
    (g, base_form, node)
}

fn reference(e: &mut Engine, slots: &[(u32, u32)], actor: bool) -> u32 {
    let object = object_with(e, slots);
    e.mem.set_u8(object + 0xf0, actor as u8);
    object
}

fn reference_doubles(e: &mut Engine) {
    e.register_double(QUERY_GET_BASE_FORM, |_, a| (a[0] + 0x1000).into_ret());
    e.register_double(FIELD_6C, |_, a| (a[0] + 0x2000).into_ret());
    e.register_double(FIELD_90, |_, a| (a[0] + 0x10).into_ret());
    nothing(e, SHOW_MENU_FOR_00704FC0);
}

fn reference_list(e: &mut Engine, start: u32, refs: Vec<u32>) {
    let list = e.mem.alloc(0x40);
    e.mem.set_u32(list + 0x10, start);
    let count = refs.len() as u32;
    answer(e, QUERY_PLUS_4, list);
    answer(e, QUERY_LIST_COUNT, count);
    e.register_double(LIST_GET, move |_, a| refs[a[1] as usize].into_ret());
}

fn reference_with_base(e: &mut Engine, form_type: u8) -> (u32, u32) {
    let base = query_object(e);
    e.mem.set_u8(base + 4, form_type);
    let query_reference = query_object(e);
    e.mem.set_u32(query_reference + 0x20, base);
    (query_reference, base)
}

fn refraction_gate(e: &mut Engine, allowed: bool) {
    e.register_double(FN_004DC0A0, |e, _| e.mem.u8(0x011f_9180).into_ret());
    e.register_double(FN_004DC060, |e, a| {
        e.mem
            .u32(if a[0] != 0 { 0x011f_91bc } else { 0x011f_91c0 })
            .into_ret()
    });
    e.mem.set_u8(0x011f_9180, allowed as u8);
    e.mem.set_u32(0x011f_91c0, 2);
}

fn remove_item_engine(e: &mut Engine) {
    engine(e);
    e.register_double(DYNAMIC_CAST, |e, a| {
        let actor = if e.mem.u8(a[0] + 0x50) != 0 { a[0] } else { 0 };
        actor.into_ret()
    });
    e.register_double(GET_ITEM_COUNT_CONDITION, |e, a| {
        let carried = e.mem.f64(a[0] + 0x58);
        e.mem.set_f64(a[3], carried);
        Ret::default()
    });
    e.register_double(FTOL, |_, a| (f64::take(a, &mut 0) as i32 as u32).into_ret());
    e.register_double(FN_00575400, |e, a| (e.mem.u8(a[1] + 0x51) != 0).into_ret());
    e.register_double(GET_INVENTORY_CHANGES, |_, _| 0x5150u32.into_ret());
    e.register_double(WEARING_OBJECT, |e, a| {
        let worn = if e.mem.u8(a[1] + 0x52) != 0 {
            0x7777
        } else {
            0
        };
        (worn as u32).into_ret()
    });
    e.register_double(GET_CONTAINER_CHANGES, |_, _| 0xc0deu32.into_ret());
    e.register_double(FN_004CBA70, |_, _| 0x77u32.into_ret());
    e.register_double(BS_STRING_TEXT, |_, a| (a[0] + 1).into_ret());
    e.register_double(GET_FULL_NAME, |_, _| 0xaaaau32.into_ret());
    e.register_double(BS_STRING_FORMAT, |e, a| {
        e.mem.set_u32(a[0], 0x5151);
        Ret::default()
    });
    e.register_double(GET_PICK_UP_SOUND_NAME, |_, _| 0x50du32.into_ret());
    e.set_global(PICKUP_VOLUME, 2.0f32);
    accept(
        e,
        &[
            SET_CAN_NOT_WEAR,
            FN_008248E0,
            FN_00704AF0,
            BS_STRING_CONSTRUCT,
            BS_STRING_DESTRUCT,
            SHOW_MESSAGE,
        ],
    );
}

fn scene_graph_doubles(e: &mut Engine) {
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(FN_0044DDC0, |_, _| 0x8888u32.into_ret());
    e.register_double(FN_0084E3A0, |_, _| 0x9999u32.into_ret());
    e.register_double(FN_0045C670, |_, _| 0x4444u32.into_ret());
    e.register_double(SCENE_GRAPH_WINDOW_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(SCENE_GRAPH_WINDOW_ADD_OBJECT, |_, _| Ret::default());
    e.register_double(SCENE_GRAPH_WINDOW_FILL, |_, _| Ret::default());
    e.register_double(FN_00450B80, |_, a| {
        (if a[0] == 1 || a[0] == 3 {
            0x5000 + a[0]
        } else {
            0
        })
        .into_ret()
    });
    e.mem.set_u32(SLOT_INTERFACE_SCENE, 0x2222);
    e.mem.set_u32(SLOT_INTERFACE_3D_SCENE, 0x3333);
    e.set_global(GLOBAL_0011DEA0C, 0x7777u32);
}

fn script(this_obj: u32) -> ScriptArgs {
    ScriptArgs {
        param_info: 1,
        script_data: 2,
        this_obj: Ptr::new(this_obj),
        containing_obj: Ptr::NULL,
        script_obj: Ptr::new(5),
        event_list: 6,
        result: Ptr::NULL,
        opcode_offset: 8,
    }
}

fn set_echo(e: &mut Engine, on: bool) {
    let tls = e.tls();
    e.mem.set_u8(tls + TLS_ECHO, on as u8);
}

fn set_player(e: &mut Engine) -> u32 {
    let player = query_object(e);
    e.set_global(QUERY_PLAYER, player);
    player
}

fn setting_object(e: &mut Engine) -> u32 {
    query_object_with(
        e,
        &[
            (0x1c, V_SETTING_1C),
            (0x20, V_SETTING_20),
            (0x24, V_SETTING_24),
        ],
    )
}

fn sky_world(e: &mut Engine) -> (u32, u32, u32) {
    let sky = e.mem.alloc(0x138);
    let climate = object_with(e, &[(0x18, V_TRUE), (0x20, V_RECORD)]);
    let weather = object_with(e, &[(0x18, V_TRUE), (0x20, V_RECORD)]);
    e.mem.set_u32(sky + 0x0c, climate);
    e.mem.set_u32(sky + 0x10, weather);
    e.register_double(SKY_GET_INSTANCE, move |_, _| sky.into_ret());
    e.register_double(SKY_GET_CURRENT_CLIMATE, |e, a| {
        e.mem.u32(a[0] + 0x0c).into_ret()
    });
    e.register_double(SKY_GET_CURRENT_WEATHER, |e, a| {
        e.mem.u32(a[0] + 0x10).into_ret()
    });
    e.register_double(FORM_GET_FILE, |_, a| (a[0] + 0xe000).into_ret());
    e.register_double(FILE_GET_THREAD_SAFE_FILE, |_, a| (a[0] + 0x10).into_ret());
    accept(
        e,
        &[
            FILE_OPEN_TES,
            FILE_FIND_FORM,
            SKY_SET_CURRENT_CLIMATE,
            SKY_FORCE_WEATHER,
            FN_0093A7A0,
            FN_0063E860,
            SKY_CLEAR_OVERRIDE_WEATHER,
        ],
    );
    (sky, climate, weather)
}

fn stages_engine(e: &mut Engine) {
    query_engine(e);
    e.register_double(QUEST_STAGE_LIST, |_, a| (a[0] + 0x44).into_ret());
    e.register_double(QUERY_LIST_ITEM_PTR, |_, a| a[0].into_ret());
    e.register_double(QUERY_LIST_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(QUERY_PLUS_4, |_, a| (a[0] + 4).into_ret());
    e.register_double(STAGE_INDEX, |e, a| (e.mem.u8(a[0]) as u32).into_ret());
    e.register_double(GET_PROCESS, |e, a| e.mem.u32(a[0] + 0x68).into_ret());
    e.register_double(QUERY_SPRINTF_S, |_, _| Ret::default());
    e.register_double(QUERY_BS_STRING_CONSTRUCT, |_, _| Ret::default());
    e.register_double(QUERY_BS_STRING_DESTRUCT, |_, _| Ret::default());
    e.register_double(BS_STRING_ASSIGN, |_, _| Ret::default());
    e.register_double(QUERY_BS_STRING_APPEND, |_, _| Ret::default());
    e.register_double(BS_STRING_COPY_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0xc0c0);
        e.mem.set_u32(a[0] + 4, 0x0505);
        a[0].into_ret()
    });
    e.register_double(PRINT_LINE, |_, _| Ret::default());
}

fn start_log(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn text_at(e: &mut Engine, text: &[u8]) -> u32 {
    let at = e.mem.alloc(text.len() as u32 + 1);
    e.mem.set_cstr(at, text);
    at
}

fn vector_engine(e: &mut Engine) {
    query_engine(e);
    e.register_double(VECTOR_SPLAT_X, |e, a| {
        let x = e.mem.f32(a[0]);
        for lane in 0..4 {
            e.mem.set_f32(a[1] + 4 * lane, x);
        }
        Ret::default()
    });
    e.register_double(VECTOR_CONSTRUCT_NOOP, |_, a| a[0].into_ret());
}

fn viewer_doubles(e: &mut Engine, strings: &[&'static [u8]]) {
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());

    e.register_double(STRING_COLLECTOR_CONSTRUCT, |e, a| {
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable, V_COLLECTOR_DELETE);
        e.mem.set_u32(a[0], vtable);
        a[0].into_ret()
    });
    e.register_double(V_COLLECTOR_DELETE, |_, _| Ret::default());
    let addresses: Vec<u32> = strings.iter().map(|s| text_at(e, s)).collect();

    for (i, address) in addresses.iter().enumerate() {
        e.mem.set_u32(0x0126_8300 + 4 * i as u32, *address);
    }
    let count = addresses.len() as u32;
    e.register_double(STRING_COLLECTOR_COUNT, move |_, _| count.into_ret());
    e.register_double(STRING_COLLECTOR_STRING_ADDRESS, |_, a| {
        (0x0126_8300 + 4 * a[1]).into_ret()
    });
    e.register_double(STRING_COLLECTOR_CLEAR, |_, _| Ret::default());
    e.register_double(NODE_GET_ATTACHED_OBJECT, |_, _| 0u32.into_ret());
}

fn weapon_mod_doubles(e: &mut Engine, actor: bool) -> u32 {
    const V_PROCESS_148: u32 = 0x0900_0148;
    let process = query_object_with(e, &[(0x148, V_PROCESS_148)]);
    let this_obj = query_object_with(e, &[(0x100, V_IS_ACTOR)]);
    let item = e.mem.alloc(8);
    e.mem.set_u32(item, 0xe1e1);
    answer(e, V_IS_ACTOR, actor as u32);
    answer(e, GET_PROCESS, process);
    answer(e, V_PROCESS_148, 0x5555);
    answer(e, READ_POINTER, 0x6666);
    answer(e, QUERY_LIST_ITEM_PTR, item);
    nothing(e, SET_WEAPON_MOD_SLOT);
    this_obj
}

fn prepare_disable_radio_disables_the_pipboy_radio(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    let a = command(e, 0);
    e.register_double(PIPBOY_RADIO_ENABLE, |_, _| Ret::default());
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_axis_vector_builds_a_vector_with_only_the_first_lane(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    let vector = e.mem.alloc(16);
    put_vector(e, vector, [9.0; 4]);
    args![vector, 2.5f32].to_vec()
}

fn prepare_find_entry_returns_what_the_lookup_stores(e: &mut Engine, stage: u32) -> Vec<u32> {
    query_engine(e);
    e.register_double(LOOKUP_005E0860, |e, a| {
        if a[1] == 0x77 {
            e.mem.set_u32(a[2], 0x4242);
        }
        Ret::default()
    });
    if stage == 0 {
        return args![0x1000u32, 0x77u32].to_vec();
    }

    e.call(0x005e_02b0, &args![0x1000u32, 0x77u32]);
    args![0x1000u32, 0x78u32].to_vec()
}

fn prepare_clear_player_flag_clears_the_players_byte_when_there_is_a_player(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    query_engine(e);
    let a = command(e, 0);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_e9d0, &args![a]);
    let player = big_player(e);
    e.mem.set_u8(player + 0xe38, 5);
    args![a].to_vec()
}

fn prepare_apply_object_action_calls_the_action_with_the_parsed_object(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    nothing(e, OBJECT_ACTION_005F64F0);
    let a = command(e, 0);
    query_parse_gives(e, true, &[0x44]);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_global_flag(e: &mut Engine, stage: u32) -> Vec<u32> {
    query_engine(e);
    let a = command(e, 0);
    let query_object = e.mem.alloc(0x300);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_e350, &args![a]);
    e.call(0x005d_e380, &args![0u32]);
    e.set_global(OBJECT_POINTER_011D96C0, query_object);
    args![a].to_vec()
}

fn prepare_set_object_flag_sets_bit_8_of_the_parsed_object(e: &mut Engine, stage: u32) -> Vec<u32> {
    query_engine(e);
    nothing(e, OBJECT_FLAGS_CHANGED);
    let a = command(e, 0);
    let query_object = e.mem.alloc(0x100);
    e.mem.set_u32(query_object + 0x70, 1);
    query_parse_gives(e, true, &[query_object]);
    query_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_ef90, &args![a]);

    query_parse_gives(e, true, &[0]);
    args![a].to_vec()
}

fn prepare_reload_current_weather_reloads_the_weather_only(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine_b(e);
    let (_, _, weather) = sky_world(e);
    start_log(e);
    if stage == 0 {
        return args![].to_vec();
    }

    e.call(0x005b_7520, &args![]);
    let _ = weather + 0xe000 + 0x10;

    e.register_double(FORM_GET_FILE, |_, _| 0u32.into_ret());
    start_log(e);
    args![].to_vec()
}

fn prepare_is_no_human_gore_exe_is_always_zero(e: &mut Engine, stage: u32) -> Vec<u32> {
    query_engine(e);
    let a = command(e, 0);
    e.mem.set_f64(a.result.addr(), 5.0);
    query_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_fde0, &args![a]);

    query_set_echo(e, true);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_store_first_flag_stores_the_first_flag_bit(e: &mut Engine, stage: u32) -> Vec<u32> {
    query_engine(e);
    e.register_double(FLAG_BIT_1, |_, a| (a[0] & 1).into_ret());
    let a = command(e, 0);
    e.mem.set_f64(a.result.addr(), 5.0);
    query_parse_gives(e, true, &[0x41]);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_ee90, &args![a]);

    query_parse_gives(e, true, &[0x40]);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_ee90, &args![a]);

    e.mem.set_f64(a.result.addr(), 5.0);
    query_parse_gives(e, true, &[0]);
    args![a].to_vec()
}

fn prepare_string_command_hands_its_string_to_the_tes(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine_b(e);
    e.set_global(GLOBAL_0011DEA10, 0x7000u32);
    e.register_double(FN_00456B10, |_e, _a| Ret::default());
    e.register_double(PARSE_PARAMETERS, |e, a| {
        e.mem.set_cstr(a[7], b"mapname");
        true.into_ret()
    });
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_9300, &args![script(0)]);

    parse_gives(e, false, &[]);
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_clear_command_code_clears_the_code(e: &mut Engine, stage: u32) -> Vec<u32> {
    query_engine(e);
    let a = parsed_one(e, 0, 0);
    code_record_doubles(e, CODE_CLEAR_REDEEMED, 0);
    query_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_da00, &args![a]);
    let _ = query_calls(e, QUERY_PARSE_PARAMETERS)[0][7];

    query_parse_gives(e, false, &[]);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_element_vector(e: &mut Engine, stage: u32) -> Vec<u32> {
    query_engine(e);
    let array = e.mem.alloc(0x100);
    let source = e.mem.alloc(12);
    for (lane, value) in [1.5f32, -2.0, 3.25].into_iter().enumerate() {
        e.mem.set_f32(source + 4 * lane as u32, value);
    }
    if stage == 0 {
        return args![array, 2i32, source].to_vec();
    }

    e.call(0x005d_f510, &args![array, 2i32, source]);

    let out = e.mem.alloc(12);
    args![array, 2i32, out, out + 4, out + 8].to_vec()
}

fn prepare_float_setting_command_stores_the_value_in_the_global_object(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_d(e);
    e.register_double(FLOAT_VALUE_ADDRESS, |_, a| (a[0] + 4).into_ret());
    parse_gives_floats(e, &[2.5]);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_b870, &args![script(0)]);

    parse_gives(e, false, &[]);
    e.mem.set_f32(GLOBAL_011E090C + 4, 7.0);
    args![script(0)].to_vec()
}

fn prepare_update_object_mark_marks_the_object_when_the_flag_is_set(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    query_engine(e);
    let flag = e.mem.alloc(4);
    e.register_double(FLAG_ADDRESS, move |_, _| flag.into_ret());
    nothing(e, SET_BYTE_11);
    e.set_global(POINTER_011DE134, 0x9000u32);
    let a = command(e, 0);
    query_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005e_0160, &args![a]);

    e.mem.set_u8(flag, 1);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_actor_ai_flag_commands_work_on_actors_only(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine_d(e);
    actor_cast_double(e);
    accept(e, &[CONSOLE_PRINT]);
    set_echo(e, true);
    let actor = reference(e, &[], true);
    let _ = reference(e, &[], false);

    start_log(e);
    if stage == 0 {
        return args![script(actor)].to_vec();
    }

    e.call(0x005b_be10, &args![script(actor)]);

    if stage == 1 {
        return args![script(actor)].to_vec();
    }

    e.call(0x005b_be10, &args![script(actor)]);

    let result = e.mem.alloc(8);
    let with_result = ScriptArgs {
        result: Ptr::new(result),
        ..script(actor)
    };
    if stage == 2 {
        return args![with_result].to_vec();
    }

    e.call(0x005b_bec0, &args![with_result]);

    e.mem.set_u8(actor + 0xbc, 5);
    args![with_result].to_vec()
}

fn prepare_toggle_depth_bias_flips_the_flag_and_prints_it(e: &mut Engine, stage: u32) -> Vec<u32> {
    query_engine(e);
    let a = command(e, 0);
    query_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_c530, &args![a]);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_c530, &args![a]);

    e.set_global(DEPTH_BIAS_FLAG, 7u8);
    args![a].to_vec()
}

fn prepare_interpolation_output(e: &mut Engine) -> Vec<u32> {
    vector_engine(e);

    e.register_double(VECTOR_STORE_THREE, |e, a| {
        for lane in 0..3 {
            let value = e.mem.f32(a[1] + 4 * lane);
            e.mem.set_f32(a[0] + 4 * lane, value);
        }
        Ret::default()
    });
    let this = e.mem.alloc(0x50);
    let output = e.mem.alloc(16);
    put_vector(e, this, [0.0, 4.0, 8.0, 12.0]);
    put_vector(e, this + 0x10, [4.0, 8.0, 12.0, 16.0]);
    e.mem.set_f32(this + 0x40, 0.5);
    put_vector(e, output, [7.0; 4]);
    query_start_log(e);
    args![this, output].to_vec()
}

fn prepare_force_terminal_back_shows_the_previous_terminal_only_with_a_menu(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    query_engine(e);
    let a = command(e, 0);
    e.register_double(TILE_GET_MENU_BY_CLASS, |_, _| 0.into_ret());
    e.register_double(TILE_GET_MENU, |_, _| 0x7700.into_ret());
    e.register_double(DISPLAY_PREVIOUS_TERMINAL, |_, _| Ret::default());
    query_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_c4e0, &args![a]);

    e.register_double(TILE_GET_MENU_BY_CLASS, |_, _| 0x6600.into_ret());
    e.register_double(TILE_GET_MENU, |_, _| 0.into_ret());
    query_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_c4e0, &args![a]);

    e.register_double(TILE_GET_MENU, |_, _| 0x7700.into_ret());
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_blend_vectors_interpolates_the_two_vectors_with_the_weight_at_0x40(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    vector_engine(e);
    let this = e.mem.alloc(0x50);
    let output = e.mem.alloc(16);
    put_vector(e, this, [0.0, 4.0, 8.0, 12.0]);
    put_vector(e, this + 0x10, [4.0, 8.0, 12.0, 16.0]);
    e.mem.set_f32(this + 0x40, 0.5);
    if stage == 0 {
        return args![this, output].to_vec();
    }

    e.call(0x005d_bec0, &args![this, output]);

    e.mem.set_f32(this + 0x40, 0.0);
    if stage == 1 {
        return args![this, output].to_vec();
    }

    e.call(0x005d_bec0, &args![this, output]);

    e.mem.set_f32(this + 0x40, 1.0);
    args![this, output].to_vec()
}

fn prepare_image_space_value_command_stores_the_value_in_element_twelve(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_c(e);
    let manager = e.mem.alloc(0x20);
    let element = e.mem.alloc(0x80);
    e.register_double(GET_IMAGE_SPACE_MANAGER, move |_, _| manager.into_ret());
    e.register_double(IMAGE_SPACE_ARRAY_GET, move |_, _a| element.into_ret());
    parse_gives(e, true, &[0.75f32.to_bits()]);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_9ef0, &args![script(0)]);

    e.call(0x005b_9f50, &args![Ptr::<()>::new(manager), 1.25f32]);

    e.mem.set_u8(element + 5, 0);
    e.call(0x005b_9f80, &args![Ptr::<()>::new(element), 2.0f32]);

    parse_gives(e, false, &[]);
    e.mem.set_u8(element + 5, 0);
    args![script(0)].to_vec()
}

fn prepare_two_singletons_get_their_plus_4_member_handed_back(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(FN_0044F560, |_, _| 0x1000u32.into_ret());
    e.register_double(FN_004DE490, |_, _| 0x2000u32.into_ret());
    e.register_double(PLUS_4, |_, a| (a[0] + 4).into_ret());
    accept(e, &[FN_005E01B0]);
    start_log(e);
    args![].to_vec()
}

fn prepare_set_command_code_sets_the_code_and_stores_the_answer(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    query_engine(e);
    let a = parsed_one(e, 0, 0);
    code_record_doubles(e, CODE_SET_REDEEMED, 1);
    query_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_d960, &args![a]);
    let _ = query_calls(e, QUERY_PARSE_PARAMETERS)[0][7];

    code_record_doubles(e, CODE_SET_REDEEMED, 0);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_d960, &args![a]);

    query_parse_gives(e, false, &[]);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_test_flag_pair_is_set_by_bit_2_or_bit_4(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    e.register_double(FLAG_BIT_2, |e, a| (e.mem.u32(a[0] + 0x70) & 2).into_ret());
    let a = command(e, 0);
    let query_object = e.mem.alloc(0x100);
    query_parse_gives(e, true, &[query_object]);
    for (flags, _expected) in [(0u32, 0.0), (2, 1.0), (4, 1.0), (8, 0.0), (6, 1.0)] {
        e.mem.set_u32(query_object + 0x70, flags);
        e.mem.set_f64(a.result.addr(), 5.0);
        e.call(0x005d_eef0, &args![a]);
    }
    query_parse_gives(e, true, &[0]);
    args![a].to_vec()
}

fn prepare_reload_current_climate_reloads_the_climate_from_its_file(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_b(e);
    let (_sky, climate, _) = sky_world(e);
    start_log(e);
    if stage == 0 {
        return args![].to_vec();
    }

    e.call(0x005b_7490, &args![]);
    let _ = climate + 0xe000 + 0x10;

    e.register_double(FORM_GET_FILE, |_, _| 0u32.into_ret());
    start_log(e);
    args![].to_vec()
}

fn prepare_form_parameter_commands_default_to_the_players_base_form(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let player = e.mem.alloc(0x100);
    e.mem.set_u32(player + 0x20, 0xba5e);
    e.set_global(PLAYER, player);
    accept(e, &[FN_005A2E20, FN_00419700]);

    let result = e.mem.alloc(8);
    e.mem.set_f64(result, 5.0);
    parse_gives(e, false, &[]);
    let a = ScriptArgs {
        result: Ptr::new(result),
        ..script(0x1000)
    };
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005b_5760, &args![a]);

    parse_gives(e, true, &[0]);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005b_5760, &args![a]);

    parse_gives(e, true, &[0x33]);
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005b_5760, &args![a]);

    let this_obj = object_with(e, &[(0x48, V_RECORD)]);
    parse_gives(e, true, &[0]);
    start_log(e);
    if stage == 3 {
        return args![script(this_obj)].to_vec();
    }

    e.call(0x005b_57e0, &args![script(this_obj)]);

    start_log(e);
    if stage == 4 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_57e0, &args![script(0)]);

    parse_gives(e, false, &[]);
    args![script(this_obj)].to_vec()
}

fn prepare_interface_float_command_hands_three_values_to_the_object(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_d(e);
    interface_doubles(e);
    accept(e, &[FN_007F7880]);
    e.set_global(F32_01013D84, 500.0f32);
    e.set_global(F32_0101E2BC, 0.1f32);
    e.set_global(F32_010181BC, 0.05f32);
    parse_gives(e, true, &[]);
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_b770, &args![script(0)]);

    parse_gives_floats(e, &[1.0, 2.0, 3.0, 4.0]);
    start_log(e);
    if stage == 1 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_b770, &args![script(0)]);

    parse_gives(e, false, &[]);
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_guarded_step_runs_the_step_inside_the_guard(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    let setting = setting_object(e);
    nothing(e, V_SETTING_1C);
    nothing(e, GUARD_CONSTRUCT);
    nothing(e, GUARD_DESTRUCT);
    bool_double(e, SETTING_STEP, true);

    bool_double(e, V_SETTING_24, false);
    query_start_log(e);
    args![setting, 0x44u32].to_vec()
}

fn prepare_guarded_step_leaves_the_guard_when_the_step_fails(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    let setting = setting_object(e);
    nothing(e, GUARD_CONSTRUCT);
    nothing(e, GUARD_DESTRUCT);
    bool_double(e, SETTING_STEP, false);
    query_start_log(e);
    args![setting, 0x44u32].to_vec()
}

fn prepare_mode_command_asks_the_player_for_the_modes_that_use_it(e: &mut Engine) -> Vec<u32> {
    engine_d(e);
    e.set_global(PLAYER, 0x7000u32);
    accept(e, &[FN_00BA8B60]);

    parse_gives(e, false, &[]);
    args![script(0)].to_vec()
}

fn prepare_mode_on_4(e: &mut Engine) -> Vec<u32> {
    engine_d(e);
    e.set_global(PLAYER, 0x7000u32);
    accept(e, &[FN_00BA8B60]);

    e.register_double(FN_00961E30, |_, _| 1u8.into_ret());
    parse_gives(e, true, &[(4i32) as u32]);
    args![script(0)].to_vec()
}

fn prepare_mode_on_1(e: &mut Engine) -> Vec<u32> {
    engine_d(e);
    e.set_global(PLAYER, 0x7000u32);
    accept(e, &[FN_00BA8B60]);

    e.register_double(FN_00961E30, |_, _| 1u8.into_ret());
    parse_gives(e, true, &[(1i32) as u32]);
    args![script(0)].to_vec()
}

fn prepare_mode_on_2(e: &mut Engine) -> Vec<u32> {
    engine_d(e);
    e.set_global(PLAYER, 0x7000u32);
    accept(e, &[FN_00BA8B60]);

    e.register_double(FN_00961E30, |_, _| 1u8.into_ret());
    parse_gives(e, true, &[(2i32) as u32]);
    args![script(0)].to_vec()
}

fn prepare_mode_on_3(e: &mut Engine) -> Vec<u32> {
    engine_d(e);
    e.set_global(PLAYER, 0x7000u32);
    accept(e, &[FN_00BA8B60]);

    e.register_double(FN_00961E30, |_, _| 1u8.into_ret());
    parse_gives(e, true, &[(3i32) as u32]);
    args![script(0)].to_vec()
}

fn prepare_mode_on_5(e: &mut Engine) -> Vec<u32> {
    engine_d(e);
    e.set_global(PLAYER, 0x7000u32);
    accept(e, &[FN_00BA8B60]);

    e.register_double(FN_00961E30, |_, _| 0u8.into_ret());
    parse_gives(e, true, &[(5i32) as u32]);
    args![script(0)].to_vec()
}

fn prepare_mode_on_0(e: &mut Engine) -> Vec<u32> {
    engine_d(e);
    e.set_global(PLAYER, 0x7000u32);
    accept(e, &[FN_00BA8B60]);

    e.register_double(FN_00961E30, |_, _| 1u8.into_ret());
    parse_gives(e, true, &[(0i32) as u32]);
    args![script(0)].to_vec()
}

fn prepare_mode_on_negative_3(e: &mut Engine) -> Vec<u32> {
    engine_d(e);
    e.set_global(PLAYER, 0x7000u32);
    accept(e, &[FN_00BA8B60]);

    e.register_double(FN_00961E30, |_, _| 1u8.into_ret());
    parse_gives(e, true, &[(-3i32) as u32]);
    args![script(0)].to_vec()
}

fn prepare_mode_on_6(e: &mut Engine) -> Vec<u32> {
    engine_d(e);
    e.set_global(PLAYER, 0x7000u32);
    accept(e, &[FN_00BA8B60]);

    e.register_double(FN_00961E30, |_, _| 0u8.into_ret());
    parse_gives(e, true, &[(6i32) as u32]);
    args![script(0)].to_vec()
}

fn prepare_detection_stats_toggle_stores_its_argument(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine_c(e);
    accept(e, &[CONSOLE_PRINT]);
    parse_gives(e, true, &[1234]);
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_98a0, &args![script(0)]);

    set_echo(e, true);
    if stage == 1 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_98a0, &args![script(0)]);

    parse_gives(e, false, &[99]);
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_mark_matching_references_flags_the_matching_references(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    let this_obj = query_object_with(e, &[(0x1a4, V_REFERENCE_1A4)]);
    let a = command(e, this_obj);
    loop_doubles(e);

    let before = query_reference(e);
    let skipped_by_flag = query_reference(e);
    let skipped_by_virtual = query_reference(e);
    let own = query_reference(e);
    let owned = query_reference(e);
    let foreign = query_reference(e);
    let no_flag_on_form = query_reference(e);
    for r in [
        before,
        skipped_by_flag,
        skipped_by_virtual,
        own,
        owned,
        foreign,
    ] {
        e.mem.set_u32(r + 0x10, 1);
        e.mem.set_u32(r + 0x30, 0x400);
    }
    e.mem.set_u32(no_flag_on_form + 0x10, 1);
    e.mem.set_u32(no_flag_on_form + 0x14, this_obj);
    e.mem.set_u32(skipped_by_flag + 8, 0x20_0000);
    e.mem.set_u32(skipped_by_virtual + 0x10, 0);
    e.mem.set_u32(own + 0x14, this_obj);
    e.mem.set_u32(owned + 0x14, 0x1234);
    e.mem.set_u32(owned + 0x18, 0xaaaa);
    e.mem.set_u32(foreign + 0x14, 0x1234);
    e.mem.set_u32(foreign + 0x18, 0xbbbb);
    reference_list(
        e,
        1,
        vec![
            before,
            skipped_by_flag,
            skipped_by_virtual,
            own,
            owned,
            foreign,
            no_flag_on_form,
        ],
    );
    e.mem.set_u32(own + 0xc8, 0x8000_0001);
    args![a].to_vec()
}

fn prepare_mark_matching_references_without_this_obj_does_nothing(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    let a = command(e, 0);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_set_last_ext_door_activated_stores_the_reference_and_the_world_space(
    e: &mut Engine,
) -> Vec<u32> {
    query_engine(e);
    let _ = set_player(e);
    let a = command(e, 0);
    query_parse_gives(e, true, &[0x4444]);
    answer(e, GET_WORLD_SPACE, 0x9999);
    nothing(e, SET_ROOT_MAP_SPACE);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_set_last_ext_door_activated_without_a_world_space_or_reference(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    query_engine(e);
    let player = set_player(e);
    let a = command(e, 0);
    query_parse_gives(e, true, &[0x4444]);
    answer(e, GET_WORLD_SPACE, 0);
    nothing(e, SET_ROOT_MAP_SPACE);
    query_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_e2d0, &args![a]);

    query_parse_gives(e, true, &[0]);
    query_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_e2d0, &args![a]);

    e.mem.set_u32(player + PLAYER_LAST_EXT_DOOR, 0x55);
    query_parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_modify_face_gen_fails_when_the_parameters_do_not_parse(e: &mut Engine) -> Vec<u32> {
    let g = face_gen_setup(e);
    parse_face_gen(e, false, "expression", 1, 2);
    args![g.a].to_vec()
}

fn prepare_modify_face_gen_without_a_keyword_prints_expression(e: &mut Engine) -> Vec<u32> {
    let g = face_gen_setup(e);
    parse_face_gen(e, true, "", -1, 0);
    args![g.a].to_vec()
}

fn prepare_modify_face_gen_needs_a_target_object(e: &mut Engine, stage: u32) -> Vec<u32> {
    let g = face_gen_setup(e);
    parse_face_gen(e, true, "expression", 3, 50);

    let none = command(e, 0);
    query_start_log(e);
    if stage == 0 {
        return args![none].to_vec();
    }

    e.call(0x005d_c9a0, &args![none]);

    e.mem.set_u32(g.query_reference + REF_TARGET, 0);
    args![g.a].to_vec()
}

fn prepare_modify_face_gen_sets_one_expression(e: &mut Engine) -> Vec<u32> {
    let g = face_gen_setup(e);
    parse_face_gen(e, true, "Expression", 3, 50);
    args![g.a].to_vec()
}

fn prepare_modify_face_gen_replaces_one_phoneme_and_keeps_the_others(e: &mut Engine) -> Vec<u32> {
    let g = face_gen_setup(e);
    parse_face_gen(e, true, "phoneme", 2, 25);
    args![g.a].to_vec()
}

fn prepare_modify_face_gen_ignores_an_out_of_range_index(e: &mut Engine) -> Vec<u32> {
    let g = face_gen_setup(e);
    parse_face_gen(e, true, "phoneme", 40, 25);
    args![g.a].to_vec()
}

fn prepare_modify_face_gen_replaces_one_modifier_after_clearing_the_mode_byte(
    e: &mut Engine,
) -> Vec<u32> {
    let g = face_gen_setup(e);
    parse_face_gen(e, true, "modifier", 5, 200);
    args![g.a].to_vec()
}

fn prepare_modify_face_gen_coord_minus_one_attaches_the_object_and_clears_the_bytes(
    e: &mut Engine,
) -> Vec<u32> {
    let g = face_gen_setup(e);
    fill_holder(e, g.holder_1b0);
    parse_face_gen(e, true, "coord", -1, 77);
    e.set_global(FACE_GEN_COORD_VALUE, 5u32);
    args![g.a].to_vec()
}

fn prepare_modify_face_gen_coord_one_sets_the_bytes_and_stores_the_value(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let g = face_gen_setup(e);
    fill_holder(e, g.holder_1b0);
    parse_face_gen(e, true, "coord", 1, 77);
    if stage == 0 {
        return args![g.a].to_vec();
    }

    e.call(0x005d_c9a0, &args![g.a]);

    parse_face_gen(e, true, "coord", 2, 99);
    args![g.a].to_vec()
}

fn prepare_modify_face_gen_coord_zero_rebuilds_the_head(e: &mut Engine) -> Vec<u32> {
    let (g, _base_form, _node) = rebuild_setup(e);

    parse_face_gen(e, true, "coord", 0, 0);
    args![g.a].to_vec()
}

fn prepare_modify_face_gen_coord_zero_skips_the_palette_without_a_node_and_needs_the_flag(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (g, _base_form, _) = rebuild_setup(e);
    parse_face_gen(e, true, "coord", 0, 0);

    e.mem.set_u32(g.query_reference + REF_NODE, 0);
    if stage == 0 {
        return args![g.a].to_vec();
    }

    e.call(0x005d_c9a0, &args![g.a]);

    e.mem.set_u32(g.query_reference + REF_FLAG_218, 0);
    args![g.a].to_vec()
}

fn prepare_modify_face_gen_reset_asks_the_target_and_sets_the_mode_byte(
    e: &mut Engine,
) -> Vec<u32> {
    let g = face_gen_setup(e);
    parse_face_gen(e, true, "reset", -1, 0);
    args![g.a].to_vec()
}

fn prepare_modify_face_gen_ignores_unknown_keywords(e: &mut Engine) -> Vec<u32> {
    let g = face_gen_setup(e);
    parse_face_gen(e, true, "nonsense", 1, 1);
    args![g.a].to_vec()
}

fn prepare_is_action_ref_compares_with_the_action_reference_and_echoes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    e.register_double(GET_ACTION_REF, |_, _| 0x55u32.into_ret());
    let result = e.mem.alloc(8);
    let a = ScriptArgs {
        result: Ptr::new(result),
        ..script(0x1000)
    };
    parse_gives(e, true, &[0x55]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005b_5950, &args![a]);

    parse_gives(e, true, &[0x56]);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005b_5950, &args![a]);

    let tls = e.tls();
    e.mem.set_u8(tls + TLS_ECHO, 1);
    accept(e, &[CONSOLE_PRINT]);
    parse_gives(e, true, &[0x55]);
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005b_5950, &args![a]);
    if stage == 3 {
        return args![ScriptArgs {
            this_obj: Ptr::NULL,
            ..a
        }]
        .to_vec();
    }

    parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_world_scene_graph_command_fills_the_window_from_the_reference(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_d(e);
    scene_graph_doubles(e);
    e.register_double(FN_00450B80, |_, a| {
        (if a[0] == 1 { 0x5001u32 } else { 0 }).into_ret()
    });
    let target = object_answering(e, &[(0x1d0, 0x6500)]);
    start_log(e);
    if stage == 0 {
        return args![script(target)].to_vec();
    }

    e.call(0x005b_ac90, &args![script(target)]);

    let _ = calls(e, SCENE_GRAPH_WINDOW_CONSTRUCT)[0][0];

    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_set_vel_puts_the_value_on_the_named_axis(e: &mut Engine, stage: u32) -> Vec<u32> {
    const V_TARGET: u32 = 0x0900_0045;
    engine_c(e);
    e.register_double(NI_POINT3_CONSTRUCT, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
        }
        a[0].into_ret()
    });
    e.register_double(V_TARGET, |_, _| 0x6000u32.into_ret());
    let velocities = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let record = velocities.clone();
    e.register_double(ADD_VELOCITY, move |e, a| {
        record.borrow_mut().push((
            a[0],
            [e.mem.f32(a[1]), e.mem.f32(a[1] + 4), e.mem.f32(a[1] + 8)],
            a[2],
        ));
        Ret::default()
    });
    let target = reference(e, &[(0x1d0, V_TARGET)], false);
    for (axis, _expected) in [
        (b'X', [3.5, 0.0, 0.0]),
        (b'Y', [0.0, 3.5, 0.0]),
        (b'Z', [0.0, 0.0, 3.5]),
        (b'Q', [0.0, 0.0, 0.0]),
    ] {
        velocities.borrow_mut().clear();
        parse_gives(e, true, &[u32::from(axis), 3.5f32.to_bits()]);
        e.call(0x005b_a5d0, &args![script(target)]);
    }

    velocities.borrow_mut().clear();
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_a5d0, &args![script(0)]);
    parse_gives(e, false, &[]);
    args![script(target)].to_vec()
}

fn prepare_test_code_prints_the_loaded_area_in_megabytes(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine_b(e);
    e.set_global(DOUBLE_MEGABYTE, 1048576.0f64);
    e.register_double(FN_004A8BB0, |e, a| {
        e.mem.set_f32(a[1], 3.0 * 1048576.0 + 524288.0);
        Ret::default()
    });
    accept(e, &[CONSOLE_PRINT]);
    parse_gives(e, true, &[0]);
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_9070, &args![script(0)]);
    let mut words = vec![MSG_LOADED_AREA_MEGABYTES];
    words.extend(args![3.5f64]);

    parse_gives(e, false, &[]);
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_actor_record_id_puts_the_form_id_of_the_actors_record_in_the_result(
    e: &mut Engine,
) -> Vec<u32> {
    query_engine(e);
    let actor = query_object_with(e, &[(0x100, V_IS_ACTOR)]);
    let mut a = command(e, 0);
    a.containing_obj = Ptr::new(actor);
    e.register_double(V_IS_ACTOR, |_, _| true.into_ret());
    let form = e.mem.alloc(0x20);
    let record = e.mem.alloc(8);
    e.mem.set_u32(record + 4, form);
    e.register_double(ACTOR_RECORD, move |_, _| record.into_ret());
    e.register_double(FORM_ID, |_, _| 0xabu32.into_ret());

    e.register_double(PUT_NUMERIC_ID_IN_DOUBLE, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_f64(a[1], id as f64);
        Ret::default()
    });
    e.mem.set_f64(a.result.addr(), 3.0);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_actor_record_id_leaves_zero_without_an_actor_record_or_form(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    query_engine(e);
    let actor = query_object_with(e, &[(0x100, V_IS_ACTOR)]);
    let mut a = command(e, 0);
    a.containing_obj = Ptr::new(actor);
    let record = e.mem.alloc(8);
    e.register_double(ACTOR_RECORD, move |_, _| record.into_ret());
    nothing(e, FORM_ID);
    nothing(e, PUT_NUMERIC_ID_IN_DOUBLE);

    e.register_double(V_IS_ACTOR, |_, _| false.into_ret());
    e.mem.set_f64(a.result.addr(), 3.0);
    query_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_eaa0, &args![a]);

    e.register_double(V_IS_ACTOR, |_, _| true.into_ret());
    query_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_eaa0, &args![a]);

    let none = command(e, actor);
    query_start_log(e);
    args![none].to_vec()
}

fn prepare_interface_object_commands_need_a_reference_with_an_object(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_d(e);
    interface_doubles(e);
    e.set_global(F32_0101E580, 15.0f32);
    e.register_double(FTOL, |_, a| (f64::take(a, &mut 0) as i32 as u32).into_ret());
    accept(e, &[FN_00800AC0, FN_00800D50, FN_00800E50, FN_00800ED0]);
    let target = object_answering(e, &[(0x1d0, 0x6000)]);
    let no_object = object_answering(e, &[(0x1d0, 0)]);

    parse_gives_floats(e, &[-2.75]);
    e.mem.set_u32(0x7100, 0xdead);
    start_log(e);
    if stage == 0 {
        return args![script(target)].to_vec();
    }

    e.call(0x005b_b570, &args![script(target)]);

    parse_gives(e, true, &[]);
    start_log(e);
    if stage == 1 {
        return args![script(target)].to_vec();
    }

    e.call(0x005b_b570, &args![script(target)]);

    for this_obj in [0, no_object] {
        e.mem.set_u32(0x7100, 0xdead);
        start_log(e);
        e.call(0x005b_b570, &args![script(this_obj)]);
    }
    parse_gives(e, false, &[]);
    if stage == 2 {
        return args![script(target)].to_vec();
    }

    e.call(0x005b_b570, &args![script(target)]);

    parse_gives(e, true, &[]);
    start_log(e);
    if stage == 3 {
        return args![script(target)].to_vec();
    }

    e.call(0x005b_b610, &args![script(target)]);

    e.mem.set_u32(0x7100, 0xdead);
    start_log(e);
    if stage == 4 {
        return args![script(no_object)].to_vec();
    }

    e.call(0x005b_b610, &args![script(no_object)]);

    parse_gives(e, false, &[]);
    if stage == 5 {
        return args![script(target)].to_vec();
    }

    e.call(0x005b_b610, &args![script(target)]);

    parse_gives(e, true, &[]);
    e.mem.set_u32(0x7100, 0xdead);
    start_log(e);
    if stage == 6 {
        return args![script(target)].to_vec();
    }

    e.call(0x005b_b6c0, &args![script(target)]);

    start_log(e);
    if stage == 7 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_b6c0, &args![script(0)]);

    parse_gives(e, false, &[]);
    args![script(target)].to_vec()
}

fn prepare_tangent_or_inverse_does_not_clamp(e: &mut Engine, stage: u32) -> Vec<u32> {
    query_engine(e);
    e.register_double(FLOAT_FN_0057DD70, |_, a| (f(a[0]) + 1.0).into_ret());
    e.register_double(FLOAT_FN_004B1460, |_, a| (f(a[0]) * 0.5).into_ret());
    let a = command(e, 0);
    parse_angle(e, 30.0, 0);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_c290, &args![a]);

    parse_angle(e, 5.0, 1);
    query_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_c290, &args![a]);

    query_parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_is_code_redeemed_prints_yes_and_stores_one(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    let a = parsed_one(e, 0, 0);
    code_record_doubles(e, CODE_IS_REDEEMED, 1);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_is_code_redeemed_prints_no_and_stores_zero(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    let a = parsed_one(e, 0, 0);
    e.mem.set_f64(a.result.addr(), 9.0);
    code_record_doubles(e, CODE_IS_REDEEMED, 0);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_is_code_redeemed_returns_the_answer_byte_itself(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    let a = parsed_one(e, 0, 0);
    code_record_doubles(e, CODE_IS_REDEEMED, 0x1_0002);
    args![a].to_vec()
}

fn prepare_is_code_redeemed_does_nothing_when_the_parameters_do_not_parse(
    e: &mut Engine,
) -> Vec<u32> {
    query_engine(e);
    let a = command(e, 0);
    query_parse_gives(e, false, &[]);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_sine_or_inverse_converts_between_degrees_and_the_function_values(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    query_engine(e);

    e.register_double(FLOAT_FN_004E44B0, |_, a| (f(a[0]) + 1.0).into_ret());
    e.register_double(FLOAT_FN_004B5510, |_, a| (f(a[0]) * 0.5).into_ret());
    let a = command(e, 0);

    parse_angle(e, 90.0, 0);
    query_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_c0f0, &args![a]);
    let _ = radians_of(90.0);

    for (value, _clamped) in [(2.0f32, 1.0f32), (-5.0, -1.0), (0.25, 0.25)] {
        parse_angle(e, value, 1);
        query_start_log(e);
        e.call(0x005d_c0f0, &args![a]);
    }
    query_parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_cosine_or_inverse_converts_between_degrees_and_the_function_values(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    query_engine(e);
    e.register_double(FLOAT_FN_004E4470, |_, a| (f(a[0]) + 1.0).into_ret());
    e.register_double(FLOAT_FN_004F6E40, |_, a| (f(a[0]) * 0.5).into_ret());
    let a = command(e, 0);
    parse_angle(e, 45.0, 0);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_c1b0, &args![a]);

    for (value, _clamped) in [(1.5f32, 1.0f32), (-1.5, -1.0), (-0.5, -0.5)] {
        parse_angle(e, value, 1);
        query_start_log(e);
        e.call(0x005d_c1b0, &args![a]);
    }
    query_parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_archive_profile_appends_the_extension_and_reports_it_is_disabled(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    output_engine(e);
    put_str(e, EXTENSION_TXT, ".txt");
    put_str(e, DEFAULT_ARCHIVE_PROFILE, "ArchiveProfile.txt");
    e.register_double(ARCHIVE_PROFILE_START, |_, _| false.into_ret());
    e.register_double(PARSE_PARAMETERS, |e, a| {
        e.mem.set_cstr(a[7], b"prof");
        true.into_ret()
    });
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_6b50, &args![script(0)]);
    let _path = calls(e, STRCAT_S)[0][0];

    e.register_double(PARSE_PARAMETERS, |e, a| {
        e.mem.set_cstr(a[7], b"prof.txt");
        true.into_ret()
    });
    e.register_double(ARCHIVE_PROFILE_START, |_, _| true.into_ret());
    start_log(e);
    if stage == 1 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_6b50, &args![script(0)]);

    let _ = calls(e, ARCHIVE_PROFILE_START)[0][0];

    e.register_double(PARSE_PARAMETERS, |_, _| false.into_ret());
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_set_weather_stores_the_weather_in_the_override_or_default_slot(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_b(e);
    let (sky, _, _weather) = sky_world(e);
    e.set_global(PLAYER, 0x4000u32);

    parse_gives(e, true, &[0x1111, 1]);
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_7590, &args![script(0)]);

    parse_gives(e, true, &[0x2222, 0]);
    start_log(e);
    if stage == 1 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_7590, &args![script(0)]);

    set_echo(e, true);
    start_log(e);
    if stage == 2 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_7590, &args![script(0)]);

    set_echo(e, false);

    e.mem.set_u32(sky + 0x10, 0);
    parse_gives(e, true, &[0x3333, 5]);
    start_log(e);
    if stage == 3 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_7590, &args![script(0)]);

    parse_gives(e, false, &[]);
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_logarithm_divides_the_logarithms_of_the_value_and_the_base(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    ln_engine(e);
    let a = command(e, 0);
    query_parse_gives(e, true, &[8.0f32.to_bits(), 2.0f32.to_bits()]);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_c3b0, &args![a]);
    let _ = (8.0f64.ln() as f32) as f64 / (2.0f64.ln() as f32) as f64;

    query_parse_gives(e, true, &[8.0f32.to_bits(), 1.0f32.to_bits()]);
    e.mem.set_f64(a.result.addr(), 5.0);
    query_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_c3b0, &args![a]);

    query_parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_logarithm_starts_with_value_0_and_base_e(e: &mut Engine) -> Vec<u32> {
    ln_engine(e);
    let a = command(e, 0);

    e.register_double(QUERY_PARSE_PARAMETERS, |_e, _a| true.into_ret());
    args![a].to_vec()
}

fn prepare_ini_refresh_loads_each_ini_file_that_has_a_name(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine_b(e);

    let directory = e.mem.alloc(16);
    e.mem.set_cstr(directory, b"C:\\Game\\");
    let names = [
        (FALLOUT_INI_NAME, b"Fallout.ini".as_slice()),
        (CUSTOM_INI_NAME, b"Custom.ini".as_slice()),
        (FALLOUT_PREFS_INI_NAME, b"FalloutPrefs.ini".as_slice()),
    ];
    for (slot, text) in names {
        let at = e.mem.alloc(32);
        e.mem.set_cstr(at, text);
        e.set_global(slot, at);
    }
    e.register_double(FN_004DC110, move |_, _| directory.into_ret());
    e.register_double(STRCPY_S, |e, a| {
        let text = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    e.register_double(STRCAT_S, |e, a| {
        let mut text = e.mem.cstr(a[0]);
        text.extend(e.mem.cstr(a[2]));
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    e.register_double(FN_0044F560, |_, _| 0xa000u32.into_ret());
    e.register_double(FN_004DE490, |_, _| 0xb000u32.into_ret());

    e.register_double(FN_005E0200, |e, a| {
        let path = String::from_utf8(e.mem.cstr(a[1])).unwrap();
        let mut log = e.mem.cstr(0x0126_8100);
        log.extend_from_slice(format!("{}|{}\n", a[0], path).as_bytes());
        e.mem.set_cstr(0x0126_8100, &log);
        Ret::default()
    });
    accept(e, &[CONSOLE_PRINT]);
    start_log(e);
    if stage == 0 {
        return args![].to_vec();
    }

    e.call(0x005b_72f0, &args![]);
    let _ = String::from_utf8(e.mem.cstr(0x0126_8100)).unwrap();

    e.set_global(CUSTOM_INI_NAME, 0u32);
    e.mem.set_cstr(0x0126_8100, b"");
    args![].to_vec()
}

fn prepare_visit_matching_references_calls_slot_320_on_the_matching_references(
    e: &mut Engine,
) -> Vec<u32> {
    query_engine(e);
    let _ = set_player(e);
    let a = command(e, 0);
    let both = query_reference(e);
    let only_first = query_reference(e);
    let neither = query_reference(e);
    e.register_double(V_REFERENCE_224, |e, a| {
        (e.mem.u32(a[0] + 0x10) != 0).into_ret()
    });
    e.register_double(V_REFERENCE_318, |e, a| {
        (e.mem.u32(a[0] + 0x14) != 0).into_ret()
    });
    nothing(e, V_REFERENCE_320);
    e.mem.set_u32(both + 0x10, 1);
    e.mem.set_u32(both + 0x14, 1);
    e.mem.set_u32(only_first + 0x10, 1);
    e.mem.set_u32(neither + 0x14, 1);

    reference_list(e, 3, vec![only_first, 0, both, neither]);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_the_other_memory_dump_command_configures_the_output_with_flag_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    output_engine(e);
    put_str(e, DEFAULT_MEM_STATS, "OutputMemStats.mhd");
    e.register_double(PARSE_PARAMETERS, |e, a| {
        e.mem.set_cstr(a[7], b"Other.mhd");
        true.into_ret()
    });
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_6a30, &args![script(0)]);
    let _ = calls(e, MEM_STATS_FILE_CONSTRUCT)[0][0];
    let _ = calls(e, MEM_STATS_FILE_CONSTRUCT)[0][1];

    e.register_double(PARSE_PARAMETERS, |_, _| false.into_ret());
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_collision_toggle_inverts_the_flag_of_a_reference_or_asks_the_tes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_c(e);
    e.register_double(FORM_TEST_FLAG_10, |e, a| {
        (e.mem.u32(a[0] + 8) & 0x10 != 0).into_ret()
    });
    e.register_double(FORM_SET_FLAG_10, |e, a| {
        let flags = e.mem.u32(a[0] + 8);
        let flags = if a[1] as u8 != 0 {
            flags | 0x10
        } else {
            flags & !0x10
        };
        e.mem.set_u32(a[0] + 8, flags);
        Ret::default()
    });
    e.register_double(REFR_GET_NAME_TEXT, |_, _| 0x5555u32.into_ret());
    accept(e, &[CONSOLE_PRINT, FN_00456BE0]);
    let form = e.mem.alloc(0x40);
    e.mem.set_u32(form + 8, 0x3);
    start_log(e);
    if stage == 0 {
        return args![script(form)].to_vec();
    }

    e.call(0x005b_9640, &args![script(form)]);

    set_echo(e, true);
    if stage == 1 {
        return args![script(form)].to_vec();
    }

    e.call(0x005b_9640, &args![script(form)]);

    if stage == 2 {
        return args![script(form)].to_vec();
    }

    e.call(0x005b_9640, &args![script(form)]);

    e.set_global(GLOBAL_0011DEA10, 0x7000u32);
    e.register_double(FN_00456C70, |e, _| e.mem.u8(0x011c_3c0d).into_ret());
    start_log(e);
    if stage == 3 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_9640, &args![script(0)]);

    e.mem.set_u8(0x011c_3c0d, 1);
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_quarter_count_leaves_the_result_without_a_matching_entry(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    query_engine(e);
    let (form, _) = quarter_world(e, 0x55, 100, &[(1, 90)]);
    let a = command(e, 0);
    query_parse_gives(e, true, &[form]);
    e.mem.set_f64(a.result.addr(), 9.0);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_ec30, &args![a]);

    let (form, _) = quarter_world(e, 0x55, 100, &[(1, 90), (0xffff_ffff, 0), (0x55, 100)]);
    query_parse_gives(e, true, &[form]);
    args![a].to_vec()
}

fn prepare_quarter_count_fails_without_a_form(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    quarter_world(e, 0x55, 100, &[]);
    let a = command(e, 0);
    query_parse_gives(e, true, &[0]);
    args![a].to_vec()
}

fn prepare_get_dlc_count_prints_the_number_of_packages(e: &mut Engine, count: u32) -> Vec<u32> {
    query_engine(e);
    dlc_doubles(e, 0x7000);
    e.register_double(LIST_COUNT_NON_NULL, move |_, _a| count.into_ret());
    nothing(e, QUERY_SPRINTF_S);
    let a = command(e, 0);
    query_parse_gives(e, true, &[]);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_get_dlc_count_is_zero_without_a_list_and_fails_when_the_parse_fails(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    query_engine(e);
    dlc_doubles(e, 0);
    nothing(e, QUERY_SPRINTF_S);
    let a = command(e, 0);
    query_parse_gives(e, true, &[]);
    e.mem.set_f64(a.result.addr(), 4.0);
    query_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_f930, &args![a]);

    query_parse_gives(e, false, &[]);
    e.mem.set_f64(a.result.addr(), 4.0);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_set_mod_slot_ignores_other_slots_and_non_actors(e: &mut Engine) -> Vec<u32> {
    for (actor, slot) in [(true, 0u32), (true, 4), (true, 0xffff_ffff), (false, 2)] {
        query_engine(e);
        let this_obj = weapon_mod_doubles(e, actor);
        let a = command(e, this_obj);
        query_parse_gives(e, true, &[7, slot]);
        query_start_log(e);
        e.call(0x005d_dae0, &args![a]);
    }
    query_engine(e);
    let this_obj = weapon_mod_doubles(e, true);
    let a = command(e, this_obj);
    query_parse_gives(e, false, &[]);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_debug_text_command_lists_or_selects_a_name(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine_d(e);
    e.set_global(DEBUG_TEXT_TABLE, 0x7000u32);
    accept(
        e,
        &[
            DEBUG_TEXT_TABLE_LIST,
            DEBUG_TEXT_TABLE_SELECT,
            WRITE_PRIVATE_PROFILE_STRING,
        ],
    );
    let directory = text_at(e, b"C:\\Game\\");
    e.mem.set_cstr(TEXT_CUSTOM_INI, b"Custom.ini");
    e.register_double(FN_004DC110, move |_, _| directory.into_ret());
    e.register_double(STRCPY_S, |e, a| {
        let text = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    e.register_double(STRCAT_S, |e, a| {
        let mut text = e.mem.cstr(a[0]);
        text.extend(e.mem.cstr(a[2]));
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    e.register_double(WRITE_PRIVATE_PROFILE_STRING, |e, a| {
        let line = format!(
            "{}|{}|{}|{}",
            a[0],
            a[1],
            String::from_utf8(e.mem.cstr(a[2])).unwrap(),
            String::from_utf8(e.mem.cstr(a[3])).unwrap()
        );
        e.mem.set_cstr(0x0126_8200, line.as_bytes());
        Ret::default()
    });

    parse_gives_text(e, b"", 0);
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_a7c0, &args![script(0)]);

    parse_gives_text(e, b"Stats", 3);
    start_log(e);
    if stage == 1 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_a7c0, &args![script(0)]);

    parse_gives(e, false, &[]);
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_toggle_ai_works_on_an_actor_or_on_all_ai(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine_d(e);
    actor_cast_double(e);
    accept(
        e,
        &[
            CONSOLE_PRINT,
            ACTOR_END_MOVEMENT,
            PROCESS_LISTS_TURN_OFF_MOVEMENT_IN_HIGH,
        ],
    );
    set_echo(e, true);
    let actor = reference(e, &[], true);
    let other = reference(e, &[], true);

    parse_gives(e, true, &[0]);
    start_log(e);
    if stage == 0 {
        return args![script(actor)].to_vec();
    }

    e.call(0x005b_bf70, &args![script(actor)]);

    parse_gives(e, true, &[other]);
    start_log(e);
    if stage == 1 {
        return args![script(actor)].to_vec();
    }

    e.call(0x005b_bf70, &args![script(actor)]);

    parse_gives(e, true, &[0]);
    start_log(e);
    if stage == 2 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_bf70, &args![script(0)]);

    if stage == 3 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_bf70, &args![script(0)]);

    parse_gives(e, false, &[]);
    args![script(actor)].to_vec()
}

fn prepare_add_item_to_leveled_list_builds_the_extra_data_with_the_percentage(
    e: &mut Engine,
) -> Vec<u32> {
    query_engine(e);
    let a = command(e, 0);
    leveled_list_doubles(e);
    e.mem.set_f64(a.result.addr(), 5.0);
    query_parse_gives(
        e,
        true,
        &[0x1000, 0x20, 0x1_0003, 0x2_0004, 50.0f32.to_bits()],
    );
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_add_item_to_leveled_list_defaults_to_one_hundred_percent(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    let a = command(e, 0);
    leveled_list_doubles(e);
    e.set_global(DEFAULT_PERCENT, 100.0f32);
    query_parse_gives(e, true, &[0x1000, 0x20, 1, 2]);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_add_item_to_leveled_list_needs_the_list_item_and_second_number(
    e: &mut Engine,
) -> Vec<u32> {
    query_engine(e);
    let a = command(e, 0);
    leveled_list_doubles(e);
    for outs in [[0u32, 0x20, 1, 2], [0x1000, 0, 1, 2], [0x1000, 0x20, 1, 0]] {
        query_parse_gives(e, true, &outs);
        query_start_log(e);
        e.call(0x005d_e700, &args![a]);
    }
    query_parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_add_item_to_leveled_list_passes_a_null_extra_when_the_allocation_fails(
    e: &mut Engine,
) -> Vec<u32> {
    query_engine(e);
    let a = command(e, 0);
    leveled_list_doubles(e);
    answer(e, QUERY_OPERATOR_NEW, 0);
    query_parse_gives(e, true, &[0x1000, 0x20, 1, 2]);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_set_minimal_use_sets_the_door_state_and_updates_quest_targets(
    e: &mut Engine,
) -> Vec<u32> {
    minimal_use_engine(e);
    let _ = set_player(e);
    let (query_reference, _base) = reference_with_base(e, 0x1c);
    let script = query_object_with(e, &[(0x130, V_NAME)]);
    let mut a = command(e, query_reference);
    a.script_obj = Ptr::new(script);
    for (parsed, _state) in [(1u32, 1u32), (0, 0), (5, 1)] {
        query_parse_gives(e, true, &[parsed]);
        query_start_log(e);
        e.call(0x005d_c5e0, &args![a]);
    }
    query_parse_gives(e, false, &[]);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_set_quarter_level_stores_the_level_and_the_scaled_value(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    let (form, _records) = quarter_world(e, 0x55, 100, &[(1, 90), (0x55, 5)]);
    let a = command(e, 0);
    query_parse_gives(e, true, &[form, 3]);
    args![a].to_vec()
}

fn prepare_set_quarter_level_ignores_a_level_out_of_range(e: &mut Engine, stage: u32) -> Vec<u32> {
    for level in [5u32, 0xffff_ffff] {
        query_engine(e);
        let (form, _records) = quarter_world(e, 0x55, 100, &[(0x55, 5)]);
        let a = command(e, 0);
        query_parse_gives(e, true, &[form, level]);
        e.call(0x005d_ed40, &args![a]);
    }
    query_engine(e);
    let (form, _records) = quarter_world(e, 0x55, 100, &[(0x55, 5)]);
    let a = command(e, 0);

    query_parse_gives(e, true, &[form, 0]);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_ed40, &args![a]);

    query_parse_gives(e, true, &[0, 2]);
    args![a].to_vec()
}

fn prepare_persistent_ref_count_counts_the_persistent_values(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    let table = e.mem.alloc(0x20);
    e.set_global(HASH_TABLE_011C54C0, table);

    let make = |e: &mut Engine, flag: bool, word: u32| {
        let query_object = query_object_with(e, &[(0xf0, V_FLAG_F0)]);
        e.mem.set_u8(query_object + 0x10, flag as u8);
        e.mem.set_u32(query_object + 8, word);
        query_object
    };
    let values = [
        make(e, true, 0x400),
        make(e, false, 0x400),
        make(e, true, 0x3ff),
        0,
        make(e, true, 0x4ff),
    ];
    e.register_double(V_FLAG_F0, |e, a| (e.mem.u8(a[0] + 0x10) != 0).into_ret());
    e.register_double(FIELD_8, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(HASH_TABLE_FIRST, |_, _| 1u32.into_ret());
    let mut index = 0;
    e.register_double(HASH_TABLE_NEXT, move |e, a| {
        e.mem.set_u32(a[3], values[index]);
        index += 1;
        e.mem
            .set_u32(a[1], if index < values.len() { 1 } else { 0 });
        Ret::default()
    });
    let a = command(e, 0);
    e.mem.set_f64(a.result.addr(), 9.0);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_persistent_ref_count_prints_the_count_and_needs_the_table(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    query_engine(e);
    let a = command(e, 0);
    e.mem.set_f64(a.result.addr(), 9.0);
    query_set_echo(e, true);

    query_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_fe90, &args![a]);

    let table = e.mem.alloc(0x20);
    e.set_global(HASH_TABLE_011C54C0, table);
    e.register_double(HASH_TABLE_FIRST, |_, _| 0u32.into_ret());
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_radial_blur_replaces_the_running_instance(e: &mut Engine) -> Vec<u32> {
    engine_d(e);
    e.set_global(F32_01016248, 0.5f32);
    e.register_double(NI_POINT2_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        a[0].into_ret()
    });
    accept(e, &[IMAGE_SPACE_MODIFIER_INSTANCE_STOP, CONSOLE_PRINT]);
    e.register_double(RADIAL_BLUR_TRIGGER, |e, a| {
        e.mem.set_u32(0x0126_8700, e.mem.u32(a[5]));
        e.mem.set_u32(0x0126_8704, e.mem.u32(a[5] + 4));
        0x7400u32.into_ret()
    });
    e.map(0x7000, 0x1000);
    e.set_global(RADIAL_BLUR_INSTANCE, 0x7200u32);
    parse_gives_floats(e, &[1.0, 2.0, 3.0, 4.0, 5.0]);
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_radial_blur_with_bad_arguments_prints_the_usage_and_fails(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_d(e);
    accept(e, &[IMAGE_SPACE_MODIFIER_INSTANCE_STOP, CONSOLE_PRINT]);
    e.register_double(RADIAL_BLUR_TRIGGER, |_, _| 0u32.into_ret());
    e.set_global(RADIAL_BLUR_INSTANCE, 0x7200u32);
    parse_gives(e, false, &[]);
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_bc50, &args![script(0)]);

    set_echo(e, true);
    if stage == 1 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_bc50, &args![script(0)]);

    parse_gives(e, true, &[]);
    start_log(e);
    e.register_double(NI_POINT2_CONSTRUCT, |_, a| a[0].into_ret());
    args![script(0)].to_vec()
}

fn prepare_set_target_refraction_fire_passes_the_period(e: &mut Engine, stage: u32) -> Vec<u32> {
    const V_PROPERTY: u32 = 0x0900_0042;
    engine_c(e);
    refraction_gate(e, true);
    float_doubles(e);
    cast_double(e);
    accept(e, &[SET_REFRACTION_RECURSE, CONSOLE_PRINT]);
    e.register_double(V_PROPERTY, |_, _| 0x6000u32.into_ret());
    e.register_double(REFR_GET_NAME_TEXT, |_, _| 0x5555u32.into_ret());
    let plain = reference(e, &[(0x1d0, V_PROPERTY)], false);
    parse_gives(e, true, &[2.0f32.to_bits(), 3]);
    set_echo(e, true);
    start_log(e);
    if stage == 0 {
        return args![script(plain)].to_vec();
    }

    e.call(0x005b_9b40, &args![script(plain)]);

    let [_lo, _hi] = f64_words(1.0);

    let actor = reference(e, &[(0x1d0, V_PROPERTY)], true);
    start_log(e);
    if stage == 1 {
        return args![script(actor)].to_vec();
    }

    e.call(0x005b_9b40, &args![script(actor)]);

    e.register_double(V_PROPERTY, |_, _| 0u32.into_ret());
    start_log(e);
    if stage == 2 {
        return args![script(plain)].to_vec();
    }

    e.call(0x005b_9b40, &args![script(plain)]);

    parse_gives(e, false, &[]);
    if stage == 3 {
        return args![script(plain)].to_vec();
    }

    e.call(0x005b_9b40, &args![script(plain)]);
    refraction_gate(e, false);
    start_log(e);
    args![script(plain)].to_vec()
}

fn prepare_debug_marker_command_flips_or_sets_its_byte(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine_d(e);
    e.set_global(FLOAT_MINUS_ONE, -1.0f32);
    e.register_double(FN_00450B80, |e, _a| {
        let object = e.mem.u32(0x0126_8500);
        object.into_ret()
    });
    let object = e.mem.alloc(0x210);
    for (i, word) in [1u32, 2, 3].iter().enumerate() {
        e.mem.set_u32(object + 0x1f0 + 4 * i as u32, *word);
    }
    e.mem.set_u32(0x0126_8500, object);
    accept(e, &[FN_00B5A8C0]);

    parse_gives(e, true, &[]);
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_b8c0, &args![script(0)]);

    let _ = (-1.0f32).to_bits();
    if stage == 1 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_b8c0, &args![script(0)]);

    parse_gives_floats(e, &[0.0, -0.0]);
    if stage == 2 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_b8c0, &args![script(0)]);

    for values in [[2.0f32, -1.0], [-1.0, 0.25], [f32::NAN, -1.0]] {
        e.set_global(FLAG_011CAE47, 0u8);
        parse_gives_floats(e, &values);
        e.call(0x005b_b8c0, &args![script(0)]);

        e.set_global(FLAG_011CAE47, 1u8);
        e.call(0x005b_b8c0, &args![script(0)]);
    }

    parse_gives_floats(e, &[2.0, 4.0]);
    start_log(e);
    if stage == 3 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_b8c0, &args![script(0)]);

    parse_gives(e, false, &[]);
    args![script(0)].to_vec()
}

fn prepare_show_activator_menu_uses_the_talking_activator_of_the_base_form(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    query_engine(e);
    reference_doubles(e);
    let this_obj = query_object_with(e, &[(0xfc, V_FLAG_FC), (0x100, V_IS_ACTOR)]);
    let a = command(e, this_obj);
    e.register_double(V_FLAG_FC, |_, _| false.into_ret());
    e.register_double(DYNAMIC_CAST, |_, _| 0x7000u32.into_ret());
    query_parse_gives(e, false, &[5]);
    query_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_eb10, &args![a]);

    e.register_double(DYNAMIC_CAST, |_, _| 0u32.into_ret());
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_show_activator_menu_uses_an_actor_candidate_itself(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    reference_doubles(e);
    let this_obj = query_object_with(e, &[(0xfc, V_FLAG_FC), (0x100, V_IS_ACTOR)]);
    let a = command(e, this_obj);
    e.register_double(V_FLAG_FC, |_, _| true.into_ret());
    e.register_double(V_IS_ACTOR, |_, _| true.into_ret());
    query_parse_gives(e, true, &[9]);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_show_activator_menu_follows_the_base_form_of_a_candidate_with_the_flag_byte(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    query_engine(e);
    reference_doubles(e);
    let this_obj = query_object_with(e, &[(0xfc, V_FLAG_FC), (0x100, V_IS_ACTOR)]);
    let a = command(e, this_obj);
    e.register_double(V_FLAG_FC, |_, _| true.into_ret());
    e.register_double(V_IS_ACTOR, |_, _| false.into_ret());
    query_parse_gives(e, true, &[9]);
    bool_double(e, BYTE_AT_81, true);
    query_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_eb10, &args![a]);

    let inner = this_obj + 0x2000;
    let _ = inner + 0x1000;

    bool_double(e, BYTE_AT_81, false);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_show_activator_menu_does_nothing_without_this_obj(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    reference_doubles(e);
    let a = command(e, 0);
    query_parse_gives(e, true, &[9]);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_set_lod_object_distance_sets_the_settings_and_updates_the_terrain(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_d(e);
    e.map(0x7000, 0x1000);
    e.set_global(GLOBAL_0011DEA10, 0x7000u32);
    e.set_global(GLOBAL_0011DEA0C, 0x7400u32);
    let player = object_answering(e, &[(PLAYER_POSITION_SLOT, 0x7800)]);
    e.set_global(PLAYER, player);
    e.register_double(TES_GET_WORLD_SPACE, |_, a| (a[0] + 1).into_ret());
    e.register_double(WORLD_SPACE_GET_TERRAIN_MANAGER, |_, _a| {
        0x7500u32.into_ret()
    });
    accept(
        e,
        &[
            SETTING_SET_FLOAT,
            TERRAIN_MANAGER_UPDATE,
            FN_00558310,
            FN_0043C490,
        ],
    );
    e.register_double(FN_0045C670, |_, _| 0x7600u32.into_ret());
    parse_gives_floats(e, &[250.0, 600.0]);

    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_b390, &args![script(0)]);

    let _ = e
        .call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(_, words)| words.first() == Some(&player))
        .count();

    e.mem.set_u8(0x7406, 1);
    e.register_double(FN_00558310, |_, _a| 0x7700u32.into_ret());
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_set_lod_object_distance_without_parsing_or_a_terrain_manager(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_d(e);
    e.map(0x7000, 0x1000);
    e.set_global(GLOBAL_0011DEA10, 0x7000u32);
    e.register_double(TES_GET_WORLD_SPACE, |_, _| 0u32.into_ret());
    e.register_double(WORLD_SPACE_GET_TERRAIN_MANAGER, |_, _| 0u32.into_ret());
    accept(e, &[SETTING_SET_FLOAT]);

    parse_gives(e, false, &[]);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_b390, &args![script(0)]);

    let unparsed = ScriptArgs {
        param_info: 0,
        ..script(0)
    };
    start_log(e);
    if stage == 1 {
        return args![unparsed].to_vec();
    }

    e.call(0x005b_b390, &args![unparsed]);

    e.register_double(WORLD_SPACE_GET_TERRAIN_MANAGER, |_, _| 0x7500u32.into_ret());
    e.set_global(GLOBAL_0011DEA0C, 0x7400u32);
    let player = object_answering(e, &[(PLAYER_POSITION_SLOT, 1)]);
    e.set_global(PLAYER, player);
    accept(e, &[TERRAIN_MANAGER_UPDATE]);
    start_log(e);
    args![unparsed].to_vec()
}

fn prepare_is_image_space_active_finds_the_world_space(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    let a = command(e, 0);
    image_space_list(e, &[Some(Some(5)), Some(Some(9)), Some(Some(9))]);
    query_parse_gives(e, true, &[9]);
    e.mem.set_f64(a.result.addr(), 4.0);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_is_image_space_active_reports_inactive_when_nothing_matches(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    let a = command(e, 0);
    image_space_list(e, &[Some(Some(5)), None, Some(None), Some(Some(6))]);
    query_parse_gives(e, true, &[9]);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_is_image_space_active_with_an_empty_list_or_bad_parameters(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    query_engine(e);
    let a = command(e, 0);
    image_space_list(e, &[]);
    query_parse_gives(e, true, &[9]);
    query_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_e4a0, &args![a]);

    e.mem.set_f64(a.result.addr(), 4.0);
    query_parse_gives(e, false, &[]);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_set_target_refraction_applies_the_limited_power(e: &mut Engine, stage: u32) -> Vec<u32> {
    const V_PROPERTY: u32 = 0x0900_0040;
    const V_ACTOR_REFRACTION: u32 = 0x0900_0041;
    engine_c(e);
    refraction_gate(e, true);
    float_doubles(e);
    cast_double(e);
    accept(
        e,
        &[SET_REFRACTION_RECURSE, CONSOLE_PRINT, V_ACTOR_REFRACTION],
    );
    e.register_double(V_PROPERTY, |_, _| 0x6000u32.into_ret());
    e.register_double(REFR_GET_NAME_TEXT, |_, _| 0x5555u32.into_ret());
    let _ = 0.0f32.to_bits();

    let plain = reference(e, &[(0x1d0, V_PROPERTY)], false);
    parse_gives(e, true, &[1.5f32.to_bits()]);
    start_log(e);
    if stage == 0 {
        return args![script(plain)].to_vec();
    }

    e.call(0x005b_9950, &args![script(plain)]);

    parse_gives(e, true, &[(-0.5f32).to_bits()]);
    set_echo(e, true);
    start_log(e);
    if stage == 1 {
        return args![script(plain)].to_vec();
    }

    e.call(0x005b_9950, &args![script(plain)]);

    let [_lo, _hi] = f64_words(0.0);

    let actor = reference(e, &[(0x384, V_ACTOR_REFRACTION)], true);
    e.set_global(PLAYER, actor);
    parse_gives(e, true, &[0.25f32.to_bits()]);
    start_log(e);
    if stage == 2 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_9950, &args![script(0)]);

    let [_lo, _hi] = f64_words(0.25);

    parse_gives(e, false, &[]);
    if stage == 3 {
        return args![script(plain)].to_vec();
    }

    e.call(0x005b_9950, &args![script(plain)]);
    refraction_gate(e, false);
    start_log(e);
    args![script(plain)].to_vec()
}

fn prepare_transfer_gives_the_target_the_base_form_and_the_worn_entry(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    e.register_double(DYNAMIC_CAST, |_, a| a[0].into_ret());
    e.register_double(FN_00575400, |_, _| true.into_ret());
    e.register_double(GET_INVENTORY_CHANGES, |_, _| 0x5150u32.into_ret());
    e.register_double(WEARING_OBJECT, |_, _| 0x7777u32.into_ret());
    accept(e, &[CHECK_QUEST_TARGET_UPDATE, FN_00704AF0]);
    let this_obj = object_with(e, &[]);
    e.mem.set_u32(this_obj + 0x20, 0xba5e);
    let target = object_with(e, &[(0x17c, V_RECORD)]);
    e.set_global(PLAYER, target);
    parse_gives(e, true, &[9]);
    start_log(e);
    let a = ScriptArgs {
        containing_obj: Ptr::new(target),
        ..script(this_obj)
    };
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005b_53d0, &args![a]);

    e.register_double(DYNAMIC_CAST, |_, _| 0u32.into_ret());
    e.set_global(PLAYER, 0x4444u32);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005b_53d0, &args![a]);

    start_log(e);
    if stage == 2 {
        return args![script(this_obj)].to_vec();
    }

    e.call(0x005b_53d0, &args![script(this_obj)]);

    parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_set_target_falloff_converts_the_given_channels(e: &mut Engine, stage: u32) -> Vec<u32> {
    const V_PROPERTY: u32 = 0x0900_0043;
    engine_c(e);
    float_doubles(e);
    accept(e, &[CONSOLE_PRINT]);

    e.mem.set_f32(FLOAT_MINUS_ONE, -1.0);
    e.mem.set_f64(DOUBLE_MINUS_ONE, -1.0);
    e.mem.set_f32(FALLOFF_MAX_ANGLE, 90.0);
    e.mem
        .set_f64(DOUBLE_DEGREES_TO_RADIANS, std::f64::consts::PI / 180.0);
    for i in 0..4 {
        e.mem.set_f32(FALLOFF_BASE_COLOUR + 4 * i, 1.0);
    }
    e.register_double(COLOUR_SCALE, |e, a| {
        for i in 0..4 {
            let value = e.mem.f32(a[0] + 4 * i) * f32::from_bits(a[2]);
            e.mem.set_f32(a[1] + 4 * i, value);
        }
        a[1].into_ret()
    });

    e.register_double(FN_004E4470, |_, a| (f32::from_bits(a[0]) * 2.0).into_ret());
    let colours = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let record = colours.clone();
    e.register_double(SET_FALLOFF_RECURSE, move |e, a| {
        record.borrow_mut().push((
            a[0],
            (0..4).map(|i| e.mem.f32(a[1] + 4 * i)).collect::<Vec<_>>(),
        ));
        Ret::default()
    });
    e.register_double(V_PROPERTY, |_, _| 0x6000u32.into_ret());
    let target = reference(e, &[(0x1d0, V_PROPERTY)], false);

    parse_gives(
        e,
        true,
        &[
            120.0f32.to_bits(),
            (-1.0f32).to_bits(),
            0.5f32.to_bits(),
            2.0f32.to_bits(),
        ],
    );
    if stage == 0 {
        return args![script(target)].to_vec();
    }

    e.call(0x005b_9c90, &args![script(target)]);
    let _ = ((90.0f64 * (std::f64::consts::PI / 180.0)) as f32) * 2.0;

    colours.borrow_mut().clear();
    parse_gives(
        e,
        true,
        &[
            (-1.0f32).to_bits(),
            (-5.0f32).to_bits(),
            (-0.5f32).to_bits(),
            (-1.0f32).to_bits(),
        ],
    );
    if stage == 1 {
        return args![script(target)].to_vec();
    }

    e.call(0x005b_9c90, &args![script(target)]);

    colours.borrow_mut().clear();
    parse_gives(e, false, &[]);
    if stage == 2 {
        return args![script(target)].to_vec();
    }

    e.call(0x005b_9c90, &args![script(target)]);

    start_log(e);
    if stage == 3 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_9c90, &args![script(0)]);

    set_echo(e, true);
    args![script(0)].to_vec()
}

fn prepare_activate_runs_with_the_action_flags_and_guards_against_nesting(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    accept(e, &[SET_ACTION, CLEAR_ACTION, ACTIVATE]);
    e.register_double(GET_ACTION_REF, |_, _| 0x55u32.into_ret());
    e.register_double(FN_00440DA0, |_, _| false.into_ret());
    e.register_double(HAS_ACTION, |_, _| false.into_ret());
    e.set_global(PLAYER, 0x4444u32);
    let tls = e.tls();

    parse_gives(e, true, &[0, 0]);
    start_log(e);
    if stage == 0 {
        return args![script(0x1000)].to_vec();
    }

    e.call(0x005b_59f0, &args![script(0x1000)]);
    let _order: Vec<(u32, u32)> = e
        .call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| [SET_ACTION, ACTIVATE, CLEAR_ACTION].contains(a))
        .map(|(a, w)| (*a, w[1]))
        .collect();

    parse_gives(e, true, &[0x66, 1]);
    start_log(e);
    if stage == 1 {
        return args![script(0x1000)].to_vec();
    }

    e.call(0x005b_59f0, &args![script(0x1000)]);

    e.register_double(FN_00440DA0, |_, _| true.into_ret());
    start_log(e);
    if stage == 2 {
        return args![script(0x1000)].to_vec();
    }

    e.call(0x005b_59f0, &args![script(0x1000)]);

    e.register_double(FN_00440DA0, |_, _| false.into_ret());
    e.mem.set_u32(tls + TLS_ACTIVATE_DEPTH, 6);
    start_log(e);
    if stage == 3 {
        return args![script(0x1000)].to_vec();
    }

    e.call(0x005b_59f0, &args![script(0x1000)]);

    e.mem.set_u32(tls + TLS_ACTIVATE_DEPTH, 5);
    start_log(e);
    if stage == 4 {
        return args![script(0x1000)].to_vec();
    }

    e.call(0x005b_59f0, &args![script(0x1000)]);

    e.set_global(PLAYER, 0x1000u32);
    start_log(e);
    if stage == 5 {
        return args![script(0x1000)].to_vec();
    }

    e.call(0x005b_59f0, &args![script(0x1000)]);

    e.set_global(PLAYER, 0x4444u32);
    if stage == 6 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_59f0, &args![script(0)]);
    parse_gives(e, false, &[]);
    args![script(0x1000)].to_vec()
}

fn prepare_is_dlc_installed_finds_the_package_ignoring_case(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    let list = dlc_installed_world(e, &[Some("nvdlc01"), None, Some("nvdlc03")]);
    dlc_doubles(e, list);
    let a = command(e, 0);
    e.mem.set_f64(a.result.addr(), 5.0);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_is_dlc_installed_is_zero_without_a_match_and_on_an_empty_list(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    query_engine(e);
    let list = dlc_installed_world(e, &[Some("nvdlc01"), Some("nvdlc02")]);
    dlc_doubles(e, list);
    let a = command(e, 0);
    e.mem.set_f64(a.result.addr(), 5.0);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_fa20, &args![a]);

    dlc_doubles(e, 0);
    e.mem.set_f64(a.result.addr(), 5.0);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_is_dlc_installed_fails_when_the_name_does_not_parse(e: &mut Engine) -> Vec<u32> {
    query_engine(e);
    dlc_doubles(e, 0);
    query_parse_gives(e, false, &[]);
    let a = command(e, 0);
    e.mem.set_f64(a.result.addr(), 5.0);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_toggle_map_markers_shows_the_markers_that_are_not_hidden(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let [_m1, m2] = map_marker_world(e);
    parse_gives(e, true, &[1, 1, 1]);
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_6d40, &args![script(0)]);

    e.mem.set_u8(m2 + 0x11, 1);
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_toggle_map_markers_hides_everything_and_echoes(e: &mut Engine, stage: u32) -> Vec<u32> {
    let [_m1, _m2] = map_marker_world(e);

    parse_gives(e, true, &[0, 1, 0]);
    let tls = e.tls();
    e.mem.set_u8(tls + TLS_ECHO, 1);
    accept(e, &[CONSOLE_PRINT]);
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_6d40, &args![script(0)]);

    parse_gives(e, true, &[1, 1, 1]);
    start_log(e);
    if stage == 1 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_6d40, &args![script(0)]);

    parse_gives(e, false, &[]);
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_lod_command_flips_a_set_flag_back_and_skips_missing_objects(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_d(e);
    lod_doubles(e, 0x7500);
    accept(e, &[CONSOLE_PRINT]);
    e.register_double(PARSE_PARAMETERS, |e, a| {
        e.mem.set_cstr(a[7], b"land");
        true.into_ret()
    });
    e.mem.set_u8(0x7200, 1);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_b030, &args![script(0)]);

    e.register_double(LOD_LAND_OBJECT, |_, _| 0u32.into_ret());
    args![script(0)].to_vec()
}

fn prepare_lod_command_rejects_an_unknown_kind_and_needs_a_terrain_manager(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_d(e);
    lod_doubles(e, 0x7500);
    accept(e, &[CONSOLE_PRINT]);
    e.register_double(PARSE_PARAMETERS, |e, a| {
        e.mem.set_cstr(a[7], b"sky");
        true.into_ret()
    });
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_b030, &args![script(0)]);

    let mut quiet = ScriptArgs {
        param_info: 0,
        ..script(0)
    };
    quiet.param_info = 0;
    start_log(e);
    if stage == 1 {
        return args![quiet].to_vec();
    }

    e.call(0x005b_b030, &args![quiet]);

    parse_gives(e, false, &[]);
    if stage == 2 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_b030, &args![script(0)]);

    engine_d(e);
    lod_doubles(e, 0);
    accept(e, &[CONSOLE_PRINT]);
    parse_gives(e, true, &[]);
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_viewer_strings_needs_a_reference_with_an_object(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine_d(e);
    accept(e, &[CONSOLE_PRINT]);
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_ade0, &args![script(0)]);
    let no_object = object_answering(e, &[(0x1d0, 0)]);
    args![script(no_object)].to_vec()
}

fn prepare_viewer_strings_prints_the_collected_strings_of_the_object(e: &mut Engine) -> Vec<u32> {
    engine_d(e);
    accept(e, &[CONSOLE_PRINT]);
    viewer_doubles(e, &[b"first", b"second"]);
    e.register_double(0x0a10_0001, |e, a| {
        e.mem.set_u32(0x0126_8388, a[1]);
        Ret::default()
    });
    let object = object_with(e, &[(0x0c, V_FALSE), (0x60, 0x0a10_0001)]);
    let reference = object_answering(e, &[(0x1d0, object)]);

    start_log(e);
    args![script(reference)].to_vec()
}

fn prepare_viewer_strings_uses_the_first_child_of_a_node_and_the_attached_object(
    e: &mut Engine,
) -> Vec<u32> {
    engine_d(e);
    accept(e, &[CONSOLE_PRINT]);
    viewer_doubles(e, &[b"only"]);
    e.register_double(0x0a10_0002, |e, a| {
        let n = e.mem.u32(0x0126_8390);
        e.mem.set_u32(0x0126_8390, n + 1);
        e.mem.set_u32(0x0126_8394 + 4 * n, a[0]);
        Ret::default()
    });
    let child = object_with(e, &[(0x0c, V_FALSE), (0x60, 0x0a10_0002)]);
    let node = object_with(e, &[(0x0c, V_TRUE), (0x60, 0x0a10_0002)]);
    let reference = object_answering(e, &[(0x1d0, node)]);

    e.register_double(NODE_CHILD_COUNT, |_, _| 2u32.into_ret());
    e.register_double(NODE_CHILD_AT, move |_, a| {
        (if a[1] == 0 { 0 } else { child }).into_ret()
    });

    e.register_double(NODE_GET_ATTACHED_OBJECT, |_, _| 0xb000u32.into_ret());
    e.register_double(FN_00653270, |_, _a| 0xb100u32.into_ret());
    let target = object_with(e, &[(0x60, 0x0a10_0002)]);
    e.register_double(FN_006FA820, move |_, _a| target.into_ret());
    start_log(e);
    args![script(reference)].to_vec()
}

fn prepare_viewer_strings_reports_a_node_without_children(e: &mut Engine) -> Vec<u32> {
    engine_d(e);
    accept(e, &[CONSOLE_PRINT]);
    viewer_doubles(e, &[]);
    e.register_double(NODE_CHILD_COUNT, |_, _| 0u32.into_ret());
    let node = object_with(e, &[(0x0c, V_TRUE)]);
    let reference = object_answering(e, &[(0x1d0, node)]);
    start_log(e);
    args![script(reference)].to_vec()
}

fn prepare_texture_use_map_writes_the_file_and_reports_the_size(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    output_engine(e);
    accept(
        e,
        &[
            TEXTURE_USE_MAP_CONSTRUCT,
            TEXTURE_USE_MAP_ADD_NODE,
            TEXTURE_USE_MAP_ADD_SCENE,
            TEXTURE_USE_MAP_DESTRUCT,
            BS_STRING_CONSTRUCT,
            BS_STRING_DESTRUCT,
            BS_STRING_APPEND,
        ],
    );
    e.register_double(BS_STRING_FORMAT, |e, a| {
        e.mem.set_u32(a[0], 0x5151);
        Ret::default()
    });
    put_str(e, DEFAULT_TEXTURE_USE_MAP, "TextureUseMap.txt");
    e.register_double(PARSE_PARAMETERS, |e, a| {
        e.mem.set_cstr(a[7], b"my.txt");
        true.into_ret()
    });
    let this_obj = object_with(e, &[(0x1d0, V_NINE)]);

    e.register_double(TEXTURE_USE_MAP_WRITE_TO_FILE, |_, _| true.into_ret());
    e.register_double(TEXTURE_USE_MAP_TOTAL_SIZE, |_, _| 0x50_0000u32.into_ret());
    start_log(e);
    if stage == 0 {
        return args![script(this_obj)].to_vec();
    }

    e.call(0x005b_6800, &args![script(this_obj)]);
    let _map = calls(e, TEXTURE_USE_MAP_CONSTRUCT)[0][0];

    let _path = calls(e, TEXTURE_USE_MAP_WRITE_TO_FILE)[0][1];

    let _text = calls(e, BS_STRING_CONSTRUCT)[0][0];

    e.register_double(TEXTURE_USE_MAP_WRITE_TO_FILE, |_, _| false.into_ret());
    for (size, _format, _shown) in [
        (0x2000u32, FORMAT_KB, 8),
        (0x401, FORMAT_KB, 1),
        (0x400, FORMAT_BYTES, 0x400),
        (0x10_0000, FORMAT_KB, 0x400),
        (0x10_0001, FORMAT_MB, 1),
    ] {
        e.register_double(TEXTURE_USE_MAP_TOTAL_SIZE, move |_, _| size.into_ret());
        start_log(e);
        e.call(0x005b_6800, &args![script(0)]);
        let _ = calls(e, TEXTURE_USE_MAP_CONSTRUCT)[0][0];

        let _ = calls(e, BS_STRING_CONSTRUCT)[0][0];

        let _ = calls(e, TEXTURE_USE_MAP_WRITE_TO_FILE)[0][1];
    }

    e.register_double(PARSE_PARAMETERS, |_, _| false.into_ret());
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_seen_data_drawing_in_an_interior_draws_once_and_rotates_by_the_north(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_b(e);
    let (_, _) = debug_world(e, [10.0, 20.0, 30.0]);
    let draws: Record = Record::default();
    let record = draws.clone();
    e.register_double(V_DRAW, move |e, a| {
        record.borrow_mut().push(vec![
            a[0],
            a[1],
            e.mem.u32(a[2]),
            e.mem.u32(a[2] + 4),
            e.mem.u32(a[2] + 8),
            a[3],
        ]);
        Ret::default()
    });
    let seen = object_with(e, &[(SEEN_DATA_DRAW_SLOT, V_DRAW)]);
    e.register_double(REFR_GET_PARENT_CELL, |_, _| 0x8000u32.into_ret());
    e.register_double(CELL_IS_INTERIOR, |_, _| true.into_ret());
    e.register_double(CELL_GET_SEEN_DATA, move |_, _a| seen.into_ret());
    e.register_double(CELL_GET_NORTH_ROTATION, |_, _| 0.5f32.into_ret());
    start_log(e);
    if stage == 0 {
        return args![].to_vec();
    }

    e.call(0x005b_78a0, &args![]);
    let node = calls(e, NI_NODE_CONSTRUCT)[0][0];

    assert_debug_node_shown(e, node);

    e.register_double(CELL_GET_NORTH_ROTATION, |_, _| 0.0f32.into_ret());
    start_log(e);
    if stage == 1 {
        return args![].to_vec();
    }

    e.call(0x005b_78a0, &args![]);

    e.register_double(CELL_GET_SEEN_DATA, |_, _| 0u32.into_ret());
    start_log(e);
    args![].to_vec()
}

fn prepare_seen_data_drawing_in_an_exterior_walks_the_grid(e: &mut Engine) -> Vec<u32> {
    engine_b(e);
    debug_world(e, [10.0, 20.0, 30.0]);
    let draws: Record = Record::default();
    let record = draws.clone();
    e.register_double(V_DRAW, move |e, a| {
        record.borrow_mut().push(vec![
            a[0],
            e.mem.u32(a[2]),
            e.mem.u32(a[2] + 4),
            e.mem.u32(a[2] + 8),
        ]);
        Ret::default()
    });

    let grid = e.mem.alloc(4);
    e.mem.set_u32(grid, 2);
    e.register_double(SETTING_INT_VALUE_ADDRESS, move |_, _a| grid.into_ret());

    let seen_a = object_with(e, &[(SEEN_DATA_DRAW_SLOT, V_DRAW)]);
    let seen_b = object_with(e, &[(SEEN_DATA_DRAW_SLOT, V_DRAW)]);
    let mut cells = vec![];
    for (seen, x, y) in [(seen_a, 3, 0xffff_fffeu32), (seen_b, 5, 7), (0, 0, 0)] {
        let cell = e.mem.alloc(16);
        e.mem.set_u32(cell, seen);
        e.mem.set_u32(cell + 4, x);
        e.mem.set_u32(cell + 8, y);
        cells.push(cell);
    }
    let slots = e.mem.alloc(16);
    e.mem.set_u32(slots, cells[0]);
    e.mem.set_u32(slots + 4, cells[1]);
    e.mem.set_u32(slots + 8, 0);
    e.mem.set_u32(slots + 12, cells[2]);
    e.register_double(TES_GET_GRID_CELL_SLOT, move |_, a| {
        (slots + 8 * a[1] + 4 * a[2]).into_ret()
    });
    e.register_double(REFR_GET_PARENT_CELL, |_, _| 0x8000u32.into_ret());
    e.register_double(CELL_IS_INTERIOR, |_, _| false.into_ret());
    e.register_double(CELL_GET_SEEN_DATA, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(CELL_GET_DATA_X, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(CELL_GET_DATA_Y, |e, a| e.mem.u32(a[0] + 8).into_ret());
    start_log(e);
    args![].to_vec()
}

fn prepare_scene_graph_command_without_a_reference_opens_the_world_window(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_d(e);
    scene_graph_doubles(e);
    e.mem.set_u32(SLOT_SPLATTER_SCENE, 0x1111);
    e.register_double(FN_00453470, |_, _| true.into_ret());
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_a8f0, &args![script(0)]);

    let nothing = object_answering(e, &[(0x1d0, 0)]);
    start_log(e);
    args![script(nothing)].to_vec()
}

fn prepare_scene_graph_command_without_optional_scenes_adds_only_the_interface(
    e: &mut Engine,
) -> Vec<u32> {
    engine_d(e);
    scene_graph_doubles(e);
    e.register_double(FN_00450B80, |_, _| 0u32.into_ret());
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_scene_graph_command_for_the_player_names_the_window_after_the_view(
    e: &mut Engine,
) -> Vec<u32> {
    engine_d(e);
    scene_graph_doubles(e);
    let player = object_answering(e, &[(0x1d0, 0x6000)]);
    e.set_global(PLAYER, player);
    e.register_double(REFR_GET_NAME_TEXT, |_, _| 0xaaaau32.into_ret());
    e.register_double(PLAYER_GET_PERSON_OBJECT, |_, a| (0x6100 + a[1]).into_ret());
    e.register_double(PLAYER_GET_INVENTORY_MENU_OBJECT, |_, _| {
        0x6200u32.into_ret()
    });
    for (third, _window_title, _other_title) in [
        (1u8, TITLE_PLAYER_THIRD_PERSON, TITLE_PLAYER_FIRST_PERSON),
        (0u8, TITLE_PLAYER_FIRST_PERSON, TITLE_PLAYER_THIRD_PERSON),
    ] {
        e.register_double(PLAYER_IS_THIRD_PERSON, move |_, _| third.into_ret());
        start_log(e);
        e.call(0x005b_a8f0, &args![script(player)]);
    }

    e.register_double(PLAYER_GET_INVENTORY_MENU_OBJECT, |_, _| 0u32.into_ret());
    start_log(e);
    args![script(player)].to_vec()
}

fn prepare_scene_graph_command_for_another_reference_is_titled_with_its_name(
    e: &mut Engine,
) -> Vec<u32> {
    engine_d(e);
    scene_graph_doubles(e);
    let player = object_answering(e, &[(0x1d0, 0x6000)]);
    e.set_global(PLAYER, player);
    let other = object_answering(e, &[(0x1d0, 0x6500)]);
    e.register_double(REFR_GET_NAME_TEXT, |_, a| (a[0] + 1).into_ret());
    start_log(e);
    args![script(other)].to_vec()
}

fn prepare_marker_command_builds_an_object_from_the_position_point_and_matrix(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_d(e);
    let _ = marker_doubles(e);

    parse_gives_floats(e, &[3.0, -2.0]);
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_b9e0, &args![script(0)]);
    let _ = e.mem.u32(0x0126_8600);

    let _ = |e: &Engine, at: u32, n: u32| -> Vec<f32> {
        (0..n).map(|i| e.mem.f32(at + 4 * i)).collect()
    };

    let _matrix: Vec<u32> = (0..9).map(|i| e.mem.u32(0x0126_8630 + 4 * i)).collect();

    for values in [[0.0f32, 4.0], [4.0, 0.0]] {
        parse_gives_floats(e, &values);
        start_log(e);
        e.call(0x005b_b9e0, &args![script(0)]);
    }

    parse_gives(e, false, &[]);
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_marker_command_keeps_positive_values_and_defaults_negative_ones(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_d(e);
    marker_doubles(e);

    parse_gives_floats(e, &[7.0, 6.0]);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_b9e0, &args![script(0)]);

    parse_gives_floats(e, &[-7.0, -6.0]);
    args![script(0)].to_vec()
}

fn prepare_add_item_rolls_a_leveled_list_at_the_references_level(e: &mut Engine) -> Vec<u32> {
    add_item_engine(e);
    let bound = object_with(e, &[(0xe4, V_TRUE)]);
    e.mem.set_u8(bound + 4, 0x34);

    let actor = object_with(e, &[(0x100, V_TRUE), (0x218, V_TRUE), (0x1e8, V_NINE)]);
    e.mem.set_u32(actor + 0x20, 0xba5e);
    e.set_global(PLAYER, 0x4444u32);
    parse_gives(e, true, &[bound, 0x0001_0003, 1]);
    start_log(e);
    args![script(actor)].to_vec()
}

fn prepare_add_item_adds_a_single_item_and_the_player_gets_no_equip_call(
    e: &mut Engine,
) -> Vec<u32> {
    add_item_engine(e);
    let item = object_with(e, &[(0xe4, V_TRUE)]);
    e.mem.set_u8(item + 4, 0x28);
    let player = object_with(e, &[(0x100, V_TRUE), (0x218, V_TRUE), (0x1e8, V_NINE)]);
    e.set_global(PLAYER, player);
    parse_gives(e, true, &[item, 4, 0]);
    start_log(e);
    args![script(player)].to_vec()
}

fn prepare_add_item_walks_a_form_list_and_reports_failure(e: &mut Engine, stage: u32) -> Vec<u32> {
    add_item_engine(e);
    let good = object_with(e, &[(0xe4, V_TRUE)]);
    let bad = object_with(e, &[(0xe4, V_FALSE)]);
    let list = object_with(e, &[(0xe4, V_FALSE)]);
    e.mem.set_u8(list + 4, 0x55);
    let nodes = list_of(e, &[bad, good]);
    e.register_double(FORM_LIST_ITEMS, move |_, _a| nodes.into_ret());
    let this_obj = object_with(e, &[(0x100, V_FALSE)]);
    parse_gives(e, true, &[list, 2, 0]);
    start_log(e);
    if stage == 0 {
        return args![script(this_obj)].to_vec();
    }

    e.call(0x005b_4be0, &args![script(this_obj)]);
    let _ = calls(e, TES_CONTAINER_CONSTRUCT)[0][0];

    let script_obj = object_with(e, &[(0x130, V_RECORD)]);
    e.mem.set_u8(bad + 4, 0x2a);
    parse_gives(e, true, &[bad, 1, 0]);
    start_log(e);
    let a = ScriptArgs {
        script_obj: Ptr::new(script_obj),
        ..script(this_obj)
    };
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005b_4be0, &args![a]);

    start_log(e);
    if stage == 2 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_4be0, &args![script(0)]);

    parse_gives(e, false, &[]);
    args![script(this_obj)].to_vec()
}

fn prepare_show_quest_stages_prints_one_line_per_stage_with_its_items(e: &mut Engine) -> Vec<u32> {
    stages_engine(e);
    query_set_echo(e, true);
    let stage_one = make_stage(e, 10, 1, &[(7, true), (8, false)]);
    let stage_two = make_stage(e, 20, 0, &[]);
    let quest = make_quest(e, &[stage_one, stage_two]);
    let a = command(e, 0);
    query_parse_gives(e, true, &[quest]);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_show_quest_stages_lists_items_only_when_the_item_list_has_a_second_node(
    e: &mut Engine,
) -> Vec<u32> {
    stages_engine(e);
    query_set_echo(e, true);

    let stage = make_stage(e, 5, 0, &[(7, true)]);
    let quest = make_quest(e, &[stage]);
    let a = command(e, 0);
    query_parse_gives(e, true, &[quest]);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_show_quest_stages_prints_nothing_without_the_echo_flag(
    e: &mut Engine,
    _stage: u32,
) -> Vec<u32> {
    stages_engine(e);
    query_set_echo(e, false);
    let stage = make_stage(e, 10, 1, &[]);
    let quest = make_quest(e, &[stage]);
    let a = command(e, 0);
    query_parse_gives(e, true, &[quest]);
    query_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_c730, &args![a]);

    query_parse_gives(e, false, &[]);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_show_quest_stages_stops_at_a_node_without_a_stage(
    e: &mut Engine,
    _stage: u32,
) -> Vec<u32> {
    stages_engine(e);
    query_set_echo(e, true);
    let stage = make_stage(e, 10, 1, &[]);

    let quest = make_quest(e, &[stage, 0]);
    let a = command(e, 0);
    query_parse_gives(e, true, &[quest]);
    query_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_c730, &args![a]);

    let empty = make_quest(e, &[]);
    query_parse_gives(e, true, &[empty]);
    query_start_log(e);
    args![a].to_vec()
}

fn prepare_remove_item_from_a_plain_reference_removes_the_form_as_is(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    remove_item_engine(e);
    let item = object_with(e, &[(0xe4, V_TRUE)]);
    let this_obj = object_with(e, &[(0x17c, V_RECORD)]);
    parse_gives(e, true, &[item, 3, 0]);
    start_log(e);
    if stage == 0 {
        return args![script(this_obj)].to_vec();
    }

    e.call(0x005b_4e90, &args![script(this_obj)]);

    start_log(e);
    if stage == 1 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_4e90, &args![script(0)]);
    parse_gives(e, true, &[0, 3, 0]);
    if stage == 2 {
        return args![script(this_obj)].to_vec();
    }

    e.call(0x005b_4e90, &args![script(this_obj)]);

    parse_gives(e, false, &[]);
    args![script(this_obj)].to_vec()
}

fn prepare_remove_item_from_the_player_caps_the_count_and_tells_the_player(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    remove_item_engine(e);
    let item = object_with(e, &[(0xe4, V_TRUE)]);
    e.mem.set_u8(item + 4, 0x18);
    e.mem.set_u8(item + 0x51, 1);
    e.mem.set_u8(item + 0x52, 1);
    let player = object_with(e, &[(0x17c, V_RECORD)]);
    e.mem.set_u8(player + 0x50, 1);
    e.mem.set_f64(player + 0x58, 2.0);
    e.set_global(PLAYER, player);
    parse_gives(e, true, &[item, 5, 0]);
    start_log(e);
    if stage == 0 {
        return args![script(player)].to_vec();
    }

    e.call(0x005b_4e90, &args![script(player)]);

    let _text = calls(e, BS_STRING_CONSTRUCT)[0][0];

    parse_gives(e, true, &[item, 1, 1]);
    e.mem.set_f64(player + 0x58, 5.0);
    start_log(e);
    if stage == 1 {
        return args![script(player)].to_vec();
    }

    e.call(0x005b_4e90, &args![script(player)]);

    parse_gives(e, true, &[item, 1, 0]);
    start_log(e);
    if stage == 2 {
        return args![script(player)].to_vec();
    }

    e.call(0x005b_4e90, &args![script(player)]);
    let _ = calls(e, BS_STRING_CONSTRUCT)[0][0];

    e.mem.set_u8(item + 4, 0x2a);
    start_log(e);
    args![script(player)].to_vec()
}

fn prepare_remove_item_skips_entries_the_actor_does_not_carry(e: &mut Engine) -> Vec<u32> {
    remove_item_engine(e);
    let item = object_with(e, &[(0xe4, V_TRUE)]);
    let other = object_with(e, &[(0x17c, V_RECORD)]);
    e.mem.set_u8(other + 0x50, 1);
    e.mem.set_f64(other + 0x58, 0.0);
    parse_gives(e, true, &[item, 3, 0]);
    start_log(e);
    args![script(other)].to_vec()
}

fn prepare_remove_item_from_another_actor_lets_a_wearer_drop_the_acquire_object(
    e: &mut Engine,
) -> Vec<u32> {
    remove_item_engine(e);
    let item = object_with(e, &[(0xe4, V_TRUE)]);
    e.mem.set_u8(item + 0x51, 1);
    e.set_global(PLAYER, 0x4444u32);
    let process = object_with(e, &[(0xc4, V_RECORD)]);
    e.register_double(MIDDLE_HIGH_PROCESS_SAVED_ACQUIRE, move |_, _| {
        process.into_ret()
    });
    let actor = object_with(e, &[(0x17c, V_FALSE), (0x1d0, V_NINE)]);
    e.mem.set_u8(actor + 0x50, 1);
    e.mem.set_f64(actor + 0x58, 10.0);
    parse_gives(e, true, &[item, 3, 0]);
    start_log(e);
    args![script(actor)].to_vec()
}

fn prepare_remove_item_resolves_leveled_entries_and_form_lists(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    remove_item_engine(e);
    let this_obj = object_with(e, &[(0x17c, V_RECORD)]);

    let leveled = object_with(e, &[(0xe4, V_FALSE)]);
    e.mem.set_u8(leveled + 4, 0x34);
    parse_gives(e, true, &[leveled, 2, 0]);
    start_log(e);
    if stage == 0 {
        return args![script(this_obj)].to_vec();
    }

    e.call(0x005b_4e90, &args![script(this_obj)]);

    let a = object_with(e, &[(0xe4, V_TRUE)]);
    let b = object_with(e, &[(0xe4, V_FALSE)]);
    let c = object_with(e, &[(0xe4, V_TRUE)]);
    let nodes = list_of(e, &[a, b, c]);
    e.register_double(FORM_LIST_ITEMS, move |_, _| nodes.into_ret());
    let list = object_with(e, &[(0xe4, V_FALSE)]);
    e.mem.set_u8(list + 4, 0x55);
    parse_gives(e, true, &[list, 1, 0]);
    start_log(e);
    args![script(this_obj)].to_vec()
}

fn prepare_test_local_map_builds_one_tile_and_the_marker_in_an_exterior(
    e: &mut Engine,
) -> Vec<u32> {
    engine_b(e);
    let _ = local_map_world(e, [5000.0, 9000.0, 50.0], 1);
    parse_gives(e, true, &[0]);
    e.register_double(WORLD_SPACE_GET_CELL_FROM_CELL_COORD, |_, _a| {
        0x3100u32.into_ret()
    });
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_test_local_map_colours_the_vertices_by_the_seen_value(e: &mut Engine) -> Vec<u32> {
    engine_b(e);
    let _ = local_map_world(e, [5000.0, 9000.0, 50.0], 1);
    parse_gives(e, true, &[1]);
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_test_local_map_in_an_interior_uses_the_adjusted_position(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_b(e);
    let records = local_map_world(e, [10000.0, 20000.0, 5.0], 1);
    e.register_double(REFR_GET_INTERIOR, |_, _| true.into_ret());
    accept(
        e,
        &[
            CELL_GET_INT_SEEN_SECTION,
            CELL_GET_INTERIOR_LOCAL_MAP_TEXTURE,
        ],
    );
    parse_gives(e, true, &[0]);
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_7b40, &args![script(0)]);

    let _ = calls(e, CELL_GET_INTERIOR_LOCAL_MAP_TEXTURE)[0][3];

    let moves = records.node_moves.borrow();

    drop(moves);

    e.register_double(REFR_GET_PARENT_CELL, |_, _| 0u32.into_ret());
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_test_local_map_covers_a_grid_of_tiles(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine_b(e);
    let records = local_map_world(e, [5000.0, 9000.0, 50.0], 2);
    parse_gives(e, true, &[0]);
    let cells = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let record = cells.clone();
    e.register_double(WORLD_SPACE_GET_CELL_FROM_CELL_COORD, move |_, a| {
        record.borrow_mut().push((a[1], a[2]));
        0x3100u32.into_ret()
    });
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_7b40, &args![script(0)]);

    let moves = records.tile_moves.borrow();
    let _xy: Vec<(f32, f32)> = moves
        .iter()
        .map(|m| (f32::from_bits(m[1]), f32::from_bits(m[2])))
        .collect();

    parse_gives(e, false, &[]);
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_mem_stats_names_its_files_after_the_argument_and_dumps_the_model_maps(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    output_engine(e);

    e.register_double(PARSE_PARAMETERS, |e, a| {
        e.mem.set_cstr(a[7], b"Run1");
        true.into_ret()
    });
    e.set_global(MODEL_LOADER, 0x6000u32);
    e.register_double(GET_MODEL_CACHE, |_, _| 0x7000u32.into_ret());
    start_log(e);
    if stage == 0 {
        return args![script(0)].to_vec();
    }

    e.call(0x005b_5e60, &args![script(0)]);
    let _formats: Vec<u32> = calls(e, SPRINTF_S).iter().map(|w| w[2]).collect();

    let _ = calls(e, STRCPY_S)[0][0];

    let _ = calls(e, MEM_STATS_FILE_CONSTRUCT)[0][0];

    let _ = calls(e, BS_FILE_CONSTRUCT)[0][0];

    e.register_double(PARSE_PARAMETERS, |_, _| false.into_ret());
    e.set_global(MODEL_LOADER, 0u32);
    start_log(e);
    args![script(0)].to_vec()
}

fn prepare_mem_stats_lists_the_textures_with_their_category(e: &mut Engine) -> Vec<u32> {
    output_engine(e);

    for (addr, text) in [
        (PATH_ARMOR, "\\armor\\"),
        (PATH_CREATURES, "\\creatures\\"),
        (PATH_CHARACTERS, "\\characters\\"),
        (PATH_PIPBOY, "\\pipboy3000\\"),
        (PATH_WEAPONS, "\\weapons\\"),
        (PATH_DECALS, "\\decals\\"),
        (PATH_PROJECTILES, "\\projectiles\\"),
        (PATH_FONTS, "\\fonts\\"),
        (PATH_INTERFACE, "\\interface\\"),
        (PATH_EFFECTS, "\\effects\\"),
        (PATH_GORE, "\\gore\\"),
        (PATH_SKY, "\\sky\\"),
        (PATH_LOD, "\\lod\\"),
        (PATH_WATER, "\\water\\"),
    ] {
        put_str(e, addr, text);
    }
    parse_gives(e, false, &[]);

    let vtable = e.mem.alloc(0x100);
    let owner_name = e.mem.alloc(8);
    let owner = e.mem.alloc(8);
    e.mem.set_u32(owner, owner_name);
    e.register_double(V_KIND + 8, move |_, _| owner.into_ret());
    e.register_double(V_KIND + 9, |_, _| 128u32.into_ret());
    e.register_double(V_KIND + 10, |_, _| 64u32.into_ret());
    e.register_double(V_KIND + 11, |_, a| a[0].into_ret());
    e.mem.set_u32(vtable + 0x08, V_KIND + 8);
    e.mem.set_u32(vtable + 0x94, V_KIND + 9);
    e.mem.set_u32(vtable + 0x98, V_KIND + 10);
    e.mem.set_u32(vtable + 0x9c, V_KIND + 11);
    let armor_name = e.mem.alloc(0x40);
    put_str(e, armor_name, "textures\\armor\\vault.dds");
    let empty = e.mem.alloc(8);
    let mut textures = vec![];
    for (is_source, name, kind) in [(1, armor_name, 3), (1, 0, 1), (0, empty, 1)] {
        let t = e.mem.alloc(0x60);
        e.mem.set_u32(t, vtable);
        e.mem.set_u32(t + 4, 3);
        e.mem.set_u32(t + 0x24, 0xd3d0 + textures.len() as u32);
        e.mem.set_u32(t + 0x30, is_source);
        e.mem.set_u32(t + 0x34, name);
        e.mem.set_u32(t + 0x38, kind);
        textures.push(t);
    }
    for i in 0..2 {
        e.mem.set_u32(textures[i] + 0x2c, textures[i + 1]);
    }
    let first = textures[0];
    e.register_double(FIRST_TEXTURE, move |_, _| first.into_ret());
    e.register_double(NEXT_TEXTURE, |e, a| e.mem.u32(a[0] + 0x2c).into_ret());
    e.register_double(GET_D3D_TEXTURE, |e, a| e.mem.u32(a[0] + 0x24).into_ret());
    e.register_double(NI_POINTER_ASSIGN, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        Ret::default()
    });
    e.register_double(NI_POINTER_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(TEXTURE_IS_SOURCE, |e, a| {
        (e.mem.u32(a[1] + 0x30) != 0).into_ret()
    });

    e.register_double(NAME_TEXT, |e, a| e.mem.u32(a[0] + 0x34).into_ret());
    e.register_double(FN_00413F40, |_, a| a[0].into_ret());
    e.register_double(FN_007D6BB0, |_, a| a[0].into_ret());
    e.register_double(D3D_FORMAT_ID, |_, a| (a[0] + 1).into_ret());
    e.register_double(GET_D3D_FORMAT_STRING, |_, a| (a[0] + 2).into_ret());
    e.register_double(TEXTURE_KIND, |e, a| e.mem.u32(a[0] + 0x38).into_ret());
    start_log(e);
    args![script(0)].to_vec()
}

#[test]
fn command_disable_radio() {
    Diff::new(entry!(0x005d_c580, command_queries::disable_radio(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_disable_radio_disables_the_pipboy_radio(e))
        .run()
        .assert_same();
}

#[test]
fn command_axis_vector() {
    Diff::new(entry!(0x005d_bf20, command_queries::axis_vector(Ptr, f32) -> Ptr))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_axis_vector_builds_a_vector_with_only_the_first_lane(e))
        .run()
        .assert_same();
}

#[test]
fn command_find_entry() {
    Diff::new(entry!(0x005e_02b0, command_queries::find_entry(Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_find_entry_returns_what_the_lookup_stores(e, 0),
            1 => prepare_find_entry_returns_what_the_lookup_stores(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_clear_player_flag() {
    Diff::new(entry!(0x005d_e9d0, command_queries::clear_player_flag(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_clear_player_flag_clears_the_players_byte_when_there_is_a_player(e, 0),
            1 => prepare_clear_player_flag_clears_the_players_byte_when_there_is_a_player(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_apply_object_action() {
    Diff::new(entry!(0x005d_ee30, command_queries::apply_object_action(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_apply_object_action_calls_the_action_with_the_parsed_object(e))
        .run()
        .assert_same();
}

#[test]
fn command_mark_global_object() {
    Diff::new(entry!(0x005d_e350, command_queries::mark_global_object(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_global_flag(e, 0),
            1 => prepare_global_flag(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_set_object_flag() {
    Diff::new(entry!(0x005d_ef90, command_queries::set_object_flag(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_set_object_flag_sets_bit_8_of_the_parsed_object(e, 0),
            1 => prepare_set_object_flag_sets_bit_8_of_the_parsed_object(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_reload_weather() {
    Diff::new(entry!(0x005b_7520, command_queries::reload_weather() -> bool))
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_reload_current_weather_reloads_the_weather_only(e, 0),
            1 => prepare_reload_current_weather_reloads_the_weather_only(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_is_no_human_gore_exe() {
    Diff::new(
        entry!(0x005d_fde0, command_queries::script_is_no_human_gore_exe(ScriptArgs) -> bool),
    )
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_is_no_human_gore_exe_is_always_zero(e, 0),
        1 => prepare_is_no_human_gore_exe_is_always_zero(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn command_store_first_flag() {
    Diff::new(entry!(0x005d_ee90, command_queries::store_first_flag(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_store_first_flag_stores_the_first_flag_bit(e, 0),
            1 => prepare_store_first_flag_stores_the_first_flag_bit(e, 1),
            2 => prepare_store_first_flag_stores_the_first_flag_bit(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_send_text_to_world() {
    Diff::new(entry!(0x005b_9300, command_queries::send_text_to_world(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_string_command_hands_its_string_to_the_tes(e, 0),
            1 => prepare_string_command_hands_its_string_to_the_tes(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_clear_command_code() {
    Diff::new(entry!(0x005d_da00, command_queries::clear_command_code(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_clear_command_code_clears_the_code(e, 0),
            1 => prepare_clear_command_code_clears_the_code(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_write_element_vector() {
    Diff::new(entry!(
        0x005d_f510,
        command_queries::write_element_vector(Ptr, i32, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_element_vector(e, 0))
    .run()
    .assert_same();
}

#[test]
fn command_set_float_setting() {
    Diff::new(entry!(0x005b_b870, command_queries::set_float_setting(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_float_setting_command_stores_the_value_in_the_global_object(e, 0),
            1 => prepare_float_setting_command_stores_the_value_in_the_global_object(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_update_object_mark() {
    Diff::new(entry!(0x005e_0160, command_queries::update_object_mark(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_update_object_mark_marks_the_object_when_the_flag_is_set(e, 0),
            1 => prepare_update_object_mark_marks_the_object_when_the_flag_is_set(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_toggle_actor_processing() {
    Diff::new(entry!(0x005b_be10, command_queries::toggle_actor_processing(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_actor_ai_flag_commands_work_on_actors_only(e, 0),
            1 => prepare_actor_ai_flag_commands_work_on_actors_only(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_toggle_depth_bias_function() {
    Diff::new(
        entry!(0x005d_c530, command_queries::script_toggle_depth_bias_function(ScriptArgs) -> bool),
    )
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_toggle_depth_bias_flips_the_flag_and_prints_it(e, 0),
        1 => prepare_toggle_depth_bias_flips_the_flag_and_prints_it(e, 1),
        2 => prepare_toggle_depth_bias_flips_the_flag_and_prints_it(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn command_query_actor_processing() {
    Diff::new(entry!(0x005b_bec0, command_queries::query_actor_processing(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_actor_ai_flag_commands_work_on_actors_only(e, 2),
            1 => prepare_actor_ai_flag_commands_work_on_actors_only(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_store_interpolation() {
    Diff::new(entry!(
        0x005d_be60,
        command_queries::store_interpolation(Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_interpolation_output(e))
    .run()
    .assert_same();
}

#[test]
fn command_read_element_vector() {
    Diff::new(entry!(
        0x005d_f560,
        command_queries::read_element_vector(Ptr, i32, Ptr, Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_element_vector(e, 1))
    .run()
    .assert_same();
}

#[test]
fn command_script_force_terminal_back_function() {
    Diff::new(entry!(0x005d_c4e0, command_queries::script_force_terminal_back_function(ScriptArgs) -> bool))


       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_force_terminal_back_shows_the_previous_terminal_only_with_a_menu(e, 0),
1=>prepare_force_terminal_back_shows_the_previous_terminal_only_with_a_menu(e, 1),
2=>prepare_force_terminal_back_shows_the_previous_terminal_only_with_a_menu(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn command_blend_vectors() {
    Diff::new(entry!(
        0x005d_bec0,
        command_queries::blend_vectors(Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_blend_vectors_interpolates_the_two_vectors_with_the_weight_at_0x40(e, 0),
        1 => prepare_blend_vectors_interpolates_the_two_vectors_with_the_weight_at_0x40(e, 1),
        2 => prepare_blend_vectors_interpolates_the_two_vectors_with_the_weight_at_0x40(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn command_set_image_space_value() {
    Diff::new(entry!(0x005b_9ef0, command_queries::set_image_space_value(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_image_space_value_command_stores_the_value_in_element_twelve(e, 0),
            1 => prepare_image_space_value_command_stores_the_value_in_element_twelve(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_refresh_singletons() {
    Diff::new(entry!(0x005b_6c50, command_queries::refresh_singletons() -> bool))
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_two_singletons_get_their_plus_4_member_handed_back(e))
        .run()
        .assert_same();
}

#[test]
fn command_set_command_code() {
    Diff::new(entry!(0x005d_d960, command_queries::set_command_code(ScriptArgs) -> u8))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_set_command_code_sets_the_code_and_stores_the_answer(e, 0),
            1 => prepare_set_command_code_sets_the_code_and_stores_the_answer(e, 1),
            2 => prepare_set_command_code_sets_the_code_and_stores_the_answer(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_test_flag_pair() {
    Diff::new(entry!(0x005d_eef0, command_queries::test_flag_pair(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_test_flag_pair_is_set_by_bit_2_or_bit_4(e))
        .run()
        .assert_same();
}

#[test]
fn command_script_reload_current_climate() {
    Diff::new(entry!(0x005b_7490, command_queries::script_reload_current_climate() -> bool))
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_reload_current_climate_reloads_the_climate_from_its_file(e, 0),
            1 => prepare_reload_current_climate_reloads_the_climate_from_its_file(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_query_base_form() {
    Diff::new(entry!(0x005b_5760, command_queries::query_base_form(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_form_parameter_commands_default_to_the_players_base_form(e, 0),
            1 => prepare_form_parameter_commands_default_to_the_players_base_form(e, 1),
            2 => prepare_form_parameter_commands_default_to_the_players_base_form(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_set_interface_floats() {
    Diff::new(entry!(0x005b_b770, command_queries::set_interface_floats(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_interface_float_command_hands_three_values_to_the_object(e, 0),
            1 => prepare_interface_float_command_hands_three_values_to_the_object(e, 1),
            2 => prepare_interface_float_command_hands_three_values_to_the_object(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_guarded_step() {
    Diff::new(entry!(0x005e_0200, command_queries::guarded_step(Ptr, u32) -> bool))
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_guarded_step_runs_the_step_inside_the_guard(e),
            1 => prepare_guarded_step_leaves_the_guard_when_the_step_fails(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_query_player_mode() {
    Diff::new(entry!(0x005b_c260, command_queries::query_player_mode(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_mode_command_asks_the_player_for_the_modes_that_use_it(e),
            1 => prepare_mode_on_4(e),
            2 => prepare_mode_on_1(e),
            3 => prepare_mode_on_2(e),
            4 => prepare_mode_on_3(e),
            5 => prepare_mode_on_5(e),
            6 => prepare_mode_on_0(e),
            7 => prepare_mode_on_negative_3(e),
            8 => prepare_mode_on_6(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_toggle_detection_stats() {
    Diff::new(
        entry!(0x005b_98a0, command_queries::script_toggle_detection_stats(ScriptArgs) -> bool),
    )
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_detection_stats_toggle_stores_its_argument(e, 0),
        1 => prepare_detection_stats_toggle_stores_its_argument(e, 1),
        2 => prepare_detection_stats_toggle_stores_its_argument(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn command_mark_matching_references() {
    Diff::new(entry!(0x005d_df90, command_queries::mark_matching_references(ScriptArgs) -> bool))
        .translation_calls_plainly(&[0x005d_e0f0])
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_mark_matching_references_flags_the_matching_references(e),
            1 => prepare_mark_matching_references_without_this_obj_does_nothing(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_set_last_ext_door_activated() {
    Diff::new(entry!(0x005d_e2d0, command_queries::script_set_last_ext_door_activated(ScriptArgs) -> bool))


       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_set_last_ext_door_activated_stores_the_reference_and_the_world_space(e),
1=>prepare_set_last_ext_door_activated_without_a_world_space_or_reference(e, 0),
2=>prepare_set_last_ext_door_activated_without_a_world_space_or_reference(e, 1),
3=>prepare_set_last_ext_door_activated_without_a_world_space_or_reference(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn command_append_base_form() {
    Diff::new(entry!(0x005b_57e0, command_queries::append_base_form(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_form_parameter_commands_default_to_the_players_base_form(e, 3),
            1 => prepare_form_parameter_commands_default_to_the_players_base_form(e, 4),
            2 => prepare_form_parameter_commands_default_to_the_players_base_form(e, 5),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_modify_face_gen() {
    Diff::new(entry!(0x005d_c9a0, command_queries::script_modify_face_gen(ScriptArgs) -> bool))
        .translation_calls_plainly(&[0x005d_d4a0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
        ])])
        .max_calls(4096)
        .setup(|e, c: &Case| {
            match c.word(0){0=>prepare_modify_face_gen_fails_when_the_parameters_do_not_parse(e),
1=>prepare_modify_face_gen_without_a_keyword_prints_expression(e),
2=>prepare_modify_face_gen_needs_a_target_object(e, 0),
3=>prepare_modify_face_gen_needs_a_target_object(e, 1),
4=>prepare_modify_face_gen_sets_one_expression(e),
5=>prepare_modify_face_gen_replaces_one_phoneme_and_keeps_the_others(e),
6=>prepare_modify_face_gen_ignores_an_out_of_range_index(e),
7=>prepare_modify_face_gen_replaces_one_modifier_after_clearing_the_mode_byte(e),
8=>prepare_modify_face_gen_coord_minus_one_attaches_the_object_and_clears_the_bytes(e),
9=>prepare_modify_face_gen_coord_one_sets_the_bytes_and_stores_the_value(e, 0),
10=>prepare_modify_face_gen_coord_one_sets_the_bytes_and_stores_the_value(e, 1),
11=>prepare_modify_face_gen_coord_zero_rebuilds_the_head(e),
12=>prepare_modify_face_gen_coord_zero_skips_the_palette_without_a_node_and_needs_the_flag(e, 0),
13=>prepare_modify_face_gen_coord_zero_skips_the_palette_without_a_node_and_needs_the_flag(e, 1),
14=>prepare_modify_face_gen_reset_asks_the_target_and_sets_the_mode_byte(e),
15=>prepare_modify_face_gen_ignores_unknown_keywords(e),
_=>unreachable!(),
}
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_is_action_ref_function() {
    Diff::new(
        entry!(0x005b_5950, command_queries::script_is_action_ref_function(ScriptArgs) -> bool),
    )
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_is_action_ref_compares_with_the_action_reference_and_echoes(e, 0),
        1 => prepare_is_action_ref_compares_with_the_action_reference_and_echoes(e, 1),
        2 => prepare_is_action_ref_compares_with_the_action_reference_and_echoes(e, 2),
        3 => prepare_is_action_ref_compares_with_the_action_reference_and_echoes(e, 3),
        4 => prepare_is_action_ref_compares_with_the_action_reference_and_echoes(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn command_show_world_graph() {
    Diff::new(entry!(0x005b_ac90, command_queries::show_world_graph(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_world_scene_graph_command_fills_the_window_from_the_reference(e, 0),
            1 => prepare_world_scene_graph_command_fills_the_window_from_the_reference(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_set_vel_function() {
    Diff::new(entry!(0x005b_a5d0, command_queries::script_set_vel_function(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_set_vel_puts_the_value_on_the_named_axis(e, 0),
            1 => prepare_set_vel_puts_the_value_on_the_named_axis(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_test_code() {
    Diff::new(entry!(0x005b_9070, command_queries::script_test_code(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_test_code_prints_the_loaded_area_in_megabytes(e, 0),
            1 => prepare_test_code_prints_the_loaded_area_in_megabytes(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_actor_record_id() {
    Diff::new(entry!(0x005d_eaa0, command_queries::actor_record_id(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_actor_record_id_puts_the_form_id_of_the_actors_record_in_the_result(e),
            1 => prepare_actor_record_id_leaves_zero_without_an_actor_record_or_form(e, 0),
            2 => prepare_actor_record_id_leaves_zero_without_an_actor_record_or_form(e, 1),
            3 => prepare_actor_record_id_leaves_zero_without_an_actor_record_or_form(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_clear_interface_object() {
    Diff::new(entry!(0x005b_b6c0, command_queries::clear_interface_object(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_interface_object_commands_need_a_reference_with_an_object(e, 6),
            1 => prepare_interface_object_commands_need_a_reference_with_an_object(e, 7),
            2 => prepare_interface_object_commands_need_a_reference_with_an_object(e, 8),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_set_timed_object() {
    Diff::new(entry!(0x005b_b570, command_queries::set_timed_object(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_interface_object_commands_need_a_reference_with_an_object(e, 0),
            1 => prepare_interface_object_commands_need_a_reference_with_an_object(e, 1),
            2 => prepare_interface_object_commands_need_a_reference_with_an_object(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_set_interface_object() {
    Diff::new(entry!(0x005b_b610, command_queries::set_interface_object(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_interface_object_commands_need_a_reference_with_an_object(e, 3),
            1 => prepare_interface_object_commands_need_a_reference_with_an_object(e, 4),
            2 => prepare_interface_object_commands_need_a_reference_with_an_object(e, 5),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_tangent_or_inverse() {
    Diff::new(entry!(0x005d_c290, command_queries::tangent_or_inverse(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_tangent_or_inverse_does_not_clamp(e, 0),
            1 => prepare_tangent_or_inverse_does_not_clamp(e, 1),
            2 => prepare_tangent_or_inverse_does_not_clamp(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_is_code_redeemed_function() {
    Diff::new(
        entry!(0x005d_d870, command_queries::script_is_code_redeemed_function(ScriptArgs) -> u8),
    )
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_is_code_redeemed_prints_yes_and_stores_one(e),
        1 => prepare_is_code_redeemed_prints_no_and_stores_zero(e),
        2 => prepare_is_code_redeemed_returns_the_answer_byte_itself(e),
        3 => prepare_is_code_redeemed_does_nothing_when_the_parameters_do_not_parse(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn command_sine_or_inverse() {
    Diff::new(entry!(0x005d_c0f0, command_queries::sine_or_inverse(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_sine_or_inverse_converts_between_degrees_and_the_function_values(e, 0),
            1 => prepare_sine_or_inverse_converts_between_degrees_and_the_function_values(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_cosine_or_inverse() {
    Diff::new(entry!(0x005d_c1b0, command_queries::cosine_or_inverse(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_cosine_or_inverse_converts_between_degrees_and_the_function_values(e, 0),
            1 => prepare_cosine_or_inverse_converts_between_degrees_and_the_function_values(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_output_archive_profile() {
    Diff::new(
        entry!(0x005b_6b50, command_queries::script_output_archive_profile(ScriptArgs) -> bool),
    )
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_archive_profile_appends_the_extension_and_reports_it_is_disabled(e, 0),
        1 => prepare_archive_profile_appends_the_extension_and_reports_it_is_disabled(e, 1),
        2 => prepare_archive_profile_appends_the_extension_and_reports_it_is_disabled(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn command_set_weather() {
    Diff::new(entry!(0x005b_7590, command_queries::set_weather(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_set_weather_stores_the_weather_in_the_override_or_default_slot(e, 0),
            1 => prepare_set_weather_stores_the_weather_in_the_override_or_default_slot(e, 1),
            2 => prepare_set_weather_stores_the_weather_in_the_override_or_default_slot(e, 2),
            3 => prepare_set_weather_stores_the_weather_in_the_override_or_default_slot(e, 3),
            4 => prepare_set_weather_stores_the_weather_in_the_override_or_default_slot(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_logarithm() {
    Diff::new(entry!(0x005d_c3b0, command_queries::logarithm(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_logarithm_divides_the_logarithms_of_the_value_and_the_base(e, 0),
            1 => prepare_logarithm_divides_the_logarithms_of_the_value_and_the_base(e, 1),
            2 => prepare_logarithm_divides_the_logarithms_of_the_value_and_the_base(e, 2),
            3 => prepare_logarithm_starts_with_value_0_and_base_e(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_reload_ini_files() {
    Diff::new(entry!(0x005b_72f0, command_queries::reload_ini_files() -> bool))
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_ini_refresh_loads_each_ini_file_that_has_a_name(e, 0),
            1 => prepare_ini_refresh_loads_each_ini_file_that_has_a_name(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_visit_matching_references() {
    Diff::new(entry!(0x005d_e110, command_queries::visit_matching_references(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| {
            prepare_visit_matching_references_calls_slot_320_on_the_matching_references(e)
        })
        .run()
        .assert_same();
}

#[test]
fn command_dump_memory() {
    Diff::new(entry!(0x005b_6a30, command_queries::dump_memory(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_other_memory_dump_command_configures_the_output_with_flag_one(e, 0),
            1 => prepare_the_other_memory_dump_command_configures_the_output_with_flag_one(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_toggle_collision_function() {
    Diff::new(
        entry!(0x005b_9640, command_queries::script_toggle_collision_function(ScriptArgs) -> bool),
    )
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_collision_toggle_inverts_the_flag_of_a_reference_or_asks_the_tes(e, 0),
        1 => prepare_collision_toggle_inverts_the_flag_of_a_reference_or_asks_the_tes(e, 1),
        2 => prepare_collision_toggle_inverts_the_flag_of_a_reference_or_asks_the_tes(e, 2),
        3 => prepare_collision_toggle_inverts_the_flag_of_a_reference_or_asks_the_tes(e, 3),
        4 => prepare_collision_toggle_inverts_the_flag_of_a_reference_or_asks_the_tes(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn command_quarter_count() {
    Diff::new(entry!(0x005d_ec30, command_queries::quarter_count(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_quarter_count_leaves_the_result_without_a_matching_entry(e, 0),
            1 => prepare_quarter_count_leaves_the_result_without_a_matching_entry(e, 1),
            2 => prepare_quarter_count_fails_without_a_form(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x005d_ec30, command_queries::quarter_count(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(&[100, 16_777_217, i32::MAX as u32, 0xffff_ff9c]),
            Input::Of(&[24, 25, 26, 49, 50, 74, 75, 99, 100, 101, 16_777_216]),
        ])
        .setup(|e, c| {
            query_engine(e);
            let (form, _) = quarter_world(
                e,
                0x55,
                c.word(0) as i32,
                &[(1, 90), (0x55, c.word(1) as i32)],
            );
            let a = command(e, 0);
            query_parse_gives(e, true, &[form]);
            args![a].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_get_dlc_count_function() {
    Diff::new(
        entry!(0x005d_f930, command_queries::script_get_dlc_count_function(ScriptArgs) -> bool),
    )
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[3, 0x8000_0001, u32::MAX]),
    ])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_get_dlc_count_prints_the_number_of_packages(e, c.word(1)),
        1 => prepare_get_dlc_count_is_zero_without_a_list_and_fails_when_the_parse_fails(e, 0),
        2 => prepare_get_dlc_count_is_zero_without_a_list_and_fails_when_the_parse_fails(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn command_set_mod_slot() {
    Diff::new(entry!(0x005d_dae0, command_queries::set_mod_slot(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, u32::MAX]), Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c| {
            query_engine(e);
            let this_obj = weapon_mod_doubles(e, c.word(1) != 0);
            let a = command(e, this_obj);
            query_parse_gives(e, true, &[7, c.word(0)]);
            args![a].to_vec()
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x005d_dae0, command_queries::set_mod_slot(ScriptArgs) -> bool))
        .setup(|e, _| prepare_set_mod_slot_ignores_other_slots_and_non_actors(e))
        .run()
        .assert_same();
}

#[test]
fn command_select_debug_text() {
    Diff::new(entry!(0x005b_a7c0, command_queries::select_debug_text(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_debug_text_command_lists_or_selects_a_name(e, 0),
            1 => prepare_debug_text_command_lists_or_selects_a_name(e, 1),
            2 => prepare_debug_text_command_lists_or_selects_a_name(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_toggle_ai() {
    Diff::new(entry!(0x005b_bf70, command_queries::script_toggle_ai(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_toggle_ai_works_on_an_actor_or_on_all_ai(e, 0),
            1 => prepare_toggle_ai_works_on_an_actor_or_on_all_ai(e, 1),
            2 => prepare_toggle_ai_works_on_an_actor_or_on_all_ai(e, 2),
            3 => prepare_toggle_ai_works_on_an_actor_or_on_all_ai(e, 3),
            4 => prepare_toggle_ai_works_on_an_actor_or_on_all_ai(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_add_item_to_leveled_list_function() {
    Diff::new(entry!(0x005d_e700, command_queries::script_add_item_to_leveled_list_function(ScriptArgs) -> bool))

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_add_item_to_leveled_list_builds_the_extra_data_with_the_percentage(e),
1=>prepare_add_item_to_leveled_list_defaults_to_one_hundred_percent(e),
2=>prepare_add_item_to_leveled_list_needs_the_list_item_and_second_number(e),
3=>prepare_add_item_to_leveled_list_passes_a_null_extra_when_the_allocation_fails(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn command_script_set_minimal_use_function() {
    Diff::new(
        entry!(0x005d_c5e0, command_queries::script_set_minimal_use_function(ScriptArgs) -> bool),
    )
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_set_minimal_use_sets_the_door_state_and_updates_quest_targets(e))
    .run()
    .assert_same();
}

#[test]
fn command_set_quarter_level() {
    Diff::new(entry!(0x005d_ed40, command_queries::set_quarter_level(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_set_quarter_level_stores_the_level_and_the_scaled_value(e),
            1 => prepare_set_quarter_level_ignores_a_level_out_of_range(e, 0),
            2 => prepare_set_quarter_level_ignores_a_level_out_of_range(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_persistent_ref_count_function() {
    Diff::new(entry!(0x005d_fe90, command_queries::script_persistent_ref_count_function(ScriptArgs) -> bool))

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_persistent_ref_count_counts_the_persistent_values(e),
1=>prepare_persistent_ref_count_prints_the_count_and_needs_the_table(e, 0),
2=>prepare_persistent_ref_count_prints_the_count_and_needs_the_table(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn command_script_set_global_radial_blur() {
    Diff::new(
        entry!(0x005b_bc50, command_queries::script_set_global_radial_blur(ScriptArgs) -> bool),
    )
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_radial_blur_replaces_the_running_instance(e),
        1 => prepare_radial_blur_with_bad_arguments_prints_the_usage_and_fails(e, 0),
        2 => prepare_radial_blur_with_bad_arguments_prints_the_usage_and_fails(e, 1),
        3 => prepare_radial_blur_with_bad_arguments_prints_the_usage_and_fails(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn command_script_set_target_refraction_fire() {
    Diff::new(
        entry!(0x005b_9b40, command_queries::script_set_target_refraction_fire(ScriptArgs) -> bool),
    )
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_target_refraction_fire_passes_the_period(e, 0),
        1 => prepare_set_target_refraction_fire_passes_the_period(e, 1),
        2 => prepare_set_target_refraction_fire_passes_the_period(e, 2),
        3 => prepare_set_target_refraction_fire_passes_the_period(e, 3),
        4 => prepare_set_target_refraction_fire_passes_the_period(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn command_toggle_debug_marker() {
    Diff::new(entry!(0x005b_b8c0, command_queries::toggle_debug_marker(ScriptArgs) -> bool))
        .translation_calls_plainly(&[0x005b_b9b0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_debug_marker_command_flips_or_sets_its_byte(e, 0),
            1 => prepare_debug_marker_command_flips_or_sets_its_byte(e, 1),
            2 => prepare_debug_marker_command_flips_or_sets_its_byte(e, 2),
            3 => prepare_debug_marker_command_flips_or_sets_its_byte(e, 3),
            4 => prepare_debug_marker_command_flips_or_sets_its_byte(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_show_activator_menu() {
    Diff::new(entry!(0x005d_eb10, command_queries::show_activator_menu(ScriptArgs) -> bool))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_show_activator_menu_uses_the_talking_activator_of_the_base_form(e, 0),
            1 => prepare_show_activator_menu_uses_the_talking_activator_of_the_base_form(e, 1),
            2 => prepare_show_activator_menu_uses_an_actor_candidate_itself(e),
            3 => {
                prepare_show_activator_menu_follows_the_base_form_of_a_candidate_with_the_flag_byte(
                    e, 0,
                )
            }
            4 => {
                prepare_show_activator_menu_follows_the_base_form_of_a_candidate_with_the_flag_byte(
                    e, 1,
                )
            }
            5 => prepare_show_activator_menu_does_nothing_without_this_obj(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_set_lod_object_distance_function() {
    Diff::new(entry!(0x005b_b390, command_queries::script_set_lod_object_distance_function(ScriptArgs) -> bool))


       .inputs(&[Input::Of(&[0,1,2,3,4])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_set_lod_object_distance_sets_the_settings_and_updates_the_terrain(e, 0),
1=>prepare_set_lod_object_distance_sets_the_settings_and_updates_the_terrain(e, 1),
2=>prepare_set_lod_object_distance_without_parsing_or_a_terrain_manager(e, 0),
3=>prepare_set_lod_object_distance_without_parsing_or_a_terrain_manager(e, 1),
4=>prepare_set_lod_object_distance_without_parsing_or_a_terrain_manager(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn command_script_is_image_space_active_function() {
    Diff::new(entry!(0x005d_e4a0, command_queries::script_is_image_space_active_function(ScriptArgs) -> bool))

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_is_image_space_active_finds_the_world_space(e),
1=>prepare_is_image_space_active_reports_inactive_when_nothing_matches(e),
2=>prepare_is_image_space_active_with_an_empty_list_or_bad_parameters(e, 0),
3=>prepare_is_image_space_active_with_an_empty_list_or_bad_parameters(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn command_script_set_target_refraction() {
    Diff::new(
        entry!(0x005b_9950, command_queries::script_set_target_refraction(ScriptArgs) -> bool),
    )
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_target_refraction_applies_the_limited_power(e, 0),
        1 => prepare_set_target_refraction_applies_the_limited_power(e, 1),
        2 => prepare_set_target_refraction_applies_the_limited_power(e, 2),
        3 => prepare_set_target_refraction_applies_the_limited_power(e, 3),
        4 => prepare_set_target_refraction_applies_the_limited_power(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn command_transfer_items() {
    Diff::new(entry!(0x005b_53d0, command_queries::transfer_items(ScriptArgs) -> bool))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_transfer_gives_the_target_the_base_form_and_the_worn_entry(e, 0),
            1 => prepare_transfer_gives_the_target_the_base_form_and_the_worn_entry(e, 1),
            2 => prepare_transfer_gives_the_target_the_base_form_and_the_worn_entry(e, 2),
            3 => prepare_transfer_gives_the_target_the_base_form_and_the_worn_entry(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_set_target_falloff() {
    Diff::new(entry!(0x005b_9c90, command_queries::script_set_target_falloff(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_set_target_falloff_converts_the_given_channels(e, 0),
            1 => prepare_set_target_falloff_converts_the_given_channels(e, 1),
            2 => prepare_set_target_falloff_converts_the_given_channels(e, 2),
            3 => prepare_set_target_falloff_converts_the_given_channels(e, 3),
            4 => prepare_set_target_falloff_converts_the_given_channels(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_activate_function() {
    Diff::new(entry!(0x005b_59f0, command_queries::script_activate_function(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_activate_runs_with_the_action_flags_and_guards_against_nesting(e, 0),
            1 => prepare_activate_runs_with_the_action_flags_and_guards_against_nesting(e, 1),
            2 => prepare_activate_runs_with_the_action_flags_and_guards_against_nesting(e, 2),
            3 => prepare_activate_runs_with_the_action_flags_and_guards_against_nesting(e, 3),
            4 => prepare_activate_runs_with_the_action_flags_and_guards_against_nesting(e, 4),
            5 => prepare_activate_runs_with_the_action_flags_and_guards_against_nesting(e, 5),
            6 => prepare_activate_runs_with_the_action_flags_and_guards_against_nesting(e, 6),
            7 => prepare_activate_runs_with_the_action_flags_and_guards_against_nesting(e, 7),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_is_dlc_installed_function() {
    Diff::new(
        entry!(0x005d_fa20, command_queries::script_is_dlc_installed_function(ScriptArgs) -> bool),
    )
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_is_dlc_installed_finds_the_package_ignoring_case(e),
        1 => prepare_is_dlc_installed_is_zero_without_a_match_and_on_an_empty_list(e, 0),
        2 => prepare_is_dlc_installed_is_zero_without_a_match_and_on_an_empty_list(e, 1),
        3 => prepare_is_dlc_installed_fails_when_the_name_does_not_parse(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn command_script_toggle_map_markers_function() {
    Diff::new(entry!(0x005b_6d40, command_queries::script_toggle_map_markers_function(ScriptArgs) -> bool))


       .inputs(&[Input::Of(&[0,1,2,3,4])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_toggle_map_markers_shows_the_markers_that_are_not_hidden(e, 0),
1=>prepare_toggle_map_markers_shows_the_markers_that_are_not_hidden(e, 1),
2=>prepare_toggle_map_markers_hides_everything_and_echoes(e, 0),
3=>prepare_toggle_map_markers_hides_everything_and_echoes(e, 1),
4=>prepare_toggle_map_markers_hides_everything_and_echoes(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn command_script_toggle_lod_land_function() {
    Diff::new(
        entry!(0x005b_b030, command_queries::script_toggle_lod_land_function(ScriptArgs) -> bool),
    )
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_lod_command_flips_a_set_flag_back_and_skips_missing_objects(e, 0),
        1 => prepare_lod_command_flips_a_set_flag_back_and_skips_missing_objects(e, 1),
        2 => prepare_lod_command_rejects_an_unknown_kind_and_needs_a_terrain_manager(e, 0),
        3 => prepare_lod_command_rejects_an_unknown_kind_and_needs_a_terrain_manager(e, 1),
        4 => prepare_lod_command_rejects_an_unknown_kind_and_needs_a_terrain_manager(e, 2),
        5 => prepare_lod_command_rejects_an_unknown_kind_and_needs_a_terrain_manager(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn command_script_show_viewer_strings_function() {
    Diff::new(entry!(0x005b_ade0, command_queries::script_show_viewer_strings_function(ScriptArgs) -> bool))


       .inputs(&[Input::Of(&[0,1,2,3,4])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_viewer_strings_needs_a_reference_with_an_object(e, 0),
1=>prepare_viewer_strings_needs_a_reference_with_an_object(e, 1),
2=>prepare_viewer_strings_prints_the_collected_strings_of_the_object(e),
3=>prepare_viewer_strings_uses_the_first_child_of_a_node_and_the_attached_object(e),
4=>prepare_viewer_strings_reports_a_node_without_children(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn command_script_output_texture_use_map() {
    Diff::new(
        entry!(0x005b_6800, command_queries::script_output_texture_use_map(ScriptArgs) -> bool),
    )
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_texture_use_map_writes_the_file_and_reports_the_size(e, 0),
        1 => prepare_texture_use_map_writes_the_file_and_reports_the_size(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn command_toggle_seen_data() {
    Diff::new(entry!(0x005b_78a0, command_queries::toggle_seen_data() -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_seen_data_drawing_in_an_interior_draws_once_and_rotates_by_the_north(e, 0),
            1 => prepare_seen_data_drawing_in_an_interior_draws_once_and_rotates_by_the_north(e, 1),
            2 => prepare_seen_data_drawing_in_an_interior_draws_once_and_rotates_by_the_north(e, 2),
            3 => prepare_seen_data_drawing_in_an_exterior_walks_the_grid(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_show_reference_graph() {
    Diff::new(entry!(0x005b_a8f0, command_queries::show_reference_graph(ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_scene_graph_command_without_a_reference_opens_the_world_window(e, 0),
            1 => prepare_scene_graph_command_without_a_reference_opens_the_world_window(e, 1),
            2 => prepare_scene_graph_command_without_optional_scenes_adds_only_the_interface(e),
            3 => prepare_scene_graph_command_for_the_player_names_the_window_after_the_view(e),
            4 => prepare_scene_graph_command_for_another_reference_is_titled_with_its_name(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_create_marker() {
    Diff::new(entry!(0x005b_b9e0, command_queries::create_marker(ScriptArgs) -> bool))
        .translation_calls_plainly(&[0x005b_b9b0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_marker_command_builds_an_object_from_the_position_point_and_matrix(e, 0),
            1 => prepare_marker_command_builds_an_object_from_the_position_point_and_matrix(e, 1),
            2 => prepare_marker_command_keeps_positive_values_and_defaults_negative_ones(e, 0),
            3 => prepare_marker_command_keeps_positive_values_and_defaults_negative_ones(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_add_item() {
    Diff::new(entry!(0x005b_4be0, command_queries::add_item(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_add_item_rolls_a_leveled_list_at_the_references_level(e),
            1 => prepare_add_item_adds_a_single_item_and_the_player_gets_no_equip_call(e),
            2 => prepare_add_item_walks_a_form_list_and_reports_failure(e, 0),
            3 => prepare_add_item_walks_a_form_list_and_reports_failure(e, 1),
            4 => prepare_add_item_walks_a_form_list_and_reports_failure(e, 2),
            5 => prepare_add_item_walks_a_form_list_and_reports_failure(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_show_quest_stages_function() {
    Diff::new(
        entry!(0x005d_c730, command_queries::script_show_quest_stages_function(ScriptArgs) -> bool),
    )
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_show_quest_stages_prints_one_line_per_stage_with_its_items(e),
        1 => prepare_show_quest_stages_lists_items_only_when_the_item_list_has_a_second_node(e),
        2 => prepare_show_quest_stages_prints_nothing_without_the_echo_flag(e, 0),
        3 => prepare_show_quest_stages_prints_nothing_without_the_echo_flag(e, 1),
        4 => prepare_show_quest_stages_stops_at_a_node_without_a_stage(e, 0),
        5 => prepare_show_quest_stages_stops_at_a_node_without_a_stage(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn command_remove_item() {
    Diff::new(entry!(0x005b_4e90, command_queries::remove_item(ScriptArgs) -> bool))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_remove_item_from_a_plain_reference_removes_the_form_as_is(e, 0),
            1 => prepare_remove_item_from_a_plain_reference_removes_the_form_as_is(e, 1),
            2 => prepare_remove_item_from_a_plain_reference_removes_the_form_as_is(e, 2),
            3 => prepare_remove_item_from_a_plain_reference_removes_the_form_as_is(e, 3),
            4 => prepare_remove_item_from_the_player_caps_the_count_and_tells_the_player(e, 0),
            5 => prepare_remove_item_from_the_player_caps_the_count_and_tells_the_player(e, 1),
            6 => prepare_remove_item_from_the_player_caps_the_count_and_tells_the_player(e, 2),
            7 => prepare_remove_item_from_the_player_caps_the_count_and_tells_the_player(e, 3),
            8 => prepare_remove_item_skips_entries_the_actor_does_not_carry(e),
            9 => prepare_remove_item_from_another_actor_lets_a_wearer_drop_the_acquire_object(e),
            10 => prepare_remove_item_resolves_leveled_entries_and_form_lists(e, 0),
            11 => prepare_remove_item_resolves_leveled_entries_and_form_lists(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_test_local_map() {
    Diff::new(entry!(0x005b_7b40, command_queries::script_test_local_map(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_test_local_map_builds_one_tile_and_the_marker_in_an_exterior(e),
            1 => prepare_test_local_map_colours_the_vertices_by_the_seen_value(e),
            2 => prepare_test_local_map_in_an_interior_uses_the_adjusted_position(e, 0),
            3 => prepare_test_local_map_in_an_interior_uses_the_adjusted_position(e, 1),
            4 => prepare_test_local_map_covers_a_grid_of_tiles(e, 0),
            5 => prepare_test_local_map_covers_a_grid_of_tiles(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn command_script_output_mem_stats() {
    Diff::new(entry!(0x005b_5e60, command_queries::script_output_mem_stats(ScriptArgs) -> bool))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        // Each of the three textures shifts up to 2047 pointer slots before the output scan.
        .max_calls(32_768)
        .setup(|e, c: &Case| match c.word(0) {
            0 => {
                prepare_mem_stats_names_its_files_after_the_argument_and_dumps_the_model_maps(e, 0)
            }
            1 => {
                prepare_mem_stats_names_its_files_after_the_argument_and_dumps_the_model_maps(e, 1)
            }
            2 => prepare_mem_stats_lists_the_textures_with_their_category(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}
