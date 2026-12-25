// 仅在单机脚本线程中使用 Xbox 1.0.2.1 的警情接口。
#pragma once
#include "gameplay_police_crews_v261.hpp"
#include "gameplay_police_observation.hpp"
#include "gameplay_police_rapid_v11.hpp"
#define MANDYMENU_POLICE_DISMISS_NATIVE
#include "gameplay_police_dismiss_v11.hpp"
#undef MANDYMENU_POLICE_DISMISS_NATIVE

namespace police_v24 {
namespace rapid = police_rapid_v11;

enum Result : int { retry, ready, no_attacker, player_wanted, accepted, driving, arrived, no_unit, unsupported, uncertain, verifying };
static_assert(retry == 0 && ready == 1 && no_attacker == 2 && player_wanted == 3 &&
    accepted == 4 && driving == 5 && arrived == 6 && no_unit == 7 && unsupported == 8 && uncertain == 9 && verifying == 10);

// Rust 仅记录变化的编号。这些编号不含地址、实体标识或用户数据。
enum Diagnostic : int {
    idle = 0,                     // 无请求。
    binding_pending = 1,          // 同一标题的脚本桥尚未绑定。
    wrong_thread = 2,             // 当前线程不满足游戏 VM 锁的 TLS 校验。
    stack_unavailable = 3,        // 当前脚本栈余量不足。
    inactive_gameplay = 4,        // 游戏暂停、失焦，或缺少单机脚本上下文。
    player_unavailable = 5,      // 本地玩家切换、死亡或身份不同。
    interface_unavailable = 6,   // 构建、入口或锁 TLS 位移无法验证。
    lock_unavailable = 7,        // VM 锁或脚本桥已经停止执行。
    native_fault = 8,             // 警援调用触发了结构化异常。
    wanted_not_zero = 9,          // 玩家有通缉，或等级读回无效。
    invalid_scene = 10,           // 玩家或嫌疑人坐标无效。
    ped_pool_unreadable = 11,     // 角色池未通过读取或布局校验。
    no_current_attacker = 12,    // 未找到仍在攻击同一玩家的 NPC。
    report_cooldown = 13,         // 上一次写入仍未确认，等待引擎处理。
    existing_pending = 14,        // 原生存在已有记录，正在验证它是否仍可观察。
    existing_observed = 15,       // 已有警情已按同一嫌疑人及辖区匹配，只读观察。
    report_publishing = 16,       // 单次犯罪报告已调用，等待引擎发布关联。
    report_observed = 17,         // 犯罪报告后原生警情已经可读，无需坐标请求。
    dispatch_publishing = 18,     // 单次坐标响应取得返回 ID，等待同一 ID 可读。
    dispatch_observed = 19,       // 原生按嫌疑人和辖区回读到了坐标响应的 ID。
    dispatch_rejected = 20,       // 坐标响应入口返回负值。
    incident_unverified = 21,     // 已有或返回的警情在短期限内仍无法匹配。
    wanted_changed = 22,          // 本地玩家的等级或通缉分数发生了变化。
    jurisdiction_changed = 23,   // 等待期间辖区变化，停止后续写入。
    observation_finished = 24,    // 原生警情或观察时限结束。
    units_unreadable = 25,         // 无法核验原生警情的 ItemSet。
    patrol_driving = 26,           // 关联巡逻单位出现持续接近证据。
    officer_present = 27,          // 关联警员已回读到达现场范围。
    officer_departed = 28,         // 再次采样时同一警员已离开现场范围。
    same_frame = 29,              // 当前游戏帧已有请求完成，延后新请求。
    report_fault = 30,             // 报告调用或其后回读触发结构化异常。
    dispatch_fault = 31,           // 坐标响应调用或其后回读触发结构化异常。
    observation_fault = 32,        // 已确认警情的观察调用触发结构化异常。
    engagement_ordered = 33,      // 已向到场警员提交同一嫌疑人的战斗任务。
    engagement_observed = 34,     // 关联警员已进入与该嫌疑人的战斗。
    waiting_for_responders = 35, // 已登记的警情暂未回读到响应警员。
    responders_assigned = 36,    // 已回读到响应警员，正在核对接近或到场。
    response_tier_confirmed = 37, // 同一 NPC 警情已读回至少两级的原生响应下限。
    response_tier_unverified = 38, // 调整请求已发出，原生回读仍待确认。
    disembark_ordered = 39,       // 已向现场停稳的车组发出普通下车任务。
    actual_dispatch_primed = 40,   // 同案实际派遣级别已升到一级。
    actual_dispatch_reinforced = 41, // 分配不足，同案实际派遣级别已升到二级。
    actual_dispatch_after_loss = 42, // 核实警员阵亡，同案实际派遣级别已回读。
    actual_dispatch_unverified = 43, // 无法核验同案实际派遣级别或主调度槽。
    actual_dispatch_at_limit = 44,   // 需要补援时，本案已达到菜单允许的级别。
    initial_response_expired = 45,  // 首次等待期内未观测到本案警员。
    engagement_expired = 46,       // 有效观测中长期无接战或赶赴进展。
    observation_lost = 47,         // 无法重新验证本案，停止本地观察。
    suspect_dead = 48,             // 确认嫌疑人死亡或濒死。
    incident_replaced = 49,        // 嫌疑人已关联另一个原生警情。
    response_withdrawn = 50,       // 玩家撤回本地跟踪和后续补援。
    suspect_unreadable = 51,       // 暂时无法确认嫌疑人的完整实体身份。
    scene_resolved = 52,           // 连续完整回读确认现场威胁已解除。
    scene_threat_observed = 53,    // 当前现场仍有人攻击玩家或与同案警员接战。
    dismissal_observed = 54,      // 已核验本案遣散目标全部离场。
    responders_hostile = 55,      // 已确认本案警员攻击主角或其乘车，暂停本案后续写入。
    direct_assembling = 56,       // 正在等待两辆满载车组的原生回执。
    direct_no_road = 57,          // 起点、终点或净空未能核验。
    direct_wave_incomplete = 58,  // 两辆满员未获共同回执。
    direct_road_confirmed = 59,   // 本批两辆车已取得驾驶任务回执。
    direct_retreat = 60,          // 自有车组正在撤离或等待释放回执。
    direct_retreat_partial = 61,  // 撤离超时或部分车员尚未核实离场。
    gameplay_paused_or_unreadable = 62, // 暂停标记非零或不可读取。
    gameplay_unfocused = 63,      // 本次操作要求游戏在前台。
    script_context_missing = 64,  // 当前回调尚无有效脚本 ID，未调用警情接口。
    script_context_network = 65,  // 当前回调属于网络脚本，未调用警情接口。
    script_context_lost = 66,     // 单机上下文持续不可用，结束本地观察。
};

constexpr GameEntry wanted_level{0x03E885A0, 0x9CCDB6992C479EE8ull};
constexpr GameEntry wanted_score{0x03E88620, 0xDB6D0875DE386825ull};
constexpr GameEntry current_target{0x03CD1250, 0x367FC7E89F85609Dull};
constexpr GameEntry current_target_worker{0x03CE2F30, 0x728BE245C56F4D6Aull};
constexpr GameEntry target_component{0x04DA10F0, 0xD2E07C8E644EF0FEull};
constexpr GameEntry in_combat{0x03CD46A0, 0x30FE97C4B5185C2Eull};
// 同构建 IS_PED_SHOOTING 接受 Ped 双单元参数，读回发动机的逐员开火标志。
constexpr GameEntry ped_shooting{0x04BD1930, 0xA4A12F48CAEF9057ull};
constexpr GameEntry ped_shooting_worker{0x02144960, 0xF9D2F07CC7ACFFC0ull};
constexpr GameEntry is_fleeing{0x04BD05E0, 0x60D8108D59F64A4Aull};
constexpr GameEntry is_fleeing_worker{0x02144D90, 0xEFC23E5C2B20FD61ull};
constexpr GameEntry is_player{0x04BCFB50, 0xB3E3D3C685E8EC10ull};
constexpr GameEntry law_jurisdiction{0x03C1AC50, 0x2E14B1EB693371B6ull};
constexpr GameEntry incident_for_ped{0x03E88160, 0x78D664BFB82F70C0ull};
constexpr GameEntry report_crime{0x03E8F370, 0x2A3A22C313CEDAD0ull};
constexpr GameEntry response_for_coords{0x03E83980, 0x5ADD110DB63CB7A0ull};
constexpr GameEntry suspect_responders{0x03E85290, 0xEFFCFB26F23C98C8ull};
constexpr GameEntry incident_responders{0x03E853D0, 0x15FEA80F7B2B1179ull};
constexpr GameEntry incident_responders_worker{0x03EB27B0, 0xCB4B3766377B1FA9ull};
constexpr GameEntry roster_item_valid{0x03E83C90, 0xFE72C218ADE0DBCFull};
constexpr GameEntry roster_ped_from_item{0x03E86C30, 0xB362EBBA6052B888ull};
constexpr GameEntry death_time{0x04BCD9C0, 0x8CE891767F317C4Bull};
constexpr GameEntry death_time_worker{0x04BE9500, 0x1499EC35D7E51A8Aull};
constexpr GameEntry death_time_component{0x02B83EC0, 0x6283DC5D68325A27ull};
constexpr GameEntry death_clock{0x04FD53C0, 0x4C317CB068983028ull};
constexpr GameEntry entity_dead{0x03C0DDB0, 0xE004812EAFB230CCull};
constexpr GameEntry create_itemset{0x03E83890, 0xD2712EF01EAD798Aull};
constexpr GameEntry destroy_itemset{0x03E83B00, 0x7DEAC95E4C2FBD54ull};
constexpr GameEntry itemset_valid{0x03E8BEB0, 0x0DBF08C96F319249ull};
constexpr GameEntry itemset_size{0x03E85FE0, 0x61C2CA2D2FF095ABull};
constexpr GameEntry indexed_item{0x03E85C20, 0xE75828E20C647B04ull};
constexpr GameEntry entity_from_item{0x03E85480, 0x62A2AC81F4D171E8ull};
constexpr GameEntry game_timer{0x03E85810, 0x842B6A060B852FEEull};
constexpr GameEntry combat_task{0x044C4990, 0x0A6A5E0320FBC7E0ull};
constexpr GameEntry combat_task_worker{0x044EA980, 0x7DD5B4A7C99D7FC9ull};
constexpr GameEntry raise_incident_tier{0x03E83F50, 0x65FA415DBE3385D8ull};
constexpr GameEntry raise_incident_tier_worker{0x03EB60C0, 0xB490EB6B1CEA90DAull};
constexpr GameEntry raise_incident_tier_impl{0x00E4F3F0, 0x963A6E7C1A89EC50ull};
constexpr GameEntry incident_info{0x03E881F0, 0xAFEEA4A1C83AC25Aull};
constexpr GameEntry incident_info_worker{0x03EAF480, 0xA7285B7FB2FC1C99ull};
constexpr GameEntry incident_info_copy{0x020A1600, 0xBDBFF347EAA1FA26ull};
constexpr GameEntry incident_from_id{0x01397390, 0x564CB20C3A3072E6ull};
constexpr GameEntry set_dispatch_score{0x0595D3A0, 0x166341FA985BDD55ull};
constexpr GameEntry dispatch_stage_changed{0x0595D460, 0x4FD7F807D651DBE8ull};
constexpr GameEntry refresh_dispatch_tuning{0x0595D420, 0x363D1F5FDD1395C3ull};
constexpr GameEntry wanted_threshold{0x03E88540, 0xBF2F8317AF30FCB8ull};
constexpr GameEntry global_wanted_limit{0x03E86760, 0x1789AFBCE9A8AEC9ull};
constexpr GameEntry global_score_limit{0x009AF480, 0x339BC348AD7FC8A8ull};
constexpr GameEntry score_to_level{0x009B1490, 0x4B167A9BFD0CA382ull};
constexpr GameEntry leave_vehicle_task{0x044C7440, 0xF21365DF420CD91Cull};
constexpr GameEntry leave_vehicle_worker{0x044E2330, 0xC234AD884EC79763ull};
constexpr GameEntry entity_speed{0x03C0A900, 0x2665439DACF13FB0ull};
constexpr GameEntry entity_speed_worker{0x02084A20, 0x04C342EC48E50894ull};
constexpr GameEntry entity_ground_height{0x03C09FB0, 0x185C1BF7BC4DB36Cull};
constexpr GameEntry entity_ground_height_worker{0x02084E30, 0x72CD6C867D3583D6ull};
constexpr GameEntry entity_upright{0x03C0E680, 0x410908D72067C099ull};
constexpr GameEntry entity_upright_worker{0x03C2BEC0, 0x4EEC0BDB78F5F8E5ull};
constexpr GameEntry entity_in_air{0x03C0DED0, 0x2117CAC2D48185B5ull};
constexpr GameEntry entity_in_air_worker{0x02084190, 0xBA6CB2A68F80456Aull};
constexpr GameEntry rappel_task{0x044C7E90, 0x328D821AD831406Aull};
constexpr GameEntry rappel_task_worker{0x044DFA60, 0xC7D03D456E2E703Dull};
constexpr GameEntry rappel_task_constructor{0x0575FB10, 0xF4AAC10D0AB5D56Aull};
constexpr GameEntry script_task_status_worker{0x044F5070, 0x21DDEF1A33BEFF0Aull};
constexpr auto rappel_task_id = 161u;
constexpr GameEntry crew_armed{0x04A89230, 0x115BE96374D5561Dull};
constexpr GameEntry crew_armed_worker{0x04AA7FF0, 0x9E4138C37E903F79ull};
constexpr GameEntry crew_relationship_group{0x04BCD6A0, 0xFBEB021DAC38E91Bull};
constexpr GameEntry crew_relationship_group_worker{0x021454B0, 0x48E6C596A49A4E53ull};
constexpr auto regular_police_group = 0xA49E591Cu; // Cash Injections 使用 joaat("cOp")。
constexpr auto aggressive_response = 0xC91D8B07u;
constexpr std::uint32_t sample_ms = 400, response_timeout_ms = 45000, report_retry_ms = 10000;
constexpr std::uint32_t dispatch_write_timeout_ms = 120000;
constexpr std::uint32_t scene_clear_ms = 5000;
constexpr std::uint32_t report_publish_frames = 3, publication_timeout_ms = 2000;
constexpr std::uint32_t observation_grace_ms = 1600;
constexpr std::uint32_t combat_retry_ms = 3000;
constexpr std::uint32_t reinforcement_wait_ms = 16000;
constexpr std::uint32_t dispatch_recheck_ms = 2000;
constexpr std::uint32_t casualty_grace_ms = 5000;
constexpr unsigned minimum_assigned = 3;
constexpr int max_reinforcement_tier = 2;
constexpr int casualty_response_tier = 3;
constexpr float scan_radius = 65.0f, arrival_radius = 30.0f;
constexpr float safe_exit_speed = 1.0f;
constexpr unsigned max_patrols = 24;
constexpr unsigned max_scene_threats = 24;
constexpr unsigned max_scene_pool = 65536, scene_scan_step = 2048;
constexpr unsigned scene_scan_blocks = (max_scene_pool + scene_scan_step - 1) / scene_scan_step;

struct Suspect {
    GameRef ref{};
    std::uintptr_t entity{};
    std::uint32_t handle{};
    Position position{};
};

struct Patrol {
    std::uint32_t driver{}, vehicle{};
    Position position{};
    float distance{};
    bool directed_at_suspect{}, fighting_suspect{};
    GameRef ref{}, road_car{};
    std::uintptr_t entity{};
    bool seated{}, at_wheel{}, on_scene{}, stationary{};
};

struct Units {
    Patrol patrols[max_patrols]{};
    unsigned count{};
};

enum class RequestStage { idle, after_report, await_existing, after_dispatch, observing };
enum class Request : int { monitor = 0, start = 1, top_up = 2, withdraw = 3, dismiss = 4 };

constexpr bool may_start(Request request, RequestStage stage) {
    return request == Request::start && stage == RequestStage::idle;
}

enum class SceneEvidence { partial, unknown, active, clear };
enum class SceneActor { idle, other_target, against_player, against_officer, unknown };

constexpr bool scene_attack(SceneActor actor) {
    return actor == SceneActor::against_player || actor == SceneActor::against_officer;
}

struct SceneReadback {
    unsigned alive{}, against_player{}, against_officer{}, idle_in_range{}, away{}, unknown{};
    unsigned fleeing{UINT8_MAX};

    void observe(SceneActor actor, bool in_range) {
        ++alive;
        if (actor == SceneActor::against_player) ++against_player;
        if (actor == SceneActor::against_officer) ++against_officer;
        if (actor == SceneActor::idle && in_range) ++idle_in_range;
        if (!in_range) ++away;
        if (actor == SceneActor::unknown) ++unknown;
    }

    std::uint64_t pack(SceneEvidence result) const {
        return std::uint64_t(alive) | std::uint64_t(against_player) << 8 | std::uint64_t(against_officer) << 16 |
            std::uint64_t(idle_in_range) << 24 | std::uint64_t(away) << 32 | std::uint64_t(unknown) << 40 |
            std::uint64_t(result) << 48 | std::uint64_t(fleeing) << 56;
    }
};

struct HostilityReadback {
    unsigned against_player{}, against_vehicle{};
    bool blocked{}, roster_verified{}, late_monitoring{};

    constexpr bool active() const { return against_player || against_vehicle; }

    constexpr std::uint64_t pack() const {
        return std::uint64_t(against_player) | std::uint64_t(against_vehicle) << 8 |
            std::uint64_t(blocked) << 16 | std::uint64_t(roster_verified) << 24 | std::uint64_t(late_monitoring) << 32;
    }
};

struct CaseLifetime {
    std::uint32_t clear_since{};
    bool responders_seen{}, quiet{};

    constexpr Diagnostic observe(std::uint32_t now, std::uint32_t started, SceneEvidence evidence,
                                 bool assigned = false, bool approaching = false) {
        responders_seen = responders_seen || assigned;
        if (approaching || evidence == SceneEvidence::active || evidence == SceneEvidence::unknown) quiet = false;
        if (evidence != SceneEvidence::clear || approaching) return idle;
        if (!quiet) {
            quiet = true;
            clear_since = now;
        }
        if (!responders_seen && now - started < response_timeout_ms) return idle;
        return now - clear_since >= scene_clear_ms ? scene_resolved : idle;
    }
};

struct SceneSweep {
    std::uintptr_t entries{}, marks{};
    std::uint32_t cursor{}, count{}, stride{}, occupied_mask{};
    bool incomplete{}, active{};
};

struct OriginalRide {
    GameRef ref{}, driver_ref{}, passenger_ref{};
    std::uint32_t vehicle{}, driver{}, passenger{};
};

struct Response {
    ResourcePlayer caller{};
    Suspect suspect{};
    Position scene_position{};
    std::uint32_t jurisdiction{}, started{}, started_frame{}, sampled{}, arrived_officer{};
    ULONGLONG script_context_deadline{};
    std::int32_t incident{-1};
    std::int32_t wanted_score_before{};
    RequestStage stage{RequestStage::idle};
    rapid::Tier rapid_tier{};
    Diagnostic observed_as{existing_observed};
    bool wrote_report{}, suspect_ended{}, writes_revoked{}, responders_hostile{};
    Result phase{accepted};
    CaseLifetime lifetime{};
    SceneSweep sweep{};
    Suspect threats[max_scene_threats]{};
    unsigned threat_count{};
    OriginalRide rides[max_patrols]{};
    unsigned ride_count{};
    Patrol previous[max_patrols]{};
    unsigned previous_count{};
    police_crews_v261::Tracker crews{};
};

struct OfficerIdentity {
    std::uintptr_t entity{};
    GameRef ref{};
    std::uint32_t handle{};

    constexpr bool same(OfficerIdentity other) const {
        return entity == other.entity && handle == other.handle && ref.a == other.ref.a && ref.b == other.ref.b;
    }
};

namespace direct_v12 {
bool retained_member(OfficerIdentity candidate);
bool retained_vehicle(std::uintptr_t entity, std::uint32_t handle, GameRef ref);
bool active_scene_defense(std::uintptr_t base, const Response& job, const Position& caller_at);
}

struct HudCase {
    std::int32_t id{-1};
    std::uint32_t jurisdiction{};
    PlayerToken caller{};
    OfficerIdentity suspect{};

    constexpr bool same(const HudCase& other) const {
        return id >= 0 && id == other.id && jurisdiction == other.jurisdiction &&
            caller.player == other.caller.player && caller.handle == other.caller.handle && suspect.same(other.suspect);
    }
};

namespace observed = police_observation;

struct ObservedOfficer {
    OfficerIdentity identity{};
    observed::OfficerFrame frame{};
    observed::Lifetime lifetime{};
    observed::Shots shots{};
    std::uintptr_t vehicle{};
};

struct NativeObservation {
    observed::Summary summary{};
    HudCase scene{};
    ObservedOfficer officers[observed::max_officers]{};
    Suspect known_attackers[max_scene_threats]{};
    unsigned outside_starts[scene_scan_blocks]{};
    unsigned known_attacker_count{};
    unsigned shot_cursor{};
    bool detailed_sample{}, attack_cache_full{}, attack_target_unknown{}, attack_sweep_uncertain{};

    void open(const HudCase& active) {
        auto serial = summary.case_serial + 1;
        if (!serial) ++serial;
        summary = {};
        scene = active;
        summary.case_serial = serial;
        summary.case_id = active.id;
        summary.status = observed::Case::active;
        shot_cursor = known_attacker_count = 0;
        for (auto& start : outside_starts) start = 0;
        attack_sweep_uncertain = false;
        detailed_sample = false;
    }

    void observe_verified_tier(const HudCase& active, int tier) {
        if (summary.status != observed::Case::closed && scene.same(active))
            observed::record_native_tier(summary, tier);
    }

    void end_sample(observed::Case state) {
        if (summary.status == observed::Case::none || summary.status == observed::Case::closed ||
            summary.status == state) return;
        summary.status = state;
        ++summary.sequence;
        summary.active_firing = summary.under_attack = summary.fire_unknown = 0;
        summary.on_scene = summary.presence_unknown = 0;
        if (state == observed::Case::suspended) {
            for (unsigned i = 0; i < summary.tracked; ++i) {
                const auto& officer = officers[i];
                if (!officer.lifetime.confirmed && officer.frame.presence != observed::Presence::gone)
                    ++summary.presence_unknown;
            }
            summary.fire_unknown = summary.presence_unknown;
        }
        summary.roster_verified = summary.attack_scan_complete = summary.write_window_active = 0;
        summary.sample_interval_ms = 0;
        if (state == observed::Case::suspended) summary.native_tier = -1;
        detailed_sample = false;
    }

    ObservedOfficer* enroll(const OfficerIdentity& identity) {
        for (unsigned i = 0; i < summary.tracked; ++i) {
            if (officers[i].identity.same(identity)) return &officers[i];
        }
        if (summary.tracked == observed::max_officers) return nullptr;
        auto& officer = officers[summary.tracked++];
        officer = {};
        officer.identity = identity;
        return &officer;
    }
};

enum class OfficerKind : std::uint8_t { unknown, regular, armored, air };
enum class HudPhase : std::uint8_t { waiting, traveling, on_scene, engaging, reinforcement, interrupted, unconfirmed, rappelling };

struct HudOfficer {
    OfficerIdentity identity{};
    std::uint32_t last_alive_scene{}, last_alive_death_clock{}, previous_death_time{};
    unsigned alive_scene_sample{}, last_live_sample{};
    OfficerKind kind{};
    bool last_alive_on_scene{}, dead{}, on_scene{}, fighting{};
};

struct HudObservation {
    static constexpr unsigned capacity = UINT8_MAX;
    HudOfficer officers[capacity]{};
    HudCase scene{};
    std::uint32_t now{}, death_now{};
    unsigned assigned{}, confirmed_dead{}, sample{};
    int actual_tier{};
    HudPhase phase{};
    bool live{}, contiguous{};

    void clear() {
        scene = {};
        assigned = confirmed_dead = sample = 0;
        actual_tier = 0;
        phase = HudPhase::waiting;
        live = contiguous = false;
    }

    void begin(const HudCase& active) {
        if (scene.same(active)) return;
        clear();
        scene = active;
    }

    void interrupt(bool scene_engaging = false) {
        live = contiguous = false;
        phase = scene_engaging ? HudPhase::engaging : HudPhase::interrupted;
    }

    bool begin_sample(const HudCase& active, std::uint32_t time, std::uint32_t death_time_now) {
        if (!scene.same(active)) return false;
        ++sample;
        now = time;
        death_now = death_time_now;
        contiguous = live;
        live = false;
        return true;
    }

    HudOfficer* find(OfficerIdentity who) {
        for (unsigned i = 0; i < assigned; ++i) {
            if (officers[i].identity.same(who)) return &officers[i];
        }
        return nullptr;
    }

    HudOfficer* enroll(OfficerIdentity who) {
        if (!sample || !who.entity || !who.handle || who.ref.empty()) return nullptr;
        auto* officer = find(who);
        if (!officer) {
            if (assigned >= capacity) return nullptr;
            officer = &officers[assigned++];
            *officer = {who};
        }
        return officer;
    }

    void observe_alive(OfficerIdentity who, OfficerKind kind, bool on_scene, bool fighting, std::uint32_t prior_death) {
        auto* officer = enroll(who);
        if (!officer) return;
        if (officer->dead) return;
        if (officer->kind == OfficerKind::unknown) officer->kind = kind;
        officer->last_live_sample = sample;
        officer->fighting = fighting;
        officer->on_scene = on_scene;
        // 阵亡资格以最近一次可信活体位置为准。
        officer->last_alive_on_scene = on_scene;
        if (on_scene) {
            officer->last_alive_scene = now;
            officer->last_alive_death_clock = death_now;
            officer->alive_scene_sample = sample;
            officer->previous_death_time = prior_death;
        }
    }

    bool observe_death(OfficerIdentity who, bool native_dead, std::uint32_t death, bool listed, bool corpse_on_scene) {
        auto* officer = find(who);
        if (!officer || officer->dead || !officer->last_alive_on_scene || !native_dead || !corpse_on_scene ||
            !death || death == officer->previous_death_time ||
            death_now - death > death_now - officer->last_alive_death_clock) return false;
        // 已从名单移除时，只接受连续两次回读之间发生的当场阵亡。
        if (!listed && (!contiguous || officer->alive_scene_sample + 1 != sample ||
            now - officer->last_alive_scene > observation_grace_ms)) return false;
        officer->dead = true;
        ++confirmed_dead;
        return true;
    }

    bool has_living_join_since(unsigned prior_assigned) const {
        for (unsigned i = prior_assigned; i < assigned; ++i) {
            if (officers[i].last_live_sample) return true;
        }
        return false;
    }

    void finish_sample(int tier, bool reinforcement, bool unavailable, bool traveling = false, bool scene_engaging = false,
                       bool rappelling = false) {
        if (tier >= 0 && tier <= 5) actual_tier = tier;
        live = true;
        phase = scene_engaging ? HudPhase::engaging : (traveling ? HudPhase::traveling : HudPhase::waiting);
        for (unsigned i = 0; i < assigned; ++i) {
            const auto& officer = officers[i];
            if (officer.dead || officer.last_live_sample != sample) continue;
            if (officer.fighting) phase = HudPhase::engaging;
            else if (officer.on_scene && phase != HudPhase::engaging) phase = HudPhase::on_scene;
        }
        if (rappelling) phase = HudPhase::rappelling;
        if (reinforcement) phase = HudPhase::reinforcement;
        if (unavailable) phase = HudPhase::unconfirmed;
    }

