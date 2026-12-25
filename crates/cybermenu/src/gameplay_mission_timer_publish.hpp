#pragma once

#include <winternl.h>

// 仅在当前进程的其他线程均暂停且不位于改写区间时发布倒计时钩子。
namespace mission_timer_publish {

using QuerySystem = LONG (NTAPI*)(SYSTEM_INFORMATION_CLASS, void*, ULONG, ULONG*);
constexpr ACCESS_MASK thread_access = THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_QUERY_LIMITED_INFORMATION;

struct ThreadSnapshot {
    static constexpr ULONG capacity = 4u * 1024u * 1024u;
    QuerySystem query = nullptr;
    void* buffer = nullptr;

    ThreadSnapshot() {
        const auto module = GetModuleHandleW(L"ntdll.dll");
        const auto entry = module ? GetProcAddress(module, "NtQuerySystemInformation") : nullptr;
        static_assert(sizeof(query) == sizeof(entry));
        std::memcpy(&query, &entry, sizeof(query));
        if (query) buffer = VirtualAlloc(nullptr, capacity, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    }

    ~ThreadSnapshot() {
        if (buffer) VirtualFree(buffer, 0, MEM_RELEASE);
    }

    struct Entries {
        const SYSTEM_THREAD_INFORMATION* list;
        std::size_t length;
    };

    Entries read(DWORD process) const {
        ULONG written = 0;
        if (!buffer || query(SystemProcessInformation, buffer, capacity, &written) < 0 || written > capacity)
            return {};
        auto* entry = static_cast<const std::uint8_t*>(buffer);
        auto available = static_cast<std::size_t>(written);
        while (available >= sizeof(SYSTEM_PROCESS_INFORMATION)) {
            const auto* record = reinterpret_cast<const SYSTEM_PROCESS_INFORMATION*>(entry);
            const auto next = static_cast<std::size_t>(record->NextEntryOffset);
            if (next && (next < sizeof(*record) || next > available)) return {};
            const auto bytes = next ? next : available;
            if (reinterpret_cast<std::uintptr_t>(record->UniqueProcessId) == process) {
                const auto count = static_cast<std::size_t>(record->NumberOfThreads);
                if (count > (bytes - sizeof(*record)) / sizeof(SYSTEM_THREAD_INFORMATION)) return {};
                return {reinterpret_cast<const SYSTEM_THREAD_INFORMATION*>(record + 1), count};
            }
            if (!next) return {};
            entry += next;
            available -= next;
        }
        return {};
    }
};

constexpr bool outside(std::uintptr_t ip, std::uintptr_t start, std::size_t size) {
    return ip < start || ip - start >= size;
}

struct PausedThreads {
    ~PausedThreads() {
        while (count) {
            const auto handle = threads[--count].handle;
            ResumeThread(handle);
            CloseHandle(handle);
        }
    }

    bool stop(const ThreadSnapshot& snapshot, std::uintptr_t start, std::size_t size) {
        const auto process = GetCurrentProcessId();
        const auto self = GetCurrentThreadId();
        // 第二次独立枚举确认上一轮暂停期间没有新线程加入。
        for (unsigned pass = 0; pass < 3; ++pass) {
            const auto before = count;
            const auto entries = snapshot.read(process);
            if (!entries.list || !entries.length || entries.length > threads.size() + 1) return false;
            bool saw_self = false;
            for (std::size_t i = 0; i < entries.length; ++i) {
                const auto& client = entries.list[i].ClientId;
                const auto raw_id = reinterpret_cast<std::uintptr_t>(client.UniqueThread);
                if (!raw_id || raw_id > MAXDWORD || reinterpret_cast<std::uintptr_t>(client.UniqueProcess) != process)
                    return false;
                const auto id = static_cast<DWORD>(raw_id);
                if (id == self) {
                    saw_self = true;
                    continue;
                }
                if (contains(id)) continue;
                const auto handle = OpenThread(thread_access, FALSE, id);
                if (!handle) return false;
                if (GetProcessIdOfThread(handle) != process || count == threads.size() ||
                    SuspendThread(handle) == DWORD(-1)) {
                    CloseHandle(handle);
                    return false;
                }
                threads[count++] = {id, handle};
                CONTEXT registers{};
                registers.ContextFlags = CONTEXT_CONTROL;
                if (!GetThreadContext(handle, &registers) || !outside(registers.Rip, start, size)) return false;
            }
            if (saw_self && pass != 0 && count == before) return true;
        }
        return false;
    }

private:
    struct Thread { DWORD id; HANDLE handle; };
    std::array<Thread, 512> threads{};
    std::size_t count = 0;

