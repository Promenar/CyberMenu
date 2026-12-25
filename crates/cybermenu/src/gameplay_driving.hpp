// 驾驶任务与道路节点的调用参考 Kerosene 0.11.0 的汽车路径，入口由本机映像验证。
// https://github.com/ACDevkit/Kerosene/pull/94
// SET_VEHICLE_CHEAT_POWER_INCREASE 接收当前车的双字引用和单精度倍率。
constexpr GameEntry engine_multiplier{0x04A92630, 0xA04381CFC89856F2ull};
constexpr GameEntry engine_multiplier_impl{0x04A9E620, 0xEC57FB67B4672A78ull};
constexpr GameEntry nitrous_present{0x04A88170, 0x536FC555322807D9ull};
constexpr GameEntry nitrous_present_impl{0x04AA94D0, 0x05BEC465A4BEF954ull};
constexpr GameEntry nitrous_level{0x04A907B0, 0x7C6C5BB559F98D02ull};
constexpr GameEntry nitrous_level_impl{0x04AA0F10, 0xC609D7BD969351C6ull};
constexpr GameEntry nitrous_powertrain{0x050572A0, 0xCFC1C0340728210Dull};
constexpr GameEntry is_car_model{0x04A898A0, 0x6A3E52FA5C1CDF0Full};
constexpr GameEntry is_bike_model{0x04A89780, 0xFB9BA5C2CB586A47ull};
constexpr GameEntry is_bicycle_model{0x04A89720, 0x4B3AEBA93FC90B82ull};
constexpr GameEntry is_quad_model{0x04A899C0, 0x4DE301A45B5A14AFull};
constexpr GameEntry is_bus_model{0x04A89840, 0x57F9CF55EBA22C0Full};
constexpr GameEntry drive_node{0x0445DBE0, 0x71004B84E54EBE24ull};
constexpr GameEntry drive_to_coord{0x044C9120, 0x9B28354C7E01DD4Dull};
constexpr GameEntry drive_status{0x044BF470, 0x6D3946A2B245C6B9ull};
constexpr GameEntry drive_cruise{0x044C2D50, 0x7274DA38C5B73DE0ull};
constexpr GameEntry drive_clear_tasks{0x044BD630, 0x978E987B2EEDA412ull};
constexpr GameEntry drive_clear_tasks_impl{0x044F7490, 0x48517BAB76A01111ull};
constexpr GameEntry drive_record{0x01F7D210, 0xC4AC0F2A517D3F60ull};
constexpr GameEntry vehicle_task_component{0x04FE39F0, 0x218C18D787F698D4ull};
constexpr GameEntry vehicle_task_cancel_slot{0x00637E70, 0xBECDE779ACA037CDull};
constexpr GameEntry ped_task_component{0x04DA10F0, 0xD2E07C8E644EF0FEull};
constexpr GameEntry ped_task_cancel_slot{0x01121D40, 0xC6D14DBB717F5C4Cull};
constexpr GameEntry ped_task_set{0x00481720, 0x0351B1640F0745A2ull};
constexpr GameEntry ped_task_set_guarded{0x01121D90, 0x4122E8EA7B30DBBBull};
constexpr std::uint32_t boost_slot = 0xCF237743;
// 本构建 GET_SCRIPT_TASK_STATUS 查内部任务编号。起步实现传入 0xCC。
constexpr std::uint32_t route_task = 0xCC;
constexpr unsigned route_style = 786603;
constexpr unsigned drive_manual_input = 2;
constexpr unsigned drive_live_input = 4;
constexpr unsigned drive_stop_input = 8;

struct DriveObservation {
    ToggleTarget car;
    ResourcePlayer player;
    waypoint_detail::Marker marker;
    ULONGLONG sampled;
};

struct DriveDestination {
    Position point;
    bool snapped;
};

struct DriveSession {
    DriveObservation route;
    DriveDestination destination;
    ULONGLONG started;
    ULONGLONG next_clear;
    V34Status ending;
    bool active;
    bool task_seen;
    bool slowed;
    bool submitted;
    bool cancel_requested;
    ULONGLONG native_release_at;
    std::uintptr_t record;
    std::uintptr_t task;
    std::uint16_t event;
    ULONGLONG missing_since;
    ULONGLONG inactive_since;
};

