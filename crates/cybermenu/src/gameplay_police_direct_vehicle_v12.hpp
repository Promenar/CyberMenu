#pragma once

#include <cmath>
#include <cstdint>

namespace police_direct_vehicle_v12 {

constexpr std::uint64_t model_hash = 0xE72C86983FEF4C16ull; // Lowline
constexpr std::uint32_t police_preset = 0x25A217E7u;
constexpr std::uint32_t police_kit = 0x5542604Eu;
constexpr std::uint32_t police_parts[]{0x964A9DD9u, 0x8B1EA617u, 0xDC4AC3FFu, 0xFA62E35Fu};
constexpr std::uint64_t loading_ms = 6500, creation_ms = 5000, preset_ms = 3200;
constexpr unsigned slot_count = 12;

enum class Phase { free, loading, submitted, configuring, ready, rollback, failed, quarantined };
enum class Progress : unsigned {
    none = 0, model_streaming = 1, spawn_blocked = 2, creation_callback = 3,
    police_preset = 4, complete = 5, native_fault = 6
};

struct Slot {
    std::uintptr_t base{}, entity{};
    std::uint64_t ticket{}, expires{}, next_attempt{};
    std::uint64_t ref_a{}, ref_b{};
    std::uint32_t handle{};
    Phase phase{};
    Progress progress{};
    float x{}, y{}, z{}, heading{};
    bool preset_asked{}, destruction_asked{};
};

struct FinishedProgress {
    std::uintptr_t base{};
    std::uint64_t ticket{};
    Progress progress{};
};

struct Book {
    Slot slots[slot_count]{};
    FinishedProgress finished[slot_count]{};
    std::uint64_t latest{};
    unsigned next_finished{};

    constexpr Progress progress(std::uintptr_t base, std::uint64_t ticket) const {
        if (!base || !ticket) return Progress::none;
        for (const auto& slot : slots)
            if (slot.base == base && slot.ticket == ticket) return slot.progress;
        for (const auto& entry : finished)
            if (entry.base == base && entry.ticket == ticket) return entry.progress;
        return Progress::none;
    }

    constexpr Slot* find(std::uintptr_t base, std::uint64_t ticket) {
        for (auto& slot : slots)
            if (slot.ticket && slot.ticket == ticket && (!base || slot.base == base)) return &slot;
        return nullptr;
    }

    Slot* find_vehicle(std::uintptr_t base, std::uint32_t handle) {
        for (auto& slot : slots)
            if (slot.base == base && slot.phase == Phase::ready && slot.handle == handle) return &slot;
        return nullptr;
    }

    constexpr std::uint64_t reserve(std::uintptr_t base, std::uint64_t now) {
        if (!base || latest == UINT64_MAX) return 0;
        for (auto& slot : slots) {
            if (slot.phase != Phase::free) continue;
            slot.base = base;
            slot.ticket = ++latest;
            slot.expires = now + loading_ms;
            slot.phase = Phase::loading;
            slot.progress = Progress::model_streaming;
            return slot.ticket;
        }
        return 0;
    }

    constexpr bool waiting_for_spawn(std::uintptr_t base, std::uint64_t ticket, bool blocked, std::uint64_t next_attempt) {
        auto* slot = find(base, ticket);
        if (!slot || slot->phase != Phase::loading) return false;
        slot->progress = blocked ? Progress::spawn_blocked : Progress::model_streaming;
        if (next_attempt) slot->next_attempt = next_attempt;
        return true;
    }

    constexpr bool fault(std::uintptr_t base, std::uint64_t ticket) {
        auto* slot = find(base, ticket);
        if (!slot) return false;
        slot->progress = Progress::native_fault;
        return true;
    }

    constexpr bool submit(std::uintptr_t base, std::uint64_t ticket, std::uint64_t now) {
        auto* slot = find(base, ticket);
        if (!slot || slot->phase != Phase::loading) return false;
        slot->expires = now + creation_ms;
        slot->next_attempt = 0;
        slot->phase = Phase::submitted;
        slot->progress = Progress::creation_callback;
        return true;
    }

