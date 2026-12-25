#include "../src/gameplay_police_direct_ped_v12.hpp"
#include <cstdio>

namespace {
using namespace police_direct_ped_v12;

#define CHECK(expr) do { if (!(expr)) return __LINE__; } while (false)

constexpr int exercise() {
    constexpr std::uint64_t first = 0x101, other_wave = 0x201, other_slot = 0x102;
    CHECK(slot_for(first) == 0 && slot_for(other_slot) == 1 && slot_for(other_wave) == 0);
    CHECK(slot_for(0) == -1 && slot_for(0x100) == -1 && slot_for(0x181) == -1);
    CHECK(unpack_progress(first, pack_progress(first, Progress::equipment)) == 6);
    CHECK(unpack_progress(first, pack_progress(other_wave, Progress::equipment)) == 0);
    CHECK(unpack_progress(first, pack_progress(first, Progress::staging)) == 3);
    CHECK(model_matches(0x10001, 0x10001, 0x400082));
    CHECK(!model_matches(0x10001, 0x10002, 0x400082));
    CHECK(!model_matches(0x10001, 0x10001, 0x7FFFFF));
    {
        Receipt receipt{first};
        receipt.created(other_wave, 200, 30, 50);
        receipt.closed(other_wave, 80);
        receipt.created(other_slot, 200, 30, 110);
        CHECK(!receipt.entity && !receipt.closed_at && check_receipt(receipt, first, 400) == Candidate::waiting);
        receipt.created(first, 302, 41, 500);
        CHECK(check_receipt(receipt, first, 739) == Candidate::waiting);
        receipt.created(first, 302, 41, 710);
        CHECK(!receipt.conflict && receipt.created_at == 500 && check_receipt(receipt, first, 740) == Candidate::valid);
        receipt.created(first, 302, 41 + (1 << 22), 750);
        CHECK(check_receipt(receipt, first, 1000) == Candidate::conflict);
    }
    {
        Receipt cancelled{first};
        cancelled.closed(first, 20);
        CHECK(check_receipt(cancelled, first, 259) == Candidate::waiting);
        CHECK(check_receipt(cancelled, first, 260) == Candidate::gone);
        CHECK(check_receipt(cancelled, other_wave, 260) == Candidate::conflict);
        cancelled.created(first, 200, 30, 90);
        CHECK(check_receipt(cancelled, first, 330) == Candidate::valid);
    }
    {
        Receipt receipt{other_wave};
        receipt.created(first, 100, 20, 400);
        receipt.closed(first, 410);
        CHECK(!receipt.entity && !receipt.closed_at);
        receipt.created(other_wave, 100, 21, 420);
        receipt.closed(other_wave, 430);
        CHECK(check_receipt(receipt, other_wave, 660) == Candidate::valid);
        CHECK(receipt.entity == 100 && receipt.handle == 21);
    }
    CHECK(outside_cleanup_range(true, false, false, 1225.0f));
    CHECK(!outside_cleanup_range(true, false, false, 1224.0f));
    CHECK(!outside_cleanup_range(false, false, false, 9000.0f));
    CHECK(!outside_cleanup_range(true, true, false, 9000.0f));
    CHECK(!outside_cleanup_range(true, false, true, 9000.0f));
    CHECK(safe_staging(true, false, false, 3600.0f));
    CHECK(!safe_staging(true, false, false, 3599.0f));
    CHECK(!safe_staging(false, false, false, 9000.0f));
    CHECK(!safe_staging(true, true, false, 9000.0f));
    CHECK(!safe_staging(true, false, true, 9000.0f));
    return 0;
}
static_assert(exercise() == 0, "警员创建回执和可见性门禁夹具");
}

int main() {
    if (const auto line = exercise()) {
        std::fprintf(stderr, "police direct ped fixture failed at line %d\n", line);
        return 1;
    }
    std::puts("police direct ped fixture passed");
}
