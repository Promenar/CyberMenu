#pragma once

extern "C" void mandy_v25_checkpoint_hook(NativeCall* call) noexcept;
extern "C" void mandy_v26_checkpoint_stage_hook(NativeCall* call) noexcept;

namespace checkpoint_v25 {
enum class Observation { missing, inactive, blocked, eligible, unknown };
enum Result : int { retry = 0, no_screen = 1, unavailable = 2, ready = 3, consumed = 4, exited = 5,
    unsupported = 8, unconfirmed = 9 };
enum class Phase : unsigned { idle, waiting, delivering, delivered, reported, cancelled };

constexpr std::uint32_t source_name = 0x05F03EAB;
constexpr std::uint32_t screen_type = 0x40BEE931;
constexpr std::uint32_t option_list_type = 0x4B819CCB;
constexpr std::uint32_t option_type = 0x5C45E0DB;
constexpr std::uint32_t skip_action = 0xE3F63A64;
constexpr std::uintptr_t names_rva = 0x09E24948;
constexpr std::uintptr_t source_vtable_rva = 0x061AB800;
constexpr std::uintptr_t source_access_vtable_rva = 0x061AB880;
constexpr std::uintptr_t pressed_rva = 0x044FF740;
constexpr std::uintptr_t native_return_rva = 0x03DE7511;
constexpr std::uint8_t pressed_prefix[]{0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x83, 0x79, 0x10, 0, 0x48, 0x89, 0xCE};
constexpr GameEntry resolve_gc{0x01540FD0, 0x5EB52BE68F05D599ull};
constexpr GameEntry resolve_option{0x009E4C30, 0xC138F6347615A5A2ull};

struct Identity {
    std::uint32_t root{}, screen{}, option{}, owner{};
};

constexpr bool same_screen(Identity left, Identity right) {
    return left.root && left.root == right.root && left.screen == right.screen;
}

constexpr bool same(Identity left, Identity right) {
    return same_screen(left, right) && left.option && left.option == right.option && left.owner == right.owner;
}

constexpr bool target_poll(std::uint32_t program, std::uintptr_t relative, int arguments, int results) {
    return program == 0x08D17348 && relative == 0x799A06 && arguments == 1 && results == 1;
}

struct Snapshot {
    Observation observation{Observation::unknown};
    Identity id{};
    std::uint32_t selected{};
};

struct Request {
    Identity id{};
    ULONGLONG deadline{};
    std::uint64_t revision{};
};

// 屏幕对象和脚本资源地址只在持锁采样中使用，队列仅保存原生句柄和屏幕序号。
std::atomic<std::uintptr_t> hook_base{0};
std::atomic<std::uintptr_t> original_pressed{0};
std::atomic<std::uint32_t> hook_tls_offset{0};
std::atomic<bool> hook_enabled{false};
std::atomic<bool> checkpoint_lock_fault{false};
std::atomic<Phase> pending_phase{Phase::idle};
std::atomic<std::uint64_t> cancel_revision{0};
std::atomic<ULONGLONG> observe_until{0};
Request pending{}, latest_poll{};

struct Screen {
    unsigned mode{}, phase{}, visible{}, interactive{}, closing{}, dismissed{};
    std::uintptr_t selected{};
};

constexpr bool active(const Screen& state) {
    return (state.mode == 2 || state.mode == 3 || state.mode == 8) && state.phase == 2 &&
        state.visible == 1 && state.interactive == 1 && !state.closing && !state.dismissed && !state.selected;
}

constexpr Result status(Observation observation, bool bridge) {
    switch (observation) {
        case Observation::missing:
        case Observation::inactive: return no_screen;
        case Observation::blocked: return unavailable;
        case Observation::eligible: return bridge ? ready : unconfirmed;
        case Observation::unknown: return unconfirmed;
    }
    return unconfirmed;
}

struct NameEntry {
    std::uint32_t name, unused;
    std::uintptr_t source, reference;
};

struct NameGroup {
    std::uint8_t control[16];
    NameEntry slots[16];
};

struct Names {
    std::uint32_t groups, size;
    std::uintptr_t data;
};

static_assert(sizeof(NameEntry) == 0x18 && sizeof(NameGroup) == 0x190 && offsetof(NameGroup, slots) == 0x10);
static_assert(offsetof(Names, data) == 8);

bool supports(std::uintptr_t base, std::uint32_t& displacement) {
    return base && checked_build(base) && ammo_tls_offset(base, vm_lock_enter.digest, displacement) &&
        supported(base, {vm_lock_leave, script_id, network_script, resolve_gc, resolve_option}) &&
        matches(base, 0x01A1B1D8, 32, 0xC70EEB145A859D2Aull) &&
        matches(base, 0x01A1B2AE, 32, 0x569FAD18A8F626B3ull) &&
        matches(base, 0x0230DAA0, 32, 0x8D3D338AC136DF00ull) &&
        matches(base, 0x008BC570, 32, 0xBCD6C6562ECFED97ull) &&
        matches(base, 0x03DFDCE0, 32, 0xCA5C1BA09FB15173ull);
}

bool hook_contract(std::uintptr_t base) {
    return matches(base, pressed_rva, 32, 0x9ECDB72A88803672ull) &&
        matches(base, 0x03DE2048, 12, 0x5528B4DD2A1746DDull) &&
        matches(base, 0x03DE74B5, 13, 0x25625C3A7CFC6715ull) &&
        matches(base, 0x03DE74FB, 24, 0x95CFBC0FD32FBA3Bull) &&
        matches(base, 0x04517E20, 32, 0x3D4597D3DA714F97ull);
}

template <typename T>
bool field(std::uintptr_t object, std::uintptr_t offset, T& value) {
    return object && object <= UINTPTR_MAX - offset - sizeof(T) && read_game_value(object + offset, value);
}

bool object_is(std::uintptr_t object, std::uint32_t expected) {
    std::uintptr_t descriptor = 0;
    std::uint32_t hash = 0;
    return field(object, 0, descriptor) && field(descriptor, 0x18, hash) && hash == expected;
}

template <typename ReadGroup>
bool find_source(Names names, const ReadGroup& read, NameEntry& result) {
    if (!names.groups) return !names.size;
    if (names.groups > 4096 || names.size > names.groups * 16 || !names.data) return false;
    for (std::uint32_t index = 0; index < names.groups; ++index) {
        NameGroup group{};
        if (!read(names.data, std::uintptr_t(index) * sizeof(group), group)) return false;
        for (unsigned slot = 0; slot < 16; ++slot) {
            const auto& current = group.slots[slot];
            if ((group.control[slot] & 0x80) || current.name != source_name) continue;
            if (!current.source || !current.reference || result.source) return false;
            result = current;
        }
    }
    return true;
}

bool screen_fields(std::uintptr_t object, Screen& screen) {
    std::uint8_t visible = 0, interactive = 0, closing = 0, dismissed = 0;
    if (!field(object, 0xC0, screen.mode) || !field(object, 0xC4, screen.phase) ||
        !field(object, 0xCC, visible) || !field(object, 0x0C, interactive) ||
        !field(object, 0x85, closing) || !field(object, 0x79, dismissed) ||
        !field(object, 0x18, screen.selected)) return false;
    screen.visible = visible;
    screen.interactive = interactive;
    screen.closing = closing;
    screen.dismissed = dismissed;
    return visible <= 1 && interactive <= 1 && closing <= 1 && dismissed <= 1 && screen.phase <= 4;
}

Observation options(std::uintptr_t base, std::uintptr_t screen, Identity& id) {
    std::uintptr_t list = 0, storage = 0, element_type = 0;
    std::uint32_t count = 0, length = 0, stride = 0, version = 0, type = 0;
    if (!field(screen, 0x10, list)) return Observation::unknown;
    if (!list) return Observation::blocked;
    if (!object_is(list, option_list_type) || !field(list, 0x08, storage) || !field(list, 0x10, count) ||
        !field(list, 0x14, version) || count > 32) return Observation::unknown;
    if (!count) return Observation::blocked;
    if (!field(storage, 0x08, length) || !field(storage, 0x10, stride) || !field(storage, 0x20, element_type) ||
        !field(element_type, 0x18, type) || length < count || stride != sizeof(std::uintptr_t) || type != option_type)
        return Observation::unknown;

    Observation result = Observation::blocked;
    bool found_skip = false;
    for (std::uint32_t index = 0; index < count; ++index) {
        std::uintptr_t option = 0;
        std::uint32_t action = 0, handle = 0, screen_key = 0;
        std::uint8_t disabled = 0;
        if (!field(storage, 0x28 + std::uintptr_t(index) * stride, option) || !object_is(option, option_type) ||
            !field(option, 0x08, action)) return Observation::unknown;
        if (action != skip_action) continue;
        if (found_skip || !field(option, 0x19, disabled) || disabled > 1 || !field(option, 0x20, handle) ||
            !field(option, 0x1C, screen_key) || screen_key != id.screen)
            return Observation::unknown;
        found_skip = true;
        if (disabled) continue;
        if (!handle) return Observation::unknown;

        std::uintptr_t pool = 0;
        std::uint32_t slots = 0;
        if (!field(base, 0x098F84A0, pool) || !field(pool, 0x0C, slots) || !slots ||
            (handle >> 8) >= slots) return Observation::unknown;
        const auto native = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, resolve_option.rva)(handle);
        std::uint32_t native_action = 0, native_handle = 0;
        std::uint8_t native_flags = 0;
        if (!field(native, 0x24, native_action) || native_action != action ||
            !field(native, 0x248, native_handle) || native_handle != handle || !field(native, 0x8C, native_flags))
            return Observation::unknown;
        if (!(native_flags & 2)) {
            if (!field(native, 0x24C, id.owner)) return Observation::unknown;
            id.option = handle;
            result = Observation::eligible;
        }
    }
    std::uintptr_t current_list = 0, current_storage = 0;
    std::uint32_t current_count = 0, current_version = 0;
    if (!field(screen, 0x10, current_list) || current_list != list ||
        !field(list, 0x08, current_storage) || current_storage != storage ||
        !field(list, 0x10, current_count) || current_count != count ||
        !field(list, 0x14, current_version) || current_version != version) return Observation::unknown;
    return result;
}

