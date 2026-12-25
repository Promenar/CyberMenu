#pragma once

#include <cstdint>

namespace police_direct_ped_v12 {

constexpr unsigned slot_count = 128;
constexpr std::uint32_t police_group = 0xA49E591Cu;
constexpr std::uint32_t model_index_mask = 0x3FFFFFu;
constexpr bool model_matches(std::uint64_t expected, std::uint64_t resolved, std::uint32_t packed) {
    return expected && expected == resolved && (packed & model_index_mask) != model_index_mask;
}

struct Receipt {
    std::uint64_t ticket{};
    std::uintptr_t entity{};
    std::uint32_t handle{};
    std::uint64_t created_at{}, closed_at{};
    bool conflict{};

    constexpr void created(std::uint64_t key, std::uintptr_t ped, std::uint32_t current_handle, std::uint64_t now) {
        if (!ticket || key != ticket || !ped || !current_handle) return;
        if (entity) {
            conflict |= entity != ped || handle != current_handle;
            return;
        }
        entity = ped;
        handle = current_handle;
        created_at = now;
    }

    constexpr void closed(std::uint64_t key, std::uint64_t now) {
        if (ticket && key == ticket && !closed_at) closed_at = now ? now : 1;
    }
};

constexpr int slot_for(std::uint64_t key) {
    const auto encoded = static_cast<unsigned>(key & 255u);
    return key > 255 && encoded && encoded <= slot_count ? static_cast<int>(encoded - 1) : -1;
}

constexpr int waiting = 0;
constexpr int ready = 1;
constexpr int failed = -1;

enum class Phase : std::uint8_t { empty, selecting, streaming, submitted, confirmed, retiring };
enum class Progress : unsigned { unused, selecting, streaming, staging, completion, association, equipment, confirmed, fault };

constexpr std::uint64_t pack_progress(std::uint64_t ticket, Progress stage) {
    return (ticket & ~std::uint64_t{255}) | static_cast<unsigned>(stage);
}

constexpr unsigned unpack_progress(std::uint64_t ticket, std::uint64_t record) {
    return slot_for(ticket) >= 0 && (record >> 8) == (ticket >> 8) ? static_cast<unsigned>(record & 255u) : 0;
}

struct Spawn {
    std::uint64_t ticket{}, began{}, checked_at{}, model{};
    float x{}, y{}, z{}, heading{};
    Phase phase{};
    bool created_request{}, destroy_requested{}, loadout_attempted{}, association_attempted{};
};

constexpr std::uint64_t timeout = 15000, settle = 240;

enum class Candidate { waiting, valid, gone, conflict };

constexpr Candidate check_receipt(const Receipt& receipt, std::uint64_t ticket, std::uint64_t now) {
    if (!receipt.ticket || receipt.ticket != ticket || receipt.conflict) return Candidate::conflict;
    if (receipt.entity) return now >= receipt.created_at && now - receipt.created_at >= settle ?
        Candidate::valid : Candidate::waiting;
    if (receipt.closed_at && now >= receipt.closed_at && now - receipt.closed_at >= settle) return Candidate::gone;
    return Candidate::waiting;
}

constexpr bool outside_cleanup_range(bool active_camera, bool on_screen, bool sphere_visible, float distance_squared) {
    return active_camera && !on_screen && !sphere_visible && distance_squared >= 35.0f * 35.0f;
}

constexpr bool safe_staging(bool active_camera, bool visible, bool occupied, float distance_squared) {
    return active_camera && !visible && !occupied && distance_squared >= 60.0f * 60.0f;
}

}

