//! US1 本地小队客户端；只访问正常宿主的独立模组数据目录。
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const READY_MAX_AGE: Duration = Duration::from_secs(2);
const START_WAIT: Duration = Duration::from_secs(10);
const POLL_INTERVAL: Duration = Duration::from_millis(250);
const FAST_TIMEOUT: Duration = Duration::from_secs(5);
const AIM_SUMMON_READY_TIMEOUT: Duration = Duration::from_secs(10);
const SUMMON_TIMEOUT: Duration = Duration::from_secs(65);
const DISMISS_TIMEOUT: Duration = Duration::from_secs(16);
const BOARD_TIMEOUT: Duration = Duration::from_secs(20);
const TRANSPORT_TIMEOUT: Duration = Duration::from_secs(150);
const TRANSPORT_BOARD_TIMEOUT: Duration = Duration::from_secs(26);
const TAKEOVER_TIMEOUT: Duration = Duration::from_secs(36);
const REQUEST_LIFETIME_MS: u64 = 2000;
const MAX_NAME_BYTES: usize = 80;
const MAX_MEMBERS: usize = 256;
const MAX_SUMMONED_MEMBERS: usize = 3;
const MAX_ITEMS: usize = 512;
const RECORD_LIMIT: usize = 512;
const ROSTER_LIMIT: usize = 3 * 1024 * 1024;
const LIVE_LIMIT: usize = 32 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Status {
    Disabled,
    Checking,
    Ready,
    Busy,
    NoPlayer,
    InvalidStore,
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MemberPhase {
    Stored,
    Streaming,
    Dressing,
    Following,
    FollowOrdered,
    Standby,
    StandbyOrdered,
    Boarding,
    Passenger,
    Leaving,
    DismissPending,
    Unconfirmed,
}

impl MemberPhase {
    fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "streaming" => Self::Streaming,
            "dressing" => Self::Dressing,
            "following" => Self::Following,
            "follow_ordered" => Self::FollowOrdered,
            "standby" => Self::Standby,
            "standby_ordered" => Self::StandbyOrdered,
            "boarding" => Self::Boarding,
            "passenger" => Self::Passenger,
            "leaving" => Self::Leaving,
            "dismiss_pending" => Self::DismissPending,
            "unconfirmed" => Self::Unconfirmed,
            _ => return None,
        })
    }

    fn ready_for_order(self) -> bool {
        matches!(
            self,
            Self::Following
                | Self::FollowOrdered
                | Self::Standby
                | Self::StandbyOrdered
                | Self::Passenger
                | Self::Leaving
        )
    }

    pub(super) fn ready_for_board(self) -> bool {
        matches!(
            self,
            Self::Following
                | Self::FollowOrdered
                | Self::Standby
                | Self::StandbyOrdered
                | Self::Passenger
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Member {
    pub id: u64,
    pub name: String,
    pub model: u64,
    pub phase: MemberPhase,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Action {
    Recruit { preset: u64, name: String },
    RecruitAim { name: Option<String> },
    Summon(u64),
    Follow(u64),
    Standby(u64),
    Board(u64),
    Dismiss(u64),
    DispatchTransport,
    SetDestination,
    BoardTransport,
    RideTransport,
    Takeover,
}

impl Action {
    fn encode(&self) -> Option<String> {
        Some(match self {
            Self::Recruit { preset, name } if *preset != 0 && valid_name(name) => {
                format!("recruit {preset} {}", encode_name(name))
            }
            Self::RecruitAim { name: None } => "recruit_aim".into(),
            Self::RecruitAim { name: Some(name) } if valid_name(name) => {
                format!("recruit_aim {}", encode_name(name))
            }
            Self::Summon(id) if *id != 0 => format!("summon {id}"),
            Self::Follow(id) if *id != 0 => format!("follow {id}"),
            Self::Standby(id) if *id != 0 => format!("standby {id}"),
            Self::Board(id) if *id != 0 => format!("board {id}"),
            Self::Dismiss(id) if *id != 0 => format!("dismiss {id}"),
            Self::DispatchTransport => "dispatch_transport".into(),
            Self::SetDestination => "set_destination".into(),
            Self::BoardTransport => "board_transport".into(),
            Self::RideTransport => "ride_transport".into(),
            Self::Takeover => "takeover".into(),
            _ => return None,
        })
    }

    fn member(&self) -> u64 {
        match *self {
            Self::Recruit { .. }
            | Self::RecruitAim { .. }
            | Self::DispatchTransport
            | Self::SetDestination
            | Self::BoardTransport
            | Self::RideTransport
            | Self::Takeover => 0,
            Self::Summon(id)
            | Self::Follow(id)
            | Self::Standby(id)
            | Self::Board(id)
            | Self::Dismiss(id) => id,
        }
    }

    fn timeout(&self) -> Duration {
        match self {
            Self::Summon(_) => SUMMON_TIMEOUT,
            Self::Dismiss(_) => DISMISS_TIMEOUT,
            Self::Board(_) => BOARD_TIMEOUT,
            Self::DispatchTransport | Self::RideTransport => TRANSPORT_TIMEOUT,
            Self::BoardTransport => TRANSPORT_BOARD_TIMEOUT,
            Self::Takeover => TAKEOVER_TIMEOUT,
            _ => FAST_TIMEOUT,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ResultCode {
    Consumed,
    Pending,
    Ok,
    AlreadyRecruited,
    Ordered,
    Expired,
    Busy,
    Unavailable,
    Invalid,
    InvalidStore,
    ModelUnconfirmed,
    NoPlayer,
    NoVehicle,
    NoSeat,
    NotFound,
    NotLive,
    ActorChanged,
    ApplyFailed,
    IoError,
    Unconfirmed,
}

impl ResultCode {
    fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "consumed" => Self::Consumed,
            "pending" => Self::Pending,
            "ok" => Self::Ok,
            "already_recruited" => Self::AlreadyRecruited,
            "ordered" => Self::Ordered,
            "expired" => Self::Expired,
            "busy" => Self::Busy,
            "unavailable" => Self::Unavailable,
            "invalid" => Self::Invalid,
            "invalid_store" => Self::InvalidStore,
            "model_unconfirmed" => Self::ModelUnconfirmed,
            "no_player" => Self::NoPlayer,
            "no_vehicle" => Self::NoVehicle,
            "no_seat" => Self::NoSeat,
            "not_found" => Self::NotFound,
            "not_live" => Self::NotLive,
            "actor_changed" => Self::ActorChanged,
            "apply_failed" => Self::ApplyFailed,
            "io_error" => Self::IoError,
            "unconfirmed" => Self::Unconfirmed,
            _ => return None,
        })
    }
    fn terminal(self) -> bool {
        !matches!(self, Self::Consumed | Self::Pending)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Receipt {
    pub member: u64,
    pub code: ResultCode,
    pub id: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AimRecruitPhase {
    Recruiting,
    Recruited,
    AlreadyRecruited,
    WaitingToSummon,
    Summoning,
    Summoned,
    Full,
    RecruitFailed(ResultCode),
    SummonFailed(ResultCode),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct AimRecruitReport {
    pub request: u64,
    pub member: u64,
    pub phase: AimRecruitPhase,
}

enum AimRecruitTask {
    Recruit { request: u64, auto_summon: bool },
    Wait { member: Member, deadline: Instant },
    Summon { request: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum TransportPhase {
    #[default]
    Unconfirmed,
    None,
    Preparing,
    Approaching,
    Arrived,
    Boarding,
    Boarded,
    Riding,
    Reached,
    TakingOver,
    Manual,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) struct TransportSnapshot {
    pub phase: TransportPhase,
    pub destination: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct TransportRide {
    pub id: u64,
    pub started: u64,
    pub target: (f32, f32),
}

fn coordinate(value: &str) -> Option<f32> {
    value
        .parse::<f32>()
        .ok()
        .filter(|value| value.is_finite() && value.abs() < 1_000_000.0)
}

fn parse_transport(text: &str, ready: Ready) -> Option<(TransportSnapshot, Option<TransportRide>)> {
    let mut fields = text.split_ascii_whitespace();
    if fields.next()? != "US1"
        || fields.next()?.parse::<u128>().ok()? != ready.session
        || fields.next()?.parse::<u64>().ok()? != ready.tick
    {
        return None;
    }
    let phase = match fields.next()? {
        "none" => TransportPhase::None,
        "preparing" => TransportPhase::Preparing,
        "approaching" => TransportPhase::Approaching,
        "arrived" => TransportPhase::Arrived,
        "boarding" => TransportPhase::Boarding,
        "boarded" => TransportPhase::Boarded,
        "riding" => TransportPhase::Riding,
        "reached" => TransportPhase::Reached,
        "taking_over" => TransportPhase::TakingOver,
        "manual" => TransportPhase::Manual,
        "unconfirmed" => TransportPhase::Unconfirmed,
        _ => return None,
    };
    let destination = match fields.next()? {
        "0" => false,
        "1" => true,
        _ => return None,
    };
    let ride = match fields.next() {
        None => None,
        Some("ride")
            if destination
                && matches!(
                    phase,
                    TransportPhase::Boarded | TransportPhase::Riding | TransportPhase::Reached
                ) =>
        {
            let id = fields.next()?.parse::<u64>().ok()?;
            let started = fields.next()?.parse::<u64>().ok()?;
            if id == 0 || started > ready.tick {
                return None;
            }
            Some(TransportRide {
                id,
                started,
                target: (coordinate(fields.next()?)?, coordinate(fields.next()?)?),
            })
        }
        _ => return None,
    };
    fields
        .next()
        .is_none()
        .then_some((TransportSnapshot { phase, destination }, ride))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ready {
    session: u128,
    tick: u64,
    state: Status,
    roster_count: usize,
    live_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct OperationObservation {
    pub minute: u16,
    pub position: (f32, f32),
    pub waypoint: Option<(f32, f32)>,
}

fn parse_operation(text: &str, ready: Ready) -> Option<OperationObservation> {
    let mut fields = text.split_ascii_whitespace();
    if fields.next()? != "US1"
        || fields.next()?.parse::<u128>().ok()? != ready.session
        || fields.next()?.parse::<u64>().ok()? != ready.tick
    {
        return None;
    }
    let hour = fields.next()?.parse::<u16>().ok()?;
    let minute = fields.next()?.parse::<u16>().ok()?;
    if hour >= 24 || minute >= 60 {
        return None;
    }
    let position = (coordinate(fields.next()?)?, coordinate(fields.next()?)?);
    let waypoint = match fields.next()? {
        "none" => None,
        x => Some((coordinate(x)?, coordinate(fields.next()?)?)),
    };
    fields.next().is_none().then_some(OperationObservation {
        minute: hour * 60 + minute,
        position,
        waypoint,
    })
}

fn parse_ready(text: &str) -> Option<Ready> {
    let mut f = text.split_ascii_whitespace();
    if f.next()? != "US1" {
        return None;
    }
    let session = f.next()?.parse().ok()?;
    let tick = f.next()?.parse().ok()?;
    let state = match f.next()? {
        "ready" => Status::Ready,
        "busy" => Status::Busy,
        "no_player" => Status::NoPlayer,
        "invalid_store" => Status::InvalidStore,
        _ => return None,
    };
    let roster_count = f.next()?.parse().ok()?;
    let live_count = f.next()?.parse().ok()?;
    (session != 0
        && roster_count <= MAX_MEMBERS
        && live_count <= roster_count
        && f.next().is_none())
    .then_some(Ready {
        session,
        tick,
        state,
        roster_count,
        live_count,
    })
}

fn parse_receipt(text: &str, session: u128, id: u64) -> Option<Receipt> {
    let mut f = text.split_ascii_whitespace();
    if f.next()? != "US1"
        || f.next()?.parse::<u128>().ok()? != session
        || f.next()?.parse::<u64>().ok()? != id
    {
        return None;
    }
    let code = ResultCode::parse(f.next()?)?;
    let member = f.next()?.parse().ok()?;
    f.next().is_none().then_some(Receipt { member, code, id })
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_NAME_BYTES
        && name.trim() == name
        && !name.chars().any(char::is_control)
}

fn encode_name(name: &str) -> String {
    use std::fmt::Write as _;
    let mut result = String::with_capacity(name.len() * 2);
    for byte in name.bytes() {
        let _ = write!(result, "{byte:02x}");
    }
    result
}

fn decode_name(text: &str) -> Option<String> {
    if text.len() > 2 * MAX_NAME_BYTES
        || text.len() % 2 != 0
        || !text.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return None;
    }
    let bytes = (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect::<Option<Vec<_>>>()?;
    let name = String::from_utf8(bytes).ok()?;
    valid_name(&name).then_some(name)
}

fn host_field<'a>(field: &'a str, key: &str) -> Option<&'a str> {
    let (found, value) = field.split_once('=')?;
    (found == key).then_some(value)
}

fn parse_roster(text: &str) -> Option<Vec<Member>> {
    let mut lines = text.lines();
    if lines.next()? != "PA1" {
        return None;
    }
    let mut members = Vec::new();
    for line in lines {
        if members.len() >= MAX_MEMBERS {
            return None;
        }
        let mut f = line.split('\t');
        let id: u64 = host_field(f.next()?, "preset")?.parse().ok()?;
        let name = decode_name(host_field(f.next()?, "name")?)?;
        let model = host_field(f.next()?, "model")?;
        if model.len() != 16 || !model.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let model = u64::from_str_radix(model, 16).ok()?;
        let mut hashes = Vec::new();
        for item in host_field(f.next()?, "items")?.split(',') {
            let (hash, variant) = item.split_once(':')?;
            if hashes.len() >= MAX_ITEMS
                || hash.len() != 8
                || variant.len() != 8
                || !hash
                    .bytes()
                    .chain(variant.bytes())
                    .all(|b| b.is_ascii_hexdigit())
            {
                return None;
            }
            let hash = u32::from_str_radix(hash, 16).ok()?;
            if hash == 0 || hashes.contains(&hash) {
                return None;
            }
            hashes.push(hash);
        }
        if id == 0
            || model == 0
            || hashes.is_empty()
            || f.next().is_some()
            || members
                .iter()
                .any(|m: &Member| m.id == id || m.name == name)
        {
            return None;
        }
        members.push(Member {
            id,
            name,
            model,
            phase: MemberPhase::Unconfirmed,
        });
    }
    Some(members)
}

fn parse_live(text: &str, ready: Ready) -> Option<Vec<(u64, MemberPhase)>> {
    let mut lines = text.lines();
    let mut header = lines.next()?.split_ascii_whitespace();
    if header.next()? != "US1"
        || header.next()?.parse::<u128>().ok()? != ready.session
        || header.next()?.parse::<u64>().ok()? != ready.tick
        || header.next().is_some()
    {
        return None;
    }
    let mut members = Vec::new();
    for line in lines {
        if members.len() >= MAX_MEMBERS {
            return None;
        }
        let mut f = line.split_ascii_whitespace();
        let id: u64 = f.next()?.parse().ok()?;
        let phase = MemberPhase::parse(f.next()?)?;
        if id == 0 || f.next().is_some() || members.iter().any(|&(old, _)| old == id) {
            return None;
        }
        members.push((id, phase));
    }
    (members.len() >= ready.live_count && members.len() <= ready.roster_count).then_some(members)
}

struct Pending {
    id: u64,
    action: Action,
    started: Instant,
    /// 提交前已经过同会话心跳验证的名册，仅准星招募需要此快照。
    aim_roster_before: Option<Vec<Member>>,
}

fn same_roster_member(a: &Member, b: &Member) -> bool {
    a.id == b.id && a.name == b.name && a.model == b.model
}

fn aim_receipt_valid(
    before: &[Member],
    after: &[Member],
    receipt: Receipt,
    name: Option<&str>,
) -> bool {
    if receipt.member == 0
        || before.iter().any(|prior| !after.iter().any(|actual| same_roster_member(prior, actual)))
    {
        return false;
    }
    let Some(member) = after.iter().find(|member| member.id == receipt.member) else {
        return false;
    };
    match receipt.code {
        ResultCode::Ok => {
            // 新招募必须是新稳定 ID，且其余持久名册未被回执悄悄替换。
            let expected = before.iter().map(|member| member.id).max().unwrap_or(0).checked_add(1);
            after.len() == before.len() + 1
                && expected == Some(member.id)
                && name.is_none_or(|name| member.name == name)
        }
        ResultCode::AlreadyRecruited => {
            // 已招募回执指向提交前的已有成员，输入的新名称不改写该成员。
            after.len() == before.len()
                && before.iter().any(|prior| same_roster_member(prior, member))
        }
        _ => false,
    }
}

struct Channel {
    root: PathBuf,
    session: u128,
    started: Instant,
    last_id: u64,
    last_tick: Option<u64>,
    pending: Option<Pending>,
    result: Option<Receipt>,
    aim_task: Option<AimRecruitTask>,
    aim_report: Option<AimRecruitReport>,
    status: Status,
    last_ready: Option<Ready>,
    members: Vec<Member>,
    fingerprint: Option<(SystemTime, u64)>,
    valid_roster: bool,
    live_valid: bool,
    live_members: Vec<(u64, MemberPhase)>,
    transport: Option<TransportSnapshot>,
    transport_ride: Option<TransportRide>,
    operation: Option<OperationObservation>,
}

impl Channel {
    fn open(root: PathBuf, session: u128, now: Instant) -> io::Result<Self> {
        if !root.is_dir() || session == 0 {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "squad directory unavailable",
            ));
        }
        write_record(&root, "session.txt", &format!("US1 {session}"))?;
        Ok(Self {
            root,
            session,
            started: now,
            last_id: 0,
            last_tick: None,
            pending: None,
            result: None,
            aim_task: None,
            aim_report: None,
            status: Status::Checking,
            last_ready: None,
            members: Vec::new(),
            fingerprint: None,
            valid_roster: false,
            live_valid: false,
            live_members: Vec::new(),
            transport: None,
            transport_ride: None,
            operation: None,
        })
    }

    fn ready(&self) -> Option<Ready> {
        let path = self.root.join("ready.txt");
        if fs::metadata(&path).ok()?.modified().ok()?.elapsed().ok()? > READY_MAX_AGE {
            return None;
        }
        parse_ready(&read_record(&path, RECORD_LIMIT).ok()?).filter(|r| r.session == self.session)
    }

    fn refresh_roster(&mut self, ready: Option<Ready>) -> bool {
        let path = self.root.join("members.tsv");
        let fingerprint = match fs::metadata(&path) {
            Ok(meta) => meta.modified().ok().map(|time| (time, meta.len())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                if ready.is_some_and(|r| r.roster_count > 0) || !self.members.is_empty() {
                    self.valid_roster = false;
                    return false;
                }
                self.members.clear();
                self.fingerprint = None;
                self.valid_roster = true;
                return true;
            }
            Err(_) => {
                self.valid_roster = false;
                return false;
            }
        };
        if self.valid_roster && fingerprint.is_some() && self.fingerprint == fingerprint {
            return true;
        }
        match read_record(&path, ROSTER_LIMIT)
            .ok()
            .and_then(|text| parse_roster(&text))
        {
            Some(members) => {
                self.members = members;
                self.fingerprint = fingerprint;
                self.valid_roster = true;
                true
            }
            None => {
                self.valid_roster = false;
                false
            }
        }
    }

    fn refresh_live(&mut self, ready: Option<Ready>) {
        self.live_valid = false;
        self.live_members.clear();
        for member in &mut self.members {
            member.phase = MemberPhase::Unconfirmed;
        }
        let Some(ready) =
            ready.filter(|r| r.roster_count == self.members.len() && self.valid_roster)
        else {
            return;
        };
        let Some(live) = read_record(&self.root.join("live.tsv"), LIVE_LIMIT)
            .ok()
            .and_then(|text| parse_live(&text, ready))
        else {
            return;
        };
        if live
            .iter()
            .any(|&(id, _)| !self.members.iter().any(|m| m.id == id))
        {
            return;
        }
        for member in &mut self.members {
            member.phase = live
                .iter()
                .find(|&&(id, _)| id == member.id)
                .map_or(MemberPhase::Stored, |&(_, phase)| phase);
        }
        self.live_valid = true;
        self.live_members = live;
    }

    fn refresh(&mut self, now: Instant) -> Status {
        let ready = self.ready();
        self.last_ready = ready;
        self.refresh_roster(ready);
        self.refresh_live(ready);
        let transport = ready.and_then(|ready| {
            read_record(&self.root.join("transport.tsv"), RECORD_LIMIT)
                .ok()
                .and_then(|text| parse_transport(&text, ready))
        });
        self.transport = transport.map(|(state, _)| state);
        self.transport_ride = transport.and_then(|(_, ride)| ride);
        self.operation = ready.and_then(|ready| {
            read_record(&self.root.join("operation.tsv"), RECORD_LIMIT)
                .ok()
                .and_then(|text| parse_operation(&text, ready))
        });
        if let Some(pending) = &self.pending {
            let received = read_record(&self.root.join("result.txt"), RECORD_LIMIT)
                .ok()
                .and_then(|text| parse_receipt(&text, self.session, pending.id));
            let response = match received {
                Some(receipt) if receipt.code.terminal() => Some(receipt),
                _ if now.saturating_duration_since(pending.started) >= pending.action.timeout() => {
                    Some(Receipt {
                        member: pending.action.member(),
                        id: pending.id,
                        code: ResultCode::Unconfirmed,
                    })
                }
                _ => None,
            };
            if let Some(mut receipt) = response {
                if matches!(receipt.code, ResultCode::Ok | ResultCode::Ordered | ResultCode::AlreadyRecruited) {
                    let action = pending.action.clone();
                    let aim_roster_before = pending.aim_roster_before.clone();
                    if (matches!(action, Action::Recruit { .. }) && receipt.code == ResultCode::Ok)
                        || (matches!(action, Action::RecruitAim { .. })
                            && matches!(receipt.code, ResultCode::Ok | ResultCode::AlreadyRecruited))
                    {
                        // 服务先持久写入再回执；跨文件读取恰好遇到写入时重新核对。
                        self.fingerprint = None;
                        self.refresh_roster(ready);
                        self.refresh_live(ready);
                    }
                    let valid = match &action {
                        Action::Recruit { name, .. } => {
                            receipt.code == ResultCode::Ok
                                && receipt.member != 0
                                && self.valid_roster
                                && self
                                    .members
                                    .iter()
                                    .any(|m| m.id == receipt.member && m.name == *name)
                        }
                        Action::RecruitAim { name } => self.valid_roster
                            && aim_roster_before.as_deref().is_some_and(|before| {
                                aim_receipt_valid(before, &self.members, receipt, name.as_deref())
                            }),
                        Action::Follow(id) | Action::Standby(id) => {
                            receipt.code == ResultCode::Ordered && receipt.member == *id
                        }
                        Action::Summon(id) | Action::Dismiss(id) => {
                            receipt.code == ResultCode::Ok && receipt.member == *id
                        }
                        Action::Board(id) => {
                            receipt.code == ResultCode::Ok && receipt.member == *id
                        }
                        Action::DispatchTransport
                        | Action::SetDestination
                        | Action::BoardTransport
                        | Action::RideTransport
                        | Action::Takeover => receipt.code == ResultCode::Ok && receipt.member == 0,
                    };
                    if !valid {
                        receipt.code = ResultCode::Unconfirmed;
                        if matches!(action, Action::RecruitAim { .. }) {
                            receipt.member = 0;
                        }
                    }
                }
                self.result = Some(receipt);
                self.pending = None;
                self.complete_aim_request(receipt, now);
            } else if let Some(receipt) = received {
                self.result = Some(receipt);
            }
        }
        self.status = if self.pending.is_some() {
            Status::Busy
        } else if !self.valid_roster {
            Status::InvalidStore
        } else if let Some(ready) = ready {
            if ready.state == Status::InvalidStore {
                Status::InvalidStore
            } else if self.last_tick.is_some_and(|tick| ready.tick <= tick) {
                Status::Busy
            } else if ready.state == Status::Ready && !self.live_valid {
                Status::Checking
            } else {
                ready.state
            }
        } else if now.saturating_duration_since(self.started) < START_WAIT {
            Status::Checking
        } else {
            Status::Unavailable
        };
        self.advance_aim_summon(now);
        self.status
    }

    fn submit_aim(&mut self, auto_summon: bool, now: Instant) -> bool {
        if !self.submit(Action::RecruitAim { name: None }, now) {
            return false;
        }
        self.aim_task = Some(AimRecruitTask::Recruit { request: self.last_id, auto_summon });
        self.aim_report = Some(AimRecruitReport {
            request: self.last_id,
            member: 0,
            phase: AimRecruitPhase::Recruiting,
        });
        true
    }

    fn complete_aim_request(&mut self, receipt: Receipt, now: Instant) {
        let Some(mut report) = self.aim_report else { return };
        match self.aim_task.take() {
            Some(AimRecruitTask::Recruit { request, auto_summon }) if request == receipt.id => {
                report.phase = match receipt.code {
                    ResultCode::Ok => {
                        report.member = receipt.member;
                        if auto_summon {
                            // 此时已有经回执核对的持久成员。自动召集还须等待同会话的新心跳。
                            let Some(member) = self.members.iter().find(|member| member.id == receipt.member).cloned() else {
                                report.phase = AimRecruitPhase::SummonFailed(ResultCode::Unconfirmed);
                                self.aim_report = Some(report);
                                return;
                            };
                            self.aim_task = Some(AimRecruitTask::Wait {
                                member,
                                deadline: now + AIM_SUMMON_READY_TIMEOUT,
                            });
                            AimRecruitPhase::WaitingToSummon
                        } else {
                            AimRecruitPhase::Recruited
                        }
                    }
                    ResultCode::AlreadyRecruited => {
                        report.member = receipt.member;
                        AimRecruitPhase::AlreadyRecruited
                    }
                    code => AimRecruitPhase::RecruitFailed(code),
                };
            }
            Some(AimRecruitTask::Summon { request }) if request == receipt.id => {
                report.phase = if receipt.code == ResultCode::Ok {
                    AimRecruitPhase::Summoned
                } else {
                    AimRecruitPhase::SummonFailed(receipt.code)
                };
            }
            task => self.aim_task = task,
        }
        self.aim_report = Some(report);
    }

    fn advance_aim_summon(&mut self, now: Instant) {
        let Some(AimRecruitTask::Wait { member, deadline }) = &self.aim_task else { return };
        let mut report = self.aim_report.expect("自动召集有对应的招募记录");
        if now >= *deadline {
            report.phase = AimRecruitPhase::SummonFailed(ResultCode::Unavailable);
        } else if self.status != Status::Ready {
            return;
        } else if !self.members.iter().any(|current| same_roster_member(current, member)) {
            report.phase = AimRecruitPhase::SummonFailed(ResultCode::Unconfirmed);
        } else if self.live_members.len() >= MAX_SUMMONED_MEMBERS {
            report.phase = AimRecruitPhase::Full;
        } else {
            let action = Action::Summon(member.id);
            match self.try_submit(action, now, self.status) {
                Ok(()) => {
                    self.aim_task = Some(AimRecruitTask::Summon { request: self.last_id });
                    report.phase = AimRecruitPhase::Summoning;
                    self.aim_report = Some(report);
                    return;
                }
                Err(code) => report.phase = AimRecruitPhase::SummonFailed(code),
            }
        }
        self.aim_task = None;
        self.aim_report = Some(report);
    }

    fn valid_action(&self, action: &Action) -> bool {
        match action {
            Action::Recruit { name, .. } => {
                self.members.len() < MAX_MEMBERS && !self.members.iter().any(|m| m.name == *name)
            }
            // 即使已满额或同名，也要允许后端核对是否为此前招募的同一真实 NPC。
            Action::RecruitAim { .. } => true,
            Action::Summon(id) => {
                self.live_members.len() < MAX_SUMMONED_MEMBERS
                    && self
                        .members
                        .iter()
                        .any(|m| m.id == *id && m.phase == MemberPhase::Stored)
            }
            Action::Follow(id) | Action::Standby(id) => self
                .members
                .iter()
                .any(|m| m.id == *id && m.phase.ready_for_order()),
            Action::Board(id) => self
                .members
                .iter()
                .any(|m| m.id == *id && m.phase.ready_for_board()),
            Action::Dismiss(id) => self.live_members.iter().any(|&(member, phase)| {
                member == *id
                    && (phase.ready_for_order()
                        || matches!(
                            phase,
                            MemberPhase::Unconfirmed | MemberPhase::DismissPending
                        ))
            }),
            Action::DispatchTransport => self.transport.is_some_and(|transport| {
                matches!(
                    transport.phase,
                    TransportPhase::None | TransportPhase::Manual | TransportPhase::Unconfirmed
                )
            }),
            Action::SetDestination => self.transport.is_some(),
            Action::BoardTransport => self
                .transport
                .is_some_and(|transport| transport.phase == TransportPhase::Arrived),
            Action::RideTransport => self.transport.is_some_and(|transport| {
                transport.destination
                    && matches!(
                        transport.phase,
                        TransportPhase::Boarded | TransportPhase::Reached
                    )
            }),
            Action::Takeover => self.transport.is_some_and(|transport| {
                matches!(
                    transport.phase,
                    TransportPhase::Boarded | TransportPhase::Riding | TransportPhase::Reached
                )
            }),
        }
    }

    fn submit(&mut self, action: Action, now: Instant) -> bool {
        let status = self.refresh(now);
        let member = action.member();
        let result = self.try_submit(action, now, status);
        if let Err(code) = result {
            self.result = Some(Receipt {
                id: 0,
                code,
                member,
            });
        }
        result.is_ok()
    }

    fn try_submit(
        &mut self,
        action: Action,
        now: Instant,
        status: Status,
    ) -> Result<(), ResultCode> {
        if status != Status::Ready {
            return Err(match status {
                Status::Busy => ResultCode::Busy,
                Status::NoPlayer => ResultCode::NoPlayer,
                Status::InvalidStore => ResultCode::InvalidStore,
                _ => ResultCode::Unavailable,
            });
        }
        if !self.live_valid || !self.valid_action(&action) {
            return Err(ResultCode::Invalid);
        }
        let encoded = action.encode().ok_or(ResultCode::Invalid)?;
        let ready = self
            .last_ready
            .filter(|r| r.state == Status::Ready && self.last_tick.is_none_or(|last| r.tick > last))
            .ok_or(ResultCode::Unavailable)?;
        let id = self.last_id.checked_add(1).ok_or(ResultCode::Unavailable)?;
        let expires = ready.tick.saturating_add(REQUEST_LIFETIME_MS);
        let aim_roster_before = matches!(action, Action::RecruitAim { .. }).then(|| self.members.clone());
        write_record(
            &self.root,
            "request.txt",
            &format!("US1 {} {id} {expires} {encoded}", self.session),
        )
        .map_err(|_| ResultCode::IoError)?;
        self.last_id = id;
        self.last_tick = Some(ready.tick);
        self.result = Some(Receipt {
            id,
            member: action.member(),
            code: ResultCode::Pending,
        });
        self.pending = Some(Pending {
            id,
            action,
            started: now,
            aim_roster_before,
        });
        self.status = Status::Busy;
        Ok(())
    }
}

struct Connection {
    root: Option<PathBuf>,
    status: Status,
    channel: Option<Channel>,
    next_poll: Option<Instant>,
    next_open: Option<Instant>,
    last_local: Option<Receipt>,
    started: Instant,
}

impl Connection {
    fn from_environment(now: Instant) -> Self {
        let enabled = !crate::menu_keys::squad_disabled()
            && std::env::var_os("MANDYMENU_UNIFIED_GAMEPLAY").is_some_and(|v| v == "1");
        let root = enabled
            .then(crate::start::darner_mods_root)
            .flatten()
            .map(|mods| mods.join("viper").join("mods").join("viper-unified-squad"));
        let status = if !enabled {
            Status::Disabled
        } else if root.is_some() {
            Status::Checking
        } else {
            Status::Unavailable
        };
        Self {
            root,
            status,
            channel: None,
            next_poll: None,
            next_open: None,
            last_local: None,
            started: now,
        }
    }

    fn poll(&mut self, now: Instant, immediate: bool) -> Status {
        if !immediate && self.next_poll.is_some_and(|next| next > now) {
            return self.status;
        }
        self.next_poll = Some(now + POLL_INTERVAL);
        if self.channel.is_none() && self.next_open.is_none_or(|next| next <= now) {
            if let Some(root) = &self.root {
                self.next_open = Some(now + Duration::from_secs(2));
                if let Ok(time) = SystemTime::now().duration_since(UNIX_EPOCH) {
                    let session = (time.as_nanos() << 32) | u128::from(std::process::id());
                    self.channel = Channel::open(root.clone(), session, now).ok();
                }
                if self.channel.is_none() {
                    self.status = if now.saturating_duration_since(self.started) < START_WAIT {
                        Status::Checking
                    } else {
                        Status::Unavailable
                    };
                }
            }
        }
        if let Some(channel) = &mut self.channel {
            self.status = channel.refresh(now);
        }
        self.status
    }
}

fn connection() -> &'static Mutex<Connection> {
    static CONNECTION: OnceLock<Mutex<Connection>> = OnceLock::new();
    CONNECTION.get_or_init(|| Mutex::new(Connection::from_environment(Instant::now())))
}

pub(super) fn poll(now: Instant) -> Status {
    if crate::menu_keys::squad_disabled() { return Status::Disabled; }
    connection()
        .lock()
        .map_or(Status::Unavailable, |mut c| c.poll(now, false))
}

pub(super) fn status() -> Status {
    if crate::menu_keys::squad_disabled() { return Status::Disabled; }
    connection()
        .lock()
        .map_or(Status::Unavailable, |c| c.status)
}

pub(super) fn members() -> Vec<Member> {
    if crate::menu_keys::squad_disabled() { return Vec::new(); }
    connection()
        .lock()
        .ok()
        .and_then(|c| c.channel.as_ref().map(|channel| channel.members.clone()))
        .unwrap_or_default()
}

/// 行动只消费同一心跳的已确认名册与接送阶段，不能把指令已提交等同于成员到位。
#[derive(Clone, Debug, PartialEq)]
pub(super) struct OperationSnapshot {
    pub session: u128,
    pub tick: u64,
    pub ready: bool,
    pub confirmed: Vec<u64>,
    pub transport: Option<TransportSnapshot>,
    pub ride: Option<TransportRide>,
    pub world: Option<OperationObservation>,
}

pub(super) fn operation_snapshot() -> Option<OperationSnapshot> {
    if crate::menu_keys::squad_disabled() { return None; }
    let connection = connection().lock().ok()?;
    let channel = connection.channel.as_ref()?;
    let ready = channel.last_ready?;
    if !channel.live_valid || !matches!(ready.state, Status::Ready | Status::Busy) {
        return None;
    }
    Some(OperationSnapshot {
        session: ready.session,
        tick: ready.tick,
        ready: channel.status == Status::Ready,
        confirmed: channel
            .live_members
            .iter()
            .filter_map(|&(id, phase)| {
                matches!(
                    phase,
                    MemberPhase::Following | MemberPhase::Standby | MemberPhase::Passenger
                )
                .then_some(id)
            })
            .collect(),
        transport: channel.transport,
        ride: channel.transport_ride,
        world: channel.operation,
    })
}

pub(super) fn active_count() -> Option<usize> {
    if crate::menu_keys::squad_disabled() { return None; }
    let c = connection().lock().ok()?;
    let channel = c.channel.as_ref()?;
    channel.live_valid.then_some(channel.live_members.len())
}

pub(super) fn transport() -> TransportSnapshot {
    if crate::menu_keys::squad_disabled() { return TransportSnapshot::default(); }
    connection()
        .lock()
        .ok()
        .and_then(|c| c.channel.as_ref().and_then(|channel| channel.transport))
        .unwrap_or_default()
}

pub(super) fn transport_available() -> bool {
    if crate::menu_keys::squad_disabled() { return false; }
    connection().lock().ok().is_some_and(|c| {
        c.channel
            .as_ref()
            .is_some_and(|channel| channel.transport.is_some())
    })
}

pub(super) fn request(action: Action, now: Instant) -> bool {
    request_action(action, now, None)
}

pub(super) fn request_aim_recruit(auto_summon: bool, now: Instant) -> bool {
    request_action(Action::RecruitAim { name: None }, now, Some(auto_summon))
}

pub(super) fn aim_recruit_report() -> Option<AimRecruitReport> {
    if crate::menu_keys::squad_disabled() { return None; }
    let c = connection().lock().ok()?;
    c.channel.as_ref()?.aim_report
}

fn request_action(action: Action, now: Instant, auto_summon: Option<bool>) -> bool {
    if crate::menu_keys::squad_disabled() { return false; }
    let Ok(mut c) = connection().lock() else {
        return false;
    };
    c.poll(now, true);
    if let Some(channel) = &mut c.channel {
        let sent = if let Some(auto_summon) = auto_summon {
            channel.submit_aim(auto_summon, now)
        } else {
            channel.submit(action, now)
        };
        c.status = channel.status;
        c.last_local = None;
        sent
    } else {
        c.last_local = Some(Receipt {
            id: 0,
            member: action.member(),
            code: ResultCode::Unavailable,
        });
        false
    }
}

pub(super) fn last_result() -> Option<Receipt> {
    if crate::menu_keys::squad_disabled() { return None; }
    let c = connection().lock().ok()?;
    c.channel
        .as_ref()
        .and_then(|channel| channel.result)
        .or(c.last_local)
}

fn read_record(path: &Path, limit: usize) -> io::Result<String> {
    let file = File::open(path)?;
    let mut text = String::new();
    file.take((limit + 1) as u64).read_to_string(&mut text)?;
    if text.len() > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "record too large",
        ));
    }
    Ok(text)
}

fn write_record(root: &Path, name: &str, text: &str) -> io::Result<()> {
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let temp = root.join(format!(
        "unified-squad-{}-{}.tmp",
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
    use super::*;

    #[test]
    fn disabled_squad_does_not_open_or_activate_the_client() {
        crate::menu_keys::with_test_squad_disabled(true, || {
            let now = Instant::now();
            let mut isolated = Connection::from_environment(now);
            assert!(isolated.root.is_none());
            assert_eq!(isolated.poll(now, true), Status::Disabled);
            assert!(isolated.channel.is_none());
            assert_eq!(poll(now), Status::Disabled);
            assert_eq!(status(), Status::Disabled);
            assert!(members().is_empty());
            assert!(operation_snapshot().is_none());
            assert!(active_count().is_none());
            assert_eq!(transport(), TransportSnapshot::default());
            assert!(!transport_available());
            assert!(!request(Action::DispatchTransport, now));
            assert!(!request_aim_recruit(true, now));
            assert!(aim_recruit_report().is_none());
            assert!(last_result().is_none());
        });
    }

    const ROSTER: &str =
        "PA1\npreset=7\tname=e68890e59198\tmodel=000000000000000a\titems=0000000b:00000001";

    fn channel() -> Channel {
        static ID: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "unified-squad-test-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Channel::open(path, 51, Instant::now()).unwrap()
    }

    fn report(channel: &Channel, tick: u64, roster: usize, count: usize, rows: &str) {
        write_record(&channel.root, "live.tsv", &format!("US1 51 {tick}{rows}")).unwrap();
        write_record(
            &channel.root,
            "ready.txt",
            &format!("US1 51 {tick} ready {roster} {count}"),
        )
        .unwrap();
    }

    #[test]
    fn operation_observation_requires_the_same_heartbeat_and_finite_coordinates() {
        let mut channel = channel();
        let now = Instant::now();
        report(&channel, 10, 0, 0, "");
        write_record(
            &channel.root,
            "operation.tsv",
            "US1 51 10 23 59 10.5 -8.5 20 -30",
        )
        .unwrap();
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(
            channel.operation,
            Some(OperationObservation {
                minute: 1439,
                position: (10.5, -8.5),
                waypoint: Some((20.0, -30.0))
            })
        );
        report(&channel, 11, 0, 0, "");
        assert_eq!(channel.refresh(now), Status::Ready);
        assert!(channel.operation.is_none());
        for invalid in [
            "US1 51 11 24 0 10 0 none",
            "US1 51 11 0 0 NaN 0 none",
            "US1 51 11 0 0 0 0 5 inf",
            "US1 50 11 0 0 0 0 none",
        ] {
            write_record(&channel.root, "operation.tsv", invalid).unwrap();
            assert_eq!(channel.refresh(now), Status::Ready);
            assert!(channel.operation.is_none());
        }
        write_record(&channel.root, "operation.tsv", "US1 51 11 0 0 10 0 none").unwrap();
        channel.refresh(now);
        assert_eq!(channel.operation.unwrap().waypoint, None);
        fs::remove_dir_all(channel.root).unwrap();
    }

    #[test]
    fn transport_ride_extension_preserves_legacy_stage_and_checks_identity() {
        let mut channel = channel();
        let now = Instant::now();
        report(&channel, 10, 0, 0, "");
        write_record(&channel.root, "transport.tsv", "US1 51 10 riding 1").unwrap();
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.transport.unwrap().phase, TransportPhase::Riding);
        assert!(channel.transport_ride.is_none());
        write_record(
            &channel.root,
            "transport.tsv",
            "US1 51 10 riding 1 ride 8 9 120.5 -20",
        )
        .unwrap();
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(
            channel.transport_ride,
            Some(TransportRide {
                id: 8,
                started: 9,
                target: (120.5, -20.0)
            })
        );
        for invalid in [
            "US1 51 9 riding 1 ride 8 9 120 -20",
            "US1 51 10 riding 1 ride 0 9 120 -20",
            "US1 51 10 riding 1 ride 8 11 120 -20",
            "US1 51 10 riding 1 ride 8 9 NaN -20",
            "US1 51 10 reached 0 ride 8 9 120 -20",
            "US1 51 10 arrived 1 ride 8 9 120 -20",
            "US1 51 10 reached 1 ride 8 9 120 -20 extra",
        ] {
            write_record(&channel.root, "transport.tsv", invalid).unwrap();
            channel.refresh(now);
            assert!(channel.transport.is_none());
            assert!(channel.transport_ride.is_none());
        }
        fs::remove_dir_all(channel.root).unwrap();
    }

    #[test]
    fn roster_stable_ids_and_actual_live_phase_require_same_heartbeat() {
        let mut channel = channel();
        write_record(&channel.root, "members.tsv", ROSTER).unwrap();
        report(&channel, 10, 1, 0, "");
        assert_eq!(channel.refresh(Instant::now()), Status::Ready);
        assert_eq!(
            channel.members[0],
            Member {
                id: 7,
                name: "成员".into(),
                model: 10,
                phase: MemberPhase::Stored
            }
        );
        report(&channel, 11, 1, 1, "\n7 following");
        assert_eq!(channel.refresh(Instant::now()), Status::Ready);
        assert_eq!(channel.members[0].phase, MemberPhase::Following);
        write_record(&channel.root, "live.tsv", "US1 51 12\n7 standby").unwrap();
        assert_eq!(channel.refresh(Instant::now()), Status::Checking);
        assert_eq!(channel.members[0].phase, MemberPhase::Unconfirmed);
        assert!(!channel.submit(Action::Follow(7), Instant::now()));
        fs::remove_dir_all(channel.root).unwrap();
    }

    #[test]
    fn recruit_requires_persisted_named_member_and_rejects_duplicate_name() {
        let mut channel = channel();
        report(&channel, 10, 0, 0, "");
        let now = Instant::now();
        assert!(channel.submit(
            Action::Recruit {
                preset: 9,
                name: "成员".into()
            },
            now
        ));
        assert_eq!(
            read_record(&channel.root.join("request.txt"), RECORD_LIMIT).unwrap(),
            "US1 51 1 2010 recruit 9 e68890e59198"
        );
        write_record(&channel.root, "result.txt", "US1 51 1 consumed 0").unwrap();
        assert_eq!(channel.refresh(now), Status::Busy);
        assert_eq!(channel.result.unwrap().code, ResultCode::Consumed);
        write_record(&channel.root, "members.tsv", ROSTER).unwrap();
        report(&channel, 11, 1, 0, "");
        write_record(&channel.root, "result.txt", "US1 51 1 ok 7").unwrap();
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(
            channel.result.unwrap(),
            Receipt {
                id: 1,
                member: 7,
                code: ResultCode::Ok
            }
        );
        assert!(!channel.submit(
            Action::Recruit {
                preset: 9,
                name: "成员".into()
            },
            now
        ));
        assert_eq!(channel.result.unwrap().code, ResultCode::Invalid);
        fs::remove_dir_all(channel.root).unwrap();
    }

    #[test]
    fn aim_recruit_encodes_optional_name_and_waits_for_ready_before_summoning() {
        let mut channel = channel();
        let now = Instant::now();
        report(&channel, 10, 0, 0, "");
        assert!(channel.submit(Action::RecruitAim { name: None }, now));
        assert_eq!(
            read_record(&channel.root.join("request.txt"), RECORD_LIMIT).unwrap(),
            "US1 51 1 2010 recruit_aim"
        );
        write_record(&channel.root, "result.txt", "US1 51 1 consumed 0").unwrap();
        assert_eq!(channel.refresh(now), Status::Busy);
        let roster = "PA1\npreset=1\tname=4e504320303031\tmodel=000000000000000a\titems=0000000b:00000001";
        write_record(&channel.root, "members.tsv", roster).unwrap();
        write_record(&channel.root, "result.txt", "US1 51 1 ok 1").unwrap();
        // 名册与最终回执先写入，下一次心跳之前不可提交召唤。
        assert_eq!(channel.refresh(now), Status::Busy);
        assert_eq!(channel.result.unwrap(), Receipt { id: 1, member: 1, code: ResultCode::Ok });
        assert_eq!(channel.last_id, 1);
        report(&channel, 11, 1, 0, "");
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.members[0].name, "NPC 001");
        assert!(channel.submit(Action::Summon(1), now));
        assert_eq!(read_record(&channel.root.join("request.txt"), RECORD_LIMIT).unwrap(), "US1 51 2 2011 summon 1");
        fs::remove_dir_all(channel.root).unwrap();
    }

    #[test]
    fn automatic_aim_summon_requires_terminal_receipt_and_fresh_session_readiness() {
        let mut channel = channel();
        let now = Instant::now();
        report(&channel, 10, 0, 0, "");
        assert!(channel.submit_aim(true, now));
        assert_eq!(channel.aim_report.unwrap().phase, AimRecruitPhase::Recruiting);
        assert!(!channel.submit_aim(true, now));

        write_record(&channel.root, "result.txt", "US1 51 1 consumed 0").unwrap();
        assert_eq!(channel.refresh(now), Status::Busy);
        assert_eq!(channel.aim_report.unwrap().phase, AimRecruitPhase::Recruiting);
        write_record(&channel.root, "members.tsv", &ROSTER.replace("preset=7", "preset=1")).unwrap();
        write_record(&channel.root, "result.txt", "US1 51 2 ok 1").unwrap();
        channel.refresh(now);
        assert_eq!(channel.last_id, 1);
        assert_eq!(channel.aim_report.unwrap().phase, AimRecruitPhase::Recruiting);

        write_record(&channel.root, "result.txt", "US1 51 1 ok 1").unwrap();
        channel.refresh(now);
        assert_eq!(channel.aim_report.unwrap().phase, AimRecruitPhase::WaitingToSummon);
        assert_eq!(channel.last_id, 1);
        write_record(&channel.root, "ready.txt", "US1 50 11 ready 1 0").unwrap();
        channel.refresh(now);
        assert_eq!(channel.last_id, 1);
        assert_eq!(channel.aim_report.unwrap().phase, AimRecruitPhase::WaitingToSummon);

        report(&channel, 11, 1, 0, "");
        write_record(&channel.root, "live.tsv", "US1 51 10").unwrap();
        channel.refresh(now);
        assert_eq!(channel.last_id, 1);
        assert_eq!(channel.aim_report.unwrap().phase, AimRecruitPhase::WaitingToSummon);

        report(&channel, 12, 1, 0, "");
        assert_eq!(channel.refresh(now), Status::Busy);
        assert_eq!(read_record(&channel.root.join("request.txt"), RECORD_LIMIT).unwrap(), "US1 51 2 2012 summon 1");
        assert_eq!(channel.aim_report.unwrap(), AimRecruitReport {
            request: 1,
            member: 1,
            phase: AimRecruitPhase::Summoning,
        });
        assert!(!channel.submit_aim(true, now));
        report(&channel, 13, 1, 1, "\n1 following");
        write_record(&channel.root, "result.txt", "US1 51 2 ok 1").unwrap();
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.aim_report.unwrap().phase, AimRecruitPhase::Summoned);
        assert_eq!(channel.last_id, 2);
        report(&channel, 14, 1, 1, "\n1 following");
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.last_id, 2);
        fs::remove_dir_all(channel.root).unwrap();
    }

    #[test]
    fn automatic_aim_summon_skips_default_duplicate_failed_and_full_recruitment() {
        let new_roster = ROSTER.replace("preset=7", "preset=1");
        let mut channel = channel();
        let now = Instant::now();
        report(&channel, 10, 0, 0, "");
        assert!(channel.submit_aim(false, now));
        write_record(&channel.root, "members.tsv", &new_roster).unwrap();
        write_record(&channel.root, "result.txt", "US1 51 1 ok 1").unwrap();
        report(&channel, 11, 1, 0, "");
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.aim_report.unwrap().phase, AimRecruitPhase::Recruited);
        assert_eq!(channel.last_id, 1);

        assert!(channel.submit_aim(true, now));
        write_record(&channel.root, "result.txt", "US1 51 2 already_recruited 1").unwrap();
        report(&channel, 12, 1, 0, "");
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.aim_report.unwrap().phase, AimRecruitPhase::AlreadyRecruited);
        assert_eq!(channel.last_id, 2);

        assert!(channel.submit_aim(true, now));
        write_record(&channel.root, "result.txt", "US1 51 3 not_found 0").unwrap();
        report(&channel, 13, 1, 0, "");
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.aim_report.unwrap().phase, AimRecruitPhase::RecruitFailed(ResultCode::NotFound));
        assert_eq!(channel.last_id, 3);
        fs::remove_dir_all(channel.root).unwrap();

        let mut channel = self::channel();
        let roster = format!("{new_roster}\npreset=2\tname=42\tmodel=000000000000000a\titems=0000000b:00000001\npreset=3\tname=43\tmodel=000000000000000a\titems=0000000b:00000001");
        write_record(&channel.root, "members.tsv", &roster).unwrap();
        report(&channel, 10, 3, 3, "\n1 following\n2 standby\n3 passenger");
        assert!(channel.submit_aim(true, now));
        write_record(&channel.root, "members.tsv", &format!("{roster}\npreset=4\tname=44\tmodel=000000000000000a\titems=0000000b:00000001")).unwrap();
        write_record(&channel.root, "result.txt", "US1 51 1 ok 4").unwrap();
        report(&channel, 11, 4, 3, "\n1 following\n2 standby\n3 passenger");
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.aim_report.unwrap().phase, AimRecruitPhase::Full);
        assert_eq!(channel.last_id, 1);
        report(&channel, 12, 4, 2, "\n1 following\n2 standby");
        channel.refresh(now);
        assert_eq!(channel.last_id, 1);
        fs::remove_dir_all(channel.root).unwrap();
    }

    #[test]
    fn automatic_aim_summon_does_not_retry_after_readiness_timeout_or_failed_summon() {
        for timeout in [true, false] {
            let mut channel = channel();
            let now = Instant::now();
            report(&channel, 10, 0, 0, "");
            assert!(channel.submit_aim(true, now));
            write_record(&channel.root, "members.tsv", &ROSTER.replace("preset=7", "preset=1")).unwrap();
            write_record(&channel.root, "result.txt", "US1 51 1 ok 1").unwrap();
            channel.refresh(now);
            assert_eq!(channel.aim_report.unwrap().phase, AimRecruitPhase::WaitingToSummon);
            if timeout {
                channel.refresh(now + AIM_SUMMON_READY_TIMEOUT);
                assert_eq!(channel.aim_report.unwrap().phase, AimRecruitPhase::SummonFailed(ResultCode::Unavailable));
                report(&channel, 11, 1, 0, "");
                channel.refresh(now + AIM_SUMMON_READY_TIMEOUT);
                assert_eq!(channel.last_id, 1);
            } else {
                report(&channel, 11, 1, 0, "");
                channel.refresh(now);
                assert_eq!(channel.last_id, 2);
                write_record(&channel.root, "result.txt", "US1 51 2 model_unconfirmed 1").unwrap();
                report(&channel, 12, 1, 0, "");
                channel.refresh(now);
                assert_eq!(channel.aim_report.unwrap().phase, AimRecruitPhase::SummonFailed(ResultCode::ModelUnconfirmed));
                report(&channel, 13, 1, 0, "");
                channel.refresh(now);
                assert_eq!(channel.last_id, 2);
            }
            fs::remove_dir_all(channel.root).unwrap();
        }
    }

    #[test]
    fn aim_recruit_duplicate_returns_the_existing_member_even_if_name_matches() {
        let mut channel = channel();
        let now = Instant::now();
        write_record(&channel.root, "members.tsv", ROSTER).unwrap();
        report(&channel, 10, 1, 0, "");
        assert!(channel.submit(Action::RecruitAim { name: Some("成员".into()) }, now));
        assert_eq!(read_record(&channel.root.join("request.txt"), RECORD_LIMIT).unwrap(), "US1 51 1 2010 recruit_aim e68890e59198");
        write_record(&channel.root, "result.txt", "US1 51 1 already_recruited 7").unwrap();
        report(&channel, 11, 1, 0, "");
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.result.unwrap(), Receipt { id: 1, member: 7, code: ResultCode::AlreadyRecruited });
        assert_eq!(channel.members.len(), 1);
        // 与已有成员同名或满额仍允许向游戏核对原 NPC，具体能否新增由后端判断。
        channel.members = (1..=MAX_MEMBERS).map(|id| Member { id: id as u64, name: format!("成员{id}"), model: 10, phase: MemberPhase::Stored }).collect();
        assert!(channel.valid_action(&Action::RecruitAim { name: Some("成员1".into()) }));
        assert!(channel.valid_action(&Action::RecruitAim { name: None }));
        fs::remove_dir_all(channel.root).unwrap();
    }

    #[test]
    fn aim_recruit_accepts_only_new_persisted_ids_and_rejects_changed_roster() {
        const ADDED: &str = "\npreset=8\tname=6e6577\tmodel=000000000000000b\titems=0000000c:00000002";
        for (roster, receipt, expected) in [
            (ROSTER.to_string(), "ok 7", ResultCode::Unconfirmed),
            (format!("{ROSTER}{ADDED}"), "ok 8", ResultCode::Ok),
            (format!("{ROSTER}{}", ADDED.replace("preset=8", "preset=9")), "ok 9", ResultCode::Unconfirmed),
            (format!("{ROSTER}{}", ADDED.replace("name=6e6577", "name=626164")), "ok 8", ResultCode::Unconfirmed),
            (format!("{}{ADDED}", ROSTER.replace("model=000000000000000a", "model=0000000000000001")), "ok 8", ResultCode::Unconfirmed),
            (format!("{ROSTER}{ADDED}"), "already_recruited 8", ResultCode::Unconfirmed),
            (ROSTER.to_string(), "already_recruited 7", ResultCode::AlreadyRecruited),
            (ROSTER.to_string(), "already_recruited 0", ResultCode::Unconfirmed),
            ("PA1".to_string(), "already_recruited 7", ResultCode::Unconfirmed),
        ] {
            let mut channel = channel();
            let now = Instant::now();
            write_record(&channel.root, "members.tsv", ROSTER).unwrap();
            report(&channel, 10, 1, 0, "");
            assert!(channel.submit(Action::RecruitAim { name: Some("new".into()) }, now));
            write_record(&channel.root, "members.tsv", &roster).unwrap();
            write_record(&channel.root, "result.txt", &format!("US1 51 1 {receipt}")).unwrap();
            report(&channel, 11, roster.lines().count() - 1, 0, "");
            channel.refresh(now);
            let result = channel.result.unwrap();
            assert_eq!(result.code, expected, "{receipt} {roster}");
            if expected == ResultCode::Unconfirmed {
                assert_eq!(result.member, 0);
            }
            fs::remove_dir_all(channel.root).unwrap();
        }
    }

    #[test]
    fn aim_recruit_cannot_accept_another_request_receipt_or_unverified_roster() {
        let mut first = channel();
        let now = Instant::now();
        write_record(&first.root, "members.tsv", ROSTER).unwrap();
        report(&first, 10, 1, 0, "");
        assert!(first.submit(Action::RecruitAim { name: None }, now));
        write_record(&first.root, "result.txt", "US1 50 1 already_recruited 7").unwrap();
        assert_eq!(first.refresh(now), Status::Busy);
        write_record(&first.root, "result.txt", "US1 51 2 already_recruited 7").unwrap();
        assert_eq!(first.refresh(now), Status::Busy);
        fs::remove_file(first.root.join("members.tsv")).unwrap();
        write_record(&first.root, "result.txt", "US1 51 1 already_recruited 7").unwrap();
        first.refresh(now);
        assert_eq!(first.result.unwrap().code, ResultCode::Unconfirmed);
        fs::remove_dir_all(first.root).unwrap();
        let mut channel = channel();
        write_record(&channel.root, "members.tsv", ROSTER).unwrap();
        report(&channel, 10, 1, 0, "");
        assert!(channel.submit(Action::Summon(7), now));
        write_record(&channel.root, "result.txt", "US1 51 1 already_recruited 7").unwrap();
        channel.refresh(now);
        assert_eq!(channel.result.unwrap().code, ResultCode::Unconfirmed);
        fs::remove_dir_all(channel.root).unwrap();
    }

    #[test]
    fn session_and_id_matching_timeout_do_not_replay_maybe_consumed_action() {
        let mut channel = channel();
        let now = Instant::now();
        write_record(&channel.root, "members.tsv", ROSTER).unwrap();
        report(&channel, 10, 1, 0, "");
        assert!(channel.submit(Action::Summon(7), now));
        write_record(&channel.root, "result.txt", "US1 50 1 ok 7").unwrap();
        assert!(!channel.submit(Action::Summon(7), now));
        assert_eq!(channel.refresh(now + SUMMON_TIMEOUT), Status::Busy);
        assert_eq!(channel.result.unwrap().code, ResultCode::Unconfirmed);
        assert_eq!(channel.last_id, 1);
        report(&channel, 11, 1, 1, "\n7 standby");
        assert_eq!(channel.refresh(now + SUMMON_TIMEOUT), Status::Ready);
        assert!(!channel.submit(Action::Summon(7), now + SUMMON_TIMEOUT));
        assert_eq!(channel.last_id, 1);
        assert!(channel.submit(Action::Follow(7), now + SUMMON_TIMEOUT));
        assert_eq!(channel.last_id, 2);
        fs::remove_dir_all(channel.root).unwrap();
    }

    #[test]
    fn invalid_roster_and_false_success_are_rejected() {
        assert!(
            parse_roster("PA1\npreset=7\tname=61\tmodel=000000000000000a\titems=00000000:00000001")
                .is_none()
        );
        assert!(parse_roster("PA1\npreset=7\tname=61\tmodel=000000000000000a\titems=0000000b:00000001,0000000b:00000002").is_none());
        let mut channel = channel();
        let now = Instant::now();
        report(&channel, 10, 0, 0, "");
        assert!(channel.submit(
            Action::Recruit {
                preset: 9,
                name: "成员".into()
            },
            now
        ));
        write_record(&channel.root, "result.txt", "US1 51 1 ok 7").unwrap();
        channel.refresh(now);
        assert_eq!(channel.result.unwrap().code, ResultCode::Unconfirmed);
        fs::remove_dir_all(channel.root).unwrap();
    }

    #[test]
    fn dismiss_and_follow_only_act_on_matching_live_id() {
        let mut channel = channel();
        let now = Instant::now();
        write_record(&channel.root, "members.tsv", ROSTER).unwrap();
        report(&channel, 10, 1, 0, "");
        assert!(!channel.submit(Action::Dismiss(7), now));
        report(&channel, 11, 1, 1, "\n7 unconfirmed");
        assert!(!channel.submit(Action::Follow(7), now));
        assert!(channel.submit(Action::Dismiss(7), now));
        assert_eq!(
            read_record(&channel.root.join("request.txt"), RECORD_LIMIT).unwrap(),
            "US1 51 1 2011 dismiss 7"
        );
        fs::remove_dir_all(channel.root).unwrap();
    }

    #[test]
    fn board_only_accepts_live_members_and_vehicle_receipt() {
        let mut channel = channel();
        let now = Instant::now();
        write_record(&channel.root, "members.tsv", ROSTER).unwrap();
        report(&channel, 10, 1, 0, "");
        assert!(!channel.submit(Action::Board(7), now));
        report(&channel, 11, 1, 1, "\n7 following");
        assert!(channel.submit(Action::Board(7), now));
        assert_eq!(
            read_record(&channel.root.join("request.txt"), RECORD_LIMIT).unwrap(),
            "US1 51 1 2011 board 7"
        );
        report(&channel, 12, 1, 1, "\n7 boarding");
        write_record(&channel.root, "result.txt", "US1 51 1 pending 7").unwrap();
        assert_eq!(channel.refresh(now), Status::Busy);
        assert_eq!(channel.members[0].phase, MemberPhase::Boarding);
        report(&channel, 13, 1, 1, "\n7 passenger");
        write_record(&channel.root, "result.txt", "US1 51 1 ok 7").unwrap();
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.result.unwrap().code, ResultCode::Ok);
        assert_eq!(channel.members[0].phase, MemberPhase::Passenger);
        report(&channel, 14, 1, 1, "\n7 leaving");
        assert_eq!(channel.refresh(now), Status::Ready);
        assert!(!channel.submit(Action::Board(7), now));
        report(&channel, 15, 1, 1, "\n7 following");
        assert!(channel.submit(Action::Board(7), now));
        report(&channel, 16, 1, 1, "\n7 following");
        write_record(&channel.root, "result.txt", "US1 51 2 no_seat 7").unwrap();
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.result.unwrap().code, ResultCode::NoSeat);
        fs::remove_dir_all(channel.root).unwrap();
    }

    #[test]
    fn transport_commands_require_same_heartbeat_and_real_stage() {
        let mut channel = channel();
        let now = Instant::now();
        report(&channel, 10, 0, 0, "");
        assert!(!channel.submit(Action::DispatchTransport, now));
        write_record(&channel.root, "transport.tsv", "US1 51 10 none 0").unwrap();
        assert!(!channel.submit(Action::BoardTransport, now));
        assert!(channel.submit(Action::DispatchTransport, now));
        assert_eq!(
            read_record(&channel.root.join("request.txt"), RECORD_LIMIT).unwrap(),
            "US1 51 1 2010 dispatch_transport"
        );
        report(&channel, 11, 0, 0, "");
        write_record(&channel.root, "transport.tsv", "US1 51 11 approaching 0").unwrap();
        write_record(&channel.root, "result.txt", "US1 51 1 ok 0").unwrap();
        assert_eq!(channel.refresh(now), Status::Ready);
        assert!(!channel.submit(Action::BoardTransport, now));
        report(&channel, 12, 0, 0, "");
        // 来自上一心跳的到场报告不得授权登乘。
        write_record(&channel.root, "transport.tsv", "US1 51 11 arrived 0").unwrap();
        assert!(!channel.submit(Action::BoardTransport, now));
        write_record(&channel.root, "transport.tsv", "US1 51 12 arrived 0").unwrap();
        assert!(channel.submit(Action::BoardTransport, now));
        report(&channel, 13, 0, 0, "");
        write_record(&channel.root, "transport.tsv", "US1 51 13 boarded 0").unwrap();
        write_record(&channel.root, "result.txt", "US1 51 2 ok 0").unwrap();
        assert_eq!(channel.refresh(now), Status::Ready);
        assert!(!channel.submit(Action::RideTransport, now));
        assert!(channel.submit(Action::SetDestination, now));
        report(&channel, 14, 0, 0, "");
        write_record(&channel.root, "transport.tsv", "US1 51 14 boarded 1").unwrap();
        write_record(&channel.root, "result.txt", "US1 51 3 ok 0").unwrap();
        assert!(channel.submit(Action::RideTransport, now));
        fs::remove_dir_all(channel.root).unwrap();
    }

    #[test]
    fn cleanup_timeout_retains_summon_capacity_and_allows_dismiss_retry() {
        let mut channel = channel();
        let now = Instant::now();
        let roster = format!(
            "{ROSTER}\npreset=8\tname=62\tmodel=000000000000000a\titems=0000000b:00000001\npreset=9\tname=63\tmodel=000000000000000a\titems=0000000b:00000001\npreset=10\tname=64\tmodel=000000000000000a\titems=0000000b:00000001"
        );
        write_record(&channel.root, "members.tsv", &roster).unwrap();
        report(
            &channel,
            10,
            4,
            1,
            "\n7 following\n8 streaming\n9 dismiss_pending",
        );
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.live_members.len(), 3);
        assert!(!channel.submit(Action::Summon(10), now));
        assert!(!channel.submit(Action::Summon(9), now));
        assert!(channel.submit(Action::Dismiss(9), now));
        report(
            &channel,
            11,
            4,
            1,
            "\n7 following\n8 streaming\n9 dismiss_pending",
        );
        write_record(&channel.root, "result.txt", "US1 51 1 unconfirmed 9").unwrap();
        assert_eq!(channel.refresh(now), Status::Ready);
        assert!(!channel.submit(Action::Summon(9), now));
        assert!(!channel.submit(Action::Summon(10), now));
        assert!(channel.submit(Action::Dismiss(9), now));
        report(&channel, 12, 4, 1, "\n7 following\n8 streaming");
        write_record(&channel.root, "result.txt", "US1 51 2 ok 9").unwrap();
        assert!(channel.submit(Action::Summon(10), now));
        fs::remove_dir_all(channel.root).unwrap();
    }
}
