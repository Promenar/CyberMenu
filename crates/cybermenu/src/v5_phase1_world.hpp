// CyberMenu v5.0 Phase 1：自由世界探索四件套原生引擎。
// 包含：
// 1. 全图自动开门与解锁室内（参考 GPL-3.0 viper-mods/mod-open-all-doors）
// 2. 室内无限制奔跑（参考 GPL-3.0 viper-mods/mod-safehouses）
// 3. 酒店大堂 ↔ 套房跳电梯直达与落地防穿模守卫（参考 GPL-3.0 viper-mods/mod-safehouses）
// 4. 和平持枪不报警 Open Carry 状态机（参考 GPL-3.0 viper-mods/mod-open-carry）
// 所有 1.0.2.1 (6AF783D4) 入口与补丁点均经 32B/5B FNV-1a 实机核验，开关关闭时完整还原原版状态。
#pragma once

namespace v5_world {

// ============================================================================
// 1. 经 6AF783D4 核验的入口与常量
// ============================================================================

constexpr GameEntry fn_obj_get_comp5{0x04FBBE70, 0x75278A8DCCCC4BFCull};
constexpr GameEntry fn_door_find_by_hash{0x00686700, 0xF7791A751573D58Eull};
constexpr GameEntry fn_door_set_lock_slot{0x01360120, 0xD9026F6A4161728Aull};
constexpr GameEntry fn_door_clear_lock_slot{0x01219100, 0xAF0E710B3B55505Cull};
constexpr GameEntry fn_door_set_open_ratio{0x03CD6E50, 0xD84A9E1BACB88207ull};
constexpr GameEntry fn_proxy_set_capped{0x02664870, 0xB281305C0983E417ull};
constexpr GameEntry fn_proxy_set_req_state{0x05483220, 0x9AB33F138D0ED256ull};
constexpr GameEntry fn_mapdata_clear_unavail{0x003030F0, 0xDBD2D7810135C505ull};
constexpr GameEntry fn_mapdata_set_unavail{0x051C93B0, 0x6CB051D1462C9F5Aull};

constexpr std::uintptr_t rva_interior_proxy_pool = 0x09E576C8;
constexpr std::uintptr_t rva_map_data_store = 0x0A024230;

constexpr GameEntry fn_ped_comp51{0x04DA6540, 0x13407AE23913831Eull};
constexpr GameEntry fn_ped_motion{0x04D9F7C0, 0x8E2944C2A3CA608Cull};
constexpr GameEntry fn_is_sprint_blocked{0x009F5140, 0xE6F60566819E79C1ull};
constexpr GameEntry fn_is_interior_location{0x04D9D7A0, 0x9F7505C4728A3763ull};
constexpr GameEntry fn_interior_free_movement{0x009F5600, 0xFA0C6EF376D5AB40ull};
constexpr std::uintptr_t rva_global_sprint_mask = 0x099AA0D4;

constexpr std::uintptr_t rva_call_sprint_blocked = 0x009F4FA1;
constexpr std::uint64_t hash_call_sprint_blocked = 0xEC6334931926A672ull;
constexpr std::uintptr_t rva_gate0_intent_sprint = 0x040DFA59;
constexpr std::uint64_t hash_gate0_intent_sprint = 0xE7BD0493FB82DA05ull;
constexpr std::uintptr_t rva_gate1_ped_sprint = 0x00BC208F;
constexpr std::uint64_t hash_gate1_ped_sprint = 0x03C8D4DA107D1A8Bull;
constexpr std::uintptr_t rva_gate2_ped_move_mode = 0x00C97204;
constexpr std::uint64_t hash_gate2_ped_move_mode = 0xEB3B962638ADFC5Bull;
constexpr std::uintptr_t rva_gate3_free_move = 0x009F4F12;
constexpr std::uint64_t hash_gate3_free_move = 0xA6AF91161AB895F4ull;

constexpr GameEntry fn_get_is_task_active{0x044BEC30, 0x40E26023E63125A5ull};
constexpr std::uintptr_t rva_set_everyone_ignore_global = 0x00671020;
constexpr std::uint64_t hash_set_everyone_ignore_global = 0xC463280B8EAE73A6ull;
constexpr GameEntry fn_ped_weapon_mgr_comp{0x04F3A1D0, 0xB8B2C1D3D0167243ull};

constexpr std::uint16_t kDoorModLockSlot = 12u;
constexpr std::uint32_t kDoorFlagLocked = 0x00000001u;
constexpr std::uint32_t kDoorFlagSealed = 0x00080000u;
constexpr std::uint32_t kDoorFlagBarricaded = 0x00100000u;
constexpr std::uint32_t kDoorFlagFrozenShut = 0x00200000u;
constexpr std::uint32_t kDoorLockClearMask =
    kDoorFlagLocked | kDoorFlagSealed | kDoorFlagBarricaded | kDoorFlagFrozenShut;

constexpr std::uint16_t kProxyFlagCapped = 0x2000u;
constexpr std::uint16_t kProxyFlagDisabled = 0x8000u;
constexpr std::uint8_t kProxyCapUnavailBit = 0x08u;
constexpr std::uint8_t kProxyCapReqBit = 0x10u;
constexpr std::uint32_t kMapDataSlotIndexMask = 0x003FFFFFu;
constexpr std::uint16_t kMapDataUnavailMask = 0x0180u;
constexpr std::uint16_t kMapDataUnavailValue = 0x0080u;

constexpr std::uint32_t kSprintMaskBase[3]{0x00000000u, 0x0021186Eu, 0x00200080u};
constexpr std::uint32_t kMotionLocoCapMask = 0x00010CE0u;

constexpr std::int32_t kTaskTypeFlee = 207;
constexpr ULONGLONG kOpenCarryCooldownMs = 15000;

// 控制标志位（与 Rust v5_features.rs 严格对齐）
constexpr std::uint32_t kFlagOpenAllDoors = 1u << 0;
constexpr std::uint32_t kFlagSprintIndoors = 1u << 1;
constexpr std::uint32_t kFlagOpenCarry = 1u << 2;

// ============================================================================
// 2. 纯逻辑计算辅助（供运行时与单元测试共用）
// ============================================================================

struct DoorFlagRequest {
    std::uint32_t mask;
    std::uint32_t value;
    std::uint32_t clear;
};
static_assert(sizeof(DoorFlagRequest) == 12);

constexpr bool is_door_locked_flags(std::uint32_t flags) noexcept {
    return ((flags & (kDoorFlagSealed | kDoorFlagFrozenShut)) == kDoorFlagSealed) ||
           ((flags & (kDoorFlagLocked | kDoorFlagBarricaded | kDoorFlagFrozenShut)) != 0);
}

inline float f16_to_f32(std::uint16_t bits) noexcept {
    const std::uint32_t sign = static_cast<std::uint32_t>(bits & 0x8000u) << 16;
    const std::uint32_t exp = (bits >> 10) & 0x1Fu;
    const std::uint32_t frac = bits & 0x03FFu;
    std::uint32_t f32_bits = 0;
    if (exp == 0) {
        if (frac == 0) {
            f32_bits = sign;
        } else {
            std::uint32_t m = frac;
            std::int32_t e = -14;
            while ((m & 0x0400u) == 0) {
                m <<= 1;
                --e;
            }
            m &= 0x03FFu;
            f32_bits = sign | (static_cast<std::uint32_t>(e + 127) << 23) | (m << 13);
        }
    } else if (exp == 0x1Fu) {
        f32_bits = sign | 0x7F800000u | (frac << 13);
    } else {
        f32_bits = sign | ((exp + (127u - 15u)) << 23) | (frac << 13);
    }
    float out = 0.0f;
    std::memcpy(&out, &f32_bits, sizeof(out));
    return out;
}

constexpr bool is_proxy_blocked(std::uint16_t flags_b0) noexcept {
    return (flags_b0 & (kProxyFlagCapped | kProxyFlagDisabled)) != 0;
}

constexpr bool is_map_data_unavailable(std::uint16_t md_flags) noexcept {
    return (md_flags & kMapDataUnavailMask) == kMapDataUnavailValue;
}

constexpr bool is_proxy_unavailable(std::uint16_t md_flags, std::uint8_t cap_c4) noexcept {
    return is_map_data_unavailable(md_flags) || ((cap_c4 & kProxyCapUnavailBit) != 0);
}

inline void effective_sprint_mask(const std::uint32_t eng[3], std::uint32_t out[3]) noexcept {
    for (int i = 0; i < 3; ++i) {
        out[i] = (eng[i] == UINT32_MAX) ? kSprintMaskBase[i] : (eng[i] | kSprintMaskBase[i]);
    }
}

inline bool clear_sprint_cache_bits(const std::uint32_t cur[3], const std::uint32_t mask[3], std::uint32_t next[3]) noexcept {
    bool changed = false;
    for (int i = 0; i < 3; ++i) {
        next[i] = cur[i] & ~mask[i];
        if (next[i] != cur[i]) changed = true;
    }
    return changed;
}

constexpr bool clear_motion_cap_bits(std::uint32_t cur, std::uint32_t& next) noexcept {
    next = cur & ~kMotionLocoCapMask;
    return next != cur;
}

// 第四章酒店大堂 ↔ 701 套房实机核验坐标
constexpr Position kHotelElevA{1945.09f, 1586.60f, 4.54f};
constexpr Position kHotelElevB{1987.31f, 1588.54f, 4.54f};
constexpr Position kHotelLobbyCenter{1966.20f, 1587.57f, 4.54f};
constexpr Position kHotelHallDoor{1999.33f, 1585.46f, 25.72f};
constexpr Position kHotelSuite701{2001.47f, 1588.82f, 25.72f};

inline float dist_xy(Position a, Position b) noexcept {
    return std::hypot(a.x - b.x, a.y - b.y);
}

struct HotelWarpPlan {
    std::uint8_t dir; // 1=Lobby->Suite, 2=Suite->Lobby, 3=Default->Suite
    Position dst;
};

inline HotelWarpPlan resolve_hotel_warp(Position here, bool has_pos) noexcept {
    if (has_pos && valid_position(here)) {
        const float dz_suite = std::fabs(here.z - kHotelSuite701.z);
        const float dz_lobby = std::fabs(here.z - kHotelLobbyCenter.z);
        const bool near_suite = dz_suite <= 5.5f &&
            (dist_xy(here, kHotelSuite701) <= 32.0f || dist_xy(here, kHotelHallDoor) <= 32.0f);
        const bool near_lobby = dz_lobby <= 5.5f &&
            (dist_xy(here, kHotelLobbyCenter) <= 42.0f ||
             dist_xy(here, kHotelElevA) <= 42.0f ||
             dist_xy(here, kHotelElevB) <= 42.0f);
        if (near_suite && (!near_lobby || dz_suite <= dz_lobby)) {
            return {2u, kHotelElevB};
        }
        if (near_lobby) {
            return {1u, kHotelSuite701};
        }
    }
    return {3u, kHotelSuite701};
}

inline bool needs_floor_rescue(Position cur, Position target) noexcept {
    return dist_xy(cur, target) < 6.0f && cur.z < target.z - 1.75f;
}

// Open Carry 和平持枪状态机
enum class OpenCarryMode : std::uint8_t { Disabled = 0, Peaceful = 1, Hostile = 2 };

struct OpenCarryDecision {
    OpenCarryMode mode;
    bool apply_police_ignore;
    bool apply_everyone_ignore;
    bool calm_nearby_peds;
    bool clear_one_star_spike;
    ULONGLONG cooldown_remaining_ms;
};

struct OpenCarryMachine {
    bool has_hostile{};
    ULONGLONG last_hostile_ms{};
    bool had_legit_wanted{};

