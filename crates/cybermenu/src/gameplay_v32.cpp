// MandyMenu 的 Xbox 6AF783D4 玩法适配。
// 钱包的对象布局、调用约定来自 MIT 授权的 KillianG/gta6-mod-sdk
// (0f89a9a4c01d631e142d4f8b96552a7c274fbbcb, src/game/wallet.cpp)。
// V3.4 玩法参考 ViceHook 1328ab43（MIT，Ethan Aldrich）：
// https://github.com/0x000NULL/vicehook/tree/1328ab43
// 所用 native 标识和签名来自 ScriptHook VI 505c54a 的 GTA VI NativeDB，经 ViceHook 生成。
// 仅采用选定映射，入口按当前映像复核：
// https://github.com/modpapi/scripthook-vi/tree/505c54a/nativedb
// 数据库许可 CC BY 4.0：https://creativecommons.org/licenses/by/4.0/
#define NOMINMAX
#include <windows.h>
#include <algorithm>
#include <atomic>
#include <cstddef>
#include <cstdint>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <initializer_list>
#include <intrin.h>
#include <new>

namespace {
constexpr std::uintptr_t player_root = 0x0AB56E38;
constexpr std::uintptr_t player_ref = 0x05172940;
constexpr std::uintptr_t entity_pools = 0x0ABBE7C0;
constexpr std::uintptr_t inventory_from_handle = 0x050AB0D0;
constexpr std::uintptr_t infinite_clip = 0x04A90C30;
constexpr std::uintptr_t cash_getter = 0x00B7C9E0;
constexpr std::uintptr_t stash_getter = 0x00B7C990;
constexpr std::uintptr_t accounts_getter = 0x00B7C910;
constexpr std::uintptr_t total_getter = 0x00B7CA30;
constexpr std::uintptr_t hud_update = 0x00B7CA60;
constexpr std::uintptr_t inventory_ready = 0x00129270;
constexpr std::uintptr_t currency_definition = 0x03338D40;
constexpr std::uintptr_t visit_inventory = 0x02EB7360;
constexpr std::uintptr_t lookup_item = 0x02EB6CA0;
constexpr std::uintptr_t copy_payload = 0x008D04C0;
constexpr std::uintptr_t destroy_payload = 0x00004380;
constexpr std::uint32_t cash_currency = 0x96F2DE61;
constexpr std::uint32_t cash_item = 0x7C407083;
constexpr std::int64_t cash_read_ceiling = 2000000000;
constexpr std::int64_t cash_write_limit = 20000;

enum Status : int {
    ok = 0, not_ready = 1, changed = 2, capped = 3, failed = 4,
    committed_unconfirmed = 5, committed_hud_pending = 6, invalid_amount = 7
};

struct Identity {
    std::uintptr_t ped;
    std::uintptr_t inventory;
    std::uint64_t storage;
    std::uint32_t id;
    std::uint32_t handle;
};

struct Wallet {
    Identity owner;
    std::int64_t cash;
};

struct Receipt {
    std::int64_t before, after;
};

struct EntityRef {
    std::uint64_t slots[2];
    std::uint32_t handle;
};

struct NativeCall {
    std::uint64_t* args;
    std::uint64_t* result;
    int count;
};

using Native = void (*)(NativeCall*);
using PlayerRef = void (*)(EntityRef*);
using Balance = std::int64_t (*)();
using Ready = std::uint32_t (*)(std::uint32_t, std::uint64_t);
using Definition = void* (*)(std::uint32_t);
using Lookup = std::uintptr_t (*)(std::uintptr_t, std::uint16_t, std::uint32_t, std::uint32_t);
using Visit = void (*)(std::uintptr_t, void*, void*);
using Hud = void (*)(std::int64_t, std::int64_t, std::int64_t, std::int64_t);

struct Scan {
    Lookup lookup;
    std::uintptr_t item;
    bool ambiguous;
};

std::uint32_t collect(void* payload, std::uintptr_t entry, std::uint32_t variant) {
    auto& s = **static_cast<Scan**>(payload);
    if (!entry) return 1;
    auto list = *reinterpret_cast<const std::uintptr_t*>(entry + 8);
    auto count = *reinterpret_cast<const std::uint16_t*>(entry + 16);
    if (!list || !count) return 1;
    auto item = s.lookup(list, count, cash_item, variant);
    if (item) {
        s.ambiguous |= s.item != 0 && s.item != item;
        s.item = item;
    }
    return !s.ambiguous;
}

#pragma warning(push)
#pragma warning(disable : 4324)
struct alignas(16) Callback {
    Scan* scan;
    std::uintptr_t reserved[9];
    decltype(&collect) invoke;
    std::uintptr_t copy, destroy;
};
#pragma warning(pop)
static_assert(offsetof(Callback, invoke) == 0x50);
static_assert(offsetof(Callback, copy) == 0x58);
static_assert(offsetof(Callback, destroy) == 0x60);
static_assert(sizeof(Callback) == 0x70);
static_assert(sizeof(Identity) == 32 && sizeof(Wallet) == 40 && sizeof(EntityRef) == 24);
static_assert(sizeof(NativeCall) == 24);

template<typename T>
T checked_function(std::uintptr_t base, std::uintptr_t rva) {
    return reinterpret_cast<T>(base + rva);
}

std::uint64_t fnv1a(const std::uint8_t* bytes, std::size_t count) {
    std::uint64_t digest = 14695981039346656037ull;
    for (std::size_t i = 0; i < count; ++i) digest = (digest ^ bytes[i]) * 1099511628211ull;
    return digest;
}

bool matches(std::uintptr_t base, std::uintptr_t rva, std::size_t count, std::uint64_t expected) {
    std::uint8_t bytes[32]{};
    SIZE_T got = 0;
    if (count > sizeof(bytes) || !ReadProcessMemory(GetCurrentProcess(),
            reinterpret_cast<void*>(base + rva), bytes, count, &got) || got != count) {
        return false;
    }
    return fnv1a(bytes, count) == expected;
}

bool checked_build(std::uintptr_t base) {
    constexpr auto timestamp = 0x6AF783D4ul;
    // 原版 1.0.2.1 映像为 0x0B06D000；Darner Native 在尾部追加两个引导节，
    // SizeOfImage 扩展为 0x0B073000，原版所有代码/数据 RVA 与 TimeDateStamp 保持不变。
    constexpr auto min_image_size = 0x0B06D000ul;
    constexpr auto max_image_size = 0x0B200000ul;
    __try {
        const auto* dos = reinterpret_cast<const IMAGE_DOS_HEADER*>(base);
        if (dos->e_magic != IMAGE_DOS_SIGNATURE || dos->e_lfanew < 0x40 || dos->e_lfanew >= 0x1000) {
            return false;
        }
        const auto* pe = reinterpret_cast<const IMAGE_NT_HEADERS64*>(base + dos->e_lfanew);
        return pe->Signature == IMAGE_NT_SIGNATURE && pe->FileHeader.TimeDateStamp == timestamp &&
            pe->OptionalHeader.SizeOfImage >= min_image_size &&
            pe->OptionalHeader.SizeOfImage <= max_image_size;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return false;
    }
}

bool equal(Identity a, Identity b) {
    return a.ped == b.ped && a.inventory == b.inventory && a.storage == b.storage && a.id == b.id && a.handle == b.handle;
}

struct PlayerToken { std::uintptr_t player; std::uint32_t handle; };

PlayerToken player_token(std::uintptr_t base) {
    const auto player = *reinterpret_cast<const std::uintptr_t*>(base + player_root);
    return {player, player ? *reinterpret_cast<const std::uint32_t*>(player + 0x9C) : 0};
}

template<typename T>
bool read_game_value(std::uintptr_t address, T& value) {
    SIZE_T got = 0;
    return ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<const void*>(address),
        &value, sizeof(value), &got) && got == sizeof(value);
}

struct EntityPoolHeader {
    std::uintptr_t entries;
    std::uint32_t stride, count;
    std::uint8_t reserved[0x18];
    std::uintptr_t marks;
    std::uint32_t occupied_mask;
};
static_assert(offsetof(EntityPoolHeader, marks) == 0x28 && offsetof(EntityPoolHeader, occupied_mask) == 0x30);

std::uintptr_t valid_entity(std::uintptr_t base, std::uint32_t handle, unsigned kind, bool* retired = nullptr) {
    if (retired) *retired = false;
    if (((handle >> 17) & 0x1F) != kind) return 0;
    const auto pool_slot = base + entity_pools + kind * 8;
    std::uintptr_t pool = 0;
    EntityPoolHeader header{};
    const auto index = handle & 0x1FFFF;
    if (!read_game_value(pool_slot, pool) || !pool || !read_game_value(pool, header) ||
        !header.entries || !header.marks || !header.occupied_mask || index >= header.count ||
        header.count > 65536 || header.stride <= 0xA0) return 0;
    const auto mark_address = header.marks + std::uintptr_t(index) * sizeof(std::uint32_t);
    std::uint32_t mark = 0;
    if (!read_game_value(mark_address, mark)) return 0;
    if ((~mark & header.occupied_mask) != 0) {
        if (retired) {
            // 两次观察同一个完整实体池及其槽位，确定游戏占用掩码已清除。
            std::uintptr_t checked_pool = 0;
            EntityPoolHeader checked{};
            std::uint32_t checked_mark = 0;
            *retired = read_game_value(pool_slot, checked_pool) && checked_pool == pool &&
                read_game_value(pool, checked) && checked.entries == header.entries &&
                checked.marks == header.marks && checked.stride == header.stride &&
                checked.count == header.count && checked.occupied_mask == header.occupied_mask &&
                read_game_value(mark_address, checked_mark) && (~checked_mark & checked.occupied_mask) != 0;
        }
        return 0;
    }
    const auto entity = header.entries + std::uintptr_t(index) * header.stride;
    std::uint32_t actual = 0;
    if (!read_game_value(entity + 0x9C, actual)) return 0;
    if (actual == handle) return entity;
    if (retired) {
        *retired = ((actual >> 17) & 0x1F) == kind && (actual & 0x1FFFF) == index;
    }
    return 0;
}

std::uintptr_t valid_ped(std::uintptr_t base, std::uint32_t handle, bool* retired = nullptr) {
    return valid_entity(base, handle, 3, retired);
}

Identity owner(std::uintptr_t base, volatile int& stage) {
    using ResolveInventory = std::uintptr_t (*)(std::uint32_t);
    stage = 1;
    const auto token = player_token(base);
    const auto ped = valid_ped(base, token.handle);
    if (!ped) return {};
    stage = 2;
    // 与同构建给道具使用同一库存组件解析器。钱包 SDK 把此组件传给库存枚举。
    const auto inventory = checked_function<ResolveInventory>(base, inventory_from_handle)(token.handle);
    if (!inventory) return {};
    stage = 3;
    return {ped, inventory, *reinterpret_cast<const std::uint64_t*>(inventory + 0x10),
        *reinterpret_cast<const std::uint32_t*>(inventory + 0x0C), token.handle};
}

bool still_current(std::uintptr_t base, const Identity& expected) {
    const auto token = player_token(base);
    return token.handle == expected.handle && valid_ped(base, token.handle) == expected.ped &&
        *reinterpret_cast<const std::uint64_t*>(expected.inventory + 0x10) == expected.storage &&
        *reinterpret_cast<const std::uint32_t*>(expected.inventory + 0x0C) == expected.id;
}

bool ready(Identity identity) {
    return identity.ped && identity.inventory && identity.storage && ((identity.handle >> 17) & 0x1F) == 3;
}

Status scan_wallet(std::uintptr_t base, Wallet* out, std::uintptr_t* item, volatile int& stage) {
    const auto player = owner(base, stage);
    if (!ready(player)) return not_ready;
    stage = 4;
    if (!checked_function<Ready>(base, inventory_ready)(player.id, player.storage)) return not_ready;
    stage = 5;
    auto definition = checked_function<Definition>(base, currency_definition)(cash_currency);
    if (!definition) return not_ready;
    Scan scan{checked_function<Lookup>(base, lookup_item), 0, false};
    Callback callback{&scan, {}, collect, base + copy_payload, base + destroy_payload};
    stage = 6;
    checked_function<Visit>(base, visit_inventory)(player.inventory, definition, &callback);
    stage = 7;
    if (!still_current(base, player)) return changed;
    if (scan.ambiguous) { stage = 9; return not_ready; }
    if (!scan.item) { stage = 10; return not_ready; }

    auto type = *reinterpret_cast<const std::uintptr_t*>(scan.item + 0x38);
    if (!type || *reinterpret_cast<const std::uint32_t*>(type + 8) != cash_item) { stage = 11; return not_ready; }
    auto value = *reinterpret_cast<const std::int64_t*>(scan.item + 0x18);
    stage = 8;
    if (value < 0 || value > cash_read_ceiling || checked_function<Balance>(base, cash_getter)() != value) return changed;
    stage = 7;
    if (!still_current(base, player)) return changed;
    *out = {player, value};
    *item = scan.item;
    return ok;
}

struct CashWrite {
    std::uintptr_t base;
    Wallet wallet;
    std::uintptr_t item;
    std::int64_t amount_after;
    volatile bool attempted;
    bool written;
};

std::uint32_t apply_cash(void* payload, std::uintptr_t entry, std::uint32_t variant) {
    auto& write = **static_cast<CashWrite**>(payload);
    if (!entry) return 1;
    const auto list = *reinterpret_cast<const std::uintptr_t*>(entry + 8);
    const auto count = *reinterpret_cast<const std::uint16_t*>(entry + 16);
    if (!list || !count) return 1;
    const auto item = checked_function<Lookup>(write.base, lookup_item)(list, count, cash_item, variant);
    if (!item || item != write.item) return 1;
    if (write.attempted || !still_current(write.base, write.wallet.owner)) return 0;
    const auto type = *reinterpret_cast<const std::uintptr_t*>(item + 0x38);
    if (!type || *reinterpret_cast<const std::uint32_t*>(type + 8) != cash_item) return 0;
    auto* quantity = reinterpret_cast<volatile LONG64*>(item + 0x18);
    if (reinterpret_cast<std::uintptr_t>(quantity) % alignof(LONG64) != 0) return 0;
    write.attempted = true;
    // 在库存枚举交给回调本次对象的期间提交，且数量自快照以来必须保持一致。
    write.written = InterlockedCompareExchange64(quantity, write.amount_after, write.wallet.cash) == write.wallet.cash;
    return 0;
}

#pragma warning(push)
#pragma warning(disable : 4324)
struct alignas(16) WriteCallback {
    CashWrite* write;
    std::uintptr_t reserved[9];
    decltype(&apply_cash) invoke;
    std::uintptr_t copy, destroy;
};
#pragma warning(pop)
static_assert(sizeof(WriteCallback) == sizeof(Callback));
static_assert(offsetof(WriteCallback, invoke) == offsetof(Callback, invoke));

Status plan_amount(std::int64_t current, std::int64_t amount, std::int64_t* next) {
    if (amount != 100 && amount != 1000 && amount != 10000) return invalid_amount;
    if (current < 0 || current > cash_read_ceiling) return failed;
    if (current >= cash_write_limit || amount > cash_write_limit - current) return capped;
    *next = current + amount;
    return ok;
}
} // namespace

extern "C" unsigned mandy_v32_capabilities(std::uintptr_t base) noexcept {
    if (!checked_build(base)) return 0;
    struct Binding { std::uintptr_t rva; std::uint64_t digest; };
    constexpr Binding wallet[] = {
        {hud_update, 0xA1A44B72540540DAull}, {accounts_getter, 0xD70AB9932574150Cull},
        {stash_getter, 0x8EC1B604962E7DD1ull}, {cash_getter, 0xC4F6534D95FE6361ull},
        {total_getter, 0xC57521C5E0B79036ull}, {inventory_ready, 0x2E0AA2106AB734C7ull},
        {currency_definition, 0xAE46A9A6654406DAull}, {visit_inventory, 0xFB433A4CC2451213ull},
        {lookup_item, 0xDECFA576391B402Full}, {copy_payload, 0xBF70F62F9F305CAAull},
        {destroy_payload, 0xE6363F63D6C2210Aull},
        {inventory_from_handle, 0xD1454C1EABA2D3F8ull},
    };
    unsigned flags = 0;
    if (matches(base, infinite_clip, 32, 0x2FAF36A4875E9014ull) &&
        matches(base, player_ref, 32, 0x8128038485788DD0ull)) flags |= 2;
    for (const auto& binding : wallet) {
        if (!matches(base, binding.rva, 12, binding.digest)) return flags;
    }
    return flags | 1;
}

extern "C" int mandy_v32_wallet(std::uintptr_t base, Wallet* out, int* phase) noexcept {
    volatile int stage = 0;
    __try {
        std::uintptr_t item = 0;
        const auto result = scan_wallet(base, out, &item, stage);
        *phase = stage;
        return result;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return 100 + stage;
    }
}

extern "C" int mandy_v32_add_cash(std::uintptr_t base, const Wallet* expected,
                                  std::int64_t amount, Receipt* receipt) noexcept {
    CashWrite write{base, {}, 0, 0, false, false};
    volatile bool verified = false;
    volatile int stage = 0;
    __try {
        auto& current = write.wallet;
        const auto status = scan_wallet(base, &current, &write.item, stage);
        if (status != ok) return status;
        if (!equal(current.owner, expected->owner) || current.cash != expected->cash) return changed;
        auto& next = write.amount_after;
        const auto amount_status = plan_amount(current.cash, amount, &next);
        if (amount_status != ok) return amount_status;
        auto definition = checked_function<Definition>(base, currency_definition)(cash_currency);
        if (!definition || !still_current(base, current.owner)) return changed;

        *receipt = {current.cash, next};
        WriteCallback callback{&write, {}, apply_cash, base + copy_payload, base + destroy_payload};
        checked_function<Visit>(base, visit_inventory)(current.owner.inventory, definition, &callback);
        if (!write.written) return changed;
        if (!still_current(base, current.owner) || checked_function<Balance>(base, cash_getter)() != next) {
            return committed_unconfirmed;
        }
        verified = true;
        const auto total = checked_function<Balance>(base, total_getter)();
        const auto stash = checked_function<Balance>(base, stash_getter)();
        const auto accounts = checked_function<Balance>(base, accounts_getter)();
        if (!still_current(base, current.owner)) return committed_hud_pending;
        checked_function<Hud>(base, hud_update)(total, next, stash, accounts);
        return ok;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        if (verified) return committed_hud_pending;
        return write.attempted ? committed_unconfirmed : failed;
    }
}

extern "C" int mandy_v32_player_ref(std::uintptr_t base, EntityRef* player) noexcept {
    __try {
        const auto current = player_token(base);
        if (!current.player || !current.handle) return not_ready;
        checked_function<PlayerRef>(base, player_ref)(player);
        const auto after = player_token(base);
        if (!player->slots[0] || after.player != current.player || after.handle != current.handle ||
            !valid_ped(base, current.handle)) return not_ready;
        player->handle = current.handle;
        return ok;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return failed;
    }
}

extern "C" int mandy_v32_infinite_clip(std::uintptr_t base, const EntityRef* target, int enable) noexcept {
    __try {
        if (!valid_ped(base, target->handle)) return changed;
        if (enable && player_token(base).handle != target->handle) return changed;
        std::uint64_t args[]{target->slots[0], target->slots[1], enable ? 1ull : 0ull};
        std::uint64_t result[4]{};
        NativeCall call{args, result, 3};
        checked_function<Native>(base, infinite_clip)(&call);
        return ok;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return failed;
    }
}

extern "C" int mandy_v32_test_plan(std::int64_t current, std::int64_t amount, std::int64_t* next) noexcept {
    return plan_amount(current, amount, next);
}

