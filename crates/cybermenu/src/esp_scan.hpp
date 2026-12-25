// 单兵科幻战术目镜 ESP（v3.4 3D 物理精准模型射线 × 非 ESP 不穿墙 × 特殊势力交战前识别 × 载具原厂本地化真名）只读原生扫描与投影桥。
// 仅复用本构建 6AF783D4 已通过 32 字节 FNV-1a 摘要核验的只读入口，
// 不修改任何游戏实体状态，不在脚本线程与渲染线程之间传递实体指针。
#pragma once

#include "esp_faction_hashes.hpp"
#include "v5_city_hashes.hpp"

namespace esp_v1 {

constexpr std::uint32_t max_targets = 64;
constexpr std::uint32_t max_ped_candidates = 80;
constexpr std::uint32_t max_vehicle_candidates = 16;
constexpr std::uint32_t max_active_near_peds = 24;
constexpr std::uint32_t max_active_near_vehs = 12;
constexpr std::uint32_t max_active_ray_candidates = 16;

constexpr std::uint32_t quota_threats = 24;
constexpr std::uint32_t quota_vehicles = 12;
constexpr std::uint32_t quota_corpses = 8;
constexpr std::uint32_t quota_active_near_peds = 12;
constexpr std::uint32_t quota_active_near_vehs = 6;
constexpr std::uint32_t quota_active_ray = 10;

constexpr float active_ray_max_dist = 2500.0f;    // 贴近游戏引擎实体流式加载上限，不设人为近距截断
constexpr float active_ray_min_dot = 0.90f;       // 约 ±25° 远距光学捕捉锥
constexpr float active_near_min_dot = 0.40f;      // 约 66° 前向半球（兼容第三人称近距越肩偏移）
constexpr float active_close_always_dist_sq = 64.0f; // 8m 内贴身实体无视偏移角直接纳入候选
constexpr float physics_ray_max_dist = 1500.0f;   // 尽量远地执行 3D 物理模型射线探测

constexpr std::uintptr_t clock_hour_rva = 0x0AB5CDD0;
constexpr std::uintptr_t clock_minute_rva = 0x0AB5CDD4;

// 6AF783D4 核验通过的 v3.4 新增只读原生入口（32 字节 FNV-1a）
constexpr GameEntry final_cam_coord{0x03CD2F10, 0x618BE8C3A227BD7Aull};
constexpr GameEntry final_cam_coord_impl{0x0208DC20, 0x23F26F8D1CB46D34ull};
constexpr GameEntry final_cam_rot{0x03CD3090, 0x5E9E5C9B92977560ull};
constexpr GameEntry final_cam_rot_impl{0x03CE1A50, 0xBF85FB43284EFF8Dull};
constexpr GameEntry gameplay_cam_coord{0x03CD1E40, 0xCD835DA7DAE66B85ull};
constexpr GameEntry los_probe_sync{0x04462E00, 0x794B10C9631250D9ull};
constexpr GameEntry los_probe_sync_worker{0x0447E110, 0xE2FA9C780A09B933ull};
constexpr GameEntry shape_test_result{0x0445F390, 0x4B3AE13657B5C2EDull};
constexpr GameEntry shape_test_result_worker{0x01ABA1A0, 0xC6F22F1F7B98EA77ull};
constexpr GameEntry text_get_string{0x010FBF80, 0xB08CDA18E3078BBAull};
constexpr GameEntry veh_max_passengers{0x04A84370, 0x256FDBB9652274E8ull};
constexpr GameEntry rel_between_peds{0x04BCE450, 0x31EF78B5B56A58DBull};
constexpr GameEntry rel_between_peds_impl{0x02145170, 0x2872D89AC0FB2D76ull};
constexpr GameEntry is_ped_human{0x04BD0A10, 0x5DF71F70C57242A3ull};
constexpr GameEntry current_ped_weapon{0x04A82950, 0x84252EF47BFC90DBull};
constexpr GameEntry itemdef_name_label{0x03061EF0, 0xF951E10184BCD59Dull};

// 6AF783D4 核验通过的 v3.5 骨骼矩阵、持枪瞄准与近战威胁探测只读入口（32 字节 FNV-1a）
constexpr GameEntry ped_get_skeleton{0x04E258A0, 0x10F868F07D2B9C75ull};
constexpr GameEntry skel_bone_id_to_idx{0x000746E0, 0x269E61B9121850D3ull};
constexpr GameEntry skel_get_bone_obj_mtx{0x04EC0A70, 0x96FD00D185855843ull};
constexpr GameEntry is_player_free_aiming{0x04515A10, 0x09A765DCBF63AA3Full};
constexpr GameEntry is_ped_aiming{0x05268800, 0xCDBD98566100DCADull};
constexpr GameEntry is_ped_in_melee_combat{0x02144CD0, 0xE738F8D39BC2E767ull};
constexpr GameEntry get_melee_target_for_ped{0x04BCB5B0, 0x4AF26C258F0AEF11ull};

// 常见关系组与骨骼/武器 JOAAT32
constexpr std::uint32_t kRelGroupSecurityGuard = 0xF50B51B7u; // joaat("SECURITY_GUARD")
constexpr std::uint32_t kRelGroupHatesPlayer = 0x84DCFAADu;   // joaat("HATES_PLAYER")
constexpr std::uint32_t kWeaponUnarmed = 0xA2719263u;         // joaat("WEAPON_UNARMED")
constexpr std::uint32_t kWeaponUnarmedHuman = 0x5595784Fu;    // 1.0.2.1 徒手武器哈希
constexpr std::uint32_t kBoneSkelHead = 0x34C53E77u;          // joaat("SKEL_Head")
constexpr std::uint32_t kBoneSkelSpine3 = 0x2B3FA955u;        // joaat("SKEL_Spine3") 心脏/上胸
constexpr std::uint32_t kBoneSkelSpine2 = 0xF242374Fu;        // joaat("SKEL_Spine2") 备用胸骨

enum TargetKind : std::uint8_t {
    kind_civilian = 0,
    kind_law = 1,
    kind_guard = 2,
    kind_hostile = 3,
    kind_vehicle = 4,
    kind_corpse = 5,
    kind_gang = 6,
    kind_cctv = 7,
    kind_atm = 8,
    kind_alarm = 9,
};

enum TargetFlags : std::uint8_t {
    flag_on_screen = 1u << 0,
    flag_armed = 1u << 1,
    flag_in_combat = 1u << 2,
    flag_targeting_player = 1u << 3,
    flag_shooting = 1u << 4,
    flag_fleeing = 1u << 5,
    flag_in_vehicle = 1u << 6,
    flag_cone_valid = 1u << 7,
};

enum TargetExtraFlags : std::uint8_t {
    extra_active_only = 1u << 0,     // 仅目标扫描分析用，不参与被动 ESP 线框
    extra_police_subject = 1u << 1,  // 引擎确认存在活跃原生警情（涉案 NPC）
    extra_corpse = 1u << 2,          // 倒地/无生命体征目标
    extra_veh_threat = 1u << 3,      // 威胁载具（车内存在交战/帮派/安保/执法驾驶员）
};

enum ScanStatus : int {
    scan_ok = 1,
    scan_skip = 0,
    scan_fault = -1,
    scan_paused = -2,
};

enum ScanFlags : std::uint32_t {
    scan_cones = 1u << 0,
    scan_npc_passive = 1u << 1,
    scan_npc_threats_only = 1u << 2,
    scan_veh_passive = 1u << 3,
    scan_veh_threats_only = 1u << 4,
    scan_corpses = 1u << 5,
    scan_target_scan = 1u << 6,
    scan_veh_scan = 1u << 7,
    scan_sonar_reveal = 1u << 8,
    scan_bones = 1u << 9,
    scan_melee_parry = 1u << 10,
    scan_city_hack = 1u << 11,
    scan_city_filter_cam = 1u << 12,
    scan_city_filter_atm = 1u << 13,
};

enum BoneFlags : std::uint8_t {
    bone_head_valid = 1u << 0,
    bone_heart_valid = 1u << 1,
    bone_melee_player = 1u << 2,
    bone_head_screen = 1u << 3,
    bone_heart_screen = 1u << 4,
};

struct Target {
    std::uint64_t model_hash;
    std::uint32_t handle;
    std::uint32_t rel_group;
    std::int32_t hp_cur;
    std::int32_t hp_max;
    std::uint8_t kind;
    std::uint8_t flags;
    std::uint8_t hp_pct;
    std::uint8_t alert_pct;
    std::uint8_t extra_flags;
    std::uint8_t rel_to_player; // ped: 0..5 或 255 未知; veh: 驾驶员 kind(0..6) 或 255 无人
    std::uint8_t seat_count;    // veh: 核载座位数 (1..32); ped: 0
    std::uint8_t bone_flags;    // BoneFlags 位掩码（骨骼有效性与近战锁定玩家标记）
    std::uint16_t heading_deg;
    std::uint16_t pad_b;
    float rel_x, rel_y, rel_z;
    float dist;
    float fwd_x, fwd_y;
    float speed;
    float screen_x, screen_y;
    float screen_top, screen_bottom;
    float cone_x[6];
    float cone_y[6];
    char label_primary[44];     // veh: 游戏原厂本地化车名; ped: 手持武器原厂本地化名
    char label_secondary[28];   // veh: 游戏原厂本地化品牌名
    float head_x, head_y, head_z;
    float heart_x, heart_y, heart_z;
    float head_sx, head_sy;
    float heart_sx, heart_sy;
};

struct Snapshot {
    std::uint64_t player_veh_model_hash;
    std::uint8_t valid;
    std::uint8_t player_in_vehicle;
    std::uint8_t wanted_level;
    std::uint8_t capabilities;
    std::uint8_t world_hour;
    std::uint8_t world_minute;
    std::uint8_t player_veh_hp_pct;
    std::uint8_t ray_blocked;   // 1 = 中心可见 LOS 射线命中地形/墙体/物件
    float cam_yaw_deg;
    float cam_pitch_deg;
    float player_x, player_y, player_z;
    std::uint32_t weather_hash;
    std::uint32_t jurisdiction_hash;
    std::uint32_t ray_visible_handle; // 中心可见 3D 碰撞模型精准命中句柄
    std::uint32_t ray_esp_handle;     // 中心穿透射线命中句柄（仅限已被被动 ESP 标出的墙后目标）
    float player_veh_speed;
    float player_veh_pitch_deg;
    std::uint32_t count;
    std::uint32_t total_scanned;
    std::uint32_t reserved0;
    char player_veh_name[44];
    char player_veh_make[28];
    // v3.5 神经武库扩展遥测（8 字节对齐）
    float cam_x, cam_y, cam_z;
    float cam_yaw_rad;
    float cam_pitch_rad;
    float melee_threat_angle;
    float melee_threat_dist;
    std::uint32_t melee_threat_handle;
    std::uint8_t player_aiming_firearm;
    std::uint8_t melee_threat_active;
    std::uint8_t pad_v35[6];
    Target targets[max_targets];
};

static_assert(sizeof(Target) == 240, "esp_v1::Target size mismatch");
static_assert(offsetof(Target, rel_x) == 36, "esp_v1::Target rel_x offset mismatch");
static_assert(offsetof(Target, cone_x) == 80, "esp_v1::Target cone_x offset mismatch");
static_assert(offsetof(Target, label_primary) == 128, "esp_v1::Target label_primary offset mismatch");
static_assert(offsetof(Target, head_x) == 200, "esp_v1::Target head_x offset mismatch");
static_assert(offsetof(Target, heart_sx) == 232, "esp_v1::Target heart_sx offset mismatch");
static_assert(offsetof(Snapshot, cam_x) == 144, "esp_v1::Snapshot cam_x offset mismatch");
static_assert(offsetof(Snapshot, targets) == 184, "esp_v1::Snapshot targets offset mismatch");
static_assert(sizeof(Snapshot) == 184 + max_targets * sizeof(Target), "esp_v1::Snapshot size mismatch");

struct BindState {
    std::uintptr_t base{};
    std::uint32_t tls_displacement{};
    bool core_ready{};
    bool has_health{};
    bool has_combat{};
    bool has_target{};
    bool has_armed{};
    bool has_police_group{};
    bool has_speed{};
    bool has_wanted{};
    bool has_vehicle{};
    bool has_weather{};
    bool has_jurisdiction{};
    bool has_incident{};
    bool has_final_cam{};
    bool has_gameplay_cam_coord{};
    bool has_raycast{};
    bool has_text{};
    bool has_veh_seats{};
    bool has_rel_peds{};
    bool has_human_check{};
    bool has_weapon_name{};
    bool has_skeleton{};
    bool has_aim_check{};
    bool has_melee_check{};
    bool faulted{};
};

BindState bind_state{};
std::atomic<std::uint32_t> fault_count{};

struct RawCandidate {
    std::uintptr_t entity;
    std::uint32_t handle;
    std::uint64_t model_hash;
    Position pos;
    float dist_sq;
    float aim_dot;
    bool is_vehicle;
};

struct MetaCacheEntry {
    std::uint32_t handle;
    ULONGLONG updated_ms;
    std::uint8_t kind;
    std::uint8_t flags;
    std::uint8_t hp_pct;
    std::uint8_t extra_flags;
    std::uint8_t rel_to_player;
    std::uint8_t seat_count;
    std::uint8_t valid;
    std::int32_t hp_cur;
    std::int32_t hp_max;
    std::uint32_t rel_group;
    float speed;
    char label_primary[44];
    char label_secondary[28];
};

struct VehicleLabelEntry {
    std::uint64_t model_hash;
    std::uint8_t seat_count;
    std::uint8_t valid;
    char name[44];
    char make[28];
};

struct WeaponLabelEntry {
    std::uint32_t weapon_hash;
    std::uint8_t valid;
    char name[44];
};

constexpr std::size_t kMetaCacheSize = 128;
constexpr ULONGLONG kMetaCacheTtlMs = 55;
constexpr std::size_t kVehLabelCacheSize = 128;
constexpr std::size_t kWeaponLabelCacheSize = 64;

MetaCacheEntry meta_cache[kMetaCacheSize]{};
VehicleLabelEntry veh_label_cache[kVehLabelCacheSize]{};
WeaponLabelEntry weapon_label_cache[kWeaponLabelCacheSize]{};
std::uint32_t last_game_frame = 0;

ULONGLONG last_env_poll_ms = 0;
std::uint32_t cached_weather_hash = 0;
std::uint32_t cached_jurisdiction_hash = 0;

// 静态暂存区避免占用游戏脚本线程有限栈空间。调用方持有互斥量，不会重入。
RawCandidate ped_scratch[max_ped_candidates]{};
RawCandidate veh_scratch[max_vehicle_candidates]{};
RawCandidate active_ped_scratch[max_active_near_peds]{};
RawCandidate active_veh_scratch[max_active_near_vehs]{};
RawCandidate ray_scratch[max_active_ray_candidates]{};
Target active_proj_scratch[max_active_near_peds]{};
Target civ_defer_scratch[max_targets]{};
Target corpse_defer_scratch[quota_corpses]{};

struct CityFacilityCacheEntry {
    std::uintptr_t entity;
    std::uint32_t handle;
    std::uint64_t model_hash;
    Position pos;
    std::uint8_t kind;
    std::uint8_t sub;
    std::uint8_t valid;
};

constexpr std::uint32_t max_city_cache = 24;
constexpr std::uint32_t quota_city_targets = 8;
CityFacilityCacheEntry city_cache[max_city_cache]{};
std::uint32_t city_cache_count = 0;
ULONGLONG last_city_scan_ms = 0;
std::uint8_t last_city_filter = 255;

inline bool plausible_user_ptr(const void* p) noexcept {
    const auto addr = reinterpret_cast<std::uintptr_t>(p);
    return addr >= 0x10000ull && addr < 0x7FFFFFFF0000ull;
}

template <std::size_t N>
inline void safe_copy_cstr(char (&dst)[N], const char* src) noexcept {
    dst[0] = '\0';
    if (!src || !plausible_user_ptr(src)) return;
    std::size_t i = 0;
    for (; i + 1 < N; ++i) {
        const char ch = src[i];
        if (ch == '\0') break;
        dst[i] = ch;
    }
    dst[i] = '\0';
    // 截断时避免切碎尾部 UTF-8 多字节序列
    while (i > 0 && (static_cast<unsigned char>(dst[i - 1]) & 0xC0u) == 0x80u) {
        --i;
    }
    if (i > 0 && (static_cast<unsigned char>(dst[i - 1]) & 0x80u) != 0) {
        const unsigned char lead = static_cast<unsigned char>(dst[i - 1]);
        std::size_t need = 1;
        if ((lead & 0xE0u) == 0xC0u) need = 2;
        else if ((lead & 0xF0u) == 0xE0u) need = 3;
        else if ((lead & 0xF8u) == 0xF0u) need = 4;
        if (i - 1 + need >= N) {
            dst[i - 1] = '\0';
        }
    }
}

template <std::size_t N>
inline bool fetch_game_text(std::uintptr_t base, std::uint32_t label, char (&out)[N]) noexcept {
    out[0] = '\0';
    if (!bind_state.has_text || label == 0) return false;
    const auto fn = checked_function<const char* (*)(std::uint32_t, std::uint8_t)>(base, text_get_string.rva);
    const char* s = fn(label, 1u);
    if (!s || !plausible_user_ptr(s) || s[0] == '\0') return false;
    safe_copy_cstr(out, s);
    return out[0] != '\0';
}

inline void resolve_vehicle_labels(
    std::uintptr_t base,
    std::uintptr_t veh_entity,
    const GameRef& vref,
    std::uint64_t model_hash,
    char (&out_name)[44],
    char (&out_make)[28],
    std::uint8_t& out_seats) noexcept {
    out_name[0] = '\0';
    out_make[0] = '\0';
    out_seats = 0;
    if (model_hash == 0) return;

    const std::size_t slot = static_cast<std::size_t>((model_hash * 11400714819323198485ull) >> 57) % kVehLabelCacheSize;
    auto& entry = veh_label_cache[slot];
    if (entry.valid && entry.model_hash == model_hash) {
        std::memcpy(out_name, entry.name, sizeof(out_name));
        std::memcpy(out_make, entry.make, sizeof(out_make));
        out_seats = entry.seat_count;
        return;
    }

    entry = {};
    entry.model_hash = model_hash;
    entry.valid = 1;

    std::uintptr_t arch = 0;
    std::uint8_t arch_type = 0;
    if (read_game_value(veh_entity + 0x20, arch) && arch &&
        read_game_value(arch + 153, arch_type) && ((arch_type & 7u) == 5u)) {
        std::uint32_t name_label = 0, make_label = 0;
        if (read_game_value(arch + 0x118, name_label) && name_label != 0) {
            fetch_game_text(base, name_label, entry.name);
        }
        if (read_game_value(arch + 0x11C, make_label) && make_label != 0) {
            fetch_game_text(base, make_label, entry.make);
        }
    }
    if (bind_state.has_veh_seats && !vref.empty()) {
        const auto pax = guarded_ammo_vm<std::int32_t>(base, veh_max_passengers, vref.a, vref.b);
        if (pax >= 0 && pax <= 31) {
            entry.seat_count = static_cast<std::uint8_t>(pax + 1);
        }
    }

    std::memcpy(out_name, entry.name, sizeof(out_name));
    std::memcpy(out_make, entry.make, sizeof(out_make));
    out_seats = entry.seat_count;
}

inline void resolve_ped_weapon_label(
    std::uintptr_t base,
    const GameRef& ped_ref,
    char (&out_weapon)[44]) noexcept {
    out_weapon[0] = '\0';
    if (!bind_state.has_weapon_name || !bind_state.has_text || ped_ref.empty()) return;
    std::uint32_t w_hash = 0;
    const auto ok = guarded_ammo_vm<std::uint8_t>(
        base, current_ped_weapon, ped_ref.a, ped_ref.b, reinterpret_cast<Cell>(&w_hash), 0u, 0u);
    if (!ok || w_hash == 0 || w_hash == kWeaponUnarmed) return;

    const std::size_t slot = static_cast<std::size_t>(w_hash * 2654435761u) % kWeaponLabelCacheSize;
    auto& entry = weapon_label_cache[slot];
    if (entry.valid && entry.weapon_hash == w_hash) {
        std::memcpy(out_weapon, entry.name, sizeof(out_weapon));
        return;
    }

    entry = {};
    entry.weapon_hash = w_hash;
    entry.valid = 1;
    std::uint32_t label = w_hash;
    const auto resolve_label = checked_function<bool (*)(std::uint32_t, std::uint32_t*, std::uint8_t)>(
        base, itemdef_name_label.rva);
    resolve_label(w_hash, &label, 0u);
    fetch_game_text(base, label, entry.name);
    std::memcpy(out_weapon, entry.name, sizeof(out_weapon));
}

inline const MetaCacheEntry* lookup_meta(std::uint32_t handle, ULONGLONG now_ms) noexcept {
    const std::size_t slot = (handle * 2654435761u) % kMetaCacheSize;
    const auto& e = meta_cache[slot];
    if (e.valid && e.handle == handle && now_ms >= e.updated_ms && (now_ms - e.updated_ms) <= kMetaCacheTtlMs) {
        return &e;
    }
    return nullptr;
}

inline void store_meta(
    std::uint32_t handle,
    ULONGLONG now_ms,
    std::uint8_t kind,
    std::uint8_t flags,
    std::uint8_t hp_pct,
    std::uint8_t extra_flags,
    std::uint8_t rel_to_player,
    std::uint8_t seat_count,
    std::int32_t hp_cur,
    std::int32_t hp_max,
    std::uint32_t rel_group,
    float speed,
    const char (&lbl_p)[44],
    const char (&lbl_s)[28]) noexcept {
    const std::size_t slot = (handle * 2654435761u) % kMetaCacheSize;
    auto& dst = meta_cache[slot];
    dst.handle = handle;
    dst.updated_ms = now_ms;
    dst.kind = kind;
    dst.flags = flags;
    dst.hp_pct = hp_pct;
    dst.extra_flags = extra_flags;
    dst.rel_to_player = rel_to_player;
    dst.seat_count = seat_count;
    dst.valid = 1;
    dst.hp_cur = hp_cur;
    dst.hp_max = hp_max;
    dst.rel_group = rel_group;
    dst.speed = speed;
    std::memcpy(dst.label_primary, lbl_p, sizeof(dst.label_primary));
    std::memcpy(dst.label_secondary, lbl_s, sizeof(dst.label_secondary));
}

inline float clamp_f(float v, float lo, float hi) noexcept {
    return v < lo ? lo : (v > hi ? hi : v);
}

inline float normalize_deg(float deg) noexcept {
    if (!std::isfinite(deg)) return 0.0f;
    float v = std::fmod(deg, 360.0f);
    if (v < 0.0f) v += 360.0f;
    return v >= 360.0f ? 0.0f : v;
}

// GTA VI GET_FINAL_RENDERED_CAM_ROT(2) / GET_GAMEPLAY_CAM_ROT(2) 经 0x01B4F1D0 实测返回弧度 (pitch, roll, yaw)：
// yaw = 0 为正北 (+Y)，yaw = -pi/2 为正东 (+X)，yaw = +pi/2 为正西 (-X)。
inline float camera_rot_z_rad_to_compass_deg(float rot_z_rad) noexcept {
    constexpr float kRadToDeg = 57.29577951308232f;
    return normalize_deg(-rot_z_rad * kRadToDeg);
}

inline void camera_forward_from_rad(float pitch_rad, float yaw_rad, float& ox, float& oy, float& oz) noexcept {
    const float cp = std::cos(pitch_rad);
    ox = -std::sin(yaw_rad) * cp;
    oy = std::cos(yaw_rad) * cp;
    oz = std::sin(pitch_rad);
}

inline std::uint16_t forward_to_heading_deg(float fx, float fy) noexcept {
    constexpr float kRadToDeg = 57.29577951308232f;
    const float deg = normalize_deg(std::atan2(fx, fy) * kRadToDeg);
    const auto rounded = static_cast<int>(std::lround(deg)) % 360;
    return static_cast<std::uint16_t>(rounded < 0 ? rounded + 360 : rounded);
}

constexpr std::uint8_t clamp_hp_percent(int hp, int max_hp) noexcept {
    if (max_hp <= 0 || max_hp > 20000 || hp < 0) return 255;
    if (hp >= max_hp) return 100;
    return static_cast<std::uint8_t>((hp * 100 + max_hp / 2) / max_hp);
}

// 3 层交战前特殊势力分级（敌对 > 帮派/执法/安保 > 平民）
constexpr std::uint8_t classify_ped_v34(
    bool in_combat_player,
    bool in_combat_any,
    bool targeting_player,
    bool shooting,
    bool armed,
    bool is_law,
    bool is_security_group,
    bool hates_player_group,
    std::uint8_t model_faction_kind,
    std::uint8_t rel_to_player,
    std::uint8_t wanted) noexcept {
    if (in_combat_player || targeting_player) return kind_hostile;
    if (is_law || model_faction_kind == kind_law) {
        return (wanted > 0 && shooting) ? kind_hostile : kind_law;
    }
    if (shooting || (in_combat_any && armed)) return kind_hostile;
    if (model_faction_kind == kind_gang) return kind_gang;
    if (hates_player_group || rel_to_player == 5u) return kind_hostile;
    if (rel_to_player == 4u) return kind_gang;
    if (is_security_group || model_faction_kind == kind_guard) return kind_guard;
    if (armed || in_combat_any) return kind_guard;
    return kind_civilian;
}

constexpr std::uint8_t compute_alert_pct(
    std::uint8_t kind,
    bool in_combat_player,
    bool targeting_player,
    bool shooting,
    bool fleeing,
    float dist,
    float facing_dot) noexcept {
    if (kind == kind_vehicle || kind == kind_corpse) return 0;
    if (targeting_player || (in_combat_player && shooting)) return 100;
    if (in_combat_player || kind == kind_hostile) return 88;
    if (fleeing) return 55;
    if (kind == kind_gang) {
        if (dist <= 20.0f && facing_dot > 0.55f) return 72;
        if (dist <= 38.0f && facing_dot > 0.35f) return 48;
        return 30;
    }
    if (kind == kind_guard || kind == kind_law) {
        if (dist <= 18.0f && facing_dot > 0.65f) return 68;
        if (dist <= 32.0f && facing_dot > 0.45f) return 44;
        return 22;
    }
    return 0;
}

bool ensure_bound(std::uintptr_t base) noexcept {
    if (!base) return false;
    if (bind_state.base == base) return bind_state.core_ready && !bind_state.faulted;

    bind_state = {};
    bind_state.base = base;
    if (!checked_build(base)) return false;

    std::uint32_t displacement = 0;
    if (!supported(base, {vm_lock_leave, frame_count, script_id, network_script, entity_exists, entity_from_ref,
                          npc_screen, npc_screen_impl, noclip_detail::camera_rotation,
                          noclip_detail::camera_rotation_impl, waypoint_detail::forward_vector,
                          waypoint_detail::dead_or_dying, waypoint_detail::switching_player,
                          wardrobe_v22::make_ref}) ||
        !ammo_tls_offset(base, vm_lock_enter.digest, displacement)) {
        return false;
    }

    bind_state.tls_displacement = displacement;
    bind_state.core_ready = true;
    bind_state.has_health = supported(base, {scene_v22::get_health, scene_v22::get_max_health});
    bind_state.has_combat = supported(base, {police_v24::in_combat, police_v24::is_player,
                                             police_v24::ped_shooting, police_v24::ped_shooting_worker,
                                             police_v24::is_fleeing, police_v24::is_fleeing_worker});
    bind_state.has_target = supported(base, {police_v24::current_target, police_v24::current_target_worker,
                                             police_v24::target_component});
    bind_state.has_armed = supported(base, {police_v24::crew_armed, police_v24::crew_armed_worker});
    bind_state.has_police_group = supported(base, {police_v24::crew_relationship_group,
                                                   police_v24::crew_relationship_group_worker});
    bind_state.has_speed = supported(base, {police_v24::entity_speed, police_v24::entity_speed_worker});
    bind_state.has_wanted = supported(base, {police_v24::wanted_level});
    bind_state.has_vehicle = supported(base, {in_vehicle, current_vehicle, person_in_seat});
    bind_state.has_weather = supported(base, {scene_v22::next_weather});
    bind_state.has_jurisdiction = supported(base, {police_v24::law_jurisdiction});
    bind_state.has_incident = supported(base, {police_v24::incident_for_ped});
    bind_state.has_final_cam = supported(base, {final_cam_coord, final_cam_coord_impl,
                                                final_cam_rot, final_cam_rot_impl});
    bind_state.has_gameplay_cam_coord = supported(base, {gameplay_cam_coord});
    bind_state.has_raycast = supported(base, {los_probe_sync, los_probe_sync_worker,
                                              shape_test_result, shape_test_result_worker});
    bind_state.has_text = supported(base, {text_get_string});
    bind_state.has_veh_seats = supported(base, {veh_max_passengers});
    bind_state.has_rel_peds = supported(base, {rel_between_peds, rel_between_peds_impl});
    bind_state.has_human_check = supported(base, {is_ped_human});
    bind_state.has_weapon_name = supported(base, {current_ped_weapon, itemdef_name_label});
    bind_state.has_skeleton = supported(base, {ped_get_skeleton, skel_bone_id_to_idx, skel_get_bone_obj_mtx});
    bind_state.has_aim_check = supported(base, {is_player_free_aiming, is_ped_aiming});
    bind_state.has_melee_check = supported(base, {is_ped_in_melee_combat, get_melee_target_for_ped});
    return true;
}

// 读取实体实时 Mat34V 局部基底并解算 3D 骨骼世界坐标（SKEL_Head / SKEL_Spine3）
inline bool read_ped_bone_world(
    std::uintptr_t base,
    std::uintptr_t ped,
    Position origin,
    std::uint32_t bone_hash,
    Position& out_pos) noexcept {
    if (!bind_state.has_skeleton || !ped) return false;
    float right[3]{}, fwd[3]{}, up[3]{};
    if (!read_game_value(ped + 0x40, right) ||
        !read_game_value(ped + 0x50, fwd) ||
        !read_game_value(ped + 0x60, up)) {
        return false;
    }
    const auto get_skel = checked_function<std::uintptr_t (*)(std::uintptr_t)>(base, ped_get_skeleton.rva);
    const auto skel = get_skel(ped);
    if (skel <= 0x10000ull || !plausible_user_ptr(reinterpret_cast<const void*>(skel))) return false;
    const auto lookup = checked_function<bool (*)(std::uintptr_t, std::uint32_t, std::int32_t*)>(
        base, skel_bone_id_to_idx.rva);
    std::int32_t bone_idx = -1;
    if (!lookup(skel, bone_hash, &bone_idx) || bone_idx < 0 || bone_idx > 1024) return false;
    alignas(16) float mtx[16]{};
    const auto get_mtx = checked_function<void (*)(std::uintptr_t, std::int32_t, float*)>(
        base, skel_get_bone_obj_mtx.rva);
    get_mtx(skel, bone_idx, mtx);
    const float lx = mtx[12], ly = mtx[13], lz = mtx[14];
    if (!std::isfinite(lx) || !std::isfinite(ly) || !std::isfinite(lz) ||
        std::fabs(lx) > 2.2f || std::fabs(ly) > 2.2f || std::fabs(lz) > 2.2f) {
        return false;
    }
    out_pos = {
        origin.x + right[0] * lx + fwd[0] * ly + up[0] * lz,
        origin.y + right[1] * lx + fwd[1] * ly + up[1] * lz,
        origin.z + right[2] * lx + fwd[2] * ly + up[2] * lz,
    };
    return std::isfinite(out_pos.x) && std::isfinite(out_pos.y) && std::isfinite(out_pos.z);
}

bool project_point(std::uintptr_t base, Position p, float& x, float& y, bool allow_margin);

inline void resolve_ped_aim_bones(
    std::uintptr_t base,
    std::uintptr_t ped,
    Position origin,
    Target& t) noexcept {
    Position head_p{};
    if (read_ped_bone_world(base, ped, origin, kBoneSkelHead, head_p)) {
        t.head_x = head_p.x;
        t.head_y = head_p.y;
        t.head_z = head_p.z;
        t.bone_flags |= bone_head_valid;
        if (project_point(base, head_p, t.head_sx, t.head_sy, true)) {
            t.bone_flags |= bone_head_screen;
        }
    }
    Position heart_p{};
    if (read_ped_bone_world(base, ped, origin, kBoneSkelSpine3, heart_p) ||
        read_ped_bone_world(base, ped, origin, kBoneSkelSpine2, heart_p)) {
        t.heart_x = heart_p.x;
        t.heart_y = heart_p.y;
        t.heart_z = heart_p.z;
        t.bone_flags |= bone_heart_valid;
        if (project_point(base, heart_p, t.heart_sx, t.heart_sy, true)) {
            t.bone_flags |= bone_heart_screen;
        }
    }
}

inline bool detect_player_aiming_firearm(std::uintptr_t base, std::uintptr_t me_ped, const GameRef& me_ref) noexcept {
    if (!bind_state.has_aim_check || !me_ped || me_ref.empty()) return false;
    const auto is_fa = checked_function<std::uint8_t (*)(std::int32_t)>(base, is_player_free_aiming.rva);
    const auto is_pa = checked_function<std::uint8_t (*)(std::uintptr_t)>(base, is_ped_aiming.rva);
    if (is_fa(0) == 0 && is_pa(me_ped) == 0) return false;
    if (!bind_state.has_weapon_name) return true;
    std::uint32_t w_hash = 0;
    const auto ok = guarded_ammo_vm<std::uint8_t>(
        base, current_ped_weapon, me_ref.a, me_ref.b, reinterpret_cast<Cell>(&w_hash), 0u, 0u);
    if (!ok || w_hash == 0 || w_hash == kWeaponUnarmed || w_hash == kWeaponUnarmedHuman) return false;
    return true;
}

std::uint8_t packed_capabilities() noexcept {
    if (!bind_state.core_ready || bind_state.faulted) return 0;
    std::uint8_t bits = 1u;
    if (bind_state.has_health) bits |= 1u << 1;
    if (bind_state.has_combat) bits |= 1u << 2;
    if (bind_state.has_armed) bits |= 1u << 3;
    if (bind_state.has_police_group) bits |= 1u << 4;
    if (bind_state.has_raycast) bits |= 1u << 5;
    if (bind_state.has_text) bits |= 1u << 6;
    if (bind_state.has_incident) bits |= 1u << 7;
    return bits;
}

// 同步物理射线查询：直接检测 3D 模型/碰撞体（Ped 胶囊体、载具碰撞网格、建筑墙体）
struct RayProbeHit {
    bool hit{};
    Position pos{};
    std::uintptr_t entity{};
    std::uint32_t handle{};
    unsigned entity_kind{}; // 3=ped, vehicle_kind=vehicle, 0=map/other
};

RayProbeHit run_los_probe(
    std::uintptr_t base,
    Position from,
    Position to,
    std::uint32_t hit_flags,
    GameRef ignore_ref) noexcept {
    RayProbeHit res{};
    if (!bind_state.has_raycast) return res;
    Cell f_cells[2]{};
    Cell t_cells[2]{};
    std::memcpy(f_cells, &from, sizeof(from));
    std::memcpy(t_cells, &to, sizeof(to));

    const auto test = guarded_ammo_vm<std::int32_t>(
        base, los_probe_sync,
        f_cells[0], f_cells[1],
        t_cells[0], t_cells[1],
        hit_flags, ignore_ref.a, ignore_ref.b, 0u);
    if (test == 0) return res;

    std::uint32_t hit_u32 = 0;
    alignas(16) float end_v4[4]{};
    alignas(16) float norm_v4[4]{};
    GameRef ent_ref{};
    const auto status = guarded_ammo_vm<std::int32_t>(
        base, shape_test_result,
        test,
        reinterpret_cast<Cell>(&hit_u32),
        reinterpret_cast<Cell>(end_v4),
        reinterpret_cast<Cell>(norm_v4),
        reinterpret_cast<Cell>(&ent_ref),
        0u);
    if (status != 2 || hit_u32 == 0) return res;

    res.hit = true;
    res.pos = {end_v4[0], end_v4[1], end_v4[2]};
    if (!ent_ref.empty()) {
        const auto ent = resolve_entity_ref(base, ent_ref);
        std::uint32_t h = 0;
        if (ent && read_game_value(ent + 0x9C, h)) {
            const unsigned kind = (h >> 17) & 0x1Fu;
            if ((kind == 3u && valid_ped(base, h) == ent) ||
                (kind == vehicle_kind && valid_entity(base, h, vehicle_kind) == ent)) {
                res.entity = ent;
                res.handle = h;
                res.entity_kind = kind;
            } else if (kind == 4u && valid_entity(base, h, 4u) == ent) {
                std::uintptr_t mptr = 0;
                std::uint64_t mhash = 0;
                std::uint8_t fk = 0, fs = 0;
                if (read_game_value(ent + 0x20, mptr) && mptr &&
                    read_game_value(mptr + 0x60, mhash) && mhash &&
                    v5_city::lookup(mhash, fk, fs)) {
                    res.entity = ent;
                    res.handle = h;
                    res.entity_kind = 4u;
                }
            }
        }
    }
    return res;
}

bool project_point(std::uintptr_t base, Position p, float& x, float& y, bool allow_margin) {
    Cell xyz[2]{};
    std::memcpy(xyz, &p, sizeof(p));
    if (!guarded_ammo_vm<std::uint8_t>(base, npc_screen, xyz[0], xyz[1],
            reinterpret_cast<Cell>(&x), reinterpret_cast<Cell>(&y))) {
        return false;
    }
    if (!std::isfinite(x) || !std::isfinite(y)) return false;
    if (allow_margin) return x >= -0.25f && x <= 1.25f && y >= -0.25f && y <= 1.25f;
    return x >= -0.04f && x <= 1.04f && y >= -0.04f && y <= 1.04f;
}

void insert_nearest(RawCandidate* list, std::uint32_t& count, std::uint32_t limit, const RawCandidate& item) noexcept {
    if (limit == 0) return;
    if (count < limit) {
        list[count++] = item;
        return;
    }
    std::uint32_t worst = 0;
    for (std::uint32_t i = 1; i < count; ++i) {
        if (list[i].dist_sq > list[worst].dist_sq) worst = i;
    }
    if (item.dist_sq < list[worst].dist_sq) {
        list[worst] = item;
    }
}

void insert_best_aim(RawCandidate* list, std::uint32_t& count, std::uint32_t limit, const RawCandidate& item) noexcept {
    if (limit == 0) return;
    if (count < limit) {
        list[count++] = item;
        return;
    }
    std::uint32_t worst = 0;
    for (std::uint32_t i = 1; i < count; ++i) {
        if (list[i].aim_dot < list[worst].aim_dot) worst = i;
    }
    if (item.aim_dot > list[worst].aim_dot) {
        list[worst] = item;
    }
}

bool read_pool_header(std::uintptr_t base, unsigned kind, EntityPoolHeader& header) noexcept {
    std::uintptr_t pool = 0;
    return read_game_value(base + entity_pools + std::uintptr_t(kind) * sizeof(std::uintptr_t), pool) && pool &&
        read_game_value(pool, header) && header.entries && header.marks && header.occupied_mask &&
        header.count <= 65536 && header.stride >= 0xEC && header.stride <= 65536 &&
        header.entries <= UINTPTR_MAX - 0xEC - std::uintptr_t(header.count) * header.stride &&
        header.marks <= UINTPTR_MAX - std::uintptr_t(header.count) * sizeof(std::uint32_t);
}

std::uint32_t gather_pool(
    std::uintptr_t base,
    unsigned kind,
    std::uintptr_t skip_entity,
    Position here,
    bool want_passive,
    float passive_max_dist_sq,
    bool want_active_near,
    bool want_active_ray,
    float cam_fx,
    float cam_fy,
    float cam_fz,
    RawCandidate* passive_out,
    std::uint32_t passive_limit,
    RawCandidate* active_near_out,
    std::uint32_t& active_near_count,
    std::uint32_t active_near_limit,
    RawCandidate* ray_out,
    std::uint32_t& ray_count,
    std::uint32_t ray_limit,
    std::uint32_t& scanned_total) noexcept {
    EntityPoolHeader header{};
    if (!read_pool_header(base, kind, header)) return 0;
    std::uint32_t count = 0;
    constexpr std::uint32_t batch = 64;
    constexpr float ray_max_dist_sq = active_ray_max_dist * active_ray_max_dist;
    std::uint32_t marks[batch]{};
    for (std::uint32_t begin = 0; begin < header.count; begin += batch) {
        const auto take = (header.count - begin) < batch ? (header.count - begin) : batch;
        const auto bytes = take * sizeof(marks[0]);
        SIZE_T got = 0;
        if (!ReadProcessMemory(GetCurrentProcess(),
                reinterpret_cast<const void*>(header.marks + std::uintptr_t(begin) * sizeof(marks[0])),
                marks, bytes, &got) || got != bytes) {
            break;
        }
        for (std::uint32_t j = 0; j < take; ++j) {
            if ((marks[j] & header.occupied_mask) != header.occupied_mask) continue;
            const auto i = begin + j;
            const auto entity = header.entries + std::uintptr_t(i) * header.stride;
            if (entity == skip_entity) continue;
            std::uint32_t handle = 0;
            Position at{};
            if (!read_game_value(entity + 0x9C, handle) || ((handle >> 17) & 0x1Fu) != kind ||
                (handle & 0x1FFFFu) != i || !police_v24::read_position(entity, at)) {
                continue;
            }
            const float dx = at.x - here.x, dy = at.y - here.y, dz = at.z - here.z;
            const float d2 = dx * dx + dy * dy + dz * dz;
            if (d2 < 0.04f || d2 > ray_max_dist_sq) continue;

            const bool within_passive_r = d2 <= passive_max_dist_sq;
            const bool in_passive = want_passive && within_passive_r;
            float aim_dot = -1.0f;
            bool in_active_near = false;
            bool in_ray = false;
            if (!in_passive) {
                if (within_passive_r && want_active_near) {
                    const float inv_d = 1.0f / std::sqrt(d2);
                    aim_dot = (dx * cam_fx + dy * cam_fy + dz * cam_fz) * inv_d;
                    in_active_near = (d2 <= active_close_always_dist_sq) || (aim_dot >= active_near_min_dot);
                } else if (!within_passive_r && want_active_ray) {
                    const float inv_d = 1.0f / std::sqrt(d2);
                    aim_dot = (dx * cam_fx + dy * cam_fy + dz * cam_fz) * inv_d;
                    in_ray = aim_dot >= active_ray_min_dot;
                }
            }
            if (!in_passive && !in_active_near && !in_ray) continue;

            std::uintptr_t model_ptr = 0;
            std::uint64_t model_hash = 0;
            if (!read_game_value(entity + 0x20, model_ptr) || !model_ptr ||
                !read_game_value(model_ptr + 0x60, model_hash) || !model_hash) {
                continue;
            }
            const RawCandidate cand{entity, handle, model_hash, at, d2, aim_dot, kind == vehicle_kind};
            if (in_passive) {
                ++scanned_total;
                insert_nearest(passive_out, count, passive_limit, cand);
            } else if (in_active_near) {
                RawCandidate ranked = cand;
                if (d2 <= active_close_always_dist_sq) ranked.aim_dot = 1.05f - (d2 * 0.001f);
                insert_best_aim(active_near_out, active_near_count, active_near_limit, ranked);
            } else if (in_ray) {
                insert_best_aim(ray_out, ray_count, ray_limit, cand);
            }
        }
    }
    std::sort(passive_out, passive_out + count, [](const RawCandidate& a, const RawCandidate& b) {
        return a.dist_sq < b.dist_sq;
    });
    return count;
}

bool build_ped_target(
    std::uintptr_t base,
    const RawCandidate& c,
    const Position& here,
    const GameRef& player_ref_val,
    std::uintptr_t me_player,
    std::uintptr_t player_veh,
    std::uint8_t wanted,
    std::uint32_t jurisdiction,
    bool want_cones,
    bool want_corpses,
    bool hide_civ,
    bool active_only,
    bool want_bones,
    bool want_melee_parry,
    std::uint32_t& bone_budget,
    ULONGLONG now_ms,
    Target& t,
    bool& out_is_corpse) {
    out_is_corpse = false;
    if (valid_ped(base, c.handle) != c.entity) return false;
    const auto ref = wardrobe_v22::ref_of(base, c.entity);
    if (ref.empty()) return false;

    if (bind_state.has_combat && guarded_ammo_vm<std::uint8_t>(base, police_v24::is_player, ref.a, ref.b)) {
        return false;
    }
    // 跳过野生飞鸟、鱼群等非人类动物，不占用人物 ESP 槽位
    if (bind_state.has_human_check && !guarded_ammo_vm<std::uint8_t>(base, is_ped_human, ref.a, ref.b)) {
        return false;
    }

    const bool dead = guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ref.a, ref.b, 1u) != 0;
    if (dead) {
        if (!want_corpses) return false;
        out_is_corpse = true;
    }

