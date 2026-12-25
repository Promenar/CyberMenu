#pragma once

#ifndef MANDYMENU_WAYPOINT_TEST
extern const GameEntry is_car_model, is_bike_model, is_bicycle_model, is_quad_model, is_bus_model;
std::uintptr_t tracker_no_component(std::uintptr_t, std::uint32_t);
#endif

namespace waypoint_detail {

enum class Step { waiting, move, changed, no_landing, arrived, unconfirmed };

struct Observation {
    bool same_request;
    bool expired;
    bool has_landing;
    bool attempted;
    bool arrived;
};

constexpr Step next(const Observation& observed) {
    if (observed.attempted) {
        return observed.same_request && observed.arrived ? Step::arrived : Step::unconfirmed;
    }
    if (!observed.same_request) return Step::changed;
    if (observed.expired) return Step::no_landing;
    return observed.has_landing ? Step::move : Step::waiting;
}

static_assert(next({true, false, false, false, false}) == Step::waiting);
static_assert(next({true, false, true, false, false}) == Step::move);
static_assert(next({false, false, true, false, false}) == Step::changed);
static_assert(next({true, true, true, false, false}) == Step::no_landing);
static_assert(next({true, false, true, true, false}) == Step::unconfirmed);
static_assert(next({true, false, true, true, true}) == Step::arrived);
static_assert(next({false, false, true, true, true}) == Step::unconfirmed);
static_assert(next({true, true, true, true, false}) == Step::unconfirmed);

constexpr bool marker_coordinates_present(float x, float y, float z) {
    return x != 0.0f || y != 0.0f || z != 0.0f;
}

static_assert(!marker_coordinates_present(0.0f, -0.0f, 0.0f));
static_assert(marker_coordinates_present(0.0f, 120.0f, 0.0f));
static_assert(marker_coordinates_present(0.0f, 0.0f, 4.0f));

constexpr bool ground_height_is_valid(bool found, float height, float probe_height) {
    return found && height > -5000.0f && height < 5000.0f && height < probe_height;
}

static_assert(ground_height_is_valid(true, 42.25f, 80.0f));
static_assert(ground_height_is_valid(true, 0.0f, 80.0f));
static_assert(ground_height_is_valid(true, -4.0f, 80.0f));
static_assert(!ground_height_is_valid(false, 0.0f, 80.0f));
static_assert(!ground_height_is_valid(true, 80.0f, 80.0f));
static_assert(!ground_height_is_valid(true, -5000.0f, 80.0f));

template <typename Probe, typename Request>
constexpr bool poll_landing(unsigned long long now, unsigned long long& next_request,
                            const Probe& probe, const Request& request) {
    if (probe()) return true;
    if (now >= next_request) {
        request();
        next_request = now + 250;
    }
    return false;
}

constexpr bool delayed_landing_requests_collision() {
    unsigned long long next_request = 0;
    unsigned requests = 0;
    bool ground_ready = false;
    struct Probe {
        const bool& ready;
        constexpr bool operator()() const { return ready; }
    };
    struct Request {
        unsigned& count;
        constexpr void operator()() const { ++count; }
    };
    const Probe probe{ground_ready};
    const Request request{requests};
    if (poll_landing(100, next_request, probe, request) || requests != 1) return false;
    if (poll_landing(150, next_request, probe, request) || requests != 1) return false;
    if (poll_landing(350, next_request, probe, request) || requests != 2) return false;
    ground_ready = true;
    return poll_landing(600, next_request, probe, request) && requests == 2;
}

static_assert(delayed_landing_requests_collision(), "ground query must request collision while waiting");

#ifndef MANDYMENU_WAYPOINT_TEST

// 本构建的脚本包装器和标记存储访问来自 VISE 898a2e9 列表与本机 PE。
constexpr GameEntry is_active{0x044C0DE0, 0xA4798ACAA9ED13EEull};
constexpr GameEntry coords{0x044BE440, 0x555BA0FCE0BE2EC4ull};
constexpr GameEntry get_marker_manager{0x00D8A760, 0x746D72EF4D8D8AB1ull};
constexpr GameEntry get_active_record_coords{0x022ADAB0, 0x3267A1696FA7E2CEull};
constexpr GameEntry ground_normal{0x03E85910, 0x3E1707A7AAE0B147ull};
// Xbox 1.0.2.1 的 REQUEST_COLLISION_AT_COORD，参数为两槽 Vector3。
constexpr GameEntry request_collision{0x04469E80, 0xD8A19416B0A70F4Full};
constexpr GameEntry on_foot{0x04BD1280, 0xA768D3C009636911ull};
constexpr GameEntry dead_or_dying{0x04BD0030, 0xA19349AF366F1298ull};
constexpr GameEntry switching_player{0x0445FE00, 0xC93A228E7C537AF6ull};
constexpr GameEntry set_coords{0x03C136D0, 0xCE8EDECC2F588A96ull};
constexpr GameEntry get_coords{0x03C09D00, 0x87158F9878A2E0BAull};
constexpr GameEntry get_model{0x03C0A460, 0xD5E09F4A55CB1929ull};
constexpr GameEntry entering_vehicle{0x04BF5B70, 0x8814C815E49DE7A7ull};
constexpr GameEntry exiting_transport{0x04BF5B00, 0xC7E5035E3E5ADC69ull};
constexpr GameEntry forward_vector{0x03C09E60, 0x109CDAA7E04A09F5ull};
constexpr GameEntry forward_vector_core{0x05DAB210, 0xB883DBBD9DAF5B02ull};
constexpr GameEntry model_dimensions{0x03E867B0, 0x3ADC5D049E347710ull};
constexpr GameEntry model_dimensions_core{0x020A1740, 0xFBBE74EE8C6B744Cull};
constexpr GameEntry coords_move_core{0x05872C60, 0x763E38C880A70B2Bull};
constexpr GameEntry coords_move_entity{0x01B74440, 0xAF096D916E29F5C6ull};
constexpr GameEntry coords_move_vehicle{0x01E18B50, 0x03882638A1D515B9ull};
constexpr std::uintptr_t marker_manager = 0x074FC268;
constexpr ULONGLONG readiness_age_ms = 750;

struct alignas(16) Vector {
    Position value;
    float padding;