namespace {
// 同一 PE 上按 ViceHook 1328ab43 的 native ID 核对 RVA。启动时只复核用到的入口。
struct GameEntry { std::uintptr_t rva; std::uint64_t digest; };
constexpr GameEntry frame_count{0x03E85700, 0x5B5762C26F50D77Bull};
constexpr GameEntry script_id{0x04468FF0, 0x99E8A280F41A6653ull};
constexpr GameEntry network_script{0x04C14CB0, 0x8CCEBA18512EA146ull};
constexpr GameEntry entity_exists{0x03C07510, 0x5E3B5D69CA7C4A49ull};
constexpr GameEntry current_vehicle{0x04BF5050, 0x16BF86AFCAAF96D6ull};
constexpr GameEntry in_vehicle{0x04BF5E90, 0x72ECF0EE586C81E5ull};
// 驾驶座使用原生的 -1 座位索引。该入口接收两槽载具引用和一个 i32，返回两槽角色引用。
constexpr GameEntry person_in_seat{0x04A85110, 0xC7C1CD20925E7909ull};
// 按车型读取座位数据，只使用同版本处理器和实现。
constexpr GameEntry model_seats{0x04A86CF0, 0x52B7901953DC12A9ull};
constexpr GameEntry model_seats_impl{0x05E8BE60, 0xE84D6463F344085Eull};
constexpr GameEntry entity_from_ref{0x007BA630, 0xF7A7C257A980F407ull};
constexpr GameEntry damage_component{0x052F71A0, 0xD2FAF0F6650E53E6ull};
constexpr GameEntry can_be_damaged{0x03C09B60, 0x7735B01A237AC774ull};
constexpr GameEntry set_invincible{0x03C14370, 0x7B2C817BCEF98B31ull};
constexpr GameEntry damage_get_or_create{0x0157B710, 0x9D2E7A0B8F1014B0ull};
constexpr GameEntry create_damage_component{0x014906F0, 0x36A93793CD56978Full};
// 17EEABE3B407ECE5 切换独立的车身可见伤害位。
constexpr GameEntry set_vehicle_visible_damage{0x04A92270, 0x87D1CE10FCE40E0Cull};
constexpr GameEntry set_vehicle_visible_damage_impl{0x04A9EB50, 0xDB162D772EF571C4ull};
constexpr GameEntry set_vehicle_component_flag{0x01B2C4A0, 0xE2C6DCC2C2158115ull};
constexpr GameEntry write_vehicle_component_flag{0x01B2C570, 0x72D0CD44B5BF0E16ull};
constexpr GameEntry visible_damage_vehicle_from_ref{0x00D35050, 0x8942C5D3783B5580ull};
constexpr GameEntry vehicle_body_component{0x05049640, 0x5CAC67B9E371BB84ull};
// VISE 的 Xbox 1.0.2.1 车辆部件接口，已与原始 PE 及 Darner 映像核对。
// Xbox 1.0.2.1 体能与专注接口，摘要核对原始 PE 和 Darner 映像。
constexpr GameEntry local_player_index{0x04501320, 0xE53CC82701C337DAull};
constexpr GameEntry local_player_playing{0x04503310, 0xE570214182ABE393ull};
constexpr GameEntry gameplay_camera_active{0x03CD4260, 0x5063C0EFFFC50726ull};
constexpr GameEntry restore_ped_stamina{0x04BD54C0, 0x6EE4D980E80B5E3Eull};
constexpr GameEntry focus_enabled{0x04503960, 0xDEEDF81932A6A13Full};
constexpr GameEntry focus_active{0x045038E0, 0x514D365826CF58B0ull};
constexpr GameEntry charge_focus{0x044FCBF0, 0x54407EA0F88355B7ull};
constexpr GameEntry read_tracker_slot{0x04A82780, 0xF8771881B41F4EF5ull};
constexpr GameEntry fitted_vehicle_parts{0x04A844F0, 0x1D661F4A31D3A555ull};
constexpr GameEntry remove_vehicle_part{0x04A8CF40, 0x8EF8E071CEA5CD80ull};
constexpr std::uint32_t tracker_slot = 0x8C570222u;
constexpr GameEntry repair_vehicle{0x04A93300, 0x02692A3318E78B5Aull};
constexpr GameEntry set_body{0x04A91FD0, 0xB65B2C0F7037BABDull};
constexpr GameEntry set_engine{0x04A93100, 0xF58A2A6174E13BEBull};
constexpr GameEntry set_tank{0x04A94170, 0xEAF0662F16C19222ull};
constexpr GameEntry get_body{0x04A86150, 0xDE26B3BC339FC700ull};
constexpr GameEntry get_engine{0x04A865D0, 0xBA074F240F40FF4Bull};
constexpr GameEntry get_tank{0x04A87020, 0x5F7027A49C8DA04Bull};
constexpr GameEntry vehicle_density{0x04A92990, 0x12C3B0CDD3856B64ull};
constexpr GameEntry ambient_vehicle_density{0x04A90FD0, 0x027D6323136A8DA7ull};
constexpr GameEntry parked_density{0x04A908C0, 0xAFC5EE5EF215E344ull};
constexpr GameEntry ped_density{0x04BD8960, 0x8ADACFA994C7ADD3ull};
constexpr GameEntry scenario_density{0x04BDB5E0, 0x4E2CE80D3C9BCC14ull};
constexpr GameEntry lookup_loadout{0x011CF810, 0x127576CB5188FC31ull};
constexpr GameEntry give_collection{0x04A87EA0, 0x54032676FBA3A3D9ull};
// B97496400434A90C 切换角色的备弹标志。读取按同构建 getter 的字节运算复现。
constexpr GameEntry set_reserve{0x04A90BD0, 0x8E2FFD357214DC87ull};
constexpr GameEntry reserve_component{inventory_from_handle, 0x0CBFCDF8849A8BB5ull};
constexpr GameEntry reserve_getter{0x014F2070, 0x4E9971EA33E46A5Cull};
// A95AB1D54ED7C88F 切换角色是否允许进入布娃娃状态。
constexpr GameEntry set_can_ragdoll{0x04BD83B0, 0x9FE8482FCED60303ull};
constexpr GameEntry ragdoll_component{0x050F21C0, 0x954CFFD5253F2D67ull};
constexpr GameEntry ragdoll_transition{0x04BE1B40, 0xD86CFDB3E04BC9D0ull};
constexpr GameEntry ragdoll_set_mode{0x01FD8600, 0xEFF7E862B5DF9936ull};
constexpr GameEntry ragdoll_write_mode{0x00EC7D40, 0x15ED6621DE160C60ull};
static_assert(set_reserve.rva != infinite_clip);
constexpr std::uintptr_t reserve_store_offset = 0x190;
constexpr std::uintptr_t reserve_store_vtable = 0x06396D00;
constexpr std::uintptr_t reserve_flag_offset = 0x2BC;
constexpr std::uint8_t ped_toggle_restore_limit = 3;
constexpr ULONGLONG ped_toggle_restore_interval_ms = 250;

// ViceHook 1328ab43 的四套预设顺序与调用理由。值为同构建的 JOAAT。
constexpr std::uint32_t weapon_presets[]{0xFCAFBFAA, 0x8FC3EC57, 0x487FAADF, 0xDCEF21B9};
constexpr std::uint32_t loadout_reason = 0x066532DD;  // joaat("loadout")

enum Feature : std::uint8_t {
    presets, no_ragdoll, repair, vehicle_god, vehicle_power, waypoint, noclip,
    traffic, pedestrians, weapon_by_name, refill, infinite_reserve, remove_tracker,
    unlimited_stamina, unlimited_focus, buckme, vehicle_complete, unlimited_nitrous, auto_drive,
    manual_weather, lock_doors, lock_accessories, physique, player_god, never_wanted, short_teleport, feature_count
};
using Cell = std::uint64_t;
struct GameRef {
    Cell a, b;
    constexpr bool empty() const { return !a && !b; }
};
struct ToggleTarget {
    GameRef ref;
    std::uintptr_t entity;
    std::uintptr_t component;
    std::uint32_t handle;

    bool same(const ToggleTarget& other) const {
        return entity == other.entity && component == other.component && handle == other.handle &&
            ref.a == other.ref.a && ref.b == other.ref.b;
    }
};
enum class ToggleRead : std::uint8_t { gone, unreadable, transitioning, off, on };
enum class ToggleWrite : std::uint8_t { failed, unchanged, written };
enum class TogglePhase : std::uint8_t { idle, enabling, active, restoring };
struct ToggleState {
    ToggleTarget target{};
    TogglePhase phase{};
    bool blocked{};
    bool saw_transition{};
    std::uint8_t restore_attempts{};
    ULONGLONG next_restore{};

    bool tracked() const { return phase != TogglePhase::idle; }
};
struct Vm {
    Cell* args;
    Cell* result;
    std::int32_t argc;
    std::int32_t result_count;
};
struct Position { float x, y, z; };
struct Action {
    std::uintptr_t player;
    std::uintptr_t ped;
    ULONGLONG expires;
    std::uint32_t handle;
    Position position;
    std::uint32_t kind;
    std::uint32_t preset;
    std::uintptr_t tracker_entity;
    std::uint32_t tracker_handle;
};
struct LoadoutHeader {
    std::uint32_t id;
    std::uintptr_t entries;
    std::uint16_t count;
};
struct ResourceRefill {
    ULONGLONG next{};
    std::uint8_t status{};
};

struct BuckMePayment {
    Identity owner{};
    std::uintptr_t query{};
    ULONGLONG request{};
    std::int64_t before{}, credited{};
};

struct VehicleBreakProtection {
    ToggleTarget target{};
    std::uint8_t original{};
    ULONGLONG next_restore{};
};

struct VehicleBodyProtection {
    ToggleTarget target{};
    std::uint32_t original{};
    std::uint32_t changed{};
    ULONGLONG next_restore{};

    bool tracked() const { return changed != 0; }
};

struct ScriptState {
    std::uintptr_t base;
    std::uint32_t capabilities;
    std::uint32_t frame;
    bool disabled;
    bool ammo_lock_unresolved;
    bool vehicle_body_requested;
    bool vehicle_body_available;
    bool vehicle_seats_available;
    bool police_absolve_available;
    std::uint32_t vehicle_body_flags;
    ToggleState reserve;
    ToggleState ragdoll;
    ToggleState vehicle_invulnerability;
    VehicleBodyProtection vehicle_body;
    std::uint32_t ammo_tls_displacement{};
    ToggleTarget power_target{};
    bool power_restore_fault{};
    ToggleTarget tracker_target{};
    ULONGLONG tracker_observed{};
    ResourceRefill stamina_refill{};
    ResourceRefill focus_refill{};
    BuckMePayment buckme_payment{};
    ULONGLONG buckme_observe_at{};
    Identity buckme_observed_owner{};
    std::uintptr_t buckme_observed_query{};
    VehicleBreakProtection vehicle_breaks{};
};
struct ScriptOutput {
    std::uint8_t settings[feature_count];
    int action;
    int progress;
    std::uint32_t capabilities;
    std::uint32_t tracked_toggles;
    std::uint32_t drive_trace;
    std::int64_t checking, checking_room, credited;
};
static_assert(sizeof(Action) == 64 && offsetof(Action, handle) == 24 && offsetof(Action, kind) == 40 &&
    offsetof(Action, tracker_entity) == 48 && offsetof(Action, tracker_handle) == 56);
static_assert(waypoint == 5 && never_wanted == 24 && short_teleport == 25 && feature_count == 26);
static_assert(offsetof(LoadoutHeader, entries) == 8 && offsetof(LoadoutHeader, count) == 16);
static_assert(sizeof(Vm) == 24 && offsetof(Vm, result_count) == 20);
static_assert(sizeof(ScriptOutput) == 72 && offsetof(ScriptOutput, capabilities) == 36 &&
    offsetof(ScriptOutput, tracked_toggles) == 40 && offsetof(ScriptOutput, drive_trace) == 44 &&
    offsetof(ScriptOutput, checking) == 48);
static_assert(sizeof(GameRef) == 16);

ScriptState script{};

constexpr std::uint32_t mask(Feature feature) { return 1u << feature; }

bool noclip_tracked();
bool drive_tracked();
std::uint32_t scene_v22_tracked();
namespace wanted_local { bool tracked(); }

bool vehicle_god_tracked() {
    return script.vehicle_invulnerability.tracked() || script.vehicle_body.tracked();
}

std::uint32_t tracked_toggles() {
    return scene_v22_tracked() | (script.power_target.entity && !script.power_restore_fault && !script.ammo_lock_unresolved ? mask(vehicle_power) : 0) |
           (wanted_local::tracked() ? mask(never_wanted) : 0) |
           (script.reserve.tracked() ? mask(infinite_reserve) : 0) |
           (script.ragdoll.tracked() ? mask(no_ragdoll) : 0) |
           (noclip_tracked() ? mask(noclip) : 0) |
           (drive_tracked() && !script.ammo_lock_unresolved ? mask(auto_drive) : 0) |
           (vehicle_god_tracked() && !script.ammo_lock_unresolved ? mask(vehicle_god) : 0) |
           (script.vehicle_breaks.target.entity && !script.ammo_lock_unresolved ? mask(vehicle_complete) : 0);
}

constexpr std::uint32_t preset_id(std::uint32_t index) {
    return index < sizeof(weapon_presets) / sizeof(weapon_presets[0]) ? weapon_presets[index] : 0;
}

constexpr std::uint32_t action_mask(std::uint32_t kind, std::uint32_t preset) {
    if (kind == repair && preset == 0) return mask(repair);
    if (kind == refill && preset == 0) return mask(refill);
    if (kind == remove_tracker && preset == 0) return mask(remove_tracker);
    if (kind == waypoint && preset == 0) return mask(waypoint);
    if (kind == short_teleport && preset >= 1 && preset <= 3) return mask(short_teleport);
    if (kind == presets && preset_id(preset) != 0) return mask(presets);
    if (kind == buckme && (preset == 1000 || preset == 10000 || preset == 50000 ||
                         preset == 100000 || preset == 150000)) return mask(buckme);
    if (kind == auto_drive && !preset) return mask(auto_drive);
    if (kind == manual_weather && preset <= 6) return mask(manual_weather);
    return 0;
}

bool supported(std::uintptr_t base, std::initializer_list<GameEntry> entries) {
    for (auto entry : entries) {
        if (!matches(base, entry.rva, 32, entry.digest)) return false;
    }
    return true;
}

template <typename R = Cell, typename... Args>
R vm(std::uintptr_t base, GameEntry entry, Args... args) {
    Cell input[]{Cell(args)..., 0};
    Cell output[4]{};
    Vm block{input, output, sizeof...(args), 4};
    checked_function<void (*)(Vm*)>(base, entry.rva)(&block);
    static_assert(sizeof(R) <= 2 * sizeof(Cell));
    R result{};
    // 通过复制读取两槽向量或实体，避免未对齐和别名访问。
    std::memcpy(&result, output, sizeof(R));
    return result;
}

// AMMO 的引擎包装器只在正常退出时释放同一递归锁。异常时仅归还本次确认增持的一层。
constexpr std::uintptr_t vm_lock_rva = 0x0AAD44E0;
constexpr GameEntry vm_lock_enter{0x00004B40, 0x1C93FE0A9437CE19ull};
constexpr GameEntry vm_lock_leave{0x04D9DAB0, 0x3D5FB45E89B957C9ull};

bool ammo_tls_offset(std::uintptr_t base, std::uint64_t signature, std::uint32_t& offset) {
    // Darner f3840d73 的 tls.rs 将这条 RAX 指令替换为 CALL rel32 和四字节 NOP。
    constexpr std::size_t tls_load_at = 0x12;
    constexpr std::uint8_t load[]{0x65, 0x48, 0x8B, 0x04, 0x25, 0x58, 0x00, 0x00, 0x00};
    constexpr std::uint8_t padding[]{0x0F, 0x1F, 0x40, 0x00};
    constexpr std::uint8_t lea[]{0x48, 0x8D, 0x80};
    std::uint8_t window[32]{};
    if (!base || base > UINTPTR_MAX - vm_lock_enter.rva - sizeof(window)) return false;
    const auto entry = base + vm_lock_enter.rva;
    if (!read_game_value(entry, window)) return false;
    auto* const instruction = window + tls_load_at;
    if (std::memcmp(instruction, load, sizeof(load)) == 0) {
        if (fnv1a(window, sizeof(window)) != signature) return false;
        offset = 0;
        return true;
    }
    if (instruction[0] != 0xE8 || std::memcmp(instruction + 5, padding, sizeof(padding)) != 0) return false;
    std::int32_t rel = 0;
    std::memcpy(&rel, instruction + 1, sizeof(rel));
    std::memcpy(instruction, load, sizeof(load));
    if (fnv1a(window, sizeof(window)) != signature) return false;

    const auto next_ip = entry + tls_load_at + 5;
    const auto distance = static_cast<std::uintptr_t>(rel < 0 ? -std::int64_t(rel) : rel);
    if (rel < 0 ? distance > next_ip : distance > UINTPTR_MAX - next_ip) return false;
    const auto target = rel < 0 ? next_ip - distance : next_ip + distance;
    std::uint8_t thunk[sizeof(load) + sizeof(lea) + sizeof(std::int32_t) + 1]{};
    if (!target || target > UINTPTR_MAX - sizeof(thunk) || !read_game_value(target, thunk) ||
        std::memcmp(thunk, load, sizeof(load)) != 0 || std::memcmp(thunk + sizeof(load), lea, sizeof(lea)) != 0 ||
        thunk[sizeof(thunk) - 1] != 0xC3) return false;
    std::int32_t displacement = 0;
    std::memcpy(&displacement, thunk + sizeof(load) + sizeof(lea), sizeof(displacement));
    if (displacement <= 0 || displacement % static_cast<std::int32_t>(sizeof(std::uintptr_t)) != 0) return false;
    offset = static_cast<std::uint32_t>(displacement);
    return true;
}

constexpr bool can_return_ammo_lock(std::uint32_t thread, std::uint32_t owner,
                                    std::uint32_t previous, std::uint32_t current) {
    return thread != UINT32_MAX && thread == owner && previous < UINT32_MAX && current == previous + 1;
}

static_assert(can_return_ammo_lock(7, 7, 0, 1));
static_assert(can_return_ammo_lock(7, 7, 3, 4));
static_assert(!can_return_ammo_lock(7, 9, 0, 1));
static_assert(!can_return_ammo_lock(7, 7, 3, 3));
static_assert(!can_return_ammo_lock(7, 7, 3, 5));

std::uint32_t ammo_lock_owner(std::uintptr_t lock) {
    return static_cast<std::uint32_t>(*reinterpret_cast<const volatile std::uint64_t*>(lock) >> 32);
}

std::uint32_t ammo_lock_depth(std::uintptr_t lock) {
    return *reinterpret_cast<const volatile std::uint32_t*>(lock + 0x10);
}

std::uint32_t ammo_thread_id_at(std::uintptr_t tls, std::uint32_t displacement) {
    constexpr std::uintptr_t owner_at = 0x1454;
    std::uintptr_t slot = 0;
    std::uint32_t owner = UINT32_MAX;
    if (!tls || tls > UINTPTR_MAX - displacement || !read_game_value(tls + displacement, slot) ||
        !slot || slot > UINTPTR_MAX - owner_at || !read_game_value(slot + owner_at, owner)) return UINT32_MAX;
    return owner;
}

std::uint32_t ammo_thread_id() {
    const auto owner = ammo_thread_id_at(__readgsqword(0x58), script.ammo_tls_displacement);
    // 游戏锁用同一个 Win32 线程 ID 初始化 owner；不使用失配或尚未初始化的槽。
    return owner == GetCurrentThreadId() ? owner : UINT32_MAX;
}

bool ammo_lock_usable() { return !script.ammo_lock_unresolved; }

void mark_ammo_lock_unresolved() {
    script.ammo_lock_unresolved = true;
    OutputDebugStringW(L"MandyMenu C5: native lock depth could not be restored");
}

template <typename R = Cell, typename... Args>
R guarded_ammo_vm(std::uintptr_t base, GameEntry entry, Args... args) {
    const auto thread = ammo_thread_id();
    if (thread == UINT32_MAX || script.ammo_lock_unresolved) {
        RaiseException(0xE04D3501u, EXCEPTION_NONCONTINUABLE, 0, nullptr);
    }

    const auto lock = base + vm_lock_rva;
    const auto initial_depth = ammo_lock_owner(lock) == thread ? ammo_lock_depth(lock) : 0;
    __try {
        return vm<R>(base, entry, args...);
    } __finally {
        if (AbnormalTermination()) {
            const auto owner = ammo_lock_owner(lock);
            const auto depth = owner == thread ? ammo_lock_depth(lock) : 0;
            if (can_return_ammo_lock(thread, owner, initial_depth, depth)) {
                checked_function<void (*)(std::uintptr_t)>(base, vm_lock_leave.rva)(lock);
            } else if (depth != initial_depth || (owner == thread && depth == 0)) {
                mark_ammo_lock_unresolved();
            }
        }
    }
}

template <typename Operation>
auto with_ammo_lock(std::uintptr_t base, const Operation& operation) -> decltype(operation()) {
    const auto thread = ammo_thread_id();
    if (thread == UINT32_MAX || !ammo_lock_usable()) {
        RaiseException(0xE04D3501u, EXCEPTION_NONCONTINUABLE, 0, nullptr);
    }
    const auto lock = base + vm_lock_rva;
    const auto initial_depth = ammo_lock_owner(lock) == thread ? ammo_lock_depth(lock) : 0;
    volatile bool entered = false;
    __try {
        checked_function<void (*)(std::uintptr_t)>(base, vm_lock_enter.rva)(lock);
        entered = true;
        return operation();
    } __finally {
        const auto owner = ammo_lock_owner(lock);
        const auto depth = owner == thread ? ammo_lock_depth(lock) : 0;
        if (can_return_ammo_lock(thread, owner, initial_depth, depth)) {
            checked_function<void (*)(std::uintptr_t)>(base, vm_lock_leave.rva)(lock);
        } else if (entered || depth != initial_depth || (owner == thread && depth == 0)) {
            mark_ammo_lock_unresolved();
        }
    }
}

Cell cell(float number) {
    std::uint32_t bits;
    std::memcpy(&bits, &number, sizeof(bits));
    return bits;
}

bool exists(std::uintptr_t base, GameRef ref) {
    return !ref.empty() && vm<std::uint8_t>(base, entity_exists, ref.a, ref.b);
}

bool ammo_entity_exists(std::uintptr_t base, GameRef ref) {
    return !ref.empty() && guarded_ammo_vm<std::uint8_t>(base, entity_exists, ref.a, ref.b);
}

GameRef player(std::uintptr_t base) {
    EntityRef current{};
    if (mandy_v32_player_ref(base, &current) != ok) return {};
    return {current.slots[0], current.slots[1]};
}

GameRef vehicle(std::uintptr_t base, GameRef ped) {
    if (ped.empty() || !vm<std::uint8_t>(base, in_vehicle, ped.a, ped.b, 0, 0, 0)) return {};
    const auto found = vm<GameRef>(base, current_vehicle, ped.a, ped.b, 0);
    return exists(base, found) ? found : GameRef{};
}

enum V34Status : int {
    applied_v34, unavailable_v34, not_ready_v34, unconfirmed_v34, pending_v34,
    waypoint_no_landing_v34 = 6, waypoint_changed_v34, waypoint_on_foot_v34, waypoint_noclip_v34,
    tracker_absent_v34 = 10, focus_locked_v34, account_full_v34, account_closed_v34, account_partial_v34,
    nitrous_missing_v34, drive_ground_only_v34, drive_no_marker_v34, drive_no_road_v34,
    drive_running_v34, drive_takeover_v34, drive_arrived_v34, drive_stopped_v34,
    travel_passenger_v34, travel_ground_only_v34, travel_drive_busy_v34,
};
static_assert(travel_passenger_v34 == 23 && travel_ground_only_v34 == 24 && travel_drive_busy_v34 == 25);

#include "gameplay_ammo_refill.hpp"

bool game_foreground() {
    DWORD process = 0;
    GetWindowThreadProcessId(GetForegroundWindow(), &process);
    return process == GetCurrentProcessId();
}

constexpr std::uint8_t rotate_byte(std::uint8_t byte, unsigned bits) {
    return static_cast<std::uint8_t>((static_cast<unsigned>(byte) << bits) | (byte >> (8 - bits)));
}

constexpr bool reserve_flag(std::uint8_t encoded, std::uint8_t key_byte) {
    const auto key = rotate_byte(key_byte, 1);
    const auto value = rotate_byte(rotate_byte(static_cast<std::uint8_t>(encoded ^ key), 4), 5u + (key & 3u));
    return (value & 1u) == 0;
}

std::uintptr_t reserve_store(std::uintptr_t base, std::uint32_t handle) {
    const auto component = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, reserve_component.rva)(handle);
    if (!component || component > UINTPTR_MAX - reserve_store_offset - reserve_flag_offset - 1) return 0;
    return component + reserve_store_offset;
}

