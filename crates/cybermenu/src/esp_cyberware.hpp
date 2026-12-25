// 单兵科幻战术目镜 ESP v3.5 神经武库脚本线程执行引擎（黑墙网关 + 载具/NPC 远程破解）。
// 所有 1.0.2.1 (6AF783D4) 原生与内部函数入口均经 32 字节 FNV-1a 摘要实机核验，
// 仅在游戏脚本线程 `with_ammo_lock` + SEH 保护下运行，绝不跨线程传递裸实体指针。
#pragma once

namespace esp_cyberware {

// 指令类型枚举（与 Rust esp_v1.rs 保持 1:1 对齐）
enum CmdKind : std::uint32_t {
    cmd_none = 0,
    cmd_blackwall = 1,          // arg = threats_only (0/1)
    cmd_veh_brake_lock = 10,    // target_handle = veh
    cmd_veh_floor_it = 11,      // target_handle = veh
    cmd_veh_eject = 12,         // target_handle = veh
    cmd_veh_kill_engine = 13,   // target_handle = veh
    cmd_veh_self_destruct = 14, // target_handle = veh
    cmd_ped_short_circuit = 20, // target_handle = ped
    cmd_ped_collapse = 21,      // target_handle = ped
    cmd_ped_cyberpsycho = 22,   // target_handle = ped
    cmd_ped_weapon_glitch = 23, // target_handle = ped
    cmd_ped_cripple = 24,       // target_handle = ped
};

enum ReceiptStatus : std::int32_t {
    rcpt_idle = 0,
    rcpt_ok = 1,
    rcpt_no_target = -1,
    rcpt_unsupported = -2,
    rcpt_fault = -3,
};

// 已通过 game_scarlett_master.exe 32 字节 FNV-1a 核验的 1.0.2.1 入口
constexpr GameEntry fn_shoot_bullet{0x03EB3A90, 0xC8C81B91C85D6340ull};
constexpr GameEntry fn_start_entity_fire{0x03C38B20, 0x1BF52C975B566550ull};
constexpr GameEntry fn_cfire_mgr_start_entity_fire{0x000158E0, 0x3EB2777797077E64ull};
constexpr GameEntry fn_is_entity_on_fire{0x0015A440, 0xB11FCAD8AA5FA785ull};
constexpr GameEntry fn_set_entity_material_channel{0x03C38C00, 0xEC40D1540039BDC7ull};
constexpr GameEntry fn_stop_entity_fire_handle{0x03C38850, 0x248DFBAA040F2DA6ull};
constexpr GameEntry fn_dmg_info_init{0x01CA4000, 0x3D9E0065DD0126DCull};
constexpr GameEntry fn_entity_apply_damage{0x02B831E0, 0x0803AF60586A20A0ull};
constexpr GameEntry fn_dmg_info_dtor{0x00557E50, 0x7740785A7C80E89Dull};
constexpr GameEntry fn_add_explosion{0x03C04930, 0x400475244C803132ull};
constexpr GameEntry fn_get_special_ability_mgr{0x0504FD40, 0x2A4290A7CAE12779ull};
constexpr GameEntry fn_get_ped_ragdoll_comp{0x04E63D10, 0x891D5F4A87119752ull};
constexpr GameEntry fn_get_ped_ragdoll_state{0x04E59150, 0x8A408EE9AE481C07ull};
constexpr GameEntry fn_set_ped_can_ragdoll_direct{0x04BE1190, 0xC84E5E670CC2FF70ull};
constexpr GameEntry fn_set_ped_ragdoll_direct{0x01C976C0, 0x18CE54249E67C5A6ull};

constexpr GameEntry fn_get_script_handle{0x002A6520, 0x9E115E360E4B4541ull};
constexpr GameEntry fn_remove_all_ped_weapons{0x04AA54E0, 0xADE01496AEE25348ull};
constexpr GameEntry fn_set_ped_rel_group_hash{0x04BE0310, 0xDE1088E20804B07Cull};
constexpr GameEntry fn_set_ped_rel_group_default{0x04BDFEB0, 0xC45239A2552C007Aull};
constexpr GameEntry fn_set_ped_combat_attributes{0x0208D8A0, 0x3AF7D9A4FDA4D8A7ull};
constexpr GameEntry fn_set_ped_config_flag{0x04BD8670, 0x12E6CEC60E5C7757ull};
constexpr GameEntry fn_task_combat_ped{0x044EA980, 0x7DD5B4A7C99D7FC9ull};
constexpr GameEntry fn_task_hands_up{0x044E4910, 0x35FC25D5EA2C5F67ull};
constexpr GameEntry fn_task_leave_vehicle{0x044E1EA0, 0xEED2848E4A3C85A4ull};
constexpr GameEntry fn_request_clip_dict{0x02276690, 0x4C9DDE51A5543CD5ull};
constexpr GameEntry fn_is_clip_dict_loaded{0x002E3FD0, 0xA52CB681C47AB76Cull};
constexpr GameEntry fn_clear_ped_tasks{0x044F7690, 0x52C55609B62B9CF9ull};
constexpr GameEntry fn_clear_ped_tasks_both{0x05C79E80, 0x3674DCCA21BDEBE3ull};
constexpr GameEntry fn_get_ped_seat_warp_comp{0x01B61240, 0xE7AF95AFBB6DF9E8ull};
constexpr GameEntry fn_ped_detach_from_vehicle{0x0078D0C0, 0x0F32097870BCBFE2ull};
constexpr GameEntry fn_freeze_entity_position{0x03C08A00, 0xAE797D67C45711FEull};
constexpr GameEntry fn_set_entity_velocity{0x0028B690, 0x233C0EC1C52A6A59ull};
constexpr GameEntry fn_set_vehicle_forward_speed{0x04A933C0, 0xDACA4E5FF4614C12ull};
constexpr GameEntry fn_set_vehicle_engine_on{0x04A93160, 0xF030671CC16B3C44ull};
constexpr GameEntry fn_set_vehicle_lights{0x04A93C10, 0x914DACEA9142A53Bull};
constexpr GameEntry fn_veh_set_doors_locked_direct{0x04A9D2E0, 0x73AB5B309D9FBDE5ull};
constexpr GameEntry fn_veh_start_horn_direct{0x04AA58D0, 0xDDD90F9238AF906Eull};
constexpr GameEntry fn_get_veh_perf_mod_comp{0x04EC2D10, 0xAA1B0DC7960006A4ull};
constexpr GameEntry fn_veh_ctrl_set_channel{0x05299A50, 0x1063FFF9C6DF48C8ull};
constexpr GameEntry fn_veh_ctrl_set_brake{0x05299B70, 0x831DB9A6EDDC8C0Dull};
constexpr GameEntry fn_veh_ctrl_set_handbrake{0x05299B00, 0x825B871EB5EF63D0ull};

constexpr std::uintptr_t g_dmg_default_param_rva = 0x0ABBEF40;
constexpr std::uintptr_t g_fire_mgr_rva = 0x0A922BD0;
constexpr std::uint32_t kMaterialChanScorch = 1u;
constexpr std::uint32_t kWeaponCoilShocker = 0xF591E1D5u;
constexpr std::uint32_t kWeaponUnarmedHuman = 0x5595784Fu;
constexpr std::uint32_t kHandsUpClipDictHash = 0xA680B1E8u;
constexpr std::uint32_t kRelGroupZombie = 0x00F2BFE2u;
constexpr std::uint64_t kVehCtrlChanThrottle = 0xEA0151DC00000000ull;
constexpr std::int32_t kExpTagCar = 5;

#pragma warning(push)
#pragma warning(disable : 4324)
struct alignas(16) ScriptHandle16 {
    std::uint32_t w[4];
};

struct alignas(16) ShootBulletParams {
    float start[4];
    float end[4];
    std::uint32_t weapon_hash;
    float damage;
    float speed;
    std::uint32_t owner_ped[4];
    std::uint32_t target_entity[4];
    std::uint32_t ignore_entity[4];
    std::uint8_t perfect_accuracy;
    std::uint8_t is_audible;
    std::uint8_t is_invisible;
    std::uint8_t pad5f;
    std::uint8_t create_tracers;
    std::uint8_t pad61[3];
};

struct alignas(16) Vec4Aligned {
    float v[4];
};

struct alignas(16) DamageInfoBuf {
    std::uint8_t bytes[0x400];
};
#pragma warning(pop)

struct WeaponDescBuf {
    std::uint32_t unk0;
    std::uint32_t weapon_hash;
    std::uint8_t pad[16];
};

struct CtrlChanVal {
    float val;
    std::uint8_t flags;
    std::uint8_t pad[3];
};

static_assert(sizeof(ScriptHandle16) == 16);
static_assert(offsetof(ShootBulletParams, weapon_hash) == 0x20);
static_assert(offsetof(ShootBulletParams, owner_ped) == 0x2C);
static_assert(offsetof(ShootBulletParams, perfect_accuracy) == 0x5C);
static_assert(offsetof(ShootBulletParams, create_tracers) == 0x60);

struct CyberBind {
    std::uintptr_t base{};
    bool has_script_handle{};
    bool has_bullet{};
    bool has_fire{};
    bool has_force_fire{};
    bool has_scorch{};
    bool has_damage{};
    bool has_explosion{};
    bool has_focus_mgr{};
    bool has_ragdoll{};
    bool has_weapons{};
    bool has_rel_group{};
    bool has_combat{};
    bool has_hands_up{};
    bool has_leave_veh{};
    bool has_detach_veh{};
    bool has_freeze{};
    bool has_velocity{};
    bool has_veh_speed{};
    bool has_veh_engine{};
    bool has_veh_lights{};
    bool has_veh_lock{};
    bool has_veh_horn{};
    bool has_veh_ctrl{};
};

struct PendingCmd {
    std::uint32_t seq;
    std::uint32_t kind;
    std::uint32_t target_handle;
    std::uint32_t arg;
};

struct Receipt {
    std::uint32_t seq;
    std::uint32_t kind;
    std::int32_t status;
    std::uint32_t count;
};

enum TimedKind : std::uint8_t {
    job_none = 0,
    job_blackwall_strike = 1,
    job_extinguish_fire = 2,
    job_unfreeze_ped = 3,
    job_veh_brake_sustain = 4,
    job_veh_throttle_sustain = 5,
    job_veh_detonate = 6,
    job_hands_up_retry = 7,
    job_rechar_corpse = 8,
};

struct TimedJob {
    TimedKind kind{};
    std::uint32_t handle{};
    ULONGLONG trigger_ms{};
    ULONGLONG expire_ms{};
};

constexpr std::size_t kMaxPendingCmds = 8;
constexpr std::size_t kMaxTimedJobs = 32;

CyberBind cw_bind{};
SRWLOCK cw_lock = SRWLOCK_INIT;
PendingCmd cw_queue[kMaxPendingCmds]{};
std::size_t cw_q_head = 0;
std::size_t cw_q_count = 0;
std::uint32_t cw_next_seq = 1;
Receipt cw_last_receipt{};
TimedJob cw_jobs[kMaxTimedJobs]{};
std::atomic<std::uint32_t> cw_focus_scale_bits{0u};
std::atomic<std::uint32_t> cw_focus_scale_gen{0u};
std::uint32_t cw_focus_applied_gen = 0u;
std::uintptr_t cw_focus_last_ped = 0;
ULONGLONG cw_focus_last_sync_ms = 0;

inline bool ensure_cyber_bound(std::uintptr_t base) noexcept {
    if (!base) return false;
    if (cw_bind.base == base) return true;
    cw_bind = {};
    cw_bind.base = base;
    if (!checked_build(base)) return false;

    cw_bind.has_script_handle = supported(base, {fn_get_script_handle});
    cw_bind.has_bullet = supported(base, {fn_shoot_bullet});
    cw_bind.has_fire = supported(base, {fn_start_entity_fire, fn_stop_entity_fire_handle});
    cw_bind.has_force_fire = supported(base, {fn_cfire_mgr_start_entity_fire, fn_is_entity_on_fire});
    cw_bind.has_scorch = supported(base, {fn_set_entity_material_channel});
    cw_bind.has_damage = supported(base, {fn_dmg_info_init, fn_entity_apply_damage, fn_dmg_info_dtor});
    cw_bind.has_explosion = supported(base, {fn_add_explosion});
    cw_bind.has_focus_mgr = supported(base, {fn_get_special_ability_mgr});
    cw_bind.has_ragdoll = supported(base, {fn_get_ped_ragdoll_comp, fn_get_ped_ragdoll_state,
                                           fn_set_ped_can_ragdoll_direct, fn_set_ped_ragdoll_direct});
    cw_bind.has_weapons = supported(base, {fn_remove_all_ped_weapons, fn_clear_ped_tasks_both});
    cw_bind.has_rel_group = supported(base, {fn_set_ped_rel_group_hash, fn_set_ped_rel_group_default, fn_set_ped_config_flag});
    cw_bind.has_combat = supported(base, {fn_task_combat_ped, fn_set_ped_combat_attributes});
    cw_bind.has_hands_up = supported(base, {fn_task_hands_up, fn_request_clip_dict, fn_is_clip_dict_loaded});
    cw_bind.has_leave_veh = supported(base, {fn_task_leave_vehicle});
    cw_bind.has_detach_veh = supported(base, {fn_get_ped_seat_warp_comp, fn_ped_detach_from_vehicle, fn_clear_ped_tasks});
    cw_bind.has_freeze = supported(base, {fn_freeze_entity_position});
    cw_bind.has_velocity = supported(base, {fn_set_entity_velocity});
    cw_bind.has_veh_speed = supported(base, {fn_set_vehicle_forward_speed});
    cw_bind.has_veh_engine = supported(base, {fn_set_vehicle_engine_on});
    cw_bind.has_veh_lights = supported(base, {fn_set_vehicle_lights});
    cw_bind.has_veh_lock = supported(base, {fn_veh_set_doors_locked_direct});
    cw_bind.has_veh_horn = supported(base, {fn_veh_start_horn_direct});
    cw_bind.has_veh_ctrl = supported(base, {fn_get_veh_perf_mod_comp, fn_veh_ctrl_set_channel,
                                            fn_veh_ctrl_set_brake, fn_veh_ctrl_set_handbrake});
    return true;
}

inline bool push_timed_job(TimedJob job) noexcept {
    for (auto& slot : cw_jobs) {
        if (slot.kind == job_none) {
            slot = job;
            return true;
        }
    }
    return false;
}

inline bool get_script_handle_16(std::uintptr_t base, std::uintptr_t ent, ScriptHandle16& out) noexcept {
    out = {};
    if (!cw_bind.has_script_handle || !ent) return false;
    const auto fn = checked_function<void (*)(std::uintptr_t, ScriptHandle16*, std::uint32_t)>(
        base, fn_get_script_handle.rva);
    fn(ent, &out, 2u);
    return (out.w[0] | out.w[1] | out.w[2] | out.w[3]) != 0;
}

inline void ignite_entity_force(std::uintptr_t base, std::uintptr_t ent) noexcept {
    if (!ent) return;
    if (cw_bind.has_force_fire) {
        std::uintptr_t fire_mgr = 0;
        if (read_game_value(base + g_fire_mgr_rva, fire_mgr) && fire_mgr > 0x10000ull) {
            const auto is_burning = checked_function<std::uint8_t (*)(std::uintptr_t)>(base, fn_is_entity_on_fire.rva);
            if (is_burning(ent) == 0) {
                const auto start_force = checked_function<void (*)(std::uintptr_t, std::uintptr_t, std::uint8_t, std::uint8_t)>(
                    base, fn_cfire_mgr_start_entity_fire.rva);
                // 与引擎内部强制点燃路径 0x03C355BA 一致：force=1 绕过易燃涂层校验，直接点燃真实 3D 身体火焰
                start_force(fire_mgr, ent, 1u, 1u);
            }
            return;
        }
    }
    if (cw_bind.has_fire) {
        const auto start_fire = checked_function<void (*)(std::uintptr_t)>(base, fn_start_entity_fire.rva);
        start_fire(ent);
    }
}

inline void apply_entity_scorch(std::uintptr_t base, std::uintptr_t ent, float intensity) noexcept {
    if (!cw_bind.has_scorch || !ent) return;
    ScriptHandle16 h16{};
    if (!get_script_handle_16(base, ent, h16)) return;
    const auto set_mat = checked_function<void (*)(const ScriptHandle16*, std::uint32_t, float)>(
        base, fn_set_entity_material_channel.rva);
    set_mat(&h16, kMaterialChanScorch, intensity);
}

inline void safe_ped_ragdoll(std::uintptr_t base, std::uintptr_t ped, std::uint32_t handle) noexcept {
    if (!cw_bind.has_ragdoll || !ped || !handle) return;
    const auto get_comp = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_get_ped_ragdoll_comp.rva);
    const auto get_state = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_get_ped_ragdoll_state.rva);
    if (get_comp(handle) <= 0x10000ull || get_state(handle) <= 0x10000ull) return;
    const auto set_can = checked_function<void (*)(std::uintptr_t, std::uint8_t)>(base, fn_set_ped_can_ragdoll_direct.rva);
    const auto set_rag = checked_function<void (*)(std::uintptr_t, std::uint8_t, std::uint8_t)>(base, fn_set_ped_ragdoll_direct.rva);
    set_can(ped, 1u);
    set_rag(ped, 1u, 1u);
}

