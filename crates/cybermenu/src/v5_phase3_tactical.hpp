// CyberMenu v5.0 Phase 3：战术机动与物理六件套原生引擎。
// 包含全部 6 个协同子系统（统一纳入 namespace v5_phase3，零冲突共享骨骼钩子与状态仲裁）：
// 1. Max Payne 3 飞扑射击与 360° 战术翻滚（参考 GPL-3.0 viper-mods/mod-dive-and-shoot 与 VladCorvi/PayneDive）
//    - 瞄准+跳跃或脉冲触发，四向飞扑/360° 翻滚、0.35s 闪避无敌帧、空中与落地 360° 瞄准射击、地形贴合与防穿墙
//    - 独立子弹时间倍率（0=关, 1=0.50x, 2=0.35x），通过 SET_TIME_SCALE 实现，绝不覆盖原生 Focus 槽位，退出平滑恢复 1.0x
// 2. 人质肉盾战术抓捕（参考 GPL-3.0 viper-mods/mod-hostage-shield）
//    - 抓取最近的人类 NPC/警员作为肉盾，支持子弹伤害吸收、周边敌对/警员迟疑、持人质瞄准开火、双臂解析 IK 同步
//    - 支持 4 种终结动作：前推投掷（Throw）、非致命击晕（KO）、处决枪决（Execute）与和平释放（Release）
//    - 持有期间输出 hostage_active=1 通知主控抑制自动格挡；死亡/上车/关闭开关时完整释放并还原状态
// 3. 原生匍匐姿态恢复（参考 GPL-3.0 ItsReaperGirl/ProneRestored-VI）
//    - 恢复引擎原生匍匐姿态（长按蹲伏趴下、爬行/瞄准/射击/换弹）与原生过渡动画剪辑
//    - 安全起身守卫：匍匐期间切换高倍狙击镜（FOV < 28°）或第一人称瞄准（view_mode == 2）时自动平滑起身并上报事件 6
// 4. TLOU2 八向定向移动（参考 GPL-3.0 viper-mods/mod-directional-movement）
//    - 纯原生 MotionGraph 引用计数参数绑定（0x1E20A59E + 0x9F09A71D）与平滑面朝对齐，零 VirtualProtect、零内联钩子
// 5. 经典 Euphoria 高空坠落布娃娃（参考 GPL-3.0 viper-mods/mod-euphoria-highfall）
//    - 监测自由落体高度与下落速度，将僵硬循环下落动画切换为原生 CTaskNMHighFall（TaskT304）自然挥舞，零内联钩子
// 6. 随时布娃娃娱乐特技（参考 GPL-3.0 viper-mods/mod-ragdoll-on-demand）
//    - 4 种模式（1=经典扑街, 2=海豚飞跃, 3=香蕉皮滑倒, 4=Euphoria 踉跄），触发期间短时置位 ragdoll_yield_active=1 让位防倒地
//
// 所有 1.0.2.1 (6AF783D4) 函数入口与补丁点均已针对游戏 PE 完成逐字节 / FNV-1a 实机校验，开关关闭时完整还原原版字节与状态。
#pragma once

namespace v5_phase3 {

// ============================================================================
// 1. 冻结 C ABI 状态快照与标志常量（严格 64 字节，与 Rust 端逐字节对齐）
// ============================================================================

struct V5Phase3StatusOut {
    std::uint8_t dive_active;                // 0=idle, 1=diving, 2=prone_recover, 3=rolling
    std::uint8_t dive_slomo_active;          // 0/1
    std::uint8_t hostage_active;             // 0/1（为 1 时主控抑制自动格挡）
    std::uint8_t hostage_hesitating_enemies; // 迟疑敌对数量
    std::uint8_t prone_active;               // 0/1
    std::uint8_t dir_move_active;            // 0/1
    std::uint8_t euphoria_active;            // 0/1
    std::uint8_t ragdoll_yield_active;       // 0/1（短时让位 No-Ragdoll）
    float dive_iframe_rem_sec;
    float dive_timescale;
    std::uint32_t hostage_handle;
    std::uint8_t hostage_is_law;
    std::uint8_t hostage_hp_pct;
    std::uint8_t last_event_code; // 0=无, 1=抓捕, 2=投掷, 3=击晕, 4=处决, 5=释放, 6=匍匐安全起身, 7=布娃娃特技, 8=高空坠落
    std::uint8_t pad0;
    std::uint32_t event_seq;
    char hostage_label[28];
    std::uint8_t reserved[8];
};

static_assert(sizeof(V5Phase3StatusOut) == 64, "V5Phase3StatusOut must be 64 bytes");
static_assert(offsetof(V5Phase3StatusOut, dive_iframe_rem_sec) == 8, "dive_iframe_rem_sec offset mismatch");
static_assert(offsetof(V5Phase3StatusOut, dive_timescale) == 12, "dive_timescale offset mismatch");
static_assert(offsetof(V5Phase3StatusOut, hostage_handle) == 16, "hostage_handle offset mismatch");
static_assert(offsetof(V5Phase3StatusOut, last_event_code) == 22, "last_event_code offset mismatch");
static_assert(offsetof(V5Phase3StatusOut, event_seq) == 24, "event_seq offset mismatch");
static_assert(offsetof(V5Phase3StatusOut, hostage_label) == 28, "hostage_label offset mismatch");
static_assert(offsetof(V5Phase3StatusOut, reserved) == 56, "reserved offset mismatch");

// 控制标志位（flags）
constexpr std::uint32_t kFlagDiveShoot = 1u << 0;
constexpr std::uint32_t kFlagDiveStyleRoll = 1u << 1;
constexpr std::uint32_t kFlagHostageShield = 1u << 2;
constexpr std::uint32_t kFlagProneRestored = 1u << 3;
constexpr std::uint32_t kFlagDirMovement = 1u << 4;
constexpr std::uint32_t kFlagEuphoriaHighfall = 1u << 5;
constexpr std::uint32_t kFlagRagdollDemand = 1u << 6;

// 边沿脉冲动作位（action_bits）
constexpr std::uint32_t kActTriggerDive = 1u << 0;
constexpr std::uint32_t kActHostageGrabOrRelease = 1u << 1;
constexpr std::uint32_t kActHostageThrow = 1u << 2;
constexpr std::uint32_t kActHostageKo = 1u << 3;
constexpr std::uint32_t kActHostageExecute = 1u << 4;
constexpr std::uint32_t kActTriggerRagdoll = 1u << 5;
constexpr std::uint32_t kActToggleDirMove = 1u << 6;

// 事件码枚举（last_event_code）
constexpr std::uint8_t kEvtNone = 0u;
constexpr std::uint8_t kEvtGrab = 1u;
constexpr std::uint8_t kEvtThrow = 2u;
constexpr std::uint8_t kEvtKo = 3u;
constexpr std::uint8_t kEvtExec = 4u;
constexpr std::uint8_t kEvtRelease = 5u;
constexpr std::uint8_t kEvtProneStandup = 6u;
constexpr std::uint8_t kEvtRagdoll = 7u;
constexpr std::uint8_t kEvtHighfall = 8u;

// 飞扑状态枚举（dive_active）
constexpr std::uint8_t kDiveIdle = 0u;
constexpr std::uint8_t kDiveAirborne = 1u;
constexpr std::uint8_t kDiveProneRecover = 2u;
constexpr std::uint8_t kDiveRolling = 3u;

// ============================================================================
// 2. 经 6AF783D4 (1.0.2.1) PE 实机核验的入口、补丁点与偏移常量
// ============================================================================

// --- 统一骨骼 / 服装布料 / 头发物理调用点 ---
constexpr GameEntry fn_skel_update{0x04DA5740, 0x849BED7C7CA8A3BBull};
constexpr std::uintptr_t kSkelCallRvas[4]{0x00329761, 0x02BB4564, 0x048AB436, 0x04DA56C3};
constexpr std::uint64_t kSkelCallHash16[4]{
    0x06299E260D0BE2DBull,
    0x9A1CBCA8B6B1E56Dull,
    0x05D882DDEDC26510ull,
    0x20C798BD8EE36ACDull,
};

constexpr std::uintptr_t rva_secmo_foreach_call = 0x0518B72E;
constexpr std::uint64_t hash16_secmo_foreach_call = 0x6A2601A7A385C2F3ull;
constexpr GameEntry fn_secmo_foreach{0x0005AEF0, 0x9DD64F77842A5021ull};
constexpr GameEntry fn_secmo_set_weight{0x04EA4F30, 0xBB40D2431A36D93Bull};

constexpr std::uintptr_t rva_hair_update_flags_call = 0x02BD48B3;
constexpr std::uint64_t hash16_hair_update_flags_call = 0x25EB75CD51C4C3FBull;
constexpr GameEntry fn_hair_update_flags{0x02BD3820, 0x8F043170FEDF5F9Full};

constexpr std::uintptr_t rva_hair_get_bounds_call = 0x02BD43E1;
constexpr std::uint64_t hash16_hair_get_bounds_call = 0x6B148072824C22F5ull;
constexpr GameEntry fn_hair_get_bounds{0x04EDDD90, 0xA06B2B77C7B7F4B7ull};

// crSkeleton 布局偏移（经 0x04DA5740 / 0x04EC0A70 反汇编实证）
constexpr std::size_t kSkelBufferOff = 0x00;
constexpr std::size_t kSkelNumSubOff = 0x14;
constexpr std::size_t kSkelDataArrayOff = 0x18;
constexpr std::size_t kSkelSubParentsOff = 0x198;
constexpr std::size_t kSkelTotalBonesOff = 0x1D4;
constexpr std::size_t kSkelActiveBonesOff = 0x1D8;
constexpr std::size_t kSkelDataParentsOff = 0x28;
constexpr std::size_t kSkelDataNumBonesOff = 0x6C;
constexpr std::size_t kTransformVSize = 0x30;

// --- 物理 / 时间倍率 / 武器 / 相机 / 控制直接入口 ---
constexpr GameEntry fn_time_scale_set{0x03E957B0, 0xCC3B6470C0F83ACDull};
constexpr std::uintptr_t rva_time_warp_blocked = 0x098F8278;

constexpr GameEntry fn_set_posture_direct{0x00A00F00, 0x514A097E9BA92597ull};
constexpr GameEntry fn_cweapon_fire{0x00E0A0A0, 0xC6A861A4F8DA7740ull};
constexpr GameEntry fn_equip_slots_cweapon{0x050975B0, 0xAA23A5CB89E88B1Dull};
constexpr GameEntry fn_equip_slots_hash{0x00C173E0, 0xCD213B5DA9DF8823ull};
constexpr GameEntry fn_equip_comp{0x050E1520, 0x5664A018DDC9DBEAull};

constexpr GameEntry fn_ctrl_get{0x00B1B030, 0x7C7003AC2C673B95ull};
constexpr GameEntry fn_ctrl_lookup{0x00B1B050, 0x3371F790EBFDEA85ull};
constexpr GameEntry fn_ctrl_resolve{0x0501BDA0, 0x30894FEDE9FAB2DAull};
constexpr GameEntry fn_ctrl_state{0x0501BC50, 0x9EBE85A80D62DBE0ull};
constexpr GameEntry fn_ctrl_val{0x04DB8640, 0x84912A0DD5214832ull};
constexpr std::uintptr_t rva_pad_devices = 0x09AB1CE0;
constexpr std::uintptr_t rva_pad_vtable = 0x065F1CC0;

constexpr GameEntry fn_phys_comp{0x050BB780, 0x0488A67C4C16DECCull};
constexpr GameEntry fn_phys_get_vel{0x04E40A00, 0x1A7EFE578C5F5381ull};
constexpr GameEntry fn_phys_set_vel{0x001E3B80, 0xC12A4DF9E8892F24ull};
constexpr GameEntry fn_phys_set_angvel{0x016FF9F0, 0xC12A4DF9E8892F24ull};
constexpr GameEntry fn_ped_set_dmg_mult{0x04BE3640, 0xF8348B3113787029ull};
constexpr GameEntry fn_cam_view_mode_dir{0x05047900, 0x9B0C46650F4D4114ull};
constexpr std::uintptr_t rva_final_cam_fov = 0x0A02CF90;

// --- TLOU2 定向移动纯原生入口（零钩子、零 VirtualProtect） ---
constexpr GameEntry fn_bind_mg_param{0x0004CF50, 0x96D36A4ADCF6D898ull};
constexpr GameEntry fn_set_mg_bool{0x004B8F10, 0x3F0071F3B5F56FEDull};
constexpr GameEntry fn_clear_mg_param{0x05436AF0, 0xB89B5EC3A98B9767ull};
constexpr GameEntry fn_get_ped_flags_comp{0x04FA1860, 0xCFCE1251825DD3ECull};
constexpr GameEntry fn_posture_sync_strafe{0x0047D790, 0x76A71DF097C3A430ull};
constexpr GameEntry fn_desired_heading_yaw{0x04E2D0F0, 0x4051C3934F09D402ull};
constexpr GameEntry fn_posture_set_facing{0x04E2DD40, 0x2A6A1BD5AC7141A4ull};

// --- Euphoria Highfall & NaturalMotion Task439 纯原生入口（零钩子） ---
constexpr GameEntry fn_ped_intel{0x04DA10F0, 0xD2E07C8E644EF0FEull};
constexpr GameEntry fn_task_pool_hook{0x0004C030, 0x113ABEF1985B5F91ull};
constexpr GameEntry fn_task_tree_set{0x00481720, 0x0351B1640F0745A2ull};
constexpr GameEntry fn_ped_task_tree_set{0x01121D90, 0x4122E8EA7B30DBBBull};
constexpr GameEntry fn_task439_ctor{0x01934B20, 0x67B25A77A2D5BD8Eull};
constexpr GameEntry fn_ped_start_ragdoll_timer{0x058FFF20, 0x0DFB3C1A56A408BCull};
constexpr GameEntry fn_ped_prepare_ragdoll{0x04620600, 0x639E8A4851753A91ull};
constexpr GameEntry fn_chute_comp{0x04DD7540, 0x741087A281E6E12Full};
constexpr std::uintptr_t rva_task_pool = 0x0AB56668;

// --- Prone Restored 原生函数与可逆补丁点（全部实机 PE 核验） ---
constexpr GameEntry fn_prone_req_loco{0x05C193F0, 0x2AA075AD81206F56ull};
constexpr std::uintptr_t rva_prone_refusal[3]{0x00C7B0FD, 0x00C7B113, 0x00C7B128};
constexpr std::uint64_t hash16_prone_refusal[3]{
    0xC00231835D0020AAull,
    0xDC181791301FFEFBull,
    0xA00EAF90E9EEAE13ull,
};
constexpr std::uint8_t kProneRefusalOrig[3][6]{
    {0x0F, 0x85, 0x93, 0x01, 0x00, 0x00},
    {0x0F, 0x85, 0x7D, 0x01, 0x00, 0x00},
    {0x0F, 0x85, 0x68, 0x01, 0x00, 0x00},
};
constexpr std::uintptr_t rva_rest_prompt_table = 0x064CA9D0;
constexpr std::size_t kRestPromptEntry = 63;
constexpr std::uintptr_t rva_rest_prompt_fired = 0x036FC360;
constexpr std::uint64_t hash16_rest_prompt_fired = 0xAE552AF193E1BC44ull;
constexpr std::uintptr_t rva_rest_chk[2]{0x00CAE4EF, 0x00CAE4FC};
constexpr std::uintptr_t rva_rest_chk_tgt[2]{0x00CAE6B0, 0x00B8DE00};
constexpr std::uint64_t hash16_rest_chk[2]{0x7E6291727BA25F15ull, 0x8F064F10D27232D8ull};
constexpr std::uintptr_t rva_rest_prop = 0x00CAEBEA;
constexpr std::uint64_t hash16_rest_prop = 0x5D7764807C3FF469ull;
constexpr std::uintptr_t rva_rest_spot = 0x02043069;
constexpr std::uint64_t hash16_rest_spot = 0x9E3AC37980659D4Cull;
constexpr std::uintptr_t rva_rest_state_call = 0x00CAEA36;
constexpr std::uintptr_t rva_rest_state_tgt = 0x0048DEF0;
constexpr std::uint64_t hash16_rest_state_call = 0xC5F0D8CB29E103D1ull;
constexpr std::uintptr_t rva_player_state_global = 0x0A94542C;

constexpr std::uintptr_t rva_prone_selector = 0x00AE9890;
constexpr std::uint64_t hash16_prone_selector = 0x551DA7A4EC1D90FDull;
constexpr std::uintptr_t rva_prone_walk_site = 0x042B9CEC;
constexpr std::uintptr_t rva_prone_walk_fail = 0x042B9D93;
constexpr std::uint64_t hash16_prone_walk_site = 0x49D0FC76519CCA16ull;
constexpr std::uintptr_t rva_prone_pose_pick = 0x00F24E36;
constexpr std::uint64_t hash16_prone_pose_pick = 0x839E0B3008BB7264ull;
constexpr std::uintptr_t rva_prone_ctrl_check = 0x00F248D0;
constexpr std::uint64_t hash16_prone_ctrl_check = 0x849025B77F116F09ull;
constexpr std::uintptr_t rva_aim_def_type = 0x0634A698;
constexpr std::uintptr_t rva_aim_entry_type = 0x066A69C0;
constexpr std::uintptr_t rva_rifle_pose_table_type = 0x0634A508;
constexpr std::uintptr_t rva_rifle_pose_type = 0x0634CEF8;
constexpr std::uintptr_t rva_pose_set_registry = 0x07C26480;

// --- VM 原生脚本调用入口（全部经 js 分支目标与 32B FNV-1a 实机核验） ---
constexpr GameEntry nat_attach_entity{0x03C05B90, 0xDCA387EB5EBD14CFull};
constexpr GameEntry nat_detach_entity{0x03C071E0, 0x2092E87BF522FF36ull};
constexpr GameEntry nat_set_collision{0x03C134D0, 0x6832A41A6F05B37Cull};
constexpr GameEntry nat_set_block_events{0x03C15A50, 0x262C9D646B7DC743ull};
constexpr GameEntry nat_clear_ped_events{0x04BC7B60, 0x7838965339656709ull};
constexpr GameEntry nat_force_motion_state{0x04BCA100, 0xC30FF198581FCFE3ull};
constexpr GameEntry nat_request_anim_dict{0x04469DE0, 0xA0BD40FE966EFBD9ull};
constexpr GameEntry nat_has_anim_dict{0x04469400, 0x6F6F990B43C195DBull};
constexpr GameEntry nat_play_scripted_anim{0x044C15B0, 0x2AE0139BBB93FDFCull};
constexpr GameEntry nat_anim_cur_time{0x03C09840, 0x8100627098527FC4ull};
constexpr GameEntry nat_is_playing_anim{0x03C0E3E0, 0x2A3FFE6A4DE55F68ull};
constexpr GameEntry nat_stop_anim_task{0x044C41A0, 0x7967922142ACECE9ull};
constexpr GameEntry nat_stop_anim_playback{0x044C4140, 0x46BC8960ABDB926Eull};
constexpr GameEntry nat_ctrl_pressed{0x04BCF600, 0x9E22DFF6C796AA7Bull};
constexpr GameEntry nat_ctrl_just_pressed{0x04BCF540, 0x5896910FF97F5268ull};
constexpr GameEntry nat_disable_ctrl{0x04BC94F0, 0x8AACBF6149A32303ull};
constexpr GameEntry nat_enable_ctrl{0x04BC9A60, 0x052A02C1B9D27B82ull};
constexpr GameEntry nat_ctrl_normal{0x04BCA980, 0x93DC14BD95B1AB09ull};
constexpr GameEntry nat_is_swimming{0x04BD1AB0, 0xC3FC2FF15F6D4D01ull};
constexpr GameEntry nat_is_falling{0x04BD0500, 0xB2AC483DD81241CEull};
constexpr GameEntry nat_is_ragdoll{0x04BD1410, 0xB13DE31F8B85D58Bull};
constexpr GameEntry nat_set_max_move_ratio{0x04BD9930, 0x404AB0DC6DCB74B0ull};
constexpr GameEntry nat_clr_max_move_ratio{0x04BC7EE0, 0xC077966E48BE5F58ull};
constexpr GameEntry nat_task_fall_over{0x044C7E90, 0x328D821AD831406Aull};
constexpr GameEntry nat_task_stand_still{0x044C84E0, 0x3B365FEE9E53880Dull};
constexpr GameEntry nat_task_face_entity{0x044C87F0, 0xBCB77ECBAB9E5A8Full};
constexpr GameEntry nat_task_flee_entity{0x044C5260, 0x3A494DADF32E12BDull};
constexpr GameEntry nat_activate_physics{0x044FBB70, 0xC63E5DF882CDD3B9ull};
constexpr GameEntry nat_apply_force{0x03C05850, 0xD299143AF31F2F1Bull};
constexpr GameEntry nat_apply_damage{0x04BD88B0, 0x3A1B70CEBEFE06BFull};
constexpr GameEntry nat_get_water_height{0x04A87930, 0x34238BDCDA1E818Dull};
constexpr GameEntry nat_get_final_cam_fov{0x03CD2FD0, 0xDD6C63DC81CA9678ull};
constexpr GameEntry nat_get_health{0x03C09F50, 0xDFA9132C154A0B6Full};
constexpr GameEntry nat_get_max_health{0x03C0A3E0, 0x179B492DEA508D79ull};
constexpr GameEntry nat_set_health{0x03C13BE0, 0x9E1F656B2CF3741Bull};
constexpr GameEntry nat_shoot_bullet_ignore{0x03E843B0, 0xA41396F4FC40E8D6ull};

// --- 常用哈希常量（骨骼 / 输入 / 关系组 / 姿态 / 模型） ---
constexpr std::uint32_t kBonePelvis = 0x8133DE19u;
constexpr std::uint32_t kBoneSpine0 = 0x41E5D6A1u;
constexpr std::uint32_t kBoneSpine1 = 0xE07293B0u;
constexpr std::uint32_t kBoneSpine2 = 0xF242374Fu;
constexpr std::uint32_t kBoneSpine3 = 0x2B3FA955u;
constexpr std::uint32_t kBoneSpine4 = 0xFA0CC6E4u;
constexpr std::uint32_t kBoneSpine5 = 0xA54D1D66u;
constexpr std::uint32_t kBoneNeck0 = 0x216B0232u;
constexpr std::uint32_t kBoneHead = 0x34C53E77u;
constexpr std::uint32_t kBoneLUpperArm = 0x3363E579u;
constexpr std::uint32_t kBoneLForearm = 0x052EA8FAu;
constexpr std::uint32_t kBoneLHand = 0xA49BBD43u;
constexpr std::uint32_t kBoneRClavicle = 0xB13045DCu;
constexpr std::uint32_t kBoneRUpperArm = 0x0295D8F8u;
constexpr std::uint32_t kBoneRForearm = 0xB409B89Du;
constexpr std::uint32_t kBoneRHand = 0xB35ABA83u;
constexpr std::uint32_t kBoneLThigh = 0x3314F242u;
constexpr std::uint32_t kBoneLCalf = 0xAF6F89C0u;
constexpr std::uint32_t kBoneLFoot = 0x3EC3BB37u;
constexpr std::uint32_t kBoneRThigh = 0x364E7F26u;
constexpr std::uint32_t kBoneRCalf = 0xD1BD2D01u;
constexpr std::uint32_t kBoneRFoot = 0xAFCE3373u;
constexpr std::uint32_t kBonePhRHand = 0x81D2D8BEu;
constexpr std::uint32_t kBonePhLHand = 0x3331F5D7u;
constexpr std::uint32_t kBoneIkRHand = 0x04666F78u;
constexpr std::uint32_t kBoneIkLHand = 0xB14F571Au;
constexpr std::uint32_t kBoneIkHead = 0x97978081u;

constexpr std::uint32_t kInputDuck = 0xDB096B85u;
constexpr std::uint32_t kInputJump = 0xD9D0E1C0u;
constexpr std::uint32_t kInputAim = 0xF84FA74Fu;
constexpr std::uint32_t kInputAttack = 0x07CE1E61u;
constexpr std::uint32_t kInputAttack2 = 0x0283C582u;
constexpr std::uint32_t kInputSprint = 0x8FFC75D6u;
constexpr std::uint32_t kInputMoveUd = 0xFDA83190u;
constexpr std::uint32_t kInputMoveLr = 0x4D8FB4C1u;
constexpr std::uint32_t kInputFrontendRt = 0x6FED71BCu;
constexpr std::uint32_t kInputFrontendLt = 0x51104035u;
constexpr std::uint32_t kInputFrontendAccept = 0xC7B5340Au;
constexpr std::uint32_t kInputCursorAccept = 0x9D2AEA88u;

constexpr std::uint32_t kRelGroupCivMale = 0x02B8FA80u;
constexpr std::uint32_t kRelGroupHatesPlayer = 0x84DCFAADu;
constexpr std::uint32_t kRelGroupCop = 0xA49E591Cu;

constexpr std::uint64_t kModelJason = 0xFBF1DAE41545B75Dull;
constexpr std::uint64_t kModelLucia = 0x6B13B6B43F959856ull;

constexpr std::uint32_t kMgParamForceStrafe = 0x1E20A59Eu;
constexpr std::uint32_t kMgParamStrafeFacing = 0x9F09A71Du;

constexpr std::uint32_t kMotionIdle = 0x9072A713u;
constexpr std::uint32_t kMotionWalk = 0xD827C3DBu;
constexpr std::uint32_t kMotionRun = 0xFFF7E7A4u;
constexpr std::uint32_t kMotionCrouchIdle = 0x43FB099Eu;
constexpr std::uint32_t kMotionCrouchWalk = 0x08C31A98u;
constexpr std::uint32_t kMotionCrouchRun = 0x3593CF09u;
constexpr std::uint32_t kMotionProneIdle = 0x67F65CA9u;
constexpr std::uint32_t kMotionProneWalk = 0x86C9EB50u;
constexpr std::uint32_t kMotionProneRun = 0xAE5197DBu;

constexpr std::uint32_t kTaskTypeNmHighfall = 304u;
constexpr std::uint32_t kTaskTypeGetUp = 306u;
constexpr std::uint32_t kTaskTypeRagdoll = 319u;
constexpr std::uint32_t kTaskTypeNmWrapper = 439u;

constexpr int kDamageTypeBullet = 4;
constexpr int kDamageTypeFall = 10;

// ============================================================================
// 3. 纯 C++14 数学、四元数、刚体变换与解析 2 骨骼 IK 引擎
// ============================================================================

constexpr float kPi = 3.1415926535897932f;
constexpr float kHalfPi = 1.5707963267948966f;
constexpr float kTau = 6.2831853071795865f;

inline float p3_clampf(float v, float lo, float hi) noexcept {
    if (!std::isfinite(v)) return lo;
    return esp_v1::clamp_f(v, lo, hi);
}

inline int p3_clampi(int v, int lo, int hi) noexcept {
    return v < lo ? lo : (v > hi ? hi : v);
}

inline std::uint32_t joaat_lower(const char* s) noexcept {
    std::uint32_t h = 0;
    if (!s) return 0;
    for (; *s; ++s) {
        unsigned char c = static_cast<unsigned char>(*s);
        if (c >= 'A' && c <= 'Z') c = static_cast<unsigned char>(c + 32);
        h += c;
        h += h << 10;
        h ^= h >> 6;
    }
    h += h << 3;
    h ^= h >> 11;
    h += h << 15;
    return h;
}

inline float wrap_pi(float a) noexcept {
    if (!std::isfinite(a)) return 0.0f;
    a = std::fmod(a + kPi, kTau);
    if (a < 0.0f) a += kTau;
    return a - kPi;
}

inline float smootherstep(float t) noexcept {
    const float u = p3_clampf(t, 0.0f, 1.0f);
    return u * u * u * (u * (u * 6.0f - 15.0f) + 10.0f);
}

inline float exp_smooth_alpha(float rate_per_s, float dt_s) noexcept {
    if (!std::isfinite(rate_per_s) || !std::isfinite(dt_s) || rate_per_s <= 0.0f || dt_s <= 0.0f) return 0.0f;
    return p3_clampf(1.0f - std::exp(-rate_per_s * dt_s), 0.0f, 1.0f);
}

struct Vec3 {
    float x, y, z;
};

struct Quat {
    float x, y, z, w;
};

struct TransformV {
    float rot[4];   // [x, y, z, w]
    float trans[4]; // [x, y, z, w]
    float scale[4]; // [x, y, z, w]
};
static_assert(sizeof(TransformV) == 0x30, "TransformV must be 48 bytes");

inline bool vec3_finite(Vec3 v) noexcept {
    return std::isfinite(v.x) && std::isfinite(v.y) && std::isfinite(v.z);
}

inline Vec3 vec3_add(Vec3 a, Vec3 b) noexcept { return {a.x + b.x, a.y + b.y, a.z + b.z}; }
inline Vec3 vec3_sub(Vec3 a, Vec3 b) noexcept { return {a.x - b.x, a.y - b.y, a.z - b.z}; }
inline Vec3 vec3_scale(Vec3 a, float s) noexcept { return {a.x * s, a.y * s, a.z * s}; }
inline float vec3_dot(Vec3 a, Vec3 b) noexcept { return a.x * b.x + a.y * b.y + a.z * b.z; }
inline Vec3 vec3_cross(Vec3 a, Vec3 b) noexcept {
    return {a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x};
}
inline float vec3_len(Vec3 a) noexcept {
    const float d = vec3_dot(a, a);
    return (std::isfinite(d) && d > 0.0f) ? std::sqrt(d) : 0.0f;
}
inline Vec3 vec3_norm(Vec3 a, Vec3 fallback) noexcept {
    const float l = vec3_len(a);
    if (!std::isfinite(l) || l <= 1e-6f) return fallback;
    const float inv = 1.0f / l;
    return {a.x * inv, a.y * inv, a.z * inv};
}
inline Vec3 vec3_sanitize(Vec3 v) noexcept {
    return {std::isfinite(v.x) ? v.x : 0.0f, std::isfinite(v.y) ? v.y : 0.0f, std::isfinite(v.z) ? v.z : 0.0f};
}
inline Vec3 vec3_clamp_len(Vec3 v, float max_len) noexcept {
    v = vec3_sanitize(v);
    const float l = vec3_len(v);
    if (l > max_len && l > 1e-4f) return vec3_scale(v, max_len / l);
    return v;
}

inline Quat quat_id() noexcept { return {0.0f, 0.0f, 0.0f, 1.0f}; }

inline Quat quat_norm(Quat q) noexcept {
    const float n2 = q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w;
    if (!std::isfinite(n2) || n2 <= 1e-10f) return quat_id();
    const float inv = 1.0f / std::sqrt(n2);
    return {q.x * inv, q.y * inv, q.z * inv, q.w * inv};
}

inline bool quat_valid(const float q[4]) noexcept {
    if (!std::isfinite(q[0]) || !std::isfinite(q[1]) || !std::isfinite(q[2]) || !std::isfinite(q[3])) return false;
    const float n2 = q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3];
    return n2 >= 0.90f && n2 <= 1.10f;
}

inline Quat quat_mul(Quat a, Quat b) noexcept {
    return {
        a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y,
        a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x,
        a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w,
        a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
    };
}

inline Vec3 quat_rot_vec(Quat q, Vec3 v) noexcept {
    const Vec3 u{q.x, q.y, q.z};
    const Vec3 t = vec3_scale(vec3_cross(u, v), 2.0f);
    return vec3_add(vec3_add(v, vec3_scale(t, q.w)), vec3_cross(u, t));
}

inline Quat quat_axis_angle(Vec3 axis, float rad) noexcept {
    const float l = vec3_len(axis);
    if (!std::isfinite(rad) || l <= 1e-6f) return quat_id();
    const float half = rad * 0.5f;
    const float s = std::sin(half) / l;
    return quat_norm({axis.x * s, axis.y * s, axis.z * s, std::cos(half)});
}

inline Quat quat_slerp(Quat a, Quat b, float t) noexcept {
    t = p3_clampf(t, 0.0f, 1.0f);
    float dot = a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w;
    if (dot < 0.0f) {
        dot = -dot;
        b = {-b.x, -b.y, -b.z, -b.w};
    }
    if (dot > 0.9995f) {
        return quat_norm({
            a.x + (b.x - a.x) * t,
            a.y + (b.y - a.y) * t,
            a.z + (b.z - a.z) * t,
            a.w + (b.w - a.w) * t,
        });
    }
    const float theta = std::acos(p3_clampf(dot, -1.0f, 1.0f));
    const float s = std::sin(theta);
    if (std::fabs(s) < 1e-6f) return a;
    const float w0 = std::sin((1.0f - t) * theta) / s;
    const float w1 = std::sin(t * theta) / s;
    return quat_norm({
        a.x * w0 + b.x * w1,
        a.y * w0 + b.y * w1,
        a.z * w0 + b.z * w1,
        a.w * w0 + b.w * w1,
    });
}

inline Quat quat_from_to(Vec3 from, Vec3 to) noexcept {
    const Vec3 u = vec3_norm(from, {0.0f, 0.0f, 0.0f});
    const Vec3 v = vec3_norm(to, {0.0f, 0.0f, 0.0f});
    if (vec3_len(u) < 0.5f || vec3_len(v) < 0.5f) return quat_id();
    const float dot = p3_clampf(vec3_dot(u, v), -1.0f, 1.0f);
    if (dot > 0.99999f) return quat_id();
    if (dot < -0.99999f) {
        const Vec3 ortho = std::fabs(u.z) < 0.8f ? Vec3{0.0f, 0.0f, 1.0f} : Vec3{1.0f, 0.0f, 0.0f};
        const Vec3 ax = vec3_norm(vec3_cross(u, ortho), {0.0f, 0.0f, 1.0f});
        return {ax.x, ax.y, ax.z, 0.0f};
    }
    const Vec3 c = vec3_cross(u, v);
    return quat_norm({c.x, c.y, c.z, 1.0f + dot});
}

inline TransformV transform_compose(const TransformV& parent, const TransformV& local) noexcept {
    const Quat pr{parent.rot[0], parent.rot[1], parent.rot[2], parent.rot[3]};
    const Quat lr{local.rot[0], local.rot[1], local.rot[2], local.rot[3]};
    const Quat nr = quat_norm(quat_mul(pr, lr));
    const Vec3 scaled{local.trans[0] * parent.scale[0], local.trans[1] * parent.scale[1], local.trans[2] * parent.scale[2]};
    const Vec3 rt = quat_rot_vec(pr, scaled);
    TransformV out{};
    out.rot[0] = nr.x; out.rot[1] = nr.y; out.rot[2] = nr.z; out.rot[3] = nr.w;
    out.trans[0] = parent.trans[0] + rt.x;
    out.trans[1] = parent.trans[1] + rt.y;
    out.trans[2] = parent.trans[2] + rt.z;
    out.trans[3] = local.trans[3];
    out.scale[0] = parent.scale[0] * local.scale[0];
    out.scale[1] = parent.scale[1] * local.scale[1];
    out.scale[2] = parent.scale[2] * local.scale[2];
    out.scale[3] = local.scale[3];
    return out;
}

struct RigidXform {
    Quat q;
    Vec3 t;
};

inline Vec3 rigid_apply(const RigidXform& xf, Vec3 p) noexcept {
    return vec3_add(quat_rot_vec(xf.q, p), xf.t);
}

inline RigidXform rigid_compose(const RigidXform& outer, const RigidXform& inner) noexcept {
    return {quat_norm(quat_mul(outer.q, inner.q)), rigid_apply(outer, inner.t)};
}

inline RigidXform rigid_pivot_rot(const RigidXform& base, Quat q_post, Vec3 pivot_cur) noexcept {
    const Quat q = quat_norm(quat_mul(q_post, base.q));
    const Vec3 dt = vec3_sub(base.t, pivot_cur);
    return {q, vec3_add(pivot_cur, quat_rot_vec(q_post, dt))};
}

inline void basis_from_heading(float heading_rad, Vec3& right, Vec3& fwd, Vec3& up) noexcept {
    const float s = std::sin(heading_rad);
    const float c = std::cos(heading_rad);
    right = {c, s, 0.0f};
    fwd = {-s, c, 0.0f};
    up = {0.0f, 0.0f, 1.0f};
}

inline float smooth_heading_toward(float cur_rad, float target_rad, float max_step_rad) noexcept {
    const float diff = wrap_pi(target_rad - cur_rad);
    const float step = p3_clampf(diff, -max_step_rad, max_step_rad);
    return wrap_pi(cur_rad + step);
}

// ============================================================================
// 4. 六大子系统纯逻辑与状态机（供运行时与 mandy_v5_p3_test 共同验收）
// ============================================================================

// --- 4A. Max Payne 3 飞扑射击与子弹时间状态机 ---

