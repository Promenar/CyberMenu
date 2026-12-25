// 同构建（Xbox 1.0.2.1，6AF783D4）的只读武器目录。
// ABI 与布局依据 KillianG/gta6-mod-sdk@0f89a9a 的 weapons.cpp / build-6AF783D4.md。
// Mandy 发放表对应 loadout_lookup 的原始表。发放 ID、预设哈希及文本键各自独立。
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <Windows.h>

#include <algorithm>
#include <array>
#include <cstddef>
#include <cstdint>
#include <cstring>

namespace {

constexpr std::uint32_t title_timestamp = 0x6AF783D4;
// 兼容 Darner Native 追加引导节后的扩展映像大小（如 0x0B073000），原代码段与 32 字节 FNV-1a 校验保持不变。
constexpr std::uint32_t title_image_size_min = 0x0B06D000;
constexpr std::uint32_t title_image_size_max = 0x0B200000;
constexpr std::uintptr_t give_table_rva = 0x0AA552A8;
constexpr std::uintptr_t loadout_entry_vtable_rva = 0x063951D0;
constexpr std::uintptr_t item_database_rva = 0x0ABB75A0;
constexpr std::uintptr_t preset_table_rva = 0x0AAE38B8;
constexpr std::uintptr_t metadata_heap_rva = 0x0AB83EC0;
constexpr std::uintptr_t text_value_vtable_rva = 0x06501A20;
constexpr std::uintptr_t text_forms_vtable_rva = 0x06501A60;
// 同构建脚本 VM 入口，与现有 V3.4 的三个只读运行状态查询一致。
struct GameEntry {
    std::uintptr_t rva;
    std::uint64_t digest;
};

constexpr GameEntry text_find_entry{0x00C3F5D0, 0xE1F8C58D48718A09ull};
constexpr GameEntry frame_count{0x03E85700, 0x5B5762C26F50D77Bull};
constexpr GameEntry script_id{0x04468FF0, 0x99E8A280F41A6653ull};
constexpr GameEntry network_script{0x04C14CB0, 0x8CCEBA18512EA146ull};
constexpr std::array<GameEntry, 4> verified_entries{text_find_entry, frame_count, script_id, network_script};

constexpr std::uint32_t weapon_kind = 0xE68A4A98;
constexpr std::array<std::uint32_t, 4> weapon_placeholders = {
    0xA13BCF8E, 0xE33BF980, 0x7F0243FE, 0x5595784F
};

constexpr std::size_t max_weapons = 192;
constexpr std::size_t max_loadouts = 1024;
constexpr std::size_t max_presets = 32 * 1024;
constexpr std::size_t item_entry_size = 0x68;
constexpr std::size_t give_entry_size = 24;
constexpr std::size_t data_batch = 64;
constexpr std::size_t preset_batch = 128;
constexpr std::size_t label_batch = 4;

struct CatalogRow {
    std::uint32_t loadout_id;
    std::uint32_t item_type;
    char name[128];
};

struct CatalogReport {
    std::uint32_t definitions;
    std::uint32_t weapon_types;
    std::uint32_t preset_count;
    std::uint32_t give_count;
    std::uint32_t single_weapon_loadouts;
    std::uint32_t localized;
    std::uint32_t missing_label;
    std::uint32_t ambiguous;
};

static_assert(sizeof(CatalogRow) == 136);
static_assert(offsetof(CatalogRow, name) == 8);
static_assert(sizeof(CatalogReport) == 32);

enum ProbeResult : int { ready, not_ready, unsupported, fault, bad_args, working };
enum class Phase { init, definitions, loadouts, presets, labels, done, failed };
enum class EntryStatus { skipped, read_fault, ok };
enum class LabelStatus { missing, call_fault, ok };

struct Layout {
    std::uintptr_t definitions;
    std::uintptr_t loadouts;
    std::uintptr_t offsets;
    std::uintptr_t preset_heap;
    std::uint16_t definition_count;
    std::uint16_t loadout_count;
    std::uint32_t preset_count;
};

struct Loadout {
    std::uint32_t id;
    std::uint32_t preset;
    std::uint32_t type;
    bool ambiguous;
};

constexpr std::uintptr_t last_user_address = 0x00007FFFFFFFFFFF;

bool user_address(std::uintptr_t address) noexcept {
    return address >= 0x10000 && address <= last_user_address;
}

bool read_memory(std::uintptr_t address, void* output, std::size_t size) noexcept {
    SIZE_T copied = 0;
    return user_address(address) && size <= last_user_address - address &&
        ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<const void*>(address), output, size, &copied) &&
        copied == size;
}

