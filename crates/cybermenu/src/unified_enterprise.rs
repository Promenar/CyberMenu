//! 独立组织经营。计时与距离发展机制参考 GPL-3.0-or-later 的 Crime Syndicate 0.9.7；
//! 此实现使用独立资金账本、公开 SDK 观察及 v3.1 已确认的行动分类。
use super::{Menu, Row, State, unified_squad_client as squad};
use std::io::{Read, Write};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const MODES_ZH: &[&str] = &["警务小队", "独立帮派"];
const MODES_EN: &[&str] = &["Police squad", "Independent syndicate"];
const TYPES_ZH: &[&str] = &["区域巡逻", "护送行动", "帮派据点行动", "高风险任务"];
const TYPES_EN: &[&str] = &[
    "Area patrol",
    "Escort",
    "Gang-base operation",
    "High-risk operation",
];
const INVEST_ZH: &[&str] = &["装备补给", "情报协调", "后勤能力"];
const INVEST_EN: &[&str] = &["Equipment", "Intelligence", "Logistics"];
const EVENT_LIMIT: usize = 8192;
const STORE_LIMIT: u64 = 2 * 1024 * 1024;
const INVEST_COST: u64 = 1_000;
const MAX_LEVEL: u8 = 5;
const TARGET_RADIUS: f32 = 65.0;
const ESCORT_TARGET_TOLERANCE: f32 = 3.0;
const ESCORT_PLAYER_RADIUS: f32 = 18.0;
const MAX_CLOCK_JUMP: u16 = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Plan {
    id: usize,
    kind: usize,
    target: (i32, i32),
    distance: u32,
    minutes: u16,
    reward: u64,
    members: Vec<u64>,
}

fn project(id: &str) -> Option<usize> {
    match id {
        "crew.invest.equipment" => Some(0),
        "crew.invest.intel" => Some(1),
        "crew.invest.logistics" => Some(2),
        _ => None,
    }
}

fn minimum_members(kind: usize) -> usize {
    if kind == 3 { 2 } else { 1 }
}

fn terms(kind: usize, distance: u32, levels: [u8; 3]) -> (u16, u64) {
    let site = [30, 0, 120, 240][kind];
    let adjusted_site = site * (100 - u32::from(levels[1]) * 10) / 100;
    let travel = distance.saturating_mul(20) / 1000 * (100 - u32::from(levels[2]) * 10) / 100;
    let minutes = if kind == 1 {
        0
    } else {
        (adjusted_site + travel).clamp(10, 720) as u16
    };
    let base = [2_000, 2_000, 3_000, 5_000][kind];
    let distance_bonus = (distance / 1000 * 4).min(40);
    let supplies_bonus = if kind >= 2 {
        u32::from(levels[0]) * 10
    } else {
        0
    };
    (
        minutes,
        u64::from(base * (100 + distance_bonus + supplies_bonus) / 100),
    )
}

