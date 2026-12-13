//! 目录浏览只改变预览。确认后交回已有的生成和发放入口。
use super::*;
use crate::overlay::{CatalogFrame, Pointer, catalog_capacity};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::LazyLock;
use std::time::Duration;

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
    choice: Choice,
    name: &'a str,
    hash: u32,
    item_type: u32,
    group: &'a str,
}

impl Record<'_> {
    fn code(&self) -> String {
        match self.choice {
            Choice::Spawn(_) => self.name.to_ascii_uppercase(),
            _ => format!("{:08X}", self.hash),
        }
    }

    fn title(&self, english: bool) -> String {
        if !matches!(self.choice, Choice::Spawn(_)) {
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
            || matches!(self.choice, Choice::Spawn(_))
                && VEHICLE_NAMES
                    .get(self.code().as_str())
                    .is_some_and(|name| name.to_ascii_lowercase().contains(query))
    }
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
                    choice: Choice::Spawn(i),
                    name: &state.models[i],
                    hash: 0,
                    item_type: 0,
                    group: menu.tr(zh, en),
                })
            })
            .filter(|record| record.matches(&query))
            .collect();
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
    state
        .items
        .iter()
        .enumerate()
        .filter_map(|(i, (hash, label))| {
            let category = categories.get(hash);
            if LOADOUTS.iter().any(|(id, _)| id == hash) {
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
                choice: Choice::Give(i),
                name,
                hash: *hash,
                item_type,
                group,
            })
        })
        .filter(|record| record.matches(&query))
        .collect()
}

