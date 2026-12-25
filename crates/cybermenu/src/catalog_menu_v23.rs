//! 目录浏览只改变预览。确认后交回已有的生成和发放入口。
use super::*;
use crate::overlay::{CatalogFrame, Pointer, catalog_capacity};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::LazyLock;
use std::time::Duration;

#[path = "catalog_guns_v1.rs"]
mod firearms;
use firearms::{CATALOG, Grant, Gun, Mode};

const COLUMNS: usize = 3;
const MAX_QUERY: usize = 96;

static PRIMARY_TYPES: LazyLock<HashMap<u32, u32>> = LazyLock::new(|| {
    include_str!("../data/item-primary-types-v24.tsv")
        .lines()
        .filter_map(|line| {
            let (code, item) = line.split_once('\t')?;
            Some((
                u32::from_str_radix(code, 16).ok()?,
                u32::from_str_radix(item, 16).ok()?,
            ))
        })
        .collect()
});

static PREVIEW_KEYS: LazyLock<std::collections::HashSet<String>> = LazyLock::new(|| {
    path()
        .into_iter()
        .filter_map(|path| path.parent().map(|parent| parent.join("previews")))
        .filter_map(|folder| std::fs::read_dir(folder).ok())
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let file = entry.file_name().into_string().ok()?;
            file.strip_suffix(".bmp").map(str::to_ascii_uppercase)
        })
        .collect()
});

#[derive(Default)]
pub(super) struct Gallery {
    pub(super) browse: Browse,
    seats: HashMap<u64, (Option<u8>, Instant)>,
    next_seat_probe: Option<Instant>,
}

#[derive(Default)]
pub(super) struct Browse {
    query: String,
    editing: Option<String>,
    group: usize,
    group_focus: Option<usize>,
    other_items: bool,
    model: Option<ModelBrowse>,
    pending_grant: Option<(GrantTarget, usize)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GrantTarget {
    Direct(u32),
    Existing(u32),
}

struct ModelBrowse {
    gun: u32,
    query: String,
    cursor: usize,
    top: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Kind {
    Vehicles,
    Weapons,
    OtherItems,
}

impl Kind {
    fn fields(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Vehicles => &[
                ("类型", "Type"),
                ("座位", "Seats"),
                ("驱动", "Drive"),
                ("默认车身耐久", "Default body health"),
                ("车辆质量", "Vehicle mass"),
                ("参考登记费", "Registration estimate"),
                ("速度评分", "Speed rating"),
                ("加速评分", "Acceleration rating"),
                ("单机现金目录价", "Story-mode cash list price"),
                ("公路操控", "On-road handling"),
                ("越野操控", "Off-road handling"),
                ("强度评分", "Strength rating"),
            ],
            Self::Weapons => &[
                ("类型", "Type"),
                ("分类", "Category"),
                ("基础伤害", "Base damage"),
                ("弹匣容量", "Magazine capacity"),
                ("定义射程", "Defined range"),
                ("单机现金目录价", "Story-mode cash list price"),
                ("伤害评分", "Damage rating"),
                ("精度评分", "Accuracy rating"),
                ("操控评分", "Handling rating"),
            ],
            Self::OtherItems => &[
                ("类型", "Type"),
                ("分类", "Category"),
                ("每次购买数量", "Quantity per purchase"),
                ("单机现金目录价", "Story-mode cash list price"),
            ],
        }
    }
}

pub(super) fn kind(menu: &Menu) -> Option<Kind> {
    match menu.nav.view {
        View::Extra(ExtraPage::VehicleCatalog | ExtraPage::VehicleGroup(_), _) => {
            Some(Kind::Vehicles)
        }
        View::Extra(ExtraPage::NamedWeapons, _) if menu.gallery.browse.other_items => {
            Some(Kind::OtherItems)
        }
        View::Extra(ExtraPage::NamedWeapons, _) => Some(Kind::Weapons),
        _ => None,
    }
}

#[derive(Clone, Copy)]
struct Record<'a> {
    choice: Option<Choice>,
    name: &'a str,
    hash: u32,
    item_type: u32,
    group: &'a str,
    model: Option<&'static Gun>,
    grant: Option<(&'static Grant, usize)>,
    direct: bool,
    counts: (usize, usize),
}

impl Record<'_> {
    fn code(&self) -> String {
        match self.choice {
            Some(Choice::Spawn(_)) => self.name.to_ascii_uppercase(),
            _ => format!("{:08X}", self.hash),
        }
    }

    fn title(&self, english: bool) -> String {
        if let Some(model) = self.model {
            if self.direct {
                return if english { "Single item · Default" } else { "单件发放 · 默认配置" }.to_owned();
            }
            if let Some((grant, index)) = self.grant {
                let label = match (english, grant.set()) {
                    (false, false) => "单件配置",
                    (false, true) => "组合预设",
                    (true, false) => "Single item",
                    (true, true) => "Loadout",
                };
                return format!("{label} {index:02}");
            }
            if self.choice.is_some() {
                return if english { "Existing item option" } else { "原有物品配置" }.to_owned();
            }
            return (if english { model.en } else { model.zh }).to_owned();
        }
        if !matches!(self.choice, Some(Choice::Spawn(_))) {
            let code = self.code();
            let label = self
                .name
                .strip_suffix(&code)
                .unwrap_or(self.name)
                .trim_end();
            let label = label.strip_suffix('·').unwrap_or(label).trim();
            return if label.is_empty() {
                code
            } else {
                label.to_owned()
            };
        }
        let code = self.code();
        if !english && let Some(label) = VEHICLE_NAMES.get(code.as_str()) {
            return (*label).to_owned();
        }
        code
    }

    fn matches(&self, query: &str) -> bool {
        query.is_empty()
            || self.name.to_ascii_lowercase().contains(query)
            || self.group.to_ascii_lowercase().contains(query)
            || self.code().to_ascii_lowercase().contains(query)
            || self.model.is_some_and(|model| model_matches(model, query))
            || self.direct && ["默认配置", "单件发放", "default", "single item"].into_iter().any(|label| label.contains(query))
            || self.grant.is_some_and(|(grant, _)| self.model.is_some_and(|model| {
                grant.known.iter().any(|id| format!("{id:08x}").contains(query))
                    || [false, true].iter().any(|&english| CATALOG.other_parts(model.kind, grant, english).to_ascii_lowercase().contains(query))
            }))
            || matches!(self.choice, Some(Choice::Spawn(_)))
                && VEHICLE_NAMES
                    .get(self.code().as_str())
                    .is_some_and(|name| name.to_ascii_lowercase().contains(query))
    }

    fn available(&self) -> bool {
        self.choice.is_some() || self.model.is_some()
    }

    fn grant_target(&self) -> Option<GrantTarget> {
        if self.direct {
            return Some(GrantTarget::Direct(self.item_type));
        }
        (self.model.is_some() && self.choice.is_some()).then_some(GrantTarget::Existing(self.hash))
    }

    fn shortcut_id(&self, state: &State) -> Option<String> {
        if let Some(choice) = self.choice {
            return shortcuts::id(state, Entry::Existing(choice));
        }
        self.model.map(|model| format!("gun.{:08X}", model.kind))
    }

