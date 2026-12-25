//! 外观预览画面的无焦点 Direct2D 鼠标输入区与右侧浮空一键机位胶囊。
//! 支持左键或右键 360° 环绕拖拽、滚轮缩放以及一键切换正面/45°/侧面/背面/全身/半身/特写/重置机位。
use std::sync::{Mutex, atomic::{AtomicUsize, Ordering}};
use windows_sys::Win32::Foundation::{HWND, HINSTANCE, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetCapture, ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::menu_d2d::{
    self, ALIGN_CENTER, CHAMFER_TL_BR, DrawList, FONT_MEDIUM_BOLD, FONT_MONO_SMALL, FONT_SMALL,
    FONT_TINY, MenuRenderParams, THEME_VICE, THEME_VISOR, ThemePalette, argb, with_alpha,
};

const WM_MOUSE_LEAVE: u32 = 0x02A3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CameraPreset {
    Yaw(i32),          // centidegrees: 0, 4500, 9000, 18000
    Framing(i32, i32), // (height_mm, zoom_mm)
    Reset,
}

static HANDLE: AtomicUsize = AtomicUsize::new(0);

#[derive(Default)]
struct Input {
    last: Option<(i32, i32)>,
    drag_button: u8, // 1 = left, 2 = right
    delta: [i32; 3],
    preset: Option<CameraPreset>,
    active_yaw: i32,
    active_zoom_idx: u8, // 0=全身, 1=半身, 2=特写
    hover_btn: Option<usize>,
    theme: u8,
    hud_subtheme: u8,
    english: bool,
    width: i32,
    height: i32,
    screen_x: i32,
    screen_y: i32,
    dirty: bool,
}

static INPUT: Mutex<Input> = Mutex::new(Input {
    last: None,
    drag_button: 0,
    delta: [0; 3],
    preset: None,
    active_yaw: 0,
    active_zoom_idx: 0,
    hover_btn: None,
    theme: menu_d2d::THEME_VISOR,
    hud_subtheme: 0,
    english: false,
    width: 0,
    height: 0,
    screen_x: 0,
    screen_y: 0,
    dirty: false,
});

pub(crate) fn take_delta() -> [i32; 3] {
    std::mem::take(&mut INPUT.lock().unwrap_or_else(std::sync::PoisonError::into_inner).delta)
}

pub(crate) fn take_preset() -> Option<CameraPreset> {
    INPUT.lock().unwrap_or_else(std::sync::PoisonError::into_inner).preset.take()
}

pub(super) fn pointer_target() -> Option<HWND> {
    let hwnd = HANDLE.load(Ordering::Acquire) as HWND;
    if hwnd.is_null() { return None; }
    let mut cursor = POINT::default();
    // SAFETY: 查询当前鼠标下方的可见窗口。
    unsafe { (IsWindowVisible(hwnd) != 0 && GetCursorPos(&mut cursor) != 0 && WindowFromPoint(cursor) == hwnd).then_some(hwnd) }
}

const BTN_COUNT: usize = 8;

fn dock_scale(w: i32, h: i32) -> f32 {
    ((h as f32 / 1080.0).min(w as f32 / 960.0)).clamp(0.85, 2.2)
}

fn dock_bounds(w: i32, h: i32) -> RECT {
    let s = dock_scale(w, h);
    let dw = (94.0 * s).round() as i32;
    let dh = (324.0 * s).round() as i32;
    let margin = if w > h * 2 { (w as f32 * 0.16).round() as i32 } else { (18.0 * s).round() as i32 };
    let right = (w - margin).max(dw + 8);
    let left = (right - dw).max(8);
    let top = ((h - dh) / 2).max(12);
    RECT { left, top, right, bottom: top + dh }
}

fn dock_button_rect(dock: RECT, index: usize, s: f32) -> RECT {
    let pad = (8.0 * s).round() as i32;
    let bh = (28.0 * s).round() as i32;
    let gap = (5.0 * s).round() as i32;
    let sep = (9.0 * s).round() as i32;
    let header_h = (28.0 * s).round() as i32;
    let mut y = dock.top + header_h + pad;
    for i in 0..index {
        y += bh + gap;
        if i == 3 || i == 6 {
            y += sep;
        }
    }
    RECT { left: dock.left + pad, top: y, right: dock.right - pad, bottom: y + bh }
}

fn hit_dock_button(w: i32, h: i32, x: i32, y: i32) -> Option<usize> {
    if w < 180 || h < 360 { return None; }
    let s = dock_scale(w, h);
    let dock = dock_bounds(w, h);
    if x < dock.left || x > dock.right || y < dock.top || y > dock.bottom {
        return None;
    }
    (0..BTN_COUNT).find(|&i| {
        let r = dock_button_rect(dock, i, s);
        x >= r.left && x < r.right && y >= r.top && y < r.bottom
    })
}

fn button_preset(index: usize) -> CameraPreset {
    match index {
        0 => CameraPreset::Yaw(0),
        1 => CameraPreset::Yaw(4500),
        2 => CameraPreset::Yaw(9000),
        3 => CameraPreset::Yaw(18000),
        4 => CameraPreset::Framing(0, 0),
        5 => CameraPreset::Framing(240, -750),
        6 => CameraPreset::Framing(560, -1280),
        _ => CameraPreset::Reset,
    }
}

fn paint_dock(hwnd: HWND) {
    let (w, h, sx, sy, theme, hud_sub, english, hover, active_yaw, active_zoom) = {
        let mut inp = INPUT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        inp.dirty = false;
        (
            inp.width, inp.height, inp.screen_x, inp.screen_y,
            inp.theme, inp.hud_subtheme, inp.english, inp.hover_btn,
            inp.active_yaw, inp.active_zoom_idx,
        )
    };
    if w < 120 || h < 200 { return; }
    let pal = ThemePalette::for_theme(theme, hud_sub);
    let s = dock_scale(w, h);
    let dock = dock_bounds(w, h);
    let mut dl = DrawList::new();

    // 1. 右侧浮空一键机位胶囊
    if w >= 180 && h >= 360 {
        if pal.theme == THEME_VISOR {
            dl.fill_chamfer(dock, 10.0 * s, CHAMFER_TL_BR, pal.panel_bg, 0);
            dl.stroke_chamfer(dock, 10.0 * s, CHAMFER_TL_BR, pal.border_panel, 1.0);
        } else {
            dl.box_shape(dock, pal.radius_panel * s, pal.panel_bg, pal.border_panel);
            if pal.theme == THEME_VICE {
                dl.fill_grad_h(
                    RECT { left: dock.left, top: dock.top, right: dock.right, bottom: dock.top + (2.0 * s).round().max(2.0) as i32 },
                    0.0, argb(255, 255, 94, 168), argb(255, 255, 173, 98), argb(255, 92, 225, 255),
                );
            }
        }
        let header = RECT { left: dock.left + 6, top: dock.top + 4, right: dock.right - 6, bottom: dock.top + (28.0 * s).round() as i32 };
        let title = if pal.theme == THEME_VISOR {
            if english { "CAM // POS" } else { "CAM // 机位" }
        } else if english { "Camera" } else { "预览机位" };
        dl.text(
            if pal.theme == THEME_VISOR { FONT_MONO_SMALL } else { FONT_TINY },
            title,
            header,
            if pal.theme == THEME_VISOR { pal.accent } else { pal.ink3 },
            ALIGN_CENTER,
        );
        dl.line(
            (dock.left + 8) as f32, header.bottom as f32,
            (dock.right - 8) as f32, header.bottom as f32,
            pal.border_subtle, 1.0,
        );

        let labels: [(&str, &str); BTN_COUNT] = [
            ("正面", "Front"),
            ("45° 侧前", "45°"),
            ("侧面", "Side"),
            ("背面", "Back"),
            ("全身", "Full"),
            ("半身", "Upper"),
            ("特写", "Close"),
            ("重置视角", "Reset"),
        ];
        for (i, (zh, en)) in labels.into_iter().enumerate() {
            let r = dock_button_rect(dock, i, s);
            let active = match i {
                0 => active_yaw == 0,
                1 => active_yaw == 4500,
                2 => active_yaw == 9000,
                3 => active_yaw == 18000,
                4 => active_zoom == 0,
                5 => active_zoom == 1,
                6 => active_zoom == 2,
                _ => false,
            };
            let hovered = hover == Some(i);
            let (bg, edge, ink) = if active {
                (pal.sel_a, pal.border_focus, pal.sel_ink)
            } else if hovered {
                (pal.card_hover, pal.border_hover, pal.ink)
            } else {
                (pal.card_bg, with_alpha(pal.border_subtle, 90), pal.ink2)
            };
            dl.box_shape(r, pal.radius_ctrl * s, bg, edge);
            dl.text(
                if active { FONT_MEDIUM_BOLD } else { FONT_SMALL },
                if english { en } else { zh },
                r,
                ink,
                ALIGN_CENTER,
            );
            if i == 3 || i == 6 {
                let sy_line = (r.bottom + (5.0 * s).round() as i32) as f32;
                dl.line((dock.left + 10) as f32, sy_line, (dock.right - 10) as f32, sy_line, pal.border_subtle, 1.0);
            }
        }
    }

    // 2. 底部轻量操作提示条
    if w >= 360 && h >= 280 {
        let pill_w = ((390.0 * s).round() as i32).min(w - 32);
        let pill_h = (28.0 * s).round() as i32;
        let left = (w - pill_w) / 2;
        let top = h - pill_h - (14.0 * s).round() as i32;
        let pill = RECT { left, top, right: left + pill_w, bottom: top + pill_h };
        dl.box_shape(pill, pal.radius_ctrl * s, with_alpha(pal.panel_bg, 215), pal.border_subtle);
        let hint = if english {
            "L/R Drag: Orbit 360°  ·  Wheel: Zoom  ·  Right Dock: Presets"
        } else {
            "左/右键拖拽 360° 环绕  ·  滚轮缩放  ·  右侧机位一键切换"
        };
        dl.text(
            if pal.theme == THEME_VISOR { FONT_MONO_SMALL } else { FONT_TINY },
            hint,
            pill,
            pal.ink2,
            ALIGN_CENTER,
        );
    }

    let params = MenuRenderParams {
        screen_x: sx,
        screen_y: sy,
        canvas_w: w,
        canvas_h: h,
        logical_w: w as f32,
        logical_h: h as f32,
        pad_x: 0.0,
        pad_y: 0.0,
        theme: pal.theme,
        hud_subtheme: pal.hud_subtheme,
        anim_closing: 0,
        is_docked: 0,
        is_plain: 1,
        has_cursor: 0,
        drag_catch_alpha: 1,
        pad0: 0,
        anim_t: 1.0,
        cursor_x: 0.0,
        cursor_y: 0.0,
        accent_argb: pal.accent,
        accent2_argb: pal.accent2,
        icons_a8: std::ptr::null(),
        icons_len: 0,
    };
    let _ = dl.present(hwnd, &params);
}

pub(super) struct Window { hwnd: HWND, place: Option<[i32; 4]>, style_key: (u8, u8, bool) }
impl Window {
    pub(super) fn create(instance: HINSTANCE) -> Option<Self> {
        let class: Vec<u16> = "CyberMenuWardrobeScene\0".encode_utf16().collect();
        // SAFETY: 当前 UI 线程拥有窗口；类名在同步调用期间有效。
        unsafe {
            let wc = WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: instance,
                hCursor: LoadCursorW(std::ptr::null_mut(), IDC_SIZEALL),
                lpszClassName: class.as_ptr(),
                ..std::mem::zeroed()
            };
            if RegisterClassW(&wc) == 0 && windows_sys::Win32::Foundation::GetLastError() != 1410 {
                return None;
            }
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
                class.as_ptr(),
                class.as_ptr(),
                WS_POPUP,
                0, 0, 1, 1,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
            if hwnd.is_null() { return None; }
            HANDLE.store(hwnd as usize, Ordering::Release);
            Some(Self { hwnd, place: None, style_key: (255, 255, false) })
        }
    }

    pub(super) fn tick(&mut self, game: Option<HWND>, panel: [i32; 4], theme: u8, hud_subtheme: u8, english: bool) {
        let place = game.and_then(|game| {
            let mut bounds = RECT::default();
            let mut at = POINT::default();
            // SAFETY: 读取游戏客户区，预览输入区只覆盖左侧菜单右边的游戏画面。
            unsafe { if GetClientRect(game, &mut bounds) == 0 || ClientToScreen(game, &mut at) == 0 { return None; } }
            let left = (panel[0] + panel[2]).max(at.x);
            let width = at.x + bounds.right - left;
            (width > 0 && bounds.bottom > 0).then_some([left, at.y, width, bounds.bottom])
        });
        let style = (theme, hud_subtheme, english);
        let dirty_hover = INPUT.lock().unwrap_or_else(std::sync::PoisonError::into_inner).dirty;
        if place == self.place && style == self.style_key && !dirty_hover {
            return;
        }
        let was_some = self.place.is_some();
        self.place = place;
        self.style_key = style;
        // SAFETY: 窗口在本 UI 线程创建，始终保持游戏窗口焦点。
        unsafe {
            if let Some([x, y, w, h]) = place {
                {
                    let mut inp = INPUT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    inp.screen_x = x;
                    inp.screen_y = y;
                    inp.width = w;
                    inp.height = h;
                    inp.theme = theme;
                    inp.hud_subtheme = hud_subtheme;
                    inp.english = english;
                    if !was_some {
                        inp.active_yaw = 0;
                        inp.active_zoom_idx = 0;
                        inp.hover_btn = None;
                    }
                }
                paint_dock(self.hwnd);
                SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            } else {
                ShowWindow(self.hwnd, SW_HIDE);
                if GetCapture() == self.hwnd { ReleaseCapture(); }
                let mut inp = INPUT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                *inp = Input { theme, hud_subtheme, english, ..Input::default() };
            }
        }
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: 只处理当前窗口的输入消息。
    unsafe {
        match msg {
            WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
            WM_ERASEBKGND => return 1,
            WM_LBUTTONDOWN | WM_RBUTTONDOWN if super::capture_active() => {
                let x = lp as i16 as i32;
                let y = (lp >> 16) as i16 as i32;
                let mut inp = INPUT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                if msg == WM_LBUTTONDOWN
                    && let Some(idx) = hit_dock_button(inp.width, inp.height, x, y)
                {
                    let preset = button_preset(idx);
                    inp.preset = Some(preset);
                    match preset {
                        CameraPreset::Yaw(yaw) => inp.active_yaw = yaw,
                        CameraPreset::Framing(_, _) => inp.active_zoom_idx = (idx - 4) as u8,
                        CameraPreset::Reset => {
                            inp.active_yaw = 0;
                            inp.active_zoom_idx = 0;
                        }
                    }
                    inp.dirty = true;
                    drop(inp);
                    paint_dock(hwnd);
                    return 0;
                }
                inp.last = Some((x, y));
                inp.drag_button = if msg == WM_LBUTTONDOWN { 1 } else { 2 };
                drop(inp);
                SetCapture(hwnd);
            }
            WM_MOUSEMOVE => {
                let x = lp as i16 as i32;
                let y = (lp >> 16) as i16 as i32;
                let mut repaint = false;
                {
                    let mut inp = INPUT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    if let Some((lx, ly)) = inp.last {
                        inp.delta[0] = inp.delta[0].saturating_add((x - lx).clamp(-400, 400));
                        inp.delta[1] = inp.delta[1].saturating_add((y - ly).clamp(-400, 400));
                        inp.last = Some((x, y));
                        inp.active_yaw = -1;
                    } else {
                        let next_hover = hit_dock_button(inp.width, inp.height, x, y);
                        if inp.hover_btn != next_hover {
                            inp.hover_btn = next_hover;
                            inp.dirty = true;
                            repaint = true;
                        }
                        let mut tracking = TRACKMOUSEEVENT {
                            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd,
                            dwHoverTime: 0,
                        };
                        TrackMouseEvent(&mut tracking);
                    }
                }
                if repaint { paint_dock(hwnd); }
            }
            WM_MOUSE_LEAVE => {
                let mut repaint = false;
                {
                    let mut inp = INPUT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    if inp.hover_btn.take().is_some() {
                        inp.dirty = true;
                        repaint = true;
                    }
                }
                if repaint { paint_dock(hwnd); }
            }
            WM_MOUSEWHEEL if super::capture_active() => {
                let mut inp = INPUT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                inp.delta[2] = inp.delta[2].saturating_add((wp >> 16) as i16 as i32);
            }
            WM_LBUTTONUP | WM_RBUTTONUP | WM_CANCELMODE | WM_CAPTURECHANGED => {
                let mut inp = INPUT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                let should_release = match msg {
                    WM_LBUTTONUP => inp.drag_button == 1,
                    WM_RBUTTONUP => inp.drag_button == 2,
                    _ => true,
                };
                if should_release {
                    inp.last = None;
                    inp.drag_button = 0;
                    drop(inp);
                    if msg != WM_CAPTURECHANGED && GetCapture() == hwnd { ReleaseCapture(); }
                }
            }
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
        0
    }
}