    void record_hostile(ULONGLONG now_ms) noexcept {
        has_hostile = true;
        last_hostile_ms = now_ms;
    }

    ULONGLONG cooldown_rem(ULONGLONG now_ms, ULONGLONG cd_ms = kOpenCarryCooldownMs) const noexcept {
        if (!has_hostile || now_ms < last_hostile_ms) return 0;
        const auto elapsed = now_ms - last_hostile_ms;
        return elapsed < cd_ms ? (cd_ms - elapsed) : 0;
    }

    OpenCarryDecision evaluate(ULONGLONG now_ms, std::uint32_t wanted_level, bool enabled) noexcept {
        if (!enabled) {
            had_legit_wanted = (wanted_level > 0);
            return {OpenCarryMode::Disabled, false, false, false, false, 0};
        }
        if (wanted_level >= 2u) {
            had_legit_wanted = true;
            record_hostile(now_ms);
            return {OpenCarryMode::Hostile, false, false, false, false, kOpenCarryCooldownMs};
        }
        if (wanted_level == 1u) {
            const auto rem = cooldown_rem(now_ms);
            if (!had_legit_wanted && rem == 0) {
                return {OpenCarryMode::Peaceful, true, true, true, true, 0};
            }
            had_legit_wanted = true;
            return {OpenCarryMode::Hostile, false, false, false, false, rem};
        }
        had_legit_wanted = false;
        const auto rem = cooldown_rem(now_ms);
        if (rem > 0) {
            return {OpenCarryMode::Hostile, false, false, false, false, rem};
        }
        return {OpenCarryMode::Peaceful, true, true, true, false, 0};
    }
};

// ============================================================================
// 3. 近距可执行跳板与可逆 CallSite 补丁器（用于室内奔跑 5 处局部调用点）
// ============================================================================

inline std::uint8_t* alloc_near_exec(std::uintptr_t target, std::size_t size) noexcept {
    const std::uintptr_t low = target > 0x70000000ull ? target - 0x70000000ull : 0x10000ull;
    const std::uintptr_t high = target + 0x70000000ull;
    for (std::uintptr_t a = low; a < high;) {
        MEMORY_BASIC_INFORMATION mbi{};
        if (!VirtualQuery(reinterpret_cast<void*>(a), &mbi, sizeof(mbi))) break;
        const auto begin = reinterpret_cast<std::uintptr_t>(mbi.BaseAddress);
        const std::uintptr_t start = (begin + 0xFFFFull) & ~std::uintptr_t{0xFFFFull};
        if (mbi.State == MEM_FREE && start >= low && start + size <= begin + mbi.RegionSize) {
            if (void* p = VirtualAlloc(reinterpret_cast<void*>(start), size,
                                       MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE)) {
                return static_cast<std::uint8_t*>(p);
            }
        }
        a = begin + mbi.RegionSize;
    }
    return nullptr;
}

inline bool write_code_bytes(std::uint8_t* target, const std::uint8_t* patch, std::size_t count) noexcept {
    DWORD old_prot = 0;
    if (!VirtualProtect(target, count, PAGE_EXECUTE_READWRITE, &old_prot)) return false;
    std::memcpy(target, patch, count);
    VirtualProtect(target, count, old_prot, &old_prot);
    FlushInstructionCache(GetCurrentProcess(), target, count);
    return true;
}

struct CallGate {
    std::uintptr_t call_rva;
    std::uint64_t stock_hash;
    std::uint8_t stock_bytes[5];
    std::uint8_t patched_bytes[5];
    std::uint8_t* stub;
    bool owned;
};

// ============================================================================
// 4. 运行时状态与绑定
// ============================================================================

struct TrackedProxy {
    std::uint32_t slot;
    std::uint64_t name_hash;
    std::uint16_t orig_flags_b0;
    std::uint8_t orig_cap_c4;
};

struct TrackedUnavail {
    std::uint32_t slot;
    std::uint64_t name_hash;
    std::uint32_t map_data_slot;
    std::uint8_t was_md_unavail;
    std::uint8_t orig_cap_c4;
};

struct WorldStatusOut {
    std::uint32_t doors_unlocked;
    std::uint32_t interiors_uncapped;
    std::uint32_t sprint_lifted;
    std::uint32_t open_carry_calmed;
    std::uint8_t open_carry_mode;   // 0=disabled, 1=peaceful, 2=hostile
    std::uint8_t last_warp_dir;     // 0=none, 1=lobby->suite, 2=suite->lobby, 3=default->suite
    std::uint16_t open_carry_cd_sec;
    std::uint32_t last_warp_seq;
};
static_assert(sizeof(WorldStatusOut) == 24);

struct WorldState {
    std::uintptr_t base{};
    bool bound{};
    bool has_doors{};
    bool has_interiors{};
    bool has_unavail{};
    bool has_sprint{};
    bool has_open_carry{};