struct DriveTaskSnapshot {
    std::uintptr_t record;
    std::uintptr_t task;
    std::uint32_t phase;
    std::uint16_t event;
    bool known;
};

DriveObservation drive_observation{};
DriveSession drive_session{};
ResourceRefill nitrous_refill{};

bool drive_tracked() { return drive_session.active; }

float horizontal_distance_squared(Position a, Position b) {
    const auto x = a.x - b.x, y = a.y - b.y;
    return x * x + y * y;
}

bool road_vehicle(std::uintptr_t base, const ToggleTarget& car) {
    std::uintptr_t info = 0;
    std::uint64_t model = 0;
    if (!read_game_value(car.entity + 0x20, info) || !info ||
        !read_game_value(info + 0x60, model) || !model) return false;
    for (const auto type : {is_car_model, is_bike_model, is_bicycle_model, is_quad_model, is_bus_model}) {
        if (guarded_ammo_vm<std::uint8_t>(base, type, model)) return true;
    }
    return false;
}

V34Status read_drive_observation(std::uintptr_t base, DriveObservation& observation, ULONGLONG now) {
    const auto actor = current_resource_player(base);
    if (!actor.entity || !same_resource_player(base, actor)) return not_ready_v34;
    const auto car = current_driver_vehicle(base, tracker_no_component);
    if (!car.entity) return not_ready_v34;
    if (!road_vehicle(base, car)) return drive_ground_only_v34;
    waypoint_detail::Marker marker{};
    const auto result = waypoint_detail::read_marker(base, marker);
    if (result == not_ready_v34) return drive_no_marker_v34;
    if (result != applied_v34) return unconfirmed_v34;
    observation = {car, actor, marker, now};
    return applied_v34;
}

template <typename Probe>
DriveDestination road_destination(Position marker, float car_height, const Probe& probe) {
    float best = 120.0f * 120.0f;
    // 远处路网尚未流送时，交给原生驾驶任务按原标记寻路。
    DriveDestination result{marker, false};
    for (const auto z : {marker.z, car_height, 80.0f, 0.0f}) {
        Position node{};
        if (!probe({marker.x, marker.y, z}, node) || !valid_position(node)) continue;
        const auto distance = horizontal_distance_squared(node, marker);
        if (distance < best) {
            result = {node, true};
            best = distance;
        }
    }
    return result;
}

bool near_drive_destination(Position position, const DriveDestination& destination) {
    return valid_position(position) && horizontal_distance_squared(position, destination.point) <= 225.0f &&
        (!destination.snapped || std::abs(position.z - destination.point.z) <= 8.0f);
}

int own_drive_task_status(std::uintptr_t base, const ResourcePlayer& player) {
    return guarded_ammo_vm<std::int32_t>(base, drive_status, player.ped.a, player.ped.b, route_task, 0u);
}

DriveTaskSnapshot drive_task_snapshot(std::uintptr_t base, const ResourcePlayer& player) {
    // 0x1F7D210 按 ped 与脚本任务编号查记录。事件被消费时 0x1F7D170 清弱引用并记录实际任务。
    const auto record = checked_function<std::uintptr_t (*)(std::uintptr_t, std::uint32_t)>(base, drive_record.rva)(player.entity, route_task);
    DriveTaskSnapshot result{};
    if (!record) { result.known = true; return result; }
    std::uintptr_t owner = 0;
    if (!read_game_value(record + 0x28, owner) || owner != player.entity ||
        !read_game_value(record + 0x08, result.event) || !read_game_value(record + 0x18, result.task) ||
        !read_game_value(record + 0x30, result.phase)) return {};
    result.record = record;
    result.known = true;
    return result;
}

constexpr bool active_route_record(const DriveTaskSnapshot& record) {
    return record.record && (record.phase == 0 || record.phase == 1 || record.phase == 6);
}

constexpr bool may_clear_submitted_route(const DriveSession& state, const DriveTaskSnapshot& current) {
    if (!state.submitted || !current.known || !state.record) return false;
    if (!current.record) return state.cancel_requested && state.task_seen;
    if (state.record != current.record) return false;
    if (current.phase == 0) return state.event != UINT16_MAX && state.event == current.event;
    if (current.task) return !state.task || state.task == current.task;
    return state.cancel_requested && state.task_seen;
}

