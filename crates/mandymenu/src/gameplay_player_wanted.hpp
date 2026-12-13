namespace wanted_local {
// Xbox 1.0.2.1 的 0xC6E004E4798B2EC7 只修改指定角色组件的 +0x14 bit5。
constexpr GameEntry disable_wanted{0x03E91860, 0xF7ED85AC436DC4D3ull};
constexpr GameEntry disable_wanted_impl{0x03E95710, 0x008269F1FDC4E6CEull};
constexpr GameEntry component_for_entity{0x020A0320, 0x2C86CA2F1F2C4B13ull};
constexpr GameEntry component_for_handle{0x00D01E10, 0xF493019FD84E3E31ull};
constexpr GameEntry clear_wanted{0x03E83400, 0xCDC4D4CDCEE14FF6ull};
constexpr GameEntry clear_wanted_impl{0x03EB8530, 0x3CDECAB0E225A0D0ull};
constexpr GameEntry clear_wanted_score{0x05828B60, 0x272E0AFB11057DC2ull};
constexpr GameEntry get_wanted_level{0x03E885A0, 0x9CCDB6992C479EE8ull};
constexpr GameEntry get_wanted_level_impl{0x0053C100, 0x5E6C57B593DB75F2ull};
constexpr GameEntry get_wanted_score{0x03E88620, 0xDB6D0875DE386825ull};
constexpr GameEntry get_wanted_score_impl{0x03EAF350, 0xE7CF9EED7EB65111ull};
constexpr GameEntry component_for_score{0x0053C150, 0xF76A351B2CB6D215ull};
constexpr GameEntry component_for_score_handle{0x04F68B80, 0xDA6ACE23B1E8F80Aull};
constexpr std::uint32_t disable_bit = 0x20u;
constexpr std::uintptr_t flags_offset = 0x14;

struct Binding {
    ResourcePlayer actor{};
    std::uintptr_t component{};

    bool same(const Binding& other) const {
        return actor.entity == other.actor.entity && component == other.component &&
            actor.token.player == other.actor.token.player && actor.token.handle == other.actor.token.handle &&
            actor.ped.a == other.actor.ped.a && actor.ped.b == other.actor.ped.b;
    }
};

enum class Identity { unknown, live, retired };
struct Observed {
    Identity identity{};
    std::uint32_t flags{};
};
struct Wanted {
    int level{-1}, score{-1};
    constexpr bool known() const { return level >= 0 && level <= 6 && score >= 0; }
    constexpr bool clear() const { return level == 0 && score == 0; }
};
struct Policy {
    Binding owner{};
    ULONGLONG clear_retry{};
    bool owns_disable{}, faulted{};
} state{};

bool supports(std::uintptr_t base) {
    return supported(base, {disable_wanted, disable_wanted_impl, component_for_entity, component_for_handle,
        clear_wanted, clear_wanted_impl, clear_wanted_score, get_wanted_level, get_wanted_level_impl,
        get_wanted_score, get_wanted_score_impl, component_for_score, component_for_score_handle,
        local_player_index, local_player_playing, waypoint_detail::switching_player, waypoint_detail::dead_or_dying,
        entity_exists, entity_from_ref});
}

bool tracked() { return state.owner.component || state.faulted; }
void reset() { state = {}; }

std::uintptr_t component(std::uintptr_t base, std::uint32_t handle) {
    return checked_function<std::uintptr_t (*)(std::uint32_t)>(base, component_for_handle.rva)(handle);
}

Observed observe(std::uintptr_t base, const Binding& target) {
    bool retired = false;
    const auto entity = valid_ped(base, target.actor.token.handle, &retired);
    if (retired) return {Identity::retired};
    if (!entity || target.actor.entity != entity || resolve_entity_ref(base, target.actor.ped) != entity ||
        !ammo_entity_exists(base, target.actor.ped)) return {};
    const auto current = component(base, target.actor.token.handle);
    if (!current) return {};
    if (current != target.component) return {Identity::retired};
    std::uint32_t flags = 0;
    if (!read_game_value(current + flags_offset, flags)) return {};
    return {Identity::live, flags};
}

// 原剧情已置位时只读保留。只撤销本菜单实际尝试过、且仍属于原角色组件的写入。
template <typename Observe, typename Write>
V34Status release(Policy& policy, const Observe& read, const Write& write) {
    if (policy.owns_disable) {
        const auto old = read(policy.owner);
        if (old.identity == Identity::unknown) return unconfirmed_v34;
        if (old.identity == Identity::live && (old.flags & disable_bit) && !write(policy.owner, false, nullptr))
            return unconfirmed_v34;
    }
    policy.owner = {};
    policy.owns_disable = false;
    policy.clear_retry = 0;
    return applied_v34;
}

template <typename Observe, typename Write, typename Check, typename Clear>
V34Status reconcile(Policy& policy, const Binding& current, bool requested, ULONGLONG now,
                    const Observe& read, const Write& write, const Check& check, const Clear& clear) {
    if (!requested || policy.faulted) {
        const auto restored = release(policy, read, write);
        if (restored != applied_v34) return restored;
        if (requested) return unconfirmed_v34;
        policy.faulted = false;
        return applied_v34;
    }
    if (!current.component) return not_ready_v34;
    if (!policy.owner.same(current)) {
        const auto restored = release(policy, read, write);
        if (restored != applied_v34) return restored;
        policy.owner = current;
    }
    const auto live = read(current);
    if (live.identity != Identity::live) return unconfirmed_v34;
    const bool disabled = (live.flags & disable_bit) != 0;
    if (!disabled) policy.owns_disable = false;
    const auto wanted = check(current);
    if (!wanted.known()) return unconfirmed_v34;
    if (!disabled && !write(current, true, &policy.owns_disable)) return unconfirmed_v34;
    if (wanted.clear()) return applied_v34;
    if (now < policy.clear_retry) return unconfirmed_v34;
    policy.clear_retry = now + 250;
    if (!clear(current)) return unconfirmed_v34;
    const auto after = check(current);
    if (!after.clear()) return unconfirmed_v34;
    policy.clear_retry = 0;
    return applied_v34;
}

V34Status run(std::uintptr_t base, bool requested, ULONGLONG now) {
    if (!gameplay_unpaused(base)) return tracked() ? pending_v34 : not_ready_v34;
    Binding current{};
    if (requested && !state.faulted) {
        const auto actor = current_resource_player(base);
        if (same_playable_player(base, actor)) current = {actor, component(base, actor.token.handle)};
    }
    const auto read = [&](const Binding& target) { return observe(base, target); };
    const auto write = [&](const Binding& target, bool desired, bool* attempted) {
        if (desired && !same_playable_player(base, target.actor)) return false;
        const auto before = read(target);
        if (before.identity != Identity::live) return false;
        if (((before.flags & disable_bit) != 0) == desired) return true;
        if (attempted) *attempted = true;
        guarded_ammo_vm(base, disable_wanted, target.actor.ped.a, target.actor.ped.b, desired ? 1u : 0u);
        const auto after = read(target);
        return after.identity == Identity::live && ((after.flags & disable_bit) != 0) == desired;
    };
    const auto check = [&](const Binding& target) {
        if (!same_playable_player(base, target.actor) || read(target).identity != Identity::live) return Wanted{};
        const auto ped = target.actor.ped;
        return Wanted{guarded_ammo_vm<int>(base, get_wanted_level, ped.a, ped.b),
                      guarded_ammo_vm<int>(base, get_wanted_score, ped.a, ped.b)};
    };
    const auto clear = [&](const Binding& target) {
        if (!same_playable_player(base, target.actor) || read(target).identity != Identity::live) return false;
        guarded_ammo_vm(base, clear_wanted, target.actor.ped.a, target.actor.ped.b);
        return true;
    };
    return reconcile(state, current, requested, now, read, write, check, clear);
}

V34Status frame(std::uintptr_t base, bool requested, ULONGLONG now) {
    if (!requested && !tracked()) return applied_v34;
    if (!ammo_lock_usable()) return tracked() ? unconfirmed_v34 : unavailable_v34;
    __try {
        const auto result = with_ammo_lock(base, [&] { return run(base, requested, now); });
        return ammo_lock_usable() ? result : unconfirmed_v34;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        // 写入先登记所有权，异常后只允许安全锁内的回读和恢复。
        state.faulted = true;
        return unconfirmed_v34;
    }
}

int test_policy() {
    Policy policy{};
    const Binding a{{{1, 3}, {3, 4}, 6}, 7};
    const Binding b{{{1, 5}, {5, 8}, 9}, 10};
    const Binding replacement{a.actor, 11};
    Observed flags_a{Identity::live, 0x101u}, flags_b{Identity::live, 0x221u};
    Wanted wanted_a{0, 0}, wanted_b{0, 0};
    unsigned writes = 0, clears = 0;
    bool skip_clear = false, lose_write_confirmation = false, reject_write = false;
    const auto read = [&](const Binding& item) { return item.same(a) ? flags_a : flags_b; };
    const auto write = [&](const Binding& item, bool desired, bool* attempted) {
        if (reject_write) return false;
        auto& flags = item.same(a) ? flags_a.flags : flags_b.flags;
        if (attempted) *attempted = true;
        flags = (flags & ~disable_bit) | (desired ? disable_bit : 0u);
        ++writes;
        return !lose_write_confirmation;
    };
    const auto check = [&](const Binding& item) { return item.same(a) ? wanted_a : wanted_b; };
    const auto clear = [&](const Binding& item) {
        ++clears;
        if (!skip_clear) (item.same(a) ? wanted_a : wanted_b) = {0, 0};
        return true;
    };
    auto step = [&](const Binding& item, bool on, ULONGLONG when) {
        return reconcile(policy, item, on, when, read, write, check, clear);
    };

    if (a.same(b) || a.same(replacement) || !a.same(a) || Wanted{-1, 0}.known() || Wanted{0, 1}.clear())
        return __LINE__;
    if (step(a, true, 1) != applied_v34 || flags_a.flags != 0x121u || writes != 1 || clears != 0)
        return __LINE__;
    wanted_a.score = 8;
    if (step(a, true, 2) != applied_v34 || clears != 1 || !wanted_a.clear()) return __LINE__;
    flags_a.flags |= 0x400u;
    if (step(b, true, 3) != applied_v34 || flags_a.flags != 0x501u || flags_b.flags != 0x221u ||
        writes != 2 || policy.owns_disable) return __LINE__;
    if (step({}, false, 4) != applied_v34 || flags_b.flags != 0x221u || writes != 2)
        return __LINE__;

    if (step(a, true, 5) != applied_v34) return __LINE__;
    flags_a.identity = Identity::unknown;
    if (step(b, true, 6) != unconfirmed_v34 || !policy.owner.same(a) || writes != 3) return __LINE__;
    policy.faulted = true;
    if (step({}, false, 7) != unconfirmed_v34 || !policy.faulted || !policy.owns_disable) return __LINE__;
    flags_a.identity = Identity::retired;
    if (step({}, false, 8) != applied_v34 || policy.faulted || policy.owns_disable || writes != 3)
        return __LINE__;

    flags_a = {Identity::live, 0x101u};
    wanted_a = {1, 10};
    skip_clear = true;
    if (step(a, true, 9) != unconfirmed_v34 || clears != 2 || !policy.owns_disable ||
        step(a, true, 10) != unconfirmed_v34 || clears != 2) return __LINE__;
    skip_clear = false;
    if (step(a, true, 259) != applied_v34 || clears != 3 ||
        step({}, false, 260) != applied_v34 || flags_a.flags != 0x101u || !wanted_a.clear()) return __LINE__;

    lose_write_confirmation = true;
    if (step(a, true, 261) != unconfirmed_v34 || flags_a.flags != 0x121u || !policy.owns_disable)
        return __LINE__;
    lose_write_confirmation = false;
    if (step({}, false, 262) != applied_v34 || flags_a.flags != 0x101u) return __LINE__;

    if (step(b, true, 263) != applied_v34 || policy.owns_disable) return __LINE__;
    flags_b.flags &= ~disable_bit;
    if (step(b, true, 264) != applied_v34 || !policy.owns_disable ||
        step({}, false, 265) != applied_v34 || flags_b.flags != 0x201u) return __LINE__;

    reject_write = true;
    if (step(a, true, 266) != unconfirmed_v34 || policy.owns_disable) return __LINE__;
    flags_a.flags |= disable_bit;
    reject_write = false;
    if (step({}, false, 267) != applied_v34 || flags_a.flags != 0x121u) return __LINE__;
    return 0;
}
} // namespace wanted_local