constexpr float kDiveIframeSec = 0.35f;
constexpr ULONGLONG kDiveAirNormalMs = 740;
constexpr ULONGLONG kDiveLedgeMaxAirMs = 2000;
constexpr ULONGLONG kDiveProneGraceMs = 320;
constexpr ULONGLONG kDiveProneMaxMs = 4500;
constexpr ULONGLONG kDiveStandupMs = 380;
constexpr ULONGLONG kDiveRollTotalMs = 600;
constexpr ULONGLONG kDiveRollSustainMs = 440;
constexpr ULONGLONG kDiveCooldownMs = 450;
constexpr ULONGLONG kDiveSlomoRampMs = 240;
constexpr float kRollCapsuleClearanceM = 0.45f;
constexpr float kRollTravelNormalM = 2.55f;
constexpr float kDiveTravelNormalM = 4.30f;
constexpr float kDivePeakNormalM = 0.64f;
constexpr float kRollPivotZ = 0.045f;
constexpr float kRollTuckDropZ = 0.34f;

inline float dive_slomo_target_scale(std::uint32_t slomo_mode) noexcept {
    if (slomo_mode == 1u) return 0.50f;
    if (slomo_mode == 2u) return 0.35f;
    return 1.00f;
}

struct DiveArcSample {
    float horiz_speed;
    float vel_z;
};

inline DiveArcSample eval_shootdodge_arc(float game_ms, float travel_m, float peak_m, float dur_ms) noexcept {
    const float T = (dur_ms > 100.0f ? dur_ms : 740.0f) * 0.001f;
    const float t = (game_ms > 0.0f ? game_ms : 0.0f) * 0.001f;
    const float u = p3_clampf(t / T, 0.0f, 1.0f);
    // 水平速度由起跳峰值平滑衰减，保持经典 Max Payne 空中滑翔弧线
    const float h_v0 = (travel_m / T) * 1.28f;
    const float h_speed = (t <= T) ? (h_v0 * (1.0f - 0.38f * u)) : (h_v0 * 0.35f);
    // 抛物线解析速度：v0 = 4*H/T, g = 8*H/T^2
    const float v0_z = 4.0f * peak_m / T;
    const float g = 8.0f * peak_m / (T * T);
    float vz = v0_z - g * t;
    if (vz < -12.0f) vz = -12.0f;
    return {h_speed, vz};
}

inline float clamp_step_for_obstacle(float desired_step, bool has_hit, float hit_dist, bool& blocked) noexcept {
    blocked = false;
    if (!has_hit || !std::isfinite(hit_dist)) return desired_step;
    const float avail = hit_dist - kRollCapsuleClearanceM;
    if (avail <= 0.01f) {
        blocked = true;
        return 0.0f;
    }
    if (avail < desired_step) {
        blocked = true;
        return avail;
    }
    return desired_step;
}

inline Vec3 compute_dive_dir_from_input(float cam_yaw_rad, float move_lr, float move_ud, bool& is_back_dive) noexcept {
    Vec3 right{}, fwd{}, up{};
    basis_from_heading(cam_yaw_rad, right, fwd, up);
    const float lx = std::isfinite(move_lr) ? move_lr : 0.0f;
    // GTA VI INPUT_MOVE_UD: 向前为负 (-1)，向后为正 (+1)
    const float ly = std::isfinite(move_ud) ? -move_ud : 0.0f;
    const float mag = std::sqrt(lx * lx + ly * ly);
    if (mag < 0.22f) {
        is_back_dive = false;
        return fwd;
    }
    const float nx = lx / mag;
    const float ny = ly / mag;
    is_back_dive = (ny < -0.55f);
    return vec3_norm({right.x * nx + fwd.x * ny, right.y * nx + fwd.y * ny, 0.0f}, fwd);
}

inline Vec3 compute_local_axis_for_dir(Vec3 world_dir, Vec3 ped_right, Vec3 ped_fwd) noexcept {
    const float dx = world_dir.x * ped_right.x + world_dir.y * ped_right.y;
    const float dy = world_dir.x * ped_fwd.x + world_dir.y * ped_fwd.y;
    const float len = std::sqrt(dx * dx + dy * dy);
    if (!std::isfinite(len) || len <= 1e-4f) return {-1.0f, 0.0f, 0.0f};
    return {-dy / len, dx / len, 0.0f};
}

inline float compute_target_body_roll(Vec3 axis_local, Vec3 aim_local) noexcept {
    const Vec3 spine_horiz = vec3_norm({axis_local.y, -axis_local.x, 0.0f}, {0.0f, 1.0f, 0.0f});
    const Vec3 spine_left{-spine_horiz.y, spine_horiz.x, 0.0f};
    const Vec3 aim_horiz = vec3_norm({aim_local.x, aim_local.y, 0.0f}, {0.0f, 1.0f, 0.0f});
    const float u = vec3_dot(aim_horiz, spine_horiz);
    const float v = vec3_dot(aim_horiz, spine_left);
    const Quat q_flat = quat_axis_angle(axis_local, kHalfPi);
    const Vec3 chest0 = quat_rot_vec(q_flat, {0.0f, 1.0f, 0.0f});
    const float c0_e1 = vec3_dot(chest0, spine_left);
    const float c0_e2 = chest0.z;
    return wrap_pi(std::atan2(-u, v) - std::atan2(c0_e2, c0_e1));
}

struct DiveMachine {
    std::uint8_t state;             // 0=Idle, 1=Diving, 2=ProneRecover, 3=Rolling
    bool standup_phase;             // state==2 时：false=落地匍匐瞄准, true=平滑起身
    bool roll_style;
    ULONGLONG phase_start_ms;
    ULONGLONG dive_start_ms;
    ULONGLONG last_tick_ms;
    ULONGLONG cooldown_until_ms;
    float game_elapsed_ms;
    float iframe_rem_sec;
    float cur_timescale;
    float target_slomo_scale;
    bool slomo_ramping_out;
    ULONGLONG slomo_ramp_start_ms;
    float slomo_ramp_from;
    Vec3 dive_dir;
    Vec3 axis_local;
    bool wall_stopped;
    bool ceiling_hit;
    float start_clearance_m;

    void reset_immediate() noexcept {
        state = kDiveIdle;
        standup_phase = false;
        roll_style = false;
        phase_start_ms = 0;
        dive_start_ms = 0;
        game_elapsed_ms = 0.0f;
        iframe_rem_sec = 0.0f;
        cur_timescale = 1.0f;
        target_slomo_scale = 1.0f;
        slomo_ramping_out = false;
        slomo_ramp_start_ms = 0;
        slomo_ramp_from = 1.0f;
        wall_stopped = false;
        ceiling_hit = false;
        start_clearance_m = 0.96f;
    }

    bool can_start(ULONGLONG now_ms) const noexcept {
        return state == kDiveIdle && now_ms >= cooldown_until_ms;
    }

    bool start(ULONGLONG now_ms, bool is_roll, std::uint32_t slomo_mode, Vec3 dir, Vec3 local_axis, float clearance_m) noexcept {
        if (!can_start(now_ms)) return false;
        roll_style = is_roll;
        state = is_roll ? kDiveRolling : kDiveAirborne;
        standup_phase = false;
        phase_start_ms = now_ms;
        dive_start_ms = now_ms;
        last_tick_ms = now_ms;
        game_elapsed_ms = 0.0f;
        iframe_rem_sec = kDiveIframeSec;
        target_slomo_scale = dive_slomo_target_scale(slomo_mode);
        cur_timescale = target_slomo_scale;
        slomo_ramping_out = false;
        dive_dir = vec3_norm({dir.x, dir.y, 0.0f}, {0.0f, 1.0f, 0.0f});
        axis_local = local_axis;
        wall_stopped = false;
        ceiling_hit = false;
        start_clearance_m = p3_clampf(clearance_m, 0.75f, 1.15f);
        return true;
    }

    void begin_slomo_ramp_out(ULONGLONG now_ms) noexcept {
        if (cur_timescale < 0.999f && !slomo_ramping_out) {
            slomo_ramping_out = true;
            slomo_ramp_start_ms = now_ms;
            slomo_ramp_from = cur_timescale;
        }
    }

    void notify_landed(ULONGLONG now_ms) noexcept {
        if (state != kDiveAirborne) return;
        state = kDiveProneRecover;
        standup_phase = false;
        phase_start_ms = now_ms;
        begin_slomo_ramp_out(now_ms);
    }

    void trigger_standup(ULONGLONG now_ms) noexcept {
        if (state == kDiveProneRecover && !standup_phase) {
            standup_phase = true;
            phase_start_ms = now_ms;
            begin_slomo_ramp_out(now_ms);
        }
    }

    void abort(ULONGLONG now_ms) noexcept {
        reset_immediate();
        cooldown_until_ms = now_ms + kDiveCooldownMs;
    }

    void step(ULONGLONG now_ms, bool move_pressed, bool jump_pressed) noexcept {
        if (last_tick_ms == 0 || now_ms < last_tick_ms) last_tick_ms = now_ms;
        const ULONGLONG dt_ms_raw = now_ms - last_tick_ms;
        const float dt_real_s = static_cast<float>(dt_ms_raw > 250 ? 250 : dt_ms_raw) * 0.001f;
        last_tick_ms = now_ms;

        if (slomo_ramping_out) {
            const float u = static_cast<float>(now_ms - slomo_ramp_start_ms) / static_cast<float>(kDiveSlomoRampMs);
            if (u >= 1.0f) {
                cur_timescale = 1.0f;
                slomo_ramping_out = false;
            } else {
                const float s = smootherstep(u);
                cur_timescale = slomo_ramp_from + (1.0f - slomo_ramp_from) * s;
            }
        }

        if (state == kDiveIdle) {
            iframe_rem_sec = 0.0f;
            if (!slomo_ramping_out) cur_timescale = 1.0f;
            return;
        }

        if (iframe_rem_sec > 0.0f) {
            iframe_rem_sec -= dt_real_s;
            if (iframe_rem_sec < 0.0f) iframe_rem_sec = 0.0f;
        }

        game_elapsed_ms += dt_real_s * 1000.0f * p3_clampf(cur_timescale, 0.20f, 1.0f);

        if (state == kDiveRolling) {
            if (game_elapsed_ms >= static_cast<float>(kDiveRollSustainMs)) {
                begin_slomo_ramp_out(now_ms);
            }
            if (game_elapsed_ms >= static_cast<float>(kDiveRollTotalMs) || (now_ms - dive_start_ms) >= 3500) {
                reset_immediate();
                cooldown_until_ms = now_ms + kDiveCooldownMs;
            }
            return;
        }

        if (state == kDiveAirborne) {
            if (game_elapsed_ms >= static_cast<float>(kDiveLedgeMaxAirMs) || (now_ms - dive_start_ms) >= 6000) {
                notify_landed(now_ms);
            }
            return;
        }

        if (state == kDiveProneRecover) {
            const ULONGLONG elapsed_phase = now_ms - phase_start_ms;
            if (!standup_phase) {
                if ((elapsed_phase >= kDiveProneGraceMs && (move_pressed || jump_pressed)) ||
                    elapsed_phase >= kDiveProneMaxMs) {
                    trigger_standup(now_ms);
                }
            } else {
                if (elapsed_phase >= kDiveStandupMs) {
                    reset_immediate();
                    cooldown_until_ms = now_ms + kDiveCooldownMs;
                }
            }
        }
    }
};

// --- 4B. 人质肉盾状态机、伤害吸收、终结物理与双臂解析 IK ---

constexpr float kHostageGrabRangeM = 3.5f;
constexpr float kHostageHoldOffX = -0.16f;
constexpr float kHostageHoldOffY = 0.34f;
constexpr float kHostageHoldOffZ = 0.0f;
constexpr float kShieldPlayerBulletMult = 0.40f;
constexpr float kShieldAbsorbFraction = 0.65f;
constexpr float kShieldTransferFraction = 0.85f;
constexpr int kKoMinRemainingHp = 15;
constexpr int kKoMaxDamage = 55;
constexpr ULONGLONG kFinisherThrowFollowMs = 200;
constexpr ULONGLONG kFinisherKoImpactMs = 110;
constexpr ULONGLONG kFinisherKoFollowMs = 150;
constexpr ULONGLONG kFinisherExecWindupMs = 140;
constexpr ULONGLONG kFinisherExecFollowMs = 170;
constexpr ULONGLONG kHostageCooldownMs = 200;

struct ShieldTransfer {
    bool active;
    float restore_player_hp;
    int hostage_damage;
};

inline ShieldTransfer compute_shield_damage_transfer(float player_hp_drop, bool shield_enabled, bool hostage_alive) noexcept {
    if (!shield_enabled || !hostage_alive || !std::isfinite(player_hp_drop) || player_hp_drop < 1.0f) {
        return {false, 0.0f, 0};
    }
    const float restore = player_hp_drop * kShieldAbsorbFraction;
    const int hdmg = static_cast<int>(restore * kShieldTransferFraction + 0.5f);
    return {true, restore, hdmg < 1 ? 1 : hdmg};
}

inline int compute_knockout_damage(int cur_hp) noexcept {
    if (cur_hp <= kKoMinRemainingHp) return 0;
    const int head = cur_hp - kKoMinRemainingHp;
    return head < kKoMaxDamage ? head : kKoMaxDamage;
}

inline Vec3 compute_hostage_anchor(Vec3 player_pos, float heading_rad, float fwd_m, float lat_m, float z_m) noexcept {
    Vec3 right{}, fwd{}, up{};
    basis_from_heading(heading_rad, right, fwd, up);
    return {
        player_pos.x + fwd.x * fwd_m + right.x * lat_m,
        player_pos.y + fwd.y * fwd_m + right.y * lat_m,
        player_pos.z + z_m,
    };
}

inline Vec3 compute_throw_velocity(Vec3 look_dir, Vec3 player_vel) noexcept {
    const Vec3 horiz = vec3_norm({look_dir.x, look_dir.y, 0.0f}, {0.0f, 1.0f, 0.0f});
    const float pvx = std::isfinite(player_vel.x) ? player_vel.x * 0.45f : 0.0f;
    const float pvy = std::isfinite(player_vel.y) ? player_vel.y * 0.45f : 0.0f;
    return {
        p3_clampf(horiz.x * 11.5f + pvx, -45.0f, 45.0f),
        p3_clampf(horiz.y * 11.5f + pvy, -45.0f, 45.0f),
        3.4f,
    };
}

inline void compute_knockout_impulse(Vec3 fwd, Vec3 right, Vec3& slump_vel, Vec3& head_imp) noexcept {
    const Vec3 dir = vec3_norm({fwd.x * 0.55f - right.x * 0.83f, fwd.y * 0.55f - right.y * 0.83f, 0.0f}, {-0.83f, 0.55f, 0.0f});
    slump_vel = {dir.x * 2.4f, dir.y * 2.4f, -0.35f};
    head_imp = {dir.x * 6.5f, dir.y * 6.5f, -0.8f};
}

inline void compute_gun_execute_ray(Vec3 hand_pos, Vec3 head_pos, Vec3 player_fwd, Vec3& out_from, Vec3& out_to, Vec3& out_dir) noexcept {
    const Vec3 raw = vec3_sub(head_pos, hand_pos);
    const float len = vec3_len(raw);
    out_dir = (len > 0.04f) ? vec3_scale(raw, 1.0f / len) : vec3_norm(player_fwd, {0.0f, 1.0f, 0.0f});
    out_from = vec3_sub(head_pos, vec3_scale(out_dir, 0.30f));
    out_to = vec3_add(head_pos, vec3_scale(out_dir, 0.75f));
}

struct TwoBoneIkSol {
    bool valid;
    Vec3 elbow;
    Vec3 hand;
};

inline TwoBoneIkSol solve_two_bone_ik(Vec3 shoulder, Vec3 target, Vec3 pole, float len_u, float len_l) noexcept {
    if (!vec3_finite(shoulder) || !vec3_finite(target) || !vec3_finite(pole) ||
        len_u < 0.12f || len_u > 0.55f || len_l < 0.12f || len_l > 0.55f) {
        return {false, {}, {}};
    }
    const Vec3 to_t = vec3_sub(target, shoulder);
    const float raw_d = vec3_len(to_t);
    if (raw_d <= 1e-5f) return {false, {}, {}};
    const Vec3 dir = vec3_scale(to_t, 1.0f / raw_d);
    const float min_r = std::fabs(len_u - len_l) + 0.05f;
    const float max_r = (len_u + len_l) * 0.94f;
    if (max_r <= min_r) return {false, {}, {}};
    const float d = p3_clampf(raw_d, min_r, max_r);
    const float cos_a = p3_clampf((len_u * len_u + d * d - len_l * len_l) / (2.0f * len_u * d), -1.0f, 1.0f);
    const float along = len_u * cos_a;
    const float perp_sq = len_u * len_u - along * along;
    const float perp = perp_sq > 0.0f ? std::sqrt(perp_sq) : 0.0f;
    const Vec3 pv = vec3_sub(pole, shoulder);
    const Vec3 pproj = vec3_sub(pv, vec3_scale(dir, vec3_dot(pv, dir)));
    Vec3 bend = vec3_norm(pproj, {0.0f, 0.0f, 0.0f});
    if (vec3_len(bend) < 0.5f) {
        const Vec3 fb{-1.0f, 0.0f, -0.35f};
        bend = vec3_norm(vec3_sub(fb, vec3_scale(dir, vec3_dot(fb, dir))), {-1.0f, 0.0f, 0.0f});
    }
    const Vec3 elbow = vec3_add(vec3_add(shoulder, vec3_scale(dir, along)), vec3_scale(bend, perp));
    const Vec3 hand = vec3_add(shoulder, vec3_scale(dir, d));
    return {true, elbow, hand};
}

enum class HostagePhase : std::uint8_t { Idle = 0, Holding = 1, FinThrow = 2, FinKo = 3, FinExec = 4 };

struct HostageMachine {
    HostagePhase phase;
    std::uint32_t handle;
    std::uint8_t is_law;
    std::uint8_t hp_pct;
    bool was_hostile;
    bool had_ragdoll;
    bool impact_done;
    ULONGLONG grabbed_ms;
    ULONGLONG fin_start_ms;
    ULONGLONG impact_ms;
    ULONGLONG cooldown_until_ms;
    char label[28];

    bool is_active() const noexcept { return phase != HostagePhase::Idle; }
    bool is_holding() const noexcept { return phase == HostagePhase::Holding; }

    bool can_grab(ULONGLONG now_ms) const noexcept {
        return phase == HostagePhase::Idle && now_ms >= cooldown_until_ms;
    }

    bool grab(std::uint32_t h, bool law, std::uint8_t pct, bool hostile, bool orig_ragdoll, const char* lbl, ULONGLONG now_ms) noexcept {
        if (!can_grab(now_ms) || h == 0) return false;
        phase = HostagePhase::Holding;
        handle = h;
        is_law = law ? 1u : 0u;
        hp_pct = pct;
        was_hostile = hostile;
        had_ragdoll = orig_ragdoll;
        impact_done = false;
        grabbed_ms = now_ms;
        fin_start_ms = 0;
        impact_ms = 0;
        std::memset(label, 0, sizeof(label));
        if (lbl) {
            std::size_t i = 0;
            for (; i + 1 < sizeof(label) && lbl[i] != '\0'; ++i) {
                label[i] = lbl[i];
            }
            label[i] = '\0';
        }
        return true;
    }

    bool start_finisher(HostagePhase fin, ULONGLONG now_ms) noexcept {
        if (phase != HostagePhase::Holding) return false;
        if (fin != HostagePhase::FinThrow && fin != HostagePhase::FinKo && fin != HostagePhase::FinExec) return false;
        phase = fin;
        impact_done = false;
        fin_start_ms = now_ms;
        impact_ms = 0;
        return true;
    }

    void clear(ULONGLONG now_ms) noexcept {
        phase = HostagePhase::Idle;
        handle = 0;
        is_law = 0;
        hp_pct = 0;
        was_hostile = false;
        had_ragdoll = true;
        impact_done = false;
        cooldown_until_ms = now_ms + kHostageCooldownMs;
        std::memset(label, 0, sizeof(label));
    }
};

// 主控自动格挡互斥判定契约：人质持有/终结期间必须抑制自动格挡
inline bool should_suppress_auto_parry(const V5Phase3StatusOut& st) noexcept {
    return st.hostage_active != 0u;
}

// --- 4C. Prone Restored 安全起身守卫（高倍狙击镜 / 第一人称瞄准） ---

constexpr float kProneSniperFovThresholdDeg = 28.0f;
constexpr std::uint32_t kCamViewModeFirstPerson = 2u;

inline bool should_trigger_prone_safety_standup(
    bool prone_active,
    bool is_aiming,
    std::uint32_t cam_view_mode,
    float final_cam_fov_deg) noexcept {
    if (!prone_active || !is_aiming) return false;
    if (cam_view_mode == kCamViewModeFirstPerson) return true;
    if (std::isfinite(final_cam_fov_deg) && final_cam_fov_deg > 1.0f && final_cam_fov_deg < kProneSniperFovThresholdDeg) {
        return true;
    }
    return false;
}

constexpr ULONGLONG kProneDuckHoldMs = 450ull;

struct ProneHoldDetector {
    ULONGLONG duck_since_ms;
    bool wait_duck_release;

    void reset() noexcept {
        duck_since_ms = 0;
        wait_duck_release = false;
    }

    void require_release() noexcept {
        duck_since_ms = 0;
        wait_duck_release = true;
    }

    // 并行响应 Rest 钩子（手柄/经典映射）与持续按住 INPUT_DUCK（TrueKeys 拆分 DYNAMIC_REST_SCENARIO 后的主路径）
    bool step(bool rest_fired, bool duck_down, bool eligible, ULONGLONG now_ms) noexcept {
        if (!duck_down) {
            wait_duck_release = false;
            duck_since_ms = 0;
        }
        if (!eligible) {
            duck_since_ms = 0;
            return false;
        }
        if (rest_fired) {
            duck_since_ms = 0;
            wait_duck_release = duck_down;
            return true;
        }
        if (duck_down && !wait_duck_release) {
            if (duck_since_ms == 0) {
                duck_since_ms = now_ms;
            } else if ((now_ms - duck_since_ms) >= kProneDuckHoldMs) {
                duck_since_ms = 0;
                wait_duck_release = true;
                return true;
            }
        }
        return false;
    }
};

// --- 4D. TLOU2 八向定向移动状态机（纯原生句柄，零补丁） ---

struct alignas(8) MotionGraphBoolHandle {
    std::uintptr_t ped;
    std::uintptr_t entry;
    std::uint32_t param_hash;
    std::uint32_t state;

    bool is_bound_to(std::uintptr_t p, std::uint32_t h) const noexcept {
        return state == 1u && ped == p && entry != 0 && param_hash == h;
    }
};
static_assert(sizeof(MotionGraphBoolHandle) == 0x18, "MotionGraphBoolHandle must be 24 bytes");

#pragma warning(push)
#pragma warning(disable : 4324)
struct alignas(16) DesiredHeadingDesc {
    float vec[4];
    std::uint32_t pad_u32;
    float blend;
    std::uint8_t mode;
    std::uint8_t tail[7];
};
#pragma warning(pop)
static_assert(sizeof(DesiredHeadingDesc) == 0x20, "DesiredHeadingDesc must be 32 bytes");

struct DirMoveMachine {
    bool armed;
    bool engaged;
    bool prev_flag;

    bool evaluate(bool flag_on, bool toggle_pulse, bool blocked_context) noexcept {
        if (flag_on != prev_flag) {
            armed = flag_on;
            prev_flag = flag_on;
        }
        if (toggle_pulse) {
            armed = !armed;
        }
        engaged = armed && !blocked_context;
        return engaged;
    }
};

// --- 4E. Classic Euphoria Highfall 坠落监测器 ---

constexpr float kHighfallDropMeters = 3.5f;
constexpr float kHighfallSpeedMps = -9.0f;
constexpr ULONGLONG kHighfallCooldownMs = 1200;

struct HighfallTracker {
    float peak_z;
    bool falling;
    bool triggered;
    ULONGLONG last_trigger_ms;
    std::uint32_t seed_counter;

    void reset(float cur_z) noexcept {
        falling = false;
        triggered = false;
        peak_z = std::isfinite(cur_z) ? cur_z : 0.0f;
    }

    bool step(
        float pos_z,
        float vel_z,
        bool has_clearance,
        float clearance_m,
        bool alive,
        bool in_veh,
        bool in_water,
        bool ragdolling,
        bool chute_open,
        ULONGLONG now_ms,
        float& out_drop_m) noexcept {
        out_drop_m = 0.0f;
        if (!std::isfinite(pos_z) || !std::isfinite(vel_z)) return false;
        if (!alive || in_veh || in_water || chute_open) {
            reset(pos_z);
            return false;
        }
        const bool grounded = has_clearance && std::isfinite(clearance_m) && clearance_m <= 0.65f && vel_z > -2.0f;
        if (grounded) {
            reset(pos_z);
            return false;
        }
        const bool airborne = !has_clearance || !std::isfinite(clearance_m) || clearance_m >= 0.85f;
        if (airborne) {
            if (!falling) {
                falling = true;
                peak_z = pos_z;
            } else if (pos_z > peak_z) {
                peak_z = pos_z;
            }
        }
        if (ragdolling || triggered) return false;
        if (last_trigger_ms != 0 && (now_ms - last_trigger_ms) < kHighfallCooldownMs) return false;
        if (vel_z > -3.5f) return false;

        const float drop_m = (peak_z > pos_z) ? (peak_z - pos_z) : 0.0f;
        const bool speed_hit = vel_z <= kHighfallSpeedMps;
        const bool height_hit = drop_m >= kHighfallDropMeters;
        const bool high_enough = !has_clearance || !std::isfinite(clearance_m) || clearance_m >= 1.1f;
        if ((height_hit && high_enough) || speed_hit) {
            triggered = true;
            last_trigger_ms = now_ms;
            ++seed_counter;
            out_drop_m = drop_m;
            return true;
        }
        return false;
    }
};

inline Vec3 compute_tumble_angvel(Vec3 vel, float heading_rad, std::uint32_t seed) noexcept {
    constexpr float rate = 4.4f;
    constexpr float roll_mix = 0.42f;
    Vec3 dir{};
    const float hlen = std::sqrt(vel.x * vel.x + vel.y * vel.y);
    if (std::isfinite(hlen) && hlen > 0.35f) {
        dir = {vel.x / hlen, vel.y / hlen, 0.0f};
    } else {
        Vec3 r{}, f{}, u{};
        basis_from_heading(std::isfinite(heading_rad) ? heading_rad : 0.0f, r, f, u);
        dir = f;
    }
    const float sign = (seed & 1u) == 0u ? 1.0f : -1.0f;
    return {
        -dir.y * rate + dir.x * (rate * roll_mix * sign),
        dir.x * rate + dir.y * (rate * roll_mix * sign),
        rate * (roll_mix * 0.55f) * sign,
    };
}

// --- 4F. Ragdoll On Demand 四模式物理冲量解算 ---

constexpr float kMaxRagdollLinSpeed = 24.0f;
constexpr float kMaxRagdollAngSpeed = 10.0f;

struct RagdollImpulse {
    Vec3 lin_vel;
    Vec3 sustain_vel;
    Vec3 ang_vel;
    bool has_foot_kick;
    Vec3 foot_kick_force;
    Vec3 foot_kick_offset;
    std::uint8_t timer_flags;
    bool prefer_fall_over;
};

inline RagdollImpulse compute_ragdoll_impulse(
    std::uint32_t mode,
    Vec3 right,
    Vec3 forward,
    Vec3 cur_vel,
    bool is_midair,
    float stumble_sign) noexcept {
    const Vec3 fwd = vec3_norm({forward.x, forward.y, 0.0f}, {0.0f, 1.0f, 0.0f});
    const Vec3 rgt = vec3_norm({right.x, right.y, 0.0f}, {fwd.y, -fwd.x, 0.0f});
    const Vec3 vel = vec3_sanitize(cur_vel);
    const float sign = stumble_sign < 0.0f ? -1.0f : 1.0f;
    const float cur_h_spd = std::sqrt(vel.x * vel.x + vel.y * vel.y);
    const Vec3 travel = (cur_h_spd > 0.75f) ? Vec3{vel.x / cur_h_spd, vel.y / cur_h_spd, 0.0f} : fwd;

    RagdollImpulse out{};
    float sustain_scale = 0.80f;
    switch (mode) {
    case 2u: { // 海豚飞跃 Dolphin Dive
        const float base_h = is_midair ? 8.4f : 7.8f;
        const float h_spd = p3_clampf(cur_h_spd + 3.2f, base_h, 13.5f);
        const float vz = is_midair ? (p3_clampf(vel.z, -1.0f, 3.5f) > 2.6f ? p3_clampf(vel.z, -1.0f, 3.5f) : 2.6f) : 3.45f;
        out.lin_vel = {travel.x * h_spd, travel.y * h_spd, vz};
        out.ang_vel = {rgt.x * 4.6f, rgt.y * 4.6f, 0.45f * sign};
        sustain_scale = 0.92f;
        out.timer_flags = 1u;
        break;
    }
    case 3u: { // 香蕉皮滑倒 Banana Slip
        const float back_spd = is_midair ? 2.2f : 2.6f;
        const float vz = is_midair ? (p3_clampf(vel.z, -1.0f, 3.0f) > 2.3f ? p3_clampf(vel.z, -1.0f, 3.0f) : 2.3f) : 2.85f;
        out.lin_vel = {fwd.x * (-back_spd) + rgt.x * (0.75f * sign), fwd.y * (-back_spd) + rgt.y * (0.75f * sign), vz};
        out.ang_vel = {rgt.x * (-6.2f) + fwd.x * (1.8f * sign), rgt.y * (-6.2f) + fwd.y * (1.8f * sign), 1.4f * sign};
        out.has_foot_kick = true;
        out.foot_kick_force = {fwd.x * 14.0f, fwd.y * 14.0f, 3.0f};
        out.foot_kick_offset = {0.0f, 0.0f, -0.65f};
        sustain_scale = 0.85f;
        out.timer_flags = 0u;
        break;
    }
    case 4u: { // Euphoria 踉跄 Stumble
        const float h_spd = p3_clampf(cur_h_spd, 3.6f, 7.5f);
        const float vz = is_midair ? (p3_clampf(vel.z, -2.0f, 2.5f) > 0.8f ? p3_clampf(vel.z, -2.0f, 2.5f) : 0.8f) : 0.55f;
        out.lin_vel = {travel.x * h_spd + rgt.x * (1.65f * sign), travel.y * h_spd + rgt.y * (1.65f * sign), vz};
        out.ang_vel = {fwd.x * (2.2f * sign) + rgt.x * 1.1f, fwd.y * (2.2f * sign) + rgt.y * 1.1f, 1.5f * sign};
        sustain_scale = 0.72f;
        out.prefer_fall_over = true;
        break;
    }
    default: { // 1 = 经典扑街 Classic Limp Flop
        if (is_midair) {
            const float h_spd = p3_clampf(cur_h_spd, 5.1f, 11.5f);
            const float vz = p3_clampf(vel.z, -2.5f, 4.5f);
            out.lin_vel = {travel.x * h_spd, travel.y * h_spd, vz > 1.35f ? vz : 1.35f};
            out.ang_vel = {rgt.x * 3.4f, rgt.y * 3.4f, 0.6f * sign};
            sustain_scale = 0.88f;
            out.timer_flags = 1u;
        } else {
            const float h_spd = p3_clampf(cur_h_spd, 2.4f, 10.5f);
            const float vz = p3_clampf(vel.z, -2.0f, 2.0f);
            out.lin_vel = {travel.x * h_spd, travel.y * h_spd, vz > 0.35f ? vz : 0.35f};
            out.ang_vel = {rgt.x * 1.9f, rgt.y * 1.9f, 0.35f * sign};
            sustain_scale = 0.78f;
            out.timer_flags = 0u;
        }
        break;
    }
    }
    out.lin_vel = vec3_clamp_len(out.lin_vel, kMaxRagdollLinSpeed);
    out.sustain_vel = vec3_clamp_len({out.lin_vel.x * sustain_scale, out.lin_vel.y * sustain_scale, out.lin_vel.z * 0.90f}, kMaxRagdollLinSpeed);
    out.ang_vel = vec3_clamp_len(out.ang_vel, kMaxRagdollAngSpeed);
    return out;
}

// ============================================================================
// 5. 安全近距代码页、可逆补丁器与内存边界读辅助
// ============================================================================

inline bool plausible_ptr(std::uintptr_t p) noexcept {
    return p >= 0x10000ull && p < 0x00007FFFFFFF0000ull && (p & 3ull) == 0;
}

inline bool mem_readable(std::uintptr_t p, std::size_t n) noexcept {
    if (p < 0x10000ull || p > 0x00007FFFFFFF0000ull) return false;
    MEMORY_BASIC_INFORMATION mbi{};
    if (!VirtualQuery(reinterpret_cast<const void*>(p), &mbi, sizeof(mbi))) return false;
    if (mbi.State != MEM_COMMIT || (mbi.Protect & (PAGE_GUARD | PAGE_NOACCESS))) return false;
    constexpr DWORD kRd = PAGE_READONLY | PAGE_READWRITE | PAGE_WRITECOPY |
                          PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY;
    if ((mbi.Protect & kRd) == 0) return false;
    const auto end = reinterpret_cast<std::uintptr_t>(mbi.BaseAddress) + mbi.RegionSize;
    return p + n <= end;
}

inline bool mem_writable(std::uintptr_t p, std::size_t n) noexcept {
    if (p < 0x10000ull || p > 0x00007FFFFFFF0000ull) return false;
    MEMORY_BASIC_INFORMATION mbi{};
    if (!VirtualQuery(reinterpret_cast<const void*>(p), &mbi, sizeof(mbi))) return false;
    if (mbi.State != MEM_COMMIT || (mbi.Protect & (PAGE_GUARD | PAGE_NOACCESS))) return false;
    constexpr DWORD kWr = PAGE_READWRITE | PAGE_WRITECOPY | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY;
    if ((mbi.Protect & kWr) == 0) return false;
    const auto end = reinterpret_cast<std::uintptr_t>(mbi.BaseAddress) + mbi.RegionSize;
    return p + n <= end;
}

inline std::uint8_t* alloc_near_exec_p3(std::uintptr_t target, std::size_t size) noexcept {
    const std::uintptr_t low = target > 0x6E000000ull ? target - 0x6E000000ull : 0x10000ull;
    const std::uintptr_t high = target + 0x6E000000ull;
    for (std::uintptr_t a = low; a < high;) {
        MEMORY_BASIC_INFORMATION mbi{};
        if (!VirtualQuery(reinterpret_cast<const void*>(a), &mbi, sizeof(mbi))) break;
        const auto begin = reinterpret_cast<std::uintptr_t>(mbi.BaseAddress);
        const std::uintptr_t start = (begin + 0xFFFFull) & ~std::uintptr_t{0xFFFFull};
        if (mbi.State == MEM_FREE && start >= low && start + size <= begin + mbi.RegionSize) {
            void* p = VirtualAlloc(reinterpret_cast<void*>(start), size, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE);
            if (p) return static_cast<std::uint8_t*>(p);
        }
        a = begin + mbi.RegionSize;
    }
    return nullptr;
}

inline bool write_code_p3(std::uintptr_t addr, const void* patch, std::size_t n) noexcept {
    DWORD old_prot = 0, dummy = 0;
    void* dst = reinterpret_cast<void*>(addr);
    if (!VirtualProtect(dst, n, PAGE_EXECUTE_READWRITE, &old_prot)) return false;
    std::memcpy(dst, patch, n);
    VirtualProtect(dst, n, old_prot, &dummy);
    FlushInstructionCache(GetCurrentProcess(), dst, n);
    return true;
}

inline void restore_code_p3(std::uintptr_t addr, const void* ours, const void* stock, std::size_t n) noexcept {
    if (!mem_readable(addr, n)) return;
    if (std::memcmp(reinterpret_cast<const void*>(addr), ours, n) != 0) return;
    write_code_p3(addr, stock, n);
}

inline bool fits_rel32_p3(std::uintptr_t from_end, std::uintptr_t to) noexcept {
    const std::int64_t d = static_cast<std::int64_t>(to) - static_cast<std::int64_t>(from_end);
    return d >= INT32_MIN && d <= INT32_MAX;
}

inline std::int32_t calc_rel32_p3(std::uintptr_t from_end, std::uintptr_t to) noexcept {
    return static_cast<std::int32_t>(static_cast<std::int64_t>(to) - static_cast<std::int64_t>(from_end));
}

struct CallGateP3 {
    std::uintptr_t call_rva;
    std::uint64_t stock_hash16;
    std::uint8_t stock_bytes[5];
    std::uint8_t patched_bytes[5];
    std::uint8_t* stub;
    bool owned;
};

inline bool install_call_gate_p3(std::uintptr_t base, CallGateP3& gate, void* replacement) noexcept {
    if (gate.owned) return true;
    const std::uintptr_t site = base + gate.call_rva;
    if (!matches(base, gate.call_rva, 16, gate.stock_hash16)) return false;
    std::memcpy(gate.stock_bytes, reinterpret_cast<const void*>(site), 5);
    if (gate.stock_bytes[0] != 0xE8) return false;
    if (!gate.stub) {
        gate.stub = alloc_near_exec_p3(site, 32);
        if (!gate.stub) return false;
    }
    const std::uint8_t jmp_op[6]{0xFF, 0x25, 0, 0, 0, 0};
    const std::uint64_t dst = reinterpret_cast<std::uint64_t>(replacement);
    std::memcpy(gate.stub, jmp_op, 6);
    std::memcpy(gate.stub + 6, &dst, 8);
    FlushInstructionCache(GetCurrentProcess(), gate.stub, 14);

    const std::uintptr_t stub_addr = reinterpret_cast<std::uintptr_t>(gate.stub);
    if (!fits_rel32_p3(site + 5, stub_addr)) return false;
    const std::int32_t rel = calc_rel32_p3(site + 5, stub_addr);
    gate.patched_bytes[0] = 0xE8;
    std::memcpy(gate.patched_bytes + 1, &rel, 4);
    if (!write_code_p3(site, gate.patched_bytes, 5)) return false;
    gate.owned = true;
    return true;
}

