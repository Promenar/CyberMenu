#include "../src/gameplay_police_rapid_v11.hpp"

using namespace police_rapid_v11;

int main() {
    if (!rappel_window(8.0f, 0.0f, 0.0f) || !rappel_window(20.0f, 2.0f, 484.0f) ||
        rappel_window(7.9f, 0.0f, 0.0f) || rappel_window(20.1f, 0.0f, 0.0f) ||
        rappel_window(15.0f, 2.1f, 0.0f) || rappel_window(15.0f, 1.0f, 485.0f)) return __LINE__;
    if (vehicle_kind(0x58FC7079F9A30ABAull) != VehicleKind::air ||
        vehicle_kind(0x0BB9FDEFC4BDE3DBull) != VehicleKind::armored ||
        vehicle_kind(0xE72C86983FEF4C16ull) != VehicleKind::patrol ||
        vehicle_kind(0x71C465A140565342ull) != VehicleKind::unknown) return __LINE__;
    if (!requested(Tier::first).meets({2, 0, 0}) || !requested(Tier::second).meets({3, 0, 1}) ||
        !requested(Tier::third).meets({5, 1, 2}) || requested(Tier::third).meets({5, 2, 2})) return __LINE__;

    Response response{};
    const Vehicle patrol{101, 200, 1, 10};
    const Vehicle armor{102, 201, 2, 11};
    const Vehicle air{103, 202, 3, 12};
    response.open(true);
    response.begin(4, Source::initial, Tier::third, Phase::tracking, 10);
    response.observe(patrol, VehicleKind::patrol, true);
    response.finish_sample(true, 20, 100);
    response.observe(patrol, VehicleKind::patrol, true);
    response.observe(armor, VehicleKind::armored, false);
    response.observe(armor, VehicleKind::armored, true);
    response.observe(air, VehicleKind::air, true);
    response.observe(air, VehicleKind::air, true);
    if (response.receipt.observed.patrol || response.receipt.observed.armored || response.receipt.observed.air != 1 ||
        response.receipt.phase != Phase::tracking || !response.confirmed_air(air) ||
        response.confirmed_air({103, 202, 9, 12})) return __LINE__;
    response.finish_sample(true, 110, 100);
    if (response.receipt.phase != Phase::partial ||
        response.receipt.pack() != (std::uint64_t{4} << 48 | std::uint64_t{1} << 24 | 0xd3u)) return __LINE__;

    response.begin(5, Source::manual, Tier::first, Phase::tracking, UINT32_MAX - 5);
    if (response.confirmed_air(air)) return __LINE__;
    response.observe(patrol, VehicleKind::patrol, true);
    // 原句柄由不同代际复用后必须作为新车验证。
    response.observe({101, 200, 9, 10}, VehicleKind::patrol, true);
    response.observe({104, 203, 4, 13}, VehicleKind::patrol, true);
    response.finish_sample(true, 2, 100);
    if (response.receipt.phase != Phase::complete ||
        response.receipt.pack() != (std::uint64_t{5} << 48 | std::uint64_t{2} << 8 | 0x62u)) return __LINE__;

    response.close();
    if (response.confirmed_air(air)) return __LINE__;
    response.begin(6, Source::manual, Tier::second, Phase::tracking, UINT32_MAX - 5);
    response.observe({105, 204, 5, 14}, VehicleKind::air, true);
    response.finish_sample(false, 94, 100);
    if (response.receipt.phase != Phase::unconfirmed || response.receipt.observed.any()) return __LINE__;

    response.open(false);
    response.begin(7, Source::initial, Tier::second, Phase::tracking, 0);
    response.observe(patrol, VehicleKind::patrol, true);
    response.close();
    if (response.receipt.phase != Phase::partial || response.receipt.observed.patrol != 1 ||
        response.receipt.observed.air) return __LINE__;
}