bool drive_task_is_ours(DriveSession& state, const DriveTaskSnapshot& current) {
    if (!state.record || state.record != current.record || !active_route_record(current)) return false;
    if (state.task) return state.task == current.task;
    if (current.phase == 0) return current.event != UINT16_MAX && state.event == current.event;
    if (current.event != UINT16_MAX || !current.task) return false;
    state.task = current.task;
    return true;
}

bool same_route_task(const DriveSession& state, const DriveTaskSnapshot& snapshot) {
    return snapshot.known && state.record && state.task &&
        snapshot.record == state.record && snapshot.task == state.task;
}

constexpr bool release_native_allowed(bool attempted, bool same_actor, bool same_car, bool owns_active_task) {
    return !attempted && same_actor && same_car && owns_active_task;
}

enum class RouteSlot { absent, changed, pending };

constexpr bool received_route_release(RouteSlot slot, bool known, bool active) {
    return slot == RouteSlot::absent && known && !active;
}

constexpr bool unobserved_route_expired(bool has_receipt, const DriveTaskSnapshot& current, ULONGLONG elapsed) {
    return !has_receipt && current.known && !current.record && elapsed >= 750;
}

RouteSlot inspect_owned_route_slots(std::uintptr_t base, const DriveSession& state, bool remove_task) {
    // 原生车辆清理按槽调用 0x637E70。找到与本次脚本记录相同的任务才调用单槽路径。
    if (!state.task) return RouteSlot::pending;
    const auto remove_exact = [&](std::uintptr_t manager, unsigned count, GameEntry remove) {
        if (!manager || count > 6) return RouteSlot::pending;
        bool readable = true;
        for (unsigned index = 0; index < count; ++index) {
            const auto slot = manager + 0x20 + sizeof(void*) * index;
            std::uintptr_t current = 0;
            if (!read_game_value(slot, current)) { readable = false; continue; }
            if (current != state.task) continue;
            if (!remove_task) return RouteSlot::pending;
            const auto receipt = drive_task_snapshot(base, state.route.player);
            if (!same_route_task(state, receipt)) return RouteSlot::pending;
            checked_function<void (*)(std::uintptr_t, unsigned)>(base, remove.rva)(manager, index);
            return read_game_value(slot, current) && current != state.task ? RouteSlot::changed : RouteSlot::pending;
        }
        return readable ? RouteSlot::absent : RouteSlot::pending;
    };

    bool gone = false;
    const auto& car = state.route.car;
    auto vehicle_slot = RouteSlot::pending;
    if (same_vehicle_entity(base, car, &gone)) {
        const auto vehicle = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, vehicle_task_component.rva)(car.handle);
        std::uintptr_t manager = 0;
        std::uint32_t count = 0;
        if (!vehicle || (read_game_value(vehicle + 0x78, manager) && !manager)) vehicle_slot = RouteSlot::absent;
        else if (manager && read_game_value(manager + 0x50, count))
            vehicle_slot = remove_exact(manager, count, vehicle_task_cancel_slot);
        if (vehicle_slot == RouteSlot::changed) return vehicle_slot;
    } else if (gone) vehicle_slot = RouteSlot::absent;

    const auto ped = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, ped_task_component.rva)(state.route.player.token.handle);
    std::uintptr_t manager = 0, vtable = 0, setter = 0;
    if (!ped || !read_game_value(ped + 0x650, manager) || !manager || !read_game_value(manager, vtable) ||
        !vtable || !read_game_value(vtable + 0x40, setter) ||
        (setter != base + ped_task_set.rva && setter != base + ped_task_set_guarded.rva)) return RouteSlot::pending;
    const auto ped_slot = remove_exact(manager, 6, ped_task_cancel_slot);
    if (ped_slot == RouteSlot::changed) return ped_slot;
    return vehicle_slot == RouteSlot::absent && ped_slot == RouteSlot::absent ? RouteSlot::absent : RouteSlot::pending;
}

constexpr bool running_road_task(int state) { return state >= 0 && state <= 2; }