inline void uninstall_call_gate_p3(std::uintptr_t base, CallGateP3& gate) noexcept {
    if (!gate.owned) return;
    restore_code_p3(base + gate.call_rva, gate.patched_bytes, gate.stock_bytes, 5);
    gate.owned = false;
}

// ============================================================================
// 6. 统一骨骼 / 布料 / 头发无锁工作线程钩子（服务飞扑射击与人质双臂 IK）
// ============================================================================

constexpr std::size_t kMaxActiveBonesP3 = 4096;
constexpr std::size_t kMaxPrimaryBonesP3 = 1024;
constexpr std::uint16_t kInvalidSlotP3 = 0xFFFFu;

inline std::uint32_t f32_to_bits(float f) noexcept {
    std::uint32_t b = 0;
    std::memcpy(&b, &f, 4);
    return b;
}

inline float bits_to_f32(std::uint32_t b) noexcept {
    float f = 0.0f;
    std::memcpy(&f, &b, 4);
    return f;
}

struct UnifiedSkelShared {
    std::atomic<std::uintptr_t> orig_skel_update{0};
    std::atomic<std::uintptr_t> orig_secmo_foreach{0};
    std::atomic<std::uintptr_t> orig_secmo_set_weight{0};
    std::atomic<std::uintptr_t> orig_hair_update_flags{0};
    std::atomic<std::uintptr_t> orig_hair_get_bounds{0};

    // 飞扑/翻滚姿态无锁状态
    std::atomic<std::uint8_t> dive_mode{0}; // 0=无, 1=翻滚, 2=飞扑/匍匐
    std::atomic<std::uintptr_t> dive_target_skel{0};
    std::atomic<std::uintptr_t> last_player_skel{0};
    std::atomic<std::uintptr_t> dive_target_ped{0};
    std::atomic<std::uint32_t> hair_reset_budget{0};

    std::atomic<std::uint32_t> axis_bits[3];
    std::atomic<std::uint32_t> roll_prog_bits{0};
    std::atomic<std::uint32_t> pose_angle_bits{0};
    std::atomic<std::uint32_t> pose_drop_bits{0};
    std::atomic<std::uint32_t> aim_local_bits[3];
    std::atomic<std::uint32_t> body_roll_bits{0};
    std::atomic<std::uint32_t> slope_pitch_bits{0};
    std::atomic<std::uint32_t> ground_w_bits{0};

    // 飞扑分层缓存（0=骨盆/下肢, 1=Spine1, 2=Spine3, 3=Spine4+双臂+头部+武器）
    std::atomic<std::uintptr_t> tier_cache_skel{0};
    std::atomic<std::uint32_t> tier_cache_active{0};
    std::atomic<std::uint16_t> pel_slot{kInvalidSlotP3};
    std::atomic<std::uint16_t> s1_slot{kInvalidSlotP3};
    std::atomic<std::uint16_t> s3_slot{kInvalidSlotP3};
    std::atomic<std::uint16_t> s4_slot{kInvalidSlotP3};
    std::atomic<std::uint8_t> tier_mask[kMaxActiveBonesP3];

    // 人质双臂 IK 无锁状态
    std::atomic<bool> ik_left_on{false};
    std::atomic<bool> ik_right_on{false};
    std::atomic<std::uintptr_t> ik_target_skel{0};
    std::atomic<std::uint32_t> ik_l_upper{UINT32_MAX};
    std::atomic<std::uint32_t> ik_l_fore{UINT32_MAX};
    std::atomic<std::uint32_t> ik_l_hand{UINT32_MAX};
    std::atomic<std::uint32_t> ik_r_upper{UINT32_MAX};
    std::atomic<std::uint32_t> ik_r_fore{UINT32_MAX};
    std::atomic<std::uint32_t> ik_r_hand{UINT32_MAX};
    std::atomic<std::uint32_t> ik_l_target_bits[3];
    std::atomic<std::uint32_t> ik_l_pole_bits[3];
    std::atomic<std::uint32_t> ik_l_blend_bits{0};
    std::atomic<std::uint32_t> ik_r_target_bits[3];
    std::atomic<std::uint32_t> ik_r_pole_bits[3];
    std::atomic<std::uint32_t> ik_r_blend_bits{0};
};

static UnifiedSkelShared g_skel{};

inline bool skel_slot_of(std::uintptr_t buf, std::size_t active, std::size_t total, std::size_t bone_idx, std::size_t& out_slot) noexcept {
    if (bone_idx >= total) return false;
    const std::uintptr_t table = buf + (2 * active + 1) * kTransformVSize;
    const std::int16_t s = *reinterpret_cast<const std::int16_t*>(table + bone_idx * 2);
    if (s < 0 || static_cast<std::size_t>(s) >= active) return false;
    out_slot = static_cast<std::size_t>(s);
    return true;
}

// 供运行时工作线程与单元测试共用：在 crSkeleton::m_Buffer 上执行双骨解析 IK 并向子骨骼传播
inline bool apply_arm_ik_buffer_p3(
    std::uintptr_t buf,
    std::size_t active,
    std::size_t total,
    const std::int16_t* parents,
    std::size_t parent_count,
    std::size_t upper_bone,
    std::size_t fore_bone,
    std::size_t hand_bone,
    Vec3 hand_target,
    Vec3 elbow_pole,
    float blend,
    bool is_right) noexcept {
    if (!buf || active == 0 || active > kMaxActiveBonesP3 || total == 0 || total > kMaxActiveBonesP3 ||
        !std::isfinite(blend) || blend <= 0.001f) {
        return false;
    }
    blend = p3_clampf(blend, 0.0f, 1.0f);
    std::size_t us = 0, fs = 0, hs = 0;
    if (!skel_slot_of(buf, active, total, upper_bone, us) ||
        !skel_slot_of(buf, active, total, fore_bone, fs) ||
        !skel_slot_of(buf, active, total, hand_bone, hs)) {
        return false;
    }
    const std::uintptr_t obj_base = buf + (active + 1) * kTransformVSize;
    TransformV u_obj = *reinterpret_cast<const TransformV*>(obj_base + us * kTransformVSize);
    const TransformV f_orig = *reinterpret_cast<const TransformV*>(obj_base + fs * kTransformVSize);
    const TransformV h_orig = *reinterpret_cast<const TransformV*>(obj_base + hs * kTransformVSize);
    const TransformV f_loc = *reinterpret_cast<const TransformV*>(buf + fs * kTransformVSize);
    const TransformV h_loc = *reinterpret_cast<const TransformV*>(buf + hs * kTransformVSize);
    if (!quat_valid(u_obj.rot) || !quat_valid(f_loc.rot) || !quat_valid(h_loc.rot)) return false;

    const Vec3 shoulder{u_obj.trans[0], u_obj.trans[1], u_obj.trans[2]};
    const Vec3 cur_elbow{f_orig.trans[0], f_orig.trans[1], f_orig.trans[2]};
    const Vec3 cur_hand{h_orig.trans[0], h_orig.trans[1], h_orig.trans[2]};
    const float len_u = vec3_len(vec3_sub(cur_elbow, shoulder));
    const float len_l = vec3_len(vec3_sub(cur_hand, cur_elbow));

    // 肩部相对解剖限位，防止手臂反折穿胸或扭曲
    Vec3 c_hand{};
    Vec3 c_pole{};
    if (is_right) {
        c_hand = {p3_clampf(hand_target.x, shoulder.x - 0.44f, shoulder.x + 0.28f),
                  p3_clampf(hand_target.y, shoulder.y + 0.10f, shoulder.y + 0.54f),
                  p3_clampf(hand_target.z, shoulder.z - 0.20f, shoulder.z + 0.28f)};
        c_pole = {p3_clampf(elbow_pole.x, shoulder.x + 0.16f, shoulder.x + 0.48f),
                  p3_clampf(elbow_pole.y, shoulder.y - 0.04f, shoulder.y + 0.36f),
                  p3_clampf(elbow_pole.z, shoulder.z - 0.28f, shoulder.z + 0.10f)};
    } else {
        c_hand = {p3_clampf(hand_target.x, shoulder.x - 0.10f, shoulder.x + 0.44f),
                  p3_clampf(hand_target.y, shoulder.y + 0.14f, shoulder.y + 0.54f),
                  p3_clampf(hand_target.z, shoulder.z - 0.24f, shoulder.z + 0.16f)};
        c_pole = {p3_clampf(elbow_pole.x, shoulder.x - 0.48f, shoulder.x - 0.16f),
                  p3_clampf(elbow_pole.y, shoulder.y - 0.04f, shoulder.y + 0.36f),
                  p3_clampf(elbow_pole.z, shoulder.z - 0.28f, shoulder.z + 0.04f)};
    }

    const TwoBoneIkSol sol = solve_two_bone_ik(shoulder, c_hand, c_pole, len_u, len_l);
    if (!sol.valid || sol.elbow.y < shoulder.y - 0.14f) return false;

    const Vec3 cur_u_dir = vec3_sub(cur_elbow, shoulder);
    const Vec3 new_u_dir = vec3_sub(sol.elbow, shoulder);
    const float u_dot = p3_clampf(vec3_dot(vec3_norm(cur_u_dir, {0.0f, 1.0f, 0.0f}), vec3_norm(new_u_dir, {0.0f, 1.0f, 0.0f})), -1.0f, 1.0f);
    const float anti_flip = u_dot < -0.35f ? p3_clampf((u_dot + 0.85f) / 0.50f, 0.0f, 1.0f) : 1.0f;
    const float eff_blend = blend * anti_flip;
    if (eff_blend <= 0.001f) return false;

    const Quat dq_u = quat_slerp(quat_id(), quat_from_to(cur_u_dir, new_u_dir), eff_blend);
    const Quat u_rot_orig{u_obj.rot[0], u_obj.rot[1], u_obj.rot[2], u_obj.rot[3]};
    const Quat u_rot_new = quat_norm(quat_mul(dq_u, u_rot_orig));
    u_obj.rot[0] = u_rot_new.x; u_obj.rot[1] = u_rot_new.y; u_obj.rot[2] = u_rot_new.z; u_obj.rot[3] = u_rot_new.w;

    TransformV f_obj = transform_compose(u_obj, f_loc);
    const TransformV h_mid = transform_compose(f_obj, h_loc);
    const Vec3 elbow_now{f_obj.trans[0], f_obj.trans[1], f_obj.trans[2]};
    const Vec3 cur_l_dir = vec3_sub({h_mid.trans[0], h_mid.trans[1], h_mid.trans[2]}, elbow_now);
    const Vec3 new_l_dir = vec3_sub(sol.hand, elbow_now);
    const Quat dq_l = quat_slerp(quat_id(), quat_from_to(cur_l_dir, new_l_dir), eff_blend);
    const Quat f_rot_orig{f_obj.rot[0], f_obj.rot[1], f_obj.rot[2], f_obj.rot[3]};
    const Quat f_rot_new = quat_norm(quat_mul(dq_l, f_rot_orig));
    f_obj.rot[0] = f_rot_new.x; f_obj.rot[1] = f_rot_new.y; f_obj.rot[2] = f_rot_new.z; f_obj.rot[3] = f_rot_new.w;

    const TransformV h_obj = transform_compose(f_obj, h_loc);
    const Vec3 final_hand{h_obj.trans[0], h_obj.trans[1], h_obj.trans[2]};
    if (!vec3_finite(elbow_now) || !vec3_finite(final_hand) || !quat_valid(h_obj.rot)) return false;
    if (std::fabs(vec3_len(vec3_sub(elbow_now, shoulder)) - len_u) > 0.03f ||
        std::fabs(vec3_len(vec3_sub(final_hand, elbow_now)) - len_l) > 0.03f) {
        return false;
    }

    *reinterpret_cast<TransformV*>(obj_base + us * kTransformVSize) = u_obj;
    *reinterpret_cast<TransformV*>(obj_base + fs * kTransformVSize) = f_obj;
    *reinterpret_cast<TransformV*>(obj_base + hs * kTransformVSize) = h_obj;

    if (parents && parent_count > 0) {
        const std::size_t cnt = parent_count < total ? (parent_count < kMaxPrimaryBonesP3 ? parent_count : kMaxPrimaryBonesP3)
                                                     : (total < kMaxPrimaryBonesP3 ? total : kMaxPrimaryBonesP3);
        std::uint64_t dirty[kMaxPrimaryBonesP3 / 64]{};
        if (upper_bone < kMaxPrimaryBonesP3) dirty[upper_bone >> 6] |= 1ull << (upper_bone & 63);
        if (fore_bone < kMaxPrimaryBonesP3) dirty[fore_bone >> 6] |= 1ull << (fore_bone & 63);
        if (hand_bone < kMaxPrimaryBonesP3) dirty[hand_bone >> 6] |= 1ull << (hand_bone & 63);
        for (std::size_t bi = 0; bi < cnt; ++bi) {
            if (bi == upper_bone || bi == fore_bone || bi == hand_bone) continue;
            const std::int16_t p = parents[bi];
            if (p >= 0 && static_cast<std::size_t>(p) < bi &&
                ((dirty[static_cast<std::size_t>(p) >> 6] & (1ull << (static_cast<std::size_t>(p) & 63))) != 0)) {
                dirty[bi >> 6] |= 1ull << (bi & 63);
                std::size_t cs = 0, ps = 0;
                if (skel_slot_of(buf, active, total, bi, cs) && skel_slot_of(buf, active, total, static_cast<std::size_t>(p), ps)) {
                    const TransformV p_obj = *reinterpret_cast<const TransformV*>(obj_base + ps * kTransformVSize);
                    const TransformV c_loc = *reinterpret_cast<const TransformV*>(buf + cs * kTransformVSize);
                    const TransformV comp = transform_compose(p_obj, c_loc);
                    if (quat_valid(comp.rot)) {
                        *reinterpret_cast<TransformV*>(obj_base + cs * kTransformVSize) = comp;
                    }
                }
            }
        }
    }
    return true;
}

// 飞扑/翻滚刚体与 4 层上半身 360° 瞄准骨骼变换
inline void apply_dive_pose_buffer_p3(std::uintptr_t skel, std::uintptr_t buf, std::size_t active, std::uint8_t mode) noexcept {
    const Vec3 axis{
        bits_to_f32(g_skel.axis_bits[0].load(std::memory_order_relaxed)),
        bits_to_f32(g_skel.axis_bits[1].load(std::memory_order_relaxed)),
        bits_to_f32(g_skel.axis_bits[2].load(std::memory_order_relaxed)),
    };
    const std::uintptr_t obj_base = buf + (active + 1) * kTransformVSize;

    if (mode == 1u) {
        // 360° 翻滚：C2 五次平滑曲线 + 抱团下压
        const float t = p3_clampf(bits_to_f32(g_skel.roll_prog_bits.load(std::memory_order_relaxed)), 0.0f, 1.0f);
        if (t <= 0.001f || t >= 0.999f) return;
        const float s = smootherstep(t);
        const float sp = std::sin(kPi * s);
        const float tuck = (sp > 0.0f ? sp * sp : 0.0f);
        const float angle = kTau * s;
        const float drop_z = -kRollTuckDropZ * tuck;
        const Quat q_roll = quat_axis_angle(axis, angle);
        const Vec3 pivot{0.0f, 0.0f, kRollPivotZ};
        const Vec3 rp = quat_rot_vec(q_roll, pivot);
        const RigidXform t0{q_roll, {pivot.x - rp.x, pivot.y - rp.y, pivot.z + drop_z - rp.z}};
        for (std::size_t slot = 0; slot < active; ++slot) {
            TransformV* xf = reinterpret_cast<TransformV*>(obj_base + slot * kTransformVSize);
            const Vec3 p{xf->trans[0], xf->trans[1], xf->trans[2]};
            if (!vec3_finite(p)) continue;
            const Vec3 np = rigid_apply(t0, p);
            xf->trans[0] = np.x; xf->trans[1] = np.y; xf->trans[2] = np.z;
            const Quat qr = quat_norm(quat_mul(t0.q, {xf->rot[0], xf->rot[1], xf->rot[2], xf->rot[3]}));
            xf->rot[0] = qr.x; xf->rot[1] = qr.y; xf->rot[2] = qr.z; xf->rot[3] = qr.w;
        }
        return;
    }

    // Max Payne 3 飞扑与落地 360° 匍匐瞄准：下肢贴地顺坡翻身，上半身 3 层脊椎平滑追随准星
    const float angle_rad = bits_to_f32(g_skel.pose_angle_bits.load(std::memory_order_relaxed));
    const float drop_z = bits_to_f32(g_skel.pose_drop_bits.load(std::memory_order_relaxed));
    if (!std::isfinite(angle_rad) || !std::isfinite(drop_z) ||
        (std::fabs(angle_rad) <= 1e-4f && std::fabs(drop_z) <= 1e-4f)) {
        return;
    }
    const float gw = p3_clampf(bits_to_f32(g_skel.ground_w_bits.load(std::memory_order_relaxed)), 0.0f, 1.0f);
    const float slope_pitch = p3_clampf(bits_to_f32(g_skel.slope_pitch_bits.load(std::memory_order_relaxed)), -0.55f, 0.55f);
    const float body_roll = bits_to_f32(g_skel.body_roll_bits.load(std::memory_order_relaxed));
    const Vec3 aim_local = vec3_norm({
        bits_to_f32(g_skel.aim_local_bits[0].load(std::memory_order_relaxed)),
        bits_to_f32(g_skel.aim_local_bits[1].load(std::memory_order_relaxed)),
        bits_to_f32(g_skel.aim_local_bits[2].load(std::memory_order_relaxed)),
    }, {0.0f, 1.0f, 0.0f});

    const float pose_w = smootherstep(p3_clampf(std::fabs(angle_rad) / 1.35f, 0.0f, 1.0f));
    const float eff_angle = angle_rad - slope_pitch * gw * pose_w;
    const Quat q_lay = quat_axis_angle(axis, eff_angle);
    const Vec3 spine_dir = quat_rot_vec(q_lay, {0.0f, 0.0f, 1.0f});
    const float eff_roll = wrap_pi(std::isfinite(body_roll) ? body_roll : 0.0f) * pose_w;
    const Quat q_body = (std::fabs(eff_roll) > 1e-4f)
        ? quat_norm(quat_mul(quat_axis_angle(spine_dir, eff_roll), q_lay))
        : q_lay;

    const bool cache_ok = (g_skel.tier_cache_skel.load(std::memory_order_acquire) == skel &&
                           g_skel.tier_cache_active.load(std::memory_order_relaxed) == static_cast<std::uint32_t>(active));
    const std::size_t pel = g_skel.pel_slot.load(std::memory_order_relaxed);
    const std::size_t s1 = g_skel.s1_slot.load(std::memory_order_relaxed);
    const std::size_t s3 = g_skel.s3_slot.load(std::memory_order_relaxed);
    const std::size_t s4 = g_skel.s4_slot.load(std::memory_order_relaxed);

    Vec3 pivot{0.0f, 0.0f, kRollPivotZ};
    if (cache_ok && pel < active) {
        const TransformV* pxf = reinterpret_cast<const TransformV*>(obj_base + pel * kTransformVSize);
        if (vec3_finite({pxf->trans[0], pxf->trans[1], pxf->trans[2]})) {
            pivot = {pxf->trans[0], pxf->trans[1], pxf->trans[2]};
        }
    }
    const float target_pel_z = pivot.z + (kRollPivotZ - pivot.z) * (gw * pose_w) + drop_z;
    const Vec3 rp = quat_rot_vec(q_body, pivot);
    const RigidXform t0{q_body, {pivot.x - rp.x, pivot.y - rp.y, target_pel_z - rp.z}};

    RigidXform xfs[4]{t0, t0, t0, t0};
    if (cache_ok && s1 < active && s3 < active && s4 < active) {
        const Vec3 cur_fwd = quat_rot_vec(q_body, {0.0f, 1.0f, 0.0f});
        const float dot = p3_clampf(vec3_dot(cur_fwd, aim_local), -1.0f, 1.0f);
        float raw_delta = std::acos(dot);
        if (raw_delta > 2.25f) raw_delta = 2.25f;
        const float aim_delta = raw_delta * pose_w;
        if (aim_delta > 1e-4f) {
            Vec3 aim_ax = vec3_cross(cur_fwd, aim_local);
            if (vec3_len(aim_ax) <= 1e-4f) aim_ax = vec3_cross(cur_fwd, {0.0f, 0.0f, 1.0f});
            aim_ax = vec3_norm(aim_ax, {1.0f, 0.0f, 0.0f});
            const TransformV* xf1 = reinterpret_cast<const TransformV*>(obj_base + s1 * kTransformVSize);
            const TransformV* xf3 = reinterpret_cast<const TransformV*>(obj_base + s3 * kTransformVSize);
            const TransformV* xf4 = reinterpret_cast<const TransformV*>(obj_base + s4 * kTransformVSize);
            const Vec3 p1 = rigid_apply(t0, {xf1->trans[0], xf1->trans[1], xf1->trans[2]});
            xfs[1] = rigid_pivot_rot(t0, quat_axis_angle(aim_ax, aim_delta * 0.25f), p1);
            const Vec3 p3 = rigid_apply(xfs[1], {xf3->trans[0], xf3->trans[1], xf3->trans[2]});
            xfs[2] = rigid_pivot_rot(xfs[1], quat_axis_angle(aim_ax, aim_delta * 0.30f), p3);
            const Vec3 p4 = rigid_apply(xfs[2], {xf4->trans[0], xf4->trans[1], xf4->trans[2]});
            xfs[3] = rigid_pivot_rot(xfs[2], quat_axis_angle(aim_ax, aim_delta * 0.45f), p4);
        }
    }

    for (std::size_t slot = 0; slot < active; ++slot) {
        TransformV* xf = reinterpret_cast<TransformV*>(obj_base + slot * kTransformVSize);
        const Vec3 p{xf->trans[0], xf->trans[1], xf->trans[2]};
        if (!vec3_finite(p)) continue;
        std::size_t tier = cache_ok ? static_cast<std::size_t>(g_skel.tier_mask[slot].load(std::memory_order_relaxed)) : 0u;
        if (tier > 3u) tier = 0u;
        const Vec3 np = rigid_apply(xfs[tier], p);
        xf->trans[0] = np.x; xf->trans[1] = np.y; xf->trans[2] = np.z;
        const Quat qr = quat_norm(quat_mul(xfs[tier].q, {xf->rot[0], xf->rot[1], xf->rot[2], xf->rot[3]}));
        xf->rot[0] = qr.x; xf->rot[1] = qr.y; xf->rot[2] = qr.z; xf->rot[3] = qr.w;
    }
}

// 统一 crSkeleton_UpdateObjects 调用点钩子（零互斥冲突服务飞扑与人质 IK）
std::uint64_t __fastcall skel_update_hook_p3(std::uintptr_t skel, std::uintptr_t a2, std::uintptr_t a3, std::uintptr_t a4) noexcept {
    const auto orig_addr = g_skel.orig_skel_update.load(std::memory_order_acquire);
    const auto orig = reinterpret_cast<std::uint64_t(__fastcall*)(std::uintptr_t, std::uintptr_t, std::uintptr_t, std::uintptr_t)>(orig_addr);
    const std::uint64_t ret = orig(skel, a2, a3, a4);
    if (!plausible_ptr(skel)) return ret;

    const std::uint8_t dmode = g_skel.dive_mode.load(std::memory_order_acquire);
    if (dmode != 0u && skel == g_skel.dive_target_skel.load(std::memory_order_relaxed)) {
        const std::uintptr_t buf = *reinterpret_cast<const std::uintptr_t*>(skel + kSkelBufferOff);
        const std::int32_t act = *reinterpret_cast<const std::int32_t*>(skel + kSkelActiveBonesOff);
        if (plausible_ptr(buf) && act > 0 && static_cast<std::size_t>(act) <= kMaxActiveBonesP3) {
            apply_dive_pose_buffer_p3(skel, buf, static_cast<std::size_t>(act), dmode);
        }
        return ret;
    }

    const bool l_on = g_skel.ik_left_on.load(std::memory_order_acquire);
    const bool r_on = g_skel.ik_right_on.load(std::memory_order_acquire);
    if ((l_on || r_on) && skel == g_skel.ik_target_skel.load(std::memory_order_relaxed)) {
        const std::uintptr_t buf = *reinterpret_cast<const std::uintptr_t*>(skel + kSkelBufferOff);
        const std::int32_t act = *reinterpret_cast<const std::int32_t*>(skel + kSkelActiveBonesOff);
        const std::uint32_t tot = *reinterpret_cast<const std::uint32_t*>(skel + kSkelTotalBonesOff);
        if (!plausible_ptr(buf) || act <= 0 || tot == 0) return ret;
        const std::int16_t* parents = nullptr;
        std::size_t pcount = 0;
        if (*reinterpret_cast<const std::int32_t*>(skel + kSkelNumSubOff) > 0) {
            const std::uintptr_t sd0 = *reinterpret_cast<const std::uintptr_t*>(skel + kSkelDataArrayOff);
            if (plausible_ptr(sd0)) {
                const std::uint16_t n = *reinterpret_cast<const std::uint16_t*>(sd0 + kSkelDataNumBonesOff);
                const std::uintptr_t p = *reinterpret_cast<const std::uintptr_t*>(sd0 + kSkelDataParentsOff);
                if (n > 0 && n <= kMaxPrimaryBonesP3 && plausible_ptr(p)) {
                    parents = reinterpret_cast<const std::int16_t*>(p);
                    pcount = n;
                }
            }
        }
        if (l_on) {
            const std::uint32_t u = g_skel.ik_l_upper.load(std::memory_order_relaxed);
            const std::uint32_t f = g_skel.ik_l_fore.load(std::memory_order_relaxed);
            const std::uint32_t h = g_skel.ik_l_hand.load(std::memory_order_relaxed);
            const float bl = bits_to_f32(g_skel.ik_l_blend_bits.load(std::memory_order_relaxed));
            if (u != UINT32_MAX && f != UINT32_MAX && h != UINT32_MAX && bl > 0.001f) {
                const Vec3 tgt{bits_to_f32(g_skel.ik_l_target_bits[0].load(std::memory_order_relaxed)),
                               bits_to_f32(g_skel.ik_l_target_bits[1].load(std::memory_order_relaxed)),
                               bits_to_f32(g_skel.ik_l_target_bits[2].load(std::memory_order_relaxed))};
                const Vec3 pole{bits_to_f32(g_skel.ik_l_pole_bits[0].load(std::memory_order_relaxed)),
                                bits_to_f32(g_skel.ik_l_pole_bits[1].load(std::memory_order_relaxed)),
                                bits_to_f32(g_skel.ik_l_pole_bits[2].load(std::memory_order_relaxed))};
                apply_arm_ik_buffer_p3(buf, static_cast<std::size_t>(act), static_cast<std::size_t>(tot), parents, pcount, u, f, h, tgt, pole, bl, false);
            }
        }
        if (r_on) {
            const std::uint32_t u = g_skel.ik_r_upper.load(std::memory_order_relaxed);
            const std::uint32_t f = g_skel.ik_r_fore.load(std::memory_order_relaxed);
            const std::uint32_t h = g_skel.ik_r_hand.load(std::memory_order_relaxed);
            const float bl = bits_to_f32(g_skel.ik_r_blend_bits.load(std::memory_order_relaxed));
            if (u != UINT32_MAX && f != UINT32_MAX && h != UINT32_MAX && bl > 0.001f) {
                const Vec3 tgt{bits_to_f32(g_skel.ik_r_target_bits[0].load(std::memory_order_relaxed)),
                               bits_to_f32(g_skel.ik_r_target_bits[1].load(std::memory_order_relaxed)),
                               bits_to_f32(g_skel.ik_r_target_bits[2].load(std::memory_order_relaxed))};
                const Vec3 pole{bits_to_f32(g_skel.ik_r_pole_bits[0].load(std::memory_order_relaxed)),
                                bits_to_f32(g_skel.ik_r_pole_bits[1].load(std::memory_order_relaxed)),
                                bits_to_f32(g_skel.ik_r_pole_bits[2].load(std::memory_order_relaxed))};
                apply_arm_ik_buffer_p3(buf, static_cast<std::size_t>(act), static_cast<std::size_t>(tot), parents, pcount, u, f, h, tgt, pole, bl, true);
            }
        }
    }
    return ret;
}

// 飞扑/翻滚期间仅对本地玩家关闭 SecMotion 布料权重，防止服装直立拉扯
void __fastcall secmo_disable_cb_p3(std::uintptr_t capture, std::uintptr_t item) noexcept {
    if (!plausible_ptr(capture) || !plausible_ptr(item)) return;
    const auto set_w_addr = g_skel.orig_secmo_set_weight.load(std::memory_order_acquire);
    if (!set_w_addr) return;
    const auto set_w = reinterpret_cast<void(__fastcall*)(std::uint32_t, std::uint32_t, float)>(set_w_addr);
    const std::uintptr_t item_data = *reinterpret_cast<const std::uintptr_t*>(item + 0x40);
    if (!plausible_ptr(item_data)) return;
    const std::int32_t count = *reinterpret_cast<const std::int32_t*>(item_data + 0x9C);
    const std::uintptr_t arr = *reinterpret_cast<const std::uintptr_t*>(item_data + 0xA0);
    if (count <= 0 || !plausible_ptr(arr)) return;
    const std::size_t n = count > 256 ? 256u : static_cast<std::size_t>(count);
    const std::uintptr_t num_h_ptr = *reinterpret_cast<const std::uintptr_t*>(capture + 0x18);
    const std::uintptr_t h_arr_ptr = *reinterpret_cast<const std::uintptr_t*>(capture + 0x20);
    const std::uintptr_t f_arr_ptr = *reinterpret_cast<const std::uintptr_t*>(capture + 0x28);
    for (std::size_t i = 0; i < n; ++i) {
        const std::uintptr_t g = arr + i * 0x1D0;
        const std::uint32_t h = *reinterpret_cast<const std::uint32_t*>(g + 0x1C);
        const std::uint8_t slot = *reinterpret_cast<const std::uint8_t*>(g + 0x20);
        set_w(h, slot, 0.0f);
        if (plausible_ptr(num_h_ptr) && plausible_ptr(h_arr_ptr) && plausible_ptr(f_arr_ptr)) {
            std::uint32_t cur_n = *reinterpret_cast<const std::uint32_t*>(num_h_ptr);
            auto* hs = reinterpret_cast<std::uint32_t*>(h_arr_ptr);
            auto* fs = reinterpret_cast<std::uint8_t*>(f_arr_ptr);
            bool found = false;
            const std::uint32_t cap = cur_n < 32u ? cur_n : 32u;
            for (std::uint32_t k = 0; k < cap; ++k) {
                if (hs[k] == h) { found = true; break; }
            }
            if (!found && cap < 32u) {
                hs[cap] = h;
                fs[cap] = 0u;
                *reinterpret_cast<std::uint32_t*>(num_h_ptr) = cap + 1u;
            }
        }
    }
}

void __fastcall secmo_foreach_hook_p3(std::uintptr_t comp_ext, std::uint8_t mask, std::uintptr_t fn_wrapper) noexcept {
    const auto orig = reinterpret_cast<void(__fastcall*)(std::uintptr_t, std::uint8_t, std::uintptr_t)>(
        g_skel.orig_secmo_foreach.load(std::memory_order_acquire));
    const std::uintptr_t tped = g_skel.dive_target_ped.load(std::memory_order_relaxed);
    if (tped != 0 && plausible_ptr(comp_ext) && *reinterpret_cast<const std::uintptr_t*>(comp_ext) == tped &&
        g_skel.dive_mode.load(std::memory_order_acquire) != 0u && plausible_ptr(fn_wrapper)) {
        const std::uintptr_t orig_cb = *reinterpret_cast<const std::uintptr_t*>(fn_wrapper + 8);
        *reinterpret_cast<std::uintptr_t*>(fn_wrapper + 8) = reinterpret_cast<std::uintptr_t>(&secmo_disable_cb_p3);
        orig(comp_ext, mask, fn_wrapper);
        *reinterpret_cast<std::uintptr_t*>(fn_wrapper + 8) = orig_cb;
        return;
    }
    orig(comp_ext, mask, fn_wrapper);
}

// 飞扑/翻滚期间仅对本地玩家暂停 GPU 发丝模拟权重，保证头发紧贴旋转头部
std::uint64_t __fastcall hair_update_flags_hook_p3(std::uintptr_t inst, std::uintptr_t flags_in, std::uintptr_t batch) noexcept {
    const auto orig = reinterpret_cast<std::uint64_t(__fastcall*)(std::uintptr_t, std::uintptr_t, std::uintptr_t)>(
        g_skel.orig_hair_update_flags.load(std::memory_order_acquire));
    if (plausible_ptr(batch) && plausible_ptr(flags_in)) {
        const std::uintptr_t bskel = *reinterpret_cast<const std::uintptr_t*>(batch + 0x220);
        if (bskel != 0 && g_skel.dive_mode.load(std::memory_order_acquire) != 0u &&
            bskel == g_skel.dive_target_skel.load(std::memory_order_relaxed)) {
            const std::uint8_t prev = *reinterpret_cast<const std::uint8_t*>(flags_in + 6);
            *reinterpret_cast<std::uint8_t*>(flags_in + 6) = 0u;
            const std::uint64_t ret = orig(inst, flags_in, batch);
            *reinterpret_cast<std::uint8_t*>(flags_in + 6) = prev;
            return ret;
        }
    }
    return orig(inst, flags_in, batch);
}

// 飞扑/翻滚与恢复瞬间强制刷新头发量化包围盒，彻底消除“漂浮假发”伪影
void __fastcall hair_get_bounds_hook_p3(std::uintptr_t inst, std::uintptr_t out_aabb, std::uintptr_t skel, std::uint32_t tier, std::uint8_t expand) noexcept {
    const auto orig = reinterpret_cast<void(__fastcall*)(std::uintptr_t, std::uintptr_t, std::uintptr_t, std::uint32_t, std::uint8_t)>(
        g_skel.orig_hair_get_bounds.load(std::memory_order_acquire));
    if (plausible_ptr(inst) && skel != 0) {
        const std::uint8_t dm = g_skel.dive_mode.load(std::memory_order_acquire);
        bool refresh = (dm != 0u && skel == g_skel.dive_target_skel.load(std::memory_order_relaxed));
        if (!refresh && dm == 0u && skel == g_skel.last_player_skel.load(std::memory_order_relaxed)) {
            std::uint32_t b = g_skel.hair_reset_budget.load(std::memory_order_relaxed);
            if (b > 0u) {
                g_skel.hair_reset_budget.compare_exchange_strong(b, b - 1u, std::memory_order_relaxed);
                refresh = true;
            }
        }
        if (refresh) {
            auto* f1 = reinterpret_cast<std::uint32_t*>(inst + 0x1F8);
            *f1 = (*f1) - 0x100u;
            const std::uintptr_t cache = *reinterpret_cast<const std::uintptr_t*>(inst + 0x158);
            if (plausible_ptr(cache)) {
                auto* f2 = reinterpret_cast<std::uint32_t*>(cache + 0x0C);
                *f2 = (*f2) - 0x100u;
            }
            orig(inst, out_aabb, skel, 0u, expand);
            return;
        }
    }
    orig(inst, out_aabb, skel, tier, expand);
}

// ============================================================================
// 7. Prone Restored 可逆补丁集群（长按蹲伏、姿态保持、武器瞄准解除、瞄准树定义）
// ============================================================================

struct ProneHoldCave {
    volatile std::uint8_t on;
    std::uint8_t pad[7];
    volatile std::uintptr_t obj;
    std::uint8_t code[0x80];
};

struct ProneRestCave {
    volatile std::uint8_t held;
    volatile std::uint8_t allow;
    std::uint8_t pad[14];
    std::uint8_t fired_code[16];
    std::uint8_t check_code[2][32];
    std::uint8_t state_code[32];
};

