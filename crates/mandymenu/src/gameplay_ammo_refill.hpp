// 在 gameplay_v32.cpp 的匿名命名空间内引入，复用已核验的脚本 VM 调用。
namespace ammo_refill {

// Native 名称来自 ViceHook 1328ab43。参数、库存记录与内部调用按 Xbox 6AF783D4 复核。
constexpr GameEntry ped_inventory{0x03E8A2D0, 0x85674C751ACDFBC2ull};
constexpr GameEntry create_collection{0x03E89D00, 0xBC204A28176B5E0Dull};
constexpr GameEntry collection_item{0x03E8A640, 0x99C0C05B73DDEF98ull};
constexpr GameEntry release_collection{0x03E8B060, 0xF5449CEEBADEF861ull};
constexpr GameEntry weapon_valid{0x04A8BA90, 0x96D2E306EC567AE4ull};
constexpr GameEntry clip_get{0x04A81CC0, 0xEC6EF99C7D04413Full};
constexpr GameEntry clip_set{0x04A8E1C0, 0x9DEC3F7E0D7B8F89ull};
constexpr GameEntry pool_get{0x04A84F50, 0xEB06BF8465BEE12Bull};
constexpr GameEntry pool_set{0x04A90910, 0xA24453905DEE4185ull};
constexpr GameEntry item_ammo_type{0x04A825F0, 0xA73B3B591FDA1AA7ull};
constexpr GameEntry inventory_component{inventory_from_handle, 0x0CBFCDF8849A8BB5ull};
constexpr GameEntry pool_capacity{0x0149E500, 0xC9210DC49D374742ull};
constexpr GameEntry decode_uid{0x010FF7B0, 0xE8B7C6D06ADFC1CDull};
constexpr GameEntry find_inventory_uid{0x00C59A70, 0x10216BF11F14B5F4ull};
constexpr GameEntry inventory_clip_capacity{0x00BFF3D0, 0xF1058D221815FF0Full};
constexpr GameEntry ped_weapon_state{0x04F3A1D0, 0xB8B2C1D3D0167243ull};
constexpr GameEntry find_weapon_uid{0x012E8560, 0xD07D5EF4A2B57D96ull};
constexpr GameEntry weapon_instance{0x006C11E0, 0xB2DE6A67CE95018Dull};
constexpr GameEntry instance_ammo_definition{0x050AB140, 0xEDB5F61EE70B1CFCull};
constexpr GameEntry clip_setter_state{0x050E1520, 0x5664A018DDC9DBEAull};
constexpr GameEntry clip_setter_slot{0x00A1BB10, 0x34D8EAF57D8FDBAFull};
constexpr GameEntry stock_clip_write{0x04AA416C, 0x272F5BB18BC133ADull};

constexpr auto already_full = static_cast<V34Status>(5);
constexpr std::int32_t inventory_limit = 512;
constexpr std::int32_t clip_limit = 10'000;
constexpr std::int64_t pool_limit = 100'000;
constexpr std::size_t stock_clip_offset = 0x6C;

struct Uid {
    std::uint32_t words[4];
    constexpr bool operator==(const Uid& other) const {
        return words[0] == other.words[0] && words[1] == other.words[1] &&
            words[2] == other.words[2] && words[3] == other.words[3];
    }
};

struct Filter {
    std::int32_t fields[9]{-1, -1, -1, -1, -1, -1, -1, -1, -1};
    Uid parent{};
    std::int32_t type{-1};
};

struct InventoryItem {
    Uid uid;
    std::uint32_t hash;
    std::uint32_t other_fields[11];
};

static_assert(sizeof(Uid) == 0x10 && sizeof(Filter) == 0x38 && offsetof(Filter, parent) == 0x24);
static_assert(sizeof(InventoryItem) == 0x40 && offsetof(InventoryItem, hash) == 0x10);

enum class ClipRoute : std::uint8_t { unavailable, native, inventory };

struct Clip {
    Uid uid;
    std::uint32_t ammo_type;
    std::int32_t current;
    std::int32_t capacity;
    bool live;
    ClipRoute route;
};

struct Pool {
    std::uint32_t type;
    std::int32_t current;
    std::int32_t capacity;
};

struct Plan {
    Clip clips[inventory_limit];
    Pool pools[inventory_limit];
    std::int32_t clip_count;
    std::int32_t pool_count;
};

constexpr bool add_clip(Plan& plan, Clip clip) {
    for (std::int32_t i = 0; i < plan.clip_count; ++i) {
        const auto& existing = plan.clips[i];
        if (existing.uid == clip.uid) {
            return existing.ammo_type == clip.ammo_type && existing.current == clip.current &&
                existing.capacity == clip.capacity && existing.live == clip.live && existing.route == clip.route;
        }
    }
    if (plan.clip_count == inventory_limit) return false;
    plan.clips[plan.clip_count++] = clip;
    return true;
}

constexpr const Pool* find_pool(const Plan& plan, std::uint32_t type) {
    for (std::int32_t i = 0; i < plan.pool_count; ++i) {
        if (plan.pools[i].type == type) return &plan.pools[i];
    }
    return nullptr;
}

constexpr bool add_pool(Plan& plan, Pool pool) {
    const auto* existing = find_pool(plan, pool.type);
    if (existing) return existing->current == pool.current && existing->capacity == pool.capacity;
    if (!pool.type || plan.pool_count == inventory_limit || pool.current < 0 || pool.capacity <= 0 ||
        pool.capacity > pool_limit) return false;
    plan.pools[plan.pool_count++] = pool;
    return true;
}

// 已超出容量的值也参与最终读回，并以原快照作为下限。
constexpr std::int32_t minimum_result(std::int32_t current, std::int32_t capacity) {
    return current > capacity ? current : capacity;
}

constexpr bool plan_tests() {
    Plan plan{};
    const Clip first{{{1, 2, 3, 4}}, 7, 0, 15, false, ClipRoute::inventory};
    const Clip second{{{1, 2, 3, 5}}, 7, 3, 30, true, ClipRoute::native};
    return add_clip(plan, first) && add_clip(plan, second) && add_clip(plan, first) &&
        !add_clip(plan, {first.uid, 10, 0, 15, false, ClipRoute::inventory}) && plan.clip_count == 2 &&
        add_pool(plan, {7, 200, 100}) && add_pool(plan, {7, 200, 100}) && !add_pool(plan, {7, 10, 100}) &&
        !add_pool(plan, {8, -1, 100}) && plan.pool_count == 1 &&
        minimum_result(plan.pools[0].current, plan.pools[0].capacity) == 200 &&
        minimum_result(plan.clips[1].current, plan.clips[1].capacity) == 30;
}

static_assert(plan_tests());

struct Context {
    std::uintptr_t base;
    GameRef ped;
    std::uint32_t handle;
    std::int32_t inventory_id;
    std::uintptr_t inventory;
    std::uintptr_t store;
    std::int32_t store_index;
    std::uintptr_t store_entries;
    std::uintptr_t weapon_state;
    std::uintptr_t setter_state;
};

template <typename T>
T field(std::uintptr_t object, std::size_t offset) {
    return *reinterpret_cast<const T*>(object + offset);
}

std::uintptr_t resolve_component(std::uintptr_t base, GameEntry entry, std::uint32_t handle) {
    return checked_function<std::uintptr_t (*)(std::uint32_t)>(base, entry.rva)(handle);
}

template <typename StillCurrent>
bool same_inventory(const Context& ctx, const StillCurrent& still_current) {
    return still_current() && guarded_ammo_vm<std::int32_t>(ctx.base, ped_inventory, ctx.ped.a, ctx.ped.b) == ctx.inventory_id &&
        resolve_component(ctx.base, inventory_component, ctx.handle) == ctx.inventory &&
        field<std::uintptr_t>(ctx.inventory, 0x10) == ctx.store &&
        field<std::int32_t>(ctx.store, 0x60) == ctx.store_index &&
        field<std::uintptr_t>(ctx.store, 0x68) == ctx.store_entries &&
        resolve_component(ctx.base, ped_weapon_state, ctx.handle) == ctx.weapon_state &&
        resolve_component(ctx.base, clip_setter_state, ctx.handle) == ctx.setter_state;
}

std::uintptr_t by_uid(const Context& ctx, const Uid& uid, GameRef& decoded) {
    checked_function<void (*)(const Uid*, GameRef*)>(ctx.base, decode_uid.rva)(&uid, &decoded);
    if (!decoded.a || !decoded.b) return 0;
    return checked_function<std::uintptr_t (*)(std::int32_t, std::uintptr_t, const GameRef*)>(
        ctx.base, find_inventory_uid.rva)(ctx.store_index, ctx.store_entries, &decoded);
}

struct ClipLocation {
    std::uintptr_t record;
    std::uintptr_t entry;
    std::uintptr_t live;
};

ClipLocation locate_clip(const Context& ctx, const Uid& uid, GameRef& decoded) {
    const auto record = by_uid(ctx, uid, decoded);
    if (!record || !ctx.weapon_state) return {record, 0, 0};
    const auto entry = checked_function<std::uintptr_t (*)(std::uintptr_t, const GameRef*, int)>(
        ctx.base, find_weapon_uid.rva)(ctx.weapon_state + 0x1410, &decoded, 0);
    if (!entry) return {record, 0, 0};
    return {record, entry, checked_function<std::uintptr_t (*)(std::uintptr_t)>(ctx.base, weapon_instance.rva)(entry)};
}

ClipRoute clip_route(const Context& ctx, const GameRef& uid, const ClipLocation& location) {
    if (location.entry && !location.live) return ClipRoute::unavailable;
    // 装备组件存在时，原生 setter 要求第二条 UID 索引提供物理武器映射。
    if (!ctx.setter_state) return location.live ? ClipRoute::unavailable : ClipRoute::native;
    const auto slot = checked_function<std::uintptr_t (*)(std::uintptr_t, Cell, Cell, int)>(
        ctx.base, clip_setter_slot.rva)(ctx.setter_state + 0x58, uid.a, uid.b, 0);
    if (!slot) return ClipRoute::unavailable;
    if (field<std::uintptr_t>(slot, 8)) return location.live ? ClipRoute::native : ClipRoute::unavailable;
    // 两条索引均明确无映射时，收起的武器可沿用同构建库存字段写入。
    return ctx.weapon_state && !location.entry ? ClipRoute::inventory : ClipRoute::unavailable;
}

std::int32_t clip_capacity(const Context& ctx, std::uintptr_t record, std::uintptr_t live) {
    return live ? field<std::int32_t>(live, 0x11A0) :
        checked_function<std::int32_t (*)(std::uintptr_t)>(ctx.base, inventory_clip_capacity.rva)(record);
}

std::uint32_t read_item_ammo_type(const Context& ctx, const Uid& uid) {
    return guarded_ammo_vm<std::uint32_t>(ctx.base, item_ammo_type, ctx.ped.a, ctx.ped.b,
                                          reinterpret_cast<Cell>(&uid));
}

bool read_clip(const Context& ctx, const Clip& clip, std::uintptr_t record, std::int32_t& amount) {
    if (!clip.live) {
        // 140BFF3C0 用负值表示由武器记录推导容量。库存态 VM getter 会按默认弹种夹限。
        const auto stored = field<std::int32_t>(record, stock_clip_offset);
        amount = stored < 0 ? clip.capacity : stored;
        return true;
    }
    amount = -1;
    return guarded_ammo_vm<std::uint8_t>(ctx.base, clip_get, ctx.ped.a, ctx.ped.b,
                                         reinterpret_cast<Cell>(&amount), reinterpret_cast<Cell>(&clip.uid)) && amount >= 0;
}

bool read_planned_clip(const Context& ctx, const Clip& clip, GameRef& uid,
                       ClipLocation& location, std::int32_t& amount) {
    location = locate_clip(ctx, clip.uid, uid);
    return location.record && (!location.entry || location.live) && (location.live != 0) == clip.live &&
        read_item_ammo_type(ctx, clip.uid) == clip.ammo_type &&
        clip_capacity(ctx, location.record, location.live) == clip.capacity &&
        read_clip(ctx, clip, location.record, amount);
}

std::int32_t read_pool(const Context& ctx, std::uint32_t type) {
    return guarded_ammo_vm<std::int32_t>(ctx.base, pool_get, ctx.ped.a, ctx.ped.b, type);
}

bool snapshot_item(const Context& ctx, const InventoryItem& item, Plan& plan) {
    if (!item.hash || item.uid == Uid{}) return false;
    if (!guarded_ammo_vm<std::uint8_t>(ctx.base, weapon_valid, item.hash)) return true;

    GameRef uid{};
    const auto location = locate_clip(ctx, item.uid, uid);
    if (!location.record || (location.entry && !location.live)) return false;
    const auto record = location.record;
    const auto selected_type = read_item_ammo_type(ctx, item.uid);
    const auto live = location.live;

    // 弹匣容量取自 SET_AMMO_IN_CLIP 夹限使用的同一实例或同一库存记录。
    // GET_MAX_AMMO_IN_CLIP 按武器型号查找，无法区分相同型号的改件与容量。
    const auto capacity = clip_capacity(ctx, record, live);
    if (capacity < 0 || capacity > clip_limit) return false;
    if (live) {
        const auto definition = checked_function<std::uintptr_t (*)(std::uintptr_t, int, int)>(
            ctx.base, instance_ammo_definition.rva)(live, -1, 0);
        const auto live_type = definition ? field<std::uint32_t>(definition, 0x20) : 0;
        if (live_type != selected_type) return false;
        if (capacity > 0 && !(field<std::uint8_t>(live, 0x11CB) & 2)) return false;
    }
    if (!selected_type) return capacity == 0;

    if (!find_pool(plan, selected_type)) {
        // GET_MAX_AMMO 取默认弹种。这里沿用它的计算函数，以该实例选用的弹种求值。
        const auto maximum = checked_function<std::int64_t (*)(std::uintptr_t, std::uint32_t, std::uintptr_t)>(
            ctx.base, pool_capacity.rva)(ctx.inventory, selected_type, 0);
        if (maximum <= 0 || maximum > pool_limit ||
            !add_pool(plan, {selected_type, read_pool(ctx, selected_type), static_cast<std::int32_t>(maximum)}))
            return false;
    }
    if (!capacity) return true;
    const auto& pool = *find_pool(plan, selected_type);
    if (minimum_result(pool.current, pool.capacity) < capacity) return false;

    Clip clip{item.uid, selected_type, 0, capacity, live != 0, ClipRoute::unavailable};
    if (!read_clip(ctx, clip, record, clip.current)) return false;
    if (clip.current < capacity) {
        clip.route = clip_route(ctx, uid, location);
        if (clip.route == ClipRoute::unavailable) return false;
    }
    return add_clip(plan, clip);
}

bool snapshot(const Context& ctx, std::int32_t id, Plan& plan) {
    Filter filter{};
    std::int32_t count = -1;
    const auto collection = guarded_ammo_vm<std::int32_t>(ctx.base, create_collection, id,
                                             reinterpret_cast<Cell>(&filter), reinterpret_cast<Cell>(&count));
    if (collection < 0 || collection > 4) return false;

    bool complete = count >= 0 && count <= inventory_limit;
    bool released = false;
    __try {
        for (std::int32_t i = 0; complete && i < count; ++i) {
            InventoryItem item{};
            complete = guarded_ammo_vm<std::uint8_t>(ctx.base, collection_item, collection, i,
                                        reinterpret_cast<Cell>(&item)) && snapshot_item(ctx, item, plan);
        }
    } __finally {
        if (ammo_lock_usable()) released = guarded_ammo_vm<std::uint8_t>(ctx.base, release_collection, collection) != 0;
    }
    return complete && released;
}

bool verify_clip(const Context& ctx, const Clip& clip) {
    GameRef uid{};
    ClipLocation location{};
    std::int32_t amount = 0;
    return read_planned_clip(ctx, clip, uid, location, amount) && amount >= minimum_result(clip.current, clip.capacity);
}

template <typename StillCurrent, typename BeforeWrite>
V34Status write_inventory_clip(const Context& ctx, const Clip& clip, const StillCurrent& still_current,
                              const BeforeWrite& before_write, volatile bool& wrote) {
    return with_ammo_lock(ctx.base, [&]() -> V34Status {
        if (!same_inventory(ctx, still_current)) return wrote ? unconfirmed_v34 : not_ready_v34;
        GameRef uid{};
        ClipLocation location{};
        std::int32_t current = 0;
        if (!read_planned_clip(ctx, clip, uid, location, current) ||
            clip_route(ctx, uid, location) != ClipRoute::inventory || read_pool(ctx, clip.ammo_type) < clip.capacity)
            return wrote ? unconfirmed_v34 : unavailable_v34;
        if (current >= clip.capacity) return applied_v34;
        auto* const value = reinterpret_cast<volatile std::int32_t*>(location.record + stock_clip_offset);
        if (current != clip.current || *value != current) return wrote ? unconfirmed_v34 : unavailable_v34;
        if (!same_inventory(ctx, still_current) || !before_write())
            return wrote ? unconfirmed_v34 : not_ready_v34;
        wrote = true;
        // 与 stock SET_AMMO_IN_CLIP 的 144AA4178 相同，只更新已验证 UID 的弹匣字段。
        *value = clip.capacity;

        if (!same_inventory(ctx, still_current)) return unconfirmed_v34;
        GameRef after_uid{};
        ClipLocation after_location{};
        std::int32_t after = 0;
        if (!read_planned_clip(ctx, clip, after_uid, after_location, after) ||
            after_uid.a != uid.a || after_uid.b != uid.b || after_location.record != location.record ||
            clip_route(ctx, after_uid, after_location) != ClipRoute::inventory || after != clip.capacity ||
            !same_inventory(ctx, still_current)) return unconfirmed_v34;
        return applied_v34;
    });
}

template <typename StillCurrent, typename BeforeWrite>
V34Status execute(const Context& ctx, const Plan& plan, const StillCurrent& still_current,
                  const BeforeWrite& before_write, volatile bool& wrote) {
    const auto invalid = [&] { return wrote ? unconfirmed_v34 : not_ready_v34; };
    // 游戏将已装填子弹计入弹种总量，SET_AMMO_IN_CLIP 也受该总量限制。
    // 先填总量，再装填各实例，最后分别读回总量和弹匣。
    for (std::int32_t i = 0; i < plan.pool_count; ++i) {
        const auto& pool = plan.pools[i];
        if (pool.current >= pool.capacity) continue;
        if (!same_inventory(ctx, still_current)) return invalid();
        const auto current = read_pool(ctx, pool.type);
        if (current < 0) return wrote ? unconfirmed_v34 : unavailable_v34;
        if (current >= pool.capacity) continue;
        if (!same_inventory(ctx, still_current) || !before_write()) return invalid();
        wrote = true;
        guarded_ammo_vm(ctx.base, pool_set, ctx.ped.a, ctx.ped.b, pool.type, pool.capacity, 0);
        if (!same_inventory(ctx, still_current) || read_pool(ctx, pool.type) != pool.capacity ||
            !same_inventory(ctx, still_current)) return unconfirmed_v34;
    }
    for (std::int32_t i = 0; i < plan.clip_count; ++i) {
        const auto& clip = plan.clips[i];
        if (clip.current >= clip.capacity) continue;
        if (clip.route == ClipRoute::inventory) {
            const auto result = write_inventory_clip(ctx, clip, still_current, before_write, wrote);
            if (result != applied_v34) return result;
            continue;
        }
        if (!same_inventory(ctx, still_current)) return invalid();
        GameRef uid{};
        ClipLocation location{};
        std::int32_t current = 0;
        if (!read_planned_clip(ctx, clip, uid, location, current)) return wrote ? unconfirmed_v34 : unavailable_v34;
        if (current >= clip.capacity) continue;
        if (clip_route(ctx, uid, location) != ClipRoute::native || read_pool(ctx, clip.ammo_type) < clip.capacity)
            return wrote ? unconfirmed_v34 : unavailable_v34;
        if (!same_inventory(ctx, still_current) || !before_write()) return invalid();
        wrote = true;
        if (!guarded_ammo_vm<std::uint8_t>(ctx.base, clip_set, ctx.ped.a, ctx.ped.b,
                              reinterpret_cast<Cell>(&clip.uid), clip.capacity) ||
            !same_inventory(ctx, still_current)) return unconfirmed_v34;
    }
    for (std::int32_t i = 0; i < plan.clip_count; ++i) {
        if (!same_inventory(ctx, still_current)) return invalid();
        if (!verify_clip(ctx, plan.clips[i])) return wrote ? unconfirmed_v34 : unavailable_v34;
    }
    for (std::int32_t i = 0; i < plan.pool_count; ++i) {
        const auto& pool = plan.pools[i];
        if (!same_inventory(ctx, still_current)) return invalid();
        if (read_pool(ctx, pool.type) != minimum_result(pool.current, pool.capacity))
            return wrote ? unconfirmed_v34 : unavailable_v34;
    }
    if (!same_inventory(ctx, still_current)) return invalid();
    return wrote ? applied_v34 : already_full;
}

}  // namespace ammo_refill

