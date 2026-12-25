// 当前载具、当前角色及天气的原生桥，调用入口按本机 1.0.2.1 校验。
namespace wardrobe_v22 { GameRef ref_of(std::uintptr_t base, std::uintptr_t ped); }

namespace scene_v22 {
constexpr GameEntry read_lock{0x04A86480, 0xAC6ABACCAAE1C87Eull};
constexpr GameEntry write_lock{0x04A92FE0, 0xE22370FBABECB87Bull};
constexpr GameEntry door_core{0x00FC5030, 0xE7EDDA7D5820CF2Eull};
constexpr GameEntry set_flag{0x04BD8670, 0x12E6CEC60E5C7757ull};
constexpr GameEntry set_flag_core{0x01267310, 0x4381AABDBF0C7CB5ull};
constexpr GameEntry config_store{0x04EF6280, 0xE7F448606BEC1887ull};
constexpr auto stay_in_car = 215u;
constexpr auto can_drop_props = 310u;
constexpr GameEntry get_health{0x03C09F50, 0xDFA9132C154A0B6Full};
constexpr GameEntry get_max_health{0x03C0A3E0, 0x179B492DEA508D79ull};
constexpr GameEntry set_health{0x03C13BE0, 0x9E1F656B2CF3741Bull};
constexpr GameEntry health_core{0x03C273D0, 0x1B50664954ACEE79ull};
constexpr GameEntry god_read_core{0x03C30B50, 0x5532EFDA5499C240ull};
constexpr GameEntry god_write_core{0x03C26990, 0xF9BFB5C2EC06766Eull};
constexpr GameEntry god_make_ref{0x002A6520, 0x9E115E360E4B4541ull};
constexpr GameEntry god_managed_ped{0x051CCAF0, 0x95A15772DB6742B8ull};
constexpr GameEntry god_script_source{0x011712A0, 0x66DBD5D7D2ABD225ull};
constexpr GameEntry god_add_source{0x01A33B30, 0x8F5B5FC1FDA3CB3Full};
constexpr GameEntry god_remove_source{0x019D0A70, 0xD2EBD36788DA4037ull};
constexpr GameEntry god_write_shared{0x0157B6A0, 0xB558641FFD6C2FD0ull};
constexpr std::uintptr_t god_registry_rva = 0x0A94B7A8;
constexpr std::uint32_t god_source_tag = 0x1886F0A3; // joaat("mandymenu_player_god_lease")
constexpr GameEntry set_weather{0x03E920D0, 0xBDADCC0199D82C6Bull};
constexpr GameEntry weather_core{0x03E950F0, 0xF57FB1CD3E017DC7ull};
constexpr GameEntry previous_weather{0x03E86EC0, 0xA8FE4D592FF96CE1ull};
constexpr GameEntry next_weather{0x03E86810, 0x878C06F851D211EEull};
constexpr GameEntry clear_persist{0x03E83470, 0xA29202886C6B312Eull};
constexpr GameEntry get_forced{0x03E88890, 0x83A846E7E58E5FF4ull};

struct Lease {
    ToggleTarget target{};
    int original{};
    ULONGLONG retry{};
    int desired{};
};

// 只撤销本功能确实写入的值。实体退役或脚本已更改该值时放弃旧记录。
template<class Read, class Write>
bool release(Lease& lease, ULONGLONG now, Read read, Write write) {
    if (!lease.target.entity) return true;
    const auto actual = read(lease.target);
    if (actual == -2 || (actual >= 0 && actual != lease.desired)) {
        lease = {};
        return true;
    }
    if (actual < 0 || now < lease.retry) return false;
    lease.retry = now + 250;
    if (!write(lease.target, lease.original) || read(lease.target) != lease.original) return false;
    lease = {};
    return true;
}

template<class Read, class Write>
bool hold(Lease& lease, const ToggleTarget& target, int desired, Read read, Write write) {
    if (!target.entity) return false;
    const auto actual = read(target);
    if (actual == desired) return true;
    if (actual < 0) return false;
    if (!lease.target.entity) lease = {target, actual, 0, desired};
    return write(target, desired) && read(target) == desired;
}

enum class GodPath : std::uint8_t { unknown, managed, shared };
enum class GodKey : std::uint8_t { unknown, absent, present };

struct GodSource {
    std::int32_t script{};
    GodPath path{};

    bool valid() const { return script > 0 && path != GodPath::unknown; }

    bool same(GodSource other) const {
        return valid() && script == other.script && path == other.path;
    }
};

struct GodLease {
    Lease record{};
    GodSource source{};
};

struct GodLeases {
    // 普通的两位主角需要两个槽。额外槽容纳仍无法确认退役的旧世代。
    GodLease actors[8]{};