constexpr ToggleRead read_ragdoll_mode(std::uint32_t value) {
    // 只有正常资格模式 2 和禁用模式 0 可用原生布尔值往返。
    switch (value & 0xFu) {
    case 0: return ToggleRead::on;
    case 2: return ToggleRead::off;
    default: return ToggleRead::transitioning;
    }
}

std::uintptr_t find_ragdoll_component(std::uintptr_t base, std::uint32_t handle) {
    return checked_function<std::uintptr_t (*)(std::uint32_t)>(base, ragdoll_component.rva)(handle);
}

ToggleRead read_ragdoll(std::uintptr_t, const ToggleTarget& target) {
    constexpr std::uintptr_t owner_offset = 8;
    constexpr std::uintptr_t mode_offset = 0x4AC;
    std::uintptr_t owner = 0;
    std::uint32_t mode = 0;
    if (target.component > UINTPTR_MAX - mode_offset - sizeof(mode) ||
        !read_game_value(target.component + owner_offset, owner) || (owner & ~std::uintptr_t(0xF)) != target.entity ||
        !read_game_value(target.component + mode_offset, mode)) return ToggleRead::unreadable;
    return read_ragdoll_mode(mode);
}

ToggleRead read_reserve(std::uintptr_t base, const ToggleTarget& target) {
    std::uintptr_t vtable = 0;
    std::uint8_t flag[2]{};
    if (!read_game_value(target.component, vtable) || vtable != base + reserve_store_vtable ||
        !read_game_value(target.component + reserve_flag_offset, flag)) return ToggleRead::unreadable;
    return reserve_flag(flag[0], flag[1]) ? ToggleRead::on : ToggleRead::off;
}

struct PedToggleBinding {
    Feature feature;
    GameEntry setter;
    bool argument_when_on;
    std::uintptr_t (*resolve)(std::uintptr_t, std::uint32_t);
    ToggleRead (*read)(std::uintptr_t, const ToggleTarget&);
};
constexpr PedToggleBinding reserve_toggle{infinite_reserve, set_reserve, true, reserve_store, read_reserve};
constexpr PedToggleBinding ragdoll_toggle{no_ragdoll, set_can_ragdoll, false, find_ragdoll_component, read_ragdoll};
static_assert(reserve_toggle.argument_when_on && !ragdoll_toggle.argument_when_on);

ToggleTarget current_ped_toggle_target(std::uintptr_t base, const PedToggleBinding& binding) {
    EntityRef ref{};
    if (mandy_v32_player_ref(base, &ref) != ok) return {};
    const auto ped = valid_ped(base, ref.handle);
    if (!ped) return {};
    return {{ref.slots[0], ref.slots[1]}, ped, binding.resolve(base, ref.handle), ref.handle};
}

ToggleRead read_ped_toggle(std::uintptr_t base, const PedToggleBinding& binding, const ToggleTarget& target) {
    bool retired = false;
    const auto ped = valid_ped(base, target.handle, &retired);
    if (retired || (ped && ped != target.entity)) return ToggleRead::gone;
    if (!ped) return ToggleRead::unreadable;
    if (!target.component || !ammo_entity_exists(base, target.ref) ||
        binding.resolve(base, target.handle) != target.component) {
        return ToggleRead::unreadable;
    }
    return binding.read(base, target);
}

ToggleWrite write_ped_toggle(std::uintptr_t base, const PedToggleBinding& binding, const ToggleTarget& target,
                               bool enabled) {
    if (enabled && (!game_foreground() || player_token(base).handle != target.handle)) return ToggleWrite::failed;
    const auto state = read_ped_toggle(base, binding, target);
    if (state != ToggleRead::off && state != ToggleRead::on) return ToggleWrite::failed;
    if ((state == ToggleRead::on) == enabled) return ToggleWrite::unchanged;
    const auto argument = enabled ? binding.argument_when_on : !binding.argument_when_on;
    guarded_ammo_vm(base, binding.setter, target.ref.a, target.ref.b, argument ? 1u : 0u);
    return ToggleWrite::written;
}

template<typename Read, typename Write>
V34Status reconcile_toggle(ToggleState& state, bool desired, const ToggleTarget& current,
                           ULONGLONG now, const Read& read, const Write& write, bool requires_component = true) {
    if (state.tracked()) {
        const auto observed = read(state.target);
        const bool unchanged = desired && current.same(state.target);
        if (state.phase == TogglePhase::active && unchanged && observed == ToggleRead::on) {
            state.saw_transition = false;
            return applied_v34;
        }
        if (observed == ToggleRead::transitioning || observed == ToggleRead::unreadable) {
            if (observed == ToggleRead::transitioning && state.phase == TogglePhase::active && unchanged)
                state.saw_transition = true;
            return state.phase == TogglePhase::active ? pending_v34 : unconfirmed_v34;
        }
        if (observed == ToggleRead::on) {
            // 每次恢复前都读回同代角色的标志。遇到故障也计次，避免重复派发。
            if (state.restore_attempts >= ped_toggle_restore_limit || now < state.next_restore) return unconfirmed_v34;
            state.phase = TogglePhase::restoring;
            ++state.restore_attempts;
            state.next_restore = now + ped_toggle_restore_interval_ms;
            if (write(state.target, false) == ToggleWrite::failed || read(state.target) != ToggleRead::off)
                return unconfirmed_v34;
        } else if (unchanged && observed == ToggleRead::off) {
            // 只有同代角色经历已观察的物理过渡后，才允许重新应用一次。
            state.blocked = state.blocked || !state.saw_transition;
        }
        const bool blocked = state.blocked;
        state = {};
        state.blocked = blocked && desired;
        if (desired) return blocked ? unconfirmed_v34 : pending_v34;
    }
    if (!desired) {
        state.blocked = false;
        return applied_v34;
    }
    if (state.blocked) return unconfirmed_v34;
    if (!current.entity || (requires_component && !current.component)) return not_ready_v34;
    const auto original = read(current);
    // 已由游戏开启的标志不归菜单所有，关闭菜单开关时保留原值。
    if (original == ToggleRead::on) return applied_v34;
    if (original != ToggleRead::off) return not_ready_v34;
    state.target = current;
    state.phase = TogglePhase::enabling;
    const auto result = write(current, true);
    if (result == ToggleWrite::unchanged) {
        state = {};
        return applied_v34;
    }
    if (result == ToggleWrite::failed) {
        state = {};
        return not_ready_v34;
    }
    if (read(state.target) != ToggleRead::on) {
        state.blocked = true;
        return unconfirmed_v34;
    }
    state.phase = TogglePhase::active;
    return applied_v34;
}

V34Status ped_toggle_frame(std::uintptr_t base, const PedToggleBinding& binding, ToggleState& state, bool desired) {
    __try {
        if (!desired && !state.tracked()) {
            state.blocked = false;
            return applied_v34;
        }
        return with_ammo_lock(base, [&] {
            const auto current = desired ? current_ped_toggle_target(base, binding) : ToggleTarget{};
            return reconcile_toggle(state, desired, current, GetTickCount64(),
                [&](const ToggleTarget& target) { return read_ped_toggle(base, binding, target); },
                [&](const ToggleTarget& target, bool enabled) { return write_ped_toggle(base, binding, target, enabled); });
        });
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        state.blocked = true;
        script.capabilities &= ~mask(binding.feature);
        return unconfirmed_v34;
    }
}

constexpr unsigned vehicle_kind = 2;
constexpr std::uint32_t invincible_flag = 0x10;
constexpr std::uint32_t visible_damage_flag = 0x02;
constexpr std::uint32_t disable_engine_fire_flag = 1u << 9;
constexpr std::uint32_t disable_tank_fire_flag = 1u << 12;
constexpr std::uint32_t strong_vehicle_flag = 1u << 20;
constexpr std::uint32_t unbreakable_lights_flag = 1u << 21;
constexpr std::uint32_t vehicle_fire_flags = disable_engine_fire_flag | disable_tank_fire_flag;
constexpr std::uintptr_t vehicle_body_flags_offset = 0x10;
constexpr auto vehicle_component_table = 0x0ABBF3B0u + vehicle_kind * 0x238u;

std::uint32_t supported_vehicle_body_flags(std::uintptr_t base) {
    // 校验原生实现中对应的位编号、子类条件和已有组件的写入位置。
    if (!supported(base, {set_vehicle_visible_damage, set_vehicle_visible_damage_impl, set_vehicle_component_flag,
                          write_vehicle_component_flag, visible_damage_vehicle_from_ref, vehicle_body_component,
                          {0x04A9EB7C, 0x97F94A0FE641F53Full}, {0x01B2C586, 0x5E171F4BE4A26B9Aull}})) return 0;
    auto flags = visible_damage_flag;
    if (supported(base, {{0x04A949EA, 0x85FE48D79230EA8Full}, {0x01B2C470, 0x8E0743F6E5B4FEC5ull}}))
        flags |= strong_vehicle_flag;
    if (supported(base, {{0x04A9374A, 0x7E429C3523258F55ull}, {0x04A9D4BC, 0x940026BC3322A4F9ull}}))
        flags |= unbreakable_lights_flag;
    if (supported(base, {{0x04A8089A, 0x2E81EF32282B05E5ull}, {0x04AB6EBC, 0x028348DDD7A81BEFull},
                         {0x04AB6ED2, 0x52F681C0D7CA32BEull}})) flags |= disable_engine_fire_flag;
    if (supported(base, {{0x04A8095A, 0x74C7D032FBE4203Eull}, {0x04AB6DFC, 0xB3756908F4EE1FB0ull},
                         {0x04AB6E12, 0x09B4B440F57A3ED0ull}})) flags |= disable_tank_fire_flag;
    return flags;
}

std::uintptr_t resolve_entity_ref(std::uintptr_t base, const GameRef& ref) {
    return ref.empty() ? 0 :
        checked_function<std::uintptr_t (*)(const GameRef*)>(base, entity_from_ref.rva)(&ref);
}

std::uintptr_t resolve_damage_component(std::uintptr_t base, std::uint32_t handle) {
    return checked_function<std::uintptr_t (*)(std::uint32_t)>(base, damage_component.rva)(handle);
}

std::uintptr_t resolve_vehicle_body_component(std::uintptr_t base, std::uint32_t handle) {
    return checked_function<std::uintptr_t (*)(std::uint32_t)>(base, vehicle_body_component.rva)(handle);
}

bool empty_vehicle_damage_slot(std::uintptr_t base, std::uint32_t handle) {
    // 同构建 14157B710 将 FFFF 解释为未分配，开启无敌时通过本类的工厂创建组件。
    std::uint32_t width = 0;
    std::uint8_t slot = 0;
    std::uintptr_t entries = 0, factories = 0, factory = 0, vtable = 0, create = 0;
    std::uint16_t index = 0;
    const auto layout = base + vehicle_component_table;
    return read_game_value(layout + 0x14, width) && read_game_value(layout + 0x4F, slot) &&
        slot != UINT8_MAX && slot < width && read_game_value(layout + 0x20, entries) && entries &&
        read_game_value(entries + 2 * (std::uintptr_t(width) * (handle & 0x1FFFFu) + slot), index) &&
        index == UINT16_MAX && read_game_value(layout + 8, factories) && factories &&
        read_game_value(factories + 8 * slot, factory) && factory && read_game_value(factory, vtable) && vtable &&
        read_game_value(vtable + 8, create) && create == base + create_damage_component.rva;
}

constexpr bool actual_driver(GameRef player_entity, GameRef occupant) {
    return !player_entity.empty() && player_entity.a == occupant.a && player_entity.b == occupant.b;
}

using VehicleComponentResolver = std::uintptr_t (*)(std::uintptr_t, std::uint32_t);

ToggleTarget current_driver_vehicle(std::uintptr_t base, VehicleComponentResolver resolve = resolve_damage_component) {
    const auto ped = player(base);
    if (ped.empty() || !guarded_ammo_vm<std::uint8_t>(base, in_vehicle, ped.a, ped.b, 0, 0, 0)) return {};
    const auto car = guarded_ammo_vm<GameRef>(base, current_vehicle, ped.a, ped.b, 0);
    if (car.empty()) return {};
    const auto driver = guarded_ammo_vm<GameRef>(base, person_in_seat, car.a, car.b, std::int32_t{-1});
    if (!actual_driver(ped, driver)) return {};

    const auto entity = resolve_entity_ref(base, car);
    std::uint8_t kind = 0;
    std::uint32_t handle = 0;
    if (!entity || !read_game_value(entity + 0x30, kind) || kind != vehicle_kind ||
        !read_game_value(entity + 0x9C, handle) || valid_entity(base, handle, vehicle_kind) != entity) return {};
    return {car, entity, resolve ? resolve(base, handle) : 0, handle};
}

constexpr ToggleRead read_vehicle_damage_flag(std::uint32_t flags, std::uint8_t damageable) {
    const auto invincible = (flags & invincible_flag) != 0;
    if (damageable > 1 || (damageable != 0) == invincible) return ToggleRead::unreadable;
    return invincible ? ToggleRead::on : ToggleRead::off;
}

bool same_vehicle_entity(std::uintptr_t base, const ToggleTarget& target, bool* retired = nullptr) {
    const auto entity = valid_entity(base, target.handle, vehicle_kind, retired);
    return entity && entity == target.entity && resolve_entity_ref(base, target.ref) == entity;
}

bool same_vehicle_generation(const ToggleTarget& first, const ToggleTarget& second) {
    return first.entity == second.entity && first.handle == second.handle &&
        first.ref.a == second.ref.a && first.ref.b == second.ref.b;
}

constexpr std::uint32_t applicable_vehicle_body_flags(std::uint32_t flags, std::uint32_t vehicle_class) {
    // 同构建的两个防火原生函数都使用这个载具子类判定。
    return (vehicle_class & 0x380000) == 0x180000 ? flags : flags & ~vehicle_fire_flags;
}

ToggleRead read_vehicle_body(std::uintptr_t base, const ToggleTarget& target, std::uint32_t& flags) {
    bool retired = false;
    if (!same_vehicle_entity(base, target, &retired)) return retired ? ToggleRead::gone : ToggleRead::unreadable;
    const auto vehicle = checked_function<std::uintptr_t (*)(const GameRef*)>(
        base, visible_damage_vehicle_from_ref.rva)(&target.ref);
    if (vehicle != target.entity || !target.component) return ToggleRead::unreadable;
    const auto component = resolve_vehicle_body_component(base, target.handle);
    if (component && component != target.component) return ToggleRead::gone;
    if (!component || !read_game_value(component + vehicle_body_flags_offset, flags) ||
        resolve_vehicle_body_component(base, target.handle) != target.component ||
        !same_vehicle_entity(base, target)) return ToggleRead::unreadable;
    return ToggleRead::on;
}

bool replace_vehicle_body_flags(const ToggleTarget& target, std::uint32_t before, std::uint32_t after) {
    // 已有车身组件的原生 setter 只写标志位。一次原子更新保留同一字中的其它标志。
    const auto address = reinterpret_cast<volatile long*>(target.component + vehicle_body_flags_offset);
    return before == after || static_cast<std::uint32_t>(_InterlockedCompareExchange(
        address, static_cast<long>(after), static_cast<long>(before))) == before;
}

ToggleRead read_vehicle_god(std::uintptr_t base, const ToggleTarget& target) {
    bool retired = false;
    if (!same_vehicle_entity(base, target, &retired)) return retired ? ToggleRead::gone : ToggleRead::unreadable;
    if (resolve_damage_component(base, target.handle) != target.component ||
        (!target.component && !empty_vehicle_damage_slot(base, target.handle)))
        return ToggleRead::unreadable;

    const auto state = guarded_ammo_vm<std::uint8_t>(base, can_be_damaged, target.ref.a, target.ref.b);
    if (!same_vehicle_entity(base, target) || resolve_damage_component(base, target.handle) != target.component)
        return ToggleRead::unreadable;
    // 只有确认该代实体的伤害槽确实为空时，getter 的默认可损值才代表原始状态。
    if (!target.component) return state == 1 && empty_vehicle_damage_slot(base, target.handle) ?
        ToggleRead::off : ToggleRead::unreadable;
    std::uint32_t flags = 0;
    return read_game_value(target.component + 0x10, flags) ? read_vehicle_damage_flag(flags, state) : ToggleRead::unreadable;
}

