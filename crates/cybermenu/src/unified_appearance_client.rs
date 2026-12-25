//! 统一外观菜单与 VIper 当前角色外观扩展的本地数据协议。
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const RECORD_LIMIT: usize = 512;
const CURRENT_LIMIT: usize = 32 * 1024;
const PRESET_LIMIT: usize = 3 * 1024 * 1024;
const FAVORITE_LIMIT: usize = 256 * 1024;
const CATALOG_LIMIT: usize = 4 * 1024 * 1024;
const MAX_CATALOG_ITEMS: usize = 16384;
const MAX_ITEMS: usize = 512;
const MAX_PRESETS: usize = 256;
const MAX_FAVORITES: usize = 2048;
const MAX_NAME_BYTES: usize = 80;
const READY_MAX_AGE: Duration = Duration::from_secs(2);
const START_WAIT: Duration = Duration::from_secs(10);
const FAST_TIMEOUT: Duration = Duration::from_secs(5);
const APPLY_TIMEOUT: Duration = Duration::from_secs(30);
const REQUEST_LIFETIME_MS: u64 = 2000;
const PRESET_REFRESH: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Disabled, Checking, Ready, NoPlayer, Busy, Pending, Completed, Expired, Empty,
    NotFound, ModelMismatch, ActorChanged, NoRestore, Invalid, Unavailable,
    ApplyFailed, IoError, Unconfirmed, PartChanged, PartRejected,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Read, Save(String), Apply(u64), Restore, Rename(u64, String),
    FavoritePart(u64, Part), UnfavoritePart(u64, Part), ApplyPart(u64, Part),
    RemovePart(u64, Part), SetVariant(u64, Part, u32),
    ReadCatalog, PreviewPart(u64, Part), KeepPreview, CancelPreview,
    FavoriteCatalogPart(u64, Part),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part { pub hash: u32, pub variant: u32 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Favorite { pub model: u64, pub part: Part }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogSource { Current, Favorite, ModelAsset, SameModelCache }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogItem {
    pub part: Part,
    pub category: String,
    pub name: String,
    pub source: CatalogSource,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogSnapshot {
    pub model: u64,
    pub items: Vec<CatalogItem>,
    epoch: u64,
}

impl CatalogSnapshot {
    pub fn epoch(&self) -> u64 { self.epoch }
}

#[cfg(test)]
impl CatalogSnapshot {
    pub fn fixture(model: u64, items: Vec<CatalogItem>) -> Self {
        Self { model, items, epoch: 1 }
    }
}

impl Action {
    fn encode(&self) -> Result<String, Status> {
        match self {
            Self::Read => Ok("read".to_owned()),
            Self::Save(name) if valid_name(name) => Ok(format!("save\tname={}", encode_name(name))),
            Self::Apply(id) if *id != 0 => Ok(format!("apply\tpreset={id}")),
            Self::Restore => Ok("restore".to_owned()),
            Self::Rename(id, name) if *id != 0 && valid_name(name) => {
                Ok(format!("rename\tpreset={id}\tname={}", encode_name(name)))
            }
            Self::FavoritePart(model, part) => encode_part("favorite_part", *model, *part),
            Self::UnfavoritePart(model, part) => encode_part("unfavorite_part", *model, *part),
            Self::ApplyPart(model, part) => encode_part("apply_part", *model, *part),
            Self::RemovePart(model, part) => encode_part("remove_part", *model, *part),
            Self::SetVariant(model, part, variant) => {
                Ok(format!("{}\ttarget={variant:08x}", encode_part("set_variant", *model, *part)?))
            }
            Self::ReadCatalog => Ok("read_catalog".into()),
            Self::PreviewPart(model, part) => encode_part("preview_part", *model, *part),
            Self::KeepPreview => Ok("keep_preview".into()),
            Self::CancelPreview => Ok("cancel_preview".into()),
            Self::FavoriteCatalogPart(model, part) => encode_part("favorite_catalog_part", *model, *part),
            _ => Err(Status::Invalid),
        }
    }

    fn timeout(&self) -> Duration {
        if matches!(self, Self::Apply(_) | Self::Restore | Self::ApplyPart(_, _) | Self::RemovePart(_, _) | Self::SetVariant(_, _, _) |
            Self::ReadCatalog | Self::PreviewPart(_, _) | Self::CancelPreview) { APPLY_TIMEOUT } else { FAST_TIMEOUT }
    }

    fn updates_current(&self) -> bool { !matches!(self, Self::Rename(_, _) | Self::UnfavoritePart(_, _)) }

    fn requires_parts(&self) -> bool {
        matches!(self, Self::FavoritePart(_, _) | Self::UnfavoritePart(_, _) | Self::ApplyPart(_, _) | Self::RemovePart(_, _) | Self::SetVariant(_, _, _))
    }

    fn requires_catalog(&self) -> bool {
        matches!(self, Self::ReadCatalog | Self::PreviewPart(_, _) | Self::KeepPreview | Self::CancelPreview | Self::FavoriteCatalogPart(_, _))
    }

    fn confirms_current(&self, current: Current, parts: &[Part]) -> bool {
        match self {
            Self::FavoritePart(model, part) | Self::ApplyPart(model, part) | Self::PreviewPart(model, part) =>
                current.model == *model && parts.contains(part),
            Self::FavoriteCatalogPart(model, _) => current.model == *model,
            Self::RemovePart(model, part) => current.model == *model && parts.iter().all(|item| item.hash != part.hash),
            Self::SetVariant(model, part, variant) => {
                current.model == *model && parts.contains(&Part { hash: part.hash, variant: *variant })
            }
            _ => true,
        }
    }
}

fn encode_part(operation: &str, model: u64, part: Part) -> Result<String, Status> {
    if model == 0 || part.hash == 0 { return Err(Status::Invalid); }
    Ok(format!("{operation}\tmodel={model:016x}\titem={:08x}\tvariant={:08x}", part.hash, part.variant))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preset {
    pub id: u64,
    pub name: String,
    pub model: u64,
    pub items: usize,
}

/// 最近一次同会话并已确认的外观读取。它随下一次读取或应用更新。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Current { pub model: u64, pub items: usize, pub request_id: u64 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Receipt { pub session: u128, pub id: u64, pub state: Status, pub preset: u64, pub epoch: Option<u64> }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ready { session: u128, tick: u64, state: Status }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CatalogReady { session: u128, tick: u64, model: u64, epoch: u64, preview: bool }

struct Pending { id: u64, started: Instant, action: Action, epoch: Option<u64>, model: Option<u64> }

struct Channel {
    root: PathBuf,
    session: u128,
    started: Instant,
    last_id: u64,
    last_request_tick: Option<u64>,
    pending: Option<Pending>,
    last_result: Option<Receipt>,
    current: Option<Current>,
    current_parts: Vec<Part>,
    presets_checked: Option<Instant>,
    presets: Result<Vec<Preset>, Status>,
    favorites_checked: Option<Instant>,
    favorites: Result<Vec<Favorite>, Status>,
    catalog: Option<Arc<CatalogSnapshot>>,
    current_epoch: Option<u64>,
    preview_override: Option<(u64, u64, bool)>,
    last_preview: bool,
}

impl Channel {
    fn open(root: PathBuf, session: u128, now: Instant) -> io::Result<Self> {
        if session == 0 || !root.is_dir() {
            return Err(io::Error::new(io::ErrorKind::NotFound, "appearance extension directory unavailable"));
        }
        write_record(&root, "session.txt", &format!("PA1\tsession={session}"))?;
        Ok(Self {
            root, session, started: now, last_id: 0, last_request_tick: None,
            pending: None, last_result: None, current: None, current_parts: Vec::new(),
            presets_checked: None, presets: Ok(Vec::new()),
            favorites_checked: None, favorites: Ok(Vec::new()),
            catalog: None, current_epoch: None, preview_override: None, last_preview: false,
        })
    }

    fn ready(&self) -> Option<Ready> {
        let path = self.root.join("ready.txt");
        if fs::metadata(&path).ok()?.modified().ok()?.elapsed().ok()? > READY_MAX_AGE { return None; }
        let value = parse_ready(&read_record(&path, RECORD_LIMIT).ok()?)?;
        (value.session == self.session).then_some(value)
    }

    fn parts_available(&self) -> bool {
        let Some(ready) = self.ready() else { return false; };
        let path = self.root.join("parts-ready.txt");
        let fresh = fs::metadata(&path).ok().and_then(|metadata| metadata.modified().ok())
            .and_then(|modified| modified.elapsed().ok()).is_some_and(|age| age <= READY_MAX_AGE);
        if !fresh { return false; }
        read_record(&path, RECORD_LIMIT).ok().and_then(|text| parse_parts_ready(&text))
            .is_some_and(|(session, tick)| session == self.session && ready.tick.abs_diff(tick) <= 500)
    }

    fn catalog_ready(&self) -> Option<CatalogReady> {
        let ready = self.ready()?;
        let path = self.root.join("catalog-ready.txt");
        if fs::metadata(&path).ok()?.modified().ok()?.elapsed().ok()? > READY_MAX_AGE { return None; }
        let value = parse_catalog_ready(&read_record(&path, RECORD_LIMIT).ok()?)?;
        (value.session == self.session && ready.tick.abs_diff(value.tick) <= 500).then_some(value)
    }

    fn catalog_available(&self) -> bool { self.catalog_ready().is_some_and(|ready| ready.model != 0) }

    fn preview_active(&self) -> bool {
        if self.pending.as_ref().is_some_and(|pending| matches!(pending.action, Action::PreviewPart(_, _))) {
            return true;
        }
        self.catalog_ready().map_or(self.last_preview, |ready| {
            self.preview_override
                .filter(|(tick, epoch, _)| ready.tick <= *tick && ready.epoch == *epoch)
                .map_or(ready.preview, |(_, _, preview)| preview)
        })
    }

    fn readiness(&self, ready: Option<Ready>, now: Instant) -> Status {
        if self.pending.is_some() { return Status::Pending; }
        match ready {
            Some(value) if self.last_request_tick.is_some_and(|tick| value.tick <= tick) => Status::Busy,
            Some(value) => value.state,
            None if now.saturating_duration_since(self.started) < START_WAIT => Status::Checking,
            None => Status::Unavailable,
        }
    }

    fn refresh(&mut self, now: Instant) -> Status {
        if let Some(pending) = &self.pending {
            let receipt = read_record(&self.root.join("result.txt"), RECORD_LIMIT).ok()
                .and_then(|text| parse_receipt(&text))
                .filter(|receipt| receipt.session == self.session && receipt.id == pending.id && receipt.epoch == pending.epoch);
            let catalog_ready = self.catalog_ready();
            let waiting_catalog_heartbeat = pending.epoch.is_some()
                && receipt.is_some_and(|value| matches!(value.state, Status::Completed | Status::ApplyFailed | Status::PartChanged))
                && catalog_ready.is_none();
            let terminal = match receipt {
                Some(value) if value.state != Status::Pending && !waiting_catalog_heartbeat => Some(value),
                _ if now.saturating_duration_since(pending.started) >= pending.action.timeout() => Some(Receipt {
                    session: self.session, id: pending.id, state: Status::Unconfirmed, preset: 0, epoch: pending.epoch,
                }),
                _ => None,
            };
            if let Some(mut value) = terminal {
                let expected_model_epoch = pending.model.zip(pending.epoch);
                if expected_model_epoch.is_some() && catalog_ready.is_some_and(|ready|
                    expected_model_epoch != Some((ready.model, ready.epoch))) {
                    value.state = Status::ActorChanged;
                }
                if value.state == Status::Completed && pending.action.updates_current() {
                    let snapshot = read_record(&self.root.join("current.tsv"), CURRENT_LIMIT).ok()
                        .and_then(|text| parse_current_parts(&text, self.session, value.id))
                        .filter(|(current, parts)| pending.action.confirms_current(*current, parts) &&
                            pending.model.is_none_or(|model| current.model == model));
                    if let Some((current, parts)) = snapshot {
                        self.current_epoch = pending.epoch.or_else(|| catalog_ready.filter(|ready| ready.model == current.model).map(|ready| ready.epoch));
                        self.current = Some(current);
                        self.current_parts = parts;
                        if pending.action == Action::ReadCatalog {
                            self.catalog = pending.epoch.and_then(|epoch| {
                                read_record(&self.root.join("catalog.tsv"), CATALOG_LIMIT).ok()
                                    .and_then(|text| parse_catalog(&text, self.session, value.id, current.model, epoch))
                                    .map(Arc::new)
                            });
                            if self.catalog.is_none() { value.state = Status::Unconfirmed; }
                        }
                    } else {
                        value.state = Status::Unconfirmed;
                        self.current = None;
                        self.current_parts.clear();
                    }
                } else if pending.action.updates_current()
                    && !matches!(value.state, Status::Expired | Status::Busy)
                {
                    // 失败后也接受同一请求的真实最终回读，仍保留失败终态。
                    self.current = None;
                    self.current_parts.clear();
                    if value.state == Status::ApplyFailed || pending.action == Action::CancelPreview && value.state == Status::PartChanged {
                        if let Some((current, parts)) = read_record(&self.root.join("current.tsv"), CURRENT_LIMIT).ok()
                            .and_then(|text| parse_current_parts(&text, self.session, value.id))
                            .filter(|(current, _)| pending.model.is_none_or(|model| current.model == model))
                        {
                            self.current = Some(current);
                            self.current_parts = parts;
                            self.current_epoch = pending.epoch.or_else(|| catalog_ready.filter(|ready| ready.model == current.model).map(|ready| ready.epoch));
                        }
                    }
                }
                if matches!(pending.action, Action::Save(_) | Action::Rename(_, _)) {
                    self.presets_checked = None;
                }
                if matches!(pending.action, Action::FavoritePart(_, _) | Action::UnfavoritePart(_, _) | Action::FavoriteCatalogPart(_, _)) {
                    self.favorites_checked = None;
                }
                if let Some(ready) = self.catalog_ready() {
                    match pending.action {
                        Action::PreviewPart(_, _) if matches!(value.state, Status::Completed | Status::ApplyFailed | Status::Unconfirmed) => {
                            self.preview_override = Some((ready.tick, ready.epoch, true));
                        }
                        Action::KeepPreview | Action::CancelPreview if value.state == Status::Completed => {
                            self.preview_override = Some((ready.tick, ready.epoch, false));
                        }
                        Action::CancelPreview if value.state == Status::PartChanged => {
                            self.preview_override = Some((ready.tick, ready.epoch, false));
                        }
                        _ => {}
                    }
                }
                match pending.action {
                    Action::PreviewPart(_, _) if matches!(value.state, Status::Completed | Status::ApplyFailed | Status::Unconfirmed) => {
                        self.last_preview = true;
                    }
                    Action::KeepPreview | Action::CancelPreview if value.state == Status::Completed => self.last_preview = false,
                    Action::CancelPreview if value.state == Status::PartChanged => self.last_preview = false,
                    _ => {}
                }
                self.last_result = Some(value);
                self.pending = None;
            }
        }
        let ready = self.ready();
        if ready.is_some_and(|value| value.state == Status::NoPlayer) {
            self.current = None;
            self.current_parts.clear();
        }
        if let Some(catalog_ready) = self.catalog_ready() {
            self.preview_override = self.preview_override
                .filter(|(tick, epoch, _)| catalog_ready.epoch == *epoch && catalog_ready.tick <= *tick);
            self.last_preview = self.preview_override.map_or(catalog_ready.preview, |(_, _, preview)| preview);
            if self.catalog.as_ref().is_some_and(|catalog| catalog.epoch != catalog_ready.epoch || catalog.model != catalog_ready.model) {
                self.catalog = None;
            }
            if self.current.is_some_and(|current| current.model != catalog_ready.model)
                || self.current_epoch.is_some_and(|epoch| epoch != catalog_ready.epoch) {
                self.current = None;
                self.current_parts.clear();
                self.current_epoch = None;
            }
        }
        self.readiness(ready, now)
    }

    fn submit(&mut self, action: Action, now: Instant) -> Result<(), Status> {
        self.refresh(now);
        let ready = self.ready();
        let status = self.readiness(ready, now);
        if status != Status::Ready && !(status == Status::NoPlayer && matches!(action, Action::Rename(_, _) | Action::UnfavoritePart(_, _))) {
            return Err(status);
        }
        if action.requires_parts() && !self.parts_available() { return Err(Status::Unavailable); }
        let catalog_ready = if action.requires_catalog() {
            let ready = self.catalog_ready().filter(|ready| ready.model != 0).ok_or(Status::Unavailable)?;
            match &action {
                Action::PreviewPart(model, part) | Action::FavoriteCatalogPart(model, part) => {
                    let catalog = self.catalog.as_ref().ok_or(Status::ActorChanged)?;
                    if catalog.model != *model || catalog.model != ready.model || catalog.epoch != ready.epoch {
                        return Err(Status::ActorChanged);
                    }
                    if !catalog.items.iter().any(|item| item.part == *part) { return Err(Status::NotFound); }
                }
                _ => {}
            }
            Some(ready)
        } else { None };
        let encoded = action.encode()?;
        let ready = ready.ok_or(Status::Unavailable)?;
        let id = self.last_id.checked_add(1).ok_or(Status::Unavailable)?;
        let expires = ready.tick.saturating_add(REQUEST_LIFETIME_MS);
        let epoch = catalog_ready.map(|ready| ready.epoch);
        let model = catalog_ready.map(|ready| ready.model);
        let mut text = format!("PA1\tsession={}\tid={id}\texpires={expires}\top={encoded}", self.session);
        if let Some(epoch) = epoch {
            use std::fmt::Write as _;
            let _ = write!(text, "\tepoch={epoch}");
        }
        write_record(&self.root, "request.txt", &text).map_err(|_| Status::IoError)?;
        self.last_id = id;
        self.last_request_tick = Some(ready.tick);
        self.last_result = None;
        if action == Action::ReadCatalog { self.catalog = None; }
        self.pending = Some(Pending { id, started: now, action, epoch, model });
        Ok(())
    }

    fn load_presets(&mut self, now: Instant) -> Result<Vec<Preset>, Status> {
        if self.presets_checked.is_none_or(|checked| now.saturating_duration_since(checked) >= PRESET_REFRESH) {
            self.presets_checked = Some(now);
            self.presets = match read_record(&self.root.join("presets.tsv"), PRESET_LIMIT) {
                Ok(text) => parse_presets(&text).ok_or(Status::Invalid),
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
                Err(error) if error.kind() == io::ErrorKind::InvalidData => Err(Status::Invalid),
                Err(_) => Err(Status::IoError),
            };
        }
        self.presets.clone()
    }

    fn load_favorites(&mut self, now: Instant) -> Result<Vec<Favorite>, Status> {
        if !self.parts_available() { return Err(Status::Unavailable); }
        if self.favorites_checked.is_none_or(|checked| now.saturating_duration_since(checked) >= PRESET_REFRESH) {
            self.favorites_checked = Some(now);
            self.favorites = match read_record(&self.root.join("favorites.tsv"), FAVORITE_LIMIT) {
                Ok(text) => parse_favorites(&text).ok_or(Status::Invalid),
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
                Err(error) if error.kind() == io::ErrorKind::InvalidData => Err(Status::Invalid),
                Err(_) => Err(Status::IoError),
            };
        }
        self.favorites.clone()
    }
}

struct Connection { root: Result<PathBuf, Status>, started: Instant, channel: Option<Channel> }

impl Connection {
    fn from_environment() -> Self {
        let root = (|| {
            if std::env::var_os("MANDYMENU_UNIFIED_GAMEPLAY").as_deref() != Some(std::ffi::OsStr::new("1")) {
                return Err(Status::Disabled);
            }
            let mods = crate::start::darner_mods_root().ok_or(Status::Unavailable)?;
            Ok(mods.join("viper").join("mods").join("police-unified-appearance"))
        })();
        Self { root, started: Instant::now(), channel: None }
    }

    fn channel(&mut self, now: Instant) -> Result<&mut Channel, Status> {
        if self.channel.is_none() {
            let root = self.root.as_ref().map_err(|status| *status)?.clone();
            let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| Status::IoError)?.as_nanos();
            let session = (timestamp << 32) | u128::from(std::process::id());
            match Channel::open(root, session, now) {
                Ok(channel) => self.channel = Some(channel),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    if now.saturating_duration_since(self.started) < START_WAIT { return Err(Status::Checking); }
                    return Err(Status::Unavailable);
                }
                Err(_) => return Err(Status::IoError),
            }
        }
        self.channel.as_mut().ok_or(Status::Unavailable)
    }
}

fn connection() -> &'static Mutex<Connection> {
    static CONNECTION: OnceLock<Mutex<Connection>> = OnceLock::new();
    CONNECTION.get_or_init(|| Mutex::new(Connection::from_environment()))
}

