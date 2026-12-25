// Xbox 1.0.2.1 的库存交易 ABI。映射参考 Kerosene PR #98（MIT）。
// https://github.com/ACDevkit/Kerosene/pull/98
constexpr GameEntry bank_begin{0x02EC2410, 0x6057E806F0294269ull};
constexpr GameEntry bank_slots{0x008F8C70, 0xA4E08195A77DDD3Aull};
constexpr GameEntry bank_make_change{0x02EBA520, 0xF3989AC386884CECull};
constexpr GameEntry bank_add_change{0x015A4F20, 0x29C2C5BA76F25D60ull};
constexpr GameEntry bank_release_change{0x00BFE920, 0xF5FD39919CB8F469ull};
constexpr GameEntry bank_commit{0x00DAABA0, 0x3F18C7266E10C4C6ull};
constexpr GameEntry bank_free{0x04D9C130, 0xD40B4AD3BFBC4910ull};
constexpr GameEntry bank_count{0x00B1EF00, 0x729200177C064FD5ull};
constexpr std::uint32_t checking_currency = 0x545AA73A;
constexpr std::uint32_t credit_reason = 0xBC9403C8;
constexpr std::size_t bank_slot_size = 0x38;
constexpr std::int64_t bank_probe_amount = 2000000;

struct alignas(16) BankSlots {
    std::uint32_t capacity, count;
    std::uint8_t* data;
    std::uint8_t local[4 * bank_slot_size];
};
static_assert(offsetof(BankSlots, local) == 0x10);

struct BankAccount {
    Identity identity;
    std::uintptr_t query;
    void* definition;
    std::int64_t balance;
};

bool story_bank_model(std::uintptr_t ped) {
    // 与现有 MandyMenu 主角切换使用同一游戏模型记录。
    std::uintptr_t model = 0;
    std::uint64_t hash = 0;
    return ped && read_game_value(ped + 0x20, model) && model && read_game_value(model + 0x60, hash) &&
        (hash == 0xFBF1DAE41545B75Dull || hash == 0x6B13B6B43F959856ull);
}

BankAccount bank_account(std::uintptr_t base) {
    const auto actor = current_resource_player(base);
    if (!actor.entity || !same_resource_player(base, actor) || !story_bank_model(actor.entity)) return {};
    volatile int stage = 0;
    const auto identity = owner(base, stage);
    std::uintptr_t query = 0;
    if (!ready(identity) || identity.ped != actor.entity || identity.handle != actor.token.handle ||
        !checked_function<Ready>(base, inventory_ready)(identity.id, identity.storage) ||
        !read_game_value(identity.inventory + 0x198, query) || !query) return {};
    const auto definition = checked_function<Definition>(base, currency_definition)(checking_currency);
    if (!definition) return {};
    const auto balance = checked_function<std::int64_t (*)(std::uintptr_t, std::uint32_t, std::uint32_t)>(
        base, bank_count.rva)(identity.inventory, cash_item, checking_currency);
    if (balance < 0 || balance > cash_read_ceiling || !still_current(base, identity)) return {};
    return {identity, query, definition, balance};
}

constexpr bool valid_bank_part(std::int64_t limit, std::int64_t planned, std::int64_t part) {
    return part > 0 && planned >= 0 && planned <= limit && part <= limit - planned;
}

bool bank_is_current(std::uintptr_t base, const Action& action, const BankAccount& account) {
    if (!matches_request(base, action)) return false;
    const auto fresh = bank_account(base);
    return fresh.query && fresh.query == account.query && equal(fresh.identity, account.identity) &&
        fresh.balance == account.balance;
}

void release_bank_slots(std::uintptr_t base, const BankSlots& slots) {
    if (slots.data && slots.data != slots.local)
        checked_function<void (*)(const void*)>(base, bank_free.rva)(slots.data);
}

bool find_bank_slots(std::uintptr_t base, const BankAccount& account, std::int64_t amount,
                     BankSlots& slots, std::int64_t& total) {
    slots.capacity = 4;
    slots.data = slots.local;
    const bool found = checked_function<std::uint8_t (*)(std::uintptr_t, std::uint32_t, std::int64_t,
        BankSlots*, void*, void*)>(base, bank_slots.rva)(account.query, cash_item, amount, &slots, account.definition, nullptr) != 0;
    if (!found) return false;
    if (slots.count > slots.capacity || slots.count > 16 || !slots.data) return false;
    for (std::uint32_t index = 0; index < slots.count; ++index) {
        const auto slot = reinterpret_cast<std::uintptr_t>(slots.data + index * bank_slot_size);
        std::uintptr_t first = 0, second = 0;
        std::uint32_t id = 0;
        std::int64_t amount_here = 0;
        if (!read_game_value(slot, first) || !read_game_value(slot + 8, second) ||
            !read_game_value(slot + 0x30, id) || !read_game_value(slot + 0x20, amount_here)) return false;
        if (!id || !first || !second || amount_here <= 0) continue;
        if (!valid_bank_part(amount, total, amount_here)) return false;
        total += amount_here;
    }
    return true;
}

V34Status observe_bank(std::uintptr_t base, ScriptOutput& output) {
    BankSlots slots{};
    script.buckme_observed_owner = {};
    script.buckme_observed_query = 0;
    __try {
        const auto account = bank_account(base);
        if (!account.query) return not_ready_v34;
        std::int64_t room = 0;
        bool known = false;
        __try {
            known = find_bank_slots(base, account, bank_probe_amount, slots, room);
        } __finally {
            release_bank_slots(base, slots);
        }
        if (!known || !still_current(base, account.identity)) return not_ready_v34;
        output.checking = account.balance;
        output.checking_room = room;
        script.buckme_observed_owner = account.identity;
        script.buckme_observed_query = account.query;
        if (room) return applied_v34;
        return account.balance ? account_full_v34 : account_closed_v34;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        script.capabilities &= ~mask(buckme);
        return unavailable_v34;
    }
}

