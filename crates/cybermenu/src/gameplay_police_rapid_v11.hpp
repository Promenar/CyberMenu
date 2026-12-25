#pragma once

#include <cstdint>

namespace police_rapid_v11 {

enum class Tier : std::uint8_t { legacy, first, second, third };
enum class Source : std::uint8_t { initial = 1, manual = 2 };
enum class Phase : std::uint8_t { none, tracking, complete, partial, unconfirmed, refused, at_limit };
enum class VehicleKind : std::uint8_t { unknown, patrol, armored, air };

constexpr bool rappel_window(float height, float speed, float ground_distance_squared) {
    return height >= 8.0f && height <= 20.0f && speed >= 0.0f && speed <= 2.0f &&
        ground_distance_squared >= 0.0f && ground_distance_squared <= 22.0f * 22.0f;
}

// 同版本目录中的车型键。区域巡逻车型还需核对驾驶员的警察关系组。
constexpr VehicleKind vehicle_kind(std::uint64_t model) {
    switch (model) {
    case 0x0BB9FDEFC4BDE3DBull: return VehicleKind::armored; // riot
    case 0x58FC7079F9A30ABAull: return VehicleKind::air; // polmav
    case 0x090032E09079F6FEull: // bison1800
    case 0x006FB8715D528CAEull: // buffalo6
    case 0x1226EFAFEE3CCE80ull: // granger
    case 0xEAA63C6E490A96D5ull: // granger3600lx
    case 0x0969E976D376E60Bull: // landstalker2
    case 0xE72C86983FEF4C16ull: // lowline
    case 0xAB8A9425D879B1C4ull: // montagne
    case 0xBF0A70C52349C98Full: return VehicleKind::patrol; // stanierg2
    default: return VehicleKind::unknown;
    }
}

struct Composition {
    std::uint8_t patrol{}, armored{}, air{};

    constexpr bool meets(Composition requested) const {
        return patrol >= requested.patrol && armored >= requested.armored && air >= requested.air;
    }

    constexpr bool any() const { return patrol || armored || air; }

    constexpr void add(VehicleKind kind) {
        if (kind == VehicleKind::patrol) ++patrol;
        if (kind == VehicleKind::armored) ++armored;
        if (kind == VehicleKind::air) ++air;
    }
};

constexpr Composition requested(Tier tier) {
    switch (tier) {
    case Tier::first: return {2, 0, 0};
    case Tier::second: return {3, 0, 1};
    case Tier::third: return {5, 1, 2};
    default: return {};
    }
}

struct Vehicle {
    std::uintptr_t entity{};
    std::uint64_t ref_a{}, ref_b{};
    std::uint32_t handle{};

    constexpr bool valid() const { return entity && (ref_a || ref_b) && handle; }

    constexpr bool same(Vehicle other) const {
        return entity == other.entity && ref_a == other.ref_a && ref_b == other.ref_b && handle == other.handle;
    }
};

struct Receipt {
    std::uint16_t serial{};
    Phase phase{};
    Source source{};
    Tier tier{};
    Composition observed{};
    std::uint32_t started{};

    constexpr bool running() const { return phase == Phase::tracking; }

    constexpr void finish() {
        if (running()) phase = observed.any() ? Phase::partial : Phase::unconfirmed;
    }

    constexpr std::uint64_t pack() const {
        if (!serial) return 0;
        return static_cast<std::uint64_t>(phase) | static_cast<std::uint64_t>(source) << 4 |
            static_cast<std::uint64_t>(tier) << 6 | std::uint64_t(observed.patrol) << 8 |
            std::uint64_t(observed.armored) << 16 | std::uint64_t(observed.air) << 24 |
            std::uint64_t(serial) << 48;
    }
};

struct Response {
    // 保留同案已经看到的车，防止手动补派把原车重新计入。
    static constexpr unsigned capacity = 110;
    struct SeenVehicle {
        Vehicle identity{};
        std::uint16_t air_serial{};
    };
    SeenVehicle vehicles[capacity]{};
    unsigned known{};
    Receipt receipt{};
    bool baseline_pending{};
    bool case_open{};

    constexpr void open(bool existing_case) {
        known = 0;
        baseline_pending = existing_case;
        case_open = true;
    }

    constexpr void begin(std::uint16_t serial, Source source, Tier tier, Phase phase, std::uint32_t now) {
        if (tier == Tier::legacy) return;
        receipt = {serial, phase, source, tier, {}, now};
    }

    constexpr void observe(Vehicle vehicle, VehicleKind kind, bool confirmed_dispatch) {
        if (!case_open || !vehicle.valid() || kind == VehicleKind::unknown) return;
        for (unsigned i = 0; i < known; ++i)
            if (vehicles[i].identity.same(vehicle)) return;
        if (known == capacity) return;
        const auto counted = receipt.running() && !baseline_pending && confirmed_dispatch;
        vehicles[known++] = {vehicle, counted && kind == VehicleKind::air && requested(receipt.tier).air ?
            receipt.serial : std::uint16_t{0}};
        if (counted) receipt.observed.add(kind);
    }

    constexpr bool confirmed_air(Vehicle vehicle) const {
        if (!case_open || !receipt.serial || !vehicle.valid()) return false;
        for (unsigned i = 0; i < known; ++i) {
            if (vehicles[i].identity.same(vehicle)) return vehicles[i].air_serial == receipt.serial;
        }
        return false;
    }

    constexpr void finish_sample(bool roster_verified, std::uint32_t now, std::uint32_t timeout) {
        if (roster_verified) baseline_pending = false;
        if (!receipt.running()) return;
        if (receipt.observed.meets(requested(receipt.tier))) receipt.phase = Phase::complete;
        else if (now - receipt.started >= timeout) receipt.finish();
    }

    constexpr void close() {
        receipt.finish();
        case_open = false;
        baseline_pending = false;
    }
};

}  // namespace police_rapid_v11

