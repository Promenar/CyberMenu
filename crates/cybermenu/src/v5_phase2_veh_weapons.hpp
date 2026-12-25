// CyberMenu v5.0 Phase 2：载具持久化与武器强化原生引擎。
// 包含：
// 1. 载具追踪器剥离与上车自动剥离（参考 GPL-3.0 viper-mods/mod-vehicle-tracker-remover 与 affifuddin-hazam/persistent-cars）
// 2. 12 槽位持久化个人车库桥接（抓车、读取车位、防重叠安全屋/就近召唤、涂装与配件还原，参考 GPL-3.0 affifuddin-hazam/persistent-cars）
// 3. 真 3D 双持武器系统（左手实体武器对象、骨骼挂载与双手合握分离、准星弹道与枪口焰，参考 GPL-3.0 viper-mods/mod-dual-wield）
// 4. 全武器载具/摩托射击（20 处可逆函数钩子 + 4 处直调重定向 + 4 处空表守卫，仅作用于本地玩家，参考 GPL-3.0 viper-mods/mod-driveby-any-weapon）
// 5. 完美精准射击（0x00B1C870 散布函数与 0x0252AC0F 移动失准守卫可逆钩子，仅本地玩家生效、NPC 原版不变，参考 MIT garuspl/gta6-perfect-aim）
// 所有 1.0.2.1 (6AF783D4) 入口与 .text 补丁点均经实机 PE 字节序言与 FNV-1a 校验；功能关闭时完整还原原版字节与状态。
#pragma once

