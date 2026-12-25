#pragma once

#include <algorithm>
#include <array>
#include <cstdint>

namespace police_crews_v261 {

constexpr std::uint32_t unavailable = UINT32_MAX;
constexpr unsigned crew_limit = 3;
constexpr unsigned all_seats = 0b1111;
using Seats = std::array<std::uint32_t, 4>;

struct Case {
    std::int32_t incident{-1};
    std::uint32_t caller{}, suspect{};

    bool valid() const { return incident >= 0 && caller && suspect && caller != suspect; }
    bool same(const Case& other) const {
        return incident == other.incident && caller == other.caller && suspect == other.suspect;
    }
};

struct Crew {
    std::uint32_t vehicle{};
    Seats seats{};
    bool arrived{};
    unsigned disembarked{}, fighting{};
};

struct Tracker {
    Case scene{};
    std::array<Crew, crew_limit> crews{};

    void reset() { *this = {}; }
    void observe(const Case& next) {
        if (!next.valid()) {
            reset();
        } else if (!scene.same(next)) {
            reset();
            scene = next;
        } else {
            clear_officers();
        }
    }

    void clear_officers() {
        // 出动、驶抵是历史事实，人员状态每次重新核验。
        for (auto& crew : crews) {
            crew.disembarked = 0;
            crew.fighting = 0;
        }
    }

    bool contains(std::uint32_t vehicle) const {
        if (!vehicle) return false;
        for (const auto& crew : crews) {
            if (crew.vehicle == vehicle) return true;
        }
        return false;
    }

    bool full() const {
        for (const auto& crew : crews) {
            if (!crew.vehicle) return false;
        }
        return true;
    }

    bool depart(const Case& current, std::uint32_t vehicle, const Seats& seats, int capacity,
                unsigned armed, bool driving) {
        if (!scene.valid() || !scene.same(current) || !vehicle || capacity < 4 || armed != all_seats || !driving)
            return false;
        for (unsigned i = 0; i < seats.size(); ++i) {
            if (!seats[i] || seats[i] == scene.caller || seats[i] == scene.suspect) return false;
            for (unsigned j = 0; j < i; ++j) {
                if (seats[j] == seats[i]) return false;
            }
        }
        Crew* vacancy = nullptr;
        for (auto& crew : crews) {
            if (!crew.vehicle) {
                if (!vacancy) vacancy = &crew;
                continue;
            }
            if (crew.vehicle == vehicle) return false;
            for (const auto officer : crew.seats) {
                for (const auto candidate : seats) {
                    if (candidate == officer) return false;
                }
            }
        }
        if (!vacancy) return false;
        vacancy->vehicle = vehicle;
        vacancy->seats = seats;
        return true;
    }

    void arrive(const Case& current, std::uint32_t vehicle, std::uint32_t driver, bool stopped_at_scene) {
        if (!scene.valid() || !scene.same(current) || !vehicle || !driver || !stopped_at_scene) return;
        for (auto& crew : crews) {
            if (crew.vehicle == vehicle && crew.seats[0] == driver) crew.arrived = true;
        }
    }

    void observe_officer(const Case& current, std::uint32_t officer, bool on_foot, bool fighting) {
        if (!scene.valid() || !scene.same(current) || !officer || !on_foot) return;
        for (auto& crew : crews) {
            if (!crew.arrived) continue;
            for (unsigned i = 0; i < crew.seats.size(); ++i) {
                if (crew.seats[i] != officer) continue;
                const auto bit = 1u << i;
                crew.disembarked |= bit;
                if (fighting) crew.fighting |= bit;
            }
        }
    }

    std::uint32_t pack() const {
        if (!scene.valid()) return unavailable;
        unsigned departed{}, arrived{}, on_foot{}, fighting{};
        for (const auto& crew : crews) {
            if (crew.vehicle) ++departed;
            if (crew.arrived) ++arrived;
            for (unsigned bit = 1; bit <= 8; bit <<= 1) {
                if (crew.disembarked & bit) ++on_foot;
                if (crew.fighting & bit) ++fighting;
            }
        }
        return departed | arrived << 8 | on_foot << 16 | fighting << 24;
    }
};

}