fn with_channel<T>(action: impl FnOnce(&mut Channel, Instant) -> Result<T, Status>) -> Result<T, Status> {
    let mut connection = connection().try_lock().map_err(|_| Status::Busy)?;
    let now = Instant::now();
    action(connection.channel(now)?, now)
}

/// 当前请求可用性。终态结果由 last_result 读取，避免刷新状态覆盖动作反馈。
pub fn poll() -> Status {
    with_channel(|channel, now| Ok(channel.refresh(now))).unwrap_or_else(|status| status)
}

pub fn status() -> Status { poll() }

pub fn request(action: Action) -> Result<(), Status> {
    with_channel(|channel, now| channel.submit(action, now))
}

pub fn current() -> Option<Current> {
    with_channel(|channel, now| {
        channel.refresh(now);
        Ok(channel.current)
    }).ok().flatten()
}

pub fn current_snapshot() -> Option<(Current, Vec<Part>)> {
    with_channel(|channel, now| {
        channel.refresh(now);
        Ok(channel.current.map(|current| (current, channel.current_parts.clone())))
    }).ok().flatten()
}

pub fn current_parts() -> Option<Vec<Part>> {
    current_snapshot().map(|(_, parts)| parts)
}

pub fn parts_available() -> bool {
    with_channel(|channel, _| Ok(channel.parts_available())).unwrap_or(false)
}

