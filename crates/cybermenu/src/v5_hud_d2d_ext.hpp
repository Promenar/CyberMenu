// CyberMenu v5.0 Phases 2-4 Direct2D HUD 渲染扩展（战术姿态栏 / 200m 磁力抓钩 / 超人神明模式与双束热视线 / NEURAL OS 扩展矢量图标）。
// 采用双段头文件守卫，供 esp_hud_d2d.cpp 在 namespace esp_hud_d2d 内按顺序引入：
//   1) 在 struct RenderFrame 定义前：#define V5_HUD_D2D_EXT_STRUCT_ONLY / #include "v5_hud_d2d_ext.hpp" / #undef V5_HUD_D2D_EXT_STRUCT_ONLY
//   2) 在 struct DrawCtx 定义后：#include "v5_hud_d2d_ext.hpp"
// 严格遵循 MSVC C++14 语法，复用现有 4 套目镜配色、DPI 缩放（d.s）与 32:9 安全视口（safe_left / safe_width）。

#ifdef V5_HUD_D2D_EXT_STRUCT_ONLY
#ifndef CYBERMENU_V5_HUD_D2D_EXT_STRUCT_GUARD
#define CYBERMENU_V5_HUD_D2D_EXT_STRUCT_GUARD

struct V5ExtHud {
    std::uint8_t dual_wield_active;
    std::uint8_t perfect_aim_active;
    std::uint8_t dive_active;                // 0=idle, 1=diving, 2=prone_recover, 3=rolling
    std::uint8_t hostage_active;             // 0/1
    std::uint8_t hostage_is_law;             // 0/1
    std::uint8_t hostage_hp_pct;             // 0..100
    std::uint8_t hostage_hesitating;         // count
    std::uint8_t prone_active;               // 0/1
    std::uint8_t dir_move_active;            // 0/1
    std::uint8_t euphoria_active;            // 0/1
    std::uint8_t garage_count;               // 0..12
    std::uint8_t pad_t;
    float dive_timescale;
    float dive_iframe_rem_sec;
    char hostage_label[28];
    // Phase 4 Grapple + Superman（与 V5Phase4HudOut 128 字节严格逐字节对齐）
    std::uint8_t grapple_enabled;
    std::uint8_t grapple_state;
    std::uint8_t grapple_tether_visible;
    std::uint8_t grapple_dual_visible;
    float grapple_a_sx;
    float grapple_a_sy;
    float grapple_b_sx;
    float grapple_b_sy;
    float grapple_dist_m;
    float grapple_tension_01;
    std::uint8_t super_enabled;
    std::uint8_t super_state;
    std::uint8_t heat_mode;
    std::uint8_t heat_firing;
    float super_speed_mph;
    float super_mach;
    float heat_eye_l_sx;
    float heat_eye_l_sy;
    float heat_eye_r_sx;
    float heat_eye_r_sy;
    float heat_hit_sx;
    float heat_hit_sy;
    std::uint8_t heat_hit_valid;
    std::uint8_t sonic_boom_flash;
    std::uint8_t p4_last_event;
    std::uint8_t p4_pad;
    std::uint32_t p4_event_seq;
    char p4_status_tag[40];
    std::uint8_t p4_reserved[16];
    std::uint8_t ext_reserved[48];
};

static_assert(sizeof(V5ExtHud) == 224, "V5ExtHud must be 224 bytes");
static_assert(offsetof(V5ExtHud, grapple_enabled) == 48, "V5ExtHud Phase 4 block must start at offset 48");
static_assert(offsetof(V5ExtHud, ext_reserved) == 176, "V5ExtHud Phase 4 block must be exactly 128 bytes");

#endif  // CYBERMENU_V5_HUD_D2D_EXT_STRUCT_GUARD
#else
#ifndef CYBERMENU_V5_HUD_D2D_EXT_IMPL_GUARD
#define CYBERMENU_V5_HUD_D2D_EXT_IMPL_GUARD

// ============================================================================
// 内部自足几何/色彩/边界辅助（不依赖 esp_hud_d2d.cpp 后文函数定义顺序）
// ============================================================================

inline void v5ext_expand_rect(RECT& dst, float x0, float y0, float x1, float y1, float pad = 4.0f) noexcept {
    if (!std::isfinite(x0) || !std::isfinite(y0) || !std::isfinite(x1) || !std::isfinite(y1)) return;
    const float lo_x = x0 < x1 ? x0 : x1;
    const float hi_x = x0 < x1 ? x1 : x0;
    const float lo_y = y0 < y1 ? y0 : y1;
    const float hi_y = y0 < y1 ? y1 : y0;
    const LONG l = static_cast<LONG>(std::floor(lo_x - pad));
    const LONG t = static_cast<LONG>(std::floor(lo_y - pad));
    const LONG r = static_cast<LONG>(std::ceil(hi_x + pad));
    const LONG b = static_cast<LONG>(std::ceil(hi_y + pad));
    if (l < dst.left) dst.left = l;
    if (t < dst.top) dst.top = t;
    if (r > dst.right) dst.right = r;
    if (b > dst.bottom) dst.bottom = b;
}

inline D2D1_COLOR_F v5ext_lerp_color(D2D1_COLOR_F a, D2D1_COLOR_F b, float t) noexcept {
    const float k = clamp_f(t, 0.0f, 1.0f);
    return D2D1::ColorF(
        a.r + (b.r - a.r) * k,
        a.g + (b.g - a.g) * k,
        a.b + (b.b - a.b) * k,
        a.a + (b.a - a.a) * k);
}

inline D2D1_COLOR_F v5ext_kinetic_accent(std::uint8_t theme, const Palette& pal) noexcept {
    // 兼容全部 4 套目镜主题：Kiroshi 取霓虹青 accent，潜行取翡翠绿，本体与动能青取 cyber 青色
    if (theme == kThemeKiroshi || theme == kThemeStealth) return pal.accent;
    return pal.cyber;
}

inline void v5ext_draw_polygon(DrawCtx& d, const D2D1_POINT_2F* pts, int n, D2D1_COLOR_F col,
                               float lw, float fill_a, float stroke_a) noexcept {
    if (n < 3) return;
    ComPtr<ID2D1PathGeometry> geo;
    ComPtr<ID2D1GeometrySink> sink;
    if (FAILED(d.factory->CreatePathGeometry(&geo)) || FAILED(geo->Open(&sink))) return;
    sink->BeginFigure(pts[0], fill_a > 0.005f ? D2D1_FIGURE_BEGIN_FILLED : D2D1_FIGURE_BEGIN_HOLLOW);
    for (int i = 1; i < n; ++i) sink->AddLine(pts[i]);
    sink->EndFigure(D2D1_FIGURE_END_CLOSED);
    sink->Close();
    if (fill_a > 0.005f) {
        d.set_color(col, fill_a);
        d.rt->FillGeometry(geo.Get(), d.brush);
    }
    if (stroke_a > 0.005f && lw > 0.05f) {
        d.set_color(col, stroke_a);
        d.rt->DrawGeometry(geo.Get(), d.brush, lw);
    }
}

inline void v5ext_draw_radial_glow(DrawCtx& d, float cx, float cy, float rx, float ry,
                                   D2D1_COLOR_F col, float peak_a) noexcept {
    if (peak_a <= 0.005f || rx < 2.0f || ry < 2.0f) return;
    const float pa = clamp_f(peak_a, 0.0f, 1.0f);
    D2D1_GRADIENT_STOP stops[3]{
        {0.0f, with_alpha(col, pa * d.alpha)},
        {0.45f, with_alpha(col, pa * 0.42f * d.alpha)},
        {1.0f, with_alpha(col, 0.0f)},
    };
    ComPtr<ID2D1GradientStopCollection> sc;
    ComPtr<ID2D1RadialGradientBrush> rb;
    if (FAILED(d.rt->CreateGradientStopCollection(stops, 3, &sc))) return;
    if (FAILED(d.rt->CreateRadialGradientBrush(
            D2D1::RadialGradientBrushProperties({cx, cy}, {0.0f, 0.0f}, rx, ry), sc.Get(), &rb))) {
        return;
    }
    d.rt->FillEllipse(D2D1::Ellipse({cx, cy}, rx, ry), rb.Get());
}

inline void v5ext_draw_ellipse_arc(DrawCtx& d, float cx, float cy, float rx, float ry,
                                   float start_rad, float sweep_rad, D2D1_COLOR_F col,
                                   float lw, float a_mult) noexcept {
    if (sweep_rad <= 0.01f || rx < 2.0f || ry < 2.0f || a_mult <= 0.005f) return;
    const int segs = std::max(8, static_cast<int>(sweep_rad * 14.0f));
    ComPtr<ID2D1PathGeometry> geo;
    ComPtr<ID2D1GeometrySink> sink;
    if (FAILED(d.factory->CreatePathGeometry(&geo)) || FAILED(geo->Open(&sink))) return;
    for (int i = 0; i <= segs; ++i) {
        const float ang = start_rad + sweep_rad * (static_cast<float>(i) / static_cast<float>(segs));
        const D2D1_POINT_2F pt{cx + std::cos(ang) * rx, cy + std::sin(ang) * ry};
        if (i == 0) sink->BeginFigure(pt, D2D1_FIGURE_BEGIN_HOLLOW);
        else sink->AddLine(pt);
    }
    sink->EndFigure(D2D1_FIGURE_END_OPEN);
    sink->Close();
    d.set_color(col, a_mult);
    d.rt->DrawGeometry(geo.Get(), d.brush, lw);
}

inline void v5ext_draw_chip(DrawCtx& d, float x, float y, float w, float h,
                            const std::wstring& txt, IDWriteTextFormat* fmt,
                            D2D1_COLOR_F border_col, D2D1_COLOR_F text_col,
                            float fill_a = 0.16f, float a_mult = 1.0f) noexcept {
    const D2D1_RECT_F r{snapi(x), snapi(y), snapi(x + w), snapi(y + h)};
    d.set_color(border_col, fill_a * a_mult);
    d.rt->FillRectangle(r, d.brush);
    d.set_color(border_col, 0.72f * a_mult);
    d.rt->DrawRectangle(D2D1::RectF(snap(x), snap(y), snap(x + w), snap(y + h)), d.brush, 1.0f);
    d.crisp_text(txt, fmt, r, text_col, a_mult, false);
}

// ============================================================================
// 共享布局计算（确保绘制函数与 expand_v5_ext_bounds 像素级一致、零残影）
// ============================================================================

inline int v5ext_tactical_mode(const V5ExtHud& ext) noexcept {
    if (ext.hostage_active != 0) return 1;
    if (ext.dive_active != 0) return 2;
    if (ext.prone_active != 0) return 3;
    if (ext.dual_wield_active != 0) return 4;
    return 0;
}