fn distance(a: (f32, f32), b: (i32, i32)) -> f32 {
    (a.0 - b.0 as f32).hypot(a.1 - b.1 as f32)
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Active {
    plan: Plan,
    elapsed: u16,
    visited: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Complete,
    Cancel,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Event {
    Start(Plan),
    Finish(usize, Outcome),
    Invest(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Ledger {
    mode: usize,
    kind: usize,
    events: Vec<Event>,
    active: Option<Active>,
    balance: u64,
    morale: u8,
    levels: [u8; 3],
    completed: usize,
    canceled: usize,
}

impl Default for Ledger {
    fn default() -> Self {
        Self {
            mode: 0,
            kind: 0,
            events: Vec::new(),
            active: None,
            balance: 0,
            morale: 78,
            levels: [0; 3],
            completed: 0,
            canceled: 0,
        }
    }
}

impl Ledger {
    fn last_result(&self) -> Option<(&Plan, Outcome)> {
        let (id, result) = self.events.iter().rev().find_map(|event| match event {
            Event::Finish(id, result) => Some((*id, *result)),
            _ => None,
        })?;
        self.events.iter().rev().find_map(|event| match event {
            Event::Start(plan) if plan.id == id => Some((plan, result)),
            _ => None,
        })
    }

    fn append(&mut self, event: Event) -> bool {
        if self.events.len() >= EVENT_LIMIT {
            return false;
        }
        match &event {
            Event::Start(plan) => {
                if self.active.is_some()
                    || self.events.len() + 1 >= EVENT_LIMIT
                    || plan.id != self.events.len() + 1
                    || plan.kind >= TYPES_ZH.len()
                    || plan.members.len() < minimum_members(plan.kind)
                    || plan.members.len() > 3
                    || plan.members.iter().any(|&id| id == 0)
                    || !plan.members.windows(2).all(|pair| pair[0] < pair[1])
                    || plan.target.0.unsigned_abs() >= 1_000_000
                    || plan.target.1.unsigned_abs() >= 1_000_000
                    || plan.distance > 100_000
                    || (plan.minutes, plan.reward) != terms(plan.kind, plan.distance, self.levels)
                {
                    return false;
                }
                self.active = Some(Active {
                    plan: plan.clone(),
                    elapsed: 0,
                    visited: false,
                });
            }
            Event::Finish(id, outcome) => {
                let Some(active) = self.active.as_ref().filter(|active| active.plan.id == *id)
                else {
                    return false;
                };
                match outcome {
                    Outcome::Complete => {
                        self.balance += active.plan.reward;
                        self.completed += 1;
                        self.morale = self.morale.saturating_add(3).min(100);
                    }
                    Outcome::Cancel => {
                        self.canceled += 1;
                        self.morale = self.morale.saturating_sub(2);
                    }
                }
                self.active = None;
            }
            Event::Invest(index) => {
                if *index >= self.levels.len()
                    || self.levels[*index] >= MAX_LEVEL
                    || self.balance < INVEST_COST
                    || (self.active.is_some() && self.events.len() + 1 >= EVENT_LIMIT)
                {
                    return false;
                }
                self.balance -= INVEST_COST;
                self.levels[*index] += 1;
            }
        }
        self.events.push(event);
        true
    }

    fn encode(&self) -> String {
        use std::fmt::Write as _;
        let mut result = format!("enterprise=1\nmode={}\nkind={}\n", self.mode, self.kind);
        for event in &self.events {
            match event {
                Event::Start(plan) => {
                    let members = plan
                        .members
                        .iter()
                        .map(u64::to_string)
                        .collect::<Vec<_>>()
                        .join(",");
                    let _ = writeln!(
                        result,
                        "start {} {} {} {} {} {} {} {}",
                        plan.id,
                        plan.kind,
                        plan.target.0,
                        plan.target.1,
                        plan.distance,
                        plan.minutes,
                        plan.reward,
                        members
                    );
                }
                Event::Finish(id, outcome) => {
                    let _ = writeln!(
                        result,
                        "finish {id} {}",
                        if *outcome == Outcome::Complete {
                            "complete"
                        } else {
                            "cancel"
                        }
                    );
                }
                Event::Invest(index) => {
                    let _ = writeln!(result, "invest {index}");
                }
            }
        }
        if let Some(active) = &self.active {
            let _ = writeln!(
                result,
                "progress {} {}",
                active.elapsed,
                u8::from(active.visited)
            );
        }
        result
    }

    fn decode(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        if lines.next()? != "enterprise=1" {
            return None;
        }
        let mode = lines.next()?.strip_prefix("mode=")?.parse::<usize>().ok()?;
        let kind = lines.next()?.strip_prefix("kind=")?.parse::<usize>().ok()?;
        if mode >= MODES_ZH.len() || kind >= TYPES_ZH.len() {
            return None;
        }
        let mut ledger = Self {
            mode,
            kind,
            ..Self::default()
        };
        while let Some(line) = lines.next() {
            let mut fields = line.split_ascii_whitespace();
            let event = match fields.next()? {
                "start" => Event::Start(Plan {
                    id: fields.next()?.parse().ok()?,
                    kind: fields.next()?.parse().ok()?,
                    target: (fields.next()?.parse().ok()?, fields.next()?.parse().ok()?),
                    distance: fields.next()?.parse().ok()?,
                    minutes: fields.next()?.parse().ok()?,
                    reward: fields.next()?.parse().ok()?,
                    members: fields
                        .next()?
                        .split(',')
                        .map(str::parse)
                        .collect::<Result<Vec<_>, _>>()
                        .ok()?,
                }),
                "finish" => Event::Finish(
                    fields.next()?.parse().ok()?,
                    match fields.next()? {
                        "complete" => Outcome::Complete,
                        "cancel" => Outcome::Cancel,
                        _ => return None,
                    },
                ),
                "invest" => Event::Invest(fields.next()?.parse().ok()?),
                "progress" => {
                    let active = ledger.active.as_mut()?;
                    active.elapsed = fields.next()?.parse().ok()?;
                    active.visited = match fields.next()? {
                        "0" => false,
                        "1" => true,
                        _ => return None,
                    };
                    if active.elapsed > active.plan.minutes
                        || (!active.visited && active.elapsed != 0)
                        || fields.next().is_some()
                        || lines.next().is_some()
                        || mode != 1
                    {
                        return None;
                    }
                    return Some(ledger);
                }
                _ => return None,
            };
            if fields.next().is_some() || !ledger.append(event) {
                return None;
            }
        }
        ledger.active.is_none().then_some(ledger)
    }
}

fn load_ledger(path: &Path) -> io::Result<Ledger> {
    match fs::File::open(path) {
        Ok(file) => {
            let mut text = String::new();
            file.take(STORE_LIMIT + 1).read_to_string(&mut text)?;
            if text.len() as u64 > STORE_LIMIT {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "enterprise ledger size",
                ));
            }
            Ledger::decode(&text).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "enterprise ledger format")
            })
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Ledger::default()),
        Err(error) => Err(error),
    }
}