/// 当前模型的 PAC1 目录能力，独立于 PAF1 收藏能力。
pub fn catalog_available() -> bool {
    with_channel(|channel, _| Ok(channel.catalog_available())).unwrap_or(false)
}

/// 组件确认当前角色有未确认的预览快照。
pub fn preview_active() -> bool {
    with_channel(|channel, _| Ok(channel.preview_active())).unwrap_or(false)
}

/// 只返回经同会话、请求编号和当前实体世代验证的目录。
pub fn catalog_result() -> Result<CatalogSnapshot, Status> {
    catalog_shared().map(|snapshot| (*snapshot).clone())
}

/// 菜单分页和详情行共享已验证快照。
pub fn catalog_shared() -> Result<Arc<CatalogSnapshot>, Status> {
    with_channel(|channel, now| {
        channel.refresh(now);
        if !channel.catalog_available() { return Err(Status::Unavailable); }
        channel.catalog.clone().ok_or(Status::Unavailable)
    })
}

pub fn favorites_result() -> Result<Vec<Favorite>, Status> {
    with_channel(|channel, now| {
        channel.refresh(now);
        channel.load_favorites(now)
    })
}

pub fn last_result() -> Option<Receipt> {
    with_channel(|channel, now| {
        channel.refresh(now);
        Ok(channel.last_result)
    }).ok().flatten()
}