Snapshot observe(std::uintptr_t base, std::uintptr_t frame_screen = 0) {
    Names names{};
    NameEntry entry{};
    if (!field(base, names_rva, names) || !find_source(names, field<NameGroup>, entry)) return {};
    if (!entry.source) return {Observation::missing};
    std::uintptr_t vtable = 0, access_vtable = 0;
    std::uint32_t handle = 0, type = 0;
    if (!field(entry.source, 0, vtable) || vtable != base + source_vtable_rva ||
        !field(entry.source, 0x18, access_vtable) || access_vtable != base + source_access_vtable_rva ||
        !field(entry.source, 0x4C0, handle) || !(handle & 0x80000000u) ||
        !field(entry.source, 0x4C8, type) || type != screen_type) return {};

    const auto resolve = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, resolve_gc.rva);
    const auto current = resolve(handle);
    Screen screen{};
    Snapshot result{};
    result.id.root = handle;
    if ((frame_screen && frame_screen != current) || !object_is(current, screen_type) ||
        !screen_fields(current, screen) || !field(current, 0xC8, result.id.screen)) return {};
    if (!active(screen)) {
        if (screen.selected && (!object_is(screen.selected, option_type) ||
            !field(screen.selected, 0x20, result.selected))) return {};
        result.observation = Observation::inactive;
        return result;
    }
    std::uintptr_t callback = 0;
    if (!field(current, 0xD0, callback) || !callback) return {};
    result.observation = options(base, current, result.id);
    Screen confirmed{};
    std::uint32_t confirmed_key = 0;
    if (resolve(handle) != current || !screen_fields(current, confirmed) || !active(confirmed) ||
        confirmed.mode != screen.mode || !field(current, 0xC8, confirmed_key) || confirmed_key != result.id.screen)
        return {};
    return result;
}

bool installed(std::uintptr_t base) {
    return hook_base.load(std::memory_order_acquire) == base && hook_enabled.load(std::memory_order_acquire);
}

void cancel_request(Phase next = Phase::idle) {
    Phase waiting = Phase::waiting;
    pending_phase.compare_exchange_strong(waiting, next, std::memory_order_acq_rel);
}

bool input_available() {
    const auto window = GetForegroundWindow();
    DWORD process = 0;
    GetWindowThreadProcessId(window, &process);
    return window && process == GetCurrentProcessId() && !GetPropA(window, "Darner.SettingsInput") &&
        window == GetForegroundWindow();
}

constexpr bool stack_ready(std::uintptr_t low, std::uintptr_t high, std::uintptr_t stack) {
    return low && low <= stack && stack < high && stack - low >= 32768;
}

bool enough_stack() {
    ULONG_PTR low = 0, high = 0;
    GetCurrentThreadStackLimits(&low, &high);
    return stack_ready(low, high, reinterpret_cast<std::uintptr_t>(&low));
}

constexpr bool request_matches(const Request& request, Identity identity, ULONGLONG now, std::uint64_t revision) {
    return now < request.deadline && request.revision == revision && same(request.id, identity);
}

bool claim(std::atomic<Phase>& phase) {
    Phase waiting = Phase::waiting;
    return phase.compare_exchange_strong(waiting, Phase::delivering, std::memory_order_acq_rel);
}

bool exact_opcode(std::uintptr_t base, std::uintptr_t pc,
                  std::uintptr_t native_rva = pressed_rva, std::uint8_t arguments = 1) {
    constexpr std::uint8_t key[]{0x85, 0x94, 0xA7, 0xB6, 0xC1, 0xD0};
    std::uint8_t bytes[8]{};
    std::uintptr_t native_base = 0;
    if (!field(pc, 0, bytes) || bytes[0] != 0x1F || bytes[1] != 0xCD ||
        !field(base, 0x098C1810, native_base)) return false;
    for (unsigned i = 0; i < sizeof(key); ++i) bytes[i + 2] = std::uint8_t((bytes[i + 2] ^ key[i]) * 0x6D);
    std::uint32_t operand = 0;
    std::memcpy(&operand, bytes + 2, sizeof(operand));
    return bytes[6] == arguments && bytes[7] == 1 && native_base <= UINTPTR_MAX - operand &&
        native_base + operand == base + native_rva;
}

bool current_vm(std::uint32_t offset, std::uintptr_t& vm) {
    std::uintptr_t tls = 0, instance = 0;
    std::uint32_t id = 0;
    return field(__readgsqword(0x58), offset, tls) && field(tls, 0x1478, vm) && field(vm, 0x08, instance) &&
        field(instance, 0x348, id) && id && id != UINT32_MAX;
}