inline D2D1_RECT_F v5ext_tactical_bar_rect(const RenderFrame& f, float s) noexcept {
    const auto& ext = f.v5_ext;
    const int mode = v5ext_tactical_mode(ext);
    const float w = static_cast<float>(f.width);
    const float h = static_cast<float>(f.height);
    const float core_x = f.safe_left;
    const float core_w = f.safe_width > 100.0f ? f.safe_width : w;
    const float cx = core_x + core_w * 0.5f;

    float base_w = 248.0f * s;
    float bar_h = 28.0f * s;
    if (mode == 1) {
        base_w = 524.0f * s;
        bar_h = 46.0f * s;
    } else if (mode == 2) {
        base_w = 368.0f * s;
        bar_h = 42.0f * s;
    } else if (mode == 3) {
        base_w = (ext.dir_move_active != 0 ? 388.0f : 304.0f) * s;
        bar_h = 34.0f * s;
    } else if (mode == 4) {
        base_w = (ext.perfect_aim_active != 0 ? 332.0f : 250.0f) * s;
        bar_h = 28.0f * s;
    }
    const float max_w = std::max(180.0f * s, core_w - 28.0f * s);
    const float bar_w = std::min(base_w, max_w);

    const bool full_hud = (f.v5_standalone_only == 0);
    const bool cockpit_on = full_hud && ((f.layer_flags & kLayerCockpit) != 0) && (f.cockpit.anim > 0.05f);
    const bool parry_on = full_hud && (f.arsenal.parry_state != 0) && (f.arsenal.parry_flash > 0.01f);
    const bool ar_pill_on = (f.v5.ar_active != 0) && (f.v5.ar_route_remaining_m >= 10.0f);
    const bool cctv_on = (f.v5.cctv_active != 0);

    // 默认基准位于 h - 78*s；自动上移避让驾驶舱、空手接白刃栏、AR 路线胶囊与 CCTV 底部提示条
    float py = h - 78.0f * s;
    if (cockpit_on) {
        if (parry_on) {
            py = h - 144.0f * s - bar_h - 8.0f * s;
        } else if (ar_pill_on) {
            py = h - 122.0f * s - bar_h - 8.0f * s;
        } else {
            py = h - 98.0f * s - bar_h - 10.0f * s;
        }
    } else {
        if (parry_on) {
            py = h - 78.0f * s - bar_h - 8.0f * s;
        } else if (ar_pill_on && (py + bar_h > h - 62.0f * s)) {
            py = h - 56.0f * s - bar_h - 8.0f * s;
        }
    }
    if (cctv_on && (py + bar_h > h - 68.0f * s)) {
        py = h - 62.0f * s - bar_h - 10.0f * s;
    }
    // 确保与右下状态卡底部基线（h - 42*s）齐平，与底部世界信息栏（h - 30*s）保持 12px 呼吸间距
    const float max_top = h - 42.0f * s - bar_h;
    if (py > max_top) py = max_top;
    const float min_top = 48.0f * s;
    if (py < min_top) py = min_top;

    return D2D1::RectF(cx - bar_w * 0.5f, py, cx + bar_w * 0.5f, py + bar_h);
}

inline bool v5ext_corner_focus_occupies_bottom_right(const RenderFrame& f) noexcept {
    return f.v5_standalone_only == 0 &&
           (f.layer_flags & kLayerTargetScan) != 0 &&
           f.has_focus != 0 &&
           f.focus_anim > 0.01f &&
           f.anchor_mode == kAnchorCorner;
}

inline float v5ext_right_card_base_bottom(const RenderFrame& f, float s) noexcept {
    const float h = static_cast<float>(f.height);
    // 避让底部世界栏（h - 30*s）与 CCTV 边框（h - 28*s）
    float bottom = h - 42.0f * s;
    if (v5ext_corner_focus_occupies_bottom_right(f)) {
        const float focus_h = (f.focus.kind == kKindVehicle ? 168.0f : 186.0f) * s;
        const float cockpit_res = (f.cockpit.anim > 0.05f ? 112.0f : 36.0f) * s;
        const float focus_top = h - focus_h - cockpit_res;
        bottom = std::min(bottom, focus_top - 10.0f * s);
    }
    return bottom;
}

inline D2D1_RECT_F v5ext_super_card_rect(const RenderFrame& f, float s) noexcept {
    const float w = static_cast<float>(f.width);
    const float core_x = f.safe_left;
    const float core_w = f.safe_width > 100.0f ? f.safe_width : w;
    const float card_w = std::min(268.0f * s, std::max(180.0f * s, core_w - 24.0f * s));
    const float card_h = 72.0f * s;
    const float cx = std::max(core_x + 8.0f * s, core_x + core_w - 284.0f * s);
    const float bottom = v5ext_right_card_base_bottom(f, s);
    const float cy = std::max(40.0f * s, bottom - card_h);
    return D2D1::RectF(cx, cy, cx + card_w, cy + card_h);
}

inline D2D1_RECT_F v5ext_grapple_card_rect(const RenderFrame& f, float s) noexcept {
    const float w = static_cast<float>(f.width);
    const float core_x = f.safe_left;
    const float core_w = f.safe_width > 100.0f ? f.safe_width : w;
    const float card_w = std::min(268.0f * s, std::max(180.0f * s, core_w - 24.0f * s));
    const float card_h = 64.0f * s;
    const float cx = std::max(core_x + 8.0f * s, core_x + core_w - 284.0f * s);
    float bottom = v5ext_right_card_base_bottom(f, s);
    // 若与超人卡同时处于测试态激活，自动叠放至超人卡正上方避免重叠
    if (f.v5_ext.super_enabled != 0) {
        const D2D1_RECT_F sr = v5ext_super_card_rect(f, s);
        bottom = sr.top - 8.0f * s;
    }
    const float cy = std::max(40.0f * s, bottom - card_h);
    return D2D1::RectF(cx, cy, cx + card_w, cy + card_h);
}

// ============================================================================
// 6. NEURAL OS 新增扩展协议矢量图标（bit 45..57）
// ============================================================================

