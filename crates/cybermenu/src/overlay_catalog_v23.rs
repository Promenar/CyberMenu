//! 固定高度的目录。行、图卡和控件由同一组逻辑坐标负责绘制和命中。
use super::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct CatalogFrame {
    pub grid: bool,
    pub query: String,
    pub searching: bool,
    pub group: Option<String>,
    pub kind: Option<bool>,
    pub back: bool,
    pub grant_prompt: Option<(String, String)>,
    pub photo: Option<PathBuf>,
    pub photos: Vec<Option<PathBuf>>,
    pub facts: Vec<(String, String)>,
    pub origin: String,
    pub confirm: String,
}

const LIST: i32 = 187;
pub(super) const PREVIEW: i32 = 525;
const HINTS: i32 = 659;
const GROUP: RECT = rect(88, 143, 300, 175);
const QUERY: RECT = rect(312, 143, 984, 175);
const ITEM_GROUP: RECT = rect(312, 143, 484, 175);
const ITEM_QUERY: RECT = rect(496, 143, 984, 175);
const BACK_TO_MODELS: RECT = rect(35, 143, 220, 175);
const APPLY: RECT = rect(997, 554, 1145, 588);
const CONFIGURE: RECT = rect(997, 597, 1145, 631);
const COLUMNS: usize = 3;
const ROW_HEIGHT: i32 = 42;
const CARD_HEIGHT: i32 = 144;
const GAP: i32 = 11;

pub(crate) fn catalog_capacity(_height: i32, grid: bool) -> usize {
    let available = PREVIEW - LIST;
    if grid {
        ((available - 20 + GAP) / (CARD_HEIGHT + GAP)) as usize * COLUMNS
    } else {
        (available / ROW_HEIGHT) as usize
    }
}

fn mode(grid: bool) -> RECT {
    let x = if grid { 1071 } else { 996 };
    rect(x, 143, x + 74, 175)
}

fn kind(weapons: bool) -> RECT {
    if weapons { rect(35, 143, 151, 175) } else { rect(152, 143, 300, 175) }
}

fn group_rect(catalog: &CatalogFrame) -> RECT {
    if catalog.kind.is_some() { ITEM_GROUP } else { GROUP }
}

fn query_rect(catalog: &CatalogFrame) -> RECT {
    if catalog.kind.is_some() && catalog.group.is_some() { ITEM_QUERY } else { QUERY }
}

fn area(grid: bool, i: usize) -> RECT {
    if !grid {
        let y = LIST + 1 + i as i32 * ROW_HEIGHT;
        return rect(25, y, 1155, y + ROW_HEIGHT);
    }
    let x = 35 + (i % COLUMNS) as i32 * (363 + GAP);
    let y = LIST + 10 + (i / COLUMNS) as i32 * (CARD_HEIGHT + GAP);
    rect(x, y, x + 363, y + CARD_HEIGHT)
}

fn key_area(row: RECT, key: &str, grid: bool) -> RECT {
    let width = (key.len() as i32 * 8 + 22).clamp(40, 164);
    let right = row.right - 10;
    let top = if grid { row.top + 9 } else { row.top + 7 };
    rect(right - width, top, right, top + 28)
}

fn selected(frame: &Frame) -> Option<&Row> {
    frame.picked.checked_sub(frame.first).and_then(|i| frame.rows.get(i))
}

fn has_choice(frame: &Frame) -> bool {
    !frame.rows.is_empty() && (selected(frame).is_some() || !frame.detail.is_empty())
}