    bool armed = false, combat_player = false, combat_any = false, targeting_player = false;
    bool shooting = false, fleeing = false, is_law = false, seated = false;
    std::uint8_t kind = dead ? kind_corpse : kind_civilian;
    std::uint8_t hp_pct = dead ? 0 : 255;
    std::uint8_t extra = active_only ? extra_active_only : 0;
    if (dead) extra |= extra_corpse;
    std::uint8_t rel_to_player = 255;
    std::int32_t hp_cur = dead ? 0 : -1;
    std::int32_t hp_max = -1;
    std::uint32_t rel_group = 0;
    float speed = 0.0f;
    char weapon_lbl[44]{};
    char empty_sec[28]{};

    if (!dead) {
        if (const auto* cached = lookup_meta(c.handle, now_ms)) {
            kind = cached->kind;
            hp_pct = cached->hp_pct;
            hp_cur = cached->hp_cur;
            hp_max = cached->hp_max;
            rel_group = cached->rel_group;
            rel_to_player = cached->rel_to_player;
            speed = cached->speed;
            extra |= (cached->extra_flags & extra_police_subject);
            armed = (cached->flags & flag_armed) != 0;
            combat_any = (cached->flags & flag_in_combat) != 0;
            targeting_player = (cached->flags & flag_targeting_player) != 0;
            shooting = (cached->flags & flag_shooting) != 0;
            fleeing = (cached->flags & flag_fleeing) != 0;
            seated = (cached->flags & flag_in_vehicle) != 0;
            combat_player = targeting_player || (combat_any && kind == kind_hostile);
            std::memcpy(weapon_lbl, cached->label_primary, sizeof(weapon_lbl));
            if (!active_only && hide_civ && kind == kind_civilian) return false;
        } else {
            const std::uint8_t model_faction = lookup_special_faction_kind(c.model_hash);
            if (bind_state.has_armed) {
                armed = guarded_ammo_vm<std::uint8_t>(base, police_v24::crew_armed, ref.a, ref.b, 4u) != 0;
            }
            bool is_sec_grp = false, hates_grp = false;
            if (bind_state.has_police_group) {
                rel_group = guarded_ammo_vm<std::uint32_t>(base, police_v24::crew_relationship_group, ref.a, ref.b);
                is_law = (rel_group == police_v24::regular_police_group);
                is_sec_grp = (rel_group == kRelGroupSecurityGuard);
                hates_grp = (rel_group == kRelGroupHatesPlayer);
            }
            if (bind_state.has_rel_peds) {
                const auto r = guarded_ammo_vm<std::int32_t>(
                    base, rel_between_peds, ref.a, ref.b, player_ref_val.a, player_ref_val.b);
                if (r >= 0 && r <= 5) rel_to_player = static_cast<std::uint8_t>(r);
            }
            if (bind_state.has_combat) {
                combat_player = guarded_ammo_vm<std::uint8_t>(
                    base, police_v24::in_combat, ref.a, ref.b, player_ref_val.a, player_ref_val.b) != 0;
                combat_any = combat_player ||
                    guarded_ammo_vm<std::uint8_t>(base, police_v24::in_combat, ref.a, ref.b, Cell{}, Cell{}) != 0;
                shooting = guarded_ammo_vm<std::uint8_t>(base, police_v24::ped_shooting, ref.a, ref.b) != 0;
                fleeing = guarded_ammo_vm<std::uint8_t>(base, police_v24::is_fleeing, ref.a, ref.b) != 0;
            }
            if (bind_state.has_target && (combat_any || armed || is_law || model_faction != 0)) {
                const auto tgt = police_v24::checked_target(base, ref, c.handle);
                targeting_player = tgt != 0 && (tgt == me_player || (player_veh != 0 && tgt == player_veh));
            }

            kind = classify_ped_v34(
                combat_player, combat_any, targeting_player, shooting, armed,
                is_law, is_sec_grp, hates_grp, model_faction, rel_to_player, wanted);
            if (bind_state.has_vehicle) {
                seated = guarded_ammo_vm<std::uint8_t>(base, in_vehicle, ref.a, ref.b, 0u, 0u, 0u) != 0;
            }
            if (bind_state.has_health) {
                hp_cur = guarded_ammo_vm<int>(base, scene_v22::get_health, ref.a, ref.b);
                hp_max = guarded_ammo_vm<int>(base, scene_v22::get_max_health, ref.a, ref.b, 0u);
                hp_pct = clamp_hp_percent(hp_cur, hp_max);
            }
            if (bind_state.has_speed) {
                const auto raw_speed = guarded_ammo_vm<float>(base, police_v24::entity_speed, ref.a, ref.b);
                if (std::isfinite(raw_speed) && raw_speed >= 0.0f && raw_speed < 200.0f) speed = raw_speed;
            }
            if (armed || kind != kind_civilian) {
                resolve_ped_weapon_label(base, ref, weapon_lbl);
            }
            if (bind_state.has_incident && jurisdiction != 0 && kind != kind_civilian && kind != kind_law) {
                const auto inc = guarded_ammo_vm<std::int32_t>(
                    base, police_v24::incident_for_ped, ref.a, ref.b, jurisdiction, 1u);
                if (inc >= 0) extra |= extra_police_subject;
            }

            std::uint8_t mflags = 0;
            if (armed) mflags |= flag_armed;
            if (combat_any) mflags |= flag_in_combat;
            if (targeting_player) mflags |= flag_targeting_player;
            if (shooting) mflags |= flag_shooting;
            if (fleeing) mflags |= flag_fleeing;
            if (seated) mflags |= flag_in_vehicle;
            store_meta(c.handle, now_ms, kind, mflags, hp_pct, extra, rel_to_player, 0,
                       hp_cur, hp_max, rel_group, speed, weapon_lbl, empty_sec);
            if (!active_only && hide_civ && kind == kind_civilian) return false;
        }
    } else if (bind_state.has_health) {
        hp_max = guarded_ammo_vm<int>(base, scene_v22::get_max_health, ref.a, ref.b, 0u);
    }

