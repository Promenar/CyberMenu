#pragma once

#include <cstdint>

namespace police_identity_v11 {

constexpr std::uint32_t police_group = 0xA49E591Cu;
enum class Command : int { observe, toggle, restore };
enum class Status : std::uint32_t {
    off, active, pending_restore, unavailable, superseded, preparing, reserved, restore_retry
};
enum class Diagnostic : std::uint32_t {
    none = 0, unsupported = 1, inactive_gameplay = 2, player_unavailable = 3,
    group_unverified = 7, write_unconfirmed = 8, original_unavailable = 9, restore_unconfirmed = 10,
    superseded = 11, native_fault = 12, already_police = 14, inherited_only = 15
};

struct Ped {
    std::uintptr_t entity{};
    std::uint32_t handle{};
    std::uint64_t ref_a{}, ref_b{}, model{};

    bool valid() const { return entity && handle && (ref_a || ref_b) && model; }
    bool operator==(Ped other) const {
        return entity == other.entity && handle == other.handle && ref_a == other.ref_a && ref_b == other.ref_b &&
            model == other.model;
    }
    bool operator!=(Ped other) const { return !(*this == other); }
};

struct Group {
    std::uintptr_t component{}, inherited{}, active{};
    std::uint32_t hash{};
    std::uint16_t index{}, cached_index{}, default_member{}, active_member{};

    bool cache_matches() const { return index == cached_index; }

    bool same_active(const Group& rhs) const {
        return component == rhs.component && active == rhs.active && hash == rhs.hash && index == rhs.index;
    }
    bool same_default(const Group& rhs) const {
        return component == rhs.component && inherited == rhs.inherited &&
            (!inherited || default_member == rhs.default_member);
    }
    bool same(const Group& rhs) const {
        return same_active(rhs) && same_default(rhs) && cached_index == rhs.cached_index &&
            (!active || active_member == rhs.active_member);
    }
};

struct MembershipNode {
    std::uintptr_t owner{};
    std::uint16_t previous{}, next{};
};

template<class Read>
bool belongs_to_group(std::uint16_t head, std::uint16_t member, std::uintptr_t field, std::uint32_t count,
                      const Read& read) {
    constexpr auto end = UINT16_MAX;
    MembershipNode node{}, following{};
    if (head == end || member == end || !read(member, node) || node.owner != field ||
        (node.next != end && (!read(node.next, following) || following.previous != member))) return false;
    const auto limit = count < end ? count : end;
    for (std::uint32_t visited = 0; visited < limit; ++visited) {
        if (node.previous == end) return member == head;
        if (member == head || node.previous == member) return false;
        const auto predecessor = node.previous;
        if (!read(predecessor, node) || !node.owner || node.next != member) return false;
        member = predecessor;
    }
    return false;
}

struct Session {
    Status status{};
    Diagnostic diagnostic{};
    Ped original_ped{};
    Group original{}, applied{};
    bool applied_observed{}, failed_enable{};
    unsigned restore_attempts{};
    std::uint64_t next_restore{};
    std::uint32_t original_evidence{};

    bool tracked() const {
        return status == Status::preparing || status == Status::active || status == Status::pending_restore ||
            status == Status::restore_retry;
    }

    template<class Game>
    void step(Game& game, Command command) {
        if (!tracked()) {
            if (command == Command::toggle) begin(game);
            return;
        }
        if (command != Command::observe) {
            status = Status::pending_restore;
            next_restore = 0;
            restore_attempts = 0;
        }
        if (status == Status::active) {
            const auto current = game.current();
            Group group{};
            if (current.valid() && current != original_ped) {
                status = Status::pending_restore;
            } else if (game.read(original_ped, group)) {
                if (group.same_active(applied) && group.active_member == applied.active_member) {
                    diagnostic = Diagnostic::none;
                    return;
                }
                finish(Status::superseded, Diagnostic::superseded);
                return;
            } else if (game.replaced(original_ped)) {
                finish(Status::superseded, Diagnostic::superseded);
                return;
            } else {
                diagnostic = Diagnostic::group_unverified;
                return;
            }
        }
        restore(game);
    }

