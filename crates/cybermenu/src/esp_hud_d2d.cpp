// 单兵科幻战术目镜 ESP（v3.5 赛博义眼神经武库版 · 纯 Win32 240Hz Per-Monitor V2）像素对齐 Direct2D 1.1 渲染器。
// 统一「义眼扫描」三档总控（信息卡与赛博接入仓黑客选项单共享显示逻辑、无 RAM 限制）+ 独立右键柔顺 Smart-Link + 空手接白刃 + 纯原生黑墙。
// Smart-Link 真实 3D 骨骼自瞄（FOV 锥环 / 骨骼菱标 / 弹道曲弧）、100% 空手接白刃方向威胁弧、F2 分子外观重构双环徽章横幅（无全屏扫光）、
// 黑墙协议零 2D 特效（仅保留顶部 NEURAL OS 协议越界横幅，游戏内纯靠原生 3D 触电痉挛与起火焦黑特效）。
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#include <d2d1.h>
#include <dwrite.h>
#include <wincodec.h>
#include <wrl/client.h>

#include <algorithm>
#include <atomic>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <limits>
#include <new>
#include <string>

#pragma comment(lib, "d2d1.lib")
#pragma comment(lib, "dwrite.lib")
#pragma comment(lib, "gdi32.lib")
#pragma comment(lib, "user32.lib")
#pragma comment(lib, "ole32.lib")
#pragma comment(lib, "windowscodecs.lib")

namespace esp_hud_d2d {

using Microsoft::WRL::ComPtr;

constexpr std::uint32_t max_targets = 64;
constexpr float kPi = 3.14159265358979323846f;

constexpr std::uint8_t kKindCivilian = 0;
constexpr std::uint8_t kKindLaw = 1;
constexpr std::uint8_t kKindGuard = 2;
constexpr std::uint8_t kKindHostile = 3;
constexpr std::uint8_t kKindVehicle = 4;
constexpr std::uint8_t kKindCorpse = 5;
constexpr std::uint8_t kKindGang = 6;
constexpr std::uint8_t kKindCctv = 7;
constexpr std::uint8_t kKindAtm = 8;
constexpr std::uint8_t kKindAlarm = 9;

inline bool is_city_facility_kind(std::uint8_t k) noexcept {
    return k == kKindCctv || k == kKindAtm || k == kKindAlarm;
}

constexpr std::uint8_t kFlagOnScreen = 1u << 0;
constexpr std::uint8_t kFlagConeValid = 1u << 7;

constexpr std::uint8_t kExtraActiveOnly = 1u << 0;
constexpr std::uint8_t kExtraPoliceSubject = 1u << 1;
constexpr std::uint8_t kExtraVehThreat = 1u << 3;

constexpr std::uint32_t kLayerCones = 1u << 1;
constexpr std::uint32_t kLayerShowCorpses = 1u << 9;
constexpr std::uint32_t kLayerTargetScan = 1u << 11;
constexpr std::uint32_t kLayerCockpit = 1u << 12;
constexpr std::uint32_t kLayerWings = 1u << 13;
constexpr std::uint32_t kLayerWorldBar = 1u << 14;
constexpr std::uint32_t kLayerClearToast = 1u << 15;
constexpr std::uint32_t kLayerSysCore = 1u << 16;
constexpr std::uint32_t kLayerHudNotify = 1u << 17;

constexpr std::uint8_t kSysStyleCore = 0;
constexpr std::uint8_t kSysStyleChip = 1;
constexpr std::uint8_t kSysStyleAwakeOnly = 2;

constexpr std::uint8_t kToneNormal = 0;
constexpr std::uint8_t kToneAccent = 1;
constexpr std::uint8_t kToneWarn = 2;
constexpr std::uint8_t kToneDanger = 3;
constexpr std::uint8_t kToneOk = 4;
constexpr std::uint8_t kToneMuted = 5;
constexpr std::uint8_t kToneGang = 6;

constexpr std::uint8_t kThemeNative = 0;
constexpr std::uint8_t kThemeKinetic = 1;
constexpr std::uint8_t kThemeKiroshi = 2;
constexpr std::uint8_t kThemeStealth = 3;

constexpr std::uint8_t kReticleOff = 0;
constexpr std::uint8_t kReticleBrackets = 1;
constexpr std::uint8_t kReticleKiroshi = 2;
constexpr std::uint8_t kReticleTerminator = 3;

constexpr std::uint8_t kReticleModeOff = 0;
constexpr std::uint8_t kReticleModeActiveOnly = 1;
constexpr std::uint8_t kReticleModeAlways = 2;

constexpr std::uint8_t kAnchorTarget = 0;
constexpr std::uint8_t kAnchorReticle = 1;
constexpr std::uint8_t kAnchorCorner = 2;

constexpr std::uint8_t kEspFilterOff = 0;
constexpr std::uint8_t kEspFilterThreats = 1;
constexpr std::uint8_t kEspFilterDots = 2;
constexpr std::uint8_t kEspFilterAll = 3;

struct RenderTarget {
    std::uint8_t kind;
    std::uint8_t flags;
    std::uint8_t hp_pct;
    std::uint8_t alert_pct;
    std::uint8_t is_focused;
    std::uint8_t dimmed;
    std::uint8_t extra_flags;
    std::uint8_t veh_charging;
    float dist;
    float rel_z;
    float bearing_deg;
    float rel_angle_rad;
    float radar_x;
    float radar_y;
    float radar_cone_angle;
    float screen_x;
    float screen_y;
    float screen_top;
    float screen_bottom;
    float cone_x[6];
    float cone_y[6];
    char callsign[28];
    char detail[36];
};

struct RenderFocusInfo {
    std::uint8_t kind;
    std::uint8_t advice_level;
    std::uint8_t hp_pct;
    std::uint8_t is_police_subject;
    float dist;
    float rel_z;
    float speed;
    std::int32_t facing_deg;
    char title[56];
    char badge[24];
    char subtitle[80];
    char cell_labels[6][24];
    char cell_values[6][48];
    std::uint8_t cell_tones[6];
    std::uint8_t pad_cells[2];
    char tactic_text[112];
    char tech_footer[88];
};

struct RenderPoliceSubject {
    std::uint8_t subject_type; // 0=none, 1=player, 2=npc, 3=cleared
    std::uint8_t pad[3];
    char tag[16];
    char title[40];
    char detail[36];
};

struct RenderPoliceWing {
    std::uint8_t live;
    std::uint8_t stars;
    std::uint8_t subject_count;
    std::uint8_t dispatched;
    std::uint8_t arrived;
    std::uint8_t fighting;
    std::uint8_t dead;
    std::uint8_t patrol;
    std::uint8_t armored;
    std::uint8_t air;
    std::uint8_t pad[2];
    char phase_text[56];
    char footer_text[64];
    RenderPoliceSubject subjects[4];
};

struct RenderCockpit {
    float anim;
    float speed_kmh;
    float g_force;
    float slope_pct;
    float altitude_m;
    float heading_deg;
    std::uint8_t hull_pct;
    std::uint8_t gear;
    std::uint8_t near_law_count;
    std::uint8_t pad;
    char veh_title[56];
    char veh_sub[48];
};

struct RenderThreatFeedItem {
    std::uint8_t kind;
    std::uint8_t alert_pct;
    std::uint8_t pad[2];
    float dist;
    char title[40];
    char sub[40];
    char dir_tag[16];
};

struct RenderAwakening {
    std::uint8_t active;
    std::uint8_t icon_id;
    std::uint8_t revoked;
    std::uint8_t pad0;
    std::uint8_t rgb[3];
    std::uint8_t pad1;
    float age;
    float duration;
    char proto_tag[48];
    char title[64];
    char sub[96];
};

struct RenderHudNotice {
    std::uint8_t active;
    std::uint8_t icon_id;
    std::uint8_t revoked;
    std::uint8_t pad0;
    std::uint8_t rgb[3];
    std::uint8_t pad1;
    float age;
    float duration;
    char title[64];
    char sub[96];
};

struct RenderArsenal {
    std::uint8_t scanner_open;
    std::uint8_t scanner_mode;       // 0=off, 1=passive, 2=active
    std::uint8_t focus_native_active;
    std::uint8_t cyberdeck_enabled;  // 1=显示黑客选项单，0=仅显示信息卡
    std::uint8_t hack_kind;          // 0=none, 1=ped, 2=veh
    std::uint8_t hack_selected;      // 0..4
    std::uint8_t hack_uploading;     // 0/1
    std::uint8_t hack_active_idx;
    std::uint8_t aim_mode;
    std::uint8_t aim_locked;
    std::uint8_t aim_is_heart;
    std::uint8_t parry_mode;
    std::uint8_t parry_state;        // 0=idle, 1=windup, 2=parried, 3=riposte
    std::uint8_t reticle_mode;       // 0=off, 1=active_scan_only, 2=always
    std::uint8_t hack_count;         // 1..5
    std::uint8_t pad_a[5];
    float scanner_anim;
    float dpi_scale;                 // 真实显示器 DPI 倍率（GetDpiForMonitor / 96.0；<=0.1 按分辨率）
    float reserved_f1;
    float hack_upload_frac;
    float hack_target_sx;
    float hack_target_sy;
    float hack_detonate_rem;
    float aim_fov_norm;
    float aim_bone_sx;
    float aim_bone_sy;
    float aim_dist;
    float parry_angle;
    float parry_dist;
    float parry_flash;
    float f2_sweep_age;          // 保留 ABI 槽位（常置 -1.0，F2 不再绘制全屏扫光）
    char hack_names[5][32];
    char hack_upload_label[40];
    char aim_pill_text[56];
    char parry_pill_text[56];
};

constexpr std::uint32_t kMaxArChevrons = 12;
constexpr std::uint32_t kMaxLootBeacons = 24;

struct ArChevron {
    float left_x, left_y;
    float tip_x, tip_y;
    float right_x, right_y;
    float tail_x, tail_y;
    float dist;
    float alpha;
};

struct LootBeacon {
    float sx, sy;
    float dist;
    std::uint8_t category;
    std::uint8_t on_screen;
    std::uint8_t pad[2];
    std::uint32_t handle;
    char name[40];
};

struct V5HudSnapshot {
    std::uint8_t ar_active;
    std::uint8_t ar_is_mission;
    std::uint8_t ar_chevron_count;
    std::uint8_t ar_turn_dir;
    float ar_turn_sx, ar_turn_sy;
    float ar_turn_dist;
    float ar_route_remaining_m;
    ArChevron chevrons[kMaxArChevrons];
    std::uint32_t loot_count;
    std::uint32_t loot_total_nearby;
    LootBeacon loot[kMaxLootBeacons];
    std::uint8_t cctv_active;
    std::uint8_t jam_active;
    std::uint8_t x3gps_active;
    std::uint8_t pad_c;
    float cctv_fov;
    float cctv_yaw_deg;
    float cctv_pitch_deg;
    float jam_remaining_sec;
    char cctv_tag[32];
};

#define V5_HUD_D2D_EXT_STRUCT_ONLY
#include "v5_hud_d2d_ext.hpp"
#undef V5_HUD_D2D_EXT_STRUCT_ONLY

struct RenderFrame {
    std::uintptr_t game_window;
    std::uintptr_t menu_window;
    std::uint64_t protocol_mask;
    std::int32_t x;
    std::int32_t y;
    std::uint32_t width;
    std::uint32_t height;
    float safe_left;
    float safe_width;
    std::uint8_t theme;
    std::uint8_t reticle_style;
    std::uint8_t stealth_level;
    std::uint8_t english;
    std::uint8_t has_focus;
    std::uint8_t anchor_mode;
    std::uint8_t npc_esp_mode;
    std::uint8_t veh_esp_mode;
    std::uint8_t veh_dwell_charging;
    std::uint8_t veh_scan_enabled;
    std::uint8_t sys_style;
    std::uint8_t hud_notice_count;
    std::uint32_t layer_flags;
    float opacity;
    float max_range;
    float snap_radius;
    float cam_yaw_deg;
    float focus_anim;
    float focus_scan_age;
    float veh_ready_age;
    float reticle_lock_anim;
    float veh_dwell_frac;
    float sonar_time;
    float clear_toast_age;
    float anim_time_sec;
    float focus_screen_x;
    float focus_screen_top;
    float focus_screen_bottom;
    float left_wing_h;
    float right_wing_h;
    float left_sweep;
    float right_sweep;
    float left_rgb[3];
    float left_count_flash[5];
    float mod_rack_h;
    float mod_rack_alpha;
    float bus_flash[5];
    std::uint32_t tracked_count;
    std::uint32_t hostile_count;
    std::uint32_t gang_count;
    std::uint32_t guard_count;
    std::uint32_t law_count;
    std::uint32_t vehicle_count;
    std::uint32_t corpse_count;
    std::uint32_t target_count;
    std::int32_t focus_index;
    std::uint32_t threat_feed_count;
    std::uint32_t veh_dwell_ms;
    char world_loc_line[96];
    char world_time_line[96];
    char clear_toast_title[56];
    char clear_toast_sub[72];
    RenderThreatFeedItem threat_feed[3];
    RenderPoliceWing police;
    RenderCockpit cockpit;
    RenderFocusInfo focus;
    RenderAwakening awakening;
    RenderHudNotice hud_notices[2];
    RenderArsenal arsenal;
    RenderTarget targets[max_targets];
    V5HudSnapshot v5;
    float v5_loot_alpha;
    std::uint8_t v5_standalone_only;
    std::uint8_t v5_pad[3];
    V5ExtHud v5_ext;
};

static_assert(sizeof(ArChevron) == 40, "ArChevron size mismatch");
static_assert(sizeof(LootBeacon) == 60, "LootBeacon size mismatch");
static_assert(sizeof(V5HudSnapshot) == 2000, "V5HudSnapshot size mismatch");
static_assert(sizeof(RenderTarget) == 164, "RenderTarget size mismatch");
static_assert(sizeof(RenderFocusInfo) == 820, "RenderFocusInfo size mismatch");
static_assert(sizeof(RenderPoliceSubject) == 96, "RenderPoliceSubject size mismatch");
static_assert(sizeof(RenderPoliceWing) == 516, "RenderPoliceWing size mismatch");
static_assert(sizeof(RenderCockpit) == 132, "RenderCockpit size mismatch");
static_assert(sizeof(RenderThreatFeedItem) == 104, "RenderThreatFeedItem size mismatch");
static_assert(sizeof(RenderAwakening) == 224, "RenderAwakening size mismatch");
static_assert(sizeof(RenderHudNotice) == 176, "RenderHudNotice size mismatch");
static_assert(sizeof(RenderArsenal) == 392, "RenderArsenal size mismatch");
static_assert(offsetof(RenderFrame, world_loc_line) == 244, "RenderFrame world_loc_line offset mismatch");
static_assert(offsetof(RenderFrame, awakening) == 2344, "RenderFrame awakening offset mismatch");
static_assert(offsetof(RenderFrame, arsenal) == 2920, "RenderFrame arsenal offset mismatch");
static_assert(offsetof(RenderFrame, targets) == 3312, "RenderFrame targets offset mismatch");
static_assert(offsetof(RenderFrame, v5) == 3312 + max_targets * 164, "RenderFrame v5 offset mismatch");
static_assert(offsetof(RenderFrame, v5_ext) == 3312 + max_targets * 164 + 2008, "RenderFrame v5_ext offset mismatch");
static_assert(sizeof(RenderFrame) == 3312 + max_targets * 164 + 2008 + 224, "RenderFrame size mismatch");

template <typename T>
inline T clamp_val(T v, T lo, T hi) noexcept {
    return v < lo ? lo : (v > hi ? hi : v);
}

constexpr wchar_t kWindowClass[] = L"MandyMenuEspV3Win32";
constexpr UINT_PTR kWatchdogTimer = 0xE503;
constexpr ULONGLONG kWatchdogTimeoutMs = 950;

inline float clamp_f(float v, float lo, float hi) noexcept {
    return v < lo ? lo : (v > hi ? hi : v);
}

inline float effective_hud_scale(std::uint32_t height, float dpi_scale) noexcept {
    const float h = static_cast<float>(height > 0 ? height : 1080u);
    const float res_scale = h / 1080.0f;
    const float win_dpi = (std::isfinite(dpi_scale) && dpi_scale > 1.01f)
        ? clamp_f(dpi_scale, 1.0f, 3.0f)
        : 0.0f;
    const float max_safe = clamp_f(h / 640.0f, 0.78f, 3.0f);
    return clamp_f(std::max(res_scale, win_dpi), 0.78f, max_safe);
}

inline float snap(float v) noexcept {
    return std::floor(v) + 0.5f;
}

inline float snapi(float v) noexcept {
    return std::floor(v + 0.5f);
}

inline D2D1_COLOR_F rgba(int r, int g, int b, float a = 1.0f) noexcept {
    return D2D1::ColorF(static_cast<float>(r) / 255.0f, static_cast<float>(g) / 255.0f,
                        static_cast<float>(b) / 255.0f, a);
}

inline D2D1_COLOR_F with_alpha(D2D1_COLOR_F c, float a) noexcept {
    c.a = clamp_f(a, 0.0f, 1.0f);
    return c;
}

struct Palette {
    D2D1_COLOR_F hostile;
    D2D1_COLOR_F gang;
    D2D1_COLOR_F guard;
    D2D1_COLOR_F law;
    D2D1_COLOR_F civilian;
    D2D1_COLOR_F vehicle;
    D2D1_COLOR_F corpse;
    D2D1_COLOR_F accent;
    D2D1_COLOR_F cyber;
    D2D1_COLOR_F card_bg;
    D2D1_COLOR_F card_border;
    D2D1_COLOR_F wing_bg;
    D2D1_COLOR_F sonar;
    D2D1_COLOR_F cockpit_accent;
    D2D1_COLOR_F cockpit_warn;
};

Palette theme_palette(std::uint8_t theme) noexcept {
    switch (theme) {
        case kThemeKinetic:
            return {
                rgba(255, 59, 82), rgba(204, 102, 255), rgba(255, 159, 46), rgba(56, 168, 255), rgba(213, 228, 245),
                rgba(84, 232, 255), rgba(125, 143, 166), rgba(84, 232, 255), rgba(84, 232, 255),
                rgba(9, 15, 24, 0.90f), rgba(84, 232, 255, 0.45f), rgba(8, 14, 22, 0.84f),
                rgba(84, 232, 255), rgba(84, 232, 255), rgba(255, 71, 96)
            };
        case kThemeKiroshi:
            return {
                rgba(255, 42, 109), rgba(212, 92, 255), rgba(252, 238, 10), rgba(5, 217, 232), rgba(209, 247, 255),
                rgba(5, 217, 232), rgba(126, 138, 156), rgba(5, 217, 232), rgba(252, 238, 10),
                rgba(14, 10, 20, 0.90f), rgba(5, 217, 232, 0.52f), rgba(15, 11, 22, 0.84f),
                rgba(5, 217, 232), rgba(252, 238, 10), rgba(255, 42, 109)
            };
        case kThemeStealth:
            return {
                rgba(255, 77, 94), rgba(201, 140, 255), rgba(230, 195, 106), rgba(107, 184, 232), rgba(184, 196, 207),
                rgba(126, 208, 184), rgba(111, 124, 135), rgba(72, 240, 164), rgba(72, 240, 164),
                rgba(10, 14, 13, 0.88f), rgba(72, 240, 164, 0.38f), rgba(9, 13, 12, 0.82f),
                rgba(72, 240, 164), rgba(72, 240, 164), rgba(255, 77, 94)
            };
        default: // kThemeNative
            return {
                rgba(255, 66, 90), rgba(217, 107, 255), rgba(255, 190, 61), rgba(77, 184, 255), rgba(237, 242, 247),
                rgba(110, 231, 255), rgba(140, 153, 168), rgba(232, 244, 255), rgba(66, 227, 255),
                rgba(13, 17, 23, 0.88f), rgba(235, 243, 255, 0.30f), rgba(11, 15, 21, 0.82f),
                rgba(92, 230, 255), rgba(66, 227, 255), rgba(255, 82, 104)
            };
    }
}

D2D1_COLOR_F kind_color(std::uint8_t kind, const Palette& p) noexcept {
    switch (kind) {
        case kKindHostile: return p.hostile;
        case kKindGang: return p.gang;
        case kKindGuard: return p.guard;
        case kKindLaw: return p.law;
        case kKindVehicle: return p.vehicle;
        case kKindCorpse: return p.corpse;
        case kKindCctv: return rgba(66, 227, 255);
        case kKindAtm: return rgba(75, 240, 168);
        case kKindAlarm: return rgba(255, 190, 61);
        default: return p.civilian;
    }
}

D2D1_COLOR_F tone_color(std::uint8_t tone, const Palette& p) noexcept {
    switch (tone) {
        case kToneAccent: return p.cyber;
        case kToneWarn: return p.guard;
        case kToneDanger: return p.hostile;
        case kToneOk: return rgba(94, 240, 168);
        case kToneMuted: return rgba(138, 153, 170);
        case kToneGang: return p.gang;
        default: return rgba(234, 242, 250);
    }
}

std::wstring utf8_to_wide(const char* src, std::size_t max_bytes) {
    if (!src || !src[0]) return {};
    const auto len = static_cast<int>(strnlen(src, max_bytes));
    if (len <= 0) return {};
    const int needed = MultiByteToWideChar(CP_UTF8, 0, src, len, nullptr, 0);
    if (needed <= 0) return {};
    std::wstring out(static_cast<std::size_t>(needed), L'\0');
    MultiByteToWideChar(CP_UTF8, 0, src, len, &out[0], needed);
    return out;
}

struct FontSet {
    float scale{};
    ComPtr<IDWriteTextFormat> ui_hero;
    ComPtr<IDWriteTextFormat> ui_title;
    ComPtr<IDWriteTextFormat> ui_bold;
    ComPtr<IDWriteTextFormat> ui_med;
    ComPtr<IDWriteTextFormat> ui_small;
    ComPtr<IDWriteTextFormat> ui_tiny;
    ComPtr<IDWriteTextFormat> ui_right_med;
    ComPtr<IDWriteTextFormat> ui_right_small;
    ComPtr<IDWriteTextFormat> ui_center_small;
    ComPtr<IDWriteTextFormat> ui_center_tiny;
    ComPtr<IDWriteTextFormat> mono_huge_center;
    ComPtr<IDWriteTextFormat> mono_big_center;
    ComPtr<IDWriteTextFormat> mono_bold;
    ComPtr<IDWriteTextFormat> mono_small;
    ComPtr<IDWriteTextFormat> mono_right;
    ComPtr<IDWriteTextFormat> mono_center;
    ComPtr<IDWriteTextFormat> mono_micro_center;
    ComPtr<IDWriteTextFormat> mono_tiny;

    bool init(IDWriteFactory* dwrite, float s) noexcept {
        if (std::abs(scale - s) < 0.01f && ui_bold) return true;
        scale = s;
        auto make = [&](const wchar_t* face, DWRITE_FONT_WEIGHT weight, float px,
                        DWRITE_TEXT_ALIGNMENT align, ComPtr<IDWriteTextFormat>& out) -> bool {
            out.Reset();
            if (FAILED(dwrite->CreateTextFormat(
                    face, nullptr, weight, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL,
                    px * s, L"zh-CN", &out))) {
                return false;
            }
            out->SetTextAlignment(align);
            out->SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            out->SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            return true;
        };
        return make(L"Microsoft YaHei UI", DWRITE_FONT_WEIGHT_BOLD, 14.8f, DWRITE_TEXT_ALIGNMENT_LEADING, ui_hero) &&
               make(L"Microsoft YaHei UI", DWRITE_FONT_WEIGHT_BOLD, 13.5f, DWRITE_TEXT_ALIGNMENT_LEADING, ui_title) &&
               make(L"Microsoft YaHei UI", DWRITE_FONT_WEIGHT_BOLD, 12.0f, DWRITE_TEXT_ALIGNMENT_LEADING, ui_bold) &&
               make(L"Microsoft YaHei UI", DWRITE_FONT_WEIGHT_SEMI_BOLD, 10.8f, DWRITE_TEXT_ALIGNMENT_LEADING, ui_med) &&
               make(L"Microsoft YaHei UI", DWRITE_FONT_WEIGHT_SEMI_BOLD, 9.8f, DWRITE_TEXT_ALIGNMENT_LEADING, ui_small) &&
               make(L"Microsoft YaHei UI", DWRITE_FONT_WEIGHT_NORMAL, 9.0f, DWRITE_TEXT_ALIGNMENT_LEADING, ui_tiny) &&
               make(L"Microsoft YaHei UI", DWRITE_FONT_WEIGHT_SEMI_BOLD, 10.4f, DWRITE_TEXT_ALIGNMENT_TRAILING, ui_right_med) &&
               make(L"Microsoft YaHei UI", DWRITE_FONT_WEIGHT_SEMI_BOLD, 9.4f, DWRITE_TEXT_ALIGNMENT_TRAILING, ui_right_small) &&
               make(L"Microsoft YaHei UI", DWRITE_FONT_WEIGHT_SEMI_BOLD, 10.4f, DWRITE_TEXT_ALIGNMENT_CENTER, ui_center_small) &&
               make(L"Microsoft YaHei UI", DWRITE_FONT_WEIGHT_NORMAL, 9.2f, DWRITE_TEXT_ALIGNMENT_CENTER, ui_center_tiny) &&
               make(L"Bahnschrift", DWRITE_FONT_WEIGHT_BOLD, 34.0f, DWRITE_TEXT_ALIGNMENT_CENTER, mono_huge_center) &&
               make(L"Bahnschrift", DWRITE_FONT_WEIGHT_BOLD, 15.0f, DWRITE_TEXT_ALIGNMENT_CENTER, mono_big_center) &&
               make(L"Bahnschrift", DWRITE_FONT_WEIGHT_BOLD, 11.4f, DWRITE_TEXT_ALIGNMENT_LEADING, mono_bold) &&
               make(L"Bahnschrift", DWRITE_FONT_WEIGHT_SEMI_BOLD, 9.6f, DWRITE_TEXT_ALIGNMENT_LEADING, mono_small) &&
               make(L"Bahnschrift", DWRITE_FONT_WEIGHT_SEMI_BOLD, 10.0f, DWRITE_TEXT_ALIGNMENT_TRAILING, mono_right) &&
               make(L"Bahnschrift", DWRITE_FONT_WEIGHT_BOLD, 10.4f, DWRITE_TEXT_ALIGNMENT_CENTER, mono_center) &&
               make(L"Bahnschrift", DWRITE_FONT_WEIGHT_BOLD, 6.2f, DWRITE_TEXT_ALIGNMENT_CENTER, mono_micro_center) &&
               make(L"Consolas", DWRITE_FONT_WEIGHT_NORMAL, 9.2f, DWRITE_TEXT_ALIGNMENT_LEADING, mono_tiny);
    }
};

struct DrawCtx {
    ID2D1Factory* factory;
    IDWriteFactory* dwrite;
    ID2D1RenderTarget* rt;
    ID2D1SolidColorBrush* brush;
    FontSet& fonts;
    float alpha;
    float s;

    void set_color(D2D1_COLOR_F c, float a_mult = 1.0f) noexcept {
        brush->SetColor(with_alpha(c, c.a * alpha * a_mult));
    }

    void crisp_line(float x1, float y1, float x2, float y2, D2D1_COLOR_F c, float lw,
                    float a_mult = 1.0f, bool keyline = true) noexcept {
        const D2D1_POINT_2F p1{snap(x1), snap(y1)};
        const D2D1_POINT_2F p2{snap(x2), snap(y2)};
        if (keyline) {
            set_color(rgba(0, 0, 0, 0.78f), a_mult);
            rt->DrawLine(p1, p2, brush, lw + 2.0f);
        }
        set_color(c, a_mult);
        rt->DrawLine(p1, p2, brush, lw);
    }

    void crisp_text(const std::wstring& text, IDWriteTextFormat* fmt, const D2D1_RECT_F& r, D2D1_COLOR_F c,
                    float a_mult = 1.0f, bool shadow = true) noexcept {
        if (text.empty() || !fmt) return;
        const D2D1_RECT_F rr{snapi(r.left), snapi(r.top), snapi(r.right), snapi(r.bottom)};
        if (shadow) {
            set_color(rgba(0, 0, 0, 0.90f), a_mult);
            const D2D1_RECT_F sr{rr.left + 1.0f, rr.top + 1.0f, rr.right + 1.0f, rr.bottom + 1.0f};
            rt->DrawText(text.c_str(), static_cast<UINT32>(text.size()), fmt, sr, brush,
                         D2D1_DRAW_TEXT_OPTIONS_CLIP);
        }
        set_color(c, a_mult);
        rt->DrawText(text.c_str(), static_cast<UINT32>(text.size()), fmt, rr, brush,
                     D2D1_DRAW_TEXT_OPTIONS_CLIP);
    }

    float measure_width(const std::wstring& text, IDWriteTextFormat* fmt, float max_w = 560.0f) noexcept {
        if (text.empty() || !fmt) return 0.0f;
        ComPtr<IDWriteTextLayout> layout;
        if (FAILED(dwrite->CreateTextLayout(text.c_str(), static_cast<UINT32>(text.size()), fmt, max_w, 40.0f, &layout))) {
            return static_cast<float>(text.size()) * 7.2f * s;
        }
        DWRITE_TEXT_METRICS m{};
        if (FAILED(layout->GetMetrics(&m))) return static_cast<float>(text.size()) * 7.2f * s;
        return m.widthIncludingTrailingWhitespace;
    }

    void draw_chamfer_panel(float x, float y, float w, float h, float cut,
                            D2D1_COLOR_F fill_col, D2D1_COLOR_F border_col, float a_mult = 1.0f) noexcept {
        ComPtr<ID2D1PathGeometry> geo;
        ComPtr<ID2D1GeometrySink> sink;
        if (FAILED(factory->CreatePathGeometry(&geo)) || FAILED(geo->Open(&sink))) {
            set_color(fill_col, a_mult);
            rt->FillRectangle(D2D1::RectF(x, y, x + w, y + h), brush);
            set_color(border_col, a_mult);
            rt->DrawRectangle(D2D1::RectF(x, y, x + w, y + h), brush, 1.0f);
            return;
        }
        const float ix = snapi(x), iy = snapi(y), iw = snapi(w), ih = snapi(h), c = snapi(cut);
        sink->BeginFigure({ix + c, iy}, D2D1_FIGURE_BEGIN_FILLED);
        sink->AddLine({ix + iw, iy});
        sink->AddLine({ix + iw, iy + ih - c});
        sink->AddLine({ix + iw - c, iy + ih});
        sink->AddLine({ix, iy + ih});
        sink->AddLine({ix, iy + c});
        sink->EndFigure(D2D1_FIGURE_END_CLOSED);
        sink->Close();

        set_color(fill_col, a_mult);
        rt->FillGeometry(geo.Get(), brush);
        set_color(border_col, a_mult);
        rt->DrawGeometry(geo.Get(), brush, 1.0f);
    }