#if defined(MANDYMENU_POLICE_DIRECT_PED_NATIVE)
namespace police_direct_ped_v12 {

constexpr GameEntry model_registry_init{0x01D27FF0, 0xAEEF80FAB109A2D1ull};
constexpr GameEntry model_pointer{0x04E929D0, 0x4AD24568D6CB013Aull};
constexpr GameEntry model_lookup{0x000BF810, 0xF86D1E0A6FC360D1ull};
constexpr GameEntry model_group_field{0x00113A3D, 0x1028315AEC5C504Aull};
constexpr GameEntry request_model{0x01947800, 0xFC9516A6ABD2488Bull};
constexpr GameEntry reset_descriptor{0x0087F790, 0xDE4045D1E6599DCBull};
constexpr GameEntry make_ped{0x00C4FF40, 0xF081B30E55D2922Dull};
constexpr GameEntry prepare_ped_task{0x00C50130, 0x39C32C200B34632Aull};
constexpr GameEntry submit_ped_task{0x00C50860, 0xF2D8194C481E5379ull};
constexpr GameEntry copy_task_functor{0x00C50C0D, 0x98EF011259630248ull};
constexpr GameEntry example_ped_completion{0x024A60B0, 0x6B35340FD18A16A7ull};
constexpr GameEntry finish_ped_creation{0x01199490, 0x9330345F3249FBA9ull};
constexpr GameEntry invoke_ped_completion{0x011994C1, 0x07D80065ECBBC0A9ull};
constexpr GameEntry retire_task{0x00C3C430, 0x7FC2FBA74CD4DC7Aull};
constexpr GameEntry invoke_retire_task{0x00C3C48F, 0xB7EC748100AC0BA3ull};
constexpr GameEntry functor_nop{0x00004380, 0xF5080FB3D208BB80ull};
constexpr GameEntry functor_copy{0x001167B0, 0xA915B37B3C9C7D11ull};
constexpr GameEntry local_is_player{0x04BCFB50, 0xB3E3D3C685E8EC10ull};
constexpr GameEntry defer_destroy{0x009EA7E0, 0x93D4283502556B61ull};
constexpr GameEntry firearm{0x04A89230, 0x115BE96374D5561Dull};
constexpr GameEntry firearm_worker{0x04AA7FF0, 0x9E4138C37E903F79ull};
constexpr GameEntry relationship_group{0x04BCD6A0, 0xFBEB021DAC38E91Bull};
constexpr GameEntry relationship_worker{0x021454B0, 0x48E6C596A49A4E53ull};
constexpr GameEntry active_relationship_component{0x00C7FF90, 0x1AFABD74D323DFFBull};
constexpr GameEntry group_by_hash{0x00113960, 0xAA25FC6808506738ull};
constexpr GameEntry live_group_setter{0x020861B0, 0x09051AF4548059F4ull};
constexpr GameEntry live_group_update{0x0154D240, 0x5091BB52C90759BAull};
constexpr GameEntry live_group_membership{0x0154D290, 0x5C79180B0D155FC8ull};
constexpr GameEntry live_group_ai_update{0x0154D520, 0x29AE1358A154824Full};
constexpr GameEntry membership_pool_layout{0x05540F45, 0x3591392B5C4856C2ull};
constexpr GameEntry entity_on_screen{0x03C0E320, 0x286CF40629164C75ull};
constexpr GameEntry entity_on_screen_worker{0x02083A50, 0xA02E73D710E9EA98ull};
constexpr GameEntry sphere_visible{0x03CD4A50, 0x83255348F4A96C56ull};
constexpr GameEntry sphere_visible_worker{0x0208DB30, 0xFED5923267925011ull};
constexpr GameEntry space_occupied{0x03E8C290, 0x735072877E98E3D9ull};
constexpr GameEntry space_occupied_worker{0x03EA0030, 0x474C017420E68492ull};
constexpr std::uintptr_t model_registry = 0x076D5C98;
constexpr std::uintptr_t membership_lock = 0x0ABBF350, membership_pool = 0x0ABBF370;
// item-primary-types-v24.tsv 的单件 K17 配置与 catalog-weapons-v23.tsv 的武器定义。
constexpr std::uint32_t sidearm_loadout = 0x08171D92u, sidearm_item = 0x5875B5DCu;

struct ModelPool {
    std::uintptr_t entries{}, marks{};
    std::uint32_t count{}, stride{};
    bool operator==(const ModelPool& rhs) const {
        return entries == rhs.entries && marks == rhs.marks && count == rhs.count && stride == rhs.stride;
    }
};
struct ModelSearch {
    ModelPool pool{};
    std::uint32_t cursor{};
    std::uint64_t hash{};
};
Spawn spawns[slot_count]{};
Receipt receipts[slot_count]{};
std::uint64_t released[slot_count]{}, sequence{};
std::atomic<std::uintptr_t> verified_base{};
std::atomic<std::uint64_t> stage_records[slot_count]{};
std::uintptr_t current_base{};
SRWLOCK receipts_lock = SRWLOCK_INIT;
ModelSearch selection{};
bool association_lock_unresolved{};

void report_stage(std::uint64_t ticket, Progress stage) {
    const auto slot = slot_for(ticket);
    if (slot >= 0) stage_records[slot].store(pack_progress(ticket, stage), std::memory_order_release);
}

unsigned progress_stage(std::uint64_t ticket) {
    const auto slot = slot_for(ticket);
    return slot < 0 ? 0 : unpack_progress(ticket, stage_records[slot].load(std::memory_order_acquire));
}

bool supports(std::uintptr_t base) {
    if (base && verified_base.load(std::memory_order_acquire) == base) return true;
    if (!base || !checked_build(base) || !supported(base, {model_registry_init, model_pointer, model_lookup,
            model_group_field, request_model, reset_descriptor, make_ped, prepare_ped_task, submit_ped_task,
            copy_task_functor, example_ped_completion, finish_ped_creation, invoke_ped_completion, retire_task,
            invoke_retire_task, functor_nop, functor_copy,
            entity_exists, entity_from_ref,
            wardrobe_v22::make_ref, local_is_player, defer_destroy, firearm, firearm_worker, relationship_group,
            relationship_worker, active_relationship_component, group_by_hash, live_group_setter, live_group_update,
            live_group_membership, live_group_ai_update, membership_pool_layout, vm_lock_leave,
            waypoint_detail::dead_or_dying, lookup_loadout, give_collection,
            ammo_refill::ped_inventory, ammo_refill::create_collection, ammo_refill::collection_item,
            ammo_refill::release_collection, ammo_refill::clip_get, ammo_refill::item_ammo_type,
            ammo_refill::pool_get, gameplay_camera_active, entity_on_screen, entity_on_screen_worker,
            sphere_visible, sphere_visible_worker, space_occupied, space_occupied_worker, local_player_index, local_player_playing,
            waypoint_detail::switching_player})) return false;
    verified_base.store(base, std::memory_order_release);
    return true;
}

bool context(std::uintptr_t base) {
    if (!base || script.base != base || script.disabled || !ammo_lock_usable() || !supports(base)) return false;
    const auto tid = ammo_thread_id();
    const auto lock = base + vm_lock_rva;
    // 由协调器在现有脚本锁保护的单机调用中推进。异步回调不进入脚本 VM。
    return tid != UINT32_MAX && ammo_lock_owner(lock) == tid && ammo_lock_depth(lock) != 0;
}

void set_receipt(unsigned slot, std::uint64_t key) {
    AcquireSRWLockExclusive(&receipts_lock);
    receipts[slot] = {};
    receipts[slot].ticket = key;
    ReleaseSRWLockExclusive(&receipts_lock);
}

Receipt read_receipt(unsigned slot) {
    AcquireSRWLockShared(&receipts_lock);
    const auto result = receipts[slot];
    ReleaseSRWLockShared(&receipts_lock);
    return result;
}

void entity_created(const std::uint64_t* cookie, std::uint32_t, std::uintptr_t entity) noexcept {
    std::uint64_t key{};
    std::uint32_t handle{};
    if (!cookie || !read_game_value(reinterpret_cast<std::uintptr_t>(cookie), key) || !entity ||
        entity > UINTPTR_MAX - 0xA0 || !read_game_value(entity + 0x9C, handle)) return;
    const auto slot = slot_for(key);
    if (slot < 0) return;
    AcquireSRWLockExclusive(&receipts_lock);
    receipts[slot].created(key, entity, handle, GetTickCount64());
    ReleaseSRWLockExclusive(&receipts_lock);
}

void creation_closed(const std::uint64_t* cookie, std::uint32_t) noexcept {
    std::uint64_t key{};
    if (!cookie || !read_game_value(reinterpret_cast<std::uintptr_t>(cookie), key)) return;
    const auto slot = slot_for(key);
    if (slot < 0) return;
    AcquireSRWLockExclusive(&receipts_lock);
    receipts[slot].closed(key, GetTickCount64());
    ReleaseSRWLockExclusive(&receipts_lock);
}

bool read_pool(std::uintptr_t base, ModelPool& out) {
    const auto at = base + model_registry;
    return read_game_value(at, out.entries) && out.entries && read_game_value(at + 8, out.stride) &&
        out.stride == sizeof(std::uintptr_t) && read_game_value(at + 0xC, out.count) && out.count &&
        out.count < model_index_mask && read_game_value(at + 0x28, out.marks) && out.marks &&
        out.entries <= UINTPTR_MAX - std::uintptr_t(out.count) * out.stride &&
        out.marks <= UINTPTR_MAX - out.count / 8 - 1;
}

std::uint64_t police_model(std::uintptr_t model) {
    std::uint8_t kind{};
    std::uint32_t group{};
    std::uint64_t hash{};
    // 原生 model lookup 的 archetype 类型与默认关系组解析器的 model 分支。
    if (!model || model > UINTPTR_MAX - 0x248 || !read_game_value(model + 0x99, kind) || (kind & 7u) != 6 ||
        !read_game_value(model + 0x244, group) || group != police_group ||
        !read_game_value(model + 0x60, hash)) return 0;
    return hash;
}

bool lookup(std::uintptr_t base, std::uint64_t hash, std::uint32_t& value) {
    value = model_index_mask;
    const auto model = checked_function<std::uintptr_t (*)(std::uint64_t, std::uint32_t*, std::uint8_t)>(
        base, model_lookup.rva)(hash, &value, 0);
    // 与普通 NPC 生成一致，用哈希表的规范模型值。枚举槽可能只是同模型的别名。
    return model_matches(hash, police_model(model), value);
}

std::uint64_t select_model(std::uintptr_t base) {
    ModelPool pool{};
    if (!read_pool(base, pool)) return 0;
    if (!(selection.pool == pool)) {
        selection = {};
        selection.pool = pool;
    }
    std::uint32_t value{};
    if (selection.hash && lookup(base, selection.hash, value)) return selection.hash;
    selection.hash = 0;
    if (selection.cursor >= pool.count) selection.cursor = 0;
    constexpr std::uint32_t batch = 512;
    std::uintptr_t entries[batch]{};
    std::uint8_t marks[batch / 8]{};
    const auto start = selection.cursor;
    const auto remaining = pool.count - start;
    const auto count = remaining < batch ? remaining : batch;
    const auto bytes = (count + 7) / 8;
    SIZE_T got{};
    selection.cursor += count;
    if (!ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<const void*>(pool.marks + start / 8),
            marks, bytes, &got) || got != bytes ||
        !ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<const void*>(pool.entries + start * pool.stride),
            entries, count * sizeof(entries[0]), &got) || got != count * sizeof(entries[0])) return 0;

    for (std::uint32_t i = 0; i < count; ++i) {
        if ((marks[i / 8] & (1u << (i % 8))) == 0) continue;
        const auto hash = police_model(entries[i]);
        if (!hash || !lookup(base, hash, value)) continue;
        selection.hash = hash;
        return hash;
    }
    return 0;
}

