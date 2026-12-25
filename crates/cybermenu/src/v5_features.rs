//! CyberMenu v5.0 全阶段（Phase 1–4）原生桥接层：
//! - Phase 1：声呐脉冲战利品/收集品 3D 高亮、赛博接入仓城市设施黑客（CCTV 实时接管/ATM/警报/虹吸）、
//!   AR 3D 路面发光导航箭头与 x3GPS 智能逆行寻路、自由世界探索四件套（开门/室内奔跑/酒店快传/和平持枪）。
//! - Phase 2：拆追踪器与自动剥离、12 车位安全屋改装件持久化（`cybermenu-garage.json`）、
//!   左手真 3D 双持、车内全武器车窗射击、精准零散布射击。
//! - Phase 3：马克思佩恩飞扑慢镜射击、人肉盾牌（挟持/推扔/敲晕/处决）、原生趴地匍匐、
//!   TLOU2 八向侧步移动、高空 Euphoria 坠落、4 档主动假摔。
//! - Phase 4：200m 磁力抓钩（飞荡翻檐/车顶冲浪/双锚弹弓）与超人/终结者神明模式（音障飞行/举甩载具/4 档热视线）。
#![allow(dead_code)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::v5_garage::{
    self, GarageStore, V5GarageVehicleRecord, V5Phase2StatusOut, FLAG_AUTO_STRIP_TRACKER,
    FLAG_DRIVEBY_ANY, FLAG_DUAL_WIELD, FLAG_PERFECT_AIM, GARAGE_MAX_SLOTS,
};

/// 供 `v5_phase1_gps_loot.hpp` 调用的无栈破坏跳板：
/// 补回 `CAM_SCRIPT_CREATE` (`0x05A734C0`) 前 15 字节的栈帧序言并跳过全局门控直入 `+0x0F` 主体。
#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn cyber_cam_create_entry(
    _director: usize,
    _metadata_hash: u32,
    _body_addr: usize,
) -> i32 {
    std::arch::naked_asm!(
        "push rsi",
        "push rdi",
        "sub rsp, 0x28",
        "jmp r8",
    )
}

pub(crate) const MAX_AR_CHEVRONS: usize = 12;
pub(crate) const MAX_LOOT_BEACONS: usize = 24;

pub(crate) const CITY_FILTER_NAMES: [&str; 3] = [
    "全部设施",
    "仅监控与警报",
    "仅 ATM 与虹吸",
];

pub(crate) const SONAR_LOOT_NAMES: [&str; 4] = [
    "全部战利品",
    "仅收集品与珠宝",
    "仅武器与弹药",
    "关闭",
];

pub(crate) const DIVE_STYLE_NAMES: [(&str, &str); 2] = [
    ("四向飞扑", "4-Way Dive"),
    ("360° 战术翻滚", "360° Tactical Roll"),
];

pub(crate) const DIVE_SLOMO_NAMES: [(&str, &str); 3] = [
    ("关闭", "Off"),
    ("0.50× 轻微缓速", "0.50x Mild"),
    ("0.35× 电影慢镜", "0.35x Cinematic"),
];

pub(crate) const RAGDOLL_DEMAND_NAMES: [(&str, &str); 5] = [
    ("关闭", "Off"),
    ("经典空中扑街", "Classic Flop"),
    ("海豚鱼跃飞扑", "Dolphin Dive"),
    ("踩香蕉滑倒", "Banana Slip"),
    ("Euphoria 踉跄", "Euphoria Stumble"),
];

pub(crate) const HEAT_VISION_NAMES: [(&str, &str); 4] = [
    ("灼烧点燃", "Burn"),
    ("激光切割", "Cut"),
    ("高能爆破", "Blast"),
    ("自动锁头", "Headlock"),
];

pub(crate) const CMD_CCTV_HIJACK: u32 = 30;
pub(crate) const CMD_CCTV_JAM: u32 = 31;
pub(crate) const CMD_CCTV_WIDE_JAM: u32 = 32;
pub(crate) const CMD_ATM_PAYOUT: u32 = 33;
pub(crate) const CMD_ATM_OVERLOAD: u32 = 34;
pub(crate) const CMD_ALARM_DISARM: u32 = 35;
pub(crate) const CMD_ALARM_DECOY: u32 = 36;
pub(crate) const CMD_PED_SIPHON: u32 = 37;

pub(crate) const P3_ACT_DIVE: u32 = 1 << 0;
pub(crate) const P3_ACT_HOSTAGE_GRAB: u32 = 1 << 1;
pub(crate) const P3_ACT_HOSTAGE_THROW: u32 = 1 << 2;
pub(crate) const P3_ACT_HOSTAGE_KO: u32 = 1 << 3;
pub(crate) const P3_ACT_HOSTAGE_EXEC: u32 = 1 << 4;
pub(crate) const P3_ACT_RAGDOLL: u32 = 1 << 5;
pub(crate) const P3_ACT_TOGGLE_DIR_MOVE: u32 = 1 << 6;

