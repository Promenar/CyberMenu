//! 单兵科幻战术目镜 ESP（v3.4 主角个人系统版 · 3D 物理精准模型射线 × 非 ESP 不穿墙 × 特殊势力识别 × 原厂载具真名 × NEURAL OS 协议觉醒）。
//! 核心支柱：
//! 1. 「目标扫描分析」：基于引擎同步物理射线命中真实 3D 模型边界（拒绝粗矩形误触），对未开启 ESP 标记的墙后目标严禁穿墙分析；
//! 2. 「ESP 线框」：NPC（含交战前识别的执法/帮派/安保）与载具各自四级筛选；
//! 3. 「主角个人系统中枢（NEURAL OS）」：39 项持久化协议零违和转译、5 维神经总线恒定低占常驻、协议觉醒全息徽章横幅与 Menu 通知全面接管。

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use crate::esp_factions;
use crate::esp_protocols::{self, AwakeningEvent, PROTOCOL_COUNT};

pub(crate) const MAX_TARGETS: usize = 64;

pub(crate) const KIND_CIVILIAN: u8 = 0;
pub(crate) const KIND_LAW: u8 = 1;
pub(crate) const KIND_GUARD: u8 = 2;
pub(crate) const KIND_HOSTILE: u8 = 3;
pub(crate) const KIND_VEHICLE: u8 = 4;
pub(crate) const KIND_CORPSE: u8 = 5;
pub(crate) const KIND_GANG: u8 = 6;
pub(crate) const KIND_CCTV: u8 = 7;
pub(crate) const KIND_ATM: u8 = 8;
pub(crate) const KIND_ALARM: u8 = 9;

#[inline]
pub(crate) fn is_city_facility(kind: u8) -> bool {
    matches!(kind, KIND_CCTV | KIND_ATM | KIND_ALARM)
}

pub(crate) const FLAG_ON_SCREEN: u8 = 1 << 0;
pub(crate) const FLAG_ARMED: u8 = 1 << 1;
pub(crate) const FLAG_IN_COMBAT: u8 = 1 << 2;
pub(crate) const FLAG_TARGETING_PLAYER: u8 = 1 << 3;
pub(crate) const FLAG_SHOOTING: u8 = 1 << 4;
pub(crate) const FLAG_FLEEING: u8 = 1 << 5;
pub(crate) const FLAG_IN_VEHICLE: u8 = 1 << 6;
#[cfg(test)]
pub(crate) const FLAG_CONE_VALID: u8 = 1 << 7;

pub(crate) const EXTRA_ACTIVE_ONLY: u8 = 1 << 0;
pub(crate) const EXTRA_POLICE_SUBJECT: u8 = 1 << 1;
#[cfg(test)]
#[allow(dead_code)]
pub(crate) const EXTRA_CORPSE: u8 = 1 << 2;
pub(crate) const EXTRA_VEH_THREAT: u8 = 1 << 3;

pub(crate) const CAP_RAYCAST: u8 = 1 << 5;

pub(crate) const LAYER_CONES: u32 = 1 << 1;
pub(crate) const LAYER_SHOW_CORPSES: u32 = 1 << 9;
pub(crate) const LAYER_TARGET_SCAN: u32 = 1 << 11;
pub(crate) const LAYER_COCKPIT: u32 = 1 << 12;
pub(crate) const LAYER_WINGS: u32 = 1 << 13;
pub(crate) const LAYER_WORLD_BAR: u32 = 1 << 14;
pub(crate) const LAYER_CLEAR_TOAST: u32 = 1 << 15;
pub(crate) const LAYER_SYS_CORE: u32 = 1 << 16;
pub(crate) const LAYER_HUD_NOTIFY: u32 = 1 << 17;

pub(crate) const DEFAULT_LAYERS: u32 = LAYER_CONES
    | LAYER_SHOW_CORPSES
    | LAYER_TARGET_SCAN
    | LAYER_COCKPIT
    | LAYER_WINGS
    | LAYER_WORLD_BAR
    | LAYER_CLEAR_TOAST
    | LAYER_SYS_CORE
    | LAYER_HUD_NOTIFY;

pub(crate) const ALL_LAYER_BITS: u32 = DEFAULT_LAYERS;

pub(crate) const STEALTH_UNDETECTED: u8 = 0;
pub(crate) const STEALTH_CAUTION: u8 = 1;
pub(crate) const STEALTH_COMPROMISED: u8 = 2;

pub(crate) const ADVICE_SAFE: u8 = 0;
pub(crate) const ADVICE_CAUTION: u8 = 1;
pub(crate) const ADVICE_DANGER: u8 = 2;

pub(crate) const TONE_NORMAL: u8 = 0;
pub(crate) const TONE_ACCENT: u8 = 1;
pub(crate) const TONE_WARN: u8 = 2;
pub(crate) const TONE_DANGER: u8 = 3;
pub(crate) const TONE_OK: u8 = 4;
pub(crate) const TONE_MUTED: u8 = 5;
pub(crate) const TONE_GANG: u8 = 6;

pub(crate) const ANCHOR_TARGET: u8 = 0;
#[cfg(test)]
#[allow(dead_code)]
pub(crate) const ANCHOR_RETICLE: u8 = 1;
#[cfg(test)]
pub(crate) const ANCHOR_CORNER: u8 = 2;

pub(crate) const ESP_FILTER_OFF: u8 = 0;
pub(crate) const ESP_FILTER_THREATS: u8 = 1;
pub(crate) const ESP_FILTER_DOTS: u8 = 2;
pub(crate) const ESP_FILTER_ALL: u8 = 3;

pub(crate) const VEH_SCAN_OFF: u8 = 0;
#[cfg(test)]
#[allow(dead_code)]
pub(crate) const VEH_SCAN_INSTANT: u8 = 1;
pub(crate) const VEH_SCAN_DWELL: u8 = 2;
#[cfg(test)]
pub(crate) const VEH_SCAN_DEEP: u8 = 3;

pub(crate) const RETICLE_OFF: u8 = 0;
pub(crate) const RETICLE_BRACKETS: u8 = 1;
#[cfg(test)]
pub(crate) const RETICLE_KIROSHI: u8 = 2;
#[cfg(test)]
#[allow(dead_code)]
pub(crate) const RETICLE_TERMINATOR: u8 = 3;

pub(crate) const RETICLE_MODE_OFF: u8 = 0;
pub(crate) const RETICLE_MODE_ACTIVE_ONLY: u8 = 1;
#[cfg(test)]
pub(crate) const RETICLE_MODE_ALWAYS: u8 = 2;

pub(crate) const SYS_STYLE_CORE: u8 = 0;
#[cfg(test)]
pub(crate) const SYS_STYLE_CHIP: u8 = 1;
pub(crate) const SYS_STYLE_AWAKE_ONLY: u8 = 2;

// 统一「义眼扫描」三档总控（信息卡与赛博接入仓黑客选项单彻底共享同一出现机制，无持枪/瞄准限制）
pub(crate) const SCAN_MODE_OFF: u8 = 0;
pub(crate) const SCAN_MODE_PASSIVE: u8 = 1;
pub(crate) const SCAN_MODE_ACTIVE: u8 = 2;

// 原生专注模式时间倍率（0.0 = 游戏原生默认；正值写入 CSpecialAbility+0x78，保留原版准星与射击补偿）
pub(crate) const FOCUS_SCALE_VALUES: [f32; 7] = [0.0, 0.10, 0.20, 0.35, 0.50, 0.75, 1.00];
pub(crate) const FOCUS_SCALE_NAMES: [(&str, &str); 7] = [
    ("原生默认", "Game Default"),
    ("0.10× 极缓时停", "0.10× Extreme Slow"),
    ("0.20× 深度时缓", "0.20× Deep Slow"),
    ("0.35× 战术时缓", "0.35× Tactical Slow"),
    ("0.50× 标准缓速", "0.50× Moderate Slow"),
    ("0.75× 轻度缓速", "0.75× Light Slow"),
    ("1.00× 原速", "1.00× Realtime"),
];

pub(crate) const AIM_OFF: u8 = 0;
#[cfg(test)]
pub(crate) const AIM_HEAD: u8 = 1;
#[cfg(test)]
#[allow(dead_code)]
pub(crate) const AIM_HEART: u8 = 2;
#[cfg(test)]
#[allow(dead_code)]
pub(crate) const AIM_SMART: u8 = 3;

#[cfg(test)]
#[allow(dead_code)]
pub(crate) const AIM_SMOOTH_SOFT: u8 = 0;
pub(crate) const AIM_SMOOTH_TACTICAL: u8 = 1;
#[cfg(test)]
#[allow(dead_code)]
pub(crate) const AIM_SMOOTH_HARD: u8 = 2;

#[cfg(test)]
#[allow(dead_code)]
pub(crate) const AIM_FOV_TIGHT: u8 = 0;
pub(crate) const AIM_FOV_STD: u8 = 1;
#[cfg(test)]
#[allow(dead_code)]
pub(crate) const AIM_FOV_WIDE: u8 = 2;

pub(crate) const AIM_FILTER_THREATS: u8 = 0;
#[allow(dead_code)]
pub(crate) const AIM_FILTER_ALL: u8 = 1;

pub(crate) const PARRY_OFF: u8 = 0;
#[allow(dead_code)]
pub(crate) const PARRY_DODGE: u8 = 1;
pub(crate) const PARRY_COUNTER: u8 = 2;
pub(crate) const PARRY_SLOW: u8 = 3;

pub(crate) const BONE_HEAD_VALID: u8 = 1 << 0;
pub(crate) const BONE_HEART_VALID: u8 = 1 << 1;
#[allow(dead_code)]
pub(crate) const BONE_MELEE_PLAYER: u8 = 1 << 2;
#[allow(dead_code)]
pub(crate) const BONE_HEAD_SCREEN: u8 = 1 << 3;
#[allow(dead_code)]
pub(crate) const BONE_HEART_SCREEN: u8 = 1 << 4;

pub(crate) const ACTIVE_BACKEND_IDLE: u8 = 0;
pub(crate) const ACTIVE_BACKEND_WIN32: u8 = 1;

pub(crate) const RANGE_METRES: [f32; 5] = [35.0, 55.0, 75.0, 100.0, 120.0];
pub(crate) const OPACITY_VALUES: [f32; 4] = [0.68, 0.82, 0.94, 1.00];
pub(crate) const SNAP_RADII: [f32; 4] = [0.0, 0.03, 0.06, 0.10];
pub(crate) const VEH_DWELL_MS: [u32; 4] = [0, 0, 450, 800];

pub(crate) const THEME_NAMES: [(&str, &str); 4] = [
    ("本体融合 · VICE NATIVE", "VICE NATIVE"),
    ("精密光学 · KINETIC", "KINETIC OPTIC"),
    ("义眼扫描 · KIROSHI", "KIROSHI SCAN"),
    ("潜行信标 · STEALTH PIN", "STEALTH PIN"),
];

pub(crate) const RETICLE_MODE_NAMES: [(&str, &str); 3] = [
    ("关闭", "Off"),
    ("仅主动扫描", "Active Scan Only"),
    ("常驻显示", "Always On"),
];

pub(crate) const RETICLE_STYLE_NAMES: [(&str, &str); 3] = [
    ("战术动态括号", "Tactical Brackets"),
    ("Kiroshi 光学环", "Kiroshi Ring"),
    ("终结者十字镜", "Terminator Cross"),
];

pub(crate) const ANCHOR_NAMES: [(&str, &str); 3] = [
    ("目标旁智能展开", "Beside Target"),
    ("准星右下微偏移", "Reticle Offset"),
    ("右下固定槽位", "Bottom-Right Slot"),
];

pub(crate) const ESP_FILTER_NAMES: [(&str, &str); 4] = [
    ("关闭", "Off"),
    ("仅威胁对象", "Threats Only"),
    ("平民微点", "Civilian Dots"),
    ("全部显示", "Show All"),
];

pub(crate) const SNAP_NAMES: [(&str, &str); 4] = [
    ("模型精准", "Model Precision"),
    ("模型 + 紧致 3%", "Model + Tight 3%"),
    ("模型 + 标准 6%", "Model + Std 6%"),
    ("模型 + 宽幅 10%", "Model + Wide 10%"),
];

pub(crate) const VEH_DWELL_NAMES: [(&str, &str); 4] = [
    ("关闭", "Off"),
    ("即时展开", "Instant"),
    ("意图驻留 450ms", "Intent Dwell 450ms"),
    ("深度凝视 800ms", "Deep Focus 800ms"),
];

pub(crate) const SYS_STYLE_NAMES: [(&str, &str); 3] = [
    ("主角系统中枢", "Neural OS Core"),
    ("微缩全息印记", "Micro Holo Glyphs"),
    ("仅觉醒播报", "Awakening Only"),
];

pub(crate) const RANGE_NAMES: [(&str, &str); 5] = [
    ("35 米", "35 m"),
    ("55 米", "55 m"),
    ("75 米", "75 m"),
    ("100 米", "100 m"),
    ("120 米", "120 m"),
];

pub(crate) const OPACITY_NAMES: [(&str, &str); 4] = [
    ("68%", "68%"),
    ("82%", "82%"),
    ("94%", "94%"),
    ("100%", "100%"),
];

pub(crate) const SCAN_MODE_NAMES: [(&str, &str); 3] = [
    ("关闭", "Off"),
    ("被动扫描", "Passive"),
    ("主动扫描", "Active"),
];

pub(crate) const SCANNER_TRIGGER_NAMES: [(&str, &str); 2] = [
    ("按一下切换", "Toggle"),
    ("按住扫描", "Hold"),
];

pub(crate) const AIM_FILTER_NAMES: [(&str, &str); 2] = [
    ("仅威胁目标", "Threats Only"),
    ("全部 NPC", "All NPCs"),
];

pub(crate) const PARRY_MODE_NAMES: [(&str, &str); 4] = [
    ("关闭", "Off"),
    ("自动闪避", "Auto Dodge"),
    ("闪避 + 自动反击", "Dodge + Counter"),
    ("微慢放闪避窗", "Micro Slow-Mo Window"),
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct EspConfig {
    pub enabled: bool,
    pub theme: u8,
    pub reticle_mode: u8,
    pub reticle: u8,
    pub anchor: u8,
    pub npc_esp_mode: u8,
    pub veh_esp_mode: u8,
    pub snap_tier: u8,
    pub veh_dwell_tier: u8,
    pub range_tier: u8,
    pub opacity_tier: u8,
    pub sys_style: u8,
    pub layers: u32,
    pub english: bool,
    // 义眼扫描与战斗义体配置
    pub scan_mode: u8,
    pub focus_scale_tier: u8,
    pub scanner_hold: bool,
    pub cyberdeck_enabled: bool,
    pub aimbot_mode: u8,
    pub aimbot_smooth: u8,
    pub aimbot_fov: u8,
    pub aimbot_filter: u8,
    pub blackwall_filter: u8,
    pub parry_mode: u8,
    // CyberMenu v5.0 Phase 1 配置
    pub city_hack_enabled: bool,
    pub city_filter: u8,
    pub sonar_loot_mode: u8,
    pub ar_gps_enabled: bool,
}

impl Default for EspConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            theme: 0,
            reticle_mode: RETICLE_MODE_ACTIVE_ONLY,
            reticle: RETICLE_BRACKETS,
            anchor: ANCHOR_TARGET,
            npc_esp_mode: ESP_FILTER_DOTS,
            veh_esp_mode: ESP_FILTER_OFF,
            snap_tier: 0, // 默认：3D 物理碰撞模型精准命中
            veh_dwell_tier: VEH_SCAN_DWELL,
            range_tier: 2,
            opacity_tier: 2,
            sys_style: SYS_STYLE_CORE,
            layers: DEFAULT_LAYERS,
            english: false,
            scan_mode: SCAN_MODE_PASSIVE,
            focus_scale_tier: 0,
            scanner_hold: false,
            cyberdeck_enabled: true,
            aimbot_mode: AIM_OFF,
            aimbot_smooth: AIM_SMOOTH_TACTICAL,
            aimbot_fov: AIM_FOV_STD,
            aimbot_filter: AIM_FILTER_THREATS,
            blackwall_filter: AIM_FILTER_THREATS,
            parry_mode: PARRY_OFF,
            city_hack_enabled: true,
            city_filter: 0,
            sonar_loot_mode: 0,
            ar_gps_enabled: false,
        }
    }
}

impl EspConfig {
    pub(crate) fn max_range(self) -> f32 {
        RANGE_METRES[usize::from(self.range_tier.min(4))]
    }

    pub(crate) fn opacity(self) -> f32 {
        OPACITY_VALUES[usize::from(self.opacity_tier.min(3))]
    }

    pub(crate) fn snap_radius(self) -> f32 {
        SNAP_RADII[usize::from(self.snap_tier.min(3))]
    }

    pub(crate) fn focus_time_scale(self) -> f32 {
        FOCUS_SCALE_VALUES[usize::from(self.focus_scale_tier.min(6))]
    }

    pub(crate) fn active_scan_mode(self) -> bool {
        self.scan_mode == SCAN_MODE_ACTIVE
    }

    pub(crate) fn passive_scan_mode(self) -> bool {
        self.scan_mode == SCAN_MODE_PASSIVE
    }

    pub(crate) fn target_scan_active(self, scanner_open: bool) -> bool {
        self.passive_scan_mode() || (self.active_scan_mode() && scanner_open)
    }

    pub(crate) fn quickhacks_active(self, scanner_open: bool) -> bool {
        self.cyberdeck_enabled && self.target_scan_active(scanner_open)
    }

    pub(crate) fn veh_scan_enabled(self) -> bool {
        self.veh_dwell_tier != VEH_SCAN_OFF
    }

    pub(crate) fn veh_scan_active(self, scanner_open: bool) -> bool {
        self.veh_scan_enabled() || (self.active_scan_mode() && scanner_open)
    }

    pub(crate) fn veh_dwell_ms(self) -> u32 {
        VEH_DWELL_MS[usize::from(self.veh_dwell_tier.min(3))]
    }

    pub(crate) fn has_layer(self, bit: u32) -> bool {
        self.layers & bit != 0
    }

    pub(crate) fn scan_flags(self, sonar_active: bool, scanner_open: bool) -> u32 {
        let mut flags = 0u32;
        if self.has_layer(LAYER_CONES) && self.npc_esp_mode != ESP_FILTER_OFF {
            flags |= 1 << 0;
        }
        if self.npc_esp_mode != ESP_FILTER_OFF {
            flags |= 1 << 1;
        }
        if self.npc_esp_mode == ESP_FILTER_THREATS {
            flags |= 1 << 2;
        }
        if self.veh_esp_mode != ESP_FILTER_OFF {
            flags |= 1 << 3;
        }
        if self.veh_esp_mode == ESP_FILTER_THREATS {
            flags |= 1 << 4;
        }
        if self.has_layer(LAYER_SHOW_CORPSES) {
            flags |= 1 << 5;
        }
        if self.target_scan_active(scanner_open) {
            flags |= 1 << 6;
        }
        if self.veh_scan_active(scanner_open) {
            flags |= 1 << 7;
        }
        if sonar_active {
            flags |= 1 << 8;
        }
        // 智能自瞄已临时下线，关闭骨骼矩阵扫描（1 << 9）以节省脚本线程开销
        if self.parry_mode != PARRY_OFF {
            flags |= 1 << 10;
        }
        if self.cyberdeck_enabled && self.city_hack_enabled && self.target_scan_active(scanner_open) {
            flags |= 1 << 11;
            if self.city_filter == 1 {
                flags |= 1 << 12;
            } else if self.city_filter == 2 {
                flags |= 1 << 13;
            }
        }
        flags
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EspOp {
    Toggle,
    Theme,
    ReticleMode,
    Reticle,
    Anchor,
    NpcEsp,
    VehEsp,
    SnapRadius,
    VehicleDwell,
    SysStyle,
    Range,
    Opacity,
    SonarPulse,
    Layer(u32),
    // 义眼扫描与战斗义体控制项（智能自瞄已临时下线）
    ScanMode,
    FocusScale,
    ScannerHold,
    ScannerToggle,
    CyberdeckToggle,
    BlackwallCast,
    BlackwallFilter,
    ParryMode,
}

// ============================================================================
// 车型目录反查（优先使用引擎原厂本地化车名/品牌，匹配到目录时补充驱动/质量/评分/估值）
// ============================================================================

const VEHICLES_TSV: &str = include_str!("../data/catalog-vehicles-v23.tsv");
const VEHICLE_ZH_TXT: &str = include_str!("../data/vehicle-names-zh.txt");

#[derive(Clone, Debug)]
struct VehicleSpec {
    code: String,
    zh_name: String,
    type_zh: &'static str,
    type_en: &'static str,
    drive_zh: &'static str,
    drive_en: &'static str,
    mass_kg: u32,
    speed_r: f32,
    accel_r: f32,
    road_r: f32,
    offroad_r: f32,
    price: u32,
}

struct VehicleCatalogIndex {
    specs: Vec<VehicleSpec>,
    by_hash: HashMap<u32, usize>,
    by_key: HashMap<String, usize>,
}

impl VehicleCatalogIndex {
    fn lookup(&self, model_hash: u64, game_name: &str) -> Option<&VehicleSpec> {
        let lo = model_hash as u32;
        if let Some(&idx) = self.by_hash.get(&lo) {
            return Some(&self.specs[idx]);
        }
        let norm = normalize_veh_key(game_name);
        if !norm.is_empty() {
            if let Some(&idx) = self.by_key.get(&norm) {
                return Some(&self.specs[idx]);
            }
            // 若原厂名含空格（如 "Banshee GTS" 或 "女妖 GTS"），尝试首词/末词匹配
            for tok in game_name.split_whitespace() {
                let tk = normalize_veh_key(tok);
                if tk.len() >= 2
                    && let Some(&idx) = self.by_key.get(&tk)
                {
                    return Some(&self.specs[idx]);
                }
            }
        }
        None
    }
}

fn normalize_veh_key(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != '_' && *c != '·')
        .flat_map(char::to_lowercase)
        .collect()
}

pub(crate) fn joaat_lower(text: &str) -> u32 {
    let mut h: u32 = 0;
    for b in text.bytes() {
        let c = b.to_ascii_lowercase();
        h = h.wrapping_add(u32::from(c));
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

fn classify_veh_type(vtype: &str, vclass: &str) -> (&'static str, &'static str) {
    match (vtype, vclass) {
        ("BIKE", _) => ("摩托车", "MOTORCYCLE"),
        ("BICYCLE", _) => ("自行车", "BICYCLE"),
        ("QUADBIKE", _) => ("全地形车", "QUAD"),
        ("BOAT" | "CANOE", _) => ("船艇", "BOAT"),
        ("PLANE", _) => ("飞机", "PLANE"),
        ("HELI", _) => ("直升机", "HELI"),
        ("TRAIN_ENGINE" | "TRAIN", _) => ("列车", "RAIL"),
        ("CAR", "SUPER") => ("超跑", "SUPER"),
        ("CAR", "SPORT") => ("跑车", "SPORT"),
        ("CAR", "SPORT_CLASSIC") => ("经典跑车", "CLASSIC"),
        ("CAR", "MUSCLE") => ("肌肉车", "MUSCLE"),
        ("CAR", "SUV") => ("SUV", "SUV"),
        ("CAR", "SEDAN") => ("轿车", "SEDAN"),
        ("CAR", "COUPE") => ("轿跑", "COUPE"),
        ("CAR", "COMPACT") => ("紧凑车", "COMPACT"),
        ("CAR", "PICKUP") => ("皮卡", "PICKUP"),
        ("CAR", "VAN") => ("厢式车", "VAN"),
        ("CAR", "OFF_ROAD") => ("越野车", "OFF-ROAD"),
        ("CAR", "EMERGENCY") => ("执法/应急", "EMERGENCY"),
        ("CAR", "MILITARY") => ("军用载具", "MILITARY"),
        ("CAR", "COMMERCIAL" | "INDUSTRIAL" | "INDUSTRIAL_VEHICLE") => ("商用重车", "HEAVY"),
        ("CAR", "SERVICE") => ("公用车辆", "SERVICE"),
        _ => ("载具", "VEHICLE"),
    }
}

fn vehicle_catalog() -> &'static VehicleCatalogIndex {
    static INDEX: OnceLock<VehicleCatalogIndex> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut zh_map: HashMap<String, String> = HashMap::new();
        for line in VEHICLE_ZH_TXT.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((code, zh)) = line.split_once('|') {
                zh_map.insert(code.trim().to_ascii_lowercase(), zh.trim().to_owned());
            }
        }
        let mut specs = Vec::with_capacity(384);
        let mut by_hash = HashMap::with_capacity(384);
        let mut by_key = HashMap::with_capacity(768);
        for line in VEHICLES_TSV.lines() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() < 12 {
                continue;
            }
            let code = parts[0].trim();
            if code.is_empty() {
                continue;
            }
            let lower = code.to_ascii_lowercase();
            let hash = joaat_lower(&lower);
            let (type_zh, type_en) = classify_veh_type(parts[1].trim(), parts[2].trim());
            let (drive_zh, drive_en) = match parts[4].trim() {
                "fwd" => ("FWD 前驱", "FWD"),
                "rwd" => ("RWD 后驱", "RWD"),
                "awd" => ("AWD 全驱", "AWD"),
                _ => ("标准驱动", "STD"),
            };
            let zh_name = zh_map.get(&lower).cloned().unwrap_or_default();
            let idx = specs.len();
            by_hash.insert(hash, idx);
            by_key.entry(normalize_veh_key(code)).or_insert(idx);
            if !zh_name.is_empty() {
                by_key.entry(normalize_veh_key(&zh_name)).or_insert(idx);
            }
            specs.push(VehicleSpec {
                code: code.to_ascii_uppercase(),
                zh_name,
                type_zh,
                type_en,
                drive_zh,
                drive_en,
                mass_kg: parts[5].trim().parse::<u32>().unwrap_or(0),
                speed_r: parts[6].trim().parse::<f32>().unwrap_or(0.0),
                accel_r: parts[7].trim().parse::<f32>().unwrap_or(0.0),
                road_r: parts[8].trim().parse::<f32>().unwrap_or(0.0),
                offroad_r: parts[9].trim().parse::<f32>().unwrap_or(0.0),
                price: parts[11].trim().parse::<u32>().unwrap_or(0),
            });
        }
        VehicleCatalogIndex { specs, by_hash, by_key }
    })
}

fn format_money(price: u32) -> String {
    if price == 0 {
        return "--".into();
    }
    let digits = price.to_string();
    let mut s = String::from("$");
    for (i, ch) in digits.bytes().enumerate() {
        if i != 0 && (digits.len() - i).is_multiple_of(3) {
            s.push(',');
        }
        s.push(char::from(ch));
    }
    s
}

fn weather_label(hash: u32, english: bool) -> &'static str {
    let h_clear = joaat_lower("clear");
    let h_am_clear = joaat_lower("am_clear");
    let h_sunny = joaat_lower("extrasunny");
    let h_clouds = joaat_lower("clouds");
    let h_mixed = joaat_lower("am_mixed_light");
    let h_overcast = joaat_lower("overcast");
    let h_rain = joaat_lower("rain");
    let h_am_rain = joaat_lower("am_rain");
    let h_thunder = joaat_lower("thunder");
    let h_am_storm = joaat_lower("am_thunder_storm");
    let h_foggy = joaat_lower("foggy");
    let h_am_fog = joaat_lower("am_fog");
    let h_smog = joaat_lower("smog");

    let (zh, en) = if hash == h_clear || hash == h_am_clear || hash == h_sunny {
        ("晴朗 CLEAR", "CLEAR")
    } else if hash == h_clouds || hash == h_mixed || hash == h_overcast {
        ("多云 CLOUDY", "CLOUDY")
    } else if hash == h_rain || hash == h_am_rain {
        ("降雨 RAIN", "RAIN")
    } else if hash == h_thunder || hash == h_am_storm {
        ("雷雨 STORM", "STORM")
    } else if hash == h_foggy || hash == h_am_fog || hash == h_smog {
        ("薄雾 FOG", "FOG")
    } else {
        ("晴朗/动态", "LIVE")
    };
    if english { en } else { zh }
}

fn compass_dir_short(yaw_deg: f32) -> &'static str {
    const DIRS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    let idx = (((yaw_deg.rem_euclid(360.0) + 22.5) / 45.0).floor() as usize) % 8;
    DIRS[idx]
}

fn format_region_label(x: f32, y: f32, jurisdiction: u32, english: bool) -> String {
    static PLACES: OnceLock<Vec<(String, String, f32, f32)>> = OnceLock::new();
    let places = PLACES.get_or_init(|| {
        let mut list = Vec::new();
        if let Some(dir) = std::env::var_os("VICTORY_SPAWN_DATA") {
            let path = std::path::Path::new(&dir).join("locations.txt");
            if let Ok(text) = std::fs::read_to_string(path) {
                for line in text.lines() {
                    let line = line.trim();
                    if line.is_empty() || line.starts_with('#') {
                        continue;
                    }
                    let mut p = line.split('|');
                    let (Some(cat), Some(name), Some(xs), Some(ys)) = (p.next(), p.next(), p.next(), p.next()) else {
                        continue;
                    };
                    if let (Ok(px), Ok(py)) = (xs.trim().parse::<f32>(), ys.trim().parse::<f32>())
                        && px.is_finite()
                        && py.is_finite()
                    {
                        list.push((cat.trim().to_owned(), name.trim().to_owned(), px, py));
                    }
                }
            }
        }
        list
    });

    if let Some((_, name, _, _)) = places
        .iter()
        .filter_map(|p| {
            let d = (p.2 - x).hypot(p.3 - y);
            (d <= 650.0).then_some((d, p))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, p)| p)
    {
        return name.clone();
    }

    let sector = if y < -1500.0 {
        if english { "LEONIDA SOUTH" } else { "雷奥尼达南湾" }
    } else if x > 1200.0 {
        if english { "VICE EAST COAST" } else { "罪恶城东岸" }
    } else if x < -1200.0 {
        if english { "WEST LEONIDA" } else { "雷奥尼达西区" }
    } else if y > 1500.0 {
        if english { "NORTH LEONIDA" } else { "雷奥尼达北区" }
    } else if english {
        "VICE METRO"
    } else {
        "罪恶城核心区"
    };
    if jurisdiction != 0 {
        format!("{sector} · SEC-{:04X}", jurisdiction & 0xFFFF)
    } else {
        sector.to_owned()
    }
}

