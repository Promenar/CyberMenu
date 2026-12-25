#pragma once

#include <cstdint>

namespace police_direct_v12 {

constexpr unsigned seats = 2;
constexpr unsigned crews_per_wave = 2;
constexpr unsigned scene_crews = 8;
constexpr auto all_seats = (1u << seats) - 1u;
// 总窗口为镜头外点位重选、两套创建器推进和原生发车确认留出时间。
constexpr std::uint32_t assembly_ms = 45000, blocked_staging_ms = 1200;
constexpr std::uint32_t approach_ms = 65000;
constexpr std::uint32_t boarding_ms = 20000;
constexpr std::uint32_t withdrawal_ms = 65000;

enum class Stage : std::uint8_t { vacant, assembling, driving, on_scene, departing, released };

enum class ProgressStage : std::uint8_t {
    none = 0, road = 1, pedestrian_site = 2, pedestrian_adapter = 3, vehicle_site = 4,
    vehicle_adapter = 5, seating = 6, waiting_peer = 7, drive_task = 8, motion = 9,
    dispatched = 10, withdrawing = 11, releasing = 12, released = 13,
};

struct Progress {
    ProgressStage stage{};
    std::uint8_t adapter{}, requested{}, ready{}, seat_mask{};
    bool failed{}, peer_stopped{};

    constexpr void update(ProgressStage current, unsigned detail = 0) {
        if (failed || peer_stopped) return;
        stage = current;
        adapter = static_cast<std::uint8_t>(detail);
    }

    constexpr std::uint32_t pack() const {
        return std::uint32_t(stage) | (failed ? 0x80u : 0u) | (peer_stopped ? 0x40u : 0u) |
            std::uint32_t(adapter) << 8 | (std::uint32_t(requested) << 4 | ready) << 16 |
            std::uint32_t(seat_mask) << 24;
    }
};

constexpr std::uint64_t pack_progress(Progress first, Progress second) {
    return std::uint64_t(first.pack()) | std::uint64_t(second.pack()) << 32;
}

struct LocalStaging { float side{}, forward{}; };

constexpr unsigned staging_candidates = 12;

constexpr LocalStaging staging_offset(unsigned seat, unsigned candidate) {
    const auto lateral = (seat + candidate / 6) % 2 ? 1.0f : -1.0f;
    const auto offset = seat % 2 ? 1.0f : -1.0f;
    const auto variant = candidate % 6;
    return {lateral * (variant % 3 == 0 ? 7.0f : variant % 3 == 1 ? 9.0f : 10.0f),
        offset * (variant < 3 ? 4.0f : 6.0f)};
}

constexpr bool should_relocate(unsigned stage, std::uint32_t now, std::uint32_t blocked_since) {
    return stage == 3 && now - blocked_since >= blocked_staging_ms;
}

constexpr bool hybrid_command(int request, int tier) {
    return request == 0 || request == 3 || request == 4 || (request == 2 && tier == 1);
}

constexpr bool can_delegate_cleanup(bool hybrid, bool delivered, bool ordered) {
    return hybrid && !delivered && !ordered;
}

struct Formation {
    Stage stage{};
    bool confirmed{}, delivered{};

    constexpr bool confirm(unsigned seated, bool route_owned) {
        if (stage != Stage::assembling || seated != all_seats || !route_owned) return false;
        stage = Stage::driving;
        confirmed = true;
        return true;
    }

    constexpr bool arrive(bool in_range, bool stopped, bool route_released) {
        if (stage != Stage::driving || !in_range || !stopped || !route_released) return false;
        stage = Stage::on_scene;
        return true;
    }

    constexpr void confirm_wave(unsigned confirmed_crews) {
        if (confirmed && confirmed_crews == crews_per_wave) delivered = true;
    }

    constexpr void withdraw() {
        if (stage != Stage::vacant && stage != Stage::released) stage = Stage::departing;
    }
};

constexpr unsigned target_index(unsigned member, unsigned squad, unsigned wave, unsigned targets) {
    return targets ? (member + squad * seats + wave) % targets : 0;
}

constexpr bool full_wave(unsigned confirmed) { return confirmed == crews_per_wave; }

constexpr bool distinct_members(const std::uint32_t (&handles)[seats]) {
    for (unsigned i = 0; i < seats; ++i) {
        if (!handles[i]) return false;
        for (unsigned j = 0; j < i; ++j)
            if (handles[i] == handles[j]) return false;
    }
    return true;
}

} // namespace police_direct_v12

#if defined(MANDYMENU_POLICE_DIRECT_NATIVE)

#define MANDYMENU_POLICE_DIRECT_VEHICLE_NATIVE
#include "gameplay_police_direct_vehicle_v12.hpp"
#undef MANDYMENU_POLICE_DIRECT_VEHICLE_NATIVE
#define MANDYMENU_POLICE_DIRECT_PED_NATIVE
#include "gameplay_police_direct_ped_v12.hpp"
#undef MANDYMENU_POLICE_DIRECT_PED_NATIVE