    void draw_arc(float cx, float cy, float radius, float start_rad, float sweep_rad,
                  D2D1_COLOR_F col, float lw, float a_mult = 1.0f, bool keyline = true) noexcept {
        if (sweep_rad <= 0.01f || radius < 2.0f) return;
        const int segs = std::max(8, static_cast<int>(sweep_rad * 12.0f));
        ComPtr<ID2D1PathGeometry> geo;
        ComPtr<ID2D1GeometrySink> sink;
        if (FAILED(factory->CreatePathGeometry(&geo)) || FAILED(geo->Open(&sink))) return;
        for (int i = 0; i <= segs; ++i) {
            const float a = start_rad + sweep_rad * (static_cast<float>(i) / static_cast<float>(segs));
            const D2D1_POINT_2F pt{cx + std::cos(a) * radius, cy + std::sin(a) * radius};
            if (i == 0) sink->BeginFigure(pt, D2D1_FIGURE_BEGIN_HOLLOW);
            else sink->AddLine(pt);
        }
        sink->EndFigure(D2D1_FIGURE_END_OPEN);
        sink->Close();
        if (keyline) {
            set_color(rgba(0, 0, 0, 0.80f), a_mult);
            rt->DrawGeometry(geo.Get(), brush, lw + 2.0f);
        }
        set_color(col, a_mult);
        rt->DrawGeometry(geo.Get(), brush, lw);
    }
};

#include "v5_hud_d2d_ext.hpp"

struct TargetBox {
    float cx, cy, left, right, top, bottom, w, h;
};

TargetBox compute_target_box(const RenderTarget& t, float w, float h) noexcept {
    const float sx = t.screen_x * w;
    const float sy = t.screen_y * h;
    const float top = t.screen_top * h;
    const float bot = t.screen_bottom * h;
    const float bh = std::max(14.0f, bot - top);
    const float ratio = (t.kind == kKindVehicle) ? 0.95f
        : (t.kind == kKindCctv || t.kind == kKindAlarm ? 0.85f
        : (t.kind == kKindAtm ? 0.58f
        : (t.kind == kKindCorpse ? 0.72f : 0.30f)));
    const float half_w = clamp_f(bh * ratio, 10.0f, w * 0.22f);
    return {sx, sy, sx - half_w, sx + half_w, top, bot, half_w * 2.0f, bh};
}

void draw_corner_brackets(DrawCtx& d, const TargetBox& b, D2D1_COLOR_F col, float lw,
                          float ratio, float a_mult) noexcept {
    const float lx = clamp_f(b.w * ratio, 6.0f * d.s, 20.0f * d.s);
    const float ly = clamp_f(b.h * ratio, 6.0f * d.s, 20.0f * d.s);
    d.crisp_line(b.left, b.top, b.left + lx, b.top, col, lw, a_mult);
    d.crisp_line(b.left, b.top, b.left, b.top + ly, col, lw, a_mult);
    d.crisp_line(b.right, b.top, b.right - lx, b.top, col, lw, a_mult);
    d.crisp_line(b.right, b.top, b.right, b.top + ly, col, lw, a_mult);
    d.crisp_line(b.left, b.bottom, b.left + lx, b.bottom, col, lw, a_mult);
    d.crisp_line(b.left, b.bottom, b.left, b.bottom - ly, col, lw, a_mult);
    d.crisp_line(b.right, b.bottom, b.right - lx, b.bottom, col, lw, a_mult);
    d.crisp_line(b.right, b.bottom, b.right, b.bottom - ly, col, lw, a_mult);
}

// 1. 3D 地面视线锥体
void draw_vision_cone(DrawCtx& d, const RenderTarget& t, float w, float h, const Palette& pal) noexcept {
    if ((t.flags & kFlagConeValid) == 0 || t.kind == kKindCivilian || t.kind == kKindVehicle || t.kind == kKindCorpse) {
        return;
    }
    const auto col = kind_color(t.kind, pal);
    ComPtr<ID2D1PathGeometry> geo;
    ComPtr<ID2D1GeometrySink> sink;
    if (SUCCEEDED(d.factory->CreatePathGeometry(&geo)) && SUCCEEDED(geo->Open(&sink))) {
        sink->BeginFigure({t.cone_x[0] * w, t.cone_y[0] * h}, D2D1_FIGURE_BEGIN_FILLED);
        for (int k = 1; k <= 5; ++k) {
            sink->AddLine({t.cone_x[k] * w, t.cone_y[k] * h});
        }
        sink->EndFigure(D2D1_FIGURE_END_CLOSED);
        sink->Close();
        d.set_color(with_alpha(col, t.kind == kKindHostile ? 0.16f : 0.10f));
        d.rt->FillGeometry(geo.Get(), d.brush);
    }
    d.crisp_line(t.cone_x[0] * w, t.cone_y[0] * h, t.cone_x[1] * w, t.cone_y[1] * h, col, 1.2f * d.s, 0.72f);
    d.crisp_line(t.cone_x[0] * w, t.cone_y[0] * h, t.cone_x[5] * w, t.cone_y[5] * h, col, 1.2f * d.s, 0.72f);
    for (int k = 1; k < 5; ++k) {
        d.crisp_line(t.cone_x[k] * w, t.cone_y[k] * h, t.cone_x[k + 1] * w, t.cone_y[k + 1] * h, col, 1.0f * d.s, 0.55f);
    }
}

// 2. 主动战术声呐脉冲（带深色微底板确保亮云背景下也极清锐）
void draw_sonar_wave(DrawCtx& d, const RenderFrame& f, const Palette& pal) noexcept {
    if (f.sonar_time < 0.0f) return;
    const float w = static_cast<float>(f.width);
    const float h = static_cast<float>(f.height);
    const float t = f.sonar_time;
    const float max_r = std::hypot(w, h) * 0.62f;
    const float wave_r = (t / 1.45f) * max_r;
    const float cx = w * 0.5f;
    const float cy = h * 0.52f;

    if (t < 1.6f && wave_r > 4.0f) {
        const float fade = std::max(0.0f, 1.0f - t / 1.55f);
        d.set_color(pal.sonar, fade * 0.85f);
        d.rt->DrawEllipse(D2D1::Ellipse({cx, cy}, wave_r, wave_r), d.brush, 2.0f * d.s);
        if (wave_r > 26.0f * d.s) {
            d.set_color(pal.sonar, fade * 0.36f);
            d.rt->DrawEllipse(D2D1::Ellipse({cx, cy}, wave_r - 22.0f * d.s, wave_r - 22.0f * d.s), d.brush, 1.1f * d.s);
        }
    }

    const float rem = std::max(0.0f, 3.8f - t);
    if (rem > 0.0f) {
        const float a = rem < 0.5f ? (rem / 0.5f) : 1.0f;
        const float pw = 250.0f * d.s;
        const float ph = 22.0f * d.s;
        const float px = w * 0.5f - pw * 0.5f;
        const float py = 12.0f * d.s;
        d.draw_chamfer_panel(px, py, pw, ph, 5.0f * d.s, rgba(8, 13, 20, 0.80f), pal.sonar, a);
        char buf[64]{};
        if (f.english) std::snprintf(buf, sizeof(buf), "SONAR PULSE // ACTIVE %.1fs", rem);
        else std::snprintf(buf, sizeof(buf), "SONAR PULSE // 光学声呐回波 %.1fs", rem);
        d.crisp_text(utf8_to_wide(buf, sizeof(buf)), d.fonts.ui_center_small.Get(),
                     D2D1::RectF(px, py, px + pw, py + ph), pal.sonar, a);
    }
}

// 目标扫描分析 3 阶段光学动效辅助函数（1. 角框收束 160ms → 2. 单次激光扫线与淡余晖 → 3. 轻盈锁合确认）
inline float ease_out_cubic(float t) noexcept {
    const float c = clamp_f(t, 0.0f, 1.0f);
    const float inv = 1.0f - c;
    return 1.0f - inv * inv * inv;
}

inline float ease_in_out_sine(float t) noexcept {
    const float c = clamp_f(t, 0.0f, 1.0f);
    return -(std::cos(kPi * c) - 1.0f) * 0.5f;
}

inline TargetBox converged_box(const TargetBox& b, float scan_age, float s) noexcept {
    const float p = ease_out_cubic(scan_age / 0.16f);
    const float pad = (1.0f - p) * 12.0f * s;
    const float pad_y = pad * 0.85f;
    return {
        b.cx, b.cy,
        b.left - pad, b.right + pad,
        b.top - pad_y, b.bottom + pad_y,
        b.w + pad * 2.0f, b.h + pad_y * 2.0f,
    };
}

// 支柱二【ESP 线框】被动可见模式：0=none, 1=dot(微点), 2=box(完整战术角框)
inline std::uint8_t passive_display_mode(const RenderTarget& t, const RenderFrame& f, bool sonar_pinged) noexcept {
    if ((t.extra_flags & kExtraActiveOnly) != 0) return 0;
    if (t.kind == kKindCorpse) {
        if ((f.layer_flags & kLayerShowCorpses) == 0) return 0;
        return (f.npc_esp_mode != kEspFilterOff || sonar_pinged) ? 2 : 0;
    }
    if (t.kind == kKindVehicle) {
        if (f.veh_esp_mode == kEspFilterOff) return sonar_pinged ? 2 : 0;
        const bool is_threat_v = (t.extra_flags & kExtraVehThreat) != 0;
        if (is_threat_v || sonar_pinged) return 2;
        if (f.veh_esp_mode == kEspFilterThreats) return 0;
        if (f.veh_esp_mode == kEspFilterDots) return 1;
        return 2; // kEspFilterAll
    }
    // NPC（敌对/武装/执法/平民）
    if (f.npc_esp_mode == kEspFilterOff) return sonar_pinged ? 2 : 0;
    if (t.kind != kKindCivilian || sonar_pinged) return 2;
    if (f.npc_esp_mode == kEspFilterThreats) return 0;
    if (f.npc_esp_mode == kEspFilterDots) return 1;
    return 2; // kEspFilterAll
}

void draw_target_scan_overlay(
    DrawCtx& d,
    const TargetBox& b,
    D2D1_COLOR_F col,
    float scan_age,
    bool is_veh_charging,
    float dwell_frac,
    float veh_ready_age) noexcept {
    float beam_p = -1.0f;
    float beam_alpha = 0.0f;
    if (is_veh_charging) {
        beam_p = clamp_f(dwell_frac, 0.0f, 1.0f);
        beam_alpha = 0.95f;
    } else if (scan_age >= 0.03f && scan_age <= 0.45f) {
        const float raw = (scan_age - 0.03f) / 0.42f;
        beam_p = ease_in_out_sine(raw);
        beam_alpha = raw < 0.12f ? (raw / 0.12f) : (raw > 0.80f ? (1.0f - raw) / 0.20f : 1.0f);
    }

    if (beam_p >= 0.0f && beam_alpha > 0.01f && b.h >= 12.0f * d.s) {
        const float scan_y = b.top + b.h * beam_p;
        const float trail_h = clamp_f(b.h * 0.34f, 7.0f * d.s, 22.0f * d.s);
        const D2D1_RECT_F clip_r{b.left, b.top, b.right, b.bottom};
        d.rt->PushAxisAlignedClip(clip_r, D2D1_ANTIALIAS_MODE_ALIASED);

        // 5 阶单色淡余晖带（原生零纹理开销，240Hz 丝滑）
        constexpr int kSteps = 5;
        const float step_h = trail_h / static_cast<float>(kSteps);
        for (int k = 0; k < kSteps; ++k) {
            const float frac = static_cast<float>(k + 1) / static_cast<float>(kSteps);
            const float sy0 = scan_y - trail_h + static_cast<float>(k) * step_h;
            const float sy1 = sy0 + step_h + 0.5f;
            d.set_color(col, beam_alpha * 0.18f * frac * frac);
            d.rt->FillRectangle(D2D1::RectF(b.left + 1.0f, sy0, b.right - 1.0f, sy1), d.brush);
        }

        // 纤细锐利激光扫描主线 + 中心微白高光
        const float sy = snap(scan_y);
        d.set_color(col, beam_alpha * 0.92f);
        d.rt->DrawLine({b.left + 1.0f, sy}, {b.right - 1.0f, sy}, d.brush, 1.4f * d.s);
        if (b.w > 12.0f * d.s) {
            d.set_color(rgba(255, 255, 255), beam_alpha * 0.55f);
            d.rt->DrawLine({b.left + 4.0f * d.s, sy}, {b.right - 4.0f * d.s, sy}, d.brush, 0.75f * d.s);
        }
        d.rt->PopAxisAlignedClip();

        // 框体外侧同步随动的光学游标刻度
        d.crisp_line(b.left - 4.0f * d.s, scan_y, b.left - 1.0f * d.s, scan_y, col, 1.2f * d.s, beam_alpha * 0.90f);
        d.crisp_line(b.right + 1.0f * d.s, scan_y, b.right + 4.0f * d.s, scan_y, col, 1.2f * d.s, beam_alpha * 0.90f);
    }

    // 扫描完成瞬间的极轻锁合确认外框（200ms 快速消散，绝不闪烁晃眼）
    const float npc_flash = scan_age >= 0.38f ? (scan_age - 0.38f) : 99.0f;
    const float flash_age = is_veh_charging ? 99.0f : std::min(npc_flash, veh_ready_age);
    if (flash_age >= 0.0f && flash_age < 0.20f) {
        const float fa = (1.0f - flash_age / 0.20f) * 0.42f;
        d.set_color(col, fa);
        d.rt->DrawRectangle(D2D1::RectF(snap(b.left), snap(b.top), snap(b.right), snap(b.bottom)), d.brush, 1.0f * d.s);
    }

    // 稳态锁定极简中点咬合微刻
    if (!is_veh_charging && scan_age > 0.14f) {
        const float mid_y = (b.top + b.bottom) * 0.5f;
        const float tick_a = clamp_f((scan_age - 0.14f) / 0.12f, 0.0f, 1.0f) * 0.78f;
        d.crisp_line(b.left - 3.0f * d.s, mid_y, b.left + 1.0f * d.s, mid_y, col, 1.15f * d.s, tick_a);
        d.crisp_line(b.right - 1.0f * d.s, mid_y, b.right + 3.0f * d.s, mid_y, col, 1.15f * d.s, tick_a);
    }
}

// 3. 所有实体目标绘制（支柱二四级 ESP 线框 × 支柱一目标扫描分析单目标聚焦与光学扫描动效）
void draw_entities(DrawCtx& d, const RenderFrame& f, const Palette& pal) noexcept {
    const bool scan_on = (f.layer_flags & kLayerTargetScan) != 0;
    const bool cones_on = f.npc_esp_mode != kEspFilterOff && (f.layer_flags & kLayerCones) != 0;
    const float w = static_cast<float>(f.width);
    const float h = static_cast<float>(f.height);
    const std::uint32_t count = std::min(f.target_count, max_targets);

    const float max_r = std::hypot(w, h) * 0.62f;
    const float sonar_r = f.sonar_time >= 0.0f ? (f.sonar_time / 1.45f) * max_r : 0.0f;
    const float scx = w * 0.5f, scy = h * 0.52f;

    if (cones_on) {
        for (std::uint32_t i = 0; i < count; ++i) {
            if (f.targets[i].extra_flags & kExtraActiveOnly) continue;
            draw_vision_cone(d, f.targets[i], w, h, pal);
        }
    }

    const float lock_alpha_scale = 0.45f + 0.55f * ease_out_cubic(f.focus_scan_age / 0.14f);

    for (std::uint32_t i = 0; i < count; ++i) {
        const auto& t = f.targets[i];
        if ((t.flags & kFlagOnScreen) == 0) continue;

        const TargetBox b = compute_target_box(t, w, h);
        const float d_center = std::hypot(b.cx - scx, b.cy - scy);
        const bool sonar_pinged = f.sonar_time >= 0.0f && d_center <= sonar_r && f.sonar_time < 3.8f;
        const float ping_age = sonar_pinged
            ? std::max(0.0f, f.sonar_time - (d_center / std::max(1.0f, max_r)) * 1.45f)
            : 99.0f;

        const bool is_focused = scan_on && (t.is_focused != 0);
        const std::uint8_t pmode = passive_display_mode(t, f, sonar_pinged);
        if (pmode == 0 && !is_focused) continue;

        const bool is_veh_threat = (t.kind == kKindVehicle) && ((t.extra_flags & kExtraVehThreat) != 0);
        const auto col = is_veh_threat ? pal.guard : kind_color(t.kind, pal);
        const bool is_police_subj = (t.extra_flags & kExtraPoliceSubject) != 0;
        const TargetBox ab = is_focused ? converged_box(b, f.focus_scan_age, d.s) : b;

        // 倒地/尸体 × 标记（受独立开关控制；被目标扫描分析聚焦时呈现紧凑收束扫描框）
        if (t.kind == kKindCorpse) {
            const float r = (is_focused ? 7.0f : 5.0f) * d.s;
            const float a = is_focused ? (0.96f * lock_alpha_scale) : (sonar_pinged ? 0.85f : 0.65f);
            if (is_focused) {
                const float pad_c = (1.0f - ease_out_cubic(f.focus_scan_age / 0.16f)) * 10.0f * d.s;
                const float cw = (16.0f + pad_c) * d.s;
                const float ch = (14.0f + pad_c * 0.85f) * d.s;
                const TargetBox cb{b.cx, b.cy, b.cx - cw, b.cx + cw, b.cy - ch, b.cy + ch, cw * 2.0f, ch * 2.0f};
                draw_corner_brackets(d, cb, col, 1.45f * d.s, 0.28f, a);
                draw_target_scan_overlay(d, cb, col, f.focus_scan_age, false, 0.0f, 99.0f);
            }
            d.crisp_line(b.cx - r, b.cy - r, b.cx + r, b.cy + r, col, (is_focused ? 2.0f : 1.4f) * d.s, a);
            d.crisp_line(b.cx + r, b.cy - r, b.cx - r, b.cy + r, col, (is_focused ? 2.0f : 1.4f) * d.s, a);
            if (is_focused || sonar_pinged) {
                const auto label = utf8_to_wide(t.detail, sizeof(t.detail));
                d.crisp_text(label, d.fonts.ui_center_small.Get(),
                             D2D1::RectF(b.cx - 72.0f * d.s, b.cy - 26.0f * d.s, b.cx + 72.0f * d.s, b.cy - 10.0f * d.s),
                             col, a);
            }
            continue;
        }

        // NPC 平民微点模式（未锁定且未声呐展开时仅绘锐利圆微点）
        if (t.kind == kKindCivilian && pmode == 1 && !is_focused) {
            const float dx = snapi(b.cx), dy = snapi(b.top - 5.0f * d.s);
            d.set_color(rgba(0, 0, 0, 0.86f));
            d.rt->FillEllipse(D2D1::Ellipse({dx, dy}, 3.6f * d.s, 3.6f * d.s), d.brush);
            d.set_color(col, 0.90f);
            d.rt->DrawEllipse(D2D1::Ellipse({dx, dy}, 2.4f * d.s, 2.4f * d.s), d.brush, 1.3f * d.s);
            continue;
        }

        // 载具绘制（四级被动筛选：关 / 仅威胁 / 平民微菱点 / 全框 + 目标扫描分析聚焦扫描动画）
        if (t.kind == kKindVehicle) {
            const bool charging = is_focused && t.veh_charging != 0;
            const bool fully_locked = is_focused && !charging;
            // 载具线框 = 平民微点 且非威胁车且未锁定时：绘极简青色菱形微点
            if (pmode == 1 && !charging && !fully_locked) {
                const float dx = snapi(b.cx), dy = snapi(b.top - 4.0f * d.s);
                const float dr = 3.2f * d.s;
                d.crisp_line(dx, dy - dr, dx + dr, dy, col, 1.3f * d.s, 0.88f);
                d.crisp_line(dx + dr, dy, dx, dy + dr, col, 1.3f * d.s, 0.88f);
                d.crisp_line(dx, dy + dr, dx - dr, dy, col, 1.3f * d.s, 0.88f);
                d.crisp_line(dx - dr, dy, dx, dy - dr, col, 1.3f * d.s, 0.88f);
                continue;
            }
            if (pmode != 2 && !charging && !fully_locked) continue;

            const TargetBox& db = is_focused ? ab : b;
            const float lw = (fully_locked ? 2.0f : (charging ? 1.65f : (is_veh_threat ? 1.55f : 1.25f))) * d.s;
            const float ba = fully_locked ? (1.0f * lock_alpha_scale) : (charging ? (0.92f * lock_alpha_scale) : (is_veh_threat ? 0.88f : 0.74f));
            draw_corner_brackets(d, db, col, lw, 0.22f, ba);
            if (is_focused) {
                draw_target_scan_overlay(d, db, col, f.focus_scan_age, charging, f.veh_dwell_frac, f.veh_ready_age);
            }
            if (charging) {
                char scan_txt[48]{};
                std::snprintf(scan_txt, sizeof(scan_txt), "SCANNING · %d%%",
                              static_cast<int>(clamp_f(f.veh_dwell_frac, 0.0f, 1.0f) * 100.0f + 0.5f));
                d.crisp_text(utf8_to_wide(scan_txt, sizeof(scan_txt)), d.fonts.mono_small.Get(),
                             D2D1::RectF(db.left, db.top - 18.0f * d.s, db.left + 160.0f * d.s, db.top - 4.0f * d.s),
                             col, 0.96f);
                d.set_color(rgba(0, 0, 0, 0.70f));
                d.rt->FillRectangle(D2D1::RectF(db.left, db.top - 4.0f * d.s, db.right, db.top - 1.5f * d.s), d.brush);
                d.set_color(col, 0.98f);
                d.rt->FillRectangle(D2D1::RectF(db.left, db.top - 4.0f * d.s,
                                                db.left + db.w * clamp_f(f.veh_dwell_frac, 0.0f, 1.0f), db.top - 1.5f * d.s),
                                    d.brush);
            } else {
                const auto tag = utf8_to_wide(t.detail, sizeof(t.detail));
                d.crisp_text(tag, d.fonts.ui_small.Get(),
                             D2D1::RectF(db.left, db.top - 18.0f * d.s, db.left + 190.0f * d.s, db.top - 2.0f * d.s),
                             col, fully_locked ? 1.0f : 0.84f);
            }
        } else {
            // 人物单位（敌对/武装/执法/平民全部模式/目标扫描分析单目标聚焦）
            const TargetBox& db = is_focused ? ab : b;
            const float lw = (is_focused ? 2.1f : (t.kind == kKindHostile ? 1.65f : 1.35f)) * d.s;
            const float a = is_focused ? (1.0f * lock_alpha_scale) : (t.kind == kKindCivilian ? 0.68f : 0.90f);
            draw_corner_brackets(d, db, col, lw, f.theme == kThemeStealth ? 0.18f : 0.24f, a);
            if (is_focused) {
                draw_target_scan_overlay(d, db, col, f.focus_scan_age, false, 0.0f, 99.0f);
            }

            const auto label = utf8_to_wide(t.detail, sizeof(t.detail));
            const auto label_col = is_police_subj ? rgba(255, 138, 155) : col;
            d.crisp_text(label, d.fonts.ui_center_small.Get(),
                         D2D1::RectF(db.cx - 88.0f * d.s, db.top - 18.0f * d.s, db.cx + 88.0f * d.s, db.top - 2.0f * d.s),
                         label_col, a);

            // 左侧竖向极细血条（城市设施不绘血条）
            if (!is_city_facility_kind(t.kind) && (t.kind != kKindCivilian || is_focused) && t.hp_pct <= 100) {
                const float hp_frac = static_cast<float>(t.hp_pct) / 100.0f;
                const float bx = db.left - 5.0f * d.s;
                d.crisp_line(bx, db.top, bx, db.bottom, rgba(255, 255, 255, 0.22f), 2.0f * d.s, 0.72f * a);
                d.crisp_line(bx, db.bottom - db.h * hp_frac, bx, db.bottom,
                             hp_frac < 0.35f ? pal.hostile : col, 2.0f * d.s, 0.96f * a);
            }
        }

        // 声呐扫过瞬间的菱形脉冲回波
        if (ping_age >= 0.0f && ping_age < 0.85f) {
            const float pf = ping_age / 0.85f;
            const float pr = (10.0f + pf * 28.0f) * d.s;
            const float pa = (1.0f - pf) * 0.92f;
            d.crisp_line(b.cx, b.cy - pr, b.cx + pr, b.cy, pal.sonar, 1.5f * d.s, pa, false);
            d.crisp_line(b.cx + pr, b.cy, b.cx, b.cy + pr, pal.sonar, 1.5f * d.s, pa, false);
            d.crisp_line(b.cx, b.cy + pr, b.cx - pr, b.cy, pal.sonar, 1.5f * d.s, pa, false);
            d.crisp_line(b.cx - pr, b.cy, b.cx, b.cy - pr, pal.sonar, 1.5f * d.s, pa, false);
        }
    }
}

// 4. 240Hz 动画中心准星（支持关闭 / 仅主动扫描 / 常驻显示；主动义眼扫描期间平滑展开轻量化光学刻度环）
inline float compute_reticle_alpha(const RenderFrame& f) noexcept {
    if (f.reticle_style == kReticleOff) return 0.0f;
    if (f.arsenal.reticle_mode == kReticleModeAlways) return 1.0f;
    if (f.arsenal.reticle_mode == kReticleModeActiveOnly) {
        return clamp_f(f.arsenal.scanner_anim, 0.0f, 1.0f);
    }
    return 0.0f;
}

void draw_animated_reticle(DrawCtx& d, const RenderFrame& f, const Palette& pal) noexcept {
    const float ax = static_cast<float>(f.width) * 0.5f;
    const float ay = static_cast<float>(f.height) * 0.5f;
    const bool veh_charging = (f.layer_flags & kLayerTargetScan) != 0 && f.veh_dwell_charging != 0 && f.veh_dwell_frac > 0.01f;
    const float ret_alpha = compute_reticle_alpha(f);

    if (ret_alpha <= 0.01f) {
        if (veh_charging) {
            d.draw_arc(ax, ay, 14.0f * d.s, -kPi * 0.5f, kPi * 2.0f * clamp_f(f.veh_dwell_frac, 0.0f, 1.0f),
                       pal.vehicle, 1.6f * d.s, 0.96f);
        }
        return;
    }

    const float sa = clamp_f(f.arsenal.scanner_anim, 0.0f, 1.0f);
    const float lock = clamp_f(f.reticle_lock_anim, 0.0f, 1.0f);
    const bool has_tgt = (f.layer_flags & kLayerTargetScan) != 0 &&
                         f.focus_index >= 0 && static_cast<std::uint32_t>(f.focus_index) < f.target_count;
    const D2D1_COLOR_F col = has_tgt ? kind_color(f.targets[f.focus_index].kind, pal)
                                     : (sa > 0.15f ? pal.cyber : pal.accent);
    const D2D1_COLOR_F scan_col = has_tgt ? col : pal.cyber;
    const float dist = has_tgt ? f.targets[f.focus_index].dist : 0.0f;
    const float entry_scale = (f.arsenal.reticle_mode == kReticleModeActiveOnly)
        ? (1.0f + (1.0f - sa) * 0.24f)
        : 1.0f;
    const float es = d.s * entry_scale;

    if (veh_charging) {
        const float dwell_r = (f.reticle_style == kReticleBrackets ? 23.0f : 15.0f) * es;
        d.draw_arc(ax, ay, dwell_r, -kPi * 0.5f, kPi * 2.0f * clamp_f(f.veh_dwell_frac, 0.0f, 1.0f),
                   pal.vehicle, 1.55f * d.s, 0.96f);
    }

    // 中心基准微点
    d.set_color(rgba(0, 0, 0, 0.85f), ret_alpha);
    d.rt->FillEllipse(D2D1::Ellipse({ax, ay}, 2.3f * es, 2.3f * es), d.brush);
    d.set_color(col, 0.96f * ret_alpha);
    d.rt->FillEllipse(D2D1::Ellipse({ax, ay}, 1.3f * es, 1.3f * es), d.brush);

    if (f.reticle_style == kReticleBrackets) {
        // 战术动态括号：保持紧凑原尺寸
        const float r = (18.0f - lock * 7.0f) * es;
        const float l = (5.0f + lock * 2.0f) * es;
        const float lw = (1.35f + lock * 0.45f) * d.s;
        d.crisp_line(ax - r, ay - r, ax - r + l, ay - r, col, lw, 0.92f * ret_alpha);
        d.crisp_line(ax - r, ay - r, ax - r, ay - r + l, col, lw, 0.92f * ret_alpha);
        d.crisp_line(ax + r, ay - r, ax + r - l, ay - r, col, lw, 0.92f * ret_alpha);
        d.crisp_line(ax + r, ay - r, ax + r, ay - r + l, col, lw, 0.92f * ret_alpha);
        d.crisp_line(ax - r, ay + r, ax - r + l, ay + r, col, lw, 0.92f * ret_alpha);
        d.crisp_line(ax - r, ay + r, ax - r, ay + r - l, col, lw, 0.92f * ret_alpha);
        d.crisp_line(ax + r, ay + r, ax + r - l, ay + r, col, lw, 0.92f * ret_alpha);
        d.crisp_line(ax + r, ay + r, ax + r, ay + r - l, col, lw, 0.92f * ret_alpha);

        // 主动扫描轻量化外圈 4 段斜向微弧与四向校准短刻
        if (sa > 0.02f) {
            const float scan_r = ((26.5f - lock * 4.5f) + (1.0f - sa) * 6.0f) * es;
            const float rot = f.anim_time_sec * (has_tgt ? 0.45f : 0.18f);
            for (int i = 0; i < 4; ++i) {
                const float a0 = rot + static_cast<float>(i) * (kPi * 0.5f) + 0.42f;
                d.draw_arc(ax, ay, scan_r, a0, 0.72f, scan_col, 1.05f * d.s, 0.52f * sa, false);
            }
            const float tk = scan_r + 2.5f * es;
            const float tlen = 3.2f * es;
            d.crisp_line(ax - tk - tlen, ay, ax - tk, ay, scan_col, 1.0f * d.s, 0.62f * sa, false);
            d.crisp_line(ax + tk, ay, ax + tk + tlen, ay, scan_col, 1.0f * d.s, 0.62f * sa, false);
            d.crisp_line(ax, ay - tk - tlen, ax, ay - tk, scan_col, 1.0f * d.s, 0.62f * sa, false);
            d.crisp_line(ax, ay + tk, ax, ay + tk + tlen, scan_col, 1.0f * d.s, 0.62f * sa, false);
        }

        if (has_tgt && lock > 0.15f) {
            char rb[24]{};
            std::snprintf(rb, sizeof(rb), "%.1fm", dist);
            d.crisp_text(utf8_to_wide(rb, sizeof(rb)), d.fonts.mono_small.Get(),
                         D2D1::RectF(ax + r + 7.0f * d.s, ay - 8.0f * d.s, ax + r + 82.0f * d.s, ay + 8.0f * d.s),
                         col, lock * ret_alpha);
        }
    } else if (f.reticle_style == kReticleKiroshi) {
        // Kiroshi 光学环：内圈三弧保持紧凑比例
        const float r = (10.0f - lock * 2.5f) * es;
        const float rot = f.anim_time_sec * (has_tgt ? 1.8f : 0.55f);
        for (int i = 0; i < 3; ++i) {
            const float a0 = rot + static_cast<float>(i) * (kPi * 2.0f / 3.0f) + 0.18f;
            d.draw_arc(ax, ay, r, a0, 0.74f + lock * 0.32f, col, 1.2f * d.s, 0.92f * ret_alpha);
        }
        const float tick = r + 2.5f * es;
        d.crisp_line(ax - tick - 3.0f * es, ay, ax - tick, ay, col, 1.15f * d.s, 0.85f * ret_alpha);
        d.crisp_line(ax + tick, ay, ax + tick + 3.0f * es, ay, col, 1.15f * d.s, 0.85f * ret_alpha);

        // 主动扫描轻量化外圈反向刻度环 + 对称光圈微弧
        if (sa > 0.02f) {
            const float outer_r = ((18.0f - lock * 2.8f) + (1.0f - sa) * 5.0f) * es;
            const float crot = -f.anim_time_sec * (has_tgt ? 0.85f : 0.32f);
            d.draw_arc(ax, ay, outer_r, crot - 0.32f, 0.64f, scan_col, 1.05f * d.s, 0.60f * sa, false);
            d.draw_arc(ax, ay, outer_r, crot + kPi - 0.32f, 0.64f, scan_col, 1.05f * d.s, 0.60f * sa, false);
            for (int i = 0; i < 12; ++i) {
                const float a = crot * 0.5f + static_cast<float>(i) * (kPi / 6.0f);
                const float len = ((i % 3 == 0) ? 3.0f : 1.7f) * es;
                const float r0 = outer_r + 1.4f * es;
                const float r1 = r0 + len;
                d.crisp_line(ax + std::cos(a) * r0, ay + std::sin(a) * r0,
                             ax + std::cos(a) * r1, ay + std::sin(a) * r1,
                             scan_col, 0.95f * d.s, (i % 3 == 0 ? 0.58f : 0.30f) * sa, false);
            }
        }

        if (has_tgt && lock > 0.15f) {
            char rb[32]{};
            std::snprintf(rb, sizeof(rb), "LOCK %.1fm", dist);
            const float tx = ax + (sa > 0.2f ? 23.0f * es : (tick + 6.0f * d.s));
            d.crisp_text(utf8_to_wide(rb, sizeof(rb)), d.fonts.mono_small.Get(),
                         D2D1::RectF(tx, ay - 8.0f * d.s, tx + 96.0f * d.s, ay + 8.0f * d.s),
                         col, lock * ret_alpha);
        }
    } else if (f.reticle_style == kReticleTerminator) {
        // 终结者十字镜：保持紧凑比例
        const float gap = (3.5f - lock * 1.0f) * es;
        const float len = (6.0f + lock * 1.5f) * es;
        d.crisp_line(ax - gap - len, ay, ax - gap, ay, col, 1.2f * d.s, 0.92f * ret_alpha);
        d.crisp_line(ax + gap, ay, ax + gap + len, ay, col, 1.2f * d.s, 0.92f * ret_alpha);
        d.crisp_line(ax, ay - gap - len, ax, ay - gap, col, 1.2f * d.s, 0.92f * ret_alpha);
        d.crisp_line(ax, ay + gap, ax, ay + gap + len, col, 1.2f * d.s, 0.92f * ret_alpha);
        d.crisp_line(ax - 1.8f * es, ay + 6.5f * es, ax + 1.8f * es, ay + 6.5f * es, col, 0.95f * d.s, 0.65f * ret_alpha);

        // 主动扫描轻量化左右极细纵置测距标尺轨 + 3 级俯仰短刻
        if (sa > 0.02f) {
            const float rx = ((20.0f - lock * 3.0f) + (1.0f - sa) * 5.0f) * es;
            const float ry = (13.5f - lock * 2.0f) * es;
            const float ear = 3.2f * es;
            d.crisp_line(ax - rx, ay - ry, ax - rx, ay + ry, scan_col, 1.0f * d.s, 0.56f * sa, false);
            d.crisp_line(ax - rx, ay - ry, ax - rx + ear, ay - ry, scan_col, 1.0f * d.s, 0.62f * sa, false);
            d.crisp_line(ax - rx, ay + ry, ax - rx + ear, ay + ry, scan_col, 1.0f * d.s, 0.62f * sa, false);
            d.crisp_line(ax + rx, ay - ry, ax + rx, ay + ry, scan_col, 1.0f * d.s, 0.56f * sa, false);
            d.crisp_line(ax + rx, ay - ry, ax + rx - ear, ay - ry, scan_col, 1.0f * d.s, 0.62f * sa, false);
            d.crisp_line(ax + rx, ay + ry, ax + rx - ear, ay + ry, scan_col, 1.0f * d.s, 0.62f * sa, false);
            const float tick_w = 2.6f * es;
            const float dys[3]{-6.0f * es, 0.0f, 6.0f * es};
            for (float dy : dys) {
                d.crisp_line(ax - rx - tick_w, ay + dy, ax - rx, ay + dy, scan_col, 0.9f * d.s, 0.48f * sa, false);
                d.crisp_line(ax + rx, ay + dy, ax + rx + tick_w, ay + dy, scan_col, 0.9f * d.s, 0.48f * sa, false);
            }
        }

        if (has_tgt && f.targets[f.focus_index].kind == kKindHostile) {
            const float pulse = 0.6f + 0.4f * std::sin(f.anim_time_sec * 8.0f);
            const float lbl_bot = ay - (sa > 0.2f ? 17.0f * es : (gap + len + 2.0f * d.s));
            d.crisp_text(L"HOSTILE LOCK", d.fonts.mono_center.Get(),
                         D2D1::RectF(ax - 56.0f * d.s, lbl_bot - 15.0f * d.s, ax + 56.0f * d.s, lbl_bot),
                         col, pulse * ret_alpha);
        }
    }
}

// 5. 6 格深度目标档案分析卡（NPC / 载具通用，纯游戏内沉浸信息）
D2D1_RECT_F compute_focus_card_rect(const RenderFrame& f, float s) noexcept {
    const float w = static_cast<float>(f.width);
    const float h = static_cast<float>(f.height);
    const float core_x = f.safe_left;
    const float core_w = f.safe_width > 100.0f ? f.safe_width : w;
    const float card_w = 336.0f * s;
    const float card_h = (f.focus.kind == kKindVehicle ? 168.0f : 186.0f) * s;
    const float cockpit_res = (f.cockpit.anim > 0.05f ? 112.0f : 36.0f) * s;

    float cx = core_x + core_w - card_w - 20.0f * s;
    float cy = h - card_h - cockpit_res;
    if (f.anchor_mode == kAnchorReticle) {
        cx = w * 0.5f + 30.0f * s;
        cy = h * 0.5f + 22.0f * s;
    } else if (f.anchor_mode == kAnchorTarget) {
        const float tx = f.focus_screen_x * w;
        const float ttop = f.focus_screen_top * h;
        const float tbot = f.focus_screen_bottom * h;
        const float bh = std::max(18.0f * s, tbot - ttop);
        const float ratio = f.focus.kind == kKindVehicle ? 0.95f : 0.30f;
        const float half_w = clamp_f(bh * ratio, 12.0f * s, w * 0.22f);
        const float right_x = tx + half_w + 18.0f * s;
        const float left_x = tx - half_w - card_w - 18.0f * s;
        if (right_x + card_w <= core_x + core_w - 10.0f * s) cx = right_x;
        else if (left_x >= core_x + 10.0f * s) cx = left_x;
        else cx = core_x + core_w - card_w - 16.0f * s;
        cy = ttop - 4.0f * s;
    }

    cx = clamp_f(cx, core_x + 10.0f * s, core_x + core_w - card_w - 10.0f * s);
    cy = clamp_f(cy, 38.0f * s, h - card_h - cockpit_res);
    return D2D1::RectF(cx, cy, cx + card_w, cy + card_h);
}

void draw_focus_card(DrawCtx& d, const RenderFrame& f, const Palette& pal) noexcept {
    if ((f.layer_flags & kLayerTargetScan) == 0 || f.has_focus == 0 || f.focus_anim <= 0.01f) {
        return;
    }
    const float anim = clamp_f(f.focus_anim, 0.0f, 1.0f);
    const D2D1_RECT_F r = compute_focus_card_rect(f, d.s);
    const float cx = r.left, cy = r.top, cw = r.right - r.left, ch = r.bottom - r.top;
    const auto col = kind_color(f.focus.kind, pal);

    // 阶段 3：目标旁展开时沿折线路径实时描画延伸至信息卡锚点
    if (f.anchor_mode == kAnchorTarget) {
        const float w = static_cast<float>(f.width);
        const float h = static_cast<float>(f.height);
        const float tx = f.focus_screen_x * w;
        const float ttop = f.focus_screen_top * h;
        const float tbot = f.focus_screen_bottom * h;
        const float bh = std::max(18.0f * d.s, tbot - ttop);
        const float ratio = f.focus.kind == kKindVehicle ? 0.95f : 0.30f;
        const float half_w = clamp_f(bh * ratio, 12.0f * d.s, w * 0.22f);
        const bool card_right = cx > tx;
        const float from_x = card_right ? (tx + half_w) : (tx - half_w);
        const float from_y = clamp_f(cy + 18.0f * d.s, ttop + 6.0f * d.s, tbot - 6.0f * d.s);
        const float to_x = card_right ? cx : (cx + cw);
        const float to_y = cy + 18.0f * d.s;
        const float mid_x = (from_x + to_x) * 0.5f;
        const float trace = ease_out_cubic(clamp_f(anim * 1.45f, 0.0f, 1.0f));
        const float seg1 = clamp_f(trace * 2.0f, 0.0f, 1.0f);
        const float seg2 = clamp_f((trace - 0.5f) * 2.0f, 0.0f, 1.0f);
        const float p1x = from_x + (mid_x - from_x) * seg1;
        const float p1y = from_y + (to_y - from_y) * seg1;
        d.crisp_line(from_x, from_y, p1x, p1y, col, 1.2f * d.s, anim * 0.88f);
        if (seg2 > 0.01f) {
            d.crisp_line(mid_x, to_y, mid_x + (to_x - mid_x) * seg2, to_y, col, 1.2f * d.s, anim * 0.88f);
        }
        d.set_color(col, anim * 0.95f);
        d.rt->FillEllipse(D2D1::Ellipse({from_x, from_y}, 2.2f * d.s, 2.2f * d.s), d.brush);
    }

    const D2D1_RECT_F clip_r{cx - 2.0f, cy - 2.0f, cx + (cw + 4.0f) * (0.20f + 0.80f * anim), cy + ch + 4.0f};
    d.rt->PushAxisAlignedClip(clip_r, D2D1_ANTIALIAS_MODE_ALIASED);

    d.draw_chamfer_panel(cx, cy, cw, ch, 8.0f * d.s, pal.card_bg, pal.card_border, anim);
    d.set_color(col, anim);
    d.rt->FillRectangle(D2D1::RectF(cx, cy + 8.0f * d.s, cx + 3.0f * d.s, cy + ch), d.brush);
    d.rt->FillRectangle(D2D1::RectF(cx + 8.0f * d.s, cy, cx + 54.0f * d.s, cy + 2.0f * d.s), d.brush);

    // 标题 + 右上角威胁/车型胶囊
    d.crisp_text(utf8_to_wide(f.focus.title, sizeof(f.focus.title)), d.fonts.ui_title.Get(),
                 D2D1::RectF(cx + 12.0f * d.s, cy + 6.0f * d.s, cx + cw - 80.0f * d.s, cy + 25.0f * d.s),
                 rgba(255, 255, 255), anim);
    const auto badge_w = utf8_to_wide(f.focus.badge, sizeof(f.focus.badge));
    const bool wanted_badge = f.focus.is_police_subject != 0;
    const auto badge_col = wanted_badge ? rgba(255, 108, 128) : col;
    const float bw = std::max(56.0f * d.s, d.measure_width(badge_w, d.fonts.mono_center.Get(), 110.0f * d.s) + 12.0f * d.s);
    const D2D1_RECT_F br{cx + cw - bw - 10.0f * d.s, cy + 8.0f * d.s, cx + cw - 10.0f * d.s, cy + 23.0f * d.s};
    d.set_color(wanted_badge ? rgba(255, 59, 92, 0.24f) : rgba(255, 255, 255, 0.08f), anim);
    d.rt->FillRectangle(br, d.brush);
    d.set_color(badge_col, anim);
    d.rt->DrawRectangle(br, d.brush, 1.0f);
    d.crisp_text(badge_w, d.fonts.mono_center.Get(), br, badge_col, anim);

    // 副标题状态行
    d.crisp_text(utf8_to_wide(f.focus.subtitle, sizeof(f.focus.subtitle)), d.fonts.ui_small.Get(),
                 D2D1::RectF(cx + 12.0f * d.s, cy + 26.0f * d.s, cx + cw - 12.0f * d.s, cy + 43.0f * d.s),
                 rgba(206, 222, 238), anim);

    d.set_color(rgba(255, 255, 255, 0.11f), anim);
    d.rt->FillRectangle(D2D1::RectF(cx + 12.0f * d.s, cy + 45.0f * d.s, cx + cw - 12.0f * d.s, cy + 46.0f * d.s), d.brush);

    // 2×3 结构化游戏世界属性网格（v3.4 加宽至 336px，双列间距 162px 充分容纳完整势力/武器/车型名称）
    const float row_step = (f.focus.kind == kKindVehicle ? 24.0f : 26.0f) * d.s;
    for (int idx = 0; idx < 6; ++idx) {
        const float tx = cx + 12.0f * d.s + static_cast<float>(idx % 2) * 162.0f * d.s;
        const float ty = cy + 51.0f * d.s + static_cast<float>(idx / 2) * row_step;
        d.crisp_text(utf8_to_wide(f.focus.cell_labels[idx], sizeof(f.focus.cell_labels[idx])), d.fonts.ui_tiny.Get(),
                     D2D1::RectF(tx, ty, tx + 154.0f * d.s, ty + 11.0f * d.s), rgba(138, 154, 174), anim, false);
        d.crisp_text(utf8_to_wide(f.focus.cell_values[idx], sizeof(f.focus.cell_values[idx])), d.fonts.ui_med.Get(),
                     D2D1::RectF(tx, ty + 10.0f * d.s, tx + 156.0f * d.s, ty + 24.0f * d.s),
                     tone_color(f.focus.cell_tones[idx], pal), anim);
    }

    // 战术研判条
    const float adv_y = cy + (f.focus.kind == kKindVehicle ? 127.0f : 134.0f) * d.s;
    const float adv_h = 20.0f * d.s;
    d.set_color(rgba(255, 255, 255, 0.055f), anim);
    d.rt->FillRectangle(D2D1::RectF(cx + 10.0f * d.s, adv_y, cx + cw - 10.0f * d.s, adv_y + adv_h), d.brush);
    d.set_color(col, anim);
    d.rt->FillRectangle(D2D1::RectF(cx + 10.0f * d.s, adv_y, cx + 12.5f * d.s, adv_y + adv_h), d.brush);
    d.crisp_text(utf8_to_wide(f.focus.tactic_text, sizeof(f.focus.tactic_text)), d.fonts.ui_small.Get(),
                 D2D1::RectF(cx + 17.0f * d.s, adv_y, cx + cw - 12.0f * d.s, adv_y + adv_h),
                 rgba(232, 241, 252), anim);

    // 紧凑底栏
    const float foot_y = adv_y + adv_h + 4.0f * d.s;
    d.crisp_text(utf8_to_wide(f.focus.tech_footer, sizeof(f.focus.tech_footer)), d.fonts.mono_tiny.Get(),
                 D2D1::RectF(cx + 12.0f * d.s, foot_y, cx + cw - 10.0f * d.s, foot_y + 14.0f * d.s),
                 rgba(112, 130, 152), anim, false);

    d.rt->PopAxisAlignedClip();
}

// 6. 上车自动浮现的赛博朋克 2077 科幻驾驶仪表盘
D2D1_RECT_F compute_cockpit_rect(const RenderFrame& f, float s) noexcept {
    const float w = static_cast<float>(f.width);
    const float h = static_cast<float>(f.height);
    const float core_x = f.safe_left;
    const float core_w = f.safe_width > 100.0f ? f.safe_width : w;
    const float panel_w = std::min(core_w - 36.0f * s, 620.0f * s);
    const float mid_x = core_x + core_w * 0.5f;
    const float slide_y = (1.0f - clamp_f(f.cockpit.anim, 0.0f, 1.0f)) * 42.0f * s;
    const float top = h - 98.0f * s + slide_y;
    return D2D1::RectF(mid_x - panel_w * 0.5f, top, mid_x + panel_w * 0.5f, top + 86.0f * s);
}

void draw_cyber_cockpit(DrawCtx& d, const RenderFrame& f, const Palette& pal) noexcept {
    if ((f.layer_flags & kLayerCockpit) == 0 || f.cockpit.anim <= 0.01f) return;
    const float a = clamp_f(f.cockpit.anim, 0.0f, 1.0f);
    const D2D1_RECT_F r = compute_cockpit_rect(f, d.s);
    const float lx = r.left, rx = r.right, top = r.top, pw = rx - lx, mid_x = (lx + rx) * 0.5f;

    // 赛博朋克非对称切角主翼底板
    ComPtr<ID2D1PathGeometry> geo;
    ComPtr<ID2D1GeometrySink> sink;
    if (SUCCEEDED(d.factory->CreatePathGeometry(&geo)) && SUCCEEDED(geo->Open(&sink))) {
        sink->BeginFigure({lx + 26.0f * d.s, top + 10.0f * d.s}, D2D1_FIGURE_BEGIN_FILLED);
        sink->AddLine({rx - 26.0f * d.s, top + 10.0f * d.s});
        sink->AddLine({rx, top + 30.0f * d.s});
        sink->AddLine({rx - 14.0f * d.s, top + 82.0f * d.s});
        sink->AddLine({lx + 14.0f * d.s, top + 82.0f * d.s});
        sink->AddLine({lx, top + 30.0f * d.s});
        sink->EndFigure(D2D1_FIGURE_END_CLOSED);
        sink->Close();
        d.set_color(rgba(10, 14, 21, 0.86f), a);
        d.rt->FillGeometry(geo.Get(), d.brush);
        d.set_color(pal.cockpit_accent, a * 0.46f);
        d.rt->DrawGeometry(geo.Get(), d.brush, 1.2f * d.s);
    }

    d.crisp_line(lx + 26.0f * d.s, top + 10.0f * d.s, lx + 94.0f * d.s, top + 10.0f * d.s, pal.cockpit_accent, 2.2f * d.s, a);
    d.crisp_line(rx - 94.0f * d.s, top + 10.0f * d.s, rx - 26.0f * d.s, top + 10.0f * d.s, pal.cockpit_accent, 2.2f * d.s, a);
    d.crisp_line(mid_x - 74.0f * d.s, top + 4.0f * d.s, mid_x + 74.0f * d.s, top + 4.0f * d.s, pal.cockpit_accent, 1.2f * d.s, a * 0.65f);

    // 左翼：真实车型档案 + 车身完整度
    d.crisp_text(L"DRIVE LINK // OPTIC SYNC", d.fonts.mono_small.Get(),
                 D2D1::RectF(lx + 22.0f * d.s, top + 14.0f * d.s, mid_x - 75.0f * d.s, top + 28.0f * d.s),
                 pal.cockpit_accent, a * 0.92f);
    d.crisp_text(utf8_to_wide(f.cockpit.veh_title, sizeof(f.cockpit.veh_title)), d.fonts.ui_title.Get(),
                 D2D1::RectF(lx + 22.0f * d.s, top + 28.0f * d.s, mid_x - 75.0f * d.s, top + 47.0f * d.s),
                 rgba(255, 255, 255), a);
    d.crisp_text(utf8_to_wide(f.cockpit.veh_sub, sizeof(f.cockpit.veh_sub)), d.fonts.mono_small.Get(),
                 D2D1::RectF(lx + 22.0f * d.s, top + 46.0f * d.s, mid_x - 75.0f * d.s, top + 60.0f * d.s),
                 rgba(155, 176, 199), a);

    const int hull = f.cockpit.hull_pct <= 100 ? static_cast<int>(f.cockpit.hull_pct) : 100;
    char hull_buf[24]{};
    std::snprintf(hull_buf, sizeof(hull_buf), "HULL %d%%", hull);
    const auto hull_col = hull < 40 ? pal.cockpit_warn : rgba(94, 240, 168);
    d.crisp_text(utf8_to_wide(hull_buf, sizeof(hull_buf)), d.fonts.mono_small.Get(),
                 D2D1::RectF(lx + 22.0f * d.s, top + 61.0f * d.s, lx + 82.0f * d.s, top + 76.0f * d.s),
                 hull_col, a);
    d.set_color(rgba(255, 255, 255, 0.14f), a);
    d.rt->FillRectangle(D2D1::RectF(lx + 84.0f * d.s, top + 67.0f * d.s, lx + 162.0f * d.s, top + 71.0f * d.s), d.brush);
    d.set_color(hull_col, a);
    d.rt->FillRectangle(D2D1::RectF(lx + 84.0f * d.s, top + 67.0f * d.s,
                                    lx + 84.0f * d.s + 78.0f * d.s * (static_cast<float>(hull) / 100.0f), top + 71.0f * d.s),
                        d.brush);

    // 中央：超大等宽数字时速 + 档位 + 28 格能量槽
    const int kmh = static_cast<int>(std::lround(f.cockpit.speed_kmh));
    char spd_buf[16]{};
    std::snprintf(spd_buf, sizeof(spd_buf), "%03d", clamp_val(kmh, 0, 999));
    d.crisp_text(utf8_to_wide(spd_buf, sizeof(spd_buf)), d.fonts.mono_huge_center.Get(),
                 D2D1::RectF(mid_x - 68.0f * d.s, top + 14.0f * d.s, mid_x + 48.0f * d.s, top + 56.0f * d.s),
                 kmh > 195 ? pal.cockpit_warn : rgba(255, 255, 255), a);
    d.crisp_text(L"KM/H", d.fonts.mono_small.Get(),
                 D2D1::RectF(mid_x + 42.0f * d.s, top + 24.0f * d.s, mid_x + 92.0f * d.s, top + 38.0f * d.s),
                 pal.cockpit_accent, a);
    char gear_buf[8]{};
    if (f.cockpit.gear == 0) std::snprintf(gear_buf, sizeof(gear_buf), "GN");
    else std::snprintf(gear_buf, sizeof(gear_buf), "G%u", f.cockpit.gear);
    d.crisp_text(utf8_to_wide(gear_buf, sizeof(gear_buf)), d.fonts.mono_bold.Get(),
                 D2D1::RectF(mid_x + 42.0f * d.s, top + 39.0f * d.s, mid_x + 92.0f * d.s, top + 54.0f * d.s),
                 pal.guard, a);

    constexpr int kSegs = 28;
    const float bar_w = std::min(240.0f * d.s, pw * 0.42f);
    const float bar_x = mid_x - bar_w * 0.5f;
    const float bar_y = top + 60.0f * d.s;
    const float gap = 2.2f * d.s;
    const float seg_w = (bar_w - gap * (kSegs - 1)) / static_cast<float>(kSegs);
    const int lit = static_cast<int>(std::lround(clamp_f(f.cockpit.speed_kmh / 240.0f, 0.0f, 1.0f) * kSegs));
    for (int i = 0; i < kSegs; ++i) {
        const float sx = bar_x + static_cast<float>(i) * (seg_w + gap);
        const bool is_red = i >= kSegs - 6;
        d.set_color(i < lit ? (is_red ? pal.cockpit_warn : pal.cockpit_accent) : rgba(255, 255, 255, 0.12f), a);
        d.rt->FillRectangle(D2D1::RectF(sx, bar_y, sx + seg_w, bar_y + (is_red ? 9.0f : 7.0f) * d.s), d.brush);
    }

    // 右翼：纵向 G 值 + 海拔坡度 + 周边警力
    const char* kmode = f.cockpit.g_force > 0.15f ? "KINETIC // ACCEL"
        : (f.cockpit.g_force < -0.15f ? "KINETIC // BRAKE" : "KINETIC // CRUISE");
    d.crisp_text(utf8_to_wide(kmode, 32), d.fonts.mono_right.Get(),
                 D2D1::RectF(mid_x + 75.0f * d.s, top + 14.0f * d.s, rx - 22.0f * d.s, top + 28.0f * d.s),
                 pal.cockpit_accent, a * 0.92f);
    char gbuf[24]{};
    std::snprintf(gbuf, sizeof(gbuf), "%+.2fG", f.cockpit.g_force);
    d.crisp_text(utf8_to_wide(gbuf, sizeof(gbuf)), d.fonts.mono_right.Get(),
                 D2D1::RectF(mid_x + 75.0f * d.s, top + 29.0f * d.s, rx - 22.0f * d.s, top + 47.0f * d.s),
                 std::abs(f.cockpit.g_force) > 0.6f ? pal.cockpit_warn : rgba(255, 255, 255), a);
    char alt_buf[48]{};
    std::snprintf(alt_buf, sizeof(alt_buf), "ALT %+.1fm · SLOPE %+.1f%%", f.cockpit.altitude_m, f.cockpit.slope_pct);
    d.crisp_text(utf8_to_wide(alt_buf, sizeof(alt_buf)), d.fonts.mono_right.Get(),
                 D2D1::RectF(mid_x + 75.0f * d.s, top + 47.0f * d.s, rx - 22.0f * d.s, top + 60.0f * d.s),
                 rgba(155, 176, 199), a);
    char law_buf[48]{};
    std::snprintf(law_buf, sizeof(law_buf), "HDG %03d° · NEAR LAW %02u",
                  static_cast<int>(std::lround(f.cockpit.heading_deg)) % 360, f.cockpit.near_law_count);
    d.crisp_text(utf8_to_wide(law_buf, sizeof(law_buf)), d.fonts.mono_right.Get(),
                 D2D1::RectF(mid_x + 75.0f * d.s, top + 61.0f * d.s, rx - 22.0f * d.s, top + 76.0f * d.s),
                 rgba(124, 201, 255), a);
}

// ============================================================================
// v3.4 原版双频红蓝爆闪警灯采样（完整复刻 overlay_police_v262.rs:56-135）
// ============================================================================

struct PoliceLampSample {
    float red;
    float blue;
    float shift;
};

inline PoliceLampSample sample_police_lamp(float time_sec) noexcept {
    constexpr int kCycle = 1360;
    const int phase = static_cast<int>(std::fmod(std::max(0.0f, time_sec * 1000.0f), static_cast<float>(kCycle)));
    const int side = phase % (kCycle / 2);
    auto pulse = [side](int start) noexcept -> float {
        if (side < start) return 0.0f;
        const int e = side - start;
        if (e <= 23) return static_cast<float>(e) / 24.0f;
        if (e <= 66) return 1.0f;
        if (e <= 91) return static_cast<float>(92 - e) / 26.0f;
        return 0.0f;
    };
    const float level = std::max(pulse(28), pulse(150));
    if (level <= 0.001f) return {0.0f, 0.0f, 0.0f};
    const float shift = static_cast<float>(((side * 29) / 260) - 12);
    if (phase < kCycle / 2) return {level, 0.0f, shift};
    return {0.0f, level, -shift};
}

void draw_radial_glow(DrawCtx& d, float cx, float cy, float rx, float ry, D2D1_COLOR_F col, float peak_a) noexcept {
    if (peak_a <= 0.005f || rx < 2.0f || ry < 2.0f) return;
    D2D1_GRADIENT_STOP stops[3]{
        {0.0f, with_alpha(col, peak_a * d.alpha)},
        {0.45f, with_alpha(col, peak_a * 0.42f * d.alpha)},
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

void draw_police_lightbar(DrawCtx& d, float rx, float ry, float panel_w, const PoliceLampSample& lamp) noexcept {
    const float bar_y = ry + 2.0f * d.s;
    const float bar_h = 10.0f * d.s;
    const float inset = 9.0f * d.s;
    const float gap = 5.0f * d.s;
    const float lens_w = (panel_w - inset * 2.0f - gap) * 0.5f;
    const float lx = rx + inset;
    const float bx = lx + lens_w + gap;

    // 1. 爆闪时向灯罩上方与四周溢出的真实红/蓝氛围光晕
    if (lamp.red > 0.02f) {
        const float cx = lx + lens_w * 0.5f + lamp.shift * 0.85f * d.s;
        draw_radial_glow(d, cx, bar_y + bar_h * 0.5f, lens_w * 0.82f, 28.0f * d.s, rgba(255, 62, 98), 0.56f * lamp.red);
    }
    if (lamp.blue > 0.02f) {
        const float cx = bx + lens_w * 0.5f + lamp.shift * 0.85f * d.s;
        draw_radial_glow(d, cx, bar_y + bar_h * 0.5f, lens_w * 0.82f, 28.0f * d.s, rgba(64, 174, 255), 0.60f * lamp.blue);
    }

    // 2. 暗色光学灯壳基座
    d.set_color(rgba(6, 13, 28, 0.98f));
    d.rt->FillRectangle(D2D1::RectF(rx + inset - 2.0f * d.s, bar_y, rx + panel_w - inset + 2.0f * d.s, bar_y + bar_h), d.brush);

    // 3. 左右双腔棱镜透镜 + 暗色散光竖纹 + 游走白热爆闪核心
    struct LensDef {
        float x;
        float level;
        D2D1_COLOR_F base;
        D2D1_COLOR_F beam;
    };
    const LensDef lenses[2]{
        {lx, lamp.red, rgba(132, 26, 48, 0.95f), rgba(255, 68, 102)},
        {bx, lamp.blue, rgba(22, 76, 148, 0.95f), rgba(58, 166, 255)},
    };
    for (int i = 0; i < 2; ++i) {
        const auto& l = lenses[i];
        d.set_color(l.base);
        d.rt->FillRectangle(D2D1::RectF(l.x, bar_y + 1.0f * d.s, l.x + lens_w, bar_y + bar_h - 1.0f * d.s), d.brush);
        // 棱镜竖纹
        d.set_color(rgba(18, 24, 42, 0.58f));
        for (float rib = l.x + 8.0f * d.s; rib < l.x + lens_w - 2.0f * d.s; rib += 9.0f * d.s) {
            d.rt->FillRectangle(D2D1::RectF(rib, bar_y + 1.0f * d.s, rib + 2.0f * d.s, bar_y + bar_h - 1.0f * d.s), d.brush);
        }
        // 顶部细微玻璃反光条
        d.set_color(rgba(255, 255, 255, 0.16f));
        d.rt->FillRectangle(D2D1::RectF(l.x + 1.0f * d.s, bar_y + 2.0f * d.s, l.x + lens_w - 1.0f * d.s, bar_y + 3.2f * d.s), d.brush);

        if (l.level > 0.01f) {
            const float core_x = l.x + lens_w * 0.5f + lamp.shift * 1.1f * d.s;
            D2D1_GRADIENT_STOP gstops[5]{
                {0.0f, with_alpha(l.beam, 0.0f)},
                {0.28f, with_alpha(l.beam, 0.85f * l.level * d.alpha)},
                {0.50f, rgba(255, 255, 255, 0.98f * l.level * d.alpha)},
                {0.72f, with_alpha(l.beam, 0.85f * l.level * d.alpha)},
                {1.0f, with_alpha(l.beam, 0.0f)},
            };
            ComPtr<ID2D1GradientStopCollection> sc;
            ComPtr<ID2D1LinearGradientBrush> lb;
            if (SUCCEEDED(d.rt->CreateGradientStopCollection(gstops, 5, &sc)) &&
                SUCCEEDED(d.rt->CreateLinearGradientBrush(
                    D2D1::LinearGradientBrushProperties({core_x - lens_w * 0.52f, bar_y}, {core_x + lens_w * 0.52f, bar_y}),
                    sc.Get(), &lb))) {
                d.rt->FillRectangle(D2D1::RectF(l.x, bar_y + 1.0f * d.s, l.x + lens_w, bar_y + bar_h - 1.0f * d.s), lb.Get());
            }
        }
    }
}

// ============================================================================
// 主角个人系统（NEURAL OS）专属几何矢量图标 + VCPD 金蓝执法警徽仪式绘制
// ============================================================================

inline int bus_of_protocol_bit(int bit) noexcept {
    if ((bit >= 0 && bit < 10) || bit == 41 || (bit >= 49 && bit <= 54) || bit == 56) return 0; // BIO
    if ((bit >= 10 && bit < 19) || (bit >= 46 && bit <= 48)) return 1;                          // ARM
    if ((bit >= 19 && bit < 24) || bit == 39) return 2;                                         // LAW
    if ((bit >= 24 && bit < 33) || bit == 42 || bit == 43 || bit == 45 || bit == 55) return 3;  // VEH
    return 4;                                                                                   // TIM
}

inline D2D1_COLOR_F protocol_color(int bit) noexcept {
    static const int kRgb[57][3] = {
        // BIO (0..9)
        {75, 240, 168}, {75, 240, 168}, {88, 232, 176}, {75, 240, 168}, {94, 240, 180},
        {77, 232, 164}, {94, 232, 200}, {75, 240, 168}, {86, 232, 184}, {94, 240, 168},
        // ARM (10..18)
        {255, 110, 90}, {255, 125, 102}, {255, 138, 92}, {255, 66, 90}, {255, 92, 114},
        {255, 142, 60}, {255, 66, 90}, {255, 100, 116}, {255, 156, 130},
        // LAW (19..23)
        {77, 184, 255}, {92, 194, 255}, {130, 158, 255}, {163, 140, 255}, {77, 184, 255},
        // VEH (24..32)
        {66, 227, 255}, {255, 190, 59}, {76, 232, 255}, {110, 238, 255}, {66, 227, 255},
        {88, 216, 255}, {66, 227, 255}, {199, 125, 255}, {110, 231, 255},
        // TIM (33..38)
        {255, 210, 90}, {255, 223, 120}, {255, 198, 74}, {255, 210, 90}, {255, 224, 130}, {183, 140, 255},
        // v5 Phase 1 (39..44): OpenCarry, OpenAllDoors, SprintIndoors, ArGps, X3Gps, CityHack
        {92, 224, 255}, {76, 232, 188}, {94, 240, 168}, {66, 227, 255}, {110, 238, 255}, {204, 118, 255},
        // v5 Phase 2-4 (45..56): AutoStrip, DualWield, DriveByAny, PerfectAim, DiveShoot, HostageShield,
        //                        Prone, DirMove, Highfall, RagdollDemand, MagGrapple, Superman
        {76, 232, 255}, {255, 118, 86}, {255, 92, 114}, {255, 190, 61},
        {66, 227, 255}, {255, 190, 61}, {94, 240, 168}, {88, 232, 196},
        {130, 214, 255}, {255, 164, 88}, {94, 240, 168}, {255, 66, 90},
    };
    const int i = clamp_val(bit, 0, 56);
    return rgba(kRgb[i][0], kRgb[i][1], kRgb[i][2]);
}

void draw_polygon(DrawCtx& d, const D2D1_POINT_2F* pts, int n, D2D1_COLOR_F col,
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

// 绘制清晰几何矢量图标（用于 5 维神经总线、无字全息印记、右翼轻日志与觉醒核心）
void draw_protocol_icon(DrawCtx& d, std::uint8_t icon_id, float cx, float cy, float r,
                        D2D1_COLOR_F col, float a_mult) noexcept {
    if (icon_id >= 45 && icon_id <= 57) {
        draw_v5_protocol_icon_ext(d, icon_id, cx, cy, r, col, a_mult);
        return;
    }
    const float lw = std::max(1.05f, r * 0.165f);
    switch (icon_id) {
        case 0: // 绝对生物力场：护盾 + 生命十字
        case 72: {
            const D2D1_POINT_2F pts[6]{
                {cx, cy - r * 0.94f}, {cx + r * 0.80f, cy - r * 0.54f}, {cx + r * 0.66f, cy + r * 0.28f},
                {cx, cy + r * 0.94f}, {cx - r * 0.66f, cy + r * 0.28f}, {cx - r * 0.80f, cy - r * 0.54f},
            };
            draw_polygon(d, pts, 6, col, lw, 0.18f * a_mult, a_mult);
            d.set_color(col, a_mult);
            d.rt->DrawLine({cx, cy - r * 0.40f}, {cx, cy + r * 0.40f}, d.brush, lw);
            d.rt->DrawLine({cx - r * 0.38f, cy}, {cx + r * 0.38f, cy}, d.brush, lw);
            break;
        }
        case 1: case 2: case 3: case 4: case 5: case 6: case 7: case 8: {
            // 生物力场子协议：脉冲心电 / 护盾弧 / 锚点
            if (icon_id == 7) { // 极速再生：心电折线
                d.set_color(col, a_mult);
                d.rt->DrawLine({cx - r * 0.90f, cy + r * 0.08f}, {cx - r * 0.42f, cy + r * 0.08f}, d.brush, lw);
                d.rt->DrawLine({cx - r * 0.42f, cy + r * 0.08f}, {cx - r * 0.18f, cy - r * 0.66f}, d.brush, lw);
                d.rt->DrawLine({cx - r * 0.18f, cy - r * 0.66f}, {cx + r * 0.14f, cy + r * 0.66f}, d.brush, lw);
                d.rt->DrawLine({cx + r * 0.14f, cy + r * 0.66f}, {cx + r * 0.38f, cy - r * 0.14f}, d.brush, lw);
                d.rt->DrawLine({cx + r * 0.38f, cy - r * 0.14f}, {cx + r * 0.90f, cy - r * 0.14f}, d.brush, lw);
            } else {
                d.draw_arc(cx, cy, r * 0.80f, -kPi * 0.78f, kPi * 1.56f, col, lw, a_mult, false);
                d.set_color(col, a_mult);
                d.rt->FillEllipse(D2D1::Ellipse({cx, cy}, r * 0.24f, r * 0.24f), d.brush);
            }
            break;
        }
        case 9: case 41: { // 肾上腺素循环 / 室内冲刺解限：闪电
            const D2D1_POINT_2F pts[6]{
                {cx + r * 0.16f, cy - r * 0.92f}, {cx - r * 0.56f, cy + r * 0.06f}, {cx + r * 0.04f, cy + r * 0.06f},
                {cx - r * 0.16f, cy + r * 0.92f}, {cx + r * 0.56f, cy - r * 0.08f}, {cx - r * 0.04f, cy - r * 0.08f},
            };
            draw_polygon(d, pts, 6, col, lw, 0.24f * a_mult, a_mult);
            break;
        }
        case 10: case 11: case 15: case 18: { // 弹药/武装：双弹头 + 无限环
            const D2D1_POINT_2F b1[5]{
                {cx - r * 0.56f, cy - r * 0.16f}, {cx - r * 0.56f, cy - r * 0.64f}, {cx - r * 0.38f, cy - r * 0.94f},
                {cx - r * 0.20f, cy - r * 0.64f}, {cx - r * 0.20f, cy - r * 0.16f},
            };
            const D2D1_POINT_2F b2[5]{
                {cx + r * 0.20f, cy - r * 0.16f}, {cx + r * 0.20f, cy - r * 0.64f}, {cx + r * 0.38f, cy - r * 0.94f},
                {cx + r * 0.56f, cy - r * 0.64f}, {cx + r * 0.56f, cy - r * 0.16f},
            };
            draw_polygon(d, b1, 5, col, lw, 0.22f * a_mult, a_mult);
            draw_polygon(d, b2, 5, col, lw, 0.14f * a_mult, a_mult);
            d.set_color(col, a_mult);
            d.rt->DrawEllipse(D2D1::Ellipse({cx - r * 0.32f, cy + r * 0.46f}, r * 0.32f, r * 0.22f), d.brush, lw);
            d.rt->DrawEllipse(D2D1::Ellipse({cx + r * 0.32f, cy + r * 0.46f}, r * 0.32f, r * 0.22f), d.brush, lw);
            break;
        }
        case 12: { // 神经超频：光学鹰眼
            const D2D1_POINT_2F eye[4]{
                {cx - r * 0.92f, cy}, {cx, cy - r * 0.56f}, {cx + r * 0.92f, cy}, {cx, cy + r * 0.56f},
            };
            draw_polygon(d, eye, 4, col, lw, 0.16f * a_mult, a_mult);
            d.set_color(col, a_mult);
            d.rt->DrawEllipse(D2D1::Ellipse({cx, cy}, r * 0.30f, r * 0.30f), d.brush, lw);
            d.rt->FillEllipse(D2D1::Ellipse({cx, cy}, r * 0.12f, r * 0.12f), d.brush);
            break;
        }
        case 13: case 14: case 17: { // 弱点必杀 / 三倍伤害：致命菱形准星
            const D2D1_POINT_2F dm[4]{
                {cx, cy - r * 0.78f}, {cx + r * 0.78f, cy}, {cx, cy + r * 0.78f}, {cx - r * 0.78f, cy},
            };
            draw_polygon(d, dm, 4, col, lw, 0.16f * a_mult, a_mult);
            d.set_color(col, a_mult);
            d.rt->DrawLine({cx - r * 0.96f, cy}, {cx - r * 0.38f, cy}, d.brush, lw);
            d.rt->DrawLine({cx + r * 0.38f, cy}, {cx + r * 0.96f, cy}, d.brush, lw);
            d.rt->DrawLine({cx, cy - r * 0.96f}, {cx, cy - r * 0.38f}, d.brush, lw);
            d.rt->DrawLine({cx, cy + r * 0.38f}, {cx, cy + r * 0.96f}, d.brush, lw);
            break;
        }
        case 16: { // 高爆弹头：8 角星芒
            D2D1_POINT_2F pts[16]{};
            for (int i = 0; i < 16; ++i) {
                const float ang = static_cast<float>(i) * (kPi / 8.0f);
                const float rad = (i % 2 == 0) ? r * 0.90f : r * 0.38f;
                pts[i] = {cx + std::cos(ang) * rad, cy + std::sin(ang) * rad};
            }
            draw_polygon(d, pts, 16, col, lw, 0.24f * a_mult, a_mult);
            break;
        }
        case 19: case 20: case 23: case 39: { // VCPD 司法权限 / 合法持枪豁免：六角警盾 + 星芯
            const D2D1_POINT_2F pts[6]{
                {cx, cy - r * 0.92f}, {cx + r * 0.76f, cy - r * 0.44f}, {cx + r * 0.62f, cy + r * 0.44f},
                {cx, cy + r * 0.92f}, {cx - r * 0.62f, cy + r * 0.44f}, {cx - r * 0.76f, cy - r * 0.44f},
            };
            draw_polygon(d, pts, 6, col, lw, 0.22f * a_mult, a_mult);
            d.set_color(rgba(255, 223, 120), a_mult);
            d.rt->FillEllipse(D2D1::Ellipse({cx, cy}, r * 0.25f, r * 0.25f), d.brush);
            break;
        }
        case 21: case 22: { // 认知滤网 / 光学迷彩：隐匿波纹眼
            d.set_color(col, a_mult);
            d.rt->DrawEllipse(D2D1::Ellipse({cx, cy}, r * 0.72f, r * 0.44f), d.brush, lw);
            d.rt->DrawLine({cx - r * 0.74f, cy + r * 0.68f}, {cx + r * 0.74f, cy - r * 0.68f}, d.brush, lw);
            break;
        }
        case 24: case 26: case 27: case 28: case 29: case 30: { // 座驾矩阵：装甲弧 + 超跑剪影
            d.draw_arc(cx, cy + r * 0.08f, r * 0.88f, kPi * 1.15f, kPi * 0.70f, col, lw, a_mult, false);
            const D2D1_POINT_2F car[7]{
                {cx - r * 0.80f, cy + r * 0.46f}, {cx - r * 0.68f, cy + r * 0.08f}, {cx - r * 0.34f, cy - r * 0.16f},
                {cx + r * 0.26f, cy - r * 0.16f}, {cx + r * 0.64f, cy + r * 0.08f}, {cx + r * 0.82f, cy + r * 0.22f},
                {cx + r * 0.80f, cy + r * 0.46f},
            };
            draw_polygon(d, car, 7, col, lw, 0.20f * a_mult, a_mult);
            d.set_color(col, a_mult);
            d.rt->FillEllipse(D2D1::Ellipse({cx - r * 0.42f, cy + r * 0.50f}, r * 0.18f, r * 0.18f), d.brush);
            d.rt->FillEllipse(D2D1::Ellipse({cx + r * 0.44f, cy + r * 0.50f}, r * 0.18f, r * 0.18f), d.brush);
            break;
        }
        case 25: case 42: case 43: { // 无限推进 / AR 路面导航 / x3GPS：双箭尾焰
            d.set_color(col, a_mult);
            d.rt->DrawLine({cx - r * 0.74f, cy - r * 0.52f}, {cx - r * 0.12f, cy}, d.brush, lw);
            d.rt->DrawLine({cx - r * 0.12f, cy}, {cx - r * 0.74f, cy + r * 0.52f}, d.brush, lw);
            d.rt->DrawLine({cx - r * 0.12f, cy - r * 0.64f}, {cx + r * 0.56f, cy}, d.brush, lw);
            d.rt->DrawLine({cx + r * 0.56f, cy}, {cx - r * 0.12f, cy + r * 0.64f}, d.brush, lw);
            break;
        }
        case 31: case 32: case 71: case 79: { // 相位穿透 / 空间跃迁 / 飞行 / 酒店快传：矢量升力翼箭
            const D2D1_POINT_2F wing[6]{
                {cx, cy - r * 0.86f}, {cx + r * 0.88f, cy + r * 0.08f}, {cx + r * 0.30f, cy + r * 0.02f},
                {cx, cy + r * 0.80f}, {cx - r * 0.30f, cy + r * 0.02f}, {cx - r * 0.88f, cy + r * 0.08f},
            };
            draw_polygon(d, wing, 6, col, lw, 0.20f * a_mult, a_mult);
            break;
        }
        case 33: case 34: case 35: case 36: case 37: case 38: { // 时空锚点：时钟指针环
            d.set_color(col, 0.16f * a_mult);
            d.rt->FillEllipse(D2D1::Ellipse({cx, cy}, r * 0.80f, r * 0.80f), d.brush);
            d.set_color(col, a_mult);
            d.rt->DrawEllipse(D2D1::Ellipse({cx, cy}, r * 0.80f, r * 0.80f), d.brush, lw);
            d.rt->DrawLine({cx, cy - r * 0.46f}, {cx, cy}, d.brush, lw);
            d.rt->DrawLine({cx, cy}, {cx + r * 0.36f, cy + r * 0.24f}, d.brush, lw);
            break;
        }
        case 40: { // 全图自动开门与解锁室内：解锁门框 + 开放隙
            d.set_color(col, 0.16f * a_mult);
            d.rt->FillRectangle(D2D1::RectF(cx - r * 0.56f, cy - r * 0.74f, cx + r * 0.56f, cy + r * 0.78f), d.brush);
            d.set_color(col, a_mult);
            d.rt->DrawRectangle(D2D1::RectF(cx - r * 0.56f, cy - r * 0.74f, cx + r * 0.56f, cy + r * 0.78f), d.brush, lw);
            d.rt->DrawLine({cx - r * 0.14f, cy}, {cx + r * 0.34f, cy}, d.brush, lw);
            d.rt->FillEllipse(D2D1::Ellipse({cx + r * 0.30f, cy}, r * 0.14f, r * 0.14f), d.brush);
            break;
        }
        case 73: { // 光学声呐波纹
            d.set_color(col, a_mult);
            d.rt->DrawEllipse(D2D1::Ellipse({cx, cy}, r * 0.86f, r * 0.86f), d.brush, lw);
            d.rt->DrawEllipse(D2D1::Ellipse({cx, cy}, r * 0.48f, r * 0.48f), d.brush, lw * 0.85f);
            d.rt->FillEllipse(D2D1::Ellipse({cx, cy}, r * 0.18f, r * 0.18f), d.brush);
            break;
        }
        case 74: { // F2 分子外观重构：交错分子轨道 + 发光核心
            d.set_color(col, a_mult);
            d.rt->DrawEllipse(D2D1::Ellipse({cx, cy}, r * 0.90f, r * 0.42f), d.brush, lw);
            d.rt->DrawEllipse(D2D1::Ellipse({cx, cy}, r * 0.42f, r * 0.90f), d.brush, lw);
            d.rt->FillEllipse(D2D1::Ellipse({cx, cy}, r * 0.24f, r * 0.24f), d.brush);
            d.set_color(rgba(255, 255, 255), 0.92f * a_mult);
            d.rt->FillEllipse(D2D1::Ellipse({cx + r * 0.84f, cy}, r * 0.12f, r * 0.12f), d.brush);
            d.rt->FillEllipse(D2D1::Ellipse({cx, cy - r * 0.84f}, r * 0.12f, r * 0.12f), d.brush);
            break;
        }
        case 75: { // 黑墙协议越界：猩红裂隙菱门
            const D2D1_POINT_2F dm[4]{
                {cx, cy - r * 0.90f}, {cx + r * 0.84f, cy}, {cx, cy + r * 0.90f}, {cx - r * 0.84f, cy},
            };
            draw_polygon(d, dm, 4, col, lw, 0.24f * a_mult, a_mult);
            d.set_color(rgba(255, 210, 220), 0.95f * a_mult);
            d.rt->DrawLine({cx - r * 0.48f, cy + r * 0.42f}, {cx - r * 0.08f, cy - r * 0.04f}, d.brush, lw);
            d.rt->DrawLine({cx - r * 0.08f, cy - r * 0.04f}, {cx + r * 0.12f, cy + r * 0.12f}, d.brush, lw);
            d.rt->DrawLine({cx + r * 0.12f, cy + r * 0.12f}, {cx + r * 0.50f, cy - r * 0.44f}, d.brush, lw);
            break;
        }
        case 44: case 76: { // Quickhack / 城市设施黑客：接入芯片 + 无线脉冲引脚
            d.set_color(col, 0.18f * a_mult);
            d.rt->FillRectangle(D2D1::RectF(cx - r * 0.48f, cy - r * 0.48f, cx + r * 0.48f, cy + r * 0.48f), d.brush);
            d.set_color(col, a_mult);
            d.rt->DrawRectangle(D2D1::RectF(cx - r * 0.48f, cy - r * 0.48f, cx + r * 0.48f, cy + r * 0.48f), d.brush, lw);
            d.rt->FillEllipse(D2D1::Ellipse({cx, cy}, r * 0.18f, r * 0.18f), d.brush);
            for (int k = -1; k <= 1; k += 2) {
                const float o = static_cast<float>(k) * r * 0.24f;
                d.rt->DrawLine({cx + o, cy - r * 0.86f}, {cx + o, cy - r * 0.50f}, d.brush, lw * 0.85f);
                d.rt->DrawLine({cx + o, cy + r * 0.50f}, {cx + o, cy + r * 0.86f}, d.brush, lw * 0.85f);
                d.rt->DrawLine({cx - r * 0.86f, cy + o}, {cx - r * 0.50f, cy + o}, d.brush, lw * 0.85f);
                d.rt->DrawLine({cx + r * 0.50f, cy + o}, {cx + r * 0.86f, cy + o}, d.brush, lw * 0.85f);
            }
            break;
        }
        case 77: { // Smart-Link 智能自瞄：精密菱形弹道准星
            const D2D1_POINT_2F dm[4]{
                {cx, cy - r * 0.82f}, {cx + r * 0.82f, cy}, {cx, cy + r * 0.82f}, {cx - r * 0.82f, cy},
            };
            draw_polygon(d, dm, 4, col, lw, 0.14f * a_mult, a_mult);
            d.set_color(col, a_mult);
            d.rt->DrawLine({cx - r * 0.96f, cy}, {cx - r * 0.44f, cy}, d.brush, lw);
            d.rt->DrawLine({cx + r * 0.44f, cy}, {cx + r * 0.96f, cy}, d.brush, lw);
            d.rt->FillEllipse(D2D1::Ellipse({cx, cy}, r * 0.20f, r * 0.20f), d.brush);
            break;
        }
        case 78: { // 空手接白刃：金色防御弧 + 偏转刃芒
            d.draw_arc(cx, cy, r * 0.82f, -kPi * 0.85f, kPi * 0.70f, col, lw * 1.15f, a_mult, false);
            d.set_color(rgba(255, 240, 180), a_mult);
            d.rt->DrawLine({cx - r * 0.54f, cy + r * 0.52f}, {cx + r * 0.54f, cy - r * 0.52f}, d.brush, lw);
            d.rt->DrawLine({cx + r * 0.10f, cy - r * 0.56f}, {cx + r * 0.56f, cy - r * 0.54f}, d.brush, lw);
            d.rt->DrawLine({cx + r * 0.56f, cy - r * 0.54f}, {cx + r * 0.52f, cy - r * 0.08f}, d.brush, lw);
            break;
        }
        case 80: { // 告警三角
            const D2D1_POINT_2F tri[3]{{cx, cy - r * 0.85f}, {cx + r * 0.82f, cy + r * 0.72f}, {cx - r * 0.82f, cy + r * 0.72f}};
            draw_polygon(d, tri, 3, col, lw, 0.20f * a_mult, a_mult);
            d.set_color(col, a_mult);
            d.rt->DrawLine({cx, cy - r * 0.34f}, {cx, cy + r * 0.20f}, d.brush, lw);
            d.rt->FillEllipse(D2D1::Ellipse({cx, cy + r * 0.44f}, r * 0.11f, r * 0.11f), d.brush);
            break;
        }
        default: { // 通用神经系统菱形核心
            const D2D1_POINT_2F dm[4]{
                {cx, cy - r * 0.78f}, {cx + r * 0.78f, cy}, {cx, cy + r * 0.78f}, {cx - r * 0.78f, cy},
            };
            draw_polygon(d, dm, 4, col, lw, 0.20f * a_mult, a_mult);
            d.set_color(col, a_mult);
            d.rt->FillEllipse(D2D1::Ellipse({cx, cy}, r * 0.18f, r * 0.18f), d.brush);
            break;
        }
    }
}

// 仪式感全息主徽章绘制（顶部居中协议觉醒横幅左侧专属：VCPD 金蓝双层执法警徽 + 反向旋转加密环 + 扩散冲击波）
void draw_hero_crest(DrawCtx& d, float cx, float cy, std::uint8_t icon_id, D2D1_COLOR_F col,
                     float age, bool revoked, float crest_scale, float a_mult) noexcept {
    const float sc = d.s * crest_scale;

    // 1. 激活瞬间扩散的全息冲击波环 (0..0.72s)
    if (age < 0.72f) {
        const float p = clamp_f(age / 0.72f, 0.0f, 1.0f);
        const float shock_r = (14.0f + ease_out_cubic(p) * 34.0f) * d.s;
        d.set_color(col, (1.0f - p) * 0.85f * a_mult);
        d.rt->DrawEllipse(D2D1::Ellipse({cx, cy}, shock_r, shock_r), d.brush, (1.6f * (1.0f - p) + 0.4f) * d.s);
    }

    // 2. 背光柔和辐射光晕 + 徽章后方暗色遮罩底盘（完全遮挡右侧丝带左缘接缝）
    draw_radial_glow(d, cx, cy, 29.0f * sc, 29.0f * sc, col, (revoked ? 0.22f : 0.44f) * a_mult);
    d.set_color(rgba(7, 13, 22, 0.90f), a_mult);
    d.rt->FillEllipse(D2D1::Ellipse({cx, cy}, 18.8f * sc, 18.8f * sc), d.brush);

    // 3. 双层反向旋转加密协议光环
    const float rot1 = age * (revoked ? -0.60f : 1.15f);
    const float rot2 = -age * (revoked ? -0.90f : 1.75f);
    for (int i = 0; i < 6; ++i) {
        const float a0 = rot1 + static_cast<float>(i) * (kPi / 3.0f);
        d.draw_arc(cx, cy, 23.5f * sc, a0, 0.62f, col, 1.25f * sc, 0.72f * a_mult, false);
    }
    const bool is_vcpd = (icon_id == 19 || icon_id == 20 || icon_id == 23);
    const D2D1_COLOR_F inner_ring_col = is_vcpd ? rgba(255, 214, 102) : col;
    for (int i = 0; i < 3; ++i) {
        const float a0 = rot2 + static_cast<float>(i) * (kPi * 2.0f / 3.0f) + 0.15f;
        d.draw_arc(cx, cy, 19.2f * sc, a0, 0.95f, inner_ring_col, 1.05f * sc, (is_vcpd ? 0.78f : 0.50f) * a_mult, false);
    }

    // 4. 专属仪式主徽章核心
    if (is_vcpd) {
        // VCPD 金蓝双层执法警徽（专为「已获得 VCPD 执法豁免权」定制）
        ComPtr<ID2D1PathGeometry> shield;
        ComPtr<ID2D1GeometrySink> sink;
        if (SUCCEEDED(d.factory->CreatePathGeometry(&shield)) && SUCCEEDED(shield->Open(&sink))) {
            sink->BeginFigure({cx, cy - 16.5f * sc}, D2D1_FIGURE_BEGIN_FILLED);
            sink->AddQuadraticBezier({{cx + 6.5f * sc, cy - 13.5f * sc}, {cx + 13.5f * sc, cy - 11.5f * sc}});
            sink->AddLine({cx + 11.8f * sc, cy + 3.2f * sc});
            sink->AddQuadraticBezier({{cx + 9.5f * sc, cy + 11.5f * sc}, {cx, cy + 16.8f * sc}});
            sink->AddQuadraticBezier({{cx - 9.5f * sc, cy + 11.5f * sc}, {cx - 11.8f * sc, cy + 3.2f * sc}});
            sink->AddLine({cx - 13.5f * sc, cy - 11.5f * sc});
            sink->AddQuadraticBezier({{cx - 6.5f * sc, cy - 13.5f * sc}, {cx, cy - 16.5f * sc}});
            sink->EndFigure(D2D1_FIGURE_END_CLOSED);
            sink->Close();

            D2D1_GRADIENT_STOP sstops[3]{
                {0.0f, with_alpha(revoked ? rgba(58, 52, 40) : rgba(24, 80, 154), a_mult * d.alpha)},
                {0.55f, with_alpha(revoked ? rgba(32, 30, 26) : rgba(11, 37, 77), a_mult * d.alpha)},
                {1.0f, with_alpha(revoked ? rgba(42, 36, 27) : rgba(19, 61, 120), a_mult * d.alpha)},
            };
            ComPtr<ID2D1GradientStopCollection> sc_col;
            ComPtr<ID2D1LinearGradientBrush> bg_b;
            if (SUCCEEDED(d.rt->CreateGradientStopCollection(sstops, 3, &sc_col)) &&
                SUCCEEDED(d.rt->CreateLinearGradientBrush(
                    D2D1::LinearGradientBrushProperties({cx, cy - 16.0f * sc}, {cx, cy + 16.0f * sc}),
                    sc_col.Get(), &bg_b))) {
                d.rt->FillGeometry(shield.Get(), bg_b.Get());
            } else {
                d.set_color(rgba(16, 54, 112), a_mult);
                d.rt->FillGeometry(shield.Get(), d.brush);
            }
            // 金色外盾框
            d.set_color(revoked ? rgba(158, 138, 98) : rgba(255, 218, 110), a_mult);
            d.rt->DrawGeometry(shield.Get(), d.brush, 1.75f * sc);
        }

        // 顶部 VCPD 铭文 + 居中五角金星
        d.crisp_text(L"VCPD", d.fonts.mono_micro_center.Get(),
                     D2D1::RectF(cx - 12.0f * sc, cy - 13.5f * sc, cx + 12.0f * sc, cy - 5.5f * sc),
                     revoked ? rgba(186, 168, 130) : rgba(255, 230, 153), a_mult, false);

        D2D1_POINT_2F star[10]{};
        for (int i = 0; i < 10; ++i) {
            const float ang = -kPi * 0.5f + static_cast<float>(i) * (kPi / 5.0f);
            const float rad = (i % 2 == 0 ? 6.6f : 2.9f) * sc;
            star[i] = {cx + std::cos(ang) * rad, cy + 2.2f * sc + std::sin(ang) * rad};
        }
        draw_polygon(d, star, 10, revoked ? rgba(158, 138, 98) : rgba(255, 223, 120), 0.6f * sc, a_mult, 0.0f);
        draw_polygon(d, star, 10, rgba(255, 255, 255), 0.55f * sc, 0.0f, 0.85f * a_mult);
    } else if (icon_id == 74) {
        // F2 分子外观重构专属双环旋转徽章（翠绿/青蓝双椭圆分子轨道 + 发光粒子）
        const D2D1_MATRIX_3X2_F saved = D2D1::Matrix3x2F::Identity();
        d.rt->GetTransform(const_cast<D2D1_MATRIX_3X2_F*>(&saved));
        const float deg1 = age * 78.0f;
        const float deg2 = -age * 62.0f + 60.0f;
        d.rt->SetTransform(D2D1::Matrix3x2F::Rotation(deg1, {cx, cy}) * saved);
        d.set_color(rgba(75, 240, 168), 0.92f * a_mult);
        d.rt->DrawEllipse(D2D1::Ellipse({cx, cy}, 13.5f * sc, 5.8f * sc), d.brush, 1.35f * sc);
        d.rt->FillEllipse(D2D1::Ellipse({cx + 13.5f * sc, cy}, 2.1f * sc, 2.1f * sc), d.brush);
        d.rt->SetTransform(D2D1::Matrix3x2F::Rotation(deg2, {cx, cy}) * saved);
        d.set_color(rgba(66, 227, 255), 0.92f * a_mult);
        d.rt->DrawEllipse(D2D1::Ellipse({cx, cy}, 13.5f * sc, 5.8f * sc), d.brush, 1.35f * sc);
        d.rt->FillEllipse(D2D1::Ellipse({cx - 13.5f * sc, cy}, 2.1f * sc, 2.1f * sc), d.brush);
        d.rt->SetTransform(saved);
        d.set_color(rgba(255, 255, 255), 0.96f * a_mult);
        d.rt->FillEllipse(D2D1::Ellipse({cx, cy}, 3.6f * sc, 3.6f * sc), d.brush);
    } else if (icon_id == 75) {
        // 黑墙协议越界专属猩红八角裂隙徽章（仅顶部横幅，游戏世界内零 2D 叠加）
        D2D1_POINT_2F oct[8]{};
        for (int i = 0; i < 8; ++i) {
            const float ang = kPi / 8.0f + static_cast<float>(i) * (kPi / 4.0f);
            oct[i] = {cx + std::cos(ang) * 14.8f * sc, cy + std::sin(ang) * 14.8f * sc};
        }
        draw_polygon(d, oct, 8, col, 1.55f * sc, 0.24f * a_mult, a_mult);
        draw_protocol_icon(d, 75, cx, cy, 9.6f * sc, rgba(255, 228, 234), 0.98f * a_mult);
    } else if (icon_id == 0 || icon_id == 1 || icon_id == 3) {
        // 六角生物力场核心徽章
        D2D1_POINT_2F hex[6]{};
        for (int i = 0; i < 6; ++i) {
            const float ang = -kPi * 0.5f + static_cast<float>(i) * (kPi / 3.0f);
            hex[i] = {cx + std::cos(ang) * 14.5f * sc, cy + std::sin(ang) * 14.5f * sc};
        }
        draw_polygon(d, hex, 6, col, 1.4f * sc, 0.24f * a_mult, a_mult);
        draw_protocol_icon(d, icon_id, cx, cy, 9.5f * sc, rgba(255, 255, 255), 0.96f * a_mult);
    } else {
        // 其它全部协议与系统动作：深色能量核心圆盘 + 亮描边高精矢量图标
        d.set_color(rgba(7, 13, 22, 0.88f), a_mult);
        d.rt->FillEllipse(D2D1::Ellipse({cx, cy}, 14.5f * sc, 14.5f * sc), d.brush);
        d.set_color(col, 0.88f * a_mult);
        d.rt->DrawEllipse(D2D1::Ellipse({cx, cy}, 14.5f * sc, 14.5f * sc), d.brush, 1.25f * sc);
        draw_protocol_icon(d, icon_id, cx, cy, 9.5f * sc, col, a_mult);
    }
}

// 双翼顶部基准纵坐标：32:9 位于安全区外翼保持 40px；16:9 下移至 168px 避开游戏左上提示与右上通缉/弹药 HUD
inline float wing_top_y(bool is_wide, float s) noexcept {
    return (is_wide ? 40.0f : 168.0f) * s;
}

// 7. 32:9 / 16:9 动态双翼头盔面板（彻底移除两条竖线 + 自适应折叠高度 + 原版红蓝爆闪警灯）
void draw_wings(DrawCtx& d, const RenderFrame& f, const Palette& pal) noexcept {
    if ((f.layer_flags & kLayerWings) == 0) return;
    const float w = static_cast<float>(f.width);
    const float core_x = f.safe_left;
    const float core_w = f.safe_width > 100.0f ? f.safe_width : w;
    const bool is_wide = core_x >= 180.0f * d.s;
    const float panel_w = is_wide ? std::min(256.0f * d.s, core_x - 24.0f * d.s) : 226.0f * d.s;
    const float left_x = is_wide ? (core_x - panel_w - 14.0f * d.s) : 16.0f * d.s;
    const float right_x = is_wide ? (core_x + core_w + 14.0f * d.s) : (w - panel_w - 16.0f * d.s);
    const float top_y = wing_top_y(is_wide, d.s);

    // ===== 左翼：平滑动态战术态势 + 5 项势力计数 + 无威胁自适应折叠 =====
    const D2D1_COLOR_F mode_col = rgba(
        static_cast<int>(clamp_f(f.left_rgb[0], 0.0f, 255.0f)),
        static_cast<int>(clamp_f(f.left_rgb[1], 0.0f, 255.0f)),
        static_cast<int>(clamp_f(f.left_rgb[2], 0.0f, 255.0f)));
    const wchar_t* mode_txt = f.hostile_count > 0
        ? (f.english ? L"COMBAT · ENGAGED" : L"COMBAT · 交火警戒")
        : ((f.gang_count + f.guard_count + f.law_count) > 0
            ? (f.english ? L"STEALTH · RECON" : L"STEALTH · 潜入侦察")
            : (f.english ? L"GHOST · CLEAR" : L"GHOST · 区域静默"));

    const float left_h = clamp_f(f.left_wing_h, 118.0f, 260.0f) * d.s;
    const D2D1_COLOR_F left_border = f.left_sweep > 0.05f
        ? with_alpha(mode_col, 0.35f + 0.55f * clamp_f(f.left_sweep, 0.0f, 1.0f))
        : pal.card_border;
    d.draw_chamfer_panel(left_x, top_y, panel_w, left_h, 8.0f * d.s, pal.wing_bg, left_border);

    // 剪裁内部区域：高度收缩/展开平滑显隐，绝不越界
    d.rt->PushAxisAlignedClip(D2D1::RectF(left_x, top_y, left_x + panel_w, top_y + left_h), D2D1_ANTIALIAS_MODE_ALIASED);

    // 状态切换能量扫光带
    if (f.left_sweep > 0.01f) {
        const float sy = top_y + (1.0f - f.left_sweep) * (left_h + 36.0f * d.s) - 18.0f * d.s;
        D2D1_GRADIENT_STOP sstops[3]{
            {0.0f, with_alpha(mode_col, 0.0f)},
            {0.5f, with_alpha(mode_col, 0.26f * f.left_sweep * d.alpha)},
            {1.0f, with_alpha(mode_col, 0.0f)},
        };
        ComPtr<ID2D1GradientStopCollection> sc;
        ComPtr<ID2D1LinearGradientBrush> lb;
        if (SUCCEEDED(d.rt->CreateGradientStopCollection(sstops, 3, &sc)) &&
            SUCCEEDED(d.rt->CreateLinearGradientBrush(
                D2D1::LinearGradientBrushProperties({left_x, sy - 18.0f * d.s}, {left_x, sy + 18.0f * d.s}),
                sc.Get(), &lb))) {
            d.rt->FillRectangle(D2D1::RectF(left_x, sy - 18.0f * d.s, left_x + panel_w, sy + 18.0f * d.s), lb.Get());
        }
    }

    d.set_color(mode_col);
    d.rt->FillRectangle(D2D1::RectF(left_x, top_y + 8.0f * d.s, left_x + 3.0f * d.s, top_y + left_h), d.brush);
    d.rt->FillRectangle(D2D1::RectF(left_x + 8.0f * d.s, top_y, left_x + 46.0f * d.s, top_y + 2.0f * d.s), d.brush);

    d.crisp_text(f.english ? L"VISOR // TACTICAL" : L"VISOR // 战术态势", d.fonts.mono_small.Get(),
                 D2D1::RectF(left_x + 11.0f * d.s, top_y + 6.0f * d.s, left_x + panel_w - 34.0f * d.s, top_y + 21.0f * d.s),
                 pal.cyber, 0.94f);
    // 右上角 4 柱呼吸动态频谱条
    for (int b = 0; b < 4; ++b) {
        const float amp = 0.28f + 0.72f * (0.5f + 0.5f * std::sin(f.anim_time_sec * (4.2f + static_cast<float>(b) * 1.1f) + static_cast<float>(b) * 1.4f));
        const float bh = (2.0f + amp * 7.0f) * d.s;
        const float bx = left_x + panel_w - (26.0f - static_cast<float>(b) * 4.5f) * d.s;
        d.set_color(mode_col, 0.80f);
        d.rt->FillRectangle(D2D1::RectF(bx, top_y + 18.0f * d.s - bh, bx + 2.5f * d.s, top_y + 18.0f * d.s), d.brush);
    }

    d.crisp_text(mode_txt, d.fonts.ui_bold.Get(),
                 D2D1::RectF(left_x + 11.0f * d.s, top_y + 21.0f * d.s, left_x + panel_w - 10.0f * d.s, top_y + 39.0f * d.s),
                 mode_col);

    // 5 项实时势力/载具计数（敌对 / 帮派 / 安保 / 执法 / 载具）
    const std::uint32_t vals[5]{f.hostile_count, f.gang_count, f.guard_count, f.law_count, f.vehicle_count};
    const wchar_t* lbls_zh[5]{L"敌对", L"帮派", L"安保", L"执法", L"载具"};
    const wchar_t* lbls_en[5]{L"HST", L"GNG", L"SEC", L"LAW", L"VEH"};
    const D2D1_COLOR_F cols[5]{pal.hostile, pal.gang, pal.guard, pal.law, pal.vehicle};
    const float col_w = (panel_w - 20.0f * d.s) / 5.0f;
    for (int i = 0; i < 5; ++i) {
        const float sx = left_x + 10.0f * d.s + static_cast<float>(i) * col_w;
        if (f.left_count_flash[i] > 0.02f) {
            d.set_color(cols[i], 0.22f * clamp_f(f.left_count_flash[i], 0.0f, 1.0f));
            d.rt->FillRectangle(D2D1::RectF(sx + 1.5f * d.s, top_y + 42.0f * d.s, sx + col_w - 1.5f * d.s, top_y + 74.0f * d.s), d.brush);
        }
        char num[8]{};
        std::snprintf(num, sizeof(num), "%02u", std::min(vals[i], 99u));
        d.crisp_text(utf8_to_wide(num, sizeof(num)), d.fonts.mono_big_center.Get(),
                     D2D1::RectF(sx, top_y + 42.0f * d.s, sx + col_w, top_y + 61.0f * d.s),
                     vals[i] > 0 ? cols[i] : rgba(94, 109, 128));
        d.crisp_text(f.english ? lbls_en[i] : lbls_zh[i], d.fonts.ui_center_tiny.Get(),
                     D2D1::RectF(sx, top_y + 61.0f * d.s, sx + col_w, top_y + 75.0f * d.s),
                     rgba(143, 159, 179), 0.92f, false);
    }

    d.set_color(rgba(255, 255, 255, 0.09f));
    d.rt->FillRectangle(D2D1::RectF(left_x + 10.0f * d.s, top_y + 80.0f * d.s, left_x + panel_w - 10.0f * d.s, top_y + 81.0f * d.s), d.brush);

    auto tier_tag = [](std::uint8_t m) noexcept -> const char* {
        switch (m) {
            case kEspFilterThreats: return "THR";
            case kEspFilterDots: return "DOT";
            case kEspFilterAll: return "ALL";
            default: return "OFF";
        }
    };
    const bool scan_on = (f.layer_flags & kLayerTargetScan) != 0;
    char m1[40]{}, m2[40]{}, m3[28]{};
    std::snprintf(m1, sizeof(m1), "SCAN %s", scan_on ? "ON (LOS)" : "OFF");
    std::snprintf(m2, sizeof(m2), "ESP NPC:%s · VEH:%s", tier_tag(f.npc_esp_mode), tier_tag(f.veh_esp_mode));
    if (f.snap_radius <= 0.0001f) std::snprintf(m3, sizeof(m3), "HIT 3D MODEL");
    else std::snprintf(m3, sizeof(m3), "HIT 3D+%d%%", static_cast<int>(f.snap_radius * 100.0f + 0.5f));
    d.crisp_text(utf8_to_wide(m1, sizeof(m1)), d.fonts.mono_small.Get(),
                 D2D1::RectF(left_x + 11.0f * d.s, top_y + 85.0f * d.s, left_x + panel_w * 0.58f, top_y + 100.0f * d.s),
                 scan_on ? rgba(123, 238, 255) : rgba(126, 147, 170), 0.94f);
    d.crisp_text(f.sonar_time >= 0.0f ? L"SONAR PINGING" : L"SONAR READY", d.fonts.mono_right.Get(),
                 D2D1::RectF(left_x + panel_w * 0.50f, top_y + 85.0f * d.s, left_x + panel_w - 10.0f * d.s, top_y + 100.0f * d.s),
                 f.sonar_time >= 0.0f ? pal.sonar : rgba(126, 147, 170), 0.92f);
    d.crisp_text(utf8_to_wide(m2, sizeof(m2)), d.fonts.mono_small.Get(),
                 D2D1::RectF(left_x + 11.0f * d.s, top_y + 101.0f * d.s, left_x + panel_w * 0.66f, top_y + 116.0f * d.s),
                 rgba(185, 202, 219), 0.92f);
    d.crisp_text(utf8_to_wide(m3, sizeof(m3)), d.fonts.mono_right.Get(),
                 D2D1::RectF(left_x + panel_w * 0.56f, top_y + 101.0f * d.s, left_x + panel_w - 10.0f * d.s, top_y + 116.0f * d.s),
                 f.snap_radius <= 0.0001f ? rgba(94, 240, 168) : rgba(143, 163, 184), 0.92f);

    // 仅在左翼高度展开超过折叠阈值时渲染近距威胁流（0 威胁时自动流畅折叠不留空框）
    if (is_wide && left_h > 132.0f * d.s && f.threat_feed_count > 0) {
        const float feed_vis = clamp_f((left_h / d.s - 128.0f) / 28.0f, 0.0f, 1.0f);
        d.set_color(rgba(255, 255, 255, 0.09f), feed_vis);
        d.rt->FillRectangle(D2D1::RectF(left_x + 10.0f * d.s, top_y + 121.0f * d.s, left_x + panel_w - 10.0f * d.s, top_y + 122.0f * d.s), d.brush);
        char fh[40]{};
        std::snprintf(fh, sizeof(fh), "PROXIMITY THREAT FEED (%u)", std::min(f.threat_feed_count, 3u));
        d.crisp_text(utf8_to_wide(fh, sizeof(fh)), d.fonts.mono_small.Get(),
                     D2D1::RectF(left_x + 11.0f * d.s, top_y + 126.0f * d.s, left_x + panel_w - 10.0f * d.s, top_y + 140.0f * d.s),
                     rgba(143, 163, 184), 0.92f * feed_vis);
        const std::uint32_t fn = std::min(f.threat_feed_count, 3u);
        for (std::uint32_t i = 0; i < fn; ++i) {
            const auto& item = f.threat_feed[i];
            const float ry = top_y + 144.0f * d.s + static_cast<float>(i) * 30.0f * d.s;
            const auto tc = kind_color(item.kind, pal);
            d.set_color(rgba(255, 255, 255, 0.045f), feed_vis);
            d.rt->FillRectangle(D2D1::RectF(left_x + 10.0f * d.s, ry, left_x + panel_w - 10.0f * d.s, ry + 25.0f * d.s), d.brush);
            d.set_color(tc, feed_vis);
            d.rt->FillRectangle(D2D1::RectF(left_x + 10.0f * d.s, ry, left_x + 12.5f * d.s, ry + 25.0f * d.s), d.brush);
            d.crisp_text(utf8_to_wide(item.title, sizeof(item.title)), d.fonts.ui_small.Get(),
                         D2D1::RectF(left_x + 17.0f * d.s, ry + 1.0f * d.s, left_x + panel_w - 60.0f * d.s, ry + 14.0f * d.s),
                         rgba(238, 245, 255), feed_vis);
            d.crisp_text(utf8_to_wide(item.dir_tag, sizeof(item.dir_tag)), d.fonts.mono_right.Get(),
                         D2D1::RectF(left_x + panel_w - 64.0f * d.s, ry + 1.0f * d.s, left_x + panel_w - 14.0f * d.s, ry + 14.0f * d.s),
                         tc, feed_vis);
            d.crisp_text(utf8_to_wide(item.sub, sizeof(item.sub)), d.fonts.ui_tiny.Get(),
                         D2D1::RectF(left_x + 17.0f * d.s, ry + 13.0f * d.s, left_x + panel_w - 14.0f * d.s, ry + 24.0f * d.s),
                         rgba(139, 157, 176), 0.90f * feed_vis, false);
        }
    }
    d.rt->PopAxisAlignedClip();

    // ===== 右翼：VCPD 警情联动频道（自适应平滑展开 + 原版 1360ms 红蓝双频爆闪警灯 + 玻璃反射光瀑）=====
    const auto& p = f.police;
    const int subj_rows = p.live ? std::max(1, static_cast<int>(std::min<std::uint8_t>(p.subject_count, 4))) : 0;
    const float right_h = clamp_f(f.right_wing_h, 88.0f, 340.0f) * d.s;
    const PoliceLampSample lamp = p.live ? sample_police_lamp(f.anim_time_sec) : PoliceLampSample{0.0f, 0.0f, 0.0f};

    D2D1_COLOR_F right_border = pal.card_border;
    if (p.live) {
        if (lamp.red > 0.05f) right_border = rgba(255, 76, 108, 0.44f + 0.54f * lamp.red);
        else if (lamp.blue > 0.05f) right_border = rgba(68, 174, 255, 0.44f + 0.54f * lamp.blue);
        else right_border = rgba(94, 178, 255, 0.44f);
    }
    d.draw_chamfer_panel(right_x, top_y, panel_w, right_h, 8.0f * d.s, pal.wing_bg, right_border);

    d.rt->PushAxisAlignedClip(D2D1::RectF(right_x, top_y, right_x + panel_w, top_y + right_h), D2D1_ANTIALIAS_MODE_ALIASED);

    // 真实警灯向玻璃面板内部洒落的红/蓝环境反射光瀑
    if (p.live && (lamp.red > 0.02f || lamp.blue > 0.02f)) {
        const auto wash_col = lamp.red > lamp.blue ? rgba(255, 58, 92) : rgba(56, 162, 255);
        const float wash_lv = std::max(lamp.red, lamp.blue);
        D2D1_GRADIENT_STOP wstops[3]{
            {0.0f, with_alpha(wash_col, 0.30f * wash_lv * d.alpha)},
            {0.45f, with_alpha(wash_col, 0.11f * wash_lv * d.alpha)},
            {1.0f, with_alpha(wash_col, 0.0f)},
        };
        ComPtr<ID2D1GradientStopCollection> sc;
        ComPtr<ID2D1LinearGradientBrush> lb;
        if (SUCCEEDED(d.rt->CreateGradientStopCollection(wstops, 3, &sc)) &&
            SUCCEEDED(d.rt->CreateLinearGradientBrush(
                D2D1::LinearGradientBrushProperties({right_x, top_y + 10.0f * d.s}, {right_x, top_y + 96.0f * d.s}),
                sc.Get(), &lb))) {
            d.rt->FillRectangle(D2D1::RectF(right_x, top_y + 10.0f * d.s, right_x + panel_w, top_y + 96.0f * d.s), lb.Get());
        }
    }

    if (f.right_sweep > 0.01f) {
        const float sy = top_y + (1.0f - f.right_sweep) * (right_h + 36.0f * d.s) - 18.0f * d.s;
        D2D1_GRADIENT_STOP sstops[3]{
            {0.0f, rgba(92, 198, 255, 0.0f)},
            {0.5f, rgba(92, 198, 255, 0.28f * f.right_sweep * d.alpha)},
            {1.0f, rgba(92, 198, 255, 0.0f)},
        };
        ComPtr<ID2D1GradientStopCollection> sc;
        ComPtr<ID2D1LinearGradientBrush> lb;
        if (SUCCEEDED(d.rt->CreateGradientStopCollection(sstops, 3, &sc)) &&
            SUCCEEDED(d.rt->CreateLinearGradientBrush(
                D2D1::LinearGradientBrushProperties({right_x, sy - 18.0f * d.s}, {right_x, sy + 18.0f * d.s}),
                sc.Get(), &lb))) {
            d.rt->FillRectangle(D2D1::RectF(right_x, sy - 18.0f * d.s, right_x + panel_w, sy + 18.0f * d.s), lb.Get());
        }
    }

    std::wstring stars;
    for (int i = 0; i < 5; ++i) stars.push_back(i < p.stars ? L'\u2605' : L'\u2606');
    d.crisp_text(f.english ? L"VCPD // DISPATCH BAND" : L"VCPD // 警情联动频道", d.fonts.mono_small.Get(),
                 D2D1::RectF(right_x + 11.0f * d.s, top_y + 14.0f * d.s, right_x + panel_w - 72.0f * d.s, top_y + 28.0f * d.s),
                 p.live ? rgba(130, 206, 255) : pal.cyber, 0.94f);
    d.crisp_text(stars, d.fonts.ui_right_med.Get(),
                 D2D1::RectF(right_x + panel_w - 76.0f * d.s, top_y + 13.0f * d.s, right_x + panel_w - 10.0f * d.s, top_y + 28.0f * d.s),
                 p.stars >= 4 ? pal.hostile : (p.stars > 0 ? pal.guard : rgba(83, 98, 117)));

    d.crisp_text(utf8_to_wide(p.phase_text, sizeof(p.phase_text)), d.fonts.ui_bold.Get(),
                 D2D1::RectF(right_x + 11.0f * d.s, top_y + 29.0f * d.s, right_x + panel_w - 10.0f * d.s, top_y + 46.0f * d.s),
                 p.live ? rgba(255, 255, 255) : rgba(158, 176, 196));

    if (!p.live) {
        const float breathe = 0.35f + 0.65f * (0.5f + 0.5f * std::sin(f.anim_time_sec * 2.6f));
        d.set_color(rgba(66, 227, 255), breathe);
        d.rt->FillEllipse(D2D1::Ellipse({right_x + 15.0f * d.s, top_y + 58.0f * d.s}, 2.5f * d.s, 2.5f * d.s), d.brush);
        d.crisp_text(utf8_to_wide(p.footer_text, sizeof(p.footer_text)), d.fonts.ui_small.Get(),
                     D2D1::RectF(right_x + 23.0f * d.s, top_y + 50.0f * d.s, right_x + panel_w - 10.0f * d.s, top_y + 66.0f * d.s),
                     rgba(124, 143, 166), 0.92f);
        d.crisp_text(L"VCPD BAND · CH 10-4 · STANDBY", d.fonts.mono_small.Get(),
                     D2D1::RectF(right_x + 11.0f * d.s, top_y + 68.0f * d.s, right_x + panel_w - 10.0f * d.s, top_y + 82.0f * d.s),
                     rgba(94, 115, 138), 0.86f, false);
    } else {
        const float body_a = clamp_f((right_h / d.s - 105.0f) / 60.0f, 0.15f, 1.0f);
        char subj_hdr[48]{};
        if (f.english) std::snprintf(subj_hdr, sizeof(subj_hdr), "TARGET SUBJECT (%u)", p.subject_count);
        else std::snprintf(subj_hdr, sizeof(subj_hdr), "TARGET SUBJECT // 涉案目标 (%u)", p.subject_count);
        d.crisp_text(utf8_to_wide(subj_hdr, sizeof(subj_hdr)), d.fonts.mono_small.Get(),
                     D2D1::RectF(right_x + 11.0f * d.s, top_y + 49.0f * d.s, right_x + panel_w - 10.0f * d.s, top_y + 62.0f * d.s),
                     rgba(142, 161, 181), 0.94f * body_a);

        for (int i = 0; i < subj_rows; ++i) {
            const auto& subj = p.subjects[i];
            const float sy = top_y + 64.0f * d.s + static_cast<float>(i) * 25.0f * d.s;
            const bool is_pl = subj.subject_type == 1;
            const bool is_clr = subj.subject_type == 3;
            const auto tcol = is_pl ? rgba(255, 82, 104) : (is_clr ? rgba(94, 240, 168) : pal.guard);
            d.set_color(is_pl ? rgba(255, 66, 90, 0.14f) : rgba(255, 255, 255, 0.05f), body_a);
            d.rt->FillRectangle(D2D1::RectF(right_x + 10.0f * d.s, sy, right_x + panel_w - 10.0f * d.s, sy + 21.0f * d.s), d.brush);
            d.set_color(tcol, body_a);
            d.rt->FillRectangle(D2D1::RectF(right_x + 10.0f * d.s, sy, right_x + 12.5f * d.s, sy + 21.0f * d.s), d.brush);
            d.set_color(is_pl ? rgba(255, 66, 90, 0.25f) : rgba(255, 190, 59, 0.20f), body_a);
            const D2D1_RECT_F tag_r{right_x + 16.0f * d.s, sy + 4.0f * d.s, right_x + 48.0f * d.s, sy + 17.0f * d.s};
            d.rt->FillRectangle(tag_r, d.brush);
            d.crisp_text(utf8_to_wide(subj.tag, sizeof(subj.tag)), d.fonts.ui_center_tiny.Get(), tag_r, tcol, body_a);
            d.crisp_text(utf8_to_wide(subj.title, sizeof(subj.title)), d.fonts.ui_small.Get(),
                         D2D1::RectF(right_x + 52.0f * d.s, sy + 2.0f * d.s, right_x + panel_w - 72.0f * d.s, sy + 19.0f * d.s),
                         rgba(240, 246, 252), body_a);
            d.crisp_text(utf8_to_wide(subj.detail, sizeof(subj.detail)), d.fonts.ui_right_small.Get(),
                         D2D1::RectF(right_x + panel_w - 86.0f * d.s, sy + 2.0f * d.s, right_x + panel_w - 14.0f * d.s, sy + 19.0f * d.s),
                         is_pl ? rgba(255, 153, 168) : rgba(159, 180, 201), body_a);
        }

        const float base_y = top_y + (68.0f + static_cast<float>(subj_rows) * 25.0f) * d.s;
        d.set_color(rgba(255, 255, 255, 0.09f), body_a);
        d.rt->FillRectangle(D2D1::RectF(right_x + 10.0f * d.s, base_y, right_x + panel_w - 10.0f * d.s, base_y + 1.0f), d.brush);

        const std::uint8_t pvals[4]{p.dispatched, p.arrived, p.fighting, p.dead};
        const wchar_t* plbls_zh[4]{L"已派", L"到场", L"交火", L"倒地"};
        const wchar_t* plbls_en[4]{L"SENT", L"SITE", L"FIRE", L"KIA"};
        const D2D1_COLOR_F pcols[4]{rgba(220, 232, 245), rgba(110, 231, 255), pal.guard, pal.hostile};
        const float pw4 = (panel_w - 20.0f * d.s) / 4.0f;
        for (int i = 0; i < 4; ++i) {
            const float px = right_x + 10.0f * d.s + static_cast<float>(i) * pw4;
            char nbuf[8]{};
            std::snprintf(nbuf, sizeof(nbuf), "%02u", pvals[i]);
            d.crisp_text(utf8_to_wide(nbuf, sizeof(nbuf)), d.fonts.mono_big_center.Get(),
                         D2D1::RectF(px, base_y + 5.0f * d.s, px + pw4, base_y + 23.0f * d.s), pcols[i], body_a);
            d.crisp_text(f.english ? plbls_en[i] : plbls_zh[i], d.fonts.ui_center_tiny.Get(),
                         D2D1::RectF(px, base_y + 23.0f * d.s, px + pw4, base_y + 36.0f * d.s), rgba(142, 161, 181), 0.92f * body_a, false);
        }

        d.set_color(rgba(255, 255, 255, 0.09f), body_a);
        d.rt->FillRectangle(D2D1::RectF(right_x + 10.0f * d.s, base_y + 41.0f * d.s, right_x + panel_w - 10.0f * d.s, base_y + 42.0f * d.s), d.brush);

        const wchar_t* unames[3]{L"巡逻车 PATROL", L"装甲车 ARMORED", L"空中支援 AIR UNIT"};
        const std::uint8_t ucnts[3]{p.patrol, p.armored, p.air};
        const D2D1_COLOR_F ucols[3]{rgba(110, 231, 255), pal.guard, pal.hostile};
        for (int i = 0; i < 3; ++i) {
            const float uy = base_y + 46.0f * d.s + static_cast<float>(i) * 19.0f * d.s;
            d.crisp_text(unames[i], d.fonts.ui_small.Get(),
                         D2D1::RectF(right_x + 11.0f * d.s, uy, right_x + panel_w - 72.0f * d.s, uy + 16.0f * d.s),
                         rgba(194, 210, 227), 0.92f * body_a);
            char ub[20]{};
            if (ucnts[i] > 0) std::snprintf(ub, sizeof(ub), "x%u ACTIVE", ucnts[i]);
            else std::snprintf(ub, sizeof(ub), "--");
            d.crisp_text(utf8_to_wide(ub, sizeof(ub)), d.fonts.mono_right.Get(),
                         D2D1::RectF(right_x + panel_w - 82.0f * d.s, uy, right_x + panel_w - 10.0f * d.s, uy + 16.0f * d.s),
                         ucnts[i] > 0 ? ucols[i] : rgba(85, 101, 120), body_a);
        }

        const float fy = base_y + 108.0f * d.s;
        d.set_color(rgba(56, 232, 255, 0.08f), body_a);
        d.rt->FillRectangle(D2D1::RectF(right_x + 10.0f * d.s, fy, right_x + panel_w - 10.0f * d.s, fy + 18.0f * d.s), d.brush);
        d.crisp_text(utf8_to_wide(p.footer_text, sizeof(p.footer_text)), d.fonts.ui_small.Get(),
                     D2D1::RectF(right_x + 15.0f * d.s, fy, right_x + panel_w - 12.0f * d.s, fy + 18.0f * d.s),
                     rgba(166, 216, 255), 0.95f * body_a);
    }

    d.rt->PopAxisAlignedClip();

    // 在剪裁外部绘制真实双频红蓝爆闪警灯（允许顶部和左右光晕自然溢出面板）
    if (p.live) {
        draw_police_lightbar(d, right_x, top_y, panel_w, lamp);
    } else {
        d.set_color(pal.cyber);
        d.rt->FillRectangle(D2D1::RectF(right_x + panel_w - 46.0f * d.s, top_y, right_x + panel_w - 8.0f * d.s, top_y + 2.0f * d.s), d.brush);
    }
}

// 7B. 左翼下方：主角个人系统中枢（NEURAL OS 5 维神经总线 110px 恒定低占 / 微缩无字全息印记）
void draw_neural_os_rack(DrawCtx& d, const RenderFrame& f, const Palette& pal) noexcept {
    if ((f.layer_flags & kLayerSysCore) == 0 || f.sys_style == kSysStyleAwakeOnly ||
        f.mod_rack_alpha <= 0.02f || f.mod_rack_h < 3.0f) {
        return;
    }
    const float w = static_cast<float>(f.width);
    const float core_x = f.safe_left;
    const bool is_wide = core_x >= 180.0f * d.s;
    const float panel_w = is_wide ? std::min(256.0f * d.s, core_x - 24.0f * d.s) : 226.0f * d.s;
    const float left_x = is_wide ? (core_x - panel_w - 14.0f * d.s) : 16.0f * d.s;
    const float top_y = wing_top_y(is_wide, d.s);
    const float left_h = clamp_f(f.left_wing_h, 118.0f, 260.0f) * d.s;
    const float rack_y = ((f.layer_flags & kLayerWings) != 0) ? (top_y + left_h + 9.0f * d.s) : top_y;
    const float rack_h = f.mod_rack_h * d.s;
    const float ra = clamp_f(f.mod_rack_alpha, 0.0f, 1.0f);

    int total_on = 0;
    for (int bit = 0; bit < 57; ++bit) {
        if ((f.protocol_mask & (1ull << bit)) != 0) ++total_on;
    }

    d.draw_chamfer_panel(left_x, rack_y, panel_w, rack_h, 6.0f * d.s, rgba(8, 13, 20, 0.66f), rgba(255, 255, 255, 0.10f), ra);
    const float c_len = 10.0f * d.s;
    d.crisp_line(left_x, rack_y + 6.0f * d.s, left_x, rack_y + 6.0f * d.s + c_len, pal.cyber, 1.4f * d.s, 0.85f * ra, false);
    d.crisp_line(left_x + 6.0f * d.s, rack_y, left_x + 6.0f * d.s + c_len * 1.8f, rack_y, pal.cyber, 1.4f * d.s, 0.85f * ra, false);
    d.crisp_line(left_x + panel_w, rack_y + rack_h - c_len, left_x + panel_w, rack_y + rack_h, pal.cyber, 1.15f * d.s, 0.55f * ra, false);
    d.crisp_line(left_x + panel_w - c_len, rack_y + rack_h, left_x + panel_w, rack_y + rack_h, pal.cyber, 1.15f * d.s, 0.55f * ra, false);

    d.rt->PushAxisAlignedClip(D2D1::RectF(left_x, rack_y, left_x + panel_w, rack_y + rack_h), D2D1_ANTIALIAS_MODE_ALIASED);

    const wchar_t* hdr = (f.sys_style == kSysStyleCore)
        ? (f.english ? L"NEURAL OS // CORE BUS" : L"NEURAL OS // 个人系统中枢")
        : (f.english ? L"IMPLANT // PROTOCOL GLYPHS" : L"IMPLANT // 神经协议印记");
    d.crisp_text(hdr, d.fonts.mono_small.Get(),
                 D2D1::RectF(left_x + 9.0f * d.s, rack_y + 3.0f * d.s, left_x + panel_w - 64.0f * d.s, rack_y + 18.0f * d.s),
                 pal.cyber, 0.92f * ra);
    char sync_buf[20]{};
    std::snprintf(sync_buf, sizeof(sync_buf), "%02d SYNC", total_on);
    d.crisp_text(utf8_to_wide(sync_buf, sizeof(sync_buf)), d.fonts.mono_right.Get(),
                 D2D1::RectF(left_x + panel_w - 68.0f * d.s, rack_y + 3.0f * d.s, left_x + panel_w - 9.0f * d.s, rack_y + 18.0f * d.s),
                 rgba(75, 240, 168), 0.96f * ra);

    const float wave_pos = (std::fmod(f.anim_time_sec, 4.8f) / 4.8f) * 1.9f - 0.35f;

    if (f.sys_style == kSysStyleCore) {
        struct BusDef {
            const wchar_t* label_zh;
            const wchar_t* label_en;
            int bit_lo;
            int bit_hi;
            std::uint8_t icon_id;
            D2D1_COLOR_F col;
        };
        const BusDef buses[5]{
            {L"生物力场", L"BIO-FLD", 0, 10, 0, rgba(75, 240, 168)},
            {L"武装超频", L"ARMORY", 10, 19, 10, rgba(255, 100, 116)},
            {L"司法豁免", L"VCPD-EX", 19, 24, 19, rgba(77, 184, 255)},
            {L"座驾矩阵", L"CHASSIS", 24, 33, 24, rgba(66, 227, 255)},
            {L"时空锚点", L"CHRONOS", 33, 39, 33, rgba(255, 210, 90)},
        };
        for (int b = 0; b < 5; ++b) {
            const auto& bus = buses[b];
            const float by = rack_y + (23.0f + static_cast<float>(b) * 16.0f) * d.s;
            int on_bits[20]{};
            int on_n = 0;
            for (int bit = 0; bit < 57 && on_n < 20; ++bit) {
                if (bus_of_protocol_bit(bit) == b && (f.protocol_mask & (1ull << bit)) != 0) {
                    on_bits[on_n++] = bit;
                }
            }
            const bool has_any = on_n > 0;
            const float fl = clamp_f(f.bus_flash[b], 0.0f, 1.0f);
            if (fl > 0.02f) {
                d.set_color(bus.col, 0.24f * fl * ra);
                d.rt->FillRectangle(D2D1::RectF(left_x + 6.0f * d.s, by - 1.0f * d.s, left_x + panel_w - 6.0f * d.s, by + 13.0f * d.s), d.brush);
            }

            draw_protocol_icon(d, bus.icon_id, left_x + 15.0f * d.s, by + 6.0f * d.s, 5.2f * d.s,
                               has_any ? bus.col : rgba(75, 90, 110), (has_any ? 0.96f : 0.45f) * ra);
            d.crisp_text(f.english ? bus.label_en : bus.label_zh, d.fonts.ui_tiny.Get(),
                         D2D1::RectF(left_x + 25.0f * d.s, by - 1.0f * d.s, left_x + 66.0f * d.s, by + 13.0f * d.s),
                         has_any ? rgba(228, 239, 250) : rgba(88, 104, 124), 0.95f * ra, false);
            char cb[8]{};
            std::snprintf(cb, sizeof(cb), "%02d", on_n);
            d.crisp_text(utf8_to_wide(cb, sizeof(cb)), d.fonts.mono_right.Get(),
                         D2D1::RectF(left_x + 56.0f * d.s, by - 1.0f * d.s, left_x + 76.0f * d.s, by + 13.0f * d.s),
                         has_any ? bus.col : rgba(70, 84, 102), 0.95f * ra, false);

            const float pip_start = left_x + 83.0f * d.s;
            const float pip_pitch = 12.5f * d.s;
            const float pip_w = 9.5f * d.s;
            const float pip_h = 7.5f * d.s;
            if (has_any) {
                for (int p = 0; p < on_n; ++p) {
                    const float px = pip_start + static_cast<float>(p) * pip_pitch;
                    if (px + pip_w > left_x + panel_w - 7.0f * d.s) break;
                    const float norm = static_cast<float>(b) * 0.14f + static_cast<float>(p) * 0.075f;
                    const float wave = std::max(0.0f, 1.0f - std::abs(norm - wave_pos) * 4.5f);
                    const auto mcol = protocol_color(on_bits[p]);
                    d.set_color(mcol, (0.36f + 0.48f * wave + 0.30f * fl) * ra);
                    d.rt->FillRectangle(D2D1::RectF(px, by + 2.2f * d.s, px + pip_w, by + 2.2f * d.s + pip_h), d.brush);
                    d.set_color(mcol, 0.95f * ra);
                    d.rt->FillRectangle(D2D1::RectF(px, by + 2.2f * d.s, px + pip_w, by + 3.8f * d.s), d.brush);
                }
            } else {
                d.crisp_text(f.english ? L"DORMANT" : L"DORMANT · 休眠", d.fonts.ui_tiny.Get(),
                             D2D1::RectF(pip_start, by - 1.0f * d.s, left_x + panel_w - 8.0f * d.s, by + 13.0f * d.s),
                             rgba(76, 92, 112), 0.72f * ra, false);
            }
        }
    } else {
        // 形态 2：微缩无字全息印记阵（8 列 / 7 列紧凑网格）
        const int cols = is_wide ? 8 : 7;
        const float pad_x = 9.0f * d.s;
        const float gap = 3.5f * d.s;
        const float cell = std::floor((panel_w - pad_x * 2.0f - gap * static_cast<float>(cols - 1)) / static_cast<float>(cols));
        const float head_h = 21.0f * d.s;
        int idx = 0;
        for (int bit = 0; bit < 57; ++bit) {
            if ((f.protocol_mask & (1ull << bit)) == 0) continue;
            const int c = idx % cols;
            const int r_idx = idx / cols;
            const float gx = left_x + pad_x + static_cast<float>(c) * (cell + gap);
            const float gy = rack_y + head_h + static_cast<float>(r_idx) * (cell + gap);
            const float norm = (static_cast<float>(c) / static_cast<float>(cols)) * 0.72f + (static_cast<float>(r_idx) * 0.16f);
            const float wave = std::max(0.0f, 1.0f - std::abs(norm - wave_pos) * 4.2f);
            const auto mcol = protocol_color(bit);
            d.set_color(mcol, (0.12f + 0.16f * wave) * ra);
            d.rt->FillRectangle(D2D1::RectF(gx, gy, gx + cell, gy + cell), d.brush);
            d.set_color(mcol, (0.42f + 0.48f * wave) * ra);
            d.rt->DrawRectangle(D2D1::RectF(snap(gx), snap(gy), snap(gx + cell), snap(gy + cell)), d.brush, 1.0f);
            draw_protocol_icon(d, static_cast<std::uint8_t>(bit), gx + cell * 0.5f, gy + cell * 0.5f,
                               cell * 0.34f, mcol, (0.88f + 0.12f * wave) * ra);
            ++idx;
        }
    }

    d.rt->PopAxisAlignedClip();
}

// 7C. 顶部居中：主角系统【协议觉醒】全息徽章展开横幅（含 VCPD 金蓝警徽与激光丝带展开）
void draw_protocol_awakening(DrawCtx& d, const RenderFrame& f) noexcept {
    if ((f.layer_flags & kLayerHudNotify) == 0 || f.awakening.active == 0 || f.awakening.duration <= 0.01f) {
        return;
    }
    const auto& aw = f.awakening;
    const float p = clamp_f(aw.age / aw.duration, 0.0f, 1.0f);
    if (p >= 1.0f) return;

    const float enter = clamp_f(aw.age / 0.28f, 0.0f, 1.0f);
    const float unfold = clamp_f((aw.age - 0.10f) / 0.28f, 0.0f, 1.0f);
    const float exit_a = p > 0.84f ? clamp_f((1.0f - p) / 0.16f, 0.0f, 1.0f) : 1.0f;
    const float a_mult = ease_out_cubic(enter) * exit_a;
    if (a_mult <= 0.01f) return;

    const float drift_y = ((1.0f - ease_out_cubic(enter)) * -10.0f + (1.0f - exit_a) * -10.0f) * d.s;
    const float crest_scale = enter < 0.70f
        ? (0.45f + ease_out_cubic(enter / 0.70f) * 0.68f)
        : (1.13f - ((enter - 0.70f) / 0.30f) * 0.13f);

    const D2D1_COLOR_F col = rgba(aw.rgb[0], aw.rgb[1], aw.rgb[2]);
    const float w = static_cast<float>(f.width);
    const float core_x = f.safe_left;
    const float core_w = f.safe_width > 100.0f ? f.safe_width : w;
    const float center_x = core_x + core_w * 0.5f;
    const float banner_w = 408.0f * d.s;
    const float banner_h = 64.0f * d.s;
    const float bx = center_x - banner_w * 0.5f;
    const float by = (f.sonar_time >= 0.0f ? 78.0f : (f.arsenal.scanner_anim > 0.1f ? 56.0f : 54.0f)) * d.s + drift_y;

    // 1. 右侧全息丝带从徽章中心水平激光展开
    const float crest_cx = bx + 34.0f * d.s;
    const float crest_cy = by + banner_h * 0.5f;
    const float rib_x = crest_cx;
    const float rib_full_w = banner_w - 34.0f * d.s;
    const float cur_rib_w = rib_full_w * ease_out_cubic(unfold);

    if (cur_rib_w > 2.0f) {
        d.rt->PushAxisAlignedClip(D2D1::RectF(rib_x - 2.0f, by - 2.0f, rib_x + cur_rib_w + 4.0f, by + banner_h + 2.0f),
                                  D2D1_ANTIALIAS_MODE_ALIASED);
        d.draw_chamfer_panel(rib_x, by + 4.0f * d.s, rib_full_w, banner_h - 8.0f * d.s, 7.0f * d.s,
                             rgba(8, 15, 26, 0.90f), with_alpha(col, 0.62f), a_mult);

        // 0.22..1.15s 横向能量扫光掠过宣言区
        if (aw.age > 0.22f && aw.age < 1.15f) {
            const float sp = (aw.age - 0.22f) / 0.93f;
            const float sx = rib_x + sp * rib_full_w;
            D2D1_GRADIENT_STOP sstops[3]{
                {0.0f, with_alpha(col, 0.0f)},
                {0.5f, with_alpha(col, 0.28f * (1.0f - sp) * a_mult * d.alpha)},
                {1.0f, with_alpha(col, 0.0f)},
            };
            ComPtr<ID2D1GradientStopCollection> sc;
            ComPtr<ID2D1LinearGradientBrush> lb;
            if (SUCCEEDED(d.rt->CreateGradientStopCollection(sstops, 3, &sc)) &&
                SUCCEEDED(d.rt->CreateLinearGradientBrush(
                    D2D1::LinearGradientBrushProperties({sx - 38.0f * d.s, by}, {sx + 38.0f * d.s, by}),
                    sc.Get(), &lb))) {
                d.rt->FillRectangle(D2D1::RectF(rib_x, by + 4.0f * d.s, rib_x + rib_full_w, by + banner_h - 4.0f * d.s), lb.Get());
            }
        }

        const float text_x = rib_x + 38.0f * d.s;
        const float text_r = rib_x + rib_full_w - 12.0f * d.s;
        d.crisp_text(utf8_to_wide(aw.proto_tag, sizeof(aw.proto_tag)), d.fonts.mono_small.Get(),
                     D2D1::RectF(text_x, by + 7.0f * d.s, text_r, by + 20.0f * d.s), col, 0.96f * a_mult);
        d.crisp_text(utf8_to_wide(aw.title, sizeof(aw.title)), d.fonts.ui_hero.Get(),
                     D2D1::RectF(text_x, by + 19.0f * d.s, text_r, by + 39.0f * d.s), rgba(255, 255, 255), a_mult);
        d.crisp_text(utf8_to_wide(aw.sub, sizeof(aw.sub)), d.fonts.ui_small.Get(),
                     D2D1::RectF(text_x, by + 39.0f * d.s, text_r, by + 54.0f * d.s), rgba(184, 204, 224), 0.94f * a_mult);

        // 底部极细能源进度条
        const float remain = std::max(0.0f, 1.0f - p);
        const float bar_l = rib_x + 26.0f * d.s;
        const float bar_w = rib_full_w - 38.0f * d.s;
        d.set_color(rgba(255, 255, 255, 0.08f), a_mult);
        d.rt->FillRectangle(D2D1::RectF(bar_l, by + banner_h - 6.5f * d.s, bar_l + bar_w, by + banner_h - 4.5f * d.s), d.brush);
        d.set_color(col, a_mult);
        d.rt->FillRectangle(D2D1::RectF(bar_l, by + banner_h - 6.5f * d.s, bar_l + bar_w * remain, by + banner_h - 4.5f * d.s), d.brush);

        if (unfold < 0.98f) {
            const float edge_x = rib_x + cur_rib_w;
            d.crisp_line(edge_x, by + 4.0f * d.s, edge_x, by + banner_h - 4.0f * d.s, rgba(255, 255, 255), 1.8f * d.s, 0.92f * a_mult, false);
        }
        d.rt->PopAxisAlignedClip();
    }

    // 2. 左侧独立仪式徽章舞台（不受丝带裁切）
    draw_hero_crest(d, crest_cx, crest_cy, aw.icon_id, col, aw.age, aw.revoked != 0, crest_scale, a_mult);
}

// 7D. 右翼下方：HUD 接管通知轻事件记录（最多 2 条，替代旧版底部黑条 Toast）
void draw_hud_notices(DrawCtx& d, const RenderFrame& f) noexcept {
    if ((f.layer_flags & kLayerHudNotify) == 0 || f.hud_notice_count == 0) return;
    const float w = static_cast<float>(f.width);
    const float core_x = f.safe_left;
    const float core_w = f.safe_width > 100.0f ? f.safe_width : w;
    const bool is_wide = core_x >= 180.0f * d.s;
    const float panel_w = is_wide ? std::min(256.0f * d.s, core_x - 24.0f * d.s) : 226.0f * d.s;
    const float right_x = is_wide ? (core_x + core_w + 14.0f * d.s) : (w - panel_w - 16.0f * d.s);
    const float top_y = wing_top_y(is_wide, d.s);
    const float right_h = clamp_f(f.right_wing_h, 88.0f, 340.0f) * d.s;
    const float start_y = ((f.layer_flags & kLayerWings) != 0) ? (top_y + right_h + 10.0f * d.s) : top_y;

    const int n = std::min<int>(f.hud_notice_count, 2);
    for (int i = 0; i < n; ++i) {
        const auto& item = f.hud_notices[i];
        if (item.active == 0 || item.duration <= 0.01f) continue;
        const float p = clamp_f(item.age / item.duration, 0.0f, 1.0f);
        if (p >= 1.0f) continue;
        const float a = (p < 0.08f) ? (p / 0.08f) : (p > 0.80f ? (1.0f - p) / 0.20f : 1.0f);
        const float slide_x = (p < 0.10f) ? (1.0f - ease_out_cubic(p / 0.10f)) * 18.0f * d.s : 0.0f;
        const float ny = start_y + static_cast<float>(i) * 44.0f * d.s;
        const float nh = 38.0f * d.s;
        const float nx = right_x + slide_x;
        const D2D1_COLOR_F col = rgba(item.rgb[0], item.rgb[1], item.rgb[2]);

        d.draw_chamfer_panel(nx, ny, panel_w, nh, 5.0f * d.s, rgba(8, 14, 22, 0.82f), with_alpha(col, 0.42f), a);
        d.set_color(col, a);
        d.rt->FillRectangle(D2D1::RectF(nx, ny + 5.0f * d.s, nx + 2.8f * d.s, ny + nh), d.brush);
        draw_protocol_icon(d, item.icon_id, nx + 18.0f * d.s, ny + nh * 0.5f, 7.2f * d.s, col, a);

        d.crisp_text(utf8_to_wide(item.title, sizeof(item.title)), d.fonts.ui_small.Get(),
                     D2D1::RectF(nx + 32.0f * d.s, ny + 4.0f * d.s, nx + panel_w - 8.0f * d.s, ny + 19.0f * d.s),
                     rgba(240, 247, 255), a);
        d.crisp_text(utf8_to_wide(item.sub, sizeof(item.sub)), d.fonts.ui_tiny.Get(),
                     D2D1::RectF(nx + 32.0f * d.s, ny + 19.0f * d.s, nx + panel_w - 8.0f * d.s, ny + 33.0f * d.s),
                     rgba(154, 178, 202), 0.92f * a, false);

        const float rem = std::max(0.0f, 1.0f - p);
        d.set_color(col, 0.85f * a);
        d.rt->FillRectangle(D2D1::RectF(nx + 3.0f * d.s, ny + nh - 1.8f * d.s, nx + 3.0f * d.s + (panel_w - 6.0f * d.s) * rem, ny + nh), d.brush);
    }
}

// 8. 底部地理坐标 & 游戏内世界时钟信息带
void draw_world_bar(DrawCtx& d, const RenderFrame& f, const Palette& pal) noexcept {
    if ((f.layer_flags & kLayerWorldBar) == 0) return;
    const float w = static_cast<float>(f.width);
    const float h = static_cast<float>(f.height);
    const float core_x = f.safe_left;
    const float core_w = f.safe_width > 100.0f ? f.safe_width : w;
    const bool is_wide = core_x >= 180.0f * d.s;
    const float left_x = is_wide ? std::max(14.0f * d.s, core_x - 270.0f * d.s) : 16.0f * d.s;
    const float right_x = is_wide ? std::min(w - 14.0f * d.s, core_x + core_w + 270.0f * d.s) : (w - 16.0f * d.s);
    const float y = h - 30.0f * d.s;
    const float bh = 21.0f * d.s;

    const auto loc_w = utf8_to_wide(f.world_loc_line, sizeof(f.world_loc_line));
    if (!loc_w.empty()) {
        const float lw = d.measure_width(loc_w, d.fonts.mono_small.Get(), 420.0f * d.s) + 20.0f * d.s;
        d.draw_chamfer_panel(left_x, y, lw, bh, 4.0f * d.s, rgba(9, 14, 21, 0.74f), rgba(66, 227, 255, 0.28f));
        d.set_color(pal.cyber);
        d.rt->FillRectangle(D2D1::RectF(left_x, y + 4.0f * d.s, left_x + 2.5f * d.s, y + bh), d.brush);
        d.crisp_text(loc_w, d.fonts.mono_small.Get(), D2D1::RectF(left_x + 9.0f * d.s, y, left_x + lw - 6.0f * d.s, y + bh),
                     rgba(199, 236, 255), 0.94f);
    }

    const auto time_w = utf8_to_wide(f.world_time_line, sizeof(f.world_time_line));
    if (!time_w.empty()) {
        const float rw = d.measure_width(time_w, d.fonts.mono_small.Get(), 440.0f * d.s) + 20.0f * d.s;
        d.draw_chamfer_panel(right_x - rw, y, rw, bh, 4.0f * d.s, rgba(9, 14, 21, 0.74f), rgba(66, 227, 255, 0.28f));
        d.set_color(pal.cyber);
        d.rt->FillRectangle(D2D1::RectF(right_x - 2.5f * d.s, y + 4.0f * d.s, right_x, y + bh), d.brush);
        d.crisp_text(time_w, d.fonts.mono_right.Get(), D2D1::RectF(right_x - rw + 6.0f * d.s, y, right_x - 9.0f * d.s, y + bh),
                     rgba(199, 236, 255), 0.94f);
    }
}

// 9. 确认脱战全清微提示
void draw_clear_toast(DrawCtx& d, const RenderFrame& f) noexcept {
    if ((f.layer_flags & kLayerClearToast) == 0 || f.clear_toast_age < 0.0f) return;
    const float p = clamp_f(f.clear_toast_age / 2.6f, 0.0f, 1.0f);
    const float alpha = p < 0.14f ? (p / 0.14f) : (p > 0.78f ? (1.0f - p) / 0.22f : 1.0f);
    const float slide = p < 0.14f ? (1.0f - p / 0.14f) * 12.0f * d.s : 0.0f;
    const float bw = 286.0f * d.s, bh = 38.0f * d.s;
    const float bx = static_cast<float>(f.width) * 0.5f - bw * 0.5f;
    const float by = (f.sonar_time >= 0.0f ? 42.0f : 18.0f) * d.s - slide;
    const auto col = rgba(94, 240, 168);

    d.draw_chamfer_panel(bx, by, bw, bh, 6.0f * d.s, rgba(10, 16, 15, 0.90f), col, alpha);
    d.set_color(col, alpha);
    d.rt->FillRectangle(D2D1::RectF(bx, by + 6.0f * d.s, bx + 3.5f * d.s, by + bh), d.brush);
    d.crisp_text(utf8_to_wide(f.clear_toast_title, sizeof(f.clear_toast_title)), d.fonts.ui_bold.Get(),
                 D2D1::RectF(bx + 12.0f * d.s, by + 3.0f * d.s, bx + bw - 10.0f * d.s, by + 19.0f * d.s), col, alpha);
    d.crisp_text(utf8_to_wide(f.clear_toast_sub, sizeof(f.clear_toast_sub)), d.fonts.ui_small.Get(),
                 D2D1::RectF(bx + 12.0f * d.s, by + 19.0f * d.s, bx + bw - 10.0f * d.s, by + 35.0f * d.s),
                 rgba(216, 240, 228), alpha);
}

// 10. 义眼扫描与战斗义体渲染层（Kiroshi 义眼扫描、合并零点击黑客选项单、Smart-Link 骨骼自瞄、空手接白刃）
// 严守用户规范：黑墙技能绝不绘制任何 2D 闪电或 NPC 头上 2D 叠加，F2 分子外观重构仅保留顶部双环徽章横幅而不绘制全屏扫光。

void draw_kiroshi_scanner_backdrop(DrawCtx& d, const RenderFrame& f, const Palette& pal) noexcept {
    const float sa = clamp_f(f.arsenal.scanner_anim, 0.0f, 1.0f);
    if (sa <= 0.01f) return;
    const float w = static_cast<float>(f.width);
    const float h = static_cast<float>(f.height);
    const float core_x = f.safe_left;
    const float core_w = f.safe_width > 100.0f ? f.safe_width : w;
    const D2D1_COLOR_F kcol = pal.cyber;

    // 1. 全屏均匀清透义眼滤镜（绝不在 32:9 上绘制生硬 16:9 接缝暗边）
    d.set_color(rgba(3, 20, 30, 0.13f), sa);
    d.rt->FillRectangle(D2D1::RectF(0.0f, 0.0f, w, h), d.brush);

    // 极轻光学水平纹理线（每 8px 一道，低透明度零干扰）
    d.set_color(with_alpha(kcol, 0.032f), sa);
    const float step = std::max(6.0f, std::floor(8.0f * d.s));
    for (float sy = 2.0f; sy < h; sy += step) {
        d.rt->FillRectangle(D2D1::RectF(0.0f, sy, w, sy + 1.0f), d.brush);
    }

    // 2. 16:9 中央视口四角纤细光学标尺角框
    const float fl = core_x + 18.0f * d.s;
    const float fr = core_x + core_w - 18.0f * d.s;
    const float ft = 38.0f * d.s;
    const float fb = h - 42.0f * d.s;
    const float bl = 20.0f * d.s;
    d.crisp_line(fl, ft, fl + bl, ft, kcol, 1.3f * d.s, 0.48f * sa, false);
    d.crisp_line(fl, ft, fl, ft + bl, kcol, 1.3f * d.s, 0.48f * sa, false);
    d.crisp_line(fr, ft, fr - bl, ft, kcol, 1.3f * d.s, 0.48f * sa, false);
    d.crisp_line(fr, ft, fr, ft + bl, kcol, 1.3f * d.s, 0.48f * sa, false);
    d.crisp_line(fl, fb, fl + bl, fb, kcol, 1.3f * d.s, 0.48f * sa, false);
    d.crisp_line(fl, fb, fl, fb - bl, kcol, 1.3f * d.s, 0.48f * sa, false);
    d.crisp_line(fr, fb, fr - bl, fb, kcol, 1.3f * d.s, 0.48f * sa, false);
    d.crisp_line(fr, fb, fr, fb - bl, kcol, 1.3f * d.s, 0.48f * sa, false);

    // 3. 顶部居中纤薄 Kiroshi 义眼扫描状态胶囊（主动扫描激活时显示）
    const bool deck_on = f.arsenal.cyberdeck_enabled != 0;
    const wchar_t* pill = nullptr;
    if (f.english) {
        if (deck_on) {
            pill = f.arsenal.focus_native_active
                ? L"KIROSHI OPTICS // OPTIC SCAN · FOCUS LINKED · ↑↓/QE · F/1-5"
                : L"KIROSHI OPTICS // OPTIC SCAN ACTIVE · ↑↓/QE · F/1-5 UPLOAD";
        } else {
            pill = f.arsenal.focus_native_active
                ? L"KIROSHI OPTICS // OPTIC SCAN · FOCUS LINKED"
                : L"KIROSHI OPTICS // OPTIC SCAN ACTIVE";
        }
    } else {
        if (deck_on) {
            pill = f.arsenal.focus_native_active
                ? L"KIROSHI OPTICS // 义眼扫描 · 原生专注联动 · ↑↓/QE 切项 · F/1-5 注入"
                : L"KIROSHI OPTICS // 义眼扫描已激活 · ↑↓/QE 切项 · F/1-5 注入";
        } else {
            pill = f.arsenal.focus_native_active
                ? L"KIROSHI OPTICS // 义眼扫描已激活 · 原生专注联动"
                : L"KIROSHI OPTICS // 义眼扫描已激活";
        }
    }
    const float pw = clamp_f(d.measure_width(pill, d.fonts.ui_center_small.Get(), 560.0f * d.s) + 34.0f * d.s, 260.0f * d.s, 540.0f * d.s);
    const float ph = 22.0f * d.s;
    const float px = core_x + core_w * 0.5f - pw * 0.5f;
    const float py = (f.sonar_time >= 0.0f ? 42.0f : 14.0f) * d.s;
    d.draw_chamfer_panel(px, py, pw, ph, 5.0f * d.s, rgba(6, 15, 24, 0.86f), with_alpha(kcol, 0.65f), sa);
    d.set_color(kcol, sa);
    d.rt->FillRectangle(D2D1::RectF(px + 6.0f * d.s, py, px + 46.0f * d.s, py + 1.8f * d.s), d.brush);
    const float pulse = 0.55f + 0.45f * std::sin(f.anim_time_sec * 5.2f);
    d.set_color(rgba(75, 240, 168), pulse * sa);
    d.rt->FillEllipse(D2D1::Ellipse({px + 12.0f * d.s, py + ph * 0.5f}, 2.6f * d.s, 2.6f * d.s), d.brush);
    d.crisp_text(pill, d.fonts.ui_center_small.Get(),
                 D2D1::RectF(px + 16.0f * d.s, py, px + pw - 8.0f * d.s, py + ph),
                 rgba(182, 244, 255), sa);
}

inline int quickhack_row_count(const RenderArsenal& ar) noexcept {
    if (ar.hack_count >= 1 && ar.hack_count <= 5) return static_cast<int>(ar.hack_count);
    if (ar.hack_kind == 3) return 3;
    if (ar.hack_kind == 4 || ar.hack_kind == 5) return 2;
    return 5;
}

D2D1_RECT_F compute_quickhack_stack_rect(const RenderFrame& f, float s) noexcept {
    const float w = static_cast<float>(f.width);
    const float h = static_cast<float>(f.height);
    const float core_x = f.safe_left;
    const float core_w = f.safe_width > 100.0f ? f.safe_width : w;
    const float cockpit_res = (f.cockpit.anim > 0.05f ? 110.0f : 36.0f) * s;
    const int nrows = quickhack_row_count(f.arsenal);
    const float sw = 336.0f * s;
    const float sh = (42.0f + static_cast<float>(nrows) * 24.0f) * s;

    const D2D1_RECT_F card = compute_focus_card_rect(f, s);
    float sx = card.left;
    float sy = card.bottom + 6.0f * s;
    if (sy + sh > h - cockpit_res) {
        if (card.right + 8.0f * s + sw <= core_x + core_w - 10.0f * s) {
            sx = card.right + 8.0f * s;
            sy = card.top;
        } else if (card.left - 8.0f * s - sw >= core_x + 10.0f * s) {
            sx = card.left - 8.0f * s - sw;
            sy = card.top;
        } else {
            sy = std::max(38.0f * s, h - cockpit_res - sh);
        }
    }
    sx = clamp_f(sx, core_x + 10.0f * s, core_x + core_w - sw - 10.0f * s);
    sy = clamp_f(sy, 38.0f * s, h - sh - cockpit_res);
    return D2D1::RectF(sx, sy, sx + sw, sy + sh);
}

void draw_quickhack_stack(DrawCtx& d, const RenderFrame& f, const Palette& pal) noexcept {
    const auto& ar = f.arsenal;
    const float w = static_cast<float>(f.width);
    const float h = static_cast<float>(f.height);
    const int nrows = quickhack_row_count(ar);
    const D2D1_COLOR_F accent = (ar.hack_kind == 2) ? pal.vehicle
        : (ar.hack_kind == 3 ? rgba(66, 227, 255)
        : (ar.hack_kind == 4 ? rgba(75, 240, 168)
        : (ar.hack_kind == 5 ? rgba(255, 190, 61) : rgba(204, 118, 255))));

    // 1. 与信息卡完全共享显示逻辑（被动/主动扫描通用，无持枪限制）：赛博接入仓开启且锁定存活目标/载具/城市设施时同步展开
    const bool scan_on = (f.layer_flags & kLayerTargetScan) != 0;
    const float qha = (scan_on && f.has_focus != 0) ? clamp_f(f.focus_anim, 0.0f, 1.0f) : 0.0f;
    if (qha > 0.02f && ar.cyberdeck_enabled != 0 && ar.hack_kind != 0) {
        const D2D1_RECT_F r = compute_quickhack_stack_rect(f, d.s);
        const float sx = r.left, sy = r.top, sw = r.right - r.left, sh = r.bottom - r.top;
        const bool active_cursor = ar.scanner_open != 0;

        d.draw_chamfer_panel(sx, sy, sw, sh, 7.0f * d.s, rgba(9, 14, 22, 0.90f), with_alpha(accent, 0.56f), qha);
        d.set_color(accent, qha);
        d.rt->FillRectangle(D2D1::RectF(sx, sy + 7.0f * d.s, sx + 3.0f * d.s, sy + sh), d.brush);
        d.rt->FillRectangle(D2D1::RectF(sx + 7.0f * d.s, sy, sx + 56.0f * d.s, sy + 2.0f * d.s), d.brush);

        draw_protocol_icon(d, 56, sx + 17.0f * d.s, sy + 13.0f * d.s, 5.5f * d.s, accent, qha);
        const wchar_t* hdr = nullptr;
        switch (ar.hack_kind) {
            case 2: hdr = f.english ? L"CYBERDECK // VEHICLE HACKS" : L"赛博接入仓 // 载具远程接管"; break;
            case 3: hdr = f.english ? L"CITY GRID // CCTV CONTROL" : L"城市网联 // CCTV 监控接管"; break;
            case 4: hdr = f.english ? L"CITY GRID // ATM TERMINAL" : L"城市网联 // ATM 金融终端"; break;
            case 5: hdr = f.english ? L"CITY GRID // ALARM GATEWAY" : L"城市网联 // 安防警报网关"; break;
            default: hdr = f.english ? L"CYBERDECK // NEURAL HACKS" : L"赛博接入仓 // 义体神经入侵"; break;
        }
        d.crisp_text(hdr, d.fonts.mono_small.Get(),
                     D2D1::RectF(sx + 27.0f * d.s, sy + 4.0f * d.s, sx + sw - 104.0f * d.s, sy + 21.0f * d.s),
                     accent, qha);
        wchar_t key_hint_buf[32]{};
        if (active_cursor) {
            swprintf_s(key_hint_buf, L"↑↓/QE · F/1-%d", nrows);
        } else if (f.english) {
            swprintf_s(key_hint_buf, L"KEYS 1-%d", nrows);
        } else {
            swprintf_s(key_hint_buf, L"数字键 1-%d", nrows);
        }
        d.crisp_text(key_hint_buf, d.fonts.mono_right.Get(),
                     D2D1::RectF(sx + sw - 108.0f * d.s, sy + 4.0f * d.s, sx + sw - 10.0f * d.s, sy + 21.0f * d.s),
                     rgba(156, 178, 200), 0.92f * qha);

        const float row_h = 22.0f * d.s;
        const float row_gap = 2.0f * d.s;
        for (int i = 0; i < nrows; ++i) {
            const float ry = sy + 24.0f * d.s + static_cast<float>(i) * (row_h + row_gap);
            const bool up = (ar.hack_uploading != 0 && i == static_cast<int>(ar.hack_active_idx));
            const bool sel = up || (active_cursor && i == static_cast<int>(ar.hack_selected));

            const D2D1_RECT_F rr{sx + 9.0f * d.s, ry, sx + sw - 9.0f * d.s, ry + row_h};
            d.set_color(sel ? with_alpha(accent, 0.18f) : rgba(255, 255, 255, 0.042f), qha);
            d.rt->FillRectangle(rr, d.brush);
            if (up) {
                const float uw = (rr.right - rr.left) * clamp_f(ar.hack_upload_frac, 0.0f, 1.0f);
                d.set_color(with_alpha(accent, 0.34f), qha);
                d.rt->FillRectangle(D2D1::RectF(rr.left, rr.top, rr.left + uw, rr.bottom), d.brush);
            }
            if (sel) {
                d.set_color(accent, qha);
                d.rt->DrawRectangle(D2D1::RectF(snap(rr.left), snap(rr.top), snap(rr.right), snap(rr.bottom)), d.brush, 1.0f);
                d.rt->FillRectangle(D2D1::RectF(rr.left, rr.top, rr.left + 2.8f * d.s, rr.bottom), d.brush);
            }

            // [1]..[5] 快捷键徽章
            const D2D1_RECT_F kr{rr.left + 6.0f * d.s, ry + 3.5f * d.s, rr.left + 24.0f * d.s, ry + row_h - 3.5f * d.s};
            d.set_color(sel ? accent : with_alpha(accent, 0.22f), qha);
            d.rt->FillRectangle(kr, d.brush);
            wchar_t kb[4]{static_cast<wchar_t>(L'1' + i), L'\0'};
            d.crisp_text(kb, d.fonts.mono_center.Get(), kr, sel ? rgba(6, 12, 18) : rgba(226, 240, 255), qha, !sel);

            d.crisp_text(utf8_to_wide(ar.hack_names[i], sizeof(ar.hack_names[i])),
                         sel ? d.fonts.ui_med.Get() : d.fonts.ui_small.Get(),
                         D2D1::RectF(rr.left + 32.0f * d.s, ry, rr.right - 10.0f * d.s, ry + row_h),
                         sel ? rgba(255, 255, 255) : rgba(214, 228, 242), qha);
        }

        wchar_t foot_buf[96]{};
        if (active_cursor) {
            if (f.english) swprintf_s(foot_buf, L"ZERO-CLICK // ↑↓/QE SELECT · F OR 1-%d INSTANT CAST", nrows);
            else swprintf_s(foot_buf, L"零点击注入 // ↑↓/QE 切项 · F 或数字键 1-%d 一键直发", nrows);
        } else {
            if (f.english) swprintf_s(foot_buf, L"ZERO-CLICK // PRESS 1-%d TO INJECT INSTANTLY", nrows);
            else swprintf_s(foot_buf, L"零点击注入 // 按数字键 1-%d 直接释放对应黑客指令", nrows);
        }
        d.crisp_text(foot_buf, d.fonts.ui_tiny.Get(),
                     D2D1::RectF(sx + 10.0f * d.s, sy + sh - 16.0f * d.s, sx + sw - 10.0f * d.s, sy + sh - 2.0f * d.s),
                     rgba(128, 152, 176), 0.90f * qha, false);
    }

    // 2. 目标身上实时上传进度环（即使收起义眼也持续完成上传反馈）
    if (ar.hack_uploading != 0) {
        const float tx = clamp_f(ar.hack_target_sx, 0.08f, 0.92f) * w;
        const float ty = clamp_f(ar.hack_target_sy, 0.12f, 0.88f) * h;
        const float rad = 22.0f * d.s;
        d.set_color(rgba(6, 12, 20, 0.72f));
        d.rt->FillEllipse(D2D1::Ellipse({tx, ty}, rad + 2.0f * d.s, rad + 2.0f * d.s), d.brush);
        d.set_color(rgba(255, 255, 255, 0.18f));
        d.rt->DrawEllipse(D2D1::Ellipse({tx, ty}, rad, rad), d.brush, 2.0f * d.s);
        d.draw_arc(tx, ty, rad, -kPi * 0.5f, kPi * 2.0f * clamp_f(ar.hack_upload_frac, 0.0f, 1.0f),
                   accent, 2.6f * d.s, 0.98f);
        char pct_buf[16]{};
        std::snprintf(pct_buf, sizeof(pct_buf), "%d%%", static_cast<int>(clamp_f(ar.hack_upload_frac, 0.0f, 1.0f) * 100.0f + 0.5f));
        d.crisp_text(utf8_to_wide(pct_buf, sizeof(pct_buf)), d.fonts.mono_center.Get(),
                     D2D1::RectF(tx - rad, ty - 8.0f * d.s, tx + rad, ty + 8.0f * d.s), rgba(255, 255, 255));
        const auto lbl = utf8_to_wide(ar.hack_upload_label, sizeof(ar.hack_upload_label));
        if (!lbl.empty()) {
            const float lw = std::max(96.0f * d.s, d.measure_width(lbl, d.fonts.ui_center_tiny.Get(), 180.0f * d.s) + 16.0f * d.s);
            d.draw_chamfer_panel(tx - lw * 0.5f, ty + rad + 5.0f * d.s, lw, 17.0f * d.s, 4.0f * d.s,
                                 rgba(8, 14, 22, 0.88f), with_alpha(accent, 0.72f));
            d.crisp_text(lbl, d.fonts.ui_center_tiny.Get(),
                         D2D1::RectF(tx - lw * 0.5f, ty + rad + 5.0f * d.s, tx + lw * 0.5f, ty + rad + 22.0f * d.s), accent);
        }
    }

    // 3. 载具燃油过载引爆 1.8s 高对比度倒计时环
    if (ar.hack_detonate_rem > 0.0f) {
        const float tx = clamp_f(ar.hack_target_sx, 0.08f, 0.92f) * w;
        const float ty = clamp_f(ar.hack_target_sy, 0.12f, 0.88f) * h;
        const float rad = 28.0f * d.s;
        const float frac = clamp_f(ar.hack_detonate_rem / 1.8f, 0.0f, 1.0f);
        const float pulse = 0.70f + 0.30f * std::sin(f.anim_time_sec * 18.0f);
        const D2D1_COLOR_F dcol = rgba(255, 48, 76);
        d.draw_arc(tx, ty, rad, -kPi * 0.5f, kPi * 2.0f * frac, dcol, 3.0f * d.s, pulse);
        char dbuf[32]{};
        if (f.english) std::snprintf(dbuf, sizeof(dbuf), "DETONATE %.1fs", ar.hack_detonate_rem);
        else std::snprintf(dbuf, sizeof(dbuf), "过载引爆 %.1fs", ar.hack_detonate_rem);
        const auto dtxt = utf8_to_wide(dbuf, sizeof(dbuf));
        const float dw = 112.0f * d.s;
        d.draw_chamfer_panel(tx - dw * 0.5f, ty - rad - 22.0f * d.s, dw, 18.0f * d.s, 4.0f * d.s,
                             rgba(36, 8, 14, 0.92f), dcol, pulse);
        d.crisp_text(dtxt, d.fonts.ui_center_small.Get(),
                     D2D1::RectF(tx - dw * 0.5f, ty - rad - 22.0f * d.s, tx + dw * 0.5f, ty - rad - 4.0f * d.s),
                     rgba(255, 212, 220), pulse);
    }
}

void draw_smart_aim_hud(DrawCtx& d, const RenderFrame& f) noexcept {
    const auto& ar = f.arsenal;
    if (ar.aim_mode == 0 || ar.aim_locked == 0) return;
    const float w = static_cast<float>(f.width);
    const float h = static_cast<float>(f.height);
    const float cx = w * 0.5f;
    const float cy = h * 0.5f;
    const float bx = clamp_f(ar.aim_bone_sx, 0.02f, 0.98f) * w;
    const float by = clamp_f(ar.aim_bone_sy, 0.02f, 0.98f) * h;
    const D2D1_COLOR_F bcol = ar.aim_is_heart ? rgba(255, 190, 59) : rgba(255, 56, 92);

    // 1. 细腻虚线 FOV 锁锥环
    const float fov_r = clamp_f(ar.aim_fov_norm * h * 0.45f, 36.0f * d.s, 175.0f * d.s);
    constexpr int kDashes = 16;
    const float seg_step = (kPi * 2.0f) / static_cast<float>(kDashes);
    for (int i = 0; i < kDashes; ++i) {
        const float a0 = static_cast<float>(i) * seg_step + 0.06f;
        d.draw_arc(cx, cy, fov_r, a0, seg_step * 0.48f, bcol, 1.05f * d.s, 0.36f, false);
    }

    // 2. Smart-Link 弹道曲弧（从准星优雅弧线牵引至真实 3D 骨骼锁点）
    const float dist_px = std::hypot(bx - cx, by - cy);
    if (dist_px > 8.0f * d.s) {
        const float mx = (cx + bx) * 0.5f;
        const float my = (cy + by) * 0.5f;
        const float nx = -(by - cy) / dist_px;
        const float ny = (bx - cx) / dist_px;
        const float bow = std::min(28.0f * d.s, dist_px * 0.24f);
        const D2D1_POINT_2F ctrl{mx + nx * bow, my + ny * bow};
        ComPtr<ID2D1PathGeometry> geo;
        ComPtr<ID2D1GeometrySink> sink;
        if (SUCCEEDED(d.factory->CreatePathGeometry(&geo)) && SUCCEEDED(geo->Open(&sink))) {
            sink->BeginFigure({cx, cy}, D2D1_FIGURE_BEGIN_HOLLOW);
            sink->AddQuadraticBezier({ctrl, {bx, by}});
            sink->EndFigure(D2D1_FIGURE_END_OPEN);
            sink->Close();
            d.set_color(rgba(0, 0, 0, 0.65f));
            d.rt->DrawGeometry(geo.Get(), d.brush, 2.8f * d.s);
            d.set_color(bcol, 0.80f);
            d.rt->DrawGeometry(geo.Get(), d.brush, 1.3f * d.s);
        }
        // 沿弹道曲弧高速游走的光束脉冲点
        const float t = std::fmod(f.anim_time_sec * 2.4f, 1.0f);
        const float inv = 1.0f - t;
        const float px = inv * inv * cx + 2.0f * inv * t * ctrl.x + t * t * bx;
        const float py = inv * inv * cy + 2.0f * inv * t * ctrl.y + t * t * by;
        d.set_color(rgba(255, 255, 255), 0.92f);
        d.rt->FillEllipse(D2D1::Ellipse({px, py}, 2.1f * d.s, 2.1f * d.s), d.brush);
    }

    // 3. 3D 骨骼精准菱形锁标
    const float dr = 7.5f * d.s;
    const D2D1_POINT_2F dm[4]{{bx, by - dr}, {bx + dr, by}, {bx, by + dr}, {bx - dr, by}};
    draw_polygon(d, dm, 4, rgba(0, 0, 0, 0.82f), 3.0f * d.s, 0.0f, 0.85f);
    draw_polygon(d, dm, 4, bcol, 1.5f * d.s, 0.16f, 0.98f);
    d.crisp_line(bx - dr - 5.0f * d.s, by, bx - dr - 1.0f * d.s, by, bcol, 1.2f * d.s, 0.88f);
    d.crisp_line(bx + dr + 1.0f * d.s, by, bx + dr + 5.0f * d.s, by, bcol, 1.2f * d.s, 0.88f);
    d.set_color(rgba(255, 255, 255), 0.96f);
    d.rt->FillEllipse(D2D1::Ellipse({bx, by}, 1.8f * d.s, 1.8f * d.s), d.brush);

    // 4. 准星下方纤巧 Smart-Link 骨骼锁胶囊
    const auto pill_w_txt = utf8_to_wide(ar.aim_pill_text, sizeof(ar.aim_pill_text));
    if (!pill_w_txt.empty()) {
        const float pw = std::max(176.0f * d.s, d.measure_width(pill_w_txt, d.fonts.mono_small.Get(), 300.0f * d.s) + 34.0f * d.s);
        const float ph = 20.0f * d.s;
        const float px = cx - pw * 0.5f;
        const float py = cy + 28.0f * d.s;
        d.draw_chamfer_panel(px, py, pw, ph, 4.0f * d.s, rgba(10, 13, 20, 0.86f), with_alpha(bcol, 0.72f));
        draw_protocol_icon(d, 57, px + 13.0f * d.s, py + ph * 0.5f, 5.2f * d.s, bcol, 0.96f);
        d.crisp_text(pill_w_txt, d.fonts.mono_small.Get(),
                     D2D1::RectF(px + 23.0f * d.s, py, px + pw - 8.0f * d.s, py + ph), bcol, 0.98f);
    }
}

void draw_reflex_parry_hud(DrawCtx& d, const RenderFrame& f) noexcept {
    const auto& ar = f.arsenal;
    if (ar.parry_state == 0 || ar.parry_flash <= 0.01f) return;
    const float w = static_cast<float>(f.width);
    const float h = static_cast<float>(f.height);
    const float core_x = f.safe_left;
    const float core_w = f.safe_width > 100.0f ? f.safe_width : w;
    const float cx = core_x + core_w * 0.5f;
    const float pa = clamp_f(ar.parry_flash, 0.0f, 1.0f);
    const float pulse = 0.72f + 0.28f * std::sin(f.anim_time_sec * 4.4f);
    const D2D1_COLOR_F gcol = rgba(255, 206, 78);

    // 屏幕中下方沉浸式主角系统流状态栏（完全移出中心准星区；驾车仪表盘展开时自动避让上移）
    const float pw = 296.0f * d.s;
    const float ph = 34.0f * d.s;
    const float px = cx - pw * 0.5f;
    const float py = (f.cockpit.anim > 0.05f ? (h - 144.0f * d.s) : (h - 78.0f * d.s));

    d.draw_chamfer_panel(px, py, pw, ph, 6.0f * d.s, rgba(18, 13, 6, 0.88f), with_alpha(gcol, 0.74f), pa);
    d.set_color(gcol, pa);
    d.rt->FillRectangle(D2D1::RectF(px, py + 6.0f * d.s, px + 3.0f * d.s, py + ph), d.brush);
    d.rt->FillRectangle(D2D1::RectF(px + 6.0f * d.s, py, px + 50.0f * d.s, py + 1.6f * d.s), d.brush);

    // 左侧双弧偏转护盾微徽章
    const float ix = px + 21.0f * d.s;
    const float iy = py + ph * 0.5f;
    const float ir = 7.2f * d.s;
    d.draw_arc(ix, iy, ir, -kPi * 0.85f, kPi * 0.78f, gcol, 1.45f * d.s, pa * pulse, false);
    d.draw_arc(ix, iy, ir * 0.62f, kPi * 0.15f, kPi * 0.78f, rgba(255, 231, 160), 1.1f * d.s, pa * 0.80f, false);
    d.crisp_line(ix - ir * 0.42f, iy + ir * 0.42f, ix + ir * 0.45f, iy - ir * 0.45f,
                 rgba(255, 240, 196), 1.3f * d.s, pa, false);

    // 上行主角系统微标 + 下行固定沉浸宣言（固定宽度绝不跳字抖动）
    const wchar_t* tag = f.english ? L"NEURAL REFLEX // MELEE DEFENCE" : L"NEURAL REFLEX // 神经反射托管";
    d.crisp_text(tag, d.fonts.mono_tiny.Get(),
                 D2D1::RectF(px + 36.0f * d.s, py + 3.0f * d.s, px + pw - 22.0f * d.s, py + 16.0f * d.s),
                 gcol, pa * (0.86f * pulse), false);

    auto ptxt = utf8_to_wide(ar.parry_pill_text, sizeof(ar.parry_pill_text));
    if (ptxt.empty()) {
        ptxt = f.english ? L"EVASION PROTOCOL ACTIVE · AUTO-DEFLECT" : L"绝对闪避协议激活 · 近战自动偏转中";
    }
    d.crisp_text(ptxt, d.fonts.ui_med.Get(),
                 D2D1::RectF(px + 36.0f * d.s, py + 15.0f * d.s, px + pw - 22.0f * d.s, py + 32.0f * d.s),
                 rgba(255, 243, 207), pa);

    // 右侧呼吸状态点
    d.set_color(gcol, pa * pulse);
    d.rt->FillEllipse(D2D1::Ellipse({px + pw - 13.0f * d.s, py + ph * 0.5f}, 2.5f * d.s, 2.5f * d.s), d.brush);
}

// ============================================================================
// CyberMenu v5.0 Phase 1：AR 3D 路面发光导航箭头 + 声呐收集品/战利品 3D 信标 + 实时 CCTV 监控取景器
// ============================================================================

void draw_ar_gps(DrawCtx& d, const RenderFrame& f) noexcept {
    const auto& v5 = f.v5;
    if (v5.ar_active == 0) return;
    const float w = static_cast<float>(f.width);
    const float h = static_cast<float>(f.height);
    const D2D1_COLOR_F col = v5.ar_is_mission ? rgba(255, 62, 168) : rgba(56, 232, 255);
    const D2D1_COLOR_F hi_col = v5.ar_is_mission ? rgba(255, 198, 232) : rgba(214, 250, 255);
    const std::uint8_t cnt = std::min<std::uint8_t>(v5.ar_chevron_count, static_cast<std::uint8_t>(kMaxArChevrons));

    // 从远到近绘制透视发光路面箭头（带平滑流动波脉冲）
    const float wave = std::fmod(f.anim_time_sec * 3.8f, static_cast<float>(std::max<int>(cnt, 4)));
    for (int i = static_cast<int>(cnt) - 1; i >= 0; --i) {
        const auto& c = v5.chevrons[i];
        const float base_a = clamp_f(c.alpha, 0.0f, 1.0f);
        if (base_a <= 0.02f) continue;

        const float pulse_d = std::fabs(static_cast<float>(i) - wave);
        const float pulse = std::max(0.0f, 1.0f - pulse_d * 0.55f);
        const float a = clamp_f(base_a * (0.72f + 0.28f * pulse), 0.12f, 0.98f);
        const D2D1_POINT_2F p_left{c.left_x * w, c.left_y * h};
        const D2D1_POINT_2F p_tip{c.tip_x * w, c.tip_y * h};
        const D2D1_POINT_2F p_right{c.right_x * w, c.right_y * h};
        const D2D1_POINT_2F p_tail{c.tail_x * w, c.tail_y * h};

        const D2D1_POINT_2F quad[4]{p_left, p_tip, p_right, p_tail};
        // 外柔光层 + 填充本体 + 锐利亮边
        draw_polygon(d, quad, 4, col, 6.0f * d.s, 0.14f * a, 0.20f * a);
        draw_polygon(d, quad, 4, col, 2.2f * d.s, 0.24f * a + 0.14f * pulse * a, 0.92f * a);
        d.set_color(hi_col, (0.65f + 0.30f * pulse) * a);
        d.rt->DrawLine(p_left, p_tip, d.brush, 1.35f * d.s);
        d.rt->DrawLine(p_tip, p_right, d.brush, 1.35f * d.s);
    }

    // 急弯 >= 55° 悬空 AR 转向警示牌
    if (v5.ar_turn_dir >= 1 && v5.ar_turn_dir <= 3) {
        const float tx = clamp_f(v5.ar_turn_sx, 0.12f, 0.88f) * w;
        const float ty = clamp_f(v5.ar_turn_sy, 0.12f, 0.72f) * h - 30.0f * d.s;
        const float bw = 134.0f * d.s;
        const float bh = 30.0f * d.s;
        const float bx = tx - bw * 0.5f;
        const float by = ty - bh;
        const float pulse = 0.75f + 0.25f * std::sin(f.anim_time_sec * 7.0f);
        const D2D1_COLOR_F tcol = (v5.ar_turn_dir == 3) ? rgba(255, 92, 114) : col;

        d.draw_chamfer_panel(bx, by, bw, bh, 5.0f * d.s, rgba(8, 14, 22, 0.86f), with_alpha(tcol, 0.78f), pulse);
        d.set_color(tcol, pulse);
        d.rt->FillRectangle(D2D1::RectF(bx, by + 5.0f * d.s, bx + 3.0f * d.s, by + bh), d.brush);
        // 向下引线指向弯道位置
        d.crisp_line(tx, by + bh, tx, ty + 18.0f * d.s, tcol, 1.2f * d.s, 0.65f * pulse, false);
        d.set_color(tcol, 0.90f * pulse);
        d.rt->FillEllipse(D2D1::Ellipse({tx, ty + 18.0f * d.s}, 2.5f * d.s, 2.5f * d.s), d.brush);

        const wchar_t* dir_w = (v5.ar_turn_dir == 1)
            ? (f.english ? L"◀ LEFT" : L"◀ 左急弯")
            : (v5.ar_turn_dir == 2
                ? (f.english ? L"▶ RIGHT" : L"▶ 右急弯")
                : (f.english ? L"↶ U-TURN" : L"↶ 前方掉头"));
        wchar_t label_w[48]{};
        swprintf_s(label_w, L"%ls  %dm", dir_w, static_cast<int>(std::lround(v5.ar_turn_dist)));
        d.crisp_text(label_w, d.fonts.ui_med.Get(),
                     D2D1::RectF(bx + 10.0f * d.s, by + 1.0f * d.s, bx + bw - 8.0f * d.s, by + bh - 1.0f * d.s),
                     hi_col, 0.98f);
    }

    // 右下或中下精简 AR 路线遥测微标（含 x3GPS 激活标识）
    if (v5.ar_route_remaining_m >= 10.0f) {
        const float core_x = f.safe_left;
        const float core_w = f.safe_width > 100.0f ? f.safe_width : w;
        const float px = core_x + core_w * 0.5f - 96.0f * d.s;
        const float py = (f.cockpit.anim > 0.05f && f.v5_standalone_only == 0) ? (h - 122.0f * d.s) : (h - 56.0f * d.s);
        wchar_t nav_w[64]{};
        if (v5.ar_route_remaining_m >= 1000.0f) {
            swprintf_s(nav_w, L"%ls  %.2f km%ls",
                       v5.ar_is_mission ? L"MISSION AR" : L"AR NAV",
                       v5.ar_route_remaining_m * 0.001f,
                       v5.x3gps_active ? L" · x3GPS" : L"");
        } else {
            swprintf_s(nav_w, L"%ls  %.0f m%ls",
                       v5.ar_is_mission ? L"MISSION AR" : L"AR NAV",
                       v5.ar_route_remaining_m,
                       v5.x3gps_active ? L" · x3GPS" : L"");
        }
        d.draw_chamfer_panel(px, py, 192.0f * d.s, 19.0f * d.s, 4.0f * d.s,
                             rgba(8, 14, 22, 0.78f), with_alpha(col, 0.52f), 0.92f);
        d.crisp_text(nav_w, d.fonts.mono_center.Get(),
                     D2D1::RectF(px, py, px + 192.0f * d.s, py + 19.0f * d.s), col, 0.95f);
    }
}

void draw_sonar_loot(DrawCtx& d, const RenderFrame& f) noexcept {
    const auto& v5 = f.v5;
    const float la = clamp_f(f.v5_loot_alpha, 0.0f, 1.0f);
    if (la <= 0.01f || v5.loot_count == 0) return;
    const float w = static_cast<float>(f.width);
    const float h = static_cast<float>(f.height);
    const std::uint32_t cnt = std::min(v5.loot_count, kMaxLootBeacons);

    for (std::uint32_t i = 0; i < cnt; ++i) {
        const auto& b = v5.loot[i];
        if (b.on_screen == 0) continue;
        const float bx = b.sx * w;
        const float by = b.sy * h;
        const D2D1_COLOR_F col = (b.category == 0) ? rgba(255, 118, 84)   // 武器弹药
            : (b.category == 1 ? rgba(255, 214, 78)                        // 收集品
            : (b.category == 2 ? rgba(75, 240, 168)                        // 补给品
            : (b.category == 3 ? rgba(84, 224, 255)                        // 情报读物
            : (b.category == 4 ? rgba(212, 118, 255)                       // 贵重珠宝
            : rgba(216, 230, 244)))));

        const float pulse = 0.80f + 0.20f * std::sin(f.anim_time_sec * 5.0f + static_cast<float>(i) * 0.7f);
        const float a = la * pulse;
        const float dr = 6.2f * d.s;
        const D2D1_POINT_2F dm[4]{{bx, by - dr}, {bx + dr, by}, {bx, by + dr}, {bx - dr, by}};
        draw_polygon(d, dm, 4, rgba(0, 0, 0, 0.76f), 2.4f * d.s, 0.35f * a, 0.75f * a);
        draw_polygon(d, dm, 4, col, 1.4f * d.s, 0.24f * a, 0.96f * a);
        d.set_color(rgba(255, 255, 255), 0.92f * a);
        d.rt->FillEllipse(D2D1::Ellipse({bx, by}, 1.7f * d.s, 1.7f * d.s), d.brush);

        // 纤细光柱上延 + 物品名称与距离胶囊
        const float tag_y = by - 25.0f * d.s;
        d.crisp_line(bx, by - dr, bx, tag_y + 15.0f * d.s, col, 1.0f * d.s, 0.65f * a, false);

        char txt[64]{};
        if (b.name[0] != '\0') {
            std::snprintf(txt, sizeof(txt), "%s · %.0fm", b.name, b.dist);
        } else {
            std::snprintf(txt, sizeof(txt), "LOOT · %.0fm", b.dist);
        }
        const auto wtxt = utf8_to_wide(txt, sizeof(txt));
        const float tw = clamp_f(d.measure_width(wtxt, d.fonts.ui_center_tiny.Get(), 168.0f * d.s) + 12.0f * d.s, 58.0f * d.s, 174.0f * d.s);
        d.draw_chamfer_panel(bx - tw * 0.5f, tag_y, tw, 15.5f * d.s, 3.0f * d.s,
                             rgba(8, 13, 20, 0.82f), with_alpha(col, 0.62f), a);
        d.crisp_text(wtxt, d.fonts.ui_center_tiny.Get(),
                     D2D1::RectF(bx - tw * 0.5f, tag_y, bx + tw * 0.5f, tag_y + 15.5f * d.s), col, a);
    }
}

void draw_cctv_viewfinder(DrawCtx& d, const RenderFrame& f) noexcept {
    const auto& v5 = f.v5;
    const float w = static_cast<float>(f.width);
    const float h = static_cast<float>(f.height);
    const float core_x = f.safe_left;
    const float core_w = f.safe_width > 100.0f ? f.safe_width : w;

    // 即使未进入 CCTV 实时画面，若 35m 广域电子干扰生效，顶部显示精巧干扰倒计时胶囊（自动避让觉醒横幅与主动扫描顶栏）
    if (v5.jam_active != 0 && v5.jam_remaining_sec > 0.1f && v5.cctv_active == 0) {
        const float pw = 232.0f * d.s;
        const float ph = 20.0f * d.s;
        const float px = core_x + core_w * 0.5f - pw * 0.5f;
        const float py = (f.awakening.active != 0 ? 128.0f : (f.arsenal.scanner_anim > 0.05f ? 44.0f : 16.0f)) * d.s;
        const D2D1_COLOR_F jcol = rgba(255, 190, 61);
        d.draw_chamfer_panel(px, py, pw, ph, 4.0f * d.s, rgba(22, 15, 6, 0.84f), with_alpha(jcol, 0.72f), 0.95f);
        wchar_t jb[64]{};
        if (f.english) swprintf_s(jb, L"ECM JAMMER 35M · %.1fs", v5.jam_remaining_sec);
        else swprintf_s(jb, L"广域电子干扰 35m · 剩余 %.1fs", v5.jam_remaining_sec);
        d.crisp_text(jb, d.fonts.mono_center.Get(), D2D1::RectF(px, py, px + pw, py + ph), jcol, 0.98f);
    }

    if (v5.cctv_active == 0) return;

    const D2D1_COLOR_F cyan = rgba(66, 227, 255);
    const D2D1_COLOR_F red = rgba(255, 58, 86);
    const float m = 28.0f * d.s;
    const float fx0 = core_x + m;
    const float fx1 = core_x + core_w - m;
    const float fy0 = m;
    const float fy1 = h - m;
    const float cl = 34.0f * d.s;

    // 极轻边缘暗角 + 四角摄像机取景 L 型框
    d.set_color(rgba(4, 14, 22, 0.16f));
    d.rt->FillRectangle(D2D1::RectF(0.0f, 0.0f, w, fy0), d.brush);
    d.rt->FillRectangle(D2D1::RectF(0.0f, fy1, w, h), d.brush);

    d.crisp_line(fx0, fy0, fx0 + cl, fy0, cyan, 2.0f * d.s, 0.88f, false);
    d.crisp_line(fx0, fy0, fx0, fy0 + cl, cyan, 2.0f * d.s, 0.88f, false);
    d.crisp_line(fx1 - cl, fy0, fx1, fy0, cyan, 2.0f * d.s, 0.88f, false);
    d.crisp_line(fx1, fy0, fx1, fy0 + cl, cyan, 2.0f * d.s, 0.88f, false);
    d.crisp_line(fx0, fy1, fx0 + cl, fy1, cyan, 2.0f * d.s, 0.88f, false);
    d.crisp_line(fx0, fy1 - cl, fx0, fy1, cyan, 2.0f * d.s, 0.88f, false);
    d.crisp_line(fx1 - cl, fy1, fx1, fy1, cyan, 2.0f * d.s, 0.88f, false);
    d.crisp_line(fx1, fy1 - cl, fx1, fy1, cyan, 2.0f * d.s, 0.88f, false);

    // 中心轻细取景十字
    const float cx = w * 0.5f, cy = h * 0.5f;
    d.crisp_line(cx - 18.0f * d.s, cy, cx - 6.0f * d.s, cy, cyan, 1.1f * d.s, 0.65f, false);
    d.crisp_line(cx + 6.0f * d.s, cy, cx + 18.0f * d.s, cy, cyan, 1.1f * d.s, 0.65f, false);
    d.crisp_line(cx, cy - 18.0f * d.s, cx, cy - 6.0f * d.s, cyan, 1.1f * d.s, 0.65f, false);
    d.crisp_line(cx, cy + 6.0f * d.s, cx, cy + 18.0f * d.s, cyan, 1.1f * d.s, 0.65f, false);

    // 左上角 REC 脉冲与摄像头编号（保持高辨识度红色脉动不熄灭）
    const float blink = 0.68f + 0.32f * std::sin(f.anim_time_sec * 5.2f);
    const float pill_w = 224.0f * d.s;
    const float pill_h = 26.0f * d.s;
    d.draw_chamfer_panel(fx0 + 12.0f * d.s, fy0 + 10.0f * d.s, pill_w, pill_h, 5.0f * d.s,
                         rgba(6, 12, 20, 0.86f), with_alpha(cyan, 0.66f), 0.96f);
    d.set_color(red, blink);
    d.rt->FillEllipse(D2D1::Ellipse({fx0 + 26.0f * d.s, fy0 + 23.0f * d.s}, 4.2f * d.s, 4.2f * d.s), d.brush);
    auto tag_w = utf8_to_wide(v5.cctv_tag, sizeof(v5.cctv_tag));
    if (tag_w.empty()) tag_w = L"CAM-LIVE";
    wchar_t rec_w[64]{};
    swprintf_s(rec_w, L"REC · %ls · LIVE FEED", tag_w.c_str());
    d.crisp_text(rec_w, d.fonts.mono_small.Get(),
                 D2D1::RectF(fx0 + 36.0f * d.s, fy0 + 10.0f * d.s, fx0 + 12.0f * d.s + pill_w - 8.0f * d.s, fy0 + 36.0f * d.s),
                 rgba(232, 246, 255), 0.98f);

    // 右上角云台角度与光学焦距遥测
    const float tel_w = 248.0f * d.s;
    d.draw_chamfer_panel(fx1 - tel_w - 12.0f * d.s, fy0 + 10.0f * d.s, tel_w, pill_h, 5.0f * d.s,
                         rgba(6, 12, 20, 0.86f), with_alpha(cyan, 0.56f), 0.94f);
    wchar_t tel_buf[80]{};
    swprintf_s(tel_buf, L"AZM %03.0f° · ELV %+03.0f° · FOV %.0f°",
               v5.cctv_yaw_deg, v5.cctv_pitch_deg, v5.cctv_fov);
    d.crisp_text(tel_buf, d.fonts.mono_center.Get(),
                 D2D1::RectF(fx1 - tel_w - 12.0f * d.s, fy0 + 10.0f * d.s, fx1 - 12.0f * d.s, fy0 + 36.0f * d.s),
                 cyan, 0.96f);

    // 底部操作指南条
    const float bar_w = 430.0f * d.s;
    const float bar_h = 24.0f * d.s;
    const float bx = core_x + core_w * 0.5f - bar_w * 0.5f;
    const float by = fy1 - bar_h - 10.0f * d.s;
    d.draw_chamfer_panel(bx, by, bar_w, bar_h, 5.0f * d.s, rgba(6, 12, 20, 0.88f), with_alpha(cyan, 0.62f), 0.96f);
    const wchar_t* hint = f.english
        ? L"ARROWS / WASD PAN & TILT · Q/E OR +/- ZOOM · ESC EXIT FEED"
        : L"方向键 / WASD 云台旋转 · Q/E 或 +/- 光学变焦 · ESC 退出监控";
    d.crisp_text(hint, d.fonts.ui_center_small.Get(), D2D1::RectF(bx, by, bx + bar_w, by + bar_h),
                 rgba(218, 240, 255), 0.96f);
}

void draw_world_scene(DrawCtx& d, const RenderFrame& f) noexcept {
    const Palette pal = theme_palette(f.theme);
    draw_ar_gps(d, f);
    if (f.v5_standalone_only == 0) {
        draw_kiroshi_scanner_backdrop(d, f, pal);
        draw_sonar_wave(d, f, pal);
        draw_sonar_loot(d, f);
        draw_entities(d, f, pal);
        draw_wings(d, f, pal);
        draw_neural_os_rack(d, f, pal);
        draw_hud_notices(d, f);
        draw_world_bar(d, f, pal);
        draw_cyber_cockpit(d, f, pal);
        draw_focus_card(d, f, pal);
        draw_quickhack_stack(d, f, pal);
        draw_protocol_awakening(d, f);
        draw_clear_toast(d, f);
        draw_smart_aim_hud(d, f);
        draw_reflex_parry_hud(d, f);
        draw_animated_reticle(d, f, pal);
    }
    draw_v5_grapple_hud(d, f, pal);
    draw_v5_superman_hud(d, f, pal);
    draw_v5_tactical_hud(d, f, pal);
    draw_cctv_viewfinder(d, f);
}

// ============================================================================
// 精确脏矩形边界计算（保证局部刷新零残影、240Hz 低 CPU 占用）
// ============================================================================

inline RECT empty_rect() noexcept {
    return {INT_MAX, INT_MAX, INT_MIN, INT_MIN};
}

inline bool rect_empty(const RECT& r) noexcept {
    return r.left >= r.right || r.top >= r.bottom;
}

inline void expand_rect(RECT& dst, float x0, float y0, float x1, float y1, float pad = 4.0f) noexcept {
    const LONG l = static_cast<LONG>(std::floor(x0 - pad));
    const LONG t = static_cast<LONG>(std::floor(y0 - pad));
    const LONG r = static_cast<LONG>(std::ceil(x1 + pad));
    const LONG b = static_cast<LONG>(std::ceil(y1 + pad));
    if (l < dst.left) dst.left = l;
    if (t < dst.top) dst.top = t;
    if (r > dst.right) dst.right = r;
    if (b > dst.bottom) dst.bottom = b;
}

inline RECT union_rects(const RECT& a, const RECT& b) noexcept {
    if (rect_empty(a)) return b;
    if (rect_empty(b)) return a;
    return {std::min(a.left, b.left), std::min(a.top, b.top),
            std::max(a.right, b.right), std::max(a.bottom, b.bottom)};
}

inline RECT clamp_rect(const RECT& r, std::uint32_t w, std::uint32_t h) noexcept {
    if (rect_empty(r)) return {0, 0, 0, 0};
    return {
        clamp_val<LONG>(r.left, 0, static_cast<LONG>(w)),
        clamp_val<LONG>(r.top, 0, static_cast<LONG>(h)),
        clamp_val<LONG>(r.right, 0, static_cast<LONG>(w)),
        clamp_val<LONG>(r.bottom, 0, static_cast<LONG>(h)),
    };
}

RECT compute_world_dynamic_bounds(const RenderFrame& f, float s) noexcept {
    const float w = static_cast<float>(f.width);
    const float h = static_cast<float>(f.height);
    // 声呐全屏波、Kiroshi 全屏义眼光学滤镜或实时 CCTV 取景器期间直接全屏覆盖确保零残影
    if (f.sonar_time >= 0.0f || f.arsenal.scanner_anim > 0.01f || f.v5.cctv_active != 0) {
        return {0, 0, static_cast<LONG>(f.width), static_cast<LONG>(f.height)};
    }

    RECT box = empty_rect();
    const std::uint32_t count = std::min(f.target_count, max_targets);
    const bool scan_on = (f.layer_flags & kLayerTargetScan) != 0;

    for (std::uint32_t i = 0; i < count; ++i) {
        const auto& t = f.targets[i];
        if ((t.flags & kFlagOnScreen) == 0) continue;
        const bool is_focused = scan_on && (t.is_focused != 0);
        if (passive_display_mode(t, f, false) == 0 && !is_focused) continue;
        const TargetBox tb = compute_target_box(t, w, h);
        // 预留 160ms 收束角框外扩 (+12px) 与光学游标刻度余量，确保零残影
        expand_rect(box, tb.left - 30.0f * s, tb.top - 40.0f * s, tb.right + 205.0f * s, tb.bottom + 26.0f * s, 8.0f);
        if ((t.flags & kFlagConeValid) != 0 && f.npc_esp_mode != kEspFilterOff && (f.layer_flags & kLayerCones) != 0) {
            for (int k = 0; k < 6; ++k) {
                expand_rect(box, t.cone_x[k] * w, t.cone_y[k] * h, t.cone_x[k] * w, t.cone_y[k] * h, 6.0f);
            }
        }
    }

    if (scan_on && f.has_focus != 0 && f.focus_anim > 0.01f) {
        const D2D1_RECT_F cr = compute_focus_card_rect(f, s);
        expand_rect(box, cr.left, cr.top, cr.right, cr.bottom, 14.0f);
        if (f.arsenal.cyberdeck_enabled != 0 && f.arsenal.hack_kind != 0) {
            const D2D1_RECT_F qr = compute_quickhack_stack_rect(f, s);
            expand_rect(box, qr.left, qr.top, qr.right, qr.bottom, 14.0f);
        }
        if (f.anchor_mode == kAnchorTarget) {
            expand_rect(box, f.focus_screen_x * w - 48.0f * s, f.focus_screen_top * h - 16.0f * s,
                        f.focus_screen_x * w + 48.0f * s, f.focus_screen_bottom * h + 16.0f * s, 10.0f);
        }
    }

    if (compute_reticle_alpha(f) > 0.01f || f.veh_dwell_charging != 0) {
        expand_rect(box, w * 0.5f - 74.0f * s, h * 0.5f - 62.0f * s, w * 0.5f + 168.0f * s, h * 0.5f + 62.0f * s, 10.0f);
    }

    if ((f.layer_flags & kLayerCockpit) != 0 && f.cockpit.anim > 0.01f) {
        const D2D1_RECT_F ckr = compute_cockpit_rect(f, s);
        expand_rect(box, ckr.left, ckr.top, ckr.right, ckr.bottom, 12.0f);
    }

    const float core_x = f.safe_left;
    const float core_w = f.safe_width > 100.0f ? f.safe_width : w;
    const bool is_wide = core_x >= 180.0f * s;
    const float panel_w = is_wide ? std::min(256.0f * s, core_x - 24.0f * s) : 226.0f * s;
    const float lx = is_wide ? (core_x - panel_w - 14.0f * s) : 16.0f * s;
    const float rx = is_wide ? (core_x + core_w + 14.0f * s) : (w - panel_w - 16.0f * s);

    if ((f.layer_flags & kLayerWings) != 0) {
        // 左翼含动态高度与扫光；右翼上方预留警灯爆闪外溢光晕 (-38*s / ±48*s) 确保零残影
        expand_rect(box, lx - 6.0f * s, 26.0f * s, lx + panel_w + 6.0f * s, h * 0.88f, 10.0f);
        expand_rect(box, rx - 52.0f * s, 2.0f * s, rx + panel_w + 52.0f * s, h * 0.88f, 10.0f);
    }

    if ((f.layer_flags & kLayerSysCore) != 0 && f.sys_style != kSysStyleAwakeOnly &&
        f.mod_rack_alpha > 0.02f && f.mod_rack_h >= 3.0f) {
        expand_rect(box, lx - 6.0f * s, 26.0f * s, lx + panel_w + 6.0f * s, h * 0.90f, 10.0f);
    }

    if ((f.layer_flags & kLayerHudNotify) != 0 && f.hud_notice_count > 0) {
        expand_rect(box, rx - 10.0f * s, 26.0f * s, rx + panel_w + 30.0f * s, h * 0.90f, 10.0f);
    }

    if ((f.layer_flags & kLayerHudNotify) != 0 && f.awakening.active != 0) {
        const float cx = core_x + core_w * 0.5f;
        expand_rect(box, cx - 255.0f * s, 6.0f * s, cx + 255.0f * s, 178.0f * s, 12.0f);
    }

    if ((f.layer_flags & kLayerWorldBar) != 0) {
        const float wb_l = is_wide ? std::max(14.0f * s, core_x - 270.0f * s) : 16.0f * s;
        const float wb_r = is_wide ? std::min(w - 14.0f * s, core_x + core_w + 270.0f * s) : (w - 16.0f * s);
        expand_rect(box, wb_l, h - 38.0f * s, wb_r, h, 6.0f);
    }

    if ((f.layer_flags & kLayerClearToast) != 0 && f.clear_toast_age >= 0.0f) {
        expand_rect(box, w * 0.5f - 160.0f * s, 8.0f * s, w * 0.5f + 160.0f * s, 94.0f * s, 8.0f);
    }

    if (f.arsenal.aim_mode != 0 && f.arsenal.aim_locked != 0) {
        const float fov_r = clamp_f(f.arsenal.aim_fov_norm * h * 0.45f, 36.0f * s, 175.0f * s) + 20.0f * s;
        expand_rect(box, w * 0.5f - fov_r, h * 0.5f - fov_r, w * 0.5f + fov_r, h * 0.5f + fov_r, 12.0f);
        expand_rect(box, f.arsenal.aim_bone_sx * w - 26.0f * s, f.arsenal.aim_bone_sy * h - 26.0f * s,
                    f.arsenal.aim_bone_sx * w + 26.0f * s, f.arsenal.aim_bone_sy * h + 26.0f * s, 10.0f);
        expand_rect(box, w * 0.5f - 170.0f * s, h * 0.5f + 20.0f * s, w * 0.5f + 170.0f * s, h * 0.5f + 60.0f * s, 8.0f);
    }

    if (f.arsenal.parry_state != 0 && f.arsenal.parry_flash > 0.01f) {
        const float pcx = core_x + core_w * 0.5f;
        const float ptop = (f.cockpit.anim > 0.05f ? (h - 144.0f * s) : (h - 78.0f * s));
        expand_rect(box, pcx - 156.0f * s, ptop - 6.0f * s, pcx + 156.0f * s, ptop + 42.0f * s, 10.0f);
    }

    if (f.arsenal.hack_uploading != 0 || f.arsenal.hack_detonate_rem > 0.0f) {
        const float hx = clamp_f(f.arsenal.hack_target_sx, 0.08f, 0.92f) * w;
        const float hy = clamp_f(f.arsenal.hack_target_sy, 0.12f, 0.88f) * h;
        expand_rect(box, hx - 110.0f * s, hy - 72.0f * s, hx + 110.0f * s, hy + 72.0f * s, 10.0f);
    }

    // CyberMenu v5.0 Phase 1：AR 3D 路面导航箭头、急弯提示牌、声呐战利品信标与广域干扰胶囊边界
    if (f.v5.ar_active != 0) {
        const std::uint8_t ac = std::min<std::uint8_t>(f.v5.ar_chevron_count, static_cast<std::uint8_t>(kMaxArChevrons));
        for (std::uint8_t i = 0; i < ac; ++i) {
            const auto& c = f.v5.chevrons[i];
            const float x0 = std::min({c.left_x, c.tip_x, c.right_x, c.tail_x}) * w;
            const float x1 = std::max({c.left_x, c.tip_x, c.right_x, c.tail_x}) * w;
            const float y0 = std::min({c.left_y, c.tip_y, c.right_y, c.tail_y}) * h;
            const float y1 = std::max({c.left_y, c.tip_y, c.right_y, c.tail_y}) * h;
            expand_rect(box, x0 - 12.0f * s, y0 - 12.0f * s, x1 + 12.0f * s, y1 + 12.0f * s, 8.0f);
        }
        if (f.v5.ar_turn_dir >= 1 && f.v5.ar_turn_dir <= 3) {
            const float tx = clamp_f(f.v5.ar_turn_sx, 0.12f, 0.88f) * w;
            const float ty = clamp_f(f.v5.ar_turn_sy, 0.12f, 0.72f) * h;
            expand_rect(box, tx - 80.0f * s, ty - 70.0f * s, tx + 80.0f * s, ty + 28.0f * s, 8.0f);
        }
        if (f.v5.ar_route_remaining_m >= 10.0f) {
            const float pcx = core_x + core_w * 0.5f;
            expand_rect(box, pcx - 104.0f * s, h - 130.0f * s, pcx + 104.0f * s, h - 30.0f * s, 8.0f);
        }
    }
    if (f.v5_standalone_only == 0 && f.v5_loot_alpha > 0.01f && f.v5.loot_count > 0) {
        const std::uint32_t lc = std::min(f.v5.loot_count, kMaxLootBeacons);
        for (std::uint32_t i = 0; i < lc; ++i) {
            const auto& b = f.v5.loot[i];
            if (b.on_screen == 0) continue;
            const float bx = b.sx * w, by = b.sy * h;
            expand_rect(box, bx - 94.0f * s, by - 34.0f * s, bx + 94.0f * s, by + 16.0f * s, 6.0f);
        }
    }
    if (f.v5.jam_active != 0 && f.v5.jam_remaining_sec > 0.1f) {
        const float pcx = core_x + core_w * 0.5f;
        expand_rect(box, pcx - 124.0f * s, 10.0f * s, pcx + 124.0f * s, 158.0f * s, 6.0f);
    }
    expand_v5_ext_bounds(f, s, box);

    return clamp_rect(box, f.width, f.height);
}

bool is_game_foreground(HWND game) noexcept {
    if (!game || !IsWindow(game) || IsIconic(game) || !IsWindowVisible(game)) return false;
    const HWND fg = GetForegroundWindow();
    if (!fg) return false;
    if (fg == game) return true;
    DWORD game_pid = 0, fg_pid = 0;
    GetWindowThreadProcessId(game, &game_pid);
    GetWindowThreadProcessId(fg, &fg_pid);
    return game_pid != 0 && game_pid == fg_pid;
}

struct LayeredSurface {
    HWND hwnd{};
    HDC mem_dc{};
    HBITMAP dib{};
    HGDIOBJ old_bmp{};
    void* bits{};
    std::uint32_t width{};
    std::uint32_t height{};
    std::int32_t placed_x{INT_MIN};
    std::int32_t placed_y{INT_MIN};
    bool visible{};
    bool needs_full_upload{true};
    ComPtr<ID2D1DCRenderTarget> rt;
    ComPtr<ID2D1SolidColorBrush> brush;

    void release_dib() noexcept {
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
        width = 0;
        height = 0;
        needs_full_upload = true;
    }

    void hide() noexcept {
        if (hwnd && visible) ShowWindow(hwnd, SW_HIDE);
        visible = false;
        placed_x = INT_MIN;
        placed_y = INT_MIN;
        needs_full_upload = true;
    }

    void destroy_all() noexcept {
        hide();
        release_dib();
        if (hwnd) {
            DestroyWindow(hwnd);
            hwnd = nullptr;
        }
    }

    bool ensure_dib(ID2D1Factory* factory, std::uint32_t w, std::uint32_t h) noexcept {
        if (w == 0 || h == 0 || !factory) return false;
        if (width == w && height == h && mem_dc && dib && bits && rt && brush) return true;
        release_dib();

        HDC screen = GetDC(nullptr);
        if (!screen) return false;
        mem_dc = CreateCompatibleDC(screen);
        ReleaseDC(nullptr, screen);
        if (!mem_dc) return false;

        BITMAPINFO bmi{};
        bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
        bmi.bmiHeader.biWidth = static_cast<LONG>(w);
        bmi.bmiHeader.biHeight = -static_cast<LONG>(h);
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;

        dib = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &bits, nullptr, 0);
        if (!dib || !bits) {
            release_dib();
            return false;
        }
        old_bmp = SelectObject(mem_dc, dib);

        const auto props = D2D1::RenderTargetProperties(
            D2D1_RENDER_TARGET_TYPE_SOFTWARE,
            D2D1::PixelFormat(DXGI_FORMAT_B8G8R8A8_UNORM, D2D1_ALPHA_MODE_PREMULTIPLIED),
            96.0f, 96.0f, D2D1_RENDER_TARGET_USAGE_NONE, D2D1_FEATURE_LEVEL_DEFAULT);
        if (FAILED(factory->CreateDCRenderTarget(&props, &rt)) ||
            FAILED(rt->CreateSolidColorBrush(rgba(255, 255, 255), &brush))) {
            release_dib();
            return false;
        }
        std::memset(bits, 0, static_cast<std::size_t>(w) * h * 4);
        width = w;
        height = h;
        needs_full_upload = true;
        return true;
    }

    bool ensure_window(HINSTANCE instance, WNDPROC wnd_proc) noexcept {
        if (hwnd) return true;
        WNDCLASSW wc{};
        wc.lpfnWndProc = wnd_proc;
        wc.hInstance = instance;
        wc.lpszClassName = kWindowClass;
        if (!RegisterClassW(&wc) && GetLastError() != ERROR_CLASS_ALREADY_EXISTS) return false;
        constexpr DWORD ex = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE |
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
        hwnd = CreateWindowExW(ex, kWindowClass, L"", WS_POPUP, 0, 0, 1, 1, nullptr, nullptr, instance, nullptr);
        return hwnd != nullptr;
    }

    bool begin_draw() noexcept {
        if (!rt || !mem_dc || width == 0 || height == 0) return false;
        const RECT full{0, 0, static_cast<LONG>(width), static_cast<LONG>(height)};
        if (FAILED(rt->BindDC(mem_dc, &full))) return false;
        rt->BeginDraw();
        rt->SetTransform(D2D1::Matrix3x2F::Identity());
        rt->SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        rt->SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        return true;
    }

    bool end_draw() noexcept {
        const auto hr = rt->EndDraw();
        if (hr == D2DERR_RECREATE_TARGET) {
            brush.Reset();
            rt.Reset();
            needs_full_upload = true;
            return false;
        }
        return SUCCEEDED(hr);
    }

    bool commit(std::int32_t screen_x, std::int32_t screen_y, const RECT* dirty) noexcept {
        if (!hwnd || !mem_dc || width == 0 || height == 0) return false;
        const bool moved = (placed_x != screen_x || placed_y != screen_y);
        const bool full = needs_full_upload || moved || dirty == nullptr;

        BLENDFUNCTION blend{};
        blend.BlendOp = AC_SRC_OVER;
        blend.SourceConstantAlpha = 255;
        blend.AlphaFormat = AC_SRC_ALPHA;

        POINT dst_pt{screen_x, screen_y};
        SIZE dst_sz{static_cast<LONG>(width), static_cast<LONG>(height)};
        POINT src_pt{0, 0};

        if (!full) {
            RECT clamped = clamp_rect(*dirty, width, height);
            if (rect_empty(clamped)) return true;
            UPDATELAYEREDWINDOWINFO info{};
            info.cbSize = sizeof(info);
            info.pptDst = &dst_pt;
            info.psize = &dst_sz;
            info.hdcSrc = mem_dc;
            info.pptSrc = &src_pt;
            info.pblend = &blend;
            info.dwFlags = ULW_ALPHA;
            info.prcDirty = &clamped;
            if (UpdateLayeredWindowIndirect(hwnd, &info) != 0) return true;
        }

        UPDATELAYEREDWINDOWINFO full_info{};
        full_info.cbSize = sizeof(full_info);
        full_info.pptDst = &dst_pt;
        full_info.psize = &dst_sz;
        full_info.hdcSrc = mem_dc;
        full_info.pptSrc = &src_pt;
        full_info.pblend = &blend;
        full_info.dwFlags = ULW_ALPHA;
        if (UpdateLayeredWindowIndirect(hwnd, &full_info) == 0) return false;
        placed_x = screen_x;
        placed_y = screen_y;
        needs_full_upload = false;
        return true;
    }
};

struct LiveRenderer {
    HINSTANCE instance{};
    ComPtr<ID2D1Factory> d2d_factory;
    ComPtr<IDWriteFactory> dwrite;
    FontSet fonts{};
    LayeredSurface surface{};
    HWND owner{};
    HWND last_anchor{};
    ULONGLONG last_present{};
    RECT prev_dynamic{};
    bool watchdog_armed{};
    bool win32_active{};

    void hide() noexcept {
        surface.hide();
        win32_active = false;
        last_anchor = nullptr;
        prev_dynamic = empty_rect();
    }

    void reset() noexcept {
        hide();
        if (surface.hwnd && watchdog_armed) {
            KillTimer(surface.hwnd, kWatchdogTimer);
            watchdog_armed = false;
        }
        surface.destroy_all();
        owner = nullptr;
        last_present = 0;
    }

    bool ensure_factories() noexcept {
        if (!d2d_factory && FAILED(D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, d2d_factory.GetAddressOf()))) {
            return false;
        }
        if (!dwrite && FAILED(DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED, __uuidof(IDWriteFactory),
                                                  reinterpret_cast<IUnknown**>(dwrite.GetAddressOf())))) {
            return false;
        }
        return true;
    }

    static LRESULT CALLBACK window_proc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) noexcept {
        switch (msg) {
            case WM_NCHITTEST: return HTTRANSPARENT;
            case WM_MOUSEACTIVATE: return MA_NOACTIVATE;
            case WM_ERASEBKGND: return 1;
            case WM_TIMER:
                if (wp == kWatchdogTimer) {
                    if (auto* self = reinterpret_cast<LiveRenderer*>(GetWindowLongPtrW(hwnd, GWLP_USERDATA))) {
                        if (self->win32_active &&
                            (!is_game_foreground(self->owner) ||
                             GetTickCount64() - self->last_present >= kWatchdogTimeoutMs)) {
                            self->hide();
                        }
                    }
                }
                return 0;
            default: return DefWindowProcW(hwnd, msg, wp, lp);
        }
    }

