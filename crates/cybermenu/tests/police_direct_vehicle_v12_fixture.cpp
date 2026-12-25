#include "../src/gameplay_police_direct_vehicle_v12.hpp"

#include <cassert>

using namespace police_direct_vehicle_v12;

constexpr bool read_progress() {
    Book book;
    constexpr std::uintptr_t base = 0x1000, other_base = 0x2000, entity = 0x3000;
    constexpr std::uint32_t handle = 0x441234;
    if (book.progress(base, 0) != Progress::none) return false;

    const auto first = book.reserve(base, 100);
    if (book.progress(base, first) != Progress::model_streaming ||
        book.progress(other_base, first) != Progress::none ||
        !book.waiting_for_spawn(base, first, true, 0) ||
        book.progress(base, first) != Progress::spawn_blocked ||
        !book.cancel(base, first) || book.progress(base, first) != Progress::spawn_blocked) return false;

    const auto late = book.reserve(base, 200);
    if (!book.submit(base, late, 200) || book.progress(base, late) != Progress::creation_callback ||
        book.cancel(base, late) || !book.complete(late, entity, handle) ||
        book.progress(base, late) != Progress::creation_callback || !book.forget(base, late) ||
        book.progress(base, late) != Progress::creation_callback) return false;

    const auto ready = book.reserve(base, 300);
    if (!book.submit(base, ready, 300) || !book.complete(ready, entity, handle) ||
        book.progress(base, ready) != Progress::police_preset ||
        !book.confirm(base, ready, entity, handle) || !book.forget(base, ready) ||
        book.progress(base, ready) != Progress::complete) return false;

    const auto failed = book.reserve(base, 400);
    if (!book.submit(base, failed, 400) || !book.fail(failed) || !book.cancel(base, failed) ||
        book.progress(base, failed) != Progress::native_fault) return false;

    const auto fault = book.reserve(base, 500);
    return book.fault(base, fault) && book.cancel(base, fault) && book.progress(base, fault) == Progress::native_fault;
}

static_assert(read_progress(), "回收期间和完成后保留对应票据的末次车辆阶段");

int main() {
    Book book;
    constexpr std::uintptr_t base = 0x1000;
    constexpr std::uintptr_t other_base = 0x2000;
    constexpr std::uintptr_t entity = 0x3000;
    constexpr std::uint32_t handle = 0x441234;
    constexpr std::uint32_t next_generation = 0x841234;

    const auto first = book.reserve(base, 100);
    assert(first && !book.find(other_base, first));
    assert(book.find(base, first)->phase == Phase::loading);
    assert(book.submit(base, first, 120));
    assert(!book.complete(first + 1, entity, handle));
    assert(book.complete(first, entity, handle));
    assert(book.complete(first, entity, handle));
    assert(book.find(base, first)->phase == Phase::configuring);
    assert(!book.find_vehicle(base, handle));
    assert(book.confirm(base, first, entity, handle));
    assert(book.find_vehicle(base, handle)->ticket == first);
    assert(!book.forget(other_base, first));
    assert(book.forget(base, first));

    const auto cancelled = book.reserve(base, 200);
    assert(cancelled > first && book.submit(base, cancelled, 210));
    assert(!book.cancel(base, cancelled));
    assert(book.complete(cancelled, entity, next_generation));
    assert(!book.confirm(base, cancelled, entity, next_generation));
    assert(!book.find_vehicle(base, next_generation));
    assert(book.find(base, cancelled)->phase == Phase::rollback);
    assert(book.forget(base, cancelled));

    const auto missing = book.reserve(base, 300);
    assert(book.submit(base, missing, 310));
    assert(book.find(base, missing)->expires == 310 + creation_ms);
    assert(book.fail(missing));
    assert(book.cancel(base, missing));
    assert(!book.find(base, missing));

    const auto loading = book.reserve(base, 400);
    assert(book.cancel(base, loading));
    assert(!book.complete(loading, entity, handle));

    const auto partial = book.reserve(base, 500);
    assert(book.submit(base, partial, 510));
    assert(book.complete(partial, entity, handle));
    assert(!book.complete(partial, entity, next_generation));
    assert(book.find(base, partial)->phase == Phase::quarantined);
    assert(!book.confirm(base, partial, entity, handle));
    assert(!book.cancel(base, partial));

    // 验证方向按弧度给出，且沿用游戏世界向量约定。
    const auto north = orientation(0.0f);
    assert(north.right[0] == 1.0f && north.forward[1] == 1.0f && north.up[2] == 1.0f);
    const auto west = orientation(1.5707963268f);
    assert(west.forward[0] < -0.99f && std::fabs(west.forward[1]) < 0.001f);
    assert(finite_spawn(25, -74, 4, 0) && !finite_spawn(32768, -74, 4, 0));
}