    bool tracked() const {
        for (const auto& actor : actors) {
            if (actor.record.target.entity) return true;
        }
        return false;
    }
};

Lease doors{}, anti_jack{}, no_drops{};
GodLeases god{};
std::uint32_t write_faults{}, cleanup_blocked{};
bool tracked(Feature feature) {
    if (cleanup_blocked & mask(feature)) return false;
    switch(feature) {
        case lock_doors: return doors.target.entity || anti_jack.target.entity;
        case lock_accessories: return no_drops.target.entity != 0;
        case player_god: return god.tracked();
        default: return false;
    }
}
std::uint32_t health_owner{};
std::uintptr_t health_entity{};
int health_floor{};

int compare_identity(std::uintptr_t base, const ToggleTarget& target, bool car) {
    bool retired = false;
    const auto entity = car ? valid_entity(base, target.handle, vehicle_kind, &retired) : valid_ped(base, target.handle, &retired);
    if (retired || (entity && entity != target.entity)) return -2;
    if (!entity || resolve_entity_ref(base, target.ref) != entity) return -1;
    return 0;
}

ToggleTarget controlled(std::uintptr_t base) {
    const auto actor = current_resource_player(base);
    if (!actor.entity || !same_resource_player(base, actor) ||
        !guarded_ammo_vm<std::uint8_t>(base, gameplay_camera_active)) return {};
    return {actor.ped, actor.entity, 0, actor.token.handle};
}

int primary_flag(std::uintptr_t base, const ToggleTarget& target, unsigned flag) {
    const int identity = compare_identity(base, target, false);
    if (identity) return identity;
    const auto component = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, config_store.rva)(target.handle);
    std::uint8_t bits = 0;
    if (!component || !read_game_value(component + 0x10 + flag / 8, bits)) return -1;
    return (bits >> (flag % 8)) & 1u;
}

bool set_primary_flag(std::uintptr_t base, const ToggleTarget& target, unsigned flag, int value) {
    if (compare_identity(base, target, false) != 0) return false;
    guarded_ammo_vm(base, set_flag, target.ref.a, target.ref.b, flag, value);
    return true;
}

V34Status door_frame(std::uintptr_t base, bool requested, ULONGLONG now) {
    const auto car = requested ? current_driver_vehicle(base, tracker_no_component) : ToggleTarget{};
    const auto ped = car.entity ? controlled(base) : ToggleTarget{};
    const auto door_read = [&](const ToggleTarget& target) {
        const int identity = compare_identity(base, target, true);
        return identity ? identity : guarded_ammo_vm<int>(base, read_lock, target.ref.a, target.ref.b);
    };
    const auto door_write = [&](const ToggleTarget& target, int value) {
        if (compare_identity(base, target, true) != 0 || value < 0 || value > 2) return false;
        guarded_ammo_vm(base, write_lock, target.ref.a, target.ref.b, value);
        return true;
    };
    const auto ped_read = [&](const ToggleTarget& target) { return primary_flag(base, target, stay_in_car); };
    const auto ped_write = [&](const ToggleTarget& target, int value) { return set_primary_flag(base, target, stay_in_car, value); };
    bool restored = true;
    if (!ped.entity || !doors.target.same(car)) restored = release(doors, now, door_read, door_write);
    if (!ped.entity || !anti_jack.target.same(ped)) restored = release(anti_jack, now, ped_read, ped_write) && restored;
    if (!restored) return unconfirmed_v34;
    if (!requested) return applied_v34;
    if (!ped.entity || !car.same(current_driver_vehicle(base, tracker_no_component))) return not_ready_v34;
    const auto game_lock = door_read(car);
    // 任务锁和防盗器使用其它模式。保留该模式，只补角色防拖拽。
    const auto locked = game_lock > 2 || hold(doors, car, 2, door_read, door_write);
    const auto stays = hold(anti_jack, ped, 1, ped_read, ped_write);
    return locked && stays ? applied_v34 : unconfirmed_v34;
}

bool same_god_ped(const ToggleTarget& a, const ToggleTarget& b) {
    return a.entity && a.entity == b.entity && a.handle && a.handle == b.handle;
}

enum class GodIssue : std::uint8_t {
    none, player_unavailable, damage_unconfirmed, leases_full, health_unavailable, health_unconfirmed,
    source_unconfirmed
};

struct GodDecision {
    V34Status result;
    GodIssue issue;
    bool cleanup_pending;
};

template<class Refresh, class Path, class OwnedKey, class Read, class Write>
GodDecision reconcile_god(GodLeases& leases, bool requested, const ToggleTarget& current,
                          const ToggleTarget& known_player, std::int32_t source, ULONGLONG now,
                          Refresh refresh, Path path, OwnedKey owned_key, Read read, Write write) {
    GodLease* owner = nullptr;
    GodLease* available = nullptr;
    bool cleanup_pending = false;
    for (auto& actor : leases.actors) {
        auto& record = actor.record;
        if (record.target.entity) {
            if (requested && same_god_ped(record.target, known_player)) {
                owner = &actor;
                continue;
            }
            if ((!requested || known_player.entity) && now >= record.retry) {
                const auto identity = refresh(record.target);
                if (identity == -2) actor = {};
                else if (identity >= 0 && path(record.target) == actor.source.path) {
                    if (actor.source.path == GodPath::managed) {
                        const auto observed = owned_key(record.target, actor.source);
                        if (observed == GodKey::absent ||
                            (observed == GodKey::present && write(record.target, record.original, actor.source, [] {}) &&
                             owned_key(record.target, actor.source) == GodKey::absent)) actor = {};
                        else record.retry = now + 250;
                    } else if (actor.source.same({source, GodPath::shared})) {
                        const auto restore = [&](const ToggleTarget& target, int value) {
                            return write(target, value, actor.source, [] {});
                        };
                        if (release(record, now, read, restore)) actor = {};
                        else record.retry = now + 250;
                    } else record.retry = now + 250;
                } else {
                    record.retry = now + 250;
                }
            }
            cleanup_pending = cleanup_pending || record.target.entity != 0;
        }
        if (!available && !record.target.entity) available = &actor;
    }
    if (!requested) return {cleanup_pending ? unconfirmed_v34 : applied_v34, GodIssue::none, cleanup_pending};
    if (!current.entity) return {not_ready_v34, GodIssue::player_unavailable, cleanup_pending};
    if (owner) owner->record.target = current;  // 同代引用转换时保留原始状态及写入来源。
    const auto actual = read(current);
    if (actual == 0) return {applied_v34, GodIssue::none, cleanup_pending};
    if (actual < 0) return {unconfirmed_v34, GodIssue::damage_unconfirmed, cleanup_pending};
    const GodSource origin{source, source > 0 ? path(current) : GodPath::unknown};
    if (!origin.valid() || (owner && owner->source.path != origin.path))
        return {unconfirmed_v34, GodIssue::source_unconfirmed, cleanup_pending};
    if (owner && !owner->source.same(origin) &&
        (origin.path != GodPath::managed || owned_key(current, owner->source) != GodKey::absent))
        return {unconfirmed_v34, GodIssue::source_unconfirmed, cleanup_pending};
    if (!owner) owner = available;
    if (!owner) return {unconfirmed_v34, GodIssue::leases_full, cleanup_pending};
    // 预检完成后、原生实际调用前登记。异常时仍保留归还所需的来源。
    if (!write(current, 0, origin, [&] { *owner = {{current, actual, 0, 0}, origin}; }) ||
        read(current) != 0 ||
        (origin.path == GodPath::managed && owned_key(current, origin) != GodKey::present))
        return {unconfirmed_v34, GodIssue::damage_unconfirmed, cleanup_pending};
    return {applied_v34, GodIssue::none, cleanup_pending};
}