// 载具任务查询对 0xCC 可能直接返回 -1，清理以本次脚本记录和任务实例为准。
bool release_drive_route(std::uintptr_t base, DriveSession& state, ULONGLONG now, ScriptOutput& out) {
    if (now < state.next_clear) return false;

    const auto& actor = state.route.player;
    const auto current_actor = current_resource_player(base);
    const bool original_player = current_actor.entity == actor.entity &&
        current_actor.token.handle == actor.token.handle && current_actor.token.player == actor.token.player;
    const auto current_car = original_player ?
        guarded_ammo_vm<GameRef>(base, current_vehicle, actor.ped.a, actor.ped.b, 0) : GameRef{};
    const auto receipt = drive_task_snapshot(base, actor);
    const bool original_car = same_vehicle_entity(base, state.route.car) && (current_car.empty() ?
        same_route_task(state, receipt) && active_route_record(receipt) :
        resolve_entity_ref(base, current_car) == state.route.car.entity);
    const bool playable = original_player && gameplay_unpaused(base);
    const bool permitted = may_clear_submitted_route(state, receipt);
    if (release_native_allowed(state.native_release_at != 0, playable, original_car, permitted)) {
        // 给正常的退出流程留时间释放控车状态和座位。
        state.native_release_at = now;
        state.next_clear = now + 750;
        guarded_ammo_vm(base, drive_clear_tasks, actor.ped.a, actor.ped.b, 0u, 0u);
        if (!out.drive_trace) out.drive_trace = 1;
        return false;
    }
    if (!out.drive_trace) out.drive_trace = !playable ? 2 : !original_car ? 3 : !permitted ? 4 : 5;
    state.next_clear = now + 125;
    if (!state.task) return state.native_release_at != 0 && receipt.known && !active_route_record(receipt);
    const auto slot = inspect_owned_route_slots(base, state, true);
    return received_route_release(slot, receipt.known, same_route_task(state, receipt) && active_route_record(receipt));
}

V34Status start_drive(std::uintptr_t base, const Action& action, bool manual, ULONGLONG now, ScriptOutput& out) {
    if (drive_tracked()) return drive_running_v34;
    if (manual || !matches_request(base, action)) return manual ? drive_takeover_v34 : not_ready_v34;
    DriveObservation current{};
    const auto observed = read_drive_observation(base, current, now);
    if (observed != applied_v34) return observed;
    if (current.car.entity != action.tracker_entity || current.car.handle != action.tracker_handle ||
        !current.marker.same(drive_observation.marker)) return drive_stopped_v34;
    const auto here = ped_position(current.car.entity);
    if (!valid_position(here)) return not_ready_v34;
    const auto destination = road_destination(current.marker.point, here.z, [&](Position probe, Position& found) {
        const auto request = waypoint_detail::Vector{probe, 0}.cells();
        waypoint_detail::Vector node{};
        float heading = 0.0f;
        if (!guarded_ammo_vm<std::uint8_t>(base, drive_node, request.a, request.b,
            reinterpret_cast<std::uintptr_t>(&node), reinterpret_cast<std::uintptr_t>(&heading), 1u, cell(3.0f), 0u)) return false;
        found = node.value;
        return true;
    });
    if (near_drive_destination(here, destination)) return drive_arrived_v34;
    DriveObservation rechecked{};
    if (read_drive_observation(base, rechecked, now) != applied_v34 ||
        !current.car.same(rechecked.car) || !current.marker.same(rechecked.marker) ||
        !matches_request(base, action)) return not_ready_v34;
    const auto before = drive_task_snapshot(base, current.player);
    const auto status = own_drive_task_status(base, current.player);
    if (!before.known || active_route_record(before) || (status != 7 && status != -1)) return not_ready_v34;
    drive_session = {};
    drive_session.route = current;
    drive_session.destination = destination;
    drive_session.started = now;
    drive_session.ending = applied_v34;
    drive_session.active = true;
    drive_session.event = UINT16_MAX;
    const auto point = waypoint_detail::Vector{destination.point, 0}.cells();
    const auto me = current.player.ped;
    const auto car = current.car.ref;
    guarded_ammo_vm(base, drive_to_coord, me.a, me.b, car.a, car.b, point.a, point.b,
        cell(16.7f), 1u, 0u, route_style, cell(8.0f), cell(-1.0f));
    drive_session.submitted = true;
    if (!destination.snapped) out.drive_trace = 14;
    const auto issued = drive_task_snapshot(base, current.player);
    if (!active_route_record(issued)) return unconfirmed_v34;
    drive_session.record = issued.record;
    drive_session.task = issued.task;
    drive_session.event = issued.event;
    return pending_v34;
}

