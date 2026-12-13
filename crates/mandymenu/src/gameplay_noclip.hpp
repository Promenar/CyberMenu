#pragma once

namespace noclip_detail {

enum class Effect { original, changed, partial, unknown };
enum class Restore { release, collision, gravity, wait };

constexpr Restore next_restore(bool collision_owned, bool gravity_owned, Effect collision, Effect gravity) {
    if (collision_owned && (collision == Effect::changed || collision == Effect::partial)) return Restore::collision;
    if (gravity_owned && gravity == Effect::changed) return Restore::gravity;
    if ((collision_owned && collision != Effect::original) || (gravity_owned && gravity != Effect::original))
        return Restore::wait;
    return Restore::release;
}

constexpr Effect restorable_collision(Effect observed, bool complete_write_verified) {
    return observed == Effect::partial && complete_write_verified ? Effect::unknown : observed;
}

constexpr Effect collision_effect(bool disabled, unsigned movement_flags) {
    constexpr auto mask = (1u << 21) | (1u << 22);
    const auto movement = movement_flags & mask;
    if (!disabled && !movement) return Effect::original;
    if (disabled && movement == mask) return Effect::changed;
    return Effect::partial;
}

constexpr float step_distance(unsigned long long elapsed_ms, bool diagonal) {
    constexpr float meters_per_ms = 0.0035f;
    const auto time_ms = elapsed_ms > 50 ? 50 : elapsed_ms;
    return static_cast<float>(time_ms) * meters_per_ms * (diagonal ? 0.70710678f : 1.0f);
}

constexpr bool step_progress(float requested_x, float requested_y, float actual_x, float actual_y) {
    const auto expected_squared = requested_x * requested_x + requested_y * requested_y;
    return expected_squared > 0.0f &&
        actual_x * requested_x + actual_y * requested_y > 0.5f * expected_squared;
}

static_assert(next_restore(false, false, Effect::unknown, Effect::unknown) == Restore::release);
static_assert(next_restore(true, true, Effect::changed, Effect::changed) == Restore::collision);
static_assert(next_restore(true, true, Effect::partial, Effect::changed) == Restore::collision);
static_assert(next_restore(true, true, Effect::unknown, Effect::changed) == Restore::gravity);
static_assert(next_restore(true, false, Effect::unknown, Effect::changed) == Restore::wait);
static_assert(next_restore(true, true, Effect::original, Effect::changed) == Restore::gravity);
static_assert(next_restore(false, true, Effect::unknown, Effect::changed) == Restore::gravity);
static_assert(next_restore(true, true, Effect::original, Effect::original) == Restore::release);
static_assert(collision_effect(false, 0x1000) == Effect::original);
static_assert(collision_effect(true, 0x600000) == Effect::changed);
static_assert(collision_effect(false, 0x600000) == Effect::partial);
static_assert(collision_effect(true, 0x200000) == Effect::partial);
static_assert(restorable_collision(Effect::partial, false) == Effect::partial);
static_assert(restorable_collision(Effect::partial, true) == Effect::unknown);
static_assert(step_distance(0, false) == 0.0f);
static_assert(step_distance(5000, false) <= 0.18f);
static_assert(step_distance(50, true) < step_distance(50, false));
static_assert(step_progress(0.056f, 0.0f, 0.051f, 0.0f));
static_assert(!step_progress(0.056f, 0.0f, 0.0f, 0.0f));
static_assert(!step_progress(0.056f, 0.0f, -0.06f, 0.0f));
static_assert(!step_progress(0.020f, 0.020f, 0.020f, -0.020f));

#ifndef MANDYMENU_NOCLIP_TEST

// 组件解析、位极性和脚本调用取自同一 6AF783D4 映像。
constexpr GameEntry set_collision{0x03C13540, 0x138B73110DCAA661ull};
constexpr GameEntry complete_collision_call{0x03C27B30, 0x966EB623FCEF7BF0ull};
constexpr GameEntry complete_collision_impl{0x03C27B50, 0x2D53DD3595AD17F0ull};
constexpr GameEntry complete_collision_flags{0x020833E0, 0x10CE5669439287C5ull};
constexpr GameEntry collision_disabled{0x03C09CA0, 0xC942AD8C171C86ACull};
constexpr GameEntry collision_disabled_impl{0x02085050, 0x576851F5DD2099D1ull};
constexpr GameEntry ped_movement{0x04E63D10, 0x891D5F4A87119752ull};
constexpr GameEntry set_gravity{0x04BD8F40, 0x71B6166BB2D64613ull};
constexpr GameEntry set_gravity_impl{0x04BE1190, 0xC84E5E670CC2FF70ull};
constexpr GameEntry ped_entity_from_ref{0x0526E340, 0x2C4E162883DEA8ADull};
constexpr GameEntry on_foot{0x04BD1280, 0xA768D3C009636911ull};
constexpr GameEntry entering_vehicle{0x04BF5B70, 0x8814C815E49DE7A7ull};
constexpr GameEntry dead_or_dying{0x04BD0030, 0xA19349AF366F1298ull};
constexpr GameEntry switching_player{0x0445FE00, 0xC93A228E7C537AF6ull};
constexpr GameEntry in_air{0x03C0DED0, 0x2117CAC2D48185B5ull};
constexpr GameEntry frozen{0x03C0DE10, 0x61664362498B7DE7ull};
constexpr GameEntry render_camera{0x03CD4260, 0x5063C0EFFFC50726ull};
constexpr GameEntry camera_rotation{0x03CD1FC0, 0xF3C4F4B3CDD50260ull};
constexpr GameEntry camera_rotation_impl{0x03CE1FF0, 0xB2599653726E94CAull};
constexpr GameEntry set_coords{0x03C136D0, 0xCE8EDECC2F588A96ull};
constexpr GameEntry set_coords_impl{0x01B74440, 0xAF096D916E29F5C6ull};

struct Vector {
    Position value;
    float padding;
};
static_assert(sizeof(Vector) == sizeof(GameRef));

struct Target {
    ToggleTarget ped;
    std::uintptr_t player;

