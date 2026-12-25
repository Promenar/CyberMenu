// CyberMenu v4 Direct2D + DirectWrite + WIC 渲染器（纯 Win32 分层窗口 1:1 物理像素对齐）
// 支持三套完整主题（A 曜石玻璃 / B 游戏原版融合 Vice Native / C 战术目镜 HUD NEURAL OS）
// 以及每套主题专属的呼出 / 退出动效，并复用同一指令流离线导出 PNG 用于视觉验收测试。
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#include <d2d1.h>
#include <dwrite.h>
#include <wincodec.h>
#include <wrl/client.h>

#include <algorithm>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <deque>
#include <memory>
#include <string>
#include <unordered_map>
#include <vector>

#pragma comment(lib, "d2d1.lib")
#pragma comment(lib, "dwrite.lib")
#pragma comment(lib, "gdi32.lib")
#pragma comment(lib, "user32.lib")
#pragma comment(lib, "ole32.lib")
#pragma comment(lib, "windowscodecs.lib")

namespace menu_d2d {

using Microsoft::WRL::ComPtr;

constexpr std::uint8_t kCmdFillRect        = 0;
constexpr std::uint8_t kCmdStrokeRect      = 1;
constexpr std::uint8_t kCmdFillRounded     = 2;
constexpr std::uint8_t kCmdStrokeRounded   = 3;
constexpr std::uint8_t kCmdFillGradH       = 4;
constexpr std::uint8_t kCmdFillGradV       = 5;
constexpr std::uint8_t kCmdFillChamfer     = 6;
constexpr std::uint8_t kCmdStrokeChamfer   = 7;
constexpr std::uint8_t kCmdLine            = 8;
constexpr std::uint8_t kCmdText            = 9;
constexpr std::uint8_t kCmdIcon            = 10;
constexpr std::uint8_t kCmdImageFile       = 11;
constexpr std::uint8_t kCmdStar            = 12;
constexpr std::uint8_t kCmdChevron         = 13;
constexpr std::uint8_t kCmdLoupe           = 14;
constexpr std::uint8_t kCmdShieldLogo      = 15;
constexpr std::uint8_t kCmdGrid            = 16;
constexpr std::uint8_t kCmdPushClipRect    = 17;
constexpr std::uint8_t kCmdPushClipChamfer = 18;
constexpr std::uint8_t kCmdPopClip         = 19;
constexpr std::uint8_t kCmdCircle          = 20;
constexpr std::uint8_t kCmdDiamond         = 21;
constexpr std::uint8_t kCmdCheck           = 22;

// 字体档位（flags 低 4 位）
constexpr std::uint8_t kFontBody       = 0;  // 14.0 regular
constexpr std::uint8_t kFontBold       = 1;  // 14.0 bold
constexpr std::uint8_t kFontMedium     = 2;  // 13.0 regular
constexpr std::uint8_t kFontMediumBold = 3;  // 13.0 semibold
constexpr std::uint8_t kFontSmall      = 4;  // 12.0 regular
constexpr std::uint8_t kFontTiny       = 5;  // 11.0 regular
constexpr std::uint8_t kFontHeading    = 6;  // 18.0 bold
constexpr std::uint8_t kFontBrand      = 7;  // 17.0 extrabold
constexpr std::uint8_t kFontBrandVice  = 8;  // 18.0 extrabold italic (Vice Native)
constexpr std::uint8_t kFontMono       = 9;  // 11.5 semibold mono
constexpr std::uint8_t kFontMonoSmall  = 10; // 10.5 semibold mono
constexpr std::uint8_t kFontMonoLarge  = 11; // 14.5 bold mono
constexpr std::uint8_t kFontCount      = 12;

// 文本对齐标志（extra）
constexpr std::uint8_t kAlignLeft   = 0;
constexpr std::uint8_t kAlignCenter = 1;
constexpr std::uint8_t kAlignRight  = 2;
constexpr std::uint8_t kTextWrap    = 1u << 4;

// 切角模式（flags）
constexpr std::uint8_t kChamferTlBr = 0; // 左上 + 右下（主面板与弹窗）
constexpr std::uint8_t kChamferTr   = 1; // 仅右上（侧栏与卡片）
constexpr std::uint8_t kChamferAll  = 2; // 四角切角

constexpr std::uint8_t kThemeObsidian = 0; // 风格 A · 曜石玻璃
constexpr std::uint8_t kThemeVice     = 1; // 风格 B · 游戏原版融合
constexpr std::uint8_t kThemeVisor    = 2; // 风格 C · 战术目镜 HUD

struct D2dCmd {
    std::uint8_t kind;
    std::uint8_t flags;
    std::uint8_t extra;
    std::uint8_t pad;
    float x0, y0, x1, y1;
    float p0, p1;
    std::uint32_t c0; // 0xAARRGGBB
    std::uint32_t c1; // 0xAARRGGBB
    std::uint32_t c2; // 0xAARRGGBB (optional 3rd stop)
    std::uint32_t text_off;
    std::uint32_t text_len;
};

struct MenuRenderParams {
    std::int32_t screen_x;
    std::int32_t screen_y;
    std::int32_t canvas_w;
    std::int32_t canvas_h;
    float logical_w;
    float logical_h;
    float pad_x;
    float pad_y;
    std::uint8_t theme;
    std::uint8_t hud_subtheme;
    std::uint8_t anim_closing;
    std::uint8_t is_docked;
    std::uint8_t is_plain;
    std::uint8_t has_cursor;
    std::uint8_t drag_catch_alpha; // 非 0 时用 1/255 透明底填充全画布用于预览拖拽区命中
    std::uint8_t pad0;
    float anim_t;
    float cursor_x;
    float cursor_y;
    std::uint32_t accent_argb;
    std::uint32_t accent2_argb;
    const std::uint8_t* icons_a8;
    std::uint32_t icons_len;
};

inline float clamp01(float v) noexcept {
    return v < 0.0f ? 0.0f : (v > 1.0f ? 1.0f : v);
}

inline float ease_out_cubic(float t) noexcept {
    t = clamp01(t);
    const float u = 1.0f - t;
    return 1.0f - u * u * u;
}

inline float ease_in_cubic(float t) noexcept {
    t = clamp01(t);
    return t * t * t;
}

inline float ease_out_quart(float t) noexcept {
    t = clamp01(t);
    const float u = 1.0f - t;
    return 1.0f - u * u * u * u;
}

inline float ease_in_quart(float t) noexcept {
    t = clamp01(t);
    return t * t * t * t;
}

inline D2D1_COLOR_F argb(std::uint32_t c, float alpha_mul = 1.0f) noexcept {
    const float a = static_cast<float>((c >> 24) & 0xFFu) / 255.0f * alpha_mul;
    const float r = static_cast<float>((c >> 16) & 0xFFu) / 255.0f;
    const float g = static_cast<float>((c >> 8) & 0xFFu) / 255.0f;
    const float b = static_cast<float>(c & 0xFFu) / 255.0f;
    return D2D1::ColorF(r, g, b, clamp01(a));
}

inline std::wstring utf8_to_wide(const char* src, std::size_t len) {
    if (!src || len == 0) return {};
    const int needed = MultiByteToWideChar(CP_UTF8, 0, src, static_cast<int>(len), nullptr, 0);
    if (needed <= 0) return {};
    std::wstring out(static_cast<std::size_t>(needed), L'\0');
    MultiByteToWideChar(CP_UTF8, 0, src, static_cast<int>(len), &out[0], needed);
    return out;
}

struct FontBank {
    ComPtr<IDWriteTextFormat> fmt[kFontCount];
    ComPtr<IDWriteInlineObject> ellipsis[kFontCount];
    bool ready{};