bool stream(std::uintptr_t base, std::uint64_t hash, bool loaded) {
    return checked_function<std::uint8_t (*)(std::uint64_t, std::uint8_t)>(base, request_model.rva)(hash, loaded) != 0;
}

float squared_distance(Position a, Position b) {
    const float dx = a.x - b.x, dy = a.y - b.y, dz = a.z - b.z;
    return dx * dx + dy * dy + dz * dz;
}

bool staging_clear(std::uintptr_t base, const Spawn& job) {
    const auto current = current_resource_player(base);
    if (!same_resource_player(base, current) || !guarded_ammo_vm<std::uint8_t>(base, gameplay_camera_active))
        return false;
    const Position at{job.x, job.y, job.z};
    const auto player_at = ped_position(current.entity);
    if (!valid_position(player_at) || !valid_position(at)) return false;
    const auto distance = squared_distance(at, player_at);
    if (distance < 60.0f * 60.0f) return false;
    const auto point = waypoint_detail::Vector{at, 0}.cells();
    const bool visible = guarded_ammo_vm<std::uint8_t>(base, sphere_visible, point.a, point.b, cell(3.0f)) != 0;
    if (visible) return false;
    const bool occupied = guarded_ammo_vm<std::uint8_t>(base, space_occupied, point.a, point.b,
        cell(1.25f), 0u, 1u, 1u, 0u, 0u, Cell{}, Cell{}, 0u) != 0;
    return safe_staging(true, visible, occupied, distance);
}