inline void fire_coil_shocker(
    std::uintptr_t base,
    std::uintptr_t player_ped,
    Position target_pos,
    float damage) noexcept {
    if (!cw_bind.has_bullet) return;
    ShootBulletParams p{};
    p.start[0] = target_pos.x;
    p.start[1] = target_pos.y;
    p.start[2] = target_pos.z + 0.65f;
    p.end[0] = target_pos.x;
    p.end[1] = target_pos.y;
    p.end[2] = target_pos.z + 0.05f;
    p.weapon_hash = kWeaponCoilShocker;
    p.damage = damage;
    p.speed = -1.0f;
    ScriptHandle16 player_h{};
    if (get_script_handle_16(base, player_ped, player_h)) {
        std::memcpy(p.owner_ped, player_h.w, 16);
        std::memcpy(p.ignore_entity, player_h.w, 16);
    }
    p.perfect_accuracy = 1u;
    p.is_audible = 1u;
    p.is_invisible = 0u;
    p.create_tracers = 1u;
    const auto fn = checked_function<void (*)(const ShootBulletParams*)>(base, fn_shoot_bullet.rva);
    fn(&p);
}

inline void apply_lethal_damage(
    std::uintptr_t base,
    std::uintptr_t attacker_ped,
    std::uintptr_t target_ped,
    std::uint32_t weapon_hash) noexcept {
    if (!cw_bind.has_damage || !attacker_ped || !target_ped) return;
    DamageInfoBuf info{};
    WeaponDescBuf wdesc{};
    wdesc.weapon_hash = weapon_hash ? weapon_hash : kWeaponUnarmedHuman;
    std::uint32_t time_ms = 0;
    read_game_value(base + g_dmg_default_param_rva, time_ms);
    const auto init_fn = checked_function<void (*)(std::uint8_t*, std::uintptr_t, std::uint32_t, const WeaponDescBuf*)>(
        base, fn_dmg_info_init.rva);
    const auto apply_fn = checked_function<void (*)(std::uintptr_t, std::uint32_t, std::uint8_t*)>(
        base, fn_entity_apply_damage.rva);
    const auto dtor_fn = checked_function<void (*)(std::uint8_t*)>(base, fn_dmg_info_dtor.rva);
    init_fn(info.bytes, attacker_ped, time_ms, &wdesc);
    apply_fn(target_ped, 0u, info.bytes);
    dtor_fn(info.bytes);
}