    GameRef cells() const {
        GameRef packed{};
        std::memcpy(&packed, this, sizeof(packed));
        return packed;
    }
};
static_assert(sizeof(Vector) == sizeof(GameRef));

struct Marker {
    std::uintptr_t record;
    std::uintptr_t coordinate_provider;
    Position point;

    bool same(Marker other) const {
        return record == other.record && coordinate_provider == other.coordinate_provider &&
            point.x == other.point.x && point.y == other.point.y;
    }
};

struct Transport {
    GameRef ped{};
    ToggleTarget car{};
    std::uint64_t model{};

    GameRef entity_ref() const { return car.entity ? car.ref : ped; }

    bool same(const Transport& other) const {
        return ped.a == other.ped.a && ped.b == other.ped.b && car.same(other.car) && model == other.model;
    }
};

struct Ready {
    std::uintptr_t base;
    PlayerToken player;
    std::uintptr_t ped;
    Marker marker;
    Transport transport;
    ULONGLONG sampled;
    int status;
};

struct Session {
    Action request;
    Marker marker;
    Transport transport;
    std::uint32_t probes;
    ULONGLONG next_collision_request;
    bool attempted;
    int receipt;

    bool same(const Action& action) const {
        return request.expires == action.expires && request.player == action.player && request.handle == action.handle &&
            request.ped == action.ped && request.kind == action.kind && request.preset == action.preset &&
            request.tracker_entity == action.tracker_entity && request.tracker_handle == action.tracker_handle;
    }
};

Ready last_readiness{}, last_short_readiness{};
Session session{};
bool vehicle_travel_available{};
ULONGLONG last_captured_expiry[2]{};

bool read_marker_identity(std::uintptr_t base, Marker& marker) {
    std::uintptr_t manager = 0;
    if (!read_game_value(base + marker_manager, manager) || !manager || manager > UINTPTR_MAX - 8 ||
        !read_game_value(manager + 8, marker.record)) return false;
    if (!marker.record) return true;
    return marker.record <= UINTPTR_MAX - 0xB0 &&
        read_game_value(marker.record + 0xB0, marker.coordinate_provider) && marker.coordinate_provider;
}

int read_marker(std::uintptr_t base, Marker& marker) {
    // Active 也可表示地图界面的编辑状态。坐标 getter 只有在真实记录存在时才读取坐标。
    if (!read_marker_identity(base, marker)) return unconfirmed_v34;
    if (!marker.record || !guarded_ammo_vm<std::uint8_t>(base, is_active)) return not_ready_v34;
    const auto point = guarded_ammo_vm<Vector>(base, coords).value;
    Marker current{};
    if (!valid_position(point) || !marker_coordinates_present(point.x, point.y, point.z) ||
        !read_marker_identity(base, current) ||
        current.record != marker.record || current.coordinate_provider != marker.coordinate_provider)
        return unconfirmed_v34;
    marker.point = point;
    return applied_v34;
}

int inspect_transport(std::uintptr_t base, std::uintptr_t ped, Transport& out) {
    const auto ref = player(base);
    if (!ped || resolve_entity_ref(base, ref) != ped || !ammo_entity_exists(base, ref) ||
        guarded_ammo_vm<std::uint8_t>(base, dead_or_dying, ref.a, ref.b, 0u) ||
        guarded_ammo_vm<std::uint8_t>(base, switching_player)) return not_ready_v34;
    if (vehicle_travel_available &&
        guarded_ammo_vm<std::uint8_t>(base, entering_vehicle, ref.a, ref.b)) return not_ready_v34;
    if (!guarded_ammo_vm<std::uint8_t>(base, in_vehicle, ref.a, ref.b, 0u, 0u, 0u)) {
        if (!guarded_ammo_vm<std::uint8_t>(base, on_foot, ref.a, ref.b) ||
            guarded_ammo_vm<std::uint8_t>(base, in_vehicle, ref.a, ref.b, 1u, 0u, 0u)) return waypoint_on_foot_v34;
        out.ped = ref;
        return applied_v34;
    }
    if (!vehicle_travel_available) return waypoint_on_foot_v34;
    const auto ride = guarded_ammo_vm<GameRef>(base, current_vehicle, ref.a, ref.b, 0u);
    if (ride.empty() || !resolve_entity_ref(base, ride)) return not_ready_v34;
    if (guarded_ammo_vm<std::uint8_t>(base, exiting_transport, ref.a, ref.b, ride.a, ride.b)) return not_ready_v34;
    const auto driver = guarded_ammo_vm<GameRef>(base, person_in_seat, ride.a, ride.b, std::int32_t{-1});
    if (!actual_driver(ref, driver)) return travel_passenger_v34;
    const auto car = current_driver_vehicle(base, tracker_no_component);
    if (!car.entity || car.ref.a != ride.a || car.ref.b != ride.b) return unconfirmed_v34;
    const auto model = guarded_ammo_vm<std::uint64_t>(base, get_model, ride.a, ride.b);
    if (!model) return unconfirmed_v34;
    for (const auto road_model : {is_car_model, is_bike_model, is_bicycle_model, is_quad_model, is_bus_model}) {
        if (guarded_ammo_vm<std::uint8_t>(base, road_model, model)) {
            out = {ref, car, model};
            return applied_v34;
        }
    }
    return travel_ground_only_v34;
}

bool same_player(std::uintptr_t base, const Action& action) {
    const auto token = player_token(base);
    return token.player == action.player && token.handle == action.handle &&
        valid_ped(base, token.handle) == action.ped;
}

float horizontal_distance_squared(Position a, Position b) {
    const auto dx = a.x - b.x;
    const auto dy = a.y - b.y;
    return dx * dx + dy * dy;
}

bool valid_destination(Position at) {
    return valid_position(at) && std::abs(at.x) < 32768.0f && std::abs(at.y) < 32768.0f && at.z > -200.0f;
}

bool short_destination(Position start, Position forward, unsigned direction, Position& destination) {
    constexpr float stride = 5.0f;
    if (!valid_position(start)) return false;
    if (direction == 3) destination = {start.x, start.y, start.z + stride};
    else if (direction == 1 || direction == 2) {
        const auto magnitude = std::hypot(forward.x, forward.y);
        if (!std::isfinite(magnitude) || !std::isfinite(forward.z) || magnitude <= 0.001f) return false;
        const auto distance = direction == 1 ? stride : -stride;
        destination = {start.x + (forward.x / magnitude) * distance,
            start.y + (forward.y / magnitude) * distance, start.z};
    } else return false;
    return valid_destination(destination);
}

bool vehicle_origin_height(Position lower, Position upper, float& offset) {
    if (!valid_position(lower) || !valid_position(upper) || lower.x >= upper.x || lower.y >= upper.y ||
        lower.z >= upper.z || std::abs(lower.z) >= 10.0f || upper.z - lower.z >= 20.0f) return false;
    offset = std::abs(lower.z);
    return true;
}

bool landing_offset(std::uintptr_t base, const Transport& target, float& offset) {
    if (!target.car.entity) { offset = 0.75f; return true; }
    const auto missing = std::nanf("");
    Vector lower{{missing, missing, missing}, 0}, upper = lower;
    guarded_ammo_vm(base, model_dimensions, target.model, reinterpret_cast<Cell>(&lower), reinterpret_cast<Cell>(&upper));
    // 原版车辆传送在目标地面 Z 上加模型局部下沿 115608–115624。
    return vehicle_origin_height(lower.value, upper.value, offset);
}

bool find_landing(std::uintptr_t base, Position marker, float probe_height, float offset, Position& destination) {
    // 只读当前已流送的碰撞地面。探针高度和标记高度均不作为落点。
    float height = std::nanf("");
    Vector normal{};
    const auto packed = Vector{{marker.x, marker.y, probe_height}, 0.0f}.cells();
    const auto found = guarded_ammo_vm<std::uint8_t>(base, ground_normal, packed.a, packed.b,
        reinterpret_cast<Cell>(&height), reinterpret_cast<Cell>(&normal)) != 0;
    if (!ground_height_is_valid(found, height, probe_height)) return false;
    destination = {marker.x, marker.y, height + offset};
    return valid_destination(destination);
}

constexpr bool travel_requires_capture_range(const Action& action) {
    return action.kind == waypoint && !action.tracker_entity;
}

bool same_travel_request(std::uintptr_t base, const Session& trip, const Action& action) {
    if (!trip.same(action) || GetTickCount64() >= action.expires || !game_foreground() || !same_player(base, action) ||
        guarded_ammo_vm<std::int32_t>(base, network_script) != 0) return false;
    // 保留步行航点的原接收范围。驾驶和短距传送核对控制身份，不用点击时的坐标限制滑行。
    if (travel_requires_capture_range(action) && !within_capture_range(ped_position(action.ped), action.position)) return false;
    Transport current{};
    if (inspect_transport(base, action.ped, current) != applied_v34 || !trip.transport.same(current)) return false;
    if (action.kind != waypoint) return true;
    Marker marker{};
    return read_marker(base, marker) == applied_v34 && trip.marker.same(marker);
}

struct Seats {
    GameRef occupants[64]{};
    int count{};