namespace v5_phase2 {

// ============================================================================
// 1. 冻结 C ABI 结构与标志位（与 Rust v5_garage.rs 逐字节一致）
// ============================================================================

constexpr std::uint32_t kFlagAutoStripTracker = 1u << 0;
constexpr std::uint32_t kFlagDualWield = 1u << 1;
constexpr std::uint32_t kFlagDrivebyAny = 1u << 2;
constexpr std::uint32_t kFlagPerfectAim = 1u << 3;

// reserved[76] 内的 GTA VI 扩展负载头（魔数 "V6G2" + 64 位模型哈希高 32 位 + 最多 16 个载具配件哈希）
constexpr std::uint32_t kGarageExtMagic = 0x56364732u;
constexpr std::uint32_t kGarageMaxExtParts = 16u;

struct V5GarageVehicleRecord {
    std::uint32_t model_hash;
    std::int32_t primary_color;
    std::int32_t secondary_color;
    std::int32_t pearl_color;
    std::int32_t wheel_color;
    std::int32_t wheel_type;
    std::int32_t window_tint;
    std::int32_t livery;
    std::int32_t plate_index;
    std::uint8_t custom_primary_rgb[3];
    std::uint8_t has_custom_primary;
    std::uint8_t custom_secondary_rgb[3];
    std::uint8_t has_custom_secondary;
    std::uint8_t neon_rgb[3];
    std::uint8_t neon_mask;
    std::uint8_t is_bike;
    std::uint8_t turbo;
    std::uint8_t xenon;
    std::uint8_t bulletproof_tires;
    std::int8_t mods[48];
    float slot_x;
    float slot_y;
    float slot_z;
    float slot_heading;
    char plate[16];
    char display_name[48];
    std::uint8_t reserved[76];
};
static_assert(sizeof(V5GarageVehicleRecord) == 256, "V5GarageVehicleRecord must be 256 bytes");
static_assert(offsetof(V5GarageVehicleRecord, custom_primary_rgb) == 36, "custom_primary_rgb offset mismatch");
static_assert(offsetof(V5GarageVehicleRecord, mods) == 52, "mods offset mismatch");
static_assert(offsetof(V5GarageVehicleRecord, slot_x) == 100, "slot_x offset mismatch");
static_assert(offsetof(V5GarageVehicleRecord, plate) == 116, "plate offset mismatch");
static_assert(offsetof(V5GarageVehicleRecord, display_name) == 132, "display_name offset mismatch");
static_assert(offsetof(V5GarageVehicleRecord, reserved) == 180, "reserved offset mismatch");

struct V5Phase2StatusOut {
    std::uint32_t dual_wield_active;
    std::uint32_t dual_wield_shots;
    std::uint32_t driveby_hook_installed;
    std::uint32_t perfect_aim_hook_installed;
    std::uint32_t trackers_stripped;
    std::uint32_t last_cmd_seq;
    std::int32_t last_cmd_status;
    std::uint32_t active_garage_spawned;
};
static_assert(sizeof(V5Phase2StatusOut) == 32, "V5Phase2StatusOut must be 32 bytes");

// ============================================================================
// 2. 经 game_scarlett_master.exe (1.0.2.1 / 6AF783D4) 实机 PE 核验的入口
// ============================================================================

// 2.1 追踪器剥离与载具所有权/防盗原生入口（32B FNV-1a）
constexpr GameEntry fn_cmd_set_entity_can_be_stolen{0x03C1ABA0, 0x81B844D35F5A50E3ull};
constexpr GameEntry fn_set_vehicle_is_stolen{0x04A93AF0, 0xEF36072C7B4B3EE5ull};
constexpr GameEntry fn_is_vehicle_stolen{0x04A8A8A0, 0xE0C97CC0F2D52DE9ull};
constexpr GameEntry fn_set_vehicle_has_been_owned{0x04A935A0, 0xC06F0B89ADEC12D4ull};
constexpr GameEntry fn_set_vehicle_infl_wanted{0x04A93970, 0x175327911CB92784ull};
constexpr GameEntry fn_set_vehicle_alarm{0x04A91BA0, 0x4A5B09EC9E34C31Cull};
constexpr GameEntry fn_is_vehicle_alarm_act{0x04A89C70, 0x7E360349D3482261ull};
constexpr GameEntry fn_set_vehicle_undriveable{0x04A94DA0, 0x729FD30D53387BAEull};
constexpr GameEntry fn_stop_bringing_halt{0x04A958C0, 0x9A2EEABA3BE24F69ull};
constexpr GameEntry fn_set_vehicle_doors_locked{0x04A92FE0, 0xE22370FBABECB87Bull};
constexpr GameEntry fn_set_doors_locked_all{0x04A92EF0, 0x56DB6181FA257C06ull};
constexpr GameEntry fn_set_dont_allow_enter{0x04A8F050, 0x3A940AF3290E5F34ull};
constexpr GameEntry fn_set_vehicle_engine_on{0x04A93160, 0xF030671CC16B3C44ull};
constexpr GameEntry fn_get_vehicle_engine_hp{0x04A865D0, 0xBA074F240F40FF4Bull};
constexpr GameEntry fn_set_vehicle_engine_hp{0x04A93100, 0xF58A2A6174E13BEBull};
constexpr GameEntry fn_set_considered_by_player{0x04A93A30, 0xAE23BBA15DD8F5ECull};
constexpr GameEntry fn_set_can_save_in_garage{0x04A92510, 0x4C8879A1F13A6481ull};
constexpr GameEntry fn_set_needs_hotwired{0x04A93EA0, 0x320A660B622EC9FCull};
constexpr GameEntry fn_cmd_clear_immob_b{0x04A93F00, 0x5B27C547C21A7AEDull};
constexpr GameEntry fn_set_not_stealable_amb{0x04A93FC0, 0x0F77EF9793C9DF0Cull};
constexpr GameEntry fn_get_blip_from_entity{0x044CC350, 0x65A6224524DE5393ull};
constexpr GameEntry fn_clear_blip{0x044BCF00, 0x0EB85A1F247A1FDBull};
constexpr GameEntry fn_decor_remove{0x03CDA720, 0xD8763CECF7527CD0ull};

// 2.2 车库捕获、流式生成、涂装/配件/防爆胎与落地修正入口（32B FNV-1a）
constexpr GameEntry fn_create_vehicle{0x04ABE250, 0xB6AC9FA1610A11AEull};
constexpr GameEntry fn_vehicle_of{0x00D35050, 0x8942C5D3783B5580ull};
constexpr GameEntry fn_part_holder{0x04E681D0, 0x5B0596E1736D403Aull};
constexpr GameEntry fn_veh_appearance_comp{0x04E68150, 0x186607A27650FE42ull};
constexpr GameEntry fn_veh_parts_comp{0x04E9DBE0, 0xEEA856E1C9698921ull};
constexpr GameEntry fn_remove_part{0x03D1E200, 0x76354DB2C63DE180ull};
constexpr GameEntry fn_add_part{0x03D1E490, 0x74A18B69C4FE6BA7ull};
constexpr GameEntry fn_rebuild_lights{0x03D40780, 0x7B093507685E8CA8ull};
constexpr GameEntry fn_entity_shader_params{0x04F56F90, 0x8B72C348B29F488Cull};
constexpr GameEntry fn_veh_model_hash_at{0x04AAC670, 0x99E9408F6B5CCD24ull};
constexpr GameEntry fn_place_on_ground{0x03C0FBB0, 0xFC4105B4085406FBull};
constexpr GameEntry fn_activate_physics{0x044FBB70, 0xC63E5DF882CDD3B9ull};
constexpr GameEntry fn_get_entity_coords{0x03C09D00, 0x87158F9878A2E0BAull};
constexpr GameEntry fn_get_entity_heading{0x03C09ED0, 0xD2A498F56ABE1E3Bull};
constexpr GameEntry fn_set_coords_and_heading{0x03C135B0, 0x1CA1F1D3086C6644ull};
constexpr GameEntry fn_get_entity_model{0x03C0A460, 0xD5E09F4A55CB1929ull};
constexpr GameEntry fn_is_model_valid{0x0445F9B0, 0xA163EA7BB728D40Dull};
constexpr GameEntry fn_is_model_a_vehicle{0x04460540, 0x2653FFC02CB678D5ull};
constexpr GameEntry fn_request_model{0x04461060, 0xB7617BA1242E0D6Bull};
constexpr GameEntry fn_has_model_loaded{0x044695E0, 0xF9BDDFAD45F55560ull};
constexpr GameEntry fn_release_model{0x04460770, 0x6D7763EC8FEFD80Bull};
constexpr GameEntry fn_request_collision{0x0445C680, 0x745A59A1DCF455D5ull};
constexpr GameEntry fn_get_ground_z{0x03E85910, 0x3E1707A7AAE0B147ull};
constexpr GameEntry fn_get_entity_rotation{0x03C0A7B0, 0x4AB548128FD4AC8Dull};
constexpr GameEntry fn_set_entity_rotation{0x03C14D00, 0xF3AD40167B5172FBull};
constexpr GameEntry fn_set_vehicle_tint_rgb{0x04A90010, 0x31B3D2F599DB40F3ull};
constexpr GameEntry fn_set_tyres_can_burst{0x04A94D40, 0x448A2C62335DB3AEull};
constexpr GameEntry fn_get_tyres_can_burst{0x04A872B0, 0xEF50072243E10331ull};
constexpr GameEntry fn_get_wheel_count{0x04A87440, 0x992A9818343948FEull};

// 2.3 双持 3D 武器与粒子/弹道/输入入口（32B FNV-1a）
constexpr GameEntry fn_equip_comp{0x050E1520, 0x5664A018DDC9DBEAull};
constexpr GameEntry fn_obj_params_init{0x0068DE80, 0x25929DECCB49A917ull};
constexpr GameEntry fn_obj_params_from_wdesc{0x02552420, 0x2408E18206773361ull};
constexpr GameEntry fn_obj_create_async{0x01276FA0, 0xF17C12B7857CCC83ull};
constexpr GameEntry fn_obj_get_cweapon{0x0523F870, 0x0A89C45DC6B2633Aull};
constexpr GameEntry fn_obj_destroy{0x024E6C40, 0x719316F6DF8DBB34ull};
constexpr GameEntry fn_shoot_ignore_entity{0x03E843B0, 0xA41396F4FC40E8D6ull};
constexpr GameEntry fn_shoot_basic{0x03E844A0, 0x25B0E7E9D897DBFAull};
constexpr GameEntry fn_attach_entity_to_entity{0x03C05B90, 0xDCA387EB5EBD14CFull};
constexpr GameEntry fn_detach_entity{0x03C071E0, 0x2092E87BF522FF36ull};
constexpr GameEntry fn_set_entity_collision{0x03C134D0, 0x6832A41A6F05B37Cull};
constexpr GameEntry fn_get_entity_local_bbox{0x03C0A2B0, 0xCB85E8DF3766645Eull};
constexpr GameEntry fn_ptfx_trigger{0x029849E0, 0x7B9F44A2F1F377F2ull};
constexpr GameEntry fn_is_control_pressed{0x04BCF600, 0x9E22DFF6C796AA7Bull};
constexpr GameEntry fn_is_control_just_pressed{0x04BCF540, 0x5896910FF97F5268ull};
constexpr GameEntry fn_get_control_normal{0x04BCA980, 0x93DC14BD95B1AB09ull};
constexpr GameEntry fn_set_current_ped_weapon{0x04A8ECA0, 0x954249B9BC6346BEull};
constexpr GameEntry fn_get_ped_ammo_type{0x04A825F0, 0xA73B3B591FDA1AA7ull};

// 2.4 全武器载具射击与完美瞄准内部辅助入口（32B FNV-1a）
constexpr GameEntry fn_comp71{0x04DD7540, 0x741087A281E6E12Full};
constexpr GameEntry fn_ped_intel{0x04F3A1D0, 0xB8B2C1D3D0167243ull};
constexpr GameEntry fn_ped_driveby_comp{0x04D9F7C0, 0x8E2944C2A3CA608Cull};
constexpr GameEntry fn_driveby_state_flag{0x05272F60, 0xEB30DB3C1F20D8A1ull};
constexpr GameEntry fn_ped_block_flag{0x0098B620, 0x2C062EA9F1BCE4C2ull};
constexpr GameEntry fn_weapon_has_flag{0x050E1330, 0x59EE9A5322B115F1ull};
constexpr GameEntry fn_ped_player_info{0x04DA6540, 0x13407AE23913831Eull};
constexpr GameEntry fn_equipped_anim_info{0x04EDCC30, 0x3E1DEFC7B27E997Dull};
constexpr GameEntry fn_table_driveby{0x051E0E80, 0xE9C37CA57306B9D8ull};
constexpr GameEntry fn_layout_lookup{0x051E0DB0, 0x33DA76DC3A767CC9ull};

// 2.5 数据段与常量偏移（均由 6AF783D4 代码引用锚定）
constexpr std::uintptr_t rva_object_pool = 0x0ABBE2E8;
constexpr std::uintptr_t rva_vehicle_model_pool = 0x0A4B9C40;
constexpr std::uintptr_t rva_layout_mgr = 0x09FEFB08;
constexpr std::uintptr_t rva_layout_pool_base = 0x0AB83EC0;
constexpr std::uintptr_t rva_ptfx_lists = 0x07BBC050;
constexpr std::uintptr_t rva_ptfx_lists_used = 0x07BBBC00;
constexpr std::uintptr_t rva_ptfx_lists_disabled = 0x07BBBC20;
constexpr std::uintptr_t rva_ptfx_list_slots = 0x07BBB9E0;

constexpr std::uintptr_t rva_ptfx_lists_read = 0x02983BD6;
constexpr std::uint64_t hash_ptfx_lists_read = 0x348E536200EEDA1Aull;
constexpr std::uintptr_t rva_ptfx_mask_read = 0x055B39D9;
constexpr std::uint64_t hash_ptfx_mask_read = 0x752173B0B23E5AC1ull;
constexpr std::uintptr_t rva_object_pool_read = 0x01D32E49;
constexpr std::uint64_t hash_object_pool_read = 0x5160B6E7473200B7ull;

constexpr std::uint32_t kBoneLHand = 0xA49BBD43u;
constexpr std::uint32_t kBoneRHand = 0xB35ABA83u;
constexpr std::int32_t kDecorNoServiceTag = 1263317045;
constexpr std::size_t kVehTintOffset = 0x154;
constexpr std::size_t kWeaponMgrLastFiredMs = 0x1848;
constexpr std::size_t kC25CurrentRight = 0x88;
constexpr std::size_t kCWeaponDescOffset = 0x28;
constexpr std::size_t kDescCompCapOffset = 0x18;
constexpr std::size_t kDescCompCountOffset = 0x1C;
constexpr std::size_t kDescMinSize = 0x198;

// 2.6 Perfect Aim 实机核验序言与补丁点
constexpr std::uintptr_t rva_pa_accuracy = 0x00B1C870;
constexpr std::size_t kPaAccuracyLen = 18;
constexpr std::uint8_t kPaAccuracyPrologue[kPaAccuracyLen]{
    0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0x88,
    0x00, 0x00, 0x00, 0xC5, 0xF8, 0x29, 0x74, 0x24, 0x70,
};
constexpr std::uint64_t hash_pa_accuracy_32 = 0xA57E23C3F117BEFCull;

constexpr std::uintptr_t rva_pa_move_miss = 0x0252AC0F;
constexpr std::uintptr_t rva_pa_move_miss_resume = 0x02528EB9;
constexpr std::size_t kPaMoveMissLen = 12;
constexpr std::uint8_t kPaMoveMissStock[kPaMoveMissLen]{
    0xC6, 0x87, 0xB4, 0x01, 0x00, 0x00, 0x01,
    0xE9, 0x9E, 0xE2, 0xFF, 0xFF,
};
constexpr std::uint64_t hash_pa_move_miss_32 = 0xF6D4CB13F5E5C84Bull;

// 2.7 Drive-By Any Weapon 20 处函数序言 + 4 处直调点 + 4 处空表守卫
constexpr std::uint32_t kPistolAnimKey = 0xDF1F5308u;
constexpr std::uint32_t kWeaponFlagFirearm = 0x19u;
constexpr std::uint32_t kPedBlockFlagHash = 0x981F195Bu;
constexpr std::uint32_t kDriveByInvalidLayout = 0x438ACF8Cu;
constexpr std::uint32_t kLayoutStdSeat = 0x579FFAC8u;
constexpr std::uint32_t kLayoutMode2Seat = 0x9B59E553u;
constexpr std::uint32_t kLayoutMode3Seat = 0x77F4B616u;
constexpr std::uint32_t kComp71InVehicle = 0x20u;
constexpr std::uint32_t kComp71OnMount = 0x800u;

constexpr std::uintptr_t rva_db_lookup = 0x009C9560;
constexpr std::uint8_t kDbLookupSig[19]{0x41,0x57,0x41,0x56,0x41,0x55,0x41,0x54,0x56,0x57,0x55,0x53,0x48,0x81,0xEC,0x48,0x01,0x00,0x00};
constexpr std::uint64_t hash_db_lookup_32 = 0x009E35ABCC48C04Dull;

constexpr std::uintptr_t rva_db_seat_clips = 0x01466E70;
constexpr std::uint8_t kDbSeatClipsSig[17]{0x41,0x57,0x41,0x56,0x41,0x54,0x56,0x57,0x55,0x53,0x48,0x81,0xEC,0x80,0x01,0x00,0x00};
constexpr std::uint64_t hash_db_seat_clips_32 = 0xF34C2B4CDFF41DA6ull;

constexpr std::uintptr_t rva_db_seat_driveby = 0x051E0D00;
constexpr std::uint8_t kDbSeatDrivebySig[16]{0x41,0x56,0x56,0x57,0x55,0x53,0x48,0x83,0xEC,0x20,0x8B,0xA9,0x9C,0x00,0x00,0x00};
constexpr std::uint64_t hash_db_seat_driveby_32 = 0xE06CF27BAC4F7430ull;

constexpr std::uintptr_t rva_db_seat_allowlist = 0x0385A970;
constexpr std::uint8_t kDbSeatAllowlistSig[19]{0x48,0x83,0xEC,0x48,0x49,0xBA,0x07,0x00,0x00,0x00,0x07,0x00,0x00,0x00,0x48,0x8D,0x44,0x24,0x24};
constexpr std::uint64_t hash_db_seat_allowlist_32 = 0x9927DD7109472EA3ull;

constexpr std::uintptr_t rva_db_usable_gun = 0x0158F000;
constexpr std::uint8_t kDbUsableGunSig[20]{0x41,0x57,0x41,0x56,0x41,0x54,0x56,0x57,0x55,0x53,0x48,0x83,0xEC,0x20,0x8B,0xB1,0x9C,0x00,0x00,0x00};
constexpr std::uint64_t hash_db_usable_gun_32 = 0x99AAF00276D0BA3Full;

constexpr std::uintptr_t rva_db_build_query = 0x02C7A710;
constexpr std::uint8_t kDbBuildQuerySig[16]{0x41,0x56,0x56,0x57,0x55,0x53,0x48,0x83,0xEC,0x30,0x48,0x89,0xCE,0x48,0x89,0xD7};
constexpr std::uint64_t hash_db_build_query_32 = 0xD1AB6DFBC42DBB20ull;

constexpr std::uintptr_t rva_db_can_use_weapon = 0x01466850;
constexpr std::uint8_t kDbCanUseWeaponSig[19]{0x41,0x57,0x41,0x56,0x41,0x55,0x41,0x54,0x56,0x57,0x55,0x53,0x48,0x81,0xEC,0xD8,0x00,0x00,0x00};
constexpr std::uint64_t hash_db_can_use_weapon_32 = 0xDB27FDFEB3E8E6A4ull;

constexpr std::uintptr_t rva_db_can_start = 0x017A0950;
constexpr std::uint8_t kDbCanStartSig[17]{0x41,0x57,0x41,0x56,0x41,0x54,0x56,0x57,0x55,0x53,0x48,0x83,0xEC,0x40,0x48,0x85,0xC9};
constexpr std::uint64_t hash_db_can_start_32 = 0xC7DD366B5FC892C3ull;

constexpr std::uintptr_t rva_db_move_builder = 0x03608CA0;
constexpr std::uint8_t kDbMoveBuilderSig[16]{0x41,0x57,0x41,0x56,0x41,0x55,0x41,0x54,0x56,0x57,0x55,0x53,0x48,0x83,0xEC,0x38};
constexpr std::uint64_t hash_db_move_builder_32 = 0x6807969856AD4C44ull;

constexpr std::uintptr_t rva_db_move_builder2 = 0x03606AC0;
constexpr std::uint8_t kDbMoveBuilder2Sig[17]{0x41,0x57,0x41,0x56,0x41,0x54,0x56,0x57,0x55,0x53,0x48,0x81,0xEC,0x40,0x01,0x00,0x00};
constexpr std::uint64_t hash_db_move_builder2_32 = 0x42B925A16FF88154ull;

constexpr std::uintptr_t rva_db_veh_wflag = 0x01A6F630;
constexpr std::uint8_t kDbVehWflagSig[17]{0x56,0x57,0x55,0x53,0x48,0x83,0xEC,0x38,0x48,0x89,0xCF,0x8B,0x89,0x9C,0x00,0x00,0x00};
constexpr std::uint64_t hash_db_veh_wflag_32 = 0x3961820F46A944DFull;

constexpr std::uintptr_t rva_db_aim_fire_block = 0x0089EB10;
constexpr std::uint8_t kDbAimFireBlockSig[16]{0x41,0x56,0x56,0x57,0x53,0x48,0x83,0xEC,0x28,0x48,0x8B,0x71,0x08,0x48,0x89,0xCF};
constexpr std::uint64_t hash_db_aim_fire_block_32 = 0x329311F5DAFC3AA1ull;

constexpr std::uintptr_t rva_db_is_two_handed = 0x00C455C0;
constexpr std::uint8_t kDbIsTwoHandedSig[18]{0x48,0x83,0xEC,0x28,0x48,0x83,0xE1,0xF0,0x48,0x8B,0x41,0x20,0x8B,0x91,0x9C,0x00,0x00,0x00};
constexpr std::uint64_t hash_db_is_two_handed_32 = 0x63A695714F993E9Cull;

constexpr std::uintptr_t rva_db_choose_state = 0x04AC7B60;
constexpr std::uint8_t kDbChooseStateSig[16]{0x41,0x57,0x41,0x56,0x41,0x55,0x41,0x54,0x56,0x57,0x55,0x53,0x48,0x83,0xEC,0x68};
constexpr std::uint64_t hash_db_choose_state_32 = 0x7CBC61CDE64B9F1Dull;

constexpr std::uintptr_t rva_db_can_do_driveby = 0x04AC8A50;
constexpr std::uint8_t kDbCanDoDrivebySig[15]{0x41,0x57,0x41,0x56,0x56,0x57,0x55,0x53,0x48,0x81,0xEC,0x28,0x01,0x00,0x00};
constexpr std::uint64_t hash_db_can_do_driveby_32 = 0x5476443FE97E9446ull;

constexpr std::uintptr_t rva_db_is_firing = 0x0089F280;
constexpr std::uint8_t kDbIsFiringSig[14]{0x41,0x57,0x41,0x56,0x41,0x54,0x56,0x57,0x55,0x53,0x48,0x83,0xEC,0x40};
constexpr std::uint64_t hash_db_is_firing_32 = 0x76934B5B81DA67CBull;

constexpr std::uintptr_t rva_db_is_aiming = 0x0089E730;
constexpr std::uint8_t kDbIsAimingSig[16]{0x41,0x57,0x41,0x56,0x41,0x55,0x41,0x54,0x56,0x57,0x55,0x53,0x48,0x83,0xEC,0x28};
constexpr std::uint64_t hash_db_is_aiming_32 = 0x55E0FD8551E21325ull;

constexpr std::uintptr_t rva_db_aiming_raw = 0x0089F3F0;
constexpr std::uint8_t kDbAimingRawSig[14]{0x41,0x56,0x56,0x57,0x55,0x53,0x48,0x83,0xEC,0x30,0x48,0x8B,0x59,0x08};
constexpr std::uint64_t hash_db_aiming_raw_32 = 0xA97EFE00CA8B8528ull;

constexpr std::uintptr_t rva_db_can_fire_inner = 0x046CF9F0;
constexpr std::uint8_t kDbCanFireInnerSig[15]{0x41,0x57,0x41,0x56,0x56,0x57,0x55,0x53,0x48,0x83,0xEC,0x28,0x48,0x89,0xCF};
constexpr std::uint64_t hash_db_can_fire_inner_32 = 0x7A766ED85A3AFEE8ull;

constexpr std::uintptr_t rva_db_trigger_axis = 0x0089ED30;
constexpr std::uint8_t kDbTriggerAxisSig[16]{0x41,0x56,0x56,0x57,0x55,0x53,0x48,0x83,0xEC,0x40,0xC5,0xF8,0x29,0x74,0x24,0x30};
constexpr std::uint64_t hash_db_trigger_axis_32 = 0x37A581B36B6703D0ull;

constexpr std::uintptr_t kDbTableCallRvas[4]{0x017A08ED, 0x0360A691, 0x0360A991, 0x046CF034};
constexpr std::uint64_t kDbTableCallHashes[4]{
    0x8D9087F73641D37Bull, 0xCD0B3F0E34994552ull, 0xE65DC60E42C0E6B7ull, 0xC928BD6B6FD8B5D3ull
};
constexpr std::uint8_t kDbNullGuard1Bytes[2]{0x74, 0xDD};
constexpr std::uint8_t kDbNullGuard2Bytes[6]{0x0F, 0x84, 0x3F, 0x01, 0x00, 0x00};
constexpr std::uint8_t kDbNullGuard3Bytes[6]{0x0F, 0x84, 0x46, 0x01, 0x00, 0x00};
constexpr std::uint8_t kDbNullGuard4Bytes[6]{0x0F, 0x84, 0xAD, 0x00, 0x00, 0x00};

// ============================================================================
// 3. 纯逻辑与数学工具（供运行时与 mandy_v5_p2_test 共用）
// ============================================================================

inline std::uint32_t joaat_lower(const char* s) noexcept {
    if (!s) return 0u;
    std::uint32_t h = 0u;
    for (const unsigned char* p = reinterpret_cast<const unsigned char*>(s); *p; ++p) {
        unsigned char c = *p;
        if (c >= 'A' && c <= 'Z') c = static_cast<unsigned char>(c + 32u);
        h += c;
        h += (h << 10);
        h ^= (h >> 6);
    }
    h += (h << 3);
    h ^= (h >> 11);
    h += (h << 15);
    return h;
}

inline bool is_canonical_ptr(std::uintptr_t addr) noexcept {
    return addr >= 0x10000ull && addr < 0x0000800000000000ull && (addr & 0x7ull) == 0ull;
}

inline bool is_tracker_part_hash(std::uint32_t key) noexcept {
    switch (key) {
    case 0x3A402C7Eu: // 集成追踪器
    case 0x8C570222u: // 标准追踪器
    case 0xBCD8A25Fu: // 高级追踪器
    case 0x6CFDDD3Eu: // 军用追踪器
    case 0x499DEBECu: // 航空追踪器
    case 0x8BC8BE8Du: // 扩展追踪器 A
    case 0x2147F71Cu: // 扩展追踪器 B
        return true;
    default:
        return false;
    }
}

constexpr std::int32_t clamp_i32(std::int32_t v, std::int32_t lo, std::int32_t hi) noexcept {
    return v < lo ? lo : (v > hi ? hi : v);
}

constexpr std::int8_t clamp_mod_slot(std::int8_t v) noexcept {
    return v < -1 ? static_cast<std::int8_t>(-1) : (v > 63 ? static_cast<std::int8_t>(63) : v);
}

// 将 64 位模型哈希高 32 位与最多 16 个配件哈希写入/读出 reserved[76]
inline void pack_garage_ext(
    V5GarageVehicleRecord& rec,
    std::uint32_t model_hash_hi,
    const std::uint32_t* parts,
    std::uint32_t part_count) noexcept {
    std::memset(rec.reserved, 0, sizeof(rec.reserved));
    const std::uint32_t clamped = part_count > kGarageMaxExtParts ? kGarageMaxExtParts : part_count;
    std::memcpy(rec.reserved + 0, &kGarageExtMagic, 4);
    std::memcpy(rec.reserved + 4, &model_hash_hi, 4);
    std::memcpy(rec.reserved + 8, &clamped, 4);
    if (parts && clamped > 0) {
        std::memcpy(rec.reserved + 12, parts, static_cast<std::size_t>(clamped) * sizeof(std::uint32_t));
    }
}

inline bool unpack_garage_ext(
    const V5GarageVehicleRecord& rec,
    std::uint32_t& out_model_hi,
    std::uint32_t (&out_parts)[kGarageMaxExtParts],
    std::uint32_t& out_count) noexcept {
    out_model_hi = 0u;
    out_count = 0u;
    std::memset(out_parts, 0, sizeof(out_parts));
    std::uint32_t magic = 0u;
    std::memcpy(&magic, rec.reserved + 0, 4);
    if (magic != kGarageExtMagic) return false;
    std::memcpy(&out_model_hi, rec.reserved + 4, 4);
    std::uint32_t cnt = 0u;
    std::memcpy(&cnt, rec.reserved + 8, 4);
    if (cnt > kGarageMaxExtParts) cnt = kGarageMaxExtParts;
    out_count = cnt;
    if (cnt > 0) {
        std::memcpy(out_parts, rec.reserved + 12, static_cast<std::size_t>(cnt) * sizeof(std::uint32_t));
    }
    return true;
}

inline void sanitize_garage_record(V5GarageVehicleRecord& rec) noexcept {
    rec.primary_color = clamp_i32(rec.primary_color, -1, 255);
    rec.secondary_color = clamp_i32(rec.secondary_color, -1, 255);
    rec.pearl_color = clamp_i32(rec.pearl_color, -1, 255);
    rec.wheel_color = clamp_i32(rec.wheel_color, -1, 255);
    rec.wheel_type = clamp_i32(rec.wheel_type, -1, 31);
    rec.window_tint = clamp_i32(rec.window_tint, -1, 15);
    rec.livery = clamp_i32(rec.livery, -1, 127);
    rec.plate_index = clamp_i32(rec.plate_index, -1, 15);
    rec.has_custom_primary = rec.has_custom_primary ? 1u : 0u;
    rec.has_custom_secondary = rec.has_custom_secondary ? 1u : 0u;
    rec.neon_mask &= 0x0Fu;
    rec.is_bike = rec.is_bike ? 1u : 0u;
    rec.turbo = rec.turbo ? 1u : 0u;
    rec.xenon = rec.xenon ? 1u : 0u;
    rec.bulletproof_tires = rec.bulletproof_tires ? 1u : 0u;
    for (int i = 0; i < 48; ++i) {
        rec.mods[i] = clamp_mod_slot(rec.mods[i]);
    }
    if (!std::isfinite(rec.slot_x) || std::fabs(rec.slot_x) > 32768.0f) rec.slot_x = 0.0f;
    if (!std::isfinite(rec.slot_y) || std::fabs(rec.slot_y) > 32768.0f) rec.slot_y = 0.0f;
    if (!std::isfinite(rec.slot_z) || std::fabs(rec.slot_z) > 4096.0f) rec.slot_z = 0.0f;
    if (!std::isfinite(rec.slot_heading)) rec.slot_heading = 0.0f;
    rec.plate[15] = '\0';
    rec.display_name[47] = '\0';
}

// 多车生成防重叠偏移计算（垂直于车头方向左右交替步进，避免两车重合爆炸）
inline Position compute_anti_overlap_spot(
    Position base_spot,
    float heading_rad,
    bool is_bike,
    const Position* occupied,
    std::size_t occupied_count) noexcept {
    const float min_clear = is_bike ? 1.85f : 3.0f;
    const float min_clear_sq = min_clear * min_clear;
    const float step = is_bike ? 2.2f : 3.8f;

    auto is_free = [&](Position cand) -> bool {
        for (std::size_t i = 0; i < occupied_count; ++i) {
            const float dx = cand.x - occupied[i].x;
            const float dy = cand.y - occupied[i].y;
            const float dz = cand.z - occupied[i].z;
            if (dx * dx + dy * dy + dz * dz < min_clear_sq) return false;
        }
        return true;
    };

    if (!occupied || occupied_count == 0 || is_free(base_spot)) {
        return base_spot;
    }

    // 车辆右方向向量 = (cos(h), sin(h), 0)
    const float rx = std::cos(heading_rad);
    const float ry = std::sin(heading_rad);
    static constexpr int kOffsets[6]{1, -1, 2, -2, 3, -3};
    for (int i = 0; i < 6; ++i) {
        const float dist = static_cast<float>(kOffsets[i]) * step;
        const Position cand{base_spot.x + rx * dist, base_spot.y + ry * dist, base_spot.z};
        if (is_free(cand)) return cand;
    }
    // 全部占满时向车头前方再微移一个车位
    const float fx = -std::sin(heading_rad);
    const float fy = std::cos(heading_rad);
    return {base_spot.x + fx * (step * 1.4f), base_spot.y + fy * (step * 1.4f), base_spot.z};
}

// 3D 向量与欧拉角/基底转换（与 GTA VI / ATTACH_ENTITY_TO_ENTITY 弧度序一致：yaw -> pitch -> roll）
struct Vec3f {
    float x, y, z;
};

struct Mat3f {
    Vec3f c[3]; // 三个基轴列向量：右/前/上
};

inline Vec3f v3_add(Vec3f a, Vec3f b) noexcept { return {a.x + b.x, a.y + b.y, a.z + b.z}; }
inline Vec3f v3_sub(Vec3f a, Vec3f b) noexcept { return {a.x - b.x, a.y - b.y, a.z - b.z}; }
inline Vec3f v3_scale(Vec3f a, float s) noexcept { return {a.x * s, a.y * s, a.z * s}; }
inline float v3_dot(Vec3f a, Vec3f b) noexcept { return a.x * b.x + a.y * b.y + a.z * b.z; }
inline Vec3f v3_cross(Vec3f a, Vec3f b) noexcept {
    return {a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x};
}
inline float v3_len(Vec3f a) noexcept { return std::sqrt(v3_dot(a, a)); }
inline bool v3_finite(Vec3f a) noexcept {
    return std::isfinite(a.x) && std::isfinite(a.y) && std::isfinite(a.z);
}
inline bool v3_normalize(Vec3f a, Vec3f& out) noexcept {
    const float l = v3_len(a);
    if (!std::isfinite(l) || l <= 1e-5f) return false;
    out = v3_scale(a, 1.0f / l);
    return true;
}
inline Vec3f mat3_mul_vec(const Mat3f& m, Vec3f v) noexcept {
    return v3_add(v3_add(v3_scale(m.c[0], v.x), v3_scale(m.c[1], v.y)), v3_scale(m.c[2], v.z));
}
inline Vec3f mat3_t_mul_vec(const Mat3f& m, Vec3f v) noexcept {
    return {v3_dot(m.c[0], v), v3_dot(m.c[1], v), v3_dot(m.c[2], v)};
}

inline float wrap_rad(float a) noexcept {
    constexpr float kTwoPi = 6.283185307179586f;
    float r = std::fmod(a, kTwoPi);
    if (r <= -v5_gps_loot::kPiF) r += kTwoPi;
    else if (r > v5_gps_loot::kPiF) r -= kTwoPi;
    return r;
}

inline Mat3f basis_of_rot(Vec3f rot_rad) noexcept {
    const float sp = std::sin(rot_rad.x), cp = std::cos(rot_rad.x);
    const float sr = std::sin(rot_rad.y), cr = std::cos(rot_rad.y);
    const float sy = std::sin(rot_rad.z), cy = std::cos(rot_rad.z);
    const Vec3f fwd{-sy * cp, cy * cp, sp};
    const Vec3f right0{cy, sy, 0.0f};
    const Vec3f up0{sy * sp, -cy * sp, cp};
    const Vec3f right = v3_sub(v3_scale(right0, cr), v3_scale(up0, sr));
    const Vec3f up = v3_add(v3_scale(right0, sr), v3_scale(up0, cr));
    return {{right, fwd, up}};
}

inline Vec3f rotation_of_basis(const Mat3f& b) noexcept {
    const float pitch = std::asin(esp_v1::clamp_f(b.c[1].z, -1.0f, 1.0f));
    float yaw = 0.0f;
    if (std::fabs(b.c[1].x) + std::fabs(b.c[1].y) > 1e-4f) {
        yaw = wrap_rad(std::atan2(-b.c[1].x, b.c[1].y));
    } else {
        const float s = b.c[1].z >= 0.0f ? -1.0f : 1.0f;
        yaw = wrap_rad(std::atan2(-(b.c[2].x * s), b.c[2].y * s));
    }
    const float roll = std::atan2(-b.c[0].z, b.c[2].z);
    return {pitch, roll, yaw};
}

// 从已挂载武器对象的世界矩阵与挂载位姿反推左手骨骼真实绘制坐标系
inline bool hand_frame_from_gun(
    Vec3f gun_pos,
    const Mat3f& gun_world,
    Vec3f attach_pos,
    Vec3f attach_rot_rad,
    Vec3f& out_hand_pos,
    Mat3f& out_hand_basis) noexcept {
    const Mat3f a = basis_of_rot(attach_rot_rad);
    auto col = [&](int j) -> Vec3f {
        const float a0 = (j == 0) ? a.c[0].x : (j == 1 ? a.c[0].y : a.c[0].z);
        const float a1 = (j == 0) ? a.c[1].x : (j == 1 ? a.c[1].y : a.c[1].z);
        const float a2 = (j == 0) ? a.c[2].x : (j == 1 ? a.c[2].y : a.c[2].z);
        return v3_add(v3_add(v3_scale(gun_world.c[0], a0), v3_scale(gun_world.c[1], a1)), v3_scale(gun_world.c[2], a2));
    };
    out_hand_basis = {{col(0), col(1), col(2)}};
    out_hand_pos = v3_sub(gun_pos, mat3_mul_vec(out_hand_basis, attach_pos));
    const float len0 = v3_len(out_hand_basis.c[0]);
    return v3_finite(gun_pos) && v3_finite(out_hand_pos) && std::fabs(len0 - 1.0f) < 0.05f;
}

// 检测双手合握并计算左手武器平行分离挂载位姿
inline bool compute_akimbo_attach_pose(
    Vec3f l_hand_pos,
    const Mat3f& l_hand_basis,
    Vec3f rh_pos,
    const Mat3f& rh_basis,
    Vec3f ped_right,
    Vec3f base_local_pos,
    float min_sep,
    float clasp_dist,
    Vec3f& out_local_pos,
    Vec3f& out_local_rot) noexcept {
    const Vec3f base_world = v3_add(l_hand_pos, mat3_mul_vec(l_hand_basis, base_local_pos));
    if (v3_len(v3_sub(base_world, rh_pos)) >= clasp_dist) return false;

    Vec3f gun_fwd{};
    if (!v3_normalize(rh_basis.c[0], gun_fwd)) return false;
    const Vec3f world_up{0.0f, 0.0f, 1.0f};
    Vec3f left_dir{};
    if (!v3_normalize(v3_cross(world_up, gun_fwd), left_dir)) {
        if (!v3_normalize(v3_scale(ped_right, -1.0f), left_dir)) return false;
    }

    const Vec3f desired_world = v3_add(rh_pos, v3_scale(left_dir, min_sep));
    out_local_pos = mat3_t_mul_vec(l_hand_basis, v3_sub(desired_world, l_hand_pos));
    if (!v3_finite(out_local_pos)) return false;

    const Mat3f local_axes{{
        mat3_t_mul_vec(l_hand_basis, rh_basis.c[0]),
        mat3_t_mul_vec(l_hand_basis, rh_basis.c[1]),
        mat3_t_mul_vec(l_hand_basis, rh_basis.c[2]),
    }};
    out_local_rot = rotation_of_basis(local_axes);
    return v3_finite(out_local_rot);
}

// Drive-By 纯逻辑判定辅助
constexpr bool is_in_vehicle_flags(std::uint32_t flags) noexcept {
    return (flags & (kComp71InVehicle | kComp71OnMount)) != 0u;
}

constexpr bool is_vehicle_driveby_layout_hash(std::uint32_t h) noexcept {
    return h == kLayoutStdSeat || h == kLayoutMode2Seat || h == kLayoutMode3Seat;
}

constexpr bool is_valid_driver_driveby_info(
    std::uintptr_t info,
    std::uint32_t flags_u32,
    std::uint32_t layout_id,
    std::uint32_t clip_set_hash) noexcept {
    return info != 0 && layout_id != 0 && clip_set_hash != 0 &&
           (((flags_u32 >> 8) & 0x40u) == 0u) &&
           ((flags_u32 & 0x04000008u) != 0x00000008u) &&
           (((flags_u32 >> 16) & 0x40u) == 0u);
}

constexpr bool should_borrow_pistol_key(
    bool enabled,
    bool ped_matches,
    std::uint32_t key,
    bool in_check,
    bool in_veh,
    bool game_has_clips) noexcept {
    return enabled && ped_matches && key != 0u && key != kPistolAnimKey && !in_check && in_veh && !game_has_clips;
}

// ============================================================================
// 4. 通用原子可逆 .text 钩子与补丁引擎（带字节序言与 FNV-1a 双重守卫）
// ============================================================================

// 使用 2 字节 EB FE（jmp $）自旋屏障原子改写函数入口，防止并发线程执行半截指令
inline bool write_code_atomic_head(std::uint8_t* site, const std::uint8_t* bytes, std::size_t n) noexcept {
    if (!site || !bytes || n < 2) return false;
    DWORD old_prot = 0;
    if (!VirtualProtect(site, n, PAGE_EXECUTE_READWRITE, &old_prot)) return false;
    *reinterpret_cast<volatile std::uint16_t*>(site) = 0xFEEBu;
    FlushInstructionCache(GetCurrentProcess(), site, 2);
    if (n > 2) {
        std::memcpy(site + 2, bytes + 2, n - 2);
    }
    std::uint16_t head = 0;
    std::memcpy(&head, bytes, 2);
    *reinterpret_cast<volatile std::uint16_t*>(site) = head;
    DWORD tmp = 0;
    VirtualProtect(site, n, old_prot, &tmp);
    FlushInstructionCache(GetCurrentProcess(), site, n);
    return true;
}

inline void emit_abs_jmp14(std::uint8_t* dst, const void* target) noexcept {
    dst[0] = 0xFF;
    dst[1] = 0x25;
    std::memset(dst + 2, 0, 4);
    const std::uint64_t addr = reinterpret_cast<std::uint64_t>(target);
    std::memcpy(dst + 6, &addr, 8);
}

struct ReversibleDetour {
    std::uintptr_t rva;
    std::size_t len;
    const std::uint8_t* expected_prologue;
    std::uint64_t expected_fnv32;
    const void* hook_fn;
    std::atomic<std::uintptr_t>* out_original;
    std::uint8_t patched_bytes[24];
    std::uint8_t* trampoline; // 永不释放，避免并发线程从跳板返回时踩空
    std::uint8_t* site;
    bool installed;
};

inline bool install_reversible_detour(std::uintptr_t base, ReversibleDetour& d, bool check_32b_hash = true) noexcept {
    if (d.installed) return true;
    if (!base || d.len < 14 || d.len > 24 || !d.expected_prologue || !d.hook_fn) return false;
    auto* const site = reinterpret_cast<std::uint8_t*>(base + d.rva);
    std::uint8_t cur[32]{};
    SIZE_T got = 0;
    const std::size_t probe_len = check_32b_hash ? 32 : d.len;
    if (!ReadProcessMemory(GetCurrentProcess(), site, cur, probe_len, &got) || got != probe_len) {
        return false;
    }
    if (std::memcmp(cur, d.expected_prologue, d.len) != 0) return false;
    if (check_32b_hash && fnv1a(cur, 32) != d.expected_fnv32) return false;

    if (!d.trampoline) {
        d.trampoline = static_cast<std::uint8_t*>(
            VirtualAlloc(nullptr, 64, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE));
        if (!d.trampoline) return false;
        std::memcpy(d.trampoline, d.expected_prologue, d.len);
        emit_abs_jmp14(d.trampoline + d.len, site + d.len);
        FlushInstructionCache(GetCurrentProcess(), d.trampoline, 64);
    }

    std::memset(d.patched_bytes, 0x90, d.len);
    emit_abs_jmp14(d.patched_bytes, d.hook_fn);
    if (d.out_original) {
        d.out_original->store(reinterpret_cast<std::uintptr_t>(d.trampoline), std::memory_order_release);
    }
    if (!write_code_atomic_head(site, d.patched_bytes, d.len)) return false;
    d.site = site;
    d.installed = true;
    return true;
}

inline void uninstall_reversible_detour(ReversibleDetour& d) noexcept {
    if (!d.installed || !d.site) return;
    std::uint8_t cur[24]{};
    SIZE_T got = 0;
    if (ReadProcessMemory(GetCurrentProcess(), d.site, cur, d.len, &got) && got == d.len &&
        std::memcmp(cur, d.patched_bytes, d.len) == 0) {
        write_code_atomic_head(d.site, d.expected_prologue, d.len);
    }
    d.site = nullptr;
    d.installed = false;
}

struct ReversibleNopPatch {
    std::uintptr_t rva;
    std::size_t len;
    const std::uint8_t* stock;
    bool installed;
};

inline bool install_reversible_nop(std::uintptr_t base, ReversibleNopPatch& p) noexcept {
    if (p.installed) return true;
    if (!base || p.len == 0 || p.len > 8 || !p.stock) return false;
    auto* const site = reinterpret_cast<std::uint8_t*>(base + p.rva);
    std::uint8_t cur[8]{};
    SIZE_T got = 0;
    if (!ReadProcessMemory(GetCurrentProcess(), site, cur, p.len, &got) || got != p.len) return false;
    if (std::memcmp(cur, p.stock, p.len) != 0) return false;
    std::uint8_t nops[8]{0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90};
    if (!write_code_atomic_head(site, nops, p.len)) return false;
    p.installed = true;
    return true;
}

inline void uninstall_reversible_nop(std::uintptr_t base, ReversibleNopPatch& p) noexcept {
    if (!p.installed || !base) return;
    auto* const site = reinterpret_cast<std::uint8_t*>(base + p.rva);
    std::uint8_t cur[8]{};
    SIZE_T got = 0;
    if (ReadProcessMemory(GetCurrentProcess(), site, cur, p.len, &got) && got == p.len) {
        bool all_nop = true;
        for (std::size_t i = 0; i < p.len; ++i) {
            if (cur[i] != 0x90) { all_nop = false; break; }
        }
        if (all_nop) {
            write_code_atomic_head(site, p.stock, p.len);
        }
    }
    p.installed = false;
}

// ============================================================================
// 5. 模块 A：Perfect Aim 完美瞄准（仅对本地玩家生效，开关关闭瞬时还原）
// ============================================================================

struct WeaponAccuracy {
    float roll;
    float min_v;
    float max_v;
    float extra;
    std::uint8_t zero;
};

using AccuracyFn = void(__fastcall*)(void*, void*, void*, float, WeaponAccuracy*);

std::atomic<std::uintptr_t> g_pa_base{0};
std::atomic<std::uintptr_t> g_pa_orig_acc{0};
std::atomic<bool> g_pa_enabled{false};

void __fastcall hooked_compute_accuracy(
    void* weapon,
    void* ped,
    void* target,
    float range,
    WeaponAccuracy* out) noexcept {
    const auto orig = reinterpret_cast<AccuracyFn>(g_pa_orig_acc.load(std::memory_order_acquire));
    if (orig) orig(weapon, ped, target, range, out);
    if (out && ped && g_pa_enabled.load(std::memory_order_relaxed)) {
        const auto base = g_pa_base.load(std::memory_order_relaxed);
        if (base) {
            void* local_ped = nullptr;
            std::memcpy(&local_ped, reinterpret_cast<const void*>(base + player_root), sizeof(local_ped));
            if (ped == local_ped) {
                out->roll = 1.0f;
                out->min_v = 1.0f;
                out->max_v = 1.0f;
                out->extra = 1.0f;
                out->zero = 0u;
            }
        }
    }
}

ReversibleDetour g_pa_acc_detour{
    rva_pa_accuracy, kPaAccuracyLen, kPaAccuracyPrologue, hash_pa_accuracy_32,
    reinterpret_cast<const void*>(&hooked_compute_accuracy), &g_pa_orig_acc, {}, nullptr, nullptr, false
};

struct MoveMissPatchState {
    std::uint8_t* site{};
    std::uint8_t* stub{};
    std::uint8_t patched[kPaMoveMissLen]{};
    bool installed{};
};

MoveMissPatchState g_pa_move_miss{};

inline bool install_pa_move_miss(std::uintptr_t base) noexcept {
    if (g_pa_move_miss.installed) return true;
    auto* const site = reinterpret_cast<std::uint8_t*>(base + rva_pa_move_miss);
    std::uint8_t cur[32]{};
    SIZE_T got = 0;
    if (!ReadProcessMemory(GetCurrentProcess(), site, cur, 32, &got) || got != 32) return false;
    if (std::memcmp(cur, kPaMoveMissStock, kPaMoveMissLen) != 0 || fnv1a(cur, 32) != hash_pa_move_miss_32) {
        return false;
    }
    if (!g_pa_move_miss.stub) {
        g_pa_move_miss.stub = v5_world::alloc_near_exec(base + rva_pa_move_miss, 64);
        if (!g_pa_move_miss.stub) return false;
        std::uint8_t* s = g_pa_move_miss.stub;
        std::size_t i = 0;
        // mov rax, [abs64 (base + player_root)]
        s[i++] = 0x48;
        s[i++] = 0xA1;
        const std::uint64_t slot = static_cast<std::uint64_t>(base + player_root);
        std::memcpy(s + i, &slot, 8);
        i += 8;
        // cmp rax, r15 ; je +7 (本地玩家跳过 mov byte ptr [rdi+1B4h], 1)
        s[i++] = 0x4C;
        s[i++] = 0x39;
        s[i++] = 0xF8;
        s[i++] = 0x74;
        s[i++] = 0x07;
        std::memcpy(s + i, kPaMoveMissStock, 7);
        i += 7;
        // jmp rel32 -> rva_pa_move_miss_resume
        s[i] = 0xE9;
        const auto rel_back = static_cast<std::int32_t>(
            static_cast<std::intptr_t>(base + rva_pa_move_miss_resume) -
            reinterpret_cast<std::intptr_t>(s + i + 5));
        std::memcpy(s + i + 1, &rel_back, 4);
        FlushInstructionCache(GetCurrentProcess(), s, 64);
    }

    const std::int64_t rel64 = reinterpret_cast<std::intptr_t>(g_pa_move_miss.stub) -
                               reinterpret_cast<std::intptr_t>(site + 5);
    if (rel64 < INT32_MIN || rel64 > INT32_MAX) return false;
    std::memset(g_pa_move_miss.patched, 0x90, kPaMoveMissLen);
    g_pa_move_miss.patched[0] = 0xE9;
    const auto rel32 = static_cast<std::int32_t>(rel64);
    std::memcpy(g_pa_move_miss.patched + 1, &rel32, 4);
    if (!write_code_atomic_head(site, g_pa_move_miss.patched, kPaMoveMissLen)) return false;
    g_pa_move_miss.site = site;
    g_pa_move_miss.installed = true;
    return true;
}

inline void uninstall_pa_move_miss() noexcept {
    if (!g_pa_move_miss.installed || !g_pa_move_miss.site) return;
    std::uint8_t cur[kPaMoveMissLen]{};
    SIZE_T got = 0;
    if (ReadProcessMemory(GetCurrentProcess(), g_pa_move_miss.site, cur, kPaMoveMissLen, &got) &&
        got == kPaMoveMissLen && std::memcmp(cur, g_pa_move_miss.patched, kPaMoveMissLen) == 0) {
        write_code_atomic_head(g_pa_move_miss.site, kPaMoveMissStock, kPaMoveMissLen);
    }
    g_pa_move_miss.site = nullptr;
    g_pa_move_miss.installed = false;
}

inline bool sync_perfect_aim(std::uintptr_t base, bool want_on) noexcept {
    g_pa_base.store(base, std::memory_order_release);
    if (!want_on) {
        g_pa_enabled.store(false, std::memory_order_release);
        uninstall_pa_move_miss();
        uninstall_reversible_detour(g_pa_acc_detour);
        return false;
    }
    const bool acc_ok = install_reversible_detour(base, g_pa_acc_detour, true);
    if (acc_ok) {
        install_pa_move_miss(base);
        g_pa_enabled.store(true, std::memory_order_release);
    }
    return g_pa_acc_detour.installed;
}

// ============================================================================
// 6. 模块 B：Drive-By Any Weapon 全武器载具/摩托射击可逆钩子管线
// ============================================================================

std::atomic<std::uintptr_t> g_db_base{0};
std::atomic<std::uintptr_t> g_db_player{0};
std::atomic<std::uintptr_t> g_db_player_veh{0};
std::atomic<bool> g_db_enabled{false};
std::atomic<bool> g_db_aim_input{false};
std::atomic<bool> g_db_fire_input{false};
std::atomic<bool> g_db_layout_mgr_ok{false};

std::atomic<std::uintptr_t> g_db_orig_lookup{0};
std::atomic<std::uintptr_t> g_db_orig_seat_clips{0};
std::atomic<std::uintptr_t> g_db_orig_seat_driveby{0};
std::atomic<std::uintptr_t> g_db_orig_seat_allowlist{0};
std::atomic<std::uintptr_t> g_db_orig_usable_gun{0};
std::atomic<std::uintptr_t> g_db_orig_build_query{0};
std::atomic<std::uintptr_t> g_db_orig_can_use_weapon{0};
std::atomic<std::uintptr_t> g_db_orig_can_start{0};
std::atomic<std::uintptr_t> g_db_orig_move_builder{0};
std::atomic<std::uintptr_t> g_db_orig_move_builder2{0};
std::atomic<std::uintptr_t> g_db_orig_veh_wflag{0};
std::atomic<std::uintptr_t> g_db_orig_aim_fire_block{0};
std::atomic<std::uintptr_t> g_db_orig_is_two_handed{0};
std::atomic<std::uintptr_t> g_db_orig_choose_state{0};
std::atomic<std::uintptr_t> g_db_orig_can_do_driveby{0};
std::atomic<std::uintptr_t> g_db_orig_is_firing{0};
std::atomic<std::uintptr_t> g_db_orig_is_aiming{0};
std::atomic<std::uintptr_t> g_db_orig_aiming_raw{0};
std::atomic<std::uintptr_t> g_db_orig_can_fire_inner{0};
std::atomic<std::uintptr_t> g_db_orig_trigger_axis{0};

std::atomic<std::uint32_t> g_db_borrowed_cnt{0};
std::atomic<bool> g_db_in_can_start{false};
std::atomic<std::uintptr_t> g_db_cand_entry{0};
std::atomic<std::uintptr_t> g_db_cached_entry{0};
std::atomic<std::uintptr_t> g_db_session_entry{0};
std::atomic<bool> g_db_cached_verified{false};
std::atomic<bool> g_db_bootstrap_done{false};
std::atomic<bool> g_db_session_scan_done{false};
std::atomic<bool> g_db_borrow_info{false};
std::atomic<bool> g_db_borrow_retry_tried{false};
std::atomic<std::uint32_t> g_db_in_check[8]{};
std::atomic<std::uint32_t> g_db_layout_keys[8]{};
std::atomic<std::uintptr_t> g_db_layout_vals[8]{};

#pragma warning(push)
#pragma warning(disable : 4324)
struct alignas(16) KeyBlock {
    std::uint32_t words[16];
};
#pragma warning(pop)

inline void db_reset_session() noexcept {
    g_db_borrow_info.store(false, std::memory_order_release);
    g_db_borrow_retry_tried.store(false, std::memory_order_release);
    g_db_session_entry.store(0, std::memory_order_release);
    g_db_session_scan_done.store(false, std::memory_order_release);
}

inline bool db_ped_in_vehicle(std::uintptr_t ped, std::uint32_t* out_seat_layout = nullptr) noexcept {
    if (out_seat_layout) *out_seat_layout = 0u;
    const auto base = g_db_base.load(std::memory_order_relaxed);
    if (!base || !is_canonical_ptr(ped)) return false;
    const auto eid = *reinterpret_cast<const std::uint32_t*>(ped + 0x9C);
    const auto comp71 = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_comp71.rva)(eid);
    if (!is_canonical_ptr(comp71)) return false;
    const auto flags = *reinterpret_cast<const std::uint32_t*>(comp71 + 0x10);
    if (!is_in_vehicle_flags(flags)) return false;
    if (out_seat_layout) *out_seat_layout = *reinterpret_cast<const std::uint32_t*>(comp71 + 0x724);
    return true;
}

