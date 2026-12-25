#define MANDY_MISSION_TIMER_V2_POLICY_ONLY
#include "../src/gameplay_mission_timer_v2.hpp"

using namespace mission_timer_v2;

namespace {
constexpr void opcode(std::array<std::uint8_t, 22>& code, std::size_t at, std::uint16_t value) {
    const auto raw = static_cast<std::uint16_t>(value * 0x843D);
    code[at] = static_cast<std::uint8_t>(raw);
    code[at + 1] = static_cast<std::uint8_t>(raw >> 8);
}

constexpr void operand(std::array<std::uint8_t, 22>& code, std::size_t at, std::size_t index, std::uint8_t value) {
    code[at + index + 2] = static_cast<std::uint8_t>(value * 0x65) ^ operand_key[index];
}

constexpr std::array<std::uint8_t, 22> countdown(Site site) {
    std::array<std::uint8_t, 22> code{};
    opcode(code, 0, 0x02E);
    operand(code, 0, 2, 0x7A);
    operand(code, 0, 3, 0x44);
    operand(code, 0, 0, 0);
    operand(code, 0, 1, 0);
    opcode(code, 6, 0x112);
    opcode(code, 8, 0x15E);
    opcode(code, 10, 0x0FE);
    opcode(code, 12, 0x021);
    opcode(code, 14, 0x141);
    if (site == Site::borescope) {
        opcode(code, 16, 0x088);
        operand(code, 16, 0, 2);
        operand(code, 16, 1, 0x34);
        operand(code, 16, 2, 0x50);
    } else {
        opcode(code, 16, 0x065);
        operand(code, 16, 0, 0x18);
    }
    return code;
}
} // namespace

int main() {
    if (identify_site(shared_program, borescope_pc, 0, 1) != Site::borescope ||
        identify_site(shared_program, drill_pc, 0, 1) != Site::drill ||
        identify_site(shared_program, 0x1EAED4, 0, 1) != Site::none ||
        identify_site(shared_program, 0x285B29, 0, 1) != Site::none ||
        identify_site(shared_program, 0x7ADB6C, 0, 1) != Site::none ||
        identify_site(0x9E9018E1, 0x029CDF, 0, 1) != Site::none ||
        identify_site(shared_program, drill_pc, 1, 1) != Site::none ||
        identify_site(shared_program, drill_pc, 0, 0) != Site::none) return __LINE__;

    auto scope_code = countdown(Site::borescope);
    auto drill_code = countdown(Site::drill);
    if (countdown_consumption(Site::borescope, scope_code.data(), scope_code.size()) != Remaining::integer ||
        countdown_consumption(Site::drill, drill_code.data(), 19) != Remaining::integer ||
        countdown_consumption(Site::drill, drill_code.data(), 18) != Remaining::unknown ||
        countdown_consumption(Site::drill, scope_code.data(), 19) != Remaining::unknown ||
        countdown_consumption(Site::borescope, drill_code.data(), scope_code.size()) != Remaining::unknown) return __LINE__;
    opcode(scope_code, 8, 0x100);
    opcode(scope_code, 10, 0x15E);
    if (countdown_consumption(Site::borescope, scope_code.data(), scope_code.size()) != Remaining::floating) return __LINE__;
    operand(drill_code, 16, 0, 0x1C);
    if (countdown_consumption(Site::drill, drill_code.data(), 19) != Remaining::unknown) return __LINE__;
    opcode(scope_code, 6, 0x0FE);
    if (countdown_consumption(Site::borescope, scope_code.data(), scope_code.size()) != Remaining::unknown) return __LINE__;

    const Instance first{Site::borescope, 1, 2, 3, 4, 5, 0};
    const Instance second{Site::borescope, 1, 2, 6, 7, 8, 0};
    const Instance drill{Site::drill, 9, 10, 11, 12, 0, 0};
    const Instance switched{Site::borescope, 1, 2, 3, 4, 5, 1};
    const Instance reloaded{Site::borescope, 1, 2, 3, 4, 15, 0};
    const Instance another_thread{Site::borescope, 21, 22, 3, 4, 5, 0};
    const Instance invalid{Site::borescope, 1, 2, 3, 0, 5, 0};
    Registry registry{};
    if (registry.apply(first, true, 10) || registry.count(10) != 0) return __LINE__;
    registry.set_enabled(true);
    if (registry.apply(invalid, true, 11) || registry.apply(first, false, 11) ||
        registry.count(11) != 0) return __LINE__;
    if (!registry.apply(first, true, 12) || !registry.apply(second, true, 13) ||
        !registry.apply(first, true, 14) || !registry.apply(drill, true, 15) ||
        !registry.apply(another_thread, true, 15) || registry.count(15) != 4) return __LINE__;
    if (registry.apply(first, false, 16) || registry.count(16) != 3) return __LINE__;
    if (!registry.apply(switched, true, 17) || !registry.apply(reloaded, true, 18) ||
        registry.apply(switched, false, 18) || registry.count(18) != 4) return __LINE__;
    if (registry.count(15 + activity_ms) != 1 || registry.count(18 + activity_ms) != 0) return __LINE__;
    if (!registry.apply(second, true, 19 + activity_ms)) return __LINE__;
    registry.set_enabled(false);
    if (registry.apply(second, true, 20 + activity_ms) || registry.count(20 + activity_ms) != 0) return __LINE__;
    registry.set_enabled(true);
    if (registry.count(21 + activity_ms) != 0 || !registry.apply(reloaded, true, 21 + activity_ms) ||
        registry.count(21 + activity_ms) != 1) return __LINE__;
    if (!positive_remaining(Remaining::integer, 97'175) ||
        !positive_remaining(Remaining::floating, 0x3F000000) ||
        positive_remaining(Remaining::integer, 0x3F000000) ||
        positive_remaining(Remaining::floating, 97'175) ||
        positive_remaining(Remaining::integer, 0) ||
        positive_remaining(Remaining::floating, 0x80000000) ||
        positive_remaining(Remaining::floating, 0x7F800000) ||
        positive_remaining(Remaining::integer, 0x100000001ull)) return __LINE__;
    return 0;
}