    std::uint64_t pack() const {
        if (scene.id < 0) return 0;
        unsigned on_scene = 0, fighting = 0, kinds[4]{};
        for (unsigned i = 0; i < assigned; ++i) {
            const auto& officer = officers[i];
            ++kinds[static_cast<unsigned>(officer.kind)];
            if (!live || officer.dead || officer.last_live_sample != sample) continue;
            on_scene += officer.on_scene;
            fighting += officer.fighting;
        }
        const auto flags = 0x80u | (live ? 0x08u : 0u) | static_cast<unsigned>(actual_tier) |
            (static_cast<unsigned>(phase) << 4);
        return std::uint64_t(assigned) | std::uint64_t(on_scene) << 8 | std::uint64_t(fighting) << 16 |
            std::uint64_t(confirmed_dead) << 24 | std::uint64_t(kinds[1]) << 32 | std::uint64_t(kinds[2]) << 40 |
            std::uint64_t(kinds[3]) << 48 | std::uint64_t(flags) << 56;
    }
};

constexpr int next_casualty_tier(int actual, unsigned deaths, int attempted, bool supported_path) {
    return supported_path && deaths && actual == max_reinforcement_tier && attempted < casualty_response_tier
        ? casualty_response_tier : 0;
}

struct OfficerOrders {
    std::uint32_t handle{}, last_combat{};
    std::uint8_t combat_attempts{};
    bool exit_ordered{}, rappel_ordered{};
};

struct IncidentReceipt {
    std::int32_t id{-1};
    std::uint32_t jurisdiction{}, published{};
    GameRef suspect{};
    PlayerToken caller{};
    OfficerOrders officer_orders[max_patrols]{};
    unsigned order_count{};
    bool tier_attempted{};
    int actual_tier_attempted{};
    unsigned assigned_at_casualty_request{};
    std::uint32_t casualty_requested{};
    std::int32_t casualty_score_requested{};
    std::uint32_t last_dispatch_check{}, last_officer_loss{};
    bool officer_loss{}, reinforced{}, dispatch_readback_pending{}, casualty_readback_confirmed{};
    bool hostile_write_revoked{};

    void remember_confirmed_loss(unsigned previous, unsigned current, std::uint32_t now) {
        if (current <= previous) return;
        officer_loss = true;
        last_officer_loss = now;
    }
};

enum class BatchPhase : std::uint8_t { none, awaiting_readback, accepted, assigned, at_limit, refused, unconfirmed };
enum class BatchSource : std::uint8_t { none, initial, manual, casualty };

enum class ManualReason : int {
    none = 0, busy = 1, no_case = 2, writes_stopped = 3, foreign_case = 4, lease_expired = 5,
    original_unavailable = 6, case_changed = 7, index_unverified = 8, roster_unverified = 9,
    no_current_threat = 10, native_unavailable = 11, caller_unavailable = 12, wanted_unverified = 13,
    slot_unverified = 14, at_limit = 15, awaiting_readback = 16, previous_write_unconfirmed = 17,
    threshold_unverified = 18, confirmed_score = 19, native_returned = 20, native_rejected = 21,
    native_call_fault = 22,
};

struct BatchReceipt {
    std::uint16_t serial{};
    BatchPhase phase{};
    BatchSource source{};
    std::uint32_t started{}, changed{};
    unsigned baseline{}, total{}, regular{}, armored{}, air{};
    int requested_score{}, requested_tier{};

    bool running() const { return phase == BatchPhase::awaiting_readback || phase == BatchPhase::accepted; }

    void begin(BatchSource origin, BatchPhase outcome, std::uint32_t now, unsigned assigned_before = 0,
               int score = 0, int tier = 0) {
        const auto next = static_cast<std::uint16_t>(serial + 1);
        *this = {};
        serial = next ? next : 1;
        source = origin;
        phase = outcome;
        started = changed = now;
        baseline = assigned_before;
        requested_score = score;
        requested_tier = tier;
    }

    void observe(const HudObservation& hud, std::uint32_t now, bool verified) {
        if (!running()) return;
        if (phase == BatchPhase::accepted && verified) {
            unsigned living = 0, kinds[4]{};
            for (unsigned i = baseline; i < hud.assigned; ++i) {
                const auto& officer = hud.officers[i];
                if (!officer.last_live_sample) continue;
                ++living;
                ++kinds[static_cast<unsigned>(officer.kind)];
            }
            if (living != total) changed = now;
            total = living;
            regular = kinds[1];
            armored = kinds[2];
            air = kinds[3];
            if (total && now - changed >= observation_grace_ms) phase = BatchPhase::assigned;
        }
        if (running() && now - started >= reinforcement_wait_ms)
            phase = total ? BatchPhase::assigned : BatchPhase::unconfirmed;
    }

    std::uint64_t pack() const {
        const auto counts = phase == BatchPhase::assigned ? std::uint64_t(total) << 8 | std::uint64_t(regular) << 16 |
            std::uint64_t(armored) << 24 | std::uint64_t(air) << 32 : 0;
        return std::uint64_t(phase) | counts | std::uint64_t(source) << 40 | std::uint64_t(serial) << 48;
    }
};

struct ManualNativeDispatch {
    BatchReceipt outcome{};
    std::uint32_t frame{}, calls{};
    std::int32_t returned_id{-1};
    bool frame_valid{}, attempted{};

    void begin(std::uint32_t now) {
        outcome.begin(BatchSource::manual, BatchPhase::refused, now);
        attempted = false;
    }

    bool begin_frame(std::uint32_t game_frame, std::uint32_t now) {
        if (frame_valid && frame == game_frame) return false;
        frame = game_frame;
        frame_valid = true;
        begin(now);
        return true;
    }

    bool claim() {
        if (attempted || !outcome.serial) return false;
        attempted = true;
        ++calls;
        returned_id = -1;
        outcome.phase = BatchPhase::unconfirmed;
        return true;
    }

    void returned(std::int32_t id) {
        returned_id = id;
        if (id >= 0) outcome.phase = BatchPhase::accepted;
    }

    std::uint64_t pack_call() const {
        return (std::uint64_t(calls) << 32) | static_cast<std::uint32_t>(returned_id);
    }
};

struct DismissalGroup {
    police_dismiss_v11::NativeDeparture task{};
    OfficerIdentity first{}, second{};
    bool road{};
};

struct DismissalRights { bool read_owned, issue_orders; };

constexpr DismissalRights dismissal_rights(bool exact_roster, bool same_owner, bool original_index,
                                            bool valid_write_lease, bool writes_allowed) {
    const auto owned = exact_roster && same_owner;
    return {owned, owned && original_index && valid_write_lease && writes_allowed};
}

struct Dismissal {
    enum Phase : std::uint8_t { none, running, departed, partial, refused };
    DismissalGroup groups[max_patrols]{};
    unsigned count{}, road_target{}, foot_target{}, air_target{}, road_done{}, foot_done{}, unconfirmed{}, unavailable{};
    ResourcePlayer caller{};
    Suspect suspect{};
    std::uint32_t jurisdiction{};
    std::int32_t incident{-1};
    Phase phase{};
    bool dispatch_stopped{}, detached{};

    std::uint64_t pack(unsigned adapter_cleanup = 0, bool current_case = true) const {
        const auto pending = std::uint64_t(std::min(unconfirmed + adapter_cleanup, 255u)) << 56;
        if (!current_case) return adapter_cleanup || phase == running ? std::uint64_t(running) | pending : 0;
        if (adapter_cleanup && phase != running) return std::uint64_t(running) | pending;
        return std::uint64_t(phase) | std::uint64_t(road_done) << 8 | std::uint64_t(foot_done) << 16 |
            std::uint64_t(road_target) << 32 | std::uint64_t(foot_target) << 40 | std::uint64_t(air_target) << 48 |
            pending;
    }
};

std::atomic<std::uintptr_t> verified_base{};
std::atomic<std::uint32_t> verified_tls_displacement{};
std::atomic<bool> verified_combat_task{};
std::atomic<bool> verified_incident_tier{};
std::atomic<bool> verified_actual_tier{};
std::atomic<bool> verified_vehicle_exit{};
std::atomic<bool> verified_rappel{};
std::atomic<bool> verified_fleeing{};
std::atomic<bool> verified_crew_observation{};
std::atomic<bool> verified_hud_roster{}, verified_death_readback{}, verified_police_group{};
std::atomic<bool> verified_ped_shooting{}, verified_combat_observation{};
std::atomic<bool> last_can_top_up{};
std::atomic<int> last_diagnostic{};
std::atomic<ManualReason> last_manual_reason{};
std::atomic<std::uint32_t> last_unit_counts{};
std::atomic<std::uint32_t> last_crew_counts{police_crews_v261::unavailable};
std::atomic<std::uint64_t> last_police_hud{};
std::atomic<std::uint64_t> last_scene_evidence{};
std::atomic<std::uint64_t> last_hostility{};
constexpr auto late_monitoring_flag = std::uint64_t{1} << 32;
std::atomic<std::uint64_t> last_batch{};
std::atomic<std::uint64_t> last_manual_native_batch{};
std::atomic<std::uint64_t> last_manual_native_call{UINT32_MAX};
std::atomic<std::uint64_t> last_rapid_batch{};
std::atomic<std::uint64_t> last_dismissal{};
Response response{};
Response late_case{};
ULONGLONG late_until{};
HudObservation police_hud{};
NativeObservation native_observation{};
IncidentReceipt last_submission{};
BatchReceipt batch{};
ManualNativeDispatch manual_native_dispatch{};
rapid::Response rapid_response{};
Dismissal dismissal{};
std::uintptr_t response_base{};
std::uint32_t last_request_frame{};
bool has_request_frame{};
bool report_unconfirmed{};
std::uint32_t last_report_time{};

Result diagnose(Diagnostic why, Result result) {
    if (last_diagnostic.load(std::memory_order_relaxed) != why)
        last_diagnostic.store(why, std::memory_order_relaxed);
    return result;
}

constexpr float distance_squared(Position a, Position b) {
    const float x = a.x - b.x, y = a.y - b.y, z = a.z - b.z;
    return x*x + y*y + z*z;
}

bool dispatch_threat_in_scene(SceneActor actor, Position caller, Position scene, Position threat) {
    return scene_attack(actor) && distance_squared(caller, threat) <= scan_radius * scan_radius &&
        distance_squared(scene, threat) <= scan_radius * scan_radius;
}

constexpr bool current_dispatch_fight(bool original_fight, bool original_nearby, bool scene_threat) {
    return (original_fight && original_nearby) || scene_threat;
}

constexpr Result observe_patrol(Result phase, const Patrol& past, const Patrol& now, std::uint32_t elapsed) {
    // 需要同一驾车单位的连续接近记录，过大的位移不能说明驾车赶赴。
    const auto moved = distance_squared(past.position, now.position);
    const auto max_move = 0.055f * elapsed;
    if (!past.driver || past.driver != now.driver || !past.vehicle || past.vehicle != now.vehicle || !now.at_wheel ||
        elapsed > observation_grace_ms || moved < 4.0f || moved > max_move * max_move || past.distance - now.distance < 1.5f)
        return phase;
    return driving;
}

constexpr bool confirm_on_scene(const Patrol& past, const Patrol& now, std::uint32_t elapsed) {
    if (!now.driver) return false;
    if (!now.seated && now.directed_at_suspect) return true;
    if (now.distance > arrival_radius) return false;
    return past.driver == now.driver && past.distance <= arrival_radius && elapsed <= observation_grace_ms &&
        (!now.seated || (now.vehicle && past.vehicle == now.vehicle && distance_squared(past.position, now.position) <= 9.0f));
}

constexpr Result end_response(Result phase) {
    return phase == arrived ? ready : (phase == driving ? uncertain : no_unit);
}

constexpr bool report_recent(bool unconfirmed, std::uint32_t now, std::uint32_t then) {
    return unconfirmed && now - then < report_retry_ms;
}

constexpr bool officer_at_scene(std::uint32_t expected, std::uint32_t actual, Position location, Position scene) {
    return expected && actual == expected && distance_squared(location, scene) <= arrival_radius * arrival_radius;
}

// Gun Nut 的 VM bytecode 0x81F1–0x8296 定义字段宽度与偏移。
// 报告对象内的坐标位于 +0x18，原生读取用 vmovaps。
struct alignas(16) CrimeReport {
    std::uint64_t prefix{};
    unsigned char bytes[0xA0]{};
    std::uint64_t suffix{};
};
static_assert(alignof(CrimeReport) == 16 && offsetof(CrimeReport, bytes) == 8 &&
    (offsetof(CrimeReport, bytes) + 0x18) % 16 == 0);

CrimeReport make_report(const Suspect& suspect, GameRef victim) {
    CrimeReport report{};
    constexpr std::uint32_t crime = 0x201B821E;
    constexpr std::int32_t response_level = 2;
    const auto coordinates = waypoint_detail::Vector{suspect.position, 0};
    static_assert(sizeof(coordinates) == 16 && sizeof(GameRef) == 16);
    std::memcpy(report.bytes + 0x18, &coordinates, sizeof(coordinates));
    std::memcpy(report.bytes + 0x28, &crime, sizeof(crime));
    std::memcpy(report.bytes + 0x2C, &suspect.ref, sizeof(suspect.ref));
    std::memcpy(report.bytes + 0x3C, &victim, sizeof(victim));
    std::memcpy(report.bytes + 0x8C, &response_level, sizeof(response_level));
    report.bytes[0x92] = report.bytes[0x97] = report.bytes[0x9A] = report.bytes[0x9D] = 1;
    return report;
}

bool read_position(std::uintptr_t entity, Position& out) {
    struct TransformPosition { float local[3]; std::int16_t sector[2]; };
    static_assert(sizeof(TransformPosition) == 16 && offsetof(TransformPosition, sector) == 12);
    TransformPosition value{};
    if (!entity || entity > UINTPTR_MAX - 0x80 || !read_game_value(entity + 0x70, value)) return false;
    out = {value.local[0] + 32.0f * value.sector[0], value.local[1] + 32.0f * value.sector[1], value.local[2]};
    return valid_position(out);
}

bool read_target(std::uintptr_t base, GameRef ped, std::uint32_t handle, std::uintptr_t& entity) {
    // 此构建的 GET_CURRENT_TARGET_FOR_PED 直接读取返回组件的 +0x1A4，组件可为空。
    const auto component = checked_function<std::uintptr_t (*)(std::uint32_t)>(base, target_component.rva)(handle);
    if (!component) return false;
    const auto target = guarded_ammo_vm<GameRef>(base, current_target, ped.a, ped.b);
    entity = target.empty() ? 0 : resolve_entity_ref(base, target);
    return target.empty() || entity;
}

std::uintptr_t checked_target(std::uintptr_t base, GameRef ped, std::uint32_t handle) {
    std::uintptr_t entity{};
    return read_target(base, ped, handle, entity) ? entity : 0;
}

std::uintptr_t occupied_vehicle(std::uintptr_t base, GameRef ped) {
    if (!guarded_ammo_vm<std::uint8_t>(base, in_vehicle, ped.a, ped.b, 0u, 0u, 0u)) return 0;
    const auto ref = guarded_ammo_vm<GameRef>(base, current_vehicle, ped.a, ped.b, 0u);
    const auto vehicle = resolve_entity_ref(base, ref);
    std::uint32_t handle{};
    return vehicle && read_game_value(vehicle + 0x9C, handle) &&
        valid_entity(base, handle, vehicle_kind) == vehicle ? vehicle : 0;
}

bool attacking(std::uintptr_t base, const ResourcePlayer& actor, const Suspect& suspect, std::uintptr_t actor_vehicle) {
    if (!suspect.entity || suspect.entity == actor.entity || valid_ped(base, suspect.handle) != suspect.entity ||
        suspect.ref.empty() || resolve_entity_ref(base, suspect.ref) != suspect.entity) return false;
    const auto ref = suspect.ref;
    if (guarded_ammo_vm<std::uint8_t>(base, is_player, ref.a, ref.b) ||
        guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ref.a, ref.b, 0u)) return false;
    const auto directed = guarded_ammo_vm<std::uint8_t>(base, in_combat, ref.a, ref.b, actor.ped.a, actor.ped.b);
    if (!directed && (!actor_vehicle || !guarded_ammo_vm<std::uint8_t>(base, in_combat, ref.a, ref.b, Cell{}, Cell{})))
        return false;
    const auto target = checked_target(base, ref, suspect.handle);
    if (target == actor.entity) return directed != 0;
    // 载具交火可把目标登记为整辆车。仍要求 NPC 处于战斗，且目标是玩家当前乘坐的车。
    return actor_vehicle && target == actor_vehicle && occupied_vehicle(base, ref) != actor_vehicle;
}

bool read_ped_pool(std::uintptr_t base, EntityPoolHeader& header) {
    std::uintptr_t pool{};
    return read_game_value(base + entity_pools + 3 * sizeof(std::uintptr_t), pool) && pool &&
        read_game_value(pool, header) && header.entries && header.marks && header.occupied_mask &&
        header.count <= max_scene_pool && header.stride >= 0xA0 && header.stride <= 65536 &&
        header.entries <= UINTPTR_MAX - 0xA0 - std::uintptr_t(header.count) * header.stride &&
        header.marks <= UINTPTR_MAX - std::uintptr_t(header.count) * sizeof(std::uint32_t);
}

bool regular_officer(std::uintptr_t base, GameRef ped) {
    return guarded_ammo_vm<std::uint32_t>(base, crew_relationship_group, ped.a, ped.b) == regular_police_group;
}

Suspect find_suspect(std::uintptr_t base, const ResourcePlayer& actor, Position here,
        std::uintptr_t actor_vehicle, bool& readable) {
    EntityPoolHeader header{};
    readable = read_ped_pool(base, header);
    if (!readable) return {};

    float nearest = scan_radius * scan_radius;
    Suspect selected{};
    constexpr std::uint32_t batch_size = 64;
    std::uint32_t marks[batch_size]{};
    for (std::uint32_t begin = 0; begin < header.count; begin += batch_size) {
        const auto left = header.count - begin;
        const auto count = left < batch_size ? left : batch_size;
        const auto bytes = count * sizeof(marks[0]);
        const auto address = header.marks + std::uintptr_t(begin) * sizeof(marks[0]);
        SIZE_T read = 0;
        if (!ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<const void*>(address), marks, bytes, &read) || read != bytes) {
            readable = false;
            return {};
        }
        for (std::uint32_t offset = 0; offset < count; ++offset) {
            const auto i = begin + offset;
            const auto entity = header.entries + std::uintptr_t(i) * header.stride;
            if (entity == actor.entity || (marks[offset] & header.occupied_mask) != header.occupied_mask) continue;
            std::uint32_t handle{};
            Position at{};
            if (!read_game_value(entity + 0x9C, handle) || ((handle >> 17) & 0x1F) != 3 ||
                (handle & 0x1FFFF) != i || !read_position(entity, at)) continue;
            const auto distance = distance_squared(at, here);
            if (distance >= nearest || valid_ped(base, handle) != entity) continue;
            const Suspect candidate{wardrobe_v22::ref_of(base, entity), entity, handle, at};
            if (!attacking(base, actor, candidate, actor_vehicle)) continue;
            if (verified_police_group.load(std::memory_order_relaxed) && regular_officer(base, candidate.ref)) continue;
            selected = candidate;
            nearest = distance;
        }
    }
    return selected;
}

int wanted(std::uintptr_t base, const ResourcePlayer& actor) {
    return guarded_ammo_vm<int>(base, wanted_level, actor.ped.a, actor.ped.b);
}

std::uint32_t jurisdiction_of(std::uintptr_t base, GameRef ped) {
    // 此入口返回创建响应时读取的同一个管辖区字段。
    return guarded_ammo_vm<std::uint32_t>(base, law_jurisdiction, ped.a, ped.b);
}

struct IncidentLookup {
    std::int32_t broad, filtered;
};

enum class Association { absent, retained, matched, conflict };

constexpr Association classify_incident(IncidentLookup found, std::int32_t expected = -1) {
    if (found.broad < 0 && found.filtered < 0) return Association::absent;
    if (found.broad < 0 || (expected >= 0 && found.broad != expected)) return Association::conflict;
    if (found.filtered == found.broad) return Association::matched;
    return found.filtered < 0 ? Association::retained : Association::conflict;
}

constexpr bool different_incident(IncidentLookup found, std::int32_t expected) {
    return (found.broad >= 0 && found.broad != expected) || (found.filtered >= 0 && found.filtered != expected);
}

IncidentLookup lookup_incident(std::uintptr_t base, GameRef suspect, std::uint32_t jurisdiction) {
    // true 包含仍登记但状态筛选会排除的警情。只有两个读取均匹配才确认可观察。
    const auto broad = guarded_ammo_vm<std::int32_t>(base, incident_for_ped, suspect.a, suspect.b, jurisdiction, 1u);
    const auto filtered = guarded_ammo_vm<std::int32_t>(base, incident_for_ped, suspect.a, suspect.b, jurisdiction, 0u);
    return {broad, filtered};
}

constexpr bool report_publish_pending(std::uint32_t frame, std::uint32_t started_frame) {
    return frame - started_frame < report_publish_frames;
}

enum class PublicationAction { observe, wait, verify_existing, request_dispatch, reject };

constexpr PublicationAction publication_action(RequestStage stage, Association association, bool timed_out) {
    if (association == Association::conflict || timed_out) return PublicationAction::reject;
    if (association == Association::matched) return PublicationAction::observe;
    if (stage != RequestStage::after_report) return PublicationAction::wait;
    return association == Association::retained ? PublicationAction::verify_existing : PublicationAction::request_dispatch;
}

constexpr bool same_submission(const IncidentReceipt& receipt, const Response& job) {
    return receipt.id >= 0 && receipt.id == job.incident && receipt.jurisdiction == job.jurisdiction &&
        receipt.suspect.a == job.suspect.ref.a && receipt.suspect.b == job.suspect.ref.b &&
        receipt.caller.player == job.caller.token.player && receipt.caller.handle == job.caller.token.handle;
}

constexpr bool confirmed_submission(const IncidentReceipt& receipt, const Response& job, std::uint32_t now) {
    return same_submission(receipt, job) && !receipt.hostile_write_revoked &&
        now - receipt.published < dispatch_write_timeout_ms;
}

void revoke_hostile_response(Response& job) {
    job.responders_hostile = job.writes_revoked = true;
    if (same_submission(last_submission, job)) last_submission.hostile_write_revoked = true;
}

constexpr int requested_actual_tier(int attempted, bool officer_loss, unsigned assigned, std::uint32_t waiting_ms) {
    if (attempted >= max_reinforcement_tier) return 0;
    if (officer_loss || (assigned < minimum_assigned && waiting_ms >= reinforcement_wait_ms))
        return max_reinforcement_tier;
    return attempted == 0 ? 1 : 0;
}

constexpr int choose_dispatch_tier(int automatic, bool explicit_top_up, bool top_up_available) {
    if (explicit_top_up) return top_up_available ? max_reinforcement_tier : 0;
    return automatic;
}

constexpr bool recent_officer_loss(const IncidentReceipt& receipt, std::uint32_t now) {
    return receipt.officer_loss && now - receipt.last_officer_loss < casualty_grace_ms;
}

HudCase hud_case(const Response& job) {
    return {job.incident, job.jurisdiction, job.caller.token,
        {job.suspect.entity, job.suspect.ref, job.suspect.handle}};
}

Result begin_observation(std::int32_t id, std::uint32_t now, Diagnostic origin) {
    last_can_top_up.store(false, std::memory_order_relaxed);
    response.incident = id;
    response.stage = RequestStage::observing;
    response.started = response.sampled = now;
    response.scene_position = response.suspect.position;
    response.threats[0] = response.suspect;
    response.threat_count = 1;
    police_hud.begin(hud_case(response));
    native_observation.open(hud_case(response));
    last_manual_reason.store(ManualReason::none, std::memory_order_relaxed);
    last_scene_evidence.store(0, std::memory_order_relaxed);
    last_hostility.store(0, std::memory_order_relaxed);
    const auto requested_here = origin == dispatch_observed || (origin == report_observed && response.wrote_report);
    batch.begin(BatchSource::initial, requested_here || response.rapid_tier == rapid::Tier::legacy
        ? BatchPhase::accepted : BatchPhase::unconfirmed, now);
    rapid_response.open(!requested_here);
    rapid_response.begin(batch.serial, rapid::Source::initial, response.rapid_tier,
        requested_here ? rapid::Phase::tracking : rapid::Phase::unconfirmed, now);
    if (dismissal.phase != Dismissal::running) dismissal = {};
    if (origin == dispatch_observed) {
        last_submission = {id, response.jurisdiction, now, response.suspect.ref, response.caller.token};
    }
    if (same_submission(last_submission, response) && last_submission.hostile_write_revoked) {
        revoke_hostile_response(response);
        last_hostility.store(HostilityReadback{0, 0, true}.pack(), std::memory_order_relaxed);
    }
    if (response.wrote_report) report_unconfirmed = false;
    if (verified_crew_observation.load(std::memory_order_relaxed))
        response.crews.observe({id, response.caller.token.handle, response.suspect.handle});
    last_crew_counts.store(response.crews.pack(), std::memory_order_relaxed);
    return diagnose(origin, accepted);
}

Result clear_response(Result result, bool completed = false) {
    // 游戏自主结束警情。菜单只清除自己持有的观察记录。
    last_can_top_up.store(false, std::memory_order_relaxed);
    if (completed) response.crews.clear_officers();
    else response.crews.reset();
    last_crew_counts.store(response.crews.pack(), std::memory_order_relaxed);
    if (batch.running()) batch.phase = batch.total ? BatchPhase::assigned : BatchPhase::unconfirmed;
    rapid_response.close();
    if (dismissal.phase == Dismissal::running) {
        dismissal.detached = true;
        for (unsigned i = 0; i < dismissal.count; ++i) dismissal.groups[i].task.stop();
    }
    response = {};
    police_hud.clear();
    native_observation.end_sample(observed::Case::closed);
    return result;
}

void stop_late_observation() {
    late_until = 0;
    last_hostility.fetch_and(~late_monitoring_flag, std::memory_order_relaxed);
}

Result handle_script_block(Diagnostic why, ULONGLONG now) {
    last_can_top_up.store(false, std::memory_order_relaxed);
    if (response.stage == RequestStage::idle) return diagnose(why, retry);
    // 这次回调无法验证案件。短暂失去单机上下文时保留已接手的请求和回执。
    if (!response.script_context_deadline) response.script_context_deadline = now + observation_grace_ms;
    if (now < response.script_context_deadline) return diagnose(why, retry);
    stop_late_observation();
    return diagnose(script_context_lost, clear_response(ready));
}

Diagnostic publication_health(std::uintptr_t base, const Response& job) {
    if (!same_playable_player(base, job.caller)) return player_unavailable;
    if (wanted(base, job.caller) != 0 || (job.wrote_report && guarded_ammo_vm<std::int32_t>(base, wanted_score,
            job.caller.ped.a, job.caller.ped.b) != job.wanted_score_before)) return wanted_changed;
    if (valid_ped(base, job.suspect.handle) != job.suspect.entity ||
        resolve_entity_ref(base, job.suspect.ref) != job.suspect.entity) return no_current_attacker;
    return idle;
}

std::int32_t request_road_response(std::uintptr_t base, const Suspect& suspect) {
    // 空 ItemSet 和默认辖区由游戏自行选择道路响应。
    const auto point = waypoint_detail::Vector{suspect.position, 0}.cells();
    const auto ref = suspect.ref;
    return guarded_ammo_vm<std::int32_t>(base, response_for_coords, ref.a, ref.b, point.a, point.b,
        0u, 0u, aggressive_response, 0u, 0u);
}