inline void draw_v5_protocol_icon_ext(DrawCtx& d, std::uint8_t bit_idx, float cx, float cy,
                                      float r, D2D1_COLOR_F col, float a) noexcept {
    if (r < 1.5f || a <= 0.005f) return;
    const float lw = std::max(1.05f, r * 0.165f);
    switch (bit_idx) {
        case 45: { // 自动拆防盗追踪器：底侧车辆轮廓 + 上方无线信号弧 + 切断斜杠
            const D2D1_POINT_2F car[6]{
                {cx - r * 0.78f, cy + r * 0.68f}, {cx - r * 0.68f, cy + r * 0.24f},
                {cx - r * 0.34f, cy + r * 0.04f}, {cx + r * 0.34f, cy + r * 0.04f},
                {cx + r * 0.68f, cy + r * 0.24f}, {cx + r * 0.78f, cy + r * 0.68f},
            };
            v5ext_draw_polygon(d, car, 6, col, lw, 0.20f * a, a);
            d.draw_arc(cx, cy - r * 0.04f, r * 0.44f, -kPi * 0.80f, kPi * 0.60f, col, lw * 0.85f, 0.86f * a, false);
            d.draw_arc(cx, cy - r * 0.04f, r * 0.76f, -kPi * 0.78f, kPi * 0.56f, col, lw * 0.85f, 0.62f * a, false);
            d.set_color(rgba(255, 118, 128), 0.96f * a);
            d.rt->DrawLine({cx - r * 0.62f, cy - r * 0.10f}, {cx + r * 0.62f, cy - r * 0.84f}, d.brush, lw * 1.05f);
            break;
        }
        case 46: { // 真 3D 双持：双交叉手枪枪管 + 握把 + 枪口微芒
            d.set_color(col, a);
            d.rt->DrawLine({cx - r * 0.76f, cy - r * 0.68f}, {cx + r * 0.64f, cy + r * 0.42f}, d.brush, lw * 1.15f);
            d.rt->DrawLine({cx + r * 0.34f, cy + r * 0.24f}, {cx + r * 0.16f, cy + r * 0.78f}, d.brush, lw);
            d.rt->DrawLine({cx + r * 0.76f, cy - r * 0.68f}, {cx - r * 0.64f, cy + r * 0.42f}, d.brush, lw * 1.15f);
            d.rt->DrawLine({cx - r * 0.34f, cy + r * 0.24f}, {cx - r * 0.16f, cy + r * 0.78f}, d.brush, lw);
            d.set_color(rgba(255, 255, 255), 0.92f * a);
            d.rt->FillEllipse(D2D1::Ellipse({cx - r * 0.80f, cy - r * 0.72f}, r * 0.12f, r * 0.12f), d.brush);
            d.rt->FillEllipse(D2D1::Ellipse({cx + r * 0.80f, cy - r * 0.72f}, r * 0.12f, r * 0.12f), d.brush);
            break;
        }
        case 47: { // 车内全武器射击：方向盘半弧 + 上方重型步枪剪影
            d.draw_arc(cx, cy + r * 0.34f, r * 0.62f, kPi * 1.08f, kPi * 0.84f, col, lw, 0.88f * a, false);
            d.set_color(col, 0.85f * a);
            d.rt->DrawLine({cx - r * 0.54f, cy + r * 0.44f}, {cx + r * 0.54f, cy + r * 0.44f}, d.brush, lw * 0.85f);
            d.rt->DrawLine({cx, cy + r * 0.44f}, {cx, cy + r * 0.84f}, d.brush, lw * 0.85f);
            // 上方步枪枪身与枪管
            const D2D1_POINT_2F rifle[5]{
                {cx - r * 0.84f, cy - r * 0.24f}, {cx - r * 0.84f, cy - r * 0.50f},
                {cx + r * 0.36f, cy - r * 0.50f}, {cx + r * 0.36f, cy - r * 0.22f},
                {cx - r * 0.34f, cy - r * 0.22f},
            };
            v5ext_draw_polygon(d, rifle, 5, col, lw * 0.9f, 0.28f * a, a);
            d.set_color(col, a);
            d.rt->DrawLine({cx + r * 0.36f, cy - r * 0.40f}, {cx + r * 0.90f, cy - r * 0.40f}, d.brush, lw);
            d.rt->DrawLine({cx - r * 0.04f, cy - r * 0.22f}, {cx + r * 0.08f, cy + r * 0.06f}, d.brush, lw * 0.9f);
            break;
        }
        case 48: { // 精准零散布：微弱外环 + 四向精密内刻 + 中心靶心实点
            d.set_color(col, 0.42f * a);
            d.rt->DrawEllipse(D2D1::Ellipse({cx, cy}, r * 0.66f, r * 0.66f), d.brush, lw * 0.85f);
            d.set_color(col, a);
            d.rt->DrawLine({cx - r * 0.94f, cy}, {cx - r * 0.38f, cy}, d.brush, lw);
            d.rt->DrawLine({cx + r * 0.38f, cy}, {cx + r * 0.94f, cy}, d.brush, lw);
            d.rt->DrawLine({cx, cy - r * 0.94f}, {cx, cy - r * 0.38f}, d.brush, lw);
            d.rt->DrawLine({cx, cy + r * 0.38f}, {cx, cy + r * 0.94f}, d.brush, lw);
            d.set_color(rgba(255, 255, 255), 0.96f * a);
            d.rt->FillEllipse(D2D1::Ellipse({cx, cy}, r * 0.19f, r * 0.19f), d.brush);
            break;
        }
        case 49: { // 飞扑慢镜射击：双层倾斜飞扑速度尖角 + 右上慢镜时钟微环
            d.set_color(col, 0.62f * a);
            d.rt->DrawLine({cx - r * 0.86f, cy - r * 0.12f}, {cx - r * 0.22f, cy + r * 0.16f}, d.brush, lw);
            d.rt->DrawLine({cx - r * 0.22f, cy + r * 0.16f}, {cx - r * 0.56f, cy + r * 0.72f}, d.brush, lw);
            d.set_color(col, a);
            d.rt->DrawLine({cx - r * 0.44f, cy - r * 0.36f}, {cx + r * 0.30f, cy + r * 0.12f}, d.brush, lw * 1.15f);
            d.rt->DrawLine({cx + r * 0.30f, cy + r * 0.12f}, {cx - r * 0.10f, cy + r * 0.82f}, d.brush, lw * 1.15f);
            const float tx = cx + r * 0.50f;
            const float ty = cy - r * 0.48f;
            d.set_color(col, 0.20f * a);
            d.rt->FillEllipse(D2D1::Ellipse({tx, ty}, r * 0.34f, r * 0.34f), d.brush);
            d.set_color(col, a);
            d.rt->DrawEllipse(D2D1::Ellipse({tx, ty}, r * 0.34f, r * 0.34f), d.brush, lw * 0.85f);
            d.rt->DrawLine({tx, ty - r * 0.18f}, {tx, ty}, d.brush, lw * 0.78f);
            d.rt->DrawLine({tx, ty}, {tx + r * 0.16f, ty + r * 0.08f}, d.brush, lw * 0.78f);
            break;
        }
        case 50: { // 人肉盾牌：内外双层嵌套战术护盾 + 中轴加强脊
            const D2D1_POINT_2F outer[6]{
                {cx, cy - r * 0.92f}, {cx + r * 0.82f, cy - r * 0.52f}, {cx + r * 0.66f, cy + r * 0.34f},
                {cx, cy + r * 0.92f}, {cx - r * 0.66f, cy + r * 0.34f}, {cx - r * 0.82f, cy - r * 0.52f},
            };
            const D2D1_POINT_2F inner[6]{
                {cx, cy - r * 0.54f}, {cx + r * 0.48f, cy - r * 0.28f}, {cx + r * 0.38f, cy + r * 0.22f},
                {cx, cy + r * 0.56f}, {cx - r * 0.38f, cy + r * 0.22f}, {cx - r * 0.48f, cy - r * 0.28f},
            };
            v5ext_draw_polygon(d, outer, 6, col, lw, 0.16f * a, a);
            v5ext_draw_polygon(d, inner, 6, col, lw * 0.88f, 0.26f * a, 0.92f * a);
            d.set_color(rgba(255, 242, 200), 0.92f * a);
            d.rt->DrawLine({cx, cy - r * 0.32f}, {cx, cy + r * 0.32f}, d.brush, lw * 0.9f);
            break;
        }
        case 51: { // 原生趴地匍匐：贴地水平姿态条 + 瞄准微准星
            d.set_color(col, 0.45f * a);
            d.rt->DrawLine({cx - r * 0.90f, cy + r * 0.62f}, {cx + r * 0.90f, cy + r * 0.62f}, d.brush, lw * 0.85f);
            d.set_color(col, a);
            d.rt->DrawLine({cx - r * 0.80f, cy + r * 0.34f}, {cx + r * 0.28f, cy + r * 0.24f}, d.brush, lw * 1.35f);
            d.rt->DrawLine({cx + r * 0.22f, cy + r * 0.18f}, {cx + r * 0.84f, cy + r * 0.08f}, d.brush, lw);
            d.rt->FillEllipse(D2D1::Ellipse({cx + r * 0.16f, cy - r * 0.04f}, r * 0.17f, r * 0.17f), d.brush);
            const float sx = cx + r * 0.56f;
            const float sy = cy - r * 0.46f;
            d.rt->DrawEllipse(D2D1::Ellipse({sx, sy}, r * 0.26f, r * 0.26f), d.brush, lw * 0.82f);
            d.rt->DrawLine({sx - r * 0.36f, sy}, {sx + r * 0.36f, sy}, d.brush, lw * 0.72f);
            d.rt->DrawLine({sx, sy - r * 0.36f}, {sx, sy + r * 0.36f}, d.brush, lw * 0.72f);
            break;
        }
        case 52: { // TLOU2 八向侧步移动：八方位战术罗盘菱形
            const D2D1_POINT_2F dm[4]{
                {cx, cy - r * 0.48f}, {cx + r * 0.48f, cy}, {cx, cy + r * 0.48f}, {cx - r * 0.48f, cy},
            };
            v5ext_draw_polygon(d, dm, 4, col, lw * 0.95f, 0.20f * a, a);
            d.set_color(col, a);
            for (int k = 0; k < 8; ++k) {
                const float ang = static_cast<float>(k) * (kPi * 0.25f);
                const float r0 = (k % 2 == 0) ? r * 0.56f : r * 0.46f;
                const float r1 = (k % 2 == 0) ? r * 0.94f : r * 0.78f;
                d.rt->DrawLine({cx + std::cos(ang) * r0, cy + std::sin(ang) * r0},
                               {cx + std::cos(ang) * r1, cy + std::sin(ang) * r1},
                               d.brush, (k % 2 == 0) ? lw : lw * 0.82f);
            }
            d.rt->FillEllipse(D2D1::Ellipse({cx, cy}, r * 0.14f, r * 0.14f), d.brush);
            break;
        }
        case 53: { // 高空 Euphoria 物理：向下坠落脊线 + 双侧气动波动 + 底部冲击椭圆
            d.set_color(col, a);
            d.rt->DrawLine({cx, cy - r * 0.86f}, {cx, cy + r * 0.36f}, d.brush, lw * 1.05f);
            d.rt->DrawLine({cx - r * 0.28f, cy + r * 0.06f}, {cx, cy + r * 0.38f}, d.brush, lw);
            d.rt->DrawLine({cx + r * 0.28f, cy + r * 0.06f}, {cx, cy + r * 0.38f}, d.brush, lw);
            d.set_color(col, 0.78f * a);
            d.rt->DrawLine({cx - r * 0.62f, cy - r * 0.62f}, {cx - r * 0.36f, cy - r * 0.20f}, d.brush, lw * 0.85f);
            d.rt->DrawLine({cx - r * 0.36f, cy - r * 0.20f}, {cx - r * 0.58f, cy + r * 0.18f}, d.brush, lw * 0.85f);
            d.rt->DrawLine({cx + r * 0.62f, cy - r * 0.62f}, {cx + r * 0.36f, cy - r * 0.20f}, d.brush, lw * 0.85f);
            d.rt->DrawLine({cx + r * 0.36f, cy - r * 0.20f}, {cx + r * 0.58f, cy + r * 0.18f}, d.brush, lw * 0.85f);
            d.set_color(col, 0.72f * a);
            d.rt->DrawEllipse(D2D1::Ellipse({cx, cy + r * 0.66f}, r * 0.68f, r * 0.20f), d.brush, lw * 0.85f);
            break;
        }
        case 54: { // 主动假摔 Ragdoll：255° 翻滚旋转弧 + 箭头 + 倾斜核心
            d.draw_arc(cx, cy, r * 0.78f, -kPi * 0.80f, kPi * 1.42f, col, lw, a, false);
            const float end_ang = -kPi * 0.80f + kPi * 1.42f;
            const float ex = cx + std::cos(end_ang) * r * 0.78f;
            const float ey = cy + std::sin(end_ang) * r * 0.78f;
            d.set_color(col, a);
            d.rt->DrawLine({ex, ey}, {ex + r * 0.28f, ey - r * 0.14f}, d.brush, lw);
            d.rt->DrawLine({ex, ey}, {ex + r * 0.08f, ey + r * 0.28f}, d.brush, lw);
            d.rt->DrawLine({cx - r * 0.34f, cy - r * 0.14f}, {cx + r * 0.34f, cy + r * 0.20f}, d.brush, lw);
            d.rt->DrawLine({cx + r * 0.18f, cy - r * 0.32f}, {cx - r * 0.18f, cy + r * 0.34f}, d.brush, lw * 0.9f);
            d.rt->FillEllipse(D2D1::Ellipse({cx - r * 0.28f, cy - r * 0.28f}, r * 0.15f, r * 0.15f), d.brush);
            break;
        }
        case 55: { // 200m 磁力抓钩：对角张力缆绳 + 三爪磁钩 + 锁定环
            d.set_color(col, a);
            d.rt->DrawLine({cx - r * 0.82f, cy + r * 0.82f}, {cx + r * 0.14f, cy - r * 0.14f}, d.brush, lw * 1.05f);
            d.rt->DrawLine({cx + r * 0.14f, cy - r * 0.14f}, {cx + r * 0.84f, cy - r * 0.84f}, d.brush, lw * 1.15f);
            // 左右外张抓钩双爪
            d.rt->DrawLine({cx + r * 0.14f, cy - r * 0.14f}, {cx - r * 0.24f, cy - r * 0.68f}, d.brush, lw);
            d.rt->DrawLine({cx - r * 0.24f, cy - r * 0.68f}, {cx + r * 0.10f, cy - r * 0.86f}, d.brush, lw);
            d.rt->DrawLine({cx + r * 0.14f, cy - r * 0.14f}, {cx + r * 0.68f, cy + r * 0.24f}, d.brush, lw);
            d.rt->DrawLine({cx + r * 0.68f, cy + r * 0.24f}, {cx + r * 0.86f, cy - r * 0.10f}, d.brush, lw);
            d.rt->FillEllipse(D2D1::Ellipse({cx + r * 0.14f, cy - r * 0.14f}, r * 0.18f, r * 0.18f), d.brush);
            break;
        }
        case 56: { // 超人神明模式：五角 Apex 钻石徽盾 + 内部双折锋芒徽记
            const D2D1_POINT_2F crest[5]{
                {cx - r * 0.54f, cy - r * 0.80f}, {cx + r * 0.54f, cy - r * 0.80f},
                {cx + r * 0.88f, cy - r * 0.24f}, {cx, cy + r * 0.90f},
                {cx - r * 0.88f, cy - r * 0.24f},
            };
            v5ext_draw_polygon(d, crest, 5, col, lw * 1.05f, 0.22f * a, a);
            d.set_color(rgba(255, 240, 244), 0.95f * a);
            d.rt->DrawLine({cx - r * 0.42f, cy - r * 0.04f}, {cx, cy - r * 0.46f}, d.brush, lw * 1.05f);
            d.rt->DrawLine({cx, cy - r * 0.46f}, {cx + r * 0.42f, cy - r * 0.04f}, d.brush, lw * 1.05f);
            d.rt->DrawLine({cx - r * 0.28f, cy + r * 0.24f}, {cx, cy - r * 0.04f}, d.brush, lw * 0.95f);
            d.rt->DrawLine({cx, cy - r * 0.04f}, {cx + r * 0.28f, cy + r * 0.24f}, d.brush, lw * 0.95f);
            break;
        }
        case 57: { // 热视线双束汇聚徽标（兼容 45..57 扩展区间）
            d.set_color(col, a);
            d.rt->FillEllipse(D2D1::Ellipse({cx - r * 0.68f, cy - r * 0.34f}, r * 0.16f, r * 0.16f), d.brush);
            d.rt->FillEllipse(D2D1::Ellipse({cx - r * 0.68f, cy + r * 0.34f}, r * 0.16f, r * 0.16f), d.brush);
            d.rt->DrawLine({cx - r * 0.56f, cy - r * 0.32f}, {cx + r * 0.68f, cy}, d.brush, lw * 1.05f);
            d.rt->DrawLine({cx - r * 0.56f, cy + r * 0.32f}, {cx + r * 0.68f, cy}, d.brush, lw * 1.05f);
            const D2D1_POINT_2F flare[4]{
                {cx + r * 0.68f, cy - r * 0.36f}, {cx + r * 0.94f, cy},
                {cx + r * 0.68f, cy + r * 0.36f}, {cx + r * 0.42f, cy},
            };
            v5ext_draw_polygon(d, flare, 4, rgba(255, 245, 225), lw * 0.85f, 0.36f * a, 0.95f * a);
            break;
        }
        default: {
            const D2D1_POINT_2F dm[4]{
                {cx, cy - r * 0.78f}, {cx + r * 0.78f, cy}, {cx, cy + r * 0.78f}, {cx - r * 0.78f, cy},
            };
            v5ext_draw_polygon(d, dm, 4, col, lw, 0.20f * a, a);
            break;
        }
    }
}

// ============================================================================
// 1. 活跃检测（与三组绘制入口严格 1:1 对齐，保证无多余绘制与零残影验证一致）
// ============================================================================

inline bool has_v5_ext_active(const RenderFrame& f) noexcept {
    const auto& ext = f.v5_ext;
    if (v5ext_tactical_mode(ext) != 0) return true;
    if (ext.grapple_enabled != 0 || ext.grapple_tether_visible != 0 || ext.grapple_dual_visible != 0) return true;
    if (ext.super_enabled != 0 || ext.super_state == 3 || ext.sonic_boom_flash > 0 ||
        (ext.heat_firing != 0 && ext.heat_hit_valid != 0)) {
        return true;
    }
    return false;
}