inline std::uint32_t db_layout_cache_key(std::uint32_t seat_h, std::uint32_t layout_h) noexcept {
    const std::uint32_t rot = (layout_h << 13) | (layout_h >> 19);
    const std::uint32_t k = seat_h ^ rot;
    return k == 0u ? (seat_h | 1u) : k;
}

inline std::uintptr_t db_layout_cache_get(std::uint32_t seat_h, std::uint32_t layout_h) noexcept {
    if (!seat_h) return 0;
    const auto key = db_layout_cache_key(seat_h, layout_h);
    for (int i = 0; i < 8; ++i) {
        if (g_db_layout_keys[i].load(std::memory_order_acquire) == key) {
            return g_db_layout_vals[i].load(std::memory_order_acquire);
        }
    }
    return 0;
}

inline void db_layout_cache_put(std::uint32_t seat_h, std::uint32_t layout_h, std::uintptr_t entry) noexcept {
    if (!seat_h || !entry) return;
    const auto key = db_layout_cache_key(seat_h, layout_h);
    for (int i = 0; i < 8; ++i) {
        std::uint32_t cur = g_db_layout_keys[i].load(std::memory_order_acquire);
        if (cur == key) {
            g_db_layout_vals[i].store(entry, std::memory_order_release);
            return;
        }
        if (cur == 0u && g_db_layout_keys[i].compare_exchange_strong(cur, key, std::memory_order_acq_rel)) {
            g_db_layout_vals[i].store(entry, std::memory_order_release);
            return;
        }
    }
}

inline bool db_entry_valid_fast(std::uintptr_t entry) noexcept {
    if (!is_canonical_ptr(entry)) return false;
    const auto info = *reinterpret_cast<const std::uintptr_t*>(entry + 0x10);
    if (!is_canonical_ptr(info)) return false;
    const auto lid = *reinterpret_cast<const std::uint32_t*>(info + 0x08);
    const auto c1 = *reinterpret_cast<const std::uint32_t*>(info + 0x10);
    const auto c2 = *reinterpret_cast<const std::uint32_t*>(info + 0x14);
    const auto flg = *reinterpret_cast<const std::uint32_t*>(info + 0x18);
    return is_valid_driver_driveby_info(info, flg, lid, c1 | c2);
}

inline bool db_entry_valid_checked(std::uintptr_t entry) noexcept {
    std::uintptr_t info = 0;
    if (!is_canonical_ptr(entry) || !read_game_value(entry + 0x10, info) || !is_canonical_ptr(info)) return false;
    std::uint32_t lid = 0, c1 = 0, c2 = 0, flg = 0;
    if (!read_game_value(info + 0x08, lid) || !read_game_value(info + 0x10, c1) ||
        !read_game_value(info + 0x14, c2) || !read_game_value(info + 0x18, flg)) {
        return false;
    }
    return is_valid_driver_driveby_info(info, flg, lid, c1 | c2);
}

template <typename Visitor>
inline bool db_scan_metadata_entries(const Visitor& visitor) noexcept {
    if (!g_db_layout_mgr_ok.load(std::memory_order_acquire)) return false;
    const auto base = g_db_base.load(std::memory_order_relaxed);
    if (!base) return false;
    std::uintptr_t mgr = 0, pool_base = 0;
    if (!read_game_value(base + rva_layout_mgr, mgr) || !is_canonical_ptr(mgr) ||
        !read_game_value(base + rva_layout_pool_base, pool_base) || !pool_base) {
        return false;
    }
    std::uint32_t count = 0;
    std::uintptr_t offsets = 0;
    if (!read_game_value(mgr + 0x14, count) || count == 0 || count > 4096 ||
        !read_game_value(mgr + 0x18, offsets) || !is_canonical_ptr(offsets)) {
        return false;
    }
    std::size_t visited = 0;
    for (std::uint32_t i = 0; i < count; ++i) {
        std::uint32_t off = 0;
        if (!read_game_value(offsets + std::uintptr_t(i) * 4u, off) || off == 0u) continue;
        const auto table = pool_base + static_cast<std::uintptr_t>(off);
        std::uint8_t active = 0;
        if (!read_game_value(table + 0x19, active) || active == 0u) continue;
        std::uintptr_t slots[3]{};
        read_game_value(table + 0x28, slots[0]);
        read_game_value(table + 0x30, slots[1]);
        read_game_value(table + 0x38, slots[2]);
        for (int s = 0; s < 3; ++s) {
            if (db_entry_valid_checked(slots[s])) {
                if (visitor(slots[s])) return true;
                if (++visited >= 1024) return false;
            }
        }
        std::uint16_t pair_cnt = 0;
        std::uintptr_t pairs = 0;
        if (read_game_value(table + 0x68, pair_cnt) && pair_cnt > 0 &&
            read_game_value(table + 0x60, pairs) && is_canonical_ptr(pairs)) {
            const std::uint16_t lim = pair_cnt > 16 ? 16 : pair_cnt;
            for (std::uint16_t j = 0; j < lim; ++j) {
                std::uintptr_t entry = 0;
                if (read_game_value(pairs + std::uintptr_t(j) * 16u + 8u, entry) &&
                    entry != slots[0] && db_entry_valid_checked(entry)) {
                    if (visitor(entry)) return true;
                    if (++visited >= 1024) return false;
                }
            }
        }
    }
    return false;
}

inline std::uintptr_t db_ensure_cached_entry() noexcept {
    auto cached = g_db_cached_entry.load(std::memory_order_acquire);
    if (cached) return cached;
    auto cand = g_db_cand_entry.load(std::memory_order_acquire);
    if (cand) {
        std::uintptr_t zero = 0;
        g_db_cached_entry.compare_exchange_strong(zero, cand, std::memory_order_acq_rel);
        return g_db_cached_entry.load(std::memory_order_acquire);
    }
    if (g_db_bootstrap_done.exchange(true, std::memory_order_acq_rel)) return 0;
    std::uintptr_t found = 0;
    db_scan_metadata_entries([&](std::uintptr_t entry) {
        found = entry;
        return true;
    });
    if (found) {
        std::uintptr_t zero = 0;
        g_db_cached_entry.compare_exchange_strong(zero, found, std::memory_order_acq_rel);
        return g_db_cached_entry.load(std::memory_order_acquire);
    }
    return 0;
}

inline bool db_thread_in_check(std::uint32_t tid) noexcept {
    for (int i = 0; i < 8; ++i) {
        if (g_db_in_check[i].load(std::memory_order_acquire) == tid) return true;
    }
    return false;
}

inline bool db_game_has_seat_clips(std::uintptr_t ped, std::uintptr_t info, std::uint32_t tid, bool& out_ok) noexcept {
    int slot_idx = -1;
    for (int i = 0; i < 8; ++i) {
        std::uint32_t z = 0;
        if (g_db_in_check[i].compare_exchange_strong(z, tid, std::memory_order_acq_rel)) {
            slot_idx = i;
            break;
        }
    }
    if (slot_idx < 0) return false;
    const auto base = g_db_base.load(std::memory_order_relaxed);
    const auto target = g_db_orig_seat_clips.load(std::memory_order_acquire);
    const auto fn = reinterpret_cast<std::uint8_t (*)(std::uintptr_t, std::uintptr_t)>(
        target ? target : (base + rva_db_seat_clips));
    out_ok = fn(ped, info) != 0u;
    g_db_in_check[slot_idx].store(0u, std::memory_order_release);
    return true;
}

std::uintptr_t __fastcall hooked_db_lookup(
    std::uint32_t* out,
    std::uintptr_t ped,
    std::uintptr_t info,
    std::uintptr_t extra) noexcept {
    const auto orig = reinterpret_cast<std::uintptr_t (*)(std::uint32_t*, std::uintptr_t, std::uintptr_t, std::uintptr_t)>(
        g_db_orig_lookup.load(std::memory_order_acquire));
    const bool enabled = g_db_enabled.load(std::memory_order_acquire);
    if (enabled && ped && info && ped == g_db_player.load(std::memory_order_acquire)) {
        const auto tid = GetCurrentThreadId();
        const auto key = *reinterpret_cast<const std::uint32_t*>(info + 0x20);
        const bool in_chk = db_thread_in_check(tid);
        if (key != 0u && key != kPistolAnimKey && !in_chk && db_ped_in_vehicle(ped)) {
            bool has_clips = true;
            if (db_game_has_seat_clips(ped, info, tid, has_clips) &&
                should_borrow_pistol_key(enabled, true, key, in_chk, true, has_clips)) {
                KeyBlock stand_in{};
                stand_in.words[0x20 / 4] = kPistolAnimKey;
                g_db_borrowed_cnt.fetch_add(1u, std::memory_order_relaxed);
                return orig(out, ped, reinterpret_cast<std::uintptr_t>(&stand_in), extra);
            }
        }
    }
    return orig(out, ped, info, extra);
}

std::uintptr_t __fastcall hooked_db_seat_driveby(
    std::uintptr_t ped,
    std::uint32_t layout_hash,
    std::uintptr_t seat_info) noexcept {
    const auto orig = reinterpret_cast<std::uintptr_t (*)(std::uintptr_t, std::uint32_t, std::uintptr_t)>(
        g_db_orig_seat_driveby.load(std::memory_order_acquire));
    const auto real = orig(ped, layout_hash, seat_info);
    if (!is_vehicle_driveby_layout_hash(layout_hash)) return real;

    const bool is_player = ped && ped == g_db_player.load(std::memory_order_relaxed);
    if (!is_player) {
        if (real && layout_hash == kLayoutStdSeat && !g_db_cached_verified.load(std::memory_order_relaxed) &&
            db_entry_valid_fast(real)) {
            g_db_cand_entry.store(real, std::memory_order_release);
        }
        return real;
    }
    if (!g_db_enabled.load(std::memory_order_relaxed)) return real;

    if (g_db_borrow_info.load(std::memory_order_acquire)) {
        auto cached = g_db_session_entry.load(std::memory_order_acquire);
        if (!cached) cached = g_db_cached_entry.load(std::memory_order_acquire);
        if (cached && db_ped_in_vehicle(ped)) return cached;
    }

    if (db_entry_valid_fast(real)) {
        if (!g_db_cached_verified.load(std::memory_order_relaxed) && layout_hash == kLayoutStdSeat) {
            g_db_cand_entry.store(real, std::memory_order_release);
        }
        return real;
    }

    std::uint32_t seat_hash = 0;
    if (db_ped_in_vehicle(ped, &seat_hash)) {
        auto cached = db_layout_cache_get(seat_hash, layout_hash);
        if (!cached) cached = g_db_session_entry.load(std::memory_order_acquire);
        if (!cached) cached = db_ensure_cached_entry();
        if (cached) return cached;
    }
    return real;
}

std::uintptr_t __fastcall hooked_db_table_driveby(std::uintptr_t layout_table, std::uintptr_t veh) noexcept {
    const auto base = g_db_base.load(std::memory_order_relaxed);
    std::uintptr_t real = 0;
    if (base && is_canonical_ptr(layout_table)) {
        real = checked_function<std::uintptr_t (*)(std::uintptr_t, std::uintptr_t)>(
            base, fn_table_driveby.rva)(layout_table, veh);
    }
    if (!g_db_enabled.load(std::memory_order_relaxed) || !veh || veh != g_db_player_veh.load(std::memory_order_relaxed)) {
        return real;
    }
    if (!g_db_borrow_info.load(std::memory_order_acquire) && db_entry_valid_fast(real)) return real;
    auto cached = g_db_session_entry.load(std::memory_order_acquire);
    if (!cached) cached = db_ensure_cached_entry();
    return cached ? cached : real;
}

std::uint8_t __fastcall hooked_db_seat_clips(std::uintptr_t ped, std::uintptr_t info) noexcept {
    const auto orig = reinterpret_cast<std::uint8_t (*)(std::uintptr_t, std::uintptr_t)>(
        g_db_orig_seat_clips.load(std::memory_order_acquire));
    const auto real = orig(ped, info);
    if (real != 0u) {
        if (!g_db_cached_verified.load(std::memory_order_relaxed)) {
            const auto active = g_db_cached_entry.load(std::memory_order_acquire);
            if (active && ped == g_db_player.load(std::memory_order_relaxed)) {
                g_db_cached_verified.store(true, std::memory_order_release);
            } else {
                const auto cand = g_db_cand_entry.load(std::memory_order_acquire);
                if (cand) {
                    g_db_cached_entry.store(cand, std::memory_order_release);
                    g_db_cached_verified.store(true, std::memory_order_release);
                }
            }
        }
        return real;
    }
    if (!g_db_enabled.load(std::memory_order_relaxed) || !ped || !info ||
        ped != g_db_player.load(std::memory_order_relaxed)) {
        return 0u;
    }
    const auto tid = GetCurrentThreadId();
    const auto key = *reinterpret_cast<const std::uint32_t*>(info + 0x20);
    std::uint32_t seat_hash = 0;
    if (db_thread_in_check(tid) || key == 0u || !db_ped_in_vehicle(ped, &seat_hash)) return 0u;

    auto preferred = db_layout_cache_get(seat_hash, kLayoutStdSeat);
    if (!preferred) preferred = db_layout_cache_get(seat_hash, kLayoutMode2Seat);
    if (!preferred) preferred = db_ensure_cached_entry();
    if (preferred && !g_db_borrow_info.load(std::memory_order_acquire) &&
        !g_db_borrow_retry_tried.exchange(true, std::memory_order_acq_rel)) {
        g_db_session_entry.store(preferred, std::memory_order_release);
        g_db_borrow_info.store(true, std::memory_order_release);
        const auto retry = orig(ped, info);
        if (retry != 0u) {
            g_db_cached_verified.store(true, std::memory_order_release);
            db_layout_cache_put(seat_hash, kLayoutStdSeat, preferred);
            db_layout_cache_put(seat_hash, kLayoutMode2Seat, preferred);
            return retry;
        }
        g_db_session_entry.store(0, std::memory_order_release);
        g_db_borrow_info.store(false, std::memory_order_release);
    }

    if (!g_db_session_scan_done.exchange(true, std::memory_order_acq_rel)) {
        std::uintptr_t verified = 0;
        db_scan_metadata_entries([&](std::uintptr_t entry) {
            g_db_session_entry.store(entry, std::memory_order_release);
            g_db_borrow_info.store(true, std::memory_order_release);
            if (orig(ped, info) != 0u) {
                verified = entry;
                return true;
            }
            return false;
        });
        if (verified) {
            g_db_session_entry.store(verified, std::memory_order_release);
            db_layout_cache_put(seat_hash, kLayoutStdSeat, verified);
            db_layout_cache_put(seat_hash, kLayoutMode2Seat, verified);
            if (!g_db_cached_verified.load(std::memory_order_relaxed)) {
                g_db_cached_entry.store(verified, std::memory_order_release);
                g_db_cached_verified.store(true, std::memory_order_release);
            }
            g_db_borrow_info.store(true, std::memory_order_release);
            return 1u;
        }
        g_db_session_entry.store(0, std::memory_order_release);
        g_db_borrow_info.store(false, std::memory_order_release);
    }
    return 1u;
}

std::uint8_t __fastcall hooked_db_seat_allowlist(
    std::uintptr_t ped,
    std::uintptr_t veh,
    std::uint32_t anim_set,
    std::uint32_t layout_id) noexcept {
    const auto orig = reinterpret_cast<std::uint8_t (*)(std::uintptr_t, std::uintptr_t, std::uint32_t, std::uint32_t)>(
        g_db_orig_seat_allowlist.load(std::memory_order_acquire));
    const auto real = orig(ped, veh, anim_set, layout_id);
    if (real != 0u) return real;
    if (g_db_enabled.load(std::memory_order_relaxed) && ped &&
        ped == g_db_player.load(std::memory_order_relaxed) && anim_set != 0u && db_ped_in_vehicle(ped)) {
        return 1u;
    }
    return 0u;
}

inline std::uint8_t db_usable_gun_without_d7(std::uintptr_t ped) noexcept {
    const auto base = g_db_base.load(std::memory_order_relaxed);
    if (!base) return 0u;
    const auto eid = *reinterpret_cast<const std::uint32_t*>(ped + 0x9C);
    const auto intel = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_ped_intel.rva)(eid);
    const auto wmgr = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_equip_comp.rva)(eid);
    if (!is_canonical_ptr(intel) || !is_canonical_ptr(wmgr)) return 0u;
    if (*reinterpret_cast<const std::uint8_t*>(intel + 0x17C0) == 0u) return 0u;
    const auto slot = *reinterpret_cast<const std::uintptr_t*>(wmgr + 0x88);
    if (!is_canonical_ptr(slot)) return 0u;
    const auto winfo = *reinterpret_cast<const std::uintptr_t*>(slot + 0x20);
    if (!is_canonical_ptr(winfo)) return 0u;
    const auto anim_info = *reinterpret_cast<const std::uintptr_t*>(winfo + 0x28);
    if (!is_canonical_ptr(anim_info)) return 0u;
    if (checked_function<std::uint8_t (*)(std::uintptr_t, std::uintptr_t)>(base, rva_db_seat_clips)(ped, anim_info) == 0u) {
        return 0u;
    }
    const auto comp = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_ped_driveby_comp.rva)(eid);
    if (!is_canonical_ptr(comp)) return 0u;
    const auto db = *reinterpret_cast<const std::uintptr_t*>(comp + 0x1EB0);
    if (!is_canonical_ptr(db)) return 0u;
    const auto layout = *reinterpret_cast<const std::uint32_t*>(db + 0xE4);
    if (layout == 0u || layout == kDriveByInvalidLayout) return 0u;
    const auto sa = *reinterpret_cast<const std::uintptr_t*>(db + 0x20);
    const auto sb = *reinterpret_cast<const std::uintptr_t*>(db + 0x48);
    if (!is_canonical_ptr(sa) || !is_canonical_ptr(sb)) return 0u;
    const auto qst = checked_function<std::uint8_t (*)(std::uintptr_t, std::uint32_t, std::uint32_t)>(
        base, fn_driveby_state_flag.rva);
    const auto a1 = qst(sa + 0x18, 2u, 0x13u);
    const auto b1 = qst(sb + 0x18, 2u, 0x13u);
    const auto a0 = qst(sa + 0x18, 2u, 0u);
    const auto b0 = qst(sb + 0x18, 2u, 0u);
    if (a1 != b1 && (a0 ^ b0) != 0u) return 0u;
    const auto blk = checked_function<std::uint8_t (*)(std::uint32_t, std::uint32_t, std::uint32_t)>(
        base, fn_ped_block_flag.rva);
    return static_cast<std::uint8_t>(blk(eid, kPedBlockFlagHash, 0u) ^ 1u);
}

