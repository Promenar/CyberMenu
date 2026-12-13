// 实体池和坐标沿用 spawn.rs 的约定。投影入口由本地 NativeDB 表定位，
// 仅接受已核对签名的单机脚本帧。脚本和窗口之间不传递实体指针。
constexpr GameEntry npc_screen{0x03C0C570, 0x453B1325B90D23E4ull};
constexpr GameEntry npc_screen_impl{0x03C2DD40, 0xD7903983630D4EFCull};
bool npc_projection_ready = false;
struct NpcSample {
    std::uint64_t model;
    std::uint32_t handle, pop;
    float metres, x, y, top, bottom;
};
static_assert(sizeof(NpcSample) == 40 && offsetof(NpcSample, metres) == 16);

bool project_npc(std::uintptr_t base, Position p, float& x, float& y) {
    Cell xyz[2]{};
    std::memcpy(xyz, &p, sizeof(p));
    return guarded_ammo_vm<std::uint8_t>(base, npc_screen, xyz[0], xyz[1],
        reinterpret_cast<Cell>(&x), reinterpret_cast<Cell>(&y)) &&
        std::isfinite(x) && std::isfinite(y) && x >= 0 && x <= 1 && y >= 0 && y <= 1;
}

int npc_candidates(std::uintptr_t base, NpcSample* out, int capacity) {
    const auto me = player_token(base);
    if (!me.player || valid_ped(base, me.handle) != me.player) return 0;
    const auto here = ped_position(me.player);
    const auto pool = *reinterpret_cast<const std::uintptr_t*>(base + entity_pools + 3 * 8);
    if (!pool || !valid_position(here)) return 0;
    const auto h = *reinterpret_cast<const EntityPoolHeader*>(pool);
    if (!h.entries || !h.marks || !h.occupied_mask || h.count > 65536 ||
        h.stride < 0xEC || h.stride > 65536) return 0;
    int n = 0;
    for (std::uint32_t i = 0; i < h.count && n < capacity; ++i) {
        const auto ped = h.entries + std::uintptr_t(i) * h.stride;
        if (ped == me.player || (~reinterpret_cast<const std::uint32_t*>(h.marks)[i] & h.occupied_mask)) continue;
        const auto handle = *reinterpret_cast<const std::uint32_t*>(ped + 0x9C);
        if ((handle >> 17 & 31) != 3 || (handle & 0x1FFFF) != i) continue;
        const auto at = ped_position(ped);
        if (!valid_position(at)) continue;
        const auto dx = here.x - at.x, dy = here.y - at.y, dz = here.z - at.z;
        const float d2 = dx*dx + dy*dy + dz*dz;
        if (d2 > 40.f*40.f) continue;
        const auto model = *reinterpret_cast<const std::uintptr_t*>(ped + 0x20);
        if (!model) continue;
        NpcSample one{};
        one.handle = handle;
        one.model = *reinterpret_cast<const std::uint64_t*>(model + 0x60);
        one.pop = *reinterpret_cast<const std::uint32_t*>(ped + 0xE8);
        one.metres = std::sqrt(d2);
        if (!one.model || !project_npc(base, at, one.x, one.y)) continue;
        float ignore = 0;
        if (!project_npc(base, {at.x, at.y, at.z + .92f}, ignore, one.top)) one.top = one.y;
        if (!project_npc(base, {at.x, at.y, at.z - .94f}, ignore, one.bottom)) one.bottom = one.y;
        if (one.top == one.y) one.top = std::fmax(0.f, 2*one.y - one.bottom);
        if (one.bottom == one.y) one.bottom = std::fmin(1.f, 2*one.y - one.top);
        if (one.bottom <= one.top || *reinterpret_cast<const std::uint32_t*>(ped+0x9C) != handle) continue;
        out[n++] = one;
    }
    return n;
}

// 调用者已持有脚本桥互斥量，复用脚本栈余量检查、锁及异常清理。
extern "C" int mandy_npc_project(std::uintptr_t base, NpcSample* out, int capacity) noexcept {
    if (!npc_projection_ready || script.base != base || script.disabled || !out || capacity < 1 || capacity > 128)
        return -1;
    __try {
        if (!game_foreground() || ammo_thread_id() == UINT32_MAX || !gameplay_unpaused(base)) return 0;
        return with_ammo_lock(base, [&]() -> int {
            if (guarded_ammo_vm<int>(base, network_script) || guarded_ammo_vm<int>(base, script_id) <= 0) return 0;
            return npc_candidates(base, out, capacity);
        });
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return -1;
    }
}
