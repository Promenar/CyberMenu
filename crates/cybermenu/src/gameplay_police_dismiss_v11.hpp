#pragma once

#include "gameplay_police_crews_v261.hpp"

#include <array>
#include <cmath>
#include <cstdint>

namespace police_dismiss_v11 {

using Case = police_crews_v261::Case;

constexpr float scene_radius = 30.0f;
constexpr float departure_radius = 65.0f;
constexpr float road_stop_radius = 10.0f;
constexpr std::uint32_t boarding_timeout_ms = 22000;
constexpr std::uint32_t road_timeout_ms = 60000;
constexpr std::uint32_t foot_timeout_ms = 120000;
constexpr std::uint32_t max_sample_gap_ms = 1600;

enum class Mode : std::uint8_t { foot, road, air };
enum class Phase : std::uint8_t { idle, boarding, departing, recovering, departed, incomplete };
enum class Task : std::uint8_t {
    unknown, vacant, foreign, owned_pending, owned_active, owned_finished, verified_empty, not_issued, retired
};
enum class Action : std::uint8_t { none, enter, drive, walk, release_enter, release_drive, release_walk };

struct Point {
    float x{}, y{}, z{};

    bool valid() const { return std::isfinite(x) && std::isfinite(y) && std::isfinite(z); }
};

constexpr float distance_squared(Point a, Point b) {
    const float x = a.x - b.x;
    const float y = a.y - b.y;
    const float z = a.z - b.z;
    return x * x + y * y + z * z;
}

struct Plan {
    Case scene{};
    Mode mode{};
    std::array<std::uint32_t, 2> officers{};
    std::uint32_t vehicle{};
    Point origin{}, destination{};

    bool valid() const {
        const auto radius_squared = distance_squared(origin, destination);
        if (!scene.valid() || !officers[0] || officers[0] == scene.caller || officers[0] == scene.suspect ||
            !origin.valid() || !destination.valid() ||
            !std::isfinite(radius_squared) || radius_squared <= departure_radius * departure_radius) return false;
        if (mode == Mode::foot) return !vehicle && !officers[1];
        return mode == Mode::road && vehicle && officers[1] && officers[1] != officers[0] &&
            officers[1] != scene.caller && officers[1] != scene.suspect;
    }
};

struct Officer {
    std::uint32_t handle{}, vehicle{};
    Point position{};
    bool eligible{};
    Task entering{}, movement{};
    bool may_release_owned{};
};

struct Vehicle {
    std::uint32_t handle{}, driver{}, passenger{};
    Point position{};
    bool usable{}, original_verified{};
};

struct Observation {
    Case scene{};
    std::array<Officer, 2> officers{};
    Vehicle vehicle{};
    // 原案成员身份和当前上下文由调用方核对。原任务冲突通过各自的任务回执拒绝。
    bool may_submit{};
    bool may_observe_movement{};
};

struct Order {
    Action action{};
    std::uint32_t officer{}, vehicle{};
    int seat{};
    Point destination{};
};

struct Vacancy {
    bool sampled{};
    std::uint32_t since{}, last{};

    bool confirm(bool inactive, int status, std::uint32_t now) {
        if (!inactive || status != 7) {
            sampled = false;
            return false;
        }
        if (!sampled || now - last > max_sample_gap_ms) {
            sampled = true;
            since = now;
        }
        last = now;
        // 原生任务可能异步登记。跨帧确认原任务记录和状态持续为空。
        return now - since >= 750;
    }
};

class Departure {
public:
    Phase phase() const { return state; }
    unsigned boarded() const { return boarded_count; }
    bool movement_started() const { return movement_observed; }
    bool cleanup_pending() const { return state == Phase::recovering; }

    void stop() {
        if (state == Phase::boarding || state == Phase::departing) state = Phase::recovering;
    }

    void confirm_release(const Order& action) {
        if (state != Phase::recovering) return;
        if (action.action == Action::release_enter) {
            releases_confirmed |= 1u << unsigned(action.seat + 1);
        } else if (action.action == Action::release_drive || action.action == Action::release_walk) {
            releases_confirmed |= motion_bit;
        }
    }