    // Open All Doors 追踪表（关闭时完整还原原版锁与室内状态）
    bool doors_was_on{};
    ULONGLONG last_door_scan_ms{};
    ULONGLONG last_interior_scan_ms{};
    bool unavail_done{};
    std::uint64_t tracked_doors[4096]{};
    std::size_t tracked_door_n{};
    TrackedProxy tracked_proxies[1024]{};
    std::size_t tracked_proxy_n{};
    TrackedUnavail tracked_unavail[2048]{};
    std::size_t tracked_unavail_n{};

    // Sprint Indoors 钩子与状态
    bool sprint_was_on{};
    ULONGLONG last_sprint_ms{};
    std::uint32_t sprint_lifted_ticks{};
    CallGate sprint_gates[5]{};

    // Hotel Elevator Skip + Floor Settle Guard
    std::uint32_t handled_warp_seq{};
    std::uint8_t last_warp_dir{};
    bool settle_active{};
    Position settle_target{};
    ULONGLONG settle_until_ms{};
    std::uint8_t settle_rescues{};

    // Open Carry 状态
    bool open_carry_was_on{};
    ULONGLONG last_oc_tick_ms{};
    ULONGLONG last_oc_calm_ms{};
    std::uint32_t prev_last_fired_ms{};
    bool we_set_police_ignore{};
    bool we_set_everyone_ignore{};
    std::uint32_t oc_calmed_total{};
    OpenCarryMachine oc_machine{};
    OpenCarryDecision oc_last{};

    // 同帧脚本线程去重（避免每个游戏帧在 40~120 条 RAGE 脚本线程上重复步进）
    std::uint32_t last_game_frame{};
    std::uint32_t last_tick_flags{};
};

WorldState g_world{};
std::atomic<std::uintptr_t> g_sprint_base{0};
std::atomic<bool> g_sprint_on{false};
std::atomic<std::uint32_t> g_sprint_local_ecs_id{0};

// 5 个可逆调用点替换函数（仅对本地玩家生效，NPC 完全保留原版判定）
std::uint8_t hooked_is_sprint_blocked(std::uintptr_t ctx) noexcept {
    const auto base = g_sprint_base.load(std::memory_order_relaxed);
    const auto orig = checked_function<std::uint8_t (*)(std::uintptr_t)>(base, fn_is_sprint_blocked.rva);
    if (g_sprint_on.load(std::memory_order_relaxed) && ctx >= 0x10000ull) {
        const auto local_id = g_sprint_local_ecs_id.load(std::memory_order_relaxed);
        if (local_id != 0) {
            std::uintptr_t ped = 0;
            std::uint32_t eid = 0;
            if (read_game_value(ctx + 0x450, ped) && ped >= 0x10000ull &&
                read_game_value(ped + 0x9C, eid) && eid == local_id) {
                const auto get_mot = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_ped_motion.rva);
                const auto mot = get_mot(local_id);
                if (mot >= 0x10000ull) {
                    std::uint32_t cur = 0, next = 0;
                    if (read_game_value(mot + 0x16C, cur) && clear_motion_cap_bits(cur, next)) {
                        *reinterpret_cast<std::uint32_t*>(mot + 0x16C) = next;
                    }
                }
                return 0u;
            }
        }
    }
    return orig(ctx);
}

std::uint8_t hooked_interior_gate(std::uint32_t location, std::uint32_t high) noexcept {
    const auto base = g_sprint_base.load(std::memory_order_relaxed);
    const auto orig = checked_function<std::uint8_t (*)(std::uint32_t, std::uint32_t)>(base, fn_is_interior_location.rva);
    const auto r = orig(location, high);
    if (r != 0 && g_sprint_on.load(std::memory_order_relaxed)) {
        std::uintptr_t ped = 0;
        std::uint32_t loc = 0;
        if (read_game_value(base + player_root, ped) && ped >= 0x10000ull &&
            read_game_value(ped + 0xA0, loc) && loc == location) {
            return 0u;
        }
    }
    return r;
}

std::uint8_t hooked_interior_free_move(std::uintptr_t intent) noexcept {
    const auto base = g_sprint_base.load(std::memory_order_relaxed);
    const auto orig = checked_function<std::uint8_t (*)(std::uintptr_t)>(base, fn_interior_free_movement.rva);
    if (g_sprint_on.load(std::memory_order_relaxed) && intent >= 0x10000ull) {
        std::uintptr_t ped = 0, intent_ped = 0;
        if (read_game_value(base + player_root, ped) && ped >= 0x10000ull &&
            read_game_value(intent + 0x450, intent_ped) && intent_ped == ped) {
            return 1u;
        }
    }
    return orig(intent);
}

inline bool install_call_gate(std::uintptr_t base, CallGate& gate, void* replacement) noexcept {
    if (gate.owned) return true;
    auto* site = reinterpret_cast<std::uint8_t*>(base + gate.call_rva);
    if (!matches(base, gate.call_rva, 5, gate.stock_hash)) return false;
    std::memcpy(gate.stock_bytes, site, 5);
    if (!gate.stub) {
        gate.stub = alloc_near_exec(base + gate.call_rva, 32);
        if (!gate.stub) return false;
    }
    // 14 字节绝对跳转跳板：FF 25 00 00 00 00 <u64 replacement>
    const std::uint8_t op[6]{0xFF, 0x25, 0, 0, 0, 0};
    const auto target = reinterpret_cast<std::uint64_t>(replacement);
    std::memcpy(gate.stub, op, 6);
    std::memcpy(gate.stub + 6, &target, 8);
    FlushInstructionCache(GetCurrentProcess(), gate.stub, 14);

    const std::int64_t rel64 = reinterpret_cast<std::intptr_t>(gate.stub) -
                               (reinterpret_cast<std::intptr_t>(site) + 5);
    if (rel64 < INT32_MIN || rel64 > INT32_MAX) return false;
    const auto rel32 = static_cast<std::int32_t>(rel64);
    gate.patched_bytes[0] = 0xE8;
    std::memcpy(gate.patched_bytes + 1, &rel32, 4);
    if (!write_code_bytes(site, gate.patched_bytes, 5)) return false;
    gate.owned = true;
    return true;
}