int refresh_god_ref(std::uintptr_t base, ToggleTarget& target) {
    const auto identity = compare_identity(base, target, false);
    if (identity != -1 || valid_ped(base, target.handle) != target.entity) return identity;
    const auto ref = wardrobe_v22::ref_of(base, target.entity);
    if (ref.empty()) return -1;
    target.ref = ref;
    return compare_identity(base, target, false);
}

std::uintptr_t god_ped_context(std::uintptr_t base, const ToggleTarget& target, GodPath& path) {
    path = GodPath::unknown;
    std::uint8_t kind{};
    if (!target.entity || valid_ped(base, target.handle) != target.entity ||
        !read_game_value(target.entity + 0x30, kind) || kind != 3) return 0;
    // 03C26990 按 managed 记录选择脚本专属来源或共用抗伤位。
    const auto record = checked_function<std::uintptr_t (*)(std::uintptr_t)>(base, god_managed_ped.rva)(target.entity);
    path = record ? GodPath::managed : GodPath::shared;
    return record && record <= UINTPTR_MAX - 0x40 ? record + 0x10 : 0;
}

struct GodSourceTable {
    std::uint32_t buckets{}, occupied{};
    std::uintptr_t cells{};
};

struct GodSourceBucket {
    std::uint8_t control[16]{};
    std::uint64_t keys[16]{};
};
static_assert(sizeof(GodSourceTable) == 16 && sizeof(GodSourceBucket) == 0x90);

constexpr std::uint64_t god_source_key(std::int32_t source) {
    return (std::uint64_t(god_source_tag) << 32) | static_cast<std::uint32_t>(source);
}

GodKey god_key_in_table(std::uintptr_t context, std::uint64_t key) {
    GodSourceTable table{};
    if (!context || !read_game_value(context + 0x18, table)) return GodKey::unknown;
    if (!table.buckets) return table.occupied == 0 ? GodKey::absent : GodKey::unknown;
    if (table.buckets > 1024 || (table.buckets & (table.buckets - 1)) ||
        !table.cells || (table.cells & 0xFu) || table.occupied > table.buckets * 16 ||
        table.cells > UINTPTR_MAX - std::uintptr_t(table.buckets) * sizeof(GodSourceBucket)) return GodKey::unknown;
    bool found = false;
    unsigned occupied = 0;
    for (unsigned i = 0; i < table.buckets; ++i) {
        GodSourceBucket bucket{};
        if (!read_game_value(table.cells + std::uintptr_t(i) * sizeof(bucket), bucket)) return GodKey::unknown;
        for (unsigned slot = 0; slot < 16; ++slot) {
            if (bucket.control[slot] >= 0x80u) continue;
            ++occupied;
            found = found || bucket.keys[slot] == key;
        }
    }
    if (occupied != table.occupied) return GodKey::unknown;
    return found ? GodKey::present : GodKey::absent;
}

std::uintptr_t god_registry_lock(std::uintptr_t base) {
    std::uintptr_t registry{};
    return read_game_value(base + god_registry_rva, registry) && registry && registry <= UINTPTR_MAX - 0x1B0
        ? registry + 0x198 : 0;
}

template<class Operation>
auto guard_god_registry(std::uintptr_t base, std::uintptr_t lock, bool acquire, const Operation& operation)
    -> decltype(operation()) {
    const auto thread = ammo_thread_id();
    if (thread == UINT32_MAX || !ammo_lock_usable()) {
        RaiseException(0xE04D3501u, EXCEPTION_NONCONTINUABLE, 0, nullptr);
    }
    const auto initial = ammo_lock_owner(lock) == thread ? ammo_lock_depth(lock) : 0;
    volatile bool entered = false;
    __try {
        if (acquire) {
            checked_function<void (*)(std::uintptr_t)>(base, vm_lock_enter.rva)(lock);
            entered = true;
        }
        return operation();
    } __finally {
        const auto owner = ammo_lock_owner(lock);
        const auto depth = owner == thread ? ammo_lock_depth(lock) : 0;
        if (can_return_ammo_lock(thread, owner, initial, depth)) {
            checked_function<void (*)(std::uintptr_t)>(base, vm_lock_leave.rva)(lock);
        } else if (entered || depth != initial || (owner == thread && depth == 0)) {
            mark_ammo_lock_unresolved();
        }
    }
}