inline void spawn_native_explosion(
    std::uintptr_t base,
    Position pos,
    std::int32_t tag,
    float damage_scale,
    float cam_shake) noexcept {
    if (!cw_bind.has_explosion || !valid_position(pos)) return;
    const auto coords = waypoint_detail::Vector{pos, 0.0f}.cells();
    guarded_ammo_vm(
        base, fn_add_explosion,
        coords.a, coords.b,
        static_cast<Cell>(static_cast<std::uint32_t>(tag)),
        cell(damage_scale), 1u, 0u, cell(cam_shake));
}

// 纯几何前向锥域判定（供单元测试与黑墙筛选复用）
constexpr bool in_forward_cone(
    float dx, float dy, float dz,
    float cam_fx, float cam_fy, float cam_fz,
    float max_dist, float min_dot) noexcept {
    const float d2 = dx * dx + dy * dy + dz * dz;
    if (d2 < 0.25f || d2 > max_dist * max_dist) return false;
    const float inv_d = 1.0f / std::sqrt(d2);
    const float dot = (dx * cam_fx + dy * cam_fy + dz * cam_fz) * inv_d;
    return dot >= min_dot;
}

inline std::uint32_t execute_blackwall(
    std::uintptr_t base,
    const PlayerToken& me,
    const GameRef& player_ref_val,
    bool threats_only,
    ULONGLONG now_ms) noexcept {
    Position here{};
    if (!police_v24::read_position(me.player, here)) return 0;

    Position cam_rot{};
    if (esp_v1::bind_state.has_final_cam) {
        cam_rot = guarded_ammo_vm<noclip_detail::Vector>(base, esp_v1::final_cam_rot, 2u).value;
    } else {
        cam_rot = guarded_ammo_vm<noclip_detail::Vector>(base, noclip_detail::camera_rotation, 2u).value;
    }
    if (!std::isfinite(cam_rot.z) || !std::isfinite(cam_rot.x)) return 0;
    float cam_fx = 0.0f, cam_fy = 1.0f, cam_fz = 0.0f;
    esp_v1::camera_forward_from_rad(cam_rot.x, cam_rot.z, cam_fx, cam_fy, cam_fz);

    EntityPoolHeader header{};
    if (!esp_v1::read_pool_header(base, 3u, header)) return 0;

    struct Victim {
        std::uintptr_t ped;
        std::uint32_t handle;
        Position pos;
        float dist_sq;
    };
    Victim victims[10]{};
    std::uint32_t victim_n = 0;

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
            std::uint32_t handle = 0;
            Position at{};
            if (!read_game_value(ped + 0x9C, handle) || ((handle >> 17) & 0x1Fu) != 3u ||
                (handle & 0x1FFFFu) != idx || !police_v24::read_position(ped, at)) {
                continue;
            }
            const float dx = at.x - here.x, dy = at.y - here.y, dz = at.z - here.z;
            // 35m 前向 ±30° 宽容战术锥域（贴合第三人称越肩视角）
            if (!in_forward_cone(dx, dy, dz, cam_fx, cam_fy, cam_fz, 35.0f, 0.866f)) continue;
            const auto ref = wardrobe_v22::ref_of(base, ped);
            if (ref.empty()) continue;
            if (esp_v1::bind_state.has_combat &&
                guarded_ammo_vm<std::uint8_t>(base, police_v24::is_player, ref.a, ref.b)) {
                continue;
            }
            if (esp_v1::bind_state.has_human_check &&
                !guarded_ammo_vm<std::uint8_t>(base, esp_v1::is_ped_human, ref.a, ref.b)) {
                continue;
            }
            if (guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ref.a, ref.b, 1u)) {
                continue;
            }
            if (threats_only) {
                std::uintptr_t mptr = 0;
                std::uint64_t mhash = 0;
                std::uint8_t mfac = 0;
                if (read_game_value(ped + 0x20, mptr) && mptr && read_game_value(mptr + 0x60, mhash)) {
                    mfac = esp_v1::lookup_special_faction_kind(mhash);
                }
                const bool armed = esp_v1::bind_state.has_armed &&
                    guarded_ammo_vm<std::uint8_t>(base, police_v24::crew_armed, ref.a, ref.b, 4u) != 0;
                const bool combat = esp_v1::bind_state.has_combat &&
                    (guarded_ammo_vm<std::uint8_t>(base, police_v24::in_combat, ref.a, ref.b, player_ref_val.a, player_ref_val.b) != 0 ||
                     guarded_ammo_vm<std::uint8_t>(base, police_v24::in_combat, ref.a, ref.b, Cell{}, Cell{}) != 0);
                std::uint32_t rgrp = 0;
                if (esp_v1::bind_state.has_police_group) {
                    rgrp = guarded_ammo_vm<std::uint32_t>(base, police_v24::crew_relationship_group, ref.a, ref.b);
                }
                const bool special_grp = (rgrp == police_v24::regular_police_group ||
                                          rgrp == esp_v1::kRelGroupSecurityGuard ||
                                          rgrp == esp_v1::kRelGroupHatesPlayer);
                if (!armed && !combat && mfac == 0 && !special_grp) continue;
            }
            const float d2 = dx * dx + dy * dy + dz * dz;
            if (victim_n < 10) {
                victims[victim_n++] = {ped, handle, at, d2};
            } else {
                std::uint32_t far_i = 0;
                for (std::uint32_t k = 1; k < 10; ++k) {
                    if (victims[k].dist_sq > victims[far_i].dist_sq) far_i = k;
                }
                if (d2 < victims[far_i].dist_sq) victims[far_i] = {ped, handle, at, d2};
            }
        }
    }

    if (victim_n == 0) return 0;

    // 纯原生 3D 高压触电痉挛 + 强制实体 3D 火焰点燃 + 原生焦黑碳化覆层（零爆炸、不覆写玩家自身免疫标志）
    for (std::uint32_t i = 0; i < victim_n; ++i) {
        const auto& v = victims[i];
        // 阶段 1（即时）：高压电击痉挛 + 强制点燃全身 3D 火焰 + 初段碳化焦黑 (0.55)
        fire_coil_shocker(base, me.player, v.pos, 26.0f);
        ignite_entity_force(base, v.ped);
        apply_entity_scorch(base, v.ped, 0.55f);
        if (cw_bind.has_fire) {
            // 保留约 6.2s 真实尸体燃烧视觉效果，随后自然熄灭并永久留存焦黑状态
            push_timed_job({job_extinguish_fire, v.handle, now_ms + 6200 + i * 45, now_ms + 6800 + i * 45});
        }
        // 阶段 2（+480ms 错峰）：致命高压电击处决 + 倒地 + 补火 + 拉满 100% 焦黑尸体状态
        push_timed_job({job_blackwall_strike, v.handle, now_ms + 480 + i * 45, now_ms + 1800 + i * 45});
    }
    return victim_n;
}