    bool begin(const Plan& request, const Observation& seen, std::uint32_t now) {
        if (state != Phase::idle || !request.valid() || !seen.may_submit ||
            !request.scene.same(seen.scene)) return false;
        plan = request;
        if (!matches(seen) || !near_scene(seen.officers[0].position) ||
            (road() && (!near_scene(seen.officers[1].position) || !near_scene(seen.vehicle.position)))) {
            plan = {};
            return false;
        }
        began = now;
        state = road() ? Phase::boarding : Phase::departing;
        return true;
    }

    Order step(const Observation& seen, std::uint32_t now) {
        if (state == Phase::idle || state == Phase::departed || state == Phase::incomplete) return {};
        if (state == Phase::recovering) return recover(seen);
        if (!matches(seen) || (!seen.may_submit && !seen.may_observe_movement))
            return finish(Phase::incomplete, seen);

        if (road()) {
            const auto& v = seen.vehicle;
            const bool driver_in = v.driver == plan.officers[0] && seen.officers[0].vehicle == plan.vehicle;
            const bool passenger_in = v.passenger == plan.officers[1] && seen.officers[1].vehicle == plan.vehicle;
            boarded_count = unsigned(driver_in) + unsigned(passenger_in);
            if (state == Phase::boarding) {
                if (boarded_count == 2) {
                    state = Phase::departing;
                } else if (!seen.may_submit || now - began >= boarding_timeout_ms) {
                    return finish(Phase::incomplete, seen);
                } else {
                    return board(seen, driver_in, passenger_in);
                }
            }
            if (boarded_count != 2) return finish(Phase::incomplete, seen);
        }

        const auto position = road() ? seen.vehicle.position : seen.officers[0].position;
        const auto movement = seen.officers[0].movement;
        if (!movement_issued) {
            if (!seen.may_submit || movement != Task::vacant) return finish(Phase::incomplete, seen);
            movement_issued = true;
            movement_at = last_sample = now;
            previous = position;
            return order(road() ? Action::drive : Action::walk);
        }
        if (movement == Task::foreign || movement == Task::verified_empty ||
            now - movement_at >= (road() ? road_timeout_ms : foot_timeout_ms))
            return finish(Phase::incomplete, seen);
        if (movement == Task::owned_active) movement_observed = true;
        const auto elapsed = now - last_sample;
        if (!elapsed) return {};
        if (elapsed > max_sample_gap_ms) return finish(Phase::incomplete, seen);
        const auto max_move = (road() ? 0.055f : 0.009f) * elapsed;
        const auto traveled = distance_squared(position, previous);
        if (traveled > max_move * max_move) return finish(Phase::incomplete, seen);

        const auto distance = distance_squared(position, plan.origin);
        const auto previous_distance = distance_squared(previous, plan.origin);
        if (movement_observed && (movement == Task::owned_active || movement == Task::owned_finished) &&
            traveled >= 0.25f && distance > previous_distance) {
            ++approach_count;
            if (approach_count >= 2 && distance >= departure_radius * departure_radius) crossed_boundary = true;
        } else {
            approach_count = 0;
        }
        if (crossed_boundary && distance >= departure_radius * departure_radius && movement == Task::owned_finished)
            return finish(Phase::departed, seen);
        previous = position;
        last_sample = now;
        return {};
    }

private:
    Plan plan{};
    Phase state{}, completion{Phase::incomplete};
    std::uint32_t began{}, movement_at{}, last_sample{};
    Point previous{};
    static constexpr unsigned motion_bit = 1u << 2;
    unsigned boarded_count{}, approach_count{}, boarding_issued{}, releases_confirmed{};
    bool movement_issued{}, movement_observed{}, crossed_boundary{};

    bool road() const { return plan.mode == Mode::road; }
    bool near_scene(Point point) const { return distance_squared(point, plan.origin) <= scene_radius * scene_radius; }

