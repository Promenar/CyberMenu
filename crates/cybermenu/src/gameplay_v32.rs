//! Windows SEH 边界、会话级能力状态和一次性钱包操作。
use std::sync::{Mutex, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, Instant};

pub(super) const CASH_LIMIT: i64 = 20_000;

// 能力报告独立于共享 tracing 初始化，便于多模块联合加载时定位不可用原因。
fn capability_audit(message: &str) {
    #[cfg(test)]
    let _ = message;
    #[cfg(not(test))]
    {
        use std::io::Write;
        let Some(folder) = std::env::var_os("VICTORY_SPAWN_DATA").filter(|value| !value.is_empty()) else { return };
        let path = std::path::PathBuf::from(folder).join("mandymenu-capabilities.log");
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let timestamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
            let _ = writeln!(file, "{timestamp} pid={} {message}", std::process::id());
        }
    }
}

const WALLET: u32 = 1;
const AMMO: u32 = 2;
const APPLIED: i32 = 0;
const CHANGED: i32 = 2;
const CAPPED: i32 = 3;
const FAULT: i32 = 4;
const UNCONFIRMED: i32 = 5;
const HUD_PENDING: i32 = 6;
const INVALID_AMOUNT: i32 = 7;

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
struct Wallet {
    player: usize,
    inventory: usize,
    storage: u64,
    id: u32,
    handle: u32,
    cash: i64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Receipt {
    before: i64,
    after: i64,
}

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
struct EntityRef {
    slots: [u64; 2],
    handle: u32,
}

const _: () = assert!(size_of::<Wallet>() == 40 && size_of::<EntityRef>() == 24);

unsafe extern "C" {
    fn mandy_v32_capabilities(base: usize) -> u32;
    fn mandy_v32_wallet(base: usize, out: *mut Wallet, phase: *mut i32) -> i32;
    fn mandy_v32_add_cash(base: usize, expected: *const Wallet, amount: i64, out: *mut Receipt) -> i32;
    fn mandy_v32_player_ref(base: usize, out: *mut EntityRef) -> i32;
    fn mandy_v32_infinite_clip(base: usize, target: *const EntityRef, enabled: i32) -> i32;
}

pub(super) enum CashResult {
    Balance(i64, i64, bool),
    Unavailable,
    Changed,
    AtLimit,
    Unconfirmed,
}

fn wallet_probe_phase(phase: i32) -> &'static str {
    match phase {
        1 => "player_handle",
        2 => "inventory_component",
        3 => "inventory_storage",
        4 => "inventory_not_ready",
        5 => "currency_definition",
        7 => "owner_changed",
        8 => "balance_mismatch",
        9 => "ambiguous_cash_item",
        10 => "missing_cash_item",
        11 => "wrong_cash_item_type",
        _ => "unknown",
    }
}

#[derive(Default)]
pub(super) struct Gameplay {
    checked_base: Option<usize>,
    available: u32,
    wallet: Option<Wallet>,
    wallet_last: Option<Instant>,
    wallet_probe: Option<(i32, i32)>,
    ammo_last: Option<Instant>,
    ammo_player: Option<EntityRef>,
    ammo_clear_failed: bool,
    available_v34: u32,
    script_bound_base: Option<usize>,
    values_v34: [u8; Feature::COUNT],
    status_v34: [ActionResult; Feature::COUNT],
    checking: Option<(i64, i64)>,
    credited: i64,
}

impl Gameplay {
    pub fn bind(&mut self, base: usize, script_hooked: bool) {
        if self.checked_base != Some(base) {
            // SAFETY: 基址来自已有游戏映像检查。C++ 再验证构建和每组入口摘要。
            self.available = unsafe { mandy_v32_capabilities(base) };
            self.checked_base = Some(base);
            self.wallet_probe = None;
            self.available_v34 = 0;
            self.script_bound_base = None;
            self.checking = None;
            self.status_v34 = [ActionResult::Unavailable; Feature::COUNT];
            SCRIPT_PENDING.store(false, Ordering::Relaxed);
            tracing::info!(wallet = self.available & WALLET != 0, ammo = self.available & AMMO != 0,
                "mandymenu: V3.2 feature bindings");
            capability_audit(&format!("basic wallet={} ammo={}", self.available & WALLET != 0, self.available & AMMO != 0));
        }
        if !script_hooked || self.script_bound_base == Some(base) { return }
        self.script_bound_base = Some(base);
        let mut bridge = BRIDGE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        // SAFETY: 桥持有独占锁，C++ 再核对 PE 身份和对应处理器的摘要。
        self.available_v34 = unsafe { mandy_v34_bind(base) };
        *bridge = Bridge::new();
        bridge.base = base;
        bridge.available = self.available_v34;
        for feature in [Feature::NoRagdoll, Feature::VehicleGod, Feature::VehiclePower,
            Feature::Noclip, Feature::Traffic, Feature::Pedestrians, Feature::InfiniteReserve,
            Feature::UnlimitedStamina, Feature::UnlimitedFocus, Feature::VehicleComplete, Feature::UnlimitedNitrous,
            Feature::ManualWeather, Feature::LockDoors, Feature::LockAccessories, Feature::Physique, Feature::PlayerGod,
            Feature::NeverWanted]
        {
            if self.available(feature) { bridge.status[feature as usize] = ActionResult::Applied; }
        }
        self.status_v34 = bridge.status;
        self.values_v34 = bridge.values;
        SCRIPT_PENDING.store(false, Ordering::Relaxed);
        tracing::info!(capabilities = self.available_v34, "mandymenu: V3.4 gameplay bindings");
        capability_audit(&format!("bind script_ready=true driving_requested={} available=[{}] missing=[{}]",
            std::env::var_os("MANDYMENU_DRIVING").is_some_and(|value| value == "1"),
            Feature::names(self.available_v34), Feature::names(!self.available_v34)));
    }

    pub(super) fn audit_auto_drive(&self, result: ActionResult) {
        capability_audit(&format!("auto_drive requested script_bound={} available={} tracked={} status={:?} result={result:?}",
            self.script_bound_base.is_some(), self.available(Feature::AutoDrive), self.drive_tracked(), self.setting_status(Feature::AutoDrive)));
    }

    pub(super) fn audit_wanted_request(&self, zero: bool, ignore: bool) {
        capability_audit(&format!("player_policy requested_zero={zero} requested_ignore={ignore} owner=menu script_bound={} available={} status={:?}",
            self.script_bound_base.is_some(), self.available(Feature::NeverWanted), self.setting_status(Feature::NeverWanted)));
    }


    pub fn available(&self, feature: Feature) -> bool {
        self.available_v34 & feature.bit() != 0
    }

    #[cfg(test)]
    pub(super) fn enable_test_scene(&mut self) {
        for feature in [Feature::LockDoors, Feature::LockAccessories, Feature::ManualWeather, Feature::Physique, Feature::PlayerGod] {
            self.available_v34 |= feature.bit();
            self.status_v34[feature as usize] = ActionResult::Applied;
        }
    }

    #[cfg(test)]
    pub(super) fn enable_test_resources(&mut self) {
        for feature in [Feature::UnlimitedFocus, Feature::UnlimitedStamina] {
            self.available_v34 |= feature.bit();
            self.status_v34[feature as usize] = ActionResult::Applied;
        }
    }

    #[cfg(test)]
    pub(super) fn enable_test_checking(&mut self, balance: i64, room: i64) {
        self.available_v34 |= Feature::BuckMe.bit();
        self.status_v34[Feature::BuckMe as usize] = if room > 0 { ActionResult::Applied } else { ActionResult::AccountFull };
        self.checking = Some((balance, room));
    }

    #[cfg(test)]
    pub(super) fn enable_test_vehicle_complete(&mut self) {
        self.available_v34 |= Feature::VehiclePower.bit();
        self.status_v34[Feature::VehiclePower as usize] = ActionResult::Applied;
        self.available_v34 |= Feature::VehicleGod.bit() | Feature::VehicleComplete.bit();
        self.status_v34[Feature::VehicleGod as usize] = ActionResult::NotReady;
        self.status_v34[Feature::VehicleComplete as usize] = ActionResult::Applied;
    }

    #[cfg(test)]
    pub(super) fn demo_v21(&mut self) {
        self.enable_test_checking(12_500, 2_500);
        self.wallet = Some(Wallet {cash:1_250, ..Default::default()});
        self.available |= AMMO | WALLET;
        self.ammo_player=Some(EntityRef::default());
        for feature in [Feature::RepairVehicle,Feature::VehicleGod,Feature::RemoveTracker,Feature::AutoDrive,Feature::RefillAmmo,Feature::InfiniteReserve] {
            self.available_v34|=feature.bit();
            self.status_v34[feature as usize]=ActionResult::Applied;
        }
    }

    #[cfg(test)]
    pub(super) fn enable_test_driving(&mut self, nitrous: ActionResult, driving: ActionResult) {
        self.available_v34 |= Feature::UnlimitedNitrous.bit() | Feature::AutoDrive.bit();
        self.status_v34[Feature::UnlimitedNitrous as usize] = nitrous;
        self.status_v34[Feature::AutoDrive as usize] = driving;
    }

    #[cfg(test)]
    pub(super) fn enable_test_travel(&mut self, waypoint: ActionResult, short: ActionResult) {
        self.available_v34 |= Feature::Waypoint.bit() | Feature::ShortTeleport.bit();
        self.status_v34[Feature::Waypoint as usize] = waypoint;
        self.status_v34[Feature::ShortTeleport as usize] = short;
    }

    pub fn setting_status(&self, feature: Feature) -> ActionResult {
        self.status_v34[feature as usize]
    }