namespace police_v24 {
namespace direct_v12 {

using namespace police_direct_v12;
using police_dismiss_v11::NativeReceipt;
using police_dismiss_v11::Task;
namespace vehicles = police_direct_vehicle_v12;
namespace officers = police_direct_ped_v12;

constexpr GameEntry sphere_visible{0x03CD4A50, 0x83255348F4A96C56ull};
constexpr GameEntry sphere_visible_worker{0x0208DB30, 0xFED5923267925011ull};
constexpr GameEntry space_occupied{0x03E8C290, 0x735072877E98E3D9ull};
constexpr GameEntry space_occupied_worker{0x03EA0030, 0x474C017420E68492ull};
constexpr GameEntry seat_warp{0x04BF8EA0, 0xFEF061146A67DD59ull};
constexpr GameEntry seat_warp_worker{0x04C03010, 0x1739CAE6FBF2B968ull};
constexpr GameEntry exit_vehicle_impl{0x044E1F00, 0x479519574914D702ull};
constexpr std::uint32_t exit_task_id = 0x35, combat_task_id = 0x15;

struct Unit {
    std::uint64_t ticket{};
    OfficerIdentity identity{};
    Suspect opponent{};
    NativeReceipt enter{}, exit{}, combat{}, walk{};
    Position foot_goal{}, staging{};
    std::uint32_t last_combat{}, blocked_at{};
    unsigned next_staging{};
    bool seated_once{}, foot_goal_known{}, departed{}, released{}, readback_failed{}, blocked{};
};

struct Crew {
    Formation formation{};
    Progress progress{};
    Unit members[seats]{};
    GameRef car{};
    std::uintptr_t car_entity{};
    std::uint64_t ticket{};
    std::uint32_t car_handle{}, wave{}, started{}, departing{};
    Position spawn{}, destination{}, route_origin{};
    float heading{};
    NativeReceipt route{}, return_route{};
    bool loaded{}, launch_permitted{}, vehicle_released{}, withdrawal_on_road{}, force_release{}, omitted{}, retreat_partial{};
    unsigned road_target{}, road_done{}, foot_done{}, foot_target{};
};

struct Scene {
    Response tracking{};
    HudCase native_case{};
    Crew crews[scene_crews]{};
    Suspect confirmed_targets[max_scene_threats]{};
    Position destination{};
    std::uint64_t native_token{};
    std::uint32_t wave{}, sampled{}, closing_at{}, native_started{};
    std::uint16_t progress_serial{};
    unsigned used{}, first{}, wave_crews{}, confirmed_targets_count{};
    Diagnostic wave_failure{direct_wave_incomplete};
    bool active{}, closing{}, hidden{}, hostile{}, closed{}, hybrid{}, native_confirmed{}, cleanup_isolated{};
};

Scene state{};
const Scene empty_scene{};
std::atomic<std::uintptr_t> supported_base{};
std::atomic<std::uint32_t> tls_displacement{};
std::atomic<std::uint64_t> last_progress{};
std::atomic<std::uint64_t> last_batch{}, last_rapid_batch{}, last_dismissal{}, last_police_hud{}, last_hostility{}, last_scene_evidence{};
std::atomic<std::uint32_t> last_unit_counts{}, last_crew_counts{};
std::atomic<bool> last_can_top_up{}, hybrid_case_ready{};
std::atomic<int> last_diagnostic{};
std::atomic<ManualReason> last_manual_reason{};
std::atomic<std::uint64_t> hybrid_case_token{};
HudCase last_native_case{};
std::uint32_t last_native_started{};
std::uint64_t case_sequence{}, receipt_case_token{};
BatchReceipt batch{};
rapid::Response rapid_response{};
Dismissal dismissal{};
struct AdapterCleanup { std::uint64_t ticket{}, native_token{}; bool vehicle{}; };
AdapterCleanup adapter_cleanups[vehicles::slot_count + officers::slot_count]{};

Result diagnose_direct(Diagnostic why, Result result) {
    last_diagnostic.store(why, std::memory_order_relaxed);
    return result;
}

void manual_direct(ManualReason reason) {
    last_manual_reason.store(reason, std::memory_order_relaxed);
}

bool enabled() {
    static const bool value = [] {
        char flag[2]{};
        return GetEnvironmentVariableA("MANDYMENU_POLICE_DIRECT", flag, sizeof(flag)) == 1 && flag[0] == '1';
    }();
    return value;
}

bool hybrid_enabled() {
    static const bool value = [] {
        char flag[2]{};
        return GetEnvironmentVariableA("MANDYMENU_POLICE_MANUAL_CREWS", flag, sizeof(flag)) == 1 && flag[0] == '1';
    }();
    return value && !enabled();
}

bool retained_member(OfficerIdentity candidate) {
    if (!state.hybrid) return false;
    const auto same_case = state.native_case.same(hud_case(response)) && state.native_started == response.started;
    for (unsigned i = 0; i < state.used; ++i)
        for (const auto& member : state.crews[i].members)
            if ((!member.released || same_case) && member.identity.same(candidate)) return true;
    return false;
}

bool retained_vehicle(std::uintptr_t entity, std::uint32_t handle, GameRef ref) {
    if (!state.hybrid) return false;
    const auto same_case = state.native_case.same(hud_case(response)) && state.native_started == response.started;
    for (unsigned i = 0; i < state.used; ++i) {
        const auto& crew = state.crews[i];
        if ((!crew.vehicle_released || same_case) && crew.car_entity == entity && crew.car_handle == handle &&
            same_ref(crew.car, ref)) return true;
    }
    return false;
}

bool native_case_present(std::uintptr_t base) {
    return response_base == base && response.stage == RequestStage::observing && response.incident >= 0;
}

bool native_case_confirmed(std::uintptr_t base) {
    if (!native_case_present(base) || response.writes_revoked || response.responders_hostile ||
        police_v24::dismissal.dispatch_stopped || !same_resource_player(base, response.caller) ||
        wanted(base, response.caller) != 0)
        return false;
    __try {
        if (!verified_actual_tier.load(std::memory_order_relaxed) && !verified_hud_roster.load(std::memory_order_relaxed) &&
            !supported(base, {incident_from_id})) return false;
        const auto lookup = checked_function<std::uintptr_t (*)(std::int32_t)>(base, incident_from_id.rva);
        const auto incident = lookup(response.incident);
        return matches_incident_entry(incident, response) && lookup(response.incident) == incident;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return false;
    }
}

void publish_native_case(std::uintptr_t base) {
    if (!hybrid_enabled()) return;
    if (!native_case_present(base)) {
        hybrid_case_ready.store(false, std::memory_order_release);
        hybrid_case_token.store(0, std::memory_order_release);
        last_native_case = {};
        return;
    }
    const auto key = hud_case(response);
    if (!last_native_case.same(key) || last_native_started != response.started) {
        if (++case_sequence == 0) ++case_sequence;
        hybrid_case_ready.store(false, std::memory_order_release);
        hybrid_case_token.store(case_sequence, std::memory_order_release);
        last_native_case = key;
        last_native_started = response.started;
    }
    hybrid_case_ready.store(native_case_confirmed(base), std::memory_order_release);
}

bool same_native_case(std::uintptr_t base) {
    return native_case_present(base) && state.native_started == response.started &&
        state.native_case.same(hud_case(response));
}

bool supports(std::uintptr_t base) {
    if (!base) return false;
    if (supported_base.load(std::memory_order_acquire) == base) return true;
    std::uint32_t displacement{};
    using namespace police_dismiss_v11;
    if (!checked_build(base) || !ammo_tls_offset(base, vm_lock_enter.digest, displacement) ||
        !vehicles::supports(base) || !officers::supports(base) ||
        !native_available(base, Mode::road) || !native_available(base, Mode::foot) ||
        !supported(base, {frame_count, game_timer, vm_lock_leave, script_id, network_script, local_player_index,
            local_player_playing, waypoint_detail::switching_player, wanted_level, wanted_score, current_target,
            current_target_worker, target_component, in_combat, is_player, gameplay_camera_active,
            sphere_visible, sphere_visible_worker, space_occupied, space_occupied_worker, seat_warp, seat_warp_worker,
            leave_vehicle_task, leave_vehicle_worker, exit_vehicle_impl, entity_speed, entity_speed_worker,
            crew_relationship_group, crew_relationship_group_worker, crew_armed, crew_armed_worker, combat_task,
            combat_task_worker, entity_dead, entity_from_ref, wardrobe_v22::make_ref})) return false;
    tls_displacement.store(displacement, std::memory_order_relaxed);
    if (enabled()) verified_police_group.store(true, std::memory_order_relaxed);
    supported_base.store(base, std::memory_order_release);
    return true;
}

bool same_caller(std::uintptr_t base) {
    return same_resource_player(base, state.tracking.caller);
}

bool may_help(std::uintptr_t base) {
    const auto& caller = state.tracking.caller;
    return state.active && !state.hostile && same_caller(base) && wanted(base, caller) == 0 &&
        guarded_ammo_vm<std::int32_t>(base, wanted_score, caller.ped.a, caller.ped.b) >= 0 &&
        (!state.hybrid || (state.native_confirmed && same_native_case(base)));
}

bool outside_view(std::uintptr_t base, Position at, float radius) {
    const auto point = waypoint_detail::Vector{at, 0}.cells();
    return guarded_ammo_vm<std::uint8_t>(base, gameplay_camera_active) &&
        !guarded_ammo_vm<std::uint8_t>(base, sphere_visible, point.a, point.b, cell(radius));
}

bool open_space(std::uintptr_t base, Position at, float radius = 5.0f) {
    const auto point = waypoint_detail::Vector{at, 0}.cells();
    return !guarded_ammo_vm<std::uint8_t>(base, space_occupied, point.a, point.b,
        cell(radius), 0u, 1u, 1u, 0u, 0u, Cell{}, Cell{}, 0u);
}

bool road_at(std::uintptr_t base, Position probe_at, Position& result, float& heading) {
    const auto point = waypoint_detail::Vector{probe_at, 0}.cells();
    waypoint_detail::Vector found{};
    if (!guarded_ammo_vm<std::uint8_t>(base, drive_node, point.a, point.b, reinterpret_cast<Cell>(&found),
        reinterpret_cast<Cell>(&heading), 1u, cell(3.0f), 0u)) return false;
    result = found.value;
    return valid_position(result) && std::isfinite(heading) && std::abs(result.z - probe_at.z) <= 7.0f &&
        distance_squared(result, probe_at) <= 400.0f;
}

bool pedestrian_staging(std::uintptr_t base, Position target, Position origin, Position& at) {
    const auto point = waypoint_detail::Vector{target, 0}.cells();
    waypoint_detail::Vector found{};
    if (!guarded_ammo_vm<std::uint8_t>(base, police_dismiss_v11::safe_coord, point.a, point.b, 0u,
        reinterpret_cast<Cell>(&found), 2u)) return false;
    at = found.value;
    const auto from_car = distance_squared(origin, at);
    return valid_position(at) && distance_squared(target, at) <= 9.0f && from_car > 36.0f && from_car <= 196.0f &&
        std::abs(origin.z - at.z) <= 4.0f && outside_view(base, at, 3.0f) && open_space(base, at, 1.25f);
}

bool site_reserved(const Unit& candidate, Position at) {
    for (unsigned i = 0; i < state.used; ++i) {
        for (const auto& other : state.crews[i].members)
            if (&candidate != &other && other.ticket && !other.released && distance_squared(at, other.staging) < 12.25f)
                return true;
    }
    return false;
}

bool choose_pedestrian_site(std::uintptr_t base, const Crew& crew, unsigned index, Unit& member, Position& at) {
    const auto cosine = std::cos(crew.heading), sine = std::sin(crew.heading);
    for (unsigned attempt = 0; attempt < 4; ++attempt) {
        const auto offset = staging_offset(index, member.next_staging++ % staging_candidates);
        const Position probe{crew.spawn.x + offset.side * cosine - offset.forward * sine,
            crew.spawn.y + offset.side * sine + offset.forward * cosine, crew.spawn.z};
        if (pedestrian_staging(base, probe, crew.spawn, at) && !site_reserved(member, at)) return true;
    }
    return false;
}

bool spawn_position(std::uintptr_t base, Crew& crew) {
    const auto& origin = state.tracking.scene_position;
    constexpr float directions[][2]{{1, 0}, {-1, 0}, {0, 1}, {0, -1}, {0.7071f, 0.7071f},
        {-0.7071f, 0.7071f}, {0.7071f, -0.7071f}, {-0.7071f, -0.7071f}};
    Position caller{};
    if (!read_position(state.tracking.caller.entity, caller)) return false;
    for (const auto reach : {95.0f, 115.0f}) {
        for (const auto& direction : directions) {
            const Position sample{origin.x + reach * direction[0], origin.y + reach * direction[1], origin.z};
            Position at{};
            float heading{};
            if (!road_at(base, sample, at, heading) || distance_squared(at, caller) < 75.0f * 75.0f ||
                !outside_view(base, at, 9.0f) || !open_space(base, at)) continue;
            bool overlaps = false;
            for (unsigned i = 0; i < state.used; ++i) {
                const auto& existing = state.crews[i];
                if (existing.formation.stage != Stage::released && &existing != &crew &&
                    existing.formation.stage != Stage::vacant && distance_squared(at, existing.spawn) <= 22.0f * 22.0f)
                    overlaps = true;
            }
            if (overlaps) continue;
            crew.spawn = at;
            // 道路 lookup 通过 atan2f 直接返回弧度，两个创建器沿用同一单位。
            crew.heading = heading;
            return true;
        }
    }
    return false;
}

bool live_member(std::uintptr_t base, const Unit& member) {
    const auto& id = member.identity;
    return id.entity && valid_ped(base, id.handle) == id.entity && resolve_entity_ref(base, id.ref) == id.entity &&
        !guarded_ammo_vm<std::uint8_t>(base, is_player, id.ref.a, id.ref.b) &&
        !guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, id.ref.a, id.ref.b, 0u);
}

bool owned_car(std::uintptr_t base, const Crew& crew) {
    return !crew.vehicle_released && crew.car_entity && valid_entity(base, crew.car_handle, vehicle_kind) == crew.car_entity &&
        resolve_entity_ref(base, crew.car) == crew.car_entity;
}

int seat_index(unsigned member) { return static_cast<int>(member) - 1; }

bool in_seat(std::uintptr_t base, const Crew& crew, unsigned member) {
    const auto& id = crew.members[member].identity;
    const auto seat = guarded_ammo_vm<GameRef>(base, person_in_seat, crew.car.a, crew.car.b, seat_index(member));
    return !seat.empty() && resolve_entity_ref(base, seat) == id.entity && occupied_vehicle(base, id.ref) == crew.car_entity;
}

bool in_vehicle(std::uintptr_t base, GameRef ped) {
    return guarded_ammo_vm<std::uint8_t>(base, ::in_vehicle, ped.a, ped.b, 0u, 0u, 0u) != 0;
}

bool sample_active_defense(std::uintptr_t base, const Response& job, const Position& caller_at) {
    for (unsigned i = 0; i < state.confirmed_targets_count; ++i) {
        const auto& suspect = state.confirmed_targets[i];
        Position at{};
        if (valid_ped(base, suspect.handle) != suspect.entity || resolve_entity_ref(base, suspect.ref) != suspect.entity ||
            !read_position(suspect.entity, at) ||
            !dispatch_threat_in_scene(SceneActor::against_officer, caller_at, job.scene_position, at) ||
            guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, suspect.ref.a, suspect.ref.b, 0u) ||
            !guarded_ammo_vm<std::uint8_t>(base, in_combat, suspect.ref.a, suspect.ref.b, Cell{}, Cell{})) continue;
        const auto target = checked_target(base, suspect.ref, suspect.handle);
        if (!target) continue;
        for (unsigned j = 0; j < state.used; ++j) {
            const auto& crew = state.crews[j];
            if (!crew.formation.delivered || crew.formation.stage != Stage::on_scene) continue;
            for (const auto& member : crew.members) {
                if (member.released || !live_member(base, member)) continue;
                const auto& officer = member.identity;
                if (target == officer.entity && guarded_ammo_vm<std::uint8_t>(base, in_combat,
                    suspect.ref.a, suspect.ref.b, officer.ref.a, officer.ref.b)) return true;
                if (target == occupied_vehicle(base, officer.ref) && target != occupied_vehicle(base, suspect.ref))
                    return true;
            }
        }
    }
    return false;
}