    const auto fwd = guarded_ammo_vm<waypoint_detail::Vector>(base, waypoint_detail::forward_vector, ref.a, ref.b).value;
    float fx = std::isfinite(fwd.x) ? fwd.x : 0.0f;
    float fy = std::isfinite(fwd.y) ? fwd.y : 0.0f;
    const float flen = std::hypot(fx, fy);
    if (flen > 0.001f) { fx /= flen; fy /= flen; } else { fx = 0.0f; fy = 1.0f; }

    const float rx = c.pos.x - here.x;
    const float ry = c.pos.y - here.y;
    const float rz = c.pos.z - here.z;
    const float dist = std::sqrt(c.dist_sq);
    const float hdist = std::hypot(rx, ry);
    const float facing_dot = hdist > 0.1f ? (fx * (-rx) + fy * (-ry)) / hdist : 0.0f;

    t = {};
    t.model_hash = c.model_hash;
    t.handle = c.handle;
    t.rel_group = rel_group;
    t.hp_cur = hp_cur;
    t.hp_max = hp_max;
    t.kind = kind;
    t.hp_pct = hp_pct;
    t.alert_pct = compute_alert_pct(kind, combat_player, targeting_player, shooting, fleeing, dist, facing_dot);
    t.extra_flags = extra;
    t.rel_to_player = rel_to_player;
    t.seat_count = 0;
    t.heading_deg = forward_to_heading_deg(fx, fy);
    t.rel_x = rx;
    t.rel_y = ry;
    t.rel_z = rz;
    t.dist = dist;
    t.fwd_x = fx;
    t.fwd_y = fy;
    t.speed = speed;
    std::memcpy(t.label_primary, weapon_lbl, sizeof(t.label_primary));

