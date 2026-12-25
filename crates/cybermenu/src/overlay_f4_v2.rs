//! F4 v2 面板以 1180 × 700 逻辑坐标绘制，绘制和鼠标命中共用控件边界。
use super::*;

#[path = "overlay_f4_v2_d2d.rs"]
mod d2d;

pub(super) const ICONS_A8: &[u8] = ICONS;
const ACTIVE_PILL: RECT = rect(676, 19, 836, 51);

pub(super) fn draw_d2d(
    dl: &mut crate::menu_d2d::DrawList,
    pal: &crate::menu_d2d::ThemePalette,
    frame: &Frame,
    state: &F4Frame,
    switches: &[(String, u8)],
    level: u8,
    focus_top: Option<i32>,
    hover: Option<Target>,
) {
    d2d::draw_d2d(dl, pal, frame, state, switches, level, focus_top, hover);
}

pub(super) fn draw_dial_d2d(
    dl: &mut crate::menu_d2d::DrawList,
    pal: &crate::menu_d2d::ThemePalette,
    frame: &Frame,
    index: usize,
    values: &[String],
    hover: Option<Target>,
) {
    d2d::draw_dial_d2d(dl, pal, frame, index, values, hover);
}

const NAV_EDGE: i32 = 198;
const LEFT: i32 = 222;
const RIGHT: i32 = 1157;
const ROW_RIGHT: i32 = 1138;
const ROW_START: i32 = 138;
const INFO_TOP: i32 = 576;
const FOOT_TOP: i32 = 656;
const ROW: i32 = 50;
const HEAD_H: i32 = 70;
const SEARCH: RECT = rect(850, 16, 1155, 54);
const CLOSE: RECT = rect(1047, 662, 1155, 694);
const PREVIEW_CLOSE: RECT = rect(528, 662, 626, 694);
const PREVIEW_SEARCH: RECT = rect(350, 16, 626, 54);
const PREVIEW_BACK: RECT = rect(16, 80, 95, 115);
const PREVIEW_EMPTY: RECT = rect(200, 389, 440, 421);
const WARDROBE_KEEP: RECT = rect(430, 733, 624, 775);
const WARDROBE_CANCEL: RECT = rect(224, 733, 418, 775);
const WARDROBE_SAVE: RECT = rect(16,733,212,775);
const WARDROBE_CLOSE: RECT = rect(528, 782, 624, 815);
const WARDROBE_BIND: RECT = rect(486, 613, 624, 651);
const WARDROBE_BACK: RECT = rect(16,75,95,104);
const WARDROBE_BODY: RECT = rect(394,377,786,407);
fn wardrobe_tab(i: usize) -> RECT { rect(16+i as i32*153, 108, 161+i as i32*153, 148) }
fn wardrobe_filter(i: usize) -> RECT { rect(316+i as i32*102, 161, 410+i as i32*102, 198) }
fn wardrobe_category(i: usize, count: usize) -> RECT {
    let count=count.max(1) as i32;
    let left=16+608*i as i32/count;
    let right=16+608*(i as i32+1)/count-4;
    rect(left,202,right,227)
}
const BACK: RECT = rect(LEFT, 81, LEFT + 84, 115);
const EMPTY: RECT = rect(571, 389, 796, 421);

const BODY: u32 = rgb(17, 25, 31);
const NAV: u32 = rgb(13, 20, 25);
const FOOT: u32 = rgb(10, 16, 21);
const EDGE: u32 = rgb(43, 56, 62);
const CONTROL_EDGE: u32 = rgb(63, 79, 86);
const BUTTON: u32 = rgb(30, 42, 48);
const INK: u32 = rgb(242, 245, 247);
const PALE: u32 = rgb(198, 207, 215);
const DIM: u32 = rgb(169, 183, 192);
const ICE: u32 = rgb(140, 231, 237);
const GOLD: u32 = rgb(248, 211, 148);
const DARK: u32 = rgb(12, 22, 26);
const ACTIVE: u32 = rgb(181, 231, 238);
const FOCUS_LEFT: u32 = rgb(43, 68, 73);
const FOCUS_RIGHT: u32 = rgb(23, 35, 41);
const FOCUS_EDGE: u32 = rgb(72, 113, 120);
const AREA_COUNT: usize = NAV_AREAS.len();
const ICON_ORDER: [usize; AREA_COUNT] = [0, 4, 1, 2, 3, 2, 5, 6, 10, 7, 8, 9];
const RETIRED_SQUAD_AREAS: [usize; 11] = [0, 1, 3, 4, 5, 7, 8, 12, 9, 10, 11];

fn sidebar_areas(frame: &Frame) -> &'static [usize] {
    if frame.tabs.len() == RETIRED_SQUAD_AREAS.len() {
        &RETIRED_SQUAD_AREAS
    } else {
        &NAV_AREAS
    }
}

fn sidebar_icon(area: usize) -> usize {
    NAV_AREAS.iter().position(|&id| id == area)
        .map_or(0, |index| ICON_ORDER[index])
}
const SETTINGS_AREA: usize = 11;
const SL: u32 = DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;
const HEADER_PIXELS: &[u8; (WIDTH * HEAD_H * 4) as usize] = include_bytes!("f4_header_v31.bgra");
// 原型导航图标的覆盖率，两倍栅格保留描边细节。颜色取自当前界面状态。
const ICON_SIZE: i32 = 48;
const ICON_PIXELS: usize = (ICON_SIZE * ICON_SIZE) as usize;
const ICONS: &[u8; ICON_PIXELS * 11] = include_bytes!("f4_icons.a8");

fn category(i: usize) -> RECT {
    let y = 82 + i as i32 * 46;
    rect(12, y, 187, y + 42)
}

fn category_area(_frame: &Frame, i: usize) -> RECT {
    category(i)
}

fn category_target(frame: &Frame, x: i32, y: i32) -> Option<Target> {
    sidebar_areas(frame).iter().take(frame.tabs.len()).enumerate()
        .find(|&(position, _)| inside_rect(category_area(frame, position), x, y))
        .map(|(_, &area)| Target::Tab(area))
}

const BODY_ROWS_TOP: i32 = 176;
const BODY_ROW_HEIGHT: i32 = 48;
const BODY_ROWS_BOTTOM: i32 = BODY_ROWS_TOP + BODY_SLIDER_CAPACITY as i32 * BODY_ROW_HEIGHT;
const BODY_SLIDER_LEFT: i32 = 238;
const BODY_SLIDER_RIGHT: i32 = 460;
const BODY_RESET_ALL: RECT = rect(16, 601, 174, 640);
const BODY_CANCEL: RECT = rect(366, 601, 480, 640);
const BODY_APPLY: RECT = rect(488, 601, 624, 640);

fn body_group_area(i: usize, count: usize) -> RECT {
    let count = count.max(1) as i32;
    let left = 16 + 614 * i as i32 / count;
    let right = 16 + 614 * (i as i32 + 1) / count - 6;
    rect(left, 130, right, 164)
}

fn body_row_area(i: usize) -> RECT {
    let y = BODY_ROWS_TOP + BODY_ROW_HEIGHT * i as i32;
    rect(16, y, 616, y + BODY_ROW_HEIGHT)
}

fn body_slider_area(row: RECT) -> RECT {
    rect(BODY_SLIDER_LEFT - 9, row.top + 7, BODY_SLIDER_RIGHT + 10, row.bottom - 7)
}

fn body_reset_area(row: RECT) -> RECT {
    rect(546, row.top + 9, 609, row.bottom - 9)
}

fn body_slider_value(row: &BodySliderRow, x: i32) -> i32 {
    let span = BODY_SLIDER_RIGHT - BODY_SLIDER_LEFT;
    let offset = x.clamp(BODY_SLIDER_LEFT, BODY_SLIDER_RIGHT) - BODY_SLIDER_LEFT;
    let steps = (row.max - row.min) / 5;
    row.min + (offset * steps + span / 2) / span * 5
}

fn body_slider_pixel(row: &BodySliderRow, value: i32) -> i32 {
    let range = (row.max - row.min).max(1);
    let offset = (value.clamp(row.min, row.max) - row.min) * (BODY_SLIDER_RIGHT - BODY_SLIDER_LEFT);
    BODY_SLIDER_LEFT + (offset + range / 2) / range
}

pub(super) fn body_drag_start(state: &F4Frame, x: i32, y: i32) -> Option<usize> {
    let body = state.body_slider.as_ref().filter(|body| body.ready)?;
    body.rows.iter().skip(body.first).take(BODY_SLIDER_CAPACITY).enumerate()
        .find(|&(i, row)| row.enabled && inside_rect(body_slider_area(body_row_area(i)), x, y))
        .map(|(_, row)| row.id)
}

pub(super) fn body_drag_target(state: &F4Frame, id: usize, x: i32) -> Option<Target> {
    let body = state.body_slider.as_ref().filter(|body| body.ready)?;
    let row = body.rows.iter().skip(body.first).take(BODY_SLIDER_CAPACITY)
        .find(|row| row.id == id && row.enabled)?;
    Some(Target::BodySliderValue(id, body_slider_value(row, x)))
}

fn body_target(body: &BodySliderFrame, x: i32, y: i32) -> Option<Target> {
    let hit = |area| inside_rect(area, x, y);
    if hit(PREVIEW_CLOSE) { return Some(Target::Close); }
    if hit(BODY_CANCEL) { return Some(Target::BodyCancel); }
    if let Some(i) = (0..body.groups.len()).find(|&i| hit(body_group_area(i, body.groups.len()))) {
        return Some(Target::BodyGroup(i));
    }
    if !body.ready { return None; }
    if hit(BODY_RESET_ALL) { return Some(Target::BodyResetAll); }
    if hit(BODY_APPLY) { return Some(Target::BodyApply); }
    for (i, row) in body.rows.iter().skip(body.first).take(BODY_SLIDER_CAPACITY).enumerate() {
        let area = body_row_area(i);
        if !row.enabled || !hit(area) { continue; }
        if hit(body_reset_area(area)) { return Some(Target::BodyReset(row.id)); }
        let value = if hit(body_slider_area(area)) { body_slider_value(row, x) } else { row.value };
        return Some(Target::BodySliderValue(row.id, value));
    }
    None
}

const NPC_BACK: RECT = rect(LEFT, 99, LEFT + 52, 122);
const NPC_BIND: RECT = rect(985, 108, RIGHT, 143);
const NPC_READINGS: RECT = rect(LEFT, 165, 343, 199);
const NPC_FAVORITES: RECT = rect(351, 165, 467, 199);
const NPC_ROWS_TOP: i32 = 241;
const NPC_ROW_HEIGHT: i32 = 49;
const NPC_ROWS: usize = 5;
const NPC_DETAIL_TOP: i32 = 490;
const NPC_SWITCH: RECT = rect(932, 510, RIGHT, 546);
const NPC_CLONE: RECT = rect(932, 553, 1041, 589);
const NPC_FAVORITE: RECT = rect(1048, 553, RIGHT, 589);
const NPC_RENAME: RECT = rect(932, 596, RIGHT, 632);
const NPC_RENAME_BOUNDS: RECT = rect(370, 213, 810, 487);
const NPC_RENAME_INPUT: RECT = rect(394, 331, 786, 373);
const SWAP_PICKER: RECT = rect(370, 106, 810, 599);
const SWAP_QUERY: RECT = rect(397, 200, 783, 238);
const SWAP_CLEAR: RECT = rect(745, 200, 783, 238);
const SWAP_CANCEL: RECT = rect(638, 535, 692, 573);
const SWAP_APPLY: RECT = rect(701, 535, 783, 573);
fn swap_picker_row(index: usize) -> RECT {
    let y = 278 + index as i32 * 29;
    rect(397, y, 783, y + 28)
}
const NPC_RENAME_CANCEL: RECT = rect(612, 424, 692, 460);
const NPC_RENAME_SAVE: RECT = rect(701, 424, 786, 460);

fn npc_row_area(i: usize) -> RECT {
    let y = NPC_ROWS_TOP + i as i32 * NPC_ROW_HEIGHT;
    rect(LEFT, y, 1152, y + NPC_ROW_HEIGHT)
}

fn npc_star_area(row: RECT) -> RECT {
    rect(row.right - 53, row.top + 9, row.right - 19, row.bottom - 9)
}

fn npc_history_target(frame: &Frame, npc: &NpcHistoryFrame, x: i32, y: i32) -> Option<Target> {
    let hit = |area| inside_rect(area, x, y);
    if npc.rename.is_some() {
        if hit(NPC_RENAME_CANCEL) { return Some(Target::NpcRenameCancel); }
        if hit(NPC_RENAME_SAVE) { return Some(Target::NpcRenameSave); }
        return None;
    }
    if hit(CLOSE) { return Some(Target::Close); }
    if hit(NPC_BACK) { return Some(Target::Back); }
    if hit(NPC_BIND) { return Some(Target::NpcBind); }
    if hit(NPC_READINGS) { return Some(Target::NpcTab(false)); }
    if hit(NPC_FAVORITES) { return Some(Target::NpcTab(true)); }
    if let Some(tab) = category_target(frame, x, y) { return Some(tab); }
    if let Some(row) = &npc.selected {
        let i = frame.picked;
        for (area, enabled, action) in [
            (NPC_SWITCH, row.can_switch, Target::NpcSwitch(i)),
            (NPC_CLONE, row.can_clone, Target::NpcClone(i)),
            (NPC_FAVORITE, row.can_favorite, Target::NpcFavorite(i)),
            (NPC_RENAME, row.can_rename, Target::NpcRename(i)),
        ] {
            if enabled && hit(area) { return Some(action); }
        }
    }
    for (i, row) in npc.rows.iter().take(NPC_ROWS).enumerate() {
        let area = npc_row_area(i);
        if hit(area) {
            let index = frame.first + i;
            return Some(if row.can_favorite && hit(npc_star_area(area)) { Target::NpcFavorite(index) } else { Target::Row(index) });
        }
    }
    None
}

fn groups(state: &F4Frame) -> impl Iterator<Item = (&str, RECT)> {
    let mut x = LEFT;
    state.groups.iter().map(move |label| {
        let padding = if label.ends_with(|c: char| c.is_ascii_digit()) {
            35
        } else {
            32
        };
        let area = rect(x, 79, x + label_width(label, 15) + padding, 120);
        x = area.right + 6;
        (label.as_str(), area)
    })
}

fn label_width(value: &str, em: i32) -> i32 {
    value
        .chars()
        .map(|c| match c {
            ' ' | 'i' | 'l' | 'I' | '.' | ':' | '/' => em * 3 / 10,
            'M' | 'W' | 'm' | 'w' => em * 4 / 5,
            c if c.is_ascii() => (em * 54 + 50) / 100,
            _ => em,
        })
        .sum()
}

const CAT_BACK: RECT = rect(LEFT, 105, 290, 136);
const CAT_KIND: RECT = rect(887, 104, 1016, 137);
const CAT_LIST: RECT = rect(1027, 102, 1092, 138);
const CAT_GRID: RECT = rect(1092, 102, RIGHT, 138);
const CAT_PREVIOUS: RECT = rect(LEFT, 157, 258, 188);
const CAT_NEXT: RECT = rect(1126, 157, RIGHT, 188);
const CAT_ROW_TOP: i32 = 200;
const CAT_ROW_RIGHT: i32 = 1150;
const CAT_PREVIEW: i32 = 525;
const CAT_CAPACITY: usize = 6;
const CAT_CARD_TOP: i32 = 202;
const CAT_CARD_WIDTH: i32 = 302;
const CAT_CARD_HEIGHT: i32 = 154;
const CAT_CARD_GAP: i32 = 8;
const CAT_APPLY: RECT = rect(1016, 537, RIGHT, 568);
const CAT_BIND: RECT = rect(1016, 573, RIGHT, 604);
const CAT_PIN: RECT = rect(1016, 609, RIGHT, 640);
const CAT_HIDE: RECT = rect(1088, 609, RIGHT, 640);
const CAT_PIN_WITH_HIDE: RECT = rect(1016, 609, 1083, 640);

fn catalog_groups(state: &F4Frame, cat: &CatalogFrame) -> Vec<(usize, RECT)> {
    let n = state.groups.len();
    if n == 0 || cat.back {
        return vec![];
    }
    // 武器保留补齐与新增在全部左侧的既有顺序，其他目录从全部开始。
    let order: Vec<_> = if cat.kind == Some(true) {
        std::iter::once(n - 1).chain(0..n - 1).collect()
    } else {
        (0..n).collect()
    };
    let active = order.iter().position(|&i| i == state.group).unwrap_or(0);
    let width_of = |i: usize| (label_width(&state.groups[i], 13) + 27).clamp(65, 848);
    let row = |first: usize| {
        let mut x = CAT_PREVIOUS.right + 8;
        let mut cells = Vec::new();
        for &i in order.iter().skip(first) {
            let width = width_of(i);
            let remaining = CAT_NEXT.left - 8 - x;
            if width > remaining {
                if remaining >= 36 {
                    cells.push((i, rect(x, 157, x + remaining, 188)));
                }
                break;
            }
            cells.push((i, rect(x, 157, x + width, 188)));
            x += width + 7;
        }
        cells
    };
    let mut first = 0;
    while first < active {
        let cells = row(first);
        if cells.iter().any(|(i, r)| *i == state.group && r.right - r.left == width_of(*i)) {
            return cells;
        }
        first += 1;
    }
    row(first)
}

fn catalog_area(grid: bool, i: usize) -> RECT {
    if grid {
        let x = LEFT + (i % 3) as i32 * (CAT_CARD_WIDTH + CAT_CARD_GAP);
        let y = CAT_CARD_TOP + (i / 3) as i32 * (CAT_CARD_HEIGHT + CAT_CARD_GAP);
        rect(x, y, x + CAT_CARD_WIDTH, y + CAT_CARD_HEIGHT)
    } else {
        let y = CAT_ROW_TOP + ROW * i as i32;
        rect(LEFT, y, CAT_ROW_RIGHT, y + ROW)
    }
}

fn catalog_action<'a>(frame: &Frame, cat: &CatalogFrame, row: &'a Row) -> &'a str {
    if !row.enabled {
        return if frame.english { "Unavailable" } else { "不可用" };
    }
    if cat.kind == Some(true) && !cat.back
        && matches!(row.value.as_str(), "单件发放" | "发放与配置" | "Single" | "Options")
    {
        return &row.value;
    }
    match (cat.kind, cat.back, frame.english) {
        (None, false, false) => "生成",
        (None, false, true) => "Spawn",
        (_, _, false) => "发放",
        (_, _, true) => "Give",
    }
}

struct CatalogTile {
    area: RECT,
    name: RECT,
    meta: RECT,
    star: RECT,
    key: Option<RECT>,
    action: Option<RECT>,
    photo: Option<RECT>,
}

impl CatalogTile {
    fn new(frame: &Frame, cat: &CatalogFrame, row: &Row, i: usize, key: Option<&str>) -> Self {
        let area = catalog_area(cat.grid, i);
        let key_width = key.map_or(0, |k| (label_width(k, 12) + 14).clamp(38, 132));
        if cat.grid {
            let star = rect(area.right - 41, area.top + 11, area.right - 11, area.top + 41);
            return Self {
                area,
                name: rect(area.left + 13, area.top + 108, area.right - 13, area.top + 130),
                meta: rect(area.left + 13, area.top + 130, area.right - 13, area.bottom - 4),
                star,
                key: key.map(|_| rect(area.left + 10, area.top + 11, area.left + 10 + key_width, area.top + 35)),
                action: None,
                photo: Some(rect(area.left + 5, area.top + 5, area.right - 5, area.top + 107)),
            };
        }
        let action_width = (label_width(catalog_action(frame, cat, row), 12) + 18).clamp(42, 111);
        let action = rect(area.right - 54 - action_width, area.top + 12, area.right - 54, area.top + 38);
        let key_rect = key.map(|_| rect(action.left - 9 - key_width, area.top + 13, action.left - 9, area.top + 37));
        let meta_right = key_rect.map_or(action.left - 10, |r| r.left - 10);
        let meta_offset = if cat.kind == Some(true) || cat.back { 410 } else { 560 };
        let meta_left = (area.left + meta_offset).min(meta_right - 138);
        Self {
            area,
            name: rect(area.left + 12, area.top, meta_left - 12, area.bottom),
            meta: rect(meta_left, area.top, meta_right, area.bottom),
            star: rect(area.right - 44, area.top + 10, area.right - 14, area.top + 40),
            key: key_rect,
            action: Some(action),
            photo: None,
        }
    }
}

fn catalog_selected(frame: &Frame) -> Option<(usize, &Row)> {
    let i = frame.picked.checked_sub(frame.first)?;
    (i < CAT_CAPACITY).then_some(i).and_then(|i| frame.rows.get(i).map(|row| (i, row)))
}

fn catalog_can_pin(state: &F4Frame, i: usize) -> bool {
    state.ids.get(i).is_some_and(|id| !id.is_empty())
}