    bool same(const Seats& other) const {
        if (count != other.count) return false;
        for (int i = 0; i < count; ++i) {
            if (occupants[i].a != other.occupants[i].a || occupants[i].b != other.occupants[i].b) return false;
        }
        return true;
    }
};

bool occupied_seats(std::uintptr_t base, const Transport& target, Seats& seats) {
    if (!target.car.entity) return true;
    const auto count = guarded_ammo_vm<std::int32_t>(base, model_seats, target.model);
    if (count <= 0 || count > static_cast<int>(sizeof(seats.occupants) / sizeof(seats.occupants[0]))) return false;
    const auto car = target.car.ref;
    for (int i = 0; i < count; ++i) {
        const auto occupant = guarded_ammo_vm<GameRef>(base, person_in_seat, car.a, car.b, i - 1);
        if (!occupant.empty() && !resolve_entity_ref(base, occupant)) return false;
        seats.occupants[i] = occupant;
    }
    seats.count = count;
    return actual_driver(target.ped, seats.occupants[0]);
}

bool heading_preserved(Position original, Position observed) {
    if (!valid_position(original) || !valid_position(observed)) return false;
    const auto a = std::hypot(original.x, original.y), b = std::hypot(observed.x, observed.y);
    if (a <= 0.001f || b <= 0.001f)
        return a <= 0.001f && b <= 0.001f && std::abs(original.z) > 0.99f &&
            std::abs(observed.z - original.z) <= 0.001f;
    const auto aligned = (original.x / a) * (observed.x / b) + (original.y / a) * (observed.y / b);
    return aligned >= 0.999f;
}

template<class Move, class Readback>
int submit_travel(Session& trip, ScriptOutput& out, const Move& move, const Readback& readback) {
    out.progress = 3;
    if (trip.attempted) return trip.receipt;
    // 记录一次性提交。执行异常或回读失败时保留未确认回执。
    trip.attempted = true;
    move();
    if (readback()) trip.receipt = applied_v34;
    return trip.receipt;
}

int write_destination(std::uintptr_t base, Session& trip, const Action& action,
                      Position destination, Position heading, ScriptOutput& out) {
    Seats before{};
    if (trip.transport.car.entity && !heading_preserved(heading, heading)) return unconfirmed_v34;
    if (!occupied_seats(base, trip.transport, before) || !same_travel_request(base, trip, action))
        return waypoint_changed_v34;
    const auto target = trip.transport.entity_ref();
    const auto packed = Vector{destination, 0.0f}.cells();
    return submit_travel(trip, out,
        [&] {
            // 载具原生分支同时移动各座乘员。
            guarded_ammo_vm(base, set_coords, target.a, target.b, packed.a, packed.b, 0u, 0u, 0u, cell(0.0f));
        },
        [&] {
            const auto actual = guarded_ammo_vm<Vector>(base, get_coords, target.a, target.b, 1u).value;
            if (!same_player(base, action) || !valid_position(actual) ||
                horizontal_distance_squared(actual, destination) > 0.25f ||
                std::abs(actual.z - destination.z) > 0.50f) return false;
            Transport current{};
            if (inspect_transport(base, action.ped, current) != applied_v34 || !trip.transport.same(current)) return false;
            if (!trip.transport.car.entity) return true;
            const auto observed = guarded_ammo_vm<Vector>(base, forward_vector, target.a, target.b).value;
            Seats after{};
            return heading_preserved(heading, observed) && occupied_seats(base, current, after) && before.same(after);
        });
}

int tick(std::uintptr_t base, Session& trip, const Action& action, ScriptOutput* out) {
    if (trip.same(action) && trip.attempted) {
        out->progress = 3;
        return trip.receipt;
    }
    const auto expired = [&] { return GetTickCount64() >= action.expires; };
    if (expired()) return action.kind == waypoint ? waypoint_no_landing_v34 : waypoint_changed_v34;
    const auto unchanged = [&] { return same_travel_request(base, trip, action); };
    if (!unchanged()) return waypoint_changed_v34;
    const auto target = trip.transport.entity_ref();
    if (action.kind == short_teleport) {
        const auto start = guarded_ammo_vm<Vector>(base, get_coords, target.a, target.b, 1u).value;
        const auto heading = action.preset != 3 || trip.transport.car.entity
            ? guarded_ammo_vm<Vector>(base, forward_vector, target.a, target.b).value : Position{};
        Position destination{};
        if (!short_destination(start, heading, action.preset, destination)) return unconfirmed_v34;
        return write_destination(base, trip, action, destination, heading, *out);
    }
    constexpr float heights[]{1200.0f, 500.0f, 200.0f, 80.0f};
    const auto height = heights[trip.probes++ % 4];
    const auto point = trip.marker.point;
    Position landing{};
    float offset{};
    if (!landing_offset(base, trip.transport, offset)) return unconfirmed_v34;
    const auto found = poll_landing(GetTickCount64(), trip.next_collision_request,
        [&] { return find_landing(base, point, height, offset, landing); },
        [&] {
            if (std::abs(point.x) >= 32768.0f || std::abs(point.y) >= 32768.0f || !unchanged()) return;
            // 使用标记坐标请求流送，角色位置保持原样直到取得实际地面。
            const auto packed = Vector{point, 0.0f}.cells();
            guarded_ammo_vm(base, request_collision, packed.a, packed.b);
        });
    switch (next({unchanged(), expired(), found, false, false})) {
    case Step::changed:
        return expired() ? waypoint_no_landing_v34 : waypoint_changed_v34;
    case Step::no_landing: return waypoint_no_landing_v34;
    case Step::waiting: return pending_v34;
    case Step::move: break;
    default: return unconfirmed_v34;
    }

    const auto heading = trip.transport.car.entity ? guarded_ammo_vm<Vector>(base, forward_vector, target.a, target.b).value
        : Position{};
    return write_destination(base, trip, action, landing, heading, *out);
}

#endif

} // namespace waypoint_detail

