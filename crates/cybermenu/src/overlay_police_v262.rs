//! NPC 警援监控由菜单窗口线程绘制，独立于菜单的可见性与输入状态。
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::{fill, foreground_game, rect, rgb, text};

const WIDTH: i32 = 370;
const HEIGHT: i32 = 146;
const LEFT: i32 = 22;
const TOP: i32 = 20;
const STATUS_LEFT: i32 = 210;
const FACE: &str = "Microsoft YaHei UI";
const NUMBERS: &str = "Bahnschrift";
const ALPHA: u8 = 230;
const FADE: Duration = Duration::from_millis(240);
const BACKGROUND: u32 = rgb(16, 24, 30);
const FOOT: u32 = rgb(10, 17, 22);
const BORDER: u32 = rgb(57, 74, 82);
const TITLE: u32 = rgb(244, 247, 249);
const LABEL: u32 = rgb(198, 211, 219);
const MUTED: u32 = rgb(162, 180, 190);
const CYAN: u32 = rgb(156, 232, 238);
const AMBER: u32 = rgb(255, 211, 129);
const CASUALTY: u32 = rgb(255, 132, 150);
const LIGHTBAR_HEIGHT: i32 = 10;
const LIGHTBAR_INSET: i32 = 4;
const LIGHT_CENTER: i32 = 93;
const LIGHT_LENS: i32 = 178;
const LIGHTBAR_CYCLE_MS: u32 = 1_360;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Lamp {
    red: u8,
    blue: u8,
    shift: i32,
}

