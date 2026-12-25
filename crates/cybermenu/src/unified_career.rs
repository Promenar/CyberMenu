//! 职业状态使用现有警察身份、零通缉和同案原生观察回执。
use super::{ActionResult, Entry, Feature, Menu, Row, State, police, trainer};
use police::Identity;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const MAX_RECORDS: usize = 8192;
const POLICY_TIMEOUT: Duration = Duration::from_secs(12);
const STATIONS_ZH: &[&str] = &[
    "Vice Beach 分局",
    "Leonida Keys 警长办公室",
    "Port Gellhorn 警局",
    "Leonida 高速巡警",
];
const STATIONS_EN: &[&str] = &[
    "Vice Beach Police",
    "Leonida Keys Sheriff",
    "Port Gellhorn Police",
    "Leonida Highway Patrol",
];
const TYPES_ZH: &[&str] = &[
    "枪击求援 · 10-99",
    "盗车追捕 · 10-80",
    "暴力袭击 · 10-31",
    "肇事逃逸 · 10-50",
    "通缉嫌犯 · 10-29",
];
const TYPES_EN: &[&str] = &[
    "Shots fired · 10-99",
    "Stolen vehicle · 10-80",
    "Assault · 10-31",
    "Hit and run · 10-50",
    "Wanted suspect · 10-29",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct CaseKey {
    pub session: u64,
    pub token: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum CasePhase {
    Active,
    Suspended,
    Resolved,
    Closed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Incident {
    pub key: CaseKey,
    pub phase: CasePhase,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct AcceptedCase {
    key: CaseKey,
    station: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Profile {
    name: String,
    station: usize,
    callout_type: usize,
    auto_calls: bool,
    records: Vec<AcceptedCase>,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            name: "Officer 001".to_owned(),
            station: 0,
            callout_type: 2,
            auto_calls: false,
            records: Vec::new(),
        }
    }
}
impl Profile {
    fn record(&mut self, accepted: AcceptedCase, observed: Incident) -> bool {
        if accepted.key != observed.key
            || observed.phase != CasePhase::Resolved
            || self.records.len() >= MAX_RECORDS
            || self.records.iter().any(|record| record.key == accepted.key)
        {
            return false;
        }
        self.records.push(accepted);
        true
    }

    fn score(&self) -> usize {
        self.records.len() * 10
    }

    fn encode(&self) -> String {
        let mut text = format!(
            "version=1\nname={}\nstation={}\ncallout_type={}\nauto_calls={}\n",
            self.name,
            self.station,
            self.callout_type,
            u8::from(self.auto_calls)
        );
        for record in &self.records {
            use std::fmt::Write as _;
            let _ = writeln!(
                text,
                "resolved={}:{}:{}",
                record.key.session, record.key.token, record.station
            );
        }
        text
    }

    fn decode(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        if lines.next()? != "version=1" {
            return None;
        }
        let name = lines.next()?.strip_prefix("name=")?.to_owned();
        if name.is_empty() || name.len() > 80 || name.chars().any(char::is_control) {
            return None;
        }
        let station = lines
            .next()?
            .strip_prefix("station=")?
            .parse::<usize>()
            .ok()?;
        let callout_type = lines
            .next()?
            .strip_prefix("callout_type=")?
            .parse::<usize>()
            .ok()?;
        if station >= STATIONS_ZH.len() || callout_type >= TYPES_ZH.len() {
            return None;
        }
        let auto_calls = match lines.next()? {
            "auto_calls=0" => false,
            "auto_calls=1" => true,
            _ => return None,
        };
        let mut profile = Self {
            name,
            station,
            callout_type,
            auto_calls,
            records: Vec::new(),
        };
        for line in lines {
            let mut fields = line.strip_prefix("resolved=")?.split(':');
            let session = fields.next()?.parse::<u64>().ok()?;
            let token = fields.next()?.parse::<u64>().ok()?;
            let station = fields.next()?.parse::<usize>().ok()?;
            if fields.next().is_some() || token == 0 || station >= STATIONS_ZH.len() {
                return None;
            }
            let key = CaseKey { session, token };
            if !profile.record(
                AcceptedCase { key, station },
                Incident {
                    key,
                    phase: CasePhase::Resolved,
                },
            ) {
                return None;
            }
        }
        Some(profile)
    }
}

fn profile_path() -> Option<PathBuf> {
    std::env::var_os("VICTORY_SPAWN_DATA")
        .map(|folder| Path::new(&folder).join("police-career-v1.txt"))
}

fn write_profile(path: &Path, profile: &Profile) -> std::io::Result<()> {
    let temp = path.with_file_name(format!("police-career-v1-{}.tmp", std::process::id()));
    fs::write(&temp, profile.encode()).and_then(|()| fs::rename(&temp, path))
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum Duty {
    #[default]
    Off,
    Identity,
    Policy,
    On,
    Leaving,
    RestoreRetry,
    Interrupted,
}

pub(super) struct Career {
    profile: Profile,
    path: Option<PathBuf>,
    storage_invalid: bool,
    duty: Duty,
    base: usize,
    owns_identity: bool,
    zero: bool,
    confirmed: bool,
    changed_at: Option<Instant>,
    offered: Option<CaseKey>,
    accepted: Option<AcceptedCase>,
    pending_record: Option<(AcceptedCase, Incident)>,
    requesting: bool,
    last_completed: Option<CaseKey>,
}

impl Career {
    pub(super) fn load() -> Self {
        let path = profile_path();
        let (profile, storage_invalid) = match path.as_ref().map(fs::read_to_string) {
            Some(Ok(text)) => match Profile::decode(&text) {
                Some(decoded) => (decoded, false),
                None => (Profile::default(), true),
            },
            Some(Err(error)) if error.kind() == std::io::ErrorKind::NotFound => {
                (Profile::default(), false)
            }
            _ => (Profile::default(), true),
        };
        Self {
            profile,
            path,
            storage_invalid,
            duty: Duty::Off,
            base: 0,
            owns_identity: false,
            zero: false,
            confirmed: false,
            changed_at: None,
            offered: None,
            accepted: None,
            pending_record: None,
            requesting: false,
            last_completed: None,
        }
    }

    pub(super) fn identity_locked(&self) -> bool {
        self.duty != Duty::Off
    }

    fn writable(&self) -> bool {
        !self.storage_invalid && self.path.is_some()
    }

    fn save(&mut self, candidate: Profile) -> bool {
        if self.storage_invalid {
            return false;
        }
        let Some(path) = &self.path else {
            return false;
        };
        if let Err(error) = write_profile(path, &candidate) {
            tracing::warn!(%error, "mandymenu: police career profile could not be saved");
            return false;
        }
        self.profile = candidate;
        true
    }

    fn set_duty(&mut self, duty: Duty, now: Instant) {
        self.duty = duty;
        self.changed_at = Some(now);
        self.confirmed = false;
    }

    fn leave(&mut self, now: Instant) {
        self.zero = false;
        self.set_duty(Duty::Leaving, now);
        self.offered = None;
        self.accepted = None;
        self.requesting = false;
    }

    fn reset_duty(&mut self, now: Instant) {
        self.owns_identity = false;
        self.zero = false;
        self.set_duty(Duty::Off, now);
    }

    fn save_resolution(&mut self) -> bool {
        let Some((accepted, observed)) = self.pending_record else {
            return false;
        };
        let mut candidate = self.profile.clone();
        if !candidate.record(accepted, observed) || !self.save(candidate) {
            return false;
        }
        self.pending_record = None;
        self.last_completed = Some(accepted.key);
        true
    }
}

pub(super) fn supported(id: &str) -> bool {
    matches!(
        id,
        "duty"
            | "station"
            | "career_profile"
            | "auto_calls"
            | "callout_type"
            | "callout_request"
            | "callout_accept"
            | "callout_complete"
            | "officer_loadout"
    )
}

pub(super) fn hold_zero(career: &Career) -> bool {
    career.zero
}

pub(super) fn choices(id: &str, english: bool) -> Option<&'static [&'static str]> {
    match id {
        "station" => Some(if english { STATIONS_EN } else { STATIONS_ZH }),
        "callout_type" => Some(if english { TYPES_EN } else { TYPES_ZH }),
        _ => None,
    }
}

pub(super) fn current_choice(career: &Career, id: &str) -> Option<usize> {
    match id {
        "station" => Some(career.profile.station),
        "callout_type" => Some(career.profile.callout_type),
        _ => None,
    }
}

fn policy_applied(menu: &Menu) -> bool {
    menu.gameplay.available(Feature::NeverWanted)
        && menu.settings.never_wanted == (menu.prefs.switches.wanted || hold_zero(&menu.career))
        && menu.gameplay.setting_status(Feature::NeverWanted) == ActionResult::Applied
}

fn feedback(menu: &mut Menu, zh: &str, en: &str) {
    menu.revise();
    menu.notice(zh, en);
}

fn toggle_duty(state: &mut State, base: usize, now: Instant) {
    let Some(snapshot) = police::career_snapshot(base, now) else {
        if matches!(state.v3.career.duty, Duty::Identity | Duty::Policy | Duty::On) {
            state.v3.career.leave(now);
            feedback(&mut state.v3, "停止值勤，等待原生恢复确认。", "Ending duty and awaiting native restoration.");
            return;
        }
        feedback(
            &mut state.v3,
            "请在可操控角色时开始或结束值勤。",
            "Start or end duty when the character is controllable.",
        );
        return;
    };
    match state.v3.career.duty {
        Duty::Off => {
            if !state.v3.gameplay.available(Feature::NeverWanted)
                || snapshot.identity_queued
                || !state.v3.focused
            {
                feedback(
                    &mut state.v3,
                    "需等待身份和零通缉能力可用。",
                    "Wait until identity and zero-wanted controls are available.",
                );
                return;
            }
            if snapshot.identity_verified && snapshot.identity == Identity::Officer {
                let career = &mut state.v3.career;
                career.base = base;
                career.owns_identity = false;
                career.zero = true;
                career.set_duty(Duty::Policy, now);
            } else if matches!(
                snapshot.identity,
                Identity::Original
                    | Identity::Unavailable
                    | Identity::Changed
                    | Identity::AlreadyOfficer
                    | Identity::InheritedOnly
            ) {
                if !police::career_identity_request(state, base, snapshot.identity) {
                    return;
                }
                let career = &mut state.v3.career;
                career.base = base;
                career.owns_identity = true;
                career.set_duty(Duty::Identity, now);
            } else {
                feedback(
                    &mut state.v3,
                    "身份暂未核实，请先处理原身份恢复。",
                    "Identity is unverified. Finish restoring it first.",
                );
                return;
            }
            let career = &mut state.v3.career;
            if career.writable() && career.path.as_ref().is_some_and(|path| !path.exists()) {
                let _ = career.save(career.profile.clone());
            }
            feedback(
                &mut state.v3,
                "正在确认警员身份和零通缉。",
                "Verifying police identity and zero wanted level.",
            );
        }
        Duty::Identity | Duty::Policy | Duty::On => {
            if state.v3.career.owns_identity && snapshot.identity_queued {
                police::career_cancel_identity_request(state, base);
            }
            state.v3.career.leave(now);
            feedback(
                &mut state.v3,
                "停止值勤，正在恢复值勤前状态。",
                "Ending duty and restoring the previous state.",
            );
        }
        Duty::RestoreRetry if state.v3.career.base == base => {
            state.v3.career.set_duty(Duty::Leaving, now);
            if state.v3.career.owns_identity && snapshot.identity == Identity::RestoreRetry {
                let _ = police::career_identity_request(state, base, Identity::RestoreRetry);
            }
            feedback(&mut state.v3, "正在重试恢复。", "Retrying restoration.");
        }
        Duty::Interrupted
            if policy_applied(&state.v3)
                && !snapshot.identity_queued
                && !matches!(
                    snapshot.identity,
                    Identity::Officer
                        | Identity::Preparing
                        | Identity::Restoring
                        | Identity::RestoreRetry
                ) =>
        {
            state.v3.career.reset_duty(now);
            feedback(
                &mut state.v3,
                "已结束本次值勤，原身份恢复未获确认。",
                "Duty session ended. Original identity restoration was unverified.",
            );
        }
        Duty::Leaving | Duty::Interrupted | Duty::RestoreRetry => {
            feedback(
                &mut state.v3,
                "恢复等待原生确认。",
                "Restoration is awaiting native verification.",
            );
        }
    }
}

fn tick_duty(
    state: &mut State,
    base: usize,
    focused: bool,
    now: Instant,
    policy: bool,
    snapshot: &police::CareerSnapshot,
) {
    let career = &mut state.v3.career;
    let identity = snapshot.identity;
    let identity_verified = snapshot.identity_verified && identity == Identity::Officer;
    let old_confirmation = career.confirmed;
    let timed_out = career
        .changed_at
        .is_some_and(|at| now.saturating_duration_since(at) >= POLICY_TIMEOUT);
    match career.duty {
        Duty::Off | Duty::Interrupted => {}
        Duty::Identity => {
            if identity_verified && !snapshot.identity_queued {
                career.zero = true;
                career.set_duty(Duty::Policy, now);
                state.v3.revise();
            } else if !snapshot.identity_queued
                && !matches!(
                    identity,
                    Identity::Preparing | Identity::Officer | Identity::Restoring
                )
            {
                if identity == Identity::RestoreRetry {
                    career.set_duty(Duty::RestoreRetry, now);
                    feedback(
                        &mut state.v3,
                        "身份操作需要重试恢复。",
                        "Police identity requires a restoration retry.",
                    );
                } else {
                    career.reset_duty(now);
                    feedback(
                        &mut state.v3,
                        "身份或恢复条件未获确认，未开始值勤。",
                        "Identity or its restore path is unverified. Duty has not started.",
                    );
                }
            } else if timed_out {
                career.leave(now);
                feedback(
                    &mut state.v3,
                    "身份确认超时，正在恢复。",
                    "Identity verification timed out. Restoring.",
                );
            }
        }
        Duty::Policy => {
            if policy && identity_verified {
                career.set_duty(Duty::On, now);
                career.confirmed = true;
                feedback(
                    &mut state.v3,
                    "值勤已开始，警员身份及零通缉已回读确认。",
                    "On duty. Police identity and zero wanted level confirmed.",
                );
            } else if timed_out || !matches!(identity, Identity::Officer | Identity::Preparing) {
                career.leave(now);
                feedback(
                    &mut state.v3,
                    "值勤条件未获确认，正在恢复。",
                    "Duty requirements are unverified. Restoring.",
                );
            }
        }
        Duty::On => {
            career.confirmed = policy && identity_verified;
            if career.confirmed {
                career.changed_at = Some(now);
            }
            if !matches!(identity, Identity::Officer) {
                career.leave(now);
                feedback(
                    &mut state.v3,
                    "值勤确认已中断，正在恢复。",
                    "Duty verification was interrupted. Restoring.",
                );
            } else if old_confirmation != career.confirmed {
                state.v3.revise();
            }
        }
        Duty::Leaving | Duty::RestoreRetry => {
            let restoring = career.duty == Duty::Leaving;
            let identity_pending = career.owns_identity && (snapshot.identity_queued
                || matches!(identity, Identity::Officer | Identity::Preparing | Identity::Restoring));
            if identity_pending {
                if restoring && timed_out {
                    career.set_duty(Duty::RestoreRetry, now);
                    feedback(
                        &mut state.v3,
                        "原身份恢复等待超时，可手动重试。",
                        "Identity restoration timed out. Retry manually.",
                    );
                } else if restoring && !snapshot.identity_queued && identity == Identity::Officer && focused {
                    let _ = police::career_identity_request(state, base, Identity::Officer);
                }
                return;
            }
            if career.owns_identity {
                match identity {
                    Identity::RestoreRetry => {
                        if restoring {
                            career.set_duty(Duty::RestoreRetry, now);
                            feedback(
                                &mut state.v3,
                                "原身份恢复尚未确认，可重试。",
                                "Original identity restoration is unconfirmed. Retry available.",
                            );
                        }
                        return;
                    }
                    Identity::Changed | Identity::Unconfirmed => {
                        career.owns_identity = false;
                        career.set_duty(Duty::Interrupted, now);
                        feedback(
                            &mut state.v3,
                            "原角色已变化，身份恢复未确认。",
                            "Original character changed. Identity restoration is unverified.",
                        );
                        return;
                    }
                    _ => {
                        career.owns_identity = false;
                    }
                }
            }
            if policy {
                career.reset_duty(now);
                feedback(
                    &mut state.v3,
                    "值勤已结束，值勤前请求状态已恢复。",
                    "Duty ended and previous policy restored.",
                );
            } else if restoring && timed_out {
                career.set_duty(Duty::RestoreRetry, now);
                feedback(
                    &mut state.v3,
                    "零通缉状态的恢复尚未确认，可重试。",
                    "Restoring the wanted policy is unconfirmed. Retry available.",
                );
            }
        }
    }
}

pub(super) fn tick(state: &mut State, base: usize, focused: bool) {
    let now = Instant::now();
    if state.v3.career.identity_locked() && state.v3.career.base != base && base != 0 {
        let career = &mut state.v3.career;
        if career.duty != Duty::Interrupted {
            career.leave(now);
            career.set_duty(Duty::Interrupted, now);
            feedback(
                &mut state.v3,
                "游戏上下文改变，恢复原身份未确认。",
                "Game context changed. Original identity restoration is unverified.",
            );
        }
        return;
    }
    let Some(snapshot) = police::career_snapshot(base, now) else {
        let career = &mut state.v3.career;
        if career.duty == Duty::Leaving
            && career.changed_at.is_some_and(|at| now.saturating_duration_since(at) >= POLICY_TIMEOUT)
        {
            career.set_duty(Duty::RestoreRetry, now);
            feedback(
                &mut state.v3,
                "恢复等待超时，原生回读暂不可用，可手动重试。",
                "Restoration timed out without native verification. Retry manually.",
            );
            return;
        }
        if career.confirmed
            && career
                .changed_at
                .is_some_and(|at| now.saturating_duration_since(at) >= Duration::from_secs(2))
        {
            career.confirmed = false;
            state.v3.revise();
        }
        return;
    };
    let policy = policy_applied(&state.v3);
    tick_duty(state, base, focused, now, policy, &snapshot);
    let career = &mut state.v3.career;
    if !career.confirmed {
        return;
    }
    let incident = snapshot.incident;
    if let Some(accepted) = career.accepted {
        if let Some(observed) = incident {
            if observed.key == accepted.key && observed.phase == CasePhase::Resolved {
                career.pending_record = Some((accepted, observed));
                career.accepted = None;
                if career.save_resolution() {
                    feedback(
                        &mut state.v3,
                        "现场威胁已由原生回读确认解除，职业档案 +10 分。",
                        "Native scene resolution confirmed. Career record +10 points.",
                    );
                } else {
                    feedback(
                        &mut state.v3,
                        "现场已确认解除，档案保存失败，可重试完成案件。",
                        "Scene resolution confirmed. Retry completing the case to save the record.",
                    );
                }
            } else if observed.key != accepted.key || observed.phase == CasePhase::Closed {
                career.accepted = None;
                feedback(
                    &mut state.v3,
                    "原案件已结束或更换，未确认威胁解除，不记分。",
                    "Original case ended or changed without verified scene resolution. No points awarded.",
                );
            }
        }
        return;
    }
    let active = incident.filter(|i| {
        i.phase == CasePhase::Active && !career.profile.records.iter().any(|r| r.key == i.key)
    });
    let offer_expired = career
        .offered
        .is_some_and(|key| active.is_none_or(|i| i.key != key));
    if offer_expired {
        career.offered = None;
    }
    if offer_expired {
        state.v3.revise();
    }
    let career = &mut state.v3.career;
    if career.pending_record.is_some() {
        return;
    }
    if (career.requesting || career.profile.auto_calls)
        && let Some(active) = active
    {
        if career.offered != Some(active.key) {
            career.offered = Some(active.key);
            career.requesting = false;
            feedback(
                &mut state.v3,
                "已收到当前原生警情，可接案追踪。",
                "Current native incident received. Accept to track it.",
            );
        }
    } else if career.requesting && !snapshot.requesting {
        career.requesting = false;
        feedback(
            &mut state.v3,
            "未收到新原生警情。需要有效攻击者及零通缉。",
            "No new native incident received. An eligible aggressor and zero wanted level are required.",
        );
    }
}

fn profile_text(menu: &Menu) -> String {
    if menu.career.storage_invalid {
        return menu.tr("职业档案数据不可读", "Career profile data unavailable").to_owned();
    }
    let profile = &menu.career.profile;
    let rank = match profile.records.len() {
        0..=4 => menu.tr("见习警员", "Probationary officer"),
        5..=19 => menu.tr("巡警", "Patrol officer"),
        20..=49 => menu.tr("资深警员", "Senior officer"),
        _ => menu.tr("警佐", "Sergeant"),
    };
    format!(
        "{} · {} · {} {} · {} +{}",
        profile.name,
        rank,
        menu.tr("已确认结案", "Verified cases"),
        profile.records.len(),
        menu.tr("声誉", "Reputation"),
        profile.score()
    )
}

pub(super) fn render(menu: &Menu, id: &str) -> Option<(Row, String)> {
    let career = &menu.career;
    let active = career.confirmed;
    let (name, value, detail, enabled, on) = match id {
        "duty" => {
            let (zh, en) = match career.duty {
                Duty::Off => ("未值勤", "Off duty"),
                Duty::Identity | Duty::Policy => ("正在确认", "Verifying"),
                Duty::On if active => ("值勤中", "On duty"),
                Duty::On => ("核对值勤状态", "Reverifying duty"),
                Duty::Leaving => ("正在恢复", "Restoring"),
                Duty::RestoreRetry => ("重试恢复", "Retry restoration"),
                Duty::Interrupted => ("原身份恢复未确认", "Identity restoration unverified"),
            };
            (menu.tr("开始值勤", "On duty"), menu.tr(zh, en).to_owned(),
                menu.tr("实际应用警察身份与零通缉，原身份由现有原生接口保存。结束时恢复原设置。", "Applies police identity and zero wanted level. Restores the previous identity and policy when duty ends.").to_owned(),
                career.duty != Duty::Leaving, active)
        }
        "station" | "callout_type" => {
            let index = current_choice(career, id)?;
            let name = if id == "station" { menu.tr("所属警局", "Department") } else { menu.tr("案件类型", "Callout preference") };
            let detail = if id == "station" {
                menu.tr("保存职业档案所属部门。原生警情的实际管辖范围由游戏确定，报到导航待适配。", "Saves the profile department. The game determines real dispatch jurisdiction. Station navigation is pending.")
            } else {
                menu.tr("保存案件类型偏好。当前只接收实际原生攻击者警情，其他类型的独立案件生成待适配。", "Saves a callout preference. Current native aggressor incidents are supported. Generating other case types is pending.")
            };
            (name, choices(id, menu.prefs.english)?[index].to_owned(), detail.to_owned(), career.writable(), false)
        }
        "career_profile" => {
            let detail = format!("{}\n{}", profile_text(menu), menu.tr("警告、罚单、拘留、定罪待适配。评分按同案原生确认解除每案 10 分。", "Warnings, citations, detentions and convictions are pending. Each native scene resolution awards 10 points."));
            let value = if career.storage_invalid { menu.tr("档案不可读", "Profile unavailable").to_owned() } else { format!("{} / {} +{}", career.profile.name, career.profile.records.len(), career.profile.score()) };
            (menu.tr("警衔与执勤记录", "Rank and service record"), value, detail, true, false)
        }
        "officer_loadout" => {
            let entry = Entry::Trainer("give_weapons_police");
            let native = trainer::render(menu, entry).map(|(row, _)| row);
            let enabled = active && native.as_ref().is_some_and(|row| row.enabled);
            let value = if active { native.map_or_else(|| menu.tr("暂不可用", "Unavailable").to_owned(), |row| row.value) } else { menu.tr("需要值勤", "On-duty only").to_owned() };
            (menu.tr("补给警用装备", "Police loadout"), value,
                menu.tr("发放游戏原生警员装备包，可能替换当前携带装备。护甲单独补给待适配。", "Grants the native police equipment set and may replace carried equipment. Separate armor resupply is pending.").to_owned(), enabled, false)
        }
        "auto_calls" => (menu.tr("自动接收职业警情", "Automatically receive cases"), if career.profile.auto_calls { menu.tr("开启", "On") } else { menu.tr("关闭", "Off") }.to_owned(),
            menu.tr("值勤中自动接收正在观察的原生攻击者警情，需要手动接案。独立随机事件待适配。", "Receive observed native aggressor incidents while on duty. Requires manual acceptance. Random callout generation is pending.").to_owned(), career.writable(), career.profile.auto_calls),
        "callout_request" => (menu.tr("请求新警情", "Request callout"), if career.requesting { menu.tr("等待原生回执", "Awaiting native receipt") } else if career.offered.is_some() { menu.tr("已收到警情", "Incident available") } else { menu.tr("请求", "Request") }.to_owned(),
            menu.tr("接收本案，或请求游戏处理当前攻击者。只有原生警情实际返回后才可接案。", "Receive an existing case or ask the game to respond to a current aggressor. A native incident receipt is required.").to_owned(), active && !police::direct_enabled() && !career.requesting && career.accepted.is_none() && career.pending_record.is_none(), false),
        "callout_accept" => (menu.tr("接受并追踪当前警情", "Accept and track incident"), if career.accepted.is_some() { menu.tr("正在追踪", "Tracking") } else { menu.tr("接案", "Accept") }.to_owned(),
            menu.tr("接收实际已观察到的原生警情。现有警情接口没有已核实的目的地坐标，地图导航待适配。", "Accept an observed native incident. The existing interface has no verified destination coordinates. Navigation is pending.").to_owned(), active && career.accepted.is_none() && career.offered.is_some() && career.writable() && career.pending_record.is_none(), false),
        "callout_complete" => (menu.tr("完成当前案件", "Complete callout"), if career.pending_record.is_some() { menu.tr("重试保存", "Retry save") } else if career.accepted.is_some() { menu.tr("等待现场确认", "Awaiting scene resolution") } else if career.last_completed.is_some() { menu.tr("上案已记分", "Last case recorded") } else { menu.tr("无接收案件", "No accepted case") }.to_owned(),
            menu.tr("只有同一已接收警情的原生连续安全回读确认结案才加分。失联或手动撤警不产生结案记录。", "Points require a native scene resolution for the same accepted incident. Lost observation and manual withdrawal do not count.").to_owned(), career.accepted.is_some() || career.pending_record.is_some() || career.last_completed.is_some(), false),
        _ => return None,
    };
    Some((
        Row {
            name: name.to_owned(),
            value,
            enabled,
            on,
        },
        detail,
    ))
}

pub(super) fn activate(state: &mut State, base: usize, id: &str, index: Option<usize>) -> bool {
    if !supported(id) {
        return false;
    }
    let now = Instant::now();
    if id == "duty" {
        toggle_duty(state, base, now);
        return true;
    }
    if id == "career_profile" {
        let text = profile_text(&state.v3);
        state.v3.notice(&text, &text);
        return true;
    }
    if matches!(id, "station" | "callout_type" | "auto_calls") {
        let career = &mut state.v3.career;
        let mut candidate = career.profile.clone();
        match id {
            "station" => {
                if let Some(index) = index.filter(|i| *i < STATIONS_ZH.len()) {
                    candidate.station = index;
                } else {
                    return true;
                }
            }
            "callout_type" => {
                if let Some(index) = index.filter(|i| *i < TYPES_ZH.len()) {
                    candidate.callout_type = index;
                } else {
                    return true;
                }
            }
            _ => {
                candidate.auto_calls = !candidate.auto_calls;
            }
        }
        if career.save(candidate) {
            state.v3.revise();
        } else {
            feedback(
                &mut state.v3,
                "职业档案不可写，请检查数据目录。",
                "Career profile cannot be saved. Check the data directory.",
            );
        }
        return true;
    }
    if id == "callout_complete" {
        let career = &mut state.v3.career;
        if career.pending_record.is_some() {
            if career.save_resolution() {
                feedback(
                    &mut state.v3,
                    "已保存原生确认的结案记录，+10 分。",
                    "Native resolution record saved. +10 points.",
                );
            } else {
                feedback(
                    &mut state.v3,
                    "职业档案仍未保存。",
                    "Career record remains unsaved.",
                );
            }
        } else if career.accepted.is_some() {
            feedback(
                &mut state.v3,
                "等待同案原生现场确认解除威胁。",
                "Awaiting native verification that the same scene is safe.",
            );
        } else if career.last_completed.is_some() {
            feedback(
                &mut state.v3,
                "上案已记入职业档案。",
                "The last case has been recorded.",
            );
        }
        return true;
    }
    if !state.v3.career.confirmed || !policy_applied(&state.v3) {
        return true;
    }
    let Some(snapshot) = police::career_snapshot(base, now) else {
        return true;
    };
    if !snapshot.identity_verified {
        return true;
    }
    if id == "officer_loadout" {
        let entry = Entry::Trainer("give_weapons_police");
        if trainer::handles(entry) {
            let _ = trainer::activate(state, entry);
        } else {
            feedback(&mut state.v3, "原生警员装备包不可用。", "The native police equipment set is unavailable.");
        }
        return true;
    }
    let active = snapshot.incident.filter(|i| i.phase == CasePhase::Active);
    let career = &mut state.v3.career;
    if career.accepted.is_some() || career.pending_record.is_some() {
        return true;
    }
    if id == "callout_accept" {
        if let Some(incident) = active.filter(|i| Some(i.key) == career.offered)
            && career.writable()
            && !career
                .profile
                .records
                .iter()
                .any(|record| record.key == incident.key)
        {
            career.accepted = Some(AcceptedCase {
                key: incident.key,
                station: career.profile.station,
            });
            career.offered = None;
            feedback(
                &mut state.v3,
                "已接收并追踪当前原生警情。",
                "Current native incident accepted and tracked.",
            );
        }
    } else if let Some(incident) = active {
        career.offered = Some(incident.key);
        career.requesting = false;
        feedback(
            &mut state.v3,
            "已收到当前实际原生警情。",
            "Current native incident received.",
        );
    } else if police::career_request_incident(state, base) {
        state.v3.career.requesting = true;
        feedback(
            &mut state.v3,
            "正在请求当前攻击者原生警情。",
            "Requesting a native incident for the current aggressor.",
        );
    } else {
        feedback(
            &mut state.v3,
            "当前无法请求新原生警情，请等候或检查游戏状态。",
            "Unable to request a new native incident. Wait or check game state.",
        );
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn awards_only_one_native_resolution_for_the_accepted_case() {
        let key = CaseKey {
            session: 3,
            token: 42,
        };
        let accepted = AcceptedCase { key, station: 2 };
        let mut profile = Profile::default();
        for phase in [CasePhase::Active, CasePhase::Suspended, CasePhase::Closed] {
            assert!(!profile.record(accepted, Incident { key, phase }));
        }
        assert!(!profile.record(
            accepted,
            Incident {
                key: CaseKey {
                    session: 3,
                    token: 43
                },
                phase: CasePhase::Resolved
            }
        ));
        assert!(profile.record(
            accepted,
            Incident {
                key,
                phase: CasePhase::Resolved
            }
        ));
        assert!(!profile.record(
            accepted,
            Incident {
                key,
                phase: CasePhase::Resolved
            }
        ));
        assert_eq!(profile.records.len(), 1);
        assert_eq!(profile.score(), 10);
    }

    #[test]
    fn profile_round_trip_keeps_named_department_and_case_preference() {
        let mut profile = Profile {
            name: "巡警 07".into(),
            station: 3,
            callout_type: 4,
            auto_calls: true,
            ..Profile::default()
        };
        let key = CaseKey {
            session: 123,
            token: 456,
        };
        assert!(profile.record(
            AcceptedCase { key, station: 1 },
            Incident {
                key,
                phase: CasePhase::Resolved
            }
        ));
        let saved = profile.encode();
        assert_eq!(Profile::decode(&saved), Some(profile));
        assert!(Profile::decode(&(saved.clone() + "resolved=123:456:1\n")).is_none());
        assert!(Profile::decode(&saved.replace("station=3", "station=9")).is_none());
    }

    #[test]
    fn existing_profile_is_replaced_and_reread() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let folder = std::env::temp_dir().join(format!("victory-career-{}-{unique}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        let path = folder.join("police-career-v1.txt");
        let first = Profile::default();
        let next = Profile { station: 3, auto_calls: true, ..first.clone() };
        write_profile(&path, &first).unwrap();
        write_profile(&path, &next).unwrap();
        assert_eq!(Profile::decode(&fs::read_to_string(&path).unwrap()), Some(next));
        fs::remove_file(path).unwrap();
        fs::remove_dir(folder).unwrap();
    }

    #[test]
    fn duty_requires_both_readbacks_and_restores_an_existing_identity_untouched() {
        let mut state = super::super::v34_layout_tests::test_state(super::super::Screen::Player, Vec::new());
        let now = Instant::now();
        state.v3.career.set_duty(Duty::Identity, now);
        let mut snapshot = police::CareerSnapshot {
            identity: Identity::Officer,
            identity_queued: false,
            identity_verified: false,
            incident: None,
            requesting: false,
        };
        tick_duty(&mut state, 1, false, now, true, &snapshot);
        assert_eq!(state.v3.career.duty, Duty::Identity);
        assert!(!hold_zero(&state.v3.career));
        snapshot.identity_verified = true;
        tick_duty(&mut state, 1, false, now, false, &snapshot);
        assert_eq!(state.v3.career.duty, Duty::Policy);
        assert!(hold_zero(&state.v3.career));
        tick_duty(&mut state, 1, false, now, false, &snapshot);
        assert!(!state.v3.career.confirmed);
        tick_duty(&mut state, 1, false, now, true, &snapshot);
        assert!(state.v3.career.confirmed);
        let paused = now + Duration::from_secs(30);
        snapshot.identity_verified = false;
        tick_duty(&mut state, 1, false, paused, false, &snapshot);
        assert_eq!(state.v3.career.duty, Duty::On);
        assert!(!state.v3.career.confirmed);
        assert!(hold_zero(&state.v3.career));
        snapshot.identity_verified = true;
        tick_duty(&mut state, 1, false, paused, true, &snapshot);
        assert!(state.v3.career.confirmed);
        state.v3.career.leave(now);
        assert!(!hold_zero(&state.v3.career));
        tick_duty(&mut state, 1, false, now, false, &snapshot);
        assert_eq!(state.v3.career.duty, Duty::Leaving);
        tick_duty(&mut state, 1, false, now, true, &snapshot);
        assert_eq!(state.v3.career.duty, Duty::Off);
        assert!(!state.v3.career.identity_locked());
    }

    #[test]
    fn owned_identity_restore_is_retained_until_observed() {
        let mut state = super::super::v34_layout_tests::test_state(super::super::Screen::Player, Vec::new());
        let now = Instant::now();
        state.v3.career.owns_identity = true;
        state.v3.career.leave(now);
        let mut snapshot = police::CareerSnapshot {
            identity: Identity::Restoring,
            identity_queued: false,
            identity_verified: false,
            incident: None,
            requesting: false,
        };
        tick_duty(&mut state, 1, false, now, true, &snapshot);
        assert!(state.v3.career.identity_locked());
        snapshot.identity = Identity::RestoreRetry;
        tick_duty(&mut state, 1, false, now, true, &snapshot);
        assert_eq!(state.v3.career.duty, Duty::RestoreRetry);
        assert!(state.v3.career.owns_identity);
        state.v3.career.set_duty(Duty::Leaving, now);
        snapshot.identity = Identity::Original;
        tick_duty(&mut state, 1, false, now, true, &snapshot);
        assert!(!state.v3.career.identity_locked());
        assert!(!state.v3.career.owns_identity);
    }

    #[test]
    fn leaving_has_a_deadline_for_each_unconfirmed_identity_state() {
        let now = Instant::now();
        for (identity, queued) in [
            (Identity::Original, true),
            (Identity::Officer, false),
            (Identity::Preparing, false),
            (Identity::Restoring, false),
        ] {
            let mut state = super::super::v34_layout_tests::test_state(super::super::Screen::Player, Vec::new());
            state.v3.career.owns_identity = true;
            state.v3.career.leave(now);
            let mut snapshot = police::CareerSnapshot {
                identity, identity_queued: queued, identity_verified: false, incident: None, requesting: false,
            };
            tick_duty(&mut state, 1, false, now + POLICY_TIMEOUT, true, &snapshot);
            assert_eq!(state.v3.career.duty, Duty::RestoreRetry, "{identity:?}, queued={queued}");
            assert!(state.v3.career.owns_identity);
            tick_duty(&mut state, 1, false, now + POLICY_TIMEOUT * 2, true, &snapshot);
            assert_eq!(state.v3.career.duty, Duty::RestoreRetry);
            let retry_at = now + POLICY_TIMEOUT * 2;
            state.v3.career.set_duty(Duty::Leaving, retry_at);
            tick_duty(&mut state, 1, false, retry_at + POLICY_TIMEOUT / 2, true, &snapshot);
            assert_eq!(state.v3.career.duty, Duty::Leaving);
            tick_duty(&mut state, 1, false, retry_at + POLICY_TIMEOUT, true, &snapshot);
            assert_eq!(state.v3.career.duty, Duty::RestoreRetry);
            snapshot.identity = Identity::Original;
            snapshot.identity_queued = false;
            tick_duty(&mut state, 1, false, retry_at + POLICY_TIMEOUT, true, &snapshot);
            assert_eq!(state.v3.career.duty, Duty::Off);
        }
    }

    #[test]
    fn leaving_deadline_also_expires_without_a_native_snapshot() {
        let mut state = super::super::v34_layout_tests::test_state(super::super::Screen::Player, Vec::new());
        state.v3.career.base = 0;
        state.v3.career.owns_identity = true;
        state.v3.career.leave(Instant::now() - POLICY_TIMEOUT);
        tick(&mut state, 0, false);
        assert_eq!(state.v3.career.duty, Duty::RestoreRetry);
        assert!(state.v3.career.owns_identity);
    }
}