    bool matches(const Observation& seen) const {
        if (!plan.scene.same(seen.scene)) return false;
        for (unsigned i = 0; i < (road() ? 2u : 1u); ++i) {
            const auto& officer = seen.officers[i];
            if (officer.handle != plan.officers[i] || !officer.eligible || !officer.position.valid() ||
                (officer.vehicle && officer.vehicle != plan.vehicle)) return false;
        }
        if (!road()) return true;
        const auto& vehicle = seen.vehicle;
        return vehicle.handle == plan.vehicle && vehicle.usable && vehicle.position.valid() &&
            (!vehicle.driver || vehicle.driver == plan.officers[0]) &&
            (!vehicle.passenger || vehicle.passenger == plan.officers[1]);
    }

    Order order(Action action, unsigned officer_index = 0) const {
        return {action, plan.officers[officer_index], plan.vehicle, int(officer_index) - 1, plan.destination};
    }

    Order board(const Observation& seen, bool driver_in, bool passenger_in) {
        const bool seated[]{driver_in, passenger_in};
        for (unsigned i = 0; i < 2; ++i) {
            const auto& officer = seen.officers[i];
            if (seated[i] || officer.vehicle || !near_scene(officer.position) ||
                (boarding_issued & (1u << i)) || officer.entering != Task::vacant) continue;
            boarding_issued |= 1u << i;
            return order(Action::enter, i);
        }
        return {};
    }

    static bool task_released(Task task) {
        return task == Task::owned_finished || task == Task::verified_empty ||
            task == Task::not_issued || task == Task::retired;
    }

    Order finish(Phase outcome, const Observation& seen) {
        completion = outcome;
        state = Phase::recovering;
        return recover(seen);
    }

    Order recover(const Observation& seen) {
        const auto& driver = seen.officers[0];
        for (unsigned i = 0; i < 2; ++i) {
            if (seen.officers[i].handle == plan.officers[i] && task_released(seen.officers[i].entering))
                boarding_issued &= ~(1u << i);
        }
        if (driver.handle == plan.officers[0] && task_released(driver.movement)) movement_issued = false;
        if (!boarding_issued && !movement_issued) {
            state = completion;
            return {};
        }

        if (!plan.scene.same(seen.scene)) return {};
        for (unsigned i = 0; i < 2; ++i) {
            const auto bit = 1u << i;
            const auto& officer = seen.officers[i];
            if ((boarding_issued & bit) && !(releases_confirmed & bit) &&
                officer.handle == plan.officers[i] && officer.eligible && officer.may_release_owned &&
                officer.entering == Task::owned_active) return order(Action::release_enter, i);
        }
        if (movement_issued && !(releases_confirmed & motion_bit) && driver.handle == plan.officers[0] &&
            driver.eligible && driver.may_release_owned && driver.movement == Task::owned_active) {
            if (!road()) return order(Action::release_walk);
            if (seen.vehicle.original_verified && seen.vehicle.handle == plan.vehicle &&
                (!driver.vehicle || driver.vehicle == plan.vehicle)) return order(Action::release_drive);
        }
        return {};
    }
};

}  // namespace police_dismiss_v11

#if defined(MANDYMENU_POLICE_DISMISS_NATIVE)

