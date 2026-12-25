// CyberMenu v5.0 Phase 1：AR 3D 路面导航箭头 + x3GPS 智能逆行寻路 + 声呐战利品扫描 + Patchbay 城市设施黑客（含实时 CCTV 监控镜头劫持）。
// 参考 MIT 授权的 garuspl/gta6-gps-hud、Alexr03/x3GPS、abyssalcurse/Patchbay 及 GPL-3.0 授权的 viper-mods/mod-collectibles-highlighter。
// 零世界实体污染、零存档写入，所有 1.0.2.1 (6AF783D4) 入口均经 FNV-1a 校验。
#pragma once

#include "v5_city_hashes.hpp"

extern "C" std::int32_t cyber_cam_create_entry(
    std::uintptr_t director,
    std::uint32_t metadata_hash,
    std::uintptr_t body_addr) noexcept;

namespace v5_gps_loot {

// ============================================================================
// 1. 经 6AF783D4 核验的入口与常量
// ============================================================================

constexpr GameEntry fn_path_has_route{0x03C0D490, 0x747D00C44591BF51ull};
constexpr GameEntry fn_path_is_pending{0x03C0EE30, 0x0125EBBDC6A89D99ull};
constexpr GameEntry fn_path_get_length{0x03C0C4B0, 0xB27F9E4A258CD8E6ull};
constexpr GameEntry fn_path_get_count{0x03C0C0F0, 0xC7F2B74AACFFE6CDull};
constexpr GameEntry fn_path_get_point{0x03C0C090, 0x20EE746E6CC13489ull};

constexpr std::uintptr_t rva_x3gps_start_route = 0x02A780B0;
constexpr std::size_t kX3GpsStolen = 8;
constexpr std::uint64_t hash_x3gps_start_route = 0x08A8AA05626137BBull;

constexpr GameEntry fn_pickup_component{0x00ADFB80, 0xF626959CA6EDC926ull};
constexpr GameEntry fn_itemdef_find{0x00B1ED80, 0xFDF213D02115E4A9ull};
constexpr std::uintptr_t rva_itemdef_registry = 0x0ABB75A0;

constexpr std::uintptr_t rva_cam_script_director = 0x04EE7630;
constexpr std::uint64_t hash_cam_script_director = 0xC59937D17D19000Aull;
constexpr GameEntry fn_cam_script_create{0x05A734C0, 0x8F0D39D63CBABF2Dull};
constexpr GameEntry fn_cam_script_destroy{0x057F3240, 0x6F86BFF1BC19E5D3ull};
constexpr GameEntry fn_cam_start_render{0x05B7EDC0, 0x8E8CF99E63644F06ull};
constexpr GameEntry fn_cam_stop_render{0x018EDFA0, 0xCB18B89637C0CD83ull};
constexpr GameEntry fn_does_cam_exist{0x03CD0250, 0x1D562D8626414D39ull};
constexpr GameEntry fn_set_cam_active{0x03CD64A0, 0xE3E64B2850DC65A8ull};
constexpr GameEntry fn_set_cam_coord{0x03CD6540, 0x7CBC30EFE030539Bull};
constexpr GameEntry fn_set_cam_rot{0x03CD67E0, 0x4F8FDEC9B49D2D24ull};
constexpr GameEntry fn_set_cam_fov{0x03CD6640, 0x5D512416C8AF3DFAull};

constexpr std::uint32_t kCamDefaultScripted = 0x019286A9u;
constexpr std::uint32_t kItemTypeWeapon = 0xE68A4A98u;
constexpr std::uint32_t kItemTypeAmmo = 0x125B4637u;
constexpr std::uint32_t kItemTypeConsumable = 0x7C503D13u;

// 收集品/战利品类别（与 Rust & D2D 严格 1:1 对齐）
constexpr std::uint8_t kLootWeapon = 0;
constexpr std::uint8_t kLootCollectible = 1;
constexpr std::uint8_t kLootConsumable = 2;
constexpr std::uint8_t kLootReading = 3;
constexpr std::uint8_t kLootValuable = 4;
constexpr std::uint8_t kLootOther = 5;

// 城市黑客指令枚举（与 Rust esp_v1.rs / v5_features.rs 对齐）
constexpr std::uint32_t kCmdCctvHijack = 30u;
constexpr std::uint32_t kCmdCctvJam = 31u;
constexpr std::uint32_t kCmdCctvWideJam = 32u;
constexpr std::uint32_t kCmdAtmPayout = 33u;
constexpr std::uint32_t kCmdAtmOverload = 34u;
constexpr std::uint32_t kCmdAlarmDisarm = 35u;
constexpr std::uint32_t kCmdAlarmDecoy = 36u;
constexpr std::uint32_t kCmdPedSiphon = 37u;

// 共享 C ABI 快照结构（Rust <-> C++ 静态断言保护）
constexpr std::uint32_t kMaxArChevrons = 12;
constexpr std::uint32_t kMaxLootBeacons = 24;

struct ArChevron {
    float left_x, left_y;
    float tip_x, tip_y;
    float right_x, right_y;
    float tail_x, tail_y;
    float dist;
    float alpha;
};

struct LootBeacon {
    float sx, sy;
    float dist;
    std::uint8_t category;
    std::uint8_t on_screen;
    std::uint8_t pad[2];
    std::uint32_t handle;
    char name[40];
};

struct V5HudSnapshot {
    // AR 3D 路面导航箭头
    std::uint8_t ar_active;
    std::uint8_t ar_is_mission;     // 0=玩家标点青蓝, 1=任务路线品红
    std::uint8_t ar_chevron_count;
    std::uint8_t ar_turn_dir;       // 0=无, 1=左转, 2=右转, 3=掉头
    float ar_turn_sx, ar_turn_sy;
    float ar_turn_dist;
    float ar_route_remaining_m;
    ArChevron chevrons[kMaxArChevrons];
    // 声呐脉冲收集品/战利品 3D 信标
    std::uint32_t loot_count;
    std::uint32_t loot_total_nearby;
    LootBeacon loot[kMaxLootBeacons];
    // Patchbay 实时 CCTV 劫持与广域干扰状态
    std::uint8_t cctv_active;
    std::uint8_t jam_active;
    std::uint8_t x3gps_active;
    std::uint8_t pad_c;
    float cctv_fov;
    float cctv_yaw_deg;
    float cctv_pitch_deg;
    float jam_remaining_sec;
    char cctv_tag[32];
};

static_assert(sizeof(ArChevron) == 40);
static_assert(sizeof(LootBeacon) == 60);
static_assert(offsetof(V5HudSnapshot, chevrons) == 20);
static_assert(offsetof(V5HudSnapshot, loot_count) == 20 + kMaxArChevrons * 40);
static_assert(offsetof(V5HudSnapshot, cctv_active) == 20 + kMaxArChevrons * 40 + 8 + kMaxLootBeacons * 60);
static_assert(sizeof(V5HudSnapshot) == 20 + kMaxArChevrons * 40 + 8 + kMaxLootBeacons * 60 + 52);

// ============================================================================
// 2. 纯逻辑计算（AR 几何、急弯判定、战利品分类与筛选）
// ============================================================================

constexpr float kPiF = 3.1415926535897932f;

inline bool contains_icase(const char* hay, const char* needle) noexcept {
    if (!hay || !needle || !needle[0]) return false;
    const auto to_lo = [](unsigned char c) -> unsigned char {
        return (c >= 'A' && c <= 'Z') ? static_cast<unsigned char>(c + 32) : c;
    };
    for (const char* p = hay; *p; ++p) {
        const char* a = p;
        const char* b = needle;
        while (*a && *b && to_lo(static_cast<unsigned char>(*a)) == to_lo(static_cast<unsigned char>(*b))) {
            ++a;
            ++b;
        }
        if (*b == '\0') return true;
    }
    return false;
}

inline std::uint8_t classify_loot_item(
    std::uint32_t item_hash,
    std::uint32_t item_type,
    bool is_weapon,
    const char* name) noexcept {
    if (is_weapon || item_type == kItemTypeWeapon || item_type == kItemTypeAmmo) return kLootWeapon;
    if (item_hash == cash_item || item_hash == cash_currency) return kLootValuable;
    static constexpr const char* kWeapWords[]{
        "ammo", "round", "shell", "cartridge", "grenade", "molotov", "explosive",
        "suppressor", "silencer", "scope", "muzzle", "rifle", "pistol", "shotgun", "smg", "gun", "weapon",
        "弹药", "子弹", "手枪", "步枪", "霰弹", "冲锋枪", "狙击", "榴弹", "燃烧瓶",
    };
    for (auto* w : kWeapWords) if (contains_icase(name, w)) return kLootWeapon;

    static constexpr const char* kValWords[]{
        "cash", "money", "dollar", "wallet", "jewel", "gold", "diamond", "necklace", "watch", "ring", "gem", "bond",
        "现金", "美金", "珠宝", "钻石", "黄金", "项链", "手表", "戒指", "宝石", "钱包",
    };
    for (auto* w : kValWords) if (contains_icase(name, w)) return kLootValuable;

    static constexpr const char* kColWords[]{
        "collect", "card", "figure", "figurine", "token", "relic", "artifact", "trophy", "souvenir", "postcard",
        "idol", "statue", "badge", "coin", "antique", "rare", "vinyl", "record", "usb", "chip", "keycard",
        "收集", "手办", "徽章", "古董", "纪念", "雕像", "唱片", "门禁卡", "芯片",
    };
    for (auto* w : kColWords) if (contains_icase(name, w)) return kLootCollectible;

    static constexpr const char* kReadWords[]{
        "magazine", "book", "comic", "newspaper", "journal", "novel", "manual", "pamphlet", "letter", "note",
        "杂志", "书", "漫画", "报纸", "笔记", "手册", "信件",
    };
    for (auto* w : kReadWords) if (contains_icase(name, w)) return kLootReading;

    if (item_type == kItemTypeConsumable) return kLootConsumable;
    static constexpr const char* kConsWords[]{
        "armor", "armour", "health", "medkit", "bandage", "pill", "beer", "soda", "drink", "coffee", "food",
        "water", "snack", "energy", "burger", "whiskey", "wine", "cola",
        "防弹衣", "护甲", "医疗", "急救", "绷带", "药", "饮料", "啤酒", "咖啡", "食物", "汉堡",
    };
    for (auto* w : kConsWords) if (contains_icase(name, w)) return kLootConsumable;

    return kLootOther;
}

constexpr bool loot_passes_filter(std::uint8_t cat, std::uint32_t filter_mode) noexcept {
    // 0=全部战利品, 1=仅收集品与珠宝, 2=仅武器与弹药, 3=关闭
    if (filter_mode == 3u) return false;
    if (filter_mode == 1u) return cat == kLootCollectible || cat == kLootValuable || cat == kLootReading;
    if (filter_mode == 2u) return cat == kLootWeapon;
    return cat <= kLootValuable; // 全部模式排除普通杂物 kLootOther
}

// 路线采样辅助（固定上限 256 点，零堆分配）
struct RouteBuffer {
    Position pts[256];
    float cum[256];
    std::uint32_t count;
    float total_len;
};

inline Position route_point_at(const RouteBuffer& r, float s) noexcept {
    if (r.count == 0) return {};
    if (r.count == 1 || s <= 0.0f) return r.pts[0];
    if (s >= r.total_len) return r.pts[r.count - 1];
    std::uint32_t lo = 0, hi = r.count - 1;
    while (hi - lo > 1) {
        const auto mid = (lo + hi) / 2;
        if (r.cum[mid] <= s) lo = mid; else hi = mid;
    }
    const float seg = r.cum[hi] - r.cum[lo];
    const float t = seg > 1e-4f ? (s - r.cum[lo]) / seg : 0.0f;
    return {
        r.pts[lo].x + (r.pts[hi].x - r.pts[lo].x) * t,
        r.pts[lo].y + (r.pts[hi].y - r.pts[lo].y) * t,
        r.pts[lo].z + (r.pts[hi].z - r.pts[lo].z) * t,
    };
}

inline void route_heading_at(const RouteBuffer& r, float s, float& hx, float& hy) noexcept {
    const auto a = route_point_at(r, s - 1.5f);
    const auto b = route_point_at(r, s + 1.5f);
    const float dx = b.x - a.x, dy = b.y - a.y;
    const float len = std::hypot(dx, dy);
    if (len > 1e-3f) { hx = dx / len; hy = dy / len; }
    else { hx = 0.0f; hy = 1.0f; }
}

inline float signed_turn_rad(float ax, float ay, float bx, float by) noexcept {
    const float cross_z = ax * by - ay * bx;
    const float dot_v = esp_v1::clamp_f(ax * bx + ay * by, -1.0f, 1.0f);
    return std::atan2(cross_z, dot_v); // >0 左转, <0 右转
}

inline void project_on_route(const RouteBuffer& r, Position p, float& out_s, float& out_off) noexcept {
    out_s = 0.0f;
    out_off = 1e9f;
    if (r.count < 2) return;
    float best_score = 1e9f;
    for (std::uint32_t i = 0; i + 1 < r.count; ++i) {
        const float ax = r.pts[i].x, ay = r.pts[i].y;
        const float abx = r.pts[i + 1].x - ax, aby = r.pts[i + 1].y - ay;
        const float seg = std::hypot(abx, aby);
        const float t = seg > 1e-3f
            ? esp_v1::clamp_f(((p.x - ax) * abx + (p.y - ay) * aby) / (seg * seg), 0.0f, 1.0f)
            : 0.0f;
        const float qx = ax + abx * t, qy = ay + aby * t;
        const float qz = r.pts[i].z + (r.pts[i + 1].z - r.pts[i].z) * t;
        const float d2d = std::hypot(p.x - qx, p.y - qy);
        const float score = d2d + std::max(0.0f, std::fabs(p.z - qz) - 4.0f);
        if (score < best_score) {
            best_score = score;
            out_off = d2d;
            out_s = r.cum[i] + seg * t;
        }
    }
}

// 检测前方第一个急弯 (>= 55°) 或掉头 (>= 135°)
inline std::uint8_t detect_next_sharp_turn(
    const RouteBuffer& r, float cur_s, float max_ahead,
    Position& out_turn_pos, float& out_turn_dist) noexcept {
    if (r.count < 3) return 0u;
    const float s_start = cur_s + 10.0f;
    const float s_end = std::min(r.total_len - 10.0f, cur_s + max_ahead);
    for (float s = s_start; s < s_end; s += 5.0f) {
        float bx = 0, by = 1, ax = 0, ay = 1;
        route_heading_at(r, s - 12.0f, bx, by);
        route_heading_at(r, s + 12.0f, ax, ay);
        const float ang_rad = signed_turn_rad(bx, by, ax, ay);
        const float deg = std::fabs(ang_rad) * (180.0f / kPiF);
        if (deg >= 55.0f) {
            out_turn_pos = route_point_at(r, s);
            out_turn_dist = s - cur_s;
            if (deg >= 135.0f) return 3u;
            return ang_rad > 0.0f ? 1u : 2u;
        }
    }
    return 0u;
}

// ============================================================================
// 3. x3GPS 智能逆行寻路 Detour（可逆安装、零常驻污染）
// ============================================================================

using StartRouteFn = void (*)(void*, std::uint8_t*);
std::atomic<bool> g_x3gps_enabled{false};
std::atomic<bool> g_x3gps_driving{true};
StartRouteFn g_x3gps_orig = nullptr;
std::uint8_t* g_x3gps_trampoline = nullptr;
std::uint8_t g_x3gps_stock[kX3GpsStolen]{};
std::uint8_t g_x3gps_patched[kX3GpsStolen]{};
bool g_x3gps_installed = false;
SRWLOCK g_x3gps_lock = SRWLOCK_INIT;
std::int32_t g_x3gps_rules_blip = 0;
std::uint32_t g_x3gps_game_rules = 0;

constexpr std::size_t kReqSlot = 0x00;
constexpr std::size_t kReqRules = 0x18;
constexpr std::size_t kReqDest = 0x48;
constexpr std::uint32_t kRuleOneWay = 1u << 1;

void hooked_start_route(void* manager, std::uint8_t* request) noexcept {
    if (request && request[kReqSlot] == 0u) {
        std::uint8_t* dest = nullptr;
        std::memcpy(&dest, request + kReqDest, 8);
        if (dest && dest[8] == 4u) {
            std::int32_t blip = 0;
            std::memcpy(&blip, dest + 0x10, 4);
            AcquireSRWLockExclusive(&g_x3gps_lock);
            if (blip != g_x3gps_rules_blip) {
                g_x3gps_rules_blip = blip;
                std::memcpy(&g_x3gps_game_rules, request + kReqRules, 4);
            } else {
                std::memcpy(request + kReqRules, &g_x3gps_game_rules, 4);
            }
            ReleaseSRWLockExclusive(&g_x3gps_lock);
        }
        if (g_x3gps_enabled.load(std::memory_order_relaxed) &&
            g_x3gps_driving.load(std::memory_order_relaxed)) {
            std::uint32_t rules = 0;
            std::memcpy(&rules, request + kReqRules, 4);
            rules &= ~kRuleOneWay; // 允许单行道智能逆行抄近道
            std::memcpy(request + kReqRules, &rules, 4);
        }
    }
    if (g_x3gps_orig) g_x3gps_orig(manager, request);
}

inline bool ensure_x3gps_hook(std::uintptr_t base, bool want_on) noexcept {
    g_x3gps_enabled.store(want_on, std::memory_order_release);
    if (!want_on) {
        if (g_x3gps_installed) {
            auto* at = reinterpret_cast<std::uint8_t*>(base + rva_x3gps_start_route);
            std::uint8_t cur[kX3GpsStolen]{};
            SIZE_T got = 0;
            if (ReadProcessMemory(GetCurrentProcess(), at, cur, kX3GpsStolen, &got) && got == kX3GpsStolen &&
                std::memcmp(cur, g_x3gps_patched, kX3GpsStolen) == 0) {
                v5_world::write_code_bytes(at, g_x3gps_stock, kX3GpsStolen);
            }
            g_x3gps_installed = false;
        }
        return false;
    }
    if (g_x3gps_installed) return true;
    auto* at = reinterpret_cast<std::uint8_t*>(base + rva_x3gps_start_route);
    if (!matches(base, rva_x3gps_start_route, kX3GpsStolen, hash_x3gps_start_route)) return false;
    std::memcpy(g_x3gps_stock, at, kX3GpsStolen);
    if (!g_x3gps_trampoline) {
        g_x3gps_trampoline = v5_world::alloc_near_exec(base + rva_x3gps_start_route, 64);
        if (!g_x3gps_trampoline) return false;
    }
    std::uint8_t* p = g_x3gps_trampoline;
    auto emit_far = [&](std::uint64_t dst) {
        const std::uint8_t op[6]{0xFF, 0x25, 0, 0, 0, 0};
        std::memcpy(p, op, 6);
        std::memcpy(p + 6, &dst, 8);
        p += 14;
    };
    emit_far(reinterpret_cast<std::uint64_t>(&hooked_start_route));
    std::uint8_t* orig_entry = p;
    std::memcpy(p, g_x3gps_stock, kX3GpsStolen);
    p += kX3GpsStolen;
    emit_far(base + rva_x3gps_start_route + kX3GpsStolen);
    FlushInstructionCache(GetCurrentProcess(), g_x3gps_trampoline, 64);
    g_x3gps_orig = reinterpret_cast<StartRouteFn>(orig_entry);

    std::memset(g_x3gps_patched, 0x90, kX3GpsStolen);
    g_x3gps_patched[0] = 0xE9;
    const auto rel = static_cast<std::int32_t>(
        reinterpret_cast<std::intptr_t>(g_x3gps_trampoline) - (reinterpret_cast<std::intptr_t>(at) + 5));
    std::memcpy(g_x3gps_patched + 1, &rel, 4);
    if (!v5_world::write_code_bytes(at, g_x3gps_patched, kX3GpsStolen)) return false;
    g_x3gps_installed = true;
    return true;
}

// ============================================================================
// 4. 运行时状态（战利品缓存 + Patchbay 监控镜头 + 钱包原子加款）
// ============================================================================

struct LootCacheEntry {
    std::uint32_t handle;
    Position pos;
    std::uint8_t category;
    std::uint8_t valid;
    char name[40];
};

struct CityPendingCmd {
    std::uint32_t seq;
    std::uint32_t cmd;
    std::uint32_t handle;
    std::uint32_t arg;
};

struct CityReceipt {
    std::uint32_t seq;
    std::uint32_t cmd;
    std::int32_t status;   // 1=ok, -1=no_target, -2=cooldown/drained, -3=unsupported/fault
    std::int32_t value;    // 金额 ($) 或解锁门数
};

struct GpsLootState {
    std::uintptr_t base{};
    bool bound{};
    bool has_gps{};
    bool has_loot{};
    bool has_cam{};
    bool has_wallet{};