Result start(std::uintptr_t base, const ResourcePlayer& actor, std::uint32_t now, std::uint32_t frame,
             rapid::Tier rapid_tier) {
    last_unit_counts.store(0, std::memory_order_relaxed);
    last_crew_counts.store(police_crews_v261::unavailable, std::memory_order_relaxed);
    last_can_top_up.store(false, std::memory_order_relaxed);
    const auto level = wanted(base, actor);
    if (level != 0) return diagnose(wanted_not_zero, level > 0 ? player_wanted : uncertain);
    Position here{};
    if (!read_position(actor.entity, here)) return diagnose(invalid_scene, uncertain);
    const auto actor_vehicle = occupied_vehicle(base, actor.ped);
    bool readable = false;
    auto suspect = find_suspect(base, actor, here, actor_vehicle, readable);
    if (!readable) return diagnose(ped_pool_unreadable, uncertain);
    if (!suspect.entity) return diagnose(no_current_attacker, no_attacker);
    if (!same_resource_player(base, actor)) return diagnose(player_unavailable, retry);
    if (!attacking(base, actor, suspect, occupied_vehicle(base, actor.ped))) return diagnose(no_current_attacker, no_attacker);
    const auto before = wanted(base, actor);
    if (before != 0) return diagnose(wanted_not_zero, before > 0 ? player_wanted : uncertain);
    if (!read_position(suspect.entity, suspect.position)) return diagnose(invalid_scene, uncertain);
    const auto jurisdiction = jurisdiction_of(base, suspect.ref);
    const auto existing = lookup_incident(base, suspect.ref, jurisdiction);
    const auto association = classify_incident(existing);
    if (association == Association::conflict) return diagnose(incident_unverified, uncertain);
    if (association == Association::absent && report_recent(report_unconfirmed, now, last_report_time))
        return diagnose(report_cooldown, uncertain);

    stop_late_observation();
    response = {};
    response.caller = actor;
    response.rapid_tier = rapid_tier;
    response.suspect = suspect;
    response.jurisdiction = jurisdiction;
    response.started = now;
    if (association == Association::matched) return begin_observation(existing.broad, now, existing_observed);
    if (association == Association::retained) {
        response.stage = RequestStage::await_existing;
        response.incident = existing.broad;
        return diagnose(existing_pending, verifying);
    }

    const auto score = guarded_ammo_vm<std::int32_t>(base, wanted_score, actor.ped.a, actor.ped.b);
    if (score < 0) return diagnose(wanted_not_zero, clear_response(uncertain));
    const auto report = make_report(suspect, actor.ped);
    response.wrote_report = true;
    response.wanted_score_before = score;
    response.stage = RequestStage::after_report;
    response.started_frame = frame;
    report_unconfirmed = true;
    last_report_time = now;
    diagnose(report_publishing, verifying);
    guarded_ammo_vm(base, report_crime, reinterpret_cast<Cell>(report.bytes));
    const auto health = publication_health(base, response);
    if (health != idle) return diagnose(health, clear_response(uncertain));
    return verifying;
}

Result advance_publication(std::uintptr_t base, std::uint32_t now, std::uint32_t frame) {
    auto& job = response;
    const auto health = publication_health(base, job);
    if (health != idle) return diagnose(health, clear_response(uncertain));
    const auto ref = job.suspect.ref;

    const auto age = now - job.started;
    const auto jurisdiction = jurisdiction_of(base, ref);
    if (jurisdiction != job.jurisdiction && (job.stage != RequestStage::after_report || job.jurisdiction))
        return diagnose(jurisdiction_changed, clear_response(uncertain));
    job.jurisdiction = jurisdiction;
    if (job.stage == RequestStage::after_report && report_publish_pending(frame, job.started_frame)) {
        if (age >= publication_timeout_ms) return diagnose(incident_unverified, clear_response(uncertain));
        return diagnose(report_publishing, verifying);
    }

    const auto found = lookup_incident(base, ref, jurisdiction);
    const auto association = classify_incident(found, job.incident);
    switch (publication_action(job.stage, association, age >= publication_timeout_ms)) {
    case PublicationAction::observe:
        return begin_observation(found.broad, now, job.stage == RequestStage::after_report ? report_observed : job.observed_as);
    case PublicationAction::wait:
        return diagnose(job.stage == RequestStage::after_dispatch ? dispatch_publishing : existing_pending, verifying);
    case PublicationAction::verify_existing:
        // 报告后已有同一辖区记录。只等该记录变为可读，不占用它的派遣。
        job.stage = RequestStage::await_existing;
        job.incident = found.broad;
        job.observed_as = report_observed;
        job.started = now;
        return diagnose(existing_pending, verifying);
    case PublicationAction::reject:
        return diagnose(incident_unverified, clear_response(uncertain));
    case PublicationAction::request_dispatch:
        break;
    }
    if (!same_resource_player(base, job.caller)) return diagnose(inactive_gameplay, verifying);
    const auto actor_vehicle = occupied_vehicle(base, job.caller.ped);
    if (!attacking(base, job.caller, job.suspect, actor_vehicle))
        return diagnose(no_current_attacker, clear_response(no_attacker));
    if (!read_position(job.suspect.entity, job.suspect.position))
        return diagnose(invalid_scene, clear_response(uncertain));

    job.stage = RequestStage::after_dispatch;
    job.started = now;
    job.observed_as = dispatch_observed;
    diagnose(dispatch_publishing, verifying);
    job.incident = request_road_response(base, job.suspect);
    const auto after = publication_health(base, job);
    if (after != idle) return diagnose(after, clear_response(uncertain));
    if (job.incident < 0) return diagnose(dispatch_rejected, clear_response(uncertain));
    return verifying;
}

void sample_road_vehicle(std::uintptr_t base, GameRef ped, Patrol& unit) {
    if (!unit.seated) return;
    const auto car = guarded_ammo_vm<GameRef>(base, current_vehicle, ped.a, ped.b, 0u);
    const auto vehicle = resolve_entity_ref(base, car);
    std::uint32_t vehicle_handle{};
    std::uintptr_t model{};
    std::uint64_t model_hash{};
    if (!vehicle || !read_game_value(vehicle + 0x9C, vehicle_handle) ||
        valid_entity(base, vehicle_handle, vehicle_kind) != vehicle ||
        direct_v12::retained_vehicle(vehicle, vehicle_handle, car) ||
        !read_game_value(vehicle + 0x20, model) || !model || !read_game_value(model + 0x60, model_hash) ||
        !model_hash || !guarded_ammo_vm<std::uint8_t>(base, is_car_model, model_hash)) return;
    Position at{};
    if (!read_position(vehicle, at)) return;
    const auto seated = guarded_ammo_vm<GameRef>(base, person_in_seat, car.a, car.b, std::int32_t{-1});
    unit.vehicle = vehicle_handle;
    unit.road_car = car;
    unit.position = at;
    unit.at_wheel = resolve_entity_ref(base, seated) == unit.entity;
}

bool inspect_units(std::uintptr_t base, const Response& job, Units& units) {
    const auto itemset = guarded_ammo_vm<std::int32_t>(base, create_itemset, 1u);
    if (itemset <= 0) return false;
    __try {
        if (!guarded_ammo_vm<std::uint8_t>(base, itemset_valid, itemset)) return false;
        // Gun Nut 通过此入口读取派出的警员。其 worker 只返回引擎响应记录中以该 NPC 为对象的角色。
        const auto suspect = job.suspect.ref;
        guarded_ammo_vm(base, suspect_responders, suspect.a, suspect.b, itemset);
        const auto size = guarded_ammo_vm<std::int32_t>(base, itemset_size, itemset);
        if (size < 0 || size > 256) return false;
        const auto caller_car = occupied_vehicle(base, job.caller.ped);
        const auto suspect_at = job.suspect.position;
        for (int i = 0; i < size && units.count < max_patrols; ++i) {
            const auto item = guarded_ammo_vm<std::int32_t>(base, indexed_item, i, itemset);
            if (!item) continue;
            const auto ped = guarded_ammo_vm<GameRef>(base, entity_from_item, item);
            const auto entity = resolve_entity_ref(base, ped);
            Patrol unit{};
            if (!entity || entity == job.caller.entity || entity == job.suspect.entity ||
                !read_game_value(entity + 0x9C, unit.driver) || valid_ped(base, unit.driver) != entity ||
                direct_v12::retained_member({entity, ped, unit.driver}) ||
                guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ped.a, ped.b, 0u) ||
                !read_position(entity, unit.position)) continue;
            const auto target = checked_target(base, ped, unit.driver);
            if (target == job.caller.entity || (caller_car && target == caller_car)) continue;
            unit.ref = ped;
            unit.entity = entity;
            unit.seated = guarded_ammo_vm<std::uint8_t>(base, in_vehicle, ped.a, ped.b, 0u, 0u, 0u) != 0;
            unit.fighting_suspect = target == job.suspect.entity &&
                guarded_ammo_vm<std::uint8_t>(base, in_combat, ped.a, ped.b, suspect.a, suspect.b);
            unit.directed_at_suspect = !unit.seated && unit.fighting_suspect &&
                distance_squared(unit.position, suspect_at) <= arrival_radius * arrival_radius;
            sample_road_vehicle(base, ped, unit);
            unit.distance = std::sqrt(distance_squared(unit.position, suspect_at));
            units.patrols[units.count++] = unit;
        }
        return true;
    } __finally {
        const auto thread = ammo_thread_id();
        const auto lock = base + vm_lock_rva;
        if (ammo_lock_usable() && thread != UINT32_MAX && ammo_lock_owner(lock) == thread && ammo_lock_depth(lock) != 0)
            guarded_ammo_vm(base, destroy_itemset, itemset);
    }
}

Result finish_observation(const Response& job, Diagnostic why) {
    if (why == scene_resolved && job.incident >= 0) {
        late_case = job;
        late_until = GetTickCount64() + 30000;
        last_hostility.fetch_or(late_monitoring_flag, std::memory_order_relaxed);
    }
    const auto result = job.lifetime.responders_seen ? ready : end_response(job.phase);
    return diagnose(why, clear_response(result, true));
}

Result missing_observation(Response& job, std::uint32_t now, Diagnostic why) {
    native_observation.end_sample(observed::Case::suspended);
    last_hostility.store(HostilityReadback{0, 0, job.responders_hostile, false}.pack(), std::memory_order_relaxed);
    last_scene_evidence.store(SceneReadback{}.pack(SceneEvidence::unknown), std::memory_order_relaxed);
    rapid_response.finish_sample(false, now, rapid_response.receipt.source == rapid::Source::manual
        ? reinforcement_wait_ms : response_timeout_ms);
    last_can_top_up.store(false, std::memory_order_relaxed);
    police_hud.interrupt();
    job.crews.clear_officers();
    last_crew_counts.store(job.crews.pack(), std::memory_order_relaxed);
    last_unit_counts.store(0, std::memory_order_relaxed);
    job.previous_count = 0;
    job.sweep = {};
    job.lifetime.observe(now, job.started, SceneEvidence::unknown);
    batch.observe(police_hud, now, false);
    return diagnose(why, job.phase);
}

OfficerOrders* officer_orders(IncidentReceipt& receipt, std::uint32_t handle) {
    if (receipt.id < 0 || !handle) return nullptr;
    for (unsigned i = 0; i < receipt.order_count; ++i) {
        if (receipt.officer_orders[i].handle == handle) return &receipt.officer_orders[i];
    }
    if (receipt.order_count >= max_patrols) return nullptr;
    auto& entry = receipt.officer_orders[receipt.order_count++];
    entry.handle = handle;
    return &entry;
}

OfficerOrders* officer_orders(IncidentReceipt& receipt, const Patrol& officer) {
    if (!officer.on_scene || !officer.entity || officer.ref.empty()) return nullptr;
    return officer_orders(receipt, officer.driver);
}

bool claim_combat_order(IncidentReceipt& receipt, const Patrol& officer, std::uint32_t now) {
    if (officer.seated || officer.directed_at_suspect) return false;
    const auto orders = officer_orders(receipt, officer);
    if (!orders || orders->combat_attempts >= 2 ||
        (orders->combat_attempts && now - orders->last_combat < combat_retry_ms)) return false;
    ++orders->combat_attempts;
    orders->last_combat = now;
    return true;
}

constexpr bool stopped_at_scene(const Patrol& previous, const Patrol& officer, std::uint32_t elapsed) {
    return officer.seated && officer.distance <= arrival_radius &&
        officer.vehicle && officer.vehicle == previous.vehicle && officer.driver == previous.driver &&
        elapsed >= sample_ms && elapsed <= observation_grace_ms &&
        distance_squared(previous.position, officer.position) <= 0.5625f;
}

bool claim_disembark(IncidentReceipt& receipt, const Patrol& officer, float speed) {
    if (!officer.seated || !officer.stationary || !officer.vehicle ||
        !(speed >= 0.0f && speed <= safe_exit_speed)) return false;
    const auto orders = officer_orders(receipt, officer);
    if (!orders || orders->exit_ordered) return false;
    orders->exit_ordered = true;
    return true;
}

std::uint32_t unit_counts(const Units& units) {
    std::uint32_t cars{}, on_scene{}, fighting{};
    for (unsigned i = 0; i < units.count; ++i) {
        const auto& unit = units.patrols[i];
        bool first_car = unit.vehicle != 0;
        for (unsigned j = 0; j < i && first_car; ++j) {
            first_car = units.patrols[j].vehicle != unit.vehicle;
        }
        cars += first_car;
        on_scene += unit.on_scene;
        fighting += unit.directed_at_suspect;
    }
    return units.count | cars << 8 | on_scene << 16 | fighting << 24;
}

bool crew_firearm(std::uintptr_t base, GameRef officer) {
    // 第三槽的 4 在同版实现筛选原生枪械实体。
    return guarded_ammo_vm<std::uint8_t>(base, crew_armed, officer.a, officer.b, 4u) != 0;
}

int crew_capacity(std::uintptr_t base, const Patrol& driver) {
    const auto vehicle = resolve_entity_ref(base, driver.road_car);
    std::uintptr_t model{};
    std::uint64_t hash{};
    if (!vehicle || valid_entity(base, driver.vehicle, vehicle_kind) != vehicle ||
        !read_game_value(vehicle + 0x20, model) || !model || !read_game_value(model + 0x60, hash) || !hash)
        return 0;
    return guarded_ammo_vm<std::int32_t>(base, model_seats, hash);
}

bool crew_on_road(std::uintptr_t base, Position at) {
    const auto pair = waypoint_detail::Vector{at, 0}.cells();
    waypoint_detail::Vector road{};
    float heading{};
    return guarded_ammo_vm<std::uint8_t>(base, drive_node, pair.a, pair.b,
            reinterpret_cast<Cell>(&road), reinterpret_cast<Cell>(&heading), 1u, cell(3.0f), 0u) &&
        valid_position(road.value) && distance_squared(at, road.value) <= 64.0f &&
        std::abs(at.z - road.value.z) <= 3.0f;
}

bool crew_stopped(std::uintptr_t base, GameRef car) {
    const auto speed = guarded_ammo_vm<float>(base, entity_speed, car.a, car.b);
    return speed >= 0.0f && speed <= safe_exit_speed;
}

const Patrol* crew_officer(const Units& units, std::uintptr_t entity, std::uint32_t car) {
    if (!entity) return nullptr;
    for (unsigned i = 0; i < units.count; ++i) {
        const auto& officer = units.patrols[i];
        if (officer.entity == entity && officer.vehicle == car) return &officer;
    }
    return nullptr;
}

void observe_crews(std::uintptr_t base, Response& job, const Units& units, std::uint32_t elapsed) {
    auto& tracker = job.crews;
    if (!tracker.scene.valid()) return;
    const auto scene = tracker.scene;
    tracker.observe(scene);
    for (unsigned i = 0; i < units.count; ++i) {
        const auto& driver = units.patrols[i];
        if (!driver.at_wheel || !driver.vehicle) continue;
        if (!tracker.full() && !tracker.contains(driver.vehicle)) {
            bool driven = false;
            for (unsigned j = 0; j < job.previous_count && !driven; ++j) {
                driven = observe_patrol(accepted, job.previous[j], driver, elapsed) == driving;
            }
            if (driven) {
                const auto capacity = crew_capacity(base, driver);
                if (capacity == 4 && crew_on_road(base, driver.position)) {
                    police_crews_v261::Seats seats{};
                    unsigned armed = 0;
                    for (unsigned seat = 0; seat < seats.size(); ++seat) {
                        const auto index = static_cast<std::int32_t>(seat) - 1;
                        const auto ref = guarded_ammo_vm<GameRef>(base, person_in_seat,
                            driver.road_car.a, driver.road_car.b, index);
                        const auto officer = crew_officer(units, resolve_entity_ref(base, ref), driver.vehicle);
                        if (!officer || !regular_officer(base, officer->ref)) break;
                        seats[seat] = officer->driver;
                        if (crew_firearm(base, officer->ref)) armed |= 1u << seat;
                    }
                    tracker.depart(scene, driver.vehicle, seats, capacity, armed, seats[0] == driver.driver);
                }
            }
        }
        if (tracker.contains(driver.vehicle) && driver.stationary)
            tracker.arrive(scene, driver.vehicle, driver.driver, crew_stopped(base, driver.road_car));
    }
    for (unsigned i = 0; i < units.count; ++i) {
        const auto& officer = units.patrols[i];
        if (officer.on_scene && !officer.seated && elapsed <= observation_grace_ms) {
            // 到达和下车可能落在同一次轮询之间，此时复核之前司机和原车的现场位置。
            for (unsigned j = 0; j < job.previous_count; ++j) {
                const auto& previous = job.previous[j];
                if (!previous.at_wheel || previous.driver != officer.driver || previous.distance > arrival_radius ||
                    !tracker.contains(previous.vehicle)) continue;
                const auto car = resolve_entity_ref(base, previous.road_car);
                Position at{};
                if (car && valid_entity(base, previous.vehicle, vehicle_kind) == car && read_position(car, at) &&
                    distance_squared(at, previous.position) <= 9.0f && crew_stopped(base, previous.road_car))
                    tracker.arrive(scene, previous.vehicle, officer.driver, true);
            }
        }
        tracker.observe_officer(scene, officer.driver, officer.on_scene && !officer.seated, officer.directed_at_suspect);
    }
    last_crew_counts.store(tracker.pack(), std::memory_order_relaxed);
}

// 原版读取警情时将 VM 参数推进 8 字节，再复制对齐后的警情资料。
struct alignas(16) IncidentInfo {
    std::uint64_t prefix{};
    unsigned char data[0x88]{};
};
static_assert(offsetof(IncidentInfo, data) == 8 && alignof(IncidentInfo) == 16);
constexpr std::size_t actual_tier_info_offset = 0x4C, minimum_tier_info_offset = 0x64;

int read_incident_tier(std::uintptr_t base, std::int32_t id, std::size_t tier_offset) {
    IncidentInfo info{};
    if (!guarded_ammo_vm<std::uint8_t>(base, incident_info, id, reinterpret_cast<Cell>(info.data), 0u)) return -1;
    std::int32_t tier{};
    std::memcpy(&tier, info.data + tier_offset, sizeof(tier));
    return tier;
}

Diagnostic prepare_response_tier(std::uintptr_t base, const Response& job, std::uint32_t now) {
    auto& receipt = last_submission;
    if (receipt.tier_attempted || !verified_incident_tier.load(std::memory_order_relaxed) ||
        !confirmed_submission(receipt, job, now) || !same_resource_player(base, job.caller) ||
        !attacking(base, job.caller, job.suspect, occupied_vehicle(base, job.caller.ped))) return idle;
    const auto suspect = job.suspect.ref;
    if (jurisdiction_of(base, suspect) != job.jurisdiction ||
        classify_incident(lookup_incident(base, suspect, job.jurisdiction), job.incident) != Association::matched)
        return idle;
    const auto current = read_incident_tier(base, job.incident, minimum_tier_info_offset);
    if (current < 0) return idle;
    const auto score = guarded_ammo_vm<std::int32_t>(base, wanted_score, job.caller.ped.a, job.caller.ped.b);
    if (score < 0) return idle;
    receipt.tier_attempted = true;
    if (current >= 2) return response_tier_confirmed;
    // 原版任务在回读 NPC 坐标响应后，用此入口提升同一条警情的最低响应等级。
    guarded_ammo_vm(base, raise_incident_tier, job.incident, 0u);
    if (wanted(base, job.caller) != 0 ||
        guarded_ammo_vm<std::int32_t>(base, wanted_score, job.caller.ped.a, job.caller.ped.b) != score)
        return wanted_changed;
    return read_incident_tier(base, job.incident, minimum_tier_info_offset) >= 2
        ? response_tier_confirmed : response_tier_unverified;
}

bool officer_engagement(const Units& units, const HudObservation& hud, bool roster_valid) {
    for (unsigned i = 0; i < units.count; ++i) {
        if (units.patrols[i].fighting_suspect) return true;
    }
    if (roster_valid) {
        for (unsigned i = 0; i < hud.assigned; ++i) {
            const auto& officer = hud.officers[i];
            if (!officer.dead && officer.last_live_sample == hud.sample && officer.fighting) return true;
        }
    }
    return false;
}

bool still_in_this_fight(std::uintptr_t base, const Response& job, const Units& units, bool roster_valid) {
    if (officer_engagement(units, police_hud, false)) return true;
    const auto& suspect = job.suspect;
    const auto ref = suspect.ref;
    if (!suspect.entity || valid_ped(base, suspect.handle) != suspect.entity ||
        resolve_entity_ref(base, ref) != suspect.entity ||
        guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ref.a, ref.b, 0u)) return false;
    const auto target = checked_target(base, ref, suspect.handle);
    const auto suspect_fighting = target && guarded_ammo_vm<std::uint8_t>(base, in_combat, ref.a, ref.b, Cell{}, Cell{});
    if (suspect_fighting) {
        for (unsigned i = 0; i < units.count; ++i) {
            const auto& unit = units.patrols[i];
            if (target == unit.entity || (unit.vehicle && valid_entity(base, unit.vehicle, vehicle_kind) == target)) return true;
        }
    }
    if (roster_valid) {
        for (unsigned i = 0; i < police_hud.assigned; ++i) {
            const auto& officer = police_hud.officers[i];
            if (officer.dead || officer.last_live_sample != police_hud.sample) continue;
            const auto& member = officer.identity;
            if (suspect_fighting && (target == member.entity || target == occupied_vehicle(base, member.ref))) return true;
            if (checked_target(base, member.ref, member.handle) == suspect.entity &&
                guarded_ammo_vm<std::uint8_t>(base, in_combat, member.ref.a, member.ref.b, ref.a, ref.b)) return true;
        }
    }
    return false;
}

struct ActualDispatch {
    std::int32_t score{}, tier{};

    constexpr bool same(ActualDispatch other) const { return score == other.score && tier == other.tier; }
};

constexpr bool matches_casualty_readback(const IncidentReceipt& receipt, const ActualDispatch& actual) {
    return receipt.actual_tier_attempted == casualty_response_tier && receipt.casualty_score_requested > 0 &&
        actual.tier == casualty_response_tier && actual.score == receipt.casualty_score_requested;
}

bool matches_incident_entry(std::uintptr_t incident, const Response& job) {
    constexpr std::uintptr_t suspect_at = 0x2A78, jurisdiction_at = 0x2B50, kind_at = 0x2B58, id_at = 0x2C2C;
    if (!incident || incident > UINTPTR_MAX - id_at - sizeof(std::uint32_t) ||
        job.incident < 0 || !job.suspect.handle) return false;
    std::int32_t id{}, kind{};
    std::uint32_t entry_suspect{}, entry_jurisdiction{};
    return read_game_value(incident + id_at, id) && id == job.incident &&
        read_game_value(incident + kind_at, kind) && kind == 1 &&
        read_game_value(incident + jurisdiction_at, entry_jurisdiction) && entry_jurisdiction == job.jurisdiction &&
        read_game_value(incident + suspect_at, entry_suspect) && entry_suspect == job.suspect.handle;
}

bool read_actual_dispatch(std::uintptr_t incident, const Response& job, ActualDispatch& actual) {
    // 原生派遣读取主槽的实际等级。各辖区的其他槽位使用独立配置。
    constexpr std::uintptr_t tier_at = 0xB224, score_at = 0xB1F0, slot_at = 0xB238;
    std::int32_t slot{};
    return incident <= UINTPTR_MAX - slot_at - sizeof(std::uint32_t) && matches_incident_entry(incident, job) &&
        read_game_value(incident + slot_at, slot) && slot == 0 &&
        read_game_value(incident + score_at, actual.score) && actual.score >= 0 &&
        read_game_value(incident + tier_at, actual.tier) && actual.tier >= 0;
}

struct IncidentRoster {
    // 03EB27B0 在空 ItemSet 中最多写入 0x6e 个实体。
    static constexpr unsigned capacity = 0x6E;
    OfficerIdentity members[capacity]{};
    unsigned count{};

    bool contains(OfficerIdentity officer) const {
        for (unsigned i = 0; i < count; ++i) {
            if (members[i].same(officer)) return true;
        }
        return false;
    }

    void add(OfficerIdentity member) {
        if (count < capacity && !contains(member)) members[count++] = member;
    }
};

bool read_incident_roster(std::uintptr_t base, const Response& job, IncidentRoster& roster) {
    const auto itemset = guarded_ammo_vm<std::int32_t>(base, create_itemset, 1u);
    if (itemset <= 0) return false;
    __try {
        if (!guarded_ammo_vm<std::uint8_t>(base, itemset_valid, itemset)) return false;
        // 原版 hash_69986fbdd4ea007d 用警情 ID 读取本案名单。
        guarded_ammo_vm(base, incident_responders, job.incident, itemset);
        const auto size = guarded_ammo_vm<std::int32_t>(base, itemset_size, itemset);
        if (size < 0 || size >= static_cast<int>(sizeof(roster.members) / sizeof(roster.members[0]))) return false;
        for (int i = 0; i < size; ++i) {
            const auto item = guarded_ammo_vm<std::int32_t>(base, indexed_item, i, itemset);
            if (!guarded_ammo_vm<std::uint8_t>(base, roster_item_valid, item)) continue;
            const auto ref = guarded_ammo_vm<GameRef>(base, roster_ped_from_item, item);
            if (ref.empty()) continue;
            const auto entity = resolve_entity_ref(base, ref);
            std::uint32_t handle{};
            if (!entity || !read_game_value(entity + 0x9C, handle)) return false;
            if (((handle >> 17) & 0x1F) != 3 || entity == job.caller.entity || entity == job.suspect.entity)
                continue;
            if (valid_ped(base, handle) != entity) return false;
            if (direct_v12::retained_member({entity, ref, handle})) continue;
            roster.members[roster.count++] = {entity, ref, handle};
        }
        return true;
    } __finally {
        const auto thread = ammo_thread_id();
        const auto lock = base + vm_lock_rva;
        if (ammo_lock_usable() && thread != UINT32_MAX && ammo_lock_owner(lock) == thread && ammo_lock_depth(lock) != 0)
            guarded_ammo_vm(base, destroy_itemset, itemset);
    }
}

bool verified_incident_roster(std::uintptr_t base, const Response& job, IncidentRoster& roster, int& tier) {
    if (!verified_hud_roster.load(std::memory_order_relaxed)) return false;
    const auto lookup = checked_function<std::uintptr_t (*)(std::int32_t)>(base, incident_from_id.rva);
    const auto incident = lookup(job.incident);
    if (!matches_incident_entry(incident, job) || !read_incident_roster(base, job, roster) ||
        lookup(job.incident) != incident || !matches_incident_entry(incident, job)) return false;
    ActualDispatch dispatch{};
    if (read_actual_dispatch(incident, job, dispatch) && dispatch.tier <= 5 &&
        read_incident_tier(base, job.incident, actual_tier_info_offset) == dispatch.tier) tier = dispatch.tier;
    return true;
}