// ============================================================================
// 2. 中下方特种兵战术反射栏（人肉盾牌 / 飞扑慢镜 / 卧倒匍匐+八向 / 双持齐射）
// ============================================================================

inline void draw_v5_tactical_hud(DrawCtx& d, const RenderFrame& f, const Palette& pal) noexcept {
    const auto& ext = f.v5_ext;
    const int mode = v5ext_tactical_mode(ext);
    if (mode == 0) return;

    const D2D1_RECT_F r = v5ext_tactical_bar_rect(f, d.s);
    const float px = r.left;
    const float py = r.top;
    const float bw = r.right - r.left;
    const float bh = r.bottom - r.top;
    const float pulse = 0.74f + 0.26f * std::sin(f.anim_time_sec * 5.2f);
    const bool en = (f.english != 0);

    if (mode == 1) {
        // 优先级 1：人肉盾牌（琥珀金切角主栏 + 人质名/血条 + 犹豫敌军 + 4 终结键帽）
        const D2D1_COLOR_F amber = rgba(255, 198, 72);
        const D2D1_COLOR_F law_blue = rgba(84, 196, 255);
        const D2D1_COLOR_F coral = rgba(255, 88, 108);
        const D2D1_COLOR_F fill_bg = rgba(17, 13, 7, 0.90f);

        d.draw_chamfer_panel(px, py, bw, bh, 7.0f * d.s, fill_bg, with_alpha(amber, 0.78f), 0.98f);
        d.set_color(amber, 0.98f);
        d.rt->FillRectangle(D2D1::RectF(px, py + 7.0f * d.s, px + 3.0f * d.s, py + bh), d.brush);
        d.rt->FillRectangle(D2D1::RectF(px + 7.0f * d.s, py, px + 68.0f * d.s, py + 1.8f * d.s), d.brush);

        draw_v5_protocol_icon_ext(d, 50, px + 19.0f * d.s, py + bh * 0.5f, 7.5f * d.s, amber, 0.96f);

        // 顶行：主标 + 人质标签/血条 + 犹豫敌军计数
        d.crisp_text(en ? L"HUMAN SHIELD // ACTIVE" : L"HUMAN SHIELD // 人肉盾牌", d.fonts.mono_small.Get(),
                     D2D1::RectF(px + 33.0f * d.s, py + 4.0f * d.s, px + 196.0f * d.s, py + 19.0f * d.s),
                     amber, 0.98f);

        std::wstring h_lbl = utf8_to_wide(ext.hostage_label, sizeof(ext.hostage_label));
        if (h_lbl.empty()) {
            h_lbl = ext.hostage_is_law != 0
                ? (en ? L"VCPD OFFICER" : L"VCPD 警员")
                : (en ? L"CIVILIAN" : L"人质护盾");
        }
        const D2D1_COLOR_F lbl_col = ext.hostage_is_law != 0 ? law_blue : rgba(240, 232, 212);
        const float hp_pct = static_cast<float>(std::min<std::uint8_t>(ext.hostage_hp_pct, 100));
        const float hp_frac = hp_pct / 100.0f;
        const D2D1_COLOR_F hp_col = hp_frac < 0.30f ? coral : (hp_frac < 0.65f ? amber : rgba(94, 240, 168));

        if (bw >= 370.0f * d.s) {
            const float lbl_l = px + 196.0f * d.s;
            const float lbl_r = px + bw - 230.0f * d.s;
            if (lbl_r > lbl_l + 24.0f * d.s) {
                d.crisp_text(h_lbl, d.fonts.ui_tiny.Get(),
                             D2D1::RectF(lbl_l, py + 4.0f * d.s, lbl_r, py + 19.0f * d.s),
                             lbl_col, 0.95f, false);
            }
            // 人质血量条
            const float hb_x = px + bw - 226.0f * d.s;
            const float hb_w = 54.0f * d.s;
            const float hb_y = py + 10.0f * d.s;
            d.set_color(rgba(255, 255, 255, 0.14f));
            d.rt->FillRectangle(D2D1::RectF(hb_x, hb_y, hb_x + hb_w, hb_y + 4.0f * d.s), d.brush);
            d.set_color(hp_col, 0.96f);
            d.rt->FillRectangle(D2D1::RectF(hb_x, hb_y, hb_x + hb_w * hp_frac, hb_y + 4.0f * d.s), d.brush);
            wchar_t hp_buf[16]{};
            swprintf_s(hp_buf, L"%d%%", static_cast<int>(hp_pct));
            d.crisp_text(hp_buf, d.fonts.mono_tiny.Get(),
                         D2D1::RectF(hb_x + hb_w + 4.0f * d.s, py + 4.0f * d.s, hb_x + hb_w + 36.0f * d.s, py + 19.0f * d.s),
                         hp_col, 0.95f, false);
        }

        wchar_t hes_buf[48]{};
        if (ext.hostage_hesitating > 0) {
            if (en) swprintf_s(hes_buf, L"HESITATING %u", static_cast<unsigned>(ext.hostage_hesitating));
            else swprintf_s(hes_buf, L"犹豫敌军 %u", static_cast<unsigned>(ext.hostage_hesitating));
        } else {
            swprintf_s(hes_buf, L"%ls", en ? L"SHIELD LOCKED" : L"护盾吸收中");
        }
        d.crisp_text(hes_buf, d.fonts.ui_right_small.Get(),
                     D2D1::RectF(px + bw - 122.0f * d.s, py + 4.0f * d.s, px + bw - 10.0f * d.s, py + 19.0f * d.s),
                     ext.hostage_hesitating > 0 ? rgba(130, 236, 255) : rgba(242, 206, 128),
                     ext.hostage_hesitating > 0 ? pulse : 0.92f);

        // 底行：左侧状态说明 + 右侧 4 枚终结动作键帽（推扔 / 敲晕 / 处决 / 释放）
        const wchar_t* chip_zh[4]{L"推扔", L"敲晕", L"处决", L"释放"};
        const wchar_t* chip_en[4]{L"THROW", L"KO", L"EXEC", L"RELEASE"};
        const D2D1_COLOR_F chip_bdr[4]{amber, amber, coral, v5ext_kinetic_accent(f.theme, pal)};
        const D2D1_COLOR_F chip_txt[4]{rgba(255, 232, 166), rgba(255, 232, 166), rgba(255, 194, 204), rgba(196, 244, 255)};

        const float gap = 5.0f * d.s;
        const float chip_w = clamp_f((bw - 46.0f * d.s) * 0.135f, 44.0f * d.s, 64.0f * d.s);
        const float chip_h = 16.5f * d.s;
        const float total_chips = chip_w * 4.0f + gap * 3.0f;
        const float chips_x = px + bw - 10.0f * d.s - total_chips;
        const float chip_y = py + 24.0f * d.s;

        if (chips_x > px + 140.0f * d.s) {
            d.crisp_text(en ? L"SIDEARM AIM READY" : L"副手瞄准反击就绪", d.fonts.ui_tiny.Get(),
                         D2D1::RectF(px + 33.0f * d.s, chip_y, chips_x - 8.0f * d.s, chip_y + chip_h),
                         rgba(202, 188, 162), 0.90f, false);
        }
        for (int i = 0; i < 4; ++i) {
            const float cx = chips_x + static_cast<float>(i) * (chip_w + gap);
            v5ext_draw_chip(d, cx, chip_y, chip_w, chip_h,
                            en ? chip_en[i] : chip_zh[i],
                            d.fonts.ui_center_tiny.Get(),
                            chip_bdr[i], chip_txt[i], i == 2 ? 0.22f : 0.15f, 0.98f);
        }
    } else if (mode == 2) {
        // 优先级 2：马克思佩恩飞扑慢镜 / 战术翻滚（动能青主栏 + 倍率徽章 + 平滑无敌帧进度条）
        const D2D1_COLOR_F kcol = v5ext_kinetic_accent(f.theme, pal);
        const D2D1_COLOR_F fill_bg = rgba(8, 15, 24, 0.90f);

        d.draw_chamfer_panel(px, py, bw, bh, 6.0f * d.s, fill_bg, with_alpha(kcol, 0.76f), 0.98f);
        d.set_color(kcol, 0.98f);
        d.rt->FillRectangle(D2D1::RectF(px, py + 6.0f * d.s, px + 3.0f * d.s, py + bh), d.brush);
        d.rt->FillRectangle(D2D1::RectF(px + 6.0f * d.s, py, px + 60.0f * d.s, py + 1.8f * d.s), d.brush);

        draw_v5_protocol_icon_ext(d, 49, px + 19.0f * d.s, py + bh * 0.5f, 7.2f * d.s, kcol, 0.98f);

        const wchar_t* title = nullptr;
        if (ext.dive_active == 3) {
            title = en ? L"SHOOTDODGE // TACTICAL ROLL" : L"SHOOTDODGE // 战术翻滚";
        } else if (ext.dive_active == 2) {
            title = en ? L"SHOOTDODGE // PRONE RECOVERY" : L"SHOOTDODGE // 卧姿着陆连射";
        } else {
            title = en ? L"SHOOTDODGE // BULLET TIME" : L"SHOOTDODGE // 飞扑慢镜";
        }
        const float badge_w = 56.0f * d.s;
        d.crisp_text(title, d.fonts.ui_med.Get(),
                     D2D1::RectF(px + 33.0f * d.s, py + 4.0f * d.s, px + bw - badge_w - 16.0f * d.s, py + 21.0f * d.s),
                     rgba(232, 248, 255), 0.98f);

        const float ts = (std::isfinite(ext.dive_timescale) && ext.dive_timescale > 0.05f && ext.dive_timescale < 1.5f)
            ? ext.dive_timescale : 1.0f;
        wchar_t ts_buf[16]{};
        swprintf_s(ts_buf, L"%.2f\u00D7", ts);
        const bool is_slomo = ts < 0.96f;
        v5ext_draw_chip(d, px + bw - badge_w - 9.0f * d.s, py + 4.5f * d.s, badge_w, 16.0f * d.s,
                        ts_buf, d.fonts.mono_center.Get(),
                        is_slomo ? kcol : rgba(154, 178, 200),
                        is_slomo ? rgba(235, 252, 255) : rgba(186, 204, 222),
                        is_slomo ? 0.24f : 0.12f, 0.98f);

        // 底行：无敌帧平滑能量进度条（0.35s 满格）
        const float irem = (std::isfinite(ext.dive_iframe_rem_sec) && ext.dive_iframe_rem_sec > 0.0f)
            ? ext.dive_iframe_rem_sec : 0.0f;
        const float ifrac = clamp_f(irem / 0.35f, 0.0f, 1.0f);
        wchar_t if_buf[36]{};
        if (irem > 0.005f) {
            if (en) swprintf_s(if_buf, L"I-FRAME %.2fs", irem);
            else swprintf_s(if_buf, L"无敌帧 %.2fs", irem);
        } else {
            swprintf_s(if_buf, L"%ls", en ? L"AIM STEADY" : L"全向瞄准连射");
        }
        const float lbl_w = 82.0f * d.s;
        d.crisp_text(if_buf, d.fonts.mono_tiny.Get(),
                     D2D1::RectF(px + 33.0f * d.s, py + 23.0f * d.s, px + 33.0f * d.s + lbl_w, py + 38.0f * d.s),
                     ifrac > 0.01f ? kcol : rgba(146, 172, 196), 0.95f, false);

        const float track_x = px + 33.0f * d.s + lbl_w + 4.0f * d.s;
        const float track_r = px + bw - 10.0f * d.s;
        const float track_w = std::max(24.0f * d.s, track_r - track_x);
        const float track_y = py + 28.5f * d.s;
        const float track_h = 5.0f * d.s;
        d.set_color(rgba(255, 255, 255, 0.12f));
        d.rt->FillRectangle(D2D1::RectF(track_x, track_y, track_x + track_w, track_y + track_h), d.brush);
        if (ifrac > 0.005f) {
            const float fw = track_w * ifrac;
            d.set_color(kcol, 0.92f);
            d.rt->FillRectangle(D2D1::RectF(track_x, track_y, track_x + fw, track_y + track_h), d.brush);
            d.set_color(rgba(255, 255, 255), 0.95f * pulse);
            d.rt->FillRectangle(D2D1::RectF(std::max(track_x, track_x + fw - 3.0f * d.s), track_y - 0.8f * d.s,
                                            track_x + fw, track_y + track_h + 0.8f * d.s), d.brush);
        }
        // 四分刻度微线
        d.set_color(rgba(6, 12, 20, 0.72f));
        for (int k = 1; k <= 3; ++k) {
            const float tx = snapi(track_x + track_w * (static_cast<float>(k) * 0.25f));
            d.rt->FillRectangle(D2D1::RectF(tx, track_y, tx + 1.0f, track_y + track_h), d.brush);
        }
    } else if (mode == 3) {
        // 优先级 3：原生卧倒匍匐 + TLOU2 八向移动微标
        const D2D1_COLOR_F mint = rgba(94, 240, 168);
        const D2D1_COLOR_F fill_bg = rgba(8, 16, 15, 0.88f);

        d.draw_chamfer_panel(px, py, bw, bh, 6.0f * d.s, fill_bg, with_alpha(mint, 0.68f), 0.96f);
        d.set_color(mint, 0.96f);
        d.rt->FillRectangle(D2D1::RectF(px, py + 6.0f * d.s, px + 3.0f * d.s, py + bh), d.brush);
        d.rt->FillRectangle(D2D1::RectF(px + 6.0f * d.s, py, px + 50.0f * d.s, py + 1.6f * d.s), d.brush);

        draw_v5_protocol_icon_ext(d, 51, px + 19.0f * d.s, py + bh * 0.5f, 6.8f * d.s, mint, 0.96f);

        const bool has_8way = (ext.dir_move_active != 0);
        const float chip_w = has_8way ? 98.0f * d.s : 0.0f;
        const float text_r = px + bw - (has_8way ? (chip_w + 16.0f * d.s) : 12.0f * d.s);

        d.crisp_text(L"STANCE: PRONE", d.fonts.mono_tiny.Get(),
                     D2D1::RectF(px + 33.0f * d.s, py + 3.0f * d.s, text_r, py + 15.0f * d.s),
                     mint, 0.92f, false);
        d.crisp_text(en ? L"PRONE RESTORED · CRAWL & AIM" : L"原生卧倒匍匐 · 卧射与爬行就绪",
                     d.fonts.ui_small.Get(),
                     D2D1::RectF(px + 33.0f * d.s, py + 15.0f * d.s, text_r, py + 31.0f * d.s),
                     rgba(226, 248, 238), 0.98f);

        if (has_8way) {
            v5ext_draw_chip(d, px + bw - chip_w - 9.0f * d.s, py + 8.0f * d.s, chip_w, 18.0f * d.s,
                            en ? L"8-WAY MOVE ON" : L"TLOU2 八向 ON",
                            d.fonts.ui_center_tiny.Get(),
                            v5ext_kinetic_accent(f.theme, pal), rgba(212, 250, 255), 0.18f, 0.96f);
        }
    } else {
        // 优先级 4：真 3D 双持 + 精准零散布精巧状态条
        const D2D1_COLOR_F kcol = v5ext_kinetic_accent(f.theme, pal);
        const D2D1_COLOR_F gold = rgba(255, 208, 92);
        const D2D1_COLOR_F fill_bg = rgba(9, 14, 22, 0.84f);

        d.draw_chamfer_panel(px, py, bw, bh, 5.0f * d.s, fill_bg, with_alpha(kcol, 0.58f), 0.94f);
        d.set_color(kcol, 0.94f);
        d.rt->FillRectangle(D2D1::RectF(px, py + 5.0f * d.s, px + 2.8f * d.s, py + bh), d.brush);

        draw_v5_protocol_icon_ext(d, 46, px + 17.0f * d.s, py + bh * 0.5f, 6.2f * d.s, kcol, 0.96f);

        const bool zspread = (ext.perfect_aim_active != 0);
        const float pill_w = (zspread ? 88.0f : 68.0f) * d.s;
        d.crisp_text(en ? L"ARM BUS // DUAL WIELD" : L"ARM BUS // 双持齐射",
                     d.fonts.ui_small.Get(),
                     D2D1::RectF(px + 29.0f * d.s, py + 1.0f * d.s, px + bw - pill_w - 14.0f * d.s, py + bh - 1.0f * d.s),
                     rgba(224, 244, 255), 0.96f);

        v5ext_draw_chip(d, px + bw - pill_w - 8.0f * d.s, py + 5.0f * d.s, pill_w, 18.0f * d.s,
                        zspread ? L"ZERO SPREAD" : L"L+R SYNC",
                        d.fonts.mono_center.Get(),
                        zspread ? gold : kcol,
                        zspread ? rgba(255, 238, 178) : rgba(206, 246, 255),
                        zspread ? 0.20f : 0.15f, 0.96f);
    }
}