    bool ensure_instance() noexcept {
        if (instance) return true;
        return GetModuleHandleExW(
                   GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                   reinterpret_cast<LPCWSTR>(&window_proc), &instance) != 0;
    }

    int present(const RenderFrame& f, bool menu_raised) noexcept {
        const auto game = reinterpret_cast<HWND>(f.game_window);
        if (!is_game_foreground(game) || f.width < 320 || f.height < 240 || f.width > 8192 || f.height > 4320) {
            hide();
            return 0;
        }
        if (!ensure_factories() || !ensure_instance()) {
            hide();
            return 0;
        }
        const float scale = effective_hud_scale(f.height, f.arsenal.dpi_scale);
        if (!fonts.init(dwrite.Get(), scale) || !surface.ensure_dib(d2d_factory.Get(), f.width, f.height)) {
            hide();
            return 0;
        }

        const float alpha = clamp_f(f.opacity, 0.25f, 1.0f);
        const RECT curr_dyn = compute_world_dynamic_bounds(f, scale);
        const bool need_full_clear = surface.needs_full_upload;
        const RECT dirty = need_full_clear
            ? RECT{0, 0, static_cast<LONG>(f.width), static_cast<LONG>(f.height)}
            : clamp_rect(union_rects(prev_dynamic, curr_dyn), f.width, f.height);

        if (!rect_empty(dirty)) {
            if (!surface.begin_draw()) {
                hide();
                return 0;
            }
            if (!need_full_clear) {
                surface.rt->PushAxisAlignedClip(
                    D2D1::RectF(static_cast<float>(dirty.left), static_cast<float>(dirty.top),
                                static_cast<float>(dirty.right), static_cast<float>(dirty.bottom)),
                    D2D1_ANTIALIAS_MODE_ALIASED);
            }
            surface.rt->Clear(D2D1::ColorF(0.0f, 0.0f, 0.0f, 0.0f));
            DrawCtx d{d2d_factory.Get(), dwrite.Get(), surface.rt.Get(), surface.brush.Get(), fonts, alpha, scale};
            draw_world_scene(d, f);
            if (!need_full_clear) {
                surface.rt->PopAxisAlignedClip();
            }
            if (!surface.end_draw()) {
                hide();
                return 0;
            }
        }

        const bool owner_changed = (owner != game);
        owner = game;
        prev_dynamic = curr_dyn;
        last_present = GetTickCount64();

        if (!surface.ensure_window(instance, window_proc)) {
            hide();
            return 0;
        }
        if (!watchdog_armed) {
            SetWindowLongPtrW(surface.hwnd, GWLP_USERDATA, reinterpret_cast<LONG_PTR>(this));
            if (SetTimer(surface.hwnd, kWatchdogTimer, 200, nullptr) != 0) watchdog_armed = true;
        }
        if (!surface.commit(f.x, f.y, need_full_clear ? nullptr : &dirty) || !is_game_foreground(game)) {
            hide();
            return 0;
        }

        const auto menu_hwnd = reinterpret_cast<HWND>(f.menu_window);
        const HWND anchor = (menu_hwnd && IsWindow(menu_hwnd) && IsWindowVisible(menu_hwnd))
            ? menu_hwnd : HWND_TOPMOST;
        if (!surface.visible || owner_changed || menu_raised || anchor != last_anchor) {
            SetWindowPos(surface.hwnd, anchor, 0, 0, 0, 0,
                         SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW);
            surface.visible = true;
            last_anchor = anchor;
        }
        win32_active = true;
        return 1;
    }
};

