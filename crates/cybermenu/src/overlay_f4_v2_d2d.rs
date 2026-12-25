//! CyberMenu v4 Direct2D 渲染实现（三套视觉主题：A 曜石玻璃 / B 游戏原版融合 / C 战术目镜 HUD）。
//! 与 overlay_f4_v2.rs 共用同一套逻辑坐标与命中边界，确保点击、Hover 与绘制 100% 像素对齐。
use super::*;
use crate::menu_d2d::{
    ALIGN_CENTER, ALIGN_LEFT, ALIGN_RIGHT, CHAMFER_TL_BR, CHAMFER_TR, DrawList, FONT_BODY,
    FONT_BOLD, FONT_BRAND, FONT_BRAND_VICE, FONT_HEADING, FONT_MEDIUM, FONT_MEDIUM_BOLD,
    FONT_MONO, FONT_MONO_LARGE, FONT_MONO_SMALL, FONT_SMALL, FONT_TINY, THEME_OBSIDIAN, THEME_VICE,
    THEME_VISOR, ThemePalette, argb, mix_argb, with_alpha,
};

fn draw_panel_shell(dl: &mut DrawList, pal: &ThemePalette, w: i32, h: i32) {
    let full = rect(0, 0, w, h);
    if pal.theme == THEME_VISOR {
        dl.fill_chamfer(full, pal.chamfer_panel, CHAMFER_TL_BR, pal.panel_bg, 0);
        dl.push_clip_chamfer(full, pal.chamfer_panel, CHAMFER_TL_BR);
        dl.grid(full, 28.0, pal.grid_line);
    } else {
        dl.fill_rounded(full, pal.radius_panel, pal.panel_bg);
        dl.push_clip_rect(full);
    }
}

fn finish_panel_shell(dl: &mut DrawList, pal: &ThemePalette, w: i32, h: i32) {
    dl.pop_clip();
    let full = rect(0, 0, w, h);
    if pal.theme == THEME_VISOR {
        dl.stroke_chamfer(full, pal.chamfer_panel, CHAMFER_TL_BR, pal.border_panel, 1.0);
    } else if pal.theme == THEME_OBSIDIAN {
        dl.stroke_rounded(full, pal.radius_panel, pal.border_panel, 1.0);
        dl.line(12.0, 1.0, (w - 12) as f32, 1.0, argb(42, 215, 245, 255), 1.0);
    } else {
        dl.stroke_rounded(full, pal.radius_panel, pal.border_panel, 1.0);
    }
}

fn draw_keycap(
    dl: &mut DrawList,
    pal: &ThemePalette,
    label: &str,
    area: RECT,
    selected_row: bool,
    level: u8,
) {
    let (bg, edge, ink) = if pal.theme == THEME_VICE && selected_row {
        (pal.sel_key_bg, pal.sel_key_bg, pal.sel_key_ink)
    } else if selected_row {
        (pal.sel_key_bg, pal.border_focus, pal.sel_key_ink)
    } else {
        (pal.key_bg, pal.key_edge, pal.key_ink)
    };
    let bg = if level < 255 { mix_argb(pal.panel_bg, bg, level) } else { bg };
    let edge = if level < 255 { mix_argb(pal.panel_bg, edge, level) } else { edge };
    let ink = if level < 255 { mix_argb(pal.panel_bg, ink, level) } else { ink };
    let r = if pal.theme == THEME_OBSIDIAN { 4.0 } else if pal.theme == THEME_VICE { 2.0 } else { 0.0 };
    dl.box_shape(area, r, bg, edge);
    let font = if pal.theme == THEME_VISOR { FONT_MONO_SMALL } else { FONT_TINY };
    dl.text(font, label, area, ink, ALIGN_CENTER);
}

fn draw_key_button(
    dl: &mut DrawList,
    pal: &ThemePalette,
    key: &str,
    label: &str,
    area: RECT,
    enabled: bool,
    hovered: bool,
) {
    let (bg, edge, ink) = if !enabled {
        (with_alpha(pal.ctrl_bg, 110), with_alpha(pal.border_subtle, 80), pal.ink3)
    } else if hovered {
        (pal.card_hover, pal.border_hover, pal.ink)
    } else {
        (pal.ctrl_bg, pal.border_ctrl, pal.ink2)
    };
    dl.box_shape(area, pal.radius_ctrl, bg, edge);
    let kw = (label_width(key, 11) + 12).max(24);
    let lw = label_width(label, 12);
    let x = ((area.left + area.right - kw - 7 - lw) / 2).max(area.left + 6);
    let cy = (area.top + area.bottom) / 2;
    draw_keycap(
        dl,
        pal,
        key,
        rect(x, cy - 10, x + kw, cy + 10),
        false,
        if enabled { 255 } else { 115 },
    );
    dl.text(
        FONT_SMALL,
        label,
        rect(x + kw + 7, area.top, area.right - 4, area.bottom),
        ink,
        ALIGN_LEFT,
    );
}

fn draw_action_button(
    dl: &mut DrawList,
    pal: &ThemePalette,
    area: RECT,
    title: &str,
    enabled: bool,
    primary: bool,
    hovered: bool,
    danger_or_gold: bool,
) {
    let (bg, edge, ink) = if !enabled {
        (with_alpha(pal.ctrl_bg, 95), with_alpha(pal.border_subtle, 70), pal.ink3)
    } else if primary {
        let fill = if hovered { pal.ink } else { pal.accent };
        (fill, fill, pal.accent_deep)
    } else if danger_or_gold {
        (
            with_alpha(pal.coral, if hovered { 58 } else { 28 }),
            with_alpha(pal.coral, if hovered { 210 } else { 115 }),
            pal.coral,
        )
    } else if hovered {
        (pal.card_hover, pal.border_hover, pal.ink)
    } else {
        (pal.ctrl_bg, pal.border_ctrl, pal.ink2)
    };
    dl.box_shape(area, pal.radius_ctrl, bg, edge);
    let font = if primary { FONT_MEDIUM_BOLD } else { FONT_SMALL };
    dl.text(font, title, area, ink, ALIGN_CENTER);
}

fn draw_header_bar(
    dl: &mut DrawList,
    pal: &ThemePalette,
    frame: &Frame,
    state: &F4Frame,
    hover: Option<Target>,
    w: i32,
    docked: bool,
) {
    let head = rect(0, 0, w, HEAD_H);
    dl.fill_grad_h(head, 0.0, pal.head_bg_a, pal.head_bg_b, 0);
    dl.line(0.0, (HEAD_H - 1) as f32, w as f32, (HEAD_H - 1) as f32, pal.border_subtle, 1.0);

    // 品牌徽章与 CyberMenu 标题（三套风格完全独立视觉身份）
    let logo_r = rect(18, 22, 42, 46);
    dl.shield_logo(logo_r, pal.accent);

    match pal.theme {
        THEME_OBSIDIAN => {
            dl.text(FONT_BRAND, "Cyber", rect(48, 16, 108, 52), pal.ink, ALIGN_LEFT);
            dl.text(FONT_BRAND, "Menu", rect(98, 16, 160, 52), pal.accent, ALIGN_LEFT);
            if !docked {
                let badge = rect(154, 25, 218, 44);
                dl.box_shape(badge, 4.0, with_alpha(pal.accent, 22), pal.border_subtle);
                dl.text(FONT_TINY, "Direct2D", badge, pal.ink2, ALIGN_CENTER);
            }
        }
        THEME_VICE => {
            dl.text(FONT_BRAND_VICE, "VICE", rect(48, 16, 100, 52), pal.ink, ALIGN_LEFT);
            dl.text(FONT_BRAND_VICE, "CONSOLE", rect(94, 16, 194, 52), pal.accent2, ALIGN_LEFT);
            if !docked {
                dl.text(FONT_MONO_SMALL, "CYBERMENU", rect(196, 24, 290, 46), pal.ink3, ALIGN_LEFT);
            }
        }
        _ => {
            let title = if docked { "NEURAL OS // CM" } else { "NEURAL OS // CYBERMENU" };
            dl.text(FONT_MONO_LARGE, title, rect(50, 18, if docked { 260 } else { 286 }, 52), pal.ink, ALIGN_LEFT);
            if !docked {
                let tag = rect(288, 25, 356, 44);
                dl.box_shape(tag, 0.0, with_alpha(pal.accent, 24), pal.border_ctrl);
                dl.text(FONT_MONO_SMALL, "SYS.LINK", tag, pal.accent, ALIGN_CENTER);

                // 5 维神经总线微指示（与 ESP v3.7 左翼 NEURAL OS 呼应）
                let bus = rect(372, 23, 514, 46);
                dl.box_shape(bus, 0.0, argb(115, 0, 0, 0), pal.border_subtle);
                dl.text(FONT_MONO_SMALL, "BUS", rect(378, 23, 412, 46), pal.ink3, ALIGN_LEFT);
                let pips = [
                    argb(255, 94, 240, 168),
                    argb(255, 255, 190, 61),
                    argb(255, 77, 184, 255),
                    argb(255, 110, 231, 255),
                    argb(255, 217, 107, 255),
                ];
                for (i, col) in pips.into_iter().enumerate() {
                    let px = 414 + i as i32 * 11;
                    dl.fill_rect(rect(px, 31, px + 6, 37), col);
                }
                dl.text(FONT_MONO_SMALL, "SYNC", rect(472, 23, 512, 46), pal.accent, ALIGN_LEFT);
            }
        }
    }

    // 主菜单顶栏「已开启 N」胶囊按钮（点击直达常用 -> 已开启）
    if !docked && state.npc.is_none() {
        let pill = ACTIVE_PILL;
        let hov = hover == Some(Target::ActivePill);
        let (bg, edge, ink) = if pal.theme == THEME_VICE {
            if hov {
                (pal.sel_a, pal.sel_a, pal.sel_ink)
            } else {
                (argb(24, 255, 255, 255), pal.border_ctrl, pal.ink)
            }
        } else {
            (
                with_alpha(pal.mint, if hov { 52 } else { 26 }),
                with_alpha(pal.mint, if hov { 215 } else { 110 }),
                pal.mint,
            )
        };
        dl.box_shape(pill, pal.radius_ctrl, bg, edge);
        let label = if pal.theme == THEME_VISOR {
            format!("ACTIVE {}", frame.active_count)
        } else if frame.english {
            format!("Active {}", frame.active_count)
        } else {
            format!("已开启 {}", frame.active_count)
        };
        let text_w = label_width(&label, if pal.theme == THEME_VISOR { 11 } else { 12 });
        let group_w = 6 + 8 + text_w;
        let gx = ((pill.left + pill.right - group_w) / 2).max(pill.left + 10);
        let dot = rect(gx, 32, gx + 6, 38);
        if pal.theme == THEME_VISOR {
            dl.diamond(dot, pal.mint);
        } else {
            dl.circle(dot, pal.mint, None);
        }
        dl.text(
            if pal.theme == THEME_VISOR { FONT_MONO_SMALL } else { FONT_SMALL },
            &label,
            rect(gx + 14, pill.top, pill.right - 6, pill.bottom),
            ink,
            ALIGN_LEFT,
        );
    }
}

fn draw_search_box(
    dl: &mut DrawList,
    pal: &ThemePalette,
    frame: &Frame,
    state: &F4Frame,
    area: RECT,
    hovered: bool,
    placeholder: &str,
) {
    let searching = state.search.is_some() || frame.catalog.as_ref().is_some_and(|cat| cat.searching);
    let edge = if searching {
        pal.accent
    } else if hovered {
        pal.border_hover
    } else {
        pal.border_ctrl
    };
    dl.box_shape(area, pal.radius_ctrl, pal.input_bg, edge);
    dl.loupe(area.left + 13, (area.top + area.bottom) / 2 - 5, 10.0, if searching { pal.accent } else { pal.ink3 });

    let query = state
        .search
        .as_deref()
        .or_else(|| frame.catalog.as_ref().map(|cat| cat.query.as_str()))
        .filter(|s| !s.is_empty());
    let right_limit = if searching { area.right - 10 } else { area.right - 58 };
    dl.text(
        FONT_SMALL,
        query.unwrap_or(placeholder),
        rect(area.left + 34, area.top, right_limit, area.bottom),
        if query.is_some() { pal.ink } else { pal.ink3 },
        ALIGN_LEFT,
    );
    if !searching {
        let cy = (area.top + area.bottom) / 2;
        draw_keycap(dl, pal, "Ctrl F", rect(area.right - 52, cy - 10, area.right - 8, cy + 10), false, 255);
    }
}

