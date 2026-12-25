#pragma once
#include <cstdint>

namespace police_observation {
constexpr std::uint32_t unknown_age = UINT32_MAX;
constexpr std::int32_t unknown_task = INT32_MIN;
constexpr std::uint32_t shot_window_ms = 2000, sample_stale_ms = 800;
constexpr std::uint32_t shot_coverage_gap_ms = 250;
constexpr std::uint32_t current_shot_ms = 50;
constexpr unsigned max_officers = UINT8_MAX, max_attackers = 24;
constexpr unsigned outside_probe_budget = 24;

enum class Presence : std::uint32_t { unknown, on_scene, away, dead, gone };
enum class Roster : std::uint32_t { unknown, listed, retained };
enum class Readback : std::uint32_t { unknown, no, yes };
enum class Target : std::uint32_t { unknown, none, ped, vehicle, other };
enum class Fire : std::uint32_t { unknown, not_observed, recent, shooting };
enum class Case : std::uint32_t { none, active, suspended, closed };

struct OutsideProbe {
    unsigned start{};
    unsigned slots[2][outside_probe_budget]{};
    unsigned counts[2]{};
    bool overflow{};

    void add(unsigned slot) {
        // 根据扫描槽号分开记录起点之前和之后的候选，达到预算后从起点之前接续。
        const auto side = slot < start ? 1u : 0u;
        auto& count = counts[side];
        if (count == outside_probe_budget) overflow = true;
        else slots[side][count++] = slot;
    }

    bool complete() const { return !overflow && counts[0] + counts[1] <= outside_probe_budget; }
    unsigned count() const { return complete() ? counts[0] + counts[1] : outside_probe_budget; }
    unsigned slot(unsigned index) const {
        return index < counts[0] ? slots[0][index] : slots[1][index - counts[0]];
    }
    unsigned next_start() const { return count() ? slot(count() - 1) + 1 : start; }
};

struct Attack {
    std::uint32_t handle{};
    Target target{};
};

struct OfficerFrame {
    std::uint32_t officer_id{}, officer_handle{};
    Presence presence{};
    Roster roster{};
    Readback in_vehicle{}, combat{};
    std::uint32_t vehicle_handle{};
    Target target{};
    std::uint32_t target_handle{};
    std::int32_t combat_task{unknown_task};
    Fire fire{};
    std::uint32_t fire_age_ms{unknown_age}, fire_sample_age_ms{unknown_age};
    std::uint32_t shot_samples{}, shot_max_interval_ms{}, fire_window_covered{};
    std::uint32_t casualty_confirmed{}, attacker_count{}, attackers_truncated{};
    Attack attackers[max_attackers]{};

    void mark_attack(Attack attack) {
        // 按游戏池句柄和目标类型去重，不受两次扫描读到同一 NPC 的影响。
        for (unsigned i = 0; i < attacker_count; ++i) {
            if (attackers[i].handle == attack.handle && attackers[i].target == attack.target) return;
        }
        if (attacker_count == max_attackers) attackers_truncated = 1;
        else attackers[attacker_count++] = attack;
    }
};

struct Summary {
    std::uint32_t case_serial{};
    std::int32_t case_id{-1};
    std::uint32_t sequence{}, game_ms{}, sample_interval_ms{};
    Case status{};
    std::uint32_t roster_verified{}, attack_scan_complete{}, write_window_active{}, tracked{};
    std::uint32_t on_scene{}, presence_unknown{}, active_firing{}, under_attack{}, fire_unknown{}, confirmed_dead{};
    std::uint32_t shot_samples{}, shot_max_interval_ms{};
    std::int32_t native_tier{-1}, peak_tier{-1};
};

static_assert(sizeof(Summary) == 80 && sizeof(OfficerFrame) == 268);

struct Lifetime {
    std::uint32_t last_alive_clock{}, previous_death_time{};
    bool eligible{}, confirmed{};

    void alive(Presence presence, bool verified_clock, std::uint32_t clock, std::uint32_t death_time) {
        if (presence == Presence::unknown) return;
        eligible = verified_clock && presence == Presence::on_scene;
        last_alive_clock = clock;
        previous_death_time = death_time;
    }