inline ReceiptStatus execute_veh_quickhack(
    std::uintptr_t base,
    std::uint32_t kind,
    std::uint32_t handle,
    const PlayerToken& me,
    ULONGLONG now_ms) noexcept {
    const auto veh = valid_entity(base, handle, vehicle_kind);
    if (!veh) return rcpt_no_target;
    const auto vref = wardrobe_v22::ref_of(base, veh);
    if (vref.empty()) return rcpt_no_target;

    switch (kind) {
    case cmd_veh_brake_lock: {
        if (cw_bind.has_veh_speed) {
            guarded_ammo_vm(base, fn_set_vehicle_forward_speed, vref.a, vref.b, cell(0.0f), 0u);
        }
        if (cw_bind.has_velocity) {
            std::uintptr_t ph_inst = 0;
            if (read_game_value(veh + 0x38, ph_inst) && ph_inst > 0x10000ull) {
                Vec4Aligned zero{{0.0f, 0.0f, 0.0f, 0.0f}};
                const auto set_vel = checked_function<void (*)(std::uintptr_t, std::uint32_t, const Vec4Aligned*, std::uint8_t)>(
                    base, fn_set_entity_velocity.rva);
                set_vel(ph_inst, handle, &zero, 1u);
            }
        }
        push_timed_job({job_veh_brake_sustain, handle, now_ms, now_ms + 2600});
        return rcpt_ok;
    }
    case cmd_veh_floor_it: {
        if (cw_bind.has_veh_engine) {
            guarded_ammo_vm(base, fn_set_vehicle_engine_on, vref.a, vref.b, 1u, 1u, 0u);
        }
        if (cw_bind.has_veh_speed) {
            guarded_ammo_vm(base, fn_set_vehicle_forward_speed, vref.a, vref.b, cell(36.0f), 0u);
        }
        push_timed_job({job_veh_throttle_sustain, handle, now_ms, now_ms + 2600});
        return rcpt_ok;
    }
    case cmd_veh_eject: {
        float speed = 0.0f;
        if (esp_v1::bind_state.has_speed) {
            speed = guarded_ammo_vm<float>(base, police_v24::entity_speed, vref.a, vref.b);
        }
        ScriptHandle16 veh_h16{};
        get_script_handle_16(base, veh, veh_h16);
        std::uint32_t ejected = 0;
        for (std::int32_t seat = -1; seat <= 6; ++seat) {
            const auto occ_ref = guarded_ammo_vm<GameRef>(base, person_in_seat, vref.a, vref.b, seat);
            if (occ_ref.empty()) continue;
            const auto occ_ped = resolve_entity_ref(base, occ_ref);
            if (!occ_ped || occ_ped == me.player) continue;
            std::uint32_t occ_h = 0;
            if (!read_game_value(occ_ped + 0x9C, occ_h) || valid_ped(base, occ_h) != occ_ped) continue;
            if (speed < 9.0f && cw_bind.has_leave_veh) {
                ScriptHandle16 ped_h16{};
                if (get_script_handle_16(base, occ_ped, ped_h16)) {
                    Vec4Aligned zero{{0.0f, 0.0f, 0.0f, 0.0f}};
                    const auto leave = checked_function<void (*)(const ScriptHandle16*, const ScriptHandle16*, std::int32_t, const Vec4Aligned*, std::uint64_t, std::int32_t)>(
                        base, fn_task_leave_vehicle.rva);
                    leave(&ped_h16, &veh_h16, 0, &zero, 0ull, 0);
                    ++ejected;
                    continue;
                }
            }
            if (cw_bind.has_detach_veh) {
                const auto get_warp = checked_function<std::uintptr_t (*)(std::uintptr_t)>(base, fn_get_ped_seat_warp_comp.rva);
                const auto comp = get_warp(occ_ped);
                if (comp > 0x10000ull) {
                    const auto detach = checked_function<void (*)(std::uintptr_t, std::uint64_t)>(base, fn_ped_detach_from_vehicle.rva);
                    detach(comp, 0x0000000400000000ull);
                    const auto clr = checked_function<void (*)(std::uintptr_t)>(base, fn_clear_ped_tasks.rva);
                    clr(occ_ped);
                    safe_ped_ragdoll(base, occ_ped, occ_h);
                    ++ejected;
                }
            }
        }
        return ejected > 0 ? rcpt_ok : rcpt_no_target;
    }
    case cmd_veh_kill_engine: {
        if (cw_bind.has_veh_engine) {
            guarded_ammo_vm(base, fn_set_vehicle_engine_on, vref.a, vref.b, 0u, 1u, 1u);
        }
        if (cw_bind.has_veh_lock) {
            const auto lock_fn = checked_function<void (*)(std::uintptr_t, std::int32_t)>(base, fn_veh_set_doors_locked_direct.rva);
            lock_fn(veh, 2);
        }
        if (cw_bind.has_veh_horn) {
            const auto horn_fn = checked_function<void (*)(std::uintptr_t, std::uint32_t, std::int32_t)>(base, fn_veh_start_horn_direct.rva);
            horn_fn(veh, 0u, 4200);
        }
        if (cw_bind.has_veh_lights) {
            guarded_ammo_vm(base, fn_set_vehicle_lights, vref.a, vref.b, 2u);
        }
        return rcpt_ok;
    }
    case cmd_veh_self_destruct: {
        if (cw_bind.has_veh_horn) {
            const auto horn_fn = checked_function<void (*)(std::uintptr_t, std::uint32_t, std::int32_t)>(base, fn_veh_start_horn_direct.rva);
            horn_fn(veh, 0u, 1800);
        }
        if (cw_bind.has_veh_lights) {
            guarded_ammo_vm(base, fn_set_vehicle_lights, vref.a, vref.b, 2u);
        }
        push_timed_job({job_veh_detonate, handle, now_ms + 1800, now_ms + 2200});
        return rcpt_ok;
    }
    default:
        return rcpt_unsupported;
    }
}