template<typename Create, typename Verify, typename Set>
ToggleWrite apply_vehicle_god_flag(ToggleState& owner, const ToggleTarget& target, bool enabled,
                                   volatile bool& setter_attempted, const Create& create,
                                   const Verify& verify, const Set& set) {
    auto bound = target;
    if (!bound.component) {
        if (!enabled || owner.phase != TogglePhase::enabling || !owner.target.same(target)) return ToggleWrite::failed;
        bound.component = create(bound.entity);
        if (!bound.component) return ToggleWrite::failed;
        const auto state = verify(bound);
        if (state == ToggleRead::on) return ToggleWrite::unchanged;
        if (state != ToggleRead::off) return ToggleWrite::failed;
        // 分配和确认结束后才接管组件。即使 setter 设位后抛异常也保留原车身份。
        owner.target = bound;
    }
    setter_attempted = true;
    set(bound, enabled);
    return ToggleWrite::written;
}

ToggleWrite write_vehicle_god(std::uintptr_t base, ToggleState& owner, const ToggleTarget& target, bool enabled,
                              volatile bool& setter_attempted) {
    if (enabled && (!game_foreground() || !current_driver_vehicle(base).same(target))) return ToggleWrite::failed;
    const auto state = read_vehicle_god(base, target);
    if (state != ToggleRead::off && state != ToggleRead::on) return ToggleWrite::failed;
    if ((state == ToggleRead::on) == enabled) return ToggleWrite::unchanged;
    if (enabled && !game_foreground()) return ToggleWrite::failed;
    return apply_vehicle_god_flag(owner, target, enabled, setter_attempted, [&](std::uintptr_t entity) {
        // 原生无敌 setter 自己也用这个函数查找或创建组件，随后才设位。
        return checked_function<std::uintptr_t (*)(std::uintptr_t)>(base, damage_get_or_create.rva)(entity);
    }, [&](const ToggleTarget& bound) {
        const auto verified = read_vehicle_god(base, bound);
        return game_foreground() && current_driver_vehicle(base).same(bound) ? verified : ToggleRead::unreadable;
    }, [&](const ToggleTarget& bound, bool enable) {
        guarded_ammo_vm(base, set_invincible, bound.ref.a, bound.ref.b, enable ? 1u : 0u);
    });
}

enum class VehicleGodRequest : std::uint8_t { off = 0, on = 1, suspended = 2 };

constexpr VehicleGodRequest vehicle_god_request(std::uint8_t level, bool foreground) {
    if (level == static_cast<std::uint8_t>(VehicleGodRequest::on) && foreground) return VehicleGodRequest::on;
    if (level == static_cast<std::uint8_t>(VehicleGodRequest::on) ||
        level == static_cast<std::uint8_t>(VehicleGodRequest::suspended)) return VehicleGodRequest::suspended;
    return VehicleGodRequest::off;
}

template<typename Read, typename Write>
V34Status reconcile_vehicle_god(ToggleState& state, VehicleGodRequest request, const ToggleTarget& current,
                               ULONGLONG now, const Read& read, const Write& write,
                               bool requires_component = false, const ToggleState* other = nullptr) {
    const bool suspended = request == VehicleGodRequest::suspended;
    const bool enabled = request == VehicleGodRequest::on;
    // 同一辆车的两个效果使用不同组件，交接只比较载具代际。
    const bool handoff = enabled && current.entity && other && other->tracked() &&
        !same_vehicle_generation(current, other->target);
    const auto eligible = handoff ? ToggleTarget{} : current;
    const bool has_driver = eligible.entity != 0;
    if (!state.tracked()) {
        if (suspended) return pending_v34;
        if (state.blocked && enabled) {
            if (!has_driver) return handoff ? pending_v34 : not_ready_v34;
            if (state.target.entity && (eligible.entity != state.target.entity || eligible.handle != state.target.handle))
                state = {};
        }
    }
    const auto previous = state.target;
    bool externally_cleared = false;
    const auto status = reconcile_toggle(state, enabled, eligible, now, [&](const ToggleTarget& target) {
        const auto observed = read(target);
        // 只有主动检测到生效过的标志已关闭时才记为游戏撤回。恢复后读回时阶段已是 restoring。
        if (request != VehicleGodRequest::off && state.phase == TogglePhase::active && observed == ToggleRead::off)
            externally_cleared = true;
        return observed;
    }, write, requires_component);
    if (externally_cleared) state.blocked = true;
    // 游戏撤回后以同代载具为只读，暂停不解除标记。
    if (state.blocked && !state.tracked()) state.target = previous;
    if (suspended && status == applied_v34) return pending_v34;
    if (externally_cleared && enabled && !has_driver) return not_ready_v34;
    if (status == pending_v34 && state.tracked()) return unconfirmed_v34;
    return handoff && status == not_ready_v34 ? pending_v34 : status;
}

template<typename Operation>
V34Status guard_vehicle_effect(ToggleState& state, bool& faulted, const Operation& operation) {
    const auto already_claimed = state.tracked();
    volatile bool setter_attempted = false;
    __try {
        return operation(setter_attempted);
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        if (!already_claimed && !setter_attempted) state = {};
        if (state.tracked()) state.blocked = true;
        faulted = true;
        return state.tracked() || setter_attempted ? unconfirmed_v34 : unavailable_v34;
    }
}

template<typename Operation>
V34Status guard_vehicle_god(ToggleState& state, std::uint32_t& capabilities, const Operation& operation) {
    bool faulted = false;
    const auto status = guard_vehicle_effect(state, faulted, operation);
    if (faulted) capabilities &= ~mask(vehicle_god);
    return status;
}

bool idle_vehicle_effect(ToggleState& state, VehicleGodRequest request, V34Status& status) {
    if (state.tracked() || request == VehicleGodRequest::on) return false;
    if (request == VehicleGodRequest::off) state = {};
    status = request == VehicleGodRequest::off ? applied_v34 : pending_v34;
    return true;
}

V34Status update_vehicle_god(std::uintptr_t base, VehicleGodRequest request, ToggleTarget current, ULONGLONG now) {
    auto& state = script.vehicle_invulnerability;
    return guard_vehicle_god(state, script.capabilities, [&](volatile bool& setter_attempted) {
        V34Status idle = pending_v34;
        if (idle_vehicle_effect(state, request, idle)) return idle;
        if (current.entity) current.component = resolve_damage_component(base, current.handle);
        return reconcile_vehicle_god(state, request, current, now,
            [&](const ToggleTarget& target) { return read_vehicle_god(base, target); },
            [&](const ToggleTarget& target, bool enabled) {
                return write_vehicle_god(base, state, target, enabled, setter_attempted);
            }, false);
    });
}

template<typename Read, typename Replace, typename StillDriving>
V34Status reconcile_vehicle_body(VehicleBodyProtection& state, VehicleGodRequest request, const ToggleTarget& current,
                                 std::uint32_t protection, ULONGLONG now, const Read& read, const Replace& replace,
                                 const StillDriving& still_driving) {
    const bool enabled = request == VehicleGodRequest::on;
    if (state.tracked()) {
        std::uint32_t flags = 0;
        const auto readable = read(state.target, flags);
        if (readable != ToggleRead::gone) {
            if (readable != ToggleRead::on) return unconfirmed_v34;
            const auto original = (flags & ~state.changed) | (state.original & state.changed);
            if (enabled && current.same(state.target)) {
                const auto expected = (flags | (protection & ~visible_damage_flag)) & ~visible_damage_flag;
                return flags == expected ? applied_v34 : unconfirmed_v34;
            }
            if (now < state.next_restore) return unconfirmed_v34;
            state.next_restore = now + ped_toggle_restore_interval_ms;
            if (!replace(state.target, flags, original)) return unconfirmed_v34;
        }
        state = {};
        if (enabled) return pending_v34;
    }
    if (!enabled) return request == VehicleGodRequest::suspended ? pending_v34 : applied_v34;
    if (!current.entity || !current.component) return not_ready_v34;
    std::uint32_t original = 0;
    if (read(current, original) != ToggleRead::on || !still_driving(current)) return not_ready_v34;
    const auto updated = (original | (protection & ~visible_damage_flag)) & ~visible_damage_flag;
    const auto changed = original ^ updated;
    if (!changed) return applied_v34;
    // 先记下原车与修改位，原子写入异常时仍可针对原车确认并恢复。
    state = {current, original, changed, 0};
    if (replace(current, original, updated)) return applied_v34;
    state = {};
    return unconfirmed_v34;
}

template<typename Operation>
V34Status guard_vehicle_body(VehicleBodyProtection& state, bool& available, const Operation& operation) {
    __try {
        return operation();
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        available = false;
        return state.tracked() ? unconfirmed_v34 : unavailable_v34;
    }
}

V34Status update_vehicle_body(std::uintptr_t base, VehicleGodRequest request, ToggleTarget current, ULONGLONG now) {
    auto& state = script.vehicle_body;
    return guard_vehicle_body(state, script.vehicle_body_available, [&] {
        auto protection = script.vehicle_body_flags;
        if (current.entity) {
            current.component = resolve_vehicle_body_component(base, current.handle);
            std::uint32_t vehicle_class = 0;
            if (!read_game_value(current.entity + 0xE8, vehicle_class)) vehicle_class = 0;
            protection = applicable_vehicle_body_flags(protection, vehicle_class);
        }
        return reconcile_vehicle_body(state, request, current, protection, now,
            [&](const ToggleTarget& target, std::uint32_t& flags) { return read_vehicle_body(base, target, flags); },
            replace_vehicle_body_flags, [&](const ToggleTarget& target) {
                return game_foreground() && current_driver_vehicle(base, resolve_vehicle_body_component).same(target);
            });
    });
}

constexpr V34Status vehicle_protection_status(V34Status god, V34Status body) {
    if (god == unconfirmed_v34 || body == unconfirmed_v34) return unconfirmed_v34;
    if (god == pending_v34 || body == pending_v34) return pending_v34;
    if (god != applied_v34) return god;
    return body == applied_v34 ? applied_v34 : unconfirmed_v34;
}

Position ped_position(std::uintptr_t ped) {
    // 已有菜单 position 使用同一个实体矩阵。只在实体池验证后读取。
    const auto* local = reinterpret_cast<const float*>(ped + 0x70);
    const auto* sector = reinterpret_cast<const std::int16_t*>(ped + 0x7C);
    return {local[0] + 32.0f * sector[0], local[1] + 32.0f * sector[1], local[2]};
}

bool valid_position(Position p) {
    return std::isfinite(p.x) && std::isfinite(p.y) && std::isfinite(p.z) &&
        std::abs(p.x) < 100000.0f && std::abs(p.y) < 100000.0f && std::abs(p.z) < 5000.0f;
}

bool within_capture_range(Position position, Position captured) {
    if (!valid_position(position)) return false;
    const float dx = position.x - captured.x, dy = position.y - captured.y;
    return dx * dx + dy * dy <= 625.0f && std::abs(position.z - captured.z) <= 8.0f;
}

bool matches_request(std::uintptr_t base, const Action& request) {
    if (GetTickCount64() >= request.expires || !game_foreground()) return false;
    const auto token = player_token(base);
    if (token.player != request.player || token.handle != request.handle ||
        valid_ped(base, token.handle) != request.ped) return false;
    return within_capture_range(ped_position(request.ped), request.position);
}

#include "gameplay_waypoint.hpp"
#include "gameplay_noclip.hpp"

struct ResourcePlayer {
    PlayerToken token;
    GameRef ped;
    std::uintptr_t entity;
};

bool gameplay_unpaused(std::uintptr_t base) {
    // Darner v2026.12.11.02 同构建游戏的前端、用户、菜单和系统暂停标记。
    constexpr std::uintptr_t flags[]{0x09848C01, 0x0ABBE2E0, 0x0ABBE2E1, 0x07446278};
    for (auto offset : flags) {
        std::uint8_t value = 0;
        if (!read_game_value(base + offset, value) || value != 0) return false;
    }
    return true;
}

bool same_playable_player(std::uintptr_t base, const ResourcePlayer& target) {
    // 脚本或载具镜头可以替代默认游戏镜头，控制权仍由本地玩家和实体身份判断。
    if (!target.entity || target.ped.empty() ||
        guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::switching_player)) return false;
    const auto index = guarded_ammo_vm<std::int32_t>(base, local_player_index);
    if (index < 0 || !guarded_ammo_vm<std::uint8_t>(base, local_player_playing, index)) return false;
    const auto token = player_token(base);
    return token.player == target.token.player && token.handle == target.token.handle &&
        valid_ped(base, token.handle) == target.entity &&
        !guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, target.ped.a, target.ped.b, 0u);
}

bool same_resource_player(std::uintptr_t base, const ResourcePlayer& target) {
    return game_foreground() && gameplay_unpaused(base) && same_playable_player(base, target);
}

ResourcePlayer current_resource_player(std::uintptr_t base) {
    const auto token = player_token(base);
    const auto entity = valid_ped(base, token.handle);
    if (!token.player || !entity) return {};
    const auto ped = player(base);
    if (ped.empty() || resolve_entity_ref(base, ped) != entity || !ammo_entity_exists(base, ped)) return {};
    return {token, ped, entity};
}

#include "gameplay_player_wanted.hpp"

template <typename Current, typename Unlocked, typename Active, typename Write>
V34Status refill_resource(ResourceRefill& state, bool requested, bool foreground, ULONGLONG now,
                          ULONGLONG interval, const Current& current, const Unlocked& unlocked,
                          const Active& active, const Write& write) {
    if (!requested || !foreground) {
        state = {};
        return requested ? not_ready_v34 : applied_v34;
    }
    if (now < state.next) return static_cast<V34Status>(state.status);
    const auto refill = [&] {
        if (!current()) return not_ready_v34;
        if (!unlocked()) return focus_locked_v34;
        if (!active()) return applied_v34;
        if (!current()) return not_ready_v34;
        write();
        return applied_v34;
    };
    const auto status = refill();
    state.next = now + interval;
    state.status = static_cast<std::uint8_t>(status);
    return status;
}

std::uint8_t resource_frame(std::uintptr_t base, Feature feature, ResourceRefill& state, bool requested,
                            bool foreground, ULONGLONG now) {
    __try {
        ResourcePlayer target{};
        const bool focus = feature == unlimited_focus;
        return static_cast<std::uint8_t>(refill_resource(state, requested, foreground, now, focus ? 250 : 500,
            [&] {
                if (!target.entity) target = current_resource_player(base);
                return target.entity && same_resource_player(base, target);
            },
            [&] { return !focus || guarded_ammo_vm<std::uint8_t>(base, focus_enabled, target.ped.a, target.ped.b, 0u); },
            [&] { return !focus || guarded_ammo_vm<std::uint8_t>(base, focus_active, target.ped.a, target.ped.b, 0u); },
            [&] {
                if (focus) guarded_ammo_vm(base, charge_focus, target.ped.a, target.ped.b, 0u, cell(100.0f), 1u, 0u);
                else guarded_ammo_vm(base, restore_ped_stamina, target.ped.a, target.ped.b, cell(100.0f));
            }));
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        state = {};
        script.capabilities &= ~mask(feature);
        return unavailable_v34;
    }
}

int density(std::uintptr_t base, std::uint8_t level, std::initializer_list<GameEntry> entries) {
    if (level == 0) return applied_v34;
    const auto amount = cell(level == 1 ? 0.5f : 0.0f);
    for (auto entry : entries) vm(base, entry, amount);
    return unconfirmed_v34;
}


bool known_tracker(std::uint32_t item) {
    switch (item) {
        case 0x8BC8BE8Du: case 0x3A402C7Eu: case 0xBCD8A25Fu: case 0x6CFDDD3Eu: case 0x2147F71Cu:
            return true;
        default:
            return false;
    }
}

template <typename Read, typename Current, typename Remove>
V34Status remove_current_tracker(const Read& read, const Current& still_current, const Remove& remove) {
    const auto item = read();
    if (!still_current()) return not_ready_v34;
    if (!item) return tracker_absent_v34;
    if (!known_tracker(item)) return unconfirmed_v34;
    remove(item);
    if (!still_current()) return unconfirmed_v34;
    const auto after = read();
    return still_current() && after == 0 ? applied_v34 : unconfirmed_v34;
}

std::uintptr_t tracker_no_component(std::uintptr_t, std::uint32_t) { return 0; }

void observe_tracker_vehicle(std::uintptr_t base) {
    __try {
        script.tracker_target = current_driver_vehicle(base, tracker_no_component);
        script.tracker_observed = GetTickCount64();
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        script.tracker_target = {};
        script.capabilities &= ~mask(remove_tracker);
    }
}

constexpr std::uint32_t tracker_readback(std::uint32_t slot, std::uint32_t listed) {
    // 空槽可能漏报改装件。两路冲突或任一路不可读时不写入。
    if ((slot && !known_tracker(slot)) || listed == UINT32_MAX ||
        (slot && listed && slot != listed)) return UINT32_MAX;
    return slot ? slot : listed;
}

std::uint32_t read_fitted_tracker(std::uintptr_t base, const ToggleTarget& car) {
    const auto slot = guarded_ammo_vm<std::uint32_t>(base, read_tracker_slot, car.ref.a, car.ref.b, tracker_slot);
    // Xbox 1.0.2.1 的部件接口返回由游戏管理的数组；只复制有界的哈希列表。
    alignas(16) std::uint64_t output[8]{};
    guarded_ammo_vm(base, fitted_vehicle_parts, car.ref.a, car.ref.b, reinterpret_cast<std::uintptr_t>(output));
    const auto array = static_cast<std::uintptr_t>(output[0]);
    std::uint64_t count = 0;
    std::uint32_t items[1024]{};
    if (!array || array > UINTPTR_MAX - 0x28 - sizeof(items) ||
        !read_game_value(array + 0x10, count) || count > 1024) return UINT32_MAX;
    SIZE_T copied = 0;
    const auto size = static_cast<SIZE_T>(count) * sizeof(items[0]);
    if (size && (!ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<const void*>(array + 0x28),
                                   items, size, &copied) || copied != size)) return UINT32_MAX;
    std::uint32_t listed = 0;
    for (std::size_t i = 0; i < count; ++i) {
        if (known_tracker(items[i])) {
            if (listed && listed != items[i]) return UINT32_MAX;
            listed = items[i];
        }
    }
    return tracker_readback(slot, listed);
}

bool tracker_snapshot_current(const ToggleTarget& target, std::uintptr_t vehicle, std::uint32_t handle) {
    return vehicle && target.entity == vehicle && target.handle == handle;
}

int run_remove_tracker(std::uintptr_t base, const Action& action, ScriptOutput* out) {
    __try {
        if (!matches_request(base, action)) return not_ready_v34;
        const auto car = current_driver_vehicle(base, tracker_no_component);
        if (car.ref.empty() || !tracker_snapshot_current(car, action.tracker_entity, action.tracker_handle))
            return not_ready_v34;
        return remove_current_tracker(
            [&] { return read_fitted_tracker(base, car); },
            [&] { return matches_request(base, action) && car.same(current_driver_vehicle(base, tracker_no_component)); },
            [&](std::uint32_t item) {
                out->progress = 3;
                guarded_ammo_vm(base, remove_vehicle_part, car.ref.a, car.ref.b, item);
            });
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        script.capabilities &= ~mask(remove_tracker);
        return out->progress == 3 ? unconfirmed_v34 : unavailable_v34;
    }
}

int run_repair(std::uintptr_t base, const Action& action, ScriptOutput* out) {
    if (!matches_request(base, action)) return not_ready_v34;
    const auto car = vehicle(base, player(base));
    if (car.empty() || !matches_request(base, action)) return not_ready_v34;

    out->progress = 3;
    vm(base, repair_vehicle, car.a, car.b);
    vm(base, set_body, car.a, car.b, cell(1000.0f));
    vm(base, set_engine, car.a, car.b, cell(1000.0f));
    vm(base, set_tank, car.a, car.b, cell(1000.0f));
    return vm<float>(base, get_body, car.a, car.b) >= 999.0f &&
        vm<float>(base, get_engine, car.a, car.b) >= 999.0f &&
        vm<float>(base, get_tank, car.a, car.b) >= 999.0f ? applied_v34 : unconfirmed_v34;
}

template <typename Call>
V34Status call_preset_native(ScriptState& state, const Call& call) {
    __try {
        return call();
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        state.capabilities &= ~mask(presets);
        return unconfirmed_v34;
    }
}