    fn value(&self, menu: &Menu) -> String {
        if let Some(model) = self.model {
            if self.direct || self.choice.is_some() && self.grant.is_none() {
                return self.code();
            }
            if let Some((grant, _)) = self.grant {
                return if grant.set() {
                    format!("{} · {} {}", self.code(), grant.count, menu.tr("项", "items"))
                } else {
                    self.code()
                };
            }
            let (solo, sets) = self.counts;
            let mode = match model.mode {
                Mode::Completed => menu.tr("原仅预览", "Previously preview-only"),
                Mode::New => menu.tr("新增型号", "New model"),
                Mode::Existing => "",
            };
            let status = if solo + sets != 0 {
                format!("{} · {} {}", menu.tr("单件发放", "Single item"), solo + sets, menu.tr("种原有配置", "existing options"))
            } else {
                menu.tr("单件发放", "Single item").to_owned()
            };
            let name = if menu.prefs.english || model.zh == model.en { self.code() } else { model.en.to_owned() };
            return if mode.is_empty() {
                format!("{name} · {status}")
            } else {
                format!("{name} · {mode} · {status}")
            };
        }
        self.code()
    }
}

fn model_matches(model: &Gun, query: &str) -> bool {
    let (zh, en) = firearms::GROUPS[model.group];
    let code = format!("{:08X}", model.kind);
    let matches = |label: &str| label.to_ascii_lowercase().contains(query) || f4::phonetic(label, query);
    let mode_labels: &[&str] = match model.mode {
        Mode::Completed => &["补齐", "原仅预览", "Completed", "Previously preview-only"],
        Mode::New => &["新增", "New model"],
        Mode::Existing => &[],
    };
    [model.zh, model.en, code.as_str(), zh, en].into_iter().any(matches)
        || mode_labels.iter().copied().any(matches)
        || model.mode != Mode::Existing && ["补齐与新增", "Completed & new"].into_iter().any(matches)
}

// 原物品编号仍可发放；有明确型号映射的旧物品归入同一型号页，避免重复的目录行。
fn native_model_options(state: &State) -> HashMap<u32, Vec<usize>> {
    let known: HashMap<_, _> = state.v3.weapons.iter()
        .map(|weapon| (weapon.hash, weapon.item_type)).collect();
    let mut options: HashMap<u32, Vec<usize>> = HashMap::new();
    for (i, (id, _)) in state.items.iter().enumerate() {
        if CATALOG.has_grant(*id) || LOADOUTS.iter().any(|(code, _)| code == id) {
            continue;
        }
        let item_type = known.get(id).copied().filter(|kind| *kind != 0)
            .or_else(|| PRIMARY_TYPES.get(id).copied()).unwrap_or(*id);
        if CATALOG.gun(item_type).is_some() {
            options.entry(item_type).or_default().push(i);
        }
    }
    options
}

fn gun_records<'a>(state: &'a State, query: &str, filtered: bool, native: &HashMap<u32, Vec<usize>>) -> Vec<Record<'a>> {
    let menu = &state.v3;
    let indexes: HashMap<_, _> = state.items.iter().enumerate()
        .map(|(index, (id, _))| (*id, index)).collect();
    if let Some(current) = menu.gallery.browse.model.as_ref().and_then(|choice| CATALOG.gun(choice.gun)) {
        let (zh, en) = firearms::GROUPS[current.group];
        let mut number = [0, 0];
        let mut rows = vec![Record {
            choice: None, name: current.en, hash: current.kind,
            item_type: current.kind, group: menu.tr(zh, en),
            model: Some(current), grant: None, direct: true, counts: (0, 0),
        }];
        rows.extend(current.grants.iter().filter_map(|grant| {
            let index = *indexes.get(&grant.id)?;
            let slot = usize::from(grant.set());
            number[slot] += 1;
            Some(Record {
                choice: Some(Choice::Give(index)), name: current.en, hash: grant.id,
                item_type: current.kind, group: menu.tr(zh, en),
                model: Some(current), grant: Some((grant, number[slot])), direct: false, counts: (0, 0),
            })
        }));
        rows.extend(native.get(&current.kind).into_iter().flatten().map(|&index| Record {
            choice: Some(Choice::Give(index)), name: &state.items[index].1, hash: state.items[index].0,
            item_type: current.kind, group: menu.tr(zh, en),
            model: Some(current), grant: None, direct: false, counts: (0, 0),
        }));
        rows.retain(|row| row.matches(query));
        return rows;
    }
    let group = if filtered { menu.gallery.browse.group } else { 0 };
    let mut rows: Vec<_> = CATALOG.guns.iter().filter(|gun| gun.in_group(group)).map(|gun| {
        let (zh, en) = firearms::GROUPS[gun.group];
        let mut counts = (native.get(&gun.kind).map_or(0, Vec::len), 0);
        let choices = gun.grants.iter().filter(|grant| indexes.contains_key(&grant.id));
        for grant in choices {
            if grant.set() { counts.1 += 1; } else { counts.0 += 1; }
        }
        Record {
            choice: None, name: gun.en, hash: gun.kind, item_type: gun.kind, group: menu.tr(zh, en),
            model: Some(gun), grant: None, direct: false, counts,
        }
    }).filter(|row| row.matches(query))
      .filter(|row| !filtered || !menu.f4.enabled || !query.is_empty()
                || !f4::catalog_flags(menu,&format!("gun.{:08X}",row.item_type)).1).collect();
    if group == firearms::SUPPLEMENTAL {
        rows.sort_by_key(|row| row.model.is_some_and(|model| model.mode == Mode::New));
    }
    rows
}

fn records(state: &State, kind: Kind, filtered: bool) -> Vec<Record<'_>> {
    let menu = &state.v3;
    let query = if filtered {
        menu.gallery.browse.query.trim().to_ascii_lowercase()
    } else {
        String::new()
    };
    if kind == Kind::Vehicles {
        let group = if filtered {
            menu.gallery.browse.group
        } else {
            0
        };
        return menu
            .vehicle_groups
            .iter()
            .enumerate()
            .filter(|(i, _)| group == 0 || group == i + 1)
            .flat_map(|(_, bucket)| {
                let (zh, en) = VEHICLE_GROUP_NAMES[bucket.category];
                bucket.models.iter().map(move |&i| Record {
                    choice: Some(Choice::Spawn(i)),
                    name: &state.models[i],
                    hash: 0,
                    item_type: 0,
                    group: menu.tr(zh, en),
                    model: None, grant: None, direct: false, counts: (0, 0),
                })
            })
            .filter(|record| record.matches(&query))
            .collect();
    }
    let native = native_model_options(state);
    let mut firearms = if kind == Kind::Weapons { gun_records(state, &query, filtered, &native) } else { Vec::new() };
    if kind == Kind::Weapons && (menu.gallery.browse.model.is_some() || filtered && menu.gallery.browse.group != 0) {
        return firearms;
    }
    let names: HashMap<_, _> = menu
        .weapons
        .iter()
        .map(|weapon| (weapon.item_index, weapon))
        .collect();
    let categories: HashMap<_, _> = state
        .item_classifications
        .iter()
        .map(|row| (row.hash, row))
        .collect();
    let grouped_indexes: std::collections::HashSet<_> = native.into_values().flatten().collect();
    firearms.extend(state
        .items
        .iter()
        .enumerate()
        .filter_map(|(i, (hash, label))| {
            let category = categories.get(hash);
            if CATALOG.has_grant(*hash) || LOADOUTS.iter().any(|(id, _)| id == hash) || grouped_indexes.contains(&i) {
                return None;
            }
            let weapon = names.get(&i).filter(|weapon| weapon.hash == *hash);
            let is_weapon = weapon.is_some() || category.is_some_and(|c| c.category == "单件武器");
            if is_weapon != (kind == Kind::Weapons) {
                return None;
            }
            let group = category.map_or("", |c| item_group(menu, &c.group));
            let (name, item_type) = weapon.map_or(
                (
                    label.as_str(),
                    PRIMARY_TYPES.get(hash).copied().unwrap_or_default(),
                ),
                |w| (w.name.as_str(), w.item_type),
            );
            Some(Record {
                choice: Some(Choice::Give(i)),
                name,
                hash: *hash,
                item_type,
                group,
                model: None, grant: None, direct: false, counts: (0, 0),
            })
        })
        .filter(|record| kind == Kind::OtherItems || record.matches(&query))
    );
    if kind == Kind::OtherItems && filtered {
        let groups = other_groups(menu, &firearms);
        let group = groups.get(menu.gallery.browse.group).filter(|_| menu.gallery.browse.group != 0);
        firearms.retain(|record| {
            group.is_none_or(|group| other_group_label(menu, record.group) == *group) && record.matches(&query)
        });
    }
    firearms
}