impl Lamp {
    const OFF: Self = Self {
        red: 0,
        blue: 0,
        shift: 0,
    };
    const STEADY: Self = Self {
        red: 100,
        blue: 100,
        shift: 0,
    };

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
            Self {
                red: level,
                blue: 0,
                shift,
            }
        } else {
            Self {
                red: 0,
                blue: level,
                shift: -shift,
            }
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
        fill(dc, rect(0, 0, WIDTH, 10), rgb(6, 14, 31));
        for (left, center, level, base, beam) in [
            (LIGHTBAR_INSET, LIGHT_CENTER, lamp.red, [151, 34, 57], [255, 72, 107]),
            (
                WIDTH / 2 + 3,
                WIDTH - LIGHT_CENTER,
                lamp.blue,
                [24, 91, 171],
                [57, 158, 255],
            ),
        ] {
            let edge = left + LIGHT_LENS;
            fill(dc, rect(left, 1, edge, 9), rgb(beam[0], beam[1], beam[2]));
            fill(dc, rect(left, 2, edge, 8), rgb(base[0], base[1], base[2]));
            for x in (left..edge).step_by(10) {
                fill(dc, rect(x, 2, (x + 2).min(edge), 8), rgb(28, 33, 56));
            }
            fill(dc, rect(left, 3, edge, 4), lamp_color(base, [255; 3], 0, 46));
            if level == 0 {
                continue;
            }
            for x in (left..edge).step_by(3) {
                let distance = (x + 1 - center - lamp.shift).unsigned_abs();
                let intensity = 65_u32.saturating_sub(distance) * u32::from(level) / 65;
                let core = 29_u32.saturating_sub(distance) * 255 / 29;
                let end = (x + 3).min(edge);
                fill(dc, rect(x, 2, end, 8), lamp_color(base, beam, core, intensity));
                fill(
                    dc,
                    rect(x, 9, end, 13),
                    lamp_color([14, 23, 39], beam, 0, intensity / 3),
                );
                fill(
                    dc,
                    rect(x, 13, end, 16),
                    lamp_color([14, 23, 39], beam, 0, intensity / 8),
                );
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
    Preparing,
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
static SUPPRESS_FOR_ESP: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PoliceReadings {
    pub peak: Option<u8>,
    pub dead: u8,
    pub arrived: Option<u8>,
    pub firing: Option<u8>,
    pub targeted: Option<u8>,
    pub retained: bool,
}

pub(crate) fn publish_police_hud(frame: Option<PoliceHud>, english: bool, readings: Option<PoliceReadings>) {
    *REQUESTED.lock().unwrap_or_else(PoisonError::into_inner) = frame.map(|hud| View { hud, english, readings });
}

pub(crate) fn current_police_hud() -> Option<(PoliceHud, Option<PoliceReadings>)> {
    REQUESTED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .map(|v| (v.hud, v.readings))
}

pub(crate) fn set_esp_wings_suppress(suppress: bool) {
    SUPPRESS_FOR_ESP.store(suppress, Ordering::Relaxed);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Placement {
    x: i32,
    y: i32,
}

fn placement(x: i32, y: i32, w: i32, h: i32) -> Option<Placement> {
    (w >= WIDTH + LEFT * 2 && h >= HEIGHT + TOP * 2).then_some(Placement {
        x: x + LEFT,
        y: y + TOP,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct View {
    hud: PoliceHud,
    readings: Option<PoliceReadings>,
    english: bool,
}

impl View {
    fn tier(self) -> u8 {
        self.readings
            .and_then(|r| r.peak)
            .unwrap_or(0)
            .max(self.hud.tier)
            .min(5)
    }

    fn counts(self) -> [Option<u8>; 5] {
        let hud = self.hud;
        let readings = self.readings.unwrap_or(PoliceReadings {
            arrived: hud.live.then_some(hud.arrived),
            ..Default::default()
        });
        // 旧接战字段仍供既有逻辑使用，不能充当任何一侧的开火记录。
        [
            Some(hud.dispatched),
            readings.arrived,
            readings.firing,
            readings.targeted,
            Some(hud.dead.max(readings.dead)),
        ]
    }

    fn status(self) -> (&'static str, u32) {
        use PoliceHudPhase::*;
        let [_, arrived, fire, targeted, _] = self.counts();
        let (zh, en, color) = match self.hud.phase {
            Departing => ("撤离中", "Departing", LABEL),
            DeparturePending => ("撤离待确认", "Departure pending", AMBER),
            Preparing => ("准备车组", "Preparing crews", AMBER),
            Rappelling => ("空勤索降中", "Rappelling", CYAN),
            Reinforcing => ("申请增援", "Calling backup", AMBER),
            Unavailable => ("增援待确认", "Backup pending", AMBER),
            _ if self.hud.dispatched == 0 => ("等待派遣", "Awaiting dispatch", AMBER),
            _ if arrived.is_none() && fire.is_none() && targeted.is_none() => ("警情进行中", "Incident active", AMBER),
            _ if self.readings.is_some_and(|r| r.retained) => ("持续跟踪", "Tracking", CYAN),
            _ if fire.is_some_and(|n| n > 0) && targeted.is_some_and(|n| n > 0) => ("交火中", "Exchanging fire", CYAN),
            _ if fire == Some(0) && targeted.is_some_and(|n| n > 0) => ("对峙中", "Standoff", AMBER),
            _ if fire.is_some_and(|n| n > 0) => ("警员开火", "Firing", CYAN),
            _ if targeted.is_some_and(|n| n > 0) => ("遭受攻击", "Under attack", AMBER),
            _ if arrived == Some(0) && self.hud.dispatched > self.counts()[4].unwrap_or_default() => {
                ("赶赴现场", "En route", AMBER)
            }
            _ if arrived.is_some_and(|n| n > 0) => ("警力已到场", "On scene", CYAN),
            _ => ("警情进行中", "Incident active", AMBER),
        };
        (if self.english { en } else { zh }, color)
    }

    fn labels(self) -> [&'static str; 8] {
        if self.english {
            [
                "Sent", "On site", "Firing", "Targeted", "KIA", "Patrol", "Armored", "Air SWAT",
            ]
        } else {
            [
                "已派",
                "到场",
                "主动开火",
                "被攻击",
                "阵亡",
                "常规",
                "装甲特警",
                "空勤特警",
            ]
        }
    }
}

fn font(face: &str, size: i32, weight: i32) -> HFONT {
    let face: Vec<u16> = face.encode_utf16().chain([0]).collect();
    // SAFETY: 同步创建字体，绘制后由调用方释放。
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
            face.as_ptr(),
        )
    }
}

// 用逻辑坐标描绘盾徽、波形与警种线稿，和文字共用两倍采样。
unsafe fn shape(dc: HDC, x: i32, y: i32, points: &[(i32, i32)], color: u32, inside: Option<u32>) {
    let pts: Vec<POINT> = points.iter().map(|&(dx, dy)| POINT { x: x + dx, y: y + dy }).collect();
    // SAFETY: 点列在同步调用中有效。恢复后不再使用画笔及画刷。
    unsafe {
        let pen = CreatePen(PS_SOLID, 1, color);
        if pen.is_null() {
            return;
        }
        let old = SelectObject(dc, pen);
        if let Some(ink) = inside {
            let brush = GetStockObject(DC_BRUSH);
            let prior = SelectObject(dc, brush);
            SetDCBrushColor(dc, ink);
            Polygon(dc, pts.as_ptr(), pts.len() as i32);
            SelectObject(dc, prior);
        } else {
            Polyline(dc, pts.as_ptr(), pts.len() as i32);
        }
        SelectObject(dc, old);
        DeleteObject(pen);
    }
}

unsafe fn star(dc: HDC, x: i32, y: i32, lit: bool) {
    let (edge, ink) = if lit {
        (rgb(255, 231, 168), AMBER)
    } else {
        (rgb(104, 120, 143), rgb(49, 64, 86))
    };
    // SAFETY: 所有坐标均位于标头内。
    unsafe {
        shape(
            dc,
            x,
            y,
            &[
                (0, -7),
                (2, -2),
                (7, -2),
                (4, 2),
                (5, 7),
                (0, 4),
                (-5, 7),
                (-4, 2),
                (-7, -2),
                (-2, -2),
            ],
            edge,
            Some(ink),
        );
    }
}

unsafe fn unit_icon(dc: HDC, x: i32, index: usize) {
    let ink = rgb(183, 204, 227);
    // SAFETY: 固定线稿总宽 22 像素，均位于底栏。
    unsafe {
        let line = |pts: &[(i32, i32)]| shape(dc, x, 121, pts, ink, None);
        if index == 2 {
            line(&[(7, 1), (19, 1)]);
            line(&[(13, 1), (13, 5)]);
            line(&[
                (1, 4),
                (3, 4),
                (5, 7),
                (10, 7),
                (12, 5),
                (16, 5),
                (21, 9),
                (20, 11),
                (11, 11),
                (9, 9),
                (2, 8),
                (1, 4),
            ]);
            line(&[(15, 5), (16, 9), (20, 9)]);
            line(&[(9, 14), (19, 14), (21, 13)]);
            line(&[(12, 11), (11, 14)]);
            line(&[(16, 11), (17, 14)]);
        } else {
            if index == 0 {
                line(&[
                    (3, 12),
                    (1, 12),
                    (1, 8),
                    (4, 7),
                    (7, 4),
                    (15, 4),
                    (18, 7),
                    (21, 8),
                    (21, 12),
                    (19, 12),
                ]);
                line(&[(4, 7), (18, 7)]);
                line(&[(10, 4), (10, 7)]);
                line(&[(9, 2), (12, 2)]);
            } else {
                line(&[
                    (3, 12),
                    (1, 12),
                    (1, 4),
                    (13, 4),
                    (13, 8),
                    (19, 8),
                    (21, 9),
                    (21, 12),
                    (19, 12),
                ]);
                line(&[(13, 5), (16, 5), (19, 8)]);
                line(&[(5, 2), (13, 2)]);
                line(&[(4, 7), (6, 7)]);
                line(&[(8, 7), (10, 7)]);
            }
            line(&[(7, 12), (15, 12)]);
            for dx in [5, 17] {
                super::rounded(dc, rect(x + dx - 2, 131, x + dx + 3, 136), ink, FOOT, 5);
            }
        }
    }
}

fn stat_col(i: i32, top: i32, bottom: i32) -> RECT {
    let at = |j| 8 + j * (WIDTH - 16) / 5;
    rect(at(i), top, at(i + 1), bottom)
}

unsafe fn draw_face(dc: HDC, view: View, lamp: Lamp) {
    let sl = DT_SINGLELINE | DT_VCENTER;
    let center = sl | DT_CENTER;
    // SAFETY: 目标 DC 已选择尺寸匹配的内存位图。每个 GDI 对象仅由本帧持有。
    unsafe {
        let body = font(FACE, 13, 400);
        let small = font(FACE, 12, 400);
        let bold = font(FACE, 14, 700);
        let title = font(FACE, 16, 700);
        let count = font(NUMBERS, 29, 700);
        let sub = font(NUMBERS, 16, 600);
        fill(dc, rect(0, 0, WIDTH, HEIGHT), BORDER);
        fill(dc, rect(1, 1, WIDTH - 1, HEIGHT - 1), BACKGROUND);
        shape(
            dc,
            1,
            9,
            &[(0, 0), (225, 0), (131, 101), (0, 101)],
            rgb(16, 29, 48),
            Some(rgb(16, 29, 48)),
        );
        shape(
            dc,
            1,
            9,
            &[(220, 0), (255, 0), (161, 101), (126, 101)],
            rgb(20, 33, 52),
            Some(rgb(20, 33, 52)),
        );
        draw_lamp(dc, lamp);
        SetBkMode(dc, TRANSPARENT as i32);
        shape(
            dc,
            13,
            20,
            &[(11, 1), (21, 4), (20, 14), (17, 19), (11, 24), (5, 19), (2, 14), (1, 4)],
            rgb(179, 245, 255),
            Some(rgb(33, 65, 88)),
        );
        shape(
            dc,
            24,
            31,
            &[
                (0, -5),
                (2, -1),
                (5, -1),
                (3, 1),
                (3, 5),
                (0, 3),
                (-3, 5),
                (-3, 1),
                (-5, -1),
                (-2, -1),
            ],
            CYAN,
            Some(CYAN),
        );
        text(
            dc,
            title,
            if view.english { "Police" } else { "警援" },
            rect(44, 15, 100, 48),
            TITLE,
            sl,
        );
        for i in 0..5 {
            star(
                dc,
                (if view.english { 114 } else { 97 }) + i * 19,
                32,
                i < i32::from(view.tier()),
            );
        }
        let (status, tone) = view.status();
        let width = super::measure_text(dc, bold, status, 1, DT_SINGLELINE).right;
        shape(
            dc,
            WIDTH - 40 - width,
            33,
            &[(0, 0), (3, 0), (5, -5), (8, 5), (11, -6), (14, 3), (16, 0), (18, 0)],
            tone,
            None,
        );
        text(
            dc,
            bold,
            status,
            rect(STATUS_LEFT, 16, WIDTH - 16, 49),
            tone,
            sl | DT_RIGHT,
        );
        let labels = view.labels();
        for (i, n) in view.counts().into_iter().enumerate() {
            let area = stat_col(i as i32, 48, 82);
            if i > 0 {
                fill(dc, rect(area.left, 61, area.left + 1, 93), rgb(43, 58, 78));
            }
            let color = if n.unwrap_or(0) == 0 {
                MUTED
            } else {
                [TITLE, TITLE, CYAN, AMBER, CASUALTY][i]
            };
            let value = n.map_or_else(|| "—".to_owned(), |v| v.to_string());
            text(dc, count, &value, area, color, center);
            text(dc, body, labels[i], stat_col(i as i32, 85, 105), LABEL, center);
        }
        fill(dc, rect(1, 111, WIDTH - 1, 112), rgb(52, 68, 87));
        fill(dc, rect(1, 112, WIDTH - 1, HEIGHT - 1), FOOT);
        if let Some((left, total)) = view.hud.departure {
            let progress = if total == 0 {
                0
            } else {
                180 * i32::from(left.min(total)) / i32::from(total)
            };
            text(
                dc,
                small,
                if view.english { "Departed" } else { "已离场" },
                rect(15, 112, 80, 145),
                LABEL,
                sl,
            );
            fill(dc, rect(83, 127, 263, 131), rgb(49, 64, 86));
            if progress > 0 {
                fill(dc, rect(83, 127, 83 + progress, 131), CYAN);
            }
            text(
                dc,
                sub,
                &format!("{left} / {total}"),
                rect(267, 112, 355, 145),
                TITLE,
                sl | DT_RIGHT,
            );
        } else {
            let unit_counts = [view.hud.patrol, view.hud.armored, view.hud.air];
            let unit_text = unit_counts.map(|n| n.to_string());
            let widths: [i32; 3] = std::array::from_fn(|i| {
                33 + super::measure_text(dc, small, labels[i + 5], 1, DT_SINGLELINE).right
                    + super::measure_text(dc, sub, &unit_text[i], 1, DT_SINGLELINE).right
            });
            let space = (WIDTH - 30 - widths.iter().sum::<i32>()) / 2;
            let mut x = 15;
            for i in 0..3 {
                unit_icon(dc, x, i);
                let label_end = x + 27 + super::measure_text(dc, small, labels[i + 5], 1, DT_SINGLELINE).right;
                text(
                    dc,
                    small,
                    labels[i + 5],
                    rect(x + 27, 112, label_end + 1, 145),
                    rgb(198, 212, 229),
                    sl,
                );
                text(
                    dc,
                    sub,
                    &unit_text[i],
                    rect(label_end + 6, 112, x + widths[i] + 1, 145),
                    if unit_counts[i] == 0 { MUTED } else { TITLE },
                    sl,
                );
                x += widths[i] + space;
            }
        }
        for handle in [body, small, bold, title, count, sub] {
            DeleteObject(handle);
        }
    }
}

fn downsample(source: &[u32], output: &mut [u32]) {
    // 对四个子像素按通道取平均，避免部分显示驱动缩放时直接丢弃细小描边。
    let w = WIDTH as usize;
    for (pair, row) in source.chunks_exact(4 * w).zip(output.chunks_exact_mut(w)) {
        let (top, bottom) = pair.split_at(2 * w);
        for ((a, b), out) in top.chunks_exact(2).zip(bottom.chunks_exact(2)).zip(row) {
            let sum = |mask: u32| ((a[0] & mask) + (a[1] & mask) + (b[0] & mask) + (b[1] & mask)) >> 2;
            *out = (sum(0xff00ff) & 0xff00ff) | (sum(0xff00) & 0xff00);
        }
    }
}

unsafe fn draw(dc: HDC, bits: *mut std::ffi::c_void, view: View, lamp: Lamp) {
    // SAFETY: 复用主菜单的双倍采样策略，映射或位图分配失败时仍保留原尺寸绘制。
    unsafe {
        let surface = CreateCompatibleDC(dc);
        let mut drawn = false;
        if !surface.is_null() {
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: WIDTH * 2,
                    biHeight: -HEIGHT * 2,
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut pixels = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut pixels, null_mut(), 0);
            if !bitmap.is_null() {
                let old = SelectObject(surface, bitmap);
                if !old.is_null() && old as isize != -1 {
                    let saved = SaveDC(surface);
                    if saved != 0
                        && SetMapMode(surface, MM_ANISOTROPIC) != 0
                        && SetWindowExtEx(surface, WIDTH, HEIGHT, null_mut()) != 0
                        && SetViewportExtEx(surface, WIDTH * 2, HEIGHT * 2, null_mut()) != 0
                    {
                        draw_face(surface, view, lamp);
                        RestoreDC(surface, saved);
                        if !bits.is_null() && !pixels.is_null() && GdiFlush() != 0 {
                            let n = (WIDTH * HEIGHT) as usize;
                            // 两张 32 位自上而下的 DIB 在本线程独占。同步完成后才访问像素。
                            downsample(
                                std::slice::from_raw_parts(pixels.cast::<u32>(), n * 4),
                                std::slice::from_raw_parts_mut(bits.cast::<u32>(), n),
                            );
                            drawn = true;
                        }
                    }
                    SelectObject(surface, old);
                }
                DeleteObject(bitmap);
            }
            DeleteDC(surface);
        }
        if !drawn {
            draw_face(dc, view, lamp);
        }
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
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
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
            if !hwnd.is_null() {
                let mask = CreateRoundRectRgn(0, 0, WIDTH + 1, HEIGHT + 1, 8, 8);
                if !mask.is_null() && SetWindowRgn(hwnd, mask, 0) == 0 {
                    DeleteObject(mask);
                }
            }
            (!hwnd.is_null()).then_some(Self {
                hwnd,
                game: null_mut(),
                painted: None,
                light_since: None,
                fade: None,
            })
        }
    }

    pub(super) fn tick(&mut self, menu_raised: bool) {
        let view = if SUPPRESS_FOR_ESP.load(Ordering::Relaxed) {
            None
        } else {
            *REQUESTED.lock().unwrap_or_else(PoisonError::into_inner)
        };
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

    fn update(&mut self, position: Option<Placement>, view: Option<View>, now: Instant, menu_raised: bool) {
        let Some(position) = position else {
            self.hide();
            return;
        };
        let Some(alpha) = self.animate(view.is_some(), now, animations_enabled) else {
            return;
        };
        let lamp = if view.is_some() {
            let (start, motion) = *self.light_since.get_or_insert_with(|| (now, animations_enabled()));
            if motion {
                Lamp::sample(now.saturating_duration_since(start))
            } else {
                Lamp::STEADY
            }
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
            let width = WIDTH - LIGHTBAR_INSET * 2;
            let frame = HdrFrame {
                game_window: self.game as usize,
                x: position.x + LIGHTBAR_INSET,
                y: position.y,
                width: width as u32,
                height: LIGHTBAR_HEIGHT as u32,
                red: f32::from(lamp.red) / 255.0,
                blue: f32::from(lamp.blue) / 255.0,
                red_x: (LIGHT_CENTER - LIGHTBAR_INSET + lamp.shift) as f32 / width as f32,
                blue_x: (WIDTH - LIGHT_CENTER - LIGHTBAR_INSET + lamp.shift) as f32 / width as f32,
                opacity: f32::from(alpha) / 255.0,
            };
            // SAFETY: 只有 HUD 窗口线程提交。原生端同步复制帧参数，并核对显示输出和焦点。
            unsafe { mandy_police_hdr_present(&raw const frame) };
        }
    }

    fn animate(&mut self, showing: bool, now: Instant, enabled: impl FnOnce() -> bool) -> Option<u8> {
        let target = if showing { ALPHA } else { 0 };
        let prior = self.painted.map_or(0, |(_, _, alpha, _)| alpha);
        let (previous_target, from) = self.fade.map_or((prior, prior), |fade| (fade.target, fade.alpha(now)));
        if target != previous_target {
            self.fade = (from != target && enabled()).then_some(Fade {
                start: now,
                from,
                target,
            });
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

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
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
            draw(dc, bits, view, lamp);
            let at = POINT {
                x: position.x,
                y: position.y,
            };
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
        readings: Some(PoliceReadings {
            peak: Some(3),
            dead: 2,
            arrived: Some(8),
            firing: Some(5),
            targeted: Some(6),
            retained: false,
        }),
        hud: PoliceHud {
            tier: 0,
            live: true,
            phase: PoliceHudPhase::Engaging,
            dispatched: 12,
            arrived: 8,
            fighting: 4,
            dead: 0,
            patrol: 8,
            armored: 2,
            air: 2,
            departure: None,
        },
        english: false,
    };
    const INTERRUPTED: View = View {
        readings: None,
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
    fn downsample_preserves_colors_and_blends_thin_lines() {
        let mut src = [0xff555555; WIDTH as usize * 4];
        src[0..4].copy_from_slice(&[0xffffff, 0xff0000, 0x0000ff, 0xff00ff]);
        let row = WIDTH as usize * 2;
        src[row..row + 4].copy_from_slice(&[0, 0, 0x00ff00, 0xffffff]);
        let mut dst = [0; WIDTH as usize];
        downsample(&src, &mut dst);
        assert_eq!(&dst[0..3], &[0x7f3f3f, 0x7f7fbf, 0x555555]);
    }

    #[test]
    fn v3_splits_fire_from_threats_and_preserves_verified_tier() {
        assert_eq!((WIDTH, HEIGHT), (370, 146));
        let mut scene = ACTIVE;
        scene.hud.live = false;
        scene.hud.tier = 0;
        scene.readings.as_mut().unwrap().firing = Some(0);
        assert_eq!(scene.status().0, "对峙中");
        scene.readings.as_mut().unwrap().firing = None;
        assert_ne!(scene.status().0, "对峙中");
    }

    #[test]
    fn layout_follows_v3_and_keeps_missing_data_unknown() {
        assert_eq!(placement(0, 0, 1920, 1080), Some(Placement { x: 22, y: 20 }));
        assert_eq!(placement(-1280, 32, 1280, 720), Some(Placement { x: -1258, y: 52 }));
        assert_eq!(placement(0, 0, 413, 186), None);
        assert_eq!(placement(0, 0, 414, 186), Some(Placement { x: 22, y: 20 }));
        assert_eq!(ACTIVE.counts(), [Some(12), Some(8), Some(5), Some(6), Some(2)]);
        assert_eq!(ACTIVE.tier(), 3);
        let mut promoted = ACTIVE;
        promoted.hud.tier = 4;
        assert_eq!(promoted.tier(), 4);
        assert_eq!(INTERRUPTED.counts(), [Some(10), None, None, None, Some(2)]);
        let mut view = ACTIVE;
        view.readings.as_mut().unwrap().retained = true;
        assert_eq!(view.status().0, "持续跟踪");
        view.hud.phase = PoliceHudPhase::Departing;
        assert_eq!(view.status().0, "撤离中");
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
        assert_eq!(LIGHTBAR_HEIGHT, 10);
    }

    #[test]
    fn fade_reverses_from_the_current_alpha_and_obeys_reduced_motion() {
        let start = Instant::now();
        let mut window = Window {
            hwnd: null_mut(),
            game: null_mut(),
            painted: None,
            light_since: None,
            fade: None,
        };
        assert_eq!(window.animate(true, start, || true), None);
        let halfway = start + FADE / 2;
        assert_eq!(window.animate(true, halfway, || true), Some(ALPHA / 2));
        assert_eq!(window.animate(false, halfway, || true), Some(ALPHA / 2));
        let later = halfway + FADE / 6;
        assert_eq!(window.animate(true, later, || true), Some(ALPHA / 2 - ALPHA / 6));
        assert_eq!(window.animate(true, later + FADE, || true), Some(ALPHA));
        assert_eq!(window.animate(true, later, || false), Some(ALPHA));
        assert_eq!(window.animate(false, later, || false), None);
    }

    #[test]
    fn gdi_measures_all_labels_and_three_digit_counts_in_both_languages() {
        // SAFETY: 测量使用测试持有的内存 DC 和字体。
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            let (body, bold) = (font(FACE, 13, 400), font(FACE, 14, 700));
            assert!(!dc.is_null() && !body.is_null() && !bold.is_null());
            let text_width = |font, value| super::super::measure_text(dc, font, value, 1, DT_SINGLELINE).right;
            let big = font(NUMBERS, 29, 700);
            let foot = font(FACE, 12, 400);
            let sub = font(NUMBERS, 16, 600);
            assert!(text_width(big, "255").max(text_width(big, "—")) < 70);
            for english in [false, true] {
                let mut view = View { english, ..ACTIVE };
                let labels = view.labels();
                for label in &labels[..5] {
                    assert!(text_width(body, label) < 70, "{label}");
                }
                let max_total = labels[5..]
                    .iter()
                    .map(|label| 33 + text_width(foot, label) + text_width(sub, "255"))
                    .sum::<i32>();
                assert!(max_total <= WIDTH - 30, "警种区域 {max_total}");
                for phase in [
                    PoliceHudPhase::Requesting,
                    PoliceHudPhase::Preparing,
                    PoliceHudPhase::EnRoute,
                    PoliceHudPhase::Arrived,
                    PoliceHudPhase::Engaging,
                    PoliceHudPhase::Reinforcing,
                    PoliceHudPhase::Stale,
                    PoliceHudPhase::Unavailable,
                    PoliceHudPhase::Rappelling,
                    PoliceHudPhase::Departing,
                    PoliceHudPhase::DeparturePending,
                ] {
                    view.hud.phase = phase;
                    let (status, _) = view.status();
                    assert!(text_width(bold, status) <= WIDTH - 16 - STATUS_LEFT, "{status}");
                }
                view.hud.phase = PoliceHudPhase::Unavailable;
                view.hud.tier = 4;
                view.hud.dead = 3;
                assert_eq!(view.status().0, if english { "Backup pending" } else { "增援待确认" });
            }
            for h in [big, foot, sub] {
                DeleteObject(h);
            }
            DeleteObject(body);
            DeleteObject(bold);
            DeleteDC(dc);
        }
    }

    #[test]
    fn gdi_draws_three_rows_and_waiting_status_with_fixed_columns() {
        let folder = std::env::var_os("MANDYMENU_POLICE_HUD_SNAPSHOTS").map(std::path::PathBuf::from);
        let preparing = View {
            readings: None,
            hud: PoliceHud {
                phase: PoliceHudPhase::Preparing,
                tier: 1,
                live: true,
                ..PoliceHud::default()
            },
            english: false,
        };
        assert_eq!(preparing.status().0, "准备车组");
        // SAFETY: 测试持有位图和唯一的内存 DC，所有像素读取都在释放前进行。
        unsafe {
            for (view, name, status_color) in [
                (preparing, "police-hud-zh-preparing.bmp", AMBER),
                (ACTIVE, "police-hud-zh-active.bmp", CYAN),
                (
                    View {
                        english: true,
                        ..ACTIVE
                    },
                    "police-hud-en-active.bmp",
                    CYAN,
                ),
                (
                    View {
                        readings: Some(PoliceReadings {
                            peak: Some(3),
                            dead: 3,
                            arrived: Some(7),
                            firing: Some(0),
                            targeted: Some(5),
                            retained: false,
                        }),
                        ..ACTIVE
                    },
                    "police-hud-zh-standoff.bmp",
                    AMBER,
                ),
                (
                    View {
                        readings: Some(PoliceReadings {
                            peak: Some(3),
                            dead: 5,
                            arrived: Some(5),
                            firing: Some(1),
                            targeted: Some(3),
                            retained: true,
                        }),
                        ..ACTIVE
                    },
                    "police-hud-zh-tracking.bmp",
                    CYAN,
                ),
                (
                    View {
                        readings: Some(PoliceReadings {
                            peak: Some(3),
                            dead: 5,
                            retained: true,
                            ..Default::default()
                        }),
                        ..ACTIVE
                    },
                    "police-hud-zh-unknown.bmp",
                    AMBER,
                ),
                (
                    View {
                        hud: PoliceHud {
                            phase: PoliceHudPhase::Departing,
                            departure: Some((4, 7)),
                            ..ACTIVE.hud
                        },
                        readings: Some(PoliceReadings {
                            peak: Some(3),
                            dead: 5,
                            arrived: Some(3),
                            firing: Some(0),
                            targeted: Some(0),
                            retained: true,
                        }),
                        ..ACTIVE
                    },
                    "police-hud-zh-departing.bmp",
                    LABEL,
                ),
                (INTERRUPTED, "police-hud-en-interrupted.bmp", AMBER),
            ] {
                let dc = CreateCompatibleDC(null_mut());
                assert!(!dc.is_null());
                let info = BITMAPINFO {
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
                let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
                assert!(!bitmap.is_null() && !bits.is_null());
                let old = SelectObject(dc, bitmap);
                let phase = if view.english { 752 } else { 72 };
                draw(dc, bits, view, Lamp::sample(Duration::from_millis(phase)));
                assert_ne!(GdiFlush(), 0);
                let edge = BORDER;
                let background = BACKGROUND;
                // 双倍采样的边界与相邻像素混色，按各通道误差验收。
                let near = |a: u32, b: u32, limit: u32| {
                    [0, 8, 16]
                        .iter()
                        .all(|&k| ((a >> k) & 255u32).abs_diff((b >> k) & 255u32) <= limit)
                };
                assert!(near(GetPixel(dc, 0, 125), edge, 16));
                assert!(near(GetPixel(dc, WIDTH - 1, HEIGHT - 1), edge, 16));
                assert!(near(GetPixel(dc, WIDTH - 3, 100), background, 4));
                let lamp = Lamp::sample(Duration::from_millis(phase));
                let core = GetPixel(
                    dc,
                    if view.english {
                        WIDTH - LIGHT_CENTER
                    } else {
                        LIGHT_CENTER
                    } + lamp.shift,
                    5,
                );
                let peak = if view.english { core >> 16 & 0xff } else { core & 0xff };
                assert!(peak >= 200);
                let has_ink = |area: RECT, color: Option<u32>| {
                    (area.top..area.bottom).any(|y| {
                        (area.left..area.right).any(|x| {
                            let pixel = GetPixel(dc, x, y);
                            color.map_or_else(|| pixel != background, |color| near(pixel, color, 24))
                        })
                    })
                };
                assert!(
                    has_ink(rect(STATUS_LEFT, 16, WIDTH - 16, 49), Some(status_color)),
                    "{name}"
                );
                for i in 0..5 {
                    for area in [stat_col(i, 53, 84), stat_col(i, 86, 104)] {
                        assert!(
                            (area.top..area.bottom).any(|y| (area.left..area.right).any(|x| {
                                let pixel = GetPixel(dc, x, y);
                                pixel & 255 > 80 || ((pixel >> 8) & 255) > 90
                            })),
                            "{name} 第 {i} 列缺少内容"
                        );
                    }
                }
                if let Some(folder) = folder.as_ref() {
                    let pixels = std::slice::from_raw_parts(bits.cast::<u8>(), (WIDTH * HEIGHT * 4) as usize);
                    let mut file = Vec::new();
                    file.extend(b"BM");
                    file.extend((54 + pixels.len() as u32).to_le_bytes());
                    file.extend([0u8; 4]);
                    file.extend(54u32.to_le_bytes());
                    file.extend(40u32.to_le_bytes());
                    file.extend(WIDTH.to_le_bytes());
                    file.extend((-HEIGHT).to_le_bytes());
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
                (
                    bounds.left,
                    bounds.top,
                    bounds.right - bounds.left,
                    bounds.bottom - bounds.top
                ),
                (-29_986, -29_988, WIDTH, HEIGHT)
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
            window.update(position, None, start + Duration::from_millis(200) + FADE, false);
            assert_eq!(IsWindowVisible(hwnd), 0);
            assert_eq!(GetForegroundWindow(), foreground);
        }
    }
}