namespace police_dismiss_v11 {

constexpr GameEntry enter_vehicle{0x04BFA020, 0x8FFB375FEF54C0ADull};
constexpr GameEntry enter_vehicle_worker{0x05803700, 0x097D2ED90ED31583ull};
constexpr GameEntry enter_vehicle_task{0x05803780, 0xCB3A9E7091DF8644ull};
constexpr GameEntry task_submit{0x01A5F680, 0xDB428D05D1E14CF8ull};
constexpr GameEntry route_worker{0x044DA850, 0x670D77A83A6674CDull};
constexpr GameEntry walk_to{0x044C5EF0, 0xF0E2EC4CB6159034ull};
constexpr GameEntry walk_to_worker{0x044E6760, 0x0071038C61FFE966ull};
constexpr GameEntry safe_coord{0x04BCE580, 0xA75B5530C5CED21Bull};
constexpr GameEntry safe_coord_worker{0x04BE9040, 0x0B7B4B9819EDB2B7ull};
constexpr GameEntry scripted_entity{0x03C0D820, 0x4A82C9558BB2BD37ull};
constexpr GameEntry scripted_entity_worker{0x020843F0, 0x5532EFDA5499C240ull};
constexpr GameEntry entity_entering_vehicle{0x04BF5B70, 0x8814C815E49DE7A7ull};
constexpr GameEntry active_combat{0x03CD46A0, 0x30FE97C4B5185C2Eull};
constexpr GameEntry player_ped{0x04BCFB50, 0xB3E3D3C685E8EC10ull};
constexpr std::uint32_t enter_task_id = 0x30;
constexpr std::uint32_t walk_task_id = 0x51;

bool native_available(std::uintptr_t base, Mode mode) {
    if (!checked_build(base) || mode == Mode::air ||
        !supported(base, {drive_status, drive_record, ped_task_component, ped_task_cancel_slot, ped_task_set,
            ped_task_set_guarded, scripted_entity, scripted_entity_worker, entity_entering_vehicle, active_combat,
            player_ped, current_vehicle, in_vehicle, entity_from_ref, wardrobe_v22::make_ref,
            waypoint_detail::dead_or_dying, task_submit})) return false;
    if (mode == Mode::foot) return supported(base, {walk_to, walk_to_worker, safe_coord, safe_coord_worker});
    return supported(base, {enter_vehicle, enter_vehicle_worker, enter_vehicle_task, drive_node, drive_to_coord,
        route_worker, vehicle_task_component, vehicle_task_cancel_slot, model_seats, model_seats_impl, person_in_seat});
}

bool native_context(std::uintptr_t base) {
    const auto thread = ammo_thread_id();
    const auto lock = base + vm_lock_rva;
    return script.base == base && !script.disabled && ammo_lock_usable() && thread != UINT32_MAX &&
        ammo_lock_owner(lock) == thread && ammo_lock_depth(lock) > 0 && gameplay_unpaused(base) && game_foreground() &&
        guarded_ammo_vm<int>(base, script_id) > 0 && !guarded_ammo_vm<std::uint8_t>(base, network_script);
}

Point point_of(std::uintptr_t entity) {
    const auto at = ped_position(entity);
    return {at.x, at.y, at.z};
}

bool native_destination(std::uintptr_t base, Point origin, Point from, Mode mode, Point& destination) {
    if (!origin.valid() || !from.valid() || !native_available(base, mode) || !native_context(base)) return false;
    const auto dx = from.x - origin.x;
    const auto dy = from.y - origin.y;
    const auto length = std::hypot(dx, dy);
    const auto x = length >= 1.0f ? dx / length : 1.0f;
    const auto y = length >= 1.0f ? dy / length : 0.0f;
    const Point choices[]{{x, y, 0}, {-y, x, 0}, {y, -x, 0}, {-x, -y, 0}};
    for (const auto& direction : choices) {
        const Point target{origin.x + 85.0f * direction.x, origin.y + 85.0f * direction.y, from.z};
        if (!valid_position({target.x, target.y, target.z})) continue;
        const auto probe = waypoint_detail::Vector{{target.x, target.y, target.z}, 0}.cells();
        waypoint_detail::Vector result{};
        float heading = 0.0f;
        const auto found = mode == Mode::road ?
            guarded_ammo_vm<std::uint8_t>(base, drive_node, probe.a, probe.b, reinterpret_cast<Cell>(&result),
                reinterpret_cast<Cell>(&heading), 1u, cell(3.0f), 0u) :
            guarded_ammo_vm<std::uint8_t>(base, safe_coord, probe.a, probe.b, 0u, reinterpret_cast<Cell>(&result), 2u);
        const Point at{result.value.x, result.value.y, result.value.z};
        const auto required_distance = departure_radius + (mode == Mode::road ? road_stop_radius : 0.0f);
        if (found && at.valid() && distance_squared(at, target) <= 225.0f && std::abs(at.z - from.z) <= 6.0f &&
            distance_squared(at, origin) > required_distance * required_distance) {
            destination = at;
            return true;
        }
    }
    return false;
}

DriveTaskSnapshot native_task_snapshot(std::uintptr_t base, std::uintptr_t actor, std::uint32_t id) {
    const auto lookup = checked_function<std::uintptr_t (*)(std::uintptr_t, std::uint32_t)>(base, drive_record.rva);
    const auto record = lookup(actor, id);
    DriveTaskSnapshot result{};
    if (!record) {
        result.known = true;
        return result;
    }
    std::uintptr_t owner{};
    if (!read_game_value(record + 0x28, owner) || owner != actor ||
        !read_game_value(record + 0x08, result.event) || !read_game_value(record + 0x18, result.task) ||
        !read_game_value(record + 0x30, result.phase)) return {};
    result.record = record;
    result.known = true;
    return result;
}

struct NativeReceipt {
    DriveTaskSnapshot submission{};
    GameRef submitted_ref{};
    Vacancy vacancy{};
    bool attempted{};

