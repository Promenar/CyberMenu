//! CyberMenu 的无焦点 Direct2D 分层覆盖层。窗口线程处理高刷主题动效、即时 Hover 与绘制，游戏操作由菜单 tick 执行。
use std::cell::Cell;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetCapture, ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

#[path = "overlay_catalog_v23.rs"]
mod catalog;
pub(crate) use catalog::{CatalogFrame, catalog_capacity};

#[path = "overlay_police_v262.rs"]
mod police_hud;
pub(crate) use police_hud::{
    PoliceHud, PoliceHudPhase, PoliceReadings, current_police_hud, publish_police_hud, set_esp_wings_suppress,
};

#[path = "overlay_esp_v1.rs"]
mod esp_hud;

#[path = "overlay_f4_v2.rs"]
mod f4;

#[path = "overlay_npc_quick.rs"]
mod npc_quick;
pub(crate) use npc_quick::NpcQuickFrame;

#[path = "overlay_wardrobe_camera.rs"]
mod wardrobe_camera;
pub(crate) use wardrobe_camera::{
    CameraPreset, take_delta as wardrobe_camera_delta, take_preset as wardrobe_camera_preset,
};

pub(crate) const TAB_ORDER: [usize; 10] = [0, 1, 2, 3, 4, 5, 6, 9, 7, 8];
const NAV_AREAS: [usize; 12] = [0, 1, 3, 4, 5, 6, 7, 8, 12, 9, 10, 11];
const MENU_NAME: &str = "CyberMenu";
const PAD_LOGICAL: f32 = 28.0;