// ============================================================================
// 3. 200m 磁力抓钩 HUD（单点发光缆绳 / 双锚弹弓虚线缆 / 右下切角状态卡）
// ============================================================================

inline void draw_v5_grapple_hud(DrawCtx& d, const RenderFrame& f, const Palette& pal) noexcept {
    const auto& ext = f.v5_ext;
    if (ext.grapple_enabled == 0 && ext.grapple_tether_visible == 0 && ext.grapple_dual_visible == 0) {
        return;
    }

    const float w = static_cast<float>(f.width);
    const float h = static_cast<float>(f.height);
    const float core_x = f.safe_left;
    const float core_w = f.safe_width > 100.0f ? f.safe_width : w;
    const bool en = (f.english != 0);
    const D2D1_COLOR_F mint = rgba(94, 240, 168);
    const D2D1_COLOR_F cyan = v5ext_kinetic_accent(f.theme, pal);
    const D2D1_COLOR_F amber = rgba(255, 198, 72);
    const float ten = std::isfinite(ext.grapple_tension_01) ? clamp_f(ext.grapple_tension_01, 0.0f, 1.0f) : 0.0f;
    const float dist_m = std::isfinite(ext.grapple_dist_m) ? clamp_f(ext.grapple_dist_m, 0.0f, 250.0f) : 0.0f;

    // 3A. 单锚点磁力牵引缆绳
    if (ext.grapple_tether_visible != 0 && ext.grapple_dual_visible == 0 &&
        std::isfinite(ext.grapple_a_sx) && std::isfinite(ext.grapple_a_sy)) {
        const float ox = core_x + core_w * 0.5f;
        const float oy = h * 0.92f;
        const float ax = clamp_f(ext.grapple_a_sx, 0.02f, 0.98f) * w;
        const float ay = clamp_f(ext.grapple_a_sy, 0.02f, 0.98f) * h;
        const D2D1_COLOR_F line_col = v5ext_lerp_color(mint, cyan, ten * 0.55f);

        // 分层发光磁力缆（外柔光 + 暗对比衬边 + 高亮芯线 + 白色高光丝）
        d.set_color(line_col, 0.22f + 0.14f * ten);
        d.rt->DrawLine({ox, oy}, {ax, ay}, d.brush, (6.0f + 2.5f * ten) * d.s);
        d.set_color(rgba(0, 0, 0, 0.62f));
        d.rt->DrawLine({ox, oy}, {ax, ay}, d.brush, 3.2f * d.s);
        d.set_color(line_col, 0.96f);
        d.rt->DrawLine({ox, oy}, {ax, ay}, d.brush, (1.8f + 0.8f * ten) * d.s);
        d.set_color(rgba(235, 255, 248), 0.82f);
        d.rt->DrawLine({ox, oy}, {ax, ay}, d.brush, 0.8f * d.s);

        // 飞荡或翻檐时的动态能量游走光珠
        if (ext.grapple_state == 2 || ext.grapple_state == 3) {
            const float prog = std::fmod(f.anim_time_sec * 3.2f, 1.0f);
            const float bx = ox + (ax - ox) * prog;
            const float by = oy + (ay - oy) * prog;
            v5ext_draw_radial_glow(d, bx, by, 10.0f * d.s, 10.0f * d.s, line_col, 0.65f);
            d.set_color(rgba(255, 255, 255), 0.96f);
            d.rt->FillEllipse(D2D1::Ellipse({bx, by}, 2.4f * d.s, 2.4f * d.s), d.brush);
        }

        // 锚点磁力锁定环 + 张力外弧
        v5ext_draw_radial_glow(d, ax, ay, 22.0f * d.s, 22.0f * d.s, line_col, 0.26f);
        d.set_color(line_col, 0.18f);
        d.rt->FillEllipse(D2D1::Ellipse({ax, ay}, 12.0f * d.s, 12.0f * d.s), d.brush);
        d.set_color(line_col, 0.94f);
        d.rt->DrawEllipse(D2D1::Ellipse({ax, ay}, 12.0f * d.s, 12.0f * d.s), d.brush, 1.7f * d.s);
        const float rot = f.anim_time_sec * (1.4f + ten * 2.4f);
        for (int k = 0; k < 3; ++k) {
            d.draw_arc(ax, ay, 17.0f * d.s, rot + static_cast<float>(k) * (kPi * 2.0f / 3.0f),
                       0.68f, line_col, 1.25f * d.s, 0.82f, false);
        }
        if (ten > 0.02f) {
            d.draw_arc(ax, ay, 20.5f * d.s, -kPi * 0.5f, kPi * 2.0f * ten,
                       ten > 0.78f ? amber : cyan, 1.8f * d.s, 0.92f, false);
        }
        d.set_color(rgba(255, 255, 255), 0.96f);
        d.rt->FillEllipse(D2D1::Ellipse({ax, ay}, 2.4f * d.s, 2.4f * d.s), d.brush);

        // 锚点测距与翻檐/冲浪胶囊
        wchar_t lbl[64]{};
        if (ext.grapple_state == 4) {
            if (en) swprintf_s(lbl, L"ROOF SURF · %.0fm", dist_m);
            else swprintf_s(lbl, L"车顶冲浪 · %.0fm", dist_m);
        } else if (ext.grapple_state == 3) {
            if (en) swprintf_s(lbl, L"%.0fm · AUTO-VAULT", dist_m);
            else swprintf_s(lbl, L"%.0fm · 自动翻檐", dist_m);
        } else if (ext.grapple_state == 2) {
            if (en) swprintf_s(lbl, L"%.0fm · ZIPPING", dist_m);
            else swprintf_s(lbl, L"%.0fm · 飞荡牵引", dist_m);
        } else if (ext.grapple_state == 5) {
            if (en) swprintf_s(lbl, L"ANCHOR A · %.0fm", dist_m);
            else swprintf_s(lbl, L"锚点 A · %.0fm", dist_m);
        } else {
            if (en) swprintf_s(lbl, L"%.0fm · VAULT READY", dist_m);
            else swprintf_s(lbl, L"%.0fm · 可翻檐", dist_m);
        }
        const std::wstring wlbl(lbl);
        const float lw = clamp_f(d.measure_width(wlbl, d.fonts.ui_center_tiny.Get(), 170.0f * d.s) + 18.0f * d.s,
                                 78.0f * d.s, 176.0f * d.s);
        const float lh = 17.0f * d.s;
        const float lx = clamp_f(ax - lw * 0.5f, 8.0f * d.s, w - lw - 8.0f * d.s);
        const float ly = (ay - 39.0f * d.s >= 10.0f * d.s) ? (ay - 39.0f * d.s) : (ay + 24.0f * d.s);
        d.draw_chamfer_panel(lx, ly, lw, lh, 3.5f * d.s, rgba(7, 14, 21, 0.86f), with_alpha(line_col, 0.72f), 0.96f);
        d.crisp_text(wlbl, d.fonts.ui_center_tiny.Get(),
                     D2D1::RectF(lx, ly, lx + lw, ly + lh), line_col, 0.98f);
    }

    // 3B. 双锚点弹弓张力虚线缆（青 → 翡翠绿渐变 + 双磁力环）
    if (ext.grapple_dual_visible != 0 &&
        std::isfinite(ext.grapple_a_sx) && std::isfinite(ext.grapple_a_sy) &&
        std::isfinite(ext.grapple_b_sx) && std::isfinite(ext.grapple_b_sy)) {
        const float ax = clamp_f(ext.grapple_a_sx, 0.02f, 0.98f) * w;
        const float ay = clamp_f(ext.grapple_a_sy, 0.02f, 0.98f) * h;
        const float bx = clamp_f(ext.grapple_b_sx, 0.02f, 0.98f) * w;
        const float by = clamp_f(ext.grapple_b_sy, 0.02f, 0.98f) * h;
        const float dx = bx - ax;
        const float dy = by - ay;
        const float len = std::hypot(dx, dy);

        if (len > 4.0f) {
            const float ux = dx / len;
            const float uy = dy / len;
            // 底层连续能量微光缆
            d.set_color(v5ext_lerp_color(cyan, mint, 0.5f), 0.18f + 0.16f * ten);
            d.rt->DrawLine({ax, ay}, {bx, by}, d.brush, (5.5f + 2.5f * ten) * d.s);

            // 高张力渐变虚线段（弹弓收紧时相向流动）
            const float dash_len = 11.0f * d.s;
            const float step = 17.0f * d.s;
            const float phase = (ext.grapple_state == 6)
                ? std::fmod(f.anim_time_sec * 92.0f * d.s, step)
                : 0.0f;
            for (float pos = -phase; pos < len; pos += step) {
                const float s0 = std::max(0.0f, pos);
                const float s1 = std::min(len, pos + dash_len);
                if (s1 - s0 < 1.5f) continue;
                const float mid_t = ((s0 + s1) * 0.5f) / len;
                const D2D1_COLOR_F seg_col = v5ext_lerp_color(cyan, mint, mid_t);
                const D2D1_POINT_2F p0{ax + ux * s0, ay + uy * s0};
                const D2D1_POINT_2F p1{ax + ux * s1, ay + uy * s1};
                d.set_color(rgba(0, 0, 0, 0.65f));
                d.rt->DrawLine(p0, p1, d.brush, 4.0f * d.s);
                d.set_color(seg_col, 0.96f);
                d.rt->DrawLine(p0, p1, d.brush, (2.2f + 0.8f * ten) * d.s);
            }

            // 中点弹弓张力微标
            if (len > 92.0f * d.s) {
                const float mx = (ax + bx) * 0.5f;
                const float my = (ay + by) * 0.5f;
                wchar_t mbuf[32]{};
                swprintf_s(mbuf, L"\u00BB %d%% \u00AB", static_cast<int>(ten * 100.0f + 0.5f));
                const float mw = 64.0f * d.s;
                const float mh = 16.0f * d.s;
                const D2D1_COLOR_F mcol = ten > 0.78f ? amber : mint;
                d.draw_chamfer_panel(mx - mw * 0.5f, my - mh * 0.5f, mw, mh, 3.0f * d.s,
                                     rgba(7, 14, 21, 0.86f), with_alpha(mcol, 0.78f), 0.96f);
                d.crisp_text(mbuf, d.fonts.mono_center.Get(),
                             D2D1::RectF(mx - mw * 0.5f, my - mh * 0.5f, mx + mw * 0.5f, my + mh * 0.5f),
                             mcol, 0.98f);
            }
        }

        auto draw_anchor_node = [&](float nx, float ny, D2D1_COLOR_F ncol, const wchar_t* tag, bool spin_ccw) noexcept {
            v5ext_draw_radial_glow(d, nx, ny, 20.0f * d.s, 20.0f * d.s, ncol, 0.28f);
            d.set_color(ncol, 0.20f);
            d.rt->FillEllipse(D2D1::Ellipse({nx, ny}, 11.5f * d.s, 11.5f * d.s), d.brush);
            d.set_color(ncol, 0.96f);
            d.rt->DrawEllipse(D2D1::Ellipse({nx, ny}, 11.5f * d.s, 11.5f * d.s), d.brush, 1.8f * d.s);
            const float rot = (spin_ccw ? -1.0f : 1.0f) * f.anim_time_sec * 2.2f;
            for (int k = 0; k < 2; ++k) {
                d.draw_arc(nx, ny, 16.0f * d.s, rot + static_cast<float>(k) * kPi, 1.05f, ncol, 1.3f * d.s, 0.84f, false);
            }
            d.set_color(rgba(255, 255, 255), 0.96f);
            d.rt->FillEllipse(D2D1::Ellipse({nx, ny}, 2.4f * d.s, 2.4f * d.s), d.brush);

            const std::wstring wtag(tag);
            const float tw = clamp_f(d.measure_width(wtag, d.fonts.ui_center_tiny.Get(), 176.0f * d.s) + 16.0f * d.s,
                                     64.0f * d.s, 180.0f * d.s);
            const float th = 16.5f * d.s;
            const float tx = clamp_f(nx - tw * 0.5f, 8.0f * d.s, w - tw - 8.0f * d.s);
            const float ty = (ny + 20.0f * d.s + th <= h - 10.0f * d.s) ? (ny + 20.0f * d.s) : (ny - 36.0f * d.s);
            d.draw_chamfer_panel(tx, ty, tw, th, 3.0f * d.s, rgba(7, 14, 21, 0.86f), with_alpha(ncol, 0.72f), 0.96f);
            d.crisp_text(wtag, d.fonts.ui_center_tiny.Get(),
                         D2D1::RectF(tx, ty, tx + tw, ty + th), ncol, 0.98f);
        };

        draw_anchor_node(ax, ay, cyan, en ? L"ANCHOR A" : L"锚点 A", false);
        const wchar_t* tag_b = (ext.grapple_state == 6)
            ? (en ? L"ANCHOR B · SLINGSHOT" : L"锚点 B · 弹弓收紧")
            : (en ? L"ANCHOR B" : L"锚点 B");
        draw_anchor_node(bx, by, mint, tag_b, true);
    }

    // 3C. 右下紧凑切角状态卡（安全区内 core_x + core_w - 284*s，避让底栏）
    if (ext.grapple_enabled != 0) {
        const D2D1_RECT_F cr = v5ext_grapple_card_rect(f, d.s);
        const float cx = cr.left;
        const float cy = cr.top;
        const float cw = cr.right - cr.left;
        const float ch = cr.bottom - cr.top;
        const bool hot = (ext.grapple_state == 2 || ext.grapple_state == 3 || ext.grapple_state == 6);
        const D2D1_COLOR_F accent = hot ? mint : cyan;

        d.draw_chamfer_panel(cx, cy, cw, ch, 7.0f * d.s, pal.card_bg, with_alpha(accent, 0.60f), 0.96f);
        d.set_color(accent, 0.96f);
        d.rt->FillRectangle(D2D1::RectF(cx, cy + 7.0f * d.s, cx + 3.0f * d.s, cy + ch), d.brush);
        d.rt->FillRectangle(D2D1::RectF(cx + 7.0f * d.s, cy, cx + 56.0f * d.s, cy + 1.8f * d.s), d.brush);

        draw_v5_protocol_icon_ext(d, 55, cx + 17.0f * d.s, cy + 13.0f * d.s, 5.5f * d.s, accent, 0.98f);
        d.crisp_text(en ? L"MAG-GRAPPLE // 200M" : L"MAG-GRAPPLE // 磁力抓钩", d.fonts.mono_small.Get(),
                     D2D1::RectF(cx + 27.0f * d.s, cy + 4.0f * d.s, cx + cw - 66.0f * d.s, cy + 21.0f * d.s),
                     rgba(234, 248, 255), 0.98f);
        v5ext_draw_chip(d, cx + cw - 62.0f * d.s, cy + 5.0f * d.s, 53.0f * d.s, 14.5f * d.s,
                        L"200m", d.fonts.mono_center.Get(), accent, accent, 0.16f, 0.96f);

        d.set_color(rgba(255, 255, 255, 0.10f));
        d.rt->FillRectangle(D2D1::RectF(cx + 10.0f * d.s, cy + 23.0f * d.s, cx + cw - 10.0f * d.s, cy + 24.0f * d.s), d.brush);

        wchar_t state_w[64]{};
        D2D1_COLOR_F st_col = mint;
        switch (ext.grapple_state) {
            case 1:
                swprintf_s(state_w, L"%ls", en ? L"TARGET LOCKED · VAULT READY" : L"目标已锁 · 可翻檐飞荡");
                st_col = mint;
                break;
            case 2:
                swprintf_s(state_w, L"%ls", en ? L"ZIPPING TO ANCHOR" : L"高速飞荡牵引中");
                st_col = mint;
                break;
            case 3:
                swprintf_s(state_w, L"%ls", en ? L"AUTO-VAULTING LEDGE" : L"屋顶自动翻檐越障");
                st_col = mint;
                break;
            case 4:
                swprintf_s(state_w, L"%ls", en ? L"ROOF SURF STABILIZED" : L"车顶冲浪稳定中");
                st_col = cyan;
                break;
            case 5:
                swprintf_s(state_w, L"%ls", en ? L"ANCHOR A SET · LOCK B" : L"锚点 A 已定 · 请锁锚点 B");
                st_col = amber;
                break;
            case 6:
                swprintf_s(state_w, L"%ls", en ? L"DUAL SLINGSHOT TENSION" : L"双锚点弹弓收紧中");
                st_col = amber;
                break;
            default:
                swprintf_s(state_w, L"%ls", en ? L"STANDBY · AIM & FIRE" : L"待命 · 瞄准屋顶或载具发射");
                st_col = rgba(186, 206, 224);
                break;
        }
        d.crisp_text(state_w, d.fonts.ui_small.Get(),
                     D2D1::RectF(cx + 12.0f * d.s, cy + 26.0f * d.s, cx + cw - 58.0f * d.s, cy + 43.0f * d.s),
                     st_col, 0.98f);

        wchar_t rng_w[20]{};
        if (ext.grapple_state == 6) swprintf_s(rng_w, L"%d%%", static_cast<int>(ten * 100.0f + 0.5f));
        else if (ext.grapple_state == 0 && dist_m < 0.5f) swprintf_s(rng_w, L"--");
        else swprintf_s(rng_w, L"%.0fm", dist_m);
        d.crisp_text(rng_w, d.fonts.mono_right.Get(),
                     D2D1::RectF(cx + cw - 62.0f * d.s, cy + 26.0f * d.s, cx + cw - 10.0f * d.s, cy + 43.0f * d.s),
                     accent, 0.96f);

        // 底行：状态摘要 + 张力/距离微槽
        std::wstring sub_w = utf8_to_wide(ext.p4_status_tag, sizeof(ext.p4_status_tag));
        if (sub_w.empty()) {
            sub_w = en ? L"ROOF SURF ON · 200M MAX" : L"车顶冲浪稳定 · 射程 200m";
        }
        d.crisp_text(sub_w, d.fonts.ui_tiny.Get(),
                     D2D1::RectF(cx + 12.0f * d.s, cy + 45.0f * d.s, cx + cw - 92.0f * d.s, cy + 59.0f * d.s),
                     rgba(136, 158, 180), 0.92f, false);

        const float meter_x = cx + cw - 86.0f * d.s;
        const float meter_w = 76.0f * d.s;
        const float meter_y = cy + 50.0f * d.s;
        const float meter_f = (ext.grapple_tether_visible != 0 || ext.grapple_dual_visible != 0)
            ? std::max(ten, clamp_f(dist_m / 200.0f, 0.0f, 1.0f))
            : clamp_f(dist_m / 200.0f, 0.0f, 1.0f);
        d.set_color(rgba(255, 255, 255, 0.12f));
        d.rt->FillRectangle(D2D1::RectF(meter_x, meter_y, meter_x + meter_w, meter_y + 4.0f * d.s), d.brush);
        d.set_color(accent, 0.92f);
        d.rt->FillRectangle(D2D1::RectF(meter_x, meter_y, meter_x + meter_w * meter_f, meter_y + 4.0f * d.s), d.brush);
    }
}