std::uint8_t __fastcall hooked_db_usable_gun(std::uintptr_t ped) noexcept {
    const auto orig = reinterpret_cast<std::uint8_t (*)(std::uintptr_t)>(
        g_db_orig_usable_gun.load(std::memory_order_acquire));
    const auto real = orig(ped);
    if (real != 0u) return real;
    if (g_db_enabled.load(std::memory_order_relaxed) && ped &&
        ped == g_db_player.load(std::memory_order_relaxed) && db_ped_in_vehicle(ped)) {
        return db_usable_gun_without_d7(ped);
    }
    return 0u;
}

void __fastcall hooked_db_build_query(std::uintptr_t out, std::uintptr_t ped) noexcept {
    const auto orig = reinterpret_cast<void (*)(std::uintptr_t, std::uintptr_t)>(
        g_db_orig_build_query.load(std::memory_order_acquire));
    const bool match = g_db_enabled.load(std::memory_order_relaxed) && ped &&
                       ped == g_db_player.load(std::memory_order_relaxed);
    if (!match) {
        orig(out, ped);
        return;
    }
    const auto before = g_db_borrowed_cnt.load(std::memory_order_relaxed);
    orig(out, ped);
    if (g_db_borrowed_cnt.load(std::memory_order_relaxed) != before && is_canonical_ptr(out)) {
        std::uint32_t cur = 0;
        std::memcpy(&cur, reinterpret_cast<const void*>(out + 0x14), 4);
        if (cur != kPistolAnimKey) {
            std::memcpy(reinterpret_cast<void*>(out + 0x14), &kPistolAnimKey, 4);
        }
    }
}

std::uint8_t __fastcall hooked_db_can_use_weapon(
    std::uintptr_t ped,
    std::uintptr_t winfo,
    std::uintptr_t flags) noexcept {
    const auto orig = reinterpret_cast<std::uint8_t (*)(std::uintptr_t, std::uintptr_t, std::uintptr_t)>(
        g_db_orig_can_use_weapon.load(std::memory_order_acquire));
    const auto real = orig(ped, winfo, flags);
    if (real != 0u) return real;
    const auto base = g_db_base.load(std::memory_order_relaxed);
    if (base && g_db_enabled.load(std::memory_order_relaxed) && ped &&
        ped == g_db_player.load(std::memory_order_relaxed) && is_canonical_ptr(winfo) && db_ped_in_vehicle(ped)) {
        const auto has_flag = checked_function<std::uint8_t (*)(std::uintptr_t, std::uint32_t)>(
            base, fn_weapon_has_flag.rva);
        if (has_flag(winfo, kWeaponFlagFirearm) != 0u) {
            const auto anim = *reinterpret_cast<const std::uintptr_t*>(winfo + 0x28);
            if (is_canonical_ptr(anim) && *reinterpret_cast<const std::uint32_t*>(anim + 0x20) != 0u) {
                if (checked_function<std::uint8_t (*)(std::uintptr_t, std::uintptr_t)>(
                        base, rva_db_seat_clips)(ped, anim) != 0u) {
                    return 1u;
                }
            }
        }
    }
    return 0u;
}

std::uint8_t __fastcall hooked_db_can_start(
    std::uintptr_t ped,
    std::uint32_t seat_idx,
    std::uintptr_t veh,
    std::int32_t weapon_idx,
    std::uint8_t check_seat) noexcept {
    const auto orig = reinterpret_cast<std::uint8_t (*)(std::uintptr_t, std::uint32_t, std::uintptr_t, std::int32_t, std::uint8_t)>(
        g_db_orig_can_start.load(std::memory_order_acquire));
    const auto real = orig(ped, seat_idx, veh, weapon_idx, check_seat);
    if (real != 0u) return real;
    const auto base = g_db_base.load(std::memory_order_relaxed);
    if (base && g_db_enabled.load(std::memory_order_relaxed) && ped && veh &&
        ped == g_db_player.load(std::memory_order_relaxed) && db_ped_in_vehicle(ped) &&
        !g_db_in_can_start.exchange(true, std::memory_order_acq_rel)) {
        const auto ok = checked_function<std::uint8_t (*)(std::uintptr_t)>(base, rva_db_usable_gun)(ped);
        g_db_in_can_start.store(false, std::memory_order_release);
        if (ok != 0u) return 1u;
    }
    return 0u;
}

std::uint8_t __fastcall hooked_db_move_builder(
    std::uintptr_t ctx,
    std::uintptr_t out_query,
    std::uint8_t* out_has_gun_anim) noexcept {
    const auto orig = reinterpret_cast<std::uint8_t (*)(std::uintptr_t, std::uintptr_t, std::uint8_t*)>(
        g_db_orig_move_builder.load(std::memory_order_acquire));
    if (!g_db_enabled.load(std::memory_order_relaxed) || !out_has_gun_anim) {
        return orig(ctx, out_query, out_has_gun_anim);
    }
    const auto before = g_db_borrowed_cnt.load(std::memory_order_relaxed);
    const auto res = orig(ctx, out_query, out_has_gun_anim);
    if (res != 0u && g_db_borrowed_cnt.load(std::memory_order_relaxed) != before && *out_has_gun_anim == 0u) {
        *out_has_gun_anim = 1u;
    }
    return res;
}

std::uint8_t __fastcall hooked_db_move_builder2(
    std::uintptr_t ctx,
    std::uintptr_t out_query,
    std::uint8_t* out_has_gun_anim) noexcept {
    const auto orig = reinterpret_cast<std::uint8_t (*)(std::uintptr_t, std::uintptr_t, std::uint8_t*)>(
        g_db_orig_move_builder2.load(std::memory_order_acquire));
    if (!g_db_enabled.load(std::memory_order_relaxed) || !out_has_gun_anim) {
        return orig(ctx, out_query, out_has_gun_anim);
    }
    const auto before = g_db_borrowed_cnt.load(std::memory_order_relaxed);
    const auto res = orig(ctx, out_query, out_has_gun_anim);
    if (res != 0u && g_db_borrowed_cnt.load(std::memory_order_relaxed) != before && *out_has_gun_anim == 0u) {
        *out_has_gun_anim = 1u;
    }
    return res;
}

// 查询本地玩家当前是否持有枪械（非徒手），供多处驱动回调共用
inline bool db_ped_holding_firearm_winfo(std::uintptr_t base, std::uintptr_t ped) noexcept {
    const auto eid = *reinterpret_cast<const std::uint32_t*>(ped + 0x9C);
    const auto wmgr = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_equip_comp.rva)(eid);
    if (!is_canonical_ptr(wmgr)) return false;
    auto eq = *reinterpret_cast<const std::uintptr_t*>(wmgr + 0x88);
    if (!is_canonical_ptr(eq)) eq = *reinterpret_cast<const std::uintptr_t*>(wmgr + 0x90);
    if (!is_canonical_ptr(eq)) return false;
    const auto wobj = *reinterpret_cast<const std::uintptr_t*>(eq + 0x20);
    if (!is_canonical_ptr(wobj)) return false;
    const auto anim = *reinterpret_cast<const std::uintptr_t*>(wobj + 0x28);
    if (!is_canonical_ptr(anim)) return false;
    const auto winfo = *reinterpret_cast<const std::uintptr_t*>(anim + 0x10);
    if (!is_canonical_ptr(winfo) || ((*reinterpret_cast<const std::uint8_t*>(winfo + 0x351) & 0x80u) != 0u)) {
        return false;
    }
    return checked_function<std::uint8_t (*)(std::uintptr_t, std::uint32_t)>(
        base, fn_weapon_has_flag.rva)(winfo, kWeaponFlagFirearm) != 0u;
}

void __fastcall hooked_db_veh_wflag(std::uintptr_t ped) noexcept {
    const auto orig = reinterpret_cast<void (*)(std::uintptr_t)>(
        g_db_orig_veh_wflag.load(std::memory_order_acquire));
    orig(ped);
    const auto base = g_db_base.load(std::memory_order_relaxed);
    if (!base || !g_db_enabled.load(std::memory_order_relaxed) || !ped ||
        ped != g_db_player.load(std::memory_order_relaxed)) {
        return;
    }
    const auto eid = *reinterpret_cast<const std::uint32_t*>(ped + 0x9C);
    const auto c = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_comp71.rva)(eid);
    if (!is_canonical_ptr(c) || !is_in_vehicle_flags(*reinterpret_cast<const std::uint32_t*>(c + 0x10))) return;
    if ((*reinterpret_cast<const std::uint8_t*>(c + 0x54F) & 1u) != 0u) return;
    if (!db_ped_holding_firearm_winfo(base, ped)) return;

    bool active = g_db_aim_input.load(std::memory_order_relaxed) || g_db_fire_input.load(std::memory_order_relaxed);
    if (!active) {
        const auto pinfo = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_ped_player_info.rva)(eid);
        if (is_canonical_ptr(pinfo)) {
            const auto aim_ctrl = *reinterpret_cast<const std::uintptr_t*>(pinfo + 0x10A8);
            if (is_canonical_ptr(aim_ctrl)) {
                const auto ca = checked_function<std::uint8_t (*)(std::uintptr_t, std::uint8_t, std::uint8_t, std::uint32_t, std::uint8_t, std::uint8_t)>(
                    base, rva_db_is_aiming);
                const auto cb = checked_function<std::uint8_t (*)(std::uintptr_t, std::uint8_t)>(base, rva_db_is_firing);
                active = (ca(aim_ctrl, 1u, 1u, 0u, 1u, 0u) != 0u) || (cb(aim_ctrl, 1u) != 0u);
            }
        }
    }
    if (active) {
        *reinterpret_cast<std::uint8_t*>(c + 0x54F) |= 1u;
    }
}

std::uint8_t __fastcall hooked_db_aim_fire_block(std::uintptr_t aim_ctrl) noexcept {
    const auto orig = reinterpret_cast<std::uint8_t (*)(std::uintptr_t)>(
        g_db_orig_aim_fire_block.load(std::memory_order_acquire));
    const auto real = orig(aim_ctrl);
    if (real == 0u) return 0u;
    const auto base = g_db_base.load(std::memory_order_relaxed);
    if (!base || !g_db_enabled.load(std::memory_order_relaxed) || !is_canonical_ptr(aim_ctrl)) return real;
    const auto ped = *reinterpret_cast<const std::uintptr_t*>(aim_ctrl + 8);
    if (!ped || ped != g_db_player.load(std::memory_order_relaxed) || !db_ped_in_vehicle(ped)) return real;
    const auto anim = checked_function<std::uintptr_t (*)(std::uintptr_t, std::uint8_t)>(
        base, fn_equipped_anim_info.rva)(ped, 0u);
    if (is_canonical_ptr(anim)) {
        const auto winfo = *reinterpret_cast<const std::uintptr_t*>(anim + 0x10);
        if (is_canonical_ptr(winfo) &&
            checked_function<std::uint8_t (*)(std::uintptr_t, std::uint32_t)>(
                base, fn_weapon_has_flag.rva)(winfo, kWeaponFlagFirearm) != 0u) {
            if (((*reinterpret_cast<const std::uint8_t*>(winfo + 0x351) & 0x20u) != 0u) ||
                ((*reinterpret_cast<const std::uint8_t*>(winfo + 0x362) & 0x20u) != 0u)) {
                return 0u;
            }
        }
    }
    return real;
}

std::uint8_t __fastcall hooked_db_is_two_handed(std::uintptr_t tagged_ped) noexcept {
    const auto orig = reinterpret_cast<std::uint8_t (*)(std::uintptr_t)>(
        g_db_orig_is_two_handed.load(std::memory_order_acquire));
    const auto real = orig(tagged_ped);
    if (real == 0u) return 0u;
    const auto ped = tagged_ped & ~std::uintptr_t{0xFull};
    if (g_db_enabled.load(std::memory_order_relaxed) && ped &&
        ped == g_db_player.load(std::memory_order_relaxed) && db_ped_in_vehicle(ped)) {
        return 0u;
    }
    return real;
}

std::int32_t __fastcall hooked_db_choose_state(std::uintptr_t task, std::uintptr_t ped) noexcept {
    const auto orig = reinterpret_cast<std::int32_t (*)(std::uintptr_t, std::uintptr_t)>(
        g_db_orig_choose_state.load(std::memory_order_acquire));
    const auto real = orig(task, ped);
    const auto base = g_db_base.load(std::memory_order_relaxed);
    if (!base || real != 1 || !g_db_enabled.load(std::memory_order_relaxed) || !ped ||
        ped != g_db_player.load(std::memory_order_relaxed) || !db_ped_in_vehicle(ped)) {
        return real;
    }
    if (!db_ped_holding_firearm_winfo(base, ped)) return real;
    if (g_db_aim_input.load(std::memory_order_relaxed) || g_db_fire_input.load(std::memory_order_relaxed)) {
        return 2;
    }
    return real;
}

std::uint8_t __fastcall hooked_db_can_do_driveby(
    std::uintptr_t task,
    std::uintptr_t ped,
    std::uintptr_t veh) noexcept {
    const auto orig = reinterpret_cast<std::uint8_t (*)(std::uintptr_t, std::uintptr_t, std::uintptr_t)>(
        g_db_orig_can_do_driveby.load(std::memory_order_acquire));
    const auto real = orig(task, ped, veh);
    const auto base = g_db_base.load(std::memory_order_relaxed);
    if (real != 0u || !base || !veh || !g_db_enabled.load(std::memory_order_relaxed) || !ped ||
        ped != g_db_player.load(std::memory_order_relaxed) || !db_ped_in_vehicle(ped)) {
        return real;
    }
    return db_ped_holding_firearm_winfo(base, ped) ? 1u : 0u;
}

std::uint8_t __fastcall hooked_db_is_firing(std::uintptr_t aim_ctrl, std::uint8_t check_block) noexcept {
    const auto orig = reinterpret_cast<std::uint8_t (*)(std::uintptr_t, std::uint8_t)>(
        g_db_orig_is_firing.load(std::memory_order_acquire));
    const auto real = orig(aim_ctrl, check_block);
    if (real != 0u) return real;
    if (!g_db_enabled.load(std::memory_order_relaxed) || !g_db_fire_input.load(std::memory_order_relaxed) ||
        !is_canonical_ptr(aim_ctrl)) {
        return 0u;
    }
    const auto ped = *reinterpret_cast<const std::uintptr_t*>(aim_ctrl + 8);
    if (ped && ped == g_db_player.load(std::memory_order_relaxed) && db_ped_in_vehicle(ped)) return 1u;
    return 0u;
}

std::uint8_t __fastcall hooked_db_is_aiming(
    std::uintptr_t aim_ctrl,
    std::uint8_t a2,
    std::uint32_t a3,
    std::uint8_t a4,
    std::uint8_t a5,
    std::uint8_t a6) noexcept {
    const auto orig = reinterpret_cast<std::uint8_t (*)(std::uintptr_t, std::uint8_t, std::uint32_t, std::uint8_t, std::uint8_t, std::uint8_t)>(
        g_db_orig_is_aiming.load(std::memory_order_acquire));
    const auto real = orig(aim_ctrl, a2, a3, a4, a5, a6);
    if (real != 0u) return real;
    if (!g_db_enabled.load(std::memory_order_relaxed) || !is_canonical_ptr(aim_ctrl)) return 0u;
    if (!g_db_aim_input.load(std::memory_order_relaxed) && !g_db_fire_input.load(std::memory_order_relaxed)) {
        return 0u;
    }
    const auto ped = *reinterpret_cast<const std::uintptr_t*>(aim_ctrl + 8);
    if (ped && ped == g_db_player.load(std::memory_order_relaxed) && db_ped_in_vehicle(ped)) return 1u;
    return 0u;
}

std::uint8_t __fastcall hooked_db_aiming_raw(std::uintptr_t aim_ctrl, std::uint8_t check_block) noexcept {
    const auto orig = reinterpret_cast<std::uint8_t (*)(std::uintptr_t, std::uint8_t)>(
        g_db_orig_aiming_raw.load(std::memory_order_acquire));
    const auto real = orig(aim_ctrl, check_block);
    if (real != 0u) return real;
    if (!g_db_enabled.load(std::memory_order_relaxed) || !is_canonical_ptr(aim_ctrl)) return 0u;
    if (!g_db_aim_input.load(std::memory_order_relaxed) && !g_db_fire_input.load(std::memory_order_relaxed)) {
        return 0u;
    }
    const auto ped = *reinterpret_cast<const std::uintptr_t*>(aim_ctrl + 8);
    if (ped && ped == g_db_player.load(std::memory_order_relaxed) && db_ped_in_vehicle(ped)) return 1u;
    return 0u;
}

std::uint32_t __fastcall hooked_db_can_fire_inner(std::uintptr_t task, std::uintptr_t ped) noexcept {
    const auto orig = reinterpret_cast<std::uint32_t (*)(std::uintptr_t, std::uintptr_t)>(
        g_db_orig_can_fire_inner.load(std::memory_order_acquire));
    const auto real = orig(task, ped);
    if (!g_db_enabled.load(std::memory_order_relaxed) || !ped ||
        ped != g_db_player.load(std::memory_order_relaxed) || real == 1u) {
        return real;
    }
    if ((real == 0x1C5u || real == 0x1E0u) && db_ped_in_vehicle(ped)) return 1u;
    return real;
}

float __fastcall hooked_db_trigger_axis(std::uintptr_t aim_ctrl) noexcept {
    const auto orig = reinterpret_cast<float (*)(std::uintptr_t)>(
        g_db_orig_trigger_axis.load(std::memory_order_acquire));
    const float real = orig(aim_ctrl);
    if (real >= 0.5f) return real;
    if (!g_db_enabled.load(std::memory_order_relaxed) || !g_db_fire_input.load(std::memory_order_relaxed) ||
        !is_canonical_ptr(aim_ctrl)) {
        return real;
    }
    const auto ped = *reinterpret_cast<const std::uintptr_t*>(aim_ctrl + 8);
    if (ped && ped == g_db_player.load(std::memory_order_relaxed) && db_ped_in_vehicle(ped)) return 1.0f;
    return real;
}

ReversibleDetour g_db_detours[20]{
    {rva_db_lookup, sizeof(kDbLookupSig), kDbLookupSig, hash_db_lookup_32, reinterpret_cast<const void*>(&hooked_db_lookup), &g_db_orig_lookup, {}, nullptr, nullptr, false},
    {rva_db_seat_clips, sizeof(kDbSeatClipsSig), kDbSeatClipsSig, hash_db_seat_clips_32, reinterpret_cast<const void*>(&hooked_db_seat_clips), &g_db_orig_seat_clips, {}, nullptr, nullptr, false},
    {rva_db_seat_driveby, sizeof(kDbSeatDrivebySig), kDbSeatDrivebySig, hash_db_seat_driveby_32, reinterpret_cast<const void*>(&hooked_db_seat_driveby), &g_db_orig_seat_driveby, {}, nullptr, nullptr, false},
    {rva_db_seat_allowlist, sizeof(kDbSeatAllowlistSig), kDbSeatAllowlistSig, hash_db_seat_allowlist_32, reinterpret_cast<const void*>(&hooked_db_seat_allowlist), &g_db_orig_seat_allowlist, {}, nullptr, nullptr, false},
    {rva_db_usable_gun, sizeof(kDbUsableGunSig), kDbUsableGunSig, hash_db_usable_gun_32, reinterpret_cast<const void*>(&hooked_db_usable_gun), &g_db_orig_usable_gun, {}, nullptr, nullptr, false},
    {rva_db_build_query, sizeof(kDbBuildQuerySig), kDbBuildQuerySig, hash_db_build_query_32, reinterpret_cast<const void*>(&hooked_db_build_query), &g_db_orig_build_query, {}, nullptr, nullptr, false},
    {rva_db_can_use_weapon, sizeof(kDbCanUseWeaponSig), kDbCanUseWeaponSig, hash_db_can_use_weapon_32, reinterpret_cast<const void*>(&hooked_db_can_use_weapon), &g_db_orig_can_use_weapon, {}, nullptr, nullptr, false},
    {rva_db_can_start, sizeof(kDbCanStartSig), kDbCanStartSig, hash_db_can_start_32, reinterpret_cast<const void*>(&hooked_db_can_start), &g_db_orig_can_start, {}, nullptr, nullptr, false},
    {rva_db_move_builder, sizeof(kDbMoveBuilderSig), kDbMoveBuilderSig, hash_db_move_builder_32, reinterpret_cast<const void*>(&hooked_db_move_builder), &g_db_orig_move_builder, {}, nullptr, nullptr, false},
    {rva_db_move_builder2, sizeof(kDbMoveBuilder2Sig), kDbMoveBuilder2Sig, hash_db_move_builder2_32, reinterpret_cast<const void*>(&hooked_db_move_builder2), &g_db_orig_move_builder2, {}, nullptr, nullptr, false},
    {rva_db_veh_wflag, sizeof(kDbVehWflagSig), kDbVehWflagSig, hash_db_veh_wflag_32, reinterpret_cast<const void*>(&hooked_db_veh_wflag), &g_db_orig_veh_wflag, {}, nullptr, nullptr, false},
    {rva_db_aim_fire_block, sizeof(kDbAimFireBlockSig), kDbAimFireBlockSig, hash_db_aim_fire_block_32, reinterpret_cast<const void*>(&hooked_db_aim_fire_block), &g_db_orig_aim_fire_block, {}, nullptr, nullptr, false},
    {rva_db_is_two_handed, sizeof(kDbIsTwoHandedSig), kDbIsTwoHandedSig, hash_db_is_two_handed_32, reinterpret_cast<const void*>(&hooked_db_is_two_handed), &g_db_orig_is_two_handed, {}, nullptr, nullptr, false},
    {rva_db_choose_state, sizeof(kDbChooseStateSig), kDbChooseStateSig, hash_db_choose_state_32, reinterpret_cast<const void*>(&hooked_db_choose_state), &g_db_orig_choose_state, {}, nullptr, nullptr, false},
    {rva_db_can_do_driveby, sizeof(kDbCanDoDrivebySig), kDbCanDoDrivebySig, hash_db_can_do_driveby_32, reinterpret_cast<const void*>(&hooked_db_can_do_driveby), &g_db_orig_can_do_driveby, {}, nullptr, nullptr, false},
    {rva_db_is_firing, sizeof(kDbIsFiringSig), kDbIsFiringSig, hash_db_is_firing_32, reinterpret_cast<const void*>(&hooked_db_is_firing), &g_db_orig_is_firing, {}, nullptr, nullptr, false},
    {rva_db_is_aiming, sizeof(kDbIsAimingSig), kDbIsAimingSig, hash_db_is_aiming_32, reinterpret_cast<const void*>(&hooked_db_is_aiming), &g_db_orig_is_aiming, {}, nullptr, nullptr, false},
    {rva_db_aiming_raw, sizeof(kDbAimingRawSig), kDbAimingRawSig, hash_db_aiming_raw_32, reinterpret_cast<const void*>(&hooked_db_aiming_raw), &g_db_orig_aiming_raw, {}, nullptr, nullptr, false},
    {rva_db_can_fire_inner, sizeof(kDbCanFireInnerSig), kDbCanFireInnerSig, hash_db_can_fire_inner_32, reinterpret_cast<const void*>(&hooked_db_can_fire_inner), &g_db_orig_can_fire_inner, {}, nullptr, nullptr, false},
    {rva_db_trigger_axis, sizeof(kDbTriggerAxisSig), kDbTriggerAxisSig, hash_db_trigger_axis_32, reinterpret_cast<const void*>(&hooked_db_trigger_axis), &g_db_orig_trigger_axis, {}, nullptr, nullptr, false},
};

v5_world::CallGate g_db_table_gates[4]{
    {kDbTableCallRvas[0], kDbTableCallHashes[0], {}, {}, nullptr, false},
    {kDbTableCallRvas[1], kDbTableCallHashes[1], {}, {}, nullptr, false},
    {kDbTableCallRvas[2], kDbTableCallHashes[2], {}, {}, nullptr, false},
    {kDbTableCallRvas[3], kDbTableCallHashes[3], {}, {}, nullptr, false},
};

ReversibleNopPatch g_db_null_guards[4]{
    {0x017A08E8, 2, kDbNullGuard1Bytes, false},
    {0x0360A688, 6, kDbNullGuard2Bytes, false},
    {0x0360A988, 6, kDbNullGuard3Bytes, false},
    {0x046CF02B, 6, kDbNullGuard4Bytes, false},
};

bool g_db_hooks_installed = false;

inline bool sync_driveby_hooks(std::uintptr_t base, bool want_on, bool helpers_ready) noexcept {
    g_db_base.store(base, std::memory_order_release);
    if (!want_on) {
        g_db_enabled.store(false, std::memory_order_release);
        g_db_player.store(0, std::memory_order_release);
        g_db_player_veh.store(0, std::memory_order_release);
        g_db_aim_input.store(false, std::memory_order_release);
        g_db_fire_input.store(false, std::memory_order_release);
        db_reset_session();
        if (g_db_hooks_installed) {
            // 严格逆序还原：先恢复 4 处空表 je 守卫，再恢复 4 处直调点，最后恢复 20 处函数入口
            for (int i = 0; i < 4; ++i) uninstall_reversible_nop(base, g_db_null_guards[i]);
            for (int i = 0; i < 4; ++i) v5_world::restore_call_gate(base, g_db_table_gates[i]);
            for (int i = 19; i >= 0; --i) uninstall_reversible_detour(g_db_detours[i]);
            g_db_hooks_installed = false;
        }
        return false;
    }
    if (!helpers_ready) return false;
    if (!g_db_hooks_installed) {
        // 先安装核心 lookup + seat_clips，两处任一失败则立刻回滚
        if (!install_reversible_detour(base, g_db_detours[0], true) ||
            !install_reversible_detour(base, g_db_detours[1], true)) {
            uninstall_reversible_detour(g_db_detours[1]);
            uninstall_reversible_detour(g_db_detours[0]);
            return false;
        }
        for (int i = 2; i < 20; ++i) {
            install_reversible_detour(base, g_db_detours[i], true);
        }
        bool all_table_ok = true;
        for (int i = 0; i < 4; ++i) {
            if (!v5_world::install_call_gate(base, g_db_table_gates[i], reinterpret_cast<void*>(&hooked_db_table_driveby))) {
                all_table_ok = false;
            }
        }
        if (all_table_ok) {
            for (int i = 0; i < 4; ++i) install_reversible_nop(base, g_db_null_guards[i]);
        } else {
            for (int i = 0; i < 4; ++i) v5_world::restore_call_gate(base, g_db_table_gates[i]);
        }
        g_db_hooks_installed = true;
    }
    return g_db_hooks_installed;
}