fn tab_indices(total: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..total).map(move |pos| {
        if total == TAB_ORDER.len() { (TAB_ORDER[pos], TAB_ORDER[pos]) }
        else if total == NAV_AREAS.len() { (pos, NAV_AREAS[pos]) }
        else { (pos, pos) }
    })
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub name: String,
    pub value: String,
    pub enabled: bool,
    pub on: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Control {
    Switch(bool),
    SwitchWithStatus(bool),
    Value(usize, usize),
    Sub,
    Stop,
    Info,
    #[default]
    Run,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Sight {
    pub width: i32,
    pub height: i32,
    pub failed: bool,
    pub selected: Option<(u32, u64, f32, [i32; 4])>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Frame {
    pub f4: Option<F4Frame>,
    pub catalog: Option<CatalogFrame>,
    pub sight: Option<Sight>,
    pub npc_quick: Option<NpcQuickFrame>,
    pub height: i32,
    pub total: usize,
    pub controls: Vec<Control>,
    pub persistence: String,
    pub balance: String,
    pub picker: Option<(usize, Vec<String>)>,
    pub revision: u64,
    pub english: bool,
    pub menu_theme: u8,
    pub esp_theme: u8,
    pub active_count: usize,
    pub tabs: Vec<String>,
    pub tab: Option<usize>,
    pub breadcrumb: String,
    pub title: String,
    pub mode: Mode,
    pub rows: Vec<Row>,
    pub first: usize,
    pub picked: usize,
    pub detail: String,
    pub note: String,
    pub shortcut: Option<(usize, Option<String>)>,
    pub row_keys: Vec<Option<String>>,
    pub editor: Option<Editor>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct F4Frame {
    pub appearance_preview: bool,
    pub wardrobe: Option<WardrobeFrame>,
    pub body_slider: Option<BodySliderFrame>,
    pub swap_picker: Option<SwapPickerFrame>,
    pub appearance_name: Option<AppearanceNameFrame>,
    pub empty: Option<(String, String)>,
    pub npc: Option<NpcHistoryFrame>,
    pub gun_filters:bool,
    pub ids: Vec<String>,
    pub confirm: Option<(String,String)>,
    pub groups: Vec<String>,
    pub group: usize,
    pub tags: Vec<String>,
    pub pinned: Vec<bool>,
    pub native_favoriteable: Vec<bool>,
    pub hidden: Vec<bool>,
    pub search: Option<String>,
    pub native_search: bool,
    pub receipt: String,
    pub police_summary: Option<F4PoliceSummary>,
    pub native_summary: bool,
    pub hide_enabled: bool,
    pub subpage: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct WardrobeFrame {
    pub tab: usize,
    pub filters: bool,
    pub filter: usize,
    pub can_keep: bool,
    pub can_cancel: bool,
    pub can_save: bool,
    pub preset_id: Option<u64>,
    pub actor: String,
    pub body_snapshot: Option<bool>,
    pub categories: Vec<(String,bool)>,
}

pub(crate) const BODY_SLIDER_CAPACITY: usize = 8;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct BodySliderFrame {
    pub lead: String,
    pub groups: Vec<String>,
    pub group: usize,
    pub rows: Vec<BodySliderRow>,
    pub selected: usize,
    pub first: usize,
    pub dirty: bool,
    pub ready: bool,
    pub status: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct BodySliderRow {
    pub id: usize,
    pub name: String,
    pub min: i32,
    pub max: i32,
    pub value: i32,
    pub enabled: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct F4PoliceSummary {
    pub title: String,
    pub metrics: Vec<(String, String)>,
    pub detail: String,
}

impl F4Frame {
    fn docked_preview(&self) -> bool {
        self.appearance_preview || self.body_slider.is_some()
    }
    pub(crate) fn summary_height(&self) -> i32 {
        if let Some(summary) = &self.police_summary {
            if summary.metrics.is_empty() { 88 } else if self.native_summary { 118 } else { 152 }
        } else if !self.receipt.is_empty() || self.gun_filters { 48 } else { 0 }
    }
    pub(crate) fn row_capacity(&self) -> usize {
        if self.wardrobe.is_some() { return 7; }
        ((576 - 138 - self.summary_height()) / 50).max(1) as usize
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct AppearanceNameFrame {
    pub native_limit: Option<usize>,
    pub title: String,
    pub description: String,
    pub draft: String,
    pub message: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct SwapPickerFrame {
    pub lead: u8,
    pub query: String,
    pub count: usize,
    pub top: usize,
    pub rows: Vec<(String, String, bool)>,
    pub selected: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct NpcHistoryFrame {
    pub favorites: bool,
    pub read_count: usize,
    pub favorite_count: usize,
    pub shortcut: Option<String>,
    pub rows: Vec<NpcHistoryRow>,
    pub selected: Option<NpcHistoryRow>,
    pub focus: usize,
    pub rename: Option<NpcRenameFrame>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct NpcHistoryRow {
    pub name: String,
    pub model: String,
    pub appearance: String,
    pub status: String,
    pub favorite: bool,
    pub favorite_name: String,
    pub model_only: bool,
    pub live: bool,
    pub can_clone: bool,
    pub can_switch: bool,
    pub can_favorite: bool,
    pub can_rename: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct NpcRenameFrame {
    pub draft: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Editor {
    pub title: String,
    pub previous: String,
    pub draft: String,
    pub draft_is_key: bool,
    pub draft_active: bool,
    pub message: String,
    pub buttons: [(String, bool); 3],
    pub focus: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum Mode {
    #[default]
    Rows,
    Toast,
    NpcQuick,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Target {
    WardrobeTab(usize),
    WardrobeFilter(usize),
    WardrobeCategory(usize),
    WardrobeKeep,
    WardrobeCancel,
    WardrobeSave,
    WardrobeBind,
    WardrobeBody,
    BodyGroup(usize),
    BodySliderValue(usize, i32),
    BodyReset(usize),
    BodyResetAll,
    BodyApply,
    BodyCancel,
    SwapPickerChoice(usize),
    SwapPickerQuery,
    SwapPickerClear,
    SwapPickerCancel,
    SwapPickerApply,
    NpcQuick(usize),
    NpcTab(bool),
    NpcClone(usize),
    NpcSwitch(usize),
    NpcFavorite(usize),
    NpcRename(usize),
    NpcBind,
    NpcRenameSave,
    NpcRenameCancel,
    CatalogMode(bool),
    CatalogQuery,
    CatalogBack,
    CatalogGroup,
    CatalogKind(bool),
    CatalogApply,
    Tab(usize),
    Row(usize),
    Language,
    Breadcrumb(usize),
    Configure(usize),
    BindingDraft,
    BindingButton(usize),
    ActivePill,
    Close,
    Back,
    Empty,
    Key(usize),
    Step(bool),
    Group(usize),
    Pin(usize),
    Hide(usize),
    Search,
    Adjust(usize, bool),
    Option(usize),
    Scroll(bool),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Pointer {
    pub revision: u64,
    pub target: Target,
    pub click: bool,
}

struct Display {
    requested: Option<Frame>,
    painted: Option<Frame>,
    pointer: Option<Pointer>,
    dirty: bool,
    down: Option<(u64, Target)>,
    body_drag: Option<usize>,
}

// 动画只影响画面。关闭、失焦和切换弹窗时的按键归属不等待淡出。
#[derive(Default)]
struct Motion {
    at: Option<std::time::Instant>,
    alpha: u8,
    open_t: f32,
    closing: bool,
    closing_frame: Option<Frame>,
    switches: Vec<(String, u8)>,
    animate: bool,
    f4_section: Option<(Option<usize>, usize, bool, String)>,
    f4_level: u8,
    f4_focus: Option<(usize, i32)>,
}
impl Motion {
    fn approach(value: u8, target: u8, step: u8) -> u8 {
        if value < target {
            value.saturating_add(step).min(target)
        } else {
            value.saturating_sub(step).max(target)
        }
    }
    fn open_duration_ms(frame: &Frame) -> f32 {
        if frame.mode == Mode::Toast || frame.sight.is_some() || frame.mode == Mode::NpcQuick {
            110.0
        } else {
            match frame.menu_theme {
                crate::menu_d2d::THEME_OBSIDIAN => 155.0,
                crate::menu_d2d::THEME_VICE => 135.0,
                _ => 175.0,
            }
        }
    }
    fn close_duration_ms(frame: Option<&Frame>) -> f32 {
        let Some(f) = frame else { return 100.0; };
        if f.mode == Mode::Toast || f.sight.is_some() || f.mode == Mode::NpcQuick {
            90.0
        } else {
            match f.menu_theme {
                crate::menu_d2d::THEME_OBSIDIAN => 115.0,
                crate::menu_d2d::THEME_VICE => 100.0,
                _ => 125.0,
            }
        }
    }
    fn update(&mut self, frame: Option<&Frame>, now: std::time::Instant) -> bool {
        let prev = self.at.replace(now);
        if prev.is_none() {
            let mut enabled = 0i32;
            // SAFETY: SPI_GETCLIENTAREAANIMATION 写入一个本地 BOOL。
            self.animate = unsafe {
                SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, std::ptr::from_mut(&mut enabled).cast(), 0)
                    != 0
            } && enabled != 0;
        }
        let ms = prev.map_or(16, |t| now.saturating_duration_since(t).as_millis().clamp(1, 50));
        let dt_ms = ms as f32;
        let step = if self.animate { (ms * 248 / 190).max(1) as u8 } else { 255 };
        let alpha_target: u8 = frame.map_or(0, |f| if f.f4.is_some() && f.sight.is_none() { 230 } else { 248 });
        let old_t = self.open_t;
        if let Some(f) = frame {
            self.closing = false;
            self.closing_frame = Some(f.clone());
            if self.animate {
                self.open_t = (self.open_t + dt_ms / Self::open_duration_ms(f)).min(1.0);
            } else {
                self.open_t = 1.0;
            }
            self.alpha = (self.open_t * f32::from(alpha_target)).round() as u8;
        } else {
            self.closing = true;
            if self.animate && self.closing_frame.is_some() {
                self.open_t = (self.open_t - dt_ms / Self::close_duration_ms(self.closing_frame.as_ref())).max(0.0);
            } else {
                self.open_t = 0.0;
            }
            let base_alpha = self.closing_frame.as_ref().map_or(248.0, |f| if f.f4.is_some() && f.sight.is_none() { 230.0 } else { 248.0 });
            self.alpha = (self.open_t * base_alpha).round() as u8;
            if self.open_t <= 0.001 {
                self.open_t = 0.0;
                self.alpha = 0;
                self.closing_frame = None;
            }
            self.f4_section = None;
            self.f4_focus = None;
            return (old_t - self.open_t).abs() > 0.0005;
        }
        let Some(f) = frame else { unreachable!() };
        let mut repaint = (old_t - self.open_t).abs() > 0.0005;
        let section = f.f4.as_ref().map(|state| {
            (f.tab, state.body_slider.as_ref().map_or(state.group, |body| body.group), state.search.is_some(), if state.subpage || state.body_slider.is_some() { f.title.clone() } else { String::new() })
        });
        let section_changed = self.f4_section != section;
        if section.is_some() && self.f4_section.is_some() && section_changed && self.animate {
            self.f4_level = 174;
        }
        self.f4_section = section;
        let f4_step = if self.animate { (ms * 81 / 160).max(1) as u8 } else { 255 };
        let level = Self::approach(self.f4_level, 255, f4_step);
        repaint |= self.f4_section.is_some() && self.f4_level != level;
        self.f4_level = level;
        // 当前列表内连续移动游标；换分类、跨页滚动和减少动态时直接对齐。
        let next_focus = f.f4.as_ref().and_then(|state| f4::focus_target(f, state));
        let focus = match (self.f4_focus, next_focus) {
            (Some((old_first, old_y)), Some((first, target)))
                if self.animate && !section_changed && old_first == first && (target - old_y).abs() <= 150 => {
                    let difference = target - old_y;
                    let amount = ((difference.abs() * ms as i32 + 69) / 70).max(1).min(difference.abs());
                    Some((first, old_y + difference.signum() * amount))
                }
            (_, value) => value,
        };
        repaint |= focus != self.f4_focus;
        self.f4_focus = focus;
        self.switches.resize_with(f.rows.len(), Default::default);
        for (i, (label, level)) in self.switches.iter_mut().enumerate() {
            let Some(Control::Switch(on) | Control::SwitchWithStatus(on)) = f.controls.get(i) else {
                label.clear();
                continue;
            };
            let target = if *on { 248 } else { 0 };
            if *label != f.rows[i].name {
                label.clone_from(&f.rows[i].name);
                *level = target;
            } else {
                let next = Self::approach(*level, target, step);
                repaint |= *level != next;
                *level = next;
            }
        }
        repaint
    }
}
static MOTION: Mutex<Motion> = Mutex::new(Motion {
    at: None,
    alpha: 0,
    open_t: 0.0,
    closing: false,
    closing_frame: None,
    switches: Vec::new(),
    animate: false,
    f4_section: None,
    f4_level: 255,
    f4_focus: None,
});

static DISPLAY: Mutex<Display> =
    Mutex::new(Display { requested: None, painted: None, pointer: None, dirty: false, down: None, body_drag: None });
static OVERLAY: AtomicUsize = AtomicUsize::new(0);
static GAME: AtomicUsize = AtomicUsize::new(0);
static POINTER_OWNER: AtomicUsize = AtomicUsize::new(0);
static VISIBLE: AtomicBool = AtomicBool::new(false);
static INTERACTIVE: AtomicBool = AtomicBool::new(false);
static BINDING_CAPTURE: AtomicBool = AtomicBool::new(false);
static FAST_TIMER: AtomicBool = AtomicBool::new(false);
static PLACED: Mutex<[i32; 4]> = Mutex::new([0; 4]);
static PAD_PHYS: Mutex<(i32, i32)> = Mutex::new((0, 0));
static HOVER_TARGET: Mutex<Option<Target>> = Mutex::new(None);
static SOFTWARE_CURSOR: Mutex<Option<(i32, i32)>> = Mutex::new(None);
thread_local! {
    static MENU_RAISED: Cell<bool> = const { Cell::new(false) };
}
pub(crate) fn publish(frame: Option<Frame>) {
    let mut display = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if display.requested != frame {
        if let Some(next) = frame.as_ref() {
            display.cancel_moved_rows(next);
        }
        display.requested = frame;
        display.dirty = true;
    }
    if display.requested.is_none() {
        display.pointer = None;
        display.down = None;
        display.body_drag = None;
    }
}

// 键盘确认与鼠标一样，必须执行已绘制的动态行身份。
pub(crate) fn painted_f4_row(selection: usize) -> Option<(u64, String)> {
    let display = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let frame = display.painted.as_ref()?;
    if frame.picked != selection { return None; }
    let local = selection.checked_sub(frame.first)?;
    Some((frame.revision, frame.f4.as_ref()?.ids.get(local)?.clone()))
}

pub(crate) fn painted_f4_row_at(index: usize) -> Option<(u64, String)> {
    let display = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let frame = display.painted.as_ref()?;
    let local = index.checked_sub(frame.first)?;
    Some((frame.revision, frame.f4.as_ref()?.ids.get(local)?.clone()))
}

pub(crate) fn hovered_target() -> Option<Target> {
    *HOVER_TARGET.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[cfg(test)]
pub(crate) fn set_hovered_target_for_test(target: Option<Target>) {
    *HOVER_TARGET.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = target;
}

pub(crate) fn painted_revision(selection: Option<usize>) -> Option<u64> {
    DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner).painted_revision(selection)
}

impl Target {
    pub(crate) fn f4_index(self) -> Option<usize> {
        match self {
            Self::Hide(i) | Self::Pin(i) | Self::Row(i) | Self::Key(i) | Self::Adjust(i, _) | Self::Configure(i)
            | Self::NpcClone(i) | Self::NpcSwitch(i) | Self::NpcFavorite(i) | Self::NpcRename(i) => Some(i),
            _ => None,
        }
    }
}

pub(crate) fn pointer() -> (Option<Pointer>, Option<String>) {
    DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take_pointer()
}

static KEY_OWNER: AtomicUsize = AtomicUsize::new(0);

pub(crate) fn keyboard_active() -> bool {
    KEY_OWNER.load(Ordering::Acquire) != 0
}

pub(crate) fn host_busy() -> bool {
    // SAFETY: 宿主发布在当前进程前台窗口的标志，不读取窗口以外的地址。
    foreground_game()
        .is_some_and(|hwnd| unsafe { !GetPropA(hwnd, c"Darner.SettingsInput".as_ptr().cast()).is_null() })
}

pub(crate) fn publish_bindings(table: [u64; 8]) {
    static LAST: Mutex<(usize, [u64; 8])> = Mutex::new((0, [0; 8]));
    let Some(hwnd) = foreground_game() else { return };
    let mut last = LAST.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if *last == (hwnd as usize, table) {
        return;
    }
    crate::menu_keys::set_shortcuts(table);
    for (name, word) in [
        c"MandyMenu.Chords0",
        c"MandyMenu.Chords1",
        c"MandyMenu.Chords2",
        c"MandyMenu.Chords3",
        c"MandyMenu.Chords4",
        c"MandyMenu.Chords5",
        c"MandyMenu.Chords6",
        c"MandyMenu.Chords7",
    ]
    .into_iter()
    .zip(table)
    {
        // SAFETY: 同进程窗口上仅传递位值，消费端不解析为地址。
        unsafe {
            if word == 0 {
                RemovePropA(hwnd, name.as_ptr().cast());
            } else if SetPropA(hwnd, name.as_ptr().cast(), word as HWND) == 0 {
                return;
            }
        }
    }
    *last = (hwnd as usize, table);
}

pub(crate) fn keyboard_owner(open: bool, busy: bool) {
    let old = KEY_OWNER.load(Ordering::Acquire);
    let next = if open { foreground_game().map_or(old, |hwnd| hwnd as usize) } else { 0 };
    // 切回游戏时，其他窗口仍按着的移动键先等到松开。
    crate::menu_keys::capture(next != 0 || busy || !focused());
    if old == next {
        return;
    }
    let prop = c"MandyMenu.Input".as_ptr().cast();
    // SAFETY: 只在自己的游戏窗口设置输入标志。和鼠标所有权分离，关闭时无需等到下次重绘。
    unsafe {
        if old != 0 {
            let hwnd = old as HWND;
            let mut pid = 0;
            if GetWindowThreadProcessId(hwnd, &mut pid) != 0 && pid == GetCurrentProcessId() {
                if next == 0 {
                    // 把本帧按键交给 Darner，即使在两次宿主轮询之间按下 Esc 也不会触发暂停。
                    let mut bits = [0usize; 4];
                    for vk in 8..=254 {
                        if windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(vk as i32) < 0 {
                            bits[vk / 64] |= 1 << (vk % 64);
                        }
                    }
                    for (name, mask) in [c"MandyMenu.VK0", c"MandyMenu.VK1", c"MandyMenu.VK2", c"MandyMenu.VK3"]
                        .into_iter()
                        .zip(bits)
                    {
                        if mask != 0 {
                            SetPropA(hwnd, name.as_ptr().cast(), mask as HWND);
                        } else {
                            RemovePropA(hwnd, name.as_ptr().cast());
                        }
                    }
                    SetPropA(hwnd, c"MandyMenu.Release".as_ptr().cast(), hwnd);
                }
                RemovePropA(hwnd, prop);
            }
        }
        let installed = next != 0 && SetPropA(next as HWND, prop, next as HWND) != 0;
        KEY_OWNER.store(if installed { next } else { 0 }, Ordering::Release);
    }
}

pub(crate) fn capture_active() -> bool {
    INTERACTIVE.load(Ordering::Acquire)
        && VISIBLE.load(Ordering::Acquire)
        && foreground_game().is_some_and(|hwnd| hwnd as usize == GAME.load(Ordering::Acquire))
        && DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner).requested.as_ref().is_some_and(|frame| frame.mode != Mode::Toast)
}

pub(crate) fn set_binding_capture(active: bool) {
    BINDING_CAPTURE.store(active, Ordering::Release);
}

pub(crate) fn binding_capture() -> bool {
    BINDING_CAPTURE.load(Ordering::Acquire) && focused()
}

const WM_MOUSE_LEAVE: u32 = 0x02A3;
const WIDTH: i32 = 1180;
const APPEARANCE_WIDTH: i32 = 640;
const KEY_COLOR: u32 = rgb(1, 2, 3);

fn remaining_monitor_dpi_scale(game: HWND, logical_height: i32) -> f64 {
    if game.is_null() || logical_height <= 0 {
        return 1.0;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetThreadDpiAwarenessContext(context: isize) -> isize;
    }
    #[link(name = "shcore")]
    unsafe extern "system" {
        fn GetDpiForMonitor(hmonitor: HMONITOR, dpi_type: u32, dpi_x: *mut u32, dpi_y: *mut u32) -> i32;
    }
    const PER_MONITOR_V2: isize = -4;
    const MDT_EFFECTIVE_DPI: u32 = 0;
    // SAFETY: 临时切换线程 DPI 上下文查询显示器有效 DPI 与真实物理客户区，并立即恢复原上下文，避免 DWM 重复放大。
    unsafe {
        let prev = SetThreadDpiAwarenessContext(PER_MONITOR_V2);
        let mon = MonitorFromWindow(game, MONITOR_DEFAULTTONEAREST);
        let (mut dx, mut dy) = (96u32, 96u32);
        let got_dpi = !mon.is_null() && GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) >= 0 && dy >= 96;
        let mut phys = RECT::default();
        let got_phys = GetClientRect(game, &mut phys) != 0 && phys.bottom > 0;
        if prev != 0 {
            SetThreadDpiAwarenessContext(prev);
        }
        if !got_dpi {
            return 1.0;
        }
        let monitor_scale = f64::from(dy) / 96.0;
        let dwm_stretch = if got_phys {
            (f64::from(phys.bottom) / f64::from(logical_height)).clamp(1.0, 4.0)
        } else {
            1.0
        };
        (monitor_scale / dwm_stretch).clamp(1.0, 3.0)
    }
}

fn panel_size_for_dpi(width: i32, height: i32, dpi_scale: f64) -> (i32, i32) {
    let h = if height == 0 { 1080 } else { height };
    let res_k = f64::from((h * 117 / 1080).clamp(95, 350)) / 117.;
    let dpi_k = if dpi_scale.is_finite() && dpi_scale > 1.01 {
        dpi_scale.clamp(1.0, 3.0)
    } else {
        0.0
    };
    let k = res_k
        .max(dpi_k)
        .min(f64::from(width - 28) / f64::from(WIDTH))
        .min(f64::from(h - 78) / 700.);
    ((f64::from(WIDTH) * k).round() as i32, (700. * k).round() as i32)
}

#[cfg(test)]
fn panel_size(width: i32, height: i32) -> (i32, i32) {
    panel_size_for_dpi(width, height, 1.0)
}

fn appearance_panel_size_for_dpi(width: i32, height: i32, dpi_scale: f64) -> (i32, i32) {
    let (_, normal_height) = panel_size_for_dpi(width, height, dpi_scale);
    let scale = (f64::from(normal_height) / 700.)
        .min(f64::from(width * 35 / 100) / f64::from(APPEARANCE_WIDTH));
    ((f64::from(APPEARANCE_WIDTH) * scale).round() as i32, (700. * scale).round() as i32)
}

#[cfg(test)]
fn appearance_panel_size(width: i32, height: i32) -> (i32, i32) {
    appearance_panel_size_for_dpi(width, height, 1.0)
}

pub(crate) fn scene_pointer() -> Option<[i32; 4]> {
    let hwnd = foreground_game()?;
    let mut p = POINT::default();
    let mut bounds = RECT::default();
    // SAFETY: 仅获取前台游戏客户区内的位置。
    unsafe {
        if GetCursorPos(&mut p) == 0
            || ScreenToClient(hwnd, &mut p) == 0
            || GetClientRect(hwnd, &mut bounds) == 0
            || bounds.right < 480
            || bounds.bottom < 360
        {
            return None;
        }
    }
    Some([p.x, p.y, bounds.right, bounds.bottom])
}

pub(crate) fn painted_npc(revision: u64) -> Option<(u32, u64)> {
    let display = DISPLAY.lock().ok()?;
    let frame = display.painted.as_ref()?;
    if frame.revision != revision {
        return None;
    }
    frame.sight.as_ref()?.selected.map(|(handle, model, ..)| (handle, model))
}
const TOAST_WIDTH: i32 = 498;
const TOAST_HEIGHT: i32 = 40;
#[cfg(test)]
const ROW_TOP: i32 = 141;
#[cfg(test)]
const ROW_STEP: i32 = 44;
#[cfg(test)]
const ROW_HEIGHT: i32 = ROW_STEP;
#[cfg(test)]
const HEIGHT: i32 = 700;
static CLIENT_HEIGHT: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(1080);
pub(crate) fn height() -> i32 {
    CLIENT_HEIGHT.load(Ordering::Relaxed)
}

#[derive(Clone, Copy)]
struct Layout {
    head: i32,
    nav: i32,
    start: i32,
    row: i32,
    count: usize,
    foot: i32,
    hints: i32,
    height: i32,
}
impl Layout {
    fn new(_h: i32) -> Self {
        Self { head: 63, nav: 109, start: 141, row: 44, count: 10, foot: 581, hints: 659, height: 700 }
    }
    fn center(self, i: usize) -> i32 {
        self.start + self.row * i as i32 + self.row / 2
    }
    fn tab(self, i: usize, total: usize) -> RECT {
        let x = |j: usize| 70 + 1040 * j as i32 / total.max(1) as i32;
        let y = (self.head + self.nav - 9) / 2;
        rect(x(i), y - 17, x(i + 1), y + 17)
    }
    fn step(self, right: bool) -> RECT {
        let x = if right { 1121 } else { 29 };
        let y = (self.head + self.nav - 9) / 2;
        rect(x, y - 15, x + 30, y + 15)
    }
    fn header(self, close: bool) -> RECT {
        let x = if close { 1059 } else { 961 };
        let y = self.head / 2 + 3;
        rect(x, y - 16, x + 88, y + 16)
    }
    fn bind(self) -> RECT {
        let y = (self.foot + self.hints) / 2;
        rect(990, y - 17, 1146, y + 17)
    }
    fn empty(self) -> RECT {
        let y = (self.start + self.foot) / 2 + 36;
        rect(496, y, 684, y + 36)
    }
    fn binding_draft(self) -> RECT {
        let y = self.height / 2;
        rect(372, y - 52, 808, y + 4)
    }
    fn button(self, i: usize) -> RECT {
        let x = [668, 372, 520][i];
        let y = self.height / 2 + 78;
        rect(x, y, x + 140, y + 38)
    }
    fn option(self, i: usize) -> RECT {
        let y = self.height / 2 - 54 + i as i32 * 48;
        rect(384, y, 796, y + 42)
    }
    fn control_end(self, frame: &Frame, i: usize) -> i32 {
        frame.row_keys.get(i).and_then(Option::as_ref).map_or(1139, |key| 999.min(self.key(i, key).left - 12))
    }
    fn adjust(self, i: usize, forward: bool, end: i32) -> RECT {
        let x = end - if forward { 30 } else { 68 };
        let y = self.center(i);
        rect(x, y - 16, x + 32, y + 16)
    }
    fn key(self, i: usize, key: &str) -> RECT {
        let w = (key.len() as i32 * 9 + 20).clamp(38, 162);
        let y = self.center(i);
        rect(1143 - w, y - 14, 1143, y + 14)
    }
}
pub(crate) fn capacity(h: i32) -> usize {
    Layout::new(h).count
}
pub(crate) fn dimensions(frame: &Frame) -> (i32, i32) {
    if frame.mode == Mode::NpcQuick {
        npc_quick::dimensions(frame.height)
    } else if let Some(p) = &frame.sight {
        (p.width.max(1), p.height.max(1))
    } else if frame.mode == Mode::Toast {
        (TOAST_WIDTH, TOAST_HEIGHT)
    } else if frame.f4.as_ref().is_some_and(|f| f.wardrobe.is_some()) {
        (APPEARANCE_WIDTH, 820)
    } else if frame.f4.as_ref().is_some_and(F4Frame::docked_preview) {
        (APPEARANCE_WIDTH, 700)
    } else {
        (WIDTH, Layout::new(frame.height).height)
    }
}

const BG: u32 = rgb(17, 13, 28);
const SURFACE: u32 = rgb(24, 18, 40);
const HI: u32 = rgb(35, 26, 56);
const BORDER: u32 = rgb(58, 43, 82);
const WARN: u32 = rgb(255, 184, 92);
const PINK: u32 = rgb(255, 79, 163);
const CYAN: u32 = rgb(92, 235, 255);
const MINT: u32 = rgb(92, 255, 184);
const TEXT: u32 = rgb(232, 226, 244);
const LABEL: u32 = rgb(198, 190, 218);
const MUTED: u32 = rgb(167, 155, 191);

const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}

fn inside_rect(area: RECT, x: i32, y: i32) -> bool {
    (area.left..area.right).contains(&x) && (area.top..area.bottom).contains(&y)
}
fn breadcrumbs(frame: &Frame, l: Layout) -> impl Iterator<Item = (&str, RECT)> {
    let mut left = 34;
    let y = (l.nav + l.start) / 2;
    frame.breadcrumb.split(" / ").filter(|s| !s.is_empty()).map(move |name| {
        let width = name.chars().map(|c| if c.is_ascii() { 8 } else { 14 }).sum::<i32>().min(134) + 20;
        let area = rect(left, y - 13, left + width, y + 13);
        left += width + 24;
        (name, area)
    })
}
fn target(frame: &Frame, x: i32, y: i32) -> Option<Target> {
    if frame.mode == Mode::NpcQuick {
        return npc_quick::target(frame.height, frame.npc_quick.as_ref()?, x, y);
    }
    let l = Layout::new(frame.height);
    let hit = |r| inside_rect(r, x, y);
    if frame.mode == Mode::Toast || frame.sight.is_some() {
        return None;
    }
    if let Some(editor) = &frame.editor {
        if hit(l.binding_draft()) {
            return Some(Target::BindingDraft);
        }
        return (0..3).find(|&i| editor.buttons[i].1 && hit(l.button(i))).map(Target::BindingButton);
    }
    if let Some((_, values)) = &frame.picker {
        if frame.f4.as_ref().is_some_and(|f|f.confirm.is_some()) {
            return catalog::grant_target(x,y);
        }
        if let Some(gallery) = &frame.catalog {
            if gallery.grant_prompt.is_some() {
                return catalog::grant_target(x, y);
            }
            return catalog::picker_target(values.len(), x, y);
        }
        if frame.f4.is_some() && values.len() > 3 {
            return f4::dial_target(values.len(), x, y);
        }
        if hit(rect(714, l.height / 2 - 109, 795, l.height / 2 - 77)) {
            return Some(Target::Back);
        }
        return (0..values.len()).find(|&i| hit(l.option(i))).map(Target::Option);
    }
    if let Some(state) = &frame.f4 {
        return f4::target(frame, state, x, y);
    }
    if hit(l.header(true)) {
        return Some(Target::Close);
    }
    if hit(l.header(false)) {
        return Some(Target::Language);
    }
    for next in [false, true] {
        if hit(l.step(next)) {
            return Some(Target::Step(next));
        }
    }
    if let Some((_, (_, i))) = tab_indices(frame.tabs.len()).enumerate().find(|&(pos, _)| hit(l.tab(pos, frame.tabs.len()))) {
        return Some(Target::Tab(i));
    }
    for (depth, (_, area)) in breadcrumbs(frame, l).enumerate() {
        if hit(area) {
            return Some(Target::Breadcrumb(depth + 1));
        }
    }
    if let Some(catalog) = &frame.catalog {
        return catalog::target(frame, catalog, x, y);
    }
    if let Some((index, _)) = frame.shortcut
        && hit(l.bind())
    {
        return Some(Target::Configure(index));
    }
    if frame.rows.is_empty() && frame.tab != Some(8) && hit(l.empty()) {
        return Some(Target::Empty);
    }
    if !hit(rect(25, l.start, 1155, l.foot)) {
        return None;
    }
    let i = ((y - l.start) / l.row) as usize;
    let index = frame.first + i;
    let row = frame.rows.get(i)?;
    if let Some(Some(key)) = frame.row_keys.get(i)
        && hit(l.key(i, key))
    {
        return Some(Target::Key(index));
    }
    if row.enabled && matches!(frame.controls.get(i), Some(Control::Value(..))) {
        for forward in [false, true] {
            if hit(l.adjust(i, forward, l.control_end(frame, i))) {
                return Some(Target::Adjust(index, forward));
            }
        }
    }
    Some(Target::Row(index))
}

pub fn start() {
    if let Err(error) = std::thread::Builder::new().name("mandymenu-window".into()).spawn(|| {
        // SAFETY: 当前线程注册、创建并处理自己的窗口。
        unsafe { window_thread() };
    }) {
        tracing::warn!(%error, "mandymenu: window thread failed");
    }
}

fn wardrobe_camera_state() -> (bool, u8, u8, bool) {
    let interactive_fg = INTERACTIVE.load(Ordering::Acquire)
        && VISIBLE.load(Ordering::Acquire)
        && foreground_game().is_some_and(|h| h as usize == GAME.load(Ordering::Acquire));
    let d = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let req = d.requested.as_ref();
    let on = interactive_fg && req.is_some_and(|frame| {
        frame.mode != Mode::Toast
            && frame.f4.as_ref().is_some_and(|f| f.wardrobe.is_some() && f.appearance_name.is_none())
            && frame.editor.is_none()
    });
    let (mt, et, en) = req.map_or((crate::menu_d2d::THEME_VISOR, 0, false), |f| {
        (f.menu_theme, f.esp_theme, f.english)
    });
    (on, mt, et, en)
}

unsafe fn window_thread() {
    // SAFETY: 字符串和消息缓冲区在 Win32 调用期间有效，窗口由当前线程所有。
    unsafe {
        let class: Vec<u16> = "CyberMenuV4D2D\0".encode_utf16().collect();
        let instance = GetModuleHandleW(std::ptr::null());
        let wc = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            lpszClassName: class.as_ptr(),
            ..std::mem::zeroed()
        };
        if RegisterClassW(&wc) == 0 {
            return;
        }
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class.as_ptr(),
            class.as_ptr(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            instance,
            std::ptr::null(),
        );
        if hwnd.is_null() {
            tracing::warn!("cybermenu: the window could not be created");
            return;
        }
        OVERLAY.store(hwnd as usize, Ordering::Release);
        SetTimer(hwnd, 1, 16, None);
        let mut police_hud = police_hud::Window::create(instance);
        let mut esp_hud = esp_hud::EspOverlay::new();
        let mut camera = wardrobe_camera::Window::create(instance);
        if police_hud.is_none() {
            tracing::warn!("cybermenu: 创建警援监控窗口失败");
        }
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
            if msg.message == WM_TIMER && msg.hwnd == hwnd && msg.wParam == 1 {
                let menu_raised = MENU_RAISED.replace(false);
                if let Some(police_hud) = &mut police_hud { police_hud.tick(menu_raised); }
                esp_hud.sync_menu_state(VISIBLE.load(Ordering::Acquire), hwnd as usize, menu_raised);
                if let Some(camera) = &mut camera {
                    let (active, theme, esp_theme, english) = wardrobe_camera_state();
                    camera.tick(
                        active.then(foreground_game).flatten(),
                        *PLACED.lock().unwrap_or_else(std::sync::PoisonError::into_inner),
                        theme,
                        esp_theme,
                        english,
                    );
                }
            }
        }
        crate::menu_d2d::shutdown();
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // SAFETY: 回调仅使用当前窗口和 Win32 消息参数。
    unsafe {
        match msg {
            WM_TIMER => step(hwnd),
            WM_ERASEBKGND => return 1,
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = std::mem::zeroed();
                let _ = BeginPaint(hwnd, &mut ps);
                EndPaint(hwnd, &ps);
            }
            WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
            WM_NCHITTEST => {
                if !INTERACTIVE.load(Ordering::Acquire) {
                    return HTTRANSPARENT as LRESULT;
                }
                let sx = lparam as i16 as i32;
                let sy = (lparam >> 16) as i16 as i32;
                let [px, py, pw, ph] = *PLACED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                if sx < px || sx >= px + pw || sy < py || sy >= py + ph {
                    return HTTRANSPARENT as LRESULT;
                }
                return HTCLIENT as LRESULT;
            }
            WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_RBUTTONUP => {
                if !capture_active() {
                    return 0;
                }
                let [_, _, w, h] = *PLACED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                let (pad_x, pad_y) = *PAD_PHYS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                let mut display = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                let Some(frame) = display.painted.as_ref() else { return 0 };
                if frame.sight.is_some() {
                    return 0;
                }
                let (width, height) = dimensions(frame);
                let raw_x = (lparam as i16 as i32) - pad_x;
                let raw_y = ((lparam >> 16) as i16 as i32) - pad_y;
                let x = raw_x * width / w.max(1);
                let y = raw_y * height / h.max(1);
                let inside = (0..width).contains(&x) && (0..height).contains(&y);
                let hit = if matches!(msg, WM_RBUTTONDOWN | WM_RBUTTONUP) {
                    if frame.mode == Mode::NpcQuick {
                        Some(Target::NpcQuick(2))
                    } else if frame.f4.as_ref().is_some_and(|f| f.body_slider.is_some()) {
                        // 体型调整右键安全门禁：绝不误触发 BodyCancel 清空未保存修改。
                        None
                    } else if inside {
                        Some(Target::Back)
                    } else {
                        None
                    }
                } else if inside {
                    target(frame, x, y)
                } else {
                    None
                };
                let hit_rev = hit.map(|target| (frame.revision, target));
                if msg == WM_LBUTTONDOWN
                    && inside
                    && let Some(id) = frame.f4.as_ref().and_then(|state| f4::body_drag_start(state, x, y))
                {
                    display.down = None;
                    display.body_drag = Some(id);
                    display.move_body_drag(x);
                    // 鼠标按下时立即应用；捕获使拖动可越过滑条及面板边缘。
                    drop(display);
                    let mut tracking = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    TrackMouseEvent(&mut tracking);
                    SetCapture(hwnd);
                    return 0;
                }
                if display.body_drag.is_some() && matches!(msg, WM_MOUSEMOVE | WM_LBUTTONUP) {
                    display.move_body_drag(x);
                    if msg == WM_LBUTTONUP {
                        display.body_drag = None;
                        drop(display);
                        if GetCapture() == hwnd { ReleaseCapture(); }
                    }
                    return 0;
                }
                match msg {
                    WM_LBUTTONDOWN | WM_RBUTTONDOWN => {
                        let mut tracking = TRACKMOUSEEVENT {
                            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd,
                            dwHoverTime: 0,
                        };
                        display.down = if TrackMouseEvent(&mut tracking) != 0 { hit_rev } else { None };
                    }
                    WM_LBUTTONUP | WM_RBUTTONUP => {
                        if let Some((revision, target)) = hit_rev.filter(|h| Some(*h) == display.down.take()) {
                            display.pointer = Some(Pointer { revision, target, click: true });
                        }
                        display.down = None;
                    }
                    WM_MOUSEMOVE => {
                        let mut tracking = TRACKMOUSEEVENT {
                            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd,
                            dwHoverTime: 0,
                        };
                        TrackMouseEvent(&mut tracking);
                        // UI 线程即时 Hover 预亮：不阻塞在 30 FPS 游戏线程，也不抢走键盘焦点 picked。
                        let hover_changed = {
                            let mut slot = HOVER_TARGET.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            std::mem::replace(&mut *slot, hit) != hit
                        };
                        drop(display);
                        if hover_changed && !FAST_TIMER.load(Ordering::Relaxed) {
                            present_current_d2d(hwnd);
                        }
                        return 0;
                    }
                    _ => {}
                }
            }
            WM_MOUSE_LEAVE if GetCapture() == hwnd => {}
            WM_MOUSE_LEAVE | WM_CANCELMODE | WM_CAPTURECHANGED => {
                let mut display = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                display.down = None;
                display.body_drag = None;
                drop(display);
                let hover_changed = {
                    let mut slot = HOVER_TARGET.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    slot.take().is_some()
                };
                if msg == WM_CANCELMODE && GetCapture() == hwnd { ReleaseCapture(); }
                if hover_changed && VISIBLE.load(Ordering::Acquire) {
                    present_current_d2d(hwnd);
                }
            }
            WM_MOUSEWHEEL if capture_active() => {
                let mut display = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                if display.body_drag.is_none()
                    && let Some(frame) = &display.painted
                    && frame.mode == Mode::Rows
                    && frame.editor.is_none()
                    && frame.picker.is_none()
                {
                    display.pointer = Some(Pointer {
                        revision: frame.revision,
                        target: Target::Scroll(((wparam >> 16) as i16) < 0),
                        click: true,
                    });
                }
            }
            WM_MBUTTONDOWN | WM_MBUTTONUP => {}
            _ => return DefWindowProcW(hwnd, msg, wparam, lparam),
        }
        0
    }
}

/// 当前前台窗口必须属于游戏进程；覆盖层自身不抢焦点。
pub fn focused() -> bool {
    foreground_game().is_some()
}

pub(crate) fn is_menu_open() -> bool {
    VISIBLE.load(Ordering::Acquire)
}

fn foreground_game() -> Option<HWND> {
    // SAFETY: 只读取前台窗口和所属进程。
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() || hwnd as usize == OVERLAY.load(Ordering::Acquire) {
            return None;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        (pid == GetCurrentProcessId() && IsIconic(hwnd) == 0 && IsWindowVisible(hwnd) != 0).then_some(hwnd)
    }
}

fn update_pointer_owner(game: HWND, overlay: HWND) {
    let next = game as usize;
    let previous = POINTER_OWNER.load(Ordering::Acquire);
    static CURRENT_TARGET: AtomicUsize = AtomicUsize::new(0);
    let overlay = wardrobe_camera::pointer_target().unwrap_or(overlay);
    if previous == next && CURRENT_TARGET.load(Ordering::Acquire) == overlay as usize {
        return;
    }
    let property = c"MandyMenu.Pointer".as_ptr().cast();
    // SAFETY: 属于当前进程的游戏和覆盖层窗口。属性只传递窗口句柄。
    unsafe {
        if previous != 0 {
            let window = previous as HWND;
            RemovePropA(window, property);
            let _ = PostMessageW(window, WM_NULL, 0, 0);
        }
        let installed = next != 0 && SetPropA(game, property, overlay) != 0;
        POINTER_OWNER.store(if installed { next } else { 0 }, Ordering::Release);
        CURRENT_TARGET.store(if installed { overlay as usize } else { 0 }, Ordering::Release);
        if installed {
            let _ = PostMessageW(game, WM_NULL, 0, 0);
        }
    }
}

fn hide(hwnd: HWND) {
    *MOTION.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Motion::default();
    *HOVER_TARGET.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
    if FAST_TIMER.swap(false, Ordering::Relaxed) {
        // SAFETY: 恢复低频空闲定时器。
        unsafe { SetTimer(hwnd, 1, 16, None) };
    }
    update_pointer_owner(std::ptr::null_mut(), hwnd);
    GAME.store(0, Ordering::Release);
    if VISIBLE.swap(false, Ordering::AcqRel) {
        // SAFETY: 覆盖层窗口由当前 UI 线程创建。
        unsafe { ShowWindow(hwnd, SW_HIDE) };
    }
    let mut display = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    display.pointer = None;
    display.down = None;
    display.body_drag = None;
    display.painted = None;
    drop(display);
    // SAFETY: 仅释放当前覆盖层窗口持有的捕获。
    unsafe { if GetCapture() == hwnd { ReleaseCapture(); } }
    *SOFTWARE_CURSOR.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}

unsafe fn set_animation_timer(hwnd: HWND, animating: bool) {
    if FAST_TIMER.swap(animating, Ordering::Relaxed) != animating {
        // SAFETY: 仅由当前 UI 线程调整定时器节拍（动画期 8ms ≈ 120Hz，静止期 16ms）。
        unsafe { SetTimer(hwnd, 1, if animating { 8 } else { 16 }, None) };
    }
}

unsafe fn step(hwnd: HWND) {
    // SAFETY: 仅当前窗口线程调用，RECT 与 POINT 的指针在调用期间有效。
    unsafe {
        let (has_requested, render_frame, dirty, animating, open_t, closing, dragging) = {
            let mut display = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let req = display.requested.clone();
            if req.is_none() && !VISIBLE.load(Ordering::Acquire) {
                return;
            }
            let mut motion = MOTION.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let moving = motion.update(req.as_ref(), std::time::Instant::now());
            let open_t = motion.open_t;
            let closing = motion.closing;
            let frame_to_draw = req.clone().or_else(|| (open_t > 0.001).then(|| motion.closing_frame.clone()).flatten());
            let dirty = std::mem::take(&mut display.dirty) || moving;
            (req.is_some(), frame_to_draw, dirty, moving || (open_t > 0.001 && open_t < 0.999), open_t, closing, display.body_drag.is_some())
        };
        if !dragging && GetCapture() == hwnd { ReleaseCapture(); }
        let Some(game) = foreground_game() else {
            hide(hwnd);
            return;
        };
        if !has_requested {
            // 关闭瞬间立即归还游戏交互与鼠标所有权，不等待退出动画结束。
            if INTERACTIVE.swap(false, Ordering::AcqRel) {
                SetWindowLongPtrW(
                    hwnd,
                    GWL_EXSTYLE,
                    GetWindowLongPtrW(hwnd, GWL_EXSTYLE) | WS_EX_TRANSPARENT as isize,
                );
            }
            update_pointer_owner(std::ptr::null_mut(), hwnd);
            if open_t <= 0.001 || render_frame.is_none() || game as usize != GAME.load(Ordering::Acquire) {
                hide(hwnd);
                return;
            }
            set_animation_timer(hwnd, true);
            if let Some(frame) = render_frame {
                let _ = present_d2d(hwnd, &frame, open_t, closing, None);
            }
            return;
        }
        let Some(frame) = render_frame else {
            hide(hwnd);
            return;
        };
        let mut client = RECT::default();
        let mut at = POINT::default();
        if GetClientRect(game, &mut client) == 0
            || ClientToScreen(game, &mut at) == 0
            || client.right < 480
            || client.bottom < 360
            || foreground_game() != Some(game)
        {
            hide(hwnd);
            return;
        }
        let aiming = frame.sight.is_some();
        let preview = frame.f4.as_ref().is_some_and(F4Frame::docked_preview);
        let wardrobe = frame.f4.as_ref().is_some_and(|f| f.wardrobe.is_some());
        let interactive = frame.mode != Mode::Toast;
        if INTERACTIVE.swap(interactive, Ordering::AcqRel) != interactive {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let transparent = WS_EX_TRANSPARENT as isize;
            SetWindowLongPtrW(
                hwnd,
                GWL_EXSTYLE,
                if interactive { style & !transparent } else { style | transparent },
            );
        }
        let dpi_scale = remaining_monitor_dpi_scale(game, client.bottom);
        let place = if aiming {
            [at.x, at.y, client.right, client.bottom]
        } else if frame.mode == Mode::NpcQuick {
            CLIENT_HEIGHT.store(client.bottom, Ordering::Relaxed);
            let [x, y, w, h] = npc_quick::place(client.right, client.bottom, frame.height);
            [at.x + x, at.y + y, w, h]
        } else if interactive {
            CLIENT_HEIGHT.store(client.bottom, Ordering::Relaxed);
            let (w, h) = if wardrobe {
                let target_k = (f64::from(client.bottom) / 1080.).max(dpi_scale);
                let k = (f64::from(client.bottom - 78) / 820.).min(f64::from(client.right * 35 / 100) / 640.).min(target_k);
                ((640. * k).round() as i32, (820. * k).round() as i32)
            } else if preview {
                appearance_panel_size_for_dpi(client.right, client.bottom, dpi_scale)
            } else {
                panel_size_for_dpi(client.right, client.bottom, dpi_scale)
            };
            let x = if preview { client.right * 2 / 100 } else { (client.right - w) / 2 };
            [at.x + x, at.y + (client.bottom - h) / 2, w, h]
        } else {
            let k = (f64::from(client.bottom) / 1080.0).max(dpi_scale).clamp(1.0, 2.5);
            let width = ((f64::from(TOAST_WIDTH) * k).round() as i32).min(client.right - 32);
            let height = ((f64::from(TOAST_HEIGHT) * k).round() as i32).max(TOAST_HEIGHT);
            let margin = (18.0 * k).round() as i32;
            [at.x + (client.right - width) / 2, at.y + client.bottom - height - margin, width, height]
        };
        let (lw, lh) = dimensions(&frame);
        let pad_logical = if aiming { 0.0 } else if frame.mode == Mode::Toast { 8.0 } else { PAD_LOGICAL };
        let pad_x = (pad_logical * (place[2] as f32 / lw.max(1) as f32)).round() as i32;
        let pad_y = (pad_logical * (place[3] as f32 / lh.max(1) as f32)).round() as i32;
        *PAD_PHYS.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = (pad_x, pad_y);

        let moved = {
            let mut old = PLACED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            std::mem::replace(&mut *old, place) != place
        };
        let was_visible = VISIBLE.load(Ordering::Acquire);
        update_pointer_owner(if interactive { game } else { std::ptr::null_mut() }, hwnd);
        let mut cursor_info = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..std::mem::zeroed() };
        let cursor =
            if interactive && GetCursorInfo(&mut cursor_info) != 0 && cursor_info.flags & CURSOR_SHOWING == 0 {
                let x = cursor_info.ptScreenPos.x - place[0];
                let y = cursor_info.ptScreenPos.y - place[1];
                ((0..place[2]).contains(&x) && (0..place[3]).contains(&y)).then_some((x, y))
            } else {
                None
            };
        let cursor_moved = {
            let mut old = SOFTWARE_CURSOR.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            std::mem::replace(&mut *old, cursor) != cursor
        };
        set_animation_timer(hwnd, animating);
        if moved || dirty || !was_visible || cursor_moved {
            let hover = *HOVER_TARGET.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let drawn = present_d2d(hwnd, &frame, open_t, closing, hover);
            let mut display = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            display.record_paint(frame, drawn);
        }
        if moved || !was_visible || GAME.load(Ordering::Acquire) != game as usize {
            if SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                place[0] - pad_x,
                place[1] - pad_y,
                place[2] + pad_x * 2,
                place[3] + pad_y * 2,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            ) == 0
            {
                hide(hwnd);
                return;
            }
            MENU_RAISED.set(true);
            GAME.store(game as usize, Ordering::Release);
            VISIBLE.store(true, Ordering::Release);
        }
    }
}

fn present_current_d2d(hwnd: HWND) {
    let frame = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner).painted.clone();
    let Some(frame) = frame else { return };
    let (open_t, closing) = {
        let m = MOTION.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        (m.open_t, m.closing)
    };
    let hover = *HOVER_TARGET.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let _ = present_d2d(hwnd, &frame, open_t, closing, hover);
}

fn present_d2d(hwnd: HWND, frame: &Frame, open_t: f32, closing: bool, hover: Option<Target>) -> bool {
    let [px, py, pw, ph] = *PLACED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if pw <= 0 || ph <= 0 { return false; }
    let (pad_x, pad_y) = *PAD_PHYS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (lw, lh) = dimensions(frame);
    let (switches, f4_level, focus_top) = {
        let motion = MOTION.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        (motion.switches.clone(), motion.f4_level, motion.f4_focus.map(|(_, top)| top))
    };
    let pal = crate::menu_d2d::ThemePalette::for_theme(frame.menu_theme, frame.esp_theme);
    let dl = build_frame_d2d(frame, &pal, &switches, f4_level, focus_top, hover);
    let cursor = *SOFTWARE_CURSOR.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let params = crate::menu_d2d::MenuRenderParams {
        screen_x: px - pad_x,
        screen_y: py - pad_y,
        canvas_w: pw + pad_x * 2,
        canvas_h: ph + pad_y * 2,
        logical_w: lw as f32,
        logical_h: lh as f32,
        pad_x: pad_x as f32,
        pad_y: pad_y as f32,
        theme: pal.theme,
        hud_subtheme: pal.hud_subtheme,
        anim_closing: u8::from(closing),
        is_docked: u8::from(frame.f4.as_ref().is_some_and(F4Frame::docked_preview)),
        is_plain: u8::from(frame.mode == Mode::Toast || frame.sight.is_some() || frame.mode == Mode::NpcQuick),
        has_cursor: u8::from(cursor.is_some()),
        drag_catch_alpha: 0,
        pad0: 0,
        anim_t: open_t,
        cursor_x: cursor.map_or(0.0, |(cx, _)| (cx + pad_x) as f32),
        cursor_y: cursor.map_or(0.0, |(_, cy)| (cy + pad_y) as f32),
        accent_argb: pal.accent,
        accent2_argb: pal.accent2,
        icons_a8: f4::ICONS_A8.as_ptr(),
        icons_len: f4::ICONS_A8.len() as u32,
    };
    dl.present(hwnd, &params)
}

fn build_frame_d2d(
    frame: &Frame,
    pal: &crate::menu_d2d::ThemePalette,
    switches: &[(String, u8)],
    f4_level: u8,
    focus_top: Option<i32>,
    hover: Option<Target>,
) -> crate::menu_d2d::DrawList {
    use crate::menu_d2d::*;
    let mut dl = DrawList::new();
    let tr = |cn, en| if frame.english { en } else { cn };

    if frame.mode == Mode::NpcQuick {
        if let Some(quick) = &frame.npc_quick {
            npc_quick::draw_d2d(&mut dl, pal, frame, quick, hover);
        }
        return dl;
    }

    if let Some(sight) = &frame.sight {
        let (w, h) = dimensions(frame);
        let mid = w / 2;
        let y = h * 6 / 100;
        let bar = (w / 2 - 10).min(270);
        let top_box = rect(mid - bar, y, mid + bar, y + 83);
        dl.box_shape(top_box, pal.radius_panel, pal.panel_bg, pal.border_panel);
        dl.fill_rect(rect(top_box.left, top_box.top, top_box.right, top_box.top + 3), pal.accent);
        let (head, line, col) = if let Some((handle, model, metres, [l, t, r, b])) = sight.selected {
            for (x, dx) in [(l, 1), (r, -1)] {
                for (py, dy) in [(t, 1), (b, -1)] {
                    let ex = x + dx * ((r - l) / 3).clamp(6, 26);
                    let ey = py + dy * ((b - t) / 4).clamp(6, 26);
                    dl.line(x as f32, py as f32, ex as f32, py as f32, pal.accent, 2.2);
                    dl.line(x as f32, py as f32, x as f32, ey as f32, pal.accent, 2.2);
                }
            }
            (format!("NPC · {metres:.1} m"), format!("{model:016X} · {handle:08X}"), pal.accent)
        } else {
            (
                tr("指向要选取的 NPC", "Point at an NPC").to_owned(),
                if sight.failed { tr("投影接口不可用", "Projection unavailable") } else { tr("未命中目标", "No target") }.to_owned(),
                pal.ink2,
            )
        };
        dl.text(FONT_BOLD, &head, rect(mid - bar, y + 8, mid + bar, y + 42), pal.ink, ALIGN_CENTER);
        dl.text(FONT_MONO, &line, rect(mid - bar, y + 42, mid + bar, y + 76), col, ALIGN_CENTER);
        let bot = (mid - 10).min(364);
        let bot_box = rect(mid - bot, h - 100, mid + bot, h - 48);
        dl.box_shape(bot_box, pal.radius_ctrl, pal.panel_bg, pal.border_panel);
        dl.text(
            FONT_SMALL,
            tr("移动光标选人 · 左键锁定 · ← → 切换 · Esc / 右键取消", "Point at a character · Click to lock · ← → Cycle · Esc / right-click Cancel"),
            bot_box,
            pal.ink,
            ALIGN_CENTER,
        );
        return dl;
    }

    if frame.mode == Mode::Toast {
        let box_r = rect(0, 0, TOAST_WIDTH, TOAST_HEIGHT);
        if pal.theme == THEME_VISOR {
            dl.fill_chamfer(box_r, 8.0, CHAMFER_TL_BR, pal.panel_bg, 0);
            dl.stroke_chamfer(box_r, 8.0, CHAMFER_TL_BR, pal.accent, 1.0);
        } else {
            dl.box_shape(box_r, pal.radius_ctrl, pal.panel_bg, pal.accent);
        }
        dl.text(
            if pal.theme == THEME_VISOR { FONT_MONO_SMALL } else { FONT_SMALL },
            &frame.note,
            rect(14, 0, TOAST_WIDTH - 14, TOAST_HEIGHT),
            pal.ink,
            ALIGN_CENTER,
        );
        return dl;
    }

    if let Some(state) = &frame.f4 {
        f4::draw_d2d(&mut dl, pal, frame, state, switches, f4_level, focus_top, hover);
    } else {
        draw_legacy_d2d(&mut dl, pal, frame, switches, hover);
    }
    if frame.editor.is_some() || frame.picker.is_some() {
        draw_modal_d2d(&mut dl, pal, frame, hover);
    }
    dl
}

fn draw_legacy_d2d(
    dl: &mut crate::menu_d2d::DrawList,
    pal: &crate::menu_d2d::ThemePalette,
    frame: &Frame,
    switches: &[(String, u8)],
    hover: Option<Target>,
) {
    use crate::menu_d2d::*;
    let l = Layout::new(frame.height);
    let tr = |cn, en| if frame.english { en } else { cn };
    let full = rect(0, 0, WIDTH, l.height);
    if pal.theme == THEME_VISOR {
        dl.fill_chamfer(full, pal.chamfer_panel, CHAMFER_TL_BR, pal.panel_bg, 0);
        dl.stroke_chamfer(full, pal.chamfer_panel, CHAMFER_TL_BR, pal.border_panel, 1.0);
    } else {
        dl.box_shape(full, pal.radius_panel, pal.panel_bg, pal.border_panel);
    }
    dl.fill_grad_h(rect(0, 0, WIDTH, l.head), 0.0, pal.head_bg_a, pal.head_bg_b, 0);
    dl.shield_logo(rect(28, 20, 52, 44), pal.accent);
    dl.text(FONT_BRAND, MENU_NAME, rect(62, 10, 380, l.head), pal.ink, ALIGN_LEFT);
    for (close, lbl) in [(false, tr("English", "简体中文")), (true, tr("Home 关闭", "Home Close"))] {
        let r = l.header(close);
        dl.box_shape(r, pal.radius_ctrl, pal.ctrl_bg, pal.border_ctrl);
        dl.text(FONT_SMALL, lbl, r, pal.ink2, ALIGN_CENTER);
    }
    let order: Vec<_> = tab_indices(frame.tabs.len()).collect();
    for (pos, &(label, i)) in order.iter().enumerate() {
        let area = l.tab(pos, order.len());
        let active = frame.tab == Some(i);
        let hov = hover == Some(Target::Tab(i));
        if active {
            dl.box_shape(area, pal.radius_ctrl, pal.sel_a, pal.border_focus);
        } else if hov {
            dl.box_shape(area, pal.radius_ctrl, pal.card_hover, pal.border_hover);
        }
        dl.text(if active { FONT_MEDIUM_BOLD } else { FONT_SMALL }, &frame.tabs[label], area, if active { pal.sel_ink } else { pal.ink2 }, ALIGN_CENTER);
    }
    dl.line(24.0, (l.nav - 1) as f32, 1156.0, (l.nav - 1) as f32, pal.border_subtle, 1.0);
    dl.text(FONT_BOLD, &frame.title, rect(34, l.nav, 900, l.start), pal.ink, ALIGN_LEFT);
    for (i, row) in frame.rows.iter().take(l.count).enumerate() {
        let y = l.center(i);
        let top = y - l.row / 2;
        let area = rect(25, top, 1155, top + l.row);
        let active = frame.first + i == frame.picked;
        if active {
            dl.themed_card(rect(area.left, area.top + 2, area.right, area.bottom - 2), pal, pal.sel_a, pal.sel_b, pal.border_focus);
        } else {
            dl.line(25.0, (area.bottom - 1) as f32, 1155.0, (area.bottom - 1) as f32, pal.border_subtle, 1.0);
        }
        let ink = if active { pal.sel_ink } else if row.enabled { pal.ink } else { pal.ink3 };
        dl.text(if active { FONT_BOLD } else { FONT_BODY }, &row.name, rect(40, area.top, 820, area.bottom), ink, ALIGN_LEFT);
        let end = l.control_end(frame, i);
        let _ = switches;
        dl.text(FONT_SMALL, &row.value, rect(830, area.top, end, area.bottom), if active { pal.sel_ink } else { pal.accent }, ALIGN_RIGHT);
    }
    dl.line(25.0, l.foot as f32, 1155.0, l.foot as f32, pal.border_subtle, 1.0);
    dl.text(FONT_SMALL, &frame.detail, rect(35, l.foot + 10, 1140, l.hints - 4), pal.ink2, ALIGN_LEFT);
    dl.text(FONT_SMALL, &frame.note, rect(35, l.hints, 900, l.height), pal.accent, ALIGN_LEFT);
}

fn draw_modal_d2d(
    dl: &mut crate::menu_d2d::DrawList,
    pal: &crate::menu_d2d::ThemePalette,
    frame: &Frame,
    hover: Option<Target>,
) {
    use crate::menu_d2d::*;
    let (w, h) = dimensions(frame);
    dl.fill_rect(rect(0, 0, w, h), argb(180, 4, 7, 10));
    if frame.editor.is_none()
        && frame.f4.is_some()
        && frame.catalog.is_none()
        && let Some((pos, values)) = &frame.picker
        && values.len() > 3
    {
        f4::draw_dial_d2d(dl, pal, frame, *pos, values, hover);
        return;
    }
    let l = Layout::new(frame.height);
    let tr = |cn, en| if frame.english { en } else { cn };
    let y = l.height / 2;
    let grant_prompt = frame
        .catalog
        .as_ref()
        .and_then(|c| c.grant_prompt.as_ref())
        .or_else(|| frame.f4.as_ref()?.confirm.as_ref());
    let dialog = if grant_prompt.is_some() && frame.editor.is_none() {
        catalog::GRANT_DIALOG
    } else if frame.catalog.is_some() && frame.editor.is_none() {
        catalog::picker_bounds(frame.picker.as_ref().map_or(0, |(_, labels)| labels.len()))
    } else {
        rect(345, y - 143, 835, y + 144)
    };
    if pal.theme == THEME_VISOR {
        dl.fill_chamfer(dialog, 12.0, CHAMFER_TL_BR, pal.panel_bg, 0);
        dl.stroke_chamfer(dialog, 12.0, CHAMFER_TL_BR, pal.border_panel, 1.0);
    } else {
        dl.box_shape(dialog, pal.radius_panel, pal.panel_bg, pal.border_panel);
        if pal.theme == THEME_VICE {
            dl.fill_rect(rect(dialog.left, dialog.top, dialog.right, dialog.top + 2), argb(255, 255, 255, 255));
        }
    }

    let draw_btn = |dl: &mut DrawList, name: &str, r: RECT, focus: bool, enabled: bool, hovered: bool| {
        let (bg, edge, ink) = if !enabled {
            (with_alpha(pal.ctrl_bg, 95), with_alpha(pal.border_subtle, 80), pal.ink3)
        } else if focus {
            (pal.accent, pal.accent, pal.accent_deep)
        } else if hovered {
            (pal.card_hover, pal.border_hover, pal.ink)
        } else {
            (pal.ctrl_bg, pal.border_ctrl, pal.ink2)
        };
        dl.box_shape(r, pal.radius_ctrl, bg, edge);
        dl.text(if focus { FONT_MEDIUM_BOLD } else { FONT_SMALL }, name, r, ink, ALIGN_CENTER);
    };

    if let Some(e) = &frame.editor {
        dl.text(FONT_HEADING, &e.title, rect(372, y - 126, 808, y - 92), pal.ink, ALIGN_LEFT);
        dl.text(FONT_SMALL, &e.previous, rect(372, y - 89, 808, y - 62), pal.ink2, ALIGN_LEFT);
        let draft = l.binding_draft();
        dl.box_shape(draft, pal.radius_ctrl, pal.input_bg, if e.draft_active { pal.accent } else { pal.border_ctrl });
        dl.text(
            if pal.theme == THEME_VISOR { FONT_MONO_LARGE } else { FONT_HEADING },
            &e.draft,
            draft,
            if e.draft_is_key { pal.accent } else { pal.ink3 },
            ALIGN_CENTER,
        );
        dl.text_wrap(
            FONT_SMALL,
            &e.message,
            rect(372, y + 14, 808, y + 68),
            if e.draft_is_key { pal.accent } else { pal.ink2 },
            ALIGN_LEFT,
        );
        for (i, (name, enabled)) in e.buttons.iter().enumerate() {
            draw_btn(dl, name, l.button(i), i == e.focus, *enabled, hover == Some(Target::BindingButton(i)));
        }
    } else if let Some(((pos, values), (title, description))) = frame.picker.as_ref().zip(grant_prompt) {
        dl.text(FONT_HEADING, title, rect(dialog.left + 24, dialog.top + 14, dialog.right - 24, dialog.top + 52), pal.ink, ALIGN_LEFT);
        dl.text_wrap(FONT_BODY, description, rect(dialog.left + 24, dialog.top + 62, dialog.right - 24, dialog.top + 153), pal.ink2, ALIGN_LEFT);
        for (i, label) in values.iter().take(2).enumerate() {
            draw_btn(dl, label, catalog::grant_button(i), *pos == i, true, hover == Some(Target::Option(i)));
        }
    } else if let Some((pos, values)) = &frame.picker
        && frame.catalog.is_some()
    {
        dl.text(
            FONT_HEADING,
            if frame.catalog.as_ref().is_some_and(|g| g.kind == Some(true)) {
                tr("枪械类别", "Firearm class")
            } else {
                tr("载具类别", "Vehicle class")
            },
            rect(dialog.left + 24, dialog.top + 12, dialog.right - 132, dialog.top + 56),
            pal.ink,
            ALIGN_LEFT,
        );
        draw_btn(dl, tr("取消", "Cancel"), catalog::picker_cancel(values.len()), false, true, hover == Some(Target::Back));
        for (i, label) in values.iter().enumerate() {
            draw_btn(dl, label, catalog::option(values.len(), i), i == *pos, true, hover == Some(Target::Option(i)));
        }
    } else if let Some((pos, values)) = &frame.picker {
        let title = frame.picked.checked_sub(frame.first).and_then(|i| frame.rows.get(i)).map_or(frame.title.as_str(), |r| r.name.as_str());
        dl.text(FONT_HEADING, title, rect(384, y - 110, 701, y - 76), pal.ink, ALIGN_LEFT);
        draw_btn(dl, tr("取消", "Cancel"), rect(714, y - 109, 795, y - 77), false, true, hover == Some(Target::Back));
        for (i, label) in values.iter().enumerate() {
            draw_btn(dl, label, l.option(i), i == *pos, true, hover == Some(Target::Option(i)));
        }
    }
}

#[cfg(test)]
pub(crate) fn render_frame_png(
    frame: &Frame,
    path: &std::path::Path,
    anim_t: f32,
    closing: bool,
    hover: Option<Target>,
) -> Result<(), i32> {
    let (lw, lh) = dimensions(frame);
    let pad = if frame.sight.is_some() { 0 } else { PAD_LOGICAL as i32 };
    let pal = crate::menu_d2d::ThemePalette::for_theme(frame.menu_theme, frame.esp_theme);
    let dl = build_frame_d2d(frame, &pal, &[], 255, None, hover);
    let params = crate::menu_d2d::MenuRenderParams {
        screen_x: 0,
        screen_y: 0,
        canvas_w: lw + pad * 2,
        canvas_h: lh + pad * 2,
        logical_w: lw as f32,
        logical_h: lh as f32,
        pad_x: pad as f32,
        pad_y: pad as f32,
        theme: pal.theme,
        hud_subtheme: pal.hud_subtheme,
        anim_closing: u8::from(closing),
        is_docked: u8::from(frame.f4.as_ref().is_some_and(F4Frame::docked_preview)),
        is_plain: u8::from(frame.mode == Mode::Toast || frame.sight.is_some() || frame.mode == Mode::NpcQuick),
        has_cursor: 0,
        drag_catch_alpha: 0,
        pad0: 0,
        anim_t,
        cursor_x: 0.0,
        cursor_y: 0.0,
        accent_argb: pal.accent,
        accent2_argb: pal.accent2,
        icons_a8: f4::ICONS_A8.as_ptr(),
        icons_len: f4::ICONS_A8.len() as u32,
    };
    dl.render_png(path, &params)
}

unsafe fn fill(dc: HDC, rect: RECT, color: u32) {
    // SAFETY: 画刷只在同步填充调用期间使用。
    unsafe {
        let brush = CreateSolidBrush(color);
        if !brush.is_null() {
            FillRect(dc, &rect, brush);
            DeleteObject(brush);
        }
    }
}

const fn rect(x: i32, y: i32, right: i32, bottom: i32) -> RECT {
    RECT { left: x, top: y, right, bottom }
}

unsafe fn text(dc: HDC, font: HFONT, value: &str, mut area: RECT, color: u32, flags: u32) {
    if value.is_empty() {
        return;
    }
    let mut value: Vec<u16> = value.encode_utf16().collect();
    let len = value.len() as i32;
    value.push(0);
    // SAFETY: GDI 字体和文本缓冲区由当前绘制过程持有。
    unsafe {
        let old = SelectObject(dc, font);
        SetTextColor(dc, color);
        DrawTextW(dc, value.as_ptr(), len, &mut area, flags | DT_NOPREFIX);
        SelectObject(dc, old);
    }
}

unsafe fn measure_text(dc: HDC, font: HFONT, value: &str, width: i32, flags: u32) -> RECT {
    let mut area = rect(0, 0, width, 0);
    let value: Vec<u16> = value.encode_utf16().collect();
    if value.is_empty() {
        return area;
    }
    // SAFETY: 与正文同步测量，缓冲区由当前线程持有。
    unsafe {
        let old = SelectObject(dc, font);
        DrawTextW(dc, value.as_ptr(), value.len() as i32, &mut area, flags | DT_CALCRECT | DT_NOPREFIX);
        SelectObject(dc, old);
    }
    area
}

// 按两倍逻辑尺寸栅格化文字和圆角，最后只缩放一次。选人时整个客户区按原生像素绘制。
unsafe fn render_panel(dc: HDC, frame: &Frame, w: i32, h: i32) -> bool {
    if dc.is_null() || w <= 0 || h <= 0 {
        return false;
    }
    let (width, height) = dimensions(frame);
    let scale = if frame.sight.is_some() {
        1
    } else if w > width * 2 {
        3
    } else {
        2
    };
    let (pw, ph) = (width * scale, height * scale);
    // SAFETY: 使用当前线程临时 DC，恢复设备坐标后再执行缩放，最后释放各对象。
    unsafe {
        let memory = CreateCompatibleDC(dc);
        if memory.is_null() {
            return false;
        }
        let bitmap = CreateCompatibleBitmap(dc, pw, ph);
        let mut drawn = false;
        if !bitmap.is_null() {
            let old = SelectObject(memory, bitmap);
            if !old.is_null() && old as isize != -1 {
                let saved = SaveDC(memory);
                if saved != 0
                    && SetMapMode(memory, MM_ANISOTROPIC) != 0
                    && SetWindowExtEx(memory, width, height, std::ptr::null_mut()) != 0
                    && SetViewportExtEx(memory, pw, ph, std::ptr::null_mut()) != 0
                {
                    let (switches, f4_level, focus_top) = {
                        let motion = MOTION.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                        (motion.switches.clone(), motion.f4_level, motion.f4_focus.map(|(_, top)| top))
                    };
                    draw_with_motion(memory, frame, &switches, f4_level, focus_top);
                    RestoreDC(memory, saved);
                    SetStretchBltMode(dc, HALFTONE);
                    SetBrushOrgEx(dc, 0, 0, std::ptr::null_mut());
                    drawn = StretchBlt(dc, 0, 0, w, h, memory, 0, 0, pw, ph, SRCCOPY) != 0 && GdiFlush() != 0;
                }
                SelectObject(memory, old);
            }
            DeleteObject(bitmap);
        }
        DeleteDC(memory);
        drawn
    }
}

impl Display {
    fn move_body_drag(&mut self, x: i32) {
        if let Some(id) = self.body_drag
            && let Some(frame) = &self.painted
            && let Some(state) = &frame.f4
            && let Some(target) = f4::body_drag_target(state, id, x)
        {
            self.pointer = Some(Pointer { revision: frame.revision, target, click: true });
        }
    }

    fn body_page_changed(old: &Frame, next: &Frame) -> bool {
        match (
            old.f4.as_ref().and_then(|f| f.body_slider.as_ref()),
            next.f4.as_ref().and_then(|f| f.body_slider.as_ref()),
        ) {
            (Some(a), Some(b)) => old.revision != next.revision || a.lead != b.lead || a.group != b.group
                || a.first != b.first || a.ready != b.ready
                || !a.rows.iter().map(|row| (row.id, row.min, row.max, row.enabled))
                    .eq(b.rows.iter().map(|row| (row.id, row.min, row.max, row.enabled))),
            (None, None) => false,
            _ => true,
        }
    }

    fn take_pointer(&mut self) -> (Option<Pointer>, Option<String>) {
        // 点击和对应行的标识在同一把锁内取走，派发时不再读取可能已更新的画面。
        let pointer = self.pointer.take();
        let id = pointer.filter(|p| p.click).and_then(|p| {
            let frame = self.painted.as_ref()?;
            let local = p.target.f4_index()?.checked_sub(frame.first)?;
            frame.f4.as_ref()?.ids.get(local).cloned()
        });
        (pointer, id)
    }

    fn painted_revision(&self, selection: Option<usize>) -> Option<u64> {
        self.painted
            .as_ref()
            .filter(|frame| selection.is_none_or(|picked| frame.npc_quick.as_ref().map_or(frame.picked, |quick| quick.selected) == picked))
            .map(|frame| frame.revision)
    }

    fn cancel_moved_rows(&mut self, next: &Frame) {
        let Some(old) = &self.painted else { return };
        // 同一页的已开启列表也会随游戏状态增减。取消跨越行身份变化的按下和抬起。
        let history_page = |frame: &Frame| frame.f4.as_ref().and_then(|f| f.npc.as_ref()).map(|npc| (npc.favorites, npc.rename.is_some()));
        if old.mode != next.mode
            || Self::body_page_changed(old, next)
            || old.f4.as_ref().map(|f| (&f.ids, old.first)) != next.f4.as_ref().map(|f| (&f.ids, next.first))
            || history_page(old) != history_page(next)
            || (old.mode == Mode::NpcQuick && (old.revision != next.revision || old.npc_quick != next.npc_quick))
        {
            self.pointer = None;
            self.down = None;
            self.body_drag = None;
        }
    }
    fn record_paint(&mut self, frame: Frame, drawn: bool) {
        if drawn && self.requested.as_ref().is_some_and(|next| {
            next == &frame || (frame.f4.as_ref().is_some_and(|f| f.body_slider.is_some())
                && !Self::body_page_changed(&frame, next))
        }) {
            self.cancel_moved_rows(&frame);
            self.painted = Some(frame);
        } else {
            self.painted = None;
            self.down = None;
            self.pointer = None;
            self.body_drag = None;
            self.dirty = true;
        }
    }
}

unsafe fn rounded(dc: HDC, area: RECT, edge: u32, inside: u32, radius: i32) {
    // SAFETY: 画刷和画笔仅在此同步绘制调用中选入目标 DC。
    unsafe {
        let brush = CreateSolidBrush(inside);
        let pen = CreatePen(PS_SOLID, 1, edge);
        if !brush.is_null() && !pen.is_null() {
            let old_brush = SelectObject(dc, brush);
            let old_pen = SelectObject(dc, pen);
            RoundRect(dc, area.left, area.top, area.right, area.bottom, radius, radius);
            SelectObject(dc, old_pen);
            SelectObject(dc, old_brush);
        }
        if !pen.is_null() {
            DeleteObject(pen);
        }
        if !brush.is_null() {
            DeleteObject(brush);
        }
    }
}

unsafe fn gradient(dc: HDC, area: RECT, left: u32, right: u32) {
    let w = area.right - area.left;
    if w < 2 {
        return;
    }
    // SAFETY: 只在当前位图内分段填充，复用 DC 画刷。
    unsafe {
        let brush = GetStockObject(DC_BRUSH);
        let old = GetDCBrushColor(dc);
        for offset in (0..w).step_by(4) {
            let edge = (offset + 4).min(w);
            let mix = |shift: u32| {
                let a = (left >> shift) & 255;
                let b = (right >> shift) & 255;
                if edge == w {
                    b as u8
                } else {
                    ((a * (w - offset) as u32 + b * offset as u32) / w as u32) as u8
                }
            };
            SetDCBrushColor(dc, rgb(mix(0), mix(8), mix(16)));
            FillRect(dc, &rect(area.left + offset, area.top, area.left + edge, area.bottom), brush);
        }
        SetDCBrushColor(dc, old);
    }
}

#[cfg(test)]
unsafe fn draw(dc: HDC, frame: &Frame, switches: &[(String, u8)]) {
    // SAFETY: 测试持有绘图目标。
    unsafe { draw_with_motion(dc, frame, switches, 255, None) };
}

unsafe fn draw_with_motion(dc: HDC, frame: &Frame, switches: &[(String, u8)], f4_level: u8, focus_top: Option<i32>) {
    // SAFETY: 同步绘制到窗口线程或测试持有的内存 DC，字体在本次绘制结束时释放。
    unsafe {
        SetBkMode(dc, TRANSPARENT as i32);
        let face: Vec<u16> = "Microsoft YaHei UI\0".encode_utf16().collect();
        let font = |h: i32, weight: i32| {
            CreateFontW(
                -h,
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
                face.as_ptr(),
            )
        };
        let fs = 18;
        let (body, bold, small, medium, large, tiny, midbold) = (
            font(fs, 400),
            font(fs, 700),
            font(15, 400),
            font(16, 400),
            font(30, 700),
            font(14, 400),
            font(17, 600),
        );
        let fonts = [body, bold, small, medium, large, tiny, midbold];
        let sl = DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;
        let tr = |cn, en| if frame.english { en } else { cn };
        let center = |f, s: &str, r, c| text(dc, f, s, r, c, sl | DT_CENTER);
        if frame.mode == Mode::NpcQuick {
            if let Some(quick) = &frame.npc_quick {
                npc_quick::draw(dc, frame, quick, fonts);
            } else {
                let (w, h) = dimensions(frame);
                fill(dc, rect(0, 0, w, h), BG);
            }
            for f in fonts {
                if !f.is_null() {
                    DeleteObject(f);
                }
            }
            return;
        }
        if let Some(sight) = &frame.sight {
            let (w, h) = dimensions(frame);
            fill(dc, rect(0, 0, w, h), KEY_COLOR);
            let mid = w / 2;
            let y = h * 6 / 100;
            let bar = (w / 2 - 10).min(270);
            fill(dc, rect(mid - bar, y, mid + bar, y + 83), BG);
            fill(dc, rect(mid - bar, y, mid + bar, y + 3), CYAN);
            let (head, line, color) = if let Some((handle, model, metres, [l, t, r, b])) = sight.selected {
                let c = CYAN;
                for (x, dx) in [(l, 1), (r, -1)] {
                    for (py, dy) in [(t, 1), (b, -1)] {
                        let ex = x + dx * ((r - l) / 3).clamp(4, 24);
                        let ey = py + dy * ((b - t) / 4).clamp(4, 24);
                        fill(dc, rect(x.min(ex), py - 1, x.max(ex), py + 2), c);
                        fill(dc, rect(x - 1, py.min(ey), x + 2, py.max(ey)), c);
                    }
                }
                (format!("NPC   ·   {metres:.1} m"), format!("{model:016X}   ·   {handle:08X}"), c)
            } else {
                (
                    tr("指向要选取的 NPC", "Point at an NPC").to_owned(),
                    if sight.failed {
                        tr("投影接口不可用", "Projection unavailable")
                    } else {
                        tr("未命中目标", "No target")
                    }
                    .to_owned(),
                    LABEL,
                )
            };
            center(bold, &head, rect(mid - bar, y + 6, mid + bar, y + 43), TEXT);
            center(medium, &line, rect(mid - bar, y + 43, mid + bar, y + 75), color);
            let bar = (mid - 10).min(364);
            fill(dc, rect(mid - bar, h - 100, mid + bar, h - 48), BG);
            center(
                medium,
                tr(
                    "移动光标选人    ·    左键锁定    ·    ← → 切换    ·    Esc / 右键取消",
                    "Point at a character   ·   Click to lock   ·   ← → Cycle   ·   Esc / right-click Cancel",
                ),
                rect(mid - bar, h - 100, mid + bar, h - 48),
                TEXT,
            );
            for f in fonts {
                if !f.is_null() {
                    DeleteObject(f);
                }
            }
            return;
        }
        if frame.mode == Mode::Toast {
            rounded(dc, rect(0, 0, TOAST_WIDTH, TOAST_HEIGHT), BORDER, SURFACE, 3);
            center(small, &frame.note, rect(12, 0, TOAST_WIDTH - 12, TOAST_HEIGHT), CYAN);
            for f in fonts {
                DeleteObject(f);
            }
            return;
        }
        if let Some(state) = &frame.f4 {
            f4::draw(dc, frame, state, switches, f4_level, focus_top);
        } else {
            draw_legacy_main(dc, frame, switches, fonts);
        }
        if frame.editor.is_some() || frame.picker.is_some() {
            draw_modal(dc, frame, fonts);
        }
        for f in fonts {
            if !f.is_null() {
                DeleteObject(f);
            }
        }
    }
}

unsafe fn draw_legacy_main(dc: HDC, frame: &Frame, switches: &[(String, u8)], fonts: [HFONT; 7]) {
    // SAFETY: 调用方持有同步绘制目标和当前帧字体。
    unsafe {
        let [body, bold, small, medium, large, tiny, midbold] = fonts;
        let l = Layout::new(frame.height);
        let sl = DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;
        let tr = |cn, en| if frame.english { en } else { cn };
        let center = |f, s: &str, r, c| text(dc, f, s, r, c, sl | DT_CENTER);
        let right = |f, s: &str, r, c| text(dc, f, s, r, c, sl | DT_RIGHT);
        let button = |s: &str, r, c| {
            rounded(dc, r, rgb(106, 91, 128), HI, 11);
            center(small, s, r, c);
        };
        fill(dc, rect(0, 0, WIDTH, l.height), BORDER);
        gradient(dc, rect(1, 3, WIDTH - 1, l.height - 1), BG, HI);
        gradient(dc, rect(0, 0, WIDTH, 4), PINK, CYAN);
        let y = l.head / 2 + 3;
        let mark = rect(32, y - 16, 65, y + 17);
        rounded(dc, mark, BORDER, SURFACE, 9);
        center(midbold, "P", mark, CYAN);
        text(dc, large, MENU_NAME, rect(77, 5, 411, l.head), TEXT, sl);
        right(
            small,
            tr("Q / E 切页    ·    滚轮浏览", "Q / E tabs    ·    Wheel to scroll"),
            rect(411, 5, 942, l.head),
            MUTED,
        );
        button(tr("English", "简体中文"), l.header(false), LABEL);
        button(tr("Home 关闭", "Home Close"), l.header(true), LABEL);
        for (next, key) in [(false, "Q"), (true, "E")] {
            let r = l.step(next);
            rounded(dc, r, LABEL, TEXT, 10);
            center(midbold, key, r, BG);
        }
        let order: Vec<_> = tab_indices(frame.tabs.len()).collect();
        for (pos, &(label, i)) in order.iter().enumerate() {
            let tab = &frame.tabs[label];
            let area = l.tab(pos, order.len());
            let active = frame.tab == Some(i);
            if active {
                let mut corners = [
                    POINT { x: area.left, y: area.top },
                    POINT { x: area.right + 1, y: area.bottom + 1 },
                    POINT { x: 12, y: 12 },
                ];
                LPtoDP(dc, corners.as_mut_ptr(), 3);
                let [a, b, r] = corners;
                let region = CreateRoundRectRgn(a.x, a.y, b.x, b.y, r.x, r.y);
                let saved = SaveDC(dc);
                if saved != 0 {
                    if !region.is_null() {
                        ExtSelectClipRgn(dc, region, RGN_AND);
                    }
                    gradient(dc, area, PINK, CYAN);
                    RestoreDC(dc, saved);
                }
                if !region.is_null() {
                    DeleteObject(region);
                }
            } else if pos > 0 && frame.tab != Some(order[pos - 1].1) {
                fill(dc, rect(area.left, area.top + 10, area.left + 1, area.bottom - 10), rgb(97, 87, 114));
            }
            center(
                if frame.english && tab.len() > 9 { small } else { midbold },
                tab,
                area,
                if active { BG } else { LABEL },
            );
        }
        for y in [l.nav - 1, if frame.catalog.is_some() { catalog::PREVIEW } else { l.foot }] {
            gradient(dc, rect(25, y, 1155, y + 1), PINK, CYAN);
        }
        let mut x = 34;
        for (name, area) in breadcrumbs(frame, l) {
            rounded(dc, area, rgb(98, 85, 124), HI, 9);
            center(tiny, name, area, LABEL);
            center(small, "/", rect(area.right, l.nav, area.right + 24, l.start), MUTED);
            x = area.right + 24;
        }
        text(dc, midbold, &frame.title, rect(x, l.nav, 1007, l.start), LABEL, sl);
        if let Some(catalog) = &frame.catalog {
            catalog::draw(dc, frame, catalog, fonts);
        } else {
            if !frame.balance.is_empty() {
                text(dc, small, &frame.balance, rect(x + 164, l.nav, 996, l.start), CYAN, sl);
            }
            let total = frame.total.max(frame.first + frame.rows.len());
            if total > 0 {
                right(
                    small,
                    &format!("{} – {} / {}", frame.first + 1, frame.first + frame.rows.len(), total),
                    rect(1002, l.nav, 1145, l.start),
                    MUTED,
                );
            } else if frame.tab == Some(8) {
                let y = (l.start + l.foot) / 2 - 130;
                text(dc, large, MENU_NAME, rect(66, y, 1092, y + 54), TEXT, sl);
                for (i, (key, value)) in [
                    (tr("开发", "Developer"), "TSUREMEN"),
                    (
                        tr("菜单研究与原生接口数据库", "Menu research & native database"),
                        "XEMO · github.com/OnlyMoisties",
                    ),
                    (tr("VI-Patch 设置", "VI-Patch settings"), "ZIZC3 · github.com/ZIZC3/VI-Patch"),
                    (tr("天气", "Weather"), "TAPION-, IDARIUS"),
                ]
                .iter()
                .enumerate()
                {
                    let y = y + 67 + 45 * i as i32;
                    text(dc, midbold, key, rect(66, y, 365, y + 40), CYAN, sl);
                    text(dc, medium, value, rect(370, y, 1121, y + 40), TEXT, sl);
                }
            } else {
                let place = frame.tab == Some(5);
                let y = (l.start + l.foot) / 2;
                center(
                    bold,
                    if place {
                        tr("暂无预设地点", "No saved locations")
                    } else if frame.tab == Some(1) {
                        tr("尚未收藏模型", "No saved models")
                    } else {
                        tr("暂无可显示的名称", "No names available")
                    },
                    rect(45, y - 55, 1135, y - 20),
                    TEXT,
                );
                center(
                    medium,
                    if place {
                        tr(
                            "可在传送页保存当前位置，或使用地图标记。",
                            "Save a position or use a waypoint in Teleport.",
                        )
                    } else if frame.tab == Some(1) {
                        tr("选择一名 NPC 后可以收藏其模型。", "Pick a character to save a model.")
                    } else {
                        tr("可以返回目录浏览其他条目。", "Return to the catalog to browse other entries.")
                    },
                    rect(45, y - 15, 1135, y + 15),
                    LABEL,
                );
                button(
                    if place {
                        tr("前往传送", "Open Teleport")
                    } else if frame.tab == Some(1) {
                        tr("光标选取 NPC", "Pick an NPC")
                    } else {
                        tr("返回上一级", "Back")
                    },
                    l.empty(),
                    CYAN,
                );
            }
            for (i, row) in frame.rows.iter().take(l.count).enumerate() {
                let y = l.center(i);
                let top = y - l.row / 2;
                let bottom = top + l.row;
                let active = frame.first + i == frame.picked;
                let control = frame.controls.get(i).copied().unwrap_or_default();
                if active {
                    gradient(dc, rect(25, top, 310, bottom), rgb(120, 51, 93), rgb(76, 57, 89));
                    gradient(dc, rect(310, top, 1155, bottom), rgb(76, 57, 89), rgb(32, 35, 59));
                    fill(dc, rect(25, top, 29, bottom), PINK);
                } else {
                    fill(dc, rect(25, bottom - 1, 1155, bottom), BORDER);
                }
                let end = l.control_end(frame, i);
                if let Some(Some(key)) = frame.row_keys.get(i) {
                    let area = l.key(i, key);
                    button(key, area, CYAN);
                }
                let mut left = end - 265;
                let status = |s: &str, r, c| right(if active { midbold } else { medium }, s, r, c);
                match control {
                    _ if !row.enabled => status(&row.value, rect(left, top, end, bottom), MUTED),
                    Control::Switch(on) | Control::SwitchWithStatus(on) => {
                        let color = if on { MINT } else { rgb(102, 89, 130) };
                        rounded(dc, rect(end - 48, y - 12, end, y + 12), color, color, 24);
                        let level = switches
                            .get(i)
                            .filter(|(label, _)| *label == row.name)
                            .map_or(if on { 248 } else { 0 }, |(_, v)| *v);
                        let knob = end - 45 + i32::from(level) * 24 / 248;
                        let c = if on { BG } else { TEXT };
                        rounded(dc, rect(knob, y - 9, knob + 18, y + 9), c, c, 18);
                        let applied = row.on
                            && (matches!(control, Control::SwitchWithStatus(_))
                                || matches!(row.value.as_str(), "开启" | "On" | "Applied" | "已应用"));
                        status(
                            &row.value,
                            rect(left, top, end - 61, bottom),
                            if on && !applied {
                                WARN
                            } else if on {
                                MINT
                            } else {
                                LABEL
                            },
                        );
                    }
                    Control::Value(k, n) => {
                        for forward in [false, true] {
                            let r = l.adjust(i, forward, end);
                            rounded(dc, r, rgb(105, 87, 125), HI, 10);
                            center(bold, if forward { "›" } else { "‹" }, r, CYAN);
                        }
                        status(&row.value, rect(left, top, end - 126, bottom), CYAN);
                        right(
                            tiny,
                            &format!("{}/{}", k + 1, n),
                            rect(end - 122, top, end - 81, bottom),
                            MUTED,
                        );
                    }
                    Control::Sub => {
                        status(
                            row.value.trim_end_matches('›').trim(),
                            rect(left, top, end - 26, bottom),
                            CYAN,
                        );
                        center(bold, "›", rect(end - 15, top, end, bottom), LABEL);
                    }
                    Control::Info => {
                        // 警务页回执没有行内按钮，长说明可使用整行右半区。
                        left = end - 540;
                        status(&row.value, rect(left, top, end, bottom), MUTED);
                    }
                    Control::Run | Control::Stop => {
                        let stop = control == Control::Stop;
                        let label = if stop { tr("停止", "Stop") } else { &row.value };
                        let c = if active { TEXT } else { LABEL };
                        let w =
                            64.max(measure_text(dc, small, label, 250, DT_SINGLELINE).right + 24).min(240);
                        let area = rect(end - w, y - 14, end, y + 14);
                        rounded(
                            dc,
                            area,
                            if active { TEXT } else { MUTED },
                            if active { rgb(39, 36, 62) } else { HI },
                            28,
                        );
                        center(small, label, area, c);
                        if stop {
                            status(&row.value, rect(left, top, end - w - 14, bottom), MINT);
                        } else {
                            left = end - w - 15;
                        }
                    }
                }
                text(
                    dc,
                    if active { bold } else { body },
                    &row.name,
                    rect(41, top, left - 6, bottom),
                    if active || row.enabled { TEXT } else { rgb(185, 175, 206) },
                    sl,
                );
            }
            if total > l.count {
                let len = l.foot - l.start;
                let size = (len * l.count as i32 / total as i32).max(12);
                let y = l.start + (len - size) * frame.first as i32 / (total - l.count) as i32;
                fill(dc, rect(1161, y, 1164, y + size), CYAN);
            }
            let selected = frame.picked.checked_sub(frame.first).and_then(|i| frame.rows.get(i));
            let outside = selected.is_none() && total != 0;
            let title = if outside {
                tr("选中项在列表外", "Selection outside view")
            } else {
                selected.map_or(frame.title.as_str(), |r| &r.name)
            };
            let end = if frame.shortcut.is_some() { 972 } else { 1144 };
            let y = l.foot + 6;
            let w = measure_text(dc, bold, title, 1042, DT_SINGLELINE).right;
            let limit = if frame.persistence.is_empty() { end } else { end - 140 };
            text(dc, bold, title, rect(35, y, limit, y + 25), TEXT, sl);
            text(dc, tiny, &frame.persistence, rect(limit.min(35 + w) + 16, y, end, y + 25), CYAN, sl);
            let info = if outside {
                tr(
                    "按 Enter 回到选中项，或点击可见行。",
                    "Press Enter to show the selected row, or click a visible row.",
                )
            } else {
                &frame.detail
            };
            let flags = DT_WORDBREAK | DT_END_ELLIPSIS;
            let info = info.replace("\n\n", " · ").replace('\n', " · ");
            let f = if measure_text(dc, medium, &info, end - 35, DT_WORDBREAK).bottom > l.hints - y - 31 {
                tiny
            } else {
                medium
            };
            text(dc, f, &info, rect(35, y + 29, end, l.hints - 3), LABEL, flags);
            if frame.shortcut.is_some() {
                button(tr("K    设置快捷键", "K    Set shortcut"), l.bind(), TEXT);
            }
            fill(dc, rect(25, l.hints, 1155, l.hints + 1), BORDER);
            let mut x = 1145;
            let confirm = if outside { tr("定位", "Locate") } else { tr("确认", "Confirm") };
            let back = if frame.breadcrumb.is_empty() { tr("关闭", "Close") } else { tr("返回", "Back") };
            for (key, name) in [
                ("Esc", back),
                ("Enter", confirm),
                ("← →", tr("调值", "Adjust")),
                ("↑ ↓", tr("选择", "Select")),
                ("Q / E", tr("切页", "Tabs")),
            ] {
                if (key == "Q / E" && total > 0)
                    || (total == 0
                        && (matches!(key, "← →" | "↑ ↓") || key == "Enter" && frame.tab == Some(8)))
                {
                    continue;
                }
                let w = measure_text(dc, small, name, 138, DT_SINGLELINE).right + 2;
                right(small, name, rect(x - w, l.hints, x, l.height), MUTED);
                x -= w + 5;
                let w = measure_text(dc, midbold, key, 112, DT_SINGLELINE).right + 2;
                right(midbold, key, rect(x - w, l.hints, x, l.height), TEXT);
                x -= w + 17;
            }
            text(dc, small, &frame.note, rect(35, l.hints, x, l.height), WARN, sl);
        }
    }
}

unsafe fn draw_modal(dc: HDC, frame: &Frame, fonts: [HFONT; 7]) {
    // SAFETY: 调用方持有同步绘制目标和当前帧字体。
    unsafe {
        let [body, bold, small, _, _, _, midbold] = fonts;
        let coast = frame.f4.is_some();
        let edge = if coast { rgb(60,83,110) } else { BORDER };
        let surface = if coast { rgb(18,28,46) } else { BG };
        let raised = if coast { rgb(24,43,65) } else { HI };
        let accent = if coast { rgb(151,234,250) } else { PINK };
        let end = if coast { rgb(105,204,232) } else { CYAN };
        let l = Layout::new(frame.height);
        let sl = DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;
        let tr = |cn, en| if frame.english { en } else { cn };
        let center = |f, s: &str, r, c| text(dc, f, s, r, c, sl | DT_CENTER);
        let button = |s: &str, r, c| {
            rounded(dc, r, if coast { edge } else { rgb(106, 91, 128) }, raised, 11);
            center(small, s, r, c);
        };
        let saved = SaveDC(dc);
        let shade = CreateCompatibleDC(dc);
        let px = CreateCompatibleBitmap(dc, 1, 1);
        if !shade.is_null() && !px.is_null() {
            let old = SelectObject(shade, px);
            fill(shade, rect(0, 0, 1, 1), surface);
            AlphaBlend(
                dc,
                1,
                4,
                WIDTH - 2,
                l.height - 5,
                shade,
                0,
                0,
                1,
                1,
                BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: 175,
                    AlphaFormat: 0,
                },
            );
            SelectObject(shade, old);
        }
        if !shade.is_null() {
            DeleteDC(shade);
        }
        if !px.is_null() {
            DeleteObject(px);
        }
        if saved != 0 {
            RestoreDC(dc, saved);
        }
        if frame.editor.is_none() && frame.f4.is_some() && frame.catalog.is_none()
            && let Some((pos, values)) = &frame.picker && values.len() > 3 {
            return f4::draw_dial(dc, frame, *pos, values);
        }
        let y = l.height / 2;
        let grant_prompt = frame.catalog.as_ref().and_then(|frame| frame.grant_prompt.as_ref())
            .or_else(||frame.f4.as_ref()?.confirm.as_ref());
        let dialog = if grant_prompt.is_some() && frame.editor.is_none() {
            catalog::GRANT_DIALOG
        } else if frame.catalog.is_some() && frame.editor.is_none() {
            catalog::picker_bounds(frame.picker.as_ref().map_or(0, |(_, labels)| labels.len()))
        } else {
            rect(345, y - 143, 835, y + 144)
        };
        if coast {
            rounded(dc,dialog,edge,surface,22);
        } else {
            fill(dc, dialog, BORDER);
            gradient(dc, rect(dialog.left + 1, dialog.top + 2, dialog.right - 1, dialog.bottom - 1), BG, HI);
            gradient(dc, rect(dialog.left, dialog.top, dialog.right, dialog.top + 4), PINK, CYAN);
        }
        let action = |name: &str, r: RECT, focus: bool, enabled: bool| {
            if focus && enabled {
                if coast { rounded(dc,r,accent,end,10); } else { gradient(dc, r, PINK, CYAN); }
                center(midbold, name, r, BG);
            } else {
                rounded(dc, r, edge, raised, 9);
                center(small, name, r, if enabled { TEXT } else { MUTED });
            }
        };
        if let Some(e) = &frame.editor {
            text(dc, bold, &e.title, rect(372, y - 126, 808, y - 92), TEXT, sl);
            text(dc, small, &e.previous, rect(372, y - 89, 808, y - 62), LABEL, sl);
            let draft = l.binding_draft();
            rounded(dc, draft, if e.draft_active { CYAN } else { edge }, surface, 10);
            center(
                bold,
                &e.draft,
                draft,
                if e.draft_is_key { CYAN } else { MUTED },
            );
            text(
                dc,
                small,
                &e.message,
                rect(372, y + 15, 808, y + 68),
                if e.draft_is_key { CYAN } else { LABEL },
                DT_WORDBREAK,
            );
            for (i, (name, enabled)) in e.buttons.iter().enumerate() {
                action(name, l.button(i), i == e.focus, *enabled);
            }
        } else if let Some(((pos, values), (title, description))) = frame.picker.as_ref().zip(grant_prompt) {
            text(dc, bold, title, rect(dialog.left + 24, dialog.top + 12, dialog.right - 24, dialog.top + 53), TEXT, sl);
            text(dc, body, description, rect(dialog.left + 24, dialog.top + 62, dialog.right - 24, dialog.top + 153), LABEL, DT_WORDBREAK);
            for (i, label) in values.iter().take(2).enumerate() {
                action(label, catalog::grant_button(i), *pos == i, true);
            }
        } else if let Some((pos, values)) = &frame.picker
            && frame.catalog.is_some()
        {
            text(
                dc,
                bold,
                if frame.catalog.as_ref().is_some_and(|gallery| gallery.kind == Some(true)) {
                    tr("枪械类别", "Firearm class")
                } else {
                    tr("载具类别", "Vehicle class")
                },
                rect(dialog.left + 24, dialog.top + 10, dialog.right - 132, dialog.top + 56),
                TEXT,
                sl,
            );
            button(tr("取消", "Cancel"), catalog::picker_cancel(values.len()), LABEL);
            for (i, label) in values.iter().enumerate() {
                action(label, catalog::option(values.len(), i), i == *pos, true);
            }
        } else if let Some((pos, values)) = &frame.picker {
            let title = frame
                .picked
                .checked_sub(frame.first)
                .and_then(|i| frame.rows.get(i))
                .map_or(frame.title.as_str(), |row| row.name.as_str());
            text(dc, bold, title, rect(384, y - 110, 701, y - 76), TEXT, sl);
            button(tr("取消", "Cancel"), rect(714, y - 109, 795, y - 77), LABEL);
            for (i, label) in values.iter().enumerate() {
                action(label, l.option(i), i == *pos, true);
            }
        }
    }
}

#[cfg(test)]
pub(crate) unsafe fn draw_for_test(dc: HDC, frame: &Frame) {
    // SAFETY: 测试持有绘制目标。
    let (w, h) = test_dimensions(frame);
    // SAFETY: 测试与实际窗口复用同一条抗锯齿绘制路径。
    unsafe { assert!(render_panel(dc, frame, w, h)) };
}
#[cfg(test)]
pub(crate) fn test_dimensions(frame: &Frame) -> (i32, i32) {
    if frame.mode == Mode::NpcQuick {
        let h = if frame.height > 0 { frame.height } else { 1080 };
        npc_quick::window_size(h * 16 / 9, h, frame.height)
    } else if frame.mode == Mode::Toast || frame.sight.is_some() {
        dimensions(frame)
    } else if frame.f4.as_ref().is_some_and(F4Frame::docked_preview) {
        appearance_panel_size(1920, frame.height.max(1080))
    } else {
        panel_size(4096, frame.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_f4_tabs_keep_raw_area_ids_in_the_legacy_catalog_fallback() {
        let frame = Frame { tabs: NAV_AREAS.iter().map(usize::to_string).collect(), ..Default::default() };
        let layout = Layout::new(frame.height);
        for (position, &id) in NAV_AREAS.iter().enumerate() {
            let area = layout.tab(position, NAV_AREAS.len());
            assert_eq!(target(&frame, (area.left + area.right) / 2, (area.top + area.bottom) / 2), Some(Target::Tab(id)));
        }
    }

    #[test]
    fn appearance_preview_fits_left_of_character_on_wide_and_standard_screens() {
        let frame = Frame { f4: Some(F4Frame { body_slider: Some(BodySliderFrame::default()), ..Default::default() }), ..Default::default() };
        assert_eq!(dimensions(&frame), (APPEARANCE_WIDTH, 700));
        assert_eq!(test_dimensions(&frame), (640, 700));
        for (width, height) in [(1920, 1080), (5120, 1440), (1280, 720)] {
            let (w, h) = appearance_panel_size(width, height);
            assert!(width * 2 / 100 + w <= width * 37 / 100 + 1);
            assert!(h < height && w > 0);
            assert!((f64::from(w) / f64::from(h) - 640. / 700.).abs() < 0.004);
        }
    }

    #[test]
    fn body_drag_keeps_the_painted_channel_until_the_editor_identity_changes() {
        let mut frame = Frame { revision: 31, f4: Some(F4Frame { body_slider: Some(BodySliderFrame {
            lead: "Lucia".into(), ready: true,
            rows: vec![BodySliderRow { id: 19, name: "大腿围".into(), min: -100, max: 100, value: 0, enabled: true }],
            ..Default::default()
        }), ..Default::default() }), ..Default::default() };
        let mut display = Display { requested: Some(frame.clone()), painted: Some(frame.clone()), pointer: None, dirty: false, down: None, body_drag: Some(19) };
        display.move_body_drag(0);
        assert_eq!(display.take_pointer().0.unwrap().target, Target::BodySliderValue(19, -100));
        frame.f4.as_mut().unwrap().body_slider.as_mut().unwrap().rows[0].value = -100;
        display.cancel_moved_rows(&frame);
        assert_eq!(display.body_drag, Some(19));
        display.requested = Some(frame.clone());
        display.record_paint(frame.clone(), true);
        display.move_body_drag(639);
        assert_eq!(display.take_pointer().0.unwrap().target, Target::BodySliderValue(19, 100));
        // 当绘制期间仅收到新的数值时，保留实际已绘制的同一通道身份及拖动。
        let mut updated = frame.clone();
        updated.f4.as_mut().unwrap().body_slider.as_mut().unwrap().rows[0].value = 100;
        display.requested = Some(updated.clone());
        display.record_paint(frame, true);
        assert_eq!(display.body_drag, Some(19));
        display.move_body_drag(349);
        assert_eq!(display.pointer.unwrap().revision, 31);
        updated.revision += 1;
        updated.f4.as_mut().unwrap().body_slider.as_mut().unwrap().group = 1;
        display.cancel_moved_rows(&updated);
        assert!(display.body_drag.is_none() && display.pointer.is_none());
    }

    #[test]
    fn npc_quick_invalidates_pending_input_when_target_is_lost_or_mode_changes() {
        let mut frame = Frame { mode: Mode::NpcQuick, revision: 41, npc_quick: Some(NpcQuickFrame {
            name: "NPC".into(), model: "71458D0B04B43BE6".into(), target_valid: true, selected: 0, ..Default::default()
        }), ..Default::default() };
        let mut display = Display { requested: Some(frame.clone()), painted: Some(frame.clone()), pointer: Some(Pointer {
            revision: 41, target: Target::NpcQuick(0), click: true,
        }), down: Some((41, Target::NpcQuick(0))), dirty: false, body_drag: None };
        assert_eq!(display.painted_revision(Some(0)), Some(41));
        assert_eq!(display.painted_revision(Some(1)), None);
        let quick = frame.npc_quick.as_mut().unwrap();
        quick.target_valid = false;
        quick.selected = 2;
        frame.revision += 1;
        display.cancel_moved_rows(&frame);
        assert!(display.pointer.is_none() && display.down.is_none());
        display.painted = Some(frame.clone());
        display.down = Some((42, Target::NpcQuick(2)));
        let toast = Frame { mode: Mode::Toast, ..Default::default() };
        display.cancel_moved_rows(&toast);
        assert!(display.down.is_none());
    }

    #[test]
    fn npc_history_action_identity_follows_the_painted_row() {
        let frame = Frame { first: 3, revision: 18, f4: Some(F4Frame { ids: vec!["appearance-a".into(), "appearance-b".into()], npc: Some(NpcHistoryFrame::default()), ..Default::default() }), ..Default::default() };
        for target in [Target::NpcClone(4), Target::NpcSwitch(4), Target::NpcFavorite(4), Target::NpcRename(4)] {
            let mut display = Display { requested: Some(frame.clone()), painted: Some(frame.clone()), pointer: Some(Pointer { revision: 18, target, click: true }), dirty: false, down: Some((18, target)), body_drag: None };
            let (_, id) = display.take_pointer();
            assert_eq!(id.as_deref(), Some("appearance-b"));
            let mut next = frame.clone();
            next.f4.as_mut().unwrap().npc.as_mut().unwrap().favorites = true;
            display.cancel_moved_rows(&next);
            assert!(display.down.is_none());
        }
    }

    #[test]
    fn switch_transition_reverses_and_respects_reduced_motion() {
        let now = std::time::Instant::now();
        let mut motion = Motion { at: Some(now), animate: true, ..Motion::default() };
        let mut frame = Frame {
            controls: vec![Control::Switch(false)],
            rows: vec![Row { name: "模式".into(), value: String::new(), on: false, enabled: true }],
            ..Frame::default()
        };
        let at = |ms| now + std::time::Duration::from_millis(ms);
        motion.update(Some(&frame), at(25));
        frame.controls[0] = Control::Switch(true);
        assert!(motion.update(Some(&frame), at(60)));
        let mid = motion.switches[0].1;
        assert!((1..248).contains(&mid));
        frame.controls[0] = Control::Switch(false);
        motion.update(Some(&frame), at(77));
        assert!(motion.switches[0].1 < mid);
        motion.animate = false;
        motion.update(Some(&frame), at(90));
        assert_eq!((motion.switches[0].1, motion.alpha), (0, 248));
        motion.update(None, at(95));
        assert_eq!(motion.alpha, 0);
    }

    #[test]
    fn f4_section_transition_advances_and_respects_reduced_motion() {
        let now = std::time::Instant::now();
        let mut motion = Motion { at: Some(now), animate: true, f4_level: 255, ..Motion::default() };
        let mut frame = Frame { tab: Some(0), f4: Some(F4Frame::default()), ..Frame::default() };
        let at = |ms| now + std::time::Duration::from_millis(ms);
        motion.update(Some(&frame), at(16));
        assert_eq!(motion.f4_level, 255);
        frame.tab = Some(4);
        assert!(motion.update(Some(&frame), at(32)));
        let first = motion.f4_level;
        assert!((174..255).contains(&first));
        assert!(motion.update(Some(&frame), at(48)));
        assert!(motion.f4_level > first);
        motion.animate = false;
        frame.tab = Some(0);
        motion.update(Some(&frame), at(64));
        assert_eq!(motion.f4_level, 255);
    }

    #[test]
    fn immersive_focus_reverses_and_snaps_on_view_change() {
        let now = std::time::Instant::now();
        let mut motion = Motion { at: Some(now), animate: true, f4_level: 255, ..Motion::default() };
        let mut frame = Frame {
            tab: Some(0), f4: Some(F4Frame::default()),
            rows: (0..4).map(|i| Row { name: format!("row {i}"), value: String::new(), enabled: true, on: false }).collect(),
            ..Frame::default()
        };
        let at = |ms| now + std::time::Duration::from_millis(ms);
        motion.update(Some(&frame), at(16));
        let origin = motion.f4_focus.unwrap().1;
        frame.picked = 1;
        assert!(motion.update(Some(&frame), at(32)));
        let middle = motion.f4_focus.unwrap().1;
        assert!(middle > origin && middle < origin + 50);
        frame.picked = 0;
        motion.update(Some(&frame), at(48));
        assert!(motion.f4_focus.unwrap().1 < middle);
        frame.first = 3;
        frame.picked = 3;
        motion.update(Some(&frame), at(64));
        assert_eq!(motion.f4_focus, Some((3, origin)));
        motion.animate = false;
        frame.picked = 4;
        motion.update(Some(&frame), at(80));
        assert_eq!(motion.f4_focus, Some((3, origin + 50)));
        assert_eq!(motion.alpha, 230);
    }

    #[test]
    fn v1_controls_use_drawn_bounds_and_block_background() {
        for h in [720, 900, 1080, 1440] {
            let l = Layout::new(h);
            let mut frame = Frame {
                height: h,
                tabs: vec!["载具".into(); TAB_ORDER.len()],
                tab: Some(2),
                rows: vec![Row { name: "测试".into(), value: "".into(), enabled: true, on: false }; 2],
                row_keys: vec![Some("F3".into()), None],
                controls: vec![Control::Run, Control::Value(0, 3)],
                shortcut: Some((11, None)),
                ..Frame::default()
            };
            let at = |f: &Frame, r: RECT| target(f, (r.left + r.right) / 2, (r.top + r.bottom) / 2);
            assert_eq!(at(&frame, l.header(true)), Some(Target::Close));
            assert_eq!(at(&frame, l.tab(2, frame.tabs.len())), Some(Target::Tab(2)));
            assert_eq!(at(&frame, l.tab(7, frame.tabs.len())), Some(Target::Tab(9)));
            assert_eq!(at(&frame, l.tab(8, frame.tabs.len())), Some(Target::Tab(7)));
            assert_eq!(at(&frame, l.tab(9, frame.tabs.len())), Some(Target::Tab(8)));
            assert_eq!(at(&frame, l.bind()), Some(Target::Configure(11)));
            assert_eq!(at(&frame, l.key(0, "F3")), Some(Target::Key(0)));
            assert_eq!(
                at(&frame, l.adjust(1, false, l.control_end(&frame, 1))),
                Some(Target::Adjust(1, false))
            );
            for chord in ["F2", "Ctrl+Shift+A"] {
                frame.row_keys[1] = Some(chord.into());
                let badge = l.key(1, chord);
                let end = l.control_end(&frame, 1);
                assert!(l.adjust(1, true, end).right < badge.left);
                assert_eq!(at(&frame, badge), Some(Target::Key(1)));
                for forward in [true, false] {
                    assert_eq!(at(&frame, l.adjust(1, forward, end)), Some(Target::Adjust(1, forward)));
                }
            }
            assert_eq!(target(&frame, 300, l.center(2)), None);
            frame.picker = Some((1, vec!["原始".into(), "减半".into(), "关闭".into()]));
            assert_eq!(at(&frame, l.option(2)), Some(Target::Option(2)));
            assert_eq!(at(&frame, l.header(true)), None);
            frame.picker = None;
            frame.editor = Some(Editor {
                title: "快捷键".into(),
                previous: "".into(),
                draft: "".into(),
                draft_is_key: false,
                draft_active: false,
                message: "".into(),
                buttons: [("保存".into(), false), ("清除".into(), true), ("取消".into(), true)],
                focus: 2,
            });
            assert_eq!(at(&frame, l.binding_draft()), Some(Target::BindingDraft));
            assert_eq!(at(&frame, l.button(0)), None);
            assert_eq!(at(&frame, l.button(2)), Some(Target::BindingButton(2)));
            assert_eq!(at(&frame, l.tab(2, frame.tabs.len())), None);
        }
        assert_eq!(Layout::new(1080).height, HEIGHT);
        assert_eq!((Layout::new(720).height, capacity(720)), (700, 10));
        assert_eq!(panel_size(1280, 720), (958, 568));
        assert_eq!(panel_size(1920, 1080), (1180, 700));
        assert_eq!(panel_size(2560, 1440), (1573, 933));
    }

    #[test]
    fn v1_items_and_add_items_draw_and_hit_test() {
        let tabs = ["玩家", "角色", "载具", "物品", "传送", "地点", "世界", "设置", "关于"];
        let mut frame = Frame {
            revision: 1,
            english: false,
            tabs: tabs.map(str::to_owned).to_vec(),
            tab: None,
            breadcrumb: "主菜单".into(),
            title: String::new(),
            mode: Mode::Rows,
            rows: Vec::new(),
            first: 0,
            picked: 0,
            detail: String::new(),
            note: "准备就绪".into(),
            ..Frame::default()
        };
        let snapshots = std::env::var_os("MANDYMENU_V342_SHOTS").map(std::path::PathBuf::from);
        frame.tab = Some(3);
        frame.title = "物品".into();
        frame.picked = 3;
        frame.detail =
            "确认一次，将所选金额加入当前角色的随身现金。\n\n随身现金 · $1,250\n随身现金上限 · $20,000".into();
        frame.rows = [
            ("无限弹药", "关闭", true),
            ("一键补满弹药", "不可用", false),
            ("无限备弹", "不可用", false),
            ("增加现金 $100", "执行", true),
            ("增加现金 $1,000", "执行", true),
            ("增加现金 $10,000", "执行", true),
            ("装备预设", "›", true),
            ("添加物品", "›", true),
        ]
        .into_iter()
        .map(|(name, value, enabled)| Row { name: name.into(), value: value.into(), enabled, on: false })
        .collect();
        for index in [3, 4, 5, 6] {
            assert_eq!(target(&frame, 177, ROW_TOP + index as i32 * ROW_STEP + 1), Some(Target::Row(index)));
        }
        draw_snapshot(&frame, snapshots.as_deref(), "v342-items.bmp");

        frame.picked = 1;
        frame.detail = "将当前角色已持有武器的弹匣和备弹补到游戏允许的上限。".into();
        frame.note = "一键补满弹药 · 所有武器的弹药已满".into();
        frame.rows[1].value = "执行".into();
        frame.rows[1].enabled = true;
        frame.rows[2].value = "关闭".into();
        frame.rows[2].enabled = true;
        assert_eq!(target(&frame, 177, ROW_TOP + ROW_STEP + 1), Some(Target::Row(1)));
        draw_snapshot(&frame, snapshots.as_deref(), "v35-ammo-refill.bmp");

        frame.picked = 2;
        frame.detail = "开火消耗弹匣，换弹时备弹不会减少。\n\n仅本次会话。".into();
        frame.note = "无限备弹 · 开启".into();
        frame.rows[2].value = "开启".into();
        frame.rows[2].on = true;
        assert_eq!(target(&frame, 177, ROW_TOP + 2 * ROW_STEP + 1), Some(Target::Row(2)));
        draw_snapshot(&frame, snapshots.as_deref(), "v35-ammo-reserve.bmp");

        frame.title = "添加物品".into();
        frame.breadcrumb = "主菜单 / 物品".into();
        frame.picked = 0;
        frame.detail = "使用游戏内名称，且只列本次游戏发放表能发放的武器。".into();
        frame.note = "准备就绪".into();
        frame.rows = ["按名称发放单把武器", "常规武器 141", "工具 3", "待识别 307", "全部物品 569"]
            .into_iter()
            .map(|name| Row { name: name.into(), value: "›".into(), enabled: true, on: false })
            .collect();
        assert_eq!(target(&frame, 177, ROW_TOP + 1), Some(Target::Row(0)));
        assert_eq!(target(&frame, 177, ROW_TOP + 4 * ROW_STEP + 1), Some(Target::Row(4)));
        draw_snapshot(&frame, snapshots.as_deref(), "v342-add-items.bmp");

        let mut display = Display {
            requested: Some(frame.clone()),
            painted: Some(frame.clone()),
            pointer: None,
            dirty: false,
            down: None,
            body_drag: None,
        };
        assert_eq!(display.painted_revision(None), Some(1));
        assert_eq!(display.painted_revision(Some(0)), Some(1));
        assert_eq!(display.painted_revision(Some(1)), None);
        display.record_paint(frame.clone(), false);
        assert!(display.painted.is_none() && display.dirty);
        display.record_paint(frame, true);
        assert_eq!(display.painted.as_ref().map(|painted| painted.revision), Some(1));
    }

    pub(super) fn draw_snapshot(frame: &Frame, folder: Option<&std::path::Path>, name: &str) {
        let compact = frame.f4.as_ref().is_some_and(F4Frame::docked_preview);
        let (width, height) = if compact { dimensions(frame) } else { (WIDTH, HEIGHT) };
        draw_snapshot_at(frame, folder, name, width, height);
    }

    pub(super) fn draw_snapshot_at(frame: &Frame, folder: Option<&std::path::Path>, name: &str, width: i32, height: i32) {
        let compact = frame.f4.as_ref().is_some_and(F4Frame::docked_preview);
        // SAFETY: 测试创建、使用和释放离屏绘图目标，DIB 指针在位图释放前有效。
        unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            assert!(!dc.is_null());
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = width;
            info.bmiHeader.biHeight = -height;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            let mut address = std::ptr::null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut address, std::ptr::null_mut(), 0);
            assert!(!bitmap.is_null() && !address.is_null());
            let old = SelectObject(dc, bitmap);
            if frame.f4.is_some() {
                assert!(render_panel(dc, frame, width, height));
            } else {
                draw(dc, frame, &[]);
            }
            GdiFlush();
            if frame.f4.as_ref().is_some_and(|f| f.wardrobe.is_some()) {
                let footer=GetPixel(dc,9*width/640,800*height/820);
                if frame.f4.as_ref().unwrap().appearance_name.is_none() { assert_eq!(footer,rgb(10,16,21)); }
                else { assert_ne!(footer,rgb(10,16,21)); }
            } else if compact {
                assert_ne!(GetPixel(dc, 9 * width / APPEARANCE_WIDTH, 300 * height / 700), rgb(13, 20, 25));
                assert_eq!(GetPixel(dc, 9 * width / APPEARANCE_WIDTH, 680 * height / 700), rgb(10, 16, 21));
            } else if frame.f4.is_some() {
                if frame.f4.as_ref().and_then(|f| f.npc.as_ref()).and_then(|npc| npc.rename.as_ref()).is_some() {
                    assert_ne!(GetPixel(dc, 9, 300), rgb(13, 20, 25));
                } else if frame.editor.is_some() || frame.picker.is_some() {
                    assert_ne!(GetPixel(dc, 9, 300), rgb(13, 20, 25));
                    assert_ne!(GetPixel(dc, 346, 208), GetPixel(dc, 833, 208));
                } else {
                    assert_eq!(GetPixel(dc, 9, 300), rgb(13, 20, 25));
                    assert_eq!(GetPixel(dc, 9, 680), rgb(10, 16, 21));
                    assert_ne!(GetPixel(dc, 513, 35), GetPixel(dc, 680, 35));
                }
            } else {
                assert_eq!(GetPixel(dc, 0, 1), PINK);
                assert_eq!(GetPixel(dc, WIDTH - 1, 1), CYAN);
            }
            if let Some(folder) = folder {
                let len = (width * height * 4) as usize;
                let mut file = Vec::with_capacity(len + 54);
                file.extend(b"BM");
                file.extend(((54 + len) as u32).to_le_bytes());
                file.extend([0u8; 4]);
                file.extend(54u32.to_le_bytes());
                file.extend(40u32.to_le_bytes());
                file.extend(width.to_le_bytes());
                file.extend((-height).to_le_bytes());
                file.extend(1u16.to_le_bytes());
                file.extend(32u16.to_le_bytes());
                file.extend([0u8; 24]);
                file.extend(std::slice::from_raw_parts(address.cast::<u8>(), len));
                std::fs::write(folder.join(name), file).unwrap();
            }
            SelectObject(dc, old);
            DeleteObject(bitmap);
            DeleteDC(dc);
        }
    }

    #[test]
    fn c6_ragdoll_control_draws_and_is_reachable() {
        let mut frame = Frame {
            revision: 1,
            english: false,
            tabs: ["玩家", "角色", "载具", "物品", "传送", "地点", "世界", "设置", "关于"]
                .map(str::to_owned)
                .to_vec(),
            tab: Some(0),
            breadcrumb: "主菜单".into(),
            title: "玩家".into(),
            mode: Mode::Rows,
            first: 0,
            picked: 7,
            rows: [
                "恢复生命与修理载具",
                "无敌模式",
                "锁定零通缉",
                "增加通缉点数",
                "减少通缉点数",
                "清除通缉",
                "切换为附近角色",
                "防止布娃娃倒地",
            ]
            .into_iter()
            .map(|name| Row { name: name.into(), value: "执行".into(), enabled: true, on: false })
            .collect(),
            detail:
                "防止当前角色因撞击或跌落触发布娃娃倒地。关闭或离开当前角色时恢复它原有的设置。\n\n仅本次会话。"
                    .into(),
            note: "防止布娃娃倒地 · 开启".into(),
            ..Frame::default()
        };
        frame.rows[1].value = "关闭".into();
        frame.rows[2].value = "关闭".into();
        frame.rows[7].value = "开启".into();
        frame.rows[7].on = true;
        frame.rows.remove(0);
        frame.first = 1;
        let snapshots = std::env::var_os("MANDYMENU_C6_SHOTS").map(std::path::PathBuf::from);
        assert_eq!(target(&frame, 177, ROW_TOP + 6 * ROW_STEP + 1), Some(Target::Row(7)));
        draw_snapshot(&frame, snapshots.as_deref(), "c6-native-enabled.bmp");

        frame.rows[6].value = "等待可操作角色".into();
        frame.rows[6].on = false;
        frame.detail = "等待可操作角色\n\n当前状态 · 开启\n\n仅本次会话。".into();
        frame.note = "防止布娃娃倒地 · 等待可操作角色".into();
        draw_snapshot(&frame, snapshots.as_deref(), "c6-native-waiting.bmp");
    }

    #[test]
    fn c7_driver_switch_is_reachable_while_armed_outside_driver_seat() {
        let mut frame = Frame {
            revision: 1, english: false,
            tabs: ["玩家", "角色", "载具", "物品", "传送", "地点", "世界", "设置", "关于"].map(str::to_owned).to_vec(),
            tab: Some(2), breadcrumb: "主菜单".into(), title: "载具".into(), mode: Mode::Rows,
            first: 0, picked: 1,
            rows: [
                ("维修当前载具", "执行", true, false),
                ("载具无敌", "开启", true, true),
                ("引擎强化", "不可用", false, false),
            ].into_iter().map(|(name, value, enabled, on)| Row {
                name: name.into(), value: value.into(), enabled, on,
            }).collect(),
            detail: "保护你正在驾驶的载具。关闭、下车、换到乘客位或换车时恢复旧车原有防护。开关开启时，自动保护下一辆你驾驶的载具。\n\n仅本次会话。".into(),
            note: "载具无敌 · 开启".into(),
            ..Frame::default()
        };
        let snapshots = std::env::var_os("MANDYMENU_C7_SHOTS").map(std::path::PathBuf::from);
        let switch_position = (177, ROW_TOP + ROW_STEP + ROW_HEIGHT / 2);
        assert_eq!(target(&frame, switch_position.0, switch_position.1), Some(Target::Row(1)));
        draw_snapshot(&frame, snapshots.as_deref(), "c7-native-driving.bmp");

        frame.rows[1].value = "等待驾驶载具".into();
        frame.rows[1].on = false;
        frame.detail = "等待驾驶载具\n\n当前状态 · 开启\n\n仅本次会话。".into();
        frame.note = "载具无敌 · 等待驾驶载具".into();
        assert_eq!(target(&frame, switch_position.0, switch_position.1), Some(Target::Row(1)));
        draw_snapshot(&frame, snapshots.as_deref(), "c7-native-passenger.bmp");
    }

    #[test]
    fn c9_waypoint_draws_available_and_waiting_states() {
        let mut frame = Frame {
            revision: 1,
            english: false,
            tabs: ["玩家", "角色", "载具", "物品", "传送", "地点", "世界", "设置", "关于"]
                .map(str::to_owned)
                .to_vec(),
            tab: Some(4),
            breadcrumb: "主菜单".into(),
            title: "传送".into(),
            mode: Mode::Rows,
            first: 0,
            picked: 0,
            rows: [
                ("传送到地图标记", "执行", true),
                ("穿墙移动", "关闭", true),
                ("向前传送 25 米", "执行", true),
                ("向上传送 25 米", "执行", true),
                ("保存当前位置", "执行", true),
                ("前往已保存位置", "执行", true),
            ]
            .into_iter()
            .map(|(name, value, enabled)| Row { name: name.into(), value: value.into(), enabled, on: false })
            .collect(),
            detail: "步行时执行。取得标记处的地面高度后移动。找不到地面时留在原地。".into(),
            note: String::new(),
            ..Frame::default()
        };
        let snapshots = std::env::var_os("MANDYMENU_C9_SHOTS").map(std::path::PathBuf::from);
        assert_eq!(target(&frame, 177, ROW_TOP + ROW_HEIGHT / 2), Some(Target::Row(0)));
        draw_snapshot(&frame, snapshots.as_deref(), "c9-native-ready.bmp");

        frame.rows[0].value = "确认中".into();
        frame.rows[0].enabled = false;
        frame.detail = "正在确认标记点地面".into();
        frame.note = "传送到地图标记 · 正在确认标记点地面".into();
        draw_snapshot(&frame, snapshots.as_deref(), "c9-native-waiting.bmp");
    }

    #[test]
    fn panel_size_follows_4k_200_dpi_and_caps_within_viewport() {
        assert_eq!(panel_size_for_dpi(1920, 1080, 1.0), (WIDTH, HEIGHT));
        assert_eq!(panel_size_for_dpi(3840, 2160, 2.0), (WIDTH * 2, HEIGHT * 2));
        let (w250, h250) = panel_size_for_dpi(3840, 2160, 2.5);
        assert_eq!(w250, ((WIDTH as f32 * 2.5).round() as i32).min(3840 - 40));
        assert_eq!(h250, ((HEIGHT as f32 * 2.5).round() as i32).min(2160 - 40));
        let (aw, ah) = appearance_panel_size_for_dpi(3840, 2160, 2.0);
        assert!(aw >= 920 && aw <= 1280, "4K 200% appearance width={aw}");
        assert!(ah >= 1400 && ah <= 2160 - 80, "4K 200% appearance height={ah}");
    }

    #[test]
    fn motion_open_and_close_animations_cover_all_three_themes() {
        let now = std::time::Instant::now();
        for theme in [
            crate::menu_d2d::THEME_OBSIDIAN,
            crate::menu_d2d::THEME_VICE,
            crate::menu_d2d::THEME_VISOR,
        ] {
            let mut motion = Motion { at: Some(now), animate: true, ..Motion::default() };
            let frame = Frame {
                menu_theme: theme,
                f4: Some(F4Frame::default()),
                ..Frame::default()
            };
            let mut t_ms = 0u64;
            for _ in 0..4 {
                t_ms += 16;
                assert!(motion.update(Some(&frame), now + std::time::Duration::from_millis(t_ms)));
            }
            assert!(motion.open_t > 0.2 && motion.open_t < 1.0, "theme={theme} mid open_t={}", motion.open_t);
            assert!(!motion.closing);
            for _ in 0..16 {
                t_ms += 16;
                motion.update(Some(&frame), now + std::time::Duration::from_millis(t_ms));
            }
            assert!((motion.open_t - 1.0).abs() < 0.001, "theme={theme} settled open_t={}", motion.open_t);
            assert!(motion.closing_frame.is_some());

            // 关闭后立刻进入 closing=true，保留 closing_frame 直至 open_t 归零
            t_ms += 40;
            assert!(motion.update(None, now + std::time::Duration::from_millis(t_ms)));
            assert!(motion.closing);
            assert!(motion.open_t > 0.1 && motion.open_t < 0.9, "theme={theme} mid close_t={}", motion.open_t);
            assert!(motion.closing_frame.is_some());
            for _ in 0..12 {
                t_ms += 16;
                motion.update(None, now + std::time::Duration::from_millis(t_ms));
            }
            assert_eq!(motion.open_t, 0.0);
            assert_eq!(motion.alpha, 0);
            assert!(motion.closing_frame.is_none());
        }
    }

    #[test]
    fn wardrobe_camera_state_never_deadlocks_when_menu_is_visible_and_active() {
        let (tx, rx) = std::sync::mpsc::channel();
        // SAFETY: 短暂创建本进程前台可见窗口以完整复现唤出首帧后的锁路径。
        let test_hwnd = unsafe {
            let class: Vec<u16> = "CyberMenuDeadlockRepro\0".encode_utf16().collect();
            let instance = GetModuleHandleW(std::ptr::null());
            let wc = WNDCLASSW {
                lpfnWndProc: Some(DefWindowProcW),
                hInstance: instance,
                lpszClassName: class.as_ptr(),
                ..std::mem::zeroed()
            };
            let _ = RegisterClassW(&wc);
            let h = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                class.as_ptr(),
                class.as_ptr(),
                WS_POPUP | WS_VISIBLE,
                0, 0, 4, 4,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
            windows_sys::Win32::UI::WindowsAndMessaging::SetForegroundWindow(h);
            h
        };
        let fg = foreground_game();
        let prev_vis = VISIBLE.swap(true, Ordering::AcqRel);
        let prev_int = INTERACTIVE.swap(true, Ordering::AcqRel);
        let prev_game = GAME.swap(fg.map_or(test_hwnd as usize, |h| h as usize), Ordering::AcqRel);
        {
            let mut d = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            d.requested = Some(Frame {
                mode: Mode::Rows,
                menu_theme: crate::menu_d2d::THEME_VISOR,
                f4: Some(F4Frame::default()),
                ..Frame::default()
            });
        }
        std::thread::spawn(move || {
            let res = wardrobe_camera_state();
            let _ = tx.send(res);
        });
        let got = rx.recv_timeout(std::time::Duration::from_millis(400));
        if got.is_ok() {
            VISIBLE.store(prev_vis, Ordering::Release);
            INTERACTIVE.store(prev_int, Ordering::Release);
            GAME.store(prev_game, Ordering::Release);
            DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner).requested = None;
            unsafe { windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow(test_hwnd); }
        }
        assert!(
            got.is_ok(),
            "wardrobe_camera_state() deadlocked on re-entrant DISPLAY.lock() when foreground={:?}!",
            fg.map(|h| h as usize)
        );
    }

    #[test]
    fn d2d_4k_200dpi_frame_time_probe() {
        // SAFETY: 离屏隐藏 WS_EX_LAYERED 窗口测试 4K 200% DPI 尺寸下的实际帧耗。
        unsafe {
            let class: Vec<u16> = "CyberMenu4KBench\0".encode_utf16().collect();
            let instance = GetModuleHandleW(std::ptr::null());
            let wc = WNDCLASSW {
                lpfnWndProc: Some(DefWindowProcW),
                hInstance: instance,
                lpszClassName: class.as_ptr(),
                ..std::mem::zeroed()
            };
            let _ = RegisterClassW(&wc);
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class.as_ptr(),
                class.as_ptr(),
                WS_POPUP,
                0, 0, 2472, 1512,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
            assert!(!hwnd.is_null());
            let frame = Frame {
                revision: 1,
                menu_theme: crate::menu_d2d::THEME_VISOR,
                esp_theme: 0,
                active_count: 31,
                tab: Some(0),
                tabs: vec!["常用", "警务", "玩家", "角色", "载具", "小队", "装备", "传送", "目镜", "世界", "任务", "设置"]
                    .into_iter().map(str::to_owned).collect(),
                rows: (0..8).map(|i| Row { name: format!("功能项目 {i}"), value: "开启".into(), on: i % 2 == 0, enabled: true }).collect(),
                controls: (0..8).map(|i| Control::Switch(i % 2 == 0)).collect(),
                f4: Some(F4Frame {
                    groups: vec!["核心防护".into(), "专项防护".into(), "资金".into()],
                    ..Default::default()
                }),
                ..Frame::default()
            };
            *PLACED.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = [100, 100, 2360, 1400];
            *PAD_PHYS.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = (56, 56);
            assert!(present_d2d(hwnd, &frame, 0.25, false, None));
            let t0 = std::time::Instant::now();
            for i in 0..5 {
                let anim_t = 0.2 + i as f32 * 0.15;
                assert!(present_d2d(hwnd, &frame, anim_t, false, Some(Target::Row(1))));
            }
            let anim_ms = t0.elapsed().as_secs_f64() * 1000.0 / 5.0;
            let t1 = std::time::Instant::now();
            for _ in 0..5 {
                assert!(present_d2d(hwnd, &frame, 1.0, false, Some(Target::Row(1))));
            }
            let steady_ms = t1.elapsed().as_secs_f64() * 1000.0 / 5.0;
            eprintln!("4K_200DPI_BENCH(2472x1512): anim_avg={anim_ms:.2}ms steady_avg={steady_ms:.2}ms");
            assert!(anim_ms < 60.0 && steady_ms < 50.0, "4K D2D too slow: anim={anim_ms:.2}ms steady={steady_ms:.2}ms");
            crate::menu_d2d::release_hwnd(hwnd);
            windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow(hwnd);
            *PLACED.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = [0; 4];
            *PAD_PHYS.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = (0, 0);
        }
    }
}