bool active_scene_defense(std::uintptr_t base, const Response& job, const Position& caller_at) {
    if (!state.hybrid || !state.active || state.hostile || state.native_started != job.started ||
        !state.native_case.same(hud_case(job))) return false;
    __try {
        return sample_active_defense(base, job, caller_at);
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return false;
    }
}

bool ready_for_route(std::uintptr_t base, const Crew& crew, NativeReceipt& receipt, std::uint32_t now) {
    const auto& driver = crew.members[0].identity;
    return owned_car(base, crew) && live_member(base, crew.members[0]) && in_seat(base, crew, 0) &&
        receipt.observe(base, driver.entity, driver.ref, route_task, now) == Task::vacant;
}

void issue_route(std::uintptr_t base, Crew& crew, NativeReceipt& receipt, Position destination, bool retreat) {
    const auto& driver = crew.members[0].identity;
    const auto point = waypoint_detail::Vector{destination, 0}.cells();
    receipt.begin_submission(driver.ref);
    guarded_ammo_vm(base, drive_to_coord, driver.ref.a, driver.ref.b, crew.car.a, crew.car.b, point.a, point.b,
        cell(retreat ? 10.0f : 15.0f), 1u, 0u, retreat ? 1064983u : route_style, cell(8.0f), cell(-1.0f));
    receipt.capture(base, driver.entity, route_task);
}

bool released_task(std::uintptr_t base, Unit& member, NativeReceipt& receipt, std::uint32_t task_id, std::uint32_t now,
                   const Crew* vehicle = nullptr) {
    if (!receipt.attempted) return true;
    const auto& id = member.identity;
    bool retired{};
    if (!id.entity || valid_ped(base, id.handle, &retired) != id.entity || resolve_entity_ref(base, id.ref) != id.entity)
        return retired;
    const auto seen = receipt.observe(base, id.entity, id.ref, task_id, now);
    if (seen == Task::owned_finished || seen == Task::verified_empty || seen == Task::retired) return true;
    if (!receipt.submission.task || (seen != Task::owned_active && seen != Task::foreign)) return false;
    const auto cancel = seen == Task::owned_active && receipt.matches_active(base, id.entity, task_id);
    enum class Slot { unknown, absent, present, removed };
    const auto find_slot = [&](std::uintptr_t manager, unsigned count, const GameEntry& remove) {
        if (!manager || count > 6) return Slot::unknown;
        bool readable = true;
        for (unsigned i = 0; i < count; ++i) {
            std::uintptr_t task{};
            const auto slot = manager + 0x20 + sizeof(void*) * i;
            if (!read_game_value(slot, task)) { readable = false; continue; }
            if (task != receipt.submission.task) continue;
            if (!cancel || !receipt.matches_active(base, id.entity, task_id)) return Slot::present;
            checked_function<void (*)(std::uintptr_t, unsigned)>(base, remove.rva)(manager, i);
            return read_game_value(slot, task) && task != receipt.submission.task ? Slot::removed : Slot::unknown;
        }
        return readable ? Slot::absent : Slot::unknown;
    };
    auto vehicle_slot = vehicle ? Slot::unknown : Slot::absent;
    if (vehicle && owned_car(base, *vehicle)) {
        const auto part = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, vehicle_task_component.rva)(
            vehicle->car_handle);
        std::uintptr_t manager{};
        unsigned count{};
        if (!part || (read_game_value(part + 0x78, manager) && !manager)) vehicle_slot = Slot::absent;
        else if (manager && read_game_value(manager + 0x50, count))
            vehicle_slot = find_slot(manager, count, vehicle_task_cancel_slot);
        if (vehicle_slot == Slot::removed) return false;
    } else if (vehicle) {
        bool vehicle_retired{};
        valid_entity(base, vehicle->car_handle, vehicle_kind, &vehicle_retired);
        if (vehicle_retired) vehicle_slot = Slot::absent;
    }
    const auto part = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, ped_task_component.rva)(id.handle);
    std::uintptr_t manager{}, table{}, setter{};
    auto ped_slot = Slot::unknown;
    if (part && read_game_value(part + 0x650, manager) && manager && read_game_value(manager, table) && table &&
        read_game_value(table + 0x40, setter) && (setter == base + ped_task_set.rva || setter == base + ped_task_set_guarded.rva))
        ped_slot = find_slot(manager, 6, ped_task_cancel_slot);
    // 原生替换任务时只核对旧指针已经离开相关槽，不干预接管的新任务。
    return seen == Task::foreign && ped_slot == Slot::absent && vehicle_slot == Slot::absent;
}

void enter_with_task(std::uintptr_t base, Crew& crew, unsigned i, std::uint32_t now) {
    auto& member = crew.members[i];
    const auto& ped = member.identity;
    if (member.enter.attempted || !owned_car(base, crew) || !live_member(base, member) ||
        in_vehicle(base, ped.ref) || !guarded_ammo_vm<GameRef>(base, person_in_seat, crew.car.a, crew.car.b, seat_index(i)).empty() ||
        member.enter.observe(base, ped.entity, ped.ref, police_dismiss_v11::enter_task_id, now) != Task::vacant) return;
    member.enter.begin_submission(ped.ref);
    guarded_ammo_vm(base, police_dismiss_v11::enter_vehicle, ped.ref.a, ped.ref.b, crew.car.a, crew.car.b, 20000,
        seat_index(i), cell(i ? 2.0f : 1.0f), 1u);
    member.enter.capture(base, ped.entity, police_dismiss_v11::enter_task_id);
}

void exit_with_task(std::uintptr_t base, Crew& crew, unsigned i, std::uint32_t now) {
    auto& member = crew.members[i];
    const auto& ped = member.identity;
    if (!owned_car(base, crew) || !live_member(base, member) || !in_seat(base, crew, i) ||
        !(guarded_ammo_vm<float>(base, entity_speed, crew.car.a, crew.car.b) <= safe_exit_speed)) return;
    const auto status = member.exit.observe(base, ped.entity, ped.ref, exit_task_id, now);
    if (status == Task::owned_finished || status == Task::verified_empty) member.exit = {};
    if (member.exit.attempted || member.exit.observe(base, ped.entity, ped.ref, exit_task_id, now) != Task::vacant)
        return;
    member.exit.begin_submission(ped.ref);
    guarded_ammo_vm(base, leave_vehicle_task, ped.ref.a, ped.ref.b, 0u, 0u);
    member.exit.capture(base, ped.entity, exit_task_id);
}

void begin_retreat(Crew& crew, std::uint32_t now) {
    if (crew.formation.stage == Stage::departing || crew.formation.stage == Stage::released) return;
    crew.withdrawal_on_road = crew.formation.confirmed;
    crew.force_release = !crew.formation.confirmed;
    crew.departing = now;
    crew.formation.withdraw();
    crew.progress.update(ProgressStage::withdrawing);
}