inline void restore_call_gate(std::uintptr_t base, CallGate& gate) noexcept {
    if (!gate.owned) return;
    auto* site = reinterpret_cast<std::uint8_t*>(base + gate.call_rva);
    std::uint8_t cur[5]{};
    SIZE_T got = 0;
    if (ReadProcessMemory(GetCurrentProcess(), site, cur, 5, &got) && got == 5 &&
        std::memcmp(cur, gate.patched_bytes, 5) == 0) {
        write_code_bytes(site, gate.stock_bytes, 5);
    }
    gate.owned = false;
}

inline void ensure_world_bound(std::uintptr_t base) noexcept {
    if (!base || (g_world.bound && g_world.base == base)) return;
    g_world = {};
    g_world.base = base;
    g_world.bound = true;
    if (!checked_build(base)) return;

    g_world.has_doors = supported(base, {
        fn_obj_get_comp5, fn_door_find_by_hash, fn_door_set_lock_slot,
        fn_door_clear_lock_slot, fn_door_set_open_ratio});
    g_world.has_interiors = supported(base, {fn_proxy_set_capped, fn_proxy_set_req_state});
    g_world.has_unavail = supported(base, {fn_mapdata_clear_unavail, fn_mapdata_set_unavail});
    g_world.has_sprint = supported(base, {
        fn_ped_comp51, fn_ped_motion, fn_is_sprint_blocked,
        fn_is_interior_location, fn_interior_free_movement});
    g_world.has_open_carry = supported(base, {fn_get_is_task_active, fn_ped_weapon_mgr_comp}) &&
        matches(base, rva_set_everyone_ignore_global, 8, hash_set_everyone_ignore_global);

    g_world.sprint_gates[0] = {rva_call_sprint_blocked, hash_call_sprint_blocked, {}, {}, nullptr, false};
    g_world.sprint_gates[1] = {rva_gate0_intent_sprint, hash_gate0_intent_sprint, {}, {}, nullptr, false};
    g_world.sprint_gates[2] = {rva_gate1_ped_sprint, hash_gate1_ped_sprint, {}, {}, nullptr, false};
    g_world.sprint_gates[3] = {rva_gate2_ped_move_mode, hash_gate2_ped_move_mode, {}, {}, nullptr, false};
    g_world.sprint_gates[4] = {rva_gate3_free_move, hash_gate3_free_move, {}, {}, nullptr, false};
    g_sprint_base.store(base, std::memory_order_release);
}

// ============================================================================
// 5. Open All Doors & Interiors 执行与还原
// ============================================================================

inline void track_door_hash(std::uint64_t hash) noexcept {
    if (!hash) return;
    for (std::size_t i = 0; i < g_world.tracked_door_n; ++i) {
        if (g_world.tracked_doors[i] == hash) return;
    }
    if (g_world.tracked_door_n < 4096) {
        g_world.tracked_doors[g_world.tracked_door_n++] = hash;
    }
}

inline std::uint32_t unlock_doors_near(std::uintptr_t base, Position center, float radius, bool auto_nudge) noexcept {
    if (!g_world.has_doors || !valid_position(center) || radius <= 0.0f) return 0;
    EntityPoolHeader header{};
    if (!esp_v1::read_pool_header(base, 4u, header)) return 0;

    const auto get_comp5 = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_obj_get_comp5.rva);
    const auto set_slot = checked_function<std::uintptr_t (*)(std::uintptr_t, std::uint16_t, const DoorFlagRequest*, std::uint8_t)>(
        base, fn_door_set_lock_slot.rva);
    const DoorFlagRequest req{kDoorLockClearMask, 0u, 0u};
    const float r2 = radius * radius;
    std::uint32_t unlocked = 0;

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
            const auto obj = header.entries + std::uintptr_t(idx) * header.stride;
            std::uint32_t handle = 0;
            Position pos{};
            if (!read_game_value(obj + 0x9C, handle) || ((handle >> 17) & 0x1Fu) != 4u ||
                (handle & 0x1FFFFu) != idx || !police_v24::read_position(obj, pos)) {
                continue;
            }
            const float dx = pos.x - center.x, dy = pos.y - center.y, dz = pos.z - center.z;
            const float d2 = dx * dx + dy * dy + dz * dz;
            if (d2 > r2) continue;

            const auto comp5 = get_comp5(handle);
            if (comp5 <= 0x10000ull) continue;
            std::uintptr_t door_data = 0;
            if (!read_game_value(comp5 + 0x40, door_data) || door_data <= 0x10000ull) continue;

            std::uint64_t door_hash = 0;
            std::uint32_t dflags = 0;
            if (!read_game_value(door_data + 0x10, door_hash) ||
                !read_game_value(door_data + 0x34, dflags)) continue;

            bool locked = is_door_locked_flags(dflags);
            if (locked) {
                set_slot(door_data, kDoorModLockSlot, &req, 0u);
                track_door_hash(door_hash);
                std::uint32_t after = 0;
                if (read_game_value(door_data + 0x34, after) && !is_door_locked_flags(after)) {
                    ++unlocked;
                    locked = false;
                }
            }
            if (!locked && auto_nudge && d2 <= 2.4f * 2.4f && door_hash != 0) {
                std::uint16_t raw_f16 = 0;
                if (read_game_value(door_data + 0xEA, raw_f16)) {
                    const float ratio = f16_to_f32(raw_f16);
                    if (std::isfinite(ratio) && std::fabs(ratio) < 0.22f) {
                        guarded_ammo_vm(base, fn_door_set_open_ratio, door_hash, cell(0.55f), 0u, 0u);
                    }
                }
            }
        }
    }
    return unlocked;
}

inline void restore_all_doors(std::uintptr_t base) noexcept {
    if (!g_world.has_doors || g_world.tracked_door_n == 0) {
        g_world.tracked_door_n = 0;
        return;
    }
    const auto find_door = checked_function<std::uintptr_t (*)(std::uint64_t)>(base, fn_door_find_by_hash.rva);
    const auto clear_slot = checked_function<std::uintptr_t (*)(std::uintptr_t, std::uint16_t)>(
        base, fn_door_clear_lock_slot.rva);
    for (std::size_t i = 0; i < g_world.tracked_door_n; ++i) {
        const auto h = g_world.tracked_doors[i];
        if (!h) continue;
        const auto data = find_door(h);
        if (data <= 0x10000ull) continue;
        std::uint32_t slot12_mask = 0;
        if (read_game_value(data + 0xA0, slot12_mask) && slot12_mask != 0) {
            clear_slot(data, kDoorModLockSlot);
        }
    }
    g_world.tracked_door_n = 0;
}

struct ProxyPoolView {
    std::uintptr_t entries;
    std::uint32_t stride;
    std::uint32_t count;
    std::uintptr_t slot_flags;
    std::uint32_t live_mask;
};

