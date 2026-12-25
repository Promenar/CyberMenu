#pragma once

#include <array>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <limits>

namespace mission_timer_v2 {

enum class Site { none, borescope, drill };

constexpr std::uint32_t shared_program = 0x08D17348;
constexpr std::uintptr_t borescope_pc = 0x798304;
constexpr std::uintptr_t drill_pc = 0x7FB6C5;
constexpr std::uint64_t activity_ms = 450;

constexpr Site identify_site(std::uint32_t program, std::uintptr_t pc, int arguments, int results) {
    if (arguments != 0 || results != 1) return Site::none;
    if (program == shared_program && pc == borescope_pc) return Site::borescope;
    if (program == shared_program && pc == drill_pc) return Site::drill;
    return Site::none;
}

enum class Remaining { unknown, integer, floating };

constexpr std::uint8_t operand_key[]{0x85, 0x94, 0xA7, 0xB6};
constexpr std::uint32_t scope_timer_type = 0x5034;
constexpr std::uintptr_t drill_remaining_offset = 0x20;
constexpr std::size_t borescope_suffix_length = 22;
constexpr std::size_t drill_suffix_length = 19;

constexpr std::uint16_t decoded_opcode(const std::uint8_t* bytes) {
    const std::uint32_t raw = bytes[0] | (std::uint32_t{bytes[1]} << 8);
    return static_cast<std::uint16_t>(raw * 0x3315);
}

constexpr std::uint8_t decoded_operand(const std::uint8_t* instruction, std::size_t index) {
    return static_cast<std::uint8_t>((instruction[2 + index] ^ operand_key[index]) * 0x6D);
}

constexpr Remaining countdown_consumption(Site site, const std::uint8_t* bytes, std::size_t length) {
    if (site == Site::none || !bytes ||
        length < (site == Site::borescope ? borescope_suffix_length : drill_suffix_length)) return Remaining::unknown;
    // GET_FRAME_TIME 的结果只能经过乘 1000、减去、零下限，再写回同一个计时对象。
    const auto constant = decoded_opcode(bytes);
    if ((constant != 0x02E && constant != 0x02F) || decoded_operand(bytes, 0) != 0 ||
        decoded_operand(bytes, 1) != 0 || decoded_operand(bytes, 2) != 0x7A ||
        decoded_operand(bytes, 3) != 0x44 || decoded_opcode(bytes + 6) != 0x112) return Remaining::unknown;
    const auto first = decoded_opcode(bytes + 8);
    const auto second = decoded_opcode(bytes + 10);
    const auto third = decoded_opcode(bytes + 12);
    const auto fourth = decoded_opcode(bytes + 14);
    Remaining remaining = Remaining::unknown;
    if (first == 0x15E && second == 0x0FE && third == 0x021 && fourth == 0x141)
        remaining = Remaining::integer;
    else if (first == 0x100 && ((second == 0x15E && third == 0x021 && fourth == 0x141) ||
        (second == 0x021 && third == 0x145 && fourth == 0x15E)))
        remaining = Remaining::floating;

    const auto* write = bytes + 16;
    const auto write_opcode = decoded_opcode(write);
    if (site == Site::borescope && write_opcode == 0x088 && decoded_operand(write, 0) == 2 &&
        (decoded_operand(write, 1) | (std::uint32_t{decoded_operand(write, 2)} << 8)) == scope_timer_type)
        return remaining;
    if (site == Site::drill && ((write_opcode == 0x065 && std::uintptr_t{decoded_operand(write, 0)} + 8 == drill_remaining_offset) ||
        (write_opcode == 0x073 && std::uintptr_t{decoded_operand(write, 0)} == drill_remaining_offset)))
        return remaining;
    return Remaining::unknown;
}

struct Instance {
    Site site = Site::none;
    std::uintptr_t vm = 0;
    std::uint32_t thread = 0;
    std::uintptr_t owner = 0;
    std::uintptr_t timer = 0;
    std::uint32_t generation = 0;
    std::uint32_t phase = 0;

    constexpr bool same_timer(const Instance& other) const {
        return site == other.site && vm == other.vm && thread == other.thread && owner == other.owner && timer == other.timer;
    }

    constexpr bool valid() const {
        return site != Site::none && vm && thread && thread != UINT32_MAX && owner && timer && owner != timer;
    }
};

struct Registry {
    void set_enabled(bool enabled) {
        if (requested == enabled) return;
        requested = enabled;
        entries = {};
    }