void fail_assembly(Crew& crew, std::uint32_t now) {
    crew.progress.failed = true;
    begin_retreat(crew, now);
}

void relocate_blocked_member(std::uintptr_t base, Unit& member, unsigned adapter, std::uint32_t now) {
    if (adapter != 3) { member.blocked = false; return; }
    if (!member.blocked) {
        member.blocked = true;
        member.blocked_at = now;
    }
    if (!should_relocate(adapter, now, member.blocked_at)) return;
    // 适配器阶段 3 尚未提交创建，释放票据后可尝试其它候选位置。
    if (officers::release(base, member.ticket) == 1) {
        member.ticket = 0;
        member.blocked = false;
    }
}

void update_assembly(std::uintptr_t base, Crew& crew, std::uint32_t now, bool& create_budget) {
    if (crew.omitted || now - crew.started >= assembly_ms || !may_help(base)) {
        fail_assembly(crew, now);
        return;
    }
    unsigned available = 0;
    bool pending_ped = false;
    for (unsigned i = 0; i < seats; ++i) {
        auto& member = crew.members[i];
        if (member.identity.handle) {
            if (!live_member(base, member)) { fail_assembly(crew, now); return; }
            ++available;
            continue;
        }
        Position staging{};
        if (!member.ticket && create_budget && choose_pedestrian_site(base, crew, i, member, staging)) {
            member.ticket = officers::request(base, staging.x, staging.y, staging.z, crew.heading);
            if (member.ticket) member.staging = staging;
            create_budget = false;
        }
        if (!member.ticket) continue;
        const auto before = officers::progress_stage(member.ticket);
        std::uint32_t handle{};
        const auto progress = officers::poll(base, member.ticket, handle);
        const auto after = officers::progress_stage(member.ticket);
        const auto adapter = after ? after : before;
        if (progress < 0) {
            crew.progress.update(ProgressStage::pedestrian_adapter, adapter);
            fail_assembly(crew, now);
            return;
        }
        if (!progress) {
            if (!pending_ped) crew.progress.update(ProgressStage::pedestrian_adapter, adapter);
            relocate_blocked_member(base, member, adapter, now);
            pending_ped = true;
            continue;
        }
        Suspect ped{};
        // 创建适配器的成功回执已核枪械和实弹，枪还在枪套时也允许入座。
        if (!handle || !ped_identity(base, valid_ped(base, handle), ped) || ped.handle != handle ||
            !regular_officer(base, ped.ref)) {
            crew.progress.update(ProgressStage::pedestrian_adapter, adapter);
            fail_assembly(crew, now);
            return;
        }
        member.identity = {ped.entity, ped.ref, ped.handle};
        ++available;
    }
    if (available != seats && !pending_ped) crew.progress.update(ProgressStage::pedestrian_site);
    if (!crew.ticket && available == seats) crew.progress.update(ProgressStage::vehicle_site, 2);
    if (!crew.ticket && create_budget && outside_view(base, crew.spawn, 9.0f) && open_space(base, crew.spawn)) {
        crew.ticket = vehicles::request(base, crew.spawn.x, crew.spawn.y, crew.spawn.z, crew.heading);
        create_budget = false;
    }
    if (!crew.ticket) return;
    if (!crew.car_handle) {
        const auto before = vehicles::progress_stage(base, crew.ticket);
        std::uint32_t handle{};
        const auto progress = vehicles::poll(base, crew.ticket, handle);
        const auto after = vehicles::progress_stage(base, crew.ticket);
        const auto adapter = after ? after : before;
        if (progress < 0) {
            crew.progress.update(ProgressStage::vehicle_adapter, adapter);
            fail_assembly(crew, now);
            return;
        }
        if (!progress) {
            if (available == seats) crew.progress.update(ProgressStage::vehicle_adapter, adapter);
            return;
        }
        crew.car_handle = handle;
        crew.car_entity = valid_entity(base, handle, vehicle_kind);
        if (crew.car_entity) crew.car = wardrobe_v22::ref_of(base, crew.car_entity);
    }
    if (!owned_car(base, crew)) {
        crew.progress.update(ProgressStage::vehicle_adapter, 6);
        fail_assembly(crew, now);
        return;
    }
    if (available != seats) return;
    Position car_at{};
    crew.progress.update(ProgressStage::seating);
    if (!read_position(crew.car_entity, car_at)) return;
    if (!crew.route.attempted && (distance_squared(car_at, crew.spawn) > 36.0f || !outside_view(base, car_at, 9.0f))) {
        fail_assembly(crew, now);
        return;
    }
    unsigned mask{};
    std::uint32_t handles[seats]{};
    for (unsigned i = 0; i < seats; ++i) {
        auto& member = crew.members[i];
        const auto ped = member.identity.ref;
        Position at{};
        if (!member.seated_once && !in_vehicle(base, ped) && read_position(member.identity.entity, at) &&
            distance_squared(at, car_at) <= 196.0f && outside_view(base, at, 3.0f) &&
            guarded_ammo_vm<GameRef>(base, person_in_seat, crew.car.a, crew.car.b, seat_index(i)).empty()) {
            member.seated_once = true;
            guarded_ammo_vm(base, seat_warp, ped.a, ped.b, crew.car.a, crew.car.b, seat_index(i));
        }
        if (in_seat(base, crew, i)) {
            mask |= 1u << i;
            handles[i] = member.identity.handle;
        }
    }
    crew.loaded = mask == all_seats && distinct_members(handles);
    crew.progress.seat_mask = static_cast<std::uint8_t>(mask);
    if (!crew.loaded || !crew.launch_permitted) {
        crew.progress.update(crew.loaded ? ProgressStage::waiting_peer : ProgressStage::seating);
        return;
    }
    if (!crew.route.attempted && ready_for_route(base, crew, crew.route, now)) {
        crew.route_origin = car_at;
        issue_route(base, crew, crew.route, crew.destination, false);
    }
    const auto& driver = crew.members[0].identity;
    const auto task = crew.route.observe(base, driver.entity, driver.ref, route_task, now);
    if (task != Task::owned_active) {
        crew.progress.update(ProgressStage::drive_task, static_cast<unsigned>(task));
        return;
    }
    const auto speed = guarded_ammo_vm<float>(base, entity_speed, crew.car.a, crew.car.b);
    if (!(distance_squared(car_at, crew.route_origin) >= 4.0f) || !std::isfinite(speed) || speed < 0.8f) {
        crew.progress.update(ProgressStage::motion);
        return;
    }
    if (crew.formation.confirm(mask, true)) {
        crew.started = now;
        crew.progress.update(ProgressStage::waiting_peer);
    }
}

bool same_threat(Suspect first, Suspect second) {
    return first.entity == second.entity && first.handle == second.handle && same_ref(first.ref, second.ref);
}

bool known_threat(const Suspect& suspect) {
    for (unsigned i = 0; i < state.confirmed_targets_count; ++i)
        if (same_threat(state.confirmed_targets[i], suspect)) return true;
    return false;
}

void bind_attacker(const Suspect& suspect) {
    if (!known_threat(suspect) && state.confirmed_targets_count < max_scene_threats)
        state.confirmed_targets[state.confirmed_targets_count++] = suspect;
}

SceneActor threat_state(std::uintptr_t base, const Suspect& suspect, const IncidentRoster& roster, SceneContacts& contacts) {
    bool retired{};
    if (!suspect.entity || suspect.ref.empty() || valid_ped(base, suspect.handle, &retired) != suspect.entity ||
        resolve_entity_ref(base, suspect.ref) != suspect.entity) return retired ? SceneActor::idle : SceneActor::unknown;
    if (scene_actor_excluded(base, roster, suspect)) return SceneActor::idle;
    const auto& caller = state.tracking.caller;
    const auto caller_car = occupied_vehicle(base, caller.ped);
    if (attacking(base, caller, suspect, caller_car)) {
        bind_attacker(suspect);
        return SceneActor::against_player;
    }
    const auto observed = inspect_scene_actor(base, caller, roster, contacts, suspect, caller_car);
    return observed == SceneActor::against_officer && !known_threat(suspect) ? SceneActor::other_target : observed;
}

struct Threats {
    Suspect actors[max_scene_threats]{};
    unsigned count{};

    void add(Suspect actor) {
        for (unsigned i = 0; i < count; ++i)
            if (actors[i].handle == actor.handle) return;
        if (count < max_scene_threats) actors[count++] = actor;
    }
};

IncidentRoster known_members() {
    IncidentRoster roster{};
    for (unsigned i = 0; i < state.used; ++i) {
        for (const auto& member : state.crews[i].members) {
            if (member.identity.entity && !member.released) roster.add(member.identity);
        }
    }
    return roster;
}

Threats current_threats(std::uintptr_t base, std::uint32_t now, const IncidentRoster& roster, SceneContacts& contacts) {
    auto& job = state.tracking;
    sample_scene_officers(base, job, roster, contacts, true);
    SceneReadback reads{};
    Position caller_at{};
    const auto located = read_position(job.caller.entity, caller_at);
    job.sampled = now;
    const auto scan = scan_scene(base, job, roster, contacts, reads, located ? &caller_at : nullptr);
    last_scene_evidence.store(reads.pack(scan), std::memory_order_relaxed);
    Threats threats{};
    if (!located) return threats;
    for (unsigned i = 0; i < job.threat_count; ++i) {
        auto actor = job.threats[i];
        if (read_position(actor.entity, actor.position) &&
            distance_squared(actor.position, caller_at) <= scan_radius * scan_radius &&
            distance_squared(actor.position, job.scene_position) <= scan_radius * scan_radius &&
            scene_attack(threat_state(base, actor, roster, contacts))) threats.add(actor);
    }
    return threats;
}

