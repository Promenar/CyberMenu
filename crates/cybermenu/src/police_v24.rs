//! 警援请求由菜单入队。只有已核验的游戏脚本线程提交和观察原生警情。
use super::*;
use crate::overlay::{PoliceHud, PoliceHudPhase};
use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const CREW_TARGET: u8 = 3;
const OFFICERS_PER_CREW: u8 = 4;
const DIRECT_OFFICERS_PER_CREW: u8 = 2;
const OFFICER_TARGET: u8 = CREW_TARGET * OFFICERS_PER_CREW;
const HUD_LIVE_SAMPLE_TTL: Duration = Duration::from_secs(2);
const MANUAL_CASE_WAIT: Duration = Duration::from_secs(20);
const MONITOR_INTERVAL: Duration = Duration::from_millis(360);
const SHOT_SAMPLE_INTERVAL: Duration = Duration::from_millis(50);
const OBSERVATION_CHANGE_INTERVAL: Duration = Duration::from_millis(800);
const OBSERVATION_HEARTBEAT: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
struct NativeIncidentObservation {
    case_serial: u32,
    case_id: i32,
    sequence: u32,
    game_ms: u32,
    sample_interval_ms: u32,
    status: u32,
    roster_verified: u32,
    attack_scan_complete: u32,
    write_window_active: u32,
    tracked: u32,
    on_scene: u32,
    presence_unknown: u32,
    active_firing: u32,
    under_attack: u32,
    fire_unknown: u32,
    confirmed_dead: u32,
    shot_samples: u32,
    shot_max_interval_ms: u32,
    native_tier: i32,
    peak_tier: i32,
}

impl NativeIncidentObservation {
    fn changed_from(self, mut old: Self) -> bool {
        old.sequence = self.sequence;
        old.game_ms = self.game_ms;
        old.sample_interval_ms = self.sample_interval_ms;
        old.shot_samples = self.shot_samples;
        old != self
    }

    fn critical_change_from(self, mut old: Self) -> bool {
        old.shot_max_interval_ms = self.shot_max_interval_ms;
        self.changed_from(old)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
#[repr(C)]
struct NativeAttacker {
    handle: u32,
    target: u32,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
struct NativeOfficerObservation {
    officer_id: u32,
    officer_handle: u32,
    presence: u32,
    roster: u32,
    in_vehicle: u32,
    combat: u32,
    vehicle_handle: u32,
    target: u32,
    target_handle: u32,
    combat_task: i32,
    fire: u32,
    fire_age_ms: u32,
    fire_sample_age_ms: u32,
    shot_samples: u32,
    shot_max_interval_ms: u32,
    fire_window_covered: u32,
    casualty_confirmed: u32,
    attacker_count: u32,
    attackers_truncated: u32,
    attackers: [NativeAttacker; 24],
}

const _: () = assert!(std::mem::size_of::<NativeIncidentObservation>() == 80);
const _: () = assert!(std::mem::size_of::<NativeOfficerObservation>() == 268);

impl NativeOfficerObservation {
    fn changed_from(self, mut old: Self) -> bool {
        old.fire_age_ms = self.fire_age_ms;
        old.fire_sample_age_ms = self.fire_sample_age_ms;
        old.shot_samples = self.shot_samples;
        old != self
    }

    fn critical_change_from(self, mut old: Self) -> bool {
        old.shot_max_interval_ms = self.shot_max_interval_ms;
        self.changed_from(old)
    }

    fn sorted_attackers(&mut self) -> &[NativeAttacker] {
        let count = self.attacker_count.min(self.attackers.len() as u32) as usize;
        self.attackers[..count].sort_unstable();
        &self.attackers[..count]
    }
}

const OBSERVATION_ACTIVE: u32 = 1;
const OBSERVATION_SUSPENDED: u32 = 2;
const OBSERVATION_CLOSED: u32 = 3;
const NATIVE_SCENE_RESOLVED: i32 = 52;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct PoliceIncidentObservation {
    case_serial: u32,
    case_id: i32,
    confirmed_dead: u32,
    native_tier: Option<u8>,
    peak_tier: Option<u8>,
    on_scene: Option<u32>,
    presence_unknown: u32,
    active_firing: Option<u32>,
    under_attack: Option<u32>,
    fire_unknown: Option<u32>,
    attack_scan_complete: bool,
    roster_verified: bool,
}

#[derive(Default)]
struct ObservationLog {
    latest: Option<(NativeIncidentObservation, Instant)>,
    latest_resolved: bool,
    last_logged: Option<(NativeIncidentObservation, Instant)>,
    officers: Vec<Option<(NativeOfficerObservation, Instant)>>,
    next_shot_poll: Option<Instant>,
}

fn observation_target(raw: u32) -> &'static str {
    match raw {
        1 => "none",
        2 => "ped",
        3 => "vehicle",
        4 => "other",
        _ => "unknown",
    }
}

fn observation_readback(raw: u32) -> &'static str {
    match raw {
        1 => "no",
        2 => "yes",
        _ => "unknown",
    }
}

fn observation_log_due(elapsed: Duration, changed: bool, critical: bool) -> bool {
    critical || elapsed >= OBSERVATION_HEARTBEAT || (changed && elapsed >= OBSERVATION_CHANGE_INTERVAL)
}

impl ObservationLog {
    const fn new() -> Self {
        Self { latest: None, latest_resolved: false, last_logged: None, officers: Vec::new(), next_shot_poll: None }
    }

    fn summary(&self, now: Instant) -> Option<PoliceIncidentObservation> {
        let (frame, observed) = self.latest?;
        if frame.status == OBSERVATION_CLOSED {
            return None;
        }
        let fresh = frame.status == OBSERVATION_ACTIVE && now.saturating_duration_since(observed) <= HUD_LIVE_SAMPLE_TTL;
        let known_roster = frame.roster_verified != 0 || frame.tracked != 0;
        let tier = |raw| u8::try_from(raw).ok().filter(|value| *value <= 5);
        let count = |confirmed, complete| (fresh && (confirmed > 0 || complete)).then_some(confirmed);
        Some(PoliceIncidentObservation {
            case_serial: frame.case_serial,
            case_id: frame.case_id,
            confirmed_dead: frame.confirmed_dead,
            native_tier: fresh.then(|| tier(frame.native_tier)).flatten(),
            peak_tier: tier(frame.peak_tier),
            on_scene: count(frame.on_scene, known_roster && frame.presence_unknown == 0),
            presence_unknown: frame.presence_unknown,
            active_firing: count(frame.active_firing, known_roster && frame.fire_unknown == 0),
            under_attack: count(frame.under_attack, known_roster && frame.attack_scan_complete != 0),
            fire_unknown: fresh.then_some(frame.fire_unknown),
            attack_scan_complete: fresh && frame.attack_scan_complete != 0,
            roster_verified: fresh && frame.roster_verified != 0,
        })
    }

    fn poll_shots(&mut self, base: usize, now: Instant) {
        if !self.latest.is_some_and(|(frame, _)| frame.status == OBSERVATION_ACTIVE && frame.tracked != 0)
            || self.next_shot_poll.is_some_and(|next| next > now)
        {
            return;
        }
        self.next_shot_poll = Some(now + SHOT_SAMPLE_INTERVAL);
        // SAFETY: 仅从串行的脚本回调调用。原生入口独立校验当前线程、同案和单机脚本。
        unsafe { mandy_v273_police_shots(base) };
    }

    fn capture(&mut self, now: Instant, diagnostic: i32) {
        let mut frame = NativeIncidentObservation::default();
        // SAFETY: 所有访问都在同一个队列锁内。原生接口只复制固定 C 布局记录。
        if unsafe { mandy_v273_police_observation(&mut frame) } != 1
            || self.latest.is_some_and(|(old, _)| old.case_serial == frame.case_serial && old.sequence == frame.sequence)
        {
            return;
        }
        if self.latest.is_none_or(|(old, _)| old.case_serial != frame.case_serial) {
            self.officers.clear();
            self.last_logged = None;
            self.next_shot_poll = None;
        }
        self.latest = Some((frame, now));
        // 只有原生现场连续回读确认威胁已解除才属于职业结案。
        self.latest_resolved = frame.status == OBSERVATION_CLOSED && diagnostic == NATIVE_SCENE_RESOLVED;
        self.log_summary(frame, now);
        if matches!(frame.status, OBSERVATION_ACTIVE | OBSERVATION_CLOSED) {
            self.log_officers(frame, now);
        }
    }

    fn log_summary(&mut self, frame: NativeIncidentObservation, now: Instant) {
        if self.last_logged.is_some_and(|(old, at)| {
            !observation_log_due(now.saturating_duration_since(at), frame.changed_from(old), frame.critical_change_from(old))
        }) {
            return;
        }
        self.last_logged = Some((frame, now));
        let status = match frame.status {
            OBSERVATION_ACTIVE => "active",
            OBSERVATION_SUSPENDED => "suspended",
            OBSERVATION_CLOSED => "closed",
            _ => "unknown",
        };
        let under_attack = if frame.under_attack == 0 && frame.attack_scan_complete == 0 { -1 } else { frame.under_attack as i32 };
        tracing::info!(schema = 1, session = observation_session(), case_serial = frame.case_serial, case_id = frame.case_id,
            sequence = frame.sequence, game_ms = frame.game_ms, status, sample_interval_ms = frame.sample_interval_ms,
            roster_verified = frame.roster_verified, attack_scan_complete = frame.attack_scan_complete,
            write_window_active = frame.write_window_active, tracked = frame.tracked, on_scene = frame.on_scene,
            presence_unknown = frame.presence_unknown, active_firing = frame.active_firing, under_attack,
            fire_unknown = frame.fire_unknown, confirmed_dead = frame.confirmed_dead, shot_samples = frame.shot_samples,
            shot_max_interval_ms = frame.shot_max_interval_ms, native_tier = frame.native_tier, peak_tier = frame.peak_tier,
            "mandymenu: police incident observation");
    }

    fn log_officers(&mut self, frame: NativeIncidentObservation, now: Instant) {
        let tracked = frame.tracked.min(u32::from(u8::MAX)) as usize;
        self.officers.resize(tracked, None);
        for (index, previous) in self.officers.iter_mut().enumerate() {
            let mut officer = NativeOfficerObservation::default();
            // SAFETY: 访问与 capture 的原生读回共用队列锁，且索引有界。
            if unsafe { mandy_v273_police_officer(index as u32, &mut officer) } != 1 {
                continue;
            }
            record_officer_log(previous, frame, officer, now);
        }
    }
}

fn record_officer_log(previous: &mut Option<(NativeOfficerObservation, Instant)>, frame: NativeIncidentObservation,
                      mut officer: NativeOfficerObservation, now: Instant) {
    officer.sorted_attackers();
    if previous.is_some_and(|(old, at)| {
        !observation_log_due(now.saturating_duration_since(at), officer.changed_from(old), officer.critical_change_from(old))
    }) {
        return;
    }
    *previous = Some((officer, now));
    log_observed_officer(frame, officer);
}

fn observation_session() -> u64 {
    static SESSION: OnceLock<u64> = OnceLock::new();
    *SESSION.get_or_init(|| {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos() as u64)
    })
}

fn log_observed_officer(frame: NativeIncidentObservation, mut officer: NativeOfficerObservation) {
    let session = observation_session();
    let presence = match officer.presence {
        1 => "on_scene",
        2 => "away",
        3 => "dead",
        4 => "gone",
        _ => "unknown",
    };
    let roster = match officer.roster {
        1 => "listed",
        2 => "retained",
        _ => "unknown",
    };
    let fire = match officer.fire {
        1 => "not_observed",
        2 => "recent",
        3 => "shooting",
        _ => "unknown",
    };
    let officer_id = officer.officer_id;
    let officer_handle = officer.officer_handle;
    tracing::info!(schema = 1, session, case_serial = frame.case_serial, case_id = frame.case_id,
        sequence = frame.sequence, game_ms = frame.game_ms,
        officer_id, officer_handle, presence, roster, in_vehicle = observation_readback(officer.in_vehicle),
        vehicle_handle = officer.vehicle_handle, combat = observation_readback(officer.combat),
        combat_task = officer.combat_task, target_kind = observation_target(officer.target),
        target_handle = officer.target_handle, fire, fire_age_ms = officer.fire_age_ms,
        fire_sample_age_ms = officer.fire_sample_age_ms, shot_samples = officer.shot_samples,
        shot_max_interval_ms = officer.shot_max_interval_ms, fire_window_covered = officer.fire_window_covered,
        casualty_confirmed = officer.casualty_confirmed,
        attacker_count = officer.attacker_count, attackers_truncated = officer.attackers_truncated,
        "mandymenu: police officer observation");
    for attacker in officer.sorted_attackers() {
        tracing::info!(schema = 1, session, case_serial = frame.case_serial, case_id = frame.case_id,
            sequence = frame.sequence, game_ms = frame.game_ms,
            officer_id, officer_handle, attacker_handle = attacker.handle, target_kind = observation_target(attacker.target),
            "mandymenu: police officer attacker");
    }
}

pub(super) fn direct_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("MANDYMENU_POLICE_DIRECT").is_some_and(|value| value == "1"))
}

pub(super) fn hybrid_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    !direct_enabled() && *ENABLED.get_or_init(|| {
        std::env::var_os("MANDYMENU_POLICE_MANUAL_CREWS").is_some_and(|value| value == "1")
    })
}

pub(super) fn manual_crews_enabled() -> bool {
    direct_enabled() || hybrid_enabled()
}

fn response_crew_size() -> u8 {
    if direct_enabled() { DIRECT_OFFICERS_PER_CREW } else { OFFICERS_PER_CREW }
}