    // ECS 放置武器表指针（从 PICKUP_COMPONENT RIP 相对指令解析）
    bool ecs_checked{};
    std::uintptr_t ecs_count_g{};
    std::uintptr_t ecs_rows_g{};
    std::uintptr_t ecs_pools_g{};

    // 战利品扫描缓存
    ULONGLONG last_loot_scan_ms{};
    LootCacheEntry loot_cache[48]{};
    std::uint32_t loot_cache_n{};
    std::uint32_t loot_total_nearby{};

    // Patchbay 实时 CCTV 镜头状态
    bool cctv_active{};
    std::int32_t cctv_cam_handle{};
    Position cctv_pos{};
    float cctv_yaw{};
    float cctv_pitch{};
    float cctv_fov{60.0f};
    char cctv_tag[32]{};
    std::atomic<float> pending_dyaw{0.0f};
    std::atomic<float> pending_dpitch{0.0f};
    std::atomic<float> pending_dfov{0.0f};
    std::atomic<bool> pending_exit{false};

    // 城市广域干扰定时
    ULONGLONG jam_until_ms{};
    bool jam_absolved{};

    // ATM 30s 冷却 & 路人虹吸已抽干句柄表
    struct CooldownSlot { std::uint32_t handle; ULONGLONG until_ms; };
    CooldownSlot atm_cooldowns[32]{};
    std::uint32_t siphoned_peds[64]{};
    std::size_t siphoned_ped_head{};