GodKey god_managed_key(std::uintptr_t base, const ToggleTarget& target, GodSource origin) {
    const auto lock = god_registry_lock(base);
    if (!lock || origin.path != GodPath::managed || !origin.valid() || compare_identity(base, target, false) != 0)
        return GodKey::unknown;
    return guard_god_registry(base, lock, true, [&] {
        GodPath path{};
        const auto context = god_ped_context(base, target, path);
        return god_key_in_table(context, god_source_key(origin.script));
    });
}

V34Status god_result(GodDecision outcome, ULONGLONG now) {
    static GodIssue last_issue{};
    static bool last_cleanup{};
    static ULONGLONG next_report{};
    if (now >= next_report && (outcome.issue != last_issue || outcome.cleanup_pending != last_cleanup)) {
        if (outcome.cleanup_pending != last_cleanup) {
            OutputDebugStringW(outcome.cleanup_pending ? L"MandyMenu player god: prior state restoration pending" :
                L"MandyMenu player god: prior state restoration settled");
        }
        if (outcome.issue != last_issue) {
            constexpr const wchar_t* messages[]{
                L"MandyMenu player god: current player validation settled",
                L"MandyMenu player god: current playable player unavailable",
                L"MandyMenu player god: current damage flag could not be confirmed",
                L"MandyMenu player god: prior restoration records fill all slots",
                L"MandyMenu player god: current health sample unavailable",
                L"MandyMenu player god: current health write could not be confirmed",
                L"MandyMenu player god: current script does not own the damage protection"
            };
            OutputDebugStringW(messages[static_cast<unsigned>(outcome.issue)]);
        }
        last_issue = outcome.issue;
        last_cleanup = outcome.cleanup_pending;
        next_report = now + 1000;
    }
    return outcome.result;
}

V34Status god_frame(std::uintptr_t base, bool requested, ULONGLONG now) {
    const auto actor = requested ? current_resource_player(base) : ResourcePlayer{};
    const auto playable = requested && same_playable_player(base, actor);
    const auto ped = playable ? ToggleTarget{actor.ped, actor.entity, 0, actor.token.handle} : ToggleTarget{};
    auto known_player = ped;
    if (requested && !playable) {
        const auto token = player_token(base);
        if (token.player && token.handle && valid_ped(base, token.handle) == token.player)
            known_player = {{}, token.player, 0, token.handle};
    }
    const auto read = [&](const ToggleTarget& target) {
        const auto identity = compare_identity(base, target, false);
        if (identity) return identity;
        const auto actual = guarded_ammo_vm<std::uint8_t>(base, can_be_damaged, target.ref.a, target.ref.b);
        const auto confirmed = compare_identity(base, target, false);
        return confirmed ? confirmed : static_cast<int>(actual != 0);
    };
    const auto path = [&](const ToggleTarget& target) {
        GodPath actual{};
        if (compare_identity(base, target, false) == 0) god_ped_context(base, target, actual);
        return actual;
    };
    const auto owned_key = [&](const ToggleTarget& target, GodSource origin) {
        return god_managed_key(base, target, origin);
    };
    const auto write = [&](const ToggleTarget& target, int value, GodSource origin, const auto& before_write) {
        if (value == 0 && (!same_god_ped(target, ped) || !same_playable_player(base, actor))) return false;
        const auto source = guarded_ammo_vm<std::int32_t>(base, script_id);
        if (source <= 0 || !origin.valid()) return false;
        if (origin.path == GodPath::shared) {
            if (!origin.same({source, path(target)})) return false;
            before_write();
            // 与 03C26990 的无管理记录分支调用同一原生函数。
            checked_function<void (*)(std::uintptr_t, bool)>(base, god_write_shared.rva)(target.entity, value == 0);
            return origin.same({guarded_ammo_vm<std::int32_t>(base, script_id), path(target)});
        }
        const auto lock = god_registry_lock(base);
        if (!lock || compare_identity(base, target, false) != 0 || (value == 0 && source != origin.script))
            return false;
        const auto wrote = guard_god_registry(base, lock, true, [&] {
            GodPath actual{};
            const auto context = god_ped_context(base, target, actual);
            const auto key = god_source_key(origin.script);
            if (!context || actual != GodPath::managed ||
                god_key_in_table(context, key) != (value == 0 ? GodKey::absent : GodKey::present)) return false;
            if (value == 0) {
                const auto token = player_token(base);
                if (token.player != actor.token.player || token.handle != actor.token.handle ||
                    checked_function<std::int32_t (*)()>(base, god_script_source.rva)() != source) return false;
            }
            // 低层写入再持有同一把锁。单独核对其递归层，异常时外层仍可归还自己的锁。
            guard_god_registry(base, lock, false, [&] {
                if (value == 0) {
                    before_write();
                    checked_function<void (*)(std::uintptr_t, int, std::uint32_t)>(base, god_add_source.rva)(
                        context, 1, god_source_tag);
                } else {
                    checked_function<void (*)(std::uintptr_t, int, std::uint64_t)>(base, god_remove_source.rva)(
                        context, 1, key);
                }
            });
            return true;
        });
        return wrote && ammo_lock_usable();
    };
    const auto source = guarded_ammo_vm<std::int32_t>(base, script_id);
    const auto reconcile = reconcile_god(god, requested, ped, known_player, source, now,
        [&](ToggleTarget& target) { return refresh_god_ref(base, target); }, path, owned_key, read, write);
    if (!requested) {
        health_owner = 0;
        health_entity = 0;
        health_floor = 0;
        return god_result(reconcile, now);
    }

    if (!playable || !same_playable_player(base, actor)) {
        // 临死与复活可能沿用一个句柄。新一轮游玩重新采样生命值。
        health_floor = 0;
        return god_result({not_ready_v34, GodIssue::player_unavailable, reconcile.cleanup_pending}, now);
    }
    if (health_owner != ped.handle || health_entity != ped.entity) {
        health_owner = ped.handle;
        health_entity = ped.entity;
        health_floor = 0;
    }
    if (reconcile.result != applied_v34) return god_result(reconcile, now);
    // 暂停时只维持原生抗伤位，等待游戏恢复后再处理正常游玩中的直接扣血。
    if (!gameplay_unpaused(base)) return god_result(reconcile, now);
    const auto hp = guarded_ammo_vm<int>(base, get_health, ped.ref.a, ped.ref.b);
    const auto maximum = guarded_ammo_vm<int>(base, get_max_health, ped.ref.a, ped.ref.b, 0u);
    if (hp <= 0 || maximum <= 0 || maximum > 10000 || hp > maximum) {
        health_floor = 0;
        return god_result({not_ready_v34, GodIssue::health_unavailable, reconcile.cleanup_pending}, now);
    }
    health_floor = std::min(health_floor, maximum);
    if (hp >= health_floor) {
        health_floor = hp;
        return god_result(reconcile, now);
    }
    // 电子烟等脚本直接扣血绕过抗伤位。角色切换会重新采样，保留正常治疗结果。
    if (!same_playable_player(base, actor)) {
        health_floor = 0;
        return god_result({not_ready_v34, GodIssue::player_unavailable, reconcile.cleanup_pending}, now);
    }
    guarded_ammo_vm(base, set_health, ped.ref.a, ped.ref.b, health_floor, Cell{0}, Cell{0}, 0u, 0u);
    const auto after = guarded_ammo_vm<int>(base, get_health, ped.ref.a, ped.ref.b);
    if (after >= health_floor && same_playable_player(base, actor)) return god_result(reconcile, now);
    return god_result({unconfirmed_v34, GodIssue::health_unconfirmed, reconcile.cleanup_pending}, now);
}

