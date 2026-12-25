//! PoliceMenu 对 VIper 的单次故事任务通过请求；只使用该模组的本地数据目录。
#[allow(dead_code)]
#[path = "viper_pass_protocol.rs"]
mod protocol;

use protocol::{Ready, Receipt, ReceiptCode};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const READY_MAX_AGE: Duration = Duration::from_secs(2);
const START_WAIT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(3);
const REQUEST_LIFETIME_MS: u64 = 2000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassState { Checking, Ready, Waiting, Pending, Submitted, Unsupported, Unconfirmed }

pub struct Channel {
    root: PathBuf,
    session: u128,
    started: Instant,
    last_id: u64,
    last_request_tick: u64,
    pending: Option<(u64, Instant)>,
}

impl Channel {
    pub fn from_environment(now: Instant) -> io::Result<Self> {
        if std::env::var_os("MANDYMENU_VIPER_MISSION_PASS").as_deref() != Some(std::ffi::OsStr::new("1")) {
            return Err(io::Error::new(io::ErrorKind::NotFound, "VIper mission pass is not enabled"));
        }
        let root = crate::start::darner_mods_root()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "unexpected VIper host"))?
            .join("viper").join("mods").join("police-mission-pass");
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).map_err(io::Error::other)?.as_nanos();
        let session = (timestamp << 32) | u128::from(std::process::id());
        Self::open(root, session, now)
    }

    pub fn open(root: PathBuf, session: u128, now: Instant) -> io::Result<Self> {
        if !root.is_dir() || session == 0 { return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid VIper channel")); }
        write_record(&root, "session.txt", &format!("PM1 {session}"))?;
        Ok(Self { root, session, started: now, last_id: 0, last_request_tick: 0, pending: None })
    }

    fn ready(&self) -> Option<Ready> {
        let path = self.root.join("ready.txt");
        let age = fs::metadata(&path).ok()?.modified().ok()?.elapsed().ok()?;
        if age > READY_MAX_AGE { return None; }
        let ready = Ready::parse(&read_record(&path)?)?;
        (ready.session == self.session).then_some(ready)
    }

    fn state(&self, ready: Option<Ready>, now: Instant) -> PassState {
        if self.pending.is_some() { return PassState::Pending; }
        match ready {
            Some(value) if value.tick <= self.last_request_tick => PassState::Pending,
            Some(value) if value.active => PassState::Ready,
            Some(_) => PassState::Waiting,
            None if now.saturating_duration_since(self.started) < START_WAIT => PassState::Checking,
            None => PassState::Unsupported,
        }
    }

    pub fn submit(&mut self, now: Instant) -> PassState {
        let ready = self.ready();
        let state = self.state(ready, now);
        if state != PassState::Ready { return state; }
        let ready = ready.expect("Ready requires a current heartbeat");
        let Some(id) = self.last_id.checked_add(1) else { return PassState::Unsupported; };
        let expires = ready.tick.saturating_add(REQUEST_LIFETIME_MS);
        let text = format!("PM1 {} {id} {expires}", self.session);
        if write_record(&self.root, "request.txt", &text).is_err() { return PassState::Unconfirmed; }
        self.last_id = id;
        self.last_request_tick = ready.tick;
        self.pending = Some((id, now));
        PassState::Pending
    }

    pub fn is_pending(&self) -> bool { self.pending.is_some() }

    pub fn refresh(&mut self, now: Instant) -> (PassState, Option<PassState>) {
        let mut notice = None;
        if let Some((id, started)) = self.pending {
            let receipt = read_record(&self.root.join("result.txt")).and_then(|text| Receipt::parse(&text))
                .filter(|receipt| receipt.session == self.session && receipt.id == id);
            notice = match receipt.map(|value| value.code) {
                Some(ReceiptCode::Accepted) => Some(PassState::Submitted),
                Some(ReceiptCode::NoActive) => Some(PassState::Waiting),
                Some(ReceiptCode::Error) => Some(PassState::Unsupported),
                Some(ReceiptCode::Expired) => Some(PassState::Unconfirmed),
                _ if now.saturating_duration_since(started) >= REQUEST_TIMEOUT => Some(PassState::Unconfirmed),
                _ => None,
            };
            if notice.is_some() { self.pending = None; }
        }
        (self.state(self.ready(), now), notice)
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
    let temp = root.join(format!("police-pass-{}-{}.tmp", std::process::id(), SERIAL.fetch_add(1, Ordering::Relaxed)));
    let mut file = OpenOptions::new().create_new(true).write(true).open(&temp)?;
    let result = file.write_all(text.as_bytes()).and_then(|_| file.sync_all());
    drop(file);
    result.and_then(|_| fs::rename(&temp, root.join(name))).inspect_err(|_| { let _ = fs::remove_file(&temp); })
}