    // 路线临时缓冲（避免占用脚本线程栈）
    RouteBuffer route_scratch{};

    // 同帧脚本线程去重
    std::uint32_t last_game_frame{};
    std::uint32_t last_tick_flags{};
    std::uint32_t last_loot_filter{0xFFFFFFFFu};
};

GpsLootState g_gl{};
SRWLOCK g_city_lock = SRWLOCK_INIT;
CityPendingCmd g_city_q[8]{};
std::size_t g_city_q_head = 0;
std::size_t g_city_q_count = 0;
std::uint32_t g_city_next_seq = 1;
CityReceipt g_city_last_rcpt{};

inline void ensure_gl_bound(std::uintptr_t base) noexcept {
    if (!base || (g_gl.bound && g_gl.base == base)) return;
    g_gl.base = base;
    g_gl.bound = true;
    if (!checked_build(base)) return;

    g_gl.has_gps = supported(base, {
        fn_path_has_route, fn_path_is_pending, fn_path_get_length, fn_path_get_count, fn_path_get_point});
    g_gl.has_loot = supported(base, {fn_pickup_component, fn_itemdef_find});
    g_gl.has_cam = matches(base, rva_cam_script_director, 8, hash_cam_script_director) &&
        supported(base, {
            fn_cam_script_create, fn_cam_script_destroy, fn_cam_start_render, fn_cam_stop_render,
            fn_does_cam_exist, fn_set_cam_active, fn_set_cam_coord, fn_set_cam_rot, fn_set_cam_fov});
    g_gl.has_wallet = (mandy_v32_capabilities(base) & 1u) != 0;
}

// 复用 gameplay_v32.cpp 已核验的原子钱包 CAS 写入通路（支持 $50~$5000 任意金额）
inline bool credit_wallet_cash_internal(std::uintptr_t base, std::int64_t delta) noexcept {
    if (!g_gl.has_wallet || delta < 50 || delta > 5000) return false;
    volatile int stage = 0;
    Wallet cur{};
    std::uintptr_t item = 0;
    if (scan_wallet(base, &cur, &item, stage) != ok) return false;
    if (cur.cash < 0 || cur.cash > cash_read_ceiling - delta) return false;
    auto definition = checked_function<Definition>(base, currency_definition)(cash_currency);
    if (!definition || !still_current(base, cur.owner)) return false;

    CashWrite write{base, cur, item, cur.cash + delta, false, false};
    WriteCallback cb{&write, {}, apply_cash, base + copy_payload, base + destroy_payload};
    checked_function<Visit>(base, visit_inventory)(cur.owner.inventory, definition, &cb);
    if (!write.written) return false;
    const auto total = checked_function<Balance>(base, total_getter)();
    const auto stash = checked_function<Balance>(base, stash_getter)();
    const auto accounts = checked_function<Balance>(base, accounts_getter)();
    if (still_current(base, cur.owner)) {
        checked_function<Hud>(base, hud_update)(total, write.amount_after, stash, accounts);
    }
    return true;
}

// 解析 PICKUP_COMPONENT 内部的对象 ECS 全局表（用于放置型武器识别）
inline bool ensure_object_ecs_tables(std::uintptr_t base) noexcept {
    if (g_gl.ecs_checked) return g_gl.ecs_count_g != 0;
    g_gl.ecs_checked = true;
    if (!g_gl.has_loot) return false;
    const auto fn = base + fn_pickup_component.rva;
    auto read_rip = [&](std::size_t off, std::uint8_t b0, std::uint8_t b1, std::uint8_t b2) -> std::uintptr_t {
        std::uint8_t op[7]{};
        SIZE_T got = 0;
        if (!ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<void*>(fn + off), op, 7, &got) || got != 7) {
            return 0;
        }
        if (op[0] != b0 || op[1] != b1 || op[2] != b2) return 0;
        std::int32_t d = 0;
        std::memcpy(&d, op + 3, 4);
        return (fn + off + 7) + static_cast<std::intptr_t>(d);
    };
    const auto c = read_rip(0x14, 0x0F, 0xAF, 0x0D);
    const auto r = read_rip(0x1B, 0x48, 0x8B, 0x05);
    const auto p = read_rip(0x34, 0x48, 0x8B, 0x0D);
    if (c && r && p) {
        g_gl.ecs_count_g = c;
        g_gl.ecs_rows_g = r;
        g_gl.ecs_pools_g = p;
        return true;
    }
    return false;
}