pub(super) fn target(frame: &Frame, catalog: &CatalogFrame, x: i32, y: i32) -> Option<Target> {
    let hit = |r| inside_rect(r, x, y);
    if catalog.back && hit(BACK_TO_MODELS) {
        return Some(Target::CatalogBack);
    }
    if hit(query_rect(catalog)) {
        return Some(Target::CatalogQuery);
    }
    if catalog.group.is_some() && hit(group_rect(catalog)) {
        return Some(Target::CatalogGroup);
    }
    for flag in [false, true] {
        if hit(mode(flag)) {
            return Some(Target::CatalogMode(flag));
        }
        if catalog.kind.is_some() && hit(kind(flag)) {
            return Some(Target::CatalogKind(flag));
        }
    }
    if has_choice(frame) {
        if hit(APPLY) && selected(frame).is_none_or(|r| r.enabled) {
            return Some(Target::CatalogApply);
        }
        if hit(CONFIGURE)
            && let Some((index, _)) = frame.shortcut
        {
            return Some(Target::Configure(index));
        }
    }
    if !(LIST..PREVIEW).contains(&y) {
        return None;
    }
    for i in 0..frame.rows.len().min(catalog_capacity(frame.height, catalog.grid)) {
        let item = area(catalog.grid, i);
        if !hit(item) {
            continue;
        }
        let index = frame.first + i;
        if let Some(Some(key)) = frame.row_keys.get(i)
            && hit(key_area(item, key, catalog.grid))
        {
            return Some(Target::Key(index));
        }
        return Some(Target::Row(index));
    }
    None
}

// 类别选项沿用原弹窗的选项序号与键盘焦点，全部按钮均留在面板内。
fn columns(len: usize) -> usize {
    len.div_ceil(10).clamp(1, 3)
}
pub(super) fn picker_bounds(len: usize) -> RECT {
    let columns = columns(len);
    let h = 84 + len.div_ceil(columns) as i32 * 46;
    let w = 44 + columns as i32 * 284;
    rect((WIDTH - w) / 2, 350 - h / 2, (WIDTH + w) / 2, 350 + h / 2)
}
pub(super) fn picker_cancel(len: usize) -> RECT {
    let r = picker_bounds(len);
    rect(r.right - 110, r.top + 17, r.right - 24, r.top + 49)
}
pub(super) fn option(len: usize, i: usize) -> RECT {
    let r = picker_bounds(len);
    let x = r.left + 26 + (i % columns(len)) as i32 * 284;
    let y = r.top + 62 + (i / columns(len)) as i32 * 46;
    rect(x, y, x + 276, y + 40)
}
pub(super) fn picker_target(len: usize, x: i32, y: i32) -> Option<Target> {
    if inside_rect(picker_cancel(len), x, y) {
        return Some(Target::Back);
    }
    (0..len).find(|&i| inside_rect(option(len, i), x, y)).map(Target::Option)
}

pub(super) const GRANT_DIALOG: RECT = rect(310, 239, 870, 461);

pub(super) fn grant_button(index: usize) -> RECT {
    let x = 533 + 164 * index as i32;
    rect(x, 402, x + 146, 440)
}

pub(super) fn grant_target(x: i32, y: i32) -> Option<Target> {
    (0..2).find(|&i| inside_rect(grant_button(i), x, y)).map(Target::Option)
}

// 缓存由绘制线程持有，保留最近可见的缩略图。无效文件短期缓存，替换后允许重试。
struct Thumbnail {
    info: BITMAPINFO,
    pixels: Vec<u8>,
}