    bool same(const Target& other) const {
        return player == other.player && ped.same(other.ped);
    }
};

struct State {
    Target owner{};
    bool collision_owned{};
    bool gravity_owned{};
    bool collision_verified{};
    bool active{};
    bool inhibited{};
    bool faulted{};
    float height{};
    ULONGLONG motion_time{};
    ULONGLONG next_restore{};
    unsigned collision_restore_attempts{};
    unsigned gravity_restore_attempts{};

    bool tracked() const { return collision_owned || gravity_owned; }
};

State state{};

void mark_fault() {
    state.active = false;
    state.faulted = true;
    script.capabilities &= ~mask(noclip);
}

std::uintptr_t resolve_movement(std::uintptr_t base, std::uint32_t handle) {
    return checked_function<std::uintptr_t (*)(std::uint32_t)>(base, ped_movement.rva)(handle);
}

bool same_ped(std::uintptr_t base, const ToggleTarget& target, bool* retired = nullptr) {
    return target.entity && valid_ped(base, target.handle, retired) == target.entity &&
        resolve_entity_ref(base, target.ref) == target.entity &&
        checked_function<std::uintptr_t (*)(const GameRef*)>(base, ped_entity_from_ref.rva)(&target.ref) == target.entity &&
        target.component && resolve_movement(base, target.handle) == target.component;
}

Target walking_player(std::uintptr_t base, bool initial) {
    if (!game_foreground() || guarded_ammo_vm<std::uint8_t>(base, switching_player)) return {};
    const auto token = player_token(base);
    const auto entity = valid_ped(base, token.handle);
    const auto ref = player(base);
    if (!token.player || !entity || ref.empty()) return {};
    const ToggleTarget target{ref, entity, resolve_movement(base, token.handle), token.handle};
    if (!same_ped(base, target) ||
        guarded_ammo_vm<std::uint8_t>(base, in_vehicle, ref.a, ref.b, 0u, 0u, 0u) ||
        guarded_ammo_vm<std::uint8_t>(base, entering_vehicle, ref.a, ref.b) ||
        guarded_ammo_vm<std::uint8_t>(base, dead_or_dying, ref.a, ref.b, 1u) ||
        !guarded_ammo_vm<std::uint8_t>(base, on_foot, ref.a, ref.b) ||
        guarded_ammo_vm<std::uint8_t>(base, frozen, ref.a, ref.b)) return {};
    if (initial && guarded_ammo_vm<std::uint8_t>(base, in_air, ref.a, ref.b)) return {};
    const auto after = player_token(base);
    return after.player == token.player && after.handle == token.handle &&
        same_ped(base, target) ? Target{target, token.player} : Target{};
}

struct Observation {
    Effect collision;
    Effect gravity;
    bool external_gravity;
    bool retired;
};

Observation observe(std::uintptr_t base, const ToggleTarget& target) {
    bool retired = false;
    const Observation unknown{Effect::unknown, Effect::unknown, false, false};
    if (!same_ped(base, target, &retired)) return {unknown.collision, unknown.gravity, false, retired};
    std::uint32_t movement_flags = 0, gravity_flags = 0;
    std::uint8_t entity_flags = 0;
    const auto disabled = guarded_ammo_vm<std::uint8_t>(base, collision_disabled, target.ref.a, target.ref.b);
    if (disabled > 1 || !read_game_value(target.entity + 0x31, entity_flags) ||
        !read_game_value(target.component + 0x234, movement_flags) ||
        !read_game_value(target.component + 0x220, gravity_flags) || !same_ped(base, target)) return unknown;
    const auto collision = (disabled == ((entity_flags & 2) == 0)) ?
        collision_effect(disabled != 0, movement_flags) : Effect::unknown;
    return {collision, movement_flags & 0x10000000 ? Effect::changed : Effect::original,
            (gravity_flags & 0x1000) != 0, false};
}

void clear_owner() {
    state.owner = {};
    state.collision_owned = false;
    state.gravity_owned = false;
    state.collision_verified = false;
    state.active = false;
    state.motion_time = 0;
    state.next_restore = 0;
    state.collision_restore_attempts = 0;
    state.gravity_restore_attempts = 0;
}

void restore_effect(std::uintptr_t base, const GameRef& ref, bool collision) {
    __try {
        if (collision) guarded_ammo_vm(base, set_collision, ref.a, ref.b, 1u, 1u);
        else guarded_ammo_vm(base, set_gravity, ref.a, ref.b, 1u);
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        mark_fault();
    }
}

bool restore_owner(std::uintptr_t base, ULONGLONG now) {
    state.active = false;
    const auto target = state.owner.ped;
    auto observed = observe(base, target);
    if (observed.retired) {
        clear_owner();
        return true;
    }
    if (observed.collision == Effect::original) state.collision_owned = false;
    if (observed.gravity == Effect::original) state.gravity_owned = false;
    if (!state.tracked()) {
        clear_owner();
        return true;
    }
    if (now < state.next_restore) return false;
    const bool try_collision = state.collision_owned && state.collision_restore_attempts < 3;
    const bool try_gravity = state.gravity_owned && state.gravity_restore_attempts < 3;
    const auto next = next_restore(try_collision, try_gravity,
        restorable_collision(observed.collision, state.collision_verified), observed.gravity);
    if (next == Restore::wait || next == Restore::release) return false;
    state.next_restore = now + 250;
    const auto ref = target.ref;
    if (next == Restore::collision) {
        // 此次恢复写入发生异常时，后续允许修复由该调用留下的同代部分状态。
        state.collision_verified = false;
        ++state.collision_restore_attempts;
        restore_effect(base, ref, true);
        if (!ammo_lock_usable()) return false;
        observed = observe(base, target);
        if (observed.retired) {
            clear_owner();
            return true;
        }
        if (observed.collision == Effect::original) state.collision_owned = false;
    }
    // 重力只恢复本次取得的私有位。即使碰撞结果未确认，也尝试恢复已确认可读的重力位。
    if (try_gravity && observed.gravity == Effect::changed) {
        ++state.gravity_restore_attempts;
        restore_effect(base, ref, false);
        if (!ammo_lock_usable()) return false;
        observed = observe(base, target);
    }
    if (observed.gravity == Effect::original) state.gravity_owned = false;
    if (state.tracked()) return false;
    clear_owner();
    return true;
}

V34Status apply(std::uintptr_t base, const Target& current, ULONGLONG now) {
    const auto sampled = observe(base, current.ped);
    if (sampled.collision != Effect::original || sampled.gravity != Effect::original || sampled.external_gravity)
        return unconfirmed_v34;
    const auto start = ped_position(current.ped.entity);
    if (!valid_position(start) || !walking_player(base, true).same(current) || !game_foreground())
        return not_ready_v34;

    state.owner = current;
    state.height = start.z;
    state.motion_time = now;
    const auto ref = current.ped.ref;
    state.gravity_owned = true;
    guarded_ammo_vm(base, set_gravity, ref.a, ref.b, 0u);
    const auto gravity = observe(base, current.ped);
    if (gravity.gravity != Effect::changed || gravity.external_gravity ||
        gravity.collision != Effect::original || !walking_player(base, true).same(current) || !game_foreground()) {
        state.inhibited = true;
        restore_owner(base, now);
        return unconfirmed_v34;
    }
    state.collision_owned = true;
    guarded_ammo_vm(base, set_collision, ref.a, ref.b, 0u, 1u);
    const auto after = observe(base, current.ped);
    if (after.collision != Effect::changed || after.gravity != Effect::changed ||
        after.external_gravity || !walking_player(base, false).same(current) || !game_foreground()) {
        state.inhibited = true;
        restore_owner(base, now);
        return unconfirmed_v34;
    }
    state.collision_verified = true;
    state.active = true;
    return applied_v34;
}

bool move(std::uintptr_t base, const Target& current, ULONGLONG now, bool allowed) {
    const auto elapsed = now - state.motion_time;
    state.motion_time = now;
    const auto position = ped_position(current.ped.entity);
    if (!valid_position(position) || std::abs(position.z - state.height) > 0.35f) return false;
    if (!allowed || !elapsed || !guarded_ammo_vm<std::uint8_t>(base, render_camera)) return true;

    const auto pressed = [](int key) { return (GetAsyncKeyState(key) & 0x8000) != 0; };
    const int forward = static_cast<int>(pressed('W')) - static_cast<int>(pressed('S'));
    const int right = static_cast<int>(pressed('D')) - static_cast<int>(pressed('A'));
    if (!forward && !right) return true;
    const auto rotation = guarded_ammo_vm<Vector>(base, camera_rotation, 2u).value;
    if (!std::isfinite(rotation.z) || std::abs(rotation.z) > 360.0f) return false;
    const auto radians = rotation.z * 0.01745329252f;
    const auto sine = std::sin(radians), cosine = std::cos(radians);
    const auto distance = step_distance(elapsed, forward && right);
    const Position destination{
        position.x + distance * (right * cosine - forward * sine),
        position.y + distance * (right * sine + forward * cosine),
        state.height,
    };
    if (destination.x == position.x && destination.y == position.y) return true;
    if (!valid_position(destination) || !walking_player(base, false).same(current) || !game_foreground()) return false;
    const auto guard = observe(base, current.ped);
    if (guard.collision != Effect::changed || guard.gravity != Effect::changed ||
        guard.external_gravity || !game_foreground()) return false;
    const Vector vector{destination, 0.0f};
    GameRef packed{};
    std::memcpy(&packed, &vector, sizeof(packed));
    const auto ref = current.ped.ref;
    guarded_ammo_vm(base, set_coords, ref.a, ref.b, packed.a, packed.b, 0u, 0u, 0u, cell(0.0f));
    if (!same_ped(base, current.ped)) return false;
    const auto after = ped_position(current.ped.entity);
    return valid_position(after) && step_progress(destination.x - position.x, destination.y - position.y,
        after.x - position.x, after.y - position.y) && std::abs(after.x - destination.x) <= 0.025f &&
        std::abs(after.y - destination.y) <= 0.025f && std::abs(after.z - destination.z) <= 0.10f;
}

V34Status update(std::uintptr_t base, bool requested, bool allow_movement) {
    const auto now = GetTickCount64();
    if (!requested) state.inhibited = false;
    if (!state.tracked() && !requested) return applied_v34;
    const auto current = requested && !state.faulted ? walking_player(base, !state.tracked()) : Target{};
    if (state.tracked()) {
        const bool remains = requested && current.same(state.owner);
        if (state.active && remains) {
            const auto observed = observe(base, current.ped);
            if (observed.collision == Effect::changed && observed.gravity == Effect::changed &&
                !observed.external_gravity && move(base, current, now, allow_movement))
                return applied_v34;
            state.inhibited = true;
        }
        if (!restore_owner(base, now)) return unconfirmed_v34;
        if (!requested) return applied_v34;
        if (state.faulted) return unavailable_v34;
        return remains ? unconfirmed_v34 : not_ready_v34;
    }
    if (state.faulted) return unavailable_v34;
    if (!current.ped.entity) return not_ready_v34;
    if (state.inhibited) return unconfirmed_v34;
    return apply(base, current, now);
}

#endif
} // namespace noclip_detail

