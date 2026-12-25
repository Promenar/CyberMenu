#include "../src/gameplay_police_direct_v12.hpp"

using namespace police_direct_v12;

int main() {
    if (hybrid_command(1, 1) || hybrid_command(2, 2) || hybrid_command(-1, 1) || hybrid_command(5, 1) ||
        !hybrid_command(2, 1) || !hybrid_command(0, 0) || !hybrid_command(3, 0) || !hybrid_command(4, 0)) return __LINE__;
    if (!can_delegate_cleanup(true, false, false) || can_delegate_cleanup(false, false, false) ||
        can_delegate_cleanup(true, true, false) || can_delegate_cleanup(true, false, true)) return __LINE__;
    static_assert(seats == 2 && all_seats == 0x3 && seats * crews_per_wave == 4, "每批两车，每车司机和副驾");
    const std::uint32_t paired[]{21, 22};
    const std::uint32_t duplicate[]{21, 21};
    const std::uint32_t absent[]{21, 0};
    if (!distinct_members(paired) || distinct_members(duplicate) || distinct_members(absent)) return __LINE__;
    if (full_wave(0) || full_wave(1) || !full_wave(2) || full_wave(3)) return __LINE__;

    Formation crew{Stage::assembling};
    if (crew.confirm(0x1, true) || crew.confirm(0x2, true) || crew.confirm(0xF, true) ||
        crew.confirm(all_seats, false) || crew.confirmed) return __LINE__;
    if (!crew.confirm(all_seats, true) || crew.stage != Stage::driving || !crew.confirmed) return __LINE__;
    crew.confirm_wave(1);
    if (crew.delivered) return __LINE__;
    Formation buddy{Stage::assembling};
    if (!buddy.confirm(all_seats, true)) return __LINE__;
    const auto both = unsigned(crew.confirmed) + unsigned(buddy.confirmed);
    crew.confirm_wave(both);
    buddy.confirm_wave(both);
    if (!crew.delivered || !buddy.delivered) return __LINE__;
    Formation rejected_wave{Stage::assembling};
    rejected_wave.confirm_wave(0);
    if (rejected_wave.delivered || !crew.delivered || !buddy.delivered) return __LINE__;
    if (crew.arrive(true, false, true) || crew.arrive(true, true, false) || crew.arrive(false, true, true))
        return __LINE__;
    if (!crew.arrive(true, true, true) || crew.stage != Stage::on_scene) return __LINE__;
    crew.withdraw();
    if (crew.stage != Stage::departing || !crew.confirmed || crew.confirm(all_seats, true)) return __LINE__;

    Formation stopped{Stage::assembling};
    stopped.withdraw();
    if (stopped.stage != Stage::departing || stopped.confirmed || stopped.confirm(all_seats, true)) return __LINE__;
    if (target_index(0, 0, 0, 4) == target_index(1, 0, 0, 4) ||
        target_index(0, 0, 0, 4) == target_index(0, 1, 0, 4) || target_index(1, 1, 1, 0)) return __LINE__;

    Progress failure{ProgressStage::pedestrian_adapter, 3, 2, 1, 0, true};
    Progress peer{ProgressStage::waiting_peer, 0, 2, 2, 3, false, true};
    failure.update(ProgressStage::withdrawing);
    peer.update(ProgressStage::releasing);
    if (pack_progress(failure, peer) != 0x0322004700210383ull) return __LINE__;
    if (should_relocate(3, 1299, 100) || !should_relocate(3, 1300, 100) ||
        should_relocate(4, 1300, 100) || should_relocate(2, 1300, 100) ||
        !should_relocate(3, 1199, UINT32_MAX)) return __LINE__;
    const auto driver = staging_offset(0, 0);
    const auto passenger = staging_offset(1, 0);
    const auto other_side = staging_offset(0, 6);
    const auto farther = staging_offset(0, 4);
    if (!(driver.side < 0 && passenger.side > 0 && other_side.side > 0 &&
        driver.forward < 0 && passenger.forward > 0 && farther.forward < driver.forward)) return __LINE__;
}