bool current_poll(std::uintptr_t base, NativeCall* call, std::uintptr_t& screen, std::uint32_t& handle) {
    const auto raw_call = reinterpret_cast<std::uintptr_t>(call);
    int results = 0;
    std::uintptr_t vm = 0, frame = 0, pc = 0, program = 0, args = 0, code = 0, top = 0;
    std::uint32_t name = 0, length = 0;
    const auto offset = hook_tls_offset.load(std::memory_order_relaxed);
    return current_vm(offset, vm) && field(vm, 0x48, frame) &&
        field(frame, 0, pc) && field(frame, 0x08, program) && field(frame, 0x10, args) &&
        field(program, 0x10, name) && field(program, 0xE8, code) && field(program, 0xF8, length) && code &&
        pc >= code && pc - code < length && length - (pc - code) >= 8 && field(raw_call, 0x14, results) &&
        target_poll(name, pc - code, call->count, results) && exact_opcode(base, pc) &&
        field(vm, 0x90, top) && top == reinterpret_cast<std::uintptr_t>(call->result) && top >= sizeof(Cell) &&
        top - sizeof(Cell) == reinterpret_cast<std::uintptr_t>(call->args) &&
        field(args, 0, screen) && screen && field(reinterpret_cast<std::uintptr_t>(call->args), 0, handle);
}

void observe_poll(std::uintptr_t base, NativeCall* call, std::uintptr_t frame_screen, std::uint32_t handle) {
    if (!input_available()) {
        observe_until.store(0, std::memory_order_release);
        cancel_request(Phase::cancelled);
        return;
    }
    const auto sample = observe(base, frame_screen);
    if (sample.observation != Observation::eligible || sample.id.option != handle) return;
    const auto now = GetTickCount64();
    latest_poll = {sample.id, now + 500};
    if (pending_phase.load(std::memory_order_acquire) != Phase::waiting) return;
    if (!request_matches(pending, sample.id, now, cancel_revision.load(std::memory_order_acquire)) ||
        !input_available()) {
        cancel_request(Phase::cancelled);
        return;
    }

    const auto current_result = *call->result;
    if (current_result > 1) return;
    if (!claim(pending_phase)) return;
    if (pending.revision != cancel_revision.load(std::memory_order_acquire) ||
        GetTickCount64() >= pending.deadline || !input_available()) {
        pending_phase.store(Phase::cancelled, std::memory_order_release);
        return;
    }
    // 原版先读同一实例结果，接着在 799A23/799A38 选择该项并执行自己的脚本委托。
    __try {
        *call->result = 1;
        pending_phase.store(Phase::delivered, std::memory_order_release);
    } __finally {
        if (AbnormalTermination()) pending_phase.store(Phase::idle, std::memory_order_release);
    }
}

Result run_locked(std::uintptr_t base, bool request, std::uint64_t revision) {
    if (!input_available()) {
        observe_until.store(0, std::memory_order_release);
        cancel_request();
        return no_screen;
    }
    const auto sample = observe(base);
    const auto now = GetTickCount64();
    const auto phase = pending_phase.load(std::memory_order_acquire);
    if (phase == Phase::cancelled) {
        pending_phase.store(Phase::idle, std::memory_order_release);
        return unconfirmed;
    }
    if (phase == Phase::delivered || phase == Phase::reported) {
        const bool gone = sample.observation == Observation::missing ||
            (sample.observation != Observation::unknown && !same_screen(sample.id, pending.id));
        const bool read_back = same_screen(sample.id, pending.id) && sample.selected == pending.id.option;
        if (phase == Phase::delivered && read_back) {
            pending_phase.store(Phase::reported, std::memory_order_release);
            pending.deadline = now + 5000;
            return consumed;
        }
        if (phase == Phase::reported && (gone || (same_screen(sample.id, pending.id) &&
            sample.observation == Observation::inactive && !read_back))) {
            pending_phase.store(Phase::idle, std::memory_order_release);
            return exited;
        }
        if (!gone && now < pending.deadline) return retry;
        pending_phase.store(Phase::idle, std::memory_order_release);
        return unconfirmed;
    }
    if (phase == Phase::waiting) {
        if (sample.observation == Observation::eligible &&
            request_matches(pending, sample.id, now, cancel_revision.load(std::memory_order_acquire)))
            return retry;
        cancel_request();
        return status(sample.observation, false);
    }
    const bool available = installed(base) && sample.observation == Observation::eligible;
    observe_until.store(available ? now + 500 : 0, std::memory_order_release);
    const bool can_submit = available && now < latest_poll.deadline && same(sample.id, latest_poll.id);
    const auto result = status(sample.observation, can_submit);
    if (request && result == ready) {
        if (revision != cancel_revision.load(std::memory_order_acquire)) return unconfirmed;
        pending = {sample.id, now + 1500, revision};
        pending_phase.store(Phase::waiting, std::memory_order_release);
        return retry;
    }
    return result;
}

