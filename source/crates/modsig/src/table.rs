//! Every address the phone mod uses (PATCH.md section 3), with the way to
//! find it in any build and its RVA in build 1794606036 as its key.
//!
//! Natives: their ids from natives-scan-1794606036.json (written by
//! phone-mod\tools\maketable.py). Other entries: signatures written by
//! `examples/sigmake.rs` on build 1794606036 and checked by the tests in
//! `tests/exe.rs` (each matches exactly once and gives the old RVA).

use crate::resolve::{Entry, How, Kind, Pick, Scope, Sig};

const fn native(name: &'static str, legacy: u32, group: &'static str, id: u64) -> Entry {
    Entry { name, legacy, group, kind: Kind::Native, how: How::Native(id) }
}

const fn func(name: &'static str, legacy: u32, group: &'static str, sigs: &'static [Sig]) -> Entry {
    Entry { name, legacy, group, kind: Kind::Function, how: How::Sigs(sigs) }
}

const fn global(name: &'static str, legacy: u32, group: &'static str, sigs: &'static [Sig]) -> Entry {
    Entry { name, legacy, group, kind: Kind::Global, how: How::Sigs(sigs) }
}

const fn vtable(name: &'static str, legacy: u32, group: &'static str, sigs: &'static [Sig]) -> Entry {
    Entry { name, legacy, group, kind: Kind::Vtable, how: How::Sigs(sigs) }
}