/// 区分无收藏与读取失败，供打开收藏页时显示明确状态。
pub fn presets_result() -> Result<Vec<Preset>, Status> {
    with_channel(|channel, now| {
        channel.refresh(now);
        channel.load_presets(now)
    })
}

pub fn presets() -> Vec<Preset> { presets_result().unwrap_or_default() }

fn field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let (name, value) = text.split_once('=')?;
    (name == key).then_some(value)
}

fn parse_ready(text: &str) -> Option<Ready> {
    let mut fields = text.split('\t');
    if fields.next()? != "PA1" { return None; }
    let session = field(fields.next()?, "session")?.parse().ok()?;
    let tick = field(fields.next()?, "tick")?.parse().ok()?;
    let state = match field(fields.next()?, "state")? {
        "ready" => Status::Ready, "busy" => Status::Busy, "no_player" => Status::NoPlayer, _ => return None,
    };
    (session != 0 && fields.next().is_none()).then_some(Ready { session, tick, state })
}

fn parse_parts_ready(text: &str) -> Option<(u128, u64)> {
    let mut fields = text.split('\t');
    if fields.next()? != "PAF1" { return None; }
    let session = field(fields.next()?, "session")?.parse().ok()?;
    let tick = field(fields.next()?, "tick")?.parse().ok()?;
    (session != 0 && fields.next().is_none()).then_some((session, tick))
}

fn parse_catalog_ready(text: &str) -> Option<CatalogReady> {
    let mut fields = text.split('\t');
    if fields.next()? != "PAC1" { return None; }
    let session = field(fields.next()?, "session")?.parse().ok()?;
    let tick = field(fields.next()?, "tick")?.parse().ok()?;
    let model = hex_u64(field(fields.next()?, "model")?)?;
    let epoch = field(fields.next()?, "epoch")?.parse().ok()?;
    let preview = match field(fields.next()?, "preview")? { "0" => false, "1" => true, _ => return None };
    (session != 0 && fields.next().is_none() && (model == 0 || epoch != 0) && (model != 0 || !preview))
        .then_some(CatalogReady { session, tick, model, epoch, preview })
}

fn parse_catalog(text: &str, session: u128, id: u64, model: u64, epoch: u64) -> Option<CatalogSnapshot> {
    if text.len() > CATALOG_LIMIT || model == 0 || epoch == 0 { return None; }
    let mut lines = text.lines();
    let mut header = lines.next()?.split('\t');
    if header.next()? != "PAC1" || field(header.next()?, "session")?.parse::<u128>().ok()? != session
        || field(header.next()?, "id")?.parse::<u64>().ok()? != id
        || hex_u64(field(header.next()?, "model")?)? != model
        || field(header.next()?, "epoch")?.parse::<u64>().ok()? != epoch { return None; }
    let count = field(header.next()?, "count")?.parse::<usize>().ok()?;
    if count > MAX_CATALOG_ITEMS || header.next().is_some() { return None; }
    let mut items = Vec::with_capacity(count);
    let mut seen = std::collections::BTreeSet::new();
    for line in lines {
        let mut fields = line.split('\t');
        let part = Part {
            hash: hex_u32(field(fields.next()?, "item")?)?,
            variant: hex_u32(field(fields.next()?, "variant")?)?,
        };
        let category = field(fields.next()?, "category")?;
        if !matches!(category, "tops" | "bottoms" | "headwear" | "eyewear" | "footwear" | "accessories" | "outfits" | "hair" | "body" | "other") { return None; }
        let name = decode_name(field(fields.next()?, "name")?)?;
        let source = match field(fields.next()?, "source")? {
            "current" => CatalogSource::Current,
            "favorite" => CatalogSource::Favorite,
            "asset" => CatalogSource::ModelAsset,
            "cache" => CatalogSource::SameModelCache,
            _ => return None,
        };
        if part.hash == 0 || !seen.insert((part.hash, part.variant)) || fields.next().is_some() || items.len() >= count { return None; }
        items.push(CatalogItem { part, category: category.to_owned(), name, source });
    }
    (items.len() == count).then_some(CatalogSnapshot { model, items, epoch })
}