    bool init(IDWriteFactory* dw) noexcept {
        if (ready) return true;
        if (!dw) return false;

        struct Spec {
            const wchar_t* face;
            float size;
            DWRITE_FONT_WEIGHT weight;
            DWRITE_FONT_STYLE style;
        };
        const Spec specs[kFontCount] = {
            {L"Microsoft YaHei UI", 14.0f, DWRITE_FONT_WEIGHT_NORMAL,     DWRITE_FONT_STYLE_NORMAL},
            {L"Microsoft YaHei UI", 14.0f, DWRITE_FONT_WEIGHT_BOLD,       DWRITE_FONT_STYLE_NORMAL},
            {L"Microsoft YaHei UI", 13.0f, DWRITE_FONT_WEIGHT_NORMAL,     DWRITE_FONT_STYLE_NORMAL},
            {L"Microsoft YaHei UI", 13.0f, DWRITE_FONT_WEIGHT_SEMI_BOLD,  DWRITE_FONT_STYLE_NORMAL},
            {L"Microsoft YaHei UI", 12.0f, DWRITE_FONT_WEIGHT_NORMAL,     DWRITE_FONT_STYLE_NORMAL},
            {L"Microsoft YaHei UI", 11.0f, DWRITE_FONT_WEIGHT_NORMAL,     DWRITE_FONT_STYLE_NORMAL},
            {L"Microsoft YaHei UI", 18.0f, DWRITE_FONT_WEIGHT_BOLD,       DWRITE_FONT_STYLE_NORMAL},
            {L"Segoe UI",           17.5f, DWRITE_FONT_WEIGHT_EXTRA_BOLD, DWRITE_FONT_STYLE_NORMAL},
            {L"Segoe UI",           18.5f, DWRITE_FONT_WEIGHT_BLACK,      DWRITE_FONT_STYLE_ITALIC},
            {L"Cascadia Mono",      11.5f, DWRITE_FONT_WEIGHT_SEMI_BOLD,  DWRITE_FONT_STYLE_NORMAL},
            {L"Cascadia Mono",      10.5f, DWRITE_FONT_WEIGHT_SEMI_BOLD,  DWRITE_FONT_STYLE_NORMAL},
            {L"Cascadia Mono",      15.0f, DWRITE_FONT_WEIGHT_BOLD,       DWRITE_FONT_STYLE_NORMAL},
        };
        for (int i = 0; i < kFontCount; ++i) {
            HRESULT hr = dw->CreateTextFormat(
                specs[i].face, nullptr, specs[i].weight, specs[i].style,
                DWRITE_FONT_STRETCH_NORMAL, specs[i].size, L"zh-CN", &fmt[i]);
            if (FAILED(hr)) {
                hr = dw->CreateTextFormat(
                    L"Segoe UI", nullptr, specs[i].weight, specs[i].style,
                    DWRITE_FONT_STRETCH_NORMAL, specs[i].size, L"zh-CN", &fmt[i]);
            }
            if (FAILED(hr)) return false;
            fmt[i]->SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            dw->CreateEllipsisTrimmingSign(fmt[i].Get(), &ellipsis[i]);
        }
        ready = true;
        return true;
    }

    void reset() noexcept {
        for (int i = 0; i < kFontCount; ++i) {
            ellipsis[i].Reset();
            fmt[i].Reset();
        }
        ready = false;
    }
};

struct CachedImage {
    std::vector<std::uint8_t> pbgra;
    std::uint32_t w{};
    std::uint32_t h{};
    bool valid{};
};

class ImageCache {
public:
    const CachedImage* get(IWICImagingFactory* wic, const std::string& utf8_path) {
        auto it = map_.find(utf8_path);
        if (it != map_.end()) return &it->second;
        if (order_.size() >= 64) {
            map_.erase(order_.front());
            order_.pop_front();
        }
        CachedImage img{};
        if (wic && !utf8_path.empty()) {
            const std::wstring wpath = utf8_to_wide(utf8_path.data(), utf8_path.size());
            ComPtr<IWICBitmapDecoder> dec;
            ComPtr<IWICBitmapFrameDecode> frame;
            ComPtr<IWICFormatConverter> conv;
            if (SUCCEEDED(wic->CreateDecoderFromFilename(wpath.c_str(), nullptr, GENERIC_READ,
                                                         WICDecodeMetadataCacheOnLoad, &dec)) &&
                SUCCEEDED(dec->GetFrame(0, &frame)) &&
                SUCCEEDED(wic->CreateFormatConverter(&conv)) &&
                SUCCEEDED(conv->Initialize(frame.Get(), GUID_WICPixelFormat32bppPBGRA,
                                           WICBitmapDitherTypeNone, nullptr, 0.0, WICBitmapPaletteTypeCustom))) {
                UINT w = 0, h = 0;
                if (SUCCEEDED(conv->GetSize(&w, &h)) && w > 0 && h > 0 && w <= 2048 && h <= 2048) {
                    img.w = w;
                    img.h = h;
                    img.pbgra.resize(static_cast<std::size_t>(w) * h * 4);
                    if (SUCCEEDED(conv->CopyPixels(nullptr, w * 4, static_cast<UINT>(img.pbgra.size()), img.pbgra.data()))) {
                        img.valid = true;
                    }
                }
            }
        }
        order_.push_back(utf8_path);
        auto ins = map_.emplace(utf8_path, std::move(img));
        return &ins.first->second;
    }