struct ProneTreeProbe {
    std::uintptr_t player;
    std::uint8_t pad08[0x58];
    std::uint32_t sel_index;
    std::uint32_t pad64;
    struct { std::uintptr_t selector, request; } sel[4];
    std::uintptr_t cur_selector;
    std::uintptr_t leaf;
    std::uint32_t walks;
    std::uint8_t padbc[0x24];
    std::uintptr_t definition;
    std::uint8_t pade8[8];
    std::uintptr_t definition_short;
    std::uint32_t handovers;
    std::uint32_t padfc;
    std::uintptr_t request;
    std::uint8_t pose_lock;
    std::uint8_t pad109[3];
    std::uint32_t pose_locks;
    std::uintptr_t pose_table;
    std::uint32_t tables_given;
    std::uint32_t pad11c;
    std::uintptr_t aim_pose;
    std::uint32_t poses_given;
    std::uint32_t pad12c;
    std::uintptr_t given_to;
    std::uint8_t code[0x200];
};
static_assert(offsetof(ProneTreeProbe, sel_index) == 0x60, "ProneTreeProbe sel_index offset");
static_assert(offsetof(ProneTreeProbe, cur_selector) == 0xA8, "ProneTreeProbe cur_selector offset");
static_assert(offsetof(ProneTreeProbe, definition) == 0xE0, "ProneTreeProbe definition offset");
static_assert(offsetof(ProneTreeProbe, definition_short) == 0xF0, "ProneTreeProbe definition_short offset");
static_assert(offsetof(ProneTreeProbe, request) == 0x100, "ProneTreeProbe request offset");
static_assert(offsetof(ProneTreeProbe, pose_table) == 0x110, "ProneTreeProbe pose_table offset");
static_assert(offsetof(ProneTreeProbe, aim_pose) == 0x120, "ProneTreeProbe aim_pose offset");
static_assert(offsetof(ProneTreeProbe, given_to) == 0x130, "ProneTreeProbe given_to offset");

#pragma warning(push)
#pragma warning(disable : 4324)
struct alignas(16) ScriptedAnimParams {
    std::uint64_t header;
    std::uint32_t dict;
    std::uint32_t clip;
    float start_phase;
    float rate;
    float weight;
    std::uint32_t filter;
    float blend_in;
    float blend_out;
    std::int32_t duration_ms;
    std::uint32_t pad2c;
    std::uint32_t pad30;
    std::uint32_t clear_first;
    std::uint64_t flags;
    std::uint64_t secondary;
    std::uint64_t ik;
    float field50;
    std::uint32_t pad54;
    float pos[3];
    std::uint32_t pad64;
    float rot[3];
    std::uint8_t tail[0x1C];
};
#pragma warning(pop)
static_assert(sizeof(ScriptedAnimParams) == 0x90, "ScriptedAnimParams must be 0x90 bytes");

struct ProneClip {
    std::uint32_t dict_hash;
    std::uint32_t clip_hash;
};

struct ProneJob {
    bool active;
    bool started;
    bool switched;
    ProneClip clip;
    std::uint32_t target_state;
    ULONGLONG since_ms;
};

// ============================================================================
// 8. 运行时全局状态与能力绑定（仅脚本线程读写）
// ============================================================================

struct Phase3Bind {
    std::uintptr_t base;
    bool bound;
    bool has_skel_base;
    bool has_timescale;
    bool has_posture;
    bool has_cweapon;
    bool has_ctrl_bypass;
    bool has_phys;
    bool has_dmg_mult;
    bool has_cam_view;
    bool has_dir_move;
    bool has_nm_task439;
    bool has_chute;
    bool has_prone_core;
    bool has_attach;
    bool has_events_block;
    bool has_controls_vm;
    bool has_anim_vm;
    bool has_fall_over_vm;
    bool has_tasks_vm;
    bool has_water_vm;
    bool has_health_vm;
    bool has_bullet_vm;
};

struct HesitatedRecord {
    std::uint32_t handle;
    ULONGLONG until_ms;
};

struct Phase3State {
    Phase3Bind bind;

    // 可逆调用点钩子
    CallGateP3 skel_gates[4];
    CallGateP3 secmo_gate;
    CallGateP3 hair_flags_gate;
    CallGateP3 hair_bounds_gate;

    // 1. 飞扑射击状态
    bool dive_was_on;
    DiveMachine dive;
    bool we_set_timescale;
    bool we_set_invincible;
    bool we_set_fall_mult;
    ULONGLONG last_aim_seen_ms;
    bool prev_jump_down;
    ULONGLONG last_dive_shot_ms;
    float cur_body_roll;

    // 2. 人质肉盾状态
    bool hostage_was_on;
    HostageMachine hostage;
    bool we_set_bullet_mult;
    float last_player_hp;
    bool has_last_player_hp;
    float hostage_ik_blend;
    ULONGLONG last_hostage_check_ms;
    ULONGLONG last_hesitate_scan_ms;
    std::uint8_t hesitating_count;
    HesitatedRecord hesitated[24];
    Vec3 pending_throw_vel;
    Vec3 pending_throw_imp;
    bool throw_coll_restored;

    // 3. Prone Restored 状态与可逆补丁记录
    bool prone_was_on;
    bool prone_active;
    bool prone_patches_installed;
    bool prone_refusal_patched;
    bool prone_hold_hooked;
    bool prone_rest_hooked;
    bool prone_rest_chk_hooked[2];
    bool prone_rest_prop_patched;
    bool prone_rest_spot_patched;
    bool prone_rest_state_hooked;
    bool prone_tree_hooked;
    bool prone_walk_hooked;
    bool prone_pose_hooked;
    bool prone_table_hooked;
    ProneHoldCave* prone_hold_cave;
    ProneRestCave* prone_rest_cave;
    ProneTreeProbe* prone_tree_probe;
    std::uintptr_t prone_def_long;
    std::uintptr_t prone_def_short;
    std::uintptr_t prone_rifle_table;
    std::uintptr_t prone_rifle_pose;
    bool prone_rifle_searched;
    std::uint8_t hold_jmp[8];
    std::uint8_t rest_chk_patched[2][4];
    std::uint8_t rest_state_patched[4];
    std::uint8_t sel_jmp[7];
    std::uint8_t walk_jmp[9];
    std::uint8_t pose_jmp[10];
    std::uint8_t table_jmp[11];
    ProneJob prone_job;
    bool prone_speed_capped;
    bool prev_duck_down;
    bool prev_raw_duck_down;
    int learned_crouch_vk;
    std::uint8_t key_age[256];
    bool key_age_init;
    std::uint32_t prev_stance;
    ProneHoldDetector prone_hold;

    // 4. TLOU2 八向定向移动状态
    DirMoveMachine dir_move;
    bool dir_handles_bound;

    // 5. Euphoria Highfall 状态
    bool euphoria_was_on;
    HighfallTracker highfall;
    ULONGLONG euphoria_active_until_ms;

    // 6. Ragdoll On Demand 状态
    bool ragdoll_was_on;
    ULONGLONG ragdoll_yield_until_ms;
    ULONGLONG ragdoll_sustain_until_ms;
    Vec3 ragdoll_sustain_vel;
    std::uint32_t ragdoll_sign_flip;

    // 事件序列
    std::uint8_t last_event_code;
    std::uint32_t event_seq;

    // 同帧脚本线程去重与高频内存权限缓存（消除 40~120 线程重复步进与每帧 VirtualQuery 开销）
    std::uint32_t last_game_frame;
    std::uint32_t last_tick_flags;
    std::uintptr_t cached_mot_obj;
    bool cached_mot_rw;
    std::uintptr_t cached_c37_obj;
    bool cached_c37_w;
};

constexpr bool should_skip_same_frame_p3(
    std::uint32_t cur_frame,
    std::uint32_t last_frame,
    std::uint32_t flags,
    std::uint32_t last_flags,
    std::uint32_t action_bits) noexcept {
    return action_bits == 0u && flags == last_flags && cur_frame != 0u && cur_frame == last_frame;
}

static Phase3State g_p3{};
// 固定地址持久 MotionGraph 句柄（严禁在未调用 ClearMotionGraphParam 前释放或移动地址）
static MotionGraphBoolHandle g_mg_force_strafe{0, 0, 0, 2u};
static MotionGraphBoolHandle g_mg_strafe_facing{0, 0, 0, 2u};

inline void emit_event_p3(std::uint8_t code) noexcept {
    if (code == kEvtNone) return;
    g_p3.last_event_code = code;
    ++g_p3.event_seq;
    if (g_p3.event_seq == 0u) g_p3.event_seq = 1u;
}

inline void ensure_p3_bound(std::uintptr_t base) noexcept {
    if (g_p3.bind.bound && g_p3.bind.base == base) return;
    g_p3.bind = {};
    g_p3.bind.base = base;
    g_p3.bind.bound = true;

    // 在安装任何补丁前一次性校验所有原版函数序言
    g_p3.bind.has_skel_base = supported(base, {fn_skel_update, fn_secmo_foreach, fn_secmo_set_weight, fn_hair_update_flags, fn_hair_get_bounds});
    g_p3.bind.has_timescale = supported(base, {fn_time_scale_set});
    g_p3.bind.has_posture = supported(base, {v5_world::fn_ped_motion, fn_set_posture_direct});
    g_p3.bind.has_cweapon = supported(base, {fn_cweapon_fire, v5_world::fn_ped_weapon_mgr_comp, fn_equip_slots_cweapon, fn_equip_slots_hash, fn_equip_comp});
    g_p3.bind.has_ctrl_bypass = supported(base, {fn_ctrl_get, fn_ctrl_lookup, fn_ctrl_resolve, fn_ctrl_state, fn_ctrl_val});
    g_p3.bind.has_phys = supported(base, {fn_phys_comp, fn_phys_get_vel, fn_phys_set_vel, fn_phys_set_angvel});
    g_p3.bind.has_dmg_mult = supported(base, {fn_ped_set_dmg_mult});
    g_p3.bind.has_cam_view = supported(base, {fn_cam_view_mode_dir, nat_get_final_cam_fov});
    g_p3.bind.has_dir_move = supported(base, {fn_bind_mg_param, fn_set_mg_bool, fn_clear_mg_param, fn_get_ped_flags_comp, v5_world::fn_ped_motion, fn_posture_sync_strafe, fn_desired_heading_yaw, fn_posture_set_facing});
    g_p3.bind.has_nm_task439 = supported(base, {fn_ped_intel, fn_task_pool_hook, fn_task_tree_set, fn_ped_task_tree_set, fn_task439_ctor, fn_ped_start_ragdoll_timer, fn_ped_prepare_ragdoll});
    g_p3.bind.has_chute = supported(base, {fn_chute_comp});
    g_p3.bind.has_prone_core = g_p3.bind.has_posture && supported(base, {fn_prone_req_loco, nat_force_motion_state, nat_set_max_move_ratio, nat_clr_max_move_ratio});
    g_p3.bind.has_attach = supported(base, {nat_attach_entity, nat_detach_entity, nat_set_collision});
    g_p3.bind.has_events_block = supported(base, {nat_set_block_events, nat_clear_ped_events});
    g_p3.bind.has_controls_vm = supported(base, {nat_ctrl_pressed, nat_ctrl_just_pressed, nat_disable_ctrl, nat_enable_ctrl, nat_ctrl_normal, nat_is_swimming, nat_is_falling, nat_is_ragdoll});
    g_p3.bind.has_anim_vm = supported(base, {nat_request_anim_dict, nat_has_anim_dict, nat_play_scripted_anim, nat_anim_cur_time, nat_is_playing_anim, nat_stop_anim_task, nat_stop_anim_playback});
    g_p3.bind.has_fall_over_vm = supported(base, {nat_task_fall_over});
    g_p3.bind.has_tasks_vm = supported(base, {nat_task_stand_still, nat_task_face_entity, nat_task_flee_entity, nat_activate_physics, nat_apply_force, nat_apply_damage});
    g_p3.bind.has_water_vm = supported(base, {nat_get_water_height});
    g_p3.bind.has_health_vm = supported(base, {nat_get_health, nat_get_max_health, nat_set_health});
    g_p3.bind.has_bullet_vm = supported(base, {nat_shoot_bullet_ignore});

    for (int i = 0; i < 4; ++i) {
        g_p3.skel_gates[i].call_rva = kSkelCallRvas[i];
        g_p3.skel_gates[i].stock_hash16 = kSkelCallHash16[i];
    }
    g_p3.secmo_gate.call_rva = rva_secmo_foreach_call;
    g_p3.secmo_gate.stock_hash16 = hash16_secmo_foreach_call;
    g_p3.hair_flags_gate.call_rva = rva_hair_update_flags_call;
    g_p3.hair_flags_gate.stock_hash16 = hash16_hair_update_flags_call;
    g_p3.hair_bounds_gate.call_rva = rva_hair_get_bounds_call;
    g_p3.hair_bounds_gate.stock_hash16 = hash16_hair_get_bounds_call;

    g_skel.orig_skel_update.store(base + fn_skel_update.rva, std::memory_order_release);
    g_skel.orig_secmo_foreach.store(base + fn_secmo_foreach.rva, std::memory_order_release);
    g_skel.orig_secmo_set_weight.store(base + fn_secmo_set_weight.rva, std::memory_order_release);
    g_skel.orig_hair_update_flags.store(base + fn_hair_update_flags.rva, std::memory_order_release);
    g_skel.orig_hair_get_bounds.store(base + fn_hair_get_bounds.rva, std::memory_order_release);
}

// ============================================================================
// 9. 共享引擎调用原语（物理速度、朝向、射线、骨骼、控制读取、NaturalMotion Task439）
// ============================================================================

inline void ensure_skel_hooks_p3(std::uintptr_t base, bool need_skel, bool need_cloth_hair) noexcept {
    if (!g_p3.bind.has_skel_base) return;
    if (need_skel) {
        for (int i = 0; i < 4; ++i) {
            install_call_gate_p3(base, g_p3.skel_gates[i], reinterpret_cast<void*>(&skel_update_hook_p3));
        }
    } else {
        g_skel.dive_mode.store(0u, std::memory_order_release);
        g_skel.ik_left_on.store(false, std::memory_order_release);
        g_skel.ik_right_on.store(false, std::memory_order_release);
        for (int i = 0; i < 4; ++i) {
            uninstall_call_gate_p3(base, g_p3.skel_gates[i]);
        }
    }
    if (need_cloth_hair) {
        install_call_gate_p3(base, g_p3.secmo_gate, reinterpret_cast<void*>(&secmo_foreach_hook_p3));
        install_call_gate_p3(base, g_p3.hair_flags_gate, reinterpret_cast<void*>(&hair_update_flags_hook_p3));
        install_call_gate_p3(base, g_p3.hair_bounds_gate, reinterpret_cast<void*>(&hair_get_bounds_hook_p3));
    } else {
        uninstall_call_gate_p3(base, g_p3.secmo_gate);
        uninstall_call_gate_p3(base, g_p3.hair_flags_gate);
        uninstall_call_gate_p3(base, g_p3.hair_bounds_gate);
    }
}

inline bool read_ped_basis_p3(std::uintptr_t ped, Vec3& right, Vec3& fwd, Vec3& up) noexcept {
    float r[3]{}, f[3]{}, u[3]{};
    if (!read_game_value(ped + 0x40, r) || !read_game_value(ped + 0x50, f) || !read_game_value(ped + 0x60, u)) {
        right = {1.0f, 0.0f, 0.0f}; fwd = {0.0f, 1.0f, 0.0f}; up = {0.0f, 0.0f, 1.0f};
        return false;
    }
    right = {r[0], r[1], r[2]};
    fwd = {f[0], f[1], f[2]};
    up = {u[0], u[1], u[2]};
    return true;
}

inline float read_ped_heading_rad_p3(std::uintptr_t ped) noexcept {
    Vec3 r{}, f{}, u{};
    if (!read_ped_basis_p3(ped, r, f, u)) return 0.0f;
    return std::atan2(-f.x, f.y);
}

inline void set_ped_heading_rad_p3(std::uintptr_t ped, float rad) noexcept {
    if (!plausible_ptr(ped) || !std::isfinite(rad)) return;
    std::uintptr_t vt = 0, fn_addr = 0;
    if (!read_game_value(ped, vt) || !plausible_ptr(vt)) return;
    if (!read_game_value(vt + 0x180, fn_addr) || !plausible_ptr(fn_addr)) return;
    reinterpret_cast<void(__fastcall*)(std::uintptr_t, float)>(fn_addr)(ped, wrap_pi(rad));
}

inline Vec3 read_ped_vel_p3(std::uintptr_t base, std::uint32_t ecs_id) noexcept {
    if (!g_p3.bind.has_phys || !ecs_id) return {0.0f, 0.0f, 0.0f};
    const auto get_phys = checked_function<std::uintptr_t(*)(std::uint32_t)>(base, fn_phys_comp.rva);
    const std::uintptr_t phys = get_phys(ecs_id);
    if (!plausible_ptr(phys)) return {0.0f, 0.0f, 0.0f};
    alignas(16) float v[4]{};
    checked_function<void(*)(std::uintptr_t, float*)>(base, fn_phys_get_vel.rva)(phys, v);
    return vec3_sanitize({v[0], v[1], v[2]});
}

inline bool set_ped_vel_p3(std::uintptr_t base, std::uint32_t ecs_id, Vec3 vel) noexcept {
    if (!g_p3.bind.has_phys || !ecs_id || !vec3_finite(vel)) return false;
    const auto get_phys = checked_function<std::uintptr_t(*)(std::uint32_t)>(base, fn_phys_comp.rva);
    const std::uintptr_t phys = get_phys(ecs_id);
    if (!plausible_ptr(phys)) return false;
    alignas(16) float v[4]{vel.x, vel.y, vel.z, 0.0f};
    checked_function<void(*)(std::uintptr_t, const float*)>(base, fn_phys_set_vel.rva)(phys, v);
    return true;
}

inline bool set_ped_angvel_p3(std::uintptr_t base, std::uint32_t ecs_id, Vec3 w) noexcept {
    if (!g_p3.bind.has_phys || !ecs_id || !vec3_finite(w)) return false;
    const auto get_phys = checked_function<std::uintptr_t(*)(std::uint32_t)>(base, fn_phys_comp.rva);
    const std::uintptr_t phys = get_phys(ecs_id);
    if (!plausible_ptr(phys)) return false;
    alignas(16) float v[4]{w.x, w.y, w.z, 0.0f};
    checked_function<void(*)(std::uintptr_t, const float*)>(base, fn_phys_set_angvel.rva)(phys, v);
    return true;
}

inline void apply_time_scale_p3(std::uintptr_t base, float scale) noexcept {
    if (!g_p3.bind.has_timescale) return;
    std::uint8_t blocked = 0;
    if (read_game_value(base + rva_time_warp_blocked, blocked) && blocked != 0) return;
    // 若原生 Focus 正在激活则仅在自身还原至 1.0 时避免踩踏原生槽位
    if (scale < 0.999f && guarded_ammo_vm<std::uint8_t>(base, focus_active) != 0) return;
    const float clamped = p3_clampf(scale, 0.15f, 1.0f);
    checked_function<void(*)(float)>(base, fn_time_scale_set.rva)(clamped);
    g_p3.we_set_timescale = (clamped < 0.999f);
}

inline void restore_time_scale_p3(std::uintptr_t base) noexcept {
    if (!g_p3.we_set_timescale || !g_p3.bind.has_timescale) return;
    g_p3.we_set_timescale = false;
    std::uint8_t blocked = 0;
    if (read_game_value(base + rva_time_warp_blocked, blocked) && blocked != 0) return;
    checked_function<void(*)(float)>(base, fn_time_scale_set.rva)(1.0f);
}

struct NormalRayHit {
    bool hit;
    Position pos;
    Vec3 normal;
};

inline NormalRayHit ray_probe_with_normal_p3(std::uintptr_t base, Position from, Position to, std::uint32_t hit_flags, GameRef ignore_ref) noexcept {
    NormalRayHit out{};
    if (!esp_v1::bind_state.has_raycast) return out;
    Cell f_c[2]{}, t_c[2]{};
    std::memcpy(f_c, &from, sizeof(from));
    std::memcpy(t_c, &to, sizeof(to));
    const auto test = guarded_ammo_vm<std::int32_t>(
        base, esp_v1::los_probe_sync, f_c[0], f_c[1], t_c[0], t_c[1], hit_flags, ignore_ref.a, ignore_ref.b, 0u);
    if (test == 0) return out;
    std::uint32_t hit_u32 = 0;
    alignas(16) float end_v4[4]{};
    alignas(16) float norm_v4[4]{};
    GameRef ent_ref{};
    const auto st = guarded_ammo_vm<std::int32_t>(
        base, esp_v1::shape_test_result, test,
        reinterpret_cast<Cell>(&hit_u32),
        reinterpret_cast<Cell>(end_v4),
        reinterpret_cast<Cell>(norm_v4),
        reinterpret_cast<Cell>(&ent_ref), 0u);
    if (st == 2 && hit_u32 != 0) {
        out.hit = true;
        out.pos = {end_v4[0], end_v4[1], end_v4[2]};
        out.normal = {norm_v4[0], norm_v4[1], norm_v4[2]};
    }
    return out;
}

inline bool read_water_height_p3(std::uintptr_t base, Position at, float& out_z) noexcept {
    out_z = -1000.0f;
    if (!g_p3.bind.has_water_vm) return false;
    Cell p_c[2]{};
    std::memcpy(p_c, &at, sizeof(at));
    alignas(16) float h[4]{};
    const auto ok = guarded_ammo_vm<std::uint8_t>(base, nat_get_water_height, p_c[0], p_c[1], reinterpret_cast<Cell>(h));
    if (ok != 0 && std::isfinite(h[0])) {
        out_z = h[0];
        return true;
    }
    return false;
}

inline float read_disabled_ctrl_val_p3(std::uintptr_t base, std::uint32_t ctrl_hash) noexcept {
    if (!g_p3.bind.has_ctrl_bypass) return 0.0f;
    const auto get_c = checked_function<std::uintptr_t(*)(std::int32_t)>(base, fn_ctrl_get.rva);
    const std::uintptr_t c = get_c(0);
    if (!plausible_ptr(c)) return 0.0f;
    std::uintptr_t arr = 0;
    std::uint8_t arr_flag = 0;
    if (!read_game_value(c + 0x308, arr) || !plausible_ptr(arr) || !read_game_value(c + 0x2A45, arr_flag)) return 0.0f;
    std::uint8_t slot[4]{};
    checked_function<void(*)(std::uintptr_t, std::uint8_t*, std::uint32_t)>(base, fn_ctrl_lookup.rva)(c + 0x2C0, slot, ctrl_hash);
    const std::uint32_t idx = static_cast<std::uint32_t>(slot[0]) | (static_cast<std::uint32_t>(slot[1]) << 8);
    std::uintptr_t action = 0;
    checked_function<void(*)(std::uintptr_t, std::uint8_t, std::uintptr_t*, std::uint32_t, std::uint8_t)>(
        base, fn_ctrl_resolve.rva)(arr, arr_flag, &action, idx, slot[2]);
    const std::uintptr_t st = checked_function<std::uintptr_t(*)(std::uintptr_t)>(base, fn_ctrl_state.rva)(action);
    if (!plausible_ptr(st)) return 0.0f;
    const float v = checked_function<float(*)(std::uintptr_t, std::uint32_t, std::uint32_t)>(base, fn_ctrl_val.rva)(st, 0u, 0x08u);
    return std::isfinite(v) ? p3_clampf(std::fabs(v), 0.0f, 1.0f) : 0.0f;
}

inline bool ctrl_pressed_p3(std::uintptr_t base, std::uint32_t ctrl_hash) noexcept {
    if (g_p3.bind.has_controls_vm &&
        guarded_ammo_vm<std::uint8_t>(base, nat_ctrl_pressed, 0u, static_cast<Cell>(ctrl_hash)) != 0) {
        return true;
    }
    return read_disabled_ctrl_val_p3(base, ctrl_hash) > 0.20f;
}

inline bool ctrl_just_pressed_p3(std::uintptr_t base, std::uint32_t ctrl_hash) noexcept {
    if (!g_p3.bind.has_controls_vm) return false;
    return guarded_ammo_vm<std::uint8_t>(base, nat_ctrl_just_pressed, 0u, static_cast<Cell>(ctrl_hash)) != 0;
}

inline float ctrl_normal_p3(std::uintptr_t base, std::uint32_t ctrl_hash) noexcept {
    if (!g_p3.bind.has_controls_vm) return 0.0f;
    const float v = guarded_ammo_vm<float>(base, nat_ctrl_normal, 0u, static_cast<Cell>(ctrl_hash));
    return std::isfinite(v) ? v : 0.0f;
}

inline bool is_ped_in_nm_ragdoll_p3(std::uintptr_t base, std::uint32_t ecs_id) noexcept {
    if (!g_p3.bind.has_nm_task439 || !ecs_id) return false;
    const std::uintptr_t intel = checked_function<std::uintptr_t(*)(std::uint32_t)>(base, fn_ped_intel.rva)(ecs_id);
    if (!plausible_ptr(intel)) return false;
    static constexpr std::size_t kTreeOffs[4]{0x650, 0x658, 0x660, 0x668};
    for (int ti = 0; ti < 4; ++ti) {
        std::uintptr_t tree = 0;
        if (!read_game_value(intel + kTreeOffs[ti], tree) || !plausible_ptr(tree)) continue;
        for (int slot = 0; slot < 6; ++slot) {
            std::uintptr_t task = 0;
            if (!read_game_value(tree + 0x20 + static_cast<std::size_t>(slot) * 8, task) || !plausible_ptr(task)) continue;
            std::uintptr_t cur = task;
            for (int d = 0; d < 8 && plausible_ptr(cur); ++d) {
                std::uint32_t word = 0;
                if (read_game_value(cur + 0xD0, word)) {
                    const std::uint32_t ty = word & 0x7FFu;
                    if (ty == kTaskTypeRagdoll || ty == kTaskTypeNmHighfall || ty == kTaskTypeGetUp || ty == kTaskTypeNmWrapper) {
                        return true;
                    }
                }
                std::uintptr_t next = 0;
                if (!read_game_value(cur + 0x20, next) || next == cur) break;
                cur = next;
            }
        }
    }
    return false;
}

// 零内联钩子：直接从 TASK_POOL 原子 CAS 分配并注入 CTask439NMWrapper（服务 Highfall、人质投掷/击晕、随时布娃娃）
inline bool trigger_nm_task439_p3(std::uintptr_t base, std::uint32_t ecs_id, const GameRef& ped_ref, int duration_ms, std::uint8_t timer_flags, bool highfall_mode) noexcept {
    if (!g_p3.bind.has_nm_task439 || !ecs_id) return false;
    const std::uintptr_t intel = checked_function<std::uintptr_t(*)(std::uint32_t)>(base, fn_ped_intel.rva)(ecs_id);
    if (!plausible_ptr(intel)) return false;
    std::uintptr_t tree = 0, tvt = 0, set_task = 0;
    if (!read_game_value(intel + 0x650, tree) || !plausible_ptr(tree) ||
        !read_game_value(tree, tvt) || !plausible_ptr(tvt) ||
        !read_game_value(tvt + 0x40, set_task)) return false;
    if (set_task != base + fn_task_tree_set.rva && set_task != base + fn_ped_task_tree_set.rva) return false;

    const std::uintptr_t kick_obj = intel + 0x640;
    std::uintptr_t kvt = 0, kick_fn = 0;
    if (!read_game_value(kick_obj, kvt) || !plausible_ptr(kvt) ||
        !read_game_value(kvt + 0x28, kick_fn) || !plausible_ptr(kick_fn)) return false;

    std::uintptr_t pool = 0, storage = 0, next = 0;
    std::uint32_t stride = 0, used_bits = 0;
    if (!read_game_value(base + rva_task_pool, pool) || !plausible_ptr(pool) ||
        !read_game_value(pool + 0x00, storage) || !plausible_ptr(storage) ||
        !read_game_value(pool + 0x08, stride) || stride == 0 ||
        !read_game_value(pool + 0x28, next) || !plausible_ptr(next) ||
        !read_game_value(pool + 0x30, used_bits)) return false;

    if (g_p3.bind.has_tasks_vm && !ped_ref.empty()) {
        guarded_ammo_vm(base, nat_activate_physics, ped_ref.a, ped_ref.b);
    }

    if (highfall_mode) {
        // 0x40 | 0x08 = 完整 CTaskNMHighFall (TaskT304) + ART 覆写
        checked_function<std::uintptr_t(*)(std::uint32_t, std::int32_t, std::int32_t, std::uint8_t)>(
            base, fn_ped_start_ragdoll_timer.rva)(ecs_id, 500, -1, 0x48u);
    } else {
        checked_function<std::uintptr_t(*)(std::uint32_t)>(base, fn_ped_prepare_ragdoll.rva)(ecs_id);
        checked_function<std::uintptr_t(*)(std::uint32_t, std::int32_t, std::int32_t, std::uint8_t)>(
            base, fn_ped_start_ragdoll_timer.rva)(ecs_id, p3_clampi(duration_ms, 500, 10000), -1, timer_flags);
    }

    volatile LONG64* head_ptr = reinterpret_cast<volatile LONG64*>(pool + 0x20);
    std::uint32_t idx = 0x1FFFEu;
    for (int tries = 0; tries < 32; ++tries) {
        const LONG64 h = *head_ptr;
        const std::uint32_t i = static_cast<std::uint32_t>(h);
        if (i == 0x1FFFEu) return false;
        std::uint32_t n_raw = 0;
        if (!read_game_value(next + static_cast<std::size_t>(i) * 4, n_raw)) return false;
        const std::uint32_t n = n_raw & 0x1FFFFu;
        const LONG64 next_h = static_cast<LONG64>((static_cast<std::uint64_t>(h) & 0xFFFFFFFF00000000ull) | static_cast<std::uint64_t>(n));
        if (InterlockedCompareExchange64(head_ptr, next_h, h) == h) {
            idx = i;
            break;
        }
    }
    if (idx == 0x1FFFEu) return false;
    InterlockedIncrement(reinterpret_cast<volatile LONG*>(pool + 0x10));
    InterlockedOr(reinterpret_cast<volatile LONG*>(next + static_cast<std::size_t>(idx) * 4), static_cast<LONG>(used_bits));
    const std::uintptr_t mem = storage + static_cast<std::uintptr_t>(idx) * stride;
    std::uint64_t hook_flag = 0;
    if (read_game_value(pool + 0x18, hook_flag) && hook_flag != 0) {
        checked_function<void(*)(std::uintptr_t, std::uintptr_t)>(base, fn_task_pool_hook.rva)(pool, mem);
    }
    checked_function<std::uintptr_t(*)(std::uintptr_t, std::int32_t, std::int32_t)>(base, fn_task439_ctor.rva)(mem, 3, 0);
    reinterpret_cast<void(__fastcall*)(std::uintptr_t, std::uintptr_t, std::uint32_t)>(set_task)(tree, mem, 0u);
    reinterpret_cast<void(__fastcall*)(std::uintptr_t)>(kick_fn)(kick_obj);
    return true;
}

inline bool fire_cweapon_direct_p3(std::uintptr_t base, const PlayerToken& me, Position target) noexcept {
    if (!g_p3.bind.has_cweapon || !me.player) return false;
    const std::uintptr_t wm = checked_function<std::uintptr_t(*)(std::uint32_t)>(base, v5_world::fn_ped_weapon_mgr_comp.rva)(me.handle);
    if (!plausible_ptr(wm)) return false;
    const std::uintptr_t cw = checked_function<std::uintptr_t(*)(std::uintptr_t, std::uint32_t)>(base, fn_equip_slots_cweapon.rva)(wm + 0x1410, 0u);
    if (!plausible_ptr(cw)) return false;
    std::uint32_t obj_handle = 0x1FFFFu;
    const std::uintptr_t c25 = checked_function<std::uintptr_t(*)(std::uint32_t)>(base, fn_equip_comp.rva)(me.handle);
    if (plausible_ptr(c25)) {
        std::uintptr_t rec = 0;
        if (read_game_value(c25 + 0x88, rec) && plausible_ptr(rec)) {
            read_game_value(rec + 0x18, obj_handle);
        }
    }
    alignas(16) float tgt[4]{target.x, target.y, target.z, 0.0f};
    alignas(16) std::uint8_t args[0x200]{};
    alignas(16) std::uint8_t out_buf[0x200]{};
    const auto w32 = [&](std::size_t off, std::uint32_t v) { std::memcpy(args + off, &v, 4); };
    w32(0x24, f32_to_bits(1.0f));
    w32(0x28, f32_to_bits(-1.0f));
    w32(0x30, 0xFFFFFFFFu);
    w32(0x34, 0x3C8080EEu);
    w32(0x38, 0xFFFFFFFFu);
    w32(0x3C, 0xFFFFFFFFu);
    w32(0x48, 0x42000002u);
    w32(0x4C, 1u);
    w32(0xA0, obj_handle);
    w32(0xA4, 0xFFFF0013u);
    w32(0xC4, 0xFFFFFFFFu);
    w32(0xC8, 0xFFFFFFFFu);
    w32(0xCC, 1u);
    w32(0xD0, 0xFFFFFFFFu);
    w32(0xD4, 0x003FFFFFu);
    w32(0xD8, 4u);
    w32(0xDC, 0xC2000001u);
    w32(0xE8, f32_to_bits(-1.0f));
    w32(0xEC, f32_to_bits(250.5f));
    w32(0xF0, 0xFF7FFFFFu);
    w32(0xF8, f32_to_bits(1.0f));
    w32(0xFC, f32_to_bits(-1.0f));
    const std::uint64_t ped64 = static_cast<std::uint64_t>(me.player);
    const std::uint64_t tgt64 = reinterpret_cast<std::uint64_t>(tgt);
    std::memcpy(args + 0x50, &ped64, 8);
    std::memcpy(args + 0x78, &tgt64, 8);
    const auto fire = checked_function<std::uint64_t(*)(std::uintptr_t, void*, void*, std::uint32_t)>(base, fn_cweapon_fire.rva);
    return (fire(cw, args, out_buf, 0u) & 0xFFu) != 0;
}

inline void cache_player_skeleton_tiers_p3(std::uintptr_t base, std::uintptr_t ped) noexcept {
    if (!esp_v1::bind_state.has_skeleton || !ped) return;
    const std::uintptr_t skel = checked_function<std::uintptr_t(*)(std::uintptr_t)>(base, esp_v1::ped_get_skeleton.rva)(ped);
    if (!plausible_ptr(skel)) return;
    g_skel.last_player_skel.store(skel, std::memory_order_relaxed);
    std::uintptr_t buf = 0;
    std::int32_t active_i = 0;
    std::uint32_t total = 0;
    if (!read_game_value(skel + kSkelBufferOff, buf) || !plausible_ptr(buf) ||
        !read_game_value(skel + kSkelActiveBonesOff, active_i) || active_i <= 0 ||
        static_cast<std::size_t>(active_i) > kMaxActiveBonesP3 ||
        !read_game_value(skel + kSkelTotalBonesOff, total) || total == 0) {
        return;
    }
    const std::size_t active = static_cast<std::size_t>(active_i);
    if (g_skel.tier_cache_skel.load(std::memory_order_acquire) == skel &&
        g_skel.tier_cache_active.load(std::memory_order_relaxed) == static_cast<std::uint32_t>(active)) {
        return;
    }
    const auto lookup = checked_function<bool(*)(std::uintptr_t, std::uint32_t, std::int32_t*)>(base, esp_v1::skel_bone_id_to_idx.rva);
    const auto find_bone = [&](std::uint32_t h) -> std::int32_t {
        std::int32_t idx = -1;
        return (lookup(skel, h, &idx) && idx >= 0) ? idx : -1;
    };
    const std::int32_t s1_idx = find_bone(kBoneSpine1) >= 0 ? find_bone(kBoneSpine1) : find_bone(kBoneSpine0);
    const std::int32_t s3_idx = find_bone(kBoneSpine3) >= 0 ? find_bone(kBoneSpine3) : find_bone(kBoneSpine2);
    std::int32_t s4_idx = find_bone(kBoneSpine4);
    if (s4_idx < 0) s4_idx = find_bone(kBoneSpine5);
    if (s4_idx < 0) s4_idx = s3_idx;
    if (s1_idx < 0 || s3_idx < 0 || s4_idx < 0) return;

    const std::int32_t pel_idx = find_bone(kBonePelvis);
    const std::int32_t ph_r = find_bone(kBonePhRHand);
    const std::int32_t ph_l = find_bone(kBonePhLHand);
    const std::int32_t ik_r = find_bone(kBoneIkRHand);
    const std::int32_t ik_l = find_bone(kBoneIkLHand);
    const std::int32_t ik_h = find_bone(kBoneIkHead);

    std::uintptr_t sd0 = 0;
    std::uint16_t prim_n = 0;
    std::uintptr_t prim_p = 0, sub_p = 0;
    if (!read_game_value(skel + kSkelDataArrayOff, sd0) || !plausible_ptr(sd0) ||
        !read_game_value(sd0 + kSkelDataNumBonesOff, prim_n) ||
        !read_game_value(sd0 + kSkelDataParentsOff, prim_p) || !plausible_ptr(prim_p)) {
        return;
    }
    read_game_value(skel + kSkelSubParentsOff, sub_p);

    const std::uintptr_t b2s = buf + (2 * active + 1) * kTransformVSize;
    const auto map_s = [&](std::int32_t bi) -> std::uint16_t {
        if (bi < 0 || static_cast<std::uint32_t>(bi) >= total) return kInvalidSlotP3;
        std::int16_t s = -1;
        if (!read_game_value(b2s + static_cast<std::size_t>(bi) * 2, s)) return kInvalidSlotP3;
        return (s >= 0 && static_cast<std::size_t>(s) < active) ? static_cast<std::uint16_t>(s) : kInvalidSlotP3;
    };
    const std::uint16_t s1s = map_s(s1_idx), s3s = map_s(s3_idx), s4s = map_s(s4_idx);
    if (s1s == kInvalidSlotP3 || s3s == kInvalidSlotP3 || s4s == kInvalidSlotP3) return;

    g_skel.tier_cache_skel.store(0, std::memory_order_release);
    for (std::size_t i = 0; i < active; ++i) g_skel.tier_mask[i].store(0u, std::memory_order_relaxed);

    for (std::uint32_t b = 0; b < total; ++b) {
        const std::uint16_t sl = map_s(static_cast<std::int32_t>(b));
        if (sl == kInvalidSlotP3) continue;
        std::int32_t cur = static_cast<std::int32_t>(b);
        std::uint8_t tier = 0u;
        for (int dep = 0; dep < 64 && cur >= 0 && static_cast<std::uint32_t>(cur) < total; ++dep) {
            if (cur == s4_idx || cur == ph_r || cur == ph_l || cur == ik_r || cur == ik_l || cur == ik_h) { tier = 3u; break; }
            if (cur == s3_idx) { tier = 2u; break; }
            if (cur == s1_idx) { tier = 1u; break; }
            std::int16_t p = -1;
            if (static_cast<std::uint32_t>(cur) < prim_n) {
                if (!read_game_value(prim_p + static_cast<std::size_t>(cur) * 2, p)) break;
            } else if (plausible_ptr(sub_p)) {
                if (!read_game_value(sub_p + static_cast<std::size_t>(cur - prim_n) * 2, p)) break;
            } else {
                break;
            }
            if (p == cur) break;
            cur = p;
        }
        if (tier > 0u) g_skel.tier_mask[sl].store(tier, std::memory_order_relaxed);
    }

    g_skel.pel_slot.store(map_s(pel_idx), std::memory_order_relaxed);
    g_skel.s1_slot.store(s1s, std::memory_order_relaxed);
    g_skel.s3_slot.store(s3s, std::memory_order_relaxed);
    g_skel.s4_slot.store(s4s, std::memory_order_relaxed);
    g_skel.tier_cache_active.store(static_cast<std::uint32_t>(active), std::memory_order_relaxed);
    g_skel.tier_cache_skel.store(skel, std::memory_order_release);

    // 同步缓存人质双臂骨骼索引
    const std::int32_t lu = find_bone(kBoneLUpperArm), lf = find_bone(kBoneLForearm), lh = find_bone(kBoneLHand);
    if (lu >= 0 && lf >= 0 && lh >= 0) {
        g_skel.ik_l_upper.store(static_cast<std::uint32_t>(lu), std::memory_order_relaxed);
        g_skel.ik_l_fore.store(static_cast<std::uint32_t>(lf), std::memory_order_relaxed);
        g_skel.ik_l_hand.store(static_cast<std::uint32_t>(lh), std::memory_order_relaxed);
    }
    const std::int32_t ru = find_bone(kBoneRUpperArm), rf = find_bone(kBoneRForearm), rh = find_bone(kBoneRHand);
    if (ru >= 0 && rf >= 0 && rh >= 0) {
        g_skel.ik_r_upper.store(static_cast<std::uint32_t>(ru), std::memory_order_relaxed);
        g_skel.ik_r_fore.store(static_cast<std::uint32_t>(rf), std::memory_order_relaxed);
        g_skel.ik_r_hand.store(static_cast<std::uint32_t>(rh), std::memory_order_relaxed);
    }
}

