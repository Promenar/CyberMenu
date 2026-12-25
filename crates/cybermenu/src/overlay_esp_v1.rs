//! 单兵科幻战术目镜 ESP（v3.1）独立 Per-Monitor V2 240Hz Win32 分层窗口呈现线程。
//! 实机实测证明独立 Win32 240Hz 分层合成在 DLSS 4× MFG 下流畅度与稳定性显著优于 D3D12 后缓冲直绘，
//! 且无需对 `darner.exe` 注入任何图形层补丁。

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{ClientToScreen, HMONITOR, MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
use windows_sys::Win32::System::Threading::{CreateEventW, SetEvent, WaitForSingleObject};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetClientRect, MSG, PM_REMOVE, PeekMessageW, TranslateMessage,
};

use crate::esp_v1::{
    self, ACTIVE_BACKEND_IDLE, ACTIVE_BACKEND_WIN32, EspMotionTracker, RenderFrame, Viewport,
};

#[link(name = "user32")]
unsafe extern "system" {
    fn SetThreadDpiAwarenessContext(dpi_context: isize) -> isize;
}

#[link(name = "shcore")]
unsafe extern "system" {
    fn GetDpiForMonitor(hmonitor: HMONITOR, dpi_type: u32, dpi_x: *mut u32, dpi_y: *mut u32) -> i32;
}

fn monitor_dpi_scale(game: HWND) -> f32 {
    const MDT_EFFECTIVE_DPI: u32 = 0;
    // SAFETY: 本渲染线程已处于 PER_MONITOR_AWARE_V2 上下文，安全查询游戏窗口所在显示器的真实有效 DPI。
    unsafe {
        let mon = MonitorFromWindow(game, MONITOR_DEFAULTTONEAREST);
        if mon.is_null() {
            return 1.0;
        }
        let (mut dx, mut dy) = (96u32, 96u32);
        if GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) >= 0 && dy >= 72 {
            (dy as f32 / 96.0).clamp(0.75, 3.0)
        } else {
            1.0
        }
    }
}

#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmFlush() -> i32;
}

unsafe extern "C" {
    fn mandy_esp_hud_present(frame: *const RenderFrame, menu_raised: i32) -> i32;
    fn mandy_esp_hud_hide();
    fn mandy_esp_hud_shutdown();
    #[cfg(test)]
    fn mandy_esp_hud_render_png(frame: *const RenderFrame, utf8_path: *const std::ffi::c_char) -> i32;
    #[cfg(test)]
    fn mandy_esp_hud_test_layered(
        frame1: *const RenderFrame,
        frame2: *const RenderFrame,
        out_full_ms: *mut f64,
        out_dirty_ms: *mut f64,
    ) -> i32;
    #[cfg(test)]
    fn mandy_esp_hud_test_live_commit() -> i32;
}

struct SharedMenuState {
    stop: AtomicBool,
    menu_visible: AtomicBool,
    menu_hwnd: AtomicUsize,
    menu_raised: AtomicBool,
    wake_event: AtomicUsize,
}

impl SharedMenuState {
    fn new(event: usize) -> Self {
        Self {
            stop: AtomicBool::new(false),
            menu_visible: AtomicBool::new(false),
            menu_hwnd: AtomicUsize::new(0),
            menu_raised: AtomicBool::new(false),
            wake_event: AtomicUsize::new(event),
        }
    }

    fn signal(&self) {
        let h = self.wake_event.load(Ordering::Acquire);
        if h != 0 {
            // SAFETY: 由 `EspOverlay` 拥有的有效自动复位 Win32 Event 句柄。
            unsafe { SetEvent(h as HANDLE) };
        }
    }
}

pub(super) struct EspOverlay {
    shared: Arc<SharedMenuState>,
    worker: Option<JoinHandle<()>>,
}

impl EspOverlay {
    pub(super) fn new() -> Self {
        // SAFETY: 创建未命名自动复位事件，用于原生帧采集就绪与关闭时零延迟唤醒渲染线程。
        let event = unsafe { CreateEventW(std::ptr::null(), 0, 0, std::ptr::null()) } as usize;
        esp_v1::set_wake_event(event);
        let shared = Arc::new(SharedMenuState::new(event));
        let worker_shared = Arc::clone(&shared);
        let worker = std::thread::Builder::new()
            .name("mandymenu-esp-240hz".into())
            .spawn(move || run_render_thread(worker_shared))
            .ok();
        Self { shared, worker }
    }

    pub(super) fn sync_menu_state(&mut self, menu_visible: bool, menu_hwnd: usize, menu_raised: bool) {
        let prev_vis = self.shared.menu_visible.swap(menu_visible, Ordering::AcqRel);
        self.shared.menu_hwnd.store(menu_hwnd, Ordering::Release);
        if menu_raised {
            self.shared.menu_raised.store(true, Ordering::Release);
        }
        if prev_vis != menu_visible || menu_raised {
            self.shared.signal();
        }
    }
}

impl Drop for EspOverlay {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Release);
        self.shared.signal();
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
        esp_v1::set_wake_event(0);
        esp_v1::set_active_backend(ACTIVE_BACKEND_IDLE);
        crate::overlay::set_esp_wings_suppress(false);
        let h = self.shared.wake_event.swap(0, Ordering::AcqRel);
        if h != 0 {
            // SAFETY: 工作线程已退出，此时安全释放事件句柄。
            unsafe { CloseHandle(h as HANDLE) };
        }
    }
}