fn draw_switch_control(
    dl: &mut DrawList,
    pal: &ThemePalette,
    end: i32,
    cy: i32,
    on: bool,
    t_level: u8,
    selected: bool,
    english: bool,
) -> i32 {
    match pal.theme {
        THEME_VICE => {
            // 风格 B：GTA 原生方框「开 / 关」
            let r = rect(end - 46, cy - 11, end, cy + 11);
            let (bg, edge, ink) = if selected {
                if on {
                    (argb(255, 9, 10, 13), argb(255, 9, 10, 13), pal.mint)
                } else {
                    (argb(28, 0, 0, 0), argb(72, 0, 0, 0), argb(255, 68, 72, 80))
                }
            } else if on {
                (pal.mint, pal.mint, argb(255, 9, 10, 13))
            } else {
                (argb(22, 255, 255, 255), pal.border_ctrl, pal.ink3)
            };
            dl.box_shape(r, 2.0, bg, edge);
            let text = if on { if english { "ON" } else { "开" } } else if english { "OFF" } else { "关" };
            dl.text(FONT_MEDIUM_BOLD, text, r, ink, ALIGN_CENTER);
            r.left
        }
        THEME_VISOR => {
            // 风格 C：赛博能量段式开关 [● ON] / [IDLE]
            let r = rect(end - 56, cy - 11, end, cy + 11);
            let (bg, edge, ink) = if on {
                (with_alpha(pal.mint, 38), pal.mint, pal.mint)
            } else {
                (argb(128, 0, 0, 0), pal.border_ctrl, pal.ink3)
            };
            dl.box_shape(r, 0.0, bg, edge);
            dl.text(FONT_MONO_SMALL, if on { "● ON" } else { "IDLE" }, r, ink, ALIGN_CENTER);
            r.left
        }
        _ => {
            // 风格 A：顺滑胶囊开关
            let r = rect(end - 40, cy - 10, end, cy + 10);
            let track = mix_argb(argb(185, 70, 92, 104), with_alpha(pal.mint, 224), t_level);
            let edge = mix_argb(pal.border_ctrl, pal.mint, t_level);
            let knob = mix_argb(argb(255, 232, 244, 250), pal.accent_deep, t_level);
            dl.box_shape(r, 10.0, track, edge);
            let px = r.left + 3 + (20 * i32::from(t_level) + 127) / 255;
            dl.circle(rect(px, cy - 7, px + 14, cy + 7), knob, None);
            r.left
        }
    }
}

fn draw_row_d2d(
    dl: &mut DrawList,
    pal: &ThemePalette,
    frame: &Frame,
    state: &F4Frame,
    index: usize,
    row: &Row,
    switches: &[(String, u8)],
    level: u8,
    hover: Option<Target>,
) {
    let abs_idx = frame.first + index;
    let active = abs_idx == frame.picked;
    let hovered = !active
        && matches!(
            hover,
            Some(Target::Row(i) | Target::Key(i) | Target::Pin(i) | Target::Adjust(i, _)) if i == abs_idx
        );
    let tr = |cn, en| if frame.english { en } else { cn };
    let fade = |col| if level < 255 { mix_argb(pal.panel_bg, col, level) } else { col };
    let controls = frame.controls.get(index).copied().unwrap_or_default();
    let key = frame.row_keys.get(index).and_then(Option::as_deref);
    let area = row_bounds(state, index);
    let layout = RowLayout::new(area, row, controls, key);
    let y = layout.center;

    if hovered {
        let card = rect(area.left, area.top + 2, area.right, area.bottom - 2);
        dl.themed_card(card, pal, fade(pal.card_hover), 0, fade(pal.border_hover));
    } else if !active {
        dl.line(
            (area.left + 10) as f32,
            (area.bottom - 1) as f32,
            (area.right - 10) as f32,
            (area.bottom - 1) as f32,
            fade(pal.border_subtle),
            1.0,
        );
    }

    let ink = fade(if active {
        pal.sel_ink
    } else if row.enabled {
        pal.ink
    } else {
        pal.ink3
    });
    let sub_ink = fade(if active { pal.sel_sub } else { pal.ink2 });
    let label_left = area.left + 14;
    let label_end = layout.key.left - 10;
    let font = if active { FONT_BOLD } else { FONT_BODY };

    let tag = if state.wardrobe.is_some() {
        ""
    } else {
        state.tags.get(index).map_or("", String::as_str)
    };
    let tag_width = label_width(tag, 12).min((label_end - label_left) * 2 / 5);
    let tag_left = (label_left + label_width(&row.name, 14) + 14).min(label_end - tag_width);
    let end = if tag.is_empty() { label_end } else { tag_left - 8 };

    dl.text(font, &row.name, rect(label_left, area.top, end, area.bottom), ink, ALIGN_LEFT);
    if !tag.is_empty() {
        dl.text(
            if pal.theme == THEME_VISOR { FONT_MONO_SMALL } else { FONT_SMALL },
            tag,
            rect(tag_left, area.top, label_end, area.bottom),
            fade(if active { pal.sel_sub } else { pal.ink3 }),
            ALIGN_LEFT,
        );
    }

    if let Some(chord) = key {
        draw_keycap(dl, pal, chord, layout.key, active, level);
    }

    let pinned = state.pinned.get(index).copied().unwrap_or(false);
    if !state.appearance_preview || state.native_favoriteable.get(index).copied().unwrap_or(false) {
        let star_col = if pinned {
            if pal.theme == THEME_VICE && active { argb(255, 201, 123, 20) } else { pal.gold }
        } else if active {
            if pal.theme == THEME_VICE { argb(255, 92, 96, 106) } else { pal.accent }
        } else {
            pal.ink3
        };
        dl.star((layout.star.left + layout.star.right) / 2, y, 15.0, fade(star_col), pinned);
    }

    let (btn_bg, btn_edge, btn_ink) = if active && pal.theme == THEME_VICE {
        (argb(255, 9, 10, 13), argb(255, 9, 10, 13), argb(255, 255, 255, 255))
    } else if active {
        (with_alpha(pal.accent, 34), pal.border_focus, pal.accent)
    } else {
        (pal.ctrl_bg, pal.border_ctrl, pal.ink2)
    };

    let draw_pill = |dl: &mut DrawList, label: &str| {
        let end = layout.slot.right;
        let font_px = if active && pal.theme != THEME_VISOR { 14 } else { 12 };
        let width = (label_width(label, font_px) + 28).clamp(52, (end - layout.slot.left).max(52));
        let pill = rect(end - width, y - 13, end, y + 13);
        dl.box_shape(pill, pal.radius_ctrl, fade(btn_bg), fade(btn_edge));
        dl.text(
            if pal.theme == THEME_VISOR { FONT_MONO_SMALL } else if active { FONT_MEDIUM_BOLD } else { FONT_SMALL },
            label,
            pill,
            fade(btn_ink),
            ALIGN_CENTER,
        );
    };

    let hidden = state.hidden.get(index).copied().unwrap_or(false);
    let unavailable = !row.enabled && matches!(row.value.as_str(), "尚未开放" | "Unavailable");
    if hidden && !unavailable && state.search.is_none() && frame.tab == Some(SETTINGS_AREA) {
        draw_pill(dl, tr("恢复", "Restore"));
    } else if !row.enabled || controls == Control::Info {
        dl.text(FONT_SMALL, &row.value, layout.slot, sub_ink, ALIGN_RIGHT);
    } else {
        match controls {
            Control::Switch(on) | Control::SwitchWithStatus(on) => {
                let t = switches
                    .get(index)
                    .filter(|(name, _)| name == &row.name)
                    .map_or(if on { 255 } else { 0 }, |(_, p)| {
                        (u16::from(*p) * 255 / 248).min(255) as u8
                    });
                let sw_left = draw_switch_control(dl, pal, layout.slot.right, y, on, t, active, frame.english);
                let label = if matches!(controls, Control::SwitchWithStatus(_)) && !row.value.is_empty() {
                    row.value.as_str()
                } else if pal.theme != THEME_OBSIDIAN {
                    ""
                } else if on {
                    tr("开启", "On")
                } else {
                    tr("关闭", "Off")
                };
                if !label.is_empty() && sw_left > layout.slot.left + 18 {
                    let col = if on {
                        if pal.theme == THEME_VICE && active { argb(255, 14, 118, 86) } else { pal.mint }
                    } else {
                        sub_ink
                    };
                    dl.text(
                        FONT_SMALL,
                        label,
                        rect(layout.slot.left, layout.slot.top, sw_left - 10, layout.slot.bottom),
                        fade(col),
                        ALIGN_RIGHT,
                    );
                }
            }
            Control::Value(value, count) => {
                for next in [false, true] {
                    let r = layout.adjust(next);
                    let adj_hov = hover == Some(Target::Adjust(abs_idx, next));
                    let bg = if adj_hov { pal.accent } else { btn_bg };
                    let edge = if adj_hov { pal.accent } else { btn_edge };
                    let chev = if adj_hov { pal.accent_deep } else { btn_ink };
                    dl.box_shape(r, pal.radius_ctrl, fade(bg), fade(edge));
                    dl.chevron(r, next, fade(chev));
                }
                let mut start = layout.slot.left + 34;
                if count > 3 {
                    let limit = if count == 28 { 24 } else { count - 1 };
                    let x = start + 8;
                    let fill = x + (value.min(limit) * 76 / limit.max(1)) as i32;
                    let track_bg = if pal.theme == THEME_VICE && active {
                        argb(68, 0, 0, 0)
                    } else {
                        pal.border_ctrl
                    };
                    let fill_col = if pal.theme == THEME_VICE && active {
                        argb(255, 9, 10, 13)
                    } else {
                        pal.accent
                    };
                    dl.fill_rounded(rect(x, y - 2, x + 76, y + 2), 2.0, fade(track_bg));
                    if fill > x {
                        dl.fill_rounded(rect(x, y - 2, fill, y + 2), 2.0, fade(fill_col));
                    }
                    dl.circle(rect(fill - 4, y - 4, fill + 4, y + 4), fade(fill_col), None);
                    start += 94;
                }
                let val_ink = if pal.theme == THEME_VICE && active {
                    pal.sel_ink
                } else if active {
                    pal.accent
                } else {
                    pal.ink
                };
                dl.text(
                    if pal.theme == THEME_VISOR { FONT_MONO_SMALL } else { FONT_MEDIUM_BOLD },
                    &row.value,
                    rect(start, layout.slot.top, layout.slot.right - 34, layout.slot.bottom),
                    fade(val_ink),
                    ALIGN_CENTER,
                );
            }
            Control::Sub => {
                let end = layout.slot.right;
                let label = row.value.trim_end_matches('›').trim();
                let label = if label.is_empty() { tr("进入", "Open") } else { label };
                let col = if active && pal.theme == THEME_VICE { pal.sel_ink } else { pal.accent };
                dl.chevron(rect(end - 16, layout.slot.top, end, layout.slot.bottom), true, fade(col));
                dl.text(
                    FONT_MEDIUM_BOLD,
                    label,
                    rect(layout.slot.left, layout.slot.top, end - 22, layout.slot.bottom),
                    fade(col),
                    ALIGN_RIGHT,
                );
            }
            Control::Stop => draw_pill(dl, tr("停止", "Stop")),
            Control::Run if frame.catalog.as_ref().is_some_and(|cat| cat.back) => {
                draw_pill(dl, tr("发放", "Give"));
            }
            Control::Run => {
                let txt = if row.value.is_empty() {
                    if pal.theme == THEME_VISOR { "EXEC" } else { tr("执行", "Run") }
                } else if pal.theme == THEME_VISOR && matches!(row.value.as_str(), "执行" | "Run") {
                    "EXEC"
                } else {
                    &row.value
                };
                draw_pill(dl, txt);
            }
            Control::Info => {}
        }
    }
}