// ============================================================================
// 10. 六大子系统帧步进实现
// ============================================================================

// --- 10.1 Max Payne 3 飞扑射击 & 360° 战术翻滚 ---

inline void restore_dive_overrides_p3(std::uintptr_t base, const PlayerToken& me, const GameRef& me_ref) noexcept {
    g_skel.dive_mode.store(0u, std::memory_order_release);
    g_skel.dive_target_skel.store(0, std::memory_order_relaxed);
    g_skel.dive_target_ped.store(0, std::memory_order_relaxed);
    g_skel.hair_reset_budget.store(32u, std::memory_order_relaxed);
    restore_time_scale_p3(base);
    if (g_p3.we_set_invincible && !me_ref.empty()) {
        g_p3.we_set_invincible = false;
        guarded_ammo_vm(base, set_invincible, me_ref.a, me_ref.b, 0u);
    }
    if (g_p3.we_set_fall_mult && g_p3.bind.has_dmg_mult && me.player) {
        g_p3.we_set_fall_mult = false;
        checked_function<void(*)(std::uintptr_t, std::int32_t, float)>(base, fn_ped_set_dmg_mult.rva)(me.player, kDamageTypeFall, 1.0f);
    }
    if (g_p3.bind.has_posture && me.handle) {
        const std::uintptr_t posture = checked_function<std::uintptr_t(*)(std::uint32_t)>(base, v5_world::fn_ped_motion.rva)(me.handle);
        if (plausible_ptr(posture)) {
            checked_function<void(*)(std::uintptr_t, std::uint32_t, std::uint8_t, std::int32_t)>(base, fn_set_posture_direct.rva)(posture, 0u, 0u, 0);
        }
    }
}

inline void step_dive_shoot_p3(
    std::uintptr_t base,
    const PlayerToken& me,
    const GameRef& me_ref,
    Position here,
    bool enabled,
    bool roll_style,
    std::uint32_t slomo_mode,
    bool trigger_pulse,
    bool is_in_veh,
    bool swimming,
    bool falling_fast,
    ULONGLONG now_ms) noexcept {
    if (!enabled) {
        if (g_p3.dive_was_on || g_p3.dive.state != kDiveIdle || g_p3.we_set_timescale) {
            g_p3.dive_was_on = false;
            g_p3.dive.reset_immediate();
            restore_dive_overrides_p3(base, me, me_ref);
        }
        return;
    }
    g_p3.dive_was_on = true;
    cache_player_skeleton_tiers_p3(base, me.player);

    // 读取相机朝向与瞄准/跳跃/开火输入
    Position cam_pos = here;
    cam_pos.z += 0.65f;
    Position cam_rot{};
    if (esp_v1::bind_state.has_final_cam) {
        cam_pos = guarded_ammo_vm<noclip_detail::Vector>(base, esp_v1::final_cam_coord).value;
        cam_rot = guarded_ammo_vm<noclip_detail::Vector>(base, esp_v1::final_cam_rot, 2u).value;
    }
    float cfx = 0.0f, cfy = 1.0f, cfz = 0.0f;
    esp_v1::camera_forward_from_rad(cam_rot.x, cam_rot.z, cfx, cfy, cfz);

    const bool aim_now = esp_v1::detect_player_aiming_firearm(base, me.player, me_ref) ||
                         ctrl_pressed_p3(base, kInputAim) || ctrl_pressed_p3(base, kInputFrontendLt);
    if (aim_now) g_p3.last_aim_seen_ms = now_ms;
    const bool aim_recent = aim_now || (g_p3.last_aim_seen_ms != 0 && (now_ms - g_p3.last_aim_seen_ms) <= 300);
    const bool jump_now = ctrl_pressed_p3(base, kInputJump) || ctrl_just_pressed_p3(base, kInputJump);
    const bool jump_edge = jump_now && !g_p3.prev_jump_down;
    g_p3.prev_jump_down = jump_now;

    // 持有肉盾期间屏蔽被动瞄准+跳误触发
    const bool want_start = (trigger_pulse || (aim_recent && jump_edge && !g_p3.hostage.is_active())) &&
                            !is_in_veh && !swimming && !falling_fast && !g_p3.hostage.is_active();
    if (want_start && g_p3.dive.can_start(now_ms)) {
        // 若处于 Prone Restored，先退出原生匍匐
        if (g_p3.prone_active) {
            g_p3.prone_active = false;
            if (g_p3.prone_hold_cave) g_p3.prone_hold_cave->on = 0;
        }
        const float lr = ctrl_normal_p3(base, kInputMoveLr);
        const float ud = ctrl_normal_p3(base, kInputMoveUd);
        bool is_back = false;
        const Vec3 dir = compute_dive_dir_from_input(cam_rot.z, lr, ud, is_back);
        set_ped_heading_rad_p3(me.player, cam_rot.z);
        Vec3 pr{}, pf{}, pu{};
        basis_from_heading(cam_rot.z, pr, pf, pu);
        const Vec3 local_axis = compute_local_axis_for_dir(dir, pr, pf);
        const NormalRayHit ghit = ray_probe_with_normal_p3(base, {here.x, here.y, here.z + 0.15f}, {here.x, here.y, here.z - 2.5f}, 15u, me_ref);
        const float clearance = ghit.hit ? (here.z - ghit.pos.z) : 0.96f;
        if (g_p3.dive.start(now_ms, roll_style, slomo_mode, dir, local_axis, clearance)) {
            g_p3.cur_body_roll = 0.0f;
            const std::uintptr_t skel = g_skel.last_player_skel.load(std::memory_order_relaxed);
            g_skel.axis_bits[0].store(f32_to_bits(local_axis.x), std::memory_order_relaxed);
            g_skel.axis_bits[1].store(f32_to_bits(local_axis.y), std::memory_order_relaxed);
            g_skel.axis_bits[2].store(f32_to_bits(local_axis.z), std::memory_order_relaxed);
            g_skel.dive_target_skel.store(skel, std::memory_order_relaxed);
            g_skel.dive_target_ped.store(me.player, std::memory_order_relaxed);
            g_skel.dive_mode.store(roll_style ? 1u : 2u, std::memory_order_release);
            // 落地防摔伤 + 0.35s 闪避无敌帧
            if (g_p3.bind.has_dmg_mult) {
                checked_function<void(*)(std::uintptr_t, std::int32_t, float)>(base, fn_ped_set_dmg_mult.rva)(me.player, kDamageTypeFall, 0.0f);
                g_p3.we_set_fall_mult = true;
            }
            if (!me_ref.empty()) {
                guarded_ammo_vm(base, set_invincible, me_ref.a, me_ref.b, 1u);
                g_p3.we_set_invincible = true;
            }
            if (roll_style && g_p3.bind.has_posture) {
                const std::uintptr_t posture = checked_function<std::uintptr_t(*)(std::uint32_t)>(base, v5_world::fn_ped_motion.rva)(me.handle);
                if (plausible_ptr(posture)) {
                    checked_function<void(*)(std::uintptr_t, std::uint32_t, std::uint8_t, std::int32_t)>(base, fn_set_posture_direct.rva)(posture, 1u, 0u, 0);
                }
            }
            if (g_p3.dive.cur_timescale < 0.999f) {
                apply_time_scale_p3(base, g_p3.dive.cur_timescale);
            }
        }
    }

    if (g_p3.dive.state == kDiveIdle) {
        if (g_p3.we_set_timescale) {
            g_p3.dive.step(now_ms, false, false);
            if (g_p3.dive.cur_timescale >= 0.999f) restore_time_scale_p3(base);
            else apply_time_scale_p3(base, g_p3.dive.cur_timescale);
        }
        return;
    }

    // 中断保护：上车/入水/死亡立即安全还原
    if (is_in_veh || swimming || guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, me_ref.a, me_ref.b, 1u) != 0) {
        g_p3.dive.abort(now_ms);
        restore_dive_overrides_p3(base, me, me_ref);
        return;
    }

    const float lr = ctrl_normal_p3(base, kInputMoveLr);
    const float ud = ctrl_normal_p3(base, kInputMoveUd);
    const bool move_held = (lr * lr + ud * ud) > 0.08f;
    const std::uint8_t prev_state = g_p3.dive.state;
    g_p3.dive.step(now_ms, move_held, jump_edge);

    // 同步无敌帧退出
    if (g_p3.dive.iframe_rem_sec <= 0.0f && g_p3.we_set_invincible && !me_ref.empty()) {
        g_p3.we_set_invincible = false;
        guarded_ammo_vm(base, set_invincible, me_ref.a, me_ref.b, 0u);
    }

    // 同步子弹时间缩放（不覆盖原生 Focus 槽位）
    if (g_p3.dive.cur_timescale < 0.999f) {
        apply_time_scale_p3(base, g_p3.dive.cur_timescale);
    } else if (g_p3.we_set_timescale) {
        restore_time_scale_p3(base);
    }

    if (g_p3.dive.state == kDiveIdle) {
        restore_dive_overrides_p3(base, me, me_ref);
        return;
    }

    // 物理移动、墙体防穿模与地形贴合
    const Vec3 cur_vel = read_ped_vel_p3(base, me.handle);
    if (g_p3.dive.state == kDiveRolling) {
        const float prog = p3_clampf(g_p3.dive.game_elapsed_ms / static_cast<float>(kDiveRollSustainMs), 0.0f, 1.0f);
        g_skel.roll_prog_bits.store(f32_to_bits(prog), std::memory_order_relaxed);
        if (!g_p3.dive.wall_stopped && prog < 1.0f) {
            const float probe = 0.85f;
            const Position to{here.x + g_p3.dive.dive_dir.x * probe, here.y + g_p3.dive.dive_dir.y * probe, here.z};
            const NormalRayHit wh = ray_probe_with_normal_p3(base, here, to, 15u, me_ref);
            if (wh.hit && wh.normal.z < 0.65f) {
                const float d = std::hypot(wh.pos.x - here.x, wh.pos.y - here.y);
                if (d <= kRollCapsuleClearanceM + 0.12f) g_p3.dive.wall_stopped = true;
            }
        }
        const float spd = (!g_p3.dive.wall_stopped && prog < 1.0f) ? (kRollTravelNormalM / 0.44f) * (1.0f - 0.3f * prog) : 0.0f;
        set_ped_vel_p3(base, me.handle, {g_p3.dive.dive_dir.x * spd, g_p3.dive.dive_dir.y * spd, cur_vel.z < 0.0f ? cur_vel.z : 0.0f});
        return;
    }

    // 飞扑空中或落地匍匐：360° 瞄准 + 上半身骨骼同步 + 射击
    Vec3 pr{}, pf{}, pu{};
    read_ped_basis_p3(me.player, pr, pf, pu);
    const Vec3 aim_local = vec3_norm({
        cfx * pr.x + cfy * pr.y + cfz * pr.z,
        cfx * pf.x + cfy * pf.y + cfz * pf.z,
        cfx * pu.x + cfy * pu.y + cfz * pu.z,
    }, {0.0f, 1.0f, 0.0f});
    const float tgt_roll = compute_target_body_roll(g_p3.dive.axis_local, aim_local);
    g_p3.cur_body_roll = wrap_pi(g_p3.cur_body_roll + wrap_pi(tgt_roll - g_p3.cur_body_roll) * 0.22f);
    g_skel.aim_local_bits[0].store(f32_to_bits(aim_local.x), std::memory_order_relaxed);
    g_skel.aim_local_bits[1].store(f32_to_bits(aim_local.y), std::memory_order_relaxed);
    g_skel.aim_local_bits[2].store(f32_to_bits(aim_local.z), std::memory_order_relaxed);
    g_skel.body_roll_bits.store(f32_to_bits(g_p3.cur_body_roll), std::memory_order_relaxed);

    if (g_p3.dive.state == kDiveAirborne) {
        const float u = p3_clampf(static_cast<float>(now_ms - g_p3.dive.dive_start_ms) / 220.0f, 0.0f, 1.0f);
        g_skel.pose_angle_bits.store(f32_to_bits(1.40f * smootherstep(u)), std::memory_order_relaxed);
        g_skel.pose_drop_bits.store(f32_to_bits(-0.34f * smootherstep(u)), std::memory_order_relaxed);
        g_skel.ground_w_bits.store(f32_to_bits(0.0f), std::memory_order_relaxed);

        const DiveArcSample arc = eval_shootdodge_arc(g_p3.dive.game_elapsed_ms, kDiveTravelNormalM, kDivePeakNormalM, static_cast<float>(kDiveAirNormalMs));
        if (!g_p3.dive.wall_stopped && arc.horiz_speed > 0.25f) {
            const float probe = p3_clampf(arc.horiz_speed * 0.045f, 0.45f, 0.90f) + kRollCapsuleClearanceM;
            const Position to{here.x + g_p3.dive.dive_dir.x * probe, here.y + g_p3.dive.dive_dir.y * probe, here.z};
            const NormalRayHit wh = ray_probe_with_normal_p3(base, here, to, 15u, me_ref);
            if (wh.hit && wh.normal.z < 0.65f && std::hypot(wh.pos.x - here.x, wh.pos.y - here.y) <= kRollCapsuleClearanceM + 0.14f) {
                g_p3.dive.wall_stopped = true;
            }
        }
        if (!g_p3.dive.ceiling_hit && arc.vel_z > 0.15f) {
            const NormalRayHit ch = ray_probe_with_normal_p3(base, {here.x, here.y, here.z + 0.10f}, {here.x, here.y, here.z + 0.95f}, 15u, me_ref);
            if (ch.hit && (ch.pos.z - here.z) <= 0.65f) g_p3.dive.ceiling_hit = true;
        }
        const NormalRayHit gh = ray_probe_with_normal_p3(base, {here.x, here.y, here.z + 0.15f}, {here.x, here.y, here.z - 3.5f}, 15u, me_ref);
        if (gh.hit && g_p3.dive.game_elapsed_ms >= 120.0f && (arc.vel_z <= 0.15f || cur_vel.z <= 0.15f) &&
            (here.z - (gh.pos.z + g_p3.dive.start_clearance_m)) <= 0.08f) {
            g_p3.dive.notify_landed(now_ms);
            set_ped_vel_p3(base, me.handle, {0.0f, 0.0f, 0.0f});
        } else {
            const float ih = g_p3.dive.wall_stopped ? 0.0f : arc.horiz_speed;
            const float iz = (g_p3.dive.ceiling_hit && arc.vel_z > 0.0f) ? 0.0f : arc.vel_z;
            set_ped_vel_p3(base, me.handle, {g_p3.dive.dive_dir.x * ih, g_p3.dive.dive_dir.y * ih, iz});
        }
    } else if (g_p3.dive.state == kDiveProneRecover) {
        if (!g_p3.dive.standup_phase) {
            const float u = p3_clampf(static_cast<float>(now_ms - g_p3.dive.phase_start_ms) / 220.0f, 0.0f, 1.0f);
            const float s = smootherstep(u);
            const NormalRayHit gh = ray_probe_with_normal_p3(base, {here.x, here.y, here.z + 0.2f}, {here.x, here.y, here.z - 2.5f}, 15u, me_ref);
            float tgt_drop = -0.87f;
            float slope_p = 0.0f;
            if (gh.hit) {
                tgt_drop = p3_clampf(-(here.z - gh.pos.z - 0.145f), -1.25f, -0.45f);
                const float dot_slope = p3_clampf(gh.normal.x * g_p3.dive.dive_dir.x + gh.normal.y * g_p3.dive.dive_dir.y, -0.55f, 0.55f);
                slope_p = std::asin(dot_slope);
            }
            g_skel.pose_angle_bits.store(f32_to_bits(1.40f + (kHalfPi - 1.40f) * s), std::memory_order_relaxed);
            g_skel.pose_drop_bits.store(f32_to_bits(-0.34f + (tgt_drop + 0.34f) * s), std::memory_order_relaxed);
            g_skel.ground_w_bits.store(f32_to_bits(s), std::memory_order_relaxed);
            g_skel.slope_pitch_bits.store(f32_to_bits(slope_p), std::memory_order_relaxed);
            set_ped_vel_p3(base, me.handle, {0.0f, 0.0f, cur_vel.z < 0.0f ? cur_vel.z : 0.0f});
        } else {
            const float u = p3_clampf(static_cast<float>(now_ms - g_p3.dive.phase_start_ms) / static_cast<float>(kDiveStandupMs), 0.0f, 1.0f);
            const float inv = 1.0f - smootherstep(u);
            g_skel.pose_angle_bits.store(f32_to_bits(kHalfPi * inv), std::memory_order_relaxed);
            g_skel.pose_drop_bits.store(f32_to_bits(-0.87f * inv), std::memory_order_relaxed);
            g_skel.ground_w_bits.store(f32_to_bits(inv), std::memory_order_relaxed);
            set_ped_heading_rad_p3(me.player, smooth_heading_toward(read_ped_heading_rad_p3(me.player), cam_rot.z, 0.28f));
            set_ped_vel_p3(base, me.handle, {0.0f, 0.0f, cur_vel.z < 0.0f ? cur_vel.z : 0.0f});
        }
    }

    // 空中与落地匍匐期间 360° 直接通过 CWeapon 开火（实弹、弹壳、音效、命中归因）
    const bool fire_now = ctrl_pressed_p3(base, kInputAttack) || ctrl_pressed_p3(base, kInputFrontendRt) ||
                          ctrl_pressed_p3(base, kInputCursorAccept) || (GetAsyncKeyState(VK_LBUTTON) & 0x8000) != 0;
    if (fire_now && (now_ms - g_p3.last_dive_shot_ms) >= 120 && !(g_p3.dive.state == kDiveProneRecover && g_p3.dive.standup_phase)) {
        const Position far_pt{cam_pos.x + cfx * 120.0f, cam_pos.y + cfy * 120.0f, cam_pos.z + cfz * 120.0f};
        const auto hit = esp_v1::run_los_probe(base, cam_pos, far_pt, 31u, me_ref);
        const Position aim_pt = hit.hit ? hit.pos : far_pt;
        if (fire_cweapon_direct_p3(base, me, aim_pt)) {
            g_p3.last_dive_shot_ms = now_ms;
        }
    }
    (void)prev_state;
}

// --- 10.2 人质肉盾系统（抓捕、子弹吸收、敌人迟疑、四终结动作、双臂 IK） ---

inline void clear_hostage_ik_p3(bool clear_right) noexcept {
    g_skel.ik_left_on.store(false, std::memory_order_release);
    g_skel.ik_l_blend_bits.store(0u, std::memory_order_relaxed);
    if (clear_right) {
        g_skel.ik_right_on.store(false, std::memory_order_release);
        g_skel.ik_r_blend_bits.store(0u, std::memory_order_relaxed);
        g_skel.ik_target_skel.store(0, std::memory_order_relaxed);
    }
}

inline void update_hostage_left_ik_p3(std::uintptr_t base, std::uintptr_t me_ped, Position me_pos, std::uintptr_t h_ped, Position h_pos, float dt_s, float elapsed_s) noexcept {
    const std::uintptr_t skel = g_skel.last_player_skel.load(std::memory_order_relaxed);
    if (!plausible_ptr(skel)) {
        clear_hostage_ik_p3(false);
        return;
    }
    Vec3 pr{}, pf{}, pu{};
    read_ped_basis_p3(me_ped, pr, pf, pu);
    Position neck_w{};
    bool has_neck = esp_v1::read_ped_bone_world(base, h_ped, h_pos, kBoneNeck0, neck_w);
    if (!has_neck && esp_v1::read_ped_bone_world(base, h_ped, h_pos, kBoneHead, neck_w)) {
        neck_w.z -= 0.14f;
        has_neck = true;
    }
    Vec3 neck_obj{kHostageHoldOffX, kHostageHoldOffY, 0.44f};
    if (has_neck) {
        const Vec3 d{neck_w.x - me_pos.x, neck_w.y - me_pos.y, neck_w.z - me_pos.z};
        const Vec3 cand{vec3_dot(d, pr), vec3_dot(d, pf), vec3_dot(d, pu)};
        if (cand.x >= -0.58f && cand.x <= 0.28f && cand.y >= 0.12f && cand.y <= 0.72f && cand.z >= 0.12f && cand.z <= 0.78f) {
            neck_obj = cand;
        }
    }
    const Vec3 hand_tgt{p3_clampf(neck_obj.x + 0.12f, -0.22f, 0.30f), p3_clampf(neck_obj.y + 0.08f, 0.24f, 0.54f), p3_clampf(neck_obj.z - 0.04f, 0.22f, 0.58f)};
    const Vec3 elbow_pole{p3_clampf(neck_obj.x - 0.32f, -0.60f, -0.22f), p3_clampf(neck_obj.y - 0.02f, 0.14f, 0.46f), p3_clampf(neck_obj.z - 0.14f, 0.08f, 0.46f)};
    const float raw_t = p3_clampf(elapsed_s / 0.22f, 0.0f, 1.0f);
    const float tgt_b = raw_t * raw_t * (3.0f - 2.0f * raw_t);
    const float dist_m = std::sqrt((h_pos.x - me_pos.x) * (h_pos.x - me_pos.x) + (h_pos.y - me_pos.y) * (h_pos.y - me_pos.y));
    const float goal = (dist_m <= 0.85f && pu.z >= 0.88f) ? tgt_b : 0.0f;
    g_p3.hostage_ik_blend = (goal > g_p3.hostage_ik_blend)
        ? (g_p3.hostage_ik_blend + dt_s * 5.5f < goal ? g_p3.hostage_ik_blend + dt_s * 5.5f : goal)
        : (g_p3.hostage_ik_blend - dt_s * 10.0f > goal ? g_p3.hostage_ik_blend - dt_s * 10.0f : goal);

    g_skel.ik_target_skel.store(skel, std::memory_order_relaxed);
    g_skel.ik_l_target_bits[0].store(f32_to_bits(hand_tgt.x), std::memory_order_relaxed);
    g_skel.ik_l_target_bits[1].store(f32_to_bits(hand_tgt.y), std::memory_order_relaxed);
    g_skel.ik_l_target_bits[2].store(f32_to_bits(hand_tgt.z), std::memory_order_relaxed);
    g_skel.ik_l_pole_bits[0].store(f32_to_bits(elbow_pole.x), std::memory_order_relaxed);
    g_skel.ik_l_pole_bits[1].store(f32_to_bits(elbow_pole.y), std::memory_order_relaxed);
    g_skel.ik_l_pole_bits[2].store(f32_to_bits(elbow_pole.z), std::memory_order_relaxed);
    g_skel.ik_l_blend_bits.store(f32_to_bits(g_p3.hostage_ik_blend), std::memory_order_relaxed);
    g_skel.ik_left_on.store(g_p3.hostage_ik_blend > 0.001f, std::memory_order_release);
}

inline void set_hostage_right_ik_p3(Vec3 hand_tgt, Vec3 pole, float blend) noexcept {
    const std::uintptr_t skel = g_skel.last_player_skel.load(std::memory_order_relaxed);
    if (!plausible_ptr(skel)) return;
    g_skel.ik_target_skel.store(skel, std::memory_order_relaxed);
    g_skel.ik_r_target_bits[0].store(f32_to_bits(hand_tgt.x), std::memory_order_relaxed);
    g_skel.ik_r_target_bits[1].store(f32_to_bits(hand_tgt.y), std::memory_order_relaxed);
    g_skel.ik_r_target_bits[2].store(f32_to_bits(hand_tgt.z), std::memory_order_relaxed);
    g_skel.ik_r_pole_bits[0].store(f32_to_bits(pole.x), std::memory_order_relaxed);
    g_skel.ik_r_pole_bits[1].store(f32_to_bits(pole.y), std::memory_order_relaxed);
    g_skel.ik_r_pole_bits[2].store(f32_to_bits(pole.z), std::memory_order_relaxed);
    g_skel.ik_r_blend_bits.store(f32_to_bits(p3_clampf(blend, 0.0f, 1.0f)), std::memory_order_relaxed);
    g_skel.ik_right_on.store(blend > 0.001f, std::memory_order_release);
}

inline void detach_and_restore_hostage_p3(std::uintptr_t base, std::uintptr_t me_ped, std::uintptr_t h_ped, bool clear_right_ik, bool restore_coll, bool make_flee, const GameRef& me_ref) noexcept {
    clear_hostage_ik_p3(clear_right_ik);
    g_p3.hostage_ik_blend = 0.0f;
    g_p3.has_last_player_hp = false;
    g_p3.hesitating_count = 0;
    if (g_p3.we_set_bullet_mult && g_p3.bind.has_dmg_mult && me_ped) {
        g_p3.we_set_bullet_mult = false;
        checked_function<void(*)(std::uintptr_t, std::int32_t, float)>(base, fn_ped_set_dmg_mult.rva)(me_ped, kDamageTypeBullet, 1.0f);
    }
    if (h_ped) {
        const GameRef href = wardrobe_v22::ref_of(base, h_ped);
        if (!href.empty()) {
            if (g_p3.bind.has_events_block) {
                guarded_ammo_vm(base, nat_set_block_events, href.a, href.b, 0u);
            }
            if (g_p3.bind.has_attach) {
                guarded_ammo_vm(base, nat_detach_entity, href.a, href.b, 1u, 1u);
                if (restore_coll) guarded_ammo_vm(base, nat_set_collision, href.a, href.b, 1u, 1u, 0u);
            }
            if (esp_cyberware::cw_bind.has_ragdoll) {
                checked_function<void(*)(std::uintptr_t, std::uint8_t)>(base, esp_cyberware::fn_set_ped_can_ragdoll_direct.rva)(
                    h_ped, g_p3.hostage.had_ragdoll ? 1u : 0u);
            }
            if (esp_cyberware::cw_bind.has_rel_group) {
                const std::uint32_t grp = g_p3.hostage.is_law ? kRelGroupCop : (g_p3.hostage.was_hostile ? kRelGroupHatesPlayer : kRelGroupCivMale);
                checked_function<void(*)(std::uintptr_t, std::uint32_t)>(base, esp_cyberware::fn_set_ped_rel_group_hash.rva)(h_ped, grp);
            }
            if (make_flee && g_p3.bind.has_tasks_vm && !me_ref.empty()) {
                if (esp_cyberware::cw_bind.has_detach_veh) {
                    checked_function<void(*)(std::uintptr_t)>(base, esp_cyberware::fn_clear_ped_tasks.rva)(h_ped);
                }
                guarded_ammo_vm(base, nat_task_flee_entity, href.a, href.b, me_ref.a, me_ref.b, 0u, 0u);
            }
        }
    }
}

inline void attach_hostage_to_player_p3(std::uintptr_t base, const GameRef& href, const GameRef& me_ref) noexcept {
    if (!g_p3.bind.has_attach || href.empty() || me_ref.empty()) return;
    const Position off{kHostageHoldOffX, kHostageHoldOffY, kHostageHoldOffZ};
    const Position rot{0.0f, 0.0f, 0.0f};
    Cell o_c[2]{}, r_c[2]{};
    std::memcpy(o_c, &off, sizeof(off));
    std::memcpy(r_c, &rot, sizeof(rot));
    guarded_ammo_vm(base, nat_detach_entity, href.a, href.b, 1u, 1u);
    guarded_ammo_vm(base, nat_set_collision, href.a, href.b, 0u, 1u, 0u);
    guarded_ammo_vm(base, nat_attach_entity, href.a, href.b, me_ref.a, me_ref.b, 0u,
                    o_c[0], o_c[1], r_c[0], r_c[1], 0u, 0u, 1u, 1u, 2u);
}

inline std::uintptr_t find_nearest_hostage_candidate_p3(
    std::uintptr_t base,
    const PlayerToken& me,
    const GameRef& me_ref,
    Position here,
    std::uint32_t& out_handle,
    bool& out_is_law,
    bool& out_hostile,
    std::uint8_t& out_hp_pct) noexcept {
    out_handle = 0;
    out_is_law = false;
    out_hostile = false;
    out_hp_pct = 100;
    EntityPoolHeader header{};
    if (!esp_v1::read_pool_header(base, 3u, header)) return 0;

    float best_d2 = (kHostageGrabRangeM + 0.75f) * (kHostageGrabRangeM + 0.75f);
    std::uintptr_t best_ped = 0;
    constexpr std::uint32_t batch = 64;
    std::uint32_t marks[batch]{};
    for (std::uint32_t begin = 0; begin < header.count; begin += batch) {
        const std::uint32_t take = (header.count - begin) < batch ? (header.count - begin) : batch;
        SIZE_T got = 0;
        if (!ReadProcessMemory(GetCurrentProcess(),
                reinterpret_cast<const void*>(header.marks + std::uintptr_t(begin) * sizeof(marks[0])),
                marks, take * sizeof(marks[0]), &got) || got != take * sizeof(marks[0])) {
            break;
        }
        for (std::uint32_t j = 0; j < take; ++j) {
            if ((marks[j] & header.occupied_mask) != header.occupied_mask) continue;
            const std::uint32_t idx = begin + j;
            const std::uintptr_t ped = header.entries + std::uintptr_t(idx) * header.stride;
            if (ped == me.player) continue;
            std::uint32_t h = 0;
            Position at{};
            if (!read_game_value(ped + 0x9C, h) || ((h >> 17) & 0x1Fu) != 3u || (h & 0x1FFFFu) != idx ||
                !police_v24::read_position(ped, at)) continue;
            const float dx = at.x - here.x, dy = at.y - here.y, dz = at.z - here.z;
            const float d2 = dx * dx + dy * dy + dz * dz;
            if (d2 >= best_d2) continue;

            // 保护搭档主角（Jason / Lucia）不被误抓
            std::uintptr_t mptr = 0;
            std::uint64_t mhash = 0;
            if (read_game_value(ped + 0x20, mptr) && plausible_ptr(mptr) && read_game_value(mptr + 0x60, mhash)) {
                if (mhash == kModelJason || mhash == kModelLucia) continue;
            }
            const GameRef ref = wardrobe_v22::ref_of(base, ped);
            if (ref.empty()) continue;
            if (guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ref.a, ref.b, 1u) != 0) continue;
            if (esp_v1::bind_state.has_vehicle && police_v24::occupied_vehicle(base, ref) != 0) continue;
            if (esp_v1::bind_state.has_human_check && guarded_ammo_vm<std::uint8_t>(base, esp_v1::is_ped_human, ref.a, ref.b) == 0) continue;

            bool is_fleeing = false;
            if (esp_v1::bind_state.has_combat) {
                is_fleeing = guarded_ammo_vm<std::uint8_t>(base, police_v24::is_fleeing, ref.a, ref.b) != 0;
            }
            const float reach = is_fleeing ? (kHostageGrabRangeM + 0.75f) : kHostageGrabRangeM;
            if (d2 > reach * reach) continue;

            best_d2 = d2;
            best_ped = ped;
            out_handle = h;
            std::uint32_t rgrp = 0;
            if (esp_v1::bind_state.has_police_group) {
                rgrp = guarded_ammo_vm<std::uint32_t>(base, police_v24::crew_relationship_group, ref.a, ref.b);
            }
            out_is_law = (rgrp == kRelGroupCop);
            out_hostile = out_is_law;
            if (!out_hostile && esp_v1::bind_state.has_rel_peds) {
                const auto rel = guarded_ammo_vm<std::int32_t>(base, esp_v1::rel_between_peds, ref.a, ref.b, me_ref.a, me_ref.b);
                out_hostile = (rel >= 4);
            }
            if (g_p3.bind.has_health_vm) {
                const int hp = guarded_ammo_vm<int>(base, nat_get_health, ref.a, ref.b);
                const int mhp = guarded_ammo_vm<int>(base, nat_get_max_health, ref.a, ref.b);
                out_hp_pct = esp_v1::clamp_hp_percent(hp, mhp);
                if (out_hp_pct == 255u) out_hp_pct = 100u;
            }
        }
    }
    return best_ped;
}