#ifndef MANDYMENU_NOCLIP_TEST

bool noclip_supported(std::uintptr_t base) {
    using namespace noclip_detail;
    return supported(base, {set_collision, complete_collision_call, complete_collision_impl, complete_collision_flags,
        collision_disabled, collision_disabled_impl, ped_movement, set_gravity, set_gravity_impl, entity_from_ref,
        ped_entity_from_ref, in_vehicle, entering_vehicle, dead_or_dying, on_foot, frozen, in_air, switching_player,
        render_camera, camera_rotation, camera_rotation_impl, set_coords, set_coords_impl});
}

bool noclip_tracked() { return noclip_detail::state.tracked(); }

void reset_noclip() { noclip_detail::state = {}; }

V34Status noclip_frame(std::uintptr_t base, bool requested, bool allow_movement) {
    __try {
        // 只在已有单机脚本入口运行。失焦仍保留清理调用。
        if (!requested && !noclip_tracked()) {
            noclip_detail::state.inhibited = false;
            return applied_v34;
        }
        return with_ammo_lock(base, [&] {
            return noclip_detail::update(base, requested && game_foreground(), allow_movement);
        });
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        noclip_detail::mark_fault();
        return noclip_tracked() ? unconfirmed_v34 : unavailable_v34;
    }
}

#endif
