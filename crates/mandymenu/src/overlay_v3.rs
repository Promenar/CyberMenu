//! MandyMenu 的无焦点 GDI 覆盖层。窗口线程只处理坐标和绘制，游戏操作由菜单 tick 执行。
use std::cell::Cell;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

#[path = "overlay_catalog_v23.rs"]
mod catalog;
pub(crate) use catalog::{CatalogFrame, catalog_capacity};

#[path = "overlay_police_v262.rs"]
mod police_hud;
pub(crate) use police_hud::{PoliceHud, PoliceHudPhase, publish_police_hud};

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
    Value(usize, usize),
    Sub,
    Stop,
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
    pub catalog: Option<CatalogFrame>,
    pub sight: Option<Sight>,
    pub height: i32,
    pub total: usize,
    pub controls: Vec<Control>,
    pub persistence: String,
    pub balance: String,
    pub picker: Option<(usize, Vec<String>)>,
    pub revision: u64,
    pub english: bool,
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
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Target {
    CatalogMode(bool),
    CatalogQuery,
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
    Close,
    Back,
    Empty,
    Key(usize),
    Step(bool),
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
}

// 动画只影响画面。关闭、失焦和切换弹窗时的按键归属不等待淡出。
#[derive(Default)]
struct Motion {
    at: Option<std::time::Instant>,
    alpha: u8,
    switches: Vec<(String, u8)>,
    animate: bool,
}
impl Motion {
    fn approach(value: u8, target: u8, step: u8) -> u8 {
        if value < target {
            value.saturating_add(step).min(target)
        } else {
            value.saturating_sub(step).max(target)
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
        let ms = prev.map_or(25, |t| now.saturating_duration_since(t).as_millis().clamp(1, 50));
        let step = if self.animate { (ms * 248 / 140).max(1) as u8 } else { 255 };
        self.alpha = Self::approach(self.alpha, if frame.is_some() { 248 } else { 0 }, step);
        let Some(f) = frame else { return false };
        let mut repaint = false;
        self.switches.resize_with(f.rows.len(), Default::default);
        for (i, (label, level)) in self.switches.iter_mut().enumerate() {
            let Some(Control::Switch(on)) = f.controls.get(i) else {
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
static MOTION: Mutex<Motion> = Mutex::new(Motion { at: None, alpha: 0, switches: Vec::new(), animate: false });

static DISPLAY: Mutex<Display> =
    Mutex::new(Display { requested: None, painted: None, pointer: None, dirty: false, down: None });
static OVERLAY: AtomicUsize = AtomicUsize::new(0);
static GAME: AtomicUsize = AtomicUsize::new(0);
static POINTER_OWNER: AtomicUsize = AtomicUsize::new(0);
static VISIBLE: AtomicBool = AtomicBool::new(false);
static INTERACTIVE: AtomicBool = AtomicBool::new(false);
static BINDING_CAPTURE: AtomicBool = AtomicBool::new(false);
static PLACED: Mutex<[i32; 4]> = Mutex::new([0; 4]);
static SOFTWARE_CURSOR: Mutex<Option<(i32, i32)>> = Mutex::new(None);
thread_local! {
    static MENU_RAISED: Cell<bool> = const { Cell::new(false) };
}
pub(crate) fn publish(frame: Option<Frame>) {
    let mut display = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if display.requested != frame {
        display.requested = frame;
        display.dirty = true;
    }
    if display.requested.is_none() {
        display.pointer = None;
        display.down = None;
    }
}

pub(crate) fn painted_revision(selection: Option<usize>) -> Option<u64> {
    DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner).painted_revision(selection)
}

pub(crate) fn pointer() -> Option<Pointer> {
    DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner).pointer.take()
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
}

pub(crate) fn set_binding_capture(active: bool) {
    BINDING_CAPTURE.store(active, Ordering::Release);
}

pub(crate) fn binding_capture() -> bool {
    BINDING_CAPTURE.load(Ordering::Acquire) && focused()
}

const WM_MOUSE_LEAVE: u32 = 0x02A3;
const WIDTH: i32 = 1180;
const KEY_COLOR: u32 = rgb(1, 2, 3);
fn panel_size(width: i32, height: i32) -> (i32, i32) {
    let h = if height == 0 { 1080 } else { height };
    let k = (f64::from((h * 117 / 1080).clamp(95, 275)) / 117.)
        .min(f64::from(width - 28) / f64::from(WIDTH))
        .min(f64::from(h - 78) / 700.);
    ((f64::from(WIDTH) * k).round() as i32, (700. * k).round() as i32)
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
    fn tab(self, i: usize) -> RECT {
        let x = |j: usize| 70 + 1040 * j as i32 / 9;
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
    if let Some(p) = &frame.sight {
        (p.width.max(1), p.height.max(1))
    } else if frame.mode == Mode::Toast {
        (TOAST_WIDTH, TOAST_HEIGHT)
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
        if frame.catalog.is_some() {
            return catalog::picker_target(values.len(), x, y);
        }
        if hit(rect(714, l.height / 2 - 109, 795, l.height / 2 - 77)) {
            return Some(Target::Back);
        }
        return (0..values.len()).find(|&i| hit(l.option(i))).map(Target::Option);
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
    if let Some(i) = (0..frame.tabs.len()).find(|&i| hit(l.tab(i))) {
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

unsafe fn window_thread() {
    // SAFETY: 字符串和消息缓冲区在 Win32 调用期间有效，窗口由当前线程所有。
    unsafe {
        let class: Vec<u16> = "MandyMenuV31\0".encode_utf16().collect();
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
            tracing::warn!("mandymenu: the window could not be created");
            return;
        }
        SetLayeredWindowAttributes(hwnd, 0, 248, LWA_ALPHA);
        OVERLAY.store(hwnd as usize, Ordering::Release);
        SetTimer(hwnd, 1, 25, None);
        let mut police_hud = police_hud::Window::create(instance);
        if police_hud.is_none() {
            tracing::warn!("mandymenu: 创建警援监控窗口失败");
        }
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
            if msg.message == WM_TIMER && msg.hwnd == hwnd && msg.wParam == 1
                && let Some(police_hud) = &mut police_hud
            {
                police_hud.tick(MENU_RAISED.replace(false));
            }
        }
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // SAFETY: 回调仅使用当前窗口和 Win32 消息参数。
    unsafe {
        match msg {
            WM_TIMER => step(hwnd),
            WM_PAINT => paint(hwnd),
            WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
            WM_NCHITTEST if !INTERACTIVE.load(Ordering::Acquire) => return HTTRANSPARENT as LRESULT,
            WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_RBUTTONUP => {
                if !capture_active() {
                    return 0;
                }
                let [_, _, w, h] = *PLACED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                let x = (lparam as i16 as i32) * WIDTH / w.max(1);
                let mut display = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                let Some(frame) = display.painted.as_ref() else { return 0 };
                if frame.sight.is_some() {
                    return 0;
                }
                let y = ((lparam >> 16) as i16 as i32) * dimensions(frame).1 / h.max(1);
                let hit = if matches!(msg, WM_RBUTTONDOWN | WM_RBUTTONUP) {
                    Some(Target::Back)
                } else {
                    target(frame, x, y)
                };
                let hit = hit.map(|target| (frame.revision, target));
                match msg {
                    WM_LBUTTONDOWN | WM_RBUTTONDOWN => {
                        let mut tracking = TRACKMOUSEEVENT {
                            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd,
                            dwHoverTime: 0,
                        };
                        display.down = if TrackMouseEvent(&mut tracking) != 0 { hit } else { None };
                    }
                    WM_LBUTTONUP | WM_RBUTTONUP => {
                        if let Some((revision, target)) = hit.filter(|hit| Some(*hit) == display.down.take()) {
                            display.pointer = Some(Pointer { revision, target, click: true });
                        }
                        display.down = None;
                    }
                    WM_MOUSEMOVE if display.down.is_none() && !display.pointer.is_some_and(|p| p.click) => {
                        static LAST: Mutex<Option<(i32, i32)>> = Mutex::new(None);
                        if LAST.lock().unwrap_or_else(std::sync::PoisonError::into_inner).replace((x, y))
                            != Some((x, y))
                            && let Some((revision, Target::Row(i) | Target::Key(i) | Target::Adjust(i, _))) =
                                hit
                        {
                            display.pointer = Some(Pointer { revision, target: Target::Row(i), click: false });
                        }
                    }
                    _ => {}
                }
            }
            WM_MOUSE_LEAVE | WM_CANCELMODE | WM_CAPTURECHANGED => {
                DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner).down = None;
            }
            WM_MOUSEWHEEL if capture_active() => {
                let mut display = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                if let Some(frame) = &display.painted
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
    if previous == next {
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
        if installed {
            let _ = PostMessageW(game, WM_NULL, 0, 0);
        }
    }
}

fn hide(hwnd: HWND) {
    *MOTION.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Motion::default();
    update_pointer_owner(std::ptr::null_mut(), hwnd);
    GAME.store(0, Ordering::Release);
    if VISIBLE.swap(false, Ordering::AcqRel) {
        // SAFETY: 覆盖层窗口由当前 UI 线程创建。
        unsafe { ShowWindow(hwnd, SW_HIDE) };
    }
    let mut display = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    display.pointer = None;
    display.down = None;
    display.painted = None;
    *SOFTWARE_CURSOR.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}

unsafe fn step(hwnd: HWND) {
    // SAFETY: 仅当前窗口线程调用，RECT 与 POINT 的指针在调用期间有效。
    unsafe {
        let (mode, aiming, dirty, alpha, alpha_changed) = {
            let mut display = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let frame = display.requested.as_ref();
            if frame.is_none() && !VISIBLE.load(Ordering::Acquire) {
                return;
            }
            let mut motion = MOTION.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let old = motion.alpha;
            let moving = motion.update(frame, std::time::Instant::now());
            (
                frame.map(|f| f.mode.clone()),
                frame.is_some_and(|f| f.sight.is_some()),
                std::mem::take(&mut display.dirty) || moving,
                motion.alpha,
                old != motion.alpha,
            )
        };
        let Some(game) = foreground_game() else {
            hide(hwnd);
            return;
        };
        static AIMING: AtomicBool = AtomicBool::new(false);
        if AIMING.swap(aiming, Ordering::Relaxed) != aiming || alpha_changed {
            SetLayeredWindowAttributes(
                hwnd,
                KEY_COLOR,
                alpha,
                if aiming { LWA_COLORKEY | LWA_ALPHA } else { LWA_ALPHA },
            );
        }
        if mode.is_none() {
            if INTERACTIVE.swap(false, Ordering::AcqRel) {
                SetWindowLongPtrW(
                    hwnd,
                    GWL_EXSTYLE,
                    GetWindowLongPtrW(hwnd, GWL_EXSTYLE) | WS_EX_TRANSPARENT as isize,
                );
            }
            update_pointer_owner(std::ptr::null_mut(), hwnd);
            if alpha == 0 || game as usize != GAME.load(Ordering::Acquire) {
                hide(hwnd);
            }
            return;
        }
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
        let interactive = mode != Some(Mode::Toast);
        if INTERACTIVE.swap(interactive, Ordering::AcqRel) != interactive {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let transparent = WS_EX_TRANSPARENT as isize;
            SetWindowLongPtrW(
                hwnd,
                GWL_EXSTYLE,
                if interactive { style & !transparent } else { style | transparent },
            );
        }
        let place = if aiming {
            [at.x, at.y, client.right, client.bottom]
        } else if interactive {
            CLIENT_HEIGHT.store(client.bottom, Ordering::Relaxed);
            let (w, h) = panel_size(client.right, client.bottom);
            [at.x + (client.right - w) / 2, at.y + (client.bottom - h) / 2, w, h]
        } else {
            let width = TOAST_WIDTH.min(client.right - 32);
            [at.x + (client.right - width) / 2, at.y + client.bottom - TOAST_HEIGHT - 18, width, TOAST_HEIGHT]
        };
        let moved = {
            let mut old = PLACED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            std::mem::replace(&mut *old, place) != place
        };
        let was_visible = VISIBLE.load(Ordering::Acquire);
        if moved || !was_visible || GAME.load(Ordering::Acquire) != game as usize {
            if SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                place[0],
                place[1],
                place[2],
                place[3],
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
        if moved || dirty || !was_visible || cursor_moved {
            InvalidateRect(hwnd, std::ptr::null(), 0);
        }
    }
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
    } else if w > WIDTH * 2 {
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
                    let switches =
                        MOTION.lock().unwrap_or_else(std::sync::PoisonError::into_inner).switches.clone();
                    draw(memory, frame, &switches);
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
unsafe fn paint(hwnd: HWND) {
    // SAFETY: 同步绘制各自拥有的 DC 和位图，并在返回前释放。
    unsafe {
        let mut ps: PAINTSTRUCT = std::mem::zeroed();
        let dc = BeginPaint(hwnd, &mut ps);
        let frame = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner).requested.clone();
        if let Some(frame) = frame {
            let [_, _, w, h] = *PLACED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let drawn = render_panel(dc, &frame, w, h);
            if drawn
                && let Some((x, y)) = *SOFTWARE_CURSOR.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
            {
                let cursor = LoadCursorW(std::ptr::null_mut(), IDC_ARROW);
                DrawIconEx(dc, x, y, cursor, 0, 0, 0, std::ptr::null_mut(), DI_NORMAL);
            }
            let mut display = DISPLAY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            display.record_paint(frame, drawn);
        }
        EndPaint(hwnd, &ps);
    }
}

impl Display {
    fn painted_revision(&self, selection: Option<usize>) -> Option<u64> {
        self.painted
            .as_ref()
            .filter(|frame| selection.is_none_or(|picked| frame.picked == picked))
            .map(|frame| frame.revision)
    }

    fn record_paint(&mut self, frame: Frame, drawn: bool) {
        if drawn && self.requested.as_ref() == Some(&frame) {
            self.painted = Some(frame);
        } else {
            self.painted = None;
            self.down = None;
            self.pointer = None;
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

unsafe fn signature(dc: HDC, area: RECT, large: bool) {
    const LEFT: [(i32, i32); 10] =
        [(0, 90), (14, 16), (30, 16), (48, 45), (68, 16), (80, 16), (64, 39), (48, 69), (26, 38), (17, 90)];
    const RIGHT: [(i32, i32); 7] = [(76, 21), (86, 12), (100, 90), (84, 90), (76, 48), (62, 66), (54, 57)];
    let width = area.right - area.left;
    let mark = width * 72 / 100;
    let x = area.left + (width - mark) / 2;
    let y = area.top + (width - mark) / 2;
    // SAFETY: 多边形坐标与剪裁区域由本次绘制持有，恢复 DC 后释放区域。
    unsafe {
        rounded(
            dc,
            area,
            if large { rgb(119, 89, 138) } else { rgb(72, 51, 93) },
            if large { rgb(45, 30, 64) } else { rgb(27, 20, 42) },
            if large { 22 } else { 8 },
        );
        for (points, stops) in [
            (&LEFT[..], [(251, 83, 166), (236, 156, 254), (101, 221, 255)]),
            (&RIGHT[..], [(213, 123, 255), (213, 123, 255), (92, 235, 255)]),
        ] {
            let mut points: Vec<_> = points
                .iter()
                .map(|&(px, py)| POINT { x: x + px * mark / 100, y: y + py * mark / 100 })
                .collect();
            LPtoDP(dc, points.as_mut_ptr(), points.len() as i32);
            let region = CreatePolygonRgn(points.as_ptr(), points.len() as i32, ALTERNATE);
            if region.is_null() {
                continue;
            }
            let saved = SaveDC(dc);
            if saved != 0 {
                ExtSelectClipRgn(dc, region, RGN_AND);
                for step in 0..mark {
                    let progress = step * 200 / mark;
                    let (a, b, amount) = if progress < 100 {
                        (stops[0], stops[1], progress)
                    } else {
                        (stops[1], stops[2], progress - 100)
                    };
                    let blend = |a, b| ((a * (100 - amount) + b * amount) / 100) as u8;
                    fill(
                        dc,
                        rect(x + step, y, x + step + 1, y + mark),
                        rgb(blend(a.0, b.0), blend(a.1, b.1), blend(a.2, b.2)),
                    );
                }
                RestoreDC(dc, saved);
            }
            DeleteObject(region);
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

unsafe fn draw(dc: HDC, frame: &Frame, switches: &[(String, u8)]) {
    // SAFETY: 同步绘制到窗口线程或测试持有的内存 DC，字体在本次绘制结束时释放。
    unsafe {
        SetBkMode(dc, TRANSPARENT as i32);
        let l = Layout::new(frame.height);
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
        let right = |f, s: &str, r, c| text(dc, f, s, r, c, sl | DT_RIGHT);
        let button = |s: &str, r, c| {
            rounded(dc, r, rgb(106, 91, 128), HI, 11);
            center(small, s, r, c);
        };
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
        fill(dc, rect(0, 0, WIDTH, l.height), BORDER);
        gradient(dc, rect(1, 3, WIDTH - 1, l.height - 1), BG, HI);
        gradient(dc, rect(0, 0, WIDTH, 4), PINK, CYAN);
        let y = l.head / 2 + 3;
        signature(dc, rect(32, y - 16, 65, y + 17), false);
        text(dc, large, "MandyMenu", rect(77, 5, 411, l.head), TEXT, sl);
        right(
            small,
            tr("Q / E 切页    ·    滚轮浏览", "Q / E tabs    ·    Wheel to scroll"),
            rect(411, 5, 942, l.head),
            MUTED,
        );
        button(tr("English", "简体中文"), l.header(false), LABEL);
        button(tr("F4 关闭", "F4 Close"), l.header(true), LABEL);
        for (next, key) in [(false, "Q"), (true, "E")] {
            let r = l.step(next);
            rounded(dc, r, LABEL, TEXT, 10);
            center(midbold, key, r, BG);
        }
        for (i, tab) in frame.tabs.iter().take(9).enumerate() {
            let area = l.tab(i);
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
            } else if i > 0 && frame.tab != Some(i - 1) {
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
                text(dc, large, "MandyMenu", rect(66, y, 1092, y + 54), TEXT, sl);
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
                    Control::Switch(on) => {
                        let color = if on { MINT } else { rgb(102, 89, 130) };
                        rounded(dc, rect(end - 48, y - 12, end, y + 12), color, color, 24);
                        let level = switches
                            .get(i)
                            .filter(|(label, _)| *label == row.name)
                            .map_or(if on { 248 } else { 0 }, |(_, v)| *v);
                        let knob = end - 45 + i32::from(level) * 24 / 248;
                        let c = if on { BG } else { TEXT };
                        rounded(dc, rect(knob, y - 9, knob + 18, y + 9), c, c, 18);
                        let waiting = on
                            && (!row.on
                                || !matches!(row.value.as_str(), "开启" | "On" | "Applied" | "已应用"));
                        status(
                            &row.value,
                            rect(left, top, end - 61, bottom),
                            if waiting {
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
        if frame.editor.is_some() || frame.picker.is_some() {
            let saved = SaveDC(dc);
            let shade = CreateCompatibleDC(dc);
            let px = CreateCompatibleBitmap(dc, 1, 1);
            if !shade.is_null() && !px.is_null() {
                let old = SelectObject(shade, px);
                fill(shade, rect(0, 0, 1, 1), BG);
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
            let y = l.height / 2;
            let dialog = if frame.catalog.is_some() && frame.editor.is_none() {
                catalog::picker_bounds(frame.picker.as_ref().map_or(0, |(_, labels)| labels.len()))
            } else {
                rect(345, y - 143, 835, y + 144)
            };
            fill(dc, dialog, BORDER);
            gradient(dc, rect(dialog.left + 1, dialog.top + 2, dialog.right - 1, dialog.bottom - 1), BG, HI);
            gradient(dc, rect(dialog.left, dialog.top, dialog.right, dialog.top + 4), PINK, CYAN);
            let action = |name: &str, r: RECT, focus: bool, enabled: bool| {
                if focus && enabled {
                    gradient(dc, r, PINK, CYAN);
                    center(midbold, name, r, BG);
                } else {
                    rounded(dc, r, BORDER, HI, 9);
                    center(small, name, r, if enabled { TEXT } else { MUTED });
                }
            };
            if let Some(e) = &frame.editor {
                text(dc, bold, &e.title, rect(372, y - 126, 808, y - 92), TEXT, sl);
                text(dc, small, &e.previous, rect(372, y - 89, 808, y - 62), LABEL, sl);
                let draft = l.binding_draft();
                rounded(dc, draft, if e.draft_active { CYAN } else { BORDER }, BG, 10);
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
            } else if let Some((pos, values)) = &frame.picker
                && frame.catalog.is_some()
            {
                text(
                    dc,
                    bold,
                    tr("载具类别", "Vehicle class"),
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
        for f in fonts {
            if !f.is_null() {
                DeleteObject(f);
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
    if frame.mode == Mode::Toast || frame.sight.is_some() {
        dimensions(frame)
    } else {
        panel_size(4096, frame.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn v1_controls_use_drawn_bounds_and_block_background() {
        for h in [720, 900, 1080, 1440] {
            let l = Layout::new(h);
            let mut frame = Frame {
                height: h,
                tabs: vec!["载具".into(); 9],
                tab: Some(2),
                rows: vec![Row { name: "测试".into(), value: "".into(), enabled: true, on: false }; 2],
                row_keys: vec![Some("F3".into()), None],
                controls: vec![Control::Run, Control::Value(0, 3)],
                shortcut: Some((11, None)),
                ..Frame::default()
            };
            let at = |f: &Frame, r: RECT| target(f, (r.left + r.right) / 2, (r.top + r.bottom) / 2);
            assert_eq!(at(&frame, l.header(true)), Some(Target::Close));
            assert_eq!(at(&frame, l.tab(2)), Some(Target::Tab(2)));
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
            assert_eq!(at(&frame, l.tab(2)), None);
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
        // SAFETY: 测试创建、使用和释放离屏绘图目标，DIB 指针在位图释放前有效。
        unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            assert!(!dc.is_null());
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = WIDTH;
            info.bmiHeader.biHeight = -HEIGHT;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            let mut address = std::ptr::null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut address, std::ptr::null_mut(), 0);
            assert!(!bitmap.is_null() && !address.is_null());
            let old = SelectObject(dc, bitmap);
            draw(dc, frame, &[]);
            GdiFlush();
            assert_eq!(GetPixel(dc, 0, 1), PINK);
            assert_eq!(GetPixel(dc, WIDTH - 1, 1), CYAN);
            if let Some(folder) = folder {
                let len = (WIDTH * HEIGHT * 4) as usize;
                let mut file = Vec::with_capacity(len + 54);
                file.extend(b"BM");
                file.extend(((54 + len) as u32).to_le_bytes());
                file.extend([0u8; 4]);
                file.extend(54u32.to_le_bytes());
                file.extend(40u32.to_le_bytes());
                file.extend(WIDTH.to_le_bytes());
                file.extend((-HEIGHT).to_le_bytes());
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
}
