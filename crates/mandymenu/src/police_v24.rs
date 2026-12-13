//! 警援请求由菜单入队。只有已核验的游戏脚本线程提交和观察原生警情。
use super::*;
use crate::overlay::{PoliceHud, PoliceHudPhase};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const CREW_TARGET: u8 = 3;
const OFFICERS_PER_CREW: u8 = 4;
const OFFICER_TARGET: u8 = CREW_TARGET * OFFICERS_PER_CREW;
const HUD_LIVE_SAMPLE_TTL: Duration = Duration::from_secs(2);
const MANUAL_INTERVAL: Duration = Duration::from_secs(3);
const MONITOR_INTERVAL: Duration = Duration::from_millis(360);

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
        let [dispatched, arrived, on_foot, fighting] = value.to_le_bytes();
        if dispatched > CREW_TARGET || arrived > CREW_TARGET || on_foot > OFFICER_TARGET || fighting > on_foot {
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
            let officers = crews.dispatched * OFFICERS_PER_CREW;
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
        let officers = crews.dispatched * OFFICERS_PER_CREW;
        return (
            format!("累计满员出动 {} 车 · {officers} 人，确认到场 {} 车。当前下车 {} 人，接战 {} 人。",
                    crews.dispatched, crews.arrived, crews.on_foot, crews.fighting),
            format!("{} full crews sent ({officers} officers), {} confirmed arrivals. Now {} on foot, {} engaged.",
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
}

impl Batch {
    fn decode(packed: u64) -> Option<Self> {
        let [phase, actual, patrol, armored, air, source, lo, hi] = packed.to_le_bytes();
        if !(1..=6).contains(&phase) || !(1..=3).contains(&source)
            || u16::from(patrol) + u16::from(armored) + u16::from(air) > u16::from(actual)
            || (phase == 3) != (actual != 0)
        {
            return None;
        }
        Some(Self { phase, actual, patrol, armored, air, source, serial: u16::from_le_bytes([lo, hi]) })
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
        let state = match self.phase {
            1 => menu.tr("等待调度回执", "Awaiting dispatch"),
            2 => menu.tr("调度已受理，待确认新单位", "Accepted, confirming units"),
            3 => return if menu.prefs.english {
                format!("{source} · {} officers confirmed", self.actual)
            } else {
                format!("{source} · 确认 {} 人", self.actual)
            },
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

struct Job {
    task: Task,
    expires: Option<Instant>,
    not_before: Instant,
}

impl Job {
    fn new(task: Task, now: Instant) -> Self {
        let expires = (task != Task::Monitor).then(|| now + Duration::from_secs(3));
        Self {
            task,
            expires,
            not_before: now,
        }
    }
}

#[derive(Default)]
struct Queue {
    base: usize,
    status: Status,
    job: Option<Job>,
    diagnostic: Option<i32>,
    unit_counts: Option<u32>,
    crews: Option<CrewProgress>,
    top_up: bool,
    next_manual: Option<Instant>,
    focused: bool,
    batch: Option<Batch>,
    dismissal: Option<Dismissal>,
    hud: Option<(PoliceHud, Instant)>,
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

    fn submit(&mut self, now: Instant) -> Status {
        if (self.status.active() || self.status == Status::Submitting) && !self.withdrawing()
            && !self.dismissing() && !self.dismissal.is_some_and(Dismissal::halted)
        {
            self.top_up = true;
            return self.status;
        }
        if self.status.actionable() && !self.dismissal.is_some_and(Dismissal::running) {
            self.status = Status::Submitting;
            self.diagnostic = None;
            self.unit_counts = None;
            self.crews = None;
            self.top_up = false;
            self.next_manual = None;
            self.batch = None;
            self.dismissal = None;
            self.hud = None;
            self.job = Some(Job::new(Task::Submit, now));
        }
        self.status
    }

    fn wants_manual(&self, now: Instant) -> bool {
        self.focused && self.top_up && self.status.active() && self.status != Status::Verifying
            && !self.batch.is_some_and(Batch::pending) && !self.dismissal.is_some_and(Dismissal::halted)
            && self.next_manual.is_none_or(|at| at <= now)
    }

    fn observe_batch(&mut self, packet: u64, request: i32, now: Instant) {
        let batch = Batch::decode(packet);
        if request == 2 {
            self.next_manual = Some(now + MANUAL_INTERVAL);
            if let Some(batch) = batch
                && batch.source == 2
                && self.batch.is_none_or(|previous| previous.serial != batch.serial)
            {
                self.top_up = false;
            }
        }
        self.batch = batch.filter(|_| self.status.active());
    }

    fn dismiss(&mut self, now: Instant) -> bool {
        if !self.status.active() || self.withdrawing() || self.dismissing()
            || self.dismissal.is_some_and(Dismissal::running)
            || !self.display_hud(now).is_some_and(|hud| hud.live && hud.arrived > 0)
        {
            return false;
        }
        self.top_up = false;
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
        self.top_up = false;
        self.job = Some(Job::new(Task::Withdraw, now));
        true
    }

    fn withdrawing(&self) -> bool {
        self.job.as_ref().is_some_and(|job| job.task == Task::Withdraw)
    }

    fn expire(&mut self, now: Instant) {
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
                self.top_up = false;
                self.batch = None;
                self.hud = None;
                tracing::info!("mandymenu: police script round timed out");
            }
        }
    }

    fn accept(&mut self, status: Status, now: Instant) {
        self.status = status;
        if status.active() {
            if !self
                .job
                .as_ref()
                .is_some_and(|job| job.task == Task::Monitor)
            {
                self.job = Some(Job::new(Task::Monitor, now));
            }
        } else {
            self.job = None;
            self.top_up = false;
            self.next_manual = None;
            self.batch = None;
            self.hud = None;
        }
    }

    fn observe_dismissal(&mut self, dismissal: Option<Dismissal>, now: Instant) {
        self.dismissal = dismissal;
        if self.job.is_none() && dismissal.is_some_and(Dismissal::running) {
            // 已解除警情时继续按巡检间隔核对原生撤离任务。
            let mut monitor = Job::new(Task::Monitor, now);
            monitor.not_before = now + MONITOR_INTERVAL;
            self.job = Some(monitor);
        }
    }

    fn record_hud(&mut self, packed: u64, now: Instant) {
        if !self.status.active() {
            self.hud = None;
        } else if let Some(hud) = decode_hud(packed) {
            self.hud = Some((hud, now));
        }
    }

    fn display_hud(&self, now: Instant) -> Option<PoliceHud> {
        if self.status != Status::Submitting && !self.status.active() {
            return None;
        }
        let Some((mut hud, observed)) = self.hud else {
            return Some(PoliceHud::default());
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
    unit_counts: None,
    crews: None,
    top_up: false,
    next_manual: None,
    focused: false,
    batch: None,
    dismissal: None,
    hud: None,
});
static PENDING: AtomicBool = AtomicBool::new(false);

unsafe extern "C" {
    fn mandy_v24_police_supported(base: usize) -> i32;
    fn mandy_v24_police_step(base: usize, request: i32) -> i32;
    fn mandy_v24_police_diagnostics() -> i32;
    fn mandy_v24_police_unit_counts() -> u32;
    fn mandy_v261_police_crew_counts() -> u32;
    fn mandy_v261_police_can_top_up() -> i32;
    fn mandy_v262_police_hud() -> u64;
    fn mandy_v271_police_batch() -> u64;
    fn mandy_v271_police_dismiss() -> u64;
}

pub(in super::super) fn pending() -> bool {
    PENDING.load(Ordering::Relaxed)
}

fn publish(queue: &Queue) {
    PENDING.store(queue.job.is_some(), Ordering::Relaxed);
}

pub(super) fn request(state: &mut State, base: usize) {
    if !state.v3.focused || base == 0 || !SCRIPT.hooked.load(Ordering::Relaxed) {
        set_status(&mut state.v3, Status::Unsupported, None, true);
        return;
    }
    let Ok(mut queue) = QUEUE.try_lock() else {
        return;
    };
    queue.reset_title(base);
    if queue.dismissing() || queue.dismissal.is_some_and(|dismissal| dismissal.blocks_support(queue.status)) {
        state.v3.notice("本案正在结束派遣。", "Dispatch is ending for this incident.");
        return;
    }
    let was_queued = queue.top_up;
    let status = queue.submit(Instant::now());
    publish(&queue);
    set_status(&mut state.v3, status, queue.crews, !queue.top_up);
    if queue.top_up {
        if was_queued {
            state.v3.notice("已有一批手动增援排队。", "One manual backup request is already queued.");
        } else {
            state.v3.notice("已排队一批手动增援。", "Manual backup queued.");
        }
    }
}

pub(super) fn can_dismiss(menu: &Menu) -> bool {
    menu.police_status.active() && !menu.police_withdrawing && !menu.police_dismissing
        && !menu.police_dismissal.is_some_and(Dismissal::running)
        && menu.police_hud.is_some_and(|hud| hud.live && hud.arrived > 0)
}

pub(super) fn request_dismiss(state: &mut State, base: usize) {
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
    let police_open = state.open && focused && matches!(state.v3.nav.category, Some(6 | POLICE_TAB));
    let Ok(mut queue) = QUEUE.try_lock() else {
        return;
    };
    queue.reset_title(base);
    queue.focused = focused && state.v3.focused;
    let now = Instant::now();
    queue.expire(now);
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
    let withdrawing = queue.withdrawing();
    let withdrawal_finished = state.v3.police_withdrawing && !withdrawing;
    let batch = queue.batch;
    let batch_changed = batch != state.v3.police_batch;
    let manual_queued = queue.top_up;
    let dismissing = queue.dismissing();
    let dismissal_request_finished = state.v3.police_dismissing && !dismissing;
    let dismissal = queue.dismissal;
    let dismissal_changed = dismissal != state.v3.police_dismissal;
    drop(queue);
    if hud != state.v3.police_hud || withdrawing != state.v3.police_withdrawing
        || batch_changed || manual_queued != state.v3.police_manual_queued
        || dismissal_changed || dismissing != state.v3.police_dismissing
    {
        state.v3.police_hud = hud;
        state.v3.police_withdrawing = withdrawing;
        state.v3.police_batch = batch;
        state.v3.police_manual_queued = manual_queued;
        state.v3.police_dismissal = dismissal;
        state.v3.police_dismissing = dismissing;
        if police_open {
            state.v3.revise();
        }
    }
    crate::overlay::publish_police_hud(hud, state.v3.prefs.english);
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
    } else if dismissal_changed && let Some(dismissal) = dismissal {
        let (message, _) = dismissal.labels(&state.v3);
        state.v3.notice(&message, &message);
    } else if dismissal_request_finished && dismissal.is_none() {
        state.v3.notice("遣散尚未确认。", "Dismissal unconfirmed.");
    } else if batch_changed && (police_open || state.v3.toast_until.is_some())
        && let Some(batch) = batch
    {
        let message = batch.label(&state.v3);
        state.v3.notice(&message, &message);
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
    let Some(job) = queue.job.as_mut() else {
        publish(&queue);
        return;
    };
    if job.not_before > now {
        return;
    }
    let task = job.task;
    // 重试尚未接管的请求，监测在途或到场的警情。
    job.not_before = now + if task == Task::Monitor {
        MONITOR_INTERVAL
    } else {
        Duration::from_millis(20)
    };
    let request = match task {
        Task::Submit => 1,
        Task::Monitor if queue.wants_manual(now) => 2,
        Task::Withdraw => 3,
        Task::Dismiss => 4,
        _ => 0,
    };
    // SAFETY: 本函数仅由经过栈检查的游戏脚本调度函数进入；C++ 复核构建及当前线程。
    let status = unsafe {
        match task {
            Task::Probe => match mandy_v24_police_supported(base) {
                1 => Some(Status::Ready),
                _ => Some(Status::Unsupported),
            },
            _ => Status::decode(mandy_v24_police_step(base, request)),
        }
    };
    // SAFETY: 这些接口仅原子读回诊断及同案聚合数量。
    let (diagnostic, counts, crews, packed_hud, packed_batch, packed_dismissal) = unsafe {
        (mandy_v24_police_diagnostics(), mandy_v24_police_unit_counts(),
         CrewProgress::decode(mandy_v261_police_crew_counts(), mandy_v261_police_can_top_up() == 1),
         mandy_v262_police_hud(), mandy_v271_police_batch(), mandy_v271_police_dismiss())
    };
    let diagnostics_changed = queue.diagnostic.replace(diagnostic) != Some(diagnostic);
    let counts_changed = queue.unit_counts.replace(counts) != Some(counts);
    let crews_changed = queue.crews != crews;
    queue.crews = crews;
    let previous_hud = queue.hud.map(|(hud, _)| hud);
    let mut changed = diagnostics_changed || counts_changed || crews_changed
        || status.is_some_and(|status| status != queue.status);
    if let Some(status) = status {
        queue.accept(status, now);
        queue.record_hud(packed_hud, now);
        let previous_batch = queue.batch;
        queue.observe_batch(packed_batch, request, now);
        changed |= previous_batch != queue.batch;
        let dismissal = Dismissal::decode(packed_dismissal);
        changed |= queue.dismissal != dismissal;
        queue.observe_dismissal(dismissal, now);
        changed |= previous_hud != queue.hud.map(|(hud, _)| hud);
        publish(&queue);
    }
    if changed {
        let [assigned, cars, on_scene, fighting] = counts.to_le_bytes();
        tracing::info!(status = ?queue.status, diagnostic, assigned, cars, on_scene, fighting, ?crews,
            hud = ?queue.hud.map(|(hud, _)| hud), "mandymenu: police dispatch");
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

pub(super) fn render(menu: &Menu) -> (Row, String) {
    let status = menu.police_status;
    let crews = menu.police_crews;
    let (mut zh, mut en) = progress_label(status, crews);
    if status.active() {
        (zh, en) = if menu.police_manual_queued {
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
        zh += " 复按呼叫键申请同案增援，最多排队一批。";
        en += " Press the support shortcut again to queue up to one backup request.";
    }
    (row, menu.tr(&zh, &en).to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(queue.submit(now), Status::Submitting);
        let expires = queue.job.as_ref().unwrap().expires;
        assert_eq!(
            queue.submit(now + Duration::from_secs(1)),
            Status::Submitting
        );
        assert_eq!(queue.job.as_ref().unwrap().expires, expires);
        assert_eq!(Status::decode(10), Some(Status::Verifying));
        queue.accept(Status::Verifying, now);
        queue.expire(now + Duration::from_secs(4));
        assert_eq!(
            queue.submit(now + Duration::from_secs(4)),
            Status::Verifying
        );
        queue.accept(Status::Dispatched, now + Duration::from_secs(5));
        let expires = queue.job.as_ref().unwrap().expires;
        queue.accept(Status::EnRoute, now + Duration::from_secs(18));
        assert_eq!(queue.job.as_ref().unwrap().expires, expires);
        queue.accept(Status::Arrived, now + Duration::from_secs(19));
        assert_eq!(queue.submit(now + Duration::from_secs(20)), Status::Arrived);
        queue.accept(Status::Ready, now + Duration::from_secs(30));
        assert!(queue.job.is_none());
    }

    #[test]
    fn stale_requests_and_native_rejections_do_not_show_dispatch() {
        let mut queue = Queue::default();
        let now = Instant::now();
        queue.submit(now);
        assert_eq!(Status::decode(0), None);
        queue.expire(now + Duration::from_secs(4));
        assert_eq!(queue.status, Status::Unconfirmed);
        assert!(queue.job.is_none());
        queue.submit(now);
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
        assert!(queue.display_hud(now).is_none());
        queue.submit(now);
        assert_eq!(queue.display_hud(now), Some(PoliceHud::default()));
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
        queue.submit(now);
        assert_eq!(queue.display_hud(now), Some(PoliceHud::default()));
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
        assert_eq!(queue.submit(now), Status::Arrived);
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
        assert!(detail.contains("8 人"));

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
    fn repeated_manual_requests_serialize_and_wait_for_the_native_receipt() {
        let now = Instant::now();
        let mut queue = Queue { focused: true, ..Queue::default() };
        queue.accept(Status::Arrived, now);
        assert_eq!(queue.submit(now), Status::Arrived);
        assert!(queue.wants_manual(now));
        queue.submit(now);
        let ack = [2, 0, 0, 0, 0, 2, 1, 0];
        queue.observe_batch(u64::from_le_bytes(ack), 2, now);
        assert!(!queue.top_up);
        queue.submit(now + Duration::from_millis(200));
        queue.submit(now + Duration::from_millis(300));
        let after_cooldown = now + MANUAL_INTERVAL;
        assert!(!queue.wants_manual(after_cooldown));
        let joined = [3, 2, 2, 0, 0, 2, 1, 0];
        queue.observe_batch(u64::from_le_bytes(joined), 0, after_cooldown);
        assert!(queue.wants_manual(after_cooldown));
        queue.focused = false;
        assert!(!queue.wants_manual(after_cooldown));
        queue.withdraw(after_cooldown);
        assert!(!queue.top_up);
    }

    #[test]
    fn dismissed_officers_use_native_departure_counts_and_stop_backup() {
        let now = Instant::now();
        let mut queue = Queue { focused: true, ..Queue::default() };
        queue.accept(Status::Arrived, now);
        assert!(!queue.dismiss(now));
        queue.record_hud(u64::from_le_bytes([4, 4, 1, 0, 4, 0, 0, 0xba]), now);
        queue.submit(now);
        assert!(queue.wants_manual(now));
        assert!(queue.dismiss(now));
        assert!(!queue.top_up && queue.dismissing());
        queue.accept(Status::Arrived, now);
        queue.dismissal = Dismissal::decode(u64::from_le_bytes([1, 2, 0, 0, 2, 1, 1, 1]));
        let hud = queue.display_hud(now).unwrap();
        assert_eq!(hud.phase, PoliceHudPhase::Departing);
        assert_eq!(hud.departure, Some((2, 4)));
        queue.submit(now);
        assert!(!queue.top_up && queue.withdraw(now));
        queue.accept(Status::Ready, now);
        queue.observe_dismissal(queue.dismissal, now);
        let monitor = queue.job.as_ref().unwrap();
        assert!(monitor.task == Task::Monitor);
        assert_eq!(monitor.not_before, now + MONITOR_INTERVAL);
        assert_eq!(queue.submit(now), Status::Ready);
        queue.accept(Status::Ready, now);
        queue.observe_dismissal(Dismissal::decode(u64::from_le_bytes([2, 2, 1, 1, 2, 1, 1, 0])), now);
        assert!(queue.job.is_none());
        assert_eq!(queue.submit(now), Status::Submitting);
        assert!(Dismissal::decode(u64::from_le_bytes([1, 3, 0, 0, 2, 1, 1, 0])).is_none());
    }

    #[test]
    fn native_batch_requires_consistent_actual_totals() {
        assert!(Batch::decode(u64::from_le_bytes([3, 2, 1, 0, 1, 2, 3, 0])).is_some());
        assert!(Batch::decode(u64::from_le_bytes([2, 2, 2, 0, 0, 2, 1, 0])).is_none());
        assert!(Batch::decode(u64::from_le_bytes([3, 2, 2, 0, 1, 2, 1, 0])).is_none());
        assert!(Batch::decode(u64::from_le_bytes([3, 0, 0, 0, 0, 2, 1, 0])).is_none());
    }
}