// ============================================================================
// 与 esp_scan.hpp 严格一致的 v3.5 FFI 结构（240B Target / 184B Header Snapshot）
// ============================================================================

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct RawTarget {
    pub model_hash: u64,
    pub handle: u32,
    pub rel_group: u32,
    pub hp_cur: i32,
    pub hp_max: i32,
    pub kind: u8,
    pub flags: u8,
    pub hp_pct: u8,
    pub alert_pct: u8,
    pub extra_flags: u8,
    pub rel_to_player: u8,
    pub seat_count: u8,
    pub bone_flags: u8,
    pub heading_deg: u16,
    pub pad_b: u16,
    pub rel_x: f32,
    pub rel_y: f32,
    pub rel_z: f32,
    pub dist: f32,
    pub fwd_x: f32,
    pub fwd_y: f32,
    pub speed: f32,
    pub screen_x: f32,
    pub screen_y: f32,
    pub screen_top: f32,
    pub screen_bottom: f32,
    pub cone_x: [f32; 6],
    pub cone_y: [f32; 6],
    pub label_primary: [u8; 44],
    pub label_secondary: [u8; 28],
    pub head_x: f32,
    pub head_y: f32,
    pub head_z: f32,
    pub heart_x: f32,
    pub heart_y: f32,
    pub heart_z: f32,
    pub head_sx: f32,
    pub head_sy: f32,
    pub heart_sx: f32,
    pub heart_sy: f32,
}

impl Default for RawTarget {
    fn default() -> Self {
        Self {
            model_hash: 0,
            handle: 0,
            rel_group: 0,
            hp_cur: -1,
            hp_max: -1,
            kind: 0,
            flags: 0,
            hp_pct: 255,
            alert_pct: 0,
            extra_flags: 0,
            rel_to_player: 255,
            seat_count: 0,
            bone_flags: 0,
            heading_deg: 0,
            pad_b: 0,
            rel_x: 0.0,
            rel_y: 0.0,
            rel_z: 0.0,
            dist: 0.0,
            fwd_x: 0.0,
            fwd_y: 1.0,
            speed: 0.0,
            screen_x: 0.0,
            screen_y: 0.0,
            screen_top: 0.0,
            screen_bottom: 0.0,
            cone_x: [0.0; 6],
            cone_y: [0.0; 6],
            label_primary: [0; 44],
            label_secondary: [0; 28],
            head_x: 0.0,
            head_y: 0.0,
            head_z: 0.0,
            heart_x: 0.0,
            heart_y: 0.0,
            heart_z: 0.0,
            head_sx: 0.0,
            head_sy: 0.0,
            heart_sx: 0.0,
            heart_sy: 0.0,
        }
    }
}

#[repr(C)]
#[derive(Clone)]
pub(crate) struct RawSnapshot {
    pub player_veh_model_hash: u64,
    pub valid: u8,
    pub player_in_vehicle: u8,
    pub wanted_level: u8,
    pub capabilities: u8,
    pub world_hour: u8,
    pub world_minute: u8,
    pub player_veh_hp_pct: u8,
    pub ray_blocked: u8,
    pub cam_yaw_deg: f32,
    pub cam_pitch_deg: f32,
    pub player_x: f32,
    pub player_y: f32,
    pub player_z: f32,
    pub weather_hash: u32,
    pub jurisdiction_hash: u32,
    pub ray_visible_handle: u32,
    pub ray_esp_handle: u32,
    pub player_veh_speed: f32,
    pub player_veh_pitch_deg: f32,
    pub count: u32,
    pub total_scanned: u32,
    pub reserved0: u32,
    pub player_veh_name: [u8; 44],
    pub player_veh_make: [u8; 28],
    pub cam_x: f32,
    pub cam_y: f32,
    pub cam_z: f32,
    pub cam_yaw_rad: f32,
    pub cam_pitch_rad: f32,
    pub melee_threat_angle: f32,
    pub melee_threat_dist: f32,
    pub melee_threat_handle: u32,
    pub player_aiming_firearm: u8,
    pub melee_threat_active: u8,
    pub pad_v35: [u8; 6],
    pub targets: [RawTarget; MAX_TARGETS],
}

impl Default for RawSnapshot {
    fn default() -> Self {
        Self {
            player_veh_model_hash: 0,
            valid: 0,
            player_in_vehicle: 0,
            wanted_level: 0,
            capabilities: 0,
            world_hour: 255,
            world_minute: 255,
            player_veh_hp_pct: 255,
            ray_blocked: 0,
            cam_yaw_deg: 0.0,
            cam_pitch_deg: 0.0,
            player_x: 0.0,
            player_y: 0.0,
            player_z: 0.0,
            weather_hash: 0,
            jurisdiction_hash: 0,
            ray_visible_handle: 0,
            ray_esp_handle: 0,
            player_veh_speed: 0.0,
            player_veh_pitch_deg: 0.0,
            count: 0,
            total_scanned: 0,
            reserved0: 0,
            player_veh_name: [0; 44],
            player_veh_make: [0; 28],
            cam_x: 0.0,
            cam_y: 0.0,
            cam_z: 0.0,
            cam_yaw_rad: 0.0,
            cam_pitch_rad: 0.0,
            melee_threat_angle: 0.0,
            melee_threat_dist: 999.0,
            melee_threat_handle: 0,
            player_aiming_firearm: 0,
            melee_threat_active: 0,
            pad_v35: [0; 6],
            targets: [RawTarget::default(); MAX_TARGETS],
        }
    }
}

const _: () = assert!(
    size_of::<RawTarget>() == 240
        && std::mem::offset_of!(RawTarget, rel_x) == 36
        && std::mem::offset_of!(RawTarget, cone_x) == 80
        && std::mem::offset_of!(RawTarget, label_primary) == 128
        && std::mem::offset_of!(RawTarget, head_x) == 200
        && std::mem::offset_of!(RawTarget, heart_sx) == 232
        && std::mem::offset_of!(RawSnapshot, cam_x) == 144
        && std::mem::offset_of!(RawSnapshot, targets) == 184
        && size_of::<RawSnapshot>() == 184 + MAX_TARGETS * 240
);

// ============================================================================
// 与 esp_hud_d2d.cpp 严格一致的 v3.4 渲染帧 POD 结构
// ============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RenderTarget {
    pub kind: u8,
    pub flags: u8,
    pub hp_pct: u8,
    pub alert_pct: u8,
    pub is_focused: u8,
    pub dimmed: u8,
    pub extra_flags: u8,
    pub veh_charging: u8,
    pub dist: f32,
    pub rel_z: f32,
    pub bearing_deg: f32,
    pub rel_angle_rad: f32,
    pub radar_x: f32,
    pub radar_y: f32,
    pub radar_cone_angle: f32,
    pub screen_x: f32,
    pub screen_y: f32,
    pub screen_top: f32,
    pub screen_bottom: f32,
    pub cone_x: [f32; 6],
    pub cone_y: [f32; 6],
    pub callsign: [u8; 28],
    pub detail: [u8; 36],
}