    bool apply(Instance instance, bool running, std::uint64_t now) {
        if (!requested || !instance.valid()) return false;
        Entry* vacancy = nullptr;
        for (auto& item : entries) {
            if (item.instance.same_timer(instance)) {
                if (now >= item.seen) {
                    if (running) item = {instance, now};
                    else if (item.instance.generation == instance.generation && item.instance.phase == instance.phase) item = {};
                }
                return running;
            }
            if (!fresh(item, now) && !vacancy) vacancy = &item;
        }
        if (running && vacancy) *vacancy = {instance, now};
        return running;
    }

    int count(std::uint64_t now) const {
        int active = 0;
        if (requested) {
            for (const auto& entry : entries) active += fresh(entry, now) ? 1 : 0;
        }
        return active;
    }

private:
    struct Entry {
        Instance instance{};
        std::uint64_t seen = 0;
    };

    static bool fresh(const Entry& item, std::uint64_t now) {
        return item.instance.valid() && now >= item.seen && now - item.seen < activity_ms;
    }

    bool requested = false;
    std::array<Entry, 64> entries{};
};

inline bool positive_remaining(Remaining kind, std::uint64_t cell) {
    constexpr std::uint32_t ceiling_ms = 60u * 60u * 1000u;
    if (cell == 0 || cell > UINT32_MAX) return false;
    if (kind == Remaining::integer) return cell <= ceiling_ms;
    if (kind != Remaining::floating) return false;
    const auto low = static_cast<std::uint32_t>(cell);
    float value = 0;
    std::memcpy(&value, &low, sizeof(value));
    return value >= std::numeric_limits<float>::min() && value <= static_cast<float>(ceiling_ms);
}

} // namespace mission_timer_v2

#ifndef MANDY_MISSION_TIMER_V2_POLICY_ONLY
extern "C" void mandy_v2_mission_timer_hook(NativeCall* call) noexcept;