void combat_order(std::uintptr_t base, Unit& member, const Threats& threats, unsigned slot, unsigned squad,
                  std::uint32_t now, const IncidentRoster& roster, SceneContacts& contacts) {
    const auto& id = member.identity;
    if (!live_member(base, member) || in_vehicle(base, id.ref) || !may_help(base)) return;
    if (member.combat.attempted) {
        const auto status = member.combat.observe(base, id.entity, id.ref, combat_task_id, now);
        const auto scene = threat_state(base, member.opponent, roster, contacts);
        if ((scene_attack(scene) || scene == SceneActor::unknown) &&
            (status == Task::owned_active || status == Task::owned_pending)) return;
        if (!released_task(base, member, member.combat, combat_task_id, now)) return;
        member.combat = {};
        member.opponent = {};
    }
    if (!threats.count || (member.last_combat && now - member.last_combat < combat_retry_ms) ||
        guarded_ammo_vm<std::uint8_t>(base, in_combat, id.ref.a, id.ref.b, Cell{}, Cell{}) ||
        member.combat.observe(base, id.entity, id.ref, combat_task_id, now) != Task::vacant) return;
    const auto& target = threats.actors[target_index(slot, squad, state.wave, threats.count)];
    if (!scene_attack(threat_state(base, target, roster, contacts))) return;
    member.opponent = target;
    member.last_combat = now;
    member.combat.begin_submission(id.ref);
    guarded_ammo_vm(base, combat_task, id.ref.a, id.ref.b, target.ref.a, target.ref.b, 128u, 0, -1, aggressive_response);
    member.combat.capture(base, id.entity, combat_task_id);
}

void update_response(std::uintptr_t base, Crew& crew, const Threats& threats, unsigned squad, std::uint32_t now,
                     const IncidentRoster& roster, SceneContacts& contacts) {
    if (crew.formation.stage == Stage::driving) {
        if (!owned_car(base, crew) || !live_member(base, crew.members[0]) || now - crew.started >= approach_ms) {
            begin_retreat(crew, now);
            return;
        }
        const auto at = ped_position(crew.car_entity);
        const auto speed = guarded_ammo_vm<float>(base, entity_speed, crew.car.a, crew.car.b);
        const auto close = valid_position(at) && distance_squared(at, crew.destination) <= 196.0f &&
            distance_squared(at, state.tracking.scene_position) <= arrival_radius * arrival_radius;
        const auto stopped = speed >= 0.0f && speed <= safe_exit_speed;
        if (close && stopped) crew.formation.arrive(close, stopped,
            released_task(base, crew.members[0], crew.route, route_task, now, &crew));
        return;
    }
    if (crew.formation.stage != Stage::on_scene) return;
    for (unsigned i = 0; i < seats; ++i) {
        auto& member = crew.members[i];
        if (!live_member(base, member)) continue;
        if (in_vehicle(base, member.identity.ref)) exit_with_task(base, crew, i, now);
        else combat_order(base, member, threats, i, squad, now, roster, contacts);
    }
}

bool defer_cleanup(std::uint64_t ticket, bool vehicle) {
    AdapterCleanup* available = nullptr;
    for (auto& entry : adapter_cleanups) {
        if (entry.ticket == ticket && entry.vehicle == vehicle) return true;
        if (!entry.ticket && !available) available = &entry;
    }
    if (!available) return false;
    *available = {ticket, state.native_token, vehicle};
    return true;
}

bool officer_cleanup_isolated(std::uintptr_t base, std::uint64_t ticket) {
    const auto slot = officers::slot_for(ticket);
    if (slot < 0 || officers::current_base != base || officers::spawns[slot].ticket != ticket ||
        officers::spawns[slot].phase != officers::Phase::retiring) return false;
    const auto receipt = officers::read_receipt(slot);
    return receipt.ticket == ticket && receipt.conflict;
}

void advance_adapter_cleanups(std::uintptr_t base) {
    for (auto& entry : adapter_cleanups) {
        if (!entry.ticket) continue;
        const auto released = entry.vehicle ? vehicles::cancel(base, entry.ticket) :
            officers::release(base, entry.ticket) == 1;
        const auto isolated = !released && (entry.vehicle ?
            vehicles::snapshot(base, entry.ticket).phase == vehicles::Phase::quarantined :
            officer_cleanup_isolated(base, entry.ticket));
        if (isolated && entry.native_token && entry.native_token == state.native_token) {
            state.cleanup_isolated = true;
            if (state.closed) dismissal.phase = Dismissal::partial;
        }
        if (released || isolated) entry = {};
    }
}

bool transfer_member(std::uintptr_t base, Unit& member, bool dispatched, bool allow_defer) {
    if (!member.ticket || member.released) return true;
    if (dispatched) {
        member.released = officers::handoff(base, member.ticket);
        return member.released;
    }
    if (!allow_defer && member.identity.handle && live_member(base, member)) {
        Position at{};
        if (!read_position(member.identity.entity, at) || !outside_view(base, at, 3.0f)) return false;
    }
    const auto result = officers::release(base, member.ticket);
    member.released = result == 1 || (allow_defer && (result == 0 ?
        defer_cleanup(member.ticket, false) : officer_cleanup_isolated(base, member.ticket)));
    member.readback_failed = result < 0;
    return member.released;
}

bool transfer_car(std::uintptr_t base, Crew& crew, bool allow_defer) {
    if (!crew.ticket || crew.vehicle_released) return true;
    if (!allow_defer && !crew.formation.delivered && owned_car(base, crew)) {
        Position at{};
        if (!read_position(crew.car_entity, at) || !outside_view(base, at, 6.0f)) return false;
    }
    crew.vehicle_released = crew.formation.delivered ? vehicles::release(base, crew.car_handle) : vehicles::cancel(base, crew.ticket);
    if (!crew.vehicle_released && allow_defer) {
        const auto phase = vehicles::snapshot(base, crew.ticket).phase;
        if (phase == vehicles::Phase::rollback) crew.vehicle_released = defer_cleanup(crew.ticket, true);
        if (phase == vehicles::Phase::quarantined) {
            crew.vehicle_released = true;
            crew.retreat_partial = true;
        }
    }
    return crew.vehicle_released;
}

bool wrap_crew(std::uintptr_t base, Crew& crew, std::uint32_t now) {
    bool released = true;
    bool ordered = crew.route.attempted || crew.return_route.attempted;
    for (const auto& member : crew.members)
        ordered = ordered || member.seated_once || member.enter.attempted || member.exit.attempted ||
            member.combat.attempted || member.walk.attempted;
    const auto allow_defer = can_delegate_cleanup(state.hybrid, crew.formation.delivered, ordered);
    auto& driver = crew.members[0];
    if (!released_task(base, driver, crew.route, route_task, now, &crew) ||
        !released_task(base, driver, crew.return_route, route_task, now, &crew)) released = false;
    for (unsigned i = 0; i < seats; ++i) {
        auto& member = crew.members[i];
        if (!crew.formation.delivered && owned_car(base, crew) && live_member(base, member) && in_seat(base, crew, i)) {
            exit_with_task(base, crew, i, now);
            released = false;
            continue;
        }
        const auto stopped_combat = released_task(base, member, member.combat, combat_task_id, now);
        const auto stopped_enter = released_task(base, member, member.enter, police_dismiss_v11::enter_task_id, now);
        const auto stopped_exit = released_task(base, member, member.exit, exit_task_id, now);
        const auto stopped_walk = released_task(base, member, member.walk, police_dismiss_v11::walk_task_id, now);
        if (!(stopped_combat && stopped_enter && stopped_exit && stopped_walk)) { released = false; continue; }
        if (!transfer_member(base, member, crew.formation.delivered, allow_defer)) released = false;
        if (member.readback_failed) crew.retreat_partial = true;
    }
    if (!released || !transfer_car(base, crew, allow_defer)) return false;
    crew.formation.stage = Stage::released;
    crew.progress.update(ProgressStage::released);
    return true;
}

void update_foot_retreat(std::uintptr_t base, Crew& crew, std::uint32_t now) {
    using namespace police_dismiss_v11;
    crew.road_target = crew.road_done = crew.foot_done = crew.foot_target = 0;
    for (unsigned i = 0; i < seats; ++i) {
        auto& member = crew.members[i];
        if (member.departed) ++crew.foot_done;
        if (!live_member(base, member)) continue;
        ++crew.foot_target;
        if (member.departed) continue;
        const auto& id = member.identity;
        if (!released_task(base, member, member.combat, combat_task_id, now) ||
            !released_task(base, member, member.enter, enter_task_id, now)) continue;
        if (in_vehicle(base, id.ref)) { exit_with_task(base, crew, i, now); continue; }
        if (!member.foot_goal_known) {
            Point destination{};
            const auto origin = departure_point(state.tracking.scene_position);
            if (!native_destination(base, origin, point_of(id.entity), Mode::foot, destination)) continue;
            member.foot_goal = {destination.x, destination.y, destination.z};
            member.foot_goal_known = true;
        }
        const auto movement = member.walk.observe(base, id.entity, id.ref, walk_task_id, now);
        if (movement == Task::vacant) {
            const auto point = waypoint_detail::Vector{member.foot_goal, 0}.cells();
            member.walk.begin_submission(id.ref);
            guarded_ammo_vm(base, walk_to, id.ref.a, id.ref.b, point.a, point.b, cell(1.0f),
                Cell{}, Cell{}, 0u, 0x00104083u, cell(-1.0f));
            member.walk.capture(base, id.entity, walk_task_id);
        }
        const auto at = ped_position(id.entity);
        if (valid_position(at) && distance_squared(at, state.tracking.scene_position) > 65.0f * 65.0f &&
            movement == Task::owned_finished) {
            member.departed = true;
            ++crew.foot_done;
        }
    }
    if (crew.foot_target == crew.foot_done) crew.force_release = true;
}