int run_weapon_preset(std::uintptr_t base, const Action& action, ScriptOutput* out) {
    if (!matches_request(base, action)) return not_ready_v34;
    const auto id = preset_id(action.preset);
    const auto found = call_preset_native(script, [&] {
        const auto* record = checked_function<const void* (*)(std::uint32_t)>(base, lookup_loadout.rva)(id);
        // KillianG SDK 0f89a9a 记录表头的标识、条目指针和数量。运行时只读这个前缀。
        LoadoutHeader header{};
        SIZE_T copied = 0;
        constexpr auto size = offsetof(LoadoutHeader, count) + sizeof(header.count);
        if (!record || !ReadProcessMemory(GetCurrentProcess(), record, &header, size, &copied) ||
            copied != size || header.id != id || !header.entries || header.count == 0) return unavailable_v34;
        return applied_v34;
    });
    if (found != applied_v34) return found;

    const auto ped = player(base);
    if (!exists(base, ped) || !matches_request(base, action)) return not_ready_v34;
    return call_preset_native(script, [&] {
        out->progress = 3;
        vm(base, give_collection, ped.a, ped.b, id, loadout_reason);
        // 该原生处理器无返回值，且预设发放无库存回执。
        return unconfirmed_v34;
    });
}

int run_refill(std::uintptr_t base, const Action& action, ScriptOutput* out) {
    if (!matches_request(base, action)) return not_ready_v34;
    const auto ped = player(base);
    if (!ammo_entity_exists(base, ped)) return not_ready_v34;
    const auto still_current = [&] { return matches_request(base, action); };
    const auto before_write = [&] {
        if (!still_current()) return false;
        out->progress = 3;
        return true;
    };
    bool faulted = false;
    const auto result = refill_player_ammo(base, ped, action.handle, still_current, before_write, faulted);
    if (faulted) script.capabilities &= ~mask(refill);
    return result;
}

#include "gameplay_buckme.hpp"
#include "gameplay_driving.hpp"
#include "gameplay_scene_v22.hpp"
#include "gameplay_body_v22.hpp"
#include "gameplay_wardrobe_v22.hpp"

std::uint32_t scene_v22_tracked() {
    if (script.ammo_lock_unresolved) return 0;
    std::uint32_t result=0;
    for (const auto feature : {lock_doors,player_god,lock_accessories}) {
        if (scene_v22::tracked(feature)) result|=mask(feature);
    }
    if (scene_v22::weather.was_locked && !scene_v22::weather.faulted) result|=mask(manual_weather);
    if (shape_v22::state.owner.entity && !shape_v22::state.faulted) result|=mask(physique);
    return result;
}

constexpr GameEntry vehicle_can_break{0x04A922D0, 0x5575CE9480C01215ull};
constexpr GameEntry vehicle_can_break_impl{0x04A9EAF0, 0x347DD97DED61F6BAull};
constexpr GameEntry vehicle_physics_lookup{0x04E25990, 0x2E226BAD2ACFAF53ull};
constexpr GameEntry vehicle_break_writer{0x00A0AA20, 0xBD2913F05673D9ADull};
constexpr std::uintptr_t vehicle_break_offset = 0x1B8;
constexpr std::uint8_t vehicle_break_bits = 0x30;

std::uintptr_t resolve_vehicle_physics(std::uintptr_t base, std::uint32_t handle) {
    const auto record = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, vehicle_physics_lookup.rva)(handle);
    std::uintptr_t physics = 0;
    return record && read_game_value(record + 0x18, physics) ? physics : 0;
}

constexpr std::uint8_t restore_vehicle_break_bits(std::uint8_t current, std::uint8_t original) {
    // 只清除开启时由菜单置位的位。保留原本开启的位及游戏后来对其它位的修改。
    return current & ~(vehicle_break_bits & ~original);
}

bool replace_break_byte(const ToggleTarget& vehicle, std::uint8_t before, std::uint8_t after) {
    const auto address = reinterpret_cast<volatile char*>(vehicle.component + vehicle_break_offset);
    return before == after || static_cast<std::uint8_t>(_InterlockedCompareExchange8(
        address, static_cast<char>(after), static_cast<char>(before))) == before;
}

V34Status reconcile_vehicle_breaks(std::uintptr_t base, bool requested, ToggleTarget current, ULONGLONG now) {
    auto& state = script.vehicle_breaks;
    if (current.entity) current.component = resolve_vehicle_physics(base, current.handle);
    if (state.target.entity) {
        auto& target = state.target;
        bool retired = false;
        const auto old = valid_entity(base, target.handle, vehicle_kind, &retired);
        const auto component = old == target.entity ? resolve_vehicle_physics(base, target.handle) : 0;
        if (retired || (component && component != target.component)) {
            state = {};
        } else if (!target.same(current)) {
            std::uint8_t flags = 0;
            if (now < state.next_restore) return unconfirmed_v34;
            state.next_restore = now + 250;
            if (old != target.entity || component != target.component || !same_vehicle_entity(base, target) ||
                !read_game_value(target.component + vehicle_break_offset, flags) ||
                !replace_break_byte(target, flags, restore_vehicle_break_bits(flags, state.original))) return unconfirmed_v34;
            state = {};
        } else {
            std::uint8_t flags = 0;
            if (!read_game_value(target.component + vehicle_break_offset, flags)) return unconfirmed_v34;
            return (flags & vehicle_break_bits) == vehicle_break_bits ? applied_v34 : unconfirmed_v34;
        }
    }
    if (!requested) return applied_v34;
    if (!current.entity || !current.component) return not_ready_v34;
    std::uint8_t flags = 0;
    if (!read_game_value(current.component + vehicle_break_offset, flags) || !game_foreground() ||
        !current.same(current_driver_vehicle(base, resolve_vehicle_physics))) return not_ready_v34;
    if ((flags & vehicle_break_bits) == vehicle_break_bits) return applied_v34;
    state = {current, flags, 0};
    if (replace_break_byte(current, flags, flags | vehicle_break_bits)) return applied_v34;
    state = {};
    return unconfirmed_v34;
}

V34Status update_vehicle_breaks(std::uintptr_t base, bool requested, const ToggleTarget& current,
                                ULONGLONG now) {
    __try {
        return reconcile_vehicle_breaks(base, requested, current, now);
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        script.capabilities &= ~mask(vehicle_complete);
        return script.vehicle_breaks.target.entity ? unconfirmed_v34 : unavailable_v34;
    }
}

bool vehicle_handoff_required(const ToggleTarget& current, const ToggleTarget& prior) {
    return current.entity && prior.entity && !same_vehicle_generation(current, prior);
}

struct VehicleProtectionResult {
    V34Status god;
    V34Status breaks;
};

constexpr bool vehicle_breaks_can_activate(bool requested, VehicleGodRequest request, V34Status god_status) {
    return requested && request == VehicleGodRequest::on && god_status == applied_v34;
}

VehicleProtectionResult vehicle_protection_frame(std::uintptr_t base, VehicleGodRequest request,
                                                 bool break_requested, ULONGLONG now) {
    V34Status idle = pending_v34;
    if (!script.vehicle_body.tracked() && !script.vehicle_breaks.target.entity &&
        idle_vehicle_effect(script.vehicle_invulnerability, request, idle))
        return {idle, break_requested ? not_ready_v34 : applied_v34};
    __try {
        return with_ammo_lock(base, [&]() -> VehicleProtectionResult {
            const auto driver = request == VehicleGodRequest::on ? current_driver_vehicle(base, nullptr) : ToggleTarget{};
            const auto& invulnerability = script.vehicle_invulnerability;
            const bool handoff = (invulnerability.tracked() && vehicle_handoff_required(driver, invulnerability.target)) ||
                vehicle_handoff_required(driver, script.vehicle_body.target) ||
                vehicle_handoff_required(driver, script.vehicle_breaks.target);
            // 旧车各组件的恢复都确认后，才能在下一次更新为新车接管保护。
            const auto current = handoff ? ToggleTarget{} : driver;
            auto status = update_vehicle_god(base, request, current, now);
            if (!ammo_lock_usable()) return {unconfirmed_v34, unconfirmed_v34};
            const bool basic_available = (script.capabilities & mask(vehicle_god)) != 0;
            if (basic_available || script.vehicle_body.tracked()) {
                const auto body_request = basic_available && script.vehicle_body_available ? request : VehicleGodRequest::off;
                if (script.vehicle_body_requested || script.vehicle_body.tracked()) {
                    auto body_status = update_vehicle_body(base, body_request,
                        body_request == VehicleGodRequest::on ? current : ToggleTarget{}, now);
                    if (!script.vehicle_body_available && !script.vehicle_body.tracked() &&
                        request == VehicleGodRequest::on && body_status == applied_v34) body_status = unavailable_v34;
                    status = vehicle_protection_status(status, body_status);
                }
            }
            if (!ammo_lock_usable()) return {unconfirmed_v34, unconfirmed_v34};
            // 独立入口仍以防脱落意图为准。合并入口由宿主同时请求两项保护。
            const bool activate_breaks = basic_available && vehicle_breaks_can_activate(break_requested, request, status);
            const auto break_status = break_requested || script.vehicle_breaks.target.entity ?
                update_vehicle_breaks(base, break_requested, activate_breaks ? current : ToggleTarget{}, now) : applied_v34;
            return {handoff && status != unconfirmed_v34 ? pending_v34 : status, break_status};
        });
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        script.capabilities &= ~(mask(vehicle_god) | mask(vehicle_complete));
        return {vehicle_god_tracked() ? unconfirmed_v34 : unavailable_v34,
                script.vehicle_breaks.target.entity ? unconfirmed_v34 : unavailable_v34};
    }
}

extern "C" int mandy_test_buckme_and_vehicle_bits() noexcept {
    if (!valid_bank_part(1000, 0, 600) || !valid_bank_part(1000, 600, 400) ||
        valid_bank_part(1000, 600, 401) || valid_bank_part(1000, 0, -10)) return __LINE__;
    if (action_mask(buckme, 100000) != mask(buckme) || action_mask(buckme, 150000) != mask(buckme) ||
        action_mask(buckme, 149999) || action_mask(buckme, 150001) ||
        !valid_bank_part(150000, 100000, 50000) || valid_bank_part(150000, 100000, 50001)) return __LINE__;
    if (vehicle_breaks_can_activate(false, VehicleGodRequest::on, applied_v34) ||
        vehicle_breaks_can_activate(true, VehicleGodRequest::off, applied_v34) ||
        vehicle_breaks_can_activate(true, VehicleGodRequest::suspended, applied_v34) ||
        vehicle_breaks_can_activate(true, VehicleGodRequest::on, pending_v34) ||
        vehicle_breaks_can_activate(true, VehicleGodRequest::on, unconfirmed_v34) ||
        !vehicle_breaks_can_activate(true, VehicleGodRequest::on, applied_v34)) return __LINE__;
    for (unsigned byte = 0; byte < 256; ++byte) {
        const auto original = static_cast<std::uint8_t>(byte);
        const auto enabled = static_cast<std::uint8_t>(original | vehicle_break_bits);
        if (restore_vehicle_break_bits(enabled, original) != original ||
            restore_vehicle_break_bits(enabled ^ 2, original) != (original ^ 2)) return __LINE__;
    }
    return 0;
}

constexpr unsigned travel_stop_input(unsigned input, int target_status, bool cancellation_requested) {
    // 已进入停驾流程时继续回读。再次提交会清除原生释放回执。
    return target_status == applied_v34 && !cancellation_requested ? input | drive_stop_input : input;
}

void one_frame(std::uintptr_t base, const std::uint8_t* input, const Action* action, ScriptOutput* out) {
    constexpr auto guarded_features = mask(refill) | mask(infinite_reserve) | mask(no_ragdoll) | mask(vehicle_god) | mask(waypoint) | mask(short_teleport) | mask(noclip) | mask(remove_tracker) | mask(unlimited_stamina) | mask(unlimited_focus) | mask(buckme) | mask(vehicle_complete) | mask(unlimited_nitrous) | mask(vehicle_power) | mask(auto_drive) | mask(manual_weather) | mask(lock_doors) |
        mask(lock_accessories) | mask(physique) | mask(player_god) | mask(never_wanted);
    const auto stop_on_lock_fault = [&] {
        if (ammo_lock_usable()) return false;
        if ((script.capabilities & mask(no_ragdoll)) || script.ragdoll.tracked()) {
            out->settings[no_ragdoll] = unconfirmed_v34;
        }
        if ((script.capabilities & mask(vehicle_god)) || vehicle_god_tracked()) {
            out->settings[vehicle_god] = unconfirmed_v34;
        }
        if ((script.capabilities & mask(vehicle_complete)) || script.vehicle_breaks.target.entity) {
            out->settings[vehicle_complete] = unconfirmed_v34;
        }
        if ((script.capabilities & mask(infinite_reserve)) || script.reserve.tracked()) {
            out->settings[infinite_reserve] = unconfirmed_v34;
        }
        if (scene_v22::doors.target.entity || scene_v22::anti_jack.target.entity) out->settings[lock_doors]=unconfirmed_v34;
        if (scene_v22::god.tracked()) out->settings[player_god]=unconfirmed_v34;
        if (wanted_local::tracked()) out->settings[never_wanted] = unconfirmed_v34;
        if (scene_v22::no_drops.target.entity) out->settings[lock_accessories]=unconfirmed_v34;
        if (shape_v22::state.owner.entity) out->settings[physique]=unconfirmed_v34;
        if (scene_v22::weather.target) out->settings[manual_weather]=unconfirmed_v34;
        if (script.power_target.entity) out->settings[vehicle_power] = unconfirmed_v34;
        if (drive_tracked()) out->settings[auto_drive] = unconfirmed_v34;
        if (noclip_tracked() || (script.capabilities & mask(noclip))) out->settings[noclip] = unconfirmed_v34;
        reset_noclip();
        script.capabilities = 0;
        script.reserve = {};
        script.ragdoll = {};
        if (action && out->progress != 2) {
            out->action = out->progress == 3 ? unconfirmed_v34 : unavailable_v34;
            out->progress = 2;
        }
        return true;
    };
    if (stop_on_lock_fault()) return;
    const bool guarded = (script.capabilities & guarded_features) || tracked_toggles();
    if (guarded && ammo_thread_id() == UINT32_MAX) return;
    const auto context = [base, guarded](GameEntry entry) {
        return guarded ? guarded_ammo_vm<std::int32_t>(base, entry) : vm<std::int32_t>(base, entry);
    };
    const auto frame = static_cast<std::uint32_t>(context(frame_count));
    if (script.frame == frame || context(network_script) != 0 || context(script_id) <= 0) return;
    script.frame = frame;
    const bool foreground = game_foreground();
    const auto now = GetTickCount64();
    if ((script.capabilities & mask(never_wanted)) || wanted_local::tracked()) {
        const auto requested = !script.disabled && (script.capabilities & mask(never_wanted)) ? input[never_wanted] : std::uint8_t{};
        out->settings[never_wanted] = static_cast<std::uint8_t>(wanted_local::frame(base, requested, now));
    }
    if (stop_on_lock_fault()) return;
    const auto extra=script.capabilities & (mask(lock_doors) | mask(player_god) | mask(manual_weather) | mask(physique) | mask(lock_accessories));
    const auto scene_dirty=scene_v22_tracked();
    if ((extra | scene_dirty) & mask(lock_doors)) {
        const bool requested = foreground && (extra & mask(lock_doors)) && input[lock_doors];
        out->settings[lock_doors]=static_cast<std::uint8_t>(scene_v22::safe_tick(base,lock_doors,
            [&]{ return scene_v22::door_frame(base,requested,now); }));
    }
    if ((extra | scene_dirty) & mask(player_god)) {
        const bool requested = !script.disabled && (extra & mask(player_god)) && input[player_god];
        out->settings[player_god]=static_cast<std::uint8_t>(scene_v22::safe_tick(base,player_god,
            [&]{ return scene_v22::god_frame(base,requested,now); }));
    }
    if ((extra | scene_dirty) & mask(lock_accessories)) {
        const auto modes=foreground && !wardrobe_v22::fault && (extra & mask(lock_accessories))?input[lock_accessories]:0u;
        out->settings[lock_accessories]=static_cast<std::uint8_t>(scene_v22::safe_tick(base,lock_accessories,
            [&]{return wardrobe_v22::accessory_frame(base,modes,now);}));
    }
    if ((extra | scene_dirty) & mask(physique)) {
        out->settings[physique]=static_cast<std::uint8_t>(shape_v22::frame(base,
            foreground && (extra & mask(physique)) ? input[physique] : 0, now));
    }
    if ((extra | scene_dirty) & mask(manual_weather)) {
        const auto requested=foreground ? input[manual_weather] : 0x40u;
        out->settings[manual_weather]=static_cast<std::uint8_t>(scene_v22::weather_frame(base,requested,now));
    }
    if (stop_on_lock_fault()) return;
    int travel_handoff = applied_v34;
    if (drive_tracked() || ((script.capabilities & mask(auto_drive)) && (input[auto_drive] & 1)) ||
        (action && action->kind == auto_drive)) {
        const bool request = action && action->kind == auto_drive;
        if (request && !(script.capabilities & mask(auto_drive))) {
            out->action = unavailable_v34;
            out->progress = 2;
        }
        auto drive_input = static_cast<unsigned>(input[auto_drive]);
        if (action && travel_action(action->kind) && drive_tracked() && foreground && !script.disabled &&
            (script.capabilities & action_mask(action->kind, action->preset)) && !noclip_tracked() &&
            (action->tracker_entity || !input[noclip])) {
            travel_handoff = travel_before_stopping(base, *action);
            drive_input = travel_stop_input(drive_input, travel_handoff, drive_session.cancel_requested);
        }
        const auto status = drive_tick(base,
            request && out->progress != 2 ? action : nullptr, drive_input, foreground, now, *out);
        if (status >= 0) out->settings[auto_drive] = static_cast<std::uint8_t>(status);
        if (stop_on_lock_fault()) return;
        if (request && out->progress == 2) action = nullptr;
    }
    if ((script.capabilities & mask(vehicle_power)) || script.power_target.entity) {
        const auto level = (!script.disabled && foreground && (script.capabilities & mask(vehicle_power))) ? input[vehicle_power] : 0;
        out->settings[vehicle_power] = static_cast<std::uint8_t>(power_frame(base, level));
        if (stop_on_lock_fault()) return;
    }
    if (script.capabilities & mask(unlimited_nitrous)) {
        out->settings[unlimited_nitrous] = static_cast<std::uint8_t>(refill_vehicle_nitrous(base,
            input[unlimited_nitrous] && !script.disabled, foreground, now));
        if (stop_on_lock_fault()) return;
    }
    if (script.capabilities & mask(unlimited_stamina))
        out->settings[unlimited_stamina] =
            resource_frame(base, unlimited_stamina, script.stamina_refill, input[unlimited_stamina] && !script.disabled, foreground, now);
    if (stop_on_lock_fault()) return;
    if (script.capabilities & mask(unlimited_focus))
        out->settings[unlimited_focus] =
            resource_frame(base, unlimited_focus, script.focus_refill, input[unlimited_focus] && !script.disabled, foreground, now);
    if (stop_on_lock_fault()) return;
    if (foreground && input[remove_tracker] && (script.capabilities & mask(remove_tracker))) {
        observe_tracker_vehicle(base);
        if (stop_on_lock_fault()) return;
    } else {
        script.tracker_target = {};
    }
    const auto update_toggle = [&](const PedToggleBinding& binding, ToggleState& state) {
        const bool available = !script.disabled && (script.capabilities & mask(binding.feature));
        if (!available && !state.tracked()) return false;
        const bool requested = available && input[binding.feature] != 0;
        const auto status = ped_toggle_frame(base, binding, state, requested && foreground);
        out->settings[binding.feature] = static_cast<std::uint8_t>(
            requested && !foreground && status == applied_v34 ? pending_v34 : status);
        return stop_on_lock_fault();
    };
    if (guarded && (update_toggle(reserve_toggle, script.reserve) || update_toggle(ragdoll_toggle, script.ragdoll))) return;
    const bool vehicle_available = !script.disabled && (script.capabilities & mask(vehicle_god));
    const bool breaks_available = !script.disabled && (script.capabilities & mask(vehicle_complete));
    const bool report_god = vehicle_available || vehicle_god_tracked();
    const bool report_breaks = breaks_available || script.vehicle_breaks.target.entity;
    if (guarded && (report_god || report_breaks)) {
        const auto request = vehicle_god_request(vehicle_available ? input[vehicle_god] : 0, foreground);
        const auto status = vehicle_protection_frame(base, request, breaks_available && input[vehicle_complete], now);
        if (report_god) out->settings[vehicle_god] = static_cast<std::uint8_t>(status.god);
        if (report_breaks) out->settings[vehicle_complete] = static_cast<std::uint8_t>(status.breaks);
        if (stop_on_lock_fault()) return;
    }
    const bool noclip_available = !script.disabled && (script.capabilities & mask(noclip));
    if (guarded && (noclip_available || noclip_tracked())) {
        const bool requested = noclip_available && foreground && input[noclip] != 0;
        out->settings[noclip] = static_cast<std::uint8_t>(noclip_frame(base, requested, requested && input[noclip] == 1));
        if (stop_on_lock_fault()) return;
    }
    if (!action || !travel_action(action->kind) || !foreground) reset_waypoint();
    if (!action || action->kind != buckme) script.buckme_payment = {};
    if (script.disabled || !foreground) {
        if (action) {
            if (travel_action(action->kind)) out->action = waypoint_changed_v34;
            else if (action->kind == buckme && script.buckme_payment.request == action->expires)
                out->action = unconfirmed_v34;
            else out->action = not_ready_v34;
            out->progress = 2;
        }
        return;
    }

    const auto active = script.capabilities;
    if (input[buckme] && (active & mask(buckme)) && (!action || action->kind != buckme) &&
        now >= script.buckme_observe_at) {
        script.buckme_observe_at = now + 750;
        out->settings[buckme] = static_cast<std::uint8_t>(observe_bank(base, *out));
    }
    const bool marker_ready_requested = input[waypoint] && (active & mask(waypoint));
    const bool short_ready_requested = input[short_teleport] && (active & mask(short_teleport));
    if ((marker_ready_requested || short_ready_requested) && (!action || !travel_action(action->kind))) {
        travel_readiness(base, marker_ready_requested, short_ready_requested, input[noclip] != 0, noclip_tracked(), *out);
        if (stop_on_lock_fault()) return;
    }
    if (active & mask(traffic)) {
        out->settings[traffic] = static_cast<std::uint8_t>(
            density(base, input[traffic], {vehicle_density, ambient_vehicle_density, parked_density}));
    }
    if (active & mask(pedestrians)) {
        out->settings[pedestrians] = static_cast<std::uint8_t>(
            density(base, input[pedestrians], {ped_density, scenario_density}));
    }
    if (action) {
        if (!(active & action_mask(action->kind, action->preset))) {
            out->action = unavailable_v34;
        } else if (action->kind == presets) {
            out->action = run_weapon_preset(base, *action, out);
        } else if (travel_action(action->kind)) {
            const auto gate = travel_gate(*action, now, input[noclip] != 0, noclip_tracked(), drive_tracked(), travel_handoff);
            out->action = gate == applied_v34 ? run_travel(base, *action, out) : gate;
        } else if (action->kind == refill) {
            out->action = guarded ? run_refill(base, *action, out) : not_ready_v34;
        } else if (action->kind == remove_tracker) {
            out->action = guarded ? run_remove_tracker(base, *action, out) : not_ready_v34;
        } else if (action->kind == manual_weather) {
            out->action = scene_v22::weather_action(base, *action);
            out->settings[manual_weather] = static_cast<std::uint8_t>(out->action);
        } else if (action->kind == buckme) {
            out->action = run_bank(base, *action, *out);
            if (out->action != pending_v34) script.buckme_payment = {};
        } else {
            out->action = run_repair(base, *action, out);
        }
        if (stop_on_lock_fault()) return;
        if ((!travel_action(action->kind) && action->kind != buckme) || out->action != pending_v34) out->progress = 2;
    }
}