    constexpr bool complete(std::uint64_t ticket, std::uintptr_t entity, std::uint32_t handle) {
        auto* slot = find(0, ticket);
        if (!slot) return false;
        if (slot->entity) {
            if (slot->entity == entity && slot->handle == handle) return true;
            slot->phase = Phase::quarantined;
            slot->progress = Progress::native_fault;
            return false;
        }
        if ((slot->phase != Phase::submitted && slot->phase != Phase::rollback) || !entity ||
            ((handle >> 17) & 31u) != 2u || (handle & 0x1FFFFu) == 0x1FFFFu) {
            slot->phase = Phase::quarantined;
            slot->progress = Progress::native_fault;
            return false;
        }
        slot->entity = entity;
        slot->handle = handle;
        if (slot->phase == Phase::submitted) {
            slot->phase = Phase::configuring;
            slot->progress = Progress::police_preset;
        }
        return true;
    }

    constexpr bool fail(std::uint64_t ticket) {
        auto* slot = find(0, ticket);
        if (!slot || slot->entity || (slot->phase != Phase::submitted && slot->phase != Phase::rollback)) return false;
        slot->phase = Phase::failed;
        slot->progress = Progress::native_fault;
        return true;
    }

    constexpr bool confirm(std::uintptr_t base, std::uint64_t ticket, std::uintptr_t entity, std::uint32_t handle) {
        auto* slot = find(base, ticket);
        if (!slot || slot->phase != Phase::configuring || slot->entity != entity || slot->handle != handle) return false;
        slot->phase = Phase::ready;
        slot->progress = Progress::complete;
        return true;
    }

    constexpr bool cancel(std::uintptr_t base, std::uint64_t ticket) {
        auto* slot = find(base, ticket);
        if (!slot) return true;
        if (slot->phase == Phase::loading || slot->phase == Phase::failed) return forget(base, ticket);
        if (slot->phase != Phase::quarantined) slot->phase = Phase::rollback;
        return false;
    }

    constexpr bool forget(std::uintptr_t base, std::uint64_t ticket) {
        auto* slot = find(base, ticket);
        if (!slot) return false;
        finished[next_finished] = {slot->base, slot->ticket, slot->progress};
        next_finished = (next_finished + 1) % slot_count;
        *slot = {};
        return true;
    }
};

struct Orientation {
    float right[4]{}, forward[4]{}, up[4]{};
};

inline Orientation orientation(float radians) {
    const auto sine = std::sin(radians), cosine = std::cos(radians);
    return {{cosine, sine, 0, 0}, {-sine, cosine, 0, 0}, {0, 0, 1, 0}};
}

inline bool finite_spawn(float x, float y, float z, float heading) {
    return std::isfinite(heading) && std::fabs(x) < 32768.0f &&
        std::fabs(y) < 32768.0f && std::fabs(z) < 2700.0f;
}

}

