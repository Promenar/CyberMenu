//! 将 LFR 的原生高层菜单状态投影到 PoliceMenu；只提交有版本的菜单动作。
use std::fmt::Write as _;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const VERSION: &str = "LFRM2";
const FRESH: Duration = Duration::from_secs(2);
const POLL: Duration = Duration::from_millis(100);
const APPEARANCE_READ_GRACE: Duration = Duration::from_millis(500);

const MAX_RECORD: u64 = 512 * 1024;
const MAX_ROWS: usize = 1024;
const MAX_SEARCH: usize = 40;
const MAX_PRESET_NAME_BYTES: usize = 80;
const MAX_NATIVE_TEXT: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RowKind {
    Action,
    Submenu,
    Toggle(bool),
    Info,
    Disabled,
}
impl RowKind {
    fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "a" => Self::Action,
            "s" => Self::Submenu,
            "t0" => Self::Toggle(false),
            "t1" => Self::Toggle(true),
            "i" => Self::Info,
            "d" => Self::Disabled,
            _ => return None,
        })
    }
    fn actionable(self) -> bool {
        matches!(self, Self::Action | Self::Submenu | Self::Toggle(_))
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Row {
    pub id: u32,
    pub kind: RowKind,
    pub label: String,
    pub detail: String,
    pub description: String,
    pub action_id: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PageSnapshot {
    pub epoch: u64,
    pub revision: u64,
    pub page_id: u32,
    pub title: String,
    pub path: Vec<String>,
    pub search: Option<String>,
    pub rows: Vec<Row>,
    pub selected: usize,
    pub on_duty: bool,
    pub station: String,
    pub docket_cases: usize,
    pub backup_count: usize,
}
// 原版 SDK 的自绘目录与文本输入需要额外的纯交互状态；旧 LFRM2 页面保持兼容。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct NativePrompt {
    pub id: u64,
    pub max_chars: usize,
    pub title: String,
    pub initial: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct NativeUi {
    pub epoch: u64,
    pub tick: u64,
    pub revision: u64,
    pub page_id: u32,
    pub own_screen: bool,
    pub window_start: usize,
    pub total_rows: usize,
    pub prompt: Option<NativePrompt>,
    pub owned_flags: Option<Vec<u8>>,
}

impl NativeUi {
    pub(super) fn adjustable(&self, row: u32) -> bool {
        self.own_screen && self.owned_flags.as_ref().is_none_or(|flags| flags.get(row as usize).is_some_and(|n| n % 2 == 1))
    }
    pub(super) fn favorite(&self, row: u32) -> Option<bool> {
        let code = *self.owned_flags.as_ref()?.get(row as usize)?;
        (self.own_screen && code >= 2).then_some(code >= 4)
    }
    pub(super) fn matches(&self, page: &PageSnapshot) -> bool {
        self.epoch == page.epoch && self.revision == page.revision && self.page_id == page.page_id
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NativeNav { Up, Down }

impl NativeNav {
    fn token(self) -> &'static str {
        match self { Self::Up => "up", Self::Down => "down" }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ResultCode {
    Pending,
    Accepted,
    Stale,
    Invalid,
    Failed,
    Expired,
    Unconfirmed,
}
impl ResultCode {
    fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "pending" => Self::Pending,
            "accepted" => Self::Accepted,
            "stale" => Self::Stale,
            "invalid" => Self::Invalid,
            "failed" => Self::Failed,
            "expired" => Self::Expired,
            "unconfirmed" => Self::Unconfirmed,
            _ => return None,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Receipt {
    pub id: u128,
    pub code: ResultCode,
    pub revision: u64,
}
#[derive(Clone)]
struct Live {
    page: Arc<PageSnapshot>,
    tick: u64,
}
struct Pending {
    epoch: u64,
    id: u128,
    started: Instant,
}
#[derive(Default)]
struct Connection {
    live: Option<Live>,
    live_current: bool,
    last_page_read: Option<Instant>,
    ui: Option<NativeUi>,
    pending: Option<Pending>,
    result: Option<Receipt>,
    next_poll: Option<Instant>,
    last_epoch: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Endpoint { Lfr, Crime, Appearance }

impl Endpoint {
    pub(super) const ALL: [Self; 2] = [Self::Crime, Self::Appearance];
    pub(super) fn crime_disabled() -> bool {
        crate::menu_keys::squad_disabled()
            || std::env::var_os("MANDYMENU_CRIME_DISABLED").as_deref() == Some(std::ffi::OsStr::new("1"))
    }
    pub(super) const fn prefix(self) -> &'static str {
        match self { Self::Lfr => "lfr", Self::Crime => "crime", Self::Appearance => "appearance_native" }
    }
    fn directory(self) -> &'static str {
        match self {
            Self::Lfr => "viper-lfr",
            Self::Crime => "viper-unified-crime",
            Self::Appearance if std::env::var("MANDYMENU_NATIVE_APPEARANCE").as_deref() == Ok("1") => "viper_appearance_menu",
            Self::Appearance => "police-unified-appearance",
        }
    }
    fn timeout(self) -> Duration {
        Duration::from_secs(if self == Self::Appearance { 25 } else { 5 })
    }
    fn quick_valid(self, id: &str) -> bool {
        match self {
            Self::Lfr => quick_valid(id),
            Self::Crime => false,
            Self::Appearance => matches!(id, "close" | "tab_clothing" | "tab_hair" | "tab_makeup" | "tab_presets" |
                "preview_keep" | "preview_cancel" | "camera_left" | "camera_right" | "camera_up" | "camera_down" | "camera_near" | "camera_far" | "variant_prev" | "variant_next"),
        }
    }
    fn row_action_valid(self, id: &str) -> bool {
        self.quick_valid(id) || self == Self::Appearance && matches!(id,
            "catalog_group" | "filter_all" | "filter_current" | "filter_favorites" | "catalog_part" |
            "part_variant" | "part_favorite" | "part_remove" | "part_name" | "part_code" | "part_preview" |
            "catalog_set" | "catalog_empty" | "page_prev" | "page_next" | "character" | "feedback" | "catalog_favorite" | "preset_entry_favorite" |
            "preset_entry" | "preset_folder" | "preset_id" | "preset_name" | "preset_model" | "preset_count" | "preset_mismatch" |
            "preset_favorite" | "preset_save" | "preset_update" | "preset_rename" | "preset_delete" |
            "preset_full" | "preset_clothing" | "preset_identity" | "name_confirm" | "delete_confirm" | "preset_bind" | "preset_body" | "preset_body_status" | "body_unavailable")
    }
    pub(super) fn snapshot(self) -> Option<Arc<PageSnapshot>> {
        if self == Self::Crime && crate::menu_keys::squad_disabled() { return None; }
        #[cfg(test)]
        if let Some(page) = TEST_PAGES.with(|state| state.borrow().as_ref().map(|test| test.pages[self as usize].clone())) {
            return page;
        }
        let mut c = connection(self).lock().ok()?;
        c.refresh(self, Instant::now(), false);
        c.live.as_ref().map(|live| Arc::clone(&live.page))
    }
    pub(super) fn ui(self) -> Option<NativeUi> {
        if self == Self::Crime && crate::menu_keys::squad_disabled() { return None; }
        #[cfg(test)]
        if let Some(ui) = TEST_PAGES.with(|state| state.borrow().as_ref().map(|test| test.ui[self as usize].clone())) {
            return ui;
        }
        let mut c = connection(self).lock().ok()?;
        c.refresh(self, Instant::now(), false);
        c.ui.clone()
    }

    pub(super) fn busy(self) -> bool {
        if self == Self::Crime && crate::menu_keys::squad_disabled() { return false; }
        connection(self).lock().is_ok_and(|mut c| {
            c.refresh(self, Instant::now(), false);
            c.pending.is_some()
        })
    }
    pub(super) fn last_result(self) -> Option<Receipt> {
        if self == Self::Crime && crate::menu_keys::squad_disabled() { return None; }
        let mut c = connection(self).lock().ok()?;
        c.refresh(self, Instant::now(), false);
        c.result
    }
    pub(super) fn observation(self) -> (Option<Arc<PageSnapshot>>, Option<Receipt>, bool) {
        if self == Self::Crime && crate::menu_keys::squad_disabled() { return (None, None, false); }
        #[cfg(test)]
        if let Some(page) = TEST_PAGES.with(|state| state.borrow().as_ref().map(|test| test.pages[self as usize].clone())) {
            return (page, None, false);
        }
        let Ok(mut c) = connection(self).lock() else { return (None, None, false); };
        c.refresh(self, Instant::now(), false);
        (c.live.as_ref().map(|live| Arc::clone(&live.page)), c.result, c.pending.is_some())
    }
    fn submit(self, op: Operation, epoch: Option<u64>) -> bool {
        if self == Self::Lfr || self == Self::Crime && crate::menu_keys::squad_disabled() { return false; }
        #[cfg(test)]
        if let Some(result) = TEST_PAGES.with(|state| state.borrow_mut().as_mut().map(|test| {
            let Some(page) = test.pages[self as usize].as_ref() else { return false; };
            if epoch.is_some_and(|e| e != page.epoch) || op.expected().is_some_and(|(rev, id)| rev != page.revision || id != page.page_id) {
                return false;
            }
            if !op.valid_for(page, test.ui[self as usize].as_ref()) { return false; }
            test.requests.push((self, op.encode()));
            true
        })) { return result; }
        connection(self).lock().is_ok_and(|mut c| c.submit(self, op, epoch, Instant::now()))
    }
    pub(super) fn activate(self, epoch: u64, revision: u64, page: u32, row: u32) -> bool {
        self.submit(Operation::Activate { revision, page, row }, Some(epoch))
    }
    pub(super) fn back(self, epoch: u64, revision: u64, page: u32) -> bool {
        self.submit(Operation::Back { revision, page }, Some(epoch))
    }
    pub(super) fn search(self, epoch: u64, revision: u64, page: u32, text: &str) -> bool {
        self.submit(Operation::Search { revision, page, text: text.to_owned() }, Some(epoch))
    }
    pub(super) fn move_row(self, epoch: u64, revision: u64, page: u32, row: u32) -> bool {
        self.submit(Operation::Move { revision, page, row }, Some(epoch))
    }
    pub(super) fn favorite(self, epoch: u64, revision: u64, page: u32, row: u32) -> bool {
        self == Self::Appearance && self.submit(Operation::Favorite { revision, page, row }, Some(epoch))
    }
    pub(super) fn side(self, epoch: u64, revision: u64, page: u32, row: u32, right: bool) -> bool {
        self.submit(Operation::Side { revision, page, row, right }, Some(epoch))
    }
    pub(super) fn navigate(self, epoch: u64, revision: u64, page: u32, direction: NativeNav) -> bool {
        self.submit(Operation::Nav { revision, page, direction }, Some(epoch))
    }
    pub(super) fn text(self, ui: &NativeUi, text: &str) -> bool {
        let Some(prompt) = &ui.prompt else { return false; };
        self.submit(Operation::Text { revision: ui.revision, page: ui.page_id, prompt: prompt.id, text: text.to_owned() }, Some(ui.epoch))
    }
    pub(super) fn text_cancel(self, ui: &NativeUi) -> bool {
        let Some(prompt) = &ui.prompt else { return false; };
        self.submit(Operation::TextCancel { revision: ui.revision, page: ui.page_id, prompt: prompt.id }, Some(ui.epoch))
    }
    pub(super) fn reset(self) -> bool { self.submit(Operation::Reset, None) }
    // 外观预览心跳独立于用户请求和回执，避免周期性阻断衣柜操作。
    pub(super) fn appearance_lease(self, epoch: u64) -> bool {
        if self != Self::Appearance { return false; }
        let Some(dir) = root(self) else { return false; };
        let Ok(mut connection) = connection(self).lock() else { return false; };
        connection.refresh(self, Instant::now(), false);
        connection.write_appearance_lease(&dir, epoch)
    }
    pub(super) fn appearance_camera(self, epoch: u64, sequence: u64, yaw: i32, height: i32, zoom: i32) -> bool {
        if self != Self::Appearance { return false; }
        let Some(dir) = root(self) else { return false; };
        let Ok(mut connection) = connection(self).lock() else { return false; };
        connection.refresh(self, Instant::now(), false);
        let Some(live) = connection.open_appearance_live(epoch) else { return false; };
        let payload = format!("{VERSION} {} {sequence} {} {yaw} {height} {zoom}", live.page.epoch, live.tick);
        write_record(&dir, "menu-camera.txt", &payload).is_ok()
    }
    pub(super) fn quick(self, id: &str) -> bool {
        self.quick_valid(id) && self.submit(Operation::Quick(id.to_owned()), None)
    }
}

pub(super) fn root(endpoint: Endpoint) -> Option<PathBuf> {
    if endpoint == Endpoint::Lfr || endpoint == Endpoint::Crime && Endpoint::crime_disabled() { return None; }
    component_root(endpoint.directory())
}

pub(super) fn component_root(directory: &str) -> Option<PathBuf> {
    if std::env::var_os("MANDYMENU_UNIFIED_GAMEPLAY")? != "1" {
        return None;
    }
    Some(crate::start::darner_mods_root()?.join("viper/mods").join(directory))
}
fn decode_hex(text: &str) -> Option<String> {
    if text == "-" {
        return Some(String::new());
    }
    if text.is_empty() || text.len() % 2 != 0 || text.len() > 32768 {
        return None;
    }
    fn nib(b: u8) -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    }
    let mut out = Vec::with_capacity(text.len() / 2);
    for pair in text.as_bytes().chunks_exact(2) {
        out.push(nib(pair[0])? * 16 + nib(pair[1])?);
    }
    String::from_utf8(out).ok()
}
fn unhex(text: &str) -> Option<String> {
    let decoded = decode_hex(text)?;
    (!decoded.chars().any(char::is_control)).then_some(decoded)
}
// 原生衣柜说明与组织日志可含换行。仅显示文本允许换行和制表符，动作参数继续严格校验。
fn display_text(text: &str) -> Option<String> {
    let decoded = decode_hex(text)?;
    if decoded.chars().any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t')) { return None; }
    Some(decoded.replace("\r\n", "\n").replace('\r', "\n").replace('\t', " "))
}
fn hex(text: &str) -> String {
    if text.is_empty() {
        return "-".into();
    }
    let mut out = String::with_capacity(text.len() * 2);
    for byte in text.as_bytes() {
        let _ = write!(out, "{byte:02x}");
    }
    out
}
fn parse_page_for(endpoint: Endpoint, text: &str) -> Option<Live> {
    if text.len() as u64 > MAX_RECORD {
        return None;
    }
    let mut lines = text.lines();
    let mut h = lines.next()?.split('\t');
    if h.next()? != VERSION {
        return None;
    }
    let epoch = h.next()?.parse().ok()?;
    let tick = h.next()?.parse().ok()?;
    let revision = h.next()?.parse().ok()?;
    let page_id = h.next()?.parse().ok()?;
    let selected: usize = h.next()?.parse().ok()?;
    let title = unhex(h.next()?)?;
    let search = match h.next()? {
        "~" => None,
        s => Some(unhex(s)?),
    };
    let path_count: usize = h.next()?.parse().ok()?;
    let row_count: usize = h.next()?.parse().ok()?;
    let on_duty = match h.next()? {
        "0" => false,
        "1" => true,
        _ => return None,
    };
    let station = unhex(h.next()?)?;
    let docket_cases = h.next()?.parse().ok()?;
    let backup_count = h.next()?.parse().ok()?;
    // 独立外观世代可跨 Windows 重启保留，而 SDK 心跳时钟会从新原点计时。
    let appearance_epoch = endpoint == Endpoint::Appearance && matches!(station.as_str(), "Appearance" | "Appearance (closed)");
    if h.next().is_some()
        || epoch == 0
        || tick < epoch && !appearance_epoch
        || revision == 0
        || title.is_empty()
        || station.is_empty()
        || path_count > 16
        || row_count > MAX_ROWS
        || selected >= row_count.max(1)
    {
        return None;
    }
    let mut path = Vec::with_capacity(path_count);
    for _ in 0..path_count {
        let mut f = lines.next()?.split('\t');
        if f.next()? != "P" {
            return None;
        }
        path.push(unhex(f.next()?)?);
        if f.next().is_some() {
            return None;
        }
    }
    // 统一衣柜的栈包含标签根节点，服饰根页 ID 为 0。
    let wardrobe = endpoint == Endpoint::Appearance && station == "Appearance";
    let clothing_root = wardrobe && page_id == 0 && title == "Clothing" && path == ["Clothing"];
    if ((page_id == 0) != path.is_empty() && !clothing_root)
        || path.last().is_some_and(|name| name != &title)
    {
        return None;
    }
    // 原有预设名称可达 80 字节，重命名和更新页面会原样回填；发送搜索仍限 40 字符。
    let preset_name_seed = wardrobe
        && matches!((page_id, title.as_str()), (9, "Rename preset") | (11, "Update preset"))
        && path.first().is_some_and(|root| root == "Presets") && path.len() >= 3;
    if search.as_ref().is_some_and(|s| s.chars().count() > MAX_SEARCH
        && !(preset_name_seed && s.len() <= MAX_PRESET_NAME_BYTES))
    {
        return None;
    }
    let mut rows = Vec::with_capacity(row_count);
    for index in 0..row_count {
        let mut f = lines.next()?.split('\t');
        if f.next()? != "R" {
            return None;
        }
        let row = Row {
            id: f.next()?.parse().ok()?,
            kind: RowKind::parse(f.next()?)?,
            label: unhex(f.next()?)?,
            detail: display_text(f.next()?)?.replace('\n', " · "),
            description: display_text(f.next()?)?,
            action_id: match f.next()? {
                "~" => None,
                id if endpoint.row_action_valid(id) => Some(id.to_owned()),
                _ => return None,
            },
        };
        if f.next().is_some() || row.id as usize != index || row.label.is_empty() {
            return None;
        }
        rows.push(row);
    }
    if lines.next().is_some() {
        return None;
    }
    Some(Live {
        page: Arc::new(PageSnapshot {
            epoch,
            revision,
            page_id,
            title,
            path,
            search,
            rows,
            selected,
            on_duty,
            station,
            docket_cases,
            backup_count,
        }),
        tick,
    })
}
fn parse_ui(text: &str, live: &Live) -> Option<NativeUi> {
    let mut fields = text.trim_end_matches(['\r', '\n']).split('\t');
    if fields.next()? != "LFRUI1" { return None; }
    let epoch = fields.next()?.parse().ok()?;
    let tick: u64 = fields.next()?.parse().ok()?;
    let revision = fields.next()?.parse().ok()?;
    let page_id = fields.next()?.parse().ok()?;
    let own_screen = match fields.next()? { "0" => false, "1" => true, _ => return None };
    let window_start: usize = fields.next()?.parse().ok()?;
    let total_rows: usize = fields.next()?.parse().ok()?;
    let prompt_id: u64 = fields.next()?.parse().ok()?;
    let max_chars: usize = fields.next()?.parse().ok()?;
    let title = unhex(fields.next()?)?;
    let initial = unhex(fields.next()?)?;
    let owned_flags = match fields.next() {
        None | Some("-") => None,
        Some(flags) if own_screen && flags.len() == live.page.rows.len() && flags.bytes().all(|c| (b'0'..=b'5').contains(&c)) =>
            Some(flags.bytes().map(|c| c - b'0').collect()),
        _ => return None,
    };
    if fields.next().is_some() || tick < epoch || tick.abs_diff(live.tick) > 2000
        || window_start > total_rows || total_rows > 1_000_000 {
        return None;
    }
    let prompt = if prompt_id == 0 {
        if max_chars != 0 || !title.is_empty() || !initial.is_empty() { return None; }
        None
    } else {
        if !(1..=MAX_NATIVE_TEXT).contains(&max_chars) || title.is_empty() || initial.chars().count() > max_chars { return None; }
        Some(NativePrompt { id: prompt_id, max_chars, title, initial })
    };
    let ui = NativeUi { epoch, tick, revision, page_id, own_screen, window_start, total_rows, prompt, owned_flags };
    ui.matches(&live.page).then_some(ui)
}

pub(super) fn read_record(path: &Path, limit: u64, fresh: bool) -> Option<String> {
    let file = File::open(path).ok()?;
    let metadata = file.metadata().ok()?;
    if metadata.len() > limit || (fresh && metadata.modified().ok()?.elapsed().ok()? > FRESH) {
        return None;
    }
    let mut text = String::new();
    file.take(limit + 1).read_to_string(&mut text).ok()?;
    (text.len() as u64 <= limit).then_some(text)
}
fn parse_receipt(text: &str, epoch: u64, id: u128) -> Option<Receipt> {
    let mut f = text.split_ascii_whitespace();
    if f.next()? != VERSION
        || f.next()?.parse::<u64>().ok()? != epoch
        || f.next()?.parse::<u128>().ok()? != id
    {
        return None;
    }
    let code = ResultCode::parse(f.next()?)?;
    let rev = f.next()?.parse::<u64>().ok()?;
    (rev != 0 && f.next().is_none()).then_some(Receipt { id, code, revision: rev })
}
impl Connection {
    fn current_live(&self) -> Option<&Live> {
        self.live.as_ref().filter(|_| self.live_current)
    }
    fn open_appearance_live(&self, epoch: u64) -> Option<&Live> {
        self.current_live().filter(|live| live.page.epoch == epoch && live.page.station == "Appearance")
    }
    fn write_appearance_lease(&self, root: &Path, epoch: u64) -> bool {
        let Some(live) = self.open_appearance_live(epoch) else { return false; };
        let payload = format!("{VERSION} {} {}", live.page.epoch, live.tick);
        write_record(root, "menu-lease.txt", &payload).is_ok()
    }
    fn refresh(&mut self, endpoint: Endpoint, now: Instant, force: bool) {
        if !force && self.next_poll.is_some_and(|next| next > now) {
            return;
        }
        self.next_poll = Some(now + POLL);
        let Some(root) = root(endpoint) else {
            self.live = None;
            self.ui = None;
            self.live_current = false;
            self.last_page_read = None;
            return;
        };
        self.refresh_records(endpoint, &root, now);
    }
    fn refresh_records(&mut self, endpoint: Endpoint, root: &Path, now: Instant) {
        let live = read_record(&root.join("menu-page.tsv"), MAX_RECORD, true)
            .and_then(|text| parse_page_for(endpoint, &text));
        self.live_current = live.is_some();
        if let Some(live) = live {
            self.live = Some(live);
            self.last_page_read = Some(now);
        } else if endpoint != Endpoint::Appearance || self.last_page_read.is_none_or(|at|
            now.saturating_duration_since(at) >= APPEARANCE_READ_GRACE)
        {
            self.live = None;
        }
        self.ui = if endpoint == Endpoint::Appearance {
            self.current_live().and_then(|live|
                read_record(&root.join("menu-ui.tsv"), 32768, true).and_then(|text| parse_ui(&text, live)))
        } else { None };
        if let Some(epoch) = self.current_live().map(|live| live.page.epoch) {
            if self.last_epoch.is_some_and(|previous| previous != epoch) {
                self.result = self.pending.take().filter(|_| endpoint == Endpoint::Appearance).map(|pending| Receipt {
                    id: pending.id,
                    code: ResultCode::Unconfirmed,
                    revision: 0,
                });
            }
            self.last_epoch = Some(epoch);
        }
        if let Some(pending) = &self.pending {
            let result = read_record(&root.join("menu-result.txt"), 128, false)
                .and_then(|text| parse_receipt(&text, pending.epoch, pending.id));
            let terminal = result
                .filter(|r| r.code != ResultCode::Pending)
                .filter(|r| r.code != ResultCode::Accepted || self.current_live().is_some_and(|live|
                    live.page.epoch == pending.epoch && live.page.revision >= r.revision))
                .or_else(|| {
                    (now.saturating_duration_since(pending.started) >= endpoint.timeout()
                        || self
                            .current_live()
                            .is_some_and(|live| live.page.epoch != pending.epoch))
                    .then_some(Receipt {
                        id: pending.id,
                        code: ResultCode::Unconfirmed,
                        revision: 0,
                    })
                });
            if let Some(r) = terminal {
                self.result = Some(r);
                self.pending = None;
            }
        }
    }
    fn submit(&mut self, endpoint: Endpoint, op: Operation, expected_epoch: Option<u64>, now: Instant) -> bool {
        self.refresh(endpoint, now, true);
        if self.pending.is_some() {
            return false;
        }
        let Some(live) = self.current_live() else {
            return false;
        };
        if expected_epoch.is_some_and(|epoch| live.page.epoch != epoch) {
            self.result = Some(Receipt {
                id: 0,
                code: ResultCode::Stale,
                revision: 0,
            });
            return false;
        }
        if let Some((rev, id)) = op.expected() {
            if rev != live.page.revision || id != live.page.page_id {
                self.result = Some(Receipt {
                    id: 0,
                    code: ResultCode::Stale,
                    revision: 0,
                });
                return false;
            }
        }
        if !op.valid_for(&live.page, self.ui.as_ref()) {
            self.result = Some(Receipt { id: 0, code: ResultCode::Invalid, revision: 0 });
            return false;
        }
        let Some(root) = root(endpoint) else {
            return false;
        };
        let Ok(time) = SystemTime::now().duration_since(UNIX_EPOCH) else {
            return false;
        };
        let id = (time.as_nanos() << 32) | u128::from(std::process::id());
        let epoch = live.page.epoch;
        let text = format!(
            "{VERSION} {epoch} {id} {} {}",
            live.tick.saturating_add(1500),
            op.encode()
        );
        if write_request(&root, &text).is_err() {
            self.result = Some(Receipt {
                id: 0,
                code: ResultCode::Failed,
                revision: 0,
            });
            return false;
        }
        self.pending = Some(Pending {
            epoch,
            id,
            started: now,
        });
        self.result = Some(Receipt {
            id,
            code: ResultCode::Pending,
            revision: 0,
        });
        true
    }
}
enum Operation {
    Reset,
    Quick(String),
    Back {
        revision: u64,
        page: u32,
    },
    Activate {
        revision: u64,
        page: u32,
        row: u32,
    },
    Search {
        revision: u64,
        page: u32,
        text: String,
    },
    Move { revision: u64, page: u32, row: u32 },
    Favorite { revision: u64, page: u32, row: u32 },
    Side { revision: u64, page: u32, row: u32, right: bool },
    Nav { revision: u64, page: u32, direction: NativeNav },
    Text { revision: u64, page: u32, prompt: u64, text: String },
    TextCancel { revision: u64, page: u32, prompt: u64 },
}
impl Operation {
    fn expected(&self) -> Option<(u64, u32)> {
        match self {
            Self::Reset | Self::Quick(_) => None,
            Self::Back { revision, page }
            | Self::Activate { revision, page, .. }
            | Self::Search { revision, page, .. }
            | Self::Move { revision, page, .. }
            | Self::Favorite { revision, page, .. }
            | Self::Side { revision, page, .. }
            | Self::Nav { revision, page, .. }
            | Self::Text { revision, page, .. }
            | Self::TextCancel { revision, page, .. } => Some((*revision, *page)),
        }
    }
    fn valid_for(&self, page: &PageSnapshot, ui: Option<&NativeUi>) -> bool {
        let ui = ui.filter(|ui| ui.matches(page));
        let prompt = ui.and_then(|ui| ui.prompt.as_ref());
        if prompt.is_some() && !matches!(self, Self::Reset | Self::Quick(_) | Self::Text { .. } | Self::TextCancel { .. }) {
            return false;
        }
        let actionable = |id: u32| page.rows.get(id as usize).is_some_and(|row| row.id == id && row.kind.actionable());
        match self {
            Self::Activate { row, .. } => actionable(*row),
            Self::Search { text, .. } => page.search.is_some() && text.chars().count() <= MAX_SEARCH && !text.chars().any(char::is_control),
            Self::Move { row, .. } => ui.is_some_and(|ui| ui.own_screen || ui.total_rows > page.rows.len()) && page.rows.get(*row as usize).is_some_and(|r| r.id == *row),
            Self::Side { row, .. } => ui.is_some_and(|ui| ui.adjustable(*row)) && actionable(*row),
            Self::Favorite { row, .. } => ui.is_some_and(|ui| ui.favorite(*row).is_some()) && actionable(*row),
            Self::Nav { .. } => ui.is_some_and(|ui| ui.total_rows > page.rows.len()) && !page.rows.is_empty(),
            Self::Text { prompt: id, text, .. } => prompt.is_some_and(|p| p.id == *id && text.chars().count() <= p.max_chars && !text.chars().any(char::is_control)),
            Self::TextCancel { prompt: id, .. } => prompt.is_some_and(|p| p.id == *id),
            Self::Reset | Self::Quick(_) | Self::Back { .. } => true,
        }
    }

    fn encode(&self) -> String {
        match self {
            Self::Reset => "reset".into(),
            Self::Quick(id) => format!("quick {id}"),
            Self::Back { revision, page } => format!("back {revision} {page}"),
            Self::Activate {
                revision,
                page,
                row,
            } => format!("activate {revision} {page} {row}"),
            Self::Search {
                revision,
                page,
                text,
            } => format!("search {revision} {page} {}", hex(text)),
            Self::Move { revision, page, row } => format!("move {revision} {page} {row}"),
            Self::Favorite { revision, page, row } => format!("favorite {revision} {page} {row}"),
            Self::Side { revision, page, row, right } => format!("side {revision} {page} {row} {}", if *right { "right" } else { "left" }),
            Self::Nav { revision, page, direction } => format!("nav {revision} {page} {}", direction.token()),
            Self::Text { revision, page, prompt, text } => format!("text {revision} {page} {prompt} {}", hex(text)),
            Self::TextCancel { revision, page, prompt } => format!("text_cancel {revision} {page} {prompt}"),
        }
    }
}
fn connection(endpoint: Endpoint) -> &'static Mutex<Connection> {
    static CONNECTIONS: OnceLock<[Mutex<Connection>; 3]> = OnceLock::new();
    let index = match endpoint { Endpoint::Lfr => 0, Endpoint::Crime => 1, Endpoint::Appearance => 2 };
    &CONNECTIONS.get_or_init(|| std::array::from_fn(|_| Mutex::new(Connection::default())))[index]
}
#[cfg(test)]
fn parse_page(text: &str) -> Option<Live> {
    parse_page_for(Endpoint::Lfr, text)
}
pub(super) fn quick_valid(id: &str) -> bool {
    matches!(
        id,
        "toggle_duty"
            | "traffic_stop"
            | "detain_ped"
            | "request_callout"
            | "toggle_bodycam"
            | "call_911"
            | "call_911_waypoint"
            | "backup_patrol"
            | "backup_swat"
            | "siren_stage_up"
            | "siren_stage_down"
            | "siren_tone_cycle"
            | "siren_airhorn"
            | "siren_windup"
    )
}
fn write_request(root: &Path, text: &str) -> io::Result<()> {
    write_record(root, "menu-request.txt", text)
}

pub(super) fn write_record(root: &Path, name: &str, text: &str) -> io::Result<()> {
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let temp = root.join(format!(
        "lfr-menu-{}-{}.tmp",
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
#[derive(Default)]
struct TestPages {
    pages: [Option<Arc<PageSnapshot>>; 3],
    ui: [Option<NativeUi>; 3],
    requests: Vec<(Endpoint, String)>,
}

#[cfg(test)]
thread_local! { static TEST_PAGES: std::cell::RefCell<Option<TestPages>> = const { std::cell::RefCell::new(None) }; }

#[cfg(test)]
pub(super) fn with_test_pages<T>(run: impl FnOnce() -> T) -> T {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) { TEST_PAGES.with(|state| *state.borrow_mut() = None); }
    }
    TEST_PAGES.with(|state| *state.borrow_mut() = Some(TestPages::default()));
    let _reset = Reset;
    run()
}

#[cfg(test)]
pub(super) fn test_page(endpoint: Endpoint, page: PageSnapshot) {
    TEST_PAGES.with(|state| state.borrow_mut().as_mut().unwrap().pages[endpoint as usize] = Some(Arc::new(page)));
}

#[cfg(test)]
pub(super) fn test_ui(endpoint: Endpoint, ui: NativeUi) {
    TEST_PAGES.with(|state| state.borrow_mut().as_mut().unwrap().ui[endpoint as usize] = Some(ui));
}

#[cfg(test)]
pub(super) fn test_requests() -> Vec<(Endpoint, String)> {
    TEST_PAGES.with(|state| state.borrow().as_ref().unwrap().requests.clone())
}

#[cfg(test)]
#[path = "unified_wardrobe_wire_fixtures.rs"]
mod wardrobe_wire;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn squad_retirement_disables_crime_endpoint_before_poll_or_submit() {
        with_test_pages(|| crate::menu_keys::with_test_squad_disabled(true, || {
            let endpoint = Endpoint::Crime;
            test_page(endpoint, PageSnapshot {
                epoch: 1, revision: 1, page_id: 1, title: "Crime".into(), path: Vec::new(),
                search: None, rows: vec![Row { id: 0, kind: RowKind::Action, label: "Action".into(),
                    detail: String::new(), description: String::new(), action_id: None }],
                selected: 0, on_duty: false, station: String::new(), docket_cases: 0, backup_count: 0,
            });
            assert!(Endpoint::crime_disabled());
            assert!(root(endpoint).is_none());
            assert!(endpoint.snapshot().is_none());
            assert!(endpoint.ui().is_none());
            assert!(!endpoint.busy());
            assert!(endpoint.last_result().is_none());
            assert_eq!(endpoint.observation(), (None, None, false));
            assert!(!endpoint.activate(1, 1, 1, 0));
            assert!(test_requests().is_empty());
        }));
    }

    #[test]
    fn wardrobe_provider_wire_decodes_all_pages() {
        for (index, text) in wardrobe_wire::WARDROBE_PAGES.iter().enumerate() {
            let live = parse_page_for(Endpoint::Appearance, text)
                .unwrap_or_else(|| panic!("provider page {index} rejected"));
            assert_eq!(live.page.page_id, if index == 12 { 0 } else { index as u32 });
            if index < 4 {
                assert_eq!(live.page.path, [live.page.title.clone()]);
            } else if index == 12 {
                assert!(live.page.path.is_empty());
                assert_eq!(live.page.station, "Appearance (closed)");
                assert!(live.page.rows.is_empty());
            } else {
                assert!(live.page.path.len() > 1);
            }
            assert_eq!(live.page.revision, 4);
            assert_eq!(live.tick, 20);
        }
        // 旧端点保留 page_id=0 与空路径一一对应的约束。
        let root = "LFRM2\t5\t20\t4\t0\t0\t436172\t~\t1\t1\t0\t53746174696f6e\t0\t0\nP\t436172\nR\t0\ta\t41\t-\t-\t~";
        assert!(parse_page_for(Endpoint::Lfr, root).is_none());
        assert!(parse_page_for(Endpoint::Crime, root).is_none());
        assert!(parse_page_for(Endpoint::Appearance, root).is_none());
        assert!(parse_page_for(Endpoint::Appearance, &wardrobe_wire::WARDROBE_PAGES[0].replace("P\t436c6f7468696e67", "P\t48616972")).is_none());
        assert!(parse_page_for(Endpoint::Appearance, &wardrobe_wire::WARDROBE_PAGES[0].replace("catalog_group", "unknown_action")).is_none());
    }

    #[test]
    fn wardrobe_provider_epoch_survives_windows_clock_reset() {
        for index in [0, 12] {
            let page = wardrobe_wire::WARDROBE_PAGES[index].replacen("LFRM2\t5\t20", "LFRM2\t50000\t20", 1);
            let parsed = parse_page_for(Endpoint::Appearance, &page).unwrap();
            assert_eq!(parsed.page.epoch, 50000);
            assert_eq!(parsed.tick, 20);
            assert!(parse_page_for(Endpoint::Crime, &page).is_none());
        }
    }

    #[test]
    fn wardrobe_receipt_waits_for_fresh_page_and_lease_matches_current_epoch() {
        let root = std::env::temp_dir().join(format!("wardrobe-wire-{}-{}", std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&root).unwrap();
        struct Cleanup(PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                for name in ["menu-page.tsv", "menu-result.txt", "menu-lease.txt"] {
                    let _ = fs::remove_file(self.0.join(name));
                }
                let _ = fs::remove_dir(&self.0);
            }
        }
        let _cleanup = Cleanup(root.clone());
        let write_page = |index: usize, header: &str| {
            write_record(&root, "menu-page.tsv", &wardrobe_wire::WARDROBE_PAGES[index]
                .replacen("LFRM2\t5\t20\t4", header, 1)).unwrap();
        };
        let now = Instant::now();
        let mut connection = Connection::default();
        write_page(12, "LFRM2\t5\t20\t4");
        connection.refresh_records(Endpoint::Appearance, &root, now);
        connection.pending = Some(Pending { epoch: 5, id: 100, started: now });
        write_record(&root, "menu-result.txt", "LFRM2 5 100 accepted 5").unwrap();
        connection.refresh_records(Endpoint::Appearance, &root, now + POLL);
        assert!(connection.pending.is_some());
        assert!(!connection.write_appearance_lease(&root, 5));

        // 原组件的打开回执可先于客户端读取到对应版本的页面。
        write_record(&root, "menu-page.tsv", "").unwrap();
        connection.refresh_records(Endpoint::Appearance, &root, now + POLL * 2);
        assert!(connection.pending.is_some());
        assert!(connection.live.is_some());
        assert!(connection.current_live().is_none());

        write_page(0, "LFRM2\t5\t30\t5");
        connection.refresh_records(Endpoint::Appearance, &root, now + POLL * 3);
        assert!(connection.pending.is_none());
        assert_eq!(connection.result.unwrap().code, ResultCode::Accepted);
        assert!(connection.write_appearance_lease(&root, 5));
        assert_eq!(fs::read_to_string(root.join("menu-lease.txt")).unwrap(), "LFRM2 5 30");

        // 暂时缺页时仅保留显示快照，拒绝旧快照上的动作及心跳。
        connection.pending = Some(Pending { epoch: 5, id: 101, started: now + POLL * 3 });
        write_record(&root, "menu-result.txt", "LFRM2 5 101 accepted 6").unwrap();
        write_record(&root, "menu-page.tsv", "").unwrap();
        connection.refresh_records(Endpoint::Appearance, &root, now + POLL * 4);
        assert_eq!(connection.live.as_ref().unwrap().page.title, "Clothing");
        assert!(connection.pending.is_some());
        assert!(connection.current_live().is_none());
        assert!(!connection.write_appearance_lease(&root, 5));
        connection.refresh_records(Endpoint::Appearance, &root, now + POLL * 3 + APPEARANCE_READ_GRACE);
        assert!(connection.live.is_none());
        assert!(connection.pending.is_some());

        write_page(1, "LFRM2\t5\t40\t6");
        connection.refresh_records(Endpoint::Appearance, &root, now + POLL * 9);
        assert_eq!(connection.current_live().unwrap().page.title, "Hair");
        assert!(connection.pending.is_none());
        assert!(connection.write_appearance_lease(&root, 5));
        assert_eq!(fs::read_to_string(root.join("menu-lease.txt")).unwrap(), "LFRM2 5 40");

        connection.pending = Some(Pending { epoch: 5, id: 102, started: now + POLL * 9 });
        write_page(0, "LFRM2\t6\t50\t1");
        connection.refresh_records(Endpoint::Appearance, &root, now + POLL * 10);
        assert!(connection.pending.is_none());
        assert_eq!(connection.result, Some(Receipt { id: 102, code: ResultCode::Unconfirmed, revision: 0 }));
        assert!(!connection.write_appearance_lease(&root, 5));
        assert!(connection.write_appearance_lease(&root, 6));
        write_page(12, "LFRM2\t6\t60\t2");
        connection.refresh_records(Endpoint::Appearance, &root, now + POLL * 11);
        assert!(!connection.write_appearance_lease(&root, 6));
    }

    #[test]
    fn optional_ui_metadata_and_actions_require_same_page_and_prompt() {
        let live = parse_page("LFRM2\t5\t10\t1\t0\t0\t4c4652\t~\t0\t1\t1\t53746174696f6e\t3\t2\nR\t0\ta\t44757479\t-\t-\t~").unwrap();
        let ui = parse_ui("LFRUI1\t5\t10\t1\t0\t1\t0\t1\t0\t0\t-\t-", &live).unwrap();
        let side = Operation::Side { revision: 1, page: 0, row: 0, right: true };
        assert_eq!(side.encode(), "side 1 0 0 right");
        assert!(side.valid_for(&live.page, Some(&ui)));
        assert!(!side.valid_for(&live.page, None));
        assert!(!Operation::Side { revision: 1, page: 0, row: 1, right: false }.valid_for(&live.page, Some(&ui)));
        assert!(parse_ui("LFRUI1\t5\t10\t2\t0\t1\t0\t1\t0\t0\t-\t-", &live).is_none());
        let prompt = parse_ui("LFRUI1\t5\t10\t1\t0\t0\t0\t1\t9\t8\t4e616d65\t-", &live).unwrap();
        assert!(!side.valid_for(&live.page, Some(&prompt)));
        let text = Operation::Text { revision: 1, page: 0, prompt: 9, text: "蓝帽".into() };
        assert!(text.valid_for(&live.page, Some(&prompt)));
        assert!(!Operation::Text { revision: 1, page: 0, prompt: 10, text: "蓝帽".into() }.valid_for(&live.page, Some(&prompt)));
        assert!(!Operation::Text { revision: 1, page: 0, prompt: 9, text: "123456789".into() }.valid_for(&live.page, Some(&prompt)));
    }

    #[test]
    fn native_multiline_description_is_decoded_without_accepting_control_in_commands() {
        let fixture = "LFRM2\t5\t10\t1\t0\t0\t4c4652\t~\t0\t1\t1\t53746174696f6e\t3\t2\nR\t0\ta\t44757479\t410942\t410d0a42\tsiren_airhorn";
        let page = parse_page(fixture).unwrap();
        assert_eq!(page.page.rows[0].detail, "A B");
        assert_eq!(page.page.rows[0].description, "A\nB");
        assert!(parse_page(&fixture.replace("44757479", "410a42")).is_none());
        assert!(parse_page(&fixture.replace("410d0a42", "410042")).is_none());
        assert!(quick_valid("siren_stage_down"));
    }
    #[test]
    fn verifies_root_rows_and_search_identity() {
        let fixture = "LFRM2\t5\t10\t1\t0\t0\t4c4652\t~\t0\t1\t1\t53746174696f6e\t3\t2\nR\t0\tt1\t44757479\t-\t-\ttoggle_duty";
        let live = parse_page(fixture).unwrap();
        assert!(live.page.path.is_empty());
        assert_eq!(live.page.search, None);
        assert_eq!(live.page.rows[0].kind, RowKind::Toggle(true));
        assert!(live.page.on_duty);
        assert_eq!(live.page.backup_count, 2);
        assert_eq!(live.page.rows[0].action_id.as_deref(), Some("toggle_duty"));
        assert!(!quick_valid(" arbitrary"));
        assert!(quick_valid("backup_swat"));
        assert!(parse_page(&fixture.replace("\t0\tt1", "\t1\tt1")).is_none());
        assert!(
            parse_page(&fixture.replace("\t~\t", "\t-\t"))
                .unwrap()
                .page
                .search
                == Some(String::new())
        );
    }
    #[test]
    fn parse_child_and_result_strictly() {
        let text = "LFRM2\t5\t20\t4\t2\t0\t436172\t-\t1\t1\t0\t53746174696f6e\t0\t0\nP\t436172\nR\t0\ta\t41\t-\t-\t~";
        assert_eq!(parse_page(text).unwrap().page.path, ["Car"]);
        assert_eq!(
            parse_receipt("LFRM2 5 10 accepted 4", 5, 10).unwrap().code,
            ResultCode::Accepted
        );
        assert!(parse_receipt("LFRM2 6 10 accepted 4", 5, 10).is_none());
    }
    #[test]
    fn search_uses_only_encoded_text() {
        assert_eq!(
            Operation::Search {
                revision: 4,
                page: 2,
                text: "SWAT 1".into()
            }
            .encode(),
            "search 4 2 535741542031"
        );
    }
}