void update_road_retreat(std::uintptr_t base, Crew& crew, std::uint32_t now) {
    using namespace police_dismiss_v11;
    if (!owned_car(base, crew) || !live_member(base, crew.members[0])) {
        crew.withdrawal_on_road = false;
        return;
    }
    unsigned living{}, aboard{};
    for (unsigned i = 0; i < seats; ++i) {
        auto& member = crew.members[i];
        if (!live_member(base, member)) continue;
        ++living;
        if (!released_task(base, member, member.combat, combat_task_id, now)) continue;
        if (in_seat(base, crew, i)) ++aboard;
        else enter_with_task(base, crew, i, now);
    }
    crew.road_target = living;
    if (aboard != living) {
        if (now - crew.departing >= boarding_ms) crew.withdrawal_on_road = false;
        return;
    }
    if (!crew.return_route.attempted && ready_for_route(base, crew, crew.return_route, now))
        issue_route(base, crew, crew.return_route, crew.spawn, true);
    const auto& driver = crew.members[0].identity;
    const auto movement = crew.return_route.observe(base, driver.entity, driver.ref, route_task, now);
    const auto at = ped_position(crew.car_entity);
    if (valid_position(at) && distance_squared(at, state.tracking.scene_position) > 65.0f * 65.0f &&
        distance_squared(at, crew.spawn) <= 196.0f && movement == Task::owned_finished) {
        crew.road_done = living;
        crew.force_release = true;
    }
}

void update_retreat(std::uintptr_t base, Crew& crew, std::uint32_t now) {
    if (crew.formation.stage != Stage::departing) return;
    if (!crew.force_release && (!same_caller(base) || now - crew.departing >= withdrawal_ms)) {
        crew.retreat_partial = crew.formation.confirmed;
        crew.force_release = true;
    }
    if (!crew.force_release) {
        if (!released_task(base, crew.members[0], crew.route, route_task, now, &crew)) return;
        if (crew.withdrawal_on_road) update_road_retreat(base, crew, now);
        else if (released_task(base, crew.members[0], crew.return_route, route_task, now, &crew))
            update_foot_retreat(base, crew, now);
    }
    if (crew.force_release) {
        crew.progress.update(ProgressStage::releasing);
        wrap_crew(base, crew, now);
    }
}

void begin_wave(std::uintptr_t base, std::uint32_t now, bool manual) {
    const auto source = manual ? BatchSource::manual : BatchSource::initial;
    batch.begin(source, BatchPhase::awaiting_readback, now);
    const auto rapid_source = manual ? rapid::Source::manual : rapid::Source::initial;
    rapid_response.begin(batch.serial, rapid_source, rapid::Tier::first, rapid::Phase::tracking, now);
    state.progress_serial = batch.serial;
    state.first = state.used;
    state.wave_crews = crews_per_wave;
    state.wave_failure = direct_wave_incomplete;
    ++state.wave;
    for (unsigned i = 0; i < crews_per_wave; ++i) {
        auto& crew = state.crews[state.used];
        crew = {};
        crew.started = now;
        crew.destination = state.destination;
        crew.wave = state.wave;
        crew.progress.update(ProgressStage::road);
        crew.omitted = !spawn_position(base, crew);
        if (crew.omitted) {
            state.wave_failure = direct_no_road;
            crew.progress.failed = true;
        } else crew.progress.update(ProgressStage::pedestrian_site);
        crew.formation.stage = crew.omitted ? Stage::released : Stage::assembling;
        ++state.used;
    }
}

void close_scene(std::uint32_t now, bool hide) {
    if (!state.active && !state.closing) return;
    state.active = false;
    last_can_top_up.store(false, std::memory_order_relaxed);
    if (!state.closing) state.closing_at = now;
    state.closing = true;
    state.hidden = state.hidden || hide;
    for (unsigned i = 0; i < state.used; ++i) begin_retreat(state.crews[i], now);
}

bool still_driving_full(std::uintptr_t base, Crew& crew, std::uint32_t now) {
    if (crew.formation.stage != Stage::driving || !owned_car(base, crew) ||
        guarded_ammo_vm<std::uint8_t>(base, entity_dead, crew.car.a, crew.car.b)) return false;
    for (unsigned i = 0; i < seats; ++i)
        if (!live_member(base, crew.members[i]) || !in_seat(base, crew, i)) return false;
    const auto& driver = crew.members[0].identity;
    return crew.route.observe(base, driver.entity, driver.ref, route_task, now) == Task::owned_active;
}

bool distinct_crews(const Crew& first, const Crew& second) {
    if (first.car_handle == second.car_handle) return false;
    for (const auto& left : first.members)
        for (const auto& right : second.members)
            if (left.identity.handle == right.identity.handle) return false;
    return true;
}

void confirm_wave(std::uintptr_t base, std::uint32_t now) {
    auto& receipt = rapid_response.receipt;
    if (!receipt.running()) return;
    unsigned confirmed{};
    bool failed = state.closing;
    for (unsigned i = state.first; i < state.first + state.wave_crews; ++i) {
        auto& crew = state.crews[i];
        if (crew.formation.confirmed && still_driving_full(base, crew, now)) ++confirmed;
        else if (crew.formation.stage != Stage::assembling) {
            if (crew.formation.stage == Stage::driving && !state.closing) crew.progress.failed = true;
            failed = true;
        }
    }
    if (full_wave(confirmed) && !distinct_crews(state.crews[state.first], state.crews[state.first + 1])) {
        state.crews[state.first].progress.failed = true;
        state.crews[state.first + 1].progress.failed = true;
        failed = true;
    }
    if (failed) {
        for (unsigned i = state.first; i < state.first + state.wave_crews; ++i) {
            auto& crew = state.crews[i];
            if (!state.closing && !crew.progress.failed) crew.progress.peer_stopped = true;
            begin_retreat(crew, now);
        }
        receipt.phase = rapid::Phase::unconfirmed;
        batch.phase = BatchPhase::unconfirmed;
    } else if (full_wave(confirmed)) {
        for (unsigned i = state.first; i < state.first + state.wave_crews; ++i) {
            auto& crew = state.crews[i];
            crew.formation.confirm_wave(confirmed);
            crew.progress.update(ProgressStage::dispatched);
        }
        receipt.observed.patrol = crews_per_wave;
        receipt.phase = rapid::Phase::complete;
        batch.total = batch.regular = crews_per_wave * seats;
        batch.phase = BatchPhase::assigned;
    }
}

void publish_retreat() {
    if (!state.closing) return;
    unsigned awaiting = 0;
    bool partial = state.cleanup_isolated;
    dismissal.road_target = dismissal.foot_target = dismissal.road_done = dismissal.foot_done = 0;
    for (unsigned i = 0; i < state.used; ++i) {
        const auto& crew = state.crews[i];
        partial = partial || crew.retreat_partial;
        dismissal.road_target += crew.road_target;
        dismissal.road_done += crew.road_done;
        dismissal.foot_target += crew.foot_target;
        dismissal.foot_done += crew.foot_done;
        if (crew.formation.stage == Stage::departing) {
            for (const auto& member : crew.members) awaiting += member.ticket && !member.released;
            awaiting += crew.ticket && !crew.vehicle_released;
        }
    }
    dismissal.unconfirmed = awaiting;
    dismissal.dispatch_stopped = true;
    if (awaiting) {
        last_hostility.fetch_or(late_monitoring_flag, std::memory_order_relaxed);
        dismissal.phase = Dismissal::running;
        return;
    }
    last_hostility.fetch_and(~late_monitoring_flag, std::memory_order_relaxed);
    state.closing = false;
    state.closed = true;
    const auto slated = dismissal.road_target + dismissal.foot_target;
    dismissal.phase = !partial && slated == dismissal.road_done + dismissal.foot_done ? Dismissal::departed : Dismissal::partial;
}