void destroy_unsubmitted_bank_transaction(std::uintptr_t base, std::uintptr_t tx) {
    std::uintptr_t table = 0, destructor = 0;
    if (!read_game_value(tx, table) || !table || !read_game_value(table + 3 * sizeof(void*), destructor) ||
        destructor < base + 0x1000 || destructor >= base + 0x05F41000) {
        script.capabilities &= ~mask(buckme);
        return;
    }
    reinterpret_cast<void (*)(std::uintptr_t, std::uint32_t)>(destructor)(tx, 1);
}

V34Status submit_bank(std::uintptr_t base, const Action& action, const BankAccount& account,
                      const BankSlots& slots, std::int64_t planned, ScriptOutput& output) {
    if (!bank_is_current(base, action, account)) return not_ready_v34;
    const auto tx_begin = checked_function<std::uintptr_t (*)(std::uintptr_t, std::uint32_t, std::uint8_t)>(base, bank_begin.rva);
    auto tx = tx_begin(account.query, credit_reason, 0);
    if (!tx) return not_ready_v34;
    bool submitted = false;
    std::uint32_t added = 0;
    std::int64_t total = 0;
    __try {
      for (std::uint32_t index = 0; index < slots.count; ++index) {
        const auto* slot = slots.data + index * bank_slot_size;
        std::uint32_t id = 0;
        std::int64_t amount = 0;
        std::memcpy(&id, slot + 0x30, sizeof(id));
        std::memcpy(&amount, slot + 0x20, sizeof(amount));
        std::uintptr_t refs[2]{};
        std::memcpy(refs, slot, sizeof(refs));
        if (!id || amount <= 0 || !refs[0] || !refs[1]) continue;
        if (!valid_bank_part(planned, total, amount)) return not_ready_v34;
        alignas(16) std::uint8_t change[0x200]{};
        alignas(16) std::uint8_t item_id[16]{};
        std::memcpy(item_id, reinterpret_cast<const void*>(base + 0x0ABB6900), sizeof(item_id));
        using MakeChange = void (*)(void*, std::uint32_t, std::int64_t, const void*, std::uint32_t,
            std::uint8_t, std::uint32_t, const void*, std::uint64_t, std::uint8_t);
        checked_function<MakeChange>(base, bank_make_change.rva)(change, cash_item, amount, slot, id, 0,
            credit_reason, item_id, 0, 1);
        __try {
            checked_function<void (*)(std::uintptr_t, void*, std::uint8_t)>(base, bank_add_change.rva)(tx, change, 0);
        } __finally {
            checked_function<void (*)(void*)>(base, bank_release_change.rva)(change);
        }
        ++added;
        total += amount;
      }
      std::uint32_t change_count = 0, none = 0;
      if (!read_game_value(tx + 0x16C, change_count) || !read_game_value(base + 0x0AB3CD80, none) ||
          !added || change_count != added || total != planned || !bank_is_current(base, action, account)) return not_ready_v34;
      auto receipt = none;
      output.progress = 3;
      submitted = true;
      checked_function<void (*)(std::uintptr_t, std::uint32_t*, std::uintptr_t*)>(base, bank_commit.rva)(account.query, &receipt, &tx);
      return receipt != none ? pending_v34 : unconfirmed_v34;
    } __finally {
        // 进入提交函数后，交易的内存归游戏管理，即使该调用异常退出也不再释放。
        if (!submitted) destroy_unsubmitted_bank_transaction(base, tx);
    }
}

V34Status run_bank(std::uintptr_t base, const Action& action, ScriptOutput& output) {
    __try {
        auto& pending = script.buckme_payment;
        const bool submitted = pending.request && pending.request == action.expires;
        if (!matches_request(base, action)) return submitted ? unconfirmed_v34 : not_ready_v34;
        const auto account = bank_account(base);
        if (!account.query) return submitted ? unconfirmed_v34 : not_ready_v34;
        if (submitted) {
            if (!equal(account.identity, pending.owner) || account.query != pending.query) return unconfirmed_v34;
            const auto delta = account.balance - pending.before;
            if (delta == 0) return pending_v34;
            if (delta != pending.credited) return unconfirmed_v34;
            output.checking = account.balance;
            output.credited = delta;
            return delta == action.preset ? applied_v34 : account_partial_v34;
        }
        if (!equal(account.identity, script.buckme_observed_owner) || account.query != script.buckme_observed_query)
            return not_ready_v34;
        BankSlots slots{};
        std::int64_t amount = 0;
        V34Status result = not_ready_v34;
        __try {
            const bool ready = find_bank_slots(base, account, action.preset, slots, amount);
            if (ready && amount > 0) {
                pending = {account.identity, account.query, action.expires, account.balance, amount};
                result = submit_bank(base, action, account, slots, amount, output);
            } else if (ready) {
                result = account.balance ? account_full_v34 : account_closed_v34;
            }
        } __finally {
            release_bank_slots(base, slots);
        }
        return result;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        script.capabilities &= ~mask(buckme);
        return output.progress == 3 ? unconfirmed_v34 : unavailable_v34;
    }
}

bool bank_supported(std::uintptr_t base) {
    return matches(base, inventory_ready, 32, 0x8BCDFE8FAC550DD1ull) &&
        matches(base, currency_definition, 32, 0x78971D97E5E3AC1Aull) &&
        matches(base, inventory_from_handle, 32, 0x0CBFCDF8849A8BB5ull) &&
        supported(base, {bank_begin, bank_slots, bank_make_change, bank_add_change, bank_release_change,
                         bank_commit, bank_free, bank_count});
}
