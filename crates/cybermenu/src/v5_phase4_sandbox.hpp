// CyberMenu v5.0 Phase 4：200m 磁力抓钩（Just Cause 风格）+ 超人 / Apex 神明模式原生引擎。
// 包含：
// 1. 200m 磁力抓钩（单锚点飞索 + 屋顶自动翻檐 + 车顶冲浪稳定 + 双锚点高张力弹弓互拉）
//    参考 GPL-3.0 授权的 VladCorvi/Grapple_hook_just_cause_why_not 物理状态机设计。
// 2. 超人 / Apex 神明模式（悬停、最高 1200 mph / Mach 1.56 超音速飞行、Mach 1.0 音爆冲击波、
//    高速撞飞车流、抓取/举起/投掷载具与飞行器、空中/近距扯出驾驶员、四模式热视线）
//    参考 MIT 授权的 Dev-gu/Riptide 飞行速度模型、音爆、高速撞击与热熔曲线设计。
// 全部 1.0.2.1 (6AF783D4) 原生入口均经 32 字节 FNV-1a 校验；关闭开关当帧完整还原重力、碰撞、无敌与免疫位。
// 零内联 Hook、零 VirtualProtect 补丁、零堆分配、严格符合 MSVC C++14 标准。
#pragma once

namespace v5_phase4 {

// ============================================================================
// 1. 冻结的 C ABI 结构体与控制位定义（128 字节，与 Rust / D2D 严格逐字节对齐）
// ============================================================================

struct V5Phase4HudOut {
    std::uint8_t grapple_enabled;        // 0/1
    std::uint8_t grapple_state;          // 0=idle, 1=aim_valid, 2=zipping, 3=vaulting, 4=roof_surfing, 5=anchor_a_set, 6=slingshot_active
    std::uint8_t grapple_tether_visible; // 0/1
    std::uint8_t grapple_dual_visible;   // 0/1
    float grapple_a_sx;
    float grapple_a_sy;
    float grapple_b_sx;
    float grapple_b_sy;
    float grapple_dist_m;
    float grapple_tension_01;
    std::uint8_t super_enabled;          // 0/1
    std::uint8_t super_state;            // 0=ground, 1=hover, 2=flight, 3=supersonic, 4=carrying_veh
    std::uint8_t heat_mode;              // 0=burn, 1=cut, 2=blast, 3=headlock
    std::uint8_t heat_firing;            // 0/1
    float super_speed_mph;
    float super_mach;
    float heat_eye_l_sx;
    float heat_eye_l_sy;
    float heat_eye_r_sx;
    float heat_eye_r_sy;
    float heat_hit_sx;
    float heat_hit_sy;
    std::uint8_t heat_hit_valid;
    std::uint8_t sonic_boom_flash;       // 0..255 decaying flash
    std::uint8_t last_event_code;        // 0=none, 1=zip, 2=vault, 3=slingshot, 4=boom, 5=throw, 6=rip_driver
    std::uint8_t pad0;
    std::uint32_t event_seq;
    char status_tag[40];
    std::uint8_t reserved[16];
};
static_assert(sizeof(V5Phase4HudOut) == 128, "V5Phase4HudOut must be 128 bytes");
static_assert(offsetof(V5Phase4HudOut, super_enabled) == 28, "V5Phase4HudOut super_enabled offset mismatch");
static_assert(offsetof(V5Phase4HudOut, heat_hit_valid) == 64, "V5Phase4HudOut heat_hit_valid offset mismatch");
static_assert(offsetof(V5Phase4HudOut, status_tag) == 72, "V5Phase4HudOut status_tag offset mismatch");
static_assert(offsetof(V5Phase4HudOut, reserved) == 112, "V5Phase4HudOut reserved offset mismatch");

// 持续标志位（flags）
constexpr std::uint32_t kFlagGrappleEnabled = 1u << 0;
constexpr std::uint32_t kFlagSupermanEnabled = 1u << 1;
constexpr std::uint32_t kFlagHeatHoldFiring = 1u << 2;
constexpr std::uint32_t kFlagFlightBoostHold = 1u << 3;
constexpr std::uint32_t kFlagFlightUp = 1u << 4;
constexpr std::uint32_t kFlagFlightDown = 1u << 5;
constexpr std::uint32_t kFlagFlightFwd = 1u << 6;
constexpr std::uint32_t kFlagFlightBack = 1u << 7;
constexpr std::uint32_t kFlagFlightLeft = 1u << 8;
constexpr std::uint32_t kFlagFlightRight = 1u << 9;

// 边沿触发脉冲位（action_bits）
constexpr std::uint32_t kActGrappleFireZip = 1u << 0;
constexpr std::uint32_t kActGrappleFireDual = 1u << 1;
constexpr std::uint32_t kActGrappleRelease = 1u << 2;
constexpr std::uint32_t kActSuperToggleFlight = 1u << 3;
constexpr std::uint32_t kActSuperGrabOrThrow = 1u << 4;
constexpr std::uint32_t kActSuperRipDriver = 1u << 5;

// 状态枚举常量
constexpr std::uint8_t kGrappleIdle = 0u;
constexpr std::uint8_t kGrappleAimValid = 1u;
constexpr std::uint8_t kGrappleZipping = 2u;
constexpr std::uint8_t kGrappleVaulting = 3u;
constexpr std::uint8_t kGrappleRoofSurfing = 4u;
constexpr std::uint8_t kGrappleAnchorASet = 5u;
constexpr std::uint8_t kGrappleSlingshotActive = 6u;

constexpr std::uint8_t kSuperGround = 0u;
constexpr std::uint8_t kSuperHover = 1u;
constexpr std::uint8_t kSuperFlight = 2u;
constexpr std::uint8_t kSuperSupersonic = 3u;
constexpr std::uint8_t kSuperCarryingVeh = 4u;

constexpr std::uint8_t kHeatModeBurn = 0u;
constexpr std::uint8_t kHeatModeCut = 1u;
constexpr std::uint8_t kHeatModeBlast = 2u;
constexpr std::uint8_t kHeatModeHeadlock = 3u;

constexpr std::uint8_t kEventNone = 0u;
constexpr std::uint8_t kEventZip = 1u;
constexpr std::uint8_t kEventVault = 2u;
constexpr std::uint8_t kEventSlingshot = 3u;
constexpr std::uint8_t kEventBoom = 4u;
constexpr std::uint8_t kEventThrow = 5u;
constexpr std::uint8_t kEventRipDriver = 6u;

// ============================================================================
// 2. 经 game_scarlett_master.exe (1.0.2.1 / 6AF783D4) 32B FNV-1a 实机核验的入口
// ============================================================================

constexpr GameEntry fn_apply_force{0x03C05850, 0xD299143AF31F2F1Bull};          // ENTITY::APPLY_FORCE_TO_ENTITY (13)
constexpr GameEntry fn_apply_force_com{0x03C057C0, 0x5A5F3717AF123254ull};      // ENTITY::APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS (9)
constexpr GameEntry fn_set_entity_vel{0x03C14F10, 0x29F2A78DD2D1C247ull};       // ENTITY::SET_ENTITY_VELOCITY (4)
constexpr GameEntry fn_get_entity_vel{0x03C0A880, 0x6F6261F3792217C9ull};       // ENTITY::GET_ENTITY_SPEED_VECTOR (3 -> Vec3)
constexpr GameEntry fn_set_entity_ang_vel{0x03C12E90, 0xC9D7B74AFC0A7770ull};   // ENTITY::SET_ENTITY_ANGULAR_VELOCITY (4)
constexpr GameEntry fn_set_entity_rot{0x03C14D00, 0xF3AD40167B5172FBull};       // ENTITY::SET_ENTITY_ROTATION (6)
constexpr GameEntry fn_set_entity_heading{0x03C13B80, 0x7BDE2CA5AB02FAE3ull};   // ENTITY::SET_ENTITY_HEADING (3)
constexpr GameEntry fn_set_entity_has_grav{0x03C13B20, 0xFE0C5ED07F236678ull};  // ENTITY::SET_ENTITY_HAS_GRAVITY (3)
constexpr GameEntry fn_set_veh_gravity{0x04A934E0, 0x8696261EE94775C1ull};      // VEHICLE::SET_VEHICLE_GRAVITY (3)
constexpr GameEntry fn_set_entity_dynamic{0x03C138E0, 0x4F88B191670E267Cull};   // ENTITY::SET_ENTITY_DYNAMIC (3)
constexpr GameEntry fn_set_entity_no_coll{0x03C14850, 0x70F870F0603D3A8Bull};   // ENTITY::SET_ENTITY_NO_COLLISION_ENTITY (5)
constexpr GameEntry fn_set_entity_coll{0x03C134D0, 0x6832A41A6F05B37Cull};      // ENTITY::SET_ENTITY_COLLISION (5)
constexpr GameEntry fn_set_can_be_damaged{0x03C13310, 0xD3FB2395966D5628ull};   // ENTITY::SET_ENTITY_CAN_BE_DAMAGED (3)
constexpr GameEntry fn_get_entity_proofs{0x03C0A600, 0x95DBA08DEE13BD54ull};    // ENTITY::GET_ENTITY_PROOFS (2 -> u32)
constexpr GameEntry fn_set_entity_proofs{0x03C14AC0, 0x628718EF0D6E9C22ull};    // ENTITY::SET_ENTITY_PROOFS (4)
constexpr GameEntry fn_get_offset_world{0x03C0BD10, 0xF44ABD981C09088Dull};     // ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS (4 -> Vec3)
constexpr GameEntry fn_get_offset_local{0x03C0BC90, 0x17161F0169C9C91Eull};     // ENTITY::GET_OFFSET_FROM_ENTITY_GIVEN_WORLD_COORDS (4 -> Vec3)
constexpr GameEntry fn_is_entity_in_water{0x03C0E0A0, 0x06094B0E5B42ADC4ull};   // ENTITY::IS_ENTITY_IN_WATER (2 -> u8)
constexpr GameEntry fn_activate_physics{0x044FBB70, 0xC63E5DF882CDD3B9ull};     // PHYSICS::ACTIVATE_PHYSICS (2)
constexpr GameEntry fn_set_veh_handbrake{0x04A93540, 0x81E2BC4198250554ull};    // VEHICLE::SET_VEHICLE_HANDBRAKE (3)
constexpr GameEntry fn_explode_vehicle{0x04A81600, 0xE577BB280DB5F8F0ull};      // VEHICLE::EXPLODE_VEHICLE (6)
constexpr GameEntry fn_apply_damage_ped{0x04BD88B0, 0x3A1B70CEBEFE06BFull};     // PED::APPLY_DAMAGE_TO_PED (8)
constexpr GameEntry fn_set_ragdoll_impact{0x04BD8330, 0x217F0D4164F74C03ull};   // PED::SET_PED_CAN_RAGDOLL_FROM_PLAYER_IMPACT (3)
constexpr GameEntry fn_task_climb{0x044C4720, 0x3BCA6038B5123A9Dull};           // TASK::TASK_CLIMB (3)
constexpr GameEntry fn_is_ped_climbing{0x04BCFF40, 0x119723C0112CD0F7ull};      // PED::IS_PED_CLIMBING (2 -> u8)
constexpr GameEntry fn_start_script_fire{0x03C170A0, 0xF7672CFBDB55AFBEull};    // FIRE::START_SCRIPT_FIRE (6 -> i32)
constexpr GameEntry fn_start_entity_fire_vm{0x03C16D70, 0x44071D7DA2151B3Aull}; // FIRE::START_ENTITY_FIRE (5)
constexpr GameEntry fn_shake_cam{0x03CD8DF0, 0xA5D3DF38B97B3D51ull};            // CAM::SHAKE_GAMEPLAY_CAM (2)
constexpr GameEntry fn_stop_cam_shake{0x03CD9380, 0xA05F95B34269E8CDull};       // CAM::STOP_GAMEPLAY_CAM_SHAKING (1)

// 物理与视觉常量
constexpr float kPiF = 3.1415926535897932f;
constexpr float kMpsToMph = 2.23693629f;
constexpr float kSoundSpeedMps = 343.0f;           // Mach 1.0 (~767.27 mph)
constexpr float kSoundHysteresisMps = 308.0f;      // Mach ~0.90 以下重置音爆触发器
constexpr float kSuperMaxSpeedMph = 1200.0f;
constexpr float kSuperMaxSpeedMps = kSuperMaxSpeedMph / kMpsToMph; // 536.448 m/s (Mach ~1.564)
constexpr float kSuperCruiseSpeedMps = 56.0f;      // ~125 mph 普通巡航速度
constexpr float kGrappleMaxRangeM = 200.0f;
constexpr float kGrappleMinRangeM = 1.1f;
constexpr float kSlingshotMaxRangeM = 65.0f;
constexpr float kSlingshotMinLenM = 1.0f;
constexpr float kSlingshotSnapDistM = 85.0f;
constexpr float kHeatMaxRangeM = 350.0f;
constexpr float kHeadlockMaxRangeM = 120.0f;
constexpr std::uint32_t kAllProofMask = 0xFFu;
constexpr std::uint32_t kShakeJoltHash = 0x08C64645u;     // joaat("JOLT_SHAKE")
constexpr std::uint32_t kShakeSkyDiveHash = 0x7DC36678u;  // joaat("SKY_DIVING_SHAKE")
constexpr std::uint32_t kWeaponLaserSniper = 0xF6F083A9u; // 精准热切割弹道（参考 Riptide hero.cpp）
constexpr std::uint32_t kWeaponRammedHash = 0x07FC7D7Au;  // 飞索撞击伤害哈希（参考 grapple_hook.luau）
constexpr std::uint32_t kBoneEyeballL = 0x28FCAB60u;      // joaat("FB_L_Eyeball")
constexpr std::uint32_t kBoneEyeballR = 0x67904650u;      // joaat("FB_R_Eyeball")
constexpr std::uint32_t kBoneRightHand = 0xB35ABA83u;     // joaat("SKEL_R_Hand")

inline std::uint32_t joaat32_lower(const char* s) noexcept {
    std::uint32_t h = 0u;
    if (!s) return 0u;
    for (const char* p = s; *p; ++p) {
        unsigned char c = static_cast<unsigned char>(*p);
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

// 射线命中掩码
constexpr std::uint32_t kRayWorldObj = 1u | 16u;
constexpr std::uint32_t kRaySolid = 1u | 2u | 16u;
constexpr std::uint32_t kRayVehPed = 2u | 4u | 8u;
constexpr std::uint32_t kRayAllTargets = 1u | 2u | 4u | 8u | 16u | 256u;

// ============================================================================
// 3. 纯向量与物理算法（零游戏依赖，供运行时与 mandy_v5_p4_test 共同验证）
// ============================================================================

struct Vec3 {
    float x;
    float y;
    float z;
};

inline Vec3 v3_make(float x, float y, float z) noexcept { return {x, y, z}; }
inline Vec3 v3_from_pos(Position p) noexcept { return {p.x, p.y, p.z}; }
inline Position pos_from_v3(Vec3 v) noexcept { return {v.x, v.y, v.z}; }
inline Vec3 v3_add(Vec3 a, Vec3 b) noexcept { return {a.x + b.x, a.y + b.y, a.z + b.z}; }
inline Vec3 v3_sub(Vec3 a, Vec3 b) noexcept { return {a.x - b.x, a.y - b.y, a.z - b.z}; }
inline Vec3 v3_mul(Vec3 a, float s) noexcept { return {a.x * s, a.y * s, a.z * s}; }
inline float v3_dot(Vec3 a, Vec3 b) noexcept { return a.x * b.x + a.y * b.y + a.z * b.z; }
inline float v3_len_sq(Vec3 a) noexcept { return v3_dot(a, a); }
inline float v3_len(Vec3 a) noexcept { return std::sqrt(v3_len_sq(a)); }

inline Vec3 v3_cross(Vec3 a, Vec3 b) noexcept {
    return {
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    };
}

inline Vec3 v3_norm(Vec3 a, Vec3 fallback) noexcept {
    const float l = v3_len(a);
    if (l < 1e-5f || !std::isfinite(l)) return fallback;
    return v3_mul(a, 1.0f / l);
}

inline Vec3 v3_clamp_len(Vec3 a, float max_l) noexcept {
    const float l = v3_len(a);
    if (l > max_l && max_l > 0.0f) return v3_mul(a, max_l / l);
    return a;
}

inline Vec3 v3_lerp(Vec3 a, Vec3 b, float t) noexcept {
    const float k = esp_v1::clamp_f(t, 0.0f, 1.0f);
    return {a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k, a.z + (b.z - a.z) * k};
}

inline bool v3_valid(Vec3 v) noexcept {
    return std::isfinite(v.x) && std::isfinite(v.y) && std::isfinite(v.z);
}

inline void cam_basis_from_rad(float pitch_rad, float yaw_rad, Vec3& fwd, Vec3& right, Vec3& up) noexcept {
    float fx = 0.0f, fy = 1.0f, fz = 0.0f;
    esp_v1::camera_forward_from_rad(pitch_rad, yaw_rad, fx, fy, fz);
    fwd = v3_norm({fx, fy, fz}, {0.0f, 1.0f, 0.0f});
    right = v3_norm({std::cos(yaw_rad), std::sin(yaw_rad), 0.0f}, {1.0f, 0.0f, 0.0f});
    up = v3_norm(v3_cross(right, fwd), {0.0f, 0.0f, 1.0f});
}

// ----------------------------------------------------------------------------
// 3.1 磁力抓钩物理模型（飞索牵引 / 屋顶翻檐判定 / 双锚点弹弓张力）
// ----------------------------------------------------------------------------

// 计算单锚点飞索目标速度：支持 200m 远程加速与移动载具速度补偿
inline Vec3 compute_grapple_zip_velocity(
    Vec3 player_pos,
    Vec3 anchor_pos,
    Vec3 anchor_vel,
    Vec3 current_vel,
    float dt) noexcept {
    const Vec3 delta = v3_sub(anchor_pos, player_pos);
    const float dist = v3_len(delta);
    const Vec3 dir = v3_norm(delta, {0.0f, 1.0f, 0.0f});
    const float veh_spd = v3_len(anchor_vel);
    const float extra = dist > 15.0f ? (dist - 15.0f) * 0.36f : 0.0f;
    const float base_spd = esp_v1::clamp_f(36.0f + extra + veh_spd * 0.45f, 26.0f, 82.0f);
    const Vec3 desired = v3_clamp_len(v3_add(v3_mul(dir, base_spd), anchor_vel), 85.0f);
    const float blend = esp_v1::clamp_f(dt * 14.0f, 0.22f, 1.0f);
    return v3_clamp_len(v3_lerp(current_vel, desired, blend), 85.0f);
}

// 判断是否进入屋顶/平台自动翻檐：抵达墙檐附近且目标顶面处于腰部以上并具可站立倾斜角
inline bool should_trigger_rooftop_vault(
    Vec3 player_pos,
    Vec3 anchor_pos,
    Vec3 anchor_norm,
    bool is_static_world_or_obj,
    float* out_dist_m) noexcept {
    const float dist = v3_len(v3_sub(anchor_pos, player_pos));
    if (out_dist_m) *out_dist_m = dist;
    if (!is_static_world_or_obj) return false;
    if (dist > 2.65f) return false;
    const float dz = anchor_pos.z - player_pos.z;
    // 目标为屋顶水平面（normal.z >= 0.58）或高出腰部且靠近檐口的垂直外墙（-0.25m ~ +2.8m）
    if (anchor_norm.z >= 0.58f && dz >= -0.25f && dz <= 3.2f) return true;
    if (anchor_norm.z < 0.58f && dist <= 1.85f && dz >= -0.20f && dz <= 2.4f) return true;
    return false;
}

// 计算自动翻檐弧线速度，平滑越过屋檐落到顶面
inline Vec3 compute_vault_arc_velocity(Vec3 player_pos, Vec3 ledge_top, Vec3 wall_norm) noexcept {
    const Vec3 to_top = v3_sub(ledge_top, player_pos);
    Vec3 horiz = v3_norm({to_top.x, to_top.y, 0.0f}, {-wall_norm.x, -wall_norm.y, 0.0f});
    horiz = v3_norm({horiz.x, horiz.y, 0.0f}, {0.0f, 1.0f, 0.0f});
    const float dz = ledge_top.z - player_pos.z;
    const float rise = dz > 0.1f ? dz : 0.1f;
    const float vz = esp_v1::clamp_f(std::sqrt(2.0f * 9.81f * (rise + 0.95f)) + 1.4f, 5.2f, 10.5f);
    return {horiz.x * 5.2f, horiz.y * 5.2f, vz};
}

// 双锚点高张力弹弓物理单步解算
struct SlingshotStepResult {
    Vec3 dir_ab;
    float dist_m;
    float tension_01;
    float pull_mag;
    bool should_snap;
    std::uint8_t snap_reason; // 0=none, 1=distance_exceeded, 2=slingshot_collision, 3=min_len_stop, 4=timeout
};

inline SlingshotStepResult evaluate_slingshot_step(
    Vec3 pos_a,
    Vec3 pos_b,
    float& rest_len,
    float start_len,
    float elapsed_sec,
    float& at_min_sec,
    float peak_speed_mps,
    bool has_vehicle,
    float dt) noexcept {
    SlingshotStepResult r{};
    const Vec3 diff = v3_sub(pos_b, pos_a);
    const float dist = v3_len(diff);
    r.dist_m = dist;
    r.dir_ab = v3_norm(diff, {0.0f, 0.0f, 1.0f});

    if (dist > kSlingshotSnapDistM) {
        r.should_snap = true;
        r.snap_reason = 1u;
        return r;
    }
    if (elapsed_sec >= 35.0f) {
        r.should_snap = true;
        r.snap_reason = 4u;
        return r;
    }

    // 主动高张力卷收：每秒缩短 16m 直至最小长度 1.0m
    rest_len = rest_len - 16.0f * dt;
    if (rest_len < kSlingshotMinLenM) rest_len = kSlingshotMinLenM;

    const float stretch = dist > rest_len ? (dist - rest_len) : 0.0f;
    const float ramp = esp_v1::clamp_f(elapsed_sec / 0.35f, 0.15f, 1.0f);
    const float soft_stop = esp_v1::clamp_f((dist - kSlingshotMinLenM) / 0.85f, 0.0f, 1.0f);
    const float raw_mag = esp_v1::clamp_f(14.0f + dist * 0.95f + stretch * 2.2f, 10.0f, 38.0f);
    r.pull_mag = raw_mag * ramp * soft_stop;
    r.tension_01 = esp_v1::clamp_f((0.28f + stretch * 0.12f + (r.pull_mag / 38.0f) * 0.55f) * ramp, 0.0f, 1.0f);

    const float target_collision_spd = has_vehicle ? 10.5f : 8.2f;
    const float near_thresh = (start_len * 0.22f > kSlingshotMinLenM + 2.4f)
        ? (start_len * 0.22f)
        : (kSlingshotMinLenM + 2.4f);

    if (elapsed_sec > 0.42f && dist <= near_thresh && peak_speed_mps >= target_collision_spd) {
        r.should_snap = true;
        r.snap_reason = 2u;
        return r;
    }
    if (dist <= kSlingshotMinLenM + 0.40f) {
        at_min_sec += dt;
        if (at_min_sec >= 0.45f) {
            r.should_snap = true;
            r.snap_reason = 3u;
            return r;
        }
    } else {
        at_min_sec = 0.0f;
    }
    return r;
}

// ----------------------------------------------------------------------------
// 3.2 超人飞行动力学、Mach 1.0 音爆与热熔曲线模型
// ----------------------------------------------------------------------------

struct SuperFlightSim {
    Vec3 vel;
    float boost_ramp;      // 0..1 渐进超音速加力曲线
    bool subsonic_armed;   // true = 已低于 Mach 0.90，跨越 Mach 1.0 时可触发音爆
    float boom_flash_f;    // 0..255 衰减闪光
};

struct SuperFlightOutput {
    Vec3 next_vel;
    float speed_mps;
    float speed_mph;
    float mach;
    std::uint8_t state;    // 1=hover, 2=flight, 3=supersonic
    bool sonic_boom_fired;
};

inline SuperFlightOutput step_superman_flight(
    SuperFlightSim& sim,
    Vec3 cam_fwd,
    Vec3 cam_right,
    std::uint32_t flags,
    float dt) noexcept {
    SuperFlightOutput out{};
    const float dt_c = esp_v1::clamp_f(dt, 0.002f, 0.05f);

    const float in_fwd = ((flags & kFlagFlightFwd) ? 1.0f : 0.0f) - ((flags & kFlagFlightBack) ? 1.0f : 0.0f);
    const float in_right = ((flags & kFlagFlightRight) ? 1.0f : 0.0f) - ((flags & kFlagFlightLeft) ? 1.0f : 0.0f);
    const float in_up = ((flags & kFlagFlightUp) ? 1.0f : 0.0f) - ((flags & kFlagFlightDown) ? 1.0f : 0.0f);
    const bool boost = (flags & kFlagFlightBoostHold) != 0;

    Vec3 move_dir = v3_add(v3_mul(cam_fwd, in_fwd), v3_mul(cam_right, in_right));
    move_dir.z += in_up;
    const float mag = v3_len(move_dir);

    Vec3 want_vel{0.0f, 0.0f, 0.0f};
    if (boost && (in_fwd > 0.1f || mag > 0.1f)) {
        // 持续按住加力在 ~2.6s 内平顺突破音障并冲向 1200 mph（Mach ~1.564）
        sim.boost_ramp = esp_v1::clamp_f(sim.boost_ramp + dt_c * 0.42f, 0.0f, 1.0f);
        const Vec3 thrust_dir = (in_fwd > 0.1f && std::fabs(in_right) < 0.1f && std::fabs(in_up) < 0.1f)
            ? cam_fwd
            : v3_norm(move_dir, cam_fwd);
        const float target_spd = kSuperCruiseSpeedMps +
            (kSuperMaxSpeedMps - kSuperCruiseSpeedMps) * (sim.boost_ramp * sim.boost_ramp * (3.0f - 2.0f * sim.boost_ramp));
        want_vel = v3_mul(thrust_dir, target_spd);
    } else {
        sim.boost_ramp = esp_v1::clamp_f(sim.boost_ramp - dt_c * 1.8f, 0.0f, 1.0f);
        if (mag > 0.05f) {
            const Vec3 norm_dir = v3_norm(move_dir, cam_fwd);
            const float cruise_spd = boost ? 110.0f : kSuperCruiseSpeedMps;
            want_vel = v3_mul(norm_dir, cruise_spd * esp_v1::clamp_f(mag, 0.0f, 1.0f));
        }
    }

    const float accel_rate = (mag > 0.05f || boost) ? (boost ? 3.8f : 5.5f) : 6.8f;
    const float alpha = 1.0f - std::exp(-accel_rate * dt_c);
    sim.vel = v3_clamp_len(v3_lerp(sim.vel, want_vel, alpha), kSuperMaxSpeedMps);

    // 衰减音爆闪光
    if (sim.boom_flash_f > 0.0f) {
        sim.boom_flash_f -= 390.0f * dt_c;
        if (sim.boom_flash_f < 0.0f) sim.boom_flash_f = 0.0f;
    }

    const float spd_mps = v3_len(sim.vel);
    const float spd_mph = spd_mps * kMpsToMph;
    const float mach = spd_mps / kSoundSpeedMps;

    if (spd_mps < kSoundHysteresisMps) {
        sim.subsonic_armed = true;
    }
    if (sim.subsonic_armed && spd_mps >= kSoundSpeedMps) {
        sim.subsonic_armed = false;
        sim.boom_flash_f = 255.0f;
        out.sonic_boom_fired = true;
    }

    out.next_vel = sim.vel;
    out.speed_mps = spd_mps;
    out.speed_mph = spd_mph;
    out.mach = mach;
    if (mach >= 1.0f) {
        out.state = kSuperSupersonic;
    } else if (spd_mph >= 8.0f || mag > 0.05f) {
        out.state = kSuperFlight;
    } else {
        out.state = kSuperHover;
    }
    return out;
}

// 参考 MIT Riptide laserheat.h：激光切割载具的热饱和进度与车体生命曲线
inline float heat_cut_vehicle_progress(float& accum_sec, float dt, bool is_heavy_or_air) noexcept {
    const float need_sec = is_heavy_or_air ? 0.65f : 0.42f;
    accum_sec += esp_v1::clamp_f(dt, 0.0f, 0.06f);
    return esp_v1::clamp_f(accum_sec / need_sec, 0.0f, 1.0f);
}

inline float heat_cut_vehicle_body_health(float progress_01) noexcept {
    return 1000.0f * (1.0f - 0.94f * esp_v1::clamp_f(progress_01, 0.0f, 1.0f));
}

// 统一还原清单（供运行时与单元测试验证：关闭开关当帧 100% 归还所有被接管状态）
struct OwnedPlayerEffects {
    bool gravity_disabled;
    bool collision_disabled;
    bool frozen_pos;
    bool invincible_owned;
    bool damageable_owned;
    bool ragdoll_disabled;
    std::uint32_t proofs_owned_mask;
    std::uint32_t carried_veh_handle;

    bool any() const noexcept {
        return gravity_disabled || collision_disabled || frozen_pos ||
               invincible_owned || damageable_owned || ragdoll_disabled ||
               proofs_owned_mask != 0u || carried_veh_handle != 0u;
    }
};

struct RestoreReport {
    bool restored_gravity;
    bool restored_collision;
    bool restored_freeze;
    bool restored_invincible;
    bool restored_damageable;
    bool restored_ragdoll;
    std::uint32_t cleared_proofs_mask;
    std::uint32_t released_veh_handle;
};

inline RestoreReport plan_full_restore(OwnedPlayerEffects& owned) noexcept {
    RestoreReport rep{};
    rep.restored_gravity = owned.gravity_disabled;
    rep.restored_collision = owned.collision_disabled;
    rep.restored_freeze = owned.frozen_pos;
    rep.restored_invincible = owned.invincible_owned;
    rep.restored_damageable = owned.damageable_owned;
    rep.restored_ragdoll = owned.ragdoll_disabled;
    rep.cleared_proofs_mask = owned.proofs_owned_mask;
    rep.released_veh_handle = owned.carried_veh_handle;
    owned = {};
    return rep;
}

// ============================================================================
// 4. 运行时绑定、原生封装与状态存储（零堆分配、SEH 友好）
// ============================================================================

struct Phase4Bind {
    std::uintptr_t base;
    bool checked;
    bool has_force;
    bool has_vel;
    bool has_rot;
    bool has_gravity;
    bool has_collision;
    bool has_proofs;
    bool has_offset;
    bool has_physics_wake;
    bool has_climb;
    bool has_fire_script;
    bool has_damage_ped;
    bool has_explode_veh;
    bool has_cam_shake;
    bool has_water;
};

struct AnchorNode {
    bool active;
    Vec3 world_pos;
    Vec3 world_norm;
    Vec3 local_off;
    bool has_local_off;
    std::uint32_t handle;
    unsigned kind;      // 0=world, 2=vehicle, 3=ped, 4=object
    bool is_dynamic;
    bool woken;
};

struct LosNormalHit {
    bool hit;
    Vec3 pos;
    Vec3 norm;
    float dist;
    std::uintptr_t entity;
    std::uint32_t handle;
    unsigned kind;
};

struct Phase4State {
    Phase4Bind bind;
    ULONGLONG last_tick_ms;
    std::uint32_t last_player_handle;
    std::uintptr_t last_player_ped;

    // 玩家所有权追踪（确保关闭当帧零残留）
    OwnedPlayerEffects owned;

    // 抓钩运行时状态
    bool grapple_was_on;
    bool passive_roof_surfing;
    std::uint8_t grapple_state;
    AnchorNode zip_anchor;
    Vec3 zip_vel;
    ULONGLONG zip_start_ms;
    Vec3 vault_ledge_top;
    Vec3 vault_wall_norm;
    ULONGLONG vault_start_ms;
    bool vault_climb_sent;
    Vec3 roof_local_off;
    std::uint32_t roof_veh_handle;

    // 双锚点弹弓状态
    AnchorNode sling_a;
    AnchorNode sling_b;
    float sling_rest_len;
    float sling_start_len;
    float sling_at_min_sec;
    float sling_peak_spd;
    ULONGLONG sling_start_ms;

    // 超人运行时状态
    bool super_was_on;
    bool super_flight_active;
    SuperFlightSim flight_sim;
    Vec3 flight_pos;
    bool flight_pos_valid;
    ULONGLONG last_smash_ms;

    // 举起载具状态
    std::uint32_t carried_veh_handle;
    float carried_veh_half_z;
    ULONGLONG carried_start_ms;

    // 热视线状态
    std::uint32_t heat_cut_veh_handle;
    float heat_cut_accum_sec;
    ULONGLONG last_heat_dmg_ms;
    ULONGLONG last_heat_fire_ms;
    ULONGLONG last_heat_blast_ms;

    // 事件计数与状态标签
    std::uint8_t last_event_code;
    std::uint32_t event_seq;
    char status_tag[40];
};

Phase4State g_p4{};

inline void set_status_tag(const char* text) noexcept {
    g_p4.status_tag[0] = '\0';
    if (!text) return;
    std::size_t i = 0;
    for (; i + 1 < sizeof(g_p4.status_tag) && text[i] != '\0'; ++i) {
        g_p4.status_tag[i] = text[i];
    }
    g_p4.status_tag[i] = '\0';
}

inline void emit_event(std::uint8_t code, const char* tag) noexcept {
    g_p4.last_event_code = code;
    ++g_p4.event_seq;
    if (g_p4.event_seq == 0u) g_p4.event_seq = 1u;
    if (tag) set_status_tag(tag);
}

inline bool ensure_p4_bound(std::uintptr_t base) noexcept {
    if (!base) return false;
    if (g_p4.bind.checked && g_p4.bind.base == base) return true;
    g_p4.bind = {};
    g_p4.bind.base = base;
    g_p4.bind.checked = true;
    if (!checked_build(base)) return false;

    g_p4.bind.has_force = supported(base, {fn_apply_force, fn_apply_force_com});
    g_p4.bind.has_vel = supported(base, {fn_set_entity_vel, fn_get_entity_vel, fn_set_entity_ang_vel});
    g_p4.bind.has_rot = supported(base, {fn_set_entity_rot, fn_set_entity_heading});
    g_p4.bind.has_gravity = supported(base, {noclip_detail::set_gravity, fn_set_entity_has_grav, fn_set_veh_gravity});
    g_p4.bind.has_collision = supported(base, {noclip_detail::set_collision, fn_set_entity_coll, fn_set_entity_no_coll});
    g_p4.bind.has_proofs = supported(base, {set_invincible, can_be_damaged, fn_set_can_be_damaged,
                                            fn_get_entity_proofs, fn_set_entity_proofs});
    g_p4.bind.has_offset = supported(base, {fn_get_offset_world, fn_get_offset_local});
    g_p4.bind.has_physics_wake = supported(base, {fn_set_entity_dynamic, fn_activate_physics, fn_set_veh_handbrake});
    g_p4.bind.has_climb = supported(base, {fn_task_climb, fn_is_ped_climbing});
    g_p4.bind.has_fire_script = supported(base, {fn_start_script_fire, fn_start_entity_fire_vm});
    g_p4.bind.has_damage_ped = supported(base, {fn_apply_damage_ped, fn_set_ragdoll_impact});
    g_p4.bind.has_explode_veh = supported(base, {fn_explode_vehicle});
    g_p4.bind.has_cam_shake = supported(base, {fn_shake_cam, fn_stop_cam_shake});
    g_p4.bind.has_water = supported(base, {fn_is_entity_in_water});
    return true;
}

inline GameRef pack_v3(Vec3 v) noexcept {
    const waypoint_detail::Vector w{{v.x, v.y, v.z}, 0.0f};
    return w.cells();
}

inline Vec3 get_entity_velocity_world(std::uintptr_t base, const GameRef& ref) noexcept {
    if (!g_p4.bind.has_vel || ref.empty()) return {0.0f, 0.0f, 0.0f};
    const auto v = guarded_ammo_vm<waypoint_detail::Vector>(base, fn_get_entity_vel, ref.a, ref.b, 0u).value;
    if (!valid_position(v)) return {0.0f, 0.0f, 0.0f};
    return {v.x, v.y, v.z};
}

inline void set_entity_velocity_world(std::uintptr_t base, const GameRef& ref, Vec3 v) noexcept {
    if (!g_p4.bind.has_vel || ref.empty() || !v3_valid(v)) return;
    const auto p = pack_v3(v);
    guarded_ammo_vm(base, fn_set_entity_vel, ref.a, ref.b, p.a, p.b);
}

inline void set_entity_coords_direct(std::uintptr_t base, const GameRef& ref, Vec3 pos) noexcept {
    if (ref.empty() || !v3_valid(pos)) return;
    const auto p = pack_v3(pos);
    guarded_ammo_vm(base, noclip_detail::set_coords, ref.a, ref.b, p.a, p.b, 0u, 0u, 0u, cell(-1.0f));
}

inline void apply_entity_impulse(std::uintptr_t base, const GameRef& ref, Vec3 force, Vec3 offset) noexcept {
    if (!g_p4.bind.has_force || ref.empty() || !v3_valid(force)) return;
    const auto pf = pack_v3(force);
    const auto po = pack_v3(offset);
    guarded_ammo_vm(
        base, fn_apply_force,
        ref.a, ref.b, 1u,
        pf.a, pf.b,
        po.a, po.b,
        0u, 0u, 1u, 1u, 0u, 1u);
}

inline void apply_entity_impulse_com(std::uintptr_t base, const GameRef& ref, Vec3 force) noexcept {
    if (!g_p4.bind.has_force || ref.empty() || !v3_valid(force)) return;
    const auto pf = pack_v3(force);
    guarded_ammo_vm(base, fn_apply_force_com, ref.a, ref.b, 1u, pf.a, pf.b, 0u, 1u, 1u, 0u);
}

inline bool read_camera_pose(std::uintptr_t base, Vec3& out_pos, float& out_pitch, float& out_yaw) noexcept {
    Position cam_p{};
    Position cam_r{};
    if (esp_v1::bind_state.has_final_cam) {
        cam_p = guarded_ammo_vm<noclip_detail::Vector>(base, esp_v1::final_cam_coord).value;
        cam_r = guarded_ammo_vm<noclip_detail::Vector>(base, esp_v1::final_cam_rot, 2u).value;
    } else {
        if (esp_v1::bind_state.has_gameplay_cam_coord) {
            cam_p = guarded_ammo_vm<noclip_detail::Vector>(base, esp_v1::gameplay_cam_coord).value;
        }
        cam_r = guarded_ammo_vm<noclip_detail::Vector>(base, noclip_detail::camera_rotation, 2u).value;
    }
    if (!valid_position(cam_p) || !std::isfinite(cam_r.x) || !std::isfinite(cam_r.z)) return false;
    out_pos = {cam_p.x, cam_p.y, cam_p.z};
    out_pitch = cam_r.x;
    out_yaw = cam_r.z;
    return true;
}

// 带表面法线的 3D 物理射线探测（复用 esp_v1 已验证的同步 shapetest 入口）
inline LosNormalHit run_los_probe_normal(
    std::uintptr_t base,
    Vec3 from,
    Vec3 to,
    std::uint32_t hit_flags,
    GameRef ignore_ref) noexcept {
    LosNormalHit res{};
    if (!esp_v1::bind_state.has_raycast || !v3_valid(from) || !v3_valid(to)) return res;
    const auto f_cells = pack_v3(from);
    const auto t_cells = pack_v3(to);
    const auto test = guarded_ammo_vm<std::int32_t>(
        base, esp_v1::los_probe_sync,
        f_cells.a, f_cells.b, t_cells.a, t_cells.b,
        hit_flags, ignore_ref.a, ignore_ref.b, 0u);
    if (test == 0) return res;

    std::uint32_t hit_u32 = 0;
    alignas(16) float end_v4[4]{};
    alignas(16) float norm_v4[4]{};
    GameRef ent_ref{};
    const auto status = guarded_ammo_vm<std::int32_t>(
        base, esp_v1::shape_test_result,
        test,
        reinterpret_cast<Cell>(&hit_u32),
        reinterpret_cast<Cell>(end_v4),
        reinterpret_cast<Cell>(norm_v4),
        reinterpret_cast<Cell>(&ent_ref),
        0u);
    if (status != 2 || hit_u32 == 0) return res;

    res.hit = true;
    res.pos = {end_v4[0], end_v4[1], end_v4[2]};
    res.norm = v3_norm({norm_v4[0], norm_v4[1], norm_v4[2]}, {0.0f, 0.0f, 1.0f});
    res.dist = v3_len(v3_sub(res.pos, from));

    if (!ent_ref.empty()) {
        const auto ent = resolve_entity_ref(base, ent_ref);
        std::uint32_t h = 0;
        if (ent && read_game_value(ent + 0x9C, h)) {
            const unsigned k = (h >> 17) & 0x1Fu;
            if ((k == 3u && valid_ped(base, h) == ent) ||
                (k == vehicle_kind && valid_entity(base, h, vehicle_kind) == ent) ||
                (k == 4u && valid_entity(base, h, 4u) == ent)) {
                res.entity = ent;
                res.handle = h;
                res.kind = k;
            }
        }
    }
    return res;
}

// 载具池近距 OBB 射线补偿：防止车窗/轮拱漏穿（参考 GPL-3.0 grapple_hook.luau）
inline LosNormalHit raycast_vehicle_pool_obb(
    std::uintptr_t base,
    Vec3 from,
    Vec3 dir,
    float max_dist,
    std::uintptr_t skip_veh) noexcept {
    LosNormalHit best{};
    best.dist = max_dist;
    EntityPoolHeader header{};
    if (!esp_v1::read_pool_header(base, vehicle_kind, header)) return best;

    constexpr std::uint32_t batch = 64;
    std::uint32_t marks[batch]{};
    for (std::uint32_t begin = 0; begin < header.count; begin += batch) {
        const auto take = (header.count - begin) < batch ? (header.count - begin) : batch;
        SIZE_T got = 0;
        if (!ReadProcessMemory(GetCurrentProcess(),
                reinterpret_cast<const void*>(header.marks + std::uintptr_t(begin) * sizeof(marks[0])),
                marks, take * sizeof(marks[0]), &got) || got != take * sizeof(marks[0])) {
            break;
        }
        for (std::uint32_t j = 0; j < take; ++j) {
            if ((marks[j] & header.occupied_mask) != header.occupied_mask) continue;
            const auto idx = begin + j;
            const auto veh = header.entries + std::uintptr_t(idx) * header.stride;
            if (veh == skip_veh) continue;
            std::uint32_t h = 0;
            Position vp{};
            if (!read_game_value(veh + 0x9C, h) || ((h >> 17) & 0x1Fu) != vehicle_kind ||
                (h & 0x1FFFFu) != idx || !police_v24::read_position(veh, vp)) {
                continue;
            }
            const Vec3 center = v3_from_pos(vp);
            const Vec3 rel = v3_sub(center, from);
            const float proj = v3_dot(rel, dir);
            if (proj < 0.5f || proj > best.dist + 7.5f) continue;
            const float perp2 = v3_len_sq(rel) - proj * proj;
            if (perp2 > 36.0f) continue;

            // 读取载具实时旋转基向量（+0x40 right, +0x50 fwd, +0x60 up）
            float rx[3]{}, fx[3]{}, ux[3]{};
            if (!read_game_value(veh + 0x40, rx) ||
                !read_game_value(veh + 0x50, fx) ||
                !read_game_value(veh + 0x60, ux)) {
                continue;
            }
            const Vec3 ax[3] = {
                v3_norm({rx[0], rx[1], rx[2]}, {1.0f, 0.0f, 0.0f}),
                v3_norm({fx[0], fx[1], fx[2]}, {0.0f, 1.0f, 0.0f}),
                v3_norm({ux[0], ux[1], ux[2]}, {0.0f, 0.0f, 1.0f}),
            };
            // 标准车体半包络（宽 1.15m / 长 2.55m / 高 0.95m）
            const float ext[3] = {1.15f, 2.55f, 0.95f};
            const Vec3 ow = v3_sub(from, center);
            float t_min = 0.0f, t_max = best.dist;
            int hit_axis = 0;
            float hit_sign = 1.0f;
            bool miss = false;
            for (int a = 0; a < 3; ++a) {
                const float o_l = v3_dot(ow, ax[a]);
                const float d_l = v3_dot(dir, ax[a]);
                if (std::fabs(d_l) < 1e-5f) {
                    if (o_l < -ext[a] || o_l > ext[a]) { miss = true; break; }
                } else {
                    const float inv_d = 1.0f / d_l;
                    float t1 = (-ext[a] - o_l) * inv_d;
                    float t2 = (ext[a] - o_l) * inv_d;
                    float s = -1.0f;
                    if (t1 > t2) {
                        const float tmp = t1; t1 = t2; t2 = tmp;
                        s = 1.0f;
                    }
                    if (t1 > t_min) { t_min = t1; hit_axis = a; hit_sign = s; }
                    if (t2 < t_max) t_max = t2;
                    if (t_min > t_max) { miss = true; break; }
                }
            }
            if (!miss && t_min >= 0.4f && t_min < best.dist) {
                best.hit = true;
                best.dist = t_min;
                best.pos = v3_add(from, v3_mul(dir, t_min));
                best.norm = v3_mul(ax[hit_axis], hit_sign);
                best.entity = veh;
                best.handle = h;
                best.kind = vehicle_kind;
            }
        }
    }
    return best;
}

inline std::uintptr_t resolve_tracked_entity(std::uintptr_t base, std::uint32_t handle, unsigned kind) noexcept {
    if (!handle) return 0;
    if (kind == 3u) return valid_ped(base, handle);
    if (kind == vehicle_kind) return valid_entity(base, handle, vehicle_kind);
    if (kind == 4u) return valid_entity(base, handle, 4u);
    return 0;
}

inline bool make_anchor_node(std::uintptr_t base, const LosNormalHit& h, AnchorNode& out) noexcept {
    out = {};
    if (!h.hit || !v3_valid(h.pos)) return false;
    out.active = true;
    out.world_pos = h.pos;
    out.world_norm = h.norm;
    out.handle = h.handle;
    out.kind = h.kind;
    out.is_dynamic = (h.kind == vehicle_kind || h.kind == 3u || h.kind == 4u) && h.handle != 0u;
    if (out.is_dynamic && h.entity && g_p4.bind.has_offset) {
        const auto ref = wardrobe_v22::ref_of(base, h.entity);
        if (!ref.empty()) {
            const auto p = pack_v3(h.pos);
            const auto lo = guarded_ammo_vm<waypoint_detail::Vector>(
                base, fn_get_offset_local, ref.a, ref.b, p.a, p.b).value;
            if (valid_position(lo) && (lo.x * lo.x + lo.y * lo.y + lo.z * lo.z) < 900.0f) {
                out.local_off = {lo.x, lo.y, lo.z};
                out.has_local_off = true;
            }
        }
    }
    return true;
}

inline bool refresh_anchor_node(std::uintptr_t base, AnchorNode& node, Vec3& out_vel) noexcept {
    out_vel = {0.0f, 0.0f, 0.0f};
    if (!node.active) return false;
    if (!node.is_dynamic) return true;
    const auto ent = resolve_tracked_entity(base, node.handle, node.kind);
    if (!ent) return false;
    const auto ref = wardrobe_v22::ref_of(base, ent);
    if (ref.empty()) return false;
    if (node.has_local_off && g_p4.bind.has_offset) {
        const auto lo = pack_v3(node.local_off);
        const auto wp = guarded_ammo_vm<waypoint_detail::Vector>(
            base, fn_get_offset_world, ref.a, ref.b, lo.a, lo.b).value;
        if (valid_position(wp)) node.world_pos = {wp.x, wp.y, wp.z};
    } else {
        Position p{};
        if (police_v24::read_position(ent, p)) node.world_pos = {p.x, p.y, p.z + 0.45f};
    }
    out_vel = get_entity_velocity_world(base, ref);
    return true;
}

inline void wake_dynamic_vehicle(std::uintptr_t base, std::uintptr_t veh, const GameRef& vref) noexcept {
    if (!veh || vref.empty()) return;
    if (esp_cyberware::cw_bind.has_freeze) {
        guarded_ammo_vm(base, esp_cyberware::fn_freeze_entity_position, vref.a, vref.b, 0u);
    }
    if (g_p4.bind.has_physics_wake) {
        guarded_ammo_vm(base, fn_set_entity_dynamic, vref.a, vref.b, 1u);
        guarded_ammo_vm(base, fn_set_veh_handbrake, vref.a, vref.b, 0u);
        guarded_ammo_vm(base, fn_activate_physics, vref.a, vref.b);
    }
}

// ============================================================================
// 5. 玩家物理 / 碰撞 / 无敌 / 免疫权属管理与当帧完整还原
// ============================================================================

inline void acquire_player_god_proofs(std::uintptr_t base, const GameRef& me_ref) noexcept {
    if (!g_p4.bind.has_proofs || me_ref.empty()) return;
    if (!g_p4.owned.invincible_owned) {
        const auto dmg_ok = guarded_ammo_vm<std::uint8_t>(base, can_be_damaged, me_ref.a, me_ref.b);
        if (dmg_ok != 0u) {
            guarded_ammo_vm(base, set_invincible, me_ref.a, me_ref.b, 1u);
            guarded_ammo_vm(base, fn_set_can_be_damaged, me_ref.a, me_ref.b, 0u);
            g_p4.owned.invincible_owned = true;
            g_p4.owned.damageable_owned = true;
        }
    } else {
        guarded_ammo_vm(base, set_invincible, me_ref.a, me_ref.b, 1u);
        guarded_ammo_vm(base, fn_set_can_be_damaged, me_ref.a, me_ref.b, 0u);
    }
    if (g_p4.owned.proofs_owned_mask == 0u) {
        const auto cur_proofs = guarded_ammo_vm<std::uint32_t>(base, fn_get_entity_proofs, me_ref.a, me_ref.b);
        const auto add_mask = kAllProofMask & ~cur_proofs;
        if (add_mask != 0u) {
            guarded_ammo_vm(base, fn_set_entity_proofs, me_ref.a, me_ref.b, add_mask, 1u);
            g_p4.owned.proofs_owned_mask = add_mask;
        }
    }
    if (!g_p4.owned.ragdoll_disabled) {
        guarded_ammo_vm(base, set_can_ragdoll, me_ref.a, me_ref.b, 0u);
        g_p4.owned.ragdoll_disabled = true;
    }
}

inline void set_player_gravity_owned(std::uintptr_t base, const GameRef& me_ref, bool enable_gravity) noexcept {
    if (!g_p4.bind.has_gravity || me_ref.empty()) return;
    if (!enable_gravity) {
        guarded_ammo_vm(base, noclip_detail::set_gravity, me_ref.a, me_ref.b, 0u);
        guarded_ammo_vm(base, fn_set_entity_has_grav, me_ref.a, me_ref.b, 0u);
        g_p4.owned.gravity_disabled = true;
    } else if (g_p4.owned.gravity_disabled) {
        guarded_ammo_vm(base, noclip_detail::set_gravity, me_ref.a, me_ref.b, 1u);
        guarded_ammo_vm(base, fn_set_entity_has_grav, me_ref.a, me_ref.b, 1u);
        g_p4.owned.gravity_disabled = false;
    }
}

inline void release_carried_vehicle(std::uintptr_t base, const GameRef& me_ref, bool throw_it, Vec3 aim_dir) noexcept {
    const auto vh = g_p4.carried_veh_handle;
    g_p4.carried_veh_handle = 0u;
    g_p4.owned.carried_veh_handle = 0u;
    if (!vh) return;
    const auto veh = valid_entity(base, vh, vehicle_kind);
    if (!veh) return;
    const auto vref = wardrobe_v22::ref_of(base, veh);
    if (vref.empty()) return;

    if (g_p4.bind.has_gravity) {
        guarded_ammo_vm(base, fn_set_veh_gravity, vref.a, vref.b, 1u);
        guarded_ammo_vm(base, fn_set_entity_has_grav, vref.a, vref.b, 1u);
    }
    if (g_p4.bind.has_collision && !me_ref.empty()) {
        guarded_ammo_vm(base, fn_set_entity_no_coll, me_ref.a, me_ref.b, vref.a, vref.b, 0u);
        guarded_ammo_vm(base, fn_set_entity_no_coll, vref.a, vref.b, me_ref.a, me_ref.b, 0u);
        guarded_ammo_vm(base, fn_set_entity_coll, vref.a, vref.b, 1u, 1u, 0u);
    }
    wake_dynamic_vehicle(base, veh, vref);

    if (throw_it && g_p4.bind.has_vel) {
        const Vec3 dir = v3_norm(aim_dir, {0.0f, 1.0f, 0.1f});
        const Vec3 hurl = {dir.x * 92.0f, dir.y * 92.0f, dir.z * 92.0f + 12.0f};
        set_entity_velocity_world(base, vref, hurl);
        const auto ang = pack_v3({3.2f, 1.8f, 2.4f});
        guarded_ammo_vm(base, fn_set_entity_ang_vel, vref.a, vref.b, ang.a, ang.b);
        apply_entity_impulse_com(base, vref, v3_mul(dir, 55.0f));
        if (g_p4.bind.has_cam_shake) {
            guarded_ammo_vm(base, fn_shake_cam, static_cast<Cell>(kShakeJoltHash), cell(0.75f));
        }
        emit_event(kEventThrow, "VEHICLE THROWN");
    }
}

inline void execute_full_player_restore(std::uintptr_t base, const GameRef& me_ref, float upright_yaw, bool reset_upright) noexcept {
    if (!g_p4.owned.any() && g_p4.carried_veh_handle == 0u && !reset_upright) return;
    const auto rep = plan_full_restore(g_p4.owned);
    if (rep.released_veh_handle != 0u || g_p4.carried_veh_handle != 0u) {
        if (g_p4.carried_veh_handle == 0u) g_p4.carried_veh_handle = rep.released_veh_handle;
        release_carried_vehicle(base, me_ref, false, {0.0f, 1.0f, 0.0f});
    }
    if (me_ref.empty()) return;
    if (rep.restored_freeze && esp_cyberware::cw_bind.has_freeze) {
        guarded_ammo_vm(base, esp_cyberware::fn_freeze_entity_position, me_ref.a, me_ref.b, 0u);
    }
    if (rep.restored_collision && g_p4.bind.has_collision) {
        guarded_ammo_vm(base, noclip_detail::set_collision, me_ref.a, me_ref.b, 1u, 1u);
        guarded_ammo_vm(base, fn_set_entity_coll, me_ref.a, me_ref.b, 1u, 1u, 0u);
    }
    if (rep.restored_gravity && g_p4.bind.has_gravity) {
        guarded_ammo_vm(base, noclip_detail::set_gravity, me_ref.a, me_ref.b, 1u);
        guarded_ammo_vm(base, fn_set_entity_has_grav, me_ref.a, me_ref.b, 1u);
    }
    if (reset_upright && g_p4.bind.has_rot) {
        const auto rot_p = pack_v3({0.0f, 0.0f, upright_yaw});
        guarded_ammo_vm(base, fn_set_entity_rot, me_ref.a, me_ref.b, rot_p.a, rot_p.b, 2u, 0u);
    }
    if (rep.cleared_proofs_mask != 0u && g_p4.bind.has_proofs) {
        guarded_ammo_vm(base, fn_set_entity_proofs, me_ref.a, me_ref.b, rep.cleared_proofs_mask, 0u);
    }
    if (rep.restored_invincible && g_p4.bind.has_proofs) {
        guarded_ammo_vm(base, set_invincible, me_ref.a, me_ref.b, 0u);
    }
    if (rep.restored_damageable && g_p4.bind.has_proofs) {
        guarded_ammo_vm(base, fn_set_can_be_damaged, me_ref.a, me_ref.b, 1u);
    }
    if (rep.restored_ragdoll) {
        guarded_ammo_vm(base, set_can_ragdoll, me_ref.a, me_ref.b, 1u);
    }
    if (g_p4.bind.has_cam_shake) {
        guarded_ammo_vm(base, fn_stop_cam_shake, 0u);
    }
}

// ============================================================================
// 6. 200m 磁力抓钩系统实现（单锚点飞索 + 自动翻檐 + 车顶冲浪 + 双锚点弹弓）
// ============================================================================

inline void release_grapple_zip_only(std::uintptr_t base, const GameRef& me_ref, bool keep_super_god) noexcept {
    if (g_p4.zip_anchor.active && g_p4.zip_anchor.kind == vehicle_kind && g_p4.zip_anchor.handle && !me_ref.empty()) {
        const auto veh = valid_entity(base, g_p4.zip_anchor.handle, vehicle_kind);
        if (veh && g_p4.bind.has_collision) {
            const auto vref = wardrobe_v22::ref_of(base, veh);
            if (!vref.empty()) {
                guarded_ammo_vm(base, fn_set_entity_no_coll, me_ref.a, me_ref.b, vref.a, vref.b, 0u);
            }
        }
    }
    g_p4.zip_anchor = {};
    g_p4.roof_veh_handle = 0u;
    g_p4.passive_roof_surfing = false;
    if (g_p4.sling_a.active && g_p4.sling_b.active) {
        g_p4.grapple_state = kGrappleSlingshotActive;
    } else if (g_p4.sling_a.active) {
        g_p4.grapple_state = kGrappleAnchorASet;
    } else {
        g_p4.grapple_state = kGrappleIdle;
    }
    if (!keep_super_god) {
        execute_full_player_restore(base, me_ref, 0.0f, false);
    } else if (!me_ref.empty()) {
        set_player_gravity_owned(base, me_ref, true);
    }
}

inline void release_grapple_all(std::uintptr_t base, const GameRef& me_ref, bool keep_super_god) noexcept {
    g_p4.sling_a = {};
    g_p4.sling_b = {};
    g_p4.sling_rest_len = 0.0f;
    g_p4.sling_start_len = 0.0f;
    g_p4.sling_at_min_sec = 0.0f;
    g_p4.sling_peak_spd = 0.0f;
    release_grapple_zip_only(base, me_ref, keep_super_god);
}

inline LosNormalHit probe_grapple_crosshair(
    std::uintptr_t base,
    Vec3 cam_pos,
    Vec3 cam_fwd,
    Vec3 cam_right,
    Vec3 cam_up,
    Vec3 player_pos,
    const GameRef& me_ref,
    float max_range) noexcept {
    const float skip = esp_v1::clamp_f(v3_dot(v3_sub(player_pos, cam_pos), cam_fwd) + 0.35f, 0.35f, 12.0f);
    const Vec3 from = v3_add(cam_pos, v3_mul(cam_fwd, skip));
    const Vec3 to = v3_add(from, v3_mul(cam_fwd, max_range));

    LosNormalHit vp_hit = run_los_probe_normal(base, from, to, kRayVehPed, me_ref);
    LosNormalHit w_hit = run_los_probe_normal(base, from, to, kRayWorldObj | 256u, me_ref);

    // 载具 OBB 穿透防护（确保车窗与薄车身也可稳定命中）
    const float obb_lim = w_hit.hit ? (w_hit.dist + 0.85f) : max_range;
    const LosNormalHit obb_hit = raycast_vehicle_pool_obb(base, from, cam_fwd, obb_lim, 0);
    if (obb_hit.hit && (!vp_hit.hit || obb_hit.dist < vp_hit.dist - 0.15f)) {
        vp_hit = obb_hit;
    }

    LosNormalHit chosen{};
    if (vp_hit.hit && (!w_hit.hit || vp_hit.dist <= w_hit.dist + 0.85f)) {
        chosen = vp_hit;
    } else if (w_hit.hit) {
        chosen = w_hit;
    }

    // 窄锥磁吸补偿（仅在主射线落空时启用 4 方向 0.6° 微偏移）
    if (!chosen.hit) {
        const float offs[4][2] = {{0.011f, 0.0f}, {-0.011f, 0.0f}, {0.0f, 0.011f}, {0.0f, -0.011f}};
        for (int k = 0; k < 4; ++k) {
            const Vec3 dir = v3_norm(v3_add(cam_fwd, v3_add(v3_mul(cam_right, offs[k][0]), v3_mul(cam_up, offs[k][1]))), cam_fwd);
            const LosNormalHit c = run_los_probe_normal(base, from, v3_add(from, v3_mul(dir, max_range)), kRayAllTargets, me_ref);
            if (c.hit) { chosen = c; break; }
        }
    }

    if (chosen.hit) {
        const float d_me = v3_len(v3_sub(chosen.pos, player_pos));
        if (d_me < kGrappleMinRangeM || d_me > max_range) {
            chosen = {};
        } else {
            chosen.dist = d_me;
        }
    }
    return chosen;
}

// 探测屋顶檐口水平落脚面
inline bool find_rooftop_ledge(
    std::uintptr_t base,
    Vec3 wall_pos,
    Vec3 wall_norm,
    float waist_z,
    const GameRef& me_ref,
    Vec3& out_top) noexcept {
    if (wall_norm.z >= 0.58f && wall_pos.z >= waist_z - 0.25f) {
        const LosNormalHit head = run_los_probe_normal(
            base, {wall_pos.x, wall_pos.y, wall_pos.z + 0.22f}, {wall_pos.x, wall_pos.y, wall_pos.z + 1.45f}, kRaySolid, me_ref);
        if (!head.hit) {
            out_top = wall_pos;
            return true;
        }
    }
    const Vec3 nf = v3_norm({wall_norm.x, wall_norm.y, 0.0f}, {0.0f, 1.0f, 0.0f});
    const float heights[4] = {0.45f, 1.15f, 1.95f, 2.85f};
    const float base_z = (wall_pos.z - 0.30f > waist_z - 0.20f) ? (wall_pos.z - 0.30f) : (waist_z - 0.20f);
    for (int i = 0; i < 4; ++i) {
        const float pz = base_z + heights[i];
        const Vec3 p_from{wall_pos.x + nf.x * 0.55f, wall_pos.y + nf.y * 0.55f, pz};
        const Vec3 p_to{wall_pos.x - nf.x * 0.65f, wall_pos.y - nf.y * 0.65f, pz};
        if (run_los_probe_normal(base, p_from, p_to, kRaySolid, me_ref).hit) continue;
        const Vec3 d_from{wall_pos.x - nf.x * 0.45f, wall_pos.y - nf.y * 0.45f, pz + 0.18f};
        const Vec3 d_to{wall_pos.x - nf.x * 0.45f, wall_pos.y - nf.y * 0.45f, waist_z - 0.20f};
        const LosNormalHit top = run_los_probe_normal(base, d_from, d_to, kRaySolid, me_ref);
        if (top.hit && top.norm.z >= 0.58f && top.pos.z >= waist_z - 0.20f) {
            const LosNormalHit head = run_los_probe_normal(
                base, {top.pos.x, top.pos.y, top.pos.z + 0.22f}, {top.pos.x, top.pos.y, top.pos.z + 1.45f}, kRaySolid, me_ref);
            if (!head.hit) {
                out_top = top.pos;
                return true;
            }
        }
    }
    return false;
}

inline void apply_tether_pull_entity(
    std::uintptr_t base,
    AnchorNode& node,
    Vec3 dir,
    float pull_mag,
    std::uintptr_t me_ped) noexcept {
    if (!node.is_dynamic || !node.handle) return;
    const auto ent = resolve_tracked_entity(base, node.handle, node.kind);
    if (!ent || ent == me_ped) return;
    const auto ref = wardrobe_v22::ref_of(base, ent);
    if (ref.empty()) return;

    const float scaled = pull_mag * 0.55f;
    if (scaled < 0.35f) return;

    if (node.kind == 3u) {
        if (g_p4.bind.has_damage_ped) {
            guarded_ammo_vm(base, fn_set_ragdoll_impact, ref.a, ref.b, 1u);
        }
        esp_cyberware::safe_ped_ragdoll(base, ent, node.handle);
        const Vec3 cur_v = get_entity_velocity_world(base, ref);
        if (v3_dot(cur_v, dir) < 18.0f) {
            const float f = esp_v1::clamp_f(scaled, 1.5f, 14.5f);
            apply_entity_impulse(base, ref, {dir.x * f, dir.y * f, dir.z * f + 1.25f}, {0.0f, 0.0f, 0.2f});
        }
    } else if (node.kind == vehicle_kind) {
        if (!node.woken) {
            wake_dynamic_vehicle(base, ent, ref);
            node.woken = true;
        }
        const Vec3 cur_v = get_entity_velocity_world(base, ref);
        const float cur_spd = v3_len(cur_v);
        const float along = v3_dot(cur_v, dir);
        if (cur_spd < 0.8f && g_p4.bind.has_physics_wake) {
            guarded_ammo_vm(base, fn_set_veh_handbrake, ref.a, ref.b, 0u);
            guarded_ammo_vm(base, fn_activate_physics, ref.a, ref.b);
        }
        if (along < 24.0f) {
            const float boost = cur_spd < 1.2f ? 1.40f : 1.0f;
            const float fade = esp_v1::clamp_f((24.0f - (along > 0.0f ? along : 0.0f)) / 8.0f, 0.25f, 1.0f);
            const float f = esp_v1::clamp_f(scaled * boost, 2.0f, 15.5f) * fade;
            const float lift = cur_spd < 1.5f ? 0.65f : 0.22f;
            const Vec3 off = node.has_local_off
                ? v3_make(esp_v1::clamp_f(node.local_off.x * 0.3f, -0.7f, 0.7f),
                          esp_v1::clamp_f(node.local_off.y * 0.3f, -0.9f, 0.9f), 0.15f)
                : v3_make(0.0f, 0.0f, 0.15f);
            apply_entity_impulse(base, ref, {dir.x * f, dir.y * f, dir.z * f + lift}, off);
        }
    } else if (node.kind == 4u) {
        if (esp_cyberware::cw_bind.has_freeze) {
            guarded_ammo_vm(base, esp_cyberware::fn_freeze_entity_position, ref.a, ref.b, 0u);
        }
        if (g_p4.bind.has_physics_wake) {
            guarded_ammo_vm(base, fn_activate_physics, ref.a, ref.b);
        }
        const float f = esp_v1::clamp_f(scaled * 0.9f, 1.2f, 11.0f);
        apply_entity_impulse(base, ref, {dir.x * f, dir.y * f, dir.z * f + 0.35f}, {0.0f, 0.0f, 0.0f});
    }
}

inline void step_grapple(
    std::uintptr_t base,
    const PlayerToken& me,
    const GameRef& me_ref,
    Vec3 player_pos,
    Vec3 cam_pos,
    Vec3 cam_fwd,
    Vec3 cam_right,
    Vec3 cam_up,
    std::uint32_t flags,
    std::uint32_t action_bits,
    float dt,
    ULONGLONG now_ms,
    V5Phase4HudOut& out) noexcept {
    out.grapple_enabled = 1u;

    // 主动释放脉冲
    if ((action_bits & kActGrappleRelease) != 0u) {
        if (g_p4.grapple_state == kGrappleRoofSurfing) {
            set_entity_velocity_world(base, me_ref, {cam_fwd.x * 8.0f, cam_fwd.y * 8.0f, 7.5f});
        }
        release_grapple_all(base, me_ref, false);
        set_status_tag("GRAPPLE RELEASED");
        out.grapple_state = kGrappleIdle;
        return;
    }

    // 玩家在载具内时暂停单兵抓钩（不影响已有双锚点弹弓）
    const bool in_veh = guarded_ammo_vm<std::uint8_t>(base, in_vehicle, me_ref.a, me_ref.b, 0u, 0u, 0u) != 0u;
    const LosNormalHit aim = in_veh
        ? LosNormalHit{}
        : probe_grapple_crosshair(base, cam_pos, cam_fwd, cam_right, cam_up, player_pos, me_ref, kGrappleMaxRangeM);

    // 脉冲 1：单锚点发射飞索（保留已成型的双锚点弹弓，支持边弹弓边飞索）
    if ((action_bits & kActGrappleFireZip) != 0u && !in_veh && aim.hit) {
        if (g_p4.grapple_state == kGrappleZipping || g_p4.grapple_state == kGrappleVaulting || g_p4.grapple_state == kGrappleRoofSurfing) {
            release_grapple_zip_only(base, me_ref, false);
        } else if (g_p4.grapple_state == kGrappleAnchorASet && !g_p4.sling_b.active) {
            g_p4.sling_a = {};
        }
        AnchorNode node{};
        if (make_anchor_node(base, aim, node)) {
            g_p4.zip_anchor = node;
            g_p4.zip_start_ms = now_ms;
            g_p4.grapple_state = kGrappleZipping;
            g_p4.roof_veh_handle = 0u;
            g_p4.passive_roof_surfing = false;

            acquire_player_god_proofs(base, me_ref);
            set_player_gravity_owned(base, me_ref, false);

            // 地面或水中起飞离地补偿，防止擦地阻力卡顿
            Vec3 launch_pos = player_pos;
            const bool wet = g_p4.bind.has_water &&
                guarded_ammo_vm<std::uint8_t>(base, fn_is_entity_in_water, me_ref.a, me_ref.b) != 0u;
            if (wet) {
                launch_pos.z += 0.95f;
                set_entity_coords_direct(base, me_ref, launch_pos);
            } else {
                const LosNormalHit ground = run_los_probe_normal(
                    base, launch_pos, {launch_pos.x, launch_pos.y, launch_pos.z - 1.8f}, kRaySolid, me_ref);
                if (ground.hit && (launch_pos.z - ground.pos.z) < 1.35f) {
                    launch_pos.z = ground.pos.z + 1.45f;
                    set_entity_coords_direct(base, me_ref, launch_pos);
                }
            }
            if (node.kind == vehicle_kind && node.handle && g_p4.bind.has_collision) {
                const auto veh = valid_entity(base, node.handle, vehicle_kind);
                if (veh) {
                    const auto vref = wardrobe_v22::ref_of(base, veh);
                    if (!vref.empty()) {
                        guarded_ammo_vm(base, fn_set_entity_no_coll, me_ref.a, me_ref.b, vref.a, vref.b, 1u);
                    }
                }
            }
            Vec3 anchor_vel{};
            refresh_anchor_node(base, g_p4.zip_anchor, anchor_vel);
            g_p4.zip_vel = compute_grapple_zip_velocity(launch_pos, g_p4.zip_anchor.world_pos, anchor_vel, {0.0f, 0.0f, 6.0f}, 0.05f);
            set_entity_velocity_world(base, me_ref, g_p4.zip_vel);
            emit_event(kEventZip, "MAG-ZIP ENGAGED");
        }
    }

    // 脉冲 2：双锚点弹弓（第 1 下锁锚点 A，第 2 下锁锚点 B 并启动高张力互拉）
    if ((action_bits & kActGrappleFireDual) != 0u && !in_veh && aim.hit) {
        if (!g_p4.sling_a.active || g_p4.sling_b.active) {
            if (aim.dist <= kSlingshotMaxRangeM) {
                g_p4.sling_b = {};
                if (make_anchor_node(base, aim, g_p4.sling_a)) {
                    g_p4.grapple_state = kGrappleAnchorASet;
                    set_status_tag("ANCHOR A LOCKED");
                }
            }
        } else {
            const float d12 = v3_len(v3_sub(aim.pos, g_p4.sling_a.world_pos));
            const bool same_ent = (g_p4.sling_a.handle != 0u && g_p4.sling_a.handle == aim.handle);
            if (!same_ent && d12 >= kSlingshotMinLenM && d12 <= kSlingshotMaxRangeM) {
                if (make_anchor_node(base, aim, g_p4.sling_b)) {
                    g_p4.sling_start_len = d12;
                    g_p4.sling_rest_len = d12;
                    g_p4.sling_at_min_sec = 0.0f;
                    g_p4.sling_peak_spd = 0.0f;
                    g_p4.sling_start_ms = now_ms;
                    g_p4.grapple_state = kGrappleSlingshotActive;
                    emit_event(kEventSlingshot, "DUAL SLINGSHOT");
                }
            } else {
                g_p4.sling_a = {};
                g_p4.grapple_state = kGrappleIdle;
                set_status_tag("ANCHOR CANCELLED");
            }
        }
    }

    // 持续推进双锚点弹弓物理
    if (g_p4.sling_a.active && g_p4.sling_b.active) {
        Vec3 vel_a{}, vel_b{};
        const bool ok_a = refresh_anchor_node(base, g_p4.sling_a, vel_a);
        const bool ok_b = refresh_anchor_node(base, g_p4.sling_b, vel_b);
        if (!ok_a || !ok_b) {
            g_p4.sling_a = {};
            g_p4.sling_b = {};
            if (g_p4.grapple_state == kGrappleSlingshotActive) g_p4.grapple_state = kGrappleIdle;
        } else {
            const float spd_a = g_p4.sling_a.is_dynamic ? v3_len(vel_a) : 0.0f;
            const float spd_b = g_p4.sling_b.is_dynamic ? v3_len(vel_b) : 0.0f;
            const float max_spd = spd_a > spd_b ? spd_a : spd_b;
            if (max_spd > g_p4.sling_peak_spd) g_p4.sling_peak_spd = max_spd;

            const float elapsed_s = static_cast<float>(now_ms - g_p4.sling_start_ms) * 0.001f;
            const bool has_veh = (g_p4.sling_a.kind == vehicle_kind || g_p4.sling_b.kind == vehicle_kind);
            const auto step = evaluate_slingshot_step(
                g_p4.sling_a.world_pos, g_p4.sling_b.world_pos,
                g_p4.sling_rest_len, g_p4.sling_start_len,
                elapsed_s, g_p4.sling_at_min_sec, g_p4.sling_peak_spd, has_veh, dt);

            if (step.should_snap) {
                g_p4.sling_a = {};
                g_p4.sling_b = {};
                if (g_p4.grapple_state == kGrappleSlingshotActive) g_p4.grapple_state = kGrappleIdle;
                set_status_tag("SLINGSHOT SNAP");
            } else {
                const Vec3 dir_ba = v3_mul(step.dir_ab, -1.0f);
                if (g_p4.sling_a.is_dynamic && g_p4.sling_b.is_dynamic) {
                    apply_tether_pull_entity(base, g_p4.sling_a, step.dir_ab, step.pull_mag, me.player);
                    apply_tether_pull_entity(base, g_p4.sling_b, dir_ba, step.pull_mag, me.player);
                } else if (g_p4.sling_a.is_dynamic) {
                    apply_tether_pull_entity(base, g_p4.sling_a, step.dir_ab, step.pull_mag * 1.35f, me.player);
                } else if (g_p4.sling_b.is_dynamic) {
                    apply_tether_pull_entity(base, g_p4.sling_b, dir_ba, step.pull_mag * 1.35f, me.player);
                }
                out.grapple_dist_m = step.dist_m;
                out.grapple_tension_01 = step.tension_01;
            }
        }
    } else if (g_p4.sling_a.active) {
        Vec3 dummy_v{};
        if (!refresh_anchor_node(base, g_p4.sling_a, dummy_v) ||
            v3_len(v3_sub(g_p4.sling_a.world_pos, player_pos)) > kSlingshotSnapDistM) {
            g_p4.sling_a = {};
            if (g_p4.grapple_state == kGrappleAnchorASet) g_p4.grapple_state = kGrappleIdle;
        }
    }

    // 推进单锚点状态机（飞索 -> 自动翻檐 / 车顶冲浪）
    if (g_p4.grapple_state == kGrappleZipping) {
        Vec3 anchor_vel{};
        if (!refresh_anchor_node(base, g_p4.zip_anchor, anchor_vel) || (now_ms - g_p4.zip_start_ms) > 12000ull) {
            release_grapple_zip_only(base, me_ref, false);
        } else {
            acquire_player_god_proofs(base, me_ref);
            Vec3 target_pt = g_p4.zip_anchor.world_pos;
            if (g_p4.zip_anchor.kind == vehicle_kind) {
                target_pt.z += 1.25f;
            } else if (g_p4.zip_anchor.kind == 0u || g_p4.zip_anchor.kind == 4u) {
                target_pt = v3_add(target_pt, v3_mul(g_p4.zip_anchor.world_norm, 0.75f));
            }
            const float dist = v3_len(v3_sub(target_pt, player_pos));
            const float veh_spd = (g_p4.zip_anchor.kind == vehicle_kind) ? v3_len(anchor_vel) : 0.0f;
            const float arrive_r = (g_p4.zip_anchor.kind == vehicle_kind)
                ? esp_v1::clamp_f(2.8f + veh_spd * 0.14f, 2.8f, 6.5f)
                : (g_p4.zip_anchor.kind == 3u ? 2.1f : 1.45f);

            const bool is_static = (g_p4.zip_anchor.kind == 0u || g_p4.zip_anchor.kind == 4u);
            float raw_d = dist;
            if (should_trigger_rooftop_vault(player_pos, g_p4.zip_anchor.world_pos, g_p4.zip_anchor.world_norm, is_static, &raw_d)) {
                Vec3 ledge_top{};
                if (find_rooftop_ledge(base, g_p4.zip_anchor.world_pos, g_p4.zip_anchor.world_norm, player_pos.z, me_ref, ledge_top)) {
                    g_p4.vault_ledge_top = ledge_top;
                    g_p4.vault_wall_norm = g_p4.zip_anchor.world_norm;
                    g_p4.vault_start_ms = now_ms;
                    g_p4.vault_climb_sent = false;
                    g_p4.grapple_state = kGrappleVaulting;
                    set_player_gravity_owned(base, me_ref, true);
                    const Vec3 arc_v = compute_vault_arc_velocity(player_pos, ledge_top, g_p4.zip_anchor.world_norm);
                    set_entity_velocity_world(base, me_ref, arc_v);
                    emit_event(kEventVault, "ROOFTOP VAULT");
                } else {
                    // 垂直墙面顶端无平台，给予向上跃起惯性后安全脱离
                    set_player_gravity_owned(base, me_ref, true);
                    set_entity_velocity_world(base, me_ref, {g_p4.zip_vel.x * 0.35f, g_p4.zip_vel.y * 0.35f, 6.5f});
                    release_grapple_zip_only(base, me_ref, false);
                }
            } else if (dist <= arrive_r) {
                if (g_p4.zip_anchor.kind == 3u && g_p4.zip_anchor.handle) {
                    // Ped 撞飞（Bowling）
                    const auto tped = valid_ped(base, g_p4.zip_anchor.handle);
                    if (tped && tped != me.player) {
                        const auto tref = wardrobe_v22::ref_of(base, tped);
                        if (!tref.empty()) {
                            esp_cyberware::safe_ped_ragdoll(base, tped, g_p4.zip_anchor.handle);
                            if (g_p4.bind.has_damage_ped) {
                                guarded_ammo_vm(base, fn_apply_damage_ped, tref.a, tref.b, 65u, 0u, me_ref.a, me_ref.b, 0u, static_cast<Cell>(kWeaponRammedHash));
                            }
                            const Vec3 fdir = v3_norm({g_p4.zip_vel.x, g_p4.zip_vel.y, 0.0f}, {0.0f, 1.0f, 0.0f});
                            apply_entity_impulse(base, tref, {fdir.x * 24.0f, fdir.y * 24.0f, 7.5f}, {0.0f, 0.0f, 0.3f});
                        }
                    }
                    set_entity_velocity_world(base, me_ref, {0.0f, 0.0f, 1.2f});
                    release_grapple_zip_only(base, me_ref, false);
                } else if (g_p4.zip_anchor.kind == vehicle_kind && g_p4.zip_anchor.handle) {
                    // 抵达载具：切入车顶冲浪稳定模式
                    const auto veh = valid_entity(base, g_p4.zip_anchor.handle, vehicle_kind);
                    if (veh) {
                        const auto vref = wardrobe_v22::ref_of(base, veh);
                        if (!vref.empty() && g_p4.bind.has_collision) {
                            guarded_ammo_vm(base, fn_set_entity_no_coll, me_ref.a, me_ref.b, vref.a, vref.b, 0u);
                        }
                        g_p4.roof_veh_handle = g_p4.zip_anchor.handle;
                        g_p4.roof_local_off = {0.0f, 0.0f, 1.52f};
                        if (g_p4.bind.has_offset && !vref.empty()) {
                            const auto p = pack_v3(player_pos);
                            const auto lo = guarded_ammo_vm<waypoint_detail::Vector>(
                                base, fn_get_offset_local, vref.a, vref.b, p.a, p.b).value;
                            if (valid_position(lo)) {
                                g_p4.roof_local_off.x = esp_v1::clamp_f(lo.x, -0.85f, 0.85f);
                                g_p4.roof_local_off.y = esp_v1::clamp_f(lo.y, -1.20f, 1.20f);
                            }
                        }
                        g_p4.grapple_state = kGrappleRoofSurfing;
                        set_player_gravity_owned(base, me_ref, true);
                        set_status_tag("VEHICLE ROOF SURF");
                    } else {
                        release_grapple_zip_only(base, me_ref, false);
                    }
                } else {
                    release_grapple_zip_only(base, me_ref, false);
                }
            } else {
                // 持续飞索推进
                g_p4.zip_vel = compute_grapple_zip_velocity(player_pos, target_pt, anchor_vel, g_p4.zip_vel, dt);
                set_entity_velocity_world(base, me_ref, g_p4.zip_vel);
                if (g_p4.bind.has_rot) {
                    const float yaw = std::atan2(-g_p4.zip_vel.x, g_p4.zip_vel.y);
                    guarded_ammo_vm(base, fn_set_entity_heading, me_ref.a, me_ref.b, cell(yaw));
                }
                out.grapple_dist_m = dist;
                out.grapple_tension_01 = esp_v1::clamp_f(v3_len(g_p4.zip_vel) / 75.0f, 0.25f, 1.0f);
            }
        }
    } else if (g_p4.grapple_state == kGrappleVaulting) {
        const ULONGLONG age = now_ms - g_p4.vault_start_ms;
        if (!g_p4.vault_climb_sent && age >= 140ull && g_p4.bind.has_climb) {
            guarded_ammo_vm(base, fn_task_climb, me_ref.a, me_ref.b, 1u);
            g_p4.vault_climb_sent = true;
        }
        if (player_pos.z >= g_p4.vault_ledge_top.z + 0.55f || age >= 950ull) {
            release_grapple_zip_only(base, me_ref, false);
            set_status_tag("VAULT COMPLETE");
        }
    } else if (g_p4.grapple_state == kGrappleRoofSurfing) {
        const auto veh = valid_entity(base, g_p4.roof_veh_handle, vehicle_kind);
        if (!veh || in_veh) {
            release_grapple_zip_only(base, me_ref, false);
        } else {
            const auto vref = wardrobe_v22::ref_of(base, veh);
            if (vref.empty() || !g_p4.bind.has_offset) {
                release_grapple_zip_only(base, me_ref, false);
            } else {
                acquire_player_god_proofs(base, me_ref);
                // 车顶 WASD 移动 + 起跳离车
                if ((flags & kFlagFlightUp) != 0u) {
                    const Vec3 vv = get_entity_velocity_world(base, vref);
                    set_entity_velocity_world(base, me_ref, {vv.x * 0.5f + cam_fwd.x * 6.5f, vv.y * 0.5f + cam_fwd.y * 6.5f, 7.8f});
                    release_grapple_zip_only(base, me_ref, false);
                } else {
                    const float in_f = ((flags & kFlagFlightFwd) ? 1.0f : 0.0f) - ((flags & kFlagFlightBack) ? 1.0f : 0.0f);
                    const float in_r = ((flags & kFlagFlightRight) ? 1.0f : 0.0f) - ((flags & kFlagFlightLeft) ? 1.0f : 0.0f);
                    g_p4.roof_local_off.x = esp_v1::clamp_f(g_p4.roof_local_off.x + in_r * 2.6f * dt, -0.85f, 0.85f);
                    g_p4.roof_local_off.y = esp_v1::clamp_f(g_p4.roof_local_off.y + in_f * 2.6f * dt, -1.20f, 1.20f);
                    const auto lo = pack_v3(g_p4.roof_local_off);
                    const auto wp = guarded_ammo_vm<waypoint_detail::Vector>(
                        base, fn_get_offset_world, vref.a, vref.b, lo.a, lo.b).value;
                    if (valid_position(wp)) {
                        set_entity_coords_direct(base, me_ref, {wp.x, wp.y, wp.z});
                        const Vec3 vv = get_entity_velocity_world(base, vref);
                        set_entity_velocity_world(base, me_ref, vv);
                    }
                }
            }
        }
    } else if (g_p4.grapple_state == kGrappleIdle && !in_veh) {
        // 被动车顶冲浪稳定：若玩家自然站立在行驶车辆顶部，自动锁稳防滑落；离车当帧立刻还原布娃娃权属
        bool now_passive = false;
        const LosNormalHit under = run_los_probe_normal(
            base, {player_pos.x, player_pos.y, player_pos.z + 0.1f}, {player_pos.x, player_pos.y, player_pos.z - 1.35f}, 2u, me_ref);
        if (under.hit && under.kind == vehicle_kind && under.handle && under.norm.z >= 0.72f) {
            const auto vref = wardrobe_v22::ref_of(base, under.entity);
            if (!vref.empty()) {
                const Vec3 vv = get_entity_velocity_world(base, vref);
                if (v3_len(vv) > 2.5f) {
                    set_entity_velocity_world(base, me_ref, vv);
                    if (!g_p4.owned.ragdoll_disabled) {
                        guarded_ammo_vm(base, set_can_ragdoll, me_ref.a, me_ref.b, 0u);
                        g_p4.owned.ragdoll_disabled = true;
                    }
                    now_passive = true;
                    out.grapple_state = kGrappleRoofSurfing;
                }
            }
        }
        if (g_p4.passive_roof_surfing && !now_passive && g_p4.owned.ragdoll_disabled) {
            guarded_ammo_vm(base, set_can_ragdoll, me_ref.a, me_ref.b, 1u);
            g_p4.owned.ragdoll_disabled = false;
        }
        g_p4.passive_roof_surfing = now_passive;
    }

    // 同步 HUD 投影坐标（240Hz Direct2D 绳索与锚点渲染）
    if (g_p4.grapple_state == kGrappleSlingshotActive && g_p4.sling_a.active && g_p4.sling_b.active) {
        float ax = 0.5f, ay = 0.5f, bx = 0.5f, by = 0.5f;
        const bool ok_a = esp_v1::project_point(base, pos_from_v3(g_p4.sling_a.world_pos), ax, ay, true);
        const bool ok_b = esp_v1::project_point(base, pos_from_v3(g_p4.sling_b.world_pos), bx, by, true);
        out.grapple_state = kGrappleSlingshotActive;
        if (ok_a && ok_b) {
            out.grapple_tether_visible = 1u;
            out.grapple_dual_visible = 1u;
            out.grapple_a_sx = ax; out.grapple_a_sy = ay;
            out.grapple_b_sx = bx; out.grapple_b_sy = by;
        }
    } else if (g_p4.grapple_state == kGrappleAnchorASet && g_p4.sling_a.active) {
        float ax = 0.5f, ay = 0.5f, bx = 0.5f, by = 0.5f;
        const bool ok_a = esp_v1::project_point(base, pos_from_v3(g_p4.sling_a.world_pos), ax, ay, true);
        const Vec3 preview_b = aim.hit ? aim.pos : v3_add(cam_pos, v3_mul(cam_fwd, 18.0f));
        const bool ok_b = esp_v1::project_point(base, pos_from_v3(preview_b), bx, by, true);
        out.grapple_state = kGrappleAnchorASet;
        out.grapple_dist_m = v3_len(v3_sub(preview_b, g_p4.sling_a.world_pos));
        out.grapple_tension_01 = 0.25f;
        if (ok_a) {
            out.grapple_tether_visible = 1u;
            out.grapple_dual_visible = 1u;
            out.grapple_a_sx = ax; out.grapple_a_sy = ay;
            out.grapple_b_sx = ok_b ? bx : 0.5f;
            out.grapple_b_sy = ok_b ? by : 0.5f;
        }
    } else if ((g_p4.grapple_state == kGrappleZipping || g_p4.grapple_state == kGrappleVaulting) && g_p4.zip_anchor.active) {
        float ax = 0.5f, ay = 0.5f, bx = 0.5f, by = 0.65f;
        const bool ok_a = esp_v1::project_point(base, pos_from_v3(g_p4.zip_anchor.world_pos), ax, ay, true);
        Position hand_p{player_pos.x, player_pos.y, player_pos.z + 0.35f};
        esp_v1::read_ped_bone_world(base, me.player, pos_from_v3(player_pos), kBoneRightHand, hand_p);
        esp_v1::project_point(base, hand_p, bx, by, true);
        out.grapple_state = g_p4.grapple_state;
        if (ok_a) {
            out.grapple_tether_visible = 1u;
            out.grapple_dual_visible = 0u;
            out.grapple_a_sx = ax; out.grapple_a_sy = ay;
            out.grapple_b_sx = bx; out.grapple_b_sy = by;
        }
    } else if (g_p4.grapple_state == kGrappleRoofSurfing) {
        out.grapple_state = kGrappleRoofSurfing;
    } else if (out.grapple_state != kGrappleRoofSurfing) {
        if (aim.hit) {
            float ax = 0.5f, ay = 0.5f;
            if (esp_v1::project_point(base, pos_from_v3(aim.pos), ax, ay, true)) {
                out.grapple_state = kGrappleAimValid;
                out.grapple_a_sx = ax;
                out.grapple_a_sy = ay;
                out.grapple_dist_m = aim.dist;
            }
        } else {
            out.grapple_state = kGrappleIdle;
        }
    }
}

// ============================================================================
// 7. 超人 / Apex 神明模式实现（飞行/音爆/撞击/举抛载具/扯出驾驶/四模式热视线）
// ============================================================================

inline void trigger_sonic_boom_shockwave(std::uintptr_t base, std::uintptr_t me_ped, Vec3 center, Vec3 dir) noexcept {
    if (g_p4.bind.has_cam_shake) {
        guarded_ammo_vm(base, fn_shake_cam, static_cast<Cell>(kShakeJoltHash), cell(1.15f));
    }
    // 零伤害隐形音爆气浪（声学 + 局部冲击反馈）
    if (esp_cyberware::cw_bind.has_explosion) {
        const auto coords = pack_v3(center);
        guarded_ammo_vm(base, esp_cyberware::fn_add_explosion,
            coords.a, coords.b, 3u, cell(0.0f), 1u, 1u, cell(0.45f));
    }
    // 径向推开 18m 内的路人与车辆
    const float r2 = 18.0f * 18.0f;
    EntityPoolHeader header{};
    if (esp_v1::read_pool_header(base, vehicle_kind, header)) {
        constexpr std::uint32_t batch = 64;
        std::uint32_t marks[batch]{};
        for (std::uint32_t begin = 0; begin < header.count; begin += batch) {
            const auto take = (header.count - begin) < batch ? (header.count - begin) : batch;
            SIZE_T got = 0;
            if (!ReadProcessMemory(GetCurrentProcess(),
                    reinterpret_cast<const void*>(header.marks + std::uintptr_t(begin) * sizeof(marks[0])),
                    marks, take * sizeof(marks[0]), &got) || got != take * sizeof(marks[0])) break;
            for (std::uint32_t j = 0; j < take; ++j) {
                if ((marks[j] & header.occupied_mask) != header.occupied_mask) continue;
                const auto idx = begin + j;
                const auto veh = header.entries + std::uintptr_t(idx) * header.stride;
                std::uint32_t h = 0;
                Position vp{};
                if (!read_game_value(veh + 0x9C, h) || ((h >> 17) & 0x1Fu) != vehicle_kind ||
                    (h & 0x1FFFFu) != idx || !police_v24::read_position(veh, vp)) continue;
                if (h == g_p4.carried_veh_handle) continue;
                const Vec3 d = v3_sub(v3_from_pos(vp), center);
                const float d2 = v3_len_sq(d);
                if (d2 < 0.25f || d2 > r2) continue;
                const auto vref = wardrobe_v22::ref_of(base, veh);
                if (vref.empty()) continue;
                wake_dynamic_vehicle(base, veh, vref);
                const Vec3 out_dir = v3_norm(v3_add(v3_norm(d, dir), v3_mul(dir, 0.45f)), dir);
                apply_entity_impulse_com(base, vref, {out_dir.x * 28.0f, out_dir.y * 28.0f, 9.0f});
            }
        }
    }
    if (esp_v1::read_pool_header(base, 3u, header)) {
        constexpr std::uint32_t batch = 64;
        std::uint32_t marks[batch]{};
        for (std::uint32_t begin = 0; begin < header.count; begin += batch) {
            const auto take = (header.count - begin) < batch ? (header.count - begin) : batch;
            SIZE_T got = 0;
            if (!ReadProcessMemory(GetCurrentProcess(),
                    reinterpret_cast<const void*>(header.marks + std::uintptr_t(begin) * sizeof(marks[0])),
                    marks, take * sizeof(marks[0]), &got) || got != take * sizeof(marks[0])) break;
            for (std::uint32_t j = 0; j < take; ++j) {
                if ((marks[j] & header.occupied_mask) != header.occupied_mask) continue;
                const auto idx = begin + j;
                const auto ped = header.entries + std::uintptr_t(idx) * header.stride;
                if (ped == me_ped) continue;
                std::uint32_t h = 0;
                Position pp{};
                if (!read_game_value(ped + 0x9C, h) || ((h >> 17) & 0x1Fu) != 3u ||
                    (h & 0x1FFFFu) != idx || !police_v24::read_position(ped, pp)) continue;
                const Vec3 d = v3_sub(v3_from_pos(pp), center);
                const float d2 = v3_len_sq(d);
                if (d2 < 0.25f || d2 > r2) continue;
                const auto pref = wardrobe_v22::ref_of(base, ped);
                if (pref.empty()) continue;
                esp_cyberware::safe_ped_ragdoll(base, ped, h);
                const Vec3 out_dir = v3_norm(d, dir);
                apply_entity_impulse(base, pref, {out_dir.x * 22.0f, out_dir.y * 22.0f, 8.0f}, {0.0f, 0.0f, 0.25f});
            }
        }
    }
}

// 高速撞穿车流与路人（参考 MIT Riptide hero.cpp throwWhatWeHit）
inline void step_superman_traffic_smash(
    std::uintptr_t base,
    std::uintptr_t me_ped,
    Vec3 here,
    Vec3 vel,
    ULONGLONG now_ms) noexcept {
    const float spd = v3_len(vel);
    if (spd < 18.0f || (now_ms - g_p4.last_smash_ms) < 45ull) return;
    g_p4.last_smash_ms = now_ms;

    const Vec3 dir = v3_norm(vel, {0.0f, 1.0f, 0.0f});
    const float reach = esp_v1::clamp_f(2.4f + spd * 0.025f, 2.4f, 6.5f);
    const float push_v = esp_v1::clamp_f(spd * 0.85f, 24.0f, 88.0f);

    EntityPoolHeader header{};
    if (esp_v1::read_pool_header(base, vehicle_kind, header)) {
        constexpr std::uint32_t batch = 64;
        std::uint32_t marks[batch]{};
        for (std::uint32_t begin = 0; begin < header.count; begin += batch) {
            const auto take = (header.count - begin) < batch ? (header.count - begin) : batch;
            SIZE_T got = 0;
            if (!ReadProcessMemory(GetCurrentProcess(),
                    reinterpret_cast<const void*>(header.marks + std::uintptr_t(begin) * sizeof(marks[0])),
                    marks, take * sizeof(marks[0]), &got) || got != take * sizeof(marks[0])) break;
            for (std::uint32_t j = 0; j < take; ++j) {
                if ((marks[j] & header.occupied_mask) != header.occupied_mask) continue;
                const auto idx = begin + j;
                const auto veh = header.entries + std::uintptr_t(idx) * header.stride;
                std::uint32_t h = 0;
                Position vp{};
                if (!read_game_value(veh + 0x9C, h) || ((h >> 17) & 0x1Fu) != vehicle_kind ||
                    (h & 0x1FFFFu) != idx || !police_v24::read_position(veh, vp)) continue;
                if (h == g_p4.carried_veh_handle) continue;
                const float dist = v3_len(v3_sub(v3_from_pos(vp), here));
                if (dist > reach + 2.2f) continue;
                const auto vref = wardrobe_v22::ref_of(base, veh);
                if (vref.empty()) continue;
                wake_dynamic_vehicle(base, veh, vref);
                set_entity_velocity_world(base, vref, {dir.x * push_v, dir.y * push_v, push_v * 0.32f + 5.0f});
                const auto ang = pack_v3({2.2f, -1.6f, 2.8f});
                if (g_p4.bind.has_vel) {
                    guarded_ammo_vm(base, fn_set_entity_ang_vel, vref.a, vref.b, ang.a, ang.b);
                }
            }
        }
    }

    if (esp_v1::read_pool_header(base, 3u, header)) {
        constexpr std::uint32_t batch = 64;
        std::uint32_t marks[batch]{};
        for (std::uint32_t begin = 0; begin < header.count; begin += batch) {
            const auto take = (header.count - begin) < batch ? (header.count - begin) : batch;
            SIZE_T got = 0;
            if (!ReadProcessMemory(GetCurrentProcess(),
                    reinterpret_cast<const void*>(header.marks + std::uintptr_t(begin) * sizeof(marks[0])),
                    marks, take * sizeof(marks[0]), &got) || got != take * sizeof(marks[0])) break;
            for (std::uint32_t j = 0; j < take; ++j) {
                if ((marks[j] & header.occupied_mask) != header.occupied_mask) continue;
                const auto idx = begin + j;
                const auto ped = header.entries + std::uintptr_t(idx) * header.stride;
                if (ped == me_ped) continue;
                std::uint32_t h = 0;
                Position pp{};
                if (!read_game_value(ped + 0x9C, h) || ((h >> 17) & 0x1Fu) != 3u ||
                    (h & 0x1FFFFu) != idx || !police_v24::read_position(ped, pp)) continue;
                if (v3_len(v3_sub(v3_from_pos(pp), here)) > reach) continue;
                const auto pref = wardrobe_v22::ref_of(base, ped);
                if (pref.empty()) continue;
                esp_cyberware::safe_ped_ragdoll(base, ped, h);
                set_entity_velocity_world(base, pref, {dir.x * push_v, dir.y * push_v, push_v * 0.25f + 4.5f});
            }
        }
    }
}

// 寻找准星前方的可抓取/可扯驾驶员载具
inline std::uintptr_t find_target_vehicle_ahead(
    std::uintptr_t base,
    Vec3 cam_pos,
    Vec3 cam_fwd,
    Vec3 player_pos,
    const GameRef& me_ref,
    float max_dist,
    std::uint32_t& out_handle) noexcept {
    out_handle = 0u;
    const LosNormalHit ray = run_los_probe_normal(
        base, v3_add(cam_pos, v3_mul(cam_fwd, 1.0f)), v3_add(cam_pos, v3_mul(cam_fwd, max_dist)), 2u, me_ref);
    if (ray.hit && ray.kind == vehicle_kind && ray.entity && ray.handle) {
        out_handle = ray.handle;
        return ray.entity;
    }
    const LosNormalHit obb = raycast_vehicle_pool_obb(base, cam_pos, cam_fwd, max_dist, 0);
    if (obb.hit && obb.entity && obb.handle) {
        out_handle = obb.handle;
        return obb.entity;
    }
    // 兜底：前向锥域最近载具
    EntityPoolHeader header{};
    if (!esp_v1::read_pool_header(base, vehicle_kind, header)) return 0;
    std::uintptr_t best = 0;
    float best_score = 1e9f;
    constexpr std::uint32_t batch = 64;
    std::uint32_t marks[batch]{};
    for (std::uint32_t begin = 0; begin < header.count; begin += batch) {
        const auto take = (header.count - begin) < batch ? (header.count - begin) : batch;
        SIZE_T got = 0;
        if (!ReadProcessMemory(GetCurrentProcess(),
                reinterpret_cast<const void*>(header.marks + std::uintptr_t(begin) * sizeof(marks[0])),
                marks, take * sizeof(marks[0]), &got) || got != take * sizeof(marks[0])) break;
        for (std::uint32_t j = 0; j < take; ++j) {
            if ((marks[j] & header.occupied_mask) != header.occupied_mask) continue;
            const auto idx = begin + j;
            const auto veh = header.entries + std::uintptr_t(idx) * header.stride;
            std::uint32_t h = 0;
            Position vp{};
            if (!read_game_value(veh + 0x9C, h) || ((h >> 17) & 0x1Fu) != vehicle_kind ||
                (h & 0x1FFFFu) != idx || !police_v24::read_position(veh, vp)) continue;
            const Vec3 d = v3_sub(v3_from_pos(vp), player_pos);
            const float dist = v3_len(d);
            if (dist < 1.2f || dist > max_dist) continue;
            const float dot_v = v3_dot(v3_norm(d, cam_fwd), cam_fwd);
            if (dot_v < 0.72f) continue;
            const float score = dist * (1.35f - dot_v);
            if (score < best_score) {
                best_score = score;
                best = veh;
                out_handle = h;
            }
        }
    }
    return best;
}

// 扯出目标载具 / 直升机驾驶员
inline bool rip_driver_from_vehicle(
    std::uintptr_t base,
    const PlayerToken& me,
    const GameRef& me_ref,
    Vec3 cam_pos,
    Vec3 cam_fwd,
    Vec3 player_pos) noexcept {
    std::uint32_t vh = 0u;
    const auto veh = find_target_vehicle_ahead(base, cam_pos, cam_fwd, player_pos, me_ref, 45.0f, vh);
    if (!veh) return false;
    const auto vref = wardrobe_v22::ref_of(base, veh);
    if (vref.empty()) return false;

    const auto drv_ref = guarded_ammo_vm<GameRef>(base, person_in_seat, vref.a, vref.b, std::int32_t{-1});
    if (drv_ref.empty()) return false;
    const auto drv = resolve_entity_ref(base, drv_ref);
    if (!drv || drv == me.player) return false;
    std::uint32_t drv_h = 0u;
    if (!read_game_value(drv + 0x9C, drv_h) || valid_ped(base, drv_h) != drv) return false;

    if (esp_cyberware::cw_bind.has_detach_veh) {
        const auto get_warp = checked_function<std::uintptr_t (*)(std::uintptr_t)>(
            base, esp_cyberware::fn_get_ped_seat_warp_comp.rva);
        const auto comp = get_warp(drv);
        if (comp > 0x10000ull) {
            const auto detach = checked_function<void (*)(std::uintptr_t, std::uint64_t)>(
                base, esp_cyberware::fn_ped_detach_from_vehicle.rva);
            detach(comp, 0x0000000400000000ull);
        }
        const auto clr = checked_function<void (*)(std::uintptr_t)>(
            base, esp_cyberware::fn_clear_ped_tasks.rva);
        clr(drv);
    }
    if (g_p4.bind.has_damage_ped) {
        guarded_ammo_vm(base, fn_set_ragdoll_impact, drv_ref.a, drv_ref.b, 1u);
    }
    esp_cyberware::safe_ped_ragdoll(base, drv, drv_h);
    const Vec3 pull_dir = v3_norm(v3_sub(player_pos, cam_pos), cam_fwd);
    set_entity_velocity_world(base, drv_ref, {pull_dir.x * -14.0f, pull_dir.y * -14.0f, 11.5f});
    apply_entity_impulse(base, drv_ref, {pull_dir.x * -12.0f, pull_dir.y * -12.0f, 9.5f}, {0.0f, 0.0f, 0.25f});
    emit_event(kEventRipDriver, "DRIVER RIPPED OUT");
    return true;
}

// 四模式热视线（0=灼烧点燃 Burn, 1=激光切割 Cut, 2=高能爆破 Blast, 3=自动锁头 Headlock）
inline void step_heat_vision(
    std::uintptr_t base,
    const PlayerToken& me,
    const GameRef& me_ref,
    Vec3 player_pos,
    Vec3 cam_pos,
    Vec3 cam_fwd,
    Vec3 cam_right,
    std::uint8_t mode,
    float dt,
    ULONGLONG now_ms,
    V5Phase4HudOut& out) noexcept {
    out.heat_firing = 1u;
    out.heat_mode = mode;

    // 1. 计算双眼 3D 世界坐标并投影到屏幕
    Position head_p{player_pos.x, player_pos.y, player_pos.z + 0.65f};
    esp_v1::read_ped_bone_world(base, me.player, pos_from_v3(player_pos), esp_v1::kBoneSkelHead, head_p);
    Position eye_l_p{}, eye_r_p{};
    const bool has_eye_bones =
        esp_v1::read_ped_bone_world(base, me.player, pos_from_v3(player_pos), kBoneEyeballL, eye_l_p) &&
        esp_v1::read_ped_bone_world(base, me.player, pos_from_v3(player_pos), kBoneEyeballR, eye_r_p) &&
        v3_len(v3_sub(v3_from_pos(eye_l_p), v3_from_pos(eye_r_p))) > 0.025f &&
        v3_len(v3_sub(v3_from_pos(eye_l_p), v3_from_pos(eye_r_p))) < 0.14f;

    Vec3 eye_l{}, eye_r{};
    if (has_eye_bones) {
        eye_l = v3_from_pos(eye_l_p);
        eye_r = v3_from_pos(eye_r_p);
    } else {
        const Vec3 face = v3_add(v3_add(v3_from_pos(head_p), v3_mul(cam_fwd, 0.10f)), {0.0f, 0.0f, 0.055f});
        eye_l = v3_sub(face, v3_mul(cam_right, 0.036f));
        eye_r = v3_add(face, v3_mul(cam_right, 0.036f));
    }

    float elx = 0.485f, ely = 0.44f, erx = 0.515f, ery = 0.44f;
    const bool ok_l = esp_v1::project_point(base, pos_from_v3(eye_l), elx, ely, true);
    const bool ok_r = esp_v1::project_point(base, pos_from_v3(eye_r), erx, ery, true);
    if (!ok_l || !ok_r) {
        // 第一人称或镜头过近兜底：从屏幕下沿左右对称发射双眼光束
        elx = 0.44f; ely = 0.62f;
        erx = 0.56f; ery = 0.62f;
    }
    out.heat_eye_l_sx = elx;
    out.heat_eye_l_sy = ely;
    out.heat_eye_r_sx = erx;
    out.heat_eye_r_sy = ery;

    // 2. 目标锁定 / 射线命中点计算
    LosNormalHit hit{};
    std::uintptr_t headlock_ped = 0;
    std::uint32_t headlock_handle = 0;

    if (mode == kHeatModeHeadlock) {
        // 自动锁头模式：扫描 120m 前向 ±14° 锥域内最近的存活人类 NPC 并锁定其 SKEL_Head 骨骼
        EntityPoolHeader header{};
        if (esp_v1::read_pool_header(base, 3u, header)) {
            float best_score = 1e9f;
            Vec3 best_head{};
            constexpr std::uint32_t batch = 64;
            std::uint32_t marks[batch]{};
            for (std::uint32_t begin = 0; begin < header.count; begin += batch) {
                const auto take = (header.count - begin) < batch ? (header.count - begin) : batch;
                SIZE_T got = 0;
                if (!ReadProcessMemory(GetCurrentProcess(),
                        reinterpret_cast<const void*>(header.marks + std::uintptr_t(begin) * sizeof(marks[0])),
                        marks, take * sizeof(marks[0]), &got) || got != take * sizeof(marks[0])) break;
                for (std::uint32_t j = 0; j < take; ++j) {
                    if ((marks[j] & header.occupied_mask) != header.occupied_mask) continue;
                    const auto idx = begin + j;
                    const auto ped = header.entries + std::uintptr_t(idx) * header.stride;
                    if (ped == me.player) continue;
                    std::uint32_t h = 0;
                    Position pp{};
                    if (!read_game_value(ped + 0x9C, h) || ((h >> 17) & 0x1Fu) != 3u ||
                        (h & 0x1FFFFu) != idx || !police_v24::read_position(ped, pp)) continue;
                    const Vec3 d = v3_sub(v3_from_pos(pp), cam_pos);
                    const float dist = v3_len(d);
                    if (dist < 1.0f || dist > kHeadlockMaxRangeM) continue;
                    const float dot_v = v3_dot(v3_norm(d, cam_fwd), cam_fwd);
                    if (dot_v < 0.968f) continue; // ~14.5°
                    const auto ref = wardrobe_v22::ref_of(base, ped);
                    if (ref.empty()) continue;
                    if (guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ref.a, ref.b, 1u)) continue;
                    Position hp{pp.x, pp.y, pp.z + 0.64f};
                    esp_v1::read_ped_bone_world(base, ped, pp, esp_v1::kBoneSkelHead, hp);
                    const float score = (1.0f - dot_v) * 60.0f + dist * 0.015f;
                    if (score < best_score) {
                        best_score = score;
                        headlock_ped = ped;
                        headlock_handle = h;
                        best_head = v3_from_pos(hp);
                    }
                }
            }
            if (headlock_ped) {
                hit.hit = true;
                hit.pos = best_head;
                hit.norm = v3_mul(cam_fwd, -1.0f);
                hit.entity = headlock_ped;
                hit.handle = headlock_handle;
                hit.kind = 3u;
                hit.dist = v3_len(v3_sub(best_head, cam_pos));
            }
        }
    }

    if (!hit.hit) {
        const float skip = esp_v1::clamp_f(v3_dot(v3_sub(v3_from_pos(head_p), cam_pos), cam_fwd) + 0.5f, 0.8f, 12.0f);
        const Vec3 from = v3_add(cam_pos, v3_mul(cam_fwd, skip));
        const Vec3 to = v3_add(from, v3_mul(cam_fwd, kHeatMaxRangeM));
        hit = run_los_probe_normal(base, from, to, kRayAllTargets, me_ref);
        if (!hit.hit || hit.kind != vehicle_kind) {
            const float obb_lim = hit.hit ? (hit.dist + 0.6f) : kHeatMaxRangeM;
            const LosNormalHit obb = raycast_vehicle_pool_obb(base, from, cam_fwd, obb_lim, 0);
            if (obb.hit) hit = obb;
        }
        if (!hit.hit) {
            hit.pos = v3_add(from, v3_mul(cam_fwd, 180.0f));
            hit.norm = v3_mul(cam_fwd, -1.0f);
        }
    }

    float hsx = 0.5f, hsy = 0.5f;
    if (esp_v1::project_point(base, pos_from_v3(hit.pos), hsx, hsy, true)) {
        out.heat_hit_sx = hsx;
        out.heat_hit_sy = hsy;
        out.heat_hit_valid = 1u;
    }

    // 3. 按当前热视线模式执行原生效果
    const Vec3 eye_mid = v3_mul(v3_add(eye_l, eye_r), 0.5f);
    if (mode == kHeatModeBurn) {
        if (hit.entity && (hit.kind == 3u || hit.kind == vehicle_kind)) {
            esp_cyberware::ignite_entity_force(base, hit.entity);
            esp_cyberware::apply_entity_scorch(base, hit.entity, 0.78f);
            if (hit.kind == 3u && (now_ms - g_p4.last_heat_dmg_ms) >= 140ull) {
                g_p4.last_heat_dmg_ms = now_ms;
                const auto tref = wardrobe_v22::ref_of(base, hit.entity);
                if (!tref.empty() && g_p4.bind.has_damage_ped) {
                    guarded_ammo_vm(base, fn_apply_damage_ped, tref.a, tref.b, 20u, 0u, me_ref.a, me_ref.b, 0u, 0u);
                }
                if (!tref.empty() && g_p4.bind.has_fire_script) {
                    guarded_ammo_vm(base, fn_start_entity_fire_vm, tref.a, tref.b, cell(1.0f), 0u, 0u);
                }
            }
        } else if (hit.hit && g_p4.bind.has_fire_script && (now_ms - g_p4.last_heat_fire_ms) >= 520ull) {
            g_p4.last_heat_fire_ms = now_ms;
            const auto p = pack_v3(hit.pos);
            guarded_ammo_vm(base, fn_start_script_fire, p.a, p.b, cell(3.0f), 0u, cell(1.0f), 0u);
        }
    } else if (mode == kHeatModeCut) {
        if (hit.entity && hit.kind == vehicle_kind) {
            if (g_p4.heat_cut_veh_handle != hit.handle) {
                g_p4.heat_cut_veh_handle = hit.handle;
                g_p4.heat_cut_accum_sec = 0.0f;
            }
            bool heavy_or_air = false;
            const auto vref = wardrobe_v22::ref_of(base, hit.entity);
            if (!vref.empty()) {
                const auto vmodel = guarded_ammo_vm<std::uint64_t>(base, waypoint_detail::get_model, vref.a, vref.b);
                if (vmodel != 0ull) {
                    waypoint_detail::Vector vmin{}, vmax{};
                    guarded_ammo_vm(base, waypoint_detail::model_dimensions, vmodel,
                                    reinterpret_cast<Cell>(&vmin), reinterpret_cast<Cell>(&vmax));
                    if (valid_position(vmin.value) && valid_position(vmax.value)) {
                        const float len_y = vmax.value.y - vmin.value.y;
                        const float h_z = vmax.value.z - vmin.value.z;
                        if (len_y > 7.0f || h_z > 2.8f) heavy_or_air = true;
                    }
                }
            }
            const float prog = heat_cut_vehicle_progress(g_p4.heat_cut_accum_sec, dt, heavy_or_air);
            esp_cyberware::apply_entity_scorch(base, hit.entity, prog);
            esp_cyberware::ignite_entity_force(base, hit.entity);
            if (!vref.empty()) {
                const float body_hp = heat_cut_vehicle_body_health(prog);
                guarded_ammo_vm(base, set_body, vref.a, vref.b, cell(body_hp));
                guarded_ammo_vm(base, set_engine, vref.a, vref.b, cell(prog > 0.1f ? 350.0f : 900.0f));
                if (prog >= 1.0f) {
                    if (g_p4.bind.has_explode_veh) {
                        guarded_ammo_vm(base, fn_explode_vehicle, vref.a, vref.b, 1u, 0u, me_ref.a, me_ref.b);
                    }
                    esp_cyberware::spawn_native_explosion(base, pos_from_v3(hit.pos), 7, 1.2f, 0.35f);
                    g_p4.heat_cut_veh_handle = 0u;
                    g_p4.heat_cut_accum_sec = 0.0f;
                }
            }
        } else if (hit.entity && hit.kind == 3u && (now_ms - g_p4.last_heat_dmg_ms) >= 100ull) {
            g_p4.last_heat_dmg_ms = now_ms;
            esp_cyberware::apply_entity_scorch(base, hit.entity, 1.0f);
            esp_cyberware::ignite_entity_force(base, hit.entity);
            if (esp_cyberware::cw_bind.has_bullet) {
                esp_cyberware::ShootBulletParams bp{};
                const Vec3 spt = v3_add(eye_mid, v3_mul(v3_norm(v3_sub(hit.pos, eye_mid), cam_fwd), 0.45f));
                bp.start[0] = spt.x; bp.start[1] = spt.y; bp.start[2] = spt.z;
                bp.end[0] = hit.pos.x; bp.end[1] = hit.pos.y; bp.end[2] = hit.pos.z;
                bp.weapon_hash = kWeaponLaserSniper;
                bp.damage = 55.0f;
                bp.speed = 600.0f;
                esp_cyberware::ScriptHandle16 me_h{};
                if (esp_cyberware::get_script_handle_16(base, me.player, me_h)) {
                    std::memcpy(bp.owner_ped, me_h.w, 16);
                    std::memcpy(bp.ignore_entity, me_h.w, 16);
                }
                bp.perfect_accuracy = 1u;
                bp.is_audible = 0u;
                bp.is_invisible = 1u;
                bp.create_tracers = 0u;
                const auto shoot = checked_function<void (*)(const esp_cyberware::ShootBulletParams*)>(
                    base, esp_cyberware::fn_shoot_bullet.rva);
                shoot(&bp);
            }
        }
    } else if (mode == kHeatModeBlast) {
        if (hit.hit && (now_ms - g_p4.last_heat_blast_ms) >= 280ull) {
            g_p4.last_heat_blast_ms = now_ms;
            esp_cyberware::spawn_native_explosion(base, pos_from_v3(hit.pos), 5, 1.8f, 0.25f);
        }
    } else if (mode == kHeatModeHeadlock) {
        if (headlock_ped && (now_ms - g_p4.last_heat_dmg_ms) >= 110ull) {
            g_p4.last_heat_dmg_ms = now_ms;
            esp_cyberware::ignite_entity_force(base, headlock_ped);
            esp_cyberware::apply_entity_scorch(base, headlock_ped, 1.0f);
            if (esp_cyberware::cw_bind.has_bullet) {
                esp_cyberware::ShootBulletParams bp{};
                const Vec3 d = v3_norm(v3_sub(hit.pos, eye_mid), cam_fwd);
                const Vec3 spt = v3_sub(hit.pos, v3_mul(d, 0.45f));
                const Vec3 ept = v3_add(hit.pos, v3_mul(d, 0.20f));
                bp.start[0] = spt.x; bp.start[1] = spt.y; bp.start[2] = spt.z;
                bp.end[0] = ept.x; bp.end[1] = ept.y; bp.end[2] = ept.z;
                bp.weapon_hash = kWeaponLaserSniper;
                bp.damage = 220.0f;
                bp.speed = 900.0f;
                esp_cyberware::ScriptHandle16 me_h{};
                if (esp_cyberware::get_script_handle_16(base, me.player, me_h)) {
                    std::memcpy(bp.owner_ped, me_h.w, 16);
                    std::memcpy(bp.ignore_entity, me_h.w, 16);
                }
                bp.perfect_accuracy = 1u;
                bp.is_audible = 0u;
                bp.is_invisible = 1u;
                bp.create_tracers = 0u;
                const auto shoot = checked_function<void (*)(const esp_cyberware::ShootBulletParams*)>(
                    base, esp_cyberware::fn_shoot_bullet.rva);
                shoot(&bp);
            }
            const auto tref = wardrobe_v22::ref_of(base, headlock_ped);
            if (!tref.empty() && g_p4.bind.has_damage_ped) {
                guarded_ammo_vm(base, fn_apply_damage_ped, tref.a, tref.b, 120u, 0u, me_ref.a, me_ref.b, 0u, static_cast<Cell>(kWeaponLaserSniper));
            }
        }
    }
}

inline void step_superman(
    std::uintptr_t base,
    const PlayerToken& me,
    const GameRef& me_ref,
    Vec3 player_pos,
    Vec3 cam_pos,
    Vec3 cam_fwd,
    Vec3 cam_right,
    float cam_yaw,
    std::uint32_t flags,
    std::uint32_t heat_mode_u32,
    std::uint32_t action_bits,
    float dt,
    ULONGLONG now_ms,
    V5Phase4HudOut& out) noexcept {
    out.super_enabled = 1u;
    const std::uint8_t hmode = static_cast<std::uint8_t>(heat_mode_u32 & 3u);
    out.heat_mode = hmode;

    // 1. 维持超人神明无敌与全免疫位
    acquire_player_god_proofs(base, me_ref);

    const bool in_veh = guarded_ammo_vm<std::uint8_t>(base, in_vehicle, me_ref.a, me_ref.b, 0u, 0u, 0u) != 0u;

    // 2. 空中/近距扯出驾驶员
    if ((action_bits & kActSuperRipDriver) != 0u && !in_veh) {
        rip_driver_from_vehicle(base, me, me_ref, cam_pos, cam_fwd, player_pos);
    }

    // 3. 抓取 / 举起 / 投掷载具与飞行器
    if ((action_bits & kActSuperGrabOrThrow) != 0u && !in_veh) {
        if (g_p4.carried_veh_handle != 0u) {
            release_carried_vehicle(base, me_ref, true, cam_fwd);
        } else {
            std::uint32_t vh = 0u;
            const auto veh = find_target_vehicle_ahead(base, cam_pos, cam_fwd, player_pos, me_ref, 28.0f, vh);
            if (veh && vh) {
                const auto vref = wardrobe_v22::ref_of(base, veh);
                if (!vref.empty()) {
                    wake_dynamic_vehicle(base, veh, vref);
                    if (g_p4.bind.has_gravity) {
                        guarded_ammo_vm(base, fn_set_veh_gravity, vref.a, vref.b, 0u);
                        guarded_ammo_vm(base, fn_set_entity_has_grav, vref.a, vref.b, 0u);
                    }
                    if (g_p4.bind.has_collision) {
                        guarded_ammo_vm(base, fn_set_entity_no_coll, me_ref.a, me_ref.b, vref.a, vref.b, 1u);
                        guarded_ammo_vm(base, fn_set_entity_no_coll, vref.a, vref.b, me_ref.a, me_ref.b, 1u);
                    }
                    g_p4.carried_veh_handle = vh;
                    g_p4.owned.carried_veh_handle = vh;
                    float half_z = 1.25f;
                    const auto vmodel = guarded_ammo_vm<std::uint64_t>(base, waypoint_detail::get_model, vref.a, vref.b);
                    if (vmodel != 0ull) {
                        waypoint_detail::Vector vmin{}, vmax{};
                        guarded_ammo_vm(base, waypoint_detail::model_dimensions, vmodel,
                                        reinterpret_cast<Cell>(&vmin), reinterpret_cast<Cell>(&vmax));
                        if (valid_position(vmin.value) && valid_position(vmax.value) && vmax.value.z > vmin.value.z) {
                            half_z = esp_v1::clamp_f((vmax.value.z - vmin.value.z) * 0.5f, 0.75f, 4.8f);
                        }
                    }
                    g_p4.carried_veh_half_z = half_z;
                    g_p4.carried_start_ms = now_ms;
                    set_status_tag("CARRYING VEHICLE");
                }
            }
        }
    }

    // 4. 飞行开关切换（边沿切换或地面长按上升直接起飞）
    if (in_veh) {
        if (g_p4.super_flight_active) {
            g_p4.super_flight_active = false;
            g_p4.flight_pos_valid = false;
            set_player_gravity_owned(base, me_ref, true);
        }
        out.super_state = kSuperGround;
        return;
    }

    if ((action_bits & kActSuperToggleFlight) != 0u) {
        g_p4.super_flight_active = !g_p4.super_flight_active;
        if (g_p4.super_flight_active) {
            g_p4.flight_pos = {player_pos.x, player_pos.y, player_pos.z + 0.85f};
            g_p4.flight_pos_valid = true;
            g_p4.flight_sim.vel = {0.0f, 0.0f, 9.0f};
            g_p4.flight_sim.boost_ramp = 0.0f;
            g_p4.flight_sim.subsonic_armed = true;
            set_player_gravity_owned(base, me_ref, false);
            set_entity_coords_direct(base, me_ref, g_p4.flight_pos);
            set_status_tag("APEX FLIGHT ON");
        } else {
            g_p4.flight_pos_valid = false;
            g_p4.flight_sim.vel = {0.0f, 0.0f, 0.0f};
            g_p4.flight_sim.boost_ramp = 0.0f;
            set_player_gravity_owned(base, me_ref, true);
            if (g_p4.bind.has_rot) {
                const auto rot_p = pack_v3({0.0f, 0.0f, cam_yaw});
                guarded_ammo_vm(base, fn_set_entity_rot, me_ref.a, me_ref.b, rot_p.a, rot_p.b, 2u, 0u);
            }
            if (g_p4.bind.has_cam_shake) guarded_ammo_vm(base, fn_stop_cam_shake, 0u);
            set_status_tag("APEX GROUND");
        }
    } else if (!g_p4.super_flight_active && (flags & kFlagFlightUp) != 0u &&
               guarded_ammo_vm<std::uint8_t>(base, noclip_detail::in_air, me_ref.a, me_ref.b) != 0u) {
        // 空中按住上升自动接入悬停飞行
        g_p4.super_flight_active = true;
        g_p4.flight_pos = player_pos;
        g_p4.flight_pos_valid = true;
        g_p4.flight_sim.vel = {0.0f, 0.0f, 6.0f};
        g_p4.flight_sim.subsonic_armed = true;
        set_player_gravity_owned(base, me_ref, false);
    }

    // 5. 飞行状态步进（0..1200 mph + Mach 1.0 音爆 + 高速撞飞车流）
    Vec3 cur_pos = player_pos;
    if (g_p4.super_flight_active) {
        set_player_gravity_owned(base, me_ref, false);
        if (!g_p4.flight_pos_valid || v3_len(v3_sub(player_pos, g_p4.flight_pos)) > 25.0f) {
            g_p4.flight_pos = player_pos;
            g_p4.flight_pos_valid = true;
        }
        const auto fo = step_superman_flight(g_p4.flight_sim, cam_fwd, cam_right, flags, dt);
        if (fo.sonic_boom_fired) {
            trigger_sonic_boom_shockwave(base, me.player, g_p4.flight_pos, v3_norm(fo.next_vel, cam_fwd));
            emit_event(kEventBoom, "SONIC BOOM MACH 1.0");
        }

        // 高速请求前方流送碰撞并做墙体/地面防穿透保护
        Vec3 step_delta = v3_mul(fo.next_vel, dt);
        if (fo.speed_mps > 90.0f) {
            const Vec3 ahead = v3_add(g_p4.flight_pos, v3_mul(v3_norm(fo.next_vel, cam_fwd), 65.0f));
            const auto req_p = pack_v3(ahead);
            guarded_ammo_vm(base, waypoint_detail::request_collision, req_p.a, req_p.b);
        }
        const float step_len = v3_len(step_delta);
        if (step_len > 0.02f && step_len < 60.0f) {
            const Vec3 sdir = v3_mul(step_delta, 1.0f / step_len);
            const LosNormalHit wall = run_los_probe_normal(
                base, {g_p4.flight_pos.x, g_p4.flight_pos.y, g_p4.flight_pos.z + 0.5f},
                v3_add({g_p4.flight_pos.x, g_p4.flight_pos.y, g_p4.flight_pos.z + 0.5f}, v3_mul(sdir, step_len + 0.7f)),
                kRayWorldObj, me_ref);
            if (wall.hit && v3_dot(wall.norm, sdir) < 0.0f) {
                // 沿墙面切向滑行，避免高速穿进建筑
                const float into = v3_dot(step_delta, wall.norm);
                step_delta = v3_sub(step_delta, v3_mul(wall.norm, into));
            }
        }

        g_p4.flight_pos = v3_add(g_p4.flight_pos, step_delta);

        // 落地检测：主动下降贴近地面时平滑恢复步行状态
        if ((flags & kFlagFlightDown) != 0u && fo.next_vel.z < -1.0f) {
            const LosNormalHit fl = run_los_probe_normal(
                base, {g_p4.flight_pos.x, g_p4.flight_pos.y, g_p4.flight_pos.z + 0.4f},
                {g_p4.flight_pos.x, g_p4.flight_pos.y, g_p4.flight_pos.z - 1.4f}, kRayWorldObj, me_ref);
            if (fl.hit && fl.norm.z >= 0.65f && (g_p4.flight_pos.z - fl.pos.z) <= 1.05f) {
                g_p4.flight_pos.z = fl.pos.z + 1.0f;
                set_entity_coords_direct(base, me_ref, g_p4.flight_pos);
                set_entity_velocity_world(base, me_ref, {0.0f, 0.0f, 0.0f});
                g_p4.super_flight_active = false;
                g_p4.flight_pos_valid = false;
                g_p4.flight_sim.vel = {0.0f, 0.0f, 0.0f};
                g_p4.flight_sim.boost_ramp = 0.0f;
                set_player_gravity_owned(base, me_ref, true);
                if (g_p4.bind.has_rot) {
                    const auto rot_p = pack_v3({0.0f, 0.0f, cam_yaw});
                    guarded_ammo_vm(base, fn_set_entity_rot, me_ref.a, me_ref.b, rot_p.a, rot_p.b, 2u, 0u);
                }
                set_status_tag("TOUCHDOWN");
            }
        }

        if (g_p4.super_flight_active) {
            set_entity_coords_direct(base, me_ref, g_p4.flight_pos);
            set_entity_velocity_world(base, me_ref, fo.next_vel);
            if (g_p4.bind.has_rot) {
                // 高速飞行向前俯冲倾角，悬停保持直立朝向镜头
                const float pitch_tilt = esp_v1::clamp_f((fo.speed_mps - 10.0f) / 60.0f, 0.0f, 1.0f) * -1.15f;
                const auto rot_p = pack_v3({pitch_tilt, 0.0f, cam_yaw});
                guarded_ammo_vm(base, fn_set_entity_rot, me_ref.a, me_ref.b, rot_p.a, rot_p.b, 2u, 0u);
            }
            step_superman_traffic_smash(base, me.player, g_p4.flight_pos, fo.next_vel, now_ms);
            cur_pos = g_p4.flight_pos;
            out.super_state = fo.state;
            out.super_speed_mph = fo.speed_mph;
            out.super_mach = fo.mach;
        } else {
            out.super_state = kSuperGround;
        }
    } else {
        out.super_state = kSuperGround;
        const Vec3 pv = get_entity_velocity_world(base, me_ref);
        out.super_speed_mph = v3_len(pv) * kMpsToMph;
        out.super_mach = v3_len(pv) / kSoundSpeedMps;
        if (g_p4.flight_sim.boom_flash_f > 0.0f) {
            g_p4.flight_sim.boom_flash_f -= 390.0f * dt;
            if (g_p4.flight_sim.boom_flash_f < 0.0f) g_p4.flight_sim.boom_flash_f = 0.0f;
        }
    }

    // 6. 持续托举已抓取的载具 / 飞行器
    if (g_p4.carried_veh_handle != 0u) {
        const auto veh = valid_entity(base, g_p4.carried_veh_handle, vehicle_kind);
        if (!veh) {
            g_p4.carried_veh_handle = 0u;
            g_p4.owned.carried_veh_handle = 0u;
        } else {
            const auto vref = wardrobe_v22::ref_of(base, veh);
            if (!vref.empty()) {
                const Vec3 flat_f = v3_norm({cam_fwd.x, cam_fwd.y, 0.0f}, {0.0f, 1.0f, 0.0f});
                const Vec3 hold_pos = {
                    cur_pos.x + flat_f.x * 2.15f,
                    cur_pos.y + flat_f.y * 2.15f,
                    cur_pos.z + 2.45f + g_p4.carried_veh_half_z * 0.55f,
                };
                set_entity_coords_direct(base, vref, hold_pos);
                set_entity_velocity_world(base, vref, g_p4.super_flight_active ? g_p4.flight_sim.vel : v3_make(0.0f, 0.0f, 0.0f));
                if (g_p4.bind.has_rot) {
                    const auto vrot = pack_v3({0.0f, 0.0f, cam_yaw});
                    guarded_ammo_vm(base, fn_set_entity_rot, vref.a, vref.b, vrot.a, vrot.b, 2u, 0u);
                }
                out.super_state = kSuperCarryingVeh;
            }
        }
    }

    // 7. 四模式热视线触发（步行态自动朝向准星方向，避免背身射出光束）
    if ((flags & kFlagHeatHoldFiring) != 0u) {
        if (!g_p4.super_flight_active && g_p4.bind.has_rot) {
            guarded_ammo_vm(base, fn_set_entity_heading, me_ref.a, me_ref.b, cell(cam_yaw));
        }
        step_heat_vision(base, me, me_ref, cur_pos, cam_pos, cam_fwd, cam_right, hmode, dt, now_ms, out);
    } else {
        g_p4.heat_cut_veh_handle = 0u;
        g_p4.heat_cut_accum_sec = 0.0f;
    }

    out.sonic_boom_flash = static_cast<std::uint8_t>(esp_v1::clamp_f(g_p4.flight_sim.boom_flash_f, 0.0f, 255.0f));
}

// ============================================================================
// 8. 脚本线程主帧入口（严格持锁 + 互斥管理 + 当帧零残留还原）
// ============================================================================

inline int tick_locked(
    std::uintptr_t base,
    std::uint32_t flags,
    std::uint32_t heat_mode,
    std::uint32_t action_bits,
    V5Phase4HudOut& out) noexcept {
    if (guarded_ammo_vm<std::int32_t>(base, network_script) ||
        guarded_ammo_vm<std::int32_t>(base, script_id) <= 0 ||
        guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::switching_player)) {
        return 0;
    }

    const auto me = player_token(base);
    if (!me.player || valid_ped(base, me.handle) != me.player) return 0;
    const auto me_ref = player(base);
    if (me_ref.empty()) return 0;

    // 角色切换或死亡时彻底清理历史状态
    const bool dead = guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, me_ref.a, me_ref.b, 1u) != 0u;
    if ((g_p4.last_player_handle != 0u && g_p4.last_player_handle != me.handle) || dead) {
        release_grapple_all(base, me_ref, false);
        g_p4.super_flight_active = false;
        g_p4.flight_pos_valid = false;
        g_p4.flight_sim = {};
        g_p4.flight_sim.subsonic_armed = true;
        execute_full_player_restore(base, me_ref, 0.0f, true);
    }
    g_p4.last_player_handle = me.handle;
    g_p4.last_player_ped = me.player;
    if (dead) return 1;

