//! 玩家单次动作经已有脚本调度提交。菜单线程只记录请求、状态与反馈。
use super::{Menu, Row, SCRIPT, State};
use std::ffi::c_void;
use std::sync::{Mutex, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, Instant};
use windows_sys::Win32::System::SystemInformation::GetTickCount64;

#[path = "sdk_checkpoint_v1.rs"]
mod sdk_checkpoint;
#[path = "viper_pass_client.rs"]
mod viper_pass;

const REQUEST_LIFETIME: Duration = Duration::from_millis(1100);
const REQUEST_RETRY: Duration = Duration::from_millis(30);
const CHECKPOINT_INTERVAL: Duration = Duration::from_millis(200);
const CHECKPOINT_CONFIRMATION: Duration = Duration::from_secs(30);
const PASS_POLL_INTERVAL: Duration = Duration::from_millis(150);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Op { Explosion, Skip, PassMission }

impl Op {
    fn title(self) -> (&'static str, &'static str) {
        match self {
            Self::Explosion => ("原地爆炸", "Explode at current position"),
            Self::Skip => ("跳过检查点", "Skip checkpoint"),
            Self::PassMission => ("跳过整关", "Skip entire mission"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Phase {
    #[default]
    Checking,
    Ready,
    Waiting,
    NoSkip,
    Pending,
    Loading,
    Submitted,
    Advanced,
    Unsupported,
    Unconfirmed,
}

impl Phase {
    fn text(self, op: Op) -> (&'static str, &'static str) {
        match self {
            Self::Checking => ("检查中", "Checking"),
            Self::Ready => ("执行", "Run"),
            Self::Waiting if op == Op::Explosion => ("等待可操作角色", "Waiting for player"),
            Self::Waiting if op == Op::PassMission => ("暂无故事任务", "No active story mission"),
            Self::Waiting => ("未识别可跳过的任务", "No supported mission detected"),
            Self::NoSkip => ("当前阶段暂不支持", "This stage is unsupported"),
            Self::Pending => ("正在提交", "Submitting"),
            Self::Loading => ("正在进入下一检查点", "Moving to the next checkpoint"),
            Self::Submitted => ("已提交原生请求", "Request submitted"),
            Self::Advanced => ("已进入下一检查点", "Next checkpoint reached"),
            Self::Unsupported => ("当前版本暂不可用", "Unavailable on this build"),
            Self::Unconfirmed => ("未能确认", "Unconfirmed"),
        }
    }
}

#[derive(Clone, Copy)]
struct Request {
    op: Op,
    started: Instant,
    next_attempt: Instant,
    offer_ticket: u64,
    native_deadline: u64,
}

struct TaskQueue {
    base: usize,
    phases: [Phase; 3],
    request: Option<Request>,
    notice: Option<(Op, Phase)>,
    watch_skip: bool,
    next_probe: Option<Instant>,
    loading_since: Option<Instant>,
    offer_ticket: u64,
    next_checkpoint_diagnostic: Option<Instant>,
    mission_timer_armed: bool,
    sdk_checkpoint: sdk_checkpoint::SdkCheckpoint,
    mission_pass: Option<viper_pass::Channel>,
    next_pass_poll: Option<Instant>,
}

impl TaskQueue {
    const fn new() -> Self {
        Self { base: 0, phases: [Phase::Checking; 3], request: None, notice: None,
            watch_skip: false, next_probe: None, loading_since: None, offer_ticket: 0,
            next_checkpoint_diagnostic: None, mission_timer_armed: false,
            sdk_checkpoint: sdk_checkpoint::SdkCheckpoint::new(), mission_pass: None, next_pass_poll: None }
    }

    fn phase(&self, op: Op) -> Phase { self.phases[op as usize] }

    fn requestable(&self, op: Op) -> Phase {
        // 整关通过与检查点推进具有不同语义，任何一项正在提交时都不并发执行另一项。
        if (op == Op::Skip && self.phase(Op::PassMission) == Phase::Pending)
            || (op == Op::PassMission && (self.request.is_some_and(|request| request.op == Op::Skip)
                || matches!(self.phase(Op::Skip), Phase::Pending | Phase::Loading))) {
            return Phase::Pending;
        }
        if op == Op::Explosion && self.phase(op) == Phase::Ready && self.phase(Op::Skip) == Phase::Loading {
            return Phase::Waiting;
        }
        self.phase(op)
    }

    fn submit(&mut self, op: Op, now: Instant, offer_ticket: u64) -> Phase {
        if op == Op::PassMission { return Phase::Unsupported; }
        let phase = self.requestable(op);
        if phase != Phase::Ready { return phase; }
        if self.request.is_some() { return Phase::Pending; }
        if op == Op::Skip && (offer_ticket == 0 || offer_ticket != self.offer_ticket) {
            return Phase::Unconfirmed;
        }
        let native_deadline = if op == Op::Skip {
            // SAFETY: 系统只读时钟与原生桥使用同一时基，期限从本次按键开始计算。
            unsafe { GetTickCount64() }.saturating_add(REQUEST_LIFETIME.as_millis() as u64)
        } else { 0 };
        self.request = Some(Request { op, started: now, next_attempt: now, offer_ticket, native_deadline });
        self.phases[op as usize] = Phase::Pending;
        Phase::Pending
    }

    fn cancel(&mut self) {
        if let Some(request) = self.request.take() {
            self.phases[request.op as usize] = Phase::Ready;
        }
        self.observe_skip(false);
    }

    fn observe_skip(&mut self, watch: bool) {
        self.watch_skip = watch;
        if !watch && matches!(self.phase(Op::Skip), Phase::Ready | Phase::NoSkip) {
            self.phases[Op::Skip as usize] = Phase::Waiting;
        }
        if !watch {
            self.next_probe = None;
            self.offer_ticket = 0;
        }
    }

    fn expire(&mut self, now: Instant) {
        if let Some(request) = self.request.filter(|request| now - request.started >= REQUEST_LIFETIME) {
            self.request = None;
            self.phases[request.op as usize] = if request.op == Op::Explosion { Phase::Ready } else { Phase::Unconfirmed };
            self.notice = Some((request.op, Phase::Unconfirmed));
        }
        if self.loading_since.is_some_and(|since| now - since >= CHECKPOINT_CONFIRMATION) {
            self.loading_since = None;
            self.phases[Op::Skip as usize] = Phase::Unconfirmed;
            self.notice = Some((Op::Skip, Phase::Unconfirmed));
        }
    }

    fn due(&self, now: Instant) -> bool {
        self.request.map_or_else(|| self.watch_skip && self.next_probe.is_none_or(|at| at <= now),
            |request| now >= request.next_attempt)
    }

    fn accept_explosion(&mut self, code: i32) {
        if code == 0 || !self.request.is_some_and(|request| request.op == Op::Explosion) { return; }
        let outcome = match code {
            1 => Phase::Submitted,
            2 => Phase::Waiting,
            3 => Phase::Unsupported,
            _ => Phase::Unconfirmed,
        };
        self.request = None;
        self.phases[Op::Explosion as usize] = if outcome == Phase::Unsupported { outcome } else { Phase::Ready };
        self.notice = Some((Op::Explosion, outcome));
    }

    fn accept_checkpoint(&mut self, code: i32, ready_ticket: u64, now: Instant) {
        let awaiting_confirmation = self.loading_since.is_some();
        if awaiting_confirmation && !matches!(code, 5 | 8 | 9) { return; }
        let submitted = self.request.is_some_and(|request| request.op == Op::Skip);
        let phase = match code {
            0 => return,
            1 => Phase::Waiting,
            2 | 5 => Phase::NoSkip,
            3 if ready_ticket != 0 => Phase::Ready,
            4 => Phase::Loading,
            8 => Phase::Unsupported,
            _ => Phase::Unconfirmed,
        };
        if submitted {
            self.request = None;
            self.notice = Some((Op::Skip, if phase == Phase::Ready { Phase::Unconfirmed } else { phase }));
        } else if phase == Phase::Loading {
            self.notice = Some((Op::Skip, Phase::Loading));
        } else if awaiting_confirmation {
            self.notice = Some((Op::Skip, if code == 5 { Phase::Advanced } else { phase }));
        }
        self.loading_since = (phase == Phase::Loading).then_some(now);
        self.offer_ticket = if phase == Phase::Ready { ready_ticket } else { 0 };
        self.phases[Op::Skip as usize] = phase;
    }
}

fn pass_phase(state: viper_pass::PassState) -> Phase {
    use viper_pass::PassState as P;
    match state {
        P::Checking => Phase::Checking,
        P::Ready => Phase::Ready,
        P::Waiting => Phase::Waiting,
        P::Pending => Phase::Pending,
        P::Submitted => Phase::Submitted,
        P::Unsupported => Phase::Unsupported,
        P::Unconfirmed => Phase::Unconfirmed,
    }
}

static QUEUE: Mutex<TaskQueue> = Mutex::new(TaskQueue::new());
static PENDING: AtomicBool = AtomicBool::new(false);
static CHECKPOINT_DIAGNOSTIC: std::sync::LazyLock<bool> =
    std::sync::LazyLock::new(|| std::env::var_os("MANDYMENU_CHECKPOINT_DIAGNOSTIC").is_some_and(|value| value == "1"));

unsafe extern "C" {
    fn mandy_v25_explosion_supported(base: usize) -> i32;
    fn mandy_v25_explode_player(base: usize) -> i32;
    fn mandy_v26_checkpoint_supported(base: usize) -> i32;
    fn mandy_v27_checkpoint_probe() -> u32;
    fn mandy_v26_checkpoint_step(base: usize, ticket: u64, deadline: u64, ready_ticket: *mut u64) -> i32;
    fn mandy_v26_checkpoint_stage_hook(call: *mut c_void);
    fn mandy_v26_checkpoint_prepare_stage_hook(base: usize, original: usize) -> i32;
    fn mandy_v26_checkpoint_enable_stage_hook(base: usize) -> i32;
    fn mandy_v25_checkpoint_hook(call: *mut c_void);
    fn mandy_v25_checkpoint_prepare_hook(base: usize, original: usize) -> i32;
    fn mandy_v25_checkpoint_enable_hook(base: usize) -> i32;
    fn mandy_v25_checkpoint_cancel(base: usize);
    fn mandy_v2_mission_timer_install(base: usize) -> i32;
    fn mandy_v2_mission_timer_set_enabled(base: usize, enabled: i32);
    fn mandy_v2_mission_timer_sample(base: usize) -> i32;
}

/// 复用原生入口补丁，在入口改写前发布可靠的原函数跳板。
pub(in super::super) unsafe fn install_checkpoint_hook(base: usize) {
    if *sdk_checkpoint::ENABLED {
        tracing::info!("mandymenu: SDK checkpoint bridge selected; native checkpoint hook skipped");
        return;
    }
    const ENTRY: usize = 0x044F_F740;
    const STAGE_ENTRY: usize = 0x0446_5C70;
    const EXPECTED: [u8; 13] = [0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x83, 0x79, 0x10, 0, 0x48, 0x89, 0xCE];
    // SAFETY: 只读阶段观察先于提交入口安装。原生验证两处完整指纹以及原函数跳板。
    let stage = unsafe { super::super::patch_prepared(base + STAGE_ENTRY, &EXPECTED,
        mandy_v26_checkpoint_stage_hook as *const () as usize,
        |original| mandy_v26_checkpoint_prepare_stage_hook(base, original) == 1) };
    if stage.is_none() || unsafe { mandy_v26_checkpoint_enable_stage_hook(base) } != 1 {
        tracing::warn!("mandymenu: checkpoint stage observation unavailable");
        return;
    }
    // SAFETY: 仅在既有脚本启动钩子安装时调用。原生入口核对完整签名和跳板后才允许改写。
    let installed = unsafe { super::super::patch_prepared(base + ENTRY, &EXPECTED,
        mandy_v25_checkpoint_hook as *const () as usize,
        |original| mandy_v25_checkpoint_prepare_hook(base, original) == 1) };
    if installed.is_some() {
        // SAFETY: 已提交入口及跳板。原生再次核验目标入口再启用提交桥。
        if unsafe { mandy_v25_checkpoint_enable_hook(base) } != 1 {
            tracing::warn!("mandymenu: checkpoint input hook unavailable");
        }
    }
}

pub(in super::super) unsafe fn install_mission_timer_hook(base: usize) {
    // SAFETY: 原生校验映像、跳板和发布窗口，确认没有线程正在执行改写区间。
    match unsafe { mandy_v2_mission_timer_install(base) } {
        1 => tracing::info!("mandymenu: mission countdown hook ready"),
        -1 => tracing::warn!("mandymenu: mission countdown disabled, kept original trampoline after unconfirmed rollback"),
        _ => tracing::warn!("mandymenu: mission countdown hook unavailable"),
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct View([Phase; 3], u64, Option<u32>);

#[cfg(test)]
impl View {
    pub(super) fn demo(explosion: Phase, skip: Phase) -> Self { Self([explosion, skip, Phase::Unsupported], 0, None) }

    pub(super) fn demo_tasks(skip: Phase, pass: Phase) -> Self {
        Self([Phase::Ready, skip, pass], 0, None)
    }

    pub(super) fn demo_mission_timer(count: u32) -> Self {
        Self([Phase::Ready, Phase::Waiting, Phase::Unsupported], 0, Some(count))
    }
}

fn publish(queue: &TaskQueue, now: Instant) {
    PENDING.store(queue.due(now), Ordering::Relaxed);
}

fn expire(queue: &mut TaskQueue, now: Instant) {
    let skipping = queue.request.is_some_and(|request| request.op == Op::Skip);
    queue.expire(now);
    if skipping && queue.request.is_none() {
        // SAFETY: 此入口仅原子撤销当前标题尚未执行的跳过请求。
        unsafe { mandy_v25_checkpoint_cancel(queue.base) };
    }
}

fn cancel(queue: &mut TaskQueue) {
    if queue.request.is_some_and(|request| request.op == Op::Skip) {
        // SAFETY: 宿主接管或离开前台时只撤销未由原版接收的请求。
        unsafe { mandy_v25_checkpoint_cancel(queue.base) };
    }
    queue.cancel();
}

fn announce(menu: &mut Menu, op: Op, phase: Phase) {
    let (zh, en) = op.title();
    let (status_zh, status_en) = if (op == Op::PassMission || (op == Op::Skip && *sdk_checkpoint::ENABLED)) && phase == Phase::Submitted {
        ("游戏已受理，实际推进待观察", "Game accepted the request; progress is unconfirmed")
    } else {
        phase.text(op)
    };
    menu.notice(format!("{zh} · {status_zh}"), format!("{en} · {status_en}"));
}

pub(super) fn request(state: &mut State, base: usize, op: Op) {
    let sdk_skip = op == Op::Skip && *sdk_checkpoint::ENABLED;
    let viper_pass = op == Op::PassMission;
    if !state.v3.focused || base == 0 || (!sdk_skip && !viper_pass && !SCRIPT.hooked.load(Ordering::Relaxed)) { return; }
    let Ok(mut queue) = QUEUE.try_lock() else { return; };
    if queue.base != base { return; }
    let now = Instant::now();
    expire(&mut queue, now);
    let phase = if viper_pass {
        if !crate::overlay::focused() || crate::overlay::host_busy() { return; }
        if queue.request.is_some() || queue.requestable(op) == Phase::Pending {
            Phase::Pending
        } else if let Some(channel) = queue.mission_pass.as_mut() {
            let phase = pass_phase(channel.submit(now));
            queue.phases[Op::PassMission as usize] = phase;
            queue.next_pass_poll = None;
            phase
        } else { queue.phase(op) }
    } else if sdk_skip {
        if !crate::overlay::focused() || crate::overlay::host_busy() { return; }
        if queue.request.is_some() || queue.requestable(op) == Phase::Pending {
            Phase::Pending
        } else {
            let phase = queue.sdk_checkpoint.request();
            queue.phases[Op::Skip as usize] = queue.sdk_checkpoint.display();
            queue.offer_ticket = 0;
            phase
        }
    } else {
        queue.submit(op, now, state.v3.task_actions.1)
    };
    publish(&queue, now);
    announce(&mut state.v3, op, phase);
}

fn sync_mission_timer(queue: &mut TaskQueue, requested: bool) -> Option<u32> {
    if queue.base == 0 { return None; }
    // SAFETY: 这些入口只访问已注册标题的原子开关和计时实例汇总。
    let mut count = u32::try_from(unsafe { mandy_v2_mission_timer_sample(queue.base) }).ok();
    let armed = requested && count.is_some();
    if armed != queue.mission_timer_armed {
        unsafe { mandy_v2_mission_timer_set_enabled(queue.base, i32::from(armed)) };
        queue.mission_timer_armed = armed;
        count = count.map(|_| 0);
    }
    count
}

pub(super) fn request_mission_timer(state: &mut State, base: usize) {
    if !state.v3.focused || base == 0 { return; }
    let Ok(mut queue) = QUEUE.try_lock() else { return; };
    if queue.base != base { return; }
    let old = state.v3.prefs.freeze_mission_timer;
    if !old && state.v3.task_actions.2.is_none() {
        state.v3.notice("当前版本的倒计时接口暂不可用。", "Countdown freeze is unavailable on this build.");
        return;
    }
    state.v3.prefs.freeze_mission_timer = !old;
    state.v3.task_actions.2 = sync_mission_timer(&mut queue, !old);
    drop(queue);
    state.v3.save();
    state.v3.revise();
    if old {
        state.v3.notice("各项倒计时从各自剩余值继续。", "Countdowns resumed from their individual remaining times.");
    } else {
        state.v3.notice("已开启倒计时冻结，匹配的计时器将自动冻结。", "Countdown freeze is on and will apply to matching timers.");
    }
}

pub(super) fn finish_tick(state: &mut State, base: usize, focused: bool) {
    let Ok(mut queue) = QUEUE.try_lock() else { return; };
    if queue.base != base {
        // SAFETY: 标题基址变化时清除仍绑定旧标题的单次请求。
        unsafe {
            if !*sdk_checkpoint::ENABLED { mandy_v25_checkpoint_cancel(queue.base); }
            mandy_v2_mission_timer_set_enabled(queue.base, 0);
        }
        *queue = TaskQueue { base, ..TaskQueue::new() };
    }
    let hooked = base != 0 && SCRIPT.hooked.load(Ordering::Relaxed);
    if hooked && queue.phase(Op::Explosion) == Phase::Checking {
        // SAFETY: 两个入口在只读检查中校验游戏映像及原生指纹。
        let explosion = unsafe { mandy_v25_explosion_supported(base) } != 0;
        let checkpoint = !*sdk_checkpoint::ENABLED && unsafe { mandy_v26_checkpoint_supported(base) } != 0;
        queue.phases[Op::Explosion as usize] = if explosion { Phase::Ready } else { Phase::Unsupported };
        if !*sdk_checkpoint::ENABLED {
            queue.phases[Op::Skip as usize] = if checkpoint { Phase::Waiting } else { Phase::Unsupported };
        }
    }
    let now = Instant::now();
    expire(&mut queue, now);
    let focused = focused && state.v3.focused;
    // 现有 F4 工作区将任务移入独立分类，菜单开启时也要刷新任务状态。
    let menu_open = state.open;
    if focused && !*sdk_checkpoint::ENABLED {
        let watch = hooked && queue.phase(Op::Skip) != Phase::Unsupported &&
            (menu_open || state.v3.bindings.has_prefix("skip_checkpoint") || queue.loading_since.is_some());
        queue.observe_skip(watch);
        if hooked && *CHECKPOINT_DIAGNOSTIC && tracing::enabled!(tracing::Level::INFO)
            && queue.next_checkpoint_diagnostic.is_none_or(|due| now >= due)
        {
            queue.next_checkpoint_diagnostic = Some(now + Duration::from_millis(400));
            // SAFETY: 仅续期同版原生的只读诊断并取走累计事件位。
            let events = unsafe { mandy_v27_checkpoint_probe() };
            if events != 0 {
                tracing::info!(source_precheck = events & 1 != 0, open_available = events & 2 != 0,
                    selected_by_game = events & 4 != 0, successor_precheck = events & 8 != 0,
                    "mandymenu: checkpoint Open observation");
            }
        }
    } else if !focused {
        cancel(&mut queue);
    }
    let sdk_notice = if *sdk_checkpoint::ENABLED {
        let watch = focused && base != 0 && (menu_open || state.v3.bindings.has_prefix("skip_checkpoint"));
        let (phase, notice) = queue.sdk_checkpoint.refresh(watch, now);
        queue.phases[Op::Skip as usize] = phase;
        queue.offer_ticket = 0;
        notice
    } else {
        None
    };
    if base != 0 && queue.mission_pass.is_none() && queue.phase(Op::PassMission) == Phase::Checking {
        match viper_pass::Channel::from_environment(now) {
            Ok(channel) => queue.mission_pass = Some(channel),
            Err(_) => queue.phases[Op::PassMission as usize] = Phase::Unsupported,
        }
    }
    let mut pass_notice = None;
    let pass_watch = (focused && (menu_open || state.v3.bindings.has_prefix("skip_mission")))
        || queue.mission_pass.as_ref().is_some_and(viper_pass::Channel::is_pending)
        || queue.phase(Op::PassMission) == Phase::Pending;
    if pass_watch && queue.next_pass_poll.is_none_or(|due| now >= due) {
        if let Some(channel) = queue.mission_pass.as_mut() {
            let (phase, notice) = channel.refresh(now);
            queue.phases[Op::PassMission as usize] = pass_phase(phase);
            pass_notice = notice.map(pass_phase);
            queue.next_pass_poll = Some(now + PASS_POLL_INTERVAL);
        }
    } else if !pass_watch { queue.next_pass_poll = None; }
    publish(&queue, now);
    let timer = sync_mission_timer(&mut queue, state.v3.prefs.freeze_mission_timer);
    let view = View([queue.requestable(Op::Explosion), queue.requestable(Op::Skip), queue.requestable(Op::PassMission)], queue.offer_ticket, timer);
    let notice = queue.notice.take();
    drop(queue);
    if state.v3.task_actions != view {
        if state.v3.task_actions.2 != view.2 {
            tracing::info!(frozen_count = ?view.2, enabled = state.v3.prefs.freeze_mission_timer,
                "mandymenu: mission countdown state");
        }
        state.v3.task_actions = view;
        state.v3.revise();
    }
    for (op, phase) in notice.into_iter().chain(sdk_notice.map(|phase| (Op::Skip, phase)))
        .chain(pass_notice.map(|phase| (Op::PassMission, phase))) {
        tracing::info!(?op, ?phase, "mandymenu: player action");
        if focused { announce(&mut state.v3, op, phase); }
    }
}

pub(in super::super) fn pending() -> bool { PENDING.load(Ordering::Relaxed) }

#[inline(never)]
pub(in super::super) fn script_tick(base: usize) {
    let Ok(mut queue) = QUEUE.try_lock() else { return; };
    if queue.base != base { return; }
    let now = Instant::now();
    expire(&mut queue, now);
    if !crate::overlay::focused() || crate::overlay::host_busy() {
        cancel(&mut queue);
        publish(&queue, now);
        return;
    }
    if queue.due(now) {
        if let Some(request) = queue.request.as_mut() { request.next_attempt = now + REQUEST_RETRY; }
        // SAFETY: 当前调用点已验证脚本栈与映像，原生再次检查线程、锁和当前场景。
        if queue.request.is_some_and(|request| request.op == Op::Explosion) {
            queue.accept_explosion(unsafe { mandy_v25_explode_player(base) });
        } else if !*sdk_checkpoint::ENABLED {
            let (ticket, deadline) = queue.request.filter(|request| request.op == Op::Skip)
                .map_or((0, 0), |request| (request.offer_ticket, request.native_deadline));
            queue.next_probe = Some(now + CHECKPOINT_INTERVAL);
            let mut ready_ticket = 0;
            let code = unsafe { mandy_v26_checkpoint_step(base, ticket, deadline, &mut ready_ticket) };
            queue.accept_checkpoint(code, ready_ticket, now);
        }
    }
    publish(&queue, now);
}

pub(super) fn render(menu: &Menu, op: Op) -> (Row, String) {
    let (zh, en) = op.title();
    let phase = menu.task_actions.0[op as usize];
    let (status_zh, status_en) = phase.text(op);
    let detail = match op {
        Op::Explosion if menu.prefs.switches.god => ("在当前操控角色脚下触发一次原生爆炸。无敌模式已开启。",
            "Trigger one native explosion at the controlled character. God mode is on."),
        Op::Explosion => ("在当前操控角色脚下触发一次原生爆炸，按游戏规则结算伤害。",
            "Trigger one native explosion at the controlled character, using normal damage rules."),
        Op::Skip if *sdk_checkpoint::ENABLED => (
            "任务中通过 SDK 单次请求下一检查点。部分阶段可能返回原点；以实际进度为准。",
            "Use the SDK to request the next checkpoint once. Some stages may return to the same point; confirm progress in game."),
        Op::Skip => ("任务进行中直接进入下一检查点。当前支持 South Leonida Real Estate 的首段。",
            "Advance during a mission. Currently supported in the first stage of South Leonida Real Estate."),
        Op::PassMission => ("直接通过当前故事任务，由游戏推进后续剧情。每次触发只提交一次。",
            "Pass the active story mission and let the game advance the story. Each activation submits once."),
    };
    (Row { name: menu.tr(zh, en).into(), value: menu.tr(status_zh, status_en).into(),
        enabled: phase == Phase::Ready, on: false }, menu.tr(detail.0, detail.1).to_owned())
}

pub(super) fn render_mission_timer(menu: &Menu) -> (Row, String) {
    let on = menu.prefs.freeze_mission_timer;
    let sample = menu.task_actions.2;
    let (value, detail) = match (on, sample) {
        (_, None) => (
            menu.tr("当前版本暂不可用", "Unavailable on this build").into(),
            ("当前游戏版本的限时倒计时接口尚未确认。", "No matching countdown interface was verified for this build."),
        ),
        (false, Some(_)) => (
            menu.tr("关闭", "Off").into(),
            ("开启后跨关卡冻结匹配的限时小游戏倒计时。任务进度和操控照常。",
             "Freeze matching minigame countdowns across levels. Task progress and controls continue."),
        ),
        (true, Some(0)) => (
            menu.tr("已开启 · 等待计时", "On · Waiting for timers").into(),
            ("进入支持的限时小游戏后会自动冻结。", "Matching timers freeze automatically when a supported minigame starts."),
        ),
        (true, Some(count)) => (
            if menu.prefs.english { format!("{count} frozen") } else { format!("已冻结 {count} 项") },
            ("每项倒计时独立保留剩余时间。关闭后同时继续，切换关卡时自动识别新倒计时。",
             "Each timer keeps its own remaining time. Switch off to resume them. New levels are recognized automatically."),
        ),
    };
    (Row { name: menu.tr("冻结任务倒计时", "Freeze mission countdown").into(), value,
        enabled: sample.is_some() || on, on: on && sample.is_some_and(|count| count > 0) },
        menu.tr(detail.0, detail.1).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_mission_and_checkpoint_requests_are_mutually_exclusive() {
        let now = Instant::now();
        let mut queue = TaskQueue::new();
        queue.phases[Op::PassMission as usize] = Phase::Ready;
        queue.accept_checkpoint(3, 42, now);
        assert_eq!(queue.requestable(Op::PassMission), Phase::Ready);
        queue.phases[Op::PassMission as usize] = Phase::Pending;
        assert_eq!(queue.requestable(Op::Skip), Phase::Pending);
        assert_eq!(queue.submit(Op::Skip, now, 42), Phase::Pending);
        assert!(queue.request.is_none());
        queue.phases[Op::PassMission as usize] = Phase::Ready;
        assert_eq!(queue.submit(Op::Skip, now, 42), Phase::Pending);
        assert_eq!(queue.requestable(Op::PassMission), Phase::Pending);
        queue.accept_checkpoint(4, 0, now);
        assert_eq!(queue.requestable(Op::PassMission), Phase::Pending);
        queue.accept_checkpoint(5, 0, now);
        assert_eq!(queue.requestable(Op::PassMission), Phase::Ready);
    }

    #[test]
    fn native_action_contracts() {
        unsafe extern "C" {
            fn mandy_v25_explosion_test() -> i32;
            fn mandy_v25_checkpoint_test() -> i32;
            fn mandy_v26_checkpoint_test() -> i32;
            fn mandy_v2_mission_timer_test() -> i32;
            fn mandy_v2_mission_timer_publish_test() -> i32;
        }
        // SAFETY: 原生夹具只使用合成实体数据和调用状态。
        assert_eq!(unsafe { mandy_v25_explosion_test() }, 0);
        assert_eq!(unsafe { mandy_v25_checkpoint_test() }, 0);
        assert_eq!(unsafe { mandy_v26_checkpoint_test() }, 0);
        assert_eq!(unsafe { mandy_v2_mission_timer_test() }, 0);
        assert_eq!(unsafe { mandy_v2_mission_timer_publish_test() }, 0);
    }

    #[test]
    fn explosion_retries_only_before_submission_and_is_consumed_once() {
        let now = Instant::now();
        let mut queue = TaskQueue::new();
        queue.phases[Op::Explosion as usize] = Phase::Ready;
        assert_eq!(queue.submit(Op::Explosion, now, 0), Phase::Pending);
        assert_eq!(queue.submit(Op::Explosion, now, 0), Phase::Pending);
        queue.accept_explosion(0);
        assert!(queue.request.is_some());
        queue.accept_explosion(1);
        assert!(queue.request.is_none());
        assert_eq!(queue.notice, Some((Op::Explosion, Phase::Submitted)));
        queue.accept_explosion(1);
        assert_eq!(queue.notice.take(), Some((Op::Explosion, Phase::Submitted)));
        queue.accept_explosion(4);
        assert!(queue.notice.is_none());
    }

    #[test]
    fn skip_requires_a_current_confirmed_option_and_never_repeats_after_acceptance() {
        let now = Instant::now();
        let mut queue = TaskQueue::new();
        queue.accept_checkpoint(2, 0, now);
        assert_eq!(queue.submit(Op::Skip, now, 0), Phase::NoSkip);
        assert!(queue.request.is_none());
        queue.accept_checkpoint(3, 42, now);
        assert_eq!(queue.submit(Op::Skip, now, 42), Phase::Pending);
        queue.accept_checkpoint(4, 0, now);
        assert!(queue.request.is_none());
        assert_eq!(queue.submit(Op::Skip, now, 42), Phase::Loading);
        queue.accept_checkpoint(1, 0, now);
        assert_eq!(queue.phase(Op::Skip), Phase::Loading);
        queue.accept_checkpoint(5, 0, now);
        assert_eq!(queue.phase(Op::Skip), Phase::NoSkip);
        assert_eq!(queue.notice.take(), Some((Op::Skip, Phase::Advanced)));
        queue.accept_checkpoint(5, 0, now);
        assert!(queue.notice.is_none());
    }

    #[test]
    fn losing_focus_or_expiring_cancels_unconsumed_actions() {
        let now = Instant::now();
        let mut queue = TaskQueue::new();
        queue.accept_checkpoint(3, 42, now);
        queue.submit(Op::Skip, now, 42);
        queue.cancel();
        assert!(queue.request.is_none());
        assert_ne!(queue.phase(Op::Skip), Phase::Ready);
        queue.phases[Op::Explosion as usize] = Phase::Ready;
        queue.submit(Op::Explosion, now, 0);
        queue.expire(now + REQUEST_LIFETIME);
        assert!(queue.request.is_none());
        assert_eq!(queue.notice, Some((Op::Explosion, Phase::Unconfirmed)));
    }

    #[test]
    fn active_mission_checkpoint_does_not_block_an_explosion_shortcut() {
        let now = Instant::now();
        let mut queue = TaskQueue::new();
        queue.phases[Op::Explosion as usize] = Phase::Ready;
        queue.observe_skip(true);
        queue.accept_checkpoint(3, 42, now);
        assert_eq!(queue.requestable(Op::Explosion), Phase::Ready);
        assert_eq!(queue.submit(Op::Skip, now, 42), Phase::Pending);
        queue.accept_checkpoint(4, 0, now);
        assert_eq!(queue.requestable(Op::Explosion), Phase::Waiting);
        queue.accept_checkpoint(9, 0, now);
        assert_eq!(queue.notice, Some((Op::Skip, Phase::Unconfirmed)));
        assert_eq!(queue.submit(Op::Explosion, now, 0), Phase::Pending);
    }

    #[test]
    fn confirmed_native_receipt_is_observed_after_the_menu_request_expires() {
        let now = Instant::now();
        let mut queue = TaskQueue::new();
        queue.accept_checkpoint(3, 42, now);
        assert_eq!(queue.submit(Op::Skip, now, 42), Phase::Pending);
        queue.expire(now + REQUEST_LIFETIME);
        assert!(queue.request.is_none());
        queue.accept_checkpoint(4, 0, now + REQUEST_LIFETIME);
        assert_eq!(queue.phase(Op::Skip), Phase::Loading);
        queue.accept_checkpoint(5, 0, now + REQUEST_LIFETIME);
        assert_eq!(queue.notice, Some((Op::Skip, Phase::Advanced)));
    }

    #[test]
    fn a_displayed_offer_cannot_request_a_newer_checkpoint_offer() {
        let now = Instant::now();
        let mut queue = TaskQueue::new();
        queue.accept_checkpoint(3, 41, now);
        queue.accept_checkpoint(3, 42, now);
        assert_eq!(queue.submit(Op::Skip, now, 41), Phase::Unconfirmed);
        assert!(queue.request.is_none());
        assert_eq!(queue.submit(Op::Skip, now, 42), Phase::Pending);
        assert_eq!(queue.request.unwrap().offer_ticket, 42);
    }
}