fn catalog_pin_rect(state: &F4Frame) -> RECT {
    if state.hide_enabled { CAT_PIN_WITH_HIDE } else { CAT_PIN }
}

fn catalog_target(frame: &Frame, state: &F4Frame, cat: &CatalogFrame, x: i32, y: i32) -> Option<Target> {
    let hit = |area| inside_rect(area, x, y);
    if hit(CAT_BACK) {
        return Some(if cat.back { Target::CatalogBack } else { Target::Back });
    }
    for (r, grid) in [(CAT_LIST, false), (CAT_GRID, true)] {
        if hit(r) {
            return Some(Target::CatalogMode(grid));
        }
    }
    if let Some(weapons) = cat.kind && hit(CAT_KIND) {
        return Some(Target::CatalogKind(!weapons));
    }
    if !cat.back && !state.groups.is_empty() {
        let n = state.groups.len();
        if hit(CAT_PREVIOUS) {
            return Some(Target::Group((state.group + n - 1) % n));
        }
        if hit(CAT_NEXT) {
            return Some(Target::Group((state.group + 1) % n));
        }
        if let Some((i, _)) = catalog_groups(state, cat).into_iter().find(|(_, r)| hit(*r)) {
            return Some(Target::Group(i));
        }
    }
    if let Some((i, row)) = catalog_selected(frame) {
        if row.enabled && hit(CAT_APPLY) {
            return Some(Target::CatalogApply);
        }
        if let Some((index, _)) = frame.shortcut && hit(CAT_BIND) {
            return Some(Target::Configure(index));
        }
        if catalog_can_pin(state, i) && hit(catalog_pin_rect(state)) {
            return Some(Target::Pin(frame.picked));
        }
        if state.hide_enabled && hit(CAT_HIDE) {
            return Some(Target::Hide(frame.picked));
        }
    }
    if frame.rows.is_empty() && hit(EMPTY) {
        return Some(Target::CatalogQuery);
    }
    for (i, row) in frame.rows.iter().take(CAT_CAPACITY).enumerate() {
        let key = frame.row_keys.get(i).and_then(Option::as_deref);
        let tile = CatalogTile::new(frame, cat, row, i, key);
        if !hit(tile.area) {
            continue;
        }
        let index = frame.first + i;
        if catalog_can_pin(state, i) && hit(tile.star) {
            return Some(Target::Pin(index));
        }
        if tile.key.is_some_and(hit) {
            return Some(Target::Key(index));
        }
        if row.enabled && index == frame.picked && tile.action.is_some_and(hit) {
            return Some(Target::CatalogApply);
        }
        return Some(Target::Row(index));
    }
    None
}

fn row_start(state: &F4Frame) -> i32 {
    if state.wardrobe.is_some() { return 230; }
    ROW_START + state.summary_height()
}

fn visible_rows(state: &F4Frame) -> usize {
    state.row_capacity()
}

fn row_bounds(state: &F4Frame, i: usize) -> RECT {
    let y = row_start(state) + ROW * i as i32;
    if state.appearance_preview { rect(16, y, APPEARANCE_WIDTH - 22, y + ROW) }
    else { rect(LEFT, y, ROW_RIGHT, y + ROW) }
}

pub(super) fn focus_target(frame: &Frame, state: &F4Frame) -> Option<(usize, i32)> {
    if let Some(body) = &state.body_slider {
        let i = body.selected.checked_sub(body.first)?;
        return (i < BODY_SLIDER_CAPACITY && body.selected < body.rows.len())
            .then_some((body.first, body_row_area(i).top));
    }
    if frame.catalog.is_some() || state.npc.is_some() || state.swap_picker.is_some() {
        return None;
    }
    let index = frame.picked.checked_sub(frame.first)?;
    (index < visible_rows(state) && index < frame.rows.len())
        .then_some((frame.first, row_bounds(state, index).top))
}

fn draw_focus(c: &Canvas, top: i32, level: u8) {
    let fade = |color| mix(BODY, color, level);
    let bounds = rect(LEFT, top, ROW_RIGHT, top + ROW);
    c.rounded(bounds, fade(FOCUS_EDGE), fade(FOCUS_RIGHT), 5);
    c.gradient(rect(LEFT + 1, top + 1, ROW_RIGHT - 1, top + ROW - 1),
        fade(FOCUS_LEFT), fade(FOCUS_RIGHT), 4);
    c.fill(rect(LEFT, top + 3, LEFT + 2, top + ROW - 3), fade(ICE));
}

struct RowLayout {
    center: i32,
    slot: RECT,
    key: RECT,
    star: RECT,
}

impl RowLayout {
    fn new(area: RECT, row: &Row, control: Control, key: Option<&str>) -> Self {
        let center = (area.top + area.bottom) / 2;
        let end = area.right - 53;
        let slot_width = if row.enabled && matches!(control, Control::Value(..)) {
            let extra = if matches!(control, Control::Value(_, n) if n > 3) {
                94
            } else {
                0
            };
            (label_width(&row.value, 14) + 12).clamp(52, 214) + 72 + extra
        } else if !row.enabled
            || matches!(
                control,
                Control::SwitchWithStatus(_) | Control::Info | Control::Stop
            )
        {
            (label_width(&row.value, 14) + 57).clamp(104, 306)
        } else if control == Control::Sub {
            (label_width(&row.value, 14) + 28).clamp(104, 360)
        } else {
            104
        };
        let slot = rect(end - slot_width, center - 18, end, center + 18);
        let key_end = slot.left - 10;
        let key_width = key.map_or(0, |k| (label_width(k, 13) + 18).clamp(39, 160));
        Self {
            center,
            slot,
            key: rect(key_end - key_width, center - 13, key_end, center + 13),
            star: rect(area.right - 42, center - 15, area.right - 12, center + 15),
        }
    }

    fn adjust(&self, next: bool) -> RECT {
        let x = if next {
            self.slot.right - 30
        } else {
            self.slot.left
        };
        rect(x, self.center - 15, x + 30, self.center + 15)
    }
}

fn keyboard_tools(frame: &Frame) -> (RECT, RECT) {
    let bind_width = if frame.english { 145 } else { 127 };
    let bind = rect(RIGHT - 12 - bind_width, 594, RIGHT - 12, 632);
    let hide = rect(bind.left - 91, bind.top, bind.left - 8, bind.bottom);
    (hide, bind)
}

pub(super) fn target(frame: &Frame, state: &F4Frame, x: i32, y: i32) -> Option<Target> {
    if let Some(body) = &state.body_slider {
        return body_target(body, x, y);
    }
    if state.appearance_name.is_some() {
        if state.wardrobe.as_ref().is_some_and(|w|w.body_snapshot.is_some()) && inside_rect(name_rect(frame,WARDROBE_BODY),x,y) { return Some(Target::WardrobeBody); }
        if inside_rect(name_rect(frame, NPC_RENAME_CANCEL), x, y) { return Some(Target::NpcRenameCancel); }
        if inside_rect(name_rect(frame, NPC_RENAME_SAVE), x, y) { return Some(Target::NpcRenameSave); }
        return None;
    }
    if state.appearance_preview {
        let hit = |area| inside_rect(area, x, y);
        if let Some(w) = &state.wardrobe {
            if hit(WARDROBE_CLOSE) { return Some(Target::Close); }
            if hit(PREVIEW_SEARCH) { return Some(Target::Search); }
            if hit(WARDROBE_BACK) { return Some(Target::Back); }
            if let Some(i) = (0..4).find(|&i| hit(wardrobe_tab(i))) { return Some(Target::WardrobeTab(i)); }
            if w.filters && let Some(i) = (0..3).find(|&i| hit(wardrobe_filter(i))) { return Some(Target::WardrobeFilter(i)); }
            if let Some(i)=(0..w.categories.len()).find(|&i|hit(wardrobe_category(i,w.categories.len()))) {return Some(Target::WardrobeCategory(i));}
            if w.can_keep && hit(WARDROBE_KEEP) { return Some(Target::WardrobeKeep); }
            if w.can_cancel && hit(WARDROBE_CANCEL) { return Some(Target::WardrobeCancel); }
            if w.can_save && hit(WARDROBE_SAVE) { return Some(Target::WardrobeSave); }
            if w.preset_id.is_some() && hit(WARDROBE_BIND) { return Some(Target::WardrobeBind); }
            if frame.rows.is_empty() && hit(PREVIEW_EMPTY) { return Some(Target::Empty); }
            return row_target(frame, state, x, y);
        }
        if hit(PREVIEW_CLOSE) { return Some(Target::Close); }
        if hit(PREVIEW_SEARCH) { return Some(Target::Search); }
        if hit(PREVIEW_BACK) { return Some(Target::Back); }
        if frame.rows.is_empty() && hit(PREVIEW_EMPTY) { return Some(Target::Empty); }
        return row_target(frame, state, x, y);
    }
    if let Some(picker) = &state.swap_picker {
        let hit = |area| inside_rect(area, x, y);
        if hit(SWAP_CLEAR) && !picker.query.is_empty() { return Some(Target::SwapPickerClear); }
        if hit(SWAP_QUERY) { return Some(Target::SwapPickerQuery); }
        if hit(SWAP_CANCEL) { return Some(Target::SwapPickerCancel); }
        if hit(SWAP_APPLY) && picker.selected.is_some() { return Some(Target::SwapPickerApply); }
        return (0..picker.rows.len()).find(|&i| hit(swap_picker_row(i))).map(Target::SwapPickerChoice);
    }
    if let Some(npc) = &state.npc {
        return npc_history_target(frame, npc, x, y);
    }
    let hit = |area| inside_rect(area, x, y);
    if hit(CLOSE) {
        return Some(Target::Close);
    }
    if state.npc.is_none() && hit(ACTIVE_PILL) {
        return Some(Target::ActivePill);
    }
    if hit(SEARCH) {
        return Some(if frame.catalog.is_some() {
            Target::CatalogQuery
        } else {
            Target::Search
        });
    }
    if let Some(tab) = category_target(frame, x, y) { return Some(tab); }
    if let Some(cat) = &frame.catalog {
        return catalog_target(frame, state, cat, x, y);
    }
    if state.subpage || state.search.is_some() {
        if hit(BACK) {
            return Some(Target::Back);
        }
    } else if let Some(i) = groups(state).position(|(_, area)| hit(area)) {
        return Some(Target::Group(i));
    }
    let (hide, bind) = keyboard_tools(frame);
    if state.hide_enabled && hit(hide) {
        return Some(Target::Hide(frame.picked));
    }
    if let Some((i, _)) = &frame.shortcut
        && hit(bind)
    {
        return Some(Target::Configure(*i));
    }
    if frame.rows.is_empty() && hit(EMPTY) {
        return Some(if frame.catalog.is_some() {
            Target::CatalogQuery
        } else {
            Target::Empty
        });
    }
    row_target(frame, state, x, y)
}

fn row_target(frame: &Frame, state: &F4Frame, x: i32, y: i32) -> Option<Target> {
    let hit = |area| inside_rect(area, x, y);
    let first = row_bounds(state, 0);
    if !hit(rect(first.left, first.top, first.right, if state.wardrobe.is_some() { 580 } else { INFO_TOP })) {
        return None;
    }
    let i = ((y - row_start(state)) / ROW) as usize;
    if i >= visible_rows(state) {
        return None;
    }
    let index = frame.first + i;
    let row = frame.rows.get(i)?;
    let control = frame.controls.get(i).copied().unwrap_or_default();
    let key = frame.row_keys.get(i).and_then(Option::as_deref);
    let layout = RowLayout::new(row_bounds(state, i), row, control, key);
    if (!state.appearance_preview || state.native_favoriteable.get(i).copied().unwrap_or(false)) && hit(layout.star) {
        return Some(Target::Pin(index));
    }
    if key.is_some() && hit(layout.key) {
        return Some(Target::Key(index));
    }
    if row.enabled && matches!(control, Control::Value(..)) {
        for next in [false, true] {
            if hit(layout.adjust(next)) {
                return Some(Target::Adjust(index, next));
            }
        }
    }
    Some(Target::Row(index))
}

fn mix(from: u32, to: u32, level: u8) -> u32 {
    let level = u32::from(level);
    let channel = |shift: u32| {
        let a = (from >> shift) & 255;
        let b = (to >> shift) & 255;
        ((a * (255 - level) + b * level + 127) / 255) as u8
    };
    rgb(channel(0), channel(8), channel(16))
}

struct Canvas {
    dc: HDC,
    heading: HFONT,
    body: HFONT,
    bold: HFONT,
    medium: HFONT,
    medium_bold: HFONT,
    small: HFONT,
    tiny: HFONT,
    key: HFONT,
}

impl Canvas {
    fn new(dc: HDC) -> Self {
        fn font(face: &str, size: i32, weight: i32) -> HFONT {
            let name: Vec<u16> = face.encode_utf16().chain([0]).collect();
            // SAFETY: 字体名以空字符结尾，CreateFontW 同步读取。
            unsafe {
                CreateFontW(
                    -size,
                    0,
                    0,
                    0,
                    weight,
                    0,
                    0,
                    0,
                    u32::from(DEFAULT_CHARSET),
                    0,
                    0,
                    u32::from(ANTIALIASED_QUALITY),
                    0,
                    name.as_ptr(),
                )
            }
        }
        let ui = "Microsoft YaHei UI";
        Self {
            dc,
            heading: font(ui, 21, 700),
            body: font(ui, 16, 400),
            bold: font(ui, 16, 700),
            medium: font(ui, 14, 400),
            medium_bold: font(ui, 14, 600),
            small: font(ui, 13, 400),
            tiny: font(ui, 12, 400),
            key: font("Segoe UI", 12, 600),
        }
    }

    fn label(&self, font: HFONT, label: &str, area: RECT, color: u32, align: u32) {
        // SAFETY: 字体和同步绘制目标由当前调用持有。
        unsafe { text(self.dc, font, label, area, color, SL | align) };
    }

    fn width(&self, font: HFONT, value: &str) -> i32 {
        // SAFETY: 字体和同步绘制目标由当前调用持有。
        unsafe { measure_text(self.dc, font, value, WIDTH, DT_SINGLELINE).right }
    }

    fn fill(&self, area: RECT, color: u32) {
        // SAFETY: 同步填充当前绘图目标。
        unsafe { fill(self.dc, area, color) };
    }

    fn rounded(&self, area: RECT, edge: u32, inside: u32, dia: i32) {
        // SAFETY: 同步填充当前绘图目标。
        unsafe { rounded(self.dc, area, edge, inside, dia) };
    }

    fn gradient(&self, area: RECT, left: u32, right: u32, diameter: i32) {
        // SAFETY: 圆角裁剪区使用设备坐标，并在返回前恢复绘图状态。
        unsafe {
            let saved = SaveDC(self.dc);
            if saved == 0 {
                return;
            }
            let mut corners = [
                POINT {
                    x: area.left,
                    y: area.top,
                },
                POINT {
                    x: area.right,
                    y: area.bottom,
                },
                POINT {
                    x: diameter,
                    y: diameter,
                },
            ];
            LPtoDP(self.dc, corners.as_mut_ptr(), 3);
            let [a, b, size] = corners;
            let region = CreateRoundRectRgn(a.x, a.y, b.x, b.y, size.x, size.y);
            if !region.is_null() {
                ExtSelectClipRgn(self.dc, region, RGN_AND);
                DeleteObject(region);
            }
            gradient(self.dc, area, left, right);
            RestoreDC(self.dc, saved);
        }
    }

    fn keycap(&self, label: &str, area: RECT, color: u32, selected: bool, level: u8) {
        let (edge, bg) = if selected {
            (FOCUS_EDGE, rgb(35, 55, 61))
        } else {
            (CONTROL_EDGE, BUTTON)
        };
        let fade = |color| mix(BODY, color, level);
        self.rounded(area, fade(edge), fade(bg), 5);
        self.label(self.key, label, area, color, DT_CENTER);
    }

    fn key_button(&self, key: &str, label: &str, area: RECT, enabled: bool, bg: u32) {
        let fade = |color| {
            if enabled {
                color
            } else {
                mix(BODY, color, 101)
            }
        };
        self.rounded(area, fade(CONTROL_EDGE), fade(bg), 7);
        let key_width = (self.width(self.key, key) + 10).max(23);
        let label_width = self.width(self.medium, label);
        let x = ((area.left + area.right - key_width - 8 - label_width) / 2).max(area.left + 5);
        let y = (area.top + area.bottom) / 2;
        self.keycap(
            key,
            rect(x, y - 12, x + key_width, y + 11),
            fade(INK),
            false,
            if enabled { 255 } else { 101 },
        );
        self.label(
            self.medium,
            label,
            rect(x + key_width + 8, area.top, area.right - 4, area.bottom),
            fade(INK),
            0,
        );
    }

    fn points(&self, points: &[POINT], color: u32, filled: bool) {
        // SAFETY: 画笔、画刷和顶点均在同步 GDI 调用中使用。
        unsafe {
            let pen = CreatePen(PS_SOLID, 1, color);
            let brush = if filled {
                CreateSolidBrush(color)
            } else {
                GetStockObject(NULL_BRUSH)
            };
            if !pen.is_null() && !brush.is_null() {
                let old_pen = SelectObject(self.dc, pen);
                let old_brush = SelectObject(self.dc, brush);
                if filled {
                    Polygon(self.dc, points.as_ptr(), points.len() as i32);
                } else {
                    Polyline(self.dc, points.as_ptr(), points.len() as i32);
                }
                SelectObject(self.dc, old_brush);
                SelectObject(self.dc, old_pen);
            }
            if !pen.is_null() {
                DeleteObject(pen);
            }
            if filled && !brush.is_null() {
                DeleteObject(brush);
            }
        }
    }

    fn star(&self, x: i32, y: i32, size: i32, color: u32, filled: bool) {
        let contour = [
            (0, -8),
            (2, -3),
            (8, -2),
            (4, 2),
            (5, 8),
            (0, 5),
            (-5, 8),
            (-4, 2),
            (-8, -2),
            (-2, -3),
            (0, -8),
        ];
        let points = contour.map(|(px, py)| POINT {
            x: x + px * size / 16,
            y: y + py * size / 16,
        });
        self.points(&points, color, filled);
    }

    fn chevron(&self, area: RECT, next: bool, color: u32) {
        let x = (area.left + area.right) / 2;
        let y = (area.top + area.bottom) / 2;
        let d = if next { 1 } else { -1 };
        self.points(
            &[
                POINT {
                    x: x - 2 * d,
                    y: y - 5,
                },
                POINT { x: x + 3 * d, y },
                POINT {
                    x: x - 2 * d,
                    y: y + 5,
                },
            ],
            color,
            false,
        );
    }

    fn loupe(&self, x: i32, y: i32, dia: i32, color: u32) {
        // SAFETY: 画笔在同步 GDI 调用期间选入，随后恢复并释放。
        unsafe {
            let pen = CreatePen(PS_SOLID, 1, color);
            if !pen.is_null() {
                let old_pen = SelectObject(self.dc, pen);
                let old_brush = SelectObject(self.dc, GetStockObject(NULL_BRUSH));
                Ellipse(self.dc, x, y, x + dia, y + dia);
                SelectObject(self.dc, old_brush);
                SelectObject(self.dc, old_pen);
                DeleteObject(pen);
            }
        }
        self.points(
            &[
                POINT {
                    x: x + dia - 2,
                    y: y + dia - 2,
                },
                POINT {
                    x: x + dia / 3 + dia,
                    y: y + dia / 3 + dia,
                },
            ],
            color,
            false,
        );
    }