std::atomic<DWORD> render_thread{};
LiveRenderer* live{};

}  // namespace esp_hud_d2d

extern "C" int mandy_esp_hud_present(const esp_hud_d2d::RenderFrame* frame, int menu_raised) noexcept {
    using namespace esp_hud_d2d;
    const auto tid = GetCurrentThreadId();
    DWORD expected = 0;
    if (!frame) {
        if (render_thread.load(std::memory_order_acquire) == tid && live) live->hide();
        return 0;
    }
    if (!render_thread.compare_exchange_strong(expected, tid, std::memory_order_acq_rel) && expected != tid) {
        return 0;
    }
    if (!live) live = new (std::nothrow) LiveRenderer;
    return live ? live->present(*frame, menu_raised != 0) : 0;
}

extern "C" void mandy_esp_hud_hide() noexcept {
    using namespace esp_hud_d2d;
    if (render_thread.load(std::memory_order_acquire) == GetCurrentThreadId() && live) live->hide();
}

extern "C" void mandy_esp_hud_shutdown() noexcept {
    using namespace esp_hud_d2d;
    if (render_thread.load(std::memory_order_acquire) != GetCurrentThreadId()) return;
    if (live) {
        live->reset();
        if (live->instance) UnregisterClassW(kWindowClass, live->instance);
        delete live;
        live = nullptr;
    }
    render_thread.store(0, std::memory_order_release);
}