bool refill_supported(std::uintptr_t base) {
    using namespace ammo_refill;
    return supported(base, {ped_inventory, create_collection, collection_item, release_collection, weapon_valid,
        clip_get, clip_set, pool_get, pool_set, item_ammo_type, inventory_component, pool_capacity, decode_uid,
        find_inventory_uid, inventory_clip_capacity, ped_weapon_state, find_weapon_uid, weapon_instance,
        instance_ammo_definition, clip_setter_state, clip_setter_slot, stock_clip_write});
}

template <typename StillCurrent, typename BeforeWrite>
V34Status refill_player_ammo(std::uintptr_t base, GameRef ped, std::uint32_t handle,
                            const StillCurrent& still_current, const BeforeWrite& before_write, bool& faulted) {
    using namespace ammo_refill;
    faulted = false;
    volatile bool wrote = false;
    __try {
        if (ped.empty() || !handle || !still_current()) return not_ready_v34;
        const auto id = guarded_ammo_vm<std::int32_t>(base, ped_inventory, ped.a, ped.b);
        const auto inventory = resolve_component(base, inventory_component, handle);
        if (id == -1 || !inventory) return not_ready_v34;
        const auto store = field<std::uintptr_t>(inventory, 0x10);
        if (!store) return not_ready_v34;
        const Context ctx{base, ped, handle, id, inventory, store, field<std::int32_t>(store, 0x60),
            field<std::uintptr_t>(store, 0x68), resolve_component(base, ped_weapon_state, handle),
            resolve_component(base, clip_setter_state, handle)};
        if (!same_inventory(ctx, still_current)) return not_ready_v34;
        const auto heap = GetProcessHeap();
        void* const memory = HeapAlloc(heap, 0, sizeof(Plan));
        if (!memory) return unavailable_v34;
        __try {
            auto& plan = *::new (memory) Plan{};
            if (!snapshot(ctx, id, plan)) return unavailable_v34;
            if (!same_inventory(ctx, still_current) || !plan.pool_count) return not_ready_v34;
            return execute(ctx, plan, still_current, before_write, wrote);
        } __finally {
            HeapFree(heap, 0, memory);
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        faulted = true;
        return wrote ? unconfirmed_v34 : unavailable_v34;
    }
}