constexpr std::uint32_t label_hash(const char* text) {
    std::uint32_t h = 0;
    for (; *text; ++text) { h += static_cast<std::uint8_t>(*text); h += h << 10; h ^= h >> 6; }
    h += h << 3; h ^= h >> 11;
    return h + (h << 15);
}
static_assert(god_source_tag == label_hash("mandymenu_player_god_lease"));

constexpr struct WeatherChoice {
    std::uint32_t standard, remapped;
} types[] {
    {0, 0},
    {label_hash("clear"), label_hash("am_clear")},
    {label_hash("clouds"), label_hash("am_mixed_light")},
    {label_hash("rain"), label_hash("am_rain")},
    {label_hash("thunder"), label_hash("am_thunder_storm")},
    {label_hash("foggy"), label_hash("am_fog")}
};
struct Weather {
    std::uint32_t target{}, vanilla{}, original_forced{}, locked_hash{};
    unsigned last_type{};
    ULONGLONG next{};
    bool was_locked{}, faulted{};
    V34Status status{pending_v34};
} weather{};

std::uint32_t forced_weather(std::uintptr_t base) {
    std::uint32_t persist = 0, other = 0;
    guarded_ammo_vm(base, get_forced, reinterpret_cast<Cell>(&persist), reinterpret_cast<Cell>(&other));
    return persist;
}
std::uint32_t observed_weather(std::uintptr_t base) {
    return guarded_ammo_vm<std::uint32_t>(base, next_weather);
}
void force(std::uintptr_t base, std::uint32_t key, bool persist) {
    guarded_ammo_vm(base, set_weather, key, 1u, persist ? 1u : 0u, 0u, cell(0.0f), 2u, 0u);
}
V34Status release_weather(std::uintptr_t base) {
    const auto forced = forced_weather(base);
    if (weather.target && forced == weather.target) {
        if (weather.original_forced) {
            if (weather.original_forced != forced) force(base, weather.original_forced, true);
            if (forced_weather(base) != weather.original_forced) return unconfirmed_v34;
        } else {
            guarded_ammo_vm(base, clear_persist);
            // 先尝试回到原循环，再尝试游戏当前选中的循环位置。
            if (forced_weather(base) && weather.vanilla) force(base, weather.vanilla, false);
            if (forced_weather(base)) {
                const auto cycle = observed_weather(base);
                if (cycle && cycle != forced) force(base, cycle, false);
            }
            if (forced_weather(base)) return unconfirmed_v34;
        }
    }
    weather = {};
    return applied_v34;
}
V34Status apply_weather(std::uintptr_t base, std::uint32_t key, unsigned choice) {
    if (!key) return not_ready_v34;
    const auto prior_forced = forced_weather(base);
    if (!weather.target) {
        weather.vanilla = observed_weather(base);
        weather.original_forced = prior_forced;
    }
    // 原生天气可能映射到当前季节；用强制槽和实际显示的天气同时确认。
    force(base, key, true);
    if (choice > 0 && choice < sizeof(types)/sizeof(types[0]) && forced_weather(base)==prior_forced &&
        observed_weather(base)!=key && observed_weather(base)!=types[choice].remapped) {
        const auto fallback=types[choice].remapped;
        if (fallback) force(base,fallback,true);
    }
    const auto shown = observed_weather(base);
    const auto prev = guarded_ammo_vm<std::uint32_t>(base, previous_weather);
    const auto applied = forced_weather(base);
    const bool matching = shown == key || (choice < sizeof(types)/sizeof(types[0]) && choice > 0 &&
        shown == types[choice].remapped) || (applied && applied != prior_forced);
    if (!applied || !matching || shown != prev || applied != shown) {
        if (applied && applied != prior_forced) weather.target = applied;
        return unconfirmed_v34;
    }
    weather.target = shown;
    weather.last_type = choice;
    return applied_v34;
}
V34Status weather_action(std::uintptr_t base, const Action& action) {
    __try {
        return with_ammo_lock(base, [&] {
            if (!matches_request(base, action) || !controlled(base).entity) return not_ready_v34;
            if (!action.preset) {
                const auto result=release_weather(base);
                weather.next=GetTickCount64()+500;
                return result;
            }
            const unsigned index = action.preset;
            if (index >= sizeof(types) / sizeof(types[0])) return unavailable_v34;
            const auto result = apply_weather(base, types[index].standard, index);
            weather.status=result;
            weather.next=GetTickCount64()+500;
            if (result == applied_v34 && weather.was_locked) weather.locked_hash = weather.target;
            return result;
        });
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        weather.faulted=true;
        script.capabilities &= ~mask(manual_weather);
        return unconfirmed_v34;
    }
}
V34Status weather_frame(std::uintptr_t base, unsigned input, ULONGLONG now) {
    if (input & 0x40u) return pending_v34; // 游戏失焦时保留已确认的覆盖，等回到游戏再处理。
    if (weather.faulted) return unconfirmed_v34;
    if (!(input & 0x80u) && !weather.was_locked) return applied_v34;
    if (now < weather.next) return weather.status;
    weather.next = now + 500;
    __try {
        weather.status = with_ammo_lock(base, [&] {
            if (!controlled(base).entity) return not_ready_v34;
            if (!(input & 0x80u)) {
                const auto result=release_weather(base);
                if (result!=applied_v34) weather.next=now+500;
                return result;
            }
            const unsigned preset = input & 7u;
            if (!weather.was_locked) {
                weather.was_locked = true;
                weather.locked_hash = preset > 0 && preset <= 5 ? types[preset].standard : observed_weather(base);
            }
            if (weather.target && weather.target == forced_weather(base) &&
                weather.target == observed_weather(base) && (!preset || preset == weather.last_type)) return applied_v34;
            const auto key = preset > 0 && preset <= 5 ? types[preset].standard : weather.locked_hash;
            return apply_weather(base, key, preset);
        });
        return weather.status;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        weather.faulted=true;
        script.capabilities &= ~mask(manual_weather);
        return unconfirmed_v34;
    }
}