bool candidate_enabled(const wchar_t* variable) {
    wchar_t value[2]{};
    return GetEnvironmentVariableW(variable, value, 2) == 1 && value[0] == L'1';
}
} // namespace

#include "npc_projection.hpp"
#include "gameplay_npc_fault_guard.hpp"

extern "C" unsigned mandy_v34_bind(std::uintptr_t base) noexcept {
    if (!checked_build(base) || !supported(base, {frame_count, script_id, network_script, entity_exists}) ||
        !matches(base, player_ref, 32, 0x8128038485788DD0ull)) return 0;

    unsigned flags = 0;
    if (supported(base, {vehicle_density, ambient_vehicle_density, parked_density})) flags |= mask(traffic);
    if (supported(base, {ped_density, scenario_density})) flags |= mask(pedestrians);
    if (supported(base, {current_vehicle, in_vehicle, repair_vehicle, get_engine, get_body, get_tank,
                         set_engine, set_body, set_tank})) flags |= mask(repair);
    if (supported(base, {lookup_loadout, give_collection})) flags |= mask(presets);
    const bool resource_candidate = candidate_enabled(L"MANDYMENU_RESOURCES");
    const bool ammo_candidate = candidate_enabled(L"MANDYMENU_AMMO_C5");
    const bool ragdoll_candidate = candidate_enabled(L"MANDYMENU_RAGDOLL_C6");
    const bool vehicle_candidate = candidate_enabled(L"MANDYMENU_VEHICLE_C7");
    const bool body_candidate = vehicle_candidate && candidate_enabled(L"MANDYMENU_BODY_C8");
    const bool travel_candidate = candidate_enabled(L"MANDYMENU_TRAVEL_C9");
    const bool buckme_candidate = candidate_enabled(L"MANDYMENU_BUCKME");
    const bool driving_candidate = candidate_enabled(L"MANDYMENU_DRIVING");
    std::uint32_t ammo_tls_displacement = 0;
    const bool lock_ready = supported(base, {vm_lock_leave}) &&
        ammo_tls_offset(base, vm_lock_enter.digest, ammo_tls_displacement);
    const bool actor_ready = supported(base, {local_player_index, local_player_playing,
        waypoint_detail::switching_player, waypoint_detail::dead_or_dying, entity_from_ref});
    const bool scene_ready = actor_ready && supported(base, {gameplay_camera_active});
    wardrobe_v22::loaded=lock_ready && scene_ready && wardrobe_v22::available(base);
    wardrobe_v22::fault=false;
    if (lock_ready) {
        if (actor_ready && wanted_local::supports(base)) flags |= mask(never_wanted);
        if (ammo_candidate) {
            if (supported(base, {set_reserve, reserve_component, reserve_getter})) flags |= mask(infinite_reserve);
            if (refill_supported(base)) flags |= mask(refill);
        }
        if (ragdoll_candidate && supported(base, {set_can_ragdoll, ragdoll_component, ragdoll_transition,
                                                 ragdoll_set_mode, ragdoll_write_mode})) flags |= mask(no_ragdoll);
        if (vehicle_candidate && supported(base, {current_vehicle, in_vehicle, person_in_seat, entity_from_ref,
                                                 damage_component, can_be_damaged, set_invincible,
                                                 damage_get_or_create, create_damage_component})) flags |= mask(vehicle_god);
        if (vehicle_candidate && supported(base, {current_vehicle, in_vehicle, person_in_seat, entity_from_ref,
                                                  read_tracker_slot, fitted_vehicle_parts, remove_vehicle_part})) flags |= mask(remove_tracker);
        if (travel_candidate && waypoint_supported(base)) flags |= mask(waypoint);
        if (travel_candidate && short_travel_supported(base)) flags |= mask(short_teleport);
        if (travel_candidate && noclip_supported(base)) flags |= mask(noclip);
        if ((resource_candidate || buckme_candidate || driving_candidate) && actor_ready) {
            if (scene_v22::god_supported(base)) flags |= mask(player_god);
            if (scene_ready) {
                if (scene_v22::door_supported(base)) flags |= mask(lock_doors);
                if (scene_v22::weather_supported(base)) flags |= mask(manual_weather);
                if (shape_v22::available(base)) flags |= mask(physique);
                if (wardrobe_v22::loaded && supported(base,{scene_v22::set_flag,scene_v22::set_flag_core,scene_v22::config_store}))
                    flags|=mask(lock_accessories);
            }
            if (resource_candidate && supported(base, {restore_ped_stamina})) flags |= mask(unlimited_stamina);
            if (resource_candidate && supported(base, {focus_enabled, focus_active, charge_focus})) flags |= mask(unlimited_focus);
            if (buckme_candidate && bank_supported(base)) flags |= mask(buckme);
            if (driving_candidate && supported(base, {current_vehicle, in_vehicle, person_in_seat})) {
                if (supported(base, {engine_multiplier, engine_multiplier_impl, visible_damage_vehicle_from_ref})) flags |= mask(vehicle_power);
                if (supported(base, {read_tracker_slot, nitrous_present, nitrous_present_impl, nitrous_level,
                                     nitrous_level_impl, nitrous_powertrain, visible_damage_vehicle_from_ref})) flags |= mask(unlimited_nitrous);
                if (supported(base, {waypoint_detail::is_active, waypoint_detail::coords, waypoint_detail::get_marker_manager,
                    waypoint_detail::get_active_record_coords, is_car_model, is_bike_model, is_bicycle_model,
                    is_quad_model, is_bus_model, drive_node, drive_to_coord, drive_status, drive_cruise, drive_record,
                    drive_clear_tasks, drive_clear_tasks_impl, vehicle_task_component, vehicle_task_cancel_slot, ped_task_component, ped_task_cancel_slot,
                    ped_task_set, ped_task_set_guarded})) flags |= mask(auto_drive);
            }
        }
    }
    shape_v22::state={};
    wardrobe_v22::acc={}; wardrobe_v22::next_accessory=0; scene_v22::no_drops={};
    scene_v22::write_faults=scene_v22::cleanup_blocked=0;
    wardrobe_v22::fault=false;
    scene_v22::doors={}; scene_v22::anti_jack={}; scene_v22::god={};
    scene_v22::health_owner=0; scene_v22::health_entity=0; scene_v22::health_floor=0; scene_v22::weather={};
    reset_noclip();
    reset_waypoint(true);
    waypoint_detail::vehicle_travel_available = (flags & (mask(waypoint) | mask(short_teleport))) &&
        vehicle_travel_supported(base);
    drive_observation = {};
    drive_session = {};
    nitrous_refill = {};
    wanted_local::reset();
    script = {};
    script.base = base;
    script.capabilities = flags;
    script.police_absolve_available = (flags & mask(never_wanted)) && wanted_local::supports_absolve(base);
    script.frame = UINT32_MAX;
    script.ammo_tls_displacement = ammo_tls_displacement;
    npc_projection_ready = lock_ready && supported(base, {npc_screen, npc_screen_impl});
    script.vehicle_seats_available = lock_ready && supported(base, {model_seats, model_seats_impl});
    script.vehicle_body_requested = body_candidate && (flags & mask(vehicle_god));
    script.vehicle_body_flags = script.vehicle_body_requested ? supported_vehicle_body_flags(base) : 0;
    script.vehicle_body_available = script.vehicle_body_flags != 0;
    if (script.vehicle_body_available && candidate_enabled(L"MANDYMENU_VEHICLE_COMPLETE") &&
        supported(base, {vehicle_can_break, vehicle_can_break_impl, vehicle_physics_lookup, vehicle_break_writer})) {
        flags |= mask(vehicle_complete);
        script.capabilities = flags;
    }
    return flags;
}

extern "C" int mandy_v23_vehicle_seats(std::uintptr_t base, std::uint64_t model) noexcept {
    if (script.base != base || !game_foreground()) return 0;
    if (!script.vehicle_seats_available || !ammo_lock_usable() || script.disabled || !model) return -1;
    if (ammo_thread_id() == UINT32_MAX) return 0;
    __try {
        return with_ammo_lock(base, [&] {
            if (guarded_ammo_vm<std::int32_t>(base, script_id) <= 0 ||
                guarded_ammo_vm<std::uint8_t>(base, network_script)) return 0;
            const auto seats = guarded_ammo_vm<std::int32_t>(base, model_seats, model);
            return seats >= 1 && seats <= 64 ? seats : -1;
        });
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        script.vehicle_seats_available = false;
        return -1;
    }
}

extern "C" int mandy_v22_wardrobe_ready(std::uintptr_t base) noexcept {
    return wardrobe_v22::safe(base);
}
extern "C" int mandy_v22_worn(std::uintptr_t base,const wardrobe_v22::Target* target,wardrobe_v22::Piece* out,std::uint32_t capacity) noexcept {
    return wardrobe_v22::call(base,[&]{ return wardrobe_v22::capture(base,*target,out,capacity); });
}
extern "C" int mandy_v22_gender(std::uintptr_t base,const wardrobe_v22::Target* target) noexcept {
    return wardrobe_v22::call(base,[&]{ return wardrobe_v22::gender(wardrobe_v22::entity(base,*target)); });
}
extern "C" int mandy_v22_build_piece(std::uintptr_t base,const wardrobe_v22::Target* target,std::uint32_t item,std::uint32_t pack,wardrobe_v22::Piece* out) noexcept {
    return wardrobe_v22::call(base,[&]{ return wardrobe_v22::build_piece(base,*target,item,pack,*out)?1:0; });
}
extern "C" int mandy_v22_put_piece(std::uintptr_t base,const wardrobe_v22::Target* target,const wardrobe_v22::Piece* item,int current_only) noexcept {
    return wardrobe_v22::call(base,[&]{ return wardrobe_v22::put_piece(base,*target,*item,current_only!=0); });
}
extern "C" int mandy_v22_take_piece(std::uintptr_t base,const wardrobe_v22::Target* target,const wardrobe_v22::Piece* item) noexcept {
    return wardrobe_v22::call(base,[&]{ return wardrobe_v22::remove(base,*target,*item)?1:0; });
}
extern "C" int mandy_v22_look_key(std::uintptr_t base,const wardrobe_v22::Target* target,unsigned index,std::uint64_t* out) noexcept {
    return wardrobe_v22::call(base,[&]{
        wardrobe_v22::Key key{};
        if(!wardrobe_v22::model_look(base,*target,index,key)) return 0;
        *out=key.lo;
        return 1;
    });
}
extern "C" int mandy_v22_put_look(std::uintptr_t base,const wardrobe_v22::Target* target,unsigned index,std::uint64_t expected) noexcept {
    return wardrobe_v22::call(base,[&]{ return wardrobe_v22::apply_look(base,*target,index,expected); });
}
extern "C" int mandy_v22_stock_bank(std::uintptr_t base,std::uint64_t model,unsigned index,
                                  std::uint64_t look_lo,std::uint32_t look_hi) noexcept {
    return wardrobe_v22::call(base,[&]{
        return wardrobe_v22::stock_bank(base,model,index,{look_lo,look_hi,0})?1:0;
    });
}
extern "C" int mandy_v22_stock_probe(std::uintptr_t base,const wardrobe_v22::Target* target,
                                   std::uint64_t look_lo,std::uint32_t look_hi,
                                   std::uint64_t hat_lo,std::uint32_t hat_hi) noexcept {
    return wardrobe_v22::call(base,[&]{
        return wardrobe_v22::stock_probe(base,*target,{look_lo,look_hi,0},{hat_lo,hat_hi,0});
    });
}
extern "C" int mandy_v22_test_leases() noexcept { return scene_v22::check_leases(); }

extern "C" int mandy_v34_test_travel() noexcept {
    using namespace waypoint_detail;
    Position destination{};
    const Position start{200.0f, 80.0f, 25.0f};
    const Position forward{3.0f, 4.0f, 12.0f};
    if (!short_destination(start, forward, 1, destination) ||
        destination.x != 203.0f || destination.y != 84.0f || destination.z != 25.0f) return __LINE__;
    if (!short_destination(start, forward, 2, destination) ||
        destination.x != 197.0f || destination.y != 76.0f || destination.z != 25.0f) return __LINE__;
    if (!short_destination(start, {}, 3, destination) ||
        destination.x != 200.0f || destination.y != 80.0f || destination.z != 30.0f) return __LINE__;
    if (short_destination(start, {0.0f, 0.0f, 1.0f}, 1, destination) ||
        short_destination({0.0f, 0.0f, -205.0f}, forward, 3, destination) ||
        short_destination({32767.0f, 0.0f, 30.0f}, forward, 1, destination) ||
        short_destination(start, {std::nanf(""), 0.0f, 1.0f}, 2, destination) ||
        !short_destination({0.0f, 0.0f, -201.0f}, forward, 3, destination) ||
        destination.z != -196.0f) return __LINE__;
    float offset = 0;
    if (!vehicle_origin_height({-1.0f, -2.0f, -0.5f}, {1.0f, 2.0f, 1.5f}, offset) || offset != 0.5f ||
        vehicle_origin_height({-1.0f, -2.0f, std::nanf("")}, {1.0f, 2.0f, 1.5f}, offset) ||
        vehicle_origin_height({-1.0f, -2.0f, -0.5f}, {1.0f, 2.0f, -1.0f}, offset) ||
        !heading_preserved({0, 1, 0}, {0, 0.98f, 0.2f}) || heading_preserved({0, 1, 0}, {1, 0, 0}))
        return __LINE__;
    if (action_mask(waypoint, 0) != mask(waypoint) || action_mask(waypoint, 1) ||
        action_mask(short_teleport, 0) || action_mask(short_teleport, 4) ||
        action_mask(short_teleport, 1) != mask(short_teleport) ||
        action_mask(short_teleport, 2) != mask(short_teleport) ||
        action_mask(short_teleport, 3) != mask(short_teleport))
        return __LINE__;
    const GameRef player_ref_test{10, 11}, other_ped{12, 13};
    const Transport original{player_ref_test, {{14, 15}, 100, 0, 0x0084001D}, 200};
    auto reused = original;
    reused.car.handle += 1u << 22;
    if (original.same(reused) || original.same({player_ref_test, {}, 0}) ||
        actual_driver(player_ref_test, {}) || actual_driver(player_ref_test, other_ped) ||
        !actual_driver(player_ref_test, original.ped)) return __LINE__;
    const Marker marker{300, 301, {20.0f, 45.0f, 2.0f}};
    auto edited = marker;
    edited.point.x += 1.0f;
    if (marker.same(edited) || marker.same({}) ||
        next({true, false, false, false, false}) != Step::waiting ||
        next({true, false, true, false, false}) != Step::move ||
        next({false, false, true, false, false}) != Step::changed ||
        next({true, true, true, false, false}) != Step::no_landing) return __LINE__;
    Seats seats{};
    seats.count = 2;
    seats.occupants[0] = player_ref_test;
    seats.occupants[1] = other_ped;
    auto changed_seat = seats;
    changed_seat.occupants[1] = {};
    if (!seats.same(seats) || seats.same(changed_seat)) return __LINE__;
    const Action drive{5, 6, 1500, 0x00460015, start, short_teleport, 1, original.car.entity, original.car.handle};
    Session trip{drive, marker, original, 0, 0, false, unconfirmed_v34};
    auto stale_request = drive;
    stale_request.tracker_handle = reused.car.handle;
    auto foot = drive;
    foot.tracker_entity = 0;
    foot.tracker_handle = 0;
    auto marked_drive = drive;
    marked_drive.kind = waypoint;
    marked_drive.preset = 0;
    auto marked_foot = marked_drive;
    marked_foot.tracker_entity = 0;
    marked_foot.tracker_handle = 0;
    const Position distant{700.0f, 150.0f, 75.0f};
    if (travel_requires_capture_range(marked_drive) || travel_requires_capture_range(drive) ||
        travel_requires_capture_range(foot) || !travel_requires_capture_range(marked_foot) ||
        within_capture_range(distant, marked_foot.position) || !within_capture_range({225.0f, 80.0f, 33.0f}, start))
        return __LINE__;
    if (!trip.same(drive) || trip.same(stale_request) || trip.same(foot) ||
        travel_gate(foot, 1000, true, false, false, applied_v34) != waypoint_noclip_v34 ||
        travel_gate(drive, 1000, true, false, false, applied_v34) != applied_v34 ||
        travel_gate(drive, 1000, false, true, false, applied_v34) != pending_v34 ||
        travel_gate(drive, 1000, false, false, true, applied_v34) != pending_v34 ||
        travel_gate(drive, 1500, false, false, true, applied_v34) != travel_drive_busy_v34 ||
        travel_gate(drive, 1000, false, false, false, waypoint_changed_v34) != waypoint_changed_v34)
        return __LINE__;
    ScriptOutput out{};
    unsigned moves = 0;
    const auto move = [&] { ++moves; };
    if (submit_travel(trip, out, move, [] { return false; }) != unconfirmed_v34 ||
        submit_travel(trip, out, move, [] { return true; }) != unconfirmed_v34 ||
        moves != 1 || out.progress != 3) return __LINE__;
    Session next_trip{foot, {}, {}, 0, 0, false, unconfirmed_v34};
    if (submit_travel(next_trip, out, move, [] { return true; }) != applied_v34 || moves != 2) return __LINE__;
    DriveSession stopping{};
    stopping.submitted = true;
    stopping.record = 501;
    stopping.event = 42;
    unsigned native_clears = 0;
    const auto stop_frame = [&](ULONGLONG now, const DriveTaskSnapshot& observation) {
        const auto input = travel_stop_input(drive_live_input, applied_v34, stopping.cancel_requested);
        if (input & drive_stop_input) {
            stopping.cancel_requested = true;
            if (now >= stopping.next_clear) stopping.native_release_at = 0;
        }
        if (now < stopping.next_clear) return false;
        const auto permitted = may_clear_submitted_route(stopping, observation);
        if (release_native_allowed(stopping.native_release_at != 0, true, true, permitted)) {
            stopping.native_release_at = now;
            stopping.next_clear = now + 750;
            ++native_clears;
            return false;
        }
        stopping.next_clear = now + 125;
        return !stopping.task && stopping.native_release_at != 0 && observation.known && !active_route_record(observation);
    };
    const DriveTaskSnapshot pending_route{501, 0, 0, 42, true}, released_route{0, 0, 0, 0, true};
    if (stop_frame(1000, pending_route) || stop_frame(1750, pending_route) || !stop_frame(1875, released_route) ||
        native_clears != 1 || stopping.native_release_at != 1000 || stopping.next_clear != 2000) return __LINE__;
    if (travel_stop_input(drive_live_input, waypoint_changed_v34, false) != drive_live_input ||
        travel_stop_input(drive_stop_input, applied_v34, true) != drive_stop_input) return __LINE__;
    if (travel_ready_status(applied_v34, false, true, false) != waypoint_noclip_v34 ||
        travel_ready_status(applied_v34, true, true, false) != applied_v34 ||
        travel_ready_status(applied_v34, true, true, true) != pending_v34 ||
        travel_ready_status(drive_no_marker_v34, true, false, true) != drive_no_marker_v34 ||
        travel_fault_mask(waypoint, 3) != (mask(waypoint) | mask(short_teleport)) ||
        travel_fault_mask(short_teleport, 3) != (mask(waypoint) | mask(short_teleport)) ||
        travel_fault_mask(short_teleport, 0) != mask(short_teleport)) return __LINE__;
    return 0;
}