const MAX_BYTES: usize = 4 * 1024 * 1024;
impl Thumbnail {
    fn parse(mut bytes: Vec<u8>) -> Option<Self> {
        // 只接受未压缩的 24/32 位 RGB。交给 GDI 前逐行校验尺寸和像素区长度。
        if bytes.len() < 54 || bytes.len() > MAX_BYTES || !bytes.starts_with(b"BM") {
            return None;
        }
        let le = |at: usize| i32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        let offset = usize::try_from(le(10)).ok()?;
        let header = usize::try_from(le(14)).ok()?;
        let (w, h) = (le(18), le(22));
        let bits = u16::from_le_bytes([bytes[28], bytes[29]]);
        if header < 40
            || offset < 14 + header
            || !(1..=2048).contains(&w)
            || !(1..=2048).contains(&h.unsigned_abs())
            || bytes[26..28] != [1, 0]
            || !matches!(bits, 24 | 32)
            || le(30) != 0
        {
            return None;
        }
        let stride = (w as usize * usize::from(bits)).div_ceil(32) * 4;
        let length = stride * h.unsigned_abs() as usize;
        if offset.checked_add(length)? > bytes.len() {
            return None;
        }
        let mut info = BITMAPINFO::default();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = h;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = bits;
        info.bmiHeader.biSizeImage = length as u32;
        bytes.copy_within(offset..offset + length, 0);
        bytes.truncate(length);
        Some(Self { info, pixels: bytes })
    }
    fn load(path: &Path) -> Option<Self> {
        use std::io::Read;
        if !path.extension()?.eq_ignore_ascii_case("bmp") {
            return None;
        }
        let file = std::fs::File::open(path).ok()?;
        let len = usize::try_from(file.metadata().ok()?.len()).ok()?;
        if !(54..=MAX_BYTES).contains(&len) {
            return None;
        }
        let mut bytes = Vec::with_capacity(len);
        file.take(len as u64).read_to_end(&mut bytes).ok()?;
        Self::parse(bytes)
    }
    unsafe fn blit(&self, dc: HDC, area: RECT) -> bool {
        let w = self.info.bmiHeader.biWidth;
        let h = self.info.bmiHeader.biHeight.abs();
        let dw = area.right - area.left;
        let dh = area.bottom - area.top;
        let sw = w.min(h * dw / dh).max(1);
        let sh = h.min(w * dh / dw).max(1);
        // SAFETY: 缓冲区已按行距检查，居中裁切范围完全在像素区内，DC 状态在返回前恢复。
        unsafe {
            let saved = SaveDC(dc);
            if saved == 0 {
                return false;
            }
            SetStretchBltMode(dc, HALFTONE);
            SetBrushOrgEx(dc, 0, 0, std::ptr::null_mut());
            let copied = StretchDIBits(
                dc,
                area.left,
                area.top,
                dw,
                dh,
                (w - sw) / 2,
                (h - sh) / 2,
                sw,
                sh,
                self.pixels.as_ptr().cast(),
                &self.info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
            RestoreDC(dc, saved);
            copied > 0
        }
    }
}

struct Cached {
    path: PathBuf,
    loaded: std::time::Instant,
    image: Option<Thumbnail>,
}

thread_local! {
    static IMAGES: RefCell<VecDeque<Cached>> = const { RefCell::new(VecDeque::new()) };
}

pub(super) unsafe fn thumbnail(dc: HDC, path: Option<&Path>, area: RECT) -> bool {
    unsafe { cached_thumbnail(dc, path, area, false) }
}

pub(super) unsafe fn thumbnail_contain(dc: HDC, path: Option<&Path>, area: RECT) -> bool {
    unsafe { cached_thumbnail(dc, path, area, true) }
}

unsafe fn cached_thumbnail(dc: HDC, path: Option<&Path>, area: RECT, contain: bool) -> bool {
    let dw = area.right - area.left;
    let dh = area.bottom - area.top;
    if dw <= 0 || dh <= 0 {
        return false;
    }
    let Some(path) = path else { return false };
    IMAGES.with_borrow_mut(|images| {
        let found = images.iter().position(|item| item.path == path).and_then(|i| images.remove(i));
        let item = found
            .filter(|item| item.image.is_some() || item.loaded.elapsed().as_secs() < 5)
            .unwrap_or_else(|| Cached {
                path: path.to_owned(),
                loaded: std::time::Instant::now(),
                image: Thumbnail::load(path),
            });
        // SAFETY: 缓存项在同步复制结束后才重新加入队列。
        let shown = item.image.as_ref().is_some_and(|image| {
            let target = if contain {
                let width = image.info.bmiHeader.biWidth;
                let height = image.info.bmiHeader.biHeight.abs();
                let fit_width = dw.min((dh * width / height).max(1));
                let fit_height = dh.min((dw * height / width).max(1));
                let x = area.left + (dw - fit_width) / 2;
                let y = area.top + (dh - fit_height) / 2;
                rect(x, y, x + fit_width, y + fit_height)
            } else {
                area
            };
            unsafe { image.blit(dc, target) }
        });
        images.push_front(item);
        let mut total = 0;
        let keep = images
            .iter()
            .take(32)
            .take_while(|item| {
                total += item.image.as_ref().map_or(0, |image| image.pixels.capacity());
                total <= 28 * 1024 * 1024
            })
            .count();
        images.truncate(keep);
        shown
    })
}

pub(super) unsafe fn draw(dc: HDC, frame: &Frame, catalog: &CatalogFrame, fonts: [HFONT; 7]) {
    let [body, bold, small, medium, _, tiny, midbold] = fonts;
    let sl = DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;
    let tr = |cn, en| if frame.english { en } else { cn };
    let grid = catalog.grid;
    let dim = rgb(98, 85, 121);
    let card = rgb(27, 21, 40);
    let image_bg = rgb(24, 19, 36);
    // SAFETY: 调用者持有本次绘制的内存 DC 和字体，所有几何均使用与命中检测一致的逻辑像素。
    unsafe {
        let center = |font, s: &str, r, c| text(dc, font, s, r, c, sl | DT_CENTER);
        let segment = |name: &str, r, active| {
            rounded(dc, r, dim, if active { rgb(80, 59, 96) } else { HI }, 9);
            center(if active { medium } else { small }, name, r, if active { TEXT } else { LABEL });
        };
        let picture = |r: RECT, path: Option<&Path>, empty: bool| {
            fill(dc, r, image_bg);
            if empty || !thumbnail(dc, path, r) {
                center(tiny, if empty { "—" } else { tr("暂无缩略图", "No preview") }, r, MUTED);
            }
        };
        let total = frame.total.max(frame.first + frame.rows.len());
        let stats = if frame.balance.is_empty() {
            format!("{total} {}", tr("项", "items"))
        } else {
            frame.balance.clone()
        };
        text(dc, small, &stats, rect(849, 109, 1145, 141), MUTED, sl | DT_RIGHT);

        if catalog.back {
            segment(tr("‹ 返回型号", "‹ Back to models"), BACK_TO_MODELS, false);
        }
        if let Some(weapons) = catalog.kind {
            segment(tr("武器", "Weapons"), kind(true), weapons);
            segment(tr("其它物品", "Other items"), kind(false), !weapons);
        }
        if let Some(label) = &catalog.group {
            let r = group_rect(catalog);
            if catalog.kind.is_none() {
                text(dc, tiny, tr("类别", "Class"), rect(35, 143, 83, 175), LABEL, sl);
            }
            rounded(dc, r, dim, HI, 9);
            text(dc, small, label, rect(r.left + 11, 143, r.right - 33, 175), TEXT, sl);
            center(midbold, "⌄", rect(r.right - 32, 141, r.right - 5, 172), LABEL);
        }
        let query = query_rect(catalog);
        rounded(dc, query, if catalog.searching { CYAN } else { dim }, HI, 9);
        let blank = catalog.query.is_empty();
        let placeholder = if catalog.back { tr("搜索发放编号或组合内容", "Search grant ID or contents") }
            else { tr("搜索名称或代号", "Search name or code") };
        let value = if blank { placeholder } else { &catalog.query };
        text(dc, small, value, rect(query.left + 12, 143, query.right - 13, 175), if blank { MUTED } else { TEXT }, sl);
        if catalog.searching {
            let width = measure_text(dc, small, &catalog.query, query.right - query.left - 26, DT_SINGLELINE).right;
            let x = (query.left + 12 + width).min(query.right - 12);
            fill(dc, rect(x, 150, x + 1, 168), CYAN);
        }
        segment(tr("列表", "List"), mode(false), !grid);
        segment(tr("图片", "Images"), mode(true), grid);
        fill(dc, rect(25, LIST - 1, 1155, LIST), BORDER);

        let count = catalog_capacity(frame.height, grid);
        let has_selection = has_choice(frame);
        let selected = selected(frame);
        let no_results = tr("没有匹配条目", "No matching entries");
        if frame.rows.is_empty() {
            center(bold, no_results, rect(35, LIST, 1145, PREVIEW), LABEL);
        }
        for (i, row) in frame.rows.iter().take(count).enumerate() {
            let r = area(grid, i);
            let active = frame.first + i == frame.picked;
            let key = frame.row_keys.get(i).and_then(Option::as_deref);
            let key_box = key.map(|name| key_area(r, name, grid));
            let color = if active || row.enabled { TEXT } else { MUTED };
            if grid {
                rounded(
                    dc,
                    r,
                    if active { CYAN } else { rgb(75, 60, 98) },
                    if active { rgb(54, 39, 66) } else { card },
                    13,
                );
                let image = rect(r.left + 2, r.top + 2, r.right - 2, r.top + 94);
                picture(image, catalog.photos.get(i).and_then(Option::as_deref), false);
                text(
                    dc,
                    midbold,
                    &row.name,
                    rect(r.left + 11, r.top + 96, r.right - 11, r.top + 121),
                    color,
                    sl,
                );
                text(
                    dc,
                    tiny,
                    &row.value,
                    rect(r.left + 11, r.top + 119, r.right - 11, r.bottom - 3),
                    MUTED,
                    sl,
                );
            } else {
                if active {
                    gradient(dc, rect(r.left, r.top, 410, r.bottom), rgb(120, 51, 93), rgb(76, 57, 89));
                    gradient(dc, rect(410, r.top, r.right, r.bottom), rgb(76, 57, 89), rgb(32, 35, 59));
                    fill(dc, rect(r.left, r.top, r.left + 4, r.bottom), PINK);
                } else {
                    fill(dc, rect(r.left, r.bottom - 1, r.right, r.bottom), BORDER);
                }
                let end = key_box.map_or(r.right - 16, |key| key.left - 12);
                let code_width = measure_text(dc, tiny, &row.value, 460, DT_SINGLELINE).right.min(460);
                let left = if row.value.is_empty() { end } else { end - code_width };
                text(
                    dc,
                    if active { bold } else { body },
                    &row.name,
                    rect(41, r.top, left - 16, r.bottom),
                    color,
                    sl,
                );
                text(
                    dc,
                    tiny,
                    &row.value,
                    rect(left, r.top, end, r.bottom),
                    if active { LABEL } else { MUTED },
                    sl | DT_RIGHT,
                );
            }
            if let (Some(key), Some(area)) = (key, key_box) {
                rounded(dc, area, dim, HI, 10);
                center(tiny, key, area, CYAN);
            }
        }
        if total > count {
            let height = PREVIEW - LIST - 8;
            let size = (height * count as i32 / total as i32).max(12);
            let y =
                LIST + 4 + (height - size) * frame.first.min(total - count) as i32 / (total - count) as i32;
            rounded(dc, rect(1160, y, 1165, y + size), dim, rgb(105, 83, 132), 5);
        }

        let image = rect(35, 538, 204, 646);
        rounded(dc, image, BORDER, image_bg, 10);
        picture(rect(36, 539, 203, 645), catalog.photo.as_deref(), !has_selection);
        if has_selection {
            let title = if frame.detail.is_empty() {
                selected.map_or("", |row| row.name.as_str())
            } else {
                &frame.detail
            };
            let code = selected.map_or("", |row| row.value.as_str());
            let code_width = measure_text(dc, tiny, code, 276, DT_SINGLELINE).right.min(276);
            let width = measure_text(dc, bold, title, 760, DT_SINGLELINE).right.min(748 - code_width);
            text(dc, bold, title, rect(220, 530, 222 + width, 556), TEXT, sl);
            text(dc, tiny, code, rect(234 + width, 533, 981, 556), MUTED, sl);
            if catalog.facts.is_empty() {
                text(
                    dc,
                    tiny,
                    tr("暂无已核对的参数", "No verified details"),
                    rect(220, 563, 978, 611),
                    LABEL,
                    sl,
                );
            }
            // 行距和数值起点只由固定字段的标签决定。
            let line = 20;
            for (i, (label, value)) in catalog.facts.iter().take(12).enumerate() {
                let x = 220 + (i % 3) as i32 * 259;
                let y = 557 + (i / 3) as i32 * line;
                let w = measure_text(dc, tiny, label, 156, DT_SINGLELINE).right.min(156);
                let color = if value == tr("暂无信息", "No information") { MUTED } else { TEXT };
                text(dc, tiny, label, rect(x, y, x + w + 1, y + line), MUTED, sl);
                text(dc, tiny, value, rect(x + w + 8, y, x + 245, y + line), color, sl);
            }
            text(dc, tiny, &catalog.origin, rect(220, 637, 981, 657), MUTED, sl);
        } else {
            text(dc, bold, no_results, rect(220, 538, 978, 646), LABEL, sl);
        }
        let enabled = has_selection && selected.is_none_or(|row| row.enabled);
        if enabled {
            gradient(dc, APPLY, PINK, CYAN);
        } else {
            rounded(dc, APPLY, BORDER, HI, 10);
        }
        center(midbold, &catalog.confirm, APPLY, if enabled { BG } else { MUTED });
        let shortcut =
            frame.shortcut.as_ref().filter(|_| has_selection).and_then(|(_, name)| name.as_deref());
        let bind = shortcut
            .map_or_else(|| tr("K   设置快捷键", "K   Set shortcut").to_owned(), |key| format!("K   {key}"));
        let can_bind = has_selection && frame.shortcut.is_some();
        rounded(dc, CONFIGURE, if can_bind { dim } else { BORDER }, HI, 10);
        center(tiny, &bind, CONFIGURE, if can_bind { TEXT } else { MUTED });
        fill(dc, rect(25, HINTS, 1155, HINTS + 1), BORDER);
        let hints = if catalog.searching {
            tr("Enter 完成搜索    Esc 取消", "Enter Finish search    Esc Cancel")
        } else if grid {
            tr(
                "↑ ↓ 浏览    ← → 图片列    Enter 确认    Esc 返回",
                "↑ ↓ Browse    ← → Column    Enter Confirm    Esc Back",
            )
        } else if catalog.kind == Some(true) {
            tr("↑ ↓ 浏览    ← → 切换类别    Enter 确认    Esc 返回", "↑ ↓ Browse    ← → Class    Enter Confirm    Esc Back")
        } else {
            tr("↑ ↓ 浏览    Enter 确认    Esc 返回", "↑ ↓ Browse    Enter Confirm    Esc Back")
        };
        text(dc, small, hints, rect(677, HINTS, 1145, 699), MUTED, sl | DT_RIGHT);
        text(dc, small, &frame.note, rect(35, HINTS, 669, 699), WARN, sl);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(grid: bool) -> Frame {
        let rows = ["霓虹", "彗星", "公路之王", "浪潮", "飞驰", "日蚀", "晨星", "星夜"]
            .into_iter()
            .take(catalog_capacity(1080, grid))
            .enumerate()
            .map(|(i, name)| Row {
                name: name.into(),
                value: format!("model_{i:02}"),
                enabled: true,
                on: false,
            })
            .collect();
        Frame {
            height: 1080,
            rows,
            first: 6,
            picked: 7,
            total: 21,
            row_keys: vec![None, Some("Ctrl+K".into())],
            shortcut: Some((23, Some("Ctrl+K".into()))),
            tabs: ["玩家", "角色", "载具", "物品", "传送", "地点", "世界", "设置", "关于"]
                .map(str::to_owned)
                .to_vec(),
            tab: Some(2),
            breadcrumb: "载具".into(),
            title: "生成载具".into(),
            balance: "21 / 55 项".into(),
            note: "选择一个条目查看详情".into(),
            catalog: Some(CatalogFrame {
                grid,
                group: Some("全部".into()),
                confirm: "生成载具".into(),
                facts: [
                    ("车型", "跑车"),
                    ("座位", "2"),
                    ("驱动", "后驱"),
                    ("档位", "6"),
                    ("质量", "1,350 kg"),
                    ("燃料", "汽油"),
                ]
                .map(|(k, v)| (k.into(), v.into()))
                .to_vec(),
                origin: "车辆配置".into(),
                ..Default::default()
            }),
            ..Default::default()
        }
    }
    fn hit(frame: &Frame, r: RECT) -> Option<Target> {
        super::super::target(frame, (r.left + r.right) / 2, (r.top + r.bottom) / 2)
    }
    #[test]
    fn catalog_hit_areas_follow_visible_rows_and_keep_controls_separate() {
        for grid in [false, true] {
            let mut f = sample(grid);
            for height in [720, 1080, 1440, 2160] {
                f.height = height;
                assert_eq!(catalog_capacity(height, grid), if grid { 6 } else { 8 });
                for i in 0..f.rows.len() {
                    let item = area(grid, i);
                    assert!(item.bottom <= PREVIEW);
                    assert_eq!(hit(&f, item), Some(Target::Row(6 + i)));
                }
                assert_eq!(hit(&f, key_area(area(grid, 1), "Ctrl+K", grid)), Some(Target::Key(7)));
                assert_eq!(hit(&f, GROUP), Some(Target::CatalogGroup));
                assert_eq!(hit(&f, QUERY), Some(Target::CatalogQuery));
                assert_eq!(hit(&f, mode(!grid)), Some(Target::CatalogMode(!grid)));
                assert_eq!(hit(&f, APPLY), Some(Target::CatalogApply));
                assert_eq!(hit(&f, CONFIGURE), Some(Target::Configure(23)));
                if grid {
                    assert_eq!(super::super::target(&f, area(true, 0).right + 3, LIST + 36), None);
                }
            }
            f.rows.truncate(2);
            assert_eq!(hit(&f, area(grid, 2)), None);
            f.rows[1].enabled = false;
            assert_eq!(hit(&f, APPLY), None);
            f.rows.clear();
            let c = f.catalog.as_mut().unwrap();
            c.group = None;
            c.kind = Some(true);
            assert_eq!(hit(&f, APPLY), None);
            assert_eq!(hit(&f, CONFIGURE), None);
            assert_eq!(hit(&f, kind(false)), Some(Target::CatalogKind(false)));
            assert_eq!(hit(&f, kind(true)), Some(Target::CatalogKind(true)));
            f.picker = Some((15, vec![String::new(); 16]));
            for i in 0..16 {
                let r = option(16, i);
                assert!(r.top > 0 && r.bottom < 700);
                assert_eq!(hit(&f, r), Some(Target::Option(i)));
            }
            assert_eq!(hit(&f, picker_cancel(16)), Some(Target::Back));
            assert_eq!(hit(&f, QUERY), None);
        }
    }
    #[test]
    fn catalog_validates_bmp_rows_before_drawing() {
        let mut bytes = bitmap();
        assert_eq!(Thumbnail::parse(bytes.clone()).unwrap().pixels.len(), 24);
        assert!(Thumbnail::parse(bytes[..53].to_owned()).is_none());
        assert!(Thumbnail::parse(bytes[..77].to_owned()).is_none());
        bytes[30] = 1;
        assert!(Thumbnail::parse(bytes.clone()).is_none());
        bytes[30] = 0;
        bytes[28] = 32;
        bytes[22..26].copy_from_slice(&(-2i32).to_le_bytes());
        assert_eq!(Thumbnail::parse(bytes.clone()).unwrap().info.bmiHeader.biHeight, -2);
        bytes[22..26].copy_from_slice(&i32::MIN.to_le_bytes());
        assert!(Thumbnail::parse(bytes).is_none());
    }
    fn bitmap() -> Vec<u8> {
        // 三像素宽的 24 位位图，每行补齐到十二字节。
        let mut bytes = vec![0; 54];
        bytes[0..2].copy_from_slice(b"BM");
        bytes[2] = 78;
        bytes[10] = 54;
        bytes[14] = 40;
        bytes[18] = 3;
        bytes[22] = 2;
        bytes[26] = 1;
        bytes[28] = 24;
        bytes.extend([0u8, 255, 0].repeat(8));
        bytes
    }
    #[test]
    fn catalog_uses_the_same_cached_image_for_card_and_preview_at_game_scale() {
        let mut frame = sample(true);
        let path = PathBuf::from("sample-cached.bmp");
        let c = frame.catalog.as_mut().unwrap();
        c.photo = Some(path.clone());
        c.photos = vec![None, Some(path.clone())];
        IMAGES.with_borrow_mut(|images| {
            images.push_front(Cached {
                path,
                loaded: std::time::Instant::now(),
                image: Thumbnail::parse(bitmap()),
            })
        });
        for height in [720, 1080, 1440] {
            frame.height = height;
            let (w, h) = test_dimensions(&frame);
            // SAFETY: 离屏 DC 与位图均在测试线程创建和释放，使用正式渲染路径及实际缩放。
            unsafe {
                let dc = CreateCompatibleDC(std::ptr::null_mut());
                assert!(!dc.is_null());
                let mut info = BITMAPINFO::default();
                info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
                info.bmiHeader.biWidth = w;
                info.bmiHeader.biHeight = -h;
                info.bmiHeader.biPlanes = 1;
                info.bmiHeader.biBitCount = 32;
                let mut pixels = std::ptr::null_mut();
                let bitmap =
                    CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut pixels, std::ptr::null_mut(), 0);
                assert!(!bitmap.is_null());
                let old = SelectObject(dc, bitmap);
                draw_for_test(dc, &frame);
                let colors = [(590, 246), (118, 592), (80, 225)]
                    .map(|(x, y)| GetPixel(dc, x * w / WIDTH, y * h / 700));
                SelectObject(dc, old);
                DeleteObject(bitmap);
                DeleteDC(dc);
                assert_eq!(colors[0], rgb(0, 255, 0));
                assert_eq!(colors[1], rgb(0, 255, 0));
                assert_ne!(colors[2], rgb(0, 255, 0));
            }
        }
        IMAGES.with_borrow_mut(|images| images.clear());
    }
    #[test]
    fn catalog_offscreen_render() {
        let path = std::env::var_os("MANDYMENU_V23_CATALOG_SHOTS").map(PathBuf::from);
        for grid in [false, true] {
            let mut f = sample(grid);
            let draw =
                |frame: &Frame, name: &str| super::super::tests::draw_snapshot(frame, path.as_deref(), name);
            draw(&f, if grid { "catalog-grid.bmp" } else { "catalog-list.bmp" });
            if !grid {
                f.catalog.as_mut().unwrap().facts.extend(
                    [
                        ("加速评分", "8.5/10"),
                        ("公路操控", "9/10"),
                        ("越野操控", "5/10"),
                        ("强度评分", "5/10"),
                        ("单机现金目录价", "$1,280,000"),
                    ]
                    .map(|(k, v)| (k.into(), v.into())),
                );
                draw(&f, "catalog-specs.bmp");
                f.picker = Some((7, (0..16).map(|i| format!("类别 {i}")).collect()));
                draw(&f, "catalog-picker.bmp");
                f.picker = None;
                f.rows.clear();
                f.first = 0;
                f.total = 0;
                f.balance = "0 / 55 项".into();
                f.shortcut = None;
                let c = f.catalog.as_mut().unwrap();
                c.query = "missing".into();
                c.searching = true;
                draw(&f, "catalog-empty.bmp");
            }
        }
    }
}