    fn header_image(&self) {
        let info = bitmap_info(WIDTH, HEAD_H);
        // SAFETY: 像素保存为由上至下的 32 位 DIB，头部尺寸与嵌入资源长度一致。
        unsafe {
            StretchDIBits(
                self.dc,
                0,
                0,
                WIDTH,
                HEAD_H,
                0,
                0,
                WIDTH,
                HEAD_H,
                HEADER_PIXELS.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
        }
    }

    fn icon(&self, which: usize, area: RECT, color: u32) {
        let alpha = &ICONS[which * ICON_PIXELS..(which + 1) * ICON_PIXELS];
        let info = bitmap_info(ICON_SIZE, ICON_SIZE);
        // SAFETY: 当前绘制独占 32 位 DIB，合成结束后先恢复选入对象，再释放位图与 DC。
        unsafe {
            let source = CreateCompatibleDC(self.dc);
            if source.is_null() {
                return;
            }
            let mut data = std::ptr::null_mut();
            let bitmap = CreateDIBSection(
                source,
                &info,
                DIB_RGB_COLORS,
                &mut data,
                std::ptr::null_mut(),
                0,
            );
            if !bitmap.is_null() && !data.is_null() {
                let pixels = std::slice::from_raw_parts_mut(data.cast::<u32>(), ICON_PIXELS);
                for (&a, pixel) in alpha.iter().zip(pixels) {
                    let a = u32::from(a);
                    let channel = |shift: u32| (((color >> shift) & 255) * a + 127) / 255;
                    *pixel = (a << 24) | (channel(0) << 16) | (channel(8) << 8) | channel(16);
                }
                let old = SelectObject(source, bitmap);
                AlphaBlend(
                    self.dc,
                    area.left,
                    area.top,
                    area.right - area.left,
                    area.bottom - area.top,
                    source,
                    0,
                    0,
                    ICON_SIZE,
                    ICON_SIZE,
                    BLENDFUNCTION {
                        BlendOp: AC_SRC_OVER as u8,
                        BlendFlags: 0,
                        SourceConstantAlpha: 255,
                        AlphaFormat: AC_SRC_ALPHA as u8,
                    },
                );
                SelectObject(source, old);
            }
            if !bitmap.is_null() {
                DeleteObject(bitmap);
            }
            DeleteDC(source);
        }
    }
}

fn bitmap_info(w: i32, h: i32) -> BITMAPINFO {
    BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..BITMAPINFOHEADER::default()
        },
        bmiColors: [RGBQUAD::default()],
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: 各字体已从临时 DC 恢复，当前画布独占这些对象。
        unsafe {
            for font in [
                self.heading,
                self.body,
                self.bold,
                self.medium,
                self.medium_bold,
                self.small,
                self.tiny,
                self.key,
            ] {
                if !font.is_null() {
                    DeleteObject(font);
                }
            }
        }
    }
}

fn draw_catalog_picture(c: &Canvas, path: Option<&std::path::Path>, area: RECT, english: bool) {
    c.rounded(area, EDGE, rgb(14, 25, 42), 8);
    let inner = rect(area.left + 1, area.top + 1, area.right - 1, area.bottom - 1);
    // SAFETY: 当前帧持有 DC，缩略图缓存同步绘制并按原始宽高居中适配。
    if !unsafe { catalog::thumbnail_contain(c.dc, path, inner) } {
        c.label(c.small, if english { "No preview" } else { "暂无缩略图" }, inner, DIM, DT_CENTER);
    }
}

fn draw_catalog_heading(c: &Canvas, frame: &Frame, state: &F4Frame, cat: &CatalogFrame) {
    let tr = |cn, en| if frame.english { en } else { cn };
    c.rounded(CAT_BACK, CONTROL_EDGE, BUTTON, 10);
    c.chevron(rect(CAT_BACK.left + 6, CAT_BACK.top, CAT_BACK.left + 20, CAT_BACK.bottom), false, PALE);
    c.label(c.medium, tr("返回", "Back"), rect(CAT_BACK.left + 20, CAT_BACK.top, CAT_BACK.right - 5, CAT_BACK.bottom), INK, DT_CENTER);
    let count_right = if cat.kind.is_some() { CAT_KIND.left - 12 } else { CAT_LIST.left - 12 };
    let count = if frame.balance.is_empty() {
        format!("{} {}", frame.total, tr("项", "entries"))
    } else { frame.balance.clone() };
    let count_left = (count_right - c.width(c.small, &count) - 8).max(640);
    let title = if cat.back {
        frame.title.as_str()
    } else {
        match cat.kind {
            None => tr("载具目录", "Vehicle catalog"),
            Some(true) => tr("武器目录", "Weapon catalog"),
            Some(false) => tr("物品目录", "Item catalog"),
        }
    };
    c.label(c.heading, title, rect(CAT_BACK.right + 12, 90, count_left - 12, 149), INK, 0);
    c.label(c.small, &count, rect(count_left, 90, count_right, 149), DIM, DT_RIGHT);
    if let Some(weapons) = cat.kind {
        c.rounded(CAT_KIND, CONTROL_EDGE, BUTTON, 10);
        c.label(c.medium, if weapons { tr("其他物品", "Other items") } else { tr("武器目录", "Weapons") }, CAT_KIND, PALE, DT_CENTER);
    }
    c.rounded(rect(CAT_LIST.left, CAT_LIST.top, CAT_GRID.right, CAT_GRID.bottom), CONTROL_EDGE, rgb(15, 26, 43), 12);
    for (area, grid, label) in [(CAT_LIST, false, tr("列表", "List")), (CAT_GRID, true, tr("图片", "Images"))] {
        let active = grid == cat.grid;
        if active {
            c.rounded(rect(area.left + 1, area.top + 1, area.right - 1, area.bottom - 1), rgb(37, 73, 95), rgb(37, 73, 95), 8);
        }
        c.label(if active { c.medium_bold } else { c.medium }, label, area, if active { ICE } else { PALE }, DT_CENTER);
    }
    c.fill(rect(LEFT, 193, RIGHT, 194), EDGE);
    if cat.back || state.groups.is_empty() {
        return;
    }
    for (r, next) in [(CAT_PREVIOUS, false), (CAT_NEXT, true)] {
        c.rounded(r, CONTROL_EDGE, BUTTON, 11);
        c.chevron(r, next, PALE);
    }
    for (i, area) in catalog_groups(state, cat) {
        let active = state.group == i;
        c.rounded(area, if active { FOCUS_EDGE } else { CONTROL_EDGE }, if active { FOCUS_LEFT } else { BUTTON }, 6);
        c.label(c.small, &state.groups[i], area, if active { ICE } else { PALE }, DT_CENTER);
    }
}

fn draw_catalog_tile(c: &Canvas, frame: &Frame, state: &F4Frame, cat: &CatalogFrame, i: usize, row: &Row) {
    let active = frame.first + i == frame.picked;
    let key = frame.row_keys.get(i).and_then(Option::as_deref);
    let tile = CatalogTile::new(frame, cat, row, i, key);
    let area = tile.area;
    let tag = state.tags.get(i).filter(|tag| !tag.is_empty()).map_or(row.value.as_str(), String::as_str);
    let pinned = state.pinned.get(i).copied().unwrap_or(false);
    let pinnable = catalog_can_pin(state, i);
    if cat.grid {
        let edge = if active { ICE } else { CONTROL_EDGE };
        let surface = if active { FOCUS_LEFT } else { BODY };
        c.rounded(area, edge, surface, 6);
        if active {
            c.rounded(rect(area.left + 1, area.top + 1, area.right - 1, area.bottom - 1), FOCUS_EDGE, surface, 5);
        }
        if let Some(photo) = tile.photo {
            draw_catalog_picture(c, cat.photos.get(i).and_then(Option::as_deref), photo, frame.english);
        }
        c.label(c.medium_bold, &row.name, tile.name, if row.enabled { INK } else { DIM }, 0);
        c.label(c.tiny, tag, tile.meta, PALE, 0);
        c.rounded(tile.star, CONTROL_EDGE, BUTTON, 6);
    } else {
        if active {
            c.rounded(area, FOCUS_EDGE, FOCUS_RIGHT, 5);
            c.gradient(rect(area.left + 1, area.top + 1, area.right - 1, area.bottom - 1), FOCUS_LEFT, FOCUS_RIGHT, 4);
            c.fill(rect(area.left, area.top + 3, area.left + 2, area.bottom - 3), ICE);
        } else {
            c.fill(rect(area.left, area.bottom - 1, area.right, area.bottom), EDGE);
        }
        c.label(c.bold, &row.name, tile.name, if row.enabled { INK } else { DIM }, 0);
        c.label(c.small, tag, tile.meta, if active { ACTIVE } else { DIM }, 0);
        if let Some(action) = tile.action {
            let edge = if active { rgb(112, 185, 200) } else { CONTROL_EDGE };
            let bg = if active { FOCUS_LEFT } else { BUTTON };
            c.rounded(action, edge, bg, 6);
            c.label(c.tiny, catalog_action(frame, cat, row), action, if !row.enabled { DIM } else { INK }, DT_CENTER);
        }
    }
    if let (Some(key), Some(area)) = (key, tile.key) {
        c.keycap(key, area, if active && !cat.grid { ACTIVE } else { PALE }, active && !cat.grid, 255);
    }
    let star_color = if !pinnable { rgb(106, 129, 158) } else if pinned { if active && !cat.grid { ACTIVE } else { GOLD } } else if active && !cat.grid { ACTIVE } else { PALE };
    c.star((tile.star.left + tile.star.right) / 2, (tile.star.top + tile.star.bottom) / 2, 16, star_color, pinned && pinnable);
}

fn draw_catalog_preview(c: &Canvas, frame: &Frame, state: &F4Frame, cat: &CatalogFrame) {
    let tr = |cn, en| if frame.english { en } else { cn };
    c.fill(rect(LEFT, CAT_PREVIEW, RIGHT, CAT_PREVIEW + 1), rgb(51, 78, 107));
    draw_catalog_picture(c, cat.photo.as_deref(), rect(LEFT, 535, LEFT + 118, 642), frame.english);
    let fact_left = LEFT + 129;
    let fact_right = CAT_APPLY.left - 11;
    let step = (fact_right - fact_left + 8) / 3;
    for (i, (name, value)) in cat.facts.iter().enumerate() {
        let value = if value.is_empty() { tr("暂无信息", "No information") } else { value.as_str() };
        let x = fact_left + (i % 3) as i32 * step;
        let y = 536 + (i / 3) as i32 * 25;
        let end = (x + step - 9).min(fact_right);
        let label_end = x + c.width(c.tiny, name).min(end - x - 49);
        c.fill(rect(x, y + 24, end, y + 25), rgb(31, 48, 68));
        c.label(c.tiny, name, rect(x, y, label_end + 3, y + 24), DIM, 0);
        c.label(c.tiny, value, rect(label_end + 7, y, end, y + 24), if matches!(value, "暂无信息" | "No information") { rgb(129, 145, 168) } else { INK }, DT_RIGHT);
    }
    let selected = catalog_selected(frame);
    let apply_enabled = selected.is_some_and(|(_, row)| row.enabled);
    let action = if cat.kind.is_none() && !cat.back {
        tr("生成当前车型", "Spawn selected")
    } else if cat.confirm.is_empty() {
        tr("发放选中物品", "Give selected")
    } else {
        cat.confirm.as_str()
    };
    c.rounded(CAT_APPLY, if apply_enabled { ICE } else { CONTROL_EDGE }, if apply_enabled { ICE } else { BUTTON }, 12);
    let apply_font = if c.width(c.medium_bold, action) > CAT_APPLY.right - CAT_APPLY.left - 8 { c.tiny } else { c.medium_bold };
    c.label(apply_font, action, CAT_APPLY, if apply_enabled { DARK } else { DIM }, DT_CENTER);
    let bound = frame.shortcut.as_ref().is_some_and(|(_, binding)| binding.is_some());
    c.key_button("K", if bound { tr("修改快捷键", "Edit shortcut") } else { tr("设置快捷键", "Set shortcut") }, CAT_BIND, selected.is_some() && frame.shortcut.is_some(), BUTTON);
    let pin_enabled = selected.is_some_and(|(i, _)| catalog_can_pin(state, i));
    let pinned = selected.and_then(|(i, _)| state.pinned.get(i)).copied().unwrap_or(false);
    let pin_label = if pinned { if state.hide_enabled { tr("取消", "Unpin") } else { tr("取消固定", "Unpin") } } else { tr("固定", "Pin") };
    if state.hide_enabled {
        // 两个操作并列时使用更小的键帽和标签，避免固定、取消、恢复等文本被截断。
        let compact = |key, label, area: RECT, enabled| {
            let color = if enabled { INK } else { DIM };
            c.rounded(area, CONTROL_EDGE, BUTTON, 12);
            let key_w = (c.width(c.key, key) + 6).max(17);
            let text_w = c.width(c.tiny, label);
            let x = ((area.left + area.right - key_w - 4 - text_w) / 2).max(area.left + 2);
            let y = (area.top + area.bottom) / 2;
            c.keycap(key, rect(x, y - 9, x + key_w, y + 9), color, false, if enabled { 255 } else { 101 });
            c.label(c.tiny, label, rect(x + key_w + 4, area.top, area.right - 2, area.bottom), color, 0);
        };
        compact("P", pin_label, catalog_pin_rect(state), pin_enabled);
        let hidden = selected.and_then(|(i, _)| state.hidden.get(i)).copied().unwrap_or(false);
        compact("H", if hidden { tr("恢复", "Restore") } else { tr("隐藏", "Hide") }, CAT_HIDE, selected.is_some());
    } else {
        c.key_button("P", pin_label, catalog_pin_rect(state), pin_enabled, BUTTON);
    }
}

fn draw_catalog(c: &Canvas, frame: &Frame, state: &F4Frame, cat: &CatalogFrame) {
    let tr = |cn, en| if frame.english { en } else { cn };
    draw_catalog_heading(c, frame, state, cat);
    for (i, row) in frame.rows.iter().take(CAT_CAPACITY).enumerate() {
        draw_catalog_tile(c, frame, state, cat, i, row);
    }
    let total = frame.total.max(frame.first + frame.rows.len());
    if total > CAT_CAPACITY {
        let top = if cat.grid { CAT_CARD_TOP } else { CAT_ROW_TOP };
        let bottom = if cat.grid { CAT_CARD_TOP + CAT_CARD_HEIGHT * 2 + CAT_CARD_GAP } else { CAT_ROW_TOP + ROW * CAT_CAPACITY as i32 };
        let height = bottom - top;
        let thumb = (height * CAT_CAPACITY as i32 / total as i32).max(12);
        let y = top + (height - thumb) * frame.first.min(total - CAT_CAPACITY) as i32 / (total - CAT_CAPACITY) as i32;
        c.rounded(rect(1152, top, 1156, bottom), EDGE, EDGE, 4);
        c.rounded(rect(1152, y, 1156, y + thumb), rgb(76, 113, 137), rgb(76, 113, 137), 4);
    }
    if frame.rows.is_empty() {
        c.label(c.body, tr("暂无匹配条目", "No matching entries"), rect(LEFT, 337, RIGHT, 376), DIM, DT_CENTER);
        c.rounded(EMPTY, CONTROL_EDGE, BUTTON, 12);
        c.label(c.medium, tr("搜索", "Search"), EMPTY, INK, DT_CENTER);
    }
    draw_catalog_preview(c, frame, state, cat);
}

fn draw_npc_button(c: &Canvas, area: RECT, title: &str, enabled: bool, primary: bool, focused: bool, saved: bool) {
    let (edge, surface, ink) = if !enabled {
        (EDGE, rgb(19, 33, 50), DIM)
    } else if primary {
        (ICE, ICE, DARK)
    } else if saved {
        (rgb(158, 133, 86), rgb(54, 47, 38), GOLD)
    } else {
        (CONTROL_EDGE, BUTTON, INK)
    };
    c.rounded(area, if focused && enabled { ICE } else { edge }, surface, 12);
    c.label(c.small, title, area, ink, DT_CENTER);
}

fn draw_npc_history(c: &Canvas, frame: &Frame, npc: &NpcHistoryFrame) {
    let tr = |cn, en| if frame.english { en } else { cn };
    c.rounded(NPC_BACK, EDGE, BODY, 8);
    c.label(c.tiny, tr("‹ 角色", "‹ Characters"), NPC_BACK, PALE, DT_CENTER);
    c.label(c.tiny, "›  NPC", rect(NPC_BACK.right + 7, NPC_BACK.top, 380, NPC_BACK.bottom), DIM, 0);
    c.label(c.heading, tr("NPC 读取与收藏", "NPC readings and favorites"), rect(LEFT, 124, NPC_BIND.left - 10, 154), INK, 0);
    let chord = npc.shortcut.as_deref().unwrap_or(tr("未绑定", "Unbound"));
    c.key_button(chord, tr("设置快捷键", "Set shortcut"), NPC_BIND, true, BUTTON);
    if npc.focus == 5 {
        c.rounded(rect(NPC_BIND.left - 2, NPC_BIND.top - 2, NPC_BIND.right + 2, NPC_BIND.top), ICE, ICE, 4);
    }
    for (area, favorites, label, count, focus) in [
        (NPC_READINGS, false, tr("本局读取", "Session"), npc.read_count, 6),
        (NPC_FAVORITES, true, tr("我的收藏", "Favorites"), npc.favorite_count, 7),
    ] {
        let active = npc.favorites == favorites;
        c.rounded(area, if active || npc.focus == focus { ICE } else { CONTROL_EDGE }, if active { rgb(38, 74, 94) } else { BUTTON }, 10);
        c.label(if active { c.medium_bold } else { c.medium }, label, rect(area.left + 8, area.top, area.right - 32, area.bottom), if active { ICE } else { PALE }, DT_CENTER);
        let count_box = rect(area.right - 35, area.top + 6, area.right - 9, area.bottom - 6);
        c.rounded(count_box, NAV, NAV, 6);
        c.label(c.tiny, &count.to_string(), count_box, if active { ICE } else { PALE }, DT_CENTER);
    }
    c.label(c.tiny, if npc.favorites { tr("跨局保留", "Kept across sessions") } else { tr("重新进入游戏后清空", "Cleared when the game restarts") }, rect(480, 165, RIGHT, 199), DIM, DT_RIGHT);
    c.fill(rect(LEFT, 204, RIGHT, 205), EDGE);
    for (label, area, align) in [
        (tr("角色 / 模型", "Character / model"), rect(LEFT + 12, 205, 617, 238), 0),
        (tr("外观识别", "Appearance"), rect(625, 205, 900, 238), 0),
        (tr("读取状态", "Read status"), rect(906, 205, 1093, 238), 0),
        (tr("收藏", "Saved"), rect(1099, 205, 1148, 238), DT_CENTER),
    ] { c.label(c.tiny, label, area, DIM, align); }
    for (i, row) in npc.rows.iter().take(NPC_ROWS).enumerate() {
        let area = npc_row_area(i);
        let active = frame.first + i == frame.picked;
        if active {
            if npc.focus == 0 {
                c.rounded(area, ICE, FOCUS_RIGHT, 6);
                c.gradient(rect(area.left + 2, area.top + 2, area.right - 2, area.bottom - 2), FOCUS_LEFT, FOCUS_RIGHT, 5);
            } else {
                c.rounded(area, FOCUS_EDGE, FOCUS_RIGHT, 6);
                c.gradient(rect(area.left + 1, area.top + 1, area.right - 1, area.bottom - 1), FOCUS_LEFT, FOCUS_RIGHT, 5);
            }
            c.fill(rect(area.left, area.top + 3, area.left + 2, area.bottom - 3), ICE);
        } else { c.fill(rect(area.left, area.bottom - 1, area.right, area.bottom), EDGE); }
        let ink = INK;
        let muted = if active { ACTIVE } else { DIM };
        c.label(c.medium_bold, &row.name, rect(area.left + 12, area.top + 4, 617, area.top + 27), ink, 0);
        c.label(c.tiny, &row.model, rect(area.left + 12, area.top + 26, 617, area.bottom - 4), muted, 0);
        c.label(c.small, &row.appearance, rect(625, area.top, 900, area.bottom), PALE, 0);
        c.label(c.small, &row.status, rect(906, area.top, 1093, area.bottom), muted, 0);
        let star = npc_star_area(area);
        c.star((star.left + star.right) / 2, (star.top + star.bottom) / 2, 16, if row.favorite { if active { rgb(103, 76, 34) } else { GOLD } } else { muted }, row.favorite);
    }
    if frame.total > NPC_ROWS {
        let height = NPC_ROWS as i32 * NPC_ROW_HEIGHT;
        let thumb = (height * NPC_ROWS as i32 / frame.total as i32).max(12);
        let at = NPC_ROWS_TOP + (height - thumb) * frame.first.min(frame.total - NPC_ROWS) as i32 / (frame.total - NPC_ROWS) as i32;
        c.rounded(rect(1153, NPC_ROWS_TOP, RIGHT, NPC_ROWS_TOP + height), EDGE, EDGE, 4);
        c.rounded(rect(1153, at, RIGHT, at + thumb), rgb(76, 113, 137), rgb(76, 113, 137), 4);
    }
    c.fill(rect(LEFT, NPC_DETAIL_TOP, RIGHT, NPC_DETAIL_TOP + 1), rgb(51, 78, 107));
    if let Some(row) = &npc.selected {
        // 当前接口提供模型及外观读取状态，头像使用通用角色图标，避免推测实际外貌。
        let avatar = rect(LEFT, 517, LEFT + 55, 590);
        c.rounded(avatar, CONTROL_EDGE, NAV, 10);
        c.icon(2, rect(LEFT + 13, 536, LEFT + 43, 568), PALE);
        let left = LEFT + 68;
        c.label(c.bold, &row.name, rect(left, 514, NPC_SWITCH.left - 16, 540), INK, 0);
        c.label(c.small, &format!("{} {}", tr("模型", "Model"), row.model), rect(left, 540, NPC_SWITCH.left - 16, 560), ICE, 0);
        let favorite = if row.favorite {
            if row.favorite_name.is_empty() { tr("已收藏", "Saved").to_owned() } else { format!("{} · {}", tr("已收藏", "Saved"), row.favorite_name) }
        } else { tr("未收藏", "Not saved").to_owned() };
        for (i, (label, value)) in [(tr("可用外观", "Appearance"), row.appearance.as_str()), (tr("收藏状态", "Favorite"), favorite.as_str())].into_iter().enumerate() {
            let y = 563 + i as i32 * 20;
            c.label(c.tiny, label, rect(left, y, left + 92, y + 20), DIM, 0);
            c.label(c.small, value, rect(left + 96, y, NPC_SWITCH.left - 16, y + 20), PALE, 0);
        }
        let tip = if row.live {
            tr("原对象仍有效，优先操作原实体；离场后按已读外观或模型生成。", "The original entity is available; when it departs, spawn by recorded appearance or model.")
        } else if row.model_only {
            tr("未知外观按实例记录，收藏与生成只能使用模型。", "Unknown appearance is recorded per instance; spawning uses the model only.")
        } else {
            tr("同模型的不同外观独立记录，实际重放效果待验证。", "Different appearances are recorded separately; replay remains unverified.")
        };
        c.label(c.tiny, tip, rect(LEFT, 610, NPC_SWITCH.left - 16, 638), if row.model_only { rgb(255, 159, 130) } else { DIM }, 0);
        draw_npc_button(c, NPC_SWITCH, if row.live { tr("切换原对象", "Control original") } else if row.model_only { tr("按模型切换", "Switch by model") } else { tr("切换角色", "Switch character") }, row.can_switch, true, npc.focus == 1, false);
        draw_npc_button(c, NPC_CLONE, if row.live { tr("克隆原对象", "Clone original") } else if row.model_only { tr("按模型克隆", "Clone by model") } else { tr("克隆", "Clone") }, row.can_clone, false, npc.focus == 2, false);
        draw_npc_button(c, NPC_FAVORITE, if row.favorite { tr("★ 取消收藏", "★ Remove") } else { tr("☆ 收藏", "☆ Save") }, row.can_favorite, false, npc.focus == 3, row.favorite);
        draw_npc_button(c, NPC_RENAME, tr("重命名收藏", "Rename favorite"), row.can_rename, false, npc.focus == 4, false);
    } else {
        let (title, text) = if npc.favorites {
            (tr("暂无收藏", "No favorites yet"), tr("在本局读取中选中 NPC 并收藏。", "Choose a session record and save it."))
        } else {
            (tr("本局暂无读取记录", "No session readings yet"), tr("在游戏中设置并使用 NPC 快捷键读取瞄准对象。", "Set the NPC shortcut and use it while aiming at a character."))
        };
        c.label(c.bold, title, rect(LEFT, 330, RIGHT, 357), PALE, DT_CENTER);
        c.label(c.small, text, rect(LEFT, 357, RIGHT, 388), DIM, DT_CENTER);
        c.label(c.small, tr("选中记录后查看模型、外观与可用操作", "Select a record to see the model, appearance and actions"), rect(LEFT, 548, RIGHT, 593), DIM, DT_CENTER);
    }
    c.key_button("Home", tr("关闭", "Close"), CLOSE, true, rgb(10, 20, 25));
    let mut x = CLOSE.left - 12;
    for (keys, label) in [(&["Esc"][..], tr("返回", "Back")), (&["Tab"][..], tr("操作", "Actions")), (&["↑", "↓"][..], tr("选择", "Select"))] {
        let width = c.width(c.small, label);
        c.label(c.small, label, rect(x - width, FOOT_TOP, x, 700), PALE, DT_RIGHT);
        x -= width + 4;
        for key in keys.iter().rev() {
            let width = (c.width(c.key, key) + 9).max(22);
            c.keycap(key, rect(x - width, 664, x, 687), INK, false, 255);
            x -= width + 4;
        }
        x -= 12;
    }
    c.label(c.small, if frame.note.is_empty() { tr("准备就绪", "Ready") } else { &frame.note }, rect(25, FOOT_TOP, x - 12, 700), ICE, 0);
    if let Some(rename) = &npc.rename { draw_npc_rename(c, frame, rename, npc.selected.as_ref()); }
}

