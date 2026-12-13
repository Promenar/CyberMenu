//! 玩家单次动作经已有脚本调度提交。菜单线程只记录请求、状态与反馈。
use super::{Menu, Row, SCRIPT, State};
use std::ffi::c_void;
use std::sync::{Mutex, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, Instant};
use windows_sys::Win32::System::SystemInformation::GetTickCount64;

const REQUEST_LIFETIME: Duration = Duration::from_millis(1100);
const REQUEST_RETRY: Duration = Duration::from_millis(30);
const CHECKPOINT_INTERVAL: Duration = Duration::from_millis(200);
const CHECKPOINT_CONFIRMATION: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Op { Explosion, Skip }

impl Op {
    fn title(self) -> (&'static str, &'static str) {
        match self {
            Self::Explosion => ("原地爆炸", "Explode at current position"),
            Self::Skip => ("跳过检查点", "Skip checkpoint"),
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
    phases: [Phase; 2],
    request: Option<Request>,
    notice: Option<(Op, Phase)>,
    watch_skip: bool,
    next_probe: Option<Instant>,
    loading_since: Option<Instant>,
    offer_ticket: u64,
}

impl TaskQueue {
    const fn new() -> Self {
        Self { base: 0, phases: [Phase::Checking; 2], request: None, notice: None,
            watch_skip: false, next_probe: None, loading_since: None, offer_ticket: 0 }
    }

    fn phase(&self, op: Op) -> Phase { self.phases[op as usize] }

    fn requestable(&self, op: Op) -> Phase {
        if op == Op::Explosion && self.phase(op) == Phase::Ready && self.phase(Op::Skip) == Phase::Loading {
            return Phase::Waiting;
        }
        self.phase(op)
    }

    fn submit(&mut self, op: Op, now: Instant, offer_ticket: u64) -> Phase {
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

static QUEUE: Mutex<TaskQueue> = Mutex::new(TaskQueue::new());
static PENDING: AtomicBool = AtomicBool::new(false);

unsafe extern "C" {
    fn mandy_v25_explosion_supported(base: usize) -> i32;
    fn mandy_v25_explode_player(base: usize) -> i32;
    fn mandy_v26_checkpoint_supported(base: usize) -> i32;
    fn mandy_v26_checkpoint_step(base: usize, ticket: u64, deadline: u64, ready_ticket: *mut u64) -> i32;
    fn mandy_v26_checkpoint_stage_hook(call: *mut c_void);
    fn mandy_v26_checkpoint_prepare_stage_hook(base: usize, original: usize) -> i32;
    fn mandy_v26_checkpoint_enable_stage_hook(base: usize) -> i32;
    fn mandy_v25_checkpoint_hook(call: *mut c_void);
    fn mandy_v25_checkpoint_prepare_hook(base: usize, original: usize) -> i32;
    fn mandy_v25_checkpoint_enable_hook(base: usize) -> i32;
    fn mandy_v25_checkpoint_cancel(base: usize);
}

/// 复用原生入口补丁，在入口改写前发布可靠的原函数跳板。
pub(in super::super) unsafe fn install_checkpoint_hook(base: usize) {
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

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct View([Phase; 2], u64);

#[cfg(test)]
impl View {
    pub(super) fn demo(explosion: Phase, skip: Phase) -> Self { Self([explosion, skip], 0) }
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
    let (status_zh, status_en) = phase.text(op);
    menu.notice(format!("{zh} · {status_zh}"), format!("{en} · {status_en}"));
}

pub(super) fn request(state: &mut State, base: usize, op: Op) {
    if !state.v3.focused || base == 0 || !SCRIPT.hooked.load(Ordering::Relaxed) { return; }
    let Ok(mut queue) = QUEUE.try_lock() else { return; };
    if queue.base != base { return; }
    let now = Instant::now();
    expire(&mut queue, now);
    let phase = queue.submit(op, now, state.v3.task_actions.1);
    publish(&queue, now);
    announce(&mut state.v3, op, phase);
}

pub(super) fn finish_tick(state: &mut State, base: usize, focused: bool) {
    let Ok(mut queue) = QUEUE.try_lock() else { return; };
    if queue.base != base {
        // SAFETY: 标题基址变化时清除仍绑定旧标题的单次请求。
        unsafe { mandy_v25_checkpoint_cancel(queue.base) };
        *queue = TaskQueue { base, ..TaskQueue::new() };
    }
    let hooked = base != 0 && SCRIPT.hooked.load(Ordering::Relaxed);
    if hooked && queue.phase(Op::Explosion) == Phase::Checking {
        // SAFETY: 两个入口在只读检查中校验游戏映像及原生指纹。
        let explosion = unsafe { mandy_v25_explosion_supported(base) } != 0;
        let checkpoint = unsafe { mandy_v26_checkpoint_supported(base) } != 0;
        queue.phases = [if explosion { Phase::Ready } else { Phase::Unsupported },
            if checkpoint { Phase::Waiting } else { Phase::Unsupported }];
    }
    let now = Instant::now();
    expire(&mut queue, now);
    let focused = focused && state.v3.focused;
    if focused {
        let player_open = state.open && state.v3.nav.category == Some(0);
        let watch = hooked && queue.phase(Op::Skip) != Phase::Unsupported &&
            (player_open || state.v3.bindings.has_prefix("skip_checkpoint") || queue.loading_since.is_some());
        queue.observe_skip(watch);
    } else {
        cancel(&mut queue);
    }
    publish(&queue, now);
    let view = View([queue.requestable(Op::Explosion), queue.phase(Op::Skip)], queue.offer_ticket);
    let notice = queue.notice.take();
    drop(queue);
    if state.v3.task_actions != view {
        state.v3.task_actions = view;
        state.v3.revise();
    }
    if let Some((op, phase)) = notice {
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
        } else {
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
        Op::Skip => ("任务进行中直接进入下一检查点。当前支持 South Leonida Real Estate 的首段。",
            "Advance during a mission. Currently supported in the first stage of South Leonida Real Estate."),
    };
    (Row { name: menu.tr(zh, en).into(), value: menu.tr(status_zh, status_en).into(),
        enabled: phase == Phase::Ready, on: false }, menu.tr(detail.0, detail.1).to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_action_contracts() {
        unsafe extern "C" {
            fn mandy_v25_explosion_test() -> i32;
            fn mandy_v25_checkpoint_test() -> i32;
            fn mandy_v26_checkpoint_test() -> i32;
        }
        // SAFETY: 原生夹具只使用合成实体数据和调用状态。
        assert_eq!(unsafe { mandy_v25_explosion_test() }, 0);
        assert_eq!(unsafe { mandy_v25_checkpoint_test() }, 0);
        assert_eq!(unsafe { mandy_v26_checkpoint_test() }, 0);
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