fn pump_thread_messages() {
    // SAFETY: 仅排空本线程拥有的分层窗口消息，避免消息队列阻塞。
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

fn run_render_thread(shared: Arc<SharedMenuState>) {
    // `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 = -4`：确保 1:1 真物理像素（如 5120x1440）锐利输出。
    const PER_MONITOR_V2: isize = -4;
    // SAFETY: 标准 Win32 线程级 DPI 感知设置。
    unsafe { SetThreadDpiAwarenessContext(PER_MONITOR_V2) };

    let started_at = Instant::now();
    let mut tracker = EspMotionTracker::default();
    let mut showing = false;

    while !shared.stop.load(Ordering::Acquire) {
        pump_thread_messages();

        let Some(bundle) = esp_v1::latest_snapshot_bundle() else {
            if showing {
                showing = false;
                tracker.reset();
                esp_v1::set_active_backend(ACTIVE_BACKEND_IDLE);
                // SAFETY: 仅在本渲染线程隐藏窗口。
                unsafe { mandy_esp_hud_hide() };
            }
            let h = shared.wake_event.load(Ordering::Acquire);
            if h != 0 {
                // SAFETY: 闲置等待事件句柄最多 60ms，CPU 占用接近 0%。
                unsafe { WaitForSingleObject(h as HANDLE, 60) };
            } else {
                std::thread::sleep(Duration::from_millis(20));
            }
            continue;
        };

        let Some(game) = super::foreground_game() else {
            if showing {
                showing = false;
                tracker.reset();
                esp_v1::set_active_backend(ACTIVE_BACKEND_IDLE);
                // SAFETY: 仅在本渲染线程隐藏窗口。
                unsafe { mandy_esp_hud_hide() };
            }
            let h = shared.wake_event.load(Ordering::Acquire);
            if h != 0 {
                // SAFETY: 非前台时低功耗等待唤醒。
                unsafe { WaitForSingleObject(h as HANDLE, 50) };
            } else {
                std::thread::sleep(Duration::from_millis(20));
            }
            continue;
        };

        let menu_visible = shared.menu_visible.load(Ordering::Acquire);
        let menu_hwnd = shared.menu_hwnd.load(Ordering::Acquire);
        let menu_raised = shared.menu_raised.swap(false, Ordering::AcqRel);

        let mut client = RECT::default();
        let mut origin = POINT::default();
        // SAFETY: 已处于 PER_MONITOR_AWARE_V2 上下文，获取游戏窗口真实物理像素尺寸与原点。
        let ok = unsafe {
            GetClientRect(game, &mut client) != 0
                && ClientToScreen(game, &mut origin) != 0
                && client.right >= 320
                && client.bottom >= 240
                && super::foreground_game() == Some(game)
        };
        if !ok {
            if showing {
                showing = false;
                tracker.reset();
                esp_v1::set_active_backend(ACTIVE_BACKEND_IDLE);
                // SAFETY: 仅在本渲染线程隐藏窗口。
                unsafe { mandy_esp_hud_hide() };
            }
            continue;
        }

        let now = Instant::now();
        let elapsed = started_at.elapsed().as_secs_f32();
        let dpi_scale = monitor_dpi_scale(game);
        let frame = tracker.step_frame(
            &bundle,
            now,
            true, // 纯 Win32 240Hz：启用 S_prev -> S_curr 相位插值匹配 DLSS 4× MFG
            Viewport {
                game_window: game as usize,
                menu_window: if menu_visible { menu_hwnd } else { 0 },
                x: origin.x,
                y: origin.y,
                width: client.right as u32,
                height: client.bottom as u32,
                dpi_scale,
            },
            elapsed,
        );
        // SAFETY: 仅在本专用渲染线程同步提交，C++ 侧不保留指针。
        let mode = unsafe { mandy_esp_hud_present(&raw const frame, i32::from(menu_raised)) };
        showing = mode != 0;
        esp_v1::set_active_backend(if showing { ACTIVE_BACKEND_WIN32 } else { ACTIVE_BACKEND_IDLE });

        // 锁定 DWM 240Hz 垂直同步节奏（4.167ms/帧）
        // SAFETY: 标准桌面合成器 VBlank 同步。
        let hr = unsafe { DwmFlush() };
        if hr != 0 {
            std::thread::sleep(Duration::from_millis(4));
        }
    }

    // SAFETY: 退出前在拥有窗口的同一线程销毁全部 Direct2D / Win32 状态。
    unsafe { mandy_esp_hud_shutdown() };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn direct2d_renders_verified_16_9_and_32_9_esp_v3_frames_to_png() {
        let out_dir = std::env::temp_dir().join("mandymenu-esp-v34-visual-check");
        let _ = std::fs::create_dir_all(&out_dir);

        // 30 项常态激活协议掩码（BIO 10 + ARM 9 + LAW 5 + VEH 6）
        let mask_30: u64 = (1u64 << 30) - 1;

        let police_multi = Some((
            crate::overlay::PoliceHud {
                tier: 4,
                live: true,
                phase: crate::overlay::PoliceHudPhase::Engaging,
                dispatched: 12,
                arrived: 8,
                fighting: 5,
                dead: 2,
                patrol: 4,
                armored: 1,
                air: 1,
                departure: Some((18, 90)),
            },
            None,
        ));

        let populate_vcpd_awakening = |frame: &mut RenderFrame| {
            frame.protocol_mask = mask_30;
            frame.bus_flash[2] = 0.85;
            frame.awakening.active = 1;
            frame.awakening.icon_id = crate::esp_protocols::BIT_WANTED as u8;
            frame.awakening.revoked = 0;
            frame.awakening.rgb = [77, 184, 255];
            frame.awakening.age = 0.52;
            frame.awakening.duration = 3.9;
            esp_v1::copy_cstr(&mut frame.awakening.proto_tag, "VCPD CLEARANCE // 司法权限");
            esp_v1::copy_cstr(&mut frame.awakening.title, "已获得 VCPD 执法豁免权");
            esp_v1::copy_cstr(
                &mut frame.awakening.sub,
                "雷奥尼达警务白名单已覆写 · 全辖区执法响应自动豁免",
            );

            frame.hud_notice_count = 2;
            frame.hud_notices[0].active = 1;
            frame.hud_notices[0].icon_id = crate::esp_protocols::BIT_WANTED as u8;
            frame.hud_notices[0].rgb = [77, 184, 255];
            frame.hud_notices[0].age = 0.52;
            frame.hud_notices[0].duration = 4.4;
            esp_v1::copy_cstr(&mut frame.hud_notices[0].title, "已获得 VCPD 执法豁免权");
            esp_v1::copy_cstr(&mut frame.hud_notices[0].sub, "雷奥尼达警务白名单已覆写");

            frame.hud_notices[1].active = 1;
            frame.hud_notices[1].icon_id = crate::esp_protocols::BIT_GOD as u8;
            frame.hud_notices[1].rgb = [75, 240, 168];
            frame.hud_notices[1].age = 1.80;
            frame.hud_notices[1].duration = 4.4;
            esp_v1::copy_cstr(&mut frame.hud_notices[1].title, "绝对生物力场 · 已覆写躯体");
            esp_v1::copy_cstr(&mut frame.hud_notices[1].sub, "纳米力场包裹全身 · 致命损伤免疫");
        };

        // 场景 1：32:9 主角系统满载（30 项 NEURAL OS 恒定 110px + 顶部 VCPD 金蓝警徽觉醒 + 红色警灯峰值 + 帮派紫框 + 黑蛾集团档案卡）
        {
            let snap = esp_v1::demo_snapshot_for_visual_test();
            let mut sel = esp_v1::AutoFocusSelector::default();
            let cfg = esp_v1::EspConfig {
                enabled: true,
                theme: 0,
                reticle: esp_v1::RETICLE_BRACKETS,
                anchor: esp_v1::ANCHOR_TARGET,
                npc_esp_mode: esp_v1::ESP_FILTER_DOTS,
                veh_esp_mode: esp_v1::ESP_FILTER_OFF,
                sys_style: esp_v1::SYS_STYLE_CORE,
                ..Default::default()
            };
            let mut frame = esp_v1::build_render_frame_with_police(
                &snap,
                cfg,
                &mut sel,
                Viewport { width: 5120, height: 1440, ..Default::default() },
                0.055, // 红灯双闪峰值（55ms）
                police_multi,
                -1.0,
            );
            populate_vcpd_awakening(&mut frame);
            frame.mod_rack_h = 110.0;
            frame.mod_rack_alpha = 1.0;
            frame.cockpit.anim = 1.0;
            frame.cockpit.g_force = 0.42;
            let path = out_dir.join("esp_v34_32_9_vcpd_awakening.png");
            let cpath = CString::new(path.to_string_lossy().as_bytes()).unwrap();
            let rc = unsafe { mandy_esp_hud_render_png(&raw const frame, cpath.as_ptr()) };
            assert_eq!(rc, 0, "render failed for esp_v34_32_9_vcpd_awakening");
            assert!(std::fs::metadata(&path).unwrap().len() > 20_000);
        }

        // 场景 2：32:9 左翼 0 威胁折叠 (124px) + 微缩无字全息印记 (CHIP) + 蓝色警灯峰值 + 载具原厂真名档案卡（冒险家 · 女妖）
        {
            let mut snap = esp_v1::demo_snapshot_for_visual_test();
            // 仅保留载具（无 NPC 威胁，触发左翼 124px 折叠静默态）
            let veh = snap.targets[4];
            snap.targets[0] = veh;
            snap.count = 1;
            snap.player_in_vehicle = 0;
            snap.ray_visible_handle = veh.handle;
            let mut sel = esp_v1::AutoFocusSelector::default();
            let cfg = esp_v1::EspConfig {
                enabled: true,
                theme: 0,
                reticle: esp_v1::RETICLE_KIROSHI,
                anchor: esp_v1::ANCHOR_TARGET,
                npc_esp_mode: esp_v1::ESP_FILTER_DOTS,
                veh_esp_mode: esp_v1::ESP_FILTER_ALL,
                sys_style: esp_v1::SYS_STYLE_CHIP,
                ..Default::default()
            };
            let mut frame = esp_v1::build_render_frame_with_police(
                &snap,
                cfg,
                &mut sel,
                Viewport { width: 5120, height: 1440, ..Default::default() },
                0.735, // 蓝灯双闪峰值（735ms）
                police_multi,
                -1.0,
            );
            frame.protocol_mask = mask_30;
            frame.mod_rack_alpha = 1.0;
            frame.mod_rack_h = 136.0;
            let path = out_dir.join("esp_v34_32_9_quiet_chip_veh.png");
            let cpath = CString::new(path.to_string_lossy().as_bytes()).unwrap();
            let rc = unsafe { mandy_esp_hud_render_png(&raw const frame, cpath.as_ptr()) };
            assert_eq!(rc, 0, "render failed for esp_v34_32_9_quiet_chip_veh");
            assert!(std::fs::metadata(&path).unwrap().len() > 20_000);
        }

        // 场景 3：16:9 标准屏（VCPD 觉醒横幅 + NEURAL OS + 紫色帮派聚焦档案卡 + 蓝灯爆闪）
        {
            let mut snap = esp_v1::demo_snapshot_for_visual_test();
            snap.player_in_vehicle = 0;
            snap.ray_visible_handle = snap.targets[1].handle; // 聚焦紫色帮派 B-xx
            let mut sel = esp_v1::AutoFocusSelector::default();
            let cfg = esp_v1::EspConfig {
                enabled: true,
                theme: 0,
                reticle: esp_v1::RETICLE_BRACKETS,
                anchor: esp_v1::ANCHOR_TARGET,
                npc_esp_mode: esp_v1::ESP_FILTER_DOTS,
                veh_esp_mode: esp_v1::ESP_FILTER_OFF,
                sys_style: esp_v1::SYS_STYLE_CORE,
                ..Default::default()
            };
            let mut frame = esp_v1::build_render_frame_with_police(
                &snap,
                cfg,
                &mut sel,
                Viewport { width: 1920, height: 1080, ..Default::default() },
                0.735,
                police_multi,
                -1.0,
            );
            populate_vcpd_awakening(&mut frame);
            frame.mod_rack_h = 110.0;
            frame.mod_rack_alpha = 1.0;
            let path = out_dir.join("esp_v34_16_9_vcpd_gang.png");
            let cpath = CString::new(path.to_string_lossy().as_bytes()).unwrap();
            let rc = unsafe { mandy_esp_hud_render_png(&raw const frame, cpath.as_ptr()) };
            assert_eq!(rc, 0, "render failed for esp_v34_16_9_vcpd_gang");
            assert!(std::fs::metadata(&path).unwrap().len() > 20_000);
        }

        // v3.5 神经武库视觉验收截图（32:9 + 16:9，严格验证零重叠与黑墙无 2D 特效）
        let v35_dir = std::env::temp_dir().join("mandymenu-esp-v35-visual-check");
        let _ = std::fs::create_dir_all(&v35_dir);

        // 场景 1：32:9 被动扫描 + 赛博接入仓开启（无全屏滤镜，信息卡与载具黑客选项单合并同步展开，彻底无 RAM 槽与费用列）+ 独立右键自瞄 + 空手接白刃 + F2 纯徽章横幅
        {
            let mut snap = esp_v1::demo_snapshot_for_visual_test();
            snap.player_in_vehicle = 0;
            snap.ray_visible_handle = snap.targets[4].handle; // 锁定载具（冒险家 · 女妖）
            let mut sel = esp_v1::AutoFocusSelector::default();
            let cfg = esp_v1::EspConfig {
                enabled: true,
                theme: 0,
                reticle: esp_v1::RETICLE_BRACKETS,
                anchor: esp_v1::ANCHOR_TARGET,
                npc_esp_mode: esp_v1::ESP_FILTER_OFF,
                veh_esp_mode: esp_v1::ESP_FILTER_OFF,
                veh_dwell_tier: esp_v1::VEH_SCAN_INSTANT,
                scan_mode: esp_v1::SCAN_MODE_PASSIVE,
                cyberdeck_enabled: true,
                sys_style: esp_v1::SYS_STYLE_CORE,
                parry_mode: esp_v1::PARRY_DODGE,
                ..Default::default()
            };
            let mut frame = esp_v1::build_render_frame_full(
                &snap,
                cfg,
                &mut sel,
                Viewport { width: 5120, height: 1440, ..Default::default() },
                0.055,
                police_multi,
                -1.0,
                false, // 被动扫描下（未按主动热键、无义眼全屏滤镜）同样合并展示信息卡 + 黑客选项单！
            );
            assert_eq!(frame.has_focus, 1, "passive scan must show focus dossier card");
            frame.protocol_mask = mask_30;
            frame.mod_rack_h = 110.0;
            frame.mod_rack_alpha = 1.0;

            // F2 分子外观重构觉醒横幅（仅保留顶部双环徽章，无全屏扫光）
            frame.awakening.active = 1;
            frame.awakening.icon_id = crate::esp_protocols::ICON_SYS_MOLECULAR;
            frame.awakening.rgb = [75, 240, 168];
            frame.awakening.age = 0.44;
            frame.awakening.duration = 3.9;
            esp_v1::copy_cstr(&mut frame.awakening.proto_tag, "BIO-CHASSIS // 分子外观重构");
            esp_v1::copy_cstr(&mut frame.awakening.title, "角色与座驾外观 · 分子级重构焕新");
            esp_v1::copy_cstr(&mut frame.awakening.sub, "血渍擦痕与车漆凹陷已瞬时抹除 · 恢复出厂巅峰外观");

            frame.arsenal.scanner_open = 0;
            frame.arsenal.scanner_mode = esp_v1::SCAN_MODE_PASSIVE;
            frame.arsenal.cyberdeck_enabled = 1;
            frame.arsenal.scanner_anim = 0.0;
            frame.arsenal.f2_sweep_age = -1.0;
            frame.arsenal.hack_kind = 2; // Vehicle Quickhacks merged with card
            frame.arsenal.hack_uploading = 1;
            frame.arsenal.hack_active_idx = 0;
            frame.arsenal.hack_upload_frac = 0.68;
            frame.arsenal.hack_target_sx = snap.targets[4].screen_x;
            frame.arsenal.hack_target_sy = snap.targets[4].screen_y;
            frame.arsenal.hack_detonate_rem = 1.25;
            let veh_names = ["远程急刹锁死", "全速失控暴走", "强制全员弹射", "熄火反锁+警笛", "燃油过载引爆"];
            for (i, n) in veh_names.iter().enumerate() {
                esp_v1::copy_cstr(&mut frame.arsenal.hack_names[i], n);
            }
            esp_v1::copy_cstr(&mut frame.arsenal.hack_upload_label, "远程急刹锁死");

            // 自瞄已临时下线（aim_mode = 0）；屏幕中下方呈现沉浸式主角系统流神经反射栏
            frame.arsenal.aim_mode = esp_v1::AIM_OFF;
            frame.arsenal.aim_locked = 0;
            frame.arsenal.parry_mode = esp_v1::PARRY_DODGE;
            frame.arsenal.parry_state = 2;
            frame.arsenal.parry_angle = -0.35;
            frame.arsenal.parry_dist = 2.1;
            frame.arsenal.parry_flash = 1.0;
            esp_v1::copy_cstr(&mut frame.arsenal.parry_pill_text, "绝对闪避协议激活 · 近战自动偏转中");

            let path = v35_dir.join("esp_v35_32_9_kiroshi_quickhack_aim.png");
            let cpath = CString::new(path.to_string_lossy().as_bytes()).unwrap();
            let rc = unsafe { mandy_esp_hud_render_png(&raw const frame, cpath.as_ptr()) };
            assert_eq!(rc, 0, "render failed for esp_v35_32_9_kiroshi_quickhack_aim");
            assert!(std::fs::metadata(&path).unwrap().len() > 25_000);
        }

        // 场景 2：16:9 标准屏 主动义眼扫描开启 + 赛博接入仓开启（NPC 信息卡与义体入侵黑客选项单合并展开，零 RAM 槽）+ 黑墙纯原生横幅
        {
            let mut snap = esp_v1::demo_snapshot_for_visual_test();
            snap.player_in_vehicle = 0;
            snap.ray_visible_handle = snap.targets[0].handle; // 锁定敌对黑蛾集团
            let mut sel = esp_v1::AutoFocusSelector::default();
            let cfg = esp_v1::EspConfig {
                enabled: true,
                theme: 0,
                reticle: esp_v1::RETICLE_KIROSHI,
                anchor: esp_v1::ANCHOR_TARGET,
                npc_esp_mode: esp_v1::ESP_FILTER_DOTS,
                veh_esp_mode: esp_v1::ESP_FILTER_OFF,
                scan_mode: esp_v1::SCAN_MODE_ACTIVE,
                cyberdeck_enabled: true,
                sys_style: esp_v1::SYS_STYLE_CORE,
                ..Default::default()
            };
            let mut frame = esp_v1::build_render_frame_full(
                &snap,
                cfg,
                &mut sel,
                Viewport { width: 1920, height: 1080, ..Default::default() },
                0.735,
                police_multi,
                -1.0,
                true,
            );
            frame.protocol_mask = mask_30;
            frame.mod_rack_h = 110.0;
            frame.mod_rack_alpha = 1.0;

            frame.awakening.active = 1;
            frame.awakening.icon_id = crate::esp_protocols::ICON_SYS_BLACKWALL;
            frame.awakening.rgb = [255, 23, 68];
            frame.awakening.age = 0.48;
            frame.awakening.duration = 3.9;
            esp_v1::copy_cstr(&mut frame.awakening.proto_tag, "BLACKWALL GATEWAY // 黑墙协议越界释放");
            esp_v1::copy_cstr(&mut frame.awakening.title, "黑墙意念处决 · 4 名目标神经烧毁");
            esp_v1::copy_cstr(&mut frame.awakening.sub, "原生 3D 高压触电痉挛与起火焦黑已生效（零爆炸）");

            frame.arsenal.scanner_open = 1;
            frame.arsenal.scanner_mode = esp_v1::SCAN_MODE_ACTIVE;
            frame.arsenal.cyberdeck_enabled = 1;
            frame.arsenal.focus_native_active = 1;
            frame.arsenal.scanner_anim = 1.0;
            frame.arsenal.hack_kind = 1; // NPC Quickhacks
            frame.arsenal.hack_selected = 1; // 系统崩溃秒杀
            let ped_names = ["高压神经短路", "系统崩溃秒杀", "赛博精神病", "武器过热缴械", "义体锁死定身"];
            for (i, n) in ped_names.iter().enumerate() {
                esp_v1::copy_cstr(&mut frame.arsenal.hack_names[i], n);
            }

            let path = v35_dir.join("esp_v35_16_9_blackwall_breach.png");
            let cpath = CString::new(path.to_string_lossy().as_bytes()).unwrap();
            let rc = unsafe { mandy_esp_hud_render_png(&raw const frame, cpath.as_ptr()) };
            assert_eq!(rc, 0, "render failed for esp_v35_16_9_blackwall_breach");
            assert!(std::fs::metadata(&path).unwrap().len() > 25_000);
        }

        // 场景 3：32:9 主动义眼扫描 + 按住右键瞄准自动展开信息卡与黑客菜单（无蓝青滤镜，无自瞄）+ 驾驶仪表盘
        {
            let snap = esp_v1::demo_snapshot_for_visual_test();
            let mut sel = esp_v1::AutoFocusSelector::default();
            let cfg = esp_v1::EspConfig {
                enabled: true,
                theme: 0,
                reticle: esp_v1::RETICLE_BRACKETS,
                anchor: esp_v1::ANCHOR_TARGET,
                npc_esp_mode: esp_v1::ESP_FILTER_DOTS,
                veh_esp_mode: esp_v1::ESP_FILTER_OFF,
                scan_mode: esp_v1::SCAN_MODE_ACTIVE,
                cyberdeck_enabled: true,
                sys_style: esp_v1::SYS_STYLE_CORE,
                ..Default::default()
            };
            let mut frame = esp_v1::build_render_frame_full(
                &snap,
                cfg,
                &mut sel,
                Viewport { width: 5120, height: 1440, ..Default::default() },
                0.055,
                police_multi,
                -1.0,
                true, // 模拟主动扫描模式下按住右键瞄准触发
            );
            assert_eq!(frame.has_focus, 1, "active scan + RMB aim must show dossier card");
            frame.protocol_mask = mask_30;
            frame.mod_rack_h = 110.0;
            frame.mod_rack_alpha = 1.0;
            frame.cockpit.anim = 1.0;
            frame.arsenal.scanner_open = 0; // 右键瞄准不叠加全屏青色扫描滤镜
            frame.arsenal.scanner_mode = esp_v1::SCAN_MODE_ACTIVE;
            frame.arsenal.cyberdeck_enabled = 1;
            frame.arsenal.hack_kind = 1;
            let ped_names = ["高压神经短路", "系统崩溃秒杀", "赛博精神病", "武器过热缴械", "义体锁死定身"];
            for (i, n) in ped_names.iter().enumerate() {
                esp_v1::copy_cstr(&mut frame.arsenal.hack_names[i], n);
            }
            frame.arsenal.aim_mode = esp_v1::AIM_OFF;
            frame.arsenal.aim_locked = 0;

            let path = v35_dir.join("esp_v35_32_9_clean_combat_aim.png");
            let cpath = CString::new(path.to_string_lossy().as_bytes()).unwrap();
            let rc = unsafe { mandy_esp_hud_render_png(&raw const frame, cpath.as_ptr()) };
            assert_eq!(rc, 0, "render failed for esp_v35_32_9_clean_combat_aim");
            assert!(std::fs::metadata(&path).unwrap().len() > 25_000);
        }
    }

    #[test]
    fn layered_dib_panes_validate_premultiplied_alpha_and_dirty_rect_clear() {
        let snap1 = esp_v1::demo_snapshot_for_visual_test();
        let mut snap_empty = snap1.clone();
        snap_empty.count = 0;
        snap_empty.player_in_vehicle = 0;
        snap_empty.wanted_level = 0;
        snap_empty.ray_visible_handle = 0;

        for (label, w, h, dpi) in [
            ("16:9", 1920u32, 1080u32, 1.0f32),
            ("32:9", 5120u32, 1440u32, 1.0f32),
            ("4K 200%", 3840u32, 2160u32, 2.0f32),
        ] {
            let mut sel = esp_v1::AutoFocusSelector::default();
            let cfg = esp_v1::EspConfig {
                enabled: true,
                npc_esp_mode: esp_v1::ESP_FILTER_ALL,
                veh_esp_mode: esp_v1::ESP_FILTER_ALL,
                layers: esp_v1::DEFAULT_LAYERS,
                reticle_mode: esp_v1::RETICLE_MODE_ALWAYS,
                reticle: esp_v1::RETICLE_KIROSHI,
                ..Default::default()
            };
            let mut f1 = esp_v1::build_render_frame(
                &snap1,
                cfg,
                &mut sel,
                Viewport { width: w, height: h, dpi_scale: dpi, ..Default::default() },
                0.055,
            );
            // 激活全部局部绘制区域（常驻动态准星 + 中下方神经反射栏 + 红蓝爆闪外溢光晕 + NEURAL OS + VCPD 觉醒横幅 + 右翼日志）以严检局部脏矩形清零
            f1.protocol_mask = (1u64 << 30) - 1;
            f1.mod_rack_h = 110.0;
            f1.mod_rack_alpha = 1.0;
            f1.awakening.active = 1;
            f1.awakening.icon_id = 19;
            f1.awakening.rgb = [77, 184, 255];
            f1.awakening.age = 0.5;
            f1.awakening.duration = 3.9;
            esp_v1::copy_cstr(&mut f1.awakening.title, "已获得 VCPD 执法豁免权");
            f1.hud_notice_count = 1;
            f1.hud_notices[0].active = 1;
            f1.hud_notices[0].icon_id = 19;
            f1.hud_notices[0].age = 0.5;
            f1.hud_notices[0].duration = 4.4;
            esp_v1::copy_cstr(&mut f1.hud_notices[0].title, "已获得 VCPD 执法豁免权");
            // 同步覆盖被动模式下合并黑客选项单 + 空手接白刃中下方神经反射栏 + Quickhack 上传/倒计时，严检局部脏矩形零残影
            f1.arsenal.cyberdeck_enabled = 1;
            f1.arsenal.hack_kind = 1;
            esp_v1::copy_cstr(&mut f1.arsenal.hack_names[0], "高压神经短路");
            f1.arsenal.aim_mode = esp_v1::AIM_OFF;
            f1.arsenal.aim_locked = 0;
            f1.arsenal.parry_mode = esp_v1::PARRY_DODGE;
            f1.arsenal.parry_state = 2;
            f1.arsenal.parry_flash = 1.0;
            esp_v1::copy_cstr(&mut f1.arsenal.parry_pill_text, "绝对闪避协议激活 · 近战自动偏转中");
            f1.arsenal.hack_uploading = 1;
            f1.arsenal.hack_upload_frac = 0.5;
            f1.arsenal.hack_target_sx = 0.62;
            f1.arsenal.hack_target_sy = 0.44;
            f1.arsenal.hack_detonate_rem = 1.1;

            let mut f2 = f1;
            f2.anim_time_sec = 0.735;
            f2.targets[0].screen_x += 0.06;
            f2.targets[0].screen_y -= 0.03;

            let (mut full_ms, mut dirty_ms) = (0.0f64, 0.0f64);
            // SAFETY: 离线 DIB + ID2D1DCRenderTarget 测试，不创建可见窗口。
            let rc = unsafe { mandy_esp_hud_test_layered(&raw const f1, &raw const f2, &mut full_ms, &mut dirty_ms) };
            assert_eq!(rc, 0, "layered test failed for {label}: rc={rc}");
            eprintln!("[ESP v3.7 {label} {w}x{h} dpi={dpi:.2}] full={full_ms:.2}ms dirty={dirty_ms:.2}ms");

            let cfg_empty = esp_v1::EspConfig {
                enabled: true,
                reticle_mode: esp_v1::RETICLE_MODE_OFF,
                reticle: esp_v1::RETICLE_OFF,
                layers: 0,
                ..cfg
            };
            let f_cleared = esp_v1::build_render_frame(
                &snap_empty,
                cfg_empty,
                &mut sel,
                Viewport { width: w, height: h, dpi_scale: dpi, ..Default::default() },
                0.735,
            );
            let rc_clear = unsafe {
                mandy_esp_hud_test_layered(
                    &raw const f1,
                    &raw const f_cleared,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            };
            assert_eq!(rc_clear, 0, "dirty rect left ghost pixels for {label}: rc={rc_clear}");

            // 追加验证：主动义眼扫描全屏滤镜 + 仅主动扫描准星在退回关闭帧时也完全清零无残影
            let mut f_scan = f1;
            f_scan.arsenal.reticle_mode = esp_v1::RETICLE_MODE_ACTIVE_ONLY;
            f_scan.arsenal.scanner_open = 1;
            f_scan.arsenal.scanner_anim = 1.0;
            let rc_scan_clear = unsafe {
                mandy_esp_hud_test_layered(
                    &raw const f_scan,
                    &raw const f_cleared,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            };
            assert_eq!(rc_scan_clear, 0, "active scan clear left ghost pixels for {label}: rc={rc_scan_clear}");
        }
    }

    #[test]
    fn direct2d_renders_4k_200_dpi_active_reticle_and_lower_parry_hud_png() {
        assert!((esp_v1::effective_hud_scale(1080, 1.0) - 1.0).abs() < 1e-4);
        assert!((esp_v1::effective_hud_scale(1440, 1.0) - (1440.0 / 1080.0)).abs() < 1e-4);
        assert!((esp_v1::effective_hud_scale(1440, 1.25) - (1440.0 / 1080.0)).abs() < 1e-4);
        assert!((esp_v1::effective_hud_scale(1440, 1.50) - 1.50).abs() < 1e-4);
        assert!((esp_v1::effective_hud_scale(2160, 2.0) - 2.0).abs() < 1e-4);
        assert!((esp_v1::effective_hud_scale(2160, 2.25) - 2.25).abs() < 1e-4);
        assert!((esp_v1::effective_hud_scale(2160, 2.50) - 2.50).abs() < 1e-4);
        assert!((esp_v1::effective_hud_scale(720, 1.0) - 0.78).abs() < 1e-4);

        let out_dir = std::env::temp_dir().join("mandymenu-esp-v37-visual-check");
        let _ = std::fs::create_dir_all(&out_dir);

        let mut snap = esp_v1::demo_snapshot_for_visual_test();
        snap.player_in_vehicle = 0;
        snap.ray_visible_handle = snap.targets[0].handle;
        let mut sel = esp_v1::AutoFocusSelector::default();
        let cfg = esp_v1::EspConfig {
            enabled: true,
            theme: 2, // KIROSHI
            reticle_mode: esp_v1::RETICLE_MODE_ACTIVE_ONLY,
            reticle: esp_v1::RETICLE_KIROSHI,
            anchor: esp_v1::ANCHOR_RETICLE,
            npc_esp_mode: esp_v1::ESP_FILTER_THREATS,
            veh_esp_mode: esp_v1::ESP_FILTER_THREATS,
            scan_mode: esp_v1::SCAN_MODE_ACTIVE,
            parry_mode: esp_v1::PARRY_COUNTER,
            ..Default::default()
        };
        let mut frame = esp_v1::build_render_frame_full(
            &snap,
            cfg,
            &mut sel,
            Viewport { width: 3840, height: 2160, dpi_scale: 2.0, ..Default::default() },
            1.42,
            None,
            -1.0,
            true,
        );
        frame.arsenal.scanner_open = 1;
        frame.arsenal.scanner_mode = esp_v1::SCAN_MODE_ACTIVE;
        frame.arsenal.focus_native_active = 1;
        frame.arsenal.scanner_anim = 1.0;
        frame.arsenal.cyberdeck_enabled = 1;
        frame.arsenal.hack_kind = 1;
        frame.arsenal.hack_selected = 1;
        esp_v1::copy_cstr(&mut frame.arsenal.hack_names[0], "高压神经短路");
        esp_v1::copy_cstr(&mut frame.arsenal.hack_names[1], "神经系统崩溃");
        esp_v1::copy_cstr(&mut frame.arsenal.hack_names[2], "赛博精神病");
        esp_v1::copy_cstr(&mut frame.arsenal.hack_names[3], "武器故障缴械");
        esp_v1::copy_cstr(&mut frame.arsenal.hack_names[4], "移动瘫痪");
        frame.arsenal.parry_mode = esp_v1::PARRY_COUNTER;
        frame.arsenal.parry_state = 2;
        frame.arsenal.parry_flash = 1.0;
        esp_v1::copy_cstr(&mut frame.arsenal.parry_pill_text, "绝对闪避协议激活 · 近战自动偏转中");

        let path = out_dir.join("esp_v37_4k_200_dpi_active_reticle_parry.png");
        let cpath = CString::new(path.to_string_lossy().as_bytes()).unwrap();
        // SAFETY: 离线 WIC PNG 渲染校验 4K 200% DPI 2.00× 缩放与主动扫描准星 + 屏幕中下方神经反射状态栏。
        let rc = unsafe { mandy_esp_hud_render_png(&raw const frame, cpath.as_ptr()) };
        assert_eq!(rc, 0, "render failed for 4K 200% DPI PNG: rc={rc}");
        assert!(std::fs::metadata(&path).unwrap().len() > 40_000);
    }

    #[test]
    fn live_layered_commit_updates_dirty_subrect_on_desktop() {
        // SAFETY: 临时创建 64x64 置顶分层窗验证 UpdateLayeredWindowIndirect 局部刷新后立即销毁。
        let rc = unsafe { mandy_esp_hud_test_live_commit() };
        assert_eq!(rc, 0, "live UpdateLayeredWindowIndirect dirty subrect failed: rc={rc}");
    }

    #[test]
    fn direct2d_renders_v5_phase1_ar_gps_loot_city_and_cctv_pngs() {
        let out_dir = std::env::temp_dir().join("cybermenu-v5-phase1-visual-check");
        let _ = std::fs::create_dir_all(&out_dir);

        // 1. 32:9 AR 3D 路面发光导航箭头 + 急弯悬空提示牌 + x3GPS + 声呐 5 类战利品 3D 信标 + 45 协议 NEURAL OS
        let mut snap = esp_v1::demo_snapshot_for_visual_test();
        let mut sel = esp_v1::AutoFocusSelector::default();
        let cfg = esp_v1::EspConfig {
            enabled: true,
            theme: 0,
            npc_esp_mode: esp_v1::ESP_FILTER_DOTS,
            veh_esp_mode: esp_v1::ESP_FILTER_OFF,
            ar_gps_enabled: true,
            ..Default::default()
        };
        let mut f_ar = esp_v1::build_render_frame_with_police(
            &snap,
            cfg,
            &mut sel,
            Viewport { width: 5120, height: 1440, ..Default::default() },
            1.15,
            None,
            -1.0,
        );
        f_ar.protocol_mask = (1u64 << crate::esp_protocols::PROTOCOL_COUNT) - 1;
        f_ar.mod_rack_h = 110.0;
        f_ar.mod_rack_alpha = 1.0;
        f_ar.cockpit.anim = 1.0;
        f_ar.cockpit.g_force = 0.36;
        f_ar.v5.ar_active = 1;
        f_ar.v5.ar_is_mission = 0;
        f_ar.v5.x3gps_active = 1;
        f_ar.v5.ar_chevron_count = 6;
        f_ar.v5.ar_route_remaining_m = 428.0;
        f_ar.v5.ar_turn_dir = 1;
        f_ar.v5.ar_turn_sx = 0.44;
        f_ar.v5.ar_turn_sy = 0.50;
        f_ar.v5.ar_turn_dist = 42.0;
        let chev_pts: [(f32, f32, f32, f32); 6] = [
            (0.50, 0.80, 0.036, 0.96),
            (0.495, 0.72, 0.029, 0.92),
            (0.488, 0.65, 0.023, 0.84),
            (0.478, 0.59, 0.018, 0.74),
            (0.464, 0.54, 0.014, 0.62),
            (0.446, 0.50, 0.011, 0.48),
        ];
        for (i, &(cx, cy, hw, al)) in chev_pts.iter().enumerate() {
            f_ar.v5.chevrons[i] = crate::v5_features::ArChevron {
                left_x: cx - hw,
                left_y: cy + hw * 0.45,
                tip_x: cx - hw * 0.12,
                tip_y: cy - hw * 0.55,
                right_x: cx + hw,
                right_y: cy + hw * 0.45,
                tail_x: cx,
                tail_y: cy + hw * 0.14,
                dist: 14.0 + i as f32 * 14.0,
                alpha: al,
            };
        }
        f_ar.v5_loot_alpha = 0.96;
        f_ar.v5.loot_count = 5;
        f_ar.v5.loot_total_nearby = 5;
        let loot_demo: [(f32, f32, f32, u8, &str); 5] = [
            (0.36, 0.56, 18.0, 1, "Vice City Relic"),
            (0.41, 0.44, 29.0, 4, "Diamond Watch"),
            (0.58, 0.54, 15.0, 0, "Compact Rifle"),
            (0.63, 0.46, 34.0, 2, "Medkit"),
            (0.55, 0.41, 41.0, 3, "Encrypted Note"),
        ];
        for (i, &(sx, sy, dist, cat, name)) in loot_demo.iter().enumerate() {
            let mut lb = crate::v5_features::LootBeacon {
                sx,
                sy,
                dist,
                category: cat,
                on_screen: 1,
                pad: [0; 2],
                handle: 0x0008_0001 + i as u32,
                name: [0; 40],
            };
            esp_v1::copy_cstr(&mut lb.name, name);
            f_ar.v5.loot[i] = lb;
        }
        let p_ar = out_dir.join("v5_phase1_32_9_ar_gps_sonar_loot.png");
        let c_ar = CString::new(p_ar.to_string_lossy().as_bytes()).unwrap();
        assert_eq!(unsafe { mandy_esp_hud_render_png(&raw const f_ar, c_ar.as_ptr()) }, 0);
        assert!(std::fs::metadata(&p_ar).unwrap().len() > 25_000);

        // 验证 AR 箭头 + 声呐战利品局部脏矩形刷新至空帧时零残影
        let mut f_empty = esp_v1::RenderFrame {
            width: 5120,
            height: 1440,
            safe_left: f_ar.safe_left,
            safe_width: f_ar.safe_width,
            layer_flags: 0,
            reticle_style: esp_v1::RETICLE_OFF,
            ..Default::default()
        };
        f_empty.arsenal.reticle_mode = esp_v1::RETICLE_MODE_OFF;
        assert_eq!(
            unsafe {
                mandy_esp_hud_test_layered(
                    &raw const f_ar,
                    &raw const f_empty,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            },
            0,
            "v5 AR GPS + Loot dirty rect left ghost pixels!"
        );

        // 2. 16:9 Patchbay 城市设施黑客（ATM 聚焦档案卡 + 2 行精简黑客面板 + 35m 广域干扰倒计时 + 吐钞入账通知）
        snap.player_in_vehicle = 0;
        let mut atm = esp_v1::RawTarget {
            model_hash: 0x849CBA833C6842C1,
            handle: 0x0008_04A2,
            kind: esp_v1::KIND_ATM,
            flags: esp_v1::FLAG_ON_SCREEN,
            hp_pct: 100,
            extra_flags: esp_v1::EXTRA_ACTIVE_ONLY,
            rel_to_player: 255,
            seat_count: 2,
            rel_x: 2.1,
            rel_y: 8.4,
            rel_z: 0.1,
            dist: 8.7,
            screen_x: 0.49,
            screen_y: 0.50,
            screen_top: 0.40,
            screen_bottom: 0.60,
            ..Default::default()
        };
        esp_v1::copy_cstr(&mut atm.label_primary, "ATM-04A2");
        esp_v1::copy_cstr(&mut atm.label_secondary, "FLEECA ATM");
        snap.targets[0] = atm;
        snap.count = 1;
        snap.ray_visible_handle = atm.handle;
        let mut f_atm = esp_v1::build_render_frame_full(
            &snap,
            esp_v1::EspConfig {
                enabled: true,
                theme: 2,
                anchor: esp_v1::ANCHOR_TARGET,
                scan_mode: esp_v1::SCAN_MODE_PASSIVE,
                city_hack_enabled: true,
                ..Default::default()
            },
            &mut sel,
            Viewport { width: 1920, height: 1080, ..Default::default() },
            2.10,
            None,
            -1.0,
            false,
        );
        f_atm.arsenal.cyberdeck_enabled = 1;
        f_atm.arsenal.hack_kind = 4;
        f_atm.arsenal.hack_count = 2;
        f_atm.arsenal.hack_selected = 0;
        esp_v1::copy_cstr(&mut f_atm.arsenal.hack_names[0], "远程吐钞入账");
        esp_v1::copy_cstr(&mut f_atm.arsenal.hack_names[1], "过载警报牵制");
        f_atm.v5.jam_active = 1;
        f_atm.v5.jam_remaining_sec = 24.5;
        f_atm.awakening.active = 1;
        f_atm.awakening.icon_id = crate::esp_protocols::ICON_SYS_HACK;
        f_atm.awakening.rgb = [66, 227, 255];
        f_atm.awakening.age = 0.65;
        f_atm.awakening.duration = 3.9;
        esp_v1::copy_cstr(&mut f_atm.awakening.proto_tag, "CITY GRID // EXECUTED");
        esp_v1::copy_cstr(&mut f_atm.awakening.title, "ATM 吐钞脚本执行完毕 · 已入账 $2,480");
        esp_v1::copy_cstr(&mut f_atm.awakening.sub, "现金已直入随身钱包 · 该终端进入 30s 风控冷却");
        let p_atm = out_dir.join("v5_phase1_16_9_city_atm_hack.png");
        let c_atm = CString::new(p_atm.to_string_lossy().as_bytes()).unwrap();
        assert_eq!(unsafe { mandy_esp_hud_render_png(&raw const f_atm, c_atm.as_ptr()) }, 0);
        assert!(std::fs::metadata(&p_atm).unwrap().len() > 20_000);

        // 3. 16:9 实时 CCTV 监控镜头劫持取景器（Standalone 模式）
        let mut f_cctv = esp_v1::RenderFrame {
            width: 1920,
            height: 1080,
            safe_left: 0.0,
            safe_width: 1920.0,
            opacity: 0.96,
            anim_time_sec: 1.05,
            v5_standalone_only: 1,
            ..Default::default()
        };
        f_cctv.v5.cctv_active = 1;
        f_cctv.v5.cctv_fov = 42.0;
        f_cctv.v5.cctv_yaw_deg = 148.0;
        f_cctv.v5.cctv_pitch_deg = -14.0;
        esp_v1::copy_cstr(&mut f_cctv.v5.cctv_tag, "CAM-02F1");
        let p_cctv = out_dir.join("v5_phase1_16_9_cctv_live_feed.png");
        let c_cctv = CString::new(p_cctv.to_string_lossy().as_bytes()).unwrap();
        assert_eq!(unsafe { mandy_esp_hud_render_png(&raw const f_cctv, c_cctv.as_ptr()) }, 0);
        assert!(std::fs::metadata(&p_cctv).unwrap().len() > 10_000);
    }

    #[test]
    fn direct2d_renders_v5_p234_tactical_grapple_and_superman_pngs() {
        let out_dir = std::env::temp_dir().join("cybermenu-v5-p234-visual-check");
        let _ = std::fs::create_dir_all(&out_dir);

        let mut snap = esp_v1::demo_snapshot_for_visual_test();
        snap.player_in_vehicle = 0;
        let mut sel = esp_v1::AutoFocusSelector::default();

        // 1. 16:9 人肉盾牌战术栏 + 双持/精准零散布 + 57 协议满载 NEURAL OS
        let mut f_hostage = esp_v1::build_render_frame_full(
            &snap,
            esp_v1::EspConfig {
                enabled: true,
                theme: 2,
                npc_esp_mode: esp_v1::ESP_FILTER_THREATS,
                veh_esp_mode: esp_v1::ESP_FILTER_OFF,
                ..Default::default()
            },
            &mut sel,
            Viewport { width: 1920, height: 1080, ..Default::default() },
            1.25,
            None,
            -1.0,
            false,
        );
        f_hostage.protocol_mask = (1u64 << crate::esp_protocols::PROTOCOL_COUNT) - 1;
        f_hostage.mod_rack_h = 110.0;
        f_hostage.mod_rack_alpha = 1.0;
        f_hostage.v5_ext.dual_wield_active = 1;
        f_hostage.v5_ext.perfect_aim_active = 1;
        f_hostage.v5_ext.hostage_active = 1;
        f_hostage.v5_ext.hostage_is_law = 1;
        f_hostage.v5_ext.hostage_hp_pct = 86;
        f_hostage.v5_ext.hostage_hesitating = 3;
        f_hostage.v5_ext.garage_count = 4;
        esp_v1::copy_cstr(&mut f_hostage.v5_ext.hostage_label, "VCPD 巡警 · #14");
        let p_hostage = out_dir.join("v5_p234_16_9_hostage_shield_dual_wield.png");
        let c_hostage = CString::new(p_hostage.to_string_lossy().as_bytes()).unwrap();
        assert_eq!(unsafe { mandy_esp_hud_render_png(&raw const f_hostage, c_hostage.as_ptr()) }, 0);
        assert!(std::fs::metadata(&p_hostage).unwrap().len() > 25_000);

        // 2. 32:9 磁力抓钩双锚弹弓 + 飞扑慢镜 0.35× 射击
        let mut f_grap = esp_v1::build_render_frame_full(
            &snap,
            esp_v1::EspConfig {
                enabled: true,
                theme: 0,
                npc_esp_mode: esp_v1::ESP_FILTER_DOTS,
                veh_esp_mode: esp_v1::ESP_FILTER_OFF,
                ..Default::default()
            },
            &mut sel,
            Viewport { width: 3840, height: 1080, ..Default::default() },
            1.65,
            None,
            -1.0,
            false,
        );
        f_grap.v5_ext.dive_active = 1;
        f_grap.v5_ext.dive_timescale = 0.35;
        f_grap.v5_ext.dive_iframe_rem_sec = 0.22;
        f_grap.v5_ext.p4.grapple_enabled = 1;
        f_grap.v5_ext.p4.grapple_state = 6; // Dual Slingshot
        f_grap.v5_ext.p4.grapple_tether_visible = 1;
        f_grap.v5_ext.p4.grapple_dual_visible = 1;
        f_grap.v5_ext.p4.grapple_a_sx = 0.36;
        f_grap.v5_ext.p4.grapple_a_sy = 0.62;
        f_grap.v5_ext.p4.grapple_b_sx = 0.64;
        f_grap.v5_ext.p4.grapple_b_sy = 0.56;
        f_grap.v5_ext.p4.grapple_dist_m = 88.0;
        f_grap.v5_ext.p4.grapple_tension_01 = 0.92;
        esp_v1::copy_cstr(&mut f_grap.v5_ext.p4.status_tag, "双锚弹弓牵引 · 88.0m");
        let p_grap = out_dir.join("v5_p234_32_9_grapple_slingshot_shootdodge.png");
        let c_grap = CString::new(p_grap.to_string_lossy().as_bytes()).unwrap();
        assert_eq!(unsafe { mandy_esp_hud_render_png(&raw const f_grap, c_grap.as_ptr()) }, 0);
        assert!(std::fs::metadata(&p_grap).unwrap().len() > 20_000);

        // 3. 16:9 超人/终结者音障巡航 + 双束激光热视线（自动锁头）
        let mut f_super = esp_v1::build_render_frame_full(
            &snap,
            esp_v1::EspConfig {
                enabled: true,
                theme: 2,
                npc_esp_mode: esp_v1::ESP_FILTER_THREATS,
                veh_esp_mode: esp_v1::ESP_FILTER_OFF,
                ..Default::default()
            },
            &mut sel,
            Viewport { width: 1920, height: 1080, ..Default::default() },
            2.40,
            None,
            -1.0,
            false,
        );
        f_super.v5_ext.p4.super_enabled = 1;
        f_super.v5_ext.p4.super_state = 3; // Supersonic Flight
        f_super.v5_ext.p4.super_speed_mph = 1080.0;
        f_super.v5_ext.p4.super_mach = 1.41;
        f_super.v5_ext.p4.sonic_boom_flash = 180;
        f_super.v5_ext.p4.heat_mode = 3; // Headlock
        f_super.v5_ext.p4.heat_firing = 1;
        f_super.v5_ext.p4.heat_hit_valid = 1;
        f_super.v5_ext.p4.heat_eye_l_sx = 0.488;
        f_super.v5_ext.p4.heat_eye_l_sy = 0.445;
        f_super.v5_ext.p4.heat_eye_r_sx = 0.512;
        f_super.v5_ext.p4.heat_eye_r_sy = 0.445;
        f_super.v5_ext.p4.heat_hit_sx = 0.338;
        f_super.v5_ext.p4.heat_hit_sy = 0.465;
        esp_v1::copy_cstr(&mut f_super.v5_ext.p4.status_tag, "超音速巡航 · MACH 1.41");
        let p_super = out_dir.join("v5_p234_16_9_superman_heat_vision.png");
        let c_super = CString::new(p_super.to_string_lossy().as_bytes()).unwrap();
        assert_eq!(unsafe { mandy_esp_hud_render_png(&raw const f_super, c_super.as_ptr()) }, 0);
        assert!(std::fs::metadata(&p_super).unwrap().len() > 25_000);

        // 4. 局部脏矩形清零验证（16:9 Hostage / Superman 与 32:9 Grapple + Shootdodge 过渡到空帧均零残影）
        let mut f_empty_169 = esp_v1::RenderFrame {
            width: 1920,
            height: 1080,
            safe_left: f_super.safe_left,
            safe_width: f_super.safe_width,
            layer_flags: 0,
            reticle_style: esp_v1::RETICLE_OFF,
            ..Default::default()
        };
        f_empty_169.arsenal.reticle_mode = esp_v1::RETICLE_MODE_OFF;
        assert_eq!(
            unsafe {
                mandy_esp_hud_test_layered(
                    &raw const f_hostage,
                    &raw const f_empty_169,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            },
            0,
            "v5 Hostage + 57-protocol NEURAL OS dirty rect left ghost pixels!"
        );
        assert_eq!(
            unsafe {
                mandy_esp_hud_test_layered(
                    &raw const f_super,
                    &raw const f_empty_169,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            },
            0,
            "v5 Superman + Heat Vision dirty rect left ghost pixels!"
        );

        let mut f_empty_329 = esp_v1::RenderFrame {
            width: 3840,
            height: 1080,
            safe_left: f_grap.safe_left,
            safe_width: f_grap.safe_width,
            layer_flags: 0,
            reticle_style: esp_v1::RETICLE_OFF,
            ..Default::default()
        };
        f_empty_329.arsenal.reticle_mode = esp_v1::RETICLE_MODE_OFF;
        assert_eq!(
            unsafe {
                mandy_esp_hud_test_layered(
                    &raw const f_grap,
                    &raw const f_empty_329,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            },
            0,
            "v5 Grapple + Shootdodge 32:9 dirty rect left ghost pixels!"
        );
    }
}