inline void step_hostage_shield_p3(
    std::uintptr_t base,
    const PlayerToken& me,
    const GameRef& me_ref,
    Position here,
    bool enabled,
    bool pulse_grab_or_release,
    bool pulse_throw,
    bool pulse_ko,
    bool pulse_exec,
    bool is_in_veh,
    bool swimming,
    ULONGLONG now_ms) noexcept {
    if (!enabled) {
        if (g_p3.hostage_was_on || g_p3.hostage.is_active()) {
            g_p3.hostage_was_on = false;
            const std::uintptr_t h_ped = g_p3.hostage.handle ? valid_ped(base, g_p3.hostage.handle) : 0;
            detach_and_restore_hostage_p3(base, me.player, h_ped, true, true, true, me_ref);
            g_p3.hostage.clear(now_ms);
        }
        return;
    }
    g_p3.hostage_was_on = true;
    cache_player_skeleton_tiers_p3(base, me.player);

    const bool player_dead = guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, me_ref.a, me_ref.b, 1u) != 0;

    // 1. 若处于终结动画序列（投掷 / 击晕 / 枪决）
    if (g_p3.hostage.phase == HostagePhase::FinThrow ||
        g_p3.hostage.phase == HostagePhase::FinKo ||
        g_p3.hostage.phase == HostagePhase::FinExec) {
        const std::uintptr_t h_ped = valid_ped(base, g_p3.hostage.handle);
        const GameRef href = h_ped ? wardrobe_v22::ref_of(base, h_ped) : GameRef{};
        const ULONGLONG el = now_ms - g_p3.hostage.fin_start_ms;
        Vec3 pr{}, pf{}, pu{};
        read_ped_basis_p3(me.player, pr, pf, pu);

        if (g_p3.hostage.phase == HostagePhase::FinThrow) {
            if (!g_p3.hostage.impact_done) {
                g_p3.hostage.impact_done = true;
                g_p3.hostage.impact_ms = now_ms;
                g_p3.throw_coll_restored = false;
                if (h_ped && !href.empty()) {
                    Position cam_rot{};
                    if (esp_v1::bind_state.has_final_cam) cam_rot = guarded_ammo_vm<noclip_detail::Vector>(base, esp_v1::final_cam_rot, 2u).value;
                    float cfx = pf.x, cfy = pf.y, cfz = 0.0f;
                    esp_v1::camera_forward_from_rad(cam_rot.x, cam_rot.z, cfx, cfy, cfz);
                    const Vec3 tvel = compute_throw_velocity({cfx, cfy, cfz}, read_ped_vel_p3(base, me.handle));
                    g_p3.pending_throw_vel = tvel;
                    g_p3.pending_throw_imp = {tvel.x * 1.15f, tvel.y * 1.15f, 3.6f};

                    detach_and_restore_hostage_p3(base, me.player, h_ped, false, false, false, me_ref);
                    if (esp_cyberware::cw_bind.has_detach_veh) checked_function<void(*)(std::uintptr_t)>(base, esp_cyberware::fn_clear_ped_tasks.rva)(h_ped);
                    if (esp_cyberware::cw_bind.has_ragdoll) checked_function<void(*)(std::uintptr_t, std::uint8_t)>(base, esp_cyberware::fn_set_ped_can_ragdoll_direct.rva)(h_ped, 1u);
                    const Vec3 dir_n = vec3_norm({tvel.x, tvel.y, 0.0f}, pf);
                    const Position rel_p{here.x + dir_n.x * 0.92f, here.y + dir_n.y * 0.92f, here.z + 0.22f};
                    guarded_ammo_vm(base, waypoint_detail::set_coords, href.a, href.b, cell(rel_p.x), cell(rel_p.y), cell(rel_p.z), 0u, 0u, 0u, 0u);
                    trigger_nm_task439_p3(base, g_p3.hostage.handle, href, 1450, 0u, false);
                    set_ped_vel_p3(base, g_p3.hostage.handle, tvel);
                    set_ped_angvel_p3(base, g_p3.hostage.handle, {pr.x * 3.5f, pr.y * 3.5f, 0.0f});
                }
                emit_event_p3(kEvtThrow);
            } else {
                const ULONGLONG since = now_ms - g_p3.hostage.impact_ms;
                if (h_ped && !href.empty()) {
                    if (!g_p3.throw_coll_restored && g_p3.bind.has_attach) {
                        g_p3.throw_coll_restored = true;
                        guarded_ammo_vm(base, nat_set_collision, href.a, href.b, 1u, 1u, 0u);
                    }
                    if (since <= 80) {
                        set_ped_vel_p3(base, g_p3.hostage.handle, g_p3.pending_throw_vel);
                    }
                }
                if (since >= kFinisherThrowFollowMs) {
                    clear_hostage_ik_p3(true);
                    g_p3.hostage.clear(now_ms);
                } else {
                    const float fade = 1.0f - static_cast<float>(since) / static_cast<float>(kFinisherThrowFollowMs);
                    set_hostage_right_ik_p3({0.06f, 0.52f, 0.44f}, {0.44f, 0.22f, 0.34f}, fade);
                }
            }
            return;
        }

        if (g_p3.hostage.phase == HostagePhase::FinKo) {
            if (!g_p3.hostage.impact_done) {
                if (el < kFinisherKoImpactMs) {
                    set_hostage_right_ik_p3({0.36f, 0.18f, 0.54f}, {0.52f, 0.04f, 0.36f}, 0.9f);
                    return;
                }
                g_p3.hostage.impact_done = true;
                g_p3.hostage.impact_ms = now_ms;
                if (h_ped && !href.empty()) {
                    detach_and_restore_hostage_p3(base, me.player, h_ped, false, true, false, me_ref);
                    if (esp_cyberware::cw_bind.has_ragdoll) checked_function<void(*)(std::uintptr_t, std::uint8_t)>(base, esp_cyberware::fn_set_ped_can_ragdoll_direct.rva)(h_ped, 1u);
                    if (esp_cyberware::cw_bind.has_detach_veh) checked_function<void(*)(std::uintptr_t)>(base, esp_cyberware::fn_clear_ped_tasks.rva)(h_ped);
                    trigger_nm_task439_p3(base, g_p3.hostage.handle, href, 2800, 0u, false);
                    if (g_p3.bind.has_health_vm && g_p3.bind.has_tasks_vm) {
                        const int cur_hp = guarded_ammo_vm<int>(base, nat_get_health, href.a, href.b);
                        const int ko_dmg = compute_knockout_damage(cur_hp);
                        if (ko_dmg > 0) {
                            guarded_ammo_vm(base, nat_apply_damage, href.a, href.b, static_cast<Cell>(ko_dmg), static_cast<Cell>(-1), me_ref.a, me_ref.b, 0u, static_cast<Cell>(esp_v1::kWeaponUnarmedHuman));
                        }
                        const int post_hp = guarded_ammo_vm<int>(base, nat_get_health, href.a, href.b);
                        if (post_hp > 0 && post_hp < kKoMinRemainingHp) {
                            guarded_ammo_vm(base, nat_set_health, href.a, href.b, static_cast<Cell>(kKoMinRemainingHp));
                        }
                    }
                    Vec3 slump{}, imp{};
                    compute_knockout_impulse(pf, pr, slump, imp);
                    set_ped_vel_p3(base, g_p3.hostage.handle, slump);
                }
                emit_event_p3(kEvtKo);
            } else {
                const ULONGLONG since = now_ms - g_p3.hostage.impact_ms;
                if (since >= kFinisherKoFollowMs) {
                    clear_hostage_ik_p3(true);
                    g_p3.hostage.clear(now_ms);
                } else {
                    const float fade = 1.0f - static_cast<float>(since) / static_cast<float>(kFinisherKoFollowMs);
                    set_hostage_right_ik_p3({-0.08f, 0.36f, 0.50f}, {0.44f, 0.24f, 0.40f}, fade);
                }
            }
            return;
        }

        if (g_p3.hostage.phase == HostagePhase::FinExec) {
            if (!g_p3.hostage.impact_done) {
                if (el < kFinisherExecWindupMs) {
                    set_hostage_right_ik_p3({0.06f, 0.32f, 0.56f}, {0.46f, 0.12f, 0.36f}, 0.95f);
                    return;
                }
                g_p3.hostage.impact_done = true;
                g_p3.hostage.impact_ms = now_ms;
                if (h_ped && !href.empty()) {
                    Position h_pos{};
                    police_v24::read_position(h_ped, h_pos);
                    Position head_p = {h_pos.x, h_pos.y, h_pos.z + 0.62f};
                    esp_v1::read_ped_bone_world(base, h_ped, h_pos, kBoneHead, head_p);
                    Position hand_p = {here.x + pf.x * 0.22f + pr.x * 0.12f, here.y + pf.y * 0.22f + pr.y * 0.12f, here.z + 0.54f};
                    esp_v1::read_ped_bone_world(base, me.player, here, kBoneRHand, hand_p);
                    Vec3 m_from{}, m_to{}, s_dir{};
                    compute_gun_execute_ray({hand_p.x, hand_p.y, hand_p.z}, {head_p.x, head_p.y, head_p.z}, pf, m_from, m_to, s_dir);

                    detach_and_restore_hostage_p3(base, me.player, h_ped, false, true, false, me_ref);
                    if (esp_cyberware::cw_bind.has_ragdoll) checked_function<void(*)(std::uintptr_t, std::uint8_t)>(base, esp_cyberware::fn_set_ped_can_ragdoll_direct.rva)(h_ped, 1u);
                    if (esp_cyberware::cw_bind.has_detach_veh) checked_function<void(*)(std::uintptr_t)>(base, esp_cyberware::fn_clear_ped_tasks.rva)(h_ped);

                    const bool real_gun = fire_cweapon_direct_p3(base, me, {m_to.x, m_to.y, m_to.z});
                    std::uint32_t whash = 0;
                    if (esp_v1::bind_state.has_weapon_name) {
                        guarded_ammo_vm<std::uint8_t>(base, esp_v1::current_ped_weapon, me_ref.a, me_ref.b, reinterpret_cast<Cell>(&whash), 0u, 0u);
                    }
                    if (whash == 0 || whash == esp_v1::kWeaponUnarmed || whash == esp_v1::kWeaponUnarmedHuman) whash = 0x1B06D571u;
                    if (g_p3.bind.has_bullet_vm) {
                        Cell fc[2]{}, tc[2]{};
                        const Position fp{m_from.x, m_from.y, m_from.z};
                        const Position tp{m_to.x, m_to.y, m_to.z};
                        std::memcpy(fc, &fp, sizeof(fp));
                        std::memcpy(tc, &tp, sizeof(tp));
                        guarded_ammo_vm(base, nat_shoot_bullet_ignore, fc[0], fc[1], tc[0], tc[1], 500u, 1u,
                                        static_cast<Cell>(whash), me_ref.a, me_ref.b, real_gun ? 0u : 1u, cell(-1.0f), 0u, me_ref.a, me_ref.b, 0u, 0u);
                    }
                    if (g_p3.bind.has_tasks_vm) {
                        guarded_ammo_vm(base, nat_apply_damage, href.a, href.b, 500u, static_cast<Cell>(-1), me_ref.a, me_ref.b, 0u, static_cast<Cell>(whash));
                    }
                    set_ped_vel_p3(base, g_p3.hostage.handle, {s_dir.x * 3.8f, s_dir.y * 3.8f, 0.9f});
                }
                emit_event_p3(kEvtExec);
            } else {
                const ULONGLONG since = now_ms - g_p3.hostage.impact_ms;
                if (since >= kFinisherExecFollowMs) {
                    clear_hostage_ik_p3(true);
                    g_p3.hostage.clear(now_ms);
                } else {
                    const float fade = 1.0f - static_cast<float>(since) / static_cast<float>(kFinisherExecFollowMs);
                    set_hostage_right_ik_p3({0.14f, 0.24f, 0.66f}, {0.48f, 0.08f, 0.42f}, fade);
                }
            }
            return;
        }
    }

    // 2. 处理动作脉冲（抓捕/释放/投掷/击晕/处决）
    if (pulse_grab_or_release) {
        if (g_p3.hostage.is_holding()) {
            const std::uintptr_t h_ped = valid_ped(base, g_p3.hostage.handle);
            detach_and_restore_hostage_p3(base, me.player, h_ped, true, true, true, me_ref);
            g_p3.hostage.clear(now_ms);
            emit_event_p3(kEvtRelease);
            return;
        }
        if (!is_in_veh && !swimming && !player_dead && g_p3.dive.state == kDiveIdle && g_p3.hostage.can_grab(now_ms)) {
            std::uint32_t hh = 0;
            bool is_law = false, hostile = false;
            std::uint8_t pct = 100u;
            const std::uintptr_t cand = find_nearest_hostage_candidate_p3(base, me, me_ref, here, hh, is_law, hostile, pct);
            if (cand && hh) {
                const char* lbl = is_law ? "Law Officer" : (hostile ? "Armed Hostile" : "Civilian");
                if (g_p3.hostage.grab(hh, is_law, pct, hostile, true, lbl, now_ms)) {
                    const GameRef href = wardrobe_v22::ref_of(base, cand);
                    // 缴械并安抚目标、切中立关系组 CIVMALE（保证瞄准开火不被友军判定阻断）
                    if (esp_cyberware::cw_bind.has_weapons) {
                        checked_function<void(*)(std::uintptr_t)>(base, esp_cyberware::fn_remove_all_ped_weapons.rva)(cand);
                    }
                    if (esp_cyberware::cw_bind.has_ragdoll) {
                        checked_function<void(*)(std::uintptr_t, std::uint8_t)>(base, esp_cyberware::fn_set_ped_can_ragdoll_direct.rva)(cand, 0u);
                    }
                    if (esp_cyberware::cw_bind.has_rel_group) {
                        checked_function<void(*)(std::uintptr_t, std::uint32_t)>(base, esp_cyberware::fn_set_ped_rel_group_hash.rva)(cand, kRelGroupCivMale);
                    }
                    if (g_p3.bind.has_events_block && !href.empty()) {
                        guarded_ammo_vm(base, nat_set_block_events, href.a, href.b, 1u);
                        guarded_ammo_vm(base, nat_clear_ped_events, href.a, href.b);
                    }
                    if (esp_cyberware::cw_bind.has_detach_veh) {
                        checked_function<void(*)(std::uintptr_t)>(base, esp_cyberware::fn_clear_ped_tasks.rva)(cand);
                    }
                    const float hd = read_ped_heading_rad_p3(me.player);
                    const Vec3 snap = compute_hostage_anchor({here.x, here.y, here.z}, hd, kHostageHoldOffY, kHostageHoldOffX, kHostageHoldOffZ);
                    set_ped_vel_p3(base, hh, {0.0f, 0.0f, 0.0f});
                    if (!href.empty()) {
                        guarded_ammo_vm(base, waypoint_detail::set_coords, href.a, href.b, cell(snap.x), cell(snap.y), cell(snap.z), 0u, 0u, 0u, 0u);
                        set_ped_heading_rad_p3(cand, hd);
                        if (g_p3.bind.has_tasks_vm) guarded_ammo_vm(base, nat_task_stand_still, href.a, href.b, static_cast<Cell>(-1));
                        attach_hostage_to_player_p3(base, href, me_ref);
                    }
                    if (g_p3.bind.has_dmg_mult) {
                        checked_function<void(*)(std::uintptr_t, std::int32_t, float)>(base, fn_ped_set_dmg_mult.rva)(me.player, kDamageTypeBullet, kShieldPlayerBulletMult);
                        g_p3.we_set_bullet_mult = true;
                    }
                    if (g_p3.bind.has_health_vm) {
                        g_p3.last_player_hp = static_cast<float>(guarded_ammo_vm<int>(base, nat_get_health, me_ref.a, me_ref.b));
                        g_p3.has_last_player_hp = true;
                    }
                    g_p3.last_hostage_check_ms = now_ms;
                    emit_event_p3(kEvtGrab);
                }
            }
        }
    }

    if (!g_p3.hostage.is_holding()) return;

    if (pulse_throw) { g_p3.hostage.start_finisher(HostagePhase::FinThrow, now_ms); return; }
    if (pulse_ko) { g_p3.hostage.start_finisher(HostagePhase::FinKo, now_ms); return; }
    if (pulse_exec) { g_p3.hostage.start_finisher(HostagePhase::FinExec, now_ms); return; }

    // 3. 持续持人质状态维护：检测玩家死亡/上车/入水或人质倒地
    const std::uintptr_t h_ped = valid_ped(base, g_p3.hostage.handle);
    const GameRef href = h_ped ? wardrobe_v22::ref_of(base, h_ped) : GameRef{};
    if (player_dead || is_in_veh || swimming || !h_ped || href.empty() ||
        guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, href.a, href.b, 1u) != 0) {
        detach_and_restore_hostage_p3(base, me.player, h_ped, true, true, !player_dead, me_ref);
        g_p3.hostage.clear(now_ms);
        emit_event_p3(kEvtRelease);
        return;
    }

    // 保持玩家瞄准与开火控制不被近距离警员交互锁定
    if (g_p3.bind.has_controls_vm) {
        guarded_ammo_vm(base, nat_enable_ctrl, 0u, static_cast<Cell>(kInputAim), 1u);
        guarded_ammo_vm(base, nat_enable_ctrl, 0u, static_cast<Cell>(kInputAttack), 1u);
        guarded_ammo_vm(base, nat_enable_ctrl, 0u, static_cast<Cell>(kInputAttack2), 1u);
    }

    // 同步人质血量百分比与肉盾子弹吸收转移
    if (g_p3.bind.has_health_vm) {
        const int h_hp = guarded_ammo_vm<int>(base, nat_get_health, href.a, href.b);
        const int h_max = guarded_ammo_vm<int>(base, nat_get_max_health, href.a, href.b);
        const std::uint8_t pct = esp_v1::clamp_hp_percent(h_hp, h_max);
        g_p3.hostage.hp_pct = (pct == 255u) ? 0u : pct;
        if (h_hp <= 0) {
            detach_and_restore_hostage_p3(base, me.player, h_ped, true, true, false, me_ref);
            g_p3.hostage.clear(now_ms);
            emit_event_p3(kEvtRelease);
            return;
        }
        const float cur_p_hp = static_cast<float>(guarded_ammo_vm<int>(base, nat_get_health, me_ref.a, me_ref.b));
        const int max_p_hp = guarded_ammo_vm<int>(base, nat_get_max_health, me_ref.a, me_ref.b);
        if (g_p3.has_last_player_hp && cur_p_hp < g_p3.last_player_hp) {
            const ShieldTransfer tr = compute_shield_damage_transfer(g_p3.last_player_hp - cur_p_hp, true, true);
            if (tr.active) {
                const int restored = p3_clampi(static_cast<int>(cur_p_hp + tr.restore_player_hp), 1, max_p_hp > 0 ? max_p_hp : 200);
                guarded_ammo_vm(base, nat_set_health, me_ref.a, me_ref.b, static_cast<Cell>(restored));
                g_p3.last_player_hp = static_cast<float>(restored);
                if (g_p3.bind.has_tasks_vm) {
                    guarded_ammo_vm(base, nat_apply_damage, href.a, href.b, static_cast<Cell>(tr.hostage_damage), static_cast<Cell>(-1), me_ref.a, me_ref.b, 0u, static_cast<Cell>(esp_v1::kWeaponUnarmedHuman));
                }
            } else {
                g_p3.last_player_hp = cur_p_hp;
            }
        } else {
            g_p3.last_player_hp = cur_p_hp;
            g_p3.has_last_player_hp = true;
        }
    }

    // 10 Hz 防脱手重新贴合检查
    Position h_pos{};
    if (police_v24::read_position(h_ped, h_pos)) {
        if ((now_ms - g_p3.last_hostage_check_ms) >= 100) {
            g_p3.last_hostage_check_ms = now_ms;
            const float away = std::sqrt((h_pos.x - here.x) * (h_pos.x - here.x) + (h_pos.y - here.y) * (h_pos.y - here.y) + (h_pos.z - here.z) * (h_pos.z - here.z));
            if (away > 8.0f) {
                detach_and_restore_hostage_p3(base, me.player, h_ped, true, true, false, me_ref);
                g_p3.hostage.clear(now_ms);
                emit_event_p3(kEvtRelease);
                return;
            }
            if (away > 0.85f) {
                const float hd = read_ped_heading_rad_p3(me.player);
                const Vec3 snap = compute_hostage_anchor({here.x, here.y, here.z}, hd, kHostageHoldOffY, kHostageHoldOffX, kHostageHoldOffZ);
                set_ped_vel_p3(base, g_p3.hostage.handle, {0.0f, 0.0f, 0.0f});
                guarded_ammo_vm(base, waypoint_detail::set_coords, href.a, href.b, cell(snap.x), cell(snap.y), cell(snap.z), 0u, 0u, 0u, 0u);
                set_ped_heading_rad_p3(h_ped, hd);
                attach_hostage_to_player_p3(base, href, me_ref);
            }
        }
        // 更新左臂环抱解析 IK
        const float elapsed_s = static_cast<float>(now_ms - g_p3.hostage.grabbed_ms) * 0.001f;
        update_hostage_left_ik_p3(base, me.player, here, h_ped, h_pos, 0.016f, elapsed_s);
    }

    // 周边 26m 内敌对/警员迟疑机制（每 350ms 扫描一次）
    if ((now_ms - g_p3.last_hesitate_scan_ms) >= 350 && g_p3.bind.has_tasks_vm) {
        g_p3.last_hesitate_scan_ms = now_ms;
        std::uint8_t active_hes = 0;
        EntityPoolHeader header{};
        if (esp_v1::read_pool_header(base, 3u, header)) {
            constexpr std::uint32_t batch = 64;
            std::uint32_t marks[batch]{};
            for (std::uint32_t begin = 0; begin < header.count; begin += batch) {
                const std::uint32_t take = (header.count - begin) < batch ? (header.count - begin) : batch;
                SIZE_T got = 0;
                if (!ReadProcessMemory(GetCurrentProcess(),
                        reinterpret_cast<const void*>(header.marks + std::uintptr_t(begin) * sizeof(marks[0])),
                        marks, take * sizeof(marks[0]), &got) || got != take * sizeof(marks[0])) break;
                for (std::uint32_t j = 0; j < take; ++j) {
                    if ((marks[j] & header.occupied_mask) != header.occupied_mask) continue;
                    const std::uint32_t idx = begin + j;
                    const std::uintptr_t ped = header.entries + std::uintptr_t(idx) * header.stride;
                    if (ped == me.player || ped == h_ped) continue;
                    std::uint32_t h = 0;
                    Position at{};
                    if (!read_game_value(ped + 0x9C, h) || ((h >> 17) & 0x1Fu) != 3u || (h & 0x1FFFFu) != idx ||
                        !police_v24::read_position(ped, at)) continue;
                    const float dx = at.x - here.x, dy = at.y - here.y, dz = at.z - here.z;
                    if (dx * dx + dy * dy + dz * dz > 26.0f * 26.0f) continue;
                    const GameRef ref = wardrobe_v22::ref_of(base, ped);
                    if (ref.empty()) continue;
                    if (guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ref.a, ref.b, 1u) != 0) continue;
                    bool hostile = false;
                    if (esp_v1::bind_state.has_combat && guarded_ammo_vm<std::uint8_t>(base, police_v24::in_combat, ref.a, ref.b, me_ref.a, me_ref.b) != 0) hostile = true;
                    if (!hostile && esp_v1::bind_state.has_rel_peds && guarded_ammo_vm<std::int32_t>(base, esp_v1::rel_between_peds, ref.a, ref.b, me_ref.a, me_ref.b) == 5) hostile = true;
                    if (!hostile) continue;
                    if (active_hes < 250u) ++active_hes;

                    // 每名敌对 3.2s 冷却内施加一次 650ms 举枪迟疑面向
                    int free_slot = -1;
                    bool on_cd = false;
                    for (int k = 0; k < 24; ++k) {
                        if (g_p3.hesitated[k].handle == h) {
                            if (now_ms < g_p3.hesitated[k].until_ms) on_cd = true;
                            else free_slot = k;
                            break;
                        }
                        if (free_slot < 0 && (g_p3.hesitated[k].handle == 0 || now_ms >= g_p3.hesitated[k].until_ms)) {
                            free_slot = k;
                        }
                    }
                    if (!on_cd) {
                        guarded_ammo_vm(base, nat_task_face_entity, ref.a, ref.b, me_ref.a, me_ref.b, 650u, 0u, cell(0.0f));
                        if (free_slot >= 0) {
                            g_p3.hesitated[free_slot] = {h, now_ms + 3200};
                        }
                    }
                }
            }
        }
        g_p3.hesitating_count = active_hes;
    }
}

// --- 10.3 Prone Restored 原生匍匐与狙击镜/第一人称安全起身守卫 ---

inline std::uint32_t read_cam_view_mode_p3(std::uintptr_t base) noexcept {
    if (!g_p3.bind.has_cam_view) return 0u;
    const std::uintptr_t dir = checked_function<std::uintptr_t(*)()>(base, fn_cam_view_mode_dir.rva)();
    if (!plausible_ptr(dir)) return 0u;
    std::uint32_t mode = 0u;
    if (!read_game_value(dir + 0x98, mode)) return 0u;
    return mode;
}

inline float read_final_cam_fov_p3(std::uintptr_t base) noexcept {
    if (g_p3.bind.has_cam_view) {
        const float fov = guarded_ammo_vm<float>(base, nat_get_final_cam_fov);
        if (std::isfinite(fov) && fov > 1.0f && fov < 160.0f) return fov;
    }
    float gfov = 50.0f;
    if (read_game_value(base + rva_final_cam_fov, gfov) && std::isfinite(gfov) && gfov > 1.0f && gfov < 160.0f) {
        return gfov;
    }
    return 50.0f;
}

inline std::uintptr_t find_in_rifle_pose_set_p3(std::uintptr_t base, std::uintptr_t type_rva, std::uint32_t id) noexcept {
    std::uintptr_t reg = 0;
    if (!read_game_value(base + rva_pose_set_registry, reg) || !plausible_ptr(reg)) return 0;
    std::uintptr_t sets = 0;
    std::uint16_t count = 0;
    if (!read_game_value(reg + 0x128, sets) || !read_game_value(reg + 0x130, count) || count == 0 || !plausible_ptr(sets)) return 0;
    const std::uintptr_t want_vt = base + type_rva;
    const auto is_hit = [&](std::uintptr_t p) -> bool {
        if (!plausible_ptr(p) || !mem_readable(p, 0x10)) return false;
        return *reinterpret_cast<const std::uintptr_t*>(p) == want_vt && *reinterpret_cast<const std::uint32_t*>(p + 8) == id;
    };
    for (std::uint32_t i = 0; i < count; ++i) {
        std::uint32_t set_id = 0;
        std::uintptr_t set_ptr = 0;
        if (!read_game_value(sets + static_cast<std::size_t>(i) * 16, set_id) || set_id != 0xC686A03Fu) continue;
        if (!read_game_value(sets + static_cast<std::size_t>(i) * 16 + 8, set_ptr) || !plausible_ptr(set_ptr) || !mem_readable(set_ptr, 0x400)) return 0;
        for (std::size_t off = 0; off < 0x400; off += 8) {
            const std::uintptr_t arr = *reinterpret_cast<const std::uintptr_t*>(set_ptr + off);
            if (!plausible_ptr(arr) || !mem_readable(arr, 8)) continue;
            for (std::size_t k = 0; k < 4096; ++k) {
                const std::uintptr_t at = arr + k * 8;
                if ((at & 0xFFF) == 0 && !mem_readable(at, 8)) break;
                if (is_hit(at)) return at;
                const std::uintptr_t q = *reinterpret_cast<const std::uintptr_t*>(at);
                if (plausible_ptr(q) && (q & 7) == 0 && is_hit(q)) return q;
            }
        }
        return 0;
    }
    return 0;
}

inline void build_prone_aim_defs_p3(std::uintptr_t base) noexcept {
    if (g_p3.prone_def_long) return;
    const std::uintptr_t def_vt = base + rva_aim_def_type;
    const std::uintptr_t ent_vt = base + rva_aim_entry_type;
    std::uintptr_t f0 = 0, f1 = 0;
    if (!read_game_value(def_vt, f0) || !read_game_value(ent_vt, f1)) return;
    if (f0 < base + 0x1000 || f0 >= base + 0x5F40000 || f1 < base + 0x1000 || f1 >= base + 0x5F40000) return;

    auto* mem = static_cast<std::uint8_t*>(VirtualAlloc(nullptr, 0x1000, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE));
    if (!mem) return;
    struct Pair { std::uint32_t set, item; };
    struct Entry { std::uint64_t type; std::uint32_t pose; Pair intro, limits, third; std::uint32_t pad; Pair pose_ref, sweep; };
    static_assert(sizeof(Entry) == 0x38, "Prone aim Entry must be 0x38 bytes");
    auto* e = reinterpret_cast<Entry*>(mem + 0x200);
    e[0] = {ent_vt, 0x5C7759F3u, {0x30B75C70u, 0x243C2D87u}, {0xF64EC6FEu, 0x81946E07u}, {0u, 0u}, 0u, {0xC686A03Fu, 0x5C7759F3u}, {0xF64EC6FEu, 0x12DC1F91u}};
    e[1] = {ent_vt, 0xA4B5F85Du, {0x30B75C70u, 0xED153FFBu}, {0xF64EC6FEu, 0x81946E07u}, {0u, 0u}, 0u, {0xC686A03Fu, 0xA4B5F85Du}, {0xF64EC6FEu, 0xD6373976u}};
    e[2] = {ent_vt, 0x5C7759F3u, {0x59D562E0u, 0xCBBDF588u}, {0xF64EC6FEu, 0x81946E07u}, {0u, 0u}, 0u, {0xC686A03Fu, 0x5C7759F3u}, {0x6BFDB276u, 0x67CA466Du}};
    auto* ptrs = reinterpret_cast<std::uint64_t*>(mem + 0x100);
    ptrs[0] = reinterpret_cast<std::uint64_t>(&e[0]);
    ptrs[1] = reinterpret_cast<std::uint64_t>(&e[1]);
    ptrs[2] = reinterpret_cast<std::uint64_t>(&e[2]);
    auto* def = reinterpret_cast<std::uint64_t*>(mem);
    def[0] = def_vt; def[1] = 0x50524F4Eu; def[2] = reinterpret_cast<std::uint64_t>(&ptrs[0]); def[3] = 2u | (2u << 16); def[4] = 0; def[5] = 0;
    def[8] = def_vt; def[9] = 0x50524F53u; def[10] = reinterpret_cast<std::uint64_t>(&ptrs[2]); def[11] = 1u | (1u << 16); def[12] = 0; def[13] = 0;
    g_p3.prone_def_long = reinterpret_cast<std::uintptr_t>(mem);
    g_p3.prone_def_short = reinterpret_cast<std::uintptr_t>(mem + 0x40);
}

