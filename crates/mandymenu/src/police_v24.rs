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
        tier, live, phase, dispatched, dead, patrol, armored, air,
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

    fn can_top_up(self, crews: Option<CrewProgress>) -> bool {
        matches!(self, Self::Dispatched | Self::EnRoute | Self::Arrived)
            && crews.is_some_and(|crews| crews.top_up_allowed && crews.dispatched < CREW_TARGET)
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
                format!("已接战 {} / {OFFICER_TARGET} 人", crews.fighting),
                format!("{} / {OFFICER_TARGET} engaged", crews.fighting),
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

#[derive(Clone, Copy, Eq, PartialEq)]
enum Task {
    Probe,
    Submit,
    Monitor,
    Withdraw,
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
        if self.status.can_top_up(self.crews) && !self.top_up
            && let Some(job) = self.job.as_mut().filter(|job| job.task == Task::Monitor)
        {
            self.top_up = true;
            job.not_before = now;
            return self.status;
        }
        if self.status.actionable() {
            self.status = Status::Submitting;
            self.diagnostic = None;
            self.unit_counts = None;
            self.crews = None;
            self.top_up = false;
            self.hud = None;
            self.job = Some(Job::new(Task::Submit, now));
        }
        self.status
    }

    fn withdraw(&mut self, now: Instant) -> bool {
        if !self.status.can_withdraw() || self.withdrawing() {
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
            if self.withdrawing() {
                self.job = Some(Job::new(Task::Monitor, now));
                tracing::info!("mandymenu: police withdrawal timed out, monitoring resumed");
            } else {
                self.job = None;
                self.status = Status::Unconfirmed;
                self.hud = None;
                tracing::info!("mandymenu: police script round timed out");
            }
        }
    }

    fn accept(&mut self, status: Status, now: Instant) {
        self.status = status;
        self.top_up = false;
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
            self.hud = None;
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
    let status = queue.submit(Instant::now());
    publish(&queue);
    set_status(&mut state.v3, status, queue.crews, true);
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
        state.v3.notice("正在撤回本次警援。", "Withdrawing police support.");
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
    drop(queue);
    if hud != state.v3.police_hud || withdrawing != state.v3.police_withdrawing {
        state.v3.police_hud = hud;
        state.v3.police_withdrawing = withdrawing;
        if police_open {
            state.v3.revise();
        }
    }
    crate::overlay::publish_police_hud(hud, state.v3.prefs.english);
    if status != state.v3.police_status || crews != state.v3.police_crews {
        let announce = !withdrawal_finished && (police_open || state.v3.toast_until.is_some());
        set_status(&mut state.v3, status, crews, announce);
    }
    if withdrawal_finished {
        if status.active() {
            state.v3.notice("未确认撤回，继续跟踪本案。", "Withdrawal unconfirmed. Incident tracking continues.");
        } else {
            state.v3.notice("已结束本次警援跟踪。", "Police support tracking ended.");
        }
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
    job.not_before = now + Duration::from_millis(if task == Task::Monitor { 360 } else { 20 });
    let request = match task {
        Task::Submit => 1,
        Task::Monitor if queue.top_up => 2,
        Task::Withdraw => 3,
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
    let (diagnostic, counts, crews, packed_hud) = unsafe {
        (mandy_v24_police_diagnostics(), mandy_v24_police_unit_counts(),
         CrewProgress::decode(mandy_v261_police_crew_counts(), mandy_v261_police_can_top_up() == 1),
         mandy_v262_police_hud())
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
        return ("正在撤回", "Withdrawing");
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
        PoliceHudPhase::Stale => ("原生回读中断", "Native readback interrupted"),
        PoliceHudPhase::Unavailable => ("等待巡逻单位", "Waiting for patrol units"),
        PoliceHudPhase::Rappelling => ("正在索降", "Rappelling"),
    }
}

pub(super) fn render(menu: &Menu) -> (Row, String) {
    let status = menu.police_status;
    let crews = menu.police_crews;
    let (zh, en) = progress_label(status, crews);
    let row = Row {
        name: menu.tr("呼叫警援", "Request police support").into(),
        value: menu.tr(&zh, &en).into(),
        enabled: !menu.police_withdrawing && status != Status::Checking
            && (status.actionable() || status.can_top_up(crews)),
        on: false,
    };
    let (zh, en) = progress_detail(status, crews);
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
        assert_eq!(row.value, "已接战 6 / 12 人");
        assert!(row.enabled);
        assert!(detail.contains("2 车"));
        assert!(detail.contains("8 人"));

        menu.police_crews = CrewProgress::decode(partial, false);
        assert!(!render(&menu).0.enabled);
        menu.police_crews = CrewProgress::decode(u32::from_le_bytes([3, 3, 0, 0]), false);
        let (row, _) = render(&menu);
        assert_eq!(row.value, "已到场 3 车 · 等待接战");
        assert!(!row.enabled);
        assert!(CrewProgress::decode(u32::MAX, false).is_none());
        assert!(CrewProgress::decode(u32::from_le_bytes([4, 0, 0, 0]), false).is_none());
        assert!(CrewProgress::decode(u32::from_le_bytes([3, 2, 4, 5]), false).is_none());
    }

    #[test]
    fn incomplete_crews_request_a_single_top_up_with_monitoring_intact() {
        let mut queue = Queue::default();
        let now = Instant::now();
        queue.accept(Status::Arrived, now);
        queue.crews = CrewProgress::decode(u32::from_le_bytes([2, 2, 8, 6]), true);
        assert_eq!(queue.submit(now), Status::Arrived);
        assert!(queue.top_up);
        assert!(queue.job.as_ref().is_some_and(|job| job.task == Task::Monitor));
        queue.job.as_mut().unwrap().not_before = now + Duration::from_millis(100);
        queue.submit(now);
        assert_eq!(queue.job.as_ref().unwrap().not_before, now + Duration::from_millis(100));

        queue.top_up = false;
        queue.crews = CrewProgress::decode(u32::from_le_bytes([3, 2, 8, 6]), true);
        queue.submit(now);
        assert!(!queue.top_up);
        queue.crews = None;
        queue.submit(now);
        assert!(!queue.top_up);
    }
}