constexpr V34Status route_end_reason(bool manual, bool context_live, bool arrived, bool route_present,
                                     ULONGLONG now, ULONGLONG& missing_since) {
    if (manual) return drive_takeover_v34;
    if (!context_live) return drive_stopped_v34;
    if (arrived) return drive_arrived_v34;
    if (route_present) {
        missing_since = 0;
    } else if (!missing_since) {
        missing_since = now;
    } else if (now - missing_since >= 500) {
        return drive_stopped_v34;
    }
    return applied_v34;
}

bool original_route_driver(std::uintptr_t base, const DriveObservation& route) {
    const auto actor = current_resource_player(base);
    if (actor.entity != route.player.entity || actor.token.handle != route.player.token.handle ||
        actor.token.player != route.player.token.player || !same_vehicle_entity(base, route.car)) return false;
    const auto car = guarded_ammo_vm<GameRef>(base, current_vehicle, actor.ped.a, actor.ped.b, 0);
    if (car.empty() || resolve_entity_ref(base, car) != route.car.entity) return false;
    const auto driver = guarded_ammo_vm<GameRef>(base, person_in_seat, car.a, car.b, std::int32_t{-1});
    const auto occupant = driver.empty() ? 0 : resolve_entity_ref(base, driver);
    return !occupant || occupant == actor.entity;
}

// 窗口焦点只决定启动和输入。已下发的原生任务跟随脚本生命周期。
struct DrivePolicy { bool start, manual, keep; };
constexpr DrivePolicy drive_policy(bool foreground, unsigned input, bool disabled) {
    const bool live = foreground && (input & drive_live_input) != 0;
    return {live && !disabled, live && (input & drive_manual_input) != 0, !disabled};
}

V34Status drive_frame(std::uintptr_t base, bool probe, DrivePolicy policy, ULONGLONG now, ScriptOutput& out) {
    auto& state = drive_session;
    if (!state.active) {
        if (!probe) return applied_v34;
        if (drive_observation.sampled && now - drive_observation.sampled < 200) return pending_v34;
        DriveObservation observed{};
        const auto status = read_drive_observation(base, observed, now);
        drive_observation = observed;
        drive_observation.sampled = now;
        return status;
    }
    const bool manual = policy.manual;
    if (manual) {
        state.cancel_requested = true;
        state.ending = drive_takeover_v34;
    }

    const bool context_live = policy.keep;
    if (!context_live && state.ending == applied_v34) {
        state.ending = drive_stopped_v34;
        out.drive_trace = 11;
    }
    if (state.ending == applied_v34 && !gameplay_unpaused(base)) {
        state.inactive_since = state.missing_since = 0;
        if (!state.record) state.started = now;
        return state.task_seen ? drive_running_v34 : pending_v34;
    }
    // 清理只能作用于我们提交任务时的角色实体代际，即使当前角色已经切换。
    const auto& actor = state.route.player;
    bool retired = false;
    const auto entity = valid_ped(base, actor.token.handle, &retired);
    if (retired) { state = {}; return drive_stopped_v34; }
    if (entity != actor.entity || resolve_entity_ref(base, actor.ped) != entity) {
        state.ending = drive_stopped_v34;
        out.drive_trace = 8;
        return unconfirmed_v34;
    }
    const auto observed = drive_task_snapshot(base, actor);
    if (!observed.known) {
        if (state.ending != applied_v34) out.drive_trace = 6;
        return unconfirmed_v34;
    }
    if (unobserved_route_expired(state.record != 0, observed, now - state.started)) {
        out.drive_trace = 10;
        state = {};
        return unconfirmed_v34;
    }
    const bool ownership = drive_task_is_ours(state, observed);
    const auto status = state.ending == applied_v34 && ownership && !state.task ?
        own_drive_task_status(base, actor) : -1;
    if (!state.record && state.ending == applied_v34)
        return unconfirmed_v34;
    const bool replaced = active_route_record(observed) && state.record &&
        (observed.record != state.record || (state.task && observed.task && observed.task != state.task));
    if (replaced) { out.drive_trace = 7; state = {}; return unconfirmed_v34; }
    const bool running = ownership && (state.task || running_road_task(status));
    state.task_seen |= running;

    // 刚交给原生任务时，角色镜头和座位信息可能还在换挡。停止请求始终绕过这段等待。
    if (state.ending == applied_v34 && now - state.started < 1000) {
        return running && state.task ? drive_running_v34 : pending_v34;
    }

    if (state.ending == applied_v34) {
        const bool eligible = context_live && original_route_driver(base, state.route);
        Position at{};
        if (eligible) at = ped_position(state.route.car.entity);
        const auto remaining = horizontal_distance_squared(at, state.destination.point);
        const bool arrived = eligible && near_drive_destination(at, state.destination);
        waypoint_detail::Marker marker{};
        const auto marker_status = eligible && !arrived ? waypoint_detail::read_marker(base, marker) : not_ready_v34;
        const bool marked = marker_status == unconfirmed_v34 || (marker_status == applied_v34 &&
            horizontal_distance_squared(marker.point, state.route.marker.point) <= 1.0f);
        state.ending = route_end_reason(manual, context_live, arrived, marked, now, state.missing_since);
        if (state.ending == drive_stopped_v34) out.drive_trace = !context_live ? 11 : !eligible ? 12 : 13;
        if (state.ending == applied_v34 && eligible && valid_position(at) && running &&
            state.task && !state.slowed && remaining < 65.0f * 65.0f) {
            guarded_ammo_vm(base, drive_cruise, actor.ped.a, actor.ped.b, cell(8.5f));
            state.slowed = true;
        }
    }

    if (state.ending != applied_v34) {
        if (!release_drive_route(base, state, now, out)) {
            return unconfirmed_v34;
        }
        const auto ending = state.ending;
        state = {};
        return ending;
    }
    if (state.task_seen && state.task && !ownership && !active_route_record(observed)) {
        if (!state.inactive_since) state.inactive_since = now;
        if (now - state.inactive_since >= 750 && inspect_owned_route_slots(base, state, false) == RouteSlot::absent) {
            state = {};
            return drive_stopped_v34;
        }
    } else {
        state.inactive_since = 0;
    }
    if (running && state.task) return drive_running_v34;
    return pending_v34;
}

