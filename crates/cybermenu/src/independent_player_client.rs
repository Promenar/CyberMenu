//! 独立玩家候选 IP1 文件客户端。只通过公开 SDK 提供者请求功能。
use super::unified_lfr_client::{component_root, read_record, write_record};
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const DIRECTORY: &str = "police-independent-player";
const POLL_INTERVAL: Duration = Duration::from_millis(200);
const LEASE_INTERVAL: Duration = Duration::from_secs(1);
const RECEIPT_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Intent { Heal, Repair, Stamina, Ragdoll, Invincible }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Operation { Heal, Repair, StaminaOn, StaminaOff, RagdollOn, RagdollOff, Release }

impl Operation {
    fn wire(self) -> &'static str {
        match self {
            Self::Heal => "heal", Self::Repair => "repair", Self::StaminaOn => "stamina_on",
            Self::StaminaOff => "stamina_off", Self::RagdollOn => "ragdoll_on",
            Self::RagdollOff => "ragdoll_off", Self::Release => "release",
        }
    }
    fn bit(self) -> u8 {
        match self {
            Self::StaminaOn | Self::StaminaOff => 1,
            Self::RagdollOn | Self::RagdollOff => 2,
            _ => 0,
        }
    }
    fn starts_lease(self) -> bool {
        matches!(self, Self::StaminaOn | Self::RagdollOn)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase { Ready, NoPlayer, Transition, Recovering }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Report {
    epoch: u64,
    tick: u64,
    phase: Phase,
    actor: u64,
    heal: bool,
    repair: bool,
    stamina: Option<bool>,
    ragdoll: Option<bool>,
}

impl Report {
    fn parse(text: &str, session: u128) -> Option<Self> {
        let mut fields = text.split_ascii_whitespace();
        if fields.next()? != "IP1" || fields.next()?.parse::<u128>().ok()? != session { return None; }
        let epoch = fields.next()?.parse::<u64>().ok()?;
        let tick = fields.next()?.parse::<u64>().ok()?;
        let phase = match fields.next()? {
            "ready" => Phase::Ready, "no_player" => Phase::NoPlayer,
            "transition" => Phase::Transition, "recovering" => Phase::Recovering,
            _ => return None,
        };
        let actor = fields.next()?.parse::<u64>().ok()?;
        let cap = |s| match s { "ready" => Some(true), "unavailable" => Some(false), _ => None };
        let heal = cap(fields.next()?)?;
        let repair = cap(fields.next()?)?;
        if fields.next()? != "unavailable" { return None; }
        let stamina_cap = cap(fields.next()?)?;
        let ragdoll_cap = cap(fields.next()?)?;
        let flag = |s| match s { "1" => Some(Some(true)), "0" => Some(Some(false)), "?" => Some(None), _ => None };
        let stamina = flag(fields.next()?)?;
        let ragdoll = flag(fields.next()?)?;
        if fields.next().is_some() || session == 0 || epoch == 0
            || phase == Phase::Ready && (actor == 0 || stamina_cap != stamina.is_some() || ragdoll_cap != ragdoll.is_some())
            || phase != Phase::Ready && (heal || repair || stamina_cap || ragdoll_cap) {
            return None;
        }
        Some(Self { epoch, tick, phase, actor, heal, repair,
            stamina: if stamina_cap { stamina } else { None },
            ragdoll: if ragdoll_cap { ragdoll } else { None } })
    }

    fn operation(self, intent: Intent, owned: u8) -> Option<Operation> {
        if self.phase != Phase::Ready { return None; }
        match intent {
            Intent::Heal if self.heal => Some(Operation::Heal),
            Intent::Repair if self.repair => Some(Operation::Repair),
            Intent::Stamina if self.stamina == Some(false) => Some(Operation::StaminaOn),
            Intent::Stamina if self.stamina == Some(true) && owned & 1 != 0 => Some(Operation::StaminaOff),
            Intent::Ragdoll if self.ragdoll == Some(false) => Some(Operation::RagdollOn),
            Intent::Ragdoll if self.ragdoll == Some(true) && owned & 2 != 0 => Some(Operation::RagdollOff),
            _ => None,
        }
    }

    fn on(self, intent: Intent) -> Option<bool> {
        match intent { Intent::Stamina => self.stamina, Intent::Ragdoll => self.ragdoll, _ => None }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Feedback {
    Waiting, Busy, Ready, Submitted, External, Unavailable, Failed,
    Applied, Expired, Changed, Unconfirmed,
}

impl Feedback {
    pub(super) fn text(self) -> (&'static str, &'static str) {
        match self {
            Self::Waiting => ("等待独立组件", "Waiting for independent provider"),
            Self::Busy | Self::Submitted => ("等待回执", "Awaiting receipt"),
            Self::Ready => ("执行", "Run"),
            Self::External => ("由外部开启", "Enabled externally"),
            Self::Unavailable => ("不可用", "Unavailable"),
            Self::Failed => ("执行失败", "Failed"),
            Self::Applied => ("已确认", "Confirmed"),
            Self::Expired => ("请求已过期", "Request expired"),
            Self::Changed => ("目标或会话已变化", "Target or session changed"),
            Self::Unconfirmed => ("结果待确认", "Unconfirmed"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pending {
    epoch: u64,
    actor: u64,
    id: u64,
    operation: Operation,
    started: Instant,
}

fn receipt(text: &str, session: u128, pending: Pending) -> Option<Feedback> {
    let mut fields = text.split_ascii_whitespace();
    if fields.next()? != "IP1" || fields.next()?.parse::<u128>().ok()? != session
        || fields.next()?.parse::<u64>().ok()? != pending.epoch || fields.next()?.parse::<u64>().ok()? != pending.id {
        return None;
    }
    let result = match fields.next()? {
        "consumed" => Feedback::Busy, "ok" => Feedback::Applied,
        "expired" => Feedback::Expired, "stale" | "changed" => Feedback::Changed,
        "unavailable" => Feedback::Unavailable, "failed" => Feedback::Failed,
        "unconfirmed" => Feedback::Unconfirmed, _ => return None,
    };
    fields.next().is_none().then_some(result)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct View {
    pub feedback: Feedback,
    pub enabled: bool,
    pub on: Option<bool>,
}

pub(super) struct Client {
    enabled: bool,
    root: Option<PathBuf>,
    session: u128,
    published: bool,
    lost: bool,
    report: Option<Report>,
    pending: Option<Pending>,
    next_id: u64,
    owned: u8,
    release_needed: bool,
    last_lease: Option<(u64, u64, Instant)>,
    await_fresh: Option<(u64, u64)>,
    next_poll: Option<Instant>,
    completion: Option<Feedback>,
}

impl Client {
    pub(super) fn load() -> Self {
        let enabled = std::env::var_os("MANDYMENU_INDEPENDENT_PLAYER").as_deref() ==
            Some(std::ffi::OsStr::new("1")) && !super::trainer::enabled();
        let root = enabled.then(|| component_root(DIRECTORY)).flatten();
        let session = SystemTime::now().duration_since(UNIX_EPOCH).ok()
            .map_or(0, |t| (t.as_nanos() << 32) | u128::from(std::process::id()));
        Self::new(enabled, root, session)
    }

    fn new(enabled: bool, root: Option<PathBuf>, session: u128) -> Self {
        Self {
            enabled, root, session, published: false, lost: false, report: None,
            pending: None, next_id: 1, owned: 0, release_needed: false,
            last_lease: None, await_fresh: None, next_poll: None, completion: None,
        }
    }

    #[cfg(test)]
    pub(super) fn waiting_for_test() -> Self { Self::new(true, None, 20) }

    pub(super) fn enabled(&self) -> bool { self.enabled }

    pub(super) fn view(&self, intent: Intent) -> View {
        let on = self.report.and_then(|r| r.on(intent));
        let feedback = if intent == Intent::Invincible { Feedback::Unavailable }
            else if self.pending.is_some() || self.release_needed { Feedback::Busy }
            else if self.await_fresh.is_some() { Feedback::Waiting }
            else if let Some(report) = self.report {
                if report.operation(intent, self.owned).is_some() { Feedback::Ready }
                else if on == Some(true) { Feedback::External }
                else if report.phase != Phase::Ready { Feedback::Waiting }
                else { Feedback::Unavailable }
            } else { Feedback::Waiting };
        View { feedback, enabled: feedback == Feedback::Ready, on }
    }

    fn session_matches(&self) -> bool {
        let Some(root) = &self.root else { return false; };
        let Some(text) = read_record(&root.join("session.txt"), 64, false) else { return false; };
        let mut fields = text.split_ascii_whitespace();
        fields.next() == Some("IP1") && fields.next().and_then(|id| id.parse::<u128>().ok()) == Some(self.session)
            && fields.next().is_none()
    }

    fn write(&self, name: &str, text: &str) -> bool {
        self.root.as_ref().is_some_and(|root| write_record(root, name, text).is_ok())
    }

    fn invalidate(&mut self, result: Feedback) {
        self.report = None;
        self.owned = 0;
        self.release_needed = false;
        self.last_lease = None;
        self.await_fresh = None;
        if self.pending.take().is_some() { self.completion = Some(result); }
    }

    fn renew(&mut self, report: Report, now: Instant) -> bool {
        if let Some((epoch, tick, sent)) = self.last_lease {
            if epoch == report.epoch && tick == report.tick {
                return now.saturating_duration_since(sent) <= Duration::from_secs(2);
            }
            if epoch == report.epoch && now.saturating_duration_since(sent) < LEASE_INTERVAL {
                return true;
            }
        }
        if !self.write("lease.txt", &format!("IP1 {} {} {}", self.session, report.epoch, report.tick)) {
            return false;
        }
        self.last_lease = Some((report.epoch, report.tick, now));
        true
    }

    fn submit(&mut self, report: Report, op: Operation, now: Instant) -> bool {
        if self.pending.is_some() || !self.session_matches() { return false; }
        if op.starts_lease() && !self.renew(report, now) { return false; }
        let id = self.next_id;
        let Some(next) = id.checked_add(1) else { return false; };
        self.next_id = next;
        let actor = if op == Operation::Release { 0 } else { report.actor };
        let expires = report.tick.saturating_add(2500);
        let text = format!("IP1 {} {} {id} {expires} {actor} {}", self.session, report.epoch, op.wire());
        if !self.write("request.txt", &text) { return false; }
        self.pending = Some(Pending { epoch: report.epoch, actor, id, operation: op, started: now });
        true
    }

    fn refresh(&mut self, now: Instant, focused: bool) {
        if !self.enabled || self.session == 0 || self.lost { return; }
        if !self.published {
            if !focused || !self.write("session.txt", &format!("IP1 {}", self.session)) { return; }
            self.published = true;
        }
        if !self.session_matches() {
            self.lost = true;
            self.invalidate(Feedback::Changed);
            return;
        }
        let report = self.root.as_ref().and_then(|root| read_record(&root.join("ready.txt"), 256, true))
            .and_then(|text| Report::parse(&text, self.session));
        let Some(report) = report else {
            self.release_needed |= self.owned != 0 || self.pending.is_some_and(|p| p.operation.starts_lease());
            self.report = None;
            self.owned = 0;
            self.last_lease = None;
            return;
        };
        if self.report.is_some_and(|old| old.epoch != report.epoch || old.actor != report.actor || old.tick > report.tick)
            || self.pending.is_some_and(|p| p.epoch != report.epoch || p.actor != 0 && p.actor != report.actor) {
            self.invalidate(Feedback::Changed);
            self.await_fresh = Some((report.epoch, report.tick));
        }
        self.report = Some(report);
        if self.await_fresh.is_some_and(|(epoch, tick)| epoch != report.epoch || report.tick > tick) {
            self.await_fresh = None;
        }
        if !focused && (self.owned != 0 || self.pending.is_some_and(|p| p.operation.starts_lease())) {
            self.owned = 0;
            self.release_needed = true;
        }
        if let Some(pending) = self.pending {
            let result = self.root.as_ref().and_then(|root| read_record(&root.join("result.txt"), 256, false))
                .and_then(|text| receipt(&text, self.session, pending))
                .filter(|&result| result != Feedback::Busy);
            let result = result.or_else(|| (now.saturating_duration_since(pending.started) >= RECEIPT_TIMEOUT).then_some(Feedback::Unconfirmed));
            if let Some(result) = result {
                self.pending = None;
                self.await_fresh = Some((report.epoch, report.tick));
                if pending.operation.starts_lease() && result == Feedback::Applied && focused && !self.release_needed {
                    self.owned |= pending.operation.bit();
                } else {
                    self.owned &= !pending.operation.bit();
                }
                if pending.operation == Operation::Release {
                    self.release_needed = false;
                    self.owned = 0;
                    self.last_lease = None;
                }
                self.completion = Some(result);
            }
        }
        if self.await_fresh.is_none() && self.pending.is_none() {
            if report.stamina == Some(false) { self.owned &= !1; }
            if report.ragdoll == Some(false) { self.owned &= !2; }
        }
        if self.release_needed && self.pending.is_none() {
            let _ = self.submit(report, Operation::Release, now);
            return;
        }
        if focused && report.phase == Phase::Ready
            && (self.owned != 0 || self.pending.is_some_and(|p| p.operation.starts_lease()))
            && !self.renew(report, now) {
            self.owned = 0;
            self.release_needed = true;
        }
    }

    pub(super) fn poll(&mut self, now: Instant, focused: bool) -> bool {
        if !self.enabled || self.next_poll.is_some_and(|next| now < next) { return false; }
        self.next_poll = Some(now + POLL_INTERVAL);
        let before = [Intent::Heal, Intent::Repair, Intent::Stamina, Intent::Ragdoll].map(|intent| self.view(intent));
        self.refresh(now, focused);
        before != [Intent::Heal, Intent::Repair, Intent::Stamina, Intent::Ragdoll].map(|intent| self.view(intent))
            || self.completion.is_some()
    }

    pub(super) fn activate(&mut self, intent: Intent, now: Instant, focused: bool) -> Feedback {
        if !self.enabled || !focused { return Feedback::Waiting; }
        self.refresh(now, focused);
        let view = self.view(intent);
        if !view.enabled { return view.feedback; }
        let Some(report) = self.report else { return Feedback::Waiting; };
        let Some(operation) = report.operation(intent, self.owned) else { return Feedback::Unavailable; };
        if self.submit(report, operation, now) { Feedback::Submitted } else { Feedback::Failed }
    }

    pub(super) fn take_completion(&mut self) -> Option<Feedback> { self.completion.take() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct Fixture { root: PathBuf, client: Client, now: Instant }
    impl Fixture {
        fn new() -> Self {
            static SERIAL: AtomicU64 = AtomicU64::new(0);
            let root = std::env::temp_dir().join(format!("independent-player-client-{}-{}", std::process::id(), SERIAL.fetch_add(1, Ordering::Relaxed)));
            std::fs::create_dir(&root).unwrap();
            let now = Instant::now();
            let mut client = Client::new(true, Some(root.clone()), 20);
            client.poll(now, true);
            Self { root, client, now }
        }
        fn write(&self, name: &str, text: &str) { write_record(&self.root, name, text).unwrap(); }
        fn read(&self, name: &str) -> Option<String> { read_record(&self.root.join(name), 256, false) }
        fn ready(&self, tick: u64, actor: u64, stamina: bool) {
            self.write("ready.txt", &format!("IP1 20 1000 {tick} ready {actor} ready ready unavailable ready ready {} 0", u8::from(stamina)));
        }
        fn poll(&mut self, focused: bool) {
            self.now += Duration::from_millis(1200);
            self.client.poll(self.now, focused);
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            for name in ["session.txt", "ready.txt", "request.txt", "result.txt", "lease.txt"] {
                let _ = std::fs::remove_file(self.root.join(name));
            }
            let _ = std::fs::remove_dir(&self.root);
        }
    }

    #[test]
    fn session_and_strict_heartbeat_are_required_before_submission() {
        let mut f = Fixture::new();
        assert_eq!(f.read("session.txt").as_deref(), Some("IP1 20"));
        assert_eq!(f.client.activate(Intent::Heal, f.now, true), Feedback::Waiting);
        assert!(f.read("request.txt").is_none());
        f.write("ready.txt", "IP1 99 1000 100 ready 1 ready ready unavailable ready ready 0 0");
        assert_eq!(f.client.activate(Intent::Heal, f.now, true), Feedback::Waiting);
        f.ready(100, 1, false);
        assert_eq!(f.client.activate(Intent::Heal, f.now, true), Feedback::Submitted);
        assert_eq!(f.read("request.txt").as_deref(), Some("IP1 20 1000 1 2600 1 heal"));
        assert_eq!(f.client.activate(Intent::Repair, f.now, true), Feedback::Busy);
        f.write("result.txt", "IP1 20 1000 1 consumed");
        f.poll(true);
        assert!(f.client.take_completion().is_none());
        assert_eq!(f.client.view(Intent::Repair).feedback, Feedback::Busy);
        f.write("result.txt", "IP1 20 1000 1 ok");
        f.poll(true);
        assert_eq!(f.client.take_completion(), Some(Feedback::Applied));
        f.ready(1500, 1, false);
        f.poll(true);
        assert_eq!(f.client.activate(Intent::Repair, f.now, true), Feedback::Submitted);
        assert_eq!(f.read("request.txt").as_deref(), Some("IP1 20 1000 2 4000 1 repair"));
    }

    #[test]
    fn owner_and_actor_switch_clear_pending_operations_without_replay() {
        let mut f = Fixture::new();
        f.ready(100, 1, false);
        assert_eq!(f.client.activate(Intent::Stamina, f.now, true), Feedback::Submitted);
        assert_eq!(f.read("lease.txt").as_deref(), Some("IP1 20 1000 100"));
        f.ready(1500, 2, false);
        f.poll(true);
        assert_eq!(f.client.take_completion(), Some(Feedback::Changed));
        let previous = f.read("request.txt");
        assert_eq!(f.client.activate(Intent::Heal, f.now, true), Feedback::Waiting);
        assert_eq!(f.read("request.txt"), previous);
        f.ready(2700, 2, false);
        f.poll(true);
        assert_eq!(f.client.view(Intent::Heal).feedback, Feedback::Ready);
        f.write("ready.txt", "IP1 20 2000 100 ready 2 ready ready unavailable ready ready 0 0");
        f.poll(true);
        assert_eq!(f.client.activate(Intent::Heal, f.now, true), Feedback::Waiting);
        assert_eq!(f.read("request.txt"), previous);
        f.write("ready.txt", "IP1 20 2000 1400 ready 2 ready ready unavailable ready ready 0 0");
        f.poll(true);
        assert_eq!(f.client.view(Intent::Heal).feedback, Feedback::Ready);
        f.write("session.txt", "IP1 21");
        f.poll(true);
        assert_eq!(f.client.activate(Intent::Heal, f.now, true), Feedback::Waiting);
        assert_eq!(f.read("request.txt"), previous);
        assert_eq!(f.read("session.txt").as_deref(), Some("IP1 21"));
    }

    #[test]
    fn observed_external_state_is_not_changed_and_owned_lease_stops_on_focus_loss() {
        let mut f = Fixture::new();
        f.ready(100, 1, true);
        assert_eq!(f.client.activate(Intent::Stamina, f.now, true), Feedback::External);
        assert!(f.read("request.txt").is_none());
        assert_eq!(f.client.activate(Intent::Invincible, f.now, true), Feedback::Unavailable);
        f.ready(200, 1, false);
        assert_eq!(f.client.activate(Intent::Stamina, f.now, true), Feedback::Submitted);
        f.write("result.txt", "IP1 20 1000 1 ok");
        f.ready(1500, 1, true);
        f.poll(true);
        assert_eq!(f.client.take_completion(), Some(Feedback::Applied));
        let last_lease = f.read("lease.txt");
        f.ready(3000, 1, true);
        f.poll(false);
        assert_eq!(f.read("lease.txt"), last_lease);
        assert_eq!(f.read("request.txt").as_deref(), Some("IP1 20 1000 2 5500 0 release"));
        f.write("result.txt", "IP1 20 1000 2 ok");
        f.ready(4500, 1, false);
        f.poll(false);
        assert_eq!(f.client.take_completion(), Some(Feedback::Applied));
        assert_eq!(f.client.owned, 0);
    }
}