    Task observe(std::uintptr_t base, std::uintptr_t actor, GameRef ref, std::uint32_t id, std::uint32_t now) {
        if (!attempted && ref.empty()) return Task::not_issued;
        const auto current = native_task_snapshot(base, actor, id);
        if (!current.known) {
            vacancy = {};
            return Task::unknown;
        }
        if (!attempted) {
            const auto status = guarded_ammo_vm<std::int32_t>(base, drive_status, ref.a, ref.b, id, 0u);
            return !active_route_record(current) && (status == -1 || status == 7) ? Task::vacant : Task::foreign;
        }
        if (!submission.record || (current.record && current.record != submission.record)) {
            if (active_route_record(current)) {
                vacancy = {};
                return Task::foreign;
            }
            const auto exact_ref = !ref.empty() ? ref : submitted_ref;
            auto sampled = vacancy;
            vacancy = {};
            if (exact_ref.empty() || resolve_entity_ref(base, exact_ref) != actor) return Task::unknown;
            const auto status = guarded_ammo_vm<std::int32_t>(base, drive_status, exact_ref.a, exact_ref.b, id, 0u);
            const auto checked = native_task_snapshot(base, actor, id);
            const auto inactive = checked.known && checked.record == current.record && !active_route_record(checked) &&
                resolve_entity_ref(base, exact_ref) == actor;
            const auto confirmed = sampled.confirm(inactive, status, now);
            vacancy = sampled;
            return confirmed ? Task::verified_empty : Task::unknown;
        }
        vacancy = {};
        if (!active_route_record(current)) return Task::owned_finished;
        if (submission.task && submission.task != current.task) return Task::foreign;
        if (current.phase == 0) {
            return submission.event != UINT16_MAX && submission.event == current.event ? Task::owned_pending : Task::foreign;
        }
        if (current.event != UINT16_MAX || !current.task) return Task::unknown;
        submission.task = current.task;
        return Task::owned_active;
    }

    void begin_submission(GameRef ref) {
        attempted = true;
        submitted_ref = ref;
    }

    void capture(std::uintptr_t base, std::uintptr_t actor, std::uint32_t id) {
        const auto snapshot = native_task_snapshot(base, actor, id);
        if (active_route_record(snapshot)) submission = snapshot;
    }

    bool matches_active(std::uintptr_t base, std::uintptr_t actor, std::uint32_t id) const {
        const auto current = native_task_snapshot(base, actor, id);
        return active_route_record(current) && current.phase != 0 && current.event == UINT16_MAX &&
            submission.record == current.record && submission.task && submission.task == current.task;
    }
};

class NativeDeparture {
public:
    Phase phase() const { return departure.phase(); }
    unsigned boarded() const { return departure.boarded(); }
    bool movement_started() const { return departure.movement_started(); }
    bool cleanup_pending() const { return departure.cleanup_pending(); }
    void stop() { departure.stop(); }

    bool begin(std::uintptr_t base, const Plan& plan, GameRef original_vehicle,
               const std::array<bool, 2>& members, std::uint32_t now) {
        if (phase() != Phase::idle || !plan.valid() || !native_available(base, plan.mode) || !native_context(base))
            return false;
        request = plan;
        car = original_vehicle;
        return departure.begin(request, observe(base, request.scene, members, now), now);
    }