int drive_tick(std::uintptr_t base, const Action* action, unsigned input, bool foreground, ULONGLONG now,
               ScriptOutput& out) {
    __try {
        return with_ammo_lock(base, [&] {
            // 键盘和手柄在脚本帧进入时已按菜单归属汇总，避免再次读取方向键。
            const auto policy = drive_policy(foreground, input, script.disabled);
            if ((input & drive_stop_input) && drive_tracked()) {
                drive_session.cancel_requested = true;
                if (drive_session.ending == applied_v34) drive_session.ending = drive_stopped_v34;
                if (now >= drive_session.next_clear) drive_session.native_release_at = 0;
            }
            if (action) {
                out.action = policy.start ? start_drive(base, *action, policy.manual, now, out) : not_ready_v34;
                out.progress = 2;
            }
            if (drive_tracked()) return static_cast<int>(drive_frame(base, false, policy, now, out));
            if ((input & 1) && foreground && (!drive_observation.sampled || now - drive_observation.sampled >= 200))
                return static_cast<int>(drive_frame(base, true, policy, now, out));
            return -1;
        });
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        script.capabilities &= ~mask(auto_drive);
        if (drive_tracked()) drive_session.ending = drive_stopped_v34;
        out.drive_trace = 9;
        if (action) { out.action = unconfirmed_v34; out.progress = 2; }
        return unconfirmed_v34;
    }
}

constexpr float power_factor(int level) {
    return level == 1 ? 2.0f : level == 2 ? 5.0f : 1.0f;
}

// 只刷新本车的临时倍率。换车先释放旧目标，已被回收的编号不能用于恢复。
template<class Write>
V34Status update_power(ToggleTarget& previous, const ToggleTarget& current, int level, Write write) {
    const bool active = power_factor(level) != 1.0f;
    if (previous.entity && (!active || !previous.same(current))) {
        if (!write(previous, 1.0f)) return unconfirmed_v34;
        previous = {};
    }
    if (!active) return applied_v34;
    if (!current.entity || !write(current, power_factor(level))) return not_ready_v34;
    previous = current;
    return applied_v34;
}

