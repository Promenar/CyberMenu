//! UC1 本地会话。仅在明确启用且正常宿主模组目录存在时发出车组请求。
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const READY_MAX_AGE: Duration = Duration::from_secs(2);
const REPLY_TIMEOUT: Duration = Duration::from_secs(4);
const REQUEST_LIFETIME_MS: u64 = 2_000;
const POLL_INTERVAL: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Phase {
    Idle,
    Streaming,
    Enroute,
    OnScene,
    Withdrawing,
    Failed,
    Unconfirmed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Ready {
    session: u128,
    tick: u64,
    phase: Phase,
    cars: usize,
    seated: usize,
    arrived: usize,
}

impl Ready {
    fn parse(text: &str) -> Option<Self> {
        let mut f = text.split_ascii_whitespace();
        if f.next()? != "UC1" {
            return None;
        }
        let session = f.next()?.parse().ok()?;
        let tick = f.next()?.parse().ok()?;
        let phase = match f.next()? {
            "idle" => Phase::Idle,
            "streaming" => Phase::Streaming,
            "enroute" => Phase::Enroute,
            "on_scene" => Phase::OnScene,
            "withdrawing" => Phase::Withdrawing,
            "failed" => Phase::Failed,
            "unconfirmed" => Phase::Unconfirmed,
            _ => return None,
        };
        let cars: usize = f.next()?.parse().ok()?;
        let seated = f.next()?.parse().ok()?;
        let arrived = f.next()?.parse().ok()?;
        (session != 0 && arrived <= cars && seated <= cars.saturating_mul(2) && f.next().is_none())
            .then_some(Self {
                session,
                tick,
                phase,
                cars,
                seated,
                arrived,
            })
    }

    fn wave(self) -> Action {
        if self.cars > 0
            || matches!(
                self.phase,
                Phase::Streaming | Phase::Enroute | Phase::OnScene
            )
        {
            Action::Reinforce
        } else {
            Action::First
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Action {
    First,
    Reinforce,
    Withdraw,
}
impl Action {
    fn name(self) -> &'static str {
        match self {
            Self::First => "first",
            Self::Reinforce => "reinforce",
            Self::Withdraw => "withdraw",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Reply {
    Accepted,
    Busy,
    NoActive,
    Failed,
    Unconfirmed,
    Expired,
}

fn reply(text: &str, session: u128, id: u64) -> Option<Reply> {
    let mut f = text.split_ascii_whitespace();
    if f.next()? != "UC1"
        || f.next()?.parse::<u128>().ok()? != session
        || f.next()?.parse::<u64>().ok()? != id
    {
        return None;
    }
    let reply = match f.next()? {
        "accepted" => Reply::Accepted,
        "busy" => Reply::Busy,
        "no_active" => Reply::NoActive,
        "failed" => Reply::Failed,
        "unconfirmed" => Reply::Unconfirmed,
        "expired" => Reply::Expired,
        _ => return None,
    };
    f.next().is_none().then_some(reply)
}

#[derive(Clone, Copy, Debug)]
struct Pending {
    id: u64,
    action: Action,
    started: Instant,
    tick: u64,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Display {
    phase: Option<Phase>,
    cars: usize,
    seated: usize,
    arrived: usize,
    queued: usize,
    reply: Option<Reply>,
    withdrawing: bool,
}

#[derive(Default)]
pub(super) struct Change {
    pub(super) changed: bool,
    pub(super) notice: Option<(&'static str, &'static str)>,
}

struct Channel {
    root: PathBuf,
    session: u128,
    id: u64,
    last_tick: u64,
    latest: Option<Ready>,
    case: Option<u64>,
    queued: usize,
    pending: Option<Pending>,
    withdrawing: bool,
    withdrawal_sent: bool,
    last_reply: Option<Reply>,
    display: Display,
}

impl Channel {
    fn open(root: PathBuf, session: u128) -> io::Result<Self> {
        if !root.is_dir() || session == 0 {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "missing crew channel",
            ));
        }
        write_record(&root, "session.txt", &format!("UC1 {session}"))?;
        Ok(Self {
            root,
            session,
            id: 0,
            last_tick: 0,
            latest: None,
            case: None,
            queued: 0,
            pending: None,
            withdrawing: false,
            withdrawal_sent: false,
            last_reply: None,
            display: Display::default(),
        })
    }

    fn ready(&self) -> Option<Ready> {
        let path = self.root.join("ready.txt");
        if fs::metadata(&path).ok()?.modified().ok()?.elapsed().ok()? > READY_MAX_AGE {
            return None;
        }
        Ready::parse(&read_record(&path)?).filter(|ready| ready.session == self.session)
    }

    fn offer(&mut self, case: u64) -> bool {
        if self.ready().is_none() || self.withdrawing {
            return false;
        }
        if self.case.is_some_and(|old| old != case) {
            self.withdraw();
            return false;
        }
        self.case = Some(case);
        self.queued = self.queued.saturating_add(1);
        true
    }

    fn withdraw(&mut self) {
        self.queued = 0;
        if self.case.is_some()
            || self.pending.is_some()
            || self
                .latest
                .is_some_and(|r| r.cars > 0 || r.phase == Phase::Streaming)
        {
            self.withdrawing = true;
        }
    }

    fn user_withdraw(&mut self) {
        self.withdraw();
        if self.withdrawing && !self.pending.is_some_and(|pending| pending.action == Action::Withdraw) {
            self.withdrawal_sent = false;
        }
    }

    fn submit(&mut self, action: Action, ready: Ready, now: Instant) -> io::Result<()> {
        let id = self
            .id
            .checked_add(1)
            .ok_or_else(|| io::Error::other("request sequence exhausted"))?;
        let expires = ready.tick.saturating_add(REQUEST_LIFETIME_MS);
        write_record(
            &self.root,
            "request.txt",
            &format!("UC1 {} {id} {expires} {}", self.session, action.name()),
        )?;
        self.id = id;
        self.last_tick = ready.tick;
        self.pending = Some(Pending {
            id,
            action,
            started: now,
            tick: ready.tick,
        });
        Ok(())
    }

    fn tick(&mut self, case: Option<u64>, active: bool, now: Instant) -> Change {
        if !active || case.is_some_and(|current| self.case.is_some_and(|old| current != old)) {
            self.withdraw();
        }
        self.latest = self.ready();
        let mut notice = None;
        if let Some(pending) = self.pending {
            let received = read_record(&self.root.join("result.txt"))
                .and_then(|text| reply(&text, self.session, pending.id));
            let response = received.or_else(|| {
                (now.saturating_duration_since(pending.started) >= REPLY_TIMEOUT)
                    .then_some(Reply::Unconfirmed)
            });
            if let Some(response) = response {
                self.pending = None;
                if pending.action == Action::Withdraw {
                    if response != Reply::Busy {
                        // 过期明确表示尚未执行。状态不明时仅接受新的显式撤回操作。
                        self.withdrawal_sent = response != Reply::Expired;
                        self.last_reply = Some(response);
                        notice = Some(reply_notice(response, true));
                    }
                } else if !self.withdrawing {
                    // Busy 或原案结束回执明确证明本次未生成，保留一次申请等待下一次可用帧。
                    if response != Reply::Busy
                        && !(response == Reply::NoActive && pending.action == Action::Reinforce)
                    {
                        self.queued = self.queued.saturating_sub(1);
                        self.last_reply = Some(response);
                        notice = Some(reply_notice(response, false));
                    }
                }
                self.last_tick = self.last_tick.max(pending.tick);
            }
        }
        if self.withdrawing
            && self.withdrawal_sent
            && self.latest.is_some_and(|r| {
                r.cars == 0 && matches!(r.phase, Phase::Idle | Phase::Failed | Phase::Unconfirmed)
            })
        {
            self.withdrawing = false;
            self.withdrawal_sent = false;
            self.case = None;
        }
        if self.pending.is_none()
            && let Some(ready) = self.latest.filter(|r| r.tick > self.last_tick)
        {
            let action = if self.withdrawing && !self.withdrawal_sent {
                Some(Action::Withdraw)
            } else if self.queued > 0
                && case == self.case
                && active
                && !matches!(ready.phase, Phase::Streaming | Phase::Withdrawing)
            {
                Some(ready.wave())
            } else {
                None
            };
            if let Some(action) = action {
                if self.submit(action, ready, now).is_err() {
                    self.last_reply = Some(Reply::Unconfirmed);
                    notice = Some(reply_notice(Reply::Unconfirmed, action == Action::Withdraw));
                    self.last_tick = ready.tick;
                }
            }
        }
        let mut display = self.latest.map_or(Display::default(), |r| Display {
            phase: Some(r.phase),
            cars: r.cars,
            seated: r.seated,
            arrived: r.arrived,
            ..Display::default()
        });
        display.queued = self.queued;
        display.reply = self.last_reply;
        display.withdrawing = self.withdrawing;
        if display.phase != self.display.phase
            && matches!(display.phase, Some(Phase::Failed | Phase::Unconfirmed))
        {
            notice = Some((
                "增援车组实际状态未确认，可继续申请。",
                "Additional patrol status unconfirmed. Further requests are available.",
            ));
        }
        let changed = self.display != display;
        self.display = display;
        Change { changed, notice }
    }
}

fn reply_notice(reply: Reply, withdraw: bool) -> (&'static str, &'static str) {
    match (reply, withdraw) {
        (Reply::Accepted, true) => (
            "额外车组已收到撤离指令。",
            "Additional patrols received a withdrawal order.",
        ),
        (Reply::Accepted, false) => (
            "额外两辆巡逻车的申请已受理，等待实际核验。",
            "Two additional patrols requested; awaiting live verification.",
        ),
        (Reply::NoActive, true) => (
            "没有已登记的额外车组。",
            "No additional patrols registered.",
        ),
        (_, true) => (
            "额外车组撤离未确认。",
            "Additional patrol withdrawal unconfirmed.",
        ),
        _ => (
            "额外车组本次申请未确认，可再次申请。",
            "Additional patrol request unconfirmed. You can request again.",
        ),
    }
}

#[derive(Default)]
struct Controller {
    channel: Option<Channel>,
    next_poll: Option<Instant>,
    next_open: Option<Instant>,
}

fn enabled() -> bool {
    std::env::var_os("MANDYMENU_UNIFIED_GAMEPLAY").is_some_and(|v| v == "1")
}
fn controller() -> &'static Mutex<Controller> {
    static CONTROL: OnceLock<Mutex<Controller>> = OnceLock::new();
    CONTROL.get_or_init(|| Mutex::new(Controller::default()))
}

fn open_from_environment() -> io::Result<Channel> {
    let root = crate::start::darner_mods_root()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "unexpected VIper host"))?
        .join("viper")
        .join("mods")
        .join("viper-unified-crew");
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos();
    Channel::open(root, (time << 32) | u128::from(std::process::id()))
}

pub(super) fn offer(case: u64) -> bool {
    enabled()
        && controller().lock().is_ok_and(|mut c| {
            c.channel
                .as_mut()
                .is_some_and(|channel| channel.offer(case))
        })
}

pub(super) fn withdraw() {
    if enabled()
        && let Ok(mut c) = controller().lock()
        && let Some(channel) = &mut c.channel
    {
        channel.user_withdraw();
    }
}

pub(super) fn needs_withdraw() -> bool {
    enabled() && controller().lock().is_ok_and(|c| c.channel.as_ref().is_some_and(|channel| {
        channel.withdrawing || channel.case.is_some() || channel.pending.is_some()
            || channel.latest.is_some_and(|ready| ready.cars > 0 || ready.phase == Phase::Streaming)
    }))
}

pub(super) fn tick(case: Option<u64>, active: bool, now: Instant) -> Change {
    if !enabled() {
        return Change::default();
    }
    let Ok(mut c) = controller().lock() else {
        return Change::default();
    };
    if c.next_poll.is_some_and(|next| next > now) {
        return Change::default();
    }
    c.next_poll = Some(now + POLL_INTERVAL);
    if c.channel.is_none() && c.next_open.is_none_or(|next| next <= now) {
        c.next_open = Some(now + Duration::from_secs(2));
        c.channel = open_from_environment().ok();
    }
    c.channel
        .as_mut()
        .map_or_else(Change::default, |channel| channel.tick(case, active, now))
}

pub(super) fn detail(english: bool) -> Option<String> {
    if !enabled() {
        return None;
    }
    let c = controller().lock().ok()?;
    let display = c.channel.as_ref()?.display;
    if display.phase.is_none() && display.queued == 0 && display.reply.is_none() {
        return None;
    }
    if display.phase.is_none() {
        return Some(if english {
            format!(
                "Additional patrol status unavailable · queued waves {}.",
                display.queued
            )
        } else {
            format!("额外巡逻车组状态过期 · 排队批次 {}。", display.queued)
        });
    }
    let phase = match display.phase {
        Some(Phase::Idle) => ("待命", "Standing by"),
        Some(Phase::Streaming) => ("核验车组", "Verifying crews"),
        Some(Phase::Enroute) => ("赶赴", "En route"),
        Some(Phase::OnScene) => ("到场", "At scene"),
        Some(Phase::Withdrawing) => ("撤离", "Withdrawing"),
        Some(Phase::Failed | Phase::Unconfirmed) => ("未确认", "Unconfirmed"),
        None => ("状态过期", "Status unavailable"),
    };
    if english {
        Some(format!(
            "Additional patrols: {}. Verified cars {} · seated officers {} · cars on scene {} · queued waves {}.",
            phase.1, display.cars, display.seated, display.arrived, display.queued
        ))
    } else {
        Some(format!(
            "额外巡逻车组：{}。已核验车辆 {} · 当前占座警员 {} · 到场车辆 {} · 排队批次 {}。",
            phase.0, display.cars, display.seated, display.arrived, display.queued
        ))
    }
}

fn read_record(path: &Path) -> Option<String> {
    let file = File::open(path).ok()?;
    let mut text = String::new();
    file.take(257).read_to_string(&mut text).ok()?;
    (text.len() <= 256).then_some(text)
}

fn write_record(root: &Path, name: &str, text: &str) -> io::Result<()> {
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let temp = root.join(format!(
        "unified-crew-{}-{}.tmp",
        std::process::id(),
        SERIAL.fetch_add(1, Ordering::Relaxed)
    ));
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temp)?;
    let result = file
        .write_all(text.as_bytes())
        .and_then(|_| file.sync_all());
    drop(file);
    result
        .and_then(|_| fs::rename(&temp, root.join(name)))
        .inspect_err(|_| {
            let _ = fs::remove_file(&temp);
        })
}

#[cfg(test)]
mod tests {
    #[test]
    fn failed_withdrawal_can_be_explicitly_retried_without_replaying_automatically() {
        let mut c = channel();
        let now = Instant::now();
        c.case = Some(7);
        record(&c, "ready.txt", "UC1 33 100 on_scene 2 4 2");
        c.user_withdraw();
        c.tick(Some(7), true, now);
        assert_eq!(c.pending.unwrap().action, Action::Withdraw);
        record(&c, "result.txt", "UC1 33 1 failed");
        record(&c, "ready.txt", "UC1 33 200 on_scene 2 4 2");
        c.tick(None, false, now);
        assert!(c.pending.is_none());
        assert!(c.withdrawing && c.withdrawal_sent);
        c.user_withdraw();
        c.tick(None, false, now);
        assert_eq!(c.pending.unwrap().id, 2);
        record(&c, "result.txt", "UC1 33 2 expired");
        record(&c, "ready.txt", "UC1 33 300 on_scene 2 4 2");
        c.tick(None, false, now);
        assert_eq!(c.pending.unwrap().id, 3);
        fs::remove_dir_all(c.root).unwrap();
    }
    use super::*;

    fn channel() -> Channel {
        static ID: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "unified-crew-test-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Channel::open(root, 33).unwrap()
    }

    fn record(c: &Channel, name: &str, text: &str) {
        write_record(&c.root, name, text).unwrap();
    }

    #[test]
    fn queues_each_manual_request_and_retries_explicit_busy() {
        let mut c = channel();
        let now = Instant::now();
        record(&c, "ready.txt", "UC1 33 100 idle 0 0 0");
        assert!(c.offer(7));
        assert!(c.offer(7));
        c.tick(Some(7), true, now);
        assert_eq!(
            read_record(&c.root.join("request.txt")).unwrap(),
            "UC1 33 1 2100 first"
        );
        record(&c, "result.txt", "UC1 33 1 busy");
        record(&c, "ready.txt", "UC1 33 200 idle 0 0 0");
        c.tick(Some(7), true, now);
        assert_eq!(c.queued, 2);
        assert_eq!(c.pending.unwrap().id, 2);
        record(&c, "result.txt", "UC1 33 2 accepted");
        record(&c, "ready.txt", "UC1 33 300 streaming 0 0 0");
        c.tick(Some(7), true, now);
        assert_eq!(c.queued, 1);
        assert!(c.pending.is_none());
        record(&c, "ready.txt", "UC1 33 400 enroute 2 4 0");
        c.tick(Some(7), true, now);
        assert_eq!(
            read_record(&c.root.join("request.txt")).unwrap(),
            "UC1 33 3 2400 reinforce"
        );
        fs::remove_dir_all(c.root).unwrap();
    }

    #[test]
    fn stale_receipt_timeout_and_case_change_never_repeat_uncertain_request() {
        let mut c = channel();
        let now = Instant::now();
        record(&c, "ready.txt", "UC1 33 100 idle 0 0 0");
        assert!(c.offer(7));
        c.tick(Some(7), true, now);
        record(&c, "result.txt", "UC1 32 1 accepted");
        c.tick(Some(7), true, now + REPLY_TIMEOUT);
        assert_eq!(c.queued, 0);
        assert_eq!(c.last_reply, Some(Reply::Unconfirmed));
        assert_eq!(c.id, 1);
        record(&c, "ready.txt", "UC1 33 200 enroute 2 4 0");
        c.tick(Some(8), true, now + REPLY_TIMEOUT);
        assert_eq!(c.pending.unwrap().action, Action::Withdraw);
        fs::remove_dir_all(c.root).unwrap();
    }

    #[test]
    fn strict_readback_and_session_match() {
        assert!(Ready::parse("UC1 33 100 enroute 2 5 0").is_none());
        assert!(Ready::parse("UC1 33 100 enroute 2 4 3").is_none());
        assert!(reply("UC1 33 2 accepted", 33, 1).is_none());
        let c = channel();
        record(&c, "ready.txt", "UC1 32 100 idle 0 0 0");
        assert!(c.ready().is_none());
        fs::remove_dir_all(c.root).unwrap();
    }
}