// ============================================================================
// 4. 超人神明模式 HUD（超音速音障气锥 / 双眼热视线激光束 / 右下 Apex 卡片）
// ============================================================================

inline void draw_v5_superman_hud(DrawCtx& d, const RenderFrame& f, const Palette& pal) noexcept {
    const auto& ext = f.v5_ext;
    const bool mach_active = (ext.super_state == 3 || ext.sonic_boom_flash > 0);
    const bool heat_active = (ext.heat_firing != 0 && ext.heat_hit_valid != 0 &&
                              std::isfinite(ext.heat_eye_l_sx) && std::isfinite(ext.heat_eye_l_sy) &&
                              std::isfinite(ext.heat_eye_r_sx) && std::isfinite(ext.heat_eye_r_sy) &&
                              std::isfinite(ext.heat_hit_sx) && std::isfinite(ext.heat_hit_sy));
    if (ext.super_enabled == 0 && !mach_active && !heat_active) {
        return;
    }

    const float w = static_cast<float>(f.width);
    const float h = static_cast<float>(f.height);
    const bool en = (f.english != 0);
    const D2D1_COLOR_F cyan = v5ext_kinetic_accent(f.theme, pal);

    // 4A. 超音速音障气锥与音爆闪烁脉冲
    if (mach_active) {
        const float cx = w * 0.5f;
        const float cy = h * 0.48f;
        const float boom_a = clamp_f(static_cast<float>(ext.sonic_boom_flash) / 255.0f, 0.0f, 1.0f);
        const float mach_val = std::isfinite(ext.super_mach) ? std::max(0.0f, ext.super_mach) : 1.0f;
        const float mach_a = (ext.super_state == 3)
            ? clamp_f(0.46f + (mach_val - 1.0f) * 0.42f, 0.46f, 0.88f)
            : 0.0f;
        const float cone_a = std::max(boom_a, mach_a);

        // 3 层向心外扩的半透明超音速气动激波环
        for (int ring = 0; ring < 3; ++ring) {
            const float cyc = std::fmod(f.anim_time_sec * 2.4f + static_cast<float>(ring) * 0.3333f, 1.0f);
            const float rad = (62.0f + cyc * 176.0f) * d.s;
            const float env = (cyc < 0.16f ? (cyc / 0.16f) : (1.0f - cyc) / 0.84f);
            const float ra = clamp_f(env * cone_a, 0.0f, 1.0f);
            if (ra <= 0.01f) continue;
            const float rx = rad * 1.16f;
            const float ry = rad * 0.92f;

            // 外柔光环
            d.set_color(cyan, 0.16f * ra);
            d.rt->DrawEllipse(D2D1::Ellipse({cx, cy}, rx, ry), d.brush, 5.2f * d.s);
            // 分段激波虚线环（12 段）
            constexpr int kArcs = 12;
            const float step = (kPi * 2.0f) / static_cast<float>(kArcs);
            const float rot = f.anim_time_sec * (ring % 2 == 0 ? 0.55f : -0.42f);
            for (int k = 0; k < kArcs; ++k) {
                const float a0 = rot + static_cast<float>(k) * step + 0.08f;
                v5ext_draw_ellipse_arc(d, cx, cy, rx, ry, a0, step * 0.52f, rgba(196, 248, 255), 1.8f * d.s, 0.56f * ra);
            }
            // 内层白雾气锥细缘
            d.set_color(rgba(255, 255, 255), 0.34f * ra);
            d.rt->DrawEllipse(D2D1::Ellipse({cx, cy}, rx - 3.5f * d.s, ry - 3.5f * d.s), d.brush, 0.95f * d.s);
        }

        // 超音速外圈 12 向高速气流放射线
        if (ext.super_state == 3) {
            const float inner_r = 148.0f * d.s;
            const float outer_r = 212.0f * d.s;
            for (int k = 0; k < 12; ++k) {
                const float ang = static_cast<float>(k) * (kPi / 6.0f) + 0.13f;
                const float jitter = std::fmod(f.anim_time_sec * 4.5f + static_cast<float>(k) * 0.27f, 1.0f);
                const float r0 = inner_r + jitter * 22.0f * d.s;
                const float r1 = outer_r + jitter * 36.0f * d.s;
                d.set_color(rgba(182, 244, 255), 0.26f * mach_a * (1.0f - jitter * 0.6f));
                d.rt->DrawLine({cx + std::cos(ang) * r0 * 1.15f, cy + std::sin(ang) * r0 * 0.92f},
                               {cx + std::cos(ang) * r1 * 1.15f, cy + std::sin(ang) * r1 * 0.92f},
                               d.brush, 1.2f * d.s);
            }
        }

        // 突破音障瞬间冲击波闪烁脉冲
        if (boom_a > 0.01f) {
            const float shock_r = (92.0f + (1.0f - boom_a) * 320.0f) * d.s;
            v5ext_draw_radial_glow(d, cx, cy, 185.0f * d.s, 145.0f * d.s, rgba(168, 242, 255), 0.24f * boom_a);
            d.set_color(rgba(220, 252, 255), 0.72f * boom_a);
            d.rt->DrawEllipse(D2D1::Ellipse({cx, cy}, shock_r * 1.16f, shock_r * 0.92f), d.brush, (3.2f * boom_a + 1.0f) * d.s);
            d.set_color(rgba(160, 240, 255), 0.10f * boom_a);
            d.rt->FillRectangle(D2D1::RectF(0.0f, 0.0f, w, h), d.brush);
        }
    }

    // 4B. 双眼高能热视线激光束 + 落点辐射耀斑
    if (heat_active) {
        D2D1_COLOR_F outer_col = rgba(255, 72, 24);
        D2D1_COLOR_F mid_col = rgba(255, 118, 42);
        D2D1_COLOR_F core_col = rgba(255, 248, 226);
        switch (ext.heat_mode) {
            case 1: // 切割：猩红品红
                outer_col = rgba(255, 22, 92);
                mid_col = rgba(255, 56, 138);
                core_col = rgba(255, 234, 246);
                break;
            case 2: // 爆破：琥珀耀金
                outer_col = rgba(255, 148, 20);
                mid_col = rgba(255, 208, 66);
                core_col = rgba(255, 252, 232);
                break;
            case 3: // 自动锁头：Kiroshi 霓虹青红
                outer_col = rgba(5, 217, 232);
                mid_col = rgba(255, 42, 109);
                core_col = rgba(255, 246, 250);
                break;
            default: // 0 灼烧：炽烈橙红
                break;
        }

        const float lx = clamp_f(ext.heat_eye_l_sx, -0.05f, 1.05f) * w;
        const float ly = clamp_f(ext.heat_eye_l_sy, -0.05f, 1.05f) * h;
        const float rx = clamp_f(ext.heat_eye_r_sx, -0.05f, 1.05f) * w;
        const float ry = clamp_f(ext.heat_eye_r_sy, -0.05f, 1.05f) * h;
        const float hx = clamp_f(ext.heat_hit_sx, 0.01f, 0.99f) * w;
        const float hy = clamp_f(ext.heat_hit_sy, 0.01f, 0.99f) * h;
        const float flick = 0.88f + 0.12f * std::sin(f.anim_time_sec * 42.0f);

        auto draw_laser_beam = [&](float ex, float ey) noexcept {
            // 眼部起源能量辉光
            v5ext_draw_radial_glow(d, ex, ey, 14.0f * d.s * flick, 14.0f * d.s * flick, mid_col, 0.56f);
            // 四层高能光束（外层散射辉光 + 中层模式色晕 + 主束体 + 炽白核心）
            d.set_color(outer_col, 0.22f);
            d.rt->DrawLine({ex, ey}, {hx, hy}, d.brush, 13.0f * d.s * flick);
            d.set_color(mid_col, 0.48f);
            d.rt->DrawLine({ex, ey}, {hx, hy}, d.brush, 7.2f * d.s * flick);
            d.set_color(mid_col, 0.94f);
            d.rt->DrawLine({ex, ey}, {hx, hy}, d.brush, 3.4f * d.s);
            d.set_color(core_col, 0.98f);
            d.rt->DrawLine({ex, ey}, {hx, hy}, d.brush, 1.45f * d.s);
            d.set_color(core_col, 0.98f);
            d.rt->FillEllipse(D2D1::Ellipse({ex, ey}, 2.8f * d.s, 2.8f * d.s), d.brush);
        };
        draw_laser_beam(lx, ly);
        draw_laser_beam(rx, ry);

        // 落点辐射耀斑与十字星芒
        v5ext_draw_radial_glow(d, hx, hy, 36.0f * d.s * flick, 36.0f * d.s * flick, outer_col, 0.48f);
        v5ext_draw_radial_glow(d, hx, hy, 16.0f * d.s * flick, 16.0f * d.s * flick, mid_col, 0.78f);
        const float sp = 14.0f * d.s * flick;
        d.set_color(core_col, 0.86f);
        d.rt->DrawLine({hx - sp, hy}, {hx + sp, hy}, d.brush, 1.4f * d.s);
        d.rt->DrawLine({hx, hy - sp}, {hx, hy + sp}, d.brush, 1.4f * d.s);
        d.set_color(core_col, 0.98f);
        d.rt->FillEllipse(D2D1::Ellipse({hx, hy}, 4.5f * d.s, 4.5f * d.s), d.brush);

        // 模式 3（自动锁头）：Kiroshi 青红目标锁菱标
        if (ext.heat_mode == 3) {
            const float dr = 13.5f * d.s;
            const D2D1_POINT_2F dm[4]{{hx, hy - dr}, {hx + dr, hy}, {hx, hy + dr}, {hx - dr, hy}};
            v5ext_draw_polygon(d, dm, 4, rgba(0, 0, 0, 0.75f), 3.0f * d.s, 0.0f, 0.78f);
            v5ext_draw_polygon(d, dm, 4, rgba(5, 217, 232), 1.6f * d.s, 0.14f, 0.96f);
            const float idr = 8.0f * d.s;
            const D2D1_POINT_2F idm[4]{{hx, hy - idr}, {hx + idr, hy}, {hx, hy + idr}, {hx - idr, hy}};
            v5ext_draw_polygon(d, idm, 4, rgba(255, 42, 109), 1.35f * d.s, 0.16f, 0.98f);
            d.crisp_text(en ? L"HEADLOCK" : L"锁头", d.fonts.mono_center.Get(),
                         D2D1::RectF(hx - 42.0f * d.s, hy - dr - 16.0f * d.s, hx + 42.0f * d.s, hy - dr - 2.0f * d.s),
                         rgba(5, 217, 232), 0.98f);
        }
    }

    // 4C. 右下紧凑切角超人状态卡
    if (ext.super_enabled != 0) {
        const D2D1_RECT_F cr = v5ext_super_card_rect(f, d.s);
        const float cx = cr.left;
        const float cy = cr.top;
        const float cw = cr.right - cr.left;
        const float ch = cr.bottom - cr.top;
        const D2D1_COLOR_F crimson = rgba(255, 76, 104);
        const D2D1_COLOR_F amber = rgba(255, 198, 72);
        const D2D1_COLOR_F accent = (ext.super_state == 3 || ext.heat_firing != 0) ? crimson
            : (ext.super_state == 4 ? amber : rgba(255, 106, 126));
        const float pulse = 0.72f + 0.28f * std::sin(f.anim_time_sec * 6.5f);

        d.draw_chamfer_panel(cx, cy, cw, ch, 7.0f * d.s, pal.card_bg, with_alpha(accent, 0.64f), 0.96f);
        d.set_color(accent, 0.96f);
        d.rt->FillRectangle(D2D1::RectF(cx, cy + 7.0f * d.s, cx + 3.0f * d.s, cy + ch), d.brush);
        d.rt->FillRectangle(D2D1::RectF(cx + 7.0f * d.s, cy, cx + 58.0f * d.s, cy + 1.8f * d.s), d.brush);

        draw_v5_protocol_icon_ext(d, 56, cx + 17.0f * d.s, cy + 13.0f * d.s, 5.8f * d.s, accent, 0.98f);
        d.crisp_text(en ? L"APEX PROTOCOL // GOD" : L"APEX PROTOCOL // 超人神明", d.fonts.mono_small.Get(),
                     D2D1::RectF(cx + 27.0f * d.s, cy + 4.0f * d.s, cx + cw - 62.0f * d.s, cy + 21.0f * d.s),
                     rgba(244, 246, 255), 0.98f);
        v5ext_draw_chip(d, cx + cw - 58.0f * d.s, cy + 5.0f * d.s, 49.0f * d.s, 14.5f * d.s,
                        ext.super_state == 3 ? L"MACH" : L"ACTIVE",
                        d.fonts.mono_center.Get(),
                        accent, ext.super_state == 3 ? rgba(255, 232, 238) : accent,
                        ext.super_state == 3 ? 0.28f : 0.16f, ext.super_state == 3 ? pulse : 0.96f);

        d.set_color(rgba(255, 255, 255, 0.10f));
        d.rt->FillRectangle(D2D1::RectF(cx + 10.0f * d.s, cy + 23.0f * d.s, cx + cw - 10.0f * d.s, cy + 24.0f * d.s), d.brush);

        // 飞行姿态 + 速度（MPH / MACH）
        const wchar_t* fl_txt = nullptr;
        D2D1_COLOR_F fl_col = cyan;
        switch (ext.super_state) {
            case 1: fl_txt = en ? L"HOVERING" : L"浮空悬停"; fl_col = cyan; break;
            case 2: fl_txt = en ? L"FLIGHT" : L"极速飞行"; fl_col = cyan; break;
            case 3: fl_txt = en ? L"SUPERSONIC" : L"音障突破"; fl_col = rgba(150, 244, 255); break;
            case 4: fl_txt = en ? L"CARRYING VEH" : L"举起载具中"; fl_col = amber; break;
            default: fl_txt = en ? L"GROUNDED" : L"地面待命"; fl_col = rgba(186, 206, 224); break;
        }
        d.crisp_text(fl_txt, d.fonts.ui_small.Get(),
                     D2D1::RectF(cx + 12.0f * d.s, cy + 26.0f * d.s, cx + 114.0f * d.s, cy + 43.0f * d.s),
                     fl_col, 0.98f);

        const float mph = std::isfinite(ext.super_speed_mph) ? std::max(0.0f, ext.super_speed_mph) : 0.0f;
        const float mach = std::isfinite(ext.super_mach) ? std::max(0.0f, ext.super_mach) : 0.0f;
        wchar_t spd_w[48]{};
        if (mach >= 0.85f || ext.super_state == 3) {
            swprintf_s(spd_w, L"MACH %.2f · %.0f MPH", mach, mph);
        } else {
            swprintf_s(spd_w, L"%.0f MPH · M%.2f", mph, mach);
        }
        d.crisp_text(spd_w, d.fonts.mono_right.Get(),
                     D2D1::RectF(cx + 108.0f * d.s, cy + 26.0f * d.s, cx + cw - 10.0f * d.s, cy + 43.0f * d.s),
                     (ext.super_state == 3 || mach >= 1.0f) ? rgba(132, 244, 255) : rgba(226, 240, 252), 0.98f);

        // 底行：热视线模式徽章 + 举载具状态
        const wchar_t* hm_zh[4]{L"热视线 · 灼烧", L"热视线 · 切割", L"热视线 · 爆破", L"热视线 · 锁头"};
        const wchar_t* hm_en[4]{L"HEAT · BURN", L"HEAT · CUT", L"HEAT · BLAST", L"HEAT · HEADLOCK"};
        const D2D1_COLOR_F hm_col[4]{
            rgba(255, 118, 48), rgba(255, 62, 142), rgba(255, 206, 66), rgba(5, 217, 232)
        };
        const std::uint8_t hi = ext.heat_mode < 4 ? ext.heat_mode : 0;
        const float hm_w = 122.0f * d.s;
        v5ext_draw_chip(d, cx + 11.0f * d.s, cy + 47.0f * d.s, hm_w, 17.5f * d.s,
                        en ? hm_en[hi] : hm_zh[hi],
                        d.fonts.ui_center_tiny.Get(),
                        hm_col[hi],
                        ext.heat_firing != 0 ? rgba(255, 255, 255) : hm_col[hi],
                        ext.heat_firing != 0 ? 0.34f : 0.16f,
                        ext.heat_firing != 0 ? pulse : 0.96f);

        const float right_x = cx + 11.0f * d.s + hm_w + 6.0f * d.s;
        const float right_w = cx + cw - 10.0f * d.s - right_x;
        if (ext.super_state == 4) {
            v5ext_draw_chip(d, right_x, cy + 47.0f * d.s, right_w, 17.5f * d.s,
                            en ? L"CARRY · THROW" : L"举载具就绪",
                            d.fonts.ui_center_tiny.Get(), amber, rgba(255, 236, 176), 0.24f, pulse);
        } else {
            std::wstring stag = utf8_to_wide(ext.p4_status_tag, sizeof(ext.p4_status_tag));
            if (stag.empty()) {
                stag = en ? L"APEX FLIGHT ON" : L"神明协议在线";
            }
            d.crisp_text(stag, d.fonts.ui_right_small.Get(),
                         D2D1::RectF(right_x, cy + 47.0f * d.s, cx + cw - 10.0f * d.s, cy + 64.5f * d.s),
                         rgba(154, 182, 206), 0.92f, false);
        }
    }
}