fn parse_receipt(text: &str) -> Option<Receipt> {
    let mut fields = text.split('\t');
    if fields.next()? != "PA1" { return None; }
    let session = field(fields.next()?, "session")?.parse().ok()?;
    let id = field(fields.next()?, "id")?.parse().ok()?;
    let state = match field(fields.next()?, "state")? {
        "consumed" | "pending" => Status::Pending, "ok" => Status::Completed, "expired" => Status::Expired,
        "busy" => Status::Busy, "no_player" => Status::NoPlayer, "empty" => Status::Empty,
        "not_found" => Status::NotFound, "model_mismatch" => Status::ModelMismatch,
        "actor_changed" => Status::ActorChanged, "no_restore" => Status::NoRestore, "invalid" => Status::Invalid,
        "unavailable" => Status::Unavailable, "apply_failed" => Status::ApplyFailed, "io_error" => Status::IoError,
        "part_changed" => Status::PartChanged, "part_rejected" => Status::PartRejected,
        _ => return None,
    };
    let preset = field(fields.next()?, "preset")?.parse().ok()?;
    let epoch = match fields.next() {
        Some(value) => {
            let epoch = field(value, "epoch")?.parse::<u64>().ok()?;
            if epoch == 0 { return None; }
            Some(epoch)
        }
        None => None,
    };
    (session != 0 && id != 0 && fields.next().is_none()).then_some(Receipt { session, id, state, preset, epoch })
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= MAX_NAME_BYTES && name.trim() == name && !name.chars().any(char::is_control)
}

fn encode_name(name: &str) -> String {
    use std::fmt::Write;
    let mut output = String::with_capacity(name.len() * 2);
    for byte in name.bytes() { let _ = write!(output, "{byte:02x}"); }
    output
}

fn decode_name(text: &str) -> Option<String> {
    if !text.is_ascii() || text.len() > MAX_NAME_BYTES * 2 || text.len() % 2 != 0 { return None; }
    let bytes = (0..text.len()).step_by(2).map(|index| u8::from_str_radix(&text[index..index + 2], 16).ok()).collect::<Option<Vec<_>>>()?;
    let name = String::from_utf8(bytes).ok()?;
    valid_name(&name).then_some(name)
}

fn hex_u32(text: &str) -> Option<u32> {
    (text.len() == 8 && text.bytes().all(|byte| byte.is_ascii_hexdigit())).then(|| u32::from_str_radix(text, 16).ok()).flatten()
}

fn hex_u64(text: &str) -> Option<u64> {
    (text.len() == 16 && text.bytes().all(|byte| byte.is_ascii_hexdigit())).then(|| u64::from_str_radix(text, 16).ok()).flatten()
}

fn valid_part(hashes: &mut Vec<u32>, hash: u32) -> bool {
    if hash == 0 || hashes.contains(&hash) || hashes.len() >= MAX_ITEMS { return false; }
    hashes.push(hash);
    true
}

fn parse_current_parts(text: &str, expected_session: u128, expected_id: u64) -> Option<(Current, Vec<Part>)> {
    if text.len() > CURRENT_LIMIT { return None; }
    let mut lines = text.lines();
    let mut header = lines.next()?.split('\t');
    if header.next()? != "PA1" { return None; }
    if field(header.next()?, "session")?.parse::<u128>().ok()? != expected_session { return None; }
    let request_id = field(header.next()?, "id")?.parse::<u64>().ok()?;
    if request_id != expected_id { return None; }
    let model = hex_u64(field(header.next()?, "model")?)?;
    let items = field(header.next()?, "count")?.parse::<usize>().ok()?;
    if model == 0 || items == 0 || items > MAX_ITEMS || header.next().is_some() { return None; }
    let mut hashes = Vec::with_capacity(items);
    let mut parts = Vec::with_capacity(items);
    for line in lines {
        let mut fields = line.split('\t');
        let hash = hex_u32(field(fields.next()?, "item")?)?;
        let variant = hex_u32(field(fields.next()?, "variant")?)?;
        if fields.next().is_some() || !valid_part(&mut hashes, hash) { return None; }
        parts.push(Part { hash, variant });
    }
    (hashes.len() == items).then_some((Current { model, items, request_id }, parts))
}

#[cfg(test)]
fn parse_current(text: &str, expected_session: u128, expected_id: u64) -> Option<Current> {
    parse_current_parts(text, expected_session, expected_id).map(|(current, _)| current)
}

fn parse_favorites(text: &str) -> Option<Vec<Favorite>> {
    if text.len() > FAVORITE_LIMIT { return None; }
    let mut lines = text.lines();
    if lines.next()? != "PAF1" { return None; }
    let mut favorites = Vec::new();
    for line in lines {
        let mut fields = line.split('\t');
        let model = hex_u64(field(fields.next()?, "model")?)?;
        let part = Part { hash: hex_u32(field(fields.next()?, "item")?)?, variant: hex_u32(field(fields.next()?, "variant")?)? };
        let favorite = Favorite { model, part };
        if model == 0 || part.hash == 0 || fields.next().is_some() || favorites.len() >= MAX_FAVORITES || favorites.contains(&favorite) { return None; }
        favorites.push(favorite);
    }
    Some(favorites)
}

fn parse_presets(text: &str) -> Option<Vec<Preset>> {
    if text.len() > PRESET_LIMIT { return None; }
    let mut lines = text.lines();
    if lines.next()? != "PA1" { return None; }
    let mut presets: Vec<Preset> = Vec::new();
    for line in lines {
        if presets.len() >= MAX_PRESETS { return None; }
        let mut fields = line.split('\t');
        let id = field(fields.next()?, "preset")?.parse().ok()?;
        let name = decode_name(field(fields.next()?, "name")?)?;
        let model = hex_u64(field(fields.next()?, "model")?)?;
        if id == 0 || model == 0 || presets.iter().any(|p| p.id == id || p.name == name) { return None; }
        let mut hashes = Vec::new();
        for item in field(fields.next()?, "items")?.split(',') {
            let (hash, variant) = item.split_once(':')?;
            let _variant = hex_u32(variant)?;
            if !valid_part(&mut hashes, hex_u32(hash)?) { return None; }
        }
        if fields.next().is_some() || hashes.is_empty() { return None; }
        presets.push(Preset { id, name, model, items: hashes.len() });
    }
    Some(presets)
}

fn read_record(path: &Path, limit: usize) -> io::Result<String> {
    let file = File::open(path)?;
    let mut text = String::new();
    file.take(limit as u64 + 1).read_to_string(&mut text)?;
    if text.len() > limit { return Err(io::Error::new(io::ErrorKind::InvalidData, "appearance record too large")); }
    Ok(text)
}