template<class T>
bool read(std::uintptr_t address, T& output) noexcept {
    return read_memory(address, &output, sizeof(output));
}

bool executable_image_address(std::uintptr_t base, std::uintptr_t address) noexcept {
    MEMORY_BASIC_INFORMATION region{};
    if (VirtualQuery(reinterpret_cast<const void*>(address), &region, sizeof(region)) != sizeof(region) ||
        region.AllocationBase != reinterpret_cast<const void*>(base) || region.State != MEM_COMMIT ||
        region.Type != MEM_IMAGE || (region.Protect & (PAGE_GUARD | PAGE_NOACCESS)) != 0) {
        return false;
    }
    switch (region.Protect & 0xFFu) {
        case PAGE_EXECUTE_READ:
        case PAGE_EXECUTE_READWRITE:
        case PAGE_EXECUTE_WRITECOPY:
            return true;
        default:
            return false;
    }
}

bool matches_entry(std::uintptr_t base, GameEntry entry) noexcept {
    const auto address = base + entry.rva;
    std::array<std::uint8_t, 32> bytes{};
    if (!executable_image_address(base, address) || !read(address, bytes)) {
        return false;
    }
    std::uint64_t digest = 14695981039346656037ull;
    for (const auto byte : bytes) {
        digest = (digest ^ byte) * 1099511628211ull;
    }
    return digest == entry.digest;
}

bool checked_image(std::uintptr_t base) noexcept {
    IMAGE_DOS_HEADER dos{};
    IMAGE_NT_HEADERS64 nt{};
    if (!read(base, dos) || dos.e_magic != IMAGE_DOS_SIGNATURE || dos.e_lfanew <= 0 ||
        dos.e_lfanew > 4096 || !read(base + static_cast<std::size_t>(dos.e_lfanew), nt) ||
        nt.Signature != IMAGE_NT_SIGNATURE || nt.FileHeader.Machine != IMAGE_FILE_MACHINE_AMD64 ||
        nt.FileHeader.TimeDateStamp != title_timestamp || nt.OptionalHeader.Magic != IMAGE_NT_OPTIONAL_HDR64_MAGIC ||
        nt.OptionalHeader.SizeOfImage < title_image_size_min ||
        nt.OptionalHeader.SizeOfImage > title_image_size_max) {
        return false;
    }
    return std::all_of(verified_entries.begin(), verified_entries.end(),
        [base](const GameEntry entry) { return matches_entry(base, entry); });
}

bool game_foreground() noexcept {
    DWORD process = 0;
    const HWND window = GetForegroundWindow();
    return window != nullptr && GetWindowThreadProcessId(window, &process) != 0 &&
        process == GetCurrentProcessId();
}

struct ScriptCall {
    std::uint64_t* args;
    std::uint64_t* result;
    std::int32_t argc;
    std::int32_t result_count;
};
static_assert(sizeof(ScriptCall) == 24 && offsetof(ScriptCall, result_count) == 20);

std::uint32_t script_u32(std::uintptr_t base, GameEntry entry) {
    std::uint64_t args[1]{};
    std::uint64_t result[4]{};
    ScriptCall call{args, result, 0, 4};
    using Native = void(__fastcall*)(ScriptCall*);
    reinterpret_cast<Native>(base + entry.rva)(&call);
    return static_cast<std::uint32_t>(result[0]);
}

ProbeResult gate_script_frame(std::uintptr_t base, bool& frame_seen, std::uint32_t& last_frame) noexcept {
    __try {
        const auto frame = script_u32(base, frame_count);
        if (frame_seen && frame == last_frame) {
            return working;
        }
        frame_seen = true;
        last_frame = frame;
        const auto current_script = static_cast<std::int32_t>(script_u32(base, script_id));
        if (current_script <= 0 || script_u32(base, network_script) != 0) {
            return not_ready;
        }
        return ready;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return fault;
    }
}

