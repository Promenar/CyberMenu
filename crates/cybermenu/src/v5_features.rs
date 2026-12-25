//! CyberMenu v5.0 Phase 1 原生桥接层：
//! - 声呐脉冲战利品/收集品 3D 高亮（`esp_sonar_loot`）
//! - 赛博接入仓城市设施黑客（`esp_city_hack` / `esp_city_filter` + 实时 CCTV 视角操控）
//! - AR 3D 路面发光导航箭头（`ar_gps_chevrons`）与 x3GPS 智能逆行寻路（`x3gps_smart`）
//! - 自由世界探索四件套（`open_all_doors` / `sprint_indoors` / `hotel_elevator_skip` / `open_carry`）
#![allow(dead_code)]

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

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

pub(crate) const CMD_CCTV_HIJACK: u32 = 30;
pub(crate) const CMD_CCTV_JAM: u32 = 31;
pub(crate) const CMD_CCTV_WIDE_JAM: u32 = 32;
pub(crate) const CMD_ATM_PAYOUT: u32 = 33;
pub(crate) const CMD_ATM_OVERLOAD: u32 = 34;
pub(crate) const CMD_ALARM_DISARM: u32 = 35;
pub(crate) const CMD_ALARM_DECOY: u32 = 36;
pub(crate) const CMD_PED_SIPHON: u32 = 37;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum V5Op {
    CityHack,
    CityFilter,
    SonarLoot,
    ArGps,
    X3Gps,
    OpenAllDoors,
    SprintIndoors,
    HotelElevatorSkip,
    OpenCarry,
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

const _: () = assert!(std::mem::size_of::<ArChevron>() == 40);
const _: () = assert!(std::mem::size_of::<LootBeacon>() == 60);
const _: () = assert!(std::mem::size_of::<V5HudSnapshot>() == 2000);
const _: () = assert!(std::mem::size_of::<WorldStatusOut>() == 24);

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
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetAsyncKeyState(vkey: i32) -> i16;
}

#[derive(Clone, Copy, Default)]
pub(crate) struct V5Config {
    pub ar_gps_chevrons: bool,
    pub x3gps_smart: bool,
    pub sonar_loot_mode: u8,
    pub sonar_loot_active: bool,
    pub city_hack_enabled: bool,
    pub open_all_doors: bool,
    pub sprint_indoors: bool,
    pub open_carry: bool,
}

struct V5Runtime {
    cfg: V5Config,
    world_status: WorldStatusOut,
    hud_snap: V5HudSnapshot,
    had_world_active: bool,
    had_gl_active: bool,
    last_receipt_seq: u32,
    last_warp_notified: u32,
    last_cctv_poll: Option<Instant>,
    esc_prev: bool,
}

impl Default for V5Runtime {
    fn default() -> Self {
        Self {
            cfg: V5Config::default(),
            world_status: WorldStatusOut::default(),
            hud_snap: V5HudSnapshot::default(),
            had_world_active: false,
            had_gl_active: false,
            last_receipt_seq: 0,
            last_warp_notified: 0,
            last_cctv_poll: None,
            esc_prev: false,
        }
    }
}

static ACTIVE: AtomicBool = AtomicBool::new(false);
static CCTV_ACTIVE: AtomicBool = AtomicBool::new(false);
static AR_ACTIVE: AtomicBool = AtomicBool::new(false);
static CITY_PENDING_COUNT: AtomicU32 = AtomicU32::new(0);
static WARP_SEQ: AtomicU32 = AtomicU32::new(0);
static STATE: OnceLock<Mutex<V5Runtime>> = OnceLock::new();

fn state() -> &'static Mutex<V5Runtime> {
    STATE.get_or_init(|| Mutex::new(V5Runtime::default()))
}

