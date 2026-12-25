//! PoliceMenu 的分组、搜索和常用视图共用同一操作。只持久化功能标识，目录序号只在当帧使用。
use super::unified_appearance_client as appearance;
use super::unified_lfr_client::Endpoint;
#[path = "unified_mod_menu.rs"]
mod mod_menu;
#[path = "body_editor.rs"]
mod body_editor;
use super::unified_enterprise as enterprise;
use super::unified_squad_client as squad;
use super::*;
use crate::overlay::{
    AppearanceNameFrame, Control, F4Frame, NpcHistoryFrame, NpcHistoryRow, NpcRenameFrame, Pointer,
};
use std::{io::Write, path::Path};

#[cfg(test)]
use f4_map::{LFR, MISSIONS};
use f4_map::{
    AREA_COUNT, CHARACTER, CREW, GEAR, HOME, PLAYER, POLICE, SETTINGS, TRAVEL, VEHICLE, VISOR, WORLD,
};

const DEFAULT_PINS: [&str; 10] = [
    "police_support",
    "heal",
    "auto_drive",
    "waypoint",
    "god",
    "wanted",
    "ammo",
    "vehicle_god",
    "nitro",
    "nuke_waypoint",
];
const LEGACY_PINS: [&str; 8] = [
    "heal",
    "god",
    "police_support",
    "waypoint",
    "auto_drive",
    "cars",
    "vehicle_god",
    "ammo",
];
const ARCHIVE_REPAIR: &[&str] = &["skip", "auto_spawn_tracker"];
const ARCHIVE_LEGACY: &[&str] = &[
    "last_clone",
    "nearest",
    "jason",
    "lucia",
    "mandy_legacy",
    "swap_places",
    "clothing",
];
const ARCHIVE_COMPACT: &[&str] = &[
    "see_through",
    "hide_me",
    "auto_flip",
    "freeze_vehicle",
    "auto_waypoint",
    "fly",
    "make_filthy",
    "invisible_vehicle",
    "neon",
    "radio_next",
    "ocean",
    "slow_motion",
    "lightning",
    "no_trains",
    "no_boats",
    "blackout",
    "free_camera",
    "hide_hud",
    "night_vision",
    "thermal_vision",
    "screen_look_next",
    "blast",
    "auto_skip_fail",
    "skip_cutscenes",
    "super_strength",
    "fire_ammo",
    "explosive_ammo",
];
// 沿用原布局文件名及 F4=2 格式标记，使 HOME 入口继续读取已有固定和归档设置。
const FILE: &str = "menu-f4-v2.txt";
// 新分类与历史菜单页之间的映射只用于保留原数据读取路径。
const LEGACY: [usize; AREA_COUNT] = [0, 9, 0, 0, 1, 2, 0, 3, 4, 6, 0, 7, 6];