fn draw_npc_rename(c: &Canvas, frame: &Frame, rename: &NpcRenameFrame, selected: Option<&NpcHistoryRow>) {
    let tr = |cn, en| if frame.english { en } else { cn };
    let name = AppearanceNameFrame {
        native_limit: None,
        title: tr("重命名收藏", "Rename favorite").into(),
        description: selected.map_or_else(|| tr("修改收藏显示名称", "Change the display name").to_owned(), |row| format!("{} {} · {}", tr("模型", "Model"), row.model, row.appearance)),
        draft: rename.draft.clone(),
        message: rename.message.clone(),
    };
    draw_name_modal(c, frame, &name);
}

fn draw_name_modal(c: &Canvas, frame: &Frame, name: &AppearanceNameFrame) {
    let tr = |cn, en| if frame.english { en } else { cn };
    // SAFETY: 叠加模态遮罩仅使用本帧持有的 DC；临时像素位图恢复后释放。
    unsafe {
        let shade = CreateCompatibleDC(c.dc);
        let pixel = CreateCompatibleBitmap(c.dc, 1, 1);
        if !shade.is_null() && !pixel.is_null() {
            let old = SelectObject(shade, pixel);
            fill(shade, rect(0, 0, 1, 1), rgb(5, 11, 14));
            AlphaBlend(c.dc, 1, 1, dimensions(frame).0 - 2, dimensions(frame).1 - 2, shade, 0, 0, 1, 1, BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 175, AlphaFormat: 0 });
            SelectObject(shade, old);
        }
        if !pixel.is_null() { DeleteObject(pixel); }
        if !shade.is_null() { DeleteDC(shade); }
    }
    let moved = |area| name_rect(frame, area);
    c.rounded(moved(NPC_RENAME_BOUNDS), FOCUS_EDGE, rgb(25, 36, 42), 7);
    c.label(c.heading, &name.title, moved(rect(394, 228, 786, 262)), INK, 0);
    c.label(c.small, &name.description, moved(rect(394, 265, 786, 300)), PALE, 0);
    c.label(c.small, if name.native_limit.is_some() { tr("输入内容", "Input") } else { tr("显示名称", "Display name") }, moved(rect(394, 305, 786, 330)), DIM, 0);
    c.rounded(moved(NPC_RENAME_INPUT), ICE, rgb(10, 22, 27), 6);
    let input = moved(rect(NPC_RENAME_INPUT.left + 10, NPC_RENAME_INPUT.top, NPC_RENAME_INPUT.right - 11, NPC_RENAME_INPUT.bottom));
    let available = input.right - input.left - 3;
    let start = name.draft.char_indices().map(|(i, _)| i)
        .find(|&i| c.width(c.body, &name.draft[i..]) <= available)
        .unwrap_or(name.draft.len());
    let shown = &name.draft[start..];
    c.label(c.body, shown, input, INK, 0);
    let cursor = (input.left + c.width(c.body, shown)).min(input.right - 2);
    c.fill(rect(cursor, input.top + 10, cursor + 1, input.bottom - 10), ICE);
    let limit = name.native_limit.unwrap_or(40);
    let hint = if frame.english { format!("Up to {limit} characters; Ctrl+V to paste") } else { format!("最多 {limit} 字，支持 Ctrl+V 粘贴中文") };
    if let Some(on)=frame.f4.as_ref().and_then(|f|f.wardrobe.as_ref()).and_then(|w|w.body_snapshot) {
        let r=moved(WARDROBE_BODY);
        c.rounded(r,if on {ICE}else{CONTROL_EDGE},BUTTON,5);
        c.label(c.medium,if on {tr("☑ 包含体型快照","☑ Include body snapshot")}else{tr("☐ 包含体型快照","☐ Include body snapshot")},rect(r.left+10,r.top,r.right-4,r.bottom),PALE,0);
    } else { c.label(c.tiny, if name.message.is_empty() { &hint } else { &name.message }, moved(rect(394, 377, 786, 406)), if name.message.is_empty() { DIM } else { rgb(255, 159, 130) }, 0); }
    draw_npc_button(c, moved(NPC_RENAME_CANCEL), tr("取消", "Cancel"), true, false, false, false);
    draw_npc_button(c, moved(NPC_RENAME_SAVE), if name.native_limit.is_some() { tr("确认", "Confirm") } else { tr("保存", "Save") }, true, true, false, false);
}

fn name_rect(frame: &Frame, area: RECT) -> RECT {
    let offset = (dimensions(frame).0 - WIDTH) / 2;
    rect(area.left + offset, area.top, area.right + offset, area.bottom)
}

fn draw_swap_picker(c: &Canvas, frame: &Frame, picker: &SwapPickerFrame) {
    let tr = |zh, en| if frame.english { en } else { zh };
    // SAFETY: 遮罩使用本帧 DC；所有临时 GDI 对象均在恢复后释放。
    unsafe {
        let shade = CreateCompatibleDC(c.dc);
        let pixel = CreateCompatibleBitmap(c.dc, 1, 1);
        if !shade.is_null() && !pixel.is_null() {
            let old = SelectObject(shade, pixel);
            fill(shade, rect(0, 0, 1, 1), rgb(5, 11, 21));
            AlphaBlend(c.dc, 1, 1, WIDTH - 2, 698, shade, 0, 0, 1, 1, BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 175, AlphaFormat: 0 });
            SelectObject(shade, old);
        }
        if !pixel.is_null() { DeleteObject(pixel); }
        if !shade.is_null() { DeleteDC(shade); }
    }
    c.rounded(SWAP_PICKER, rgb(82, 113, 140), rgb(18, 32, 53), 20);
    let actor = if picker.lead == 0 { tr("露西亚", "Lucia") } else { tr("杰森", "Jason") };
    c.label(c.heading, &format!("{actor} · {}", tr("选择外观模型", "Choose appearance model")), rect(397, 131, 783, 168), INK, 0);
    c.label(c.small, tr("搜索角色", "Search characters"), rect(397, 168, 783, 192), PALE, 0);
    c.rounded(SWAP_QUERY, ICE, rgb(12, 23, 41), 10);
    c.loupe(411, 213, 11, DIM);
    let input = rect(431, 200, 742, 238);
    let prompt = picker.query.is_empty();
    let shown = if prompt { tr("搜索模型名称或代号", "Search by name or ID") } else { picker.query.as_str() };
    c.label(c.body, shown, input, if prompt { DIM } else { INK }, 0);
    if !prompt { c.label(c.body, "×", SWAP_CLEAR, PALE, DT_CENTER); }
    c.label(c.small, tr("模型列表", "Model list"), rect(397, 250, 783, 276), DIM, 0);
    c.label(c.small, &format!("{} {}", picker.count, tr("项", "models")), rect(397, 250, 783, 276), DIM, DT_RIGHT);
    c.rounded(rect(397, 278, 783, 483), CONTROL_EDGE, BODY, 8);
    for (i, (name, id, selected)) in picker.rows.iter().enumerate() {
        let bounds = swap_picker_row(i);
        c.rounded(rect(bounds.left+3, bounds.top+2, bounds.right-4, bounds.bottom), if *selected { ICE } else { BODY }, if *selected { ACTIVE } else { BODY }, 5);
        c.label(c.body, name, rect(bounds.left + 10, bounds.top, bounds.right - 142, bounds.bottom), INK, 0);
        c.label(c.tiny, id, rect(bounds.right - 138, bounds.top, bounds.right - 10, bounds.bottom), DIM, DT_RIGHT);
    }
    if picker.rows.is_empty() { c.label(c.body, tr("没有匹配的模型", "No matching models"), rect(397, 278, 783, 320), DIM, DT_CENTER); }
    if picker.count > 7 {
        let track = 203;
        let height = (track * 7 / picker.count as i32).max(16);
        let top = 278 + (track - height) * picker.top as i32 / (picker.count as i32 - 7).max(1);
        c.fill(rect(787, 278, 790, 481), EDGE);
        c.fill(rect(787, top, 790, top + height), ICE);
    }
    c.label(c.small, tr("外观模型属于主角预设；已收藏 NPC 仍通过附身与克隆管理。", "NPC favorites remain in the entity control and clone workflow."), rect(397, 495, 783, 523), PALE, 0);
    draw_npc_button(c, SWAP_CANCEL, tr("取消", "Cancel"), true, false, false, false);
    draw_npc_button(c, SWAP_APPLY, tr("应用外观", "Apply model"), picker.selected.is_some(), true, false, false);
}

fn draw_row(
    c: &Canvas,
    frame: &Frame,
    state: &F4Frame,
    index: usize,
    row: &Row,
    switches: &[(String, u8)],
    level: u8,
) {
    let active = frame.first + index == frame.picked;
    let tr = |cn, en| if frame.english { en } else { cn };
    let fade = |col| mix(BODY, col, level);
    let controls = frame.controls.get(index).copied().unwrap_or_default();
    let key = frame.row_keys.get(index).and_then(Option::as_deref);
    let area = row_bounds(state, index);
    let layout = RowLayout::new(area, row, controls, key);
    let y = layout.center;
    if !active {
        c.fill(
            rect(area.left + 12, area.bottom - 1, area.right - 12, area.bottom),
            fade(EDGE),
        );
    }
    let ink = fade(if active {
        rgb(244, 254, 255)
    } else if row.enabled {
        INK
    } else {
        DIM
    });
    let status = fade(if active { ACTIVE } else { PALE });
    let label_left = area.left + 12;
    let label_end = layout.key.left - 10;
    let font = if active { c.bold } else { c.body };
    let tag = if state.wardrobe.is_some() { "" } else { state.tags.get(index).map_or("", String::as_str) };
    let tag_width = c.width(c.small, tag).min((label_end - label_left) * 2 / 5);
    let tag_left = (label_left + c.width(font, &row.name) + 12).min(label_end - tag_width);
    let end = if tag.is_empty() {
        label_end
    } else {
        tag_left - 9
    };
    c.label(
        font,
        &row.name,
        rect(label_left, area.top, end, area.bottom),
        ink,
        0,
    );
    if !tag.is_empty() {
        c.label(
            c.small,
            tag,
            rect(tag_left, area.top, label_end, area.bottom),
            fade(if active { rgb(180, 203, 210) } else { DIM }),
            0,
        );
    }
    if let Some(chord) = key {
        c.keycap(
            chord,
            layout.key,
            fade(if active { ACTIVE } else { ICE }),
            active,
            level,
        );
    }
    let pinned = state.pinned.get(index).copied().unwrap_or(false);
    if !state.appearance_preview || state.native_favoriteable.get(index).copied().unwrap_or(false) {
    c.star(
        (layout.star.left + layout.star.right) / 2,
        y,
        16,
        fade(if pinned {
            GOLD
        } else if active {
            ACTIVE
        } else {
            rgb(132, 152, 163)
        }),
        pinned,
    );
    }
    let edge = fade(if active {
        FOCUS_EDGE
    } else {
        CONTROL_EDGE
    });
    let button = fade(if active {
        rgb(35, 55, 61)
    } else {
        BUTTON
    });
    let pill = |label: &str| {
        let end = layout.slot.right;
        let width = (c.width(c.medium, label) + 23).clamp(52, end - layout.slot.left);
        let pill = rect(end - width, y - 14, end, y + 15);
        c.rounded(pill, edge, button, 6);
        c.label(
            if active { c.medium_bold } else { c.medium },
            label,
            pill,
            status,
            DT_CENTER,
        );
    };
    let hidden = state.hidden.get(index).copied().unwrap_or(false);
    let unavailable = !row.enabled && matches!(row.value.as_str(), "尚未开放" | "Unavailable");
    if hidden && !unavailable && state.search.is_none() && frame.tab == Some(SETTINGS_AREA) {
        pill(tr("恢复", "Restore"));
    } else if !row.enabled || controls == Control::Info {
        c.label(c.small, &row.value, layout.slot, status, DT_RIGHT);
    } else {
        match controls {
            Control::Switch(on) | Control::SwitchWithStatus(on) => {
                let end = layout.slot.right;
                let switch = rect(end - 39, y - 10, end, y + 10);
                let track = (rgb(69, 85, 92), rgb(108, 215, 185));
                let knob = rgb(13, 37, 41);
                let t = switches
                    .get(index)
                    .filter(|(name, _)| name == &row.name)
                    .map_or(if on { 255 } else { 0 }, |(_, p)| {
                        (u16::from(*p) * 255 / 248).min(255) as u8
                    });
                let track = fade(mix(track.0, track.1, t));
                let knob = fade(mix(rgb(241, 248, 255), knob, t));
                c.rounded(switch, fade(mix(CONTROL_EDGE, rgb(142, 240, 216), t)), track, 20);
                let px = switch.left + 3 + (19 * i32::from(t) + 127) / 255;
                c.rounded(rect(px, y - 7, px + 14, y + 7), knob, knob, 14);
                let label =
                    if matches!(controls, Control::SwitchWithStatus(_)) && !row.value.is_empty() {
                        row.value.as_str()
                    } else if on {
                        tr("开启", "On")
                    } else {
                        tr("关闭", "Off")
                    };
                c.label(
                    c.medium,
                    label,
                    rect(
                        layout.slot.left,
                        layout.slot.top,
                        switch.left - 10,
                        layout.slot.bottom,
                    ),
                    if on {
                        fade(rgb(141, 232, 200))
                    } else {
                        status
                    },
                    DT_RIGHT,
                );
            }
            Control::Value(value, count) => {
                for next in [false, true] {
                    let r = layout.adjust(next);
                    c.rounded(r, edge, button, 6);
                    c.chevron(r, next, status);
                }
                let mut start = layout.slot.left + 34;
                if count > 3 {
                    let limit = if count == 28 { 24 } else { count - 1 };
                    let x = start + 8;
                    let fill = x + (value.min(limit) * 76 / limit) as i32;
                    let y = layout.center;
                    c.fill(
                        rect(x, y - 2, x + 76, y + 2),
                        fade(if active {
                            rgb(100, 172, 190)
                        } else {
                            CONTROL_EDGE
                        }),
                    );
                    let ink = fade(ICE);
                    if fill > x {
                        c.fill(rect(x, y - 2, fill, y + 2), ink);
                    }
                    c.rounded(rect(fill - 2, y - 5, fill + 2, y + 5), ink, ink, 4);
                    start += 94;
                }
                c.label(
                    c.medium,
                    &row.value,
                    rect(
                        start,
                        layout.slot.top,
                        layout.slot.right - 34,
                        layout.slot.bottom,
                    ),
                    status,
                    DT_CENTER,
                );
            }
            Control::Sub => {
                let end = layout.slot.right;
                let label = row.value.trim_end_matches('›').trim();
                let label = if label.is_empty() {
                    tr("进入", "Open")
                } else {
                    label
                };
                c.chevron(
                    rect(end - 16, layout.slot.top, end, layout.slot.bottom),
                    true,
                    status,
                );
                c.label(
                    c.medium,
                    label,
                    rect(
                        layout.slot.left,
                        layout.slot.top,
                        end - 24,
                        layout.slot.bottom,
                    ),
                    status,
                    DT_RIGHT,
                );
            }
            Control::Stop => pill(tr("停止", "Stop")),
            Control::Run if frame.catalog.as_ref().is_some_and(|cat| cat.back) => {
                pill(tr("发放", "Give"))
            }
            Control::Run => pill(if row.value.is_empty() {
                tr("执行", "Run")
            } else {
                &row.value
            }),
            Control::Info => {}
        }
    }
}

// 选项、滑轨和按钮的命中区域与绘制共用同一套逻辑坐标。
struct Dial {
    len: usize,
    cols: usize,
    regular: usize,
    top: i32,
    bottom: i32,
}
impl Dial {
    fn new(len: usize) -> Self {
        let (regular, cols) = match len {
            28 => (25, 5),
            6 | 14 => (len, 3),
            _ => (len, 4),
        };
        let height = 284 + regular.div_ceil(cols) as i32 * 39 + if len == 28 { 67 } else { 0 };
        Self {
            len,
            cols,
            regular,
            top: 350 - height / 2,
            bottom: 350 + height / 2,
        }
    }
    fn track(&self) -> RECT {
        rect(362, self.top + 137, 818, self.top + 161)
    }
    fn cell(&self, i: usize) -> RECT {
        let (row, col) = if i >= self.regular {
            (5, i - self.regular + 1)
        } else {
            (i / self.cols, i % self.cols)
        };
        let y = self.top + 175 + (row as i32) * 39 + if i >= self.regular { 28 } else { 0 };
        let start = |c| 362 + ((463 * c) / self.cols) as i32;
        rect(start(col), y, start(col + 1) - 7, y + 32)
    }
    fn button(&self, i: usize) -> RECT {
        let (x, right) = [(552, 632), (642, 735), (745, 818)][i];
        rect(x, self.bottom - 64, right, self.bottom - 26)
    }
    fn actions(&self) -> [Target; 3] {
        [
            Target::Back,
            Target::Option(self.len + 1),
            Target::Option(self.len),
        ]
    }
}
pub(super) fn dial_target(len: usize, x: i32, y: i32) -> Option<Target> {
    let d = Dial::new(len);
    for (i, target) in d.actions().into_iter().enumerate() {
        if inside_rect(d.button(i), x, y) {
            return Some(target);
        }
    }
    if inside_rect(d.track(), x, y) {
        return Some(Target::Option(
            ((x - 370).clamp(0, 440) as usize * (d.regular - 1) + 220) / 440,
        ));
    }
    (0..len)
        .find(|&i| inside_rect(d.cell(i), x, y))
        .map(Target::Option)
}