bool submit(std::uintptr_t base, Spawn& job) {
    std::uint32_t value{};
    if (!lookup(base, job.model, value)) return false;
    struct alignas(16) Descriptor {
        std::uint16_t population;
        std::uint16_t pad;
        std::uint32_t script_owner;
        std::uint16_t owner;
        std::uint16_t pad2;
        std::uint32_t model;
        float axes[4][4];
        std::uint8_t rest[0x200 - 0x50];
    };
    static_assert(offsetof(Descriptor, axes) == 0x10 && sizeof(Descriptor) == 0x200, "原生角色描述符");
    Descriptor descriptor{};
    checked_function<void (*)(Descriptor*)>(base, reset_descriptor.rva)(&descriptor);
    descriptor.population = 5;
    descriptor.script_owner = 0;
    descriptor.owner = 33;
    descriptor.model = value;
    const auto sine = std::sin(job.heading);
    const auto cosine = std::cos(job.heading);
    descriptor.axes[0][0] = cosine;
    descriptor.axes[0][1] = sine;
    descriptor.axes[1][0] = -sine;
    descriptor.axes[1][1] = cosine;
    descriptor.axes[3][0] = job.x;
    descriptor.axes[3][1] = job.y;
    descriptor.axes[3][2] = job.z;
    descriptor.axes[3][3] = 0.0f;
    // 复制 spawn.rs 已验证的无脚本角色描述符值。选择游戏自己的默认外观。
    const std::uint32_t appearance_flags = 0x01010100;
    std::memcpy(descriptor.rest + 0x10, &appearance_flags, sizeof(appearance_flags));
    descriptor.rest[0x14] = 0;
    descriptor.rest[0x1D] = 1;
    const auto cookie = reinterpret_cast<std::uint64_t>(&job.ticket);
    const auto copy = base + functor_copy.rva;
    const auto nop = base + functor_nop.rva;
    // 原生任务在入队时深复制八字节捕获，由自己的异步实体完成和退休路径回传。
    const std::uint64_t completion[]{cookie, reinterpret_cast<std::uint64_t>(&entity_created), copy, nop};
    const std::uint64_t terminal[]{cookie, reinterpret_cast<std::uint64_t>(&creation_closed), copy, nop};
    const std::uint64_t empty[4]{};
    using Make = std::uint32_t (*)(const std::uint64_t*, const std::uint64_t*, const std::uint64_t*,
        const Descriptor*, std::uint16_t, const std::uint64_t*);
    job.phase = Phase::submitted;
    job.created_request = true;
    return checked_function<Make>(base, make_ped.rva)(completion, terminal, empty, &descriptor, 1, empty) != UINT32_MAX;
}