    void clear() {
        map_.clear();
        order_.clear();
    }

private:
    std::unordered_map<std::string, CachedImage> map_;
    std::deque<std::string> order_;
};

ComPtr<ID2D1PathGeometry> build_chamfer_geometry(
    ID2D1Factory* factory, float x0, float y0, float x1, float y1, float cut, std::uint8_t mode) noexcept {
    ComPtr<ID2D1PathGeometry> geo;
    if (!factory || FAILED(factory->CreatePathGeometry(&geo))) return nullptr;
    ComPtr<ID2D1GeometrySink> sink;
    if (FAILED(geo->Open(&sink))) return nullptr;
    const float c = std::max(0.0f, std::min({cut, (x1 - x0) * 0.45f, (y1 - y0) * 0.45f}));
    if (mode == kChamferTr) {
        sink->BeginFigure(D2D1::Point2F(x0, y0), D2D1_FIGURE_BEGIN_FILLED);
        sink->AddLine(D2D1::Point2F(x1 - c, y0));
        sink->AddLine(D2D1::Point2F(x1, y0 + c));
        sink->AddLine(D2D1::Point2F(x1, y1));
        sink->AddLine(D2D1::Point2F(x0, y1));
    } else if (mode == kChamferAll) {
        sink->BeginFigure(D2D1::Point2F(x0 + c, y0), D2D1_FIGURE_BEGIN_FILLED);
        sink->AddLine(D2D1::Point2F(x1 - c, y0));
        sink->AddLine(D2D1::Point2F(x1, y0 + c));
        sink->AddLine(D2D1::Point2F(x1, y1 - c));
        sink->AddLine(D2D1::Point2F(x1 - c, y1));
        sink->AddLine(D2D1::Point2F(x0 + c, y1));
        sink->AddLine(D2D1::Point2F(x0, y1 - c));
        sink->AddLine(D2D1::Point2F(x0, y0 + c));
    } else {
        // kChamferTlBr: 左上 + 右下斜切（与 ESP v3.7 战术目镜完全一致）
        sink->BeginFigure(D2D1::Point2F(x0 + c, y0), D2D1_FIGURE_BEGIN_FILLED);
        sink->AddLine(D2D1::Point2F(x1, y0));
        sink->AddLine(D2D1::Point2F(x1, y1 - c));
        sink->AddLine(D2D1::Point2F(x1 - c, y1));
        sink->AddLine(D2D1::Point2F(x0, y1));
        sink->AddLine(D2D1::Point2F(x0, y0 + c));
    }
    sink->EndFigure(D2D1_FIGURE_END_CLOSED);
    if (FAILED(sink->Close())) return nullptr;
    return geo;
}

void draw_icon_a8(
    ID2D1RenderTarget* rt, const std::uint8_t* icons_a8, std::uint32_t icons_len,
    std::uint8_t icon_id, const D2D1_RECT_F& dst, std::uint32_t color_argb) noexcept {
    constexpr std::uint32_t kIconDim = 48;
    constexpr std::uint32_t kStride = kIconDim * kIconDim;
    const std::uint32_t off = static_cast<std::uint32_t>(icon_id) * kStride;
    if (!icons_a8 || off + kStride > icons_len) return;

    const std::uint32_t ca = (color_argb >> 24) & 0xFFu;
    const std::uint32_t cr = (color_argb >> 16) & 0xFFu;
    const std::uint32_t cg = (color_argb >> 8) & 0xFFu;
    const std::uint32_t cb = color_argb & 0xFFu;

    std::uint32_t pixels[kStride];
    const std::uint8_t* src = icons_a8 + off;
    for (std::uint32_t i = 0; i < kStride; ++i) {
        const std::uint32_t a = (static_cast<std::uint32_t>(src[i]) * ca + 127u) / 255u;
        const std::uint32_t r = (cr * a + 127u) / 255u;
        const std::uint32_t g = (cg * a + 127u) / 255u;
        const std::uint32_t b = (cb * a + 127u) / 255u;
        pixels[i] = (a << 24) | (r << 16) | (g << 8) | b;
    }

    ComPtr<ID2D1Bitmap> bmp;
    const auto props = D2D1::BitmapProperties(
        D2D1::PixelFormat(DXGI_FORMAT_B8G8R8A8_UNORM, D2D1_ALPHA_MODE_PREMULTIPLIED));
    if (SUCCEEDED(rt->CreateBitmap(D2D1::SizeU(kIconDim, kIconDim), pixels, kIconDim * 4, props, &bmp))) {
        rt->DrawBitmap(bmp.Get(), dst, 1.0f, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR);
    }
}

void draw_star(ID2D1Factory* factory, ID2D1RenderTarget* rt, ID2D1SolidColorBrush* brush,
               float cx, float cy, float size, std::uint32_t col, bool filled) noexcept {
    static constexpr float pts[10][2] = {
        { 0.0f, -8.0f}, { 2.2f, -2.8f}, { 8.0f, -2.2f}, { 3.6f,  1.8f}, { 5.0f,  7.6f},
        { 0.0f,  4.4f}, {-5.0f,  7.6f}, {-3.6f,  1.8f}, {-8.0f, -2.2f}, {-2.2f, -2.8f}
    };
    ComPtr<ID2D1PathGeometry> geo;
    ComPtr<ID2D1GeometrySink> sink;
    if (!factory || FAILED(factory->CreatePathGeometry(&geo)) || FAILED(geo->Open(&sink))) return;
    const float s = size / 16.0f;
    sink->BeginFigure(D2D1::Point2F(cx + pts[0][0] * s, cy + pts[0][1] * s),
                      filled ? D2D1_FIGURE_BEGIN_FILLED : D2D1_FIGURE_BEGIN_HOLLOW);
    for (int i = 1; i < 10; ++i) {
        sink->AddLine(D2D1::Point2F(cx + pts[i][0] * s, cy + pts[i][1] * s));
    }
    sink->EndFigure(D2D1_FIGURE_END_CLOSED);
    if (FAILED(sink->Close())) return;
    brush->SetColor(argb(col));
    if (filled) rt->FillGeometry(geo.Get(), brush);
    else rt->DrawGeometry(geo.Get(), brush, 1.35f);
}

void draw_shield_logo(ID2D1Factory* factory, ID2D1RenderTarget* rt, ID2D1SolidColorBrush* brush,
                      const D2D1_RECT_F& r, std::uint32_t col) noexcept {
    const float w = r.right - r.left;
    const float h = r.bottom - r.top;
    const float sx = w / 24.0f;
    const float sy = h / 24.0f;
    auto pt = [&](float x, float y) { return D2D1::Point2F(r.left + x * sx, r.top + y * sy); };
    ComPtr<ID2D1PathGeometry> shield;
    ComPtr<ID2D1GeometrySink> sink;
    if (!factory || FAILED(factory->CreatePathGeometry(&shield)) || FAILED(shield->Open(&sink))) return;
    sink->BeginFigure(pt(12, 2.2f), D2D1_FIGURE_BEGIN_HOLLOW);
    sink->AddLine(pt(20.0f, 5.4f));
    sink->AddLine(pt(20.0f, 11.4f));
    sink->AddQuadraticBezier(D2D1::QuadraticBezierSegment(pt(20.0f, 17.5f), pt(12.0f, 21.8f)));
    sink->AddQuadraticBezier(D2D1::QuadraticBezierSegment(pt(4.0f, 17.5f), pt(4.0f, 11.4f)));
    sink->AddLine(pt(4.0f, 5.4f));
    sink->EndFigure(D2D1_FIGURE_END_CLOSED);
    if (SUCCEEDED(sink->Close())) {
        brush->SetColor(argb(col));
        rt->DrawGeometry(shield.Get(), brush, 1.8f);
    }
    draw_star(factory, rt, brush, r.left + 12.0f * sx, r.top + 11.5f * sy, 9.0f * sx, col, true);
}

void draw_optical_brackets(ID2D1RenderTarget* rt, ID2D1SolidColorBrush* brush,
                           float x0, float y0, float x1, float y1,
                           float cut, float expand_px, std::uint32_t accent, float alpha) noexcept {
    if (alpha <= 0.01f) return;
    brush->SetColor(argb(accent, alpha));
    const float ex = expand_px;
    const float arm = 15.0f;
    const float bar = 34.0f;
    const float sw = 2.0f;

    // 左上切角沿边横条
    rt->DrawLine(D2D1::Point2F(x0 + cut + 2.0f - ex * 0.5f, y0 + 3.0f - ex),
                 D2D1::Point2F(x0 + cut + 2.0f + bar - ex * 0.5f, y0 + 3.0f - ex), brush, sw);
    // 右上 L 形光学角框
    rt->DrawLine(D2D1::Point2F(x1 - arm + ex, y0 + 3.0f - ex),
                 D2D1::Point2F(x1 - 3.0f + ex, y0 + 3.0f - ex), brush, sw);
    rt->DrawLine(D2D1::Point2F(x1 - 3.0f + ex, y0 + 3.0f - ex),
                 D2D1::Point2F(x1 - 3.0f + ex, y0 + arm - ex), brush, sw);
    // 左下 L 形光学角框
    rt->DrawLine(D2D1::Point2F(x0 + 3.0f - ex, y1 - arm + ex),
                 D2D1::Point2F(x0 + 3.0f - ex, y1 - 3.0f + ex), brush, sw);
    rt->DrawLine(D2D1::Point2F(x0 + 3.0f - ex, y1 - 3.0f + ex),
                 D2D1::Point2F(x0 + arm - ex, y1 - 3.0f + ex), brush, sw);
    // 右下切角沿边横条
    rt->DrawLine(D2D1::Point2F(x1 - cut - 2.0f - bar + ex * 0.5f, y1 - 3.0f + ex),
                 D2D1::Point2F(x1 - cut - 2.0f + ex * 0.5f, y1 - 3.0f + ex), brush, sw);
}

void execute_commands(
    ID2D1Factory* factory, IDWriteFactory* dw, IWICImagingFactory* wic,
    ID2D1RenderTarget* rt, ID2D1SolidColorBrush* brush,
    FontBank& fonts, ImageCache& images,
    const MenuRenderParams& params,
    const D2dCmd* cmds, std::uint32_t count,
    const char* text_blob, std::uint32_t text_blob_len) noexcept {
    std::vector<int> clip_stack; // 0 = axis aligned, 1 = layer geometry
    std::vector<ComPtr<ID2D1Layer>> layer_stack;

    for (std::uint32_t i = 0; i < count; ++i) {
        const auto& c = cmds[i];
        const D2D1_RECT_F rc = D2D1::RectF(c.x0, c.y0, c.x1, c.y1);
        switch (c.kind) {
            case kCmdFillRect:
                brush->SetColor(argb(c.c0));
                rt->FillRectangle(rc, brush);
                break;

            case kCmdStrokeRect:
                brush->SetColor(argb(c.c0));
                rt->DrawRectangle(D2D1::RectF(c.x0 + 0.5f, c.y0 + 0.5f, c.x1 - 0.5f, c.y1 - 0.5f),
                                  brush, c.p0 > 0.0f ? c.p0 : 1.0f);
                break;

            case kCmdFillRounded:
                brush->SetColor(argb(c.c0));
                rt->FillRoundedRectangle(D2D1::RoundedRect(rc, c.p0, c.p0), brush);
                break;

            case kCmdStrokeRounded:
                brush->SetColor(argb(c.c0));
                rt->DrawRoundedRectangle(
                    D2D1::RoundedRect(D2D1::RectF(c.x0 + 0.5f, c.y0 + 0.5f, c.x1 - 0.5f, c.y1 - 0.5f), c.p0, c.p0),
                    brush, c.p1 > 0.0f ? c.p1 : 1.0f);
                break;

            case kCmdFillGradH:
            case kCmdFillGradV: {
                D2D1_GRADIENT_STOP stops[3];
                std::uint32_t stop_count = 2;
                if (c.c2 != 0) {
                    stops[0] = {0.0f, argb(c.c0)};
                    stops[1] = {0.48f, argb(c.c1)};
                    stops[2] = {1.0f, argb(c.c2)};
                    stop_count = 3;
                } else {
                    stops[0] = {0.0f, argb(c.c0)};
                    stops[1] = {1.0f, argb(c.c1)};
                }
                ComPtr<ID2D1GradientStopCollection> coll;
                ComPtr<ID2D1LinearGradientBrush> grad;
                const auto p_start = D2D1::Point2F(c.x0, c.y0);
                const auto p_end = (c.kind == kCmdFillGradH)
                    ? D2D1::Point2F(c.x1, c.y0) : D2D1::Point2F(c.x0, c.y1);
                if (SUCCEEDED(rt->CreateGradientStopCollection(stops, stop_count, &coll)) &&
                    SUCCEEDED(rt->CreateLinearGradientBrush(
                        D2D1::LinearGradientBrushProperties(p_start, p_end), coll.Get(), &grad))) {
                    if (c.p0 > 0.5f) {
                        rt->FillRoundedRectangle(D2D1::RoundedRect(rc, c.p0, c.p0), grad.Get());
                    } else {
                        rt->FillRectangle(rc, grad.Get());
                    }
                }
                break;
            }

            case kCmdFillChamfer: {
                if (auto geo = build_chamfer_geometry(factory, c.x0, c.y0, c.x1, c.y1, c.p0, c.flags)) {
                    if (c.c1 != 0) {
                        D2D1_GRADIENT_STOP stops[2] = {{0.0f, argb(c.c0)}, {1.0f, argb(c.c1)}};
                        ComPtr<ID2D1GradientStopCollection> coll;
                        ComPtr<ID2D1LinearGradientBrush> grad;
                        if (SUCCEEDED(rt->CreateGradientStopCollection(stops, 2, &coll)) &&
                            SUCCEEDED(rt->CreateLinearGradientBrush(
                                D2D1::LinearGradientBrushProperties(D2D1::Point2F(c.x0, c.y0), D2D1::Point2F(c.x1, c.y0)),
                                coll.Get(), &grad))) {
                            rt->FillGeometry(geo.Get(), grad.Get());
                        }
                    } else {
                        brush->SetColor(argb(c.c0));
                        rt->FillGeometry(geo.Get(), brush);
                    }
                }
                break;
            }

            case kCmdStrokeChamfer: {
                if (auto geo = build_chamfer_geometry(factory, c.x0 + 0.5f, c.y0 + 0.5f, c.x1 - 0.5f, c.y1 - 0.5f, c.p0, c.flags)) {
                    brush->SetColor(argb(c.c0));
                    rt->DrawGeometry(geo.Get(), brush, c.p1 > 0.0f ? c.p1 : 1.0f);
                }
                break;
            }

            case kCmdLine:
                brush->SetColor(argb(c.c0));
                rt->DrawLine(D2D1::Point2F(c.x0, c.y0), D2D1::Point2F(c.x1, c.y1),
                             brush, c.p0 > 0.0f ? c.p0 : 1.0f);
                break;

            case kCmdText: {
                if (!text_blob || c.text_len == 0 || c.text_off + c.text_len > text_blob_len) break;
                const std::uint8_t fid = c.flags < kFontCount ? c.flags : kFontBody;
                auto* fmt = fonts.fmt[fid].Get();
                if (!fmt) break;
                const std::wstring w = utf8_to_wide(text_blob + c.text_off, c.text_len);
                if (w.empty()) break;

                const std::uint8_t align = c.extra & 0x0Fu;
                const bool wrap = (c.extra & kTextWrap) != 0;
                const float rw = std::max(1.0f, c.x1 - c.x0);
                const float rh = std::max(1.0f, c.y1 - c.y0);

                ComPtr<IDWriteTextLayout> layout;
                if (FAILED(dw->CreateTextLayout(w.data(), static_cast<UINT32>(w.size()), fmt, rw, rh, &layout))) break;

                layout->SetTextAlignment(
                    align == kAlignCenter ? DWRITE_TEXT_ALIGNMENT_CENTER
                    : align == kAlignRight ? DWRITE_TEXT_ALIGNMENT_TRAILING
                    : DWRITE_TEXT_ALIGNMENT_LEADING);
                layout->SetParagraphAlignment(wrap ? DWRITE_PARAGRAPH_ALIGNMENT_NEAR : DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                layout->SetWordWrapping(wrap ? DWRITE_WORD_WRAPPING_WRAP : DWRITE_WORD_WRAPPING_NO_WRAP);
                DWRITE_TRIMMING trim{};
                trim.granularity = DWRITE_TRIMMING_GRANULARITY_CHARACTER;
                layout->SetTrimming(&trim, fonts.ellipsis[fid].Get());

                brush->SetColor(argb(c.c0));
                rt->DrawTextLayout(D2D1::Point2F(c.x0, c.y0), layout.Get(), brush, D2D1_DRAW_TEXT_OPTIONS_CLIP);
                break;
            }

            case kCmdIcon:
                draw_icon_a8(rt, params.icons_a8, params.icons_len, c.flags, rc, c.c0);
                break;

            case kCmdImageFile: {
                if (!text_blob || c.text_len == 0 || c.text_off + c.text_len > text_blob_len) break;
                std::string path(text_blob + c.text_off, c.text_len);
                const CachedImage* img = images.get(wic, path);
                if (!img || !img->valid || img->w == 0 || img->h == 0) break;
                ComPtr<ID2D1Bitmap> bmp;
                const auto props = D2D1::BitmapProperties(
                    D2D1::PixelFormat(DXGI_FORMAT_B8G8R8A8_UNORM, D2D1_ALPHA_MODE_PREMULTIPLIED));
                if (SUCCEEDED(rt->CreateBitmap(D2D1::SizeU(img->w, img->h), img->pbgra.data(), img->w * 4, props, &bmp))) {
                    const float rw = c.x1 - c.x0;
                    const float rh = c.y1 - c.y0;
                    const float scale = std::min(rw / static_cast<float>(img->w), rh / static_cast<float>(img->h));
                    const float dw_img = static_cast<float>(img->w) * scale;
                    const float dh_img = static_cast<float>(img->h) * scale;
                    const float dx = c.x0 + (rw - dw_img) * 0.5f;
                    const float dy = c.y0 + (rh - dh_img) * 0.5f;
                    rt->DrawBitmap(bmp.Get(), D2D1::RectF(dx, dy, dx + dw_img, dy + dh_img),
                                   1.0f, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR);
                }
                break;
            }

            case kCmdStar:
                draw_star(factory, rt, brush, (c.x0 + c.x1) * 0.5f, (c.y0 + c.y1) * 0.5f,
                          c.p0 > 0.0f ? c.p0 : 14.0f, c.c0, c.flags != 0);
                break;

            case kCmdChevron: {
                const float cx = (c.x0 + c.x1) * 0.5f;
                const float cy = (c.y0 + c.y1) * 0.5f;
                const float d = c.flags != 0 ? 1.0f : -1.0f;
                const float s = c.p0 > 0.0f ? c.p0 : 4.5f;
                brush->SetColor(argb(c.c0));
                rt->DrawLine(D2D1::Point2F(cx - 2.0f * d, cy - s), D2D1::Point2F(cx + 2.5f * d, cy), brush, 1.6f);
                rt->DrawLine(D2D1::Point2F(cx + 2.5f * d, cy), D2D1::Point2F(cx - 2.0f * d, cy + s), brush, 1.6f);
                break;
            }

            case kCmdLoupe: {
                const float rad = (c.p0 > 0.0f ? c.p0 : 11.0f) * 0.5f;
                const float cx = c.x0 + rad;
                const float cy = c.y0 + rad;
                brush->SetColor(argb(c.c0));
                rt->DrawEllipse(D2D1::Ellipse(D2D1::Point2F(cx, cy), rad, rad), brush, 1.5f);
                rt->DrawLine(D2D1::Point2F(cx + rad * 0.72f, cy + rad * 0.72f),
                             D2D1::Point2F(cx + rad * 1.55f, cy + rad * 1.55f), brush, 1.6f);
                break;
            }

            case kCmdShieldLogo:
                draw_shield_logo(factory, rt, brush, rc, c.c0);
                break;

            case kCmdGrid: {
                const float step = c.p0 >= 8.0f ? c.p0 : 28.0f;
                brush->SetColor(argb(c.c0));
                for (float x = c.x0 + step; x < c.x1; x += step) {
                    rt->DrawLine(D2D1::Point2F(x, c.y0), D2D1::Point2F(x, c.y1), brush, 0.8f);
                }
                for (float y = c.y0 + step; y < c.y1; y += step) {
                    rt->DrawLine(D2D1::Point2F(c.x0, y), D2D1::Point2F(c.x1, y), brush, 0.8f);
                }
                break;
            }

            case kCmdPushClipRect:
                rt->PushAxisAlignedClip(rc, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                clip_stack.push_back(0);
                break;

            case kCmdPushClipChamfer: {
                if (auto geo = build_chamfer_geometry(factory, c.x0, c.y0, c.x1, c.y1, c.p0, c.flags)) {
                    ComPtr<ID2D1Layer> layer;
                    if (SUCCEEDED(rt->CreateLayer(&layer))) {
                        rt->PushLayer(D2D1::LayerParameters(rc, geo.Get(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE), layer.Get());
                        layer_stack.push_back(layer);
                        clip_stack.push_back(1);
                    }
                }
                break;
            }

            case kCmdPopClip:
                if (!clip_stack.empty()) {
                    const int kind = clip_stack.back();
                    clip_stack.pop_back();
                    if (kind == 1) {
                        rt->PopLayer();
                        if (!layer_stack.empty()) layer_stack.pop_back();
                    } else {
                        rt->PopAxisAlignedClip();
                    }
                }
                break;

            case kCmdCircle: {
                const float cx = (c.x0 + c.x1) * 0.5f;
                const float cy = (c.y0 + c.y1) * 0.5f;
                const float rx = (c.x1 - c.x0) * 0.5f;
                const float ry = (c.y1 - c.y0) * 0.5f;
                brush->SetColor(argb(c.c0));
                if (c.flags == 0) rt->FillEllipse(D2D1::Ellipse(D2D1::Point2F(cx, cy), rx, ry), brush);
                else rt->DrawEllipse(D2D1::Ellipse(D2D1::Point2F(cx, cy), rx, ry), brush, c.p0 > 0.0f ? c.p0 : 1.5f);
                break;
            }

            case kCmdDiamond: {
                const float cx = (c.x0 + c.x1) * 0.5f;
                const float cy = (c.y0 + c.y1) * 0.5f;
                const float rx = (c.x1 - c.x0) * 0.5f;
                const float ry = (c.y1 - c.y0) * 0.5f;
                ComPtr<ID2D1PathGeometry> geo;
                ComPtr<ID2D1GeometrySink> sink;
                if (SUCCEEDED(factory->CreatePathGeometry(&geo)) && SUCCEEDED(geo->Open(&sink))) {
                    sink->BeginFigure(D2D1::Point2F(cx, cy - ry), D2D1_FIGURE_BEGIN_FILLED);
                    sink->AddLine(D2D1::Point2F(cx + rx, cy));
                    sink->AddLine(D2D1::Point2F(cx, cy + ry));
                    sink->AddLine(D2D1::Point2F(cx - rx, cy));
                    sink->EndFigure(D2D1_FIGURE_END_CLOSED);
                    if (SUCCEEDED(sink->Close())) {
                        brush->SetColor(argb(c.c0));
                        rt->FillGeometry(geo.Get(), brush);
                    }
                }
                break;
            }

            case kCmdCheck: {
                const float w = c.x1 - c.x0;
                const float h = c.y1 - c.y0;
                brush->SetColor(argb(c.c0));
                rt->DrawLine(D2D1::Point2F(c.x0 + w * 0.2f, c.y0 + h * 0.52f),
                             D2D1::Point2F(c.x0 + w * 0.42f, c.y0 + h * 0.76f), brush, 1.9f);
                rt->DrawLine(D2D1::Point2F(c.x0 + w * 0.42f, c.y0 + h * 0.76f),
                             D2D1::Point2F(c.x0 + w * 0.82f, c.y0 + h * 0.28f), brush, 1.9f);
                break;
            }

            default:
                break;
        }
    }

    while (!clip_stack.empty()) {
        const int kind = clip_stack.back();
        clip_stack.pop_back();
        if (kind == 1) {
            rt->PopLayer();
            if (!layer_stack.empty()) layer_stack.pop_back();
        } else {
            rt->PopAxisAlignedClip();
        }
    }
}

void draw_software_cursor(ID2D1Factory* factory, ID2D1RenderTarget* rt,
                          ID2D1SolidColorBrush* brush, float x, float y, std::uint32_t accent) noexcept {
    ComPtr<ID2D1PathGeometry> geo;
    ComPtr<ID2D1GeometrySink> sink;
    if (!factory || FAILED(factory->CreatePathGeometry(&geo)) || FAILED(geo->Open(&sink))) return;
    sink->BeginFigure(D2D1::Point2F(x, y), D2D1_FIGURE_BEGIN_FILLED);
    sink->AddLine(D2D1::Point2F(x, y + 18.0f));
    sink->AddLine(D2D1::Point2F(x + 4.8f, y + 13.8f));
    sink->AddLine(D2D1::Point2F(x + 8.6f, y + 20.5f));
    sink->AddLine(D2D1::Point2F(x + 11.4f, y + 19.0f));
    sink->AddLine(D2D1::Point2F(x + 7.6f, y + 12.4f));
    sink->AddLine(D2D1::Point2F(x + 13.2f, y + 12.2f));
    sink->EndFigure(D2D1_FIGURE_END_CLOSED);
    if (SUCCEEDED(sink->Close())) {
        brush->SetColor(D2D1::ColorF(0.03f, 0.05f, 0.07f, 0.92f));
        rt->DrawGeometry(geo.Get(), brush, 2.6f);
        brush->SetColor(D2D1::ColorF(0.96f, 0.98f, 1.0f, 0.98f));
        rt->FillGeometry(geo.Get(), brush);
        brush->SetColor(argb(accent, 0.85f));
        rt->DrawGeometry(geo.Get(), brush, 1.0f);
    }
}

void render_scene(
    ID2D1Factory* factory, IDWriteFactory* dw, IWICImagingFactory* wic,
    ID2D1RenderTarget* rt, ID2D1SolidColorBrush* brush,
    FontBank& fonts, ImageCache& images,
    const MenuRenderParams& p,
    const D2dCmd* cmds, std::uint32_t cmd_count,
    const char* text_blob, std::uint32_t text_blob_len,
    bool opaque_backdrop) noexcept {
    if (opaque_backdrop) {
        // 离线 PNG 验收底图：模拟 GTA VI Vice City 副热带暮光城景
        D2D1_GRADIENT_STOP bg_stops[2] = {
            {0.0f, D2D1::ColorF(0.14f, 0.22f, 0.28f, 1.0f)},
            {1.0f, D2D1::ColorF(0.05f, 0.08f, 0.11f, 1.0f)},
        };
        ComPtr<ID2D1GradientStopCollection> coll;
        ComPtr<ID2D1LinearGradientBrush> grad;
        if (SUCCEEDED(rt->CreateGradientStopCollection(bg_stops, 2, &coll)) &&
            SUCCEEDED(rt->CreateLinearGradientBrush(
                D2D1::LinearGradientBrushProperties(D2D1::Point2F(0, 0), D2D1::Point2F(0, static_cast<float>(p.canvas_h))),
                coll.Get(), &grad))) {
            rt->FillRectangle(D2D1::RectF(0, 0, static_cast<float>(p.canvas_w), static_cast<float>(p.canvas_h)), grad.Get());
        } else {
            rt->Clear(D2D1::ColorF(0.08f, 0.12f, 0.16f, 1.0f));
        }
    } else if (p.drag_catch_alpha != 0) {
        // 1/255 透明底：视觉不可见但完整接收 Win32 预览区拖拽与滚轮事件
        rt->Clear(D2D1::ColorF(0.0f, 0.0f, 0.0f, 1.0f / 255.0f));
    } else {
        rt->Clear(D2D1::ColorF(0.0f, 0.0f, 0.0f, 0.0f));
    }

    const float t = clamp01(p.anim_t);
    if (t <= 0.002f && p.drag_catch_alpha == 0) return;

    const float lw = std::max(1.0f, p.logical_w);
    const float lh = std::max(1.0f, p.logical_h);
    const float panel_pw = std::max(1.0f, static_cast<float>(p.canvas_w) - p.pad_x * 2.0f);
    const float panel_ph = std::max(1.0f, static_cast<float>(p.canvas_h) - p.pad_y * 2.0f);
    const float sx = panel_pw / lw;
    const float sy = panel_ph / lh;

    const bool closing = p.anim_closing != 0;
    const bool docked = p.is_docked != 0;
    const bool plain = p.is_plain != 0;

    float opacity = t;
    float scale_x = 1.0f, scale_y = 1.0f;
    float off_x = 0.0f, off_y = 0.0f;
    bool use_clip = false;
    D2D1_RECT_F anim_clip = D2D1::RectF(0.0f, 0.0f, lw, lh);
    float visor_scan_y = -1.0f;
    float visor_bracket_expand = 0.0f;
    float visor_lock_flash = 0.0f;
    float vice_beam_frac = 1.0f;

    if (plain) {
        opacity = closing ? ease_in_cubic(t) : ease_out_cubic(t);
        off_y = (1.0f - opacity) * 6.0f;
    } else if (p.theme == kThemeObsidian) {
        // 风格 A · 曜石玻璃：顺滑毛玻璃缩放 + 轻柔上浮淡入 / 缩退淡出
        const float e = closing ? ease_in_cubic(t) : ease_out_cubic(t);
        opacity = e;
        if (docked) {
            off_x = -(1.0f - e) * 26.0f;
            scale_x = 0.985f + 0.015f * e;
            scale_y = 0.985f + 0.015f * e;
        } else {
            const float s = closing ? (0.965f + 0.035f * e) : (0.955f + 0.045f * e);
            scale_x = s;
            scale_y = s;
            off_y = (1.0f - e) * 12.0f;
        }
    } else if (p.theme == kThemeVice) {
        // 风格 B · 游戏原版融合（Vice Native）：干脆快门展开 + 顶部 Vice 日落光梁居中双向射出
        const float e = closing ? ease_in_cubic(t) : ease_out_cubic(t);
        opacity = clamp01(e * 1.15f);
        vice_beam_frac = clamp01(e);
        if (docked) {
            off_x = -(1.0f - e) * 24.0f;
        } else {
            off_y = (1.0f - e) * 10.0f;
        }
        if (t < 0.995f) {
            use_clip = true;
            const float reveal_h = lh * clamp01(e);
            anim_clip = D2D1::RectF(-4.0f, -4.0f, lw + 4.0f, std::max(4.0f, reveal_h));
        }
    } else {
        // 风格 C · 战术目镜 HUD（NEURAL OS）：光学角框向内锁定 + 赛博全息扫描线展开 / 关机横线收束
        const float e = closing ? ease_in_cubic(t) : ease_out_cubic(t);
        visor_bracket_expand = (1.0f - e) * (closing ? 20.0f : 24.0f);
        if (docked) {
            off_x = -(1.0f - e) * 18.0f;
        }
        if (!closing) {
            opacity = clamp01(e * 1.2f);
            if (t < 0.995f) {
                const float scan_t = clamp01((t - 0.06f) / 0.78f);
                const float reveal_y = lh * ease_out_cubic(scan_t);
                use_clip = true;
                anim_clip = D2D1::RectF(-4.0f, -4.0f, lw + 4.0f, std::max(2.0f, reveal_y));
                if (t > 0.05f && t < 0.90f) visor_scan_y = reveal_y;
            }
            if (t > 0.76f && t < 0.99f) {
                visor_lock_flash = 1.0f - std::fabs((t - 0.88f) / 0.12f);
                visor_lock_flash = clamp01(visor_lock_flash);
            }
        } else {
            opacity = clamp01(e * 1.35f);
            if (t < 0.995f) {
                const float half_h = lh * 0.5f * clamp01((t - 0.14f) / 0.86f);
                use_clip = true;
                anim_clip = D2D1::RectF(-4.0f, lh * 0.5f - std::max(1.5f, half_h),
                                        lw + 4.0f, lh * 0.5f + std::max(1.5f, half_h));
                visor_scan_y = lh * 0.5f;
            }
        }
    }

    const float pivot_x = docked ? 0.0f : (lw * 0.5f);
    const float pivot_y = lh * 0.5f;
    const D2D1::Matrix3x2F xf =
        D2D1::Matrix3x2F::Translation(-pivot_x, -pivot_y) *
        D2D1::Matrix3x2F::Scale(scale_x, scale_y) *
        D2D1::Matrix3x2F::Translation(pivot_x + off_x, pivot_y + off_y) *
        D2D1::Matrix3x2F::Scale(sx, sy) *
        D2D1::Matrix3x2F::Translation(p.pad_x, p.pad_y);
    rt->SetTransform(xf);

    // 软阴影（位于画布四周透明 padding 区内，不裁切不发硬）
    if (!plain && p.pad_x >= 8.0f && p.pad_y >= 8.0f && opacity > 0.05f) {
        const float shadow_a = opacity * opacity;
        const float rad = (p.theme == kThemeObsidian) ? 14.0f : (p.theme == kThemeVice ? 3.0f : 0.0f);
        for (int s = 3; s >= 1; --s) {
            const float spread = static_cast<float>(s) * 4.5f;
            const float dy = static_cast<float>(s) * 2.2f;
            const float a = (0.11f / static_cast<float>(s)) * shadow_a;
            brush->SetColor(D2D1::ColorF(0.0f, 0.0f, 0.0f, a));
            if (p.theme == kThemeVisor) {
                if (auto geo = build_chamfer_geometry(factory, -spread, -spread + dy, lw + spread, lh + spread + dy, 15.0f, kChamferTlBr)) {
                    rt->FillGeometry(geo.Get(), brush);
                }
            } else {
                rt->FillRoundedRectangle(
                    D2D1::RoundedRect(D2D1::RectF(-spread, -spread + dy, lw + spread, lh + spread + dy), rad + spread * 0.4f, rad + spread * 0.4f),
                    brush);
            }
        }
    }

    // 主体指令流（含不透明度与主题开合裁剪）
    ComPtr<ID2D1Layer> root_layer;
    const bool need_layer = opacity < 0.999f;
    if (need_layer && SUCCEEDED(rt->CreateLayer(&root_layer))) {
        rt->PushLayer(D2D1::LayerParameters(D2D1::InfiniteRect(), nullptr, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                                            D2D1::IdentityMatrix(), opacity),
                      root_layer.Get());
    }
    if (use_clip) {
        rt->PushAxisAlignedClip(anim_clip, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
    }

    execute_commands(factory, dw, wic, rt, brush, fonts, images, p, cmds, cmd_count, text_blob, text_blob_len);

    if (use_clip) {
        rt->PopAxisAlignedClip();
    }
    if (need_layer && root_layer) {
        rt->PopLayer();
    }

    // 主题专属动画前景特效层（绘制在主体之上）
    if (!plain) {
        if (p.theme == kThemeVice && vice_beam_frac > 0.01f) {
            // 风格 B 顶部 2.5px Vice 日落渐变光梁（开合时从中心对称展开/收回）
            const float half = (lw * 0.5f) * vice_beam_frac;
            const float cx = lw * 0.5f;
            D2D1_GRADIENT_STOP stops[3] = {
                {0.0f, argb(0xFFFF5EA8u, opacity)},
                {0.46f, argb(0xFFFFAD62u, opacity)},
                {1.0f, argb(0xFF5CE1FFu, opacity)},
            };
            ComPtr<ID2D1GradientStopCollection> coll;
            ComPtr<ID2D1LinearGradientBrush> grad;
            if (SUCCEEDED(rt->CreateGradientStopCollection(stops, 3, &coll)) &&
                SUCCEEDED(rt->CreateLinearGradientBrush(
                    D2D1::LinearGradientBrushProperties(D2D1::Point2F(0.0f, 0.0f), D2D1::Point2F(lw, 0.0f)),
                    coll.Get(), &grad))) {
                rt->FillRectangle(D2D1::RectF(cx - half, 0.0f, cx + half, 2.5f), grad.Get());
            }
        } else if (p.theme == kThemeVisor) {
            // 风格 C 四角 L 形光学角框（呼出向内锁定 / 退出向外脱离）
            const float cut = 14.0f;
            const float br_alpha = clamp01(opacity * 1.15f) * 0.90f;
            draw_optical_brackets(rt, brush, 0.0f, 0.0f, lw, lh, cut, visor_bracket_expand, p.accent_argb, br_alpha);

            // 全息扫描线与收束光束
            if (visor_scan_y >= 0.0f) {
                if (!closing) {
                    const float trail_top = std::max(0.0f, visor_scan_y - 22.0f);
                    D2D1_GRADIENT_STOP stops[2] = {
                        {0.0f, argb(p.accent_argb, 0.0f)},
                        {1.0f, argb(p.accent_argb, 0.34f * opacity)},
                    };
                    ComPtr<ID2D1GradientStopCollection> coll;
                    ComPtr<ID2D1LinearGradientBrush> grad;
                    if (SUCCEEDED(rt->CreateGradientStopCollection(stops, 2, &coll)) &&
                        SUCCEEDED(rt->CreateLinearGradientBrush(
                            D2D1::LinearGradientBrushProperties(D2D1::Point2F(0, trail_top), D2D1::Point2F(0, visor_scan_y)),
                            coll.Get(), &grad))) {
                        rt->FillRectangle(D2D1::RectF(2.0f, trail_top, lw - 2.0f, visor_scan_y), grad.Get());
                    }
                    brush->SetColor(argb(p.accent_argb, 0.92f));
                    rt->DrawLine(D2D1::Point2F(2.0f, visor_scan_y), D2D1::Point2F(lw - 2.0f, visor_scan_y), brush, 2.0f);
                } else {
                    const float half_w = lw * 0.5f * clamp01(t * 1.6f);
                    const float cx = lw * 0.5f;
                    brush->SetColor(argb(p.accent_argb, clamp01(t * 2.2f)));
                    rt->DrawLine(D2D1::Point2F(cx - half_w, visor_scan_y),
                                 D2D1::Point2F(cx + half_w, visor_scan_y), brush, 2.2f);
                }
            }
            // 锁定完成瞬间切角边微光脉冲
            if (visor_lock_flash > 0.01f) {
                if (auto geo = build_chamfer_geometry(factory, 0.5f, 0.5f, lw - 0.5f, lh - 0.5f, cut, kChamferTlBr)) {
                    brush->SetColor(argb(p.accent_argb, visor_lock_flash * 0.55f));
                    rt->DrawGeometry(geo.Get(), brush, 2.2f);
                }
            }
        }
    }

    // 软件光标（直接绘制在物理像素坐标系，1:1 清晰）
    rt->SetTransform(D2D1::Matrix3x2F::Identity());
    if (p.has_cursor != 0) {
        draw_software_cursor(factory, rt, brush, p.cursor_x, p.cursor_y, p.accent_argb);
    }
}

struct SurfaceSlot {
    HDC mem_dc{};
    HBITMAP dib{};
    HGDIOBJ old_bmp{};
    void* bits{};
    std::int32_t w{};
    std::int32_t h{};
    ComPtr<ID2D1DCRenderTarget> rt;
    ComPtr<ID2D1SolidColorBrush> brush;

    void release() noexcept {
        brush.Reset();
        rt.Reset();
        if (mem_dc) {
            if (old_bmp) {
                SelectObject(mem_dc, old_bmp);
                old_bmp = nullptr;
            }
            if (dib) {
                DeleteObject(dib);
                dib = nullptr;
            }
            DeleteDC(mem_dc);
            mem_dc = nullptr;
        }
        bits = nullptr;
        w = 0;
        h = 0;
    }

    bool ensure(ID2D1Factory* factory, std::int32_t nw, std::int32_t nh) noexcept {
        if (!factory || nw <= 0 || nh <= 0 || nw > 8192 || nh > 4320) return false;
        if (w == nw && h == nh && mem_dc && dib && bits && rt && brush) return true;
        release();

        HDC screen = GetDC(nullptr);
        if (!screen) return false;
        mem_dc = CreateCompatibleDC(screen);
        ReleaseDC(nullptr, screen);
        if (!mem_dc) return false;

        BITMAPINFO bmi{};
        bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
        bmi.bmiHeader.biWidth = nw;
        bmi.bmiHeader.biHeight = -nh;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;

        dib = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &bits, nullptr, 0);
        if (!dib || !bits) {
            release();
            return false;
        }
        old_bmp = SelectObject(mem_dc, dib);

        const auto props = D2D1::RenderTargetProperties(
            D2D1_RENDER_TARGET_TYPE_SOFTWARE,
            D2D1::PixelFormat(DXGI_FORMAT_B8G8R8A8_UNORM, D2D1_ALPHA_MODE_PREMULTIPLIED),
            96.0f, 96.0f, D2D1_RENDER_TARGET_USAGE_NONE, D2D1_FEATURE_LEVEL_DEFAULT);
        if (FAILED(factory->CreateDCRenderTarget(&props, &rt)) ||
            FAILED(rt->CreateSolidColorBrush(D2D1::ColorF(1.0f, 1.0f, 1.0f, 1.0f), &brush))) {
            release();
            return false;
        }
        std::memset(bits, 0, static_cast<std::size_t>(nw) * static_cast<std::size_t>(nh) * 4u);
        w = nw;
        h = nh;
        return true;
    }

    ~SurfaceSlot() { release(); }
};

struct Engine {
    ComPtr<ID2D1Factory> factory;
    ComPtr<IDWriteFactory> dwrite;
    ComPtr<IWICImagingFactory> wic;
    FontBank fonts;
    ImageCache images;
    std::unordered_map<std::uintptr_t, std::unique_ptr<SurfaceSlot>> surfaces;
    bool com_inited{};

    bool ensure() noexcept {
        if (!com_inited) {
            const HRESULT hr = CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);
            if (SUCCEEDED(hr)) com_inited = true;
        }
        if (!factory && FAILED(D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, factory.GetAddressOf()))) {
            return false;
        }
        if (!dwrite && FAILED(DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED, __uuidof(IDWriteFactory),
                                                  reinterpret_cast<IUnknown**>(dwrite.GetAddressOf())))) {
            return false;
        }
        if (!wic) {
            CoCreateInstance(CLSID_WICImagingFactory, nullptr, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&wic));
        }
        return fonts.init(dwrite.Get());
    }