inline std::uintptr_t find_nearest_other_human_ped(
    std::uintptr_t base,
    std::uintptr_t skip_a,
    std::uintptr_t skip_b,
    Position origin,
    float max_dist) noexcept {
    EntityPoolHeader header{};
    if (!esp_v1::read_pool_header(base, 3u, header)) return 0;
    std::uintptr_t best = 0;
    float best_d2 = max_dist * max_dist;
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
            if (ped == skip_a || ped == skip_b) continue;
            std::uint32_t h = 0;
            Position at{};
            if (!read_game_value(ped + 0x9C, h) || ((h >> 17) & 0x1Fu) != 3u ||
                (h & 0x1FFFFu) != idx || !police_v24::read_position(ped, at)) {
                continue;
            }
            const float dx = at.x - origin.x, dy = at.y - origin.y, dz = at.z - origin.z;
            const float d2 = dx * dx + dy * dy + dz * dz;
            if (d2 >= best_d2 || d2 < 0.25f) continue;
            const auto ref = wardrobe_v22::ref_of(base, ped);
            if (ref.empty()) continue;
            if (guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ref.a, ref.b, 1u)) continue;
            if (esp_v1::bind_state.has_human_check &&
                !guarded_ammo_vm<std::uint8_t>(base, esp_v1::is_ped_human, ref.a, ref.b)) {
                continue;
            }
            best_d2 = d2;
            best = ped;
        }
    }
    return best;
}