    std::uint8_t tflags = 0;
    if (armed) tflags |= flag_armed;
    if (combat_any) tflags |= flag_in_combat;
    if (targeting_player) tflags |= flag_targeting_player;
    if (shooting) tflags |= flag_shooting;
    if (fleeing) tflags |= flag_fleeing;
    if (seated) tflags |= flag_in_vehicle;

    float sx = 0.0f, sy = 0.0f;
    if (project_point(base, c.pos, sx, sy, false)) {
        float ignore = 0.0f;
        float top_y = sy, bot_y = sy;
        const float top_off = dead ? 0.35f : 0.92f;
        const float bot_off = dead ? 0.25f : 0.94f;
        const bool has_top = project_point(base, {c.pos.x, c.pos.y, c.pos.z + top_off}, ignore, top_y, true);
        const bool has_bot = project_point(base, {c.pos.x, c.pos.y, c.pos.z - bot_off}, ignore, bot_y, true);
        if (!has_top && has_bot) top_y = std::fmax(-0.08f, 2.0f * sy - bot_y);
        if (!has_bot && has_top) bot_y = std::fmin(1.08f, 2.0f * sy - top_y);
        if (bot_y > top_y + 0.002f) {
            t.screen_x = sx;
            t.screen_y = sy;
            t.screen_top = top_y;
            t.screen_bottom = bot_y;
            tflags |= flag_on_screen;

            if (!active_only && !dead && want_cones && !seated && kind != kind_civilian && dist <= 52.0f) {
                const float cone_len = kind == kind_hostile ? 15.0f : 11.5f;
                const float ground_z = c.pos.z - 0.86f;
                const float base_yaw = std::atan2(fx, fy);
                constexpr float offsets[5]{-0.44f, -0.22f, 0.0f, 0.22f, 0.44f};
                bool cone_ok = project_point(base, {c.pos.x, c.pos.y, ground_z}, t.cone_x[0], t.cone_y[0], true);
                for (int k = 0; k < 5 && cone_ok; ++k) {
                    const float ang = base_yaw + offsets[k];
                    const Position tip{
                        c.pos.x + std::sin(ang) * cone_len,
                        c.pos.y + std::cos(ang) * cone_len,
                        ground_z,
                    };
                    cone_ok = project_point(base, tip, t.cone_x[k + 1], t.cone_y[k + 1], true);
                }
                if (cone_ok) tflags |= flag_cone_valid;
            }
        }
    }