    const ULONGLONG now_ms = GetTickCount64();
    float dt = 1.0f / 60.0f;
    if (g_p4.last_tick_ms != 0ull && now_ms > g_p4.last_tick_ms) {
        dt = esp_v1::clamp_f(static_cast<float>(now_ms - g_p4.last_tick_ms) * 0.001f, 1.0f / 240.0f, 0.05f);
    }
    g_p4.last_tick_ms = now_ms;

    Position here_p{};
    if (!police_v24::read_position(me.player, here_p) || !valid_position(here_p)) return 0;
    const Vec3 player_pos = v3_from_pos(here_p);

    Vec3 cam_pos{};
    float cam_pitch = 0.0f, cam_yaw = 0.0f;
    if (!read_camera_pose(base, cam_pos, cam_pitch, cam_yaw)) return 0;
    Vec3 cam_fwd{}, cam_right{}, cam_up{};
    cam_basis_from_rad(cam_pitch, cam_yaw, cam_fwd, cam_right, cam_up);

    // 互斥判定：超人模式开启时强制立即释放抓钩
    const bool super_on = (flags & kFlagSupermanEnabled) != 0u;
    const bool grapple_on = !super_on && ((flags & kFlagGrappleEnabled) != 0u);

    if (!grapple_on && g_p4.grapple_was_on) {
        g_p4.grapple_was_on = false;
        release_grapple_all(base, me_ref, super_on);
    }
    if (!super_on && g_p4.super_was_on) {
        g_p4.super_was_on = false;
        const bool was_flying = g_p4.super_flight_active;
        g_p4.super_flight_active = false;
        g_p4.flight_pos_valid = false;
        g_p4.flight_sim = {};
        g_p4.flight_sim.subsonic_armed = true;
        execute_full_player_restore(base, me_ref, cam_yaw, was_flying);
        set_status_tag("APEX RESTORED");
    }

