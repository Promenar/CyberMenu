//! CyberMenu Direct2D 指令流与三套主题色板（A 曜石玻璃 / B 游戏原版融合 / C 战术目镜 HUD）。
#![allow(dead_code)]

use std::ffi::CString;
use std::path::Path;
use windows_sys::Win32::Foundation::{HWND, RECT};

pub(crate) const THEME_OBSIDIAN: u8 = 0; // 风格 A · 曜石玻璃
pub(crate) const THEME_VICE: u8 = 1;     // 风格 B · 游戏原版融合
pub(crate) const THEME_VISOR: u8 = 2;    // 风格 C · 战术目镜 HUD

pub(crate) const MENU_THEME_NAMES: [(&str, &str); 3] = [
    ("曜石玻璃", "Obsidian Glass"),
    ("游戏原版融合", "Vice Native"),
    ("战术目镜 HUD", "Tactical Visor HUD"),
];

pub(crate) const CMD_FILL_RECT: u8 = 0;
pub(crate) const CMD_STROKE_RECT: u8 = 1;
pub(crate) const CMD_FILL_ROUNDED: u8 = 2;
pub(crate) const CMD_STROKE_ROUNDED: u8 = 3;
pub(crate) const CMD_FILL_GRAD_H: u8 = 4;
pub(crate) const CMD_FILL_GRAD_V: u8 = 5;
pub(crate) const CMD_FILL_CHAMFER: u8 = 6;
pub(crate) const CMD_STROKE_CHAMFER: u8 = 7;
pub(crate) const CMD_LINE: u8 = 8;
pub(crate) const CMD_TEXT: u8 = 9;
pub(crate) const CMD_ICON: u8 = 10;
pub(crate) const CMD_IMAGE_FILE: u8 = 11;
pub(crate) const CMD_STAR: u8 = 12;
pub(crate) const CMD_CHEVRON: u8 = 13;
pub(crate) const CMD_LOUPE: u8 = 14;
pub(crate) const CMD_SHIELD_LOGO: u8 = 15;
pub(crate) const CMD_GRID: u8 = 16;
pub(crate) const CMD_PUSH_CLIP_RECT: u8 = 17;
pub(crate) const CMD_PUSH_CLIP_CHAMFER: u8 = 18;
pub(crate) const CMD_POP_CLIP: u8 = 19;
pub(crate) const CMD_CIRCLE: u8 = 20;
pub(crate) const CMD_DIAMOND: u8 = 21;
pub(crate) const CMD_CHECK: u8 = 22;

pub(crate) const FONT_BODY: u8 = 0;
pub(crate) const FONT_BOLD: u8 = 1;
pub(crate) const FONT_MEDIUM: u8 = 2;
pub(crate) const FONT_MEDIUM_BOLD: u8 = 3;
pub(crate) const FONT_SMALL: u8 = 4;
pub(crate) const FONT_TINY: u8 = 5;
pub(crate) const FONT_HEADING: u8 = 6;
pub(crate) const FONT_BRAND: u8 = 7;
pub(crate) const FONT_BRAND_VICE: u8 = 8;
pub(crate) const FONT_MONO: u8 = 9;
pub(crate) const FONT_MONO_SMALL: u8 = 10;
pub(crate) const FONT_MONO_LARGE: u8 = 11;

pub(crate) const ALIGN_LEFT: u8 = 0;
pub(crate) const ALIGN_CENTER: u8 = 1;
pub(crate) const ALIGN_RIGHT: u8 = 2;
pub(crate) const TEXT_WRAP: u8 = 1 << 4;