pub(super) fn f4_gun_count() -> usize {
    CATALOG.guns.len()
}

pub(super) fn f4_search(state: &State, query: &str) -> Vec<(String, String, Entry)> {
    let query = query.trim().to_ascii_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    let menu = &state.v3;
    let includes = |name: &str| name.to_ascii_lowercase().contains(&query) || f4::phonetic(name,&query);
    let mut matches = Vec::new();
    for group in &menu.vehicle_groups {
        let (group_zh, group_en) = VEHICLE_GROUP_NAMES[group.category];
        let matches_group = includes(group_zh) || includes(group_en);
        for &index in &group.models {
            let model = &state.models[index];
            let code = model.to_ascii_uppercase();
            let zh = VEHICLE_NAMES.get(code.as_str()).copied().unwrap_or(&code);
            if matches_group || includes(model) || includes(zh) {
                let entry = Entry::Existing(Choice::Spawn(index));
                if let Some(id) = shortcuts::id(state, entry) {
                    matches.push((id, menu.tr(zh, &code).to_owned(), entry));
                }
            }
        }
    }
    for gun in &CATALOG.guns {
        let code = format!("{:08X}", gun.kind);
        if model_matches(gun, &query) {
            matches.push((
                format!("gun.{code}"),
                menu.tr(gun.zh, gun.en).to_owned(),
                Entry::Open(ExtraPage::NamedWeapons),
            ));
        }
    }
    matches
}

fn f4_gun_kind(id: &str) -> Option<u32> {
    let code = id.strip_prefix("gun.")?;
    if code.len() != 8 || !code.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(code, 16).ok()
}

pub(super) fn f4_gun_valid(id: &str) -> bool {
    f4_gun_kind(id).and_then(|kind| CATALOG.gun(kind)).is_some()
}

pub(super) fn f4_gun(state: &State, id: &str) -> Option<String> {
    let gun = CATALOG.gun(f4_gun_kind(id)?)?;
    Some(state.v3.tr(gun.zh, gun.en).to_owned())
}

pub(super) fn f4_preview(state: &mut State, id: &str) {
    let Some(gun) = f4_gun_kind(id) else {
        return;
    };
    if kind(&state.v3) != Some(Kind::Weapons) {
        return;
    }
    // 图鉴型号行排在异步加载的武器条目前，刷新时可按原游标保留预览。
    if let Some(index) = records(state, Kind::Weapons, true)
        .iter()
        .position(|row| row.model.is_some_and(|model| model.kind == gun) && row.grant.is_none())
    {
        set_cursor(&mut state.v3, index);
        state.v3.revise();
    }
}

pub(super) fn f4_open_model(state: &mut State, id: &str) -> bool {
    if !f4_gun_valid(id) || kind(&state.v3) != Some(Kind::Weapons) {
        return false;
    }
    let gun = f4_gun_kind(id).expect("型号已通过验证");
    if state.v3.gallery.browse.model.is_some() {
        back_model(&mut state.v3);
    }
    reset_modal(&mut state.v3);
    state.v3.gallery.browse.group = 0;
    state.v3.gallery.browse.query.clear();
    f4_preview(state, id);
    let chosen = cursor(&state.v3);
    let menu = &mut state.v3;
    open_model(menu, gun, chosen, 0);
    true
}

fn desc(menu: &Menu, record: &Record<'_>) -> super::catalog_metadata::Details {
    let en = menu.prefs.english;
    match record.choice {
        Some(Choice::Spawn(_)) => {
            let model = model_hash(&record.name.to_ascii_lowercase());
            let seats = menu.gallery.seats.get(&model).and_then(|entry| entry.0);
            super::catalog_metadata::vehicle(record.name, seats, en)
        }
        _ if kind(menu) == Some(Kind::Weapons) => {
            let label = record.model.map_or_else(|| record.title(false), |gun| gun.en.to_owned());
            super::catalog_metadata::weapon(record.item_type, &label, en)
        }
        _ => {
            let identity = if record.item_type != 0 {
                record.item_type
            } else {
                record.hash
            };
            super::catalog_metadata::item(identity, &record.title(false), en)
        }
    }
}

fn photo(root: Option<&std::path::Path>, record: &Record<'_>) -> Option<PathBuf> {
    let root = root?;
    if let Some(model) = record.model {
        if record.choice.is_some() && PREVIEW_KEYS.contains(&format!("ITEM_{:08X}", record.hash)) {
            return Some(root.join(format!("ITEM_{:08X}.bmp", record.hash)));
        }
        if let Some(grant) = model.grants.iter().filter(|grant| !grant.set()).find(|grant| {
            PREVIEW_KEYS.contains(&format!("ITEM_{:08X}", grant.id))
        }) {
            return Some(root.join(format!("ITEM_{:08X}.bmp", grant.id)));
        }
        let picture = match model.en {
            "Klose K17" => "KLOSE_K17",
            "Duke 1922" => "DUKE_1922",
            "Girardi ES9" => "GIRARDI_ES9",
            _ => {
                let code = format!("ITEM_{:08X}", model.kind);
                if PREVIEW_KEYS.contains(&code) {
                    return Some(root.join(code).with_extension("bmp"));
                }
                return PRIMARY_TYPES.iter().filter(|(_, kind)| **kind == model.kind)
                    .map(|(&id, _)| format!("ITEM_{id:08X}"))
                    .filter(|code| PREVIEW_KEYS.contains(code))
                    .min()
                    .map(|code| root.join(code).with_extension("bmp"));
            }
        };
        return Some(root.join(picture).with_extension("bmp"));
    }
    let key = match record.choice {
        Some(Choice::Spawn(_)) => {
            let code = record.code();
            if !code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                return None;
            }
            code
        }
        Some(Choice::Give(_)) => {
            let code = format!("ITEM_{:08X}", record.hash);
            if PREVIEW_KEYS.contains(&code) {
                return Some(root.join(code).with_extension("bmp"));
            }
            let name = record.title(false);
            let special = match name.as_str() {
                "克洛泽K17" | "Klose K17" => "KLOSE_K17",
                "公爵1922" | "Duke 1922" => "DUKE_1922",
                "吉拉迪ES9" | "Girardi ES9" => "GIRARDI_ES9",
                "手电筒" | "Flashlight" => "FLASHLIGHT",
                _ => "",
            };
            if special.is_empty() {
                format!("ITEM_{:08X}", record.hash)
            } else {
                special.into()
            }
        }
        _ => return None,
    };
    // 缺图和无效文件由绘制缓存统一处理。渲染循环不扫描文件系统。
    Some(root.join(key).with_extension("bmp"))
}

fn cursor(menu: &Menu) -> usize {
    match menu.nav.view {
        View::Extra(_, index) => index,
        _ => 0,
    }
}

fn set_cursor(menu: &mut Menu, index: usize) {
    if let View::Extra(_, picked) = &mut menu.nav.view {
        *picked = index;
    }
}

fn reset_rows(menu: &mut Menu) {
    set_cursor(menu, 0);
    menu.top = 0;
    menu.free = false;
    menu.notice = None;
    menu.revise();
}