Result publish_scene(std::uintptr_t base, const Threats& threats, std::uint32_t now, const IncidentRoster& roster,
                     SceneContacts& contacts) {
    unsigned dispatched_units{}, dispatched_cars{}, on_scene{}, on_scene_cars{}, on_foot{}, fighting{}, dead{};
    bool driving = false;
    for (unsigned i = 0; i < state.used; ++i) {
        const auto& crew = state.crews[i];
        if (!crew.formation.delivered) continue;
        ++dispatched_cars;
        dispatched_units += seats;
        if (crew.formation.stage == Stage::driving) driving = true;
        if (crew.formation.stage == Stage::on_scene) ++on_scene_cars;
        for (const auto& member : crew.members) {
            const auto& id = member.identity;
            if (!live_member(base, member)) {
                if (id.entity && valid_ped(base, id.handle) == id.entity && resolve_entity_ref(base, id.ref) == id.entity &&
                    guarded_ammo_vm<std::uint8_t>(base, entity_dead, id.ref.a, id.ref.b)) ++dead;
                continue;
            }
            Position at{};
            if (crew.formation.stage != Stage::on_scene || !read_position(id.entity, at) ||
                distance_squared(at, state.tracking.scene_position) > arrival_radius * arrival_radius) continue;
            ++on_scene;
            if (in_vehicle(base, id.ref)) continue;
            ++on_foot;
            if (member.opponent.entity && checked_target(base, id.ref, id.handle) == member.opponent.entity &&
                scene_attack(threat_state(base, member.opponent, roster, contacts)) &&
                guarded_ammo_vm<std::uint8_t>(base, in_combat, id.ref.a, id.ref.b,
                    member.opponent.ref.a, member.opponent.ref.b)) ++fighting;
        }
    }
    const auto can_add = state.active && !rapid_response.receipt.running() && state.used + crews_per_wave <= scene_crews &&
        threats.count && may_help(base);
    last_can_top_up.store(can_add, std::memory_order_relaxed);
    const auto units = dispatched_units | dispatched_cars << 8 | on_scene << 16 | fighting << 24;
    last_unit_counts.store(units, std::memory_order_relaxed);
    last_crew_counts.store(dispatched_cars | on_scene_cars << 8 | on_foot << 16 | fighting << 24, std::memory_order_relaxed);
    const auto reinforcement = rapid_response.receipt.running() && rapid_response.receipt.source == rapid::Source::manual;
    const auto phase = state.hostile ? HudPhase::unconfirmed : reinforcement ? HudPhase::reinforcement :
        fighting ? HudPhase::engaging : on_scene ? HudPhase::on_scene : driving ? HudPhase::traveling : HudPhase::waiting;
    const auto flags = 0x89u | static_cast<unsigned>(phase) << 4;
    const auto packet = std::uint64_t(dispatched_units) | std::uint64_t(on_scene) << 8 | std::uint64_t(fighting) << 16 |
        std::uint64_t(dead) << 24 | std::uint64_t(dispatched_units) << 32 | std::uint64_t(flags) << 56;
    publish_retreat();
    last_police_hud.store(state.active || (state.closing && !state.hidden) ? packet : 0, std::memory_order_release);
    if (state.hostile) return diagnose_direct(responders_hostile, state.hidden || state.closed ? ready : on_scene ? arrived : accepted);
    if (state.closed) return diagnose_direct(dismissal.phase == Dismissal::partial ? direct_retreat_partial : dismissal_observed, ready);
    if (state.closing) return diagnose_direct(direct_retreat, state.hidden ? ready : on_scene ? arrived : accepted);
    if (on_scene) return diagnose_direct(fighting ? engagement_observed : officer_present, arrived);
    if (driving) return diagnose_direct(direct_road_confirmed, police_v24::driving);
    const auto no_units = !rapid_response.receipt.running() && !dispatched_cars;
    if (state.active && no_units && !state.closing) {
        close_scene(now, true);
        last_police_hud.store(0, std::memory_order_release);
        publish_retreat();
        return diagnose_direct(state.wave_failure, no_unit);
    }
    return diagnose_direct(dispatched_cars ? responders_assigned : direct_assembling,
        dispatched_cars ? accepted : verifying);
}

void authorize_wave_launch(std::uint32_t now) {
    if (!state.wave_crews || !rapid_response.receipt.running()) return;
    unsigned loaded{};
    bool failed = false;
    for (unsigned i = state.first; i < state.first + state.wave_crews; ++i) {
        const auto& crew = state.crews[i];
        loaded += crew.loaded;
        failed = failed || crew.formation.stage == Stage::departing || crew.formation.stage == Stage::released;
    }
    if (!full_wave(loaded) && !failed) return;
    for (unsigned i = state.first; i < state.first + state.wave_crews; ++i) {
        auto& crew = state.crews[i];
        if (failed) {
            if (!state.closing && !crew.progress.failed) crew.progress.peer_stopped = true;
            begin_retreat(crew, now);
        }
        else crew.launch_permitted = true;
    }
}

Progress read_progress(const Crew& crew) {
    auto progress = crew.progress;
    for (const auto& member : crew.members) {
        if (member.ticket) ++progress.requested;
        if (member.identity.handle) ++progress.ready;
    }
    return progress;
}

void publish_progress() {
    if (state.wave_crews != crews_per_wave || state.progress_serial != batch.serial) return;
    last_progress.store(pack_progress(read_progress(state.crews[state.first]),
        read_progress(state.crews[state.first + 1])), std::memory_order_release);
}

void refuse_manual(rapid::Tier tier, std::uint32_t now, ManualReason reason, bool full = false) {
    batch.begin(BatchSource::manual, full ? BatchPhase::at_limit : BatchPhase::refused, now);
    rapid_response.begin(batch.serial, rapid::Source::manual, tier,
        full ? rapid::Phase::at_limit : rapid::Phase::unconfirmed, now);
    manual_direct(reason);
    last_progress.store(0, std::memory_order_release);
}

void initialize_scene(const ResourcePlayer& caller, const Suspect& suspect, Position scene, Position destination,
                      std::uint32_t now, bool hybrid) {
    state = empty_scene;
    state.active = true;
    state.hybrid = hybrid;
    state.destination = destination;
    state.sampled = now;
    state.tracking.suspect = suspect;
    state.tracking.caller = caller;
    state.tracking.scene_position = scene;
    state.tracking.started = now;
    state.tracking.threats[0] = suspect;
    state.tracking.threat_count = 1;
    bind_attacker(suspect);
    dismissal = {};
    last_manual_reason.store(ManualReason::none, std::memory_order_relaxed);
    last_hostility.store(0, std::memory_order_relaxed);
    last_scene_evidence.store(0, std::memory_order_relaxed);
}

bool merge_native_roster(std::uintptr_t base, IncidentRoster& roster) {
    if (!native_case_present(base)) return false;
    IncidentRoster native{};
    int tier = -1;
    if (!verified_incident_roster(base, response, native, tier)) return false;
    for (unsigned i = 0; i < native.count; ++i) roster.add(native.members[i]);
    return true;
}

Threats current_native_attackers(std::uintptr_t base, bool& hostile) {
    auto& job = response;
    Threats attackers{};
    Position caller_at{};
    if (!read_position(job.caller.entity, caller_at)) return attackers;
    IncidentRoster roster{};
    SceneContacts contacts{};
    if (merge_native_roster(base, roster)) {
        sample_scene_officers(base, job, roster, contacts, true, false);
        hostile = contacts.hostility.active();
        if (hostile) return attackers;
    }
    const auto car = occupied_vehicle(base, job.caller.ped);
    for (unsigned i = 0; i < job.threat_count; ++i) {
        auto suspect = job.threats[i];
        if (!suspect.entity || valid_ped(base, suspect.handle) != suspect.entity ||
            resolve_entity_ref(base, suspect.ref) != suspect.entity || scene_actor_excluded(base, roster, suspect) ||
            !read_position(suspect.entity, suspect.position)) continue;
        const auto attack = attacking(base, job.caller, suspect, car) ? SceneActor::against_player :
            inspect_scene_actor(base, job.caller, roster, contacts, suspect, car);
        if (dispatch_threat_in_scene(attack, caller_at, job.scene_position, suspect.position)) attackers.add(suspect);
    }
    if (attackers.count) return attackers;
    bool readable{};
    const auto suspect = find_suspect(base, job.caller, caller_at, car, readable);
    if (readable && suspect.entity && !scene_actor_excluded(base, roster, suspect) &&
        dispatch_threat_in_scene(SceneActor::against_player, caller_at, job.scene_position, suspect.position))
        attackers.add(suspect);
    return attackers;
}

void mark_road_failure(BatchSource source, rapid::Tier tier, std::uint32_t now) {
    batch.begin(source, BatchPhase::unconfirmed, now);
    rapid_response.begin(batch.serial, source == BatchSource::manual ? rapid::Source::manual : rapid::Source::initial,
        tier, rapid::Phase::unconfirmed, now);
    Progress unavailable{ProgressStage::road};
    unavailable.failed = true;
    last_progress.store(pack_progress(unavailable, unavailable), std::memory_order_release);
}