ProbeResult read_layout(std::uintptr_t base, Layout& layout) noexcept {
    std::uintptr_t database = 0;
    std::uintptr_t table = 0;
    if (!read(base + item_database_rva, database) || !read(base + preset_table_rva, table) ||
        !read(base + metadata_heap_rva, layout.preset_heap) || !read(base + give_table_rva, layout.loadouts) ||
        !read(base + give_table_rva + 8, layout.loadout_count)) {
        return fault;
    }
    if (database == 0 || table == 0 || layout.preset_heap == 0 || layout.loadouts == 0) {
        return not_ready;
    }
    if (!user_address(database) || !user_address(table) || !user_address(layout.preset_heap) ||
        !user_address(layout.loadouts) || !read(database + 0x58, layout.definitions) ||
        !read(database + 0x60, layout.definition_count) || !read(table + 0x14, layout.preset_count) ||
        !read(table + 0x18, layout.offsets)) {
        return fault;
    }
    if (layout.definitions == 0 || layout.offsets == 0 || layout.definition_count == 0 ||
        layout.loadout_count == 0 || layout.preset_count == 0) {
        return not_ready;
    }
    if (!user_address(layout.definitions) || !user_address(layout.offsets)) {
        return fault;
    }
    // 定义数由游戏的 u16 表头约束。1.0.2.1 实际目录大于 16K。
    if (layout.loadout_count > max_loadouts || layout.preset_count > max_presets) {
        return unsupported;
    }
    return ready;
}

bool same_layout(const Layout& a, const Layout& b) noexcept {
    return a.definitions == b.definitions && a.loadouts == b.loadouts && a.offsets == b.offsets &&
        a.preset_heap == b.preset_heap && a.definition_count == b.definition_count &&
        a.loadout_count == b.loadout_count && a.preset_count == b.preset_count;
}

EntryStatus read_single_loadout(std::uintptr_t address, std::uintptr_t expected_vtable, Loadout& row) noexcept {
    struct LoadoutHeader {
        std::uint32_t id;
        std::uint32_t padding;
        std::uintptr_t entries;
        std::uint16_t count;
    };
    static_assert(sizeof(LoadoutHeader) == give_entry_size);
    LoadoutHeader loadout{};
    if (!read(address, loadout)) {
        return EntryStatus::read_fault;
    }
    if (loadout.id == 0 || loadout.count != 1) {
        return EntryStatus::skipped;
    }
    std::uintptr_t entry = 0;
    std::uintptr_t vtable = 0;
    if (!read(loadout.entries, entry) || !read(entry, vtable)) {
        return EntryStatus::read_fault;
    }
    if (vtable != expected_vtable) {
        return EntryStatus::skipped;
    }
    std::uint32_t preset = 0;
    if (!read(entry + 0x1C, preset)) {
        return EntryStatus::read_fault;
    }
    if (preset == 0) {
        return EntryStatus::skipped;
    }
    row = {loadout.id, preset, 0, false};
    return EntryStatus::ok;
}

// 这里仅传给已核验的标题函数。异常保护不能替代调用者的游戏脚本线程、离线及游玩状态检查。
bool find_text(std::uintptr_t address, std::uint32_t type, std::uintptr_t& value) noexcept {
    using TextFind = std::uintptr_t(__fastcall*)(std::uint64_t*, std::uint32_t, void*);
    __try {
        std::uint64_t context = 0;
        value = reinterpret_cast<TextFind>(address)(&context, type, nullptr);
        return true;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return false;
    }
}

bool valid_label(const char* text, int length) noexcept {
    if (length <= 0 || MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, text, length, nullptr, 0) <= 0) {
        return false;
    }
    return std::none_of(text, text + length, [](char byte) {
        const auto value = static_cast<std::uint8_t>(byte);
        return value < 0x20 || value == 0x7F;
    });
}

bool copy_text(std::uintptr_t source, char (&output)[128]) noexcept {
    // 一次复制当前页内的范围。遇到终止符后不再读取后续页面。
    std::size_t copied = 0;
    while (copied < sizeof(output)) {
        const auto address = source + copied;
        const std::size_t range = (std::min)(sizeof(output) - copied, 4096 - (address & 0xFFF));
        if (!read_memory(address, output + copied, range)) {
            return false;
        }
        const auto* end = static_cast<const char*>(std::memchr(output + copied, 0, range));
        if (end != nullptr) {
            std::fill(output + (end - output) + 1, output + sizeof(output), '\0');
            return valid_label(output, static_cast<int>(end - output));
        }
        copied += range;
    }
    return false;
}