fn draw_focus_bar(dl: &mut DrawList, pal: &ThemePalette, bounds: RECT, level: u8) {
    let fade = |col| if level < 255 { mix_argb(pal.panel_bg, col, level) } else { col };
    let card = rect(bounds.left, bounds.top + 2, bounds.right, bounds.bottom - 2);
    dl.themed_card(card, pal, fade(pal.sel_a), fade(pal.sel_b), fade(pal.border_focus));
    let bar_top = if pal.theme == THEME_VICE { card.top } else { card.top + 5 };
    let bar_bot = if pal.theme == THEME_VICE { card.bottom } else { card.bottom - 5 };
    dl.fill_rect(rect(card.left, bar_top, card.left + 3, bar_bot), fade(pal.sel_bar));
}

fn draw_footer_d2d(dl: &mut DrawList, pal: &ThemePalette, frame: &Frame, hover: Option<Target>) {
    let tr = |cn, en| if frame.english { en } else { cn };
    dl.fill_rect(rect(0, FOOT_TOP, WIDTH, 700), pal.foot_bg);
    dl.line(0.0, FOOT_TOP as f32, WIDTH as f32, FOOT_TOP as f32, pal.border_subtle, 1.0);
    draw_key_button(dl, pal, "Home", tr("关闭", "Close"), CLOSE, true, hover == Some(Target::Close));
    let mut x = CLOSE.left - 12;
    for (keys, label) in [
        (&["Esc"][..], tr("返回", "Back")),
        (&["Enter"][..], tr("确认", "Confirm")),
        (&["←", "→"][..], tr("调整", "Adjust")),
        (&["↑", "↓"][..], tr("选择", "Select")),
        (&["Tab"][..], tr("分组", "Group")),
        (&["Q", "E"][..], tr("分类", "Category")),
    ] {
        if frame.catalog.is_some() && keys == ["←", "→"] { continue; }
        let w = label_width(label, 12) + 4;
        dl.text(FONT_SMALL, label, rect(x - w, FOOT_TOP, x, 700), pal.ink3, ALIGN_RIGHT);
        x -= w + 4;
        for key in keys.iter().rev() {
            let kw = (label_width(key, 11) + 11).max(22);
            draw_keycap(dl, pal, key, rect(x - kw, 668, x, 688), false, 255);
            x -= kw + 4;
        }
        x -= 10;
    }
    let dot = rect(22, 675, 28, 681);
    if pal.theme == THEME_VISOR { dl.diamond(dot, pal.accent); } else { dl.circle(dot, pal.accent, None); }
    let status = if frame.note.is_empty() {
        frame.catalog.as_ref().map_or(
            tr("悬停预亮不抢键盘焦点 · 点击星标固定常用", "Hover highlights safely · Click star to pin"),
            |cat| if cat.origin.is_empty() { tr("准备就绪", "Ready") } else { cat.origin.as_str() },
        )
    } else {
        &frame.note
    };
    dl.text(
        if pal.theme == THEME_VISOR { FONT_MONO_SMALL } else { FONT_SMALL },
        status,
        rect(36, FOOT_TOP, x - 8, 700),
        pal.ink2,
        ALIGN_LEFT,
    );
}

fn draw_info_d2d(dl: &mut DrawList, pal: &ThemePalette, frame: &Frame, state: &F4Frame, hover: Option<Target>) {
    let tr = |cn, en| if frame.english { en } else { cn };
    dl.line(LEFT as f32, INFO_TOP as f32, RIGHT as f32, INFO_TOP as f32, pal.border_subtle, 1.0);
    let (hide, bind) = keyboard_tools(frame);
    let selected = frame.picked.checked_sub(frame.first).filter(|&i| i < visible_rows(state));
    let row = selected.and_then(|i| frame.rows.get(i));
    let outside = row.is_none() && (frame.total > 0 || !frame.rows.is_empty());
    let title = row.map_or(
        if outside { tr("选中项在列表外", "Selection outside view") } else { "" },
        |r| &r.name,
    );
    dl.text(FONT_BOLD, title, rect(LEFT + 12, 586, hide.left - 16, 611), pal.ink, ALIGN_LEFT);
    let info = if outside {
        tr("按 Enter 回到选中项，或点击可见行。", "Press Enter to show the selected row, or click a visible row.")
    } else {
        &frame.detail
    };
    let mut detail = info.replace("\n\n", " · ").replace('\n', " · ");
    if !frame.persistence.is_empty() && row.is_some() && !detail.contains(&frame.persistence) {
        if !detail.is_empty() { detail.push_str(" · "); }
        detail.push_str(&frame.persistence);
    }
    dl.text_wrap(FONT_SMALL, &detail, rect(LEFT + 12, 613, hide.left - 16, FOOT_TOP - 4), pal.ink2, ALIGN_LEFT);

    let hidden = selected.and_then(|i| state.hidden.get(i)).copied().unwrap_or(false);
    draw_key_button(
        dl, pal, "H",
        if hidden { tr("恢复", "Restore") } else { tr("归档", "Archive") },
        hide, state.hide_enabled, matches!(hover, Some(Target::Hide(_))),
    );
    let bound = frame.shortcut.as_ref().is_some_and(|(_, b)| b.is_some());
    draw_key_button(
        dl, pal, "K",
        if bound { tr("修改快捷键", "Edit shortcut") } else { tr("设置快捷键", "Set shortcut") },
        bind, frame.shortcut.is_some(), matches!(hover, Some(Target::Configure(_))),
    );
    draw_footer_d2d(dl, pal, frame, hover);
}

fn draw_catalog_picture_d2d(dl: &mut DrawList, pal: &ThemePalette, path: Option<&std::path::Path>, area: RECT, english: bool) {
    dl.box_shape(area, pal.radius_ctrl, pal.input_bg, pal.border_subtle);
    let inner = rect(area.left + 2, area.top + 2, area.right - 2, area.bottom - 2);
    if let Some(p) = path {
        dl.image_file(p, inner);
    } else {
        dl.text(FONT_TINY, if english { "No preview" } else { "暂无缩略图" }, inner, pal.ink3, ALIGN_CENTER);
    }
}

