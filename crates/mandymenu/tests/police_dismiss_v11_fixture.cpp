#include "../src/gameplay_police_dismiss_v11.hpp"

#include <cstdio>

namespace {

using namespace police_dismiss_v11;

constexpr Case scene{12, 101, 102};
constexpr Plan road{scene, Mode::road, {{201, 202}}, 301, {}, {85, 0, 0}};
constexpr Plan foot{scene, Mode::foot, {{201, 0}}, 0, {}, {85, 0, 0}};

Officer officer(std::uint32_t handle) { return {handle, 0, {10, 0, 0}, true, Task::vacant, Task::vacant, true}; }

Observation at_scene() {
    return {scene, {{officer(201), officer(202)}}, {301, 0, 0, {11, 0, 0}, true, true}, true, true};
}

#define CHECK(condition) do { if (!(condition)) return __LINE__; } while (false)

int leave_in_original_vehicle() {
    Departure departure{};
    auto sample = at_scene();
    CHECK(departure.begin(road, sample, 100));
    const auto driver = departure.step(sample, 100);
    CHECK(driver.action == Action::enter && driver.officer == 201 && driver.vehicle == 301 && driver.seat == -1);
    const auto passenger = departure.step(sample, 500);
    CHECK(passenger.action == Action::enter && passenger.officer == 202 && passenger.seat == 0);
    CHECK(departure.step(sample, 900).action == Action::none);

    sample.vehicle.driver = 201;
    sample.officers[0].vehicle = 301;
    sample.officers[0].entering = Task::owned_finished;
    CHECK(departure.step(sample, 1300).action == Action::none && departure.boarded() == 1);
    sample.vehicle.passenger = 202;
    sample.officers[1].vehicle = 301;
    sample.officers[1].entering = Task::owned_finished;
    const auto route = departure.step(sample, 1700);
    CHECK(route.action == Action::drive && route.officer == 201 && departure.boarded() == 2);
    CHECK(!departure.movement_started());

    sample.officers[0].movement = Task::owned_active;
    sample.vehicle.position = {30, 0, 0};
    departure.step(sample, 2100);
    CHECK(departure.movement_started() && departure.phase() == Phase::departing);
    sample.vehicle.position = {50, 0, 0};
    departure.step(sample, 2500);
    sample.vehicle.position = {67, 0, 0};
    departure.step(sample, 2900);
    CHECK(departure.phase() == Phase::departing);
    sample.officers[0].movement = Task::owned_finished;
    departure.step(sample, 3300);
    CHECK(departure.phase() == Phase::departed);
    return 0;
}

int leave_on_foot() {
    Departure departure{};
    auto sample = at_scene();
    CHECK(departure.begin(foot, sample, 100));
    CHECK(departure.step(sample, 100).action == Action::walk);
    sample.officers[0].movement = Task::owned_active;
    // 停止新发令后，仍可核实此前提交的同案移动。
    sample.may_submit = false;
    for (int step = 1; step <= 70; ++step) {
        sample.officers[0].position.x += 1.0f;
        CHECK(departure.step(sample, 100 + step * 1000).action == Action::none);
    }
    CHECK(departure.phase() == Phase::departing);
    sample.officers[0].movement = Task::owned_finished;
    departure.step(sample, 71100);
    CHECK(departure.phase() == Phase::departed);
    return 0;
}

int never_order_a_reassigned_or_unidentified_unit() {
    Departure departure{};
    auto sample = at_scene();
    auto unsupported = road;
    unsupported.mode = Mode::air;
    CHECK(!departure.begin(unsupported, sample, 100));
    sample.vehicle.passenger = 299;
    CHECK(!departure.begin(road, sample, 100));
    sample = at_scene();
    sample.officers[1].eligible = false;
    CHECK(!departure.begin(road, sample, 100));

    sample = at_scene();
    CHECK(departure.begin(road, sample, 100));
    CHECK(departure.step(sample, 100).action == Action::enter);
    sample.officers[0].entering = Task::owned_active;
    sample.scene.incident = 13;
    CHECK(departure.step(sample, 500).action == Action::none);
    CHECK(departure.cleanup_pending());
    sample.officers[0].entering = Task::retired;
    CHECK(departure.step(sample, 900).action == Action::none);
    CHECK(departure.phase() == Phase::incomplete);
    return 0;
}

int retain_receipts_until_a_confirmed_release() {
    Departure departure{};
    auto sample = at_scene();
    CHECK(departure.begin(foot, sample, 100));
    CHECK(departure.step(sample, 100).action == Action::walk);
    sample.officers[0].movement = Task::owned_active;
    sample.officers[0].position.x = 80.0f;
    CHECK(departure.step(sample, 500).action == Action::release_walk);
    CHECK(departure.cleanup_pending());

    const auto retry = departure.step(sample, 900);
    CHECK(retry.action == Action::release_walk);
    departure.confirm_release(retry);
    CHECK(departure.step(sample, 1300).action == Action::none);
    CHECK(departure.cleanup_pending());

    sample = {};
    sample.officers[0].handle = 201;
    CHECK(departure.step(sample, 1700).action == Action::none);
    CHECK(departure.cleanup_pending());
    sample.officers[0].movement = Task::owned_finished;
    CHECK(departure.step(sample, 2100).action == Action::none);
    CHECK(departure.phase() == Phase::incomplete);
    return 0;
}

int defer_cleanup_while_the_record_or_permissions_are_unclear() {
    Departure departure{};
    auto sample = at_scene();
    CHECK(departure.begin(foot, sample, 100));
    CHECK(departure.step(sample, 100).action == Action::walk);
    sample.officers[0].movement = Task::owned_pending;
    sample.may_submit = sample.may_observe_movement = false;
    sample.officers[0].may_release_owned = false;
    CHECK(departure.step(sample, 500).action == Action::none);
    CHECK(departure.cleanup_pending());

    sample.officers[0].movement = Task::foreign;
    CHECK(departure.step(sample, 900).action == Action::none);
    CHECK(departure.cleanup_pending());
    sample.officers[0].movement = Task::owned_active;
    sample.may_observe_movement = true;
    sample.officers[0].may_release_owned = true;
    // 只能清理，不得用恢复的同案名单重发之前的移动任务。
    const auto released = departure.step(sample, 1300);
    CHECK(released.action == Action::release_walk);
    departure.confirm_release(released);
    sample.officers[0].movement = Task::unknown;
    CHECK(departure.step(sample, 1700).action == Action::none);
    CHECK(departure.cleanup_pending());
    sample.officers[0].movement = Task::retired;
    CHECK(departure.step(sample, 2100).action == Action::none);
    CHECK(departure.phase() == Phase::incomplete);
    return 0;
}

int stopping_does_not_submit_follow_up_orders() {
    Departure departure{};
    auto sample = at_scene();
    CHECK(departure.begin(road, sample, 100));
    CHECK(departure.step(sample, 100).action == Action::enter);
    departure.stop();
    CHECK(departure.cleanup_pending());
    sample.may_submit = false;
    sample.officers[0].entering = Task::owned_pending;
    CHECK(departure.step(sample, 500).action == Action::none);
    CHECK(departure.cleanup_pending());
    sample.officers[0].entering = Task::owned_finished;
    CHECK(departure.step(sample, 900).action == Action::none);
    CHECK(departure.phase() == Phase::incomplete);
    return 0;
}

int preserve_the_live_officers_cleanup_when_their_partner_is_missing() {
    Departure departure{};
    auto sample = at_scene();
    CHECK(departure.begin(road, sample, 100));
    CHECK(departure.step(sample, 100).action == Action::enter);
    CHECK(departure.step(sample, 500).action == Action::enter);
    sample.may_submit = sample.may_observe_movement = false;
    sample.officers[0].entering = Task::owned_active;
    sample.officers[1].entering = Task::unknown;
    sample.officers[1].eligible = false;
    sample.officers[1].may_release_owned = false;
    sample.vehicle = {};

    const auto release = departure.step(sample, 900);
    CHECK(release.action == Action::release_enter && release.officer == 201 && release.seat == -1);
    CHECK(departure.cleanup_pending());
    departure.confirm_release(release);
    sample.officers[0].entering = Task::owned_finished;
    CHECK(departure.step(sample, 1300).action == Action::none);
    CHECK(departure.cleanup_pending());
    sample.officers[1].entering = Task::retired;
    CHECK(departure.step(sample, 1700).action == Action::none);
    CHECK(departure.phase() == Phase::incomplete);
    return 0;
}

int driving_cleanup_requires_the_original_vehicle_without_requiring_both_officers() {
    Departure departure{};
    auto sample = at_scene();
    sample.vehicle.driver = 201;
    sample.vehicle.passenger = 202;
    sample.officers[0].vehicle = sample.officers[1].vehicle = 301;
    CHECK(departure.begin(road, sample, 100));
    CHECK(departure.step(sample, 100).action == Action::drive);

    sample.may_submit = sample.may_observe_movement = false;
    sample.officers[1].eligible = false;
    sample.officers[1].may_release_owned = false;
    sample.officers[1].entering = Task::retired;
    sample.officers[0].movement = Task::owned_active;
    sample.vehicle.original_verified = false;
    CHECK(departure.step(sample, 500).action == Action::none);
    CHECK(departure.cleanup_pending());

    sample.vehicle.original_verified = true;
    sample.vehicle.usable = false;
    sample.officers[0].vehicle = 302;
    CHECK(departure.step(sample, 900).action == Action::none);
    CHECK(departure.cleanup_pending());

    sample.officers[0].vehicle = 301;
    const auto completed = departure.step(sample, 1300);
    CHECK(completed.action == Action::release_drive && completed.officer == 201 && completed.vehicle == 301);
    departure.confirm_release(completed);
    sample.officers[0].movement = Task::owned_finished;
    CHECK(departure.step(sample, 1700).action == Action::none);
    CHECK(departure.phase() == Phase::incomplete);
    return 0;
}

int empty_record_requires_repeated_native_no_task_confirmation() {
    Vacancy vacancy{};
    CHECK(!vacancy.confirm(true, 7, 100));
    CHECK(!vacancy.confirm(true, 7, 500));
    CHECK(!vacancy.confirm(false, 7, 900));
    CHECK(!vacancy.confirm(true, 7, 1300));
    CHECK(!vacancy.confirm(true, -1, 1700));
    CHECK(!vacancy.confirm(true, 7, 2100));
    CHECK(!vacancy.confirm(true, 7, 4000));
    CHECK(!vacancy.confirm(true, 7, 4400));
    CHECK(vacancy.confirm(true, 7, 4800));
    return 0;
}

int later_empty_receipt_allows_retry_without_claiming_departure() {
    Departure departure{};
    auto sample = at_scene();
    CHECK(departure.begin(foot, sample, 100));
    CHECK(departure.step(sample, 100).action == Action::walk);
    sample.officers[0].movement = Task::foreign;
    CHECK(departure.step(sample, 500).action == Action::none);
    CHECK(departure.cleanup_pending());

    sample.officers[0].movement = Task::unknown;
    CHECK(departure.step(sample, 900).action == Action::none);
    CHECK(departure.cleanup_pending());
    sample.officers[0].movement = Task::verified_empty;
    CHECK(departure.step(sample, 1300).action == Action::none);
    CHECK(departure.phase() == Phase::incomplete && !departure.movement_started());
    return 0;
}

}  // namespace

int main() {
    for (int (*test)() : {leave_in_original_vehicle, leave_on_foot, never_order_a_reassigned_or_unidentified_unit,
                         retain_receipts_until_a_confirmed_release, defer_cleanup_while_the_record_or_permissions_are_unclear,
                         stopping_does_not_submit_follow_up_orders,
                         preserve_the_live_officers_cleanup_when_their_partner_is_missing,
                         driving_cleanup_requires_the_original_vehicle_without_requiring_both_officers,
                         empty_record_requires_repeated_native_no_task_confirmation,
                         later_empty_receipt_allows_retry_without_claiming_departure}) {
        if (const auto line = test()) {
            std::fprintf(stderr, "PoliceMenu 遣散夹具第 %d 行失败\n", line);
            return 1;
        }
    }
    std::puts("PoliceMenu 遣散夹具通过");
    return 0;
}