fn open_model(menu: &mut Menu, gun: u32, chosen: usize, first: usize) {
    menu.gallery.browse.model = Some(ModelBrowse {
        gun, query: std::mem::take(&mut menu.gallery.browse.query),
        cursor: chosen, top: first,
    });
    menu.keys.stop_repeat();
    reset_rows(menu);
}

pub(super) fn enter(menu: &mut Menu, page: ExtraPage) {
    let group = if let ExtraPage::VehicleGroup(group) = page {
        group + 1
    } else {
        0
    };
    menu.gallery.browse = Browse {
        group,
        ..Browse::default()
    };
    menu.top = 0;
    menu.free = false;
}

pub(super) fn reset_modal(menu: &mut Menu) {
    menu.gallery.browse.editing = None;
    menu.gallery.browse.group_focus = None;
    menu.gallery.browse.pending_grant = None;
}

pub(super) fn back_model(menu: &mut Menu) -> bool {
    if kind(menu) != Some(Kind::Weapons) { return false; }
    let Some(saved) = menu.gallery.browse.model.take() else { return false };
    reset_modal(menu);
    menu.gallery.browse.query = saved.query;
    set_cursor(menu, saved.cursor);
    menu.top = saved.top;
    menu.notice = None;
    menu.free = false;
    menu.keys.stop_repeat();
    menu.revise();
    true
}

fn top(menu: &Menu, len: usize, picked: usize, limit: usize) -> usize {
    let stride = if menu.prefs.catalog_grid { COLUMNS } else { 1 };
    let last_page = len.div_ceil(stride).saturating_sub(limit / stride);
    let start = (menu.top / stride).min(last_page);
    let row = picked / stride;
    let page_size = limit / stride;
    if menu.free {
        start * stride
    } else {
        start.min(row).max((row + 1).saturating_sub(page_size)) * stride
    }
}

fn other_group_label<'a>(menu: &Menu, group: &'a str) -> &'a str {
    if group.is_empty() { menu.tr("待识别", "Unidentified") } else { group }
}