inline bool read_proxy_pool(std::uintptr_t base, ProxyPoolView& pv) noexcept {
    std::uintptr_t pool = 0;
    if (!read_game_value(base + rva_interior_proxy_pool, pool) || pool <= 0x10000ull) return false;
    if (!read_game_value(pool + 0x00, pv.entries) ||
        !read_game_value(pool + 0x08, pv.stride) ||
        !read_game_value(pool + 0x0C, pv.count) ||
        !read_game_value(pool + 0x28, pv.slot_flags) ||
        !read_game_value(pool + 0x30, pv.live_mask)) {
        return false;
    }
    return pv.entries > 0x10000ull && pv.slot_flags > 0x10000ull &&
           pv.count > 0 && pv.count <= 65536u && pv.stride >= 0x120u && pv.stride <= 0x1000u;
}

inline std::uintptr_t proxy_slot_live(const ProxyPoolView& pv, std::uint32_t slot) noexcept {
    if (slot >= pv.count) return 0;
    std::uint32_t fl = 0;
    if (!read_game_value(pv.slot_flags + std::uintptr_t(slot) * 4, fl)) return 0;
    if ((pv.live_mask & ~fl) != 0) return 0;
    return pv.entries + std::uintptr_t(slot) * pv.stride;
}

inline void scan_and_uncap_interiors(std::uintptr_t base, Position here, float radius) noexcept {
    if (!g_world.has_interiors) return;
    ProxyPoolView pv{};
    if (!read_proxy_pool(base, pv)) return;

    const auto set_capped = checked_function<std::uintptr_t (*)(std::uintptr_t, std::uint8_t)>(
        base, fn_proxy_set_capped.rva);
    const auto set_req = checked_function<void (*)(std::uintptr_t, std::uint32_t, std::uint8_t, std::uint8_t)>(
        base, fn_proxy_set_req_state.rva);
    const float r2 = radius * radius;

    for (std::uint32_t slot = 0; slot < pv.count; ++slot) {
        const auto proxy = proxy_slot_live(pv, slot);
        if (!proxy) continue;
        Position pos{};
        if (!read_game_value(proxy + 0x20, pos) || !valid_position(pos)) continue;
        const float dx = pos.x - here.x, dy = pos.y - here.y, dz = pos.z - here.z;
        const float d2 = dx * dx + dy * dy + dz * dz;
        if (d2 > r2) continue;

        std::uint16_t flags_b0 = 0;
        std::uint8_t load_state = 0, cap_c4 = 0;
        std::uint64_t name_hash = 0;
        if (!read_game_value(proxy + 0xB0, flags_b0) ||
            !read_game_value(proxy + 0xC1, load_state) ||
            !read_game_value(proxy + 0xC4, cap_c4) ||
            !read_game_value(proxy + 0x110, name_hash)) {
            continue;
        }
        if (is_proxy_blocked(flags_b0)) {
            bool seen = false;
            for (std::size_t i = 0; i < g_world.tracked_proxy_n; ++i) {
                if (g_world.tracked_proxies[i].slot == slot) { seen = true; break; }
            }
            if (!seen && g_world.tracked_proxy_n < 1024) {
                g_world.tracked_proxies[g_world.tracked_proxy_n++] = {slot, name_hash, flags_b0, cap_c4};
            }
            if ((cap_c4 & kProxyCapReqBit) != 0) {
                *reinterpret_cast<std::uint8_t*>(proxy + 0xC4) = static_cast<std::uint8_t>(cap_c4 & ~kProxyCapReqBit);
            }
            if ((flags_b0 & kProxyFlagCapped) != 0) {
                set_capped(proxy, 0u);
            }
            if ((flags_b0 & kProxyFlagDisabled) != 0) {
                std::uint16_t cur = 0;
                if (read_game_value(proxy + 0xB0, cur)) {
                    *reinterpret_cast<std::uint16_t*>(proxy + 0xB0) = static_cast<std::uint16_t>(cur & ~kProxyFlagDisabled);
                }
            }
            set_req(proxy, 4u, 4u, 0u);
        } else if (d2 <= 25.0f * 25.0f && load_state < 4u) {
            set_req(proxy, 4u, 4u, 0u);
        }
    }

    if (g_world.has_unavail && !g_world.unavail_done) {
        g_world.unavail_done = true;
        const auto sub = base + rva_map_data_store + 0xC8;
        std::uintptr_t flags_ptr = 0;
        if (read_game_value(sub + 0x18, flags_ptr) && flags_ptr > 0x10000ull) {
            const auto clear_unavail = checked_function<void (*)(std::uintptr_t, std::uint32_t)>(
                base, fn_mapdata_clear_unavail.rva);
            for (std::uint32_t slot = 0; slot < pv.count; ++slot) {
                const auto proxy = proxy_slot_live(pv, slot);
                if (!proxy) continue;
                std::uint32_t md_slot = UINT32_MAX;
                std::uint8_t cap_c4 = 0;
                std::uint64_t name_hash = 0;
                if (!read_game_value(proxy + 0xA0, md_slot) ||
                    !read_game_value(proxy + 0xC4, cap_c4) ||
                    !read_game_value(proxy + 0x110, name_hash)) {
                    continue;
                }
                std::uint16_t md_flags = 0;
                if (md_slot != UINT32_MAX) {
                    const std::size_t idx = static_cast<std::size_t>(md_slot & kMapDataSlotIndexMask);
                    read_game_value(flags_ptr + idx * 2, md_flags);
                }
                if (!is_proxy_unavailable(md_flags, cap_c4)) continue;
                const bool md_un = (md_slot != UINT32_MAX) && is_map_data_unavailable(md_flags);
                const bool c4_un = (cap_c4 & kProxyCapUnavailBit) != 0;
                if (g_world.tracked_unavail_n < 2048) {
                    g_world.tracked_unavail[g_world.tracked_unavail_n++] = {
                        slot, name_hash, md_slot, md_un ? 1u : 0u, cap_c4
                    };
                }
                if (md_un) clear_unavail(sub, md_slot);
                if (c4_un) {
                    *reinterpret_cast<std::uint8_t*>(proxy + 0xC4) =
                        static_cast<std::uint8_t>(cap_c4 & ~kProxyCapUnavailBit);
                }
            }
        }
    }
}