    // v3.5+ 近战威胁实时判定（3.85m 内 360° 检测，提前于 active_only 屏幕裁切，确保背后攻击者与关闭 NPC 线框时仍可稳定捕获）
    if (!dead && want_melee_parry && !seated && dist <= 3.85f && bind_state.has_melee_check) {
        const auto is_mel = checked_function<std::uint8_t (*)(std::uintptr_t)>(base, is_ped_in_melee_combat.rva);
        bool melee_on_me = (is_mel(c.entity) != 0) && (combat_player || targeting_player || kind == kind_hostile);
        if (!melee_on_me) {
            const auto mt = guarded_ammo_vm<GameRef>(base, get_melee_target_for_ped, ref.a, ref.b);
            if (!mt.empty() && resolve_entity_ref(base, mt) == me_player) {
                melee_on_me = true;
            }
        }
        if (melee_on_me) {
            t.bone_flags |= bone_melee_player;
        }
    }

    if (active_only && ((tflags & flag_on_screen) == 0) && ((t.bone_flags & bone_melee_player) == 0)) return false;

    // v3.5 仅对准星附近存活目标实时解析真实 3D 头部/心脏骨骼（每帧预算上限 12，不拖慢主线程）
    if (!dead && want_bones && bone_budget > 0 && (tflags & flag_on_screen) != 0 &&
        std::fabs(t.screen_x - 0.5f) <= 0.25f && std::fabs(t.screen_y - 0.5f) <= 0.28f) {
        --bone_budget;
        resolve_ped_aim_bones(base, c.entity, c.pos, t);
    }

    std::uint32_t after_handle = 0;
    if (!read_game_value(c.entity + 0x9C, after_handle) || after_handle != c.handle) return false;
    t.flags = tflags;
    return true;
}

bool build_vehicle_target(
    std::uintptr_t base,
    const RawCandidate& c,
    const Position& here,
    const GameRef& player_ref_val,
    bool active_only,
    ULONGLONG now_ms,
    Target& t) {
    if (valid_entity(base, c.handle, vehicle_kind) != c.entity) return false;
    const auto ref = wardrobe_v22::ref_of(base, c.entity);
    if (ref.empty()) return false;

    const float rx = c.pos.x - here.x;
    const float ry = c.pos.y - here.y;
    const float rz = c.pos.z - here.z;
    const float dist = std::sqrt(c.dist_sq);

    float speed = 0.0f;
    bool has_driver = false;
    bool threat_veh = false;
    bool veh_combat = false;
    std::uint8_t driver_kind = 255;
    std::uint8_t seats = 0;
    std::int32_t hp_cur = -1, hp_max = -1;
    std::uint8_t hp_pct = 255;
    char veh_name[44]{};
    char veh_make[28]{};

    if (const auto* cached = lookup_meta(c.handle, now_ms)) {
        speed = cached->speed;
        hp_pct = cached->hp_pct;
        hp_cur = cached->hp_cur;
        hp_max = cached->hp_max;
        driver_kind = cached->rel_to_player;
        seats = cached->seat_count;
        has_driver = (cached->flags & flag_in_vehicle) != 0;
        veh_combat = (cached->flags & flag_in_combat) != 0;
        threat_veh = (cached->extra_flags & extra_veh_threat) != 0;
        std::memcpy(veh_name, cached->label_primary, sizeof(veh_name));
        std::memcpy(veh_make, cached->label_secondary, sizeof(veh_make));
    } else {
        resolve_vehicle_labels(base, c.entity, ref, c.model_hash, veh_name, veh_make, seats);
        if (bind_state.has_speed) {
            const auto raw_speed = guarded_ammo_vm<float>(base, police_v24::entity_speed, ref.a, ref.b);
            if (std::isfinite(raw_speed) && raw_speed >= 0.0f && raw_speed < 200.0f) speed = raw_speed;
        }
        if (bind_state.has_vehicle) {
            const auto driver = guarded_ammo_vm<GameRef>(base, person_in_seat, ref.a, ref.b, std::int32_t{-1});
            has_driver = !driver.empty();
            if (has_driver) {
                driver_kind = kind_civilian;
                bool drv_combat = false, drv_shoot = false, drv_law = false, drv_armed = false;
                std::uint8_t drv_model_faction = 0;
                const auto drv_ent = resolve_entity_ref(base, driver);
                if (drv_ent) {
                    std::uintptr_t d_arch = 0;
                    std::uint64_t d_mhash = 0;
                    if (read_game_value(drv_ent + 0x20, d_arch) && d_arch &&
                        read_game_value(d_arch + 0x60, d_mhash)) {
                        drv_model_faction = lookup_special_faction_kind(d_mhash);
                    }
                }
                if (bind_state.has_combat) {
                    drv_combat = guarded_ammo_vm<std::uint8_t>(
                        base, police_v24::in_combat, driver.a, driver.b, player_ref_val.a, player_ref_val.b) != 0;
                    drv_shoot = guarded_ammo_vm<std::uint8_t>(
                        base, police_v24::ped_shooting, driver.a, driver.b) != 0;
                }
                if (bind_state.has_police_group) {
                    const auto grp = guarded_ammo_vm<std::uint32_t>(
                        base, police_v24::crew_relationship_group, driver.a, driver.b);
                    drv_law = (grp == police_v24::regular_police_group);
                }
                if (bind_state.has_armed && !drv_combat && !drv_shoot && !drv_law && drv_model_faction == 0) {
                    drv_armed = guarded_ammo_vm<std::uint8_t>(
                        base, police_v24::crew_armed, driver.a, driver.b, 4u) != 0;
                }
                veh_combat = drv_combat || drv_shoot;
                if (veh_combat) driver_kind = kind_hostile;
                else if (drv_law || drv_model_faction == kind_law) driver_kind = kind_law;
                else if (drv_model_faction == kind_gang) driver_kind = kind_gang;
                else if (drv_model_faction == kind_guard || drv_armed) driver_kind = kind_guard;
                threat_veh = driver_kind != kind_civilian;
            }
        }
        if (bind_state.has_health) {
            hp_cur = guarded_ammo_vm<int>(base, scene_v22::get_health, ref.a, ref.b);
            hp_max = guarded_ammo_vm<int>(base, scene_v22::get_max_health, ref.a, ref.b, 0u);
            hp_pct = clamp_hp_percent(hp_cur, hp_max);
        }
        const std::uint8_t mflags = (has_driver ? flag_in_vehicle : 0) | (veh_combat ? flag_in_combat : 0);
        const std::uint8_t mextra = threat_veh ? extra_veh_threat : 0;
        store_meta(c.handle, now_ms, kind_vehicle, mflags, hp_pct, mextra, driver_kind, seats,
                   hp_cur, hp_max, 0, speed, veh_name, veh_make);
    }

    const auto fwd = guarded_ammo_vm<waypoint_detail::Vector>(base, waypoint_detail::forward_vector, ref.a, ref.b).value;
    float fx = std::isfinite(fwd.x) ? fwd.x : 0.0f;
    float fy = std::isfinite(fwd.y) ? fwd.y : 0.0f;
    const float flen = std::hypot(fx, fy);
    if (flen > 0.001f) { fx /= flen; fy /= flen; } else { fx = 0.0f; fy = 1.0f; }

    t = {};
    t.model_hash = c.model_hash;
    t.handle = c.handle;
    t.hp_cur = hp_cur;
    t.hp_max = hp_max;
    t.kind = kind_vehicle;
    t.hp_pct = hp_pct;
    t.alert_pct = veh_combat ? 85 : (threat_veh ? 48 : (has_driver ? 15 : 0));
    t.extra_flags = (active_only ? extra_active_only : 0) | (threat_veh ? extra_veh_threat : 0);
    t.rel_to_player = driver_kind;
    t.seat_count = seats;
    t.heading_deg = forward_to_heading_deg(fx, fy);
    t.rel_x = rx;
    t.rel_y = ry;
    t.rel_z = rz;
    t.dist = dist;
    t.fwd_x = fx;
    t.fwd_y = fy;
    t.speed = speed;
    std::memcpy(t.label_primary, veh_name, sizeof(t.label_primary));
    std::memcpy(t.label_secondary, veh_make, sizeof(t.label_secondary));

    std::uint8_t tflags = (has_driver ? flag_in_vehicle : 0) | (veh_combat ? flag_in_combat : 0);
    float sx = 0.0f, sy = 0.0f;
    if (project_point(base, c.pos, sx, sy, false)) {
        float ignore = 0.0f;
        float top_y = sy, bot_y = sy;
        const bool has_top = project_point(base, {c.pos.x, c.pos.y, c.pos.z + 1.10f}, ignore, top_y, true);
        const bool has_bot = project_point(base, {c.pos.x, c.pos.y, c.pos.z - 0.65f}, ignore, bot_y, true);
        if (!has_top && has_bot) top_y = std::fmax(-0.08f, 2.0f * sy - bot_y);
        if (!has_bot && has_top) bot_y = std::fmin(1.08f, 2.0f * sy - top_y);
        if (bot_y > top_y + 0.002f) {
            t.screen_x = sx;
            t.screen_y = sy;
            t.screen_top = top_y;
            t.screen_bottom = bot_y;
            tflags |= flag_on_screen;
        }
    }
    if (active_only && ((tflags & flag_on_screen) == 0)) return false;
    t.flags = tflags;
    return true;
}