inline std::uint32_t read_object_placed_weapon(std::uintptr_t base, std::uint32_t entity_id) noexcept {
    if (!ensure_object_ecs_tables(base)) return 0;
    if ((entity_id & 0x3E0000u) != 0x80000u) return 0;
    std::uint32_t count = 0;
    std::uintptr_t rows = 0, pools = 0;
    if (!read_game_value(g_gl.ecs_count_g, count) || count == 0 || count > 512 ||
        !read_game_value(g_gl.ecs_rows_g, rows) || rows <= 0x10000ull ||
        !read_game_value(g_gl.ecs_pools_g, pools) || pools <= 0x10000ull) {
        return 0;
    }
    constexpr std::size_t kCompWeapon = 29;
    std::uint16_t slot = UINT16_MAX;
    const auto row_addr = rows + 2u * (std::size_t(count) * (entity_id & 0x1FFFFu) + kCompWeapon);
    if (!read_game_value(row_addr, slot) || slot == UINT16_MAX) return 0;
    std::uintptr_t cbase = 0, cstride = 0;
    if (!read_game_value(pools + 16u * kCompWeapon, cbase) || cbase <= 0x10000ull ||
        !read_game_value(pools + 16u * kCompWeapon + 8u, cstride) || cstride == 0) {
        return 0;
    }
    std::uintptr_t cweapon = 0;
    std::uint32_t whash = 0;
    if (!read_game_value(cbase + cstride * slot + 0x1F08, cweapon) || cweapon <= 0x10000ull ||
        !read_game_value(cweapon + 0x10, whash)) {
        return 0;
    }
    return whash;
}

inline void resolve_item_name(std::uintptr_t base, std::uint32_t item_hash, char (&out)[40]) noexcept {
    out[0] = '\0';
    if (!item_hash) return;
    if (esp_v1::bind_state.has_weapon_name && esp_v1::bind_state.has_text) {
        std::uint32_t label = item_hash;
        const auto resolve_lbl = checked_function<bool (*)(std::uint32_t, std::uint32_t*, std::uint8_t)>(
            base, esp_v1::itemdef_name_label.rva);
        resolve_lbl(item_hash, &label, 0u);
        esp_v1::fetch_game_text(base, label, out);
    }
    if (out[0] == '\0') {
        std::snprintf(out, sizeof(out), "ITEM %08X", item_hash);
    }
}

inline void refresh_loot_cache(std::uintptr_t base, Position here, std::uint32_t filter_mode) noexcept {
    g_gl.loot_cache_n = 0;
    g_gl.loot_total_nearby = 0;
    if (!g_gl.has_loot || filter_mode >= 3u) return;

    EntityPoolHeader header{};
    if (!esp_v1::read_pool_header(base, 4u, header)) return;

    const auto get_pickup = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_pickup_component.rva);
    const auto find_def = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_itemdef_find.rva);

    constexpr float kMaxDistSq = 110.0f * 110.0f;
    constexpr std::uint32_t batch = 64;
    std::uint32_t marks[batch]{};

    struct RawLoot {
        std::uint32_t handle;
        Position pos;
        float dist_sq;
        std::uint8_t cat;
        char name[40];
    };
    RawLoot best[48]{};
    std::uint32_t best_n = 0;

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
            const auto obj = header.entries + std::uintptr_t(idx) * header.stride;
            std::uint32_t handle = 0;
            Position pos{};
            if (!read_game_value(obj + 0x9C, handle) || ((handle >> 17) & 0x1Fu) != 4u ||
                (handle & 0x1FFFFu) != idx || !police_v24::read_position(obj, pos)) {
                continue;
            }
            const float dx = pos.x - here.x, dy = pos.y - here.y, dz = pos.z - here.z;
            const float d2 = dx * dx + dy * dy + dz * dz;
            if (d2 < 0.25f || d2 > kMaxDistSq) continue;

            const auto pcomp = get_pickup(handle);
            if (pcomp <= 0x10000ull) continue;

            // 先检查放置武器组件 (Comp 29)
            std::uint32_t item_hash = read_object_placed_weapon(base, handle);
            std::uint32_t item_type = 0;
            bool is_weapon = false;
            if (item_hash != 0) {
                const auto rec = find_def(item_hash);
                if (rec > 0x10000ull) {
                    read_game_value(rec + 0x10, item_type);
                    is_weapon = (item_type == kItemTypeWeapon);
                }
            }
            // 再扫描 pickup component 0x1B0 字节内 4B 对齐的物品定义哈希
            if (item_hash == 0) {
                std::uint32_t words[0x1B0 / 4]{};
                SIZE_T pgot = 0;
                if (ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<void*>(pcomp),
                                      words, sizeof(words), &pgot) && pgot >= 0x40) {
                    const std::size_t wcount = pgot / 4;
                    for (std::size_t wi = 0; wi < wcount; ++wi) {
                        const std::uint32_t v = words[wi];
                        if (v <= 0xFFFFu || v == UINT32_MAX) continue;
                        const auto rec = find_def(v);
                        if (rec <= 0x10000ull) continue;
                        std::uint32_t t = 0;
                        read_game_value(rec + 0x10, t);
                        const bool weap = (t == kItemTypeWeapon);
                        if (item_hash == 0 || weap) {
                            item_hash = v;
                            item_type = t;
                            is_weapon = weap;
                            if (weap) break;
                        }
                    }
                }
            }

            char name[40]{};
            if (item_hash != 0) {
                resolve_item_name(base, item_hash, name);
            } else {
                std::snprintf(name, sizeof(name), "PICKUP");
            }
            const auto cat = classify_loot_item(item_hash, item_type, is_weapon, name);
            if (!loot_passes_filter(cat, filter_mode)) continue;
            ++g_gl.loot_total_nearby;

            if (best_n < 48) {
                auto& dst = best[best_n++];
                dst.handle = handle;
                dst.pos = pos;
                dst.dist_sq = d2;
                dst.cat = cat;
                std::memcpy(dst.name, name, sizeof(dst.name));
            } else {
                std::uint32_t far_i = 0;
                for (std::uint32_t k = 1; k < 48; ++k) {
                    if (best[k].dist_sq > best[far_i].dist_sq) far_i = k;
                }
                if (d2 < best[far_i].dist_sq) {
                    best[far_i].handle = handle;
                    best[far_i].pos = pos;
                    best[far_i].dist_sq = d2;
                    best[far_i].cat = cat;
                    std::memcpy(best[far_i].name, name, sizeof(best[far_i].name));
                }
            }
        }
    }

    std::sort(best, best + best_n, [](const RawLoot& a, const RawLoot& b) {
        return a.dist_sq < b.dist_sq;
    });
    g_gl.loot_cache_n = best_n;
    for (std::uint32_t i = 0; i < best_n; ++i) {
        auto& e = g_gl.loot_cache[i];
        e.handle = best[i].handle;
        e.pos = best[i].pos;
        e.category = best[i].cat;
        e.valid = 1u;
        std::memcpy(e.name, best[i].name, sizeof(e.name));
    }
}