pub static ENTRIES: &[Entry] = &[
    native("CREATE_TEXT", 0x37589b0, "phone", 0x2383ce86e9d52467), // _0x2383CE86E9D52467
    native("ATTACH_ENTITY_TO_ENTITY", 0x3c05b90, "yacht", 0x54f86920946442c7),
    native("CREATE_MODEL_HIDE", 0x3c06bc0, "rooms", 0x04c3bbd9f967b74c),
    native("DOES_ENTITY_EXIST", 0x3c07510, "rooms", 0xd1f0e9882bd42914),
    native("FREEZE_ENTITY_POSITION", 0x3c08a00, "rooms", 0x294e68ab82610485),
    native("GET_CARRIABLE_ENTITY_STATE", 0x3c08ec0, "rooms", 0x3c9102249e6ebdf6),
    native("GET_ENTITY_COORDS", 0x3c09d00, "shop", 0x6c660bb25792a0f9),
    native("GET_ENTITY_FORWARD_VECTOR", 0x3c09e60, "rooms", 0xa44f6468dbed263f),
    native("GET_ENTITY_HEADING", 0x3c09ed0, "rooms", 0x91d0aaf83dcf226a),
    native("GET_ENTITY_HEALTH", 0x3c09f50, "rooms", 0x158c3f087dc97878),
    native("GET_ENTITY_MAX_HEALTH", 0x3c0a3e0, "guards", 0x92e8f3c3ea28a89f),
    native("GET_ENTITY_MODEL", 0x3c0a460, "rooms", 0x6def2c9a2589560c),
    native("GET_ENTITY_ROTATION", 0x3c0a7b0, "yacht", 0x3cd34b701f635079),
    native("GET_ENTITY_UPRIGHT_VALUE", 0x3c0aa40, "yacht", 0xae9f3c41a9c67419),
    native("IS_ENTITY_ATTACHED", 0x3c0dc90, "yacht", 0x40a63f48119529c5),
    native("_IS_ENTITY_FULLY_LOOTED", 0x3c0de70, "rooms", 0xfd17a8a9721be166),
    native("IS_ENTITY_IN_WATER", 0x3c0e0a0, "yacht", 0x53bb98dc221a3eda),
    native("REMOVE_MODEL_HIDE", 0x3c11140, "rooms", 0x8909dec5c0c7567a),
    native("SET_ENTITY_AS_MISSION_ENTITY", 0x3c12f00, "rooms", 0xf7d1a79123e63d77),
    native("SET_PED_AS_NO_LONGER_NEEDED", 0x3c12f70, "guards", 0xc9ab631cda6a22bd),
    native("SET_ENTITY_COORDS_NO_OFFSET", 0x3c136d0, "rooms", 0x53e25c7adc65ccae),
    native("SET_ENTITY_COORDS", 0x3c13760, "entry", 0xf9f5fd94f97bc258),
    native("_SET_ENTITY_FULLY_LOOTED", 0x3c13a60, "rooms", 0x700167729430a0c2),
    native("SET_ENTITY_HEADING", 0x3c13b80, "entry", 0xba3b9ae430d463f9),
    native("SET_ENTITY_HEALTH", 0x3c13be0, "empire", 0x742054ea53d89812),
    native("SET_ENTITY_INVINCIBLE", 0x3c14370, "photos", 0x3bd903475a3c78c9),
    native("SET_ENTITY_MAX_HEALTH", 0x3c14790, "guards", 0x7a68274ae9918309),
    native("SET_ENTITY_ROTATION", 0x3c14d00, "photos", 0x0121bbe16337ceb2),
    native("SET_ENTITY_VISIBLE", 0x3c14f80, "rooms", 0x37b27ed0e86b4b03),
    native("ADD_TO_CLOCK_TIME", 0x3ccd6d0, "clock", 0x88fe2cc95483dae3),
    native("CREATE_CAMERA", 0x3ccfe80, "photos", 0x15b993b9a8320786),
    native("_CUT_GAMEPLAY_CAM_TO_RELATIVE_HEADING_AND_PITCH", 0x3cd0020, "rooms", 0x19a22eb794602c16),
    native("DESTROY_CAM", 0x3cd00e0, "photos", 0x2802aebab1981f49),
    native("GET_CLOCK_DAY_OF_MONTH", 0x3cd0d70, "clock", 0x3abb7f5a20d02869),
    native("GET_CLOCK_HOURS", 0x3cd0e10, "clock", 0x3d4e6e6637d30df7),
    native("GET_CLOCK_MINUTES", 0x3cd0e60, "clock", 0x47dc2440b1e9ddce),
    native("GET_MILLISECONDS_PER_GAME_MINUTE", 0x3cd24f0, "clock", 0x9afe13ad1b3472ed),
    native("VI_GET_CLOCK_EPOCH_SECONDS", 0x3cd3220, "clock", 0xed1bc94d87027417),
    native("IS_PED_IN_COMBAT", 0x3cd46a0, "rooms", 0x9959d871b7a60e03),
    native("IS_SCREEN_FADED_OUT", 0x3cd4910, "guards", 0x20d007b80ab8d37f),
    native("PAUSE_CLOCK", 0x3cd53c0, "photos", 0x6d40c881b2e5a6f3),
    native("POINT_CAM_AT_COORD", 0x3cd5500, "photos", 0xe3c5bf3d6b74c6cb),
    native("RENDER_SCRIPT_CAMS", 0x3cd5ee0, "photos", 0x1b6bd1b0ccd7ee98),
    native("SET_CAM_ACTIVE", 0x3cd64a0, "photos", 0x9ec7ff3778d6a435),
    native("SET_CAM_COORD", 0x3cd6540, "photos", 0x611b6219061182be),
    native("SET_CAM_FOV", 0x3cd6640, "photos", 0x77262bd6d89991a6),
    native("SET_CLOCK_TIME", 0x3cd69a0, "photos", 0x04d21127c5ad3a60),
    native("SET_PED_COMBAT_ABILITY", 0x3cd79c0, "guards", 0xc94d0257389dd3f2),
    native("SET_PED_COMBAT_ATTRIBUTES", 0x3cd7a40, "guards", 0xf86a1fe660886b8c),
    native("ACTIVATE_INTERIOR_ENTITY_SET", 0x3e82440, "rooms", 0xee3128c6e8b2f554),
    native("CLEAR_AREA", 0x3e82f40, "rooms", 0x15882a4ec477d569),
    native("CLEAR_PLAYER_WANTED_LEVEL", 0x3e83400, "photos", 0x6d738559b1b46693),
    native("GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD", 0x3e85910, "entry", 0x9ce61954d5d63565),
    native("GET_INTERIOR_AT_COORDS", 0x3e85d40, "entry", 0xa3b96f8f322c9361),
    native("GET_INTERIOR_FROM_ENTITY", 0x3e85e00, "entry", 0xa89b909e4be89767),
    native("GET_INTERIOR_LOCATION_AND_NAMEHASH", 0x3e85eb0, "rooms", 0xc3d4fd797bae1782),
    native("GET_MAX_WANTED_LEVEL", 0x3e86760, "photos", 0x1d4867b52fb3052e),
    native("GET_MODEL_DIMENSIONS", 0x3e867b0, "photos", 0x2fab58182347222a),
    native("_GET_STATUS_OF_SAVEGAME_OPERATION", 0x3e87d00, "rooms", 0x086ac7eae4f9a5d4),
    native("GET_PLAYER_WANTED_LEVEL", 0x3e885a0, "empire", 0xf6740262543acd06),
    native("ADD_REQUEST", 0x3e89820, "shop", 0xfe42d314ae5bfd32), // _0xFE42D314AE5BFD32
    native("REQUEST_OUTCOME", 0x3e89f60, "shop", 0xb16211843394cbcf), // _0xB16211843394CBCF
    native("INVENTORY_GET_GUID_FROM_ITEMID", 0x3e8a200, "shop", 0xe7a37576779202c1),
    native("_INVENTORY_GET_INVENTORY_ID_FROM_PED", 0x3e8a2d0, "shop", 0x5c09919cec2dcb5d),
    native("_INVENTORY_GET_INVENTORY_ITEM_CHILD", 0x3e8a3f0, "shop", 0xd4c7c4bb3265b7a0),
    native("INVENTORY_GET_INVENTORY_ITEM", 0x3e8a4b0, "shop", 0x3b546f7668ff1710),
    native("_INVENTORY_GET_FULL_INVENTORY_ITEM_DATA", 0x3e8a5d0, "shop", 0x4fc0409efda5e4e0),
    native("_INVENTORY_GET_INVENTORY_ITEM_COUNT_WITH_ITEMID", 0x3e8a820, "shop", 0x0368842118780fa2),
    native("MOVE_REQUEST", 0x3e8afa0, "shop", 0x6b17f62d4aaf7658), // _0x6B17F62D4AAF7658
    native("EQUIP_REQUEST", 0x3e8b790, "shop", 0x14cf9c31606769b5), // _0x14CF9C31606769B5
    native("REMOVE_REQUEST", 0x3e8b8b0, "shop", 0x57630a15eaaa0ac4), // _0x57630A15EAAA0AC4
    native("IS_PLAYER_BEING_ARRESTED", 0x3e8bb00, "empire", 0x9c3a7c8b37e7c516),
    native("IS_INTERIOR_READY", 0x3e8bdf0, "entry", 0x2ba240376bea9f2d),
    native("IS_VALID_INTERIOR", 0x3e8c660, "goto", 0xa6086093fe83e4ce),
    native("ITEMDATABASE_FILLOUT_ITEM_INFO", 0x3e8cf10, "shop", 0x4023ec4d016f5443),
    native("_ITEMDATABASE_GET_ACQUIRE_COST", 0x3e8cfd0, "shop", 0x985da88a988d57c3),
    native("_ITEMDATABASE_GET_ACQUIRE_COSTS_COUNT", 0x3e8d040, "shop", 0x6d2fbebbfe02252c),
    native("_GET_DEFAULT_ITEM_SLOT_INFO", 0x3e8d4c0, "probe", 0xa827e8bd9bad4e2c),
    native("_ITEMDATABASE_GET_FITS_SLOT_COUNT", 0x3e8d520, "shop", 0x403064b9d68f2e29),
    native("_ITEMDATABASE_GET_FITS_SLOT_INFO", 0x3e8d580, "shop", 0x9312ad9e88def3eb),
    native("_ITEMDATABASE_GET_HAS_SLOT_COUNT", 0x3e8d5e0, "shop", 0xa86288efbb6eaf97),
    native("_ITEMDATABASE_GET_HAS_SLOT_INFO", 0x3e8d640, "shop", 0x817c893075642f24),
    native("_GET_ITEM_SLOT_MAX_COUNT", 0x3e8d940, "probe", 0x1d895ab517f1af41),
    native("_ITEMDATABASE_LOCALIZATION_GET_NUM_LABEL_TYPES", 0x3e8e100, "names", 0x76efb79531395be1),
    native("_ITEMDATABASE_LOCALIZATION_GET_NUM_VALUES", 0x3e8e160, "names", 0x5ec11515b677a27d),
    native("_ITEMDATABASE_LOCALIZATION_GET_TYPE", 0x3e8e1c0, "names", 0x2ff8c2b53540a2be),
    native("_ITEMDATABASE_LOCALIZATION_GET_VALUE", 0x3e8e220, "names", 0x23129158651a9ef0),
    native("PIN_INTERIOR_IN_MEMORY", 0x3e8e980, "entry", 0x4097fe9742c2cc15),
    native("_QUEUE_SAVEGAME_OPERATION", 0x3e8eb30, "rooms", 0x25b9a814d864f969),
    native("_SET_ITEM_FOR_ENTITY", 0x3e90980, "lot", 0x9b10d2f10dc7c11e),
    native("SET_MAX_WANTED_LEVEL", 0x3e90b70, "photos", 0x11dc91e6d75b42d3),
    native("VI_RAISE_PLAYER_WANTED_LEVEL", 0x3e91db0, "empire", 0x88c97e5e37d82c5f),
    native("SET_WEATHER_TYPE", 0x3e920d0, "photos", 0x01f6a4a5a6e8b0e5),
    native("UNPIN_INTERIOR", 0x3e92fc0, "entry", 0x7eb09faaf802e5f4),
    native("DEACTIVATE_INTERIOR_ENTITY_SET", 0x3e93140, "rooms", 0xf85ae000cc47e5d3),
    native("IS_INTERIOR_ENTITY_SET_ACTIVE", 0x3e93510, "rooms", 0xeda0a7bdcd7ef35d),
    native("CLEAR_FOCUS", 0x445c750, "photos", 0x1b6c104179335083),
    native("GET_CLOSEST_VEHICLE_NODE_WITH_HEADING", 0x445dbe0, "lot", 0x34dbccabdc3002b3),
    native("GET_HASH_OF_THIS_SCRIPT_NAME", 0x445e0b0, "map", 0xa3d9b69f43d36d80),
    native("_GET_SCENARIO_POINT_HEADING", 0x445efb0, "probe", 0xb4557a3c46c158e7),
    native("_GET_SCENARIO_POINT_ENTITY", 0x445f020, "probe", 0x1682c3978b98e9a1),
    native("_GET_SCENARIO_POINT_PED_IS_USING", 0x445f080, "probe", 0x90adca6520866cca),
    native("GET_SCENARIO_POINTS_IN_AREA", 0x445f170, "rooms", 0x1421e34acba13c48),
    native("_GET_SCENARIO_POINT_TYPE_PED_IS_USING", 0x445f1e0, "probe", 0xaa78625dd2fa8e44),
    native("_GET_SCENARIO_POINT_TYPE", 0x445f260, "probe", 0x5197855056dbaf4a),
    native("GET_SHAPE_TEST_RESULT", 0x445f390, "rooms", 0xaef704e212175383),
    native("IS_LOAD_SCENE_LOADED", 0x445fa60, "rooms", 0xa3f8f868f6f608e4),
    native("IS_PED_ACTIVE_IN_SCENARIO", 0x445fab0, "probe", 0x7d37d33c55eca06b),
    native("IS_PED_USING_ANY_SCENARIO", 0x445fc30, "rooms", 0x7f07aebca854b5cf),
    native("IS_PLAYER_SWITCH_IN_PROGRESS", 0x445fe00, "guards", 0xad6886e212df34e0),
    native("IS_MODEL_A_PED", 0x44604e0, "guards", 0x292e82253c0f6216),
    native("_IS_MODEL_AN_OBJECT", 0x44605a0, "rooms", 0xf3059961d8b11e46),
    native("SET_MODEL_AS_NO_LONGER_NEEDED", 0x4460770, "lot", 0xd742b065b5269106),
    native("NEW_LOAD_SCENE_START_SPHERE", 0x4460840, "rooms", 0x40d0e830aec0755a),
    native("NEW_LOAD_SCENE_STOP", 0x44608b0, "rooms", 0x63c1863ca574fee6),
    native("VI_REQUEST_MODEL_ASYNC", 0x4461000, "rooms", 0x8d3bf9249a7145ee),
    native("REQUEST_MODEL", 0x4461060, "lot", 0x9db903cf05d701c5),
    native("_GET_SCENARIO_POINT_COORDS", 0x4461e80, "probe", 0xde9f8fd657bad22c),
    native("START_EXPENSIVE_SYNCHRONOUS_SHAPE_TEST_LOS_PROBE", 0x4462e00, "rooms", 0x5ce1aa79c886f927),
    native("GET_ID_OF_THIS_THREAD", 0x4468ff0, "map", 0x9410969faaada3cb),
    native("HAS_MODEL_LOADED", 0x44695e0, "photos", 0x622a2e49ed7c4747),
    native("IS_IPL_ACTIVE_HASH", 0x44698f0, "rooms", 0xef42c48328864646),
    native("IS_MODEL_IN_CDIMAGE", 0x44699e0, "rooms", 0x8e930071290c4928),
    native("IS_THREAD_ACTIVE", 0x4469a40, "rooms", 0x27059be8b91651c9),
    native("REMOVE_IPL", 0x4469d40, "rooms", 0x4bfeb469a5c1a308),
    native("REQUEST_COLLISION_AT_COORD", 0x4469e80, "entry", 0x9d5fcc36f5c8df0e),
    native("REQUEST_IPL_HASH", 0x4469f30, "rooms", 0x85651925a68983a5),
    native("SET_FOCUS_POS_AND_VEL", 0x446a220, "photos", 0x99babf1dda091077),
    native("BLIP_ADD_FOR_COORDS", 0x44bbfe0, "map", 0x09692ffdaab262ac),
    native("_SET_BLIP_LABEL_KEY", 0x44bc690, "map", 0xddbb343e2839e45e),
    native("NAME_BLIP", 0x44bc6e0, "hud", 0x6d506409f43f5177), // _0x6D506409F43F5177
    native("_UILOG_CLEAR_CACHED_OBJECTIVE", 0x44bc7a0, "hud", 0xd884be07200f2be8),
    native("CAN_START_ITEM_INTERACTION", 0x44bcd60, "probe", 0x09d93418d2e643b2),
    native("CLEAR_PED_TASKS_IMMEDIATELY", 0x44bd5c0, "rooms", 0x834cdf67555cb075),
    native("CLEAR_PED_TASKS", 0x44bd630, "guards", 0xe9500d321e10c3ed),
    native("CUFF_PED", 0x44bd9e0, "probe", 0x69182e8b867efc85),
    native("_GET_AVAILABLE_ITEM_INTERACTION", 0x44be4f0, "probe", 0x3675fb4db9b0380f),
    native("GET_IS_CARRIABLE_ENTITY", 0x44be8f0, "rooms", 0xbc363069f33018d4),
    native("IS_PED_BEING_ARRESTED", 0x44c0500, "empire", 0xba0129776f5f60c5),
    native("IS_PED_CUFFED", 0x44c05e0, "empire", 0x436ef97a8b1aa64c),
    native("_LOAD_PED_ITEM_INTERACTION", 0x44c10f0, "probe", 0x5d521227fb0fd2b6),
    native("MAKE_OBJECT_NOT_CARRIABLE", 0x44c11c0, "rooms", 0xd6f67cb29840312d),
    native("REMOVE_BLIP", 0x44c2080, "map", 0xb8555ab50d3c3625),
    native("SET_BLIP_SPRITE", 0x44c29c0, "map", 0xf812ada38b08b2cd),
    native("_START_ITEM_INTERACTION", 0x44c40d0, "probe", 0xaba16e88ddc31078),
    native("TASK_COMBAT_PED", 0x44c4990, "guards", 0xf8453b7b0e991b7b),
    native("TASK_FOLLOW_TO_OFFSET_OF_ENTITY", 0x44c58a0, "guards", 0xca847381cfb51bd1),
    native("TASK_HANDS_UP", 0x44c6a30, "probe", 0x865806ef0d154ce6),
    native("TASK_LEAVE_ANY_VEHICLE", 0x44c7440, "guards", 0xc090ddb8afb2ab20),
    native("TASK_STAND_STILL", 0x44c84e0, "yacht", 0x126ce6a66e641ec1),
    native("TASK_START_SCENARIO_AT_POSITION", 0x44c8540, "probe", 0xcb50c32eb2e09e03),
    native("TASK_START_SCENARIO_IN_PLACE_HASH", 0x44c85f0, "probe", 0xedd6eab0adb4abc9),
    native("TASK_TURN_PED_TO_FACE_COORD", 0x44c8780, "rooms", 0xf53c7a8ee2256cf5),
    native("TASK_USE_NEAREST_SCENARIO_TO_COORD", 0x44c8ad0, "rooms", 0x9991d4f1cdd40215),
    native("TASK_USE_SCENARIO_POINT", 0x44c8b70, "probe", 0xb4957de3332519cd),
    native("TASK_WANDER_STANDARD", 0x44ca780, "guards", 0xd8b095e444631f88),
    native("_UNLOCK_IS_LOOTABLE", 0x44cb750, "shop", 0xf99faf219940e681),
    native("_UNLOCK_IS_NEW", 0x44cb7b0, "shop", 0x855b62159bbe9945),
    native("UNLOCK_BIT8", 0x44cb810, "shop", 0xf79734d90e203bc7), // _0xF79734D90E203BC7
    native("UNLOCK_IS_UNLOCKED", 0x44cb870, "shop", 0x49fbf18a3b499f38),
    native("_0xA690DB2A8556E584", 0x44cb8d0, "shop", 0xa690db2a8556e584),
    native("UNLOCK_IS_VISIBLE", 0x44cb930, "shop", 0x8a50f6947a775eb4),
    native("GRID_CLEARED", 0x44cc860, "phone", 0xe8f92156d811aa3f), // _0xE8F92156D811AA3F
    native("EVENTS_UI_PEEK_MESSAGE", 0x44ccba0, "shop", 0x0d8086c86fdc8efc),
    native("_UILOG_PRINT_CACHED_OBJECTIVE", 0x44ccca0, "hud", 0x2138e9ff1666faad),
    native("OPEN_SCREEN", 0x44ccee0, "phone", 0xa6f162820ac173a1), // _0xA6F162820AC173A1
    native("_SHOW_OBJECTIVE_TEXT", 0x44cd4f0, "hud", 0xbb8c275af34a2e1e),
    native("TEXT_DE0", 0x44cd910, "hud", 0x42e150ea5a2efdd7), // _0x42E150EA5A2EFDD7
    native("TEXT_330", 0x44ce240, "hud", 0x839e2ce34f6e837d), // _0x839E2CE34F6E837D
    native("CLOSE_VIEW", 0x44ce460, "phone", 0x74ec2c525d399f5c), // _0x74EC2C525D399F5C
    native("_ADD_INTERACTION_PROMPT_FLAG", 0x44fbf20, "hud", 0xcd4eda6803090afb),
    native("_ADD_INTERACTION_ACTION_FLAG", 0x44fbf70, "hud", 0x48226a6b6c29437c),
    native("_GET_INTERACTION_ACTION_ID", 0x44fbfc0, "hud", 0xa484b343073abc02),
    native("_GET_LOCAL_PLAYER_TARGET_OF_ITEM_INTERACTION", 0x44ffea0, "probe", 0xbd8101c828aa9fe6),
    native("FIND_INTERACTION_ACTION_BY_INPUT", 0x4500eb0, "probe", 0xe6beecfbd2fd1986),
    native("PROGRESS", 0x4501100, "hud", 0xbf38fe57eee3bfbe), // _0xBF38FE57EEE3BFBE
    native("GET_PLAYER_INTERACTION_TARGET_ENTITY", 0x4501370, "rooms", 0x3cd0db1ec11e0857),
    native("GET_PLAYERS_LAST_VEHICLE", 0x4501530, "probe", 0xf4f4e615d069188d),
    native("PLAYER_PED_ID", 0x4504480, "shop", 0x6471f11ff69d8a77),
    native("_CREATE_INTERACTION_PROMPT_WITH_PARAMS", 0x4504d60, "hud", 0xd3cf049d2b06083d),
    native("CREATE_PROMPT", 0x4504dd0, "hud", 0x4c941fa2c85614fe), // _0x4C941FA2C85614FE
    native("ADD_INTERACTION_ACTION_LISTENER", 0x4504ea0, "probe", 0x19fd7c058006b8cd),
    native("PROMPT_SETTING", 0x4507350, "hud", 0x476d759f624bd885), // _0x476D759F624BD885
    native("_SET_INTERACTION_ACTION_TEXT", 0x45077b0, "hud", 0xda932caee92f54fb),
    native("SET_INTERACTION_ACTION_LABEL", 0x4507870, "probe", 0x6377bda09140ef83),
    native("_REMOVE_INTERACTION_PROMPT", 0x450a780, "hud", 0xd00bbc05ba38c563),
    native("_ADD_MOD_ITEM_TO_VEHICLE", 0x4a7e390, "lot", 0xf8d9720ab9633c40),
    native("_ADD_VEHICLE_TO_STORED_STATES", 0x4a7e690, "lot", 0xb06b500dcd937238),
    native("_APPLY_VEHICLE_PRESET_BY_HASH", 0x4a7e950, "lot", 0x6641a3e95c5a9bcf),
    native("VI_CREATE_VEHICLE_ASYNC", 0x4a80260, "shop", 0xe964952958def7b3),
    native("DELETE_VEHICLE", 0x4a80530, "photos", 0x73b58f071df56f62),
    native("GET_BEST_PED_WEAPON", 0x4a821a0, "guards", 0x7477751d7b7c1671),
    native("GET_CLOSEST_VEHICLE", 0x4a824c0, "hud", 0xc9bae7e4ad0ba2fc),
    native("GET_CONVERTIBLE_ROOF_STATE", 0x4a82590, "lot", 0xb0fd0b996326ba85),
    native("_GET_CURRENT_MOD_ITEM_IN_SLOT_ON_VEHICLE", 0x4a82780, "lot", 0x5f92584040affa8b),
    native("_GET_INTERIOR_DIRT_LEVEL", 0x4a83710, "lot", 0x5f025cb9fdeb6d7d),
    native("_GET_LIGHTS_STATE", 0x4a83f70, "lot", 0x67ab7a0838693a63),
    native("GET_VEHICLE_MAX_NUMBER_OF_PASSENGERS", 0x4a84370, "guards", 0xea19d1f9563aa0e3),
    native("_GET_MOD_ITEM_LINKED_ITEMS", 0x4a843d0, "lot", 0x59d18972bbe09530),
    native("_GET_MOD_ITEMS_FOR_SLOT", 0x4a84430, "lot", 0x0e0fd900737c79f8),
    native("_GET_MOD_ITEMS_IN_SLOT_ON_VEHICLE", 0x4a84490, "lot", 0xe51d7285c47a12d1),
    native("_GET_MOD_ITEMS_ON_VEHICLE", 0x4a844f0, "lot", 0xa94b764bc661fd57),
    native("_GET_MOD_KIT_ITEMS", 0x4a84550, "lot", 0x16622dea083f0d14),
    native("_GET_MOD_SLOTS_FOR_VEHICLE", 0x4a845c0, "lot", 0x2e5604c482904422),
    native("_GET_MUD_LEVEL", 0x4a849e0, "lot", 0x0a701377e82b5cf3),
    native("GET_PED_IN_VEHICLE_SEAT", 0x4a85110, "yacht", 0x8f49ac9944bf22dd),
    native("_GET_POSSIBLE_PRESETS_FOR_VEHICLE", 0x4a85620, "lot", 0xc16c62d9131b10a7),
    native("_GET_PED_CURRENT_HELD_WEAPON", 0x4a85c40, "guards", 0xa8fed2547bda3a0f),
    native("GET_VEHICLE_BODY_HEALTH", 0x4a86150, "lot", 0x81cc3e91bdeec47a),
    native("_GET_VEHICLE_CHILD_MOD_ITEMS", 0x4a86220, "lot", 0xa10b60b3b7652e54),
    native("GET_VEHICLE_DIRT_LEVEL", 0x4a863a0, "lot", 0x08dec77710f86aaa),
    native("PHONE_LIST", 0x4a86960, "shop", 0x9226881282a84ea0), // _0x9226881282A84EA0
    native("_GET_VEHICLE_MOD_ITEM_SLOT", 0x4a86c40, "lot", 0xac7e989ca0303b7a),
    native("GET_VEHICLE_PLATE_TYPE", 0x4a87090, "lot", 0x326d86ce4371b078),
    native("_GET_VEHICLE_WINDOW_TINT", 0x4a87500, "lot", 0x7b4f18b61ef608ec),
    native("GET_WATER_HEIGHT", 0x4a879a0, "photos", 0xd77ec09603574dc0),
    native("_GIVE_WEAPON_COLLECTION_TO_PED", 0x4a87ea0, "guards", 0x338da2fb7665fb50),
    native("IS_PED_ARMED", 0x4a89230, "guards", 0xf5c1568e3496f097),
    native("IS_THIS_MODEL_A_BOAT", 0x4a897e0, "shop", 0xa48bc4ea86630383),
    native("IS_HELI", 0x4a898a0, "shop", 0x6241eb3f464a92e9), // _0x6241EB3F464A92E9
    native("IS_PLANE", 0x4a89900, "shop", 0xb9874e62fb539c94), // _0xB9874E62FB539C94
    native("IS_VEHICLE_A_CONVERTIBLE", 0x4a89c00, "lot", 0x4393c2f18484220c),
    native("IS_VEHICLE_EXTRA_TURNED_ON", 0x4a8a040, "lot", 0xdae82bae3137eebd),
    native("IS_VEHICLE_SEAT_FREE", 0x4a8a720, "guards", 0x355b131b1fad3e4e),
    native("IS_VEHICLE_TYRE_BURST", 0x4a8aaf0, "lot", 0x0522993d57192214),
    native("IS_WEAPON_PISTOL", 0x4a8b550, "guards", 0xce1125492239b0a1),
    native("IS_WEAPON_RIFLE", 0x4a8b670, "guards", 0x81403bdff57dce84),
    native("IS_WEAPON_SHOTGUN", 0x4a8b790, "guards", 0xb1316a2a38ac79e8),
    native("_REMOVE_MOD_ITEM_FROM_VEHICLE", 0x4a8cf40, "lot", 0xbaf45734dd937c4e),
    native("SET_BOAT_ANCHOR", 0x4a8e620, "yacht", 0xfa46d9a65154fbb0),
    native("SET_CURRENT_PED_WEAPON", 0x4a8eca0, "guards", 0xab6883f352096d4d),
    native("_SET_INTERIOR_DIRT_LEVEL", 0x4a90070, "lot", 0x5575cdeb38c8b5a0),
    native("_SET_LIGHTS_STATE", 0x4a90310, "lot", 0x322dbcf7d628e999),
    native("_SET_MUD_LEVEL_FOR_VEHICLE", 0x4a906d0, "lot", 0x9b34cd75b2ea1b68),
    native("SET_PARKED_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME", 0x4a908c0, "photos", 0xc729e2b501205689),
    native("_SET_PETROL_LEVEL_FRACTION", 0x4a90d90, "lot", 0x27af2b2cb362ac7b),
    native("SET_RANDOM_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME", 0x4a90fd0, "photos", 0x6f1e15f3e06e2bbb),
    native("SET_VEHICLE_BODY_HEALTH", 0x4a91fd0, "lot", 0x0d73985faa33551b),
    native("SET_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME", 0x4a92990, "photos", 0x03d84ecc9f9c8b14),
    native("SET_VEHICLE_DIRT_LEVEL", 0x4a92aa0, "photos", 0x116ea2f58a73cb9f),
    native("SET_VEHICLE_DOOR_BROKEN", 0x4a92bc0, "lot", 0x5e39287f699930df),
    native("SET_VEHICLE_ENGINE_ON", 0x4a93160, "lot", 0x3465d18749b305eb),
    native("SET_VEHICLE_ON_GROUND_PROPERLY", 0x4a94020, "probe", 0xfe1f80ad8d9cccda),
    native("SET_VEHICLE_TYRE_BURST", 0x4a94c70, "lot", 0x7ebef0d1e7e88c8d),
    native("SMASH_VEHICLE_WINDOW", 0x4a95660, "lot", 0x6e20d1c36cf323ae),
    native("_0xCB3636BCC4F7AAC1", 0x4bc6fa0, "guards", 0xcb3636bcc4f7aac1),
    native("CLEAR_PED_BLOOD_DAMAGE", 0x4bc7ca0, "rooms", 0x5a5ba7e8701dd98a),
    native("CLEAR_PED_ENV_DIRT", 0x4bc7e70, "rooms", 0x597bad5a9a7a26aa),
    native("CLEAR_PED_WETNESS", 0x4bc8650, "rooms", 0x255bc181638df889),
    native("CREATE_GROUP", 0x4bc8c20, "guards", 0xf011e5c26fc8f141),
    native("VI_CREATE_PED_FROM_MODEL_ASYNC", 0x4bc8dc0, "rooms", 0xc3a8018f37c83a00),
    native("DELETE_PED", 0x4bc9280, "yacht", 0x066c9a3a33f10ebf),
    native("DOES_GROUP_EXIST", 0x4bc9780, "guards", 0x060bf4418394f3dd),
    native("_0xD4074D363491668F", 0x4bca200, "guards", 0xd4074d363491668f),
    native("GET_GROUP_SIZE", 0x4bcae70, "guards", 0xa35f65ba7219601c),
    native("GET_LOOTING_PICKUP_TARGET_ENTITY", 0x4bcb520, "rooms", 0x1baf6545a8d34cfd),
    native("VI_GET_PED_VITAL", 0x4bcb960, "guards", 0x8a0d044446e8fb87),
    native("GET_PED_AS_GROUP_MEMBER", 0x4bcba60, "guards", 0x30dc1268aebaab7c),
    native("GET_PED_GROUP_INDEX", 0x4bcc890, "guards", 0x4b18598a0e9d1ecc),
    native("GET_PED_MAX_HEALTH", 0x4bcd2c0, "rooms", 0x17cdb10cb8ff5be9),
    native("_GET_PED_MAX_STAMINA", 0x4bcd340, "rooms", 0x49ec11aa34bd501d),
    native("GET_PED_MONEY", 0x4bcd440, "shop", 0x45784518c096eba4),
    native("GET_PED_RELATIONSHIP_GROUP_DEFAULT_HASH", 0x4bcd640, "guards", 0xe84e1c71bd022f0f),
    native("GET_PED_RELATIONSHIP_GROUP_HASH", 0x4bcd6a0, "guards", 0x9d26a0fb82422fb7),
    native("_GET_PED_STAMINA", 0x4bcd8d0, "rooms", 0x76c5574a88a5e358),
    native("IS_PED_DEAD_OR_DYING", 0x4bd0030, "empire", 0x7736afc7cce82124),
    native("IS_PED_GROUP_MEMBER", 0x4bd0840, "guards", 0xcb98ee6e644fe1c7),
    native("IS_PED_ON_FOOT", 0x4bd1280, "rooms", 0x4c80a64dfe011982),
    native("_ADD_PED_BEHAVIOR_TAG", 0x4bd3a00, "guards", 0x5002b783fe5f3aed),
    native("_0xF3043095112DFF9F", 0x4bd3de0, "guards", 0xf3043095112dff9f),
    native("REMOVE_PED_FROM_GROUP", 0x4bd43f0, "guards", 0x04eb943d128bff80),
    native("_RESTORE_PED_STAMINA", 0x4bd54c0, "rooms", 0x76405de098a97f2f),
    native("_0xC753288C9B024633", 0x4bd5b20, "guards", 0xc753288c9b024633),
    native("SET_BLOCKING_OF_NON_TEMPORARY_EVENTS", 0x4bd5cb0, "yacht", 0x9268240b607556b2),
    native("_0xBF113FA5B6CEF325", 0x4bd6a30, "guards", 0xbf113fa5b6cef325),
    native("_0x4E6F915D5756A313", 0x4bd6ab0, "guards", 0x4e6f915d5756a313),
    native("SET_GROUP_SEPARATION_RANGE", 0x4bd70a0, "guards", 0x73011b1bbefd387a),
    native("SET_PED_ACCURACY", 0x4bd78e0, "guards", 0xe2b62149851047a3),
    native("SET_PED_AS_GROUP_LEADER", 0x4bd7af0, "guards", 0xab9a0431d587e69f),
    native("SET_PED_AS_GROUP_MEMBER", 0x4bd7b80, "guards", 0x9a24ce4a60cb7f01),
    native("SET_PED_CAN_TELEPORT_TO_GROUP_LEADER", 0x4bd8430, "guards", 0x4c0db9b8d1d0bdbf),
    native("SET_PED_CONFIG_FLAG", 0x4bd8670, "guards", 0x40be3b9ce6ec01b3),
    native("SET_PED_DENSITY_MULTIPLIER_THIS_FRAME", 0x4bd8960, "rooms", 0x20e10293d13add21),
    native("SET_PED_DESIRED_HEADING", 0x4bd89b0, "rooms", 0xd557018f55a58131),
    native("SET_PED_FLEE_ATTRIBUTES", 0x4bd8d60, "yacht", 0x837128368f5d2eec),
    native("SET_PED_KEEP_TASK", 0x4bd95e0, "yacht", 0xf043fd1068e2c789),
    native("SET_PED_RELATIONSHIP_GROUP_HASH", 0x4bda5d0, "guards", 0x7d62226d37f58b53),
    native("SET_PED_SWEAT", 0x4bda790, "rooms", 0xa69c82e0d84fbfa0),
    native("SET_RELATIONSHIP_BETWEEN_GROUPS", 0x4bdb410, "guards", 0xc8a5c85240da1476),
    native("SET_SCENARIO_PED_DENSITY_MULTIPLIER_THIS_FRAME", 0x4bdb5e0, "rooms", 0x5e3fc76785aa9ebc),
    native("_SET_AMBIENT_PED_DENSITY_MULTIPLIER_THIS_FRAME", 0x4bdbd40, "rooms", 0x1df591da54f2aac0),
    native("GET_VEHICLE_PED_IS_USING", 0x4bf5050, "guards", 0xe5d157829f6b52fe),
    native("_0x5729033625EDA6F2", 0x4bf56c0, "guards", 0x5729033625eda6f2),
    native("IS_PED_GETTING_INTO_A_VEHICLE", 0x4bf5b70, "probe", 0xa8ddb87144f9d4d4),
    native("IS_PED_IN_ANY_VEHICLE", 0x4bf5e90, "entry", 0xe2da35f466854298),
    native("SET_PED_INTO_VEHICLE", 0x4bf8ea0, "guards", 0x61e3f9c208a4f29d),
    native("START_TASK_ITEM_INTERACTION", 0x4bf99b0, "probe", 0xf9a6fcbe6c5ebdec),
    native("TASK_ENTER_VEHICLE", 0x4bfa020, "guards", 0xb92f63573df1af55),
    native("VI_CREATE_OBJECT_ASYNC", 0x4c129c0, "rooms", 0xb5d931480f975ee7),
    native("VI_CREATE_OBJECT_ASYNC_V2", 0x4c12a70, "rooms", 0x62d7f2a8ec299d67),
    native("DELETE_OBJECT", 0x4c12de0, "rooms", 0x78dd3d9c6ce6ebd9),
    native("PLACE_OBJECT_ON_GROUND_PROPERLY", 0x4c16080, "rooms", 0x11df055ca757af15),
    // Other functions, globals and tables. Ordered so that a signature
    // scoped to another entry comes after it.
    //
    // The lock every native handler takes, read from two handlers' common
    // shape: `lea rdi, [lock]; mov rcx, rdi; call LOCK` ... `jmp UNLOCK`.
    global("COMMAND_LOCK", 0xaad44e0, "money", &[
        Sig { scope: Scope::Native(0x5c09919cec2dcb5d), pattern: "48 89 CE 78 ?? 48 8D 3D ?? ?? ?? ?? 48 89 F9 E8 ?? ?? ?? ??", pick: Pick::Rel { disp: 8, end: 12 } },
        Sig { scope: Scope::Native(0x09692ffdaab262ac), pattern: "48 89 CE 78 ?? 48 8D 3D ?? ?? ?? ?? 48 89 F9 E8 ?? ?? ?? ??", pick: Pick::Rel { disp: 8, end: 12 } },
    ]),
    func("LOCK", 0x4b40, "money", &[
        Sig { scope: Scope::Native(0x5c09919cec2dcb5d), pattern: "48 89 CE 78 ?? 48 8D 3D ?? ?? ?? ?? 48 89 F9 E8 ?? ?? ?? ??", pick: Pick::Rel { disp: 16, end: 20 } },
        Sig { scope: Scope::Native(0x09692ffdaab262ac), pattern: "48 89 CE 78 ?? 48 8D 3D ?? ?? ?? ?? 48 89 F9 E8 ?? ?? ?? ??", pick: Pick::Rel { disp: 16, end: 20 } },
    ]),
    func("UNLOCK", 0x4d9dab0, "money", &[
        Sig { scope: Scope::Native(0x5c09919cec2dcb5d), pattern: "5F 5E E9 ?? ?? ?? ?? 48 8B 06 48 B9", pick: Pick::Rel { disp: 3, end: 7 } },
        Sig { scope: Scope::Native(0x09692ffdaab262ac), pattern: "5F 5E E9 ?? ?? ?? ?? 48 8B 06 48 B9", pick: Pick::Rel { disp: 3, end: 7 } },
    ]),
    // The inventories and the request records (shop.rs, shopmoney.rs).
    global("INVENTORIES", 0xa922bd8, "shop", &[
        Sig { scope: Scope::Code, pattern: "48 8B 0D ?? ?? ?? ?? E8 ?? ?? ?? ?? 48 85 C0 74 ?? 8B 58 2C 48 85 DB", pick: Pick::Rel { disp: 3, end: 7 } },
        Sig { scope: Scope::Code, pattern: "81 FA 00 21 21 A1 74 ?? 85 D2 74 ?? 48 8B 0D ?? ?? ?? ??", pick: Pick::Rel { disp: 15, end: 19 } },
    ]),
    func("FIND_INVENTORY", 0xb44d50, "shop", &[
        Sig { scope: Scope::Code, pattern: "56 57 53 48 83 EC 20 48 8D B1 00 78 00 00 48 89 CB 89 D7 48 89 F1 E8 ?? ?? ?? ?? 8B 83 C8 77 00 00", pick: Pick::At(0) },
        Sig { scope: Scope::Code, pattern: "89 FA E8 ?? ?? ?? ?? 48 85 C0 74 ?? 48 8B 48 70 48 85 C9", pick: Pick::Rel { disp: 3, end: 7 } },
    ]),
    // The request record lookup: its caller reads the state at +0xec.
    func("FIND_REQUEST", 0xc38260, "shop", &[
        Sig { scope: Scope::Code, pattern: "E8 ?? ?? ?? ?? 48 85 C0 74 ?? 8B B8 EC 00 00 00 48 89 F1", pick: Pick::Rel { disp: 1, end: 5 } },
        Sig { scope: Scope::Code, pattern: "89 FA E8 ?? ?? ?? ?? 48 85 C0 74 ?? 8B 48 14 48 85 C9", pick: Pick::Rel { disp: 3, end: 7 } },
    ]),
    func("UNLOCK_GATE", 0x2ec3ca0, "shop", &[
        Sig { scope: Scope::Code, pattern: "41 56 56 57 53 48 81 EC 98 00 00 00 4C 8B 35 ?? ?? ?? ?? 89 CF", pick: Pick::At(0) },
        Sig { scope: Scope::Code, pattern: "E8 ?? ?? ?? ?? 84 C0 0F 84 ?? ?? ?? ?? 49 83 C7 04 4C 39 FB", pick: Pick::Rel { disp: 1, end: 5 } },
    ]),
    func("ROOM_CHECK", 0xb9bb40, "shop", &[
        Sig { scope: Scope::Code, pattern: "41 57 41 56 56 57 55 53 48 83 EC 48 F6 42 58 40 44 89 C3 48 89 D6 48 89 CF", pick: Pick::At(0) },
        Sig { scope: Scope::Code, pattern: "74 ?? 48 8B 4E 10 48 89 F2 41 B0 01 48 01 D9 E8 ?? ?? ?? ?? 84 C0", pick: Pick::Rel { disp: 16, end: 20 } },
    ]),
    global("ITEM_DB", 0xabb9aa8, "shop", &[
        Sig { scope: Scope::Code, pattern: "48 8B 0D ?? ?? ?? ?? 48 85 C9 48 89 4C 24 ?? 0F 94 C1", pick: Pick::Rel { disp: 3, end: 7 } },
    ]),
    // The money route (shopmoney.rs).
    func("FIND_ITEM", 0x5416470, "money", &[
        Sig { scope: Scope::Code, pattern: "E8 ?? ?? ?? ?? 48 85 C0 74 ?? 44 8B 87 A0 00 00 00 49 8B 8E 98 01 00 00", pick: Pick::Rel { disp: 1, end: 5 } },
        Sig { scope: Scope::Code, pattern: "49 8B 46 48 4C 89 FA 48 8B 48 10 E8 ?? ?? ?? ??", pick: Pick::Rel { disp: 12, end: 16 } },
    ]),
    global("PLAYER_INFO", 0xab56e38, "money", &[
        Sig { scope: Scope::Code, pattern: "48 8B 59 08 48 8B 3D ?? ?? ?? ?? 31 ED 48 89 CE", pick: Pick::Rel { disp: 7, end: 11 } },
        Sig { scope: Scope::Code, pattern: "C5 F8 29 BC 24 ?? ?? ?? ?? C5 F8 29 74 24 ?? 48 8B 1D ?? ?? ?? ?? 48 85 DB", pick: Pick::Rel { disp: 18, end: 22 } },
    ]),
    func("ENTITY_OF", 0x50ab0d0, "money", &[
        Sig { scope: Scope::Code, pattern: "E8 ?? ?? ?? ?? 48 85 C0 74 ?? 81 78 0C 00 21 21 A1", pick: Pick::Rel { disp: 1, end: 5 } },
        Sig { scope: Scope::Code, pattern: "31 F6 EB ?? 48 8B 05 ?? ?? ?? ?? 48 85 C0 74 ?? 8B 88 9C 00 00 00 E8 ?? ?? ?? ??", pick: Pick::Rel { disp: 23, end: 27 } },
    ]),
    func("BUCKET_COUNT", 0xb1ef00, "money", &[
        Sig { scope: Scope::Code, pattern: "56 57 53 48 81 EC A0 00 00 00 48 89 CE 89 54 24 ??", pick: Pick::At(0) },
        Sig { scope: Scope::Code, pattern: "E8 ?? ?? ?? ?? EB ?? 8B 46 24 85 C0 0F 98 C1 39 C7", pick: Pick::Rel { disp: 1, end: 5 } },
    ]),
    func("BANK_FIGURE", 0xb7c910, "money", &[
        Sig { scope: Scope::Code, pattern: "48 8B 44 24 ?? 48 8B 48 50 E8 ?? ?? ?? ?? E8 ?? ?? ?? ?? 48 89 C6", pick: Pick::Rel { disp: 15, end: 19 } },
        Sig { scope: Scope::Code, pattern: "E8 ?? ?? ?? ?? 48 89 C7 E8 ?? ?? ?? ?? 48 89 C3 E8 ?? ?? ?? ?? 49 89 C6", pick: Pick::Rel { disp: 1, end: 5 } },
    ]),
    // The rows' names from the title's text (shopnames.rs).
    func("TEXT_MAKE", 0x3756d50, "names", &[
        Sig { scope: Scope::Code, pattern: "41 89 C0 C7 44 24 ?? 00 00 00 00 C6 44 24 ?? 00 E8 ?? ?? ?? ??", pick: Pick::Rel { disp: 17, end: 21 } },
        Sig { scope: Scope::Code, pattern: "56 57 48 83 EC 48 48 89 CE 8B 8C 24 ?? ?? ?? ??", pick: Pick::At(0) },
    ]),
    func("TEXT_GET", 0x100b8d0, "names", &[
        Sig { scope: Scope::Code, pattern: "56 57 53 48 83 EC 20 48 8D 3D ?? ?? ?? ?? 48 89 CE 89 D3 48 89 F9 E8 ?? ?? ?? ?? 48 89 F1 89 DA E8 ?? ?? ?? ?? 48 89 F9 48 89 C6", pick: Pick::At(0) },
    ]),
    func("TEXT_RELEASE", 0x11e2830, "names", &[
        Sig { scope: Scope::Code, pattern: "56 48 83 EC 20 48 89 CE 48 8D 0D ?? ?? ?? ?? E8 ?? ?? ?? ?? 66 F0 FF 4E 08", pick: Pick::At(0) },
        Sig { scope: Scope::Code, pattern: "49 8B 4F 08 48 85 C9 74 ?? E8 ?? ?? ?? ?? 8B 7C 24 ??", pick: Pick::Rel { disp: 10, end: 14 } },
    ]),
    vtable("LABEL_VTABLE", 0x6501920, "names", &[
        Sig { scope: Scope::Code, pattern: "48 8D 05 ?? ?? ?? ?? 48 8D 4E 20 C5 F8 57 C0 49 BC 00 00 00 00 FF FF FF FF", pick: Pick::Rel { disp: 3, end: 7 } },
        Sig { scope: Scope::Code, pattern: "E8 ?? ?? ?? ?? 48 8D 05 ?? ?? ?? ?? B9 FF FF FF FF C5 F8 57 C0 48 89 06", pick: Pick::Rel { disp: 8, end: 12 } },
    ]),
    // The blip pool (shopmap.rs) and the door table (shopgoto.rs).
    global("BLIP_POOL", 0x7bc6828, "map", &[
        Sig { scope: Scope::Code, pattern: "4C 8B 35 ?? ?? ?? ?? 49 8B 56 28 89 D9 49 8B 3E", pick: Pick::Rel { disp: 3, end: 7 } },
        Sig { scope: Scope::Code, pattern: "4C 8B 3D ?? ?? ?? ?? 41 C7 46 1C 00 0D 00 00 C4 C1 78 29 46 20", pick: Pick::Rel { disp: 3, end: 7 } },
    ]),
    global("DOOR_TABLE", 0x7c22880, "goto", &[
        Sig { scope: Scope::Code, pattern: "C1 EB 07 C5 F9 6E C7 C4 E2 79 78 F0 8B 05 ?? ?? ?? ??", pick: Pick::Rel { disp: 14, end: 18 } },
    ]),
    // Test probes of the save queue (shopprobe.rs).
    global("SAVE_STATE", 0xabb75a0, "probe", &[
        Sig { scope: Scope::Code, pattern: "0F 94 C0 08 C8 75 ?? 8B 53 10 48 8B 0D ?? ?? ?? ??", pick: Pick::Rel { disp: 13, end: 17 } },
        Sig { scope: Scope::Code, pattern: "48 8B 0D ?? ?? ?? ?? 48 89 C6 E8 ?? ?? ?? ?? 48 89 C1 48 89 F0", pick: Pick::Rel { disp: 3, end: 7 } },
    ]),
    global("SAVE_RING", 0x78ccca0, "probe", &[
        Sig { scope: Scope::Code, pattern: "48 8D 3D ?? ?? ?? ?? 89 C1 FF C1 48 63 C9 48 69 C9 AB AA AA 2A", pick: Pick::Rel { disp: 3, end: 7 } },
        Sig { scope: Scope::Code, pattern: "48 8D 05 ?? ?? ?? ?? FF C1 83 F9 18 0F 45 D1 48 63 CA", pick: Pick::Rel { disp: 3, end: 7 } },
    ]),
    global("SAVE_RING_INDEX", 0x78ccd60, "probe", &[
        Sig { scope: Scope::Code, pattern: "C7 47 08 01 00 00 00 7D ?? 8B 15 ?? ?? ?? ?? 45 31 C0", pick: Pick::Rel { disp: 11, end: 15 } },
    ]),
    global("SAVE_RING_COUNT", 0x78ccd68, "probe", &[
        Sig { scope: Scope::Code, pattern: "48 83 EC 28 48 8D 0D ?? ?? ?? ?? E8 ?? ?? ?? ?? 8B 35 ?? ?? ?? ?? 85 F6 7F ??", pick: Pick::Rel { disp: 18, end: 22 } },
        Sig { scope: Scope::Code, pattern: "83 3D ?? ?? ?? ?? 00 0F 84 ?? ?? ?? ?? B0 01 C3 80 3D ?? ?? ?? ?? 00 B0 01", pick: Pick::Rel { disp: 2, end: 7 } },
    ]),
    global("SAVE_SLOT0", 0x78b26c0, "probe", &[
        Sig { scope: Scope::Code, pattern: "48 B8 00 00 00 00 18 00 00 00 48 89 0D ?? ?? ?? ??", pick: Pick::Rel { disp: 13, end: 17 } },
    ]),
    global("SAVE_SLOT1", 0x78b26e0, "probe", &[
        Sig { scope: Scope::Code, pattern: "48 B8 00 00 00 00 18 00 00 00 48 89 0D ?? ?? ?? ?? 48 89 0D ?? ?? ?? ??", pick: Pick::Rel { disp: 20, end: 24 } },
    ]),
    global("SAVE_SLOT2", 0x78b2730, "probe", &[
        Sig { scope: Scope::Code, pattern: "48 B8 00 00 00 00 0F 00 00 00 48 89 0D ?? ?? ?? ??", pick: Pick::Rel { disp: 13, end: 17 } },
    ]),
    global("SAVE_SLOT3", 0x78b2748, "probe", &[
        Sig { scope: Scope::Code, pattern: "48 B8 00 00 00 00 0F 00 00 00 48 89 0D ?? ?? ?? ?? 48 89 0D ?? ?? ?? ??", pick: Pick::Rel { disp: 20, end: 24 } },
    ]),
    global("SAVE_SLOT_POINTER0", 0x78b2680, "probe", &[
        Sig { scope: Scope::Code, pattern: "C5 F8 11 40 08 48 8D 0D ?? ?? ?? ?? 48 89 05 ?? ?? ?? ?? E8 ?? ?? ?? ??", pick: Pick::Rel { disp: 15, end: 19 } },
    ]),
    global("SAVE_SLOT_POINTER1", 0x78b2688, "probe", &[
        Sig { scope: Scope::Code, pattern: "48 89 05 ?? ?? ?? ?? 48 B8 00 00 00 00 11 00 00 00", pick: Pick::Rel { disp: 3, end: 7 } },
    ]),
    // A request-kind check, patched only in the test build larp-pm-kinds1.
    func("KIND_CHECK", 0x3ea4b70, "probe", &[
        Sig { scope: Scope::Code, pattern: "48 83 EC 28 89 CA B1 01 E8 ?? ?? ?? ?? 34 01 48 83 C4 28", pick: Pick::At(0) },
        Sig { scope: Scope::Code, pattern: "48 8B 43 28 48 89 47 10 8B 4F F8 E8 ?? ?? ?? ??", pick: Pick::Rel { disp: 12, end: 16 } },
    ]),
    // Furnished rooms (branch phone-mod-interiors, shoprooms.rs).
    func("TASK_PIN", 0x381a110, "rooms", &[
        Sig { scope: Scope::Code, pattern: "41 57 41 56 41 54 56 57 53 48 83 EC 38 48 89 D7 8B 05 ?? ?? ?? ??", pick: Pick::At(0) },
        Sig { scope: Scope::Code, pattern: "E8 ?? ?? ?? ?? 83 BF 24 0A 00 00 00 0F 84 ?? ?? ?? ?? 8B 8F 28 0A 00 00", pick: Pick::Rel { disp: 1, end: 5 } },
    ]),
    func("TASK_UNPIN", 0x205d410, "rooms", &[
        Sig { scope: Scope::Code, pattern: "41 57 41 56 41 54 56 57 53 48 83 EC 28 83 39 00 48 89 CE", pick: Pick::At(0) },
        Sig { scope: Scope::Code, pattern: "48 89 F9 E8 ?? ?? ?? ?? E9 ?? ?? ?? ?? 48 8D 8E 24 0A 00 00", pick: Pick::Rel { disp: 4, end: 8 } },
    ]),
    func("ENTITY_HANDLE", 0x2a6520, "rooms", &[
        Sig { scope: Scope::Code, pattern: "41 56 56 57 53 48 83 EC 38 C5 F8 57 C0 48 89 D6", pick: Pick::At(0) },
        Sig { scope: Scope::Code, pattern: "C5 FA 11 47 10 E8 ?? ?? ?? ?? 48 8B 35 ?? ?? ?? ?? 48 8D 5C 24 ??", pick: Pick::Rel { disp: 6, end: 10 } },
    ]),
    global("PED_POOL", 0xabb6918, "rooms", &[
        Sig { scope: Scope::Code, pattern: "41 8B 46 4C 48 3D FF FF 01 00 74 ?? 48 8B 0D ?? ?? ?? ??", pick: Pick::Rel { disp: 15, end: 19 } },
        Sig { scope: Scope::Code, pattern: "EB ?? 8B 88 60 06 00 00 48 81 F9 FF FF 01 00 74 ?? 48 8B 05 ?? ?? ?? ??", pick: Pick::Rel { disp: 20, end: 24 } },
    ]),
    global("OBJECT_POOL", 0xabbe2e8, "rooms", &[
        Sig { scope: Scope::Code, pattern: "73 ?? 81 FA FF FF 01 00 74 ?? 48 8B 0D ?? ?? ?? ?? 89 D0", pick: Pick::Rel { disp: 13, end: 17 } },
        Sig { scope: Scope::Code, pattern: "31 D2 EB ?? 8B 50 18 48 81 FA FF FF 01 00 74 ?? 48 8B 05 ?? ?? ?? ??", pick: Pick::Rel { disp: 19, end: 23 } },
    ]),
    global("GLOBAL_TYPES", 0xabc3cb0, "rooms", &[
        Sig { scope: Scope::Code, pattern: "48 8D 0D ?? ?? ?? ?? 48 01 C1 48 39 F1 0F 94 C0", pick: Pick::Rel { disp: 3, end: 7 } },
        Sig { scope: Scope::Code, pattern: "48 8D 0D ?? ?? ?? ?? 48 01 C1 48 89 F2 48 83 E2 F8", pick: Pick::Rel { disp: 3, end: 7 } },
    ]),
    global("INTERIOR_POOL", 0x9e576c8, "rooms", &[
        Sig { scope: Scope::Code, pattern: "48 89 3C C8 48 89 F8 31 D2 48 8B 0D ?? ?? ?? ??", pick: Pick::Rel { disp: 12, end: 16 } },
        Sig { scope: Scope::Code, pattern: "48 8B 15 ?? ?? ?? ?? 4C 89 F0 0F BF CB 45 31 FF", pick: Pick::Rel { disp: 3, end: 7 } },
    ]),
    vtable("THREAD_VTABLE_BASE", 0x654fd20, "rooms", &[
        Sig { scope: Scope::Code, pattern: "4C 8D 1D ?? ?? ?? ?? C5 F8 57 C0 45 89 CE 48 89 56 08", pick: Pick::Rel { disp: 3, end: 7 } },
        Sig { scope: Scope::Code, pattern: "48 8D 05 ?? ?? ?? ?? 48 89 CE 48 89 01 48 8B 49 40 E8 ?? ?? ?? ??", pick: Pick::Rel { disp: 3, end: 7 } },
    ]),
    vtable("THREAD_VTABLE_STORY", 0x6560430, "rooms", &[
        Sig { scope: Scope::Code, pattern: "48 8D 05 ?? ?? ?? ?? 48 89 F9 48 89 07 E8 ?? ?? ?? ?? C5 F8 57 C0", pick: Pick::Rel { disp: 3, end: 7 } },
    ]),
    vtable("THREAD_VTABLE_POOLED", 0x654fde0, "rooms", &[
        Sig { scope: Scope::Code, pattern: "48 8D 05 ?? ?? ?? ?? 48 89 06 48 89 F0 48 83 C4 48 5B", pick: Pick::Rel { disp: 3, end: 7 } },
        Sig { scope: Scope::Code, pattern: "48 8D 05 ?? ?? ?? ?? 48 89 CE 48 89 01 48 8B 49 38 48 85 C9 74 ?? E8 ?? ?? ?? ?? 48 8B 4E 30", pick: Pick::Rel { disp: 3, end: 7 } },
    ]),
    // Catalogue photos (branch phone-mod-app, shopphotos.rs).
    func("SCRIPT_OWNER", 0x4f61e80, "photos", &[
        Sig { scope: Scope::Code, pattern: "C6 40 08 01 48 8D 74 24 ?? 48 89 F1 E8 ?? ?? ?? ??", pick: Pick::Rel { disp: 13, end: 17 } },
    ]),
    // The PandaMart app in the phone's home grid (branch phone-mod-app,
    // phonegrid.rs): the script heap's allocator and array store, the UI's
    // field and append notices; the widget messages and the focus message
    // tables (LARP_SHOP_PHONE_FOCUS, a test).
    func("SCRIPT_NEW", 0x7cd470, "phone", &[
        Sig { scope: Scope::Code, pattern: "56 57 53 48 83 EC 30 48 8D 5C 24 ?? 48 89 CE 48 89 D7 48 89 D1 4C 8D 44 24 ??", pick: Pick::At(0) },
        Sig { scope: Scope::Code, pattern: "48 89 CF E8 ?? ?? ?? ?? F6 43 6C 01 44 0F B7 43 70", pick: Pick::Rel { disp: 4, end: 8 } },
    ]),
    // A leaf function without unwind data; its one call site ends in padding.
    func("ARRAY_STORE", 0x3dfdbb0, "phone", &[
        Sig { scope: Scope::Code, pattern: "4C 8B 40 10 8B 50 08 48 8B 08 E9 ?? ?? ?? ?? CC", pick: Pick::Rel { disp: 11, end: 15 } },
    ]),
    func("FIELD_NOTIFY", 0x1517f10, "phone", &[
        Sig { scope: Scope::Native(0x635b9dbec306df1d), pattern: "E8 ?? ?? ?? ?? 48 89 F9 48 83 C4 28", pick: Pick::Rel { disp: 1, end: 5 } },
        Sig { scope: Scope::Code, pattern: "56 57 53 48 83 EC 30 48 89 CE E8 ?? ?? ?? ?? 48 8D 5C 24 ?? 48 89 C7 48 89 D9 E8 ?? ?? ?? ?? 48 89 F9 48 89 F2 49 89 D8 41 B9 02 00 00 00", pick: Pick::At(0) },
    ]),
    func("APPENDED_NOTIFY", 0x44d1310, "phone", &[
        Sig { scope: Scope::Native(0xbda2d65cb47b15be), pattern: "E8 ?? ?? ?? ?? 48 89 F9 48 83 C4 28", pick: Pick::Rel { disp: 1, end: 5 } },
        Sig { scope: Scope::Code, pattern: "56 57 53 48 83 EC 60 48 8D 54 24 ?? 48 C7 02 00 00 00 00 E8 ?? ?? ?? ?? 85 C0 75 ?? 48 83 C4 60 5B 5F 5E C3 48 8D 74 24 ?? 89 C7 48 89 F1 E8 ?? ?? ?? ?? 48 8B 44 24 ?? 48 B9 01 00 00 00 FF FF FF FF", pick: Pick::At(0) },
    ]),
    func("WIDGET_SEND", 0x591110, "phone", &[
        Sig { scope: Scope::Code, pattern: "56 57 48 83 EC 28 48 8B 01 48 89 D6 48 89 CF FF 90 80 00 00 00", pick: Pick::At(0) },
        Sig { scope: Scope::Code, pattern: "40 88 6B 10 E8 ?? ?? ?? ?? 48 8B 4E 70 48 89 DA", pick: Pick::Rel { disp: 5, end: 9 } },
    ]),
    vtable("FOCUS_GAINED", 0x6317300, "phone", &[
        Sig { scope: Scope::Code, pattern: "48 89 F2 48 89 F9 E8 ?? ?? ?? ?? 48 8D 05 ?? ?? ?? ?? 48 89 F1 48 89 FA 48 89 07 E8 ?? ?? ?? ??", pick: Pick::Rel { disp: 14, end: 18 } },
        Sig { scope: Scope::Code, pattern: "48 8D 05 ?? ?? ?? ?? 48 89 06 EB ?? E8 ?? ?? ?? ?? 48 8D 05 ?? ?? ?? ?? 48 89 06", pick: Pick::Rel { disp: 3, end: 7 } },
    ]),
    vtable("FOCUS_LOST", 0x6317340, "phone", &[
        Sig { scope: Scope::Code, pattern: "48 8D 05 ?? ?? ?? ?? 48 89 F1 48 89 FA 48 89 07 88 5F 10", pick: Pick::Rel { disp: 3, end: 7 } },
        Sig { scope: Scope::Code, pattern: "48 8D 05 ?? ?? ?? ?? 48 89 06 C6 46 10 00 48 89 F9", pick: Pick::Rel { disp: 3, end: 7 } },
    ]),
    // On-screen prompts (branch phone-mod-hud, shophud.rs).
    global("HANDLE_POOL", 0x98f84a0, "hud", &[
        Sig { scope: Scope::Code, pattern: "72 ?? 48 8B 15 ?? ?? ?? ?? 89 C8 C1 E8 08 4C 8B 42 28", pick: Pick::Rel { disp: 5, end: 9 } },
    ]),
    global("HUD_LOG", 0x9e24de8, "hud", &[
        Sig { scope: Scope::Code, pattern: "48 8D 8E 48 99 08 00 48 89 1D ?? ?? ?? ?? 48 89 1D ?? ?? ?? ??", pick: Pick::Rel { disp: 10, end: 14 } },
    ]),
    global("HUD_TABLE", 0x9e24fa0, "hud", &[
        Sig { scope: Scope::Code, pattern: "C3 CC CC CC CC CC CC CC CC CC 0F B7 15 ?? ?? ?? ?? 48 85 D2 74 ?? 4C 8B 05 ?? ?? ?? ??", pick: Pick::Rel { disp: 25, end: 29 } },
    ]),
    // The title's prompt types (shophudprobe.rs `types`, a test tool).
    global("PROMPT_TYPES", 0x99aaca0, "probe", &[
        Sig { scope: Scope::Code, pattern: "E9 ?? ?? ?? ?? 44 0F B7 05 ?? ?? ?? ?? 4D 85 C0 74 ?? 48 8B 15 ?? ?? ?? ??", pick: Pick::Rel { disp: 21, end: 25 } },
        Sig { scope: Scope::Code, pattern: "89 35 ?? ?? ?? ?? 48 89 35 ?? ?? ?? ?? 89 35 ?? ?? ?? ?? 40 88 2D ?? ?? ?? ?? E8 ?? ?? ?? ?? 48 8D 0D ?? ?? ?? ?? 48 89 35 ?? ?? ?? ??", pick: Pick::Rel { disp: 41, end: 45 } },
    ]),
    // The vehicle pool's owner pointer (shoprooms.rs vehicles_near: the HUD's
    // vehicle check, yacht deliveries; CptnTrainer's VEHICLE_POOL_RVA).
    global("VEHICLE_POOL_OWNER", 0xabbe8c8, "rooms", &[
        Sig { scope: Scope::Code, pattern: "8B 51 64 48 81 FA FF FF 01 00 74 ?? 48 8B 0D ?? ?? ?? ??", pick: Pick::Rel { disp: 15, end: 19 } },
        Sig { scope: Scope::Code, pattern: "8B 80 88 00 00 00 48 3D FF FF 01 00 74 ?? 48 8B 0D ?? ?? ?? ??", pick: Pick::Rel { disp: 17, end: 21 } },
    ]),
    // The title's table of entities registered with scripts (shoprooms.rs
    // script_pool: the 400-slot guard every spawner goes through).
    global("SCRIPT_ENTITIES", 0x7bc4fd8, "rooms", &[
        Sig { scope: Scope::Code, pattern: "0F 84 ?? ?? ?? ?? 48 8B 0D ?? ?? ?? ?? 40 8A AC 24 ?? ?? ?? ?? 49 B8 00 00 00 00 FF FF FF FF", pick: Pick::Rel { disp: 9, end: 13 } },
        Sig { scope: Scope::Code, pattern: "48 83 C1 08 89 D7 E8 ?? ?? ?? ?? 85 FF 0F 84 ?? ?? ?? ?? 48 8B 0D ?? ?? ?? ??", pick: Pick::Rel { disp: 22, end: 26 } },
    ]),
    // The garage dump tool (garages.rs, LARP_DATABASE_DUMP).
    global("GARAGE_LIST", 0xa9e90e8, "tools", &[
        Sig { scope: Scope::Code, pattern: "48 8B 0D ?? ?? ?? ?? 89 C0 48 8D 04 40 48 C1 E0 05", pick: Pick::Rel { disp: 3, end: 7 } },
        Sig { scope: Scope::Code, pattern: "48 8B 15 ?? ?? ?? ?? 48 01 F9 48 01 DA C5 F8 77", pick: Pick::Rel { disp: 3, end: 7 } },
    ]),
    global("GARAGE_COUNT", 0xa9e90f0, "tools", &[
        Sig { scope: Scope::Code, pattern: "66 83 3D ?? ?? ?? ?? 00 F6 D0 0F 95 C1 20 C8 48 83 C4 30", pick: Pick::Rel { disp: 3, end: 8 } },
        Sig { scope: Scope::Code, pattern: "0F B7 2D ?? ?? ?? ?? 89 E8 66 39 6E 22 0F 83 ?? ?? ?? ?? 44 0F B7 ED", pick: Pick::Rel { disp: 3, end: 7 } },
    ]),
    global("GARAGE_SAFEHOUSES", 0xa9e9104, "tools", &[
        Sig { scope: Scope::Code, pattern: "8B 2D ?? ?? ?? ?? 0F B7 46 12 39 C5 0F 86 ?? ?? ?? ?? 48 63 C5", pick: Pick::Rel { disp: 2, end: 6 } },
        Sig { scope: Scope::Code, pattern: "66 89 6E 12 48 89 5E 08 89 E8 8B 2D ?? ?? ?? ??", pick: Pick::Rel { disp: 12, end: 16 } },
    ]),
    global("GARAGE_STORED", 0xa9e9110, "tools", &[
        Sig { scope: Scope::Code, pattern: "48 8D 0D ?? ?? ?? ?? 48 89 05 ?? ?? ?? ?? 66 89 05 ?? ?? ?? ?? 66 89 05 ?? ?? ?? ??", pick: Pick::Rel { disp: 3, end: 7 } },
    ]),
];