pub(super) fn draw_dial(dc: HDC, frame: &Frame, index: usize, values: &[String]) {
    let c = Canvas::new(dc);
    let d = Dial::new(values.len());
    let tr = |cn, en| if frame.english { en } else { cn };
    let top = d.top;
    let card = rect(336, top, 844, d.bottom);
    c.rounded(card, rgb(82, 121, 148), BODY, 26);
    c.gradient(
        rect(337, top + 1, 843, d.bottom - 1),
        rgb(23, 43, 68),
        rgb(16, 30, 50),
        24,
    );
    let title = frame
        .picked
        .checked_sub(frame.first)
        .and_then(|i| frame.rows.get(i))
        .map_or(tr("选择数值", "Select value"), |r| r.name.as_str());
    c.label(c.bold, title, rect(362, top + 20, 818, top + 60), INK, 0);
    c.gradient(
        rect(362, top + 69, 818, top + 123),
        rgb(33, 73, 97),
        rgb(24, 51, 74),
        16,
    );
    for dy in [88, 96, 104] {
        let mut wave = [POINT { x: 0, y: 0 }; 29];
        for (i, p) in wave.iter_mut().enumerate() {
            p.x = 380 + i as i32;
            p.y = top + dy + [0, -1, -2, -2, -2, -1, 0, 1, 2, 2, 2, 1][i % 12];
        }
        c.points(&wave, ICE, false);
    }
    let label = |i: usize| values[i].split(['（', '(']).next().unwrap_or("").trim();
    c.label(
        c.bold,
        label(index),
        rect(424, top + 69, 802, top + 123),
        ICE,
        DT_RIGHT,
    );
    let x = 370 + (index.min(d.regular - 1) * 440 / (d.regular - 1)) as i32;
    c.rounded(
        rect(362, top + 145, 818, top + 153),
        CONTROL_EDGE,
        CONTROL_EDGE,
        8,
    );
    c.rounded(rect(362, top + 145, x, top + 153), ICE, ICE, 8);
    c.rounded(rect(x - 8, top + 141, x + 8, top + 157), ICE, ICE, 16);
    if d.len == 28 {
        c.label(
            c.small,
            tr(
                "旧版高水位 · 可能看不见水面，仅本次使用",
                "Legacy water levels · surface may disappear · session only",
            ),
            rect(362, top + 370, 820, top + 397),
            GOLD,
            0,
        );
    }
    for i in 0..d.len {
        let (edge, bg, ink) = if index == i {
            (ICE, ICE, DARK)
        } else if i >= d.regular {
            (rgb(103, 98, 82), BUTTON, GOLD)
        } else {
            (CONTROL_EDGE, rgb(32, 55, 80), INK)
        };
        let cell = d.cell(i);
        c.rounded(cell, edge, bg, 10);
        let font = if index == i { c.medium_bold } else { c.medium };
        c.label(
            if c.width(font, label(i)) > cell.right - cell.left - 6 {
                c.small
            } else {
                font
            },
            label(i),
            cell,
            ink,
            DT_CENTER,
        );
    }
    let hint = match d.len {
        28 => tr(
            "相对正常海平面。下调每档 5 米，上调每档 0.5 米，0 米恢复正常。",
            "Steps of 5 m below sea level and 0.5 m above. 0 m resets.",
        ),
        14 => tr(
            "随天气变化，或指定蒲福 0 至 12 级海浪。",
            "Follow the weather or choose a Beaufort level from 0 to 12.",
        ),
        12 => tr(
            "选择无雨、固定雨强，或恢复跟随天气。",
            "Choose no rain, fixed intensity or follow the weather.",
        ),
        11 => tr(
            "设置最低风力，或恢复跟随天气。",
            "Set a minimum wind speed or follow the weather.",
        ),
        _ => tr(
            "开启轮换会解除天气锁定及剧情季节。",
            "Cycling releases the weather lock and story season.",
        ),
    };
    c.label(
        c.medium,
        hint,
        rect(362, d.bottom - 107, 822, d.bottom - 75),
        PALE,
        0,
    );
    for (i, text) in [
        tr("取消", "Cancel"),
        tr("恢复默认", "Default"),
        tr("应用", "Apply"),
    ]
    .iter()
    .enumerate()
    {
        let (edge, bg, ink) = if i == 2 {
            (ICE, ICE, DARK)
        } else {
            (CONTROL_EDGE, FOOT, INK)
        };
        c.rounded(d.button(i), edge, bg, 12);
        c.label(c.medium_bold, text, d.button(i), ink, DT_CENTER);
    }
}

fn draw_body_slider(c: &Canvas, frame: &Frame, body: &BodySliderFrame, level: u8, focus_top: Option<i32>) {
    let tr = |zh, en| if frame.english { en } else { zh };
    c.fill(rect(0, 0, APPEARANCE_WIDTH, 700), FOCUS_EDGE);
    c.gradient(rect(1, HEAD_H, APPEARANCE_WIDTH - 1, FOOT_TOP), BODY, rgb(15, 23, 28), 2);
    c.header_image();
    c.label(c.medium, tr("角色 / 体型调整", "Character / Body sliders"), rect(340, 15, 624, 55), PALE, DT_RIGHT);

    c.fill(rect(1, HEAD_H, APPEARANCE_WIDTH - 1, 121), rgb(23, 40, 48));
    c.fill(rect(1, 120, APPEARANCE_WIDTH - 1, 121), EDGE);
    let lead = if body.lead.is_empty() { tr("待读取", "Pending") } else { &body.lead };
    c.label(c.bold, &format!("{} · {}", tr("当前主角", "Current protagonist"), lead), rect(16, 73, 390, 118), INK, 0);
    let (state, state_color) = if !body.ready {
        (tr("暂不可调整", "Adjustment unavailable"), GOLD)
    } else if body.dirty {
        (tr("未保存 · 实时预览", "Unsaved · Live preview"), GOLD)
    } else {
        (tr("已保存", "Saved"), ICE)
    };
    c.label(c.medium, state, rect(390, 73, 624, 118), state_color, DT_RIGHT);
    for (i, name) in body.groups.iter().enumerate() {
        let area = body_group_area(i, body.groups.len());
        let active = i == body.group;
        c.rounded(area, if active { ICE } else { CONTROL_EDGE }, if active { FOCUS_LEFT } else { BUTTON }, 6);
        c.label(if active { c.medium_bold } else { c.medium }, name, area, if active { INK } else { PALE }, DT_CENTER);
    }
    c.fill(rect(16, 170, 624, 171), EDGE);

    if let Some(local) = body.selected.checked_sub(body.first).filter(|&i| i < BODY_SLIDER_CAPACITY && body.selected < body.rows.len()) {
        let row = body_row_area(local);
        let top = focus_top.unwrap_or(row.top).clamp(BODY_ROWS_TOP, BODY_ROWS_BOTTOM - BODY_ROW_HEIGHT);
        let area = rect(row.left, top, row.right, top + BODY_ROW_HEIGHT);
        c.rounded(area, mix(BODY, FOCUS_EDGE, level), mix(BODY, FOCUS_RIGHT, level), 6);
        c.gradient(rect(area.left + 1, area.top + 1, area.right - 1, area.bottom - 1), mix(BODY, FOCUS_LEFT, level), mix(BODY, FOCUS_RIGHT, level), 5);
    }
    for (i, row) in body.rows.iter().skip(body.first).take(BODY_SLIDER_CAPACITY).enumerate() {
        let area = body_row_area(i);
        let enabled = body.ready && row.enabled;
        let center = (area.top + area.bottom) / 2;
        let thumb = body_slider_pixel(row, row.value);
        let track = rect(BODY_SLIDER_LEFT, center - 3, BODY_SLIDER_RIGHT + 1, center + 4);
        c.fill(rect(area.left + 8, area.bottom - 1, area.right - 8, area.bottom), EDGE);
        c.label(c.medium_bold, &row.name, rect(28, area.top, BODY_SLIDER_LEFT - 20, area.bottom), if enabled { INK } else { DIM }, 0);
        c.rounded(track, EDGE, rgb(59, 79, 87), 6);
        if thumb > BODY_SLIDER_LEFT {
            c.rounded(rect(track.left, track.top, thumb + 1, track.bottom), if enabled { ICE } else { DIM }, if enabled { ICE } else { DIM }, 6);
        }
        if row.min < 0 && row.max > 0 {
            let zero = body_slider_pixel(row, 0);
            c.fill(rect(zero, center - 7, zero + 1, center + 8), PALE);
        }
        c.rounded(rect(thumb - 8, center - 8, thumb + 8, center + 8), if enabled { ICE } else { CONTROL_EDGE }, if enabled { ICE } else { DIM }, 16);
        let value = if row.value > 0 { format!("+{:.2}", row.value as f32 / 100.) } else { format!("{:.2}", row.value as f32 / 100.) };
        c.label(c.medium, &value, rect(BODY_SLIDER_RIGHT + 13, area.top, 541, area.bottom), if enabled { ICE } else { DIM }, DT_CENTER);
        draw_npc_button(c, body_reset_area(area), tr("重置", "Reset"), enabled, false, false, false);
    }
    let total = body.rows.len();
    if total > BODY_SLIDER_CAPACITY {
        let height = BODY_ROWS_BOTTOM - BODY_ROWS_TOP;
        let thumb = height * BODY_SLIDER_CAPACITY as i32 / total as i32;
        let at = BODY_ROWS_TOP + (height - thumb) * body.first.min(total - BODY_SLIDER_CAPACITY) as i32 / (total - BODY_SLIDER_CAPACITY) as i32;
        c.rounded(rect(620, BODY_ROWS_TOP, 624, BODY_ROWS_BOTTOM), EDGE, EDGE, 4);
        c.rounded(rect(620, at, 624, at + thumb), ICE, ICE, 4);
    }
    if body.rows.is_empty() {
        c.label(c.body, tr("当前部位暂无可调整通道", "No sliders available for this group"), rect(16, 324, 624, 370), DIM, DT_CENTER);
    }
    c.fill(rect(16, 566, 624, 567), EDGE);
    c.label(c.small, &body.status, rect(20, 568, 624, 594), if body.ready { PALE } else { GOLD }, 0);
    c.fill(rect(1, 596, APPEARANCE_WIDTH - 1, FOOT_TOP), rgb(19, 35, 42));
    draw_npc_button(c, BODY_RESET_ALL, tr("全部恢复默认", "Reset all"), body.ready, false, false, true);
    draw_npc_button(c, BODY_CANCEL, tr("取消修改", "Cancel"), true, false, false, false);
    draw_npc_button(c, BODY_APPLY, tr("保存并应用", "Save & apply"), body.ready, true, false, false);
    c.fill(rect(1, FOOT_TOP, APPEARANCE_WIDTH - 1, 699), FOOT);
    c.fill(rect(1, FOOT_TOP, APPEARANCE_WIDTH - 1, FOOT_TOP + 1), EDGE);
    c.key_button("Home", tr("关闭", "Close"), PREVIEW_CLOSE, true, rgb(10, 20, 25));
    c.label(c.small, tr("Q / E 部位　↑ ↓ 选择　← → 调整　Shift 加速", "Q / E Group   ↑ ↓ Select   ← → Adjust   Shift Fast"), rect(16, 658, PREVIEW_CLOSE.left - 8, 676), PALE, 0);
    c.label(c.small, tr("Enter 保存并应用　Esc 取消", "Enter Save & apply   Esc Cancel"), rect(16, 676, PREVIEW_CLOSE.left - 8, 695), PALE, 0);
}

fn draw_appearance_preview(c: &Canvas, frame: &Frame, state: &F4Frame, switches: &[(String, u8)], level: u8, focus_top: Option<i32>) {
    if let Some(w) = &state.wardrobe {
        draw_wardrobe(c, frame, state, w, switches, level, focus_top);
        return;
    }
    let tr = |zh, en| if frame.english { en } else { zh };
    let right = APPEARANCE_WIDTH - 16;
    c.fill(rect(0, 0, APPEARANCE_WIDTH, 700), FOCUS_EDGE);
    c.gradient(rect(1, HEAD_H, APPEARANCE_WIDTH - 1, FOOT_TOP), BODY, rgb(15, 23, 28), 2);
    c.header_image();
    c.rounded(PREVIEW_SEARCH, if state.search.is_some() { GOLD } else { CONTROL_EDGE }, rgb(10, 20, 25), 6);
    c.loupe(PREVIEW_SEARCH.left + 15, 29, 11, PALE);
    c.label(c.medium, state.search.as_deref().filter(|s| !s.is_empty()).unwrap_or(tr("搜索当前目录", "Search this catalog")),
        rect(PREVIEW_SEARCH.left + 38, PREVIEW_SEARCH.top, PREVIEW_SEARCH.right - 56, PREVIEW_SEARCH.bottom), INK, 0);
    c.keycap("Ctrl F", rect(PREVIEW_SEARCH.right - 51, 23, PREVIEW_SEARCH.right - 9, 46), INK, false, 255);
    c.rounded(PREVIEW_BACK, CONTROL_EDGE, BUTTON, 6);
    c.label(c.medium, tr("返回", "Back"), PREVIEW_BACK, INK, DT_CENTER);
    c.label(c.bold, &frame.title, rect(PREVIEW_BACK.right + 12, 72, right - 5, 126), INK, 0);
    c.fill(rect(16, 128, right, 129), EDGE);
    if !state.receipt.is_empty() {
        let status = rect(16, ROW_START, right, ROW_START + 42);
        c.rounded(status, CONTROL_EDGE, rgb(25, 39, 45), 6);
        c.label(c.small, &state.receipt, rect(status.left + 10, status.top, status.right - 8, status.bottom), ICE, 0);
    }
    let visible = visible_rows(state);
    if let Some((_, target)) = focus_target(frame, state) {
        let area = row_bounds(state, 0);
        let top = focus_top.unwrap_or(target).clamp(area.top, area.top + ROW * visible.saturating_sub(1) as i32);
        c.rounded(rect(area.left, top, area.right, top + ROW), mix(BODY, FOCUS_EDGE, level), mix(BODY, FOCUS_RIGHT, level), 5);
        c.gradient(rect(area.left + 1, top + 1, area.right - 1, top + ROW - 1), mix(BODY, FOCUS_LEFT, level), mix(BODY, FOCUS_RIGHT, level), 4);
        c.fill(rect(area.left, top + 3, area.left + 2, top + ROW - 3), mix(BODY, ICE, level));
    }
    for (i, row) in frame.rows.iter().take(visible).enumerate() {
        draw_row(c, frame, state, i, row, switches, level);
    }
    let total = frame.total.max(frame.rows.len());
    if total > visible {
        let y = row_start(state);
        let thumb = (ROW * visible as i32 * visible as i32 / total as i32).max(12);
        let at = y + (ROW * visible as i32 - thumb) * frame.first.min(total - visible) as i32 / (total - visible) as i32;
        c.rounded(rect(right - 4, y, right, y + ROW * visible as i32), EDGE, EDGE, 4);
        c.rounded(rect(right - 4, at, right, at + thumb), ICE, ICE, 4);
    }
    if frame.rows.is_empty() {
        let (label, action) = state.empty.as_ref().map(|(a, b)| (a.as_str(), b.as_str())).unwrap_or((tr("暂无匹配项目", "No matching entries"), tr("返回", "Back")));
        c.label(c.body, label, rect(25, 334, right - 9, 375), PALE, DT_CENTER);
        c.rounded(PREVIEW_EMPTY, CONTROL_EDGE, BUTTON, 7);
        c.label(c.medium, action, PREVIEW_EMPTY, INK, DT_CENTER);
    }
    c.fill(rect(16, INFO_TOP, right, INFO_TOP + 1), EDGE);
    let current = frame.picked.checked_sub(frame.first).and_then(|i| frame.rows.get(i));
    c.label(c.bold, current.map_or("", |row| row.name.as_str()), rect(26, 582, right - 8, 608), INK, 0);
    // SAFETY: 描述使用当前绘图目标，限定在底部两行内。
    unsafe { text(c.dc, c.medium, &frame.detail.replace('\n', " · "), rect(26, 610, right - 8, 651), PALE, DT_WORDBREAK | DT_END_ELLIPSIS) };
    c.fill(rect(1, FOOT_TOP, APPEARANCE_WIDTH - 1, 699), FOOT);
    c.fill(rect(1, FOOT_TOP, APPEARANCE_WIDTH - 1, FOOT_TOP + 1), EDGE);
    c.key_button("Home", tr("关闭", "Close"), PREVIEW_CLOSE, true, rgb(10, 20, 25));
    c.label(c.small, tr("↑ ↓ 选择  ·  ← → 调整  ·  Enter 确认  ·  Esc 返回", "↑ ↓ Select  ·  ← → Adjust  ·  Enter Confirm  ·  Esc Back"),
        rect(20, FOOT_TOP, PREVIEW_CLOSE.left - 7, 699), PALE, 0);
    if let Some(name) = &state.appearance_name { draw_name_modal(c, frame, name); }
}

fn draw_wardrobe(c: &Canvas, frame: &Frame, state: &F4Frame, w: &crate::overlay::WardrobeFrame, switches: &[(String,u8)], level: u8, focus_top: Option<i32>) {
    let tr = |zh, en| if frame.english { en } else { zh };
    c.fill(rect(0,0,640,820), FOCUS_EDGE);
    c.gradient(rect(1,HEAD_H,639,819), BODY, rgb(15,23,28), 2);
    c.header_image();
    c.rounded(PREVIEW_SEARCH, CONTROL_EDGE, rgb(10,20,25),6);
    c.loupe(PREVIEW_SEARCH.left+15,29,11,PALE);
    c.label(c.medium, state.search.as_deref().filter(|s|!s.is_empty()).unwrap_or(tr("搜索名称或代号","Search name or ID")),rect(385,16,618,54),INK,0);
    // 返回按钮与主栏目在预览宽度内固定，列表换页不会移动操作区域。
    let back = WARDROBE_BACK;
    c.rounded(back,CONTROL_EDGE,BUTTON,6);
    c.label(c.medium,tr("返回","Back"),back,INK,DT_CENTER);
    c.label(c.bold,&frame.title,rect(107,73,624,104),INK,0);
    for (i,label) in [tr("服饰","Clothes"),tr("发型","Hair"),tr("妆容","Makeup"),tr("预设","Presets")].into_iter().enumerate() {
        let r=wardrobe_tab(i);
        c.rounded(r,if w.tab==i {ICE} else {CONTROL_EDGE},if w.tab==i {FOCUS_LEFT} else {BUTTON},6);
        c.label(c.bold,label,r,if w.tab==i {ICE} else {PALE},DT_CENTER);
    }
    let actor=if w.actor.is_empty(){tr("当前角色 · 等待读取","Current character · Reading").to_string()}else{format!("{} · {}",tr("当前角色","Character"),w.actor)};
    c.label(c.medium,&actor,rect(17,156,312,199),PALE,0);
    if w.filters {
        for (i,label) in [tr("全部","All"),tr("已穿","Worn"),tr("收藏","Saved")].into_iter().enumerate() {
            let r=wardrobe_filter(i);
            c.rounded(r,if w.filter==i {ICE} else {CONTROL_EDGE},if w.filter==i {FOCUS_LEFT} else {BUTTON},5);
            c.label(c.small,label,r,if w.filter==i {ICE} else {PALE},DT_CENTER);
        }
    }
    if w.categories.is_empty() {
        c.label(c.small,tr("外观目录","Appearance catalog"),rect(17,204,350,229),DIM,0);
        c.label(c.small,&format!("{} / {}",frame.first.saturating_add(frame.rows.len()),frame.total),rect(420,204,624,229),DIM,DT_RIGHT);
    } else {
        for (i,(name,active)) in w.categories.iter().enumerate() {
            let r=wardrobe_category(i,w.categories.len()); c.rounded(r,if *active {ICE}else{CONTROL_EDGE},if *active {FOCUS_LEFT}else{BUTTON},4);
            c.label(c.tiny,name,r,if *active {ICE}else{PALE},DT_CENTER);
        }
    }
    c.fill(rect(16,229,624,230),EDGE);
    let visible=visible_rows(state);
    if let Some((_,target))=focus_target(frame,state) {
        let r=row_bounds(state,0); let top=focus_top.unwrap_or(target).clamp(r.top,r.top+ROW*visible.saturating_sub(1) as i32);
        c.rounded(rect(r.left,top,r.right,top+ROW),mix(BODY,FOCUS_EDGE,level),mix(BODY,FOCUS_RIGHT,level),5);
        c.gradient(rect(r.left+1,top+1,r.right-1,top+ROW-1),mix(BODY,FOCUS_LEFT,level),mix(BODY,FOCUS_RIGHT,level),4);
    }
    for (i,row) in frame.rows.iter().take(visible).enumerate() { draw_row(c,frame,state,i,row,switches,level); }
    if frame.total>visible {
        let h=350; let thumb=(h*visible as i32/frame.total as i32).max(12); let at=230+(h-thumb)*frame.first.min(frame.total-visible) as i32/(frame.total-visible) as i32;
        c.rounded(rect(626,230,630,580),EDGE,EDGE,4); c.rounded(rect(626,at,630,at+thumb),ICE,ICE,4);
    }
    if frame.rows.is_empty() {
        c.label(c.body,tr("暂无匹配项目","No matching items"),rect(24,334,616,375),PALE,DT_CENTER);
        c.rounded(PREVIEW_EMPTY,CONTROL_EDGE,BUTTON,7); c.label(c.medium,tr("返回","Back"),PREVIEW_EMPTY,INK,DT_CENTER);
    }
    c.fill(rect(16,585,624,586),EDGE);
    let current=frame.picked.checked_sub(frame.first).and_then(|i| frame.rows.get(i));
    c.label(c.bold,current.map_or("",|row|row.name.as_str()),rect(22,594,624,620),INK,0);
    let detail_right=if w.preset_id.is_some(){476}else{624};
    unsafe { text(c.dc,c.medium,&frame.detail.replace('\n'," · "),rect(22,622,detail_right,685),PALE,DT_WORDBREAK|DT_END_ELLIPSIS) };
    if w.preset_id.is_some() { draw_npc_button(c,WARDROBE_BIND,tr("设置快捷键","Set shortcut"),true,false,false,false); }
    c.fill(rect(16,695,624,696),EDGE);
    c.label(c.small,&state.receipt,rect(20,700,624,728),ICE,0);
    draw_npc_button(c,WARDROBE_CANCEL,tr("取消试穿","Cancel preview"),w.can_cancel,false,false,false);
    draw_npc_button(c,WARDROBE_KEEP,tr("确认本轮外观","Keep appearance"),w.can_keep,true,false,false);
    draw_npc_button(c,WARDROBE_SAVE,tr("保存外观预设","Save preset"),w.can_save,false,false,false);
    c.fill(rect(1,779,639,819),FOOT);
    c.key_button("Home",tr("关闭","Close"),WARDROBE_CLOSE,true,rgb(10,20,25));
    c.label(c.small,tr("Q/E 分类 · ↑↓ 选择  ·  ←→ 款式  ·  Esc 返回","Q/E Tabs · ↑↓ Select · ←→ Variant · Esc Back"),rect(16,782,520,815),PALE,0);
    if let Some(name)=&state.appearance_name { draw_name_modal(c,frame,name); }
}