fn other_groups(menu: &Menu, records: &[Record<'_>]) -> Vec<String> {
    let mut labels = vec![menu.tr("全部", "All items").to_owned()];
    for record in records {
        let label = other_group_label(menu, record.group);
        if !labels.iter().any(|value| value == label) {
            labels.push(label.to_owned());
        }
    }
    labels
}

fn groups(state: &State, kind: Kind) -> Vec<String> {
    let menu = &state.v3;
    if kind == Kind::Weapons {
        return firearms::GROUPS.iter().map(|&(zh, en)| menu.tr(zh, en).to_owned()).collect();
    }
    if kind == Kind::OtherItems {
        return other_groups(menu, &records(state, kind, false));
    }
    std::iter::once(menu.tr("全部", "All classes").into())
        .chain(menu.vehicle_groups.iter().map(|group| {
            let (zh, en) = VEHICLE_GROUP_NAMES[group.category];
            menu.tr(zh, en).to_owned()
        }))
        .collect()
}

fn shortcut(state: &State, record: &Record<'_>, index: usize) -> Option<(usize, Option<String>)> {
    let id = record.shortcut_id(state)?;
    let binding = state
        .v3
        .bindings
        .index(&id)
        .and_then(|i| state.v3.bindings.get(i));
    Some((index, binding.map(|chord| chord.to_string())))
}

fn grant_prompt(menu: &Menu, record: &Record<'_>) -> Option<(String, String)> {
    let model = record.model?;
    let en = menu.prefs.english;
    let what = if en { model.en } else { model.zh };
    if record.direct {
        let info = if model.group <= 8 {
            menu.tr("仅发放当前型号并补充对应弹药。", "Grant only this model and its ammunition.")
        } else {
            menu.tr("仅发放当前型号。", "Grant only this model.")
        };
        return Some((
            menu.tr("确认单件发放", "Confirm single model").to_owned(),
            format!("{what} · {:08X}\n{info}", model.kind),
        ));
    }
    if record.choice.is_some() && record.grant.is_none() {
        return Some((
            menu.tr("确认发放原有物品配置", "Confirm existing item option").to_owned(),
            format!("{what} · {:08X}", record.hash),
        ));
    }
    let (grant, _) = record.grant?;
    let title = if grant.set() {
        menu.tr("确认发放整套组合", "Confirm full loadout").to_owned()
    } else {
        menu.tr("确认发放单件配置", "Confirm single item").to_owned()
    };
    let text = if grant.set() {
        let others = CATALOG.other_parts(model.kind, grant, en);
        if en {
            format!("{what} · {:08X}\nOther contents · {others}", grant.id)
        } else {
            format!("{what} · {:08X}\n其它内容 · {others}", grant.id)
        }
    } else {
        format!("{what} · {:08X}", grant.id)
    };
    Some((title, text))
}

fn capacity(menu: &Menu, _kind: Kind, height: i32, grid: bool) -> usize {
    if menu.f4.enabled { 6 } else { catalog_capacity(height, grid) }
}

fn f4_record_id(state:&State,record:&Record<'_>)->String {
    record.shortcut_id(state).map_or_else(String::new, |id| {
        if id.starts_with("gun.") {id} else {format!("key.{id}")}
    })
}

pub(super) fn frame(state: &State, kind: Kind, height: i32, mut note: String) -> Frame {
    let menu = &state.v3;
    let items = records(state, kind, true);
    let len = items.len();
    let picked = cursor(menu).min(len.saturating_sub(1));
    let grid = menu.prefs.catalog_grid;
    let limit=capacity(menu,kind,height,grid);
    let first = top(menu, len, picked, limit);
    let row_items = items.iter().skip(first).take(limit);
    let selected = items.get(picked);
    let folder = path().and_then(|path| path.parent().map(|p| p.join("previews")));
    let english = menu.prefs.english;
    let mut details = selected.map(|item| desc(menu, item)).unwrap_or_default();
    if let Some(item) = selected
        && !item.group.is_empty()
        && kind != Kind::Vehicles
    {
        details.facts.insert(
            0,
            (
                menu.tr("分类", "Category").to_owned(),
                item.group.to_owned(),
            ),
        );
    }
    let facts = kind
        .fields()
        .iter()
        .map(|&(zh, en)| {
            let label = menu.tr(zh, en);
            let found = details
                .facts
                .iter_mut()
                .find(|(field, value)| field == label && !value.is_empty());
            let value = found.map_or_else(
                || menu.tr("暂无信息", "No information").to_owned(),
                |(_, value)| std::mem::take(value),
            );
            (label.to_owned(), value)
        })
        .collect();
    if kind == Kind::Weapons && menu.catalog_generation.is_some() && menu.notice.is_none() {
        note = menu
            .tr(
                "正在读取游戏中的武器名称",
                "Reading weapon names from the game",
            )
            .into();
    }
    let vehicle = kind == Kind::Vehicles;
    let browsing_model = kind == Kind::Weapons && menu.gallery.browse.model.is_some();
    let group_labels = (!browsing_model && (menu.f4.enabled || kind != Kind::OtherItems))
        .then(|| groups(state, kind));
    let total = if menu.gallery.browse.query.trim().is_empty() && (browsing_model || menu.gallery.browse.group == 0) {
        len
    } else {
        records(state, kind, false).len()
    };
    let gun_count = items.iter().filter(|r| r.model.is_some()).count();
    let ready_count = items.iter().filter(|r| r.model.is_some() && r.available()).count();
    let pending = menu.gallery.browse.pending_grant.zip(selected).and_then(|((target, focus), record)| {
        (record.grant_target() == Some(target)).then(|| grant_prompt(menu, record).map(|prompt| (focus, prompt))).flatten()
    });
    let picker = if let Some((focus, _)) = &pending {
        Some((*focus, vec![
            menu.tr("取消", "Cancel").to_owned(),
            menu.tr("确认发放", "Confirm grant").to_owned(),
        ]))
    } else {
        menu.gallery.browse.group_focus.zip(group_labels.clone())
    };
    if let Some(record) = selected {
        if let Some((grant, _)) = record.grant {
            details.origin = if grant.set() {
                let others = CATALOG.other_parts(record.item_type, grant, english);
                format!("{} · {others}", menu.tr("随组合一并发放", "Also included"))
            } else {
                menu.tr("配件、涂装和弹量差异暂无资料", "Attachment, finish and ammo differences unverified").to_owned()
            };
        } else if record.direct {
            details.origin = menu.tr("默认单件配置，仅发放当前型号", "Default single item; grant only this model").to_owned();
        } else if record.model.is_some() {
            details.origin = if record.choice.is_some() {
                menu.tr("已有物品编号，保留原发放方式", "Existing item ID with original grant behavior").to_owned()
            } else {
                menu.tr("打开后选择默认单件或已有配置", "Choose the default single item or an existing option").to_owned()
            };
        }
    }
    let (zh, en) = tabs(menu.nav.category.unwrap_or(if vehicle { 2 } else { 3 }));
    let f4 = menu.f4.enabled.then(||{
        let mut meta=crate::overlay::F4Frame{ subpage:true,gun_filters:group_labels.is_some(),group:menu.gallery.browse.group,..Default::default() };
        if let Some(labels) = &group_labels {
            let all_items = (kind == Kind::OtherItems).then(|| records(state, kind, false));
            for (i, label) in labels.iter().enumerate() {
                let count = match kind {
                    Kind::Vehicles if i == 0 => menu.vehicle_groups.iter().map(|group| group.models.len()).sum(),
                    Kind::Vehicles => menu.vehicle_groups[i - 1].models.len(),
                    Kind::Weapons => CATALOG.guns.iter().filter(|g| g.in_group(i)).count(),
                    Kind::OtherItems => all_items.as_ref().unwrap().iter()
                        .filter(|record| i == 0 || other_group_label(menu, record.group) == label).count(),
                };
                meta.groups.push(format!("{label}  {count}"));
            }
        }
        for row in row_items.clone() {
            let id=f4_record_id(state,row);
            let (pin,hidden)=f4::catalog_flags(menu,&id);
            meta.ids.push(id);
            meta.pinned.push(pin);
            meta.hidden.push(hidden);
            meta.tags.push(if browsing_model {
                row.value(menu)
            } else if kind == Kind::Weapons {
                format!("{} · {}", row.group, row.value(menu))
            } else {
                format!("{} · {}", row.code(), other_group_label(menu, row.group))
            });
        }
        meta.hide_enabled=kind == Kind::Weapons && selected.is_some_and(|r|r.model.is_some()&&!browsing_model);
        meta
    });
    Frame {
        f4,
        height,
        total: len,
        revision: menu.revision,
        english,
        menu_theme: menu.prefs.menu_theme,
        esp_theme: menu.prefs.esp_theme,
        tab: menu.nav.category,
        tabs: (0..MAIN.len())
            .map(|i| {
                let (zh, en) = tabs(i);
                menu.tr(zh, en).to_owned()
            })
            .collect(),
        breadcrumb: menu.tr(zh, en).to_owned(),
        title: if browsing_model {
            selected.and_then(|record| record.model).or_else(|| menu.gallery.browse.model.as_ref().and_then(|m| CATALOG.gun(m.gun)))
                .map_or(menu.tr("发放配置", "Grant options"), |gun| if english { gun.en } else { gun.zh })
        } else if vehicle {
            menu.tr("生成载具", "Spawn vehicle")
        } else if kind == Kind::Weapons {
            menu.tr("武器目录", "Weapon catalog")
        } else {
            menu.tr("武器与物品", "Weapons & items")
        }
        .into(),
        balance: if kind == Kind::Weapons && !browsing_model {
            format!("{gun_count}/{} {} · {ready_count} {}", CATALOG.guns.len(), menu.tr("型号", "models"), menu.tr("可发放", "available"))
        } else {
            format!("{len}/{total} {}", menu.tr("项", "entries"))
        },
        rows: row_items
            .clone()
            .map(|record| Row {
                name: record.title(english),
                value: if menu.f4.enabled && kind==Kind::Weapons && !browsing_model && record.model.is_some() {
                    if record.counts==(0,0){menu.tr("单件发放","Single")}else{menu.tr("发放与配置","Options")}.to_owned()
                }else{record.value(menu)},
                enabled: record.available(),
                on: false,
            })
            .collect(),
        first,
        picked,
        detail: selected.map_or_else(String::new, |record| {
            record.model.filter(|_| record.grant_target().is_some()).map_or_else(|| record.title(english), |gun| (if english { gun.en } else { gun.zh }).to_owned())
        }),
        note,
        shortcut: selected.and_then(|record| shortcut(state, record, picked)),
        row_keys: row_items
            .clone()
            .enumerate()
            .map(|(i, record)| shortcut(state, record, first + i).and_then(|(_, key)| key))
            .collect(),
        editor: menu.binding.map(|edit| render_editor(state, edit)),
        picker,
        catalog: Some(CatalogFrame {
            grid,
            query: menu.gallery.browse.query.clone(),
            searching: menu.gallery.browse.editing.is_some(),
            group: group_labels.and_then(|labels| labels.get(menu.gallery.browse.group).cloned()),
            kind: (!vehicle && !browsing_model).then_some(kind == Kind::Weapons),
            back: browsing_model,
            grant_prompt: pending.map(|(_, prompt)| prompt),
            photo: selected.and_then(|record| photo(folder.as_deref(), record)),
            photos: if grid {
                row_items
                    .map(|record| photo(folder.as_deref(), record))
                    .collect()
            } else {
                Vec::new()
            },
            facts,
            origin: details.origin,
            confirm: (if kind == Kind::Weapons {
                match selected {
                    Some(Record { direct: true, .. }) => menu.tr("单件发放", "Grant single model"),
                    Some(Record { grant: Some((grant, _)), .. }) if grant.set() => menu.tr("申请整套发放", "Grant loadout"),
                    Some(Record { grant: Some(_), .. }) => menu.tr("发放所选配置", "Grant selection"),
                    Some(Record { model: Some(_), choice: Some(_), .. }) => menu.tr("发放原有配置", "Grant existing option"),
                    Some(Record { model: Some(_), .. }) => menu.tr("发放与配置", "Grant options"),
                    _ => menu.tr("发放武器", "Give weapon"),
                }
            } else if vehicle {
                menu.tr("生成载具", "Spawn vehicle")
            } else {
                menu.tr("发放物品", "Give item")
            })
            .into(),
        }),
        ..Frame::default()
    }
}

pub(super) fn edit_consumes(menu: &mut Menu, hit: Option<Target>) -> bool {
    if menu.gallery.browse.group_focus.is_some() {
        return true;
    }
    if menu.gallery.browse.editing.is_some() && hit.is_some_and(|t| t != Target::CatalogQuery) {
        // 点击其它控件同时提交搜索输入，继续分派同一次点击。
        menu.gallery.browse.editing = None;
        return false;
    }
    menu.gallery.browse.editing.is_some()
}

fn search_start(menu: &mut Menu) {
    menu.gallery.browse.editing = Some(menu.gallery.browse.query.clone());
    menu.keys.stop_repeat();
    menu.revise();
}

pub(super) fn model_tools(state: &mut State, chord: Option<Chord>) -> bool {
    let menu = &state.v3;
    let Some(kind) = kind(menu) else { return false };
    if !menu.f4.enabled ||
        menu.gallery.browse.editing.is_some() || menu.gallery.browse.group_focus.is_some() {
        return false;
    }
    let Some(c) = chord.filter(|v| v.plain() && matches!(v.key,b'H'|b'P')) else {return false;};
    let rows = records(state,kind,true);
    let current=cursor(menu).min(rows.len().saturating_sub(1));
    let len=capacity(menu,kind,crate::overlay::height(),menu.prefs.catalog_grid);
    let start=top(menu,rows.len(),current,len);
    let Some(row)=rows.get(current) else{return true;};
    if !(start..start+len).contains(&current) || c.key==b'H' && (kind != Kind::Weapons || menu.gallery.browse.model.is_some() || row.model.is_none()){return true;}
    let id=f4_record_id(state,row);
    f4::catalog_save(state,&id,c.key==b'P');
    true
}

pub(super) fn f4_step_group(state: &mut State, forward: bool) -> bool {
    let menu = &state.v3;
    let Some(kind) = kind(menu) else { return false };
    if !menu.f4.enabled || menu.gallery.browse.model.is_some() {
        return false;
    }
    let count = groups(state, kind).len();
    let menu = &mut state.v3;
    menu.gallery.browse.group = move_selection(menu.gallery.browse.group, forward, count);
    reset_rows(menu);
    true
}

pub(super) fn search_shortcut(menu: &mut Menu, pressed: Option<Chord>) -> bool {
    if kind(menu).is_some() && pressed.is_some_and(|c| c.ctrl_only() && c.key == b'F') {
        search_start(menu);
        true
    } else {
        false
    }
}

fn append_query(query: &mut String, value: &str) {
    let remaining = MAX_QUERY.saturating_sub(query.chars().count());
    query.extend(value.chars().filter(|c| !c.is_control()).take(remaining));
}

pub(super) fn clipboard_query() -> String {
    use windows_sys::Win32::System::DataExchange::{
        CloseClipboard, GetClipboardData, OpenClipboard,
    };
    use windows_sys::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};

    const CF_UNICODETEXT: u32 = 13;
    // SAFETY: 在用户按下 Ctrl+V 时打开剪贴板。按全局内存长度限界，立即复制并解锁。
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return String::new();
        }
        let handle = GetClipboardData(CF_UNICODETEXT);
        let mut text = String::new();
        if !handle.is_null() {
            let len = (GlobalSize(handle) / size_of::<u16>()).min(MAX_QUERY * 2);
            if len > 0 {
                let ptr = GlobalLock(handle).cast::<u16>();
                if !ptr.is_null() {
                    let data = std::slice::from_raw_parts(ptr, len);
                    let end = data.iter().position(|&unit| unit == 0).unwrap_or(len);
                    text = String::from_utf16_lossy(&data[..end]);
                    GlobalUnlock(handle);
                }
            }
        }
        CloseClipboard();
        text
    }
}