extern "C" int mandy_v34_capture_action(std::uintptr_t base, std::uint32_t kind, std::uint32_t preset,
                                        Action* action) noexcept {
    if (script.base != base || !(script.capabilities & action_mask(kind, preset)) || script.disabled) {
        return unavailable_v34;
    }
    __try {
        if (!game_foreground()) return not_ready_v34;
        const auto token = player_token(base);
        const auto ped = valid_ped(base, token.handle);
        if (!token.player || !ped) return not_ready_v34;
        const auto position = ped_position(ped);
        if (!valid_position(position)) return not_ready_v34;
        const auto timeout = kind == waypoint ? 5000u : kind == buckme ? 3000u : 1500u;
        const auto now = GetTickCount64();
        const auto target = kind == remove_tracker ? script.tracker_target :
            kind == auto_drive ? drive_observation.car : ToggleTarget{};
        if (kind == auto_drive && !drive_tracked() && (!target.entity || now - drive_observation.sampled > 750 ||
            drive_observation.player.entity != ped || valid_entity(base, target.handle, vehicle_kind) != target.entity))
            return not_ready_v34;
        if (kind == remove_tracker && (!target.entity || now - script.tracker_observed > 250 ||
                                      valid_entity(base, target.handle, vehicle_kind) != target.entity)) return not_ready_v34;
        *action = {token.player, ped, now + timeout, token.handle, position, kind, preset,
                   target.entity, target.handle};
        if (travel_action(kind)) return capture_travel(base, *action, now);
        if (kind == buckme && (!script.buckme_observed_query || ped != script.buckme_observed_owner.ped ||
                               token.handle != script.buckme_observed_owner.handle)) return not_ready_v34;
        return applied_v34;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return not_ready_v34;
    }
}

extern "C" int mandy_v34_test_resource_refills() noexcept {
    ResourceRefill state{};
    unsigned writes = 0, checks = 0;
    bool controlled = true, unlocked = false, active = true, changed = false;
    const auto frame = [&](bool enabled, bool foreground, ULONGLONG now) {
        checks = 0;
        return refill_resource(state, enabled, foreground, now, 250,
            [&] { return controlled && (++checks == 1 || !changed); },
            [&] { return unlocked; }, [&] { return active; }, [&] { ++writes; });
    };
    if (frame(false, true, 0) != applied_v34 || writes || checks) return __LINE__;
    if (frame(true, true, 100) != focus_locked_v34 || writes) return __LINE__;
    unlocked = true;
    if (frame(true, true, 200) != focus_locked_v34 || writes || checks) return __LINE__;
    active = false;
    if (frame(true, true, 350) != applied_v34 || writes) return __LINE__;
    active = true;
    controlled = false;
    if (frame(true, true, 600) != not_ready_v34 || writes) return __LINE__;
    controlled = true;
    changed = true;
    if (frame(true, true, 850) != not_ready_v34 || writes) return __LINE__;
    changed = false;
    if (frame(true, true, 1100) != applied_v34 || writes != 1) return __LINE__;
    if (frame(true, false, 1150) != not_ready_v34 || writes != 1 || checks) return __LINE__;
    if (frame(false, true, 1200) != applied_v34 || writes != 1 || checks) return __LINE__;
    if (frame(true, true, 1250) != applied_v34 || writes != 2) return __LINE__;
    return 0;
}

extern "C" int mandy_v34_test_tracker(unsigned scenario) noexcept {
    constexpr auto tracked = 0x3A402C7Eu;
    const ToggleTarget current{{1, 2}, 10, 0, 100};
    if (!tracker_snapshot_current(current, 10, 100) || tracker_snapshot_current(current, 10, 101) ||
        tracker_snapshot_current(current, 11, 100) || tracker_readback(0, tracked) != tracked ||
        tracker_readback(tracked, 0x6CFDDD3Eu) != UINT32_MAX ||
        tracker_readback(0, UINT32_MAX) != UINT32_MAX || tracker_readback(0, 0) != 0) return __LINE__;
    std::uint32_t slot = scenario == 1 ? 0u : scenario == 2 ? UINT32_MAX : tracked;
    unsigned writes = 0, reads = 0;
    const auto result = remove_current_tracker([&] { ++reads; return slot; },
        [&] { return scenario != 3 && !(scenario == 6 && writes) && !(scenario == 7 && reads > 1); },
        [&](std::uint32_t item) {
            if (item == tracked) ++writes;
            if (scenario != 4) slot = scenario == 5 ? 0x6CFDDD3Eu : 0u;
        });
    constexpr V34Status expected[]{applied_v34, tracker_absent_v34, unconfirmed_v34, not_ready_v34,
                                   unconfirmed_v34, unconfirmed_v34, unconfirmed_v34, unconfirmed_v34};
    return scenario < 8 && result == expected[scenario] && writes == (scenario == 0 || scenario >= 4) ? 0 : __LINE__;
}

extern "C" std::uint32_t mandy_v34_test_preset_id(std::uint32_t index) noexcept {
    return preset_id(index);
}

extern "C" bool mandy_v34_test_decode_reserve(std::uint8_t encoded, std::uint8_t key) noexcept {
    return reserve_flag(encoded, key);
}

extern "C" int mandy_v34_test_vehicle_god(unsigned scenario) noexcept {
    ToggleTarget first{{1, 2}, 10, scenario >= 9 ? 0u : 20u, 0x80040000};
    const ToggleTarget second{{1, 3}, 10, 21, 0x80440000};
    const GameRef player_entity{5, 6};
    const GameRef passenger{5, 7};
    ToggleState state{};
    ToggleRead values[]{scenario == 1 ? ToggleRead::on : ToggleRead::off, ToggleRead::off};
    if (scenario == 10) values[0] = ToggleRead::unreadable;
    unsigned writes[2]{};
    ULONGLONG now = 1000;
    bool obstruct_restore = false;
    const auto step = [&](bool desired, const ToggleTarget& car, GameRef occupant, bool context_active = true) {
        const auto current = context_active && actual_driver(player_entity, occupant) ? car : ToggleTarget{};
        const auto request = vehicle_god_request(desired ? 1 : 0, context_active);
        return reconcile_vehicle_god(state, request, current, now, [&](const ToggleTarget& target) {
            if (target.handle != first.handle) return values[1];
            return target.component == first.component ? values[0] : ToggleRead::unreadable;
        }, [&](const ToggleTarget& target, bool enabled) {
            const auto index = target.handle == first.handle ? 0 : 1;
            ++writes[index];
            if (obstruct_restore && !enabled) return ToggleWrite::failed;
            if (index == 0 && enabled && !first.component) {
                if (scenario == 11) return ToggleWrite::written;
                first.component = 20;
                state.target.component = first.component;
            }
            values[index] = enabled ? ToggleRead::on : ToggleRead::off;
            return ToggleWrite::written;
        });
    };
    if (step(true, first, passenger) != not_ready_v34 || state.tracked() || writes[0]) return __LINE__;
    const auto activated = step(true, first, player_entity);
    if (scenario == 10)
        return activated == not_ready_v34 && !state.tracked() && writes[0] == 0 && !first.component ? 0 : __LINE__;
    if (scenario == 11)
        return activated == unconfirmed_v34 && state.tracked() && !first.component &&
            step(true, first, player_entity) == unconfirmed_v34 && writes[0] == 1 ? 0 : __LINE__;
    if (activated != applied_v34) return __LINE__;
    if (scenario == 1) {
        if (state.tracked() || step(false, first, {}) != applied_v34 || writes[0] || values[0] != ToggleRead::on)
            return __LINE__;
        if (step(true, second, player_entity) != applied_v34 || writes[1] != 1 || values[0] != ToggleRead::on) return __LINE__;
        return 0;
    }
    if (!state.tracked() || writes[0] != 1 || values[0] != ToggleRead::on) return __LINE__;
    switch (scenario) {
    case 0:
        // 同一辆车换乘客座，关闭和失焦都必须先恢复上一笔写入。
        if (step(true, first, player_entity) != applied_v34 || writes[0] != 1) return __LINE__;
        if (step(true, first, passenger) != pending_v34 || state.tracked() || writes[0] != 2 ||
            values[0] != ToggleRead::off) return __LINE__;
        if (step(true, first, passenger) != not_ready_v34 || writes[0] != 2) return __LINE__;
        if (step(true, first, player_entity) != applied_v34 || writes[0] != 3) return __LINE__;
        if (step(false, first, {}) != applied_v34 || state.tracked() || writes[0] != 4 || values[0] != ToggleRead::off)
            return __LINE__;
        return 0;
    case 2:
        values[0] = ToggleRead::unreadable;
        if (step(true, second, player_entity) != unconfirmed_v34 || !state.tracked() || writes[1]) return __LINE__;
        values[0] = ToggleRead::on;
        obstruct_restore = true;
        if (step(true, second, player_entity) != unconfirmed_v34 || writes[0] != 2 || writes[1]) return __LINE__;
        now += ped_toggle_restore_interval_ms;
        if (step(true, second, player_entity) != unconfirmed_v34 || writes[0] != 3 || writes[1]) return __LINE__;
        now += ped_toggle_restore_interval_ms;
        if (step(true, second, player_entity) != unconfirmed_v34 || writes[0] != 4 || writes[1]) return __LINE__;
        now += ped_toggle_restore_interval_ms;
        if (step(true, second, player_entity) != unconfirmed_v34 || writes[0] != 4 || writes[1]) return __LINE__;
        values[0] = ToggleRead::off;
        if (step(true, second, player_entity) != pending_v34 || state.tracked() || writes[1]) return __LINE__;
        return step(true, second, player_entity) == applied_v34 && writes[1] == 1 ? 0 : __LINE__;
    case 3:
        // 游戏自行撤回无敌时，等待同代而不重写。验证新代后继续保留开启请求。
        values[0] = ToggleRead::off;
        if (step(true, first, player_entity) != unconfirmed_v34 || state.tracked() || writes[0] != 1) return __LINE__;
        if (step(true, first, player_entity) != unconfirmed_v34 || writes[0] != 1) return __LINE__;
        return step(true, second, player_entity) == applied_v34 && writes[1] == 1 ? 0 : __LINE__;
    case 4:
        values[0] = ToggleRead::gone;
        if (step(true, second, player_entity) != pending_v34 || state.tracked() || writes[0] != 1 || writes[1]) return __LINE__;
        return step(true, second, player_entity) == applied_v34 && writes[1] == 1 ? 0 : __LINE__;
    case 5:
        values[0] = ToggleRead::off;
        if (step(true, first, player_entity) != unconfirmed_v34 || writes[0] != 1) return __LINE__;
        step(true, first, player_entity, false);
        if (step(true, first, player_entity) != unconfirmed_v34 || writes[0] != 1) return __LINE__;
        if (step(false, first, player_entity) != applied_v34 || writes[0] != 1) return __LINE__;
        return step(true, first, player_entity) == applied_v34 && writes[0] == 2 ? 0 : __LINE__;
    case 6:
        values[0] = ToggleRead::off;
        step(true, first, player_entity, false);
        if (step(true, first, player_entity) != unconfirmed_v34 || writes[0] != 1) return __LINE__;
        return step(true, second, player_entity) == applied_v34 && writes[1] == 1 ? 0 : __LINE__;
    case 7:
        values[0] = ToggleRead::off;
        step(true, first, passenger);
        if (step(true, first, player_entity) != unconfirmed_v34 || writes[0] != 1) return __LINE__;
        return step(true, second, player_entity) == applied_v34 && writes[1] == 1 ? 0 : __LINE__;
    case 8:
        step(true, first, player_entity, false);
        if (state.tracked() || writes[0] != 2 || values[0] != ToggleRead::off) return __LINE__;
        return step(true, first, player_entity) == applied_v34 && writes[0] == 3 ? 0 : __LINE__;
    case 9:
        if (state.target.component != 20 || step(true, first, player_entity) != applied_v34 || writes[0] != 1)
            return __LINE__;
        return step(false, first, {}) == applied_v34 && !state.tracked() && values[0] == ToggleRead::off &&
            first.component == 20 && writes[0] == 2 ? 0 : __LINE__;
    case 12:
        first.component = 30;
        return step(true, second, player_entity) == unconfirmed_v34 && state.tracked() &&
            state.target.component == 20 && writes[0] == 1 && !writes[1] ? 0 : __LINE__;
    default:
        return __LINE__;
    }
}

static_assert(!actual_driver({}, {}) && !actual_driver({1, 2}, {1, 3}) && actual_driver({1, 2}, {1, 2}));
static_assert(vehicle_god_request(1, false) == VehicleGodRequest::suspended &&
              vehicle_god_request(2, true) == VehicleGodRequest::suspended &&
              vehicle_god_request(0, false) == VehicleGodRequest::off);
static_assert(read_vehicle_damage_flag(0x80, 1) == ToggleRead::off);
static_assert(read_vehicle_damage_flag(0x90, 0) == ToggleRead::on);
static_assert(read_vehicle_damage_flag(0x80, 0) == ToggleRead::unreadable);

extern "C" int mandy_v34_test_vehicle_god_fault(unsigned scenario) noexcept {
    constexpr auto features = mask(vehicle_god) | mask(refill) | mask(no_ragdoll);
    std::uint32_t capabilities = features;
    const ToggleTarget target{{1, 2}, 10, 20, 0x80040000};
    const ToggleTarget empty{{1, 2}, 10, 0, 0x80040000};
    ToggleState state{};
    bool fail_read = scenario == 2;
    bool invincible = fail_read;
    unsigned writes = 0;
    std::uintptr_t component = fail_read ? target.component : 0;
    if (fail_read) {
        state.target = target;
        state.phase = TogglePhase::enabling;
    }
    const auto read = [&](const ToggleTarget& bound) {
        if (fail_read) RaiseException(0xE04D3502u, 0, 0, nullptr);
        if (bound.component != component) return ToggleRead::unreadable;
        return invincible ? ToggleRead::on : ToggleRead::off;
    };
    const auto step = [&](VehicleGodRequest request, const ToggleTarget& current) {
        return guard_vehicle_god(state, capabilities, [&](volatile bool& attempted) {
            return reconcile_vehicle_god(state, request, current, 1000, read,
                [&](const ToggleTarget& bound, bool enabled) {
                    return apply_vehicle_god_flag(state, bound, enabled, attempted, [&](std::uintptr_t) {
                        if (scenario == 0) RaiseException(0xE04D3502u, 0, 0, nullptr);
                        component = target.component;
                        invincible = scenario == 3;
                        return component;
                    }, [&](const ToggleTarget& attached) {
                        return scenario == 4 ? ToggleRead::unreadable : read(attached);
                    }, [&](const ToggleTarget& attached, bool set) {
                        if (!state.target.same(attached)) return;
                        ++writes;
                        invincible = set;
                        if (set && scenario == 1) RaiseException(0xE04D3502u, 0, 0, nullptr);
                    });
                });
        });
    };

    const auto status = step(VehicleGodRequest::on, fail_read ? target : empty);
    if (scenario == 3 || scenario == 4) {
        return status == (scenario == 3 ? applied_v34 : not_ready_v34) && !state.tracked() &&
            capabilities == features && !writes && invincible == (scenario == 3) ? 0 : __LINE__;
    }
    if (capabilities != (features & ~mask(vehicle_god))) return __LINE__;
    if (scenario == 0) return status == unavailable_v34 && !state.tracked() && !invincible && !writes ? 0 : __LINE__;
    if (status != unconfirmed_v34 || !state.tracked() || !state.target.same(target) || !invincible) return __LINE__;
    fail_read = false;
    const auto before_restore = writes;
    return step(VehicleGodRequest::off, {}) == applied_v34 && !state.tracked() && !invincible &&
        writes == before_restore + 1 ? 0 : __LINE__;
}

extern "C" int mandy_v34_test_vehicle_body_handoff() noexcept {
    const ToggleTarget previous{{1, 2}, 10, 20, 30};
    const ToggleTarget next{{1, 3}, 11, 21, 31};
    ToggleState cleared_by_game{previous, TogglePhase::idle, true};
    V34Status idle = unavailable_v34;
    if (!idle_vehicle_effect(cleared_by_game, VehicleGodRequest::suspended, idle) ||
        idle != pending_v34 || !cleared_by_game.blocked ||
        !idle_vehicle_effect(cleared_by_game, VehicleGodRequest::off, idle) ||
        idle != applied_v34 || cleared_by_game.blocked || cleared_by_game.target.entity) return __LINE__;
    auto body = ToggleState{previous, TogglePhase::active};
    ToggleState god{};
    unsigned writes = 0;
    auto invincible = false;
    const auto read = [&](const ToggleTarget&) { return invincible ? ToggleRead::on : ToggleRead::off; };
    const auto write = [&](const ToggleTarget&, bool enabled) {
        invincible = enabled;
        ++writes;
        return ToggleWrite::written;
    };
    const auto step = [&](ToggleState& state, const ToggleState& other, const ToggleTarget& current) {
        return reconcile_vehicle_god(state, VehicleGodRequest::on, current, 1000, read, write, true, &other);
    };
    if (step(god, body, next) != pending_v34 || god.tracked() || writes) return __LINE__;
    auto same_vehicle = previous;
    ++same_vehicle.component;
    if (vehicle_handoff_required(same_vehicle, previous) || !vehicle_handoff_required(next, previous) ||
        vehicle_handoff_required({}, previous)) return __LINE__;
    if (step(god, body, same_vehicle) != applied_v34 || !god.tracked() || writes != 1) return __LINE__;
    body = {};
    if (step(body, god, next) != pending_v34 || body.tracked() || writes != 1) return __LINE__;
    god = {};
    invincible = false;
    if (step(body, god, next) != applied_v34 || !body.tracked() || writes != 2) return __LINE__;
    return 0;
}