GameRef exact(std::uintptr_t base, const Receipt& receipt) {
    if (!receipt.entity || receipt.conflict || valid_ped(base, receipt.handle) != receipt.entity) return {};
    const auto ped = wardrobe_v22::ref_of(base, receipt.entity);
    if (!ammo_entity_exists(base, ped) || guarded_ammo_vm<std::uint8_t>(base, local_is_player, ped.a, ped.b)) return {};
    return ped;
}

std::uintptr_t read_group_pointer(std::uintptr_t base, std::uint32_t id) {
    const auto group = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, group_by_hash.rva)(id);
    std::uint32_t hash{};
    std::uint16_t index{};
    return group && group <= UINTPTR_MAX - 0x148 && read_game_value(group + 0x10, hash) && hash == id &&
        read_game_value(group + 0x146, index) && index < 300 ? group : 0;
}

bool can_replace_group(std::uintptr_t base, std::uintptr_t component, std::uintptr_t active) {
    std::uintptr_t pool{}, entries{}, marks{};
    std::uint32_t stride{}, count{}, free_head{};
    if (!read_game_value(base + membership_pool, pool) || !pool || pool > UINTPTR_MAX - 0x30) return false;
    if (!active) return read_game_value(pool + 0x20, free_head) && free_head < UINT16_MAX;
    if (!read_game_value(pool, entries) || !entries || !read_game_value(pool + 8, stride) || stride != 0x10 ||
        !read_game_value(pool + 0xC, count) || !read_game_value(pool + 0x28, marks) || !marks) return false;
    std::uint16_t head{}, link{}, cached{}, original{};
    if (!read_game_value(active + 8, head) || !read_game_value(component + 0x48, link) || head != link ||
        !read_game_value(component + 0x30, cached) || !read_game_value(active + 0x146, original) ||
        cached != original) return false;
    const auto node = [&](std::uint16_t id) -> std::uintptr_t {
        const auto offset = std::uintptr_t(id) * stride;
        std::uint8_t occupied{};
        return id != UINT16_MAX && id < count && entries <= UINTPTR_MAX - offset - 0x10 &&
            marks <= UINTPTR_MAX - id / 8 && read_game_value(marks + id / 8, occupied) &&
            (occupied & (1u << (id % 8))) ? entries + offset : 0;
    };
    const auto record = node(link);
    std::uintptr_t owner{};
    std::uint16_t previous{}, next{}, linked_previous{};
    if (!record || !read_game_value(record, owner) || owner != component + 0x50 ||
        !read_game_value(record + 8, previous) || previous != UINT16_MAX ||
        !read_game_value(record + 0xA, next)) return false;
    if (next == UINT16_MAX) return true;
    const auto following = node(next);
    return following && following != record && read_game_value(following + 8, linked_previous) && linked_previous == link;
}