pub(crate) const CHAMFER_TL_BR: u8 = 0;
pub(crate) const CHAMFER_TR: u8 = 1;
pub(crate) const CHAMFER_ALL: u8 = 2;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct D2dCmd {
    pub kind: u8,
    pub flags: u8,
    pub extra: u8,
    pub pad: u8,
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub p0: f32,
    pub p1: f32,
    pub c0: u32,
    pub c1: u32,
    pub c2: u32,
    pub text_off: u32,
    pub text_len: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct MenuRenderParams {
    pub screen_x: i32,
    pub screen_y: i32,
    pub canvas_w: i32,
    pub canvas_h: i32,
    pub logical_w: f32,
    pub logical_h: f32,
    pub pad_x: f32,
    pub pad_y: f32,
    pub theme: u8,
    pub hud_subtheme: u8,
    pub anim_closing: u8,
    pub is_docked: u8,
    pub is_plain: u8,
    pub has_cursor: u8,
    pub drag_catch_alpha: u8,
    pub pad0: u8,
    pub anim_t: f32,
    pub cursor_x: f32,
    pub cursor_y: f32,
    pub accent_argb: u32,
    pub accent2_argb: u32,
    pub icons_a8: *const u8,
    pub icons_len: u32,
}

unsafe extern "C" {
    fn mandy_menu_d2d_present(
        hwnd_raw: *mut std::ffi::c_void,
        params: *const MenuRenderParams,
        cmds: *const D2dCmd,
        cmd_count: u32,
        text_blob: *const u8,
        text_blob_len: u32,
    ) -> i32;
    fn mandy_menu_d2d_release_hwnd(hwnd_raw: *mut std::ffi::c_void);
    fn mandy_menu_d2d_shutdown();
    fn mandy_menu_d2d_render_png(
        utf8_path: *const std::ffi::c_char,
        params: *const MenuRenderParams,
        cmds: *const D2dCmd,
        cmd_count: u32,
        text_blob: *const u8,
        text_blob_len: u32,
    ) -> i32;
}

pub(crate) const fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

pub(crate) fn with_alpha(c: u32, alpha: u8) -> u32 {
    (c & 0x00FF_FFFF) | ((alpha as u32) << 24)
}

pub(crate) fn mix_argb(from: u32, to: u32, level: u8) -> u32 {
    let t = u32::from(level);
    let ch = |shift: u32| {
        let a = (from >> shift) & 0xFF;
        let b = (to >> shift) & 0xFF;
        ((a * (255 - t) + b * t + 127) / 255) as u8
    };
    argb(ch(24), ch(16), ch(8), ch(0))
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ThemePalette {
    pub theme: u8,
    pub hud_subtheme: u8,
    pub panel_bg: u32,
    pub side_bg: u32,
    pub head_bg_a: u32,
    pub head_bg_b: u32,
    pub foot_bg: u32,
    pub card_bg: u32,
    pub card_hover: u32,
    pub sel_a: u32,
    pub sel_b: u32,
    pub sel_bar: u32,
    pub sel_ink: u32,
    pub sel_sub: u32,
    pub border_panel: u32,
    pub border_subtle: u32,
    pub border_ctrl: u32,
    pub border_hover: u32,
    pub border_focus: u32,
    pub ctrl_bg: u32,
    pub input_bg: u32,
    pub ink: u32,
    pub ink2: u32,
    pub ink3: u32,
    pub accent: u32,
    pub accent2: u32,
    pub accent_deep: u32,
    pub mint: u32,
    pub gold: u32,
    pub coral: u32,
    pub grid_line: u32,
    pub key_bg: u32,
    pub key_edge: u32,
    pub key_ink: u32,
    pub sel_key_bg: u32,
    pub sel_key_ink: u32,
    pub radius_panel: f32,
    pub radius_card: f32,
    pub radius_ctrl: f32,
    pub chamfer_panel: f32,
}

impl ThemePalette {
    pub(crate) fn for_theme(theme: u8, hud_subtheme: u8) -> Self {
        match theme {
            THEME_OBSIDIAN => Self {
                theme: THEME_OBSIDIAN,
                hud_subtheme,
                panel_bg: argb(242, 11, 16, 21),
                side_bg: argb(245, 8, 12, 16),
                head_bg_a: argb(248, 16, 23, 30),
                head_bg_b: argb(244, 11, 16, 22),
                foot_bg: argb(248, 8, 12, 16),
                card_bg: argb(214, 20, 30, 38),
                card_hover: argb(240, 30, 45, 56),
                sel_a: argb(242, 32, 64, 74),
                sel_b: argb(236, 18, 32, 40),
                sel_bar: argb(255, 123, 227, 238),
                sel_ink: argb(255, 245, 251, 255),
                sel_sub: argb(255, 185, 212, 223),
                border_panel: argb(72, 176, 216, 228),
                border_subtle: argb(40, 170, 210, 224),
                border_ctrl: argb(66, 170, 214, 228),
                border_hover: argb(128, 125, 224, 236),
                border_focus: argb(210, 125, 224, 236),
                ctrl_bg: argb(220, 24, 36, 44),
                input_bg: argb(225, 7, 11, 15),
                ink: argb(255, 241, 246, 249),
                ink2: argb(255, 185, 203, 213),
                ink3: argb(255, 124, 148, 163),
                accent: argb(255, 123, 227, 238),
                accent2: argb(255, 94, 224, 181),
                accent_deep: argb(255, 9, 26, 32),
                mint: argb(255, 94, 224, 181),
                gold: argb(255, 242, 201, 125),
                coral: argb(255, 242, 132, 130),
                grid_line: 0,
                key_bg: argb(42, 255, 255, 255),
                key_edge: argb(78, 190, 225, 238),
                key_ink: argb(255, 226, 240, 248),
                sel_key_bg: argb(62, 123, 227, 238),
                sel_key_ink: argb(255, 240, 252, 255),
                radius_panel: 12.0,
                radius_card: 8.0,
                radius_ctrl: 6.0,
                chamfer_panel: 0.0,
            },
            THEME_VICE => Self {
                theme: THEME_VICE,
                hud_subtheme,
                panel_bg: argb(242, 9, 10, 13),
                side_bg: argb(248, 6, 7, 9),
                head_bg_a: argb(250, 7, 8, 11),
                head_bg_b: argb(248, 9, 10, 13),
                foot_bg: argb(250, 6, 7, 9),
                card_bg: argb(226, 20, 21, 26),
                card_hover: argb(246, 38, 40, 48),
                sel_a: argb(255, 244, 245, 247),
                sel_b: argb(255, 234, 236, 240),
                sel_bar: argb(255, 255, 94, 168),
                sel_ink: argb(255, 9, 10, 13),
                sel_sub: argb(255, 60, 64, 73),
                border_panel: argb(56, 255, 255, 255),
                border_subtle: argb(30, 255, 255, 255),
                border_ctrl: argb(58, 255, 255, 255),
                border_hover: argb(122, 255, 255, 255),
                border_focus: argb(255, 255, 255, 255),
                ctrl_bg: argb(232, 26, 27, 33),
                input_bg: argb(238, 5, 6, 8),
                ink: argb(255, 245, 246, 248),
                ink2: argb(255, 196, 199, 206),
                ink3: argb(255, 134, 139, 150),
                accent: argb(255, 255, 255, 255),
                accent2: argb(255, 255, 120, 184),
                accent_deep: argb(255, 9, 10, 13),
                mint: argb(255, 102, 227, 184),
                gold: argb(255, 255, 190, 107),
                coral: argb(255, 255, 107, 122),
                grid_line: 0,
                key_bg: argb(255, 236, 238, 242),
                key_edge: argb(255, 236, 238, 242),
                key_ink: argb(255, 10, 11, 14),
                sel_key_bg: argb(255, 9, 10, 13),
                sel_key_ink: argb(255, 244, 245, 247),
                radius_panel: 2.0,
                radius_card: 2.0,
                radius_ctrl: 2.0,
                chamfer_panel: 0.0,
            },
            _ => {
                // 风格 C · 战术目镜 HUD（NEURAL OS），严格同步 ESP v3.7 四套子主题
                match hud_subtheme {
                    2 => Self {
                        // Kiroshi 霓虹
                        theme: THEME_VISOR,
                        hud_subtheme,
                        panel_bg: argb(240, 14, 10, 20),
                        side_bg: argb(246, 10, 7, 15),
                        head_bg_a: argb(246, 14, 34, 44),
                        head_bg_b: argb(242, 16, 11, 24),
                        foot_bg: argb(248, 10, 7, 15),
                        card_bg: argb(222, 22, 16, 32),
                        card_hover: argb(244, 34, 24, 48),
                        sel_a: argb(236, 12, 64, 78),
                        sel_b: argb(240, 22, 14, 34),
                        sel_bar: argb(255, 5, 217, 232),
                        sel_ink: argb(255, 245, 252, 255),
                        sel_sub: argb(255, 166, 220, 235),
                        border_panel: argb(145, 5, 217, 232),
                        border_subtle: argb(52, 5, 217, 232),
                        border_ctrl: argb(92, 5, 217, 232),
                        border_hover: argb(178, 5, 217, 232),
                        border_focus: argb(255, 5, 217, 232),
                        ctrl_bg: argb(225, 22, 16, 34),
                        input_bg: argb(235, 8, 6, 14),
                        ink: argb(255, 239, 246, 252),
                        ink2: argb(255, 178, 198, 216),
                        ink3: argb(255, 118, 136, 160),
                        accent: argb(255, 5, 217, 232),
                        accent2: argb(255, 252, 238, 10),
                        accent_deep: argb(255, 8, 14, 20),
                        mint: argb(255, 252, 238, 10),
                        gold: argb(255, 252, 238, 10),
                        coral: argb(255, 255, 42, 109),
                        grid_line: argb(14, 5, 217, 232),
                        key_bg: argb(30, 5, 217, 232),
                        key_edge: argb(95, 5, 217, 232),
                        key_ink: argb(255, 5, 217, 232),
                        sel_key_bg: argb(54, 5, 217, 232),
                        sel_key_ink: argb(255, 240, 252, 255),
                        radius_panel: 0.0,
                        radius_card: 0.0,
                        radius_ctrl: 0.0,
                        chamfer_panel: 14.0,
                    },
                    3 => Self {
                        // 潜行信标
                        theme: THEME_VISOR,
                        hud_subtheme,
                        panel_bg: argb(238, 9, 13, 12),
                        side_bg: argb(245, 6, 10, 9),
                        head_bg_a: argb(244, 14, 34, 27),
                        head_bg_b: argb(240, 9, 14, 13),
                        foot_bg: argb(246, 6, 10, 9),
                        card_bg: argb(218, 14, 22, 20),
                        card_hover: argb(242, 20, 34, 29),
                        sel_a: argb(236, 18, 56, 42),
                        sel_b: argb(240, 10, 22, 18),
                        sel_bar: argb(255, 72, 240, 164),
                        sel_ink: argb(255, 242, 255, 248),
                        sel_sub: argb(255, 160, 220, 192),
                        border_panel: argb(120, 72, 240, 164),
                        border_subtle: argb(46, 72, 240, 164),
                        border_ctrl: argb(76, 72, 240, 164),
                        border_hover: argb(165, 72, 240, 164),
                        border_focus: argb(255, 72, 240, 164),
                        ctrl_bg: argb(220, 14, 24, 21),
                        input_bg: argb(235, 6, 10, 9),
                        ink: argb(255, 236, 248, 242),
                        ink2: argb(255, 170, 204, 190),
                        ink3: argb(255, 108, 142, 130),
                        accent: argb(255, 72, 240, 164),
                        accent2: argb(255, 230, 195, 106),
                        accent_deep: argb(255, 5, 18, 13),
                        mint: argb(255, 72, 240, 164),
                        gold: argb(255, 230, 195, 106),
                        coral: argb(255, 255, 77, 94),
                        grid_line: argb(12, 72, 240, 164),
                        key_bg: argb(26, 72, 240, 164),
                        key_edge: argb(88, 72, 240, 164),
                        key_ink: argb(255, 72, 240, 164),
                        sel_key_bg: argb(52, 72, 240, 164),
                        sel_key_ink: argb(255, 242, 255, 248),
                        radius_panel: 0.0,
                        radius_card: 0.0,
                        radius_ctrl: 0.0,
                        chamfer_panel: 14.0,
                    },
                    _ => Self {
                        // 本体融合（0）与动能青（1）
                        theme: THEME_VISOR,
                        hud_subtheme,
                        panel_bg: argb(238, 10, 14, 20),
                        side_bg: argb(245, 7, 11, 16),
                        head_bg_a: argb(244, 14, 34, 46),
                        head_bg_b: argb(240, 10, 15, 22),
                        foot_bg: argb(246, 7, 11, 16),
                        card_bg: argb(218, 15, 22, 31),
                        card_hover: argb(242, 22, 34, 46),
                        sel_a: argb(238, 24, 56, 70),
                        sel_b: argb(240, 12, 24, 34),
                        sel_bar: argb(255, 66, 227, 255),
                        sel_ink: argb(255, 242, 251, 255),
                        sel_sub: argb(255, 158, 212, 227),
                        border_panel: argb(115, 66, 227, 255),
                        border_subtle: argb(44, 110, 215, 240),
                        border_ctrl: argb(78, 92, 220, 245),
                        border_hover: argb(165, 66, 227, 255),
                        border_focus: argb(255, 66, 227, 255),
                        ctrl_bg: argb(220, 15, 24, 34),
                        input_bg: argb(235, 6, 10, 15),
                        ink: argb(255, 237, 244, 250),
                        ink2: argb(255, 174, 195, 212),
                        ink3: argb(255, 110, 136, 158),
                        accent: argb(255, 66, 227, 255),
                        accent2: argb(255, 94, 240, 168),
                        accent_deep: argb(255, 5, 19, 26),
                        mint: argb(255, 94, 240, 168),
                        gold: argb(255, 255, 190, 61),
                        coral: argb(255, 255, 66, 90),
                        grid_line: argb(12, 66, 227, 255),
                        key_bg: argb(26, 66, 227, 255),
                        key_edge: argb(86, 66, 227, 255),
                        key_ink: argb(255, 66, 227, 255),
                        sel_key_bg: argb(52, 66, 227, 255),
                        sel_key_ink: argb(255, 242, 251, 255),
                        radius_panel: 0.0,
                        radius_card: 0.0,
                        radius_ctrl: 0.0,
                        chamfer_panel: 14.0,
                    },
                }
            }
        }
    }
}

pub(crate) struct DrawList {
    pub cmds: Vec<D2dCmd>,
    pub text: Vec<u8>,
}

impl DrawList {
    pub(crate) fn new() -> Self {
        Self { cmds: Vec::with_capacity(512), text: Vec::with_capacity(4096) }
    }

    fn push_str(&mut self, s: &str) -> (u32, u32) {
        let off = self.text.len() as u32;
        self.text.extend_from_slice(s.as_bytes());
        (off, s.len() as u32)
    }

    pub(crate) fn fill_rect(&mut self, r: RECT, color: u32) {
        self.cmds.push(D2dCmd {
            kind: CMD_FILL_RECT,
            x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
            c0: color, ..Default::default()
        });
    }

    pub(crate) fn stroke_rect(&mut self, r: RECT, color: u32, width: f32) {
        self.cmds.push(D2dCmd {
            kind: CMD_STROKE_RECT,
            x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
            p0: width, c0: color, ..Default::default()
        });
    }

    pub(crate) fn fill_rounded(&mut self, r: RECT, radius: f32, color: u32) {
        if radius <= 0.5 {
            self.fill_rect(r, color);
        } else {
            self.cmds.push(D2dCmd {
                kind: CMD_FILL_ROUNDED,
                x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
                p0: radius, c0: color, ..Default::default()
            });
        }
    }

    pub(crate) fn stroke_rounded(&mut self, r: RECT, radius: f32, color: u32, width: f32) {
        if radius <= 0.5 {
            self.stroke_rect(r, color, width);
        } else {
            self.cmds.push(D2dCmd {
                kind: CMD_STROKE_ROUNDED,
                x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
                p0: radius, p1: width, c0: color, ..Default::default()
            });
        }
    }

    pub(crate) fn box_shape(&mut self, r: RECT, radius: f32, fill: u32, edge: u32) {
        self.fill_rounded(r, radius, fill);
        if (edge >> 24) > 0 {
            self.stroke_rounded(r, radius, edge, 1.0);
        }
    }

    pub(crate) fn fill_grad_h(&mut self, r: RECT, radius: f32, c0: u32, c1: u32, c2: u32) {
        self.cmds.push(D2dCmd {
            kind: CMD_FILL_GRAD_H,
            x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
            p0: radius, c0, c1, c2, ..Default::default()
        });
    }

    pub(crate) fn fill_grad_v(&mut self, r: RECT, radius: f32, c0: u32, c1: u32) {
        self.cmds.push(D2dCmd {
            kind: CMD_FILL_GRAD_V,
            x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
            p0: radius, c0, c1, ..Default::default()
        });
    }

    pub(crate) fn fill_chamfer(&mut self, r: RECT, cut: f32, mode: u8, c0: u32, c1: u32) {
        self.cmds.push(D2dCmd {
            kind: CMD_FILL_CHAMFER, flags: mode,
            x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
            p0: cut, c0, c1, ..Default::default()
        });
    }

    pub(crate) fn stroke_chamfer(&mut self, r: RECT, cut: f32, mode: u8, color: u32, width: f32) {
        self.cmds.push(D2dCmd {
            kind: CMD_STROKE_CHAMFER, flags: mode,
            x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
            p0: cut, p1: width, c0: color, ..Default::default()
        });
    }

    pub(crate) fn themed_card(&mut self, r: RECT, pal: &ThemePalette, fill0: u32, fill1: u32, edge: u32) {
        if pal.theme == THEME_VISOR {
            self.fill_chamfer(r, 8.0, CHAMFER_TR, fill0, fill1);
            if (edge >> 24) > 0 {
                self.stroke_chamfer(r, 8.0, CHAMFER_TR, edge, 1.0);
            }
        } else {
            if fill1 != 0 {
                self.fill_grad_h(r, pal.radius_card, fill0, fill1, 0);
            } else {
                self.fill_rounded(r, pal.radius_card, fill0);
            }
            if (edge >> 24) > 0 {
                self.stroke_rounded(r, pal.radius_card, edge, 1.0);
            }
        }
    }

    pub(crate) fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, color: u32, width: f32) {
        self.cmds.push(D2dCmd {
            kind: CMD_LINE, x0, y0, x1, y1, p0: width, c0: color, ..Default::default()
        });
    }

    pub(crate) fn text(&mut self, font: u8, s: &str, r: RECT, color: u32, align: u8) {
        if s.is_empty() { return; }
        let (off, len) = self.push_str(s);
        self.cmds.push(D2dCmd {
            kind: CMD_TEXT, flags: font, extra: align,
            x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
            c0: color, text_off: off, text_len: len, ..Default::default()
        });
    }

    pub(crate) fn text_wrap(&mut self, font: u8, s: &str, r: RECT, color: u32, align: u8) {
        self.text(font, s, r, color, align | TEXT_WRAP);
    }

    pub(crate) fn icon(&mut self, icon_id: u8, r: RECT, color: u32) {
        self.cmds.push(D2dCmd {
            kind: CMD_ICON, flags: icon_id,
            x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
            c0: color, ..Default::default()
        });
    }

    pub(crate) fn image_file(&mut self, path: &Path, r: RECT) {
        if let Some(s) = path.to_str() {
            let (off, len) = self.push_str(s);
            self.cmds.push(D2dCmd {
                kind: CMD_IMAGE_FILE,
                x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
                text_off: off, text_len: len, ..Default::default()
            });
        }
    }

    pub(crate) fn star(&mut self, cx: i32, cy: i32, size: f32, color: u32, filled: bool) {
        let h = size * 0.5;
        self.cmds.push(D2dCmd {
            kind: CMD_STAR, flags: u8::from(filled),
            x0: cx as f32 - h, y0: cy as f32 - h, x1: cx as f32 + h, y1: cy as f32 + h,
            p0: size, c0: color, ..Default::default()
        });
    }

    pub(crate) fn chevron(&mut self, r: RECT, next: bool, color: u32) {
        self.cmds.push(D2dCmd {
            kind: CMD_CHEVRON, flags: u8::from(next),
            x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
            p0: 4.5, c0: color, ..Default::default()
        });
    }

    pub(crate) fn loupe(&mut self, x: i32, y: i32, dia: f32, color: u32) {
        self.cmds.push(D2dCmd {
            kind: CMD_LOUPE, x0: x as f32, y0: y as f32, x1: x as f32 + dia, y1: y as f32 + dia,
            p0: dia, c0: color, ..Default::default()
        });
    }

    pub(crate) fn shield_logo(&mut self, r: RECT, color: u32) {
        self.cmds.push(D2dCmd {
            kind: CMD_SHIELD_LOGO,
            x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
            c0: color, ..Default::default()
        });
    }

    pub(crate) fn grid(&mut self, r: RECT, step: f32, color: u32) {
        if (color >> 24) == 0 { return; }
        self.cmds.push(D2dCmd {
            kind: CMD_GRID,
            x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
            p0: step, c0: color, ..Default::default()
        });
    }

    pub(crate) fn circle(&mut self, r: RECT, color: u32, stroke: Option<f32>) {
        self.cmds.push(D2dCmd {
            kind: CMD_CIRCLE, flags: u8::from(stroke.is_some()),
            x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
            p0: stroke.unwrap_or(0.0), c0: color, ..Default::default()
        });
    }

    pub(crate) fn diamond(&mut self, r: RECT, color: u32) {
        self.cmds.push(D2dCmd {
            kind: CMD_DIAMOND,
            x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
            c0: color, ..Default::default()
        });
    }

    pub(crate) fn check(&mut self, r: RECT, color: u32) {
        self.cmds.push(D2dCmd {
            kind: CMD_CHECK,
            x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
            c0: color, ..Default::default()
        });
    }

    pub(crate) fn push_clip_rect(&mut self, r: RECT) {
        self.cmds.push(D2dCmd {
            kind: CMD_PUSH_CLIP_RECT,
            x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
            ..Default::default()
        });
    }

    pub(crate) fn push_clip_chamfer(&mut self, r: RECT, cut: f32, mode: u8) {
        self.cmds.push(D2dCmd {
            kind: CMD_PUSH_CLIP_CHAMFER, flags: mode,
            x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32,
            p0: cut, ..Default::default()
        });
    }

    pub(crate) fn pop_clip(&mut self) {
        self.cmds.push(D2dCmd { kind: CMD_POP_CLIP, ..Default::default() });
    }

    pub(crate) fn present(&self, hwnd: HWND, params: &MenuRenderParams) -> bool {
        // SAFETY: 所有指针均在同步 FFI 调用期间有效且长度精确匹配。
        unsafe {
            mandy_menu_d2d_present(
                hwnd.cast(),
                params,
                self.cmds.as_ptr(),
                self.cmds.len() as u32,
                self.text.as_ptr(),
                self.text.len() as u32,
            ) != 0
        }
    }

    #[cfg(test)]
    pub(crate) fn render_png(&self, path: &Path, params: &MenuRenderParams) -> Result<(), i32> {
        let Some(utf8) = path.to_str() else { return Err(-99); };
        let Ok(cpath) = CString::new(utf8) else { return Err(-98); };
        // SAFETY: 同步离线渲染并写盘，所有缓冲区在调用期间有效。
        let rc = unsafe {
            mandy_menu_d2d_render_png(
                cpath.as_ptr(),
                params,
                self.cmds.as_ptr(),
                self.cmds.len() as u32,
                self.text.as_ptr(),
                self.text.len() as u32,
            )
        };
        if rc == 0 { Ok(()) } else { Err(rc) }
    }
}

pub(crate) fn release_hwnd(hwnd: HWND) {
    // SAFETY: 仅通知渲染引擎释放对应 HWND 的缓存 DIB/RT。
    unsafe { mandy_menu_d2d_release_hwnd(hwnd.cast()) };
}

pub(crate) fn shutdown() {
    // SAFETY: 仅在线程退出前释放 thread_local Direct2D 资源。
    unsafe { mandy_menu_d2d_shutdown() };
}