V34Status power_frame(std::uintptr_t base, int level) {
    if (script.power_restore_fault) return unconfirmed_v34;
    if (!level && !script.power_target.entity) return applied_v34;
    __try {
        return with_ammo_lock(base, [&] {
            const auto current = level ? current_driver_vehicle(base, tracker_no_component) : ToggleTarget{};
            return update_power(script.power_target, current, level, [&](const ToggleTarget& car, float factor) {
                bool retired = false;
                if (!same_vehicle_entity(base, car, &retired)) return retired && factor == 1.0f;
                if (factor != 1.0f && (!game_foreground() || !car.same(current_driver_vehicle(base, tracker_no_component)))) return false;
                // 在原生写入前保留身份，调用中途异常也可以按原编号恢复。
                if (factor != 1.0f) script.power_target = car;
                guarded_ammo_vm(base, engine_multiplier, car.ref.a, car.ref.b, cell(factor));
                return true;
            });
        });
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        // 关闭强化能力。后续帧只尝试恢复，若恢复本身异常或脚本锁异常，停止继续写入。
        script.capabilities &= ~mask(vehicle_power);
        if (!script.power_target.entity) return unavailable_v34;
        script.power_restore_fault = !level || !ammo_lock_usable();
        return unconfirmed_v34;
    }
}

constexpr bool should_refill_nitrous(bool enabled, bool current_driver, std::uint32_t fitted_part, bool capacity) {
    return enabled && current_driver && fitted_part != 0 && capacity;
}

V34Status refill_vehicle_nitrous(std::uintptr_t base, bool requested, bool foreground, ULONGLONG now) {
    if (!requested || !foreground) { nitrous_refill = {}; return requested ? not_ready_v34 : applied_v34; }
    if (now < nitrous_refill.next) return static_cast<V34Status>(nitrous_refill.status);
    __try {
        const auto status = with_ammo_lock(base, [&] {
            const auto actor = current_resource_player(base);
            if (!actor.entity || !same_resource_player(base, actor)) return not_ready_v34;
            const auto car = current_driver_vehicle(base, tracker_no_component);
            if (!car.entity) return not_ready_v34;
            const auto item = guarded_ammo_vm<std::uint32_t>(base, read_tracker_slot, car.ref.a, car.ref.b, boost_slot);
            if (!should_refill_nitrous(requested, car.entity != 0, item,
                item && guarded_ammo_vm<std::uint8_t>(base, nitrous_present, car.ref.a, car.ref.b))) return nitrous_missing_v34;
            if (!car.same(current_driver_vehicle(base, tracker_no_component)) || !same_resource_player(base, actor)) return not_ready_v34;
            guarded_ammo_vm(base, nitrous_level, car.ref.a, car.ref.b, cell(1.0f));
            return applied_v34;
        });
        nitrous_refill = {now + 125, static_cast<std::uint8_t>(status)};
        return status;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        script.capabilities &= ~mask(unlimited_nitrous);
        return unavailable_v34;
    }
}