void assign_group(std::uintptr_t base, std::uintptr_t ped, std::uintptr_t group) {
    const auto lock = base + membership_lock;
    const auto tid = ammo_thread_id();
    const auto initial = ammo_lock_owner(lock) == tid ? ammo_lock_depth(lock) : 0;
    __try {
        checked_function<void (*)(std::uintptr_t, std::uintptr_t, unsigned)>(base, live_group_setter.rva)(ped, group, 0);
    } __finally {
        if (AbnormalTermination()) {
            const auto owner = ammo_lock_owner(lock);
            const auto depth = owner == tid ? ammo_lock_depth(lock) : 0;
            if (can_return_ammo_lock(tid, owner, initial, depth))
                checked_function<void (*)(std::uintptr_t)>(base, vm_lock_leave.rva)(lock);
            else if (depth != initial || (owner == tid && depth == 0))
                association_lock_unresolved = true;
        }
    }
}

void repair_association(std::uintptr_t base, Spawn& job, const Receipt& receipt, std::uint32_t effective) {
    if (association_lock_unresolved || job.association_attempted || !effective || exact(base, receipt).empty()) return;
    const auto police = read_group_pointer(base, police_group);
    const auto old = read_group_pointer(base, effective);
    const auto component = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, active_relationship_component.rva)(
        receipt.handle);
    std::uintptr_t active{};
    if (!police || !old || !component || component > UINTPTR_MAX - 0x58 ||
        !read_game_value(component + 0x50, active) || (active && active != old) ||
        !can_replace_group(base, component, active) || exact(base, receipt).empty()) return;
    job.association_attempted = true;
    // 只改这次原生回执交付的警员的当前组，保留原有默认组和全局关系表。
    assign_group(base, receipt.entity, police);
}

enum class Sidearm { unknown, missing, dry, loaded };

Sidearm carrying_sidearm(std::uintptr_t base, GameRef ref) {
    const auto id = guarded_ammo_vm<std::int32_t>(base, ammo_refill::ped_inventory, ref.a, ref.b);
    if (id < 0) return Sidearm::unknown;
    ammo_refill::Filter filter{};
    std::int32_t count{-1};
    const auto collection = guarded_ammo_vm<std::int32_t>(base, ammo_refill::create_collection, id,
        reinterpret_cast<Cell>(&filter), reinterpret_cast<Cell>(&count));
    if (collection < 0 || collection > 4) return Sidearm::unknown;
    auto result = count >= 0 && count <= ammo_refill::inventory_limit ? Sidearm::missing : Sidearm::unknown;
    bool released_inventory{};
    __try {
        for (std::int32_t i = 0; result == Sidearm::missing && i < count; ++i) {
            ammo_refill::InventoryItem item{};
            if (!guarded_ammo_vm<std::uint8_t>(base, ammo_refill::collection_item, collection, i,
                    reinterpret_cast<Cell>(&item))) {
                result = Sidearm::unknown;
                break;
            }
            if (item.hash != sidearm_item || item.uid == ammo_refill::Uid{}) continue;
            const auto uid = reinterpret_cast<Cell>(&item.uid);
            const auto ammo = guarded_ammo_vm<std::uint32_t>(base, ammo_refill::item_ammo_type, ref.a, ref.b, uid);
            if (!ammo) {
                result = Sidearm::unknown;
                break;
            }
            std::int32_t clip{-1};
            const auto clip_read = guarded_ammo_vm<std::uint8_t>(base, ammo_refill::clip_get, ref.a, ref.b,
                reinterpret_cast<Cell>(&clip), uid);
            const auto pool = guarded_ammo_vm<std::int32_t>(base, ammo_refill::pool_get, ref.a, ref.b, ammo);
            result = (clip_read && clip > 0) || pool > 0 ? Sidearm::loaded : Sidearm::dry;
        }
    } __finally {
        if (ammo_lock_usable()) released_inventory = guarded_ammo_vm<std::uint8_t>(base,
            ammo_refill::release_collection, collection) != 0;
    }
    return released_inventory ? result : Sidearm::unknown;
}