pub(super) fn modal_input(
    menu: &mut Menu,
    mut pressed: impl Iterator<Item = Chord>,
    cmd: Option<Command>,
    hit: Option<Target>,
) {
    use Command::*;
    if let Some(focus) = menu.gallery.browse.group_focus {
        let len = if kind(menu) == Some(Kind::Weapons) { firearms::GROUPS.len() } else { menu.vehicle_groups.len() + 1 };
        let columns = len.div_ceil(10).clamp(1, 3);
        if matches!(hit, Some(Target::Back)) || matches!(cmd, Some(Back | Tab | Toggle)) {
            menu.gallery.browse.group_focus = None;
            menu.revise();
        } else if let Some(target) = match (cmd, hit) {
            (_, Some(Target::Option(i))) if i < len => Some(i),
            (Some(Confirm), None) => Some(focus),
            _ => None,
        } {
            menu.gallery.browse.group = target;
            menu.gallery.browse.group_focus = None;
            reset_rows(menu);
        } else if let Some(next) = match cmd {
            Some(Left) => Some(focus.saturating_sub(1)),
            Some(Right) => Some((focus + 1).min(len - 1)),
            Some(Up) => Some(focus.saturating_sub(columns)),
            Some(Down) => Some((focus + columns).min(len - 1)),
            _ => None,
        } && next != focus
        {
            menu.gallery.browse.group_focus = Some(next);
            menu.revise();
        }
        return;
    }
    if cmd == Some(Back) {
        if let Some(original) = menu.gallery.browse.editing.take() {
            if menu.gallery.browse.query == original {
                menu.revise();
            } else {
                menu.gallery.browse.query = original;
                reset_rows(menu);
            }
        }
    } else if matches!(cmd, Some(Confirm | Tab)) {
        menu.gallery.browse.editing = None;
        menu.revise();
    } else if let Some(chord) = pressed.next() {
        let query = &mut menu.gallery.browse.query;
        let before = query.clone();
        if chord.ctrl_only() {
            match chord.key {
                b'V' => append_query(query, &clipboard_query()),
                b'A' => query.clear(),
                _ => {}
            }
        } else if chord.plain() {
            match chord.key {
                8 => {
                    query.pop();
                }
                b'A'..=b'Z' | b'0'..=b'9' | b' ' => {
                    let c = char::from(chord.key).to_ascii_lowercase();
                    if query.chars().count() < MAX_QUERY {
                        query.push(c);
                    }
                }
                0xbd if query.chars().count() < MAX_QUERY => query.push('-'),
                _ => {}
            }
        }
        if *query != before {
            reset_rows(menu);
        }
    }
}