    template<class Game>
    void begin(Game& game) {
        *this = {};
        original_ped = game.current();
        if (!original_ped.valid()) {
            finish(Status::unavailable, Diagnostic::player_unavailable);
            return;
        }
        if (!game.read(original_ped, original)) {
            finish(Status::unavailable, Diagnostic::group_unverified);
            return;
        }
        // 只记录布尔证据，禁止在日志中暴露内部指针或角色句柄。
        original_evidence = 1u | (original.active ? 2u : 0u) |
            (original.active && original.active == original.inherited ? 4u : 0u);
        if (original.hash == police_group) {
            finish(Status::unavailable, Diagnostic::already_police);
            return;
        }
        if (!original.active) {
            finish(Status::unavailable, Diagnostic::inherited_only);
            return;
        }
        if (!game.police_for(original, applied) || game.current() != original_ped) {
            finish(Status::unavailable, Diagnostic::group_unverified);
            return;
        }

        // 原生写入前保存同代实体、组件和原关系组，异常时仍可核对本次留下的改动。
        status = Status::preparing;
        failed_enable = true;
        if (!game.write(original_ped, original, applied, true)) {
            finish(Status::unavailable, Diagnostic::write_unconfirmed);
            return;
        }
        Group observed{};
        if (game.read(original_ped, observed) && observed.same_active(applied)) {
            applied = observed;
            applied_observed = true;
            if (observed.same_default(original) && game.current() == original_ped) {
                status = Status::active;
                diagnostic = Diagnostic::none;
                failed_enable = false;
                return;
            }
        }
        status = Status::pending_restore;
        restore(game);
    }

    template<class Game>
    void restore(Game& game) {
        Group observed{};
        if (!game.read(original_ped, observed, true)) {
            if (game.replaced(original_ped)) finish(Status::superseded, Diagnostic::superseded);
            else {
                status = Status::restore_retry;
                diagnostic = Diagnostic::original_unavailable;
            }
            return;
        }
        const auto original_group = observed.same_active(original);
        const auto applied_group = observed.same_active(applied) &&
            (!applied_observed || observed.active_member == applied.active_member);
        if (original_group && observed.cache_matches()) {
            if (!applied_observed && observed.active_member != original.active_member && status == Status::preparing) {
                finish(Status::superseded, Diagnostic::superseded);
                return;
            }
            finish(failed_enable ? Status::unavailable : Status::off,
                failed_enable ? Diagnostic::write_unconfirmed : Diagnostic::none);
            return;
        }
        if ((!original_group && !applied_group) ||
            (original_group && observed.active_member != original.active_member) ||
            (observed.cached_index != original.index && observed.cached_index != applied.index)) {
            finish(Status::superseded, Diagnostic::superseded);
            return;
        }
        if (applied_group) {
            applied = observed;
            applied_observed = true;
        }
        if (restore_attempts >= 3 || game.now() < next_restore || status == Status::restore_retry) return;
        status = Status::pending_restore;
        next_restore = game.now() + 750;
        ++restore_attempts;
        auto target = original;
        // 游戏脚本拥有默认组。只撤回本次显式覆盖，保留后来有效的默认组和默认成员索引。
        target.inherited = observed.inherited;
        target.default_member = observed.default_member;
        Group confirmed{};
        if (game.write(original_ped, observed, target, false) && game.read(original_ped, confirmed) &&
            confirmed.same_active(target) && confirmed.same_default(target)) {
            finish(failed_enable ? Status::unavailable : Status::off,
                failed_enable ? Diagnostic::write_unconfirmed : Diagnostic::none);
            return;
        }
        diagnostic = Diagnostic::restore_unconfirmed;
        if (restore_attempts >= 3) status = Status::restore_retry;
    }

    void finish(Status result, Diagnostic reason) {
        const auto evidence = original_evidence;
        *this = {};
        status = result;
        diagnostic = reason;
        original_evidence = evidence;
    }