LabelStatus text_for(std::uintptr_t base, std::uint32_t type, char (&output)[128]) noexcept {
    std::uintptr_t value = 0;
    if (!find_text(base + text_find_entry.rva, type, value)) {
        return LabelStatus::call_fault;
    }
    std::uintptr_t vtable = 0;
    std::uintptr_t text = 0;
    if (!read(value, vtable)) {
        return LabelStatus::missing;
    }
    if (vtable == base + text_value_vtable_rva) {
        read(value + 0x08, text);
    } else if (vtable == base + text_forms_vtable_rva) {
        std::uintptr_t forms = 0;
        if (read(value + 0x10, forms)) {
            read(forms, text);
        }
    }
    return user_address(text) && copy_text(text, output) ? LabelStatus::ok : LabelStatus::missing;
}

// 上游研究给出了附加块指针与预设头的观测范围。尚无附加块的完整布局证据，
// 因此目录仅使用无附加块、头部未发现第二把武器的单条预设。
bool plain_weapon_preset(std::uintptr_t address, std::uint32_t type,
                         const std::uint32_t* begin, const std::uint32_t* end) noexcept {
    std::array<std::uint32_t, 0x20> head{};
    if (!read(address, head)) {
        return false;
    }
    std::uintptr_t extra = 0;
    std::memcpy(&extra, head.data() + 4, sizeof(extra));
    if (extra != 0) {
        return false;
    }
    bool seen_primary = false;
    for (const auto value : head) {
        if (std::binary_search(begin, end, value)) {
            if (value != type || seen_primary) {
                return false;
            }
            seen_primary = true;
        }
    }
    return true;
}

struct Snapshot {
    std::uintptr_t base = 0;
    std::uint32_t generation = 0;
    Layout layout{};
    CatalogReport report{};
    Phase phase = Phase::init;
    ProbeResult failure = fault;
    bool checked = false;
    bool native_fault = false;
    bool frame_seen = false;
    std::uint32_t last_frame = 0;
    std::size_t cursor = 0;
    std::size_t loadout_count = 0;
    std::array<std::uint32_t, max_weapons> types{};
    std::array<Loadout, max_loadouts> loadouts{};
    std::array<CatalogRow, max_weapons> rows{};
    std::array<std::uint8_t, data_batch * item_entry_size> bytes{};

    void reset(std::uintptr_t image, std::uint32_t request) noexcept {
        if (base != image) {
            native_fault = false;
        }
        base = image;
        generation = request;
        checked = false;
        frame_seen = false;
        restart();
    }

    void restart() noexcept {
        report = {};
        phase = Phase::init;
        cursor = 0;
        loadout_count = 0;
    }

    void next(Phase value) noexcept {
        phase = value;
        cursor = 0;
    }

    ProbeResult fail(ProbeResult result) noexcept {
        phase = Phase::failed;
        failure = result;
        report.localized = 0;
        return result;
    }

    ProbeResult advance() noexcept;
    ProbeResult read_definitions() noexcept;
    ProbeResult read_loadouts() noexcept;
    ProbeResult read_presets() noexcept;
    ProbeResult read_labels() noexcept;
};

ProbeResult Snapshot::read_definitions() noexcept {
    const auto count = (std::min)(data_batch, layout.definition_count - cursor);
    if (!read_memory(layout.definitions + cursor * item_entry_size, bytes.data(), count * item_entry_size)) {
        return fail(fault);
    }
    for (std::size_t i = 0; i < count; ++i) {
        const auto* entry = bytes.data() + i * item_entry_size;
        std::uint32_t type = 0;
        std::uint32_t kind = 0;
        std::memcpy(&type, entry + 0x10, sizeof(type));
        std::memcpy(&kind, entry + 0x18, sizeof(kind));
        if (kind != weapon_kind || type == 0 ||
            std::find(weapon_placeholders.begin(), weapon_placeholders.end(), type) != weapon_placeholders.end()) {
            continue;
        }
        const auto end = types.begin() + report.weapon_types;
        if (std::find(types.begin(), end, type) == end) {
            if (end == types.end()) {
                return fail(unsupported);
            }
            types[report.weapon_types++] = type;
        }
    }
    cursor += count;
    if (cursor == layout.definition_count) {
        std::sort(types.begin(), types.begin() + report.weapon_types);
        next(Phase::loadouts);
    }
    return working;
}