struct SceneOfficer {
    Position position{};
    std::uintptr_t vehicle{};
    OfficerKind vehicle_kind{};
    GameRef air_vehicle{}, air_pilot{};
    rapid::Vehicle air_identity{};
    bool live{}, located{}, fighting{}, targeted{}, airborne{};

    bool scene_engaged() const { return fighting || targeted; }
};

struct SceneContacts {
    SceneOfficer officers[IncidentRoster::capacity]{};
    HostilityReadback hostility{};
    bool active{}, incomplete{}, dispatch_threat{};
};

bool airborne_officer(const Patrol& officer, const IncidentRoster& roster, const SceneContacts& contacts) {
    for (unsigned i = 0; i < roster.count; ++i) {
        if (contacts.officers[i].airborne && roster.members[i].same({officer.entity, officer.ref, officer.driver}))
            return true;
    }
    return false;
}

bool within_scene(const Response& job, const SceneContacts& contacts, unsigned count, Position at) {
    if (distance_squared(at, job.scene_position) <= scan_radius * scan_radius) return true;
    for (unsigned i = 0; i < count; ++i) {
        const auto& officer = contacts.officers[i];
        if (officer.located && distance_squared(at, officer.position) <= arrival_radius * arrival_radius) return true;
    }
    return false;
}

bool ped_identity(std::uintptr_t base, std::uintptr_t entity, Suspect& ped) {
    if (!entity || entity > UINTPTR_MAX - 0xA0 || !read_game_value(entity + 0x9C, ped.handle) ||
        valid_ped(base, ped.handle) != entity) return false;
    ped.ref = wardrobe_v22::ref_of(base, entity);
    ped.entity = entity;
    return !ped.ref.empty() && resolve_entity_ref(base, ped.ref) == entity;
}

void remember_scene_threat(Response& job, const Suspect& ped) {
    for (unsigned i = 0; i < job.threat_count; ++i) {
        const auto& before = job.threats[i];
        if (before.handle == ped.handle && before.ref.a == ped.ref.a && before.ref.b == ped.ref.b) return;
    }
    if (job.threat_count < max_scene_threats) job.threats[job.threat_count++] = ped;
    else job.sweep.incomplete = true;
}

bool scene_actor_excluded(std::uintptr_t base, const IncidentRoster& roster, const Suspect& ped) {
    return roster.contains({ped.entity, ped.ref, ped.handle}) ||
        guarded_ammo_vm<std::uint8_t>(base, is_player, ped.ref.a, ped.ref.b) ||
        (verified_police_group.load(std::memory_order_relaxed) && regular_officer(base, ped.ref));
}

void record_responder_hostility(std::uintptr_t base, GameRef officer, const ResourcePlayer& scene_player,
                               std::uintptr_t target, std::uintptr_t caller_car, HostilityReadback& evidence) {
    if (target == scene_player.entity) {
        const auto player = scene_player.ped;
        if (guarded_ammo_vm<std::uint8_t>(base, in_combat, officer.a, officer.b, player.a, player.b))
            ++evidence.against_player;
    } else if (caller_car && target == caller_car && occupied_vehicle(base, officer) != caller_car) {
        ++evidence.against_vehicle;
    }
}

void sample_scene_officers(std::uintptr_t base, Response& job, const IncidentRoster& roster,
                           SceneContacts& contacts, bool roster_verified, bool track_targets = true) {
    contacts.hostility.roster_verified = roster_verified;
    const auto caller_car = roster_verified ? occupied_vehicle(base, job.caller.ped) : 0;
    for (unsigned i = 0; i < roster.count; ++i) {
        const auto& member = roster.members[i];
        auto& observation = contacts.officers[i];
        bool retired = false;
        if (valid_ped(base, member.handle, &retired) != member.entity || resolve_entity_ref(base, member.ref) != member.entity) {
            contacts.incomplete = contacts.incomplete || !retired;
            continue;
        }
        const auto ref = member.ref;
        if (guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ref.a, ref.b, 0u)) continue;
        observation.live = true;
        observation.located = read_position(member.entity, observation.position);
        contacts.incomplete = contacts.incomplete || !observation.located;
        if (!roster_verified && (!observation.located ||
            distance_squared(observation.position, job.scene_position) > scan_radius * scan_radius)) {
            observation.located = false;
            observation.live = false;
            continue;
        }
        observation.vehicle = occupied_vehicle(base, ref);
        if (!guarded_ammo_vm<std::uint8_t>(base, in_combat, ref.a, ref.b, Cell{}, Cell{})) continue;
        std::uintptr_t target{};
        if (!read_target(base, ref, member.handle, target) || !target) {
            contacts.incomplete = true;
            continue;
        }
        if (target == job.caller.entity || (caller_car && target == caller_car)) {
            if (roster_verified) record_responder_hostility(base, ref, job.caller, target, caller_car, contacts.hostility);
            continue;
        }
        Suspect npc{};
        if (!ped_identity(base, target, npc)) {
            contacts.incomplete = true;
            continue;
        }
        if (scene_actor_excluded(base, roster, npc) ||
            guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, npc.ref.a, npc.ref.b, 0u)) continue;
        if (guarded_ammo_vm<std::uint8_t>(base, in_combat, ref.a, ref.b, npc.ref.a, npc.ref.b)) {
            observation.fighting = contacts.active = true;
            if (track_targets) remember_scene_threat(job, npc);
        } else contacts.incomplete = true;
    }
}

Result observe_late_hostility(std::uintptr_t base) {
    if (GetTickCount64() >= late_until) {
        stop_late_observation();
        return diagnose(idle, ready);
    }
    auto& job = late_case;
    if (!same_playable_player(base, job.caller)) {
        const auto current = current_resource_player(base);
        const auto different = current.token.player != job.caller.token.player ||
            current.token.handle != job.caller.token.handle;
        if (current.entity && different && same_playable_player(base, current)) stop_late_observation();
        else last_hostility.store(HostilityReadback{0, 0, job.responders_hostile, false, true}.pack(),
            std::memory_order_relaxed);
        return diagnose(idle, ready);
    }
    IncidentRoster roster{};
    int tier = -1;
    HostilityReadback evidence{0, 0, job.responders_hostile, verified_incident_roster(base, job, roster, tier), true};
    if (evidence.roster_verified) {
        const auto caller_car = occupied_vehicle(base, job.caller.ped);
        for (unsigned i = 0; i < roster.count; ++i) {
            const auto& officer = roster.members[i];
            const auto ref = officer.ref;
            if (valid_ped(base, officer.handle) != officer.entity || resolve_entity_ref(base, ref) != officer.entity ||
                guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ref.a, ref.b, 0u) ||
                !guarded_ammo_vm<std::uint8_t>(base, in_combat, ref.a, ref.b, Cell{}, Cell{})) continue;
            std::uintptr_t target{};
            if (read_target(base, ref, officer.handle, target) && target)
                record_responder_hostility(base, ref, job.caller, target, caller_car, evidence);
        }
    }
    if (evidence.active()) revoke_hostile_response(job);
    evidence.blocked = job.responders_hostile;
    last_hostility.store(evidence.pack(), std::memory_order_relaxed);
    return diagnose(evidence.active() ? responders_hostile : idle, ready);
}

void remember_original_rides(std::uintptr_t base, Response& job, const Units& units, const IncidentRoster& roster) {
    for (unsigned i = 0; i < units.count && job.ride_count < max_patrols; ++i) {
        const auto& unit = units.patrols[i];
        if (!unit.vehicle || unit.road_car.empty() || !unit.at_wheel ||
            !roster.contains({unit.entity, unit.ref, unit.driver})) continue;
        const auto passenger_ref = guarded_ammo_vm<GameRef>(base, person_in_seat, unit.road_car.a, unit.road_car.b, 0);
        const auto passenger_entity = resolve_entity_ref(base, passenger_ref);
        Suspect passenger{};
        const auto paired = ped_identity(base, passenger_entity, passenger) &&
            roster.contains({passenger.entity, passenger.ref, passenger.handle});
        auto* ride = job.rides + job.ride_count;
        for (unsigned j = 0; j < job.ride_count; ++j) {
            if (job.rides[j].vehicle == unit.vehicle && job.rides[j].driver == unit.driver) {
                ride = &job.rides[j];
                break;
            }
        }
        if (ride == job.rides + job.ride_count) {
            ++job.ride_count;
            *ride = {unit.road_car, unit.ref, {}, unit.vehicle, unit.driver, 0};
        }
        if (!ride->passenger && paired) {
            ride->passenger = passenger.handle;
            ride->passenger_ref = passenger.ref;
        }
    }
}

void observe_rapid_vehicles(std::uintptr_t base, const IncidentRoster& roster, SceneContacts& contacts,
                            bool confirmed_dispatch) {
    if (!verified_police_group.load(std::memory_order_relaxed)) return;
    for (unsigned i = 0; i < roster.count; ++i) {
        auto& contact = contacts.officers[i];
        if (!contact.live || !contact.vehicle) continue;
        const auto& member = roster.members[i];
        const auto ped = member.ref;
        const auto car = guarded_ammo_vm<GameRef>(base, current_vehicle, ped.a, ped.b, 0u);
        const auto entity = resolve_entity_ref(base, car);
        std::uint32_t handle{};
        std::uintptr_t model{};
        std::uint64_t hash{};
        if (entity != contact.vehicle || !read_game_value(entity + 0x9C, handle) ||
            valid_entity(base, handle, vehicle_kind) != entity ||
            direct_v12::retained_vehicle(entity, handle, car) ||
            !read_game_value(entity + 0x20, model) || !model || !read_game_value(model + 0x60, hash)) continue;
        const auto kind = rapid::vehicle_kind(hash);
        if (kind == rapid::VehicleKind::unknown) continue;
        const auto driver = guarded_ammo_vm<GameRef>(base, person_in_seat, car.a, car.b, std::int32_t{-1});
        if (driver.empty() || !regular_officer(base, driver)) continue;
        const auto driver_entity = resolve_entity_ref(base, driver);
        if (kind != rapid::VehicleKind::patrol) {
            for (unsigned j = 0; j < roster.count; ++j) {
                if (roster.members[j].entity == driver_entity && contacts.officers[j].live &&
                    contacts.officers[j].vehicle == entity) {
                    contact.vehicle_kind = kind == rapid::VehicleKind::armored ? OfficerKind::armored : OfficerKind::air;
                    if (kind == rapid::VehicleKind::air) {
                        contact.air_vehicle = car;
                        contact.air_pilot = driver;
                        contact.air_identity = {entity, car.a, car.b, handle};
                    }
                    break;
                }
            }
        }
        // 一辆车只由确实坐在驾驶位的同案活体警员确认。
        if (driver_entity == member.entity)
            rapid_response.observe({entity, car.a, car.b, handle}, kind, confirmed_dispatch);
    }
}

police_dismiss_v11::Point departure_point(Position at) { return {at.x, at.y, at.z}; }

bool same_ref(GameRef first, GameRef second) { return first.a == second.a && first.b == second.b; }

bool sample_air_progress(std::uintptr_t base, const IncidentRoster& roster, SceneContacts& contacts) {
    if (!verified_rappel.load(std::memory_order_relaxed)) return false;
    bool rappelling = false;
    for (unsigned i = 0; i < roster.count; ++i) {
        auto& contact = contacts.officers[i];
        if (!contact.live) continue;
        const auto& member = roster.members[i];
        const auto known = police_hud.find(member);
        if (contact.vehicle_kind != OfficerKind::air && (!known || known->kind != OfficerKind::air)) continue;
        const auto ped = member.ref;
        const auto status = guarded_ammo_vm<std::int32_t>(base, drive_status, ped.a, ped.b, rappel_task_id, 0u);
        const auto airborne_entity = contact.air_vehicle.empty() ? ped : contact.air_vehicle;
        contact.airborne = status == 0 || status == 1 ||
            guarded_ammo_vm<std::uint8_t>(base, entity_in_air, airborne_entity.a, airborne_entity.b);
        rappelling = rappelling || status == 1;
    }
    return rappelling;
}

Diagnostic order_rappelling(std::uintptr_t base, const Response& job, const IncidentRoster& roster,
                            const SceneContacts& contacts, std::uint32_t now) {
    if (!verified_rappel.load(std::memory_order_relaxed) || !confirmed_submission(last_submission, job, now) ||
        !same_resource_player(base, job.caller) || wanted(base, job.caller) != 0 ||
        !rapid::requested(rapid_response.receipt.tier).air) return idle;
    if (jurisdiction_of(base, job.suspect.ref) != job.jurisdiction ||
        classify_incident(lookup_incident(base, job.suspect.ref, job.jurisdiction), job.incident) != Association::matched)
        return idle;
    const auto caller = job.caller.ped;
    const auto score = guarded_ammo_vm<std::int32_t>(base, wanted_score, caller.a, caller.b);
    if (score < 0) return idle;
    for (unsigned i = 0; i < roster.count; ++i) {
        const auto& contact = contacts.officers[i];
        const auto& member = roster.members[i];
        const auto car = contact.air_vehicle;
        const auto ped = member.ref;
        if (!contact.live || !contact.located || contact.scene_engaged() || car.empty() || contact.air_pilot.empty() ||
            !rapid_response.confirmed_air(contact.air_identity) ||
            same_ref(ped, contact.air_pilot) || !same_ref(car, guarded_ammo_vm<GameRef>(base, current_vehicle, ped.a, ped.b, 0u)) ||
            !same_ref(contact.air_pilot, guarded_ammo_vm<GameRef>(base, person_in_seat, car.a, car.b, std::int32_t{-1})))
            continue;
        bool rear_passenger = false;
        for (int seat : {1, 2}) {
            if (same_ref(ped, guarded_ammo_vm<GameRef>(base, person_in_seat, car.a, car.b, seat))) {
                rear_passenger = true;
                break;
            }
        }
        if (!rear_passenger ||
            !guarded_ammo_vm<std::uint8_t>(base, entity_upright, car.a, car.b, cell(0.20943951f))) continue;
        const auto height = guarded_ammo_vm<float>(base, entity_ground_height, car.a, car.b, 0u);
        const auto speed = guarded_ammo_vm<float>(base, entity_speed, car.a, car.b);
        const auto& position = contact.position;
        const auto ground_distance = distance_squared({position.x, position.y, job.suspect.position.z}, job.suspect.position);
        if (!rapid::rappel_window(height, speed, ground_distance) ||
            guarded_ammo_vm<std::int32_t>(base, drive_status, ped.a, ped.b, rappel_task_id, 0u) != 7) continue;
        const auto order = officer_orders(last_submission, member.handle);
        if (!order || order->rappel_ordered) continue;
        order->rappel_ordered = true;
        // Coastguard Raid 使用参数 1.0，任务号 161 由同版本 worker 登记。
        guarded_ammo_vm(base, rappel_task, ped.a, ped.b, cell(1.0f));
        if (wanted(base, job.caller) != 0 || guarded_ammo_vm<std::int32_t>(base, wanted_score, caller.a, caller.b) != score)
            return wanted_changed;
    }
    return idle;
}

bool present_for_dismissal(const Response& job, const SceneOfficer& officer) {
    return officer.live && officer.located && distance_squared(job.scene_position, officer.position) <= arrival_radius * arrival_radius;
}

bool try_dismissal_group(std::uintptr_t base, const Response& job, const IncidentRoster& roster, unsigned first,
                         unsigned second, const SceneContacts& contacts, const OriginalRide* ride, std::uint32_t now) {
    using namespace police_dismiss_v11;
    if (dismissal.count >= max_patrols) return false;
    const auto& officer = roster.members[first];
    const OfficerIdentity passenger = ride ? roster.members[second] : OfficerIdentity{};
    const auto mode = ride ? Mode::road : Mode::foot;
    const auto origin = departure_point(job.scene_position);
    Point destination{};
    if (!native_destination(base, origin, departure_point(contacts.officers[first].position), mode, destination)) return false;
    Plan plan{{job.incident, job.caller.token.handle, job.suspect.handle}, mode,
        {officer.handle, passenger.handle}, ride ? ride->vehicle : 0, origin, destination};
    auto& group = dismissal.groups[dismissal.count];
    if (!group.task.begin(base, plan, ride ? ride->ref : GameRef{}, {true, ride != nullptr}, now)) return false;
    group.first = officer;
    group.second = passenger;
    group.road = ride != nullptr;
    ++dismissal.count;
    return true;
}

void begin_dismissal(std::uintptr_t base, const Response& job, const IncidentRoster& roster,
                     const SceneContacts& contacts, std::uint32_t now, bool authorized) {
    if (dismissal.phase == Dismissal::running) return;
    if (!authorized) {
        dismissal.phase = Dismissal::refused;
        return;
    }
    dismissal = {};
    dismissal.caller = job.caller;
    dismissal.suspect = job.suspect;
    dismissal.jurisdiction = job.jurisdiction;
    dismissal.incident = job.incident;
    bool classified[IncidentRoster::capacity]{};
    for (unsigned i = 0; i < job.ride_count; ++i) {
        const auto& ride = job.rides[i];
        bool retired = false;
        const auto vehicle = valid_entity(base, ride.vehicle, vehicle_kind, &retired);
        if (retired) continue;
        const auto same_car = vehicle && resolve_entity_ref(base, ride.ref) == vehicle;
        Position vehicle_at{};
        if (same_car && read_position(vehicle, vehicle_at) &&
            distance_squared(job.scene_position, vehicle_at) > scan_radius * scan_radius) continue;
        unsigned driver = roster.count, passenger = roster.count;
        for (unsigned j = 0; j < roster.count; ++j) {
            const auto& member = roster.members[j];
            if (classified[j] || !present_for_dismissal(job, contacts.officers[j])) continue;
            if (member.handle == ride.driver && same_ref(member.ref, ride.driver_ref)) driver = j;
            if (member.handle == ride.passenger && same_ref(member.ref, ride.passenger_ref)) passenger = j;
        }
        const auto driver_present = driver < roster.count;
        const auto passenger_present = passenger < roster.count;
        if (driver_present) classified[driver] = true;
        if (passenger_present) classified[passenger] = true;
        dismissal.road_target += unsigned(driver_present) + unsigned(passenger_present);
        if (same_car && driver_present && passenger_present &&
            try_dismissal_group(base, job, roster, driver, passenger, contacts, &ride, now))
            continue;
        dismissal.unavailable += unsigned(driver_present) + unsigned(passenger_present);
    }
    for (unsigned i = 0; i < roster.count; ++i) {
        const auto& contact = contacts.officers[i];
        if (classified[i] || !contact.live) continue;
        if (!contact.located) {
            ++dismissal.unavailable;
            continue;
        }
        if (!present_for_dismissal(job, contact)) continue;
        const auto* known = police_hud.find(roster.members[i]);
        if (known && known->kind == OfficerKind::air) {
            ++dismissal.air_target;
            ++dismissal.unavailable;
        } else if (!contact.vehicle && !guarded_ammo_vm<std::uint8_t>(base, in_vehicle,
                roster.members[i].ref.a, roster.members[i].ref.b, 0u, 0u, 0u)) {
            ++dismissal.foot_target;
            if (!try_dismissal_group(base, job, roster, i, 0, contacts, nullptr, now)) ++dismissal.unavailable;
        } else ++dismissal.unavailable;
    }
    dismissal.unconfirmed = dismissal.unavailable;
    dismissal.dispatch_stopped = dismissal.count || dismissal.unavailable;
    dismissal.phase = dismissal.count ? Dismissal::running :
        (dismissal.unavailable ? Dismissal::partial : Dismissal::refused);
    if (dismissal.dispatch_stopped && batch.running())
        batch.phase = batch.total ? BatchPhase::assigned : BatchPhase::unconfirmed;
}

void advance_dismissal(std::uintptr_t base, const IncidentRoster& roster, std::uint32_t now,
                       bool may_read_owned, bool allow_new_orders) {
    if (dismissal.phase != Dismissal::running) return;
    using Phase = police_dismiss_v11::Phase;
    const police_dismiss_v11::Case scene{dismissal.incident, dismissal.caller.token.handle, dismissal.suspect.handle};
    unsigned road = 0, foot = 0, incomplete = dismissal.unavailable;
    bool running = false;
    for (unsigned i = 0; i < dismissal.count; ++i) {
        auto& group = dismissal.groups[i];
        const auto phase = group.task.step(base, scene,
            {may_read_owned && roster.contains(group.first), may_read_owned && group.road && roster.contains(group.second)},
            now, allow_new_orders);
        running = running || phase == Phase::boarding || phase == Phase::departing || group.task.cleanup_pending();
        if (phase == Phase::departed) {
            if (group.road) road += 2;
            else ++foot;
        } else if (phase == Phase::incomplete || group.task.cleanup_pending()) incomplete += group.road ? 2 : 1;
    }
    dismissal.road_done = road;
    dismissal.foot_done = foot;
    dismissal.unconfirmed = incomplete;
    if (!running) dismissal.phase = incomplete ? Dismissal::partial : Dismissal::departed;
}

void observe_detached_dismissal(std::uintptr_t base, std::uint32_t now) {
    if (dismissal.phase != Dismissal::running || !dismissal.detached) return;
    Response original{};
    original.caller = dismissal.caller;
    original.suspect = dismissal.suspect;
    original.jurisdiction = dismissal.jurisdiction;
    original.incident = dismissal.incident;
    IncidentRoster roster{};
    int tier = -1;
    const auto owned = same_resource_player(base, original.caller) && verified_incident_roster(base, original, roster, tier);
    advance_dismissal(base, roster, now, owned, false);
}

std::uint32_t observed_vehicle_handle(std::uintptr_t base, std::uintptr_t entity) {
    std::uint32_t handle{};
    return entity && read_game_value(entity + 0x9C, handle) &&
        valid_entity(base, handle, vehicle_kind) == entity ? handle : 0;
}

void observe_police_target(std::uintptr_t base, const OfficerIdentity& officer, observed::OfficerFrame& frame) {
    const auto ref = officer.ref;
    frame.combat = guarded_ammo_vm<std::uint8_t>(base, in_combat, ref.a, ref.b, Cell{}, Cell{})
        ? observed::Readback::yes : observed::Readback::no;
    if (verified_combat_observation.load(std::memory_order_relaxed)) {
        // TASK_COMBAT_PED 的脚本编号已用于原生下达任务后的回读。
        constexpr auto combat_task_id = 0x15u;
        frame.combat_task = guarded_ammo_vm<std::int32_t>(base, drive_status, ref.a, ref.b, combat_task_id, 0u);
    }
    std::uintptr_t target{};
    if (!read_target(base, ref, officer.handle, target)) return;
    if (!target) {
        frame.target = observed::Target::none;
        return;
    }
    if (const auto vehicle = observed_vehicle_handle(base, target)) {
        frame.target = observed::Target::vehicle;
        frame.target_handle = vehicle;
    } else {
        std::uint32_t handle{};
        if (read_game_value(target + 0x9C, handle) && valid_ped(base, handle) == target) {
            frame.target = observed::Target::ped;
            frame.target_handle = handle;
        } else frame.target = observed::Target::other;
    }
}

int read_observation_tier(std::uintptr_t base, const Response& job) {
    if (!verified_hud_roster.load(std::memory_order_relaxed)) return -1;
    const auto lookup = checked_function<std::uintptr_t (*)(std::int32_t)>(base, incident_from_id.rva);
    const auto incident = lookup(job.incident);
    ActualDispatch dispatch{};
    if (!read_actual_dispatch(incident, job, dispatch) || dispatch.tier > 5 ||
        read_incident_tier(base, job.incident, actual_tier_info_offset) != dispatch.tier ||
        lookup(job.incident) != incident || !matches_incident_entry(incident, job)) return -1;
    return dispatch.tier;
}

void begin_police_observation(std::uintptr_t base, const Response& job, const IncidentRoster& roster,
                             const SceneContacts& contacts, std::uint32_t now, bool verified_roster, int tier) {
    auto& watch = native_observation;
    __try {
        watch.detailed_sample = false;
        watch.attack_target_unknown = false;
        if (tier < 0 && !verified_roster) tier = read_observation_tier(base, job);
        observed::sample(watch.summary, now, tier, verified_roster, !job.writes_revoked &&
            confirmed_submission(last_submission, job, now));
        if (verified_roster) {
            for (unsigned i = 0; i < roster.count; ++i) watch.enroll(roster.members[i]);
        }
        const auto death_readable = verified_death_readback.load(std::memory_order_relaxed);
        const auto clock = death_readable ? checked_function<std::uint32_t (*)()>(base, death_clock.rva)() : 0;
        for (unsigned i = 0; i < watch.summary.tracked; ++i) {
            auto& officer = watch.officers[i];
            const auto identity = officer.identity;
            auto& frame = officer.frame;
            frame = {};
            frame.officer_id = i + 1;
            frame.officer_handle = identity.handle;
            frame.casualty_confirmed = officer.lifetime.confirmed;
            officer.vehicle = 0;
            unsigned slot = 0;
            while (slot < roster.count && !roster.members[slot].same(identity)) ++slot;
            const auto listed = verified_roster && slot < roster.count;
            frame.roster = listed ? observed::Roster::listed : observed::Roster::retained;
            if (officer.lifetime.confirmed) {
                frame.presence = observed::Presence::dead;
                continue;
            }
            bool retired{};
            if (valid_ped(base, identity.handle, &retired) != identity.entity ||
                resolve_entity_ref(base, identity.ref) != identity.entity) {
                if (retired) {
                    frame.presence = observed::Presence::gone;
                    officer.lifetime.eligible = false;
                }
                continue;
            }
            const auto ref = identity.ref;
            Position at{};
            const auto located = read_position(identity.entity, at);
            const auto close = located && distance_squared(at, job.scene_position) <= arrival_radius * arrival_radius;
            if (death_readable && guarded_ammo_vm<std::uint8_t>(base, entity_dead, ref.a, ref.b)) {
                frame.presence = observed::Presence::dead;
                if (located && !close) officer.lifetime.eligible = false;
                const auto death = guarded_ammo_vm<std::uint32_t>(base, death_time, ref.a, ref.b);
                if (officer.lifetime.death(close, clock, death)) ++watch.summary.confirmed_dead;
                frame.casualty_confirmed = officer.lifetime.confirmed;
                continue;
            }
            if (guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ref.a, ref.b, 0u)) continue;
            officer.vehicle = occupied_vehicle(base, ref);
            frame.vehicle_handle = observed_vehicle_handle(base, officer.vehicle);
            frame.in_vehicle = frame.vehicle_handle ? observed::Readback::yes :
                guarded_ammo_vm<std::uint8_t>(base, in_vehicle, ref.a, ref.b, 0u, 0u, 0u)
                    ? observed::Readback::unknown : observed::Readback::no;
            frame.presence = !located ? observed::Presence::unknown :
                close && !(slot < roster.count && contacts.officers[slot].airborne) ?
                    observed::Presence::on_scene : observed::Presence::away;
            const auto baseline = death_readable && frame.presence == observed::Presence::on_scene
                ? guarded_ammo_vm<std::uint32_t>(base, death_time, ref.a, ref.b) : 0;
            officer.lifetime.alive(frame.presence, death_readable, clock, baseline);
            observe_police_target(base, identity, frame);
        }
        watch.detailed_sample = true;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        watch.end_sample(observed::Case::suspended);
    }
}