extern "C" int mandy_v34_test_vehicle_body(unsigned scenario) noexcept {
    const ToggleTarget car{{1, 2}, 10, scenario == 0 ? 0u : 20u, 30};
    const ToggleTarget next{{2, 3}, 11, 21, 31};
    constexpr auto protection = visible_damage_flag | vehicle_fire_flags | strong_vehicle_flag | unbreakable_lights_flag;
    constexpr auto other_bits = 0x4041A440u;
    constexpr auto protected_flags = other_bits | (protection & ~visible_damage_flag);
    const auto original = scenario == 1 ? protected_flags : other_bits | visible_damage_flag | disable_tank_fire_flag;
    auto flags = original;
    VehicleBodyProtection body{};
    unsigned reads = 0, writes = 0;
    bool available = true;
    const auto step = [&](VehicleGodRequest request, const ToggleTarget& target, ULONGLONG now, bool can_write = true) {
        return guard_vehicle_body(body, available, [&] {
            return reconcile_vehicle_body(body, request, target, protection, now,
                [&](const ToggleTarget& source, std::uint32_t& observed) {
                ++reads;
                if (scenario == 3 && reads == 1) RaiseException(0xE0003410ul, 0, 0, nullptr);
                if (!source.same(car)) return ToggleRead::unreadable;
                observed = flags;
                return ToggleRead::on;
            }, [&](const ToggleTarget& source, std::uint32_t before, std::uint32_t after) {
                if (!source.same(car) || before != flags || !can_write) return false;
                ++writes;
                flags = after;
                if (scenario == 4 && writes == 1) RaiseException(0xE0003410ul, 0, 0, nullptr);
                return true;
            }, [&](const ToggleTarget& source) { return source.same(car); });
        });
    };
    if (applicable_vehicle_body_flags(protection, 0x180000 | 4) != protection ||
        applicable_vehicle_body_flags(protection, 0x100000) != (protection & ~vehicle_fire_flags)) return __LINE__;
    const auto start = step(VehicleGodRequest::on, car, 1000);
    switch (scenario) {
    case 0:
        return start == not_ready_v34 && vehicle_protection_status(applied_v34, start) == unconfirmed_v34 &&
            !body.tracked() && reads == 0 && writes == 0 ? 0 : __LINE__;
    case 1:
        return start == applied_v34 && !body.tracked() && step(VehicleGodRequest::off, {}, 1000) == applied_v34 &&
            writes == 0 && flags == original ? 0 : __LINE__;
    case 2:
        if (start != applied_v34 || !body.tracked() || flags != protected_flags || writes != 1) return __LINE__;
        if (step(VehicleGodRequest::on, car, 1000) != applied_v34 || writes != 1) return __LINE__;
        if (step(VehicleGodRequest::on, next, 1000, false) != unconfirmed_v34 || !body.tracked() || writes != 1)
            return __LINE__;
        flags |= 0x80;
        return step(VehicleGodRequest::on, next, 2000) == pending_v34 && !body.tracked() &&
            writes == 2 && flags == (original | 0x80) ? 0 : __LINE__;
    case 3:
        return start == unavailable_v34 && !available && !body.tracked() && writes == 0 && flags == original ? 0 : __LINE__;
    case 4:
        if (start != unconfirmed_v34 || available || !body.tracked() || flags != protected_flags) return __LINE__;
        return step(VehicleGodRequest::suspended, {}, 1000) == pending_v34 && !body.tracked() &&
            writes == 2 && flags == original ? 0 : __LINE__;
    default:
        return __LINE__;
    }
}

extern "C" int mandy_v34_test_ragdoll_lifecycle() noexcept {
    const ToggleTarget first{{1, 2}, 10, 20, 30};
    const ToggleTarget second{{1, 3}, 11, 21, 31};
    ToggleState state{};
    std::uint32_t modes[]{0x100, 2};
    unsigned writes[2]{};
    const auto step = [&](bool desired, const ToggleTarget& target) {
        return reconcile_toggle(state, desired, target, 1000,
            [&](const ToggleTarget& item) { return read_ragdoll_mode(modes[item.same(first) ? 0 : 1]); },
            [&](const ToggleTarget& item, bool enabled) {
                const auto index = item.same(first) ? 0 : 1;
                ++writes[index];
                modes[index] = (modes[index] & ~0xFu) | (enabled ? 0u : 2u);
                return ToggleWrite::written;
            });
    };
    if (step(true, first) != applied_v34 || state.tracked() || writes[0] || modes[0] != 0x100) return __LINE__;
    if (step(false, {}) != applied_v34 || writes[0]) return __LINE__;
    for (const auto other : {1u, 3u, 4u, 5u, 6u, 7u, 15u}) {
        modes[0] = other;
        if (step(true, first) != not_ready_v34 || writes[0] || state.tracked()) return __LINE__;
    }
    modes[0] = 0x102;
    if (step(true, first) != applied_v34 || !state.tracked() || modes[0] != 0x100 || writes[0] != 1) return __LINE__;
    if (step(true, first) != applied_v34 || writes[0] != 1) return __LINE__;
    if (step(false, {}) != applied_v34 || state.tracked() || modes[0] != 0x102 || writes[0] != 2) return __LINE__;
    if (step(true, first) != applied_v34 || modes[0] != 0x100 || writes[0] != 3) return __LINE__;
    modes[0] = 0x106;
    if (step(true, first) != pending_v34 || writes[0] != 3) return __LINE__;
    modes[0] = 0x102;
    if (step(true, first) != pending_v34 || writes[0] != 3) return __LINE__;
    if (step(true, first) != applied_v34 || writes[0] != 4) return __LINE__;
    modes[0] = 0x106;
    if (step(true, second) != pending_v34 || !state.tracked() || writes[0] != 4 || writes[1]) return __LINE__;
    modes[0] = 0x100;
    if (step(true, second) != pending_v34 || state.tracked() || modes[0] != 0x102 || writes[0] != 5 || writes[1]) return __LINE__;
    if (step(true, second) != applied_v34 || !state.tracked() || modes[1] != 0 || writes[1] != 1) return __LINE__;
    if (step(false, {}) != applied_v34 || state.tracked() || modes[1] != 2 || writes[1] != 2) return __LINE__;
    return 0;
}

extern "C" int mandy_v34_test_ragdoll_owner() noexcept {
    std::uint8_t component[0x4B0]{};
    ToggleTarget target{{1, 2}, 0x1000, reinterpret_cast<std::uintptr_t>(component), 30};
    constexpr std::uint32_t normal_mode = 0x202u;
    std::uintptr_t owner = target.entity | 0xFu;
    std::memcpy(component + 8, &owner, sizeof(owner));
    std::memcpy(component + 0x4AC, &normal_mode, sizeof(normal_mode));
    if (read_ragdoll(0, target) != ToggleRead::off) return __LINE__;
    owner = 0x2000u | 0xFu;
    std::memcpy(component + 8, &owner, sizeof(owner));
    return read_ragdoll(0, target) == ToggleRead::unreadable ? 0 : __LINE__;
}

extern "C" int mandy_v34_test_ammo_tls(std::uint32_t scenario) noexcept {
    std::uint8_t bytes[192]{};
    auto* const window = bytes + 64;
    auto* const thunk = bytes + (scenario == 2 ? 0 : 128);
    for (unsigned i = 0; i < 32; ++i) window[i] = static_cast<std::uint8_t>(0x70 + i);
    const std::uint8_t original[]{0x65, 0x48, 0x8B, 0x04, 0x25, 0x58, 0x00, 0x00, 0x00};
    std::memcpy(window + 0x12, original, sizeof(original));
    std::uint64_t expected = 14695981039346656037ull;
    for (unsigned i = 0; i < 32; ++i) expected = (expected ^ window[i]) * 1099511628211ull;
    const std::uint32_t offset = scenario == 0 ? 0 : scenario == 2 ? 40 : 256;
    if (scenario != 0) {
        const auto rel = static_cast<std::int32_t>(thunk - (window + 0x17));
        window[0x12] = 0xE8;
        std::memcpy(window + 0x13, &rel, sizeof(rel));
        const std::uint8_t padding[]{0x0F, 0x1F, 0x40, 0x00};
        std::memcpy(window + 0x17, padding, sizeof(padding));
        std::memcpy(thunk, original, sizeof(original));
        thunk[9] = 0x48;
        thunk[10] = 0x8D;
        thunk[11] = 0x80;
        std::memcpy(thunk + 12, &offset, sizeof(offset));
        thunk[16] = 0xC3;
    }
    switch (scenario) {
    case 3: window[0x17] ^= 1; break;
    case 4: window[31] ^= 1; break;
    case 5: thunk[16] ^= 1; break;
    case 6: thunk[12] |= 1; break;
    case 7: thunk[15] = 0x80; break;
    case 8: window[0x13] ^= 1; break;
    case 9: window[0x12] ^= 1; break;
    case 10: std::memset(thunk + 12, 0, sizeof(offset)); break;
    default: break;
    }
    std::uint32_t found = UINT32_MAX;
    const auto base = reinterpret_cast<std::uintptr_t>(window) - vm_lock_enter.rva;
    const auto accepted = ammo_tls_offset(base, expected, found);
    if (scenario >= 3) return !accepted && found == UINT32_MAX ? 0 : __LINE__;
    if (!accepted || found != offset) return __LINE__;

    constexpr auto owner_index = 0x1454 / sizeof(std::uint32_t);
    std::uint32_t owners[owner_index + 2]{};
    owners[owner_index] = 7;
    owners[owner_index + 1] = 11;
    std::uintptr_t slots[33]{};
    slots[0] = reinterpret_cast<std::uintptr_t>(owners);
    const auto slot_index = found / sizeof(std::uintptr_t);
    if (slot_index) slots[slot_index] = reinterpret_cast<std::uintptr_t>(owners + 1);
    const auto tls = reinterpret_cast<std::uintptr_t>(slots);
    if (ammo_thread_id_at(tls, found) != (slot_index ? 11u : 7u)) return __LINE__;
    slots[slot_index] = 0;
    return ammo_thread_id_at(tls, found) == UINT32_MAX ? 0 : __LINE__;
}

static int test_toggle_pool_slot(unsigned kind) noexcept {
    const std::uint32_t handle = 0x80000000u | (kind << 17);
    std::uint32_t entity[0xA4 / 4]{};
    std::uint32_t mark = 0x20;
    const auto marks = reinterpret_cast<std::uintptr_t>(&mark);
    EntityPoolHeader pool{reinterpret_cast<std::uintptr_t>(entity), sizeof(entity), 1, {}, marks, 0x20};
    const std::uintptr_t pool_entry = reinterpret_cast<std::uintptr_t>(&pool);
    const auto base = reinterpret_cast<std::uintptr_t>(&pool_entry) - entity_pools - kind * 8;
    bool retired = false;
    const auto check = [&] { return valid_entity(base, handle, kind, &retired); };
    entity[0x9C / 4] = handle;
    if (check() != pool.entries || retired) return __LINE__;
    mark = 0x08;
    if (check() || !retired) return __LINE__;
    mark = pool.occupied_mask;
    entity[0x9C / 4] = handle ^ 0x00400000;
    if (check() || !retired) return __LINE__;
    retired = false;
    pool.occupied_mask = 0;
    entity[0x9C / 4] = handle;
    if (check() || retired) return __LINE__;
    pool.occupied_mask = 0x20;
    pool.marks = 0;
    if (check() || retired) return __LINE__;
    pool.marks = marks;
    entity[0x9C / 4] = 0;
    if (check() || retired) return __LINE__;
    return 0;
}

extern "C" int mandy_v34_test_reserve_pool_slot() noexcept { return test_toggle_pool_slot(3); }
extern "C" int mandy_v34_test_vehicle_pool_slot() noexcept { return test_toggle_pool_slot(vehicle_kind); }

extern "C" int mandy_v34_test_empty_vehicle_damage_slot() noexcept {
    std::uint8_t layout[0x50]{};
    const auto base = reinterpret_cast<std::uintptr_t>(layout) - vehicle_component_table;
    std::uint16_t entries[4]{0, 0, 0, UINT16_MAX};
    std::uintptr_t vtable[2]{0, base + create_damage_component.rva};
    const auto factory = reinterpret_cast<std::uintptr_t>(vtable);
    std::uintptr_t factories[2]{0, reinterpret_cast<std::uintptr_t>(&factory)};
    const auto lookup = reinterpret_cast<std::uintptr_t>(entries);
    const auto managers = reinterpret_cast<std::uintptr_t>(factories);
    const std::uint32_t width = 2;
    std::memcpy(layout + 8, &managers, sizeof(managers));
    std::memcpy(layout + 0x14, &width, sizeof(width));
    std::memcpy(layout + 0x20, &lookup, sizeof(lookup));
    layout[0x4F] = 1;
    constexpr std::uint32_t handle = 0x80040001u;
    if (!empty_vehicle_damage_slot(base, handle)) return __LINE__;
    entries[3] = 0;
    if (empty_vehicle_damage_slot(base, handle)) return __LINE__;
    entries[3] = UINT16_MAX;
    vtable[1] += 1;
    if (empty_vehicle_damage_slot(base, handle)) return __LINE__;
    vtable[1] -= 1;
    factories[1] = 0;
    if (empty_vehicle_damage_slot(base, handle)) return __LINE__;
    return 0;
}

extern "C" int mandy_v34_test_reserve_lifecycle(std::uint32_t mode) noexcept {
    const ToggleTarget first{{1, 2}, 10, 20, 30};
    const ToggleTarget second{{1, 3}, 10, 21, 31};
    ToggleState state{};
    ToggleRead values[]{mode == 1 ? ToggleRead::on : ToggleRead::off, ToggleRead::off};
    unsigned writes[2]{};
    bool hide_next_read = false;
    ULONGLONG now = 1000;
    const auto step = [&](bool desired, const ToggleTarget& target) {
        return reconcile_toggle(state, desired, target, now, [&](const ToggleTarget& lookup) {
            if (hide_next_read) {
                hide_next_read = false;
                return ToggleRead::unreadable;
            }
            return values[lookup.same(first) ? 0 : 1];
        }, [&](const ToggleTarget& lookup, bool enabled) {
            const unsigned index = lookup.same(first) ? 0 : 1;
            if (mode == 5 && enabled) {
                values[index] = ToggleRead::on;
                return ToggleWrite::unchanged;
            }
            ++writes[index];
            if (enabled || (mode != 2 && (mode != 4 || writes[index] > 2))) {
                values[index] = enabled ? ToggleRead::on : ToggleRead::off;
            }
            hide_next_read = (mode == 3 && enabled) || (mode == 2 && !enabled);
            return ToggleWrite::written;
        });
    };
    const auto activated = step(true, first);
    switch (mode) {
    case 0:
        if (activated != applied_v34 || step(true, first) != applied_v34 || writes[0] != 1) return __LINE__;
        if (step(true, second) != pending_v34 || values[0] != ToggleRead::off || writes[1] != 0) return __LINE__;
        if (step(true, second) != applied_v34 || values[1] != ToggleRead::on || writes[0] != 2) return __LINE__;
        if (step(false, {}) != applied_v34 || state.tracked() || values[1] != ToggleRead::off || writes[1] != 2) return __LINE__;
        if (step(true, first) != applied_v34) return __LINE__;
        values[0] = ToggleRead::gone;
        if (step(true, second) != pending_v34 || state.tracked() || writes[0] != 3 || writes[1] != 2) return __LINE__;
        return 0;
    case 1:
        return activated == applied_v34 && step(false, {}) == applied_v34 && !state.tracked() &&
            writes[0] == 0 && values[0] == ToggleRead::on ? 0 : __LINE__;
    case 2:
        if (activated != applied_v34 || step(false, {}) != unconfirmed_v34 || !state.tracked()) return __LINE__;
        now += ped_toggle_restore_interval_ms - 1;
        if (step(true, second) != unconfirmed_v34 || writes[0] != 2 || writes[1] != 0) return __LINE__;
        ++now;
        values[0] = ToggleRead::unreadable;
        if (step(true, second) != unconfirmed_v34 || writes[0] != 2 || writes[1] != 0) return __LINE__;
        values[0] = ToggleRead::on;
        if (step(true, second) != unconfirmed_v34 || writes[0] != 3 || writes[1] != 0) return __LINE__;
        now += ped_toggle_restore_interval_ms;
        if (step(true, second) != unconfirmed_v34 || writes[0] != 4 || writes[1] != 0) return __LINE__;
        now += 2 * ped_toggle_restore_interval_ms;
        if (step(true, second) != unconfirmed_v34 || writes[0] != 4 || writes[1] != 0 || !state.tracked()) return __LINE__;
        values[0] = ToggleRead::off;
        return step(false, {}) == applied_v34 && !state.tracked() ? 0 : __LINE__;
    case 3:
        if (activated != unconfirmed_v34 || !state.tracked() || writes[0] != 1) return __LINE__;
        if (step(true, first) != unconfirmed_v34 || state.tracked() || writes[0] != 2 ||
            values[0] != ToggleRead::off) return __LINE__;
        if (step(true, first) != unconfirmed_v34 || writes[0] != 2) return __LINE__;
        return step(false, {}) == applied_v34 ? 0 : __LINE__;
    case 4:
        if (activated != applied_v34 || step(false, {}) != unconfirmed_v34 || !state.tracked()) return __LINE__;
        now += ped_toggle_restore_interval_ms - 1;
        if (step(true, second) != unconfirmed_v34 || writes[0] != 2 || writes[1] != 0) return __LINE__;
        ++now;
        if (step(true, second) != pending_v34 || writes[0] != 3 || writes[1] != 0 || state.tracked()) return __LINE__;
        return step(true, second) == applied_v34 && writes[1] == 1 ? 0 : __LINE__;
    case 5:
        return activated == applied_v34 && step(false, {}) == applied_v34 && !state.tracked() &&
            writes[0] == 0 && values[0] == ToggleRead::on ? 0 : __LINE__;
    default:
        return __LINE__;
    }
}

extern "C" int mandy_v34_test_preset_fault(std::uint32_t* capabilities) noexcept {
    ScriptState state{};
    state.capabilities = *capabilities;
    const auto status = call_preset_native(state, [] {
        RaiseException(0xE0003410ul, 0, 0, nullptr);
        return applied_v34;
    });
    *capabilities = state.capabilities;
    return status;
}

extern "C" int mandy_v34_tick(std::uintptr_t base, const std::uint8_t* settings, const Action* action,
                             ScriptOutput* out) noexcept {
    out->tracked_toggles = script.base == base ? tracked_toggles() : 0;
    if (script.base != base || (script.capabilities == 0 && !out->tracked_toggles)) return unavailable_v34;
    // 旧 hook 在少量栈空间的脚本调用里出现过不稳定，先核对当前线程栈范围。
    ULONG_PTR low = 0, high = 0;
    GetCurrentThreadStackLimits(&low, &high);
    const auto stack = reinterpret_cast<std::uintptr_t>(&low);
    if (stack < low || stack >= high || stack - low < 24576) return pending_v34;
    __try {
        one_frame(base, settings, action, out);
        out->capabilities = script.capabilities;
        out->tracked_toggles = tracked_toggles();
        return applied_v34;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        // 停止其它原生调用，保留同一角色的开关恢复流程。
        script.disabled = true;
        script.capabilities = 0;
        out->tracked_toggles = tracked_toggles();
        return unconfirmed_v34;
    }
}

#include "gameplay_police_v24.hpp"
#define MANDYMENU_POLICE_IDENTITY_NATIVE
#include "gameplay_police_identity_v11.hpp"
#undef MANDYMENU_POLICE_IDENTITY_NATIVE
#include "gameplay_explosion.hpp"
#include "gameplay_checkpoint.hpp"
#include "gameplay_mission_timer_v2.hpp"
#include "gameplay_mission_timer_publish.hpp"
#include "esp_scan.hpp"
#include "esp_cyberware.hpp"
#include "v5_phase1_world.hpp"
#include "v5_phase1_gps_loot.hpp"
#include "v5_phase2_veh_weapons.hpp"
#include "v5_phase3_tactical.hpp"
#include "v5_phase4_sandbox.hpp"

extern "C" int mandy_v34_never_wanted_test() noexcept {
    return wanted_local::test_policy();
}