ProbeResult Snapshot::read_loadouts() noexcept {
    const auto end = (std::min)(cursor + data_batch, static_cast<std::size_t>(layout.loadout_count));
    for (; cursor < end; ++cursor) {
        Loadout row{};
        switch (read_single_loadout(layout.loadouts + cursor * give_entry_size, base + loadout_entry_vtable_rva, row)) {
            case EntryStatus::skipped:
                break;
            case EntryStatus::read_fault:
                return fail(fault);
            case EntryStatus::ok:
                loadouts[loadout_count++] = row;
                break;
        }
    }
    if (cursor == layout.loadout_count) {
        std::sort(loadouts.begin(), loadouts.begin() + loadout_count,
            [](const Loadout& a, const Loadout& b) { return a.preset < b.preset; });
        next(Phase::presets);
    }
    return working;
}

ProbeResult Snapshot::read_presets() noexcept {
    if (loadout_count == 0) {
        next(Phase::done);
        return ready;
    }
    std::array<std::uint32_t, preset_batch> offsets{};
    const auto count = (std::min)(preset_batch, layout.preset_count - cursor);
    if (!read_memory(layout.offsets + cursor * sizeof(offsets[0]), offsets.data(), count * sizeof(offsets[0]))) {
        return fail(fault);
    }
    struct PresetHeader {
        std::uint32_t preset;
        std::uint32_t padding;
        std::uintptr_t descriptor;
    };
    const auto end = loadouts.begin() + loadout_count;
    for (std::size_t i = 0; i < count; ++i) {
        if (offsets[i] == 0) {
            continue;
        }
        PresetHeader entry{};
        const auto address = layout.preset_heap + offsets[i];
        if (!read(address + 0x20, entry)) {
            return fail(fault);
        }
        if (entry.preset == 0) {
            continue;
        }
        const auto first = std::lower_bound(loadouts.begin(), end, entry.preset,
            [](const Loadout& row, std::uint32_t preset) { return row.preset < preset; });
        if (first == end || first->preset != entry.preset) {
            continue;
        }
        std::uint32_t type = 0;
        const bool complete = user_address(entry.descriptor) && read(entry.descriptor + 0x20, type) && type != 0;
        const auto* weapon_begin = types.data();
        const auto* weapon_end = weapon_begin + report.weapon_types;
        const bool weapon = complete && std::binary_search(weapon_begin, weapon_end, type);
        const bool nested = weapon && !plain_weapon_preset(address, type, weapon_begin, weapon_end);
        for (auto candidate = first; candidate != end && candidate->preset == entry.preset; ++candidate) {
            if (!complete || nested || (candidate->type != 0 && candidate->type != type)) {
                candidate->ambiguous = true;
            } else {
                candidate->type = type;
            }
        }
    }
    cursor += count;
    if (cursor == layout.preset_count) {
        auto eligible = std::remove_if(loadouts.begin(), end, [this](const Loadout& row) {
            if (row.ambiguous || row.type == 0) {
                ++report.ambiguous;
                return true;
            }
            return !std::binary_search(types.begin(), types.begin() + report.weapon_types, row.type);
        });
        report.single_weapon_loadouts = static_cast<std::uint32_t>(eligible - loadouts.begin());
        std::sort(loadouts.begin(), eligible, [](const Loadout& a, const Loadout& b) {
            return a.type == b.type ? a.id < b.id : a.type < b.type;
        });
        eligible = std::unique(loadouts.begin(), eligible,
            [](const Loadout& a, const Loadout& b) { return a.type == b.type; });
        loadout_count = static_cast<std::size_t>(eligible - loadouts.begin());
        next(Phase::labels);
    }
    return working;
}

ProbeResult Snapshot::read_labels() noexcept {
    const auto end = (std::min)(cursor + label_batch, loadout_count);
    for (; cursor < end; ++cursor) {
        if (!game_foreground()) {
            return not_ready;
        }
        const auto& loadout = loadouts[cursor];
        CatalogRow row{loadout.id, loadout.type, {}};
        switch (text_for(base, row.item_type, row.name)) {
            case LabelStatus::ok:
                rows[report.localized++] = row;
                break;
            case LabelStatus::missing:
                ++report.missing_label;
                break;
            case LabelStatus::call_fault:
                // 查找函数持有标题文本锁。异常后不再进入该映像的标题原生函数。
                native_fault = true;
                return fail(fault);
        }
    }
    if (cursor == loadout_count) {
        next(Phase::done);
        return ready;
    }
    return working;
}