template <typename Run>
Result with_checkpoint_lock(std::uintptr_t base, std::uint32_t displacement, const Run& run) {
    // 原版界面轮询可发生在另一个脚本任务工作线程，使用当前线程的已验证 TLS 槽。
    const auto thread = ammo_thread_id_at(__readgsqword(0x58), displacement);
    if (thread == UINT32_MAX || thread != GetCurrentThreadId()) return retry;
    if (checkpoint_lock_fault.load(std::memory_order_acquire)) return unconfirmed;
    const auto lock = base + vm_lock_rva;
    const auto depth_before = ammo_lock_owner(lock) == thread ? ammo_lock_depth(lock) : 0;
    volatile bool entered = false;
    __try {
        checked_function<void (*)(std::uintptr_t)>(base, vm_lock_enter.rva)(lock);
        entered = true;
        return run();
    } __finally {
        const auto owner = ammo_lock_owner(lock);
        const auto depth = owner == thread ? ammo_lock_depth(lock) : 0;
        if (can_return_ammo_lock(thread, owner, depth_before, depth)) {
            checked_function<void (*)(std::uintptr_t)>(base, vm_lock_leave.rva)(lock);
        } else if (entered || depth != depth_before) {
            checkpoint_lock_fault.store(true, std::memory_order_release);
        }
    }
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

namespace checkpoint_v26 {
using namespace checkpoint_v25;

constexpr std::uint32_t mission_program = 0xFEDF9406;
constexpr std::uint32_t mission_code_length = 0x388A9;
constexpr std::uint32_t first_stage = 0x3C9D1A4E, second_stage = 0xA80D4197;
constexpr std::uint32_t put_away = 0xE9F54A2B;
constexpr std::uint32_t open_source_stage = 0x4A5369DF, open_next_stage = 0xBF2C52E6;
constexpr std::uint32_t open_action = 0x86466347;
constexpr std::uintptr_t open_source_pc = 0x02B1F5, open_prompt_pc = 0x02B63C, open_next_pc = 0x02BD00;
constexpr std::uintptr_t put_away_pc = 0x23144, first_stage_pc = 0x248E9, second_stage_pc = 0x25B6C;
constexpr GameEntry stage_native{0x04465C70, 0x3E8C83D1671B6005ull};
constexpr GameEntry stage_reader{0x013D74B0, 0x3846B0AC9FEB8702ull};
constexpr GameEntry stage_state{0x02A1C3D0, 0xC18BC9DCBB4F1BAEull};
constexpr std::uintptr_t prompt_exists_rva = 0x04503000;
constexpr ULONGLONG observation_ms = 600, request_ms = 1100, transition_ms = 30000;

enum class Site { other, put_away, first_stage, second_stage, open_source, open_prompt, open_successor };

enum ProbeEvent : std::uint32_t {
    probe_source = 1, probe_prompt = 2, probe_pressed = 4, probe_successor = 8,
};

constexpr Site identify_site(std::uint32_t program, std::uint32_t length, std::uintptr_t offset,
                             std::uintptr_t native, int arguments, int results, bool probing = false) {
    if (program != mission_program || length != mission_code_length || results != 1) return Site::other;
    if (native == pressed_rva && arguments == 1) {
        if (offset == put_away_pc) return Site::put_away;
        if (probing && offset == open_prompt_pc) return Site::open_prompt;
    }
    if (native == stage_native.rva && arguments == 2) {
        if (offset == first_stage_pc) return Site::first_stage;
        if (offset == second_stage_pc) return Site::second_stage;
        if (probing && offset == open_source_pc) return Site::open_source;
        if (probing && offset == open_next_pc) return Site::open_successor;
    }
    return Site::other;
}

struct Mission {
    std::uintptr_t vm{}, task{}, stage_controller{};
    std::uint32_t thread{};
};

constexpr bool same_mission(Mission left, Mission right) {
    return left.thread && left.thread == right.thread && left.vm && left.vm == right.vm &&
        left.task && left.task == right.task && left.stage_controller && left.stage_controller == right.stage_controller;
}

struct Offer {
    Mission mission{};
    std::uint32_t handle{}, owner{};
    ULONGLONG until{};
    std::uint64_t ticket{};
};

constexpr bool same_offer(const Offer& left, const Offer& right) {
    return same_mission(left.mission, right.mission) && left.handle && left.handle == right.handle && left.owner == right.owner;
}

struct Submission {
    Offer offer{};
    ULONGLONG until{};
    std::uint64_t revision{};
};

// 这些地址只用于比较持锁回调的身份。每次读取对象前重新从当前 VM 栈取得该对象。
struct DirectState {
    Mission observed{}, last_submitted{};
    ULONGLONG active_until{};
    Offer offer{};
    Submission pending{};
    std::uint64_t next_ticket{};
    bool advanced{};
};

DirectState direct{};
std::atomic<std::uintptr_t> stage_base{0}, original_stage{0};
std::atomic<std::uint32_t> stage_tls_offset{0};
std::atomic<bool> stage_enabled{false};
std::atomic<ULONGLONG> watch_until{0}, transition_until{0};
std::atomic<Phase> direct_phase{Phase::idle};

struct PassiveProbe {
    Mission source{}, prompt{}, pressed{};
    ULONGLONG until{};
};

PassiveProbe passive_probe{};
std::atomic<std::uint32_t> probe_events{0};
std::atomic<ULONGLONG> probe_until{0};

bool probe_watching() {
    const auto until = probe_until.load(std::memory_order_acquire);
    return until && GetTickCount64() < until;
}

bool stage_installed(std::uintptr_t base) {
    return base && stage_base.load(std::memory_order_acquire) == base && stage_enabled.load(std::memory_order_acquire);
}

void cancel() {
    watch_until.store(0, std::memory_order_release);
    Phase waiting = Phase::waiting;
    direct_phase.compare_exchange_strong(waiting, Phase::cancelled, std::memory_order_acq_rel);
}

bool watching() {
    const auto phase = direct_phase.load(std::memory_order_acquire);
    const auto now = GetTickCount64();
    return now < watch_until.load(std::memory_order_acquire) ||
        ((phase == Phase::delivered || phase == Phase::reported) &&
            now < transition_until.load(std::memory_order_acquire));
}

bool watching_input() {
    return GetTickCount64() < watch_until.load(std::memory_order_acquire);
}

struct DirectCall {
    Mission mission{};
    Site site{Site::other};
    std::uint32_t value{};
    std::uintptr_t args{};
    std::uint32_t task_phase{};
};

bool direct_call(std::uintptr_t base, NativeCall* call, std::uintptr_t native, int slots, DirectCall& sample,
                 bool probing = false) {
    std::uintptr_t instance = 0, frame = 0, pc = 0, program = 0, code = 0, top = 0;
    std::uint32_t name = 0, length = 0;
    int results = 0;
    const auto offset = stage_tls_offset.load(std::memory_order_relaxed);
    if (!current_vm(offset, sample.mission.vm) || !field(sample.mission.vm, 0x48, frame) ||
        !field(frame, 0x08, program) || !field(program, 0x10, name) || name != mission_program ||
        !field(program, 0xF8, length) || !field(program, 0xE8, code) || !code ||
        !field(frame, 0, pc) || pc < code || pc - code >= length || length - (pc - code) < 8 ||
        !field(reinterpret_cast<std::uintptr_t>(call), 0x14, results)) return false;
    sample.site = identify_site(name, length, pc - code, native, call->count, results, probing);
    if (sample.site == Site::other || !exact_opcode(base, pc, native, std::uint8_t(slots)) ||
        !field(sample.mission.vm, 0x90, top) || top != reinterpret_cast<std::uintptr_t>(call->result) ||
        top < sizeof(Cell) * slots || top - sizeof(Cell) * slots != reinterpret_cast<std::uintptr_t>(call->args))
        return false;
    if (sample.site == Site::put_away && !exact_opcode(base, pc - (put_away_pc - 0x23131), prompt_exists_rva))
        return false;
    if (sample.site == Site::open_prompt && !exact_opcode(base, pc - (open_prompt_pc - 0x02B629), prompt_exists_rva))
        return false;
    return field(sample.mission.vm, 0x08, instance) && field(instance, 0x348, sample.mission.thread) &&
        sample.mission.thread && sample.mission.thread != UINT32_MAX && field(frame, 0x10, sample.args) &&
        field(reinterpret_cast<std::uintptr_t>(call->args), 0, sample.value);
}

bool bind_task(DirectCall& sample) {
    std::uintptr_t receiver = 0;
    return field(sample.args, 0, receiver) && field(receiver, 8, sample.mission.task) &&
        field(sample.mission.task, 0x1D8, sample.mission.stage_controller) && sample.mission.stage_controller &&
        field(sample.mission.task, 0x78, sample.task_phase);
}

bool prompt_offer(std::uintptr_t base, const DirectCall& sample, Offer& offer,
                  std::uintptr_t slot = 0, std::uint32_t expected_action = put_away) {
    std::uintptr_t array = 0, pool = 0;
    std::uint32_t count = 0, stride = 0, handle = 0, slots = 0;
    if (!sample.value || sample.task_phase != 1 ||
        !field(sample.mission.task, 0x468, array) || !field(array, 8, count) || count != 10 ||
        !field(array, 0x10, stride) || stride != sizeof(std::uint32_t) ||
        slot >= count || !field(array, 0x28 + slot * stride, handle) || handle != sample.value ||
        !field(base, 0x098F84A0, pool) || !field(pool, 0x0C, slots) || (handle >> 8) >= slots) return false;
    const auto resolve = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, resolve_option.rva);
    const auto native = resolve(handle);
    std::uint32_t action = 0, native_handle = 0, prompt_state = 0;
    std::uint8_t flags = 0;
    if (!field(native, 0x24, action) || action != expected_action ||
        !field(native, 0x248, native_handle) || native_handle != handle ||
        !field(native, 0x78, prompt_state) || prompt_state == 1 ||
        !field(native, 0x8C, flags) || (flags & 2) || !field(native, 0x24C, offer.owner)) return false;
    offer.mission = sample.mission;
    offer.handle = handle;
    return true;
}

constexpr std::uint32_t record_open_probe(PassiveProbe& state, const DirectCall& sample, Cell result,
                                          bool prompt_live, ULONGLONG now) {
    if (sample.site == Site::open_source) {
        if (sample.task_phase || sample.value != open_source_stage || result != 1) return 0;
        if (same_mission(state.pressed, sample.mission)) state.pressed = {};
        if (same_mission(state.source, sample.mission)) return 0;
        state.source = sample.mission;
        return probe_source;
    }
    if (sample.site == Site::open_prompt) {
        if (!prompt_live || sample.task_phase != 1 || result > 1) return 0;
        std::uint32_t events = 0;
        if (!same_mission(state.prompt, sample.mission)) {
            state.prompt = sample.mission;
            events = probe_prompt;
        }
        if (result == 1 && (!same_mission(state.pressed, sample.mission) || now >= state.until)) {
            state.pressed = sample.mission;
            state.until = now + transition_ms;
            events |= probe_pressed;
        }
        return events;
    }
    if (sample.site == Site::open_successor && sample.value == open_next_stage && result == 1 &&
        now < state.until && same_mission(state.pressed, sample.mission)) {
        state.pressed = {};
        return probe_successor;
    }
    return 0;
}

void observe_open_probe(std::uintptr_t base, const DirectCall& sample, Cell original_result) {
    if (!probe_watching()) return;
    std::uintptr_t fail_screen = 0;
    std::uint8_t failure_pending = 0;
    // 共享任务控制器持有失败画面和延迟失败描述。匹配后继时两者都必须为空。
    if (!field(sample.mission.task, 0x128, fail_screen) || fail_screen ||
        !field(sample.mission.task, 0x148 + 0x40, failure_pending) || failure_pending) {
        if (same_mission(passive_probe.pressed, sample.mission)) passive_probe.pressed = {};
        return;
    }
    Offer offer{};
    const bool live = sample.site == Site::open_prompt && input_available() && gameplay_unpaused(base) &&
        prompt_offer(base, sample, offer, 1, open_action);
    const auto events = record_open_probe(passive_probe, sample, original_result, live, GetTickCount64());
    if (events) probe_events.fetch_or(events, std::memory_order_release);
}

constexpr bool can_submit(const Submission& request, const Offer& live, ULONGLONG now,
                          std::uint64_t revision, Cell original_result) {
    return original_result == 0 && now < request.until && request.revision == revision &&
        live.ticket && request.offer.ticket == live.ticket && same_offer(request.offer, live);
}

void observe_offer(DirectState& state, Offer& live, ULONGLONG now) {
    if (now < state.offer.until && same_offer(state.offer, live)) {
        live.ticket = state.offer.ticket;
    } else {
        if (++state.next_ticket == 0) ++state.next_ticket;
        live.ticket = state.next_ticket;
    }
    live.until = now + observation_ms;
    state.offer = live;
}

constexpr bool request_live(std::uint64_t ticket, const Offer& live, ULONGLONG now, ULONGLONG deadline) {
    return ticket && ticket == live.ticket && deadline > now && deadline - now <= request_ms;
}

constexpr bool verified_next(const Submission& request, const DirectCall& sample, Cell result, ULONGLONG now) {
    return now < request.until && sample.site == Site::second_stage && sample.value == second_stage &&
        result == 1 && sample.task_phase >= 1 && sample.task_phase <= 6 &&
        same_mission(request.offer.mission, sample.mission);
}

void record_stage(DirectState& state, Phase phase, const DirectCall& sample, Cell result, ULONGLONG now) {
    if (sample.site == Site::first_stage && sample.value == first_stage) {
        if (result == 1) {
            state.observed = sample.mission;
            state.active_until = now + observation_ms;
        } else if (same_mission(state.observed, sample.mission)) {
            state.active_until = 0;
            state.offer = {};
        }
        return;
    }
    if (sample.site != Site::second_stage || sample.value != second_stage) return;
    state.observed = sample.mission;
    state.active_until = now + observation_ms;
    state.offer = {};
    // 下一段先清空子阶段，由 25BC8 执行初始化，13700 才将子阶段推进到 1。
    if ((phase == Phase::delivered || phase == Phase::reported) && verified_next(state.pending, sample, result, now))
        state.advanced = true;
}

void consume_direct(std::uintptr_t base, NativeCall* call, DirectCall& sample) {
    if (!bind_task(sample)) return;
    const auto now = GetTickCount64();
    Offer live{};
    if (!same_mission(sample.mission, direct.observed)) return;
    if (!input_available() || now >= direct.active_until || *call->result != 0 || !prompt_offer(base, sample, live)) {
        direct.offer = {};
        if (same_mission(direct.pending.offer.mission, sample.mission)) {
            Phase waiting = Phase::waiting;
            direct_phase.compare_exchange_strong(waiting, Phase::cancelled, std::memory_order_acq_rel);
        }
        return;
    }
    observe_offer(direct, live, now);
    if (direct_phase.load(std::memory_order_acquire) != Phase::waiting ||
        !can_submit(direct.pending, live, now, cancel_revision.load(std::memory_order_acquire), *call->result) ||
        same_mission(direct.last_submitted, live.mission) || !claim(direct_phase)) return;
    if (!input_available() || !gameplay_unpaused(base) ||
        direct.pending.revision != cancel_revision.load(std::memory_order_acquire) ||
        GetTickCount64() >= direct.pending.until) {
        direct_phase.store(Phase::cancelled, std::memory_order_release);
        return;
    }
    // 把本次原生轮询完成为已选择。原任务随后负责收起物件、对白、清理和下一段初始化。
    __try {
        *call->result = 1;
        direct.last_submitted = live.mission;
        direct.pending.until = now + transition_ms;
        transition_until.store(direct.pending.until, std::memory_order_release);
        direct_phase.store(Phase::delivered, std::memory_order_release);
    } __finally {
        if (AbnormalTermination()) direct_phase.store(Phase::cancelled, std::memory_order_release);
    }
}

Result step_locked(std::uint64_t ticket, ULONGLONG deadline, std::uint64_t revision, std::uint64_t& ready_ticket) {
    if (!input_available()) {
        cancel();
        direct.offer = {};
        return no_screen;
    }
    const auto now = GetTickCount64();
    watch_until.store(now + observation_ms, std::memory_order_release);
    const auto phase = direct_phase.load(std::memory_order_acquire);
    if (phase == Phase::cancelled) {
        direct.offer = {};
        direct_phase.store(Phase::idle, std::memory_order_release);
        return unconfirmed;
    }
    if (phase == Phase::delivered) {
        direct_phase.store(Phase::reported, std::memory_order_release);
        return consumed;
    }
    if (phase == Phase::reported) {
        if (!direct.advanced && now < direct.pending.until) return retry;
        direct_phase.store(Phase::idle, std::memory_order_release);
        transition_until.store(0, std::memory_order_release);
        return direct.advanced ? exited : unconfirmed;
    }
    if (phase == Phase::waiting) {
        if (now < direct.pending.until) return retry;
        direct_phase.store(Phase::idle, std::memory_order_release);
        return unconfirmed;
    }
    if (now >= direct.active_until) return no_screen;
    if (now >= direct.offer.until || !same_mission(direct.observed, direct.offer.mission) ||
        same_mission(direct.last_submitted, direct.offer.mission)) return unavailable;
    if (!ticket) {
        ready_ticket = direct.offer.ticket;
        return checkpoint_v25::ready;
    }
    if (!request_live(ticket, direct.offer, now, deadline) ||
        revision != cancel_revision.load(std::memory_order_acquire)) return unconfirmed;
    direct.pending = {direct.offer, deadline, revision};
    direct.advanced = false;
    direct_phase.store(Phase::waiting, std::memory_order_release);
    return retry;
}
}