fn archive_reason(id: &str) -> (&'static str, &'static str) {
    if ARCHIVE_REPAIR.contains(&id) {
        ("待适配", "Needs adaptation")
    } else if ARCHIVE_LEGACY.contains(&id) {
        ("旧版路径", "Legacy path")
    } else if ARCHIVE_COMPACT.contains(&id) {
        ("高级功能", "Advanced")
    } else {
        ("手动归档", "Manual archive")
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Layout {
    pins: Vec<String>,
    hidden: Vec<String>,
}
impl Default for Layout {
    fn default() -> Self {
        Self {
            pins: DEFAULT_PINS.map(String::from).to_vec(),
            hidden: ARCHIVE_REPAIR
                .iter()
                .chain(ARCHIVE_LEGACY)
                .chain(ARCHIVE_COMPACT)
                .map(|id| (*id).into())
                .collect(),
        }
    }
}

impl Layout {
    fn legacy_default() -> Self {
        Self {
            pins: LEGACY_PINS.map(String::from).to_vec(),
            hidden: vec!["auto_spawn_tracker".into()],
        }
    }

    fn decode(s: &str) -> Self {
        let mut lines = s.lines();
        if lines.next() != Some("F4=2") {
            return Self::legacy_default();
        }
        let mut result = Self {
            pins: Vec::new(),
            hidden: Vec::new(),
        };
        for line in lines.take(4096) {
            let Some((op, id)) = line.split_once('=') else {
                continue;
            };
            if id.is_empty()
                || id.len() > 100
                || !id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.'))
            {
                continue;
            }
            let list = match op {
                "pin" => &mut result.pins,
                "hide" if id != "remember" => &mut result.hidden,
                _ => continue,
            };
            if !list.iter().any(|s| s == id) {
                list.push(id.into())
            }
        }
        result
    }
    fn save(&self, file: &Path) -> std::io::Result<()> {
        use std::sync::atomic::AtomicU64;
        static SERIAL: AtomicU64 = AtomicU64::new(0);
        let temp = file.with_file_name(format!(
            "menu-f4-{}-{}.tmp",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        let mut out = std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temp)?;
        let result = (|| {
            writeln!(out, "F4=2")?;
            for id in &self.pins {
                writeln!(out, "pin={id}")?
            }
            for id in &self.hidden {
                writeln!(out, "hide={id}")?
            }
            out.sync_all()
        })();
        drop(out);
        result
            .and_then(|()| std::fs::rename(&temp, file))
            .inspect_err(|_| {
                let _ = std::fs::remove_file(temp);
            })
    }
    fn flip(&mut self, id: &str, pin: bool) -> bool {
        let set = if pin {
            &mut self.pins
        } else {
            &mut self.hidden
        };
        if let Some(pos) = set.iter().position(|s| s == id) {
            set.remove(pos);
            return false;
        }
        set.push(id.into());
        true
    }
}

#[derive(Default, Clone)]
struct Cursor {
    index: usize,
    top: usize,
    free: bool,
}

const NPC_HISTORY_CAPACITY: usize = 5;
const NPC_QUICK_KEY: &str = "npc_pick";

#[derive(Default)]
struct NpcHistoryUi {
    favorites: bool,
    selected: [Option<u64>; 2],
    top: [usize; 2],
    focus: usize,
    rename: Option<NpcRenameDraft>,
}

struct NpcRenameDraft {
    favorites: bool,
    id: u64,
    draft: String,
    message: String,
}

impl NpcHistoryUi {
    fn tab(&self) -> usize {
        usize::from(self.favorites)
    }

    fn selection(&self, rows: &[npc::HistoryRecordView]) -> Option<usize> {
        self.selected[self.tab()]
            .and_then(|id| rows.iter().position(|row| row.id == id))
            .or_else(|| (!rows.is_empty()).then_some(0))
    }

    fn window(&self, picked: usize, len: usize) -> usize {
        self.top[self.tab()]
            .min(len.saturating_sub(NPC_HISTORY_CAPACITY))
            .min(picked)
            .max((picked + 1).saturating_sub(NPC_HISTORY_CAPACITY))
    }

    fn select(&mut self, rows: &[npc::HistoryRecordView], i: usize) {
        let tab = self.tab();
        self.selected[tab] = rows.get(i).map(|row| row.id);
        self.top[tab] = self.window(i, rows.len());
        self.focus = 0;
    }
}
#[derive(Default)]
struct Layer {
    folder: String,
    query: Option<String>,
    cursor: Cursor,
}
#[derive(Default)]
struct Track {
    group: usize,
    root: Layer,
    layers: Vec<Layer>,
    parked: Option<Parked>,
}
struct Parked {
    page: PageState,
    root: Option<ExtraPage>,
    saved_model: Option<u64>,
    item_ids: Option<Vec<u32>>,
}
impl Track {
    fn current(&self) -> &Layer {
        self.layers.last().unwrap_or(&self.root)
    }
    fn current_mut(&mut self) -> &mut Layer {
        self.layers.last_mut().unwrap_or(&mut self.root)
    }
}
#[derive(Clone, Copy)]
enum AppearanceNameKind {
    Save,
    Rename(u64),
    Recruit(u64),
}

struct AppearanceNameDraft {
    kind: AppearanceNameKind,
    draft: String,
    message: String,
}

#[derive(Default)]
pub(super) struct Workspace {
    pub enabled: bool,
    native_mods: mod_menu::Runtime,
    body: body_editor::Editor,
    layout: Layout,
    file: Option<std::path::PathBuf>,
    area: usize,
    tracks: [Track; AREA_COUNT],
    editing: bool,
    native_root: Option<ExtraPage>,
    npc_history: NpcHistoryUi,
    appearance_name: Option<AppearanceNameDraft>,
    pub(super) confirmation: Option<(String, String, Entry)>,
}

impl Workspace {
    pub fn load() -> Self {
        let enabled = trainer::enabled();
        Self::from_file(enabled, path().map(|p| p.with_file_name(FILE)))
    }
    fn from_file(enabled: bool, file: Option<std::path::PathBuf>) -> Self {
        let layout = if enabled {
            match file.as_ref().map(std::fs::read_to_string) {
                Some(Ok(saved)) => Layout::decode(&saved),
                Some(Err(error)) if error.kind() != std::io::ErrorKind::NotFound => {
                    Layout::legacy_default()
                }
                _ => Layout::default(),
            }
        } else {
            Layout::default()
        };
        Self {
            enabled,
            file,
            layout,
            ..Default::default()
        }
    }
    fn track(&self) -> &Track {
        &self.tracks[self.area]
    }
    fn track_mut(&mut self) -> &mut Track {
        &mut self.tracks[self.area]
    }
    fn layer(&self) -> &Layer {
        self.track().current()
    }
    fn inventory_content(&self) -> bool {
        self.layer().folder.starts_with("ui_inventory.")
    }
    fn reviewing(&self) -> bool {
        self.inventory_content()
            || (self.area == SETTINGS && self.track().group == 1 && self.track().layers.is_empty())
    }
    pub fn end_edit(&mut self) {
        self.leave_body();
        self.editing = false;
        self.npc_history.rename = None;
        self.appearance_name = None;
        if self
            .layer()
            .query
            .as_ref()
            .is_some_and(|s| s.trim().is_empty())
        {
            self.track_mut().layers.pop();
        }
    }
    pub(super) fn body_open(&self) -> bool { self.layer().folder == body_editor::FOLDER }
    fn leave_body(&mut self) {
        if self.body_open() { self.body.leave(); self.track_mut().layers.pop(); }
    }
    pub fn current_area(&self) -> usize {
        self.area
    }

    pub fn cross_area(&self) -> bool {
        self.enabled && (self.area == 0 || self.reviewing() || self.layer().query.is_some())
    }
    pub fn needs_character(&self) -> bool {
        self.cross_area() || self.enabled && self.area == CHARACTER && self.track().group == 2
    }
    pub fn needs_money(&self) -> bool {
        self.cross_area() || self.enabled && self.area == PLAYER && self.track().group == 3
    }
    pub fn cancel(&mut self) {
        self.confirmation = None;
        self.end_edit();
    }
}

#[derive(Clone)]
struct Link {
    id: String,
    label: String,
    entry: Entry,
    folder: bool,
    area: usize,
    group: usize,
    key: Option<String>,
}

fn npc_favorite_for_link<'a>(menu: &'a Menu, id: &str) -> Option<&'a npc::FavoriteRecord> {
    if let Some(id) = id.strip_prefix("npc.favorite.") {
        let id = u64::from_str_radix(id, 16).ok()?;
        return menu
            .npc
            .favorites()
            .iter()
            .find(|favorite| favorite.id == id);
    }
    let model = u64::from_str_radix(id.strip_prefix("npc.")?, 16).ok()?;
    menu.npc.legacy_favorite(model)
}

impl Link {
    fn new(state: &State, it: &f4_map::Item) -> Self {
        Self {
            id: it.id.into(),
            label: it.label.clone(),
            entry: it.entry,
            folder: it.folder,
            area: it.area,
            group: it.group,
            key: if unified_shortcut_valid(it.id) {
                Some(it.id.into())
            } else {
                shortcuts::id(state, it.entry)
            },
        }
    }
    fn raw(state: &State, label: String, entry: Entry, area: usize) -> Self {
        let key = shortcuts::id(state, entry);
        let id = match entry {
            Entry::Open(ExtraPage::Saved(i)) => {
                state.v3.npc.model(i).map(|n| format!("npc.{n:016X}"))
            }
            _ => key.as_ref().map(|s| format!("key.{s}")),
        }
        .unwrap_or_default();
        Self {
            id,
            label,
            entry,
            folder: false,
            area,
            group: 0,
            key,
        }
    }
    fn favorite(id: String, favorite: &npc::FavoriteRecord) -> Self {
        Self {
            id,
            label: favorite.name.clone(),
            entry: Entry::Open(ExtraPage::NpcHistory),
            folder: false,
            area: CHARACTER,
            group: 3,
            key: None,
        }
    }
    fn dynamic(state: &State, id: &str) -> Option<Self> {
        if retired_shortcut_id(id) { return None; }
        if unified_shortcut_valid(id) {
            if let Some(item) = f4_map::lookup(state, id) {
                return Some(Self::new(state, &item));
            }
            let label = unified_shortcut_label(state, id)?;
            return Some(if id.starts_with("appearance.") {
                Self::appearance(id.into(), label, false)
            } else {
                Self::crew(id.into(), label, false)
            });
        }
        if id.starts_with("gun.") {
            let label = gallery::f4_gun(state, id)?;
            return Some(Self {
                id: id.into(),
                label,
                entry: Entry::Open(ExtraPage::NamedWeapons),
                folder: false,
                area: GEAR,
                group: 0,
                key: Some(id.into()),
            });
        }
        if id.starts_with("npc.") {
            // 保留旧固定项的原始键；展示与执行只读取当前精确外观的收藏记录。
            return npc_favorite_for_link(&state.v3, id)
                .map(|favorite| Self::favorite(id.to_owned(), favorite));
        }
        let key = id.strip_prefix("key.")?;
        if unified_shortcut_valid(key) {
            return Self::dynamic(state, key);
        }
        if key.starts_with("gun.") {
            return Self::dynamic(state, key);
        }
        let entry = shortcuts::resolve(state, key)?;
        let (label, area) = match entry {
            Entry::Existing(Choice::Spawn(i)) => (
                vehicle_label(&state.models[i], state.v3.prefs.english),
                VEHICLE,
            ),
            Entry::Existing(Choice::Give(i)) => (state.items[i].1.clone(), GEAR),
            Entry::Existing(Choice::Go(Goal::Spot(point))) => (
                state.places.iter().find(|p| p.at == point)?.name.clone(),
                TRAVEL,
            ),
            Entry::Existing(Choice::MandyOutfit(i)) => {
                (item(Screen::MandyOutfits, i, &list(state)).0, CHARACTER)
            }
            _ => (String::new(), CHARACTER),
        };
        Some(Self::raw(state, label, entry, area))
    }
    fn local(id: &str, label: String, folder: bool) -> Self {
        Self {
            id: id.into(),
            label,
            entry: Entry::Existing(Choice::Nothing),
            folder,
            area: SETTINGS,
            group: 2,
            key: None,
        }
    }
    fn appearance(id: String, label: String, folder: bool) -> Self {
        let key = (!folder && unified_shortcut_valid(&id)).then(|| id.clone());
        Self {
            id,
            label,
            entry: Entry::Existing(Choice::Nothing),
            folder,
            area: CHARACTER,
            group: 1,
            key,
        }
    }
    fn crew(id: String, label: String, folder: bool) -> Self {
        let key = (!folder && unified_shortcut_valid(&id)).then(|| id.clone());
        Self {
            id,
            label,
            entry: Entry::Existing(Choice::Nothing),
            folder,
            area: CREW,
            group: 0,
            key,
        }
    }
    fn planned(&self) -> bool {
        self.entry == Entry::Existing(Choice::Nothing)
            && !self.folder
            && self.key.is_none()
            && !self.id.is_empty()
            && self.id != "damage"
            && !self.id.starts_with("audit.")
            && !appearance_route(&self.id)
            && !crew_route(&self.id)
            && !mod_menu::dynamic_id(&self.id)
            && !enterprise::supported(&self.id)
    }
    fn chord(&self, m: &Menu) -> Option<Chord> {
        m.bindings
            .index(self.key.as_deref()?)
            .and_then(|i| m.bindings.get(i))
    }
    fn active(&self, state: &State) -> bool {
        let m = &state.v3;
        if let Some((row, _, _)) = mod_menu::display(m, self) { return row.on; }
        match self.id.as_str() {
            "remember" | "more_damage" | "one_hit_kill" | "vehicle_complete" => false,
            "damage" => f4_map::damage_active(m),
            "identity" | "auto_drive" => render_entry(state, String::new(), self.entry).0.on,
            "power" | "traffic" | "pedestrians" => {
                options(m, self.entry).is_some_and(|(i, _)| i > 0)
            }
            _ if matches!(self.entry, Entry::Trainer(key) if trainer::v21_names(key).is_some()) => {
                options(m, self.entry).is_some_and(|(i, _)| i != dial_default(self.entry))
            }
            _ => requested(m, self.entry) == Some(true),
        }
    }
    fn actionable(&self) -> bool {
        if mod_menu::dynamic_id(&self.id) { return self.key.is_some(); }
        !self.id.is_empty()
            && self.id != "auto_spawn_tracker"
            && !self.id.starts_with("ui_")
            && !self.id.starts_with("audit.")
            && (self.key.is_some()
                || (!self.id.starts_with("appearance.") && !self.id.starts_with("crew.")))
    }
    fn hideable(&self) -> bool {
        if mod_menu::dynamic_id(&self.id) { return false; }
        !self.id.is_empty()
            && !self.id.starts_with("ui_")
            && !self.id.starts_with("audit.")
            && !self.id.starts_with("appearance.")
            && !self.id.starts_with("crew.")
            && self.id != "remember"
            && self.id != body_editor::FOLDER
    }
    fn tag(&self, m: &Menu) -> String {
        if m.f4.layout.hidden.contains(&self.id) {
            let (zh, en) = archive_reason(&self.id);
            return format!("{} · {}", m.tr("已归档", "Archived"), m.tr(zh, en));
        }
        if self.planned() {
            return m.tr("待适配", "Needs adaptation").into();
        }
        if m.f4.inventory_content() {
            return m.tr("保留显示", "Visible").into();
        }
        if m.f4.area != HOME && m.f4.layer().query.is_none() {
            return String::new();
        }
        let en = m.prefs.english;
        let a = f4_map::tabs(en);
        let group = f4_map::groups(self.area, en);
        let index = f4_map::visible_areas().iter().position(|&area| area == self.area).unwrap_or(0);
        if self.area != 0 {
            format!(
                "{} / {}",
                a[index],
                group.get(self.group).map_or("", String::as_str)
            )
        } else {
            a[index].clone()
        }
    }
}

fn normal(state: &State) -> bool {
    state.stack.len() == 1 && state.v3.nav.view == View::Section
}

struct Sheet {
    rows: Vec<Link>,
    cursor: Cursor,
    title: String,
    meta: F4Frame,
    native: bool,
}
fn ordered(state: &State, items: &[f4_map::Item], ids: &[String]) -> Vec<Link> {
    ids.iter()
        .filter(|id| !retired_squad_id(id))
        .filter_map(|id| {
            items
                .iter()
                .find(|x| x.id == id)
                .map(|x| Link::new(state, x))
                .or_else(|| Link::dynamic(state, id))
        })
        .collect()
}

fn home(state: &State, items: &[f4_map::Item]) -> [Vec<Link>; 3] {
    let m = &state.v3;
    let mut pins = ordered(state, items, &m.f4.layout.pins);
    pins.retain(|link| !m.f4.layout.hidden.contains(&link.id));
    let active = items
        .iter()
        .map(|x| Link::new(state, x))
        .filter(|x| x.active(state))
        .collect();
    let mut bound: Vec<_> = m
        .bindings
        .assigned()
        .filter(|(_, key, _)| !retired_shortcut_id(key))
        .map(|(i, key, chord)| {
            let entry = shortcuts::resolve(state, key);
            let mut link = items
                .iter()
                .find(|it| Some(it.entry) == entry && !it.folder)
                .map(|it| Link::new(state, it))
                .or_else(|| Link::dynamic(state, &format!("key.{key}")))
                .unwrap_or_else(|| {
                    Link::raw(
                        state,
                        shortcuts::label(state, i),
                        Entry::Existing(Choice::Nothing),
                        0,
                    )
                });
            link.key = Some(key.into());
            (chord.to_string(), link)
        })
        .collect();
    bound.sort_by_cached_key(|(key, _)| {
        key.strip_prefix('F')
            .and_then(|x| x.parse::<u8>().ok())
            .map_or_else(|| key.clone(), |v| format!("F{v:02}"))
    });
    [
        pins,
        active,
        bound.into_iter().map(|(_, link)| link).collect(),
    ]
}
// 覆盖层保持游戏前台焦点。只在编辑搜索框时使用拼音索引，不向系统注册输入法或键盘钩子。
pub(super) fn phonetic(text: &str, q: &str) -> bool {
    if q.len() < 2 || !q.bytes().all(|c| c.is_ascii_lowercase()) || text.is_ascii() {
        return false;
    }
    static READINGS: LazyLock<std::collections::HashMap<char, &'static str>> =
        LazyLock::new(|| {
            include_str!("../data/f4-pinyin.txt")
                .lines()
                .filter(|s| !s.starts_with('#'))
                .filter_map(|s| {
                    let mut it = s.chars();
                    let ch = it.next()?;
                    Some((ch, it.as_str()))
                })
                .collect()
        });
    let mut full = String::with_capacity(text.len());
    let mut initials = String::with_capacity(text.len() / 3);
    for c in text.chars() {
        if let Some(p) = READINGS.get(&c) {
            full.push_str(p);
            initials.push(p.as_bytes()[0] as char)
        } else if c.is_whitespace() {
            full.push(' ');
            initials.push(' ')
        }
    }
    full.contains(q) || initials.contains(q)
}

fn search(state: &State, query: &str) -> Vec<Link> {
    let m = &state.v3;
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    let mut result = Vec::new();
    for it in f4_map::all(state) {
        if it.id == "vehicle_complete" {
            continue;
        }
        let link = Link::new(state, &it);
        let alias = match it.id {
            "police_support" => "增援 派遣 呼叫警援",
            "cars" => "刷车 载具目录",
            "god" => "无敌模式",
            "bank" => "银行 活期",
            "timer" => "电钻 内窥镜 任务计时",
            "waypoint" => "标点 地图目的地",
            "ammo" => "子弹",
            _ => "",
        };
        let key = link.chord(m).map_or_else(String::new, |ch| ch.to_string());
        if [
            &it.label,
            &it.alias,
            it.id,
            &it.id.replace('_', " "),
            alias,
            &key,
        ]
        .iter()
        .any(|s| s.to_lowercase().contains(&needle) || phonetic(s, &needle))
        {
            result.push(link)
        }
    }
    for (id, label, entry) in gallery::f4_search(state, &needle) {
        let mut link = Link::raw(state, label, entry, VEHICLE);
        if id.starts_with("gun.") {
            link.key = Some(id.clone());
            link.id = id;
            link.area = GEAR
        }
        result.push(link)
    }
    for (i, key, ch) in m.bindings.assigned() {
        if retired_shortcut_id(key) { continue; }
        if ch.to_string().to_lowercase().contains(&needle)
            && !result.iter().any(|x| x.key.as_deref() == Some(key))
        {
            let mut link = Link::dynamic(state, &format!("key.{key}")).unwrap_or_else(|| {
                Link::raw(
                    state,
                    shortcuts::label(state, i),
                    Entry::Existing(Choice::Nothing),
                    0,
                )
            });
            link.key = Some(key.into());
            result.push(link)
        }
    }
    for favorite in m.npc.favorites() {
        let model = format!("{:016X}", favorite.model);
        if [&favorite.name, &model]
            .iter()
            .any(|label| label.to_lowercase().contains(&needle) || phonetic(label, &needle))
        {
            result.push(Link::favorite(
                format!("npc.favorite.{:016X}", favorite.id),
                favorite,
            ));
        }
    }
    if let Ok(catalog) = wardrobe_catalog_shared() {
        for item in catalog.items.iter().filter(|item| {
            let hash = format!("{:08X}", item.part.hash);
            let label = wardrobe_category(m, &item.category);
            [&item.name, &hash, &label]
                .iter()
                .any(|value| value.to_lowercase().contains(&needle) || phonetic(value, &needle))
        }) {
            result.push(wardrobe_link(m, catalog.model, catalog.epoch(), item));
        }
    }
    result.sort_by_key(|x| {
        (
            !x.chord(m)
                .is_some_and(|k| k.to_string().eq_ignore_ascii_case(&needle)),
            x.label.to_lowercase() != needle,
        )
    });
    result
}
fn transport_action(id: &str) -> Option<squad::Action> {
    Some(match id {
        "crew_transport" => squad::Action::DispatchTransport,
        "crew_destination" => squad::Action::SetDestination,
        "crew_board" => squad::Action::BoardTransport,
        "crew_ride" => squad::Action::RideTransport,
        "crew_takeover" => squad::Action::Takeover,
        _ => return None,
    })
}

fn transport_allowed(action: &squad::Action, transport: squad::TransportSnapshot) -> bool {
    use squad::TransportPhase::*;
    match action {
        squad::Action::DispatchTransport => matches!(transport.phase, None | Manual | Unconfirmed),
        squad::Action::SetDestination => true,
        squad::Action::BoardTransport => transport.phase == Arrived,
        squad::Action::RideTransport => {
            transport.destination && matches!(transport.phase, Boarded | Reached)
        }
        squad::Action::Takeover => matches!(transport.phase, Boarded | Riding | Reached),
        _ => false,
    }
}

fn transport_phase_text(phase: squad::TransportPhase) -> (&'static str, &'static str) {
    use squad::TransportPhase::*;
    match phase {
        None => ("暂无接送载具", "No transport"),
        Preparing => ("车组准备中", "Preparing"),
        Approaching => ("正在驶来", "Approaching"),
        Arrived => ("已到场", "Arrived"),
        Boarding => ("正在上车", "Boarding"),
        Boarded => ("已乘车", "Boarded"),
        Riding => ("行驶中", "En route"),
        Reached => ("已抵达", "Reached"),
        TakingOver => ("正在交接驾驶", "Handing over"),
        Manual => ("已接管驾驶", "Manual driving"),
        Unconfirmed => ("等待载具状态", "Transport state pending"),
    }
}

fn member_action(id: &str) -> Option<squad::Action> {
    let (operation, key) = id.strip_prefix("crew.")?.split_once('.')?;
    if key.len() != 16 {
        return None;
    }
    let member = u64::from_str_radix(key, 16).ok()?;
    if member == 0 {
        return None;
    }
    Some(match operation {
        "summon" => squad::Action::Summon(member),
        "follow" => squad::Action::Follow(member),
        "standby" => squad::Action::Standby(member),
        "board" => squad::Action::Board(member),
        "dismiss" => squad::Action::Dismiss(member),
        _ => return None,
    })
}

pub(super) fn retired_squad_id(id: &str) -> bool {
    let id = id.strip_prefix("key.").unwrap_or(id);
    crate::menu_keys::squad_disabled()
        && (id.starts_with("crew_") || id.starts_with("crew.")
            || id == "crime_native" || id.starts_with("crime_native.") || id.starts_with("crime."))
}

pub(super) fn retired_shortcut_id(id: &str) -> bool {
    retired_squad_id(id) || mod_menu::retired_career_id(id)
}

pub(super) fn unified_shortcut_valid(id: &str) -> bool {
    if retired_squad_id(id) { return false; }
    matches!(
        id,
        "appearance_read"
            | "appearance_recover"
            | "crew_recruit_aim"
            | "crew_op_start"
            | "crew_op_end"
            | "crew.invest.equipment"
            | "crew.invest.intel"
            | "crew.invest.logistics"
            | "appearance.catalog_read"
            | "appearance.preview_keep"
            | "appearance.preview_cancel"
    ) || appearance_id(id, "appearance.apply.").is_some_and(|id| id != 0)
        || part_action(id).is_some()
        || member_action(id).is_some()
        || transport_action(id).is_some()
        || matches!(
            wardrobe_action(id),
            Some(appearance::Action::FavoriteCatalogPart(..))
        )
}

pub(super) fn unified_shortcut_label(state: &State, id: &str) -> Option<String> {
    if !unified_shortcut_valid(id) {
        return None;
    }
    if let Some(item) = f4_map::lookup(state, id) {
        return Some(item.label);
    }
    let m = &state.v3;
    if let Some((row, _)) = enterprise::render(m, id) {
        return Some(row.name);
    }
    if let Some(action) = wardrobe_action(id) {
        return Some(match action {
            appearance::Action::ReadCatalog => m.tr("刷新衣柜目录", "Refresh wardrobe").into(),
            appearance::Action::KeepPreview => m.tr("确认试穿", "Keep preview").into(),
            appearance::Action::CancelPreview => m.tr("取消试穿", "Cancel preview").into(),
            appearance::Action::FavoriteCatalogPart(_, part) => format!(
                "{} · {}",
                m.tr("收藏款式", "Favorite style"),
                part_label(m, part)
            ),
            _ => return None,
        });
    }
    if let Some(preset_id) = appearance_id(id, "appearance.apply.") {
        let preset = appearance::presets()
            .into_iter()
            .find(|p| p.id == preset_id)?;
        return Some(format!(
            "{} · {}",
            m.tr("应用外观", "Apply appearance"),
            preset.name
        ));
    }
    if let Some(action) = part_action(id) {
        let (label, part) = match action {
            appearance::Action::FavoritePart(_, p) => (m.tr("收藏部件", "Favorite part"), p),
            appearance::Action::UnfavoritePart(_, p) => (m.tr("取消收藏", "Remove favorite"), p),
            appearance::Action::ApplyPart(_, p) => (m.tr("应用部件", "Apply part"), p),
            appearance::Action::RemovePart(_, p) => (m.tr("移除部件", "Remove part"), p),
            appearance::Action::SetVariant(_, p, _) => (m.tr("切换变体", "Change variant"), p),
            _ => return None,
        };
        return Some(format!("{label} · {}", part_label(m, part)));
    }
    let (label, member_id) = match member_action(id)? {
        squad::Action::Summon(id) => (m.tr("召唤", "Summon"), id),
        squad::Action::Follow(id) => (m.tr("跟随", "Follow"), id),
        squad::Action::Standby(id) => (m.tr("待命", "Stand by"), id),
        squad::Action::Board(id) => (m.tr("乘车", "Board"), id),
        squad::Action::Dismiss(id) => (m.tr("遣散", "Dismiss"), id),
        _ => return None,
    };
    let member = squad::members()
        .into_iter()
        .find(|member| member.id == member_id)?;
    Some(format!("{label} · {}", member.name))
}

pub(super) fn execute_unified_shortcut(state: &mut State, base: usize, id: &str) {
    if retired_shortcut_id(id) { return; }
    if id == "crew_recruit_aim" {
        recruit_aim(state);
        return;
    }
    if mod_menu::execute(&mut state.v3, id, None) { return; }
    if enterprise::supported(id) {
        enterprise::activate(state, base, id, None);
        return;
    }
    if let Some(action) = wardrobe_action(id) {
        if wardrobe_action_ready(id) {
            let _ = appearance_request(&mut state.v3, action);
        } else {
            state
                .v3
                .notice("请等待衣柜状态就绪", "Wait for the wardrobe state");
        }
        return;
    }
    if let Some(action) = transport_action(id) {
        if squad::status() == squad::Status::Ready
            && squad::transport_available()
            && transport_allowed(&action, squad::transport())
        {
            let _ = crew_request(&mut state.v3, action);
        } else {
            state.v3.notice(
                "接送指令等待当前状态",
                "Transport action unavailable in current state",
            );
        }
        return;
    }
    if let Some(action) = member_action(id) {
        let member = squad::members().into_iter().find(|member| {
            Some(member.id)
                == id
                    .rsplit_once('.')
                    .and_then(|(_, value)| u64::from_str_radix(value, 16).ok())
        });
        if squad::status() == squad::Status::Ready
            && (!matches!(action, squad::Action::Summon(_))
                || squad::active_count().is_some_and(|count| count < 3))
            && member.is_some_and(|member| crew_allowed(id, member.phase))
        {
            let _ = crew_request(&mut state.v3, action);
        } else {
            state.v3.notice(
                "小队成员当前无法执行",
                "Squad member unavailable for this order",
            );
        }
        return;
    }
    let menu = &mut state.v3;
    if !appearance_ready(appearance::status(), id) {
        let (zh, en) = appearance_status_text(appearance::status());
        menu.notice(zh, en);
        return;
    }
    let action = match id {
        "appearance_read" => Some(appearance::Action::Read),
        "appearance_recover" => Some(appearance::Action::Restore),
        _ => appearance_id(id, "appearance.apply.")
            .map(appearance::Action::Apply)
            .or_else(|| part_action(id).filter(part_available)),
    };
    if let Some(action) = action {
        let _ = appearance_request(menu, action);
    } else {
        menu.notice(
            "请重新读取兼容角色外观",
            "Refresh matching character appearance",
        );
    }
}

#[cfg(test)]
thread_local! {
    static WARDROBE_FIXTURE: std::cell::RefCell<Option<std::sync::Arc<appearance::CatalogSnapshot>>> = const { std::cell::RefCell::new(None) };
}

fn wardrobe_catalog_shared()
-> Result<std::sync::Arc<appearance::CatalogSnapshot>, appearance::Status> {
    #[cfg(test)]
    if let Some(fixture) = WARDROBE_FIXTURE.with(|slot| slot.borrow().clone()) {
        return Ok(fixture);
    }
    appearance::catalog_shared()
}

const WARDROBE_PAGE_SIZE: usize = 96;
const WARDROBE_CATEGORIES: &[(&str, &str, &str)] = &[
    ("tops", "上装", "Tops"),
    ("bottoms", "下装", "Bottoms"),
    ("headwear", "帽子", "Headwear"),
    ("eyewear", "眼镜", "Eyewear"),
    ("footwear", "鞋履", "Footwear"),
    ("accessories", "配饰", "Accessories"),
    ("outfits", "套装", "Outfits"),
    ("hair", "发型", "Hair"),
    ("body", "身体与妆容", "Body and makeup"),
    ("other", "其他部件", "Other"),
];

fn wardrobe_category(m: &Menu, id: &str) -> String {
    WARDROBE_CATEGORIES
        .iter()
        .find(|(key, _, _)| *key == id)
        .map_or_else(
            || m.tr("其他部件", "Other").into(),
            |(_, zh, en)| m.tr(zh, en).into(),
        )
}

fn wardrobe_link(m: &Menu, model: u64, epoch: u64, item: &appearance::CatalogItem) -> Link {
    let label = if item.name.is_empty() {
        part_label(m, item.part)
    } else {
        item.name.clone()
    };
    Link::appearance(
        format!(
            "appearance.catalog_item.{}.{epoch:016X}",
            part_key(model, item.part)
        ),
        label,
        true,
    )
}

fn wardrobe_target(key: &str) -> Option<(u64, appearance::Part, u64)> {
    let (key, epoch) = key.rsplit_once('.')?;
    if epoch.len() != 16 {
        return None;
    }
    let (model, part) = parse_part(key)?;
    let epoch = u64::from_str_radix(epoch, 16).ok()?;
    (epoch != 0).then_some((model, part, epoch))
}

fn wardrobe_action(id: &str) -> Option<appearance::Action> {
    match id {
        "appearance.catalog_read" => Some(appearance::Action::ReadCatalog),
        "appearance.preview_keep" => Some(appearance::Action::KeepPreview),
        "appearance.preview_cancel" => Some(appearance::Action::CancelPreview),
        _ => {
            let (operation, key) = id.strip_prefix("appearance.catalog_")?.split_once('.')?;
            match operation {
                "preview" => {
                    let (model, part, _) = wardrobe_target(key)?;
                    Some(appearance::Action::PreviewPart(model, part))
                }
                "favorite" => {
                    let (model, part) = parse_part(key)?;
                    Some(appearance::Action::FavoriteCatalogPart(model, part))
                }
                _ => None,
            }
        }
    }
}

fn wardrobe_action_ready(id: &str) -> bool {
    if appearance::status() != appearance::Status::Ready || !appearance::catalog_available() {
        return false;
    }
    match wardrobe_action(id) {
        Some(appearance::Action::ReadCatalog) => true,
        Some(appearance::Action::KeepPreview | appearance::Action::CancelPreview) => {
            appearance::preview_active()
        }
        Some(appearance::Action::PreviewPart(model, part)) => {
            wardrobe_catalog_shared().is_ok_and(|snapshot| {
                id.strip_prefix("appearance.catalog_preview.")
                    .and_then(wardrobe_target)
                    .is_some_and(|(_, _, epoch)| epoch == snapshot.epoch())
                    && snapshot.model == model
                    && snapshot.items.iter().any(|item| item.part == part)
            })
        }
        Some(appearance::Action::FavoriteCatalogPart(model, part)) => wardrobe_catalog_shared()
            .is_ok_and(|snapshot| {
                snapshot.model == model && snapshot.items.iter().any(|item| item.part == part)
            }),
        _ => false,
    }
}

fn wardrobe_preview_links(m: &Menu) -> Vec<Link> {
    [
        ("appearance.preview_keep", "确认试穿", "Keep preview"),
        ("appearance.preview_cancel", "取消试穿", "Cancel preview"),
    ]
    .into_iter()
    .map(|(id, zh, en)| Link::appearance(id.into(), m.tr(zh, en).into(), false))
    .collect()
}

pub(super) fn native_mod_tick(state: &mut State, now: std::time::Instant) { mod_menu::tick(state, now); }
pub(super) fn wardrobe_camera_tick(state: &mut State, now: std::time::Instant, focused: bool) { mod_menu::camera_input_tick(state,now,focused); }
pub(super) fn native_body_enabled() -> bool { body_editor::enabled() }
pub(super) fn standalone_body_enabled() -> bool { body_editor::standalone() }

pub(super) fn unified_wardrobe() -> bool { mod_menu::unified_wardrobe() }
pub(super) fn native_body_tick(state: &mut State, now: std::time::Instant) {
    let menu = &mut state.v3;
    if !state.open || !menu.focused { menu.f4.leave_body(); }
    if !menu.f4.body.active() { return; }
    let previous = menu.f4.body.hit_identity();
    if let Some(completion) = menu.f4.body.tick(now) {
        if menu.f4.body_open() { menu.f4.track_mut().layers.pop(); }
        let (zh,en) = match completion {
            body_editor::Completion::Saved => ("体型调整已保存", "Body changes saved"),
            body_editor::Completion::Cancelled => ("已取消体型调整", "Body changes cancelled"),
            body_editor::Completion::Restoring => ("已退出体型编辑，等待原角色恢复", "Body editing ended; awaiting original physique restoration"),
            body_editor::Completion::Expired => ("体型编辑会话已失效，等待组件恢复", "Body session expired; awaiting restoration"),
        };
        menu.notice(zh,en);
        if !state.open { menu.start_toast(); }
        menu.revise();
    } else if menu.f4.body_open() {
        // 已绘制的滑块命中身份不随预览值更新而失效，避免快速拖动丢失最终值。
        if previous != menu.f4.body.hit_identity() { menu.revise(); }
    }
}

pub(super) fn wardrobe_preview_tick(state: &mut State) {
    if !appearance::preview_active() {
        state.v3.wardrobe_cancel_at = None;
        return;
    }
    if appearance::status() != appearance::Status::Ready {
        return;
    }
    let f = &state.v3.f4;
    let folder = f.layer().folder.as_str();
    let in_editor = state.open
        && (folder == "appearance_editor"
            || folder.starts_with("appearance.catalog.")
            || folder.starts_with("appearance.catalog_item.")
            || folder.starts_with("appearance.catalog_page."));
    let now = std::time::Instant::now();
    if !in_editor
        && state.v3.wardrobe_cancel_at.is_none_or(|last| {
            now.saturating_duration_since(last) >= std::time::Duration::from_secs(2)
        })
    {
        state.v3.wardrobe_cancel_at = Some(now);
        let _ = appearance::request(appearance::Action::CancelPreview);
    }
}

fn appearance_route(id: &str) -> bool {
    matches!(
        id,
        "appearance_read"
            | "appearance_save"
            | "appearance_presets"
            | "appearance_recover"
            | "appearance_editor"
            | "appearance_current"
            | "appearance_favorites"
    ) || id.starts_with("appearance.")
}

fn appearance_id(id: &str, prefix: &str) -> Option<u64> {
    u64::from_str_radix(id.strip_prefix(prefix)?, 16).ok()
}

fn part_key(model: u64, part: appearance::Part) -> String {
    format!("{model:016X}.{:08X}.{:08X}", part.hash, part.variant)
}

fn parse_part(key: &str) -> Option<(u64, appearance::Part)> {
    let mut fields = key.split('.');
    let model = fields.next()?;
    let hash = fields.next()?;
    let variant = fields.next()?;
    if model.len() != 16 || hash.len() != 8 || variant.len() != 8 {
        return None;
    }
    let model = u64::from_str_radix(model, 16).ok()?;
    let hash = u32::from_str_radix(hash, 16).ok()?;
    let variant = u32::from_str_radix(variant, 16).ok()?;
    (model != 0 && hash != 0 && fields.next().is_none())
        .then_some((model, appearance::Part { hash, variant }))
}

fn part_action(id: &str) -> Option<appearance::Action> {
    let (operation, key) = id.strip_prefix("appearance.part_")?.split_once('.')?;
    if operation == "variant" {
        let (current, target) = key.rsplit_once('.')?;
        if target.len() != 8 {
            return None;
        }
        let (model, part) = parse_part(current)?;
        return Some(appearance::Action::SetVariant(
            model,
            part,
            u32::from_str_radix(target, 16).ok()?,
        ));
    }
    let (model, part) = parse_part(key)?;
    Some(match operation {
        "favorite" => appearance::Action::FavoritePart(model, part),
        "unfavorite" => appearance::Action::UnfavoritePart(model, part),
        "apply" => appearance::Action::ApplyPart(model, part),
        "remove" => appearance::Action::RemovePart(model, part),
        _ => return None,
    })
}

fn part_label(m: &Menu, part: appearance::Part) -> String {
    format!(
        "{} {:08X} · {} {:08X}",
        m.tr("部件", "Part"),
        part.hash,
        m.tr("变体", "Variant"),
        part.variant
    )
}

fn part_available(action: &appearance::Action) -> bool {
    if matches!(action, appearance::Action::UnfavoritePart(..)) {
        return true;
    }
    let Some((current, parts)) = appearance::current_snapshot() else {
        return false;
    };
    match *action {
        appearance::Action::FavoritePart(model, part)
        | appearance::Action::RemovePart(model, part)
        | appearance::Action::SetVariant(model, part, _) => {
            current.model == model && parts.contains(&part)
        }
        appearance::Action::ApplyPart(model, _) => current.model == model,
        _ => false,
    }
}

fn appearance_status_text(status: appearance::Status) -> (&'static str, &'static str) {
    use appearance::Status::*;
    match status {
        Disabled => ("未启用外观组件", "Appearance module disabled"),
        Checking => ("等待外观组件就绪", "Checking appearance module"),
        Ready => ("已就绪", "Ready"),
        NoPlayer => ("等待可用角色", "Waiting for player"),
        Busy => ("组件忙碌，请稍候", "Module busy"),
        Pending => ("请求已提交，等待回执", "Request submitted; awaiting result"),
        Completed => ("已确认完成", "Confirmed complete"),
        Expired => ("请求已超时", "Request expired"),
        Empty => ("暂无外观数据", "No appearance data"),
        NotFound => ("预设不存在", "Preset not found"),
        ModelMismatch => ("角色模型与预设不匹配", "Preset model mismatch"),
        ActorChanged => ("角色已切换", "Player changed"),
        NoRestore => ("没有可恢复记录", "No restore point"),
        Invalid => ("输入无效", "Invalid input"),
        Unavailable => ("外观接口暂不可用", "Appearance unavailable"),
        ApplyFailed => ("应用外观失败", "Appearance application failed"),
        IoError => ("外观组件通信失败", "Appearance I/O error"),
        Unconfirmed => ("未确认操作结果", "Result unconfirmed"),
        PartChanged => (
            "当前部件已变化，请重新读取外观",
            "Part changed; refresh appearance",
        ),
        PartRejected => ("无法单独应用此部件", "Part edit rejected"),
    }
}

fn appearance_ready(status: appearance::Status, id: &str) -> bool {
    let part_action = id.starts_with("appearance.part_");
    (!part_action || appearance::parts_available())
        && (status == appearance::Status::Ready
            || (status == appearance::Status::NoPlayer
                && (id.starts_with("appearance.rename.")
                    || id.starts_with("appearance.part_unfavorite."))))
}

fn appearance_result(status: appearance::Status) -> appearance::Status {
    if status == appearance::Status::Ready {
        appearance::last_result().map_or(status, |receipt| receipt.state)
    } else {
        status
    }
}

fn appearance_request(m: &mut Menu, action: appearance::Action) -> Result<(), appearance::Status> {
    let result = if (m.f4.body.active() || mod_menu::native_appearance_in_use(m)) && action != appearance::Action::CancelPreview {
        Err(appearance::Status::Busy)
    } else { appearance::request(action) };
    let (zh, en) = match &result {
        Ok(()) => appearance_status_text(appearance::Status::Pending),
        Err(status) => appearance_status_text(*status),
    };
    m.notice(zh, en);
    m.keys.stop_repeat();
    m.revise();
    result
}

fn crew_route(id: &str) -> bool {
    matches!(
        id,
        "crew_roster" | "crew_recruit_aim" | "crew_recruit" | "crew_auto_summon" |
        "crew_deploy" | "crew_order" | "crew_dismiss"
    ) || id.starts_with("crew.")
        || transport_action(id).is_some()
}

fn crew_status_text(status: squad::Status) -> (&'static str, &'static str) {
    use squad::Status::*;
    match status {
        Disabled => ("未启用小队组件", "Squad module disabled"),
        Checking => ("等待小队组件就绪", "Checking squad module"),
        Ready => ("已就绪", "Ready"),
        Busy => ("请求处理中", "Request pending"),
        NoPlayer => ("等待可用角色", "Waiting for player"),
        InvalidStore => ("名册数据无法读取", "Roster data invalid"),
        Unavailable => ("小队接口暂不可用", "Squad unavailable"),
    }
}

fn crew_result_text(code: squad::ResultCode) -> (&'static str, &'static str) {
    use squad::ResultCode::*;
    match code {
        Consumed | Pending => ("请求已提交，等待回执", "Request submitted; awaiting result"),
        Ok => ("已确认完成", "Confirmed complete"),
        AlreadyRecruited => ("已在成员档案中", "Already in the roster"),
        Ordered => (
            "指令已提交，等待状态回读",
            "Order submitted; awaiting state readback",
        ),
        Expired => ("请求已超时", "Request expired"),
        Busy => ("组件忙碌，请稍候", "Module busy"),
        Unavailable => ("小队接口暂不可用", "Squad unavailable"),
        Invalid => ("输入无效或名称重复", "Invalid input or duplicate name"),
        InvalidStore => ("名册数据无法读取", "Roster data invalid"),
        ModelUnconfirmed => ("尚未确认模型", "Model unconfirmed"),
        NoPlayer => ("等待可用角色", "Waiting for player"),
        NoVehicle => ("当前没有可用载具", "No available vehicle"),
        NoSeat => ("没有可用乘客座位", "No free passenger seat"),
        NotFound => ("记录不存在", "Record not found"),
        NotLive => ("该成员未在现场", "Member not present"),
        ActorChanged => ("角色已切换", "Player changed"),
        ApplyFailed => ("外观应用失败", "Appearance application failed"),
        IoError => ("小队组件通信失败", "Squad I/O error"),
        Unconfirmed => ("未确认操作结果", "Result unconfirmed"),
    }
}

fn crew_phase_text(phase: squad::MemberPhase) -> (&'static str, &'static str) {
    use squad::MemberPhase::*;
    match phase {
        Stored => ("名册待召唤", "Stored"),
        Streaming => ("加载模型中", "Loading model"),
        Dressing => ("加载服饰中", "Loading outfit"),
        Following => ("正在跟随", "Following"),
        FollowOrdered => ("等待跟随回读", "Follow ordered"),
        Standby => ("原地待命", "Standing by"),
        StandbyOrdered => ("等待待命回读", "Standby ordered"),
        Boarding => ("正在上车", "Boarding"),
        Passenger => ("已乘车", "Passenger"),
        Leaving => ("正在下车", "Leaving"),
        DismissPending => ("遣散处理中", "Dismissing"),
        Unconfirmed => ("现场状态待确认", "Presence unconfirmed"),
    }
}

fn crew_active_count() -> String {
    squad::active_count().map_or_else(|| "–".to_owned(), |count| count.to_string())
}

fn crew_allowed(id: &str, phase: squad::MemberPhase) -> bool {
    use squad::MemberPhase::*;
    match id {
        id if id.starts_with("crew.summon.") => phase == Stored,
        id if id.starts_with("crew.follow.") || id.starts_with("crew.standby.") => {
            matches!(
                phase,
                Standby | StandbyOrdered | Following | FollowOrdered | Passenger | Leaving
            )
        }
        id if id.starts_with("crew.board.") => phase.ready_for_board(),
        id if id.starts_with("crew.dismiss.") => matches!(
            phase,
            Standby
                | StandbyOrdered
                | Following
                | FollowOrdered
                | Passenger
                | Leaving
                | DismissPending
                | Unconfirmed
        ),
        _ => false,
    }
}

fn crew_latest_text() -> (&'static str, &'static str) {
    let status = squad::status();
    if status == squad::Status::Ready {
        if let Some(receipt) = squad::last_result() {
            return crew_result_text(receipt.code);
        }
    }
    crew_status_text(status)
}

fn crew_request(m: &mut Menu, action: squad::Action) -> Result<(), (&'static str, &'static str)> {
    crew_request_result(m, squad::request(action, std::time::Instant::now()))
}

fn crew_request_result(m: &mut Menu, sent: bool) -> Result<(), (&'static str, &'static str)> {
    let result = if sent {
        Ok(())
    } else {
        let status = squad::status();
        let error = if let Some(receipt) = squad::last_result().filter(|receipt| receipt.id == 0) {
            crew_result_text(receipt.code)
        } else if status != squad::Status::Ready {
            crew_status_text(status)
        } else {
            ("请求未发送，请稍候重试", "Request not sent; retry later")
        };
        Err(error)
    };
    let (zh, en) = result
        .as_ref()
        .err()
        .copied()
        .unwrap_or(("请求已提交，等待回执", "Request submitted; awaiting result"));
    m.notice(zh, en);
    m.keys.stop_repeat();
    m.revise();
    result
}

fn recruit_aim(state: &mut State) {
    // 菜单入口与快捷键共用一次游戏端准星查询，关闭面板后才提交。
    state.v3.f4.end_edit();
    state.open = false;
    state.v3.start_toast();
    let sent = squad::request_aim_recruit(state.v3.prefs.crew_auto_summon, std::time::Instant::now());
    let _ = crew_request_result(&mut state.v3, sent);
}

fn aim_recruit_message(report: squad::AimRecruitReport) -> (String, String) {
    use squad::{AimRecruitPhase::*, ResultCode};
    let member = squad::members().into_iter().find(|member| member.id == report.member)
        .map_or_else(|| format!("#{}", report.member), |member| member.name);
    match report.phase {
        Recruiting => ("正在确认准星目标，等待招募回执".into(), "Checking aimed target; awaiting recruitment".into()),
        Recruited => (format!("已招募 {member} · 已加入成员档案"), format!("Recruited {member} · Added to roster")),
        AlreadyRecruited => (format!("{member} 已在成员档案中"), format!("{member} is already in the roster")),
        WaitingToSummon => (format!("已招募 {member} · 等待召集接口就绪"), format!("Recruited {member} · Waiting to summon")),
        Summoning => (format!("已招募 {member} · 正在召集"), format!("Recruited {member} · Summoning")),
        Summoned => (format!("已招募并召集 · {member}"), format!("Recruited and summoned · {member}")),
        Full => (format!("已招募 {member} · 小队已满，可稍后召集"), format!("Recruited {member} · Squad full; summon later")),
        RecruitFailed(code) => {
            let (zh, en) = match code {
                ResultCode::NotFound => ("准星未命中 NPC 或目标被遮挡", "No NPC hit or target obstructed"),
                ResultCode::ActorChanged | ResultCode::NotLive => ("目标已离场或状态无法确认", "Target left or could not be verified"),
                _ => crew_result_text(code),
            };
            (format!("招募未确认 · {zh}"), format!("Recruitment unconfirmed · {en}"))
        }
        SummonFailed(code) => {
            let (zh, en) = crew_result_text(code);
            (format!("已招募 {member} · 召集未确认：{zh}"), format!("Recruited {member} · Summon unconfirmed: {en}"))
        }
    }
}

pub(super) fn poll_aim_recruit(m: &mut Menu, show_toast: bool) {
    if crate::menu_keys::squad_disabled() { return; }
    let report = squad::aim_recruit_report();
    if report == m.unified_squad_aim_report {
        return;
    }
    m.unified_squad_aim_report = report;
    if let Some(report) = report {
        let (zh, en) = aim_recruit_message(report);
        if show_toast { m.start_toast(); }
        m.notice(zh, en);
        m.revise();
    }
}

fn appearance_name_frame(m: &Menu, draft: &AppearanceNameDraft) -> AppearanceNameFrame {
    let (title, description) = match draft.kind {
        AppearanceNameKind::Save => (
            m.tr("收藏当前完整外观", "Save current appearance"),
            m.tr(
                "保存当前角色的模型及套装数据。",
                "Save the current character model and outfit data.",
            ),
        ),
        AppearanceNameKind::Rename(_) => (
            m.tr("重命名外观预设", "Rename appearance preset"),
            m.tr(
                "只修改名称，保留预设标识和外观数据。",
                "Rename the preset while preserving its ID and appearance.",
            ),
        ),
        AppearanceNameKind::Recruit(_) => (
            m.tr("新增具名小队成员", "Recruit a named squad member"),
            m.tr(
                "复制已收藏的外观到独立成员名册。",
                "Copy the saved appearance into the independent squad roster.",
            ),
        ),
    };
    AppearanceNameFrame {
        native_limit: None,
        title: title.into(),
        description: description.into(),
        draft: draft.draft.clone(),
        message: draft.message.clone(),
    }
}

const INVENTORY_FILTERS: &[(&str, &str, &str)] = &[
    ("all", "全部功能", "All features"),
    ("old", "原有功能", "Existing features"),
    ("added", "新增 / 合并", "Added / merged"),
    ("on", "已开启", "Enabled"),
    ("key", "已绑键", "Bound keys"),
    ("archived", "已归档", "Archived"),
    ("repair", "待适配", "Needs adaptation"),
    ("shown", "保留显示", "Visible"),
];

fn inventory(state: &State, filter: &str) -> Vec<Link> {
    let m = &state.v3;
    f4_map::roots(state)
        .iter()
        .map(|it| Link::new(state, it))
        .filter(|link| {
            if link.id.starts_with("ui_") {
                return false;
            }
            let hidden = m.f4.layout.hidden.contains(&link.id);
            let added = link.planned()
                || appearance_route(&link.id)
                || crew_route(&link.id)
                || link.id == "dispatch_status";
            match filter {
                "old" => !added,
                "added" => added,
                "on" => link.active(state),
                "key" => link.chord(m).is_some(),
                "archived" => hidden,
                "repair" => link.planned() || ARCHIVE_REPAIR.contains(&link.id.as_str()),
                "shown" => !hidden,
                _ => true,
            }
        })
        .collect()
}

fn archive_summary(m: &Menu) -> String {
    let hidden = &m.f4.layout.hidden;
    let visible = hidden.iter().filter(|id| !retired_squad_id(id));
    let total = visible.clone().count();
    let counts = [ARCHIVE_REPAIR, ARCHIVE_LEGACY, ARCHIVE_COMPACT].map(|ids| {
        visible.clone()
            .filter(|id| ids.contains(&id.as_str()))
            .count()
    });
    format!(
        "{} {} · {} {} · {} {} · {} {} · {} {}",
        m.tr("归档", "Archived"),
        total,
        m.tr("待适配", "Adaptation"),
        counts[0],
        m.tr("旧版", "Legacy"),
        counts[1],
        m.tr("高级", "Advanced"),
        counts[2],
        m.tr("手动", "Manual"),
        total.saturating_sub(counts.iter().sum())
    )
}

impl Sheet {
    fn new(state: &State) -> Self {
        let m = &state.v3;
        let f = &m.f4;
        let t = f.track();
        let layer = t.current();
        let mut title = String::new();
        let mut meta = F4Frame {
            swap_picker: m.swap.frame(m.prefs.english),
            appearance_name: f
                .appearance_name
                .as_ref()
                .map(|draft| appearance_name_frame(m, draft))
                .or_else(|| mod_menu::text_frame(m)),
            confirm: f
                .confirmation
                .as_ref()
                .map(|(name, info, _)| (name.clone(), info.clone())),
            groups: f4_map::groups(f.area, m.prefs.english),
            group: t.group,
            ..Default::default()
        };
        let mut cursor = layer.cursor.clone();
        let native = !normal(state);
        let mut rows: Vec<Link> = if crate::menu_keys::squad_disabled()
            && (f.area == CREW || retired_squad_id(&layer.folder)) {
            Vec::new()
        } else if native {
            meta.subpage = true;
            let (screen, si) = *state.stack.last().expect("已打开菜单有根页");
            let lists = list(state);
            let (extra, idx, n) = match m.nav.view {
                View::Extra(page, i) => {
                    let (cn, en) = page_name(m, page);
                    title = m.tr(cn, en).into();
                    (Some(page), i, extra_count(m, page, &state.models))
                }
                View::Section => {
                    title = match screen {
                        ADD_ITEMS => m.tr("物品目录", "Items").into(),
                        FALLBACK_ALL_ITEMS => m.tr("全部物品", "All items").into(),
                        Screen::Credits => m.tr("关于", "About").into(),
                        Screen::MandyOutfits => m.tr("Mandy 服装", "Mandy outfits").into(),
                        Screen::Categories => m.tr("地点", "Places").into(),
                        _ => item_group(m, &super::title(screen, &lists)).to_owned(),
                    };
                    (None, si, row_count(screen, &lists))
                }
            };
            cursor = Cursor {
                index: idx,
                top: m.top,
                free: m.free,
            };
            let items = f4_map::all(state);
            (0..n)
                .filter_map(|i| {
                    let (label, entry) = extra.map_or_else(
                        || row_at(screen, i, &lists),
                        |p| extra_row(m, p, i, &state.models),
                    );
                    if screen == ADD_ITEMS && extra.is_none() && i == 0
                        || extra == Some(ExtraPage::Locked) && n > 1 && i >= 3
                    {
                        return None;
                    }
                    Some(
                        items
                            .iter()
                            .find(|it| {
                                it.entry == entry && entry != Entry::Existing(Choice::Nothing)
                            })
                            .map_or_else(
                                || Link::raw(state, label, entry, f.area),
                                |it| Link::new(state, it),
                            ),
                    )
                })
                .collect()
        } else if f.body_open() {
            meta.subpage = true;
            meta.body_slider = Some(f.body.frame(m.prefs.english));
            title = m.tr("体型调整", "Body adjustment").into();
            Vec::new()
        } else if let Some(endpoint) = mod_menu::source(f) {
            mod_menu::rows(m, endpoint, layer.query.as_deref(), &mut title, &mut meta)
        } else if let Some(q) = &layer.query {
            meta.search = Some(q.clone());
            search(state, q)
        } else if !layer.folder.is_empty() {
            meta.subpage = true;
            title = f4_map::lookup(state, &layer.folder).map_or_else(String::new, |x| x.label);
            match layer.folder.as_str() {
                "crew_invest" => [
                    "crew.invest.equipment",
                    "crew.invest.intel",
                    "crew.invest.logistics",
                ]
                .into_iter()
                .filter_map(|id| {
                    enterprise::render(m, id).map(|(row, _)| Link::crew(id.into(), row.name, false))
                })
                .collect(),
                "appearance_editor" => {
                    let mut links = vec![Link::appearance(
                        "appearance.catalog_read".into(),
                        m.tr("刷新衣柜目录", "Refresh wardrobe").into(),
                        false,
                    )];
                    links.extend(wardrobe_preview_links(m));
                    if let Ok(catalog) = wardrobe_catalog_shared() {
                        meta.receipt = format!(
                            "{} {:016X} · {} {}",
                            m.tr("模型", "Model"),
                            catalog.model,
                            catalog.items.len(),
                            m.tr("款式", "styles")
                        );
                        for (category, zh, en) in WARDROBE_CATEGORIES {
                            let count = catalog
                                .items
                                .iter()
                                .filter(|item| item.category == *category)
                                .count();
                            if count != 0 {
                                links.push(Link::appearance(
                                    format!("appearance.catalog.{category}"),
                                    m.tr(zh, en).into(),
                                    true,
                                ));
                            }
                        }
                    } else {
                        let (zh, en) = appearance_status_text(appearance::status());
                        meta.receipt = m.tr(zh, en).into();
                    }
                    links.push(Link::appearance(
                        "appearance_current".into(),
                        m.tr("当前穿戴部件", "Currently worn parts").into(),
                        true,
                    ));
                    links
                }
                "appearance_current" => {
                    title = m.tr("当前穿戴部件", "Currently worn parts").into();
                    let mut links = vec![Link::appearance(
                        "appearance_read".into(),
                        m.tr("读取当前外观", "Read current appearance").into(),
                        false,
                    )];
                    if let Some((current, parts)) = appearance::current_snapshot() {
                        meta.receipt = format!(
                            "{} {:016X} · {} {}",
                            m.tr("模型", "Model"),
                            current.model,
                            parts.len(),
                            m.tr("部件", "parts")
                        );
                        links.extend(parts.into_iter().map(|part| {
                            Link::appearance(
                                format!("appearance.part.{}", part_key(current.model, part)),
                                part_label(m, part),
                                true,
                            )
                        }));
                    }
                    links
                }
                folder
                    if folder.starts_with("appearance.catalog.")
                        || folder.starts_with("appearance.catalog_page.") =>
                {
                    let page = folder
                        .strip_prefix("appearance.catalog_page.")
                        .and_then(|value| value.rsplit_once('.'))
                        .and_then(|(category, page)| {
                            page.parse::<usize>().ok().map(|page| (category, page))
                        });
                    let category = page
                        .map(|(category, _)| category)
                        .or_else(|| folder.strip_prefix("appearance.catalog."))
                        .unwrap_or_default();
                    title = wardrobe_category(m, category);
                    let mut links = wardrobe_preview_links(m);
                    if let Ok(catalog) = wardrobe_catalog_shared() {
                        let count = catalog
                            .items
                            .iter()
                            .filter(|item| item.category == category)
                            .count();
                        let pages = count.div_ceil(WARDROBE_PAGE_SIZE);
                        meta.receipt = format!(
                            "{} {:016X} · {} {}",
                            m.tr("模型", "Model"),
                            catalog.model,
                            count,
                            m.tr("款式", "styles")
                        );
                        if let Some((_, page)) = page {
                            if page < pages {
                                title = format!("{} · {}/{}", title, page + 1, pages);
                                links.extend(
                                    catalog
                                        .items
                                        .iter()
                                        .filter(|item| item.category == category)
                                        .skip(page * WARDROBE_PAGE_SIZE)
                                        .take(WARDROBE_PAGE_SIZE)
                                        .map(|item| {
                                            wardrobe_link(m, catalog.model, catalog.epoch(), item)
                                        }),
                                );
                            }
                        } else if pages > 1 {
                            links.extend((0..pages).map(|page| {
                                let first = page * WARDROBE_PAGE_SIZE + 1;
                                let last = ((page + 1) * WARDROBE_PAGE_SIZE).min(count);
                                Link::appearance(
                                    format!("appearance.catalog_page.{category}.{page}"),
                                    format!(
                                        "{} {}/{} · {first}–{last}",
                                        m.tr("分页", "Page"),
                                        page + 1,
                                        pages
                                    ),
                                    true,
                                )
                            }));
                        } else {
                            links.extend(
                                catalog
                                    .items
                                    .iter()
                                    .filter(|item| item.category == category)
                                    .map(|item| {
                                        wardrobe_link(m, catalog.model, catalog.epoch(), item)
                                    }),
                            );
                        }
                    }
                    links
                }
                folder if folder.starts_with("appearance.catalog_item.") => {
                    let key = folder
                        .strip_prefix("appearance.catalog_item.")
                        .unwrap_or_default();
                    if let Some((model, part, epoch)) = wardrobe_target(key) {
                        let item = wardrobe_catalog_shared()
                            .ok()
                            .filter(|catalog| catalog.model == model && catalog.epoch() == epoch)
                            .and_then(|catalog| {
                                catalog.items.iter().find(|item| item.part == part).cloned()
                            });
                        title = item
                            .as_ref()
                            .map_or_else(|| part_label(m, part), |item| item.name.clone());
                        if item.is_none() {
                            meta.receipt = m
                                .tr(
                                    "当前角色或目录已变化，请返回刷新",
                                    "Character or catalog changed; return and refresh",
                                )
                                .into();
                            vec![Link::appearance(
                                "appearance.catalog_read".into(),
                                m.tr("刷新衣柜目录", "Refresh wardrobe").into(),
                                false,
                            )]
                        } else {
                            meta.receipt = format!(
                                "{} {model:016X} · {}",
                                m.tr("模型", "Model"),
                                part_label(m, part)
                            );
                            let mut links = vec![Link::appearance(
                                format!("appearance.catalog_preview.{key}"),
                                m.tr("实时试穿", "Preview on character").into(),
                                false,
                            )];
                            links.extend(wardrobe_preview_links(m));
                            let favorite = appearance::favorites_result()
                                .unwrap_or_default()
                                .contains(&appearance::Favorite { model, part });
                            links.push(Link::appearance(
                                if favorite {
                                    format!("appearance.part_unfavorite.{}", part_key(model, part))
                                } else {
                                    format!("appearance.catalog_favorite.{}", part_key(model, part))
                                },
                                if favorite {
                                    m.tr("取消收藏", "Remove favorite").into()
                                } else {
                                    m.tr("收藏款式", "Favorite style").into()
                                },
                                false,
                            ));
                            links
                        }
                    } else {
                        Vec::new()
                    }
                }
                "appearance_favorites" => {
                    let (zh, en) = appearance_status_text(appearance_result(appearance::status()));
                    let favorites = appearance::favorites_result().unwrap_or_default();
                    meta.receipt = format!(
                        "{} {} · {}",
                        m.tr("收藏", "Favorites"),
                        favorites.len(),
                        m.tr(zh, en)
                    );
                    favorites
                        .into_iter()
                        .map(|favorite| {
                            Link::appearance(
                                format!(
                                    "appearance.favorite.{}",
                                    part_key(favorite.model, favorite.part)
                                ),
                                part_label(m, favorite.part),
                                true,
                            )
                        })
                        .collect()
                }
                folder
                    if folder.starts_with("appearance.part.")
                        || folder.starts_with("appearance.favorite.") =>
                {
                    let is_favorite = folder.starts_with("appearance.favorite.");
                    let key = folder
                        .strip_prefix(if is_favorite {
                            "appearance.favorite."
                        } else {
                            "appearance.part."
                        })
                        .unwrap_or_default();
                    if let Some((model, part)) = parse_part(key) {
                        title = part_label(m, part);
                        meta.receipt = format!("{} {model:016X}", m.tr("模型", "Model"));
                        let favorites = appearance::favorites_result().unwrap_or_default();
                        let listed = favorites.contains(&appearance::Favorite { model, part });
                        let mut links = Vec::new();
                        let mut add = |op, zh, en| {
                            links.push(Link::appearance(
                                format!("appearance.part_{op}.{key}"),
                                m.tr(zh, en).into(),
                                false,
                            ))
                        };
                        if is_favorite {
                            add("apply", "应用收藏部件", "Apply favorite part");
                            add("unfavorite", "取消部件收藏", "Remove from favorites");
                        } else {
                            if listed {
                                add("unfavorite", "取消部件收藏", "Remove from favorites");
                            } else {
                                add("favorite", "收藏当前部件", "Favorite part");
                            }
                            add("remove", "移除当前部件", "Remove current part");
                            links.extend(
                                favorites
                                    .iter()
                                    .filter(|f| {
                                        f.model == model
                                            && f.part.hash == part.hash
                                            && f.part.variant != part.variant
                                    })
                                    .map(|f| {
                                        Link::appearance(
                                            format!(
                                                "appearance.part_variant.{key}.{:08X}",
                                                f.part.variant
                                            ),
                                            format!(
                                                "{} {:08X}",
                                                m.tr("切换已收藏变体", "Apply saved variant"),
                                                f.part.variant
                                            ),
                                            false,
                                        )
                                    }),
                            );
                        }
                        links
                    } else {
                        Vec::new()
                    }
                }
                "appearance_presets" => {
                    let status = appearance::status();
                    let presets = appearance::presets_result();
                    let (zh, en) = appearance_status_text(
                        presets
                            .as_ref()
                            .err()
                            .copied()
                            .unwrap_or_else(|| appearance_result(status)),
                    );
                    let presets = presets.unwrap_or_default();
                    meta.receipt = format!(
                        "{} {} · {}",
                        m.tr("预设", "Presets"),
                        presets.len(),
                        m.tr(zh, en)
                    );
                    presets
                        .into_iter()
                        .map(|preset| {
                            Link::appearance(
                                format!("appearance.preset.{:016X}", preset.id),
                                preset.name,
                                true,
                            )
                        })
                        .collect()
                }
                folder if folder.starts_with("appearance.preset.") => {
                    let id = appearance_id(folder, "appearance.preset.");
                    if let Some(preset) = appearance::presets()
                        .into_iter()
                        .find(|preset| Some(preset.id) == id)
                    {
                        title = preset.name;
                        meta.receipt = format!(
                            "{} {:016X} · {} {}",
                            m.tr("模型", "Model"),
                            preset.model,
                            preset.items,
                            m.tr("部件", "items")
                        );
                        vec![
                            Link::appearance(
                                format!("appearance.apply.{:016X}", preset.id),
                                m.tr("应用外观预设", "Apply appearance preset").into(),
                                false,
                            ),
                            Link::appearance(
                                format!("appearance.rename.{:016X}", preset.id),
                                m.tr("重命名外观预设", "Rename appearance preset").into(),
                                false,
                            ),
                        ]
                    } else {
                        title = m.tr("外观预设", "Appearance preset").into();
                        meta.receipt = m
                            .tr(
                                "预设不存在，请返回列表",
                                "Preset not found; return to the list",
                            )
                            .into();
                        Vec::new()
                    }
                }
                "crew_recruit" => {
                    let presets = appearance::presets_result();
                    let (zh, en) = presets
                        .as_ref()
                        .err()
                        .copied()
                        .map(appearance_status_text)
                        .unwrap_or_else(crew_latest_text);
                    let presets = presets.unwrap_or_default();
                    meta.receipt = format!(
                        "{} {} · {}",
                        m.tr("可选外观", "Available appearances"),
                        presets.len(),
                        m.tr(zh, en)
                    );
                    presets
                        .into_iter()
                        .map(|preset| {
                            Link::crew(
                                format!("crew.recruit.{:016X}", preset.id),
                                preset.name,
                                false,
                            )
                        })
                        .collect()
                }
                "crew_roster" | "crew_deploy" | "crew_order" | "crew_dismiss" => {
                    let members = squad::members();
                    let (zh, en) = crew_latest_text();
                    meta.receipt = format!(
                        "{} {} · {} {}/3 · {}",
                        m.tr("成员", "Members"),
                        members.len(),
                        m.tr("已召集", "Deployed"),
                        crew_active_count(),
                        m.tr(zh, en)
                    );
                    let prefix = match layer.folder.as_str() {
                        "crew_deploy" => "crew.summon.",
                        "crew_dismiss" => "crew.dismiss.",
                        _ => "crew.member.",
                    };
                    members
                        .into_iter()
                        .map(|member| {
                            Link::crew(
                                format!("{prefix}{:016X}", member.id),
                                member.name,
                                prefix == "crew.member.",
                            )
                        })
                        .collect()
                }
                folder if folder.starts_with("crew.member.") => {
                    let id = appearance_id(folder, "crew.member.");
                    if let Some(member) = squad::members()
                        .into_iter()
                        .find(|member| Some(member.id) == id)
                    {
                        title = member.name;
                        let (zh, en) = crew_phase_text(member.phase);
                        meta.receipt = format!(
                            "{} {:016X} · {}",
                            m.tr("模型", "Model"),
                            member.model,
                            m.tr(zh, en)
                        );
                        [
                            ("crew.summon.", "召唤成员", "Summon member"),
                            ("crew.follow.", "跟随玩家", "Follow player"),
                            ("crew.standby.", "原地待命", "Stand by"),
                            ("crew.board.", "乘坐当前载具", "Board current vehicle"),
                            ("crew.dismiss.", "遣散成员", "Dismiss member"),
                        ]
                        .into_iter()
                        .map(|(prefix, zh, en)| {
                            Link::crew(
                                format!("{prefix}{:016X}", member.id),
                                m.tr(zh, en).into(),
                                false,
                            )
                        })
                        .collect()
                    } else {
                        title = m.tr("成员档案", "Member roster").into();
                        meta.receipt = m
                            .tr(
                                "记录不存在，请返回名册",
                                "Member not found; return to roster",
                            )
                            .into();
                        Vec::new()
                    }
                }
                "ui_audit" => {
                    meta.receipt = archive_summary(m);
                    [
                        (
                            "audit.settings",
                            m.tr(
                                "当前启用与绑键：按实时设置读取",
                                "Enabled and bound: live settings",
                            ),
                        ),
                        (
                            "audit.repair",
                            m.tr(
                                "待适配：保留现有可操作路径",
                                "Adaptation: retain working paths",
                            ),
                        ),
                        (
                            "audit.legacy",
                            m.tr(
                                "旧版路径：原动作和收藏保留",
                                "Legacy: actions and favorites retained",
                            ),
                        ),
                        (
                            "audit.compact",
                            m.tr("高级功能：可随时恢复显示", "Advanced: restore at any time"),
                        ),
                    ]
                    .into_iter()
                    .map(|(id, label)| Link::local(id, label.into(), false))
                    .collect()
                }
                "ui_inventory" => INVENTORY_FILTERS
                    .iter()
                    .map(|(id, zh, en)| {
                        let label = format!("{}  {}", m.tr(zh, en), inventory(state, id).len());
                        Link::local(&format!("ui_inventory.{id}"), label, true)
                    })
                    .collect(),
                folder if folder.starts_with("ui_inventory.") => {
                    let filter = folder.trim_start_matches("ui_inventory.");
                    let list = inventory(state, filter);
                    title = INVENTORY_FILTERS
                        .iter()
                        .find(|(id, _, _)| *id == filter)
                        .map_or_else(String::new, |(_, zh, en)| m.tr(zh, en).into());
                    meta.receipt = format!(
                        "{} {} · {}",
                        m.tr("功能", "Features"),
                        list.len(),
                        m.tr(
                            "调整显示，保留游戏设置",
                            "Adjust visibility; game state is retained"
                        )
                    );
                    list
                }
                _ => f4_map::children(&layer.folder, state)
                    .iter()
                    .map(|it| Link::new(state, it))
                    .collect(),
            }
        } else if f.area == 0 {
            let mut lists = home(state, &f4_map::all(state));
            for (tab, list) in meta.groups.iter_mut().zip(&lists) {
                tab.push_str(&format!("  {}", list.len()))
            }
            std::mem::take(&mut lists[t.group])
        } else if f.reviewing() {
            meta.receipt = archive_summary(m);
            ordered(state, &f4_map::all(state), &f.layout.hidden)
        } else {
            if f.area == POLICE && t.group == 0 {
                let status = render_entry(state, String::new(), Entry::PoliceStatus).0;
                let batch = render_entry(state, String::new(), Entry::PoliceBatch).0;
                meta.receipt = format!("{}　·　{} {}", status.value, batch.name, batch.value);
                meta.police_summary = Some(police::dashboard(m));
            }
            f4_map::entries(f.area, t.group, state)
                .iter()
                .map(|x| Link::new(state, x))
                .collect()
        };
        rows.retain(|row| !retired_squad_id(&row.id));
        if meta.search.is_none() && !f.reviewing() && (meta.subpage || f.area != HOME) {
            rows.retain(|r| r.id == body_editor::FOLDER || !f.layout.hidden.contains(&r.id));
        }
        if rows.is_empty() && meta.empty.is_none() {
            let message = if layer.folder == "appearance_presets" {
                let (zh, en) = match appearance::presets_result() {
                    Ok(_) => (
                        "暂无已保存外观，可先收藏当前角色外观。",
                        "No saved appearances. Save the current appearance first.",
                    ),
                    Err(error) => appearance_status_text(error),
                };
                Some(m.tr(zh, en))
            } else if layer.folder == "appearance_favorites" {
                let (zh, en) = match appearance::favorites_result() {
                    Ok(_) => ("暂无部件收藏", "No saved parts"),
                    Err(error) => appearance_status_text(error),
                };
                Some(m.tr(zh, en))
            } else if layer.folder.starts_with("appearance.preset.") {
                Some(m.tr(
                    "预设已不存在，请返回列表。",
                    "Preset not found; return to the list.",
                ))
            } else if !crate::menu_keys::squad_disabled() && layer.folder == "crew_recruit" {
                let (zh, en) = match appearance::presets_result() {
                    Ok(_) => (
                        "暂无外观收藏，请先保存角色外观。",
                        "No appearance presets; save an appearance first.",
                    ),
                    Err(error) => appearance_status_text(error),
                };
                Some(m.tr(zh, en))
            } else if !crate::menu_keys::squad_disabled() && crew_route(&layer.folder) {
                let (zh, en) = if squad::status() == squad::Status::Ready {
                    if layer.folder.starts_with("crew.member.") {
                        (
                            "成员不存在，请返回名册。",
                            "Member not found; return to roster.",
                        )
                    } else {
                        (
                            "名册暂无成员，关闭菜单对准 NPC 招募，或从外观预设招募。",
                            "Roster is empty; recruit an aimed NPC or use an appearance preset.",
                        )
                    }
                } else {
                    crew_status_text(squad::status())
                };
                Some(m.tr(zh, en))
            } else if f.inventory_content() {
                Some(m.tr("当前筛选没有匹配功能。", "No features match this filter."))
            } else {
                None
            };
            if let Some(message) = message {
                meta.empty = Some((message.into(), m.tr("返回", "Back").into()));
            }
        }
        cursor.index = cursor.index.min(rows.len().saturating_sub(1));
        cursor.top = reveal(
            cursor.top,
            cursor.index,
            rows.len(),
            meta.row_capacity(),
            cursor.free,
        );
        meta.hide_enabled = rows.get(cursor.index).is_some_and(Link::hideable);
        Self {
            rows,
            cursor,
            title,
            meta,
            native,
        }
    }
    fn capacity(&self) -> usize {
        self.meta.row_capacity()
    }
    fn store(&self, state: &mut State) {
        let m = &mut state.v3;
        if self.native {
            match &mut m.nav.view {
                View::Extra(_, idx) => *idx = self.cursor.index,
                View::Section => {
                    if let Some(item) = state.stack.last_mut() {
                        item.1 = self.cursor.index
                    }
                }
            }
            m.top = self.cursor.top;
            m.free = self.cursor.free;
        } else {
            m.f4.track_mut().current_mut().cursor = self.cursor.clone();
        }
    }
}

fn display(state: &State, link: &Link) -> (Row, String, Control) {
    let m = &state.v3;
    if let Some((mut row, detail)) = enterprise::render(m, &link.id) {
        let control = if link.folder {
            row.enabled = true;
            Control::Sub
        } else if let Some(choices) = enterprise::choices(&link.id, m.prefs.english) {
            Control::Value(
                enterprise::current_choice(&m.enterprise, &link.id).unwrap_or(0),
                choices.len(),
            )
        } else if matches!(link.id.as_str(), "crew_account" | "crew_op_status") {
            Control::Info
        } else {
            Control::Run
        };
        return (row, detail, control);
    }
    if link.id == body_editor::FOLDER {
        return (Row { name: link.label.clone(), value: m.tr("进入", "Open").into(), enabled: true, on: false }, m.tr("连续调节当前主角的原生体型，保存前可实时预览。", "Preview continuous native body adjustments on the current protagonist before saving.").into(), Control::Sub);
    }
    if let Some(row) = mod_menu::display(m, link) { return row; }
    if mod_menu::dynamic_id(&link.id) {
        return (Row { name: link.label.clone(), value: m.tr("状态已变化", "Page changed").into(), enabled: false, on: false }, String::new(), Control::Info);
    }
    let e = link.entry;
    let (mut row, mut detail) = render_entry(state, link.label.clone(), e);
    if !link.label.is_empty()
        && !link.id.is_empty()
        && !matches!(
            e,
            Entry::PoliceSupport | Entry::Existing(Choice::Open(Screen::ItemPage(_)))
        )
    {
        row.name = link.label.clone();
    }
    if link.id.starts_with("npc.") && link.entry == Entry::Open(ExtraPage::NpcHistory) {
        if let Some(favorite) = npc_favorite_for_link(m, &link.id) {
            row.value = m.tr("查看收藏", "Open favorite").into();
            row.enabled = true;
            detail = format!(
                "{} {:016X} · {}",
                m.tr("模型", "Model"),
                favorite.model,
                if favorite.has_appearance() {
                    m.tr("外观已读取", "Appearance read")
                } else {
                    m.tr("外观未读取 · 仅模型", "Appearance unknown · model only")
                }
            );
        }
        return (row, detail, Control::Sub);
    }
    if crew_route(&link.id) {
        let status = squad::status();
        let (zh, en) = crew_latest_text();
        let latest = m.tr(zh, en);
        row.enabled = status == squad::Status::Ready;
        let id = link.id.as_str();
        if let Some(action) = transport_action(id) {
            let transport = squad::transport();
            let (zh, en) = transport_phase_text(transport.phase);
            row.enabled &= squad::transport_available() && transport_allowed(&action, transport);
            row.value = if status == squad::Status::Ready {
                m.tr(zh, en).into()
            } else {
                latest.into()
            };
            detail = match action {
                squad::Action::DispatchTransport => m.tr(
                    "请求附近道路上的地面接送车组。",
                    "Request ground transport on a nearby road.",
                ),
                squad::Action::SetDestination => m.tr(
                    "读取附近已加载区域的地图标记作为目的地。",
                    "Select a nearby map marker in the loaded area as destination.",
                ),
                squad::Action::BoardTransport => m.tr(
                    "接送车辆到场后上车。",
                    "Board after the transport has arrived.",
                ),
                squad::Action::RideTransport => m.tr(
                    "已上车且目的地确认后，让司机驾车前往。",
                    "Ask the driver to proceed after boarding and destination confirmation.",
                ),
                squad::Action::Takeover => m.tr(
                    "司机减速并移交驾驶座。",
                    "The driver stops and yields the driver seat.",
                ),
                _ => "",
            }
            .into();
            if transport.destination {
                detail.push_str(m.tr(" · 目的地已设置", " · Destination set"));
            }
            return (row, detail, Control::Run);
        }
        if id == "crew_recruit_aim" {
            row.value = if row.enabled { m.tr("招募", "Recruit").into() } else { latest.into() };
            detail = m.tr(
                "关闭菜单后读取准星首个命中的 NPC，建立独立成员档案。",
                "Close the menu and recruit the first NPC hit by the crosshair into the independent roster.",
            ).into();
            if let Some(report) = squad::aim_recruit_report() {
                let (zh, en) = aim_recruit_message(report);
                detail.push_str(" · ");
                detail.push_str(m.tr(&zh, &en));
            }
            return (row, detail, Control::Run);
        }
        if id == "crew_auto_summon" {
            row.enabled = true;
            row.on = m.prefs.crew_auto_summon;
            row.value = if row.on { m.tr("开启", "On").into() } else { m.tr("关闭", "Off").into() };
            detail = m.tr(
                "准星成功建立新成员档案且小队有空位时自动召集。",
                "Automatically summon a newly recruited aimed NPC when the squad has room.",
            ).into();
            let on = row.on;
            return (row, detail, Control::Switch(on));
        }
        if id == "crew_recruit" {
            row.enabled = true;
            row.value = match appearance::presets_result() {
                Ok(presets) => format!("{} {}", presets.len(), m.tr("套外观", "appearances")),
                Err(error) => {
                    let (zh, en) = appearance_status_text(error);
                    m.tr(zh, en).into()
                }
            };
            detail = format!("{} · {}", latest, m.tr("从已有外观快照创建具名成员。成员只进入独立名册。", "Create a named member from a saved appearance; the member is stored in the squad roster."));
        } else if matches!(
            id,
            "crew_roster" | "crew_deploy" | "crew_order" | "crew_dismiss"
        ) {
            row.enabled = true;
            row.value = if matches!(
                status,
                squad::Status::Ready | squad::Status::Busy | squad::Status::NoPlayer
            ) {
                if id == "crew_roster" {
                    format!("{} {} · {} {}/3", m.tr("成员", "Members"), squad::members().len(),
                        m.tr("已召集", "Deployed"), crew_active_count())
                } else {
                    format!("{} {}/3", m.tr("已召集", "Deployed"), crew_active_count())
                }
            } else {
                latest.into()
            };
            detail = format!(
                "{} · {}",
                latest,
                m.tr(
                    "只管理本组件创建的小队成员。",
                    "Manage only members created by this squad module."
                )
            );
        } else if id.starts_with("crew.recruit.") {
            if let Some(preset) = appearance::presets()
                .into_iter()
                .find(|preset| Some(preset.id) == appearance_id(id, "crew.recruit."))
            {
                row.value = if row.enabled {
                    m.tr("招募", "Recruit").into()
                } else {
                    latest.into()
                };
                detail = format!(
                    "{} {:016X} · {} {} · {}",
                    m.tr("模型", "Model"),
                    preset.model,
                    preset.items,
                    m.tr("部件", "items"),
                    latest
                );
            } else {
                row.enabled = false;
                row.value = m.tr("预设不存在", "Preset not found").into();
                detail = row.value.clone();
            }
        } else if let Some(member) = squad::members().into_iter().find(|member| {
            id.rsplit_once('.')
                .and_then(|(_, value)| u64::from_str_radix(value, 16).ok())
                == Some(member.id)
        }) {
            let (zh, en) = crew_phase_text(member.phase);
            let phase = m.tr(zh, en);
            let full = id.starts_with("crew.summon.")
                && squad::active_count().is_some_and(|count| count >= 3);
            row.enabled = link.folder || (row.enabled && !full && crew_allowed(id, member.phase));
            row.value = if full && member.phase == squad::MemberPhase::Stored {
                m.tr("小队已满", "Squad full").into()
            } else {
                phase.into()
            };
            detail = format!(
                "{} · {} {:016X} · {} · {}",
                member.name,
                m.tr("模型", "Model"),
                member.model,
                phase,
                latest
            );
        } else {
            row.enabled = false;
            row.value = m.tr("成员不存在", "Member not found").into();
            detail = row.value.clone();
        }
        return (
            row,
            detail,
            if link.folder {
                Control::Sub
            } else {
                Control::Run
            },
        );
    }
    if appearance_route(&link.id) {
        let status = appearance::status();
        let (zh, en) = appearance_status_text(appearance_result(status));
        let status_text = m.tr(zh, en);
        row.enabled = appearance_ready(status, &link.id);
        row.value = status_text.into();
        detail = match link.id.as_str() {
            id if wardrobe_action(id).is_some() => {
                row.enabled = wardrobe_action_ready(id);
                row.value = if appearance::preview_active() {
                    m.tr("试穿中", "Preview active").into()
                } else {
                    status_text.into()
                };
                match wardrobe_action(id) {
                    Some(appearance::Action::ReadCatalog) => m.tr("读取当前模型可核实的服饰与变体目录。", "Read verified clothes and variants for the current model."),
                    Some(appearance::Action::PreviewPart(..)) => m.tr("在当前角色身上实际试穿，退出衣柜可取消。", "Preview on the current character; leaving the wardrobe cancels the preview."),
                    Some(appearance::Action::KeepPreview) => m.tr("确认当前搭配；恢复原外观仍可撤销。", "Keep the current outfit; original appearance remains restorable."),
                    Some(appearance::Action::CancelPreview) => m.tr("恢复试穿前的搭配。", "Restore the outfit before preview."),
                    Some(appearance::Action::FavoriteCatalogPart(..)) => m.tr("收藏经过验证的当前模型款式。", "Save the verified style for the current model."),
                    _ => "",
                }.into()
            }
            "appearance_current" => {
                row.enabled = true;
                m.tr("管理当前穿戴的实际部件。", "Manage currently worn parts.")
                    .into()
            }
            id if id.starts_with("appearance.catalog.")
                || id.starts_with("appearance.catalog_page.")
                || id.starts_with("appearance.catalog_item.") =>
            {
                row.enabled = true;
                if let Some(category) = id.strip_prefix("appearance.catalog.") {
                    if let Ok(catalog) = wardrobe_catalog_shared() {
                        row.value = format!(
                            "{} {}",
                            catalog
                                .items
                                .iter()
                                .filter(|item| item.category == category)
                                .count(),
                            m.tr("款式", "styles")
                        );
                    }
                } else if let Some((model, part, epoch)) = id
                    .strip_prefix("appearance.catalog_item.")
                    .and_then(wardrobe_target)
                {
                    row.value = format!("{:08X}", part.variant);
                    if let Ok(catalog) = wardrobe_catalog_shared() {
                        if let Some(item) = catalog.items.iter().find(|item| {
                            catalog.model == model && catalog.epoch() == epoch && item.part == part
                        }) {
                            let source = match item.source {
                                appearance::CatalogSource::Current => {
                                    m.tr("当前穿戴", "Currently worn")
                                }
                                appearance::CatalogSource::Favorite => {
                                    m.tr("已收藏", "Saved favorite")
                                }
                                appearance::CatalogSource::ModelAsset => {
                                    m.tr("当前模型资源", "Current model asset")
                                }
                                appearance::CatalogSource::SameModelCache => {
                                    m.tr("同模型历史目录", "Same-model catalog")
                                }
                            };
                            return (
                                row,
                                format!(
                                    "{} · {} · {}",
                                    wardrobe_category(m, &item.category),
                                    part_label(m, item.part),
                                    source
                                ),
                                Control::Sub,
                            );
                        }
                    }
                }
                m.tr(
                    "浏览实际模型目录及已知变体。",
                    "Browse actual model catalog and known variants.",
                )
                .into()
            }
            "appearance_editor" => {
                row.enabled = true;
                if let Ok(catalog) = wardrobe_catalog_shared() {
                    row.value = format!("{} {}", catalog.items.len(), m.tr("款式", "styles"));
                }
                m.tr(
                    "按分类浏览当前模型的实际目录，试穿、确认或取消。",
                    "Browse the current model catalog, preview, confirm or cancel.",
                )
                .into()
            }
            "appearance_favorites" => {
                row.enabled = true;
                if let Ok(favorites) = appearance::favorites_result() {
                    row.value = format!("{} {}", favorites.len(), m.tr("项", "items"));
                }
                m.tr(
                    "管理已收藏的模型、部件和变体。",
                    "Manage saved model, part and variant combinations.",
                )
                .into()
            }
            id if id.starts_with("appearance.part.") || id.starts_with("appearance.favorite.") => {
                row.enabled = true;
                row.value = m.tr("部件详情", "Part details").into();
                link.label.clone()
            }
            id if id.starts_with("appearance.part_") => {
                row.enabled &= part_action(id).is_some_and(|action| part_available(&action));
                m.tr(
                    "使用当前读取的同模型外观数据，并核对实际变化。",
                    "Use the confirmed matching model and verify the applied change.",
                )
                .into()
            }
            "appearance_read" => {
                if let Some(current) = appearance::current() {
                    row.value = format!("{} {}", current.items, m.tr("部件", "items"));
                    format!(
                        "{} · {} {:016X} · {} {}",
                        status_text,
                        m.tr("模型", "Model"),
                        current.model,
                        current.items,
                        m.tr("部件", "items")
                    )
                } else {
                    format!(
                        "{} · {}",
                        status_text,
                        m.tr(
                            "读取可验证的当前角色模型和套装。",
                            "Read the current character model and outfit data."
                        )
                    )
                }
            }
            "appearance_save" => format!(
                "{} · {}",
                status_text,
                m.tr(
                    "具名保存当前外观快照。",
                    "Save a named appearance snapshot."
                )
            ),
            "appearance_recover" => format!(
                "{} · {}",
                status_text,
                m.tr(
                    "恢复本组件保存的原外观。",
                    "Restore the original appearance saved by this module."
                )
            ),
            "appearance_presets" => {
                row.enabled = true;
                row.value = match appearance::presets_result() {
                    Ok(presets) => format!("{} {}", presets.len(), m.tr("套", "presets")),
                    Err(error) => {
                        let (zh, en) = appearance_status_text(error);
                        m.tr(zh, en).into()
                    }
                };
                format!(
                    "{} · {}",
                    status_text,
                    m.tr(
                        "按稳定标识管理已保存外观。",
                        "Manage saved appearances using stable identifiers."
                    )
                )
            }
            id if id.starts_with("appearance.preset.") => {
                row.enabled = true;
                if let Some(preset) = appearance::presets()
                    .into_iter()
                    .find(|preset| Some(preset.id) == appearance_id(id, "appearance.preset."))
                {
                    row.value = format!("{} {}", preset.items, m.tr("部件", "items"));
                    format!(
                        "{} {:016X} · {}",
                        m.tr("模型", "Model"),
                        preset.model,
                        status_text
                    )
                } else {
                    status_text.into()
                }
            }
            id if id.starts_with("appearance.apply.") => format!(
                "{} · {}",
                status_text,
                m.tr(
                    "同模型预设由外观组件核对并应用。",
                    "The appearance module verifies and applies a compatible preset."
                )
            ),
            _ => format!(
                "{} · {}",
                status_text,
                m.tr("保留预设稳定标识。", "The preset ID is retained.")
            ),
        };
        return (
            row,
            detail,
            if link.folder {
                Control::Sub
            } else {
                Control::Run
            },
        );
    }
    if link.id == "damage" {
        row.enabled = f4_map::damage_available() || f4_map::damage_active(m);
        row.value = f4_map::damage_label(m);
        detail = m
            .tr(
                "选择普通、三倍或一击。旧快捷键可直接切换对应档位。",
                "Choose normal, triple or one hit. Existing shortcuts select their mode.",
            )
            .into();
        row.on = f4_map::damage_active(m);
        return (
            row,
            detail,
            Control::Value(trainer::DamageMode::current(m) as usize, 3),
        );
    }
    if link.folder {
        row.enabled = true;
        row.value = m.tr("进入", "Open").into();
        if let Some(lead) = match link.id.as_str() {
            "swap_lucia" => Some(0),
            "swap_jason" => Some(1),
            _ => None,
        } {
            row.value = m.swap.folder_value(lead, m.prefs.english);
            detail = m.tr("独立设置该主角的外观，保留角色身份与剧情。", "Configure this protagonist's appearance while retaining identity and missions.").into();
            return (row, detail, Control::Sub);
        }
        detail = match link.id.as_str() {
            "ui_audit" => m.tr("查看真实设置、现有快捷键及建议归档依据。没有完整触发记录的功能不推断使用频率。", "Review actual preferences, shortcuts and archive criteria. Usage frequency is unknown without complete observations."),
            "ui_inventory" => m.tr("按原有、新增、开启、绑键或归档筛选，直接调整显示范围。", "Filter existing, added, enabled, bound or archived actions; adjust visibility."),
            id if id.starts_with("ui_inventory.") => m.tr("整理功能显示范围。原开关、键位、收藏和固定状态保留。", "Adjust feature visibility while retaining game state, shortcuts, favorites and pins."),
            "mandy_legacy" => m.tr("旧版 Mandy 实体接管、专用模式及服装。", "Legacy Mandy entity control, special mode and outfits."),
            "wet" => m.tr(
                "调整全身、皮肤、头发或衣物的湿润程度。",
                "Adjust moisture for body, skin, hair or clothing.",
            ),
            "weather" => m.tr(
                "选择天气、锁定或轮换，独立调整雨量和风力。",
                "Select, lock or cycle weather. Adjust rain and wind separately.",
            ),
            "sky_type" => m.tr(
                "选择一种天气。锁定时直接替换当前天气。",
                "Choose a weather type to replace the current preset.",
            ),
            "clock" => m.tr(
                "同步本机时间、冻结时间或指定时段。",
                "Sync to local time, freeze time or choose a time of day.",
            ),
            "tod" => m.tr(
                "按三小时间隔选择，每个时段均可独立绑键。",
                "Select a three-hour preset or bind a key to it.",
            ),
            "ocean" => m.tr(
                "分别调整浪级和水位，或恢复自然海况。",
                "Adjust waves and sea level or restore the default ocean.",
            ),
            _ => m.tr(
                "将游戏时间向前或向后调一小时。",
                "Move the clock forward or back one hour.",
            ),
        }
        .into();
        return (row, detail, Control::Sub);
    }
    if link.id.starts_with("audit.") {
        row.enabled = false;
        row.value = m.tr("依据", "Rationale").into();
        let (zh, en) = match link.id.as_str() {
            "audit.settings" => (
                "整理使用当前设置和快捷键。未取得全量历史调用记录。",
                "Current settings and shortcuts are used; complete historical usage is unavailable.",
            ),
            "audit.repair" => (
                "已知待适配项可查询与恢复，当前可验证路径独立保留。",
                "Known unavailable features stay searchable; verified paths are retained separately.",
            ),
            "audit.legacy" => (
                "旧实体接管与新外观路径独立，原收藏和动作不被删除。",
                "Legacy entity control remains separate from appearance editing; existing actions and favorites stay intact.",
            ),
            _ => (
                "不常用的专项配置可归档，任何时候恢复。",
                "Specialized configuration can be archived and restored at any time.",
            ),
        };
        return (row, m.tr(zh, en).into(), Control::Info);
    }
    if matches!(
        link.id.as_str(),
        "last_clone" | "nearest" | "jason" | "lucia" | "mandy_mode" | "play_mandy"
    ) {
        detail = m.tr("接管完整实体，身份和动作随实体改变，可能影响任务。", "Control the complete entity, including its identity and animations; missions may be affected.").into();
    }
    if let Some((zh, en)) = context_block(state, e) {
        row.enabled = false;
        row.value = m.tr(zh, en).into();
        detail = row.value.clone();
    }
    let control = if e == Entry::PoliceIdentity
        && row.enabled
        && matches!(
            m.police_identity,
            police::Identity::Original | police::Identity::Officer
        ) {
        Control::Switch(row.on)
    } else if let Entry::Trainer(key) = e
        && trainer::v21_names(key).is_some()
        && let Some((v, items)) = options(m, e)
    {
        Control::Value(v, items.len())
    } else if let Some(on) = requested(m, e) {
        if e == Entry::MissionTimer
            || ![m.tr("开启", "On"), m.tr("关闭", "Off")].contains(&row.value.as_str())
        {
            Control::SwitchWithStatus(on)
        } else {
            Control::Switch(on)
        }
    } else if let Some((v, items)) = options(m, e) {
        Control::Value(v, items.len())
    } else {
        match e {
            Entry::Swap(swap::Op::Model(_)) => Control::Sub,
            Entry::Swap(_) => Control::Info,
            Entry::Open(p) => {
                match p {
                    ExtraPage::VehicleCatalog => {
                        row.value = format!("{} {}", state.models.len(), m.tr("款", "models"))
                    }
                    ExtraPage::NamedWeapons if link.id.starts_with("gun.") => {
                        row.value = m.tr("预览", "Preview").into();
                        detail = m
                            .tr(
                                "打开对应图鉴型号，查看配置和发放选项。",
                                "Preview the model and available configurations.",
                            )
                            .into();
                    }
                    ExtraPage::NamedWeapons => {
                        row.value = format!("{} {}", gallery::f4_gun_count(), m.tr("款", "models"))
                    }
                    ExtraPage::ModelLooks => {
                        row.value = format!("{} {}", m.looks.len(), m.tr("套", "looks"))
                    }
                    ExtraPage::Clothing => row.value = String::new(),
                    _ => {}
                }
                Control::Sub
            }
            Entry::Existing(Choice::Open(_)) => Control::Sub,
            Entry::PoliceStatus | Entry::PoliceBatch => Control::Info,
            Entry::Existing(Choice::Nothing) => {
                row.enabled = false;
                if !link.id.is_empty() && link.key.is_none() {
                    row.value = m.tr("待适配", "Needs adaptation").into();
                    detail = m.tr("此功能已列入统一规划，需完成对应后端与实机验证后开放。", "Planned feature. Available after its backend and in-game behavior are verified.").into();
                } else if link.key.is_some() {
                    row.value = m.tr("暂不可用", "Unavailable").into();
                    detail = m
                        .tr(
                            "可修改此快捷键，目标就绪后恢复使用。",
                            "The shortcut can be edited while this target is unavailable.",
                        )
                        .into()
                }
                Control::Info
            }
            Entry::Action(Action::AutoDrive) if row.on => Control::Stop,
            _ => Control::Run,
        }
    };
    if link.id == "auto_spawn_tracker" {
        row.enabled = false;
        row.value = m.tr("尚未开放", "Unavailable").into();
    }
    if row.name.is_empty() {
        row.name = link.key.clone().unwrap_or_else(|| link.id.clone())
    }
    (row, detail, control)
}

fn npc_history_open(m: &Menu) -> bool {
    matches!(m.nav.view, View::Extra(ExtraPage::NpcHistory, _))
}

pub(super) fn swap_picker_input(
    state: &mut State,
    chord: Option<Chord>,
    cmd: Option<Command>,
    hit: Option<Target>,
) {
    if chord.is_none() && cmd.is_none() && hit.is_none() {
        return;
    }
    let menu = &mut state.v3;
    if cmd == Some(Command::Toggle) {
        menu.swap.picker = None;
        menu.f4.cancel();
        state.open = false;
    } else if cmd == Some(Command::Back) || hit == Some(Target::SwapPickerCancel) {
        menu.swap.picker = None;
    } else if cmd == Some(Command::Confirm) || hit == Some(Target::SwapPickerApply) {
        if let Some(result) = menu.swap.apply_picker() {
            swap::report(menu, result);
        }
    } else if let Some(Target::SwapPickerChoice(row)) = hit {
        menu.swap.select_row(row);
    } else if hit == Some(Target::SwapPickerClear) {
        menu.swap.update_query(String::new());
    } else if let Some(Target::Scroll(forward)) = hit {
        menu.swap.scroll(forward);
    } else if let Some(Command::Up | Command::Down) = cmd {
        menu.swap.move_selection(cmd == Some(Command::Down));
    } else if let Some(key) = chord {
        let mut query = menu
            .swap
            .picker
            .as_ref()
            .map(|p| p.query.clone())
            .unwrap_or_default();
        if key.ctrl_only() {
            match key.key {
                b'A' => query.clear(),
                b'V' => query.extend(
                    gallery::clipboard_query()
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(64usize.saturating_sub(query.chars().count())),
                ),
                _ => {}
            }
        } else if key.plain() {
            match key.key {
                8 => {
                    query.pop();
                }
                0x2e => query.clear(),
                key if query.chars().count() < 64 => match key {
                    b'0'..=b'9' | b'A'..=b'Z' | b' ' => query.push(char::from(key)),
                    0xbd => query.push('-'),
                    0xbe => query.push('.'),
                    _ => {}
                },
                _ => {}
            }
        }
        menu.swap.update_query(query);
    }
    menu.revise();
}

fn open_npc_favorite(state: &mut State, id: u64) {
    let records = npc::history_rows(&state.v3, true);
    let Some(index) = records.iter().position(|record| record.id == id) else {
        return;
    };
    let m = &mut state.v3;
    // 当前位置的搜索层或常用固定列表保留在原 Track，返回时恢复其选择和滚动位置。
    m.f4.native_root = Some(ExtraPage::NpcHistory);
    m.f4.editing = false;
    m.nav.view = View::Extra(ExtraPage::NpcHistory, 0);
    m.f4.npc_history.favorites = true;
    m.f4.npc_history.rename = None;
    m.f4.npc_history.select(&records, index);
    m.free = false;
    m.keys.stop_repeat();
    m.revise();
}

fn npc_history_identity(favorites: bool, id: u64) -> String {
    format!(
        "npc.history.{}.{id:016X}",
        if favorites { "favorite" } else { "reading" }
    )
}

fn npc_history_view(m: &Menu, record: &npc::HistoryRecordView, favorites: bool) -> NpcHistoryRow {
    let name = if favorites {
        record
            .favorite_name
            .clone()
            .unwrap_or_else(|| record.name.clone())
    } else {
        record.name.clone()
    };
    let appearance = if record.appearance {
        m.tr("外观已读取", "Appearance read")
    } else {
        m.tr("外观未读取 · 仅模型", "Appearance unknown · model only")
    }
    .to_owned();
    let status = if favorites {
        m.tr("已收藏", "Saved").to_owned()
    } else if m.prefs.english {
        format!(
            "{} read{}{}",
            record.reads,
            if record.reads == 1 { "" } else { "s" },
            if record.live { "" } else { " · departed" }
        )
    } else {
        format!(
            "本局 {} 次{}",
            record.reads,
            if record.live { "" } else { " · 已离场" }
        )
    };
    NpcHistoryRow {
        name,
        model: format!("{:016X}", record.model),
        appearance,
        status,
        favorite: record.favorite,
        favorite_name: record.favorite_name.clone().unwrap_or_default(),
        model_only: !record.appearance,
        live: record.live && !favorites,
        can_clone: record.model != 0,
        can_switch: record.model != 0,
        can_favorite: record.model != 0,
        can_rename: record.favorite,
    }
}

fn render_npc_history(state: &State, height: i32, note: String) -> Frame {
    let m = &state.v3;
    let ui = &m.f4.npc_history;
    let records = npc::history_rows(m, ui.favorites);
    let (read_count, favorite_count) = npc::history_counts(m);
    let picked = ui.selection(&records).unwrap_or(0);
    let first = ui.window(picked, records.len());
    let visible = records.iter().skip(first).take(NPC_HISTORY_CAPACITY);
    let views: Vec<_> = visible
        .clone()
        .map(|row| npc_history_view(m, row, ui.favorites))
        .collect();
    let selected = records
        .get(picked)
        .map(|row| npc_history_view(m, row, ui.favorites));
    let rows = views
        .iter()
        .map(|row| Row {
            name: row.name.clone(),
            value: row.model.clone(),
            enabled: true,
            on: false,
        })
        .collect();
    let shortcut = m
        .bindings
        .index(NPC_QUICK_KEY)
        .and_then(|i| m.bindings.get(i))
        .map(|chord| chord.to_string());
    let ids = visible
        .map(|row| npc_history_identity(ui.favorites, row.id))
        .collect();
    let npc_frame = NpcHistoryFrame {
        favorites: ui.favorites,
        read_count,
        favorite_count,
        shortcut,
        rows: views,
        selected,
        focus: ui.focus,
        rename: ui.rename.as_ref().map(|rename| NpcRenameFrame {
            draft: rename.draft.clone(),
            message: rename.message.clone(),
        }),
    };
    Frame {
        f4: Some(F4Frame {
            subpage: true,
            ids,
            npc: Some(npc_frame),
            ..Default::default()
        }),
        height,
        total: records.len(),
        revision: m.revision,
        english: m.prefs.english,
        menu_theme: m.prefs.menu_theme,
        esp_theme: m.prefs.esp_theme,
        active_count: f4_map::all(state).iter().filter(|x| Link::new(state, x).active(state)).count(),
        tabs: f4_map::tabs(m.prefs.english),
        tab: Some(CHARACTER),
        title: m
            .tr("NPC 读取与收藏", "NPC readings and favorites")
            .to_owned(),
        rows,
        first,
        picked,
        note,
        editor: m.binding.map(|e| render_editor(state, e)),
        ..Default::default()
    }
}

pub(super) fn render(state: &State, height: i32, mut note: String) -> Frame {
    let m = &state.v3;
    if npc_history_open(m) {
        return render_npc_history(state, height, note);
    }
    let f = &m.f4;
    let mut sheet = Sheet::new(state);
    let picked = sheet.cursor.index;
    let first = sheet.cursor.top;
    let mut rows = Vec::new();
    let mut row_keys = Vec::new();
    let mut controls = Vec::new();
    let mut shortcut = None;
    let mut detail = String::new();
    for (i, link) in sheet
        .rows
        .iter()
        .enumerate()
        .skip(first)
        .take(sheet.capacity())
    {
        let (row, info, control) = display(state, link);
        let key = link.chord(m).map(|c| c.to_string());
        sheet.meta.ids.push(link.id.clone());
        let favorite = mod_menu::favorite_state(&link.id);
        sheet.meta.native_favoriteable.push(favorite.is_some());
        sheet.meta.pinned.push(favorite.unwrap_or_else(|| f.layout.pins.contains(&link.id) || mod_menu::dynamic_id(&link.id) && link.key.as_ref().is_some_and(|k| f.layout.pins.contains(k))));
        sheet.meta.hidden.push(f.layout.hidden.contains(&link.id));
        sheet
            .meta
            .tags
            .push(if sheet.meta.subpage && !f.reviewing() {
                String::new()
            } else {
                link.tag(m)
            });
        if picked == i {
            if link.key.is_some() && link.id != "auto_spawn_tracker" {
                shortcut = Some((i, key.clone()));
            }
            detail = info
                .lines()
                .filter(|s| {
                    !s.trim().is_empty()
                        && !s.starts_with("当前状态")
                        && !s.starts_with("Current state")
                })
                .collect::<Vec<_>>()
                .join(" · ");
        }
        row_keys.push(key);
        rows.push(row);
        controls.push(control);
    }
    if note == m.tr("准备就绪", "Ready") {
        note = if f.editing {
            m.tr(
                "输入拼音、代号或粘贴中文，↓ 选择结果",
                "Type or paste a name or code. Press ↓ to select a result.",
            )
        } else if f.reviewing() {
            m.tr(
                "按 Enter 或 H 调整显示，保留开关和绑键",
                "Press Enter or H to adjust visibility; game state and shortcuts stay intact",
            )
        } else {
            m.tr("点击星标固定常用功能", "Click a star to pin an action")
        }
        .into();
    }
    let balance = match m.nav.view {
        View::Extra(ExtraPage::Cash, _) => m
            .gameplay
            .cash()
            .map_or_else(String::new, |n| format!("{} / $20,000", money(n))),
        View::Extra(ExtraPage::Checking, _) => {
            render_entry(state, String::new(), Entry::CheckingBalance)
                .0
                .value
        }
        _ => String::new(),
    };
    Frame {
        f4: Some(sheet.meta),
        height,
        total: sheet.rows.len(),
        controls,
        balance,
        picker: m
            .picker
            .and_then(|(e, i)| picker_options(m, e).map(|(_, labels)| (i, labels))),
        revision: m.revision,
        english: m.prefs.english,
        menu_theme: m.prefs.menu_theme,
        esp_theme: m.prefs.esp_theme,
        active_count: f4_map::all(state).iter().filter(|x| Link::new(state, x).active(state)).count(),
        tab: Some(f.area),
        tabs: f4_map::tabs(m.prefs.english),
        title: sheet.title,
        mode: Mode::Rows,
        rows,
        first,
        picked,
        detail,
        note,
        shortcut,
        row_keys,
        editor: m.binding.map(|e| render_editor(state, e)),
        ..Default::default()
    }
}
fn reset_view(state: &mut State) {
    let m = &mut state.v3;
    gallery::reset_modal(m);
    m.nav.enter(LEGACY[m.f4.area]);
    state.stack.truncate(1);
    state.stack[0] = (MAIN[LEGACY[m.f4.area]].1, 0);
    m.top = 0;
    m.free = false;
    m.notice = None;
    m.f4.native_root = None;
    m.keys.stop_repeat();
    state.note.clear();
    m.revise();
}

fn park(state: &mut State) {
    if normal(state) {
        return;
    }
    let m = &mut state.v3;
    gallery::reset_modal(m);
    let saved_model = match m.nav.view {
        View::Extra(ExtraPage::Saved(i) | ExtraPage::Remove(i), _) => m.npc.model(i),
        _ => None,
    };
    let items = matches!(
        m.nav.view,
        View::Extra(ExtraPage::NamedWeapons | ExtraPage::Loadouts, _)
    ) || state
        .stack
        .iter()
        .any(|(s, _)| matches!(s, Screen::ItemPage(_)));
    let page = PageState {
        stack: state.stack.clone(),
        view: m.nav.view,
        top: m.top,
        free: m.free,
        browse: std::mem::take(&mut m.gallery.browse),
    };
    m.f4.track_mut().parked = Some(Parked {
        page,
        root: m.f4.native_root,
        saved_model,
        item_ids: items.then(|| state.items.iter().map(|item| item.0).collect()),
    });
}

fn resume(state: &mut State, base: usize, parked: Parked) {
    let mut page = parked.page;
    // 动态目录必须重新核对身份，不能把上一次的数组下标套在新目录上。
    if let Some(ids) = parked.item_ids {
        if base != 0 {
            open_screen(state, base, Screen::Items);
            state.stack.pop();
        }
        if ids.into_iter().ne(state.items.iter().map(|i| i.0)) {
            return;
        }
    }
    if matches!(
        page.view,
        View::Extra(ExtraPage::Saved(_) | ExtraPage::Remove(_), _)
    ) {
        page.view = parked
            .saved_model
            .and_then(|model| {
                (0..state.v3.npc.count()).find(|&i| state.v3.npc.model(i) == Some(model))
            })
            .map_or(View::Extra(ExtraPage::Favorites, 0), |i| {
                View::Extra(ExtraPage::Saved(i), 0)
            });
    }
    if page
        .stack
        .last()
        .is_some_and(|p| p.0 == Screen::MandyOutfits)
        && base != 0
    {
        open_screen(state, base, Screen::MandyOutfits);
        state.stack.pop();
    }
    if matches!(
        page.view,
        View::Extra(
            ExtraPage::Clothing | ExtraPage::ModelLooks | ExtraPage::ClothesGroup(_),
            _
        )
    ) && base != 0
    {
        avatar::refresh(state, base);
    }
    if matches!(page.view, View::Extra(ExtraPage::NamedWeapons, _)) && base != 0 {
        state.v3.start_catalog(base)
    }
    state.v3.f4.native_root = parked.root;
    state.stack = page.stack;
    state.v3.nav.view = page.view;
    state.v3.top = page.top;
    state.v3.free = page.free;
    state.v3.gallery.browse = page.browse;
}
pub(super) fn open_gun(state: &mut State, base: usize, id: &str) {
    if !gallery::f4_gun_valid(id) {
        return;
    }
    state.open = true;
    area(state, base, GEAR);
    reset_view(state);
    if base != 0 {
        open_screen(state, base, Screen::Items);
        state.stack.pop();
    }
    state.v3.f4.native_root = Some(ExtraPage::NamedWeapons);
    activate(state, base, Entry::Open(ExtraPage::NamedWeapons));
    gallery::f4_open_model(state, id);
    state.v3.revise();
}

fn area(state: &mut State, base: usize, index: usize) {
    if !f4_map::visible_areas().contains(&index) { return; }
    state.v3.f4.end_edit();
    if index == state.v3.f4.area {
        state.v3.f4.tracks[index] = Track::default()
    } else {
        if normal(state) && state.v3.f4.layer().query.is_some() {
            state.v3.f4.track_mut().layers.pop();
        }
        park(state);
    }
    state.v3.f4.area = index;
    reset_view(state);
    if let Some(saved) = state.v3.f4.track_mut().parked.take() {
        resume(state, base, saved);
    } else if index == GEAR && base != 0 {
        open_screen(state, base, Screen::Items);
        state.stack.pop();
    }
}
pub(super) fn gallery_tabs(m: &Menu) -> (Vec<String>, usize, String) {
    let names = f4_map::tabs(m.prefs.english);
    let index = f4_map::visible_areas().iter().position(|&area| area == m.f4.area).unwrap_or(0);
    let origin = names[index].clone();
    (names, m.f4.area, origin)
}
pub(super) fn gallery_nav(
    state: &mut State,
    base: usize,
    cmd: Option<Command>,
    hit: Option<Target>,
) -> bool {
    if cmd == Some(Command::Back) || hit == Some(Target::Back) {
        back(state);
        return true;
    }
    let dest = match (cmd, hit) {
        (_, Some(Target::Tab(i))) if f4_map::visible_areas().contains(&i) => Some(i),
        (_, Some(Target::Step(next))) => Some(f4_map::step_area(state.v3.f4.area, next)),
        (Some(Command::Next | Command::Prev), _) => Some(f4_map::step_area(state.v3.f4.area, cmd == Some(Command::Next))),
        (Some(Command::Tab), _) => {
            if gallery::f4_step_group(state, !key_down(0x10)) {
                return true;
            }
            let f = &state.v3.f4;
            group(
                state,
                move_selection(
                    f.track().group,
                    !key_down(0x10),
                    f4_map::groups(f.area, false).len(),
                ),
            );
            return true;
        }
        _ => None,
    };
    if let Some(i) = dest {
        area(state, base, i);
        true
    } else {
        false
    }
}
fn group(state: &mut State, index: usize) {
    let f = &mut state.v3.f4;
    f.editing = false;
    *f.track_mut() = Track {
        group: index,
        ..Default::default()
    };
    reset_view(state);
}
pub(super) fn legacy_section(state: &mut State, base: usize, index: usize) {
    let dest = [
        PLAYER, CHARACTER, VEHICLE, GEAR, TRAVEL, TRAVEL, WORLD, SETTINGS, SETTINGS, POLICE,
    ][index];
    area(state, base, dest);
    group(state, 0);
    if index == 8 || index == 5 && !state.places.is_empty() {
        open_screen(state, base, MAIN[index].1);
    }
}
fn back(state: &mut State) {
    if state.v3.f4.body_open() { state.v3.f4.body.input(Some(Command::Back), None, false); state.v3.revise(); return; }
    if normal(state) && mod_menu::back(&mut state.v3) { return; }
    let m = &mut state.v3;
    if m.nav.view != View::Section || state.stack.len() > 1 {
        if matches!(m.nav.view,View::Extra(p,_) if Some(p)==m.f4.native_root) {
            m.nav.view = View::Section;
            m.f4.native_root = None;
        } else {
            back_page(&mut m.nav, &mut state.stack);
        }
        m.free = false;
    } else if m.f4.track_mut().layers.pop().is_none() {
        state.open = false
    }
    m.f4.editing = false;
    m.keys.stop_repeat();
    m.notice = None;
    state.note.clear();
    m.revise();
}
fn start_search(state: &mut State) {
    if !normal(state) {
        reset_view(state)
    }
    let m = &mut state.v3;
    if m.f4.layer().query.is_none() {
        m.f4.track_mut().layers.push(Layer {
            query: Some(String::new()),
            ..Default::default()
        })
    }
    m.f4.editing = true;
    m.keys.stop_repeat();
    m.notice = None;
    state.note.clear();
    m.revise();
}
pub(super) fn catalog_flags(m: &Menu, id: &str) -> (bool, bool) {
    (
        m.f4.layout.pins.iter().any(|v| v == id),
        m.f4.layout.hidden.iter().any(|v| v == id),
    )
}
pub(super) fn catalog_save(state: &mut State, id: &str, pin: bool) {
    if let Some(link) = Link::dynamic(state, id) {
        save_link(&mut state.v3, &link, pin);
    }
}

fn save_link(m: &mut Menu, link: &Link, pin: bool) {
    if pin && !link.actionable() || !pin && !link.hideable() {
        m.notice("此项暂不支持调整", "This item cannot be changed");
        return;
    }
    let mut next = m.f4.layout.clone();
    let id = if mod_menu::dynamic_id(&link.id) { link.key.as_deref().unwrap_or(&link.id) } else { &link.id };
    let added = next.flip(id, pin);
    let saved = m.f4.file.as_ref().is_some_and(|p| next.save(p).is_ok());
    if !saved {
        m.notice(
            "保存常用和隐藏设置失败",
            "Could not save pins and hidden actions",
        );
        return;
    }
    m.f4.layout = next;
    let (cn, en) = match (pin, added) {
        (true, true) => ("已固定到常用", "Pinned"),
        (true, false) => ("已取消固定", "Unpinned"),
        (false, true) => (
            "已归档，设置中可恢复。开关、固定项和键位保留",
            "Archived. Restore it in Settings. State, pin and shortcut kept.",
        ),
        (false, false) => ("已恢复到原分类", "Restored to category"),
    };
    m.notice(cn, en);
    m.revise();
}

// 搜索框独占文字键，避免输入 Q、E、K 或小键盘数字时同时切页或执行。
pub(super) fn editing(
    state: &mut State,
    chord: Option<Chord>,
    cmd: Option<Command>,
    hit: Option<Target>,
) -> bool {
    if state.v3.f4.body_open() {
        if hit == Some(Target::Close) { return false; }
        let coarse = key_down(0x10);
        if state.v3.f4.body.input(cmd, hit, coarse) { state.v3.revise(); }
        return true;
    }
    if mod_menu::text_editing(state, chord, cmd, hit) { return true; }
    if state.v3.f4.appearance_name.is_some() {
        return appearance_name_editing(state, chord, cmd, hit);
    }
    if npc_history_open(&state.v3) {
        return npc_history_editing(state, chord, cmd, hit);
    }
    if hit == Some(Target::Search)
        || chord.is_some_and(|c| {
            c.ctrl_only() && c.key == b'F' || !state.v3.f4.editing && c.plain() && c.key == 0xbf
        })
    {
        start_search(state);
        return true;
    }
    if state.v3.f4.editing {
        if hit.is_some() {
            state.v3.f4.editing = false;
            return false;
        }
        if cmd == Some(Command::Back) && chord.is_none_or(|c| c.key != 0x60) {
            back(state);
            return true;
        }
        if matches!(cmd, Some(Command::Confirm | Command::Down | Command::Tab))
            && chord.is_none_or(|c| !(0x60..=0x69).contains(&c.key))
        {
            state.v3.f4.end_edit();
            state.v3.revise();
            return true;
        }
        let Some(c) = chord else { return true };
        let max_chars = if mod_menu::source(&state.v3.f4).is_some() { 40usize } else { 64usize };
        let layer = state.v3.f4.track_mut().current_mut();
        let Some(q) = layer.query.as_mut() else {
            state.v3.f4.editing = false;
            return false;
        };
        let previous = q.clone();
        if c.ctrl_only() {
            match c.key {
                b'V' => q.extend(
                    gallery::clipboard_query()
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(max_chars.saturating_sub(q.chars().count())),
                ),
                b'A' => q.clear(),
                _ => {}
            }
        } else if c.plain() {
            match c.key {
                8 => {
                    q.pop();
                }
                0x2e => q.clear(),
                key if q.chars().count() < max_chars => match key {
                    b'0'..=b'9' | b'A'..=b'Z' | b' ' => q.push(char::from(key)),
                    0x60..=0x69 => q.push(char::from(key - 0x60 + b'0')),
                    0xbd | 0x6d => q.push('-'),
                    0xbe => q.push('.'),
                    0xbf => q.push('/'),
                    0xbb | 0x6b => q.push('+'),
                    0xba => q.push(';'),
                    0xbc => q.push(','),
                    0xdb => q.push('['),
                    0xdd => q.push(']'),
                    _ => {}
                },
                _ => {}
            }
        }
        if *q != previous {
            layer.cursor = Cursor::default();
            state.v3.revise();
        }
        return true;
    }
    if hit.is_none()
        && let Some(c) = chord
        && c.plain()
        && matches!(c.key, b'P' | b'H')
    {
        let sheet = Sheet::new(state);
        if (sheet.cursor.top..sheet.cursor.top + sheet.capacity()).contains(&sheet.cursor.index)
            && let Some(row) = sheet.rows.get(sheet.cursor.index)
        {
            if !mod_menu::dynamic_id(&row.id) || cfg!(test) || crate::overlay::painted_f4_row(sheet.cursor.index)
                .is_some_and(|(revision, id)| revision == state.v3.revision && id == row.id) {
                if c.key != b'P' || !mod_menu::favorite(&mut state.v3, &row.id) { save_link(&mut state.v3, row, c.key == b'P') }
            }
        }
        return true;
    }
    false
}

fn edit_name(draft: &mut String, key: Chord) -> bool {
    edit_name_with_limit(draft, key, 40)
}

fn edit_name_with_limit(draft: &mut String, key: Chord, limit: usize) -> bool {
    let old = draft.clone();
    if key.ctrl_only() {
        match key.key {
            b'A' => draft.clear(),
            b'V' => draft.extend(
                gallery::clipboard_query()
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(limit.saturating_sub(draft.chars().count())),
            ),
            _ => {}
        }
    } else if key.plain() {
        match key.key {
            8 => {
                draft.pop();
            }
            0x2e => draft.clear(),
            k if draft.chars().count() < limit => match k {
                b'A'..=b'Z' | b'0'..=b'9' | b' ' => draft.push(char::from(k)),
                0x60..=0x69 => draft.push(char::from(k - 0x60 + b'0')),
                0xbd | 0x6d => draft.push('-'),
                0xbe => draft.push('.'),
                _ => {}
            },
            _ => {}
        }
    }
    old != *draft
}

fn appearance_name_editing(
    state: &mut State,
    chord: Option<Chord>,
    cmd: Option<Command>,
    hit: Option<Target>,
) -> bool {
    let m = &mut state.v3;
    let Some(mut draft) = m.f4.appearance_name.take() else {
        return false;
    };
    let navigation_key = chord.is_none_or(|key| !(0x60..=0x69).contains(&key.key));
    if hit == Some(Target::NpcRenameCancel) || cmd == Some(Command::Back) && navigation_key {
        m.keys.stop_repeat();
        m.revise();
        return true;
    }
    if hit == Some(Target::NpcRenameSave) || cmd == Some(Command::Confirm) && navigation_key {
        let name = draft.draft.trim().to_owned();
        if name.is_empty() {
            draft.message = m.tr("请输入显示名称", "Enter a display name").into();
        } else if name.len() > 80 {
            draft.message = m
                .tr(
                    "名称最多 80 UTF-8 字节",
                    "Name must use at most 80 UTF-8 bytes",
                )
                .into();
        } else {
            let result = match draft.kind {
                AppearanceNameKind::Save => appearance_request(m, appearance::Action::Save(name))
                    .map_err(appearance_status_text),
                AppearanceNameKind::Rename(id) => {
                    appearance_request(m, appearance::Action::Rename(id, name))
                        .map_err(appearance_status_text)
                }
                AppearanceNameKind::Recruit(preset) => {
                    crew_request(m, squad::Action::Recruit { preset, name })
                }
            };
            match result {
                Ok(()) => return true,
                Err((zh, en)) => draft.message = m.tr(zh, en).into(),
            }
        }
        m.revise();
    } else if let Some(key) = chord
        && edit_name(&mut draft.draft, key)
    {
        draft.message.clear();
        m.revise();
    }
    m.f4.appearance_name = Some(draft);
    true
}

fn npc_history_editing(
    state: &mut State,
    chord: Option<Chord>,
    cmd: Option<Command>,
    hit: Option<Target>,
) -> bool {
    let m = &mut state.v3;
    let Some(rename) = m.f4.npc_history.rename.as_mut() else {
        return false;
    };
    let navigation_key = chord.is_none_or(|key| !(0x60..=0x69).contains(&key.key));
    if hit == Some(Target::NpcRenameCancel) || cmd == Some(Command::Back) && navigation_key {
        m.f4.npc_history.rename = None;
        m.keys.stop_repeat();
        m.revise();
        return true;
    }
    if hit == Some(Target::NpcRenameSave) || cmd == Some(Command::Confirm) && navigation_key {
        let name = rename.draft.trim();
        if name.is_empty() {
            rename.message = if m.prefs.english {
                "Enter a display name"
            } else {
                "请输入显示名称"
            }
            .to_owned();
            m.revise();
            return true;
        }
        let (favorites, id, name) = (rename.favorites, rename.id, name.to_owned());
        m.f4.npc_history.rename = None;
        m.keys.stop_repeat();
        m.revise();
        let _ = npc::history_action(state, 0, favorites, id, npc::HistoryAction::Rename(name));
        return true;
    }
    if let Some(key) = chord
        && edit_name(&mut rename.draft, key)
    {
        rename.message.clear();
        m.revise();
    }
    // 重命名弹窗打开时独占所有输入，避免普通菜单操作或快捷键透传。
    true
}

fn npc_history_focus(row: Option<&NpcHistoryRow>) -> Vec<usize> {
    let mut focus = Vec::new();
    if let Some(row) = row {
        focus.push(0);
        for (i, enabled) in [
            (1, row.can_switch),
            (2, row.can_clone),
            (3, row.can_favorite),
            (4, row.can_rename),
        ] {
            if enabled {
                focus.push(i);
            }
        }
    }
    focus.extend([5, 6, 7]);
    focus
}

fn npc_history_dispatch(
    state: &mut State,
    base: usize,
    cmd: Option<Command>,
    pointer: Option<Pointer>,
) -> Option<Choice> {
    use Command::*;
    let hit = pointer
        .filter(|p| p.click && p.revision == state.v3.revision)
        .map(|p| p.target);
    if hit == Some(Target::ActivePill) {
        area(state, base, HOME);
        group(state, 1);
        return None;
    }
    if hit == Some(Target::Close) {
        state.v3.f4.end_edit();
        state.open = false;
        state.v3.keys.stop_repeat();
        state.v3.revise();
        return None;
    }
    if cmd == Some(Back) || hit == Some(Target::Back) {
        back(state);
        return None;
    }
    if let Some(dest) = match (cmd, hit) {
        (_, Some(Target::Tab(i))) if f4_map::visible_areas().contains(&i) => Some(i),
        (Some(Prev | Next), _) => Some(f4_map::step_area(state.v3.f4.area, cmd == Some(Next))),
        _ => None,
    } {
        area(state, base, dest);
        return None;
    }
    let m = &state.v3;
    let ui = &m.f4.npc_history;
    let favorites = ui.favorites;
    let records = npc::history_rows(m, favorites);
    let picked = ui.selection(&records);
    let selected = picked
        .and_then(|i| records.get(i))
        .map(|r| npc_history_view(m, r, favorites));
    if cmd == Some(Tab) {
        let options = npc_history_focus(selected.as_ref());
        let pos = options.iter().position(|&i| i == ui.focus).unwrap_or(0);
        state.v3.f4.npc_history.focus =
            options[move_selection(pos, !key_down(0x10), options.len())];
        state.v3.revise();
        return None;
    }
    let hit = hit.or_else(|| {
        if cmd == Some(Bind) {
            return Some(Target::NpcBind);
        }
        if cmd != Some(Confirm) {
            return None;
        }
        match ui.focus {
            1 => picked.map(Target::NpcSwitch),
            2 => picked.map(Target::NpcClone),
            3 => picked.map(Target::NpcFavorite),
            4 => picked.map(Target::NpcRename),
            5 => Some(Target::NpcBind),
            6 => Some(Target::NpcTab(false)),
            7 => Some(Target::NpcTab(true)),
            _ => None,
        }
    });
    if let Some(Target::NpcTab(next)) = hit {
        state.v3.f4.npc_history.favorites = next;
        let records = npc::history_rows(&state.v3, next);
        let ui = &mut state.v3.f4.npc_history;
        ui.select(&records, ui.selection(&records).unwrap_or(0));
        state.v3.revise();
        return None;
    }
    if hit == Some(Target::NpcBind) {
        let index = state.v3.bindings.register(NPC_QUICK_KEY);
        edit_binding(&mut state.v3, index);
        return None;
    }
    let picked = picked?;
    let last = records.len() - 1;
    if let Some(index) = match (cmd, hit) {
        (_, Some(Target::Row(i))) => Some(i),
        (_, Some(Target::Scroll(down))) => Some(if down {
            (picked + 3).min(last)
        } else {
            picked.saturating_sub(3)
        }),
        (Some(Up), _) => Some(picked.saturating_sub(1)),
        (Some(Down), _) => Some((picked + 1).min(last)),
        (Some(First), _) => Some(0),
        (Some(Last), _) => Some(last),
        _ => None,
    } {
        if index < records.len() {
            state.v3.f4.npc_history.select(&records, index);
            state.v3.revise();
        }
        return None;
    }
    let target = hit?;
    let (index, focus) = match target {
        Target::NpcSwitch(i) => (i, 1),
        Target::NpcClone(i) => (i, 2),
        Target::NpcFavorite(i) => (i, 3),
        Target::NpcRename(i) => (i, 4),
        _ => return None,
    };
    let record = records.get(index)?;
    let row = npc_history_view(&state.v3, record, favorites);
    if !npc_history_focus(Some(&row)).contains(&focus) {
        return None;
    }
    if matches!(target, Target::NpcClone(_) | Target::NpcSwitch(_))
        && (index != picked
            || !state.v3.focused
            || crate::overlay::painted_revision(Some(index)) != Some(state.v3.revision))
    {
        return None;
    }
    let record_id = record.id;
    state.v3.f4.npc_history.select(&records, index);
    state.v3.f4.npc_history.focus = focus;
    if matches!(target, Target::NpcRename(_)) {
        state.v3.f4.npc_history.rename = Some(NpcRenameDraft {
            favorites,
            id: record_id,
            draft: record
                .favorite_name
                .clone()
                .unwrap_or_else(|| record.name.clone())
                .chars()
                .take(40)
                .collect(),
            message: String::new(),
        });
        state.v3.keys.stop_repeat();
        state.v3.revise();
        return None;
    }
    let op = match target {
        Target::NpcSwitch(_) => npc::HistoryAction::Switch,
        Target::NpcClone(_) => npc::HistoryAction::Clone,
        Target::NpcFavorite(_) => npc::HistoryAction::ToggleFavorite,
        _ => return None,
    };
    state.v3.revise();
    npc::history_action(state, base, favorites, record_id, op)
}

fn confirmable(link: &Link) -> bool {
    matches!(
        link.entry,
        Entry::PoliceWithdraw
            | Entry::PoliceDismiss
            | Entry::Existing(Choice::AddCash(_))
            | Entry::Action(Action::CreditBuckMe(_))
    ) || matches!(
        link.id.as_str(),
        "blast" | "nuke_waypoint" | "jason_profile" | "lucia_profile"
    )
}
pub(super) fn prompt(m: &Menu, entry: Entry) -> Option<Vec<String>> {
    let (_, _, original) = m.f4.confirmation.as_ref()?;
    if *original != entry {
        return None;
    }
    Some(vec![
        m.tr("取消", "Cancel").into(),
        m.tr("确认", "Confirm").into(),
    ])
}
pub(super) fn confirm(state: &mut State, base: usize, index: Option<usize>) -> Option<Choice> {
    let (_, _, entry) = state.v3.f4.confirmation.take()?;
    if index != Some(1) {
        return None;
    }
    if let Entry::Existing(Choice::AddCash(amount)) = entry {
        credit_cash(state, base, amount);
        return None;
    }
    if entry == Entry::PoliceDismiss {
        if police::can_dismiss(&state.v3) {
            police::request_dismiss(state, base)
        }
        return None;
    }
    activate(state, base, entry)
}

pub(super) fn matches_painted(state: &State, target: Target, id: Option<&str>) -> bool {
    let Some(i) = target.f4_index() else {
        return true;
    };
    let Some(id) = id else {
        return false;
    };
    if npc_history_open(&state.v3) {
        let favorites = state.v3.f4.npc_history.favorites;
        return npc::history_rows(&state.v3, favorites)
            .get(i)
            .is_some_and(|row| npc_history_identity(favorites, row.id) == id);
    }
    Sheet::new(state).rows.get(i).is_some_and(|r| r.id == id)
}
pub(super) fn dispatch(
    state: &mut State,
    base: usize,
    cmd: Option<Command>,
    pointer: Option<Pointer>,
    painted_id: Option<&str>,
) -> Option<Choice> {
    use Command::*;
    if state.v3.f4.body_open() {
        let hit = pointer.filter(|p| p.click && p.revision == state.v3.revision).map(|p| p.target);
        if hit == Some(Target::Close) { state.v3.f4.end_edit(); state.open = false; state.v3.keys.stop_repeat(); state.v3.revise(); }
        else if state.v3.f4.body.input(cmd, hit, key_down(0x10)) { state.v3.revise(); }
        return None;
    }
    if npc_history_open(&state.v3) {
        return npc_history_dispatch(state, base, cmd, pointer);
    }
    if cmd.is_none() && pointer.is_none() {
        return None;
    }
    let hit = pointer.filter(|p| p.click).map(|p| p.target);
    if hit == Some(Target::ActivePill) {
        area(state, base, HOME);
        group(state, 1);
        return None;
    }
    if hit == Some(Target::Close) {
        state.v3.f4.end_edit();
        state.open = false;
        state.v3.keys.stop_repeat();
        state.v3.revise();
        return None;
    }
    if cmd == Some(Back) || hit == Some(Target::Back) {
        back(state);
        return None;
    }
    if mod_menu::wardrobe_control(&mut state.v3, hit, cmd) { return None; }
    if let Some(dest) = match (cmd, hit) {
        (_, Some(Target::Tab(i))) if f4_map::visible_areas().contains(&i) => Some(i),
        (Some(Prev | Next), _) => Some(f4_map::step_area(state.v3.f4.area, cmd == Some(Next))),
        _ => None,
    } {
        area(state, base, dest);
        return None;
    }
    if cmd == Some(Tab) || matches!(hit, Some(Target::Group(_))) {
        let f = &state.v3.f4;
        let count = f4_map::groups(f.area, false).len();
        let dest = match hit {
            Some(Target::Group(i)) => i,
            _ => move_selection(f.track().group, !key_down(0x10), count),
        };
        if dest < count {
            group(state, dest)
        }
        return None;
    }
    let mut sheet = Sheet::new(state);
    let len = sheet.rows.len();
    if len == 0 {
        if hit == Some(Target::Empty) || cmd == Some(Confirm) {
            if sheet.meta.search.is_some() || sheet.meta.empty.is_some() {
                back(state)
            } else if state.v3.f4.area == 0 && !sheet.meta.subpage {
                area(state, base, PLAYER)
            } else {
                area(state, base, SETTINGS);
                group(state, 1)
            }
        } else if cmd == Some(Left) && sheet.meta.subpage {
            back(state)
        }
        return None;
    }
    let cap = sheet.capacity();
    let old = sheet.cursor.index;
    let top = sheet.cursor.top;
    if let Some(Target::Scroll(forward)) = hit {
        let new = if forward {
            (top + 3).min(len.saturating_sub(cap))
        } else {
            top.saturating_sub(3)
        };
        if top != new {
            sheet.cursor.top = new;
            sheet.cursor.free = true;
            sheet.store(state);
            state.v3.revise();
        }
        return None;
    }
    if matches!(cmd, Some(Up | Down)) && mod_menu::move_window(&state.v3, old, cmd == Some(Down)) {
        return None;
    }
    let hovered_bind = (cmd == Some(Bind))
        .then(|| crate::overlay::hovered_target().and_then(Target::f4_index))
        .flatten()
        .filter(|&i| {
            i < len
                && !retired_squad_id(&sheet.rows[i].id)
                && sheet.rows[i].key.is_some()
                && sheet.rows[i].id != "auto_spawn_tracker"
        });
    let picked = match cmd {
        Some(Up | Down) => move_selection(old, cmd == Some(Down), len),
        Some(First) => 0,
        Some(Last) => len - 1,
        Some(Bind) => hovered_bind.unwrap_or(old),
        Some(Confirm | Left | Right) => old,
        _ => match pointer?.target {
            Target::Pin(i)
            | Target::Key(i)
            | Target::Configure(i)
            | Target::Row(i)
            | Target::Adjust(i, _)
                if i < len =>
            {
                i
            }
            Target::Hide(i) if i == old && hit.is_some() => i,
            _ => return None,
        },
    };
    if old != picked {
        state.v3.revise();
        state.v3.notice = None;
        state.note.clear()
    }
    sheet.cursor = Cursor {
        index: picked,
        top: reveal(top, picked, len, cap, false),
        free: false,
    };
    sheet.store(state);
    if old != picked && hit.is_none() && matches!(cmd, Some(Up | Down | First | Last)) {
        mod_menu::move_selection(&sheet.rows[picked].id);
    }
    if sheet.cursor.top != top {
        state.v3.revise();
        if cmd != Some(First) && cmd != Some(Last) && cmd != Some(Bind) {
            return None;
        }
    }
    let link = &sheet.rows[picked];
    if retired_squad_id(&link.id) { return None; }
    if mod_menu::dynamic_id(&link.id) && hit.is_some()
        && !(cfg!(test) && base == 0)
        && painted_id != Some(link.id.as_str()) {
        state.v3.revise();
        return None;
    }
    if mod_menu::dynamic_id(&link.id) && hit.is_none()
        && matches!(cmd, Some(Confirm | Left | Right | Bind))
        && !(cfg!(test) && base == 0)
        && {
            let painted = if hovered_bind.is_some() {
                crate::overlay::painted_f4_row_at(picked)
            } else {
                crate::overlay::painted_f4_row(picked)
            };
            painted.is_none_or(|(revision, id)| revision != state.v3.revision || id != link.id)
        } {
        state.v3.revise();
        return None;
    }
    if matches!(hit, Some(Target::Pin(_) | Target::Hide(_))) {
        if !matches!(hit, Some(Target::Pin(_))) || !mod_menu::favorite(&mut state.v3, &link.id) {
            save_link(&mut state.v3, link, matches!(hit, Some(Target::Pin(_))));
        }
        return None;
    }
    if cmd == Some(Bind) || matches!(hit, Some(Target::Key(_) | Target::Configure(_))) {
        if let Some(key) = &link.key
            && link.id != "auto_spawn_tracker"
        {
            let index = state.v3.bindings.register(key);
            edit_binding(&mut state.v3, index);
        }
        return None;
    }
    let direction = match (cmd, hit) {
        (_, Some(Target::Adjust(_, forward))) => Some(forward),
        (Some(Left | Right), _) => Some(cmd == Some(Right)),
        (Some(Confirm), _) | (_, Some(Target::Row(_))) => None,
        _ => return None,
    };
    if !sheet.native && state.v3.f4.reviewing() {
        save_link(&mut state.v3, link, false);
        return None;
    }
    if mod_menu::execute(&mut state.v3, &link.id, direction) { return None; }
    if enterprise::supported(&link.id) && !link.folder {
        let choice = enterprise::choices(&link.id, state.v3.prefs.english).and_then(|choices| {
            let current = enterprise::current_choice(&state.v3.enterprise, &link.id)?;
            (!choices.is_empty()).then(|| {
                (current
                    + if direction == Some(false) {
                        choices.len() - 1
                    } else {
                        1
                    })
                    % choices.len()
            })
        });
        if direction != Some(false) || choice.is_some() {
            enterprise::activate(state, base, &link.id, choice);
        }
        return None;
    }
    if link.id == "crew_auto_summon" {
        state.v3.prefs.crew_auto_summon = direction.unwrap_or(!state.v3.prefs.crew_auto_summon);
        state.v3.save();
        state.v3.revise();
        return None;
    }
    if crew_route(&link.id) && !link.folder {
        if direction == Some(false) {
            return None;
        }
        let status = squad::status();
        if status != squad::Status::Ready {
            let (zh, en) = crew_status_text(status);
            state.v3.notice(zh, en);
            return None;
        }
        let id = link.id.as_str();
        if unified_shortcut_valid(id) {
            execute_unified_shortcut(state, base, id);
            return None;
        }
        if let Some(preset_id) = appearance_id(id, "crew.recruit.") {
            if let Some(preset) = appearance::presets()
                .into_iter()
                .find(|preset| preset.id == preset_id)
            {
                let mut draft = String::new();
                for ch in preset.name.chars().take(40) {
                    if draft.len() + ch.len_utf8() > 80 {
                        break;
                    }
                    draft.push(ch);
                }
                state.v3.f4.appearance_name = Some(AppearanceNameDraft {
                    kind: AppearanceNameKind::Recruit(preset_id),
                    draft,
                    message: String::new(),
                });
                state.v3.keys.stop_repeat();
                state.v3.revise();
            } else {
                state.v3.notice(
                    "预设不存在，请返回列表",
                    "Preset not found; return to the list",
                );
            }
            return None;
        }
        return None;
    }
    if appearance_route(&link.id) && !link.folder {
        if direction == Some(false) {
            return None;
        }
        if let Some(action) = wardrobe_action(&link.id) {
            if wardrobe_action_ready(&link.id) {
                let _ = appearance_request(&mut state.v3, action);
            } else {
                state
                    .v3
                    .notice("请等待衣柜状态就绪", "Wait for the wardrobe state");
            }
            return None;
        }
        if !appearance_ready(appearance::status(), &link.id) {
            let (zh, en) = appearance_status_text(appearance::status());
            state.v3.notice(zh, en);
            return None;
        }
        if unified_shortcut_valid(&link.id) {
            execute_unified_shortcut(state, base, &link.id);
            return None;
        }
        let menu = &mut state.v3;
        match link.id.as_str() {
            "appearance_save" => {
                menu.f4.appearance_name = Some(AppearanceNameDraft {
                    kind: AppearanceNameKind::Save,
                    draft: String::new(),
                    message: String::new(),
                });
                menu.keys.stop_repeat();
                menu.revise();
            }
            id if id.starts_with("appearance.rename.") => {
                if let Some(preset) = appearance::presets()
                    .into_iter()
                    .find(|preset| Some(preset.id) == appearance_id(id, "appearance.rename."))
                {
                    menu.f4.appearance_name = Some(AppearanceNameDraft {
                        kind: AppearanceNameKind::Rename(preset.id),
                        draft: preset.name,
                        message: String::new(),
                    });
                    menu.keys.stop_repeat();
                    menu.revise();
                } else {
                    menu.notice(
                        "预设不存在，请返回列表",
                        "Preset not found; return to the list",
                    );
                }
            }
            _ => {}
        }
        return None;
    }
    if link.id.starts_with("audit.") {
        return None;
    }
    if link.id == "auto_spawn_tracker" || link.planned() {
        state
            .v3
            .notice("待适配，尚未开放", "Needs adaptation; not available yet");
        return None;
    }
    if link.folder {
        if direction == Some(false) {
            if sheet.meta.subpage || sheet.meta.search.is_some() {
                back(state)
            }
            return None;
        }
        if link.id == body_editor::FOLDER {
            area(state, base, CHARACTER);
            group(state, 2);
            state.v3.f4.track_mut().layers.push(Layer { folder: body_editor::FOLDER.into(), ..Default::default() });
            state.v3.f4.body.enter();
            reset_view(state);
            return None;
        }
        if let Some(endpoint) = mod_menu::folder_source(&link.id) && endpoint != Endpoint::Appearance { let _ = endpoint.reset(); }
        if link.id == "appearance_editor" && !mod_menu::unified_wardrobe() && wardrobe_action_ready("appearance.catalog_read") {
            let _ = appearance_request(&mut state.v3, appearance::Action::ReadCatalog);
        } else if link.id == "appearance_current"
            && appearance_ready(appearance::status(), "appearance_read")
        {
            let _ = appearance_request(&mut state.v3, appearance::Action::Read);
        }
        state.v3.f4.track_mut().layers.push(Layer {
            folder: link.id.clone(),
            ..Default::default()
        });
        reset_view(state);
        return None;
    }
    if link.id == "damage" {
        if f4_map::damage_available() || f4_map::damage_active(&state.v3) {
            f4_map::step_damage(&mut state.v3, if direction == Some(false) { -1 } else { 1 });
            state.v3.save();
            state.v3.revise();
        }
        return None;
    }
    let entry = link.entry;
    if entry == Entry::PoliceIdentity
        && let Some(next) = direction
    {
        if !state.v3.police_identity_queued
            && matches!(
                state.v3.police_identity,
                police::Identity::Original | police::Identity::Officer
            )
            && (state.v3.police_identity == police::Identity::Officer) != next
        {
            return activate(state, base, entry);
        }
        return None;
    }
    if direction == Some(false)
        && requested(&state.v3, entry).is_none()
        && options(&state.v3, entry).is_none()
    {
        if sheet.meta.subpage || sheet.meta.search.is_some() {
            back(state)
        }
        return None;
    }
    if entry == Entry::Open(ExtraPage::NpcHistory) && link.id.starts_with("npc.") {
        if let Some(id) = npc_favorite_for_link(&state.v3, &link.id).map(|favorite| favorite.id) {
            open_npc_favorite(state, id);
        }
        return None;
    }
    if let Entry::Existing(choice @ Choice::Spawn(_)) = entry {
        if direction.is_none() {
            activate(state, base, Entry::Open(ExtraPage::VehicleCatalog));
            gallery::restore_selection(state, Some(choice));
            state.v3.f4.native_root = Some(ExtraPage::VehicleCatalog);
        }
        return None;
    }
    if confirmable(link) && direction.is_none() {
        let (row, info, _) = display(state, link);
        if !row.enabled {
            state.v3.notice(row.value.clone(), row.value);
            return None;
        }
        state.v3.f4.confirmation = Some((row.name, info, entry));
        state.v3.picker = Some((entry, 0));
        state.v3.keys.stop_repeat();
        state.v3.revise();
        return None;
    }
    if matches!(
        entry,
        Entry::Existing(Choice::Open(ADD_ITEMS))
            | Entry::Open(ExtraPage::NamedWeapons | ExtraPage::Loadouts)
            | Entry::Action(Action::WeaponPreset(_))
    ) && base != 0
    {
        open_screen(state, base, Screen::Items);
        state.stack.pop();
    }
    if let Entry::Open(page) = entry
        && !sheet.native
    {
        state.v3.f4.native_root = Some(page)
    }
    if link.id.starts_with("key.item.")
        || link.id.starts_with("key.look.")
        || link.id.starts_with("key.outfit.")
        || link.id.starts_with("key.wear.")
    {
        let i = state.v3.bindings.register(link.key.as_ref()?);
        return shortcuts::execute(state, base, i);
    }
    let result = run_row(state, base, entry, picked, cmd, hit, true);
    if link.id.starts_with("gun.") {
        gallery::f4_open_model(state, &link.id);
    }
    if matches!(entry, Entry::Open(_) | Entry::Existing(Choice::Open(_))) {
        state.v3.free = false
    }
    if matches!(state.v3.f4.area, HOME | SETTINGS) {
        state.v3.revise()
    }
    result
}

#[cfg(test)]
mod tests {
    use super::super::v34_layout_tests::{ui_snap, ui_state};
    use super::*;

    fn loaded() -> State {
        let mut st = ui_state(0);
        st.v3.f4 = Workspace::load();
        assert!(st.v3.f4.enabled);
        st.v3.f4.layout = Layout::legacy_default();
        st.v3.bindings = Bindings::decode(
            "heal=F2\nauto_drive=F3\npolice_support=F11\nwaypoint=F12\nvehicle.EMERUS=F9\n",
        );
        st.v3.prefs.switches.god = true;
        st.v3.prefs.switches.ammo = true;
        st.v3.settings.vehicle_god = true;
        st.v3.prefs.english = false;
        st.v3.police_status = police::Status::Ready;
        st
    }

    #[test]
    fn protagonist_v11_pages_picker_and_legacy_routes() {
        trainer::with_test_link(|| {
            swap::with_fixture(|| {
                let mut st = loaded();
                st.v3.swap.refresh(true);
                click(&mut st, Target::Tab(CHARACTER));
                let frame = ui_snap(&st, 1080, "protagonist-v11-overview");
                assert_eq!(frame.rows[1].value, "曼迪 · Mandy · 07");
                assert!(frame.rows[0].on);
                click(&mut st, Target::Row(1));
                let frame = ui_snap(&st, 1080, "protagonist-v11-lucia");
                assert_eq!(frame.rows[0].value, "曼迪 · Mandy");
                assert_eq!(frame.rows[1].value, "套装 07");
                assert!(frame.rows[2].on && frame.rows[4].enabled);
                click(&mut st, Target::Row(0));
                assert!(st.v3.swap.picker.is_some());
                let frame = ui_snap(&st, 1080, "protagonist-v11-picker-all");
                assert_eq!(
                    frame
                        .f4
                        .as_ref()
                        .unwrap()
                        .swap_picker
                        .as_ref()
                        .unwrap()
                        .count,
                    10
                );
                st.v3.swap.update_query("Vicki".into());
                swap_picker_input(&mut st, None, None, Some(Target::SwapPickerChoice(0)));
                ui_snap(&st, 1080, "protagonist-v11-picker");
                st.v3.swap.update_query("Andrea".into());
                swap_picker_input(&mut st, None, None, Some(Target::SwapPickerChoice(0)));
                swap_picker_input(&mut st, None, None, Some(Target::SwapPickerApply));
                assert_eq!(st.v3.swap.model_name(0), Some("Andrea"));
                assert_eq!(st.v3.swap.model_name(1), Some("Jason"));
                press(&mut st, Command::Back);
                click(&mut st, Target::Group(4));
                ui_snap(&st, 1080, "protagonist-v11-legacy");
                click(&mut st, Target::Row(4));
                let sheet = Sheet::new(&st);
                assert_eq!(
                    sheet.rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
                    ["mandy_mode", "play_mandy", "mandy_outfits"]
                );
                ui_snap(&st, 1080, "protagonist-v11-mandy-legacy");
                assert_eq!(
                    shortcuts::resolve(&st, "swap_lucia_wardrobe"),
                    Some(Entry::Swap(swap::Op::Wardrobe(0)))
                );
                press(&mut st, Command::Back);
                st.v3.prefs.english = true;
                ui_snap(&st, 1080, "protagonist-v11-legacy-en");
            })
        });
    }

    #[test]
    fn mission_flow_keeps_checkpoint_and_whole_mission_bindings_independent() {
        use super::super::task_actions::{Op, Phase, View as TaskView};
        trainer::with_test_link(|| {
            let mut st = loaded();
            st.v3.bindings = Bindings::decode("skip_checkpoint=Ctrl+8\nskip_mission=Ctrl+9\n");
            st.v3.task_actions = TaskView::demo_tasks(Phase::Ready, Phase::Ready);
            click(&mut st, Target::Tab(MISSIONS));
            let sheet = Sheet::new(&st);
            assert_eq!(sheet.rows[0].entry, Entry::PlayerAction(Op::Skip));
            assert_eq!(sheet.rows[1].entry, Entry::PlayerAction(Op::PassMission));
            let frame = ui_snap(&st, 1080, "mission-pass-ready");
            assert_eq!(frame.rows[0].name, "跳过检查点");
            assert_eq!(frame.rows[1].name, "跳过整关");
            assert!(frame.rows[0].enabled && frame.rows[1].enabled);
            assert_eq!(frame.row_keys[0].as_deref(), Some("Ctrl+8"));
            assert_eq!(frame.row_keys[1].as_deref(), Some("Ctrl+9"));
            click(&mut st, Target::Configure(1));
            assert_eq!(
                st.v3.bindings.id(st.v3.binding.unwrap().index),
                "skip_mission"
            );
            ui_snap(&st, 1080, "mission-pass-binding");
            close_binding(&mut st.v3);
            st.v3.task_actions = TaskView::demo_tasks(Phase::Pending, Phase::Pending);
            let frame = ui_snap(&st, 1080, "mission-pass-pending");
            assert!(!frame.rows[0].enabled && !frame.rows[1].enabled);
            st.v3.task_actions = TaskView::demo_tasks(Phase::Waiting, Phase::Waiting);
            let frame = ui_snap(&st, 1080, "mission-pass-no-task");
            assert!(!frame.rows[0].enabled && !frame.rows[1].enabled);
            assert_eq!(
                shortcuts::resolve(&st, "skip_checkpoint"),
                Some(Entry::PlayerAction(Op::Skip))
            );
            assert_eq!(
                shortcuts::resolve(&st, "skip_mission"),
                Some(Entry::PlayerAction(Op::PassMission))
            );
        });
    }
    fn click(st: &mut State, target: Target) -> Option<Choice> {
        let revision = st.v3.revision;
        super::super::dispatch(
            st,
            0,
            None,
            Some(Pointer {
                target,
                revision,
                click: true,
            }),
        )
    }
    fn press(st: &mut State, key: Command) -> Option<Choice> {
        super::super::dispatch(st, 0, Some(key), None)
    }
    fn query(st: &mut State, s: &str) {
        start_search(st);
        st.v3.f4.track_mut().current_mut().query = Some(s.into());
        st.v3.f4.end_edit();
    }
    fn tap(st: &mut State, keys: &[i32], cmd: Option<Command>) {
        let mut edge = Edges::default();
        let _ = edge.poll(|_| false).count();
        let down = |v| keys.contains(&v);
        read_input(st, 0, true, cmd, edge.poll(down), down);
    }
    #[test]
    fn v21_isolated_profile_round_trip() {
        let Some(folder) = std::env::var_os("POLICEMENU_V21_TEST_PROFILE") else {
            return;
        };
        let dir = std::path::PathBuf::from(folder);
        assert!(dir.join("isolated-test-profile").is_file());
        assert_eq!(path().unwrap().parent(), Some(dir.as_path()));
        trainer::with_v21_link(|| {
            let mut menu = Menu::load(&[]);
            let source = std::fs::read_to_string(dir.join(hotkeys::FILE)).unwrap();
            let count = source
                .lines()
                .filter(|line| !line.is_empty() && !line.ends_with("=none"))
                .count();
            assert_eq!(menu.bindings.assigned().count(), count);
            let expected = source.lines().collect::<std::collections::BTreeSet<_>>();
            let (i, _, chord) = menu.bindings.assigned().next().unwrap();
            let keys = dir.join("roundtrip-hotkeys.txt");
            menu.bindings.save(&keys, i, Some(chord)).unwrap();
            let saved = std::fs::read_to_string(keys).unwrap();
            assert!(saved.lines().collect::<std::collections::BTreeSet<_>>() == expected);
            let book = std::fs::read_to_string(dir.join("npc-models-v1.txt")).unwrap();
            assert_eq!(menu.npc.count(), book.lines().skip(1).count());
            for (i, line) in book.lines().skip(1).enumerate() {
                let hash = u64::from_str_radix(line.split_once('\t').unwrap().0, 16).unwrap();
                assert_eq!(menu.npc.model(i), Some(hash));
            }
            let layout = Workspace::load().layout;
            let file = dir.join("roundtrip-pins.txt");
            layout.save(&file).unwrap();
            assert_eq!(layout, Workspace::from_file(true, Some(file)).layout);
            println!(
                "快捷键 {} · NPC 收藏 {} · 固定 {} · 隐藏 {}",
                count,
                menu.npc.count(),
                layout.pins.len(),
                layout.hidden.len()
            );
        })
    }

    #[test]
    fn v21_dial_and_catalog_bindings_share_the_real_workspace() {
        trainer::with_v21_link(|| {
            let mut st = loaded();
            click(&mut st, Target::Tab(VEHICLE));
            ui_snap(&st, 1080, "v21-driving");
            click(&mut st, Target::Tab(TRAVEL));
            ui_snap(&st, 1080, "v21-destination");
            click(&mut st, Target::Tab(WORLD));
            click(&mut st, Target::Row(0));
            ui_snap(&st, 1080, "v21-clock");
            press(&mut st, Command::Back);
            click(&mut st, Target::Row(1));
            ui_snap(&st, 1080, "v21-weather");
            click(&mut st, Target::Row(0));
            assert_eq!(Sheet::new(&st).rows.len(), 14);
            press(&mut st, Command::Back);
            press(&mut st, Command::Back);
            click(&mut st, Target::Row(2));
            ui_snap(&st, 1080, "v21-ocean");
            click(&mut st, Target::Row(1));
            let e = Entry::Trainer("sea_level");
            assert_eq!(st.v3.picker, Some((e, 20)));
            handle_picker(&mut st, 0, None, Some(Target::Option(24)));
            handle_picker(&mut st, 0, Some(Command::Right), None);
            assert_eq!(st.v3.picker, Some((e, 24)));
            assert_eq!(options(&st.v3, e).unwrap().0, 20);
            ui_snap(&st, 1080, "v21-sea");
            handle_picker(&mut st, 0, None, Some(Target::Option(26)));
            assert_eq!(st.v3.picker, Some((e, 26)));
            handle_picker(&mut st, 0, None, Some(Target::Option(29)));
            assert_eq!(st.v3.picker, Some((e, 20)));
            handle_picker(&mut st, 0, Some(Command::Left), None);
            handle_picker(&mut st, 0, Some(Command::Back), None);
            assert_eq!(options(&st.v3, e).unwrap().0, 20);
            assert!(st.v3.picker.is_none());
            let gun = "gun.5875B5DC";
            assert!(shortcuts::valid_id(gun));
            assert!(!shortcuts::valid_id("gun.00000000"));
            assert_eq!(Link::dynamic(&st, gun).unwrap().key.as_deref(), Some(gun));
            let i = st.v3.bindings.register(gun);
            st.open = false;
            assert_eq!(shortcuts::execute(&mut st, 0, i), None);
            assert!(st.open);
            let frame = ui_snap(&st, 1080, "v21-k17");
            assert!(frame.catalog.unwrap().back);
            assert_eq!(frame.rows[0].value, "5875B5DC");
            assert!(frame.picker.is_none());
            press(&mut st, Command::Back);
            assert!(st.open);
            click(&mut st, Target::Group(12));
            let models = ui_snap(&st, 1080, "v21-catalog");
            assert_eq!(models.total, 13);
            assert_eq!(models.rows.len(), 6);
            assert_eq!(models.f4.unwrap().group, 12);
            press(&mut st, Command::Right);
            assert_eq!(render_at(&st, 1080).unwrap().f4.unwrap().group, 0);
            press(&mut st, Command::Left);
            click(&mut st, Target::Row(1));
            assert!(!render_at(&st, 1080).unwrap().catalog.unwrap().back);
            let render_revision = st.v3.revision;
            gallery::dispatch(
                &mut st,
                gallery::Kind::Weapons,
                0,
                Some(Command::Confirm),
                None,
                |_| Some(render_revision),
            );
            assert!(ui_snap(&st, 1080, "v21-es18").catalog.unwrap().back);
            press(&mut st, Command::Back);
            click(&mut st, Target::Tab(VEHICLE));
            assert_eq!(st.v3.f4.area, VEHICLE);
        })
    }

    #[test]
    fn search_edits_do_not_change_category_or_capture_dispatch_outside_text() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            tap(&mut st, &[0x11, 0xa2, 0x46], None);
            assert!(st.v3.f4.editing);
            tap(&mut st, &[0x45], Some(Command::Next));
            tap(&mut st, &[0x4b], Some(Command::Bind));
            assert_eq!(st.v3.f4.layer().query.as_deref(), Some("EK"));
            assert!(st.v3.binding.is_none());
            assert_eq!(st.v3.f4.area, 0);
            tap(&mut st, &[0x1b], Some(Command::Back));
            assert!(st.open);
            assert!(!st.v3.f4.editing);
            tap(&mut st, &[0xbf], None);
            for c in b"SHUACHE" {
                tap(&mut st, &[i32::from(*c)], None)
            }
            assert!(Sheet::new(&st).rows.iter().any(|link| link.id == "cars"));
            tap(&mut st, &[0x1b], Some(Command::Back));
            tap(&mut st, &[0x7a], None);
            assert_eq!(st.v3.police_status, police::Status::Unsupported);
            assert!(st.open);
            let tmp_dir = std::env::temp_dir().join(format!(
                "cybermenu-bind-overwrite-{}",
                std::process::id()
            ));
            let _ = std::fs::create_dir_all(&tmp_dir);
            let prev_spawn_data = std::env::var_os("VICTORY_SPAWN_DATA");
            unsafe { std::env::set_var("VICTORY_SPAWN_DATA", &tmp_dir); }

            // 冲突快捷键在 F4 模式下允许直接覆盖保存，自动解除原占用功能并弹出提示
            tap(&mut st, &[0x4b], Some(Command::Bind));
            let target_idx = st.v3.binding.unwrap().index;
            tap(&mut st, &[0x7a], None);
            let ed = render_editor(&st, st.v3.binding.unwrap());
            assert!(ed.buttons[BINDING_SAVE].1);
            assert_eq!(ed.buttons[BINDING_SAVE].0, "替换并保存");
            assert!(ed.message.contains("覆盖"));
            tap(&mut st, &[0x0d], Some(Command::Confirm));
            assert!(st.v3.binding.is_none());
            let f11 = st.v3.bindings.index("police_support").unwrap();
            assert_eq!(st.v3.bindings.get(f11), None);
            assert_eq!(st.v3.bindings.get(target_idx).unwrap().to_string(), "F11");
            let toast = st.v3.notice.as_ref().map(|(zh, _)| zh.as_str()).unwrap_or("");
            assert!(toast.contains("快捷键已覆盖保存") && toast.contains("已解除"), "{toast}");

            // K 键悬浮态优先于键盘高亮选中行；未悬浮或悬浮不可绑定行时回退键盘选中行
            crate::overlay::set_hovered_target_for_test(Some(Target::Row(2)));
            let rows = Sheet::new(&st).rows;
            let expected_hover_key = rows[2].key.clone().unwrap();
            tap(&mut st, &[0x4b], Some(Command::Bind));
            assert_eq!(
                st.v3.bindings.id(st.v3.binding.unwrap().index),
                expected_hover_key
            );
            close_binding(&mut st.v3);
            crate::overlay::set_hovered_target_for_test(None);

            match prev_spawn_data {
                Some(v) => unsafe { std::env::set_var("VICTORY_SPAWN_DATA", v); },
                None => unsafe { std::env::remove_var("VICTORY_SPAWN_DATA"); },
            }
            let _ = std::fs::remove_dir_all(&tmp_dir);
        });
    }
    #[test]
    fn real_hide_pin_restore_save_and_reload_keep_old_controls() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            let file = std::env::temp_dir().join(format!(
                "police-f4-{}-{}.test",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            Layout::legacy_default().save(&file).unwrap();
            st.v3.f4 = Workspace::from_file(true, Some(file.clone()));
            let before = st.v3.revision;
            press(&mut st, Command::Down);
            assert_ne!(before, st.v3.revision);
            click(&mut st, Target::Hide(0));
            assert_eq!(st.v3.f4.layout, Layout::legacy_default());
            press(&mut st, Command::Up);
            click(&mut st, Target::Pin(0));
            assert!(!st.v3.f4.layout.pins.iter().any(|id| id == "heal"));
            tap(&mut st, &[0x48], None);
            assert!(st.v3.f4.layout.hidden.iter().any(|id| id == "god"));
            assert!(st.v3.prefs.switches.god);
            st.v3.f4 = Workspace::from_file(true, Some(file.clone()));
            click(&mut st, Target::Tab(SETTINGS));
            click(&mut st, Target::Group(1));
            assert_eq!(Sheet::new(&st).rows[1].id, "god");
            click(&mut st, Target::Row(1));
            assert_eq!(Sheet::new(&st).rows.len(), 1);
            click(&mut st, Target::Tab(PLAYER));
            let reloaded = Workspace::from_file(true, Some(file.clone()));
            assert!(reloaded.layout.pins.contains(&"god".to_string()));
            assert_eq!(reloaded.layout.hidden, ["auto_spawn_tracker"]);
            std::fs::remove_file(file).unwrap();
        });
    }
    #[test]
    fn crew_routes_keep_roster_ids_and_only_offer_legal_member_commands() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            click(&mut st, Target::Tab(CREW));
            let links = Sheet::new(&st).rows;
            let aim = links.iter().find(|link| link.id == "crew_recruit_aim").unwrap();
            assert!(!aim.folder && !aim.planned());
            assert_eq!(aim.key.as_deref(), Some("crew_recruit_aim"));
            let toggle = links.iter().find(|link| link.id == "crew_auto_summon").unwrap();
            assert!(!toggle.folder && !toggle.planned());
            assert!(toggle.key.is_none());
            let (row, _, control) = display(&st, toggle);
            assert!(row.enabled && !row.on);
            assert_eq!(control, Control::Switch(false));
            st.v3.prefs.crew_auto_summon = true;
            let (row, _, control) = display(&st, toggle);
            assert!(row.enabled && row.on);
            assert_eq!(control, Control::Switch(true));
            for id in [
                "crew_roster",
                "crew_recruit",
                "crew_deploy",
                "crew_order",
                "crew_dismiss",
            ] {
                let link = links.iter().find(|link| link.id == id).unwrap();
                assert!(link.folder && !link.planned());
            }
            assert_eq!(
                appearance_id("crew.recruit.000000000000AB12", "crew.recruit."),
                Some(0xAB12)
            );
            use squad::MemberPhase::*;
            assert!(crew_allowed("crew.summon.0001", Stored));
            for phase in [
                Streaming,
                Dressing,
                Following,
                FollowOrdered,
                Standby,
                StandbyOrdered,
                DismissPending,
                Unconfirmed,
            ] {
                assert!(!crew_allowed("crew.summon.0001", phase));
            }
            for phase in [Following, FollowOrdered, Standby, StandbyOrdered] {
                assert!(crew_allowed("crew.follow.0001", phase));
                assert!(crew_allowed("crew.standby.0001", phase));
                assert!(crew_allowed("crew.dismiss.0001", phase));
            }
            for phase in [Stored, Streaming, Dressing, DismissPending, Unconfirmed] {
                assert!(!crew_allowed("crew.follow.0001", phase));
                assert!(!crew_allowed("crew.standby.0001", phase));
            }
            assert!(crew_allowed("crew.dismiss.0001", Unconfirmed));
            assert!(!crew_allowed("crew.dismiss.0001", Stored));

            st.v3.f4.appearance_name = Some(AppearanceNameDraft {
                kind: AppearanceNameKind::Recruit(0xAB12),
                draft: String::new(),
                message: String::new(),
            });
            assert!(editing(&mut st, None, Some(Command::Confirm), None));
            assert!(
                !st.v3
                    .f4
                    .appearance_name
                    .as_ref()
                    .unwrap()
                    .message
                    .is_empty()
            );
            let frame = render(&st, 1080, String::new());
            assert_eq!(
                frame.f4.unwrap().appearance_name.unwrap().title,
                "新增具名小队成员"
            );
            assert!(editing(&mut st, None, Some(Command::Back), None));
            assert!(st.v3.f4.appearance_name.is_none());
        });
    }

    #[test]
    fn unified_wardrobe_dispatches_four_tabs_filters_and_preview_actions() {
        use super::super::unified_lfr_client::{self as native, PageSnapshot, Row as NativeRow, RowKind};
        mod_menu::with_test_wardrobe(||native::with_test_pages(||trainer::with_test_link(||{
            let mut st=loaded();
            let make=|id,kind,label:&str,action:&str|NativeRow{id,kind,label:label.into(),detail:String::new(),description:String::new(),action_id:Some(action.into())};
            native::test_page(Endpoint::Appearance,PageSnapshot{epoch:42,revision:8,page_id:0,title:"Clothing".into(),path:vec!["Clothing".into()],rows:vec![
                make(0,RowKind::Submenu,"Tops","catalog_group"), make(1,RowKind::Toggle(true),"All","filter_all"), make(2,RowKind::Toggle(false),"Worn","filter_current"), make(3,RowKind::Toggle(false),"Favorites","filter_favorites"), make(4,RowKind::Action,"Keep preview","preview_keep"),make(5,RowKind::Action,"Cancel preview","preview_cancel")], search:Some(String::new()),selected:0,on_duty:false,station:"Appearance".into(),docket_cases:0,backup_count:0});
            click(&mut st,Target::Tab(CHARACTER)); click(&mut st,Target::Group(1));
            let entries=Sheet::new(&st).rows; let index=entries.iter().position(|r|r.id=="appearance_editor").unwrap();
            assert!(!entries.iter().any(|r|matches!(r.id.as_str(),"appearance_native"|"appearance_save"|"appearance_presets")));
            click(&mut st,Target::Row(index));
            let frame=render(&st,1080,String::new()); assert!(frame.f4.unwrap().wardrobe.is_some());
            click(&mut st,Target::WardrobeTab(1));assert_eq!(native::test_requests().last(),Some(&(Endpoint::Appearance,"quick tab_hair".into())));
            click(&mut st,Target::WardrobeFilter(2));assert_eq!(native::test_requests().last(),Some(&(Endpoint::Appearance,"activate 8 0 3".into())));
            click(&mut st,Target::WardrobeKeep);assert_eq!(native::test_requests().last(),Some(&(Endpoint::Appearance,"quick preview_keep".into())));
            click(&mut st,Target::WardrobeCancel);assert_eq!(native::test_requests().last(),Some(&(Endpoint::Appearance,"quick preview_cancel".into())));
        })));
    }

    #[test]
    fn unified_v4_retired_lfr_and_native_appearance_crime_are_independent() {
        use super::super::unified_lfr_client::{self as native, PageSnapshot, Row as NativeRow, RowKind};
        native::with_test_pages(|| trainer::with_test_link(|| {
            let mut st = loaded();
            let page = |epoch, revision, page_id, title: &str, rows, path| PageSnapshot {
                epoch, revision, page_id, title: title.into(), path, rows,
                search: None, selected: 0, on_duty: false, station: "VCPD".into(), docket_cases: 3, backup_count: 2,
            };
            let row = |id, kind, label: &str, shortcut: Option<&str>| NativeRow {
                id, kind, label: label.into(), detail: String::new(), description: String::new(),
                action_id: shortcut.map(str::to_owned),
            };
            let root = page(1, 4, 0, "Leonida First Response", vec![
                row(0, RowKind::Action, "10-7 OFF DUTY", None),
                row(1, RowKind::Toggle(false), "On Duty (10-8 / 10-7)", Some("toggle_duty")),
                row(2, RowKind::Submenu, "Lighting & Siren Control", None),
                row(3, RowKind::Submenu, "Bodycam", None),
                row(4, RowKind::Submenu, "Patrol Station, Career & Docket", None),
                row(5, RowKind::Submenu, "Emergency Vehicles & Equipment", None),
                row(6, RowKind::Submenu, "Traffic Stops", None),
                row(7, RowKind::Submenu, "Detain, Transport & Booking", None),
                row(8, RowKind::Submenu, "10-Code Radio Dispatch", None),
                row(9, RowKind::Submenu, "AI Police Backup", None),
                row(10, RowKind::Submenu, "Call 911", None),
                row(11, RowKind::Submenu, "Features", None),
            ], vec![]);
            native::test_page(Endpoint::Lfr, root.clone());
            native::test_page(Endpoint::Crime, page(2, 5, 0, "Crime Syndicate", vec![row(0, RowKind::Action, "Vault", None)], vec![]));
            native::test_page(Endpoint::Appearance, page(3, 7, 0, "Appearance", vec![row(0, RowKind::Action, "Clothes", None)], vec![]));
            click(&mut st, Target::Tab(POLICE));
            assert_eq!(Sheet::new(&st).rows.iter().map(|link| link.id.as_str()).collect::<Vec<_>>(), ["police_support","response","identity","end_case","dismiss"]);
            let wanted = st.v3.prefs.switches.wanted;
            click(&mut st, Target::Tab(LFR));
            assert_eq!(st.v3.f4.area, POLICE);
            assert_eq!(f4_map::step_area(POLICE, true), PLAYER);
            assert_eq!(f4_map::step_area(PLAYER, false), POLICE);
            assert!(native::test_requests().is_empty());
            assert!(mod_menu::execute(&mut st.v3, "lfr.quick.toggle_duty", None));
            assert!(native::test_requests().is_empty());
            assert_eq!(st.v3.prefs.switches.wanted, wanted);
            click(&mut st, Target::Tab(CREW));
            click(&mut st, Target::Group(3));
            click(&mut st, Target::Row(0));
            assert_eq!(Sheet::new(&st).rows[0].label, "Vault");
            press(&mut st, Command::Confirm);
            assert_eq!(native::test_requests().last(), Some(&(Endpoint::Crime,"activate 5 0 0".into())));
            assert_eq!(st.v3.prefs.switches.wanted, wanted);
            click(&mut st, Target::Tab(CHARACTER));
            click(&mut st, Target::Group(1));
            click(&mut st, Target::Row(0));
            assert_eq!(Sheet::new(&st).rows[0].label, "服装");
            press(&mut st, Command::Confirm);
            assert_eq!(native::test_requests().last(), Some(&(Endpoint::Appearance,"activate 7 0 0".into())));

            // 原版自绘目录的左右预览、选择跨页和文本框均走当前版本的同一端点。
            let owned = page(3, 8, 11, "Clothes", vec![
                row(0, RowKind::Action, "Shirt", None),
                row(1, RowKind::Action, "Hat", None),
            ], vec!["Clothes".into()]);
            native::test_page(Endpoint::Appearance, owned);
            let ui = native::NativeUi {
                epoch: 3, tick: 12, revision: 8, page_id: 11, own_screen: true,
                window_start: 0, total_rows: 3, prompt: None, owned_flags: Some(vec![3,5]),
            };
            native::test_ui(Endpoint::Appearance, ui.clone());
            let selected = Sheet::new(&st).rows[1].id.clone();
            let preview = ui_snap(&st, 1080, "v4-appearance-native-preview");
            assert!(matches!(preview.controls[0], Control::Value(_, _)));
            mod_menu::move_selection(&selected);
            assert_eq!(native::test_requests().last(), Some(&(Endpoint::Appearance,"move 8 11 1".into())));
            assert!(mod_menu::execute(&mut st.v3, &selected, Some(false)));
            assert_eq!(native::test_requests().last(), Some(&(Endpoint::Appearance,"side 8 11 1 left".into())));
            assert!(mod_menu::favorite_state(&selected).unwrap());
            assert!(mod_menu::favorite(&mut st.v3, &selected));
            assert_eq!(native::test_requests().last(), Some(&(Endpoint::Appearance,"favorite 8 11 1".into())));
            assert!(mod_menu::move_window(&st.v3, 1, true));
            assert_eq!(native::test_requests().last(), Some(&(Endpoint::Appearance,"nav 8 11 down".into())));

            native::test_ui(Endpoint::Appearance, native::NativeUi {
                prompt: Some(native::NativePrompt { id: 23, max_chars: 8, title: "Preset name".into(), initial: "Hat".into() }),
                ..ui
            });
            mod_menu::tick(&mut st, std::time::Instant::now());
            assert_eq!(Sheet::new(&st).meta.appearance_name.unwrap().draft, "Hat");
            assert_eq!(ui_snap(&st, 1080, "v4-appearance-native-text").f4.unwrap().appearance_name.unwrap().native_limit, Some(8));
            assert!(editing(&mut st, None, Some(Command::Confirm), None));
            assert_eq!(native::test_requests().last(), Some(&(Endpoint::Appearance,"text 8 11 23 486174".into())));
            let count = native::test_requests().len();
            assert!(editing(&mut st, None, Some(Command::Confirm), None));
            assert_eq!(native::test_requests().len(), count);
        }));
    }

    #[test]
    fn squad_retirement_removes_every_route_and_keeps_history_and_police_support() {
        use crate::menu_keys::with_test_squad_disabled;
        trainer::with_test_link(|| {
            with_test_squad_disabled(false, || {
                let st = loaded();
                assert_eq!(f4_map::visible_areas(), &f4_map::VISIBLE_AREAS);
                assert_eq!(f4_map::step_area(VEHICLE, true), CREW);
                assert!(f4_map::lookup(&st, "crew_recruit_aim").is_some());
            });
            with_test_squad_disabled(true, || {
                let mut st = loaded();
                let ids = ["crew_recruit_aim", "crew_op_start", "crew.follow.0000000000000001",
                    "crew.invest.logistics", "crime_native", "crime.row.0000000000000001.0000000000000002.00000003.00000004"];
                st.v3.f4.layout.pins.extend(ids.map(str::to_owned));
                let archive = archive_summary(&st.v3);
                st.v3.f4.layout.hidden.push("crew_op_end".into());
                assert_eq!(archive_summary(&st.v3), archive);
                st.v3.bindings = Bindings::decode(
                    "crew_recruit_aim=F11\ncrew_op_start=Ctrl+W\ncrew.follow.0000000000000001=Ctrl+K\ncrime.row.0000000000000001.0000000000000002.00000003.00000004=F12\npolice_support=F11\nheal=Ctrl+W\n");
                let history = st.v3.f4.layout.clone();
                let items = f4_map::all(&st);
                assert_eq!(f4_map::visible_areas(), &[HOME, POLICE, PLAYER, CHARACTER, VEHICLE, GEAR, TRAVEL, VISOR, WORLD, MISSIONS, SETTINGS]);
                assert_eq!(f4_map::tabs(false).len(), 11);
                assert_eq!(f4_map::step_area(VEHICLE, true), GEAR);
                assert_eq!(f4_map::step_area(GEAR, false), VEHICLE);
                assert!(f4_map::groups(CREW, false).is_empty());
                assert!(f4_map::entries(CREW, 0, &st).is_empty());
                assert!(f4_map::roots(&st).iter().chain(&items).all(|item| item.area != CREW));
                assert!(f4_map::children("crew_roster", &st).is_empty());
                assert!(inventory(&st, "all").iter().all(|link| link.area != CREW));
                assert!(home(&st, &items).into_iter().flatten().all(|link| link.area != CREW && !retired_squad_id(&link.id)));
                assert!(ordered(&st, &items, &history.hidden).iter().all(|link| !retired_squad_id(&link.id)));
                assert!(search(&st, "crew").iter().all(|link| link.area != CREW && !retired_squad_id(&link.id)));
                for id in ids {
                    assert!(retired_shortcut_id(id) && shortcuts::valid_id(id));
                    assert!(f4_map::lookup(&st, id).is_none());
                    assert!(Link::dynamic(&st, id).is_none());
                    assert!(Link::dynamic(&st, &format!("key.{id}")).is_none());
                    assert!(unified_shortcut_label(&st, id).is_none());
                }
                let before = st.v3.revision;
                for id in ["crew_recruit_aim", "crew_op_start", "crew.follow.0000000000000001"] {
                    let index = st.v3.bindings.index(id).unwrap();
                    assert!(st.v3.bindings.get(index).is_some());
                    assert!(shortcuts::execute(&mut st, 0, index).is_none());
                    execute_unified_shortcut(&mut st, 0, id);
                }
                assert_eq!(st.v3.revision, before);
                assert_eq!(st.v3.f4.layout, history);
                let saved_f11 = st.v3.bindings.get(st.v3.bindings.index("police_support").unwrap()).unwrap();
                assert_eq!(saved_f11.to_string(), "F11");
                let f11 = st.v3.bindings.find(saved_f11).unwrap();
                assert_eq!(st.v3.bindings.id(f11), "police_support");
                assert_eq!(shortcuts::resolve(&st, "police_support"), Some(Entry::PoliceSupport));
                click(&mut st, Target::Tab(VEHICLE));
                click(&mut st, Target::Tab(CREW));
                assert_eq!(st.v3.f4.current_area(), VEHICLE);
                click(&mut st, Target::Tab(POLICE));
                assert!(Sheet::new(&st).rows.iter().any(|row| row.id == "police_support"));
                let frame = ui_snap(&st, 1080, "squad-retired-v1-police");
                assert_eq!(frame.tabs.len(), 11);
                assert!(frame.f4.unwrap().police_summary.is_some());
            });
        });
    }

    #[test]
    fn crime_isolation_keeps_original_crew_and_retires_community_center() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            let disabled = Endpoint::crime_disabled();
            click(&mut st, Target::Tab(CREW));
            click(&mut st, Target::Group(3));
            let rows = Sheet::new(&st).rows;
            assert_eq!(rows.iter().any(|row| row.id == "crime_native"), !disabled);
            assert!(rows.iter().any(|row| row.id == "crew_account"));
            assert!(rows.iter().any(|row| row.id == "crew_invest"));
            assert_eq!(retired_shortcut_id("crime.row.0000000000000001.0000000000000002.00000003.00000004"), disabled);
        });
    }

    #[test]
    fn standalone_body_keeps_native_editor_and_retires_full_appearance() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            let standalone = body_editor::standalone();
            click(&mut st, Target::Tab(CHARACTER));
            click(&mut st, Target::Group(1));
            let rows = Sheet::new(&st).rows;
            assert_eq!(rows.iter().any(|row| row.id == "appearance_native"), !standalone);
            assert!(rows.iter().any(|row| row.id == "appearance_editor"));
            assert_eq!(retired_shortcut_id("appearance_native.row.0000000000000001.0000000000000002.00000003.00000004"), standalone);
            click(&mut st, Target::Group(2));
            assert_eq!(Sheet::new(&st).rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), [body_editor::FOLDER]);
            click(&mut st, Target::Row(0));
            assert!(st.v3.f4.body_open());
        });
    }

    #[test]
    fn native_body_routes_remain_single_and_retired_bindings_are_preserved_without_activation() {
        use super::super::unified_lfr_client::{self as native, PageSnapshot, Row as NativeRow, RowKind};
        native::with_test_pages(|| trainer::with_test_link(|| {
            let mut st = loaded();
            st.v3.bindings = Bindings::decode("lfr.quick.toggle_duty=Ctrl+7\nbody.2=Ctrl+8\nbody_hold=Ctrl+9\n");
            assert_eq!(st.v3.bindings.packed(), [0; 8]);
            st.v3.f4.layout.pins.extend(["lfr.quick.toggle_duty", "lean", "key.body.2"].map(str::to_owned));
            let items = f4_map::all(&st);
            for id in ["lfr.quick.toggle_duty", "body.2", "body_hold", "lean"] {
                assert!(retired_shortcut_id(id));
                assert!(Link::dynamic(&st, id).is_none());
            }
            for id in ["lfr.quick.toggle_duty", "body.2", "body_hold"] {
                assert!(st.v3.bindings.index(id).is_some());
            }
            let history = st.v3.f4.layout.pins.clone();
            assert!(home(&st, &items).into_iter().flatten().all(|link| !retired_shortcut_id(&link.id)));
            assert!(search(&st, "lfr").is_empty());
            assert_eq!(st.v3.f4.layout.pins, history);
            click(&mut st, Target::Tab(CHARACTER));
            click(&mut st, Target::Group(2));
            assert_eq!(Sheet::new(&st).rows.iter().map(|link| link.id.as_str()).collect::<Vec<_>>(), [body_editor::FOLDER]);
            click(&mut st, Target::Row(0));
            assert!(st.v3.f4.body_open());
            let frame = render_at(&st, 1080).unwrap().f4.unwrap().body_slider.unwrap();
            assert_eq!(frame.groups.len(), 5);
            assert_eq!(frame.rows.len(), 8);
            assert!(!frame.ready);
            click(&mut st, Target::BodyGroup(3));
            let frame = render_at(&st, 1080).unwrap().f4.unwrap().body_slider.unwrap();
            assert_eq!(frame.rows.len(), 10);
            assert_eq!(frame.rows[0].id, 19);
            click(&mut st, Target::Close);
            assert!(!st.open && !st.v3.f4.body_open());
            st.open = true;
            native::test_page(Endpoint::Appearance, PageSnapshot {
                epoch: 3, revision: 1, page_id: 0, title: "Appearance".into(), path: vec![],
                rows: ["Clothes", "Body sliders (Beta)", "Saved presets"].into_iter().enumerate().map(|(id,label)| NativeRow { id:id as u32, kind: RowKind::Submenu, label:label.into(), detail:String::new(),description:String::new(),action_id:None }).collect(),
                search: None, selected: 0, on_duty: false, station: "Appearance".into(), docket_cases: 0, backup_count: 0,
            });
            click(&mut st, Target::Group(1));
            click(&mut st, Target::Row(0));
            assert_eq!(Sheet::new(&st).rows.len(), 2);
            assert!(!Sheet::new(&st).rows.iter().any(|link| link.label.contains("体型滑块")));
            let mut page = (*Endpoint::Appearance.snapshot().unwrap()).clone();
            page.page_id = 26;
            page.title = "Breasts & Chest".into();
            page.path = vec!["Body sliders: Lucia".into()];
            native::test_page(Endpoint::Appearance, page);
            assert!(Sheet::new(&st).rows.is_empty());
            assert!(native::test_requests().is_empty());
        }));
    }

    #[test]
    fn unified_v4_native_routes_bind_and_validate_transitions() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            for id in [
                "appearance_read",
                "appearance_recover",
                "crew_transport",
                "crew_board",
                "crew_takeover",
            ] {
                let link = Link::new(&st, &f4_map::lookup(&st, id).unwrap());
                assert_eq!(link.key.as_deref(), Some(id));
                assert!(!link.planned());
                assert!(shortcuts::valid_id(id));
            }
            for id in ["duty", "callout_request", "officer_loadout"] {
                assert!(f4_map::lookup(&st, id).is_none());
                assert!(!unified_shortcut_valid(id));
                assert!(shortcuts::valid_id(id));
            }
            for key in super::super::unified_lfr_projection::QUICK_IDS {
                let id = format!("lfr.quick.{key}");
                assert!(Link::dynamic(&st, &id).is_none());
                assert!(!unified_shortcut_valid(&id));
                assert!(retired_shortcut_id(&id));
                assert!(shortcuts::valid_id(&id));
            }
            let part = appearance::Part {
                hash: 0xAA,
                variant: 0xBB,
            };
            let key = part_key(0x1234, part);
            assert_eq!(parse_part(&key), Some((0x1234, part)));
            let shortcut = format!("appearance.part_variant.{key}.000000CC");
            assert_eq!(
                part_action(&shortcut),
                Some(appearance::Action::SetVariant(0x1234, part, 0xCC))
            );
            assert!(shortcuts::valid_id(&shortcut));
            assert!(!shortcuts::valid_id("appearance.part_remove.invalid"));
            assert!(shortcuts::valid_id("crew.board.000000000000AB12"));
            assert!(!shortcuts::valid_id("crew.board.0000000000000000"));
            use squad::TransportPhase::*;
            let snapshot = |phase, destination| squad::TransportSnapshot { phase, destination };
            assert!(transport_allowed(
                &squad::Action::DispatchTransport,
                snapshot(None, false)
            ));
            assert!(!transport_allowed(
                &squad::Action::DispatchTransport,
                snapshot(Approaching, false)
            ));
            assert!(transport_allowed(
                &squad::Action::BoardTransport,
                snapshot(Arrived, false)
            ));
            assert!(!transport_allowed(
                &squad::Action::RideTransport,
                snapshot(Boarded, false)
            ));
            assert!(transport_allowed(
                &squad::Action::RideTransport,
                snapshot(Boarded, true)
            ));
            assert!(transport_allowed(
                &squad::Action::Takeover,
                snapshot(Riding, true)
            ));
            assert!(crew_allowed(
                "crew.board.0001",
                squad::MemberPhase::Following
            ));
            assert!(!crew_allowed("crew.board.0001", squad::MemberPhase::Stored));
            click(&mut st, Target::Tab(POLICE));
            click(&mut st, Target::Group(1));
            ui_snap(&st, 1080, "v31-r2-career");
            click(&mut st, Target::Tab(CHARACTER));
            click(&mut st, Target::Group(1));
            ui_snap(&st, 1080, "v31-r2-appearance");
            click(&mut st, Target::Tab(CREW));
            click(&mut st, Target::Group(1));
            ui_snap(&st, 1080, "v31-r2-transport");
        });
    }

    #[test]
    fn unified_r3_wardrobe_and_enterprise_routes_are_independent() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            let part = appearance::Part {
                hash: 0xAABBCCDD,
                variant: 0x12,
            };
            let key = part_key(0x4321, part);
            assert_eq!(
                wardrobe_action(&format!(
                    "appearance.catalog_preview.{key}.0000000000000001"
                )),
                Some(appearance::Action::PreviewPart(0x4321, part))
            );
            assert_eq!(
                wardrobe_action("appearance.preview_keep"),
                Some(appearance::Action::KeepPreview)
            );
            assert!(shortcuts::valid_id(&format!(
                "appearance.catalog_favorite.{key}"
            )));
            assert!(!shortcuts::valid_id(&format!(
                "appearance.catalog_preview.{key}.0000000000000001"
            )));
            assert!(!shortcuts::valid_id("appearance.catalog_favorite.invalid"));
            let fixture = appearance::CatalogSnapshot::fixture(
                0x4321,
                vec![appearance::CatalogItem {
                    part,
                    category: "tops".into(),
                    name: "Fixture Shirt".into(),
                    source: appearance::CatalogSource::ModelAsset,
                }],
            );
            let link = wardrobe_link(&st.v3, fixture.model, fixture.epoch(), &fixture.items[0]);
            assert!(link.folder && link.id.starts_with("appearance.catalog_item."));
            assert_eq!(link.label, "Fixture Shirt");
            for id in [
                "crew_op_start",
                "crew_op_end",
                "crew.invest.equipment",
                "crew.invest.intel",
                "crew.invest.logistics",
            ] {
                assert!(enterprise::supported(id) && shortcuts::valid_id(id));
            }
            click(&mut st, Target::Tab(CHARACTER));
            click(&mut st, Target::Group(1));
            let index = Sheet::new(&st)
                .rows
                .iter()
                .position(|link| link.id == "appearance_editor")
                .unwrap();
            click(&mut st, Target::Row(index));
            assert!(
                Sheet::new(&st)
                    .rows
                    .iter()
                    .any(|link| link.id == "appearance.catalog_read")
            );
            ui_snap(&st, 1080, "v31-r3-wardrobe");
            let items = (0..WARDROBE_PAGE_SIZE + 3)
                .map(|index| appearance::CatalogItem {
                    part: appearance::Part {
                        hash: (index + 1) as u32,
                        variant: 0,
                    },
                    category: "tops".into(),
                    name: format!("测试款式 {}", index + 1),
                    source: appearance::CatalogSource::ModelAsset,
                })
                .collect();
            WARDROBE_FIXTURE.with(|slot| {
                *slot.borrow_mut() = Some(std::sync::Arc::new(
                    appearance::CatalogSnapshot::fixture(0x4321, items),
                ));
            });
            let index = Sheet::new(&st)
                .rows
                .iter()
                .position(|link| link.id == "appearance.catalog.tops")
                .unwrap();
            click(&mut st, Target::Row(index));
            let page = Sheet::new(&st);
            assert_eq!(page.rows.len(), 4);
            assert_eq!(page.rows[3].id, "appearance.catalog_page.tops.1");
            click(&mut st, Target::Row(3));
            assert_eq!(Sheet::new(&st).rows.len(), 5);
            ui_snap(&st, 1080, "v31-r3-wardrobe-fixture-page");
            WARDROBE_FIXTURE.with(|slot| {
                *slot.borrow_mut() = None;
            });
            click(&mut st, Target::Tab(CREW));
            click(&mut st, Target::Group(2));
            ui_snap(&st, 1080, "v31-r3-operations");
            click(&mut st, Target::Group(3));
            let index = Sheet::new(&st)
                .rows
                .iter()
                .position(|link| link.id == "crew_invest")
                .unwrap();
            click(&mut st, Target::Row(index));
            let sheet = Sheet::new(&st);
            assert_eq!(sheet.rows.len(), 3);
            assert!(
                sheet
                    .rows
                    .iter()
                    .all(|link| !link.planned() && link.key.is_some())
            );
            ui_snap(&st, 1080, "v31-r3-investments");
        });
    }

    #[test]
    fn appearance_routes_and_name_modal_preserve_stable_ids_without_submitting_invalid_names() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            click(&mut st, Target::Tab(CHARACTER));
            click(&mut st, Target::Group(1));
            let sheet = Sheet::new(&st);
            for id in [
                "appearance_read",
                "appearance_save",
                "appearance_recover",
                "appearance_presets",
            ] {
                let link = sheet.rows.iter().find(|link| link.id == id).unwrap();
                assert!(!link.planned());
            }
            let presets = sheet
                .rows
                .iter()
                .position(|link| link.id == "appearance_presets")
                .unwrap();
            assert!(sheet.rows[presets].folder);
            assert_eq!(
                appearance_id("appearance.apply.000000000000AA12", "appearance.apply."),
                Some(0xAA12)
            );
            assert_eq!(
                appearance_id("appearance.rename.invalid", "appearance.rename."),
                None
            );
            assert!(!appearance_ready(
                appearance::Status::Checking,
                "appearance_save"
            ));
            assert!(appearance_ready(
                appearance::Status::NoPlayer,
                "appearance.rename.000000000000AA12"
            ));

            st.v3.f4.appearance_name = Some(AppearanceNameDraft {
                kind: AppearanceNameKind::Save,
                draft: String::new(),
                message: String::new(),
            });
            assert!(editing(&mut st, None, Some(Command::Confirm), None));
            assert!(
                !st.v3
                    .f4
                    .appearance_name
                    .as_ref()
                    .unwrap()
                    .message
                    .is_empty()
            );
            st.v3.f4.appearance_name.as_mut().unwrap().draft = "外".repeat(40);
            assert!(editing(&mut st, None, Some(Command::Confirm), None));
            assert!(
                st.v3
                    .f4
                    .appearance_name
                    .as_ref()
                    .unwrap()
                    .message
                    .contains("80")
            );
            let frame = render(&st, 1080, String::new());
            assert_eq!(
                frame.f4.unwrap().appearance_name.unwrap().draft,
                "外".repeat(40)
            );
            assert!(editing(&mut st, None, Some(Command::Back), None));
            assert!(st.v3.f4.appearance_name.is_none());
        });
    }

    #[test]
    fn inventory_filters_and_pending_entries_never_dispatch_game_actions() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            click(&mut st, Target::Tab(CHARACTER));
            click(&mut st, Target::Group(1));
            let sheet = Sheet::new(&st);
            let index = sheet.rows.iter().position(|row| row.id == "appearance_target").unwrap();
            let link = sheet.rows[index].clone();
            assert_eq!(link.id, "appearance_target");
            assert!(link.planned());
            let (row, _, control) = display(&st, &link);
            assert!(!row.enabled);
            assert_eq!(row.value, "待适配");
            assert_eq!(control, Control::Info);
            assert_eq!(click(&mut st, Target::Row(index)), None);
            click(&mut st, Target::Tab(SETTINGS));
            click(&mut st, Target::Group(2));
            click(&mut st, Target::Row(1));
            assert_eq!(Sheet::new(&st).rows.len(), INVENTORY_FILTERS.len());
            let inventory_row = Sheet::new(&st)
                .rows
                .iter()
                .position(|r| r.id == "ui_inventory.key")
                .unwrap();
            click(&mut st, Target::Row(inventory_row));
            let rows = Sheet::new(&st).rows;
            assert!(rows.iter().any(|r| r.id == "heal"));
            assert!(rows.iter().all(|r| r.chord(&st.v3).is_some()));
            assert!(st.v3.f4.reviewing());
        });
    }

    #[test]
    fn recommended_archives_apply_only_without_saved_layout_and_keep_pins() {
        let recommended = Layout::default();
        for id in [
            "skip",
            "auto_spawn_tracker",
            "last_clone",
            "invisible_vehicle",
            "slow_motion",
        ] {
            assert!(recommended.hidden.iter().any(|hidden| hidden == id), "{id}");
        }
        let saved = Layout::decode("F4=2\npin=heal\npin=god\nhide=god\nhide=skip\n");
        assert_eq!(saved.pins, ["heal", "god"]);
        assert_eq!(saved.hidden, ["god", "skip"]);
        let mut restored = saved;
        assert!(!restored.flip("god", false));
        assert!(restored.pins.contains(&"god".to_string()));
        assert_eq!(restored.hidden, ["skip"]);
    }

    #[test]
    fn layout_isolated_roundtrip_uses_stable_ids_even_when_empty() {
        let mut layout = Layout::default();
        for id in DEFAULT_PINS {
            assert!(!layout.flip(id, true))
        }
        let file = std::env::temp_dir().join(format!(
            "policemenu-layout-{}-{}.test",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        layout.save(&file).unwrap();
        assert_eq!(
            Layout::decode(&std::fs::read_to_string(&file).unwrap()),
            layout
        );
        assert!(layout.flip("key.vehicle.EMERUS", true));
        assert!(layout.flip("key.vehicle.EMERUS", false));
        assert_eq!(layout.pins, ["key.vehicle.EMERUS"]);
        assert!(!layout.flip("key.vehicle.EMERUS", true));
        assert!(layout.pins.is_empty());
        layout.save(&file).unwrap();
        assert_eq!(
            Layout::decode(&std::fs::read_to_string(&file).unwrap()),
            layout
        );
        std::fs::remove_file(&file).unwrap();
        let bad = Layout::decode("F4=2\npin=heal\npin=heal\nhide=remember\npin=../path\nhide=heal");
        assert_eq!(bad.pins, ["heal"]);
        assert_eq!(bad.hidden, ["heal"]);
    }
    #[test]
    fn vehicle_wait_status_is_not_reported_as_on() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            let f = render_at(&st, 1080).unwrap();
            assert_eq!(f.controls[6], Control::SwitchWithStatus(true));
            assert_ne!(f.rows[6].value, "开启");
            st.v3.gameplay.demo_v21();
            let f = render_at(&st, 1080).unwrap();
            assert_eq!(f.controls[6], Control::Switch(true));
            assert_eq!(f.rows[6].value, "开启");
        });
    }
    #[test]
    fn native_workspace_draws_every_group_and_respects_back_and_history() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            st.v3.gameplay.demo_v21();
            st.v3
                .gameplay
                .enable_test_driving(ActionResult::Applied, ActionResult::Applied);
            let frame = ui_snap(&st, 1080, "integrated-home");
            assert_eq!((frame.rows.len(), frame.tabs.len()), (8, f4_map::VISIBLE_AREAS.len()));
            assert_eq!(frame.row_keys[2].as_deref(), Some("F11"));
            assert_eq!(frame.row_keys[4].as_deref(), Some("F3"));
            assert_eq!(frame.rows[0].name, "恢复生命与修车");
            ui_snap(&st, 720, "integrated-home-720");
            for en in [false, true] {
                st.v3.prefs.english = en;
                for a in f4_map::VISIBLE_AREAS {
                    click(&mut st, Target::Tab(a));
                    for group in 0..f4_map::groups(a, en).len() {
                        click(&mut st, Target::Group(group));
                        let frame = render_at(&st, 1080).unwrap();
                        assert_eq!(frame.tab, Some(a));
                        assert_eq!(frame.f4.as_ref().unwrap().group, group);
                        assert!(
                            frame.rows.iter().all(|r| !r.name.is_empty()),
                            "区域 {a} 分组 {group}"
                        );
                        assert!(frame.rows.len() <= 8);
                        if a == POLICE && group == 0 {
                            assert_eq!(frame.rows.len(), 5);
                            assert!(!frame.f4.as_ref().unwrap().receipt.is_empty());
                            ui_snap(
                                &st,
                                1080,
                                if en {
                                    "integrated-police-en"
                                } else {
                                    "integrated-police"
                                },
                            );
                        }
                    }
                }
            }
            st.v3.prefs.english = false;
            click(&mut st, Target::Tab(VEHICLE));
            click(&mut st, Target::Group(0));
            ui_snap(&st, 1080, "integrated-drive");
            press(&mut st, Command::Last);
            let last = render_at(&st, 1080).unwrap();
            assert_eq!((last.first, last.picked), (4, 11));
            press(&mut st, Command::Next);
            press(&mut st, Command::Prev);
            assert_eq!(render_at(&st, 1080).unwrap().picked, 11);
            press(&mut st, Command::Tab);
            assert_eq!(st.v3.f4.track().group, 1);
            click(&mut st, Target::Tab(HOME));
            click(&mut st, Target::Group(0));
            click(&mut st, Target::Row(5));
            assert!(gallery::kind(&st.v3).is_some());
            press(&mut st, Command::Back);
            assert_eq!(render_at(&st, 1080).unwrap().picked, 5);
            assert!(st.open);
            press(&mut st, Command::Back);
            assert!(!st.open);
        });
    }
    #[test]
    fn hidden_rows_stay_bound_searchable_and_active_without_changing_real_settings() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            let original = st.v3.prefs.encode();
            st.v3.f4.layout.flip("god", false);
            st.v3.f4.layout.flip("police_support", false);
            assert_eq!(Sheet::new(&st).rows.len(), 6);
            click(&mut st, Target::Group(1));
            assert!(Sheet::new(&st).rows.iter().any(|r| r.id == "god"));
            click(&mut st, Target::Group(2));
            let keys = Sheet::new(&st);
            assert!(keys.rows.iter().any(|r| r.id == "police_support"));
            assert!(keys.rows.iter().any(|r| r.id == "key.vehicle.EMERUS"));
            click(&mut st, Target::Tab(POLICE));
            assert!(
                !Sheet::new(&st)
                    .rows
                    .iter()
                    .any(|r| r.id == "police_support")
            );
            click(&mut st, Target::Tab(SETTINGS));
            click(&mut st, Target::Group(1));
            ui_snap(&st, 1080, "integrated-hidden");
            assert_eq!(Sheet::new(&st).rows.len(), 3);
            query(&mut st, "F11");
            assert_eq!(Sheet::new(&st).rows[0].id, "police_support");
            press(&mut st, Command::Bind);
            assert_eq!(
                st.v3.bindings.id(st.v3.binding.unwrap().index),
                "police_support"
            );
            ui_snap(&st, 1080, "integrated-binding");
            binding_input(&mut st.v3, None, None, Some(Command::Back));
            assert!(st.v3.binding.is_none());
            assert_eq!(original, st.v3.prefs.encode());
        })
    }
    #[test]
    fn search_aliases_nested_folders_vehicle_confirm_and_cancel() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            for (needle, id) in [
                ("电钻", "timer"),
                ("dianzuan", "timer"),
                ("shuache", "cars"),
                ("wudi", "god"),
                ("aimeilusi", "key.vehicle.EMERUS"),
                ("刷车", "cars"),
                ("内窥镜", "timer"),
                ("F11", "police_support"),
                ("emerus", "key.vehicle.EMERUS"),
            ] {
                query(&mut st, needle);
                assert!(Sheet::new(&st).rows.iter().any(|r| r.id == id), "{needle}");
            }
            let sheet = Sheet::new(&st);
            let i = sheet
                .rows
                .iter()
                .position(|r| r.id == "key.vehicle.EMERUS")
                .unwrap();
            let e = sheet.rows[i].entry;
            ui_snap(&st, 1080, "integrated-search");
            assert_eq!(click(&mut st, Target::Row(i)), None);
            assert_eq!(gallery::kind(&st.v3), Some(gallery::Kind::Vehicles));
            assert_eq!(gallery::selected(&st).map(Entry::Existing), Some(e));
            ui_snap(&st, 1080, "integrated-vehicle-preview");
            let revision = st.v3.revision;
            assert!(
                gallery::dispatch(
                    &mut st,
                    gallery::Kind::Vehicles,
                    0,
                    Some(Command::Confirm),
                    None,
                    |_| None
                )
                .is_none()
            );
            let Some(Choice::Spawn(index)) = gallery::dispatch(
                &mut st,
                gallery::Kind::Vehicles,
                0,
                Some(Command::Confirm),
                None,
                |_| Some(revision),
            ) else {
                panic!("确认未派发车型")
            };
            assert!(st.models[index].eq_ignore_ascii_case("emerus"));
            press(&mut st, Command::Back);
            assert_eq!(st.v3.f4.layer().query.as_deref(), Some("emerus"));
            st.v3.police_status = police::Status::Arrived;
            query(&mut st, "解除警情");
            let row = Sheet::new(&st)
                .rows
                .iter()
                .position(|r| r.id == "end_case")
                .unwrap();
            assert_eq!(click(&mut st, Target::Row(row)), None);
            assert_eq!(st.v3.picker, Some((Entry::PoliceWithdraw, 0)));
            ui_snap(&st, 1080, "integrated-confirm");
            assert_eq!(handle_picker(&mut st, 0, Some(Command::Back), None), None);
            assert!(st.v3.f4.confirmation.is_none());
            query(&mut st, "快速校时");
            press(&mut st, Command::Confirm);
            assert_eq!(Sheet::new(&st).rows.len(), 5);
            click(&mut st, Target::Row(2));
            assert_eq!(Sheet::new(&st).rows.len(), 8);
            press(&mut st, Command::Back);
            assert_eq!(Sheet::new(&st).rows.len(), 5);
            press(&mut st, Command::Back);
            assert_eq!(st.v3.f4.layer().query.as_deref(), Some("快速校时"));
            press(&mut st, Command::Back);
            assert!(st.v3.f4.layer().query.is_none());
            assert!(st.open);
        })
    }
    #[test]
    fn parked_native_pages_and_gallery_follow_f4_order() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            click(&mut st, Target::Tab(CHARACTER));
            click(&mut st, Target::Group(3));
            click(&mut st, Target::Row(2));
            assert!(matches!(
                st.v3.nav.view,
                View::Extra(ExtraPage::NpcHistory, _)
            ));
            click(&mut st, Target::Tab(MISSIONS));
            click(&mut st, Target::Tab(CHARACTER));
            assert!(matches!(
                st.v3.nav.view,
                View::Extra(ExtraPage::NpcHistory, _)
            ));
            press(&mut st, Command::Back);
            assert_eq!(render_at(&st, 1080).unwrap().picked, 2);
            click(&mut st, Target::Tab(VEHICLE));
            click(&mut st, Target::Row(0));
            assert_eq!(gallery::kind(&st.v3), Some(gallery::Kind::Vehicles));
            let original = render_at(&st, 1080).unwrap();
            assert_eq!(original.tabs[f4_map::VISIBLE_AREAS.iter().position(|&area| Some(area) == original.tab).unwrap()], "载具");
            press(&mut st, Command::Next);
            assert_eq!(st.v3.f4.area, CREW);
            press(&mut st, Command::Prev);
            assert_eq!(gallery::kind(&st.v3), Some(gallery::Kind::Vehicles));
            press(&mut st, Command::Back);
            assert!(normal(&st));
        })
    }
    #[test]
    fn npc_history_workspace_selects_stable_records_and_switches_tabs() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            click(&mut st, Target::Tab(CHARACTER));
            click(&mut st, Target::Group(3));
            assert_eq!(
                Sheet::new(&st).rows[2].entry,
                Entry::Open(ExtraPage::NpcHistory)
            );
            click(&mut st, Target::Row(2));
            assert!(npc_history_open(&st.v3));
            let empty = render(&st, 1080, String::new());
            let empty = empty.f4.unwrap().npc.unwrap();
            assert!(empty.rows.is_empty() && empty.selected.is_none() && empty.shortcut.is_none());
            npc::quick_fixture(&mut st, true);
            let frame = render(&st, 1080, String::new());
            let meta = frame.f4.as_ref().unwrap();
            let selected = meta.npc.as_ref().unwrap().selected.as_ref().unwrap();
            assert_eq!(selected.model, "0000000000001234");
            assert!(selected.model_only && selected.live);
            assert!(!selected.can_rename);
            let id = meta.ids[0].clone();
            assert!(matches_painted(&st, Target::NpcFavorite(0), Some(&id)));
            assert!(!matches_painted(&st, Target::NpcFavorite(0), Some("stale")));
            click(&mut st, Target::NpcTab(true));
            assert!(
                render(&st, 1080, String::new())
                    .f4
                    .unwrap()
                    .npc
                    .unwrap()
                    .favorites
            );
            assert!(!matches_painted(&st, Target::Row(0), Some(&id)));
            click(&mut st, Target::NpcTab(false));
            assert_eq!(render(&st, 1080, String::new()).f4.unwrap().ids, [id]);
            // 模态输入取消后保留同一阅读记录，不触发任何游戏动作。
            st.v3.f4.npc_history.rename = Some(NpcRenameDraft {
                favorites: false,
                id: 1,
                draft: String::new(),
                message: String::new(),
            });
            let keypad = Bindings::decode("heal=VK60\ngod=VK65\n");
            let zero = keypad.get(keypad.index("heal").unwrap());
            let five = keypad.get(keypad.index("god").unwrap());
            assert!(zero.is_some() && five.is_some());
            assert!(editing(&mut st, zero, Some(Command::Back), None));
            assert!(editing(&mut st, five, Some(Command::Confirm), None));
            assert_eq!(st.v3.f4.npc_history.rename.as_ref().unwrap().draft, "05");
            st.v3.f4.npc_history.rename.as_mut().unwrap().draft.clear();
            assert!(editing(&mut st, None, Some(Command::Confirm), None));
            assert!(
                st.v3
                    .f4
                    .npc_history
                    .rename
                    .as_ref()
                    .is_some_and(|r| !r.message.is_empty())
            );
            assert!(editing(&mut st, None, Some(Command::Back), None));
            assert!(st.v3.f4.npc_history.rename.is_none());
        })
    }

    #[test]
    fn npc_favorite_search_uses_current_names_and_returns_to_origin() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            npc::favorite_route_fixture(&mut st);
            let first_id = "npc.favorite.000000000000000B";
            let second_id = "npc.favorite.000000000000000C";
            let found = search(&st, "旧收藏已改名");
            assert!(
                found
                    .iter()
                    .any(|row| row.id == first_id && row.label == "旧收藏已改名")
            );
            assert!(
                !search(&st, "旧名称")
                    .iter()
                    .any(|row| row.id.starts_with("npc.favorite."))
            );
            let by_model = search(&st, "0000000000001234");
            assert!(by_model.iter().any(|row| row.id == first_id));
            assert!(by_model.iter().any(|row| row.id == second_id));
            click(&mut st, Target::Tab(PLAYER));
            query(&mut st, "同模型另一个外观");
            let result_index = Sheet::new(&st)
                .rows
                .iter()
                .position(|row| row.id == second_id)
                .unwrap();
            click(&mut st, Target::Row(result_index));
            assert!(npc_history_open(&st.v3));
            assert_eq!(st.v3.f4.area, PLAYER);
            let frame = render(&st, 1080, String::new());
            assert_eq!(frame.tab, Some(CHARACTER));
            let meta = frame.f4.unwrap();
            assert_eq!(
                meta.ids[frame.picked - frame.first],
                npc_history_identity(true, 12)
            );
            let npc = meta.npc.unwrap();
            assert!(npc.favorites);
            assert_eq!(npc.selected.unwrap().name, "同模型另一个外观");
            press(&mut st, Command::Back);
            assert!(normal(&st));
            assert_eq!(st.v3.f4.area, PLAYER);
            assert_eq!(st.v3.f4.layer().query.as_deref(), Some("同模型另一个外观"));
            assert_eq!(Sheet::new(&st).cursor.index, result_index);
        })
    }

    #[test]
    fn legacy_npc_pin_preserves_exact_favorite_identity_and_never_uses_other_appearance() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            npc::favorite_route_fixture(&mut st);
            let old = "npc.0000000000001234";
            let new = "npc.favorite.000000000000000C";
            st.v3.f4.layout.pins = vec![old.into(), new.into()];
            let pins = Sheet::new(&st);
            assert_eq!(
                pins.rows
                    .iter()
                    .map(|row| (row.id.as_str(), row.label.as_str()))
                    .collect::<Vec<_>>(),
                [(old, "旧收藏已改名"), (new, "同模型另一个外观")]
            );
            click(&mut st, Target::Row(0));
            let frame = render(&st, 1080, String::new());
            let meta = frame.f4.unwrap();
            assert_eq!(
                meta.ids[frame.picked - frame.first],
                npc_history_identity(true, 11)
            );
            press(&mut st, Command::Back);
            click(&mut st, Target::Row(1));
            let frame = render(&st, 1080, String::new());
            assert_eq!(
                frame.f4.unwrap().ids[frame.picked - frame.first],
                npc_history_identity(true, 12)
            );
            press(&mut st, Command::Back);
            npc::favorite_route_remove_fixture(&mut st, 11);
            assert!(Link::dynamic(&st, old).is_none());
            assert_eq!(st.v3.f4.layout.pins, [old, new]);
            assert_eq!(
                Sheet::new(&st)
                    .rows
                    .iter()
                    .map(|row| row.id.as_str())
                    .collect::<Vec<_>>(),
                [new]
            );
            assert!(
                !search(&st, "旧收藏已改名")
                    .iter()
                    .any(|row| row.id.starts_with("npc.favorite."))
            );
        })
    }
    #[test]
    fn money_and_items_are_one_return_from_origin_and_have_no_duplicate_catalog() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            click(&mut st, Target::Tab(PLAYER));
            click(&mut st, Target::Group(3));
            click(&mut st, Target::Row(0));
            assert_eq!(Sheet::new(&st).rows.len(), CASH_AMOUNTS.len());
            assert!(st.v3.f4.needs_money());
            press(&mut st, Command::Back);
            assert_eq!(st.v3.f4.track().group, 3);
            click(&mut st, Target::Tab(GEAR));
            click(&mut st, Target::Row(2));
            let sub = Sheet::new(&st);
            assert!(sub.native);
            assert!(
                !sub.rows
                    .iter()
                    .any(|r| r.entry == Entry::Open(ExtraPage::NamedWeapons))
            );
            press(&mut st, Command::Back);
            assert_eq!(render_at(&st, 1080).unwrap().picked, 2);
        })
    }

    #[test]
    fn cybermenu_d2d_tri_theme_and_animations_render_pngs() {
        trainer::with_test_link(|| {
            let mut st = loaded();
            // 开启若干常用持久化功能，让已开启徽章与 5-bus 遥测呈现真实状态
            st.v3.prefs.switches.god = true;
            st.v3.prefs.switches.wanted = true;
            st.v3.prefs.switches.ammo = true;
            st.v3.prefs.vehicle_god = true;
            st.v3.prefs.esp_enabled = true;
            st.v3.prefs.esp_theme = 0;

            // 验证设置 -> 菜单中的视觉风格项与 ActivePill 跳转
            click(&mut st, Target::Tab(SETTINGS));
            let settings_frame = render_at(&st, 1080).unwrap();
            assert_eq!(settings_frame.rows[0].name, "菜单视觉风格");
            assert_eq!(settings_frame.menu_theme, crate::menu_d2d::THEME_VISOR);
            click(&mut st, Target::ActivePill);
            assert_eq!(st.v3.f4.area, HOME);
            assert_eq!(st.v3.f4.track().group, 1);

            // 回到玩家页准备导出各主题实渲染 PNG
            click(&mut st, Target::Tab(PLAYER));
            let base_frame = render_at(&st, 1080).unwrap();
            assert!(base_frame.active_count >= 4);

            let out_dir = std::env::var_os("MANDYMENU_D2D_PNG_DIR")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| std::env::temp_dir().join("cybermenu_d2d_test_pngs"));
            let _ = std::fs::create_dir_all(&out_dir);

            let mut f_a = base_frame.clone();
            f_a.menu_theme = crate::menu_d2d::THEME_OBSIDIAN;
            crate::overlay::render_frame_png(&f_a, &out_dir.join("d2d-theme-A-main.png"), 1.0, false, Some(Target::Row(1))).unwrap();
            crate::overlay::render_frame_png(&f_a, &out_dir.join("d2d-anim-A-open50.png"), 0.50, false, None).unwrap();

            let mut f_b = base_frame.clone();
            f_b.menu_theme = crate::menu_d2d::THEME_VICE;
            crate::overlay::render_frame_png(&f_b, &out_dir.join("d2d-theme-B-main.png"), 1.0, false, Some(Target::Row(1))).unwrap();
            crate::overlay::render_frame_png(&f_b, &out_dir.join("d2d-anim-B-open45.png"), 0.30, false, None).unwrap();

            let mut f_c_native = base_frame.clone();
            f_c_native.menu_theme = crate::menu_d2d::THEME_VISOR;
            f_c_native.esp_theme = 0;
            crate::overlay::render_frame_png(&f_c_native, &out_dir.join("d2d-theme-C-native.png"), 1.0, false, Some(Target::Row(1))).unwrap();
            crate::overlay::render_frame_png(&f_c_native, &out_dir.join("d2d-anim-C-open45.png"), 0.45, false, None).unwrap();
            crate::overlay::render_frame_png(&f_c_native, &out_dir.join("d2d-anim-C-close45.png"), 0.45, true, None).unwrap();

            // 战术目镜页 + Kiroshi 霓虹（展示城市设施黑客与筛选，并断言全部新旧行均为可交互启用态）
            click(&mut st, Target::Tab(VISOR));
            let mut f_c_kiroshi = render_at(&st, 1080).unwrap();
            assert!(f_c_kiroshi.rows.iter().all(|r| r.enabled), "VISOR tab rows must all be enabled");
            f_c_kiroshi.menu_theme = crate::menu_d2d::THEME_VISOR;
            f_c_kiroshi.esp_theme = 2;
            crate::overlay::render_frame_png(&f_c_kiroshi, &out_dir.join("d2d-theme-C-kiroshi.png"), 1.0, false, None).unwrap();

            // 载具 → 私人车库与持久化（Phase 2）+ AR 导航与寻路（Group 5）
            st.v3.prefs.veh_auto_strip = true;
            click(&mut st, Target::Tab(VEHICLE));
            click(&mut st, Target::Group(4));
            let mut f_c_garage = render_at(&st, 1080).unwrap();
            assert_eq!(f_c_garage.rows[0].name, "一键拆追踪器并登记为私人车");
            assert_eq!(f_c_garage.controls.get(1), Some(&Control::Switch(true)));
            f_c_garage.menu_theme = crate::menu_d2d::THEME_VISOR;
            f_c_garage.esp_theme = 0;
            crate::overlay::render_frame_png(&f_c_garage, &out_dir.join("d2d-theme-C-v5-garage.png"), 1.0, false, Some(Target::Row(0))).unwrap();

            st.v3.prefs.ar_gps_chevrons = true;
            click(&mut st, Target::Group(5));
            let mut f_c_ar = render_at(&st, 1080).unwrap();
            assert!(f_c_ar.rows.iter().all(|r| r.enabled), "AR GPS rows must be enabled");
            assert_eq!(f_c_ar.controls.get(0), Some(&Control::Switch(true)));
            assert_eq!(f_c_ar.controls.get(1), Some(&Control::Switch(false)));
            f_c_ar.menu_theme = crate::menu_d2d::THEME_VISOR;
            f_c_ar.esp_theme = 0;
            crate::overlay::render_frame_png(&f_c_ar, &out_dir.join("d2d-theme-C-v5-ar-gps.png"), 1.0, false, Some(Target::Row(0))).unwrap();

            // 玩家 → 战术机动与物理（Phase 3 精简后：人肉盾牌 / 趴地匍匐 / 八向移动 / 高空物理 / 主动假摔）
            st.v3.prefs.hostage_shield = true;
            st.v3.prefs.prone_restored = true;
            st.v3.prefs.dir_movement = true;
            click(&mut st, Target::Tab(PLAYER));
            click(&mut st, Target::Group(1));
            let mut f_c_tac = render_at(&st, 1080).unwrap();
            assert!(f_c_tac.rows.iter().all(|r| r.enabled), "Tactical movement rows must be enabled");
            assert!(!f_c_tac.rows.iter().any(|r| r.name.contains("飞扑")));
            f_c_tac.menu_theme = crate::menu_d2d::THEME_VISOR;
            f_c_tac.esp_theme = 0;
            crate::overlay::render_frame_png(&f_c_tac, &out_dir.join("d2d-theme-C-v5-tactical.png"), 1.0, false, Some(Target::Row(0))).unwrap();

            // 战术目镜 → 战斗义体（保留黑墙协议，确认抓钩/超人已移除）
            click(&mut st, Target::Tab(VISOR));
            click(&mut st, Target::Group(1));
            let mut f_c_cyber = render_at(&st, 1080).unwrap();
            assert!(f_c_cyber.rows.iter().all(|r| r.enabled), "Combat cyberware rows must be enabled");
            assert_eq!(f_c_cyber.rows.len(), 2);
            f_c_cyber.menu_theme = crate::menu_d2d::THEME_VISOR;
            f_c_cyber.esp_theme = 2;
            crate::overlay::render_frame_png(&f_c_cyber, &out_dir.join("d2d-theme-C-v5-cyberware.png"), 1.0, false, Some(Target::Row(0))).unwrap();

            // 角色 → 淋湿与擦干子页（验证四项淋湿为持久开关 + 一键擦干复位）
            click(&mut st, Target::Tab(CHARACTER));
            click(&mut st, Target::Group(1));
            let wet_idx = Sheet::new(&st).rows.iter().position(|r| r.id == "wet").unwrap();
            click(&mut st, Target::Row(wet_idx));
            if Sheet::new(&st).rows.first().map(|r| r.id.as_str()) != Some("wet_all") {
                click(&mut st, Target::Row(wet_idx));
            }
            assert_eq!(Sheet::new(&st).rows[0].id, "wet_all");
            click(&mut st, Target::Row(0)); // 开启全身湿润
            click(&mut st, Target::Row(1)); // 开启仅皮肤湿润
            let mut f_c_wet = render_at(&st, 1080).unwrap();
            assert_eq!(f_c_wet.controls.get(0), Some(&Control::Switch(true)));
            assert_eq!(f_c_wet.controls.get(1), Some(&Control::Switch(true)));
            assert_eq!(f_c_wet.controls.get(2), Some(&Control::Switch(false)));
            assert_eq!(f_c_wet.controls.get(3), Some(&Control::Switch(false)));
            assert_eq!(f_c_wet.controls.get(4), Some(&Control::Run));
            f_c_wet.menu_theme = crate::menu_d2d::THEME_VISOR;
            f_c_wet.esp_theme = 0;
            crate::overlay::render_frame_png(&f_c_wet, &out_dir.join("d2d-theme-C-v51-wetness.png"), 1.0, false, Some(Target::Row(0))).unwrap();
            click(&mut st, Target::Row(4)); // 一键擦干，验证四项淋湿开关复位
            let f_c_dry = render_at(&st, 1080).unwrap();
            assert_eq!(f_c_dry.controls.get(0), Some(&Control::Switch(false)));
            assert_eq!(f_c_dry.controls.get(1), Some(&Control::Switch(false)));

            // 冲突覆盖弹窗 Direct2D 视觉验收（验证「替换并保存」按钮处于可用态）
            press(&mut st, Command::Back);
            click(&mut st, Target::Tab(PLAYER));
            click(&mut st, Target::Group(0));
            tap(&mut st, &[0x4b], Some(Command::Bind));
            tap(&mut st, &[0x7a], None); // 录入 F11（与 police_support 冲突）
            let mut f_c_conflict = render_at(&st, 1080).unwrap();
            assert_eq!(f_c_conflict.editor.as_ref().unwrap().buttons[BINDING_SAVE].0, "替换并保存");
            assert!(f_c_conflict.editor.as_ref().unwrap().buttons[BINDING_SAVE].1);
            f_c_conflict.menu_theme = crate::menu_d2d::THEME_VISOR;
            f_c_conflict.esp_theme = 0;
            crate::overlay::render_frame_png(&f_c_conflict, &out_dir.join("d2d-theme-C-v51-conflict-modal.png"), 1.0, false, None).unwrap();
            close_binding(&mut st.v3);

            // 世界 → 探索与门禁（展示全图自动开门与室内无限制奔跑，验证开启态开关渲染）
            st.v3.prefs.open_all_doors = true;
            click(&mut st, Target::Tab(WORLD));
            click(&mut st, Target::Group(4));
            let mut f_c_doors = render_at(&st, 1080).unwrap();
            assert!(f_c_doors.rows.iter().all(|r| r.enabled), "World exploration rows must be enabled");
            assert_eq!(f_c_doors.controls.get(0), Some(&Control::Switch(true)));
            assert_eq!(f_c_doors.controls.get(1), Some(&Control::Switch(false)));
            f_c_doors.menu_theme = crate::menu_d2d::THEME_VISOR;
            f_c_doors.esp_theme = 0;
            crate::overlay::render_frame_png(&f_c_doors, &out_dir.join("d2d-theme-C-v5-world-doors.png"), 1.0, false, Some(Target::Row(0))).unwrap();

            // 设置页 + 潜行信标（展示菜单视觉风格项）
            click(&mut st, Target::Tab(SETTINGS));
            let mut f_c_stealth = render_at(&st, 1080).unwrap();
            f_c_stealth.menu_theme = crate::menu_d2d::THEME_VISOR;
            f_c_stealth.esp_theme = 3;
            crate::overlay::render_frame_png(&f_c_stealth, &out_dir.join("d2d-theme-C-stealth.png"), 1.0, false, None).unwrap();

            // 体型滑块左侧停靠面板（风格 C，含可用状态与非零滑块值）
            click(&mut st, Target::Tab(CHARACTER));
            click(&mut st, Target::Group(2));
            click(&mut st, Target::Row(0));
            let mut f_body = render_at(&st, 1080).unwrap();
            f_body.menu_theme = crate::menu_d2d::THEME_VISOR;
            f_body.esp_theme = 0;
            if let Some(body) = f_body.f4.as_mut().and_then(|f| f.body_slider.as_mut()) {
                body.ready = true;
                body.lead = "Lucia".into();
                body.dirty = true;
                body.status = "原生体型滑块已就绪 · 实时预览".into();
                for (i, row) in body.rows.iter_mut().enumerate() {
                    row.enabled = true;
                    row.value = match i { 0 => 32, 1 => -18, 2 => 14, 3 => 45, 4 => -8, _ => 0 };
                }
            }
            assert!(f_body.f4.as_ref().and_then(|f| f.body_slider.as_ref()).is_some());
            crate::overlay::render_frame_png(&f_body, &out_dir.join("d2d-theme-C-body.png"), 1.0, false, None).unwrap();

            // 快捷键绑定弹窗（风格 C）
            let mut st_modal = loaded();
            click(&mut st_modal, Target::Tab(PLAYER));
            click(&mut st_modal, Target::Key(0));
            let mut f_modal = render_at(&st_modal, 1080).unwrap();
            f_modal.menu_theme = crate::menu_d2d::THEME_VISOR;
            f_modal.esp_theme = 0;
            assert!(f_modal.editor.is_some());
            crate::overlay::render_frame_png(&f_modal, &out_dir.join("d2d-theme-C-modal.png"), 1.0, false, None).unwrap();

            // 构造风格 B 衣柜停靠面板帧（含分类、组件列表与提示）
            let mut f_wardrobe = f_b.clone();
            f_wardrobe.title = "衣柜服装".into();
            f_wardrobe.note = "左键拖拽 360° 旋转 · 滚轮缩放 · 右侧视角快捷栏".into();
            f_wardrobe.rows = vec![
                Row { name: "吊带背心".into(), value: "03 / 12 · 已穿戴".into(), on: true, enabled: true },
                Row { name: "战术短夹克".into(), value: "01 / 08".into(), on: false, enabled: true },
                Row { name: "街头卫衣".into(), value: "02 / 06".into(), on: false, enabled: true },
                Row { name: "皮质机车夹克".into(), value: "04 / 10".into(), on: false, enabled: true },
                Row { name: "无袖露腰上衣".into(), value: "01 / 05".into(), on: false, enabled: true },
            ];
            f_wardrobe.controls = vec![
                Control::Run,
                Control::Run,
                Control::Run,
                Control::Run,
                Control::Run,
            ];
            f_wardrobe.picked = 0;
            f_wardrobe.first = 0;
            f_wardrobe.f4 = Some(F4Frame {
                appearance_preview: true,
                wardrobe: Some(crate::overlay::WardrobeFrame {
                    tab: 0,
                    filters: true,
                    filter: 0,
                    can_keep: true,
                    can_cancel: true,
                    can_save: true,
                    preset_id: None,
                    actor: "Lucia".into(),
                    body_snapshot: Some(true),
                    categories: vec![
                        ("上衣".into(), true),
                        ("下装".into(), false),
                        ("鞋袜".into(), false),
                        ("配饰".into(), false),
                        ("套装".into(), false),
                    ],
                }),
                ..Default::default()
            });
            crate::overlay::render_frame_png(&f_wardrobe, &out_dir.join("d2d-theme-B-wardrobe.png"), 1.0, false, Some(Target::Row(1))).unwrap();

            for file in [
                "d2d-theme-A-main.png",
                "d2d-theme-B-main.png",
                "d2d-theme-C-native.png",
                "d2d-theme-C-kiroshi.png",
                "d2d-theme-C-stealth.png",
                "d2d-theme-C-modal.png",
                "d2d-theme-C-body.png",
                "d2d-theme-B-wardrobe.png",
                "d2d-anim-A-open50.png",
                "d2d-anim-B-open45.png",
                "d2d-anim-C-open45.png",
                "d2d-anim-C-close45.png",
            ] {
                let meta = std::fs::metadata(out_dir.join(file)).unwrap();
                assert!(meta.len() > 2000, "{file} PNG size too small: {}", meta.len());
            }
        })
    }
}