void record_observed_attack(std::uintptr_t base, const Suspect& ped, std::uintptr_t target) {
    auto& watch = native_observation;
    if (!watch.detailed_sample || !target) return;
    const auto ref = ped.ref;
    __try {
        std::uintptr_t attacker_vehicle{};
        bool vehicle_read{};
        bool vehicle_known{};
        bool match{};
        for (unsigned i = 0; i < watch.summary.tracked; ++i) {
            auto& officer = watch.officers[i];
            auto& frame = officer.frame;
            if (frame.presence == observed::Presence::dead || frame.presence == observed::Presence::gone) continue;
            if (target == officer.identity.entity && frame.combat != observed::Readback::unknown) {
                const auto victim = officer.identity.ref;
                if (guarded_ammo_vm<std::uint8_t>(base, in_combat, ref.a, ref.b, victim.a, victim.b)) {
                    frame.mark_attack({ped.handle, observed::Target::ped});
                    match = true;
                }
            } else if (target == officer.vehicle) {
                if (!vehicle_read) {
                    attacker_vehicle = occupied_vehicle(base, ref);
                    vehicle_known = attacker_vehicle || !guarded_ammo_vm<std::uint8_t>(
                        base, in_vehicle, ref.a, ref.b, 0u, 0u, 0u);
                    vehicle_read = true;
                }
                if (!vehicle_known) watch.attack_target_unknown = true;
                if (vehicle_known && attacker_vehicle != target) {
                    frame.mark_attack({ped.handle, observed::Target::vehicle});
                    match = true;
                }
            }
        }
        if (!match) return;
        for (unsigned i = 0; i < watch.known_attacker_count; ++i) {
            const auto& previous = watch.known_attackers[i];
            if (previous.handle == ped.handle && same_ref(previous.ref, ref)) return;
        }
        if (watch.known_attacker_count == max_scene_threats) watch.attack_cache_full = true;
        else watch.known_attackers[watch.known_attacker_count++] = ped;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        watch.end_sample(observed::Case::suspended);
    }
}

void observe_actor_attack(std::uintptr_t base, const ResourcePlayer& player, const Suspect& ped) {
    if (!native_observation.detailed_sample || ped.entity == player.entity) return;
    const auto ref = ped.ref;
    __try {
        if (valid_ped(base, ped.handle) != ped.entity || resolve_entity_ref(base, ref) != ped.entity ||
            guarded_ammo_vm<std::uint8_t>(base, is_player, ref.a, ref.b) ||
            guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ref.a, ref.b, 0u) ||
            !guarded_ammo_vm<std::uint8_t>(base, in_combat, ref.a, ref.b, Cell{}, Cell{})) return;
        std::uintptr_t target{};
        if (!read_target(base, ref, ped.handle, target) || !target) native_observation.attack_target_unknown = true;
        else record_observed_attack(base, ped, target);
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        native_observation.end_sample(observed::Case::suspended);
    }
}

void refresh_observed_attackers(std::uintptr_t base, const Response& job) {
    auto& watch = native_observation;
    const auto count = watch.known_attacker_count;
    watch.known_attacker_count = 0;
    watch.attack_cache_full = false;
    for (unsigned i = 0; i < count; ++i) {
        const auto previous = watch.known_attackers[i];
        observe_actor_attack(base, job.caller, previous);
    }
}

bool observation_has_living_officer() {
    const auto& watch = native_observation;
    if (!watch.detailed_sample) return false;
    return std::any_of(watch.officers, watch.officers + watch.summary.tracked, [](const ObservedOfficer& officer) {
        return officer.frame.presence == observed::Presence::on_scene || officer.frame.presence == observed::Presence::away;
    });
}

void observe_outside_actor(std::uintptr_t base, const ResourcePlayer& caller, std::uintptr_t entity) {
    auto& watch = native_observation;
    __try {
        Suspect ped{};
        if (ped_identity(base, entity, ped)) observe_actor_attack(base, caller, ped);
        else watch.attack_target_unknown = true;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        watch.end_sample(observed::Case::suspended);
    }
}

void finish_police_observation() {
    auto& watch = native_observation;
    if (!watch.detailed_sample) return;
    for (unsigned i = 0; i < watch.summary.tracked; ++i) {
        auto& officer = watch.officers[i];
        officer.shots.observe(watch.summary.game_ms, officer.frame);
        observed::aggregate(watch.summary, officer.frame);
    }
    if (watch.summary.presence_unknown) watch.summary.attack_scan_complete = 0;
    watch.detailed_sample = false;
}

void sample_observed_shots(std::uintptr_t base) {
    auto& watch = native_observation;
    if (guarded_ammo_vm<int>(base, script_id) <= 0 || guarded_ammo_vm<std::uint8_t>(base, network_script) ||
        !same_playable_player(base, response.caller)) return;
    const auto now = guarded_ammo_vm<std::uint32_t>(base, game_timer);
    // 对大名单轮转，每次仅对少量已经核实的活警员调用开火 native。
    constexpr unsigned per_tick = 8;
    unsigned sampled = 0;
    for (unsigned i = 0; i < watch.summary.tracked && sampled < per_tick; ++i) {
        if (watch.shot_cursor >= watch.summary.tracked) watch.shot_cursor = 0;
        auto& officer = watch.officers[watch.shot_cursor++];
        const auto presence = officer.frame.presence;
        if (presence != observed::Presence::on_scene && presence != observed::Presence::away) continue;
        ++sampled;
        const auto id = officer.identity;
        if (valid_ped(base, id.handle) != id.entity || resolve_entity_ref(base, id.ref) != id.entity ||
            guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, id.ref.a, id.ref.b, 0u)) {
            officer.shots.readable = false;
            continue;
        }
        officer.shots.record(now, guarded_ammo_vm<std::uint8_t>(base, ped_shooting, id.ref.a, id.ref.b) != 0);
    }
}

SceneActor inspect_scene_actor(std::uintptr_t base, const ResourcePlayer& scene_player, const IncidentRoster& roster,
                               SceneContacts& contacts, const Suspect& ped, std::uintptr_t caller_vehicle,
                               bool observe_attack = false) {
    const auto ref = ped.ref;
    if (scene_actor_excluded(base, roster, ped)) {
        if (observe_attack) observe_actor_attack(base, scene_player, ped);
        return SceneActor::idle;
    }
    if (guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ref.a, ref.b, 0u) ||
        !guarded_ammo_vm<std::uint8_t>(base, in_combat, ref.a, ref.b, Cell{}, Cell{})) return SceneActor::idle;
    std::uintptr_t target{};
    if (!read_target(base, ref, ped.handle, target) || !target) return SceneActor::unknown;
    if (observe_attack) record_observed_attack(base, ped, target);
    if (target == scene_player.entity) {
        const auto caller = scene_player.ped;
        return guarded_ammo_vm<std::uint8_t>(base, in_combat, ref.a, ref.b, caller.a, caller.b)
            ? SceneActor::against_player : SceneActor::unknown;
    }
    if (caller_vehicle && target == caller_vehicle && occupied_vehicle(base, ref) != caller_vehicle)
        return SceneActor::against_player;
    bool uncertain_target = false;
    for (unsigned i = 0; i < roster.count; ++i) {
        auto& officer = contacts.officers[i];
        if (!officer.live) continue;
        const auto& member = roster.members[i];
        if (target == member.entity) {
            if (!guarded_ammo_vm<std::uint8_t>(base, in_combat, ref.a, ref.b, member.ref.a, member.ref.b)) {
                uncertain_target = true;
                continue;
            }
        } else if (!officer.vehicle || target != officer.vehicle || occupied_vehicle(base, ref) == officer.vehicle) continue;
        officer.targeted = true;
        return SceneActor::against_officer;
    }
    return uncertain_target ? SceneActor::unknown : SceneActor::other_target;
}

SceneEvidence scan_scene(std::uintptr_t base, Response& job, const IncidentRoster& roster,
                         SceneContacts& contacts, SceneReadback& evidence_counts, const Position* caller_at) {
    EntityPoolHeader pool{};
    if (!read_ped_pool(base, pool)) {
        job.sweep = {};
        return contacts.active ? SceneEvidence::active : SceneEvidence::unknown;
    }
    if (verified_fleeing.load(std::memory_order_relaxed)) evidence_counts.fleeing = 0;
    auto& scan = job.sweep;
    if (scan.entries != pool.entries || scan.marks != pool.marks || scan.count != pool.count ||
        scan.stride != pool.stride || scan.occupied_mask != pool.occupied_mask) {
        job.lifetime.observe(job.sampled, job.started, SceneEvidence::unknown);
        scan = {pool.entries, pool.marks, 0, pool.count, pool.stride, pool.occupied_mask};
    }
    if (!scan.cursor) native_observation.attack_sweep_uncertain = false;
    const auto caller_vehicle = occupied_vehicle(base, job.caller.ped);
    for (unsigned i = 0; i < job.threat_count;) {
        const auto observed = job.threats[i];
        bool retired = false;
        const auto resolved = valid_ped(base, observed.handle, &retired) == observed.entity &&
            resolve_entity_ref(base, observed.ref) == observed.entity;
        if (retired || (resolved && guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying,
                observed.ref.a, observed.ref.b, 0u))) {
            job.threats[i] = job.threats[--job.threat_count];
            continue;
        }
        Position at{};
        if (!resolved || !read_position(observed.entity, at)) {
            contacts.incomplete = true;
            ++evidence_counts.unknown;
            ++i;
            continue;
        }
        const auto original = observed.handle == job.suspect.handle && same_ref(observed.ref, job.suspect.ref);
        const auto attacking_caller = original && attacking(base, job.caller, observed, caller_vehicle);
        // 原嫌疑人瞄准共乘车辆时，诊断仍记录车辆中的各名警员。
        if (attacking_caller) observe_actor_attack(base, job.caller, observed);
        const auto state = attacking_caller ? SceneActor::against_player :
            inspect_scene_actor(base, job.caller, roster, contacts, observed, caller_vehicle, true);
        const auto in_range = within_scene(job, contacts, roster.count, at);
        evidence_counts.observe(state, in_range);
        if (caller_at && dispatch_threat_in_scene(state, *caller_at, job.scene_position, at))
            contacts.dispatch_threat = true;
        if (evidence_counts.fleeing != UINT8_MAX &&
            guarded_ammo_vm<std::uint8_t>(base, is_fleeing, observed.ref.a, observed.ref.b))
            ++evidence_counts.fleeing;
        contacts.active = contacts.active || scene_attack(state);
        contacts.incomplete = contacts.incomplete || state == SceneActor::unknown;
        if (!original && !scene_attack(state) && state != SceneActor::unknown && !in_range) {
            job.threats[i] = job.threats[--job.threat_count];
            continue;
        }
        ++i;
    }
    constexpr unsigned chunk = 128;
    const auto watch_outside = observation_has_living_officer();
    const auto outside_block = scan.cursor / scene_scan_step;
    observed::OutsideProbe outside{outside_block < scene_scan_blocks ?
        native_observation.outside_starts[outside_block] : 0};
    std::uint32_t marks[chunk]{};
    const auto end = std::min(scan.cursor + scene_scan_step, scan.count);
    while (scan.cursor < end) {
        const auto count = std::min(chunk, end - scan.cursor);
        const auto bytes = count * sizeof(marks[0]);
        const auto address = scan.marks + std::uintptr_t(scan.cursor) * sizeof(std::uint32_t);
        SIZE_T read{};
        if (!ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<const void*>(address), marks, bytes, &read) ||
            read != bytes) {
            scan = {};
            return contacts.active ? SceneEvidence::active : SceneEvidence::unknown;
        }
        for (unsigned i = 0; i < count; ++i) {
            if ((marks[i] & scan.occupied_mask) != scan.occupied_mask) continue;
            const auto entity = scan.entries + std::uintptr_t(scan.cursor + i) * scan.stride;
            if (entity == job.caller.entity) continue;
            Position at{};
            if (!read_position(entity, at)) {
                Suspect candidate{};
                if (!ped_identity(base, entity, candidate) || guarded_ammo_vm<std::uint8_t>(base, in_combat,
                        candidate.ref.a, candidate.ref.b, Cell{}, Cell{})) scan.incomplete = true;
                continue;
            }
            if (!within_scene(job, contacts, roster.count, at)) {
                if (watch_outside) outside.add(scan.cursor + i);
                continue;
            }
            Suspect ped{};
            if (!ped_identity(base, entity, ped)) {
                scan.incomplete = true;
                continue;
            }
            const auto state = inspect_scene_actor(base, job.caller, roster, contacts, ped, caller_vehicle, true);
            scan.incomplete = scan.incomplete || state == SceneActor::unknown;
            if (!scene_attack(state)) continue;
            scan.active = contacts.active = true;
            if (caller_at && dispatch_threat_in_scene(state, *caller_at, job.scene_position, at))
                contacts.dispatch_threat = true;
            remember_scene_threat(job, ped);
        }
        scan.cursor += count;
    }
    if (watch_outside && native_observation.detailed_sample) {
        // 原有场景扫描结束后独立核验圈外槽位。每个分块单独轮转，避免重复只查最前一批。
        for (unsigned i = 0; i < outside.count() && native_observation.detailed_sample; ++i) {
            const auto entity = scan.entries + std::uintptr_t(outside.slot(i)) * scan.stride;
            observe_outside_actor(base, job.caller, entity);
        }
        if (outside_block < scene_scan_blocks)
            native_observation.outside_starts[outside_block] = outside.next_start();
        if (!outside.complete()) native_observation.attack_target_unknown = true;
    }
    SceneEvidence evidence = contacts.active ? SceneEvidence::active :
        (contacts.incomplete || scan.incomplete ? SceneEvidence::unknown : SceneEvidence::partial);
    native_observation.attack_sweep_uncertain = native_observation.attack_sweep_uncertain ||
        native_observation.attack_cache_full || native_observation.attack_target_unknown;
    if (scan.cursor == scan.count) {
        if (native_observation.detailed_sample)
            native_observation.summary.attack_scan_complete =
                !scan.incomplete && !contacts.incomplete && !native_observation.attack_sweep_uncertain;
        if (scan.active) evidence = SceneEvidence::active;
        else if (evidence == SceneEvidence::partial) evidence = SceneEvidence::clear;
        scan.cursor = 0;
        scan.active = scan.incomplete = false;
    }
    return evidence;
}

bool observe_hud_roster(std::uintptr_t base, const Response& job, const IncidentRoster& roster,
                        const SceneContacts& contacts, std::uint32_t now, int tier) {
    auto& hud = police_hud;
    if (tier >= 0) hud.actual_tier = tier;
    const auto scene_at = job.scene_position;
    const auto can_read_death = verified_death_readback.load(std::memory_order_relaxed);
    // 01BF27DD 把 04FD53C0 的时钟写入死亡时间字段。这个时钟独立于 GET_GAME_TIMER。
    const auto death_now = can_read_death ? checked_function<std::uint32_t (*)()>(base, death_clock.rva)() : 0;
    if (!hud.begin_sample(hud_case(job), now, death_now)) return false;

    // 菜单建案的前两级已核实为道路巡逻。较高级和外部警情按实际分类证据另行识别。
    const auto can_classify_regular = tier >= 0 && tier <= max_reinforcement_tier &&
        same_submission(last_submission, job) &&
        verified_police_group.load(std::memory_order_relaxed);
    bool positions_valid = true;
    for (unsigned i = 0; i < roster.count; ++i) {
        const auto& member = roster.members[i];
        const auto ped = member.ref;
        const auto& contact = contacts.officers[i];
        if (!contact.live) {
            hud.enroll(member);
            continue;
        }
        if (!contact.located) {
            positions_valid = false;
            hud.enroll(member);
            continue;
        }
        const auto on_scene = !contact.airborne && distance_squared(contact.position, scene_at) <= arrival_radius * arrival_radius;
        const auto existing = hud.find(member);
        auto kind = contact.vehicle_kind;
        if (kind == OfficerKind::unknown && can_classify_regular && (!existing || existing->kind == OfficerKind::unknown) &&
            regular_officer(base, ped)) kind = OfficerKind::regular;
        const auto previous_death = can_read_death && on_scene
            ? guarded_ammo_vm<std::uint32_t>(base, death_time, ped.a, ped.b) : 0;
        hud.observe_alive(member, kind, on_scene, contact.scene_engaged(), previous_death);
    }
    if (!can_read_death) return positions_valid;
    for (unsigned i = 0; i < hud.assigned; ++i) {
        const auto& officer = hud.officers[i];
        if (officer.dead || !officer.last_alive_on_scene || officer.last_live_sample == hud.sample) continue;
        const auto& member = officer.identity;
        const auto listed = roster.contains(member);
        if (!listed && (!hud.contiguous || officer.alive_scene_sample + 1 != hud.sample ||
            now - officer.last_alive_scene > observation_grace_ms)) continue;
        if (valid_ped(base, member.handle) != member.entity ||
            resolve_entity_ref(base, member.ref) != member.entity) continue;
        Position at{};
        const auto corpse_on_scene = read_position(member.entity, at) &&
            distance_squared(at, scene_at) <= arrival_radius * arrival_radius;
        const auto ped = member.ref;
        if (!corpse_on_scene || !guarded_ammo_vm<std::uint8_t>(base, entity_dead, ped.a, ped.b)) continue;
        const auto time = guarded_ammo_vm<std::uint32_t>(base, death_time, ped.a, ped.b);
        hud.observe_death(member, true, time, listed, corpse_on_scene);
    }
    return positions_valid;
}

Diagnostic dispatch_tier_confirmed(IncidentReceipt& receipt) {
    if (receipt.actual_tier_attempted == 1) return actual_dispatch_primed;
    if (receipt.actual_tier_attempted == casualty_response_tier) receipt.casualty_readback_confirmed = true;
    receipt.reinforced = true;
    return receipt.officer_loss ? actual_dispatch_after_loss : actual_dispatch_reinforced;
}

int verified_dispatch_threshold(std::uintptr_t base, const ActualDispatch& before, int tier) {
    const auto threshold = guarded_ammo_vm<std::int32_t>(base, wanted_threshold, tier);
    if (threshold <= before.score || guarded_ammo_vm<std::int32_t>(base, global_wanted_limit) < tier ||
        checked_function<std::int32_t (*)()>(base, global_score_limit.rva)() < threshold ||
        checked_function<std::int32_t (*)(std::int32_t)>(base, score_to_level.rva)(threshold) != tier) return 0;
    return threshold;
}

bool verify_batch_readback(std::uintptr_t base, const Response& job, int& tier) {
    if (!verified_actual_tier.load(std::memory_order_relaxed)) return false;
    const auto lookup = checked_function<std::uintptr_t (*)(std::int32_t)>(base, incident_from_id.rva);
    ActualDispatch actual{};
    const auto incident = lookup(job.incident);
    if (!read_actual_dispatch(incident, job, actual) || actual.score != batch.requested_score ||
        actual.tier != batch.requested_tier || read_incident_tier(base, job.incident, actual_tier_info_offset) != actual.tier ||
        lookup(job.incident) != incident) return false;
    tier = actual.tier;
    return true;
}

Diagnostic manual_result(ManualReason reason, Diagnostic diagnostic = idle) {
    last_manual_reason.store(reason, std::memory_order_relaxed);
    return diagnostic;
}

void begin_manual_receipt(std::uint32_t now, ManualReason reason = ManualReason::no_case) {
    manual_native_dispatch.begin(now);
    manual_result(reason);
}

ManualReason verify_dispatch_index(std::uintptr_t base, const Response& job) {
    const auto& suspect = job.suspect;
    if (!suspect.entity || suspect.ref.empty() || valid_ped(base, suspect.handle) != suspect.entity ||
        resolve_entity_ref(base, suspect.ref) != suspect.entity)
        return ManualReason::original_unavailable;
    const auto jurisdiction = jurisdiction_of(base, suspect.ref);
    if (!jurisdiction) return ManualReason::index_unverified;
    if (jurisdiction != job.jurisdiction) return ManualReason::case_changed;
    const auto found = lookup_incident(base, suspect.ref, job.jurisdiction);
    if (different_incident(found, job.incident)) return ManualReason::case_changed;
    return classify_incident(found, job.incident) == Association::matched ? ManualReason::none : ManualReason::index_unverified;
}

ManualReason recheck_dispatch_write(std::uintptr_t base, const Response& job, std::uintptr_t incident,
                                    ActualDispatch before, int player_score) {
    const auto indexed = verify_dispatch_index(base, job);
    if (indexed != ManualReason::none) return indexed;
    const auto lookup = checked_function<std::uintptr_t (*)(std::int32_t)>(base, incident_from_id.rva);
    ActualDispatch current{};
    if (lookup(job.incident) != incident || !read_actual_dispatch(incident, job, current) || !current.same(before) ||
        read_incident_tier(base, job.incident, actual_tier_info_offset) != current.tier) return ManualReason::slot_unverified;
    if (!same_resource_player(base, job.caller)) return ManualReason::caller_unavailable;
    if (wanted(base, job.caller) != 0 ||
        guarded_ammo_vm<std::int32_t>(base, wanted_score, job.caller.ped.a, job.caller.ped.b) != player_score)
        return ManualReason::wanted_unverified;
    return lookup(job.incident) == incident ? ManualReason::none : ManualReason::slot_unverified;
}

enum class ManualTargetKind { none, case_suspect, responder_attacker, current_attacker };

struct ManualTarget {
    Suspect suspect{};
    ManualTargetKind kind{};
};

constexpr bool prefer_manual_target(ManualTargetKind kind, float distance, ManualTargetKind previous, float nearest) {
    return kind > previous || (kind == previous && distance < nearest);
}

bool live_manual_suspect(std::uintptr_t base, const Suspect& suspect) {
    const auto ref = suspect.ref;
    return suspect.entity && suspect.handle && !ref.empty() && valid_ped(base, suspect.handle) == suspect.entity &&
        resolve_entity_ref(base, ref) == suspect.entity &&
        !guarded_ammo_vm<std::uint8_t>(base, is_player, ref.a, ref.b) &&
        !guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ref.a, ref.b, 0u) &&
        (!verified_police_group.load(std::memory_order_relaxed) || !regular_officer(base, ref));
}

bool attacks_manual_responders(std::uintptr_t base, const Response& job, const IncidentRoster& roster,
                               const SceneContacts& contacts, const Suspect& suspect) {
    const auto ref = suspect.ref;
    if (roster.contains({suspect.entity, ref, suspect.handle}) ||
        !guarded_ammo_vm<std::uint8_t>(base, in_combat, ref.a, ref.b, Cell{}, Cell{})) return false;
    const auto target = checked_target(base, ref, suspect.handle);
    if (!target) return false;
    const auto directed_at = [&](const OfficerIdentity& member, std::uintptr_t vehicle) {
        if (target != member.entity && (!vehicle || target != vehicle)) return false;
        if (member.entity == suspect.entity || valid_ped(base, member.handle) != member.entity ||
            resolve_entity_ref(base, member.ref) != member.entity ||
            guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, member.ref.a, member.ref.b, 0u))
            return false;
        if (target == member.entity)
            return guarded_ammo_vm<std::uint8_t>(base, in_combat, ref.a, ref.b, member.ref.a, member.ref.b) != 0;
        if (occupied_vehicle(base, member.ref) != target) return false;
        const auto enemy_vehicle = occupied_vehicle(base, ref);
        return enemy_vehicle ? enemy_vehicle != target :
            !guarded_ammo_vm<std::uint8_t>(base, in_vehicle, ref.a, ref.b, 0u, 0u, 0u);
    };
    for (unsigned i = 0; i < roster.count; ++i) {
        if (contacts.officers[i].live && directed_at(roster.members[i], contacts.officers[i].vehicle)) return true;
    }
    const auto& watch = native_observation;
    if (!watch.scene.same(hud_case(job))) return false;
    for (unsigned i = 0; i < watch.summary.tracked; ++i) {
        const auto& officer = watch.officers[i];
        if ((officer.frame.presence == observed::Presence::on_scene ||
             officer.frame.presence == observed::Presence::away) && directed_at(officer.identity, officer.vehicle))
            return true;
    }
    return false;
}

bool retained_manual_hostility(std::uintptr_t base, const Response& job) {
    const auto& watch = native_observation;
    if (!watch.scene.same(hud_case(job))) return false;
    const auto vehicle = occupied_vehicle(base, job.caller.ped);
    for (unsigned i = 0; i < watch.summary.tracked; ++i) {
        const auto& officer = watch.officers[i];
        const auto& identity = officer.identity;
        if (officer.frame.presence != observed::Presence::dead && officer.frame.presence != observed::Presence::gone &&
            attacking(base, job.caller, {identity.ref, identity.entity, identity.handle, {}}, vehicle)) return true;
    }
    return false;
}

ManualTarget find_manual_target(std::uintptr_t base, const Response& job, const IncidentRoster& roster,
                               const SceneContacts& contacts, Position caller_at, bool matched) {
    const auto vehicle = occupied_vehicle(base, job.caller.ped);
    bool pool_readable{};
    const auto attacker = find_suspect(base, job.caller, caller_at, vehicle, pool_readable);
    if (attacker.entity) return {attacker, ManualTargetKind::current_attacker};

    ManualTarget backup{};
    auto nearest = scan_radius * scan_radius;
    const auto consider = [&](Suspect candidate) {
        if (!live_manual_suspect(base, candidate) || !read_position(candidate.entity, candidate.position)) return;
        const auto distance = distance_squared(candidate.position, caller_at);
        if (distance > scan_radius * scan_radius) return;
        const auto targeting_player = attacking(base, job.caller, candidate, vehicle);
        if (!targeting_player && (backup.kind == ManualTargetKind::current_attacker ||
            !attacks_manual_responders(base, job, roster, contacts, candidate))) return;
        const auto kind = targeting_player ? ManualTargetKind::current_attacker : ManualTargetKind::responder_attacker;
        if (prefer_manual_target(kind, distance, backup.kind, nearest)) {
            backup = {candidate, kind};
            nearest = distance;
        }
    };
    for (unsigned i = 0; i < job.threat_count; ++i) consider(job.threats[i]);
    const auto& watch = native_observation;
    if (watch.scene.same(hud_case(job))) {
        for (unsigned i = 0; i < watch.known_attacker_count; ++i) consider(watch.known_attackers[i]);
    }
    if (backup.suspect.entity) return backup;

    auto original = job.suspect;
    if (matched && !job.suspect_ended && live_manual_suspect(base, original) &&
        read_position(original.entity, original.position) &&
        distance_squared(original.position, caller_at) <= scan_radius * scan_radius &&
        distance_squared(original.position, job.scene_position) <= scan_radius * scan_radius)
        return {original, ManualTargetKind::case_suspect};
    return {};
}

bool recheck_manual_target(std::uintptr_t base, const Response& job, const IncidentRoster& roster,
                           const SceneContacts& contacts, Position caller_at, ManualTarget& target) {
    auto& suspect = target.suspect;
    if (!live_manual_suspect(base, suspect) || !read_position(suspect.entity, suspect.position) ||
        distance_squared(suspect.position, caller_at) > scan_radius * scan_radius) return false;
    if (target.kind == ManualTargetKind::current_attacker)
        return attacking(base, job.caller, suspect, occupied_vehicle(base, job.caller.ped));
    if (target.kind == ManualTargetKind::responder_attacker)
        return attacks_manual_responders(base, job, roster, contacts, suspect);
    return target.kind == ManualTargetKind::case_suspect &&
        distance_squared(suspect.position, job.scene_position) <= scan_radius * scan_radius &&
        verify_dispatch_index(base, job) == ManualReason::none;
}