Result step_locked(std::uintptr_t base, Request request, rapid::Tier tier, bool hybrid) {
    if (guarded_ammo_vm<int>(base, script_id) <= 0 || guarded_ammo_vm<std::uint8_t>(base, network_script)) return retry;
    const auto now = guarded_ammo_vm<std::uint32_t>(base, game_timer);
    state.sampled = now;
    vehicles::maintenance(base);
    officers::service(base);
    advance_adapter_cleanups(base);
    if (request == Request::withdraw || request == Request::dismiss)
        close_scene(now, request == Request::withdraw);
    if (hybrid && state.active) {
        if (!same_native_case(base) || response.responders_hostile || response.writes_revoked ||
            police_v24::dismissal.dispatch_stopped) close_scene(now, false);
        else state.native_confirmed = native_case_confirmed(base);
    }
    if (hybrid && request == Request::top_up && !state.active && !state.closing) {
        if (!native_case_present(base) || !native_case_confirmed(base))
            return diagnose_direct(incident_unverified, retry);
        receipt_case_token = hybrid_case_token.load(std::memory_order_acquire);
        bool hostile{};
        const auto attackers = current_native_attackers(base, hostile);
        if (hostile) {
            refuse_manual(tier, now, ManualReason::writes_stopped);
            return diagnose_direct(responders_hostile, no_unit);
        }
        if (!attackers.count) {
            refuse_manual(tier, now, ManualReason::no_current_threat);
            return diagnose_direct(no_current_attacker, no_attacker);
        }
        Position destination{};
        float heading{};
        if (!road_at(base, response.scene_position, destination, heading)) {
            mark_road_failure(BatchSource::manual, tier, now);
            return diagnose_direct(direct_no_road, no_unit);
        }
        initialize_scene(response.caller, attackers.actors[0], response.scene_position, destination, now, true);
        for (unsigned i = 1; i < attackers.count; ++i) {
            remember_scene_threat(state.tracking, attackers.actors[i]);
            bind_attacker(attackers.actors[i]);
        }
        state.native_case = hud_case(response);
        state.native_started = response.started;
        state.native_token = receipt_case_token;
        state.native_confirmed = true;
        begin_wave(base, now, true);
    }
    if (request == Request::start && !state.active && !state.closing) {
        if (tier != rapid::Tier::first) return unsupported;
        const auto caller = current_resource_player(base);
        if (!same_resource_player(base, caller)) return diagnose_direct(player_unavailable, retry);
        const auto current_wanted = wanted(base, caller);
        if (current_wanted != 0) return diagnose_direct(wanted_not_zero, current_wanted > 0 ? player_wanted : uncertain);
        Position caller_at{};
        if (!read_position(caller.entity, caller_at)) return diagnose_direct(invalid_scene, uncertain);
        bool readable{};
        const auto suspect = find_suspect(base, caller, caller_at, occupied_vehicle(base, caller.ped), readable);
        if (!readable) return diagnose_direct(ped_pool_unreadable, uncertain);
        if (!suspect.entity) return diagnose_direct(no_current_attacker, no_attacker);
        Position destination{};
        float heading{};
        if (!road_at(base, suspect.position, destination, heading)) {
            mark_road_failure(BatchSource::initial, tier, now);
            return diagnose_direct(direct_no_road, no_unit);
        }
        const auto score = guarded_ammo_vm<std::int32_t>(base, wanted_score, caller.ped.a, caller.ped.b);
        if (score < 0) return diagnose_direct(wanted_not_zero, uncertain);
        initialize_scene(caller, suspect, suspect.position, destination, now, false);
        begin_wave(base, now, false);
    }
    if (!state.active && !state.closing) return ready;
    SceneContacts contacts{};
    Threats threats{};
    auto roster = known_members();
    const auto caller_present = same_caller(base);
    if (state.active && !caller_present) {
        const auto caller = current_resource_player(base);
        if (!hybrid || (same_resource_player(base, caller) &&
            (caller.entity != state.tracking.caller.entity || caller.token.handle != state.tracking.caller.token.handle)))
            close_scene(now, true);
    }
    if (state.active && caller_present) {
        if (hybrid && state.native_confirmed) merge_native_roster(base, roster);
        threats = current_threats(base, now, roster, contacts);
        if (contacts.hostility.active()) state.hostile = true;
        contacts.hostility.blocked = state.hostile;
        last_hostility.store(contacts.hostility.pack(), std::memory_order_relaxed);
        if (state.hostile || wanted(base, state.tracking.caller) > 0 || (!hybrid && !may_help(base)))
            close_scene(now, false);
    }
    const auto defer_manual = hybrid && request == Request::top_up &&
        (state.closing || !state.native_confirmed || !caller_present);
    const auto refusing_cleanup = hybrid && request == Request::top_up && state.closing &&
        native_case_confirmed(base);
    if (state.active && request == Request::top_up && !defer_manual && !rapid_response.receipt.running()) {
        if (hybrid) receipt_case_token = hybrid_case_token.load(std::memory_order_acquire);
        const auto full = state.used + crews_per_wave > scene_crews;
        if (tier != rapid::Tier::first || !threats.count || full) {
            refuse_manual(tier, now, full ? ManualReason::at_limit : ManualReason::no_current_threat, full);
        } else {
            manual_direct(ManualReason::none);
            begin_wave(base, now, true);
        }
    }
    bool creation_budget = true;
    authorize_wave_launch(now);
    for (unsigned i = 0; i < state.used; ++i) {
        auto& crew = state.crews[i];
        if (state.active && crew.formation.stage == Stage::assembling) {
            if (!hybrid || state.native_confirmed) update_assembly(base, crew, now, creation_budget);
            else if (now - crew.started >= assembly_ms) fail_assembly(crew, now);
        }
    }
    authorize_wave_launch(now);
    if (!state.active || !hybrid || state.native_confirmed) confirm_wave(base, now);
    for (unsigned i = 0; i < state.used; ++i) {
        auto& crew = state.crews[i];
        if (state.active && (!hybrid || state.native_confirmed) && crew.formation.delivered)
            update_response(base, crew, threats, i, now, roster, contacts);
        if (crew.formation.stage == Stage::departing) update_retreat(base, crew, now);
    }
    const auto result = publish_scene(base, threats, now, roster, contacts);
    publish_progress();
    if (refusing_cleanup) {
        receipt_case_token = hybrid_case_token.load(std::memory_order_acquire);
        refuse_manual(tier, now, ManualReason::busy);
        return diagnose_direct(direct_retreat, result);
    }
    return defer_manual ? retry : result;
}

void publish_experiment() {
    police_v24::last_batch.store(last_batch.load(std::memory_order_acquire), std::memory_order_release);
    police_v24::last_rapid_batch.store(last_rapid_batch.load(std::memory_order_acquire), std::memory_order_release);
    police_v24::last_dismissal.store(last_dismissal.load(std::memory_order_acquire), std::memory_order_release);
    police_v24::last_police_hud.store(last_police_hud.load(std::memory_order_acquire), std::memory_order_release);
    police_v24::last_unit_counts.store(last_unit_counts.load(std::memory_order_relaxed), std::memory_order_relaxed);
    police_v24::last_crew_counts.store(last_crew_counts.load(std::memory_order_relaxed), std::memory_order_relaxed);
    police_v24::last_can_top_up.store(last_can_top_up.load(std::memory_order_relaxed), std::memory_order_relaxed);
    police_v24::last_diagnostic.store(last_diagnostic.load(std::memory_order_relaxed), std::memory_order_relaxed);
    police_v24::last_manual_reason.store(last_manual_reason.load(std::memory_order_relaxed), std::memory_order_relaxed);
    police_v24::last_hostility.store(last_hostility.load(std::memory_order_relaxed), std::memory_order_relaxed);
    police_v24::last_scene_evidence.store(last_scene_evidence.load(std::memory_order_relaxed), std::memory_order_relaxed);
}

Result entry(std::uintptr_t base, Request request, rapid::Tier tier, bool hybrid = false) noexcept {
    const auto publish = [hybrid](Result result) {
        const auto token = hybrid_case_token.load(std::memory_order_acquire);
        const auto current = !hybrid || !token || token == receipt_case_token;
        last_batch.store(current ? batch.pack() : 0, std::memory_order_release);
        last_rapid_batch.store(current ? rapid_response.receipt.pack() : 0, std::memory_order_release);
        if (!current) {
            last_police_hud.store(0, std::memory_order_release);
            last_progress.store(0, std::memory_order_release);
            last_can_top_up.store(false, std::memory_order_relaxed);
        }
        unsigned pending{};
        for (const auto& cleanup : adapter_cleanups) pending += cleanup.ticket != 0;
        const auto current_dismissal = !hybrid || !token || token == state.native_token;
        last_dismissal.store(dismissal.pack(pending, current_dismissal), std::memory_order_release);
        return result;
    };
    if ((request == Request::start || request == Request::top_up) && tier != rapid::Tier::first)
        return diagnose_direct(interface_unavailable, unsupported);
    if (!supports(base) || script.ammo_tls_displacement != tls_displacement.load(std::memory_order_relaxed)) {
        if (hybrid && request == Request::top_up) {
            receipt_case_token = hybrid_case_token.load(std::memory_order_acquire);
            refuse_manual(tier, state.sampled, ManualReason::native_unavailable);
            return publish(diagnose_direct(interface_unavailable, unsupported));
        }
        return diagnose_direct(interface_unavailable, unsupported);
    }
    if (script.base != base) return diagnose_direct(binding_pending, retry);
    if (script.disabled || !ammo_lock_usable() || !game_foreground()) {
        if (request == Request::withdraw) {
            close_scene(state.sampled, true);
            last_police_hud.store(0, std::memory_order_release);
            publish_retreat();
            return publish(diagnose_direct(response_withdrawn, ready));
        }
        return diagnose_direct(lock_unavailable, retry);
    }
    ULONG_PTR low = 0, high = 0;
    GetCurrentThreadStackLimits(&low, &high);
    const auto stack = reinterpret_cast<std::uintptr_t>(&low);
    if (stack < low || stack >= high || stack - low < 49152) return diagnose_direct(stack_unavailable, retry);
    __try {
        if (ammo_thread_id() == UINT32_MAX) return diagnose_direct(wrong_thread, retry);
        if (!gameplay_unpaused(base)) return diagnose_direct(inactive_gameplay, retry);
        const auto result = with_ammo_lock(base, [&] { return direct_v12::step_locked(base, request, tier, hybrid); });
        return publish(result);
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        close_scene(state.sampled, true);
        last_police_hud.store(0, std::memory_order_release);
        publish_retreat();
        return publish(diagnose_direct(native_fault, uncertain));
    }
}

} // namespace direct_v12
} // namespace police_v24

#endif