#if defined(MANDYMENU_POLICE_DIRECT_VEHICLE_NATIVE)
namespace police_direct_vehicle_v12 {

// 指纹取自 Xbox 1.0.2.1。组装描述符采用该版已有的脱离脚本后台创建路径。
constexpr GameEntry submit_vehicle{0x007920B0, 0xE44BA4054F98ED6Full};
constexpr GameEntry submit_worker{0x00792150, 0xD652E01474B5A7BFull};
constexpr GameEntry retain_callbacks{0x012BA500, 0x6F23B44F549231A3ull};
constexpr GameEntry unpack_callbacks{0x012BA420, 0x39C32C200B34632Aull};
constexpr GameEntry descriptor_init{0x05285AB0, 0x61AA07DF0CDC23C8ull};
constexpr GameEntry descriptor_cleanup{0x052858A0, 0x60AEAFAA66D2444Full};
constexpr GameEntry descriptor_cleanup_impl{0x052858D0, 0xC4021706988C4B4Dull};
constexpr GameEntry cleanup_list{0x05224170, 0xCBC5B666AB1961FEull};
constexpr GameEntry cleanup_memory{0x04D9C130, 0xD40B4AD3BFBC4910ull};
constexpr GameEntry model_lookup{0x000BF810, 0xF86D1E0A6FC360D1ull};
constexpr GameEntry model_stream{0x01947800, 0xFC9516A6ABD2488Bull};
constexpr GameEntry queue_destroy{0x009EA7E0, 0x93D4283502556B61ull};
constexpr GameEntry apply_preset{0x04A7E950, 0x2DBF5EC348E3303Aull};
constexpr GameEntry apply_preset_worker{0x04ABD8E0, 0x9FE67A3E223C0262ull};
constexpr GameEntry apply_preset_impl{0x03815BE0, 0x5569AE67C787E1B9ull};
constexpr GameEntry mod_component{0x04E68150, 0x186607A27650FE42ull};
constexpr GameEntry original_descriptor{0x03011E13, 0x560E50920F6B781Bull};
constexpr GameEntry original_receipt{0x03011FA0, 0x6DBD98AFAFBC9ACBull};
constexpr GameEntry original_success{0x04AB8FC0, 0x15B2AE4ABDDB30EFull};
constexpr GameEntry original_failure{0x04AB8E60, 0x8F03D1A411EFFA8Cull};
constexpr GameEntry functor_nop{0x00004380, 0xF5080FB3D208BB80ull};
constexpr GameEntry passenger_count{0x04A83090, 0x204D5778C8C0794Cull};
constexpr GameEntry sphere_visible{0x03CD4A50, 0x83255348F4A96C56ull};
constexpr GameEntry sphere_visible_worker{0x0208DB30, 0xFED5923267925011ull};
constexpr GameEntry entity_on_screen{0x03C0E320, 0x286CF40629164C75ull};
constexpr GameEntry entity_on_screen_worker{0x02083A50, 0xA02E73D710E9EA98ull};
constexpr GameEntry space_occupied{0x03E8C290, 0x735072877E98E3D9ull};
constexpr GameEntry space_occupied_worker{0x03EA0030, 0x474C017420E68492ull};

SRWLOCK book_lock = SRWLOCK_INIT;
Book vehicle_book{};
std::atomic<std::uintptr_t> verified_image{};

bool supports(std::uintptr_t base) {
    if (!base) return false;
    if (verified_image.load(std::memory_order_relaxed) == base) return true;
    if (!checked_build(base) || !supported(base, {submit_vehicle, submit_worker, retain_callbacks, unpack_callbacks,
            descriptor_init, descriptor_cleanup, descriptor_cleanup_impl, cleanup_list, cleanup_memory,
            model_lookup, model_stream, queue_destroy, apply_preset, apply_preset_worker, apply_preset_impl,
            mod_component, original_descriptor, original_receipt, original_success, original_failure, functor_nop,
            passenger_count, person_in_seat, model_seats, model_seats_impl, entity_from_ref, wardrobe_v22::make_ref,
            gameplay_camera_active, sphere_visible, sphere_visible_worker, entity_on_screen, entity_on_screen_worker,
            space_occupied, space_occupied_worker})) return false;
    verified_image.store(base, std::memory_order_relaxed);
    return true;
}

bool mutation_context(std::uintptr_t base) {
    if (base != script.base || script.disabled || !supports(base) || !ammo_lock_usable()) return false;
    const auto thread = ammo_thread_id();
    return thread != UINT32_MAX && ammo_lock_owner(base + vm_lock_rva) == thread && ammo_lock_depth(base + vm_lock_rva) != 0;
}

template<class Operation>
auto update_book(const Operation& operation) -> decltype(operation(vehicle_book)) {
    AcquireSRWLockExclusive(&book_lock);
    const auto result = operation(vehicle_book);
    ReleaseSRWLockExclusive(&book_lock);
    return result;
}

Slot snapshot(std::uintptr_t base, std::uint64_t ticket) {
    AcquireSRWLockShared(&book_lock);
    const auto* found = vehicle_book.find(base, ticket);
    const auto value = found ? *found : Slot{};
    ReleaseSRWLockShared(&book_lock);
    return value;
}

unsigned progress_stage(std::uintptr_t base, std::uint64_t ticket) {
    AcquireSRWLockShared(&book_lock);
    const auto progress = vehicle_book.progress(base, ticket);
    ReleaseSRWLockShared(&book_lock);
    return static_cast<unsigned>(progress);
}

void copy_ticket(std::uint64_t* destination, const std::uint64_t* source) noexcept {
    *destination = *source;
}

void vehicle_created(const std::uint64_t* capture, std::uint32_t, std::uintptr_t entity) noexcept {
    std::uint64_t ticket{};
    if (!capture || !read_game_value(reinterpret_cast<std::uintptr_t>(capture), ticket)) return;
    std::uint32_t handle{};
    if (entity && entity <= UINTPTR_MAX - 0xA0) read_game_value(entity + 0x9C, handle);
    update_book([&](Book& book) { return book.complete(ticket, entity, handle); });
}

void vehicle_failed(const std::uint64_t* capture, std::uint32_t) noexcept {
    std::uint64_t ticket{};
    if (capture && read_game_value(reinterpret_cast<std::uintptr_t>(capture), ticket))
        update_book([&](Book& book) { return book.fail(ticket); });
}

struct Functor {
    const std::uint64_t* capture{};
    std::uintptr_t call{};
    void (*copy)(std::uint64_t*, const std::uint64_t*){};
    std::uintptr_t destroy{};
};
static_assert(sizeof(Functor) == 0x20, "异步生成 functor 布局");

struct alignas(16) Descriptor {
    std::uint8_t bytes[0x740]{};