inline void install_prone_patches_p3(std::uintptr_t base) noexcept {
    if (g_p3.prone_patches_installed || !g_p3.bind.has_prone_core) return;
    g_p3.prone_patches_installed = true;

    // 1. 解除 3 处匍匐持枪瞄准拒绝跳转（全部先经 16 字节 FNV-1a 校验后再置 NOP）
    bool all_refusal_ok = true;
    for (int i = 0; i < 3; ++i) {
        if (!matches(base, rva_prone_refusal[i], 16, hash16_prone_refusal[i])) all_refusal_ok = false;
    }
    if (all_refusal_ok) {
        static constexpr std::uint8_t kNop6[6]{0x90, 0x90, 0x90, 0x90, 0x90, 0x90};
        int done = 0;
        for (int i = 0; i < 3; ++i) {
            if (!write_code_p3(base + rva_prone_refusal[i], kNop6, 6)) break;
            ++done;
        }
        if (done == 3) {
            g_p3.prone_refusal_patched = true;
        } else {
            for (int i = 0; i < done; ++i) write_code_p3(base + rva_prone_refusal[i], kProneRefusalOrig[i], 6);
        }
    }

    // 2. 姿态保持钩子（0x00A00F00，32 字节 FNV-1a + 8 字节精确序言守卫）
    static constexpr std::uint8_t kSetStanceOrig[8]{0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x28};
    const std::uintptr_t stance_site = base + fn_set_posture_direct.rva;
    if (matches(base, fn_set_posture_direct.rva, 32, fn_set_posture_direct.digest) &&
        mem_readable(stance_site, 8) &&
        std::memcmp(reinterpret_cast<const void*>(stance_site), kSetStanceOrig, 8) == 0) {
        if (!g_p3.prone_hold_cave) {
            g_p3.prone_hold_cave = reinterpret_cast<ProneHoldCave*>(alloc_near_exec_p3(stance_site, 0x1000));
        }
        if (g_p3.prone_hold_cave) {
            ProneHoldCave* cave = g_p3.prone_hold_cave;
            cave->on = 0;
            cave->obj = 0;
            std::uint8_t* c = cave->code;
            std::uint8_t* orig_at = cave->code + 0x50;
            const auto put = [&](const std::uint8_t* b, std::size_t n) { std::memcpy(c, b, n); c += n; };
            const auto rip_to = [&](std::uintptr_t target, int after) {
                const std::int32_t r = calc_rel32_p3(reinterpret_cast<std::uintptr_t>(c) + 4 + after, target);
                std::memcpy(c, &r, 4); c += 4;
            };
            const std::uint8_t b1[2]{0x80, 0x3D}; put(b1, 2); rip_to(reinterpret_cast<std::uintptr_t>(&cave->on), 1); *c++ = 0x00;
            const std::uint8_t b2[2]{0x0F, 0x84}; put(b2, 2); rip_to(reinterpret_cast<std::uintptr_t>(orig_at), 0);
            const std::uint8_t b3[3]{0x48, 0x3B, 0x0D}; put(b3, 3); rip_to(reinterpret_cast<std::uintptr_t>(&cave->obj), 0);
            const std::uint8_t b4[2]{0x0F, 0x85}; put(b4, 2); rip_to(reinterpret_cast<std::uintptr_t>(orig_at), 0);
            const std::uint8_t b5[3]{0x83, 0xFA, 0x02}; put(b5, 3);
            const std::uint8_t b6[2]{0x0F, 0x84}; put(b6, 2); rip_to(reinterpret_cast<std::uintptr_t>(orig_at), 0);
            *c++ = 0xC3;
            c = orig_at;
            put(kSetStanceOrig, 8);
            *c++ = 0xE9; rip_to(stance_site + 8, 0);
            FlushInstructionCache(GetCurrentProcess(), cave, sizeof(ProneHoldCave));

            if (fits_rel32_p3(stance_site + 5, reinterpret_cast<std::uintptr_t>(cave->code))) {
                std::uint8_t j[8]{0xE9, 0, 0, 0, 0, 0x90, 0x90, 0x90};
                const std::int32_t rel = calc_rel32_p3(stance_site + 5, reinterpret_cast<std::uintptr_t>(cave->code));
                std::memcpy(j + 1, &rel, 4);
                if (write_code_p3(stance_site, j, 8)) {
                    std::memcpy(g_p3.hold_jmp, j, 8);
                    g_p3.prone_hold_hooked = true;
                }
            }
        }
    }

    // 3. 长按蹲伏（接管引擎原版 Rest 提示槽位 63，全部先经 16 字节 FNV-1a 校验再写入）
    const std::uintptr_t rest_slot = base + rva_rest_prompt_table + 8ull * kRestPromptEntry;
    const std::uintptr_t rest_orig = base + rva_rest_prompt_fired;
    std::uintptr_t cur_slot_val = 0;
    if (read_game_value(rest_slot, cur_slot_val) && cur_slot_val == rest_orig &&
        matches(base, rva_rest_prompt_fired, 16, hash16_rest_prompt_fired)) {
        if (!g_p3.prone_rest_cave) {
            g_p3.prone_rest_cave = reinterpret_cast<ProneRestCave*>(alloc_near_exec_p3(base + rva_rest_chk[0], 0x1000));
        }
        if (g_p3.prone_rest_cave) {
            ProneRestCave* rc = g_p3.prone_rest_cave;
            rc->held = 0; rc->allow = 0;
            const std::uint8_t fc[8]{0xC6, 0x05, 0, 0, 0, 0, 0x01, 0xC3};
            std::memcpy(rc->fired_code, fc, 8);
            const std::int32_t to_h = calc_rel32_p3(reinterpret_cast<std::uintptr_t>(rc->fired_code) + 7, reinterpret_cast<std::uintptr_t>(&rc->held));
            std::memcpy(rc->fired_code + 2, &to_h, 4);
            FlushInstructionCache(GetCurrentProcess(), rc, sizeof(ProneRestCave));
            const std::uintptr_t new_fn = reinterpret_cast<std::uintptr_t>(rc->fired_code);
            if (write_code_p3(rest_slot, &new_fn, 8)) {
                g_p3.prone_rest_hooked = true;
                // 预先校验相邻的两处 16B FNV-1a（两者相距 13B），避免先写第 0 处干扰第 1 处
                bool rest_chk_ok[2]{
                    matches(base, rva_rest_chk[0], 16, hash16_rest_chk[0]),
                    matches(base, rva_rest_chk[1], 16, hash16_rest_chk[1]),
                };
                for (int i = 0; i < 2; ++i) {
                    const std::uintptr_t site = base + rva_rest_chk[i];
                    const std::uintptr_t tgt = base + rva_rest_chk_tgt[i];
                    std::uint8_t* cc = rc->check_code[i];
                    const std::uintptr_t at = reinterpret_cast<std::uintptr_t>(cc);
                    if (rest_chk_ok[i] && fits_rel32_p3(site + 5, at) && fits_rel32_p3(at + 9, tgt)) {
                        const std::uint8_t hd[5]{0x48, 0x83, 0xEC, 0x28, 0xE8};
                        std::memcpy(cc, hd, 5);
                        const std::int32_t r1 = calc_rel32_p3(at + 9, tgt);
                        std::memcpy(cc + 5, &r1, 4);
                        const std::uint8_t tst[7]{0x80, 0x3D, 0, 0, 0, 0, 0x00};
                        std::memcpy(cc + 9, tst, 7);
                        const std::int32_t r2 = calc_rel32_p3(at + 16, reinterpret_cast<std::uintptr_t>(&rc->allow));
                        std::memcpy(cc + 11, &r2, 4);
                        const std::uint8_t tl[9]{0x74, 0x02, 0xB0, 0x01, 0x48, 0x83, 0xC4, 0x28, 0xC3};
                        std::memcpy(cc + 16, tl, 9);
                        FlushInstructionCache(GetCurrentProcess(), cc, 32);
                        const std::int32_t to_s = calc_rel32_p3(site + 5, at);
                        std::memcpy(g_p3.rest_chk_patched[i], &to_s, 4);
                        g_p3.prone_rest_chk_hooked[i] = write_code_p3(site + 1, &to_s, 4);
                    }
                }
                if (matches(base, rva_rest_prop, 16, hash16_rest_prop)) {
                    static constexpr std::uint8_t kNop6[6]{0x90, 0x90, 0x90, 0x90, 0x90, 0x90};
                    g_p3.prone_rest_prop_patched = write_code_p3(base + rva_rest_prop, kNop6, 6);
                }
                if (matches(base, rva_rest_spot, 16, hash16_rest_spot)) {
                    static constexpr std::uint8_t kNop2[2]{0x90, 0x90};
                    g_p3.prone_rest_spot_patched = write_code_p3(base + rva_rest_spot + 7, kNop2, 2);
                }
                const std::uintptr_t st_site = base + rva_rest_state_call;
                const std::uintptr_t st_tgt = base + rva_rest_state_tgt;
                const std::uintptr_t st_at = reinterpret_cast<std::uintptr_t>(rc->state_code);
                if (matches(base, rva_rest_state_call, 16, hash16_rest_state_call) && fits_rel32_p3(st_site + 5, st_at) &&
                    fits_rel32_p3(st_at + 28, st_tgt) && fits_rel32_p3(st_at + 6, base + rva_player_state_global)) {
                    const std::uint8_t sc[28]{
                        0x8B, 0x05, 0, 0, 0, 0,
                        0x83, 0xF8, 5,
                        0x75, 0x0C,
                        0x80, 0x3D, 0, 0, 0, 0, 0x00,
                        0x74, 0x03,
                        0x31, 0xC0, 0xC3,
                        0xE9, 0, 0, 0, 0,
                    };
                    std::memcpy(rc->state_code, sc, 28);
                    const std::int32_t ra = calc_rel32_p3(st_at + 6, base + rva_player_state_global);
                    const std::int32_t rb = calc_rel32_p3(st_at + 18, reinterpret_cast<std::uintptr_t>(&rc->allow));
                    const std::int32_t rg = calc_rel32_p3(st_at + 28, st_tgt);
                    std::memcpy(rc->state_code + 2, &ra, 4);
                    std::memcpy(rc->state_code + 13, &rb, 4);
                    std::memcpy(rc->state_code + 24, &rg, 4);
                    FlushInstructionCache(GetCurrentProcess(), rc->state_code, 32);
                    const std::int32_t to_st = calc_rel32_p3(st_site + 5, st_at);
                    std::memcpy(g_p3.rest_state_patched, &to_st, 4);
                    g_p3.prone_rest_state_hooked = write_code_p3(st_site + 1, &to_st, 4);
                }
            }
        }
    }

    // 4. 匍匐瞄准定义树与手枪姿态表补丁（全部经 16 字节 FNV-1a 校验）
    if (matches(base, rva_prone_selector, 16, hash16_prone_selector) &&
        matches(base, rva_prone_walk_site, 16, hash16_prone_walk_site) &&
        matches(base, rva_prone_pose_pick, 16, hash16_prone_pose_pick)) {
        if (!g_p3.prone_tree_probe) {
            g_p3.prone_tree_probe = reinterpret_cast<ProneTreeProbe*>(alloc_near_exec_p3(base + rva_prone_selector, 0x1000));
        }
        if (g_p3.prone_tree_probe) {
            ProneTreeProbe* t = g_p3.prone_tree_probe;
            std::memset(t, 0, sizeof(*t));
            std::uint8_t* w = t->code;
            const auto put = [&](const std::uint8_t* b, std::size_t n) { std::memcpy(w, b, n); w += n; };
            const auto put64 = [&](std::uint64_t v) { std::memcpy(w, &v, 8); w += 8; };
            const auto jback = [&](std::uintptr_t to) {
                *w++ = 0xE9;
                const std::int32_t r = calc_rel32_p3(reinterpret_cast<std::uintptr_t>(w) + 4, to);
                std::memcpy(w, &r, 4); w += 4;
            };
            const auto jcc8 = [&](std::uint8_t op) -> std::uint8_t* { *w++ = op; *w++ = 0; return w - 1; };
            const auto land = [&](std::uint8_t* at) { *at = static_cast<std::uint8_t>(w - (at + 1)); };

            const std::uintptr_t site_s = base + rva_prone_selector;
            const std::uintptr_t site_w = base + rva_prone_walk_site;
            const std::uintptr_t fail_w = base + rva_prone_walk_fail;
            const std::uintptr_t site_k = base + rva_prone_pose_pick;
            const std::uintptr_t site_c = base + rva_prone_ctrl_check;

            // stub_s: 记录本地玩家的 aim selector 与 request
            const std::uintptr_t stub_s = reinterpret_cast<std::uintptr_t>(w);
            {
                const std::uint8_t s0[2]{0x49, 0xBB}; put(s0, 2); put64(reinterpret_cast<std::uint64_t>(t));
                const std::uint8_t s1[27]{
                    0x49, 0x3B, 0x13, 0x75, 0x18,
                    0x41, 0x8B, 0x43, 0x60, 0x41, 0xFF, 0x43, 0x60,
                    0x83, 0xE0, 0x03, 0xC1, 0xE0, 0x04,
                    0x49, 0x89, 0x4C, 0x03, 0x68,
                    0x4D, 0x89, 0x44,
                };
                put(s1, 27);
                const std::uint8_t s2[9]{0x03, 0x70, 0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53};
                put(s2, 9);
                jback(site_s + 7);
            }

            // stub_w: 引擎瞄准树无匍匐分支时注入我们的长枪/手枪匍匐瞄准定义
            const std::uintptr_t stub_w = reinterpret_cast<std::uintptr_t>(w);
            {
                const std::uint8_t w0[2]{0x49, 0xBB}; put(w0, 2); put64(reinterpret_cast<std::uint64_t>(t));
                const std::uint8_t w1[9]{0x49, 0x3B, 0x9B, 0xA8, 0x00, 0x00, 0x00, 0x75, 0x55}; put(w1, 9);
                const std::uint8_t w2[28]{
                    0x49, 0x89, 0x83, 0xB0, 0x00, 0x00, 0x00,
                    0x41, 0xFF, 0x83, 0xB8, 0x00, 0x00, 0x00,
                    0x48, 0x85, 0xC0, 0x75, 0x42,
                    0x81, 0x7F, 0x10, 0x36, 0x2F, 0x1E, 0xB0,
                    0x75, 0x39,
                };
                put(w2, 28);
                const std::uint8_t w3[34]{
                    0x4D, 0x8B, 0x93, 0xE0, 0x00, 0x00, 0x00,
                    0x81, 0x7F, 0x0C, 0x93, 0x83, 0xA8, 0x2C, 0x74, 0x10,
                    0x4D, 0x8B, 0x93, 0xF0, 0x00, 0x00, 0x00,
                    0x81, 0x7F, 0x0C, 0x03, 0x23, 0xD0, 0x74, 0x75, 0x19,
                    0x4D, 0x85,
                };
                put(w3, 34);
                const std::uint8_t w4[18]{
                    0xD2, 0x74, 0x14, 0x48, 0x85, 0xF6, 0x74, 0x0F, 0x4C, 0x89, 0x16,
                    0x41, 0xFF, 0x83, 0xF8, 0x00, 0x00, 0x00,
                };
                put(w4, 18);
                jback(fail_w);
                const std::uint8_t w5[5]{0x48, 0x85, 0xC0, 0x74, 0x05}; put(w5, 5);
                jback(site_w + 9);
                jback(fail_w);
            }

            // stub_k: 换弹侧锁 + 手枪匍匐姿态覆盖
            const std::uintptr_t stub_k = reinterpret_cast<std::uintptr_t>(w);
            {
                const std::uint8_t k0[2]{0x49, 0xBB}; put(k0, 2); put64(reinterpret_cast<std::uint64_t>(t));
                const std::uint8_t k1[7]{0x49, 0x3B, 0xB3, 0x00, 0x01, 0x00, 0x00}; put(k1, 7);
                std::uint8_t* k_other = jcc8(0x75);
                const std::uint8_t k2[8]{0x41, 0x80, 0xBB, 0x08, 0x01, 0x00, 0x00, 0x00}; put(k2, 8);
                std::uint8_t* k_nolock = jcc8(0x74);
                const std::uint8_t k3[10]{0x4C, 0x8B, 0x97, 0xA8, 0x00, 0x00, 0x00, 0x4D, 0x85, 0xD2}; put(k3, 10);
                std::uint8_t* k_none = jcc8(0x74);
                const std::uint8_t k4[10]{0x4C, 0x89, 0xD0, 0x41, 0xFF, 0x83, 0x0C, 0x01, 0x00, 0x00}; put(k4, 10);
                std::uint8_t* k_kept = jcc8(0xEB);
                land(k_nolock); land(k_none);
                const std::uint8_t k5[7]{
                    0x49, 0x3B, 0xBB, 0x30, 0x01, 0x00, 0x00,
                };
                put(k5, 7);
                std::uint8_t* k_theirs = jcc8(0x75);
                const std::uint8_t k6[10]{0x4D, 0x8B, 0x93, 0x20, 0x01, 0x00, 0x00, 0x4D, 0x85, 0xD2}; put(k6, 10);
                std::uint8_t* k_off = jcc8(0x74);
                const std::uint8_t k7[10]{0x81, 0xBE, 0xE8, 0x00, 0x00, 0x00, 0x36, 0x2F, 0x1E, 0xB0}; put(k7, 10);
                std::uint8_t* k_aim = jcc8(0x74);
                const std::uint8_t k8[10]{0x81, 0xBE, 0xF0, 0x00, 0x00, 0x00, 0x36, 0x2F, 0x1E, 0xB0}; put(k8, 10);
                std::uint8_t* k_na = jcc8(0x75);
                land(k_aim);
                const std::uint8_t k9[10]{0x4C, 0x89, 0xD0, 0x41, 0xFF, 0x83, 0x28, 0x01, 0x00, 0x00}; put(k9, 10);
                land(k_other); land(k_theirs); land(k_kept); land(k_off); land(k_na);
                const std::uint8_t k10[10]{0x49, 0x89, 0xC6, 0xC6, 0x87, 0xCF, 0x00, 0x00, 0x00, 0x01}; put(k10, 10);
                jback(site_k + 10);
            }

            // stub_c: 为手枪匍匐补齐缺失的步枪姿态表
            const std::uintptr_t stub_c = reinterpret_cast<std::uintptr_t>(w);
            {
                const std::uint8_t c0[2]{0x49, 0xBB}; put(c0, 2); put64(reinterpret_cast<std::uint64_t>(t));
                const std::uint8_t c1[7]{0x49, 0x3B, 0x93, 0x00, 0x01, 0x00, 0x00}; put(c1, 7);
                std::uint8_t* c_oth = jcc8(0x75);
                const std::uint8_t c2[8]{0x48, 0x83, 0xB9, 0xA0, 0x00, 0x00, 0x00, 0x00}; put(c2, 8);
                std::uint8_t* c_has = jcc8(0x75);
                const std::uint8_t c3[10]{0x4D, 0x8B, 0x93, 0x10, 0x01, 0x00, 0x00, 0x4D, 0x85, 0xD2}; put(c3, 10);
                std::uint8_t* c_off = jcc8(0x74);
                const std::uint8_t c4[10]{0x81, 0xBA, 0xE8, 0x00, 0x00, 0x00, 0x36, 0x2F, 0x1E, 0xB0}; put(c4, 10);
                std::uint8_t* c_aim = jcc8(0x74);
                const std::uint8_t c5[10]{0x81, 0xBA, 0xF0, 0x00, 0x00, 0x00, 0x36, 0x2F, 0x1E, 0xB0}; put(c5, 10);
                std::uint8_t* c_na = jcc8(0x75);
                land(c_aim);
                const std::uint8_t c6[21]{
                    0x4C, 0x89, 0x91, 0xA0, 0x00, 0x00, 0x00,
                    0x49, 0x89, 0x8B, 0x30, 0x01, 0x00, 0x00,
                    0x41, 0xFF, 0x83, 0x18, 0x01, 0x00, 0x00,
                };
                put(c6, 21);
                land(c_oth); land(c_has); land(c_off); land(c_na);
                const std::uint8_t c7[11]{0x48, 0x83, 0xB9, 0xA0, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0xD6}; put(c7, 11);
                jback(site_c + 11);
            }

            FlushInstructionCache(GetCurrentProcess(), t, sizeof(*t));
            if (fits_rel32_p3(site_s + 5, stub_s) && fits_rel32_p3(site_w + 5, stub_w) && fits_rel32_p3(site_k + 5, stub_k)) {
                const std::uint8_t js_init[7]{0xE9, 0, 0, 0, 0, 0x90, 0x90};
                const std::uint8_t jw_init[9]{0xE9, 0, 0, 0, 0, 0x90, 0x90, 0x90, 0x90};
                const std::uint8_t jk_init[10]{0xE9, 0, 0, 0, 0, 0x90, 0x90, 0x90, 0x90, 0x90};
                std::memcpy(g_p3.sel_jmp, js_init, 7);
                std::memcpy(g_p3.walk_jmp, jw_init, 9);
                std::memcpy(g_p3.pose_jmp, jk_init, 10);
                std::int32_t rs = calc_rel32_p3(site_s + 5, stub_s);
                std::int32_t rw = calc_rel32_p3(site_w + 5, stub_w);
                std::int32_t rk = calc_rel32_p3(site_k + 5, stub_k);
                std::memcpy(g_p3.sel_jmp + 1, &rs, 4);
                std::memcpy(g_p3.walk_jmp + 1, &rw, 4);
                std::memcpy(g_p3.pose_jmp + 1, &rk, 4);
                g_p3.prone_tree_hooked = write_code_p3(site_s, g_p3.sel_jmp, 7);
                g_p3.prone_walk_hooked = g_p3.prone_tree_hooked && write_code_p3(site_w, g_p3.walk_jmp, 9);
                g_p3.prone_pose_hooked = g_p3.prone_walk_hooked && write_code_p3(site_k, g_p3.pose_jmp, 10);
                if (g_p3.prone_walk_hooked && matches(base, rva_prone_ctrl_check, 16, hash16_prone_ctrl_check) && fits_rel32_p3(site_c + 5, stub_c)) {
                    const std::uint8_t jc_init[11]{0xE9, 0, 0, 0, 0, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90};
                    std::memcpy(g_p3.table_jmp, jc_init, 11);
                    const std::int32_t rc_rel = calc_rel32_p3(site_c + 5, stub_c);
                    std::memcpy(g_p3.table_jmp + 1, &rc_rel, 4);
                    g_p3.prone_table_hooked = write_code_p3(site_c, g_p3.table_jmp, 11);
                }
            }
        }
    }
}

inline void uninstall_prone_patches_p3(std::uintptr_t base) noexcept {
    if (!g_p3.prone_patches_installed) return;
    if (g_p3.prone_hold_cave) g_p3.prone_hold_cave->on = 0;
    if (g_p3.prone_rest_cave) g_p3.prone_rest_cave->allow = 0;
    if (g_p3.prone_tree_probe) {
        g_p3.prone_tree_probe->definition = 0;
        g_p3.prone_tree_probe->definition_short = 0;
        g_p3.prone_tree_probe->pose_lock = 0;
        g_p3.prone_tree_probe->pose_table = 0;
        g_p3.prone_tree_probe->aim_pose = 0;
    }

    static constexpr std::uint8_t kTableOrig[11]{0x48, 0x83, 0xB9, 0xA0, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0xD6};
    static constexpr std::uint8_t kPoseOrig[10]{0x49, 0x89, 0xC6, 0xC6, 0x87, 0xCF, 0x00, 0x00, 0x00, 0x01};
    static constexpr std::uint8_t kWalkOrig[9]{0x48, 0x85, 0xC0, 0x0F, 0x84, 0x9E, 0x00, 0x00, 0x00};
    static constexpr std::uint8_t kSelOrig[7]{0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53};
    static constexpr std::uint8_t kHoldOrig[8]{0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x28};
    static constexpr std::uint8_t kPropOrig[6]{0x0F, 0x82, 0xA2, 0x00, 0x00, 0x00};
    static constexpr std::uint8_t kSpotOrig2[2]{0x75, 0x50};
    static constexpr std::uint8_t kNop6[6]{0x90, 0x90, 0x90, 0x90, 0x90, 0x90};
    static constexpr std::uint8_t kNop2[2]{0x90, 0x90};

    if (g_p3.prone_table_hooked) restore_code_p3(base + rva_prone_ctrl_check, g_p3.table_jmp, kTableOrig, 11);
    if (g_p3.prone_pose_hooked) restore_code_p3(base + rva_prone_pose_pick, g_p3.pose_jmp, kPoseOrig, 10);
    if (g_p3.prone_walk_hooked) restore_code_p3(base + rva_prone_walk_site, g_p3.walk_jmp, kWalkOrig, 9);
    if (g_p3.prone_tree_hooked) restore_code_p3(base + rva_prone_selector, g_p3.sel_jmp, kSelOrig, 7);
    g_p3.prone_table_hooked = g_p3.prone_pose_hooked = g_p3.prone_walk_hooked = g_p3.prone_tree_hooked = false;

    if (g_p3.prone_rest_state_hooked) {
        const std::int32_t back = calc_rel32_p3(base + rva_rest_state_call + 5, base + rva_rest_state_tgt);
        restore_code_p3(base + rva_rest_state_call + 1, g_p3.rest_state_patched, &back, 4);
        g_p3.prone_rest_state_hooked = false;
    }
    if (g_p3.prone_rest_spot_patched) {
        restore_code_p3(base + rva_rest_spot + 7, kNop2, kSpotOrig2, 2);
        g_p3.prone_rest_spot_patched = false;
    }
    if (g_p3.prone_rest_prop_patched) {
        restore_code_p3(base + rva_rest_prop, kNop6, kPropOrig, 6);
        g_p3.prone_rest_prop_patched = false;
    }
    for (int i = 0; i < 2; ++i) {
        if (g_p3.prone_rest_chk_hooked[i]) {
            const std::int32_t back = calc_rel32_p3(base + rva_rest_chk[i] + 5, base + rva_rest_chk_tgt[i]);
            restore_code_p3(base + rva_rest_chk[i] + 1, g_p3.rest_chk_patched[i], &back, 4);
            g_p3.prone_rest_chk_hooked[i] = false;
        }
    }
    if (g_p3.prone_rest_hooked && g_p3.prone_rest_cave) {
        const std::uintptr_t rest_slot = base + rva_rest_prompt_table + 8ull * kRestPromptEntry;
        const std::uintptr_t rest_orig = base + rva_rest_prompt_fired;
        const std::uintptr_t ours = reinterpret_cast<std::uintptr_t>(g_p3.prone_rest_cave->fired_code);
        restore_code_p3(rest_slot, &ours, &rest_orig, 8);
        g_p3.prone_rest_hooked = false;
    }
    if (g_p3.prone_hold_hooked) {
        restore_code_p3(base + fn_set_posture_direct.rva, g_p3.hold_jmp, kHoldOrig, 8);
        g_p3.prone_hold_hooked = false;
    }
    if (g_p3.prone_refusal_patched) {
        for (int i = 0; i < 3; ++i) restore_code_p3(base + rva_prone_refusal[i], kNop6, kProneRefusalOrig[i], 6);
        g_p3.prone_refusal_patched = false;
    }
    g_p3.prone_patches_installed = false;
}

inline bool set_prone_engine_stance_p3(std::uintptr_t base, const PlayerToken& me, const GameRef& me_ref, std::uint32_t stance, std::uint32_t motion_state) noexcept {
    if (!g_p3.bind.has_prone_core || !me.player) return false;
    const std::uintptr_t obj = checked_function<std::uintptr_t(*)(std::uint32_t)>(base, v5_world::fn_ped_motion.rva)(me.handle);
    if (plausible_ptr(obj) && mem_writable(obj + 0x14, 8)) {
        auto* slots = reinterpret_cast<volatile std::uint32_t*>(obj + 0x14);
        slots[0] = stance;
        slots[1] = stance;
        int spd_cls = 1;
        if (motion_state == kMotionProneWalk || motion_state == kMotionCrouchWalk || motion_state == kMotionWalk) spd_cls = 2;
        else if (motion_state == kMotionProneRun || motion_state == kMotionCrouchRun || motion_state == kMotionRun) spd_cls = 4;
        checked_function<void(*)(std::uintptr_t, int, float)>(base, fn_prone_req_loco.rva)(me.player, spd_cls, 0.0f);
        return true;
    }
    if (!me_ref.empty()) {
        guarded_ammo_vm(base, nat_force_motion_state, me_ref.a, me_ref.b, static_cast<Cell>(motion_state), 0u, 0u, 0u);
        return true;
    }
    return false;
}

inline void start_prone_transition_p3(const char* dict, const char* clip, std::uint32_t target_state, ULONGLONG now_ms) noexcept {
    g_p3.prone_job = {};
    g_p3.prone_job.active = true;
    g_p3.prone_job.clip = {joaat_lower(dict), joaat_lower(clip)};
    g_p3.prone_job.target_state = target_state;
    g_p3.prone_job.since_ms = now_ms;
}

inline bool is_game_foreground_p3() noexcept {
    DWORD owner = 0;
    const HWND fg = GetForegroundWindow();
    if (!fg) return false;
    GetWindowThreadProcessId(fg, &owner);
    return owner == GetCurrentProcessId();
}

inline void update_prone_raw_key_ages_p3() noexcept {
    if (!g_p3.key_age_init) {
        std::memset(g_p3.key_age, 255, sizeof(g_p3.key_age));
        g_p3.key_age_init = true;
    }
    const bool in_front = is_game_foreground_p3();
    for (int k = 1; k < 256; ++k) {
        const bool down = in_front && ((GetAsyncKeyState(k) & 0x8000) != 0);
        if (!down) g_p3.key_age[k] = 255u;
        else if (g_p3.key_age[k] == 255u) g_p3.key_age[k] = 0u;
        else if (g_p3.key_age[k] < 254u) ++g_p3.key_age[k];
    }
}

inline void learn_prone_crouch_vk_p3() noexcept {
    int best_vk = 0;
    std::uint8_t best_age = 255u;
    for (int k = 1; k < 256; ++k) {
        if (k == VK_LBUTTON || k == VK_RBUTTON || k == VK_MBUTTON) continue;
        // 跳过通用修饰聚合码，优先精确区分左右 Ctrl/Shift/Alt
        if (k == VK_CONTROL || k == VK_SHIFT || k == VK_MENU) continue;
        if (g_p3.key_age[k] <= 4u && g_p3.key_age[k] < best_age) {
            best_vk = k;
            best_age = g_p3.key_age[k];
        }
    }
    if (best_vk != 0) g_p3.learned_crouch_vk = best_vk;
}

inline void trigger_prone_standup_p3(std::uintptr_t base, const PlayerToken& me, const GameRef& me_ref, bool to_standing, ULONGLONG now_ms) noexcept {
    g_p3.prone_active = false;
    g_p3.prone_hold.require_release();
    if (g_p3.prone_hold_cave) g_p3.prone_hold_cave->on = 0;
    const char* dict = to_standing ? "gameplay@locomotion@male_generic@normal@prone@transition@prone_to_on_foot"
                                   : "gameplay@locomotion@male_generic@normal@prone@transition@prone_to_crouch";
    start_prone_transition_p3(dict, "idle_transition", to_standing ? kMotionIdle : kMotionCrouchIdle, now_ms);
    if (!g_p3.bind.has_anim_vm) {
        set_prone_engine_stance_p3(base, me, me_ref, to_standing ? 0u : 1u, to_standing ? kMotionIdle : kMotionCrouchIdle);
        g_p3.prone_job.active = false;
    }
}

inline void step_prone_restored_p3(
    std::uintptr_t base,
    const PlayerToken& me,
    const GameRef& me_ref,
    bool enabled,
    bool is_in_veh,
    bool swimming,
    bool falling,
    bool ragdolling,
    ULONGLONG now_ms) noexcept {
    if (!enabled) {
        if (g_p3.prone_was_on || g_p3.prone_patches_installed || g_p3.prone_active) {
            g_p3.prone_was_on = false;
            if (g_p3.prone_active) {
                set_prone_engine_stance_p3(base, me, me_ref, 0u, kMotionIdle);
                g_p3.prone_active = false;
            }
            if (g_p3.prone_speed_capped && g_p3.bind.has_prone_core && !me_ref.empty()) {
                guarded_ammo_vm(base, nat_clr_max_move_ratio, me_ref.a, me_ref.b);
                g_p3.prone_speed_capped = false;
            }
            g_p3.prone_job.active = false;
            g_p3.prone_hold.reset();
            uninstall_prone_patches_p3(base);
        }
        return;
    }
    g_p3.prone_was_on = true;
    install_prone_patches_p3(base);

    const bool can_prone = !is_in_veh && !swimming && !falling && !ragdolling;
    const std::uintptr_t mot_obj = g_p3.bind.has_posture
        ? checked_function<std::uintptr_t(*)(std::uint32_t)>(base, v5_world::fn_ped_motion.rva)(me.handle) : 0;
    if (mot_obj != g_p3.cached_mot_obj) {
        g_p3.cached_mot_obj = mot_obj;
        g_p3.cached_mot_rw = plausible_ptr(mot_obj) && mem_writable(mot_obj + 0x14, 0x180);
    }
    const bool mot_rw = g_p3.cached_mot_rw;
    std::uint32_t cur_stance = 0u;
    if (mot_rw) {
        const std::uint8_t slot_b = *reinterpret_cast<const std::uint8_t*>(mot_obj + 0x40);
        cur_stance = reinterpret_cast<const std::uint32_t*>(mot_obj + 0x14)[slot_b & 1u];
    }

    // 同步长按蹲伏提示允许位与姿态保持锁
    if (g_p3.prone_rest_cave) {
        g_p3.prone_rest_cave->allow = (!g_p3.prone_active && !g_p3.prone_job.active && can_prone) ? 1u : 0u;
    }
    if (g_p3.prone_hold_cave) {
        g_p3.prone_hold_cave->obj = g_p3.prone_active ? mot_obj : 0;
        g_p3.prone_hold_cave->on = (g_p3.prone_active && plausible_ptr(mot_obj)) ? 1u : 0u;
    }

    // 同步匍匐瞄准树探针与换弹侧锁
    if (g_p3.prone_tree_probe) {
        ProneTreeProbe* tp = g_p3.prone_tree_probe;
        tp->player = me.player;
        if (tp->sel_index != 0u) tp->cur_selector = tp->sel[(tp->sel_index - 1u) & 3u].selector;
        if (g_p3.prone_active) build_prone_aim_defs_p3(base);
        tp->definition = g_p3.prone_active ? g_p3.prone_def_long : 0;
        tp->definition_short = g_p3.prone_active ? g_p3.prone_def_short : 0;
        if (g_p3.prone_table_hooked && !g_p3.prone_rifle_searched && g_p3.prone_active) {
            g_p3.prone_rifle_searched = true;
            g_p3.prone_rifle_table = find_in_rifle_pose_set_p3(base, rva_rifle_pose_table_type, 0x99E25FB1u);
            g_p3.prone_rifle_pose = find_in_rifle_pose_set_p3(base, rva_rifle_pose_type, 0x5C7759F3u);
            if (!g_p3.prone_rifle_table || !g_p3.prone_rifle_pose) g_p3.prone_rifle_table = g_p3.prone_rifle_pose = 0;
        }
        tp->pose_table = g_p3.prone_active ? g_p3.prone_rifle_table : 0;
        tp->aim_pose = g_p3.prone_active ? g_p3.prone_rifle_pose : 0;
        std::uintptr_t req = 0;
        if (g_p3.prone_active && plausible_ptr(mot_obj) && read_game_value(mot_obj + 0x1EB0, req) && plausible_ptr(req)) {
            tp->request = req;
            std::uint32_t wstate = 0;
            if (read_game_value(req + 0xE8, wstate) && (wstate == 0xAE2016C6u || wstate == 0x5DA46B68u)) {
                tp->pose_lock = 1u;
            } else {
                tp->pose_lock = 0u;
            }
        } else {
            tp->pose_lock = 0u;
        }
    }

    // 推进匍匐过渡剪辑任务
    if (g_p3.prone_job.active) {
        const ULONGLONG age = now_ms - g_p3.prone_job.since_ms;
        if (!g_p3.prone_job.started && g_p3.bind.has_anim_vm) {
            guarded_ammo_vm(base, nat_request_anim_dict, static_cast<Cell>(g_p3.prone_job.clip.dict_hash));
            if (guarded_ammo_vm<std::uint8_t>(base, nat_has_anim_dict, static_cast<Cell>(g_p3.prone_job.clip.dict_hash)) != 0) {
                static ScriptedAnimParams s_anim{};
                s_anim = {};
                s_anim.dict = g_p3.prone_job.clip.dict_hash;
                s_anim.clip = g_p3.prone_job.clip.clip_hash;
                s_anim.rate = 0.85f;
                s_anim.weight = 1.0f;
                s_anim.blend_in = 0.0f;
                s_anim.blend_out = 0.25f;
                s_anim.duration_ms = -1;
                s_anim.secondary = 1u;
                s_anim.field50 = -1.0f;
                guarded_ammo_vm(base, nat_play_scripted_anim, me_ref.a, me_ref.b, reinterpret_cast<Cell>(&s_anim));
                g_p3.prone_job.started = true;
                g_p3.prone_job.since_ms = now_ms;
                const std::uint32_t st = g_p3.prone_job.target_state;
                const std::uint32_t stance_id = (st == kMotionProneIdle || st == kMotionProneWalk || st == kMotionProneRun) ? 2u
                    : (st == kMotionCrouchIdle || st == kMotionCrouchWalk || st == kMotionCrouchRun) ? 1u : 0u;
                g_p3.prone_job.switched = set_prone_engine_stance_p3(base, me, me_ref, stance_id, st);
            } else if (age > 2500) {
                const std::uint32_t st = g_p3.prone_job.target_state;
                const std::uint32_t stance_id = (st == kMotionProneIdle || st == kMotionProneWalk || st == kMotionProneRun) ? 2u
                    : (st == kMotionCrouchIdle || st == kMotionCrouchWalk || st == kMotionCrouchRun) ? 1u : 0u;
                set_prone_engine_stance_p3(base, me, me_ref, stance_id, st);
                g_p3.prone_job.active = false;
            }
        } else if (g_p3.prone_job.started && g_p3.bind.has_anim_vm) {
            const float ph = guarded_ammo_vm<float>(base, nat_anim_cur_time, me_ref.a, me_ref.b,
                static_cast<Cell>(g_p3.prone_job.clip.dict_hash), static_cast<Cell>(g_p3.prone_job.clip.clip_hash));
            const bool still_p = guarded_ammo_vm<std::uint8_t>(base, nat_is_playing_anim, me_ref.a, me_ref.b,
                static_cast<Cell>(g_p3.prone_job.clip.dict_hash), static_cast<Cell>(g_p3.prone_job.clip.clip_hash), 3u) != 0;
            if (((!still_p || ph >= 0.96f) && age > 280) || age > 3500) {
                guarded_ammo_vm(base, nat_stop_anim_task, me_ref.a, me_ref.b,
                    static_cast<Cell>(g_p3.prone_job.clip.dict_hash), static_cast<Cell>(g_p3.prone_job.clip.clip_hash), cell(-4.0f));
                guarded_ammo_vm(base, nat_stop_anim_playback, me_ref.a, me_ref.b, 0u, 1u);
                g_p3.prone_job.active = false;
            }
        }
    }

    // 控制输入检测：并行捕获 Rest 钩子与持续 450ms 的 INPUT_DUCK 长按（兼容 TrueKeys 将 Rest 拆到 Backspace 的默认布局）
    update_prone_raw_key_ages_p3();
    const bool duck_down = ctrl_pressed_p3(base, kInputDuck);
    const bool game_duck_tap = duck_down && !g_p3.prev_duck_down;
    g_p3.prev_duck_down = duck_down;
    if (game_duck_tap && !g_p3.prone_active) {
        learn_prone_crouch_vk_p3();
    }
    const bool raw_duck_down = (g_p3.learned_crouch_vk != 0) && (g_p3.key_age[g_p3.learned_crouch_vk] != 255u);
    const bool raw_duck_tap = raw_duck_down && !g_p3.prev_raw_duck_down;
    g_p3.prev_raw_duck_down = raw_duck_down;
    const bool duck_tap = game_duck_tap || (g_p3.prone_active && raw_duck_tap);

    bool rest_fired = false;
    if (g_p3.prone_rest_cave && g_p3.prone_rest_cave->held != 0) {
        g_p3.prone_rest_cave->held = 0;
        rest_fired = true;
    }
    const bool eligible_for_prone = !g_p3.prone_active && !g_p3.prone_job.active && can_prone;
    const bool hold_fired = g_p3.prone_hold.step(rest_fired, duck_down, eligible_for_prone, now_ms);

    if (hold_fired) {
        g_p3.prone_active = true;
        const bool from_crouch = (cur_stance == 1u || g_p3.prev_stance == 1u);
        const char* dict = from_crouch
            ? "gameplay@locomotion@male_generic@normal@prone@transition@crouch_to_prone"
            : "gameplay@locomotion@male_generic@normal@prone@transition@on_foot_to_prone";
        start_prone_transition_p3(dict, "idle_transition", kMotionProneIdle, now_ms);
        if (!g_p3.bind.has_anim_vm) {
            set_prone_engine_stance_p3(base, me, me_ref, 2u, kMotionProneIdle);
            g_p3.prone_job.active = false;
        }
    }
    g_p3.prev_stance = cur_stance;

    if (g_p3.prone_active && !g_p3.prone_job.active) {
        // 稳定姿态双槽，防止换弹切回站立动作
        if (mot_rw) {
            auto* slots = reinterpret_cast<std::uint32_t*>(mot_obj + 0x14);
            if ((slots[0] == 2u || slots[1] == 2u) && (slots[0] != 2u || slots[1] != 2u || *reinterpret_cast<std::uint8_t*>(mot_obj + 0x40) != 0u)) {
                slots[0] = 2u; slots[1] = 2u; *reinterpret_cast<std::uint8_t*>(mot_obj + 0x40) = 0u;
            }
        }

        // 安全起身守卫：高倍狙击镜 ADS（FOV < 28°）或第一人称瞄准（view_mode == 2）时自动平滑起身并上报事件 6
        const bool aiming = esp_v1::detect_player_aiming_firearm(base, me.player, me_ref) || ctrl_pressed_p3(base, kInputAim);
        const std::uint32_t vm_mode = read_cam_view_mode_p3(base);
        const float fov_deg = read_final_cam_fov_p3(base);
        if (should_trigger_prone_safety_standup(true, aiming, vm_mode, fov_deg)) {
            trigger_prone_standup_p3(base, me, me_ref, true, now_ms);
            emit_event_p3(kEvtProneStandup);
            return;
        }

        if (ctrl_just_pressed_p3(base, kInputJump)) {
            trigger_prone_standup_p3(base, me, me_ref, true, now_ms);
            return;
        }
        if (duck_tap) {
            trigger_prone_standup_p3(base, me, me_ref, false, now_ms);
            return;
        }
        if (!can_prone || cur_stance != 2u) {
            g_p3.prone_active = false;
            if (g_p3.prone_hold_cave) g_p3.prone_hold_cave->on = 0;
        }
    }

    // 限制匍匐移动上限至 2.0 防止冲刺滑步，退出时立即清除
    if (g_p3.bind.has_prone_core && !me_ref.empty()) {
        if (g_p3.prone_active || g_p3.prone_job.active) {
            guarded_ammo_vm(base, nat_set_max_move_ratio, me_ref.a, me_ref.b, cell(2.0f));
            g_p3.prone_speed_capped = true;
        } else if (g_p3.prone_speed_capped) {
            guarded_ammo_vm(base, nat_clr_max_move_ratio, me_ref.a, me_ref.b);
            g_p3.prone_speed_capped = false;
        }
    }
}

// --- 10.4 TLOU2 八向定向移动（零钩子、零 VirtualProtect） ---

inline void release_dir_move_handles_p3(std::uintptr_t base, const PlayerToken& me) noexcept {
    if (!g_p3.bind.has_dir_move) return;
    const auto clr = checked_function<void(*)(MotionGraphBoolHandle*)>(base, fn_clear_mg_param.rva);
    if (g_mg_force_strafe.entry != 0 || g_mg_force_strafe.state == 1u) clr(&g_mg_force_strafe);
    if (g_mg_strafe_facing.entry != 0 || g_mg_strafe_facing.state == 1u) clr(&g_mg_strafe_facing);
    g_mg_force_strafe = {0, 0, 0, 2u};
    g_mg_strafe_facing = {0, 0, 0, 2u};
    g_p3.dir_handles_bound = false;

    if (me.handle) {
        const std::uintptr_t c37 = checked_function<std::uintptr_t(*)(std::uint32_t)>(base, fn_get_ped_flags_comp.rva)(me.handle);
        if (plausible_ptr(c37) && mem_writable(c37 + 0x0E6D, 1)) {
            *reinterpret_cast<std::uint8_t*>(c37 + 0x0E6D) &= static_cast<std::uint8_t>(~0x40u);
        }
        const std::uintptr_t post = checked_function<std::uintptr_t(*)(std::uint32_t)>(base, v5_world::fn_ped_motion.rva)(me.handle);
        if (plausible_ptr(post)) {
            if (mem_writable(post + 0x0173, 1)) {
                *reinterpret_cast<std::uint8_t*>(post + 0x0173) &= static_cast<std::uint8_t>(~0x20u);
            }
            checked_function<void(*)(std::uintptr_t)>(base, fn_posture_sync_strafe.rva)(post);
        }
    }
}