fn store_ledger(path: &Path, before: &Ledger, after: &Ledger) -> io::Result<()> {
    #[cfg(windows)]
    use std::os::windows::fs::OpenOptionsExt;
    use std::sync::atomic::{AtomicU64, Ordering};
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let mut lock_options = fs::OpenOptions::new();
    lock_options.write(true).create(true);
    #[cfg(windows)]
    lock_options.share_mode(0);
    let _lock = lock_options.open(path.with_extension("lock"))?;
    if load_ledger(path)? != *before {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "enterprise ledger changed by another session",
        ));
    }
    let temp = path.with_file_name(format!(
        "enterprise-{}-{}.tmp",
        std::process::id(),
        SERIAL.fetch_add(1, Ordering::Relaxed)
    ));
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temp)?;
    let result = file
        .write_all(after.encode().as_bytes())
        .and_then(|()| file.sync_all());
    drop(file);
    result
        .and_then(|()| fs::rename(&temp, path))
        .inspect_err(|_| {
            let _ = fs::remove_file(&temp);
        })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Progress {
    #[default]
    Idle,
    NoObservation,
    CrewMissing,
    Travel,
    Working,
    Escort,
    SaveRetry,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ClockSample {
    session: u128,
    tick: u64,
    minute: u16,
}

#[derive(Clone, Copy)]
struct EscortProof {
    session: u128,
    ride: squad::TransportRide,
    observed_tick: u64,
}

pub(super) struct Enterprise {
    ledger: Ledger,
    path: Option<PathBuf>,
    invalid: bool,
    pending: Option<Ledger>,
    retry: Option<Instant>,
    previous: Option<ClockSample>,
    escort_start: Option<(u128, u64)>,
    escort_proof: Option<EscortProof>,
    progress: Progress,
    available: bool,
    members: usize,
    target: bool,
}

impl Enterprise {
    pub(super) fn load() -> Self {
        let path = if crate::menu_keys::squad_disabled() {
            None
        } else {
            std::env::var_os("VICTORY_SPAWN_DATA")
                .map(|root| Path::new(&root).join("syndicate-enterprise-v1.txt"))
        };
        let (ledger, invalid) = match path.as_deref().map(load_ledger) {
            Some(Ok(ledger)) => (ledger, false),
            _ => (Ledger::default(), true),
        };
        Self {
            ledger,
            path,
            invalid,
            pending: None,
            retry: None,
            previous: None,
            escort_start: None,
            escort_proof: None,
            progress: Progress::Idle,
            available: false,
            members: 0,
            target: false,
        }
    }

    fn writable(&self) -> bool {
        !self.invalid && self.path.is_some() && self.pending.is_none()
    }

    fn save(&mut self, candidate: Ledger) -> bool {
        if self.invalid {
            return false;
        }
        let Some(path) = self.path.as_deref() else {
            return false;
        };
        match store_ledger(path, &self.ledger, &candidate) {
            Ok(()) => {
                self.ledger = candidate;
                true
            }
            Err(error) => {
                if error.kind() == io::ErrorKind::AlreadyExists
                    || error.kind() == io::ErrorKind::InvalidData
                {
                    self.invalid = true;
                }
                tracing::warn!(%error, "mandymenu: enterprise ledger could not be saved");
                false
            }
        }
    }

    fn operation_plan(&self, snapshot: &squad::OperationSnapshot) -> Option<Plan> {
        if self.ledger.mode != 1
            || self.ledger.active.is_some()
            || !self.writable()
            || !snapshot.ready
            || snapshot.confirmed.len() < minimum_members(self.ledger.kind)
        {
            return None;
        }
        let world = snapshot.world?;
        let (x, y) = world.waypoint?;
        let target = (x.round() as i32, y.round() as i32);
        let distance = distance(world.position, target)
            .round()
            .clamp(0.0, 100_000.0) as u32;
        let (minutes, reward) = terms(self.ledger.kind, distance, self.ledger.levels);
        let mut members = snapshot.confirmed.clone();
        members.sort_unstable();
        Some(Plan {
            id: self.ledger.events.len() + 1,
            kind: self.ledger.kind,
            target,
            distance,
            minutes,
            reward,
            members,
        })
    }

    fn reset_tracking(&mut self) {
        self.previous = None;
        self.escort_proof = None;
    }
}

fn observed_delta(previous: Option<ClockSample>, next: ClockSample) -> u16 {
    let Some(previous) = previous.filter(|last| {
        last.session == next.session && next.tick > last.tick && next.tick - last.tick <= 2_000
    }) else {
        return 0;
    };
    let delta = (next.minute + 1440 - previous.minute) % 1440;
    if delta <= MAX_CLOCK_JUMP { delta } else { 0 }
}

/// 只有当前行动同一组真实队员在位、位置和时钟都可确认时才更新模拟进度。
fn observe(
    enterprise: &mut Enterprise,
    observation: Option<&squad::OperationSnapshot>,
    focused: bool,
) -> Option<Ledger> {
    let Some(active) = &enterprise.ledger.active else {
        enterprise.progress = Progress::Idle;
        enterprise.reset_tracking();
        enterprise.escort_start = None;
        return None;
    };
    let Some(snapshot) = observation.filter(|_| focused) else {
        enterprise.progress = Progress::NoObservation;
        enterprise.reset_tracking();
        return None;
    };
    let Some(world) = snapshot.world else {
        enterprise.progress = Progress::NoObservation;
        enterprise.reset_tracking();
        return None;
    };
    if !active
        .plan
        .members
        .iter()
        .all(|id| snapshot.confirmed.contains(id))
    {
        enterprise.progress = Progress::CrewMissing;
        enterprise.reset_tracking();
        return None;
    }
    let sample = ClockSample {
        session: snapshot.session,
        tick: snapshot.tick,
        minute: world.minute,
    };
    let nearby = distance(world.position, active.plan.target) <= TARGET_RADIUS;
    if active.plan.kind == 1 {
        enterprise.progress = Progress::Escort;
        let transport = snapshot.transport.unwrap_or_default();
        // 重启后首次可读的心跳作为新的行程起点。已有行程及旧协议到达报告均不能被结算。
        if enterprise
            .escort_start
            .is_none_or(|(session, _)| session != snapshot.session)
        {
            enterprise.escort_start = Some((snapshot.session, snapshot.tick));
            enterprise.escort_proof = None;
        }
        let (_, started_after) = enterprise.escort_start.unwrap();
        let Some(ride) = snapshot.ride.filter(|ride| {
            transport.destination
                && ride.started > started_after
                && ride.started <= snapshot.tick
                && distance(ride.target, active.plan.target) <= ESCORT_TARGET_TOLERANCE
        }) else {
            enterprise.escort_proof = None;
            return None;
        };
        if matches!(
            transport.phase,
            squad::TransportPhase::Boarded | squad::TransportPhase::Riding
        ) {
            enterprise.escort_proof = Some(EscortProof {
                session: snapshot.session,
                ride,
                observed_tick: snapshot.tick,
            });
        } else if transport.phase == squad::TransportPhase::Reached
            && distance(world.position, active.plan.target) <= ESCORT_PLAYER_RADIUS
            && enterprise.escort_proof.is_some_and(|proof| {
                proof.session == snapshot.session
                    && proof.ride == ride
                    && proof.observed_tick < snapshot.tick
            })
        {
            if snapshot.ready {
                let mut candidate = enterprise.ledger.clone();
                if candidate.append(Event::Finish(active.plan.id, Outcome::Complete)) {
                    return Some(candidate);
                }
            }
        } else {
            enterprise.escort_proof = None;
        }
        return None;
    }
    if !nearby || !snapshot.ready {
        enterprise.progress = if nearby {
            Progress::NoObservation
        } else {
            Progress::Travel
        };
        enterprise.previous = None;
        return None;
    }
    enterprise.progress = Progress::Working;
    let elapsed = active
        .elapsed
        .saturating_add(observed_delta(enterprise.previous, sample))
        .min(active.plan.minutes);
    enterprise.previous = Some(sample);
    if active.visited && active.elapsed == elapsed {
        return None;
    }
    let mut candidate = enterprise.ledger.clone();
    if elapsed >= active.plan.minutes {
        if candidate.append(Event::Finish(active.plan.id, Outcome::Complete)) {
            return Some(candidate);
        }
        return None;
    }
    let next = candidate.active.as_mut().unwrap();
    next.visited = true;
    next.elapsed = elapsed;
    Some(candidate)
}

pub(super) fn supported(id: &str) -> bool {
    matches!(
        id,
        "crew_mode"
            | "crew_op_type"
            | "crew_op_start"
            | "crew_op_status"
            | "crew_op_end"
            | "crew_account"
            | "crew_invest"
    ) || project(id).is_some()
}

pub(super) fn choices(id: &str, english: bool) -> Option<&'static [&'static str]> {
    match id {
        "crew_mode" => Some(if english { MODES_EN } else { MODES_ZH }),
        "crew_op_type" => Some(if english { TYPES_EN } else { TYPES_ZH }),
        _ => None,
    }
}