fn draw_catalog_d2d(
    dl: &mut DrawList,
    pal: &ThemePalette,
    frame: &Frame,
    state: &F4Frame,
    cat: &CatalogFrame,
    hover: Option<Target>,
) {
    let tr = |cn, en| if frame.english { en } else { cn };
    // 顶部目录工具栏
    let back_hov = matches!(hover, Some(Target::Back | Target::CatalogBack));
    dl.box_shape(CAT_BACK, pal.radius_ctrl, if back_hov { pal.card_hover } else { pal.ctrl_bg }, if back_hov { pal.border_hover } else { pal.border_ctrl });
    dl.chevron(rect(CAT_BACK.left + 6, CAT_BACK.top, CAT_BACK.left + 20, CAT_BACK.bottom), false, pal.ink2);
    dl.text(FONT_SMALL, tr("返回", "Back"), rect(CAT_BACK.left + 20, CAT_BACK.top, CAT_BACK.right - 5, CAT_BACK.bottom), pal.ink, ALIGN_CENTER);

    let count_right = if cat.kind.is_some() { CAT_KIND.left - 12 } else { CAT_LIST.left - 12 };
    let count = if frame.balance.is_empty() { format!("{} {}", frame.total, tr("项", "entries")) } else { frame.balance.clone() };
    let count_left = (count_right - label_width(&count, 13) - 12).max(640);
    let title = if cat.back {
        frame.title.as_str()
    } else {
        match cat.kind {
            None => tr("载具目录", "Vehicle catalog"),
            Some(true) => tr("武器目录", "Weapon catalog"),
            Some(false) => tr("物品目录", "Item catalog"),
        }
    };
    dl.text(FONT_HEADING, title, rect(CAT_BACK.right + 12, 90, count_left - 12, 148), pal.ink, ALIGN_LEFT);
    dl.text(if pal.theme == THEME_VISOR { FONT_MONO_SMALL } else { FONT_SMALL }, &count, rect(count_left, 90, count_right, 148), pal.ink3, ALIGN_RIGHT);

    if let Some(weapons) = cat.kind {
        let kh = matches!(hover, Some(Target::CatalogKind(_)));
        dl.box_shape(CAT_KIND, pal.radius_ctrl, if kh { pal.card_hover } else { pal.ctrl_bg }, if kh { pal.border_hover } else { pal.border_ctrl });
        dl.text(FONT_SMALL, if weapons { tr("其他物品", "Other items") } else { tr("武器目录", "Weapons") }, CAT_KIND, pal.ink2, ALIGN_CENTER);
    }

    dl.box_shape(rect(CAT_LIST.left, CAT_LIST.top, CAT_GRID.right, CAT_GRID.bottom), pal.radius_ctrl, pal.input_bg, pal.border_ctrl);
    for (area, grid, label) in [(CAT_LIST, false, tr("列表", "List")), (CAT_GRID, true, tr("图片", "Images"))] {
        let active = grid == cat.grid;
        let hov = hover == Some(Target::CatalogMode(grid));
        if active {
            dl.fill_rounded(rect(area.left + 2, area.top + 2, area.right - 2, area.bottom - 2), (pal.radius_ctrl - 1.0).max(0.0), pal.sel_a);
        } else if hov {
            dl.fill_rounded(rect(area.left + 2, area.top + 2, area.right - 2, area.bottom - 2), (pal.radius_ctrl - 1.0).max(0.0), pal.card_hover);
        }
        dl.text(if active { FONT_MEDIUM_BOLD } else { FONT_SMALL }, label, area, if active { pal.sel_ink } else { pal.ink2 }, ALIGN_CENTER);
    }

    dl.line(LEFT as f32, 193.0, RIGHT as f32, 193.0, pal.border_subtle, 1.0);
    if !cat.back && !state.groups.is_empty() {
        for (r, next) in [(CAT_PREVIOUS, false), (CAT_NEXT, true)] {
            dl.box_shape(r, pal.radius_ctrl, pal.ctrl_bg, pal.border_ctrl);
            dl.chevron(r, next, pal.ink2);
        }
        for (i, area) in catalog_groups(state, cat) {
            let active = state.group == i;
            let hov = hover == Some(Target::Group(i));
            let (bg, edge, ink) = if active {
                (pal.sel_a, pal.border_focus, pal.sel_ink)
            } else if hov {
                (pal.card_hover, pal.border_hover, pal.ink)
            } else {
                (pal.ctrl_bg, pal.border_ctrl, pal.ink2)
            };
            dl.box_shape(area, pal.radius_ctrl, bg, edge);
            dl.text(if active { FONT_MEDIUM_BOLD } else { FONT_SMALL }, &state.groups[i], area, ink, ALIGN_CENTER);
        }
    }

    // 目录列表 / 图片卡片
    for (i, row) in frame.rows.iter().take(CAT_CAPACITY).enumerate() {
        let abs_idx = frame.first + i;
        let active = abs_idx == frame.picked;
        let hovered = !active && hover == Some(Target::Row(abs_idx));
        let key = frame.row_keys.get(i).and_then(Option::as_deref);
        let tile = CatalogTile::new(frame, cat, row, i, key);
        let area = tile.area;
        let tag = state.tags.get(i).filter(|t| !t.is_empty()).map_or(row.value.as_str(), String::as_str);
        let pinned = state.pinned.get(i).copied().unwrap_or(false);
        let pinnable = catalog_can_pin(state, i);

        if cat.grid {
            let (bg0, bg1, edge) = if active {
                (pal.sel_a, pal.sel_b, pal.border_focus)
            } else if hovered {
                (pal.card_hover, 0, pal.border_hover)
            } else {
                (pal.card_bg, 0, pal.border_subtle)
            };
            dl.themed_card(area, pal, bg0, bg1, edge);
            if let Some(photo) = tile.photo {
                draw_catalog_picture_d2d(dl, pal, cat.photos.get(i).and_then(Option::as_deref), photo, frame.english);
            }
            let title_ink = if active { pal.sel_ink } else if row.enabled { pal.ink } else { pal.ink3 };
            let meta_ink = if active { pal.sel_sub } else { pal.ink2 };
            dl.text(FONT_MEDIUM_BOLD, &row.name, tile.name, title_ink, ALIGN_LEFT);
            dl.text(FONT_TINY, tag, tile.meta, meta_ink, ALIGN_LEFT);
            dl.box_shape(tile.star, pal.radius_ctrl, with_alpha(pal.panel_bg, 195), pal.border_ctrl);
        } else {
            if active {
                draw_focus_bar(dl, pal, area, 255);
            } else if hovered {
                dl.themed_card(rect(area.left, area.top + 2, area.right, area.bottom - 2), pal, pal.card_hover, 0, pal.border_hover);
            } else {
                dl.line(area.left as f32, (area.bottom - 1) as f32, area.right as f32, (area.bottom - 1) as f32, pal.border_subtle, 1.0);
            }
            let title_ink = if active { pal.sel_ink } else if row.enabled { pal.ink } else { pal.ink3 };
            let meta_ink = if active { pal.sel_sub } else { pal.ink3 };
            dl.text(if active { FONT_BOLD } else { FONT_BODY }, &row.name, tile.name, title_ink, ALIGN_LEFT);
            dl.text(FONT_SMALL, tag, tile.meta, meta_ink, ALIGN_LEFT);
            if let Some(action) = tile.action {
                let (bg, edge, ink) = if active && pal.theme == THEME_VICE {
                    (argb(255, 9, 10, 13), argb(255, 9, 10, 13), argb(255, 255, 255, 255))
                } else if active {
                    (with_alpha(pal.accent, 34), pal.border_focus, pal.accent)
                } else {
                    (pal.ctrl_bg, pal.border_ctrl, if row.enabled { pal.ink } else { pal.ink3 })
                };
                dl.box_shape(action, pal.radius_ctrl, bg, edge);
                dl.text(FONT_TINY, catalog_action(frame, cat, row), action, ink, ALIGN_CENTER);
            }
        }
        if let (Some(k), Some(kr)) = (key, tile.key) {
            draw_keycap(dl, pal, k, kr, active && !cat.grid, 255);
        }
        let star_col = if !pinnable { pal.ink3 } else if pinned { pal.gold } else if active && !cat.grid && pal.theme == THEME_VICE { argb(255, 80, 84, 92) } else { pal.ink2 };
        dl.star((tile.star.left + tile.star.right) / 2, (tile.star.top + tile.star.bottom) / 2, 15.0, star_col, pinned && pinnable);
    }

    // 滚动条
    let total = frame.total.max(frame.first + frame.rows.len());
    if total > CAT_CAPACITY {
        let top = if cat.grid { CAT_CARD_TOP } else { CAT_ROW_TOP };
        let bottom = if cat.grid { CAT_CARD_TOP + CAT_CARD_HEIGHT * 2 + CAT_CARD_GAP } else { CAT_ROW_TOP + ROW * CAT_CAPACITY as i32 };
        let height = bottom - top;
        let thumb = (height * CAT_CAPACITY as i32 / total as i32).max(12);
        let y = top + (height - thumb) * frame.first.min(total - CAT_CAPACITY) as i32 / (total - CAT_CAPACITY) as i32;
        dl.fill_rounded(rect(1152, top, 1156, bottom), 2.0, pal.border_subtle);
        dl.fill_rounded(rect(1152, y, 1156, y + thumb), 2.0, with_alpha(pal.accent, 185));
    }

    if frame.rows.is_empty() {
        dl.text(FONT_BODY, tr("暂无匹配条目", "No matching entries"), rect(LEFT, 337, RIGHT, 376), pal.ink3, ALIGN_CENTER);
        draw_action_button(dl, pal, EMPTY, tr("搜索", "Search"), true, false, hover == Some(Target::CatalogQuery), false);
    }

    // 底部预览卡与操作按钮
    dl.line(LEFT as f32, CAT_PREVIEW as f32, RIGHT as f32, CAT_PREVIEW as f32, pal.border_ctrl, 1.0);
    draw_catalog_picture_d2d(dl, pal, cat.photo.as_deref(), rect(LEFT, 535, LEFT + 118, 642), frame.english);
    let fact_left = LEFT + 129;
    let fact_right = CAT_APPLY.left - 11;
    let step = (fact_right - fact_left + 8) / 3;
    for (i, (name, value)) in cat.facts.iter().enumerate() {
        let value = if value.is_empty() { tr("暂无信息", "No information") } else { value.as_str() };
        let x = fact_left + (i % 3) as i32 * step;
        let y = 536 + (i / 3) as i32 * 25;
        let end = (x + step - 9).min(fact_right);
        let label_end = x + label_width(name, 11).min(end - x - 49);
        dl.line(x as f32, (y + 24) as f32, end as f32, (y + 24) as f32, pal.border_subtle, 1.0);
        dl.text(FONT_TINY, name, rect(x, y, label_end + 4, y + 24), pal.ink3, ALIGN_LEFT);
        dl.text(FONT_TINY, value, rect(label_end + 6, y, end, y + 24), if matches!(value, "暂无信息" | "No information") { pal.ink3 } else { pal.ink }, ALIGN_RIGHT);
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
    draw_action_button(dl, pal, CAT_APPLY, action, apply_enabled, true, hover == Some(Target::CatalogApply), false);
    let bound = frame.shortcut.as_ref().is_some_and(|(_, b)| b.is_some());
    draw_key_button(dl, pal, "K", if bound { tr("修改快捷键", "Edit shortcut") } else { tr("设置快捷键", "Set shortcut") }, CAT_BIND, selected.is_some() && frame.shortcut.is_some(), matches!(hover, Some(Target::Configure(_))));
    let pin_enabled = selected.is_some_and(|(i, _)| catalog_can_pin(state, i));
    let pinned = selected.and_then(|(i, _)| state.pinned.get(i)).copied().unwrap_or(false);
    let pin_label = if pinned { if state.hide_enabled { tr("取消", "Unpin") } else { tr("取消固定", "Unpin") } } else { tr("固定", "Pin") };
    if state.hide_enabled {
        draw_key_button(dl, pal, "P", pin_label, catalog_pin_rect(state), pin_enabled, matches!(hover, Some(Target::Pin(_))));
        let hidden = selected.and_then(|(i, _)| state.hidden.get(i)).copied().unwrap_or(false);
        draw_key_button(dl, pal, "H", if hidden { tr("恢复", "Restore") } else { tr("隐藏", "Hide") }, CAT_HIDE, selected.is_some(), matches!(hover, Some(Target::Hide(_))));
    } else {
        draw_key_button(dl, pal, "P", pin_label, catalog_pin_rect(state), pin_enabled, matches!(hover, Some(Target::Pin(_))));
    }
}

fn draw_npc_history_d2d(dl: &mut DrawList, pal: &ThemePalette, frame: &Frame, npc: &NpcHistoryFrame, hover: Option<Target>) {
    let tr = |cn, en| if frame.english { en } else { cn };
    dl.box_shape(NPC_BACK, pal.radius_ctrl, if hover == Some(Target::Back) { pal.card_hover } else { pal.ctrl_bg }, pal.border_ctrl);
    dl.text(FONT_TINY, tr("‹ 角色", "‹ Characters"), NPC_BACK, pal.ink2, ALIGN_CENTER);
    dl.text(FONT_TINY, "›  NPC", rect(NPC_BACK.right + 7, NPC_BACK.top, 380, NPC_BACK.bottom), pal.ink3, ALIGN_LEFT);
    dl.text(FONT_HEADING, tr("NPC 读取与收藏", "NPC readings and favorites"), rect(LEFT, 124, NPC_BIND.left - 10, 154), pal.ink, ALIGN_LEFT);

    let chord = npc.shortcut.as_deref().unwrap_or(tr("未绑定", "Unbound"));
    draw_key_button(dl, pal, chord, tr("设置快捷键", "Set shortcut"), NPC_BIND, true, hover == Some(Target::NpcBind));

    for (area, favorites, label, count) in [
        (NPC_READINGS, false, tr("本局读取", "Session"), npc.read_count),
        (NPC_FAVORITES, true, tr("我的收藏", "Favorites"), npc.favorite_count),
    ] {
        let active = npc.favorites == favorites;
        let hov = hover == Some(Target::NpcTab(favorites));
        let (bg, edge, ink) = if active { (pal.sel_a, pal.border_focus, pal.sel_ink) } else if hov { (pal.card_hover, pal.border_hover, pal.ink) } else { (pal.ctrl_bg, pal.border_ctrl, pal.ink2) };
        dl.box_shape(area, pal.radius_ctrl, bg, edge);
        dl.text(if active { FONT_MEDIUM_BOLD } else { FONT_SMALL }, label, rect(area.left + 8, area.top, area.right - 34, area.bottom), ink, ALIGN_CENTER);
        let cbox = rect(area.right - 35, area.top + 6, area.right - 8, area.bottom - 6);
        dl.box_shape(cbox, pal.radius_ctrl, pal.input_bg, pal.border_subtle);
        dl.text(FONT_TINY, &count.to_string(), cbox, pal.accent, ALIGN_CENTER);
    }
    dl.text(FONT_TINY, if npc.favorites { tr("跨局保留", "Kept across sessions") } else { tr("重新进入游戏后清空", "Cleared when the game restarts") }, rect(480, 165, RIGHT, 199), pal.ink3, ALIGN_RIGHT);
    dl.line(LEFT as f32, 204.0, RIGHT as f32, 204.0, pal.border_subtle, 1.0);

    for (label, area, align) in [
        (tr("角色 / 模型", "Character / model"), rect(LEFT + 12, 205, 617, 238), ALIGN_LEFT),
        (tr("外观识别", "Appearance"), rect(625, 205, 900, 238), ALIGN_LEFT),
        (tr("读取状态", "Read status"), rect(906, 205, 1093, 238), ALIGN_LEFT),
        (tr("收藏", "Saved"), rect(1099, 205, 1148, 238), ALIGN_CENTER),
    ] {
        dl.text(FONT_TINY, label, area, pal.ink3, align);
    }

    for (i, row) in npc.rows.iter().take(NPC_ROWS).enumerate() {
        let area = npc_row_area(i);
        let abs_idx = frame.first + i;
        let active = abs_idx == frame.picked;
        let hovered = !active && hover == Some(Target::Row(abs_idx));
        if active {
            draw_focus_bar(dl, pal, area, 255);
        } else if hovered {
            dl.themed_card(rect(area.left, area.top + 2, area.right, area.bottom - 2), pal, pal.card_hover, 0, pal.border_hover);
        } else {
            dl.line(area.left as f32, (area.bottom - 1) as f32, area.right as f32, (area.bottom - 1) as f32, pal.border_subtle, 1.0);
        }
        let ink = if active { pal.sel_ink } else { pal.ink };
        let sub = if active { pal.sel_sub } else { pal.ink3 };
        dl.text(FONT_MEDIUM_BOLD, &row.name, rect(area.left + 12, area.top + 4, 617, area.top + 26), ink, ALIGN_LEFT);
        dl.text(FONT_MONO_SMALL, &row.model, rect(area.left + 12, area.top + 26, 617, area.bottom - 4), sub, ALIGN_LEFT);
        dl.text(FONT_SMALL, &row.appearance, rect(625, area.top, 900, area.bottom), if active { pal.sel_ink } else { pal.ink2 }, ALIGN_LEFT);
        dl.text(FONT_SMALL, &row.status, rect(906, area.top, 1093, area.bottom), sub, ALIGN_LEFT);
        let star = npc_star_area(area);
        dl.star((star.left + star.right) / 2, (star.top + star.bottom) / 2, 15.0, if row.favorite { pal.gold } else { sub }, row.favorite);
    }

    dl.line(LEFT as f32, NPC_DETAIL_TOP as f32, RIGHT as f32, NPC_DETAIL_TOP as f32, pal.border_ctrl, 1.0);
    if let Some(row) = &npc.selected {
        let avatar = rect(LEFT, 517, LEFT + 55, 590);
        dl.box_shape(avatar, pal.radius_card, pal.side_bg, pal.border_ctrl);
        dl.icon(2, rect(LEFT + 13, 536, LEFT + 43, 568), pal.ink2);
        let left = LEFT + 68;
        dl.text(FONT_BOLD, &row.name, rect(left, 514, NPC_SWITCH.left - 16, 540), pal.ink, ALIGN_LEFT);
        dl.text(FONT_MONO_SMALL, &format!("{} {}", tr("模型", "Model"), row.model), rect(left, 540, NPC_SWITCH.left - 16, 560), pal.accent, ALIGN_LEFT);
        let fav = if row.favorite {
            if row.favorite_name.is_empty() { tr("已收藏", "Saved").to_owned() } else { format!("{} · {}", tr("已收藏", "Saved"), row.favorite_name) }
        } else { tr("未收藏", "Not saved").to_owned() };
        for (i, (lbl, val)) in [(tr("可用外观", "Appearance"), row.appearance.as_str()), (tr("收藏状态", "Favorite"), fav.as_str())].into_iter().enumerate() {
            let y = 563 + i as i32 * 20;
            dl.text(FONT_TINY, lbl, rect(left, y, left + 92, y + 20), pal.ink3, ALIGN_LEFT);
            dl.text(FONT_SMALL, val, rect(left + 96, y, NPC_SWITCH.left - 16, y + 20), pal.ink2, ALIGN_LEFT);
        }
        draw_action_button(dl, pal, NPC_SWITCH, if row.live { tr("切换原对象", "Control original") } else { tr("切换角色", "Switch character") }, row.can_switch, true, matches!(hover, Some(Target::NpcSwitch(_))), false);
        draw_action_button(dl, pal, NPC_CLONE, if row.live { tr("克隆原对象", "Clone original") } else { tr("克隆", "Clone") }, row.can_clone, false, matches!(hover, Some(Target::NpcClone(_))), false);
        draw_action_button(dl, pal, NPC_FAVORITE, if row.favorite { tr("★ 取消收藏", "★ Remove") } else { tr("☆ 收藏", "☆ Save") }, row.can_favorite, false, matches!(hover, Some(Target::NpcFavorite(_))), false);
        draw_action_button(dl, pal, NPC_RENAME, tr("重命名收藏", "Rename favorite"), row.can_rename, false, matches!(hover, Some(Target::NpcRename(_))), false);
    } else {
        dl.text(FONT_BOLD, if npc.favorites { tr("暂无收藏", "No favorites yet") } else { tr("本局暂无读取记录", "No session readings yet") }, rect(LEFT, 330, RIGHT, 360), pal.ink2, ALIGN_CENTER);
    }
    draw_footer_d2d(dl, pal, frame, hover);
    if let Some(rename) = &npc.rename {
        let name = AppearanceNameFrame {
            native_limit: None,
            title: tr("重命名收藏", "Rename favorite").into(),
            description: npc.selected.as_ref().map_or_else(|| tr("修改收藏显示名称", "Change the display name").to_owned(), |r| format!("{} {} · {}", tr("模型", "Model"), r.model, r.appearance)),
            draft: rename.draft.clone(),
            message: rename.message.clone(),
        };
        draw_name_modal_d2d(dl, pal, frame, &name, hover);
    }
}

fn draw_name_modal_d2d(dl: &mut DrawList, pal: &ThemePalette, frame: &Frame, name: &AppearanceNameFrame, hover: Option<Target>) {
    let tr = |cn, en| if frame.english { en } else { cn };
    let (w, h) = dimensions(frame);
    dl.fill_rect(rect(0, 0, w, h), argb(180, 4, 7, 10));
    let moved = |area| name_rect(frame, area);
    let box_r = moved(NPC_RENAME_BOUNDS);
    if pal.theme == THEME_VISOR {
        dl.fill_chamfer(box_r, 12.0, CHAMFER_TL_BR, pal.panel_bg, 0);
        dl.stroke_chamfer(box_r, 12.0, CHAMFER_TL_BR, pal.border_panel, 1.0);
    } else {
        dl.box_shape(box_r, pal.radius_panel, pal.panel_bg, pal.border_panel);
        if pal.theme == THEME_VICE {
            dl.fill_rect(rect(box_r.left, box_r.top, box_r.right, box_r.top + 2), argb(255, 255, 255, 255));
        }
    }
    dl.text(FONT_HEADING, &name.title, moved(rect(394, 228, 786, 262)), pal.ink, ALIGN_LEFT);
    dl.text(FONT_SMALL, &name.description, moved(rect(394, 265, 786, 298)), pal.ink2, ALIGN_LEFT);
    dl.text(FONT_TINY, if name.native_limit.is_some() { tr("输入内容", "Input") } else { tr("显示名称", "Display name") }, moved(rect(394, 304, 786, 328)), pal.ink3, ALIGN_LEFT);
    let inp = moved(NPC_RENAME_INPUT);
    dl.box_shape(inp, pal.radius_ctrl, pal.input_bg, pal.accent);
    dl.text(FONT_BODY, &name.draft, rect(inp.left + 10, inp.top, inp.right - 10, inp.bottom), pal.ink, ALIGN_LEFT);
    if let Some(on) = frame.f4.as_ref().and_then(|f| f.wardrobe.as_ref()).and_then(|w| w.body_snapshot) {
        let r = moved(WARDROBE_BODY);
        dl.box_shape(r, pal.radius_ctrl, pal.ctrl_bg, if on { pal.accent } else { pal.border_ctrl });
        dl.text(FONT_SMALL, if on { tr("☑ 包含体型快照", "☑ Include body snapshot") } else { tr("☐ 包含体型快照", "☐ Include body snapshot") }, rect(r.left + 10, r.top, r.right - 6, r.bottom), pal.ink2, ALIGN_LEFT);
    } else {
        let limit = name.native_limit.unwrap_or(40);
        let hint = if frame.english { format!("Up to {limit} characters · Ctrl+V supported") } else { format!("最多 {limit} 字，支持 Ctrl+V 粘贴中文") };
        dl.text(FONT_TINY, if name.message.is_empty() { &hint } else { &name.message }, moved(rect(394, 377, 786, 406)), if name.message.is_empty() { pal.ink3 } else { pal.coral }, ALIGN_LEFT);
    }
    draw_action_button(dl, pal, moved(NPC_RENAME_CANCEL), tr("取消", "Cancel"), true, false, hover == Some(Target::NpcRenameCancel), false);
    draw_action_button(dl, pal, moved(NPC_RENAME_SAVE), if name.native_limit.is_some() { tr("确认", "Confirm") } else { tr("保存", "Save") }, true, true, hover == Some(Target::NpcRenameSave), false);
}

fn draw_swap_picker_d2d(dl: &mut DrawList, pal: &ThemePalette, frame: &Frame, picker: &SwapPickerFrame, hover: Option<Target>) {
    let tr = |zh, en| if frame.english { en } else { zh };
    dl.fill_rect(rect(0, 0, WIDTH, 700), argb(180, 4, 7, 10));
    if pal.theme == THEME_VISOR {
        dl.fill_chamfer(SWAP_PICKER, 12.0, CHAMFER_TL_BR, pal.panel_bg, 0);
        dl.stroke_chamfer(SWAP_PICKER, 12.0, CHAMFER_TL_BR, pal.border_panel, 1.0);
    } else {
        dl.box_shape(SWAP_PICKER, pal.radius_panel, pal.panel_bg, pal.border_panel);
    }
    let actor = if picker.lead == 0 { tr("露西亚", "Lucia") } else { tr("杰森", "Jason") };
    dl.text(FONT_HEADING, &format!("{actor} · {}", tr("选择外观模型", "Choose appearance model")), rect(397, 131, 783, 168), pal.ink, ALIGN_LEFT);
    dl.text(FONT_SMALL, tr("搜索角色", "Search characters"), rect(397, 168, 783, 192), pal.ink2, ALIGN_LEFT);
    dl.box_shape(SWAP_QUERY, pal.radius_ctrl, pal.input_bg, pal.accent);
    dl.loupe(411, 213, 10.0, pal.ink3);
    let prompt = picker.query.is_empty();
    dl.text(FONT_BODY, if prompt { tr("搜索模型名称或代号", "Search by name or ID") } else { picker.query.as_str() }, rect(431, 200, 742, 238), if prompt { pal.ink3 } else { pal.ink }, ALIGN_LEFT);
    if !prompt { dl.text(FONT_BODY, "×", SWAP_CLEAR, pal.ink2, ALIGN_CENTER); }
    dl.text(FONT_SMALL, tr("模型列表", "Model list"), rect(397, 250, 783, 276), pal.ink3, ALIGN_LEFT);
    dl.text(FONT_SMALL, &format!("{} {}", picker.count, tr("项", "models")), rect(397, 250, 783, 276), pal.ink3, ALIGN_RIGHT);
    dl.box_shape(rect(397, 278, 783, 483), pal.radius_ctrl, pal.side_bg, pal.border_ctrl);
    for (i, (name, id, selected)) in picker.rows.iter().enumerate() {
        let b = swap_picker_row(i);
        let hov = hover == Some(Target::SwapPickerChoice(i));
        if *selected {
            dl.box_shape(rect(b.left + 2, b.top + 1, b.right - 2, b.bottom - 1), pal.radius_ctrl, pal.sel_a, pal.border_focus);
        } else if hov {
            dl.box_shape(rect(b.left + 2, b.top + 1, b.right - 2, b.bottom - 1), pal.radius_ctrl, pal.card_hover, pal.border_hover);
        }
        dl.text(if *selected { FONT_MEDIUM_BOLD } else { FONT_BODY }, name, rect(b.left + 10, b.top, b.right - 142, b.bottom), if *selected { pal.sel_ink } else { pal.ink }, ALIGN_LEFT);
        dl.text(FONT_MONO_SMALL, id, rect(b.right - 138, b.top, b.right - 10, b.bottom), if *selected { pal.sel_sub } else { pal.ink3 }, ALIGN_RIGHT);
    }
    if picker.rows.is_empty() {
        dl.text(FONT_BODY, tr("没有匹配的模型", "No matching models"), rect(397, 278, 783, 324), pal.ink3, ALIGN_CENTER);
    }
    dl.text(FONT_TINY, tr("外观模型属于主角预设；已收藏 NPC 仍通过附身与克隆管理。", "NPC favorites remain in the entity control and clone workflow."), rect(397, 494, 783, 524), pal.ink3, ALIGN_LEFT);
    draw_action_button(dl, pal, SWAP_CANCEL, tr("取消", "Cancel"), true, false, hover == Some(Target::SwapPickerCancel), false);
    draw_action_button(dl, pal, SWAP_APPLY, tr("应用外观", "Apply model"), picker.selected.is_some(), true, hover == Some(Target::SwapPickerApply), false);
}

fn draw_body_slider_d2d(
    dl: &mut DrawList,
    pal: &ThemePalette,
    frame: &Frame,
    body: &BodySliderFrame,
    level: u8,
    focus_top: Option<i32>,
    hover: Option<Target>,
) {
    let tr = |zh, en| if frame.english { en } else { zh };
    draw_panel_shell(dl, pal, APPEARANCE_WIDTH, 700);
    draw_header_bar(dl, pal, frame, frame.f4.as_ref().unwrap(), hover, APPEARANCE_WIDTH, true);
    let title = if pal.theme == THEME_VISOR {
        if frame.english { "BODY // MORPH" } else { "BODY // 体型校准" }
    } else {
        tr("角色 / 体型调整", "Character / Body sliders")
    };
    dl.text(if pal.theme == THEME_VISOR { FONT_MONO } else { FONT_MEDIUM_BOLD }, title, rect(310, 16, 624, 54), pal.ink2, ALIGN_RIGHT);

    // 主角与保存态状态条
    dl.fill_rect(rect(0, HEAD_H, APPEARANCE_WIDTH, 120), pal.side_bg);
    dl.line(0.0, 120.0, APPEARANCE_WIDTH as f32, 120.0, pal.border_subtle, 1.0);
    let lead = if body.lead.is_empty() { tr("待读取", "Pending") } else { &body.lead };
    dl.text(FONT_BOLD, &format!("{} · {}", tr("当前主角", "Current protagonist"), lead), rect(16, 73, 390, 118), pal.ink, ALIGN_LEFT);
    let (st_text, st_col) = if !body.ready {
        (tr("暂不可调整", "Unavailable"), pal.gold)
    } else if body.dirty {
        (tr("未保存 · 实时预览", "Unsaved · Live preview"), pal.gold)
    } else {
        (tr("已保存", "Saved"), pal.mint)
    };
    dl.text(if pal.theme == THEME_VISOR { FONT_MONO_SMALL } else { FONT_SMALL }, st_text, rect(390, 73, 624, 118), st_col, ALIGN_RIGHT);

    // 5 部位标签
    for (i, name) in body.groups.iter().enumerate() {
        let area = body_group_area(i, body.groups.len());
        let active = i == body.group;
        let hov = hover == Some(Target::BodyGroup(i));
        let (bg, edge, ink) = if active {
            (pal.sel_a, pal.border_focus, pal.sel_ink)
        } else if hov {
            (pal.card_hover, pal.border_hover, pal.ink)
        } else {
            (pal.ctrl_bg, pal.border_ctrl, pal.ink2)
        };
        dl.box_shape(area, pal.radius_ctrl, bg, edge);
        dl.text(if active { FONT_MEDIUM_BOLD } else { FONT_SMALL }, name, area, ink, ALIGN_CENTER);
    }
    dl.line(16.0, 170.0, 624.0, 170.0, pal.border_subtle, 1.0);

    // 选中行高亮
    if let Some(local) = body.selected.checked_sub(body.first).filter(|&i| i < BODY_SLIDER_CAPACITY && body.selected < body.rows.len()) {
        let row = body_row_area(local);
        let top = focus_top.unwrap_or(row.top).clamp(BODY_ROWS_TOP, BODY_ROWS_BOTTOM - BODY_ROW_HEIGHT);
        draw_focus_bar(dl, pal, rect(row.left, top, row.right, top + BODY_ROW_HEIGHT), level);
    }

    // 滑块行
    for (i, row) in body.rows.iter().skip(body.first).take(BODY_SLIDER_CAPACITY).enumerate() {
        let area = body_row_area(i);
        let selected = body.first + i == body.selected;
        let hovered = !selected && matches!(hover, Some(Target::BodySliderValue(id, _) | Target::BodyReset(id)) if id == row.id);
        if hovered {
            dl.themed_card(rect(area.left, area.top + 2, area.right, area.bottom - 2), pal, pal.card_hover, 0, pal.border_hover);
        } else if !selected {
            dl.line((area.left + 8) as f32, (area.bottom - 1) as f32, (area.right - 8) as f32, (area.bottom - 1) as f32, pal.border_subtle, 1.0);
        }
        let enabled = body.ready && row.enabled;
        let center = (area.top + area.bottom) / 2;
        let thumb = body_slider_pixel(row, row.value);
        let track = rect(BODY_SLIDER_LEFT, center - 3, BODY_SLIDER_RIGHT + 1, center + 3);

        let name_ink = if selected { pal.sel_ink } else if enabled { pal.ink } else { pal.ink3 };
        dl.text(if selected { FONT_BOLD } else { FONT_MEDIUM_BOLD }, &row.name, rect(28, area.top, BODY_SLIDER_LEFT - 16, area.bottom), name_ink, ALIGN_LEFT);

        let track_bg = if selected && pal.theme == THEME_VICE { argb(56, 0, 0, 0) } else { with_alpha(pal.border_ctrl, 120) };
        let fill_col = if !enabled { pal.ink3 } else if selected && pal.theme == THEME_VICE { argb(255, 9, 10, 13) } else { pal.accent };
        dl.fill_rounded(track, 3.0, track_bg);
        if thumb > BODY_SLIDER_LEFT {
            dl.fill_rounded(rect(track.left, track.top, thumb + 1, track.bottom), 3.0, fill_col);
        }
        if row.min < 0 && row.max > 0 {
            let zero = body_slider_pixel(row, 0);
            let tick_col = if selected && pal.theme == THEME_VICE { argb(120, 9, 10, 13) } else { with_alpha(pal.ink2, 130) };
            dl.line(zero as f32, (center - 7) as f32, zero as f32, (center + 7) as f32, tick_col, 1.2);
        }
        dl.circle(rect(thumb - 7, center - 7, thumb + 7, center + 7), fill_col, None);

        let value = if row.value > 0 { format!("+{:.2}", row.value as f32 / 100.0) } else { format!("{:.2}", row.value as f32 / 100.0) };
        let num_col = if !enabled { pal.ink3 } else if selected && pal.theme == THEME_VICE { argb(255, 9, 10, 13) } else if row.value == 0 { pal.ink3 } else { pal.accent };
        dl.text(FONT_MONO, &value, rect(BODY_SLIDER_RIGHT + 10, area.top, 542, area.bottom), num_col, ALIGN_CENTER);

        let reset_r = body_reset_area(area);
        let reset_hov = hover == Some(Target::BodyReset(row.id));
        if selected && pal.theme == THEME_VICE {
            dl.box_shape(reset_r, 2.0, if reset_hov { argb(255, 9, 10, 13) } else { argb(24, 0, 0, 0) }, argb(76, 0, 0, 0));
            dl.text(FONT_SMALL, tr("重置", "Reset"), reset_r, if reset_hov { argb(255, 255, 255, 255) } else { argb(255, 24, 26, 30) }, ALIGN_CENTER);
        } else {
            draw_action_button(dl, pal, reset_r, tr("重置", "Reset"), enabled, false, reset_hov, false);
        }
    }

    let total = body.rows.len();
    if total > BODY_SLIDER_CAPACITY {
        let height = BODY_ROWS_BOTTOM - BODY_ROWS_TOP;
        let thumb = height * BODY_SLIDER_CAPACITY as i32 / total as i32;
        let at = BODY_ROWS_TOP + (height - thumb) * body.first.min(total - BODY_SLIDER_CAPACITY) as i32 / (total - BODY_SLIDER_CAPACITY) as i32;
        dl.fill_rounded(rect(620, BODY_ROWS_TOP, 624, BODY_ROWS_BOTTOM), 2.0, pal.border_subtle);
        dl.fill_rounded(rect(620, at, 624, at + thumb), 2.0, with_alpha(pal.accent, 195));
    }
    if body.rows.is_empty() {
        dl.text(FONT_BODY, tr("当前部位暂无可调整通道", "No sliders available for this group"), rect(16, 324, 624, 370), pal.ink3, ALIGN_CENTER);
    }

    dl.line(16.0, 566.0, 624.0, 566.0, pal.border_subtle, 1.0);
    dl.text(FONT_SMALL, &body.status, rect(20, 568, 624, 594), if body.ready { pal.ink2 } else { pal.gold }, ALIGN_LEFT);

    dl.fill_rect(rect(0, 596, APPEARANCE_WIDTH, FOOT_TOP), pal.side_bg);
    draw_action_button(dl, pal, BODY_RESET_ALL, tr("全部归零", "Reset all"), body.ready, false, hover == Some(Target::BodyResetAll), true);
    draw_action_button(dl, pal, BODY_CANCEL, tr("放弃修改", "Cancel"), true, false, hover == Some(Target::BodyCancel), false);
    draw_action_button(dl, pal, BODY_APPLY, tr("保存并应用", "Save & apply"), body.ready, true, hover == Some(Target::BodyApply), false);

    dl.fill_rect(rect(0, FOOT_TOP, APPEARANCE_WIDTH, 700), pal.foot_bg);
    dl.line(0.0, FOOT_TOP as f32, APPEARANCE_WIDTH as f32, FOOT_TOP as f32, pal.border_subtle, 1.0);
    draw_key_button(dl, pal, "Home", tr("关闭", "Close"), PREVIEW_CLOSE, true, hover == Some(Target::Close));
    dl.text(FONT_TINY, tr("Q / E 部位 · ↑ ↓ 选择 · ← → 调整 · 右键安全不误清", "Q/E Group · ↑↓ Select · ←→ Adjust · Right-click safe"), rect(16, 658, PREVIEW_CLOSE.left - 8, 678), pal.ink2, ALIGN_LEFT);
    dl.text(FONT_TINY, tr("Enter 保存并应用 · Esc 取消修改", "Enter Save & apply · Esc Cancel"), rect(16, 678, PREVIEW_CLOSE.left - 8, 696), pal.ink3, ALIGN_LEFT);

    finish_panel_shell(dl, pal, APPEARANCE_WIDTH, 700);
}

fn draw_wardrobe_d2d(
    dl: &mut DrawList,
    pal: &ThemePalette,
    frame: &Frame,
    state: &F4Frame,
    w: &crate::overlay::WardrobeFrame,
    switches: &[(String, u8)],
    level: u8,
    focus_top: Option<i32>,
    hover: Option<Target>,
) {
    let tr = |zh, en| if frame.english { en } else { zh };
    draw_panel_shell(dl, pal, 640, 820);
    draw_header_bar(dl, pal, frame, state, hover, 640, true);
    draw_search_box(dl, pal, frame, state, PREVIEW_SEARCH, hover == Some(Target::Search), tr("搜索名称或代号", "Search name or ID"));

    let back_hov = hover == Some(Target::Back);
    dl.box_shape(WARDROBE_BACK, pal.radius_ctrl, if back_hov { pal.card_hover } else { pal.ctrl_bg }, if back_hov { pal.border_hover } else { pal.border_ctrl });
    dl.text(FONT_SMALL, tr("‹ 返回", "‹ Back"), WARDROBE_BACK, pal.ink, ALIGN_CENTER);
    dl.text(if pal.theme == THEME_VISOR { FONT_MONO } else { FONT_BOLD }, &frame.title, rect(107, 73, 624, 104), pal.ink, ALIGN_LEFT);

    for (i, label) in [tr("服饰", "Clothes"), tr("发型", "Hair"), tr("妆容", "Makeup"), tr("预设", "Presets")].into_iter().enumerate() {
        let r = wardrobe_tab(i);
        let active = w.tab == i;
        let hov = hover == Some(Target::WardrobeTab(i));
        let (bg, edge, ink) = if active {
            (pal.sel_a, pal.border_focus, pal.sel_ink)
        } else if hov {
            (pal.card_hover, pal.border_hover, pal.ink)
        } else {
            (pal.ctrl_bg, pal.border_ctrl, pal.ink2)
        };
        dl.box_shape(r, pal.radius_ctrl, bg, edge);
        dl.text(if active { FONT_BOLD } else { FONT_MEDIUM }, label, r, ink, ALIGN_CENTER);
    }

    let actor = if w.actor.is_empty() { tr("当前角色 · 等待读取", "Current character · Reading").to_string() } else { format!("{} · {}", tr("当前角色", "Character"), w.actor) };
    dl.text(FONT_SMALL, &actor, rect(17, 156, 312, 199), pal.ink2, ALIGN_LEFT);
    if w.filters {
        for (i, label) in [tr("全部", "All"), tr("已穿", "Worn"), tr("收藏", "Saved")].into_iter().enumerate() {
            let r = wardrobe_filter(i);
            let active = w.filter == i;
            let hov = hover == Some(Target::WardrobeFilter(i));
            let (bg, edge, ink) = if active { (pal.sel_a, pal.border_focus, pal.sel_ink) } else if hov { (pal.card_hover, pal.border_hover, pal.ink) } else { (pal.ctrl_bg, pal.border_ctrl, pal.ink2) };
            dl.box_shape(r, pal.radius_ctrl, bg, edge);
            dl.text(if active { FONT_MEDIUM_BOLD } else { FONT_SMALL }, label, r, ink, ALIGN_CENTER);
        }
    }
    if w.categories.is_empty() {
        dl.text(FONT_TINY, tr("外观目录", "Appearance catalog"), rect(17, 204, 350, 229), pal.ink3, ALIGN_LEFT);
        dl.text(FONT_TINY, &format!("{} / {}", frame.first.saturating_add(frame.rows.len()), frame.total), rect(420, 204, 624, 229), pal.ink3, ALIGN_RIGHT);
    } else {
        for (i, (name, active)) in w.categories.iter().enumerate() {
            let r = wardrobe_category(i, w.categories.len());
            let hov = hover == Some(Target::WardrobeCategory(i));
            let (bg, edge, ink) = if *active { (pal.sel_a, pal.border_focus, pal.sel_ink) } else if hov { (pal.card_hover, pal.border_hover, pal.ink) } else { (pal.card_bg, pal.border_subtle, pal.ink2) };
            dl.box_shape(r, pal.radius_ctrl, bg, edge);
            dl.text(FONT_TINY, name, r, ink, ALIGN_CENTER);
        }
    }
    dl.line(16.0, 229.0, 624.0, 229.0, pal.border_subtle, 1.0);

    let visible = visible_rows(state);
    if let Some((_, target)) = focus_target(frame, state) {
        let r = row_bounds(state, 0);
        let top = focus_top.unwrap_or(target).clamp(r.top, r.top + ROW * visible.saturating_sub(1) as i32);
        draw_focus_bar(dl, pal, rect(r.left, top, r.right, top + ROW), level);
    }
    for (i, row) in frame.rows.iter().take(visible).enumerate() {
        draw_row_d2d(dl, pal, frame, state, i, row, switches, level, hover);
    }
    if frame.total > visible {
        let h = 350;
        let thumb = (h * visible as i32 / frame.total as i32).max(12);
        let at = 230 + (h - thumb) * frame.first.min(frame.total - visible) as i32 / (frame.total - visible) as i32;
        dl.fill_rounded(rect(626, 230, 630, 580), 2.0, pal.border_subtle);
        dl.fill_rounded(rect(626, at, 630, at + thumb), 2.0, with_alpha(pal.accent, 195));
    }
    if frame.rows.is_empty() {
        dl.text(FONT_BODY, tr("暂无匹配项目", "No matching items"), rect(24, 334, 616, 375), pal.ink2, ALIGN_CENTER);
        draw_action_button(dl, pal, PREVIEW_EMPTY, tr("返回", "Back"), true, false, hover == Some(Target::Empty), false);
    }

    dl.line(16.0, 585.0, 624.0, 585.0, pal.border_subtle, 1.0);
    let current = frame.picked.checked_sub(frame.first).and_then(|i| frame.rows.get(i));
    dl.text(FONT_BOLD, current.map_or("", |r| r.name.as_str()), rect(22, 592, 624, 618), pal.ink, ALIGN_LEFT);
    let detail_right = if w.preset_id.is_some() { 476 } else { 624 };
    dl.text_wrap(FONT_SMALL, &frame.detail.replace('\n', " · "), rect(22, 620, detail_right, 686), pal.ink2, ALIGN_LEFT);
    if w.preset_id.is_some() {
        draw_action_button(dl, pal, WARDROBE_BIND, tr("设置快捷键", "Set shortcut"), true, false, hover == Some(Target::WardrobeBind), false);
    }
    dl.line(16.0, 695.0, 624.0, 695.0, pal.border_subtle, 1.0);
    dl.text(FONT_SMALL, &state.receipt, rect(20, 700, 624, 728), pal.accent, ALIGN_LEFT);
    draw_action_button(dl, pal, WARDROBE_SAVE, tr("保存外观预设", "Save preset"), w.can_save, false, hover == Some(Target::WardrobeSave), false);
    draw_action_button(dl, pal, WARDROBE_CANCEL, tr("取消试穿", "Cancel preview"), w.can_cancel, false, hover == Some(Target::WardrobeCancel), false);
    draw_action_button(dl, pal, WARDROBE_KEEP, tr("确认本轮外观", "Keep appearance"), w.can_keep, true, hover == Some(Target::WardrobeKeep), false);

    dl.fill_rect(rect(0, 779, 640, 820), pal.foot_bg);
    dl.line(0.0, 779.0, 640.0, 779.0, pal.border_subtle, 1.0);
    draw_key_button(dl, pal, "Home", tr("关闭", "Close"), WARDROBE_CLOSE, true, hover == Some(Target::Close));
    dl.text(FONT_TINY, tr("Q/E 分类 · ↑↓ 选择 · ←→ 款式 · 右侧机位一键切换", "Q/E Tabs · ↑↓ Select · ←→ Variant · Right Camera Dock"), rect(16, 782, 520, 816), pal.ink2, ALIGN_LEFT);

    if let Some(name) = &state.appearance_name {
        draw_name_modal_d2d(dl, pal, frame, name, hover);
    }
    finish_panel_shell(dl, pal, 640, 820);
}

fn draw_appearance_preview_d2d(
    dl: &mut DrawList,
    pal: &ThemePalette,
    frame: &Frame,
    state: &F4Frame,
    switches: &[(String, u8)],
    level: u8,
    focus_top: Option<i32>,
    hover: Option<Target>,
) {
    if let Some(w) = &state.wardrobe {
        draw_wardrobe_d2d(dl, pal, frame, state, w, switches, level, focus_top, hover);
        return;
    }
    let tr = |zh, en| if frame.english { en } else { zh };
    let right = APPEARANCE_WIDTH - 16;
    draw_panel_shell(dl, pal, APPEARANCE_WIDTH, 700);
    draw_header_bar(dl, pal, frame, state, hover, APPEARANCE_WIDTH, true);
    draw_search_box(dl, pal, frame, state, PREVIEW_SEARCH, hover == Some(Target::Search), tr("搜索当前目录", "Search this catalog"));

    let bh = hover == Some(Target::Back);
    dl.box_shape(PREVIEW_BACK, pal.radius_ctrl, if bh { pal.card_hover } else { pal.ctrl_bg }, if bh { pal.border_hover } else { pal.border_ctrl });
    dl.text(FONT_SMALL, tr("‹ 返回", "‹ Back"), PREVIEW_BACK, pal.ink, ALIGN_CENTER);
    dl.text(FONT_BOLD, &frame.title, rect(PREVIEW_BACK.right + 12, 72, right - 5, 126), pal.ink, ALIGN_LEFT);
    dl.line(16.0, 128.0, right as f32, 128.0, pal.border_subtle, 1.0);

    if !state.receipt.is_empty() {
        let status = rect(16, ROW_START, right, ROW_START + 42);
        dl.themed_card(status, pal, pal.card_bg, 0, pal.border_ctrl);
        dl.text(FONT_SMALL, &state.receipt, rect(status.left + 12, status.top, status.right - 8, status.bottom), pal.accent, ALIGN_LEFT);
    }
    let visible = visible_rows(state);
    if let Some((_, target)) = focus_target(frame, state) {
        let area = row_bounds(state, 0);
        let top = focus_top.unwrap_or(target).clamp(area.top, area.top + ROW * visible.saturating_sub(1) as i32);
        draw_focus_bar(dl, pal, rect(area.left, top, area.right, top + ROW), level);
    }
    for (i, row) in frame.rows.iter().take(visible).enumerate() {
        draw_row_d2d(dl, pal, frame, state, i, row, switches, level, hover);
    }
    if frame.rows.is_empty() {
        let (label, action) = state.empty.as_ref().map(|(a, b)| (a.as_str(), b.as_str())).unwrap_or((tr("暂无匹配项目", "No matching entries"), tr("返回", "Back")));
        dl.text(FONT_BODY, label, rect(25, 334, right - 9, 375), pal.ink2, ALIGN_CENTER);
        draw_action_button(dl, pal, PREVIEW_EMPTY, action, true, false, hover == Some(Target::Empty), false);
    }
    dl.line(16.0, INFO_TOP as f32, right as f32, INFO_TOP as f32, pal.border_subtle, 1.0);
    let current = frame.picked.checked_sub(frame.first).and_then(|i| frame.rows.get(i));
    dl.text(FONT_BOLD, current.map_or("", |r| r.name.as_str()), rect(26, 582, right - 8, 608), pal.ink, ALIGN_LEFT);
    dl.text_wrap(FONT_SMALL, &frame.detail.replace('\n', " · "), rect(26, 610, right - 8, 651), pal.ink2, ALIGN_LEFT);
    dl.fill_rect(rect(0, FOOT_TOP, APPEARANCE_WIDTH, 700), pal.foot_bg);
    dl.line(0.0, FOOT_TOP as f32, APPEARANCE_WIDTH as f32, FOOT_TOP as f32, pal.border_subtle, 1.0);
    draw_key_button(dl, pal, "Home", tr("关闭", "Close"), PREVIEW_CLOSE, true, hover == Some(Target::Close));
    dl.text(FONT_TINY, tr("↑ ↓ 选择 · ← → 调整 · Enter 确认 · Esc 返回", "↑↓ Select · ←→ Adjust · Enter Confirm · Esc Back"), rect(20, FOOT_TOP, PREVIEW_CLOSE.left - 7, 700), pal.ink2, ALIGN_LEFT);
    if let Some(name) = &state.appearance_name {
        draw_name_modal_d2d(dl, pal, frame, name, hover);
    }
    finish_panel_shell(dl, pal, APPEARANCE_WIDTH, 700);
}

pub(super) fn draw_dial_d2d(dl: &mut DrawList, pal: &ThemePalette, frame: &Frame, index: usize, values: &[String], hover: Option<Target>) {
    let d = Dial::new(values.len());
    let tr = |cn, en| if frame.english { en } else { cn };
    let top = d.top;
    let card = rect(336, top, 844, d.bottom);
    if pal.theme == THEME_VISOR {
        dl.fill_chamfer(card, 12.0, CHAMFER_TL_BR, pal.panel_bg, 0);
        dl.stroke_chamfer(card, 12.0, CHAMFER_TL_BR, pal.border_panel, 1.0);
    } else {
        dl.box_shape(card, pal.radius_panel, pal.panel_bg, pal.border_panel);
    }
    let title = frame.picked.checked_sub(frame.first).and_then(|i| frame.rows.get(i)).map_or(tr("选择数值", "Select value"), |r| r.name.as_str());
    dl.text(FONT_HEADING, title, rect(362, top + 18, 818, top + 58), pal.ink, ALIGN_LEFT);
    let banner = rect(362, top + 68, 818, top + 122);
    dl.themed_card(banner, pal, pal.card_bg, 0, pal.border_ctrl);
    let label = |i: usize| values[i].split(['（', '(']).next().unwrap_or("").trim();
    dl.text(FONT_HEADING, label(index), rect(424, top + 68, 802, top + 122), pal.accent, ALIGN_RIGHT);

    let x = 370 + (index.min(d.regular - 1) * 440 / (d.regular - 1).max(1)) as i32;
    dl.fill_rounded(rect(362, top + 145, 818, top + 153), 4.0, pal.border_ctrl);
    dl.fill_rounded(rect(362, top + 145, x, top + 153), 4.0, pal.accent);
    dl.circle(rect(x - 8, top + 141, x + 8, top + 157), pal.accent, None);

    for i in 0..d.len {
        let cell = d.cell(i);
        let active = index == i;
        let hov = hover == Some(Target::Option(i));
        let (bg, edge, ink) = if active {
            (pal.accent, pal.accent, pal.accent_deep)
        } else if hov {
            (pal.card_hover, pal.border_hover, pal.ink)
        } else if i >= d.regular {
            (pal.ctrl_bg, with_alpha(pal.gold, 120), pal.gold)
        } else {
            (pal.card_bg, pal.border_ctrl, pal.ink2)
        };
        dl.box_shape(cell, pal.radius_ctrl, bg, edge);
        dl.text(if active { FONT_MEDIUM_BOLD } else { FONT_SMALL }, label(i), cell, ink, ALIGN_CENTER);
    }
    for (i, text) in [tr("取消", "Cancel"), tr("恢复默认", "Default"), tr("应用", "Apply")].iter().enumerate() {
        let tgt = d.actions()[i];
        draw_action_button(dl, pal, d.button(i), text, true, i == 2, hover == Some(tgt), false);
    }
}

pub(super) fn draw_d2d(
    dl: &mut DrawList,
    pal: &ThemePalette,
    frame: &Frame,
    state: &F4Frame,
    switches: &[(String, u8)],
    level: u8,
    focus_top: Option<i32>,
    hover: Option<Target>,
) {
    if let Some(body) = &state.body_slider {
        draw_body_slider_d2d(dl, pal, frame, body, level, focus_top, hover);
        return;
    }
    if state.appearance_preview {
        draw_appearance_preview_d2d(dl, pal, frame, state, switches, level, focus_top, hover);
        return;
    }

    let tr = |cn, en| if frame.english { en } else { cn };
    draw_panel_shell(dl, pal, WIDTH, 700);
    dl.fill_rect(rect(0, HEAD_H, NAV_EDGE, FOOT_TOP), pal.side_bg);
    dl.line((NAV_EDGE - 1) as f32, HEAD_H as f32, (NAV_EDGE - 1) as f32, FOOT_TOP as f32, pal.border_subtle, 1.0);

    draw_header_bar(dl, pal, frame, state, hover, WIDTH, false);
    if state.npc.is_none() {
        let placeholder = if frame.catalog.is_some() {
            if frame.catalog.as_ref().is_some_and(|c| c.back) {
                tr("搜索发放编号或组合内容", "Search grant IDs or contents")
            } else {
                tr("搜索中文名或型号", "Search names or model codes")
            }
        } else {
            tr("搜索功能、车型或快捷键", "Search actions, models or shortcuts")
        };
        let search_hov = matches!(hover, Some(Target::Search | Target::CatalogQuery));
        draw_search_box(dl, pal, frame, state, SEARCH, search_hov, placeholder);
    }

    // 左侧导航栏（三套风格完全不同的选中态与装饰）
    let searching = state.search.is_some() || frame.catalog.as_ref().is_some_and(|cat| cat.searching);
    for (i, (label, &id)) in frame.tabs.iter().zip(sidebar_areas(frame)).enumerate() {
        let area = category_area(frame, i);
        let y = (area.top + area.bottom) / 2;
        let active = frame.tab == Some(id) && (frame.catalog.is_some() || state.npc.is_some() || !searching);
        let hovered = !active && hover == Some(Target::Tab(id));
        let nav_box = if pal.theme == THEME_VICE {
            rect(0, area.top, NAV_EDGE - 1, area.bottom)
        } else {
            area
        };
        if active {
            if pal.theme == THEME_VICE {
                dl.fill_rect(nav_box, pal.sel_a);
                dl.fill_grad_v(rect(0, nav_box.top, 4, nav_box.bottom), 0.0, argb(255, 255, 94, 168), argb(255, 92, 225, 255));
            } else if pal.theme == THEME_VISOR {
                dl.fill_chamfer(nav_box, 6.0, CHAMFER_TR, pal.sel_a, pal.sel_b);
                dl.stroke_chamfer(nav_box, 6.0, CHAMFER_TR, pal.border_focus, 1.0);
                dl.fill_rect(rect(nav_box.left, nav_box.top + 5, nav_box.left + 3, nav_box.bottom - 5), pal.accent);
            } else {
                dl.fill_grad_h(nav_box, pal.radius_ctrl, pal.sel_a, pal.sel_b, 0);
                dl.stroke_rounded(nav_box, pal.radius_ctrl, pal.border_focus, 1.0);
                dl.fill_rect(rect(nav_box.left, nav_box.top + 6, nav_box.left + 3, nav_box.bottom - 6), pal.accent);
            }
        } else if hovered {
            if pal.theme == THEME_VICE {
                dl.fill_rect(nav_box, argb(26, 255, 255, 255));
            } else {
                dl.fill_rounded(nav_box, pal.radius_ctrl, argb(18, 255, 255, 255));
            }
        }
        let icon_col = if active {
            if pal.theme == THEME_VICE { pal.sel_ink } else { pal.accent }
        } else if hovered {
            pal.ink
        } else {
            pal.ink3
        };
        dl.icon(sidebar_icon(id) as u8, rect(28, y - 10, 48, y + 10), icon_col);
        let text_right = if pal.theme == THEME_VISOR { area.right - 26 } else { area.right - 6 };
        dl.text(
            if active { FONT_BOLD } else { FONT_MEDIUM },
            label,
            rect(60, area.top, text_right, area.bottom),
            if active { pal.sel_ink } else if hovered { pal.ink } else { pal.ink2 },
            ALIGN_LEFT,
        );
        if pal.theme == THEME_VISOR {
            let idx_str = format!("{:02}", i + 1);
            dl.text(FONT_MONO_SMALL, &idx_str, rect(area.right - 28, area.top, area.right - 6, area.bottom), if active { pal.accent } else { pal.ink3 }, ALIGN_RIGHT);
        }
    }

    if let Some(npc) = &state.npc {
        draw_npc_history_d2d(dl, pal, frame, npc, hover);
        finish_panel_shell(dl, pal, WIDTH, 700);
        return;
    }
    if let Some(cat) = &frame.catalog {
        draw_catalog_d2d(dl, pal, frame, state, cat, hover);
        draw_footer_d2d(dl, pal, frame, hover);
        finish_panel_shell(dl, pal, WIDTH, 700);
        return;
    }

    // 二级分组条
    dl.line(LEFT as f32, 128.0, RIGHT as f32, 128.0, pal.border_subtle, 1.0);
    if state.subpage || searching {
        let bh = hover == Some(Target::Back);
        dl.box_shape(BACK, pal.radius_ctrl, if bh { pal.card_hover } else { pal.ctrl_bg }, if bh { pal.border_hover } else { pal.border_ctrl });
        dl.chevron(rect(BACK.left + 8, BACK.top, BACK.left + 22, BACK.bottom), false, pal.ink2);
        dl.text(FONT_SMALL, tr("返回", "Back"), rect(BACK.left + 22, BACK.top, BACK.right - 5, BACK.bottom), pal.ink, ALIGN_CENTER);
        let heading = if searching && frame.catalog.is_none() {
            if state.native_search { tr("当前目录搜索", "Search current directory") } else { tr("全局搜索", "Global search") }
        } else {
            &frame.title
        };
        dl.text(FONT_BOLD, heading, rect(BACK.right + 12, 70, RIGHT - 200, 128), pal.ink, ALIGN_LEFT);
    } else {
        for (i, (label, area)) in groups(state).enumerate() {
            let active = i == state.group;
            let hov = !active && hover == Some(Target::Group(i));
            if pal.theme == THEME_VICE {
                if hov { dl.fill_rect(area, argb(18, 255, 255, 255)); }
                if active {
                    dl.fill_rect(rect(area.left + 4, 125, area.right - 4, 128), argb(255, 255, 255, 255));
                }
            } else if active {
                dl.box_shape(rect(area.left, area.top + 4, area.right, area.bottom - 4), pal.radius_ctrl, with_alpha(pal.accent, 34), with_alpha(pal.accent, 120));
            } else if hov {
                dl.fill_rounded(rect(area.left, area.top + 4, area.right, area.bottom - 4), pal.radius_ctrl, argb(20, 255, 255, 255));
            }
            dl.text(
                if pal.theme == THEME_VISOR { FONT_MONO } else if active { FONT_MEDIUM_BOLD } else { FONT_MEDIUM },
                label,
                area,
                if active { pal.accent } else if hov { pal.ink } else { pal.ink2 },
                ALIGN_CENTER,
            );
        }
    }

    let total = frame.total.max(frame.first + frame.rows.len());
    let count = if pal.theme == THEME_VISOR {
        format!("{total} MODULES")
    } else if frame.english {
        format!("{total} items")
    } else {
        format!("{total} 项")
    };
    dl.text(if pal.theme == THEME_VISOR { FONT_MONO_SMALL } else { FONT_SMALL }, &count, rect(RIGHT - 187, 70, RIGHT - 8, 128), pal.ink3, ALIGN_RIGHT);
    if !frame.balance.is_empty() {
        dl.text(FONT_SMALL, &frame.balance, rect(RIGHT - 340, 70, RIGHT - 96, 128), pal.accent, ALIGN_RIGHT);
    }

    // 警援摘要卡 / 状态回执条
    if let Some(summary) = &state.police_summary {
        let bottom = ROW_START + state.summary_height() - 8;
        let area = rect(LEFT, ROW_START, ROW_RIGHT, bottom);
        dl.themed_card(area, pal, pal.card_bg, 0, pal.border_ctrl);
        dl.fill_rect(rect(area.left, area.top + 4, area.left + 3, area.bottom - 4), pal.accent);
        dl.text(FONT_BOLD, &summary.title, rect(LEFT + 16, ROW_START + 8, if state.native_summary { LEFT + 395 } else { ROW_RIGHT - 16 }, ROW_START + 37), pal.ink, ALIGN_LEFT);
        if state.native_summary {
            dl.text(FONT_SMALL, &summary.detail, rect(LEFT + 400, ROW_START + 8, ROW_RIGHT - 16, ROW_START + 37), pal.ink2, ALIGN_RIGHT);
        }
        if !summary.metrics.is_empty() {
            let mw = (ROW_RIGHT - LEFT - 32) / summary.metrics.len() as i32;
            for (i, (lbl, val)) in summary.metrics.iter().enumerate() {
                let left = LEFT + 16 + i as i32 * mw;
                if i != 0 { dl.line(left as f32, (ROW_START + 46) as f32, left as f32, (ROW_START + 96) as f32, pal.border_subtle, 1.0); }
                dl.text(FONT_HEADING, val, rect(left + 4, ROW_START + 42, left + mw - 4, ROW_START + 73), pal.ink, ALIGN_CENTER);
                dl.text(FONT_TINY, lbl, rect(left + 4, ROW_START + 74, left + mw - 4, ROW_START + 98), pal.ink3, ALIGN_CENTER);
            }
        }
        if !state.native_summary {
            dl.text(FONT_SMALL, &summary.detail, rect(LEFT + 16, bottom - 38, ROW_RIGHT - 16, bottom - 8), pal.ink2, ALIGN_LEFT);
        }
    } else if !state.receipt.is_empty() {
        let report = rect(LEFT, ROW_START, ROW_RIGHT, ROW_START + 42);
        dl.themed_card(report, pal, pal.card_bg, 0, pal.border_ctrl);
        dl.fill_rect(rect(report.left, report.top + 4, report.left + 3, report.bottom - 4), pal.accent);
        dl.icon(4, rect(237, ROW_START + 11, 256, ROW_START + 30), pal.accent);
        dl.text(FONT_SMALL, &state.receipt, rect(266, report.top, report.right - 12, report.bottom), pal.ink, ALIGN_LEFT);
    }

    // 列表行与平滑焦点栏
    let visible = visible_rows(state);
    if let Some((_, target)) = focus_target(frame, state) {
        let bottom = row_start(state) + ROW * (visible.saturating_sub(1) as i32);
        let top = focus_top.unwrap_or(target).clamp(row_start(state), bottom);
        draw_focus_bar(dl, pal, rect(LEFT, top, ROW_RIGHT, top + ROW), level);
    }
    for (i, row) in frame.rows.iter().take(visible).enumerate() {
        draw_row_d2d(dl, pal, frame, state, i, row, switches, level, hover);
    }
    if total > visible {
        let y = row_start(state);
        let h = (ROW * visible as i32 * visible as i32 / total as i32).max(12);
        let space = ROW * visible as i32 - h;
        let at = y + space * frame.first.min(total - visible) as i32 / (total - visible) as i32;
        dl.fill_rounded(rect(ROW_RIGHT + 6, y, ROW_RIGHT + 11, y + ROW * visible as i32), 2.5, pal.border_subtle);
        dl.fill_rounded(rect(ROW_RIGHT + 6, at, ROW_RIGHT + 11, at + h), 2.5, with_alpha(pal.accent, 185));
    }

    if frame.rows.is_empty() {
        let (label, action) = if let Some((l, a)) = &state.empty {
            (l.as_str(), a.as_str())
        } else if searching {
            (tr("没有匹配的项目，试试中文名、车型代号或快捷键。", "No matches. Try a name, model code or shortcut."), tr("清除搜索", "Clear search"))
        } else if state.subpage || frame.tab != Some(0) {
            (tr("本组暂无可用功能，可在设置中管理隐藏项。", "No available actions in this group."), tr("管理隐藏项", "Manage hidden items"))
        } else {
            let l = match state.group {
                1 => tr("当前没有开启的功能。", "There are no enabled actions."),
                2 => tr("选中功能后按 K 设置快捷键。", "Select an action and press K to set a shortcut."),
                _ => tr("点击功能右侧的星标，将它固定到这里。", "Click the star beside an action to pin it here."),
            };
            (l, tr("浏览玩家功能", "Browse player actions"))
        };
        let cx = (LEFT + ROW_RIGHT) / 2;
        if searching { dl.loupe(cx - 12, 300, 22.0, pal.accent); } else { dl.star(cx, 315, 28.0, pal.accent, false); }
        dl.text(FONT_BODY, label, rect(LEFT + 15, 338, ROW_RIGHT - 15, 376), pal.ink2, ALIGN_CENTER);
        draw_action_button(dl, pal, EMPTY, action, true, false, hover == Some(Target::Empty), false);
    }

    draw_info_d2d(dl, pal, frame, state, hover);
    if let Some(picker) = &state.swap_picker { draw_swap_picker_d2d(dl, pal, frame, picker, hover); }
    if let Some(name) = &state.appearance_name { draw_name_modal_d2d(dl, pal, frame, name, hover); }
    finish_panel_shell(dl, pal, WIDTH, 700);
}