    bool contains(DWORD id) const {
        for (std::size_t i = 0; i < count; ++i) if (threads[i].id == id) return true;
        return false;
    }
};

enum class Result { unavailable, installed, busy, retained };

// 在可执行页恢复原来的保护后再恢复线程。回退也清理指令缓存。
Result commit(const ThreadSnapshot& snapshot, std::uintptr_t base, std::uint8_t* at, const std::uint8_t* patch,
           std::size_t size, std::uintptr_t trampoline) {
    using namespace mission_timer_v2;
    PausedThreads paused{};
    if (!paused.stop(snapshot, reinterpret_cast<std::uintptr_t>(at), size)) return Result::busy;
    if (std::memcmp(at, native_prefix, size) || mandy_v2_mission_timer_prepare_hook(base, trampoline) != 1)
        return Result::unavailable;
    DWORD original_protection = 0, ignored = 0;
    if (!VirtualProtect(at, size, PAGE_EXECUTE_READWRITE, &original_protection)) {
        original_frame_time.store(0, std::memory_order_release);
        return Result::unavailable;
    }
    const auto process = GetCurrentProcess();
    std::memcpy(at, patch, size);
    if (FlushInstructionCache(process, at, size) &&
        mandy_v2_mission_timer_enable_hook(base) == 1 &&
        VirtualProtect(at, size, original_protection, &ignored)) return Result::installed;

    std::memcpy(at, native_prefix, size);
    const bool cache_restored = FlushInstructionCache(process, at, size) != 0;
    const bool protection_restored = VirtualProtect(at, size, original_protection, &ignored) != 0;
    installed.store(false, std::memory_order_release);
    // 回退未确认时保留原版跳板，仍看到旧跳转的线程可继续执行。
    if (!cache_restored || !protection_restored) return Result::retained;
    original_frame_time.store(0, std::memory_order_release);
    return Result::unavailable;
}

} // namespace mission_timer_publish

extern "C" int mandy_v2_mission_timer_install(std::uintptr_t base) noexcept {
    using namespace mission_timer_v2;
    using namespace mission_timer_publish;
    constexpr std::uint8_t jump[]{0xFF, 0x25, 0, 0, 0, 0};
    constexpr auto size = sizeof(native_prefix);
    if (ready(base)) return 1;
    if (!base || !checkpoint_v25::enough_stack() || !checked_build(base) ||
        !matches(base, frame_time_rva, 32, native_digest)) return 0;
    const ThreadSnapshot snapshot{};
    if (!snapshot.buffer) return 0;
    auto* const at = reinterpret_cast<std::uint8_t*>(base + frame_time_rva);
    auto* const trampoline = static_cast<std::uint8_t*>(
        VirtualAlloc(nullptr, 64, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE));
    if (!trampoline) return 0;
    const auto resume_at = reinterpret_cast<std::uintptr_t>(at) + size;
    std::memcpy(trampoline, native_prefix, size);
    std::memcpy(trampoline + size, jump, sizeof(jump));
    std::memcpy(trampoline + size + sizeof(jump), &resume_at, sizeof(resume_at));
    DWORD protection = 0;
    const auto process = GetCurrentProcess();
    if (!VirtualProtect(trampoline, 64, PAGE_EXECUTE_READ, &protection) ||
        !FlushInstructionCache(process, trampoline, 64)) {
        VirtualFree(trampoline, 0, MEM_RELEASE);
        return 0;
    }
    std::uint8_t patch[]{0x48, 0xB8, 0, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0xE0};
    static_assert(sizeof(patch) == size);
    const auto hook = reinterpret_cast<std::uintptr_t>(&mandy_v2_mission_timer_hook);
    std::memcpy(patch + 2, &hook, sizeof(hook));
    for (unsigned attempt = 0; attempt < 3; ++attempt) {
        const auto result = commit(snapshot, base, at, patch, size, reinterpret_cast<std::uintptr_t>(trampoline));
        if (result == Result::installed) return 1;
        if (result == Result::retained) return -1;
        if (result == Result::unavailable) break;
        SwitchToThread();
    }
    VirtualFree(trampoline, 0, MEM_RELEASE);
    return 0;
}

extern "C" int mandy_v2_mission_timer_publish_test() noexcept {
    using namespace mission_timer_publish;
    if (!outside(99, 100, 12) || outside(100, 100, 12) || outside(111, 100, 12) ||
        !outside(112, 100, 12) || mandy_v2_mission_timer_install(0)) return __LINE__;
    const ThreadSnapshot snapshot{};
    const auto entries = snapshot.read(GetCurrentProcessId());
    if (!entries.list || !entries.length) return __LINE__;
    PausedThreads paused{};
    return paused.stop(snapshot, reinterpret_cast<std::uintptr_t>(&paused), sizeof(paused)) ? 0 : __LINE__;
}