extern "C" int mandy_v25_checkpoint_prepare_hook(std::uintptr_t base, std::uintptr_t original) noexcept {
    using namespace checkpoint_v25;
    std::uint32_t displacement = 0;
    std::uint8_t moved[sizeof(pressed_prefix) + 14]{};
    constexpr std::uint8_t jump[]{0xFF, 0x25, 0, 0, 0, 0};
    std::uintptr_t continuation = 0;
    if (!supports(base, displacement) || !hook_contract(base) || !field(original, 0, moved) ||
        std::memcmp(moved, pressed_prefix, sizeof(pressed_prefix)) ||
        std::memcmp(moved + sizeof(pressed_prefix), jump, sizeof(jump)) ||
        !field(original, sizeof(pressed_prefix) + sizeof(jump), continuation) ||
        continuation != base + pressed_rva + sizeof(pressed_prefix)) return 0;
    const auto previous = original_pressed.load(std::memory_order_acquire);
    if (previous) return previous == original && hook_base.load(std::memory_order_relaxed) == base;
    hook_base.store(base, std::memory_order_relaxed);
    hook_tls_offset.store(displacement, std::memory_order_relaxed);
    original_pressed.store(original, std::memory_order_release);
    return 1;
}

extern "C" int mandy_v25_checkpoint_enable_hook(std::uintptr_t base) noexcept {
    using namespace checkpoint_v25;
    std::uint8_t patched[sizeof(pressed_prefix)]{};
    std::uintptr_t detour = 0;
    if (!base || !original_pressed.load(std::memory_order_acquire) ||
        hook_base.load(std::memory_order_relaxed) != base || !field(base, pressed_rva, patched)) return 0;
    std::memcpy(&detour, patched + 2, sizeof(detour));
    if (patched[0] != 0x48 || patched[1] != 0xB8 || patched[10] != 0xFF || patched[11] != 0xE0 ||
        patched[12] != 0x90 || detour != reinterpret_cast<std::uintptr_t>(&mandy_v25_checkpoint_hook)) return 0;
    hook_enabled.store(true, std::memory_order_release);
    return 1;
}