extern "C" int mandy_test_driving_v1() noexcept {
    {
        ToggleTarget saved{}, a{}, b{};
        a.entity = 1;
        b.entity = 2;
        int writes = 0;
        const auto record = [&](const ToggleTarget& car, float value) {
            const int sequence[] = {12, 11, 25, 21};
            return writes < 4 && sequence[writes++] == static_cast<int>(10 * car.entity + value);
        };
        if (update_power(saved, a, 1, record) != applied_v34 ||
            update_power(saved, b, 2, record) != applied_v34 ||
            update_power(saved, {}, 2, record) != not_ready_v34 ||
            update_power(saved, {}, 0, record) != applied_v34 || writes != 4 || saved.entity) return __LINE__;
        saved = a;
        if (update_power(saved, b, 2, [](const auto&, float){ return false; }) != unconfirmed_v34 ||
            !saved.same(a) || power_factor(3) != 1.0f) return __LINE__;
    }
    constexpr auto typing = drive_live_input | drive_manual_input;
    const auto background = drive_policy(false, typing, false);
    const auto resume = drive_policy(true, typing, false);
    if (!background.keep || background.start || background.manual ||
        !drive_policy(false, 0, false).keep || drive_policy(true, typing, true).keep ||
        !resume.start || !resume.manual || !resume.keep) return __LINE__;
    const Position waypoint{2000.0f, 3000.0f, 0.0f};
    const auto cold = road_destination(waypoint, 40.0f, [](Position, Position&) { return false; });
    const auto nearby = road_destination(waypoint, 40.0f, [](Position, Position& result) {
        result = {2010.0f, 3000.0f, 40.0f};
        return true;
    });
    const auto distant = road_destination(waypoint, 40.0f, [](Position, Position& result) {
        result = {2200.0f, 3000.0f, 40.0f};
        return true;
    });
    if (cold.snapped || cold.point.x != waypoint.x || cold.point.y != waypoint.y || cold.point.z != waypoint.z ||
        !nearby.snapped || nearby.point.x != 2010.0f || distant.snapped || distant.point.x != waypoint.x ||
        !near_drive_destination({2000.0f, 3000.0f, 40.0f}, cold) ||
        near_drive_destination({2010.0f, 3000.0f, 65.0f}, nearby)) return __LINE__;
    // 起步时载具和标记读值可以短暂波动。真正的失焦、接管和到达无需等待。
    ULONGLONG missing_since = 0;
    if (route_end_reason(false, true, false, false, 1100, missing_since) != applied_v34 ||
        route_end_reason(false, true, false, true, 1400, missing_since) != applied_v34 ||
        route_end_reason(false, true, false, false, 1450, missing_since) != applied_v34 ||
        route_end_reason(false, true, false, false, 1950, missing_since) != drive_stopped_v34 ||
        route_end_reason(true, true, false, false, 1950, missing_since) != drive_takeover_v34) return __LINE__;
    // 挂起的脚本事件尚未生成任务槽时，仍可通过本次发起回执停止。
    const DriveTaskSnapshot queued{1, 0, 0, 40, true};
    const DriveTaskSnapshot missing{0, 0, 0, UINT16_MAX, true};
    const DriveTaskSnapshot different{2, 7, 1, UINT16_MAX, true};
    DriveSession route{};
    route.submitted = true;
    route.record = 1;
    route.event = 40;
    if (!may_clear_submitted_route(route, queued) || may_clear_submitted_route(route, missing) ||
        may_clear_submitted_route(route, DriveTaskSnapshot{1, 0, 0, 41, true}) ||
        may_clear_submitted_route(route, different) || may_clear_submitted_route(route, DriveTaskSnapshot{})) return __LINE__;
    route.cancel_requested = true;
    route.task_seen = true;
    if (!may_clear_submitted_route(route, missing)) return __LINE__;
    route.record = 0;
    if (may_clear_submitted_route(route, missing)) return __LINE__;
    if (!unobserved_route_expired(false, missing, 750) || unobserved_route_expired(false, missing, 749) ||
        unobserved_route_expired(true, missing, 750) || unobserved_route_expired(false, queued, 750)) return __LINE__;
    if (!release_native_allowed(false, true, true, true) ||
        release_native_allowed(true, true, true, true) ||
        release_native_allowed(false, false, true, true) ||
        release_native_allowed(false, true, false, true) ||
        release_native_allowed(false, true, true, false)) return __LINE__;
    if (!received_route_release(RouteSlot::absent, true, false) ||
        received_route_release(RouteSlot::absent, true, true) ||
        received_route_release(RouteSlot::absent, false, false) ||
        received_route_release(RouteSlot::changed, true, false) ||
        received_route_release(RouteSlot::pending, true, false)) return __LINE__;
    if (!should_refill_nitrous(true, true, 1, true) || should_refill_nitrous(false, true, 1, true) ||
        should_refill_nitrous(true, false, 1, true) || should_refill_nitrous(true, true, 0, true) ||
        should_refill_nitrous(true, true, 1, false)) return __LINE__;
    if (route_end_reason(true, true, true, false, 2000, missing_since) != drive_takeover_v34 ||
        route_end_reason(false, false, false, true, 2000, missing_since) != drive_stopped_v34 ||
        route_end_reason(false, true, true, false, 2000, missing_since) != drive_arrived_v34 ||
        route_end_reason(false, true, false, true, 2000, missing_since) != applied_v34 ||
        running_road_task(7) || !running_road_task(1)) return __LINE__;
    return 0;
}