// ============================================================================
// 7. 模块 C：双持 3D 武器异步创建回调缓冲（零堆分配）
// ============================================================================

#pragma warning(push)
#pragma warning(disable : 4324)
struct alignas(32) WeaponObjClosure {
    const std::uint32_t* ctx;
    std::uintptr_t invoke;
    std::uintptr_t copy;
    std::uintptr_t destroy;
};
struct alignas(32) WeaponObjParams {
    std::uint8_t bytes[0x100];
};
struct alignas(16) Float4Aligned {
    float v[4];
};
#pragma warning(pop)

struct DoneWeaponObj {
    std::uint32_t req_id;
    std::uintptr_t obj;
};

SRWLOCK g_dw_done_lock = SRWLOCK_INIT;
DoneWeaponObj g_dw_done_ring[16]{};
std::size_t g_dw_done_count = 0;
std::atomic<std::uint32_t> g_dw_token_gen{1};

void dw_push_done(std::uint32_t req_id, std::uintptr_t obj) noexcept {
    AcquireSRWLockExclusive(&g_dw_done_lock);
    if (g_dw_done_count < 16) {
        g_dw_done_ring[g_dw_done_count++] = {req_id, obj};
    }
    ReleaseSRWLockExclusive(&g_dw_done_lock);
}

void __cdecl dw_on_created(const std::uint32_t*, std::uint32_t req, std::uintptr_t obj) noexcept {
    dw_push_done(req, obj);
}

void __cdecl dw_on_failed(const std::uint32_t*, std::uint32_t req) noexcept {
    dw_push_done(req, 0);
}

bool __cdecl dw_keep_cb(const std::uint32_t*) noexcept { return true; }

void __cdecl dw_copy_ctx(std::uint32_t* dst, const std::uint32_t* src) noexcept {
    if (dst && src) *dst = *src;
}

void __cdecl dw_drop_ctx(std::uint32_t*) noexcept {}

// ============================================================================
// 8. Phase 2 统一运行时状态与入口绑定
// ============================================================================

struct GaragePendingSpawn {
    bool active{};
    bool submitted{};
    V5GarageVehicleRecord rec{};
    std::uint64_t model_hash64{};
    Position spot{};
    float heading{};
    ULONGLONG started_ms{};
    ULONGLONG submitted_ms{};
    std::uint32_t seq{};
};

struct GarageSettlingWatch {
    bool active{};
    std::uint32_t handle{};
    ULONGLONG spawned_ms{};
    bool lights_rebuilt{};
};

struct OffhandState {
    bool active{};
    std::uintptr_t obj_ptr{};
    std::uint32_t obj_handle{};
    GameRef obj_ref{};
    std::uint64_t key{};
    std::uintptr_t ped_ptr{};
    std::int32_t bone_idx{-1};
    bool clasped{};
    Vec3f attached_pos{};
    Vec3f attached_rot{};
    ULONGLONG attached_ms{};
    float muzzle_len{0.24f};

    bool pending{};
    std::uint32_t pending_req{};
    std::uint64_t pending_key{};
    std::uintptr_t pending_ped{};
    ULONGLONG pending_since_ms{};
    ULONGLONG retry_after_ms{};
};

struct Phase2State {
    std::uintptr_t base{};
    bool bound{};
    bool has_tracker_natives{};
    bool has_part_ops{};
    bool has_garage_spawn{};
    bool has_tint_tyre{};
    bool has_dual_wield{};
    bool has_ptfx{};
    bool has_controls{};
    bool has_driveby_helpers{};

    // 追踪器自动剥离状态
    std::uint32_t last_entered_veh{};
    std::uint32_t stripped_ring[32]{};
    std::size_t stripped_ring_head{};
    std::uint32_t trackers_stripped{};

    // 个人车库异步生成与落稳守卫状态
    GaragePendingSpawn pending_spawn{};
    GarageSettlingWatch settling[4]{};
    std::uint32_t spawned_handles[12]{};
    std::uint32_t next_cmd_seq{1};
    std::uint32_t last_cmd_seq{};
    std::int32_t last_cmd_status{};

    // 双持状态
    OffhandState offhand{};
    bool dw_primed{};
    std::uint32_t dw_last_fired_ms{};
    ULONGLONG dw_last_offhand_ms{};
    ULONGLONG dw_last_attack_ms{};
    std::uint32_t dw_shots{};

    // Drive-By 车内拔枪记忆状态
    bool db_was_in_veh{};
    std::uintptr_t db_last_veh{};
    std::uint32_t db_last_firearm{};
    std::uint32_t db_held_on_foot{};
    ULONGLONG db_draw_until_ms{};
    ULONGLONG db_last_draw_try_ms{};

    // 同帧脚本线程去重
    std::uint32_t last_game_frame{};
    std::uint32_t last_tick_flags{};
};

Phase2State g_p2{};

inline void ensure_p2_bound(std::uintptr_t base) noexcept {
    if (!base || (g_p2.bound && g_p2.base == base)) return;
    g_p2 = {};
    g_p2.base = base;
    g_p2.bound = true;
    if (!checked_build(base)) return;

    g_p2.has_tracker_natives = supported(base, {
        fn_cmd_set_entity_can_be_stolen, fn_set_vehicle_is_stolen, fn_is_vehicle_stolen,
        fn_set_vehicle_has_been_owned, fn_set_vehicle_infl_wanted, fn_set_vehicle_alarm,
        fn_is_vehicle_alarm_act, fn_set_vehicle_undriveable, fn_stop_bringing_halt,
        fn_set_vehicle_doors_locked, fn_set_doors_locked_all, fn_set_dont_allow_enter,
        fn_set_vehicle_engine_on, fn_get_vehicle_engine_hp, fn_set_vehicle_engine_hp,
        fn_set_considered_by_player, fn_set_can_save_in_garage, fn_set_needs_hotwired,
        fn_cmd_clear_immob_b, fn_set_not_stealable_amb, fn_get_blip_from_entity, fn_clear_blip,
        fn_decor_remove});

    g_p2.has_part_ops = supported(base, {
        fn_vehicle_of, fn_part_holder, fn_veh_appearance_comp, fn_remove_part, fn_add_part,
        fn_veh_parts_comp, fn_rebuild_lights});

    g_p2.has_garage_spawn = supported(base, {
        fn_create_vehicle, fn_place_on_ground, fn_activate_physics, fn_get_entity_coords,
        fn_get_entity_heading, fn_set_coords_and_heading, fn_get_entity_model, fn_is_model_valid,
        fn_is_model_a_vehicle, fn_request_model, fn_has_model_loaded, fn_release_model,
        fn_request_collision, fn_get_ground_z, fn_get_entity_rotation, fn_set_entity_rotation,
        fn_veh_model_hash_at, fn_get_wheel_count});

    g_p2.has_tint_tyre = supported(base, {
        fn_entity_shader_params, fn_set_vehicle_tint_rgb, fn_set_tyres_can_burst, fn_get_tyres_can_burst});

    g_p2.has_dual_wield = supported(base, {
        fn_equip_comp, fn_obj_params_init, fn_obj_params_from_wdesc, fn_obj_create_async,
        fn_obj_get_cweapon, fn_obj_destroy, fn_shoot_ignore_entity, fn_shoot_basic,
        fn_attach_entity_to_entity, fn_detach_entity, fn_set_entity_collision,
        fn_get_entity_local_bbox, fn_ped_intel}) &&
        matches(base, rva_object_pool_read, 7, hash_object_pool_read);

    g_p2.has_ptfx = supported(base, {fn_ptfx_trigger}) &&
        matches(base, rva_ptfx_lists_read, 7, hash_ptfx_lists_read) &&
        matches(base, rva_ptfx_mask_read, 16, hash_ptfx_mask_read);

    g_p2.has_controls = supported(base, {
        fn_is_control_pressed, fn_is_control_just_pressed, fn_get_control_normal,
        fn_set_current_ped_weapon, fn_get_ped_ammo_type});

    g_p2.has_driveby_helpers = supported(base, {
        fn_comp71, fn_ped_intel, fn_equip_comp, fn_ped_driveby_comp, fn_driveby_state_flag,
        fn_ped_block_flag, fn_weapon_has_flag, fn_ped_player_info, fn_equipped_anim_info,
        fn_table_driveby});

    g_db_layout_mgr_ok.store(supported(base, {fn_layout_lookup}), std::memory_order_release);
}

// ============================================================================
// 9. 实体/载具池辅助（读取模型哈希、坐标、是否摩托、查找附近载具）
// ============================================================================

inline bool make_script_ref(std::uintptr_t base, std::uintptr_t entity, GameRef& out) noexcept {
    out = {};
    esp_cyberware::ScriptHandle16 h16{};
    if (!esp_cyberware::get_script_handle_16(base, entity, h16)) return false;
    std::memcpy(&out.a, &h16.w[0], 8);
    std::memcpy(&out.b, &h16.w[2], 8);
    return !out.empty();
}

inline std::uint64_t read_entity_model64(std::uintptr_t entity) noexcept {
    std::uintptr_t arch = 0;
    std::uint64_t hash64 = 0;
    if (!entity || !read_game_value(entity + 0x20, arch) || !is_canonical_ptr(arch)) return 0;
    if (!read_game_value(arch + 0x60, hash64)) return 0;
    return hash64;
}

inline bool read_entity_basis_and_pos(std::uintptr_t entity, Vec3f& out_pos, Mat3f& out_basis) noexcept {
    Position p{};
    if (!police_v24::read_position(entity, p)) return false;
    float r[3]{}, f[3]{}, u[3]{};
    if (!read_game_value(entity + 0x40, r) || !read_game_value(entity + 0x50, f) ||
        !read_game_value(entity + 0x60, u)) {
        return false;
    }
    out_pos = {p.x, p.y, p.z};
    out_basis = {{{r[0], r[1], r[2]}, {f[0], f[1], f[2]}, {u[0], u[1], u[2]}}};
    return v3_finite(out_pos) && v3_finite(out_basis.c[0]) && v3_finite(out_basis.c[1]) && v3_finite(out_basis.c[2]);
}

inline bool detect_vehicle_is_bike(std::uintptr_t base, std::uintptr_t veh_ent, const GameRef& vref) noexcept {
    std::uint8_t vtype = 0xFFu;
    if (veh_ent && read_game_value(veh_ent + 0xFA, vtype)) {
        if (vtype == 7u || vtype == 8u) return true; // 7=摩托车, 8=自行车
    }
    if (g_p2.has_garage_spawn && !vref.empty()) {
        const auto wheels = guarded_ammo_vm<std::int32_t>(base, fn_get_wheel_count, vref.a, vref.b);
        if (wheels == 2) return true;
    }
    return false;
}

inline bool find_target_vehicle(
    std::uintptr_t base,
    const GameRef& me_ref,
    Position me_pos,
    float max_radius,
    GameRef& out_ref,
    std::uintptr_t& out_ent,
    std::uint32_t& out_handle,
    bool& out_seated) noexcept {
    out_ref = {};
    out_ent = 0;
    out_handle = 0;
    out_seated = false;

    const auto cur_v = vehicle(base, me_ref);
    if (!cur_v.empty()) {
        const auto ent = resolve_entity_ref(base, cur_v);
        std::uint32_t h = 0;
        if (ent && read_game_value(ent + 0x9C, h) && valid_entity(base, h, vehicle_kind) == ent) {
            out_ref = cur_v;
            out_ent = ent;
            out_handle = h;
            out_seated = true;
            return true;
        }
    }

    if (max_radius <= 0.0f || !valid_position(me_pos)) return false;
    EntityPoolHeader header{};
    if (!esp_v1::read_pool_header(base, vehicle_kind, header)) return false;

    const float max_d2 = max_radius * max_radius;
    float best_d2 = max_d2;
    std::uintptr_t best_ent = 0;
    std::uint32_t best_h = 0;

    constexpr std::uint32_t kBatch = 64;
    std::uint32_t marks[kBatch]{};
    for (std::uint32_t begin = 0; begin < header.count; begin += kBatch) {
        const auto take = (header.count - begin) < kBatch ? (header.count - begin) : kBatch;
        SIZE_T got = 0;
        if (!ReadProcessMemory(GetCurrentProcess(),
                reinterpret_cast<const void*>(header.marks + std::uintptr_t(begin) * sizeof(marks[0])),
                marks, take * sizeof(marks[0]), &got) || got != take * sizeof(marks[0])) {
            break;
        }
        for (std::uint32_t j = 0; j < take; ++j) {
            if ((marks[j] & header.occupied_mask) != header.occupied_mask) continue;
            const auto idx = begin + j;
            const auto ent = header.entries + std::uintptr_t(idx) * header.stride;
            std::uint32_t h = 0;
            Position pos{};
            if (!read_game_value(ent + 0x9C, h) || ((h >> 17) & 0x1Fu) != vehicle_kind ||
                (h & 0x1FFFFu) != idx || !police_v24::read_position(ent, pos)) {
                continue;
            }
            const float dx = pos.x - me_pos.x, dy = pos.y - me_pos.y, dz = pos.z - me_pos.z;
            const float d2 = dx * dx + dy * dy + dz * dz;
            if (d2 < best_d2) {
                best_d2 = d2;
                best_ent = ent;
                best_h = h;
            }
        }
    }
    if (!best_ent) return false;
    GameRef ref{};
    if (!make_script_ref(base, best_ent, ref) || !ammo_entity_exists(base, ref)) return false;
    out_ref = ref;
    out_ent = best_ent;
    out_handle = best_h;
    out_seated = false;
    return true;
}

inline std::size_t collect_nearby_vehicle_positions(
    std::uintptr_t base,
    Position center,
    float radius,
    Position* out_buf,
    std::size_t max_out) noexcept {
    if (!out_buf || max_out == 0 || !valid_position(center)) return 0;
    EntityPoolHeader header{};
    if (!esp_v1::read_pool_header(base, vehicle_kind, header)) return 0;

    const float r2 = radius * radius;
    std::size_t n = 0;
    constexpr std::uint32_t kBatch = 64;
    std::uint32_t marks[kBatch]{};
    for (std::uint32_t begin = 0; begin < header.count && n < max_out; begin += kBatch) {
        const auto take = (header.count - begin) < kBatch ? (header.count - begin) : kBatch;
        SIZE_T got = 0;
        if (!ReadProcessMemory(GetCurrentProcess(),
                reinterpret_cast<const void*>(header.marks + std::uintptr_t(begin) * sizeof(marks[0])),
                marks, take * sizeof(marks[0]), &got) || got != take * sizeof(marks[0])) {
            break;
        }
        for (std::uint32_t j = 0; j < take && n < max_out; ++j) {
            if ((marks[j] & header.occupied_mask) != header.occupied_mask) continue;
            const auto idx = begin + j;
            const auto ent = header.entries + std::uintptr_t(idx) * header.stride;
            std::uint32_t h = 0;
            Position pos{};
            if (!read_game_value(ent + 0x9C, h) || ((h >> 17) & 0x1Fu) != vehicle_kind ||
                (h & 0x1FFFFu) != idx || !police_v24::read_position(ent, pos)) {
                continue;
            }
            const float dx = pos.x - center.x, dy = pos.y - center.y, dz = pos.z - center.z;
            if (dx * dx + dy * dy + dz * dz <= r2) {
                out_buf[n++] = pos;
            }
        }
    }
    return n;
}

// ============================================================================
// 10. 模块 D：追踪器剥离、配件读写与车库生成收尾
// ============================================================================

inline std::uint32_t read_vehicle_part_keys(
    std::uintptr_t base,
    std::uint32_t veh_handle,
    std::uint32_t* out_keys,
    std::uint32_t max_keys,
    bool exclude_trackers,
    std::uintptr_t* out_holder = nullptr) noexcept {
    if (out_holder) *out_holder = 0;
    if (!g_p2.has_part_ops || !veh_handle) return 0;
    const auto holder = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_part_holder.rva)(veh_handle);
    if (!is_canonical_ptr(holder)) return 0;
    if (out_holder) *out_holder = holder;

    std::uint32_t count = 0;
    std::uintptr_t list = 0;
    if (!read_game_value(holder + 0x304, count) || !read_game_value(holder + 0x308, list)) return 0;
    if (count > 256) count = 256;
    if (count == 0 || !is_canonical_ptr(list)) return 0;

    std::uint32_t written = 0;
    for (std::uint32_t i = 0; i < count && written < max_keys; ++i) {
        std::uintptr_t entry = 0;
        std::uint32_t key = 0;
        if (!read_game_value(list + std::uintptr_t(i) * 8u, entry) || !is_canonical_ptr(entry) ||
            !read_game_value(entry + 0x20, key) || key == 0u) {
            continue;
        }
        if (exclude_trackers && is_tracker_part_hash(key)) continue;
        out_keys[written++] = key;
    }
    return written;
}

inline bool remove_tracker_parts_direct(std::uintptr_t base, std::uint32_t veh_handle) noexcept {
    if (!g_p2.has_part_ops || !veh_handle) return false;
    std::uint32_t keys[64]{};
    std::uintptr_t holder = 0;
    const auto n = read_vehicle_part_keys(base, veh_handle, keys, 64, false, &holder);
    if (!holder || n == 0) return false;

    std::uintptr_t owner = 0;
    std::uint8_t kind = 0;
    if (!read_game_value(holder + 8, owner)) return false;
    owner &= ~std::uintptr_t{0xFull};
    if (!is_canonical_ptr(owner) || !read_game_value(owner + 0x30, kind) || kind != vehicle_kind) return false;

    bool removed = false;
    const auto rm_fn = checked_function<void (*)(std::uintptr_t, std::uint32_t, std::uint32_t)>(
        base, fn_remove_part.rva);
    for (std::uint32_t i = 0; i < n; ++i) {
        if (is_tracker_part_hash(keys[i])) {
            rm_fn(holder, keys[i], 0u);
            removed = true;
        }
    }
    return removed;
}

inline void fit_vehicle_parts_direct(
    std::uintptr_t base,
    std::uint32_t veh_handle,
    const std::uint32_t* wanted,
    std::uint32_t wanted_count) noexcept {
    if (!g_p2.has_part_ops || !veh_handle || !wanted || wanted_count == 0) return;
    std::uint32_t have[64]{};
    std::uintptr_t holder = 0;
    const auto have_n = read_vehicle_part_keys(base, veh_handle, have, 64, false, &holder);
    if (!holder) return;

    std::uintptr_t owner = 0;
    std::uint8_t kind = 0;
    if (!read_game_value(holder + 8, owner)) return;
    owner &= ~std::uintptr_t{0xFull};
    if (!is_canonical_ptr(owner) || !read_game_value(owner + 0x30, kind) || kind != vehicle_kind) return;

    auto contains = [](const std::uint32_t* arr, std::uint32_t cnt, std::uint32_t v) -> bool {
        for (std::uint32_t i = 0; i < cnt; ++i) {
            if (arr[i] == v) return true;
        }
        return false;
    };

    const auto rm_fn = checked_function<void (*)(std::uintptr_t, std::uint32_t, std::uint32_t)>(
        base, fn_remove_part.rva);
    const auto add_fn = checked_function<void (*)(std::uintptr_t, std::uint32_t)>(base, fn_add_part.rva);

    // 先卸载与目标清单冲突的原厂配件（含追踪器），避免原厂涂装与自定义涂装叠层
    for (std::uint32_t i = 0; i < have_n; ++i) {
        if (have[i] != 0u && !contains(wanted, wanted_count, have[i])) {
            rm_fn(holder, have[i], 0u);
        }
    }
    for (std::uint32_t i = 0; i < wanted_count; ++i) {
        if (wanted[i] != 0u && !is_tracker_part_hash(wanted[i]) && !contains(have, have_n, wanted[i])) {
            add_fn(holder, wanted[i]);
        }
    }
}

inline void rebuild_vehicle_lights_direct(std::uintptr_t base, std::uint32_t veh_handle) noexcept {
    if (!g_p2.has_part_ops || !veh_handle) return;
    const auto comp = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_veh_parts_comp.rva)(veh_handle);
    if (is_canonical_ptr(comp)) {
        checked_function<void (*)(std::uintptr_t)>(base, fn_rebuild_lights.rva)(comp);
    }
}

inline bool strip_vehicle_security_locked(
    std::uintptr_t base,
    const GameRef& vref,
    std::uint32_t veh_handle,
    bool start_engine) noexcept {
    if (vref.empty() || !ammo_entity_exists(base, vref)) return false;

    // 1. 直接剥离实体追踪器配件与改装店拒修标记
    remove_tracker_parts_direct(base, veh_handle);

    if (g_p2.has_tracker_natives) {
        guarded_ammo_vm(base, fn_decor_remove, vref.a, vref.b, static_cast<Cell>(static_cast<std::uint32_t>(kDecorNoServiceTag)));

        // 2. 按核验极性调用全部 13 个防盗/追踪/锁止/所有权布尔原生
        struct BoolNative { GameEntry entry; std::uint64_t val; };
        const BoolNative calls[13]{
            {fn_cmd_set_entity_can_be_stolen, 0u}, // false 置位 Comp30+0xE0 bit2，彻底切断 GPS 追踪器与犯罪重打标
            {fn_set_vehicle_is_stolen, 0u},
            {fn_set_vehicle_has_been_owned, 1u},
            {fn_set_considered_by_player, 1u},
            {fn_set_can_save_in_garage, 1u},
            {fn_set_not_stealable_amb, 1u},
            {fn_set_vehicle_infl_wanted, 0u},
            {fn_set_vehicle_alarm, 0u},
            {fn_set_vehicle_undriveable, 0u},
            {fn_set_needs_hotwired, 0u},           // 清除防盗锁止 bit13
            {fn_cmd_clear_immob_b, 0u},            // 清除防盗锁止 bit12
            {fn_set_doors_locked_all, 0u},
            {fn_set_dont_allow_enter, 0u},
        };
        for (int i = 0; i < 13; ++i) {
            guarded_ammo_vm(base, calls[i].entry, vref.a, vref.b, calls[i].val);
        }

        // 3. 解除远程逼停并解锁车门
        guarded_ammo_vm(base, fn_stop_bringing_halt, vref.a, vref.b);
        guarded_ammo_vm(base, fn_set_vehicle_doors_locked, vref.a, vref.b, 1u);

        // 4. 恢复被锁止损坏的引擎生命并按需点火
        const float hp = guarded_ammo_vm<float>(base, fn_get_vehicle_engine_hp, vref.a, vref.b);
        if (std::isfinite(hp) && hp < 900.0f) {
            guarded_ammo_vm(base, fn_set_vehicle_engine_hp, vref.a, vref.b, cell(1000.0f));
        }
        if (start_engine) {
            guarded_ammo_vm(base, fn_set_vehicle_engine_on, vref.a, vref.b, 1u, 1u, 0u);
        }

        // 5. 清除载具上可能残留的追踪器地图图标
        const auto blip = guarded_ammo_vm<std::uint32_t>(base, fn_get_blip_from_entity, vref.a, vref.b, 0u);
        if (blip != 0u) {
            guarded_ammo_vm(base, fn_clear_blip, blip);
        }
    }

    // 记录已剥离句柄环形表，防止同一车辆重复计数
    bool known = false;
    for (int i = 0; i < 32; ++i) {
        if (g_p2.stripped_ring[i] == veh_handle) { known = true; break; }
    }
    if (!known && veh_handle != 0u) {
        g_p2.stripped_ring[g_p2.stripped_ring_head] = veh_handle;
        g_p2.stripped_ring_head = (g_p2.stripped_ring_head + 1u) % 32u;
    }
    ++g_p2.trackers_stripped;
    return true;
}

inline void step_auto_strip_tracker(std::uintptr_t base, const GameRef& me_ref) noexcept {
    const auto vref = vehicle(base, me_ref);
    if (vref.empty()) {
        g_p2.last_entered_veh = 0u;
        return;
    }
    const auto ent = resolve_entity_ref(base, vref);
    std::uint32_t handle = 0;
    if (!ent || !read_game_value(ent + 0x9C, handle) || valid_entity(base, handle, vehicle_kind) != ent) return;

    bool should_strip = (handle != g_p2.last_entered_veh);
    if (!should_strip && g_p2.has_tracker_natives) {
        const auto stolen = guarded_ammo_vm<std::uint8_t>(base, fn_is_vehicle_stolen, vref.a, vref.b);
        const auto alarm = guarded_ammo_vm<std::uint8_t>(base, fn_is_vehicle_alarm_act, vref.a, vref.b);
        if (stolen != 0u || alarm != 0u) should_strip = true;
    }
    if (should_strip) {
        g_p2.last_entered_veh = handle;
        strip_vehicle_security_locked(base, vref, handle, true);
    }
}