Diagnostic submit_manual_batch(std::uintptr_t base, const Response& job, const IncidentRoster& roster,
                               const SceneContacts& contacts, const Position* caller_at, bool matched) {
    if (job.writes_revoked || job.responders_hostile || dismissal.dispatch_stopped)
        return manual_result(ManualReason::writes_stopped);
    if (!base || verified_base.load(std::memory_order_acquire) != base)
        return manual_result(ManualReason::native_unavailable);
    if (!caller_at || !same_resource_player(base, job.caller))
        return manual_result(ManualReason::caller_unavailable);
    if (wanted(base, job.caller) != 0) return manual_result(ManualReason::wanted_unverified);
    if (!contacts.hostility.roster_verified && retained_manual_hostility(base, job))
        return manual_result(ManualReason::writes_stopped, responders_hostile);

    auto target = find_manual_target(base, job, roster, contacts, *caller_at, matched);
    Position current{};
    if (!same_resource_player(base, job.caller) || !read_position(job.caller.entity, current))
        return manual_result(ManualReason::caller_unavailable);
    if (!recheck_manual_target(base, job, roster, contacts, current, target))
        return manual_result(ManualReason::no_current_threat, no_current_attacker);
    if (wanted(base, job.caller) != 0) return manual_result(ManualReason::wanted_unverified);

    auto& receipt = manual_native_dispatch;
    if (!receipt.claim()) return manual_result(ManualReason::busy, same_frame);
    // 先记录已经进入调用；即使发生 SEH，后续监控也没有重发路径。
    last_manual_native_call.store(receipt.pack_call(), std::memory_order_release);
    __try {
        receipt.returned(request_road_response(base, target.suspect));
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return manual_result(ManualReason::native_call_fault, dispatch_fault);
    }
    last_manual_native_call.store(receipt.pack_call(), std::memory_order_release);
    return receipt.returned_id >= 0 ? manual_result(ManualReason::native_returned, dispatch_publishing) :
        manual_result(ManualReason::native_rejected, dispatch_rejected);
}

Diagnostic adjust_actual_dispatch(std::uintptr_t base, const Response& job, const Units& units,
                                   std::uint32_t now, bool explicit_top_up, bool roster_valid, bool fight_active,
                                   bool original_nearby) {
    auto& receipt = last_submission;
    if (!verified_actual_tier.load(std::memory_order_relaxed) || !confirmed_submission(receipt, job, now)) return idle;
    const auto readback = receipt.dispatch_readback_pending;
    const auto casualty_readback = readback && receipt.actual_tier_attempted == casualty_response_tier;
    if (casualty_readback && now - receipt.casualty_requested >= reinforcement_wait_ms) {
        receipt.dispatch_readback_pending = false;
        return actual_dispatch_unverified;
    }
    const auto casualty = next_casualty_tier(police_hud.actual_tier, police_hud.confirmed_dead,
        receipt.actual_tier_attempted, roster_valid && !explicit_top_up);
    if (!readback && !casualty && receipt.actual_tier_attempted >= max_reinforcement_tier) return idle;
    const bool automatic_due = !receipt.last_dispatch_check || now - receipt.last_dispatch_check >= dispatch_recheck_ms;
    if (casualty_readback && !automatic_due) return idle;
    const auto automatic = automatic_due && !explicit_top_up ? (casualty ? casualty :
        requested_actual_tier(receipt.actual_tier_attempted, receipt.officer_loss, units.count, now - receipt.published)) : 0;
    bool offer = !readback && job.crews.scene.valid() && !job.crews.full() && game_foreground();
    if ((!readback && !automatic && !offer) || !same_resource_player(base, job.caller) || wanted(base, job.caller) != 0)
        return idle;
    offer = offer && fight_active;
    if (!fight_active && !recent_officer_loss(receipt, now) && !casualty_readback) return idle;

    if ((!original_nearby && !fight_active && !casualty_readback) ||
        verify_dispatch_index(base, job) != ManualReason::none) return idle;
    const auto player_score = guarded_ammo_vm<std::int32_t>(base, wanted_score, job.caller.ped.a, job.caller.ped.b);
    if (player_score < 0) return idle;

    if (readback || automatic) receipt.last_dispatch_check = now;
    if (readback && !casualty_readback) receipt.dispatch_readback_pending = false;
    const auto lookup = checked_function<std::uintptr_t (*)(std::int32_t)>(base, incident_from_id.rva);
    const auto incident = lookup(job.incident);
    ActualDispatch before{};
    if (!read_actual_dispatch(incident, job, before) || before.tier > 5 ||
        read_incident_tier(base, job.incident, actual_tier_info_offset) != before.tier)
        return readback || automatic || explicit_top_up ? actual_dispatch_unverified : idle;
    native_observation.observe_verified_tier(hud_case(job), before.tier);
    if (roster_valid) police_hud.actual_tier = before.tier;
    if (casualty_readback) {
        if (matches_casualty_readback(receipt, before)) {
            receipt.dispatch_readback_pending = false;
            return dispatch_tier_confirmed(receipt);
        }
        if (before.tier > casualty_response_tier) receipt.dispatch_readback_pending = false;
        return actual_dispatch_unverified;
    }
    if (readback)
        return before.tier >= receipt.actual_tier_attempted ? dispatch_tier_confirmed(receipt) : actual_dispatch_unverified;
    const auto top_up_threshold = offer && before.tier < max_reinforcement_tier ?
        verified_dispatch_threshold(base, before, max_reinforcement_tier) : 0;
    const auto desired = choose_dispatch_tier(automatic, explicit_top_up, top_up_threshold > 0);
    if (!desired) {
        last_can_top_up.store(top_up_threshold > 0, std::memory_order_relaxed);
        return idle;
    }
    if (desired == casualty_response_tier && before.tier != max_reinforcement_tier)
        return actual_dispatch_unverified;
    if (before.tier >= desired) {
        receipt.actual_tier_attempted = desired;
        return desired == max_reinforcement_tier ? actual_dispatch_at_limit : idle;
    }
    const auto threshold = desired == max_reinforcement_tier && top_up_threshold > 0 ?
        top_up_threshold : verified_dispatch_threshold(base, before, desired);
    if (threshold <= 0) return actual_dispatch_unverified;
    if (recheck_dispatch_write(base, job, incident, before, player_score) != ManualReason::none)
        return actual_dispatch_unverified;

    // 使用原版建案时的分数更新入口。借用的警情指针仅在这次原生锁内使用。
    receipt.last_dispatch_check = now;
    receipt.actual_tier_attempted = desired;
    if (desired == casualty_response_tier) {
        receipt.casualty_requested = now;
        receipt.casualty_score_requested = threshold;
        receipt.assigned_at_casualty_request = police_hud.assigned;
        batch.begin(BatchSource::casualty, BatchPhase::awaiting_readback, now, police_hud.assigned, threshold, desired);
    }
    checked_function<void (*)(std::uintptr_t, std::int32_t)>(base, set_dispatch_score.rva)(incident, threshold);
    if (wanted(base, job.caller) != 0 ||
        guarded_ammo_vm<std::int32_t>(base, wanted_score, job.caller.ped.a, job.caller.ped.b) != player_score)
        return wanted_changed;
    ActualDispatch after{};
    if (lookup(job.incident) != incident || !read_actual_dispatch(incident, job, after) ||
        after.score != threshold || after.tier != desired ||
        read_incident_tier(base, job.incident, actual_tier_info_offset) != desired) {
        receipt.dispatch_readback_pending = true;
        return actual_dispatch_unverified;
    }
    native_observation.observe_verified_tier(hud_case(job), after.tier);
    if (roster_valid) police_hud.actual_tier = after.tier;
    if (desired == casualty_response_tier) batch.phase = BatchPhase::accepted;
    return dispatch_tier_confirmed(receipt);
}

constexpr HudPhase casualty_progress(unsigned deaths, int attempted, int actual, bool pending_readback,
                                     bool confirmed_readback, bool confirmed_living_join, std::uint32_t elapsed) {
    if (!deaths) return HudPhase::waiting;
    if (deaths > 1 || attempted < casualty_response_tier) return HudPhase::unconfirmed;
    if (!confirmed_readback && (!pending_readback || actual > casualty_response_tier)) return HudPhase::unconfirmed;
    if (confirmed_readback && confirmed_living_join) return HudPhase::waiting;
    return elapsed < reinforcement_wait_ms ? HudPhase::reinforcement : HudPhase::unconfirmed;
}

Diagnostic engage_responders(std::uintptr_t base, const Response& job, const Units& units, const IncidentRoster& roster,
                            const SceneContacts& contacts, std::uint32_t now, bool fight_active) {
    if (!confirmed_submission(last_submission, job, now) || !verified_combat_task.load(std::memory_order_relaxed) ||
        !same_resource_player(base, job.caller) || wanted(base, job.caller) != 0) return idle;

    const auto suspect = job.suspect.ref;
    if (jurisdiction_of(base, suspect) != job.jurisdiction ||
        classify_incident(lookup_incident(base, suspect, job.jurisdiction), job.incident) != Association::matched ||
        guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, suspect.a, suspect.b, 0u))
        return idle;
    Position suspect_at{}, player_at{};
    if (!read_position(job.suspect.entity, suspect_at) || !read_position(job.caller.entity, player_at) ||
        distance_squared(player_at, suspect_at) > scan_radius * scan_radius) return idle;
    const auto caller_car = occupied_vehicle(base, job.caller.ped);
    const auto score = guarded_ammo_vm<std::int32_t>(base, wanted_score, job.caller.ped.a, job.caller.ped.b);
    if (score < 0) return idle;
    Diagnostic outcome = idle;
    for (unsigned i = 0; i < units.count; ++i) {
        const auto& officer = units.patrols[i];
        if (!officer.on_scene ||
            distance_squared(officer.position, suspect_at) > arrival_radius * arrival_radius) continue;
        if (airborne_officer(officer, roster, contacts)) continue;
        if (officer.directed_at_suspect) {
            if (outcome == idle) outcome = engagement_observed;
            continue;
        }
        const auto ped = officer.ref;
        std::uintptr_t target{};
        if (valid_ped(base, officer.driver) != officer.entity || resolve_entity_ref(base, ped) != officer.entity ||
            !read_target(base, ped, officer.driver, target) || target == job.caller.entity ||
            (caller_car && target == caller_car) ||
            (target != job.suspect.entity &&
                guarded_ammo_vm<std::uint8_t>(base, in_combat, ped.a, ped.b, Cell{}, Cell{}))) continue;
        if (officer.seated) {
            if (!officer.stationary || std::abs(officer.position.z - suspect_at.z) > 6.0f ||
                !verified_vehicle_exit.load(std::memory_order_relaxed)) continue;
            const auto car = guarded_ammo_vm<GameRef>(base, current_vehicle, ped.a, ped.b, 0u);
            const auto vehicle = resolve_entity_ref(base, car);
            if (!vehicle || vehicle == caller_car || valid_entity(base, officer.vehicle, vehicle_kind) != vehicle) continue;
            const auto speed = guarded_ammo_vm<float>(base, entity_speed, car.a, car.b);
            if (!claim_disembark(last_submission, officer, speed)) continue;
            guarded_ammo_vm(base, leave_vehicle_task, ped.a, ped.b, 0, 0);
            outcome = disembark_ordered;
        } else {
            if (!fight_active || !claim_combat_order(last_submission, officer, now)) continue;
            // Gun Nut 用这组参数给指定角色安排主动战斗。
            guarded_ammo_vm(base, combat_task, ped.a, ped.b, suspect.a, suspect.b,
                128u, 0, -1, aggressive_response);
            outcome = engagement_ordered;
        }
        if (wanted(base, job.caller) != 0 ||
            guarded_ammo_vm<std::int32_t>(base, wanted_score, job.caller.ped.a, job.caller.ped.b) != score)
            return wanted_changed;
    }
    return outcome;
}

Result poll(std::uintptr_t base, std::uint32_t now, bool explicit_top_up, bool explicit_dismissal) {
    auto& job = response;
    if (!same_playable_player(base, job.caller)) {
        const auto current = current_resource_player(base);
        const bool different_player = current.entity && (current.token.player != job.caller.token.player ||
            current.token.handle != job.caller.token.handle);
        const auto caller = job.caller.ped;
        const bool caller_dead = valid_ped(base, job.caller.token.handle) == job.caller.entity &&
            resolve_entity_ref(base, caller) == job.caller.entity &&
            guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, caller.a, caller.b, 0u);
        if (explicit_top_up) manual_result(ManualReason::caller_unavailable);
        if ((different_player && same_playable_player(base, current)) || caller_dead)
            return diagnose(player_unavailable, clear_response(ready));
        if (explicit_dismissal && dismissal.phase != Dismissal::running) dismissal.phase = Dismissal::refused;
        return missing_observation(job, now, player_unavailable);
    }
    const auto level = wanted(base, job.caller);
    const auto elapsed = now - job.sampled;
    if (elapsed < sample_ms && !explicit_top_up && !explicit_dismissal) return job.phase;
    job.sampled = now;
    if (elapsed > observation_grace_ms) {
        job.sweep = {};
        job.previous_count = 0;
        job.lifetime.observe(now, job.started, SceneEvidence::unknown);
    }
    last_can_top_up.store(false, std::memory_order_relaxed);
    const auto ref = job.suspect.ref;
    bool retired = false;
    const auto suspect_live_identity = valid_ped(base, job.suspect.handle, &retired) == job.suspect.entity &&
        resolve_entity_ref(base, ref) == job.suspect.entity;
    job.suspect_ended = job.suspect_ended || retired || (suspect_live_identity &&
        guarded_ammo_vm<std::uint8_t>(base, waypoint_detail::dead_or_dying, ref.a, ref.b, 0u));
    Diagnostic binding = suspect_unreadable;
    bool matched = false;
    if (job.suspect_ended) binding = suspect_dead;
    else if (suspect_live_identity) {
        const auto jurisdiction = jurisdiction_of(base, ref);
        if (jurisdiction != job.jurisdiction) binding = jurisdiction ? jurisdiction_changed : incident_unverified;
        else {
            const auto found = lookup_incident(base, ref, job.jurisdiction);
            if (different_incident(found, job.incident)) binding = incident_replaced;
            else if (classify_incident(found, job.incident) != Association::matched) binding = incident_unverified;
            else {
                Position at{};
                if (read_position(job.suspect.entity, at)) {
                    job.suspect.position = at;
                    binding = idle;
                    matched = true;
                } else binding = invalid_scene;
            }
        }
    }

    Units units{};
    const auto units_valid = matched && inspect_units(base, job, units);
    bool approaching = false;
    std::uint32_t present{};
    for (unsigned i = 0; i < units.count; ++i) {
        auto& patrol = units.patrols[i];
        patrol.on_scene = confirm_on_scene({}, patrol, elapsed) ||
            officer_at_scene(job.arrived_officer, patrol.driver, patrol.position, job.suspect.position);
        for (unsigned j = 0; j < job.previous_count; ++j) {
            const auto& previous = job.previous[j];
            patrol.on_scene = patrol.on_scene || confirm_on_scene(previous, patrol, elapsed);
            patrol.stationary = patrol.stationary || stopped_at_scene(previous, patrol, elapsed);
            approaching = approaching || observe_patrol(accepted, previous, patrol, elapsed) == driving;
        }
    }
    IncidentRoster roster{};
    int actual_tier = -1;
    const auto same_case_roster = verified_incident_roster(base, job, roster, actual_tier);
    if (same_case_roster) remember_original_rides(base, job, units, roster);
    if (!same_case_roster) {
        roster = {};
        for (unsigned i = 0; i < units.count; ++i) {
            const auto& unit = units.patrols[i];
            roster.add({unit.entity, unit.ref, unit.driver});
        }
        for (unsigned i = 0; i < police_hud.assigned; ++i) {
            if (!police_hud.officers[i].dead) roster.add(police_hud.officers[i].identity);
        }
    }
    SceneContacts contacts{};
    sample_scene_officers(base, job, roster, contacts, same_case_roster);
    if (contacts.hostility.active()) {
        revoke_hostile_response(job);
        contacts.active = true;
    }
    contacts.hostility.blocked = job.responders_hostile;
    last_hostility.store(contacts.hostility.pack(), std::memory_order_relaxed);
    int verified_batch_tier = -1;
    if (batch.phase == BatchPhase::awaiting_readback && verify_batch_readback(base, job, verified_batch_tier)) {
        batch.phase = BatchPhase::accepted;
        if (batch.source == BatchSource::casualty) last_submission.dispatch_readback_pending = false;
        dispatch_tier_confirmed(last_submission);
    }
    const auto& rapid_receipt = rapid_response.receipt;
    if (same_case_roster && (rapid_response.case_open || rapid_receipt.running())) {
        const auto batch_readback = batch.serial == rapid_receipt.serial &&
            (batch.phase == BatchPhase::accepted || batch.phase == BatchPhase::assigned);
        observe_rapid_vehicles(base, roster, contacts, matched && batch_readback && !dismissal.dispatch_stopped);
    }
    const auto rappelling = same_case_roster && sample_air_progress(base, roster, contacts);
    for (unsigned i = 0; i < units.count; ++i) {
        auto& unit = units.patrols[i];
        if (airborne_officer(unit, roster, contacts)) unit.on_scene = false;
        if (unit.on_scene && !present) present = unit.driver;
    }
    rapid_response.finish_sample(same_case_roster && !contacts.incomplete, now,
        rapid_receipt.source == rapid::Source::manual ? reinforcement_wait_ms : response_timeout_ms);
    SceneReadback scene_counts{};
    Position caller_at{};
    const auto caller_located = read_position(job.caller.entity, caller_at);
    const auto original_nearby = caller_located && matched &&
        distance_squared(caller_at, job.suspect.position) <= scan_radius * scan_radius;
    begin_police_observation(base, job, roster, contacts, now, same_case_roster, actual_tier);
    native_observation.observe_verified_tier(hud_case(job), verified_batch_tier);
    refresh_observed_attackers(base, job);
    auto scene = scan_scene(base, job, roster, contacts, scene_counts, caller_located ? &caller_at : nullptr);
    finish_police_observation();
    const auto manual_dispatch = explicit_top_up ? submit_manual_batch(base, job, roster, contacts,
        caller_located ? &caller_at : nullptr, matched) : idle;
    if (explicit_top_up && !ammo_lock_usable()) return missing_observation(job, now, lock_unavailable);
    if (caller_located && direct_v12::active_scene_defense(base, job, caller_at)) scene = SceneEvidence::active;
    if (scene == SceneEvidence::clear && ((!suspect_live_identity && !job.suspect_ended) ||
        (!same_case_roster && !job.suspect_ended))) scene = SceneEvidence::unknown;
    last_scene_evidence.store(scene_counts.pack(scene), std::memory_order_relaxed);
    const auto previous_deaths = police_hud.confirmed_dead;
    const auto roster_valid = same_case_roster && observe_hud_roster(base, job, roster, contacts, now, actual_tier);
    const auto own_incident = same_submission(last_submission, job);
    // 尸体已通过独立核验，即使同批次另一名活警员位置缺测也保留该阵亡。
    if (own_incident) last_submission.remember_confirmed_loss(previous_deaths, police_hud.confirmed_dead, now);
    if (!present && roster_valid) {
        for (unsigned i = 0; i < police_hud.assigned && !present; ++i) {
            const auto& officer = police_hud.officers[i];
            if (!officer.dead && officer.last_live_sample == police_hud.sample && officer.on_scene)
                present = officer.identity.handle;
        }
    }
    const auto assigned = units.count || (roster_valid && police_hud.assigned);
    const auto finished = job.lifetime.observe(now, job.started, scene,
        assigned, approaching || batch.running() || rapid_receipt.running() || rappelling);
    if (finished != idle && !explicit_dismissal && !dismissal.dispatch_stopped)
        return finish_observation(job, finished);

    if (job.responders_hostile && explicit_dismissal && dismissal.phase != Dismissal::running)
        dismissal.phase = Dismissal::refused;
    if (!job.responders_hostile && (explicit_dismissal || dismissal.phase == Dismissal::running)) {
        const auto owner = same_submission(last_submission, job) && same_resource_player(base, job.caller);
        const auto rights = dismissal_rights(same_case_roster, owner, matched, confirmed_submission(last_submission, job, now),
            level == 0 && !job.writes_revoked);
        if (explicit_dismissal) begin_dismissal(base, job, roster, contacts, now, rights.issue_orders);
        advance_dismissal(base, roster, now, rights.read_owned, rights.issue_orders);
    }
    if (dismissal.phase == Dismissal::departed) return finish_observation(job, dismissal_observed);
    if (dismissal.dispatch_stopped) rapid_response.receipt.finish();

    last_unit_counts.store(unit_counts(units), std::memory_order_relaxed);
    observe_crews(base, job, units, elapsed);
    // 直接对原嫌疑人的任务额外要求嫌疑人索引名单。
    const auto authority = units_valid && level == 0 && !dismissal.dispatch_stopped && !job.writes_revoked;
    batch.observe(police_hud, now, roster_valid);
    const auto rapid_manual_running = rapid_receipt.running() && rapid_receipt.source == rapid::Source::manual;
    const auto automatic_allowed = (!batch.running() || batch.source == BatchSource::initial) && !rapid_manual_running;
    const auto priority = authority && automatic_allowed && !explicit_top_up ? prepare_response_tier(base, job, now) : idle;
    if (priority == wanted_changed) {
        job.writes_revoked = true;
        return missing_observation(job, now, priority);
    }
    const auto may_adjust = authority && priority == idle;
    const auto fight_active = may_adjust && (still_in_this_fight(base, job, units, roster_valid) ||
        attacking(base, job.caller, job.suspect, occupied_vehicle(base, job.caller.ped)));
    // 当前现场的威胁可以续用原案调度。索降与战斗仍依赖原嫌疑人和原有任务权限。
    const auto dispatch_fight = current_dispatch_fight(fight_active, original_nearby, contacts.dispatch_threat);
    const auto dispatch_authority = matched && same_case_roster && level == 0 && !dismissal.dispatch_stopped &&
        !job.writes_revoked && priority == idle;
    const auto reinforcement = explicit_top_up ? manual_dispatch : (dispatch_authority && automatic_allowed
        ? adjust_actual_dispatch(base, job, units, now, false, roster_valid, dispatch_fight, original_nearby) : idle);
    if (reinforcement == wanted_changed) {
        job.writes_revoked = true;
        return missing_observation(job, now, reinforcement);
    }
    if (roster_valid && fight_active && order_rappelling(base, job, roster, contacts, now) == wanted_changed) {
        job.writes_revoked = true;
        return missing_observation(job, now, wanted_changed);
    }
    if (present) job.phase = arrived;
    else if (approaching || (job.phase == driving && units.count)) job.phase = driving;
    else if (roster_valid || units_valid) job.phase = accepted;
    if (roster_valid && !contacts.incomplete) {
        const auto progress = casualty_progress(police_hud.confirmed_dead, own_incident ? last_submission.actual_tier_attempted : 0,
            police_hud.actual_tier, own_incident && last_submission.dispatch_readback_pending,
            own_incident && last_submission.casualty_readback_confirmed,
            own_incident && police_hud.has_living_join_since(last_submission.assigned_at_casualty_request),
            now - last_submission.casualty_requested);
        police_hud.finish_sample(police_hud.actual_tier, progress == HudPhase::reinforcement ||
            (batch.running() && batch.source == BatchSource::manual),
            progress == HudPhase::unconfirmed, job.phase == driving, scene == SceneEvidence::active,
            rappelling);
    } else {
        police_hud.interrupt(scene == SceneEvidence::active);
    }
    std::memcpy(job.previous, units.patrols, sizeof(job.previous));
    job.previous_count = units.count;
    if (job.responders_hostile) return diagnose(responders_hostile, job.phase);
    if (present) {
        job.arrived_officer = present;
        const auto engagement = may_adjust ? engage_responders(base, job, units, roster, contacts, now, fight_active) : idle;
        if (engagement == wanted_changed) {
            job.writes_revoked = true;
            return missing_observation(job, now, engagement);
        }
        if (reinforcement != idle) return diagnose(reinforcement, arrived);
        if (priority != idle) return diagnose(priority, arrived);
        if (scene == SceneEvidence::active && !fight_active) return diagnose(scene_threat_observed, arrived);
        return diagnose(engagement == idle ? officer_present : engagement, arrived);
    }
    job.arrived_officer = 0;
    if (reinforcement != idle) return diagnose(reinforcement, job.phase);
    if (priority != idle) return diagnose(priority, job.phase);
    if (scene == SceneEvidence::active) return diagnose(scene_threat_observed, job.phase);
    if (binding != idle) return diagnose(binding, job.phase);
    if (level != 0) return diagnose(wanted_not_zero, job.phase);
    if (!units_valid && !roster_valid) return diagnose(units_unreadable, job.phase);
    if (job.phase == driving) return diagnose(patrol_driving, driving);
    return diagnose(assigned ? responders_assigned : waiting_for_responders, accepted);
}

bool supports(std::uintptr_t base) {
    if (!base) return false;
    if (verified_base.load(std::memory_order_acquire) == base) return true;
    std::uint32_t displacement = 0;
    if (!checked_build(base) || !ammo_tls_offset(base, vm_lock_enter.digest, displacement) ||
        !supported(base, {wanted_level, wanted_score, current_target, current_target_worker, target_component, in_combat, is_player,
        law_jurisdiction, incident_for_ped, report_crime, response_for_coords, suspect_responders,
        create_itemset, destroy_itemset, itemset_valid, itemset_size, indexed_item, entity_from_item,
        game_timer, frame_count, vm_lock_leave, script_id, network_script, entity_exists,
        entity_from_ref, wardrobe_v22::make_ref, local_player_index, local_player_playing,
        waypoint_detail::switching_player, waypoint_detail::dead_or_dying, in_vehicle, current_vehicle,
        person_in_seat, is_car_model})) return false;
    verified_combat_task.store(supported(base, {combat_task, combat_task_worker}), std::memory_order_relaxed);
    verified_ped_shooting.store(supported(base, {ped_shooting, ped_shooting_worker}), std::memory_order_relaxed);
    verified_combat_observation.store(supported(base, {drive_status, script_task_status_worker}),
        std::memory_order_relaxed);
    verified_incident_tier.store(supported(base, {raise_incident_tier, raise_incident_tier_worker,
        raise_incident_tier_impl, incident_info, incident_info_worker, incident_info_copy}), std::memory_order_relaxed);
    verified_actual_tier.store(supported(base, {incident_from_id, set_dispatch_score, dispatch_stage_changed,
        refresh_dispatch_tuning, wanted_threshold, global_wanted_limit, global_score_limit, score_to_level,
        incident_info, incident_info_worker, incident_info_copy}), std::memory_order_relaxed);
    verified_vehicle_exit.store(supported(base, {leave_vehicle_task, leave_vehicle_worker,
        entity_speed, entity_speed_worker}), std::memory_order_relaxed);
    verified_rappel.store(supported(base, {rappel_task, rappel_task_worker, rappel_task_constructor, drive_status,
        script_task_status_worker, entity_ground_height, entity_ground_height_worker, entity_upright, entity_upright_worker,
        entity_in_air, entity_in_air_worker,
        entity_speed, entity_speed_worker}), std::memory_order_relaxed);
    verified_fleeing.store(supported(base, {is_fleeing, is_fleeing_worker}), std::memory_order_relaxed);
    const auto crew_observation = supported(base, {model_seats, model_seats_impl, crew_armed, crew_armed_worker,
        crew_relationship_group, crew_relationship_group_worker, entity_speed, entity_speed_worker,
        drive_node});
    verified_crew_observation.store(crew_observation, std::memory_order_relaxed);
    verified_hud_roster.store(supported(base, {incident_responders, incident_responders_worker, roster_item_valid,
        roster_ped_from_item, incident_from_id, incident_info, incident_info_worker, incident_info_copy}),
        std::memory_order_relaxed);
    verified_death_readback.store(supported(base, {death_time, death_time_worker, death_time_component,
        death_clock, entity_dead}), std::memory_order_relaxed);
    verified_police_group.store(supported(base, {crew_relationship_group, crew_relationship_group_worker}),
        std::memory_order_relaxed);
    verified_tls_displacement.store(displacement, std::memory_order_relaxed);
    verified_base.store(base, std::memory_order_release);
    return true;
}