    int present(HWND hwnd, const MenuRenderParams& p, const D2dCmd* cmds, std::uint32_t count,
                const char* text_blob, std::uint32_t text_blob_len) noexcept {
        if (!hwnd || !IsWindow(hwnd) || !ensure()) return 0;
        const auto key = reinterpret_cast<std::uintptr_t>(hwnd);
        auto& slot_ptr = surfaces[key];
        if (!slot_ptr) slot_ptr = std::make_unique<SurfaceSlot>();
        if (!slot_ptr->ensure(factory.Get(), p.canvas_w, p.canvas_h)) return 0;

        const RECT full{0, 0, p.canvas_w, p.canvas_h};
        if (FAILED(slot_ptr->rt->BindDC(slot_ptr->mem_dc, &full))) return 0;
        slot_ptr->rt->BeginDraw();
        slot_ptr->rt->SetTransform(D2D1::Matrix3x2F::Identity());
        slot_ptr->rt->SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        slot_ptr->rt->SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);

        render_scene(factory.Get(), dwrite.Get(), wic.Get(), slot_ptr->rt.Get(), slot_ptr->brush.Get(),
                     fonts, images, p, cmds, count, text_blob, text_blob_len, false);

        const HRESULT hr = slot_ptr->rt->EndDraw();
        if (hr == D2DERR_RECREATE_TARGET) {
            slot_ptr->release();
            return 0;
        }
        if (FAILED(hr)) return 0;