    bool death(bool corpse_on_scene, std::uint32_t clock, std::uint32_t death_time) {
        if (confirmed || !eligible || !corpse_on_scene || !death_time || death_time == previous_death_time ||
            clock - death_time > clock - last_alive_clock) return false;
        confirmed = true;
        return true;
    }
};

struct Shots {
    std::uint32_t sampled_at{}, positive_at{};
    std::uint32_t samples{}, max_interval_ms{}, continuous_ms{};
    bool readable{}, positive_seen{}, shooting{};

    void record(std::uint32_t now, bool actual) {
        const auto gap = now - sampled_at;
        if (samples && gap > max_interval_ms) max_interval_ms = gap;
        if (!readable || gap > shot_coverage_gap_ms) continuous_ms = 0;
        else if (continuous_ms < shot_window_ms) continuous_ms += gap;
        if (samples < UINT32_MAX) ++samples;
        sampled_at = now;
        readable = true;
        shooting = actual;
        if (actual) {
            positive_seen = true;
            positive_at = now;
        }
    }

    void observe(std::uint32_t now, OfficerFrame& officer) {
        officer.shot_samples = samples;
        officer.shot_max_interval_ms = max_interval_ms;
        // 过期后清标志，避免时钟循环后将旧证据当成新样本。
        if (positive_seen && now - positive_at >= shot_window_ms) positive_seen = false;
        if (readable && now - sampled_at > sample_stale_ms) readable = false;
        if (officer.presence == Presence::dead || officer.presence == Presence::gone) {
            readable = positive_seen = false;
            return;
        }
        const auto fresh = readable && (officer.presence == Presence::on_scene || officer.presence == Presence::away);
        const auto sample_age = now - sampled_at;
        officer.fire_window_covered = fresh && sample_age <= shot_coverage_gap_ms &&
            continuous_ms + sample_age >= shot_window_ms;
        if (fresh) officer.fire_sample_age_ms = now - sampled_at;
        if (positive_seen) officer.fire_age_ms = now - positive_at;
        if (positive_seen)
            officer.fire = fresh && shooting && now - sampled_at <= current_shot_ms ? Fire::shooting : Fire::recent;
        else if (fresh) officer.fire = Fire::not_observed;
    }
};

inline void record_native_tier(Summary& summary, int tier) {
    if (tier < 0 || tier > 5) return;
    summary.native_tier = tier;
    if (tier > summary.peak_tier) summary.peak_tier = tier;
}

inline void sample(Summary& summary, std::uint32_t now, int tier, bool roster, bool write_window) {
    summary.sample_interval_ms = summary.sequence ? now - summary.game_ms : 0;
    ++summary.sequence;
    summary.game_ms = now;
    summary.status = Case::active;
    summary.native_tier = -1;
    record_native_tier(summary, tier);
    summary.roster_verified = roster;
    summary.write_window_active = write_window;
    summary.attack_scan_complete = 0;
    summary.on_scene = summary.presence_unknown = summary.active_firing = summary.under_attack = summary.fire_unknown = 0;
    summary.shot_samples = summary.shot_max_interval_ms = 0;
}

inline void aggregate(Summary& summary, const OfficerFrame& officer) {
    const auto remaining = UINT32_MAX - summary.shot_samples;
    summary.shot_samples += officer.shot_samples < remaining ? officer.shot_samples : remaining;
    if (officer.shot_max_interval_ms > summary.shot_max_interval_ms)
        summary.shot_max_interval_ms = officer.shot_max_interval_ms;
    if (officer.presence == Presence::dead || officer.presence == Presence::gone) return;
    summary.on_scene += officer.presence == Presence::on_scene;
    summary.presence_unknown += officer.presence == Presence::unknown;
    summary.active_firing += officer.fire == Fire::recent || officer.fire == Fire::shooting;
    summary.under_attack += officer.attacker_count != 0;
    summary.fire_unknown += officer.fire == Fire::unknown ||
        (officer.fire == Fire::not_observed && !officer.fire_window_covered);
}
}
