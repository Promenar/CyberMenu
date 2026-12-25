//! 游戏中 NPC 快捷操作浮层的逻辑尺寸、绘制与命中区域。
use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct NpcQuickFrame {
    pub name: String,
    pub model: String,
    pub appearance: String,
    pub status: String,
    pub target_valid: bool,
    pub selected: usize,
}

const W: i32 = 330;
const BG: u32 = rgb(16, 28, 47);
const BUTTON: u32 = rgb(24, 43, 64);
const CANCEL: u32 = rgb(20, 35, 55);
const FOOT: u32 = rgb(11, 21, 38);
const EDGE: u32 = rgb(48, 72, 93);
const PANEL_EDGE: u32 = rgb(84, 120, 145);
const ACTIVE: u32 = rgb(30, 65, 84);
const ICE: u32 = rgb(122, 226, 250);
const INK: u32 = rgb(236, 245, 255);
const PALE: u32 = rgb(188, 207, 230);
const DIM: u32 = rgb(111, 131, 157);
const WARN: u32 = rgb(255, 184, 168);
const SL: u32 = DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;
const HEADER_W: i32 = 1180;
const HEADER_H: i32 = 88;
const HEADER_PIXELS: &[u8; (HEADER_W * HEADER_H * 4) as usize] = include_bytes!("f4_header.bgra");

#[derive(Clone, Copy)]
struct QuickLayout {
    h: i32,
    header: i32,
    identity: i32,
    first: i32,
    button_h: i32,
    cancel_h: i32,
}

impl QuickLayout {
    fn new(height: i32) -> Self {
        if height > 0 && height <= 760 {
            Self {
                h: 420,
                header: 48,
                identity: 86,
                first: 196,
                button_h: 50,
                cancel_h: 44,
            }
        } else {
            Self {
                h: 448,
                header: 55,
                identity: 97,
                first: 210,
                button_h: 58,
                cancel_h: 48,
            }
        }
    }

    fn action(self, i: usize) -> RECT {
        let y = self.first + i as i32 * (self.button_h + 6);
        rect(
            15,
            y,
            W - 15,
            y + if i == 2 { self.cancel_h } else { self.button_h },
        )
    }

    fn close(self) -> RECT {
        rect(
            W - 43,
            (self.header - 30) / 2,
            W - 13,
            (self.header + 30) / 2,
        )
    }

    fn foot(self) -> i32 {
        self.h - 42
    }
}

pub(super) fn dimensions(height: i32) -> (i32, i32) {
    (W, QuickLayout::new(height).h)
}

/// 与 F4 面板独立布局，准星居中的游戏画面保留在浮层左侧。
pub(super) fn window_size(client_width: i32, client_height: i32, frame_height: i32) -> (i32, i32) {
    let (_, h) = dimensions(frame_height);
    let wanted = if client_height <= 760 {
        310.0 / f64::from(W)
    } else {
        (f64::from(client_height) / 1080.0).clamp(1.0, 2.0)
    };
    let scale = wanted
        .min(f64::from(client_width - 32) / f64::from(W))
        .min(f64::from(client_height - 32) / f64::from(h));
    (
        (f64::from(W) * scale).round() as i32,
        (f64::from(h) * scale).round() as i32,
    )
}

pub(super) fn place(client_width: i32, client_height: i32, frame_height: i32) -> [i32; 4] {
    let (w, h) = window_size(client_width, client_height, frame_height);
    let margin = (client_width * 67 / 1000).max(16).min(client_width - w);
    [client_width - w - margin, (client_height - h) / 2, w, h]
}

pub(super) fn enabled(quick: &NpcQuickFrame, i: usize) -> bool {
    i == 2 || (i < 2 && quick.target_valid)
}

pub(super) fn target(frame_height: i32, quick: &NpcQuickFrame, x: i32, y: i32) -> Option<Target> {
    let layout = QuickLayout::new(frame_height);
    if inside_rect(layout.close(), x, y) {
        return Some(Target::NpcQuick(2));
    }
    (0..3)
        .find(|&i| enabled(quick, i) && inside_rect(layout.action(i), x, y))
        .map(Target::NpcQuick)
}