// 采样 GPS 路线并投影 3D 路面发光箭头（纯 240Hz HUD AR，零实体生成）
inline void sample_ar_gps(
    std::uintptr_t base,
    Position here,
    float speed_mps,
    V5HudSnapshot& out) noexcept {
    if (!g_gl.has_gps) return;

    int active_slot = -1;
    for (int slot : {1, 0}) { // 优先任务路线(slot 1 品红)，否则玩家标点(slot 0 青蓝)
        const auto has = guarded_ammo_vm<std::uint8_t>(base, fn_path_has_route, static_cast<Cell>(slot));
        const auto pend = guarded_ammo_vm<std::uint8_t>(base, fn_path_is_pending, static_cast<Cell>(slot));
        if (has != 0 && pend == 0) {
            active_slot = slot;
            break;
        }
    }
    if (active_slot < 0) return;

    const auto total_pts = guarded_ammo_vm<std::int32_t>(base, fn_path_get_count, static_cast<Cell>(active_slot));
    if (total_pts < 2) return;

    auto& rb = g_gl.route_scratch;
    rb.count = 0;
    rb.total_len = 0.0f;
    const int step = total_pts > 250 ? (total_pts / 250 + 1) : 1;
    for (int idx = 0; idx < total_pts && rb.count < 255; idx += step) {
        std::int32_t i_copy = idx;
        alignas(16) float pt4[4]{};
        const auto ok = guarded_ammo_vm<std::uint8_t>(
            base, fn_path_get_point, static_cast<Cell>(active_slot),
            reinterpret_cast<Cell>(&i_copy), reinterpret_cast<Cell>(pt4));
        if (!ok || !std::isfinite(pt4[0]) || !std::isfinite(pt4[1]) || !std::isfinite(pt4[2])) continue;
        const Position p{pt4[0], pt4[1], pt4[2]};
        if (rb.count > 0) {
            const float seg = std::hypot(p.x - rb.pts[rb.count - 1].x, p.y - rb.pts[rb.count - 1].y);
            if (seg < 0.25f) continue;
            rb.total_len += seg;
        }
        rb.pts[rb.count] = p;
        rb.cum[rb.count] = rb.total_len;
        ++rb.count;
    }
    if (rb.count < 2 || rb.total_len < 15.0f) return;

    float cur_s = 0.0f, off = 0.0f;
    project_on_route(rb, here, cur_s, off);
    if (off > 120.0f) return;
    const float remaining = rb.total_len - cur_s;
    if (remaining < 14.0f) return;

    out.ar_active = 1u;
    out.ar_is_mission = (active_slot == 1) ? 1u : 0u;
    out.ar_route_remaining_m = remaining;

    const float spd = esp_v1::clamp_f(speed_mps, 0.0f, 80.0f);
    const float spacing = esp_v1::clamp_f(std::max(12.0f, spd * 0.72f), 12.0f, 26.0f);
    const float min_d = esp_v1::clamp_f(9.0f + spd * 0.22f, 9.0f, 22.0f);
    const float max_d = esp_v1::clamp_f(64.0f + spd * 2.1f, 64.0f, 155.0f);

    std::uint8_t n_chev = 0;
    float s = cur_s + min_d;
    float prev_hx = 0.0f, prev_hy = 1.0f;
    bool has_prev_h = false;

    while (s < rb.total_len - 5.0f && (s - cur_s) <= max_d && n_chev < kMaxArChevrons) {
        Position p = route_point_at(rb, s);
        float hx = 0.0f, hy = 1.0f;
        route_heading_at(rb, s, hx, hy);

        // 地面高度轻度贴合：若路线 Z 与玩家高度差不大，略微上抬 0.28m 防穿地
        const float z_lift = p.z + 0.28f;
        const float rx = hy, ry = -hx; // 路面右侧向量
        const float half_w = 1.35f;
        const float tip_len = 1.55f;
        const float tail_len = 0.55f;

        const Position w_tip{p.x + hx * tip_len, p.y + hy * tip_len, z_lift};
        const Position w_left{p.x - rx * half_w - hx * 0.45f, p.y - ry * half_w - hy * 0.45f, z_lift};
        const Position w_right{p.x + rx * half_w - hx * 0.45f, p.y + ry * half_w - hy * 0.45f, z_lift};
        const Position w_tail{p.x - hx * tail_len, p.y - hy * tail_len, z_lift};

        ArChevron c{};
        if (esp_v1::project_point(base, w_tip, c.tip_x, c.tip_y, false) &&
            esp_v1::project_point(base, w_left, c.left_x, c.left_y, true) &&
            esp_v1::project_point(base, w_right, c.right_x, c.right_y, true) &&
            esp_v1::project_point(base, w_tail, c.tail_x, c.tail_y, true)) {
            const float ahead = s - cur_s;
            c.dist = ahead;
            const float near_a = esp_v1::clamp_f((ahead - min_d + 4.0f) / 10.0f, 0.25f, 1.0f);
            const float far_a = esp_v1::clamp_f((max_d - ahead) / 36.0f, 0.18f, 1.0f);
            c.alpha = near_a * far_a;
            out.chevrons[n_chev++] = c;
        }

        // 急弯处自动加密箭头间距贴合弯道
        float next_step = spacing;
        if (has_prev_h) {
            const float turn_deg = std::fabs(signed_turn_rad(prev_hx, prev_hy, hx, hy)) * (180.0f / kPiF);
            if (turn_deg >= 14.0f) next_step = std::max(8.5f, spacing * 0.58f);
        }
        prev_hx = hx;
        prev_hy = hy;
        has_prev_h = true;
        s += next_step;
    }
    out.ar_chevron_count = n_chev;

    // 检测前方急弯并投射空中转向浮标
    Position turn_pos{};
    float turn_dist = 0.0f;
    const auto tdir = detect_next_sharp_turn(rb, cur_s, std::min(130.0f, max_d + 15.0f), turn_pos, turn_dist);
    if (tdir != 0) {
        float tsx = 0.0f, tsy = 0.0f;
        if (esp_v1::project_point(base, {turn_pos.x, turn_pos.y, turn_pos.z + 3.6f}, tsx, tsy, false)) {
            out.ar_turn_dir = tdir;
            out.ar_turn_sx = tsx;
            out.ar_turn_sy = tsy;
            out.ar_turn_dist = turn_dist;
        }
    }
}

// ============================================================================
// 5. Patchbay 实时 CCTV 镜头劫持 & 城市黑客指令执行
// ============================================================================