    void fault() {
        if (!tracked()) {
            finish(Status::unavailable, Diagnostic::native_fault);
            return;
        }
        status = Status::restore_retry;
        diagnostic = Diagnostic::native_fault;
    }
};

}

#if defined(MANDYMENU_POLICE_IDENTITY_NATIVE)
namespace police_identity_v11 {

// 同版 Xbox 1.0.2.1 原生有效组读取与实时成员更新；已经与离线映像核对。
constexpr GameEntry get_group{0x04BCD6A0, 0xFBEB021DAC38E91Bull};
constexpr GameEntry get_group_worker{0x021454B0, 0x48E6C596A49A4E53ull};
constexpr GameEntry get_effective_group{0x00F31190, 0xED286CCBE04B08A6ull};
constexpr GameEntry relationship_component{0x00C7FF90, 0x1AFABD74D323DFFBull};
constexpr GameEntry live_group_setter{0x020861B0, 0x09051AF4548059F4ull};
constexpr GameEntry live_group_update{0x0154D240, 0x5091BB52C90759BAull};
constexpr GameEntry live_group_membership{0x0154D290, 0x5C79180B0D155FC8ull};
constexpr GameEntry live_group_ai_update{0x0154D520, 0x29AE1358A154824Full};
constexpr GameEntry relationship_group_by_hash{0x00113960, 0xAA25FC6808506738ull};
constexpr GameEntry membership_pool_init{0x05A68020, 0xA54BFC887042A0B4ull};
constexpr GameEntry membership_pool_layout{0x05540F45, 0x3591392B5C4856C2ull};
constexpr GameEntry membership_node_init{0x050CB0C0, 0x1B7850E4F0DDEA3Bull};
constexpr GameEntry select_effective_group{0x03BFE230, 0xD6DBED5A950EDACEull};
constexpr std::uintptr_t membership_lock_rva = 0x0ABBF350;
constexpr std::uintptr_t membership_pool_root = 0x0ABBF370;

Session session{};
std::uintptr_t session_base{}, verified_base{};
std::uint32_t verified_lock_displacement{};
std::atomic_flag busy = ATOMIC_FLAG_INIT;
std::atomic<std::uint32_t> last_status{}, last_diagnostic{}, last_original_evidence{};
bool membership_lock_unresolved{};

void publish() {
    last_original_evidence.store(session.original_evidence, std::memory_order_release);
    last_diagnostic.store(static_cast<std::uint32_t>(session.diagnostic), std::memory_order_release);
    last_status.store(static_cast<std::uint32_t>(session.status), std::memory_order_release);
}

bool available(std::uintptr_t base) {
    if (base && verified_base == base) return true;
    std::uint32_t displacement{};
    if (!base || !checked_build(base) || !ammo_tls_offset(base, vm_lock_enter.digest, displacement) ||
        !supported(base, {get_group, get_group_worker, get_effective_group, relationship_component,
            live_group_setter, live_group_update, live_group_membership, live_group_ai_update,
            relationship_group_by_hash, membership_pool_init, membership_pool_layout, membership_node_init,
            select_effective_group, vm_lock_leave, script_id, network_script, entity_exists, entity_from_ref,
            local_player_index, local_player_playing, waypoint_detail::switching_player, waypoint_detail::dead_or_dying}))
        return false;
    verified_lock_displacement = displacement;
    verified_base = base;
    return true;
}

struct NativeGame {
    std::uintptr_t base{};
    std::uint64_t clock{};