unsafe fn header(dc: HDC, layout: QuickLayout) {
    let mut info: BITMAPINFO = unsafe { std::mem::zeroed() };
    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = HEADER_W;
    info.bmiHeader.biHeight = -HEADER_H;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    // SAFETY: 横幅像素为工程现有 32 位 DIB，取景范围均位于该嵌入资源内。
    unsafe {
        StretchDIBits(
            dc,
            0,
            0,
            W,
            layout.header,
            300,
            0,
            880,
            HEADER_H,
            HEADER_PIXELS.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
        StretchDIBits(
            dc,
            0,
            0,
            160,
            layout.header,
            0,
            0,
            320,
            HEADER_H,
            HEADER_PIXELS.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
        fill(dc, rect(0, layout.header - 1, W, layout.header), PANEL_EDGE);
    }
}

/// 只使用上游提供的目标身份和可用外观文字，不推断未读取的人脸或服装。
unsafe fn identity_icon(dc: HDC, area: RECT) {
    let x = (area.left + area.right) / 2;
    // SAFETY: 同步绘制到当前 DC，复用覆盖层 GDI 形状辅助函数。
    unsafe {
        rounded(dc, area, PANEL_EDGE, rgb(20, 36, 56), 8);
        rounded(
            dc,
            rect(x - 9, area.top + 10, x + 9, area.top + 28),
            ICE,
            rgb(93, 150, 171),
            18,
        );
        rounded(
            dc,
            rect(x - 17, area.top + 32, x + 17, area.bottom - 9),
            ICE,
            rgb(44, 88, 112),
            12,
        );
    }
}

pub(super) fn draw_d2d(
    dl: &mut crate::menu_d2d::DrawList,
    pal: &crate::menu_d2d::ThemePalette,
    frame: &Frame,
    quick: &NpcQuickFrame,
    hover: Option<Target>,
) {
    use crate::menu_d2d::{
        ALIGN_CENTER, ALIGN_LEFT, ALIGN_RIGHT, CHAMFER_TL_BR, FONT_BOLD, FONT_MEDIUM_BOLD,
        FONT_MONO_SMALL, FONT_SMALL, FONT_TINY, THEME_VICE, THEME_VISOR, argb, with_alpha,
    };
    let layout = QuickLayout::new(frame.height);
    let tr = |zh, en| if frame.english { en } else { zh };
    let selected = if quick.target_valid { quick.selected.min(2) } else { 2 };
    let full = rect(0, 0, W, layout.h);
    if pal.theme == THEME_VISOR {
        dl.fill_chamfer(full, 12.0, CHAMFER_TL_BR, pal.panel_bg, 0);
        dl.stroke_chamfer(full, 12.0, CHAMFER_TL_BR, pal.border_panel, 1.0);
    } else {
        dl.box_shape(full, pal.radius_panel, pal.panel_bg, pal.border_panel);
    }
    dl.fill_grad_h(rect(0, 0, W, layout.header), 0.0, pal.head_bg_a, pal.head_bg_b, 0);
    dl.line(0.0, layout.header as f32, W as f32, layout.header as f32, pal.border_subtle, 1.0);
    dl.shield_logo(rect(14, (layout.header - 20) / 2, 34, (layout.header + 20) / 2), pal.accent);
    dl.text(
        if pal.theme == THEME_VISOR { FONT_MONO_SMALL } else { FONT_BOLD },
        if pal.theme == THEME_VISOR { "CYBERMENU // NPC" } else { "CyberMenu · NPC" },
        rect(42, 0, W - 48, layout.header),
        pal.ink,
        ALIGN_LEFT,
    );
    let close = layout.close();
    dl.box_shape(close, pal.radius_ctrl, pal.ctrl_bg, pal.border_ctrl);
    dl.text(FONT_BOLD, "×", close, pal.ink, ALIGN_CENTER);

    let lock_col = if quick.target_valid { pal.accent } else { pal.coral };
    let dot = rect(16, layout.header + 18, 24, layout.header + 26);
    if pal.theme == THEME_VISOR { dl.diamond(dot, lock_col); } else { dl.circle(dot, lock_col, None); }
    dl.text(
        FONT_TINY,
        tr(
            if quick.target_valid { "已锁定 · 已记录本局读取" } else { "锁定对象已离开" },
            if quick.target_valid { "Locked · Session reading recorded" } else { "Target unavailable" },
        ),
        rect(32, layout.header + 8, W - 15, layout.header + 36),
        lock_col,
        ALIGN_LEFT,
    );

    let id_y = layout.identity;
    dl.box_shape(rect(15, id_y, 70, id_y + 62), pal.radius_card, pal.side_bg, pal.border_ctrl);
    dl.icon(2, rect(28, id_y + 15, 57, id_y + 47), pal.accent);
    dl.text(FONT_BOLD, &quick.name, rect(82, id_y, W - 15, id_y + 24), pal.ink, ALIGN_LEFT);
    dl.text(FONT_MONO_SMALL, &format!("{} {}", tr("模型", "Model"), quick.model), rect(82, id_y + 24, W - 15, id_y + 42), pal.ink3, ALIGN_LEFT);
    dl.text(FONT_SMALL, &quick.appearance, rect(82, id_y + 42, W - 15, id_y + 62), pal.accent, ALIGN_LEFT);
    let status = if quick.status.is_empty() {
        tr(
            if quick.target_valid { "对象已锁定，选择操作。" } else { "此对象已不可操作，请取消并重新瞄准。" },
            if quick.target_valid { "Choose an action for the locked NPC." } else { "Cancel and aim at a new NPC." },
        )
    } else {
        &quick.status
    };
    dl.text_wrap(FONT_TINY, status, rect(15, id_y + 68, W - 15, layout.first - 4), if quick.target_valid { pal.ink2 } else { pal.coral }, ALIGN_LEFT);

    let labels = [
        ("▣", tr("克隆", "Clone"), tr("生成当前 NPC 的副本", "Create a copy of this NPC")),
        ("⇄", tr("切换并附身", "Switch and possess"), tr("接管当前锁定的 NPC", "Control the locked NPC")),
        ("×", tr("取消", "Cancel"), tr("返回游戏，恢复输入", "Return and restore game input")),
    ];
    for (i, (icon, title, detail)) in labels.into_iter().enumerate() {
        let r = layout.action(i);
        let valid = enabled(quick, i);
        let active = valid && selected == i;
        let hovered = valid && !active && hover == Some(Target::NpcQuick(i));
        let (bg0, bg1, edge) = if active {
            (pal.sel_a, pal.sel_b, pal.border_focus)
        } else if hovered {
            (pal.card_hover, 0, pal.border_hover)
        } else {
            (pal.card_bg, 0, pal.border_subtle)
        };
        dl.themed_card(r, pal, bg0, bg1, edge);
        if active {
            dl.fill_rect(rect(r.left, r.top + 4, r.left + 3, r.bottom - 4), pal.sel_bar);
        }
        let ink = if active { pal.sel_ink } else if valid { pal.ink } else { pal.ink3 };
        let sub = if active { pal.sel_sub } else if valid { pal.ink2 } else { pal.ink3 };
        let icon_col = if active && pal.theme == THEME_VICE { pal.sel_ink } else if valid { pal.accent } else { pal.ink3 };
        dl.text(FONT_BOLD, icon, rect(r.left + 8, r.top, r.left + 44, r.bottom), icon_col, ALIGN_CENTER);
        let mid = (r.top + r.bottom) / 2;
        dl.text(FONT_MEDIUM_BOLD, title, rect(r.left + 50, r.top + 2, r.right - 44, mid + 2), ink, ALIGN_LEFT);
        dl.text(FONT_TINY, detail, rect(r.left + 50, mid, r.right - 36, r.bottom - 2), sub, ALIGN_LEFT);
        if i == 2 {
            let badge = rect(r.right - 42, mid - 10, r.right - 8, mid + 10);
            dl.box_shape(badge, pal.radius_ctrl, if active && pal.theme == THEME_VICE { argb(255, 9, 10, 13) } else { with_alpha(pal.foot_bg, 220) }, pal.border_ctrl);
            dl.text(FONT_TINY, "Esc", badge, if active && pal.theme == THEME_VICE { argb(255, 245, 245, 248) } else { pal.ink2 }, ALIGN_CENTER);
        } else {
            dl.chevron(rect(r.right - 24, r.top, r.right - 8, r.bottom), true, ink);
        }
    }

    dl.fill_rect(rect(0, layout.foot(), W, layout.h), pal.foot_bg);
    dl.line(0.0, layout.foot() as f32, W as f32, layout.foot() as f32, pal.border_subtle, 1.0);
    dl.text(FONT_TINY, tr("↑ ↓ 选择", "↑ ↓ Select"), rect(15, layout.foot(), 160, layout.h), pal.ink2, ALIGN_LEFT);
    dl.text(FONT_TINY, tr("Enter 确认", "Enter Confirm"), rect(171, layout.foot(), W - 14, layout.h), pal.ink2, ALIGN_RIGHT);
}

pub(super) unsafe fn draw(dc: HDC, frame: &Frame, quick: &NpcQuickFrame, fonts: [HFONT; 7]) {
    let layout = QuickLayout::new(frame.height);
    let [body, bold, small, medium, _, tiny, middle_bold] = fonts;
    let tr = |zh, en| if frame.english { en } else { zh };
    let selected = if quick.target_valid {
        quick.selected.min(2)
    } else {
        2
    };
    let labels = [
        (
            "▣",
            tr("克隆", "Clone"),
            tr("生成当前 NPC 的副本", "Create a copy of this NPC"),
        ),
        (
            "⇄",
            tr("切换并附身", "Switch and possess"),
            tr("接管当前锁定的 NPC", "Control the locked NPC"),
        ),
        (
            "×",
            tr("取消", "Cancel"),
            tr("返回游戏，恢复输入", "Return and restore game input"),
        ),
    ];
    // SAFETY: 绘制目标由父覆盖层持有，所有 GDI 资源由现有辅助函数管理。
    unsafe {
        fill(dc, rect(0, 0, W, layout.h), BG);
        rounded(dc, rect(0, 0, W, layout.h), PANEL_EDGE, BG, 10);
        header(dc, layout);
        let close = layout.close();
        rounded(dc, close, PANEL_EDGE, FOOT, 6);
        text(dc, bold, "×", close, INK, SL | DT_CENTER);
        let lock_color = if quick.target_valid { ICE } else { WARN };
        rounded(
            dc,
            rect(16, layout.header + 18, 24, layout.header + 26),
            lock_color,
            lock_color,
            8,
        );
        text(
            dc,
            tiny,
            tr(
                if quick.target_valid {
                    "已锁定 · 已记录本局读取"
                } else {
                    "锁定对象已离开"
                },
                if quick.target_valid {
                    "Locked · Session reading recorded"
                } else {
                    "Target unavailable"
                },
            ),
            rect(32, layout.header + 8, W - 15, layout.header + 36),
            lock_color,
            SL,
        );

        let id_y = layout.identity;
        identity_icon(dc, rect(15, id_y, 70, id_y + 62));
        text(
            dc,
            bold,
            &quick.name,
            rect(82, id_y, W - 15, id_y + 26),
            INK,
            SL,
        );
        let model = format!("{} {}", tr("模型", "Model"), quick.model);
        text(
            dc,
            tiny,
            &model,
            rect(82, id_y + 26, W - 15, id_y + 44),
            PALE,
            SL,
        );
        text(
            dc,
            small,
            &quick.appearance,
            rect(82, id_y + 44, W - 15, id_y + 64),
            ICE,
            SL,
        );
        let status = if quick.status.is_empty() {
            tr(
                if quick.target_valid {
                    "对象已锁定，选择操作。"
                } else {
                    "此对象已不可操作，请取消并重新瞄准。"
                },
                if quick.target_valid {
                    "Choose an action for the locked NPC."
                } else {
                    "Cancel and aim at a new NPC."
                },
            )
        } else {
            &quick.status
        };
        text(
            dc,
            tiny,
            status,
            rect(15, id_y + 68, W - 15, layout.first - 3),
            if quick.target_valid { PALE } else { WARN },
            DT_WORDBREAK,
        );

        for (i, (icon, title, detail)) in labels.into_iter().enumerate() {
            let r = layout.action(i);
            let valid = enabled(quick, i);
            let active = valid && selected == i;
            let inside = if active {
                ACTIVE
            } else if i == 2 {
                CANCEL
            } else {
                BUTTON
            };
            rounded(dc, r, if active { ICE } else { EDGE }, inside, 7);
            if active {
                rounded(
                    dc,
                    rect(r.left + 1, r.top + 3, r.left + 4, r.bottom - 3),
                    ICE,
                    ICE,
                    3,
                );
            }
            let color = if valid { INK } else { DIM };
            let icon_color = if valid { ICE } else { DIM };
            text(
                dc,
                body,
                icon,
                rect(r.left + 8, r.top, r.left + 45, r.bottom),
                icon_color,
                SL | DT_CENTER,
            );
            let mid = (r.top + r.bottom) / 2;
            text(
                dc,
                middle_bold,
                title,
                rect(r.left + 52, r.top + 2, r.right - 45, mid + 2),
                color,
                SL,
            );
            text(
                dc,
                tiny,
                detail,
                rect(r.left + 52, mid, r.right - 36, r.bottom - 1),
                if valid { PALE } else { DIM },
                SL,
            );
            if i == 2 {
                let badge = rect(r.right - 42, mid - 11, r.right - 9, mid + 11);
                rounded(dc, badge, EDGE, FOOT, 5);
                text(dc, tiny, "Esc", badge, PALE, SL | DT_CENTER);
            } else {
                text(
                    dc,
                    medium,
                    "›",
                    rect(r.right - 27, r.top, r.right - 8, r.bottom),
                    color,
                    SL | DT_CENTER,
                );
            }
        }
        fill(dc, rect(1, layout.foot(), W - 1, layout.h - 1), FOOT);
        fill(dc, rect(1, layout.foot(), W - 1, layout.foot() + 1), EDGE);
        text(
            dc,
            tiny,
            tr("↑ ↓  选择", "↑ ↓  Select"),
            rect(15, layout.foot(), 160, layout.h),
            PALE,
            SL,
        );
        text(
            dc,
            tiny,
            tr("Enter  确认", "Enter  Confirm"),
            rect(171, layout.foot(), W - 14, layout.h),
            PALE,
            SL | DT_RIGHT,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(height: i32) -> Frame {
        Frame {
            height,
            mode: Mode::NpcQuick,
            npc_quick: Some(NpcQuickFrame {
                name: "蓝帽路人".into(),
                model: "71458D0B04B43BE6".into(),
                appearance: "蓝帽 / 浅蓝上衣".into(),
                status: "对象已锁定，选择操作。".into(),
                target_valid: true,
                selected: 0,
            }),
            ..Default::default()
        }
    }

    fn center(r: RECT) -> (i32, i32) {
        ((r.left + r.right) / 2, (r.top + r.bottom) / 2)
    }

    #[test]
    fn compact_and_large_quick_controls_match_hit_bounds() {
        for (w, h) in [
            (480, 360),
            (960, 620),
            (1280, 720),
            (1440, 900),
            (1920, 1080),
            (2560, 1440),
        ] {
            let layout = QuickLayout::new(h);
            let mut frame = sample(h);
            let [x, y, pw, ph] = place(w, h, h);
            assert!(x >= 0 && y >= 0 && x + pw <= w && y + ph <= h);
            assert!(pw < w && ph < h);
            assert!(layout.action(2).bottom < layout.foot());
            let point = |r| {
                let (x, y) = center(r);
                super::super::target(&frame, x, y)
            };
            for i in 0..3 {
                assert_eq!(point(layout.action(i)), Some(Target::NpcQuick(i)));
            }
            assert_eq!(point(layout.close()), Some(Target::NpcQuick(2)));
            assert_eq!(
                point(rect(0, layout.identity, 70, layout.identity + 62)),
                None
            );
            frame.npc_quick.as_mut().unwrap().target_valid = false;
            let point = |r| {
                let (x, y) = center(r);
                super::super::target(&frame, x, y)
            };
            assert_eq!(point(layout.action(0)), None);
            assert_eq!(point(layout.action(1)), None);
            assert_eq!(point(layout.action(2)), Some(Target::NpcQuick(2)));
        }
        assert_eq!(dimensions(1080), (330, 448));
        assert_eq!(window_size(1920, 1080, 1080), (330, 448));
        assert_eq!(window_size(1280, 720, 720), (310, 395));
    }

    fn snapshot(frame: &Frame, name: &str) {
        let (w, h) = super::super::test_dimensions(frame);
        // SAFETY: 测试独占离屏 DC 与 DIB，完成采样及写入后释放所有对象。
        unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            assert!(!dc.is_null());
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = w;
            info.bmiHeader.biHeight = -h;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            let mut address = std::ptr::null_mut();
            let bitmap = CreateDIBSection(
                dc,
                &info,
                DIB_RGB_COLORS,
                &mut address,
                std::ptr::null_mut(),
                0,
            );
            assert!(!bitmap.is_null() && !address.is_null());
            let old = SelectObject(dc, bitmap);
            assert!(super::super::render_panel(dc, frame, w, h));
            GdiFlush();
            let layout = QuickLayout::new(frame.height);
            let (logical_w, logical_h) = dimensions(frame.height);
            let pixel = |row: usize| {
                GetPixel(
                    dc,
                    (W - 44) * w / logical_w,
                    (layout.action(row).top + 8) * h / logical_h,
                )
            };
            assert_ne!(
                pixel(0),
                pixel(if frame.npc_quick.as_ref().unwrap().target_valid {
                    1
                } else {
                    2
                })
            );
            if let Some(folder) =
                std::env::var_os("MANDYMENU_NPC_QUICK_SHOTS").map(std::path::PathBuf::from)
            {
                std::fs::create_dir_all(&folder).unwrap();
                let length = (w * h * 4) as usize;
                let mut file = Vec::with_capacity(length + 54);
                file.extend(b"BM");
                file.extend(((54 + length) as u32).to_le_bytes());
                file.extend([0u8; 4]);
                file.extend(54u32.to_le_bytes());
                file.extend(40u32.to_le_bytes());
                file.extend(w.to_le_bytes());
                file.extend((-h).to_le_bytes());
                file.extend(1u16.to_le_bytes());
                file.extend(32u16.to_le_bytes());
                file.extend([0u8; 24]);
                file.extend(std::slice::from_raw_parts(address.cast::<u8>(), length));
                std::fs::write(folder.join(name), file).unwrap();
            }
            SelectObject(dc, old);
            DeleteObject(bitmap);
            DeleteDC(dc);
        }
    }

    #[test]
    fn npc_quick_renders_focus_and_lost_target_at_native_sizes() {
        let frame = sample(1080);
        snapshot(&frame, "npc-quick-1080.bmp");
        let mut frame = sample(720);
        snapshot(&frame, "npc-quick-720.bmp");
        let quick = frame.npc_quick.as_mut().unwrap();
        quick.target_valid = false;
        quick.selected = 2;
        quick.status = "此对象已不可操作，请取消并重新瞄准。".into();
        snapshot(&frame, "npc-quick-lost-720.bmp");
    }
}
