namespace {
namespace npc_fault_guard {
constexpr std::uintptr_t fault_rva = 0x050B420D;
constexpr std::uintptr_t skip_rva = 0x050B43C3;
constexpr std::uint64_t missing_slot = 0x1FFFF;

std::atomic<std::uintptr_t> image_base{};
std::atomic<std::uint32_t> redirects{};
SRWLOCK install_lock = SRWLOCK_INIT;
static_assert(sizeof(std::uintptr_t) == sizeof(unsigned long long) &&
              sizeof(std::uint32_t) == sizeof(unsigned int) &&
              ATOMIC_LLONG_LOCK_FREE == 2 && ATOMIC_INT_LOCK_FREE == 2,
              "异常回调使用的原子操作必须无锁");

bool redirect(std::uintptr_t base, const EXCEPTION_RECORD& event, CONTEXT& registers) noexcept {
    constexpr DWORD valid_registers = CONTEXT_CONTROL | CONTEXT_INTEGER;
    if (!base || event.ExceptionCode != EXCEPTION_ACCESS_VIOLATION || event.ExceptionFlags != 0 ||
        event.NumberParameters != 2 || event.ExceptionInformation[0] != 0 ||
        event.ExceptionInformation[1] != 2 * missing_slot ||
        reinterpret_cast<std::uintptr_t>(event.ExceptionAddress) != base + fault_rva ||
        (registers.ContextFlags & valid_registers) != valid_registers ||
        registers.Rip != base + fault_rva || registers.R10 != 0 || registers.R11 != missing_slot ||
        registers.Rax != missing_slot || registers.Rdx != missing_slot || registers.Rbp != missing_slot ||
        !registers.Rsp || (registers.Rsp & 0xF) != 0) return false;

    // 原版 AL=7 分支忽略此无效条目，并经原函数尾声恢复工作线程状态。
    registers.Rip = base + skip_rva;
    return true;
}

LONG CALLBACK handle(EXCEPTION_POINTERS* pointers) noexcept {
    const auto base = image_base.load(std::memory_order_acquire);
    if (!pointers || !pointers->ExceptionRecord || !pointers->ContextRecord ||
        !redirect(base, *pointers->ExceptionRecord, *pointers->ContextRecord)) return EXCEPTION_CONTINUE_SEARCH;
    redirects.fetch_add(1, std::memory_order_relaxed);
    return EXCEPTION_CONTINUE_EXECUTION;
}

bool compatible(std::uintptr_t base) {
    return base && base <= UINTPTR_MAX - skip_rva - 32 && checked_build(base) &&
        matches(base, 0x050B4170, 32, 0x1DCB140E2220012Full) &&
        matches(base, 0x050B4205, 32, 0x1038E9253DCF0802ull) &&
        matches(base, fault_rva, 5, 0x1D7622107FA31E26ull) &&
        matches(base, skip_rva, 32, 0xBE5A43B50CE18A16ull) &&
        matches(base, 0x050B4362, 23, 0x2CC337143F9A077Dull) &&
        matches(base, 0x00C207E1, 32, 0x32DA6E3DEE513866ull);
}
} // namespace npc_fault_guard
} // namespace

extern "C" int mandy_npc_fault_guard_install(std::uintptr_t base) noexcept {
    using namespace npc_fault_guard;
    if (!compatible(base)) return 0;

    AcquireSRWLockExclusive(&install_lock);
    auto installed = image_base.load(std::memory_order_relaxed);
    HMODULE self{};
    // 已注册的系统回调可持续到进程退出，因此先保证本模块同寿命。
    if (!installed && GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_PIN,
                                         reinterpret_cast<LPCWSTR>(&handle), &self)) {
        image_base.store(base, std::memory_order_release);
        if (AddVectoredExceptionHandler(1, &handle)) {
            installed = base;
        } else {
            image_base.store(0, std::memory_order_release);
        }
    }
    ReleaseSRWLockExclusive(&install_lock);
    return installed == base ? 1 : 0;
}

extern "C" std::uint32_t mandy_npc_fault_guard_take_count() noexcept {
    return npc_fault_guard::redirects.exchange(0, std::memory_order_relaxed);
}

extern "C" int mandy_npc_fault_guard_test() noexcept {
    using namespace npc_fault_guard;
    constexpr std::uintptr_t base = 0x140000000ull;
    EXCEPTION_RECORD event{};
    event.ExceptionCode = EXCEPTION_ACCESS_VIOLATION;
    event.ExceptionAddress = reinterpret_cast<void*>(base + fault_rva);
    event.NumberParameters = 2;
    event.ExceptionInformation[1] = 0x3FFFE;
    CONTEXT registers{};
    registers.ContextFlags = CONTEXT_CONTROL | CONTEXT_INTEGER;
    registers.Rip = base + fault_rva;
    registers.Rax = registers.Rdx = registers.Rbp = registers.R11 = missing_slot;
    registers.Rsp = 0x382B8D8230;
    registers.EFlags = 0x202;
    auto expected = registers;
    expected.Rip = base + skip_rva;
    auto recovered = registers;
    if (!redirect(base, event, recovered) || std::memcmp(&recovered, &expected, sizeof(expected)) != 0) return 1;

    const auto rejects = [](const EXCEPTION_RECORD& input, CONTEXT context, std::uintptr_t test_base) {
        const auto before = context;
        return !redirect(test_base, input, context) && std::memcmp(&context, &before, sizeof(before)) == 0;
    };
    if (!rejects(event, registers, 0) || !rejects(event, registers, base + 0x1000)) return 2;

    auto other = event;
    other.ExceptionAddress = reinterpret_cast<void*>(base + skip_rva);
    if (!rejects(other, registers, base)) return 3;
    other = event;
    other.ExceptionCode = EXCEPTION_ILLEGAL_INSTRUCTION;
    if (!rejects(other, registers, base)) return 4;
    other = event;
    other.ExceptionFlags = EXCEPTION_NONCONTINUABLE;
    if (!rejects(other, registers, base)) return 5;
    other = event;
    other.NumberParameters = 1;
    if (!rejects(other, registers, base)) return 6;
    other = event;
    for (const ULONG_PTR access : {1u, 8u}) {
        other.ExceptionInformation[0] = access;
        if (!rejects(other, registers, base)) return 7;
    }
    other = event;
    other.ExceptionInformation[1] += 2;
    if (!rejects(other, registers, base)) return 8;

    for (const auto member : {&CONTEXT::Rip, &CONTEXT::R10, &CONTEXT::R11, &CONTEXT::Rax,
                              &CONTEXT::Rdx, &CONTEXT::Rbp, &CONTEXT::Rsp}) {
        auto changed = registers;
        changed.*member ^= 1;
        if (!rejects(event, changed, base)) return 9;
    }
    auto changed = registers;
    changed.Rsp = 0;
    if (!rejects(event, changed, base)) return 10;
    changed = registers;
    changed.ContextFlags = CONTEXT_CONTROL;
    if (!rejects(event, changed, base)) return 11;
    return 0;
}
