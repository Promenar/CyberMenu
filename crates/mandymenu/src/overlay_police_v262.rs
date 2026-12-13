//! NPC 警援监控由菜单窗口线程绘制，独立于菜单的可见性与输入状态。
use std::ptr::{null, null_mut};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::{fill, foreground_game, rect, rgb, text};

const WIDTH: i32 = 288;
const HEIGHT: i32 = 64;
const INSET: i32 = 8;
const ALPHA: u8 = 237;
const FADE: Duration = Duration::from_millis(150);
const BACKGROUND: u32 = rgb(25, 19, 38);
const BORDER: u32 = rgb(75, 58, 91);
const TITLE: u32 = rgb(232, 226, 244);
const LABEL: u32 = rgb(198, 190, 218);
const MUTED: u32 = rgb(173, 163, 196);
const CYAN: u32 = rgb(92, 235, 255);
const AMBER: u32 = rgb(255, 184, 92);
const CASUALTY: u32 = rgb(255, 168, 186);
const LIGHTBAR_HEIGHT: i32 = 11;
const LIGHTBAR_CYCLE_MS: u32 = 1_360;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Lamp {
    red: u8,
    blue: u8,
    shift: i32,
}

impl Lamp {
    const OFF: Self = Self { red: 0, blue: 0, shift: 0 };
    const STEADY: Self = Self { red: 100, blue: 100, shift: 0 };

    fn sample(elapsed: Duration) -> Self {
        let phase = (elapsed.as_millis() % u128::from(LIGHTBAR_CYCLE_MS)) as u32;
        let side = phase % (LIGHTBAR_CYCLE_MS / 2);
        let pulse = |start| match side.checked_sub(start).unwrap_or(u32::MAX) {
            elapsed @ 0..=23 => (elapsed * 255 / 24) as u8,
            24..=66 => 255,
            elapsed @ 67..=91 => ((92 - elapsed) * 255 / 26) as u8,
            _ => 0,
        };
        let level = pulse(28).max(pulse(150));
        if level == 0 {
            return Self::OFF;
        }
        let shift = ((side * 29 / 260) as i32 - 12) / 2 * 2;
        if phase < LIGHTBAR_CYCLE_MS / 2 {
            Self { red: level, blue: 0, shift }
        } else {
            Self { red: 0, blue: level, shift: -shift }
        }
    }
}

fn lamp_color(base: [u8; 3], beam: [u8; 3], core: u32, intensity: u32) -> u32 {
    let mix = |a: u8, b: u8| {
        let bright = (u32::from(b) * (255 - core) + core * 255) / 255;
        ((u32::from(a) * (255 - intensity) + bright * intensity) / 255) as u8
    };
    rgb(mix(base[0], beam[0]), mix(base[1], beam[1]), mix(base[2], beam[2]))
}