pub(super) fn draw(dc: HDC, frame: &Frame, state: &F4Frame, switches: &[(String, u8)], level: u8, focus_top: Option<i32>) {
    let c = Canvas::new(dc);
    if let Some(body) = &state.body_slider {
        draw_body_slider(&c, frame, body, level, focus_top);
        return;
    }
    if state.appearance_preview {
        draw_appearance_preview(&c, frame, state, switches, level, focus_top);
        return;
    }
    let tr = |cn, en| if frame.english { en } else { cn };
    c.fill(rect(0, 0, WIDTH, 700), rgb(75, 98, 104));
    c.gradient(
        rect(1, HEAD_H, WIDTH - 1, FOOT_TOP),
        BODY,
        rgb(15, 23, 28),
        2,
    );
    c.fill(rect(1, HEAD_H, NAV_EDGE, FOOT_TOP), NAV);
    c.fill(rect(NAV_EDGE - 1, HEAD_H, NAV_EDGE, FOOT_TOP), EDGE);
    c.fill(rect(1, FOOT_TOP, WIDTH - 1, 699), FOOT);
    c.fill(rect(1, FOOT_TOP, WIDTH - 1, FOOT_TOP + 1), EDGE);
    c.header_image();
    let searching =
        state.search.is_some() || frame.catalog.as_ref().is_some_and(|cat| cat.searching);
    if state.npc.is_none() {
    c.rounded(
        SEARCH,
        if searching { GOLD } else { CONTROL_EDGE },
        rgb(10, 20, 25),
        6,
    );
    c.loupe(SEARCH.left + 15, 29, 11, PALE);
    let query = state
        .search
        .as_deref()
        .or_else(|| frame.catalog.as_ref().map(|cat| cat.query.as_str()))
        .filter(|s| !s.is_empty());
    let search_end = if searching {
        SEARCH.right - 11
    } else {
        SEARCH.right - 53
    };
    c.label(
        c.medium,
        query.unwrap_or(if frame.catalog.is_some() {
            if frame.catalog.as_ref().is_some_and(|cat| cat.back) {
                tr("搜索发放编号或组合内容", "Search grant IDs or contents")
            } else {
                tr("搜索中文名或型号", "Search names or model codes")
            }
        } else {
            tr(
                "搜索功能、车型或快捷键",
                "Search actions, models or shortcuts",
            )
        }),
        rect(SEARCH.left + 38, SEARCH.top, search_end, SEARCH.bottom),
        if query.is_some() { INK } else { DIM },
        0,
    );
    if !searching {
        let right = SEARCH.right - 13;
        let width = (c.width(c.key, "Ctrl F") + 6).max(38);
        c.keycap(
            "Ctrl F",
            rect(right - width, 23, right, 46),
            INK,
            false,
            255,
        );
    }
    }
    for (i, (label, &id)) in frame.tabs.iter().zip(sidebar_areas(frame)).enumerate() {
        let area = category_area(frame, i);
        let y = (area.top + area.bottom) / 2;
        let active = frame.tab == Some(id) && (frame.catalog.is_some() || state.npc.is_some() || !searching);
        if active {
            c.rounded(area, FOCUS_EDGE, FOCUS_RIGHT, 6);
            c.gradient(
                rect(area.left + 1, area.top + 1, area.right - 1, area.bottom - 1),
                rgb(34, 59, 66),
                rgb(21, 33, 39),
                5,
            );
            c.fill(rect(area.left, y - 14, area.left + 2, y + 15), ICE);
        }
        c.icon(
            sidebar_icon(id),
            rect(32, y - 10, 53, y + 11),
            if active { ICE } else { rgb(165, 181, 192) },
        );
        c.label(
            if active { c.bold } else { c.body },
            label,
            rect(68, area.top, area.right - 7, area.bottom),
            if active {
                rgb(216, 250, 255)
            } else {
                PALE
            },
            0,
        );
    }
    if let Some(npc) = &state.npc {
        draw_npc_history(&c, frame, npc);
        return;
    }
    if let Some(cat) = &frame.catalog {
        draw_catalog(&c, frame, state, cat);
        draw_footer(&c, frame);
        return;
    }
    c.fill(rect(LEFT, 128, RIGHT, 129), EDGE);
    if state.subpage || searching {
        c.rounded(BACK, CONTROL_EDGE, BUTTON, 6);
        c.points(
            &[
                POINT { x: 251, y: 98 },
                POINT { x: 237, y: 98 },
                POINT { x: 242, y: 93 },
            ],
            PALE,
            false,
        );
        c.points(
            &[POINT { x: 237, y: 98 }, POINT { x: 242, y: 103 }],
            PALE,
            false,
        );
        c.label(
            c.medium,
            tr("返回", "Back"),
            rect(257, BACK.top, BACK.right - 5, BACK.bottom),
            INK,
            0,
        );
        let heading = if searching && frame.catalog.is_none() {
            if state.native_search { tr("当前目录搜索", "Search current directory") } else { tr("全局搜索", "Global search") }
        } else {
            &frame.title
        };
        c.label(
            c.bold,
            heading,
            rect(
                BACK.right + 12,
                70,
                if frame.catalog.is_some() {
                    837
                } else {
                    RIGHT - 200
                },
                128,
            ),
            INK,
            0,
        );
    } else {
        for (i, (label, area)) in groups(state).enumerate() {
            if i == state.group {
                c.fill(area, rgb(25, 37, 43));
                c.fill(rect(area.left + 10, area.bottom - 2, area.right - 10, area.bottom), ICE);
            }
            c.label(
                if i == state.group {
                    c.medium_bold
                } else {
                    c.medium
                },
                label,
                area,
                if i == state.group {
                    rgb(225, 249, 255)
                } else {
                    PALE
                },
                DT_CENTER,
            );
        }
    }
    let total = frame.total.max(frame.first + frame.rows.len());
    let count = if frame.english {
        format!("{total} items")
    } else {
        format!("{total} 项")
    };
    c.label(
        c.small,
        &count,
        rect(RIGHT - 187, 70, RIGHT - 8, 128),
        DIM,
        DT_RIGHT,
    );
    if !frame.balance.is_empty() {
        c.label(
            c.small,
            &frame.balance,
            rect(RIGHT - 330, 70, RIGHT - 83, 128),
            ICE,
            DT_RIGHT,
        );
    }
    if let Some(summary) = &state.police_summary {
        let bottom = ROW_START + state.summary_height() - 8;
        let area = rect(LEFT, ROW_START, ROW_RIGHT, bottom);
        c.rounded(area, CONTROL_EDGE, FOCUS_RIGHT, 6);
        c.gradient(rect(area.left + 1, area.top + 1, area.right - 1, area.bottom - 1), rgb(29, 46, 52), FOCUS_RIGHT, 5);
        c.fill(rect(area.left, area.top + 2, area.left + 2, area.bottom - 2), FOCUS_EDGE);
        c.label(c.bold, &summary.title, rect(LEFT + 16, ROW_START + 8, if state.native_summary { LEFT + 395 } else { ROW_RIGHT - 16 }, ROW_START + 37), INK, 0);
        if state.native_summary {
            c.label(c.small, &summary.detail, rect(LEFT + 400, ROW_START + 8, ROW_RIGHT - 16, ROW_START + 37), PALE, DT_RIGHT);
        }
        if !summary.metrics.is_empty() {
            let width = (ROW_RIGHT - LEFT - 32) / summary.metrics.len() as i32;
            for (i, (label, value)) in summary.metrics.iter().enumerate() {
                let left = LEFT + 16 + i as i32 * width;
                if i != 0 { c.fill(rect(left, ROW_START + 47, left + 1, ROW_START + 96), EDGE); }
                c.label(c.heading, value, rect(left + 5, ROW_START + 42, left + width - 5, ROW_START + 73), INK, DT_CENTER);
                c.label(c.small, label, rect(left + 5, ROW_START + 76, left + width - 5, ROW_START + 98), DIM, DT_CENTER);
            }
        }
        if !state.native_summary { c.label(c.small, &summary.detail, rect(LEFT + 16, bottom - 39, ROW_RIGHT - 16, bottom - 9), PALE, 0); }
    } else if !state.receipt.is_empty() {
        let report = rect(LEFT, ROW_START, ROW_RIGHT, ROW_START + 42);
        let report_color = ICE;
        c.rounded(report, CONTROL_EDGE, rgb(25, 39, 45), 6);
        c.fill(rect(report.left, report.top + 2, report.left + 2, report.bottom - 2), ICE);
        c.icon(4, rect(237, ROW_START + 11, 256, ROW_START + 30), report_color);
        c.label(
            c.medium,
            &state.receipt,
            rect(268, report.top, report.right - 13, report.bottom),
            report_color,
            0,
        );
    }
    let visible = visible_rows(state);
    if let Some((_, target)) = focus_target(frame, state) {
        let bottom = row_start(state) + ROW * (visible.saturating_sub(1) as i32);
        draw_focus(&c, focus_top.unwrap_or(target).clamp(row_start(state), bottom), level);
    }
    for (i, row) in frame.rows.iter().take(visible).enumerate() {
        draw_row(&c, frame, state, i, row, switches, level);
    }
    if total > visible {
        let y = row_start(state);
        let h = (ROW * visible as i32 * visible as i32 / total as i32).max(12);
        let space = ROW * visible as i32 - h;
        let at = y + space * frame.first.min(total - visible) as i32 / (total - visible) as i32;
        c.rounded(
            rect(ROW_RIGHT + 5, y, ROW_RIGHT + 10, y + ROW * visible as i32),
            EDGE,
            EDGE,
            6,
        );
        c.rounded(
            rect(ROW_RIGHT + 5, at, ROW_RIGHT + 10, at + h),
            rgb(97, 150, 176),
            rgb(97, 150, 176),
            6,
        );
    }
    if frame.rows.is_empty() {
        let (label, action) = if let Some((label, action)) = &state.empty {
            (label.as_str(), action.as_str())
        } else if frame.catalog.is_some() {
            (
                tr("没有匹配的型号或配置。", "No matching models or options."),
                tr("搜索", "Search"),
            )
        } else if searching {
            (
                tr(
                    "没有匹配的项目，试试中文名、车型代号或快捷键。",
                    "No matches. Try a name, model code or shortcut.",
                ),
                tr("清除搜索", "Clear search"),
            )
        } else if state.subpage || frame.tab != Some(0) {
            (
                tr(
                    "本组暂无可用功能，可在设置中管理隐藏项。",
                    "No available actions in this group.",
                ),
                tr("管理隐藏项", "Manage hidden items"),
            )
        } else {
            let label = match state.group {
                1 => tr("当前没有开启的功能。", "There are no enabled actions."),
                2 => tr(
                    "选中功能后按 K 设置快捷键。",
                    "Select an action and press K to set a shortcut.",
                ),
                _ => tr(
                    "点击功能右侧的星标，将它固定到这里。",
                    "Click the star beside an action to pin it here.",
                ),
            };
            (label, tr("浏览玩家功能", "Browse player actions"))
        };
        let x = (LEFT + ROW_RIGHT) / 2;
        if searching {
            c.loupe(x - 13, 300, 23, ICE);
        } else {
            c.star(x, 315, 29, ICE, false);
        }
        c.label(
            c.body,
            label,
            rect(LEFT + 15, 337, ROW_RIGHT - 15, 376),
            PALE,
            DT_CENTER,
        );
        c.rounded(EMPTY, CONTROL_EDGE, BUTTON, 14);
        c.label(c.medium, action, EMPTY, INK, DT_CENTER);
    }
    draw_info(&c, frame, state);
    if let Some(picker) = &state.swap_picker { draw_swap_picker(&c, frame, picker); }
    if let Some(name) = &state.appearance_name { draw_name_modal(&c, frame, name); }
}

fn draw_info(c: &Canvas, frame: &Frame, state: &F4Frame) {
    let tr = |cn, en| if frame.english { en } else { cn };
    c.fill(rect(LEFT, INFO_TOP, RIGHT, INFO_TOP + 1), EDGE);
    let (hide, bind) = keyboard_tools(frame);
    {
        let selected = frame
            .picked
            .checked_sub(frame.first)
            .filter(|&i| i < visible_rows(state));
        let row = selected.and_then(|i| frame.rows.get(i));
        let outside = row.is_none() && (frame.total > 0 || !frame.rows.is_empty());
        let title = row.map_or(
            if outside {
                tr("选中项在列表外", "Selection outside view")
            } else {
                ""
            },
            |r| &r.name,
        );
        c.label(
            c.bold,
            title,
            rect(LEFT + 12, 587, hide.left - 18, 613),
            INK,
            0,
        );
        let info = if outside {
            tr(
                "按 Enter 回到选中项，或点击可见行。",
                "Press Enter to show the selected row, or click a visible row.",
            )
        } else {
            &frame.detail
        };
        let mut detail = info.replace("\n\n", " · ").replace('\n', " · ");
        if !frame.persistence.is_empty() && row.is_some() && !detail.contains(&frame.persistence) {
            if !detail.is_empty() {
                detail.push_str(" · ");
            }
            detail.push_str(&frame.persistence);
        }
        let description = rect(LEFT + 12, 616, hide.left - 18, FOOT_TOP - 4);
        // SAFETY: 描述与其他文本使用同一个绘图目标，限制在两行高的绘制区域内。
        unsafe {
            text(
                c.dc,
                c.medium,
                &detail,
                description,
                PALE,
                DT_WORDBREAK | DT_END_ELLIPSIS,
            )
        };
        let hidden = selected
            .and_then(|i| state.hidden.get(i))
            .copied()
            .unwrap_or(false);
        c.key_button(
            "H",
            if hidden {
                tr("恢复", "Restore")
            } else {
                tr("归档", "Archive")
            },
            hide,
            state.hide_enabled,
            BUTTON,
        );
        let bound = frame
            .shortcut
            .as_ref()
            .is_some_and(|(_, binding)| binding.is_some());
        c.key_button(
            "K",
            if bound {
                tr("修改快捷键", "Edit shortcut")
            } else {
                tr("设置快捷键", "Set shortcut")
            },
            bind,
            frame.shortcut.is_some(),
            BUTTON,
        );
    }
    draw_footer(c, frame);
}

fn draw_footer(c: &Canvas, frame: &Frame) {
    let tr = |cn, en| if frame.english { en } else { cn };
    c.key_button("Home", tr("关闭", "Close"), CLOSE, true, rgb(10, 20, 25));
    let mut x = CLOSE.left - 12;
    for (keys, label) in [
        (&["Esc"][..], tr("返回", "Back")),
        (&["Enter"][..], tr("确认", "Confirm")),
        (&["←", "→"][..], tr("调整", "Adjust")),
        (&["↑", "↓"][..], tr("选择", "Select")),
        (&["Tab"][..], tr("分组", "Group")),
        (&["Q", "E"][..], tr("分类", "Category")),
    ] {
        if frame.catalog.is_some() && keys == ["←", "→"] {
            continue;
        }
        let w = c.width(c.small, label);
        c.label(
            c.small,
            label,
            rect(x - w, FOOT_TOP, x, 700),
            PALE,
            DT_RIGHT,
        );
        x -= w + 4;
        for key in keys.iter().rev() {
            let w = (c.width(c.key, key) + 10).max(23);
            c.keycap(key, rect(x - w, 664, x, 687), INK, false, 255);
            x -= w + 4;
        }
        x -= 11;
    }
    c.rounded(rect(26, 673, 32, 679), ICE, ICE, 6);
    let status = if frame.note.is_empty() {
        frame.catalog.as_ref().map_or(
            tr("点击星标固定常用功能", "Click a star to pin an action"),
            |cat| if cat.origin.is_empty() { tr("准备就绪", "Ready") } else { cat.origin.as_str() },
        )
    } else {
        &frame.note
    };
    c.label(c.small, status, rect(40, FOOT_TOP, x, 700), ICE, 0);
}