extern "C" __declspec(noinline) void mandy_v25_checkpoint_hook(NativeCall* call) noexcept {
    using namespace checkpoint_v25;
    const auto caller = reinterpret_cast<std::uintptr_t>(_ReturnAddress());
    const auto original = original_pressed.load(std::memory_order_acquire);
    if (!original) return;
    reinterpret_cast<Native>(original)(call);
    const auto base = hook_base.load(std::memory_order_relaxed);
    if (!installed(base) || caller != base + native_return_rva || !call || call->count != 1 ||
        !call->args || !call->result) return;
    const bool stage_ready = checkpoint_v26::stage_installed(base);
    const bool direct_open = stage_ready && checkpoint_v26::watching_input();
    const bool probing = stage_ready && checkpoint_v26::probe_watching();
    const bool legacy_observing = pending_phase.load(std::memory_order_acquire) == Phase::waiting ||
        GetTickCount64() < observe_until.load(std::memory_order_acquire);
    if (!legacy_observing && !direct_open && !probing) return;
    if (!enough_stack()) return;
    protected_call([&]() -> Result {
        if (direct_open || probing) {
            checkpoint_v26::DirectCall sample{};
            if (checkpoint_v26::direct_call(base, call, pressed_rva, 1, sample, probing)) {
                if (sample.site == checkpoint_v26::Site::open_prompt) {
                    return with_checkpoint_lock(base, hook_tls_offset.load(std::memory_order_relaxed), [&] {
                        if (checkpoint_v26::bind_task(sample))
                            checkpoint_v26::observe_open_probe(base, sample, *call->result);
                        return retry;
                    });
                }
                if (direct_open) {
                    return with_checkpoint_lock(base, hook_tls_offset.load(std::memory_order_relaxed), [&] {
                        checkpoint_v26::consume_direct(base, call, sample);
                        return retry;
                    });
                }
            }
            if (direct_open) return retry;
        }
        if (!legacy_observing) return retry;
        std::uintptr_t screen = 0;
        std::uint32_t handle = 0;
        if (!current_poll(base, call, screen, handle)) return retry;
        return with_checkpoint_lock(base, hook_tls_offset.load(std::memory_order_relaxed), [&] {
            observe_poll(base, call, screen, handle);
            return retry;
        });
    });
}

extern "C" void mandy_v25_checkpoint_cancel(std::uintptr_t base) noexcept {
    using namespace checkpoint_v25;
    if (!base || hook_base.load(std::memory_order_acquire) != base) return;
    cancel_revision.fetch_add(1, std::memory_order_acq_rel);
    observe_until.store(0, std::memory_order_release);
    cancel_request();
    checkpoint_v26::cancel();
}

extern "C" int mandy_v26_checkpoint_prepare_stage_hook(std::uintptr_t base, std::uintptr_t original) noexcept {
    using namespace checkpoint_v25;
    using namespace checkpoint_v26;
    std::uint32_t displacement = 0;
    std::uint8_t moved[sizeof(pressed_prefix) + 14]{};
    constexpr std::uint8_t jump[]{0xFF, 0x25, 0, 0, 0, 0};
    std::uintptr_t continuation = 0;
    if (!supports(base, displacement) || !hook_contract(base) ||
        !supported(base, {stage_native, stage_reader, stage_state}) ||
        !matches(base, 0x03DE7411, 32, 0xC9D034E2BB2A5413ull) ||
        !matches(base, 0x03DE744D, 32, 0xEB014EF91AA483E1ull) ||
        !matches(base, 0x04515B50, 30, 0x49DEAF6448BAA59Dull) || !field(original, 0, moved) ||
        std::memcmp(moved, pressed_prefix, sizeof(pressed_prefix)) ||
        std::memcmp(moved + sizeof(pressed_prefix), jump, sizeof(jump)) ||
        !field(original, sizeof(pressed_prefix) + sizeof(jump), continuation) ||
        continuation != base + stage_native.rva + sizeof(pressed_prefix)) return 0;
    const auto previous = original_stage.load(std::memory_order_acquire);
    if (previous) return previous == original && stage_base.load(std::memory_order_relaxed) == base;
    stage_base.store(base, std::memory_order_relaxed);
    stage_tls_offset.store(displacement, std::memory_order_relaxed);
    original_stage.store(original, std::memory_order_release);
    return 1;
}

extern "C" int mandy_v26_checkpoint_enable_stage_hook(std::uintptr_t base) noexcept {
    using namespace checkpoint_v25;
    using namespace checkpoint_v26;
    std::uint8_t patched[sizeof(pressed_prefix)]{};
    std::uintptr_t detour = 0;
    if (!base || !original_stage.load(std::memory_order_acquire) ||
        stage_base.load(std::memory_order_relaxed) != base || !field(base, stage_native.rva, patched)) return 0;
    std::memcpy(&detour, patched + 2, sizeof(detour));
    if (patched[0] != 0x48 || patched[1] != 0xB8 || patched[10] != 0xFF || patched[11] != 0xE0 ||
        patched[12] != 0x90 || detour != reinterpret_cast<std::uintptr_t>(&mandy_v26_checkpoint_stage_hook)) return 0;
    stage_enabled.store(true, std::memory_order_release);
    return 1;
}