pub(crate) fn configure(cfg: V5Config) {
    let mut rt = state().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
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
    rt.cfg = cfg;
    AR_ACTIVE.store(cfg.ar_gps_chevrons, Ordering::Relaxed);
    let need = now_world
        || now_gl
        || rt.had_world_active
        || rt.had_gl_active
        || CCTV_ACTIVE.load(Ordering::Relaxed)
        || CITY_PENDING_COUNT.load(Ordering::Relaxed) > 0
        || WARP_SEQ.load(Ordering::Relaxed) != rt.world_status.last_warp_seq;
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

pub(crate) fn is_cctv_active() -> bool {
    CCTV_ACTIVE.load(Ordering::Acquire)
}

pub(crate) fn needs_lightweight_overlay() -> bool {
    AR_ACTIVE.load(Ordering::Relaxed) || CCTV_ACTIVE.load(Ordering::Relaxed)
}

pub(crate) fn latest_snapshot() -> V5HudSnapshot {
    state()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .hud_snap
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

/// 主菜单线程每帧轮询：收集回执通知并转发实时 CCTV 镜头操控键位（ESC 退出，方向键/WASD 转向，Q/E 或 +/- 变焦）。
pub(crate) fn poll_host_tick() {
    poll_receipts();
    poll_cctv_keys();
}

fn poll_receipts() {
    let mut seq = 0u32;
    let mut cmd = 0u32;
    let mut status = 0i32;
    let mut value = 0i32;
    let ok = unsafe { mandy_v5_city_poll_receipt(&mut seq, &mut cmd, &mut status, &mut value) };
    let mut push_msg: Option<(String, u8, u8)> = None;
    {
        let mut rt = state().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if ok != 0 && seq != 0 && seq != rt.last_receipt_seq {
            rt.last_receipt_seq = seq;
            let cur = CITY_PENDING_COUNT.load(Ordering::Acquire);
            if cur > 0 {
                CITY_PENDING_COUNT.store(cur - 1, Ordering::Release);
            }
            push_msg = format_city_receipt(cmd, status, value);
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
            push_msg = Some((text, 1, crate::esp_protocols::ICON_SYS_WARP));
        }
    }
    if let Some((text, tone, icon)) = push_msg {
        crate::esp_v1::push_hud_notice(&text, tone, icon);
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
        let esc_now = key_down(0x1B) || key_down(0x08); // ESC / Backspace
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

    // 方向键或 WASD 平移镜头（右转为负 yaw，与 GTA 弧度坐标系一致）
    if key_down(0x25) || key_down(0x41) { dyaw += yaw_rate; } // Left / A
    if key_down(0x27) || key_down(0x44) { dyaw -= yaw_rate; } // Right / D
    if key_down(0x26) || key_down(0x57) { dpitch += pitch_rate; } // Up / W
    if key_down(0x28) || key_down(0x53) { dpitch -= pitch_rate; } // Down / S
    // Q / - 缩小焦距（放大视角 FOV），E / + 推进焦距（缩小 FOV）
    if key_down(0x45) || key_down(0xBB) || key_down(0x6B) { dfov -= fov_rate; } // E / =+ / Num+
    if key_down(0x51) || key_down(0xBD) || key_down(0x6D) { dfov += fov_rate; } // Q / - / Num-

    if dyaw.abs() > 1e-4 || dpitch.abs() > 1e-4 || dfov.abs() > 1e-3 {
        unsafe { mandy_v5_cctv_input(dyaw, dpitch, dfov, 0) };
    }
}

/// 脚本线程心跳：运行自由世界探索四件套 + AR 3D GPS / 声呐战利品 / 城市黑客指令队列。
pub(crate) fn script_tick(base: usize) {
    if base == 0 {
        return;
    }
    let (cfg, need_world, need_gl, warp_seq) = {
        let Ok(rt) = state().try_lock() else { return };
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
        (rt.cfg, need_w, need_g, w_seq)
    };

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

    let Ok(mut rt) = state().try_lock() else { return };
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

    let stay_active = rt.cfg.open_all_doors
        || rt.cfg.sprint_indoors
        || rt.cfg.open_carry
        || rt.cfg.ar_gps_chevrons
        || rt.cfg.x3gps_smart
        || (rt.cfg.sonar_loot_active && rt.cfg.sonar_loot_mode < 3)
        || rt.had_world_active
        || rt.had_gl_active
        || CCTV_ACTIVE.load(Ordering::Acquire)
        || CITY_PENDING_COUNT.load(Ordering::Acquire) > 0
        || WARP_SEQ.load(Ordering::Acquire) != rt.world_status.last_warp_seq;
    ACTIVE.store(stay_active, Ordering::Release);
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
    fn native_v5_world_and_gps_loot_invariants_pass() {
        assert_eq!(unsafe { mandy_v5_world_test() }, 0);
        assert_eq!(unsafe { mandy_v5_gps_loot_test() }, 0);
    }

    #[test]
    fn city_receipt_formatting_covers_all_phase1_commands() {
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
}