bool build_city_target(
    std::uintptr_t base,
    std::uintptr_t entity,
    std::uint32_t handle,
    std::uint64_t model_hash,
    std::uint8_t fkind,
    std::uint8_t fsub,
    Position pos,
    const Position& here,
    Target& t) noexcept {
    if (valid_entity(base, handle, 4u) != entity) return false;
    Position live_pos = pos;
    if (police_v24::read_position(entity, live_pos)) {
        pos = live_pos;
    }
    const float rx = pos.x - here.x;
    const float ry = pos.y - here.y;
    const float rz = pos.z - here.z;
    const float d2 = rx * rx + ry * ry + rz * rz;
    if (d2 < 0.04f || d2 > 140.0f * 140.0f) return false;

    float sx = 0.0f, sy = 0.0f;
    if (!project_point(base, pos, sx, sy, false)) return false;
    float ignore = 0.0f;
    float top_y = sy, bot_y = sy;
    const float top_off = (fkind == kind_atm) ? 0.95f : 0.28f;
    const float bot_off = (fkind == kind_atm) ? 0.65f : 0.28f;
    const bool has_top = project_point(base, {pos.x, pos.y, pos.z + top_off}, ignore, top_y, true);
    const bool has_bot = project_point(base, {pos.x, pos.y, pos.z - bot_off}, ignore, bot_y, true);
    if (!has_top && has_bot) top_y = std::fmax(-0.08f, 2.0f * sy - bot_y);
    if (!has_bot && has_top) bot_y = std::fmin(1.08f, 2.0f * sy - top_y);
    if (bot_y - top_y < 0.024f) {
        top_y = sy - 0.014f;
        bot_y = sy + 0.014f;
    }

    t = {};
    t.model_hash = model_hash;
    t.handle = handle;
    t.kind = fkind;
    t.flags = flag_on_screen;
    t.hp_pct = 100;
    t.alert_pct = (fkind == kind_cctv) ? 35 : (fkind == kind_alarm ? 45 : 0);
    t.extra_flags = extra_active_only;
    t.rel_to_player = 255;
    t.seat_count = fsub;
    t.rel_x = rx;
    t.rel_y = ry;
    t.rel_z = rz;
    t.dist = std::sqrt(d2);
    t.screen_x = sx;
    t.screen_y = sy;
    t.screen_top = top_y;
    t.screen_bottom = bot_y;
    const unsigned tag_id = static_cast<unsigned>(handle & 0xFFFFu);
    if (fkind == kind_cctv) {
        std::snprintf(t.label_primary, sizeof(t.label_primary), "CAM-%04X", tag_id);
        const char* sub_name = (fsub == 0u) ? "DOME CCTV" : (fsub == 1u ? "POLE CCTV" : "WALL CCTV");
        safe_copy_cstr(t.label_secondary, sub_name);
    } else if (fkind == kind_atm) {
        std::snprintf(t.label_primary, sizeof(t.label_primary), "ATM-%04X", tag_id);
        const char* sub_name = (fsub == 0u) ? "FLEECA" : (fsub == 1u ? "BANK ATM" : (fsub == 2u ? "WALL ATM" : "KIOSK"));
        safe_copy_cstr(t.label_secondary, sub_name);
    } else {
        std::snprintf(t.label_primary, sizeof(t.label_primary), "ALM-%04X", tag_id);
        safe_copy_cstr(t.label_secondary, "KEYPAD");
    }
    return true;
}

inline void refresh_city_facility_cache(std::uintptr_t base, Position here, std::uint8_t filter_mode) noexcept {
    city_cache_count = 0;
    EntityPoolHeader header{};
    if (!read_pool_header(base, 4u, header)) return;

    struct RawCity {
        std::uintptr_t entity;
        std::uint32_t handle;
        std::uint64_t model_hash;
        Position pos;
        float dist_sq;
        std::uint8_t kind;
        std::uint8_t sub;
    };
    RawCity best[max_city_cache]{};
    std::uint32_t best_n = 0;
    constexpr float kMaxCityDistSq = 65.0f * 65.0f;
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
            const auto i = begin + j;
            const auto ent = header.entries + std::uintptr_t(i) * header.stride;
            std::uint32_t handle = 0;
            Position at{};
            if (!read_game_value(ent + 0x9C, handle) || ((handle >> 17) & 0x1Fu) != 4u ||
                (handle & 0x1FFFFu) != i || !police_v24::read_position(ent, at)) {
                continue;
            }
            const float dx = at.x - here.x, dy = at.y - here.y, dz = at.z - here.z;
            const float d2 = dx * dx + dy * dy + dz * dz;
            if (d2 < 0.04f || d2 > kMaxCityDistSq) continue;
            std::uintptr_t mptr = 0;
            std::uint64_t mhash = 0;
            if (!read_game_value(ent + 0x20, mptr) || !mptr ||
                !read_game_value(mptr + 0x60, mhash) || !mhash) {
                continue;
            }
            std::uint8_t fk = 0, fs = 0;
            if (!v5_city::lookup(mhash, fk, fs) || !v5_city::passes_filter(fk, filter_mode)) continue;

            const RawCity cand{ent, handle, mhash, at, d2, fk, fs};
            if (best_n < max_city_cache) {
                best[best_n++] = cand;
            } else {
                std::uint32_t far_i = 0;
                for (std::uint32_t k = 1; k < max_city_cache; ++k) {
                    if (best[k].dist_sq > best[far_i].dist_sq) far_i = k;
                }
                if (d2 < best[far_i].dist_sq) best[far_i] = cand;
            }
        }
    }
    std::sort(best, best + best_n, [](const RawCity& a, const RawCity& b) {
        return a.dist_sq < b.dist_sq;
    });
    city_cache_count = best_n;
    for (std::uint32_t i = 0; i < best_n; ++i) {
        city_cache[i] = {best[i].entity, best[i].handle, best[i].model_hash, best[i].pos,
                         best[i].kind, best[i].sub, 1u};
    }
}

inline bool target_already_written(const Snapshot& out, std::uint32_t written, std::uint32_t handle) noexcept {
    for (std::uint32_t i = 0; i < written; ++i) {
        if (out.targets[i].handle == handle) return true;
    }
    return false;
}

inline float screen_center_dist_sq(const Target& t) noexcept {
    const float dx = t.screen_x - 0.5f;
    const float dy = t.screen_y - 0.5f;
    return dx * dx + dy * dy;
}

bool make_candidate_from_entity(
    std::uintptr_t entity,
    std::uint32_t handle,
    bool is_veh,
    Position here,
    RawCandidate& out_cand) noexcept {
    Position at{};
    std::uintptr_t mptr = 0;
    std::uint64_t mhash = 0;
    if (!police_v24::read_position(entity, at) ||
        !read_game_value(entity + 0x20, mptr) || !mptr ||
        !read_game_value(mptr + 0x60, mhash) || !mhash) {
        return false;
    }
    const float dx = at.x - here.x, dy = at.y - here.y, dz = at.z - here.z;
    const float d2 = dx * dx + dy * dy + dz * dz;
    if (d2 < 0.04f || d2 > active_ray_max_dist * active_ray_max_dist) return false;
    out_cand = {entity, handle, mhash, at, d2, 1.0f, is_veh};
    return true;
}