    std::uint64_t now() const { return clock; }
    Ped current() const {
        const auto actor = current_resource_player(base);
        if (!same_playable_player(base, actor)) return {};
        return {actor.entity, actor.token.handle, actor.ped.a, actor.ped.b, shape_v22::ped_model(actor.entity)};
    }
    bool exact(Ped ped) const {
        return ped.valid() && valid_ped(base, ped.handle) == ped.entity &&
            resolve_entity_ref(base, {ped.ref_a, ped.ref_b}) == ped.entity &&
            shape_v22::ped_model(ped.entity) == ped.model;
    }
    bool replaced(Ped ped) const {
        bool retired{};
        const auto entity = valid_ped(base, ped.handle, &retired);
        if (!entity) return retired;
        if (entity != ped.entity) return true;
        const auto model = shape_v22::ped_model(entity);
        const auto resolved = resolve_entity_ref(base, {ped.ref_a, ped.ref_b});
        return (model && model != ped.model) || (resolved && resolved != entity);
    }
    std::uintptr_t group_pointer(std::uint32_t hash) const {
        return hash ? checked_function<std::uintptr_t (*)(std::uint32_t)>(base, relationship_group_by_hash.rva)(hash) : 0;
    }
    bool group_data(std::uintptr_t group, std::uint32_t& hash, std::uint16_t& index) const {
        return group && group <= UINTPTR_MAX - 0x148 && read_game_value(group + 0x10, hash) && hash &&
            read_game_value(group + 0x146, index) && index < 300 && group_pointer(hash) == group;
    }
    bool member(std::uintptr_t group, std::uint16_t index, std::uintptr_t field) const {
        static_assert(sizeof(MembershipNode) == 0x10, "原生成员节点步长");
        std::uintptr_t pool{}, entries{}, marks{};
        std::uint32_t stride{}, count{};
        std::uint16_t head{};
        if (!read_game_value(base + membership_pool_root, pool) || !pool || pool > UINTPTR_MAX - 0x30 ||
            !read_game_value(pool, entries) || !entries || !read_game_value(pool + 8, stride) ||
            stride != sizeof(MembershipNode) || !read_game_value(pool + 0xC, count) || !count ||
            !read_game_value(pool + 0x28, marks) || !marks || !read_game_value(group + 8, head)) return false;
        const auto node_at = [&](std::uint16_t at, MembershipNode& node) {
            std::uint8_t mask{};
            const auto offset = std::uintptr_t(at) * stride;
            return at != UINT16_MAX && at < count && marks <= UINTPTR_MAX - at / 8 &&
                read_game_value(marks + at / 8, mask) && (mask & (1u << (at % 8))) &&
                entries <= UINTPTR_MAX - offset - sizeof(node) && read_game_value(entries + offset, node);
        };
        std::uint16_t head_after{};
        return belongs_to_group(head, index, field, count, node_at) &&
            read_game_value(group + 8, head_after) && head == head_after;
    }
    bool read(Ped ped, Group& out, bool permit_stale_cache = false) const {
        if (!exact(ped)) return false;
        Group value{};
        value.component = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, relationship_component.rva)(ped.handle);
        if (!value.component || value.component > UINTPTR_MAX - 0x58 ||
            !read_game_value(value.component + 0x30, value.cached_index) ||
            !read_game_value(value.component + 0x38, value.default_member) ||
            !read_game_value(value.component + 0x40, value.inherited) ||
            !read_game_value(value.component + 0x48, value.active_member) ||
            !read_game_value(value.component + 0x50, value.active)) return false;
        value.hash = guarded_ammo_vm<std::uint32_t>(base, get_group, ped.ref_a, ped.ref_b);
        std::uint32_t inherited_hash{}, active_hash{};
        std::uint16_t inherited_index{};
        if (!value.hash || (value.inherited &&
                (!group_data(value.inherited, inherited_hash, inherited_index) ||
                 !member(value.inherited, value.default_member, value.component + 0x40)))) return false;
        if (value.active && (!group_data(value.active, active_hash, value.index) || active_hash != value.hash ||
                (!permit_stale_cache && !value.cache_matches()) ||
                !member(value.active, value.active_member, value.component + 0x50))) return false;
        if (!value.active && value.inherited && value.hash != inherited_hash) return false;
        if (!exact(ped)) return false;
        out = value;
        return true;
    }
    bool police_for(const Group& from, Group& target) const {
        target = from;
        target.active = group_pointer(police_group);
        if (!group_data(target.active, target.hash, target.index) || target.hash != police_group) return false;
        target.cached_index = target.index;
        return true;
    }
    void write_native(Ped who, std::uintptr_t group) const {
        const auto lock = base + membership_lock_rva;
        const auto tid = ammo_thread_id();
        if (tid == UINT32_MAX) RaiseException(0xE04D3501u, EXCEPTION_NONCONTINUABLE, 0, nullptr);
        const auto initial = ammo_lock_owner(lock) == tid ? ammo_lock_depth(lock) : 0;
        __try {
            checked_function<void (*)(std::uintptr_t, std::uintptr_t, unsigned)>(base, live_group_setter.rva)(
                who.entity, group, 0);
        } __finally {
            if (AbnormalTermination()) {
                const auto owner = ammo_lock_owner(lock);
                const auto depth = owner == tid ? ammo_lock_depth(lock) : 0;
                if (can_return_ammo_lock(tid, owner, initial, depth)) {
                    checked_function<void (*)(std::uintptr_t)>(base, vm_lock_leave.rva)(lock);
                } else if (depth != initial || (owner == tid && depth == 0)) {
                    membership_lock_unresolved = true;
                }
            }
        }
    }
    bool write(Ped who, const Group& from, const Group& to, bool enabling) const {
        Group latest{};
        std::uint32_t hash{};
        std::uint16_t index{};
        if (membership_lock_unresolved || !to.active || !to.same_default(from) || !group_data(to.active, hash, index) ||
            hash != to.hash || index != to.index || (enabling && current() != who) || !read(who, latest, !enabling) ||
            !latest.same(from)) return false;
        // 使用实时 setter。游戏更新有效关系组索引、成员链和当前玩家的 AI 缓存。
        // 参数 0 保留默认组；脚本锁覆盖身份复核与写入，避免覆盖其间更改关系的游戏脚本。
        write_native(who, to.active);
        return true;
    }
};