bool confirmed_sidearm_loadout(std::uintptr_t base) {
    const auto collection = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, lookup_loadout.rva)(sidearm_loadout);
    LoadoutHeader header{};
    SIZE_T got{};
    constexpr auto bytes = offsetof(LoadoutHeader, count) + sizeof(header.count);
    return collection && ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<const void*>(collection),
        &header, bytes, &got) && got == bytes && header.id == sidearm_loadout && header.entries && header.count == 1;
}

bool usable(std::uintptr_t base, Spawn& job, const Receipt& receipt, std::uint64_t now) {
    report_stage(job.ticket, Progress::association);
    const auto ref = exact(base, receipt);
    if (ref.empty() || shape_v22::ped_model(receipt.entity) != job.model ||
        guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ref.a, ref.b, 0u)) return false;
    const auto group = guarded_ammo_vm<std::uint32_t>(base, relationship_group, ref.a, ref.b);
    if (group != police_group) {
        repair_association(base, job, receipt, group);
        return false;
    }
    report_stage(job.ticket, Progress::equipment);
    if (guarded_ammo_vm<std::uint8_t>(base, firearm, ref.a, ref.b, 4u)) return true;
    if (now < job.checked_at) return false;
    job.checked_at = now + 250;
    const auto sidearm = carrying_sidearm(base, ref);
    if (sidearm == Sidearm::loaded) return true;
    if (sidearm != Sidearm::missing || job.loadout_attempted || !confirmed_sidearm_loadout(base) ||
        exact(base, receipt).empty()) return false;
    job.loadout_attempted = true;
    guarded_ammo_vm(base, give_collection, ref.a, ref.b, sidearm_loadout, loadout_reason);
    return false;
}

void complete(unsigned slot) {
    released[slot] = spawns[slot].ticket;
    spawns[slot] = {};
    set_receipt(slot, 0);
}

bool invisible_for_cleanup(std::uintptr_t base, const Receipt& receipt, GameRef ref) {
    const auto current = current_resource_player(base);
    if (!same_playable_player(base, current) ||
        !guarded_ammo_vm<std::uint8_t>(base, gameplay_camera_active)) return false;
    const auto actor_at = ped_position(receipt.entity);
    const auto player_at = ped_position(current.entity);
    if (!valid_position(actor_at) || !valid_position(player_at)) return false;
    const auto distance = squared_distance(actor_at, player_at);
    if (distance < 35.0f * 35.0f) return false;
    const auto sphere = waypoint_detail::Vector{actor_at, 0}.cells();
    const bool visible = guarded_ammo_vm<std::uint8_t>(base, entity_on_screen, ref.a, ref.b) != 0;
    const bool frustum = guarded_ammo_vm<std::uint8_t>(base, sphere_visible, sphere.a, sphere.b, cell(3.0f)) != 0;
    return outside_cleanup_range(true, visible, frustum, distance);
}

int cleanup(std::uintptr_t base, unsigned slot, std::uint64_t now) {
    auto& job = spawns[slot];
    if (!job.created_request) {
        complete(slot);
        return ready;
    }
    const auto receipt = read_receipt(slot);
    const auto candidate = check_receipt(receipt, job.ticket, now);
    if (candidate == Candidate::conflict) return failed;
    if (candidate == Candidate::gone) {
        complete(slot);
        return ready;
    }
    if (candidate != Candidate::valid) return waiting;
    bool retired{};
    if (!valid_ped(base, receipt.handle, &retired) && retired) {
        complete(slot);
        return ready;
    }
    if (job.destroy_requested || now < job.checked_at) return waiting;
    job.checked_at = now + 750;
    const auto ref = exact(base, receipt);
    if (ref.empty() || shape_v22::ped_model(receipt.entity) != job.model ||
        !invisible_for_cleanup(base, receipt, ref) || exact(base, receipt).empty()) return waiting;
    job.destroy_requested = true;
    if (!checked_function<std::uint8_t (*)(std::uintptr_t, unsigned)>(base, defer_destroy.rva)(receipt.entity, 0))
        job.destroy_requested = false;
    return waiting;
}

int guarded_cleanup(std::uintptr_t base, unsigned slot, std::uint64_t now) {
    __try {
        return cleanup(base, slot, now);
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return waiting;
    }
}