fn desc(menu: &Menu, record: &Record<'_>) -> super::catalog_metadata::Details {
    let en = menu.prefs.english;
    match record.choice {
        Choice::Spawn(_) => {
            let model = model_hash(&record.name.to_ascii_lowercase());
            let seats = menu.gallery.seats.get(&model).and_then(|entry| entry.0);
            super::catalog_metadata::vehicle(record.name, seats, en)
        }
        Choice::Give(_) if kind(menu) == Some(Kind::Weapons) => {
            super::catalog_metadata::weapon(record.item_type, &record.title(false), en)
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
    let key = match record.choice {
        Choice::Spawn(_) => {
            let code = record.code();
            if !code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                return None;
            }
            code
        }
        Choice::Give(_) => {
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

fn groups(menu: &Menu) -> Vec<String> {
    std::iter::once(menu.tr("全部", "All classes").into())
        .chain(menu.vehicle_groups.iter().map(|group| {
            let (zh, en) = VEHICLE_GROUP_NAMES[group.category];
            menu.tr(zh, en).to_owned()
        }))
        .collect()
}

fn shortcut(state: &State, record: &Record<'_>, index: usize) -> Option<(usize, Option<String>)> {
    let id = shortcuts::id(state, Entry::Existing(record.choice))?;
    let binding = state
        .v3
        .bindings
        .index(&id)
        .and_then(|i| state.v3.bindings.get(i));
    Some((index, binding.map(|chord| chord.to_string())))
}

pub(super) fn frame(state: &State, kind: Kind, height: i32, mut note: String) -> Frame {
    let menu = &state.v3;
    let items = records(state, kind, true);
    let len = items.len();
    let picked = cursor(menu).min(len.saturating_sub(1));
    let grid = menu.prefs.catalog_grid;
    let limit = catalog_capacity(height, grid);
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
    let group_labels = vehicle.then(|| groups(menu));
    let total = if menu.gallery.browse.query.trim().is_empty() && menu.gallery.browse.group == 0 {
        len
    } else {
        records(state, kind, false).len()
    };
    let (zh, en) = tabs(menu.nav.category.unwrap_or(if vehicle { 2 } else { 3 }));
    Frame {
        height,
        total: len,
        revision: menu.revision,
        english,
        tab: menu.nav.category,
        tabs: (0..MAIN.len())
            .map(|i| {
                let (zh, en) = tabs(i);
                menu.tr(zh, en).to_owned()
            })
            .collect(),
        breadcrumb: menu.tr(zh, en).to_owned(),
        title: if vehicle {
            menu.tr("生成载具", "Spawn vehicle")
        } else {
            menu.tr("武器与物品", "Weapons & items")
        }
        .into(),
        balance: format!("{len} / {total} {}", menu.tr("项", "entries")),
        rows: row_items
            .clone()
            .map(|record| Row {
                name: record.title(english),
                value: record.code(),
                enabled: true,
                on: false,
            })
            .collect(),
        first,
        picked,
        detail: selected.map_or_else(String::new, |record| record.title(english)),
        note,
        shortcut: selected.and_then(|record| shortcut(state, record, picked)),
        row_keys: row_items
            .clone()
            .enumerate()
            .map(|(i, record)| shortcut(state, record, first + i).and_then(|(_, key)| key))
            .collect(),
        editor: menu.binding.map(|edit| render_editor(state, edit)),
        picker: menu.gallery.browse.group_focus.zip(group_labels.clone()),
        catalog: Some(CatalogFrame {
            grid,
            query: menu.gallery.browse.query.clone(),
            searching: menu.gallery.browse.editing.is_some(),
            group: group_labels.and_then(|labels| labels.get(menu.gallery.browse.group).cloned()),
            kind: (!vehicle).then_some(kind == Kind::Weapons),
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
            confirm: (if vehicle {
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

fn clipboard_query() -> String {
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
        let len = menu.vehicle_groups.len() + 1;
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
    match hit {
        Some(Target::CatalogQuery) => {
            search_start(&mut state.v3);
            return None;
        }
        Some(Target::CatalogGroup) if kind == Kind::Vehicles => {
            state.v3.gallery.browse.group_focus = Some(state.v3.gallery.browse.group);
            state.v3.keys.stop_repeat();
            state.v3.revise();
            return None;
        }
        Some(Target::CatalogKind(weapons))
            if kind != Kind::Vehicles && weapons != (kind == Kind::Weapons) =>
        {
            state.v3.gallery.browse.other_items = !weapons;
            state.v3.gallery.browse.query.clear();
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
    let items = records(state, kind, true);
    let len = items.len();
    let last = len.checked_sub(1)?;
    let menu = &state.v3;
    let current = cursor(menu).min(last);
    let grid = menu.prefs.catalog_grid;
    let limit = catalog_capacity(crate::overlay::height(), grid);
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
    if matches!(cmd, Some(Confirm | Bind)) && !(first..first + limit).contains(&current) {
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
        (Some(Confirm | Bind), _) | (_, Some(Target::CatalogApply)) => current,
        (_, Some(Target::Row(i) | Target::Key(i) | Target::Configure(i))) if i < len => i,
        _ => return None,
    };
    let choice = items[chosen].choice;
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
        if let Some(id) = shortcuts::id(state, Entry::Existing(choice)) {
            let index = state.v3.bindings.register(&id);
            edit_binding(&mut state.v3, index);
        }
    } else if (cmd == Some(Confirm) || hit == Some(Target::CatalogApply))
        && menu.focused
        && visible_revision(chosen) == Some(menu.revision)
    {
        return activate(state, base, Entry::Existing(choice));
    }
    None
}

pub(super) fn selected(state: &State) -> Option<Choice> {
    let items = records(state, kind(&state.v3)?, true);
    items
        .get(cursor(&state.v3).min(items.len().saturating_sub(1)))
        .map(|record| record.choice)
}

pub(super) fn restore_selection(state: &mut State, choice: Option<Choice>) {
    let Some(kind) = kind(&state.v3) else {
        return;
    };
    let items = records(state, kind, true);
    let next = choice
        .and_then(|choice| items.iter().position(|row| row.choice == choice))
        .unwrap_or(0);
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