namespace mission_timer_v2 {

using checkpoint_v25::current_vm;
using checkpoint_v25::enough_stack;
using checkpoint_v25::exact_opcode;
using checkpoint_v25::field;
using checkpoint_v25::native_return_rva;

constexpr auto frame_time_rva = 0x03E85740u;
constexpr std::uint8_t native_prefix[]{0x56, 0x48, 0x83, 0xEC, 0x20, 0x83, 0x79, 0x10, 0x00, 0x48, 0x89, 0xCE};
constexpr std::uint64_t native_digest = 0xD34DD3F6F1EB6FC4ull;
constexpr std::uint32_t scope_type = 0x274E;
constexpr std::uint32_t drill_type = 0x32F0;
constexpr std::uint32_t drill_timer_type = 0x6EA8;

std::atomic<std::uintptr_t> hook_base{0};
std::atomic<std::uintptr_t> original_frame_time{0};
std::atomic<std::uint32_t> vm_tls_offset{0};
std::atomic<bool> installed{false};
std::atomic<std::uint64_t> request_generation{0};
SRWLOCK registry_lock = SRWLOCK_INIT;
Registry registry{};

bool ready(std::uintptr_t base) {
    return base && installed.load(std::memory_order_acquire) && hook_base.load(std::memory_order_relaxed) == base;
}

bool type_entry(std::uintptr_t program, std::uint32_t index, std::uintptr_t& entry) {
    constexpr std::size_t record_size = 0x88;
    std::uint32_t count = 0;
    std::uintptr_t table = 0;
    std::uintptr_t owner = 0;
    std::uint32_t observed = 0;
    if (!field(program, 0x28, count) || index >= count || !field(program, 0x30, table) ||
        !table || table > UINTPTR_MAX - std::uintptr_t(index) * record_size) return false;
    entry = table + std::uintptr_t(index) * record_size;
    return field(entry, 0x50, owner) && owner == program && field(entry, 0x1C, observed) && observed == index;
}

bool resolve_type(std::uintptr_t program, std::uint32_t reference, std::uintptr_t& entry) {
    std::uint32_t own_types = 0;
    if (!field(program, 0x28, own_types)) return false;
    if (reference < own_types) return type_entry(program, reference, entry);
    std::uintptr_t imports = 0;
    std::uint32_t count = 0;
    if (!field(program, 0x140, count) || count > 64 || !field(program, 0x148, imports) || !imports) return false;
    for (std::uint32_t i = 1; i < count; ++i) {
        const auto offset = std::uintptr_t(i) * 0x18;
        std::uint32_t first = 0, end = 0;
        std::uintptr_t owner = 0;
        if (!field(imports, offset + 0x10, first) || !field(imports, offset + 0x14, end)) return false;
        if (reference >= first && reference < end)
            return field(imports, offset, owner) && type_entry(owner, reference - first, entry);
    }
    return false;
}

bool is_type(std::uintptr_t program, std::uintptr_t object, std::uint32_t expected) {
    std::uintptr_t descriptor = 0, entry = 0;
    return field(object, 0, descriptor) && resolve_type(program, expected, entry) && descriptor == entry;
}

Remaining checked_sites(std::uintptr_t base, Site site, std::uintptr_t code, std::uint32_t length) {
    constexpr std::uintptr_t scope_controls_pc = 0x798330;
    constexpr std::uintptr_t scope_turn_pc = 0x79837F;
    constexpr std::uintptr_t drill_active_pc = 0x7FB679;
    const auto pc = site == Site::borescope ? borescope_pc : drill_pc;
    const auto suffix_length = site == Site::borescope ? borescope_suffix_length : drill_suffix_length;
    const auto end = site == Site::borescope ? scope_turn_pc + 8 : drill_pc + 8 + drill_suffix_length;
    if (!code || length < end || code > UINTPTR_MAX - end || !exact_opcode(base, code + pc, frame_time_rva, 0))
        return Remaining::unknown;
    if (site == Site::borescope && (!exact_opcode(base, code + scope_controls_pc, 0x04BCA980, 2) ||
        !exact_opcode(base, code + scope_turn_pc, 0x04BCA980, 2))) return Remaining::unknown;
    if (site == Site::drill && !exact_opcode(base, code + drill_active_pc, 0x044CD3B0, 1)) return Remaining::unknown;

    std::uint8_t suffix[borescope_suffix_length]{};
    SIZE_T read = 0;
    const auto* address = reinterpret_cast<const void*>(code + pc + 8);
    if (!ReadProcessMemory(GetCurrentProcess(), address, suffix, suffix_length, &read) || read != suffix_length)
        return Remaining::unknown;
    return countdown_consumption(site, suffix, suffix_length);
}

bool probe(std::uintptr_t base, NativeCall* call, Instance& observation, bool& running) {
    const auto tls = __readgsqword(0x58);
    const auto displacement = vm_tls_offset.load(std::memory_order_relaxed);
    const auto host_thread = ammo_thread_id_at(tls, displacement);
    if (!host_thread || host_thread == UINT32_MAX || host_thread != GetCurrentThreadId() ||
        !current_vm(displacement, observation.vm)) return false;

    std::uintptr_t frame = 0, pc = 0, program = 0, code = 0, instance = 0, top = 0, receiver = 0, args = 0;
    std::uint32_t name = 0, length = 0;
    int results = 0;
    if (!field(observation.vm, 0x48, frame) || !field(frame, 0, pc) || !field(frame, 0x08, program) ||
        !field(program, 0x10, name) || !field(program, 0xE8, code) || !code || pc < code ||
        !field(reinterpret_cast<std::uintptr_t>(call), 0x14, results)) return false;
    observation.site = identify_site(name, pc - code, call->count, results);
    if (observation.site == Site::none || !field(program, 0xF8, length) ||
        !field(observation.vm, 0x90, top) ||
        top != reinterpret_cast<std::uintptr_t>(call->result) || top != reinterpret_cast<std::uintptr_t>(call->args) ||
        !field(observation.vm, 0x08, instance) || !field(instance, 0x348, observation.thread) ||
        !field(frame, 0x10, args) || !field(args, 0, receiver)) return false;

    const auto remaining_kind = checked_sites(base, observation.site, code, length);
    const bool scope = observation.site == Site::borescope;
    const auto owner_type = scope ? scope_type : drill_type;
    const auto timer_type = scope ? scope_timer_type : drill_timer_type;
    std::uint8_t hidden = 0, phase = 0;
    std::uintptr_t destination = 0;
    std::uint64_t remaining = 0;
    observation.owner = receiver;
    // 当前调用的前两格是原版计时写入目标与被减数，确认当前对象确实消费帧增量。
    if (remaining_kind == Remaining::unknown || top < 2 * sizeof(Cell) ||
        !is_type(program, receiver, owner_type) || !field(receiver, scope ? 0x308 : 0x138, observation.timer) ||
        !is_type(program, observation.timer, timer_type) ||
        !field(top - 2 * sizeof(Cell), 0, destination) || destination != observation.timer ||
        !field(top - sizeof(Cell), 0, remaining) || !field(receiver, scope ? 0x298 : 0x119, hidden)) return false;
    if (scope) {
        if (!field(receiver, 0x2ED, phase) || phase > 1 || !field(receiver, 0x2F0, observation.generation)) return false;
    } else {
        if (!field(observation.timer, 0x18, phase) || phase > 4 || !field(observation.timer, 0x24, observation.generation))
            return false;
    }
    observation.phase = phase;
    running = hidden == 0 && (scope || phase == 0) && positive_remaining(remaining_kind, remaining);
    return observation.valid();
}

bool clear_delta(NativeCall* call) {
    __try {
        if (!call || !call->result) return false;
        const auto original = *call->result;
        if (original > UINT32_MAX) return false;
        const auto bits = static_cast<std::uint32_t>(original);
        float seconds = 0;
        std::memcpy(&seconds, &bits, sizeof(seconds));
        if (!(seconds >= 0.f && seconds <= std::numeric_limits<float>::max())) return false;
        *call->result = 0;
        return true;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return false;
    }
}

} // namespace mission_timer_v2

