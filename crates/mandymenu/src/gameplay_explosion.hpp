#pragma once

namespace explosion_v25 {
enum Result : int { retry, submitted, no_actor, unsupported, unconfirmed };
static_assert(retry == 0 && submitted == 1 && no_actor == 2 && unsupported == 3 && unconfirmed == 4);

// Xbox 1.0.2.1。原生包装器读取两槽 Vector3，之后是类型、伤害倍率、音效、隐形、震动。
constexpr GameEntry add_explosion{0x03C04930, 0x400475244C803132ull};
constexpr GameEntry add_explosion_worker{0x0593BE00, 0xAD17F16A22196FDBull};
constexpr GameEntry script_scene_active{0x04BF56C0, 0x8CBC5349F22842ACull};
constexpr GameEntry script_scene_worker{0x01D7B350, 0xFB32F3E7D4650259ull};
constexpr GameEntry script_scene_check{0x01D7B380, 0x6B33A169446BC05Full};

bool supports(std::uintptr_t base, std::uint32_t& displacement) {
    return base && checked_build(base) && ammo_tls_offset(base, vm_lock_enter.digest, displacement) &&
        matches(base, player_ref, 32, 0x8128038485788DD0ull) &&
        supported(base, {add_explosion, add_explosion_worker, script_scene_active, script_scene_worker, script_scene_check,
            vm_lock_leave, script_id, network_script, local_player_index, local_player_playing, entity_exists, entity_from_ref,
            waypoint_detail::dead_or_dying, waypoint_detail::switching_player, waypoint_detail::get_coords});
}

constexpr bool stack_ready(std::uintptr_t low, std::uintptr_t high, std::uintptr_t stack) {
    return low && low <= stack && stack < high && stack - low >= 24576;
}

bool action_input_active() {
    const auto window = GetForegroundWindow();
    return game_foreground() && window == GetForegroundWindow() && !GetPropA(window, "Darner.SettingsInput");
}

template <typename Resolve, typename Send>
Result submit(const Resolve& resolve, const Send& send) {
    Position point{};
    if (!resolve(point) || !valid_position(point) || (point.x == 0.0f && point.y == 0.0f && point.z == 0.0f))
        return no_actor;
    point.z -= 0.25f;
    if (!valid_position(point)) return no_actor;
    const auto coordinates = waypoint_detail::Vector{point, 0.0f}.cells();
    // 使用原生普通爆炸和正常伤害倍率，不修改角色的无敌状态。
    send(coordinates.a, coordinates.b, 0u, cell(1.0f), 1u, 0u, cell(0.0f));
    return submitted;
}

Result run_locked(std::uintptr_t base) {
    if (guarded_ammo_vm<std::uint8_t>(base, network_script)) return no_actor;
    if (guarded_ammo_vm<std::int32_t>(base, script_id) <= 0) return retry;
    return submit([&](Position& point) {
        if (!action_input_active() || !gameplay_unpaused(base)) return false;
        const auto actor = current_resource_player(base);
        // 原版场景占用时拒绝，不依赖当前使用哪一个摄像机。
        if (!same_resource_player(base, actor) || guarded_ammo_vm<std::uint8_t>(base, script_scene_active)) return false;
        point = guarded_ammo_vm<waypoint_detail::Vector>(base, waypoint_detail::get_coords,
            actor.ped.a, actor.ped.b, 0u).value;
        return resolve_entity_ref(base, actor.ped) == actor.entity && same_resource_player(base, actor) &&
            action_input_active();
    }, [&](Cell xy, Cell z, Cell tag, Cell damage, Cell audible, Cell invisible, Cell shake) {
        guarded_ammo_vm(base, add_explosion, xy, z, tag, damage, audible, invisible, shake);
    });
}

template <typename Run>
Result protected_call(const Run& run) {
    __try {
        return run();
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return unconfirmed;
    }
}
}

extern "C" int mandy_v25_explosion_supported(std::uintptr_t base) noexcept {
    std::uint32_t displacement = 0;
    return explosion_v25::supports(base, displacement) ? 1 : 0;
}

extern "C" int mandy_v25_explode_player(std::uintptr_t base) noexcept {
    using namespace explosion_v25;
    std::uint32_t displacement = 0;
    if (!supports(base, displacement)) return unsupported;
    return protected_call([&]() -> Result {
        if (!action_input_active() || !gameplay_unpaused(base)) return no_actor;
        if (script.base != base) return retry;
        if (script.ammo_tls_displacement != displacement) return unsupported;
        if (script.disabled || !ammo_lock_usable()) return unconfirmed;

        ULONG_PTR low = 0, high = 0;
        GetCurrentThreadStackLimits(&low, &high);
        const auto stack = reinterpret_cast<std::uintptr_t>(&low);
        if (!stack_ready(low, high, stack) || ammo_thread_id() == UINT32_MAX) return retry;
        const auto result = with_ammo_lock(base, [&] { return run_locked(base); });
        return ammo_lock_usable() ? result : unconfirmed;
    });
}

extern "C" int mandy_v25_explosion_test() noexcept {
    using namespace explosion_v25;
    if (mandy_v25_explosion_supported(0) || mandy_v25_explode_player(0) != unsupported ||
        !stack_ready(4096, 65536, 28672) || stack_ready(4096, 65536, 28671) ||
        stack_ready(4096, 65536, 4095) || stack_ready(4096, 65536, 65536)) return __LINE__;
    unsigned calls = 0;
    bool packet_matches = false;
    const auto point = [](Position& position) { position = {8.5f, -2.0f, 12.75f}; return true; };
    const auto send = [&](Cell xy, Cell z, Cell tag, Cell damage, Cell audible, Cell invisible, Cell shake) {
        ++calls;
        packet_matches = xy == (cell(-2.0f) << 32 | cell(8.5f)) && z == cell(12.5f) &&
            tag == 0 && damage == cell(1.0f) && audible == 1 && invisible == 0 && shake == cell(0.0f);
    };
    if (submit(point, send) != submitted || !packet_matches || calls != 1) return __LINE__;
    if (submit([](Position&) { return false; }, send) != no_actor || calls != 1) return __LINE__;
    if (submit([](Position& p) { p = {}; return true; }, send) != no_actor || calls != 1) return __LINE__;
    if (submit([](Position& p) { p = {1.0f, 2.0f, std::nanf("")}; return true; }, send) != no_actor ||
        calls != 1) return __LINE__;
    const auto fault = protected_call([&] {
        return submit(point, [&](Cell, Cell, Cell, Cell, Cell, Cell, Cell) {
            ++calls;
            RaiseException(0xE0252501u, 0, 0, nullptr);
        });
    });
    if (fault != unconfirmed || calls != 2) return __LINE__;
    return 0;
}