Result step_locked(std::uintptr_t base, Request request, rapid::Tier rapid_tier = rapid::Tier::legacy) {
    if (request == Request::withdraw) {
        stop_late_observation();
        last_submission = {};
        last_unit_counts.store(0, std::memory_order_relaxed);
        return diagnose(response_withdrawn, clear_response(ready));
    }
    const auto now = guarded_ammo_vm<std::uint32_t>(base, game_timer);
    if (request == Request::top_up) {
        const auto frame = guarded_ammo_vm<std::uint32_t>(base, frame_count);
        if (!manual_native_dispatch.begin_frame(frame, now))
            return diagnose(same_frame, response.stage == RequestStage::observing ? response.phase : verifying);
        manual_result(response.stage == RequestStage::observing ? ManualReason::native_unavailable :
            dismissal.dispatch_stopped ? ManualReason::writes_stopped : ManualReason::no_case);
    }
    if (response.stage == RequestStage::idle && dismissal.phase == Dismissal::running) {
        observe_detached_dismissal(base, now);
        return diagnose(idle, ready);
    }
    if (response.stage == RequestStage::idle && request == Request::monitor && late_until)
        return observe_late_hostility(base);
    if (response.stage != RequestStage::idle) {
        if (request == Request::top_up && response.stage != RequestStage::observing) {
            return verifying;
        }
        if (request == Request::dismiss && response.stage != RequestStage::observing) {
            dismissal.phase = Dismissal::refused;
            return verifying;
        }
        const auto status = response.stage == RequestStage::observing ?
            poll(base, now, request == Request::top_up, request == Request::dismiss) :
            advance_publication(base, now, guarded_ammo_vm<std::uint32_t>(base, frame_count));
        return may_start(request, response.stage) ? retry : status;
    }
    if (!may_start(request, response.stage)) return diagnose(idle, ready);
    const auto actor = current_resource_player(base);
    if (!same_resource_player(base, actor)) return diagnose(player_unavailable, retry);
    const auto frame = guarded_ammo_vm<std::uint32_t>(base, frame_count);
    if (has_request_frame && last_request_frame == frame) return diagnose(same_frame, retry);
    const auto result = start(base, actor, now, frame, rapid_tier);
    if (result != retry) {
        has_request_frame = true;
        last_request_frame = frame;
    }
    return result;
}
}  // namespace police_v24

#define MANDYMENU_POLICE_DIRECT_NATIVE
#include "gameplay_police_direct_v12.hpp"
#undef MANDYMENU_POLICE_DIRECT_NATIVE

extern "C" int mandy_v24_police_supported(std::uintptr_t base) noexcept {
    using namespace police_v24;
    if (direct_v12::enabled() ? direct_v12::supports(base) : supports(base)) return diagnose(idle, police_v24::ready);
    diagnose(interface_unavailable, unsupported);
    return 0;
}

extern "C" int mandy_v24_police_diagnostics() noexcept {
    return police_v24::last_diagnostic.load(std::memory_order_relaxed);
}

extern "C" std::uint32_t mandy_v24_police_unit_counts() noexcept {
    return police_v24::last_unit_counts.load(std::memory_order_relaxed);
}

extern "C" std::uint32_t mandy_v261_police_crew_counts() noexcept {
    return police_v24::last_crew_counts.load(std::memory_order_relaxed);
}

extern "C" std::uint64_t mandy_v262_police_hud() noexcept {
    return police_v24::last_police_hud.load(std::memory_order_acquire);
}

extern "C" int mandy_v273_police_observation(police_observation::Summary* out) noexcept {
    const auto& summary = police_v24::native_observation.summary;
    if (!out || summary.status == police_observation::Case::none) return 0;
    *out = summary;
    return 1;
}

extern "C" int mandy_v273_police_officer(unsigned index, police_observation::OfficerFrame* out) noexcept {
    const auto& watch = police_v24::native_observation;
    if (!out || index >= watch.summary.tracked || watch.summary.status == police_observation::Case::suspended ||
        !watch.officers[index].frame.officer_id) return 0;
    *out = watch.officers[index].frame;
    return 1;
}

// 由同一个 Rust 队列互斥量串行保护，独立于警情写入租期。
extern "C" void mandy_v273_police_shots(std::uintptr_t base) noexcept {
    using namespace police_v24;
    if (!verified_ped_shooting.load(std::memory_order_relaxed) ||
        native_observation.summary.status != observed::Case::active || !native_observation.summary.tracked ||
        response.stage != RequestStage::observing || verified_base.load(std::memory_order_acquire) != base ||
        script.base != base || script.disabled || !ammo_lock_usable()) return;
    ULONG_PTR low = 0, high = 0;
    GetCurrentThreadStackLimits(&low, &high);
    const auto stack = reinterpret_cast<std::uintptr_t>(&low);
    if (stack < low || stack >= high || stack - low < 24576) return;
    __try {
        if (ammo_thread_id() == UINT32_MAX || !gameplay_unpaused(base)) return;
        with_ammo_lock(base, [&] { sample_observed_shots(base); });
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        for (unsigned i = 0; i < native_observation.summary.tracked; ++i)
            native_observation.officers[i].shots.readable = false;
    }
}

extern "C" std::uint64_t mandy_v271_police_scene_evidence() noexcept {
    return police_v24::last_scene_evidence.load(std::memory_order_relaxed);
}

extern "C" std::uint64_t mandy_v271_police_hostility() noexcept {
    return police_v24::last_hostility.load(std::memory_order_relaxed);
}

extern "C" std::uint64_t mandy_v271_police_batch() noexcept {
    return police_v24::last_batch.load(std::memory_order_acquire);
}

extern "C" std::uint64_t mandy_v3_manual_native_batch() noexcept {
    return police_v24::last_manual_native_batch.load(std::memory_order_acquire);
}

extern "C" std::uint64_t mandy_v3_manual_native_receipt() noexcept {
    return police_v24::last_manual_native_call.load(std::memory_order_acquire);
}

extern "C" std::uint64_t mandy_v271_police_rapid_batch() noexcept {
    return police_v24::last_rapid_batch.load(std::memory_order_acquire);
}

extern "C" std::uint64_t mandy_v12_police_direct_progress() noexcept {
    return police_v24::direct_v12::last_progress.load(std::memory_order_acquire);
}

extern "C" int mandy_v12_police_direct_supported(std::uintptr_t base) noexcept {
    using namespace police_v24;
    return direct_v12::hybrid_enabled() && direct_v12::supports(base);
}

extern "C" std::uint64_t mandy_v12_police_hybrid_case_token() noexcept {
    return police_v24::direct_v12::hybrid_case_token.load(std::memory_order_acquire);
}

extern "C" int mandy_v12_police_hybrid_case_ready() noexcept {
    return police_v24::direct_v12::hybrid_case_ready.load(std::memory_order_acquire);
}

extern "C" std::uint64_t mandy_v12_police_direct_hud() noexcept {
    return police_v24::direct_v12::last_police_hud.load(std::memory_order_acquire);
}

extern "C" int mandy_v12_police_direct_diagnostics() noexcept {
    return police_v24::direct_v12::last_diagnostic.load(std::memory_order_relaxed);
}

extern "C" int mandy_v12_police_direct_manual_reason() noexcept {
    return static_cast<int>(police_v24::direct_v12::last_manual_reason.load(std::memory_order_relaxed));
}

extern "C" std::uint64_t mandy_v12_police_direct_batch() noexcept {
    return police_v24::direct_v12::last_batch.load(std::memory_order_acquire);
}

extern "C" std::uint64_t mandy_v12_police_direct_rapid_batch() noexcept {
    return police_v24::direct_v12::last_rapid_batch.load(std::memory_order_acquire);
}

extern "C" std::uint32_t mandy_v12_police_direct_unit_counts() noexcept {
    return police_v24::direct_v12::last_unit_counts.load(std::memory_order_relaxed);
}

extern "C" std::uint32_t mandy_v12_police_direct_crew_counts() noexcept {
    return police_v24::direct_v12::last_crew_counts.load(std::memory_order_relaxed);
}

extern "C" std::uint64_t mandy_v12_police_direct_dismiss() noexcept {
    return police_v24::direct_v12::last_dismissal.load(std::memory_order_acquire);
}

extern "C" int mandy_v12_police_direct_can_top_up() noexcept {
    return police_v24::direct_v12::last_can_top_up.load(std::memory_order_relaxed) && game_foreground();
}

extern "C" int mandy_v271_police_manual_reason() noexcept {
    return static_cast<int>(police_v24::last_manual_reason.load(std::memory_order_relaxed));
}

extern "C" std::uint64_t mandy_v271_police_dismiss() noexcept {
    return police_v24::last_dismissal.load(std::memory_order_acquire);
}

extern "C" int mandy_v261_police_can_top_up() noexcept {
    return police_v24::last_can_top_up.load(std::memory_order_relaxed) && game_foreground() ? 1 : 0;
}

static int police_step(std::uintptr_t base, int request, police_v24::rapid::Tier rapid_tier) noexcept {
    using namespace police_v24;
    if (direct_v12::enabled()) {
        if (request < 0 || request > static_cast<int>(Request::dismiss)) return diagnose(interface_unavailable, unsupported);
        const auto result = direct_v12::entry(base, static_cast<Request>(request), rapid_tier);
        direct_v12::publish_experiment();
        return result;
    }
    const auto publish = [](Result result) {
        if (response.stage != RequestStage::observing) {
            direct_v12::hybrid_case_ready.store(false, std::memory_order_release);
            direct_v12::hybrid_case_token.store(0, std::memory_order_release);
        }
        last_police_hud.store(police_hud.pack(), std::memory_order_release);
        last_batch.store(batch.pack(), std::memory_order_release);
        last_manual_native_batch.store(manual_native_dispatch.outcome.pack(), std::memory_order_release);
        last_rapid_batch.store(rapid_response.receipt.pack(), std::memory_order_release);
        last_dismissal.store(dismissal.pack(), std::memory_order_release);
        return result;
    };
    const auto unavailable_top_up = [](Diagnostic diagnostic, Result result) {
        last_can_top_up.store(false, std::memory_order_relaxed);
        return diagnose(diagnostic, result);
    };
    if (!supports(base) || request < 0 || request > static_cast<int>(Request::dismiss)) {
        last_police_hud.store(0, std::memory_order_release);
        return unavailable_top_up(interface_unavailable, unsupported);
    }
    const auto command = static_cast<Request>(request);
    if (script.base != base) {
        last_police_hud.store(0, std::memory_order_release);
        return unavailable_top_up(binding_pending, retry);
    }
    if (script.ammo_tls_displacement != verified_tls_displacement.load(std::memory_order_relaxed)) {
        last_police_hud.store(0, std::memory_order_release);
        return unavailable_top_up(interface_unavailable, unsupported);
    }
    if (script.disabled || !ammo_lock_usable()) {
        if (command == Request::withdraw) return publish(step_locked(base, command));
        if (response.stage == RequestStage::observing) {
            if (command == Request::top_up)
                begin_manual_receipt(response.sampled, ManualReason::native_unavailable);
            if (command == Request::dismiss && dismissal.phase != Dismissal::running) dismissal.phase = Dismissal::refused;
            return publish(missing_observation(response, response.sampled, lock_unavailable));
        }
        stop_late_observation();
        return publish(diagnose(lock_unavailable, clear_response(uncertain)));
    }
    if (response_base != base) {
        response_base = base;
        stop_late_observation();
        response = {};
        police_hud.clear();
        native_observation.end_sample(observed::Case::closed);
        last_submission = {};
        batch = {};
        manual_native_dispatch.frame_valid = false;
        rapid_response = {};
        dismissal = {};
        last_unit_counts.store(0, std::memory_order_relaxed);
        last_scene_evidence.store(0, std::memory_order_relaxed);
        last_hostility.store(0, std::memory_order_relaxed);
        last_manual_reason.store(ManualReason::none, std::memory_order_relaxed);
        last_crew_counts.store(police_crews_v261::unavailable, std::memory_order_relaxed);
        last_can_top_up.store(false, std::memory_order_relaxed);
        has_request_frame = false;
        report_unconfirmed = false;
    }
    if (response.stage == RequestStage::idle && dismissal.phase != Dismissal::running &&
        !(command == Request::monitor && late_until) &&
        !may_start(command, response.stage) && command != Request::withdraw) {
        if (command == Request::top_up) begin_manual_receipt(0);
        if (command == Request::dismiss) dismissal.phase = Dismissal::refused;
        return publish(unavailable_top_up(idle, police_v24::ready));
    }
    ULONG_PTR low = 0, high = 0;
    GetCurrentThreadStackLimits(&low, &high);
    const auto stack = reinterpret_cast<std::uintptr_t>(&low);
    if (stack < low || stack >= high || stack - low < 24576) return unavailable_top_up(stack_unavailable, retry);
    __try {
        if (ammo_thread_id() == UINT32_MAX) return unavailable_top_up(wrong_thread, retry);
        if (command != Request::withdraw) {
            if (!gameplay_unpaused(base)) return unavailable_top_up(gameplay_paused_or_unreadable, retry);
            if (request && !game_foreground()) return unavailable_top_up(gameplay_unfocused, retry);
        }
        const auto result = with_ammo_lock(base, [&] {
            if (command != Request::withdraw) {
                auto script_block = idle;
                if (guarded_ammo_vm<int>(base, script_id) <= 0) script_block = script_context_missing;
                else if (guarded_ammo_vm<std::uint8_t>(base, network_script)) script_block = script_context_network;
                if (script_block != idle) {
                    direct_v12::hybrid_case_ready.store(false, std::memory_order_release);
                    return handle_script_block(script_block, GetTickCount64());
                }
                response.script_context_deadline = 0;
                const auto previous = last_diagnostic.load(std::memory_order_relaxed);
                if (previous >= gameplay_paused_or_unreadable && previous <= script_context_lost)
                    last_diagnostic.store(idle, std::memory_order_relaxed);
            }
            const auto step = step_locked(base, command, rapid_tier);
            direct_v12::publish_native_case(base);
            return step;
        });
        if (!ammo_lock_usable() && response.stage == RequestStage::observing)
            return publish(missing_observation(response, response.sampled, lock_unavailable));
        return publish(ammo_lock_usable() ? result : diagnose(lock_unavailable, clear_response(uncertain)));
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        const auto stage = response.stage;
        const auto why = !ammo_lock_usable() ? lock_unavailable :
            stage == RequestStage::after_report ? report_fault :
            stage == RequestStage::after_dispatch ? dispatch_fault :
            stage == RequestStage::observing ? observation_fault : native_fault;
        if (stage == RequestStage::observing) return publish(missing_observation(response, response.sampled, why));
        stop_late_observation();
        return publish(diagnose(why, clear_response(uncertain)));
    }
}

extern "C" int mandy_v24_police_step(std::uintptr_t base, int request) noexcept {
    return police_step(base, request, police_v24::rapid::Tier::legacy);
}

extern "C" int mandy_v271_police_step_tier(std::uintptr_t base, int request, int tier) noexcept {
    using namespace police_v24;
    if (tier < static_cast<int>(rapid::Tier::first) || tier > static_cast<int>(rapid::Tier::third) ||
        (request != static_cast<int>(Request::start) && request != static_cast<int>(Request::top_up))) return unsupported;
    return police_step(base, request, static_cast<rapid::Tier>(tier));
}

extern "C" int mandy_v12_police_hybrid_step(std::uintptr_t base, int request, int tier) noexcept {
    using namespace police_v24;
    if (!direct_v12::hybrid_enabled() || !police_direct_v12::hybrid_command(request, tier))
        return unsupported;
    return direct_v12::entry(base, static_cast<Request>(request), rapid::Tier::first, true);
}