    bool retry(std::uintptr_t base, const Case& scene, const std::array<bool, 2>& members, std::uint32_t now) {
        if (phase() != Phase::incomplete || !request.scene.same(scene) || !native_context(base)) return false;
        for (unsigned i = 0; i < (request.mode == Mode::road ? 2u : 1u); ++i) {
            const auto entity = valid_ped(base, request.officers[i]);
            const auto ref = wardrobe_v22::ref_of(base, entity);
            if (!members[i] || protected_ped(base, ref) || resolve_entity_ref(base, ref) != entity) return false;
            NativeReceipt probe{};
            if (request.mode == Mode::road && probe.observe(base, entity, ref, enter_task_id, now) != Task::vacant) return false;
            if (!i && probe.observe(base, entity, ref, move_id(), now) != Task::vacant) return false;
        }
        NativeDeparture next{};
        if (!next.begin(base, request, car, members, now)) return false;
        *this = next;
        return true;
    }

    Phase step(std::uintptr_t base, const Case& scene, const std::array<bool, 2>& members,
               std::uint32_t now, bool allow_new_orders = true) {
        if (phase() == Phase::idle || phase() == Phase::departed || phase() == Phase::incomplete ||
            !native_context(base)) return phase();
        auto sample = observe(base, scene, members, now);
        sample.may_submit = sample.may_observe_movement && allow_new_orders;
        const auto action = departure.step(sample, now);
        if (action.action != Action::none) execute(base, action, now);
        return phase();
    }

private:
    Plan request{};
    GameRef car{};
    Departure departure{};
    std::array<NativeReceipt, 2> boarding{};
    NativeReceipt motion{};

    std::uint32_t move_id() const { return request.mode == Mode::road ? route_task : walk_task_id; }

    static bool protected_ped(std::uintptr_t base, GameRef ref) {
        return ref.empty() || guarded_ammo_vm<std::uint8_t>(base, player_ped, ref.a, ref.b) ||
            guarded_ammo_vm<std::uint8_t>(base, scripted_entity, ref.a, ref.b) ||
            guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ref.a, ref.b, 0u);
    }

    static std::uint32_t read_handle(std::uintptr_t entity) {
        std::uint32_t result{};
        return entity && read_game_value(entity + 0x9C, result) ? result : 0;
    }

    Observation observe(std::uintptr_t base, const Case& scene, const std::array<bool, 2>& members, std::uint32_t now) {
        Observation result{};
        result.scene = scene;
        const bool same_case = request.scene.same(scene);
        result.may_observe_movement = same_case;
        const auto aboard_road = request.mode == Mode::road;
        for (unsigned i = 0; i < (aboard_road ? 2u : 1u); ++i) {
            auto& officer = result.officers[i];
            officer.handle = request.officers[i];
            bool retired{};
            const auto entity = valid_ped(base, officer.handle, &retired);
            if (!entity) {
                if (retired) officer.entering = officer.movement = Task::retired;
                result.may_observe_movement = false;
                continue;
            }

            // 名单缺测时只查原实体自己的任务记录，不能借缺测撤销或重发。
            const auto ref = same_case && members[i] ? wardrobe_v22::ref_of(base, entity) : GameRef{};
            const bool recovering = departure.cleanup_pending();
            if (aboard_road) {
                const auto receipt_ref = recovering && !boarding[i].attempted ? GameRef{} : ref;
                officer.entering = boarding[i].observe(base, entity, receipt_ref, enter_task_id, now);
            }
            if (!i) {
                const auto receipt_ref = recovering && !motion.attempted ? GameRef{} : ref;
                officer.movement = motion.observe(base, entity, receipt_ref, move_id(), now);
            }
            if (protected_ped(base, ref) || resolve_entity_ref(base, ref) != entity) {
                result.may_observe_movement = false;
                continue;
            }
            officer.position = point_of(entity);
            officer.eligible = true;
            const auto occupied = guarded_ammo_vm<std::uint8_t>(base, in_vehicle, ref.a, ref.b, 0u, 0u, 0u);
            if (occupied) {
                const auto actual = guarded_ammo_vm<GameRef>(base, current_vehicle, ref.a, ref.b, 0u);
                const auto occupied_entity = resolve_entity_ref(base, actual);
                officer.vehicle = read_handle(occupied_entity);
                if (!officer.vehicle || valid_entity(base, officer.vehicle, vehicle_kind) != occupied_entity)
                    officer.eligible = false;
            }
            const auto outside_task = guarded_ammo_vm<std::uint8_t>(base, entity_entering_vehicle, ref.a, ref.b) &&
                officer.entering != Task::owned_active && officer.entering != Task::owned_pending;
            officer.may_release_owned = officer.eligible &&
                !guarded_ammo_vm<std::uint8_t>(base, active_combat, ref.a, ref.b, Cell{}, Cell{});
            if (outside_task || !officer.may_release_owned) result.may_observe_movement = false;
        }
        if (aboard_road && same_case) {
            if (result.may_observe_movement) {
                result.vehicle = observe_vehicle(base);
            } else if (result.officers[0].may_release_owned && original_vehicle_entity(base)) {
                result.vehicle = {request.vehicle, 0, 0, {}, false, true};
            }
        }
        result.may_submit = result.may_observe_movement;
        return result;
    }