    pub fn run(&mut self, base: usize, action: Action) -> ActionResult {
        let feature = action.feature();
        if self.checked_base != Some(base) || !self.available(feature) {
            return ActionResult::Unavailable;
        }
        let preset = match action {
            Action::RepairVehicle | Action::RefillAmmo | Action::Waypoint | Action::RemoveTracker | Action::AutoDrive => 0,
            Action::ShortTeleport(direction) => u32::from(direction as u8),
            Action::WeaponPreset(index) => u32::from(index),
            Action::CreditBuckMe(amount) => amount,
            Action::SetWeather(preset) => u32::from(preset),
            _ => return ActionResult::Unavailable,
        };
        let Ok(mut bridge) = BRIDGE.try_lock() else { return ActionResult::NotReady };
        if bridge.available & feature.bit() == 0 { return ActionResult::Unavailable }
        if feature == Feature::BuckMe && bridge.checking_blocked { return ActionResult::Unconfirmed; }
        if !bridge.foreground || bridge.pending.is_some() || bridge.completion.is_some() {
            return ActionResult::NotReady;
        }
        let mut native = NativeAction::default();
        // SAFETY: 在已验证基址为当前前台游戏捕获角色代际，不在输入线程写入游戏状态。
        let status = ActionResult::from_code(unsafe {
            mandy_v34_capture_action(base, feature as u32, preset, &mut native)
        });
        if status != ActionResult::Applied { return status }
        bridge.pending = Some(Request { action, native, since: Instant::now() });
        if action == Action::AutoDrive { crate::start::monitor_drive_input(true); }
        SCRIPT_PENDING.store(true, Ordering::Relaxed);
        ActionResult::Pending
    }

    pub fn take_action_result(&mut self) -> Option<(Action, ActionResult)> {
        let mut bridge = BRIDGE.try_lock().ok()?;
        bridge.expire();
        if self.script_bound_base == Some(bridge.base) {
            self.available_v34 &= bridge.available;
            self.checking = bridge.checking;
            self.credited = bridge.credited;
        }
        let completion = bridge.completion.take();
        if let Some((Action::RefillAmmo, result)) = completion {
            tracing::info!(?result, "mandymenu: refill all ammo completed");
        }
        completion
    }

    pub fn take_drive_event(&self) -> Option<ActionResult> {
        BRIDGE.try_lock().ok()?.drive_event.take()
    }

    pub fn drive_tracked(&self) -> bool {
        BRIDGE.try_lock().is_ok_and(|bridge| bridge.tracked_toggles & Feature::AutoDrive.bit() != 0)
    }

    pub fn request_drive_stop(&self) -> Option<ActionResult> {
        let Ok(mut bridge) = BRIDGE.try_lock() else {
            DRIVE_STOP_ON_CONTENTION.store(true, Ordering::Release);
            SCRIPT_PENDING.store(true, Ordering::Relaxed);
            return Some(ActionResult::Pending);
        };
        DRIVE_STOP_ON_CONTENTION.store(false, Ordering::Release);
        bridge.request_drive_stop()
    }

    #[allow(dead_code)] // 现有菜单只展示其已命名的单件武器表。
    pub fn weapon_catalog(&self, _base: usize) -> Vec<Weapon> {
        Vec::new()
    }

    pub fn refresh_v34(&mut self, base: usize, settings: Settings) {
        if self.checked_base != Some(base) || self.available_v34 == 0 { return }
        let Ok(mut bridge) = BRIDGE.try_lock() else {
            // UI 已经换档，及时隐藏前一档的应用状态。
            for (index, &level) in settings.bytes(self.available_v34).iter().enumerate() {
                if self.values_v34[index] != level {
                    self.status_v34[index] = ActionResult::Pending;
                }
            }
            return;
        };
        self.available_v34 &= bridge.available;
        if self.available_v34 == 0 {
            self.status_v34 = bridge.status;
            return;
        }
        let next = settings.bytes(self.available_v34);
        let wanted_index = Feature::NeverWanted as usize;
        if bridge.values[wanted_index] != next[wanted_index] {
            capability_audit(&format!("player_policy requested_zero={} requested_ignore={} native_mode={} available={}",
                settings.never_wanted, settings.police_ignore, next[wanted_index], self.available(Feature::NeverWanted)));
        }
        bridge.foreground = settings.foreground;
        if !settings.foreground && let Some(request) = bridge.pending.take() {
            bridge.complete(request.action, request.action.interrupted());
        }
        let inactive = !SCRIPT_PENDING.load(Ordering::Relaxed);
        let mut wake = false;
        for (index, &level) in next.iter().enumerate() {
            if bridge.available & (1 << index) != 0 && (bridge.values[index] != level || inactive && level != 0) {
                bridge.status[index] = ActionResult::Pending;
                wake = true;
            }
        }
        bridge.values = next;
        bridge.sent = Some(Instant::now());
        self.values_v34 = next;
        self.status_v34 = bridge.status;
        if wake && (settings.foreground || settings.player_god || settings.never_wanted || settings.police_ignore ||
            bridge.tracked_toggles & PERSISTENT_PLAYER_SETTINGS != 0)
        {
            SCRIPT_PENDING.store(true, Ordering::Relaxed);
        }
    }

    pub fn cash(&self) -> Option<i64> {
        self.wallet.map(|wallet| wallet.cash)
    }

    pub fn checking(&self) -> Option<(i64, i64)> { self.checking }

    pub fn credited(&self) -> i64 { self.credited }

    pub fn cash_at_limit_for(&self, amount: i64) -> bool {
        self.cash().is_some_and(|cash| cash >= CASH_LIMIT || amount > CASH_LIMIT - cash)
    }

    pub fn ammo_available(&self) -> bool {
        self.available & AMMO != 0
    }

    pub fn ammo_applied(&self) -> bool {
        self.ammo_player.is_some()
    }

    pub fn refresh_wallet(&mut self, base: usize) -> bool {
        if self.available & WALLET == 0 || !ready(self.wallet_last, 750) { return false }
        let previous = self.wallet;
        self.wallet_last = Some(Instant::now());
        let mut snapshot = Wallet::default();
        let mut phase = 0;
        // SAFETY: 已验证钱包入口。瞬时快照仅用于显示和下次操作的身份比较。
        let status = unsafe { mandy_v32_wallet(base, &mut snapshot, &mut phase) };
        self.wallet = (status == APPLIED).then_some(snapshot);
        if status >= 100 {
            self.available &= !WALLET;
            tracing::warn!(stage = status - 100, "mandymenu: wallet disabled after a native fault");
        } else if self.wallet_probe.replace((status, phase)) != Some((status, phase)) {
            let probe = if status == APPLIED { "ready" } else { wallet_probe_phase(phase) };
            tracing::info!(status, phase = probe, "mandymenu: wallet probe changed");
        }
        self.wallet != previous
    }

    pub fn add_cash(&mut self, base: usize, amount: i64) -> CashResult {
        let Some(mut wallet) = self.wallet.filter(|_| self.available & WALLET != 0) else {
            return CashResult::Unavailable;
        };
        let mut receipt = Receipt::default();
        // SAFETY: C++ 验证当前角色与钱包快照一致，只尝试一次写入。读取与写入不缓存物品地址。
        let status = unsafe { mandy_v32_add_cash(base, &wallet, amount, &mut receipt) };
        tracing::info!(amount, status, "mandymenu: V3.2 cash action executed");
        match status {
            APPLIED | HUD_PENDING => {
                wallet.cash = receipt.after;
                self.wallet = Some(wallet);
                CashResult::Balance(receipt.before, receipt.after, status == HUD_PENDING)
            }
            UNCONFIRMED | FAULT => {
                self.available &= !WALLET;
                self.wallet = None;
                if status == UNCONFIRMED { CashResult::Unconfirmed } else { CashResult::Unavailable }
            }
            CAPPED => CashResult::AtLimit,
            INVALID_AMOUNT => CashResult::Unavailable,
            _ => {
                self.wallet = None;
                self.wallet_last = None;
                CashResult::Changed
            }
        }
    }

    pub fn refresh_ammo(&mut self, base: usize, enabled: bool) {
        if !ready(self.ammo_last, 500) { return }
        if enabled && !self.ammo_available() || !enabled && self.ammo_player.is_none() { return }
        self.ammo_last = Some(Instant::now());
        let mut player = EntityRef::default();
        if enabled {
            // SAFETY: 入口经构建与摘要验证，C++ 内核对活跃角色并处理访问异常。
            let result = unsafe { mandy_v32_player_ref(base, &mut player) };
            if result == FAULT {
                self.available &= !AMMO;
                tracing::warn!("mandymenu: ammo disabled after a native fault");
                return;
            }
            if result != APPLIED { return }
        }
        if let Some(old) = self.ammo_player
            && (!enabled || old != player)
            && !self.clear_ammo(base, old)
        {
            return;
        }
        if enabled {
            // SAFETY: 使用本次 tick 取得的游戏实体引用，C++ 复核角色代际。
            let status = unsafe { mandy_v32_infinite_clip(base, &player, 1) };
            if status == APPLIED {
                if self.ammo_player != Some(player) {
                    tracing::info!("mandymenu: V3.2 infinite ammo on");
                }
                self.ammo_player = Some(player);
            } else if status != CHANGED {
                self.available &= !AMMO;
                self.ammo_player = Some(player);
                tracing::warn!("mandymenu: ammo activation failed; explicit cleanup remains available");
            }
        }
    }

    fn clear_ammo(&mut self, base: usize, old: EntityRef) -> bool {
        if self.ammo_clear_failed { return false }
        // SAFETY: C++ 拒绝已失效的实体代际，只清除曾应用到此实体的开关。
        let status = unsafe { mandy_v32_infinite_clip(base, &old, 0) };
        if status == APPLIED || status == CHANGED {
            self.ammo_player = None;
            tracing::info!(status, "mandymenu: V3.2 infinite ammo cleared");
            true
        } else {
            self.ammo_clear_failed = true;
            self.available &= !AMMO;
            tracing::warn!("mandymenu: ammo clear failed");
            false
        }
    }

    pub fn ammo_changed(&mut self) {
        self.ammo_last = None;
        self.ammo_clear_failed = false;
    }

    pub fn forget_wallet(&mut self) {
        self.wallet = None;
        self.wallet_last = None;
    }
}

fn ready(last: Option<Instant>, interval_ms: u64) -> bool {
    last.is_none_or(|last| last.elapsed() >= Duration::from_millis(interval_ms))
}