unsafe fn draw_lamp(dc: HDC, lamp: Lamp) {
    // SAFETY: 调用方持有警援监控的绘制 DC。
    unsafe {
        fill(dc, rect(7, 0, WIDTH - 7, LIGHTBAR_HEIGHT), rgb(133, 111, 141));
        fill(dc, rect(8, 1, WIDTH - 8, LIGHTBAR_HEIGHT - 1), rgb(16, 13, 25));
        for (left, center, level, base, beam) in [
            (9, 76, lamp.red, [58, 20, 37], [255, 29, 77]),
            (WIDTH / 2 + 3, WIDTH - 76, lamp.blue, [24, 43, 82], [36, 142, 255]),
        ] {
            fill(dc, rect(left, 2, left + 132, 9), rgb(base[0], base[1], base[2]));
            if level == 0 { continue; }
            for x in (left..left + 132).step_by(4) {
                let distance = (x + 2 - center - lamp.shift).unsigned_abs();
                let intensity = 64_u32.saturating_sub(distance) * u32::from(level) / 64;
                let core = 17_u32.saturating_sub(distance) * 255 / 17;
                let edge = (x + 4).min(left + 132);
                fill(dc, rect(x, 2, edge, 9), lamp_color(base, beam, core, intensity));
                fill(dc, rect(x, 9, edge, 13), lamp_color([34, 23, 45], beam, 0, intensity / 4));
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PoliceHud {
    pub tier: u8,
    pub live: bool,
    pub phase: PoliceHudPhase,
    pub dispatched: u8,
    pub arrived: u8,
    pub fighting: u8,
    pub dead: u8,
    pub patrol: u8,
    pub armored: u8,
    pub air: u8,
    pub departure: Option<(u16, u16)>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum PoliceHudPhase {
    #[default]
    Requesting,
    EnRoute,
    Arrived,
    Engaging,
    Reinforcing,
    Stale,
    Unavailable,
    Rappelling,
    Departing,
    DeparturePending,
}

static REQUESTED: Mutex<Option<View>> = Mutex::new(None);

pub(crate) fn publish_police_hud(frame: Option<PoliceHud>, english: bool) {
    *REQUESTED.lock().unwrap_or_else(PoisonError::into_inner) =
        frame.map(|hud| View { hud, english });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Placement {
    x: i32,
    y: i32,
}

fn placement(x: i32, y: i32, w: i32, h: i32) -> Option<Placement> {
    (w >= WIDTH + INSET * 2 && h >= HEIGHT + INSET * 2)
        .then_some(Placement { x: x + INSET, y: y + INSET })
}

fn counts(hud: PoliceHud) -> [Option<u8>; 7] {
    [
        Some(hud.dispatched),
        hud.live.then_some(hud.arrived),
        hud.live.then_some(hud.fighting),
        Some(hud.dead),
        Some(hud.patrol),
        Some(hud.armored),
        Some(hud.air),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct View {
    hud: PoliceHud,
    english: bool,
}

impl View {
    fn status(self) -> (&'static str, u32) {
        use PoliceHudPhase::*;
        let (chinese, english, color) = match self.hud.phase {
            Requesting if self.hud.live && self.hud.dispatched != 0 => {
                ("暂无警员接战", "No officers engaging", AMBER)
            }
            Requesting => ("等待派遣", "Awaiting dispatch", AMBER),
            EnRoute => ("警力赶赴中", "Police en route", CYAN),
            Arrived => ("警力已到场", "Police on scene", CYAN),
            Engaging => ("接战中", "Engaging", CYAN),
            Reinforcing if self.hud.live && self.hud.fighting > 0 => ("接战 · 增援中", "Engaging · Backup", AMBER),
            Reinforcing => ("申请增援", "Calling backup", AMBER),
            Stale => ("警情进行中", "Incident active", AMBER),
            Unavailable => ("增援待确认", "Backup unconfirmed", AMBER),
            Rappelling => ("空勤索降中", "Rappelling", CYAN),
            Departing => ("撤离中", "Departing", AMBER),
            DeparturePending => ("撤离待确认", "Departure incomplete", AMBER),
        };
        (if self.english { english } else { chinese }, color)
    }

    fn labels(self) -> [&'static str; 7] {
        if self.english {
            ["Sent", "Arrived", "In fight", "KIA", "Patrol", "Armored", "Air SWAT"]
        } else {
            ["已派", "到场", "接战", "阵亡", "常规", "装甲特警", "空勤特警"]
        }
    }

    fn columns(self) -> impl Iterator<Item = (RECT, RECT)> {
        (0..7).map(move |index| {
            let (col, columns, top) = if index < 4 { (index, 4, 25) } else { (index - 4, 3, 43) };
            let left = 9 + col * 270 / columns;
            let right = 9 + (col + 1) * 270 / columns;
            let offsets = if self.english {
                [31, 44, 44, 25, 39, 57, 60]
            } else {
                [29, 29, 29, 29, 29, 53, 53]
            };
            let number = left + offsets[index as usize];
            (rect(left, top, number, top + 18), rect(number, top, right, top + 18))
        })
    }
}

fn font(weight: i32) -> HFONT {
    let face: Vec<u16> = "Microsoft YaHei UI\0".encode_utf16().collect();
    // SAFETY: 字体名称由本函数持有且以 NUL 结尾。
    unsafe {
        CreateFontW(
            -12,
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
    }
}

unsafe fn draw(dc: HDC, view: View, lamp: Lamp) {
    let sl = DT_SINGLELINE | DT_VCENTER;
    // SAFETY: 字体与 DC 均由当前线程持有，text 在每次绘制后恢复选入的字体。
    unsafe {
        let (body, bold) = (font(400), font(700));
        fill(dc, rect(0, 0, WIDTH, HEIGHT), BORDER);
        fill(dc, rect(1, 1, WIDTH - 1, HEIGHT - 1), BACKGROUND);
        draw_lamp(dc, lamp);
        SetBkMode(dc, TRANSPARENT as i32);
        let stars = if view.english { 52 } else { 41 };
        text(
            dc,
            bold,
            if view.english { "Police" } else { "警援" },
            rect(9, 11, stars, 25),
            TITLE,
            sl,
        );
        for index in 0..5u8 {
            let left = stars + i32::from(index) * 13;
            let lit = index < view.hud.tier;
            let (star, color) = if lit { ("★", CYAN) } else { ("☆", MUTED) };
            text(dc, body, star, rect(left, 11, left + 13, 25), color, sl | DT_CENTER);
        }
        let (status, color) = view.status();
        text(dc, bold, status, rect(125, 11, 279, 25), color, sl | DT_RIGHT);
        let labels = view.labels();
        let values = counts(view.hud);
        for (index, (label_area, value_area)) in view.columns().enumerate() {
            if index >= 4 && view.hud.departure.is_some() { break; }
            text(dc, body, labels[index], label_area, if index < 4 { LABEL } else { MUTED }, sl);
            let value = values[index];
            let color = match (index, value) {
                (_, None | Some(0)) => MUTED,
                (3, _) => CASUALTY,
                _ => CYAN,
            };
            let value = value.map_or_else(|| "—".to_owned(), |n| n.to_string());
            text(dc, bold, &value, value_area, color, sl);
        }
        if let Some((departed, total)) = view.hud.departure {
            let report = if view.english { format!("Departed {departed} / {total}") }
                else { format!("已离场 {departed} / {total} 人") };
            text(dc, bold, &report, rect(9, 43, WIDTH - 9, 61), CYAN, sl);
        }
        DeleteObject(body);
        DeleteObject(bold);
    }
}

#[derive(Clone, Copy)]
struct Fade {
    start: Instant,
    from: u8,
    target: u8,
}

impl Fade {
    fn alpha(self, now: Instant) -> u8 {
        let ms = now.saturating_duration_since(self.start).min(FADE).as_millis();
        let step = (u128::from(ALPHA) * ms / FADE.as_millis()) as u8;
        if self.from < self.target {
            self.from.saturating_add(step).min(self.target)
        } else {
            self.from.saturating_sub(step).max(self.target)
        }
    }
}

fn animations_enabled() -> bool {
    let mut enabled = 0i32;
    // SAFETY: SPI_GETCLIENTAREAANIMATION 写入一个本地 BOOL。
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            std::ptr::from_mut(&mut enabled).cast(),
            0,
        )
    };
    read != 0 && enabled != 0
}

#[repr(C)]
struct HdrFrame {
    game_window: usize,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    red: f32,
    blue: f32,
    red_x: f32,
    blue_x: f32,
    opacity: f32,
}
const _: () = assert!(std::mem::size_of::<HdrFrame>() == 48);

unsafe extern "C" {
    fn mandy_police_hdr_present(frame: *const HdrFrame) -> i32;
    fn mandy_police_hdr_hide();
    fn mandy_police_hdr_shutdown();
}

pub(super) struct Window {
    hwnd: HWND,
    game: HWND,
    painted: Option<(Placement, View, u8, Lamp)>,
    light_since: Option<(Instant, bool)>,
    fade: Option<Fade>,
}

impl Window {
    pub(super) unsafe fn create(instance: HINSTANCE) -> Option<Self> {
        let name: Vec<u16> = "MandyMenuPoliceHudV262\0".encode_utf16().collect();
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            lpszClassName: name.as_ptr(),
            ..Default::default()
        };
        // SAFETY: 名称缓冲区在注册和创建时有效，窗口由当前线程持有。
        unsafe {
            if RegisterClassW(&class) == 0 {
                return None;
            }
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE
                    | WS_EX_TRANSPARENT,
                name.as_ptr(),
                null(),
                WS_POPUP,
                0,
                0,
                WIDTH,
                HEIGHT,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            (!hwnd.is_null()).then_some(Self { hwnd, game: null_mut(), painted: None, light_since: None, fade: None })
        }
    }

    pub(super) fn tick(&mut self, menu_raised: bool) {
        let view = *REQUESTED.lock().unwrap_or_else(PoisonError::into_inner);
        if view.is_none() && self.painted.is_none() && self.fade.is_none() {
            return;
        }
        let game = foreground_game().filter(|&game| game != self.hwnd);
        self.game = game.unwrap_or(null_mut());
        let position = game.and_then(|game| {
            let mut client = RECT::default();
            let mut origin = POINT::default();
            // SAFETY: Win32 在同步调用中写入当前线程的坐标缓冲区。
            unsafe {
                if GetClientRect(game, &mut client) == 0
                    || ClientToScreen(game, &mut origin) == 0
                    || foreground_game() != Some(game)
                {
                    return None;
                }
            }
            placement(origin.x, origin.y, client.right, client.bottom)
        });
        self.update(position, view, Instant::now(), menu_raised);
    }

    fn update(
        &mut self,
        position: Option<Placement>,
        view: Option<View>,
        now: Instant,
        menu_raised: bool,
    ) {
        let Some(position) = position else {
            self.hide();
            return;
        };
        let Some(alpha) = self.animate(view.is_some(), now, animations_enabled) else {
            return;
        };
        let lamp = if view.is_some() {
            let (start, motion) = *self.light_since.get_or_insert_with(|| (now, animations_enabled()));
            if motion { Lamp::sample(now.saturating_duration_since(start)) } else { Lamp::STEADY }
        } else {
            self.light_since = None;
            Lamp::OFF
        };
        let Some(view) = view.or(self.painted.map(|(_, previous, _, _)| previous)) else {
            return;
        };
        let painted = (position, view, alpha, lamp);
        if self.painted == Some(painted) {
            if menu_raised {
                self.raise();
            }
            self.refresh_hdr(position, alpha, lamp);
            return;
        }
        // SAFETY: 当前线程拥有窗口，同步提交内存位图后释放 GDI 对象。
        unsafe {
            if !paint(self.hwnd, position, view, alpha, lamp) {
                self.hide();
                return;
            }
        }
        if self.painted.is_none() || menu_raised {
            self.raise();
        }
        self.painted = Some(painted);
        self.refresh_hdr(position, alpha, lamp);
    }

    fn refresh_hdr(&self, position: Placement, alpha: u8, lamp: Lamp) {
        if !self.game.is_null() {
            let width = WIDTH - 14;
            let frame = HdrFrame {
                game_window: self.game as usize,
                x: position.x + 7,
                y: position.y,
                width: width as u32,
                height: LIGHTBAR_HEIGHT as u32,
                red: f32::from(lamp.red) / 255.0,
                blue: f32::from(lamp.blue) / 255.0,
                red_x: (69 + lamp.shift) as f32 / width as f32,
                blue_x: (WIDTH - 83 + lamp.shift) as f32 / width as f32,
                opacity: f32::from(alpha) / 255.0,
            };
            // SAFETY: 只有 HUD 窗口线程提交。原生端同步复制帧参数，并核对显示输出和焦点。
            unsafe { mandy_police_hdr_present(&raw const frame) };
        }
    }

    fn animate(
        &mut self,
        showing: bool,
        now: Instant,
        enabled: impl FnOnce() -> bool,
    ) -> Option<u8> {
        let target = if showing { ALPHA } else { 0 };
        let prior = self.painted.map_or(0, |(_, _, alpha, _)| alpha);
        let (previous_target, from) =
            self.fade.map_or((prior, prior), |fade| (fade.target, fade.alpha(now)));
        if target != previous_target {
            self.fade = (from != target && enabled()).then_some(Fade { start: now, from, target });
        }
        let alpha = self.fade.map_or(target, |fade| fade.alpha(now));
        if alpha == target {
            self.fade = None;
            if alpha == 0 {
                self.hide();
            }
        }
        (alpha != 0).then_some(alpha)
    }

    fn raise(&self) {
        // SAFETY: 只在首次显示或菜单抬升后调整自己的窗口层级，始终不激活。
        unsafe {
            SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }

    fn hide(&mut self) {
        if self.painted.take().is_some() {
            // SAFETY: 当前线程隐藏自己创建的窗口。
            unsafe {
                mandy_police_hdr_hide();
                ShowWindow(self.hwnd, SW_HIDE);
            }
        }
        self.fade = None;
        self.light_since = None;
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: Window 只能由拥有 HWND 的线程销毁。
        unsafe {
            mandy_police_hdr_shutdown();
            DestroyWindow(self.hwnd);
        }
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_NCHITTEST => HTTRANSPARENT as LRESULT,
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        // SAFETY: 其余消息按原始参数交给 Win32。
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

unsafe fn paint(hwnd: HWND, position: Placement, view: View, alpha: u8, lamp: Lamp) -> bool {
    // SAFETY: 从内存 DC 同步更新分层窗口。位图释放前先恢复原先的选入对象。
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            return false;
        }
        let bitmap_info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: WIDTH,
                biHeight: -HEIGHT,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(dc, &bitmap_info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        let old = SelectObject(dc, bitmap);
        let painted = if !old.is_null() && old as isize != -1 {
            draw(dc, view, lamp);
            let at = POINT { x: position.x, y: position.y };
            let size = SIZE { cx: WIDTH, cy: HEIGHT };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: alpha,
                AlphaFormat: 0,
            };
            let updated = UpdateLayeredWindow(
                hwnd,
                null_mut(),
                &at,
                &size,
                dc,
                &POINT::default(),
                0,
                &blend,
                ULW_ALPHA,
            );
            SelectObject(dc, old);
            updated != 0
        } else {
            false
        };
        DeleteObject(bitmap);
        DeleteDC(dc);
        painted
    }
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;

    use super::*;

    const ACTIVE: View = View {
        hud: PoliceHud {
            tier: 2,
            live: true,
            phase: PoliceHudPhase::Engaging,
            dispatched: 4,
            arrived: 4,
            fighting: 4,
            dead: 0,
            patrol: 4,
            armored: 0,
            air: 0,
            departure: None,
        },
        english: false,
    };
    const INTERRUPTED: View = View {
        hud: PoliceHud {
            tier: 4,
            live: false,
            phase: PoliceHudPhase::Stale,
            dispatched: 10,
            arrived: 7,
            fighting: 6,
            dead: 2,
            patrol: 6,
            armored: 4,
            air: 0,
            departure: None,
        },
        english: true,
    };

    #[test]
    fn layout_keeps_eight_pixel_inset_and_uses_unknown_for_live_counts() {
        assert_eq!(placement(0, 0, 1920, 1080), Some(Placement { x: 8, y: 8 }));
        assert_eq!(placement(-1280, 32, 1280, 720), Some(Placement { x: -1272, y: 40 }));
        assert_eq!(placement(0, 0, 303, 80), None);
        assert_eq!(
            counts(ACTIVE.hud),
            [Some(4), Some(4), Some(4), Some(0), Some(4), Some(0), Some(0)]
        );
        assert_eq!(
            counts(INTERRUPTED.hud),
            [Some(10), None, None, Some(2), Some(6), Some(4), Some(0)]
        );
    }

    #[test]
    fn police_light_flashes_twice_per_color_and_wraps() {
        let at = |ms| Lamp::sample(Duration::from_millis(ms));
        assert_eq!(at(0), Lamp::OFF);
        assert_eq!((at(72).red, at(72).blue), (255, 0));
        assert_eq!(at(135), Lamp::OFF);
        assert_eq!((at(190).red, at(190).blue), (255, 0));
        assert_eq!((at(752).red, at(752).blue), (0, 255));
        assert_eq!(at(815), Lamp::OFF);
        assert_eq!((at(870).red, at(870).blue), (0, 255));
        assert_eq!(at(1_550), at(190));
        assert_eq!(LIGHTBAR_HEIGHT, 11);
    }

    #[test]
    fn fade_reverses_from_the_current_alpha_and_obeys_reduced_motion() {
        let start = Instant::now();
        let mut window = Window { hwnd: null_mut(), game: null_mut(), painted: None, light_since: None, fade: None };
        assert_eq!(window.animate(true, start, || true), None);
        let halfway = start + Duration::from_millis(75);
        assert_eq!(window.animate(true, halfway, || true), Some(118));
        assert_eq!(window.animate(false, halfway, || true), Some(118));
        let later = start + Duration::from_millis(100);
        assert_eq!(window.animate(true, later, || true), Some(79));
        assert_eq!(window.animate(true, later + FADE, || true), Some(237));
        assert_eq!(window.animate(true, later, || false), Some(237));
        assert_eq!(window.animate(false, later, || false), None);
    }

    #[test]
    fn gdi_measures_all_labels_and_three_digit_counts_in_both_languages() {
        // SAFETY: 测量使用测试持有的内存 DC 和字体。
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            let (body, bold) = (font(400), font(700));
            assert!(!dc.is_null() && !body.is_null() && !bold.is_null());
            let text_width =
                |font, value| super::super::measure_text(dc, font, value, 1, DT_SINGLELINE).right;
            let number_width = text_width(bold, "255").max(text_width(bold, "—"));
            for english in [false, true] {
                let mut view = View { english, ..ACTIVE };
                for ((label_area, number_area), label) in view.columns().zip(view.labels()) {
                    let available = label_area.right - label_area.left;
                    let used = text_width(body, label);
                    assert!(used + 2 <= available, "{label}: {used}px，列宽 {available}px");
                    assert!(number_width <= number_area.right - number_area.left);
                }
                for phase in [
                    PoliceHudPhase::Requesting,
                    PoliceHudPhase::EnRoute,
                    PoliceHudPhase::Arrived,
                    PoliceHudPhase::Engaging,
                    PoliceHudPhase::Reinforcing,
                    PoliceHudPhase::Stale,
                    PoliceHudPhase::Unavailable,
                    PoliceHudPhase::Rappelling,
                ] {
                    view.hud.phase = phase;
                    let (status, _) = view.status();
                    assert!(text_width(bold, status) <= 154, "{status}");
                }
                view.hud.phase = PoliceHudPhase::Unavailable;
                view.hud.tier = 4;
                view.hud.dead = 3;
                assert_eq!(
                    view.status().0,
                    if english { "Backup unconfirmed" } else { "增援待确认" }
                );
            }
            DeleteObject(body);
            DeleteObject(bold);
            DeleteDC(dc);
        }
    }

    #[test]
    fn gdi_draws_three_rows_and_waiting_status_with_fixed_columns() {
        let folder =
            std::env::var_os("MANDYMENU_POLICE_HUD_SNAPSHOTS").map(std::path::PathBuf::from);
        // SAFETY: 测试持有位图和唯一的内存 DC，所有像素读取都在释放前进行。
        unsafe {
            for (view, name, status_color) in [
                (ACTIVE, "police-hud-zh-active.bmp", super::super::rgb(92, 235, 255)),
                (INTERRUPTED, "police-hud-en-interrupted.bmp", super::super::rgb(255, 184, 92)),
            ] {
                let dc = CreateCompatibleDC(null_mut());
                assert!(!dc.is_null());
                let info = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: 288,
                        biHeight: -64,
                        biPlanes: 1,
                        biBitCount: 32,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let mut bits = null_mut();
                let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
                assert!(!bitmap.is_null() && !bits.is_null());
                let old = SelectObject(dc, bitmap);
                let phase = if view.english { 752 } else { 72 };
                draw(dc, view, Lamp::sample(Duration::from_millis(phase)));
                assert_ne!(GdiFlush(), 0);
                let edge = super::super::rgb(75, 58, 91);
                let background = super::super::rgb(25, 19, 38);
                assert_eq!(GetPixel(dc, 0, 0), edge);
                assert_eq!(GetPixel(dc, 287, 63), edge);
                assert_eq!(GetPixel(dc, 1, 1), background);
                let lamp = Lamp::sample(Duration::from_millis(phase));
                let core = GetPixel(dc, if view.english { WIDTH - 76 } else { 76 } + lamp.shift, 5);
                let peak = if view.english { core >> 16 & 0xff } else { core & 0xff };
                assert!(peak >= 200);
                let has_ink = |area: RECT, color: Option<u32>| {
                    (area.top..area.bottom).any(|y| {
                        (area.left..area.right).any(|x| {
                            let pixel = GetPixel(dc, x, y);
                            color.map_or_else(|| pixel != background, |color| pixel == color)
                        })
                    })
                };
                assert!(has_ink(super::super::rect(140, 13, 279, 25), Some(status_color)));
                for (top, columns) in [(25, 4), (43, 3)] {
                    for column in 0..columns {
                        let x = 9 + column * 270 / columns;
                        assert!(has_ink(
                            super::super::rect(x, top, x + 270 / columns, top + 18),
                            None
                        ));
                    }
                }
                if let Some(folder) = folder.as_ref() {
                    let pixels = std::slice::from_raw_parts(bits.cast::<u8>(), 288 * 64 * 4);
                    let mut file = Vec::new();
                    file.extend(b"BM");
                    file.extend((54 + pixels.len() as u32).to_le_bytes());
                    file.extend([0u8; 4]);
                    file.extend(54u32.to_le_bytes());
                    file.extend(40u32.to_le_bytes());
                    file.extend(288i32.to_le_bytes());
                    file.extend((-64i32).to_le_bytes());
                    file.extend(1u16.to_le_bytes());
                    file.extend(32u16.to_le_bytes());
                    file.extend([0u8; 24]);
                    file.extend(pixels);
                    std::fs::write(folder.join(name), file).unwrap();
                }
                SelectObject(dc, old);
                DeleteObject(bitmap);
                DeleteDC(dc);
            }
        }
    }

    #[test]
    fn window_remains_transparent_and_nonactivating_during_updates_and_close() {
        // SAFETY: 两个测试窗口均位于屏幕外，由当前线程持有，不注入输入。
        unsafe {
            let foreground = GetForegroundWindow();
            let instance = GetModuleHandleW(null());
            let mut window = Window::create(instance).expect("创建无激活 HUD");
            let hwnd = window.hwnd;
            let position = placement(-30_008, -30_008, 1280, 720);
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
            assert_eq!(
                style & (WS_EX_NOACTIVATE | WS_EX_TRANSPARENT),
                WS_EX_NOACTIVATE | WS_EX_TRANSPARENT
            );
            assert_eq!(SendMessageW(hwnd, WM_NCHITTEST, 0, 0), HTTRANSPARENT as isize);
            assert_eq!(SendMessageW(hwnd, WM_MOUSEACTIVATE, 0, 0), MA_NOACTIVATE as isize);
            let start = Instant::now();
            window.update(position, Some(ACTIVE), start, false);
            window.update(position, Some(ACTIVE), start + FADE, false);
            assert_ne!(IsWindowVisible(hwnd), 0);
            let mut bounds = RECT::default();
            assert_ne!(GetWindowRect(hwnd, &mut bounds), 0);
            assert_eq!(
                (bounds.left, bounds.top, bounds.right, bounds.bottom),
                (-30_000, -30_000, -29_712, -29_936)
            );
            let menu_class: Vec<u16> = "STATIC\0".encode_utf16().collect();
            let menu = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                menu_class.as_ptr(),
                null(),
                WS_POPUP,
                -30_008,
                -30_008,
                1280,
                720,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            assert!(!menu.is_null());
            assert_ne!(
                SetWindowPos(
                    menu,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW
                ),
                0
            );
            let above = |target, origin| {
                std::iter::successors(Some(origin), |&window| {
                    let next = GetWindow(window, GW_HWNDPREV);
                    (!next.is_null()).then_some(next)
                })
                .skip(1)
                .take(512)
                .any(|window| window == target)
            };
            assert!(above(menu, hwnd), "菜单置顶后应高于 HUD");
            window.update(position, Some(ACTIVE), start + FADE, true);
            assert!(above(hwnd, menu), "HUD 应恢复到菜单上方");
            ShowWindow(menu, SW_HIDE);
            assert_ne!(IsWindowVisible(hwnd), 0);
            DestroyWindow(menu);
            window.update(position, Some(INTERRUPTED), start + Duration::from_millis(175), false);
            assert_ne!(IsWindowVisible(hwnd), 0);
            assert_eq!(
                window.painted.map(|(at, view, alpha, _)| (at, view, alpha)),
                position.map(|position| (position, INTERRUPTED, ALPHA))
            );
            assert_eq!(SendMessageW(hwnd, WM_NCHITTEST, 0, 0), HTTRANSPARENT as isize);
            window.update(position, None, start + Duration::from_millis(200), false);
            window.update(position, None, start + Duration::from_millis(375), false);
            assert_eq!(IsWindowVisible(hwnd), 0);
            assert_eq!(GetForegroundWindow(), foreground);
        }
    }
}