    std::uintptr_t original_vehicle_entity(std::uintptr_t base) const {
        const auto entity = valid_entity(base, request.vehicle, vehicle_kind);
        if (!entity || resolve_entity_ref(base, car) != entity ||
            guarded_ammo_vm<std::uint8_t>(base, scripted_entity, car.a, car.b)) return 0;
        return entity;
    }

    Vehicle observe_vehicle(std::uintptr_t base) const {
        const auto entity = original_vehicle_entity(base);
        if (!entity) return {};
        Vehicle result{request.vehicle, 0, 0, point_of(entity), false, true};
        std::uintptr_t model{};
        std::uint64_t hash{};
        if (!read_game_value(entity + 0x20, model) || !model || !read_game_value(model + 0x60, hash) || !hash)
            return result;
        const auto capacity = guarded_ammo_vm<int>(base, model_seats, hash);
        if (capacity < 2 || capacity > 16) return result;
        for (int seat = -1; seat < capacity - 1; ++seat) {
            const auto occupant = guarded_ammo_vm<GameRef>(base, person_in_seat, car.a, car.b, seat);
            if (occupant.empty()) continue;
            const auto ped = resolve_entity_ref(base, occupant);
            const auto handle = read_handle(ped);
            if (seat > 0 || !handle || valid_ped(base, handle) != ped || handle != request.officers[seat + 1])
                return result;
            (seat == -1 ? result.driver : result.passenger) = handle;
        }
        result.usable = true;
        return result;
    }