pub(crate) const P4_ACT_GRAPPLE_ZIP: u32 = 1 << 0;
pub(crate) const P4_ACT_GRAPPLE_DUAL: u32 = 1 << 1;
pub(crate) const P4_ACT_GRAPPLE_RELEASE: u32 = 1 << 2;
pub(crate) const P4_ACT_SUPER_FLIGHT: u32 = 1 << 3;
pub(crate) const P4_ACT_SUPER_GRAB_THROW: u32 = 1 << 4;
pub(crate) const P4_ACT_SUPER_RIP_DRIVER: u32 = 1 << 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum V5Op {
    // Phase 1
    CityHack,
    CityFilter,
    SonarLoot,
    ArGps,
    X3Gps,
    OpenAllDoors,
    SprintIndoors,
    HotelElevatorSkip,
    OpenCarry,
    // Phase 2
    VehStripTracker,
    VehAutoStrip,
    PersistentCarSave,
    PersistentCarSelect,
    PersistentSetSlot,
    PersistentCarRemove,
    DualWield,
    DrivebyAny,
    PerfectAim,
    // Phase 3
    DiveShoot,
    DiveStyle,
    DiveSlomo,
    DiveTrigger,
    HostageShield,
    HostageTrigger,
    ProneRestored,
    DirMovement,
    EuphoriaHighfall,
    RagdollDemand,
    RagdollTrigger,
    // Phase 4
    CyberGrapple,
    GrappleFireZip,
    GrappleFireDual,
    CyberSuperman,
    SupermanFlight,
    SupermanGrabThrow,
    CyberHeatVision,
    SupermanHeatFire,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct ArChevron {
    pub left_x: f32,
    pub left_y: f32,
    pub tip_x: f32,
    pub tip_y: f32,
    pub right_x: f32,
    pub right_y: f32,
    pub tail_x: f32,
    pub tail_y: f32,
    pub dist: f32,
    pub alpha: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct LootBeacon {
    pub sx: f32,
    pub sy: f32,
    pub dist: f32,
    pub category: u8,
    pub on_screen: u8,
    pub pad: [u8; 2],
    pub handle: u32,
    pub name: [u8; 40],
}

impl Default for LootBeacon {
    fn default() -> Self {
        Self {
            sx: 0.0,
            sy: 0.0,
            dist: 0.0,
            category: 0,
            on_screen: 0,
            pad: [0; 2],
            handle: 0,
            name: [0; 40],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct V5HudSnapshot {
    pub ar_active: u8,
    pub ar_is_mission: u8,
    pub ar_chevron_count: u8,
    pub ar_turn_dir: u8,
    pub ar_turn_sx: f32,
    pub ar_turn_sy: f32,
    pub ar_turn_dist: f32,
    pub ar_route_remaining_m: f32,
    pub chevrons: [ArChevron; MAX_AR_CHEVRONS],
    pub loot_count: u32,
    pub loot_total_nearby: u32,
    pub loot: [LootBeacon; MAX_LOOT_BEACONS],
    pub cctv_active: u8,
    pub jam_active: u8,
    pub x3gps_active: u8,
    pub pad_c: u8,
    pub cctv_fov: f32,
    pub cctv_yaw_deg: f32,
    pub cctv_pitch_deg: f32,
    pub jam_remaining_sec: f32,
    pub cctv_tag: [u8; 32],
}

impl Default for V5HudSnapshot {
    fn default() -> Self {
        Self {
            ar_active: 0,
            ar_is_mission: 0,
            ar_chevron_count: 0,
            ar_turn_dir: 0,
            ar_turn_sx: 0.0,
            ar_turn_sy: 0.0,
            ar_turn_dist: 0.0,
            ar_route_remaining_m: 0.0,
            chevrons: [ArChevron::default(); MAX_AR_CHEVRONS],
            loot_count: 0,
            loot_total_nearby: 0,
            loot: [LootBeacon::default(); MAX_LOOT_BEACONS],
            cctv_active: 0,
            jam_active: 0,
            x3gps_active: 0,
            pad_c: 0,
            cctv_fov: 55.0,
            cctv_yaw_deg: 0.0,
            cctv_pitch_deg: 0.0,
            jam_remaining_sec: 0.0,
            cctv_tag: [0; 32],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct WorldStatusOut {
    pub doors_unlocked: u32,
    pub interiors_uncapped: u32,
    pub sprint_lifted: u32,
    pub open_carry_calmed: u32,
    pub open_carry_mode: u8,
    pub last_warp_dir: u8,
    pub open_carry_cd_sec: u16,
    pub last_warp_seq: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct V5Phase3StatusOut {
    pub dive_active: u8,
    pub dive_slomo_active: u8,
    pub hostage_active: u8,
    pub hostage_hesitating_enemies: u8,
    pub prone_active: u8,
    pub dir_move_active: u8,
    pub euphoria_active: u8,
    pub ragdoll_yield_active: u8,
    pub dive_iframe_rem_sec: f32,
    pub dive_timescale: f32,
    pub hostage_handle: u32,
    pub hostage_is_law: u8,
    pub hostage_hp_pct: u8,
    pub last_event_code: u8,
    pub pad0: u8,
    pub event_seq: u32,
    pub hostage_label: [u8; 28],
    pub reserved: [u8; 8],
}

impl Default for V5Phase3StatusOut {
    fn default() -> Self {
        Self {
            dive_active: 0,
            dive_slomo_active: 0,
            hostage_active: 0,
            hostage_hesitating_enemies: 0,
            prone_active: 0,
            dir_move_active: 0,
            euphoria_active: 0,
            ragdoll_yield_active: 0,
            dive_iframe_rem_sec: 0.0,
            dive_timescale: 1.0,
            hostage_handle: 0,
            hostage_is_law: 0,
            hostage_hp_pct: 0,
            last_event_code: 0,
            pad0: 0,
            event_seq: 0,
            hostage_label: [0; 28],
            reserved: [0; 8],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct V5Phase4HudOut {
    pub grapple_enabled: u8,
    pub grapple_state: u8,
    pub grapple_tether_visible: u8,
    pub grapple_dual_visible: u8,
    pub grapple_a_sx: f32,
    pub grapple_a_sy: f32,
    pub grapple_b_sx: f32,
    pub grapple_b_sy: f32,
    pub grapple_dist_m: f32,
    pub grapple_tension_01: f32,
    pub super_enabled: u8,
    pub super_state: u8,
    pub heat_mode: u8,
    pub heat_firing: u8,
    pub super_speed_mph: f32,
    pub super_mach: f32,
    pub heat_eye_l_sx: f32,
    pub heat_eye_l_sy: f32,
    pub heat_eye_r_sx: f32,
    pub heat_eye_r_sy: f32,
    pub heat_hit_sx: f32,
    pub heat_hit_sy: f32,
    pub heat_hit_valid: u8,
    pub sonic_boom_flash: u8,
    pub last_event_code: u8,
    pub pad0: u8,
    pub event_seq: u32,
    pub status_tag: [u8; 40],
    pub reserved: [u8; 16],
}

impl Default for V5Phase4HudOut {
    fn default() -> Self {
        Self {
            grapple_enabled: 0,
            grapple_state: 0,
            grapple_tether_visible: 0,
            grapple_dual_visible: 0,
            grapple_a_sx: 0.0,
            grapple_a_sy: 0.0,
            grapple_b_sx: 0.0,
            grapple_b_sy: 0.0,
            grapple_dist_m: 0.0,
            grapple_tension_01: 0.0,
            super_enabled: 0,
            super_state: 0,
            heat_mode: 0,
            heat_firing: 0,
            super_speed_mph: 0.0,
            super_mach: 0.0,
            heat_eye_l_sx: 0.0,
            heat_eye_l_sy: 0.0,
            heat_eye_r_sx: 0.0,
            heat_eye_r_sy: 0.0,
            heat_hit_sx: 0.0,
            heat_hit_sy: 0.0,
            heat_hit_valid: 0,
            sonic_boom_flash: 0,
            last_event_code: 0,
            pad0: 0,
            event_seq: 0,
            status_tag: [0; 40],
            reserved: [0; 16],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct V5ExtHud {
    pub dual_wield_active: u8,
    pub perfect_aim_active: u8,
    pub dive_active: u8,
    pub hostage_active: u8,
    pub hostage_is_law: u8,
    pub hostage_hp_pct: u8,
    pub hostage_hesitating: u8,
    pub prone_active: u8,
    pub dir_move_active: u8,
    pub euphoria_active: u8,
    pub garage_count: u8,
    pub pad_t: u8,
    pub dive_timescale: f32,
    pub dive_iframe_rem_sec: f32,
    pub hostage_label: [u8; 28],
    pub p4: V5Phase4HudOut,
    pub ext_reserved: [u8; 48],
}

impl Default for V5ExtHud {
    fn default() -> Self {
        Self {
            dual_wield_active: 0,
            perfect_aim_active: 0,
            dive_active: 0,
            hostage_active: 0,
            hostage_is_law: 0,
            hostage_hp_pct: 0,
            hostage_hesitating: 0,
            prone_active: 0,
            dir_move_active: 0,
            euphoria_active: 0,
            garage_count: 0,
            pad_t: 0,
            dive_timescale: 1.0,
            dive_iframe_rem_sec: 0.0,
            hostage_label: [0; 28],
            p4: V5Phase4HudOut::default(),
            ext_reserved: [0; 48],
        }
    }
}

const _: () = assert!(std::mem::size_of::<ArChevron>() == 40);
const _: () = assert!(std::mem::size_of::<LootBeacon>() == 60);
const _: () = assert!(std::mem::size_of::<V5HudSnapshot>() == 2000);
const _: () = assert!(std::mem::size_of::<WorldStatusOut>() == 24);
const _: () = assert!(std::mem::size_of::<V5Phase3StatusOut>() == 64);
const _: () = assert!(std::mem::size_of::<V5Phase4HudOut>() == 128);
const _: () = assert!(std::mem::size_of::<V5ExtHud>() == 224);
const _: () = assert!(std::mem::offset_of!(V5ExtHud, p4) == 48);
const _: () = assert!(std::mem::offset_of!(V5ExtHud, ext_reserved) == 176);

unsafe extern "C" {
    fn mandy_v5_world_tick(base: usize, flags: u32, warp_seq: u32, out: *mut WorldStatusOut) -> i32;
    fn mandy_v5_world_test() -> i32;
    fn mandy_v5_city_submit(cmd: u32, handle: u32, arg: u32) -> u32;
    fn mandy_v5_city_poll_receipt(
        out_seq: *mut u32,
        out_cmd: *mut u32,
        out_status: *mut i32,
        out_value: *mut i32,
    ) -> i32;
    fn mandy_v5_cctv_input(dyaw: f32, dpitch: f32, dfov: f32, exit_flag: i32);
    fn mandy_v5_gps_loot_scan(
        base: usize,
        flags: u32,
        loot_filter: u32,
        out: *mut V5HudSnapshot,
    ) -> i32;
    fn mandy_v5_gps_loot_test() -> i32;
    fn mandy_v5_p3_tick(
        base: usize,
        flags: u32,
        dive_slomo_mode: u32,
        ragdoll_mode: u32,
        action_bits: u32,
        out: *mut V5Phase3StatusOut,
    ) -> i32;
    fn mandy_v5_p3_test() -> i32;
    fn mandy_v5_p4_tick(
        base: usize,
        flags: u32,
        heat_mode: u32,
        action_bits: u32,
        out: *mut V5Phase4HudOut,
    ) -> i32;
    fn mandy_v5_p4_test() -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetAsyncKeyState(vkey: i32) -> i16;
}

#[derive(Clone, Copy, Default)]
pub(crate) struct V5Config {
    // Phase 1
    pub ar_gps_chevrons: bool,
    pub x3gps_smart: bool,
    pub sonar_loot_mode: u8,
    pub sonar_loot_active: bool,
    pub city_hack_enabled: bool,
    pub open_all_doors: bool,
    pub sprint_indoors: bool,
    pub open_carry: bool,
    // Phase 2
    pub veh_auto_strip: bool,
    pub dual_wield: bool,
    pub driveby_any: bool,
    pub perfect_aim: bool,
    // Phase 3
    pub dive_shoot: bool,
    pub dive_style_roll: bool,
    pub dive_slomo: u8,
    pub hostage_shield: bool,
    pub prone_restored: bool,
    pub dir_movement: bool,
    pub euphoria_highfall: bool,
    pub ragdoll_demand: u8,
    // Phase 4
    pub cyber_grapple: bool,
    pub cyber_superman: bool,
    pub cyber_heat_vision: u8,
}

#[derive(Clone)]
enum PendingGarageOp {
    StripTracker,
    SaveCurrent,
    RecordSlot,
    SummonRecord { rec: V5GarageVehicleRecord, name: String },
}

struct V5Runtime {
    cfg: V5Config,
    world_status: WorldStatusOut,
    hud_snap: V5HudSnapshot,
    p2_status: V5Phase2StatusOut,
    p3_status: V5Phase3StatusOut,
    p4_hud: V5Phase4HudOut,
    had_world_active: bool,
    had_gl_active: bool,
    had_p2_active: bool,
    had_p3_active: bool,
    had_p4_active: bool,
    last_receipt_seq: u32,
    last_warp_notified: u32,
    last_p3_event_seq: u32,
    last_p4_event_seq: u32,
    last_cctv_poll: Option<Instant>,
    esc_prev: bool,
    hostage_key_prev: [bool; 4],
    grapple_rel_prev: bool,
    super_rip_prev: bool,
    heat_burst_until: Option<Instant>,
    p3_action_bits: u32,
    p4_action_bits: u32,
    garage: GarageStore,
    garage_loaded: bool,
    garage_selected_slot: usize,
    garage_auto_restored: bool,
    garage_pending: Vec<PendingGarageOp>,
    pending_notices: Vec<(String, u8, u8)>,
}

impl Default for V5Runtime {
    fn default() -> Self {
        Self {
            cfg: V5Config::default(),
            world_status: WorldStatusOut::default(),
            hud_snap: V5HudSnapshot::default(),
            p2_status: V5Phase2StatusOut::default(),
            p3_status: V5Phase3StatusOut::default(),
            p4_hud: V5Phase4HudOut::default(),
            had_world_active: false,
            had_gl_active: false,
            had_p2_active: false,
            had_p3_active: false,
            had_p4_active: false,
            last_receipt_seq: 0,
            last_warp_notified: 0,
            last_p3_event_seq: 0,
            last_p4_event_seq: 0,
            last_cctv_poll: None,
            esc_prev: false,
            hostage_key_prev: [false; 4],
            grapple_rel_prev: false,
            super_rip_prev: false,
            heat_burst_until: None,
            p3_action_bits: 0,
            p4_action_bits: 0,
            garage: GarageStore::new(),
            garage_loaded: false,
            garage_selected_slot: 0,
            garage_auto_restored: false,
            garage_pending: Vec::new(),
            pending_notices: Vec::new(),
        }
    }
}

static ACTIVE: AtomicBool = AtomicBool::new(false);
static CCTV_ACTIVE: AtomicBool = AtomicBool::new(false);
static AR_ACTIVE: AtomicBool = AtomicBool::new(false);
static EXT_HUD_ACTIVE: AtomicBool = AtomicBool::new(false);
static HOSTAGE_ACTIVE: AtomicBool = AtomicBool::new(false);
static RAGDOLL_YIELD_ACTIVE: AtomicBool = AtomicBool::new(false);
static CITY_PENDING_COUNT: AtomicU32 = AtomicU32::new(0);
static WARP_SEQ: AtomicU32 = AtomicU32::new(0);
static STATE: OnceLock<Mutex<V5Runtime>> = OnceLock::new();

fn state() -> &'static Mutex<V5Runtime> {
    STATE.get_or_init(|| Mutex::new(V5Runtime::default()))
}

fn garage_data_dir() -> Option<PathBuf> {
    let raw = std::env::var_os("VICTORY_SPAWN_DATA")?;
    if raw.is_empty() {
        return None;
    }
    Some(PathBuf::from(raw))
}

fn ensure_garage_loaded(rt: &mut V5Runtime) {
    if rt.garage_loaded {
        return;
    }
    rt.garage_loaded = true;
    if let Some(dir) = garage_data_dir() {
        if let Ok(loaded) = GarageStore::load(&dir) {
            rt.garage = loaded;
        }
    }
    normalize_garage_selection(rt);
}

fn normalize_garage_selection(rt: &mut V5Runtime) {
    let occupied: Vec<usize> = rt
        .garage
        .slots()
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.as_ref().map(|_| i))
        .collect();
    if occupied.is_empty() {
        rt.garage_selected_slot = 0;
    } else if !occupied.contains(&rt.garage_selected_slot) {
        rt.garage_selected_slot = occupied[0];
    }
}

fn any_p2_cfg(c: &V5Config) -> bool {
    c.veh_auto_strip || c.dual_wield || c.driveby_any || c.perfect_aim
}

fn any_p3_cfg(c: &V5Config) -> bool {
    c.dive_shoot
        || c.hostage_shield
        || c.prone_restored
        || c.dir_movement
        || c.euphoria_highfall
        || c.ragdoll_demand > 0
}

fn any_p4_cfg(c: &V5Config) -> bool {
    c.cyber_grapple || c.cyber_superman
}

fn recompute_active(rt: &V5Runtime) -> bool {
    let w_on = rt.cfg.open_all_doors || rt.cfg.sprint_indoors || rt.cfg.open_carry;
    let gl_on = rt.cfg.ar_gps_chevrons
        || rt.cfg.x3gps_smart
        || (rt.cfg.sonar_loot_active && rt.cfg.sonar_loot_mode < 3);
    w_on
        || gl_on
        || any_p2_cfg(&rt.cfg)
        || any_p3_cfg(&rt.cfg)
        || any_p4_cfg(&rt.cfg)
        || rt.had_world_active
        || rt.had_gl_active
        || rt.had_p2_active
        || rt.had_p3_active
        || rt.had_p4_active
        || rt.p3_action_bits != 0
        || rt.p4_action_bits != 0
        || !rt.garage_pending.is_empty()
        || (!rt.garage_auto_restored && rt.garage.occupied_count() > 0)
        || CCTV_ACTIVE.load(Ordering::Relaxed)
        || CITY_PENDING_COUNT.load(Ordering::Relaxed) > 0
        || WARP_SEQ.load(Ordering::Relaxed) != rt.world_status.last_warp_seq
}

pub(crate) fn configure(mut cfg: V5Config) {
    if cfg.cyber_superman && cfg.cyber_grapple {
        cfg.cyber_grapple = false;
    }
    let mut rt = state().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    ensure_garage_loaded(&mut rt);

    let was_world = rt.cfg.open_all_doors || rt.cfg.sprint_indoors || rt.cfg.open_carry;
    let now_world = cfg.open_all_doors || cfg.sprint_indoors || cfg.open_carry;
    if was_world && !now_world {
        rt.had_world_active = true;
    }

    let was_gl = rt.cfg.ar_gps_chevrons || rt.cfg.x3gps_smart || rt.cfg.sonar_loot_active;
    let now_gl = cfg.ar_gps_chevrons || cfg.x3gps_smart || cfg.sonar_loot_active;
    if was_gl && !now_gl {
        rt.had_gl_active = true;
    }

    if any_p2_cfg(&rt.cfg) && !any_p2_cfg(&cfg) {
        rt.had_p2_active = true;
    }
    if any_p3_cfg(&rt.cfg) && !any_p3_cfg(&cfg) {
        rt.had_p3_active = true;
    }
    if any_p4_cfg(&rt.cfg) && !any_p4_cfg(&cfg) {
        rt.had_p4_active = true;
    }

    rt.cfg = cfg;
    AR_ACTIVE.store(cfg.ar_gps_chevrons, Ordering::Relaxed);
    let need = recompute_active(&rt);
    ACTIVE.store(need, Ordering::Release);
}

pub(crate) fn trigger_hotel_warp() -> u32 {
    let seq = WARP_SEQ.fetch_add(1, Ordering::AcqRel).wrapping_add(1);
    let seq = if seq == 0 {
        WARP_SEQ.fetch_add(1, Ordering::AcqRel).wrapping_add(1)
    } else {
        seq
    };
    ACTIVE.store(true, Ordering::Release);
    seq
}

pub(crate) fn submit_city_cmd(cmd: u32, handle: u32, arg: u32) -> u32 {
    let seq = unsafe { mandy_v5_city_submit(cmd, handle, arg) };
    if seq != 0 {
        CITY_PENDING_COUNT.fetch_add(1, Ordering::AcqRel);
        ACTIVE.store(true, Ordering::Release);
    }
    seq
}

pub(crate) fn queue_strip_tracker() {
    let mut rt = state().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    rt.garage_pending.push(PendingGarageOp::StripTracker);
    ACTIVE.store(true, Ordering::Release);
}

pub(crate) fn queue_garage_save() {
    let mut rt = state().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    ensure_garage_loaded(&mut rt);
    rt.garage_pending.push(PendingGarageOp::SaveCurrent);
    ACTIVE.store(true, Ordering::Release);
}

pub(crate) fn queue_garage_set_slot() {
    let mut rt = state().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    ensure_garage_loaded(&mut rt);
    rt.garage_pending.push(PendingGarageOp::RecordSlot);
    ACTIVE.store(true, Ordering::Release);
}

pub(crate) fn queue_garage_summon() -> Option<String> {
    let mut rt = state().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    ensure_garage_loaded(&mut rt);
    normalize_garage_selection(&mut rt);
    let slot = rt.garage_selected_slot;
    let veh = rt.garage.get_slot(slot)?.clone();
    let name = if veh.display_name.trim().is_empty() {
        format!("0x{:08X}", veh.model_hash)
    } else {
        veh.display_name.clone()
    };
    let rec = veh.to_record();
    rt.garage_pending
        .push(PendingGarageOp::SummonRecord { rec, name: name.clone() });
    ACTIVE.store(true, Ordering::Release);
    Some(name)
}

pub(crate) fn remove_selected_garage_car() -> Option<String> {
    let mut rt = state().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    ensure_garage_loaded(&mut rt);
    normalize_garage_selection(&mut rt);
    let slot = rt.garage_selected_slot;
    let removed = rt.garage.clear_slot(slot)?;
    if let Some(dir) = garage_data_dir() {
        let _ = rt.garage.save(&dir);
    }
    normalize_garage_selection(&mut rt);
    let name = if removed.display_name.trim().is_empty() {
        format!("0x{:08X}", removed.model_hash)
    } else {
        removed.display_name
    };
    Some(name)
}

pub(crate) fn garage_cycle_options(english: bool) -> (usize, Vec<String>) {
    let mut rt = state().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    ensure_garage_loaded(&mut rt);
    normalize_garage_selection(&mut rt);
    let occupied: Vec<(usize, String)> = rt
        .garage
        .slots()
        .iter()
        .enumerate()
        .filter_map(|(i, slot)| {
            let v = slot.as_ref()?;
            let name = if v.display_name.trim().is_empty() {
                format!("0x{:08X}", v.model_hash)
            } else {
                v.display_name.clone()
            };
            Some((i, format!("#{} {}", i + 1, name)))
        })
        .collect();
    if occupied.is_empty() {
        let empty = if english {
            "Empty (0/12)".to_owned()
        } else {
            "暂无登记 (0/12)".to_owned()
        };
        return (0, vec![empty]);
    }
    let cur = occupied
        .iter()
        .position(|(slot, _)| *slot == rt.garage_selected_slot)
        .unwrap_or(0);
    let labels = occupied.into_iter().map(|(_, s)| s).collect();
    (cur, labels)
}

pub(crate) fn select_garage_occupied_index(occupied_idx: usize) {
    let mut rt = state().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    ensure_garage_loaded(&mut rt);
    let occupied: Vec<usize> = rt
        .garage
        .slots()
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.as_ref().map(|_| i))
        .collect();
    if let Some(&slot) = occupied.get(occupied_idx) {
        rt.garage_selected_slot = slot;
    }
}

pub(crate) fn garage_counts() -> (usize, usize) {
    let mut rt = state().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    ensure_garage_loaded(&mut rt);
    (rt.garage.occupied_count(), rt.garage.safehouse_slots().len())
}

pub(crate) fn pulse_p3_action(bit: u32) {
    let mut rt = state().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    rt.p3_action_bits |= bit;
    ACTIVE.store(true, Ordering::Release);
}

pub(crate) fn pulse_p4_action(bit: u32) {
    let mut rt = state().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    rt.p4_action_bits |= bit;
    ACTIVE.store(true, Ordering::Release);
}

pub(crate) fn trigger_heat_vision_burst() {
    let mut rt = state().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    rt.heat_burst_until = Some(Instant::now() + Duration::from_millis(750));
    ACTIVE.store(true, Ordering::Release);
}

pub(crate) fn is_cctv_active() -> bool {
    CCTV_ACTIVE.load(Ordering::Acquire)
}

pub(crate) fn is_hostage_active() -> bool {
    HOSTAGE_ACTIVE.load(Ordering::Acquire)
}

pub(crate) fn is_ragdoll_yield_active() -> bool {
    RAGDOLL_YIELD_ACTIVE.load(Ordering::Acquire)
}

pub(crate) fn needs_lightweight_overlay() -> bool {
    AR_ACTIVE.load(Ordering::Relaxed)
        || CCTV_ACTIVE.load(Ordering::Relaxed)
        || EXT_HUD_ACTIVE.load(Ordering::Relaxed)
}

pub(crate) fn latest_snapshot() -> V5HudSnapshot {
    state()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .hud_snap
}

pub(crate) fn latest_ext_hud() -> V5ExtHud {
    let rt = state()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    build_ext_hud(&rt)
}

fn build_ext_hud(rt: &V5Runtime) -> V5ExtHud {
    V5ExtHud {
        dual_wield_active: u8::from(rt.p2_status.dual_wield_active != 0),
        perfect_aim_active: u8::from(rt.cfg.perfect_aim && rt.p2_status.perfect_aim_hook_installed != 0),
        dive_active: rt.p3_status.dive_active,
        hostage_active: rt.p3_status.hostage_active,
        hostage_is_law: rt.p3_status.hostage_is_law,
        hostage_hp_pct: rt.p3_status.hostage_hp_pct,
        hostage_hesitating: rt.p3_status.hostage_hesitating_enemies,
        prone_active: rt.p3_status.prone_active,
        dir_move_active: rt.p3_status.dir_move_active,
        euphoria_active: rt.p3_status.euphoria_active,
        garage_count: rt.garage.occupied_count().min(GARAGE_MAX_SLOTS) as u8,
        pad_t: 0,
        dive_timescale: rt.p3_status.dive_timescale,
        dive_iframe_rem_sec: rt.p3_status.dive_iframe_rem_sec,
        hostage_label: rt.p3_status.hostage_label,
        p4: rt.p4_hud,
        ext_reserved: [0; 48],
    }
}

fn ext_hud_visible(ext: &V5ExtHud) -> bool {
    ext.hostage_active != 0
        || ext.dive_active != 0
        || ext.prone_active != 0
        || ext.dual_wield_active != 0
        || ext.p4.grapple_enabled != 0
        || ext.p4.super_enabled != 0
        || ext.p4.heat_firing != 0
        || ext.p4.sonic_boom_flash > 0
}

pub(crate) fn latest_world_status() -> WorldStatusOut {
    state()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .world_status
}

pub(crate) fn pending() -> bool {
    ACTIVE.load(Ordering::Acquire)
        || CCTV_ACTIVE.load(Ordering::Acquire)
        || CITY_PENDING_COUNT.load(Ordering::Acquire) > 0
}

/// 主菜单线程每帧轮询：收集全阶段回执通知并转发 CCTV / 人肉盾牌 / 抓钩 / 超人实时操控输入。
pub(crate) fn poll_host_tick() {
    poll_receipts();
    poll_cctv_keys();
    poll_p3_p4_live_keys();
}

fn poll_receipts() {
    let mut seq = 0u32;
    let mut cmd = 0u32;
    let mut status = 0i32;
    let mut value = 0i32;
    let ok = unsafe { mandy_v5_city_poll_receipt(&mut seq, &mut cmd, &mut status, &mut value) };
    let mut notices: Vec<(String, u8, u8)> = Vec::new();
    {
        let mut rt = state().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if ok != 0 && seq != 0 && seq != rt.last_receipt_seq {
            rt.last_receipt_seq = seq;
            let cur = CITY_PENDING_COUNT.load(Ordering::Acquire);
            if cur > 0 {
                CITY_PENDING_COUNT.store(cur - 1, Ordering::Release);
            }
            if let Some(m) = format_city_receipt(cmd, status, value) {
                notices.push(m);
            }
        }
        if rt.world_status.last_warp_seq != 0
            && rt.world_status.last_warp_seq != rt.last_warp_notified
        {
            rt.last_warp_notified = rt.world_status.last_warp_seq;
            let text = match rt.world_status.last_warp_dir {
                1 => "安全屋快传 · 已跃迁至酒店 701 套房".to_string(),
                2 => "安全屋快传 · 已跃迁至酒店大堂出口".to_string(),
                _ => "安全屋快传 · 已抵达酒店套房".to_string(),
            };
            notices.push((text, 1, crate::esp_protocols::ICON_SYS_WARP));
        }
        if rt.p3_status.event_seq != 0 && rt.p3_status.event_seq != rt.last_p3_event_seq {
            rt.last_p3_event_seq = rt.p3_status.event_seq;
            if let Some(m) = format_p3_event(rt.p3_status.last_event_code) {
                notices.push(m);
            }
        }
        if rt.p4_hud.event_seq != 0 && rt.p4_hud.event_seq != rt.last_p4_event_seq {
            rt.last_p4_event_seq = rt.p4_hud.event_seq;
            if let Some(m) = format_p4_event(rt.p4_hud.last_event_code) {
                notices.push(m);
            }
        }
        notices.append(&mut rt.pending_notices);
    }
    for (text, tone, icon) in notices {
        crate::esp_v1::push_hud_notice(&text, tone, icon);
    }
}

pub(crate) fn format_p3_event(code: u8) -> Option<(String, u8, u8)> {
    use crate::esp_protocols::{
        BIT_EUPHORIA_HIGHFALL, BIT_HOSTAGE_SHIELD, BIT_PRONE_RESTORED, BIT_RAGDOLL_DEMAND,
    };
    match code {
        1 => Some(("人肉盾牌 · 已挟持目标作为护盾（1推扔 / 2敲晕 / 3处决 / 4释放）".into(), 1, BIT_HOSTAGE_SHIELD as u8)),
        2 => Some(("人肉盾牌 · 已向前推扔护盾目标".into(), 1, BIT_HOSTAGE_SHIELD as u8)),
        3 => Some(("人肉盾牌 · 已非致命砸晕目标".into(), 1, BIT_HOSTAGE_SHIELD as u8)),
        4 => Some(("人肉盾牌 · 已执行近距终结处决".into(), 1, BIT_HOSTAGE_SHIELD as u8)),
        5 => Some(("人肉盾牌 · 已释放挟持目标".into(), 0, BIT_HOSTAGE_SHIELD as u8)),
        6 => Some(("原生匍匐 · 切换第一人称/高倍镜已自动护稳起身".into(), 2, BIT_PRONE_RESTORED as u8)),
        7 => Some(("主动假摔 · 物理特技已触发".into(), 0, BIT_RAGDOLL_DEMAND as u8)),
        8 => Some(("高空 Euphoria · 已接入自然失重物理".into(), 0, BIT_EUPHORIA_HIGHFALL as u8)),
        _ => None,
    }
}

pub(crate) fn format_p4_event(code: u8) -> Option<(String, u8, u8)> {
    use crate::esp_protocols::{BIT_CYBER_GRAPPLE, BIT_CYBER_SUPERMAN};
    match code {
        1 => Some(("磁力抓钩 · 单点牵引飞荡中".into(), 1, BIT_CYBER_GRAPPLE as u8)),
        2 => Some(("磁力抓钩 · 已自动翻越屋檐着陆".into(), 1, BIT_CYBER_GRAPPLE as u8)),
        3 => Some(("磁力抓钩 · 双锚点物理弹弓已收紧".into(), 1, BIT_CYBER_GRAPPLE as u8)),
        4 => Some(("APEX 神明 · 已突破音障（MACH 1.0+）".into(), 1, BIT_CYBER_SUPERMAN as u8)),
        5 => Some(("APEX 神明 · 已将载具猛烈甩出".into(), 1, BIT_CYBER_SUPERMAN as u8)),
        6 => Some(("APEX 神明 · 已将载具驾驶员扯出".into(), 1, BIT_CYBER_SUPERMAN as u8)),
        _ => None,
    }
}

pub(crate) fn format_city_receipt(cmd: u32, status: i32, value: i32) -> Option<(String, u8, u8)> {
    use crate::esp_protocols::{ICON_SYS_HACK, ICON_SYS_WARN};
    if status == 1 {
        let msg = match cmd {
            CMD_CCTV_HIJACK => {
                if value == 0 {
                    "监控终端 · 已退出实时镜头劫持".to_string()
                } else {
                    "监控终端 · 实时镜头已接入 · 方向键转向 · +/- 变焦 · ESC 退出".to_string()
                }
            }
            CMD_CCTV_JAM => "光学干扰已注入 · 目标监控信号静默".to_string(),
            CMD_CCTV_WIDE_JAM => "广域电子干扰生效 · 35m 内探头与执法感知抑制 30 秒".to_string(),
            CMD_ATM_PAYOUT => format!("ATM 吐钞脚本执行完毕 · 已入账 ${value}"),
            CMD_ATM_OVERLOAD => "ATM 过载警报触发 · 周边视线已牵制".to_string(),
            CMD_ALARM_DISARM => format!("安防网关解除 · 周边 {value} 扇门锁解锁并静默 60 秒"),
            CMD_ALARM_DECOY => "假警报诱饵已触发 · 周边安保已被引离".to_string(),
            CMD_PED_SIPHON => format!("数字钱包虹吸完成 · 已提取 ${value}"),
            _ => return None,
        };
        Some((msg, 1, ICON_SYS_HACK))
    } else if status == -2 {
        let msg = match cmd {
            CMD_ATM_PAYOUT => format!("ATM 现金风控冷却中 · 剩余 {value} 秒"),
            CMD_PED_SIPHON => "该目标数字账户已提取完毕".to_string(),
            _ => "终端指令冷却中".to_string(),
        };
        Some((msg, 2, ICON_SYS_WARN))
    } else if status < 0 {
        let msg = match cmd {
            CMD_CCTV_HIJACK => "监控终端接入失败 · 目标可能已脱离流式范围".to_string(),
            CMD_ATM_PAYOUT => "ATM 入账未就绪 · 请稍后重试".to_string(),
            CMD_PED_SIPHON => "电子银行虹吸失败 · 请靠近存活目标重试".to_string(),
            _ => "城市终端指令未能生效 · 目标状态不可用".to_string(),
        };
        Some((msg, 3, ICON_SYS_WARN))
    } else {
        None
    }
}

fn key_down(vk: i32) -> bool {
    (unsafe { GetAsyncKeyState(vk) } as u16 & 0x8000) != 0
}

fn poll_p3_p4_live_keys() {
    if crate::overlay::is_menu_open() || !crate::overlay::focused() {
        return;
    }
    let mut rt = state().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    // 挟持人肉盾牌期间：1=推扔, 2=敲晕, 3=处决, 4=释放（仅在未开义眼黑客菜单时）
    if rt.p3_status.hostage_active != 0 && !crate::esp_v1::is_scanner_open() {
        const VKS: [i32; 4] = [0x31, 0x32, 0x33, 0x34];
        const BITS: [u32; 4] = [
            P3_ACT_HOSTAGE_THROW,
            P3_ACT_HOSTAGE_KO,
            P3_ACT_HOSTAGE_EXEC,
            P3_ACT_HOSTAGE_GRAB,
        ];
        for i in 0..4 {
            let down = key_down(VKS[i]);
            if down && !rt.hostage_key_prev[i] {
                rt.p3_action_bits |= BITS[i];
                ACTIVE.store(true, Ordering::Release);
            }
            rt.hostage_key_prev[i] = down;
        }
    } else {
        rt.hostage_key_prev = [false; 4];
    }

    // 抓钩激活且处于牵引/双锚态时按 X 快速释放绳索
    if rt.cfg.cyber_grapple && rt.p4_hud.grapple_state >= 2 {
        let down = key_down(0x58); // X
        if down && !rt.grapple_rel_prev {
            rt.p4_action_bits |= P4_ACT_GRAPPLE_RELEASE;
            ACTIVE.store(true, Ordering::Release);
        }
        rt.grapple_rel_prev = down;
    } else {
        rt.grapple_rel_prev = false;
    }

    // 超人飞行态按 F 扯出附近载具驾驶员
    if rt.cfg.cyber_superman && rt.p4_hud.super_state >= 1 {
        let down = key_down(0x46); // F
        if down && !rt.super_rip_prev {
            rt.p4_action_bits |= P4_ACT_SUPER_RIP_DRIVER;
            ACTIVE.store(true, Ordering::Release);
        }
        rt.super_rip_prev = down;
    } else {
        rt.super_rip_prev = false;
    }
}

fn poll_cctv_keys() {
    if !CCTV_ACTIVE.load(Ordering::Acquire) {
        let mut rt = state().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        rt.last_cctv_poll = None;
        rt.esc_prev = false;
        return;
    }
    let now = Instant::now();
    let (dt, esc_edge) = {
        let mut rt = state().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let dt = rt
            .last_cctv_poll
            .map(|t| now.saturating_duration_since(t).as_secs_f32())
            .unwrap_or(0.016)
            .clamp(0.004, 0.08);
        rt.last_cctv_poll = Some(now);
        let esc_now = key_down(0x1B) || key_down(0x08);
        let edge = esc_now && !rt.esc_prev;
        rt.esc_prev = esc_now;
        (dt, edge)
    };

    if esc_edge {
        unsafe { mandy_v5_cctv_input(0.0, 0.0, 0.0, 1) };
        return;
    }

    let mut dyaw = 0.0f32;
    let mut dpitch = 0.0f32;
    let mut dfov = 0.0f32;
    let yaw_rate = 1.45 * dt;
    let pitch_rate = 1.05 * dt;
    let fov_rate = 42.0 * dt;

    if key_down(0x25) || key_down(0x41) { dyaw += yaw_rate; }
    if key_down(0x27) || key_down(0x44) { dyaw -= yaw_rate; }
    if key_down(0x26) || key_down(0x57) { dpitch += pitch_rate; }
    if key_down(0x28) || key_down(0x53) { dpitch -= pitch_rate; }
    if key_down(0x45) || key_down(0xBB) || key_down(0x6B) { dfov -= fov_rate; }
    if key_down(0x51) || key_down(0xBD) || key_down(0x6D) { dfov += fov_rate; }

    if dyaw.abs() > 1e-4 || dpitch.abs() > 1e-4 || dfov.abs() > 1e-3 {
        unsafe { mandy_v5_cctv_input(dyaw, dpitch, dfov, 0) };
    }
}

/// 脚本线程心跳：统一驱动 Phase 1–4 全部原生子系统（含关闭当帧强制 teardown 还原）。
pub(crate) fn script_tick(base: usize) {
    if base == 0 {
        return;
    }

    let (
        cfg,
        need_world,
        need_gl,
        need_p2,
        need_p3,
        need_p4,
        warp_seq,
        p3_actions,
        p4_actions,
        heat_firing_now,
        garage_ops,
        restore_records,
    ) = {
        let Ok(mut rt) = state().try_lock() else { return };
        ensure_garage_loaded(&mut rt);

        let w_on = rt.cfg.open_all_doors || rt.cfg.sprint_indoors || rt.cfg.open_carry;
        let w_seq = WARP_SEQ.load(Ordering::Acquire);
        let need_w = w_on || rt.had_world_active || w_seq != rt.world_status.last_warp_seq;

        let gl_on = rt.cfg.ar_gps_chevrons
            || rt.cfg.x3gps_smart
            || (rt.cfg.sonar_loot_active && rt.cfg.sonar_loot_mode < 3);
        let need_g = gl_on
            || rt.had_gl_active
            || CCTV_ACTIVE.load(Ordering::Acquire)
            || CITY_PENDING_COUNT.load(Ordering::Acquire) > 0;

        let p2_on = any_p2_cfg(&rt.cfg);
        let p3_on = any_p3_cfg(&rt.cfg);
        let p4_on = any_p4_cfg(&rt.cfg);

        let p3_acts = std::mem::take(&mut rt.p3_action_bits);
        let p4_acts = std::mem::take(&mut rt.p4_action_bits);
        let g_ops = std::mem::take(&mut rt.garage_pending);

        let mut restore_recs: Vec<V5GarageVehicleRecord> = Vec::new();
        if !rt.garage_auto_restored && rt.garage.occupied_count() > 0 {
            rt.garage_auto_restored = true;
            let mut spawned_poses: Vec<(f32, f32, f32)> = Vec::new();
            for slot in 0..GARAGE_MAX_SLOTS {
                if let Some(rec) = rt.garage.record_for_spawn(slot, &spawned_poses) {
                    spawned_poses.push((rec.slot_x, rec.slot_y, rec.slot_z));
                    restore_recs.push(rec);
                }
            }
        }

        let heat_now = rt.cfg.cyber_superman
            && rt
                .heat_burst_until
                .is_some_and(|until| Instant::now() < until);
        if !heat_now {
            rt.heat_burst_until = None;
        }

        let need_2 = p2_on
            || rt.had_p2_active
            || !g_ops.is_empty()
            || !restore_recs.is_empty()
            || rt.p2_status.last_cmd_status == 2;
        let need_3 = p3_on || rt.had_p3_active || p3_acts != 0;
        let need_4 = p4_on || rt.had_p4_active || p4_acts != 0;

        (
            rt.cfg,
            need_w,
            need_g,
            need_2,
            need_3,
            need_4,
            w_seq,
            p3_acts,
            p4_acts,
            heat_now,
            g_ops,
            restore_recs,
        )
    };

    // ----- Phase 1 World -----
    let mut w_out = WorldStatusOut::default();
    let mut w_ran = false;
    if need_world {
        let mut w_flags = 0u32;
        if cfg.open_all_doors { w_flags |= 1 << 0; }
        if cfg.sprint_indoors { w_flags |= 1 << 1; }
        if cfg.open_carry { w_flags |= 1 << 2; }
        let rc = unsafe { mandy_v5_world_tick(base, w_flags, warp_seq, &mut w_out) };
        w_ran = rc > 0;
    }

    // ----- Phase 1 GPS / Loot / City Hack -----
    let mut snap = V5HudSnapshot::default();
    let mut gl_ran = false;
    if need_gl {
        let mut gl_flags = 0u32;
        if cfg.ar_gps_chevrons { gl_flags |= 1 << 0; }
        if cfg.x3gps_smart { gl_flags |= 1 << 1; }
        if cfg.sonar_loot_active && cfg.sonar_loot_mode < 3 { gl_flags |= 1 << 2; }
        let rc = unsafe {
            mandy_v5_gps_loot_scan(base, gl_flags, cfg.sonar_loot_mode as u32, &mut snap)
        };
        gl_ran = rc > 0;
    }

    // ----- Phase 2 Garage Ops + Tick -----
    let mut new_notices: Vec<(String, u8, u8)> = Vec::new();
    let mut captured_to_save: Vec<v5_garage::GarageVehicle> = Vec::new();
    let mut recorded_slots: Vec<v5_garage::SafehouseSlot> = Vec::new();
    for rec in restore_records {
        let _ = v5_garage::p2_spawn_garage_vehicle(base, &rec, false);
    }
    for op in garage_ops {
        match op {
            PendingGarageOp::StripTracker => {
                let rc = v5_garage::p2_strip_tracker(base);
                let msg = match rc {
                    0 => ("防盗追踪器已拆除 · 当前载具已登记为私人座驾".into(), 1, crate::esp_protocols::BIT_AUTO_STRIP_TRACKER as u8),
                    1 => ("未在载具内 · 请上车后执行拆除追踪器".into(), 2, crate::esp_protocols::ICON_SYS_WARN),
                    2 => ("当前座驾无防盗追踪器 · 归属状态已正常".into(), 0, crate::esp_protocols::BIT_AUTO_STRIP_TRACKER as u8),
                    _ => ("拆除追踪器未就绪 · 请稍后重试".into(), 2, crate::esp_protocols::ICON_SYS_WARN),
                };
                new_notices.push(msg);
            }
            PendingGarageOp::SaveCurrent => {
                let _ = v5_garage::p2_strip_tracker(base);
                if let Some(veh) = v5_garage::p2_capture_vehicle(base) {
                    captured_to_save.push(veh);
                } else {
                    new_notices.push(("保存爱车失败 · 请坐在目标载具内重试".into(), 2, crate::esp_protocols::ICON_SYS_WARN));
                }
            }
            PendingGarageOp::RecordSlot => {
                if let Some(slot) = v5_garage::p2_read_current_slot(base) {
                    recorded_slots.push(slot);
                } else {
                    new_notices.push(("登记车位失败 · 请进入可游玩场景后重试".into(), 2, crate::esp_protocols::ICON_SYS_WARN));
                }
            }
            PendingGarageOp::SummonRecord { rec, name } => {
                let (rc, _handle) = v5_garage::p2_spawn_garage_vehicle(base, &rec, true);
                if rc == 1 || rc == 2 {
                    new_notices.push((format!("私人车库 · 正在空投爱车 {name}"), 1, crate::esp_protocols::BIT_VEH_GOD as u8));
                } else {
                    new_notices.push((format!("私人车库 · 召唤 {name} 暂不可用"), 2, crate::esp_protocols::ICON_SYS_WARN));
                }
            }
        }
    }

    let mut p2_out = V5Phase2StatusOut::default();
    let mut p2_ran = false;
    if need_p2 {
        let mut p2_flags = 0u32;
        if cfg.veh_auto_strip { p2_flags |= FLAG_AUTO_STRIP_TRACKER; }
        if cfg.dual_wield { p2_flags |= FLAG_DUAL_WIELD; }
        if cfg.driveby_any { p2_flags |= FLAG_DRIVEBY_ANY; }
        if cfg.perfect_aim { p2_flags |= FLAG_PERFECT_AIM; }
        let (rc, out) = v5_garage::p2_tick(base, p2_flags);
        p2_out = out;
        p2_ran = rc >= 0;
    }

    // ----- Phase 3 Tactical Movement & Physics -----
    let mut p3_out = V5Phase3StatusOut::default();
    let mut p3_ran = false;
    if need_p3 {
        let mut p3_flags = 0u32;
        if cfg.dive_shoot { p3_flags |= 1 << 0; }
        if cfg.dive_style_roll { p3_flags |= 1 << 1; }
        if cfg.hostage_shield { p3_flags |= 1 << 2; }
        if cfg.prone_restored { p3_flags |= 1 << 3; }
        if cfg.dir_movement { p3_flags |= 1 << 4; }
        if cfg.euphoria_highfall { p3_flags |= 1 << 5; }
        if cfg.ragdoll_demand > 0 { p3_flags |= 1 << 6; }
        let rc = unsafe {
            mandy_v5_p3_tick(
                base,
                p3_flags,
                cfg.dive_slomo.min(2) as u32,
                cfg.ragdoll_demand.min(4) as u32,
                p3_actions,
                &mut p3_out,
            )
        };
        p3_ran = rc >= 0;
    }

    // ----- Phase 4 Mag-Grapple & Superman Sandbox -----
    let mut p4_out = V5Phase4HudOut::default();
    let mut p4_ran = false;
    if need_p4 {
        let mut p4_flags = 0u32;
        if cfg.cyber_grapple && !cfg.cyber_superman { p4_flags |= 1 << 0; }
        if cfg.cyber_superman {
            p4_flags |= 1 << 1;
            if heat_firing_now { p4_flags |= 1 << 2; }
            if crate::overlay::focused() && !crate::overlay::is_menu_open() {
                if key_down(0xA0) || key_down(0x10) { p4_flags |= 1 << 3; } // LShift boost
                if key_down(0x20) { p4_flags |= 1 << 4; } // Space up
                if key_down(0xA2) || key_down(0x11) { p4_flags |= 1 << 5; } // LCtrl down
                if key_down(0x57) { p4_flags |= 1 << 6; } // W fwd
                if key_down(0x53) { p4_flags |= 1 << 7; } // S back
                if key_down(0x41) { p4_flags |= 1 << 8; } // A left
                if key_down(0x44) { p4_flags |= 1 << 9; } // D right
            }
        }
        let rc = unsafe {
            mandy_v5_p4_tick(
                base,
                p4_flags,
                cfg.cyber_heat_vision.min(3) as u32,
                p4_actions,
                &mut p4_out,
            )
        };
        p4_ran = rc >= 0;
    }

    let Ok(mut rt) = state().try_lock() else { return };
    for veh in captured_to_save {
        let name = if veh.display_name.trim().is_empty() {
            format!("0x{:08X}", veh.model_hash)
        } else {
            veh.display_name.clone()
        };
        match rt.garage.save_into_first_free(veh) {
            Ok(slot) => {
                rt.garage_selected_slot = slot;
                if let Some(dir) = garage_data_dir() {
                    let _ = rt.garage.save(&dir);
                }
                new_notices.push((
                    format!("私人车库 · 已保存 {name} 至车位 #{} ({}/{GARAGE_MAX_SLOTS})", slot + 1, rt.garage.occupied_count()),
                    1,
                    crate::esp_protocols::BIT_VEH_GOD as u8,
                ));
            }
            Err(_) => {
                new_notices.push((
                    format!("私人车库已满（{GARAGE_MAX_SLOTS}/{GARAGE_MAX_SLOTS}）· 请先移除一辆旧爱车"),
                    2,
                    crate::esp_protocols::ICON_SYS_WARN,
                ));
            }
        }
    }
    for slot in recorded_slots {
        let kind = if slot.is_bike { "摩托专属车位" } else { "汽车安全屋车位" };
        let idx = rt.garage.upsert_safehouse_slot(slot);
        if let Some(dir) = garage_data_dir() {
            let _ = rt.garage.save(&dir);
        }
        new_notices.push((
            format!("安全屋停泊位 · 已登记{kind} #{}", idx + 1),
            1,
            crate::esp_protocols::ICON_SYS_TELEPORT,
        ));
    }
    rt.pending_notices.extend(new_notices);

    if w_ran {
        rt.world_status = w_out;
        if !(rt.cfg.open_all_doors || rt.cfg.sprint_indoors || rt.cfg.open_carry) {
            rt.had_world_active = false;
        }
    }
    if gl_ran {
        rt.hud_snap = snap;
        CCTV_ACTIVE.store(snap.cctv_active != 0, Ordering::Release);
        let still_gl = rt.cfg.ar_gps_chevrons
            || rt.cfg.x3gps_smart
            || (rt.cfg.sonar_loot_active && rt.cfg.sonar_loot_mode < 3);
        if !still_gl && snap.cctv_active == 0 {
            rt.had_gl_active = false;
        }
    } else if !need_gl {
        rt.hud_snap = V5HudSnapshot::default();
        CCTV_ACTIVE.store(false, Ordering::Release);
    }

    if p2_ran {
        rt.p2_status = p2_out;
        if !any_p2_cfg(&rt.cfg) {
            rt.had_p2_active = false;
        }
    } else if !need_p2 {
        rt.p2_status = V5Phase2StatusOut::default();
    }

    if p3_ran {
        rt.p3_status = p3_out;
        HOSTAGE_ACTIVE.store(p3_out.hostage_active != 0, Ordering::Release);
        RAGDOLL_YIELD_ACTIVE.store(p3_out.ragdoll_yield_active != 0, Ordering::Release);
        if !any_p3_cfg(&rt.cfg) {
            rt.had_p3_active = false;
        }
    } else if !need_p3 {
        rt.p3_status = V5Phase3StatusOut::default();
        HOSTAGE_ACTIVE.store(false, Ordering::Release);
        RAGDOLL_YIELD_ACTIVE.store(false, Ordering::Release);
    }

    if p4_ran {
        rt.p4_hud = p4_out;
        if !any_p4_cfg(&rt.cfg) {
            rt.had_p4_active = false;
        }
    } else if !need_p4 {
        rt.p4_hud = V5Phase4HudOut::default();
    }

    let ext = build_ext_hud(&rt);
    EXT_HUD_ACTIVE.store(ext_hud_visible(&ext), Ordering::Release);
    ACTIVE.store(recompute_active(&rt), Ordering::Release);
}

pub(crate) fn loot_category_label(cat: u8) -> &'static str {
    match cat {
        0 => "武器弹药",
        1 => "收集品",
        2 => "补给品",
        3 => "情报读物",
        4 => "贵重珠宝",
        _ => "战利品",
    }
}

pub(crate) fn loot_fade_alpha(sonar_triggered: Option<Instant>) -> f32 {
    let Some(t0) = sonar_triggered else { return 0.0 };
    let sec = t0.elapsed().as_secs_f32();
    const HOLD_S: f32 = 9.0;
    const TOTAL_S: f32 = 12.0;
    if sec >= TOTAL_S {
        0.0
    } else if sec <= 0.35 {
        (sec / 0.35).clamp(0.0, 1.0)
    } else if sec <= HOLD_S {
        1.0
    } else {
        (1.0 - (sec - HOLD_S) / (TOTAL_S - HOLD_S)).clamp(0.0, 1.0)
    }
}

pub(crate) const LOOT_DISPLAY_DURATION: Duration = Duration::from_secs(12);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_v5_all_phase_invariants_pass() {
        assert_eq!(unsafe { mandy_v5_world_test() }, 0);
        assert_eq!(unsafe { mandy_v5_gps_loot_test() }, 0);
        assert_eq!(unsafe { crate::v5_garage::mandy_v5_p2_test() }, 0);
        assert_eq!(unsafe { mandy_v5_p3_test() }, 0);
        assert_eq!(unsafe { mandy_v5_p4_test() }, 0);
    }

    #[test]
    fn city_and_phase34_receipt_formatting_covers_all_events() {
        let (m1, t1, _) = format_city_receipt(CMD_ATM_PAYOUT, 1, 1850).unwrap();
        assert!(m1.contains("$1850") && t1 == 1);
        let (m2, t2, _) = format_city_receipt(CMD_ATM_PAYOUT, -2, 22).unwrap();
        assert!(m2.contains("22") && t2 == 2);
        let (m3, t3, _) = format_city_receipt(CMD_ALARM_DISARM, 1, 4).unwrap();
        assert!(m3.contains("4") && t3 == 1);
        let (m4, t4, _) = format_city_receipt(CMD_PED_SIPHON, 1, 740).unwrap();
        assert!(m4.contains("$740") && t4 == 1);
        let (m5, t5, _) = format_city_receipt(CMD_CCTV_HIJACK, 1, 1).unwrap();
        assert!(m5.contains("ESC") && t5 == 1);
        let (m6, t6, _) = format_city_receipt(CMD_CCTV_HIJACK, 1, 0).unwrap();
        assert!(m6.contains("退出") && t6 == 1);
        assert!(format_p3_event(1).unwrap().0.contains("人肉盾牌"));
        assert!(format_p3_event(6).unwrap().0.contains("护稳起身"));
        assert!(format_p4_event(3).unwrap().0.contains("弹弓"));
        assert!(format_p4_event(4).unwrap().0.contains("MACH"));
    }

    #[test]
    fn loot_fade_alpha_matches_12s_curve() {
        assert_eq!(loot_fade_alpha(None), 0.0);
        let now = Instant::now();
        assert!(loot_fade_alpha(Some(now - Duration::from_secs(2))) > 0.99);
        let fading = loot_fade_alpha(Some(now - Duration::from_millis(10500)));
        assert!(fading > 0.35 && fading < 0.65);
        assert_eq!(loot_fade_alpha(Some(now - Duration::from_secs(13))), 0.0);
    }

    #[test]
    fn ext_hud_packs_phase234_state_cleanly() {
        let mut rt = V5Runtime::default();
        rt.p2_status.dual_wield_active = 1;
        rt.cfg.perfect_aim = true;
        rt.p2_status.perfect_aim_hook_installed = 1;
        rt.p3_status.hostage_active = 1;
        rt.p3_status.hostage_hp_pct = 84;
        rt.p4_hud.super_enabled = 1;
        rt.p4_hud.super_state = 3;
        rt.p4_hud.super_mach = 1.42;
        let ext = build_ext_hud(&rt);
        assert_eq!(ext.dual_wield_active, 1);
        assert_eq!(ext.perfect_aim_active, 1);
        assert_eq!(ext.hostage_active, 1);
        assert_eq!(ext.hostage_hp_pct, 84);
        assert_eq!(ext.p4.super_state, 3);
        assert!(ext_hud_visible(&ext));
    }
}