extern "C" int mandy_v24_police_test() noexcept {
    using namespace police_v24;
    {
        Response active{};
        active.incident = 12;
        active.jurisdiction = 7;
        active.suspect.ref = {31, 32};
        active.caller.token = {100, 11};
        last_submission = {12, 7, 500, {31, 32}, {100, 11}};
        manual_native_dispatch.begin(500 + dispatch_write_timeout_ms);
        submit_manual_batch(0, active, {}, {}, nullptr, false);
        const auto reason = last_manual_reason.load(std::memory_order_relaxed);
        const auto attempted = manual_native_dispatch.calls;
        manual_native_dispatch = {};
        last_submission = {};
        if (reason != ManualReason::native_unavailable || attempted != 0) return __LINE__;
    }
    {
        ManualNativeDispatch manual{};
        if (manual.pack_call() != UINT32_MAX || manual.claim() ||
            !manual.begin_frame(11, 500) || manual.begin_frame(11, 501) || !manual.claim() ||
            manual.claim() || manual.pack_call() != 0x1FFFFFFFFull ||
            manual.outcome.phase != BatchPhase::unconfirmed) return __LINE__;
        // 负返回和异常都保留一次调用证据，监控没有重发点。
        manual.returned(-1);
        if (manual.outcome.phase != BatchPhase::unconfirmed || manual.claim() ||
            !manual.begin_frame(12, 501) || !manual.claim() || manual.outcome.serial != 2) return __LINE__;
        manual.returned(42);
        if (manual.pack_call() != 0x20000002Aull || manual.outcome.phase != BatchPhase::accepted ||
            manual.outcome.total || manual.outcome.regular || manual.outcome.armored || manual.outcome.air ||
            manual.claim() || !manual.begin_frame(13, 502) || !manual.claim() ||
            manual.pack_call() != 0x3FFFFFFFFull || manual.outcome.serial != 3 ||
            manual.outcome.phase != BatchPhase::unconfirmed) return __LINE__;
    }
    {
        const OfficerIdentity first{300, {41, 42}, 23};
        const OfficerIdentity recycled{300, {41, 43}, 24};
        const HudCase active{12, 7, {100, 11}, {200, {31, 32}, 21}};
        auto other = active;
        ++other.caller.handle;
        // 在写入租期结束及名单失效后，仍可核验同一代实体的死亡。
        auto& watch = native_observation;
        watch.open(active);
        observed::sample(watch.summary, 119600, 2, true, true);
        watch.observe_verified_tier(other, 5);
        watch.observe_verified_tier(active, 3);
        if (watch.summary.native_tier != 3 || watch.summary.peak_tier != 3) return __LINE__;
        observed::sample(watch.summary, 120000, 0, true, true);
        if (watch.summary.native_tier != 0 || watch.summary.peak_tier != 3) return __LINE__;
        auto& original = *watch.enroll(first);
        original.frame.presence = observed::Presence::away;
        watch.detailed_sample = true;
        if (!observation_has_living_officer()) return __LINE__;
        original.frame.presence = observed::Presence::gone;
        if (observation_has_living_officer()) return __LINE__;
        // 候选扫描完整时，名单外的保留警员身份失读也不能发布「被攻击 0」。
        original.frame.presence = observed::Presence::unknown;
        watch.summary.attack_scan_complete = 1;
        finish_police_observation();
        if (watch.detailed_sample || watch.summary.presence_unknown != 1 ||
            watch.summary.attack_scan_complete || watch.summary.under_attack) return __LINE__;
        original.frame.presence = observed::Presence::gone;
        original.lifetime.alive(observed::Presence::on_scene, true, 9000, 0);
        auto& replacement = *watch.enroll(recycled);
        auto& away = *watch.enroll({500, {51, 52}, 25});
        away.lifetime.alive(observed::Presence::on_scene, true, 9000, 0);
        away.lifetime.alive(observed::Presence::away, true, 9300, 0);
        watch.end_sample(observed::Case::suspended);
        observed::sample(watch.summary, 122000, -1, false, false);
        if (watch.enroll(first) != &original || replacement.lifetime.death(true, 11000, 10900) ||
            away.lifetime.death(true, 11000, 10900) || original.lifetime.death(false, 11000, 10900) ||
            original.lifetime.death(true, 11000, 8900) || original.lifetime.death(true, 11000, 11200) ||
            !original.lifetime.death(true, 11000, 10900) || original.lifetime.death(true, 11000, 10900))
                return __LINE__;
        if (watch.summary.native_tier != -1 || watch.summary.peak_tier != 3 || watch.summary.write_window_active)
            return __LINE__;

        observed::sample(watch.summary, 124000, 1, false, false);
        observed::OfficerFrame firing{}, unknown{};
        firing.presence = unknown.presence = observed::Presence::on_scene;
        firing.mark_attack({100, observed::Target::vehicle});
        firing.mark_attack({100, observed::Target::vehicle});
        unknown.mark_attack({101, observed::Target::ped});
        original.shots.record(122100, true);
        original.shots.record(123900, false);
        original.shots.observe(watch.summary.game_ms, firing);
        observed::aggregate(watch.summary, firing);
        observed::aggregate(watch.summary, unknown);
        if (firing.attacker_count != 1 || firing.fire != observed::Fire::recent || firing.fire_age_ms != 1900 ||
            firing.fire_sample_age_ms != 100 || watch.summary.active_firing != 1 || watch.summary.under_attack != 2 ||
            watch.summary.fire_unknown != 1 || watch.summary.on_scene != 2 || watch.summary.presence_unknown ||
            watch.summary.shot_samples != 2 || watch.summary.shot_max_interval_ms != 1800 ||
            watch.summary.native_tier != 1 || watch.summary.peak_tier != 3)
            return __LINE__;
        firing = {};
        firing.presence = observed::Presence::away;
        original.shots.observe(124100, firing);
        if (firing.fire != observed::Fire::not_observed || firing.fire_age_ms != observed::unknown_age)
            return __LINE__;
        observed::Summary coverage{};
        observed::aggregate(coverage, firing);
        if (coverage.active_firing || coverage.fire_unknown != 1) return __LINE__;
        observed::Shots steady{};
        for (std::uint32_t at = 122100; at <= 124100; at += 100) steady.record(at, false);
        observed::OfficerFrame quiet{};
        quiet.presence = observed::Presence::on_scene;
        steady.observe(124100, quiet);
        coverage = {};
        observed::aggregate(coverage, quiet);
        if (coverage.active_firing || coverage.fire_unknown) return __LINE__;
        observed::Shots sparse{};
        for (std::uint32_t at = 122100; at <= 124100; at += 400) sparse.record(at, false);
        quiet = {};
        quiet.presence = observed::Presence::on_scene;
        sparse.observe(124100, quiet);
        coverage = {};
        observed::aggregate(coverage, quiet);
        if (coverage.active_firing || coverage.fire_unknown != 1 || quiet.fire_window_covered) return __LINE__;

        observed::Shots boundary{};
        for (std::uint32_t at = 122100; at <= 124100; at += 250) boundary.record(at, false);
        quiet = {};
        quiet.presence = observed::Presence::on_scene;
        boundary.observe(124350, quiet);
        if (!quiet.fire_window_covered) return __LINE__;
        quiet = {};
        quiet.presence = observed::Presence::on_scene;
        boundary.observe(124351, quiet);
        if (quiet.fire_window_covered || quiet.fire != observed::Fire::not_observed) return __LINE__;
        boundary.record(124400, true);
        quiet = {};
        quiet.presence = observed::Presence::on_scene;
        boundary.observe(124400, quiet);
        coverage = {};
        observed::aggregate(coverage, quiet);
        if (coverage.active_firing != 1 || coverage.fire_unknown || quiet.fire_window_covered) return __LINE__;
        watch.end_sample(observed::Case::closed);
        if (watch.summary.peak_tier != 3 || watch.summary.status != observed::Case::closed) return __LINE__;
        const auto serial = watch.summary.case_serial;
        watch.open(active);
        if (watch.summary.peak_tier != -1 || watch.summary.tracked != 0 || watch.summary.case_serial == serial)
            return __LINE__;
        watch.summary = {};
    }
    {
        constexpr unsigned limit = observed::outside_probe_budget;
        observed::OutsideProbe exact{};
        for (unsigned i = 0; i < limit; ++i) exact.add(100 + i);
        if (!exact.complete() || exact.count() != limit || exact.next_start() != 100 + limit) return __LINE__;
        exact.add(100 + limit);
        if (exact.complete() || exact.count() != limit || exact.slot(0) != 100) return __LINE__;
        observed::OutsideProbe rotated{exact.next_start()};
        for (unsigned i = 0; i <= limit; ++i) rotated.add(100 + i);
        if (rotated.complete() || rotated.slot(0) != 100 + limit || rotated.slot(1) != 100 ||
            rotated.count() != limit) return __LINE__;
        observed::OutsideProbe empty{2048};
        if (!empty.complete() || empty.count() || empty.next_start() != 2048) return __LINE__;
    }
    {
        Dismissal receipt{};
        receipt.phase = Dismissal::departed;
        receipt.road_target = receipt.road_done = 2;
        if (receipt.pack() != 0x0000000200000202ull || receipt.pack(2) != 0x0200000000000001ull ||
            receipt.pack(0, false) != 0) return __LINE__;
        receipt.phase = Dismissal::running;
        receipt.unconfirmed = 1;
        if (receipt.pack(2) != 0x0300000200000201ull || receipt.pack(2, false) != 0x0300000000000001ull ||
            receipt.pack(0, false) != 0x0100000000000001ull) return __LINE__;
    }
    {
        const Position scene{0.0f, 0.0f, 0.0f}, caller{30.0f, 0.0f, 0.0f};
        if (!dispatch_threat_in_scene(SceneActor::against_player, caller, scene, {65.0f, 0.0f, 0.0f}) ||
            !dispatch_threat_in_scene(SceneActor::against_officer, caller, scene, {35.0f, 0.0f, 0.0f}) ||
            dispatch_threat_in_scene(SceneActor::against_player, caller, scene, {66.0f, 0.0f, 0.0f}) ||
            dispatch_threat_in_scene(SceneActor::against_player, caller, scene, {-40.0f, 0.0f, 0.0f}) ||
            dispatch_threat_in_scene(SceneActor::unknown, caller, scene, {35.0f, 0.0f, 0.0f}) ||
            !current_dispatch_fight(false, false, true) || !current_dispatch_fight(true, true, false) ||
            current_dispatch_fight(true, false, false) || current_dispatch_fight(false, true, false)) return __LINE__;
        using TargetKind = ManualTargetKind;
        if (!prefer_manual_target(TargetKind::current_attacker, 50, TargetKind::responder_attacker, 1) ||
            !prefer_manual_target(TargetKind::responder_attacker, 30, TargetKind::case_suspect, 1) ||
            !prefer_manual_target(TargetKind::current_attacker, 25, TargetKind::current_attacker, 30) ||
            prefer_manual_target(TargetKind::responder_attacker, 1, TargetKind::current_attacker, 50)) return __LINE__;
        constexpr ActualDispatch expected{350, 1};
        if (!expected.same({350, 1}) || expected.same({351, 1}) || expected.same({350, 2})) return __LINE__;
    }
    {
        SceneReadback evidence{};
        evidence.observe(SceneActor::against_player, true);
        evidence.observe(SceneActor::against_officer, false);
        evidence.observe(SceneActor::idle, true);
        evidence.observe(SceneActor::unknown, true);
        if (evidence.pack(SceneEvidence::active) != 0xFF02010101010104ull) return __LINE__;
        if (HostilityReadback{2, 1, true, true}.pack() != 0x01010102ull ||
            HostilityReadback{0, 0, true, false}.active()) return __LINE__;
    }
    {
        response.suspect = {{7, 8}, 200, 21, {1, 2, 3}};
        response.caller.token = {100, 11};
        const auto published = begin_observation(12, 500, report_observed);
        const auto watched_original = response.threat_count == 1 && response.threats[0].handle == 21 &&
            response.threats[0].entity == response.suspect.entity && same_ref(response.threats[0].ref, response.suspect.ref);
        const auto stale = missing_observation(response, 1000, suspect_unreadable);
        const auto still_stale = missing_observation(response, 13700, incident_unverified);
        const auto retained_observation = response.stage == RequestStage::observing &&
            police_hud.pack() != 0 && police_hud.phase == HudPhase::interrupted;
        clear_response(police_v24::ready);
        batch = {};
        if (published != accepted || !watched_original || stale != accepted || still_stale != accepted ||
            !retained_observation) return __LINE__;
        const auto retained = dismissal_rights(true, true, false, false, true);
        const auto missing = dismissal_rights(false, true, true, true, true);
        const auto allowed = dismissal_rights(true, true, true, true, true);
        if (!retained.read_owned || retained.issue_orders || missing.read_owned || missing.issue_orders ||
            !allowed.read_owned || !allowed.issue_orders) return __LINE__;
    }
    {
        BatchReceipt receipt{};
        receipt.begin(BatchSource::manual, BatchPhase::awaiting_readback, 100, 1, 700, 2);
        HudObservation found{};
        found.assigned = 3;
        found.officers[0].last_live_sample = 1;
        found.officers[1].last_live_sample = 2;
        found.officers[1].kind = OfficerKind::regular;
        receipt.observe(found, 200, true);
        if (receipt.pack() != 0x0001020000000001ull) return __LINE__;
        receipt.phase = BatchPhase::accepted;
        receipt.observe(found, 500, true);
        if (receipt.pack() != 0x0001020000000002ull || receipt.total != 1) return __LINE__;
        receipt.observe(found, 500 + observation_grace_ms, true);
        if (receipt.pack() != 0x0001020000010103ull) return __LINE__;
        receipt.begin(BatchSource::manual, BatchPhase::refused, 3500);
        if (receipt.pack() != 0x0002020000000005ull) return __LINE__;
    }
    {
        CaseLifetime waiting{};
        constexpr std::uint32_t started = 50;
        if (waiting.observe(started + response_timeout_ms, started, SceneEvidence::active) != idle ||
            waiting.observe(started + response_timeout_ms * 2, started, SceneEvidence::unknown) != idle) return __LINE__;
        CaseLifetime interrupted{};
        if (interrupted.observe(100, started, SceneEvidence::active, true) != idle ||
            interrupted.observe(200, started, SceneEvidence::unknown) != idle ||
            interrupted.observe(12900, started, SceneEvidence::unknown) != idle ||
            interrupted.observe(190000, started, SceneEvidence::active) != idle) return __LINE__;
        const std::uint32_t clear_at = 191000;
        if (interrupted.observe(clear_at, started, SceneEvidence::clear) != idle ||
            interrupted.observe(clear_at + scene_clear_ms, started, SceneEvidence::partial) != idle ||
            interrupted.observe(clear_at + scene_clear_ms, started, SceneEvidence::unknown) != idle ||
            interrupted.observe(clear_at + 2 * scene_clear_ms, started, SceneEvidence::clear) != idle ||
            interrupted.observe(clear_at + 3 * scene_clear_ms, started, SceneEvidence::clear, true, true) != idle ||
            interrupted.observe(clear_at + 4 * scene_clear_ms, started, SceneEvidence::clear) != idle ||
            interrupted.observe(clear_at + 5 * scene_clear_ms, started, SceneEvidence::clear) != scene_resolved) return __LINE__;
        CaseLifetime wraps{};
        constexpr auto clear_before_wrap = UINT32_MAX - 100;
        if (wraps.observe(clear_before_wrap, started, SceneEvidence::clear, true) != idle ||
            wraps.observe(2, started, SceneEvidence::clear) != idle ||
            wraps.observe(clear_before_wrap + scene_clear_ms, started, SceneEvidence::clear) != scene_resolved) return __LINE__;

        if (different_incident({-1, -1}, 7) || different_incident({7, -1}, 7) ||
            different_incident({-1, 7}, 7) || !different_incident({7, 10}, 7) ||
            !different_incident({10, -1}, 7)) return __LINE__;

        Units sample{};
        HudObservation roster{};
        sample.count = 1;
        sample.patrols[0].fighting_suspect = true;
        sample.patrols[0].distance = arrival_radius + 15;
        if (!officer_engagement(sample, roster, false)) return __LINE__;
        sample.patrols[0].fighting_suspect = false;
        roster.sample = 2;
        roster.assigned = 1;
        roster.officers[0].last_live_sample = 1;
        roster.officers[0].fighting = true;
        if (officer_engagement(sample, roster, true)) return __LINE__;
        roster.officers[0].last_live_sample = roster.sample;
        if (!officer_engagement(sample, roster, true) || officer_engagement(sample, roster, false)) return __LINE__;
        roster.officers[0].dead = true;
        if (officer_engagement(sample, roster, true)) return __LINE__;
    }
    {
        const HudCase scene{12, 7, {100, 11}, {200, {31, 32}, 21}};
        auto another_case = scene;
        ++another_case.id;
        auto another_caller = scene;
        ++another_caller.caller.handle;
        const OfficerIdentity first{300, {41, 42}, 23};
        const OfficerIdentity recycled{300, {41, 43}, 24};
        const OfficerIdentity second{400, {51, 52}, 25};
        HudObservation hud{};
        if (hud.pack() != 0 || mandy_v262_police_hud() != 0) return __LINE__;
        hud.begin(scene);
        if (!hud.begin_sample(scene, 1000, 9000) || hud.begin_sample(another_case, 1000, 9000)) return __LINE__;
        hud.observe_alive(first, OfficerKind::regular, true, true, 0);
        hud.observe_alive(first, OfficerKind::regular, true, true, 0);
        hud.observe_alive(second, OfficerKind::unknown, false, false, 0);
        hud.finish_sample(2, false, false);
        if (hud.pack() != 0xBA00000100010102ull) return __LINE__;
        hud.interrupt(true);
        if (hud.pack() != 0xB200000100000002ull) return __LINE__;
        hud.interrupt();
        if (hud.pack() != 0xD200000100000002ull) return __LINE__;
        if (!hud.begin_sample(scene, 1400, 9400)) return __LINE__;
        if (hud.observe_death(recycled, true, 9300, true, true) ||
            hud.observe_death(first, false, 9300, true, true) ||
            hud.observe_death(first, true, 0, true, true) ||
            hud.observe_death(first, true, 9300, false, true) ||
            hud.observe_death(first, true, 8900, true, true) ||
            hud.observe_death(first, true, 9500, true, true) ||
            hud.observe_death(first, true, 9300, true, false) ||
            !hud.observe_death(first, true, 9300, true, true) ||
            hud.observe_death(first, true, 9300, true, true) ||
            hud.observe_death(second, true, 9300, true, true)) return __LINE__;
        hud.observe_alive(recycled, OfficerKind::unknown, true, false, 0);
        hud.finish_sample(3, true, false);
        if (hud.pack() != 0xCB00000101000103ull) return __LINE__;
        if (!hud.begin_sample(scene, 1800, 9800) || hud.observe_death(recycled, true, 9700, false, false) ||
            !hud.observe_death(recycled, true, 9700, false, true)) return __LINE__;
        hud.finish_sample(3, false, true);
        if (hud.pack() != 0xEB00000102000003ull) return __LINE__;
        if (!hud.begin_sample(scene, 2200, 10200)) return __LINE__;
        hud.observe_alive(second, OfficerKind::regular, true, false, 10150);
        hud.finish_sample(3, false, true);
        if (!hud.begin_sample(scene, 2600, 10600) || hud.observe_death(second, true, 10150, true, true)) return __LINE__;
        hud.finish_sample(-1, false, false);
        if (!hud.begin_sample(scene, 3000, 11000) || hud.observe_death(second, true, 10850, false, true)) return __LINE__;
        const OfficerIdentity first_seen_down{500, {61, 62}, 27};
        hud.enroll(first_seen_down);
        if (hud.assigned != 4 || hud.observe_death(first_seen_down, true, 10850, true, true)) return __LINE__;
        hud.finish_sample(3, false, true);
        hud.begin(another_caller);
        if (hud.pack() != 0x8000000000000000ull || hud.begin_sample(scene, 3400, 11400)) return __LINE__;
        hud.clear();
        if (hud.pack() != 0) return __LINE__;
        if (next_casualty_tier(2, 0, 2, true) != 0 || next_casualty_tier(2, 1, 2, true) != 3 ||
            next_casualty_tier(1, 1, 1, true) != 0 || next_casualty_tier(2, 2, 2, true) != 3 ||
            next_casualty_tier(2, 1, 3, true) != 0 || next_casualty_tier(2, 1, 2, false) != 0 ||
            next_casualty_tier(3, 2, 3, true) != 0 || next_casualty_tier(4, 3, 4, true) != 0)
            return __LINE__;
        if (casualty_progress(0, 2, 2, false, false, false, 0) != HudPhase::waiting ||
            casualty_progress(1, 2, 2, false, false, false, 0) != HudPhase::unconfirmed ||
            casualty_progress(1, 3, 2, true, false, false, 100) != HudPhase::reinforcement ||
            casualty_progress(1, 3, 3, true, false, true, 100) != HudPhase::reinforcement ||
            casualty_progress(1, 3, 2, false, false, false, 2100) != HudPhase::unconfirmed ||
            casualty_progress(1, 3, 3, false, true, false, reinforcement_wait_ms - 1) != HudPhase::reinforcement ||
            casualty_progress(1, 3, 3, false, true, false, reinforcement_wait_ms) != HudPhase::unconfirmed ||
            casualty_progress(1, 3, 3, false, true, true, 4500) != HudPhase::waiting ||
            casualty_progress(1, 3, 4, true, false, true, 4500) != HudPhase::unconfirmed ||
            casualty_progress(2, 3, 3, false, true, true, 4500) != HudPhase::unconfirmed ||
            casualty_progress(3, 3, 3, false, true, true, 4500) != HudPhase::unconfirmed)
            return __LINE__;
    }
    {
        const HudCase scene{12, 7, {100, 11}, {200, {31, 32}, 21}};
        const OfficerIdentity departed{300, {41, 42}, 23};
        HudObservation hud{};
        hud.begin(scene);
        if (!hud.begin_sample(scene, 1000, 9000)) return __LINE__;
        hud.observe_alive(departed, OfficerKind::regular, true, true, 0);
        hud.finish_sample(2, false, false);
        if (!hud.begin_sample(scene, 1400, 9400)) return __LINE__;
        hud.observe_alive(departed, OfficerKind::regular, false, true, 0);
        hud.finish_sample(2, false, false);
        if (hud.pack() != 0xBA00000100010001ull) return __LINE__;
        if (!hud.begin_sample(scene, 1800, 9800)) return __LINE__;
        // 远处仍在交战且仍列名的警员离场后，尸体位置不能恢复其阵亡资格。
        if (hud.observe_death(departed, true, 9700, true, false) ||
            hud.observe_death(departed, true, 9700, true, true)) return __LINE__;
        if (hud.confirmed_dead != 0 || next_casualty_tier(2, hud.confirmed_dead, 2, true) != 0) return __LINE__;
    }
    {
        const HudCase scene{12, 7, {100, 11}, {200, {31, 32}, 21}};
        const OfficerIdentity prior{300, {41, 42}, 23};
        const OfficerIdentity replacement{400, {51, 52}, 25};
        HudObservation hud{};
        hud.begin(scene);
        if (!hud.begin_sample(scene, 1400, 9400)) return __LINE__;
        hud.enroll(prior);
        hud.finish_sample(2, false, false);
        const auto already_assigned = hud.assigned;
        if (!hud.begin_sample(scene, 1800, 9800)) return __LINE__;
        hud.enroll(replacement);
        hud.observe_alive(prior, OfficerKind::unknown, true, false, 0);
        if (casualty_progress(1, 3, 3, false, true, hud.has_living_join_since(already_assigned), 1200) != HudPhase::reinforcement)
            return __LINE__;
        hud.finish_sample(3, true, false);
        if (!hud.begin_sample(scene, 2200, 10200)) return __LINE__;
        hud.observe_alive(replacement, OfficerKind::unknown, false, false, 0);
        if (casualty_progress(1, 3, 3, false, true, hud.has_living_join_since(already_assigned), 1600) != HudPhase::waiting)
            return __LINE__;
        hud.finish_sample(3, false, false);
        if (!hud.begin_sample(scene, 2600, 10600) || !hud.observe_death(prior, true, 9900, true, true)) return __LINE__;
        hud.interrupt();
        IncidentReceipt receipt{};
        receipt.remember_confirmed_loss(0, hud.confirmed_dead, 2600);
        if (hud.live || !recent_officer_loss(receipt, 2600) ||
            next_casualty_tier(2, hud.confirmed_dead, 2, hud.live) != 0) return __LINE__;
        receipt.remember_confirmed_loss(hud.confirmed_dead, hud.confirmed_dead, 2800);
        if (receipt.last_officer_loss != 2600 || !recent_officer_loss(receipt, 3000) ||
            next_casualty_tier(2, hud.confirmed_dead, 2, true) != 3) return __LINE__;
        receipt.actual_tier_attempted = casualty_response_tier;
        receipt.casualty_score_requested = 1200;
        if (!matches_casualty_readback(receipt, {1200, 3}) ||
            matches_casualty_readback(receipt, {1200, 2}) || matches_casualty_readback(receipt, {1200, 4}) ||
            matches_casualty_readback(receipt, {1201, 3}) || matches_casualty_readback(receipt, {0, 3})) return __LINE__;
        if (handle_script_block(script_context_missing, 500) != retry) return __LINE__;
        constexpr RequestStage owned_stages[]{RequestStage::after_report, RequestStage::await_existing,
            RequestStage::after_dispatch, RequestStage::observing};
        for (auto stage : owned_stages) {
            response.stage = stage;
            response.incident = 12;
            response.wrote_report = true;
            report_unconfirmed = true;
            if (handle_script_block(script_context_missing, 1000) != retry ||
                handle_script_block(script_context_network, 1000 + observation_grace_ms - 1) != retry ||
                response.stage != stage || response.incident != 12 || !response.wrote_report) return __LINE__;
            if (handle_script_block(script_context_missing, 1000 + observation_grace_ms) != police_v24::ready ||
                response.stage != RequestStage::idle || !report_unconfirmed) return __LINE__;
            report_unconfirmed = false;
        }
    }
    {
        using namespace police_crews_v261;
        Tracker crews{};
        const Case scene{25, 50, 60}, changed{25, 50, 61};
        const Seats first{11, 12, 13, 14}, second{21, 22, 23, 24}, third{31, 32, 33, 34};
        const Seats partial{11, 0, 13, 0};
        if (crews.pack() != unavailable || may_start(Request::top_up, RequestStage::idle) ||
            may_start(Request::top_up, RequestStage::observing) || !may_start(Request::start, RequestStage::idle) ||
            may_start(Request::monitor, RequestStage::idle) ||
            choose_dispatch_tier(0, true, true) != max_reinforcement_tier ||
            choose_dispatch_tier(1, true, false) != 0 || choose_dispatch_tier(1, false, false) != 1) return __LINE__;
        crews.observe(scene);
        if (crews.pack() != 0 || crews.depart(scene, 101, partial, 4, all_seats, true) ||
            crews.depart(scene, 101, first, 4, 7, true) || crews.depart(scene, 101, first, 4, all_seats, false) ||
            !crews.depart(scene, 101, first, 4, all_seats, true) ||
            crews.depart(scene, 101, first, 4, all_seats, true) ||
            crews.depart(scene, 102, {12, 22, 23, 24}, 4, all_seats, true) ||
            crews.depart(changed, 102, second, 4, all_seats, true)) return __LINE__;
        crews.arrive(scene, 101, 12, true);
        crews.arrive(scene, 101, 11, false);
        crews.observe_officer(scene, 12, true, true);
        if (crews.pack() != 1) return __LINE__;
        crews.arrive(scene, 101, 11, true);
        crews.observe_officer(scene, 11, false, true);
        crews.observe_officer(scene, 12, true, false);
        crews.observe_officer(scene, 13, true, true);
        crews.observe_officer(scene, 13, true, true);
        if (crews.pack() != 0x01020101u || !crews.depart(scene, 102, second, 4, all_seats, true) ||
            !crews.depart(scene, 103, third, 4, all_seats, true) || !crews.full()) return __LINE__;
        crews.observe(scene);
        crews.observe_officer(scene, 12, false, true);
        crews.observe_officer(scene, 13, true, false);
        crews.observe_officer(scene, 14, true, true);
        if (crews.pack() != 0x01020103u) return __LINE__;
        crews.clear_officers();
        if (crews.pack() != 0x00000103u || !crews.full()) return __LINE__;
        crews.observe(changed);
        if (crews.pack() != 0 || crews.depart(scene, 101, first, 4, all_seats, true)) return __LINE__;
        crews.reset();
        if (crews.pack() != unavailable) return __LINE__;
    }
    IncidentReceipt receipt{};
    receipt.id = 12;
    Patrol officer{};
    officer.driver = 10;
    officer.entity = 20;
    officer.ref = {30, 40};
    if (claim_combat_order(receipt, officer, 0)) return __LINE__;
    officer.on_scene = true;
    officer.seated = true;
    if (claim_combat_order(receipt, officer, 0)) return __LINE__;
    officer.vehicle = 42;
    auto previous = officer;
    previous.position = {1, 0, 0};
    if (stopped_at_scene(previous, officer, sample_ms) || claim_disembark(receipt, officer, 0)) return __LINE__;
    previous.position = {0.2f, 0, 0};
    officer.stationary = stopped_at_scene(previous, officer, sample_ms);
    if (!officer.stationary || claim_disembark(receipt, officer, 2.0f) ||
        !claim_disembark(receipt, officer, 0.0f) || claim_disembark(receipt, officer, 0.0f)) return __LINE__;
    officer.seated = false;
    officer.directed_at_suspect = true;
    if (claim_combat_order(receipt, officer, 0)) return __LINE__;
    officer.directed_at_suspect = false;
    if (!claim_combat_order(receipt, officer, 0) ||
        claim_combat_order(receipt, officer, combat_retry_ms - 1) ||
        !claim_combat_order(receipt, officer, combat_retry_ms) ||
        claim_combat_order(receipt, officer, combat_retry_ms * 2)) return __LINE__;
    officer.driver = 11;
    if (!claim_combat_order(receipt, officer, 0)) return __LINE__;
    officer.driver = 12;
    receipt.id = -1;
    if (claim_combat_order(receipt, officer, 0)) return __LINE__;
    Response engagement{};
    engagement.incident = 12;
    engagement.jurisdiction = 34;
    engagement.suspect.ref = {5, 6};
    engagement.caller.token = {100, 11};
    const IncidentReceipt own{12, 34, 500, {5, 6}, engagement.caller.token};
    if (!confirmed_submission(own, engagement, 1000) ||
        confirmed_submission(own, engagement, 500 + dispatch_write_timeout_ms) || !same_submission(own, engagement))
        return __LINE__;
    auto revoked = own;
    revoked.hostile_write_revoked = true;
    if (confirmed_submission(revoked, engagement, 1000) || !same_submission(revoked, engagement)) return __LINE__;
    engagement.caller.token.handle = 12;
    if (confirmed_submission(own, engagement, 1000)) return __LINE__;
    engagement.caller.token = {101, 11};
    if (confirmed_submission(own, engagement, 1000)) return __LINE__;
    engagement.caller.token = own.caller;
    if (!confirmed_submission(own, engagement, 1000)) return __LINE__;
    engagement.suspect.ref.b = 7;
    if (confirmed_submission(own, engagement, 1000)) return __LINE__;
    if (requested_actual_tier(0, false, 4, 0) != 1 ||
        requested_actual_tier(1, false, 1, 15999) != 0 ||
        requested_actual_tier(1, false, 2, 16000) != 2 ||
        requested_actual_tier(1, false, 3, 16000) != 0 ||
        requested_actual_tier(1, true, 3, 4000) != 2 ||
        requested_actual_tier(2, true, 0, 50000) != 0) return __LINE__;
    auto loss = own;
    loss.last_officer_loss = UINT32_MAX - 200;
    if (recent_officer_loss(loss, 200)) return __LINE__;
    loss.officer_loss = true;
    if (!recent_officer_loss(loss, 200) || recent_officer_loss(loss, 5000)) return __LINE__;
    engagement.suspect.handle = 0x08460021;
    unsigned char incident_bytes[0xB23C]{};
    const auto put_word = [&](std::size_t offset, std::uint32_t value) {
        std::memcpy(incident_bytes + offset, &value, sizeof(value));
    };
    const auto incident = reinterpret_cast<std::uintptr_t>(incident_bytes);
    put_word(0x2A78, engagement.suspect.handle);
    put_word(0x2B50, engagement.jurisdiction);
    put_word(0x2B58, 1);
    put_word(0x2C2C, engagement.incident);
    put_word(0xB1F0, 100);
    put_word(0xB224, 1);
    ActualDispatch actual{};
    if (!read_actual_dispatch(incident, engagement, actual) || actual.score != 100 || actual.tier != 1) return __LINE__;
    put_word(0xB238, 1);
    if (read_actual_dispatch(incident, engagement, actual)) return __LINE__;
    put_word(0xB238, 0);
    put_word(0x2A78, engagement.suspect.handle + (1u << 22));
    if (read_actual_dispatch(incident, engagement, actual)) return __LINE__;
    put_word(0x2A78, engagement.suspect.handle);
    ++engagement.jurisdiction;
    if (read_actual_dispatch(incident, engagement, actual)) return __LINE__;
    --engagement.jurisdiction;
    ++engagement.incident;
    if (read_actual_dispatch(incident, engagement, actual)) return __LINE__;
    Units current{};
    current.count = 3;
    current.patrols[0].vehicle = current.patrols[1].vehicle = 42;
    current.patrols[0].on_scene = current.patrols[2].on_scene = true;
    current.patrols[2].directed_at_suspect = true;
    if (unit_counts(current) != 0x01020103u) return __LINE__;
    const auto car_sample = [](std::uint32_t vehicle, float distance) {
        Patrol result{};
        result.driver = 1;
        result.vehicle = vehicle;
        result.position = {distance, 0, 0};
        result.distance = distance;
        result.seated = result.at_wheel = true;
        return result;
    };
    const auto first = car_sample(2, 45), still = first, other_car = car_sample(3, 25);
    const auto approaching = car_sample(2, 35), near_scene = car_sample(2, 25);
    const auto within_scene = car_sample(2, 28), jumped = car_sample(2, 1);
    if (observe_patrol(accepted, first, still, 400) != accepted ||
        observe_patrol(accepted, first, other_car, 400) != accepted ||
        observe_patrol(accepted, first, approaching, 400) != driving ||
        observe_patrol(driving, approaching, near_scene, 400) != driving ||
        observe_patrol(accepted, within_scene, near_scene, 400) == arrived ||
        observe_patrol(accepted, first, jumped, 400) != accepted ||
        observe_patrol(accepted, first, approaching, 1700) != accepted ||
        end_response(accepted) != no_unit || end_response(driving) != uncertain || end_response(arrived) != police_v24::ready)
        return __LINE__;
    auto on_foot = near_scene;
    on_foot.vehicle = 0;
    on_foot.seated = on_foot.at_wheel = false;
    auto engaging = on_foot;
    engaging.directed_at_suspect = true;
    auto other_officer = near_scene;
    other_officer.driver = 4;
    if (!confirm_on_scene(near_scene, near_scene, 400) || !confirm_on_scene(near_scene, on_foot, 400) ||
        !confirm_on_scene({}, engaging, 400) || confirm_on_scene({}, on_foot, 400) ||
        confirm_on_scene(approaching, near_scene, 400) || confirm_on_scene(near_scene, car_sample(2, 15), 400) ||
        confirm_on_scene(other_officer, near_scene, 400) || confirm_on_scene(near_scene, near_scene, 1700)) return __LINE__;
    float components[]{1.0f, 2.0f, 3.0f};
    std::int16_t sectors[]{2, -3};
    std::uint8_t coordinates[0x80]{};
    std::memcpy(coordinates + 0x70, components, sizeof(components));
    std::memcpy(coordinates + 0x7C, sectors, sizeof(sectors));
    Position decoded{};
    if (read_position(0, decoded) || read_position(1, decoded) ||
        !read_position(reinterpret_cast<std::uintptr_t>(coordinates), decoded) ||
        decoded.x != 65.0f || decoded.y != -94.0f || decoded.z != 3.0f) return __LINE__;
    if (!report_recent(true, 2, UINT32_MAX) || report_recent(false, 2, UINT32_MAX) ||
        report_recent(true, report_retry_ms, 0)) return __LINE__;
    if (!report_publish_pending(40, 39) || report_publish_pending(42, 39) ||
        report_publish_pending(2, UINT32_MAX)) return __LINE__;
    if (classify_incident({-1, -1}) != Association::absent || classify_incident({0, 0}) != Association::matched ||
        classify_incident({1, -1}) != Association::retained || classify_incident({-1, 1}) != Association::conflict ||
        classify_incident({2, 2}, 1) != Association::conflict || classify_incident({1, 1}, 1) != Association::matched ||
        classify_incident({1, 2}, 1) != Association::conflict) return __LINE__;
    if (publication_action(RequestStage::after_report, Association::absent, false) != PublicationAction::request_dispatch ||
        publication_action(RequestStage::after_report, Association::matched, false) != PublicationAction::observe ||
        publication_action(RequestStage::after_report, Association::retained, false) != PublicationAction::verify_existing ||
        publication_action(RequestStage::await_existing, Association::absent, false) != PublicationAction::wait ||
        publication_action(RequestStage::after_dispatch, Association::absent, false) != PublicationAction::wait ||
        publication_action(RequestStage::after_dispatch, Association::retained, false) != PublicationAction::wait ||
        publication_action(RequestStage::after_dispatch, Association::matched, false) != PublicationAction::observe ||
        publication_action(RequestStage::after_dispatch, Association::conflict, false) != PublicationAction::reject ||
        publication_action(RequestStage::after_dispatch, Association::matched, true) != PublicationAction::reject ||
        publication_action(RequestStage::after_dispatch, Association::absent, true) != PublicationAction::reject ||
        publication_action(RequestStage::after_report, Association::absent, true) != PublicationAction::reject) return __LINE__;
    if (!officer_at_scene(5, 5, {20, 0, 0}, {}) || officer_at_scene(5, 6, {20, 0, 0}, {}) ||
        officer_at_scene(5, 5, {31, 0, 0}, {})) return __LINE__;
    const Suspect suspect{{7, 8}, 0, 0, {1, 2, 3}};
    const auto report = make_report(suspect, {9, 10});
    GameRef source{}, victim{};
    Position coords{};
    std::uint32_t crime{};
    std::int32_t level{};
    std::memcpy(&coords, report.bytes + 0x18, sizeof(coords));
    std::memcpy(&source, report.bytes + 0x2C, sizeof(source));
    std::memcpy(&victim, report.bytes + 0x3C, sizeof(victim));
    std::memcpy(&crime, report.bytes + 0x28, sizeof(crime));
    std::memcpy(&level, report.bytes + 0x8C, sizeof(level));
    if ((reinterpret_cast<std::uintptr_t>(report.bytes) & 0xF) != 8 ||
        (reinterpret_cast<std::uintptr_t>(report.bytes + 0x18) & 0xF) != 0 ||
        source.a != 7 || source.b != 8 || victim.a != 9 || victim.b != 10 || coords.x != 1 ||
        coords.y != 2 || coords.z != 3 || crime != 0x201B821Eu || level != 2 ||
        !report.bytes[0x92] || !report.bytes[0x97] || !report.bytes[0x9A] || !report.bytes[0x9D]) return __LINE__;
    response.stage = RequestStage::observing;
    response.incident = 12;
    police_hud.begin({12, 7, {100, 11}, {200, {31, 32}, 21}});
    last_submission.id = response.incident;
    last_can_top_up.store(true, std::memory_order_relaxed);
    report_unconfirmed = true;
    const auto withdrawn = step_locked(0, Request::withdraw);
    const auto kept_report_guard = report_unconfirmed;
    report_unconfirmed = false;
    if (withdrawn != police_v24::ready || response.stage != RequestStage::idle || police_hud.pack() ||
        last_submission.id >= 0 || last_can_top_up.load(std::memory_order_relaxed) || !kept_report_guard ||
        mandy_v24_police_diagnostics() != response_withdrawn) return __LINE__;
    return 0;
}