pub(super) fn current_choice(enterprise: &Enterprise, id: &str) -> Option<usize> {
    match id {
        "crew_mode" => Some(enterprise.ledger.mode),
        "crew_op_type" => Some(enterprise.ledger.kind),
        _ => None,
    }
}

fn feedback(menu: &mut Menu, zh: impl Into<String>, en: impl Into<String>) {
    menu.notice(zh, en);
    menu.revise();
}

fn status_text(menu: &Menu) -> &str {
    let enterprise = &menu.enterprise;
    if enterprise.ledger.active.is_none() {
        return match enterprise.ledger.last_result().map(|(_, outcome)| outcome) {
            Some(Outcome::Complete) => menu.tr("上次行动已完成", "Last operation completed"),
            Some(Outcome::Cancel) => menu.tr("上次行动已解除", "Last operation canceled"),
            None => menu.tr("暂无行动", "No operation"),
        };
    }
    match enterprise.progress {
        Progress::Idle | Progress::NoObservation => {
            menu.tr("等待游戏回读", "Awaiting game observation")
        }
        Progress::CrewMissing => menu.tr("等待原队员到位", "Awaiting assigned crew"),
        Progress::Travel => menu.tr("前往目标", "Travel to target"),
        Progress::Working => menu.tr("模拟行动进行中", "Simulated operation underway"),
        Progress::Escort => menu.tr("等待接送到达", "Awaiting transport arrival"),
        Progress::SaveRetry => menu.tr("正在重试账本保存", "Retrying ledger save"),
    }
}

fn account_text(menu: &Menu) -> String {
    let ledger = &menu.enterprise.ledger;
    if menu.prefs.english {
        format!(
            "Reserve ${} · Morale {}/100 · {} completed · {} canceled · Equipment {} / Intel {} / Logistics {}. Independent funds.",
            ledger.balance,
            ledger.morale,
            ledger.completed,
            ledger.canceled,
            ledger.levels[0],
            ledger.levels[1],
            ledger.levels[2]
        )
    } else {
        format!(
            "组织储备 ${} · 士气 {}/100 · 完成 {} · 解散 {} · 装备 {} / 情报 {} / 后勤 {}。独立组织资金。",
            ledger.balance,
            ledger.morale,
            ledger.completed,
            ledger.canceled,
            ledger.levels[0],
            ledger.levels[1],
            ledger.levels[2]
        )
    }
}

fn action_text(menu: &Menu) -> String {
    let Some(active) = &menu.enterprise.ledger.active else {
        return menu.enterprise.ledger.last_result().map_or_else(
            || status_text(menu).to_owned(),
            |(plan, outcome)| {
                let kind = if menu.prefs.english {
                    TYPES_EN[plan.kind]
                } else {
                    TYPES_ZH[plan.kind]
                };
                let paid = if outcome == Outcome::Complete {
                    plan.reward
                } else {
                    0
                };
                format!(
                    "#{} · {kind} · {} · {} ${paid}",
                    plan.id,
                    status_text(menu),
                    menu.tr("已结算", "Settled")
                )
            },
        );
    };
    let plan = &active.plan;
    let names = squad::members();
    let crew = plan
        .members
        .iter()
        .map(|id| {
            names
                .iter()
                .find(|member| member.id == *id)
                .map_or_else(|| format!("#{id}"), |member| member.name.clone())
        })
        .collect::<Vec<_>>()
        .join(" / ");
    let kind = if menu.prefs.english {
        TYPES_EN[plan.kind]
    } else {
        TYPES_ZH[plan.kind]
    };
    let progress = if plan.kind == 1 {
        menu.tr("原生接送验证", "Native transport confirmation")
            .to_owned()
    } else {
        format!(
            "{} / {} {}",
            active.elapsed,
            plan.minutes,
            menu.tr("游戏分钟", "game minutes")
        )
    };
    format!(
        "#{} · {kind} · {} · {progress}\n{} ({}, {}) · {} {crew} · ${}",
        plan.id,
        status_text(menu),
        menu.tr("目标标记", "Target"),
        plan.target.0,
        plan.target.1,
        menu.tr("成员", "Crew"),
        plan.reward
    )
}