#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Feature {
    WeaponPresets,
    NoRagdoll,
    RepairVehicle,
    VehicleGod,
    VehiclePower,
    Waypoint,
    Noclip,
    Traffic,
    Pedestrians,
    WeaponByName,
    RefillAmmo,
    InfiniteReserve,
    RemoveTracker,
    UnlimitedStamina,
    UnlimitedFocus,
    BuckMe,
    VehicleComplete,
    UnlimitedNitrous,
    AutoDrive,
    ManualWeather,
    LockDoors,
    LockAccessories,
    Physique,
    PlayerGod,
    NeverWanted,
    ShortTeleport,
}

impl Feature {
    const COUNT: usize = Self::ShortTeleport as usize + 1;
    const fn bit(self) -> u32 { 1 << (self as u8) }
    const ALL: [Self; Self::COUNT] = [
        Self::WeaponPresets, Self::NoRagdoll, Self::RepairVehicle, Self::VehicleGod,
        Self::VehiclePower, Self::Waypoint, Self::Noclip, Self::Traffic, Self::Pedestrians,
        Self::WeaponByName, Self::RefillAmmo, Self::InfiniteReserve, Self::RemoveTracker,
        Self::UnlimitedStamina, Self::UnlimitedFocus, Self::BuckMe, Self::VehicleComplete,
        Self::UnlimitedNitrous, Self::AutoDrive, Self::ManualWeather, Self::LockDoors,
        Self::LockAccessories, Self::Physique, Self::PlayerGod, Self::NeverWanted, Self::ShortTeleport,
    ];
    fn names(mask: u32) -> String {
        Self::ALL.iter().filter(|feature| feature.bit() & mask != 0)
            .map(|feature| format!("{feature:?}")).collect::<Vec<_>>().join(",")
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ShortDirection {
    Forward = 1,
    Backward = 2,
    Up = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    WeaponPreset(u8),
    RepairVehicle,
    Waypoint,
    ShortTeleport(ShortDirection),
    GiveWeapon(u32),
    RefillAmmo,
    RemoveTracker,
    CreditBuckMe(u32),
    AutoDrive,
    SetWeather(u8),
}

impl Action {
    fn interrupted(self) -> ActionResult {
        match self {
            Self::Waypoint => ActionResult::WaypointChanged,
            Self::CreditBuckMe(_) => ActionResult::Unconfirmed,
            _ => ActionResult::NotReady,
        }
    }

    pub(super) fn feature(self) -> Feature {
        match self {
            Self::WeaponPreset(_) => Feature::WeaponPresets,
            Self::RepairVehicle => Feature::RepairVehicle,
            Self::Waypoint => Feature::Waypoint,
            Self::ShortTeleport(_) => Feature::ShortTeleport,
            Self::GiveWeapon(_) => Feature::WeaponByName,
            Self::RefillAmmo => Feature::RefillAmmo,
            Self::RemoveTracker => Feature::RemoveTracker,
            Self::CreditBuckMe(_) => Feature::BuckMe,
            Self::AutoDrive => Feature::AutoDrive,
            Self::SetWeather(_) => Feature::ManualWeather,
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum ActionResult {
    Applied,
    #[default]
    Unavailable,
    NotReady,
    Unconfirmed,
    Pending,
    AlreadyFull,
    WaypointNoLanding,
    WaypointChanged,
    WaypointOnFoot,
    WaypointNoclip,
    TrackerAbsent,
    FocusLocked,
    AccountFull,
    AccountClosed,
    AccountPartial,
    NitrousMissing,
    DriveGroundOnly,
    DriveNoMarker,
    DriveNoRoad,
    DriveRunning,
    DriveTakeover,
    DriveArrived,
    DriveStopped,
    TravelPassenger,
    TravelGroundOnly,
    TravelDriveBusy,
}

impl ActionResult {
    fn from_code(code: i32) -> Self {
        match code {
            0 => Self::Applied,
            2 => Self::NotReady,
            3 => Self::Unconfirmed,
            4 => Self::Pending,
            5 => Self::AlreadyFull,
            6 => Self::WaypointNoLanding,
            7 => Self::WaypointChanged,
            8 => Self::WaypointOnFoot,
            9 => Self::WaypointNoclip,
            10 => Self::TrackerAbsent,
            11 => Self::FocusLocked,
            12 => Self::AccountFull,
            13 => Self::AccountClosed,
            14 => Self::AccountPartial,
            15 => Self::NitrousMissing,
            16 => Self::DriveGroundOnly,
            17 => Self::DriveNoMarker,
            18 => Self::DriveNoRoad,
            19 => Self::DriveRunning,
            20 => Self::DriveTakeover,
            21 => Self::DriveArrived,
            22 => Self::DriveStopped,
            23 => Self::TravelPassenger,
            24 => Self::TravelGroundOnly,
            25 => Self::TravelDriveBusy,
            _ => Self::Unavailable,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Settings {
    pub waypoint_poll: bool,
    pub short_teleport_poll: bool,
    pub tracker_poll: bool,
    pub no_ragdoll: bool,
    pub vehicle_god: bool,
    pub vehicle_complete: bool,
    pub unlimited_nitrous: bool,
    pub auto_drive_poll: bool,
    pub checking_poll: bool,
    pub noclip: bool,
    pub noclip_movement: bool,
    pub vehicle_power: u8,
    pub traffic: u8,
    pub pedestrians: u8,
    pub infinite_reserve: bool,
    pub unlimited_stamina: bool,
    pub unlimited_focus: bool,
    pub foreground: bool,
    pub weather_lock: u8,
    pub lock_doors: bool,
    pub lock_accessories: u8,
    pub physique: u8,
    pub player_god: bool,
    pub never_wanted: bool,
    pub police_ignore: bool,
}

impl Settings {
    fn bytes(self, available: u32) -> [u8; Feature::COUNT] {
        let mut settings = [0; Feature::COUNT];
        for (feature, value) in [
            (Feature::Waypoint, u8::from(self.waypoint_poll)),
            (Feature::ShortTeleport, u8::from(self.short_teleport_poll)),
            (Feature::RemoveTracker, u8::from(self.tracker_poll)),
            (Feature::NoRagdoll, u8::from(self.no_ragdoll)),
            (Feature::VehicleGod, u8::from(self.vehicle_god)),
            (Feature::VehicleComplete, u8::from(self.vehicle_complete)),
            (Feature::UnlimitedNitrous, u8::from(self.unlimited_nitrous)),
            (Feature::AutoDrive, u8::from(self.auto_drive_poll)),
            (Feature::BuckMe, u8::from(self.checking_poll)),
            (Feature::Noclip, if self.noclip && !self.noclip_movement { 2 } else { u8::from(self.noclip) }),
            (Feature::VehiclePower, self.vehicle_power.min(2)),
            (Feature::Traffic, self.traffic.min(2)),
            (Feature::Pedestrians, self.pedestrians.min(2)),
            (Feature::InfiniteReserve, u8::from(self.infinite_reserve)),
            (Feature::UnlimitedStamina, u8::from(self.unlimited_stamina)),
            (Feature::UnlimitedFocus, u8::from(self.unlimited_focus)),
            (Feature::ManualWeather, self.weather_lock),
            (Feature::LockDoors, u8::from(self.lock_doors)),
            (Feature::LockAccessories, self.lock_accessories & 3),
            (Feature::Physique, self.physique),
            (Feature::PlayerGod, u8::from(self.player_god)),
            // 与 wanted_local 的模式位一致，两个开关共用角色抑制位的维护入口。
            (Feature::NeverWanted, u8::from(self.never_wanted) | (u8::from(self.police_ignore) << 1)),
        ] {
            if available & feature.bit() != 0 {
                settings[feature as usize] = value;
            }
        }
        settings
    }
}

#[allow(dead_code)] // 现有菜单的单武器发放仍用已有道具表。
pub(super) struct Weapon {
    pub id: u32,
    pub name: String,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct NativeAction {
    player: usize,
    ped: usize,
    expires: u64,
    handle: u32,
    position: [f32; 3],
    kind: u32,
    preset: u32,
    tracker_entity: usize,
    tracker_handle: u32,
}

#[repr(C)]
struct NativeOutput {
    settings: [u8; Feature::COUNT],
    action: i32,
    progress: i32,
    capabilities: u32,
    tracked_toggles: u32,
    drive_trace: u32,
    checking: i64,
    checking_room: i64,
    credited: i64,
}

const _: () = assert!(size_of::<NativeAction>() == 64 && std::mem::offset_of!(NativeAction, kind) == 40
    && std::mem::offset_of!(NativeAction, tracker_entity) == 48 && std::mem::offset_of!(NativeAction, tracker_handle) == 56
    && size_of::<NativeOutput>() == 72 && std::mem::offset_of!(NativeOutput, capabilities) == 36
    && std::mem::offset_of!(NativeOutput, tracked_toggles) == 40 && std::mem::offset_of!(NativeOutput, drive_trace) == 44
    && std::mem::offset_of!(NativeOutput, checking) == 48);
const PERSISTENT_PLAYER_SETTINGS: u32 = Feature::PlayerGod.bit() | Feature::NeverWanted.bit();
const TRACKED_TOGGLE_FEATURES: u32 = Feature::ManualWeather.bit() | Feature::LockDoors.bit() | Feature::LockAccessories.bit() | Feature::Physique.bit() |
    PERSISTENT_PLAYER_SETTINGS | Feature::VehiclePower.bit() | Feature::NoRagdoll.bit() | Feature::InfiniteReserve.bit() | Feature::VehicleGod.bit() | Feature::VehicleComplete.bit() | Feature::Noclip.bit() | Feature::AutoDrive.bit();
// 与原生 VehicleGodRequest 的输入值对应，保持设置字节数组的大小不变。
const VEHICLE_GOD_SUSPENDED: u8 = 2;

unsafe extern "C" {
    fn mandy_v34_bind(base: usize) -> u32;
    fn mandy_v34_capture_action(base: usize, kind: u32, preset: u32, action: *mut NativeAction) -> i32;
    fn mandy_v34_tick(base: usize, settings: *const u8, action: *const NativeAction, output: *mut NativeOutput) -> i32;
}

#[derive(Clone, Copy)]
struct Request {
    action: Action,
    native: NativeAction,
    since: Instant,
}

struct Bridge {
    base: usize,
    available: u32,
    values: [u8; Feature::COUNT],
    status: [ActionResult; Feature::COUNT],
    sent: Option<Instant>,
    foreground: bool,
    tracked_toggles: u32,
    pending: Option<Request>,
    completion: Option<(Action, ActionResult)>,
    checking: Option<(i64, i64)>,
    credited: i64,
    checking_blocked: bool,
    drive_event: Option<ActionResult>,
    drive_stop: bool,
    last_drive_trace: u32,
}

impl Bridge {
    const fn new() -> Self {
        Self {
            base: 0,
            available: 0,
            values: [0; Feature::COUNT],
            status: [ActionResult::Unavailable; Feature::COUNT],
            sent: None,
            foreground: false,
            tracked_toggles: 0,
            pending: None,
            completion: None,
            checking: None,
            credited: 0,
            checking_blocked: false,
            drive_event: None,
            drive_stop: false,
            last_drive_trace: 0,
        }
    }

    fn request_drive_stop(&mut self) -> Option<ActionResult> {
        if self.pending.is_some_and(|request| request.action == Action::AutoDrive) {
            self.pending = None;
            tracing::info!("mandymenu: auto drive start canceled before dispatch");
            return Some(ActionResult::DriveStopped);
        }
        if self.tracked_toggles & Feature::AutoDrive.bit() != 0 {
            self.drive_stop = true;
            SCRIPT_PENDING.store(true, Ordering::Relaxed);
            tracing::info!("mandymenu: auto drive stop requested");
            return Some(ActionResult::Pending);
        }
        None
    }

    fn accept_frame(&mut self, output: NativeOutput, settings_live: bool) {
        let revoked = self.available & !output.capabilities;
        if revoked != 0 {
            capability_audit(&format!("revoked=[{}] auto_drive_status={:?} trace={}",
                Feature::names(revoked), ActionResult::from_code(i32::from(output.settings[Feature::AutoDrive as usize])), output.drive_trace));
            if revoked & Feature::NeverWanted.bit() != 0 {
                capability_audit(&format!("player_policy capability_revoked=true status={:?}",
                    ActionResult::from_code(i32::from(output.settings[Feature::NeverWanted as usize]))));
            }
        }
        self.available &= output.capabilities;
        let driving = self.tracked_toggles & Feature::AutoDrive.bit() != 0;
        self.tracked_toggles = output.tracked_toggles & TRACKED_TOGGLE_FEATURES;
        let drive_status = ActionResult::from_code(i32::from(output.settings[Feature::AutoDrive as usize]));
        if output.settings[Feature::AutoDrive as usize] != u8::MAX || self.tracked_toggles & Feature::AutoDrive.bit() == 0 {
            self.drive_stop = false;
        }
        if output.drive_trace != 0 && self.last_drive_trace != output.drive_trace {
            let stage = match output.drive_trace {
                1 => "native clear dispatched",
                2 => "waiting for original player or unpaused game",
                3 => "original vehicle no longer confirmed",
                4 => "route ownership not confirmed",
                5 => "checking route release",
                6 => "route record could not be read",
                7 => "route replaced before release",
                8 => "original player could not be confirmed",
                9 => "native drive exception",
                10 => "start receipt missing after grace period",
                11 => "route interrupted by inactive game context",
                12 => "route driver or vehicle stayed unavailable",
                13 => "route waypoint stayed unavailable or moved",
                14 => "road node unavailable; original waypoint submitted",
                _ => "unknown",
            };
            tracing::info!(stage, ?drive_status, "mandymenu: auto drive");
            self.last_drive_trace = output.drive_trace;
        }
        if self.tracked_toggles & Feature::AutoDrive.bit() == 0 { self.last_drive_trace = 0; }
        if driving && self.tracked_toggles & Feature::AutoDrive.bit() == 0 &&
            matches!(drive_status, ActionResult::DriveTakeover | ActionResult::DriveArrived | ActionResult::DriveStopped | ActionResult::Unconfirmed) {
            self.drive_event = Some(drive_status);
        }
        let observed = output.settings[Feature::BuckMe as usize];
        if observed != u8::MAX {
            self.checking = (output.checking >= 0 && output.checking_room >= 0)
                .then_some((output.checking, output.checking_room));
        }
        for (index, value) in output.settings.into_iter().enumerate() {
            if value == u8::MAX { continue }
            let status = ActionResult::from_code(i32::from(value));
            // 失焦时也接收恢复状态。仍请求开启的开关须等重新生效后才能标记成功。
            let bit = 1 << index;
            let tracked_setting = TRACKED_TOGGLE_FEATURES & bit != 0;
            // 强化能力因异常停用后，恢复帧只负责归还原车。恢复成功时撤销“恢复待确认”。
            let persistent_protection = bit & PERSISTENT_PLAYER_SETTINGS != 0;
            if (index == Feature::VehiclePower as usize || persistent_protection) && self.available & bit == 0
                && self.tracked_toggles & bit == 0 && status == ActionResult::Applied {
                self.status[index] = ActionResult::Unavailable;
                continue;
            }
            let failed_before_write = (index == Feature::VehicleGod as usize || index == Feature::VehiclePower as usize
                || persistent_protection) && status == ActionResult::Unavailable;
            if tracked_setting && self.available & bit == 0 && status != ActionResult::Unconfirmed && !failed_before_write {
                continue;
            }
            if settings_live || persistent_protection ||
                tracked_setting && (self.values[index] == 0 || status != ActionResult::Applied) {
                if persistent_protection && self.status[index] != status {
                    let feature = if index == Feature::PlayerGod as usize { "player_god" } else { "never_wanted" };
                    tracing::info!(feature, ?status, requested = self.values[index] != 0, "mandymenu: player protection changed");
                    if index == Feature::NeverWanted as usize {
                        capability_audit(&format!("player_policy result={status:?} requested_zero={} requested_ignore={} available={}",
                            self.values[index] & 1 != 0, self.values[index] & 2 != 0, self.available & bit != 0));
                    }
                }
                self.status[index] = status;
            }
        }
        if output.progress == 2 && let Some(request) = self.pending.take() {
            if request.action == Action::AutoDrive {
                let result = ActionResult::from_code(output.action);
                tracing::info!(?result, "mandymenu: auto drive start request processed");
            }
            if matches!(request.action, Action::CreditBuckMe(_)) {
                self.credited = output.credited;
                self.checking = None;
                self.status[Feature::BuckMe as usize] = ActionResult::Pending;
            }
            self.complete(request.action, ActionResult::from_code(output.action));
        }
        if self.checking_blocked { self.status[Feature::BuckMe as usize] = ActionResult::Unconfirmed; }
    }

    fn complete(&mut self, action: Action, status: ActionResult) {
        if matches!(action, Action::CreditBuckMe(_)) && status == ActionResult::Unconfirmed {
            // 未确认的交易可能仍由游戏记账，本会话不再提交第二笔。
            self.checking_blocked = true;
            self.status[Feature::BuckMe as usize] = status;
        }
        self.completion = Some((action, status));
    }

    fn needs_script_tick(&self, settings: [u8; Feature::COUNT]) -> bool {
        self.tracked_toggles != 0 || self.pending.is_some() || settings.iter().enumerate()
            .any(|(index, &level)| level != 0 && self.available & (1 << index) != 0 &&
                (index != Feature::VehicleGod as usize || level != VEHICLE_GOD_SUSPENDED))
    }

    fn settings_live(&self) -> bool {
        self.foreground && self.sent.is_some_and(|sent| sent.elapsed() <= Duration::from_secs(3))
    }

    fn drive_controls_live(&self, settings_live:bool, foreground:bool)->bool {
        foreground && (settings_live || self.tracked_toggles & Feature::AutoDrive.bit()!=0)
    }

    fn drive_input(&self, live: bool, manual: bool) -> u8 {
        let tracked = self.tracked_toggles & Feature::AutoDrive.bit() != 0;
        let starting = self.pending.is_some_and(|request| request.action == Action::AutoDrive);
        (u8::from(live && manual && (tracked || starting)) << 1) |
            (u8::from(live && (tracked || starting)) << 2) |
            (u8::from(self.drive_stop && tracked) << 3)
    }

    fn native_settings(&self, live: bool) -> [u8; Feature::COUNT] {
        if live { return self.values }
        let vehicle = Feature::VehicleGod as usize;
        let mut settings = [0; Feature::COUNT];
        settings[Feature::ManualWeather as usize] = 0x40; // 暂停输入时保留天气，区分主动关闭锁定。
        settings[Feature::PlayerGod as usize] = self.values[Feature::PlayerGod as usize];
        settings[Feature::NeverWanted as usize] = self.values[Feature::NeverWanted as usize];
        if self.values[vehicle] != 0 {
            settings[vehicle] = VEHICLE_GOD_SUSPENDED;
        }
        settings
    }

    fn expire(&mut self) {
        let Some(request) = self.pending else { return };
        let (timeout, status) = match request.action {
            Action::Waypoint => (Duration::from_millis(5500), ActionResult::WaypointNoLanding),
            Action::CreditBuckMe(_) => (Duration::from_millis(3250), ActionResult::Unconfirmed),
            _ => (Duration::from_millis(1500), ActionResult::NotReady),
        };
        if request.since.elapsed() >= timeout {
            self.pending = None;
            self.complete(request.action, status);
        }
    }
}

static BRIDGE: Mutex<Bridge> = Mutex::new(Bridge::new());
static DRIVE_STOP_ON_CONTENTION: AtomicBool = AtomicBool::new(false);
pub(in super::super) static SCRIPT_PENDING: AtomicBool = AtomicBool::new(false);

/// 仅从已有的游戏脚本入口调用。上一帧仍在执行时直接退出。
#[inline(never)]
pub(in super::super) fn script_tick(base: usize) {
    let Ok(mut bridge) = BRIDGE.try_lock() else { return };
    if base != bridge.base { return }
    super::npc::script_tick(base);
    if DRIVE_STOP_ON_CONTENTION.swap(false, Ordering::AcqRel) &&
        bridge.request_drive_stop() == Some(ActionResult::DriveStopped) {
        bridge.drive_event = Some(ActionResult::DriveStopped);
    }
    if bridge.available == 0 && bridge.tracked_toggles == 0 { return }
    bridge.expire();
    let settings_live = bridge.settings_live();
    if !settings_live {
        for index in 0..Feature::COUNT {
            if (1 << index) & PERSISTENT_PLAYER_SETTINGS == 0 &&
                bridge.values[index] != 0 && bridge.available & (1 << index) != 0 {
                bridge.status[index] = ActionResult::Pending;
            }
        }
    }
    if !bridge.foreground && let Some(request) = bridge.pending.take() {
        bridge.complete(request.action, request.action.interrupted());
    }
    let mut settings = bridge.native_settings(settings_live);
    let driving = bridge.tracked_toggles & Feature::AutoDrive.bit() != 0 ||
        bridge.pending.is_some_and(|request| request.action == Action::AutoDrive);
    // 直接键盘采样和手柄事件共用脚本帧。物理手柄照常接管，菜单占用的键逐个等到松开。
    let foreground=driving && crate::overlay::focused();
    let watching = bridge.drive_controls_live(settings_live,foreground);
    let pad = crate::start::take_drive_input();
    let manual = watching && (pad || crate::menu_keys::manual_drive());
    settings[Feature::AutoDrive as usize] |= bridge.drive_input(watching, manual);
    let action = bridge.pending.map(|request| request.native);
    let action_ptr = action.as_ref().map_or(std::ptr::null(), std::ptr::from_ref);
    let mut output = NativeOutput {
        settings: [u8::MAX; Feature::COUNT], action: ActionResult::Pending as i32,
        progress: 0, capabilities: bridge.available, tracked_toggles: bridge.tracked_toggles,
        drive_trace: 0, checking: -1, checking_room: -1, credited: 0,
    };
    // SAFETY: 入口摘要在 bind 校验，全部参数在桥持锁期间有效。C++ 再确认当前脚本，并捕获访问异常。
    let result = unsafe { mandy_v34_tick(base, settings.as_ptr(), action_ptr, &mut output) };
    if manual && output.settings[Feature::AutoDrive as usize] == u8::MAX && output.progress != 2 {
        crate::start::latch_drive_input();
    }
    if result != ActionResult::Applied as i32 {
        bridge.tracked_toggles = output.tracked_toggles & TRACKED_TOGGLE_FEATURES;
    }
    if result == ActionResult::Applied as i32 {
        bridge.accept_frame(output, settings_live);
    } else if result == ActionResult::Unconfirmed as i32 {
        if let Some(request) = bridge.pending.take() {
            let status = if output.progress == 3 {
                ActionResult::Unconfirmed
            } else {
                ActionResult::Unavailable
            };
            bridge.complete(request.action, status);
        }
        for status in &mut bridge.status {
            if *status != ActionResult::Unavailable { *status = ActionResult::Unconfirmed; }
        }
        if bridge.available != 0 {
            tracing::warn!("mandymenu: V3.4 stopped after a script native fault");
        }
    }
    if result == ActionResult::Unavailable as i32 || result == ActionResult::Unconfirmed as i32
    {
        bridge.available = 0;
        if let Some(request) = bridge.pending.take() {
            bridge.completion = Some((request.action, ActionResult::Unavailable));
        }
    }
    crate::start::monitor_drive_input(foreground && (bridge.tracked_toggles & Feature::AutoDrive.bit() != 0 ||
        settings_live && bridge.pending.is_some_and(|request| request.action == Action::AutoDrive)));
    SCRIPT_PENDING.store(bridge.needs_script_tick(settings), Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_report_names_every_feature_and_only_selected_features() {
        assert_eq!(Feature::names(0), "");
        assert_eq!(Feature::names(Feature::VehicleGod.bit() | Feature::AutoDrive.bit()), "VehicleGod,AutoDrive");
        assert_eq!(Feature::names(u32::MAX).split(',').count(), Feature::COUNT);
    }

    #[test]
    fn player_wanted_lock_retains_its_own_script_setting_until_restored() {
        unsafe extern "C" {
            fn mandy_v34_never_wanted_test() -> i32;
        }
        // SAFETY: 该原生夹具仅操作合成的通缉组件和角色标识。
        assert_eq!(unsafe { mandy_v34_never_wanted_test() }, 0);
        let feature = Feature::NeverWanted;
        let mut bridge = Bridge::new();
        bridge.available = feature.bit();
        for (never_wanted, police_ignore, mode) in [(true, false, 1), (false, true, 2), (true, true, 3)] {
            let settings = Settings { never_wanted, police_ignore, ..Settings::default() };
            assert_eq!(settings.bytes(0)[feature as usize], 0);
            bridge.values = settings.bytes(bridge.available);
            assert_eq!(bridge.native_settings(false)[feature as usize], mode);
            assert!(bridge.needs_script_tick(bridge.native_settings(false)));
        }

        bridge.values = Settings::default().bytes(bridge.available);
        bridge.tracked_toggles = feature.bit();
        assert_eq!(bridge.native_settings(false)[feature as usize], 0);
        assert!(bridge.needs_script_tick(bridge.native_settings(false)));
    }

    #[test]
    fn full_ammunition_is_distinct_from_a_write_or_an_unavailable_binding() {
        let status = ActionResult::from_code(5);
        assert_ne!(status, ActionResult::Applied);
        assert_ne!(status, ActionResult::Unavailable);
        assert_eq!(status as u8, 5);
    }

    unsafe extern "C" {
        fn mandy_v32_test_plan(current: i64, amount: i64, out: *mut i64) -> i32;
        fn mandy_v34_test_preset_id(index: u32) -> u32;
        fn mandy_v34_test_preset_fault(capabilities: *mut u32) -> i32;
        fn mandy_v34_test_ammo_tls(scenario: u32) -> i32;
        fn mandy_v34_test_decode_reserve(encoded: u8, key: u8) -> bool;
        fn mandy_v34_test_vehicle_god(scenario: u32) -> i32;
        fn mandy_v34_test_vehicle_god_fault(scenario: u32) -> i32;
        fn mandy_v34_test_vehicle_pool_slot() -> i32;
        fn mandy_v34_test_empty_vehicle_damage_slot() -> i32;
        fn mandy_v34_test_vehicle_body_handoff() -> i32;
        fn mandy_v34_test_vehicle_body(scenario: u32) -> i32;
        fn mandy_v34_test_ragdoll_lifecycle() -> i32;
        fn mandy_v34_test_ragdoll_owner() -> i32;
        fn mandy_v34_test_reserve_pool_slot() -> i32;
        fn mandy_v34_test_reserve_lifecycle(scenario: u32) -> i32;
    }

    #[test]
    fn vehicle_protection_waits_for_both_effects_to_restore_before_handoff() {
        // SAFETY: 使用本地合成的车辆代际和原始状态。
        assert_eq!(unsafe { mandy_v34_test_vehicle_body_handoff() }, 0);
    }

    #[test]
    fn vehicle_body_protection_requires_an_existing_component_and_restores_its_original_flag() {
        for scenario in 0..=4 {
            // SAFETY: 组件、标志位及结构化异常均由本地夹具提供。
            assert_eq!(unsafe { mandy_v34_test_vehicle_body(scenario) }, 0, "scenario={scenario}");
        }
    }

    #[test]
    fn vehicle_invulnerability_tracks_the_driver_and_confirms_restore_before_handoff() {
        // SAFETY: 座位、载具代际、时间和读写回执均由本地模拟提供。
        for scenario in 0..=12 {
            assert_eq!(unsafe { mandy_v34_test_vehicle_god(scenario) }, 0, "scenario={scenario}");
        }
    }

    #[test]
    fn vehicle_invulnerability_distinguishes_retired_generations_from_unreadable_slots() {
        // SAFETY: 只读合成载具池，不访问游戏映像。
        assert_eq!(unsafe { mandy_v34_test_vehicle_pool_slot() }, 0);
    }

    #[test]
    fn vehicle_invulnerability_recognizes_only_a_proven_empty_damage_slot() {
        // SAFETY: 只读合成伤害组件表与工厂指针，不调用游戏工厂。
        assert_eq!(unsafe { mandy_v34_test_empty_vehicle_damage_slot() }, 0);
    }

    #[test]
    fn vehicle_invulnerability_keeps_recovery_only_after_a_possible_flag_write() {
        // SAFETY: 仅在本地合成测试回调中触发结构化异常。
        for scenario in 0..=4 {
            assert_eq!(unsafe { mandy_v34_test_vehicle_god_fault(scenario) }, 0, "scenario={scenario}");
        }
    }

    #[test]
    fn no_ragdoll_preserves_preexisting_state_and_restores_only_stable_owned_modes() {
        // SAFETY: 合成角色、物理模式及回执均来自本地测试入口。
        assert_eq!(unsafe { mandy_v34_test_ragdoll_lifecycle() }, 0);
    }

    #[test]
    fn no_ragdoll_reads_only_the_component_owned_by_the_target_ped() {
        // SAFETY: 测试入口只读取本地合成组件。
        assert_eq!(unsafe { mandy_v34_test_ragdoll_owner() }, 0);
    }

    #[test]
    fn no_ragdoll_receives_cleanup_status_independently_of_reserve() {
        let mut bridge = Bridge::new();
        let ragdoll = Feature::NoRagdoll as usize;
        let reserve = Feature::InfiniteReserve as usize;
        bridge.available = Feature::NoRagdoll.bit() | Feature::InfiniteReserve.bit();
        bridge.status[ragdoll] = ActionResult::Pending;
        bridge.status[reserve] = ActionResult::Pending;
        bridge.values[reserve] = 1;
        let mut settings = [u8::MAX; Feature::COUNT];
        settings[ragdoll] = ActionResult::Unconfirmed as u8;
        settings[reserve] = ActionResult::Applied as u8;
        bridge.accept_frame(NativeOutput {
            settings, action: ActionResult::Pending as i32, progress: 0, capabilities: bridge.available,
            tracked_toggles: Feature::NoRagdoll.bit() | Feature::InfiniteReserve.bit(), drive_trace: 0, checking: -1, checking_room: -1, credited: 0,
        }, false);
        assert_eq!(bridge.status[ragdoll], ActionResult::Unconfirmed);
        assert_eq!(bridge.status[reserve], ActionResult::Pending);
        assert!(bridge.needs_script_tick([0; Feature::COUNT]));

        bridge.values[ragdoll] = 1;
        settings[ragdoll] = ActionResult::Applied as u8;
        bridge.accept_frame(NativeOutput {
            settings, action: ActionResult::Pending as i32, progress: 0,
            capabilities: Feature::InfiniteReserve.bit(), tracked_toggles: Feature::InfiniteReserve.bit(), drive_trace: 0, checking: -1, checking_room: -1, credited: 0,
        }, true);
        assert_eq!(bridge.available, Feature::InfiniteReserve.bit());
        assert_eq!(bridge.tracked_toggles, Feature::InfiniteReserve.bit());
        assert_eq!(bridge.status[ragdoll], ActionResult::Unconfirmed);
        assert_eq!(bridge.status[reserve], ActionResult::Applied);
        assert!(bridge.needs_script_tick([0; Feature::COUNT]));
    }

    #[test]
    fn background_input_cannot_start_or_stop_and_resume_does_not_require_a_fresh_menu_tick() {
        let mut bridge=Bridge::new();
        assert!(!bridge.drive_controls_live(false,true));
        bridge.tracked_toggles=Feature::AutoDrive.bit();
        assert!(!bridge.drive_controls_live(true,false));
        assert!(!bridge.drive_controls_live(false,false));
        assert!(bridge.drive_controls_live(false,true));
        assert!(bridge.needs_script_tick([0;Feature::COUNT]));
    }

    #[test]
    fn auto_drive_stop_bypasses_start_readiness_and_waits_for_script_dispatch() {
        let mut bridge = Bridge::new();
        let feature = Feature::AutoDrive;
        let index = feature as usize;
        bridge.tracked_toggles = feature.bit();
        bridge.status[index] = ActionResult::Unconfirmed;
        assert_eq!(bridge.request_drive_stop(), Some(ActionResult::Pending));
        assert_eq!(bridge.drive_input(false, true), 8);
        assert_eq!(bridge.drive_input(true, true), 14);
        let frame = |status| NativeOutput {
            settings: std::array::from_fn(|feature| if feature == index { status } else { u8::MAX }),
            action: ActionResult::Pending as i32, progress: 0,
            capabilities: 0, tracked_toggles: feature.bit(), drive_trace: 0, checking: -1, checking_room: -1, credited: 0,
        };
        bridge.accept_frame(frame(u8::MAX), false);
        assert_eq!(bridge.drive_input(false, false), 8);
        bridge.accept_frame(frame(ActionResult::Unconfirmed as u8), false);
        assert_eq!(bridge.drive_input(false, false), 0);

        bridge.tracked_toggles = 0;
        bridge.pending = Some(Request { action: Action::AutoDrive, native: NativeAction::default(), since: Instant::now() });
        assert_eq!(bridge.request_drive_stop(), Some(ActionResult::DriveStopped));
        assert!(bridge.pending.is_none());
        assert_eq!(bridge.request_drive_stop(), None);
    }

    #[test]
    fn vehicle_invulnerability_keeps_cleanup_awake_without_live_settings() {
        let mut bridge = Bridge::new();
        let vehicle = Feature::VehicleGod as usize;
        let ragdoll = Feature::NoRagdoll as usize;
        let reserve = Feature::InfiniteReserve as usize;
        let capabilities = Feature::VehicleGod.bit() | Feature::RefillAmmo.bit() |
            Feature::NoRagdoll.bit() | Feature::InfiniteReserve.bit();
        bridge.available = capabilities;
        bridge.status[vehicle] = ActionResult::Pending;
        bridge.status[ragdoll] = ActionResult::Pending;
        bridge.status[reserve] = ActionResult::Pending;
        let mut settings = [u8::MAX; Feature::COUNT];
        settings[vehicle] = ActionResult::Unconfirmed as u8;
        bridge.accept_frame(NativeOutput {
            settings, action: ActionResult::Pending as i32, progress: 0, capabilities,
            tracked_toggles: Feature::VehicleGod.bit(), drive_trace: 0, checking: -1, checking_room: -1, credited: 0,
        }, false);
        assert_eq!(bridge.status[vehicle], ActionResult::Unconfirmed);
        assert_eq!(bridge.available, capabilities);
        assert_eq!(bridge.status[ragdoll], ActionResult::Pending);
        assert_eq!(bridge.status[reserve], ActionResult::Pending);
        assert!(bridge.needs_script_tick([0; Feature::COUNT]));

        settings[vehicle] = ActionResult::Applied as u8;
        bridge.accept_frame(NativeOutput {
            settings, action: ActionResult::Pending as i32, progress: 0, capabilities,
            tracked_toggles: 0, drive_trace: 0, checking: -1, checking_room: -1, credited: 0,
        }, false);
        assert_eq!(bridge.status[vehicle], ActionResult::Applied);
        assert!(!bridge.needs_script_tick([0; Feature::COUNT]));
    }

    #[test]
    fn player_god_request_survives_foreground_loss_and_refresh_delay() {
        let mut bridge = Bridge::new();
        let god = Feature::PlayerGod as usize;
        let stamina = Feature::UnlimitedStamina as usize;
        bridge.available = Feature::PlayerGod.bit() | Feature::UnlimitedStamina.bit();
        bridge.values[god] = 1;
        bridge.values[stamina] = 1;
        assert_eq!(bridge.native_settings(false)[god], 1);
        assert_eq!(bridge.native_settings(false)[stamina], 0);
        bridge.values[god] = 0;
        assert_eq!(bridge.native_settings(false)[god], 0);
    }

    #[test]
    fn player_protection_reports_fault_and_cleanup_in_background() {
        let mut bridge = Bridge::new();
        let god = Feature::PlayerGod as usize;
        let bit = Feature::PlayerGod.bit();
        bridge.available = bit;
        bridge.values[god] = 1;
        let output = |state, caps, tracked| {
            let mut status = [u8::MAX; Feature::COUNT];
            status[god] = state;
            NativeOutput { settings: status, action: 4, progress: 0, capabilities: caps,
                tracked_toggles: tracked, drive_trace: 0, checking: -1, checking_room: -1, credited: 0 }
        };
        bridge.accept_frame(output(0, bit, bit), false);
        assert_eq!(bridge.status[god], ActionResult::Applied);
        bridge.accept_frame(output(3, 0, bit), false);
        assert_eq!(bridge.status[god], ActionResult::Unconfirmed);
        bridge.accept_frame(output(0, 0, 0), false);
        assert_eq!(bridge.status[god], ActionResult::Unavailable);
        bridge.status[god] = ActionResult::Applied;
        bridge.accept_frame(output(1, 0, 0), false);
        assert_eq!(bridge.status[god], ActionResult::Unavailable);
    }

    #[test]
    fn v22_scene_contract_exists_and_has_nonoverlapping_capabilities() {
        // 需要为天气、挡门、饰品、体型与生命绑定分配独立能力。
        assert_eq!(Feature::PlayerGod as usize, 23);
        assert_eq!(Feature::PlayerGod.bit() & Feature::NeverWanted.bit(), 0);
        assert_eq!(Feature::ManualWeather.bit().count_ones(),1);
        unsafe extern "C" { fn mandy_v22_test_leases() -> i32; }
        assert_eq!(unsafe { mandy_v22_test_leases() },0);
        assert_eq!(std::mem::size_of::<NativeOutput>() % 8, 0);
    }

    #[test]
    fn power_fault_tracks_only_until_restored() {
        let mut bridge = Bridge::new();
        let power = Feature::VehiclePower as usize;
        bridge.available = Feature::VehiclePower.bit() | Feature::VehicleGod.bit();
        bridge.values[power]=2;
        let frame=|result: ActionResult, tracked_toggles|{
            let mut settings=[u8::MAX;Feature::COUNT];
            settings[power]=result as u8;
            NativeOutput { settings, action: ActionResult::Pending as i32, progress: 0, capabilities: Feature::VehicleGod.bit(),
                tracked_toggles, drive_trace: 0, checking: -1, checking_room: -1, credited: 0 }
        };
        bridge.accept_frame(frame(ActionResult::Unconfirmed,Feature::VehiclePower.bit()),true);
        assert_eq!(bridge.status[power],ActionResult::Unconfirmed);
        assert!(bridge.needs_script_tick(bridge.values));
        bridge.accept_frame(frame(ActionResult::Applied,0),false);
        assert_eq!(bridge.status[power],ActionResult::Unavailable);
        assert!(!bridge.needs_script_tick(bridge.values));
    }

    #[test]
    fn vehicle_fault_before_flag_write_reports_unavailable_without_a_recovery_debt() {
        let mut bridge = Bridge::new();
        let vehicle = Feature::VehicleGod as usize;
        bridge.available = Feature::VehicleGod.bit() | Feature::NoRagdoll.bit();
        bridge.status[vehicle] = ActionResult::Pending;
        bridge.values[vehicle] = 1;
        let mut settings = [u8::MAX; Feature::COUNT];
        settings[vehicle] = ActionResult::Unavailable as u8;
        bridge.accept_frame(NativeOutput {
            settings, action: ActionResult::Pending as i32, progress: 0,
            capabilities: Feature::NoRagdoll.bit(), tracked_toggles: 0, drive_trace: 0, checking: -1, checking_room: -1, credited: 0,
        }, true);
        assert_eq!(bridge.status[vehicle], ActionResult::Unavailable);
        assert_eq!(bridge.available, Feature::NoRagdoll.bit());
        assert!(!bridge.needs_script_tick(bridge.values));
    }

    #[test]
    fn vehicle_setting_distinguishes_lost_focus_or_heartbeat_from_user_switching_off() {
        let mut bridge = Bridge::new();
        let vehicle = Feature::VehicleGod as usize;
        let ragdoll = Feature::NoRagdoll as usize;
        let reserve = Feature::InfiniteReserve as usize;
        bridge.available = Feature::VehicleGod.bit() | Feature::NoRagdoll.bit() | Feature::InfiniteReserve.bit();
        bridge.values[vehicle] = 1;
        bridge.values[ragdoll] = 1;
        bridge.values[reserve] = 1;
        bridge.foreground = true;
        bridge.sent = Some(Instant::now());
        assert_eq!(bridge.native_settings(bridge.settings_live())[vehicle], 1);

        for foreground in [true, false] {
            bridge.foreground = foreground;
            bridge.sent = Some(Instant::now() - Duration::from_secs(if foreground { 4 } else { 0 }));
            let suspended = bridge.native_settings(bridge.settings_live());
            assert_eq!([suspended[vehicle], suspended[ragdoll], suspended[reserve]], [2, 0, 0]);
            assert!(!bridge.needs_script_tick(suspended));
            bridge.tracked_toggles = Feature::VehicleGod.bit();
            assert!(bridge.needs_script_tick(suspended));
            bridge.tracked_toggles = 0;
        }

        bridge.values[vehicle] = 0;
        assert_eq!(bridge.native_settings(bridge.settings_live())[vehicle], 0);
    }

    #[test]
    fn ammo_lock_accepts_the_stock_and_relocated_darner_tls_windows() {
        // SAFETY: 所有读回均来自本地合成入口和 thunk 数据。
        for scenario in 0..=2 {
            assert_eq!(unsafe { mandy_v34_test_ammo_tls(scenario) }, 0, "scenario={scenario}");
        }
    }

    #[test]
    fn ammo_lock_rejects_modified_code_and_incorrect_tls_thunks() {
        // SAFETY: 所有读回均来自本地合成入口和 thunk 数据。
        for scenario in 3..=10 {
            assert_eq!(unsafe { mandy_v34_test_ammo_tls(scenario) }, 0, "scenario={scenario}");
        }
    }

    #[test]
    fn reserve_pool_releases_confirmed_vacant_slots_and_keeps_unknown_ones() {
        // SAFETY: 测试入口使用本地合成实体池。
        assert_eq!(unsafe { mandy_v34_test_reserve_pool_slot() }, 0);
    }

    #[test]
    fn reserve_reads_the_game_flag_without_calling_its_getter() {
        // SAFETY: 纯字节解码，无游戏状态。
        unsafe {
            for (encoded, key, enabled) in [
                (0, 0, true), (128, 0, false), (0, 1, true), (32, 1, false),
                (1, 128, true), (65, 128, false), (3, 129, true), (19, 129, false),
            ] {
                assert_eq!(mandy_v34_test_decode_reserve(encoded, key), enabled,
                    "encoded={encoded:#04x}, key={key:#04x}");
            }
        }
    }

    #[test]
    fn reserve_lifecycle_restores_only_the_original_generation() {
        // SAFETY: 合成角色及读写回调均由本地测试入口提供。
        assert_eq!(unsafe { mandy_v34_test_reserve_lifecycle(0) }, 0);
    }

    #[test]
    fn reserve_lifecycle_preserves_a_flag_enabled_by_the_game() {
        // SAFETY: 合成角色及读写回调均由本地测试入口提供。
        assert_eq!(unsafe { mandy_v34_test_reserve_lifecycle(1) }, 0);
        assert_eq!(unsafe { mandy_v34_test_reserve_lifecycle(5) }, 0);
    }

    #[test]
    fn reserve_lifecycle_keeps_cleanup_pending_after_an_unconfirmed_restore() {
        // SAFETY: 合成角色及读写回调均由本地测试入口提供。
        assert_eq!(unsafe { mandy_v34_test_reserve_lifecycle(2) }, 0);
    }

    #[test]
    fn reserve_lifecycle_restores_unconfirmed_activation_without_repeating_it() {
        // SAFETY: 合成角色及读写回调均由本地测试入口提供。
        assert_eq!(unsafe { mandy_v34_test_reserve_lifecycle(3) }, 0);
    }

    #[test]
    fn reserve_lifecycle_retries_a_confirmed_old_flag_after_cooldown() {
        // SAFETY: 合成角色、时间及读写回调均由本地测试入口提供。
        assert_eq!(unsafe { mandy_v34_test_reserve_lifecycle(4) }, 0);
    }

    #[test]
    fn disabled_reserve_accepts_recovery_status_without_live_settings() {
        let mut bridge = Bridge::new();
        let reserve = Feature::InfiniteReserve as usize;
        bridge.available = Feature::InfiniteReserve.bit() | Feature::Traffic.bit();
        bridge.status[reserve] = ActionResult::Pending;
        let mut settings = [u8::MAX; Feature::COUNT];
        settings[reserve] = ActionResult::Unconfirmed as u8;
        settings[Feature::Traffic as usize] = ActionResult::Applied as u8;
        bridge.accept_frame(NativeOutput {
            settings, action: ActionResult::Pending as i32, progress: 0, capabilities: bridge.available,
            tracked_toggles: Feature::InfiniteReserve.bit(), drive_trace: 0, checking: -1, checking_room: -1, credited: 0,
        }, false);
        assert_eq!(bridge.status[reserve], ActionResult::Unconfirmed);
        assert_eq!(bridge.status[Feature::Traffic as usize], ActionResult::Unavailable);
        assert!(bridge.completion.is_none());
    }

    #[test]
    fn tracked_reserve_keeps_the_hook_awake_until_recovery_finishes() {
        let mut bridge = Bridge::new();
        let reserve = Feature::InfiniteReserve as usize;
        let mut settings = [u8::MAX; Feature::COUNT];
        settings[reserve] = ActionResult::Unconfirmed as u8;
        bridge.accept_frame(NativeOutput {
            settings, action: ActionResult::Pending as i32, progress: 0, capabilities: 0,
            tracked_toggles: Feature::InfiniteReserve.bit(), drive_trace: 0, checking: -1, checking_room: -1, credited: 0,
        }, false);
        assert!(bridge.needs_script_tick([0; Feature::COUNT]));
        settings[reserve] = ActionResult::Applied as u8;
        bridge.accept_frame(NativeOutput {
            settings, action: ActionResult::Pending as i32, progress: 0, capabilities: 0, tracked_toggles: 0, drive_trace: 0, checking: -1, checking_room: -1, credited: 0,
        }, false);
        assert_eq!(bridge.status[reserve], ActionResult::Unconfirmed);
        assert!(!bridge.needs_script_tick([0; Feature::COUNT]));
    }

    #[test]
    fn revoked_reserve_capability_keeps_activation_failure_after_recovery() {
        let mut bridge = Bridge::new();
        let reserve = Feature::InfiniteReserve as usize;
        bridge.available = Feature::InfiniteReserve.bit();
        bridge.values[reserve] = 1;
        let mut settings = [u8::MAX; Feature::COUNT];
        settings[reserve] = ActionResult::Unconfirmed as u8;
        bridge.accept_frame(NativeOutput {
            settings, action: ActionResult::Pending as i32, progress: 0, capabilities: 0,
            tracked_toggles: Feature::InfiniteReserve.bit(), drive_trace: 0, checking: -1, checking_room: -1, credited: 0,
        }, true);
        settings[reserve] = ActionResult::Applied as u8;
        bridge.accept_frame(NativeOutput {
            settings, action: ActionResult::Pending as i32, progress: 0, capabilities: 0, tracked_toggles: 0, drive_trace: 0, checking: -1, checking_room: -1, credited: 0,
        }, true);
        assert_eq!(bridge.status[reserve], ActionResult::Unconfirmed);
        assert!(!bridge.needs_script_tick([0; Feature::COUNT]));
    }

    #[test]
    fn resource_refills_require_control_and_do_not_write_while_disabled() {
        unsafe extern "C" { fn mandy_v34_test_resource_refills() -> i32; }
        assert_eq!(unsafe { mandy_v34_test_resource_refills() }, 0);
        let mask = Feature::UnlimitedFocus.bit() | Feature::UnlimitedStamina.bit();
        assert_eq!(Settings::default().bytes(mask)[Feature::UnlimitedFocus as usize], 0);
        let settings = Settings { unlimited_focus: true, unlimited_stamina: true, ..Settings::default() };
        assert_eq!(settings.bytes(mask)[Feature::UnlimitedFocus as usize], 1);
        assert_eq!(settings.bytes(mask)[Feature::UnlimitedStamina as usize], 1);
        assert_eq!(settings.bytes(0)[Feature::UnlimitedFocus as usize], 0);
        assert_eq!(ActionResult::from_code(11), ActionResult::FocusLocked);
    }

    #[test]
    fn tracker_removal_only_writes_known_trackers_and_requires_readback() {
        unsafe extern "C" { fn mandy_v34_test_tracker(scenario: u32) -> i32; }
        for scenario in 0..8 {
            assert_eq!(unsafe { mandy_v34_test_tracker(scenario) }, 0, "scenario {scenario}");
        }
        assert_eq!(ActionResult::from_code(10), ActionResult::TrackerAbsent);
    }

    #[test]
    fn weapon_presets_match_the_four_title_loadouts() {
        // SAFETY: 纯索引查询，与游戏映像和运行状态无关。
        unsafe {
            let ids = [0xFCAFBFAA, 0x8FC3EC57, 0x487FAADF, 0xDCEF21B9];
            for (index, expected) in ids.into_iter().enumerate() {
                assert_eq!(mandy_v34_test_preset_id(index as u32), expected);
            }
            assert_eq!(mandy_v34_test_preset_id(4), 0);
            assert_eq!(mandy_v34_test_preset_id(u32::MAX), 0);
            let mut action = NativeAction::default();
            assert_eq!(mandy_v34_capture_action(0, Feature::WeaponPresets as u32, 0, &mut action),
                ActionResult::Unavailable as i32);
        }
    }

    #[test]
    fn weapon_preset_fault_completes_once_and_keeps_repair_and_density() {
        let mut bridge = Bridge::new();
        let survivors = Feature::RepairVehicle.bit() | Feature::Traffic.bit() | Feature::Pedestrians.bit();
        bridge.available = survivors | Feature::WeaponPresets.bit();
        let action = Action::WeaponPreset(0);
        bridge.pending = Some(Request { action, native: NativeAction::default(), since: Instant::now() });
        let mut capabilities = bridge.available;
        // SAFETY: 测试只触发预设处理器内的合成异常，输出指针在调用期间有效。
        let status = unsafe { mandy_v34_test_preset_fault(&mut capabilities) };
        assert_eq!(status, ActionResult::Unconfirmed as i32);
        let mut settings = [u8::MAX; Feature::COUNT];
        settings[Feature::Traffic as usize] = ActionResult::Applied as u8;
        bridge.accept_frame(NativeOutput { settings, action: status, progress: 2, capabilities,
            tracked_toggles: 0 , drive_trace: 0, checking: -1, checking_room: -1, credited: 0,}, true);

        assert_eq!(bridge.available, survivors);
        assert_eq!(bridge.status[Feature::Traffic as usize], ActionResult::Applied);
        assert_eq!(bridge.completion.take(), Some((action, ActionResult::Unconfirmed)));
        assert!(bridge.pending.is_none());
        bridge.expire();
        assert!(bridge.completion.is_none());
    }

    #[test]
    fn settings_bytes_exclude_unavailable_features() {
        let inputs = Settings {
            no_ragdoll: true,
            vehicle_power: 2,
            traffic: 1,
            infinite_reserve: true,
            ..Settings::default()
        };
        let available = Feature::NoRagdoll.bit() | Feature::Traffic.bit();
        let values = inputs.bytes(available);
        assert_eq!(values[Feature::NoRagdoll as usize], 1);
        assert_eq!(values[Feature::Traffic as usize], 1);
        assert_eq!(values[Feature::VehiclePower as usize], 0);
        assert_eq!(values[Feature::InfiniteReserve as usize], 0);
    }

    #[test]
    fn noclip_can_keep_collision_disabled_without_moving_in_the_menu() {
        let feature = Feature::Noclip;
        let mut settings = Settings { noclip: true, ..Settings::default() };
        assert_eq!(settings.bytes(feature.bit())[feature as usize], 2);
        settings.noclip_movement = true;
        assert_eq!(settings.bytes(feature.bit())[feature as usize], 1);
        settings.noclip = false;
        assert_eq!(settings.bytes(feature.bit())[feature as usize], 0);
    }

    #[test]
    fn vehicle_travel_v1_bridge_keeps_existing_indices_and_polls_independently() {
        assert_eq!(Feature::Waypoint as usize, 5);
        assert_eq!(Feature::NeverWanted as usize, 24);
        assert_eq!(Feature::ShortTeleport as usize, 25);
        assert_eq!(ActionResult::from_code(23), ActionResult::TravelPassenger);
        assert_eq!(ActionResult::from_code(24), ActionResult::TravelGroundOnly);
        assert_eq!(ActionResult::from_code(25), ActionResult::TravelDriveBusy);
        let settings = Settings { short_teleport_poll: true, ..Settings::default() };
        let bytes = settings.bytes(Feature::Waypoint.bit() | Feature::ShortTeleport.bit());
        assert_eq!(bytes[Feature::Waypoint as usize], 0);
        assert_eq!(bytes[Feature::ShortTeleport as usize], 1);
    }

    #[test]
    fn vehicle_travel_v1_native_contract() {
        unsafe extern "C" { fn mandy_v34_test_travel() -> i32; }
        // SAFETY: 原生夹具使用合成坐标、请求与座位状态。
        assert_eq!(unsafe { mandy_v34_test_travel() }, 0);
    }

    #[test]
    fn waypoint_waits_for_ground_longer_than_immediate_actions() {
        let mut bridge = Bridge::new();
        bridge.pending = Some(Request {
            action: Action::Waypoint,
            native: NativeAction::default(),
            since: Instant::now() - Duration::from_secs(2),
        });
        bridge.expire();
        assert!(bridge.pending.is_some());
        assert!(bridge.needs_script_tick([0; Feature::COUNT]));
        assert!(bridge.completion.is_none());
        bridge.pending.as_mut().unwrap().since = Instant::now() - Duration::from_secs(6);
        bridge.expire();
        assert_eq!(bridge.completion, Some((Action::Waypoint, ActionResult::WaypointNoLanding)));
        assert!(!bridge.needs_script_tick([0; Feature::COUNT]));
    }

    #[test]
    fn expired_action_is_not_dispatched_or_reported_as_applied() {
        let mut bridge = Bridge::new();
        bridge.pending = Some(Request {
            action: Action::RepairVehicle,
            native: NativeAction::default(),
            since: Instant::now() - Duration::from_secs(20),
        });
        bridge.expire();
        assert!(bridge.pending.is_none());
        assert_eq!(bridge.completion, Some((Action::RepairVehicle, ActionResult::NotReady)));
    }

    #[test]
    fn cash_limit_status_preserves_exact_fit_and_the_reported_balance() {
        let mut gameplay = Gameplay::default();
        assert!(!gameplay.cash_at_limit_for(100));

        for amount in [100, 1_000, 10_000] {
            for (cash, at_limit) in [
                (0, false), (CASH_LIMIT - amount, false), (CASH_LIMIT - amount + 1, true),
                (CASH_LIMIT, true), (CASH_LIMIT + 1, true), (2_000_000_000, true),
            ] {
                gameplay.wallet = Some(Wallet { cash, ..Wallet::default() });
                assert_eq!(gameplay.cash_at_limit_for(amount), at_limit);
                assert_eq!(gameplay.cash(), Some(cash));
            }
        }
    }

    #[test]
    fn wallet_probe_names_distinguish_cash_items_from_actor_and_balance_failures() {
        for (phase, expected) in [
            (1, "player_handle"), (4, "inventory_not_ready"), (7, "owner_changed"),
            (8, "balance_mismatch"), (9, "ambiguous_cash_item"), (10, "missing_cash_item"),
        ] {
            assert_eq!(wallet_probe_phase(phase), expected);
        }
    }

    #[test]
    fn native_amount_planner_accepts_only_fixed_tiers_up_to_the_cash_limit() {
        // SAFETY: 测试持有可写输出，金额规划入口不接触游戏。
        unsafe {
            for amount in [100, 1_000, 10_000] {
                let mut next = -1;
                assert_eq!(mandy_v32_test_plan(0, amount, &mut next), APPLIED);
                assert_eq!(next, amount);
                assert_eq!(mandy_v32_test_plan(CASH_LIMIT - amount, amount, &mut next), APPLIED);
                assert_eq!(next, CASH_LIMIT);

                for current in [CASH_LIMIT - amount + 1, CASH_LIMIT, CASH_LIMIT + 1, 2_000_000_000] {
                    next = -1;
                    assert_eq!(mandy_v32_test_plan(current, amount, &mut next), CAPPED);
                    assert_eq!(next, -1);
                }
            }
            for amount in [-100, 0, 1, 357, 999, 10_001, CASH_LIMIT, i64::MAX] {
                let mut next = -1;
                assert_eq!(mandy_v32_test_plan(0, amount, &mut next), INVALID_AMOUNT);
                assert_eq!(next, -1);
            }
            for current in [-1, 2_000_000_001, i64::MAX] {
                let mut next = -1;
                assert_eq!(mandy_v32_test_plan(current, 100, &mut next), FAULT);
                assert_eq!(next, -1);
            }
            assert_eq!(mandy_v34_bind(0), 0);
            assert_eq!(mandy_v32_capabilities(0), 0);
        }
    }
}
    #[test]
    fn native_bank_planning_and_vehicle_flags_preserve_their_bounds() {
        unsafe extern "C" { fn mandy_test_buckme_and_vehicle_bits() -> i32; }
        assert_eq!(unsafe { mandy_test_buckme_and_vehicle_bits() }, 0);
        let available = Feature::BuckMe.bit() | Feature::VehicleGod.bit() | Feature::VehicleComplete.bit();
        let settings = Settings { checking_poll: true, vehicle_god: true, vehicle_complete: true, ..Settings::default() };
        let mut bridge = Bridge::new();
        bridge.available = available;
        bridge.values = settings.bytes(available);
        assert_eq!(bridge.native_settings(false)[Feature::VehicleComplete as usize], 0);
        assert_eq!(bridge.native_settings(false)[Feature::VehicleGod as usize], VEHICLE_GOD_SUSPENDED);
        let action = Action::CreditBuckMe(10_000);
        bridge.pending = Some(Request { action, native: NativeAction::default(), since: Instant::now() });
        let output = |progress, action, credited, tracked_toggles| NativeOutput {
            settings: [u8::MAX; Feature::COUNT], action, progress, capabilities: available,
            tracked_toggles, drive_trace: 0, checking: -1, checking_room: -1, credited,
        };
        bridge.accept_frame(output(3, ActionResult::Pending as i32, 0, 0), true);
        assert!(bridge.pending.is_some());
        assert!(bridge.completion.is_none());
        bridge.accept_frame(output(2, ActionResult::AccountPartial as i32, 2_500, Feature::VehicleComplete.bit()), true);
        assert_eq!(bridge.completion.take(), Some((action, ActionResult::AccountPartial)));
        assert!(bridge.pending.is_none());
        assert_eq!(bridge.credited, 2_500);
        assert!(bridge.needs_script_tick([0; Feature::COUNT]));
        bridge.accept_frame(output(2, ActionResult::Applied as i32, 2_500, 0), true);
        assert!(bridge.completion.is_none());
        assert!(!bridge.needs_script_tick([0; Feature::COUNT]));
        bridge.complete(action, ActionResult::Unconfirmed);
        assert!(bridge.checking_blocked);
    }