// 从 32 位低哈希反查 64 位车型哈希（兼容未带 V6G2 扩展头的记录）
inline std::uint64_t resolve_model64_from_record(std::uintptr_t base, const V5GarageVehicleRecord& rec) noexcept {
    std::uint32_t hi = 0u, part_cnt = 0u;
    std::uint32_t parts[kGarageMaxExtParts]{};
    if (unpack_garage_ext(rec, hi, parts, part_cnt) && (hi != 0u || rec.model_hash != 0u)) {
        return (static_cast<std::uint64_t>(hi) << 32) | static_cast<std::uint64_t>(rec.model_hash);
    }
    if (rec.model_hash == 0u) return 0ull;
    if (g_p2.has_garage_spawn) {
        std::uintptr_t pool = 0;
        if (read_game_value(base + rva_vehicle_model_pool, pool) && is_canonical_ptr(pool)) {
            std::uint32_t cap = 0;
            if (read_game_value(pool + 0x10, cap) && cap > 0 && cap <= 8192) {
                const auto hash_at = checked_function<std::uint64_t (*)(std::uint32_t)>(base, fn_veh_model_hash_at.rva);
                for (std::uint32_t i = 0; i < cap; ++i) {
                    const auto h64 = hash_at(i);
                    if (h64 != 0ull && static_cast<std::uint32_t>(h64 & 0xFFFFFFFFull) == rec.model_hash) {
                        return h64;
                    }
                }
            }
        }
    }
    return static_cast<std::uint64_t>(rec.model_hash);
}

#pragma warning(push)
#pragma warning(disable : 4324)
struct alignas(16) CreateVehRequestBuf {
    std::uint8_t bytes[0xC0];
};
struct alignas(16) CreateVehNoCallbacks {
    std::uint64_t words[14];
};
#pragma warning(pop)

inline std::int32_t submit_create_vehicle_direct(
    std::uintptr_t base,
    std::uint64_t model64,
    Position at,
    float heading_rad) noexcept {
    CreateVehRequestBuf req{};
    std::memcpy(req.bytes + 0x00, &model64, 8);
    const std::int32_t neg1 = -1;
    std::memcpy(req.bytes + 0x1C, &neg1, 4);
    std::memcpy(req.bytes + 0x20, &at.x, 4);
    std::memcpy(req.bytes + 0x24, &at.y, 4);
    std::memcpy(req.bytes + 0x28, &at.z, 4);
    std::memcpy(req.bytes + 0x30, &heading_rad, 4);
    req.bytes[0x39] = 1u;
    req.bytes[0x3A] = 1u;
    const float fneg1 = -1.0f;
    std::memcpy(req.bytes + 0x54, &fneg1, 4);
    const std::uint32_t part_cap = 9u;
    std::memcpy(req.bytes + 0x60, &part_cap, 4);
    const std::uint64_t parts_ptr = reinterpret_cast<std::uint64_t>(req.bytes + 0x70);
    std::memcpy(req.bytes + 0x68, &parts_ptr, 8);
    std::memcpy(req.bytes + 0xB4, &neg1, 4);

    CreateVehNoCallbacks cbs{};
    std::int32_t status = 0;
    const auto fn = checked_function<std::uint32_t (*)(std::uint8_t*, const CreateVehNoCallbacks*, std::int32_t*)>(
        base, fn_create_vehicle.rva);
    fn(req.bytes, &cbs, &status);
    return status;
}

inline void register_spawned_garage_handle(std::uint32_t handle) noexcept {
    if (!handle) return;
    for (int i = 0; i < 12; ++i) {
        if (g_p2.spawned_handles[i] == handle) return;
    }
    for (int i = 0; i < 12; ++i) {
        if (g_p2.spawned_handles[i] == 0u) {
            g_p2.spawned_handles[i] = handle;
            return;
        }
    }
    g_p2.spawned_handles[0] = handle;
}

inline std::uint32_t count_live_garage_spawned(std::uintptr_t base) noexcept {
    std::uint32_t live = 0;
    for (int i = 0; i < 12; ++i) {
        const auto h = g_p2.spawned_handles[i];
        if (!h) continue;
        if (valid_entity(base, h, vehicle_kind) != 0) {
            ++live;
        } else {
            g_p2.spawned_handles[i] = 0u;
        }
    }
    return live;
}

inline void apply_garage_record_to_vehicle(
    std::uintptr_t base,
    const GameRef& vref,
    std::uint32_t veh_handle,
    const V5GarageVehicleRecord& rec,
    Position spot,
    float heading_rad,
    ULONGLONG now_ms) noexcept {
    // 1. 剥离追踪器并登记玩家所有权
    strip_vehicle_security_locked(base, vref, veh_handle, false);

    // 2. 还原已保存的 GTA VI 载具配件哈希（若未带扩展头则跳过）
    std::uint32_t hi = 0u, part_cnt = 0u;
    std::uint32_t parts[kGarageMaxExtParts]{};
    if (unpack_garage_ext(rec, hi, parts, part_cnt) && part_cnt > 0u) {
        fit_vehicle_parts_direct(base, veh_handle, parts, part_cnt);
    }

    // 3. 还原自定义涂装 RGB 与防爆胎状态
    if (g_p2.has_tint_tyre) {
        if (rec.has_custom_primary != 0u) {
            guarded_ammo_vm(
                base, fn_set_vehicle_tint_rgb, vref.a, vref.b,
                static_cast<Cell>(rec.custom_primary_rgb[0]),
                static_cast<Cell>(rec.custom_primary_rgb[1]),
                static_cast<Cell>(rec.custom_primary_rgb[2]));
        }
        guarded_ammo_vm(
            base, fn_set_tyres_can_burst, vref.a, vref.b,
            rec.bulletproof_tires ? 0u : 1u);
    }

    // 4. 精准落地并激活物理，加入 10 秒落稳与车灯重建守卫
    if (g_p2.has_garage_spawn) {
        Cell pos_cells[2]{};
        std::memcpy(pos_cells, &spot, sizeof(spot));
        guarded_ammo_vm(base, fn_set_coords_and_heading, vref.a, vref.b, pos_cells[0], pos_cells[1], cell(heading_rad), 0u, 0u, cell(0.0f));
        guarded_ammo_vm(base, fn_place_on_ground, vref.a, vref.b, 0u);
        guarded_ammo_vm(base, fn_activate_physics, vref.a, vref.b);
    }

    register_spawned_garage_handle(veh_handle);
    for (int i = 0; i < 4; ++i) {
        if (!g_p2.settling[i].active) {
            g_p2.settling[i] = {true, veh_handle, now_ms, false};
            break;
        }
    }
}

inline void step_garage_spawns(std::uintptr_t base, ULONGLONG now_ms) noexcept {
    // 1. 推进落稳与车灯重建守卫（防止刚生成的车侧翻或大灯不亮）
    for (int i = 0; i < 4; ++i) {
        auto& w = g_p2.settling[i];
        if (!w.active) continue;
        if (now_ms - w.spawned_ms > 10000ull) {
            w.active = false;
            continue;
        }
        const auto ent = valid_entity(base, w.handle, vehicle_kind);
        if (!ent) {
            w.active = false;
            continue;
        }
        GameRef vref{};
        if (make_script_ref(base, ent, vref) && ammo_entity_exists(base, vref)) {
            if (g_p2.has_garage_spawn) {
                const auto rot = guarded_ammo_vm<noclip_detail::Vector>(base, fn_get_entity_rotation, vref.a, vref.b, 2u).value;
                if (std::isfinite(rot.x) && std::isfinite(rot.y) &&
                    (std::fabs(rot.x) > 0.6f || std::fabs(rot.y) > 0.6f)) {
                    const Position flat_rot{0.0f, 0.0f, std::isfinite(rot.z) ? rot.z : 0.0f};
                    Cell rcells[2]{};
                    std::memcpy(rcells, &flat_rot, sizeof(flat_rot));
                    guarded_ammo_vm(base, fn_set_entity_rotation, vref.a, vref.b, rcells[0], rcells[1], 2u, 1u);
                    guarded_ammo_vm(base, fn_place_on_ground, vref.a, vref.b, 0u);
                }
            }
            if (!w.lights_rebuilt && (now_ms - w.spawned_ms) >= 3000ull) {
                w.lights_rebuilt = true;
                rebuild_vehicle_lights_direct(base, w.handle);
            }
        }
    }

    // 2. 推进异步车型流式加载与生成
    auto& job = g_p2.pending_spawn;
    if (!job.active) return;

    if (!job.submitted) {
        const auto loaded = guarded_ammo_vm<std::uint8_t>(base, fn_has_model_loaded, job.model_hash64);
        if (loaded == 0u) {
            if (now_ms - job.started_ms > 15000ull) {
                guarded_ammo_vm(base, fn_release_model, job.model_hash64);
                g_p2.last_cmd_seq = job.seq;
                g_p2.last_cmd_status = -2;
                job.active = false;
            }
            return;
        }
        const auto st = submit_create_vehicle_direct(base, job.model_hash64, job.spot, job.heading);
        if (st == 5) {
            job.submitted = true;
            job.submitted_ms = now_ms;
        } else if (st != 1 || (now_ms - job.started_ms) > 15000ull) {
            guarded_ammo_vm(base, fn_release_model, job.model_hash64);
            g_p2.last_cmd_seq = job.seq;
            g_p2.last_cmd_status = -3;
            job.active = false;
        }
        return;
    }

    // 查找刚出现在目标点 18m 内的新生载具实体
    EntityPoolHeader header{};
    if (esp_v1::read_pool_header(base, vehicle_kind, header)) {
        float best_d2 = 18.0f * 18.0f;
        std::uintptr_t best_ent = 0;
        std::uint32_t best_h = 0;
        constexpr std::uint32_t kBatch = 64;
        std::uint32_t marks[kBatch]{};
        for (std::uint32_t begin = 0; begin < header.count; begin += kBatch) {
            const auto take = (header.count - begin) < kBatch ? (header.count - begin) : kBatch;
            SIZE_T got = 0;
            if (!ReadProcessMemory(GetCurrentProcess(),
                    reinterpret_cast<const void*>(header.marks + std::uintptr_t(begin) * sizeof(marks[0])),
                    marks, take * sizeof(marks[0]), &got) || got != take * sizeof(marks[0])) {
                break;
            }
            for (std::uint32_t j = 0; j < take; ++j) {
                if ((marks[j] & header.occupied_mask) != header.occupied_mask) continue;
                const auto idx = begin + j;
                const auto ent = header.entries + std::uintptr_t(idx) * header.stride;
                std::uint32_t h = 0;
                if (!read_game_value(ent + 0x9C, h) || ((h >> 17) & 0x1Fu) != vehicle_kind || (h & 0x1FFFFu) != idx) {
                    continue;
                }
                if (read_entity_model64(ent) != job.model_hash64) continue;
                bool already_ours = false;
                for (int k = 0; k < 12; ++k) {
                    if (g_p2.spawned_handles[k] == h) { already_ours = true; break; }
                }
                if (already_ours) continue;
                Position pos{};
                if (!police_v24::read_position(ent, pos)) continue;
                const float dx = pos.x - job.spot.x, dy = pos.y - job.spot.y, dz = pos.z - job.spot.z;
                const float d2 = dx * dx + dy * dy + dz * dz;
                if (d2 < best_d2) {
                    best_d2 = d2;
                    best_ent = ent;
                    best_h = h;
                }
            }
        }
        if (best_ent) {
            GameRef vref{};
            if (make_script_ref(base, best_ent, vref) && ammo_entity_exists(base, vref)) {
                apply_garage_record_to_vehicle(base, vref, best_h, job.rec, job.spot, job.heading, now_ms);
                guarded_ammo_vm(base, fn_release_model, job.model_hash64);
                g_p2.last_cmd_seq = job.seq;
                g_p2.last_cmd_status = 1;
                job.active = false;
                return;
            }
        }
    }

    if (now_ms - job.submitted_ms > 12000ull) {
        guarded_ammo_vm(base, fn_release_model, job.model_hash64);
        g_p2.last_cmd_seq = job.seq;
        g_p2.last_cmd_status = -4;
        job.active = false;
    }
}

// ============================================================================
// 11. 模块 E：真 3D 双持武器（左手实体对象挂载、双手合握分离、弹道与枪口焰）
// ============================================================================

inline bool dw_object_alive(std::uintptr_t base, std::uintptr_t obj_ptr, std::uint32_t obj_handle) noexcept {
    if (!obj_ptr || !obj_handle) return false;
    return valid_entity(base, obj_handle, 4u) == obj_ptr;
}

inline void dw_destroy_object_safe(std::uintptr_t base, std::uintptr_t obj_ptr, std::uint32_t obj_handle) noexcept {
    if (!obj_ptr) return;
    std::uint32_t h = obj_handle;
    if (!h) read_game_value(obj_ptr + 0x9C, h);
    if (h && valid_entity(base, h, 4u) == obj_ptr) {
        checked_function<void (*)(std::uintptr_t)>(base, fn_obj_destroy.rva)(obj_ptr);
    }
}

inline void dw_despawn_offhand(std::uintptr_t base) noexcept {
    g_p2.offhand.pending = false;
    if (g_p2.offhand.active) {
        if (dw_object_alive(base, g_p2.offhand.obj_ptr, g_p2.offhand.obj_handle)) {
            if (!g_p2.offhand.obj_ref.empty() && ammo_entity_exists(base, g_p2.offhand.obj_ref)) {
                guarded_ammo_vm(base, fn_detach_entity, g_p2.offhand.obj_ref.a, g_p2.offhand.obj_ref.b, 0u, 0u);
            }
            dw_destroy_object_safe(base, g_p2.offhand.obj_ptr, g_p2.offhand.obj_handle);
        }
        g_p2.offhand.active = false;
        g_p2.offhand.obj_ptr = 0;
        g_p2.offhand.obj_handle = 0;
        g_p2.offhand.obj_ref = {};
        g_p2.offhand.clasped = false;
    }
    // 清理可能延迟到达的异步武器对象
    DoneWeaponObj drained[16]{};
    std::size_t cnt = 0;
    AcquireSRWLockExclusive(&g_dw_done_lock);
    cnt = g_dw_done_count;
    for (std::size_t i = 0; i < cnt; ++i) drained[i] = g_dw_done_ring[i];
    g_dw_done_count = 0;
    ReleaseSRWLockExclusive(&g_dw_done_lock);
    for (std::size_t i = 0; i < cnt; ++i) {
        if (drained[i].obj) dw_destroy_object_safe(base, drained[i].obj, 0u);
    }
}

inline bool dw_right_hand_object(
    std::uintptr_t base,
    std::uintptr_t ped_ptr,
    std::uintptr_t& out_obj,
    std::uint64_t& out_model) noexcept {
    out_obj = 0;
    out_model = 0;
    if (!is_canonical_ptr(ped_ptr)) return false;
    std::uint32_t eid = 0;
    if (!read_game_value(ped_ptr + 0x9C, eid)) return false;
    const auto c25 = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_equip_comp.rva)(eid);
    if (!is_canonical_ptr(c25)) return false;
    std::uintptr_t rec = 0;
    if (!read_game_value(c25 + kC25CurrentRight, rec) || !is_canonical_ptr(rec)) return false;
    std::uint32_t h = 0;
    if (!read_game_value(rec + 0x18, h) || (h & 0x1FFFFu) == 0x1FFFFu) return false;

    std::uintptr_t pool = 0;
    if (!read_game_value(base + rva_object_pool, pool) || !is_canonical_ptr(pool)) return false;
    std::uintptr_t entries = 0, flags_arr = 0;
    std::uint32_t stride = 0, occ_mask = 0;
    if (!read_game_value(pool + 0x00, entries) || !is_canonical_ptr(entries) ||
        !read_game_value(pool + 0x08, stride) || stride == 0u ||
        !read_game_value(pool + 0x28, flags_arr) || !is_canonical_ptr(flags_arr) ||
        !read_game_value(pool + 0x30, occ_mask)) {
        return false;
    }
    const std::uint32_t idx = h & 0x1FFFFu;
    std::uint32_t flg = 0;
    if (!read_game_value(flags_arr + std::uintptr_t(idx) * 4u, flg)) return false;
    if ((occ_mask & ~flg) != 0u || (flg & 0x7FE0000u) != (h & 0xFFFE0000u)) return false;
    const auto obj = entries + std::uintptr_t(stride) * idx;
    const auto m = read_entity_model64(obj);
    if (!m) return false;
    out_obj = obj;
    out_model = m;
    return true;
}

inline std::uintptr_t dw_weapon_desc_of_obj(std::uintptr_t base, std::uintptr_t obj) noexcept {
    std::uint32_t id = 0;
    if (!is_canonical_ptr(obj) || !read_game_value(obj + 0x9C, id)) return 0;
    const auto cw = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_obj_get_cweapon.rva)(id);
    if (!is_canonical_ptr(cw)) return 0;
    const auto desc = cw + kCWeaponDescOffset;
    std::uintptr_t info = 0;
    std::uint32_t cap = 0, cnt = 0;
    if (!read_game_value(desc + 0x00, info) || !is_canonical_ptr(info) ||
        !read_game_value(desc + kDescCompCapOffset, cap) || cap != 40u ||
        !read_game_value(desc + kDescCompCountOffset, cnt) || cnt > cap) {
        return 0;
    }
    return desc;
}

inline bool dw_read_bone_world_frame(
    std::uintptr_t base,
    std::uintptr_t ped,
    std::uint32_t bone_hash,
    std::int32_t& out_bone_idx,
    Vec3f& out_pos,
    Mat3f& out_basis) noexcept {
    out_bone_idx = -1;
    if (!esp_v1::bind_state.has_skeleton || !is_canonical_ptr(ped)) return false;
    Vec3f ped_pos{};
    Mat3f ped_b{};
    if (!read_entity_basis_and_pos(ped, ped_pos, ped_b)) return false;
    const auto skel = checked_function<std::uintptr_t (*)(std::uintptr_t)>(base, esp_v1::ped_get_skeleton.rva)(ped);
    if (!is_canonical_ptr(skel)) return false;
    std::int32_t idx = -1;
    if (!checked_function<bool (*)(std::uintptr_t, std::uint32_t, std::int32_t*)>(
            base, esp_v1::skel_bone_id_to_idx.rva)(skel, bone_hash, &idx) || idx < 0 || idx > 1024) {
        return false;
    }
    alignas(16) float mtx[16]{};
    checked_function<void (*)(std::uintptr_t, std::int32_t, float*)>(base, esp_v1::skel_get_bone_obj_mtx.rva)(skel, idx, mtx);
    const Vec3f lt{mtx[12], mtx[13], mtx[14]};
    if (!v3_finite(lt) || std::fabs(lt.x) > 2.5f || std::fabs(lt.y) > 2.5f || std::fabs(lt.z) > 2.5f) return false;
    out_bone_idx = idx;
    out_pos = v3_add(ped_pos, mat3_mul_vec(ped_b, lt));
    Vec3f bx{}, by{}, bz{};
    if (!v3_normalize(mat3_mul_vec(ped_b, {mtx[0], mtx[1], mtx[2]}), bx) ||
        !v3_normalize(mat3_mul_vec(ped_b, {mtx[4], mtx[5], mtx[6]}), by) ||
        !v3_normalize(mat3_mul_vec(ped_b, {mtx[8], mtx[9], mtx[10]}), bz)) {
        return false;
    }
    out_basis = {{bx, by, bz}};
    return true;
}

inline bool dw_attach_obj_to_lhand(
    std::uintptr_t base,
    const GameRef& obj_ref,
    const GameRef& ped_ref,
    std::int32_t bone_idx,
    Vec3f pos_off,
    Vec3f rot_rad) noexcept {
    Cell p_cells[2]{}, r_cells[2]{};
    const Position p{pos_off.x, pos_off.y, pos_off.z};
    const Position r{rot_rad.x, rot_rad.y, rot_rad.z};
    std::memcpy(p_cells, &p, sizeof(p));
    std::memcpy(r_cells, &r, sizeof(r));
    guarded_ammo_vm(
        base, fn_attach_entity_to_entity,
        obj_ref.a, obj_ref.b, ped_ref.a, ped_ref.b,
        static_cast<Cell>(static_cast<std::uint32_t>(bone_idx)),
        p_cells[0], p_cells[1], r_cells[0], r_cells[1],
        0u, 0u, 0u, 1u, 2u);
    return true;
}

inline bool dw_ptfx_is_loaded(std::uintptr_t base, std::uint32_t fx_hash) noexcept {
    if (!g_p2.has_ptfx || fx_hash == 0u) return false;
    for (int i = 0; i < 256; ++i) {
        std::uint64_t used = 0, dis = 0;
        const int w = i / 64;
        if (!read_game_value(base + rva_ptfx_lists_used + std::uintptr_t(w) * 8u, used) ||
            !read_game_value(base + rva_ptfx_lists_disabled + std::uintptr_t(w) * 8u, dis)) {
            continue;
        }
        if (((used & ~dis) & (1ull << (i % 64))) == 0ull) continue;
        std::uint16_t slot = 0;
        if (!read_game_value(base + rva_ptfx_list_slots + std::uintptr_t(i) * 2u, slot)) continue;
        std::uintptr_t list = 0, dict = 0, hashes = 0;
        std::uint16_t n = 0;
        if (!read_game_value(base + rva_ptfx_lists + std::uintptr_t(slot) * 8u, list) || !is_canonical_ptr(list)) continue;
        if (!read_game_value(list + 40, dict) || !is_canonical_ptr(dict)) continue;
        if (!read_game_value(dict + 40, n) || n == 0 || n > 4096 ||
            !read_game_value(dict + 32, hashes) || !is_canonical_ptr(hashes)) {
            continue;
        }
        // 已排序字典，二分查找
        std::uint16_t lo = 0, hi = n;
        while (lo < hi) {
            const std::uint16_t mid = static_cast<std::uint16_t>((lo + hi) / 2);
            std::uint32_t h = 0;
            if (!read_game_value(hashes + std::uintptr_t(mid) * 4u, h)) break;
            if (h == fx_hash) return true;
            if (h < fx_hash) lo = static_cast<std::uint16_t>(mid + 1);
            else hi = mid;
        }
    }
    return false;
}

inline void dw_play_muzzle_flash(std::uintptr_t base, std::uintptr_t obj_ptr, float muzzle_len) noexcept {
    if (!g_p2.has_ptfx || !is_canonical_ptr(obj_ptr)) return;
    std::uintptr_t ext = 0, ext8 = 0;
    if (!read_game_value(obj_ptr + 40, ext) || !is_canonical_ptr(ext) ||
        !read_game_value(ext + 8, ext8) || !ext8) {
        return;
    }
    static constexpr const char* kFxNames[]{
        "weap_muz_pistol", "weap_muz_smg", "weap_muz_rifle",
        "weap_muz_rifle_alt", "weap_muz_shotgun", "weap_muz_revolver"
    };
    std::uint32_t chosen = 0u;
    for (int i = 0; i < 6; ++i) {
        const auto h = joaat_lower(kFxNames[i]);
        if (dw_ptfx_is_loaded(base, h)) {
            chosen = h;
            break;
        }
    }
    if (!chosen) return;
    const Float4Aligned pos{{muzzle_len, 0.0f, 0.0f, 0.0f}};
    const Float4Aligned rot{{0.0f, 0.0f, -v5_gps_loot::kPiF * 0.5f, 0.0f}};
    const auto trigger = checked_function<void (*)(std::uint32_t, std::uintptr_t, std::int32_t,
        const Float4Aligned*, const Float4Aligned*, float, std::uint8_t, std::uint8_t, std::uint8_t, std::uint32_t)>(
        base, fn_ptfx_trigger.rva);
    trigger(chosen, obj_ptr, -1, &pos, &rot, 0.65f, 0u, 0u, 0u, 0u);
}

inline bool dw_is_fire_input_down(std::uintptr_t base) noexcept {
    if (g_p2.has_controls) {
        static const std::uint32_t kCtrlAttack = joaat_lower("INPUT_ATTACK");
        static const std::uint32_t kCtrlAttack2 = joaat_lower("INPUT_ATTACK2");
        if (guarded_ammo_vm<std::uint8_t>(base, fn_is_control_pressed, 0u, kCtrlAttack) != 0u ||
            guarded_ammo_vm<std::uint8_t>(base, fn_is_control_just_pressed, 0u, kCtrlAttack) != 0u ||
            guarded_ammo_vm<std::uint8_t>(base, fn_is_control_pressed, 0u, kCtrlAttack2) != 0u) {
            return true;
        }
    }
    return game_foreground() && ((GetAsyncKeyState(VK_LBUTTON) & 0x8000) != 0);
}