extern "C" int mandy_v2_mission_timer_prepare_hook(std::uintptr_t base, std::uintptr_t original) noexcept {
    using namespace mission_timer_v2;
    std::uint32_t displacement = 0;
    std::uint8_t moved[sizeof(native_prefix) + 14]{};
    constexpr std::uint8_t jump[]{0xFF, 0x25, 0, 0, 0, 0};
    std::uintptr_t continuation = 0;
    if (!base || !checked_build(base) || !ammo_tls_offset(base, vm_lock_enter.digest, displacement) ||
        !matches(base, frame_time_rva, 32, native_digest) ||
        !matches(base, 0x03DE2048, 12, 0x5528B4DD2A1746DDull) ||
        !matches(base, 0x03DE7411, 32, 0xC9D034E2BB2A5413ull) ||
        !matches(base, 0x03DE744D, 32, 0xEB014EF91AA483E1ull) ||
        !matches(base, 0x03DE74B5, 13, 0x25625C3A7CFC6715ull) ||
        !matches(base, 0x03DE74FB, 24, 0x95CFBC0FD32FBA3Bull) || !field(original, 0, moved) ||
        std::memcmp(moved, native_prefix, sizeof(native_prefix)) ||
        std::memcmp(moved + sizeof(native_prefix), jump, sizeof(jump)) ||
        !field(original, sizeof(native_prefix) + sizeof(jump), continuation) ||
        continuation != base + frame_time_rva + sizeof(native_prefix)) return 0;
    const auto previous = original_frame_time.load(std::memory_order_acquire);
    if (previous) return previous == original && hook_base.load(std::memory_order_relaxed) == base;
    hook_base.store(base, std::memory_order_relaxed);
    vm_tls_offset.store(displacement, std::memory_order_relaxed);
    original_frame_time.store(original, std::memory_order_release);
    return 1;
}

extern "C" int mandy_v2_mission_timer_enable_hook(std::uintptr_t base) noexcept {
    using namespace mission_timer_v2;
    std::uint8_t patched[sizeof(native_prefix)]{};
    std::uintptr_t detour = 0;
    if (!base || !original_frame_time.load(std::memory_order_acquire) ||
        hook_base.load(std::memory_order_relaxed) != base || !field(base, frame_time_rva, patched)) return 0;
    std::memcpy(&detour, patched + 2, sizeof(detour));
    if (patched[0] != 0x48 || patched[1] != 0xB8 || patched[10] != 0xFF || patched[11] != 0xE0 ||
        detour != reinterpret_cast<std::uintptr_t>(&mandy_v2_mission_timer_hook)) return 0;
    installed.store(true, std::memory_order_release);
    return 1;
}

extern "C" void mandy_v2_mission_timer_set_enabled(std::uintptr_t base, int enabled) noexcept {
    using namespace mission_timer_v2;
    if (!ready(base)) return;
    AcquireSRWLockExclusive(&registry_lock);
    const auto generation = request_generation.load(std::memory_order_relaxed);
    const bool next = enabled != 0;
    if (((generation & 1) != 0) != next) {
        registry.set_enabled(next);
        request_generation.store(generation + 1, std::memory_order_release);
    }
    ReleaseSRWLockExclusive(&registry_lock);
}

extern "C" int mandy_v2_mission_timer_sample(std::uintptr_t base) noexcept {
    using namespace mission_timer_v2;
    if (!ready(base)) return -1;
    AcquireSRWLockShared(&registry_lock);
    const auto active = registry.count(GetTickCount64());
    ReleaseSRWLockShared(&registry_lock);
    return active;
}