// ============================================================================
// 5. 精确脏矩形边界扩展（保证局部刷新 240Hz 低开销且零残影）
// ============================================================================

inline void expand_v5_ext_bounds(const RenderFrame& f, float s, RECT& box) noexcept {
    if (!has_v5_ext_active(f)) return;
    const auto& ext = f.v5_ext;
    const float w = static_cast<float>(f.width);
    const float h = static_cast<float>(f.height);

    // 超音速音障气锥 / 音爆全屏闪烁 / 双束热视线激光时直接全屏覆盖，确保绝无像素残影
    if (ext.super_state == 3 || ext.sonic_boom_flash > 0 ||
        (ext.heat_firing != 0 && ext.heat_hit_valid != 0)) {
        v5ext_expand_rect(box, 0.0f, 0.0f, w, h, 0.0f);
        return;
    }

    // 1. 中下方战术反射栏边界
    if (v5ext_tactical_mode(ext) != 0) {
        const D2D1_RECT_F tr = v5ext_tactical_bar_rect(f, s);
        v5ext_expand_rect(box, tr.left, tr.top, tr.right, tr.bottom, 12.0f * s + 4.0f);
    }

    // 2. 单锚点磁力抓钩缆绳、锁定环与距离标签边界（含贴边夹紧后的标签横向外扩）
    if (ext.grapple_tether_visible != 0 && ext.grapple_dual_visible == 0 &&
        std::isfinite(ext.grapple_a_sx) && std::isfinite(ext.grapple_a_sy)) {
        const float core_x = f.safe_left;
        const float core_w = f.safe_width > 100.0f ? f.safe_width : w;
        const float ox = core_x + core_w * 0.5f;
        const float oy = h * 0.92f;
        const float ax = clamp_f(ext.grapple_a_sx, 0.02f, 0.98f) * w;
        const float ay = clamp_f(ext.grapple_a_sy, 0.02f, 0.98f) * h;
        const float max_lw = 178.0f * s;
        const float lx0 = clamp_f(ax - max_lw * 0.5f, 6.0f * s, std::max(6.0f * s, w - max_lw - 6.0f * s));
        v5ext_expand_rect(box, ox, oy, ax, ay, 18.0f * s + 6.0f);
        v5ext_expand_rect(box, std::min(ax - 28.0f * s, lx0), ay - 46.0f * s,
                          std::max(ax + 28.0f * s, lx0 + max_lw), ay + 48.0f * s, 8.0f);
    }

    // 3. 双锚点弹弓虚线缆、双磁力环、中点张力牌与锚点标签边界（含贴边夹紧后的标签横向外扩）
    if (ext.grapple_dual_visible != 0 &&
        std::isfinite(ext.grapple_a_sx) && std::isfinite(ext.grapple_a_sy) &&
        std::isfinite(ext.grapple_b_sx) && std::isfinite(ext.grapple_b_sy)) {
        const float ax = clamp_f(ext.grapple_a_sx, 0.02f, 0.98f) * w;
        const float ay = clamp_f(ext.grapple_a_sy, 0.02f, 0.98f) * h;
        const float bx = clamp_f(ext.grapple_b_sx, 0.02f, 0.98f) * w;
        const float by = clamp_f(ext.grapple_b_sy, 0.02f, 0.98f) * h;
        const float max_tw = 182.0f * s;
        const float ax0 = clamp_f(ax - max_tw * 0.5f, 6.0f * s, std::max(6.0f * s, w - max_tw - 6.0f * s));
        const float bx0 = clamp_f(bx - max_tw * 0.5f, 6.0f * s, std::max(6.0f * s, w - max_tw - 6.0f * s));
        v5ext_expand_rect(box, ax, ay, bx, by, 18.0f * s + 6.0f);
        v5ext_expand_rect(box, std::min(ax - 26.0f * s, ax0), ay - 44.0f * s,
                          std::max(ax + 26.0f * s, ax0 + max_tw), ay + 46.0f * s, 8.0f);
        v5ext_expand_rect(box, std::min(bx - 26.0f * s, bx0), by - 44.0f * s,
                          std::max(bx + 26.0f * s, bx0 + max_tw), by + 46.0f * s, 8.0f);
        const float mx = (ax + bx) * 0.5f;
        const float my = (ay + by) * 0.5f;
        v5ext_expand_rect(box, mx - 40.0f * s, my - 16.0f * s, mx + 40.0f * s, my + 16.0f * s, 6.0f);
    }

    // 4. 右下磁力抓钩与超人神明卡片边界
    if (ext.grapple_enabled != 0) {
        const D2D1_RECT_F gr = v5ext_grapple_card_rect(f, s);
        v5ext_expand_rect(box, gr.left, gr.top, gr.right, gr.bottom, 12.0f * s + 4.0f);
    }
    if (ext.super_enabled != 0) {
        const D2D1_RECT_F sr = v5ext_super_card_rect(f, s);
        v5ext_expand_rect(box, sr.left, sr.top, sr.right, sr.bottom, 12.0f * s + 4.0f);
    }
}

#endif  // CYBERMENU_V5_HUD_D2D_EXT_IMPL_GUARD
#endif  // V5_HUD_D2D_EXT_STRUCT_ONLY