inline void step_dual_wield(
    std::uintptr_t base,
    const PlayerToken& me,
    const GameRef& me_ref,
    Position me_pos,
    bool enabled,
    ULONGLONG now_ms) noexcept {
    if (!enabled || !g_p2.has_dual_wield) {
        g_p2.dw_primed = false;
        dw_despawn_offhand(base);
        return;
    }

    const bool dead = guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, me_ref.a, me_ref.b, 0u) != 0u;
    const bool switching = guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::switching_player) != 0u;
    const bool in_veh = !vehicle(base, me_ref).empty();
    if (dead || switching || in_veh) {
        dw_despawn_offhand(base);
        return;
    }

    // 1. 查询当前手持武器是否为热兵器（排除徒手、近战、投掷物）
    std::uint32_t held_weapon = 0u;
    if (esp_v1::bind_state.has_weapon_name) {
        guarded_ammo_vm<std::uint8_t>(base, esp_v1::current_ped_weapon, me_ref.a, me_ref.b,
            reinterpret_cast<Cell>(&held_weapon), 0u, 0u);
    }
    if (held_weapon == 0u || held_weapon == esp_v1::kWeaponUnarmed || held_weapon == esp_v1::kWeaponUnarmedHuman) {
        dw_despawn_offhand(base);
        return;
    }
    if (g_p2.has_controls) {
        std::uint32_t wref_buf[4]{held_weapon, 0u, 0u, 0u};
        const auto ammo_t = guarded_ammo_vm<std::uint32_t>(
            base, fn_get_ped_ammo_type, me_ref.a, me_ref.b, reinterpret_cast<Cell>(wref_buf));
        if (ammo_t == 0u) {
            dw_despawn_offhand(base);
            return;
        }
    }

    // 2. 获取右手实体武器对象与左手骨骼索引
    std::uintptr_t rh_obj = 0;
    std::uint64_t rh_model = 0;
    if (!dw_right_hand_object(base, me.player, rh_obj, rh_model)) {
        dw_despawn_offhand(base);
        return;
    }
    std::int32_t lhand_idx = -1;
    Vec3f lhand_pos{};
    Mat3f lhand_basis{};
    if (!dw_read_bone_world_frame(base, me.player, kBoneLHand, lhand_idx, lhand_pos, lhand_basis)) {
        dw_despawn_offhand(base);
        return;
    }

    const Vec3f default_pos{0.09f, 0.03f, -0.01f};
    const Vec3f default_rot{0.0f, v5_gps_loot::kPiF, 0.0f}; // 左手骨骼镜像滚转 180° 补偿

    // 3. 维护左手实体武器对象生命周期与双手合握自动分离
    auto& oh = g_p2.offhand;
    if (oh.active) {
        if (dw_object_alive(base, oh.obj_ptr, oh.obj_handle) &&
            oh.key == rh_model && oh.ped_ptr == me.player && oh.bone_idx == lhand_idx) {
            if (now_ms >= oh.attached_ms + 120ull) {
                Vec3f gun_p{}, rh_p{}, ped_p{};
                Mat3f gun_b{}, rh_b{}, ped_b{};
                if (read_entity_basis_and_pos(oh.obj_ptr, gun_p, gun_b) &&
                    read_entity_basis_and_pos(rh_obj, rh_p, rh_b) &&
                    read_entity_basis_and_pos(me.player, ped_p, ped_b)) {
                    Vec3f drawn_hand_p{};
                    Mat3f drawn_hand_b{};
                    if (!hand_frame_from_gun(gun_p, gun_b, oh.attached_pos, oh.attached_rot, drawn_hand_p, drawn_hand_b)) {
                        drawn_hand_p = lhand_pos;
                        drawn_hand_b = lhand_basis;
                    }
                    const float min_sep = 0.30f;
                    const float clasp_dist = oh.clasped ? (min_sep + 0.05f) : min_sep;
                    Vec3f ak_p{}, ak_r{};
                    if (compute_akimbo_attach_pose(
                            drawn_hand_p, drawn_hand_b, rh_p, rh_b, ped_b.c[0],
                            default_pos, min_sep, clasp_dist, ak_p, ak_r)) {
                        if (!oh.clasped || v3_len(v3_sub(ak_p, oh.attached_pos)) > 0.06f) {
                            dw_attach_obj_to_lhand(base, oh.obj_ref, me_ref, lhand_idx, ak_p, ak_r);
                            oh.clasped = true;
                            oh.attached_pos = ak_p;
                            oh.attached_rot = ak_r;
                            oh.attached_ms = now_ms;
                        }
                    } else if (oh.clasped) {
                        dw_attach_obj_to_lhand(base, oh.obj_ref, me_ref, lhand_idx, default_pos, default_rot);
                        oh.clasped = false;
                        oh.attached_pos = default_pos;
                        oh.attached_rot = default_rot;
                        oh.attached_ms = now_ms;
                    }
                }
            }
        } else {
            dw_despawn_offhand(base);
        }
    }

    // 4. 若尚无左手对象，轮询或发起异步武器对象创建请求（复制右手枪械完整 WeaponDesc）
    if (!oh.active) {
        if (oh.pending) {
            bool found_done = false;
            std::uintptr_t created_obj = 0;
            std::uintptr_t stale_objs[16]{};
            std::size_t stale_n = 0;
            AcquireSRWLockExclusive(&g_dw_done_lock);
            for (std::size_t i = 0; i < g_dw_done_count; ++i) {
                if (g_dw_done_ring[i].req_id == oh.pending_req) {
                    found_done = true;
                    created_obj = g_dw_done_ring[i].obj;
                } else if (g_dw_done_ring[i].obj) {
                    stale_objs[stale_n++] = g_dw_done_ring[i].obj;
                }
            }
            g_dw_done_count = 0;
            ReleaseSRWLockExclusive(&g_dw_done_lock);
            for (std::size_t i = 0; i < stale_n; ++i) dw_destroy_object_safe(base, stale_objs[i], 0u);

            if (found_done) {
                oh.pending = false;
                if (created_obj && oh.pending_key == rh_model && oh.pending_ped == me.player) {
                    std::uint32_t obj_h = 0;
                    GameRef obj_ref{};
                    if (read_game_value(created_obj + 0x9C, obj_h) &&
                        valid_entity(base, obj_h, 4u) == created_obj &&
                        make_script_ref(base, created_obj, obj_ref)) {
                        guarded_ammo_vm(base, fn_set_entity_collision, obj_ref.a, obj_ref.b, 0u, 0u, 0u);
                        dw_attach_obj_to_lhand(base, obj_ref, me_ref, lhand_idx, default_pos, default_rot);

                        // 读取武器包围盒长度以定位真实枪口位置
                        float mlen = 0.24f;
                        alignas(16) float bmin[8]{};
                        alignas(16) float bmax[8]{};
                        guarded_ammo_vm(base, fn_get_entity_local_bbox, obj_ref.a, obj_ref.b,
                            reinterpret_cast<Cell>(bmin), reinterpret_cast<Cell>(bmax));
                        if (std::isfinite(bmax[0]) && bmax[0] >= 0.05f && bmax[0] <= 1.6f) mlen = bmax[0];

                        oh.active = true;
                        oh.obj_ptr = created_obj;
                        oh.obj_handle = obj_h;
                        oh.obj_ref = obj_ref;
                        oh.key = rh_model;
                        oh.ped_ptr = me.player;
                        oh.bone_idx = lhand_idx;
                        oh.clasped = false;
                        oh.attached_pos = default_pos;
                        oh.attached_rot = default_rot;
                        oh.attached_ms = now_ms;
                        oh.muzzle_len = mlen;
                    } else {
                        dw_destroy_object_safe(base, created_obj, 0u);
                    }
                } else if (created_obj) {
                    dw_destroy_object_safe(base, created_obj, 0u);
                } else {
                    oh.retry_after_ms = now_ms + 2000ull;
                }
            } else if (now_ms - oh.pending_since_ms > 10000ull) {
                oh.pending = false;
                oh.retry_after_ms = now_ms + 2000ull;
            }
        } else if (now_ms >= oh.retry_after_ms) {
            const auto desc = dw_weapon_desc_of_obj(base, rh_obj);
            if (desc) {
                WeaponObjParams params{};
                checked_function<void (*)(WeaponObjParams*, std::uint32_t, std::uint32_t)>(
                    base, fn_obj_params_init.rva)(&params, 0x3FFFFFu, 4u);
                const float spawn4[4]{me_pos.x, me_pos.y, me_pos.z, 0.0f};
                std::memcpy(params.bytes + 0x30, spawn4, 16);
                params.bytes[0x91] |= 1u;
                checked_function<std::uintptr_t (*)(WeaponObjParams*, std::uintptr_t)>(
                    base, fn_obj_params_from_wdesc.rva)(&params, desc);

                const std::uint32_t tok = g_dw_token_gen.fetch_add(1u, std::memory_order_relaxed);
                const WeaponObjClosure cb_ok{&tok, reinterpret_cast<std::uintptr_t>(&dw_on_created),
                    reinterpret_cast<std::uintptr_t>(&dw_copy_ctx), reinterpret_cast<std::uintptr_t>(&dw_drop_ctx)};
                const WeaponObjClosure cb_fail{&tok, reinterpret_cast<std::uintptr_t>(&dw_on_failed),
                    reinterpret_cast<std::uintptr_t>(&dw_copy_ctx), reinterpret_cast<std::uintptr_t>(&dw_drop_ctx)};
                const WeaponObjClosure cb_keep{&tok, reinterpret_cast<std::uintptr_t>(&dw_keep_cb),
                    reinterpret_cast<std::uintptr_t>(&dw_copy_ctx), reinterpret_cast<std::uintptr_t>(&dw_drop_ctx)};
                const WeaponObjClosure cb_extra{nullptr, 0, 0, 0};

                const auto req_id = checked_function<std::uint32_t (*)(
                    WeaponObjParams*, const WeaponObjClosure*, const WeaponObjClosure*,
                    const WeaponObjClosure*, const WeaponObjClosure*)>(
                    base, fn_obj_create_async.rva)(&params, &cb_ok, &cb_fail, &cb_keep, &cb_extra);
                if (req_id != UINT32_MAX) {
                    oh.pending = true;
                    oh.pending_req = req_id;
                    oh.pending_key = rh_model;
                    oh.pending_ped = me.player;
                    oh.pending_since_ms = now_ms;
                } else {
                    oh.retry_after_ms = now_ms + 2000ull;
                }
            }
        }
    }

    // 5. 监测右手开火时间戳并同步发射左手镜像弹道 + 枪口焰
    const bool attack_down = dw_is_fire_input_down(base);
    if (attack_down) g_p2.dw_last_attack_ms = now_ms;

    const auto wmgr = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_ped_intel.rva)(me.handle);
    if (!is_canonical_ptr(wmgr)) return;
    std::uint32_t fired_ms = 0u;
    if (!read_game_value(wmgr + kWeaponMgrLastFiredMs, fired_ms)) return;

    if (!g_p2.dw_primed) {
        g_p2.dw_last_fired_ms = fired_ms;
        g_p2.dw_primed = true;
        return;
    }
    if (fired_ms == 0u || fired_ms == g_p2.dw_last_fired_ms) return;
    g_p2.dw_last_fired_ms = fired_ms;

    if (now_ms - g_p2.dw_last_offhand_ms < 65ull) return;
    if (!attack_down && (g_p2.dw_last_attack_ms == 0ull || now_ms - g_p2.dw_last_attack_ms > 180ull)) return;

    // 计算相机准星射线落点
    Position cam_pos{};
    Position cam_rot{};
    if (esp_v1::bind_state.has_final_cam) {
        cam_pos = guarded_ammo_vm<noclip_detail::Vector>(base, esp_v1::final_cam_coord).value;
        cam_rot = guarded_ammo_vm<noclip_detail::Vector>(base, esp_v1::final_cam_rot, 2u).value;
    } else if (esp_v1::bind_state.has_gameplay_cam_coord) {
        cam_pos = guarded_ammo_vm<noclip_detail::Vector>(base, esp_v1::gameplay_cam_coord).value;
        cam_rot = guarded_ammo_vm<noclip_detail::Vector>(base, noclip_detail::camera_rotation, 2u).value;
    } else {
        return;
    }
    if (!valid_position(cam_pos) || !std::isfinite(cam_rot.x) || !std::isfinite(cam_rot.z)) return;
    float fx = 0.0f, fy = 1.0f, fz = 0.0f;
    esp_v1::camera_forward_from_rad(cam_rot.x, cam_rot.z, fx, fy, fz);
    const Vec3f cam_fwd{fx, fy, fz};

    Position target_pos{cam_pos.x + fx * 120.0f, cam_pos.y + fy * 120.0f, cam_pos.z + fz * 120.0f};
    if (esp_v1::bind_state.has_raycast) {
        const Position ray_from{cam_pos.x + fx * 1.5f, cam_pos.y + fy * 1.5f, cam_pos.z + fz * 1.5f};
        const auto hit = esp_v1::run_los_probe(base, ray_from, target_pos, 0x1Fu, me_ref);
        if (hit.hit) {
            const float d = std::sqrt((hit.pos.x - cam_pos.x) * (hit.pos.x - cam_pos.x) +
                                      (hit.pos.y - cam_pos.y) * (hit.pos.y - cam_pos.y) +
                                      (hit.pos.z - cam_pos.z) * (hit.pos.z - cam_pos.z));
            if (d > 2.5f) target_pos = hit.pos;
        }
    }

    // 计算左手枪口世界坐标
    Position muzzle_pos{lhand_pos.x + fx * 0.24f, lhand_pos.y + fy * 0.24f, lhand_pos.z + fz * 0.24f};
    if (oh.active && dw_object_alive(base, oh.obj_ptr, oh.obj_handle)) {
        Vec3f gp{};
        Mat3f gb{};
        if (read_entity_basis_and_pos(oh.obj_ptr, gp, gb)) {
            Vec3f dir{};
            if (!v3_normalize(gb.c[0], dir) || v3_dot(dir, cam_fwd) < 0.5f) dir = cam_fwd;
            const Vec3f mp = v3_add(gp, v3_scale(dir, oh.muzzle_len));
            muzzle_pos = {mp.x, mp.y, mp.z};
        }
    }

    Cell from_c[2]{}, to_c[2]{};
    std::memcpy(from_c, &muzzle_pos, sizeof(muzzle_pos));
    std::memcpy(to_c, &target_pos, sizeof(target_pos));
    guarded_ammo_vm(
        base, fn_shoot_ignore_entity,
        from_c[0], from_c[1], to_c[0], to_c[1],
        static_cast<Cell>(50u), 1u, static_cast<Cell>(held_weapon),
        me_ref.a, me_ref.b, 1u, cell(-1.0f), 0u,
        me_ref.a, me_ref.b, 0u, 0u);

    g_p2.dw_last_offhand_ms = now_ms;
    ++g_p2.dw_shots;
    if (oh.active && dw_object_alive(base, oh.obj_ptr, oh.obj_handle)) {
        dw_play_muzzle_flash(base, oh.obj_ptr, oh.muzzle_len);
    }
    if (!attack_down) g_p2.dw_last_attack_ms = 0ull;
    std::uint32_t after_ms = 0u;
    if (read_game_value(wmgr + kWeaponMgrLastFiredMs, after_ms) && after_ms != 0u) {
        g_p2.dw_last_fired_ms = after_ms;
    }
}

// ============================================================================
// 12. Drive-By 运行时状态同步与车内重武器自动拔枪
// ============================================================================

inline void step_driveby_runtime(
    std::uintptr_t base,
    const PlayerToken& me,
    const GameRef& me_ref,
    bool enabled,
    ULONGLONG now_ms) noexcept {
    if (!sync_driveby_hooks(base, enabled, g_p2.has_driveby_helpers)) {
        g_p2.db_was_in_veh = false;
        g_p2.db_last_veh = 0;
        return;
    }

    const bool dead = guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, me_ref.a, me_ref.b, 0u) != 0u;
    std::uint32_t held_w = 0u;
    if (esp_v1::bind_state.has_weapon_name) {
        guarded_ammo_vm<std::uint8_t>(base, esp_v1::current_ped_weapon, me_ref.a, me_ref.b,
            reinterpret_cast<Cell>(&held_w), 0u, 0u);
    }
    const bool is_real_w = (held_w != 0u && held_w != esp_v1::kWeaponUnarmed && held_w != esp_v1::kWeaponUnarmedHuman);
    bool is_firearm = false;
    if (is_real_w && g_p2.has_controls) {
        std::uint32_t wref_buf[4]{held_w, 0u, 0u, 0u};
        is_firearm = guarded_ammo_vm<std::uint32_t>(
            base, fn_get_ped_ammo_type, me_ref.a, me_ref.b, reinterpret_cast<Cell>(wref_buf)) != 0u;
    }
    if (is_firearm) g_p2.db_last_firearm = held_w;

    const bool allow_borrow = !dead && (!is_real_w || is_firearm);
    g_db_player.store(me.player, std::memory_order_release);
    g_db_enabled.store(allow_borrow, std::memory_order_release);

    const auto vref = vehicle(base, me_ref);
    if (vref.empty() || dead) {
        if (!vref.empty()) {
            // 死亡但仍在车内时清输入
        } else {
            g_p2.db_held_on_foot = is_firearm ? held_w : 0u;
        }
        if (g_p2.db_was_in_veh) {
            g_p2.db_was_in_veh = false;
            g_p2.db_last_veh = 0;
            g_p2.db_draw_until_ms = 0;
            g_db_player_veh.store(0, std::memory_order_release);
            g_db_aim_input.store(false, std::memory_order_release);
            g_db_fire_input.store(false, std::memory_order_release);
            db_reset_session();
        }
        return;
    }

    const auto veh_ent = resolve_entity_ref(base, vref);
    g_db_player_veh.store(veh_ent, std::memory_order_release);
    if (!g_p2.db_was_in_veh || g_p2.db_last_veh != veh_ent) {
        db_reset_session();
        g_p2.db_was_in_veh = true;
        g_p2.db_last_veh = veh_ent;
        if (g_p2.db_held_on_foot != 0u) {
            g_p2.db_draw_until_ms = now_ms + 4000ull;
        }
    }

    // 采集车内瞄准/开火输入，为摩托车等载体桥接原生驱动状态
    bool aim_down = false, fire_down = false;
    if (g_p2.has_controls) {
        static const std::uint32_t kVehAtk = joaat_lower("INPUT_VEH_ATTACK");
        static const std::uint32_t kVehAim = joaat_lower("INPUT_VEH_AIM");
        static const std::uint32_t kVehGun = joaat_lower("INPUT_VEH_GUN_TRIGGER");
        static const std::uint32_t kVehPassAtk = joaat_lower("INPUT_VEH_PASSENGER_ATTACK");
        static const std::uint32_t kVehPassAim = joaat_lower("INPUT_VEH_PASSENGER_AIM");

        const auto driver = guarded_ammo_vm<GameRef>(base, person_in_seat, vref.a, vref.b, std::int32_t{-1});
        const bool is_driver = actual_driver(me_ref, driver);

        fire_down = guarded_ammo_vm<std::uint8_t>(base, fn_is_control_pressed, 0u, kVehAtk) != 0u ||
                    guarded_ammo_vm<std::uint8_t>(base, fn_is_control_pressed, 0u, kVehGun) != 0u ||
                    (!is_driver && guarded_ammo_vm<std::uint8_t>(base, fn_is_control_pressed, 0u, kVehPassAtk) != 0u);
        aim_down = guarded_ammo_vm<std::uint8_t>(base, fn_is_control_pressed, 0u, kVehAim) != 0u ||
                   (!is_driver && guarded_ammo_vm<std::uint8_t>(base, fn_is_control_pressed, 0u, kVehPassAim) != 0u);
    }
    if (game_foreground()) {
        if ((GetAsyncKeyState(VK_LBUTTON) & 0x8000) != 0) fire_down = true;
        if ((GetAsyncKeyState(VK_RBUTTON) & 0x8000) != 0) aim_down = true;
    }

    g_db_fire_input.store(is_firearm && fire_down, std::memory_order_release);
    g_db_aim_input.store(is_firearm && (aim_down || fire_down), std::memory_order_release);

    // 上车后若重武器被引擎收起，按瞄准/开火或在 4s 窗口内自动拔回
    if (!is_real_w) {
        if (aim_down || fire_down) g_p2.db_draw_until_ms = now_ms + 4000ull;
        const auto want_w = g_p2.db_held_on_foot ? g_p2.db_held_on_foot : g_p2.db_last_firearm;
        if (want_w != 0u && g_p2.has_controls && now_ms < g_p2.db_draw_until_ms &&
            (now_ms - g_p2.db_last_draw_try_ms) >= 400ull) {
            g_p2.db_last_draw_try_ms = now_ms;
            guarded_ammo_vm(base, fn_set_current_ped_weapon, me_ref.a, me_ref.b,
                static_cast<Cell>(want_w), 0u, 0u, 0u, 1u, 0u);
        }
    } else {
        g_p2.db_draw_until_ms = 0;
        g_p2.db_held_on_foot = 0;
    }
}

// ============================================================================
// 13. 内部主循环与接口实现（由外层 SEH 包装函数在 with_ammo_lock 下调用）
// ============================================================================

inline int tick_locked(std::uintptr_t base, std::uint32_t flags, V5Phase2StatusOut& out) noexcept {
    if (guarded_ammo_vm<std::int32_t>(base, network_script) ||
        guarded_ammo_vm<std::int32_t>(base, script_id) <= 0 ||
        guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::switching_player)) {
        return 0;
    }
    const auto cur_frame = guarded_ammo_vm<std::uint32_t>(base, frame_count);
    if (flags == g_p2.last_tick_flags &&
        !g_p2.pending_spawn.active &&
        cur_frame != 0u &&
        cur_frame == g_p2.last_game_frame) {
        return 0;
    }
    const auto me = player_token(base);
    if (!me.player || !me.handle || valid_ped(base, me.handle) != me.player) {
        sync_perfect_aim(base, false);
        sync_driveby_hooks(base, false, g_p2.has_driveby_helpers);
        return 0;
    }
    const auto me_ref = player(base);
    Position here{};
    if (me_ref.empty() || !police_v24::read_position(me.player, here) || !valid_position(here)) return 0;
    g_p2.last_game_frame = cur_frame;
    g_p2.last_tick_flags = flags;

    const ULONGLONG now_ms = GetTickCount64();

    // 1. 自动剥离载具追踪器
    if ((flags & kFlagAutoStripTracker) != 0u) {
        step_auto_strip_tracker(base, me_ref);
    }

    // 2. 车库异步流式生成与落稳/车灯重建守卫
    step_garage_spawns(base, now_ms);

    // 3. 全武器载具/摩托射击
    step_driveby_runtime(base, me, me_ref, (flags & kFlagDrivebyAny) != 0u, now_ms);

    // 4. 完美瞄准
    const bool pa_installed = sync_perfect_aim(base, (flags & kFlagPerfectAim) != 0u);

    out.dual_wield_active = 0u;
    out.dual_wield_shots = 0u;
    out.driveby_hook_installed = g_db_hooks_installed ? 1u : 0u;
    out.perfect_aim_hook_installed = pa_installed ? 1u : 0u;
    out.trackers_stripped = g_p2.trackers_stripped;
    out.last_cmd_seq = g_p2.last_cmd_seq;
    out.last_cmd_status = g_p2.last_cmd_status;
    out.active_garage_spawned = count_live_garage_spawned(base);
    return 1;
}

inline int strip_tracker_locked(std::uintptr_t base) noexcept {
    const auto me = player_token(base);
    if (!me.player || !me.handle || valid_ped(base, me.handle) != me.player) return 0;
    const auto me_ref = player(base);
    Position here{};
    if (me_ref.empty() || !police_v24::read_position(me.player, here)) return 0;

    GameRef vref{};
    std::uintptr_t vent = 0;
    std::uint32_t vh = 0;
    bool seated = false;
    if (!find_target_vehicle(base, me_ref, here, 25.0f, vref, vent, vh, seated)) return 0;
    return strip_vehicle_security_locked(base, vref, vh, seated) ? 1 : 0;
}

inline int read_current_slot_locked(
    std::uintptr_t base,
    float* out_x,
    float* out_y,
    float* out_z,
    float* out_heading,
    std::uint8_t* out_is_bike) noexcept {
    const auto me = player_token(base);
    if (!me.player || !me.handle || valid_ped(base, me.handle) != me.player) return 0;
    const auto me_ref = player(base);
    if (me_ref.empty()) return 0;

    const auto vref = vehicle(base, me_ref);
    const GameRef target = !vref.empty() ? vref : me_ref;
    const auto ent = resolve_entity_ref(base, target);
    if (!ent) return 0;

    Position pos{};
    float heading = 0.0f;
    if (g_p2.has_garage_spawn) {
        pos = guarded_ammo_vm<noclip_detail::Vector>(base, fn_get_entity_coords, target.a, target.b, 1u).value;
        heading = guarded_ammo_vm<float>(base, fn_get_entity_heading, target.a, target.b);
    } else if (!police_v24::read_position(ent, pos)) {
        return 0;
    }
    if (!valid_position(pos) || !std::isfinite(heading)) return 0;

    const bool bike = !vref.empty() && detect_vehicle_is_bike(base, ent, vref);
    if (out_x) *out_x = pos.x;
    if (out_y) *out_y = pos.y;
    if (out_z) *out_z = pos.z;
    if (out_heading) *out_heading = heading;
    if (out_is_bike) *out_is_bike = bike ? 1u : 0u;
    return 1;
}