    template<class T> void put(std::size_t offset, const T& value) {
        std::memcpy(bytes + offset, &value, sizeof(value));
    }
    template<class T> T get(std::size_t offset) const {
        T value{};
        std::memcpy(&value, bytes + offset, sizeof(value));
        return value;
    }
};

void close_descriptor(std::uintptr_t base, Descriptor& desc) {
    // 与原游戏栈描述符的释放次序一致。
    desc.put<std::uint64_t>(0x350, 0x16);
    checked_function<void (*)(void*)>(base, descriptor_cleanup.rva)(desc.bytes + 0x280);
    desc.put<std::uint64_t>(0x158, 0x10);
    desc.put<std::uint32_t>(0x144, 0);
    const auto list_memory = desc.get<std::uintptr_t>(0x148);
    const auto free_memory = checked_function<void (*)(std::uintptr_t)>(base, cleanup_memory.rva);
    if (list_memory) free_memory(list_memory);
    desc.put<std::uint32_t>(0x140, 0);
    desc.put<std::uintptr_t>(0x148, 0);
    checked_function<void (*)(std::uintptr_t)>(base, cleanup_list.rva)(desc.get<std::uintptr_t>(0x130));
    desc.put<std::uint32_t>(0xCC, 0);
    const auto mod_memory = desc.get<std::uintptr_t>(0xD0);
    if (mod_memory) free_memory(mod_memory);
}

bool model_ready(std::uintptr_t base, bool request_stream) {
    const auto stream = checked_function<std::uint8_t (*)(std::uint64_t, std::uint8_t)>(base, model_stream.rva);
    if (stream(model_hash, 1)) return true;
    if (request_stream) stream(model_hash, 0);
    return false;
}

// 返回 1 代表引擎已受理，0 代表明确拒绝，-1 代表受理状态不明。后者仍保留回调票据。
int submit_native(const Slot& slot) {
    const auto base = slot.base;
    alignas(16) Descriptor desc{};
    __try {
        std::uint32_t model = 0x3FFFFFu;
        const auto archetype = checked_function<std::uintptr_t (*)(std::uint64_t, std::uint32_t*, unsigned)>(
            base, model_lookup.rva)(model_hash, &model, 0);
        std::uint8_t kind{};
        if (!archetype || !read_game_value(archetype + 0x99, kind) || (kind & 7u) != 5u ||
            (model & 0x3FFFFFu) == 0x3FFFFFu) return 0;

        checked_function<void (*)(void*)>(base, descriptor_init.rva)(desc.bytes);
        __try {
            const auto facing = orientation(slot.heading);
            const float position[4]{slot.x, slot.y, slot.z, 0};
            desc.put<std::uint32_t>(0x630, model);
            desc.put<std::uint64_t>(0x634, 0x500000004ull);
            desc.put(0x650, facing);
            desc.put(0x680, position);
            desc.put<std::uint8_t>(0x691, 1);
            desc.put<std::uint16_t>(0x693, 0x101);
            desc.put<std::uint8_t>(0x6E0, 9);
            desc.put<std::uint16_t>(0x730, 0x10);

            const auto nop = base + functor_nop.rva;
            const Functor success{&slot.ticket, reinterpret_cast<std::uintptr_t>(vehicle_created), copy_ticket, nop};
            const Functor failure{&slot.ticket, reinterpret_cast<std::uintptr_t>(vehicle_failed), copy_ticket, nop};
            const Functor condition{};
            using Submit = std::uint32_t (*)(const Functor*, const Functor*, const void*, const Functor*);
            return checked_function<Submit>(base, submit_vehicle.rva)(&success, &failure, desc.bytes, &condition) != UINT32_MAX;
        } __finally {
            close_descriptor(base, desc);
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return -1;
    }
}

enum class EntityState { uncertain, exact, retired };

EntityState current_entity(const Slot& slot, GameRef& ref) {
    bool retired{};
    const auto entity = valid_entity(slot.base, slot.handle, vehicle_kind, &retired);
    if (retired) return EntityState::retired;
    if (!entity || entity != slot.entity) return EntityState::uncertain;
    ref = wardrobe_v22::ref_of(slot.base, entity);
    if (ref.empty() || (slot.ref_a && (slot.ref_a != ref.a || slot.ref_b != ref.b)) ||
        resolve_entity_ref(slot.base, ref) != entity) return EntityState::uncertain;
    return EntityState::exact;
}

bool model_matches(std::uintptr_t entity) {
    std::uintptr_t model{};
    std::uint64_t found{};
    return read_game_value(entity + 0x20, model) && model &&
        read_game_value(model + 0x60, found) && found == model_hash;
}

bool available_to_ambient(std::uintptr_t entity) {
    std::uint32_t flags{};
    return read_game_value(entity + 0xE8, flags) && (flags & 0x380000u) != 0x180000u;
}

bool preset_matches(std::uintptr_t base, std::uint32_t handle) {
    const auto part_component = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, mod_component.rva)(handle);
    std::uint32_t kit{}, count{};
    std::uintptr_t parts{};
    if (!part_component || !read_game_value(part_component + 0x2E0, kit) || kit != police_kit ||
        !read_game_value(part_component + 0x304, count) || !count || count > 256 ||
        !read_game_value(part_component + 0x308, parts) || !parts) return false;
    unsigned matched{};
    for (std::uint32_t i = 0; i < count; ++i) {
        std::uintptr_t definition{};
        std::uint32_t hash{};
        if (!read_game_value(parts + sizeof(std::uintptr_t) * i, definition) || !definition ||
            !read_game_value(definition + 0x20, hash)) return false;
        for (unsigned part = 0; part < 4; ++part)
            if (hash == police_parts[part]) matched |= 1u << part;
    }
    return matched == 15;
}

bool hidden_and_distant(std::uintptr_t base, Position point, float radius, float minimum_distance) {
    const auto actor = current_resource_player(base);
    if (!same_playable_player(base, actor) || !valid_position(point) ||
        !guarded_ammo_vm<std::uint8_t>(base, gameplay_camera_active)) return false;
    const auto player_at = ped_position(actor.entity);
    if (!valid_position(player_at)) return false;
    const auto dx = point.x - player_at.x, dy = point.y - player_at.y, dz = point.z - player_at.z;
    if (dx * dx + dy * dy + dz * dz < minimum_distance * minimum_distance) return false;
    const auto at = waypoint_detail::Vector{point, 0}.cells();
    return !guarded_ammo_vm<std::uint8_t>(base, sphere_visible, at.a, at.b, cell(radius));
}

bool clear_for_submission(std::uintptr_t base, const Slot& slot) {
    const Position point{slot.x, slot.y, slot.z};
    if (!hidden_and_distant(base, point, 9.0f, 60.0f)) return false;
    const auto at = waypoint_detail::Vector{point, 0}.cells();
    return !guarded_ammo_vm<std::uint8_t>(base, space_occupied, at.a, at.b,
        cell(5.0f), 0u, 1u, 1u, 0u, 0u, Cell{}, Cell{}, 0u);
}

bool rollback(std::uintptr_t base, std::uint64_t ticket) {
    const auto slot = snapshot(base, ticket);
    if (!slot.ticket) return true;
    if (slot.phase == Phase::failed) return update_book([&](Book& book) { return book.forget(base, ticket); });
    if (slot.phase != Phase::rollback || !slot.entity) return false;
    __try {
        GameRef ref{};
        const auto state = current_entity(slot, ref);
        if (state == EntityState::retired) return update_book([&](Book& book) { return book.forget(base, ticket); });
        if (state != EntityState::exact || slot.destruction_asked || GetTickCount64() < slot.next_attempt ||
            !available_to_ambient(slot.entity) || !model_matches(slot.entity) ||
            !hidden_and_distant(base, ped_position(slot.entity), 9.0f, 35.0f) ||
            guarded_ammo_vm<std::uint8_t>(base, entity_on_screen, ref.a, ref.b) ||
            guarded_ammo_vm<int>(base, passenger_count, ref.a, ref.b) != 0 ||
            !guarded_ammo_vm<GameRef>(base, person_in_seat, ref.a, ref.b, std::int32_t{-1}).empty()) return false;
        if (snapshot(base, ticket).phase != Phase::rollback || current_entity(slot, ref) != EntityState::exact)
            return false;
        const auto queued = checked_function<std::uint8_t (*)(std::uintptr_t, std::uint8_t)>(
            base, queue_destroy.rva)(slot.entity, 0) != 0;
        update_book([&](Book& book) {
            auto* current = book.find(base, ticket);
            if (!current || current->phase != Phase::rollback) return false;
            current->destruction_asked = queued;
            current->next_attempt = GetTickCount64() + 300;
            return true;
        });
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return false;
    }
    return false;
}

bool cancel(std::uintptr_t base, std::uint64_t ticket) {
    if (!ticket || !mutation_context(base)) return false;
    if (update_book([&](Book& book) { return book.cancel(base, ticket); })) return true;
    return rollback(base, ticket);
}

void maintenance(std::uintptr_t base) {
    if (!mutation_context(base)) return;
    const auto now = GetTickCount64();
    std::uint64_t pending[slot_count]{};
    update_book([&](Book& book) {
        unsigned used{};
        for (auto& slot : book.slots) {
            if (slot.base != base) continue;
            if (slot.phase == Phase::rollback || slot.phase == Phase::failed)
                pending[used++] = slot.ticket;
            else if (slot.phase != Phase::ready && slot.phase != Phase::quarantined && now >= slot.expires) {
                const auto ticket = slot.ticket;
                if (!book.cancel(base, ticket)) pending[used++] = ticket;
            }
        }
        return used;
    });
    for (const auto ticket : pending) if (ticket) rollback(base, ticket);
}

std::uint64_t request(std::uintptr_t base, float x, float y, float z, float heading) {
    if (!finite_spawn(x, y, z, heading) || !mutation_context(base)) return 0;
    maintenance(base);
    return update_book([&](Book& book) {
        const auto ticket = book.reserve(base, GetTickCount64());
        if (auto* slot = book.find(base, ticket)) {
            slot->x = x;
            slot->y = y;
            slot->z = z;
            slot->heading = heading;
        }
        return ticket;
    });
}

int configure(const Slot& slot, std::uint64_t now, std::uint32_t& handle) {
    const auto base = slot.base;
    GameRef ref{};
    const auto state = current_entity(slot, ref);
    if (state == EntityState::retired) return -1;
    if (state != EntityState::exact || !model_matches(slot.entity) || !available_to_ambient(slot.entity)) return 0;
    if (!slot.preset_asked) {
        const auto marked = update_book([&](Book& book) {
            auto* current = book.find(base, slot.ticket);
            if (!current || current->phase != Phase::configuring) return false;
            current->ref_a = ref.a;
            current->ref_b = ref.b;
            current->preset_asked = true;
            current->expires = now + preset_ms;
            return true;
        });
        if (marked) guarded_ammo_vm(base, apply_preset, ref.a, ref.b, police_preset);
        return 0;
    }
    if (!preset_matches(base, slot.handle) || guarded_ammo_vm<int>(base, model_seats, model_hash) != 4 ||
        current_entity(slot, ref) != EntityState::exact) return 0;
    if (!update_book([&](Book& book) { return book.confirm(base, slot.ticket, slot.entity, slot.handle); })) return 0;
    handle = slot.handle;
    return 1;
}

int poll(std::uintptr_t base, std::uint64_t ticket, std::uint32_t& handle) {
    handle = 0;
    if (!base || !ticket) return -1;
    const auto slot = snapshot(base, ticket);
    if (!slot.ticket || slot.phase == Phase::failed || slot.phase == Phase::rollback || slot.phase == Phase::quarantined)
        return -1;
    if (!mutation_context(base)) return 0;
    const auto now = GetTickCount64();
    if (slot.phase != Phase::ready && now >= slot.expires) {
        cancel(base, ticket);
        return -1;
    }
    __try {
        if (slot.phase == Phase::loading) {
            const auto ask = now >= slot.next_attempt;
            if (!model_ready(base, ask)) {
                update_book([&](Book& book) { return book.waiting_for_spawn(base, ticket, false, ask ? now + 600 : 0); });
                return 0;
            }
            // 模型流送完成后重新核对出生点，视野或道路状态可能已变化。
            if (!clear_for_submission(base, slot)) {
                update_book([&](Book& book) { return book.waiting_for_spawn(base, ticket, true, 0); });
                return 0;
            }
            if (!update_book([&](Book& book) { return book.submit(base, ticket, now); })) return -1;
            const auto submitted = submit_native(slot);
            if (submitted == 1) return 0;
            if (!submitted) update_book([&](Book& book) { return book.fail(ticket); });
            else update_book([&](Book& book) { return book.fault(base, ticket); });
        } else if (slot.phase == Phase::submitted) {
            return 0;
        } else if (slot.phase == Phase::configuring) {
            const auto status = configure(slot, now, handle);
            if (status >= 0) return status;
        } else if (slot.phase == Phase::ready) {
            GameRef ref{};
            if (current_entity(slot, ref) == EntityState::exact) {
                handle = slot.handle;
                return 1;
            }
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        // 原生调用可能在返回前已受理，继续保留票据直至确认结束。
        update_book([&](Book& book) { return book.fault(base, ticket); });
    }
    cancel(base, ticket);
    return -1;
}

bool release(std::uintptr_t base, std::uint32_t handle) {
    if (!handle || !mutation_context(base)) return false;
    const auto slot = update_book([&](Book& book) {
        const auto* found = book.find_vehicle(base, handle);
        return found ? *found : Slot{};
    });
    if (!slot.ticket) return false;
    __try {
        GameRef ref{};
        const auto state = current_entity(slot, ref);
        if (state != EntityState::retired && state != EntityState::exact) return false;
        // 该创建路径无需脚本占有权。结束跟踪即可，已出动车继续在游戏世界由引擎管理。
        return update_book([&](Book& book) { return book.forget(base, slot.ticket); });
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return false;
    }
}

}
#endif