extern "C" int mandy_esp_hud_render_png(const esp_hud_d2d::RenderFrame* frame, const char* utf8_path) noexcept {
    using namespace esp_hud_d2d;
    if (!frame || !utf8_path || !utf8_path[0] || frame->width < 320 || frame->height < 240) return -1;

    const HRESULT co = CoInitializeEx(nullptr, COINIT_MULTITHREADED);
    const bool need_uninit = SUCCEEDED(co);
    int rc = 0;
    {
        ComPtr<ID2D1Factory> factory;
        ComPtr<IDWriteFactory> dwrite;
        ComPtr<IWICImagingFactory> wic;
        if (FAILED(D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, factory.GetAddressOf())) ||
            FAILED(DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED, __uuidof(IDWriteFactory),
                                       reinterpret_cast<IUnknown**>(dwrite.GetAddressOf()))) ||
            FAILED(CoCreateInstance(CLSID_WICImagingFactory, nullptr, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&wic)))) {
            rc = -2;
        } else {
            ComPtr<IWICBitmap> bmp;
            ComPtr<ID2D1RenderTarget> rt;
            ComPtr<ID2D1SolidColorBrush> brush;
            if (FAILED(wic->CreateBitmap(frame->width, frame->height, GUID_WICPixelFormat32bppPBGRA,
                                         WICBitmapCacheOnDemand, &bmp))) {
                rc = -3;
            } else {
                const auto props = D2D1::RenderTargetProperties(
                    D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                    D2D1::PixelFormat(DXGI_FORMAT_B8G8R8A8_UNORM, D2D1_ALPHA_MODE_PREMULTIPLIED),
                    96.0f, 96.0f);
                if (FAILED(factory->CreateWicBitmapRenderTarget(bmp.Get(), props, &rt)) ||
                    FAILED(rt->CreateSolidColorBrush(rgba(255, 255, 255), &brush))) {
                    rc = -4;
                } else {
                    FontSet fonts{};
                    const float scale = effective_hud_scale(frame->height, frame->arsenal.dpi_scale);
                    if (!fonts.init(dwrite.Get(), scale)) {
                        rc = -5;
                    } else {
                        rt->BeginDraw();
                        rt->SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
                        rt->SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                        rt->Clear(rgba(12, 16, 24, 1.0f));
                        DrawCtx d{factory.Get(), dwrite.Get(), rt.Get(), brush.Get(), fonts,
                                  clamp_f(frame->opacity, 0.25f, 1.0f), scale};
                        draw_world_scene(d, *frame);
                        if (FAILED(rt->EndDraw())) {
                            rc = -6;
                        } else {
                            const auto wpath = utf8_to_wide(utf8_path, 2048);
                            ComPtr<IWICStream> stream;
                            ComPtr<IWICBitmapEncoder> encoder;
                            ComPtr<IWICBitmapFrameEncode> encode_frame;
                            if (FAILED(wic->CreateStream(&stream)) ||
                                FAILED(stream->InitializeFromFilename(wpath.c_str(), GENERIC_WRITE)) ||
                                FAILED(wic->CreateEncoder(GUID_ContainerFormatPng, nullptr, &encoder)) ||
                                FAILED(encoder->Initialize(stream.Get(), WICBitmapEncoderNoCache)) ||
                                FAILED(encoder->CreateNewFrame(&encode_frame, nullptr)) ||
                                FAILED(encode_frame->Initialize(nullptr)) ||
                                FAILED(encode_frame->SetSize(frame->width, frame->height))) {
                                rc = -7;
                            } else {
                                WICPixelFormatGUID fmt = GUID_WICPixelFormat32bppBGRA;
                                encode_frame->SetPixelFormat(&fmt);
                                if (FAILED(encode_frame->WriteSource(bmp.Get(), nullptr)) ||
                                    FAILED(encode_frame->Commit()) ||
                                    FAILED(encoder->Commit())) {
                                    rc = -8;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (need_uninit) CoUninitialize();
    return rc;
}

extern "C" int mandy_esp_hud_test_layered(
    const esp_hud_d2d::RenderFrame* frame1,
    const esp_hud_d2d::RenderFrame* frame2,
    double* out_full_ms,
    double* out_dirty_ms) noexcept {
    using namespace esp_hud_d2d;
    if (!frame1 || !frame2 || frame1->width < 320 || frame1->height < 240 ||
        frame1->width != frame2->width || frame1->height != frame2->height) {
        return -1;
    }
    ComPtr<ID2D1Factory> factory;
    ComPtr<IDWriteFactory> dwrite;
    if (FAILED(D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, factory.GetAddressOf())) ||
        FAILED(DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED, __uuidof(IDWriteFactory),
                                   reinterpret_cast<IUnknown**>(dwrite.GetAddressOf())))) {
        return -2;
    }
    FontSet fonts{};
    const float scale = effective_hud_scale(frame1->height, frame1->arsenal.dpi_scale);
    if (!fonts.init(dwrite.Get(), scale)) return -3;

    LayeredSurface world{};
    int rc = 0;
    if (!world.ensure_dib(factory.Get(), frame1->width, frame1->height)) {
        rc = -4;
    } else {
        LARGE_INTEGER freq{}, t0{}, t1{}, t2{};
        QueryPerformanceFrequency(&freq);
        const float alpha = clamp_f(frame1->opacity, 0.25f, 1.0f);

        QueryPerformanceCounter(&t0);
        if (!world.begin_draw()) {
            rc = -5;
        } else {
            world.rt->Clear(D2D1::ColorF(0.0f, 0.0f, 0.0f, 0.0f));
            DrawCtx dw{factory.Get(), dwrite.Get(), world.rt.Get(), world.brush.Get(), fonts, alpha, scale};
            draw_world_scene(dw, *frame1);
            if (!world.end_draw()) rc = -6;
        }
        QueryPerformanceCounter(&t1);
        const LONGLONG full_ticks = t1.QuadPart - t0.QuadPart;

        if (rc == 0) {
            const auto* px = static_cast<const std::uint32_t*>(world.bits);
            const std::size_t total = static_cast<std::size_t>(world.width) * world.height;
            std::size_t opaque_like = 0, transparent = 0;
            for (std::size_t i = 0; i < total; ++i) {
                const std::uint32_t v = px[i];
                const std::uint32_t b = v & 0xFFu, g = (v >> 8) & 0xFFu, r = (v >> 16) & 0xFFu, a = (v >> 24) & 0xFFu;
                if (r > a + 1 || g > a + 1 || b > a + 1) { rc = -10; break; }
                if (a == 0) ++transparent; else ++opaque_like;
            }
            const bool fullscreen_tint =
                (frame1->sonar_time >= 0.0f || frame1->arsenal.scanner_anim > 0.01f ||
                 frame1->v5_ext.sonic_boom_flash > 0);
            if (rc == 0 && (opaque_like < 200 || (!fullscreen_tint && transparent < 200))) rc = -11;
        }

        if (rc == 0) {
            const RECT prev_b = compute_world_dynamic_bounds(*frame1, scale);
            const RECT next_b = compute_world_dynamic_bounds(*frame2, scale);
            const RECT dirty = clamp_rect(union_rects(prev_b, next_b), frame2->width, frame2->height);

            QueryPerformanceCounter(&t1);
            if (!world.begin_draw()) {
                rc = -12;
            } else {
                world.rt->PushAxisAlignedClip(
                    D2D1::RectF(static_cast<float>(dirty.left), static_cast<float>(dirty.top),
                                static_cast<float>(dirty.right), static_cast<float>(dirty.bottom)),
                    D2D1_ANTIALIAS_MODE_ALIASED);
                world.rt->Clear(D2D1::ColorF(0.0f, 0.0f, 0.0f, 0.0f));
                DrawCtx dw{factory.Get(), dwrite.Get(), world.rt.Get(), world.brush.Get(), fonts, alpha, scale};
                draw_world_scene(dw, *frame2);
                world.rt->PopAxisAlignedClip();
                if (!world.end_draw()) rc = -13;
            }
            QueryPerformanceCounter(&t2);

            if (rc == 0 && frame2->target_count == 0 && frame2->has_focus == 0 &&
                compute_reticle_alpha(*frame2) <= 0.01f && frame2->awakening.active == 0 &&
                frame2->hud_notice_count == 0 &&
                frame2->arsenal.scanner_anim <= 0.01f && frame2->arsenal.aim_locked == 0 &&
                frame2->arsenal.parry_state == 0 && frame2->arsenal.hack_uploading == 0 &&
                frame2->arsenal.hack_detonate_rem <= 0.0f && frame2->arsenal.f2_sweep_age < 0.0f &&
                frame2->v5.ar_active == 0 && frame2->v5.loot_count == 0 &&
                frame2->v5.cctv_active == 0 && frame2->v5.jam_active == 0 &&
                !has_v5_ext_active(*frame2) &&
                (frame2->layer_flags & (kLayerWings | kLayerWorldBar | kLayerSysCore)) == 0) {
                const auto* px = static_cast<const std::uint32_t*>(world.bits);
                const std::size_t total = static_cast<std::size_t>(world.width) * world.height;
                for (std::size_t i = 0; i < total; ++i) {
                    if (px[i] != 0) { rc = -14; break; }
                }
            }
            if (out_full_ms && freq.QuadPart > 0) *out_full_ms = (static_cast<double>(full_ticks) * 1000.0) / static_cast<double>(freq.QuadPart);
            if (out_dirty_ms && freq.QuadPart > 0) *out_dirty_ms = (static_cast<double>(t2.QuadPart - t1.QuadPart) * 1000.0) / static_cast<double>(freq.QuadPart);
        }
    }
    world.destroy_all();
    return rc;
}

extern "C" int mandy_esp_hud_test_live_commit() noexcept {
    using namespace esp_hud_d2d;
    const auto prev_dpi = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    ComPtr<ID2D1Factory> factory;
    if (FAILED(D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, factory.GetAddressOf()))) {
        if (prev_dpi) SetThreadDpiAwarenessContext(prev_dpi);
        return -1;
    }
    HINSTANCE inst{};
    GetModuleHandleExW(
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
        reinterpret_cast<LPCWSTR>(&LiveRenderer::window_proc), &inst);

    LayeredSurface surf{};
    int rc = 0;
    constexpr std::int32_t kX = 80, kY = 80;
    if (!surf.ensure_window(inst, LiveRenderer::window_proc) || !surf.ensure_dib(factory.Get(), 64, 64)) {
        rc = -2;
    } else {
        auto fill_all = [&](std::uint32_t bgra) {
            auto* px = static_cast<std::uint32_t*>(surf.bits);
            for (int i = 0; i < 64 * 64; ++i) px[i] = bgra;
        };
        auto fill_right = [&](std::uint32_t bgra) {
            auto* px = static_cast<std::uint32_t*>(surf.bits);
            for (int y = 0; y < 64; ++y)
                for (int x = 32; x < 64; ++x) px[y * 64 + x] = bgra;
        };
        fill_all(0xFFFF0000u);
        if (!surf.commit(kX, kY, nullptr)) {
            rc = -3;
        } else {
            SetWindowPos(surf.hwnd, HWND_TOPMOST, 0, 0, 0, 0,
                         SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
            surf.visible = true;
            Sleep(40);
            fill_right(0xFF00FF00u);
            RECT dirty{32, 0, 64, 64};
            if (!surf.commit(kX, kY, &dirty)) {
                rc = -4;
            } else {
                Sleep(40);
                HDC scr = GetDC(nullptr);
                if (!scr) {
                    rc = -5;
                } else {
                    const COLORREF left_px = GetPixel(scr, kX + 16, kY + 32);
                    const COLORREF right_px = GetPixel(scr, kX + 48, kY + 32);
                    ReleaseDC(nullptr, scr);
                    if (GetRValue(left_px) < 200 || GetGValue(left_px) > 50) rc = -6;
                    if (GetGValue(right_px) < 200 || GetRValue(right_px) > 50) rc = -7;
                }
            }
        }
    }
    surf.destroy_all();
    UnregisterClassW(kWindowClass, inst);
    if (prev_dpi) SetThreadDpiAwarenessContext(prev_dpi);
    return rc;
}