ProbeResult Snapshot::advance() noexcept {
    if (native_fault) {
        return fail(fault);
    }
    if (phase == Phase::failed) {
        return failure;
    }
    if (phase == Phase::done) {
        return game_foreground() ? ready : not_ready;
    }
    if (!checked) {
        if (!checked_image(base)) {
            return fail(unsupported);
        }
        checked = true;
    }
    if (!game_foreground()) {
        return not_ready;
    }
    const auto gate = gate_script_frame(base, frame_seen, last_frame);
    if (gate == fault) {
        native_fault = true;
        return fail(fault);
    }
    if (gate != ready) {
        return gate;
    }

    Layout observed{};
    const auto status = read_layout(base, observed);
    if (status == not_ready || (status == ready && phase != Phase::init && !same_layout(layout, observed))) {
        restart();
        return not_ready;
    }
    if (status != ready) {
        report.definitions = observed.definition_count;
        report.give_count = observed.loadout_count;
        report.preset_count = observed.preset_count;
        return fail(status);
    }
    switch (phase) {
        case Phase::init:
            layout = observed;
            report.definitions = layout.definition_count;
            report.give_count = layout.loadout_count;
            report.preset_count = layout.preset_count;
            next(Phase::definitions);
            return working;
        case Phase::definitions:
            return read_definitions();
        case Phase::loadouts:
            return read_loadouts();
        case Phase::presets:
            return read_presets();
        case Phase::labels:
            return read_labels();
        case Phase::done:
        case Phase::failed:
            break;
    }
    return fail(fault);
}

Snapshot snapshot;
SRWLOCK snapshot_lock = SRWLOCK_INIT;

} // namespace

// 仅由已有离线游戏脚本回调驱动，每帧至多一次。新 generation 从最新标题语言重新建表。
// status=ready 时写出 report.localized 行。capacity=0 且 rows=nullptr 时仅返回计数。
extern "C" int mandy_v341_catalog_probe(std::uintptr_t base, std::uint32_t generation,
                                       CatalogRow* rows, std::uint32_t capacity, CatalogReport* report) noexcept {
    if (report == nullptr) {
        return bad_args;
    }
    *report = {};
    if (base == 0 || generation == 0 || (capacity != 0 && rows == nullptr)) {
        return bad_args;
    }
    if (!TryAcquireSRWLockExclusive(&snapshot_lock)) {
        return working;
    }
    if (snapshot.base != base || snapshot.generation != generation) {
        snapshot.reset(base, generation);
    }
    auto status = snapshot.advance();
    if (status == ready && !game_foreground()) {
        status = not_ready;
    }
    *report = snapshot.report;
    if (status == ready && capacity != 0) {
        if (capacity < report->localized) {
            status = bad_args;
        } else {
            std::copy_n(snapshot.rows.begin(), report->localized, rows);
        }
    }
    ReleaseSRWLockExclusive(&snapshot_lock);
    return status;
}

#ifdef MANDY_CATALOG_TEST
#define CHECK(value) do { if (!(value)) return __LINE__; } while (false)