#ifndef MANDYMENU_WAYPOINT_TEST

bool waypoint_supported(std::uintptr_t base) {
    using namespace waypoint_detail;
    return supported(base, {is_active, coords, get_marker_manager, get_active_record_coords,
        ground_normal, request_collision, on_foot, dead_or_dying, switching_player,
        set_coords, get_coords, in_vehicle, entity_exists, entity_from_ref});
}

bool short_travel_supported(std::uintptr_t base) {
    using namespace waypoint_detail;
    return supported(base, {on_foot, dead_or_dying, switching_player, in_vehicle, entity_exists, entity_from_ref,
        set_coords, get_coords, forward_vector, forward_vector_core});
}

bool vehicle_travel_supported(std::uintptr_t base) {
    using namespace waypoint_detail;
    return short_travel_supported(base) && supported(base, {current_vehicle, person_in_seat, get_model, entering_vehicle,
        exiting_transport, is_car_model, is_bike_model, is_bicycle_model, is_quad_model, is_bus_model, model_seats, model_seats_impl,
        model_dimensions, model_dimensions_core, coords_move_core, coords_move_entity, coords_move_vehicle});
}

bool travel_action(unsigned kind) {
    return kind == waypoint || kind == short_teleport;
}

constexpr int travel_gate(const Action& action, ULONGLONG now, bool noclip_requested, bool collision_pending,
                          bool drive_pending, int validated_target) {
    if (!action.tracker_entity && (noclip_requested || collision_pending)) return waypoint_noclip_v34;
    if (collision_pending) return now < action.expires ? pending_v34 : waypoint_noclip_v34;
    if (validated_target != applied_v34) return validated_target;
    if (drive_pending) return now < action.expires ? pending_v34 : travel_drive_busy_v34;
    return applied_v34;
}