inline int capture_vehicle_locked(std::uintptr_t base, V5GarageVehicleRecord& out) noexcept {
    out = {};
    out.primary_color = -1;
    out.secondary_color = -1;
    out.pearl_color = -1;
    out.wheel_color = -1;
    out.wheel_type = -1;
    out.window_tint = -1;
    out.livery = -1;
    out.plate_index = -1;
    for (int i = 0; i < 48; ++i) out.mods[i] = -1;
    std::snprintf(out.plate, sizeof(out.plate), "VICE6");

    const auto me = player_token(base);
    if (!me.player || !me.handle || valid_ped(base, me.handle) != me.player) return 0;
    const auto me_ref = player(base);
    Position here{};
    if (me_ref.empty() || !police_v24::read_position(me.player, here)) return 0;

    GameRef vref{};
    std::uintptr_t vent = 0;
    std::uint32_t vh = 0;
    bool seated = false;
    if (!find_target_vehicle(base, me_ref, here, 12.0f, vref, vent, vh, seated)) return 0;

    std::uint64_t model64 = read_entity_model64(vent);
    if (model64 == 0ull && g_p2.has_garage_spawn) {
        model64 = guarded_ammo_vm<std::uint64_t>(base, fn_get_entity_model, vref.a, vref.b);
    }
    if (model64 == 0ull) return 0;
    out.model_hash = static_cast<std::uint32_t>(model64 & 0xFFFFFFFFull);
    const std::uint32_t model_hi = static_cast<std::uint32_t>(model64 >> 32);

    // 载具原厂本地化名称
    char vname[44]{}, vmake[28]{};
    std::uint8_t seats = 0;
    esp_v1::resolve_vehicle_labels(base, vent, vref, model64, vname, vmake, seats);
    if (vname[0] != '\0') {
        esp_v1::safe_copy_cstr(out.display_name, vname);
    } else {
        std::snprintf(out.display_name, sizeof(out.display_name), "VEH %08X", out.model_hash);
    }

    // 坐标、朝向与车型（汽车 vs 摩托）
    Position pos{};
    float heading = 0.0f;
    if (g_p2.has_garage_spawn) {
        pos = guarded_ammo_vm<noclip_detail::Vector>(base, fn_get_entity_coords, vref.a, vref.b, 1u).value;
        heading = guarded_ammo_vm<float>(base, fn_get_entity_heading, vref.a, vref.b);
    } else {
        police_v24::read_position(vent, pos);
    }
    out.slot_x = std::isfinite(pos.x) ? pos.x : 0.0f;
    out.slot_y = std::isfinite(pos.y) ? pos.y : 0.0f;
    out.slot_z = std::isfinite(pos.z) ? pos.z : 0.0f;
    out.slot_heading = std::isfinite(heading) ? heading : 0.0f;
    out.is_bike = detect_vehicle_is_bike(base, vent, vref) ? 1u : 0u;

    // 涂装 RGB 与防爆胎状态
    if (g_p2.has_tint_tyre) {
        std::uintptr_t drawable = 0;
        if (read_game_value(vent + 0x28, drawable) && is_canonical_ptr(drawable)) {
            const auto params = checked_function<std::uintptr_t (*)(std::uintptr_t)>(
                base, fn_entity_shader_params.rva)(drawable);
            if (is_canonical_ptr(params)) {
                float rgb[3]{};
                if (read_game_value(params + kVehTintOffset, rgb) &&
                    std::isfinite(rgb[0]) && std::isfinite(rgb[1]) && std::isfinite(rgb[2])) {
                    out.custom_primary_rgb[0] = static_cast<std::uint8_t>(esp_v1::clamp_f(rgb[0], 0.0f, 1.0f) * 255.0f + 0.5f);
                    out.custom_primary_rgb[1] = static_cast<std::uint8_t>(esp_v1::clamp_f(rgb[1], 0.0f, 1.0f) * 255.0f + 0.5f);
                    out.custom_primary_rgb[2] = static_cast<std::uint8_t>(esp_v1::clamp_f(rgb[2], 0.0f, 1.0f) * 255.0f + 0.5f);
                    out.has_custom_primary = 1u;
                }
            }
        }
        const auto can_burst = guarded_ammo_vm<std::uint8_t>(base, fn_get_tyres_can_burst, vref.a, vref.b);
        out.bulletproof_tires = can_burst == 0u ? 1u : 0u;
    }

    // 读取已安装配件哈希（排除追踪器）并写入 V6G2 扩展区 + 映射 mods[48] 槽位索引
    std::uint32_t part_keys[kGarageMaxExtParts]{};
    const auto part_n = read_vehicle_part_keys(base, vh, part_keys, kGarageMaxExtParts, true);
    pack_garage_ext(out, model_hi, part_keys, part_n);

    if (g_p2.has_part_ops && part_n > 0) {
        const auto app = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_veh_appearance_comp.rva)(vh);
        if (is_canonical_ptr(app)) {
            std::uint32_t allow_n = 0;
            std::uintptr_t allow_list = 0;
            if (read_game_value(app + 772, allow_n) && allow_n > 0 && allow_n <= 512 &&
                read_game_value(app + 776, allow_list) && is_canonical_ptr(allow_list)) {
                std::int8_t slot_seen_cnt[48]{};
                for (std::uint32_t i = 0; i < allow_n; ++i) {
                    std::uintptr_t def = 0;
                    std::uint8_t usable = 0;
                    std::uint32_t h = 0, slot_id = 0;
                    if (!read_game_value(allow_list + std::uintptr_t(i) * 8u, def) || !is_canonical_ptr(def)) continue;
                    if (!read_game_value(def + 25, usable) || usable != 1u) continue;
                    if (!read_game_value(def + 32, h) || !read_game_value(def + 40, slot_id)) continue;
                    const std::uint32_t s = slot_id % 48u;
                    const std::int8_t ord = slot_seen_cnt[s];
                    if (slot_seen_cnt[s] < 63) ++slot_seen_cnt[s];
                    for (std::uint32_t k = 0; k < part_n; ++k) {
                        if (part_keys[k] == h) {
                            out.mods[s] = ord;
                            break;
                        }
                    }
                }
            }
        }
    }

    sanitize_garage_record(out);
    return 1;
}

inline int spawn_garage_vehicle_locked(
    std::uintptr_t base,
    const V5GarageVehicleRecord& raw_rec,
    std::uint32_t summon_near_player,
    std::uint32_t* out_handle) noexcept {
    if (out_handle) *out_handle = 0u;
    if (!g_p2.has_garage_spawn) return 0;
    if (g_p2.pending_spawn.active) return 0; // 上一笔流式生成尚未完成

    V5GarageVehicleRecord rec = raw_rec;
    sanitize_garage_record(rec);
    const std::uint64_t model64 = resolve_model64_from_record(base, rec);
    if (model64 == 0ull) return 0;
    if (guarded_ammo_vm<std::uint8_t>(base, fn_is_model_valid, model64) == 0u ||
        guarded_ammo_vm<std::uint8_t>(base, fn_is_model_a_vehicle, model64) == 0u) {
        return 0;
    }

    const auto me = player_token(base);
    const auto me_ref = player(base);
    Position me_pos{};
    if (!me.player || me_ref.empty() || !police_v24::read_position(me.player, me_pos) || !valid_position(me_pos)) {
        return 0;
    }

    Position base_spot{rec.slot_x, rec.slot_y, rec.slot_z};
    float heading = rec.slot_heading;
    const bool has_saved_slot = (std::fabs(base_spot.x) > 0.01f || std::fabs(base_spot.y) > 0.01f) && valid_position(base_spot);
    if (summon_near_player != 0u || !has_saved_slot) {
        heading = guarded_ammo_vm<float>(base, fn_get_entity_heading, me_ref.a, me_ref.b);
        if (!std::isfinite(heading)) heading = 0.0f;
        // 玩家右侧 5.5m 处路边召唤
        const float side = heading - (v5_gps_loot::kPiF * 0.5f);
        base_spot = {
            me_pos.x - std::sin(side) * 5.5f,
            me_pos.y + std::cos(side) * 5.5f,
            me_pos.z + 0.45f,
        };
        float gz = 0.0f;
        alignas(16) float gnorm[4]{};
        const Position probe{base_spot.x, base_spot.y, base_spot.z + 25.0f};
        Cell p_cells[2]{};
        std::memcpy(p_cells, &probe, sizeof(probe));
        if (guarded_ammo_vm<std::uint8_t>(base, fn_get_ground_z, p_cells[0], p_cells[1],
                reinterpret_cast<Cell>(&gz), reinterpret_cast<Cell>(gnorm)) != 0u &&
            std::isfinite(gz) && std::fabs(gz - me_pos.z) < 12.0f) {
            base_spot.z = gz + 0.35f;
        }
    } else {
        base_spot.z += 0.30f;
    }

    // 扫描目标点周边 25m 内现存载具坐标，执行防重叠偏移
    Position occupied[32]{};
    const auto occ_n = collect_nearby_vehicle_positions(base, base_spot, 25.0f, occupied, 32);
    const Position final_spot = compute_anti_overlap_spot(base_spot, heading, rec.is_bike != 0u, occupied, occ_n);

    // 请求模型与碰撞流式加载并排入异步生成任务
    guarded_ammo_vm(base, fn_request_model, model64);
    Cell s_cells[2]{};
    std::memcpy(s_cells, &final_spot, sizeof(final_spot));
    guarded_ammo_vm(base, fn_request_collision, s_cells[0], s_cells[1]);

    const ULONGLONG now_ms = GetTickCount64();
    const std::uint32_t seq = g_p2.next_cmd_seq++;
    if (g_p2.next_cmd_seq == 0u) g_p2.next_cmd_seq = 1u;

    g_p2.pending_spawn = {};
    g_p2.pending_spawn.active = true;
    g_p2.pending_spawn.submitted = false;
    g_p2.pending_spawn.rec = rec;
    g_p2.pending_spawn.model_hash64 = model64;
    g_p2.pending_spawn.spot = final_spot;
    g_p2.pending_spawn.heading = heading;
    g_p2.pending_spawn.started_ms = now_ms;
    g_p2.pending_spawn.seq = seq;

    // 若模型已在内存中，当帧直接投递 CREATE_VEHICLE 加速生成
    if (guarded_ammo_vm<std::uint8_t>(base, fn_has_model_loaded, model64) != 0u) {
        const auto st = submit_create_vehicle_direct(base, model64, final_spot, heading);
        if (st == 5) {
            g_p2.pending_spawn.submitted = true;
            g_p2.pending_spawn.submitted_ms = now_ms;
        }
    }
    return 2; // 异步生成已受理，mandy_v5_p2_tick 自动完成装配并更新 last_cmd_seq / active_garage_spawned
}

}  // namespace v5_phase2

// ============================================================================
// 14. 冻结 extern "C" 导出接口（独立 SEH + 栈余量 + VM 锁保护）
// ============================================================================

extern "C" int mandy_v5_p2_tick(
    std::uintptr_t base,
    std::uint32_t flags,
    v5_phase2::V5Phase2StatusOut* out) noexcept {
    if (!base || !out || script.disabled || !ammo_lock_usable()) return 0;
    *out = {};
    if (!esp_v1::ensure_bound(base)) return 0;
    esp_cyberware::ensure_cyber_bound(base);
    v5_phase2::ensure_p2_bound(base);

    ULONG_PTR low = 0, high = 0;
    GetCurrentThreadStackLimits(&low, &high);
    const auto stack = reinterpret_cast<std::uintptr_t>(&low);
    if (stack < low || stack >= high || stack - low < 24576) return 0;

    __try {
        if (!gameplay_unpaused(base)) return 0;
        const auto owner = ammo_thread_id_at(__readgsqword(0x58), esp_v1::bind_state.tls_displacement);
        if (owner != GetCurrentThreadId()) return 0;
        const auto prev_tls = script.ammo_tls_displacement;
        if (script.base != base) script.ammo_tls_displacement = esp_v1::bind_state.tls_displacement;
        const int rc = with_ammo_lock(base, [&] {
            return v5_phase2::tick_locked(base, flags, *out);
        });
        if (script.base != base) script.ammo_tls_displacement = prev_tls;
        return rc;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return -1;
    }
}

extern "C" int mandy_v5_p2_strip_tracker(std::uintptr_t base) noexcept {
    if (!base || script.disabled || !ammo_lock_usable()) return 0;
    if (!esp_v1::ensure_bound(base)) return 0;
    esp_cyberware::ensure_cyber_bound(base);
    v5_phase2::ensure_p2_bound(base);

    ULONG_PTR low = 0, high = 0;
    GetCurrentThreadStackLimits(&low, &high);
    const auto stack = reinterpret_cast<std::uintptr_t>(&low);
    if (stack < low || stack >= high || stack - low < 24576) return 0;

    __try {
        if (!gameplay_unpaused(base)) return 0;
        const auto owner = ammo_thread_id_at(__readgsqword(0x58), esp_v1::bind_state.tls_displacement);
        if (owner != GetCurrentThreadId()) return 0;
        const auto prev_tls = script.ammo_tls_displacement;
        if (script.base != base) script.ammo_tls_displacement = esp_v1::bind_state.tls_displacement;
        const int rc = with_ammo_lock(base, [&] {
            return v5_phase2::strip_tracker_locked(base);
        });
        if (script.base != base) script.ammo_tls_displacement = prev_tls;
        return rc;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return -1;
    }
}

extern "C" int mandy_v5_p2_capture_vehicle(
    std::uintptr_t base,
    v5_phase2::V5GarageVehicleRecord* out) noexcept {
    if (!base || !out || script.disabled || !ammo_lock_usable()) return 0;
    *out = {};
    if (!esp_v1::ensure_bound(base)) return 0;
    esp_cyberware::ensure_cyber_bound(base);
    v5_phase2::ensure_p2_bound(base);

    ULONG_PTR low = 0, high = 0;
    GetCurrentThreadStackLimits(&low, &high);
    const auto stack = reinterpret_cast<std::uintptr_t>(&low);
    if (stack < low || stack >= high || stack - low < 24576) return 0;

    __try {
        if (!gameplay_unpaused(base)) return 0;
        const auto owner = ammo_thread_id_at(__readgsqword(0x58), esp_v1::bind_state.tls_displacement);
        if (owner != GetCurrentThreadId()) return 0;
        const auto prev_tls = script.ammo_tls_displacement;
        if (script.base != base) script.ammo_tls_displacement = esp_v1::bind_state.tls_displacement;
        const int rc = with_ammo_lock(base, [&] {
            return v5_phase2::capture_vehicle_locked(base, *out);
        });
        if (script.base != base) script.ammo_tls_displacement = prev_tls;
        return rc;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return -1;
    }
}

extern "C" int mandy_v5_p2_spawn_garage_vehicle(
    std::uintptr_t base,
    const v5_phase2::V5GarageVehicleRecord* rec,
    std::uint32_t summon_near_player,
    std::uint32_t* out_handle) noexcept {
    if (!base || !rec || script.disabled || !ammo_lock_usable()) return 0;
    if (out_handle) *out_handle = 0u;
    if (!esp_v1::ensure_bound(base)) return 0;
    esp_cyberware::ensure_cyber_bound(base);
    v5_phase2::ensure_p2_bound(base);

    ULONG_PTR low = 0, high = 0;
    GetCurrentThreadStackLimits(&low, &high);
    const auto stack = reinterpret_cast<std::uintptr_t>(&low);
    if (stack < low || stack >= high || stack - low < 24576) return 0;

    __try {
        if (!gameplay_unpaused(base)) return 0;
        const auto owner = ammo_thread_id_at(__readgsqword(0x58), esp_v1::bind_state.tls_displacement);
        if (owner != GetCurrentThreadId()) return 0;
        const auto prev_tls = script.ammo_tls_displacement;
        if (script.base != base) script.ammo_tls_displacement = esp_v1::bind_state.tls_displacement;
        const int rc = with_ammo_lock(base, [&] {
            return v5_phase2::spawn_garage_vehicle_locked(base, *rec, summon_near_player, out_handle);
        });
        if (script.base != base) script.ammo_tls_displacement = prev_tls;
        return rc;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return -1;
    }
}

extern "C" int mandy_v5_p2_read_current_slot(
    std::uintptr_t base,
    float* out_x,
    float* out_y,
    float* out_z,
    float* out_heading,
    std::uint8_t* out_is_bike) noexcept {
    if (!base || script.disabled || !ammo_lock_usable()) return 0;
    if (!esp_v1::ensure_bound(base)) return 0;
    esp_cyberware::ensure_cyber_bound(base);
    v5_phase2::ensure_p2_bound(base);

    ULONG_PTR low = 0, high = 0;
    GetCurrentThreadStackLimits(&low, &high);
    const auto stack = reinterpret_cast<std::uintptr_t>(&low);
    if (stack < low || stack >= high || stack - low < 24576) return 0;

    __try {
        if (!gameplay_unpaused(base)) return 0;
        const auto owner = ammo_thread_id_at(__readgsqword(0x58), esp_v1::bind_state.tls_displacement);
        if (owner != GetCurrentThreadId()) return 0;
        const auto prev_tls = script.ammo_tls_displacement;
        if (script.base != base) script.ammo_tls_displacement = esp_v1::bind_state.tls_displacement;
        const int rc = with_ammo_lock(base, [&] {
            return v5_phase2::read_current_slot_locked(base, out_x, out_y, out_z, out_heading, out_is_bike);
        });
        if (script.base != base) script.ammo_tls_displacement = prev_tls;
        return rc;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return -1;
    }
}

extern "C" int mandy_v5_p2_test() noexcept {
    using namespace v5_phase2;

    // 1. C ABI 结构体尺寸与字段布局不变量
    if (sizeof(V5GarageVehicleRecord) != 256) return __LINE__;
    if (sizeof(V5Phase2StatusOut) != 32) return __LINE__;

    // 2. 扩展区 V6G2 编解码、越界改装槽裁剪与字符串终止保护
    V5GarageVehicleRecord rec{};
    rec.model_hash = 0x3FEF4C16u;
    rec.primary_color = 999;
    rec.secondary_color = -42;
    rec.neon_mask = 0xFFu;
    rec.mods[0] = 120;
    rec.mods[1] = -99;
    rec.mods[47] = 12;
    rec.slot_x = std::nanf("");
    rec.slot_y = 123.5f;
    rec.slot_z = 99999.0f;
    std::memset(rec.plate, 'A', sizeof(rec.plate));
    std::memset(rec.display_name, 'Z', sizeof(rec.display_name));
    sanitize_garage_record(rec);
    if (rec.primary_color != 255 || rec.secondary_color != -1 || rec.neon_mask != 0x0Fu) return __LINE__;
    if (rec.mods[0] != 63 || rec.mods[1] != -1 || rec.mods[47] != 12) return __LINE__;
    if (rec.slot_x != 0.0f || rec.slot_y != 123.5f || rec.slot_z != 0.0f) return __LINE__;
    if (rec.plate[15] != '\0' || rec.display_name[47] != '\0') return __LINE__;

    const std::uint32_t sample_parts[3]{0x11223344u, 0x55667788u, 0x99AABBCCu};
    pack_garage_ext(rec, 0xE72C8698u, sample_parts, 3u);
    std::uint32_t out_hi = 0u, out_cnt = 0u;
    std::uint32_t out_parts[kGarageMaxExtParts]{};
    if (!unpack_garage_ext(rec, out_hi, out_parts, out_cnt)) return __LINE__;
    if (out_hi != 0xE72C8698u || out_cnt != 3u || out_parts[0] != 0x11223344u || out_parts[2] != 0x99AABBCCu) return __LINE__;

    // 3. 追踪器识别与多车防重叠偏移不变量
    if (!is_tracker_part_hash(0x3A402C7Eu) || !is_tracker_part_hash(0x8C570222u) || is_tracker_part_hash(0x12345678u)) {
        return __LINE__;
    }
    const Position base_spot{100.0f, 200.0f, 10.0f};
    const Position occ[2]{{100.0f, 200.0f, 10.0f}, {103.8f, 200.0f, 10.0f}};
    const Position free_spot = compute_anti_overlap_spot(base_spot, 0.0f, false, occ, 2);
    // +1 槽 (103.8, 200) 被占用后应交替选择 -1 槽 (96.2, 200)
    if (std::fabs(free_spot.x - 96.2f) > 0.05f || std::fabs(free_spot.y - 200.0f) > 0.05f) return __LINE__;
    const Position bike_spot = compute_anti_overlap_spot(base_spot, 0.0f, true, occ, 1);
    if (std::fabs(bike_spot.x - 102.2f) > 0.05f) return __LINE__;

    // 4. 双持 3D 旋转往返、左手反推与双手合握分离不变量
    const Vec3f r_in{0.35f, -0.25f, 0.90f};
    const Mat3f b = basis_of_rot(r_in);
    const Vec3f r_out = rotation_of_basis(b);
    if (std::fabs(r_out.x - r_in.x) > 1e-3f || std::fabs(r_out.y - r_in.y) > 1e-3f || std::fabs(r_out.z - r_in.z) > 1e-3f) {
        return __LINE__;
    }
    const Mat3f id_basis{{{1.0f, 0.0f, 0.0f}, {0.0f, 1.0f, 0.0f}, {0.0f, 0.0f, 1.0f}}};
    Vec3f hp{};
    Mat3f hb{};
    const Vec3f a_pos{0.09f, 0.03f, -0.01f};
    const Vec3f a_rot{0.0f, v5_gps_loot::kPiF, 0.0f};
    if (!hand_frame_from_gun(v3_add({10.0f, 20.0f, 3.0f}, a_pos), basis_of_rot(a_rot), a_pos, a_rot, hp, hb)) return __LINE__;
    if (std::fabs(hp.x - 10.0f) > 1e-3f || std::fabs(hp.y - 20.0f) > 1e-3f || std::fabs(hp.z - 3.0f) > 1e-3f) return __LINE__;

    Vec3f ak_p{}, ak_r{};
    // 距离较远时不应触发合握分离
    if (compute_akimbo_attach_pose({0.0f, 0.0f, 0.0f}, id_basis, {0.60f, 0.0f, 0.0f}, id_basis, {1.0f, 0.0f, 0.0f},
                                   {0.0f, 0.0f, 0.0f}, 0.30f, 0.30f, ak_p, ak_r)) {
        return __LINE__;
    }
    // 距离小于 0.30m 时应向射手左侧（cross(+Z, +X) = +Y）分离 0.30m
    if (!compute_akimbo_attach_pose({0.0f, 0.0f, 0.0f}, id_basis, {0.05f, 0.0f, 0.0f}, id_basis, {1.0f, 0.0f, 0.0f},
                                    {0.0f, 0.0f, 0.0f}, 0.30f, 0.30f, ak_p, ak_r)) {
        return __LINE__;
    }
    if (std::fabs(ak_p.y - 0.30f) > 1e-3f) return __LINE__;

    // 5. Drive-By 判定不变量与 JOAAT 哈希校验
    if (!is_in_vehicle_flags(kComp71InVehicle) || !is_in_vehicle_flags(kComp71OnMount) || is_in_vehicle_flags(0u)) {
        return __LINE__;
    }
    if (!is_vehicle_driveby_layout_hash(kLayoutStdSeat) || !is_vehicle_driveby_layout_hash(kLayoutMode2Seat) ||
        is_vehicle_driveby_layout_hash(0x12345678u)) {
        return __LINE__;
    }
    if (!is_valid_driver_driveby_info(0x100000, 0u, 1u, 1u) ||
        is_valid_driver_driveby_info(0x100000, 0x00004000u, 1u, 1u) ||
        is_valid_driver_driveby_info(0x100000, 0x00000008u, 1u, 1u)) {
        return __LINE__;
    }
    if (!should_borrow_pistol_key(true, true, 0x11111111u, false, true, false) ||
        should_borrow_pistol_key(true, true, kPistolAnimKey, false, true, false) ||
        should_borrow_pistol_key(true, true, 0x11111111u, false, true, true)) {
        return __LINE__;
    }
    if (joaat_lower("WEAPON_PISTOL") != 0x1B06D571u || joaat_lower("SKEL_L_Hand") != kBoneLHand) return __LINE__;

    // 6. 可逆 .text 钩子与 NOP 补丁完整安装/失配拦截/原版还原自检（在隔离 RWX 沙盒页内执行）
    auto* sandbox = static_cast<std::uint8_t*>(
        VirtualAlloc(nullptr, 4096, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE));
    if (!sandbox) return __LINE__;
    std::memset(sandbox, 0xCC, 4096);
    std::memcpy(sandbox + 64, kPaAccuracyPrologue, kPaAccuracyLen);
    const std::uint64_t sandbox_hash32 = fnv1a(sandbox + 64, 32);

    std::atomic<std::uintptr_t> mock_orig{0};
    // 故意填入错误 FNV-1a：必须拒绝写入
    ReversibleDetour bad_detour{
        64, kPaAccuracyLen, kPaAccuracyPrologue, sandbox_hash32 ^ 1ull,
        reinterpret_cast<const void*>(&hooked_compute_accuracy), &mock_orig, {}, nullptr, nullptr, false
    };
    if (install_reversible_detour(reinterpret_cast<std::uintptr_t>(sandbox), bad_detour, true)) {
        VirtualFree(sandbox, 0, MEM_RELEASE);
        return __LINE__;
    }
    if (std::memcmp(sandbox + 64, kPaAccuracyPrologue, kPaAccuracyLen) != 0) {
        VirtualFree(sandbox, 0, MEM_RELEASE);
        return __LINE__;
    }

    // 校验通过后应原子安装 FF 25 绝对跳转 + 跳板，卸载后逐字节还原
    ReversibleDetour good_detour{
        64, kPaAccuracyLen, kPaAccuracyPrologue, sandbox_hash32,
        reinterpret_cast<const void*>(&hooked_compute_accuracy), &mock_orig, {}, nullptr, nullptr, false
    };
    if (!install_reversible_detour(reinterpret_cast<std::uintptr_t>(sandbox), good_detour, true)) {
        VirtualFree(sandbox, 0, MEM_RELEASE);
        return __LINE__;
    }
    if (!good_detour.installed || sandbox[64] != 0xFF || sandbox[65] != 0x25 ||
        mock_orig.load(std::memory_order_acquire) == 0) {
        uninstall_reversible_detour(good_detour);
        if (good_detour.trampoline) VirtualFree(good_detour.trampoline, 0, MEM_RELEASE);
        VirtualFree(sandbox, 0, MEM_RELEASE);
        return __LINE__;
    }
    uninstall_reversible_detour(good_detour);
    const bool detour_restored = (std::memcmp(sandbox + 64, kPaAccuracyPrologue, kPaAccuracyLen) == 0);
    if (good_detour.trampoline) VirtualFree(good_detour.trampoline, 0, MEM_RELEASE);

    // 验证 ReversibleNopPatch 的安装与完整原字节还原
    std::memcpy(sandbox + 128, kDbNullGuard2Bytes, 6);
    ReversibleNopPatch mock_nop{128, 6, kDbNullGuard2Bytes, false};
    const bool nop_on = install_reversible_nop(reinterpret_cast<std::uintptr_t>(sandbox), mock_nop) &&
                        sandbox[128] == 0x90 && sandbox[133] == 0x90;
    uninstall_reversible_nop(reinterpret_cast<std::uintptr_t>(sandbox), mock_nop);
    const bool nop_restored = (std::memcmp(sandbox + 128, kDbNullGuard2Bytes, 6) == 0);
    VirtualFree(sandbox, 0, MEM_RELEASE);

    if (!detour_restored || !nop_on || !nop_restored) return __LINE__;
    return 0;
}