int scan_locked(std::uintptr_t base, float max_range, std::uint32_t flags, Snapshot& out) {
    out = {};
    out.world_hour = 255;
    out.world_minute = 255;
    out.player_veh_hp_pct = 255;

    if (guarded_ammo_vm<std::int32_t>(base, network_script) ||
        guarded_ammo_vm<std::int32_t>(base, script_id) <= 0) {
        return scan_skip;
    }
    if (guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::switching_player)) {
        return scan_paused;
    }

    const auto cur_frame = guarded_ammo_vm<std::uint32_t>(base, frame_count);
    if (cur_frame != 0 && cur_frame == last_game_frame) {
        return scan_skip;
    }
    const ULONGLONG now_ms = GetTickCount64();

    const auto me = player_token(base);
    if (!me.player || valid_ped(base, me.handle) != me.player) return scan_paused;
    Position here{};
    if (!police_v24::read_position(me.player, here)) return scan_skip;
    const auto player_ref_val = player(base);
    if (player_ref_val.empty()) return scan_paused;

    // 优先使用实际渲染相机位置与旋转（含开镜/狙击/第一人称/过肩），并按实测弧度正确解算前向向量与罗盘方位
    Position cam_pos = here;
    cam_pos.z += 0.65f;
    Position cam_rot{};
    if (bind_state.has_final_cam) {
        cam_pos = guarded_ammo_vm<noclip_detail::Vector>(base, final_cam_coord).value;
        cam_rot = guarded_ammo_vm<noclip_detail::Vector>(base, final_cam_rot, 2u).value;
    } else {
        if (bind_state.has_gameplay_cam_coord) {
            cam_pos = guarded_ammo_vm<noclip_detail::Vector>(base, gameplay_cam_coord).value;
        }
        cam_rot = guarded_ammo_vm<noclip_detail::Vector>(base, noclip_detail::camera_rotation, 2u).value;
    }
    if (!std::isfinite(cam_rot.z) || !std::isfinite(cam_rot.x) ||
        !std::isfinite(cam_pos.x) || !std::isfinite(cam_pos.y) || !std::isfinite(cam_pos.z)) {
        return scan_skip;
    }

    constexpr float kRadToDeg = 57.29577951308232f;
    const float compass_yaw = camera_rot_z_rad_to_compass_deg(cam_rot.z);
    const float cam_pitch = clamp_f(cam_rot.x * kRadToDeg, -89.0f, 89.0f);
    float cam_fx = 0.0f, cam_fy = 1.0f, cam_fz = 0.0f;
    camera_forward_from_rad(cam_rot.x, cam_rot.z, cam_fx, cam_fy, cam_fz);

    std::uintptr_t player_veh = 0;
    GameRef player_veh_ref{};
    std::uint64_t player_veh_model_hash = 0;
    float player_veh_speed = 0.0f;
    std::uint8_t player_veh_hp_pct = 255;
    float player_veh_pitch_deg = 0.0f;
    char player_veh_name[44]{};
    char player_veh_make[28]{};
    std::uint8_t player_veh_seats = 0;
    if (bind_state.has_vehicle) {
        player_veh = police_v24::occupied_vehicle(base, player_ref_val);
        if (player_veh != 0) {
            std::uintptr_t model_ptr = 0;
            if (read_game_value(player_veh + 0x20, model_ptr) && model_ptr) {
                read_game_value(model_ptr + 0x60, player_veh_model_hash);
            }
            player_veh_ref = wardrobe_v22::ref_of(base, player_veh);
            if (!player_veh_ref.empty()) {
                resolve_vehicle_labels(base, player_veh, player_veh_ref, player_veh_model_hash,
                                       player_veh_name, player_veh_make, player_veh_seats);
                if (bind_state.has_speed) {
                    const auto spd = guarded_ammo_vm<float>(base, police_v24::entity_speed, player_veh_ref.a, player_veh_ref.b);
                    if (std::isfinite(spd) && spd >= 0.0f && spd < 250.0f) player_veh_speed = spd;
                }
                if (bind_state.has_health) {
                    const auto vhp = guarded_ammo_vm<int>(base, scene_v22::get_health, player_veh_ref.a, player_veh_ref.b);
                    const auto vmax = guarded_ammo_vm<int>(base, scene_v22::get_max_health, player_veh_ref.a, player_veh_ref.b, 0u);
                    player_veh_hp_pct = clamp_hp_percent(vhp, vmax);
                }
                const auto vfwd = guarded_ammo_vm<waypoint_detail::Vector>(
                    base, waypoint_detail::forward_vector, player_veh_ref.a, player_veh_ref.b).value;
                if (std::isfinite(vfwd.z)) {
                    player_veh_pitch_deg = std::asin(clamp_f(vfwd.z, -1.0f, 1.0f)) * kRadToDeg;
                }
            }
        }
    }

    std::uint8_t wanted = 0;
    if (bind_state.has_wanted) {
        const auto w = guarded_ammo_vm<int>(base, police_v24::wanted_level, player_ref_val.a, player_ref_val.b);
        if (w > 0 && w <= 6) wanted = static_cast<std::uint8_t>(w);
    }

    std::int32_t gh = -1, gm = -1;
    if (read_game_value(base + clock_hour_rva, gh) && gh >= 0 && gh < 24) {
        out.world_hour = static_cast<std::uint8_t>(gh);
    }
    if (read_game_value(base + clock_minute_rva, gm) && gm >= 0 && gm < 60) {
        out.world_minute = static_cast<std::uint8_t>(gm);
    }

    if (last_env_poll_ms == 0 || now_ms - last_env_poll_ms >= 350) {
        last_env_poll_ms = now_ms;
        if (bind_state.has_weather) {
            cached_weather_hash = guarded_ammo_vm<std::uint32_t>(base, scene_v22::next_weather);
        }
        if (bind_state.has_jurisdiction) {
            cached_jurisdiction_hash = guarded_ammo_vm<std::uint32_t>(
                base, police_v24::law_jurisdiction, player_ref_val.a, player_ref_val.b);
        }
    }

    const bool sonar_reveal = (flags & scan_sonar_reveal) != 0;
    const bool want_npc_passive = sonar_reveal || ((flags & scan_npc_passive) != 0);
    const bool npc_threats_only = !sonar_reveal && ((flags & scan_npc_threats_only) != 0);
    const bool want_veh_passive = sonar_reveal || ((flags & scan_veh_passive) != 0);
    const bool veh_threats_only = !sonar_reveal && ((flags & scan_veh_threats_only) != 0);
    const bool want_cones = (flags & scan_cones) != 0;
    const bool want_corpses = sonar_reveal || ((flags & scan_corpses) != 0);
    const bool want_target_scan = (flags & scan_target_scan) != 0;
    const bool want_veh_scan = want_target_scan && ((flags & scan_veh_scan) != 0);
    const bool want_bones = (flags & scan_bones) != 0;
    const bool want_melee_parry = (flags & scan_melee_parry) != 0;
    const bool want_city_hack = want_target_scan && ((flags & scan_city_hack) != 0);
    const std::uint8_t city_filter =
        (flags & scan_city_filter_atm) != 0 ? 2u :
        ((flags & scan_city_filter_cam) != 0 ? 1u : 0u);
    std::uint32_t bone_budget = want_bones ? 12u : 0u;

    // ===== 3D 物理模型精准射线检测（先全碰撞可见射线，再按需 ESP 穿透射线）=====
    RayProbeHit vis_hit{};
    RayProbeHit esp_hit{};
    if (want_target_scan && bind_state.has_raycast) {
        const Position ray_end{
            cam_pos.x + cam_fx * physics_ray_max_dist,
            cam_pos.y + cam_fy * physics_ray_max_dist,
            cam_pos.z + cam_fz * physics_ray_max_dist,
        };
        // flags=31 (MAP=1 | VEHICLES=2 | PEDS=4|8 | OBJECTS=16)
        vis_hit = run_los_probe(base, cam_pos, ray_end, 31u, player_ref_val);
        if (vis_hit.hit && player_veh != 0 && vis_hit.entity == player_veh && !player_veh_ref.empty()) {
            const Position resume_from{
                vis_hit.pos.x + cam_fx * 0.35f,
                vis_hit.pos.y + cam_fy * 0.35f,
                vis_hit.pos.z + cam_fz * 0.35f,
            };
            vis_hit = run_los_probe(base, resume_from, ray_end, 31u, player_veh_ref);
        }
        if (vis_hit.hit) {
            bool vis_city_ok = true;
            if (vis_hit.entity_kind == 4u) {
                vis_city_ok = false;
                if (want_city_hack && vis_hit.entity != 0) {
                    std::uintptr_t mptr = 0;
                    std::uint64_t mhash = 0;
                    std::uint8_t fk = 0, fs = 0;
                    if (read_game_value(vis_hit.entity + 0x20, mptr) && mptr &&
                        read_game_value(mptr + 0x60, mhash) && mhash &&
                        v5_city::lookup(mhash, fk, fs) &&
                        v5_city::passes_filter(fk, city_filter)) {
                        vis_city_ok = true;
                    }
                }
            }
            if (vis_hit.entity != 0 && vis_hit.entity != me.player && vis_hit.entity != player_veh && vis_city_ok) {
                out.ray_visible_handle = vis_hit.handle;
                out.ray_blocked = 0;
            } else {
                out.ray_visible_handle = 0;
                out.ray_blocked = 1;
            }
        }
        // 仅当可见射线被墙体遮挡或未命中实体，且被动 ESP 线框开启时，发射第 2 条仅针对 Ped/Veh 的穿透射线
        if (out.ray_visible_handle == 0 && (want_npc_passive || want_veh_passive)) {
            esp_hit = run_los_probe(base, cam_pos, ray_end, 14u, player_ref_val);
            if (esp_hit.hit && player_veh != 0 && esp_hit.entity == player_veh && !player_veh_ref.empty()) {
                const Position resume_from{
                    esp_hit.pos.x + cam_fx * 0.35f,
                    esp_hit.pos.y + cam_fy * 0.35f,
                    esp_hit.pos.z + cam_fz * 0.35f,
                };
                esp_hit = run_los_probe(base, resume_from, ray_end, 14u, player_veh_ref);
            }
            if (esp_hit.hit && esp_hit.entity != 0 && esp_hit.entity != me.player && esp_hit.entity != player_veh) {
                out.ray_esp_handle = esp_hit.handle;
            }
        }
    }

    const float clamped_range = clamp_f(max_range, 20.0f, 150.0f);
    const float max_dist_sq = clamped_range * clamped_range;
    std::uint32_t total_scanned = 0;
    std::uint32_t active_ped_count = 0;
    std::uint32_t active_veh_count = 0;
    std::uint32_t ray_count = 0;

    const bool want_active_peds = want_target_scan || want_bones || want_melee_parry;
    const auto ped_count = gather_pool(
        base, 3u, me.player, here,
        want_npc_passive, max_dist_sq,
        want_active_peds && !want_npc_passive, want_target_scan || want_bones,
        cam_fx, cam_fy, cam_fz,
        ped_scratch, max_ped_candidates,
        active_ped_scratch, active_ped_count, max_active_near_peds,
        ray_scratch, ray_count, max_active_ray_candidates,
        total_scanned);

    std::uint32_t veh_count = 0;
    if (want_veh_passive || want_veh_scan) {
        veh_count = gather_pool(
            base, vehicle_kind, player_veh, here,
            want_veh_passive, max_dist_sq,
            want_veh_scan && !want_veh_passive, want_veh_scan,
            cam_fx, cam_fy, cam_fz,
            veh_scratch, max_vehicle_candidates,
            active_veh_scratch, active_veh_count, max_active_near_vehs,
            ray_scratch, ray_count, max_active_ray_candidates,
            total_scanned);
    }

    out.player_veh_model_hash = player_veh_model_hash;
    out.valid = 1;
    out.player_in_vehicle = player_veh != 0 ? 1 : 0;
    out.wanted_level = wanted;
    out.capabilities = packed_capabilities();
    out.player_veh_hp_pct = player_veh_hp_pct;
    out.cam_yaw_deg = compass_yaw;
    out.cam_pitch_deg = cam_pitch;
    out.player_x = here.x;
    out.player_y = here.y;
    out.player_z = here.z;
    out.weather_hash = cached_weather_hash;
    out.jurisdiction_hash = cached_jurisdiction_hash;
    out.player_veh_speed = player_veh_speed;
    out.player_veh_pitch_deg = player_veh_pitch_deg;
    out.total_scanned = total_scanned;
    std::memcpy(out.player_veh_name, player_veh_name, sizeof(out.player_veh_name));
    std::memcpy(out.player_veh_make, player_veh_make, sizeof(out.player_veh_make));
    out.cam_x = cam_pos.x;
    out.cam_y = cam_pos.y;
    out.cam_z = cam_pos.z;
    out.cam_yaw_rad = cam_rot.z;
    out.cam_pitch_rad = cam_rot.x;
    out.melee_threat_dist = 999.0f;
    out.player_aiming_firearm = (player_veh == 0 && detect_player_aiming_firearm(base, me.player, player_ref_val)) ? 1u : 0u;

    std::uint32_t written = 0;
    std::uint32_t threat_written = 0;
    std::uint32_t civ_deferred = 0;
    std::uint32_t corpse_deferred = 0;
    const bool hide_civ_totally = npc_threats_only && !want_target_scan;

    // 1. 高危与特殊势力 NPC（敌对 / 帮派 / 执法 / 安保）
    for (std::uint32_t i = 0; i < ped_count; ++i) {
        Target t{};
        bool is_corpse = false;
        if (!build_ped_target(
                base, ped_scratch[i], here, player_ref_val, me.player, player_veh,
                wanted, cached_jurisdiction_hash, want_cones, want_corpses, hide_civ_totally,
                false, want_bones, want_melee_parry, bone_budget, now_ms, t, is_corpse)) {
            continue;
        }
        if ((t.bone_flags & bone_melee_player) != 0 && t.dist < out.melee_threat_dist) {
            out.melee_threat_active = 1u;
            out.melee_threat_dist = t.dist;
            out.melee_threat_handle = t.handle;
            const float cam_rx = cam_fy;
            const float cam_ry = -cam_fx;
            const float fwd_dot = t.rel_x * cam_fx + t.rel_y * cam_fy;
            const float right_dot = t.rel_x * cam_rx + t.rel_y * cam_ry;
            out.melee_threat_angle = std::atan2(right_dot, fwd_dot);
        }
        if (is_corpse) {
            if (corpse_deferred < quota_corpses) {
                corpse_defer_scratch[corpse_deferred++] = t;
            }
        } else if (t.kind != kind_civilian) {
            if (threat_written < quota_threats && written < max_targets) {
                out.targets[written++] = t;
                ++threat_written;
            }
        } else {
            if (npc_threats_only) {
                if ((t.flags & flag_on_screen) == 0) continue;
                t.extra_flags |= extra_active_only;
            }
            if (civ_deferred < max_targets) {
                civ_defer_scratch[civ_deferred++] = t;
            }
        }
    }

    // 2. 独立被动载具配额
    std::uint32_t veh_written = 0;
    for (std::uint32_t i = 0; i < veh_count && veh_written < quota_vehicles && written < max_targets; ++i) {
        Target t{};
        if (!build_vehicle_target(base, veh_scratch[i], here, player_ref_val, false, now_ms, t)) {
            continue;
        }
        const bool is_threat_v = (t.extra_flags & extra_veh_threat) != 0;
        if (veh_threats_only && !is_threat_v) {
            if (!want_veh_scan || (t.flags & flag_on_screen) == 0) continue;
            t.extra_flags |= extra_active_only;
        }
        out.targets[written++] = t;
        ++veh_written;
    }

    // 2.5 射线直接命中的可见 3D 模型实体（及已启 ESP 范围的穿透射线命中实体）强制优先保底写入
    if (want_target_scan && vis_hit.hit && vis_hit.entity != 0 && out.ray_visible_handle != 0 &&
        !target_already_written(out, written, out.ray_visible_handle) && written < max_targets) {
        if (vis_hit.entity_kind == 4u) {
            if (want_city_hack) {
                std::uintptr_t mptr = 0;
                std::uint64_t mhash = 0;
                std::uint8_t fk = 0, fs = 0;
                Position at{};
                if (read_game_value(vis_hit.entity + 0x20, mptr) && mptr &&
                    read_game_value(mptr + 0x60, mhash) && mhash &&
                    v5_city::lookup(mhash, fk, fs) &&
                    v5_city::passes_filter(fk, city_filter) &&
                    police_v24::read_position(vis_hit.entity, at)) {
                    Target t{};
                    if (build_city_target(base, vis_hit.entity, vis_hit.handle, mhash, fk, fs, at, here, t)) {
                        out.targets[written++] = t;
                    }
                }
            }
        } else {
            const bool is_veh = (vis_hit.entity_kind == vehicle_kind);
            if (!is_veh || want_veh_scan) {
                RawCandidate rc{};
                if (make_candidate_from_entity(vis_hit.entity, vis_hit.handle, is_veh, here, rc)) {
                    Target t{};
                    bool ok = false;
                    if (is_veh) {
                        ok = build_vehicle_target(base, rc, here, player_ref_val, true, now_ms, t);
                    } else {
                        bool is_corpse = false;
                        ok = build_ped_target(
                            base, rc, here, player_ref_val, me.player, player_veh,
                            wanted, cached_jurisdiction_hash, false, want_corpses, false,
                            true, want_bones, want_melee_parry, bone_budget, now_ms, t, is_corpse);
                    }
                    if (ok) {
                        out.targets[written++] = t;
                    }
                }
            }
        }
    }
    if (want_target_scan && esp_hit.hit && esp_hit.entity != 0 && out.ray_esp_handle != 0 &&
        !target_already_written(out, written, out.ray_esp_handle) && written < max_targets) {
        const bool is_veh = (esp_hit.entity_kind == vehicle_kind);
        const bool esp_kind_on = is_veh ? (want_veh_passive && want_veh_scan) : want_npc_passive;
        if (esp_kind_on) {
            RawCandidate rc{};
            if (make_candidate_from_entity(esp_hit.entity, esp_hit.handle, is_veh, here, rc) &&
                rc.dist_sq <= max_dist_sq) {
                Target t{};
                bool ok = false;
                if (is_veh) {
                    ok = build_vehicle_target(base, rc, here, player_ref_val, false, now_ms, t);
                } else {
                    bool is_corpse = false;
                    ok = build_ped_target(
                        base, rc, here, player_ref_val, me.player, player_veh,
                        wanted, cached_jurisdiction_hash, false, want_corpses, false,
                        false, want_bones, want_melee_parry, bone_budget, now_ms, t, is_corpse);
                }
                if (ok) {
                    out.targets[written++] = t;
                }
            }
        }
    }

    // 3A. 义眼扫描 / 近战 360° 威胁捕获 · 近中距主动 NPC
    if (want_active_peds && active_ped_count > 0) {
        std::uint32_t proj_n = 0;
        for (std::uint32_t i = 0; i < active_ped_count && proj_n < max_active_near_peds; ++i) {
            if (target_already_written(out, written, active_ped_scratch[i].handle)) continue;
            Target t{};
            bool is_corpse = false;
            if (build_ped_target(
                    base, active_ped_scratch[i], here, player_ref_val, me.player, player_veh,
                    wanted, cached_jurisdiction_hash, false, want_corpses, false,
                    true, want_bones, want_melee_parry, bone_budget, now_ms, t, is_corpse)) {
                if ((t.bone_flags & bone_melee_player) != 0 && t.dist < out.melee_threat_dist) {
                    out.melee_threat_active = 1u;
                    out.melee_threat_dist = t.dist;
                    out.melee_threat_handle = t.handle;
                    const float cam_rx = cam_fy;
                    const float cam_ry = -cam_fx;
                    const float fwd_dot = t.rel_x * cam_fx + t.rel_y * cam_fy;
                    const float right_dot = t.rel_x * cam_rx + t.rel_y * cam_ry;
                    out.melee_threat_angle = std::atan2(right_dot, fwd_dot);
                }
                if ((t.flags & flag_on_screen) != 0 && (want_target_scan || want_bones)) {
                    active_proj_scratch[proj_n++] = t;
                }
            }
        }
        std::sort(active_proj_scratch, active_proj_scratch + proj_n, [](const Target& a, const Target& b) {
            return screen_center_dist_sq(a) < screen_center_dist_sq(b);
        });
        const std::uint32_t take = std::min(proj_n, quota_active_near_peds);
        for (std::uint32_t i = 0; i < take && written < max_targets; ++i) {
            out.targets[written++] = active_proj_scratch[i];
        }
    }

    // 3B. 目标扫描分析 · 近中距主动载具
    if (want_veh_scan && active_veh_count > 0) {
        std::uint32_t proj_n = 0;
        for (std::uint32_t i = 0; i < active_veh_count && proj_n < max_active_near_vehs; ++i) {
            if (target_already_written(out, written, active_veh_scratch[i].handle)) continue;
            Target t{};
            if (build_vehicle_target(base, active_veh_scratch[i], here, player_ref_val, true, now_ms, t)) {
                active_proj_scratch[proj_n++] = t;
            }
        }
        std::sort(active_proj_scratch, active_proj_scratch + proj_n, [](const Target& a, const Target& b) {
            return screen_center_dist_sq(a) < screen_center_dist_sq(b);
        });
        const std::uint32_t take = std::min(proj_n, quota_active_near_vehs);
        for (std::uint32_t i = 0; i < take && written < max_targets; ++i) {
            out.targets[written++] = active_proj_scratch[i];
        }
    }

    // 3C. 赛博接入仓 · 城市设施扫描（CCTV / ATM / 警报面板，65m 内 200ms 缓存刷新）
    if (want_city_hack) {
        if (last_city_scan_ms == 0 || last_city_filter != city_filter || (now_ms - last_city_scan_ms) >= 200) {
            last_city_scan_ms = now_ms;
            last_city_filter = city_filter;
            refresh_city_facility_cache(base, here, city_filter);
        }
        std::uint32_t proj_n = 0;
        for (std::uint32_t i = 0; i < city_cache_count && proj_n < max_active_near_peds; ++i) {
            const auto& c = city_cache[i];
            if (!c.valid || target_already_written(out, written, c.handle)) continue;
            Target t{};
            if (build_city_target(base, c.entity, c.handle, c.model_hash, c.kind, c.sub, c.pos, here, t)) {
                active_proj_scratch[proj_n++] = t;
            }
        }
        if (proj_n > 1) {
            std::sort(active_proj_scratch, active_proj_scratch + proj_n, [](const Target& a, const Target& b) {
                return screen_center_dist_sq(a) < screen_center_dist_sq(b);
            });
        }
        const std::uint32_t take = std::min(proj_n, quota_city_targets);
        for (std::uint32_t i = 0; i < take && written < max_targets; ++i) {
            out.targets[written++] = active_proj_scratch[i];
        }
    }

    // 4. 义眼扫描 / 智能自瞄 · 远距光学捕捉目标（直达引擎流式加载上限）
    if ((want_target_scan || want_bones) && ray_count > 0) {
        std::sort(ray_scratch, ray_scratch + ray_count, [](const RawCandidate& a, const RawCandidate& b) {
            return a.aim_dot > b.aim_dot;
        });
        std::uint32_t ray_written = 0;
        for (std::uint32_t i = 0; i < ray_count && ray_written < quota_active_ray && written < max_targets; ++i) {
            const auto& rc = ray_scratch[i];
            if (target_already_written(out, written, rc.handle)) continue;
            Target t{};
            bool ok = false;
            if (rc.is_vehicle) {
                ok = build_vehicle_target(base, rc, here, player_ref_val, true, now_ms, t);
            } else {
                bool is_corpse = false;
                ok = build_ped_target(
                    base, rc, here, player_ref_val, me.player, player_veh,
                    wanted, cached_jurisdiction_hash, false, want_corpses, false,
                    true, want_bones, want_melee_parry, bone_budget, now_ms, t, is_corpse);
            }
            if (ok) {
                out.targets[written++] = t;
                ++ray_written;
            }
        }
    }

    // 5. 倒地/尸体独立槽位
    for (std::uint32_t i = 0; i < corpse_deferred && written < max_targets; ++i) {
        if (target_already_written(out, written, corpse_defer_scratch[i].handle)) continue;
        out.targets[written++] = corpse_defer_scratch[i];
    }

    // 6. 平民使用剩余可用槽位
    if (npc_threats_only && civ_deferred > 1) {
        std::sort(civ_defer_scratch, civ_defer_scratch + civ_deferred, [](const Target& a, const Target& b) {
            return screen_center_dist_sq(a) < screen_center_dist_sq(b);
        });
    }
    for (std::uint32_t i = 0; i < civ_deferred && written < max_targets; ++i) {
        if (target_already_written(out, written, civ_defer_scratch[i].handle)) continue;
        out.targets[written++] = civ_defer_scratch[i];
    }

    out.count = written;
    if (cur_frame != 0) last_game_frame = cur_frame;
    return scan_ok;
}

}  // namespace esp_v1