inline void stop_cctv_camera(std::uintptr_t base) noexcept {
    if (!g_gl.cctv_active) return;
    if (g_gl.has_cam) {
        const auto get_dir = checked_function<std::uintptr_t (*)()>(base, rva_cam_script_director);
        const auto dir = get_dir();
        if (dir > 0x10000ull) {
            const auto stop_r = checked_function<void (*)(std::uintptr_t, std::uint32_t, std::uint8_t)>(
                base, fn_cam_stop_render.rva);
            stop_r(dir, 200u, 1u);
            if (g_gl.cctv_cam_handle > 0) {
                guarded_ammo_vm(base, fn_set_cam_active,
                    static_cast<Cell>(static_cast<std::uint32_t>(g_gl.cctv_cam_handle)), 0u);
                const auto destroy_c = checked_function<void (*)(std::uintptr_t, std::int32_t)>(
                    base, fn_cam_script_destroy.rva);
                destroy_c(dir, g_gl.cctv_cam_handle);
            }
        }
    }
    g_gl.cctv_active = false;
    g_gl.cctv_cam_handle = 0;
    g_gl.cctv_tag[0] = '\0';
    g_gl.pending_exit.store(false, std::memory_order_release);
}

inline bool start_cctv_camera(std::uintptr_t base, std::uintptr_t obj_ent, std::uint32_t handle,
                              std::uint8_t is_pole, Position player_pos) noexcept {
    if (!g_gl.has_cam || !obj_ent) return false;
    Position pos{};
    if (!police_v24::read_position(obj_ent, pos)) return false;
    if (is_pole) pos.z += 2.35f;

    // 朝向开阔方向（默认朝向玩家位置以获得最自然监视构图）
    const float dx = player_pos.x - pos.x;
    const float dy = player_pos.y - pos.y;
    const float yaw = (dx * dx + dy * dy > 1.0f) ? std::atan2(-dx, dy) : 0.0f;
    const float fx = -std::sin(yaw), fy = std::cos(yaw);
    const Position eye{pos.x + fx * 0.45f, pos.y + fy * 0.45f, pos.z - 0.12f};

    const auto get_dir = checked_function<std::uintptr_t (*)()>(base, rva_cam_script_director);
    const auto dir = get_dir();
    if (dir <= 0x10000ull) return false;

    if (g_gl.cctv_active && g_gl.cctv_cam_handle > 0) {
        stop_cctv_camera(base);
    }

    const auto cam = cyber_cam_create_entry(dir, kCamDefaultScripted, base + fn_cam_script_create.rva + 0x0F);
    if (cam <= 0) return false;

    g_gl.cctv_cam_handle = cam;
    g_gl.cctv_pos = eye;
    g_gl.cctv_yaw = yaw;
    g_gl.cctv_pitch = -0.28f;
    g_gl.cctv_fov = 58.0f;
    std::snprintf(g_gl.cctv_tag, sizeof(g_gl.cctv_tag), "CAM-%04X", handle & 0xFFFFu);

    const auto p_cells = waypoint_detail::Vector{eye, 0.0f}.cells();
    const auto r_cells = waypoint_detail::Vector{{g_gl.cctv_pitch, 0.0f, g_gl.cctv_yaw}, 0.0f}.cells();
    guarded_ammo_vm(base, fn_set_cam_coord, static_cast<Cell>(static_cast<std::uint32_t>(cam)), p_cells.a, p_cells.b);
    guarded_ammo_vm(base, fn_set_cam_rot, static_cast<Cell>(static_cast<std::uint32_t>(cam)), r_cells.a, r_cells.b, 2u);
    guarded_ammo_vm(base, fn_set_cam_fov, static_cast<Cell>(static_cast<std::uint32_t>(cam)), cell(g_gl.cctv_fov));
    guarded_ammo_vm(base, fn_set_cam_active, static_cast<Cell>(static_cast<std::uint32_t>(cam)), 1u);

    const auto start_r = checked_function<void (*)(std::uintptr_t, std::uint32_t, std::uint8_t)>(
        base, fn_cam_start_render.rva);
    start_r(dir, 240u, 1u);

    g_gl.cctv_active = true;
    g_gl.pending_dyaw.store(0.0f, std::memory_order_relaxed);
    g_gl.pending_dpitch.store(0.0f, std::memory_order_relaxed);
    g_gl.pending_dfov.store(0.0f, std::memory_order_relaxed);
    g_gl.pending_exit.store(false, std::memory_order_relaxed);
    return true;
}

inline void step_cctv_and_jammer(std::uintptr_t base, const GameRef& me_ref, ULONGLONG now_ms) noexcept {
    // 1. CCTV 实时云台与变焦步进
    if (g_gl.cctv_active) {
        if (g_gl.pending_exit.exchange(false, std::memory_order_acq_rel) || g_gl.cctv_cam_handle <= 0) {
            stop_cctv_camera(base);
        } else {
            const float dyaw = g_gl.pending_dyaw.exchange(0.0f, std::memory_order_acq_rel);
            const float dpitch = g_gl.pending_dpitch.exchange(0.0f, std::memory_order_acq_rel);
            const float dfov = g_gl.pending_dfov.exchange(0.0f, std::memory_order_acq_rel);
            if (std::fabs(dyaw) > 1e-4f || std::fabs(dpitch) > 1e-4f) {
                g_gl.cctv_yaw += dyaw;
                g_gl.cctv_pitch = esp_v1::clamp_f(g_gl.cctv_pitch + dpitch, -1.25f, 0.55f);
                const auto r_cells = waypoint_detail::Vector{{g_gl.cctv_pitch, 0.0f, g_gl.cctv_yaw}, 0.0f}.cells();
                guarded_ammo_vm(base, fn_set_cam_rot,
                    static_cast<Cell>(static_cast<std::uint32_t>(g_gl.cctv_cam_handle)), r_cells.a, r_cells.b, 2u);
            }
            if (std::fabs(dfov) > 1e-3f) {
                g_gl.cctv_fov = esp_v1::clamp_f(g_gl.cctv_fov + dfov, 14.0f, 70.0f);
                guarded_ammo_vm(base, fn_set_cam_fov,
                    static_cast<Cell>(static_cast<std::uint32_t>(g_gl.cctv_cam_handle)), cell(g_gl.cctv_fov));
            }
        }
    }

    // 2. CCTV / 警报干扰定时窗口维护
    if (g_gl.jam_until_ms != 0) {
        if (now_ms < g_gl.jam_until_ms) {
            if (!g_gl.jam_absolved && !me_ref.empty() && script.police_absolve_available) {
                guarded_ammo_vm(base, wanted_local::absolve_ped, me_ref.a, me_ref.b, wanted_local::law_faction, 1u);
                g_gl.jam_absolved = true;
            }
        } else {
            g_gl.jam_until_ms = 0;
            if (g_gl.jam_absolved) {
                g_gl.jam_absolved = false;
                if (!me_ref.empty() && script.police_absolve_available && !v5_world::g_world.we_set_police_ignore) {
                    guarded_ammo_vm(base, wanted_local::absolve_ped, me_ref.a, me_ref.b, wanted_local::law_faction, 0u);
                }
            }
        }
    }
}