int linked_presets_stay_distinct_from_loadout_ids() {
    constexpr std::uint32_t first_type = 101, other_type = 102, non_weapon = 103;
    const std::array<std::uint32_t, 7> offsets{0x10, 0xA0, 0x130, 0x1C0, 0x250, 0x2E0, 0x370};
    std::array<std::uint8_t, 0x400> heap{};
    std::array<std::array<std::uint32_t, 9>, 7> descriptors{};
    const std::array<std::uint32_t, 7> hashes{55, 66, 66, 77, 88, 99, 111};
    const std::array<std::uint32_t, 7> entries{first_type, first_type, other_type, non_weapon, first_type, first_type, first_type};
    for (std::size_t i = 0; i < offsets.size(); ++i) {
        descriptors[i][8] = entries[i];
        const auto descriptor = reinterpret_cast<std::uintptr_t>(descriptors[i].data());
        std::memcpy(heap.data() + offsets[i] + 0x20, &hashes[i], sizeof(hashes[i]));
        std::memcpy(heap.data() + offsets[i] + 0x28, &descriptor, sizeof(descriptor));
    }
    std::memcpy(heap.data() + offsets[4] + 0x30, &other_type, sizeof(other_type));
    const auto nested = reinterpret_cast<std::uintptr_t>(heap.data());
    std::memcpy(heap.data() + offsets[5] + 0x10, &nested, sizeof(nested));
    std::memcpy(heap.data() + offsets[6] + 0x30, &first_type, sizeof(first_type));
    std::memcpy(heap.data() + offsets[6] + 0x34, &first_type, sizeof(first_type));
    Snapshot fixture;
    fixture.layout.preset_heap = reinterpret_cast<std::uintptr_t>(heap.data());
    fixture.layout.offsets = reinterpret_cast<std::uintptr_t>(offsets.data());
    fixture.layout.preset_count = static_cast<std::uint32_t>(offsets.size());
    fixture.types[0] = first_type;
    fixture.types[1] = other_type;
    fixture.report.weapon_types = 2;
    fixture.loadouts[0] = {12, 55, 0, false};
    fixture.loadouts[1] = {11, 55, 0, false};
    fixture.loadouts[2] = {22, 66, 0, false};
    fixture.loadouts[3] = {23, 77, 0, false};
    fixture.loadouts[4] = {24, 88, 0, false};
    fixture.loadouts[5] = {25, 99, 0, false};
    fixture.loadouts[6] = {26, 111, 0, false};
    fixture.loadout_count = 7;
    CHECK(fixture.read_presets() == working);
    CHECK(fixture.phase == Phase::labels);
    CHECK(fixture.report.single_weapon_loadouts == 2);
    CHECK(fixture.report.ambiguous == 4 && fixture.loadout_count == 1);
    CHECK(fixture.loadouts[0].id == 11 && fixture.loadouts[0].type == first_type);
    fixture.layout.preset_heap = 1;
    CHECK(fixture.read_presets() == fault);
    CHECK(fixture.phase == Phase::failed);
    return 0;
}

int main() {
    std::array<std::uint8_t, 0x30> entry{};
    constexpr std::uintptr_t vtable = 0x123400;
    constexpr std::uint32_t id = 0x12;
    constexpr std::uint32_t preset = 0x34;
    std::memcpy(entry.data(), &vtable, sizeof(vtable));
    std::memcpy(entry.data() + 0x1C, &preset, sizeof(preset));
    const std::uintptr_t entry_pointer = reinterpret_cast<std::uintptr_t>(entry.data());
    std::array<std::uintptr_t, 3> loadout = {id, reinterpret_cast<std::uintptr_t>(&entry_pointer), 1};
    const auto address = reinterpret_cast<std::uintptr_t>(loadout.data());
    Loadout row{};
    CHECK(read_single_loadout(address, vtable, row) == EntryStatus::ok);
    CHECK(row.id == id && row.preset == preset && row.type == 0);
    loadout[2] = 2;
    CHECK(read_single_loadout(address, vtable, row) == EntryStatus::skipped);
    loadout[2] = 1;
    CHECK(read_single_loadout(address, vtable + 1, row) == EntryStatus::skipped);
    CHECK(read_single_loadout(1, vtable, row) == EntryStatus::read_fault);
    CHECK(valid_label("\xE6\xB5\x8B\xE8\xAF\x95", 6));
    CHECK(!valid_label("\xE6\xB5", 2));
    CHECK(!valid_label("row\n", 4));
    CHECK(!valid_label("", 0));
    std::array<char, 128> terminated{};
    terminated.fill('a');
    terminated[2] = '\0';
    char label[128]{};
    CHECK(!copy_text(1, label));
    CHECK(copy_text(reinterpret_cast<std::uintptr_t>(terminated.data()), label));
    CHECK(label[0] == 'a' && label[1] == 'a' && label[2] == '\0' && label[127] == '\0');
    terminated[2] = 'a';
    CHECK(!copy_text(reinterpret_cast<std::uintptr_t>(terminated.data()), label));

    CatalogReport report{};
    CHECK(mandy_v341_catalog_probe(0, 1, nullptr, 0, &report) == bad_args);
    CHECK(mandy_v341_catalog_probe(1, 1, nullptr, 0, &report) == unsupported);
    CHECK(mandy_v341_catalog_probe(1, 1, nullptr, 0, &report) == unsupported);
    CHECK(report.localized == 0);
    return linked_presets_stay_distinct_from_loadout_ids();
}
#endif