    void execute(std::uintptr_t base, const Order& order, std::uint32_t now) {
        const auto entity = valid_ped(base, order.officer);
        const auto ref = wardrobe_v22::ref_of(base, entity);
        if (protected_ped(base, ref) || resolve_entity_ref(base, ref) != entity ||
            guarded_ammo_vm<std::uint8_t>(base, active_combat, ref.a, ref.b, Cell{}, Cell{})) return;
        if (order.action == Action::release_enter) {
            if (release_task(base, entity, order.officer, boarding[order.seat + 1], enter_task_id, false))
                departure.confirm_release(order);
            return;
        }
        if (order.action == Action::release_drive || order.action == Action::release_walk) {
            const bool driving = order.action == Action::release_drive;
            if (driving) {
                const auto vehicle = original_vehicle_entity(base);
                if (!vehicle) return;
                if (guarded_ammo_vm<std::uint8_t>(base, in_vehicle, ref.a, ref.b, 0u, 0u, 0u)) {
                    const auto actual = guarded_ammo_vm<GameRef>(base, current_vehicle, ref.a, ref.b, 0u);
                    if (resolve_entity_ref(base, actual) != vehicle) return;
                }
            }
            if (release_task(base, entity, order.officer, motion, move_id(), driving))
                departure.confirm_release(order);
            return;
        }
        const auto fresh_vehicle = order.vehicle ? observe_vehicle(base) : Vehicle{};
        if (order.vehicle && !fresh_vehicle.usable) return;

        if (order.action == Action::enter) {
            const auto index = static_cast<unsigned>(order.seat + 1);
            if ((index ? fresh_vehicle.passenger : fresh_vehicle.driver) ||
                guarded_ammo_vm<std::uint8_t>(base, in_vehicle, ref.a, ref.b, 0u, 0u, 0u)) return;
            if (boarding[index].observe(base, entity, ref, enter_task_id, now) != Task::vacant) return;
            const auto speed = index ? 2.0f : 1.0f;
            boarding[index].begin_submission(ref);
            guarded_ammo_vm(base, enter_vehicle, ref.a, ref.b, car.a, car.b, 20000, order.seat, cell(speed), 1u);
            boarding[index].capture(base, entity, enter_task_id);
            return;
        }
        if (order.action == Action::drive || order.action == Action::walk) {
            if (motion.observe(base, entity, ref, move_id(), now) != Task::vacant) return;
            const auto& at = order.destination;
            const auto point = waypoint_detail::Vector{{at.x, at.y, at.z}, 0}.cells();
            if (order.action == Action::drive) {
                if (fresh_vehicle.driver != request.officers[0] || fresh_vehicle.passenger != request.officers[1]) return;
                motion.begin_submission(ref);
                // 同版原剧情 Func_16CC7 的 NPC 离场道路任务。
                guarded_ammo_vm(base, drive_to_coord, ref.a, ref.b, car.a, car.b, point.a, point.b,
                    cell(10.0f), 1u, 0u, 1064983u, cell(road_stop_radius), cell(3.0f));
            } else {
                if (guarded_ammo_vm<std::uint8_t>(base, in_vehicle, ref.a, ref.b, 0u, 0u, 0u)) return;
                motion.begin_submission(ref);
                guarded_ammo_vm(base, walk_to, ref.a, ref.b, point.a, point.b, cell(1.0f),
                    Cell{}, Cell{}, 0u, 0x00104083u, cell(-1.0f));
            }
            motion.capture(base, entity, move_id());
            return;
        }
    }

    bool release_task(std::uintptr_t base, std::uintptr_t actor, std::uint32_t handle, const NativeReceipt& receipt,
                      std::uint32_t id, bool vehicle_task) const {
        if (!receipt.matches_active(base, actor, id)) return false;
        const auto remove_owned_slot = [&](std::uintptr_t manager, unsigned count, GameEntry remove) {
            if (!manager || count > 6) return false;
            for (unsigned i = 0; i < count; ++i) {
                std::uintptr_t task{};
                const auto slot = manager + 0x20 + sizeof(void*) * i;
                if (!read_game_value(slot, task) || task != receipt.submission.task) continue;
                if (!receipt.matches_active(base, actor, id)) return false;
                checked_function<void (*)(std::uintptr_t, unsigned)>(base, remove.rva)(manager, i);
                return read_game_value(slot, task) && task != receipt.submission.task;
            }
            return false;
        };
        if (vehicle_task) {
            const auto component = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, vehicle_task_component.rva)(
                request.vehicle);
            std::uintptr_t manager{};
            unsigned count{};
            if (component && read_game_value(component + 0x78, manager) && manager &&
                read_game_value(manager + 0x50, count) && remove_owned_slot(manager, count, vehicle_task_cancel_slot)) return true;
        }
        const auto component = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, ped_task_component.rva)(handle);
        std::uintptr_t manager{}, vtable{}, setter{};
        if (component && read_game_value(component + 0x650, manager) && manager &&
            read_game_value(manager, vtable) && vtable && read_game_value(vtable + 0x40, setter) &&
            (setter == base + ped_task_set.rva || setter == base + ped_task_set_guarded.rva))
            return remove_owned_slot(manager, 6, ped_task_cancel_slot);
        return false;
    }
};

}  // namespace police_dismiss_v11

#endif