impl Default for RenderTarget {
    fn default() -> Self {
        Self {
            kind: 0,
            flags: 0,
            hp_pct: 255,
            alert_pct: 0,
            is_focused: 0,
            dimmed: 0,
            extra_flags: 0,
            veh_charging: 0,
            dist: 0.0,
            rel_z: 0.0,
            bearing_deg: 0.0,
            rel_angle_rad: 0.0,
            radar_x: 0.0,
            radar_y: 0.0,
            radar_cone_angle: 0.0,
            screen_x: 0.0,
            screen_y: 0.0,
            screen_top: 0.0,
            screen_bottom: 0.0,
            cone_x: [0.0; 6],
            cone_y: [0.0; 6],
            callsign: [0; 28],
            detail: [0; 36],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RenderFocusInfo {
    pub kind: u8,
    pub advice_level: u8,
    pub hp_pct: u8,
    pub is_police_subject: u8,
    pub dist: f32,
    pub rel_z: f32,
    pub speed: f32,
    pub facing_deg: i32,
    pub title: [u8; 56],
    pub badge: [u8; 24],
    pub subtitle: [u8; 80],
    pub cell_labels: [[u8; 24]; 6],
    pub cell_values: [[u8; 48]; 6],
    pub cell_tones: [u8; 6],
    pub pad_cells: [u8; 2],
    pub tactic_text: [u8; 112],
    pub tech_footer: [u8; 88],
}

impl Default for RenderFocusInfo {
    fn default() -> Self {
        Self {
            kind: 0,
            advice_level: 0,
            hp_pct: 255,
            is_police_subject: 0,
            dist: 0.0,
            rel_z: 0.0,
            speed: 0.0,
            facing_deg: 0,
            title: [0; 56],
            badge: [0; 24],
            subtitle: [0; 80],
            cell_labels: [[0; 24]; 6],
            cell_values: [[0; 48]; 6],
            cell_tones: [0; 6],
            pad_cells: [0; 2],
            tactic_text: [0; 112],
            tech_footer: [0; 88],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RenderPoliceSubject {
    pub subject_type: u8, // 0=none, 1=player, 2=npc, 3=cleared
    pub pad: [u8; 3],
    pub tag: [u8; 16],
    pub title: [u8; 40],
    pub detail: [u8; 36],
}

impl Default for RenderPoliceSubject {
    fn default() -> Self {
        Self {
            subject_type: 0,
            pad: [0; 3],
            tag: [0; 16],
            title: [0; 40],
            detail: [0; 36],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RenderPoliceWing {
    pub live: u8,
    pub stars: u8,
    pub subject_count: u8,
    pub dispatched: u8,
    pub arrived: u8,
    pub fighting: u8,
    pub dead: u8,
    pub patrol: u8,
    pub armored: u8,
    pub air: u8,
    pub pad: [u8; 2],
    pub phase_text: [u8; 56],
    pub footer_text: [u8; 64],
    pub subjects: [RenderPoliceSubject; 4],
}

impl Default for RenderPoliceWing {
    fn default() -> Self {
        Self {
            live: 0,
            stars: 0,
            subject_count: 0,
            dispatched: 0,
            arrived: 0,
            fighting: 0,
            dead: 0,
            patrol: 0,
            armored: 0,
            air: 0,
            pad: [0; 2],
            phase_text: [0; 56],
            footer_text: [0; 64],
            subjects: [RenderPoliceSubject::default(); 4],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RenderCockpit {
    pub anim: f32,
    pub speed_kmh: f32,
    pub g_force: f32,
    pub slope_pct: f32,
    pub altitude_m: f32,
    pub heading_deg: f32,
    pub hull_pct: u8,
    pub gear: u8,
    pub near_law_count: u8,
    pub pad: u8,
    pub veh_title: [u8; 56],
    pub veh_sub: [u8; 48],
}

impl Default for RenderCockpit {
    fn default() -> Self {
        Self {
            anim: 0.0,
            speed_kmh: 0.0,
            g_force: 0.0,
            slope_pct: 0.0,
            altitude_m: 0.0,
            heading_deg: 0.0,
            hull_pct: 255,
            gear: 0,
            near_law_count: 0,
            pad: 0,
            veh_title: [0; 56],
            veh_sub: [0; 48],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RenderThreatFeedItem {
    pub kind: u8,
    pub alert_pct: u8,
    pub pad: [u8; 2],
    pub dist: f32,
    pub title: [u8; 40],
    pub sub: [u8; 40],
    pub dir_tag: [u8; 16],
}

impl Default for RenderThreatFeedItem {
    fn default() -> Self {
        Self {
            kind: 0,
            alert_pct: 0,
            pad: [0; 2],
            dist: 0.0,
            title: [0; 40],
            sub: [0; 40],
            dir_tag: [0; 16],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RenderAwakening {
    pub active: u8,
    pub icon_id: u8,
    pub revoked: u8,
    pub pad0: u8,
    pub rgb: [u8; 3],
    pub pad1: u8,
    pub age: f32,
    pub duration: f32,
    pub proto_tag: [u8; 48],
    pub title: [u8; 64],
    pub sub: [u8; 96],
}

impl Default for RenderAwakening {
    fn default() -> Self {
        Self {
            active: 0,
            icon_id: 0,
            revoked: 0,
            pad0: 0,
            rgb: [66, 227, 255],
            pad1: 0,
            age: 0.0,
            duration: 3.9,
            proto_tag: [0; 48],
            title: [0; 64],
            sub: [0; 96],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RenderHudNotice {
    pub active: u8,
    pub icon_id: u8,
    pub revoked: u8,
    pub pad0: u8,
    pub rgb: [u8; 3],
    pub pad1: u8,
    pub age: f32,
    pub duration: f32,
    pub title: [u8; 64],
    pub sub: [u8; 96],
}

impl Default for RenderHudNotice {
    fn default() -> Self {
        Self {
            active: 0,
            icon_id: 0,
            revoked: 0,
            pad0: 0,
            rgb: [66, 227, 255],
            pad1: 0,
            age: 0.0,
            duration: 4.4,
            title: [0; 64],
            sub: [0; 96],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RenderArsenal {
    pub scanner_open: u8,
    pub scanner_mode: u8,       // 0=off, 1=passive, 2=active
    pub focus_native_active: u8,
    pub cyberdeck_enabled: u8,  // 1=显示黑客选项单，0=仅显示信息卡
    pub hack_kind: u8,          // 0=none, 1=ped, 2=veh
    pub hack_selected: u8,      // 0..4
    pub hack_uploading: u8,     // 0/1
    pub hack_active_idx: u8,
    pub aim_mode: u8,
    pub aim_locked: u8,
    pub aim_is_heart: u8,
    pub parry_mode: u8,
    pub parry_state: u8,        // 0=idle, 1=windup, 2=parried, 3=riposte
    pub reticle_mode: u8,       // 0=off, 1=active_scan_only, 2=always
    pub hack_count: u8,         // 当前黑客选项行数（1..5，默认 5；ATM/Alarm=2，CCTV=3）
    pub pad_a: [u8; 5],
    pub scanner_anim: f32,
    pub dpi_scale: f32,         // 真实显示器 DPI 倍率（GetDpiForMonitor / 96.0；<=0.1 按分辨率）
    pub reserved_f1: f32,
    pub hack_upload_frac: f32,
    pub hack_target_sx: f32,
    pub hack_target_sy: f32,
    pub hack_detonate_rem: f32,
    pub aim_fov_norm: f32,
    pub aim_bone_sx: f32,
    pub aim_bone_sy: f32,
    pub aim_dist: f32,
    pub parry_angle: f32,
    pub parry_dist: f32,
    pub parry_flash: f32,
    pub f2_sweep_age: f32,
    pub hack_names: [[u8; 32]; 5],
    pub hack_upload_label: [u8; 40],
    pub aim_pill_text: [u8; 56],
    pub parry_pill_text: [u8; 56],
}

impl Default for RenderArsenal {
    fn default() -> Self {
        Self {
            scanner_open: 0,
            scanner_mode: SCAN_MODE_PASSIVE,
            focus_native_active: 0,
            cyberdeck_enabled: 1,
            hack_kind: 0,
            hack_selected: 0,
            hack_uploading: 0,
            hack_active_idx: 0,
            aim_mode: AIM_OFF,
            aim_locked: 0,
            aim_is_heart: 0,
            parry_mode: PARRY_OFF,
            parry_state: 0,
            reticle_mode: RETICLE_MODE_ACTIVE_ONLY,
            hack_count: 5,
            pad_a: [0; 5],
            scanner_anim: 0.0,
            dpi_scale: 0.0,
            reserved_f1: 0.0,
            hack_upload_frac: 0.0,
            hack_target_sx: 0.5,
            hack_target_sy: 0.5,
            hack_detonate_rem: -1.0,
            aim_fov_norm: 0.0,
            aim_bone_sx: 0.5,
            aim_bone_sy: 0.5,
            aim_dist: 0.0,
            parry_angle: 0.0,
            parry_dist: 999.0,
            parry_flash: 0.0,
            f2_sweep_age: -1.0,
            hack_names: [[0; 32]; 5],
            hack_upload_label: [0; 40],
            aim_pill_text: [0; 56],
            parry_pill_text: [0; 56],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RenderFrame {
    pub game_window: usize,
    pub menu_window: usize,
    pub protocol_mask: u64,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub safe_left: f32,
    pub safe_width: f32,
    pub theme: u8,
    pub reticle_style: u8,
    pub stealth_level: u8,
    pub english: u8,
    pub has_focus: u8,
    pub anchor_mode: u8,
    pub npc_esp_mode: u8,
    pub veh_esp_mode: u8,
    pub veh_dwell_charging: u8,
    pub veh_scan_enabled: u8,
    pub sys_style: u8,
    pub hud_notice_count: u8,
    pub layer_flags: u32,
    pub opacity: f32,
    pub max_range: f32,
    pub snap_radius: f32,
    pub cam_yaw_deg: f32,
    pub focus_anim: f32,
    pub focus_scan_age: f32,
    pub veh_ready_age: f32,
    pub reticle_lock_anim: f32,
    pub veh_dwell_frac: f32,
    pub sonar_time: f32,
    pub clear_toast_age: f32,
    pub anim_time_sec: f32,
    pub focus_screen_x: f32,
    pub focus_screen_top: f32,
    pub focus_screen_bottom: f32,
    pub left_wing_h: f32,
    pub right_wing_h: f32,
    pub left_sweep: f32,
    pub right_sweep: f32,
    pub left_rgb: [f32; 3],
    pub left_count_flash: [f32; 5],
    pub mod_rack_h: f32,
    pub mod_rack_alpha: f32,
    pub bus_flash: [f32; 5],
    pub tracked_count: u32,
    pub hostile_count: u32,
    pub gang_count: u32,
    pub guard_count: u32,
    pub law_count: u32,
    pub vehicle_count: u32,
    pub corpse_count: u32,
    pub target_count: u32,
    pub focus_index: i32,
    pub threat_feed_count: u32,
    pub veh_dwell_ms: u32,
    pub world_loc_line: [u8; 96],
    pub world_time_line: [u8; 96],
    pub clear_toast_title: [u8; 56],
    pub clear_toast_sub: [u8; 72],
    pub threat_feed: [RenderThreatFeedItem; 3],
    pub police: RenderPoliceWing,
    pub cockpit: RenderCockpit,
    pub focus: RenderFocusInfo,
    pub awakening: RenderAwakening,
    pub hud_notices: [RenderHudNotice; 2],
    pub arsenal: RenderArsenal,
    pub targets: [RenderTarget; MAX_TARGETS],
    pub v5: crate::v5_features::V5HudSnapshot,
    pub v5_loot_alpha: f32,
    pub v5_standalone_only: u8,
    pub v5_pad: [u8; 3],
    pub v5_ext: crate::v5_features::V5ExtHud,
}

impl Default for RenderFrame {
    fn default() -> Self {
        Self {
            game_window: 0,
            menu_window: 0,
            protocol_mask: 0,
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            safe_left: 0.0,
            safe_width: 0.0,
            theme: 0,
            reticle_style: RETICLE_BRACKETS,
            stealth_level: STEALTH_UNDETECTED,
            english: 0,
            has_focus: 0,
            anchor_mode: ANCHOR_TARGET,
            npc_esp_mode: ESP_FILTER_DOTS,
            veh_esp_mode: ESP_FILTER_OFF,
            veh_dwell_charging: 0,
            veh_scan_enabled: 1,
            sys_style: SYS_STYLE_CORE,
            hud_notice_count: 0,
            layer_flags: DEFAULT_LAYERS,
            opacity: 0.94,
            max_range: 75.0,
            snap_radius: 0.0,
            cam_yaw_deg: 0.0,
            focus_anim: 0.0,
            focus_scan_age: 0.0,
            veh_ready_age: 99.0,
            reticle_lock_anim: 0.0,
            veh_dwell_frac: 0.0,
            sonar_time: -1.0,
            clear_toast_age: -1.0,
            anim_time_sec: 0.0,
            focus_screen_x: 0.5,
            focus_screen_top: 0.4,
            focus_screen_bottom: 0.6,
            left_wing_h: 124.0,
            right_wing_h: 90.0,
            left_sweep: 0.0,
            right_sweep: 0.0,
            left_rgb: [94.0, 240.0, 168.0],
            left_count_flash: [0.0; 5],
            mod_rack_h: 0.0,
            mod_rack_alpha: 0.0,
            bus_flash: [0.0; 5],
            tracked_count: 0,
            hostile_count: 0,
            gang_count: 0,
            guard_count: 0,
            law_count: 0,
            vehicle_count: 0,
            corpse_count: 0,
            target_count: 0,
            focus_index: -1,
            threat_feed_count: 0,
            veh_dwell_ms: 450,
            world_loc_line: [0; 96],
            world_time_line: [0; 96],
            clear_toast_title: [0; 56],
            clear_toast_sub: [0; 72],
            threat_feed: [RenderThreatFeedItem::default(); 3],
            police: RenderPoliceWing::default(),
            cockpit: RenderCockpit::default(),
            focus: RenderFocusInfo::default(),
            awakening: RenderAwakening::default(),
            hud_notices: [RenderHudNotice::default(); 2],
            arsenal: RenderArsenal::default(),
            targets: [RenderTarget::default(); MAX_TARGETS],
            v5: crate::v5_features::V5HudSnapshot::default(),
            v5_loot_alpha: 0.0,
            v5_standalone_only: 0,
            v5_pad: [0; 3],
            v5_ext: crate::v5_features::V5ExtHud::default(),
        }
    }
}

const _: () = assert!(
    size_of::<RenderTarget>() == 164
        && size_of::<RenderFocusInfo>() == 820
        && size_of::<RenderPoliceSubject>() == 96
        && size_of::<RenderPoliceWing>() == 516
        && size_of::<RenderCockpit>() == 132
        && size_of::<RenderThreatFeedItem>() == 104
        && size_of::<RenderAwakening>() == 224
        && size_of::<RenderHudNotice>() == 176
        && size_of::<RenderArsenal>() == 392
        && std::mem::offset_of!(RenderFrame, world_loc_line) == 244
        && std::mem::offset_of!(RenderFrame, awakening) == 2344
        && std::mem::offset_of!(RenderFrame, arsenal) == 2920
        && std::mem::offset_of!(RenderFrame, targets) == 3312
        && std::mem::offset_of!(RenderFrame, v5) == 3312 + MAX_TARGETS * 164
        && std::mem::offset_of!(RenderFrame, v5_ext) == 3312 + MAX_TARGETS * 164 + 2008
        && size_of::<RenderFrame>() == 3312 + MAX_TARGETS * 164 + 2008 + 224
);

unsafe extern "C" {
    fn mandy_esp_v1_scan(base: usize, max_range: f32, flags: u32, out: *mut RawSnapshot) -> i32;
    fn mandy_esp_set_focus_time_scale(scale: f32);
    fn mandy_esp_cyberware_submit(kind: u32, target_handle: u32, arg: u32) -> u32;
    fn mandy_esp_cyberware_poll_receipt(
        out_seq: *mut u32,
        out_kind: *mut u32,
        out_status: *mut i32,
        out_count: *mut u32,
    ) -> i32;
    fn mandy_esp_cyberware_tick(base: usize) -> i32;
    #[cfg(test)]
    fn mandy_esp_cyberware_test() -> i32;
}

pub(crate) fn copy_cstr<const N: usize>(dst: &mut [u8; N], text: &str) {
    dst.fill(0);
    if N <= 1 {
        return;
    }
    let bytes = text.as_bytes();
    let mut len = bytes.len().min(N - 1);
    while len > 0 && !text.is_char_boundary(len) {
        len -= 1;
    }
    dst[..len].copy_from_slice(&bytes[..len]);
}

fn cstr_to_str(buf: &[u8]) -> &str {
    let len = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    std::str::from_utf8(&buf[..len]).unwrap_or("")
}

pub(crate) fn effective_hud_scale(height: u32, dpi_scale: f32) -> f32 {
    let h = height.max(1) as f32;
    let res_scale = h / 1080.0;
    let win_dpi = if dpi_scale.is_finite() && dpi_scale > 1.01 {
        dpi_scale.clamp(1.0, 3.0)
    } else {
        0.0
    };
    let max_safe = (h / 640.0).clamp(0.78, 3.0);
    res_scale.max(win_dpi).clamp(0.78, max_safe)
}

pub(crate) fn safe_frame_rect(width: u32, height: u32) -> (f32, f32) {
    let w = width.max(1) as f32;
    let h = height.max(1) as f32;
    if w / h > 2.05 {
        let safe_w = (h * (16.0 / 9.0)).min(w);
        ((w - safe_w) * 0.5, safe_w)
    } else {
        (0.0, w)
    }
}

pub(crate) fn wrap_deg_180(deg: f32) -> f32 {
    let mut d = (deg + 180.0).rem_euclid(360.0) - 180.0;
    if d <= -180.0 {
        d += 360.0;
    }
    d
}

pub(crate) fn compute_radar_coords(
    rel_x: f32,
    rel_y: f32,
    fwd_x: f32,
    fwd_y: f32,
    cam_yaw_deg: f32,
    max_range: f32,
) -> (f32, f32, f32, f32, f32) {
    let bearing_deg = rel_x.atan2(rel_y).to_degrees().rem_euclid(360.0);
    let rel_angle_deg = wrap_deg_180(bearing_deg - cam_yaw_deg);
    let rel_angle_rad = rel_angle_deg.to_radians();

    let yaw_rad = cam_yaw_deg.to_radians();
    let (sy, cy) = yaw_rad.sin_cos();
    let right = rel_x * cy - rel_y * sy;
    let forward = rel_x * sy + rel_y * cy;
    let hdist = right.hypot(forward);
    let range = max_range.max(1.0);
    let clamped = (hdist.min(range * 0.96)) / range;
    let (radar_x, radar_y) = if hdist > 0.001 {
        ((right / hdist) * clamped, (forward / hdist) * clamped)
    } else {
        (0.0, 0.0)
    };

    let npc_right = fwd_x * cy - fwd_y * sy;
    let npc_fwd = fwd_x * sy + fwd_y * cy;
    let radar_cone_angle = (-npc_fwd).atan2(npc_right);

    (bearing_deg, rel_angle_rad, radar_x, radar_y, radar_cone_angle)
}

pub(crate) fn facing_angle_to_player_deg(rel_x: f32, rel_y: f32, fwd_x: f32, fwd_y: f32) -> i32 {
    let hdist = rel_x.hypot(rel_y);
    let flen = fwd_x.hypot(fwd_y);
    if hdist < 0.05 || flen < 0.001 {
        return 90;
    }
    let to_player_x = -rel_x / hdist;
    let to_player_y = -rel_y / hdist;
    let dot = ((fwd_x / flen) * to_player_x + (fwd_y / flen) * to_player_y).clamp(-1.0, 1.0);
    dot.acos().to_degrees().round() as i32
}

/// 判断目标当前是否已被被动 ESP 绘制了「完整透视线框」（用于决定是否允许准星落在 ESP 框上直接触发扫描）。
/// 注意：平民微点模式下平民只画 2px 微点而无方框，不算方框；仅威胁/全显/声呐或非平民目标才绘制透视方框。
pub(crate) fn has_esp_wireframe_box(t: &RawTarget, cfg: EspConfig, sonar_active: bool) -> bool {
    if t.extra_flags & EXTRA_ACTIVE_ONLY != 0 {
        return false;
    }
    if t.kind == KIND_CORPSE {
        return cfg.has_layer(LAYER_SHOW_CORPSES) && (cfg.npc_esp_mode != ESP_FILTER_OFF || sonar_active);
    }
    if is_city_facility(t.kind) {
        return false;
    }

    if t.kind == KIND_VEHICLE {
        if cfg.veh_esp_mode == ESP_FILTER_OFF {
            return sonar_active;
        }
        if t.extra_flags & EXTRA_VEH_THREAT != 0 || sonar_active {
            return true;
        }
        return cfg.veh_esp_mode == ESP_FILTER_ALL;
    }
    if cfg.npc_esp_mode == ESP_FILTER_OFF {
        return sonar_active;
    }
    if t.kind != KIND_CIVILIAN || sonar_active {
        return true;
    }
    cfg.npc_esp_mode == ESP_FILTER_ALL
}

/// 判断目标当前是否已被被动 ESP 线框标出（用于决定是否允许穿墙义眼扫描）。
pub(crate) fn is_passively_marked(t: &RawTarget, cfg: EspConfig, sonar_active: bool) -> bool {
    if t.extra_flags & EXTRA_ACTIVE_ONLY != 0 {
        return false;
    }
    if t.kind == KIND_CORPSE {
        return cfg.has_layer(LAYER_SHOW_CORPSES) && (cfg.npc_esp_mode != ESP_FILTER_OFF || sonar_active);
    }
    if is_city_facility(t.kind) {
        return false;
    }

    if t.kind == KIND_VEHICLE {
        if cfg.veh_esp_mode == ESP_FILTER_OFF {
            return sonar_active;
        }
        if t.extra_flags & EXTRA_VEH_THREAT != 0 || sonar_active {
            return true;
        }
        return cfg.veh_esp_mode != ESP_FILTER_THREATS;
    }
    // NPC（敌对 / 帮派 / 安保 / 执法 / 平民）
    if cfg.npc_esp_mode == ESP_FILTER_OFF {
        return sonar_active;
    }
    if t.kind != KIND_CIVILIAN || sonar_active {
        return true;
    }
    cfg.npc_esp_mode != ESP_FILTER_THREATS
}

fn target_screen_box_norm(t: &RawTarget, aspect: f32) -> (f32, f32, f32, f32) {
    let bh = (t.screen_bottom - t.screen_top).max(0.012);
    let width_ratio = match t.kind {
        KIND_VEHICLE => 0.95,
        KIND_CCTV | KIND_ALARM => 0.85,
        KIND_ATM => 0.58,
        KIND_CORPSE => 0.72,
        _ => 0.30,
    };
    let half_w = (bh * width_ratio / aspect.max(0.8)).clamp(0.008, 0.22);
    (
        t.screen_x - half_w,
        t.screen_x + half_w,
        t.screen_top,
        t.screen_bottom,
    )
}

/// v3.4 3D 物理模型精准射线 + 非 ESP 严禁穿墙锁定选择器：
/// 1) 射线 1 (`ray_visible_handle`): 真实击中无遮挡 3D Ped 胶囊 / 载具碰撞体 → 直接精准锁定；
/// 2) 射线 2 (`ray_esp_handle`): 仅当该墙后目标当前已被被动 ESP 线框标记时才允许穿透锁定；
/// 3) 墙体遮挡拦截 (`ray_blocked != 0`): 射线击中墙体/地形时严禁降级穿墙扫描未标记目标；
/// 4) 仅在无遮挡 (`ray_blocked == 0`) 时按配置的辅助半径 (`snap_radius`) 或 430m+ 超远距狙击窄锥补充锁定。
#[derive(Default)]
pub(crate) struct AutoFocusSelector {
    locked_handle: u32,
}

impl AutoFocusSelector {
    pub(crate) fn select(
        &mut self,
        snapshot: &RawSnapshot,
        viewport_aspect: f32,
        cfg: EspConfig,
        sonar_active: bool,
        scanner_open: bool,
    ) -> Option<usize> {
        if !cfg.target_scan_active(scanner_open) {
            self.locked_handle = 0;
            return None;
        }
        let count = (snapshot.count as usize).min(MAX_TARGETS);
        let targets = &snapshot.targets[..count];
        let has_raycast = snapshot.capabilities & CAP_RAYCAST != 0;

        // 第 1 层：无遮挡 3D 物理碰撞模型精准命中
        if snapshot.ray_visible_handle != 0
            && let Some(idx) = targets
                .iter()
                .position(|t| t.handle == snapshot.ray_visible_handle && self.is_selectable(t, cfg, scanner_open))
        {
            self.locked_handle = targets[idx].handle;
            return Some(idx);
        }

        // 第 2 层：穿透射线命中（仅当该目标已被被动 ESP 线框标出时才允许穿墙分析！）
        if snapshot.ray_esp_handle != 0
            && let Some(idx) = targets.iter().position(|t| {
                t.handle == snapshot.ray_esp_handle
                    && self.is_selectable(t, cfg, scanner_open)
                    && is_passively_marked(t, cfg, sonar_active)
            })
        {
            self.locked_handle = targets[idx].handle;
            return Some(idx);
        }

        let aspect = viewport_aspect.clamp(1.0, 4.2);

        // 第 3 层：若射线命中墙体/掩体/地形，仅允许命中「已被被动 ESP 透视线框标出」且准星直落其框内的目标；
        // 对未开启 ESP 透视（或仅微点无方框）的墙后目标严禁穿墙分析！
        if has_raycast && snapshot.ray_blocked != 0 {
            let mut best_esp_box: Option<(usize, f32)> = None;
            for (i, t) in targets.iter().enumerate() {
                if !self.is_selectable(t, cfg, scanner_open) || !has_esp_wireframe_box(t, cfg, sonar_active) {
                    continue;
                }
                let (l, r, top, bot) = target_screen_box_norm(t, aspect);
                let pad_x = 0.004 / (aspect / (16.0 / 9.0)).max(0.75);
                let pad_y = 0.004;
                if 0.5 >= l - pad_x
                    && 0.5 <= r + pad_x
                    && 0.5 >= top - pad_y
                    && 0.5 <= bot + pad_y
                    && best_esp_box.is_none_or(|(_, best_dist)| t.dist < best_dist)
                {
                    best_esp_box = Some((i, t.dist));
                }
            }
            let picked = best_esp_box.map(|(i, _)| i);
            self.locked_handle = picked.map_or(0, |i| targets[i].handle);
            return picked;
        }

        let snap_limit = cfg.snap_radius();

        // 默认「模型精准 (3D 射线)」档（snap_limit == 0）且射线可用时：
        // - 近距（< 85m）无遮挡目标坚持 3D 物理模型射线精准命中，杜绝近景粗矩形空角误触；
        // - 中远距（>= 85m，引擎可能已卸载远距 LOD 物理碰撞胶囊但渲染模型仍清晰可见）：
        //   只要准星落在模型投影框内或极窄狙击光学中心（<= 1.8%），即刻触发全距离义眼扫描！
        if has_raycast && snap_limit <= 0.0001 {
            let mut best_far: Option<(usize, f32)> = None;
            for (i, t) in targets.iter().enumerate() {
                if !self.is_selectable(t, cfg, scanner_open) || t.dist < 85.0 {
                    continue;
                }
                let (l, r, top, bot) = target_screen_box_norm(t, aspect);
                let inside_box = 0.5 >= l - 0.003
                    && 0.5 <= r + 0.003
                    && 0.5 >= top - 0.003
                    && 0.5 <= bot + 0.003;
                let dx = (t.screen_x - 0.5) * aspect;
                let dy = t.screen_y - 0.5;
                let d = dx.hypot(dy);
                if (inside_box || d <= 0.018) && best_far.is_none_or(|(_, bd)| d < bd) {
                    best_far = Some((i, d));
                }
            }
            let picked = best_far.map(|(i, _)| i);
            self.locked_handle = picked.map_or(0, |i| targets[i].handle);
            return picked;
        }

        // 辅助容差档（3% / 6% / 10%）或无射线能力回退：仅在无墙体遮挡时生效
        let effective_snap = if has_raycast { snap_limit } else { snap_limit.max(0.03) };
        let hold_limit = effective_snap * 1.18;

        // 前景屏幕框直击（3D 距离近景优先）
        let mut best_direct: Option<(usize, f32)> = None;
        for (i, t) in targets.iter().enumerate() {
            if !self.is_selectable(t, cfg, scanner_open) {
                continue;
            }
            let (l, r, top, bot) = target_screen_box_norm(t, aspect);
            let pad_x = (if t.kind == KIND_CORPSE { 0.010 } else { 0.004 }) / (aspect / (16.0 / 9.0)).max(0.75);
            let pad_y = if t.kind == KIND_CORPSE { 0.010 } else { 0.004 };
            if 0.5 >= l - pad_x
                && 0.5 <= r + pad_x
                && 0.5 >= top - pad_y
                && 0.5 <= bot + pad_y
                && best_direct.is_none_or(|(_, best_dist)| t.dist < best_dist)
            {
                best_direct = Some((i, t.dist));
            }
        }
        if let Some((idx, _)) = best_direct {
            self.locked_handle = targets[idx].handle;
            return Some(idx);
        }

        // 边缘磁吸容差
        let mut best_snap: Option<(usize, f32)> = None;
        for (i, t) in targets.iter().enumerate() {
            if !self.is_selectable(t, cfg, scanner_open) {
                continue;
            }
            let (l, r, top, bot) = target_screen_box_norm(t, aspect);
            let cx = 0.5f32.clamp(l, r);
            let cy = 0.5f32.clamp(top, bot);
            let dx = (0.5 - cx) * aspect;
            let dy = 0.5 - cy;
            let edge_dist = dx.hypot(dy);
            let is_prev = self.locked_handle != 0 && t.handle == self.locked_handle;
            let limit = if is_prev { hold_limit } else { effective_snap };
            if edge_dist > limit {
                continue;
            }
            let threat_bias = match t.kind {
                KIND_HOSTILE => -0.008,
                KIND_GANG | KIND_GUARD | KIND_LAW => -0.005,
                KIND_VEHICLE => 0.004,
                _ => 0.0,
            };
            let depth_bias = (t.dist / 400.0).min(0.03);
            let hold_bias = if is_prev { -0.008 } else { 0.0 };
            let score = edge_dist + threat_bias + depth_bias + hold_bias;
            if best_snap.is_none_or(|(_, best_score)| score < best_score) {
                best_snap = Some((i, score));
            }
        }

        let picked = best_snap.map(|(i, _)| i);
        self.locked_handle = picked.map_or(0, |i| targets[i].handle);
        picked
    }

    fn is_selectable(&self, t: &RawTarget, cfg: EspConfig, scanner_open: bool) -> bool {
        if t.flags & FLAG_ON_SCREEN == 0 {
            return false;
        }
        match t.kind {
            KIND_VEHICLE => cfg.veh_scan_active(scanner_open),
            KIND_CORPSE => cfg.has_layer(LAYER_SHOW_CORPSES),
            KIND_CCTV | KIND_ATM | KIND_ALARM => cfg.cyberdeck_enabled && cfg.city_hack_enabled,
            _ => true,
        }
    }

    pub(crate) fn reset(&mut self) {
        self.locked_handle = 0;
    }
}

// ============================================================================
// 240Hz 帧间平滑、动态双翼动画、主角系统协议觉醒横幅与通知队列
// ============================================================================

#[derive(Clone)]
struct ActiveAwakening {
    event: AwakeningEvent,
    age: f32,
    duration: f32,
}

#[derive(Clone)]
struct ActiveNoticeRow {
    title: String,
    sub: String,
    rgb: [u8; 3],
    icon_id: u8,
    revoked: bool,
    age: f32,
    duration: f32,
}

pub(crate) struct EspMotionTracker {
    selector: AutoFocusSelector,
    focus_anim: f32,
    focus_scan_age: f32,
    veh_ready_age: f32,
    prev_locked_handle: u32,
    reticle_lock_anim: f32,
    last_focus_handle: u32,
    last_focus_info: Option<RenderFocusInfo>,
    last_focus_box: (f32, f32, f32),
    last_focus_hack_kind: u8,
    veh_dwell_handle: u32,
    veh_dwell_sec: f32,
    veh_dwell_frac: f32,
    veh_intent_ready: bool,
    cockpit_anim: f32,
    smooth_speed_kmh: f32,
    smooth_g_force: f32,
    last_sonar_seq: u32,
    sonar_time: f32,
    had_active_combat: bool,
    clear_stable_sec: f32,
    clear_toast_age: f32,
    // v3.4 动态双翼与 NEURAL OS 连续动效
    left_wing_h: f32,
    right_wing_h: f32,
    left_mode_key: u8,
    left_sweep: f32,
    left_rgb: [f32; 3],
    left_prev_counts: [u32; 5],
    left_count_flash: [f32; 5],
    right_case_key: u32,
    right_sweep: f32,
    mod_rack_h: f32,
    mod_rack_alpha: f32,
    bus_flash: [f32; 5],
    awakening: Option<ActiveAwakening>,
    hud_notices: VecDeque<ActiveNoticeRow>,
    last_tick: Option<Instant>,
}

impl Default for EspMotionTracker {
    fn default() -> Self {
        Self {
            selector: AutoFocusSelector::default(),
            focus_anim: 0.0,
            focus_scan_age: 0.0,
            veh_ready_age: 99.0,
            prev_locked_handle: 0,
            reticle_lock_anim: 0.0,
            last_focus_handle: 0,
            last_focus_info: None,
            last_focus_box: (0.5, 0.4, 0.6),
            last_focus_hack_kind: 0,
            veh_dwell_handle: 0,
            veh_dwell_sec: 0.0,
            veh_dwell_frac: 0.0,
            veh_intent_ready: false,
            cockpit_anim: 0.0,
            smooth_speed_kmh: 0.0,
            smooth_g_force: 0.0,
            last_sonar_seq: 0,
            sonar_time: -1.0,
            had_active_combat: false,
            clear_stable_sec: 0.0,
            clear_toast_age: -1.0,
            left_wing_h: 124.0,
            right_wing_h: 90.0,
            left_mode_key: 0,
            left_sweep: 0.0,
            left_rgb: [94.0, 240.0, 168.0],
            left_prev_counts: [0; 5],
            left_count_flash: [0.0; 5],
            right_case_key: 0,
            right_sweep: 0.0,
            mod_rack_h: 0.0,
            mod_rack_alpha: 0.0,
            bus_flash: [0.0; 5],
            awakening: None,
            hud_notices: VecDeque::with_capacity(2),
            last_tick: None,
        }
    }
}

impl EspMotionTracker {
    pub(crate) fn reset(&mut self) {
        self.selector.reset();
        self.focus_anim = 0.0;
        self.focus_scan_age = 0.0;
        self.veh_ready_age = 99.0;
        self.prev_locked_handle = 0;
        self.reticle_lock_anim = 0.0;
        self.last_focus_handle = 0;
        self.last_focus_info = None;
        self.last_focus_hack_kind = 0;
        self.veh_dwell_handle = 0;
        self.veh_dwell_sec = 0.0;
        self.veh_dwell_frac = 0.0;
        self.veh_intent_ready = false;
        self.cockpit_anim = 0.0;
        self.smooth_speed_kmh = 0.0;
        self.smooth_g_force = 0.0;
        self.sonar_time = -1.0;
        self.had_active_combat = false;
        self.clear_stable_sec = 0.0;
        self.clear_toast_age = -1.0;
        self.left_sweep = 0.0;
        self.right_sweep = 0.0;
        self.left_count_flash = [0.0; 5];
        self.bus_flash = [0.0; 5];
        self.awakening = None;
        self.hud_notices.clear();
        self.last_tick = None;
    }

    pub(crate) fn step_frame(
        &mut self,
        bundle: &SnapshotBundle,
        now: Instant,
        interpolate: bool,
        viewport: Viewport,
        anim_time_sec: f32,
    ) -> RenderFrame {
        let dt = self
            .last_tick
            .map_or(1.0 / 240.0, |p| now.saturating_duration_since(p).as_secs_f32())
            .clamp(0.001, 0.05);
        self.last_tick = Some(now);

        let sonar_seq = SONAR_SEQ.load(Ordering::Acquire);
        if sonar_seq != self.last_sonar_seq {
            self.last_sonar_seq = sonar_seq;
            self.sonar_time = 0.0;
        }
        if self.sonar_time >= 0.0 {
            self.sonar_time += dt;
            if self.sonar_time >= 4.2 {
                self.sonar_time = -1.0;
                SONAR_ACTIVE.store(false, Ordering::Release);
            }
        }

        let snap: Box<RawSnapshot> = if interpolate {
            if let Some((_, prev_snap)) = &bundle.prev {
                let u = (now.saturating_duration_since(bundle.curr.0).as_secs_f32()
                    / bundle.native_dt_sec.clamp(0.005, 0.035))
                .clamp(0.0, 1.0);
                interpolate_snapshots(prev_snap, &bundle.curr.1, u)
            } else {
                bundle.curr.1.clone()
            }
        } else {
            bundle.curr.1.clone()
        };

        let scan_engaged_now = bundle.config.active_scan_mode() && is_active_scan_engaged();
        let scan_active_now = bundle.config.target_scan_active(scan_engaged_now);
        let police_live = crate::overlay::current_police_hud();
        let mut frame = build_render_frame_full(
            &snap,
            bundle.config,
            &mut self.selector,
            viewport,
            anim_time_sec,
            police_live,
            self.sonar_time,
            scan_engaged_now,
        );

        let locked_idx = if frame.focus_index >= 0 && (frame.focus_index as usize) < (frame.target_count as usize) {
            Some(frame.focus_index as usize)
        } else {
            None
        };
        let locked_raw_handle = locked_idx
            .and_then(|idx| snap.targets.get(idx))
            .map_or(0, |t| t.handle);
        let locked_is_vehicle = locked_idx.is_some_and(|idx| frame.targets[idx].kind == KIND_VEHICLE);

        if locked_raw_handle != self.prev_locked_handle {
            self.prev_locked_handle = locked_raw_handle;
            self.focus_scan_age = 0.0;
            self.veh_ready_age = 99.0;
            if locked_raw_handle != 0 {
                self.focus_anim = self.focus_anim.min(0.12);
            }
        } else if locked_raw_handle != 0 {
            self.focus_scan_age = (self.focus_scan_age + dt).min(60.0);
        }

        // 主动义眼扫描期间（热键或按住右键瞄准）载具一律 0ms 秒锁（便于立即触发信息卡与黑客）
        let dwell_ms = if scan_engaged_now { 0 } else { bundle.config.veh_dwell_ms() };
        if locked_is_vehicle && locked_raw_handle != 0 && bundle.config.veh_scan_active(scan_engaged_now) {
            if dwell_ms == 0 {
                let was_ready = self.veh_intent_ready && self.veh_dwell_handle == locked_raw_handle;
                self.veh_dwell_handle = locked_raw_handle;
                self.veh_dwell_sec = 1.0;
                self.veh_dwell_frac = 1.0;
                self.veh_intent_ready = true;
                if !was_ready {
                    self.veh_ready_age = 0.0;
                } else {
                    self.veh_ready_age = (self.veh_ready_age + dt).min(60.0);
                }
            } else if self.veh_dwell_handle != locked_raw_handle {
                self.veh_dwell_handle = locked_raw_handle;
                self.veh_dwell_sec = 0.0;
                self.veh_dwell_frac = 0.0;
                self.veh_intent_ready = false;
                self.veh_ready_age = 99.0;
            } else {
                let was_ready = self.veh_intent_ready;
                self.veh_dwell_sec += dt;
                self.veh_dwell_frac = ((self.veh_dwell_sec * 1000.0) / dwell_ms as f32).clamp(0.0, 1.0);
                if self.veh_dwell_frac >= 1.0 {
                    self.veh_intent_ready = true;
                    if !was_ready {
                        self.veh_ready_age = 0.0;
                    } else {
                        self.veh_ready_age = (self.veh_ready_age + dt).min(60.0);
                    }
                }
            }
        } else {
            self.veh_dwell_handle = 0;
            self.veh_dwell_sec = 0.0;
            self.veh_dwell_frac = 0.0;
            self.veh_intent_ready = false;
            self.veh_ready_age = 99.0;
        }

        let veh_charging = locked_is_vehicle && !self.veh_intent_ready && dwell_ms > 0;
        if veh_charging && let Some(idx) = locked_idx {
            frame.targets[idx].veh_charging = 1;
        }
        frame.veh_dwell_charging = u8::from(veh_charging);
        frame.veh_dwell_frac = self.veh_dwell_frac;
        frame.focus_scan_age = self.focus_scan_age;
        frame.veh_ready_age = self.veh_ready_age;

        let card_allowed = frame.has_focus != 0
            && (!locked_is_vehicle || self.veh_intent_ready)
            && scan_active_now;
        if card_allowed {
            let cur_handle = self.selector.locked_handle;
            if cur_handle != 0 && cur_handle != self.last_focus_handle {
                self.last_focus_handle = cur_handle;
                self.focus_anim = self.focus_anim.min(0.28);
            }
            self.last_focus_info = Some(frame.focus);
            self.last_focus_hack_kind = match locked_idx.map(|i| frame.targets[i].kind) {
                Some(KIND_VEHICLE) => 2,
                Some(KIND_CCTV) => 3,
                Some(KIND_ATM) => 4,
                Some(KIND_ALARM) => 5,
                Some(KIND_CORPSE) | None => 0,
                Some(_) => 1,
            };
            self.last_focus_box = (
                frame.focus_screen_x,
                frame.focus_screen_top,
                frame.focus_screen_bottom,
            );
            self.focus_anim = (self.focus_anim + dt / 0.14).min(1.0);
            self.reticle_lock_anim = (self.reticle_lock_anim + dt / 0.12).min(1.0);
        } else {
            self.focus_anim = (self.focus_anim - dt / 0.125).max(0.0);
            let target_ret = if veh_charging {
                0.35 + 0.35 * self.veh_dwell_frac
            } else {
                0.0
            };
            self.reticle_lock_anim += (target_ret - self.reticle_lock_anim) * (dt * 10.0).min(1.0);
            if self.focus_anim > 0.005 && let Some(info) = self.last_focus_info {
                frame.has_focus = 1;
                frame.layer_flags |= LAYER_TARGET_SCAN;
                frame.focus = info;
                frame.focus_screen_x = self.last_focus_box.0;
                frame.focus_screen_top = self.last_focus_box.1;
                frame.focus_screen_bottom = self.last_focus_box.2;
            } else {
                frame.has_focus = 0;
                self.last_focus_handle = 0;
                self.last_focus_info = None;
                self.last_focus_hack_kind = 0;
            }
        }
        frame.focus_anim = self.focus_anim;
        frame.reticle_lock_anim = self.reticle_lock_anim;

        // 上车科幻驾驶仪表盘平滑过渡 + 实测纵向 G 值
        let show_cockpit = snap.player_in_vehicle != 0 && bundle.config.has_layer(LAYER_COCKPIT);
        let cockpit_target = if show_cockpit { 1.0 } else { 0.0 };
        self.cockpit_anim += (cockpit_target - self.cockpit_anim) * (dt * 8.5).min(1.0);
        let raw_kmh = if snap.player_in_vehicle != 0 {
            (snap.player_veh_speed * 3.6).clamp(0.0, 399.0)
        } else {
            0.0
        };
        let prev_kmh = self.smooth_speed_kmh;
        self.smooth_speed_kmh += (raw_kmh - self.smooth_speed_kmh) * (dt * 12.0).min(1.0);
        let accel_mps2 = ((self.smooth_speed_kmh - prev_kmh) / 3.6) / dt;
        let raw_g = (accel_mps2 / 9.81).clamp(-1.8, 1.6);
        self.smooth_g_force += (raw_g - self.smooth_g_force) * (dt * 6.5).min(1.0);
        frame.cockpit.anim = self.cockpit_anim;
        frame.cockpit.speed_kmh = self.smooth_speed_kmh;
        frame.cockpit.g_force = self.smooth_g_force;
        frame.cockpit.gear = estimate_gear(self.smooth_speed_kmh);

        // ===== 动态双翼（高度/颜色/计数脉冲/状态扫光连续过渡 + 左翼无威胁自动折叠至 124px）=====
        let scale = effective_hud_scale(viewport.height, viewport.dpi_scale);
        let is_wide = frame.safe_left >= 180.0 * scale;

        let counts_now = [
            frame.hostile_count,
            frame.gang_count,
            frame.guard_count,
            frame.law_count,
            frame.vehicle_count,
        ];
        for i in 0..5 {
            if counts_now[i] != self.left_prev_counts[i] {
                self.left_count_flash[i] = 1.0;
                self.left_prev_counts[i] = counts_now[i];
            }
            self.left_count_flash[i] = (self.left_count_flash[i] - dt * 2.4).max(0.0);
        }

        let mode_key = if frame.hostile_count > 0 {
            2u8
        } else if frame.gang_count + frame.guard_count + frame.law_count > 0 {
            1u8
        } else {
            0u8
        };
        if mode_key != self.left_mode_key {
            self.left_mode_key = mode_key;
            self.left_sweep = 1.0;
        }
        self.left_sweep = (self.left_sweep - dt * 2.1).max(0.0);

        let target_rgb: [f32; 3] = match mode_key {
            2 => [255.0, 66.0, 90.0],
            1 => [255.0, 190.0, 61.0],
            _ => [94.0, 240.0, 168.0],
        };
        let col_lerp = (dt * 8.5).min(1.0);
        for i in 0..3 {
            self.left_rgb[i] += (target_rgb[i] - self.left_rgb[i]) * col_lerp;
        }

        let target_left_h = if !is_wide {
            122.0
        } else if frame.threat_feed_count == 0 {
            124.0
        } else {
            148.0 + frame.threat_feed_count.min(3) as f32 * 30.0
        };
        self.left_wing_h += (target_left_h - self.left_wing_h) * (dt * 9.5).min(1.0);

        let right_case_key = (u32::from(frame.police.live) << 16)
            | (u32::from(frame.police.stars) << 8)
            | u32::from(frame.police.subject_count);
        if right_case_key != self.right_case_key {
            self.right_case_key = right_case_key;
            self.right_sweep = 1.0;
        }
        self.right_sweep = (self.right_sweep - dt * 2.1).max(0.0);

        let subj_rows = if frame.police.live != 0 {
            frame.police.subject_count.clamp(1, 4) as f32
        } else {
            0.0
        };
        let target_right_h = if frame.police.live != 0 {
            202.0 + subj_rows * 25.0
        } else {
            90.0
        };
        self.right_wing_h += (target_right_h - self.right_wing_h) * (dt * 9.5).min(1.0);

        // ===== 主角个人系统中枢（NEURAL OS）常驻高度/透明度 & 协议觉醒事件消费 =====
        for bf in &mut self.bus_flash {
            *bf = (*bf - dt * 1.9).max(0.0);
        }
        for ev in drain_pending_events() {
            if (ev.bus as usize) < 5 {
                self.bus_flash[ev.bus as usize] = 1.0;
            }
            if bundle.config.has_layer(LAYER_HUD_NOTIFY) {
                self.hud_notices.push_front(ActiveNoticeRow {
                    title: ev.title.clone(),
                    sub: ev.sub.clone(),
                    rgb: ev.rgb,
                    icon_id: ev.icon_id,
                    revoked: ev.revoked,
                    age: 0.0,
                    duration: 4.4,
                });
                while self.hud_notices.len() > 2 {
                    self.hud_notices.pop_back();
                }
                self.awakening = Some(ActiveAwakening {
                    event: ev,
                    age: 0.0,
                    duration: 3.9,
                });
            }
        }

        if let Some(aw) = &mut self.awakening {
            aw.age += dt;
            if aw.age >= aw.duration {
                self.awakening = None;
            }
        }
        for n in &mut self.hud_notices {
            n.age += dt;
        }
        self.hud_notices.retain(|n| n.age < n.duration);

        let protocol_mask = PROTOCOL_MASK.load(Ordering::Acquire);
        let active_proto_count = (protocol_mask & ((1u64 << PROTOCOL_COUNT) - 1)).count_ones();
        let show_rack = bundle.config.has_layer(LAYER_SYS_CORE)
            && bundle.config.sys_style != SYS_STYLE_AWAKE_ONLY
            && active_proto_count > 0;
        let target_rack_h = if !show_rack {
            0.0
        } else if bundle.config.sys_style == SYS_STYLE_CORE {
            110.0 // 5 维神经总线：30~39 项恒定 110px
        } else {
            let cols = if is_wide { 8u32 } else { 7u32 };
            let rows = active_proto_count.div_ceil(cols);
            let panel_w = if is_wide { 254.0f32 } else { 224.0f32 };
            let gap = 3.5f32;
            let cell = ((panel_w - 18.0 - gap * (cols - 1) as f32) / cols as f32).floor();
            21.0 + rows as f32 * cell + rows.saturating_sub(1) as f32 * gap + 8.0
        };
        let target_rack_alpha = if show_rack { 1.0 } else { 0.0 };
        self.mod_rack_h += (target_rack_h - self.mod_rack_h) * (dt * 11.0).min(1.0);
        self.mod_rack_alpha += (target_rack_alpha - self.mod_rack_alpha) * (dt * 9.0).min(1.0);

        frame.protocol_mask = protocol_mask;
        frame.left_wing_h = self.left_wing_h;
        frame.right_wing_h = self.right_wing_h;
        frame.left_sweep = self.left_sweep;
        frame.right_sweep = self.right_sweep;
        frame.left_rgb = self.left_rgb;
        frame.left_count_flash = self.left_count_flash;
        frame.mod_rack_h = self.mod_rack_h;
        frame.mod_rack_alpha = self.mod_rack_alpha;
        frame.bus_flash = self.bus_flash;

        if bundle.config.has_layer(LAYER_HUD_NOTIFY)
            && let Some(aw) = &self.awakening
        {
            frame.awakening.active = 1;
            frame.awakening.icon_id = aw.event.icon_id;
            frame.awakening.revoked = u8::from(aw.event.revoked);
            frame.awakening.rgb = aw.event.rgb;
            frame.awakening.age = aw.age;
            frame.awakening.duration = aw.duration;
            copy_cstr(&mut frame.awakening.proto_tag, &aw.event.proto_tag);
            copy_cstr(&mut frame.awakening.title, &aw.event.title);
            copy_cstr(&mut frame.awakening.sub, &aw.event.sub);
        }

        if bundle.config.has_layer(LAYER_HUD_NOTIFY) {
            let ncount = self.hud_notices.len().min(2);
            frame.hud_notice_count = ncount as u8;
            for (idx, item) in self.hud_notices.iter().take(ncount).enumerate() {
                frame.hud_notices[idx].active = 1;
                frame.hud_notices[idx].icon_id = item.icon_id;
                frame.hud_notices[idx].revoked = u8::from(item.revoked);
                frame.hud_notices[idx].rgb = item.rgb;
                frame.hud_notices[idx].age = item.age;
                frame.hud_notices[idx].duration = item.duration;
                copy_cstr(&mut frame.hud_notices[idx].title, &item.title);
                copy_cstr(&mut frame.hud_notices[idx].sub, &item.sub);
            }
        }

        // 脱战全清确认微提示
        let active_combat_now = frame.hostile_count > 0 || frame.stealth_level == STEALTH_COMPROMISED;
        if active_combat_now {
            self.had_active_combat = true;
            self.clear_stable_sec = 0.0;
        } else if self.had_active_combat {
            self.clear_stable_sec += dt;
            if self.clear_stable_sec >= 1.2 {
                self.had_active_combat = false;
                self.clear_stable_sec = 0.0;
                if bundle.config.has_layer(LAYER_CLEAR_TOAST) {
                    self.clear_toast_age = 0.0;
                }
            }
        }
        if self.clear_toast_age >= 0.0 {
            self.clear_toast_age += dt;
            if self.clear_toast_age >= 2.6 {
                self.clear_toast_age = -1.0;
            }
        }
        frame.clear_toast_age = self.clear_toast_age;
        if self.clear_toast_age >= 0.0 {
            if bundle.config.english {
                copy_cstr(&mut frame.clear_toast_title, "SECTOR CLEAR // ALL HOSTILES NEUTRALIZED");
                copy_cstr(&mut frame.clear_toast_sub, "Combat disengaged — area returned to stealth");
            } else {
                copy_cstr(&mut frame.clear_toast_title, "SECTOR CLEAR // 威胁已肃清");
                copy_cstr(&mut frame.clear_toast_sub, "确认脱战 · 当前区域无活跃敌对目标");
            }
        }

        // 义眼扫描黑客与独立战斗义体 240Hz 连续状态步进：黑客选项单严格共享信息卡出现机制（card_allowed）
        let locked_target_ctx = if card_allowed {
            locked_idx.and_then(|idx| {
                let rt = &frame.targets[idx];
                let raw = snap.targets.get(idx)?;
                Some(LockedTargetCtx {
                    handle: raw.handle,
                    kind: rt.kind,
                    is_dead: rt.kind == KIND_CORPSE,
                    sx: rt.screen_x,
                    sy: rt.screen_y,
                    name: cstr_to_str(&frame.focus.title).to_owned(),
                })
            })
        } else {
            None
        };
        let fade_hack_kind = if !card_allowed && frame.has_focus != 0 && self.focus_anim > 0.005 {
            self.last_focus_hack_kind
        } else {
            0
        };
        frame.arsenal = step_arsenal_frame(bundle.config, dt, locked_target_ctx, fade_hack_kind);
        frame.arsenal.reticle_mode = if bundle.config.reticle == RETICLE_OFF {
            RETICLE_MODE_OFF
        } else {
            bundle.config.reticle_mode.min(2)
        };
        frame.arsenal.dpi_scale = viewport.dpi_scale;
        frame.v5 = crate::v5_features::latest_snapshot();
        frame.v5_loot_alpha = if bundle.config.enabled && bundle.config.sonar_loot_mode < 3 {
            crate::v5_features::loot_fade_alpha(
                *SONAR_LOOT_AT.lock().unwrap_or_else(std::sync::PoisonError::into_inner),
            )
        } else {
            0.0
        };
        frame.v5_standalone_only = u8::from(!bundle.config.enabled);
        frame.v5_ext = crate::v5_features::latest_ext_hud();

        frame
    }
}

fn estimate_gear(kmh: f32) -> u8 {
    if kmh < 3.0 {
        0
    } else if kmh < 45.0 {
        1
    } else if kmh < 90.0 {
        2
    } else if kmh < 138.0 {
        3
    } else if kmh < 185.0 {
        4
    } else if kmh < 235.0 {
        5
    } else {
        6
    }
}

pub(crate) fn interpolate_snapshots(prev: &RawSnapshot, curr: &RawSnapshot, u: f32) -> Box<RawSnapshot> {
    let t = u.clamp(0.0, 1.0);
    let mut out = Box::new(curr.clone());
    let dyaw = wrap_deg_180(curr.cam_yaw_deg - prev.cam_yaw_deg);
    out.cam_yaw_deg = (prev.cam_yaw_deg + dyaw * t).rem_euclid(360.0);
    out.cam_pitch_deg = prev.cam_pitch_deg + (curr.cam_pitch_deg - prev.cam_pitch_deg) * t;
    out.player_veh_speed = prev.player_veh_speed + (curr.player_veh_speed - prev.player_veh_speed) * t;

    let prev_count = (prev.count as usize).min(MAX_TARGETS);
    let curr_count = (curr.count as usize).min(MAX_TARGETS);
    for ct in &mut out.targets[..curr_count] {
        if ct.flags & FLAG_ON_SCREEN == 0 {
            continue;
        }
        let Some(pt) = prev.targets[..prev_count].iter().find(|p| p.handle == ct.handle) else {
            continue;
        };
        if pt.flags & FLAG_ON_SCREEN == 0 {
            continue;
        }
        if (ct.screen_x - pt.screen_x).abs() > 0.18 || (ct.screen_y - pt.screen_y).abs() > 0.18 {
            continue;
        }
        ct.screen_x = pt.screen_x + (ct.screen_x - pt.screen_x) * t;
        ct.screen_y = pt.screen_y + (ct.screen_y - pt.screen_y) * t;
        ct.screen_top = pt.screen_top + (ct.screen_top - pt.screen_top) * t;
        ct.screen_bottom = pt.screen_bottom + (ct.screen_bottom - pt.screen_bottom) * t;
        if ct.flags & (1 << 7) != 0 && pt.flags & (1 << 7) != 0 {
            for k in 0..6 {
                ct.cone_x[k] = pt.cone_x[k] + (ct.cone_x[k] - pt.cone_x[k]) * t;
                ct.cone_y[k] = pt.cone_y[k] + (ct.cone_y[k] - pt.cone_y[k]) * t;
            }
        }
    }
    out
}

pub(crate) fn aggregate_stealth(snapshot: &RawSnapshot) -> u8 {
    if snapshot.wanted_level > 0 {
        return STEALTH_COMPROMISED;
    }
    let count = (snapshot.count as usize).min(MAX_TARGETS);
    let mut level = STEALTH_UNDETECTED;
    for t in &snapshot.targets[..count] {
        if t.kind == KIND_VEHICLE || t.kind == KIND_CORPSE || is_city_facility(t.kind) {
            continue;
        }
        if t.flags & (FLAG_TARGETING_PLAYER | FLAG_SHOOTING) != 0
            || (t.kind == KIND_HOSTILE && t.flags & FLAG_IN_COMBAT != 0)
        {
            return STEALTH_COMPROMISED;
        }
        if t.kind == KIND_HOSTILE || t.alert_pct >= 55 || (t.kind == KIND_GANG && t.alert_pct >= 45) {
            level = level.max(STEALTH_CAUTION);
        }
    }
    level
}

fn callsign_prefix(kind: u8) -> &'static str {
    match kind {
        KIND_HOSTILE => "H",
        KIND_GANG => "B",
        KIND_GUARD => "G",
        KIND_LAW => "L",
        KIND_VEHICLE => "V",
        KIND_CORPSE => "X",
        KIND_CCTV => "CAM",
        KIND_ATM => "ATM",
        KIND_ALARM => "ALM",
        _ => "C",
    }
}

fn role_label(kind: u8, english: bool) -> (&'static str, &'static str) {
    match kind {
        KIND_HOSTILE => if english { ("HOSTILE", "HOSTILE") } else { ("敌对", "高危武装") },
        KIND_GANG => if english { ("GANG", "GANG MEMBER") } else { ("帮派", "帮派武装") },
        KIND_GUARD => if english { ("GUARD", "SECURITY") } else { ("安保", "武装安保") },
        KIND_LAW => if english { ("LAW", "VCPD UNIT") } else { ("执法", "执法单位") },
        KIND_VEHICLE => if english { ("VEH", "VEHICLE") } else { ("载具", "目标载具") },
        KIND_CORPSE => if english { ("KIA", "NEUTRALIZED") } else { ("失能", "已失能目标") },
        KIND_CCTV => if english { ("CCTV", "SURVEILLANCE CAM") } else { ("监控", "城市监控探头") },
        KIND_ATM => if english { ("ATM", "BANK TERMINAL") } else { ("ATM", "金融自动柜员机") },
        KIND_ALARM => if english { ("ALARM", "SECURITY PANEL") } else { ("警报", "安防警报面板") },
        _ => if english { ("CIV", "CIVILIAN") } else { ("平民", "区域平民") },
    }
}

fn ped_faction_labels(t: &RawTarget, english: bool) -> (&'static str, &'static str) {
    if let Some(info) = esp_factions::lookup_ped_faction(t.model_hash) {
        return if english {
            (info.short_en, info.full_en)
        } else {
            (info.short_zh, info.full_zh)
        };
    }
    match t.kind {
        KIND_LAW => if english { ("VCPD", "Law Enforcement (VCPD)") } else { ("执法", "雷奥尼达执法警力") },
        KIND_GANG => if english { ("GANG", "Street Gang / Cartel") } else { ("帮派", "武装帮派 / 团伙") },
        KIND_GUARD => if english { ("SECURITY", "Armed Security") } else { ("安保", "武装安保 / 守卫") },
        KIND_HOSTILE => if english { ("HOSTILE", "Hostile Armed Unit") } else { ("敌对", "敌对武装单位") },
        KIND_CORPSE => if english { ("KIA", "Incapacitated Target") } else { ("失能", "已失能目标") },
        _ => if english { ("CIV", "Local Civilian") } else { ("平民", "普通市民") },
    }
}

fn format_attitude(t: &RawTarget, english: bool) -> (String, u8) {
    if t.kind == KIND_CORPSE {
        return (if english { "NO VITALS · KIA" } else { "无生命体征 · KIA" }.into(), TONE_MUTED);
    }
    if t.flags & FLAG_SHOOTING != 0 {
        return (if english { "HATE · FIRING" } else { "仇恨 HATE · 正在开火" }.into(), TONE_DANGER);
    }
    if t.flags & FLAG_TARGETING_PLAYER != 0 {
        return (if english { "HATE · LOCKED ON YOU" } else { "仇恨 HATE · 交火锁定" }.into(), TONE_DANGER);
    }
    if t.flags & FLAG_IN_COMBAT != 0 {
        return (if english { "HOSTILE · IN COMBAT" } else { "交战状态 · 武装戒备" }.into(), TONE_DANGER);
    }
    match t.rel_to_player {
        5 => (if english { "HATE · PRE-COMBAT" } else { "仇恨 HATE · 交战前识别" }.into(), TONE_DANGER),
        4 => (if english { "DISLIKE · HOSTILE FACTION" } else { "敌意 DISLIKE · 交战前识别" }.into(), TONE_WARN),
        0 | 1 => (if english { "FRIENDLY / ALLY" } else { "友善 · 同盟关系" }.into(), TONE_OK),
        _ => match t.kind {
            KIND_LAW => (if english { "LAW · ON DUTY" } else { "执法中立 · 警务值守" }.into(), TONE_ACCENT),
            KIND_GANG => (if english { "GANG · TERRITORIAL" } else { "帮派警戒 · 交战前识别" }.into(), TONE_WARN),
            KIND_GUARD => (if english { "GUARD · PATROL" } else { "安保警戒 · 交战前识别" }.into(), TONE_WARN),
            _ => (if english { "NEUTRAL · PASSIVE" } else { "中立 NEUTRAL · 无敌意" }.into(), TONE_NORMAL),
        },
    }
}

fn format_vehicle_display_name(
    model_hash: u64,
    raw_name: &[u8],
    raw_make: &[u8],
    english: bool,
) -> (String, Option<&'static VehicleSpec>) {
    let gname = cstr_to_str(raw_name).trim();
    let gmake = cstr_to_str(raw_make).trim();
    let spec = vehicle_catalog().lookup(model_hash, gname);

    if !gname.is_empty() {
        let title = if !gmake.is_empty() && !gname.to_ascii_lowercase().contains(&gmake.to_ascii_lowercase()) {
            format!("{gmake} · {gname}")
        } else {
            gname.to_owned()
        };
        return (title, spec);
    }
    if let Some(v) = spec {
        let title = if !english && !v.zh_name.is_empty() {
            format!("{} · {}", v.zh_name, v.code)
        } else {
            v.code.clone()
        };
        return (title, Some(v));
    }
    (String::new(), None)
}

fn format_state_text(t: &RawTarget, english: bool) -> String {
    if t.kind == KIND_CORPSE {
        return if english { "NO VITAL SIGNS · DOWNED" } else { "无生命体征 · 已倒地失能" }.into();
    }
    if t.kind == KIND_CCTV {
        return if english { "CITY GRID · LIVE OPTICAL NODE" } else { "城市监控网络 · 在线光学探头" }.into();
    }
    if t.kind == KIND_ATM {
        return if english { "FLEECA NET · CASH DISPENSER" } else { "金融外联终端 · 可远程注入吐钞" }.into();
    }
    if t.kind == KIND_ALARM {
        return if english { "ACCESS GATEWAY · ARMED KEYPAD" } else { "安防门禁中控 · 联动 35m 门锁" }.into();
    }

    if t.kind == KIND_VEHICLE {
        let kmh = (t.speed * 3.6).round() as i32;
        if t.flags & FLAG_IN_VEHICLE != 0 {
            let drv = match t.rel_to_player {
                KIND_HOSTILE => if english { "HOSTILE DRIVER" } else { "车内: 敌对武装" },
                KIND_GANG => if english { "GANG DRIVER" } else { "车内: 帮派武装" },
                KIND_LAW => if english { "VCPD UNIT" } else { "车内: 执法警力" },
                KIND_GUARD => if english { "SECURITY DRIVER" } else { "车内: 武装安保" },
                _ => if english { "OCCUPIED" } else { "有人驾驶" },
            };
            return if kmh > 4 {
                if english { format!("{drv} · {kmh} KM/H") } else { format!("{drv} · 行驶中 {kmh} km/h") }
            } else if english {
                format!("{drv} · IDLING")
            } else {
                format!("{drv} · 怠速停靠")
            };
        }
        return if english { "UNOCCUPIED · ENGINE IDLE" } else { "无人空置 · 停靠路侧" }.into();
    }
    if t.flags & FLAG_SHOOTING != 0 {
        return if english { "FIRING WEAPON · HIGH THREAT" } else { "正在开火 · 高危交火" }.into();
    }
    if t.flags & FLAG_TARGETING_PLAYER != 0 {
        return if english { "AIMING AT YOU · ENGAGED" } else { "正在瞄准你 · 交火警戒" }.into();
    }
    if t.flags & FLAG_IN_COMBAT != 0 {
        return if english { "IN COMBAT · ALERT" } else { "持械 · 交火警戒" }.into();
    }
    if t.flags & FLAG_FLEEING != 0 {
        return if english { "FLEEING · PANIC" } else { "惊慌逃离中" }.into();
    }
    let armed = t.flags & FLAG_ARMED != 0;
    let moving = t.speed > 2.8;
    let walking = t.speed > 0.5;
    if english {
        match (armed, moving, walking, t.flags & FLAG_IN_VEHICLE != 0) {
            (_, _, _, true) => "INSIDE VEHICLE".into(),
            (true, true, _, false) => "ARMED · SPRINTING".into(),
            (true, false, true, false) => "ARMED · PATROLLING".into(),
            (true, false, false, false) => "ARMED · ON WATCH".into(),
            (false, true, _, false) => "UNARMED · RUNNING".into(),
            (false, false, true, false) => "UNARMED · WALKING".into(),
            (false, false, false, false) => "UNARMED · IDLE".into(),
        }
    } else {
        match (armed, moving, walking, t.flags & FLAG_IN_VEHICLE != 0) {
            (_, _, _, true) => "位于载具内".into(),
            (true, true, _, false) => "持械 · 快速机动".into(),
            (true, false, true, false) => "持械 · 常规巡逻".into(),
            (true, false, false, false) => "持械 · 原地警戒".into(),
            (false, true, _, false) => "无武装 · 奔跑中".into(),
            (false, false, true, false) => "无武装 · 步行中".into(),
            (false, false, false, false) => "无武装 · 原地停留".into(),
        }
    }
}

fn format_tactic_advice(t: &RawTarget, facing_deg: i32, english: bool) -> (u8, String) {
    if t.kind == KIND_CORPSE {
        return (
            ADVICE_SAFE,
            if english {
                "Target incapacitated — watch for nearby patrols".into()
            } else {
                "已失去行动能力，注意防范周边人员目击".into()
            },
        );
    }
    if t.kind == KIND_CCTV {
        return (
            ADVICE_CAUTION,
            if english {
                "Hijack live camera feed for recon or jam 35m perimeter".into()
            } else {
                "可接管实时监控视角远程侦查，或注入 35m 广域电子干扰".into()
            },
        );
    }
    if t.kind == KIND_ATM {
        return (
            ADVICE_SAFE,
            if english {
                "Remote cash payout ($50-$5,000, 30s CD) or overload distraction".into()
            } else {
                "可无接触远程吐钞直入现金钱包，或过载警报牵制周边视线".into()
            },
        );
    }
    if t.kind == KIND_ALARM {
        return (
            ADVICE_CAUTION,
            if english {
                "Disarm unlocks doors within 35m and silences alarms for 60s".into()
            } else {
                "解除安防将同步解锁 35m 内封锁门并静默警报 60 秒".into()
            },
        );
    }

    if t.kind == KIND_VEHICLE {
        let occupied = t.flags & FLAG_IN_VEHICLE != 0;
        if t.extra_flags & EXTRA_VEH_THREAT != 0 {
            return (
                ADVICE_DANGER,
                if english {
                    format!("Hostile/faction crew inside ({:.0} km/h) — avoid headlights", t.speed * 3.6)
                } else {
                    format!("车内含武装/特殊势力乘员（{:.0} km/h），切勿暴露于车头视野", t.speed * 3.6)
                },
            );
        }
        return if occupied {
            (
                ADVICE_CAUTION,
                if english {
                    format!("Occupied · {:.0} km/h — watch vehicle sightline", t.speed * 3.6)
                } else {
                    format!("车内有乘员行驶中（{:.0} km/h），注意视野与避让", t.speed * 3.6)
                },
            )
        } else {
            (
                ADVICE_SAFE,
                if english {
                    "Unoccupied vehicle — usable cover or quick extraction".into()
                } else {
                    "无人空置载具，可作掩体或快速撤离".into()
                },
            )
        };
    }
    if t.flags & (FLAG_TARGETING_PLAYER | FLAG_SHOOTING) != 0
        || (t.kind == KIND_HOSTILE && t.flags & FLAG_IN_COMBAT != 0)
    {
        return (
            ADVICE_DANGER,
            if english {
                "Engaged on you — break sightline and take cover".into()
            } else {
                "正面高危交火中，立即切入掩体规避".into()
            },
        );
    }
    if t.kind == KIND_GANG {
        return (
            ADVICE_CAUTION,
            if english {
                format!("Pre-combat gang unit ({facing_deg}°) — track movement before engaging")
            } else {
                format!("已提前识别帮派分子（夹角 {facing_deg}°），建议先掌握其动线")
            },
        );
    }
    if facing_deg <= 42 {
        return (
            ADVICE_DANGER,
            if english {
                format!("Facing you {facing_deg}° — stay in cover")
            } else {
                format!("正面朝向 {facing_deg}°，保持掩体规避")
            },
        );
    }
    if facing_deg <= 112 {
        return (
            ADVICE_CAUTION,
            if english {
                format!("Lateral {facing_deg}° — flank outside sightline")
            } else {
                format!("侧向警戒 {facing_deg}°，沿视野外侧绕行")
            },
        );
    }
    (
        ADVICE_SAFE,
        if english {
            format!("Back turned {facing_deg}° — blind spot approach")
        } else {
            format!("背向盲区 {facing_deg}°，安全绕后通过")
        },
    )
}

fn fill_focus_info(t: &RawTarget, snapshot: &RawSnapshot, callsign: &str, english: bool) -> RenderFocusInfo {
    let mut info = RenderFocusInfo {
        kind: t.kind,
        advice_level: ADVICE_SAFE,
        hp_pct: t.hp_pct,
        is_police_subject: u8::from(t.extra_flags & EXTRA_POLICE_SUBJECT != 0),
        dist: t.dist,
        rel_z: t.rel_z,
        speed: t.speed,
        facing_deg: facing_angle_to_player_deg(t.rel_x, t.rel_y, t.fwd_x, t.fwd_y),
        ..Default::default()
    };

    let (advice_level, tactic) = format_tactic_advice(t, info.facing_deg, english);
    info.advice_level = advice_level;
    copy_cstr(&mut info.tactic_text, &tactic);
    let state_text = format_state_text(t, english);
    copy_cstr(&mut info.subtitle, &state_text);

    let set_cell = |info: &mut RenderFocusInfo, idx: usize, k: &str, v: &str, tone: u8| {
        copy_cstr(&mut info.cell_labels[idx], k);
        copy_cstr(&mut info.cell_values[idx], v);
        info.cell_tones[idx] = tone;
    };

    if is_city_facility(t.kind) {
        let raw_tag = cstr_to_str(&t.label_primary).trim();
        let raw_sub = cstr_to_str(&t.label_secondary).trim();
        let tag = if raw_tag.is_empty() { callsign } else { raw_tag };
        let sub_label = if raw_sub.is_empty() { "NODE" } else { raw_sub };
        match t.kind {
            KIND_CCTV => {
                copy_cstr(&mut info.title, &format!("{tag}  {}", if english { "CCTV CAMERA" } else { "监控探头" }));
                copy_cstr(&mut info.badge, "CCTV");
                set_cell(&mut info, 0, if english { "NODE TYPE" } else { "设备类型" }, sub_label, TONE_ACCENT);
                set_cell(&mut info, 1, if english { "GRID STATUS" } else { "链路状态" }, if english { "ONLINE · STREAM" } else { "在线 · 实时画面" }, TONE_OK);
                set_cell(&mut info, 2, if english { "JAM RADIUS" } else { "广域干扰半径" }, "35.0 m · 30s", TONE_WARN);
                set_cell(&mut info, 3, if english { "RANGE / ELEV" } else { "距离 / 高差" }, &format!("{:.1}m · {:+.1}m", t.dist, t.rel_z), TONE_NORMAL);
                set_cell(&mut info, 4, if english { "OPTICS" } else { "镜头变焦" }, "14° - 70° FOV", TONE_NORMAL);
                set_cell(&mut info, 5, if english { "ACCESS" } else { "接入权限" }, if english { "HIJACK READY" } else { "可实时接管" }, TONE_ACCENT);
            }
            KIND_ATM => {
                copy_cstr(&mut info.title, &format!("{tag}  {}", if english { "ATM TERMINAL" } else { "自动柜员机" }));
                copy_cstr(&mut info.badge, "ATM");
                set_cell(&mut info, 0, if english { "TERMINAL" } else { "终端型号" }, sub_label, TONE_OK);
                set_cell(&mut info, 1, if english { "PAYOUT RANGE" } else { "远程吐钞额" }, "$50 - $5,000", TONE_OK);
                set_cell(&mut info, 2, if english { "COOLDOWN" } else { "风控冷却" }, "30s", TONE_WARN);
                set_cell(&mut info, 3, if english { "RANGE / ELEV" } else { "距离 / 高差" }, &format!("{:.1}m · {:+.1}m", t.dist, t.rel_z), TONE_NORMAL);
                set_cell(&mut info, 4, if english { "ENCRYPTION" } else { "加密网关" }, "256-BIT BYPASS", TONE_ACCENT);
                set_cell(&mut info, 5, if english { "ACCESS" } else { "接入权限" }, if english { "PAYOUT READY" } else { "可远程入账" }, TONE_OK);
            }
            _ => {
                copy_cstr(&mut info.title, &format!("{tag}  {}", if english { "ALARM KEYPAD" } else { "安防警报面板" }));
                copy_cstr(&mut info.badge, "ALARM");
                set_cell(&mut info, 0, if english { "SECURITY NODE" } else { "面板型号" }, sub_label, TONE_WARN);
                set_cell(&mut info, 1, if english { "DOOR LINK" } else { "联动门禁" }, if english { "35m UNLOCK" } else { "35m 范围开锁" }, TONE_OK);
                set_cell(&mut info, 2, if english { "SILENCE WINDOW" } else { "静默窗口" }, "60s", TONE_ACCENT);
                set_cell(&mut info, 3, if english { "RANGE / ELEV" } else { "距离 / 高差" }, &format!("{:.1}m · {:+.1}m", t.dist, t.rel_z), TONE_NORMAL);
                set_cell(&mut info, 4, if english { "DECOY" } else { "假警报诱饵" }, if english { "DISTRACTION" } else { "引离周边警卫" }, TONE_WARN);
                set_cell(&mut info, 5, if english { "ACCESS" } else { "接入权限" }, if english { "OVERRIDE READY" } else { "可解除门禁" }, TONE_WARN);
            }
        }
        let footer = format!(
            "PATCHBAY // ID 0x{:08X} · HASH 0x{:08X} · {:.1}m",
            t.handle, t.model_hash as u32, t.dist
        );
        copy_cstr(&mut info.tech_footer, &footer);
        return info;
    }

    if t.kind == KIND_VEHICLE {
        let (veh_title, spec) = format_vehicle_display_name(
            t.model_hash,
            &t.label_primary,
            &t.label_secondary,
            english,
        );
        let kmh = (t.speed * 3.6).round() as i32;
        let seats = if t.seat_count > 0 { format!("{}", t.seat_count) } else { "--".into() };
        let hull = if t.hp_cur >= 0 && t.hp_max > 0 {
            format!("{} / {}", t.hp_cur, t.hp_max)
        } else if t.hp_pct <= 100 {
            format!("{}%", t.hp_pct)
        } else {
            "--".into()
        };

        let final_title = if !veh_title.is_empty() {
            veh_title
        } else {
            format!("{callsign}  {}", if english { "VEHICLE" } else { "目标载具" })
        };
        copy_cstr(&mut info.title, &final_title);

        if let Some(v) = spec {
            let badge = if t.seat_count > 0 {
                if english {
                    format!("{} · {} SEAT", v.type_en, t.seat_count)
                } else {
                    format!("{} · {}座", v.type_zh, t.seat_count)
                }
            } else if english {
                v.type_en.to_owned()
            } else {
                format!("{} · {}", v.type_zh, v.type_en)
            };
            copy_cstr(&mut info.badge, &badge);

            let mass_str = if v.mass_kg > 0 { format!("{} kg", v.mass_kg) } else { "--".into() };
            let drive_mass = if english {
                format!("{} · {mass_str}", v.drive_en)
            } else {
                format!("{} · {mass_str}", v.drive_zh)
            };
            let spd_acc = if v.speed_r > 0.0 || v.accel_r > 0.0 {
                format!("{:.1} / {:.1}", v.speed_r, v.accel_r)
            } else {
                "--".into()
            };
            let road_off = if v.road_r > 0.0 || v.offroad_r > 0.0 {
                format!("{:.1} / {:.1}", v.road_r, v.offroad_r)
            } else {
                "--".into()
            };
            set_cell(
                &mut info,
                0,
                if english { "SPEED / RANGE" } else { "实速 / 距离" },
                &format!("{kmh} km/h · {:.0}m", t.dist),
                if kmh > 10 { TONE_WARN } else { TONE_NORMAL },
            );
            set_cell(&mut info, 1, if english { "DRIVE / MASS" } else { "驱动 / 质量" }, &drive_mass, TONE_NORMAL);
            set_cell(&mut info, 2, if english { "SPD / ACCEL" } else { "速度 / 加速" }, &spd_acc, TONE_ACCENT);
            set_cell(&mut info, 3, if english { "ROAD / OFF" } else { "公路 / 越野" }, &road_off, TONE_NORMAL);
            set_cell(&mut info, 4, if english { "HULL HP" } else { "车身耐久" }, &hull, TONE_NORMAL);
            set_cell(&mut info, 5, if english { "LIST PRICE" } else { "单机估值" }, &format_money(v.price), TONE_OK);
            let footer = format!("ID 0x{:08X} · {} · {} SEATS", t.handle, v.code, seats);
            copy_cstr(&mut info.tech_footer, &footer);
        } else {
            let badge = if t.extra_flags & EXTRA_VEH_THREAT != 0 {
                if english { "THREAT VEH" } else { "威胁载具" }.to_owned()
            } else if t.seat_count > 0 {
                if english { format!("{} SEATS", t.seat_count) } else { format!("{}座 载具", t.seat_count) }
            } else {
                if english { "VEHICLE" } else { "原厂载具" }.to_owned()
            };
            copy_cstr(&mut info.badge, &badge);

            let gmake = cstr_to_str(&t.label_secondary).trim();
            let make_txt = if !gmake.is_empty() {
                gmake.to_owned()
            } else if english {
                "STOCK MODEL".into()
            } else {
                "原厂车型".into()
            };
            let occ = if t.flags & FLAG_IN_VEHICLE != 0 {
                match t.rel_to_player {
                    KIND_GANG => if english { "GANG CREW" } else { "帮派乘员" },
                    KIND_LAW => if english { "VCPD CREW" } else { "执法乘员" },
                    KIND_HOSTILE => if english { "HOSTILE CREW" } else { "敌对乘员" },
                    KIND_GUARD => if english { "SECURITY CREW" } else { "安保乘员" },
                    _ => if english { "OCCUPIED" } else { "有乘员" },
                }
            } else if english {
                "UNOCCUPIED"
            } else {
                "无人空置"
            };
            set_cell(&mut info, 0, if english { "SPEED" } else { "当前实速" }, &format!("{kmh} km/h"), if kmh > 10 { TONE_WARN } else { TONE_NORMAL });
            set_cell(&mut info, 1, if english { "RANGE / ELEV" } else { "距离 / 高差" }, &format!("{:.1}m · {:+.1}m", t.dist, t.rel_z), TONE_NORMAL);
            set_cell(&mut info, 2, if english { "MAKE / SEATS" } else { "品牌 / 核载" }, &format!("{make_txt} · {seats}座"), TONE_ACCENT);
            set_cell(&mut info, 3, if english { "OCCUPANCY" } else { "乘员身份" }, occ, if t.extra_flags & EXTRA_VEH_THREAT != 0 { TONE_DANGER } else { TONE_NORMAL });
            set_cell(&mut info, 4, if english { "HULL HP" } else { "车身耐久" }, &hull, TONE_NORMAL);
            set_cell(&mut info, 5, if english { "HEADING" } else { "车头朝向" }, &format!("{}° {}", t.heading_deg, compass_dir_short(f32::from(t.heading_deg))), TONE_NORMAL);
            let footer = format!(
                "ID 0x{:08X} · HASH 0x{:08X} · XYZ {:.0},{:.0},{:.0}",
                t.handle,
                t.model_hash as u32,
                snapshot.player_x + t.rel_x,
                snapshot.player_y + t.rel_y,
                snapshot.player_z + t.rel_z
            );
            copy_cstr(&mut info.tech_footer, &footer);
        }
        return info;
    }

    // NPC / 帮派 / 安保 / 执法 / 倒地目标深度档案卡
    let (short_fac, full_fac) = ped_faction_labels(t, english);
    copy_cstr(&mut info.title, &format!("{callsign}  {short_fac}"));
    let badge = if info.is_police_subject != 0 {
        "WANTED"
    } else {
        match t.kind {
            KIND_HOSTILE => "EXTREME",
            KIND_GANG => "GANG",
            KIND_GUARD => "SECURITY",
            KIND_LAW => "VCPD",
            KIND_CORPSE => "KIA",
            _ => "LOW",
        }
    };
    copy_cstr(&mut info.badge, badge);

    let hp_str = if t.kind == KIND_CORPSE {
        if t.hp_max > 0 { format!("0 / {} (0%)", t.hp_max) } else { "0%".into() }
    } else if t.hp_cur >= 0 && t.hp_max > 0 {
        format!("{} / {} ({}%)", t.hp_cur, t.hp_max, t.hp_pct.min(100))
    } else if t.hp_pct <= 100 {
        format!("{}%", t.hp_pct)
    } else {
        "--".into()
    };

    let hdist = t.rel_x.hypot(t.rel_y);
    let closing = if hdist > 0.2 {
        t.speed * (t.fwd_x * (-t.rel_x) + t.fwd_y * (-t.rel_y)) / hdist
    } else {
        0.0
    };
    let spd_tag = if t.speed < 0.25 {
        if english { "IDLE" } else { "静止" }.to_owned()
    } else if closing > 0.6 {
        format!("+{closing:.1}m/s")
    } else if closing < -0.6 {
        format!("{closing:.1}m/s")
    } else {
        format!("{:.1}m/s", t.speed)
    };

    let raw_weapon = cstr_to_str(&t.label_primary).trim();
    let (weapon_str, weapon_tone) = if !raw_weapon.is_empty() {
        (raw_weapon.to_owned(), if t.flags & FLAG_ARMED != 0 { TONE_WARN } else { TONE_NORMAL })
    } else if t.kind == KIND_CORPSE {
        (if english { "DROPPED" } else { "已掉落" }.into(), TONE_MUTED)
    } else if t.flags & FLAG_ARMED != 0 {
        (if english { "ARMED" } else { "持有武器" }.into(), TONE_WARN)
    } else {
        (if english { "UNARMED" } else { "无武装" }.into(), TONE_MUTED)
    };

    let (att_str, att_tone) = format_attitude(t, english);
    let fac_tone = match t.kind {
        KIND_HOSTILE => TONE_DANGER,
        KIND_GANG => TONE_GANG,
        KIND_GUARD => TONE_WARN,
        KIND_LAW => TONE_ACCENT,
        KIND_CORPSE => TONE_MUTED,
        _ => TONE_NORMAL,
    };

    set_cell(&mut info, 0, if english { "FACTION" } else { "所属势力" }, full_fac, fac_tone);
    set_cell(&mut info, 1, if english { "WEAPON" } else { "持有武器" }, &weapon_str, weapon_tone);
    set_cell(&mut info, 2, if english { "ATTITUDE" } else { "对玩家态度" }, &att_str, att_tone);
    set_cell(
        &mut info,
        3,
        if english { "HEALTH" } else { "生命 HP" },
        &hp_str,
        if t.kind == KIND_CORPSE { TONE_MUTED } else if t.hp_pct < 35 { TONE_DANGER } else { TONE_NORMAL },
    );
    set_cell(
        &mut info,
        4,
        if english { "RANGE / SPD" } else { "距离 / 相对速" },
        &format!("{:.1}m · {spd_tag}", t.dist),
        if closing > 1.8 { TONE_DANGER } else { TONE_NORMAL },
    );
    let facing_deg = info.facing_deg;
    set_cell(
        &mut info,
        5,
        if english { "ALERT / ANGLE" } else { "警戒 / 朝向角" },
        &format!("{}% · {}°", t.alert_pct, facing_deg),
        if t.alert_pct >= 70 { TONE_DANGER } else if t.alert_pct >= 35 { TONE_WARN } else { TONE_OK },
    );

    let footer = format!(
        "ID 0x{:08X} · HASH 0x{:08X} · XYZ {:.0},{:.0},{:.0}",
        t.handle,
        t.model_hash as u32,
        snapshot.player_x + t.rel_x,
        snapshot.player_y + t.rel_y,
        snapshot.player_z + t.rel_z
    );
    copy_cstr(&mut info.tech_footer, &footer);
    info
}

fn police_phase_label(phase: crate::overlay::PoliceHudPhase, english: bool) -> &'static str {
    use crate::overlay::PoliceHudPhase::*;
    match phase {
        Requesting => if english { "REQUESTING · DISPATCHING" } else { "正在呼出警情调度" },
        Preparing => if english { "PREPARING · UNITS STAGING" } else { "警力编成集结中" },
        EnRoute => if english { "EN ROUTE · RESPONDERS INBOUND" } else { "巡逻增援赶赴现场" },
        Arrived => if english { "ON SCENE · PERIMETER SET" } else { "警力已到达现场" },
        Engaging => if english { "ENGAGING · ACTIVE PURSUIT" } else { "现场接敌交火中" },
        Reinforcing => if english { "REINFORCING · BACKUP INBOUND" } else { "后续增援梯队赶赴" },
        Rappelling => if english { "RAPPELLING · SWAT AIR DROP" } else { "特警空中机降突入" },
        Departing | DeparturePending => if english { "DEPARTING · CLOSING INCIDENT" } else { "警力收队撤离中" },
        Stale => if english { "HOLDING · MONITORING BAND" } else { "现场持续警戒监听" },
        Unavailable => if english { "BAND STANDBY" } else { "频段待命中" },
    }
}

fn build_police_wing(
    snapshot: &RawSnapshot,
    targets: &[RenderTarget],
    raw_targets: &[RawTarget],
    police_live: Option<(crate::overlay::PoliceHud, Option<crate::overlay::PoliceReadings>)>,
    english: bool,
) -> RenderPoliceWing {
    let mut wing = RenderPoliceWing::default();
    let wanted = snapshot.wanted_level.min(5);

    let mut npc_subjects: Vec<(&RenderTarget, &RawTarget)> = Vec::new();
    for (rt, raw) in targets.iter().zip(raw_targets.iter()) {
        if raw.extra_flags & EXTRA_POLICE_SUBJECT != 0 && raw.kind != KIND_CORPSE {
            npc_subjects.push((rt, raw));
        }
    }
    npc_subjects.sort_by(|a, b| a.1.dist.total_cmp(&b.1.dist));

    let hud_active = police_live.is_some_and(|(h, _)| h.live || h.dispatched > 0 || h.arrived > 0);
    let any_live = wanted > 0 || hud_active || !npc_subjects.is_empty();
    wing.live = u8::from(any_live);

    if !any_live {
        copy_cstr(
            &mut wing.phase_text,
            if english { "STANDBY · RADIO SILENT" } else { "频段静默 · STANDBY" },
        );
        copy_cstr(
            &mut wing.footer_text,
            if english { "VCPD BAND · CH 10-4 · MONITORING" } else { "涉案目标：无（无线电监听待命中）" },
        );
        return wing;
    }

    let mut subj_idx = 0usize;
    if wanted > 0 && subj_idx < 4 {
        wing.subjects[subj_idx].subject_type = 1;
        copy_cstr(&mut wing.subjects[subj_idx].tag, if english { "PLAYER" } else { "玩家" });
        copy_cstr(
            &mut wing.subjects[subj_idx].title,
            if english { "YOU (PROTAGONIST)" } else { "本人（当前主角）" },
        );
        copy_cstr(
            &mut wing.subjects[subj_idx].detail,
            &if english { format!("{wanted}★ WANTED") } else { format!("{wanted}★ 现场通缉") },
        );
        subj_idx += 1;
    }

    for &(rt, raw) in &npc_subjects {
        if subj_idx >= 4 {
            break;
        }
        let callsign = cstr_to_str(&rt.callsign);
        let (short_fac, _) = ped_faction_labels(raw, english);
        wing.subjects[subj_idx].subject_type = 2;
        copy_cstr(&mut wing.subjects[subj_idx].tag, "NPC");
        copy_cstr(&mut wing.subjects[subj_idx].title, &format!("{callsign} · {short_fac}"));
        copy_cstr(
            &mut wing.subjects[subj_idx].detail,
            &if english {
                format!("{:.0}m · SUSPECT", raw.dist)
            } else {
                format!("{:.0}m · 警情涉案", raw.dist)
            },
        );
        subj_idx += 1;
    }

    if let Some((hud, readings)) = police_live {
        let hud_tier = readings.and_then(|r| r.peak).unwrap_or(0).max(hud.tier).min(5);
        wing.stars = wanted.max(hud_tier);
        wing.dispatched = hud.dispatched;
        wing.arrived = readings.and_then(|r| r.arrived).unwrap_or(hud.arrived);
        wing.fighting = readings.and_then(|r| r.firing).unwrap_or(hud.fighting);
        wing.dead = readings.map_or(hud.dead, |r| r.dead.max(hud.dead));
        wing.patrol = hud.patrol;
        wing.armored = hud.armored;
        wing.air = hud.air;

        if (subj_idx == 0 || (wanted > 0 && subj_idx == 1 && hud.live)) && subj_idx < 4 {
            let departing = matches!(
                hud.phase,
                crate::overlay::PoliceHudPhase::Departing | crate::overlay::PoliceHudPhase::DeparturePending
            );
            wing.subjects[subj_idx].subject_type = if departing { 3 } else { 2 };
            copy_cstr(
                &mut wing.subjects[subj_idx].tag,
                if departing { if english { "CLOSED" } else { "已结案" } } else { "NPC" },
            );
            copy_cstr(
                &mut wing.subjects[subj_idx].title,
                if departing {
                    if english { "SUSPECT DOWN / CLEARED" } else { "涉案 NPC 已失能" }
                } else if english {
                    "ACTIVE NPC SUSPECT"
                } else {
                    "涉案 NPC 嫌疑人"
                },
            );
            copy_cstr(
                &mut wing.subjects[subj_idx].detail,
                if departing {
                    if english { "UNITS DEPARTING" } else { "警力准备撤离" }
                } else if english {
                    "TRACKED BY DISPATCH"
                } else {
                    "警情追踪中"
                },
            );
            subj_idx += 1;
        }

        let phase_str = if subj_idx >= 2 {
            if english { "MULTI-CASE · CONCURRENT TARGETS" } else { "MULTI-CASE · 多目标并发警情" }
        } else {
            police_phase_label(hud.phase, english)
        };
        copy_cstr(&mut wing.phase_text, phase_str);

        if let Some((elapsed_s, total_s)) = hud.departure {
            let rem = total_s.saturating_sub(elapsed_s);
            copy_cstr(
                &mut wing.footer_text,
                &if english {
                    format!("DEPARTURE WINDOW  {:02}:{:02}", rem / 60, rem % 60)
                } else {
                    format!("撤离窗口倒计时  {:02}:{:02}", rem / 60, rem % 60)
                },
            );
        } else {
            copy_cstr(
                &mut wing.footer_text,
                if english { "PRECINCT TACTICAL BAND SYNCED" } else { "辖区战术调度频道实时同步中" },
            );
        }
    } else {
        wing.stars = wanted.max(u8::from(!npc_subjects.is_empty()));
        let law_near = targets.iter().filter(|t| t.kind == KIND_LAW).count().min(255) as u8;
        wing.arrived = law_near;
        wing.dispatched = law_near;
        let phase_str = if subj_idx >= 2 {
            if english { "MULTI-CASE · CONCURRENT TARGETS" } else { "MULTI-CASE · 多目标并发警情" }
        } else if wanted > 0 {
            if english { "ACTIVE WANTED · VCPD PURSUIT" } else { "正在围捕玩家 · 通缉激活" }
        } else {
            if english { "NPC INCIDENT · LAW RESPONDING" } else { "周边 NPC 涉案 · 警力响应" }
        };
        copy_cstr(&mut wing.phase_text, phase_str);
        copy_cstr(
            &mut wing.footer_text,
            if english { "PRECINCT TACTICAL BAND SYNCED" } else { "辖区战术调度频道实时同步中" },
        );
    }

    wing.subject_count = subj_idx as u8;
    wing
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Viewport {
    pub game_window: usize,
    pub menu_window: usize,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub dpi_scale: f32,
}

#[cfg(test)]
pub(crate) fn build_render_frame(
    snapshot: &RawSnapshot,
    cfg: EspConfig,
    selector: &mut AutoFocusSelector,
    viewport: Viewport,
    anim_time_sec: f32,
) -> RenderFrame {
    build_render_frame_with_police(snapshot, cfg, selector, viewport, anim_time_sec, None, -1.0)
}

pub(crate) fn build_render_frame_with_police(
    snapshot: &RawSnapshot,
    cfg: EspConfig,
    selector: &mut AutoFocusSelector,
    viewport: Viewport,
    anim_time_sec: f32,
    police_live: Option<(crate::overlay::PoliceHud, Option<crate::overlay::PoliceReadings>)>,
    sonar_time: f32,
) -> RenderFrame {
    build_render_frame_full(snapshot, cfg, selector, viewport, anim_time_sec, police_live, sonar_time, false)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_render_frame_full(
    snapshot: &RawSnapshot,
    cfg: EspConfig,
    selector: &mut AutoFocusSelector,
    viewport: Viewport,
    anim_time_sec: f32,
    police_live: Option<(crate::overlay::PoliceHud, Option<crate::overlay::PoliceReadings>)>,
    sonar_time: f32,
    scanner_open: bool,
) -> RenderFrame {
    let scan_active = cfg.target_scan_active(scanner_open);
    let mut layer_flags = cfg.layers & ALL_LAYER_BITS;
    if scan_active {
        layer_flags |= LAYER_TARGET_SCAN;
    } else {
        layer_flags &= !LAYER_TARGET_SCAN;
    }
    let mut frame = RenderFrame {
        game_window: viewport.game_window,
        menu_window: viewport.menu_window,
        protocol_mask: PROTOCOL_MASK.load(Ordering::Acquire),
        x: viewport.x,
        y: viewport.y,
        width: viewport.width,
        height: viewport.height,
        theme: cfg.theme.min(3),
        reticle_style: cfg.reticle.min(3),
        stealth_level: aggregate_stealth(snapshot),
        english: u8::from(cfg.english),
        has_focus: 0,
        anchor_mode: cfg.anchor.min(2),
        npc_esp_mode: cfg.npc_esp_mode.min(3),
        veh_esp_mode: cfg.veh_esp_mode.min(3),
        veh_dwell_charging: 0,
        veh_scan_enabled: u8::from(cfg.veh_scan_active(scanner_open)),
        sys_style: cfg.sys_style.min(2),
        hud_notice_count: 0,
        layer_flags,
        opacity: cfg.opacity(),
        max_range: cfg.max_range(),
        snap_radius: cfg.snap_radius(),
        cam_yaw_deg: snapshot.cam_yaw_deg.rem_euclid(360.0),
        focus_anim: 1.0,
        focus_scan_age: 0.22,
        veh_ready_age: 99.0,
        reticle_lock_anim: 0.0,
        veh_dwell_frac: 0.0,
        sonar_time,
        clear_toast_age: -1.0,
        anim_time_sec,
        veh_dwell_ms: if scanner_open { 0 } else { cfg.veh_dwell_ms() },
        ..Default::default()
    };

    let (safe_left, safe_width) = safe_frame_rect(viewport.width, viewport.height);
    frame.safe_left = safe_left;
    frame.safe_width = safe_width;
    frame.arsenal.reticle_mode = if cfg.reticle == RETICLE_OFF {
        RETICLE_MODE_OFF
    } else {
        cfg.reticle_mode.min(2)
    };
    frame.arsenal.dpi_scale = viewport.dpi_scale;

    let count = (snapshot.count as usize).min(MAX_TARGETS);
    let raw_slice = &snapshot.targets[..count];
    let aspect = viewport.width.max(1) as f32 / viewport.height.max(1) as f32;
    let sonar_active = (0.0..3.8).contains(&sonar_time);
    let focused_idx = selector.select(snapshot, aspect, cfg, sonar_active, scanner_open);

    let mut hostile_count = 0u32;
    let mut gang_count = 0u32;
    let mut guard_count = 0u32;
    let mut law_count = 0u32;
    let mut vehicle_count = 0u32;
    let mut corpse_count = 0u32;
    let mut out_count = 0usize;

    for (i, t) in raw_slice.iter().enumerate() {
        match t.kind {
            KIND_HOSTILE => hostile_count += 1,
            KIND_GANG => gang_count += 1,
            KIND_GUARD => guard_count += 1,
            KIND_LAW => law_count += 1,
            KIND_VEHICLE => vehicle_count += 1,
            KIND_CORPSE => corpse_count += 1,
            _ => {}
        }

        let (bearing_deg, rel_angle_rad, radar_x, radar_y, radar_cone_angle) = compute_radar_coords(
            t.rel_x,
            t.rel_y,
            t.fwd_x,
            t.fwd_y,
            frame.cam_yaw_deg,
            frame.max_range,
        );

        let is_focused = focused_idx == Some(i);
        let prefix = callsign_prefix(t.kind);
        let code_num = (t.handle & 0xFF) % 99 + 1;
        let callsign = format!("{prefix}-{code_num:02}");

        let detail = if t.kind == KIND_VEHICLE {
            let threat_sfx = if t.extra_flags & EXTRA_VEH_THREAT != 0 { " !" } else { "" };
            let gname = cstr_to_str(&t.label_primary).trim();
            if !gname.is_empty() {
                format!("{gname} · {:.0}m{threat_sfx}", t.dist)
            } else if let Some(v) = vehicle_catalog().lookup(t.model_hash, "") {
                if !cfg.english && !v.zh_name.is_empty() && is_focused {
                    format!("{} · {:.0}m{threat_sfx}", v.zh_name, t.dist)
                } else {
                    format!("{} · {:.0}m{threat_sfx}", v.code, t.dist)
                }
            } else {
                format!("{callsign} · {:.0}m{threat_sfx}", t.dist)
            }
        } else if t.extra_flags & EXTRA_POLICE_SUBJECT != 0 {
            if cfg.english {
                format!("{callsign} · {:.0}m [WANTED]", t.dist)
            } else {
                format!("{callsign} · {:.0}m [涉案]", t.dist)
            }
        } else if t.kind == KIND_CORPSE {
            let (short_role, _) = role_label(KIND_CORPSE, cfg.english);
            format!("{short_role} · {:.0}m", t.dist)
        } else if is_city_facility(t.kind) {
            let tag = cstr_to_str(&t.label_primary).trim();
            if !tag.is_empty() {
                format!("{tag} · {:.0}m", t.dist)
            } else {
                let (short_role, _) = role_label(t.kind, cfg.english);
                format!("{short_role} · {:.0}m", t.dist)
            }
        } else {
            let (short_fac, _) = ped_faction_labels(t, cfg.english);
            format!("{short_fac} · {:.0}m", t.dist)
        };

        let mut rt = RenderTarget {
            kind: t.kind,
            flags: t.flags,
            hp_pct: t.hp_pct,
            alert_pct: t.alert_pct,
            is_focused: u8::from(is_focused),
            dimmed: u8::from(t.kind == KIND_CIVILIAN && !is_focused),
            extra_flags: t.extra_flags,
            veh_charging: 0,
            dist: t.dist,
            rel_z: t.rel_z,
            bearing_deg,
            rel_angle_rad,
            radar_x,
            radar_y,
            radar_cone_angle,
            screen_x: t.screen_x,
            screen_y: t.screen_y,
            screen_top: t.screen_top,
            screen_bottom: t.screen_bottom,
            cone_x: t.cone_x,
            cone_y: t.cone_y,
            callsign: [0; 28],
            detail: [0; 36],
        };
        copy_cstr(&mut rt.callsign, &callsign);
        copy_cstr(&mut rt.detail, &detail);

        if is_focused {
            frame.has_focus = 1;
            frame.focus_index = out_count as i32;
            frame.focus_screen_x = t.screen_x;
            frame.focus_screen_top = t.screen_top;
            frame.focus_screen_bottom = t.screen_bottom;
            frame.focus = fill_focus_info(t, snapshot, &callsign, cfg.english);
            frame.reticle_lock_anim = 1.0;
        }

        frame.targets[out_count] = rt;
        out_count += 1;
    }

    frame.tracked_count = out_count as u32;
    frame.hostile_count = hostile_count;
    frame.gang_count = gang_count;
    frame.guard_count = guard_count;
    frame.law_count = law_count;
    frame.vehicle_count = vehicle_count;
    frame.corpse_count = corpse_count;
    frame.target_count = out_count as u32;

    // 左翼近距威胁实时流（含敌对 / 帮派 / 安保 / 执法 Top 3）
    let mut threat_indices: Vec<usize> = (0..out_count)
        .filter(|&i| matches!(frame.targets[i].kind, KIND_HOSTILE | KIND_GANG | KIND_GUARD | KIND_LAW))
        .collect();
    threat_indices.sort_by(|&a, &b| frame.targets[a].dist.total_cmp(&frame.targets[b].dist));
    let feed_n = threat_indices.len().min(3);
    frame.threat_feed_count = feed_n as u32;
    for (slot, &idx) in threat_indices[..feed_n].iter().enumerate() {
        let rt = &frame.targets[idx];
        let raw = &raw_slice[idx];
        let cs = cstr_to_str(&rt.callsign);
        let (short_fac, _) = ped_faction_labels(raw, cfg.english);
        let raw_w = cstr_to_str(&raw.label_primary).trim();
        let sub_line = if !raw_w.is_empty() {
            if cfg.english {
                format!("{raw_w} · Alert {}%", rt.alert_pct)
            } else {
                format!("{raw_w} · 警戒 {}%", rt.alert_pct)
            }
        } else {
            format_state_text(raw, cfg.english)
        };
        let arrow = if rt.rel_angle_rad < -0.45 {
            "↖"
        } else if rt.rel_angle_rad > 0.45 {
            "↗"
        } else {
            "↑"
        };
        let mut item = RenderThreatFeedItem {
            kind: rt.kind,
            alert_pct: rt.alert_pct,
            pad: [0; 2],
            dist: rt.dist,
            ..Default::default()
        };
        copy_cstr(&mut item.title, &format!("{cs} · {short_fac}"));
        copy_cstr(&mut item.sub, &sub_line);
        copy_cstr(&mut item.dir_tag, &format!("{arrow} {:.0}m", rt.dist));
        frame.threat_feed[slot] = item;
    }

    // 静态调用（例如单测直接 build_render_frame）也给出合理静态高度与色值
    let scale = effective_hud_scale(viewport.height, viewport.dpi_scale);
    let is_wide = frame.safe_left >= 180.0 * scale;
    frame.left_wing_h = if !is_wide {
        122.0
    } else if feed_n == 0 {
        124.0
    } else {
        148.0 + feed_n as f32 * 30.0
    };
    frame.left_rgb = if hostile_count > 0 {
        [255.0, 66.0, 90.0]
    } else if gang_count + guard_count + law_count > 0 {
        [255.0, 190.0, 61.0]
    } else {
        [94.0, 240.0, 168.0]
    };

    // 右翼警情联动频道
    frame.police = build_police_wing(snapshot, &frame.targets[..out_count], raw_slice, police_live, cfg.english);
    frame.right_wing_h = if frame.police.live != 0 {
        202.0 + frame.police.subject_count.clamp(1, 4) as f32 * 25.0
    } else {
        90.0
    };

    // NEURAL OS 静态默认高度（供单测与首帧使用）
    let active_protos = (frame.protocol_mask & ((1u64 << PROTOCOL_COUNT) - 1)).count_ones();
    if cfg.has_layer(LAYER_SYS_CORE) && cfg.sys_style != SYS_STYLE_AWAKE_ONLY && active_protos > 0 {
        frame.mod_rack_alpha = 1.0;
        frame.mod_rack_h = if cfg.sys_style == SYS_STYLE_CORE {
            110.0
        } else {
            let cols = if is_wide { 8u32 } else { 7u32 };
            let rows = active_protos.div_ceil(cols);
            let panel_w = if is_wide { 254.0f32 } else { 224.0f32 };
            let gap = 3.5f32;
            let cell = ((panel_w - 18.0 - gap * (cols - 1) as f32) / cols as f32).floor();
            21.0 + rows as f32 * cell + rows.saturating_sub(1) as f32 * gap + 8.0
        };
    }

    // 上车科幻驾驶仪表盘（优先原厂本地化车名）
    frame.cockpit.altitude_m = snapshot.player_z;
    frame.cockpit.heading_deg = frame.cam_yaw_deg;
    frame.cockpit.hull_pct = snapshot.player_veh_hp_pct;
    frame.cockpit.slope_pct = snapshot.player_veh_pitch_deg.to_radians().tan() * 100.0;
    frame.cockpit.near_law_count = law_count.min(99) as u8;
    frame.cockpit.speed_kmh = (snapshot.player_veh_speed * 3.6).clamp(0.0, 399.0);
    frame.cockpit.gear = estimate_gear(frame.cockpit.speed_kmh);
    if snapshot.player_in_vehicle != 0 {
        let (title, spec) = format_vehicle_display_name(
            snapshot.player_veh_model_hash,
            &snapshot.player_veh_name,
            &snapshot.player_veh_make,
            cfg.english,
        );
        if !title.is_empty() {
            copy_cstr(&mut frame.cockpit.veh_title, &title);
            if let Some(v) = spec {
                let sub = if v.mass_kg > 0 {
                    format!("{} // {} · {} KG", v.type_en, v.drive_en, v.mass_kg)
                } else {
                    format!("{} // {}", v.type_en, v.drive_en)
                };
                copy_cstr(&mut frame.cockpit.veh_sub, &sub);
            } else {
                let make = cstr_to_str(&snapshot.player_veh_make).trim();
                if !make.is_empty() {
                    copy_cstr(&mut frame.cockpit.veh_sub, &format!("{make} // TELEMETRY LIVE"));
                } else {
                    copy_cstr(&mut frame.cockpit.veh_sub, "CHASSIS TELEMETRY LIVE");
                }
            }
        } else {
            copy_cstr(&mut frame.cockpit.veh_title, if cfg.english { "ACTIVE VEHICLE" } else { "当前驾驶载具" });
            copy_cstr(&mut frame.cockpit.veh_sub, &format!("MODEL 0x{:08X}", snapshot.player_veh_model_hash as u32));
        }
    }

    // 底部地理与游戏内世界时钟信息带
    let region = format_region_label(snapshot.player_x, snapshot.player_y, snapshot.jurisdiction_hash, cfg.english);
    let hdg_i = frame.cam_yaw_deg.round() as i32 % 360;
    let loc_line = format!(
        "LOC // {region} · {:03}° {} · ALT {:+.0}m",
        hdg_i,
        compass_dir_short(frame.cam_yaw_deg),
        snapshot.player_z
    );
    let clock_str = if snapshot.world_hour < 24 && snapshot.world_minute < 60 {
        format!("{:02}:{:02}", snapshot.world_hour, snapshot.world_minute)
    } else {
        "--:--".into()
    };
    let weather_str = weather_label(snapshot.weather_hash, cfg.english);
    let time_line = format!(
        "WORLD // {clock_str} · {weather_str} · XYZ {:.0}, {:.0}, {:.0}",
        snapshot.player_x, snapshot.player_y, snapshot.player_z
    );
    copy_cstr(&mut frame.world_loc_line, &loc_line);
    copy_cstr(&mut frame.world_time_line, &time_line);

    frame
}

// ============================================================================
// 跨线程共享桥：堆分配 RawSnapshot 保护游戏脚本线程栈 + 协议同步与通知接管
// ============================================================================

struct SharedState {
    config: EspConfig,
    focused: bool,
    last_scan: Option<Instant>,
    prev_snapshot: Option<(Instant, Box<RawSnapshot>)>,
    snapshot: Option<(Instant, Box<RawSnapshot>)>,
    native_dt_sec: f32,
    faulted: bool,
}

impl SharedState {
    const fn new() -> Self {
        Self {
            config: EspConfig {
                enabled: false,
                theme: 0,
                reticle_mode: RETICLE_MODE_ACTIVE_ONLY,
                reticle: RETICLE_BRACKETS,
                anchor: ANCHOR_TARGET,
                npc_esp_mode: ESP_FILTER_DOTS,
                veh_esp_mode: ESP_FILTER_OFF,
                snap_tier: 0,
                veh_dwell_tier: VEH_SCAN_DWELL,
                range_tier: 2,
                opacity_tier: 2,
                sys_style: SYS_STYLE_CORE,
                layers: DEFAULT_LAYERS,
                english: false,
                scan_mode: SCAN_MODE_PASSIVE,
                focus_scale_tier: 0,
                scanner_hold: false,
                cyberdeck_enabled: true,
                aimbot_mode: AIM_OFF,
                aimbot_smooth: AIM_SMOOTH_TACTICAL,
                aimbot_fov: AIM_FOV_STD,
                aimbot_filter: AIM_FILTER_THREATS,
                blackwall_filter: AIM_FILTER_THREATS,
                parry_mode: PARRY_OFF,
                city_hack_enabled: true,
                city_filter: 0,
                sonar_loot_mode: 0,
                ar_gps_enabled: false,
            },
            focused: false,
            last_scan: None,
            prev_snapshot: None,
            snapshot: None,
            native_dt_sec: 1.0 / 90.0,
            faulted: false,
        }
    }
}

struct EventQueueState {
    seeded: bool,
    prev_mask: u64,
    english: bool,
    pending: VecDeque<AwakeningEvent>,
}

impl EventQueueState {
    const fn new() -> Self {
        Self {
            seeded: false,
            prev_mask: 0,
            english: false,
            pending: VecDeque::new(),
        }
    }
}

static SHARED: Mutex<SharedState> = Mutex::new(SharedState::new());
static EVENTS: Mutex<EventQueueState> = Mutex::new(EventQueueState::new());
static ACTIVE: AtomicBool = AtomicBool::new(false);
static PARRY_ACTIVE: AtomicBool = AtomicBool::new(false);
static HUD_NOTIFY_LIVE: AtomicBool = AtomicBool::new(false);
static FAULTED: AtomicBool = AtomicBool::new(false);
static SCAN_SEQUENCE: AtomicU32 = AtomicU32::new(0);
static ACTIVE_BACKEND: AtomicU8 = AtomicU8::new(ACTIVE_BACKEND_IDLE);
static WAKE_EVENT: AtomicUsize = AtomicUsize::new(0);
static SONAR_SEQ: AtomicU32 = AtomicU32::new(0);
static SONAR_ACTIVE: AtomicBool = AtomicBool::new(false);
static SONAR_LOOT_AT: Mutex<Option<Instant>> = Mutex::new(None);
static PROTOCOL_MASK: AtomicU64 = AtomicU64::new(0);
static FOCUS_SCALE_PENDING: AtomicBool = AtomicBool::new(false);
static FOCUS_SCALE_NONZERO: AtomicBool = AtomicBool::new(false);
static MENU_OPEN: AtomicBool = AtomicBool::new(false);

// ============================================================================
// v3.5 神经武库引擎：Darner 宿主桥、智能自瞄、手动义眼专注联动、零点击黑客、黑墙与反射格挡
// ============================================================================

mod darner_host {
    use std::sync::LazyLock;

    const OP_VERSION: u32 = 0;
    const OP_AIM_DELTA: u32 = 10;
    const OP_FOCUS_SYNC: u32 = 11;
    const OP_PULSE_CONTROL: u32 = 12;
    const OP_TIMESCALE: u32 = 13;

    type Call = unsafe extern "system" fn(u32, u64, u64) -> i64;

    static API: LazyLock<Option<Call>> = LazyLock::new(|| {
        #[cfg(windows)]
        {
            let raw = unsafe { crate::start::resolve_darner_export(c"DarnerPoliceTrainerV1")? };
            let api = unsafe { std::mem::transmute::<unsafe extern "system" fn() -> isize, Call>(raw) };
            (unsafe { api(OP_VERSION, 0, 0) } == 1).then_some(api)
        }
        #[cfg(not(windows))]
        None
    });

    fn call(op: u32, key: u64, arg: u64) -> i64 {
        API.map_or(-5, |api| unsafe { api(op, key, arg) })
    }

    #[allow(dead_code)]
    pub(super) fn send_aim_delta(dh: f32, dp: f32) -> bool {
        if !dh.is_finite() || !dp.is_finite() {
            return false;
        }
        let key = u64::from(dh.to_bits()) | (u64::from(dp.to_bits()) << 32);
        call(OP_AIM_DELTA, key, 0) > 0
    }

    /// 无锁回读 Darner 物理鼠标原始计数累计（独立于自瞄注入，用于识别玩家大幅甩动鼠标破锁）。
    #[allow(dead_code)]
    pub(super) fn raw_mouse_sum() -> Option<(u32, u32)> {
        let raw = call(OP_AIM_DELTA, 0, 1);
        if raw < 0 {
            return None;
        }
        let bits = raw as u64;
        Some(((bits & 0x7FFF_FFFF) as u32, ((bits >> 31) & 0x7FFF_FFFF) as u32))
    }

    pub(super) fn focus_active() -> Option<bool> {
        match call(OP_FOCUS_SYNC, 0, 2) {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }

    pub(super) fn request_focus_sync(want_on: bool) -> bool {
        call(OP_FOCUS_SYNC, 0, u64::from(want_on)) > 0
    }

    /// 仅补充游戏原生专注槽至满额，不注入任何模拟按键，供默认 Caps Lock 键零冲突放行使用。
    pub(super) fn refill_focus_meter() -> bool {
        call(OP_FOCUS_SYNC, 0, 3) > 0
    }

    pub(super) fn pulse_control(control: u32, pad_bits: u32, frames: u8) -> bool {
        let arg = u64::from(pad_bits) | (u64::from(frames.clamp(1, 4)) << 32);
        call(OP_PULSE_CONTROL, u64::from(control), arg) > 0
    }

    pub(super) fn set_timescale(scale: Option<f32>) -> bool {
        match scale {
            Some(s) if s.is_finite() => call(OP_TIMESCALE, u64::from(s.clamp(0.15, 1.0).to_bits()), 1) > 0,
            _ => call(OP_TIMESCALE, 0, 0) > 0,
        }
    }
}

pub(crate) const CMD_BLACKWALL: u32 = 1;
pub(crate) const CMD_VEH_BRAKE_LOCK: u32 = 10;
pub(crate) const CMD_VEH_FLOOR_IT: u32 = 11;
pub(crate) const CMD_VEH_EJECT: u32 = 12;
pub(crate) const CMD_VEH_KILL_ENGINE: u32 = 13;
pub(crate) const CMD_VEH_SELF_DESTRUCT: u32 = 14;
pub(crate) const CMD_PED_SHORT_CIRCUIT: u32 = 20;
pub(crate) const CMD_PED_COLLAPSE: u32 = 21;
pub(crate) const CMD_PED_CYBERPSYCHO: u32 = 22;
pub(crate) const CMD_PED_WEAPON_GLITCH: u32 = 23;
pub(crate) const CMD_PED_CRIPPLE: u32 = 24;

const INPUT_MELEE_BLOCK: u32 = 0xB5EE_EFB7;
const INPUT_MELEE_COUNTER: u32 = 0xEF3A_81B7;
const INPUT_MELEE_ATTACK: u32 = 0xB2F3_77E8;
const PAD_A_BUTTON: u32 = 0x4; // Darner gameinput::A（近战格挡/闪避/反击原生按键）

#[derive(Clone, Copy)]
struct QuickhackSpec {
    cmd: u32,
    upload_sec: f32,
    name_zh: &'static str,
    name_en: &'static str,
    desc_zh: &'static str,
    desc_en: &'static str,
}

const VEH_HACKS: [QuickhackSpec; 5] = [
    QuickhackSpec {
        cmd: CMD_VEH_BRAKE_LOCK,
        upload_sec: 0.35,
        name_zh: "远程急刹锁死",
        name_en: "Brake Lock",
        desc_zh: "强制拉满手刹并清零车速（2.5s 锁死）",
        desc_en: "Full emergency handbrake & velocity clamp (2.5s)",
    },
    QuickhackSpec {
        cmd: CMD_VEH_FLOOR_IT,
        upload_sec: 0.40,
        name_zh: "全速失控暴走",
        name_en: "Floor It",
        desc_zh: "强制点火并以全油门冲出（2.5s）",
        desc_en: "Ignition override & full-throttle surge (2.5s)",
    },
    QuickhackSpec {
        cmd: CMD_VEH_EJECT,
        upload_sec: 0.45,
        name_zh: "强制全员弹射",
        name_en: "Eject Crew",
        desc_zh: "将车内全部乘员强制弹出车外",
        desc_en: "Force all vehicle occupants out onto pavement",
    },
    QuickhackSpec {
        cmd: CMD_VEH_KILL_ENGINE,
        upload_sec: 0.40,
        name_zh: "熄火反锁+警笛",
        name_en: "Kill Engine & Lock",
        desc_zh: "切断引擎、反锁车门并狂响警笛",
        desc_en: "Kill ignition, lock doors & trigger 4s horn",
    },
    QuickhackSpec {
        cmd: CMD_VEH_SELF_DESTRUCT,
        upload_sec: 0.55,
        name_zh: "燃油过载引爆",
        name_en: "Self-Destruct",
        desc_zh: "1.8s 燃料过压倒计时后定向殉爆",
        desc_en: "1.8s fuel-cell overload detonation countdown",
    },
];

const PED_HACKS: [QuickhackSpec; 5] = [
    QuickhackSpec {
        cmd: CMD_PED_SHORT_CIRCUIT,
        upload_sec: 0.40,
        name_zh: "高压神经短路",
        name_en: "Short Circuit",
        desc_zh: "原生电击枪高压痉挛并击倒目标",
        desc_en: "High-voltage Coil Shocker stun & ragdoll",
    },
    QuickhackSpec {
        cmd: CMD_PED_COLLAPSE,
        upload_sec: 0.55,
        name_zh: "系统崩溃秒杀",
        name_en: "System Collapse",
        desc_zh: "静默切断神经中枢 · 无声立即失能",
        desc_en: "Silent neural shutdown — zero noise takedown",
    },
    QuickhackSpec {
        cmd: CMD_PED_CYBERPSYCHO,
        upload_sec: 0.60,
        name_zh: "赛博精神病",
        name_en: "Cyberpsychosis",
        desc_zh: "改写敌我识别 · 反水攻击周边同伴",
        desc_en: "Corrupt IFF — target attacks nearby allies",
    },
    QuickhackSpec {
        cmd: CMD_PED_WEAPON_GLITCH,
        upload_sec: 0.40,
        name_zh: "武器过热缴械",
        name_en: "Weapon Glitch",
        desc_zh: "强制卸载全部武器并触发举手投降",
        desc_en: "Disarm all weapons & force hands-up surrender",
    },
    QuickhackSpec {
        cmd: CMD_PED_CRIPPLE,
        upload_sec: 0.35,
        name_zh: "义体锁死定身",
        name_en: "Cripple Movement",
        desc_zh: "冻结下肢动作输出（6.0s 自动解除）",
        desc_en: "Lock lower-body actuators for 6.0 seconds",
    },
];

const CIV_SIPHON_HACKS: [QuickhackSpec; 5] = [
    QuickhackSpec {
        cmd: crate::v5_features::CMD_PED_SIPHON,
        upload_sec: 0.42,
        name_zh: "虹吸电子银行余额",
        name_en: "Siphon Bank Account",
        desc_zh: "无接触提取目标数字钱包 $250-$1,200",
        desc_en: "Contactless e-wallet siphon ($250-$1,200)",
    },
    PED_HACKS[0],
    PED_HACKS[1],
    PED_HACKS[2],
    PED_HACKS[4],
];

const CCTV_HACKS: [QuickhackSpec; 3] = [
    QuickhackSpec {
        cmd: crate::v5_features::CMD_CCTV_HIJACK,
        upload_sec: 0.28,
        name_zh: "接管实时监控视角",
        name_en: "Hijack Live Camera",
        desc_zh: "接入摄像头实时画面，支持旋转与光学变焦",
        desc_en: "Take over live CCTV lens with pan/tilt/zoom",
    },
    QuickhackSpec {
        cmd: crate::v5_features::CMD_CCTV_JAM,
        upload_sec: 0.32,
        name_zh: "光学静默单机干扰",
        name_en: "Jam Camera Lens",
        desc_zh: "向当前探头注入光学噪波屏蔽信号",
        desc_en: "Blind optical feed on target CCTV node",
    },
    QuickhackSpec {
        cmd: crate::v5_features::CMD_CCTV_WIDE_JAM,
        upload_sec: 0.48,
        name_zh: "35m 广域电子干扰",
        name_en: "Wide-Area Jam (35m)",
        desc_zh: "静默周边 35m 监控并压制执法感知 30 秒",
        desc_en: "Suppress cameras & law perception within 35m for 30s",
    },
];

const ATM_HACKS: [QuickhackSpec; 2] = [
    QuickhackSpec {
        cmd: crate::v5_features::CMD_ATM_PAYOUT,
        upload_sec: 0.42,
        name_zh: "远程吐钞入账",
        name_en: "Remote Cash Payout",
        desc_zh: "强制吐钞 $50-$5,000 直入现金钱包（30s 冷却）",
        desc_en: "Dispense $50-$5,000 directly to wallet (30s CD)",
    },
    QuickhackSpec {
        cmd: crate::v5_features::CMD_ATM_OVERLOAD,
        upload_sec: 0.32,
        name_zh: "过载警报牵制",
        name_en: "Overload Distraction",
        desc_zh: "触发 ATM 故障蜂鸣声吸引路人与保安注意",
        desc_en: "Trigger terminal fault alarm to distract guards",
    },
];

const ALARM_HACKS: [QuickhackSpec; 2] = [
    QuickhackSpec {
        cmd: crate::v5_features::CMD_ALARM_DISARM,
        upload_sec: 0.44,
        name_zh: "解除安防并开锁 35m",
        name_en: "Disarm & Unlock 35m",
        desc_zh: "解锁周边 35m 封锁门并静默警报 60 秒",
        desc_en: "Unlock doors within 35m and silence alarm for 60s",
    },
    QuickhackSpec {
        cmd: crate::v5_features::CMD_ALARM_DECOY,
        upload_sec: 0.32,
        name_zh: "假警报诱饵引离",
        name_en: "Trigger Decoy Alarm",
        desc_zh: "制造定向假警报将周边巡逻引离当前通道",
        desc_en: "Sound decoy alarm to pull nearby patrols away",
    },
];

fn quickhack_specs_for(kind: u8, city_hack_enabled: bool) -> (u8, &'static [QuickhackSpec]) {
    match kind {
        KIND_VEHICLE => (2, &VEH_HACKS),
        KIND_CCTV => (3, &CCTV_HACKS),
        KIND_ATM => (4, &ATM_HACKS),
        KIND_ALARM => (5, &ALARM_HACKS),
        KIND_CIVILIAN if city_hack_enabled => (1, &CIV_SIPHON_HACKS),
        _ => (1, &PED_HACKS),
    }
}

#[derive(Clone, Default)]
struct LockedTargetCtx {
    handle: u32,
    kind: u8,
    is_dead: bool,
    sx: f32,
    sy: f32,
    name: String,
}

#[derive(Clone)]
struct ActiveUpload {
    spec: QuickhackSpec,
    idx: u8,
    target_handle: u32,
    target_is_veh: bool,
    target_name: String,
    elapsed: f32,
}

#[cfg(test)]
#[allow(dead_code)]
#[derive(Clone, Debug)]
struct SmartAimStepOut {
    dh: f32,
    dp: f32,
    is_heart: bool,
    bone_sx: f32,
    bone_sy: f32,
    dist: f32,
    name: String,
}

/// 独立柔顺 Smart-Link 自瞄状态机（当前已临时下线，保留算法与单测便于后续随时恢复）。
#[cfg(test)]
struct SmartAimTracker {
    locked_handle: u32,
    break_handle: u32,
    break_until: Option<Instant>,
    reacquire_after: Option<Instant>,
    prev_mouse_sum: Option<(u32, u32)>,
    flick_vec: [f32; 2],
    last_tick: Option<Instant>,
}

#[cfg(test)]
impl SmartAimTracker {
    const fn new() -> Self {
        Self {
            locked_handle: 0,
            break_handle: 0,
            break_until: None,
            reacquire_after: None,
            prev_mouse_sum: None,
            flick_vec: [0.0, 0.0],
            last_tick: None,
        }
    }

    fn reset_lock(&mut self) {
        self.locked_handle = 0;
        self.break_handle = 0;
        self.break_until = None;
        self.reacquire_after = None;
        self.flick_vec = [0.0, 0.0];
    }

    #[inline]
    fn wrap_diff_31(curr: u32, prev: u32) -> i32 {
        (((curr.wrapping_sub(prev)) << 1) as i32) >> 1
    }

    fn step(
        &mut self,
        snap: &RawSnapshot,
        cfg: EspConfig,
        rmb_held: bool,
        raw_mouse_sum: Option<(u32, u32)>,
        now: Instant,
    ) -> Option<SmartAimStepOut> {
        let dt = self
            .last_tick
            .map_or(1.0 / 60.0, |t| now.saturating_duration_since(t).as_secs_f32())
            .clamp(0.001, 0.10);
        self.last_tick = Some(now);

        let (raw_dx, raw_dy) = match (raw_mouse_sum, self.prev_mouse_sum) {
            (Some((cx, cy)), Some((px, py))) => (Self::wrap_diff_31(cx, px), Self::wrap_diff_31(cy, py)),
            _ => (0, 0),
        };
        self.prev_mouse_sum = raw_mouse_sum;

        // 严格限定仅按住鼠标右键并进入持枪瞄准状态时激活；松开右键立刻清空锁定与破锁冷却
        if cfg.aimbot_mode == AIM_OFF || !rmb_held || snap.player_aiming_firearm == 0 {
            self.reset_lock();
            return None;
        }

        // 玩家真实物理鼠标移动量累计（指数衰减）：仅玩家甩鼠会累积，目标高速奔跑/行车不会增加 raw_dx/raw_dy
        let decay = (-dt / 0.14).exp();
        self.flick_vec[0] = self.flick_vec[0] * decay + raw_dx as f32;
        self.flick_vec[1] = self.flick_vec[1] * decay + raw_dy as f32;
        let flick_travel = self.flick_vec[0].hypot(self.flick_vec[1]);
        let frame_mag = (raw_dx as f32).hypot(raw_dy as f32);

        if self.locked_handle != 0 && (flick_travel >= 85.0 || frame_mag >= 58.0) {
            self.break_handle = self.locked_handle;
            self.break_until = Some(now + Duration::from_millis(750));
            self.reacquire_after = Some(now + Duration::from_millis(160));
            self.locked_handle = 0;
            self.flick_vec = [0.0, 0.0];
            return None;
        }

        if self.reacquire_after.is_some_and(|until| now < until) {
            return None;
        }
        if self.break_until.is_none_or(|until| now >= until) {
            self.break_handle = 0;
            self.break_until = None;
        }

        let fov_deg: f32 = match cfg.aimbot_fov {
            AIM_FOV_TIGHT => 6.0,
            AIM_FOV_WIDE => 16.0,
            _ => 10.0,
        };
        let fov_rad = fov_deg.to_radians();
        let (base_gain, max_step): (f32, f32) = match cfg.aimbot_smooth {
            AIM_SMOOTH_SOFT => (0.14, 0.045),
            AIM_SMOOTH_HARD => (0.48, 0.115),
            _ => (0.25, 0.075),
        };
        // 玩家轻微推动鼠标微调时主动让渡增益，彻底摆脱“铁钳死锁感”
        let yield_scale = if frame_mag >= 14.0 {
            (1.0 - (frame_mag - 14.0) / 44.0).clamp(0.15, 1.0)
        } else {
            1.0
        };
        let eff_gain = base_gain * yield_scale;

        let count = (snap.count as usize).min(MAX_TARGETS);
        let cam_pos = [snap.cam_x, snap.cam_y, snap.cam_z];
        let mut best: Option<(u32, f32, SmartAimStepOut)> = None;
        for t in &snap.targets[..count] {
            if t.kind == KIND_VEHICLE || t.kind == KIND_CORPSE || t.flags & FLAG_ON_SCREEN == 0 {
                continue;
            }
            if t.handle == 0 || t.handle == self.break_handle {
                continue;
            }
            if cfg.aimbot_filter == AIM_FILTER_THREATS && t.kind == KIND_CIVILIAN {
                continue;
            }
            let (use_heart, bone_pos, bsx, bsy) = match cfg.aimbot_mode {
                AIM_HEAD => {
                    if t.bone_flags & BONE_HEAD_VALID == 0 {
                        continue;
                    }
                    (false, [t.head_x, t.head_y, t.head_z], t.head_sx, t.head_sy)
                }
                AIM_HEART => {
                    if t.bone_flags & BONE_HEART_VALID == 0 {
                        continue;
                    }
                    (true, [t.heart_x, t.heart_y, t.heart_z], t.heart_sx, t.heart_sy)
                }
                _ => {
                    if t.bone_flags & BONE_HEAD_VALID != 0 {
                        (false, [t.head_x, t.head_y, t.head_z], t.head_sx, t.head_sy)
                    } else if t.bone_flags & BONE_HEART_VALID != 0 {
                        (true, [t.heart_x, t.heart_y, t.heart_z], t.heart_sx, t.heart_sy)
                    } else {
                        continue;
                    }
                }
            };
            if let Some((dh, dp, ang_err)) = compute_smart_aim_step_tuned(
                cam_pos,
                snap.cam_yaw_rad,
                snap.cam_pitch_rad,
                bone_pos,
                fov_rad,
                eff_gain,
                max_step,
                0.0045,
            ) {
                let score = if t.handle == self.locked_handle {
                    ang_err - 0.025
                } else {
                    ang_err
                };
                if best.as_ref().is_none_or(|b| score < b.1) {
                    let (short_fac, _) = ped_faction_labels(t, cfg.english);
                    best = Some((
                        t.handle,
                        score,
                        SmartAimStepOut {
                            dh,
                            dp,
                            is_heart: use_heart,
                            bone_sx: bsx,
                            bone_sy: bsy,
                            dist: t.dist,
                            name: short_fac.to_owned(),
                        },
                    ));
                }
            }
        }

        if let Some((handle, _, out)) = best {
            self.locked_handle = handle;
            Some(out)
        } else {
            self.locked_handle = 0;
            None
        }
    }
}

struct ArsenalRuntime {
    scanner_open: bool,
    rmb_aim_scan: bool,
    scanner_anim: f32,
    pending_focus_sync: Option<(bool, Instant)>,
    focus_linked_this_open: bool,
    auto_closed_by_focus_at: Option<Instant>,
    focus_native_active: bool,
    selected_hack: u8,
    last_locked: Option<LockedTargetCtx>,
    active_upload: Option<ActiveUpload>,
    detonate_target: Option<(u32, Instant)>,
    last_blackwall_at: Option<Instant>,
    last_receipt_seq: u32,
    // 空手接白刃稳态状态
    parry_state: u8,
    parry_angle: f32,
    parry_dist: f32,
    parry_flash: f32,
    parry_hold_until: Option<Instant>,
    last_parry_pulse: Option<Instant>,
    pending_riposte_at: Option<Instant>,
    slowmo_restore_at: Option<Instant>,
    // 键盘边沿跟踪（无鼠标点击）
    prev_keys: [bool; 12],
}

impl ArsenalRuntime {
    const fn new() -> Self {
        Self {
            scanner_open: false,
            rmb_aim_scan: false,
            scanner_anim: 0.0,
            pending_focus_sync: None,
            focus_linked_this_open: false,
            auto_closed_by_focus_at: None,
            focus_native_active: false,
            selected_hack: 0,
            last_locked: None,
            active_upload: None,
            detonate_target: None,
            last_blackwall_at: None,
            last_receipt_seq: 0,
            parry_state: 0,
            parry_angle: 0.0,
            parry_dist: 999.0,
            parry_flash: 0.0,
            parry_hold_until: None,
            last_parry_pulse: None,
            pending_riposte_at: None,
            slowmo_restore_at: None,
            prev_keys: [false; 12],
        }
    }
}

static ARSENAL: Mutex<ArsenalRuntime> = Mutex::new(ArsenalRuntime::new());

pub(crate) fn is_scanner_open() -> bool {
    ARSENAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .scanner_open
}

/// 主动义眼扫描是否处于任一激活途径（已按下主动热键，或正在按住右键瞄准）。
pub(crate) fn is_active_scan_engaged() -> bool {
    let a = ARSENAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    a.scanner_open || a.rmb_aim_scan
}

pub(crate) fn push_direct_event(ev: AwakeningEvent) {
    if !HUD_NOTIFY_LIVE.load(Ordering::Acquire) {
        return;
    }
    {
        let mut q = EVENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        q.pending.push_back(ev);
        while q.pending.len() > 6 {
            q.pending.pop_front();
        }
    }
    signal_wake_event();
}

/// 主动义眼扫描与游戏原生专注（双槽 `IsSpecialAbilityActive`）边沿联动对账：
/// 1) 玩家按下已绑定的主动扫描热键时立即切开/关闭 `scanner_open`（即使在驾车/室内等原生专注不可用场景也绝不拒开）；
/// 2) 若本次开启确实联动上了原生专注（`focus_linked_this_open == true`），一旦原生专注因冲刺/攀爬/耗尽/按键退出（true -> false），
///    主动义眼扫描在 1 帧内自动同步收起，杜绝状态反相或悬空！
fn reconcile_scanner_with_native_focus(
    a: &mut ArsenalRuntime,
    active_scan_mode: bool,
    native_focus: Option<bool>,
    now: Instant,
) {
    if !active_scan_mode {
        a.scanner_open = false;
        a.focus_linked_this_open = false;
        a.pending_focus_sync = None;
        if let Some(n) = native_focus {
            a.focus_native_active = n;
        }
        return;
    }
    if let Some(native_on) = native_focus {
        let prev_native = a.focus_native_active;
        a.focus_native_active = native_on;
        if native_on {
            if a.scanner_open {
                a.focus_linked_this_open = true;
            }
        } else if a.scanner_open && a.focus_linked_this_open && prev_native {
            a.scanner_open = false;
            a.focus_linked_this_open = false;
            a.auto_closed_by_focus_at = Some(now);
        }
    }
}

/// 计算主动义眼扫描同步原生专注的目标时刻（绝不叠加额外 `SET_TIME_SCALE`）：
/// - 非 `Caps Lock` 任意热键：立即直调原生 `_SPECIAL_ABILITY_ACTIVATE` / `_DEACTIVATE`；
/// - `Caps Lock` 同键：延迟 110ms 对账兜底（若游戏原生已切换则幂等空操作；若改键或按住松手则自动补齐）。
fn plan_focus_sync_at(now: Instant, same_key_as_native_focus: bool) -> Instant {
    if same_key_as_native_focus {
        now + Duration::from_millis(110)
    } else {
        now
    }
}

/// 切换或设定主动义眼扫描状态，并自带真实游戏原生专注启停联动：
/// - 任意非 `Caps Lock` 自定义热键：开启时立即补满专注槽并直调 `_SPECIAL_ABILITY_ACTIVATE`，关闭时直调 `_SPECIAL_ABILITY_DEACTIVATE`；
/// - `Caps Lock` 同键：开启时补满专注槽并延迟 110ms 幂等对账，既不与原生专注键抢跑反相，也兼容改键与按住松手退出。
pub(crate) fn set_active_scanner(want_open: bool, same_key_as_native_focus: bool) {
    if !ACTIVE.load(Ordering::Acquire) {
        return;
    }
    let now = Instant::now();
    let native_state = darner_host::focus_active();
    let sync_at = plan_focus_sync_at(now, same_key_as_native_focus);
    let mut a = ARSENAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    a.scanner_open = want_open;
    if want_open {
        a.auto_closed_by_focus_at = None;
        a.focus_linked_this_open = native_state == Some(true);
        if same_key_as_native_focus {
            let _ = darner_host::refill_focus_meter();
        }
        a.pending_focus_sync = Some((true, sync_at));
    } else {
        a.focus_linked_this_open = false;
        a.pending_focus_sync = Some((false, sync_at));
    }
    drop(a);
    signal_wake_event();
}

pub(crate) fn toggle_active_scanner(same_key_as_native_focus: bool) -> bool {
    let now = Instant::now();
    let (was_open, just_auto_closed) = {
        let a = ARSENAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        (
            a.scanner_open,
            same_key_as_native_focus
                && !a.scanner_open
                && a.auto_closed_by_focus_at
                    .is_some_and(|t| now.duration_since(t) < Duration::from_millis(160)),
        )
    };
    if just_auto_closed {
        return false;
    }
    let next = !was_open;
    set_active_scanner(next, same_key_as_native_focus);
    next
}

/// 释放黑墙网关意念处决（前方锥域 35m 原生 3D 电击痉挛 + 雷击碳化焦黑，零 2D 闪电与零头顶 2D 浮层）。
pub(crate) fn trigger_blackwall(threats_only: bool, english: bool) -> bool {
    if !ACTIVE.load(Ordering::Acquire) {
        return false;
    }
    let now = Instant::now();
    {
        let mut a = ARSENAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if a.last_blackwall_at.is_some_and(|t| now.duration_since(t) < Duration::from_millis(1600)) {
            return false;
        }
        a.last_blackwall_at = Some(now);
    }
    // SAFETY: 仅投递整型命令到无锁/SRWLOCK 队列，实际游戏操作在脚本线程执行。
    let seq = unsafe { mandy_esp_cyberware_submit(CMD_BLACKWALL, 0, u32::from(threats_only)) };
    if seq == 0 {
        push_direct_event(AwakeningEvent {
            proto_tag: if english { "BLACKWALL GATEWAY // BUSY" } else { "BLACKWALL GATEWAY // 队列繁忙" }.into(),
            title: if english { "Blackwall Gateway · Cooling Down" } else { "黑墙协议 · 通道冷却中" }.into(),
            sub: if english { "Wait for active breach sequence to conclude" } else { "等待当前神经越界序列完成" }.into(),
            rgb: [255, 190, 59],
            icon_id: esp_protocols::ICON_SYS_BLACKWALL,
            bus: 255,
            revoked: true,
        });
        return false;
    }
    signal_wake_event();
    true
}

fn start_quickhack_index(a: &mut ArsenalRuntime, cfg: EspConfig, idx: usize) {
    if !cfg.cyberdeck_enabled || a.active_upload.is_some() {
        return;
    }
    let Some(tgt) = a.last_locked.clone() else {
        return;
    };
    if tgt.handle == 0 || tgt.is_dead {
        return;
    }
    let (_, specs) = quickhack_specs_for(tgt.kind, cfg.city_hack_enabled);
    if idx >= specs.len() {
        return;
    }
    let spec = specs[idx];
    a.selected_hack = idx as u8;
    a.active_upload = Some(ActiveUpload {
        spec,
        idx: idx as u8,
        target_handle: tgt.handle,
        target_is_veh: tgt.kind == KIND_VEHICLE,
        target_name: tgt.name,
        elapsed: 0.0,
    });
}

/// 零鼠标点击键盘轮询（仅在游戏前台且 Home 菜单关闭且战术目镜开启时调用）。
/// `scanner_vk` / `blackwall_vk`: 严格不设硬编码默认键（`None` 时不轮询，仅当用户通过菜单 K 键显式绑定时生效）。
#[cfg(windows)]
pub(crate) fn poll_v35_inputs(
    cfg: EspConfig,
    game_active: bool,
    menu_open: bool,
    scanner_vk: Option<u8>,
    blackwall_vk: Option<u8>,
    key_down_fn: impl Fn(i32) -> bool,
) {
    MENU_OPEN.store(menu_open, Ordering::Release);
    if !cfg.enabled || !game_active || menu_open {
        let mut a = ARSENAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        a.prev_keys = [false; 12];
        a.rmb_aim_scan = false;
        if a.scanner_open && (!cfg.enabled || !game_active) {
            a.scanner_open = false;
            a.focus_linked_this_open = false;
            a.pending_focus_sync = Some((false, Instant::now()));
        }
        return;
    }

    let rmb_down = key_down_fn(0x02); // VK_RBUTTON
    let scan_key = scanner_vk.unwrap_or(0);
    let bw_key = blackwall_vk.unwrap_or(0);
    let same_as_native_focus = scan_key == 0x14;
    let keys_to_poll: [i32; 12] = [
        i32::from(scan_key), // 0: scanner (only when explicitly bound in Hold mode)
        i32::from(bw_key),   // 1: blackwall (None by default; standard hotkey_edges handles bound keys)
        0x26,                // 2: VK_UP
        0x28,                // 3: VK_DOWN
        i32::from(b'Q'),     // 4: Q
        i32::from(b'E'),     // 5: E
        i32::from(b'F'),     // 6: F (execute in Active Scan)
        i32::from(b'1'),     // 7: 1
        i32::from(b'2'),     // 8: 2
        i32::from(b'3'),     // 9: 3
        i32::from(b'4'),     // 10: 4
        i32::from(b'5'),     // 11: 5
    ];

    let cur: [bool; 12] = std::array::from_fn(|i| keys_to_poll[i] != 0 && key_down_fn(keys_to_poll[i]));
    let mut trigger_bw = false;
    let mut scanner_cmd: Option<bool> = None;

    {
        let mut a = ARSENAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let prev = a.prev_keys;
        let rising = |i: usize| cur[i] && !prev[i];
        let falling = |i: usize| !cur[i] && prev[i];

        a.rmb_aim_scan = cfg.active_scan_mode() && rmb_down;

        if cfg.active_scan_mode() {
            if scan_key != 0 {
                if cfg.scanner_hold {
                    if rising(0) {
                        scanner_cmd = Some(true);
                    } else if falling(0) && a.scanner_open {
                        scanner_cmd = Some(false);
                    }
                } else if rising(0) {
                    scanner_cmd = Some(!a.scanner_open);
                }
            }
        } else if a.scanner_open {
            a.scanner_open = false;
            a.focus_linked_this_open = false;
        }

        if bw_key != 0 && rising(1) {
            trigger_bw = true;
        }

        // 赛博接入仓黑客热键：与信息卡共享显示逻辑（被动 / 主动热键 / 主动右键瞄准通用）：
        // - 被动与主动右键瞄准期间：数字键 1-5 一键直发（不抢占 Q/E/F）；
        // - 主动热键扫描开启期间：额外支持 ↑↓/QE 切项与 F 释放选中项。
        let scan_engaged = a.scanner_open || a.rmb_aim_scan;
        let hack_len = a
            .last_locked
            .as_ref()
            .filter(|t| t.handle != 0 && !t.is_dead)
            .map_or(0, |t| quickhack_specs_for(t.kind, cfg.city_hack_enabled).1.len());
        if cfg.quickhacks_active(scan_engaged) && hack_len > 0 {
            let len_u8 = hack_len as u8;
            if a.selected_hack >= len_u8 {
                a.selected_hack = 0;
            }
            if a.scanner_open {
                if rising(2) || rising(4) {
                    a.selected_hack = (a.selected_hack + len_u8 - 1) % len_u8;
                }
                if rising(3) || rising(5) {
                    a.selected_hack = (a.selected_hack + 1) % len_u8;
                }
                if rising(6) {
                    let sel = usize::from(a.selected_hack);
                    start_quickhack_index(&mut a, cfg, sel);
                }
            }
            for digit in 0..hack_len.min(5) {
                if rising(7 + digit) {
                    start_quickhack_index(&mut a, cfg, digit);
                    break;
                }
            }
        }
        a.prev_keys = cur;
    }

    if let Some(want_open) = scanner_cmd {
        set_active_scanner(want_open, same_as_native_focus);
    }
    if trigger_bw {
        trigger_blackwall(cfg.blackwall_filter == AIM_FILTER_THREATS, cfg.english);
    }
}

#[cfg(test)]
#[inline]
pub(crate) fn wrap_rad_pi(mut r: f32) -> f32 {
    while r > std::f32::consts::PI {
        r -= std::f32::consts::TAU;
    }
    while r < -std::f32::consts::PI {
        r += std::f32::consts::TAU;
    }
    r
}

/// 纯函数智能自瞄解算（当前自瞄临时下线，保留单测与算法便于后续恢复）。
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn compute_smart_aim_step_tuned(
    cam_pos: [f32; 3],
    cam_yaw_rad: f32,
    cam_pitch_rad: f32,
    bone_pos: [f32; 3],
    fov_rad: f32,
    gain: f32,
    max_step: f32,
    deadzone_rad: f32,
) -> Option<(f32, f32, f32)> {
    let dx = bone_pos[0] - cam_pos[0];
    let dy = bone_pos[1] - cam_pos[1];
    let dz = bone_pos[2] - cam_pos[2];
    let horiz = dx.hypot(dy);
    let dist = horiz.hypot(dz);
    if !dist.is_finite() || dist < 0.8 || dist > 160.0 {
        return None;
    }
    // 与 esp_scan.hpp `camera_forward_from_rad` 一致：yaw=0 朝北(+Y), yaw=-pi/2 朝东(+X)
    let target_yaw = (-dx).atan2(dy);
    let target_pitch = dz.atan2(horiz);
    let err_yaw = wrap_rad_pi(target_yaw - cam_yaw_rad);
    let err_pitch = (target_pitch - cam_pitch_rad).clamp(-0.65, 0.65);
    let ang_err = err_yaw.hypot(err_pitch);
    if !ang_err.is_finite() || ang_err > fov_rad {
        return None;
    }
    if ang_err <= deadzone_rad {
        return Some((0.0, 0.0, ang_err));
    }
    let g = gain.clamp(0.04, 0.75);
    let cap = max_step.clamp(0.02, 0.14);
    let dh = (err_yaw * g).clamp(-cap, cap);
    let dp = (err_pitch * g).clamp(-cap, cap);
    Some((dh, dp, ang_err))
}

#[cfg(test)]
pub(crate) fn compute_smart_aim_step(
    cam_pos: [f32; 3],
    cam_yaw_rad: f32,
    cam_pitch_rad: f32,
    bone_pos: [f32; 3],
    fov_rad: f32,
    gain: f32,
) -> Option<(f32, f32, f32)> {
    compute_smart_aim_step_tuned(cam_pos, cam_yaw_rad, cam_pitch_rad, bone_pos, fov_rad, gain, 0.14, 0.0)
}

#[cfg(windows)]
fn is_rmb_held() -> bool {
    // SAFETY: 只读 Win32 鼠标右键（VK_RBUTTON = 0x02）实时物理按下状态。
    unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0x02) < 0 }
}

#[cfg(not(windows))]
fn is_rmb_held() -> bool {
    false
}

/// 纯逻辑步进 100% 空手接白刃自动闪避脉冲与稳态保持窗口：
/// - 无需玩家手动长按空格，同时下发 `INPUT_MELEE_BLOCK` + `INPUT_MELEE_COUNTER`（3 帧）与虚拟手柄原生 `A (0x4)`（约 84ms），
///   配合 175ms 节拍（约 84ms 高电平 + 91ms 回落）稳定产生清晰上升沿；
/// - 中心 HUD 状态保持稳态 `parry_state = 2` 与 900ms 防抖保持窗，彻底消除跳字与闪烁。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct ParryStepAction {
    fire_dodge_combo: bool,
    fire_riposte: bool,
    enter_slowmo: bool,
    restore_slowmo: bool,
}

fn step_reflex_parry_runtime(
    a: &mut ArsenalRuntime,
    snap: &RawSnapshot,
    cfg: EspConfig,
    now: Instant,
) -> ParryStepAction {
    let mut act = ParryStepAction::default();
    if let Some(rip_at) = a.pending_riposte_at
        && now >= rip_at
    {
        a.pending_riposte_at = None;
        act.fire_riposte = true;
    }
    if let Some(restore_at) = a.slowmo_restore_at
        && now >= restore_at
    {
        a.slowmo_restore_at = None;
        act.restore_slowmo = true;
    }

    let melee_eligible = cfg.parry_mode != PARRY_OFF
        && !crate::v5_features::is_hostage_active()
        && snap.player_in_vehicle == 0
        && snap.player_aiming_firearm == 0
        && snap.melee_threat_active != 0
        && snap.melee_threat_dist <= 3.65;

    if melee_eligible {
        a.parry_angle = snap.melee_threat_angle;
        a.parry_dist = snap.melee_threat_dist;
        a.parry_state = 2;
        a.parry_hold_until = Some(now + Duration::from_millis(900));
        let refractory_ok = a
            .last_parry_pulse
            .is_none_or(|t| now.duration_since(t) >= Duration::from_millis(175));
        if refractory_ok {
            a.last_parry_pulse = Some(now);
            act.fire_dodge_combo = true;
            if cfg.parry_mode == PARRY_COUNTER && a.pending_riposte_at.is_none() {
                a.pending_riposte_at = Some(now + Duration::from_millis(210));
            } else if cfg.parry_mode == PARRY_SLOW && a.slowmo_restore_at.is_none() {
                act.enter_slowmo = true;
                a.slowmo_restore_at = Some(now + Duration::from_millis(360));
            }
        }
    } else if cfg.parry_mode == PARRY_OFF {
        a.parry_state = 0;
        a.parry_hold_until = None;
        a.parry_dist = 999.0;
    }
    act
}

fn step_smart_aim_and_parry_on_snapshot(snap: &RawSnapshot, cfg: EspConfig, now: Instant) {
    let rmb_held = is_rmb_held();
    let menu_open = MENU_OPEN.load(Ordering::Acquire);
    let mut a = ARSENAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);

    // 1. 消费待同步的原生专注指令，并与双槽原生专注状态执行边沿同步对账
    if let Some((want_on, fire_at)) = a.pending_focus_sync
        && now >= fire_at
    {
        a.pending_focus_sync = None;
        let _ = darner_host::request_focus_sync(want_on);
    }
    reconcile_scanner_with_native_focus(&mut a, cfg.active_scan_mode(), darner_host::focus_active(), now);

    // 主动义眼扫描下按住鼠标右键（或手柄举枪瞄准）同步激活信息卡与黑客菜单
    a.rmb_aim_scan = cfg.active_scan_mode() && !menu_open && (rmb_held || snap.player_aiming_firearm != 0);

    // 2. Smart-Link 智能自瞄已临时下线（不读取骨骼、不发送任何相机增量）

    // 3. 100% 空手接白刃（免长按空格：同步注入 MELEE_BLOCK + MELEE_COUNTER + 虚拟手柄 A 脉冲）
    let parry_act = step_reflex_parry_runtime(&mut a, snap, cfg, now);
    drop(a);

    if parry_act.fire_dodge_combo {
        let _ = darner_host::pulse_control(INPUT_MELEE_BLOCK, PAD_A_BUTTON, 3);
        let _ = darner_host::pulse_control(INPUT_MELEE_COUNTER, 0, 3);
    }
    if parry_act.fire_riposte {
        let _ = darner_host::pulse_control(INPUT_MELEE_ATTACK, 0, 1);
    }
    if parry_act.enter_slowmo {
        let _ = darner_host::set_timescale(Some(0.35));
    } else if parry_act.restore_slowmo {
        let _ = darner_host::set_timescale(None);
    }
}

fn step_arsenal_frame(
    cfg: EspConfig,
    dt: f32,
    locked: Option<LockedTargetCtx>,
    fade_hack_kind: u8,
) -> RenderArsenal {
    let now = Instant::now();
    let mut out = RenderArsenal {
        scanner_mode: cfg.scan_mode.min(2),
        cyberdeck_enabled: u8::from(cfg.cyberdeck_enabled),
        aim_mode: AIM_OFF, // 自瞄临时下线
        parry_mode: cfg.parry_mode.min(3),
        ..Default::default()
    };

    // 检查 C++ Cyberware 执行回执并转为 NEURAL OS 播报
    let mut rcpt_seq = 0u32;
    let mut rcpt_kind = 0u32;
    let mut rcpt_status = 0i32;
    let mut rcpt_count = 0u32;
    let has_rcpt = unsafe {
        mandy_esp_cyberware_poll_receipt(&mut rcpt_seq, &mut rcpt_kind, &mut rcpt_status, &mut rcpt_count) != 0
    };

    let mut a = ARSENAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if has_rcpt && rcpt_seq != 0 && rcpt_seq != a.last_receipt_seq {
        a.last_receipt_seq = rcpt_seq;
        if rcpt_kind == CMD_BLACKWALL {
            if rcpt_status > 0 && rcpt_count > 0 {
                push_direct_event(AwakeningEvent {
                    proto_tag: if cfg.english {
                        "BLACKWALL GATEWAY // BREACH EXECUTED"
                    } else {
                        "BLACKWALL GATEWAY // 黑墙协议越界释放"
                    }
                    .into(),
                    title: if cfg.english {
                        format!("Blackwall Execution · {rcpt_count} Targets Fried")
                    } else {
                        format!("黑墙意念处决 · {rcpt_count} 名目标神经烧毁")
                    },
                    sub: if cfg.english {
                        "Native 3D high-voltage electrocution & charring active (zero blast)"
                    } else {
                        "原生 3D 高压触电痉挛与起火焦黑已生效（零爆炸）"
                    }
                    .into(),
                    rgb: [255, 23, 68],
                    icon_id: esp_protocols::ICON_SYS_BLACKWALL,
                    bus: 255,
                    revoked: false,
                });
            } else {
                push_direct_event(AwakeningEvent {
                    proto_tag: if cfg.english { "BLACKWALL GATEWAY // NO TARGET" } else { "BLACKWALL GATEWAY // 锥域无目标" }.into(),
                    title: if cfg.english { "No Valid Targets in 35m Cone" } else { "前方 35m 锥域内未锁定有效目标" }.into(),
                    sub: if cfg.english { "Aim toward active hostiles or switch filter to All NPCs" } else { "请面朝敌对目标释放，或在菜单切换作用对象" }.into(),
                    rgb: [255, 190, 59],
                    icon_id: esp_protocols::ICON_SYS_BLACKWALL,
                    bus: 255,
                    revoked: true,
                });
            }
        }
    }

    // 主动义眼扫描平滑动画（仅在主动扫描模式下激活；彻底移除 RAM 概念）
    if !cfg.active_scan_mode() {
        a.scanner_open = false;
        a.focus_linked_this_open = false;
    }
    let target_anim = if a.scanner_open { 1.0 } else { 0.0 };
    a.scanner_anim += (target_anim - a.scanner_anim) * (dt * 11.0).min(1.0);

    // 更新最新锁定目标
    if locked.as_ref().map(|l| l.handle) != a.last_locked.as_ref().map(|l| l.handle) {
        a.selected_hack = 0;
    }
    a.last_locked = locked.clone();

    // 推进正在上传的 Quickhack
    let mut completed_hack: Option<ActiveUpload> = None;
    if let Some(up) = &mut a.active_upload {
        up.elapsed += dt;
        if up.elapsed >= up.spec.upload_sec {
            completed_hack = a.active_upload.take();
        }
    }
    if let Some(done) = completed_hack {
        if done.spec.cmd >= 30 {
            // 城市设施黑客与路人银行虹吸走 v5_features 专用脚本队列，真实执行回执将带入账金额/解锁门数推送至 HUD
            let _ = crate::v5_features::submit_city_cmd(done.spec.cmd, done.target_handle, 0);
        } else {
            // SAFETY: 投递验证后的 Quickhack 指令到脚本线程。
            let _ = unsafe { mandy_esp_cyberware_submit(done.spec.cmd, done.target_handle, 0) };
            if done.spec.cmd == CMD_VEH_SELF_DESTRUCT {
                a.detonate_target = Some((done.target_handle, now + Duration::from_millis(1800)));
            }
            push_direct_event(AwakeningEvent {
                proto_tag: format!("QUICKHACK // {}", done.spec.name_en.to_ascii_uppercase()),
                title: if cfg.english {
                    format!("{} · Uploaded", done.spec.name_en)
                } else {
                    format!("{} · 注入完成", done.spec.name_zh)
                },
                sub: if cfg.english {
                    format!("{} — {}", done.target_name, done.spec.desc_en)
                } else {
                    format!("目标：{} — {}", done.target_name, done.spec.desc_zh)
                },
                rgb: if done.target_is_veh { [66, 227, 255] } else { [199, 125, 255] },
                icon_id: esp_protocols::ICON_SYS_HACK,
                bus: 255,
                revoked: false,
            });
        }
    }

    // 稳态平滑过渡反射闪避提示（近战期间恒定保持 1.0 透明度不闪烁，脱离近战后平滑淡出）
    let parry_holding = cfg.parry_mode != PARRY_OFF
        && a.parry_hold_until.is_some_and(|until| now < until);
    if parry_holding {
        a.parry_state = 2;
        a.parry_flash = (a.parry_flash + dt * 6.5).min(1.0);
    } else {
        a.parry_flash = (a.parry_flash - dt * 3.0).max(0.0);
        if a.parry_flash <= 0.01 {
            a.parry_state = 0;
            a.parry_dist = 999.0;
            a.parry_hold_until = None;
        }
    }

    // 填充 RenderArsenal（黑客选项单与信息卡共享显示逻辑，含主动热键与右键瞄准，赛博接入仓关闭时自动隐藏）
    out.scanner_open = u8::from(a.scanner_open);
    out.focus_native_active = u8::from(a.focus_native_active);
    out.scanner_anim = a.scanner_anim;
    out.f2_sweep_age = -1.0;

    let qh_allowed = cfg.quickhacks_active(a.scanner_open || a.rmb_aim_scan);
    if qh_allowed
        && let Some(tgt) = &locked
        && !tgt.is_dead
    {
        let (hkind, specs) = quickhack_specs_for(tgt.kind, cfg.city_hack_enabled);
        let hcount = specs.len().min(5);
        out.hack_kind = hkind;
        out.hack_count = hcount as u8;
        out.hack_selected = a.selected_hack.min(hcount.saturating_sub(1) as u8);
        out.hack_target_sx = tgt.sx;
        out.hack_target_sy = tgt.sy;
        for (i, sp) in specs.iter().take(5).enumerate() {
            copy_cstr(
                &mut out.hack_names[i],
                if cfg.english { sp.name_en } else { sp.name_zh },
            );
        }
        if let Some((dh, until)) = a.detonate_target {
            if now < until {
                if dh == tgt.handle {
                    out.hack_detonate_rem = until.saturating_duration_since(now).as_secs_f32();
                }
            } else {
                a.detonate_target = None;
            }
        }
    } else if qh_allowed && fade_hack_kind != 0 {
        let specs: &[QuickhackSpec] = match fade_hack_kind {
            2 => &VEH_HACKS,
            3 => &CCTV_HACKS,
            4 => &ATM_HACKS,
            5 => &ALARM_HACKS,
            _ => &PED_HACKS,
        };
        let hcount = specs.len().min(5);
        out.hack_kind = fade_hack_kind;
        out.hack_count = hcount as u8;
        out.hack_selected = a.selected_hack.min(hcount.saturating_sub(1) as u8);
        for (i, sp) in specs.iter().take(5).enumerate() {
            copy_cstr(
                &mut out.hack_names[i],
                if cfg.english { sp.name_en } else { sp.name_zh },
            );
        }
    }

    if let Some(up) = &a.active_upload {
        out.hack_uploading = 1;
        out.hack_active_idx = up.idx;
        out.hack_upload_frac = (up.elapsed / up.spec.upload_sec).clamp(0.0, 1.0);
        copy_cstr(
            &mut out.hack_upload_label,
            if cfg.english { up.spec.name_en } else { up.spec.name_zh },
        );
    }

    // 自瞄临时下线：始终清零自瞄锁态
    out.aim_mode = AIM_OFF;
    out.aim_locked = 0;

    out.parry_state = a.parry_state;
    out.parry_angle = a.parry_angle;
    out.parry_dist = a.parry_dist;
    out.parry_flash = a.parry_flash;
    if a.parry_state != 0 && a.parry_flash > 0.01 {
        let txt = if cfg.english {
            "EVASION PROTOCOL ACTIVE · AUTO-DEFLECT"
        } else {
            "绝对闪避协议激活 · 近战自动偏转中"
        };
        copy_cstr(&mut out.parry_pill_text, txt);
    }

    out
}

#[cfg(windows)]
pub(crate) fn set_wake_event(handle: usize) {
    WAKE_EVENT.store(handle, Ordering::Release);
}

#[cfg(windows)]
fn signal_wake_event() {
    let h = WAKE_EVENT.load(Ordering::Acquire);
    if h != 0 {
        // SAFETY: 由 `overlay_esp_v1` 维护的有效自动复位 Win32 Event 句柄。
        unsafe {
            windows_sys::Win32::System::Threading::SetEvent(h as *mut std::ffi::c_void);
        }
    }
}

#[cfg(not(windows))]
fn signal_wake_event() {}

fn drain_pending_events() -> Vec<AwakeningEvent> {
    let mut q = EVENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if q.pending.is_empty() {
        return Vec::new();
    }
    q.pending.drain(..).collect()
}

/// 同步 39 项持久化协议位掩码：首次调用静默建基线，后续任意开关跳变自动播报世界观协议觉醒/解除动画。
pub(crate) fn sync_protocols(mask: u64, english: bool) {
    let masked = mask & ((1u64 << PROTOCOL_COUNT) - 1);
    PROTOCOL_MASK.store(masked, Ordering::Release);

    let mut wakeup = false;
    {
        let mut q = EVENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        q.english = english;
        if !q.seeded {
            q.seeded = true;
            q.prev_mask = masked;
            return;
        }
        let diff = q.prev_mask ^ masked;
        if diff == 0 {
            return;
        }
        q.prev_mask = masked;
        if HUD_NOTIFY_LIVE.load(Ordering::Acquire) {
            // 若一次批量切换超过 4 项，仅播报优先项（优先 VCPD 司法豁免 / 生物力场）避免刷屏
            let mut emitted = 0usize;
            for bit in 0..PROTOCOL_COUNT {
                if diff & (1u64 << bit) == 0 {
                    continue;
                }
                let on = masked & (1u64 << bit) != 0;
                q.pending.push_back(esp_protocols::build_protocol_event(bit, on, english));
                while q.pending.len() > 6 {
                    q.pending.pop_front();
                }
                emitted += 1;
                wakeup = true;
                if emitted >= 3 {
                    break;
                }
            }
        }
    }
    if wakeup {
        signal_wake_event();
    }
}

/// 将 Menu 单次通知转译接入 HUD 主角系统播报（持久化开关重复提示自动去重）。
#[allow(dead_code)]
pub(crate) fn push_menu_notice(zh: &str, en: &str) {
    push_menu_notice_ctx(zh, en, false);
}

/// 带双无敌上下文的 Menu 通知接入（F2 治疗/修车自动匹配分子外观重构双环徽章横幅，不绘制全屏扫光）。
pub(crate) fn push_menu_notice_ctx(zh: &str, en: &str, god_and_veh_god: bool) {
    if !HUD_NOTIFY_LIVE.load(Ordering::Acquire) {
        return;
    }
    if zh.trim().is_empty() && en.trim().is_empty() {
        return;
    }
    if esp_protocols::is_redundant_protocol_toggle_notice(zh, en) {
        return;
    }
    {
        let mut q = EVENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let ev = esp_protocols::translate_menu_notice_ctx(zh, en, q.english, god_and_veh_god);
        q.pending.push_back(ev);
        while q.pending.len() > 6 {
            q.pending.pop_front();
        }
    }
    signal_wake_event();
}

/// 返回当前 HUD 是否正在接管 Menu 通知（为真时自动屏蔽旧版底部黑条 Toast）。
pub(crate) fn hud_notify_active() -> bool {
    HUD_NOTIFY_LIVE.load(Ordering::Acquire)
}

/// 供 v5_features 城市黑客与快传回执直接推送至 NEURAL OS HUD 横幅。
pub(crate) fn push_hud_notice(text: &str, tone: u8, icon_id: u8) {
    let (title_part, sub_part) = text
        .split_once(" · ")
        .unwrap_or((text, "NEURAL OS // 终端指令执行完毕"));
    let (proto_tag, rgb, revoked) = match tone {
        2 => ("CITY GRID // STATUS", [255, 190, 59], true),
        3 => ("CITY GRID // REJECTED", [255, 66, 90], true),
        _ => ("CITY GRID // EXECUTED", [66, 227, 255], false),
    };
    push_direct_event(AwakeningEvent {
        proto_tag: proto_tag.into(),
        title: title_part.trim().to_owned(),
        sub: sub_part.trim().to_owned(),
        rgb,
        icon_id,
        bus: 255,
        revoked,
    });
}

pub(crate) fn is_sonar_loot_active() -> bool {
    let guard = SONAR_LOOT_AT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    guard.is_some_and(|t| t.elapsed() < crate::v5_features::LOOT_DISPLAY_DURATION)
}

pub(crate) fn trigger_sonar_pulse() -> bool {
    if !ACTIVE.load(Ordering::Acquire) {
        return false;
    }
    *SONAR_LOOT_AT.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Instant::now());
    SONAR_ACTIVE.store(true, Ordering::Release);
    SONAR_SEQ.fetch_add(1, Ordering::AcqRel);
    signal_wake_event();
    true
}

pub(crate) fn set_active_backend(mode: u8) {
    ACTIVE_BACKEND.store(mode, Ordering::Release);
}

pub(crate) fn active_backend() -> u8 {
    ACTIVE_BACKEND.load(Ordering::Acquire)
}

pub(crate) fn configure(mut config: EspConfig, focused: bool) {
    config.aimbot_mode = AIM_OFF; // 智能自瞄临时下线
    let want_active = config.enabled && focused && !FAULTED.load(Ordering::Relaxed);
    let was_active = ACTIVE.swap(want_active, Ordering::AcqRel);
    let parry_only = !want_active && config.parry_mode != PARRY_OFF && focused && !FAULTED.load(Ordering::Relaxed);
    PARRY_ACTIVE.store(parry_only, Ordering::Release);
    HUD_NOTIFY_LIVE.store(want_active && config.has_layer(LAYER_HUD_NOTIFY), Ordering::Release);

    // 同步原生专注模式时间倍率覆盖（即使 ESP 视觉关闭也允许生效并在切回原生默认时自动还原）
    let target_focus_scale = config.focus_time_scale();
    // SAFETY: 仅更新 C++ 原子浮点倍率槽位，实际写入在脚本线程 SEH 保护下执行。
    unsafe { mandy_esp_set_focus_time_scale(target_focus_scale) };
    let is_nonzero = target_focus_scale > 0.0;
    let was_nonzero = FOCUS_SCALE_NONZERO.swap(is_nonzero, Ordering::AcqRel);
    if focused && !FAULTED.load(Ordering::Relaxed) && (is_nonzero || was_nonzero) {
        FOCUS_SCALE_PENDING.store(true, Ordering::Release);
    } else if !focused {
        FOCUS_SCALE_PENDING.store(false, Ordering::Release);
    }

    let mut changed = was_active != want_active;
    {
        let mut state = SHARED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if state.config != config || state.focused != focused {
            changed = true;
        }
        state.config = config;
        state.focused = focused;
        if !config.enabled || !focused {
            state.prev_snapshot = None;
            state.snapshot = None;
            SONAR_ACTIVE.store(false, Ordering::Release);
        }
    }
    // 开启 ESP 双翼警情融合时自动隐藏左上角旧 GDI 警情小窗
    crate::overlay::set_esp_wings_suppress(want_active && config.has_layer(LAYER_WINGS));
    if changed {
        signal_wake_event();
    }
}

pub(crate) fn pending() -> bool {
    ACTIVE.load(Ordering::Acquire)
        || PARRY_ACTIVE.load(Ordering::Acquire)
        || FOCUS_SCALE_PENDING.load(Ordering::Acquire)
}

pub(crate) fn is_faulted() -> bool {
    FAULTED.load(Ordering::Relaxed)
}

const SCAN_OK: i32 = 1;
const SCAN_SKIP: i32 = 0;
const SCAN_PAUSED: i32 = -2;
const SCAN_MIN_INTERVAL: Duration = Duration::from_millis(1);
const SNAPSHOT_GRACE: Duration = Duration::from_millis(900);

fn apply_scan_outcome(state: &mut SharedState, status: i32, snap: Box<RawSnapshot>, now: Instant) -> bool {
    match status {
        SCAN_OK if snap.valid != 0 => {
            if let Some((prev_at, prev_snap)) = state.snapshot.take() {
                let dt = now.saturating_duration_since(prev_at).as_secs_f32();
                if (0.003..=0.050).contains(&dt) {
                    state.native_dt_sec = state.native_dt_sec * 0.72 + dt * 0.28;
                }
                state.prev_snapshot = Some((prev_at, prev_snap));
            }
            state.last_scan = Some(now);
            state.snapshot = Some((now, snap));
            true
        }
        SCAN_SKIP => false,
        SCAN_PAUSED => {
            state.last_scan = Some(now);
            state.prev_snapshot = None;
            state.snapshot = None;
            false
        }
        status if status < 0 => {
            state.faulted = true;
            state.prev_snapshot = None;
            state.snapshot = None;
            false
        }
        _ => false,
    }
}

pub(crate) fn script_tick(base: usize) {
    if base == 0 {
        return;
    }
    let esp_active = ACTIVE.load(Ordering::Acquire);
    let parry_only = PARRY_ACTIVE.load(Ordering::Acquire);
    let focus_pending = FOCUS_SCALE_PENDING.load(Ordering::Acquire);
    if !esp_active && !parry_only && !focus_pending {
        return;
    }
    // 优先推进脚本线程 Cyberware 指令队列、定时任务与原生专注倍率覆盖
    // SAFETY: 仅在脚本线程内运行，内部执行 FNV-1a 校验、with_ammo_lock 与 SEH 保护。
    let cw_rc = unsafe { mandy_esp_cyberware_tick(base) };
    if focus_pending && !FOCUS_SCALE_NONZERO.load(Ordering::Acquire) && cw_rc != 0 {
        // 已将原生专注倍率还原为 0.0（原生默认），停止空闲轮询
        FOCUS_SCALE_PENDING.store(false, Ordering::Release);
    }
    if !esp_active && !parry_only {
        return;
    }

    let now = Instant::now();
    let rmb_live = !MENU_OPEN.load(Ordering::Acquire) && is_rmb_held();
    let scan_engaged_base = is_active_scan_engaged();
    let (cfg, max_range, flags) = {
        let Ok(state) = SHARED.try_lock() else {
            return;
        };
        if !state.focused || state.faulted {
            return;
        }
        if !state.config.enabled && state.config.parry_mode == PARRY_OFF {
            return;
        }
        if state.last_scan.is_some_and(|t| now.saturating_duration_since(t) < SCAN_MIN_INTERVAL) {
            return;
        }
        if !state.config.enabled {
            // 仅「玩家 → 100% 空手接白刃」开启时走极轻量 12m 360° 近战监测，不触发射线/载具/目镜渲染
            (state.config, 12.0, 1u32 << 10)
        } else {
            let scan_engaged_now = scan_engaged_base || (state.config.active_scan_mode() && rmb_live);
            (
                state.config,
                state.config.max_range(),
                state.config.scan_flags(SONAR_ACTIVE.load(Ordering::Acquire), scan_engaged_now),
            )
        }
    };

    // 堆分配 RawSnapshot，严禁占用游戏脚本线程宝贵的栈空间（24 KB 安全边界）
    let mut snap = Box::new(RawSnapshot::default());
    // SAFETY: 仅在脚本钩子回调中同步调用经 FNV-1a 校验的只读扫描器，受 SEH 保护。
    let status = unsafe { mandy_esp_v1_scan(base, max_range, flags, snap.as_mut()) };
    if status == SCAN_OK && snap.valid != 0 {
        step_smart_aim_and_parry_on_snapshot(&snap, cfg, now);
    }
    if !esp_active {
        if status < 0 && status != SCAN_PAUSED {
            FAULTED.store(true, Ordering::Release);
            PARRY_ACTIVE.store(false, Ordering::Release);
        }
        return;
    }
    let updated = {
        let mut state = SHARED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let u = apply_scan_outcome(&mut state, status, snap, now);
        if state.faulted {
            FAULTED.store(true, Ordering::Release);
            ACTIVE.store(false, Ordering::Release);
            HUD_NOTIFY_LIVE.store(false, Ordering::Release);
            crate::overlay::set_esp_wings_suppress(false);
        }
        u
    };
    if updated {
        SCAN_SEQUENCE.fetch_add(1, Ordering::AcqRel);
        signal_wake_event();
    }
}

pub(crate) struct SnapshotBundle {
    pub config: EspConfig,
    pub prev: Option<(Instant, Box<RawSnapshot>)>,
    pub curr: (Instant, Box<RawSnapshot>),
    pub native_dt_sec: f32,
}

pub(crate) fn latest_snapshot_bundle() -> Option<SnapshotBundle> {
    let state = SHARED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if !state.focused || state.faulted {
        return None;
    }
    if !state.config.enabled {
        // 战术目镜总开关关闭时，若 AR 3D 路面导航箭头或实时 CCTV 监控画面激活，则以轻量通道仅绘制 AR / CCTV 图层
        if crate::v5_features::needs_lightweight_overlay() {
            let now = Instant::now();
            return Some(SnapshotBundle {
                config: state.config,
                prev: None,
                curr: (now, Box::new(RawSnapshot::default())),
                native_dt_sec: 1.0 / 60.0,
            });
        }
        return None;
    }
    let (at, snap) = state.snapshot.as_ref()?;
    if Instant::now().saturating_duration_since(*at) > SNAPSHOT_GRACE || snap.valid == 0 {
        return None;
    }
    Some(SnapshotBundle {
        config: state.config,
        prev: state.prev_snapshot.clone(),
        curr: (*at, snap.clone()),
        native_dt_sec: state.native_dt_sec,
    })
}

#[cfg(test)]
pub(crate) fn demo_snapshot_for_visual_test() -> RawSnapshot {
    let mut snap = RawSnapshot {
        player_veh_model_hash: u64::from(joaat_lower("banshee")),
        valid: 1,
        player_in_vehicle: 1,
        wanted_level: 2,
        capabilities: 0xFF,
        world_hour: 15,
        world_minute: 42,
        player_veh_hp_pct: 98,
        ray_blocked: 0,
        cam_yaw_deg: 88.0,
        cam_pitch_deg: -4.0,
        player_x: 1418.0,
        player_y: -804.0,
        player_z: 14.2,
        weather_hash: joaat_lower("clear"),
        jurisdiction_hash: 0x3A18_94C2,
        ray_visible_handle: 0x00060A14,
        ray_esp_handle: 0,
        player_veh_speed: 38.5,
        player_veh_pitch_deg: 1.03,
        count: 7,
        total_scanned: 16,
        ..Default::default()
    };
    copy_cstr(&mut snap.player_veh_name, "女妖");
    copy_cstr(&mut snap.player_veh_make, "冒险家");

    // 0: 敌对黑蛾贩毒集团（涉案 NPC · 3D 射线直击）
    let mut t0 = RawTarget {
        model_hash: 0x99AAB817C549B47E,
        handle: 0x00060A14,
        kind: KIND_HOSTILE,
        flags: FLAG_ON_SCREEN | FLAG_ARMED | FLAG_IN_COMBAT | FLAG_TARGETING_PLAYER | FLAG_CONE_VALID,
        hp_pct: 92,
        alert_pct: 94,
        extra_flags: EXTRA_POLICE_SUBJECT,
        rel_to_player: 5,
        heading_deg: 214,
        hp_cur: 184,
        hp_max: 200,
        rel_x: 8.5,
        rel_y: 19.6,
        rel_z: 0.2,
        dist: 21.4,
        fwd_x: -0.45,
        fwd_y: -0.89,
        speed: 2.9,
        screen_x: 0.51,
        screen_y: 0.49,
        screen_top: 0.40,
        screen_bottom: 0.58,
        cone_x: [0.51, 0.46, 0.48, 0.51, 0.54, 0.56],
        cone_y: [0.58, 0.65, 0.66, 0.67, 0.66, 0.65],
        ..Default::default()
    };
    copy_cstr(&mut t0.label_primary, "KZ-59 突击步枪");
    snap.targets[0] = t0;

    // 1: 交战前识别 · 紫色帮派（黑蛾贩毒集团）
    let mut t1 = RawTarget {
        model_hash: 0x99AAB817C549B47E,
        handle: 0x00060D38,
        kind: KIND_GANG,
        flags: FLAG_ON_SCREEN | FLAG_ARMED,
        hp_pct: 100,
        alert_pct: 52,
        extra_flags: EXTRA_POLICE_SUBJECT,
        rel_to_player: 4,
        heading_deg: 146,
        hp_cur: 180,
        hp_max: 180,
        rel_x: -12.0,
        rel_y: 26.5,
        rel_z: 0.0,
        dist: 29.1,
        fwd_x: 0.65,
        fwd_y: -0.76,
        speed: 1.3,
        screen_x: 0.34,
        screen_y: 0.49,
        screen_top: 0.41,
        screen_bottom: 0.57,
        ..Default::default()
    };
    copy_cstr(&mut t1.label_primary, "VF-G1 突击步枪");
    snap.targets[1] = t1;

    // 2: 交战前识别 · 琥珀色私人高级安保
    let mut t2 = RawTarget {
        model_hash: 0x1DB6838691F188B1,
        handle: 0x00060B28,
        kind: KIND_GUARD,
        flags: FLAG_ON_SCREEN | FLAG_ARMED,
        hp_pct: 100,
        alert_pct: 42,
        rel_to_player: 3,
        heading_deg: 108,
        hp_cur: 150,
        hp_max: 150,
        rel_x: -6.5,
        rel_y: 15.5,
        rel_z: 0.0,
        dist: 16.8,
        fwd_x: 0.95,
        fwd_y: -0.31,
        speed: 1.1,
        screen_x: 0.41,
        screen_y: 0.51,
        screen_top: 0.41,
        screen_bottom: 0.61,
        ..Default::default()
    };
    copy_cstr(&mut t2.label_primary, "Klose K17 手枪");
    snap.targets[2] = t2;

    // 3: VCPD 巡警
    let mut t3 = RawTarget {
        model_hash: 0x027E03FE868F7130,
        handle: 0x00060C50,
        kind: KIND_LAW,
        flags: FLAG_ON_SCREEN | FLAG_ARMED,
        hp_pct: 100,
        alert_pct: 28,
        rel_to_player: 2,
        heading_deg: 342,
        hp_cur: 200,
        hp_max: 200,
        rel_x: 16.0,
        rel_y: 26.8,
        rel_z: 0.3,
        dist: 31.2,
        fwd_x: -0.3,
        fwd_y: 0.95,
        speed: 0.0,
        screen_x: 0.67,
        screen_y: 0.49,
        screen_top: 0.42,
        screen_bottom: 0.56,
        ..Default::default()
    };
    copy_cstr(&mut t3.label_primary, "Girardi ES18 制式手枪");
    snap.targets[3] = t3;

    // 4: 原厂真名载具（冒险家 · 女妖）
    let mut t4 = RawTarget {
        model_hash: u64::from(joaat_lower("banshee")),
        handle: 0x000801B2,
        kind: KIND_VEHICLE,
        flags: FLAG_ON_SCREEN,
        hp_pct: 100,
        alert_pct: 0,
        rel_to_player: 255,
        seat_count: 2,
        heading_deg: 88,
        hp_cur: 1000,
        hp_max: 1000,
        rel_x: 11.2,
        rel_y: 16.1,
        rel_z: -0.2,
        dist: 19.6,
        fwd_x: 1.0,
        fwd_y: 0.0,
        speed: 0.0,
        screen_x: 0.62,
        screen_y: 0.44,
        screen_top: 0.39,
        screen_bottom: 0.49,
        ..Default::default()
    };
    copy_cstr(&mut t4.label_primary, "女妖");
    copy_cstr(&mut t4.label_secondary, "冒险家");
    snap.targets[4] = t4;

    // 5: 倒地/尸体目标
    snap.targets[5] = RawTarget {
        model_hash: 0x99AAB817C549B47E,
        handle: 0x00060190,
        kind: KIND_CORPSE,
        flags: FLAG_ON_SCREEN,
        hp_pct: 0,
        alert_pct: 0,
        extra_flags: EXTRA_CORPSE,
        heading_deg: 61,
        hp_cur: 0,
        hp_max: 150,
        rel_x: 2.2,
        rel_y: 27.6,
        rel_z: -0.8,
        dist: 27.8,
        screen_x: 0.46,
        screen_y: 0.56,
        screen_top: 0.54,
        screen_bottom: 0.58,
        ..Default::default()
    };

    // 6: 区域平民
    snap.targets[6] = RawTarget {
        model_hash: 0x02B0B23DA28F4F6B,
        handle: 0x00060410,
        kind: KIND_CIVILIAN,
        flags: FLAG_ON_SCREEN,
        hp_pct: 100,
        alert_pct: 0,
        rel_to_player: 2,
        heading_deg: 94,
        hp_cur: 100,
        hp_max: 100,
        rel_x: -6.0,
        rel_y: 13.2,
        rel_z: 0.0,
        dist: 14.5,
        screen_x: 0.30,
        screen_y: 0.50,
        screen_top: 0.42,
        screen_bottom: 0.58,
        ..Default::default()
    };
    snap
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe extern "C" {
        fn mandy_esp_v1_test() -> i32;
    }

    #[test]
    fn cpp_esp_math_and_classification_pass() {
        // SAFETY: 纯数学、相机弧度前向、特殊势力哈希二分与分类单元测试。
        assert_eq!(unsafe { mandy_esp_v1_test() }, 0);
        // SAFETY: 黑墙前向锥域、指令队列上限与定时任务表边界单元测试。
        assert_eq!(unsafe { mandy_esp_cyberware_test() }, 0);
    }

    #[test]
    fn smart_aim_delta_matches_game_camera_radian_conventions() {
        let cam = [0.0, 0.0, 1.5];
        // 相机朝正北 (yaw=0, pitch=0)，目标偏右(+X 1m)偏上(+Z 0.5m) 10m 处 -> 顺时针右转 (dh < 0), 抬枪 (dp > 0)
        let (dh, dp, err) = compute_smart_aim_step(cam, 0.0, 0.0, [1.0, 10.0, 2.0], 0.3, 0.5).unwrap();
        assert!(dh < 0.0 && dp > 0.0 && err < 0.15, "dh={dh} dp={dp} err={err}");
        // 目标偏左(-X 1m)偏下(-Z 0.5m) -> 逆时针左转 (dh > 0), 压枪 (dp < 0)
        let (dh2, dp2, _) = compute_smart_aim_step(cam, 0.0, 0.0, [-1.0, 10.0, 1.0], 0.3, 0.5).unwrap();
        assert!(dh2 > 0.0 && dp2 < 0.0, "dh2={dh2} dp2={dp2}");
        // 超出 FOV 锥角 -> 返回 None
        assert!(compute_smart_aim_step(cam, 0.0, 0.0, [8.0, 10.0, 1.5], 0.17, 0.5).is_none());
        // 跨 ±PI 边界 (相机朝南 ~+PI，目标略偏东 -> 最短角路径不绕圈)
        let (dh3, _, _) = compute_smart_aim_step(cam, 3.10, 0.0, [0.5, -10.0, 1.5], 0.3, 0.5).unwrap();
        assert!(dh3.abs() < 0.14 && dh3 > 0.0, "wrap across +-pi: dh3={dh3}");
    }

    #[test]
    fn vehicle_catalog_and_localized_game_name_resolve_cleanly() {
        let cat = vehicle_catalog();
        let banshee = cat.lookup(u64::from(joaat_lower("banshee")), "").expect("banshee by hash");
        assert_eq!(banshee.code, "BANSHEE");
        assert!(banshee.zh_name.contains("女妖"));

        // 即使未知 64 位 GTA VI 哈希，只要有原厂本地化车名，既能直接展示原厂车名也能按名字反查目录参数
        let (title, spec) = format_vehicle_display_name(0xDEAD_BEEF_1234_5678, b"Banshee\0", b"Bravado\0", true);
        assert_eq!(title, "Bravado · Banshee");
        assert_eq!(spec.unwrap().code, "BANSHEE");

        // 全新未入库车型依然完整展示原厂本地化品牌与车名
        let (new_title, new_spec) = format_vehicle_display_name(
            0xCAFE_BABE_0000_0001,
            "雷奥尼达新超跑\0".as_bytes(),
            "佩嘉西\0".as_bytes(),
            false,
        );
        assert_eq!(new_title, "佩嘉西 · 雷奥尼达新超跑");
        assert!(new_spec.is_none());
    }

    #[test]
    fn raycast_model_precision_rejects_wall_blocked_non_esp_and_allows_esp_marked() {
        let mut snap = RawSnapshot {
            valid: 1,
            capabilities: CAP_RAYCAST,
            ray_blocked: 1,
            ray_visible_handle: 0,
            ray_esp_handle: 777,
            count: 1,
            ..Default::default()
        };
        snap.targets[0] = RawTarget {
            handle: 777,
            kind: KIND_GANG,
            flags: FLAG_ON_SCREEN | FLAG_ARMED,
            dist: 26.5,
            screen_x: 0.50,
            screen_y: 0.50,
            screen_top: 0.42,
            screen_bottom: 0.58,
            ..Default::default()
        };
        let mut sel = AutoFocusSelector::default();

        // 关闭 NPC ESP 线框时：墙后未标记帮派分子严禁穿墙触发目标分析！
        let cfg_no_esp = EspConfig {
            enabled: true,
            npc_esp_mode: ESP_FILTER_OFF,
            snap_tier: 0,
            ..Default::default()
        };
        assert_eq!(sel.select(&snap, 16.0 / 9.0, cfg_no_esp, false, false), None);

        // 开启 NPC ESP 仅威胁线框后：该帮派分子已被 ESP 标记，允许穿透射线分析！
        let cfg_esp_threats = EspConfig {
            npc_esp_mode: ESP_FILTER_THREATS,
            ..cfg_no_esp
        };
        assert_eq!(sel.select(&snap, 16.0 / 9.0, cfg_esp_threats, false, false), Some(0));

        // 即使开启 10% 宽幅辅助，只要墙体遮挡且目标未被 ESP 标记，依然严禁穿墙触发！
        let cfg_wide_no_esp = EspConfig {
            npc_esp_mode: ESP_FILTER_OFF,
            snap_tier: 3,
            ..cfg_no_esp
        };
        assert_eq!(sel.select(&snap, 16.0 / 9.0, cfg_wide_no_esp, false, false), None);
    }

    #[test]
    fn raycast_3d_precision_avoids_bounding_box_corner_false_trigger() {
        // 准星落在角色矩形框空角上，可见射线未命中模型（ray_visible_handle == 0, ray_blocked == 0）
        let mut snap = RawSnapshot {
            valid: 1,
            capabilities: CAP_RAYCAST,
            ray_blocked: 0,
            ray_visible_handle: 0,
            ray_esp_handle: 0,
            count: 1,
            ..Default::default()
        };
        snap.targets[0] = RawTarget {
            handle: 303,
            kind: KIND_CIVILIAN,
            flags: FLAG_ON_SCREEN,
            dist: 12.0,
            screen_x: 0.52,
            screen_y: 0.50,
            screen_top: 0.35,
            screen_bottom: 0.65,
            ..Default::default()
        };
        let mut sel = AutoFocusSelector::default();
        // 默认 0 档（模型精准 3D 射线）：绝不因矩形框空角误触弹卡！
        let cfg_precise = EspConfig { enabled: true, snap_tier: 0, ..Default::default() };
        assert_eq!(sel.select(&snap, 16.0 / 9.0, cfg_precise, false, false), None);

        // 物理射线真正命中该 3D 模型后立即锁定！
        snap.ray_visible_handle = 303;
        assert_eq!(sel.select(&snap, 16.0 / 9.0, cfg_precise, false, false), Some(0));
    }

    #[test]
    fn target_scan_locks_normal_and_sniper_targets_even_when_all_esp_wireframes_off() {
        let mut snap = RawSnapshot {
            valid: 1,
            capabilities: CAP_RAYCAST,
            ray_blocked: 0,
            ray_visible_handle: 501,
            count: 2,
            ..Default::default()
        };
        snap.targets[0] = RawTarget {
            handle: 501,
            kind: KIND_CIVILIAN,
            flags: FLAG_ON_SCREEN,
            extra_flags: EXTRA_ACTIVE_ONLY,
            dist: 14.5,
            screen_x: 0.50,
            screen_y: 0.50,
            screen_top: 0.42,
            screen_bottom: 0.58,
            ..Default::default()
        };
        snap.targets[1] = RawTarget {
            handle: 909,
            kind: KIND_HOSTILE,
            flags: FLAG_ON_SCREEN | FLAG_ARMED,
            extra_flags: EXTRA_ACTIVE_ONLY,
            dist: 520.0,
            screen_x: 0.50,
            screen_y: 0.50,
            screen_top: 0.48,
            screen_bottom: 0.52,
            ..Default::default()
        };
        let mut sel = AutoFocusSelector::default();
        let cfg = EspConfig {
            enabled: true,
            npc_esp_mode: ESP_FILTER_OFF,
            veh_esp_mode: ESP_FILTER_OFF,
            snap_tier: 0,
            ..Default::default()
        };
        // 普通距离可见 3D 射线命中
        assert_eq!(sel.select(&snap, 32.0 / 9.0, cfg, false, false), Some(0));
        // 超出 450m 物理射线极限的 520m 无遮挡狙击目标依然可精准锁定
        snap.ray_visible_handle = 0;
        assert_eq!(sel.select(&snap, 32.0 / 9.0, cfg, false, false), Some(1));

        // 切换到「关闭」模式后不再锁定
        let scan_off = EspConfig {
            npc_esp_mode: ESP_FILTER_ALL,
            scan_mode: SCAN_MODE_OFF,
            ..cfg
        };
        assert_eq!(sel.select(&snap, 32.0 / 9.0, scan_off, false, false), None);
        assert_eq!(sel.select(&snap, 32.0 / 9.0, scan_off, false, true), None);

        // 切换到「主动扫描」模式：常态下完全静默，按热键激活后立即合并展开全距离信息卡与黑客（无视 ESP 线框关闭与载具驻留关闭）
        let active_mode = EspConfig {
            npc_esp_mode: ESP_FILTER_OFF,
            veh_esp_mode: ESP_FILTER_OFF,
            veh_dwell_tier: VEH_SCAN_OFF,
            scan_mode: SCAN_MODE_ACTIVE,
            cyberdeck_enabled: true,
            layers: DEFAULT_LAYERS & !LAYER_TARGET_SCAN,
            ..cfg
        };
        snap.ray_visible_handle = 501;
        assert_eq!(sel.select(&snap, 32.0 / 9.0, active_mode, false, false), None);
        assert_eq!(sel.select(&snap, 32.0 / 9.0, active_mode, false, true), Some(0));
        assert_ne!(active_mode.scan_flags(false, true) & (1 << 6), 0);
        assert_ne!(active_mode.scan_flags(false, true) & (1 << 7), 0);
        assert_eq!(active_mode.scan_flags(false, false) & (1 << 6), 0);
        assert!(active_mode.quickhacks_active(true));
        assert!(!active_mode.quickhacks_active(false));

        // 赛博接入仓关闭时：信息卡逻辑完全不变，但黑客选项单关闭
        let deck_off = EspConfig { cyberdeck_enabled: false, ..active_mode };
        assert!(deck_off.target_scan_active(true));
        assert!(!deck_off.quickhacks_active(true));

        // 远距 160m（物理胶囊已卸载，但无遮挡模型在准星上）仍触发义眼扫描；墙后已启 ESP 框上也触发义眼扫描
        let mut far_snap = RawSnapshot {
            valid: 1,
            capabilities: CAP_RAYCAST,
            ray_blocked: 0,
            ray_visible_handle: 0,
            count: 1,
            ..Default::default()
        };
        far_snap.targets[0] = RawTarget {
            handle: 888,
            kind: KIND_GANG,
            flags: FLAG_ON_SCREEN,
            extra_flags: EXTRA_ACTIVE_ONLY,
            dist: 165.0,
            screen_x: 0.50,
            screen_y: 0.50,
            screen_top: 0.47,
            screen_bottom: 0.53,
            ..Default::default()
        };
        assert_eq!(sel.select(&far_snap, 32.0 / 9.0, cfg, false, false), Some(0));
        far_snap.ray_blocked = 1;
        far_snap.targets[0].extra_flags = 0; // 被动 ESP 标出
        let esp_on_cfg = EspConfig { npc_esp_mode: ESP_FILTER_THREATS, ..cfg };
        assert_eq!(sel.select(&far_snap, 32.0 / 9.0, esp_on_cfg, false, false), Some(0));
        assert_eq!(sel.select(&far_snap, 32.0 / 9.0, cfg, false, false), None); // ESP 关闭时墙后绝不穿墙
    }

    #[test]
    fn active_scanner_edge_reconciliation_never_blocks_open_and_closes_on_sprint_interrupt() {
        let t0 = Instant::now();
        let mut rt = ArsenalRuntime::new();

        // 1. 按热键打开主动扫描，且原生专注随即激活 -> 标记本次会话已联动专注
        rt.scanner_open = true;
        reconcile_scanner_with_native_focus(&mut rt, true, Some(true), t0);
        assert!(rt.scanner_open && rt.focus_native_active && rt.focus_linked_this_open);

        // 2. 冲刺跑打断原生专注 (true -> false) -> 1 帧内自动同步收起，杜绝反相悬空！
        reconcile_scanner_with_native_focus(&mut rt, true, Some(false), t0 + Duration::from_millis(120));
        assert!(!rt.scanner_open && !rt.focus_native_active && !rt.focus_linked_this_open);

        // 3. 在驾车/室内等原生专注不可用场景下，按热键打开主动扫描，native_focus 一直为 false -> 扫描保持稳定开启！
        rt.scanner_open = true;
        rt.focus_linked_this_open = false;
        reconcile_scanner_with_native_focus(&mut rt, true, Some(false), t0 + Duration::from_millis(300));
        reconcile_scanner_with_native_focus(&mut rt, true, Some(false), t0 + Duration::from_millis(900));
        assert!(rt.scanner_open);

        // 4. 切换为关闭/被动扫描模式时，强制关闭主动扫描覆盖层
        reconcile_scanner_with_native_focus(&mut rt, false, Some(true), t0 + Duration::from_millis(1000));
        assert!(!rt.scanner_open && rt.focus_native_active);

        // 5. 任意自定义热键立即触发原生专注直调；Caps Lock 同键保留 110ms 防抢跑对账兜底
        assert_eq!(plan_focus_sync_at(t0, false), t0);
        assert_eq!(plan_focus_sync_at(t0, true), t0 + Duration::from_millis(110));
    }

    #[test]
    fn smart_aim_requires_rmb_tracks_fast_targets_and_unlocks_on_player_mouse_flick() {
        let t0 = Instant::now();
        let mut tracker = SmartAimTracker::new();
        let cfg = EspConfig {
            enabled: true,
            scan_mode: SCAN_MODE_OFF, // 彻底独立于义眼扫描！
            aimbot_mode: AIM_HEAD,
            aimbot_smooth: AIM_SMOOTH_TACTICAL,
            aimbot_fov: AIM_FOV_STD,
            aimbot_filter: AIM_FILTER_THREATS,
            ..Default::default()
        };
        let mut snap = RawSnapshot {
            valid: 1,
            cam_x: 0.0,
            cam_y: 0.0,
            cam_z: 1.5,
            cam_yaw_rad: 0.0,
            cam_pitch_rad: 0.0,
            player_aiming_firearm: 1,
            count: 2,
            ..Default::default()
        };
        snap.targets[0] = RawTarget {
            handle: 0xAA01,
            kind: KIND_HOSTILE,
            flags: FLAG_ON_SCREEN | FLAG_ARMED,
            bone_flags: BONE_HEAD_VALID,
            dist: 15.0,
            head_x: 0.4,
            head_y: 15.0,
            head_z: 1.7,
            head_sx: 0.51,
            head_sy: 0.49,
            ..Default::default()
        };
        snap.targets[1] = RawTarget {
            handle: 0xBB02,
            kind: KIND_HOSTILE,
            flags: FLAG_ON_SCREEN | FLAG_ARMED,
            bone_flags: BONE_HEAD_VALID,
            dist: 16.0,
            head_x: -1.4,
            head_y: 16.0,
            head_z: 1.7,
            head_sx: 0.45,
            head_sy: 0.49,
            ..Default::default()
        };

        // 1. 未按住鼠标右键 -> 即使游戏报 aiming=1 也绝不激活自动瞄准！
        assert!(tracker.step(&snap, cfg, false, Some((1000, 1000)), t0).is_none());

        // 2. 按住右键进入瞄准 -> 锁定目标 0xAA01（即便 scan_mode == OFF）
        let s1 = tracker.step(&snap, cfg, true, Some((1000, 1000)), t0 + Duration::from_millis(16));
        assert!(s1.is_some());
        assert_eq!(tracker.locked_handle, 0xAA01);

        // 3. 目标自身高速横移（1.0m 瞬移），但玩家物理鼠标未移动 (raw_dx=0, raw_dy=0) -> 绝不解锁，持续平顺跟踪！
        snap.targets[0].head_x = 1.1;
        let s2 = tracker.step(&snap, cfg, true, Some((1000, 1000)), t0 + Duration::from_millis(32));
        assert!(s2.is_some());
        assert_eq!(tracker.locked_handle, 0xAA01);

        // 4. 玩家大幅向左甩动鼠标 (+110 raw counts) -> 立即破锁，本帧不拉镜头，且对原目标进入 750ms 破锁冷却！
        let s3 = tracker.step(&snap, cfg, true, Some((890, 1000)), t0 + Duration::from_millis(48));
        assert!(s3.is_none());
        assert_eq!(tracker.locked_handle, 0);
        assert_eq!(tracker.break_handle, 0xAA01);

        // 5. 甩枪过渡期 (160ms 内) 不锁定任何目标；超过 160ms 但仍在 750ms 冷却内：忽略原目标 0xAA01，转锁新目标 0xBB02！
        assert!(tracker.step(&snap, cfg, true, Some((890, 1000)), t0 + Duration::from_millis(120)).is_none());
        let s4 = tracker.step(&snap, cfg, true, Some((890, 1000)), t0 + Duration::from_millis(260));
        assert!(s4.is_some());
        assert_eq!(tracker.locked_handle, 0xBB02);

        // 6. 松开右键立刻解除锁定并重置破锁冷却；重新按住右键后可马上重新锁定原目标 0xAA01！
        assert!(tracker.step(&snap, cfg, false, Some((890, 1000)), t0 + Duration::from_millis(280)).is_none());
        assert_eq!(tracker.break_handle, 0);
        snap.targets[0].head_x = 0.2;
        let s5 = tracker.step(&snap, cfg, true, Some((890, 1000)), t0 + Duration::from_millis(300));
        assert!(s5.is_some());
        assert_eq!(tracker.locked_handle, 0xAA01);
    }

    #[test]
    fn gang_and_vehicle_dossier_display_concrete_faction_weapon_and_localized_car_name() {
        let mut snap = demo_snapshot_for_visual_test();
        let mut sel = AutoFocusSelector::default();
        let cfg = EspConfig { enabled: true, ..Default::default() };
        let vp = Viewport { width: 5120, height: 1440, ..Default::default() };

        // 锁定帮派目标 1 (B-xx 黑蛾贩毒集团)
        snap.ray_visible_handle = snap.targets[1].handle;
        let f_gang = build_render_frame(&snap, cfg, &mut sel, vp, 0.5);
        assert_eq!(f_gang.gang_count, 1);
        assert_eq!(f_gang.focus.kind, KIND_GANG);
        assert!(cstr_to_str(&f_gang.focus.cell_values[0]).contains("黑蛾贩毒集团"));
        assert!(cstr_to_str(&f_gang.focus.cell_values[1]).contains("VF-G1"));

        // 锁定载具目标 4 (冒险家 · 女妖)
        snap.ray_visible_handle = snap.targets[4].handle;
        let f_veh = build_render_frame(&snap, cfg, &mut sel, vp, 0.5);
        assert_eq!(f_veh.focus.kind, KIND_VEHICLE);
        assert_eq!(cstr_to_str(&f_veh.focus.title), "冒险家 · 女妖");
        assert!(cstr_to_str(&f_veh.cockpit.veh_title).contains("女妖"));
    }

    #[test]
    fn vehicle_dwell_intent_holds_card_and_advances_scan_animation() {
        let mut snap = RawSnapshot {
            valid: 1,
            capabilities: CAP_RAYCAST,
            ray_visible_handle: 0x801B2,
            count: 1,
            ..Default::default()
        };
        let mut vt = RawTarget {
            model_hash: u64::from(joaat_lower("banshee")),
            handle: 0x801B2,
            kind: KIND_VEHICLE,
            flags: FLAG_ON_SCREEN,
            extra_flags: EXTRA_ACTIVE_ONLY,
            seat_count: 2,
            dist: 18.0,
            screen_x: 0.50,
            screen_y: 0.50,
            screen_top: 0.45,
            screen_bottom: 0.55,
            ..Default::default()
        };
        copy_cstr(&mut vt.label_primary, "女妖");
        copy_cstr(&mut vt.label_secondary, "冒险家");
        snap.targets[0] = vt;

        let cfg = EspConfig {
            enabled: true,
            veh_esp_mode: ESP_FILTER_OFF,
            veh_dwell_tier: VEH_SCAN_DWELL,
            ..Default::default()
        };
        let t0 = Instant::now();
        let bundle = SnapshotBundle {
            config: cfg,
            prev: None,
            curr: (t0, Box::new(snap)),
            native_dt_sec: 1.0 / 60.0,
        };
        let mut tracker = EspMotionTracker::default();
        let vp = Viewport { width: 1920, height: 1080, ..Default::default() };

        let f1 = tracker.step_frame(&bundle, t0, false, vp, 0.0);
        assert_eq!(f1.veh_dwell_charging, 1);
        assert_eq!(f1.has_focus, 0);

        let mut last = f1;
        for step in 1..=25 {
            last = tracker.step_frame(&bundle, t0 + Duration::from_millis(step * 20), false, vp, step as f32 * 0.02);
        }
        assert_eq!(last.veh_dwell_charging, 0);
        assert_eq!(last.has_focus, 1);
        assert_eq!(cstr_to_str(&last.focus.title), "冒险家 · 女妖");
    }

    #[test]
    fn police_wing_distinguishes_player_and_npc_subjects() {
        let snap = demo_snapshot_for_visual_test();
        let mut sel = AutoFocusSelector::default();
        let cfg = EspConfig { enabled: true, ..Default::default() };
        let frame = build_render_frame(
            &snap,
            cfg,
            &mut sel,
            Viewport { width: 5120, height: 1440, ..Default::default() },
            0.5,
        );
        assert_eq!(frame.police.live, 1);
        assert_eq!(frame.police.subject_count, 3); // 玩家 + H-xx + B-xx
        assert_eq!(frame.police.subjects[0].subject_type, 1);
        assert_eq!(frame.police.subjects[1].subject_type, 2);
    }

    #[test]
    fn active_scan_rmb_aim_and_handsfree_parry_and_offline_aimbot() {
        let t0 = Instant::now();
        // 1. 主动扫描模式下：未按热键且未按右键时不显示；按住右键瞄准即同步开启信息卡与黑客菜单
        let active_cfg = EspConfig {
            enabled: true,
            scan_mode: SCAN_MODE_ACTIVE,
            cyberdeck_enabled: true,
            parry_mode: PARRY_COUNTER,
            aimbot_mode: AIM_HEAD, // 即便传入非零，scan_flags 也绝不开骨骼位
            ..Default::default()
        };
        assert!(!active_cfg.target_scan_active(false));
        assert!(!active_cfg.quickhacks_active(false));
        assert!(active_cfg.target_scan_active(true));
        assert!(active_cfg.quickhacks_active(true));
        assert_eq!(active_cfg.scan_flags(false, false) & (1 << 9), 0, "smart-aim bone scan must stay offline");
        assert_ne!(active_cfg.scan_flags(false, false) & (1 << 10), 0, "auto-parry scan flag must stay active");

        // 2. 空手接白刃免按空格：检测近战威胁立即触发组合脉冲，175ms 周期稳态不跳状态
        let mut rt = ArsenalRuntime::new();
        let melee_snap = RawSnapshot {
            valid: 1,
            player_in_vehicle: 0,
            player_aiming_firearm: 0,
            melee_threat_active: 1,
            melee_threat_dist: 2.1,
            melee_threat_angle: -0.25,
            ..Default::default()
        };
        let a1 = step_reflex_parry_runtime(&mut rt, &melee_snap, active_cfg, t0);
        assert!(a1.fire_dodge_combo, "first frame must fire MELEE_BLOCK + MELEE_COUNTER + A combo");
        assert_eq!(rt.parry_state, 2);
        assert!(rt.parry_hold_until.is_some());

        // 80ms 内不应重复发脉冲，但状态保持稳态 2 不降级
        let a2 = step_reflex_parry_runtime(&mut rt, &melee_snap, active_cfg, t0 + Duration::from_millis(80));
        assert!(!a2.fire_dodge_combo);
        assert_eq!(rt.parry_state, 2);

        // 180ms 后触发下一轮上升沿组合脉冲；215ms 触发自动反击但不破坏稳态 parry_state=2
        let a3 = step_reflex_parry_runtime(&mut rt, &melee_snap, active_cfg, t0 + Duration::from_millis(180));
        assert!(a3.fire_dodge_combo);
        let a4 = step_reflex_parry_runtime(&mut rt, &melee_snap, active_cfg, t0 + Duration::from_millis(215));
        assert!(a4.fire_riposte);
        assert_eq!(rt.parry_state, 2, "riposte must never jump HUD state/text");

        // 驾车或持枪瞄准时不误触发近战闪避
        let veh_snap = RawSnapshot { player_in_vehicle: 1, ..melee_snap.clone() };
        assert!(!step_reflex_parry_runtime(&mut rt, &veh_snap, active_cfg, t0 + Duration::from_millis(500)).fire_dodge_combo);
        let gun_snap = RawSnapshot { player_aiming_firearm: 1, ..melee_snap };
        assert!(!step_reflex_parry_runtime(&mut rt, &gun_snap, active_cfg, t0 + Duration::from_millis(700)).fire_dodge_combo);
    }

    #[test]
    fn safe_frame_rect_handles_32_9_and_16_9() {
        let (l32, w32) = safe_frame_rect(5120, 1440);
        assert!((w32 - 2560.0).abs() < 1.0 && (l32 - 1280.0).abs() < 1.0);
        let (l16, w16) = safe_frame_rect(1920, 1080);
        assert_eq!(l16, 0.0);
        assert_eq!(w16, 1920.0);
    }
}