bool door_supported(std::uintptr_t base) {
    return supported(base, {read_lock, write_lock, door_core, set_flag, set_flag_core, config_store,
                           current_vehicle, in_vehicle, person_in_seat, visible_damage_vehicle_from_ref});
}
bool weather_supported(std::uintptr_t base) {
    return supported(base, {set_weather, weather_core, previous_weather, next_weather, clear_persist, get_forced});
}
bool god_supported(std::uintptr_t base) {
    return supported(base, {get_health, get_max_health, set_health, health_core, set_invincible, can_be_damaged,
        god_read_core, god_write_core, god_make_ref, god_managed_ped, god_script_source,
        god_add_source, god_remove_source, god_write_shared, script_id, entity_from_ref});
}

template<class Fn>
V34Status safe_tick(std::uintptr_t base, Feature feature, const Fn& callback) {
    __try { return with_ammo_lock(base, callback); }
    __except (EXCEPTION_EXECUTE_HANDLER) {
        const auto bit=mask(feature);
        const auto owned=tracked(feature);
        if (write_faults & bit) cleanup_blocked|=bit;
        write_faults|=bit;
        script.capabilities&=~bit;
        return owned?unconfirmed_v34:unavailable_v34;
    }
}

int check_leases() noexcept {
    Lease lease{};
    ToggleTarget car{};
    car.entity = 1;
    int status = 1, writes = 0;
    const auto read = [&](const auto&) { return status; };
    const auto write = [&](const auto&, int value) { status = value; ++writes; return true; };
    if (!hold(lease, car, 2, read, write) || writes != 1 || lease.original != 1) return __LINE__;
    if (!hold(lease, car, 2, read, write) || writes != 1) return __LINE__;
    if (!release(lease, 0, read, write) || status != 1 || lease.target.entity) return __LINE__;
    if (!hold(lease, car, 2, read, write)) return __LINE__;
    status = 5;  // 剧情已经接管防盗器状态。
    if (!release(lease, 1, read, write) || status != 5 || writes != 3) return __LINE__;
    status = 1;
    if (!hold(lease, car, 2, read, write)) return __LINE__;
    status = -2;  // 原实体已退役。
    if (!release(lease, 1, read, write) || writes != 4) return __LINE__;
    {
        GodLeases leases{};
        const ToggleTarget a{{1, 2}, 101, 0, 0x00460011};
        const ToggleTarget b{{3, 4}, 102, 0, 0x00860012};
        struct Actor {
            ToggleTarget live;
            int damage{1};
            int writes{};
            bool readable{true};
            bool retain_native_protection{};
            bool write_fails{};
        };
        Actor first{a}, second{b};
        const auto actor_of = [&](const ToggleTarget& target) -> Actor& {
            return target.entity == a.entity ? first : second;
        };
        const auto refresh = [&](ToggleTarget& target) {
            const auto& actor = actor_of(target);
            if (!same_god_ped(actor.live, target)) return -2;
            if (!actor.readable) return -1;
            target.ref = actor.live.ref;
            return 0;
        };
        const auto read_damage = [&](const ToggleTarget& target) {
            const auto& actor = actor_of(target);
            if (!same_god_ped(actor.live, target)) return -2;
            return actor.readable && actor.live.same(target) ? actor.damage : -1;
        };
        const auto write_damage = [&](const ToggleTarget& target, int damage, GodSource, const auto& before_write) {
            auto& actor = actor_of(target);
            if (read_damage(target) < 0) return false;
            before_write();
            ++actor.writes;
            if (actor.write_fails) return false;
            if (!actor.retain_native_protection) actor.damage = damage;
            return true;
        };
        const auto step = [&](bool requested, const ToggleTarget& target, const ToggleTarget& known, ULONGLONG tick) {
            return reconcile_god(leases, requested, target, known, 41, tick, refresh,
                [](const ToggleTarget&) { return GodPath::shared; },
                [](const ToggleTarget&, GodSource) { return GodKey::unknown; }, read_damage, write_damage);
        };
        if (step(true, a, a, 1000).result != applied_v34 || first.damage != 0 || first.writes != 1) return __LINE__;
        first.readable = false;
        const auto handoff = step(true, b, b, 1500);
        if (handoff.result != applied_v34 || !handoff.cleanup_pending || second.damage != 0 || second.writes != 1)
            return __LINE__;
        first.readable = true;
        first.retain_native_protection = true;
        first.live.ref = {7, 8};
        const auto failed_release = step(true, b, b, 1750);
        if (failed_release.result != applied_v34 || !failed_release.cleanup_pending ||
            first.damage != 0 || first.writes != 2 || second.writes != 1) return __LINE__;
        if (step(true, b, b, 1840).result != applied_v34 || first.writes != 2 ||
            !step(true, b, b, 2000).cleanup_pending || first.writes != 3) return __LINE__;
        first.retain_native_protection = false;
        second.readable = false;
        const auto returned = step(true, first.live, first.live, 2100);
        if (returned.result != applied_v34 || !returned.cleanup_pending || first.writes != 3 || first.damage != 0)
            return __LINE__;
        if (step(true, {}, first.live, 2200).result != not_ready_v34 || first.writes != 3) return __LINE__;
        if (step(false, {}, {}, 2350).result != unconfirmed_v34 || first.damage != 1 || !leases.tracked()) return __LINE__;
        second.readable = true;
        second.live.ref = {9, 10};
        if (step(false, {}, {}, 2600).result != applied_v34 || second.damage != 1 || leases.tracked()) return __LINE__;

        if (step(true, first.live, first.live, 2700).result != applied_v34 || !leases.tracked()) return __LINE__;
        const auto before_reuse = first.writes;
        first.live.handle += (1u << 22);
        first.live.ref = {11, 12};
        first.damage = 1;
        if (step(true, first.live, first.live, 2800).result != applied_v34 ||
            first.writes != before_reuse + 1 || first.damage != 0) return __LINE__;
        if (step(false, {}, {}, 2900).result != applied_v34 || first.damage != 1 || leases.tracked()) return __LINE__;
        first.write_fails = true;
        const auto write_failure = step(true, first.live, first.live, 3000);
        if (write_failure.result != unconfirmed_v34 || write_failure.issue != GodIssue::damage_unconfirmed ||
            first.damage != 1 || !leases.tracked()) return __LINE__;
        first.write_fails = false;
        if (step(true, first.live, first.live, 3100).result != applied_v34 || first.damage != 0 ||
            step(false, {}, {}, 3200).result != applied_v34 || first.damage != 1) return __LINE__;
    }
    {
        GodLeases full{};
        for (unsigned i = 0; i < sizeof(full.actors) / sizeof(full.actors[0]); ++i) {
            full.actors[i] = {{{{1, 2}, 123 + i, 0, 1000 + i}, 1, 0, 0}, {41, GodPath::shared}};
        }
        const ToggleTarget current{{3, 4}, 102, 0, 0x00860012};
        int new_writes = 0;
        const auto blocked = reconcile_god(full, true, current, current, 41, 2000,
            [](ToggleTarget&) { return -1; }, [](const ToggleTarget&) { return GodPath::shared; },
            [](const ToggleTarget&, GodSource) { return GodKey::unknown; }, [](const ToggleTarget&) { return 1; },
            [&](const ToggleTarget&, int, GodSource, const auto&) { ++new_writes; return true; });
        if (blocked.result != unconfirmed_v34 || blocked.issue != GodIssue::leases_full ||
            !blocked.cleanup_pending || new_writes != 0) return __LINE__;
        for (const auto& actor : full.actors) {
            if (!actor.record.target.entity || actor.record.original != 1 || actor.source.script != 41) return __LINE__;
        }
    }
    {
        GodLeases leases{};
        const ToggleTarget a{{1, 2}, 101, 0, 0x00460011};
        const ToggleTarget b{{3, 4}, 102, 0, 0x00860012};
        int flags[]{1, 1}, owning_source[]{0, 0};
        int active_source = 41;
        unsigned foreign_releases = 0, source_writes = 0;
        auto a_path = GodPath::shared;
        bool precheck_rejected = false;
        const auto tick = [&](bool requested, const ToggleTarget& player, ULONGLONG now) {
            return reconcile_god(leases, requested, player, player, active_source, now, [](ToggleTarget&) { return 0; },
                [&](const ToggleTarget& target) { return target.entity == a.entity ? a_path : GodPath::shared; },
                [](const ToggleTarget&, GodSource) { return GodKey::unknown; },
                [&](const ToggleTarget& target) { return flags[target.entity == b.entity]; },
                [&](const ToggleTarget& target, int damage, GodSource origin, const auto& before_write) {
                    if (precheck_rejected) return false;
                    const auto index = target.entity == b.entity;
                    before_write();
                    ++source_writes;
                    if (!origin.same({active_source, index ? GodPath::shared : a_path})) ++foreign_releases;
                    if (!damage) owning_source[index] = active_source;
                    if (damage && owning_source[index] != active_source) {
                        ++foreign_releases;
                        return false;
                    }
                    flags[index] = damage;
                    return true;
                });
        };
        flags[0] = 0; // 原版保护已生效，不登记菜单来源。
        if (tick(true, a, 1000).result != applied_v34 || leases.tracked() || source_writes != 0 ||
            tick(false, {}, 1200).result != applied_v34 || flags[0] != 0) return __LINE__;
        flags[0] = 1;
        precheck_rejected = true;
        if (tick(true, a, 1500).result != unconfirmed_v34 || leases.tracked() || source_writes != 0) return __LINE__;
        precheck_rejected = false;
        if (tick(true, a, 2000).result != applied_v34) return __LINE__;
        active_source = 42;
        if (tick(true, a, 2200).result != applied_v34 || source_writes != 1) return __LINE__;
        flags[0] = 1;
        if (tick(true, a, 2250).issue != GodIssue::source_unconfirmed || source_writes != 1) return __LINE__;
        flags[0] = 0;
        if (tick(true, b, 2400).result != applied_v34 || foreign_releases != 0 || flags[0] != 0 || flags[1] != 0)
            return __LINE__;
        active_source = 41;
        a_path = GodPath::managed;
        if (!tick(true, b, 2700).cleanup_pending || source_writes != 2 || flags[0] != 0) return __LINE__;
        a_path = GodPath::shared;
        if (tick(true, b, 3000).cleanup_pending || flags[0] != 1 || flags[1] != 0 || source_writes != 3) return __LINE__;
    }
    {
        GodLeases leases{};
        const ToggleTarget a{{1, 2}, 101, 0, 0x00460011};
        const ToggleTarget b{{3, 4}, 102, 0, 0x00860012};
        std::int32_t menu_sources[]{0, 0};
        bool story_protection = false;
        unsigned adds = 0, removes = 0;
        std::int32_t active_source = 41;
        const auto tick = [&](bool requested, const ToggleTarget& player, ULONGLONG now) {
            return reconcile_god(leases, requested, player, player, active_source, now, [](ToggleTarget&) { return 0; },
                [](const ToggleTarget&) { return GodPath::managed; },
                [&](const ToggleTarget& target, GodSource origin) {
                    return menu_sources[target.entity == b.entity] == origin.script ? GodKey::present : GodKey::absent;
                },
                [&](const ToggleTarget& target) {
                    return menu_sources[target.entity == b.entity] || (target.entity == a.entity && story_protection) ? 0 : 1;
                },
                [&](const ToggleTarget& target, int damage, GodSource origin, const auto& before_write) {
                    auto& key = menu_sources[target.entity == b.entity];
                    if (damage == 0) {
                        if (key || origin.script != active_source) return false;
                        before_write();
                        key = origin.script;
                        ++adds;
                    } else {
                        if (key != origin.script) return false;
                        key = 0;
                        ++removes;
                    }
                    return true;
                });
        };
        if (tick(true, a, 1000).result != applied_v34 || menu_sources[0] != 41 || adds != 1) return __LINE__;
        story_protection = true;
        active_source = 42;
        if (tick(true, a, 1300).result != applied_v34 || menu_sources[0] != 41 || adds != 1) return __LINE__;
        const auto handoff = tick(true, b, 1600);
        if (handoff.result != applied_v34 || handoff.cleanup_pending || !story_protection ||
            menu_sources[0] != 0 || menu_sources[1] != 42 || removes != 1 || adds != 2) return __LINE__;
        menu_sources[1] = 0;  // 引擎已经撤回原专用来源。
        active_source = 43;
        if (tick(true, b, 1900).result != applied_v34 || menu_sources[1] != 43 || adds != 3) return __LINE__;
        if (tick(false, {}, 2200).result != applied_v34 || leases.tracked() || !story_protection || removes != 2)
            return __LINE__;
    }
    {
        alignas(16) GodSourceBucket bucket{};
        std::memset(bucket.control, 0x80, sizeof(bucket.control));
        bucket.control[1] = 0;
        bucket.keys[1] = god_source_key(41);
        bucket.keys[2] = god_source_key(42); // 非活动槽的残余键。
        alignas(16) unsigned char managed[0x40]{};
        const auto context = reinterpret_cast<std::uintptr_t>(managed);
        const GodSourceTable table{1, 1, reinterpret_cast<std::uintptr_t>(&bucket)};
        std::memcpy(managed + 0x18, &table, sizeof(table));
        if (god_key_in_table(context, god_source_key(41)) != GodKey::present ||
            god_key_in_table(context, god_source_key(42)) != GodKey::absent) return __LINE__;
        bucket.control[2] = 0;
        if (god_key_in_table(context, god_source_key(42)) != GodKey::unknown) return __LINE__;
    }
    return 0;
}
}  // namespace scene_v22