inline CityReceipt execute_city_cmd(
    std::uintptr_t base,
    const CityPendingCmd& cmd,
    const PlayerToken& me,
    const GameRef& me_ref,
    Position here,
    ULONGLONG now_ms) noexcept {
    CityReceipt r{cmd.seq, cmd.cmd, -3, 0};

    switch (cmd.cmd) {
    case kCmdCctvHijack: {
        if (g_gl.cctv_active) {
            stop_cctv_camera(base);
            r.status = 1;
            r.value = 0; // 0 表示已归还主角视角
            return r;
        }
        const auto obj = valid_entity(base, cmd.handle, 4u);
        if (!obj) { r.status = -1; return r; }
        std::uintptr_t mptr = 0;
        std::uint64_t mhash = 0;
        std::uint8_t fkind = 0, fsub = 0;
        if (read_game_value(obj + 0x20, mptr) && mptr && read_game_value(mptr + 0x60, mhash)) {
            v5_city::lookup(mhash, fkind, fsub);
        }
        if (start_cctv_camera(base, obj, cmd.handle, fsub, here)) {
            r.status = 1;
            r.value = 1; // 1 表示已切入实时监控视角
        }
        return r;
    }
    case kCmdCctvJam:
    case kCmdCctvWideJam: {
        const ULONGLONG dur_ms = (cmd.cmd == kCmdCctvWideJam) ? 45000ull : 60000ull;
        g_gl.jam_until_ms = now_ms + dur_ms;
        if (script.police_absolve_available) {
            guarded_ammo_vm(base, wanted_local::absolve_ped, me_ref.a, me_ref.b, wanted_local::law_faction, 1u);
            g_gl.jam_absolved = true;
        }
        r.status = 1;
        r.value = static_cast<std::int32_t>(dur_ms / 1000);
        return r;
    }
    case kCmdAtmPayout: {
        const auto obj = valid_entity(base, cmd.handle, 4u);
        if (!obj) { r.status = -1; return r; }
        for (const auto& cd : g_gl.atm_cooldowns) {
            if (cd.handle == cmd.handle && now_ms < cd.until_ms) {
                r.status = -2;
                r.value = static_cast<std::int32_t>((cd.until_ms - now_ms + 999) / 1000);
                return r;
            }
        }
        std::uintptr_t mptr = 0;
        std::uint64_t mhash = 0;
        std::uint8_t fkind = 0, fsub = 1;
        if (read_game_value(obj + 0x20, mptr) && mptr && read_game_value(mptr + 0x60, mhash)) {
            v5_city::lookup(mhash, fkind, fsub);
        }
        const std::int64_t base_pay = (fsub >= 2u) ? 1400 : 750;
        const std::int64_t bonus = static_cast<std::int64_t>((cmd.handle * 2654435761u) % 9u) * 50;
        const std::int64_t payout = base_pay + bonus;
        if (!credit_wallet_cash_internal(base, payout)) { r.status = -3; return r; }

        // 记录 30s 冷却
        for (auto& cd : g_gl.atm_cooldowns) {
            if (cd.handle == 0 || cd.handle == cmd.handle || now_ms >= cd.until_ms) {
                cd = {cmd.handle, now_ms + 30000ull};
                break;
            }
        }
        Position pos{};
        if (police_v24::read_position(obj, pos)) {
            esp_cyberware::fire_coil_shocker(base, me.player, pos, 0.0f);
        }
        r.status = 1;
        r.value = static_cast<std::int32_t>(payout);
        return r;
    }
    case kCmdAtmOverload:
    case kCmdAlarmDecoy: {
        const auto obj = valid_entity(base, cmd.handle, 4u);
        if (!obj) { r.status = -1; return r; }
        Position pos{};
        if (!police_v24::read_position(obj, pos)) { r.status = -1; return r; }
        esp_cyberware::fire_coil_shocker(base, me.player, pos, 0.0f);
        r.status = 1;
        r.value = 1;
        return r;
    }
    case kCmdAlarmDisarm: {
        const auto obj = valid_entity(base, cmd.handle, 4u);
        Position pos = here;
        if (obj) police_v24::read_position(obj, pos);
        v5_world::ensure_world_bound(base);
        const auto unlocked = v5_world::unlock_doors_near(base, pos, 35.0f, false);
        g_gl.jam_until_ms = now_ms + 60000ull;
        if (script.police_absolve_available) {
            guarded_ammo_vm(base, wanted_local::absolve_ped, me_ref.a, me_ref.b, wanted_local::law_faction, 1u);
            g_gl.jam_absolved = true;
        }
        r.status = 1;
        r.value = static_cast<std::int32_t>(unlocked);
        return r;
    }
    case kCmdPedSiphon: {
        const auto ped = valid_ped(base, cmd.handle);
        if (!ped || ped == me.player) { r.status = -1; return r; }
        for (const auto h : g_gl.siphoned_peds) {
            if (h == cmd.handle) { r.status = -2; return r; }
        }
        const std::int64_t amount = 250 + static_cast<std::int64_t>((cmd.handle * 2654435761u) % 20u) * 50;
        if (!credit_wallet_cash_internal(base, amount)) { r.status = -3; return r; }
        g_gl.siphoned_peds[g_gl.siphoned_ped_head % 64] = cmd.handle;
        ++g_gl.siphoned_ped_head;
        r.status = 1;
        r.value = static_cast<std::int32_t>(amount);
        return r;
    }
    default:
        return r;
    }
}

inline int scan_locked(
    std::uintptr_t base,
    std::uint32_t flags,      // bit0=ar_gps, bit1=x3gps, bit2=sonar_loot_live
    std::uint32_t loot_filter,
    V5HudSnapshot& out) noexcept {
    out = {};
    if (guarded_ammo_vm<std::int32_t>(base, network_script) ||
        guarded_ammo_vm<std::int32_t>(base, script_id) <= 0 ||
        guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::switching_player)) {
        return 0;
    }
    const auto cur_frame = guarded_ammo_vm<std::uint32_t>(base, frame_count);
    bool has_pending_city = false;
    AcquireSRWLockShared(&g_city_lock);
    has_pending_city = (g_city_q_count > 0);
    ReleaseSRWLockShared(&g_city_lock);
    if (!has_pending_city &&
        flags == g_gl.last_tick_flags &&
        loot_filter == g_gl.last_loot_filter &&
        cur_frame != 0u &&
        cur_frame == g_gl.last_game_frame) {
        return 0;
    }
    const auto me = player_token(base);
    if (!me.player || valid_ped(base, me.handle) != me.player) return 0;
    Position here{};
    if (!police_v24::read_position(me.player, here)) return 0;
    const auto me_ref = player(base);
    if (me_ref.empty()) return 0;
    g_gl.last_game_frame = cur_frame;
    g_gl.last_tick_flags = flags;
    g_gl.last_loot_filter = loot_filter;

    const ULONGLONG now_ms = GetTickCount64();

    // 更新驾驶态与 x3GPS 挂钩
    bool driving = false;
    float veh_speed = 0.0f;
    if (esp_v1::bind_state.has_vehicle) {
        const auto veh = police_v24::occupied_vehicle(base, me_ref);
        if (veh != 0) {
            driving = true;
            const auto vref = wardrobe_v22::ref_of(base, veh);
            if (!vref.empty() && esp_v1::bind_state.has_speed) {
                const auto spd = guarded_ammo_vm<float>(base, police_v24::entity_speed, vref.a, vref.b);
                if (std::isfinite(spd) && spd >= 0.0f && spd < 220.0f) veh_speed = spd;
            }
        }
    }
    g_x3gps_driving.store(driving, std::memory_order_relaxed);
    const bool x3_on = ensure_x3gps_hook(base, (flags & 2u) != 0);
    out.x3gps_active = x3_on ? 1u : 0u;

    // 消费 Patchbay 城市黑客指令队列
    CityPendingCmd next_cmd{};
    bool has_cmd = false;
    AcquireSRWLockExclusive(&g_city_lock);
    if (g_city_q_count > 0) {
        next_cmd = g_city_q[g_city_q_head];
        g_city_q_head = (g_city_q_head + 1) % 8;
        --g_city_q_count;
        has_cmd = true;
    }
    ReleaseSRWLockExclusive(&g_city_lock);
    if (has_cmd) {
        const auto rcpt = execute_city_cmd(base, next_cmd, me, me_ref, here, now_ms);
        AcquireSRWLockExclusive(&g_city_lock);
        g_city_last_rcpt = rcpt;
        ReleaseSRWLockExclusive(&g_city_lock);
    }

    // 推进实时 CCTV 镜头与广域干扰定时
    step_cctv_and_jammer(base, me_ref, now_ms);

    // 采样 AR 3D 路面导引箭头（开着即投射，驾驶与步行皆可跟随 GPS 路线）
    if ((flags & 1u) != 0) {
        sample_ar_gps(base, here, veh_speed, out);
    }

    // 声呐收集品/战利品扫描与 3D 实时投影
    if ((flags & 4u) != 0 && loot_filter < 3u) {
        if (g_gl.last_loot_scan_ms == 0 || (now_ms - g_gl.last_loot_scan_ms) >= 250) {
            g_gl.last_loot_scan_ms = now_ms;
            refresh_loot_cache(base, here, loot_filter);
        }
        out.loot_total_nearby = g_gl.loot_total_nearby;
        std::uint32_t out_n = 0;
        for (std::uint32_t i = 0; i < g_gl.loot_cache_n && out_n < kMaxLootBeacons; ++i) {
            const auto& e = g_gl.loot_cache[i];
            if (!e.valid || !valid_entity(base, e.handle, 4u)) continue;
            float sx = 0.0f, sy = 0.0f;
            if (!esp_v1::project_point(base, {e.pos.x, e.pos.y, e.pos.z + 0.35f}, sx, sy, false)) continue;
            auto& b = out.loot[out_n++];
            b.sx = sx;
            b.sy = sy;
            b.dist = std::sqrt((e.pos.x - here.x) * (e.pos.x - here.x) +
                               (e.pos.y - here.y) * (e.pos.y - here.y) +
                               (e.pos.z - here.z) * (e.pos.z - here.z));
            b.category = e.category;
            b.on_screen = 1u;
            b.handle = e.handle;
            std::memcpy(b.name, e.name, sizeof(b.name));
        }
        out.loot_count = out_n;
    } else {
        g_gl.loot_cache_n = 0;
        g_gl.loot_total_nearby = 0;
    }

    // 填充 CCTV 与干扰状态
    out.cctv_active = g_gl.cctv_active ? 1u : 0u;
    out.cctv_fov = g_gl.cctv_fov;
    out.cctv_yaw_deg = esp_v1::camera_rot_z_rad_to_compass_deg(g_gl.cctv_yaw);
    out.cctv_pitch_deg = g_gl.cctv_pitch * (180.0f / kPiF);
    std::memcpy(out.cctv_tag, g_gl.cctv_tag, sizeof(out.cctv_tag));
    if (g_gl.jam_until_ms > now_ms) {
        out.jam_active = 1u;
        out.jam_remaining_sec = static_cast<float>(g_gl.jam_until_ms - now_ms) * 0.001f;
    }
    return 1;
}

}  // namespace v5_gps_loot