#[cfg(test)]
mod tests {
    #[test]
    fn body_sliders_share_bounds_quantization_and_painted_channel_ids() {
        use super::*;
        let mut frame = Frame { tab: Some(4), title: "体型调整".into(), f4: Some(F4Frame {
            body_slider: Some(BodySliderFrame {
                lead: "Lucia".into(), groups: ["胸部", "臀胯", "腰腹", "四肢", "躯干"].map(str::to_owned).to_vec(),
                ready: true, dirty: true, selected: 1, status: "调整将实时预览当前角色".into(),
                rows: ["胸部大小", "胸部高低", "胸部间距", "胸部聚拢", "胸部圆润度", "胸廓高度", "胸部厚度", "胸肌"].into_iter()
                    .enumerate().map(|(id, name)| BodySliderRow { id, name: name.into(), min: if id == 7 { 0 } else { -100 }, max: 100, value: if id == 1 { 45 } else { 0 }, enabled: true }).collect(),
                ..Default::default()
            }), ..Default::default()
        }), ..Default::default() };
        let state = frame.f4.as_ref().unwrap();
        let hit = |area: RECT| target(&frame, state, (area.left + area.right) / 2, (area.top + area.bottom) / 2);
        assert_eq!(dimensions(&frame), (640, 700));
        for i in 0..5 { assert_eq!(hit(body_group_area(i, 5)), Some(Target::BodyGroup(i))); }
        assert_eq!(hit(PREVIEW_CLOSE), Some(Target::Close));
        assert_eq!(hit(BODY_CANCEL), Some(Target::BodyCancel));
        assert_eq!(hit(BODY_RESET_ALL), Some(Target::BodyResetAll));
        assert_eq!(hit(BODY_APPLY), Some(Target::BodyApply));
        let y = (body_row_area(1).top + body_row_area(1).bottom) / 2;
        for (x, value) in [(BODY_SLIDER_LEFT, -100), (349, 0), (BODY_SLIDER_RIGHT, 100)] {
            assert_eq!(target(&frame, state, x, y), Some(Target::BodySliderValue(1, value)));
            assert_eq!(body_drag_start(state, x, y), Some(1));
        }
        assert_eq!(target(&frame, state, 36, y), Some(Target::BodySliderValue(1, 45)));
        assert_eq!(body_drag_start(state, 36, y), None);
        assert_eq!(hit(body_reset_area(body_row_area(1))), Some(Target::BodyReset(1)));
        for (min, max) in [(-100, 100), (-50, 50), (-50, 100), (0, 100)] {
            let row = BodySliderRow { min, max, ..Default::default() };
            for value in (min..=max).step_by(5) {
                assert_eq!(body_slider_value(&row, body_slider_pixel(&row, value)), value);
            }
            assert_eq!(body_slider_value(&row, -100), min);
            assert_eq!(body_slider_value(&row, 640), max);
        }
        let shots = std::env::var_os("MANDYMENU_SNAPSHOT_DIR").map(std::path::PathBuf::from);
        super::super::tests::draw_snapshot(&frame, shots.as_deref(), "v4-body-slider-lucia.bmp");
        let (wide_width, wide_height) = appearance_panel_size(5120, 1440);
        super::super::tests::draw_snapshot_at(&frame, shots.as_deref(), "v4-body-slider-lucia-32x9.bmp", wide_width, wide_height);

        let body = frame.f4.as_mut().unwrap().body_slider.as_mut().unwrap();
        body.lead = "Jason".into();
        body.group = 3;
        body.first = 2;
        body.selected = 3;
        body.status = "调整将实时预览当前角色".into();
        body.rows = ["大腿围", "小腿围", "上臂围", "前臂围", "大腿肌", "小腿肌", "上臂肌", "肱二头肌", "肱三头肌", "前臂肌"].into_iter()
            .enumerate().map(|(i, name)| BodySliderRow { id: i + 19, name: name.into(), min: if i < 4 { -100 } else { 0 }, max: 100, value: if i == 4 { 25 } else { 0 }, enabled: true }).collect();
        let state = frame.f4.as_ref().unwrap();
        assert_eq!(body_drag_start(state, 349, BODY_ROWS_TOP + 24), Some(21));
        assert_eq!(body_drag_start(state, 349, BODY_ROWS_BOTTOM - 24), Some(28));
        assert_eq!(body_drag_target(state, 19, 349), None);
        assert_eq!(body_drag_target(state, 28, 349), Some(Target::BodySliderValue(28, 50)));
        super::super::tests::draw_snapshot(&frame, shots.as_deref(), "v4-body-slider-jason-scroll.bmp");
        frame.f4.as_mut().unwrap().body_slider.as_mut().unwrap().ready = false;
        let state = frame.f4.as_ref().unwrap();
        assert_eq!(body_drag_start(state, 349, BODY_ROWS_TOP + 24), None);
        assert_eq!(target(&frame, state, 349, BODY_ROWS_TOP + 24), None);
        assert_eq!(target(&frame, state, BODY_APPLY.left + 5, BODY_APPLY.top + 5), None);
        assert_eq!(target(&frame, state, BODY_CANCEL.left + 5, BODY_CANCEL.top + 5), Some(Target::BodyCancel));
    }

    #[test]
    fn appearance_preview_uses_compact_drawn_hit_regions_and_modal() {
        use super::*;
        let mut frame = fixture();
        frame.title = "身体形态 / 整体体型".into();
        frame.controls = vec![Control::Value(0, 2); 3];
        frame.rows = [("肌肉", "4 / 10"), ("体重", "5 / 10"), ("整体轮廓", "2 / 6")].into_iter()
            .map(|(name,value)| Row { name: name.into(), value: value.into(), enabled: true, on: false }).collect();
        frame.row_keys = vec![None; 3];
        frame.total = frame.rows.len();
        frame.detail = "调整后实时预览当前角色，按 Enter 确认。".into();
        let state = frame.f4.as_mut().unwrap();
        state.appearance_preview = true;
        state.receipt = "已就绪 · Ins/Del 旋转 · Num3/9 高度 · Num +/- 缩放".into();
        state.tags.clear();
        state.pinned = vec![true, false, false];
        state.native_favoriteable = vec![true, false, false];
        let state = frame.f4.as_ref().unwrap();
        let area = row_bounds(state, 0);
        let layout = RowLayout::new(area, &frame.rows[0], frame.controls[0], None);
        let hit = |area: RECT| target(&frame, state, (area.left + area.right) / 2, (area.top + area.bottom) / 2);
        assert_eq!(dimensions(&frame), (APPEARANCE_WIDTH, 700));
        assert_eq!(hit(layout.adjust(true)), Some(Target::Adjust(0, true)));
        assert_eq!(hit(layout.star), Some(Target::Pin(0)));
        assert_eq!(hit(PREVIEW_CLOSE), Some(Target::Close));
        assert_eq!(hit(PREVIEW_BACK), Some(Target::Back));
        assert_eq!(hit(PREVIEW_SEARCH), Some(Target::Search));
        assert_eq!(hit(CLOSE), None);
        let shots = std::env::var_os("MANDYMENU_SNAPSHOT_DIR").map(std::path::PathBuf::from);
        super::super::tests::draw_snapshot(&frame, shots.as_deref(), "v4-appearance-preview-docked.bmp");
        frame.f4.as_mut().unwrap().appearance_name = Some(AppearanceNameFrame { title: "保存预设".into(), native_limit: Some(40), ..Default::default() });
        let state = frame.f4.as_ref().unwrap();
        let button = name_rect(&frame, NPC_RENAME_SAVE);
        assert_eq!(target(&frame, state, button.left + 4, button.top + 4), Some(Target::NpcRenameSave));
        assert_eq!(target(&frame, state, PREVIEW_BACK.left + 4, PREVIEW_BACK.top + 4), None);
    }

    #[test]
    fn unified_wardrobe_v1_tabs_fixed_actions_and_snapshot_modal() {
        use super::*;
        let mut frame=fixture();
        frame.title="服饰".into(); frame.first=0; frame.picked=1; frame.total=18;
        frame.rows=[("上衣","进入"),("休闲短袖","A16C3000 · 00000001"),("轻便夹克","A16C3001 · 00000000"),("修身衬衫","A16C3002 · 00000000"),("针织运动上衣","A16C3003 · 00000001"),("直筒牛仔裤","A16C3004 · 00000000"),("低帮运动鞋","A16C3007 · 00000000")].into_iter().map(|(name,value)|Row{name:name.into(),value:value.into(),enabled:true,on:false}).collect();
        frame.controls=vec![Control::Sub;7]; frame.row_keys=vec![None;7]; frame.detail="部件 A16C3000 · 00000001 · 上衣 / T 恤 · 已穿戴".into();
        let s=frame.f4.as_mut().unwrap(); s.appearance_preview=true; s.wardrobe=Some(crate::overlay::WardrobeFrame{tab:0,filters:true,filter:0,can_keep:true,can_cancel:true,actor:"Lucia".into(),categories:["全部","上衣","下装","鞋履","帽子","眼镜","配饰","原生套装"].into_iter().enumerate().map(|(i,name)|(name.into(),i==0)).collect(),..Default::default()});s.receipt="已确认试穿，可保存或恢复本轮外观".into();s.native_favoriteable=vec![true;7];s.pinned=vec![false,true,false,false,false,false,false];
        let s=frame.f4.as_ref().unwrap(); let hit=|r:RECT|target(&frame,s,(r.left+r.right)/2,(r.top+r.bottom)/2);
        assert_eq!(dimensions(&frame),(640,820)); assert_eq!(visible_rows(s),7);assert_eq!(row_bounds(s,6).bottom,580);
        for i in 0..4 {assert_eq!(hit(wardrobe_tab(i)),Some(Target::WardrobeTab(i)));}
        for i in 0..3 {assert_eq!(hit(wardrobe_filter(i)),Some(Target::WardrobeFilter(i)));}
        for i in 0..8 {assert_eq!(hit(wardrobe_category(i,8)),Some(Target::WardrobeCategory(i)));}
        assert_eq!(hit(WARDROBE_KEEP),Some(Target::WardrobeKeep));assert_eq!(hit(WARDROBE_CANCEL),Some(Target::WardrobeCancel));assert_eq!(hit(WARDROBE_CLOSE),Some(Target::Close));
        let shots=std::env::var_os("MANDYMENU_SNAPSHOT_DIR").map(std::path::PathBuf::from);
        super::super::tests::draw_snapshot_at(&frame,shots.as_deref(),"wardrobe-v1-clothing-16x9.bmp",640,820);
        super::super::tests::draw_snapshot_at(&frame,shots.as_deref(),"wardrobe-v1-clothing-32x9.bmp",853,1093);
        let s=frame.f4.as_mut().unwrap();s.wardrobe.as_mut().unwrap().tab=3;s.wardrobe.as_mut().unwrap().body_snapshot=Some(true);
        s.appearance_name=Some(AppearanceNameFrame{title:"保存当前外观".into(),description:"名称将与精确外观记录一同保存。".into(),draft:"周末休闲".into(),native_limit:Some(40),..Default::default()});
        let s=frame.f4.as_ref().unwrap(); let body=name_rect(&frame,WARDROBE_BODY);
        assert_eq!(target(&frame,s,body.left+10,body.top+10),Some(Target::WardrobeBody));
        assert_eq!(target(&frame,s,WARDROBE_KEEP.left+10,WARDROBE_KEEP.top+10),None);
        super::super::tests::draw_snapshot_at(&frame,shots.as_deref(),"wardrobe-v1-save-body.bmp",640,820);
    }

    #[test]
    fn immersive_panel_geometry_matches_confirmed_v31() {
        use super::*;
        assert_eq!((WIDTH, HEAD_H, NAV_EDGE, ROW, FOOT_TOP), (1180, 70, 198, 50, 656));
        let first = category(0);
        let last = category(AREA_COUNT - 1);
        assert!(first.top >= HEAD_H + 10);
        assert!(last.bottom < FOOT_TOP);
        assert!(first.right < NAV_EDGE);
        assert_eq!(last.top - first.top, 46 * (AREA_COUNT as i32 - 1));
    }

    #[test]
    fn swap_picker_hits_exact_controls_and_blocks_background() {
        use super::*;
        let mut frame = fixture();
        let state = frame.f4.as_mut().unwrap();
        state.swap_picker = Some(SwapPickerFrame {
            query: "Vicki".into(), count: 1,
            rows: vec![("薇琪 · Vicki".into(), "vicki".into(), false)],
            ..Default::default()
        });
        let state = frame.f4.as_ref().unwrap();
        assert_eq!(target(&frame, state, 500, 216), Some(Target::SwapPickerQuery));
        assert_eq!(target(&frame, state, 765, 216), Some(Target::SwapPickerClear));
        assert_eq!(target(&frame, state, 500, 290), Some(Target::SwapPickerChoice(0)));
        assert_eq!(target(&frame, state, 500, 319), None);
        assert_eq!(target(&frame, state, 744, 554), None);
        assert_eq!(target(&frame, state, 665, 554), Some(Target::SwapPickerCancel));
        assert_eq!(target(&frame, state, 1100, 44), None);
        frame.f4.as_mut().unwrap().swap_picker.as_mut().unwrap().selected = Some("薇琪 · Vicki".into());
        assert_eq!(target(&frame, frame.f4.as_ref().unwrap(), 744, 554), Some(Target::SwapPickerApply));
    }
    #[test]
    fn dial_controls_share_their_drawn_rectangles() {
        use super::*;
        for len in [6, 11, 12, 14, 28] {
            let d = Dial::new(len);
            let target = |r: RECT| dial_target(len, (r.left + r.right) / 2, (r.top + r.bottom) / 2);
            assert!(d.top > 0 && d.bottom < 700);
            assert_eq!(
                dial_target(len, 810, d.track().top + 12),
                Some(Target::Option(d.regular - 1))
            );
            for i in 0..len {
                assert_eq!(target(d.cell(i)), Some(Target::Option(i)));
            }
            for (i, action) in d.actions().into_iter().enumerate() {
                assert_eq!(target(d.button(i)), Some(action));
            }
        }
    }
    use super::*;

    fn fixture() -> Frame {
        let labels = [
            (
                "恢复生命与修车",
                "执行",
                Control::Run,
                "玩家 / 生存",
                Some("F2"),
            ),
            (
                "玩家无敌",
                "开启",
                Control::Switch(true),
                "玩家 / 生存",
                None,
            ),
            ("呼叫警援", "执行", Control::Run, "警务 / 警援", Some("F11")),
            (
                "传送到地图标记",
                "执行",
                Control::Run,
                "移动与传送 / 目的地",
                Some("F12"),
            ),
            (
                "自动驾驶至地图标记",
                "执行",
                Control::Run,
                "载具 / 驾驶",
                Some("F3"),
            ),
            ("生成载具", "327 款", Control::Sub, "载具 / 驾驶", None),
            (
                "载具无敌",
                "开启",
                Control::Switch(true),
                "载具 / 驾驶",
                None,
            ),
            (
                "无限弹药",
                "开启",
                Control::Switch(true),
                "装备与物品 / 弹药与维护",
                None,
            ),
        ];
        Frame {
            f4: Some(F4Frame {
                groups: ["已固定 8", "已开启 15", "已绑键 9"]
                    .map(str::to_owned)
                    .to_vec(),
                tags: labels.iter().map(|r| r.3.to_owned()).collect(),
                pinned: vec![true; labels.len()],
                hide_enabled: true,
                ..F4Frame::default()
            }),
            tabs: [
                "常用",
                "警务",
                "玩家",
                "角色与外观",
                "载具",
                "小队与行动",
                "装备与物品",
                "移动与传送",
                "战术目镜",
                "世界",
                "任务",
                "设置与归档",
            ]
            .map(str::to_owned)
            .to_vec(),
            height: 1080,
            tab: Some(0),
            total: labels.len(),
            controls: labels.iter().map(|r| r.2).collect(),
            row_keys: labels.iter().map(|r| r.4.map(str::to_owned)).collect(),
            rows: labels
                .iter()
                .map(|r| Row {
                    name: r.0.to_owned(),
                    value: r.1.to_owned(),
                    enabled: true,
                    on: matches!(r.2, Control::Switch(true)),
                })
                .collect(),
            detail: "立即恢复当前角色的生命。驾驶时一并修理当前载具。".into(),
            shortcut: Some((0, Some("F2".into()))),
            ..Frame::default()
        }
    }

    fn catalog_fixture(kind: Option<bool>, grid: bool, back: bool) -> Frame {
        let mut frame = fixture();
        let state = frame.f4.as_mut().unwrap();
        state.subpage = true;
        state.groups = ["全部 327", "超级跑车 6", "跑车 11", "经典跑车 14"]
            .map(str::to_owned).to_vec();
        state.ids = (0..frame.rows.len()).map(|i| format!("id.{i}")).collect();
        state.hide_enabled = kind == Some(true) && !back;
        frame.catalog = Some(CatalogFrame { kind, grid, back, ..Default::default() });
        frame.first = 6;
        frame.total = 23;
        frame.picked = 7;
        frame.shortcut = Some((7, None));
        frame
    }

    fn npc_history_fixture() -> Frame {
        let sample = |name: &str, model: &str, appearance: &str, live: bool, favorite: bool| NpcHistoryRow {
            name: name.into(), model: model.into(), appearance: appearance.into(),
            status: if live { "本局 2 次" } else { "本局 1 次 · 已离场" }.into(),
            model_only: appearance.contains("未读取"), live, favorite,
            favorite_name: if favorite { "已保存名称".into() } else { String::new() },
            can_clone: true, can_switch: true, can_favorite: true, can_rename: favorite,
        };
        let rows = vec![
            sample("NPC 52100AA44F547B20", "52100AA44F547B20", "外观未读取 · 仅模型", false, false),
            sample("NPC 71458D0B04B43BE6", "71458D0B04B43BE6", "外观已读取", true, true),
            sample("NPC 71458D0B04B43BE6", "71458D0B04B43BE6", "外观已读取", true, false),
        ];
        let mut frame = fixture();
        frame.catalog = None;
        frame.tab = Some(4);
        frame.first = 4;
        frame.picked = 4;
        frame.total = 7;
        frame.rows = rows.iter().map(|r| Row { name: r.name.clone(), value: r.model.clone(), enabled: true, on: false }).collect();
        frame.f4 = Some(F4Frame {
            subpage: true,
            ids: vec!["reading.4".into(), "reading.5".into(), "reading.6".into()],
            npc: Some(NpcHistoryFrame { read_count: 7, favorite_count: 1, selected: Some(rows[0].clone()), rows, ..Default::default() }),
            ..Default::default()
        });
        frame.note = "准备就绪".into();
        frame.shortcut = None;
        frame
    }

    #[test]
    fn npc_history_controls_share_geometry_and_rename_blocks_background() {
        let mut frame = npc_history_fixture();
        let hit = |frame: &Frame, area: RECT| target(frame, frame.f4.as_ref().unwrap(), (area.left + area.right) / 2, (area.top + area.bottom) / 2);
        assert_eq!(hit(&frame, SEARCH), None);
        assert_eq!(hit(&frame, NPC_BACK), Some(Target::Back));
        assert_eq!(hit(&frame, NPC_BIND), Some(Target::NpcBind));
        assert_eq!(hit(&frame, NPC_READINGS), Some(Target::NpcTab(false)));
        assert_eq!(hit(&frame, NPC_FAVORITES), Some(Target::NpcTab(true)));
        assert_eq!(hit(&frame, npc_row_area(1)), Some(Target::Row(5)));
        assert_eq!(hit(&frame, npc_star_area(npc_row_area(1))), Some(Target::NpcFavorite(5)));
        assert_eq!(hit(&frame, NPC_SWITCH), Some(Target::NpcSwitch(4)));
        assert_eq!(hit(&frame, NPC_CLONE), Some(Target::NpcClone(4)));
        assert_eq!(hit(&frame, NPC_FAVORITE), Some(Target::NpcFavorite(4)));
        assert_eq!(hit(&frame, NPC_RENAME), None);
        let npc = frame.f4.as_mut().unwrap().npc.as_mut().unwrap();
        npc.selected = Some(npc.rows[1].clone());
        frame.picked = 5;
        assert_eq!(hit(&frame, NPC_RENAME), Some(Target::NpcRename(5)));
        frame.f4.as_mut().unwrap().npc.as_mut().unwrap().rename = Some(NpcRenameFrame { draft: "已保存名称".into(), message: String::new() });
        assert_eq!(hit(&frame, CLOSE), None);
        assert_eq!(hit(&frame, NPC_SWITCH), None);
        assert_eq!(hit(&frame, NPC_RENAME_CANCEL), Some(Target::NpcRenameCancel));
        assert_eq!(hit(&frame, NPC_RENAME_SAVE), Some(Target::NpcRenameSave));
    }

    #[test]
    fn native_f4_npc_history_draws_records_favorites_rename_and_empty() {
        let mut frame = npc_history_fixture();
        let folder = std::env::var_os("MANDYMENU_NPC_F4_SHOTS").map(std::path::PathBuf::from);
        let shot = |frame: &Frame, name: &str| super::super::tests::draw_snapshot(frame, folder.as_deref(), name);
        shot(&frame, "npc-f4-readings.bmp");
        let npc = frame.f4.as_mut().unwrap().npc.as_mut().unwrap();
        npc.favorites = true;
        npc.rows = vec![npc.rows[1].clone()];
        npc.rows[0].live = false;
        npc.rows[0].status = "已收藏".into();
        npc.selected = Some(npc.rows[0].clone());
        frame.total = 1;
        frame.first = 0;
        frame.picked = 0;
        shot(&frame, "npc-f4-favorites.bmp");
        frame.f4.as_mut().unwrap().npc.as_mut().unwrap().rename = Some(NpcRenameFrame { draft: "已保存名称".into(), message: String::new() });
        shot(&frame, "npc-f4-rename.bmp");
        frame.f4.as_mut().unwrap().npc = Some(NpcHistoryFrame::default());
        frame.rows.clear();
        frame.total = 0;
        shot(&frame, "npc-f4-empty.bmp");
    }