extern "C" __declspec(noinline) void mandy_v2_mission_timer_hook(NativeCall* call) noexcept {
    using namespace mission_timer_v2;
    const auto caller = reinterpret_cast<std::uintptr_t>(_ReturnAddress());
    const auto original = original_frame_time.load(std::memory_order_acquire);
    if (!original) return;
    reinterpret_cast<Native>(original)(call);
    const auto base = hook_base.load(std::memory_order_relaxed);
    const auto generation = request_generation.load(std::memory_order_acquire);
    if ((generation & 1) == 0 || !ready(base) || caller != base + native_return_rva ||
        !call || call->count != 0 || !call->result || !call->args || !enough_stack()) return;
    Instance observation{};
    bool running = false;
    if (!probe(base, call, observation, running)) return;
    AcquireSRWLockExclusive(&registry_lock);
    if (request_generation.load(std::memory_order_relaxed) == generation) {
        const auto now = GetTickCount64();
        if (registry.apply(observation, running, now) && !clear_delta(call)) registry.apply(observation, false, now);
    }
    ReleaseSRWLockExclusive(&registry_lock);
}

extern "C" int mandy_v2_mission_timer_test() noexcept {
    using namespace mission_timer_v2;
    if (mandy_v2_mission_timer_prepare_hook(0, 0) || mandy_v2_mission_timer_enable_hook(0) ||
        mandy_v2_mission_timer_sample(0) != -1) return __LINE__;
    if (identify_site(shared_program, borescope_pc, 0, 1) != Site::borescope ||
        identify_site(shared_program, drill_pc, 0, 1) != Site::drill ||
        identify_site(shared_program, borescope_pc + 1, 0, 1) != Site::none ||
        identify_site(0x9E9018E1, 0x029CDF, 0, 1) != Site::none) return __LINE__;
    const auto store = [](auto& buffer, std::size_t offset, const auto& value) {
        std::memcpy(buffer.data() + offset, &value, sizeof(value));
    };
    std::array<std::uint8_t, 0x150> program_data{};
    std::array<std::uint8_t, 0x150> imported_data{};
    std::array<std::uint8_t, 0x88> own_type_data{};
    std::array<std::uint8_t, 0x88> imported_type_data{};
    std::array<std::uint8_t, 0x30> imports{};
    const auto program = reinterpret_cast<std::uintptr_t>(program_data.data());
    const auto imported = reinterpret_cast<std::uintptr_t>(imported_data.data());
    const auto own_type = reinterpret_cast<std::uintptr_t>(own_type_data.data());
    const auto imported_type = reinterpret_cast<std::uintptr_t>(imported_type_data.data());
    const auto import_table = reinterpret_cast<std::uintptr_t>(imports.data());
    store(program_data, 0x28, std::uint32_t{1});
    store(program_data, 0x30, own_type);
    store(program_data, 0x140, std::uint32_t{2});
    store(program_data, 0x148, import_table);
    store(own_type_data, 0x50, program);
    store(imports, 0x18, imported);
    store(imports, 0x28, std::uint32_t{1});
    store(imports, 0x2C, std::uint32_t{2});
    store(imported_data, 0x28, std::uint32_t{1});
    store(imported_data, 0x30, imported_type);
    store(imported_type_data, 0x50, imported);
    const auto scope_object = reinterpret_cast<std::uintptr_t>(&own_type);
    const auto imported_object = reinterpret_cast<std::uintptr_t>(&imported_type);
    if (!is_type(program, scope_object, 0) || !is_type(program, imported_object, 1) ||
        is_type(program, scope_object, 1) || is_type(program, imported_object, 2) ||
        is_type(imported, scope_object, 0)) return __LINE__;


    std::uint64_t result_cell = 0x3C888889;
    std::uint64_t guard_cell = 0xBADC0FFEE0DDF00D;
    NativeCall output{&guard_cell, &result_cell, 0};
    if (!clear_delta(&output) || result_cell != 0 || guard_cell != 0xBADC0FFEE0DDF00D) return __LINE__;
    result_cell = 0x7F800000;
    if (clear_delta(&output) || result_cell != 0x7F800000) return __LINE__;
    result_cell = 0x13F800000ull;
    if (clear_delta(&output) || result_cell != 0x13F800000ull) return __LINE__;

    const Instance scope{Site::borescope, 1, 2, 3, 4, 5, 0};
    const Instance drill{Site::drill, 6, 7, 8, 9, 0, 1};
    Registry sample{};
    sample.set_enabled(true);
    if (!sample.apply(scope, true, 1) || !sample.apply(drill, true, 2) || sample.count(2) != 2 ||
        sample.apply(scope, false, 3) || sample.count(3) != 1 || sample.count(2 + activity_ms) != 0) return __LINE__;
    sample.set_enabled(false);
    if (sample.apply(drill, true, 3) || sample.count(3) != 0) return __LINE__;
    return 0;
}
#endif