extern "C" std::uint32_t mandy_v5_city_submit(std::uint32_t cmd, std::uint32_t handle, std::uint32_t arg) noexcept {
    using namespace v5_gps_loot;
    AcquireSRWLockExclusive(&g_city_lock);
    std::uint32_t seq = 0;
    if (g_city_q_count < 8) {
        seq = g_city_next_seq++;
        if (seq == 0) seq = g_city_next_seq++;
        const auto tail = (g_city_q_head + g_city_q_count) % 8;
        g_city_q[tail] = {seq, cmd, handle, arg};
        ++g_city_q_count;
    }
    ReleaseSRWLockExclusive(&g_city_lock);
    return seq;
}

extern "C" int mandy_v5_city_poll_receipt(
    std::uint32_t* out_seq,
    std::uint32_t* out_cmd,
    std::int32_t* out_status,
    std::int32_t* out_value) noexcept {
    using namespace v5_gps_loot;
    AcquireSRWLockShared(&g_city_lock);
    const auto r = g_city_last_rcpt;
    ReleaseSRWLockShared(&g_city_lock);
    if (r.seq == 0) return 0;
    if (out_seq) *out_seq = r.seq;
    if (out_cmd) *out_cmd = r.cmd;
    if (out_status) *out_status = r.status;
    if (out_value) *out_value = r.value;
    return 1;
}

extern "C" void mandy_v5_cctv_input(float dyaw, float dpitch, float dfov, int exit_flag) noexcept {
    using namespace v5_gps_loot;
    if (exit_flag != 0) {
        g_gl.pending_exit.store(true, std::memory_order_release);
        return;
    }
    if (std::isfinite(dyaw) && std::fabs(dyaw) > 1e-4f) {
        float prev = g_gl.pending_dyaw.load(std::memory_order_relaxed);
        g_gl.pending_dyaw.store(prev + dyaw, std::memory_order_relaxed);
    }
    if (std::isfinite(dpitch) && std::fabs(dpitch) > 1e-4f) {
        float prev = g_gl.pending_dpitch.load(std::memory_order_relaxed);
        g_gl.pending_dpitch.store(prev + dpitch, std::memory_order_relaxed);
    }
    if (std::isfinite(dfov) && std::fabs(dfov) > 1e-3f) {
        float prev = g_gl.pending_dfov.load(std::memory_order_relaxed);
        g_gl.pending_dfov.store(prev + dfov, std::memory_order_relaxed);
    }
}

extern "C" int mandy_v5_gps_loot_scan(
    std::uintptr_t base,
    std::uint32_t flags,
    std::uint32_t loot_filter,
    v5_gps_loot::V5HudSnapshot* out) noexcept {
    if (!base || !out || script.disabled || !ammo_lock_usable()) return 0;
    *out = {};
    if (!esp_v1::ensure_bound(base)) return 0;
    esp_cyberware::ensure_cyber_bound(base);
    v5_gps_loot::ensure_gl_bound(base);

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
            return v5_gps_loot::scan_locked(base, flags, loot_filter, *out);
        });
        if (script.base != base) script.ammo_tls_displacement = prev_tls;
        return rc;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return -1;
    }
}

extern "C" int mandy_v5_gps_loot_test() noexcept {
    using namespace v5_gps_loot;
    // 1. 50 项城市设施哈希表升序与精准查找校验
    for (std::size_t i = 1; i < v5_city::kFacilityCount; ++i) {
        if (v5_city::kFacilities[i - 1].hash >= v5_city::kFacilities[i].hash) return __LINE__;
    }
    std::uint8_t k = 0, sub = 0;
    if (!v5_city::lookup(0x032BC48A0B947B13ull, k, sub) || k != v5_city::kKindAlarm) return __LINE__;
    if (!v5_city::lookup(0x0DBB54B0E7CB4895ull, k, sub) || k != v5_city::kKindCctv || sub != 0u) return __LINE__;
    if (!v5_city::lookup(0x0FA46FC64245AAC6ull, k, sub) || k != v5_city::kKindCctv || sub != 1u) return __LINE__;
    if (!v5_city::lookup(0x849CBA833C6842C1ull, k, sub) || k != v5_city::kKindAtm || sub != 2u) return __LINE__;
    if (v5_city::lookup(0x123456789ABCDEF0ull, k, sub)) return __LINE__;
    if (!v5_city::passes_filter(v5_city::kKindCctv, 1u) || v5_city::passes_filter(v5_city::kKindAtm, 1u)) return __LINE__;
    if (!v5_city::passes_filter(v5_city::kKindAtm, 2u) || v5_city::passes_filter(v5_city::kKindCctv, 2u)) return __LINE__;

    // 2. 战利品分类与筛选验证
    if (classify_loot_item(0, kItemTypeWeapon, true, "Pistol") != kLootWeapon) return __LINE__;
    if (classify_loot_item(0, 0, false, "Diamond Necklace") != kLootValuable) return __LINE__;
    if (classify_loot_item(0, 0, false, "Rare Figurine") != kLootCollectible) return __LINE__;
    if (classify_loot_item(0, kItemTypeConsumable, false, "Energy Drink") != kLootConsumable) return __LINE__;
    if (!loot_passes_filter(kLootCollectible, 1u) || loot_passes_filter(kLootWeapon, 1u)) return __LINE__;
    if (!loot_passes_filter(kLootWeapon, 2u) || loot_passes_filter(kLootCollectible, 2u)) return __LINE__;
    if (loot_passes_filter(kLootWeapon, 3u)) return __LINE__;

    // 3. AR 路线插值与 90° 左急弯检测验证
    RouteBuffer rb{};
    for (int i = 0; i < 6; ++i) {
        rb.pts[i] = {0.0f, static_cast<float>(i * 10), 5.0f};
        rb.cum[i] = static_cast<float>(i * 10);
    }
    for (int i = 1; i <= 5; ++i) {
        rb.pts[5 + i] = {static_cast<float>(-i * 10), 50.0f, 5.0f};
        rb.cum[5 + i] = 50.0f + static_cast<float>(i * 10);
    }
    rb.count = 11;
    rb.total_len = 100.0f;
    float cur_s = 0.0f, off = 0.0f;
    project_on_route(rb, {0.5f, 12.0f, 5.0f}, cur_s, off);
    if (std::fabs(cur_s - 12.0f) > 0.5f || std::fabs(off - 0.5f) > 0.1f) return __LINE__;
    Position tp{};
    float td = 0.0f;
    const auto dir = detect_next_sharp_turn(rb, cur_s, 100.0f, tp, td);
    if (dir != 1u || td < 20.0f || td > 50.0f) return __LINE__;
    return 0;
}