pub(super) fn dispatch(
    state: &mut State,
    kind: Kind,
    base: usize,
    cmd: Option<Command>,
    pointer: Option<Pointer>,
    visible_revision: impl Fn(usize) -> Option<u64>,
) -> Option<Choice> {
    use Command::*;
    let hit = pointer
        .filter(|p| p.click && p.revision == state.v3.revision)
        .map(|p| p.target);
    if let Some((target, focus)) = state.v3.gallery.browse.pending_grant {
        if matches!(hit, Some(Target::Back)) || matches!(cmd, Some(Back | Toggle)) {
            state.v3.gallery.browse.pending_grant = None;
        } else if matches!(cmd, Some(Up | Down | Left | Right | Tab)) {
            state.v3.gallery.browse.pending_grant = Some((target, 1 - focus));
        } else if let Some(value) = match (cmd, hit) {
            (_, Some(Target::Option(value))) if value < 2 => Some(value),
            (Some(Confirm), None) => Some(focus),
            _ => None,
        } {
            let ready = state.v3.focused && visible_revision(cursor(&state.v3)) == Some(state.v3.revision);
            let record = records(state, kind, true).get(cursor(&state.v3))
                .filter(|record| record.grant_target() == Some(target)).copied();
            let request = record.map(|record| (record.choice, record.model.map(|model| {
                (model.kind, state.v3.tr(model.zh, model.en).to_owned())
            })));
            state.v3.gallery.browse.pending_grant = None;
            state.v3.keys.stop_repeat();
            state.v3.revise();
            if ready && value == 1 && let Some((choice, model)) = request {
                if let Some(choice) = choice {
                    return activate(state, base, Entry::Existing(choice));
                }
                if let Some((kind, label)) = model {
                    trainer::give_weapon(&mut state.v3, kind, label);
                }
            }
            return None;
        } else {
            return None;
        }
        state.v3.keys.stop_repeat();
        state.v3.revise();
        return None;
    }
    match hit {
        Some(Target::Group(i)) if state.v3.gallery.browse.model.is_none() && i < groups(state, kind).len() => {
            state.v3.gallery.browse.group=i;
            reset_rows(&mut state.v3);
            return None;
        }
        Some(Target::CatalogBack) => {
            back_model(&mut state.v3);
            return None;
        }
        Some(Target::CatalogQuery) => {
            search_start(&mut state.v3);
            return None;
        }
        Some(Target::CatalogGroup) if kind == Kind::Vehicles || kind == Kind::Weapons && state.v3.gallery.browse.model.is_none() => {
            state.v3.gallery.browse.group_focus = Some(state.v3.gallery.browse.group);
            state.v3.keys.stop_repeat();
            state.v3.revise();
            return None;
        }
        Some(Target::CatalogKind(weapons))
            if kind != Kind::Vehicles && weapons != (kind == Kind::Weapons) =>
        {
            state.v3.gallery.browse = Browse { other_items: !weapons, ..Default::default() };
            reset_rows(&mut state.v3);
            return None;
        }
        Some(Target::CatalogMode(grid)) if grid != state.v3.prefs.catalog_grid => {
            state.v3.prefs.catalog_grid = grid;
            state.v3.free = false;
            state.v3.save();
            state.v3.revise();
            return None;
        }
        _ => {}
    }
    let menu = &state.v3;
    let grid = menu.prefs.catalog_grid;
    if (kind == Kind::Weapons || menu.f4.enabled) && menu.gallery.browse.model.is_none() && !grid
        && matches!(cmd, Some(Left | Right))
    {
        let count = groups(state, kind).len();
        let menu = &mut state.v3;
        menu.gallery.browse.group = move_selection(
            menu.gallery.browse.group,
            cmd == Some(Right),
            count,
        );
        reset_rows(menu);
        return None;
    }
    let items = records(state, kind, true);
    let len = items.len();
    let last = len.checked_sub(1)?;
    let current = cursor(menu).min(last);
    let limit = capacity(menu,kind,crate::overlay::height(),grid);
    if menu.f4.enabled
        && let Some(Target::Pin(i) | Target::Hide(i))=hit
        && let Some(record)=items.get(i) {
        if matches!(hit, Some(Target::Hide(_))) && (kind != Kind::Weapons || menu.gallery.browse.model.is_some() || record.model.is_none()) {
            return None;
        }
        let id=f4_record_id(state,record);
        f4::catalog_save(state,&id,matches!(hit,Some(Target::Pin(_))));
        return None;
    }
    let first = top(menu, len, current, limit);
    let stride = if grid { COLUMNS } else { 1 };
    if let Some(Target::Scroll(down)) = hit {
        let step = COLUMNS;
        let end = len.div_ceil(stride).saturating_sub(limit / stride) * stride;
        let next = if down {
            (first + step).min(end)
        } else {
            first.saturating_sub(step)
        };
        if first != next {
            state.v3.top = next;
            state.v3.free = true;
            state.v3.revise();
        }
        return None;
    }
    let hovered_bind = (cmd == Some(Bind))
        .then(|| match crate::overlay::hovered_target() {
            Some(Target::Row(i) | Target::Key(i) | Target::Configure(i)) if i < len => Some(i),
            _ => None,
        })
        .flatten()
        .filter(|&i| items[i].shortcut_id(state).is_some());
    if matches!(cmd, Some(Confirm | Bind)) && hovered_bind.is_none() && !(first..first + limit).contains(&current) {
        state.v3.free = false;
        state.v3.revise();
        return None;
    }
    let chosen = match (cmd, hit) {
        (Some(Up), _) => current.saturating_sub(stride),
        (Some(Down), _) => (current + stride).min(last),
        (Some(Left), _) => current.saturating_sub(1),
        (Some(Right), _) => (current + 1).min(last),
        (Some(First), _) => 0,
        (Some(Last), _) => last,
        (Some(Bind), _) => hovered_bind.unwrap_or(current),
        (Some(Confirm), _) | (_, Some(Target::CatalogApply)) => current,
        (_, Some(Target::Row(i) | Target::Key(i) | Target::Configure(i))) if i < len => i,
        _ => return None,
    };
    let record = items[chosen];
    let choice = record.choice;
    let model = record.model;
    let target = record.grant_target();
    let bind_id = record.shortcut_id(state);
    let menu = &mut state.v3;
    set_cursor(menu, chosen);
    menu.top = first;
    menu.free = false;
    if chosen != current {
        menu.notice = None;
        state.note.clear();
        menu.revise();
    }
    if cmd == Some(Bind) || matches!(hit, Some(Target::Key(_) | Target::Configure(_))) {
        if let Some(id) = bind_id {
            let index = state.v3.bindings.register(&id);
            edit_binding(&mut state.v3, index);
        }
    } else if (cmd == Some(Confirm) || hit == Some(Target::CatalogApply))
        && menu.focused
        && visible_revision(chosen) == Some(menu.revision)
    {
        if let Some(gun) = model {
            if let Some(target) = target {
                menu.gallery.browse.pending_grant = Some((target, 0));
                menu.keys.stop_repeat();
                menu.revise();
            } else {
                open_model(menu, gun.kind, chosen, first);
            }
            return None;
        }
        return activate(state, base, Entry::Existing(choice?));
    }
    None
}

pub(super) fn confirming_grant(menu: &Menu) -> bool {
    menu.gallery.browse.pending_grant.is_some() && kind(menu) == Some(Kind::Weapons)
}

pub(super) fn selected(state: &State) -> Option<Choice> {
    let items = records(state, kind(&state.v3)?, true);
    items
        .get(cursor(&state.v3).min(items.len().saturating_sub(1)))
        .and_then(|record| record.choice)
}

pub(super) fn restore_selection(state: &mut State, choice: Option<Choice>) {
    let Some(kind) = kind(&state.v3) else {
        return;
    };
    let items = records(state, kind, true);
    let next = choice.and_then(|choice| items.iter().position(|row| row.choice == Some(choice)))
        .unwrap_or_else(|| cursor(&state.v3).min(items.len().saturating_sub(1)));
    set_cursor(&mut state.v3, next);
    state.v3.free = false;
}

pub(super) fn tick(state: &mut State, base: usize, focused: bool) {
    let now = Instant::now();
    if let Some((model, seats)) = catalog::take_seats(base) {
        state
            .v3
            .gallery
            .seats
            .insert(model, (seats, now + Duration::from_secs(8)));
    }
    if base == 0
        || !focused
        || !state.open
        || kind(&state.v3) != Some(Kind::Vehicles)
        || !SCRIPT.hooked.load(Ordering::Relaxed)
    {
        catalog::cancel_seats();
        return;
    }
    if state
        .v3
        .gallery
        .next_seat_probe
        .is_some_and(|when| now < when)
    {
        return;
    }
    let Some(Choice::Spawn(i)) = selected(state) else {
        return;
    };
    let model = model_hash(&state.models[i].to_ascii_lowercase());
    state.v3.gallery.next_seat_probe = Some(now + Duration::from_millis(280));
    if state
        .v3
        .gallery
        .seats
        .get(&model)
        .is_none_or(|(seats, retry)| seats.is_none() && now >= *retry)
    {
        catalog::request_seats(base, model);
    }
}

#[cfg(test)]
mod tests {
    use super::super::v34_layout_tests::test_state;
    use super::*;

    #[test]
    fn f4_catalog_uses_a_common_frame_for_list_and_grid() {
        let mut state = test_state(
            Screen::Vehicles,
            ["EMERUS", "ADDER", "ZENTORNO", "T20", "OSIRIS", "NERO", "VAGNER", "KRIEGER"]
                .map(str::to_owned).into(),
        );
        state.v3.f4.enabled = true;
        for (kind, fields) in [(Kind::Vehicles, 12), (Kind::Weapons, 9), (Kind::OtherItems, 4)] {
            for grid in [false, true] {
                state.v3.prefs.catalog_grid = grid;
                let frame = frame(&state, kind, 700, String::new());
                let meta = frame.f4.expect("每一种目录都应进入现有 F4 工作区");
                let catalog = frame.catalog.unwrap();
                assert_eq!(catalog.facts.len(), fields);
                assert_eq!(frame.rows.len(), frame.total.min(6));
                assert_eq!(meta.ids.len(), frame.rows.len());
                assert_eq!(meta.tags.len(), frame.rows.len());
                assert_eq!(meta.pinned.len(), frame.rows.len());
                assert!(!meta.groups.is_empty());
                assert_eq!(catalog.photos.len(), if grid { frame.rows.len() } else { 0 });
            }
        }
    }