        BLENDFUNCTION blend{};
        blend.BlendOp = AC_SRC_OVER;
        blend.SourceConstantAlpha = 255;
        blend.AlphaFormat = AC_SRC_ALPHA;

        POINT dst_pt{p.screen_x, p.screen_y};
        SIZE dst_sz{p.canvas_w, p.canvas_h};
        POINT src_pt{0, 0};

        UPDATELAYEREDWINDOWINFO info{};
        info.cbSize = sizeof(info);
        info.pptDst = &dst_pt;
        info.psize = &dst_sz;
        info.hdcSrc = slot_ptr->mem_dc;
        info.pptSrc = &src_pt;
        info.pblend = &blend;
        info.dwFlags = ULW_ALPHA;
        return UpdateLayeredWindowIndirect(hwnd, &info) != 0 ? 1 : 0;
    }

    void release_hwnd(HWND hwnd) noexcept {
        surfaces.erase(reinterpret_cast<std::uintptr_t>(hwnd));
    }

    void shutdown() noexcept {
        surfaces.clear();
        images.clear();
        fonts.reset();
        wic.Reset();
        dwrite.Reset();
        factory.Reset();
        if (com_inited) {
            CoUninitialize();
            com_inited = false;
        }
    }
};

thread_local Engine* g_engine = nullptr;