    if (super_on) {
        if (!g_p4.super_was_on) {
            g_p4.super_was_on = true;
            g_p4.flight_sim.subsonic_armed = true;
            set_status_tag("APEX GOD READY");
        }
        step_superman(base, me, me_ref, player_pos, cam_pos, cam_fwd, cam_right, cam_yaw,
                      flags, heat_mode, action_bits, dt, now_ms, out);
    } else if (grapple_on) {
        if (!g_p4.grapple_was_on) {
            g_p4.grapple_was_on = true;
            set_status_tag("MAG-GRAPPLE 200M");
        }
        step_grapple(base, me, me_ref, player_pos, cam_pos, cam_fwd, cam_right, cam_up,
                     flags, action_bits, dt, now_ms, out);
    }

    out.last_event_code = g_p4.last_event_code;
    out.event_seq = g_p4.event_seq;
    std::memcpy(out.status_tag, g_p4.status_tag, sizeof(out.status_tag));
    return 1;
}

}  // namespace v5_phase4

extern "C" int mandy_v5_p4_tick(
    std::uintptr_t base,
    std::uint32_t flags,
    std::uint32_t heat_mode,
    std::uint32_t action_bits,
    v5_phase4::V5Phase4HudOut* out) noexcept {
    if (!base || !out || script.disabled || !ammo_lock_usable()) return 0;
    *out = {};
    if (!esp_v1::ensure_bound(base)) return 0;
    esp_cyberware::ensure_cyber_bound(base);
    v5_phase4::ensure_p4_bound(base);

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
            return v5_phase4::tick_locked(base, flags, heat_mode, action_bits, *out);
        });
        if (script.base != base) script.ammo_tls_displacement = prev_tls;
        return rc;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return -1;
    }
}