inline void restore_all_interiors(std::uintptr_t base) noexcept {
    ProxyPoolView pv{};
    const bool has_pool = read_proxy_pool(base, pv);
    if (has_pool && g_world.has_interiors) {
        const auto set_capped = checked_function<std::uintptr_t (*)(std::uintptr_t, std::uint8_t)>(
            base, fn_proxy_set_capped.rva);
        for (std::size_t i = 0; i < g_world.tracked_proxy_n; ++i) {
            const auto& e = g_world.tracked_proxies[i];
            const auto proxy = proxy_slot_live(pv, e.slot);
            std::uint64_t nh = 0;
            if (!proxy || !read_game_value(proxy + 0x110, nh) || nh != e.name_hash) continue;
            std::uint8_t cur_c4 = 0;
            if (read_game_value(proxy + 0xC4, cur_c4)) {
                *reinterpret_cast<std::uint8_t*>(proxy + 0xC4) =
                    static_cast<std::uint8_t>((cur_c4 & ~kProxyCapReqBit) | (e.orig_cap_c4 & kProxyCapReqBit));
            }
            if ((e.orig_flags_b0 & kProxyFlagCapped) != 0) set_capped(proxy, 1u);
            if ((e.orig_flags_b0 & kProxyFlagDisabled) != 0) {
                std::uint16_t cur_b0 = 0;
                if (read_game_value(proxy + 0xB0, cur_b0)) {
                    *reinterpret_cast<std::uint16_t*>(proxy + 0xB0) =
                        static_cast<std::uint16_t>(cur_b0 | kProxyFlagDisabled);
                }
            }
        }
    }
    g_world.tracked_proxy_n = 0;

    if (has_pool && g_world.has_unavail && g_world.tracked_unavail_n > 0) {
        const auto sub = base + rva_map_data_store + 0xC8;
        const auto set_unavail = checked_function<void (*)(std::uintptr_t, std::uint32_t)>(
            base, fn_mapdata_set_unavail.rva);
        for (std::size_t i = 0; i < g_world.tracked_unavail_n; ++i) {
            const auto& e = g_world.tracked_unavail[i];
            const auto proxy = proxy_slot_live(pv, e.slot);
            std::uint64_t nh = 0;
            if (!proxy || !read_game_value(proxy + 0x110, nh) || nh != e.name_hash) continue;
            if (e.was_md_unavail && e.map_data_slot != UINT32_MAX) {
                set_unavail(sub, e.map_data_slot);
            }
            if ((e.orig_cap_c4 & kProxyCapUnavailBit) != 0) {
                std::uint8_t cur_c4 = 0;
                if (read_game_value(proxy + 0xC4, cur_c4)) {
                    *reinterpret_cast<std::uint8_t*>(proxy + 0xC4) =
                        static_cast<std::uint8_t>(cur_c4 | kProxyCapUnavailBit);
                }
            }
        }
    }
    g_world.tracked_unavail_n = 0;
    g_world.unavail_done = false;
}

// ============================================================================
// 6. Sprint Indoors 执行与还原
// ============================================================================

inline void step_sprint_indoors(std::uintptr_t base, const PlayerToken& me, bool enabled, ULONGLONG now_ms) noexcept {
    if (!g_world.has_sprint) return;
    g_sprint_on.store(enabled, std::memory_order_release);

    if (enabled && !g_world.sprint_was_on) {
        g_world.sprint_was_on = true;
        void* fns[5]{
            reinterpret_cast<void*>(&hooked_is_sprint_blocked),
            reinterpret_cast<void*>(&hooked_interior_gate),
            reinterpret_cast<void*>(&hooked_interior_gate),
            reinterpret_cast<void*>(&hooked_interior_gate),
            reinterpret_cast<void*>(&hooked_interior_free_move),
        };
        for (int i = 0; i < 5; ++i) {
            install_call_gate(base, g_world.sprint_gates[i], fns[i]);
        }
    } else if (!enabled && g_world.sprint_was_on) {
        g_world.sprint_was_on = false;
        g_sprint_local_ecs_id.store(0, std::memory_order_release);
        for (int i = 0; i < 5; ++i) {
            restore_call_gate(base, g_world.sprint_gates[i]);
        }
        return;
    }
    if (!enabled || !me.handle || (now_ms - g_world.last_sprint_ms) < 30) return;
    g_world.last_sprint_ms = now_ms;
    g_sprint_local_ecs_id.store(me.handle, std::memory_order_release);

    bool lifted = false;
    const auto get_c51 = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_ped_comp51.rva);
    const auto c51 = get_c51(me.handle);
    if (c51 > 0x10000ull) {
        std::uintptr_t cache = 0;
        if (read_game_value(c51 + 0x1080, cache) && cache > 0x10000ull) {
            std::uint32_t cur[3]{}, eng[3]{UINT32_MAX, UINT32_MAX, UINT32_MAX}, mask[3]{}, next[3]{};
            if (read_game_value(cache + 0x18, cur)) {
                read_game_value(base + rva_global_sprint_mask, eng);
                effective_sprint_mask(eng, mask);
                if (clear_sprint_cache_bits(cur, mask, next)) {
                    std::memcpy(reinterpret_cast<void*>(cache + 0x18), next, sizeof(next));
                    lifted = true;
                }
            }
        }
    }
    const auto get_mot = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_ped_motion.rva);
    const auto mot = get_mot(me.handle);
    if (mot > 0x10000ull) {
        std::uint32_t cur_16c = 0, next_16c = 0;
        if (read_game_value(mot + 0x16C, cur_16c) && clear_motion_cap_bits(cur_16c, next_16c)) {
            *reinterpret_cast<std::uint32_t*>(mot + 0x16C) = next_16c;
            lifted = true;
        }
        std::uint8_t cap_on = 0;
        float cap_val = 0.0f;
        if (read_game_value(mot + 0x1628, cap_on) && cap_on != 0 &&
            read_game_value(mot + 0x162C, cap_val) && std::isfinite(cap_val) && cap_val < 3.0f) {
            *reinterpret_cast<std::uint8_t*>(mot + 0x1628) = 0u;
            lifted = true;
        }
    }
    if (lifted) ++g_world.sprint_lifted_ticks;
}

// ============================================================================
// 7. Hotel Elevator Skip + Floor Settle Guard
// ============================================================================

inline void teleport_player_safe(std::uintptr_t base, const GameRef& me_ref, Position dst) noexcept {
    const auto packed = waypoint_detail::Vector{dst, 0.0f}.cells();
    guarded_ammo_vm(base, waypoint_detail::request_collision, packed.a, packed.b);
    guarded_ammo_vm(base, waypoint_detail::set_coords, me_ref.a, me_ref.b, packed.a, packed.b, 0u, 0u, 0u, 0u);
}

inline void step_hotel_warp(std::uintptr_t base, const GameRef& me_ref, Position here,
                            std::uint32_t warp_seq, ULONGLONG now_ms) noexcept {
    if (warp_seq != 0 && warp_seq != g_world.handled_warp_seq) {
        g_world.handled_warp_seq = warp_seq;
        const auto plan = resolve_hotel_warp(here, true);
        g_world.last_warp_dir = plan.dir;
        teleport_player_safe(base, me_ref, plan.dst);
        g_world.settle_active = true;
        g_world.settle_target = plan.dst;
        g_world.settle_until_ms = now_ms + 350;
        g_world.settle_rescues = 0;
        return;
    }
    if (g_world.settle_active) {
        if (now_ms >= g_world.settle_until_ms || g_world.settle_rescues >= 4u) {
            g_world.settle_active = false;
        } else if (needs_floor_rescue(here, g_world.settle_target)) {
            teleport_player_safe(base, me_ref, g_world.settle_target);
            ++g_world.settle_rescues;
        }
    }
}

// ============================================================================
// 8. Open Carry 和平持枪不报警执行与还原
// ============================================================================

inline void set_everyone_ignore_global(std::uintptr_t base, bool on) noexcept {
    const auto fn = checked_function<void (*)(std::uint8_t)>(base, rva_set_everyone_ignore_global);
    fn(on ? 1u : 0u);
}

inline void restore_open_carry_flags(std::uintptr_t base, const GameRef& me_ref) noexcept {
    if (g_world.we_set_everyone_ignore) {
        set_everyone_ignore_global(base, false);
        g_world.we_set_everyone_ignore = false;
    }
    if (g_world.we_set_police_ignore) {
        if (!me_ref.empty() && script.police_absolve_available) {
            guarded_ammo_vm(base, wanted_local::absolve_ped, me_ref.a, me_ref.b, wanted_local::law_faction, 0u);
        }
        g_world.we_set_police_ignore = false;
    }
}