fn decode_hud(packed: u64) -> Option<PoliceHud> {
    let [dispatched, arrived, fighting, dead, patrol, armored, air, flags] = packed.to_le_bytes();
    let tier = flags & 7;
    let live = flags & 8 != 0;
    if flags & 0x80 == 0
        || tier > 5
        || dead > dispatched
        || u16::from(patrol) + u16::from(armored) + u16::from(air) > u16::from(dispatched)
        || (live && arrived.max(fighting) > dispatched - dead)
    {
        return None;
    }
    let phase = match flags >> 4 & 7 {
        0 if direct_enabled() && dispatched == 0 => PoliceHudPhase::Preparing,
        0 => PoliceHudPhase::Requesting,
        1 => PoliceHudPhase::EnRoute,
        2 => PoliceHudPhase::Arrived,
        3 => PoliceHudPhase::Engaging,
        4 => PoliceHudPhase::Reinforcing,
        5 => PoliceHudPhase::Stale,
        6 => PoliceHudPhase::Unavailable,
        _ => PoliceHudPhase::Rappelling,
    };
    Some(PoliceHud {
        tier, live, phase, dispatched, dead, patrol, armored, air, departure: None,
        arrived: if live { arrived } else { 0 },
        fighting: if live { fighting } else { 0 },
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct CrewProgress {
    dispatched: u8,
    arrived: u8,
    on_foot: u8,
    fighting: u8,
    top_up_allowed: bool,
}

impl CrewProgress {
    pub(super) fn decode(value: u32, top_up_allowed: bool) -> Option<Self> {
        Self::decode_response(value, top_up_allowed, false)
    }

    fn decode_response(value: u32, top_up_allowed: bool, direct: bool) -> Option<Self> {
        let [dispatched, arrived, on_foot, fighting] = value.to_le_bytes();
        let (crew_limit, officer_limit) = if direct {
            (u8::MAX / DIRECT_OFFICERS_PER_CREW, dispatched.saturating_mul(DIRECT_OFFICERS_PER_CREW))
        } else {
            (CREW_TARGET, OFFICER_TARGET)
        };
        if dispatched > crew_limit || arrived > crew_limit || on_foot > officer_limit || fighting > on_foot
            || (direct && arrived > dispatched)
        {
            return None;
        }
        Some(Self { dispatched, arrived, on_foot, fighting, top_up_allowed })
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Status {
    #[default]
    Checking,
    Ready,
    NoAggressor,
    Wanted,
    Submitting,
    Verifying,
    Dispatched,
    EnRoute,
    Arrived,
    NoPatrol,
    Unsupported,
    Unconfirmed,
}

impl Status {
    fn decode(value: i32) -> Option<Self> {
        Some(match value {
            0 => return None,
            1 => Self::Ready,
            2 => Self::NoAggressor,
            3 => Self::Wanted,
            4 => Self::Dispatched,
            5 => Self::EnRoute,
            6 => Self::Arrived,
            7 => Self::NoPatrol,
            8 => Self::Unsupported,
            10 => Self::Verifying,
            _ => Self::Unconfirmed,
        })
    }

    fn active(self) -> bool {
        matches!(
            self,
            Self::Verifying | Self::Dispatched | Self::EnRoute | Self::Arrived
        )
    }

    pub(super) fn can_withdraw(self) -> bool {
        self.active()
    }

    pub(super) fn actionable(self) -> bool {
        !matches!(self, Self::Unsupported | Self::Submitting) && !self.active()
    }

    fn label(self) -> (&'static str, &'static str) {
        match self {
            Self::Checking => ("检查中", "Checking"),
            Self::Ready => ("执行", "Run"),
            Self::NoAggressor => ("暂无攻击者", "No aggressor"),
            Self::Wanted => ("需要零通缉", "No wanted level required"),
            Self::Submitting | Self::Verifying => ("正在请求", "Requesting"),
            Self::Dispatched => ("警情已提交", "Incident submitted"),
            Self::EnRoute => ("正在赶赴", "En route"),
            Self::Arrived => ("警员在场", "Officers on scene"),
            Self::NoPatrol => ("无可响应巡逻单位", "No available patrol"),
            Self::Unsupported => ("暂不可用", "Unavailable"),
            Self::Unconfirmed => ("未能确认", "Unconfirmed"),
        }
    }

    fn detail(self) -> (&'static str, &'static str) {
        if direct_enabled() {
            match self {
                Self::Ready | Self::Checking => return (
                    "从视野外派出两辆巡逻车，每车两名警员，处置正在攻击你的 NPC。再按呼叫键可增援。",
                    "Send two patrol cars with two officers each from outside the camera view. Press the support shortcut again for backup.",
                ),
                Self::Dispatched => return (
                    "正在准备两辆巡逻车，核对每车两名警员后发车。",
                    "Preparing two patrol cars. Both two-officer crews are checked before departure.",
                ),
                Self::NoPatrol | Self::Unconfirmed => return (
                    "本批未能确认两辆巡逻车都载有两名警员。可以再次呼叫。",
                    "Two patrol cars with two officers each could not be confirmed. You can request another wave.",
                ),
                _ => {}
            }
        }
        match self {
            Self::Ready | Self::Checking => (
                "请求警援处置正在攻击你的 NPC。警情活跃期间，画面左上角持续显示警力状态。",
                "Request support against the NPC attacking you. The top-left HUD tracks the active incident.",
            ),
            Self::NoAggressor => (
                "检测到 NPC 正在攻击你时，可以请求警援。",
                "Request police while an NPC is attacking you.",
            ),
            Self::Wanted => (
                "零通缉时可以请求中立警援。",
                "You can request neutral police support at zero wanted level.",
            ),
            Self::Submitting | Self::Verifying => (
                "正在核对当前角色和攻击者。",
                "Identifying your character and the aggressor.",
            ),
            Self::Dispatched => (
                "游戏已登记警情，正在等待巡逻单位响应。",
                "The game registered the incident and is waiting for a patrol.",
            ),
            Self::EnRoute => (
                "巡逻车已接案，正在沿道路前往事发地点。",
                "The patrol is driving to the scene.",
            ),
            Self::Arrived => (
                "已在交战地点确认到场的警员。",
                "Officers were confirmed at the scene.",
            ),
            Self::NoPatrol => (
                "没有确认到可驾车响应的巡逻单位，可以稍后重试。",
                "No responding road patrol was confirmed. You can retry.",
            ),
            Self::Unsupported => (
                "当前游戏的警情调度接口不可用。",
                "Police dispatch is unavailable on this build.",
            ),
            Self::Unconfirmed => (
                "未能确认游戏的派遣状态，可以稍后重试。",
                "The dispatch status could not be confirmed. You can retry.",
            ),
        }
    }
}

fn progress_label(status: Status, crews: Option<CrewProgress>) -> (String, String) {
    if let Some(crews) = crews.filter(|_| status.active()) {
        if crews.fighting > 0 {
            return (
                format!("已接战 {} 人", crews.fighting),
                format!("{} officers engaged", crews.fighting),
            );
        }
        if crews.arrived > 0 {
            return (
                format!("已到场 {} 车 · 等待接战", crews.arrived),
                format!("{} cars confirmed arrived · Confirming engagement", crews.arrived),
            );
        }
        if crews.dispatched > 0 {
            let officers = crews.dispatched * response_crew_size();
            if status == Status::EnRoute {
                return (
                    format!("赶赴 · 已派 {} 车 · {officers} 人", crews.dispatched),
                    format!("En route · {} cars and {officers} officers sent", crews.dispatched),
                );
            }
            return (
                format!("已派 {} 车 · {officers} 人", crews.dispatched),
                format!("{} cars and {officers} officers sent", crews.dispatched),
            );
        }
    }
    let (zh, en) = status.label();
    (zh.into(), en.into())
}

fn progress_detail(status: Status, crews: Option<CrewProgress>) -> (String, String) {
    if let Some(crews) = crews.filter(|_| status.active()) {
        let officers = crews.dispatched * response_crew_size();
        return (
            format!("累计出动 {} 车 · {officers} 人，确认到场 {} 车。当前下车 {} 人，接战 {} 人。",
                    crews.dispatched, crews.arrived, crews.on_foot, crews.fighting),
            format!("{} patrol cars sent ({officers} officers), {} confirmed arrivals. Now {} on foot, {} engaged.",
                    crews.dispatched, crews.arrived, crews.on_foot, crews.fighting),
        );
    }
    let (zh, en) = status.detail();
    (zh.into(), en.into())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Batch {
    phase: u8,
    actual: u8,
    patrol: u8,
    armored: u8,
    air: u8,
    source: u8,
    serial: u16,
    direct: bool,
    road_reply: Option<RoadReply>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RoadReply {
    Submitted, Rejected, Unknown, NoTarget, Unavailable,
}

impl RoadReply {
    fn read(called: bool, id: i32, reason: i32) -> Self {
        match (called, reason) {
            (true, 20) if id >= 0 => Self::Submitted,
            (true, 21) if id < 0 => Self::Rejected,
            (true, _) => Self::Unknown,
            (false, 10) => Self::NoTarget,
            (false, _) => Self::Unavailable,
        }
    }

    fn text(self, menu: &Menu) -> &'static str {
        match self {
            Self::Submitted => menu.tr("已提交游戏，等待派遣", "Sent to game, awaiting dispatch"),
            Self::Rejected => menu.tr("已提交，游戏未受理", "Sent, declined by game"),
            Self::Unknown => menu.tr("已提交，游戏回执未确认", "Sent, game response unconfirmed"),
            Self::NoTarget => menu.tr("未提交，未找到有效警情目标", "Not sent, no valid incident target"),
            Self::Unavailable => menu.tr("未提交，当前无法申请增援", "Not sent, backup unavailable"),
        }
    }
}

impl Batch {
    fn decode(packed: u64) -> Option<Self> {
        Self::read(packed, direct_enabled())
    }

    fn read(packed: u64, direct: bool) -> Option<Self> {
        let [phase, actual, patrol, armored, air, source, lo, hi] = packed.to_le_bytes();
        if !(1..=6).contains(&phase) || !(1..=3).contains(&source)
            || u16::from(patrol) + u16::from(armored) + u16::from(air) > u16::from(actual)
            || (phase == 3) != (actual != 0)
        {
            return None;
        }
        Some(Self { phase, actual, patrol, armored, air, source, serial: u16::from_le_bytes([lo, hi]), direct, road_reply: None })
    }

    fn pending(self) -> bool {
        matches!(self.phase, 1 | 2)
    }

    pub(super) fn label(self, menu: &Menu) -> String {
        let source = match self.source {
            1 => menu.tr("首批", "Initial"),
            2 => menu.tr("手动增援", "Manual backup"),
            _ => menu.tr("自动增援", "Automatic backup"),
        };
        if let Some(reply) = self.road_reply {
            return format!("{source} · {}", reply.text(menu));
        }
        let state = match self.phase {
            1 if self.direct => menu.tr("正在准备车组", "Preparing patrol crews"),
            1 => menu.tr("等待调度回执", "Awaiting dispatch"),
            2 => menu.tr("调度已受理，待确认新单位", "Accepted, confirming units"),
            3 => return if menu.prefs.english {
                format!("{source} · {} officers confirmed", self.actual)
            } else {
                format!("{source} · 确认 {} 人", self.actual)
            },
            4 if self.direct => menu.tr("当前警情车组已满", "Incident crew limit reached"),
            4 => menu.tr("已达原生派遣上限", "Native dispatch limit"),
            5 => menu.tr("当前原生警情未接受请求", "Incident rejected the request"),
            _ => menu.tr("未确认新单位", "No new units confirmed"),
        };
        format!("{source} · {state}")
    }

    pub(super) fn detail(self, menu: &Menu) -> String {
        if self.phase != 3 {
            return self.label(menu);
        }
        if menu.prefs.english {
            format!("Confirmed new officers · {} patrol · {} armored · {} air.", self.patrol, self.armored, self.air)
        } else {
            format!("新确认警员 · 常规 {} · 装甲特警 {} · 空勤特警 {}。", self.patrol, self.armored, self.air)
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct RapidBatch {
    phase: u8,
    scale: u8,
    source: u8,
    vehicles: [u8; 3],
    serial: u16,
    direct: bool,
}

impl RapidBatch {
    fn decode(packet: u64) -> Option<Self> {
        Self::read(packet, direct_enabled())
    }

    fn read(packet: u64, direct: bool) -> Option<Self> {
        let [flags, road, armored, air, reserved1, reserved2, lo, hi] = packet.to_le_bytes();
        let (phase, source, scale) = (flags & 15, (flags >> 4) & 3, flags >> 6);
        if !(1..=6).contains(&phase) || !(1..=2).contains(&source) || scale == 0
            || reserved1 | reserved2 != 0
        {
            return None;
        }
        Some(Self { phase, scale, source, vehicles: [road, armored, air], serial: u16::from_le_bytes([lo, hi]), direct })
    }

    fn matches(self, batch: Batch) -> bool {
        self.direct == batch.direct && self.serial == batch.serial && self.source == batch.source
    }

    fn terminal(self) -> bool { self.phase > 1 }

    fn toast(self, menu: &Menu) -> String {
        let (title, _) = self.labels(menu);
        if !self.terminal() {
            return title;
        }
        let [road, armored, air] = self.vehicles;
        if self.direct {
            let officers = u16::from(road) * u16::from(DIRECT_OFFICERS_PER_CREW);
            return if menu.prefs.english {
                format!("{title} · {road} patrol cars · {officers} officers")
            } else {
                format!("{title} · 巡逻车 {road} 辆 · 警员 {officers} 名")
            };
        }
        if menu.prefs.english {
            format!("{title} · T{} · Patrol {road} / SWAT {armored} / Air {air}", self.scale)
        } else {
            format!("{title} · {}档 · 警车 {road} / 装甲 {armored} / 直升机 {air}", self.scale)
        }
    }

    pub(super) fn labels(self, menu: &Menu) -> (String, String) {
        let source = if self.source == 1 { menu.tr("首批", "Initial") } else { menu.tr("手动增援", "Manual backup") };
        let result = match self.phase {
            1 if self.direct => menu.tr("正在准备两辆巡逻车", "Preparing two patrol cars"),
            1 => menu.tr("正在确认", "Confirming"),
            2 => menu.tr("编成已确认", "Formation confirmed"),
            3 => menu.tr("部分确认", "Partially confirmed"),
            4 if self.direct => menu.tr("双车派遣未完成", "Two-car dispatch incomplete"),
            4 => menu.tr("未确认车组", "No units confirmed"),
            5 => menu.tr("请求未受理", "Request declined"),
            _ => menu.tr("已达派遣上限", "Dispatch limit reached"),
        };
        let [patrol, armored, air] = self.vehicles;
        let detail = if self.direct {
            let officers = u16::from(patrol) * u16::from(DIRECT_OFFICERS_PER_CREW);
            if menu.prefs.english {
                format!("Tier 1 · Confirmed patrol cars {patrol} · Officers {officers}")
            } else {
                format!("一档 · 确认巡逻车 {patrol} 辆 · 警员 {officers} 名")
            }
        } else if menu.prefs.english {
            format!("Tier {} · Confirmed vehicles · {} patrol · {} armored · {} helicopters", self.scale, patrol, armored, air)
        } else {
            format!("{}档 · 已确认车组 · 区域警车 {} · 装甲车 {} · 直升机 {}", self.scale, patrol, armored, air)
        };
        (format!("{source} · {result}"), detail)
    }
}

#[derive(Debug, Eq, PartialEq)]
struct DirectCrewProgress {
    stage: &'static str,
    detail: u8,
    failed: bool,
    cancelled: bool,
    requested: u8,
    ready: u8,
    seats: u8,
}

impl DirectCrewProgress {
    fn decode([stage, detail, officers, seats]: [u8; 4]) -> Self {
        let label = match stage & 0x3f {
            0 => "idle",
            1 => "road",
            2 => "pedestrian_point",
            3 => "officer_creation",
            4 => "vehicle_point",
            5 => "vehicle_creation",
            6 => "seating",
            7 => "other_crew",
            8 => "drive_task",
            9 => "movement",
            10 => "en_route",
            11 => "retreat",
            12 => "release",
            13 => "finished",
            _ => "unknown",
        };
        Self {
            stage: label,
            detail,
            failed: stage & 0x80 != 0,
            cancelled: stage & 0x40 != 0,
            requested: officers >> 4,
            ready: officers & 15,
            seats,
        }
    }

    fn packet(value: u64) -> [Self; 2] {
        let [a, b, c, d, e, f, g, h] = value.to_le_bytes();
        [Self::decode([a, b, c, d]), Self::decode([e, f, g, h])]
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Dismissal {
    phase: u8,
    done: [u8; 3],
    targets: [u8; 3],
    unconfirmed: u8,
}

impl Dismissal {
    fn decode(packet: u64) -> Option<Self> {
        let [phase, road, foot, air, road_target, foot_target, air_target, unconfirmed] = packet.to_le_bytes();
        let done = [road, foot, air];
        let targets = [road_target, foot_target, air_target];
        ((1..=4).contains(&phase) && done.into_iter().zip(targets).all(|(a, b)| a <= b))
            .then_some(Self { phase, done, targets, unconfirmed })
    }

    fn halted(self) -> bool { matches!(self.phase, 1..=3) }

    fn blocks_support(self, status: Status) -> bool {
        self.running() || (status.active() && self.halted())
    }

    pub(super) fn running(self) -> bool { self.phase == 1 }

    fn totals(self) -> (u16, u16) {
        let sum = |count: [u8; 3]| count.into_iter().map(u16::from).sum();
        (sum(self.done), sum(self.targets))
    }

    pub(super) fn labels(self, menu: &Menu) -> (String, String) {
        let (done, total) = self.totals();
        let name = match self.phase {
            1 => menu.tr("撤离中", "Departing"),
            2 => menu.tr("撤离已确认", "Departure confirmed"),
            3 => menu.tr("部分未确认", "Departure incomplete"),
            _ => menu.tr("遣散未受理", "Dismissal unaccepted"),
        };
        let label = if self.phase != 4 && total != 0 { format!("{name} · {done}/{total}") } else { name.to_owned() };
        let [road, foot, air] = self.done;
        let [road_target, foot_target, air_target] = self.targets;
        let unconfirmed = self.unconfirmed;
        let detail = if menu.prefs.english {
            format!("Confirmed departures · Vehicle {road}/{road_target} · On foot {foot}/{foot_target} · Air {air}/{air_target} · Unconfirmed {unconfirmed}.")
        } else {
            format!("确认离场 · 乘车 {road}/{road_target} · 步行 {foot}/{foot_target} · 空勤 {air}/{air_target} · 未确认 {unconfirmed}。")
        };
        (label, detail)
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Task {
    Probe,
    Submit,
    Monitor,
    Withdraw,
    Dismiss,
}

#[derive(Clone, Copy, Debug)]
enum GameplayBlocker {
    PausedOrUnreadable,
    Unfocused,
    MissingScript,
    NetworkScript,
    ScriptContextLost,
}

impl GameplayBlocker {
    fn decode(diagnostic: i32) -> Option<Self> {
        Some(match diagnostic {
            62 => Self::PausedOrUnreadable,
            63 => Self::Unfocused,
            64 => Self::MissingScript,
            65 => Self::NetworkScript,
            66 => Self::ScriptContextLost,
            _ => return None,
        })
    }
}

struct Job {
    task: Task,
    scale: u8,
    expires: Option<Instant>,
    not_before: Instant,
    reported_blockers: u8,
}

impl Job {
    fn new(task: Task, now: Instant) -> Self {
        let expires = (task != Task::Monitor).then(|| now + Duration::from_secs(3));
        Self {
            task,
            scale: 1,
            expires,
            not_before: now,
            reported_blockers: 0,
        }
    }

    fn record_attempt(&mut self, now: Instant, result: Option<Status>, blocker: Option<GameplayBlocker>, active_case: bool) -> bool {
        self.not_before = now + if self.task == Task::Monitor {
            MONITOR_INTERVAL
        } else {
            Duration::from_millis(20)
        };
        if result.is_none() && let Some(blocker) = blocker {
            // 脚本上下文属于这次回调。下次回调可能已经可以接管请求。
            if matches!(blocker, GameplayBlocker::MissingScript | GameplayBlocker::NetworkScript)
                && (self.task == Task::Submit || (self.task == Task::Monitor && active_case))
            {
                self.not_before = now;
            }
            let mask = 1 << blocker as u8;
            let first = self.reported_blockers & mask == 0;
            self.reported_blockers |= mask;
            return first;
        }
        true
    }
}

#[derive(Clone, Copy, Default, Eq, PartialEq, Debug)]
pub(super) enum Identity {
    #[default]
    Original,
    Officer,
    Restoring,
    Unavailable,
    Changed,
    Preparing,
    Unconfirmed,
    AlreadyOfficer,
    InheritedOnly,
    RestoreRetry,
}

impl Identity {
    fn from_native(raw: u32, diagnostic: u32) -> Self {
        match raw {
            3 if diagnostic == 14 => Self::AlreadyOfficer,
            3 if diagnostic == 15 => Self::InheritedOnly,
            0 => Self::Original,
            1 => Self::Officer,
            2 => Self::Restoring,
            4 => Self::Changed,
            5 => Self::Preparing,
            6 => Self::Unconfirmed,
            7 => Self::RestoreRetry,
            _ => Self::Unavailable,
        }
    }

    fn active(self) -> bool {
        matches!(self, Self::Officer | Self::Restoring | Self::Preparing | Self::RestoreRetry)
    }

    fn transitioning(self) -> bool {
        matches!(self, Self::Restoring | Self::Preparing)
    }

    fn label(self) -> (&'static str, &'static str) {
        match self {
            Self::Original => ("原身份", "Original identity"),
            Self::Officer => ("恢复原身份", "Restore identity"),
            Self::Restoring => ("正在恢复原身份", "Restoring original identity"),
            Self::Unavailable => ("请在可操控角色时重试", "Retry when the character is controllable"),
            Self::Changed => ("当前角色已变更", "Current character changed"),
            Self::Preparing => ("正在核对身份", "Verifying identity"),
            Self::Unconfirmed => ("身份变更待确认", "Identity change unconfirmed"),
            Self::AlreadyOfficer => ("原身份已是警员", "Original identity is already police"),
            Self::InheritedOnly => ("当前身份无法安全恢复", "Current identity has no verified restore path"),
            Self::RestoreRetry => ("重试恢复原身份", "Retry restoring identity"),
        }
    }
}

#[derive(Default)]
struct IdentityControl {
    state: Identity,
    diagnostic: u32,
    requested_until: Option<Instant>,
    next_poll: Option<Instant>,
    last_verified: Option<Instant>,
}

impl IdentityControl {
    fn pending(&self) -> bool {
        self.requested_until.is_some() || self.state.active()
    }

    fn request(&mut self, now: Instant) -> bool {
        if self.requested_until.is_some() || self.state.transitioning() {
            return false;
        }
        self.requested_until = Some(now + Duration::from_secs(3));
        self.next_poll = None;
        true
    }

    fn expire(&mut self, now: Instant) {
        if self.requested_until.is_some_and(|until| until <= now) {
            self.requested_until = None;
            if !self.state.active() {
                self.state = Identity::Unavailable;
            }
        }
    }

    fn copy_to_menu(&self, menu: &mut Menu, show_toast: bool) {
        let queued = self.requested_until.is_some();
        if menu.police_identity == self.state && menu.police_identity_queued == queued {
            return;
        }
        menu.police_identity = self.state;
        menu.police_identity_queued = queued;
        menu.revise();
        if !queued {
            let (zh, en) = match self.state {
                Identity::Officer => ("当前角色已取得警察身份", "Police identity applied to current character"),
                Identity::Original => ("已恢复原身份", "Original identity restored"),
                _ => self.state.label(),
            };
            if show_toast {
                menu.start_toast();
            }
            menu.notice(format!("警察身份 · {zh}"), format!("Police identity · {en}"));
        }
    }

    fn tick(&mut self, base: usize, now: Instant, focused: bool) {
        self.expire(now);
        if !self.pending() || self.next_poll.is_some_and(|at| at > now) {
            return;
        }
        self.next_poll = Some(now + MONITOR_INTERVAL);
        let toggle = self.requested_until.is_some() && focused;
        // SAFETY: 当前调用在经校验的游戏脚本调度中，原生侧再次检查运行上下文。
        let (accepted, observed, diagnostic, original_evidence) = unsafe {
            let accepted = mandy_v11_police_identity_step(base, i32::from(toggle)) == 1;
            let diagnostic = mandy_v11_police_identity_diagnostic();
            (accepted, Identity::from_native(mandy_v11_police_identity_status(), diagnostic), diagnostic,
                mandy_v11_police_identity_original_evidence())
        };
        if toggle && accepted {
            self.requested_until = None;
        }
        self.last_verified = (accepted && observed == Identity::Officer && diagnostic == 0).then_some(now);
        let diagnostic_changed = std::mem::replace(&mut self.diagnostic, diagnostic) != diagnostic;
        if observed != self.state || diagnostic_changed || (toggle && accepted) {
            let snapshot_readable = original_evidence & 1 != 0;
            let explicit_original_group = original_evidence & 2 != 0;
            let original_group_matches_default = original_evidence & 4 != 0;
            tracing::info!(?observed, diagnostic, toggle, accepted, snapshot_readable,
                explicit_original_group, original_group_matches_default, "mandymenu: police identity");
            self.state = observed;
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct ManualBackup {
    status: Option<Status>,
    batch: Option<Batch>,
    rapid: Option<RapidBatch>,
    dismissal: Option<Dismissal>,
    diagnostic: i32,
    reason: i32,
}

impl ManualBackup {
    fn ticking(self) -> bool {
        self.status.is_some_and(Status::active) || self.dismissal.is_some_and(Dismissal::running)
            || self.batch.is_some_and(Batch::pending)
    }
}

fn combined_hud(native: Option<PoliceHud>, manual: Option<PoliceHud>) -> Option<PoliceHud> {
    let (Some(mut native), Some(manual)) = (native, manual) else { return native.or(manual) };
    native.live |= manual.live;
    native.dispatched = native.dispatched.saturating_add(manual.dispatched);
    native.arrived = native.arrived.saturating_add(manual.arrived);
    native.fighting = native.fighting.saturating_add(manual.fighting);
    native.dead = native.dead.saturating_add(manual.dead);
    native.patrol = native.patrol.saturating_add(manual.patrol);
    native.armored = native.armored.saturating_add(manual.armored);
    native.air = native.air.saturating_add(manual.air);
    native.phase = if native.phase == PoliceHudPhase::Reinforcing
        || matches!(manual.phase, PoliceHudPhase::Preparing | PoliceHudPhase::Requesting | PoliceHudPhase::Reinforcing)
    {
        PoliceHudPhase::Reinforcing
    } else if native.fighting > 0 {
        PoliceHudPhase::Engaging
    } else if native.arrived > 0 {
        PoliceHudPhase::Arrived
    } else if manual.phase == PoliceHudPhase::EnRoute {
        PoliceHudPhase::EnRoute
    } else {
        native.phase
    };
    Some(native)
}

fn combined_dismissal(native: Option<Dismissal>, manual: Option<Dismissal>) -> Option<Dismissal> {
    let (Some(mut native), Some(manual)) = (native, manual) else { return native.or(manual) };
    native.phase = if native.running() || manual.running() {
        1
    } else if native.phase == 3 || manual.phase == 3 {
        3
    } else if native.phase == 2 || manual.phase == 2 {
        2
    } else {
        4
    };
    for i in 0..native.done.len() {
        native.done[i] = native.done[i].saturating_add(manual.done[i]);
        native.targets[i] = native.targets[i].saturating_add(manual.targets[i]);
    }
    native.unconfirmed = native.unconfirmed.saturating_add(manual.unconfirmed);
    Some(native)
}

#[derive(Clone, Copy, Default)]
struct NativeRoadReceipt {
    batch: Option<Batch>,
    calls: u32,
    returned_id: i32,
}

impl NativeRoadReceipt {
    fn returned_case(&self, reply: RoadReply, origin: Option<i32>) -> &'static str {
        if reply != RoadReply::Submitted || self.returned_id < 0 { return "none"; }
        match origin {
            Some(id) if id == self.returned_id => "same_id",
            Some(id) if id >= 0 => "other_id",
            _ => "unknown",
        }
    }

    fn read() -> Self {
        // SAFETY: 两个只读原子值由同一脚本回调在队列锁内发布。仅比较本次调用前后的变化。
        let (wave, result) = unsafe { (mandy_v3_manual_native_batch(), mandy_v3_manual_native_receipt()) };
        Self { batch: Batch::read(wave, false), calls: (result >> 32) as u32, returned_id: result as i32 }
    }
}

#[derive(Default)]
struct Queue {
    base: usize,
    status: Status,
    job: Option<Job>,
    diagnostic: Option<i32>,
    manual_reason: i32,
    unit_counts: Option<u32>,
    scene_evidence: u64,
    direct_progress: u64,
    hostility: u64,
    crews: Option<CrewProgress>,
    manual_scales: VecDeque<u8>,
    native_case: u64,
    manual_case: u64,
    manual_requested: Option<Instant>,
    manual_wait_expired: bool,
    manual_backup: ManualBackup,
    prefer_manual_receipt: bool,
    native_receipt: Option<Batch>,
    focused: bool,
    batch: Option<Batch>,
    rapid_batch: Option<RapidBatch>,
    dismissal: Option<Dismissal>,
    identity: IdentityControl,
    hud: Option<(PoliceHud, Instant)>,
    observation: ObservationLog,
}

impl Queue {
    fn reset_title(&mut self, base: usize) {
        if self.base != base {
            *self = Self {
                base,
                ..Self::default()
            };
        }
    }

    fn submit(&mut self, now: Instant, scale: u8) -> Status {
        if (self.status.active() || self.status == Status::Submitting) && !self.withdrawing()
            && !self.dismissing() && !self.dismissal.is_some_and(Dismissal::halted)
        {
            if self.manual_scales.is_empty() {
                self.manual_requested = hybrid_enabled().then_some(now);
                self.manual_wait_expired = false;
            }
            if self.manual_scales.is_empty() || !manual_crews_enabled() {
                self.manual_scales.push_back(scale);
            }
            return self.status;
        }
        if self.status.actionable() && !self.dismissal.is_some_and(Dismissal::running) {
            self.status = Status::Submitting;
            self.diagnostic = None;
            self.unit_counts = None;
            self.crews = None;
            self.manual_scales.clear();
            self.native_case = 0;
            self.manual_case = 0;
            self.manual_requested = None;
            self.manual_wait_expired = false;
            self.manual_backup = ManualBackup::default();
            self.prefer_manual_receipt = false;
            self.native_receipt = None;
            self.batch = None;
            self.rapid_batch = None;
            self.dismissal = None;
            self.hud = None;
            self.job = Some(Job { scale, ..Job::new(Task::Submit, now) });
        }
        self.status
    }

    fn wants_manual(&self) -> bool {
        let hybrid = hybrid_enabled();
        let batch = if hybrid { self.manual_backup.batch } else { self.batch };
        self.focused && !self.manual_scales.is_empty() && self.status.active() && (hybrid || self.status != Status::Verifying)
            && (!manual_crews_enabled() || !batch.is_some_and(Batch::pending))
            && !self.withdrawing() && !self.dismissing() && !self.dismissal.is_some_and(Dismissal::halted)
    }

    fn observe_manual_case(&mut self, token: u64) {
        if self.native_case != token {
            self.native_case = token;
            self.prefer_manual_receipt = false;
        }
        if self.manual_scales.is_empty() {
            self.manual_case = 0;
        } else if self.manual_case == 0 {
            self.manual_case = token;
        } else if self.manual_case != token {
            self.manual_scales.clear();
            self.manual_case = 0;
        }
    }

    fn accept_manual_backup(&mut self, backup: ManualBackup, attempted: bool) {
        if backup.batch.is_some_and(|batch| batch.source == 2) && backup.batch != self.manual_backup.batch {
            self.prefer_manual_receipt = self.native_case != 0;
            if attempted {
                self.manual_scales.clear();
                self.manual_case = 0;
            }
        }
        self.manual_backup = backup;
    }

    fn latest_receipt(&self) -> (Option<Batch>, Option<RapidBatch>) {
        if let Some(latest) = self.native_receipt {
            return (Some(latest), None);
        }
        let (batch, rapid) = if self.prefer_manual_receipt {
            (self.manual_backup.batch, self.manual_backup.rapid)
        } else {
            (self.batch, self.rapid_batch)
        };
        (batch, rapid.filter(|rapid| batch.is_some_and(|batch| rapid.matches(batch))))
    }

    fn finish_road_request(&mut self, before: NativeRoadReceipt, after: NativeRoadReceipt, reason: i32) {
        let called = before.calls != after.calls;
        let new_batch = after.batch.filter(|b| b.source == 2 && before.batch.is_none_or(|old| old.serial != b.serial));
        if !called && new_batch.is_none() {
            // 同一游戏帧或脚本暂不可用。没有提交记录，保留队首等待下一次脚本回调。
            return;
        }
        let Some(scale) = self.manual_scales.pop_front() else { return; };
        let reply = RoadReply::read(called, after.returned_id, reason);
        // 调用次数变化即已消费，异常后绝不补发同一笔；自动增援和本次手动回执独立。
        self.native_receipt = new_batch.map(|b| Batch { road_reply: Some(reply), ..b });
        let origin = self.observation.latest.map(|(f, _)| f);
        let frame = origin.unwrap_or_default();
        let returned_case = after.returned_case(reply, origin.map(|f| f.case_id));
        tracing::info!(schema = 1, session = observation_session(), case_serial = frame.case_serial,
            case_id = frame.case_id, origin_id = origin.map_or(-1, |f| f.case_id), returned_case,
            sequence = frame.sequence, game_ms = frame.game_ms,
            serial = new_batch.map_or(0, |b| b.serial), scale, native_called = called, native_calls = after.calls,
            returned_id = if called { after.returned_id } else { -1 }, reason, result = ?reply,
            remaining = self.manual_scales.len(), "mandymenu: police manual dispatch");
    }

    fn observe_batch(&mut self, packet: u64, request: i32) {
        let batch = Batch::decode(packet);
        if let Some(current) = batch
            && self.batch.is_none_or(|old| old.serial != current.serial || old.source != current.source)
        {
            if direct_enabled() && request == 2 && current.source == 2 {
                self.manual_scales.pop_front();
            }
            if request != 2 && self.status.active() {
                self.native_receipt = None;
            }
        }
        self.batch = batch.filter(|observed| {
            let failed_direct_start = direct_enabled() && request == 1 && observed.source == 1
                && self.status == Status::NoPatrol;
            self.status.active() || (!observed.pending() &&
                (failed_direct_start || self.batch.is_some_and(|previous| previous.serial == observed.serial)))
        });
    }

    fn dismiss(&mut self, now: Instant) -> bool {
        if !self.status.active() || self.withdrawing() || self.dismissing()
            || self.dismissal.is_some_and(Dismissal::running)
            || !self.display_hud(now).is_some_and(|hud| hud.live && hud.arrived > 0)
        {
            return false;
        }
        self.manual_scales.clear();
        self.job = Some(Job::new(Task::Dismiss, now));
        true
    }

    fn dismissing(&self) -> bool {
        self.job.as_ref().is_some_and(|job| job.task == Task::Dismiss)
    }

    fn withdraw(&mut self, now: Instant) -> bool {
        if !self.status.can_withdraw() || self.withdrawing() || self.dismissing() {
            return false;
        }
        self.manual_scales.clear();
        self.native_receipt = None;
        self.job = Some(Job::new(Task::Withdraw, now));
        true
    }

    fn withdrawing(&self) -> bool {
        self.job.as_ref().is_some_and(|job| job.task == Task::Withdraw)
    }

    fn expire(&mut self, now: Instant) {
        if !self.manual_scales.is_empty() && self.manual_requested.is_some_and(|start| now.saturating_duration_since(start) >= MANUAL_CASE_WAIT) {
            self.manual_scales.clear();
            self.manual_case = 0;
            self.manual_requested = None;
            self.manual_wait_expired = true;
        }
        if self
            .job
            .as_ref()
            .is_some_and(|job| job.expires.is_some_and(|at| at <= now))
        {
            if self.withdrawing() || self.dismissing() {
                self.job = Some(Job::new(Task::Monitor, now));
                tracing::info!("mandymenu: police withdrawal timed out, monitoring resumed");
            } else {
                self.job = None;
                self.status = Status::Unconfirmed;
                self.manual_scales.clear();
                self.batch = None;
                self.hud = None;
                let gameplay_blocker = self.diagnostic.and_then(GameplayBlocker::decode);
                tracing::info!(diagnostic = ?self.diagnostic, ?gameplay_blocker, "mandymenu: police script round timed out");
            }
        }
    }

    fn accept(&mut self, status: Status, now: Instant) {
        let background_cleanup = self.job.as_ref().is_some_and(|job| job.task == Task::Monitor);
        if !(direct_enabled() && background_cleanup && self.status == Status::NoPatrol && status == Status::Ready) {
            self.status = status;
        }
        if self.status.active() {
            if !self
                .job
                .as_ref()
                .is_some_and(|job| job.task == Task::Monitor)
            {
                self.job = Some(Job::new(Task::Monitor, now));
            }
        } else {
            self.job = None;
            self.manual_scales.clear();
            // 同一轮原生调用刚返回就自然结案时，保留最后一笔结果直到下次呼叫。
            self.hud = None;
        }
    }

    fn observe_dismissal(&mut self, dismissal: Option<Dismissal>, now: Instant) {
        self.dismissal = dismissal;
        let observing_late_responders = self.hostility.to_le_bytes()[4] == 1;
        if self.job.is_none() && (dismissal.is_some_and(Dismissal::running) || observing_late_responders
            || self.manual_backup.ticking())
        {
            // 本地结束后继续核对待收尾的遣散，以及同案晚到警员。
            let mut monitor = Job::new(Task::Monitor, now);
            monitor.not_before = now + MONITOR_INTERVAL;
            self.job = Some(monitor);
        }
    }

    fn record_hud(&mut self, packed: u64, now: Instant) {
        self.record_hud_frame(decode_hud(packed), now);
    }

    fn record_hud_frame(&mut self, frame: Option<PoliceHud>, now: Instant) {
        if !self.status.active() {
            self.hud = None;
        } else if let Some(hud) = frame {
            self.hud = Some((hud, now));
        }
    }

    fn display_hud(&self, now: Instant) -> Option<PoliceHud> {
        if self.status != Status::Submitting && !self.status.active() {
            return None;
        }
        let Some((mut hud, observed)) = self.hud else {
            let phase = if direct_enabled() { PoliceHudPhase::Preparing } else { PoliceHudPhase::Requesting };
            return Some(PoliceHud { phase, ..PoliceHud::default() });
        };
        if now.saturating_duration_since(observed) > HUD_LIVE_SAMPLE_TTL {
            hud.live = false;
            hud.phase = PoliceHudPhase::Stale;
            hud.arrived = 0;
            hud.fighting = 0;
        }
        if let Some(progress) = self.dismissal.filter(|state| matches!(state.phase, 1 | 3)) {
            hud.departure = Some(progress.totals());
            hud.phase = if progress.running() { PoliceHudPhase::Departing } else { PoliceHudPhase::DeparturePending };
        }
        Some(hud)
    }
}

static QUEUE: Mutex<Queue> = Mutex::new(Queue {
    base: 0,
    status: Status::Checking,
    job: None,
    diagnostic: None,
    manual_reason: 0,
    unit_counts: None,
    scene_evidence: 0,
    direct_progress: 0,
    hostility: 0,
    crews: None,
    manual_scales: VecDeque::new(),
    native_case: 0,
    manual_case: 0,
    manual_requested: None,
    manual_wait_expired: false,
    manual_backup: ManualBackup { status: None, batch: None, rapid: None, dismissal: None, diagnostic: 0, reason: 0 },
    prefer_manual_receipt: false,
    native_receipt: None,
    focused: false,
    batch: None,
    rapid_batch: None,
    dismissal: None,
    identity: IdentityControl { state: Identity::Original, diagnostic: 0, requested_until: None, next_poll: None, last_verified: None },
    hud: None,
    observation: ObservationLog::new(),
});
static PENDING: AtomicBool = AtomicBool::new(false);

// 脚本正执行游戏调用时，输入线程只投递按键，绝不等待游戏锁。结案或换标题即清空。
#[derive(Default)]
struct ManualInbox {
    base: Option<usize>,
    scales: VecDeque<u8>,
}

impl ManualInbox {
    fn sync(&mut self, queue: &Queue) {
        let active = (queue.status.active() || queue.status == Status::Submitting)
            && !queue.withdrawing() && !queue.dismissing()
            && !queue.dismissal.is_some_and(|d| d.blocks_support(queue.status));
        let base = active.then_some(queue.base);
        if self.base != base {
            self.scales.clear();
            self.base = base;
        }
    }

    fn offer(&mut self, base: usize, scale: u8) -> bool {
        if self.base != Some(base) { return false; }
        self.scales.push_back(scale);
        true
    }

    fn drain(&mut self, queue: &mut Queue) {
        self.sync(queue);
        queue.manual_scales.append(&mut self.scales);
    }
}

static MANUAL_INBOX: Mutex<ManualInbox> = Mutex::new(ManualInbox { base: None, scales: VecDeque::new() });

unsafe extern "C" {
    fn mandy_v24_police_supported(base: usize) -> i32;
    fn mandy_v24_police_step(base: usize, request: i32) -> i32;
    fn mandy_v271_police_step_tier(base: usize, request: i32, tier: i32) -> i32;
    fn mandy_v24_police_diagnostics() -> i32;
    fn mandy_v271_police_manual_reason() -> i32;
    fn mandy_v3_manual_native_receipt() -> u64;
    fn mandy_v3_manual_native_batch() -> u64;
    fn mandy_v24_police_unit_counts() -> u32;
    fn mandy_v261_police_crew_counts() -> u32;
    fn mandy_v261_police_can_top_up() -> i32;
    fn mandy_v262_police_hud() -> u64;
    fn mandy_v273_police_observation(out: *mut NativeIncidentObservation) -> i32;
    fn mandy_v273_police_officer(index: u32, out: *mut NativeOfficerObservation) -> i32;
    fn mandy_v273_police_shots(base: usize);
    fn mandy_v271_police_batch() -> u64;
    fn mandy_v271_police_rapid_batch() -> u64;
    fn mandy_v271_police_scene_evidence() -> u64;
    fn mandy_v271_police_hostility() -> u64;
    fn mandy_v12_police_hybrid_step(base: usize, request: i32, tier: i32) -> i32;
    fn mandy_v12_police_hybrid_case_ready() -> i32;
    fn mandy_v12_police_hybrid_case_token() -> u64;
    fn mandy_v12_police_direct_hud() -> u64;
    fn mandy_v12_police_direct_diagnostics() -> i32;
    fn mandy_v12_police_direct_manual_reason() -> i32;
    fn mandy_v12_police_direct_batch() -> u64;
    fn mandy_v12_police_direct_rapid_batch() -> u64;
    fn mandy_v12_police_direct_dismiss() -> u64;
    fn mandy_v12_police_direct_progress() -> u64;
    fn mandy_v271_police_dismiss() -> u64;
    fn mandy_v11_police_identity_step(base: usize, action: i32) -> i32;
    fn mandy_v11_police_identity_status() -> u32;
    fn mandy_v11_police_identity_diagnostic() -> u32;
    fn mandy_v11_police_identity_original_evidence() -> u32;
}

pub(in super::super) fn pending() -> bool {
    PENDING.load(Ordering::Relaxed)
}

fn publish(queue: &Queue) {
    if !manual_crews_enabled() && let Ok(mut inbox) = MANUAL_INBOX.lock() {
        inbox.sync(queue);
    }
    PENDING.store(queue.job.is_some() || queue.identity.pending(), Ordering::Relaxed);
}

fn unified_case(queue: &Queue, now: Instant) -> Option<u64> {
    if !matches!(queue.status, Status::Dispatched | Status::EnRoute | Status::Arrived) { return None; }
    let (frame, observed) = queue.observation.latest?;
    (frame.status == OBSERVATION_ACTIVE && frame.case_serial != 0
        && now.saturating_duration_since(observed) <= HUD_LIVE_SAMPLE_TTL)
        .then_some((u64::from(frame.case_serial) << 32) | u64::from(frame.case_id as u32))
}

pub(super) fn request(state: &mut State, base: usize) {
    if !state.v3.focused || base == 0 || !SCRIPT.hooked.load(Ordering::Relaxed) {
        set_status(&mut state.v3, Status::Unsupported, None, true);
        return;
    }
    let scale = if direct_enabled() { 1 } else { state.v3.prefs.police_response + 1 };
    let Ok(mut queue) = QUEUE.try_lock() else {
        if !manual_crews_enabled() && MANUAL_INBOX.lock().is_ok_and(|mut inbox| inbox.offer(base, scale)) {
            state.v3.notice("已排队一批手动增援。", "Manual backup queued.");
        } else {
            state.v3.notice("警务处理中，请再按一次。", "Police controls are busy. Press again.");
        }
        return;
    };
    queue.reset_title(base);
    if queue.dismissing() || queue.dismissal.is_some_and(|dismissal| dismissal.blocks_support(queue.status)) {
        state.v3.notice("本案正在结束派遣。", "Dispatch is ending for this incident.");
        return;
    }
    if state.v3.prefs.police_response == 0 && !queue.withdrawing()
        && unified_case(&queue, Instant::now()).is_some_and(super::unified_crew_client::offer) {
        state.v3.notice("已排队一批额外巡逻车增援。", "One additional patrol wave queued.");
        return;
    }
    if !manual_crews_enabled() && let Ok(mut inbox) = MANUAL_INBOX.lock() {
        inbox.drain(&mut queue);
    }
    let was_queued = !queue.manual_scales.is_empty() && manual_crews_enabled();
    let status = queue.submit(Instant::now(), scale);
    publish(&queue);
    set_status(&mut state.v3, status, queue.crews, queue.manual_scales.is_empty());
    if !queue.manual_scales.is_empty() {
        if was_queued {
            state.v3.notice("已有一批手动增援待处理。", "One manual backup request is pending.");
        } else if direct_enabled() || hybrid_enabled() {
            state.v3.notice("已申请两辆巡逻车增援。", "Requested two patrol cars as backup.");
        } else {
            state.v3.notice("已排队一批手动增援。", "Manual backup queued.");
        }
    }
}

pub(super) fn request_identity(state: &mut State, base: usize) {
    let _ = request_identity_matching(state, base, None);
}

#[cfg(test)]
pub(super) fn career_identity_request(state: &mut State, base: usize, expected: Identity) -> bool {
    request_identity_matching(state, base, Some(expected))
}

#[cfg(test)]
pub(super) fn career_cancel_identity_request(state: &mut State, base: usize) {
    let Ok(mut queue) = QUEUE.try_lock() else { return; };
    if queue.base != base || queue.identity.state.active() { return; }
    queue.identity.requested_until = None;
    publish(&queue);
    queue.identity.copy_to_menu(&mut state.v3, false);
}

fn request_identity_matching(state: &mut State, base: usize, expected: Option<Identity>) -> bool {
    if !state.v3.focused || base == 0 || !SCRIPT.hooked.load(Ordering::Relaxed) {
        state.v3.notice("请在可操控角色时切换警察身份。", "Switch police identity when the character is controllable.");
        return false;
    }
    let Ok(mut queue) = QUEUE.try_lock() else {
        state.v3.notice("警务处理中，请再按一次。", "Police controls are busy. Press again.");
        return false;
    };
    queue.reset_title(base);
    if expected.is_some_and(|expected| queue.identity.state != expected) { return false; }
    if queue.identity.request(Instant::now()) {
        publish(&queue);
        queue.identity.copy_to_menu(&mut state.v3, false);
        return true;
    }
    false
}

#[cfg(test)]
pub(super) struct CareerSnapshot {
    pub identity: Identity,
    pub identity_queued: bool,
    pub identity_verified: bool,
    pub incident: Option<super::unified_career::Incident>,
    pub requesting: bool,
}

#[cfg(test)]
pub(super) fn career_snapshot(base: usize, now: Instant) -> Option<CareerSnapshot> {
    use super::unified_career::{CaseKey, CasePhase, Incident};
    let queue = QUEUE.try_lock().ok()?;
    if queue.base != base || base == 0 { return None; }
    let incident = queue.observation.latest.and_then(|(frame, observed)| {
        if frame.case_serial == 0 || frame.case_id < 0 { return None; }
        let fresh = now.saturating_duration_since(observed) <= HUD_LIVE_SAMPLE_TTL;
        let phase = match frame.status {
            OBSERVATION_CLOSED if queue.observation.latest_resolved => CasePhase::Resolved,
            OBSERVATION_CLOSED => CasePhase::Closed,
            OBSERVATION_ACTIVE if fresh && queue.status.active() && !queue.withdrawing() && !queue.dismissing() => CasePhase::Active,
            OBSERVATION_ACTIVE | OBSERVATION_SUSPENDED => CasePhase::Suspended,
            _ => return None,
        };
        Some(Incident { key: CaseKey { session: observation_session(), token: (u64::from(frame.case_serial) << 32) | u64::from(frame.case_id as u32) }, phase })
    });
    Some(CareerSnapshot {
        identity: queue.identity.state,
        identity_queued: queue.identity.requested_until.is_some(),
        identity_verified: queue.identity.last_verified.is_some_and(|verified| now.saturating_duration_since(verified) <= HUD_LIVE_SAMPLE_TTL),
        incident,
        requesting: queue.status == Status::Submitting || queue.status.active(),
    })
}

#[cfg(test)]
pub(super) fn career_request_incident(state: &mut State, base: usize) -> bool {
    if !state.v3.focused || base == 0 || !SCRIPT.hooked.load(Ordering::Relaxed) || direct_enabled() { return false; }
    let Ok(mut queue) = QUEUE.try_lock() else { return false; };
    queue.reset_title(base);
    if !queue.status.actionable() || queue.withdrawing() || queue.dismissing()
        || queue.dismissal.is_some_and(Dismissal::running) { return false; }
    let status = queue.submit(Instant::now(), state.v3.prefs.police_response + 1);
    publish(&queue);
    set_status(&mut state.v3, status, queue.crews, false);
    status == Status::Submitting
}

pub(super) fn identity_row(menu: &Menu) -> (Row, String) {
    let identity = menu.police_identity;
    let (action_zh, action_en) = if menu.police_identity_queued {
        ("正在切换", "Switching")
    } else if identity == Identity::Original {
        ("切换身份", "Switch identity")
    } else {
        identity.label()
    };
    let detail = if identity == Identity::Officer {
        menu.tr("当前角色已取得警察身份。再次执行恢复原身份。", "The current character has police identity. Run again to restore the original identity.")
    } else if identity == Identity::InheritedOnly {
        menu.tr("当前角色使用游戏默认身份，恢复接口待核验。",
            "This character uses the game's default identity. A restore path is still under verification.")
    } else {
        menu.tr("给当前角色赋予警察身份。再次执行恢复原身份。身份独立于警情。",
            "Apply police identity to the current character. Run again to restore the original identity. This is independent of incidents.")
    };
    (Row {
        name: menu.tr("警察身份", "Police identity").into(),
        value: menu.tr(action_zh, action_en).into(),
        enabled: !menu.police_identity_queued && !identity.transitioning(),
        on: identity == Identity::Officer,
    }, detail.to_owned())
}

pub(super) fn can_dismiss(menu: &Menu) -> bool {
    super::unified_crew_client::needs_withdraw() || menu.police_status.active() && !menu.police_withdrawing && !menu.police_dismissing
        && !menu.police_dismissal.is_some_and(Dismissal::running)
        && menu.police_hud.is_some_and(|hud| hud.live && hud.arrived > 0)
}

pub(super) fn request_dismiss(state: &mut State, base: usize) {
    if state.v3.focused && super::unified_crew_client::needs_withdraw() {
        super::unified_crew_client::withdraw();
        state.v3.notice("已请求额外车组撤离。", "Additional crews requested to withdraw.");
    }
    if !state.v3.focused || base == 0 || !SCRIPT.hooked.load(Ordering::Relaxed) {
        return;
    }
    let Ok(mut queue) = QUEUE.try_lock() else { return; };
    queue.reset_title(base);
    if queue.dismiss(Instant::now()) {
        publish(&queue);
        state.v3.police_dismissing = true;
        state.v3.revise();
        state.v3.notice("正在核对同案警员。", "Verifying officers in this incident.");
    }
}

pub(super) fn request_withdraw(state: &mut State, base: usize) {
    if state.v3.focused && super::unified_crew_client::needs_withdraw() {
        super::unified_crew_client::withdraw();
        state.v3.notice("已请求额外车组撤离。", "Additional crews requested to withdraw.");
    }
    if !state.v3.focused || base == 0 || !SCRIPT.hooked.load(Ordering::Relaxed) {
        return;
    }
    let Ok(mut queue) = QUEUE.try_lock() else {
        return;
    };
    queue.reset_title(base);
    if queue.withdraw(Instant::now()) {
        publish(&queue);
        state.v3.police_withdrawing = true;
        state.v3.revise();
        state.v3.notice("正在解除警情。", "Ending the incident.");
    }
}

fn set_status(menu: &mut Menu, status: Status, crews: Option<CrewProgress>, announce: bool) {
    if menu.police_status != status || menu.police_crews != crews {
        menu.police_status = status;
        menu.police_crews = crews;
        menu.revise();
    }
    if announce {
        let (zh, en) = progress_label(status, crews);
        menu.notice(format!("呼叫警援 · {zh}"), format!("Police support · {en}"));
    }
}

pub(super) fn finish_tick(state: &mut State, base: usize, focused: bool) {
    let police_open = state.open && focused && (matches!(state.v3.nav.category, Some(6 | POLICE_TAB)) || state.v3.f4.cross_area());
    let Ok(mut queue) = QUEUE.try_lock() else {
        return;
    };
    queue.reset_title(base);
    queue.focused = focused && state.v3.focused;
    let now = Instant::now();
    queue.expire(now);
    queue.identity.expire(now);
    queue.identity.copy_to_menu(&mut state.v3, focused && !state.open);
    if queue.status == Status::Checking
        && queue.job.is_none()
        && police_open
        && base != 0
        && SCRIPT.hooked.load(Ordering::Relaxed)
    {
        queue.job = Some(Job::new(Task::Probe, now));
    }
    publish(&queue);
    let status = queue.status;
    let crews = queue.crews;
    let hud = queue.display_hud(now);
    let readings = (!direct_enabled() && queue.hud.is_some() && status.active())
        .then(|| queue.observation.summary(now))
        .flatten()
        .map(|sample| crate::overlay::PoliceReadings {
            peak: sample.peak_tier,
            dead: sample.confirmed_dead as u8,
            arrived: sample.on_scene.map(|count| count as u8),
            firing: sample.active_firing.map(|count| count as u8),
            targeted: sample.under_attack.map(|count| count as u8),
            retained: !sample.roster_verified,
        });
    let withdrawing = queue.withdrawing();
    let withdrawal_finished = state.v3.police_withdrawing && !withdrawing;
    let (batch, rapid_batch) = queue.latest_receipt();
    let batch_changed = batch != state.v3.police_batch || rapid_batch != state.v3.police_rapid_batch;
    let manual_queued = !queue.manual_scales.is_empty();
    let manual_wait_expired = std::mem::take(&mut queue.manual_wait_expired);
    let dismissing = queue.dismissing();
    let dismissal_request_finished = state.v3.police_dismissing && !dismissing;
    let dismissal = queue.dismissal;
    let dismissal_changed = dismissal != state.v3.police_dismissal;
    let silent_cleanup = dismissal.is_some_and(|value| value.totals().1 == 0)
        && rapid_batch.is_some_and(|wave| wave.direct && wave.phase == 4);
    let direct_wave_finished = batch_changed && rapid_batch.is_some_and(|wave| wave.direct && wave.terminal());
    let crew_case = unified_case(&queue, now);
    drop(queue);
    let crew_change = super::unified_crew_client::tick(crew_case, base != 0 && status.active(), now);
    if readings != state.v3.police_readings {
        state.v3.police_readings = readings;
        state.v3.revise();
    }
    if hud != state.v3.police_hud || withdrawing != state.v3.police_withdrawing
        || batch_changed || manual_queued != state.v3.police_manual_queued
        || dismissal_changed || dismissing != state.v3.police_dismissing
    {
        state.v3.police_hud = hud;
        state.v3.police_withdrawing = withdrawing;
        state.v3.police_batch = batch;
        state.v3.police_rapid_batch = rapid_batch;
        state.v3.police_manual_queued = manual_queued;
        state.v3.police_dismissal = dismissal;
        state.v3.police_dismissing = dismissing;
        if police_open {
            state.v3.revise();
        }
    }
    crate::overlay::publish_police_hud(hud, state.v3.prefs.english, readings);
    if status != state.v3.police_status || crews != state.v3.police_crews {
        let announce = !withdrawal_finished && !dismissal_changed && !batch_changed
            && (police_open || state.v3.toast_until.is_some());
        set_status(&mut state.v3, status, crews, announce);
    }
    if withdrawal_finished {
        if status.active() {
            state.v3.notice("解除警情未确认，继续跟踪本案。", "Release unconfirmed. Incident tracking continues.");
        } else {
            state.v3.notice("警情已解除。", "Incident ended.");
        }
    } else if manual_wait_expired {
        if focused && !state.open {
            state.v3.start_toast();
        }
        state.v3.notice("本次手动增援等待超时，可以再次呼叫。", "Manual backup timed out waiting. You can request it again.");
    } else if dismissal_changed && !silent_cleanup && !direct_wave_finished && let Some(dismissal) = dismissal {
        let (message, _) = dismissal.labels(&state.v3);
        state.v3.notice(&message, &message);
    } else if dismissal_request_finished && dismissal.is_none() {
        state.v3.notice("遣散尚未确认。", "Dismissal unconfirmed.");
    } else if batch_changed && let Some(batch) = batch {
        let terminal_rapid = rapid_batch.is_some_and(RapidBatch::terminal);
        if focused && !state.open && (terminal_rapid || batch.road_reply.is_some()) {
            state.v3.start_toast();
        }
        if police_open || state.v3.toast_until.is_some() {
            let message = rapid_batch.map_or_else(|| batch.label(&state.v3), |rapid| rapid.toast(&state.v3));
            state.v3.notice(&message, &message);
        }
    }
    if crew_change.changed && police_open { state.v3.revise(); }
    if let Some((zh, en)) = crew_change.notice {
        if focused && !state.open { state.v3.start_toast(); }
        state.v3.notice(zh, en);
    }
}

/// 原生调用只从受检脚本调度执行。尝试锁避免重入时等待正在运行的回调。
#[inline(never)]
pub(in super::super) fn script_tick(base: usize) {
    let Ok(mut queue) = QUEUE.try_lock() else {
        return;
    };
    if queue.base != base {
        return;
    }
    let now = Instant::now();
    queue.expire(now);
    let focused = queue.focused;
    let active_case = queue.status.active();
    if !manual_crews_enabled() && let Ok(mut inbox) = MANUAL_INBOX.lock() {
        inbox.drain(&mut queue);
    }
    queue.identity.tick(base, now, focused);
    if queue.job.as_ref().is_some_and(|job| job.task == Task::Monitor) && !direct_enabled() {
        queue.observation.poll_shots(base, now);
    }
    let Some(job) = queue.job.as_mut() else {
        publish(&queue);
        return;
    };
    if job.not_before > now {
        return;
    }
    let task = job.task;
    let submit_scale = job.scale;
    let request = match task {
        Task::Submit => 1,
        Task::Monitor if queue.wants_manual() => 2,
        Task::Withdraw => 3,
        Task::Dismiss => 4,
        _ => 0,
    };
    let hybrid = hybrid_enabled();
    let native_request = if hybrid && request == 2 { 0 } else { request };
    let before_road = (native_request == 2 && !direct_enabled()).then(NativeRoadReceipt::read);
    // SAFETY: 本函数仅由经过栈检查的游戏脚本调度函数进入；C++ 复核构建及当前线程。
    let mut status = unsafe {
        match task {
            Task::Probe => match mandy_v24_police_supported(base) {
                1 => Some(Status::Ready),
                _ => Some(Status::Unsupported),
            },
            _ if native_request == 1 || native_request == 2 => {
                let scale = if native_request == 1 { submit_scale } else { queue.manual_scales.front().copied().unwrap_or(1) };
                Status::decode(mandy_v271_police_step_tier(base, native_request, i32::from(scale)))
            }
            _ => Status::decode(mandy_v24_police_step(base, native_request)),
        }
    };
    // SAFETY: 调用只读本次原生尝试发布的诊断码。
    let diagnostic = unsafe { mandy_v24_police_diagnostics() };
    let gameplay_blocker = GameplayBlocker::decode(diagnostic);
    let report_diagnostic = queue.job.as_mut()
        .is_none_or(|job| job.record_attempt(now, status, gameplay_blocker, active_case));
    if task != Task::Probe && !direct_enabled() {
        queue.observation.capture(now, diagnostic);
    }
    let previous_manual = queue.manual_backup;
    let mut manual_hud = None;
    if hybrid && task != Task::Probe && gameplay_blocker.is_none() {
        // SAFETY: 此处仍在经过校验的脚本线程，案件代号只原子读回。
        let token = unsafe { mandy_v12_police_hybrid_case_token() };
        queue.observe_manual_case(token);
        let manual_attempt = request == 2 && !queue.manual_scales.is_empty() && token != 0
            && unsafe { mandy_v12_police_hybrid_case_ready() } != 0;
        if !manual_attempt && !previous_manual.ticking() && task == Task::Monitor {
            // SAFETY: 保留迟到回执的处理机会，不把上案的读回带入新案。
            unsafe { mandy_v12_police_hybrid_step(base, 0, 1) };
        } else if manual_attempt || previous_manual.ticking() {
            let command = if manual_attempt { 2 } else if request >= 3 { request } else { 0 };
            // SAFETY: 混合模式的原生入口验证同案、本地角色和本次实体的权属。
            let (manual, frame) = unsafe {
                let observed = Status::decode(mandy_v12_police_hybrid_step(base, command, 1));
                (ManualBackup {
                    status: observed.or(previous_manual.status),
                    batch: Batch::read(mandy_v12_police_direct_batch(), true),
                    rapid: RapidBatch::read(mandy_v12_police_direct_rapid_batch(), true),
                    dismissal: Dismissal::decode(mandy_v12_police_direct_dismiss()),
                    diagnostic: mandy_v12_police_direct_diagnostics(),
                    reason: mandy_v12_police_direct_manual_reason(),
                }, decode_hud(mandy_v12_police_direct_hud()))
            };
            queue.accept_manual_backup(manual, manual_attempt);
            manual_hud = frame;
        }
        if !status.is_some_and(Status::active) && queue.manual_backup.status.is_some_and(Status::active) {
            status = queue.manual_backup.status;
        }
    }
    let manual_changed = previous_manual != queue.manual_backup;
    // SAFETY: 这些接口仅原子读回诊断及同案聚合数量。
    let (manual_reason, counts, crews, packed_hud, packed_batch, packed_rapid,
        packed_dismissal, scene_evidence, hostility, direct_progress) = unsafe {
        (mandy_v271_police_manual_reason(), mandy_v24_police_unit_counts(),
         if direct_enabled() {
             CrewProgress::decode_response(mandy_v261_police_crew_counts(), mandy_v261_police_can_top_up() == 1, true)
         } else {
             CrewProgress::decode(mandy_v261_police_crew_counts(), mandy_v261_police_can_top_up() == 1)
         },
         mandy_v262_police_hud(), mandy_v271_police_batch(), mandy_v271_police_rapid_batch(),
         mandy_v271_police_dismiss(), mandy_v271_police_scene_evidence(), mandy_v271_police_hostility(),
         if direct_enabled() || (hybrid && queue.manual_backup.batch.is_some()) {
             mandy_v12_police_direct_progress()
         } else {
             0
         })
    };
    let diagnostics_changed = queue.diagnostic.replace(diagnostic) != Some(diagnostic) && report_diagnostic;
    let manual_reason_changed = std::mem::replace(&mut queue.manual_reason, manual_reason) != manual_reason;
    let counts_changed = queue.unit_counts.replace(counts) != Some(counts);
    let scene_changed = std::mem::replace(&mut queue.scene_evidence, scene_evidence) != scene_evidence;
    let hostility_changed = std::mem::replace(&mut queue.hostility, hostility) != hostility;
    let direct_progress_changed = std::mem::replace(&mut queue.direct_progress, direct_progress) != direct_progress;
    let crews_changed = queue.crews != crews;
    queue.crews = crews;
    let previous_hud = queue.hud.map(|(hud, _)| hud);
    let mut changed = diagnostics_changed || manual_reason_changed || counts_changed || crews_changed ||
        scene_changed || hostility_changed || direct_progress_changed || manual_changed;
    if let Some(before) = before_road {
        let after = NativeRoadReceipt::read();
        queue.finish_road_request(before, after, manual_reason);
    }
    if let Some(status) = status {
        let previous_status = queue.status;
        queue.accept(status, now);
        changed |= queue.status != previous_status;
        if hybrid {
            queue.record_hud_frame(combined_hud(decode_hud(packed_hud), manual_hud), now);
        } else {
            queue.record_hud(packed_hud, now);
        }
        let previous_batch = queue.batch;
        queue.observe_batch(packed_batch, native_request);
        if previous_manual.batch == queue.manual_backup.batch && queue.batch.is_some_and(|batch|
            previous_batch.is_none_or(|previous| previous.serial != batch.serial || previous.source != batch.source))
        {
            queue.prefer_manual_receipt = false;
        }
        let rapid_batch = RapidBatch::decode(packed_rapid);
        changed |= previous_batch != queue.batch || queue.rapid_batch != rapid_batch;
        queue.rapid_batch = rapid_batch;
        // 组装失败的回收走后台，不成为原生警情的遣散状态。
        let manual_dismissal = queue.manual_backup.dismissal.filter(|value| value.totals().1 != 0);
        let dismissal = combined_dismissal(Dismissal::decode(packed_dismissal), manual_dismissal);
        changed |= queue.dismissal != dismissal;
        queue.observe_dismissal(dismissal, now);
        changed |= previous_hud != queue.hud.map(|(hud, _)| hud);
        publish(&queue);
    }
    if changed {
        let [assigned, cars, on_scene, fighting] = counts.to_le_bytes();
        let [threats_alive, attacking_player, attacking_officers, idle_nearby, alive_away, unknown, scene, fleeing] =
            scene_evidence.to_le_bytes();
        let fleeing = (fleeing != u8::MAX).then_some(fleeing);
        let [police_attacking_player, police_attacking_vehicle, stopped_for_hostility, roster_verified, late_watch, ..] =
            hostility.to_le_bytes();
        let direct_crews = (direct_progress != 0).then(|| DirectCrewProgress::packet(direct_progress));
        let manual_backup = hybrid.then_some(queue.manual_backup);
        tracing::info!(status = ?queue.status, diagnostic, ?gameplay_blocker, manual_reason, assigned, cars, on_scene, fighting, ?crews, ?direct_crews, ?manual_backup,
            threats_alive, attacking_player, attacking_officers, idle_nearby, alive_away, unknown, scene, ?fleeing,
            police_attacking_player, police_attacking_vehicle, stopped_for_hostility, roster_verified, late_watch,
            rapid_batch = ?queue.rapid_batch, hud = ?queue.hud.map(|(hud, _)| hud), "mandymenu: police dispatch");
    }
}

pub(super) fn incident_status(menu: &Menu) -> (&'static str, &'static str) {
    if menu.police_withdrawing {
        return ("正在解除", "Ending incident");
    }
    let Some(hud) = menu.police_hud else {
        return if menu.police_status == Status::Ready {
            ("待命", "Standing by")
        } else {
            menu.police_status.label()
        };
    };
    match hud.phase {
        PoliceHudPhase::Requesting => ("正在请求", "Requesting"),
        PoliceHudPhase::Preparing => ("正在准备车组", "Preparing patrol crews"),
        PoliceHudPhase::EnRoute => ("正在赶赴", "En route"),
        PoliceHudPhase::Arrived => ("警员在场", "Officers on scene"),
        PoliceHudPhase::Engaging => ("接战中", "Engaging"),
        PoliceHudPhase::Reinforcing if hud.fighting > 0 => ("接战 · 增援中", "Engaging · Reinforcing"),
        PoliceHudPhase::Reinforcing => ("增援中", "Reinforcing"),
        PoliceHudPhase::Stale => ("警情进行中", "Incident active"),
        PoliceHudPhase::Unavailable => ("等待巡逻单位", "Waiting for patrol units"),
        PoliceHudPhase::Rappelling => ("正在索降", "Rappelling"),
        PoliceHudPhase::Departing => ("撤离中", "Departing"),
        PoliceHudPhase::DeparturePending => ("撤离待确认", "Departure incomplete"),
    }
}

pub(super) fn dashboard(menu: &Menu) -> crate::overlay::F4PoliceSummary {
    let (status_zh, status_en) = incident_status(menu);
    let title = format!("{} · {}", menu.tr("警援指挥", "Dispatch"), menu.tr(status_zh, status_en));
    let Some(hud) = menu.police_hud.filter(|hud| hud.live) else {
        return crate::overlay::F4PoliceSummary {
            title, metrics: Vec::new(),
            detail: menu.tr("F11 原生首呼，再按申请手动增援。", "F11 starts native dispatch; press again to request backup.").into(),
        };
    };
    let readings = menu.police_readings;
    let show = |value: Option<u8>| value.map_or_else(|| "—".into(), |count| count.to_string());
    let metrics = vec![
        (menu.tr("最近批次", "Wave").into(), menu.police_batch.filter(|batch| batch.serial != 0).map_or_else(|| "—".into(), |batch| batch.serial.to_string())),
        (menu.tr("原生已派", "Dispatched").into(), hud.dispatched.to_string()),
        (menu.tr("确认在场", "On scene").into(), show(readings.and_then(|reading| reading.arrived))),
        (menu.tr("主动开火", "Firing").into(), show(readings.and_then(|reading| reading.firing))),
        (menu.tr("被攻击", "Targeted").into(), show(readings.and_then(|reading| reading.targeted))),
        (menu.tr("累计阵亡", "Fallen").into(), show(readings.map(|reading| reading.dead))),
    ];
    let tier = readings.and_then(|value| value.peak).unwrap_or(hud.tier).min(5) as usize;
    let mut detail = format!("{}{}   {} {} / {} {} / {} {}", "★".repeat(tier), "☆".repeat(5-tier),
        menu.tr("常规", "Patrol"), hud.patrol, menu.tr("装甲", "Armor"), hud.armored, menu.tr("空勤", "Air"), hud.air);
    if let Some(extra) = super::unified_crew_client::detail(menu.prefs.english) {
        detail.push_str("  ·  ");
        detail.push_str(&extra);
    }
    crate::overlay::F4PoliceSummary { title, metrics, detail }
}

pub(super) fn render(menu: &Menu) -> (Row, String) {
    let status = menu.police_status;
    let crews = menu.police_crews;
    let (mut zh, mut en) = progress_label(status, crews);
    if status.active() {
        (zh, en) = if menu.police_manual_queued && manual_crews_enabled() {
            ("已申请增援".into(), "Backup requested".into())
        } else if menu.police_manual_queued {
            ("增援已排队".into(), "Backup queued".into())
        } else {
            ("申请增援".into(), "Request backup".into())
        };
    }
    let row = Row {
        name: menu.tr("呼叫警援", "Request police support").into(),
        value: menu.tr(&zh, &en).into(),
        enabled: !menu.police_withdrawing && !menu.police_dismissing
            && !menu.police_dismissal.is_some_and(|dismissal| dismissal.blocks_support(status)) && status != Status::Checking
            && (status.actionable() || status.active()),
        on: false,
    };
    let (mut zh, mut en) = progress_detail(status, crews);
    if status.active() {
        if manual_crews_enabled() {
            zh += " 再按呼叫键为本案增派两辆巡逻车。";
            en += " Press the support shortcut again to request two more patrol cars.";
        } else {
            if crews.is_none_or(|c| c.dispatched == 0) {
                zh.clear();
                en.clear();
            } else {
                zh.push(' ');
                en.push(' ');
            }
            zh += "再次按呼叫键，每次都向游戏申请增援。实际出警由游戏决定。";
            en += "Each press requests backup. The game decides which units respond.";
        }
    }
    let mut detail = menu.tr(&zh, &en).to_owned();
    if let Some(extra) = super::unified_crew_client::detail(menu.prefs.english) {
        detail.push(' ');
        detail.push_str(&extra);
        detail.push_str(menu.tr(" 额外车组以首次手动增援时的位置为现场，交战由游戏敌对关系决定。", " Additional crews use the first manual request location; combat follows game relationships."));
    }
    (row, detail)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn submit_can_retry_next_hook_after_empty_or_network_script_context() {
        let now = Instant::now();
        let next_hook = now + Duration::from_millis(1);
        for diagnostic in [64, 65] {
            let mut queue = Queue::default();
            assert_eq!(queue.submit(now, 1), Status::Submitting);
            let job = queue.job.as_mut().unwrap();
            let blocker = GameplayBlocker::decode(diagnostic);
            assert!(job.record_attempt(now, None, blocker, false));
            assert!(job.not_before <= next_hook, "diagnostic {diagnostic}");
            assert_eq!(job.expires, Some(now + Duration::from_secs(3)));
            assert!(!job.record_attempt(now, None, blocker, false));

            job.record_attempt(next_hook, Some(Status::Verifying), None, false);
            assert!(job.not_before > next_hook);
            assert_eq!(queue.status, Status::Submitting);
            queue.accept(Status::Verifying, next_hook);
            assert!(queue.job.as_ref().is_some_and(|job| job.task == Task::Monitor));
        }
    }

    #[test]
    fn only_pending_or_active_cases_retry_immediately_after_script_context_block() {
        let now = Instant::now();
        let mut submit = Job::new(Task::Submit, now);
        for diagnostic in [62, 63, 29] {
            submit.record_attempt(now, None, GameplayBlocker::decode(diagnostic), false);
            assert_eq!(submit.not_before, now + Duration::from_millis(20));
        }
        let missing = GameplayBlocker::decode(64);
        submit.record_attempt(now, Some(Status::Ready), missing, false);
        assert_eq!(submit.not_before, now + Duration::from_millis(20));

        let mut monitor = Job::new(Task::Monitor, now);
        monitor.record_attempt(now, None, missing, false);
        assert_eq!(monitor.not_before, now + MONITOR_INTERVAL);
        monitor.record_attempt(now, None, missing, true);
        assert_eq!(monitor.not_before, now);
    }

    #[test]
    fn observation_trace_keeps_keys_and_logs_single_sample_state_changes() {
        #[derive(Clone, Default)]
        struct Capture(std::sync::Arc<Mutex<Vec<u8>>>);

        impl std::io::Write for Capture {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(bytes);
                Ok(bytes.len())
            }

            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }

        let capture = Capture::default();
        let writer = capture.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .without_time()
            .with_writer(move || writer.clone())
            .finish();
        let now = Instant::now();
        let mut log = ObservationLog::new();
        let mut previous = None;
        let mut case = NativeIncidentObservation {
            case_serial: 4, case_id: 12, sequence: 1, game_ms: 800,
            status: OBSERVATION_ACTIVE, native_tier: 2, peak_tier: 2,
            ..NativeIncidentObservation::default()
        };
        let mut officer = NativeOfficerObservation {
            officer_id: 1, officer_handle: 200, presence: 1, roster: 1,
            target: 2, target_handle: 300, combat_task: 7, fire: 1,
            ..NativeOfficerObservation::default()
        };
        tracing::subscriber::with_default(subscriber, || {
            log.log_summary(case, now);
            record_officer_log(&mut previous, case, officer, now);
            case.sequence = 2;
            case.shot_max_interval_ms = 400;
            officer.shot_max_interval_ms = 400;
            let next = now + Duration::from_millis(200);
            log.log_summary(case, next);
            record_officer_log(&mut previous, case, officer, next);
            case.sequence = 3;
            case.native_tier = 3;
            case.peak_tier = 3;
            officer.target = 3;
            officer.target_handle = 301;
            officer.combat_task = -1;
            officer.attacker_count = 1;
            officer.attackers[0] = NativeAttacker { handle: 502, target: 3 };
            let next = now + Duration::from_millis(400);
            log.log_summary(case, next);
            record_officer_log(&mut previous, case, officer, next);
        });
        let text = String::from_utf8(capture.0.lock().unwrap().to_vec()).unwrap();
        let summaries: Vec<_> = text.lines().filter(|line| line.contains("mandymenu: police incident observation")).collect();
        let officers: Vec<_> = text.lines().filter(|line| line.contains("mandymenu: police officer observation")).collect();
        let attack = text.lines().find(|line| line.contains("mandymenu: police officer attacker")).unwrap();
        assert_eq!(summaries.len(), 2);
        assert_eq!(officers.len(), 2);
        for line in [summaries[1], officers[1], attack] {
            assert!(line.contains("schema=1 session=") && line.contains("case_serial=4 case_id=12 sequence=3 game_ms=800"));
        }
        assert!(summaries[1].contains("native_tier=3 peak_tier=3"));
        assert!(officers[1].contains("presence=\"on_scene\" roster=\"listed\""));
        assert!(officers[1].contains("combat_task=-1 target_kind=\"vehicle\" target_handle=301"));
        assert!(attack.contains("officer_id=1 officer_handle=200 attacker_handle=502 target_kind=\"vehicle\""));
    }

    #[test]
    fn observation_summary_keeps_unknown_zero_counts_and_separate_positive_counts() {
        let now = Instant::now();
        let uncertain = NativeIncidentObservation {
            case_serial: 1, case_id: 7, sequence: 1, status: OBSERVATION_ACTIVE, tracked: 3,
            presence_unknown: 1, fire_unknown: 2, native_tier: -1, peak_tier: 3,
            ..NativeIncidentObservation::default()
        };
        let mut log = ObservationLog::new();
        log.latest = Some((uncertain, now));
        let sample = log.summary(now).unwrap();
        assert_eq!((sample.on_scene, sample.active_firing, sample.under_attack), (None, None, None));
        assert_eq!((sample.native_tier, sample.peak_tier), (None, Some(3)));

        log.latest = Some((NativeIncidentObservation {
            on_scene: 2, active_firing: 1, under_attack: 1, ..uncertain
        }, now));
        let sample = log.summary(now).unwrap();
        assert_eq!((sample.on_scene, sample.active_firing, sample.under_attack), (Some(2), Some(1), Some(1)));
        assert_eq!((sample.presence_unknown, sample.fire_unknown, sample.attack_scan_complete), (1, Some(2), false));
        let stale = log.summary(now + Duration::from_secs(3)).unwrap();
        assert_eq!((stale.on_scene, stale.active_firing, stale.under_attack), (None, None, None));

        log.latest = Some((NativeIncidentObservation {
            presence_unknown: 0, fire_unknown: 0, attack_scan_complete: 1, ..uncertain
        }, now));
        let sample = log.summary(now).unwrap();
        assert_eq!((sample.on_scene, sample.active_firing, sample.under_attack), (Some(0), Some(0), Some(0)));
    }

    #[test]
    fn native_report_and_dispatch_state_contracts() {
        unsafe extern "C" {
            fn mandy_v24_police_test() -> i32;
        }
        // SAFETY: 原生测试只使用合成警情与车组。
        assert_eq!(unsafe { mandy_v24_police_test() }, 0);
    }

    #[test]
    fn request_only_consumes_once_during_dispatch_and_arrival() {
        let mut queue = Queue::default();
        let now = Instant::now();
        assert_eq!(queue.submit(now, 1), Status::Submitting);
        let expires = queue.job.as_ref().unwrap().expires;
        assert_eq!(
            queue.submit(now + Duration::from_secs(1), 1),
            Status::Submitting
        );
        assert_eq!(queue.job.as_ref().unwrap().expires, expires);
        assert_eq!(Status::decode(10), Some(Status::Verifying));
        queue.accept(Status::Verifying, now);
        queue.expire(now + Duration::from_secs(4));
        assert_eq!(
            queue.submit(now + Duration::from_secs(4), 1),
            Status::Verifying
        );
        queue.accept(Status::Dispatched, now + Duration::from_secs(5));
        let expires = queue.job.as_ref().unwrap().expires;
        queue.accept(Status::EnRoute, now + Duration::from_secs(18));
        assert_eq!(queue.job.as_ref().unwrap().expires, expires);
        queue.accept(Status::Arrived, now + Duration::from_secs(19));
        assert_eq!(queue.submit(now + Duration::from_secs(20), 1), Status::Arrived);
        queue.accept(Status::Ready, now + Duration::from_secs(30));
        assert!(queue.job.is_none());
    }

    #[test]
    fn stale_requests_and_native_rejections_do_not_show_dispatch() {
        let mut queue = Queue::default();
        let now = Instant::now();
        queue.submit(now, 1);
        assert_eq!(Status::decode(0), None);
        queue.expire(now + Duration::from_secs(4));
        assert_eq!(queue.status, Status::Unconfirmed);
        assert!(queue.job.is_none());
        queue.submit(now, 1);
        queue.accept(Status::Wanted, now);
        assert_eq!(queue.status, Status::Wanted);
        assert!(queue.job.is_none());
        queue.reset_title(1);
        assert_eq!(queue.status, Status::Checking);
    }

    #[test]
    fn hud_packet_requires_active_and_consistent_native_readback() {
        let sample = u64::from_le_bytes([7, 4, 3, 2, 5, 2, 0, 0xbc]);
        let hud = decode_hud(sample).unwrap();
        assert_eq!((hud.tier, hud.live, hud.phase), (4, true, PoliceHudPhase::Engaging));
        assert_eq!((hud.dispatched, hud.arrived, hud.fighting, hud.dead), (7, 4, 3, 2));
        assert_eq!((hud.patrol, hud.armored, hud.air), (5, 2, 0));
        assert!(decode_hud(sample ^ (1 << 63)).is_none());
        assert!(decode_hud(u64::from_le_bytes([4, 4, 5, 0, 4, 0, 0, 0xba])).is_none());
        let distant = decode_hud(u64::from_le_bytes([1, 0, 1, 0, 1, 0, 0, 0xba])).unwrap();
        assert_eq!((distant.arrived, distant.fighting), (0, 1));
        assert!(decode_hud(u64::from_le_bytes([4, 0, 0, 0, 4, 2, 0, 0x82])).is_none());
        assert!(decode_hud(u64::from_le_bytes([4, 0, 0, 0, 4, 0, 0, 0x86])).is_none());
        let stale = decode_hud(u64::from_le_bytes([4, 4, 4, 2, 4, 0, 0, 0xd2])).unwrap();
        assert!(!stale.live);
        assert_eq!((stale.arrived, stale.fighting, stale.dead), (0, 0, 2));
    }

    #[test]
    fn hud_follows_the_request_and_case_without_owning_menu_input() {
        let mut queue = Queue::default();
        let now = Instant::now();
        let phase = if direct_enabled() { PoliceHudPhase::Preparing } else { PoliceHudPhase::Requesting };
        let first_hud = Some(PoliceHud { phase, ..PoliceHud::default() });
        assert!(queue.display_hud(now).is_none());
        queue.submit(now, 1);
        assert_eq!(queue.display_hud(now), first_hud);
        queue.accept(Status::Arrived, now);
        queue.record_hud(u64::from_le_bytes([4, 4, 3, 0, 4, 0, 0, 0xba]), now);
        let first = queue.display_hud(now).unwrap();
        assert_eq!((first.tier, first.live, first.fighting), (2, true, 3));
        queue.record_hud(0, now + Duration::from_secs(1));
        let stale = queue.display_hud(now + Duration::from_secs(5)).unwrap();
        assert_eq!((stale.tier, stale.live, stale.dispatched), (2, false, 4));
        assert_eq!(stale.phase, PoliceHudPhase::Stale);
        queue.accept(Status::Ready, now);
        assert!(queue.display_hud(now).is_none());
        queue.submit(now, 1);
        assert_eq!(queue.display_hud(now), first_hud);
        queue.expire(now + Duration::from_secs(4));
        assert!(queue.display_hud(now).is_none());
        queue.reset_title(1);
        assert!(queue.display_hud(now).is_none());
    }

    #[test]
    fn withdrawal_keeps_the_hud_until_confirmed_and_can_retry() {
        let mut queue = Queue::default();
        let now = Instant::now();
        assert!(!queue.withdraw(now));
        queue.accept(Status::Arrived, now);
        queue.record_hud(u64::from_le_bytes([4, 4, 3, 0, 4, 0, 0, 0xba]), now);
        assert!(queue.withdraw(now));
        assert!(!queue.withdraw(now));
        assert_eq!(queue.submit(now, 1), Status::Arrived);
        assert_eq!(queue.display_hud(now).unwrap().fighting, 3);
        let retry = now + Duration::from_secs(4);
        queue.expire(retry);
        assert!(!queue.withdrawing());
        assert_eq!(queue.display_hud(retry).unwrap().phase, PoliceHudPhase::Stale);
        assert!(queue.withdraw(retry));
        queue.accept(Status::Ready, retry);
        assert!(queue.display_hud(retry).is_none());
        assert!(!queue.withdrawing());
    }

    #[test]
    fn crew_observations_differentiate_arrival_and_combat() {
        let partial = u32::from_le_bytes([2, 2, 8, 6]);
        let mut menu = Menu::load(&[]);
        menu.prefs.english = false;
        menu.police_status = Status::Arrived;
        menu.police_crews = CrewProgress::decode(partial, true);
        let (row, detail) = render(&menu);
        assert_eq!(row.value, "申请增援");
        assert!(row.enabled);
        assert!(detail.contains("2 车"));
        assert!(detail.contains(&format!("{} 人", 2 * response_crew_size())));

        menu.police_crews = CrewProgress::decode(partial, false);
        assert!(render(&menu).0.enabled);
        menu.police_crews = CrewProgress::decode(u32::from_le_bytes([3, 3, 0, 0]), false);
        let (row, _) = render(&menu);
        assert_eq!(row.value, "申请增援");
        assert!(row.enabled);
        assert!(CrewProgress::decode(u32::MAX, false).is_none());
        assert!(CrewProgress::decode(u32::from_le_bytes([4, 0, 0, 0]), false).is_none());
        assert!(CrewProgress::decode(u32::from_le_bytes([3, 2, 4, 5]), false).is_none());
    }

    #[test]
    fn manual_backup_wait_expires_without_ending_the_native_case() {
        let now = Instant::now();
        let mut queue = Queue { manual_scales: [1].into(), manual_requested: Some(now), ..Queue::default() };
        queue.accept(Status::Dispatched, now);
        queue.expire(now + MANUAL_CASE_WAIT - Duration::from_millis(1));
        assert_eq!(queue.manual_scales.front().copied(), Some(1));
        queue.expire(now + MANUAL_CASE_WAIT);
        assert!(queue.manual_scales.is_empty() && queue.manual_wait_expired);
        assert_eq!(queue.status, Status::Dispatched);
    }

    #[test]
    fn queued_manual_backup_cannot_cross_case_generations() {
        let mut queue = Queue { manual_scales: [1].into(), ..Queue::default() };
        queue.observe_manual_case(0);
        assert_eq!(queue.manual_scales.front().copied(), Some(1));
        queue.observe_manual_case(7);
        assert_eq!(queue.manual_case, 7);
        queue.observe_manual_case(7);
        assert_eq!(queue.manual_scales.front().copied(), Some(1));
        queue.prefer_manual_receipt = true;
        queue.observe_manual_case(8);
        assert!(queue.manual_scales.is_empty());
        assert!(!queue.prefer_manual_receipt);
        assert_eq!(queue.manual_case, 0);
    }

    #[test]
    fn manual_and_native_receipts_keep_independent_identity_and_counts() {
        let packed = u64::from_le_bytes([3, 4, 4, 0, 0, 2, 7, 0]);
        let native = Batch::read(packed, false).unwrap();
        let manual = Batch::read(packed, true).unwrap();
        let rapid = RapidBatch::read(u64::from_le_bytes([0x62, 2, 0, 0, 0, 0, 7, 0]), true).unwrap();
        assert!(rapid.matches(manual));
        assert!(!rapid.matches(native));
        let native = decode_hud(u64::from_le_bytes([2, 1, 1, 0, 2, 0, 0, 0xbc]));
        let manual = decode_hud(u64::from_le_bytes([4, 0, 0, 0, 4, 0, 0, 0x99]));
        let frame = combined_hud(native, manual).unwrap();
        assert_eq!((frame.dispatched, frame.arrived, frame.fighting, frame.tier), (6, 1, 1, 4));
        assert_eq!(frame.phase, PoliceHudPhase::Engaging);
    }

    #[test]
    fn direct_progress_reports_both_crews_and_the_failing_stage() {
        let [first, second] = DirectCrewProgress::packet(u64::from_le_bytes([0x83, 2, 0x21, 0, 0x46, 0, 0x22, 1]));
        assert_eq!(first, DirectCrewProgress {
            stage: "officer_creation", detail: 2, failed: true, cancelled: false, requested: 2, ready: 1, seats: 0,
        });
        assert_eq!(second, DirectCrewProgress {
            stage: "seating", detail: 0, failed: false, cancelled: true, requested: 2, ready: 2, seats: 1,
        });
    }

    #[test]
    fn failed_direct_wave_keeps_its_result_during_background_cleanup() {
        let now = Instant::now();
        let mut queue = Queue::default();
        queue.submit(now, 1);
        queue.accept(Status::Verifying, now);
        queue.observe_batch(u64::from_le_bytes([1, 0, 0, 0, 0, 1, 1, 0]), 1);
        queue.accept(Status::NoPatrol, now);
        queue.observe_batch(u64::from_le_bytes([6, 0, 0, 0, 0, 1, 1, 0]), 0);
        let cleanup = Dismissal::decode(u64::from_le_bytes([1, 0, 0, 0, 0, 0, 0, 1]));
        queue.observe_dismissal(cleanup, now);
        queue.accept(Status::Ready, now);
        let expected = if direct_enabled() { Status::NoPatrol } else { Status::Ready };
        assert_eq!(queue.status, expected);
        assert_eq!(queue.batch.unwrap().phase, 6);
        assert!(queue.display_hud(now).is_none());
    }

    #[test]
    fn direct_response_counts_multiple_complete_waves() {
        let two_waves = u32::from_le_bytes([4, 3, 6, 4]);
        let crews = CrewProgress::decode_response(two_waves, true, true).unwrap();
        assert_eq!((crews.dispatched, crews.arrived, crews.on_foot, crews.fighting), (4, 3, 6, 4));
        assert!(CrewProgress::decode(two_waves, true).is_none());
        assert!(CrewProgress::decode_response(u32::from_le_bytes([2, 3, 4, 4]), true, true).is_none());
        assert!(CrewProgress::decode_response(u32::from_le_bytes([2, 1, 5, 0]), true, true).is_none());
    }

    fn road_response(serial: u8, calls: u32, returned_id: i32) -> NativeRoadReceipt {
        let packet = u64::from_le_bytes([2, 0, 0, 0, 0, 2, serial, 0]);
        NativeRoadReceipt { batch: Batch::read(packet, false), calls, returned_id }
    }

    #[test]
    fn road_receipts_use_the_police_tab_and_existing_call_binding() {
        if manual_crews_enabled() { return; }
        let mut st = super::super::v34_layout_tests::ui_state(POLICE_TAB);
        st.v3.police_status = Status::Arrived;
        st.v3.bindings = Bindings::decode("police_support=F11\n");
        st.v3.police_hud = Some(PoliceHud {
            live: true, phase: PoliceHudPhase::Engaging, dispatched: 5, arrived: 1, patrol: 5, tier: 2, ..Default::default()
        });
        st.stack[0].1 = 2;
        for (i, (reply, zh, en)) in [
            (RoadReply::Submitted, "已提交游戏，等待派遣", "Sent to game"),
            (RoadReply::Rejected, "已提交，游戏未受理", "declined by game"),
            (RoadReply::NoTarget, "未提交，未找到有效警情目标", "no valid incident"),
            (RoadReply::Unknown, "已提交，游戏回执未确认", "response unconfirmed"),
        ].into_iter().enumerate() {
            let batch = Batch { road_reply: Some(reply), ..road_response(3, 1, 0).batch.unwrap() };
            st.v3.police_batch = Some(batch);
            for (english, expected, lang) in [(false, zh, "zh"), (true, en, "en")] {
                st.v3.prefs.english = english;
                let label = batch.label(&st.v3);
                st.v3.notice(&label, &label);
                let frame = super::super::v34_layout_tests::ui_snap(&st, 1080, &format!("f11-{lang}-{i}"));
                assert_eq!(frame.shortcut, Some((2, Some("F11".into()))));
                assert!(frame.rows[5].value.contains(expected));
                assert!(frame.note.contains(expected));
                assert!(frame.detail.contains(if english { "Each press" } else { "每次都向游戏申请增援" }));
                assert!(frame.rows[2].enabled);
            }
        }
    }

    #[test]
    fn returned_case_identity_depends_on_the_current_call_only() {
        let after = road_response(2, 5, 0);
        assert_eq!(after.returned_case(RoadReply::Submitted, Some(0)), "same_id");
        assert_eq!(after.returned_case(RoadReply::Submitted, Some(3)), "other_id");
        assert_eq!(after.returned_case(RoadReply::Submitted, None), "unknown");
        assert_eq!(after.returned_case(RoadReply::NoTarget, Some(0)), "none");
    }

    #[test]
    fn native_queue_stops_on_withdrawal_and_clears_contended_input() {
        let now = Instant::now();
        let mut queue = Queue { base: 7, focused: true, ..Queue::default() };
        let mut inbox = ManualInbox::default();
        queue.accept(Status::Arrived, now);
        inbox.sync(&queue);
        assert!(!inbox.offer(9, 3));
        assert!(inbox.offer(7, 1) && inbox.offer(7, 2));
        inbox.drain(&mut queue);
        assert_eq!(queue.manual_scales, [1, 2]);
        assert!(inbox.offer(7, 3));
        assert!(queue.withdraw(now));
        inbox.sync(&queue);
        assert!(!inbox.offer(7, 3));
        assert!(queue.manual_scales.is_empty() && inbox.scales.is_empty());
        queue.accept(Status::Ready, now);
        queue.accept(Status::Verifying, now);
        inbox.drain(&mut queue);
        assert!(!queue.wants_manual());
    }

    #[test]
    fn road_call_counter_separates_native_rejection_and_no_target_from_last_success() {
        let now = Instant::now();
        let mut queue = Queue { focused: true, ..Queue::default() };
        queue.accept(Status::Arrived, now);
        let mut before = NativeRoadReceipt::default();
        for (i, (counter, id, reason, expected)) in [
            (1, 0, 20, RoadReply::Submitted), (1, 0, 10, RoadReply::NoTarget),
            (2, -1, 21, RoadReply::Rejected), (3, -1, 22, RoadReply::Unknown),
            (3, -1, 13, RoadReply::Unavailable), (4, 12, 20, RoadReply::Submitted),
        ].into_iter().enumerate() {
            let after = road_response((i + 1) as u8, counter, id);
            queue.submit(now, 2);
            queue.finish_road_request(before, after, reason);
            assert_eq!(queue.latest_receipt().0.unwrap().road_reply, Some(expected));
            assert!(queue.manual_scales.is_empty());
            assert!(queue.latest_receipt().1.is_none());
            before = after;
        }
        queue.submit(now, 3);
        queue.accept(Status::Ready, now);
        queue.observe_batch(0, 0);
        assert!(queue.manual_scales.is_empty());
        assert_eq!(queue.latest_receipt().0.unwrap().road_reply, Some(RoadReply::Submitted));
        queue.submit(now, 1);
        assert!(queue.native_receipt.is_none());
    }

    #[test]
    fn native_manual_dispatch_does_not_wait_for_previous_batch_or_menu_timer() {
        if manual_crews_enabled() { return; }
        let now = Instant::now();
        let mut queue = Queue { focused: true, ..Queue::default() };
        queue.accept(Status::Arrived, now);
        let initial = u64::from_le_bytes([2, 0, 0, 0, 0, 1, 3, 0]);
        queue.observe_batch(initial, 1);
        queue.submit(now, 1);
        assert!(queue.wants_manual());
        queue.finish_road_request(NativeRoadReceipt::default(), road_response(4, 1, 0), 20);
        queue.submit(now, 2);
        assert!(queue.wants_manual());
    }

    #[test]
    fn native_manual_dispatch_retains_each_press_until_its_own_receipt() {
        if manual_crews_enabled() { return; }
        let now = Instant::now();
        let mut queue = Queue { focused: true, ..Queue::default() };
        queue.accept(Status::Arrived, now);
        for scale in [2, 1, 3] { queue.submit(now, scale); }
        for (scale, serial) in [(2, 4), (1, 5), (3, 6)] {
            assert_eq!(queue.manual_scales.front().copied(), Some(scale));
            let reply = road_response(serial, u32::from(serial), 0);
            queue.finish_road_request(road_response(serial - 1, u32::from(serial - 1), 0), reply, 20);
            queue.finish_road_request(reply, reply, 20);
        }
        assert!(queue.manual_scales.is_empty());
    }

    #[test]
    fn experimental_crews_still_serialize_requests() {
        if !manual_crews_enabled() { return; }
        let now = Instant::now();
        let mut queue = Queue { focused: true, ..Queue::default() };
        queue.accept(Status::Arrived, now);
        assert_eq!(queue.submit(now, 1), Status::Arrived);
        assert!(queue.wants_manual());
        queue.submit(now, 1);
        let ack = [2, 0, 0, 0, 0, 2, 1, 0];
        if hybrid_enabled() {
            queue.accept_manual_backup(ManualBackup { batch: Batch::read(u64::from_le_bytes(ack), true), ..ManualBackup::default() }, true);
            queue.manual_backup.batch = None;
        } else {
            queue.observe_batch(u64::from_le_bytes(ack), 2);
        }
        assert!(queue.manual_scales.is_empty());
        queue.submit(now + Duration::from_millis(200), 2);
        queue.submit(now + Duration::from_millis(300), 3);
        assert_eq!(queue.manual_scales.front().copied(), Some(2));
        let after_cooldown = now + MONITOR_INTERVAL;
        assert_eq!(queue.wants_manual(), hybrid_enabled());
        if hybrid_enabled() {
            queue.manual_backup.batch = Batch::read(u64::from_le_bytes(ack), true);
            assert!(!queue.wants_manual());
            queue.manual_backup.batch = None;
        }
        let joined = [3, 2, 2, 0, 0, 2, 1, 0];
        queue.observe_batch(u64::from_le_bytes(joined), 0);
        assert!(queue.wants_manual());
        queue.focused = false;
        assert!(!queue.wants_manual());
        queue.withdraw(after_cooldown);
        assert!(queue.manual_scales.is_empty());
    }

    #[test]
    fn dismissed_officers_use_native_departure_counts_and_stop_backup() {
        let now = Instant::now();
        let mut queue = Queue { focused: true, ..Queue::default() };
        queue.accept(Status::Arrived, now);
        assert!(!queue.dismiss(now));
        queue.record_hud(u64::from_le_bytes([4, 4, 1, 0, 4, 0, 0, 0xba]), now);
        queue.submit(now, 1);
        assert!(queue.wants_manual());
        assert!(queue.dismiss(now));
        assert!(queue.manual_scales.is_empty() && queue.dismissing());
        queue.accept(Status::Arrived, now);
        queue.dismissal = Dismissal::decode(u64::from_le_bytes([1, 2, 0, 0, 2, 1, 1, 1]));
        let hud = queue.display_hud(now).unwrap();
        assert_eq!(hud.phase, PoliceHudPhase::Departing);
        assert_eq!(hud.departure, Some((2, 4)));
        queue.submit(now, 1);
        assert!(queue.manual_scales.is_empty() && queue.withdraw(now));
        queue.accept(Status::Ready, now);
        queue.observe_dismissal(queue.dismissal, now);
        let monitor = queue.job.as_ref().unwrap();
        assert!(monitor.task == Task::Monitor);
        assert_eq!(monitor.not_before, now + MONITOR_INTERVAL);
        assert_eq!(queue.submit(now, 1), Status::Ready);
        queue.accept(Status::Ready, now);
        queue.observe_dismissal(Dismissal::decode(u64::from_le_bytes([2, 2, 1, 1, 2, 1, 1, 0])), now);
        assert!(queue.job.is_none());
        assert_eq!(queue.submit(now, 1), Status::Submitting);
        assert!(Dismissal::decode(u64::from_le_bytes([1, 3, 0, 0, 2, 1, 1, 0])).is_none());
    }

    #[test]
    fn rapid_batch_counts_vehicles_and_matches_only_its_own_wave() {
        // 三档的同一批次确认三辆巡逻、一辆装甲车和一架直升机。
        let rapid = RapidBatch::decode(u64::from_le_bytes([0xe3, 3, 1, 1, 0, 0, 3, 0])).unwrap();
        assert_eq!(rapid.vehicles, [3, 1, 1]);
        assert_eq!((rapid.scale, rapid.phase), (3, 3));
        assert!(rapid.matches(Batch::decode(u64::from_le_bytes([3, 8, 4, 2, 2, 2, 3, 0])).unwrap()));
        assert!(!rapid.matches(Batch::decode(u64::from_le_bytes([3, 8, 4, 2, 2, 3, 4, 0])).unwrap()));
        assert!(RapidBatch::decode(u64::from_le_bytes([0x23, 3, 1, 1, 0, 0, 3, 0])).is_none());
    }

    #[test]
    fn identity_request_is_independent_and_expires_if_unaccepted() {
        let now = Instant::now();
        let mut queue = Queue::default();
        assert!(queue.identity.request(now));
        assert!(!queue.identity.request(now));
        assert!(queue.job.is_none() && queue.identity.pending());
        queue.identity.expire(now + Duration::from_secs(3));
        assert!(!queue.identity.pending());
        assert_eq!(queue.identity.state, Identity::Unavailable);
        assert!(queue.identity.request(now + Duration::from_secs(3)));
        queue.identity.requested_until = None;
        assert_eq!(Identity::from_native(3, 14), Identity::AlreadyOfficer);
        assert_eq!(Identity::from_native(3, 15), Identity::InheritedOnly);
        queue.identity.state = Identity::from_native(7, 0);
        assert!(queue.identity.pending());
        queue.accept(Status::Arrived, now);
        assert!(queue.identity.request(now + Duration::from_secs(3)));
        assert!(queue.job.as_ref().is_some_and(|job| job.task == Task::Monitor));
    }

    #[test]
    fn late_observation_still_allows_a_new_incident() {
        let now = Instant::now();
        let mut queue = Queue::default();
        queue.accept(Status::Ready, now);
        queue.hostility = u64::from_le_bytes([0, 0, 1, 1, 1, 0, 0, 0]);
        queue.observe_dismissal(None, now);
        let monitor = queue.job.as_ref().unwrap();
        assert!(monitor.task == Task::Monitor && monitor.not_before == now + MONITOR_INTERVAL);
        assert_eq!(queue.submit(now, 2), Status::Submitting);
        let submission = queue.job.as_ref().unwrap();
        assert!(submission.task == Task::Submit && submission.scale == 2);
        queue.accept(Status::Ready, now);
        queue.hostility = 0;
        queue.observe_dismissal(None, now);
        assert!(queue.job.is_none());
    }

    #[test]
    fn final_receipt_is_retained_after_the_incident_closes() {
        let now = Instant::now();
        let pending = u64::from_le_bytes([2, 0, 0, 0, 0, 1, 14, 0]);
        let finished = u64::from_le_bytes([6, 0, 0, 0, 0, 1, 14, 0]);
        let mut queue = Queue::default();
        queue.accept(Status::Arrived, now);
        queue.observe_batch(pending, 0);
        queue.accept(Status::Ready, now);
        queue.observe_batch(finished, 0);
        assert_eq!(queue.batch.unwrap().phase, 6);
        queue.submit(now, 1);
        queue.accept(Status::Ready, now);
        queue.observe_batch(finished, 0);
        assert!(queue.batch.is_none());
    }

    #[test]
    fn native_batch_requires_consistent_actual_totals() {
        assert!(Batch::decode(u64::from_le_bytes([3, 2, 1, 0, 1, 2, 3, 0])).is_some());
        assert!(Batch::decode(u64::from_le_bytes([2, 2, 2, 0, 0, 2, 1, 0])).is_none());
        assert!(Batch::decode(u64::from_le_bytes([3, 2, 2, 0, 1, 2, 1, 0])).is_none());
        assert!(Batch::decode(u64::from_le_bytes([3, 0, 0, 0, 0, 2, 1, 0])).is_none());
    }
}