extern "C" int mandy_v5_p4_test() noexcept {
    using namespace v5_phase4;

    // 1. 冻结 ABI 结构体尺寸与关键偏移验证
    if (sizeof(V5Phase4HudOut) != 128u) return __LINE__;
    if (offsetof(V5Phase4HudOut, super_enabled) != 28u) return __LINE__;
    if (offsetof(V5Phase4HudOut, heat_hit_valid) != 64u) return __LINE__;
    if (offsetof(V5Phase4HudOut, status_tag) != 72u) return __LINE__;

    // 2. 200m 磁力飞索速度曲线与上限校验
    const Vec3 zip_v = compute_grapple_zip_velocity({0.0f, 0.0f, 5.0f}, {0.0f, 185.0f, 65.0f}, {0.0f, 0.0f, 0.0f}, {0.0f, 0.0f, 0.0f}, 0.05f);
    if (v3_len(zip_v) < 10.0f || v3_len(zip_v) > 85.01f || zip_v.y <= 0.0f || zip_v.z <= 0.0f) return __LINE__;
    Vec3 steady_v{0.0f, 0.0f, 0.0f};
    for (int i = 0; i < 40; ++i) {
        steady_v = compute_grapple_zip_velocity({0.0f, 0.0f, 5.0f}, {0.0f, 195.0f, 5.0f}, {0.0f, 25.0f, 0.0f}, steady_v, 1.0f / 60.0f);
    }
    if (v3_len(steady_v) < 70.0f || v3_len(steady_v) > 85.01f) return __LINE__;

    // 3. 屋顶自动翻檐判定与跃起弧线校验
    float ledge_d = 0.0f;
    if (!should_trigger_rooftop_vault({0.0f, 0.0f, 10.0f}, {0.0f, 1.5f, 11.2f}, {0.0f, 0.0f, 1.0f}, true, &ledge_d)) return __LINE__;
    if (should_trigger_rooftop_vault({0.0f, 0.0f, 10.0f}, {0.0f, 20.0f, 11.2f}, {0.0f, 0.0f, 1.0f}, true, &ledge_d)) return __LINE__;
    if (should_trigger_rooftop_vault({0.0f, 0.0f, 10.0f}, {0.0f, 1.2f, 10.5f}, {0.0f, 0.0f, 1.0f}, false, &ledge_d)) return __LINE__;
    const Vec3 vault_v = compute_vault_arc_velocity({0.0f, 0.0f, 10.0f}, {0.0f, 1.5f, 11.8f}, {0.0f, -1.0f, 0.0f});
    if (vault_v.z < 5.2f || vault_v.z > 10.6f || vault_v.y <= 0.0f) return __LINE__;

    // 4. 双锚点高张力弹弓互拉与碰撞断绳校验
    float rest_len = 25.0f;
    float at_min = 0.0f;
    const auto s1 = evaluate_slingshot_step({0.0f, 0.0f, 2.0f}, {25.0f, 0.0f, 2.0f}, rest_len, 25.0f, 0.25f, at_min, 4.0f, true, 0.05f);
    if (s1.should_snap || s1.pull_mag <= 0.0f || s1.tension_01 <= 0.1f || s1.dir_ab.x < 0.99f) return __LINE__;
    const auto s_hit = evaluate_slingshot_step({0.0f, 0.0f, 2.0f}, {3.0f, 0.0f, 2.0f}, rest_len, 25.0f, 0.85f, at_min, 14.5f, true, 0.05f);
    if (!s_hit.should_snap || s_hit.snap_reason != 2u) return __LINE__;
    const auto s_far = evaluate_slingshot_step({0.0f, 0.0f, 2.0f}, {95.0f, 0.0f, 2.0f}, rest_len, 25.0f, 0.50f, at_min, 5.0f, true, 0.05f);
    if (!s_far.should_snap || s_far.snap_reason != 1u) return __LINE__;

    // 5. 超人超音速飞行（最高 1200 mph / Mach 1.56）与 Mach 1.0 音爆滞回校验
    SuperFlightSim sim{};
    sim.subsonic_armed = true;
    int boom_count = 0;
    float peak_mph = 0.0f;
    float peak_mach = 0.0f;
    const Vec3 fwd{0.0f, 1.0f, 0.0f}, right{1.0f, 0.0f, 0.0f};
    for (int i = 0; i < 360; ++i) {
        const auto fo = step_superman_flight(sim, fwd, right, kFlagSupermanEnabled | kFlagFlightFwd | kFlagFlightBoostHold, 1.0f / 60.0f);
        if (fo.sonic_boom_fired) ++boom_count;
        if (fo.speed_mph > peak_mph) peak_mph = fo.speed_mph;
        if (fo.mach > peak_mach) peak_mach = fo.mach;
    }
    if (boom_count != 1) return __LINE__;
    if (peak_mph < 1160.0f || peak_mph > 1201.0f) return __LINE__;
    if (peak_mach < 1.50f || peak_mach > 1.58f) return __LINE__;

    // 减速至亚音速后再加速，滞回门限应允许重新触发一次音爆
    for (int i = 0; i < 180; ++i) {
        step_superman_flight(sim, fwd, right, kFlagSupermanEnabled, 1.0f / 60.0f);
    }
    if (!sim.subsonic_armed) return __LINE__;
    int boom_again = 0;
    for (int i = 0; i < 300; ++i) {
        const auto fo = step_superman_flight(sim, fwd, right, kFlagSupermanEnabled | kFlagFlightFwd | kFlagFlightBoostHold, 1.0f / 60.0f);
        if (fo.sonic_boom_fired) ++boom_again;
    }
    if (boom_again != 1) return __LINE__;

    // 6. 四模式热视线模式索引与激光切割热熔曲线校验
    if (kHeatModeBurn != 0u || kHeatModeCut != 1u || kHeatModeBlast != 2u || kHeatModeHeadlock != 3u) return __LINE__;
    float cut_acc = 0.0f;
    float prog = 0.0f;
    for (int i = 0; i < 20; ++i) {
        prog = heat_cut_vehicle_progress(cut_acc, 0.03f, false);
    }
    if (prog < 0.99f || heat_cut_vehicle_body_health(prog) > 65.0f) return __LINE__;
    if (heat_cut_vehicle_body_health(0.0f) < 999.0f) return __LINE__;

    // 7. 关闭开关当帧完整还原清单校验（重力/碰撞/冻结/无敌/免疫位/布娃娃/托举载具全部归还）
    OwnedPlayerEffects owned{};
    owned.gravity_disabled = true;
    owned.collision_disabled = true;
    owned.frozen_pos = true;
    owned.invincible_owned = true;
    owned.damageable_owned = true;
    owned.ragdoll_disabled = true;
    owned.proofs_owned_mask = 0x7Fu;
    owned.carried_veh_handle = 0x80040012u;
    if (!owned.any()) return __LINE__;
    const auto rep = plan_full_restore(owned);
    if (owned.any()) return __LINE__;
    if (!rep.restored_gravity || !rep.restored_collision || !rep.restored_freeze ||
        !rep.restored_invincible || !rep.restored_damageable || !rep.restored_ragdoll ||
        rep.cleared_proofs_mask != 0x7Fu || rep.released_veh_handle != 0x80040012u) {
        return __LINE__;
    }

    // 8. 骨骼与镜头震动 JOAAT32 哈希自检 + 空基址安全拒绝
    if (joaat32_lower("SKEL_Head") != esp_v1::kBoneSkelHead) return __LINE__;
    if (joaat32_lower("SKEL_R_Hand") != kBoneRightHand) return __LINE__;
    if (joaat32_lower("FB_L_Eyeball") != kBoneEyeballL) return __LINE__;
    if (joaat32_lower("FB_R_Eyeball") != kBoneEyeballR) return __LINE__;
    if (joaat32_lower("JOLT_SHAKE") != kShakeJoltHash) return __LINE__;
    if (joaat32_lower("SKY_DIVING_SHAKE") != kShakeSkyDiveHash) return __LINE__;
    V5Phase4HudOut dummy{};
    if (mandy_v5_p4_tick(0, kFlagSupermanEnabled, 0, 0, &dummy) != 0) return __LINE__;
    return 0;
}