inline void step_open_carry(std::uintptr_t base, const PlayerToken& me, const GameRef& me_ref,
                            Position here, bool enabled, ULONGLONG now_ms) noexcept {
    if (!g_world.has_open_carry) return;
    if (!enabled) {
        if (g_world.open_carry_was_on) {
            g_world.open_carry_was_on = false;
            restore_open_carry_flags(base, me_ref);
            g_world.oc_last = g_world.oc_machine.evaluate(now_ms, 0u, false);
        }
        return;
    }
    g_world.open_carry_was_on = true;
    if ((now_ms - g_world.last_oc_tick_ms) < 50) return;
    g_world.last_oc_tick_ms = now_ms;

    // 1. 读通缉星级
    std::uint32_t wanted = 0;
    if (esp_v1::bind_state.has_wanted) {
        const auto w = guarded_ammo_vm<int>(base, police_v24::wanted_level, me_ref.a, me_ref.b);
        if (w > 0 && w <= 6) wanted = static_cast<std::uint32_t>(w);
    }

    // 2. 检测开火时间戳 (PedWeaponMgrComponent + 0x1848)
    bool hostile = false;
    const auto get_wmgr = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_ped_weapon_mgr_comp.rva);
    const auto wmgr = get_wmgr(me.handle);
    if (wmgr > 0x10000ull) {
        std::uint32_t fired_ms = 0;
        if (read_game_value(wmgr + 0x1848, fired_ms) && fired_ms != 0) {
            if (g_world.prev_last_fired_ms != 0 && fired_ms != g_world.prev_last_fired_ms) {
                hostile = true;
            }
            g_world.prev_last_fired_ms = fired_ms;
        }
    }

    // 3. 检测近战攻击或持枪瞄准行人
    if (!hostile && esp_v1::bind_state.has_melee_check) {
        const auto is_mel = checked_function<std::uint8_t (*)(std::uintptr_t)>(base, esp_v1::is_ped_in_melee_combat.rva);
        if (is_mel(me.player) != 0) hostile = true;
    }
    if (!hostile && esp_v1::detect_player_aiming_firearm(base, me.player, me_ref) && esp_v1::bind_state.has_raycast) {
        Position cam_pos = here;
        cam_pos.z += 0.65f;
        Position cam_rot{};
        if (esp_v1::bind_state.has_final_cam) {
            cam_pos = guarded_ammo_vm<noclip_detail::Vector>(base, esp_v1::final_cam_coord).value;
            cam_rot = guarded_ammo_vm<noclip_detail::Vector>(base, esp_v1::final_cam_rot, 2u).value;
        }
        float fx = 0, fy = 1, fz = 0;
        esp_v1::camera_forward_from_rad(cam_rot.x, cam_rot.z, fx, fy, fz);
        const Position ray_end{cam_pos.x + fx * 55.0f, cam_pos.y + fy * 55.0f, cam_pos.z + fz * 55.0f};
        const auto hit = esp_v1::run_los_probe(base, cam_pos, ray_end, 15u, me_ref);
        if (hit.hit && hit.entity != 0 && hit.entity_kind == 3u && hit.entity != me.player) {
            hostile = true;
        }
    }

    if (hostile) g_world.oc_machine.record_hostile(now_ms);
    const auto dec = g_world.oc_machine.evaluate(now_ms, wanted, true);
    g_world.oc_last = dec;

    if (dec.apply_everyone_ignore) {
        if (!g_world.we_set_everyone_ignore) {
            set_everyone_ignore_global(base, true);
            g_world.we_set_everyone_ignore = true;
        }
    } else if (g_world.we_set_everyone_ignore) {
        set_everyone_ignore_global(base, false);
        g_world.we_set_everyone_ignore = false;
    }

    if (dec.apply_police_ignore) {
        if (!g_world.we_set_police_ignore && script.police_absolve_available) {
            guarded_ammo_vm(base, wanted_local::absolve_ped, me_ref.a, me_ref.b, wanted_local::law_faction, 1u);
            g_world.we_set_police_ignore = true;
        }
    } else if (g_world.we_set_police_ignore) {
        if (script.police_absolve_available) {
            guarded_ammo_vm(base, wanted_local::absolve_ped, me_ref.a, me_ref.b, wanted_local::law_faction, 0u);
        }
        g_world.we_set_police_ignore = false;
    }

    if (dec.clear_one_star_spike) {
        guarded_ammo_vm(base, wanted_local::clear_wanted, me_ref.a, me_ref.b);
    }

    // 4. 每 150ms 安抚 45m 内逃跑的非敌对人类平民/店员
    if (dec.calm_nearby_peds && (now_ms - g_world.last_oc_calm_ms) >= 150) {
        g_world.last_oc_calm_ms = now_ms;
        EntityPoolHeader header{};
        if (esp_v1::read_pool_header(base, 3u, header)) {
            const auto clr_tasks = checked_function<void (*)(std::uintptr_t)>(
                base, esp_cyberware::fn_clear_ped_tasks.rva);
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
                    const auto ped = header.entries + std::uintptr_t(idx) * header.stride;
                    if (ped == me.player) continue;
                    std::uint32_t h = 0;
                    Position at{};
                    if (!read_game_value(ped + 0x9C, h) || ((h >> 17) & 0x1Fu) != 3u ||
                        (h & 0x1FFFFu) != idx || !police_v24::read_position(ped, at)) {
                        continue;
                    }
                    const float dx = at.x - here.x, dy = at.y - here.y, dz = at.z - here.z;
                    if (dx * dx + dy * dy + dz * dz > 45.0f * 45.0f) continue;
                    const auto ref = wardrobe_v22::ref_of(base, ped);
                    if (ref.empty()) continue;
                    if (guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ref.a, ref.b, 1u)) continue;
                    if (esp_v1::bind_state.has_human_check &&
                        !guarded_ammo_vm<std::uint8_t>(base, esp_v1::is_ped_human, ref.a, ref.b)) continue;
                    if (esp_v1::bind_state.has_rel_peds) {
                        const auto rel = guarded_ammo_vm<std::int32_t>(
                            base, esp_v1::rel_between_peds, ref.a, ref.b, me_ref.a, me_ref.b);
                        if (rel == 5) continue; // 绝不安抚真正的敌对分子
                    }
                    const auto fleeing = guarded_ammo_vm<std::uint8_t>(
                        base, fn_get_is_task_active, ref.a, ref.b, static_cast<Cell>(kTaskTypeFlee));
                    if (fleeing != 0 && esp_cyberware::cw_bind.has_detach_veh) {
                        clr_tasks(ped);
                        ++g_world.oc_calmed_total;
                    }
                }
            }
        }
    }
}