fn write_record(root: &Path, name: &str, text: &str) -> io::Result<()> {
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let temp = root.join(format!("police-appearance-{}-{}.tmp", std::process::id(), SERIAL.fetch_add(1, Ordering::Relaxed)));
    let mut file = OpenOptions::new().create_new(true).write(true).open(&temp)?;
    let result = file.write_all(text.as_bytes()).and_then(|_| file.sync_all());
    drop(file);
    result.and_then(|_| fs::rename(&temp, root.join(name))).inspect_err(|_| { let _ = fs::remove_file(&temp); })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            static SERIAL: AtomicU64 = AtomicU64::new(0);
            let folder = std::env::temp_dir().join(format!("police-appearance-tests-{}-{}", std::process::id(), SERIAL.fetch_add(1, Ordering::Relaxed)));
            fs::create_dir(&folder).unwrap();
            Self(folder)
        }

        fn put(&self, name: &str, value: &str) { write_record(&self.0, name, value).unwrap(); }

        fn ready(&self, session: u128, tick: u64, state: &str) {
            self.put("ready.txt", &format!("PA1\tsession={session}\ttick={tick}\tstate={state}"));
        }

        fn parts_ready(&self, session: u128, tick: u64) {
            self.put("parts-ready.txt", &format!("PAF1\tsession={session}\ttick={tick}"));
        }

        fn catalog_ready(&self, session: u128, tick: u64, model: u64, epoch: u64, preview: bool) {
            self.put("catalog-ready.txt", &format!("PAC1\tsession={session}\ttick={tick}\tmodel={model:016x}\tepoch={epoch}\tpreview={}", u8::from(preview)));
        }

        fn result(&self, session: u128, id: u64, state: &str, preset: u64) {
            self.put("result.txt", &format!("PA1\tsession={session}\tid={id}\tstate={state}\tpreset={preset}"));
        }

        fn catalog_result(&self, session: u128, id: u64, state: &str, epoch: u64) {
            self.put("result.txt", &format!("PA1\tsession={session}\tid={id}\tstate={state}\tpreset=0\tepoch={epoch}"));
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            for name in ["ready.txt", "session.txt", "request.txt", "result.txt", "current.tsv", "presets.tsv", "parts-ready.txt", "favorites.tsv", "catalog-ready.txt", "catalog.tsv"] {
                let _ = fs::remove_file(self.0.join(name));
            }
            let _ = fs::remove_dir(&self.0);
        }
    }

    #[test]
    fn catalog_is_confirmed_only_for_current_session_request_and_entity_epoch() {
        let fixture = Fixture::new();
        let now = Instant::now();
        let mut channel = Channel::open(fixture.0.clone(), 10, now).unwrap();
        fixture.ready(10, 1000, "ready");
        assert_eq!(channel.submit(Action::ReadCatalog, now), Err(Status::Unavailable));
        fixture.catalog_ready(9, 1000, 0x1234, 1, false);
        assert!(!channel.catalog_available());
        fixture.catalog_ready(10, 1000, 0x1234, 1, false);
        assert_eq!(channel.submit(Action::ReadCatalog, now), Ok(()));
        let current_part = "item=00000001\tvariant=00000000";
        fixture.put("current.tsv", &format!("PA1\tsession=10\tid=1\tmodel=0000000000001234\tcount=1\n{current_part}"));
        fixture.put("catalog.tsv", &format!("PAC1\tsession=10\tid=1\tmodel=0000000000001234\tepoch=1\tcount=2\n{current_part}\tcategory=tops\tname=41\tsource=current\nitem=00000001\tvariant=00000002\tcategory=tops\tname=41\tsource=asset"));
        fixture.catalog_result(10, 1, "ok", 1);
        fixture.ready(10, 1800, "ready");
        // 目录构建耗时较长时先等下一次能力心跳，再读取已经落盘的回执。
        assert_eq!(channel.refresh(now), Status::Pending);
        fixture.catalog_ready(10, 1800, 0x1234, 1, true);
        assert_eq!(channel.refresh(now), Status::Ready);
        assert!(channel.preview_active());
        assert_eq!(channel.catalog.as_ref().unwrap().items.len(), 2);
        assert_eq!(channel.last_result.unwrap().state, Status::Completed);
        fixture.ready(10, 2000, "ready");
        fixture.catalog_ready(10, 2000, 0x1234, 2, false);
        channel.refresh(now);
        assert!(channel.catalog.is_none());
        assert!(channel.current.is_none());
        assert!(!channel.preview_active());
    }

    #[test]
    fn catalog_parser_accepts_large_unique_variants_and_rejects_duplicate_or_wrong_epoch() {
        use std::fmt::Write;
        let mut text = format!("PAC1\tsession=10\tid=1\tmodel=0000000000001234\tepoch=2\tcount={MAX_CATALOG_ITEMS}");
        for variant in 0..MAX_CATALOG_ITEMS {
            let _ = write!(text, "\nitem=00000001\tvariant={variant:08x}\tcategory=footwear\tname=41\tsource=asset");
        }
        let snapshot = parse_catalog(&text, 10, 1, 0x1234, 2).unwrap();
        assert_eq!(snapshot.items.len(), MAX_CATALOG_ITEMS);
        assert!(parse_catalog(&text, 10, 1, 0x1234, 1).is_none());
        assert!(parse_catalog(&text.replace("variant=00000001", "variant=00000000"), 10, 1, 0x1234, 2).is_none());
    }

    #[test]
    fn catalog_actions_bind_cached_epoch_and_reject_old_actor_receipts() {
        let fixture = Fixture::new();
        let now = Instant::now();
        let mut channel = Channel::open(fixture.0.clone(), 10, now).unwrap();
        fixture.ready(10, 1000, "ready");
        fixture.catalog_ready(10, 1000, 0x1234, 1, false);
        let part = Part { hash: 1, variant: 2 };
        let item = CatalogItem { part, category: "tops".into(), name: "A".into(), source: CatalogSource::Current };
        channel.catalog = Some(Arc::new(CatalogSnapshot::fixture(0x1234, vec![item.clone()])));
        channel.submit(Action::PreviewPart(0x1234, part), now).unwrap();
        assert_eq!(read_record(&fixture.0.join("request.txt"), RECORD_LIMIT).unwrap(),
            "PA1\tsession=10\tid=1\texpires=3000\top=preview_part\tmodel=0000000000001234\titem=00000001\tvariant=00000002\tepoch=1");
        fixture.put("current.tsv", "PA1\tsession=10\tid=1\tmodel=0000000000001234\tcount=1\nitem=00000001\tvariant=00000002");
        fixture.catalog_result(10, 1, "ok", 2);
        assert_eq!(channel.refresh(now), Status::Pending);
        assert!(channel.current.is_none());
        fixture.ready(10, 1200, "ready");
        fixture.catalog_ready(10, 1200, 0x1234, 2, false);
        fixture.catalog_result(10, 1, "ok", 1);
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.last_result.unwrap().state, Status::ActorChanged);
        assert!(channel.current.is_none());
        assert!(channel.catalog.is_none());
        assert_eq!(channel.submit(Action::FavoriteCatalogPart(0x1234, part), now), Err(Status::ActorChanged));
    }

    #[test]
    fn external_change_during_preview_keeps_actual_readback_on_cancel() {
        let fixture = Fixture::new();
        let now = Instant::now();
        let mut channel = Channel::open(fixture.0.clone(), 10, now).unwrap();
        fixture.ready(10, 1000, "ready");
        fixture.catalog_ready(10, 1000, 0x1234, 1, true);
        channel.submit(Action::CancelPreview, now).unwrap();
        fixture.put("current.tsv", "PA1\tsession=10\tid=1\tmodel=0000000000001234\tcount=1\nitem=00000003\tvariant=00000004");
        fixture.catalog_result(10, 1, "part_changed", 1);
        fixture.ready(10, 1200, "ready");
        fixture.catalog_ready(10, 1200, 0x1234, 1, false);
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.last_result.unwrap().state, Status::PartChanged);
        assert_eq!(channel.current_parts, vec![Part { hash: 3, variant: 4 }]);
        assert!(!channel.preview_active());
    }

    #[test]
    fn waits_for_fresh_session_and_publishes_versioned_requests() {
        let fixture = Fixture::new();
        let now = Instant::now();
        let mut channel = Channel::open(fixture.0.clone(), 15, now).unwrap();
        assert_eq!(read_record(&fixture.0.join("session.txt"), RECORD_LIMIT).unwrap(), "PA1\tsession=15");
        fixture.ready(14, 1000, "ready");
        assert_eq!(channel.refresh(now), Status::Checking);
        assert_eq!(channel.submit(Action::Read, now), Err(Status::Checking));
        fixture.ready(15, 1000, "ready");
        assert_eq!(channel.submit(Action::Save("制服 A".into()), now), Ok(()));
        assert_eq!(read_record(&fixture.0.join("request.txt"), RECORD_LIMIT).unwrap(),
            "PA1\tsession=15\tid=1\texpires=3000\top=save\tname=e588b6e69c8d2041");
        assert_eq!(channel.submit(Action::Read, now), Err(Status::Pending));
    }

    #[test]
    fn waits_for_apply_and_rejects_old_or_nonterminal_receipts() {
        let fixture = Fixture::new();
        let now = Instant::now();
        let mut channel = Channel::open(fixture.0.clone(), 15, now).unwrap();
        fixture.ready(15, 1000, "ready");
        channel.submit(Action::Apply(4), now).unwrap();
        fixture.result(14, 1, "ok", 4);
        assert_eq!(channel.refresh(now), Status::Pending);
        fixture.result(15, 1, "consumed", 0);
        assert_eq!(channel.refresh(now + Duration::from_secs(10)), Status::Pending);
        fixture.result(15, 1, "pending", 4);
        assert_eq!(channel.refresh(now + Duration::from_secs(22)), Status::Pending);
        fixture.put("current.tsv", "PA1\tsession=15\tid=1\tmodel=0000000000001234\tcount=1\nitem=00000001\tvariant=00000000");
        fixture.result(15, 1, "ok", 4);
        fixture.ready(15, 1200, "ready");
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.current, Some(Current { model: 0x1234, items: 1, request_id: 1 }));
        assert_eq!(channel.last_result.unwrap().state, Status::Completed);
        assert_eq!(channel.last_result.unwrap().preset, 4);
        channel.submit(Action::Restore, now).unwrap();
        fixture.result(15, 1, "ok", 4);
        assert_eq!(channel.refresh(now), Status::Pending);
        fixture.ready(15, 1400, "ready");
        assert_eq!(channel.refresh(now + APPLY_TIMEOUT), Status::Ready);
        assert_eq!(channel.last_result.unwrap().state, Status::Unconfirmed);
        assert!(channel.current.is_none());
    }

    #[test]
    fn refuses_mismatched_or_malformed_current_after_success() {
        let fixture = Fixture::new();
        let now = Instant::now();
        let mut channel = Channel::open(fixture.0.clone(), 10, now).unwrap();
        fixture.ready(10, 1000, "ready");
        channel.submit(Action::Read, now).unwrap();
        fixture.put("current.tsv", "PA1\tsession=9\tid=1\tmodel=0000000000001234\tcount=1\nitem=00000001\tvariant=00000000");
        fixture.result(10, 1, "ok", 0);
        fixture.ready(10, 1200, "ready");
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.last_result.unwrap().state, Status::Unconfirmed);
        assert!(channel.current.is_none());
        assert!(parse_current("PA1\tsession=10\tid=2\tmodel=0000000000001234\tcount=2\nitem=00000001\tvariant=00000000", 10, 2).is_none());
    }

    #[test]
    fn reads_distinct_preset_ids_names_counts_and_rejects_damage() {
        let fixture = Fixture::new();
        let now = Instant::now();
        let mut channel = Channel::open(fixture.0.clone(), 10, now).unwrap();
        assert_eq!(channel.load_presets(now), Ok(Vec::new()));
        let entry = "preset=8\tname=e58ca0\tmodel=0000000000001234\titems=00000001:00000002,00000003:00000004";
        fixture.put("presets.tsv", &format!("PA1\n{entry}"));
        assert_eq!(channel.load_presets(now + PRESET_REFRESH), Ok(vec![Preset { id: 8, name: "匠".into(), model: 0x1234, items: 2 }]));
        fixture.put("presets.tsv", &format!("PA1\n{entry}\n{entry}"));
        assert_eq!(channel.load_presets(now + PRESET_REFRESH * 2), Err(Status::Invalid));
        assert!(parse_presets("PA1\npreset=1\tname=ff\tmodel=0000000000000001\titems=00000001:00000000").is_none());
    }

    #[test]
    fn validates_names_and_handles_no_player_and_explicit_failure() {
        let fixture = Fixture::new();
        let now = Instant::now();
        let mut channel = Channel::open(fixture.0.clone(), 10, now).unwrap();
        fixture.ready(10, 1000, "no_player");
        assert_eq!(channel.submit(Action::Read, now), Err(Status::NoPlayer));
        assert_eq!(channel.submit(Action::Apply(5), now), Err(Status::NoPlayer));
        fixture.ready(10, 1200, "ready");
        assert_eq!(channel.submit(Action::Save("\n".into()), now), Err(Status::Invalid));
        channel.submit(Action::Apply(5), now).unwrap();
        fixture.result(10, 1, "model_mismatch", 0);
        fixture.ready(10, 1500, "ready");
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.last_result.unwrap().state, Status::ModelMismatch);
        channel.submit(Action::Read, now).unwrap();
        assert_eq!(channel.refresh(now + Duration::from_secs(6)), Status::Busy);
        assert_eq!(channel.last_result.unwrap().state, Status::Unconfirmed);
    }

    #[test]
    fn parts_capability_does_not_break_older_extension_or_accept_another_session() {
        let fixture = Fixture::new();
        let now = Instant::now();
        let mut channel = Channel::open(fixture.0.clone(), 10, now).unwrap();
        fixture.ready(10, 1000, "ready");
        let part = Part { hash: 1, variant: 2 };
        assert_eq!(channel.submit(Action::FavoritePart(0x1234, part), now), Err(Status::Unavailable));
        fixture.parts_ready(9, 1000);
        assert!(!channel.parts_available());
        assert_eq!(channel.load_favorites(now), Err(Status::Unavailable));
        fixture.parts_ready(10, 100);
        assert!(!channel.parts_available());
        assert_eq!(channel.submit(Action::Read, now), Ok(()));
        fixture.put("current.tsv", "PA1\tsession=10\tid=1\tmodel=0000000000001234\tcount=2\nitem=00000001\tvariant=00000002\nitem=00000003\tvariant=00000004");
        fixture.result(10, 1, "ok", 0);
        fixture.ready(10, 1200, "ready");
        fixture.parts_ready(10, 1200);
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.current_parts, vec![part, Part { hash: 3, variant: 4 }]);
        assert_eq!(channel.load_favorites(now), Ok(Vec::new()));
        assert_eq!(channel.submit(Action::FavoritePart(0x1234, part), now), Ok(()));
        assert_eq!(read_record(&fixture.0.join("request.txt"), RECORD_LIMIT).unwrap(), "PA1\tsession=10\tid=2\texpires=3200\top=favorite_part\tmodel=0000000000001234\titem=00000001\tvariant=00000002");
        fixture.put("favorites.tsv", "PAF1\nmodel=0000000000001234\titem=00000001\tvariant=00000002");
        fixture.put("current.tsv", "PA1\tsession=10\tid=2\tmodel=0000000000001234\tcount=1\nitem=00000001\tvariant=00000002");
        fixture.result(10, 2, "ok", 0);
        fixture.ready(10, 1400, "ready");
        fixture.parts_ready(10, 1400);
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.load_favorites(now), Ok(vec![Favorite { model: 0x1234, part }]));
        assert_eq!(channel.current_parts, vec![part]);
        fixture.ready(10, 1600, "no_player");
        fixture.parts_ready(10, 1600);
        assert_eq!(channel.refresh(now), Status::NoPlayer);
        assert!(channel.current_parts.is_empty());
        assert_eq!(channel.submit(Action::UnfavoritePart(0x1234, part), now), Ok(()));
        fixture.put("favorites.tsv", "PAF1");
        fixture.result(10, 3, "ok", 0);
        fixture.ready(10, 1800, "no_player");
        fixture.parts_ready(10, 1800);
        assert_eq!(channel.refresh(now), Status::NoPlayer);
        assert_eq!(channel.load_favorites(now), Ok(Vec::new()));
    }

    #[test]
    fn parts_require_exact_readback_for_success_and_keep_actual_failed_application() {
        let fixture = Fixture::new();
        let now = Instant::now();
        let mut channel = Channel::open(fixture.0.clone(), 10, now).unwrap();
        fixture.ready(10, 1000, "ready");
        fixture.parts_ready(10, 1000);
        let part = Part { hash: 1, variant: 2 };
        channel.submit(Action::SetVariant(0x1234, part, 7), now).unwrap();
        assert_eq!(read_record(&fixture.0.join("request.txt"), RECORD_LIMIT).unwrap(), "PA1\tsession=10\tid=1\texpires=3000\top=set_variant\tmodel=0000000000001234\titem=00000001\tvariant=00000002\ttarget=00000007");
        fixture.result(10, 1, "pending", 0);
        assert_eq!(channel.refresh(now + Duration::from_secs(10)), Status::Pending);
        fixture.result(10, 1, "ok", 0);
        fixture.ready(10, 1200, "ready");
        fixture.parts_ready(10, 1200);
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.last_result.unwrap().state, Status::Unconfirmed);
        assert!(channel.current_parts.is_empty());
        channel.submit(Action::ApplyPart(0x1234, part), now).unwrap();
        fixture.put("current.tsv", "PA1\tsession=10\tid=2\tmodel=0000000000001234\tcount=1\nitem=00000001\tvariant=00000009");
        fixture.result(10, 2, "apply_failed", 0);
        fixture.ready(10, 1400, "ready");
        fixture.parts_ready(10, 1400);
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.last_result.unwrap().state, Status::ApplyFailed);
        assert_eq!(channel.current_parts, vec![Part { hash: 1, variant: 9 }]);
        channel.submit(Action::RemovePart(0x1234, part), now).unwrap();
        fixture.result(10, 3, "part_changed", 0);
        fixture.ready(10, 1600, "ready");
        fixture.parts_ready(10, 1600);
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.last_result.unwrap().state, Status::PartChanged);
        assert!(channel.current_parts.is_empty());
    }

    #[test]
    fn favorite_parser_distinguishes_models_and_variants_and_rejects_damage() {
        let first = "model=0000000000001234\titem=00000001\tvariant=00000000";
        let second = "model=0000000000001234\titem=00000001\tvariant=00000001";
        let third = "model=0000000000005678\titem=00000001\tvariant=00000000";
        assert_eq!(parse_favorites(&format!("PAF1\n{first}\n{second}\n{third}")).unwrap().len(), 3);
        assert!(parse_favorites(&format!("PAF1\n{first}\n{first}")).is_none());
        assert!(parse_favorites("PAF1\nmodel=0000000000001234\titem=00000000\tvariant=00000001").is_none());
        assert!(parse_favorites("PA1").is_none());
    }

    #[test]
    fn refuses_success_receipt_with_wrong_part_or_model() {
        let fixture = Fixture::new();
        let now = Instant::now();
        let mut channel = Channel::open(fixture.0.clone(), 10, now).unwrap();
        fixture.ready(10, 1000, "ready");
        fixture.parts_ready(10, 1000);
        let part = Part { hash: 1, variant: 2 };
        channel.submit(Action::SetVariant(0x1234, part, 7), now).unwrap();
        fixture.put("current.tsv", "PA1\tsession=10\tid=1\tmodel=0000000000001234\tcount=1\nitem=00000001\tvariant=00000002");
        fixture.result(10, 1, "ok", 0);
        fixture.ready(10, 1200, "ready");
        fixture.parts_ready(10, 1200);
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.last_result.unwrap().state, Status::Unconfirmed);
        assert!(channel.current.is_none());
        channel.submit(Action::RemovePart(0x1234, part), now).unwrap();
        fixture.put("current.tsv", "PA1\tsession=10\tid=2\tmodel=0000000000005678\tcount=1\nitem=00000003\tvariant=00000000");
        fixture.result(10, 2, "ok", 0);
        fixture.ready(10, 1400, "ready");
        fixture.parts_ready(10, 1400);
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.last_result.unwrap().state, Status::Unconfirmed);
        channel.submit(Action::RemovePart(0x1234, part), now).unwrap();
        fixture.put("current.tsv", "PA1\tsession=10\tid=3\tmodel=0000000000001234\tcount=1\nitem=00000003\tvariant=00000000");
        fixture.result(10, 3, "ok", 0);
        fixture.ready(10, 1600, "ready");
        fixture.parts_ready(10, 1600);
        assert_eq!(channel.refresh(now), Status::Ready);
        assert_eq!(channel.last_result.unwrap().state, Status::Completed);
    }
}