constexpr int travel_ready_status(int status, bool vehicle, bool noclip_requested, bool collision_pending) {
    if (status != applied_v34) return status;
    if (!vehicle && (noclip_requested || collision_pending)) return waypoint_noclip_v34;
    if (vehicle && collision_pending) return pending_v34;
    return applied_v34;
}

void travel_readiness(std::uintptr_t base, bool marked, bool nearby, bool noclip_requested, bool collision_pending,
                      ScriptOutput& out) {
    using namespace waypoint_detail;
    const auto visible_status = [&](const waypoint_detail::Ready& ready) {
        return static_cast<std::uint8_t>(travel_ready_status(ready.status, ready.transport.car.entity != 0,
            noclip_requested, collision_pending));
    };
    const auto publish = [&](const waypoint_detail::Ready& ready, const waypoint_detail::Ready& short_ready) {
        if (marked) {
            last_readiness = ready;
            out.settings[waypoint] = visible_status(ready);
        }
        if (nearby) {
            last_short_readiness = short_ready;
            out.settings[short_teleport] = visible_status(short_ready);
        }
    };
    if (!game_foreground()) {
        waypoint_detail::Ready unavailable{};
        unavailable.status = not_ready_v34;
        publish(unavailable, unavailable);
        return;
    }
    __try {
        with_ammo_lock(base, [&] {
            const auto token = player_token(base);
            const auto ped = valid_ped(base, token.handle);
            waypoint_detail::Ready ready{base, token, ped, {}, {}, GetTickCount64(), not_ready_v34};
            if (token.player && ped) ready.status = inspect_transport(base, ped, ready.transport);
            if (!ready.transport.car.entity) ready.status = travel_ready_status(ready.status, false, noclip_requested, collision_pending);
            auto short_ready = ready;
            if (marked && ready.status == applied_v34) {
                ready.status = read_marker(base, ready.marker);
                if (ready.status == not_ready_v34) ready.status = drive_no_marker_v34;
            }
            const auto after = player_token(base);
            if (token.player != after.player || token.handle != after.handle || !game_foreground())
                ready.status = short_ready.status = unconfirmed_v34;
            publish(ready, short_ready);
        });
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        waypoint_detail::Ready unavailable{};
        unavailable.status = unconfirmed_v34;
        publish(unavailable, unavailable);
    }
}