pub(super) fn render(menu: &Menu, id: &str) -> Option<(Row, String)> {
    if crate::menu_keys::squad_disabled() { return None; }
    let enterprise = &menu.enterprise;
    let ledger = &enterprise.ledger;
    let writable = enterprise.writable();
    let (name, value, detail, enabled) = match id {
        "crew_mode" => (menu.tr("队伍类型", "Squad type"), choices(id, menu.prefs.english)?[ledger.mode].to_owned(), menu.tr("队伍共用现有名册；身份、职业警情与独立经营分开。结束行动并解散出勤成员后切换。", "Uses the same roster; police identity and incidents are independent of syndicate operations. End the active operation and dismiss the crew before switching.").to_owned(), writable && ledger.active.is_none() && squad::active_count() == Some(0)),
        "crew_op_type" => (menu.tr("自由行动类型", "Operation type"), choices(id, menu.prefs.english)?[ledger.kind].to_owned(), menu.tr("巡逻、据点与高风险根据实际位置与连续游戏时钟模拟推进，单次超过5游戏分钟的突变不累计。护送须新行程实际到达指定目标；高风险至少需两人。", "Patrol, gang-base and high-risk operations use actual location and continuous game-clock updates; jumps over five game minutes do not count. Escort requires a new native ride to the assigned destination. High-risk requires two members.").to_owned(), writable && ledger.active.is_none()),
        "crew_op_start" => {
            let ready = ledger.mode == 1 && ledger.active.is_none() && enterprise.available && enterprise.target && enterprise.members >= minimum_members(ledger.kind) && ledger.events.len() + 1 < EVENT_LIMIT;
            let value = if ledger.active.is_some() { menu.tr("行动中", "Active") } else if ledger.mode != 1 { menu.tr("切换独立帮派", "Switch to independent syndicate") } else if !enterprise.available { menu.tr("等待游戏回读", "Awaiting game observation") } else if !enterprise.target { menu.tr("请设地图标记", "Set a map waypoint") } else if enterprise.members < minimum_members(ledger.kind) { menu.tr("召集队员", "Summon crew") } else { menu.tr("开始", "Start") };
            let plan = squad::operation_snapshot().and_then(|snapshot| enterprise.operation_plan(&snapshot));
            let detail = plan.map_or_else(|| menu.tr("使用当前真实出勤成员与地图标记生成行动，投资等级确定预期进度与收益；行动期间保留成员关联。", "Assign the currently confirmed crew and map waypoint. Investment levels determine planned duration and payout. The assigned roster remains linked during the operation.").to_owned(), |plan| {
                let time = if plan.kind == 1 { menu.tr("等待原生接送完成", "Await native escort arrival").to_owned() } else { format!("{} {}", plan.minutes, menu.tr("游戏分钟", "game minutes")) };
                format!("{} ({}, {}) · {} {} · {time}\n{} ${}", menu.tr("行动目标", "Operation target"), plan.target.0, plan.target.1, menu.tr("成员", "Crew"), plan.members.len(), menu.tr("预期组织收益", "Estimated reserve payout"), plan.reward)
            });
            (menu.tr("组织行动", "Start operation"), value.to_owned(), detail, writable && ready)
        }
        "crew_op_status" => (menu.tr("行动任务与进度", "Operation progress"), status_text(menu).to_owned(), action_text(menu), true),
        "crew_op_end" => (menu.tr("结束当前行动", "End operation"), menu.tr("解除", "Cancel").to_owned(), menu.tr("释放行动成员关联，取消不派奖并降低士气 2。已验证成功会自动结算。", "Release the assigned roster. Canceling awards nothing and lowers morale by 2. A verified success settles automatically.").to_owned(), writable && ledger.active.is_some()),
        "crew_account" => (menu.tr("组织资金与声誉", "Organization account"), format!("${} / {}", ledger.balance, ledger.morale), account_text(menu), true),
        "crew_invest" => (menu.tr("组织发展", "Organization development"), format!("{} / {}", ledger.levels.iter().map(|level| u32::from(*level)).sum::<u32>(), 3 * u32::from(MAX_LEVEL)), account_text(menu), true),
        _ => {
            let index = project(id)?;
            let detail = match index {
                0 => menu.tr("每级 $1,000，增加据点和高风险奖励 10%。", "$1,000 per level, increases gang-base and high-risk payouts by 10%.") ,
                1 => menu.tr("每级 $1,000，缩短模拟现场时间 10%。", "$1,000 per level, reduces simulated time on site by 10%."),
                _ => menu.tr("每级 $1,000，缩短模拟行程时间 10%。", "$1,000 per level, reduces simulated travel time by 10%."),
            };
            let label = if menu.prefs.english { INVEST_EN[index] } else { INVEST_ZH[index] };
            (label, format!("{}/{} · ${INVEST_COST}", ledger.levels[index], MAX_LEVEL), detail.to_owned(), writable && ledger.balance >= INVEST_COST && ledger.levels[index] < MAX_LEVEL)
        }
    };
    let detail = if enterprise.invalid {
        format!(
            "{}\n{detail}",
            menu.tr(
                "独立账本不可用，请核实存储。",
                "Independent ledger unavailable. Check storage."
            )
        )
    } else {
        detail
    };
    Some((
        Row {
            name: name.to_owned(),
            value,
            enabled,
            on: false,
        },
        detail,
    ))
}