inline ReceiptStatus execute_ped_quickhack(
    std::uintptr_t base,
    std::uint32_t kind,
    std::uint32_t handle,
    const PlayerToken& me,
    ULONGLONG now_ms) noexcept {
    const auto ped = valid_ped(base, handle);
    if (!ped || ped == me.player) return rcpt_no_target;
    const auto ref = wardrobe_v22::ref_of(base, ped);
    if (ref.empty()) return rcpt_no_target;
    Position pos{};
    if (!police_v24::read_position(ped, pos)) return rcpt_no_target;

    switch (kind) {
    case cmd_ped_short_circuit: {
        fire_coil_shocker(base, me.player, pos, 68.0f);
        safe_ped_ragdoll(base, ped, handle);
        return rcpt_ok;
    }
    case cmd_ped_collapse: {
        apply_lethal_damage(base, me.player, ped, kWeaponUnarmedHuman);
        safe_ped_ragdoll(base, ped, handle);
        return rcpt_ok;
    }
    case cmd_ped_cyberpsycho: {
        ScriptHandle16 ped_h{};
        if (!get_script_handle_16(base, ped, ped_h)) return rcpt_unsupported;
        if (cw_bind.has_rel_group) {
            const auto set_rel = checked_function<void (*)(const ScriptHandle16*, std::uint32_t)>(base, fn_set_ped_rel_group_hash.rva);
            const auto set_def = checked_function<void (*)(const ScriptHandle16*, std::uint32_t)>(base, fn_set_ped_rel_group_default.rva);
            set_rel(&ped_h, kRelGroupZombie);
            set_def(&ped_h, kRelGroupZombie);
            guarded_ammo_vm(base, fn_set_ped_config_flag, ref.a, ref.b, 33u, 1u);   // PCF_CanAttackFriendly
            guarded_ammo_vm(base, fn_set_ped_config_flag, ref.a, ref.b, 233u, 1u);  // PCF_TreatNonFriendlyAsHateWhenInCombat
        }
        if (cw_bind.has_combat) {
            const auto set_attr = checked_function<void (*)(std::uintptr_t, std::int32_t, std::uint8_t)>(
                base, fn_set_ped_combat_attributes.rva);
            set_attr(ped, 46, 1u); // AlwaysFight
            auto foe = find_nearest_other_human_ped(base, ped, me.player, pos, 45.0f);
            if (!foe) foe = me.player;
            ScriptHandle16 foe_h{};
            if (get_script_handle_16(base, foe, foe_h)) {
                const auto combat_fn = checked_function<void (*)(const ScriptHandle16*, const ScriptHandle16*, std::int32_t, std::int32_t, std::int32_t, std::int32_t)>(
                    base, fn_task_combat_ped.rva);
                combat_fn(&ped_h, &foe_h, 0, 16, 120000, 0);
            }
        }
        return rcpt_ok;
    }
    case cmd_ped_weapon_glitch: {
        if (cw_bind.has_weapons) {
            const auto rm = checked_function<void (*)(std::uintptr_t)>(base, fn_remove_all_ped_weapons.rva);
            const auto clr = checked_function<void (*)(std::uintptr_t, std::uint8_t, std::uint8_t)>(base, fn_clear_ped_tasks_both.rva);
            rm(ped);
            clr(ped, 0u, 1u);
        }
        if (cw_bind.has_hands_up) {
            const auto loaded = checked_function<std::uint8_t (*)(std::uint32_t)>(base, fn_is_clip_dict_loaded.rva);
            if (loaded(kHandsUpClipDictHash) == 0) {
                const auto req = checked_function<void (*)(std::uint32_t, std::int16_t)>(base, fn_request_clip_dict.rva);
                req(kHandsUpClipDictHash, -1);
                push_timed_job({job_hands_up_retry, handle, now_ms + 80, now_ms + 1600});
            } else {
                ScriptHandle16 ped_h{}, me_h{};
                if (get_script_handle_16(base, ped, ped_h) && get_script_handle_16(base, me.player, me_h)) {
                    const auto hu = checked_function<void (*)(const ScriptHandle16*, std::int32_t, const ScriptHandle16*, std::int32_t, std::int32_t)>(
                        base, fn_task_hands_up.rva);
                    hu(&ped_h, 8000, &me_h, 8000, 0);
                }
            }
        }
        return rcpt_ok;
    }
    case cmd_ped_cripple: {
        if (!cw_bind.has_freeze) return rcpt_unsupported;
        if (cw_bind.has_weapons) {
            const auto clr = checked_function<void (*)(std::uintptr_t, std::uint8_t, std::uint8_t)>(base, fn_clear_ped_tasks_both.rva);
            clr(ped, 0u, 1u);
        }
        guarded_ammo_vm(base, fn_freeze_entity_position, ref.a, ref.b, 1u);
        push_timed_job({job_unfreeze_ped, handle, now_ms + 6000, now_ms + 6500});
        return rcpt_ok;
    }
    default:
        return rcpt_unsupported;
    }
}

inline void sync_focus_time_scale_locked(std::uintptr_t base, std::uintptr_t player_ped, ULONGLONG now_ms) noexcept {
    if (!cw_bind.has_focus_mgr || !player_ped) return;
    const std::uint32_t gen = cw_focus_scale_gen.load(std::memory_order_acquire);
    const std::uint32_t bits = cw_focus_scale_bits.load(std::memory_order_acquire);
    const bool need_sync = (gen != cw_focus_applied_gen) ||
                           (player_ped != cw_focus_last_ped) ||
                           (bits != 0u && (now_ms - cw_focus_last_sync_ms) >= 500ull);
    if (!need_sync) return;

    float target_f = 0.0f;
    if (bits != 0u) {
        std::memcpy(&target_f, &bits, sizeof(target_f));
        if (!std::isfinite(target_f) || target_f <= 0.0f) {
            target_f = 0.0f;
        } else {
            if (target_f < 0.10f) target_f = 0.10f;
            if (target_f > 1.00f) target_f = 1.00f;
        }
    }

    const auto get_mgr = checked_function<std::uintptr_t (*)(std::uintptr_t)>(base, fn_get_special_ability_mgr.rva);
    const std::uintptr_t mgr = get_mgr(player_ped);
    if (mgr > 0x10000ull) {
        const std::uintptr_t slot_offsets[2]{0x70, 0x78};
        for (std::uintptr_t off : slot_offsets) {
            std::uintptr_t ability = 0;
            if (!read_game_value(mgr + off, ability) || ability <= 0x10000ull) continue;
            std::uintptr_t vt = 0;
            if (!read_game_value(ability, vt) || vt <= base || vt >= base + 0x0B000000ull) continue;
            float cur_f = 0.0f;
            if (read_game_value(ability + 0x78, cur_f) && cur_f != target_f) {
                *reinterpret_cast<float*>(ability + 0x78) = target_f;
            }
        }
    }
    cw_focus_applied_gen = gen;
    cw_focus_last_ped = player_ped;
    cw_focus_last_sync_ms = now_ms;
}