int step_locked(std::uintptr_t base, Command command) {
    if (guarded_ammo_vm<int>(base, script_id) <= 0 || guarded_ammo_vm<std::uint8_t>(base, network_script)) {
        session.diagnostic = Diagnostic::inactive_gameplay;
        return 0;
    }
    NativeGame game{base, GetTickCount64()};
    session.step(game, command);
    return 1;
}

int run(std::uintptr_t base, Command command) {
    if (!session.tracked() && command != Command::toggle) return 1;
    if (!base || script.base != base || (session.tracked() && session_base != base)) return 0;
    if (!available(base) || verified_lock_displacement != script.ammo_tls_displacement ||
        script.disabled || !ammo_lock_usable()) {
        if (!session.tracked()) session.finish(Status::unavailable, Diagnostic::unsupported);
        else session.fault();
        return 1;
    }
    ULONG_PTR low{}, high{};
    GetCurrentThreadStackLimits(&low, &high);
    const auto stack = reinterpret_cast<std::uintptr_t>(&low);
    if (stack < low || stack >= high || stack - low < 24576) return 0;
    __try {
        if (ammo_thread_id() == UINT32_MAX || !gameplay_unpaused(base) ||
            (command != Command::observe && !game_foreground())) return 0;
        session_base = base;
        return with_ammo_lock(base, [&] { return step_locked(base, command); });
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        session.fault();
        return 1;
    }
}

}

extern "C" int mandy_v11_police_identity_step(std::uintptr_t base, int action) noexcept {
    using namespace police_identity_v11;
    if (action < 0 || action > static_cast<int>(Command::restore) || busy.test_and_set(std::memory_order_acquire)) return 0;
    const auto accepted = run(base, static_cast<Command>(action));
    publish();
    busy.clear(std::memory_order_release);
    return accepted;
}

extern "C" std::uint32_t mandy_v11_police_identity_status() noexcept {
    return police_identity_v11::last_status.load(std::memory_order_acquire);
}

extern "C" std::uint32_t mandy_v11_police_identity_diagnostic() noexcept {
    return police_identity_v11::last_diagnostic.load(std::memory_order_acquire);
}

extern "C" std::uint32_t mandy_v11_police_identity_original_evidence() noexcept {
    return police_identity_v11::last_original_evidence.load(std::memory_order_acquire);
}
#endif