Engine* get_engine() noexcept {
    if (!g_engine) g_engine = new (std::nothrow) Engine();
    return g_engine;
}

}  // namespace menu_d2d

extern "C" int mandy_menu_d2d_present(
    void* hwnd_raw,
    const menu_d2d::MenuRenderParams* params,
    const menu_d2d::D2dCmd* cmds,
    std::uint32_t cmd_count,
    const char* text_blob,
    std::uint32_t text_blob_len) noexcept {
    if (!hwnd_raw || !params) return 0;
    auto* eng = menu_d2d::get_engine();
    if (!eng) return 0;
    return eng->present(reinterpret_cast<HWND>(hwnd_raw), *params, cmds, cmd_count, text_blob, text_blob_len);
}

extern "C" void mandy_menu_d2d_release_hwnd(void* hwnd_raw) noexcept {
    if (menu_d2d::g_engine && hwnd_raw) {
        menu_d2d::g_engine->release_hwnd(reinterpret_cast<HWND>(hwnd_raw));
    }
}

extern "C" void mandy_menu_d2d_shutdown() noexcept {
    if (menu_d2d::g_engine) {
        menu_d2d::g_engine->shutdown();
        delete menu_d2d::g_engine;
        menu_d2d::g_engine = nullptr;
    }
}