inline int tick_locked(std::uintptr_t base, std::uint32_t flags, std::uint32_t warp_seq, WorldStatusOut& out) noexcept {
    if (guarded_ammo_vm<std::int32_t>(base, network_script) ||
        guarded_ammo_vm<std::int32_t>(base, script_id) <= 0 ||
        guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::switching_player)) {
        return 0;
    }
    const auto cur_frame = guarded_ammo_vm<std::uint32_t>(base, frame_count);
    if (warp_seq == g_world.handled_warp_seq &&
        flags == g_world.last_tick_flags &&
        cur_frame != 0u &&
        cur_frame == g_world.last_game_frame) {
        return 0;
    }
    const auto me = player_token(base);
    if (!me.player || valid_ped(base, me.handle) != me.player) return 0;
    Position here{};
    if (!police_v24::read_position(me.player, here)) return 0;
    const auto me_ref = player(base);
    if (me_ref.empty()) return 0;
    g_world.last_game_frame = cur_frame;
    g_world.last_tick_flags = flags;

    const ULONGLONG now_ms = GetTickCount64();

    // 1. 全图自动开门与室内代理解锁
    const bool want_doors = (flags & kFlagOpenAllDoors) != 0;
    if (want_doors) {
        g_world.doors_was_on = true;
        if (g_world.last_door_scan_ms == 0 || (now_ms - g_world.last_door_scan_ms) >= 350) {
            g_world.last_door_scan_ms = now_ms;
            unlock_doors_near(base, here, 55.0f, true);
        }
        if (g_world.last_interior_scan_ms == 0 || (now_ms - g_world.last_interior_scan_ms) >= 700) {
            g_world.last_interior_scan_ms = now_ms;
            scan_and_uncap_interiors(base, here, 65.0f);
        }
    } else if (g_world.doors_was_on) {
        g_world.doors_was_on = false;
        restore_all_doors(base);
        restore_all_interiors(base);
    }

    // 2. 室内无限制奔跑
    step_sprint_indoors(base, me, (flags & kFlagSprintIndoors) != 0, now_ms);

    // 3. 酒店大堂 ↔ 套房跳电梯直达
    step_hotel_warp(base, me_ref, here, warp_seq, now_ms);

    // 4. 和平持枪不报警
    step_open_carry(base, me, me_ref, here, (flags & kFlagOpenCarry) != 0, now_ms);

    out.doors_unlocked = static_cast<std::uint32_t>(g_world.tracked_door_n);
    out.interiors_uncapped = static_cast<std::uint32_t>(g_world.tracked_proxy_n + g_world.tracked_unavail_n);
    out.sprint_lifted = g_world.sprint_lifted_ticks;
    out.open_carry_calmed = g_world.oc_calmed_total;
    out.open_carry_mode = static_cast<std::uint8_t>(g_world.oc_last.mode);
    out.last_warp_dir = g_world.last_warp_dir;
    out.open_carry_cd_sec = static_cast<std::uint16_t>((g_world.oc_last.cooldown_remaining_ms + 999) / 1000);
    out.last_warp_seq = g_world.handled_warp_seq;
    return 1;
}

}  // namespace v5_world

extern "C" int mandy_v5_world_tick(
    std::uintptr_t base,
    std::uint32_t flags,
    std::uint32_t warp_seq,
    v5_world::WorldStatusOut* out) noexcept {
    if (!base || !out || script.disabled || !ammo_lock_usable()) return 0;
    *out = {};
    if (!esp_v1::ensure_bound(base)) return 0;
    esp_cyberware::ensure_cyber_bound(base);
    v5_world::ensure_world_bound(base);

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
            return v5_world::tick_locked(base, flags, warp_seq, *out);
        });
        if (script.base != base) script.ammo_tls_displacement = prev_tls;
        return rc;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return -1;
    }
}

extern "C" int mandy_v5_world_test() noexcept {
    using namespace v5_world;
    // 1. 门锁位掩码与 f16 解码
    if (is_door_locked_flags(0u)) return __LINE__;
    if (!is_door_locked_flags(kDoorFlagLocked)) return __LINE__;
    if (!is_door_locked_flags(kDoorFlagSealed)) return __LINE__;
    if (!is_door_locked_flags(kDoorFlagBarricaded)) return __LINE__;
    if (!is_door_locked_flags(kDoorFlagFrozenShut)) return __LINE__;
    if (std::fabs(f16_to_f32(0x3800u) - 0.5f) > 1e-4f) return __LINE__;
    if (std::fabs(f16_to_f32(0xBC00u) - (-1.0f)) > 1e-4f) return __LINE__;
    if (!is_proxy_blocked(kProxyFlagCapped) || !is_proxy_blocked(kProxyFlagDisabled) || is_proxy_blocked(0u)) return __LINE__;
    if (!is_proxy_unavailable(0x0080u, 0u) || is_proxy_unavailable(0x0180u, 0u) || !is_proxy_unavailable(0u, 0x08u)) return __LINE__;

    // 2. 室内奔跑掩码清除
    const std::uint32_t eng[3]{UINT32_MAX, 0x00000001u, 0u};
    std::uint32_t eff[3]{}, next[3]{};
    effective_sprint_mask(eng, eff);
    if (eff[0] != 0u || eff[1] != (kSprintMaskBase[1] | 1u) || eff[2] != kSprintMaskBase[2]) return __LINE__;
    const std::uint32_t cur[3]{0xFFFF0000u, 0x0021186Fu, 0x00200081u};
    if (!clear_sprint_cache_bits(cur, eff, next)) return __LINE__;
    if (next[0] != 0xFFFF0000u || next[1] != 0u || next[2] != 1u) return __LINE__;
    std::uint32_t mot_next = 0;
    if (!clear_motion_cap_bits(0x00010CE3u, mot_next) || mot_next != 3u) return __LINE__;

    // 3. 酒店大堂 ↔ 套房上下文判断 + 落地救援
    const auto p1 = resolve_hotel_warp(kHotelElevA, true);
    if (p1.dir != 1u || dist_xy(p1.dst, kHotelSuite701) > 0.1f) return __LINE__;
    const auto p2 = resolve_hotel_warp(kHotelSuite701, true);
    if (p2.dir != 2u || dist_xy(p2.dst, kHotelElevB) > 0.1f) return __LINE__;
    const auto p3 = resolve_hotel_warp({0.0f, 0.0f, 10.0f}, true);
    if (p3.dir != 3u || dist_xy(p3.dst, kHotelSuite701) > 0.1f) return __LINE__;
    if (!needs_floor_rescue({2001.4f, 1588.8f, 23.0f}, kHotelSuite701)) return __LINE__;
    if (needs_floor_rescue({2001.4f, 1588.8f, 25.2f}, kHotelSuite701)) return __LINE__;

    // 4. Open Carry 状态机不变量
    OpenCarryMachine oc{};
    auto d = oc.evaluate(1000, 0, true);
    if (d.mode != OpenCarryMode::Peaceful || !d.apply_everyone_ignore || !d.apply_police_ignore || d.clear_one_star_spike) return __LINE__;
    // 清洁 1 星脉冲自动清除
    d = oc.evaluate(2000, 1, true);
    if (d.mode != OpenCarryMode::Peaceful || !d.clear_one_star_spike) return __LINE__;
    // 开火触发立即切为 Hostile 并保持 15s 冷却
    oc.record_hostile(3000);
    d = oc.evaluate(3100, 1, true);
    if (d.mode != OpenCarryMode::Hostile || d.clear_one_star_spike || d.apply_everyone_ignore) return __LINE__;
    // 冷却期内的合法犯罪即便 1 星也绝不误清
    d = oc.evaluate(10000, 1, true);
    if (d.mode != OpenCarryMode::Hostile || d.clear_one_star_spike) return __LINE__;
    // 冷却结束且星级清零后自动恢复和平
    d = oc.evaluate(18500, 0, true);
    if (d.mode != OpenCarryMode::Peaceful || !d.apply_everyone_ignore) return __LINE__;
    // 2 星以上始终视为真实犯罪
    d = oc.evaluate(20000, 2, true);
    if (d.mode != OpenCarryMode::Hostile || d.clear_one_star_spike) return __LINE__;
    return 0;
}