void service(std::uintptr_t base) {
    if (base != current_base || !context(base)) return;
    const auto now = GetTickCount64();
    for (unsigned slot = 0; slot < slot_count; ++slot) {
        if (spawns[slot].phase == Phase::retiring) guarded_cleanup(base, slot, now);
    }
}

std::uint64_t request(std::uintptr_t base, float x, float y, float z, float heading) {
    if (!context(base) || !valid_position({x, y, z}) || !std::isfinite(heading)) return 0;
    if (current_base != base) {
        if (current_base) return 0;
        current_base = base;
    }
    for (unsigned slot = 0; slot < slot_count; ++slot) {
        if (spawns[slot].ticket) continue;
        const auto ticket = (++sequence << 8) | (slot + 1u);
        spawns[slot] = {ticket, GetTickCount64(), 0, 0, x, y, z, heading, Phase::selecting};
        set_receipt(slot, ticket);
        report_stage(ticket, Progress::selecting);
        return ticket;
    }
    return 0;
}

int poll(std::uintptr_t base, std::uint64_t ticket, std::uint32_t& handle) {
    handle = 0;
    const auto slot = slot_for(ticket);
    if (slot < 0 || base != current_base || spawns[slot].ticket != ticket) return failed;
    if (!context(base)) {
        report_stage(ticket, Progress::fault);
        return failed;
    }
    auto& job = spawns[slot];
    const auto now = GetTickCount64();
    if (job.phase == Phase::retiring) return failed;
    __try {
        if (job.phase == Phase::confirmed) {
            const auto receipt = read_receipt(slot);
            if (!exact(base, receipt).empty()) {
                handle = receipt.handle;
                return ready;
            }
            report_stage(ticket, Progress::fault);
        } else if (now - job.began < timeout) {
            if (job.phase == Phase::selecting) {
                job.model = select_model(base);
                if (job.model) {
                    report_stage(ticket, Progress::streaming);
                    stream(base, job.model, false);
                    job.phase = Phase::streaming;
                }
                return waiting;
            }
            if (job.phase == Phase::streaming) {
                if (!stream(base, job.model, true)) {
                    report_stage(ticket, Progress::streaming);
                    return waiting;
                }
                report_stage(ticket, Progress::staging);
                if (!staging_clear(base, job)) return waiting;
                report_stage(ticket, Progress::completion);
                if (submit(base, job)) return waiting;
                job.created_request = false;
                report_stage(ticket, Progress::fault);
            } else if (job.phase == Phase::submitted) {
                const auto receipt = read_receipt(slot);
                const auto candidate = check_receipt(receipt, job.ticket, now);
                if (candidate == Candidate::waiting) return waiting;
                if (candidate == Candidate::valid) {
                    if (!usable(base, job, receipt, now)) return waiting;
                    job.phase = Phase::confirmed;
                    report_stage(ticket, Progress::confirmed);
                    handle = receipt.handle;
                    return ready;
                }
                report_stage(ticket, Progress::fault);
            }
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        // 可能已入队的任务保留本次完成回执，后续只清理该回执确认的实体。
        report_stage(ticket, Progress::fault);
    }
    job.phase = Phase::retiring;
    return failed;
}

int release(std::uintptr_t base, std::uint64_t ticket) {
    const auto slot = slot_for(ticket);
    if (slot < 0 || base != current_base || !context(base)) return failed;
    if (released[slot] == ticket) return ready;
    if (spawns[slot].ticket != ticket) return failed;
    spawns[slot].phase = Phase::retiring;
    return guarded_cleanup(base, slot, GetTickCount64());
}

bool handoff(std::uintptr_t base, std::uint64_t ticket) {
    const auto slot = slot_for(ticket);
    if (slot < 0 || base != current_base || !context(base)) return false;
    if (released[slot] == ticket) return true;
    if (spawns[slot].ticket != ticket || spawns[slot].phase != Phase::confirmed) return false;
    __try {
        const auto receipt = read_receipt(slot);
        if (receipt.ticket != ticket || receipt.conflict || !receipt.entity) return false;
        bool retired{};
        if (!valid_ped(base, receipt.handle, &retired) && !retired) return false;
        if (!retired && (exact(base, receipt).empty() || shape_v22::ped_model(receipt.entity) != spawns[slot].model))
            return false;
        // 创建描述符已由游戏拥有。结束菜单追踪，让已交付警员保留游戏的离场行为。
        complete(slot);
        return true;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return false;
    }
}

}
#endif