    #[test]
    fn catalog_f4_uses_six_list_rows_and_selected_row_only_apply() {
        let frame = catalog_fixture(None, false, false);
        let hit = |x, y| target(&frame, frame.f4.as_ref().unwrap(), x, y);
        assert_eq!(hit(70, (category(4).top + category(4).bottom) / 2), Some(Target::Tab(5)));
        assert_eq!(hit(70, (category(10).top + category(10).bottom) / 2), Some(Target::Tab(10)));
        assert_eq!(hit(260, 120), Some(Target::Back));
        assert_eq!(hit(1060, 120), Some(Target::CatalogMode(false)));
        assert_eq!(hit(1125, 120), Some(Target::CatalogMode(true)));
        assert_eq!(hit(285, 173), Some(Target::Group(0)));
        assert_eq!(hit(240, 173), Some(Target::Group(3)));
        assert_eq!(hit(1142, 173), Some(Target::Group(1)));
        assert_eq!(hit(250, 225), Some(Target::Row(6)));
        assert_eq!(hit(1074, 225), Some(Target::Row(6)));
        assert_eq!(hit(1074, 275), Some(Target::CatalogApply));
        assert_eq!(hit(1121, 475), Some(Target::Pin(11)));
        assert_eq!(hit(250, 499), Some(Target::Row(11)));
        assert_eq!(hit(250, 500), None);
        assert_eq!(hit(1080, 552), Some(Target::CatalogApply));
        assert_eq!(hit(1080, 588), Some(Target::Configure(7)));
        assert_eq!(hit(1080, 625), Some(Target::Pin(7)));

        let mut disabled = frame.clone();
        disabled.rows[1].enabled = false;
        let hit_disabled = |x, y| target(&disabled, disabled.f4.as_ref().unwrap(), x, y);
        assert_eq!(hit_disabled(1074, 275), Some(Target::Row(7)));
        assert_eq!(hit_disabled(1080, 552), None);
    }

    #[test]
    fn catalog_f4_grid_tiles_and_kind_controls_share_the_drawn_areas() {
        let frame = catalog_fixture(Some(true), true, false);
        let hit = |x, y| target(&frame, frame.f4.as_ref().unwrap(), x, y);
        assert_eq!(hit(950, 120), Some(Target::CatalogKind(false)));
        assert_eq!(hit(285, 173), Some(Target::Group(3)));
        assert_eq!(hit(350, 256), Some(Target::Row(6)));
        assert_eq!(hit(503, 228), Some(Target::Pin(6)));
        assert_eq!(hit(255, 228), Some(Target::Key(6)));
        assert_eq!(hit(529, 256), None);
        assert_eq!(hit(650, 256), Some(Target::Row(7)));
        assert_eq!(hit(960, 420), Some(Target::Row(11)));
        assert_eq!(hit(960, 518), None);
        assert_eq!(hit(1048, 625), Some(Target::Pin(7)));
        assert_eq!(hit(1122, 625), Some(Target::Hide(7)));

        let items = catalog_fixture(Some(false), true, false);
        assert_eq!(target(&items, items.f4.as_ref().unwrap(), 950, 120), Some(Target::CatalogKind(true)));
        let back = catalog_fixture(None, false, true);
        assert_eq!(target(&back, back.f4.as_ref().unwrap(), 250, 120), Some(Target::CatalogBack));
        assert_eq!(target(&back, back.f4.as_ref().unwrap(), 285, 173), None);
    }

    #[test]
    fn native_f4_catalog_draws_reference_list_and_grid() {
        let folder = std::env::var_os("MANDYMENU_F4_CATALOG_SHOTS").map(std::path::PathBuf::from);
        let items = [
            ("EMERUS", "培罗艾梅鲁斯"), ("FURIA", "匹西亚狂热"),
            ("TEMPESTA", "佩嘉西风暴"), ("THRAX", "特卢菲特拉克斯"),
            ("VITELLO", "佩嘉西小牛"), ("ZORRUSSO", "格兰馥玛佐路索"),
        ];
        let mut frame = catalog_fixture(None, false, false);
        frame.first = 0;
        frame.picked = 0;
        frame.total = 327;
        frame.balance = "327 / 327 项".into();
        frame.tab = Some(5);
        frame.title = "载具目录".into();
        frame.shortcut = Some((0, None));
        frame.rows = items.iter().map(|&(id, title)| Row {
            name: title.to_owned(), value: id.to_owned(), enabled: true, on: false,
        }).collect();
        frame.row_keys = vec![None; 6];
        frame.controls = vec![Control::Run; 6];
        let state = frame.f4.as_mut().unwrap();
        state.groups = ["全部 327", "超级跑车 6", "跑车 11", "经典跑车 14", "肌肉车 15", "双门车与轿车 46", "SUV与皮卡 42", "越野车 12", "摩托车与自行车 20"]
            .map(str::to_owned).to_vec();
        state.ids = items.iter().map(|&(id, _)| id.to_owned()).collect();
        state.tags = items.iter().map(|&(id, _)| format!("{id} · 超级跑车")).collect();
        state.pinned = vec![false; 6];
        state.hidden = vec![false; 6];
        let cat = frame.catalog.as_mut().unwrap();
        cat.facts = [
            ("类型", "汽车"), ("座位", "暂无信息"), ("驱动", "暂无信息"),
            ("默认车身耐久", "1000"), ("车辆质量", "1374 kg"), ("参考登记费", "暂无信息"),
            ("速度评分", "8.3 / 10"), ("加速评分", "8.3 / 10"), ("单机现金目录价", "暂无信息"),
            ("公路操控", "8.4 / 10"), ("越野操控", "3.4 / 10"), ("强度评分", "3.00018 / 10"),
        ].map(|(name, value)| (name.to_owned(), value.to_owned())).to_vec();
        cat.photo = folder.as_ref().map(|p| p.join("EMERUS.bmp"));
        super::super::tests::draw_snapshot(&frame, folder.as_deref(), "native-reference-vehicle-list.bmp");
        let cat = frame.catalog.as_mut().unwrap();
        cat.grid = true;
        cat.photos = items.iter().map(|&(id, _)| folder.as_ref().map(|p| p.join(format!("{id}.bmp")))).collect();
        super::super::tests::draw_snapshot(&frame, folder.as_deref(), "native-reference-vehicle-grid.bmp");
    }

    #[test]
    fn f4_hide_cannot_follow_a_different_action_into_the_same_row() {
        let mut previous = fixture();
        previous.f4.as_mut().unwrap().ids = vec!["auto_drive".into(), "god".into()];
        let mut next = previous.clone();
        next.f4.as_mut().unwrap().ids = vec!["god".into(), "nitro".into()];
        let pressed = (previous.revision, Target::Hide(1));
        let mut display = Display {
            requested: Some(next.clone()),
            painted: Some(previous.clone()),
            down: Some(pressed),
            body_drag: None,
            pointer: Some(Pointer {
                revision: pressed.0,
                target: pressed.1,
                click: true,
            }),
            dirty: false,
        };
        display.cancel_moved_rows(&previous);
        assert!(display.down.is_some() && display.pointer.is_some());
        display.record_paint(next, true);
        assert!(display.down.is_none() && display.pointer.is_none());

        // 取出旧点击与实际执行之间若完成了重绘，仍须保留原先看到的行。
        display.painted = Some(previous);
        display.pointer = Some(Pointer {
            revision: pressed.0,
            target: pressed.1,
            click: true,
        });
        let (event, id) = display.take_pointer();
        display.record_paint(display.requested.clone().unwrap(), true);
        assert_eq!(event.unwrap().target, Target::Hide(1));
        assert_eq!(id.as_deref(), Some("god"));
        assert_eq!(display.painted.unwrap().f4.unwrap().ids[1], "nitro");
    }

    #[test]
    fn retired_squad_sidebar_preserves_police_and_stable_area_targets() {
        let mut frame = fixture();
        frame.tabs.remove(5);
        frame.tab = Some(0);
        let expected = [0, 1, 3, 4, 5, 7, 8, 12, 9, 10, 11];
        for (position, id) in expected.into_iter().enumerate() {
            let bounds = category(position);
            assert_eq!(super::super::target(&frame, 70, (bounds.top + bounds.bottom) / 2), Some(Target::Tab(id)));
        }
        assert_eq!(super::super::target(&frame, 70, category(11).top + 4), None);
        assert_eq!(frame.row_keys[2].as_deref(), Some("F11"));
        let shots = std::env::var_os("MANDYMENU_F4_SHOTS").map(std::path::PathBuf::from);
        super::super::tests::draw_snapshot(&frame, shots.as_deref(), "squad-retired-v1-native.bmp");

        // 渲染独立「战术目镜」顶层类目（11 项左侧栏 + 4 组直达页签 + 无括号精简文案）供视觉验收对照。
        let mut visor = frame.clone();
        visor.tab = Some(12);
        visor.picked = 3;
        visor.total = 9;
        visor.shortcut = Some((3, Some("V".into())));
        let visor_rows = [
            ("战术目镜总开关", "开启 · Win32 240Hz", Control::Switch(true), None),
            ("义眼扫描 · 模式", "主动扫描", Control::Value(2, 3), None),
            ("赛博接入仓 · 黑客选项单", "开启", Control::Switch(true), None),
            ("义眼扫描 · 主动热键", "待命", Control::Run, Some("V")),
            ("义眼扫描 · 主动触发方式", "按一下切换", Control::Value(0, 2), None),
            ("原生专注 · 时间倍率", "0.35× 战术时缓", Control::Value(3, 7), None),
            ("义眼扫描 · 载具驻留延时", "意图驻留 450ms", Control::Value(2, 4), None),
            ("义眼扫描 · 命中判定", "模型精准", Control::Value(0, 4), None),
        ];
        visor.rows = visor_rows
            .iter()
            .map(|r| Row {
                name: r.0.to_owned(),
                value: r.1.to_owned(),
                enabled: true,
                on: matches!(r.2, Control::Switch(true) | Control::Value(_, _)),
            })
            .collect();
        visor.controls = visor_rows.iter().map(|r| r.2).collect();
        visor.row_keys = visor_rows.iter().map(|r| r.3.map(str::to_owned)).collect();
        visor.detail = "主动扫描模式下触发义眼扫描并自动进入游戏原生专注，受原生专注时间倍率控制。默认留空，可自由绑定任意按键。".into();
        let vf4 = visor.f4.as_mut().unwrap();
        vf4.groups = ["总控与义眼扫描", "战斗义体", "ESP 线框", "外观与融合 HUD"]
            .map(str::to_owned)
            .to_vec();
        vf4.group = 0;
        vf4.tags.clear();
        vf4.pinned = vec![true, false, false, true, false, false, false, false];
        vf4.ids = [
            "esp_toggle", "esp_scan_mode", "esp_cyberdeck", "esp_scanner",
            "esp_scanner_hold", "esp_focus_scale", "esp_veh_dwell", "esp_snap",
        ]
        .map(str::to_owned)
        .to_vec();
        super::super::tests::draw_snapshot(&visor, shots.as_deref(), "visor-top-level-v1-native.bmp");

        // 渲染「战术目镜 → 外观与融合 HUD」核验拆分后的「中心动态准星 · 显示时机」与「样式」两项零括号清晰文案。
        let mut visor_hud = visor.clone();
        visor_hud.picked = 2;
        visor_hud.total = 8;
        visor_hud.shortcut = Some((2, None));
        let visor_hud_rows = [
            ("视觉主题风格", "Kiroshi 霓虹", Control::Value(2, 4), None),
            ("信息卡展开位置", "准星锚定", Control::Value(1, 2), None),
            ("中心动态准星 · 显示时机", "仅主动扫描", Control::Value(1, 3), None),
            ("中心动态准星 · 样式", "Kiroshi 光学环", Control::Value(1, 3), None),
            ("全局不透明度", "92%", Control::Value(2, 4), None),
            ("融合左翼系统状态", "核心脉冲", Control::Value(1, 3), None),
            ("融合 HUD 状态通知", "开启", Control::Switch(true), None),
            ("HUD 声呐脉冲", "就绪", Control::Run, None),
        ];
        visor_hud.rows = visor_hud_rows
            .iter()
            .map(|r| Row {
                name: r.0.to_owned(),
                value: r.1.to_owned(),
                enabled: true,
                on: matches!(r.2, Control::Switch(true) | Control::Value(_, _)),
            })
            .collect();
        visor_hud.controls = visor_hud_rows.iter().map(|r| r.2).collect();
        visor_hud.row_keys = visor_hud_rows.iter().map(|r| r.3.map(str::to_owned)).collect();
        visor_hud.detail = "控制屏幕中心动态准星的出现时机：关闭、仅在主动义眼扫描期间弹出，或全程常驻显示。".into();
        let vhf4 = visor_hud.f4.as_mut().unwrap();
        vhf4.group = 3;
        vhf4.pinned = vec![false; 8];
        vhf4.ids = [
            "esp_theme", "esp_anchor", "esp_reticle_mode", "esp_reticle",
            "esp_opacity", "esp_sys_style", "esp_hud_notify", "esp_sonar",
        ]
        .map(str::to_owned)
        .to_vec();
        super::super::tests::draw_snapshot(&visor_hud, shots.as_deref(), "visor-hud-appearance-v13-native.bmp");

        // 渲染「玩家 → 核心防护」核验「100% 空手接白刃」已迁入玩家分类。
        let mut player = frame.clone();
        player.tab = Some(3);
        player.picked = 5;
        player.total = 6;
        player.shortcut = Some((5, None));
        let player_rows = [
            ("恢复生命与修车", "执行", Control::Run, Some("F2")),
            ("玩家无敌", "开启", Control::Switch(true), None),
            ("无限耐力", "开启", Control::Switch(true), None),
            ("无限专注", "开启", Control::Switch(true), None),
            ("防止摔倒", "开启", Control::Switch(true), None),
            ("100% 空手接白刃", "闪避 + 自动反击", Control::Value(2, 4), None),
        ];
        player.rows = player_rows
            .iter()
            .map(|r| Row {
                name: r.0.to_owned(),
                value: r.1.to_owned(),
                enabled: true,
                on: matches!(r.2, Control::Switch(true) | Control::Value(_, _)),
            })
            .collect();
        player.controls = player_rows.iter().map(|r| r.2).collect();
        player.row_keys = player_rows.iter().map(|r| r.3.map(str::to_owned)).collect();
        player.detail = "近战受击时自动触发闪避，无需手动按住空格，可选衔接自动反击或微慢放窗口。".into();
        let pf4 = player.f4.as_mut().unwrap();
        pf4.groups = ["核心防护", "专项防护", "资金"].map(str::to_owned).to_vec();
        pf4.group = 0;
        pf4.tags.clear();
        pf4.pinned = vec![true, true, false, false, false, false];
        pf4.ids = ["heal", "god", "stamina", "focus", "ragdoll", "esp_parry_mode"]
            .map(str::to_owned)
            .to_vec();
        super::super::tests::draw_snapshot(&player, shots.as_deref(), "player-parry-v1-native.bmp");
    }

    #[test]
    fn native_f4_clicks_and_row_capacity_follow_the_drawn_rectangles() {
        let mut frame = fixture();
        frame.first = 4;
        frame.picked = 4;
        frame.total = 12;
        frame.shortcut = Some((4, Some("F2".into())));
        frame.controls[1] = Control::Value(1, 3);
        frame.rows[1].value = "三档".into();
        let hit = |f: &Frame, x: i32, y: i32| super::super::target(f, x, y);
        assert_eq!(hit(&frame, 908, 44), Some(Target::Search));
        assert_eq!(hit(&frame, 1111, 44), Some(Target::Search));
        assert_eq!(hit(&frame, 1100, 678), Some(Target::Close));
        for i in 0..AREA_COUNT {
            let bounds = category(i);
            assert_eq!(hit(&frame, 70, (bounds.top + bounds.bottom) / 2), Some(Target::Tab(NAV_AREAS[i])));
        }
        assert_eq!(hit(&frame, 70, category(AREA_COUNT).top + 4), None);
        let state = frame.f4.as_ref().unwrap();
        for (i, (_, bounds)) in groups(state).enumerate() {
            assert_eq!(hit(&frame, (bounds.left + bounds.right) / 2, (bounds.top + bounds.bottom) / 2), Some(Target::Group(i)));
        }
        assert_eq!(hit(&frame, 951, 163), Some(Target::Key(4)));
        assert_eq!(hit(&frame, 1111, 163), Some(Target::Pin(4)));
        assert_eq!(hit(&frame, 976, 213), Some(Target::Adjust(5, false)));
        assert_eq!(hit(&frame, 1071, 213), Some(Target::Adjust(5, true)));
        assert_eq!(hit(&frame, 270, 537), Some(Target::Row(11)));
        assert_eq!(hit(&frame, 270, 538), None);
        assert_eq!(hit(&frame, 969, 613), Some(Target::Hide(frame.picked)));
        assert_eq!(hit(&frame, 1078, 613), Some(Target::Configure(4)));

        let state = frame.f4.as_mut().unwrap();
        state.receipt = "警情跟踪中 · 最近第 2 批已提交".into();
        assert_eq!(visible_rows(state), 7);
        assert_eq!(hit(&frame, 270, 183), None);
        assert_eq!(hit(&frame, 270, 185), None);
        assert_eq!(hit(&frame, 270, 186), Some(Target::Row(4)));
        assert_eq!(hit(&frame, 270, 535), Some(Target::Row(10)));
        assert_eq!(hit(&frame, 270, 536), None);
        frame.f4.as_mut().unwrap().search = Some("F11".into());
        assert_eq!(hit(&frame, 270, 98), Some(Target::Back));
        assert_eq!(hit(&frame, 374, 98), None);
        frame.picker = Some((1, vec!["一档".into(), "二档".into(), "三档".into()]));
        assert_eq!(hit(&frame, 600, 406), Some(Target::Option(2)));
        assert_eq!(hit(&frame, 908, 44), None);
        assert_eq!(hit(&frame, 270, 98), None);
    }

    #[test]
    fn native_f4_draws_home_and_receipt() {
        let mut frame = fixture();
        let snapshots = std::env::var_os("MANDYMENU_F4_SHOTS").map(std::path::PathBuf::from);
        super::super::tests::draw_snapshot(&frame, snapshots.as_deref(), "f4-v2-native-home.bmp");
        let state = frame.f4.as_mut().unwrap();
        state.receipt = "警情跟踪中　·　最近第 2 批已提交　·　二档".into();
        state.groups = ["警援指挥", "警察职业", "职业警情", "现场执法", "案卷", "警灯与记录仪", "通缉与规则"]
            .map(str::to_owned)
            .to_vec();
        state.police_summary = Some(F4PoliceSummary {
            title: "警援指挥 · 交火中".into(),
            metrics: [("最近批次", "2"), ("原生已派", "8"), ("确认在场", "—"), ("主动开火", "—"), ("被攻击", "—"), ("累计阵亡", "2")]
                .map(|(name, value)| (name.into(), value.into())).to_vec(),
            detail: "★★☆☆☆   常规 4 / 装甲 0 / 空勤 0".into(),
        });
        assert_eq!(visible_rows(state), 5);
        state.tags.clear();
        state.pinned = vec![true, false, false, false, false];
        frame.tab = Some(1);
        frame.picked = 1;
        frame.total = 5;
        frame.rows.truncate(5);
        frame.rows[0].name = "手动增援".into();
        frame.rows[1].name = "快速响应规模".into();
        frame.rows[1].value = "三档".into();
        frame.rows[2].name = "警察身份".into();
        frame.rows[3].name = "解除警情".into();
        frame.rows[4].name = "遣散警员".into();
        frame.controls = vec![
            Control::Run,
            Control::Value(2, 3),
            Control::Switch(false),
            Control::Run,
            Control::Run,
        ];
        frame.row_keys = vec![Some("F11".into()), None, None, None, None];
        frame.shortcut = None;
        frame.detail =
            "5 辆区域警车、1 辆特警装甲车、2 架特警直升机。首次呼叫和手动增援均按此规模申请。"
                .into();
        frame.note = "快速响应规模　·　三档".into();
        super::super::tests::draw_snapshot(&frame, snapshots.as_deref(), "f4-v2-native-police.bmp");
    }

    #[test]
    fn native_f4_draws_and_hits_existing_dialogs() {
        let mut frame = fixture();
        let snapshots = std::env::var_os("MANDYMENU_F4_SHOTS").map(std::path::PathBuf::from);
        frame.picker = Some((0, vec!["一档".into(), "二档".into(), "三档".into()]));
        let hit = |f: &Frame, x: i32, y: i32| super::super::target(f, x, y);
        assert_eq!(hit(&frame, 600, 367), Some(Target::Option(1)));
        assert_eq!(hit(&frame, 951, 183), None);
        super::super::tests::draw_snapshot(&frame, snapshots.as_deref(), "f4-v2-native-picker.bmp");
        frame.picker = None;
        frame.editor = Some(Editor {
            title: "修改快捷键".into(),
            previous: "恢复生命与修车 · 当前 F2".into(),
            draft: "F8".into(),
            draft_is_key: true,
            draft_active: true,
            message: "已读取新快捷键".into(),
            buttons: [
                ("保存".into(), true),
                ("清除".into(), true),
                ("取消".into(), true),
            ],
            focus: 0,
        });
        assert_eq!(hit(&frame, 590, 320), Some(Target::BindingDraft));
        assert_eq!(hit(&frame, 730, 444), Some(Target::BindingButton(0)));
        assert_eq!(hit(&frame, 1111, 44), None);
        super::super::tests::draw_snapshot(&frame, snapshots.as_deref(), "f4-v2-native-editor.bmp");
    }
}