    #[test]
    fn f4_search_accepts_vehicle_names_codes_and_classes_in_both_languages() {
        let mut state = test_state(
            Screen::Vehicles,
            vec!["EMERUS".into(), "emerus".into(), "custom1".into()],
        );
        let entry = Entry::Existing(Choice::Spawn(0));
        let zh = ("vehicle.EMERUS".to_owned(), "培罗艾梅鲁斯".to_owned(), entry);
        let en = ("vehicle.EMERUS".to_owned(), "EMERUS".to_owned(), entry);

        state.v3.prefs.english = false;
        assert_eq!(f4_search(&state, "  eMeRuS  "), vec![zh.clone()]);
        assert!(f4_search(&state, "super").contains(&zh));

        state.v3.prefs.english = true;
        assert_eq!(f4_search(&state, "艾梅鲁斯"), vec![en]);
        assert_eq!(
            f4_search(&state, "custom1"),
            vec![(
                "vehicle.CUSTOM1".to_owned(),
                "CUSTOM1".to_owned(),
                Entry::Existing(Choice::Spawn(2)),
            )],
        );
        assert!(f4_search(&state, "   ").is_empty());
    }

    #[test]
    fn f4_gun_results_have_stable_preview_ids_in_either_language() {
        let mut state = test_state(Screen::Items, Vec::new());
        let id = "gun.58A6DAA2";
        state.v3.prefs.english = false;
        let results = f4_search(&state, "klose k17 mcd");
        assert_eq!(
            results,
            vec![(id.to_owned(), "克洛泽K17 MCD".to_owned(), Entry::Open(ExtraPage::NamedWeapons))],
        );
        assert_eq!(f4_gun(&state, id).as_deref(), Some("克洛泽K17 MCD"));

        state.v3.prefs.english = true;
        assert_eq!(f4_gun(&state, id).as_deref(), Some("Klose K17 MCD"));
        assert_eq!(f4_search(&state, "克洛泽K17 mcd")[0].0, id);
        assert_eq!(f4_search(&state, "58a6daa2")[0].0, id);
        assert!(f4_gun(&state, "gun.00000000").is_none());
    }

    #[test]
    fn f4_preview_preserves_the_exact_model_after_runtime_catalog_refresh() {
        let mut state = test_state(Screen::Items, Vec::new());
        state.v3.prefs.english = true;
        state.items = vec![
            (0x4741_6972, String::new()),
            (0x1234_5678, "Runtime weapon".into()),
        ];

        assert!(activate(&mut state, 0, Entry::Open(ExtraPage::NamedWeapons)).is_none());
        f4_preview(&mut state, "gun.58A6DAA2");
        let before = frame(&state, Kind::Weapons, 720, String::new());
        assert_eq!(before.detail, "Klose K17 MCD");
        assert!(before.rows[before.picked - before.first].enabled);
        let choice = selected(&state);
        assert!(choice.is_none());

        state.v3.weapons = catalog_weapons(
            &state.items,
            vec![(0x1234_5678, 0x1111_1111, "Runtime weapon".into())],
        );
        restore_selection(&mut state, choice);

        let after = frame(&state, Kind::Weapons, 720, String::new());
        assert_eq!(after.total, before.total + 1);
        assert_eq!(after.detail, before.detail);
        assert!(selected(&state).is_none());
        assert!(!confirming_grant(&state.v3));
    }

    #[test]
    fn supplemental_filter_has_thirteen_available_models_and_stable_ids() {
        let mut state = test_state(Screen::Items, Vec::new());
        state.items.clear();
        activate(&mut state, 0, Entry::Open(ExtraPage::NamedWeapons));
        assert_eq!(records(&state, Kind::Weapons, true).len(), 101);
        state.v3.gallery.browse.group = firearms::SUPPLEMENTAL;
        let rows = records(&state, Kind::Weapons, true);
        assert_eq!(rows.len(), 13);
        assert!(rows.iter().all(Record::available));
        assert!(rows[..11].iter().all(|row| row.model.unwrap().mode == Mode::Completed));
        assert!(rows[11..].iter().all(|row| row.model.unwrap().mode == Mode::New));
        assert!(f4_gun_valid("gun.B46F4EFE"));
        assert!(!f4_gun_valid("gun.08171D92"));
        assert!(f4_open_model(&mut state, "gun.B46F4EFE"));
        let rows = records(&state, Kind::Weapons, true);
        assert_eq!(rows.len(), 1);
        assert!(rows[0].direct);
        assert_eq!(rows[0].grant_target(), Some(GrantTarget::Direct(0xB46F4EFE)));
        assert_eq!(rows[0].shortcut_id(&state).as_deref(), Some("gun.B46F4EFE"));
        assert!(selected(&state).is_none());
    }

    #[test]
    fn default_and_legacy_choices_keep_separate_ids_and_confirmation() {
        let mut state = test_state(Screen::Items, Vec::new());
        state.items = vec![(0x08171D92, "K17".into()), (0x157713C5, "K17".into())];
        activate(&mut state, 0, Entry::Open(ExtraPage::NamedWeapons));
        assert!(f4_open_model(&mut state, "gun.5875B5DC"));
        let rows = records(&state, Kind::Weapons, true);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].grant_target(), Some(GrantTarget::Direct(0x5875B5DC)));
        assert!(rows[0].choice.is_none());
        assert_eq!(rows[1].grant_target(), Some(GrantTarget::Existing(0x08171D92)));
        assert_eq!(rows[1].choice, Some(Choice::Give(0)));
        assert_eq!(rows[1].shortcut_id(&state).as_deref(), Some("item.08171D92"));
        state.v3.focused = true;
        let revision = state.v3.revision;
        assert_eq!(dispatch(&mut state, Kind::Weapons, 0, Some(Command::Confirm), None, |_| Some(revision)), None);
        let rendered = frame(&state, Kind::Weapons, 720, String::new());
        assert_eq!(rendered.picker.unwrap().0, 0);
        let (_, body) = rendered.catalog.unwrap().grant_prompt.unwrap();
        assert!(body.contains("5875B5DC"));
        assert!(!body.contains("08171D92"));
        assert_eq!(dispatch(&mut state, Kind::Weapons, 0, Some(Command::Back), None, |_| None), None);
        assert!(!confirming_grant(&state.v3));
        assert!(selected(&state).is_none());
    }

    #[test]
    fn original_item_type_is_grouped_without_losing_its_grant_id() {
        let mut state = test_state(Screen::Items, Vec::new());
        state.items = vec![(0x72ADED29, "羊角锤 72ADED29".into())];
        activate(&mut state, 0, Entry::Open(ExtraPage::NamedWeapons));
        assert_eq!(records(&state, Kind::Weapons, true).len(), 101);
        assert!(f4_open_model(&mut state, "gun.3BB4EDF6"));
        let rows = records(&state, Kind::Weapons, true);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1].grant_target(), Some(GrantTarget::Existing(0x72ADED29)));
        assert_eq!(rows[1].choice, Some(Choice::Give(0)));
        assert!(back_model(&mut state.v3));
        assert!(records(&state, Kind::OtherItems, true).is_empty());
    }
}