inline void step_timed_jobs(std::uintptr_t base, const PlayerToken& me, ULONGLONG now_ms) noexcept {
    for (auto& job : cw_jobs) {
        if (job.kind == job_none) continue;
        if (now_ms < job.trigger_ms) continue;

        switch (job.kind) {
        case job_blackwall_strike: {
            const auto ped = valid_ped(base, job.handle);
            if (ped && ped != me.player) {
                Position pos{};
                if (police_v24::read_position(ped, pos)) {
                    fire_coil_shocker(base, me.player, pos, 260.0f);
                }
                apply_lethal_damage(base, me.player, ped, kWeaponCoilShocker);
                safe_ped_ragdoll(base, ped, job.handle);
                ignite_entity_force(base, ped);
                apply_entity_scorch(base, ped, 1.0f);
                // 倒地后 450ms 再巩固一次 100% 焦黑覆层，防止死亡状态切换重置材质通道
                push_timed_job({job_rechar_corpse, job.handle, now_ms + 450, now_ms + 1200});
            }
            job.kind = job_none;
            break;
        }
        case job_rechar_corpse: {
            const auto ped = valid_ped(base, job.handle);
            if (ped && ped != me.player) {
                apply_entity_scorch(base, ped, 1.0f);
            }
            job.kind = job_none;
            break;
        }
        case job_extinguish_fire: {
            const auto ped = valid_ped(base, job.handle);
            if (ped && cw_bind.has_fire) {
                ScriptHandle16 h16{};
                if (get_script_handle_16(base, ped, h16)) {
                    const auto stop_fire = checked_function<void (*)(const ScriptHandle16*)>(base, fn_stop_entity_fire_handle.rva);
                    stop_fire(&h16);
                }
            }
            job.kind = job_none;
            break;
        }
        case job_unfreeze_ped: {
            const auto ped = valid_ped(base, job.handle);
            if (ped && cw_bind.has_freeze) {
                const auto ref = wardrobe_v22::ref_of(base, ped);
                if (!ref.empty()) {
                    guarded_ammo_vm(base, fn_freeze_entity_position, ref.a, ref.b, 0u);
                }
            }
            job.kind = job_none;
            break;
        }
        case job_veh_brake_sustain:
        case job_veh_throttle_sustain: {
            const auto veh = valid_entity(base, job.handle, vehicle_kind);
            if (!veh || now_ms >= job.expire_ms) {
                if (veh && cw_bind.has_veh_ctrl) {
                    const auto get_ctrl = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_get_veh_perf_mod_comp.rva);
                    const auto ctrl = get_ctrl(job.handle);
                    if (ctrl > 0x10000ull) {
                        const auto set_hb = checked_function<void (*)(std::uintptr_t, std::uint8_t)>(base, fn_veh_ctrl_set_handbrake.rva);
                        set_hb(ctrl, 0u);
                    }
                }
                job.kind = job_none;
                break;
            }
            if (cw_bind.has_veh_ctrl) {
                const auto get_ctrl = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, fn_get_veh_perf_mod_comp.rva);
                const auto ctrl = get_ctrl(job.handle);
                if (ctrl > 0x10000ull) {
                    const auto set_brk = checked_function<void (*)(std::uintptr_t, float, std::uint32_t)>(base, fn_veh_ctrl_set_brake.rva);
                    const auto set_hb = checked_function<void (*)(std::uintptr_t, std::uint8_t)>(base, fn_veh_ctrl_set_handbrake.rva);
                    if (job.kind == job_veh_brake_sustain) {
                        set_brk(ctrl, 1.0f, 0u);
                        set_hb(ctrl, 1u);
                    } else {
                        const auto set_ch = checked_function<void (*)(std::uintptr_t, std::uint64_t, const CtrlChanVal*, std::uint32_t, std::uint32_t)>(
                            base, fn_veh_ctrl_set_channel.rva);
                        CtrlChanVal tv{1.0f, 0u, {0, 0, 0}};
                        set_hb(ctrl, 0u);
                        set_brk(ctrl, 0.0f, 0u);
                        set_ch(ctrl, kVehCtrlChanThrottle, &tv, 0x1002u, 0u);
                    }
                }
            }
            break;
        }
        case job_veh_detonate: {
            const auto veh = valid_entity(base, job.handle, vehicle_kind);
            if (veh) {
                Position pos{};
                if (police_v24::read_position(veh, pos) && valid_position(pos)) {
                    // 仅调用官方 ADD_EXPLOSION（严禁叠加内部 fn_destroy_vehicle_now 造成 [rcx+0xE8] 双重销毁空指针闪退）
                    spawn_native_explosion(base, pos, kExpTagCar, 2.5f, 0.45f);
                }
            }
            job.kind = job_none;
            break;
        }
        case job_hands_up_retry: {
            const auto ped = valid_ped(base, job.handle);
            if (!ped || now_ms >= job.expire_ms || !cw_bind.has_hands_up) {
                job.kind = job_none;
                break;
            }
            const auto loaded = checked_function<std::uint8_t (*)(std::uint32_t)>(base, fn_is_clip_dict_loaded.rva);
            if (loaded(kHandsUpClipDictHash) != 0) {
                ScriptHandle16 ped_h{}, me_h{};
                if (get_script_handle_16(base, ped, ped_h) && get_script_handle_16(base, me.player, me_h)) {
                    const auto hu = checked_function<void (*)(const ScriptHandle16*, std::int32_t, const ScriptHandle16*, std::int32_t, std::int32_t)>(
                        base, fn_task_hands_up.rva);
                    hu(&ped_h, 8000, &me_h, 8000, 0);
                }
                job.kind = job_none;
            }
            break;
        }
        default:
            job.kind = job_none;
            break;
        }
    }
}

inline bool has_pending_work() noexcept {
    if (cw_focus_scale_gen.load(std::memory_order_acquire) != cw_focus_applied_gen) return true;
    if (cw_focus_scale_bits.load(std::memory_order_acquire) != 0u &&
        (GetTickCount64() - cw_focus_last_sync_ms) >= 500ull) {
        return true;
    }
    AcquireSRWLockShared(&cw_lock);
    const bool any_q = cw_q_count > 0;
    ReleaseSRWLockShared(&cw_lock);
    if (any_q) return true;
    for (const auto& j : cw_jobs) {
        if (j.kind != job_none) return true;
    }
    return false;
}

inline void tick_locked(std::uintptr_t base) noexcept {
    if (!ensure_cyber_bound(base)) return;
    if (guarded_ammo_vm<std::int32_t>(base, network_script) ||
        guarded_ammo_vm<std::int32_t>(base, script_id) <= 0) {
        return;
    }
    if (guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::switching_player)) return;
    const auto me = player_token(base);
    if (!me.player || valid_ped(base, me.handle) != me.player) return;
    const auto player_ref_val = player(base);
    if (player_ref_val.empty()) return;

    const ULONGLONG now_ms = GetTickCount64();
    sync_focus_time_scale_locked(base, me.player, now_ms);
    step_timed_jobs(base, me, now_ms);

    PendingCmd cmd{};
    bool has_cmd = false;
    AcquireSRWLockExclusive(&cw_lock);
    if (cw_q_count > 0) {
        cmd = cw_queue[cw_q_head];
        cw_q_head = (cw_q_head + 1) % kMaxPendingCmds;
        --cw_q_count;
        has_cmd = true;
    }
    ReleaseSRWLockExclusive(&cw_lock);
    if (!has_cmd) return;

    Receipt rcpt{cmd.seq, cmd.kind, rcpt_unsupported, 0};
    if (cmd.kind == cmd_blackwall) {
        const auto n = execute_blackwall(base, me, player_ref_val, cmd.arg != 0, now_ms);
        rcpt.count = n;
        rcpt.status = n > 0 ? rcpt_ok : rcpt_no_target;
    } else if (cmd.kind >= cmd_veh_brake_lock && cmd.kind <= cmd_veh_self_destruct) {
        rcpt.status = execute_veh_quickhack(base, cmd.kind, cmd.target_handle, me, now_ms);
        rcpt.count = rcpt.status == rcpt_ok ? 1u : 0u;
    } else if (cmd.kind >= cmd_ped_short_circuit && cmd.kind <= cmd_ped_cripple) {
        rcpt.status = execute_ped_quickhack(base, cmd.kind, cmd.target_handle, me, now_ms);
        rcpt.count = rcpt.status == rcpt_ok ? 1u : 0u;
    }

    AcquireSRWLockExclusive(&cw_lock);
    cw_last_receipt = rcpt;
    ReleaseSRWLockExclusive(&cw_lock);
}

}  // namespace esp_cyberware