extern "C" __declspec(noinline) void mandy_v26_checkpoint_stage_hook(NativeCall* call) noexcept {
    using namespace checkpoint_v25;
    using namespace checkpoint_v26;
    const auto caller = reinterpret_cast<std::uintptr_t>(_ReturnAddress());
    const auto original = original_stage.load(std::memory_order_acquire);
    if (!original) return;
    reinterpret_cast<Native>(original)(call);
    const auto base = stage_base.load(std::memory_order_relaxed);
    if (!stage_installed(base) || !installed(base) || caller != base + native_return_rva ||
        !call || call->count != 2 || !call->args || !call->result) return;
    const bool active = watching();
    const bool probing = probe_watching();
    if ((!active && !probing) || !enough_stack()) return;
    protected_call([&]() -> Result {
        DirectCall sample{};
        if (!direct_call(base, call, stage_native.rva, 2, sample, probing) || call->args[1] != 1) return retry;
        const bool probe_site = sample.site == Site::open_source || sample.site == Site::open_successor;
        if (!probe_site && !active) return retry;
        return with_checkpoint_lock(base, stage_tls_offset.load(std::memory_order_relaxed), [&] {
            if (bind_task(sample)) {
                if (probe_site) observe_open_probe(base, sample, *call->result);
                else record_stage(direct, direct_phase.load(std::memory_order_acquire), sample, *call->result, GetTickCount64());
            }
            return retry;
        });
    });
}

extern "C" std::uint32_t mandy_v27_checkpoint_probe() noexcept {
    using namespace checkpoint_v26;
    const auto base = stage_base.load(std::memory_order_acquire);
    if (!stage_installed(base) || !installed(base) || checkpoint_lock_fault.load(std::memory_order_acquire)) return 0;
    // 诊断消费者需定期读取。此处只更新模块自己的观测窗口并取走事件位。
    probe_until.store(GetTickCount64() + 1000, std::memory_order_release);
    return probe_events.exchange(0, std::memory_order_acq_rel);
}

extern "C" int mandy_v26_checkpoint_supported(std::uintptr_t base) noexcept {
    return checkpoint_v25::installed(base) && checkpoint_v26::stage_installed(base) ? 1 : 0;
}

extern "C" int mandy_v26_checkpoint_step(std::uintptr_t base, std::uint64_t ticket,
                                         std::uint64_t deadline, std::uint64_t* ready_ticket) noexcept {
    using namespace checkpoint_v25;
    using namespace checkpoint_v26;
    std::uint32_t displacement = 0;
    if (!ready_ticket) return unsupported;
    *ready_ticket = 0;
    if (!mandy_v26_checkpoint_supported(base) || !supports(base, displacement) ||
        displacement != stage_tls_offset.load(std::memory_order_relaxed))
        return unsupported;
    const auto revision = cancel_revision.load(std::memory_order_acquire);
    return protected_call([&]() -> Result {
        std::uintptr_t vm = 0;
        if (!enough_stack() || !current_vm(displacement, vm)) return retry;
        const auto result = with_checkpoint_lock(base, displacement, [&] { return step_locked(ticket, deadline, revision, *ready_ticket); });
        return checkpoint_lock_fault.load(std::memory_order_acquire) ? unconfirmed : result;
    });
}

extern "C" int mandy_v25_checkpoint_supported(std::uintptr_t base) noexcept {
    std::uint32_t displacement = 0;
    return checkpoint_v25::supports(base, displacement) ? 1 : 0;
}

extern "C" int mandy_v25_checkpoint_step(std::uintptr_t base, int request) noexcept {
    using namespace checkpoint_v25;
    std::uint32_t displacement = 0;
    if (!supports(base, displacement) || (request != 0 && request != 1)) return unsupported;
    const auto revision = cancel_revision.load(std::memory_order_acquire);
    return protected_call([&]() -> Result {
        std::uintptr_t vm = 0;
        if (!enough_stack() || !current_vm(displacement, vm)) return retry;
        const auto result = with_checkpoint_lock(base, displacement, [&] { return run_locked(base, request == 1, revision); });
        return checkpoint_lock_fault.load(std::memory_order_acquire) ? unconfirmed : result;
    });
}

extern "C" int mandy_v25_checkpoint_test() noexcept {
    using namespace checkpoint_v25;
    if (mandy_v25_checkpoint_supported(0) || mandy_v25_checkpoint_step(0, 1) != unsupported ||
        mandy_v25_checkpoint_prepare_hook(0, 0) || mandy_v25_checkpoint_enable_hook(0) ||
        !stack_ready(4096, 65536, 36864) || stack_ready(4096, 65536, 36863) ||
        stack_ready(4096, 65536, 65536)) return __LINE__;
    if (!active({2, 2, 1, 1, 0, 0, 0}) || !active({3, 2, 1, 1, 0, 0, 0}) ||
        !active({8, 2, 1, 1, 0, 0, 0}) || active({2, 2, 1, 1, 0, 1, 0}) ||
        active({2, 2, 1, 1, 0, 0, 1})) return __LINE__;
    if (status(Observation::eligible, true) != checkpoint_v25::ready || status(Observation::eligible, false) != unconfirmed ||
        status(Observation::blocked, true) != unavailable || status(Observation::inactive, false) != no_screen)
        return __LINE__;
    const checkpoint_v25::Identity original{0x80000012, 8, 0x223, 4};
    if (!same(original, original) || same(original, {0x80000012, 9, 0x223, 4}) ||
        same(original, {0x80000012, 8, 0x224, 4}) || same(original, {0x80000012, 8, 0x223, 9}) ||
        same(original, {0x80000011, 8, 0x223, 4}) || !target_poll(0x08D17348, 0x799A06, 1, 1) ||
        target_poll(0x08D17348, 0x68B089, 1, 1) || target_poll(0x08D17348, 0x799A06, -1, 1)) return __LINE__;
    const Request request{original, 350, 7};
    if (!request_matches(request, original, 349, 7) || request_matches(request, original, 350, 7) ||
        request_matches(request, original, 349, 8) ||
        request_matches(request, {0x80000012, 9, 0x223, 4}, 349, 7)) return __LINE__;
    std::atomic<Phase> once{Phase::idle};
    if (claim(once)) return __LINE__;
    once.store(Phase::waiting);
    if (!claim(once) || claim(once) || once.load() != Phase::delivering) return __LINE__;
    once.store(Phase::delivered);
    if (claim(once)) return __LINE__;
    NameGroup groups[2]{};
    for (auto& group : groups) for (auto& control : group.control) control = 0x80;
    groups[0].slots[1] = {source_name, 0, 1, 2};
    groups[1].control[4] = 0x6F;
    groups[1].slots[4] = {source_name, 0, 3, 4};
    const auto read = [&](std::uintptr_t base, std::uintptr_t offset, NameGroup& group) {
        if (base != 1 || offset % sizeof(group) || offset >= sizeof(groups)) return false;
        group = groups[offset / sizeof(group)];
        return true;
    };
    NameEntry result{};
    if (!find_source({2, 1, 1}, read, result) || result.source != 3 || result.reference != 4) return __LINE__;
    groups[0].control[1] = 0x6F;
    result = {};
    if (find_source({2, 2, 1}, read, result)) return __LINE__;
    result = {};
    if (find_source({2, 33, 1}, read, result) || find_source({2, 2, 2}, read, result)) return __LINE__;
    return 0;
}