inline void step_dir_movement_p3(
    std::uintptr_t base,
    const PlayerToken& me,
    const GameRef& me_ref,
    bool flag_on,
    bool toggle_pulse,
    bool is_in_veh,
    bool swimming,
    bool ragdolling) noexcept {
    const bool aiming = esp_v1::detect_player_aiming_firearm(base, me.player, me_ref) || ctrl_pressed_p3(base, kInputAim);
    const bool sprinting = ctrl_pressed_p3(base, kInputSprint);
    const bool blocked = is_in_veh || swimming || ragdolling || aiming || sprinting ||
                         g_p3.prone_active ||
                         guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, me_ref.a, me_ref.b, 1u) != 0;
    const bool engaged = g_p3.dir_move.evaluate(flag_on, toggle_pulse, blocked);
    if (!g_p3.bind.has_dir_move) return;

    if (!engaged) {
        if (g_p3.dir_handles_bound) release_dir_move_handles_p3(base, me);
        return;
    }

    const auto bind_mg = checked_function<void(*)(MotionGraphBoolHandle*, std::uint32_t, std::uintptr_t)>(base, fn_bind_mg_param.rva);
    const auto set_mg = checked_function<void(*)(MotionGraphBoolHandle*, const std::uint8_t*)>(base, fn_set_mg_bool.rva);
    const auto clr_mg = checked_function<void(*)(MotionGraphBoolHandle*)>(base, fn_clear_mg_param.rva);
    const std::uint8_t one = 1u;

    if (!g_mg_force_strafe.is_bound_to(me.player, kMgParamForceStrafe)) {
        if (g_mg_force_strafe.entry != 0 || g_mg_force_strafe.state == 1u) clr_mg(&g_mg_force_strafe);
        g_mg_force_strafe = {0, 0, 0, 2u};
        bind_mg(&g_mg_force_strafe, kMgParamForceStrafe, me.player);
    }
    set_mg(&g_mg_force_strafe, &one);

    if (!g_mg_strafe_facing.is_bound_to(me.player, kMgParamStrafeFacing)) {
        if (g_mg_strafe_facing.entry != 0 || g_mg_strafe_facing.state == 1u) clr_mg(&g_mg_strafe_facing);
        g_mg_strafe_facing = {0, 0, 0, 2u};
        bind_mg(&g_mg_strafe_facing, kMgParamStrafeFacing, me.player);
    }
    set_mg(&g_mg_strafe_facing, &one);
    g_p3.dir_handles_bound = true;

    const std::uintptr_t c37 = checked_function<std::uintptr_t(*)(std::uint32_t)>(base, fn_get_ped_flags_comp.rva)(me.handle);
    if (c37 != g_p3.cached_c37_obj) {
        g_p3.cached_c37_obj = c37;
        g_p3.cached_c37_w = plausible_ptr(c37) && mem_writable(c37 + 0x0E6D, 1);
    }
    if (g_p3.cached_c37_w) {
        *reinterpret_cast<std::uint8_t*>(c37 + 0x0E6D) |= 0x40u;
    }
    const std::uintptr_t post = checked_function<std::uintptr_t(*)(std::uint32_t)>(base, v5_world::fn_ped_motion.rva)(me.handle);
    if (post != g_p3.cached_mot_obj) {
        g_p3.cached_mot_obj = post;
        g_p3.cached_mot_rw = plausible_ptr(post) && mem_writable(post + 0x14, 0x180);
    }
    if (g_p3.cached_mot_rw) {
        *reinterpret_cast<std::uint8_t*>(post + 0x0173) |= 0x20u;
        checked_function<void(*)(std::uintptr_t)>(base, fn_posture_sync_strafe.rva)(post);
        if (esp_v1::bind_state.has_final_cam) {
            const Position cam_rot = guarded_ammo_vm<noclip_detail::Vector>(base, esp_v1::final_cam_rot, 2u).value;
            if (std::isfinite(cam_rot.z)) {
                DesiredHeadingDesc desc{};
                desc.blend = 0.5f;
                desc.mode = 2u;
                checked_function<void(*)(DesiredHeadingDesc*, float)>(base, fn_desired_heading_yaw.rva)(&desc, wrap_pi(cam_rot.z));
                checked_function<void(*)(std::uintptr_t, const DesiredHeadingDesc*)>(base, fn_posture_set_facing.rva)(post, &desc);
            }
        }
    }
}

// --- 10.5 Classic Euphoria Highfall 高空坠落布娃娃（零内联钩子） ---

inline bool is_parachute_open_p3(std::uintptr_t base, std::uint32_t ecs_id) noexcept {
    if (!g_p3.bind.has_chute || !ecs_id) return false;
    const std::uintptr_t comp = checked_function<std::uintptr_t(*)(std::uint32_t)>(base, fn_chute_comp.rva)(ecs_id);
    if (!plausible_ptr(comp)) return false;
    std::uint8_t flags = 0;
    std::uintptr_t obj = 0;
    return read_game_value(comp + 0x11, flags) && ((flags & 0x08u) != 0) &&
           read_game_value(comp + 0x8E8, obj) && obj != 0;
}

inline void step_euphoria_highfall_p3(
    std::uintptr_t base,
    const PlayerToken& me,
    const GameRef& me_ref,
    Position here,
    bool enabled,
    bool is_in_veh,
    bool swimming,
    bool ragdolling,
    ULONGLONG now_ms) noexcept {
    if (!enabled) {
        if (g_p3.euphoria_was_on) {
            g_p3.euphoria_was_on = false;
            g_p3.highfall.reset(here.z);
            g_p3.euphoria_active_until_ms = 0;
        }
        return;
    }
    g_p3.euphoria_was_on = true;
    if (g_p3.dive.state != kDiveIdle) {
        g_p3.highfall.reset(here.z);
        return;
    }

    const Vec3 vel = read_ped_vel_p3(base, me.handle);
    const bool alive = guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, me_ref.a, me_ref.b, 1u) == 0;
    float wz = -1000.0f;
    const bool in_water = swimming || (read_water_height_p3(base, here, wz) && here.z <= wz + 1.5f);
    const bool chute = is_parachute_open_p3(base, me.handle);

    const NormalRayHit gh = ray_probe_with_normal_p3(base, {here.x, here.y, here.z + 0.25f}, {here.x, here.y, here.z - 18.0f}, 15u, me_ref);
    const float clr = gh.hit ? (here.z - gh.pos.z > 0.0f ? here.z - gh.pos.z : 0.0f) : 99.0f;

    float drop_m = 0.0f;
    if (g_p3.highfall.step(here.z, vel.z, gh.hit, clr, alive, is_in_veh, in_water, ragdolling, chute, now_ms, drop_m)) {
        if (trigger_nm_task439_p3(base, me.handle, me_ref, 2500, 0x48u, true)) {
            set_ped_vel_p3(base, me.handle, vel);
            const Vec3 ang = compute_tumble_angvel(vel, read_ped_heading_rad_p3(me.player), g_p3.highfall.seed_counter);
            set_ped_angvel_p3(base, me.handle, ang);
            g_p3.euphoria_active_until_ms = now_ms + 3000;
            emit_event_p3(kEvtHighfall);
        }
    }
}

// --- 10.6 Ragdoll On Demand 随时布娃娃娱乐特技（短时让位 No-Ragdoll） ---

inline void step_ragdoll_demand_p3(
    std::uintptr_t base,
    const PlayerToken& me,
    const GameRef& me_ref,
    Position here,
    bool enabled,
    std::uint32_t ragdoll_mode,
    bool trigger_pulse,
    bool is_in_veh,
    bool swimming,
    bool ragdolling,
    ULONGLONG now_ms) noexcept {
    if (!enabled) {
        if (g_p3.ragdoll_was_on) {
            g_p3.ragdoll_was_on = false;
            g_p3.ragdoll_yield_until_ms = 0;
            g_p3.ragdoll_sustain_until_ms = 0;
        }
        return;
    }
    g_p3.ragdoll_was_on = true;

    if (is_in_veh || swimming) {
        g_p3.ragdoll_yield_until_ms = 0;
        g_p3.ragdoll_sustain_until_ms = 0;
        return;
    }

    // 帧 1~2 维持冲量，防止 RAGE 初始化 NM 身体时吞掉首帧速度
    if (g_p3.ragdoll_sustain_until_ms > now_ms) {
        set_ped_vel_p3(base, me.handle, g_p3.ragdoll_sustain_vel);
    }

    if (!trigger_pulse) return;
    if (g_p3.dive.state != kDiveIdle || g_p3.hostage.is_active()) return;

    // 临时解除防倒地标志并拉高 ragdoll_yield_active 窗口，确保 No-Ragdoll 平滑让位
    if (esp_cyberware::cw_bind.has_ragdoll) {
        checked_function<void(*)(std::uintptr_t, std::uint8_t)>(base, esp_cyberware::fn_set_ped_can_ragdoll_direct.rva)(me.player, 1u);
    }
    g_p3.ragdoll_yield_until_ms = now_ms + 3200;

    Vec3 pr{}, pf{}, pu{};
    read_ped_basis_p3(me.player, pr, pf, pu);
    const Vec3 cur_vel = read_ped_vel_p3(base, me.handle);
    const NormalRayHit gh = ray_probe_with_normal_p3(base, {here.x, here.y, here.z + 0.15f}, {here.x, here.y, here.z - 6.0f}, 15u, me_ref);
    const bool midair = !gh.hit || (here.z - gh.pos.z) >= 1.14f || std::fabs(cur_vel.z) > 0.6f;
    ++g_p3.ragdoll_sign_flip;
    const float sign = (g_p3.ragdoll_sign_flip & 1u) ? 1.0f : -1.0f;
    const std::uint32_t mode = (ragdoll_mode >= 1u && ragdoll_mode <= 4u) ? ragdoll_mode : 1u;
    const RagdollImpulse imp = compute_ragdoll_impulse(mode, pr, pf, cur_vel, midair, sign);

    bool activated = false;
    if (imp.prefer_fall_over && g_p3.bind.has_fall_over_vm) {
        guarded_ammo_vm(base, nat_task_fall_over, me_ref.a, me_ref.b);
        activated = true;
    }
    if (!activated) {
        activated = trigger_nm_task439_p3(base, me.handle, me_ref, 3000, imp.timer_flags, false);
    }
    if (!activated && g_p3.bind.has_fall_over_vm) {
        guarded_ammo_vm(base, nat_task_fall_over, me_ref.a, me_ref.b);
        activated = true;
    }
    if (activated) {
        if (g_p3.bind.has_tasks_vm) guarded_ammo_vm(base, nat_activate_physics, me_ref.a, me_ref.b);
        set_ped_vel_p3(base, me.handle, imp.lin_vel);
        set_ped_angvel_p3(base, me.handle, imp.ang_vel);
        if (imp.has_foot_kick && g_p3.bind.has_tasks_vm) {
            Cell fc[2]{}, oc[2]{};
            const Position fpos{imp.foot_kick_force.x, imp.foot_kick_force.y, imp.foot_kick_force.z};
            const Position opos{imp.foot_kick_offset.x, imp.foot_kick_offset.y, imp.foot_kick_offset.z};
            std::memcpy(fc, &fpos, sizeof(fpos));
            std::memcpy(oc, &opos, sizeof(opos));
            guarded_ammo_vm(base, nat_apply_force, me_ref.a, me_ref.b, 1u, fc[0], fc[1], oc[0], oc[1], 0u, 0u, 0u, 0u, 0u, 1u);
        }
        g_p3.ragdoll_sustain_vel = imp.sustain_vel;
        g_p3.ragdoll_sustain_until_ms = now_ms + 48;
        emit_event_p3(kEvtRagdoll);
    }
    (void)ragdolling;
}

// ============================================================================
// 11. 脚本线程主帧步进（tick_locked）
// ============================================================================

inline int tick_locked(
    std::uintptr_t base,
    std::uint32_t flags,
    std::uint32_t /*dive_slomo_mode*/,
    std::uint32_t ragdoll_mode,
    std::uint32_t action_bits,
    V5Phase3StatusOut& out) noexcept {
    if (guarded_ammo_vm<std::int32_t>(base, network_script) ||
        guarded_ammo_vm<std::int32_t>(base, script_id) <= 0 ||
        guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::switching_player)) {
        return 0;
    }
    const auto cur_frame = guarded_ammo_vm<std::uint32_t>(base, frame_count);
    if (should_skip_same_frame_p3(cur_frame, g_p3.last_game_frame, flags, g_p3.last_tick_flags, action_bits)) {
        return 0;
    }
    const PlayerToken me = player_token(base);
    if (!me.player || valid_ped(base, me.handle) != me.player) return 0;
    Position here{};
    if (!police_v24::read_position(me.player, here)) return 0;
    const GameRef me_ref = player(base);
    if (me_ref.empty()) return 0;
    g_p3.last_game_frame = cur_frame;
    g_p3.last_tick_flags = flags;

    const ULONGLONG now_ms = GetTickCount64();

    const bool hostage_on = (flags & kFlagHostageShield) != 0;
    const bool prone_on = (flags & kFlagProneRestored) != 0;
    const bool dir_on = (flags & kFlagDirMovement) != 0;
    const bool euphoria_on = (flags & kFlagEuphoriaHighfall) != 0;
    const bool ragdoll_on = (flags & kFlagRagdollDemand) != 0;
    const bool any_move = hostage_on || prone_on || dir_on || euphoria_on || ragdoll_on;

    // 仅在人质肉盾启用时挂接骨骼钩子（关闭时 100% 还原原版字节）
    ensure_skel_hooks_p3(base, hostage_on, false);

    const bool in_veh = any_move && esp_v1::bind_state.has_vehicle && (police_v24::occupied_vehicle(base, me_ref) != 0);
    const bool swimming = any_move && g_p3.bind.has_controls_vm &&
        (guarded_ammo_vm<std::uint8_t>(base, nat_is_swimming, me_ref.a, me_ref.b) != 0);
    const bool falling = prone_on && g_p3.bind.has_controls_vm &&
        (guarded_ammo_vm<std::uint8_t>(base, nat_is_falling, me_ref.a, me_ref.b) != 0);
    const bool ragdolling = (prone_on || dir_on || euphoria_on) &&
        (is_ped_in_nm_ragdoll_p3(base, me.handle) ||
         (g_p3.bind.has_controls_vm && (guarded_ammo_vm<std::uint8_t>(base, nat_is_ragdoll, me_ref.a, me_ref.b) != 0)));

    // 1. 人质肉盾
    step_hostage_shield_p3(base, me, me_ref, here, hostage_on,
                           (action_bits & kActHostageGrabOrRelease) != 0,
                           (action_bits & kActHostageThrow) != 0,
                           (action_bits & kActHostageKo) != 0,
                           (action_bits & kActHostageExecute) != 0,
                           in_veh, swimming, now_ms);

    // 2. Prone Restored（含狙击镜/第一人称安全起身守卫）
    step_prone_restored_p3(base, me, me_ref, prone_on, in_veh, swimming, falling, ragdolling, now_ms);

    // 3. TLOU2 八向定向移动（纯原生句柄，零钩子）
    step_dir_movement_p3(base, me, me_ref, dir_on, (action_bits & kActToggleDirMove) != 0, in_veh, swimming, ragdolling);

    // 4. Classic Euphoria Highfall（零内联钩子）
    step_euphoria_highfall_p3(base, me, me_ref, here, euphoria_on, in_veh, swimming, ragdolling, now_ms);

    // 5. Ragdoll On Demand（短时让位 No-Ragdoll）
    step_ragdoll_demand_p3(base, me, me_ref, here, ragdoll_on, ragdoll_mode,
                           (action_bits & kActTriggerRagdoll) != 0, in_veh, swimming, ragdolling, now_ms);

    // 填充 64 字节冻结 C ABI 输出
    out.dive_active = 0u;
    out.dive_slomo_active = 0u;
    out.hostage_active = g_p3.hostage.is_active() ? 1u : 0u;
    out.hostage_hesitating_enemies = g_p3.hostage.is_holding() ? g_p3.hesitating_count : 0u;
    out.prone_active = g_p3.prone_active ? 1u : 0u;
    out.dir_move_active = g_p3.dir_move.engaged ? 1u : 0u;
    out.euphoria_active = (g_p3.euphoria_active_until_ms > now_ms || (euphoria_on && ragdolling && g_p3.highfall.triggered)) ? 1u : 0u;
    out.ragdoll_yield_active = (g_p3.ragdoll_yield_until_ms > now_ms) ? 1u : 0u;
    out.dive_iframe_rem_sec = 0.0f;
    out.dive_timescale = 1.0f;
    out.hostage_handle = g_p3.hostage.handle;
    out.hostage_is_law = g_p3.hostage.is_law;
    out.hostage_hp_pct = g_p3.hostage.hp_pct;
    out.last_event_code = g_p3.last_event_code;
    out.pad0 = 0u;
    out.event_seq = g_p3.event_seq;
    std::memcpy(out.hostage_label, g_p3.hostage.label, sizeof(out.hostage_label));
    return 1;
}

}  // namespace v5_phase3

// ============================================================================
// 12. 导出 C ABI：脚本线程步进入口与无依赖核心单元测试
// ============================================================================

extern "C" int mandy_v5_p3_tick(
    std::uintptr_t base,
    std::uint32_t flags,
    std::uint32_t dive_slomo_mode,
    std::uint32_t ragdoll_mode,
    std::uint32_t action_bits,
    v5_phase3::V5Phase3StatusOut* out) noexcept {
    if (!base || !out || script.disabled || !ammo_lock_usable()) return 0;
    *out = {};
    if (!esp_v1::ensure_bound(base)) return 0;
    esp_cyberware::ensure_cyber_bound(base);
    v5_phase3::ensure_p3_bound(base);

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
            return v5_phase3::tick_locked(base, flags, dive_slomo_mode, ragdoll_mode, action_bits, *out);
        });
        if (script.base != base) script.ammo_tls_displacement = prev_tls;
        return rc;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return -1;
    }
}

extern "C" int mandy_v5_p3_test() noexcept {
    using namespace v5_phase3;

    // 1. 冻结 ABI 结构体体积与同帧去重守卫校验
    if (sizeof(V5Phase3StatusOut) != 64) return __LINE__;
    if (sizeof(MotionGraphBoolHandle) != 24 || sizeof(DesiredHeadingDesc) != 32 || sizeof(TransformV) != 48) return __LINE__;
    if (!should_skip_same_frame_p3(120u, 120u, kFlagProneRestored | kFlagDirMovement, kFlagProneRestored | kFlagDirMovement, 0u)) return __LINE__;
    if (should_skip_same_frame_p3(121u, 120u, kFlagProneRestored, kFlagProneRestored, 0u)) return __LINE__;
    if (should_skip_same_frame_p3(120u, 120u, 0u, kFlagProneRestored, 0u)) return __LINE__;
    if (should_skip_same_frame_p3(120u, 120u, kFlagHostageShield, kFlagHostageShield, kActHostageGrabOrRelease)) return __LINE__;
    if (should_skip_same_frame_p3(0u, 0u, kFlagProneRestored, kFlagProneRestored, 0u)) return __LINE__;

    // 2. Max Payne 飞扑与翻滚状态机 + 0.35s 无敌帧 + 子弹时间平滑恢复 1.0x + 防穿墙夹紧
    if (std::fabs(dive_slomo_target_scale(0u) - 1.00f) > 1e-4f) return __LINE__;
    if (std::fabs(dive_slomo_target_scale(1u) - 0.50f) > 1e-4f) return __LINE__;
    if (std::fabs(dive_slomo_target_scale(2u) - 0.35f) > 1e-4f) return __LINE__;

    DiveMachine dm{};
    dm.reset_immediate();
    if (!dm.start(1000, false, 2u, {0.0f, 1.0f, 0.0f}, {-1.0f, 0.0f, 0.0f}, 0.96f)) return __LINE__;
    if (dm.state != kDiveAirborne || std::fabs(dm.cur_timescale - 0.35f) > 1e-4f) return __LINE__;
    if (std::fabs(dm.iframe_rem_sec - 0.35f) > 1e-4f) return __LINE__;
    dm.step(1200, false, false);
    if (std::fabs(dm.iframe_rem_sec - 0.15f) > 1e-3f) return __LINE__;
    dm.step(1400, false, false);
    if (dm.iframe_rem_sec != 0.0f) return __LINE__;
    // 落地进入 ProneRecover 并启动 240ms 平滑恢复至 1.0x
    dm.notify_landed(1450);
    if (dm.state != kDiveProneRecover || dm.standup_phase || !dm.slomo_ramping_out) return __LINE__;
    dm.step(1570, false, false); // 中途恢复：介于 0.35 与 1.0 之间
    if (!(dm.cur_timescale > 0.36f && dm.cur_timescale < 0.99f)) return __LINE__;
    dm.step(1710, false, false); // >240ms 后精确回到 1.0x
    if (std::fabs(dm.cur_timescale - 1.0f) > 1e-4f || dm.slomo_ramping_out) return __LINE__;
    // 超过宽限期且推动移动键 -> 平滑起身 -> 回到 Idle
    dm.step(1820, true, false);
    if (!dm.standup_phase) return __LINE__;
    dm.step(2250, false, false);
    if (dm.state != kDiveIdle || std::fabs(dm.cur_timescale - 1.0f) > 1e-4f) return __LINE__;

    // 360° 翻滚模式 + 障碍物防穿墙夹紧测试
    if (!dm.start(3000, true, 1u, {1.0f, 0.0f, 0.0f}, {0.0f, 1.0f, 0.0f}, 0.96f)) return __LINE__;
    if (dm.state != kDiveRolling || std::fabs(dm.cur_timescale - 0.50f) > 1e-4f) return __LINE__;
    dm.abort(3100);
    if (dm.state != kDiveIdle || std::fabs(dm.cur_timescale - 1.0f) > 1e-4f) return __LINE__;
    bool wall_blk = false;
    const float clamped_step = clamp_step_for_obstacle(0.50f, true, 0.60f, wall_blk);
    if (!wall_blk || std::fabs(clamped_step - 0.15f) > 1e-4f) return __LINE__;
    const float zero_step = clamp_step_for_obstacle(0.50f, true, 0.40f, wall_blk);
    if (!wall_blk || zero_step != 0.0f) return __LINE__;

    // 3. 人质肉盾状态机 + 自动格挡互斥契约 + 伤害吸收 + 非致命击晕底线 + 2 骨骼 IK 骨长守恒
    HostageMachine hm{};
    if (!hm.grab(0x00060012u, true, 100u, true, true, "Law Officer", 5000)) return __LINE__;
    if (!hm.is_active() || !hm.is_holding() || hm.is_law != 1u) return __LINE__;
    V5Phase3StatusOut st_out{};
    st_out.hostage_active = hm.is_active() ? 1u : 0u;
    if (!should_suppress_auto_parry(st_out)) return __LINE__;
    const ShieldTransfer tr = compute_shield_damage_transfer(20.0f, true, true);
    if (!tr.active || std::fabs(tr.restore_player_hp - 13.0f) > 1e-3f || tr.hostage_damage != 11) return __LINE__;
    // 非致命击晕必须至少保留 15 HP
    if (compute_knockout_damage(100) != 55 || compute_knockout_damage(30) != 15 || compute_knockout_damage(15) != 0) return __LINE__;
    if (!hm.start_finisher(HostagePhase::FinExec, 5500) || !hm.is_active()) return __LINE__;
    hm.clear(5800);
    st_out.hostage_active = hm.is_active() ? 1u : 0u;
    if (should_suppress_auto_parry(st_out) || hm.can_grab(5900)) return __LINE__;
    if (!hm.can_grab(6050)) return __LINE__;

    const TwoBoneIkSol ik = solve_two_bone_ik({-0.18f, 0.0f, 0.48f}, {0.08f, 0.36f, 0.42f}, {-0.45f, 0.18f, 0.28f}, 0.30f, 0.27f);
    if (!ik.valid) return __LINE__;
    if (std::fabs(vec3_len(vec3_sub(ik.elbow, {-0.18f, 0.0f, 0.48f})) - 0.30f) > 1e-3f) return __LINE__;
    if (std::fabs(vec3_len(vec3_sub(ik.hand, ik.elbow)) - 0.27f) > 1e-3f) return __LINE__;

    // 合成 crSkeleton 缓冲区 2 骨骼 IK + 子骨骼（手指）传播校验
    {
        constexpr std::size_t kAct = 4;
        alignas(16) std::uint8_t skel_buf[(2 * kAct + 1) * kTransformVSize + kAct * 2]{};
        auto* locs = reinterpret_cast<TransformV*>(skel_buf);
        auto* objs = reinterpret_cast<TransformV*>(skel_buf + (kAct + 1) * kTransformVSize);
        auto* b2s = reinterpret_cast<std::int16_t*>(skel_buf + (2 * kAct + 1) * kTransformVSize);
        for (std::size_t i = 0; i < kAct; ++i) {
            b2s[i] = static_cast<std::int16_t>(i);
            locs[i] = {{0.0f, 0.0f, 0.0f, 1.0f}, {0.0f, 0.0f, 0.0f, 0.0f}, {1.0f, 1.0f, 1.0f, 0.0f}};
            objs[i] = {{0.0f, 0.0f, 0.0f, 1.0f}, {0.0f, 0.0f, 0.0f, 0.0f}, {1.0f, 1.0f, 1.0f, 0.0f}};
        }
        // 0=上臂(-0.18,0,0.48), 1=前臂(局部+0.30沿-Z), 2=手掌(局部+0.27沿-Z), 3=手指(局部+0.08沿+Y)
        objs[0].trans[0] = -0.18f; objs[0].trans[1] = 0.0f; objs[0].trans[2] = 0.48f;
        locs[1].trans[2] = -0.30f;
        objs[1] = transform_compose(objs[0], locs[1]);
        locs[2].trans[2] = -0.27f;
        objs[2] = transform_compose(objs[1], locs[2]);
        locs[3].trans[1] = 0.08f;
        objs[3] = transform_compose(objs[2], locs[3]);
        const std::int16_t parents[4]{-1, 0, 1, 2};
        if (!apply_arm_ik_buffer_p3(reinterpret_cast<std::uintptr_t>(skel_buf), kAct, kAct, parents, kAct, 0, 1, 2,
                                    {0.08f, 0.36f, 0.42f}, {-0.45f, 0.18f, 0.28f}, 1.0f, false)) {
            return __LINE__;
        }
        const Vec3 sh{objs[0].trans[0], objs[0].trans[1], objs[0].trans[2]};
        const Vec3 el{objs[1].trans[0], objs[1].trans[1], objs[1].trans[2]};
        const Vec3 ha{objs[2].trans[0], objs[2].trans[1], objs[2].trans[2]};
        const Vec3 fi{objs[3].trans[0], objs[3].trans[1], objs[3].trans[2]};
        if (std::fabs(vec3_len(vec3_sub(el, sh)) - 0.30f) > 1e-3f) return __LINE__;
        if (std::fabs(vec3_len(vec3_sub(ha, el)) - 0.27f) > 1e-3f) return __LINE__;
        if (std::fabs(vec3_len(vec3_sub(fi, ha)) - 0.08f) > 1e-3f) return __LINE__;
    }

    // 飞扑四向与 360° 翻身角校验
    bool is_back = false;
    const Vec3 d_fwd = compute_dive_dir_from_input(0.0f, 0.0f, -1.0f, is_back);
    if (is_back || d_fwd.y < 0.9f) return __LINE__;
    const Vec3 d_back = compute_dive_dir_from_input(0.0f, 0.0f, 1.0f, is_back);
    if (!is_back || d_back.y > -0.9f) return __LINE__;
    const float roll_fwd = compute_target_body_roll({-1.0f, 0.0f, 0.0f}, {0.0f, 1.0f, 0.0f});
    const float roll_back = compute_target_body_roll({-1.0f, 0.0f, 0.0f}, {0.0f, -1.0f, 0.0f});
    if (std::fabs(roll_fwd) > 1e-3f || std::fabs(std::fabs(roll_back) - kPi) > 1e-3f) return __LINE__;

    // 投掷速度与枪决射线几何校验
    const Vec3 tv = compute_throw_velocity({0.0f, 1.0f, 0.0f}, {0.0f, 2.0f, 0.0f});
    if (tv.y < 12.0f || tv.z < 3.0f) return __LINE__;
    Vec3 g_from{}, g_to{}, g_dir{};
    compute_gun_execute_ray({0.1f, 0.2f, 1.5f}, {0.0f, 0.5f, 1.6f}, {0.0f, 1.0f, 0.0f}, g_from, g_to, g_dir);
    if (std::fabs(vec3_len(vec3_sub(g_to, g_from)) - 1.05f) > 1e-3f) return __LINE__;

    // 4. Prone Restored 安全起身守卫与长按下蹲触发器验证（含 TrueKeys 拆分 Rest 时的并行长按回归）
    if (should_trigger_prone_safety_standup(false, true, kCamViewModeFirstPerson, 15.0f)) return __LINE__;
    if (should_trigger_prone_safety_standup(true, false, kCamViewModeFirstPerson, 15.0f)) return __LINE__;
    if (should_trigger_prone_safety_standup(true, true, 0u, 50.0f)) return __LINE__;
    if (!should_trigger_prone_safety_standup(true, true, 0u, 18.5f)) return __LINE__;
    if (!should_trigger_prone_safety_standup(true, true, kCamViewModeFirstPerson, 55.0f)) return __LINE__;
    {
        ProneHoldDetector ph{};
        // 持续按住 INPUT_DUCK 满 450ms 时即使 rest_fired == false 也必须触发（TrueKeys 回归）
        if (ph.step(false, true, true, 1000)) return __LINE__;
        if (ph.step(false, true, true, 1449)) return __LINE__;
        if (!ph.step(false, true, true, 1450)) return __LINE__;
        // 未松开前不得重复触发
        if (ph.step(false, true, true, 2500)) return __LINE__;
        // 松开后重新计时
        if (ph.step(false, false, true, 2600)) return __LINE__;
        if (ph.step(false, true, true, 2700)) return __LINE__;
        if (!ph.step(false, true, true, 3150)) return __LINE__;
        // Rest 钩子命中时立即触发且要求松手防重入
        ph.reset();
        if (!ph.step(true, true, true, 4000)) return __LINE__;
        if (ph.step(false, true, true, 4800)) return __LINE__;
        // 起身后 require_release 阻止按住下蹲立刻再趴下
        ph.require_release();
        if (ph.step(false, true, true, 5500)) return __LINE__;
        if (ph.step(false, false, true, 5600)) return __LINE__;
        // 不可趴地时清零计时
        if (ph.step(false, true, true, 6000)) return __LINE__;
        if (ph.step(false, true, false, 6300)) return __LINE__;
        if (ph.step(false, true, true, 6500)) return __LINE__;
        if (!ph.step(false, true, true, 6950)) return __LINE__;
    }

    // 5. TLOU2 八向定向移动开关与自动让位状态机
    DirMoveMachine dir{};
    if (dir.evaluate(false, false, false)) return __LINE__;
    if (!dir.evaluate(true, false, false)) return __LINE__;
    if (dir.evaluate(true, false, true)) return __LINE__;   // 奔跑/瞄准/飞扑时自动让位
    if (!dir.evaluate(true, false, false)) return __LINE__; // 条件解除后自动恢复
    if (dir.evaluate(true, true, false)) return __LINE__;   // toggle 脉冲关闭
    if (!dir.evaluate(true, true, false)) return __LINE__;  // 再次 toggle 脉冲开启

    // 6. Classic Euphoria Highfall 坠落触发与降落伞/着地复位验证
    HighfallTracker hf{};
    float drop = 0.0f;
    hf.reset(20.0f);
    // 站地重置
    if (hf.step(20.0f, 0.0f, true, 0.5f, true, false, false, false, false, 1000, drop)) return __LINE__;
    // 跳崖下落未达阈值
    if (hf.step(18.5f, -4.0f, true, 12.0f, true, false, false, false, false, 1200, drop)) return __LINE__;
    // 开伞时立即保护不触发
    if (hf.step(14.0f, -11.0f, true, 10.0f, true, false, false, false, true, 1400, drop)) return __LINE__;
    // 无伞坠落超过 3.5m 且离地 >= 1.1m -> 触发 CTaskNMHighFall
    hf.step(25.0f, -1.0f, true, 18.0f, true, false, false, false, false, 2000, drop);
    if (!hf.step(21.0f, -6.5f, true, 14.0f, true, false, false, false, false, 2400, drop) || drop < 3.5f) return __LINE__;
    // 冷却期内绝不重复触发
    if (hf.step(15.0f, -12.0f, true, 8.0f, true, false, false, false, false, 2600, drop)) return __LINE__;
    const Vec3 tumb = compute_tumble_angvel({0.0f, 3.0f, -10.0f}, 0.0f, 1u);
    if (!vec3_finite(tumb) || vec3_len(tumb) < 2.0f) return __LINE__;

    // 7. Ragdoll On Demand 四模式物理冲量与非有限数保护验证
    const Vec3 rgt{1.0f, 0.0f, 0.0f}, fwd{0.0f, 1.0f, 0.0f};
    const RagdollImpulse r1 = compute_ragdoll_impulse(1u, rgt, fwd, {0.0f, 2.0f, 2.5f}, true, 1.0f);
    if (r1.timer_flags != 1u || r1.lin_vel.y < 5.0f || r1.lin_vel.z < 1.35f || r1.has_foot_kick) return __LINE__;
    const RagdollImpulse r2 = compute_ragdoll_impulse(2u, rgt, fwd, {0.0f, 0.0f, 0.0f}, false, 1.0f);
    if (r2.lin_vel.y < 7.5f || r2.lin_vel.z < 3.0f || r2.ang_vel.x < 4.0f) return __LINE__;
    const RagdollImpulse r3 = compute_ragdoll_impulse(3u, rgt, fwd, {0.0f, 0.0f, 0.0f}, false, 1.0f);
    if (r3.lin_vel.y > -2.0f || r3.lin_vel.z < 2.0f || r3.ang_vel.x > -5.0f || !r3.has_foot_kick || r3.foot_kick_offset.z > -0.4f) return __LINE__;
    const RagdollImpulse r4l = compute_ragdoll_impulse(4u, rgt, fwd, {0.0f, 0.0f, 0.0f}, false, -1.0f);
    const RagdollImpulse r4r = compute_ragdoll_impulse(4u, rgt, fwd, {0.0f, 0.0f, 0.0f}, false, 1.0f);
    if (!r4l.prefer_fall_over || r4l.lin_vel.x >= 0.0f || r4r.lin_vel.x <= 0.0f) return __LINE__;
    const float qnan = std::nanf("");
    for (std::uint32_t m = 1u; m <= 4u; ++m) {
        const RagdollImpulse rn = compute_ragdoll_impulse(m, {qnan, qnan, qnan}, {qnan, qnan, qnan}, {qnan, qnan, qnan}, true, 1.0f);
        if (!vec3_finite(rn.lin_vel) || !vec3_finite(rn.sustain_vel) || !vec3_finite(rn.ang_vel)) return __LINE__;
        if (vec3_len(rn.lin_vel) > kMaxRagdollLinSpeed + 1e-2f || vec3_len(rn.ang_vel) > kMaxRagdollAngSpeed + 1e-2f) return __LINE__;
    }

    // 8. 可逆代码补丁与 16B FNV-1a 守卫闭环校验（独立虚拟页，不触碰任何宿主代码）
    {
        auto* page = static_cast<std::uint8_t*>(VirtualAlloc(nullptr, 0x1000, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE));
        if (!page) return __LINE__;
        const std::uint8_t stock[16]{
            0xE8, 0x78, 0x00, 0x00, 0x00, 0x48, 0x8B, 0x5C,
            0x24, 0x30, 0x48, 0x83, 0xC4, 0x20, 0x5F, 0xC3,
        };
        std::memcpy(page, stock, sizeof(stock));
        const std::uint64_t good_h16 = fnv1a(stock, sizeof(stock));
        const std::uintptr_t fake_base = reinterpret_cast<std::uintptr_t>(page);
        if (!matches(fake_base, 0, 16, good_h16) || matches(fake_base, 0, 16, good_h16 ^ 1ull)) {
            VirtualFree(page, 0, MEM_RELEASE);
            return __LINE__;
        }
        const std::uint8_t patch5[5]{0xE8, 0x11, 0x22, 0x33, 0x44};
        if (!write_code_p3(fake_base, patch5, 5) || std::memcmp(page, patch5, 5) != 0) {
            VirtualFree(page, 0, MEM_RELEASE);
            return __LINE__;
        }
        // 已打补丁状态下必须拒绝重复命中原版 16B 指纹
        if (matches(fake_base, 0, 16, good_h16)) {
            VirtualFree(page, 0, MEM_RELEASE);
            return __LINE__;
        }
        // 完整回滚并校验 16B 指纹 100% 复原
        restore_code_p3(fake_base, patch5, stock, 5);
        const bool restored = (std::memcmp(page, stock, sizeof(stock)) == 0) && matches(fake_base, 0, 16, good_h16);
        VirtualFree(page, 0, MEM_RELEASE);
        if (!restored) return __LINE__;
    }
    return 0;
}