extern "C" void mandy_esp_set_focus_time_scale(float scale) noexcept {
    using namespace esp_cyberware;
    std::uint32_t bits = 0u;
    if (std::isfinite(scale) && scale > 0.0f) {
        float clamped = scale;
        if (clamped < 0.10f) clamped = 0.10f;
        if (clamped > 1.00f) clamped = 1.00f;
        std::memcpy(&bits, &clamped, sizeof(bits));
    }
    const std::uint32_t prev = cw_focus_scale_bits.exchange(bits, std::memory_order_acq_rel);
    if (prev != bits) {
        cw_focus_scale_gen.fetch_add(1u, std::memory_order_acq_rel);
    }
}

extern "C" std::uint32_t mandy_esp_cyberware_submit(
    std::uint32_t kind,
    std::uint32_t target_handle,
    std::uint32_t arg) noexcept {
    using namespace esp_cyberware;
    if (kind == cmd_none) return 0;
    AcquireSRWLockExclusive(&cw_lock);
    if (cw_q_count >= kMaxPendingCmds) {
        ReleaseSRWLockExclusive(&cw_lock);
        return 0;
    }
    const std::uint32_t seq = cw_next_seq++;
    if (cw_next_seq == 0) cw_next_seq = 1;
    const std::size_t tail = (cw_q_head + cw_q_count) % kMaxPendingCmds;
    cw_queue[tail] = {seq, kind, target_handle, arg};
    ++cw_q_count;
    ReleaseSRWLockExclusive(&cw_lock);
    return seq;
}

extern "C" int mandy_esp_cyberware_poll_receipt(
    std::uint32_t* out_seq,
    std::uint32_t* out_kind,
    std::int32_t* out_status,
    std::uint32_t* out_count) noexcept {
    using namespace esp_cyberware;
    AcquireSRWLockShared(&cw_lock);
    const auto r = cw_last_receipt;
    ReleaseSRWLockShared(&cw_lock);
    if (r.seq == 0) return 0;
    if (out_seq) *out_seq = r.seq;
    if (out_kind) *out_kind = r.kind;
    if (out_status) *out_status = r.status;
    if (out_count) *out_count = r.count;
    return 1;
}

extern "C" int mandy_esp_cyberware_tick(std::uintptr_t base) noexcept {
    using namespace esp_cyberware;
    if (!base || script.disabled || !ammo_lock_usable()) return 0;
    if (!has_pending_work()) return 0;
    if (!esp_v1::ensure_bound(base)) return 0;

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
        with_ammo_lock(base, [&] {
            tick_locked(base);
            return 0;
        });
        if (script.base != base) script.ammo_tls_displacement = prev_tls;
        return 1;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return -1;
    }
}

extern "C" int mandy_esp_cyberware_test() noexcept {
    using namespace esp_cyberware;
    // 1. 锥域几何边界测试（正前方 10m 命中，背后/超距/偏角 60° 拒绝）
    if (!in_forward_cone(0.0f, 10.0f, 0.0f, 0.0f, 1.0f, 0.0f, 35.0f, 0.866f)) return __LINE__;
    if (in_forward_cone(0.0f, -10.0f, 0.0f, 0.0f, 1.0f, 0.0f, 35.0f, 0.866f)) return __LINE__;
    if (in_forward_cone(0.0f, 40.0f, 0.0f, 0.0f, 1.0f, 0.0f, 35.0f, 0.866f)) return __LINE__;
    if (in_forward_cone(10.0f, 5.0f, 0.0f, 0.0f, 1.0f, 0.0f, 35.0f, 0.866f)) return __LINE__;
    if (in_forward_cone(0.0f, 0.1f, 0.0f, 0.0f, 1.0f, 0.0f, 35.0f, 0.866f)) return __LINE__;

    // 2. 指令队列入队上限与状态重置校验
    AcquireSRWLockExclusive(&cw_lock);
    cw_q_head = 0;
    cw_q_count = 0;
    cw_last_receipt = {};
    ReleaseSRWLockExclusive(&cw_lock);

    std::uint32_t first_seq = mandy_esp_cyberware_submit(cmd_blackwall, 0, 1);
    if (first_seq == 0) return __LINE__;
    for (std::size_t i = 1; i < kMaxPendingCmds; ++i) {
        if (mandy_esp_cyberware_submit(cmd_ped_cripple, static_cast<std::uint32_t>(i), 0) == 0) return __LINE__;
    }
    if (mandy_esp_cyberware_submit(cmd_ped_cripple, 99, 0) != 0) return __LINE__;

    AcquireSRWLockExclusive(&cw_lock);
    cw_q_head = 0;
    cw_q_count = 0;
    ReleaseSRWLockExclusive(&cw_lock);

    // 3. 定时任务表满载保护
    for (auto& j : cw_jobs) j = {};
    for (std::size_t i = 0; i < kMaxTimedJobs; ++i) {
        if (!push_timed_job({job_unfreeze_ped, static_cast<std::uint32_t>(i + 1), 1000, 2000})) return __LINE__;
    }
    if (push_timed_job({job_unfreeze_ped, 999, 1000, 2000})) return __LINE__;
    for (auto& j : cw_jobs) j = {};

    // 4. 原生专注时间倍率原子槽边界夹紧验证（0 = 原生默认，正值夹紧在 [0.10, 1.00]）
    mandy_esp_set_focus_time_scale(0.0f);
    if (cw_focus_scale_bits.load(std::memory_order_acquire) != 0u) return __LINE__;
    mandy_esp_set_focus_time_scale(0.03f);
    float f = 0.0f;
    std::uint32_t b = cw_focus_scale_bits.load(std::memory_order_acquire);
    std::memcpy(&f, &b, sizeof(f));
    if (std::fabs(f - 0.10f) > 1e-4f) return __LINE__;
    mandy_esp_set_focus_time_scale(0.35f);
    b = cw_focus_scale_bits.load(std::memory_order_acquire);
    std::memcpy(&f, &b, sizeof(f));
    if (std::fabs(f - 0.35f) > 1e-4f) return __LINE__;
    mandy_esp_set_focus_time_scale(2.5f);
    b = cw_focus_scale_bits.load(std::memory_order_acquire);
    std::memcpy(&f, &b, sizeof(f));
    if (std::fabs(f - 1.00f) > 1e-4f) return __LINE__;
    mandy_esp_set_focus_time_scale(0.0f);
    if (cw_focus_scale_bits.load(std::memory_order_acquire) != 0u) return __LINE__;
    return 0;
}