extern "C" int mandy_v26_checkpoint_test() noexcept {
    using namespace checkpoint_v25;
    using namespace checkpoint_v26;
    if (identify_site(mission_program, mission_code_length, put_away_pc, pressed_rva, 1, 1) != Site::put_away ||
        identify_site(mission_program, mission_code_length, first_stage_pc, stage_native.rva, 2, 1) != Site::first_stage ||
        identify_site(mission_program, mission_code_length, second_stage_pc, stage_native.rva, 2, 1) != Site::second_stage ||
        identify_site(0x08D17348, mission_code_length, put_away_pc, pressed_rva, 1, 1) != Site::other ||
        identify_site(mission_program, mission_code_length, 0x799A06, pressed_rva, 1, 1) != Site::other ||
        identify_site(mission_program, mission_code_length - 1, put_away_pc, pressed_rva, 1, 1) != Site::other ||
        identify_site(mission_program, mission_code_length, second_stage_pc, stage_native.rva, 1, 1) != Site::other ||
        identify_site(mission_program, mission_code_length, first_stage_pc, stage_native.rva, 2, 0) != Site::other)
        return __LINE__;
    const Mission mission{0x1000, 0x2000, 0x3000, 19};
    const Offer offered{mission, 0x929, 0x33, 250, 42};
    const Submission submission{offered, 500, 12};
    if (!can_submit(submission, offered, 499, 12, 0) ||
        can_submit(submission, offered, 499, 12, 1) ||
        can_submit(submission, offered, 500, 12, 0) ||
        can_submit(submission, offered, 499, 13, 0) ||
        can_submit(submission, {mission, 0x929, 0x33, 250, 43}, 499, 12, 0) ||
        can_submit(submission, {mission, 0x92A, 0x33, 250, 42}, 499, 12, 0) ||
        can_submit(submission, {mission, 0x929, 0x32, 250, 42}, 499, 12, 0) ||
        can_submit(submission, {{0x1000, 0x2000, 0x3000, 20}, 0x929, 0x33, 250, 42}, 499, 12, 0) ||
        can_submit(submission, {{0x1000, 0x2000, 0x3001, 19}, 0x929, 0x33, 250, 42}, 499, 12, 0)) return __LINE__;
    if (!request_live(42, offered, 500, 501) || request_live(43, offered, 500, 501) ||
        request_live(42, offered, 500, 500) || request_live(42, offered, 500, 1601)) return __LINE__;
    DirectState refreshed{};
    Offer live{mission, 0x929, 0x33};
    observe_offer(refreshed, live, 100);
    const auto initial_ticket = live.ticket;
    observe_offer(refreshed, live, 200);
    if (!initial_ticket || initial_ticket != live.ticket) return __LINE__;
    observe_offer(refreshed, live, 800);
    if (initial_ticket == live.ticket || request_live(initial_ticket, live, 800, 1100)) return __LINE__;
    const DirectCall next{mission, Site::second_stage, second_stage, 0, 1};
    if (!verified_next(submission, next, 1, 499) ||
        verified_next(submission, next, 1, 500) ||
        verified_next(submission, next, 0, 499) ||
        verified_next(submission, {mission, Site::second_stage, second_stage, 0, 0}, 1, 499) ||
        verified_next(submission, {mission, Site::second_stage, second_stage, 0, 7}, 1, 499) ||
        verified_next(submission, {mission, Site::second_stage, first_stage, 0, 1}, 1, 499) ||
        verified_next(submission, {mission, Site::first_stage, second_stage, 0, 1}, 1, 499) ||
        verified_next(submission, {{0x1000, 0x2001, 0x3000, 19}, Site::second_stage, second_stage, 0, 1}, 1, 499))
        return __LINE__;
    DirectState state{};
    state.pending = submission;
    state.offer = offered;
    record_stage(state, Phase::waiting, {mission, Site::first_stage, first_stage, 0, 0}, 1, 100);
    if (!same_mission(state.observed, mission) || state.active_until != 700 || state.advanced) return __LINE__;
    record_stage(state, Phase::waiting, {mission, Site::first_stage, first_stage, 0, 0}, 0, 101);
    if (state.active_until || state.offer.ticket) return __LINE__;
    record_stage(state, Phase::waiting, {mission, Site::first_stage, first_stage, 0, 0}, 1, 102);
    state.offer = offered;
    record_stage(state, Phase::waiting, next, 1, 450);
    if (state.advanced || state.offer.handle) return __LINE__;
    record_stage(state, Phase::cancelled, next, 1, 451);
    if (state.advanced) return __LINE__;
    record_stage(state, Phase::reported, {mission, Site::second_stage, second_stage, 0, 0}, 1, 498);
    if (state.advanced) return __LINE__;
    record_stage(state, Phase::reported, next, 1, 499);
    if (!state.advanced) return __LINE__;
    PassiveProbe probe{};
    const DirectCall open_source_call{mission, Site::open_source, open_source_stage, 0, 0};
    const DirectCall open_prompt_call{mission, Site::open_prompt, 0x929, 0, 1};
    const DirectCall open_next_call{mission, Site::open_successor, open_next_stage, 0, 0};
    const DirectCall other_mission_next{{0x1000, 0x2001, 0x3000, 19}, Site::open_successor, open_next_stage, 0, 0};
    if (identify_site(mission_program, mission_code_length, 0x02B1F5, stage_native.rva, 2, 1, true) != Site::open_source ||
        identify_site(mission_program, mission_code_length, 0x02B63C, pressed_rva, 1, 1, true) != Site::open_prompt ||
        identify_site(mission_program, mission_code_length, 0x02BD00, stage_native.rva, 2, 1, true) != Site::open_successor ||
        identify_site(mission_program, mission_code_length, 0x02B63C, pressed_rva, 1, 1) != Site::other ||
        identify_site(mission_program, mission_code_length - 1, 0x02B63C, pressed_rva, 1, 1, true) != Site::other)
        return __LINE__;
    if (record_open_probe(probe, open_source_call, 0, false, 1) ||
        record_open_probe(probe, open_source_call, 1, false, 2) != probe_source ||
        record_open_probe(probe, open_prompt_call, 1, false, 3) ||
        record_open_probe(probe, open_next_call, 1, false, 4) ||
        record_open_probe(probe, open_prompt_call, 0, true, 5) != probe_prompt ||
        record_open_probe(probe, open_prompt_call, 0, true, 6) ||
        record_open_probe(probe, open_next_call, 1, false, 7) ||
        record_open_probe(probe, open_prompt_call, 1, true, 8) != probe_pressed ||
        record_open_probe(probe, other_mission_next, 1, false, 9) ||
        record_open_probe(probe, open_next_call, 0, false, 10) ||
        record_open_probe(probe, open_next_call, 1, false, 11) != probe_successor ||
        record_open_probe(probe, open_next_call, 1, false, 12))
        return __LINE__;
    if (record_open_probe(probe, open_prompt_call, 1, true, 13) != probe_pressed ||
        record_open_probe(probe, open_source_call, 1, false, 14) ||
        record_open_probe(probe, open_next_call, 1, false, 15) ||
        record_open_probe(probe, open_prompt_call, 1, true, 16) != probe_pressed ||
        record_open_probe(probe, open_next_call, 1, false, 16 + transition_ms) ||
        mandy_v27_checkpoint_probe() != 0) return __LINE__;
    std::atomic<Phase> request{Phase::waiting};
    if (!claim(request) || claim(request)) return __LINE__;
    request.store(Phase::cancelled);
    if (claim(request)) return __LINE__;
    std::uint64_t ready_ticket = 42;
    if (mandy_v26_checkpoint_supported(0) || mandy_v26_checkpoint_step(0, 42, 500, &ready_ticket) != unsupported || ready_ticket ||
        mandy_v26_checkpoint_prepare_stage_hook(0, 0) || mandy_v26_checkpoint_enable_stage_hook(0)) return __LINE__;
    return 0;
}