extern "C" int mandy_menu_d2d_render_png(
    const char* utf8_path,
    const menu_d2d::MenuRenderParams* params,
    const menu_d2d::D2dCmd* cmds,
    std::uint32_t cmd_count,
    const char* text_blob,
    std::uint32_t text_blob_len) noexcept {
    using namespace menu_d2d;
    if (!utf8_path || !utf8_path[0] || !params || params->canvas_w < 32 || params->canvas_h < 32) return -1;

    const HRESULT co = CoInitializeEx(nullptr, COINIT_MULTITHREADED);
    const bool need_uninit = SUCCEEDED(co);
    int rc = 0;
    {
        ComPtr<ID2D1Factory> factory;
        ComPtr<IDWriteFactory> dw;
        ComPtr<IWICImagingFactory> wic;
        if (FAILED(D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, factory.GetAddressOf())) ||
            FAILED(DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED, __uuidof(IDWriteFactory),
                                       reinterpret_cast<IUnknown**>(dw.GetAddressOf()))) ||
            FAILED(CoCreateInstance(CLSID_WICImagingFactory, nullptr, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&wic)))) {
            rc = -2;
        } else {
            ComPtr<IWICBitmap> bmp;
            ComPtr<ID2D1RenderTarget> rt;
            ComPtr<ID2D1SolidColorBrush> brush;
            FontBank fonts;
            ImageCache images;
            const auto props = D2D1::RenderTargetProperties(
                D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                D2D1::PixelFormat(DXGI_FORMAT_B8G8R8A8_UNORM, D2D1_ALPHA_MODE_PREMULTIPLIED),
                96.0f, 96.0f);
            if (FAILED(wic->CreateBitmap(static_cast<UINT>(params->canvas_w), static_cast<UINT>(params->canvas_h),
                                         GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnDemand, &bmp)) ||
                FAILED(factory->CreateWicBitmapRenderTarget(bmp.Get(), props, &rt)) ||
                FAILED(rt->CreateSolidColorBrush(D2D1::ColorF(1, 1, 1, 1), &brush)) ||
                !fonts.init(dw.Get())) {
                rc = -3;
            } else {
                rt->BeginDraw();
                rt->SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
                rt->SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                render_scene(factory.Get(), dw.Get(), wic.Get(), rt.Get(), brush.Get(),
                             fonts, images, *params, cmds, cmd_count, text_blob, text_blob_len, true);
                if (FAILED(rt->EndDraw())) {
                    rc = -4;
                } else {
                    const std::wstring wpath = utf8_to_wide(utf8_path, std::strlen(utf8_path));
                    ComPtr<IWICStream> stream;
                    ComPtr<IWICBitmapEncoder> enc;
                    ComPtr<IWICBitmapFrameEncode> enc_frame;
                    WICPixelFormatGUID fmt = GUID_WICPixelFormat32bppBGRA;
                    if (FAILED(wic->CreateStream(&stream)) ||
                        FAILED(stream->InitializeFromFilename(wpath.c_str(), GENERIC_WRITE)) ||
                        FAILED(wic->CreateEncoder(GUID_ContainerFormatPng, nullptr, &enc)) ||
                        FAILED(enc->Initialize(stream.Get(), WICBitmapEncoderNoCache)) ||
                        FAILED(enc->CreateNewFrame(&enc_frame, nullptr)) ||
                        FAILED(enc_frame->Initialize(nullptr)) ||
                        FAILED(enc_frame->SetSize(static_cast<UINT>(params->canvas_w), static_cast<UINT>(params->canvas_h))) ||
                        FAILED(enc_frame->SetPixelFormat(&fmt)) ||
                        FAILED(enc_frame->WriteSource(bmp.Get(), nullptr)) ||
                        FAILED(enc_frame->Commit()) ||
                        FAILED(enc->Commit())) {
                        rc = -5;
                    }
                }
            }
        }
    }
    if (need_uninit) CoUninitialize();
    return rc;
}