pub(super) fn activate(state: &mut State, _base: usize, id: &str, index: Option<usize>) -> bool {
    if crate::menu_keys::squad_disabled() || !supported(id) {
        return false;
    }
    let menu = &mut state.v3;
    if matches!(id, "crew_account" | "crew_invest" | "crew_op_status") {
        let text = if id == "crew_op_status" {
            action_text(menu)
        } else {
            account_text(menu)
        };
        feedback(menu, text.clone(), text);
        return true;
    }
    let enterprise = &mut menu.enterprise;
    if !enterprise.writable() {
        feedback(
            menu,
            "独立账本正在保存或不可用。",
            "Independent ledger is saving or unavailable.",
        );
        return true;
    }
    let mut candidate = enterprise.ledger.clone();
    let mut escort_start = None;
    let changed = match id {
        "crew_mode" => {
            if candidate.active.is_some() || squad::active_count() != Some(0) {
                feedback(
                    menu,
                    "请先结束行动并解散出勤队员。",
                    "End the operation and dismiss the current crew first.",
                );
                return true;
            }
            let Some(index) = index.filter(|&index| index < MODES_ZH.len()) else {
                return true;
            };
            candidate.mode = index;
            true
        }
        "crew_op_type" => {
            if candidate.active.is_some() {
                return true;
            }
            let Some(index) = index.filter(|&index| index < TYPES_ZH.len()) else {
                return true;
            };
            candidate.kind = index;
            true
        }
        "crew_op_start" => {
            let plan = squad::operation_snapshot().and_then(|snapshot| {
                enterprise
                    .operation_plan(&snapshot)
                    .map(|plan| (plan, snapshot.session, snapshot.tick))
            });
            let Some((plan, session, tick)) = plan else {
                feedback(
                    menu,
                    "请切换独立帮派、设置地图标记并召集足够队员。",
                    "Select the independent syndicate, set a map waypoint, and summon enough confirmed members.",
                );
                return true;
            };
            if plan.kind == 1 {
                escort_start = Some((session, tick));
            }
            candidate.append(Event::Start(plan))
        }
        "crew_op_end" => candidate
            .active
            .as_ref()
            .map(|active| active.plan.id)
            .is_some_and(|id| candidate.append(Event::Finish(id, Outcome::Cancel))),
        _ => project(id).is_some_and(|index| candidate.append(Event::Invest(index))),
    };
    if !changed {
        feedback(
            menu,
            "当前条件不允许此操作。",
            "Current conditions do not allow this action.",
        );
        return true;
    }
    if enterprise.save(candidate) {
        if matches!(id, "crew_op_start" | "crew_op_end") {
            enterprise.reset_tracking();
            enterprise.escort_start = escort_start;
            enterprise.progress = Progress::Idle;
        }
        let (zh, en) = match id {
            "crew_op_start" => (
                "行动已登记，请查看行动进度。",
                "Operation registered. Check its progress.",
            ),
            "crew_op_end" => (
                "行动已解除，任务关联已释放。",
                "Operation canceled; crew assignment released.",
            ),
            _ if project(id).is_some() => ("组织投资已记账。", "Organization investment recorded."),
            _ => ("组织偏好已保存。", "Organization preference saved."),
        };
        feedback(menu, zh, en);
    } else {
        feedback(
            menu,
            "账本保存未完成，可重试本次操作。",
            "Ledger save failed. Retry the operation.",
        );
    }
    true
}