int capture_travel(std::uintptr_t base, Action& action, ULONGLONG now) {
    using namespace waypoint_detail;
    const auto& ready = action.kind == waypoint ? last_readiness : last_short_readiness;
    if (ready.base != base || now - ready.sampled > readiness_age_ms ||
        ready.player.player != action.player || ready.player.handle != action.handle || ready.ped != action.ped)
        return not_ready_v34;
    if (ready.status != applied_v34) return ready.status;
    if (ready.transport.car.entity && valid_entity(base, ready.transport.car.handle, vehicle_kind) != ready.transport.car.entity)
        return waypoint_changed_v34;
    action.tracker_entity = ready.transport.car.entity;
    action.tracker_handle = ready.transport.car.handle;
    // 同毫秒收下的两个独立动作也要保留各自回执。
    auto& previous_expiry = last_captured_expiry[action.kind == short_teleport];
    action.expires = std::max(action.expires, previous_expiry + 1);
    previous_expiry = action.expires;
    session = {action, ready.marker, ready.transport, 0, 0, false, unconfirmed_v34};
    return applied_v34;
}

int travel_before_stopping(std::uintptr_t base, const Action& action) {
    if (GetTickCount64() >= action.expires) return travel_drive_busy_v34;
    __try {
        return with_ammo_lock(base, [&] {
            return waypoint_detail::same_travel_request(base, waypoint_detail::session, action)
                ? applied_v34 : waypoint_changed_v34;
        });
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return unconfirmed_v34;
    }
}

constexpr std::uint32_t travel_fault_mask(unsigned feature, int progress) {
    return progress == 3 ? mask(waypoint) | mask(short_teleport) : mask(static_cast<Feature>(feature));
}

int run_travel(std::uintptr_t base, const Action& action, ScriptOutput* out) {
    __try {
        return with_ammo_lock(base, [&] { return waypoint_detail::tick(base, waypoint_detail::session, action, out); });
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        script.capabilities &= ~travel_fault_mask(action.kind, out->progress);
        return unconfirmed_v34;
    }
}

void reset_waypoint(bool all = false) {
    waypoint_detail::session = {};
    if (all) {
        waypoint_detail::last_readiness = {};
        waypoint_detail::last_short_readiness = {};
        waypoint_detail::last_captured_expiry[0] = waypoint_detail::last_captured_expiry[1] = 0;
    }
}

#endif