extern "C" int mandy_esp_v1_scan(
    std::uintptr_t base,
    float max_range,
    std::uint32_t flags,
    esp_v1::Snapshot* out) noexcept {
    using namespace esp_v1;
    if (!out) return scan_fault;
    *out = {};
    if (!ensure_bound(base) || script.disabled || !ammo_lock_usable()) return scan_fault;

    ULONG_PTR low = 0, high = 0;
    GetCurrentThreadStackLimits(&low, &high);
    const auto stack = reinterpret_cast<std::uintptr_t>(&low);
    if (stack < low || stack >= high || stack - low < 24576) return scan_skip;

    __try {
        if (!game_foreground() || !gameplay_unpaused(base)) return scan_paused;
        const auto owner = ammo_thread_id_at(__readgsqword(0x58), bind_state.tls_displacement);
        if (owner != GetCurrentThreadId()) return scan_skip;
        if (script.base == base && script.ammo_tls_displacement != bind_state.tls_displacement) {
            return scan_skip;
        }
        const auto prev_tls = script.ammo_tls_displacement;
        if (script.base != base) script.ammo_tls_displacement = bind_state.tls_displacement;
        const int result = with_ammo_lock(base, [&] {
            return scan_locked(base, max_range, flags, *out);
        });
        if (script.base != base) script.ammo_tls_displacement = prev_tls;
        return result;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        bind_state.faulted = true;
        fault_count.fetch_add(1, std::memory_order_relaxed);
        *out = {};
        return scan_fault;
    }
}

extern "C" int mandy_esp_v1_test() noexcept {
    using namespace esp_v1;
    constexpr float kHalfPi = 1.5707963267948966f;
    constexpr float kPi = 3.1415926535897932f;
    if (std::abs(camera_rot_z_rad_to_compass_deg(0.0f) - 0.0f) > 0.02f) return __LINE__;
    if (std::abs(camera_rot_z_rad_to_compass_deg(-kHalfPi) - 90.0f) > 0.02f) return __LINE__;
    if (std::abs(camera_rot_z_rad_to_compass_deg(kHalfPi) - 270.0f) > 0.02f) return __LINE__;
    if (std::abs(camera_rot_z_rad_to_compass_deg(kPi) - 180.0f) > 0.02f) return __LINE__;
    float fx = 0.0f, fy = 0.0f, fz = 0.0f;
    camera_forward_from_rad(0.0f, -kHalfPi, fx, fy, fz);
    if (std::abs(fx - 1.0f) > 0.01f || std::abs(fy) > 0.01f || std::abs(fz) > 0.01f) return __LINE__;
    if (forward_to_heading_deg(0.0f, 1.0f) != 0) return __LINE__;
    if (forward_to_heading_deg(1.0f, 0.0f) != 90) return __LINE__;
    if (forward_to_heading_deg(0.0f, -1.0f) != 180) return __LINE__;
    if (forward_to_heading_deg(-1.0f, 0.0f) != 270) return __LINE__;
    if (clamp_hp_percent(200, 200) != 100 || clamp_hp_percent(100, 200) != 50 ||
        clamp_hp_percent(0, 200) != 0 || clamp_hp_percent(50, 0) != 255) return __LINE__;
    // 交战前即可识别帮派（紫）、执法（蓝）、安保（琥珀）与敌对（红）
    if (classify_ped_v34(true, true, false, false, false, false, false, false, 0, 3, 0) != kind_hostile) return __LINE__;
    if (classify_ped_v34(false, false, false, false, false, false, false, false, kind_gang, 3, 0) != kind_gang) return __LINE__;
    if (classify_ped_v34(false, false, false, false, false, false, false, false, 0, 4, 0) != kind_gang) return __LINE__;
    if (classify_ped_v34(false, false, false, false, false, false, false, false, kind_law, 3, 0) != kind_law) return __LINE__;
    if (classify_ped_v34(false, false, false, true, true, true, false, false, 0, 3, 2) != kind_hostile) return __LINE__;
    if (classify_ped_v34(false, false, false, false, false, false, true, false, 0, 3, 0) != kind_guard) return __LINE__;
    if (classify_ped_v34(false, false, false, false, false, false, false, false, kind_guard, 3, 0) != kind_guard) return __LINE__;
    if (classify_ped_v34(false, false, false, false, false, false, false, false, 0, 3, 0) != kind_civilian) return __LINE__;
    if (compute_alert_pct(kind_gang, false, false, false, false, 15.0f, 0.8f) != 72) return __LINE__;
    if (compute_alert_pct(kind_hostile, true, true, true, false, 15.0f, 0.9f) != 100) return __LINE__;
    if (compute_alert_pct(kind_corpse, false, false, false, false, 5.0f, 1.0f) != 0) return __LINE__;
    return 0;
}