pub(super) fn tick(state: &mut State, _base: usize, focused: bool) {
    if crate::menu_keys::squad_disabled() { return; }
    let menu = &mut state.v3;
    let now = Instant::now();
    let observation = squad::operation_snapshot();
    let enterprise = &mut menu.enterprise;
    let old = (
        enterprise.available,
        enterprise.target,
        enterprise.members,
        enterprise.progress,
    );
    enterprise.available = observation
        .as_ref()
        .is_some_and(|snapshot| snapshot.ready && snapshot.world.is_some());
    enterprise.target = observation
        .as_ref()
        .and_then(|snapshot| snapshot.world)
        .is_some_and(|world| world.waypoint.is_some());
    enterprise.members = observation
        .as_ref()
        .map_or(0, |snapshot| snapshot.confirmed.len());
    let candidate = if enterprise.invalid {
        None
    } else if let Some(pending) = &enterprise.pending {
        if enterprise.retry.is_some_and(|at| now < at) {
            None
        } else {
            Some(pending.clone())
        }
    } else {
        observe(enterprise, observation.as_ref(), focused)
    };
    if let Some(candidate) = candidate {
        let added_completion = candidate.completed > enterprise.ledger.completed;
        if enterprise.save(candidate.clone()) {
            enterprise.pending = None;
            enterprise.retry = None;
            if added_completion {
                enterprise.reset_tracking();
                enterprise.progress = Progress::Idle;
                feedback(
                    menu,
                    "行动完成，收益和士气已正式入账。",
                    "Operation completed. Reserve and morale credited.",
                );
            } else {
                menu.revise();
            }
        } else {
            enterprise.pending = Some(candidate);
            enterprise.retry = Some(now + Duration::from_secs(2));
            enterprise.progress = Progress::SaveRetry;
            menu.revise();
        }
    } else if old
        != (
            enterprise.available,
            enterprise.target,
            enterprise.members,
            enterprise.progress,
        )
    {
        menu.revise();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use squad::{
        OperationObservation, OperationSnapshot, TransportPhase, TransportRide, TransportSnapshot,
    };

    #[test]
    fn retired_enterprise_has_no_ledger_path_or_writable_state() {
        crate::menu_keys::with_test_squad_disabled(true, || {
            let ledger = Enterprise::load();
            assert!(ledger.path.is_none());
            assert!(!ledger.writable());
            assert!(ledger.pending.is_none());
        });
    }

    fn enterprise(kind: usize) -> Enterprise {
        Enterprise {
            ledger: Ledger {
                mode: 1,
                kind,
                ..Ledger::default()
            },
            path: Some(PathBuf::from("test-only")),
            invalid: false,
            pending: None,
            retry: None,
            previous: None,
            escort_start: None,
            escort_proof: None,
            progress: Progress::Idle,
            available: true,
            members: 2,
            target: true,
        }
    }

    fn observation(
        tick: u64,
        minute: u16,
        position: (f32, f32),
        phase: TransportPhase,
    ) -> OperationSnapshot {
        OperationSnapshot {
            session: 1,
            tick,
            ready: true,
            confirmed: vec![8, 3],
            transport: Some(TransportSnapshot {
                phase,
                destination: true,
            }),
            ride: None,
            world: Some(OperationObservation {
                minute,
                position,
                waypoint: Some((100.0, 200.0)),
            }),
        }
    }

    fn start(enterprise: &mut Enterprise, snapshot: &OperationSnapshot) {
        let plan = enterprise.operation_plan(snapshot).unwrap();
        if plan.kind == 1 {
            enterprise.escort_start = Some((snapshot.session, snapshot.tick));
        }
        assert!(enterprise.ledger.append(Event::Start(plan)));
    }

    #[test]
    fn timed_jobs_use_clock_target_and_assigned_members() {
        let mut enterprise = enterprise(0);
        let mut snapshot = observation(100, 1438, (0.0, 0.0), TransportPhase::None);
        start(&mut enterprise, &snapshot);
        let plan = &enterprise.ledger.active.as_ref().unwrap().plan;
        assert_eq!(plan.members, vec![3, 8]);
        assert_eq!(plan.target, (100, 200));
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
        assert_eq!(enterprise.progress, Progress::Travel);
        snapshot.world.as_mut().unwrap().position = (100.0, 200.0);
        enterprise.ledger = observe(&mut enterprise, Some(&snapshot), true).unwrap();
        assert_eq!(enterprise.ledger.active.as_ref().unwrap().elapsed, 0);
        snapshot.tick += 500;
        snapshot.world.as_mut().unwrap().minute = 3;
        enterprise.ledger = observe(&mut enterprise, Some(&snapshot), true).unwrap();
        assert_eq!(enterprise.ledger.active.as_ref().unwrap().elapsed, 5);
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
        snapshot.confirmed.remove(0);
        snapshot.tick += 500;
        snapshot.world.as_mut().unwrap().minute += 20;
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
        assert_eq!(enterprise.progress, Progress::CrewMissing);
        snapshot.confirmed.push(8);
        snapshot.tick += 500;
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
        for _ in 0..8 {
            snapshot.tick += 500;
            snapshot.world.as_mut().unwrap().minute += 5;
            if let Some(ledger) = observe(&mut enterprise, Some(&snapshot), true) {
                enterprise.ledger = ledger;
            }
        }
        assert_eq!(enterprise.ledger.balance, 2000);
        assert_eq!(enterprise.ledger.completed, 1);
        assert_eq!(enterprise.ledger.morale, 81);
        assert!(enterprise.ledger.active.is_none());
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
    }

    #[test]
    fn escort_rejects_old_arrivals_wrong_destination_and_missing_members() {
        let mut enterprise = enterprise(1);
        let mut snapshot = observation(100, 0, (100.0, 200.0), TransportPhase::Reached);
        start(&mut enterprise, &snapshot);
        snapshot.ride = Some(TransportRide {
            id: 1,
            started: 50,
            target: (100.0, 200.0),
        });
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
        snapshot.tick = 200;
        snapshot.transport.as_mut().unwrap().phase = TransportPhase::Riding;
        snapshot.ride = None; // 旧版组件只发布五字段回执。
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
        snapshot.ride = Some(TransportRide {
            id: 2,
            started: 150,
            target: (120.0, 200.0),
        });
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
        snapshot.tick = 300;
        snapshot.transport.as_mut().unwrap().phase = TransportPhase::Reached;
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
        // 行程身份必须连续，不能用另一次同目标的接送到达回执结算。
        snapshot.tick = 400;
        snapshot.transport.as_mut().unwrap().phase = TransportPhase::Riding;
        snapshot.ride = Some(TransportRide {
            id: 3,
            started: 350,
            target: (100.0, 200.0),
        });
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
        snapshot.tick = 500;
        snapshot.transport.as_mut().unwrap().phase = TransportPhase::Reached;
        snapshot.ride = Some(TransportRide {
            id: 4,
            started: 450,
            target: (100.0, 200.0),
        });
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
        snapshot.session = 2;
        snapshot.tick = 600;
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
        snapshot.transport.as_mut().unwrap().phase = TransportPhase::Boarded;
        snapshot.tick = 700;
        snapshot.ride = Some(TransportRide {
            id: 1,
            started: 650,
            target: (100.0, 200.0),
        });
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
        snapshot.tick = 800;
        snapshot.transport.as_mut().unwrap().phase = TransportPhase::Reached;
        snapshot.confirmed.clear();
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
        snapshot.confirmed = vec![3, 8];
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
        snapshot.tick = 900;
        snapshot.transport.as_mut().unwrap().phase = TransportPhase::Riding;
        snapshot.ride = Some(TransportRide {
            id: 2,
            started: 850,
            target: (100.0, 200.0),
        });
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
        snapshot.tick = 1000;
        snapshot.transport.as_mut().unwrap().phase = TransportPhase::Reached;
        snapshot.world.as_mut().unwrap().position = (150.0, 200.0);
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
        // 正确的新行程，观察真实行驶后再看到同一行程到达指定目标。
        snapshot.tick = 1100;
        snapshot.transport.as_mut().unwrap().phase = TransportPhase::Riding;
        snapshot.ride = Some(TransportRide {
            id: 3,
            started: 1050,
            target: (100.0, 200.0),
        });
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
        snapshot.tick = 1200;
        snapshot.world.as_mut().unwrap().position = (100.0, 200.0);
        snapshot.transport.as_mut().unwrap().phase = TransportPhase::Reached;
        snapshot.ready = false;
        assert!(observe(&mut enterprise, Some(&snapshot), true).is_none());
        snapshot.tick = 1300;
        snapshot.ready = true;
        enterprise.ledger = observe(&mut enterprise, Some(&snapshot), true).unwrap();
        assert_eq!(enterprise.ledger.balance, 2000);
        assert_eq!(enterprise.ledger.completed, 1);
    }

    #[test]
    fn ledger_survives_progress_reload_investment_and_rejects_repeat_settlement() {
        let mut enterprise = enterprise(3);
        let mut snapshot = observation(100, 20, (100.0, 200.0), TransportPhase::None);
        snapshot.confirmed.pop();
        assert!(enterprise.operation_plan(&snapshot).is_none());
        snapshot.confirmed.push(3);
        start(&mut enterprise, &snapshot);
        let mut ledger = enterprise.ledger;
        ledger.active.as_mut().unwrap().elapsed = 10;
        ledger.active.as_mut().unwrap().visited = true;
        let mut resumed = Ledger::decode(&ledger.encode()).unwrap();
        assert_eq!(resumed, ledger);
        assert!(resumed.append(Event::Finish(1, Outcome::Complete)));
        assert!(!resumed.append(Event::Finish(1, Outcome::Complete)));
        assert!(resumed.append(Event::Invest(0)));
        assert!(resumed.append(Event::Invest(1)));
        assert!(resumed.append(Event::Invest(2)));
        assert_eq!(resumed.balance, 2_000);
        assert_eq!(resumed.levels, [1, 1, 1]);
        assert_eq!(Ledger::decode(&resumed.encode()), Some(resumed.clone()));
        assert!(terms(3, 2_000, resumed.levels).0 < terms(3, 2_000, [0; 3]).0);
        assert!(terms(3, 2_000, resumed.levels).1 > terms(3, 2_000, [0; 3]).1);
        assert!(Ledger::decode(&(resumed.encode() + "finish 1 complete\n")).is_none());
        assert!(Ledger::decode("enterprise=1\nmode=1\nkind=0\ninvest 0\n").is_none());
    }

    #[test]
    fn independent_file_atomic_replace_and_stale_writer() {
        let root =
            std::env::temp_dir().join(format!("mandymenu-enterprise-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let path = root.join("ledger.txt");
        let initial = load_ledger(&path).unwrap();
        let mut modified = initial.clone();
        modified.mode = 1;
        store_ledger(&path, &initial, &modified).unwrap();
        assert_eq!(load_ledger(&path).unwrap(), modified);
        assert!(store_ledger(&path, &initial, &modified).is_err());
        let mut second = modified.clone();
        second.kind = 2;
        store_ledger(&path, &modified, &second).unwrap();
        assert_eq!(load_ledger(&path).unwrap(), second);
        // 测试目录只包含本测试创建的独立账本与事务锁。
        fs::remove_file(&path).unwrap();
        fs::remove_file(path.with_extension("lock")).unwrap();
        fs::remove_dir(&root).unwrap();
    }

    #[test]
    fn game_clock_rejects_duplicates_rewinds_and_session_changes() {
        let sample = ClockSample {
            session: 1,
            tick: 100,
            minute: 1438,
        };
        assert_eq!(observed_delta(Some(sample), sample), 0);
        assert_eq!(
            observed_delta(
                Some(sample),
                ClockSample {
                    tick: 600,
                    minute: 3,
                    ..sample
                }
            ),
            5
        );
        assert_eq!(
            observed_delta(
                Some(sample),
                ClockSample {
                    tick: 600,
                    minute: 20,
                    ..sample
                }
            ),
            0
        );
        assert_eq!(
            observed_delta(
                Some(sample),
                ClockSample {
                    tick: 600,
                    minute: 1425,
                    ..sample
                }
            ),
            0
        );
        assert_eq!(
            observed_delta(
                Some(sample),
                ClockSample {
                    session: 2,
                    tick: 600,
                    minute: 5
                }
            ),
            0
        );
        assert_eq!(
            observed_delta(
                Some(sample),
                ClockSample {
                    tick: 9_000,
                    minute: 25,
                    ..sample
                }
            ),
            0
        );
    }
}
