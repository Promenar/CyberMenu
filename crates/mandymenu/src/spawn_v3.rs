//! 状态、翻译和输入映射。游戏操作继续经过已有的 MandyMenu 调用路径。
use super::*;
use crate::overlay::{Frame, Mode, Row, Target};
#[path = "v3_state.rs"]
mod v3_state;
#[path = "npc_v2.rs"]
pub(super) mod npc;
use v3_state::{ExtraPage, Navigation, Preferences, Switches, View, move_selection};
#[path = "gameplay_v32.rs"]
pub(super) mod gameplay;
use gameplay::{Action, ActionResult, CASH_LIMIT, CashResult, Feature, Gameplay, Settings, ShortDirection};
#[path = "hotkeys_v3.rs"]
mod hotkeys;
#[path = "shortcuts_v21.rs"]
mod shortcuts;
#[path = "scene_v22.rs"]
mod scene;
#[path = "avatar_v22.rs"]
pub(super) mod avatar;
use hotkeys::{Bindings, Chord, Edges};
#[path = "catalog_v341.rs"]
pub(super) mod catalog;
#[path = "catalog_metadata_v23.rs"]
mod catalog_metadata;
#[path = "catalog_menu_v23.rs"]
mod gallery;
#[path = "police_v24.rs"]
pub(super) mod police;
#[path = "task_actions_v25.rs"]
pub(super) mod task_actions;

use crate::menu_keys::{Command, Keyboard};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Entry {
    Npc(npc::Op),
    Scene(scene::Op),
    Existing(Choice),
    Open(ExtraPage),
    Setting(Setting),
    Action(Action),
    CheckingBalance,
    PoliceSupport,
    PoliceWithdraw,
    PoliceStatus,
    PoliceResponse,
    PoliceIdentity,
    PoliceDismiss,
    PoliceBatch,
    PlayerAction(task_actions::Op),
}

struct NamedWeapon {
    name: String,
    hash: u32,
    item_type: u32,
    item_index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Setting {
    NoRagdoll,
    InfiniteReserve,
    VehicleGod,
    VehicleComplete,
    UnlimitedNitrous,
    VehiclePower,
    Noclip,
    Traffic,
    Pedestrians,
    UnlimitedStamina,
    UnlimitedFocus,
}

impl Setting {
    fn feature(self) -> Feature {
        match self {
            Self::NoRagdoll => Feature::NoRagdoll,
            Self::InfiniteReserve => Feature::InfiniteReserve,
            Self::VehicleGod => Feature::VehicleGod,
            Self::VehicleComplete => Feature::VehicleComplete,
            Self::UnlimitedNitrous => Feature::UnlimitedNitrous,
            Self::VehiclePower => Feature::VehiclePower,
            Self::Noclip => Feature::Noclip,
            Self::Traffic => Feature::Traffic,
            Self::Pedestrians => Feature::Pedestrians,
            Self::UnlimitedStamina => Feature::UnlimitedStamina,
            Self::UnlimitedFocus => Feature::UnlimitedFocus,
        }
    }

    fn name(self) -> (&'static str, &'static str) {
        match self {
            Self::NoRagdoll => ("防止布娃娃倒地", "No ragdoll"),
            Self::InfiniteReserve => ("无限备弹", "Unlimited reserve"),
            Self::VehicleGod => ("载具无敌", "Vehicle invulnerability"),
            Self::VehicleComplete => ("完全无敌【实验性】", "Full invulnerability [Experimental]"),
            Self::UnlimitedNitrous => ("无限氮气", "Unlimited nitrous"),
            Self::VehiclePower => ("引擎强化", "Engine boost"),
            Self::Noclip => ("穿墙移动", "No-clip"),
            Self::Traffic => ("车流密度", "Traffic density"),
            Self::Pedestrians => ("人流密度", "Pedestrian density"),
            Self::UnlimitedStamina => ("无限耐力", "Unlimited stamina"),
            Self::UnlimitedFocus => ("无限专注度", "Unlimited focus"),
        }
    }

    fn detail(self) -> (&'static str, &'static str) {
        match self {
            Self::NoRagdoll => ("防止当前角色因撞击或跌落触发布娃娃倒地。关闭或离开当前角色时恢复它原有的设置。\n\n仅本次会话。", "Prevent impact and fall ragdoll for the current player. Restore the previous setting when you turn it off or leave that character.\n\n"),
            Self::InfiniteReserve => ("开火消耗弹匣，换弹时备弹不会减少。\n\n仅本次会话。", "Firing uses clip rounds. Reloading does not consume reserve ammunition.\n\n"),
            Self::VehicleGod => ("保护你正在驾驶的载具。关闭、下车、换到乘客位或换车时恢复旧车原有防护。开关开启时，自动保护下一辆你驾驶的载具。\n\n仅本次会话。", "Protect the vehicle you are driving. Turning this off, exiting, moving to a passenger seat or switching vehicles restores the previous protection. While enabled, protection follows you to the next vehicle you drive.\n\n"),
            Self::VehicleComplete => ("尝试防止前保险杠下格栅等外壳脱落。只保护当前驾驶的车辆。关闭、下车或换车时恢复原车受损规则。可以记住开关。", "Try to keep lower front bumper parts attached. Protection applies to the vehicle you drive and restores its damage rules when disabled, exiting or switching. "),
            Self::UnlimitedNitrous => ("只补充当前驾驶车辆已安装的氮气。换车后重新判断，关闭后恢复正常消耗。", "Refill installed nitrous on the vehicle you are driving. Eligibility follows the active driver and consumption resumes when disabled."),
            Self::VehiclePower => ("只强化当前驾驶的载具。恢复原厂、下车或换车时撤销。", "Only while driving. Stock, exit or change vehicles to restore."),
            Self::Noclip => ("步行时开启。关闭菜单后用 WASD 平移。退出穿墙前，先走出障碍物。\n\n仅本次会话。", "Enable while on foot. Close the menu and move with WASD. Leave obstacles before switching off no-clip.\n\n"),
            Self::Traffic => ("调整场景中的车流密度。", "Adjust traffic density in the scene."),
            Self::Pedestrians => ("调整场景中的人流密度。", "Adjust pedestrian density in the scene."),
            Self::UnlimitedStamina => ("持续补充当前可操作角色的耐力，关闭后恢复正常消耗。",
                "Refill stamina for the controllable player. Turning it off restores normal depletion."),
            Self::UnlimitedFocus => ("剧情解锁后，当前角色发动专注时自动补充，关闭后恢复正常消耗。",
                "Refill focus while the current player is using it after the story unlock. Turning it off restores normal depletion."),
        }
    }

    fn toggle(self, settings: &Settings) -> Option<bool> {
        match self {
            Self::NoRagdoll => Some(settings.no_ragdoll),
            Self::InfiniteReserve => Some(settings.infinite_reserve),
            Self::VehicleGod => Some(settings.vehicle_god),
            Self::VehicleComplete => Some(settings.vehicle_complete),
            Self::UnlimitedNitrous => Some(settings.unlimited_nitrous),
            Self::Noclip => Some(settings.noclip),
            Self::UnlimitedStamina => Some(settings.unlimited_stamina),
            Self::UnlimitedFocus => Some(settings.unlimited_focus),
            _ => None,
        }
    }

    fn has_request(self, settings: &Settings) -> bool {
        match self {
            Self::VehiclePower => settings.vehicle_power != 0,
            Self::Traffic => settings.traffic != 0,
            Self::Pedestrians => settings.pedestrians != 0,
            _ => self.toggle(settings) == Some(true),
        }
    }

    fn clear(self, settings: &mut Settings) {
        match self {
            Self::NoRagdoll => settings.no_ragdoll = false,
            Self::InfiniteReserve => settings.infinite_reserve = false,
            Self::VehicleGod => { settings.vehicle_god = false; settings.vehicle_complete = false; }
            Self::VehicleComplete => settings.vehicle_complete = false,
            Self::UnlimitedNitrous => settings.unlimited_nitrous = false,
            Self::VehiclePower => settings.vehicle_power = 0,
            Self::Noclip => settings.noclip = false,
            Self::Traffic => settings.traffic = 0,
            Self::Pedestrians => settings.pedestrians = 0,
            Self::UnlimitedStamina => settings.unlimited_stamina = false,
            Self::UnlimitedFocus => settings.unlimited_focus = false,
        }
    }

    fn resource_refill(self) -> bool { matches!(self, Self::UnlimitedStamina | Self::UnlimitedFocus) }

    fn value(self, settings: &Settings) -> (&'static str, &'static str) {
        match self {
            Self::VehiclePower => [("原厂", "Stock"), ("2×", "2×"), ("5×", "5×")][usize::from(settings.vehicle_power)],
            Self::Traffic | Self::Pedestrians => {
                let value = if self == Self::Traffic { settings.traffic } else { settings.pedestrians };
                [("原始", "Default"), ("减半", "Half"), ("关闭", "Off")][usize::from(value)]
            }
            _ if self.toggle(settings) == Some(true) => ("开启", "On"),
            _ => ("关闭", "Off"),
        }
    }

    fn change(self, settings: &mut Settings) {
        match self {
            Self::NoRagdoll => settings.no_ragdoll = !settings.no_ragdoll,
            Self::InfiniteReserve => settings.infinite_reserve = !settings.infinite_reserve,
            Self::VehicleGod => {
                settings.vehicle_god = !settings.vehicle_god;
                if !settings.vehicle_god { settings.vehicle_complete = false; }
            }
            Self::VehicleComplete => {
                settings.vehicle_complete = !settings.vehicle_complete;
                if settings.vehicle_complete { settings.vehicle_god = true; }
            }
            Self::UnlimitedNitrous => settings.unlimited_nitrous = !settings.unlimited_nitrous,
            Self::VehiclePower => settings.vehicle_power = (settings.vehicle_power + 1) % 3,
            Self::Noclip => settings.noclip = !settings.noclip,
            Self::Traffic => settings.traffic = (settings.traffic + 1) % 3,
            Self::Pedestrians => settings.pedestrians = (settings.pedestrians + 1) % 3,
            Self::UnlimitedStamina => settings.unlimited_stamina = !settings.unlimited_stamina,
            Self::UnlimitedFocus => settings.unlimited_focus = !settings.unlimited_focus,
        }
    }
}

pub(super) struct Menu {
    prefs: Preferences,
    applied: Switches,
    revision: u64,
    focused: bool,
    changed: bool,
    npc: npc::Book,
    gameplay: Gameplay,
    settings: Settings,
    nav: Navigation,
    keys: Keyboard,
    parked: [Option<PageState>; MAIN.len()],
    top: usize,
    free: bool,
    picker: Option<(Entry, usize)>,
    weapons: Vec<NamedWeapon>,
    gallery: gallery::Gallery,
    vehicle_groups: Vec<VehicleGroup>,
    catalog_generation: Option<u32>,
    police_status: police::Status,
    police_crews: Option<police::CrewProgress>,
    police_hud: Option<crate::overlay::PoliceHud>,
    police_withdrawing: bool,
    police_manual_queued: bool,
    police_batch: Option<police::Batch>,
    police_dismissal: Option<police::Dismissal>,
    police_dismissing: bool,
    task_actions: task_actions::View,
    notice: Option<(String, String)>,
    selected_setting: Option<Setting>,
    travel_pending: Option<Action>,
    checking_pending: bool,
    weather_current: u8,
    pub(super) body_actor: Option<u8>,
    wardrobe_ready: bool,
    looks: Vec<(u32,u32)>,
    looks_model:u64,
    clothes_gender: Option<u8>,
    appearance: avatar::Job,
    appearance_polled: Option<Instant>,
    bindings: Bindings,
    hotkey_edges: Edges,
    binding: Option<BindingEdit>,
    binding_release: bool,
    toast_until: Option<std::time::Instant>,
    shortcut_action: Option<Action>,
}

impl Menu {
    pub fn load(models: &[String]) -> Self {
        let prefs = path().and_then(|path| std::fs::read_to_string(path).ok())
            .map_or_else(Preferences::default, |text| Preferences::decode(&text));
        let bindings = path().map_or_else(|| Bindings::decode(""), |path| read_bindings(&path));
        let settings = Self::requested_settings(prefs);
        Self {
            prefs, applied: Switches::default(), revision: 1, focused: false, changed: false,
            npc: npc::Book::load(),
            gameplay: Gameplay::default(), settings, nav: Navigation { category: Some(0), view: View::Section },
            keys: Keyboard::default(), parked: Default::default(), top: 0, free: false, picker: None,
            vehicle_groups: vehicle_groups(models, VEHICLE_CATALOG),
            weapons: Vec::new(), gallery: gallery::Gallery::default(), catalog_generation: None, police_status: police::Status::default(), notice: None, selected_setting: None, travel_pending: None, checking_pending: false,
            police_crews: None,
            police_hud: None,
            police_withdrawing: false,
            police_manual_queued: false,
            police_batch: None,
            police_dismissal: None,
            police_dismissing: false,
            task_actions: task_actions::View::default(),
            bindings, hotkey_edges: Edges::default(), binding: None, binding_release: false,
            toast_until: None, shortcut_action: None,
            weather_current:0, body_actor:None, wardrobe_ready:false, looks:Vec::new(),looks_model:0,
            clothes_gender:None,appearance:Default::default(),appearance_polled:None,
        }
    }

    fn tr<'a>(&self, zh: &'a str, en: &'a str) -> &'a str {
        if self.prefs.english { en } else { zh }
    }

    fn revise(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    fn notice(&mut self, zh: impl Into<String>, en: impl Into<String>) {
        self.notice = Some((zh.into(), en.into()));
        if self.toast_until.is_some() { self.start_toast(); }
    }

    fn start_toast(&mut self) {
        self.toast_until = Some(std::time::Instant::now() + std::time::Duration::from_millis(1800));
    }

    fn start_catalog(&mut self, base: usize) {
        if let Some(generation) = self.catalog_generation.take() { catalog::cancel(generation); }
        if SCRIPT.hooked.load(Ordering::Relaxed) {
            self.catalog_generation = Some(catalog::start(base));
        }
    }

    fn notice_result(&mut self, name: (&str, &str), result: ActionResult, feature: Feature) {
        let (zh, en) = result_text(result, feature);
        self.notice(format!("{} · {zh}", name.0), format!("{} · {en}", name.1));
    }

    fn notice_action(&mut self, action: Action, result: ActionResult) {
        let (name, feature, _) = action_info(action);
        self.notice_result(name, result, feature);
    }

    fn save(&mut self) {
        self.prefs.vehicle_complete = self.settings.vehicle_complete;
        self.prefs.no_ragdoll = self.settings.no_ragdoll;
        self.prefs.infinite_reserve = self.settings.infinite_reserve;
        self.prefs.noclip = self.settings.noclip;
        self.prefs.vehicle_power = self.settings.vehicle_power;
        self.prefs.traffic = self.settings.traffic;
        self.prefs.pedestrians = self.settings.pedestrians;
        self.prefs.vehicle_god = self.settings.vehicle_god;
        self.prefs.unlimited_nitrous = self.settings.unlimited_nitrous;
        self.prefs.unlimited_stamina = self.settings.unlimited_stamina;
        self.prefs.unlimited_focus = self.settings.unlimited_focus;
        let Some(path) = path() else { return };
        let temp = path.with_file_name(format!("menu-v3-{}.tmp", std::process::id()));
        let result = std::fs::write(&temp, self.prefs.encode()).and_then(|()| std::fs::rename(&temp, &path));
        if let Err(error) = result {
            tracing::warn!(%error, "mandymenu: cannot save V3 settings");
            self.changed = true;
        } else {
            self.changed = false;
        }
    }

    pub(super) fn remember_look(&mut self,chosen:u64){
        self.prefs.mandy_look=chosen;
        self.save();
    }
    pub(super) fn restore_look(&self){
        MANDY_LOOK.store(self.prefs.mandy_look,Ordering::Relaxed);
    }
    fn requested_settings(prefs: Preferences) -> Settings {
        Settings {
            vehicle_complete: prefs.vehicle_complete,
            no_ragdoll: prefs.no_ragdoll,
            infinite_reserve: prefs.infinite_reserve,
            noclip: prefs.noclip,
            vehicle_power: prefs.vehicle_power,
            traffic: prefs.traffic,
            pedestrians: prefs.pedestrians,
            unlimited_stamina: prefs.unlimited_stamina,
            unlimited_focus: prefs.unlimited_focus,
            vehicle_god: prefs.vehicle_god,
            unlimited_nitrous: prefs.unlimited_nitrous,
            ..Settings::default()
        }
    }
}

fn path() -> Option<std::path::PathBuf> {
    std::env::var_os("VICTORY_SPAWN_DATA").map(|folder| std::path::Path::new(&folder).join("menu-v3.txt"))
}

const POLICE_TAB: usize = 9;
const POLICE_ROWS: [Entry; 7] = [
    Entry::PoliceResponse, Entry::PoliceIdentity, Entry::PoliceSupport, Entry::PoliceWithdraw,
    Entry::PoliceDismiss, Entry::PoliceBatch, Entry::PoliceStatus,
];

fn tabs(index: usize) -> (&'static str, &'static str) {
    const TABS: [(&str, &str); MAIN.len()] = [
        ("玩家", "Player"), ("角色", "Characters"), ("载具", "Vehicles"), ("物品", "Items"),
        ("传送", "Teleport"), ("地点", "Places"), ("世界", "World"), ("设置", "Settings"), ("关于", "About"),
        ("警务", "Police"),
    ];
    TABS[index]
}

pub(super) fn start_stack() -> Vec<(Screen, usize)> {
    vec![(Screen::Player, 0)]
}

struct PageState {
    stack: Vec<(Screen, usize)>,
    view: View,
    top: usize,
    free: bool,
    browse: gallery::Browse,
}

fn section(state: &mut State, base: usize, index: usize) {
    state.note.clear();
    let old = state.v3.nav.category.unwrap_or(0);
    let menu = &mut state.v3;
    gallery::reset_modal(menu);
    menu.parked[old] = Some(PageState {
        stack: std::mem::take(&mut state.stack),
        view: menu.nav.view,
        top: menu.top,
        free: menu.free,
        browse: std::mem::take(&mut menu.gallery.browse),
    });
    let parked = menu.parked[index].take();
    menu.keys.stop_repeat();
    menu.nav.enter(index);
    menu.top = 0;
    menu.free = false;
    menu.notice = None;
    menu.revise();
    let root = MAIN[index].1;
    if let Some(saved) = parked {
        // 重新读取会随剧情变化的目录。只有目录身份仍一致时才恢复深层索引。
        let mut valid = true;
        if root == Screen::Items {
            let before = std::mem::take(&mut state.items);
            open_screen(state, base, root);
            valid = state.items == before;
        }
        if valid {
            state.stack = saved.stack;
            state.v3.nav.view = saved.view;
            state.v3.top = saved.top;
            state.v3.free = saved.free;
            state.v3.gallery.browse = saved.browse;
            if old == index {
                state.stack.truncate(1);
                state.v3.nav.enter(index);
                state.v3.free = false;
            }
            if matches!(state.v3.nav.view, View::Extra(ExtraPage::NamedWeapons, _)) {
                state.v3.start_catalog(base);
            }
            if state.stack.last().is_some_and(|e| e.0 == Screen::MandyOutfits) {
                let cursor = state.stack.pop().unwrap().1;
                open_screen(state, base, Screen::MandyOutfits);
                state.stack.last_mut().unwrap().1 = cursor;
            }
        }
    } else {
        open_screen(state, base, root);
    }
}

const PLAYER_V3: [(&str, Choice); 7] = [
    ("Heal and repair", Choice::Heal), ("God mode", Choice::God(false)),
    ("Never wanted", Choice::NeverWanted), ("Increase wanted level", Choice::WantedUp),
    ("Decrease wanted level", Choice::WantedDown), ("Clear wanted level", Choice::Wanted(0)),
    ("Become nearest character", Choice::BecomeNearest),
];
const PLAYER_SETTINGS: [Setting; 3] = [Setting::NoRagdoll, Setting::UnlimitedStamina, Setting::UnlimitedFocus];
const PLAYER_ACTIONS: [task_actions::Op; 2] = [task_actions::Op::Explosion, task_actions::Op::Skip];
const SETTINGS_V3: [(&str, Choice); 4] = [
    ("Interface language", Choice::Language), ("Remember toggles", Choice::Remember),
    ("Switch first-/third-person view", Choice::SwitchView), ("Weather fix", Choice::WeatherFix(false)),
];

const SHORTCUTS: [(Entry, &str, &str); hotkeys::IDS.len()] = [
    (Entry::Existing(Choice::Heal), "恢复生命与修理载具", "Heal and repair"),
    (Entry::Existing(Choice::God(false)), "无敌模式", "God mode"),
    (Entry::Existing(Choice::Wanted(0)), "清除通缉", "Clear wanted level"),
    (Entry::Setting(Setting::NoRagdoll), "防止布娃娃倒地", "No ragdoll"),
    (Entry::Action(Action::RepairVehicle), "维修当前载具", "Repair current vehicle"),
    (Entry::Setting(Setting::VehicleGod), "载具无敌", "Vehicle invulnerability"),
    (Entry::Action(Action::RefillAmmo), "一键补满弹药", "Refill all ammunition"),
    (Entry::Existing(Choice::InfiniteAmmo), "无限弹药", "Infinite ammunition"),
    (Entry::Setting(Setting::InfiniteReserve), "无限备弹", "Unlimited reserve"),
    (Entry::Action(Action::Waypoint), "传送到地图标记", "Teleport to waypoint"),
    (Entry::Setting(Setting::Noclip), "穿墙移动", "No-clip"),
    (Entry::Action(Action::AutoDrive), "自动驾驶至地图标记", "Auto drive to waypoint"),
];

fn shortcut_index(entry: Entry) -> Option<usize> {
    SHORTCUTS.iter().position(|&(candidate, _, _)| candidate == entry)
}

fn poll_auto_drive(bindings: &Bindings, focused: bool, open: bool, vehicle_page: bool) -> bool {
    focused && if open {
        vehicle_page
    } else {
        shortcut_index(Entry::Action(Action::AutoDrive)).is_some_and(|index| bindings.get(index).is_some())
    }
}

const CASH_AMOUNTS: [i64; 3] = [100, 1_000, 10_000];
const LOADOUTS: [(u32, (&str, &str)); 4] = [
    (0x6A9A_1CBE, ("基础", "Basic")),
    (0x0DA0_D93D, ("枪手", "Gunslinger")),
    (0x5576_4E41, ("重装", "Heavy")),
    (0x8594_97C4, ("潜行", "Stealth")),
];

fn money(value: i64) -> String {
    let digits = value.to_string();
    let mut formatted = String::from("$");
    for (i, ch) in digits.chars().enumerate() {
        if i != 0 && (digits.len() - i).is_multiple_of(3) {
            formatted.push(',');
        }
        formatted.push(ch);
    }
    formatted
}

// ItemPage(0) 已是游戏物品树的根；平铺回退也保留单独的“全部物品”入口。
const ADD_ITEMS: Screen = Screen::ItemPage(0);
const FALLBACK_ALL_ITEMS: Screen = Screen::ItemPage(usize::MAX);
const CHECKING_AMOUNTS: [u32; 3] = [1_000, 10_000, 50_000];
const ITEM_ACTIONS: [Entry; 7] = [
    Entry::Existing(Choice::InfiniteAmmo),
    Entry::Action(Action::RefillAmmo),
    Entry::Setting(Setting::InfiniteReserve),
    Entry::Open(ExtraPage::Checking),
    Entry::Open(ExtraPage::Cash),
    Entry::Open(ExtraPage::Loadouts),
    Entry::Open(ExtraPage::NamedWeapons),
];
const VEHICLE_ACTIONS: [Entry; 9] = [
    Entry::Action(Action::RepairVehicle),
    Entry::Setting(Setting::VehicleGod),
    Entry::Setting(Setting::VehicleComplete),
    Entry::Setting(Setting::UnlimitedNitrous),
    Entry::Action(Action::AutoDrive),
    Entry::Setting(Setting::VehiclePower),
    Entry::Action(Action::RemoveTracker),
    Entry::Scene(scene::Op::Doors),
    Entry::Open(ExtraPage::VehicleCatalog),
];
const TELEPORT_ROWS: [Entry; 7] = [
    Entry::Action(Action::Waypoint),
    Entry::Setting(Setting::Noclip),
    Entry::Action(Action::ShortTeleport(ShortDirection::Forward)),
    Entry::Action(Action::ShortTeleport(ShortDirection::Backward)),
    Entry::Action(Action::ShortTeleport(ShortDirection::Up)),
    Entry::Existing(Choice::Go(Goal::Save)),
    Entry::Existing(Choice::Go(Goal::Saved)),
];
const WORLD_SETTINGS: [Entry; 2] = [Entry::Setting(Setting::Traffic), Entry::Setting(Setting::Pedestrians)];

fn root_loadout_index(lists: &Lists) -> Option<usize> {
    lists.item_pages.first()?.rows.iter().position(|row| {
        matches!(*row, ItemRow::Page(index) if lists.item_pages[index].title == "装备预设")
    })
}

const NPC_ACTIONS: [Entry; 5] = [
    Entry::Npc(npc::Op::Pick), Entry::Open(ExtraPage::Locked), Entry::Open(ExtraPage::Favorites),
    Entry::Open(ExtraPage::Wardrobe), Entry::Open(ExtraPage::Body),
];

fn entries_before(screen: Screen) -> &'static [Entry] {
    match screen {
        Screen::Characters => &NPC_ACTIONS,
        Screen::Vehicles => &VEHICLE_ACTIONS,
        Screen::Teleport => &TELEPORT_ROWS,
        Screen::World => &WORLD_SETTINGS,
        _ => &[],
    }
}

fn row_count(screen: Screen, lists: &Lists) -> usize {
    match screen {
        Screen::Credits => 0,
        Screen::Player => PLAYER_V3.len() + PLAYER_SETTINGS.len() + PLAYER_ACTIONS.len(),
        Screen::Settings => SETTINGS_V3.len(),
        Screen::Characters => NPC_ACTIONS.len() + CHARACTERS.len() - 1,
        Screen::Items => ITEM_ACTIONS.len(),
        Screen::Vehicles => VEHICLE_ACTIONS.len(),
        Screen::Teleport => TELEPORT_ROWS.len(),
        Screen::World => WORLD_SETTINGS.len() + count(screen, lists) + 1,
        Screen::Police => POLICE_ROWS.len(),
        ADD_ITEMS if lists.item_pages.is_empty() => 2,
        ADD_ITEMS => 1 + count(Screen::Items, lists) - usize::from(root_loadout_index(lists).is_some()),
        FALLBACK_ALL_ITEMS => count(Screen::Items, lists),
        _ => count(screen, lists) + entries_before(screen).len(),
    }
}

fn row_at(screen: Screen, index: usize, lists: &Lists) -> (String, Entry) {
    let existing = |(name, choice)| (name, Entry::Existing(choice));
    let prefix = entries_before(screen);
    if let Some(&entry) = prefix.get(index) { return (String::new(), entry) }
    let index = index - prefix.len();
    match screen {
        Screen::Player if index >= PLAYER_V3.len() + PLAYER_SETTINGS.len() =>
            (String::new(), Entry::PlayerAction(PLAYER_ACTIONS[index - PLAYER_V3.len() - PLAYER_SETTINGS.len()])),
        Screen::Player if index >= PLAYER_V3.len() => (String::new(), Entry::Setting(PLAYER_SETTINGS[index - PLAYER_V3.len()])),
        Screen::Player => existing((PLAYER_V3[index].0.into(), PLAYER_V3[index].1)),
        Screen::Settings => existing((SETTINGS_V3[index].0.into(), SETTINGS_V3[index].1)),
        Screen::Characters => existing(item(screen, index + usize::from(index >= 6), lists)),
        Screen::Police => (String::new(), POLICE_ROWS[index]),
        Screen::World if index == 0 => (String::new(), Entry::Open(ExtraPage::Weather)),
        Screen::World if index == count(screen, lists) => (String::new(), Entry::PoliceSupport),
        Screen::Items => (String::new(), ITEM_ACTIONS[index]),
        ADD_ITEMS if index == 0 => (String::new(), Entry::Open(ExtraPage::NamedWeapons)),
        ADD_ITEMS if lists.item_pages.is_empty() => existing((String::new(), Choice::Open(FALLBACK_ALL_ITEMS))),
        ADD_ITEMS => {
            let index = index - 1;
            let actual = index + usize::from(root_loadout_index(lists).is_some_and(|loadout| index >= loadout));
            existing(item(Screen::Items, actual, lists))
        }
        FALLBACK_ALL_ITEMS => existing(item(Screen::Items, index, lists)),
        _ => existing(item(screen, index, lists)),
    }
}

fn extra_count(menu: &Menu, page: ExtraPage, models: &[String]) -> usize {
    match page {
        ExtraPage::Weather|ExtraPage::Body|ExtraPage::Wardrobe|ExtraPage::ModelLooks|ExtraPage::Clothing|ExtraPage::ClothesGroup(_)=>scene::count(menu,page),
        ExtraPage::Locked | ExtraPage::Favorites | ExtraPage::Saved(_) | ExtraPage::Remove(_) => npc::count(menu, page),
        ExtraPage::Cash => CASH_AMOUNTS.len(),
        ExtraPage::Checking => CHECKING_AMOUNTS.len(),
        ExtraPage::NamedWeapons => menu.weapons.len(),
        ExtraPage::Loadouts => LOADOUTS.len(),
        ExtraPage::VehicleCatalog if menu.vehicle_groups.is_empty() => models.len(),
        ExtraPage::VehicleCatalog => menu.vehicle_groups.len(),
        ExtraPage::VehicleGroup(group) => menu.vehicle_groups[group].models.len(),
    }
}

fn extra_row(menu: &Menu, page: ExtraPage, index: usize, models: &[String]) -> (String, Entry) {
    match page {
        ExtraPage::Weather|ExtraPage::Body|ExtraPage::Wardrobe|ExtraPage::ModelLooks|ExtraPage::Clothing|ExtraPage::ClothesGroup(_)=>scene::entry(menu,page,index),
        ExtraPage::Locked | ExtraPage::Favorites | ExtraPage::Saved(_) | ExtraPage::Remove(_) => (String::new(), npc::entry(menu, page, index)),
        ExtraPage::Cash => (String::new(), Entry::Existing(Choice::AddCash(CASH_AMOUNTS[index]))),
        ExtraPage::Checking => (String::new(), Entry::Action(Action::CreditBuckMe(CHECKING_AMOUNTS[index]))),
        ExtraPage::NamedWeapons => {
            let weapon = &menu.weapons[index];
            (weapon.name.clone(), Entry::Existing(Choice::Give(weapon.item_index)))
        }
        ExtraPage::Loadouts => (String::new(), Entry::Action(Action::WeaponPreset(index as u8))),
        ExtraPage::VehicleCatalog if menu.vehicle_groups.is_empty() =>
            (vehicle_label(&models[index],menu.prefs.english), Entry::Existing(Choice::Spawn(index))),
        ExtraPage::VehicleCatalog => (String::new(), Entry::Open(ExtraPage::VehicleGroup(index))),
        ExtraPage::VehicleGroup(group) => {
            let model = menu.vehicle_groups[group].models[index];
            (vehicle_label(&models[model],menu.prefs.english), Entry::Existing(Choice::Spawn(model)))
        }
    }
}

// 车名只用于列表和结果反馈。创建载具始终按原索引使用用户的模型代号。
static VEHICLE_NAMES: LazyLock<std::collections::HashMap<&'static str,&'static str>> = LazyLock::new(||
    include_str!("../data/vehicle-names-zh.txt").lines().filter(|line| !line.starts_with('#'))
        .filter_map(|line|line.split_once('|')).collect());

fn vehicle_label(model:&str,english:bool)->String{
    let code=model.to_ascii_uppercase();
    if !english && let Some(name)=VEHICLE_NAMES.get(code.as_str()) {
        return format!("{name}　·　{code}")
    }
    code
}

const VEHICLE_CATALOG: &str = include_str!("../data/vehicle-categories.txt");

pub(super) fn default_vehicle_models() -> String {
    VEHICLE_CATALOG.lines().filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('|').map(|(_, model)| model))
        .collect::<Vec<_>>().join(",")
}

const VEHICLE_GROUP_NAMES: [(&str, &str); 16] = [
    ("超级跑车", "Super"), ("跑车", "Sports"), ("经典跑车", "Sports Classics"), ("肌肉车", "Muscle"),
    ("双门车与轿车", "Coupes & Sedans"), ("SUV 与皮卡", "SUVs & Pickups"), ("越野车", "Off-Road"),
    ("摩托车与自行车", "Motorcycles & Bicycles"), ("应急与军用车辆", "Emergency & Military"),
    ("直升机", "Helicopters"), ("飞机", "Planes"), ("船只", "Boats"), ("工业与工程车辆", "Industrial & Utility"),
    ("厢式车与巴士", "Vans & Buses"), ("拖车与列车", "Trailers & Trains"), ("其它载具", "Other vehicles"),
];
struct VehicleGroup { category: usize, models: Vec<usize> }

fn vehicle_groups(models: &[String], catalog: &str) -> Vec<VehicleGroup> {
    let groups: std::collections::HashMap<_, _> = catalog.lines()
        .filter_map(|line| {
            let (group, model) = line.split_once('|')?;
            let group = group.trim().parse::<usize>().ok()?;
            (group < VEHICLE_GROUP_NAMES.len() - 1).then(|| (model.trim().to_ascii_lowercase(), group))
        })
        .collect();
    if groups.is_empty() { return Vec::new(); }
    let mut buckets: [Vec<usize>; VEHICLE_GROUP_NAMES.len()] = Default::default();
    let mut seen = std::collections::HashSet::new();
    for (index, model) in models.iter().enumerate() {
        let key = model.to_ascii_lowercase();
        if seen.insert(key.clone()) {
            buckets[groups.get(&key).copied().unwrap_or(VEHICLE_GROUP_NAMES.len() - 1)].push(index);
        }
    }
    buckets.into_iter().enumerate().filter_map(|(category, models)| {
        (!models.is_empty()).then_some(VehicleGroup { category, models })
    }).collect()
}

fn loadout_choice(items: &[(u32, String)], index: u8) -> Option<Choice> {
    let (collection, _) = LOADOUTS[usize::from(index)];
    items.iter().position(|(id, _)| *id == collection).map(Choice::Give)
}

fn catalog_weapons(items: &[(u32, String)], names: Vec<(u32, u32, String)>) -> Vec<NamedWeapon> {
    let indexes: std::collections::HashMap<_, _> = items.iter().enumerate()
        .map(|(index, (id, _))| (*id, index)).collect();
    let mut weapons: Vec<_> = names.into_iter().filter_map(|(hash, item_type, name)| {
        indexes.get(&hash).copied().map(|item_index| NamedWeapon { name, hash, item_type, item_index })
    }).collect();
    weapons.sort_by(|a, b| a.item_index.cmp(&b.item_index).then(a.name.cmp(&b.name)));
    weapons.dedup_by_key(|row| row.item_index);
    weapons
}
fn list(state: &State) -> Lists<'_> {
    Lists { models: &state.models, items: &state.items, item_pages: &state.item_pages,
        places: &state.places, categories: &state.categories, outfits: &state.outfits }
}

fn read_bindings(settings: &std::path::Path) -> Bindings {
    match std::fs::read_to_string(settings.with_file_name(hotkeys::FILE)) {
        Ok(text) => Bindings::decode(&text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let text = std::fs::read_to_string(settings.with_file_name(hotkeys::LEGACY_FILE));
            Bindings::decode_legacy(text.as_deref().unwrap_or(""))
        }
        Err(_) => Bindings::decode(""),
    }
}

const BINDING_SAVE: usize = 0;
const BINDING_CLEAR: usize = 1;
const BINDING_CANCEL: usize = 2;
const BINDING_DRAFT: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
enum KeyRecording {
    Idle,
    WaitForRelease,
    Recording,
}

#[derive(Clone, Copy)]
struct BindingEdit {
    index: usize,
    draft: Option<Chord>,
    error: Option<(&'static str, &'static str)>,
    focus: usize,
    recording: KeyRecording,
}

impl BindingEdit {
    fn record(&mut self, key: Chord) {
        if key.valid() {
            self.recording = KeyRecording::Idle;
            self.draft = Some(key);
            self.focus = BINDING_SAVE;
            self.error = None;
        } else {
            self.error = Some(if key.key == 0x73 {
                ("F4 用于打开和关闭 MandyMenu。", "F4 opens and closes MandyMenu.")
            } else {
                ("此按键组合不可绑定。", "This key combination cannot be bound.")
            });
        }
    }
}

fn edit_binding(menu: &mut Menu, index: usize) {
    menu.keys.stop_repeat();
    menu.binding = Some(BindingEdit {
        index, draft: None, error: None, focus: BINDING_CANCEL, recording: KeyRecording::Idle,
    });
    menu.hotkey_edges.reset();
    crate::overlay::set_binding_capture(true);
    menu.revise();
}

fn close_binding(menu: &mut Menu) {
    menu.binding = None;
    menu.keys.stop_repeat();
    menu.binding_release = menu.hotkey_edges.keys_held();
    menu.hotkey_edges.reset();
    crate::overlay::set_binding_capture(menu.binding_release);
    menu.revise();
}

fn binding_input(menu: &mut Menu, pressed: Option<Chord>, hit: Option<Target>, cmd: Option<Command>) {
    let Some(mut edit) = menu.binding else { return };
    if matches!(hit, Some(Target::Back | Target::BindingButton(BINDING_CANCEL))) {
        close_binding(menu);
        return;
    }
    if hit == Some(Target::BindingDraft)
        || (edit.recording == KeyRecording::Idle && cmd == Some(Command::Confirm) && edit.focus == BINDING_DRAFT)
    {
        menu.keys.stop_repeat();
        menu.hotkey_edges.cancel_modifier();
        edit.recording = if menu.hotkey_edges.keys_held() {
            KeyRecording::WaitForRelease
        } else {
            KeyRecording::Recording
        };
        edit.focus = BINDING_DRAFT;
        edit.error = None;
    } else if edit.recording != KeyRecording::Idle {
        menu.keys.stop_repeat();
        match edit.recording {
            KeyRecording::WaitForRelease if !menu.hotkey_edges.keys_held() => {
                edit.recording = KeyRecording::Recording;
            }
            KeyRecording::Recording => {
                if let Some(key) = pressed {
                    edit.record(key);
                }
            }
            _ => {}
        }
    } else if let Some(key) = pressed.filter(|key| (0x60..=0x6f).contains(&key.key))
        && hit.is_none()
    {
        menu.keys.stop_repeat();
        edit.record(key);
    } else {
        let button = match (hit, cmd) {
            (Some(Target::BindingButton(index)), _) => Some(index),
            (_, Some(Command::Back)) => Some(BINDING_CANCEL),
            (_, Some(Command::Confirm)) => Some(edit.focus),
            (_, Some(Command::Left | Command::Right | Command::Up | Command::Down | Command::Tab)) => {
                menu.keys.stop_repeat();
                let order = [BINDING_DRAFT, BINDING_CLEAR, BINDING_CANCEL, BINDING_SAVE];
                let position = order.iter().position(|&i| i == edit.focus).unwrap_or(0);
                let previous = matches!(cmd, Some(Command::Left | Command::Up))
                    || cmd == Some(Command::Tab) && key_down(0x10);
                let step = if previous { order.len() - 1 } else { 1 };
                let available = |index| match index {
                    BINDING_SAVE => edit.draft.is_some(),
                    BINDING_CLEAR => menu.bindings.get(edit.index).is_some(),
                    _ => true,
                };
                if let Some(index) = (1..=order.len())
                    .map(|offset| order[(position + step * offset) % order.len()])
                    .find(|&index| available(index))
                {
                    edit.focus = index;
                }
                None
            }
            _ => {
                if let Some(key) = pressed {
                    edit.record(key);
                }
                None
            }
        };
        if button == Some(BINDING_CANCEL) {
            close_binding(menu);
            return;
        }
        let chord = match button {
            Some(BINDING_SAVE) => edit.draft.map(Some),
            Some(BINDING_CLEAR) if menu.bindings.get(edit.index).is_some() => Some(None),
            _ => None,
        };
        if let Some(chord) = chord {
            let saved = path().is_some_and(|path| {
                menu.bindings.save(&path.with_file_name(hotkeys::FILE), edit.index, chord)
                    .inspect_err(|error| tracing::warn!(%error, "mandymenu: shortcut save failed"))
                    .is_ok()
            });
            if saved {
                let (cn, english) = if chord.is_some() {
                    ("快捷键已保存", "Shortcut saved")
                } else {
                    ("快捷键已清除", "Shortcut cleared")
                };
                menu.notice(cn, english);
                close_binding(menu);
                return;
            }
            edit.error = Some(("保存失败，请重试。", "Could not save. Please retry."));
        }
    }
    menu.binding = Some(edit);
}

pub(super) fn input(state: &mut State, base: usize, focused: bool) -> Option<Choice> {
    let busy = focused && crate::overlay::host_busy();
    let active = focused && !busy && *MENU_ON;
    if busy {
        state.open = false;
    }
    let was_open = state.open;
    let chords = state.v3.hotkey_edges.poll_state(|vk| if active { key_state(vk) } else { 0 });
    let cmd = state.v3.keys.poll(active, std::time::Instant::now(), key_down);
    let result = read_input(state, base, active, cmd, chords);
    if state.open != was_open {
        state.v3.hotkey_edges.cancel_modifier();
    }
    if active {
        crate::overlay::publish_bindings(state.v3.bindings.packed());
    }
    crate::overlay::keyboard_owner(*MENU_ON && state.open, busy);
    result
}

fn read_input(
    state: &mut State, base: usize, focused: bool, cmd: Option<Command>,
    mut chords: impl Iterator<Item = Chord>,
) -> Option<Choice> {
    if state.v3.focused != focused {
        state.v3.revise();
        if focused && state.open && matches!(state.v3.nav.view, View::Extra(ExtraPage::NamedWeapons, _)) {
            state.v3.start_catalog(base);
        }
    }
    state.v3.focused = focused;
    if !focused {
        crate::start::monitor_drive_input(false);
        if state.v3.npc.aim.is_some() { npc::cancel(&mut state.v3); }
        if state.v3.binding.is_some() {
            close_binding(&mut state.v3);
        }
        state.v3.picker = None;
        gallery::reset_modal(&mut state.v3);
        state.v3.binding_release = false;
        crate::overlay::set_binding_capture(false);
        state.v3.hotkey_edges.reset();
        state.v3.toast_until = None;
        state.v3.shortcut_action = None;
        state.v3.gameplay.forget_wallet();
        return None;
    }
    if state.v3.toast_until.is_some_and(|until| until <= std::time::Instant::now()) {
        state.v3.toast_until = None;
    }
    if state.v3.binding_release {
        if state.v3.hotkey_edges.keys_held() {
            return None;
        }
        state.v3.binding_release = false;
        crate::overlay::set_binding_capture(false);
    }
    let pointer = crate::overlay::pointer().filter(|p| p.revision == state.v3.revision);
    let plain = ![0x10, 0x11, 0x12, 0x5b, 0x5c].into_iter().any(key_down);
    let cmd = cmd.filter(|c| plain || *c == Command::Tab);
    if state.v3.npc.aim.is_some() {
        npc::aim_input(state,base,cmd);
        return None;
    }
    if state.open && state.v3.nav.category == Some(1) { state.v3.npc.refresh(base); }
    if state.v3.binding.is_some() {
        let hit = pointer.filter(|p| p.click).map(|p| p.target);
        binding_input(&mut state.v3, chords.next(), hit, cmd);
        return None;
    }
    if state.v3.picker.is_some() {
        handle_picker(state, base, cmd, pointer.filter(|p| p.click).map(|p| p.target));
        return None;
    }
    if cmd == Some(Command::Toggle) {
        gallery::reset_modal(&mut state.v3);
        state.open = !state.open;
        state.v3.toast_until = None;
        state.v3.shortcut_action = None;
        state.v3.keys.stop_repeat();
        if state.open && matches!(state.v3.nav.view, View::Extra(ExtraPage::NamedWeapons, _)) {
            state.v3.start_catalog(base);
        }
        state.v3.revise();
        return None;
    }
    if !state.open {
        if state.v3.bindings.active() && let Some(index) = chords.find_map(|chord| state.v3.bindings.find(chord)) {
            state.v3.start_toast();
            return shortcuts::execute(state, base, index);
        }
        return None;
    }
    let hit = pointer.filter(|p| p.click).map(|p| p.target);
    let mut chords = chords.filter(|key| key.legacy_sample());
    if gallery::edit_consumes(&mut state.v3, hit) {
        gallery::modal_input(&mut state.v3, chords, cmd, hit);
        return None;
    }
    let chord = chords.next();
    if gallery::search_shortcut(&mut state.v3, chord) {
        return None;
    }
    if state.v3.bindings.active()
        && let Some(index) = chord.and_then(|key| state.v3.bindings.find(key))
        && state.v3.bindings.id(index) == "police_support"
    {
        return shortcuts::execute(state, base, index);
    }
    dispatch(state, base, cmd, pointer)
}

fn reveal(top: usize, picked: usize, len: usize, count: usize, free: bool) -> usize {
    let top = top.min(len.saturating_sub(count));
    if free { top } else { top.min(picked).max((picked + 1).saturating_sub(count)) }
}

fn dispatch(
    state: &mut State,
    base: usize,
    cmd: Option<Command>,
    pointer: Option<crate::overlay::Pointer>,
) -> Option<Choice> {
    use Command::*;
    let hit = pointer.filter(|p| p.click).map(|p| p.target);
    let cmd = if hit.is_some() { None } else { cmd };
    let tab = state.v3.nav.category.unwrap_or(0);
    let root = state.stack.len() == 1 && state.v3.nav.view == View::Section;
    if hit == Some(Target::Close) || cmd == Some(Back) || hit == Some(Target::Back) {
        if hit == Some(Target::Close) || root {
            state.open = false;
        } else {
            back_page(&mut state.v3.nav, &mut state.stack);
        }
        state.v3.notice = None;
        if !root && hit != Some(Target::Close) {
            state.v3.free = false;
        }
        state.v3.keys.stop_repeat();
        state.v3.revise();
        return None;
    }
    let step = match (cmd, hit) {
        (_, Some(Target::Step(forward))) => Some(forward),
        (Some(Next), _) => Some(true),
        (Some(Prev), _) => Some(false),
        (Some(Tab), _) => Some(!key_down(0x10)),
        _ => None,
    };
    if let Some(forward) = step {
        let order = crate::overlay::TAB_ORDER;
        let current = order.iter().position(|&index| index == tab).unwrap_or(0);
        section(state, base, order[move_selection(current, forward, order.len())]);
        return None;
    }
    match hit {
        Some(Target::Language) => return activate(state, base, Entry::Existing(Choice::Language)),
        Some(Target::Breadcrumb(depth)) => {
            if depth == state.stack.len() + 1
                && matches!(state.v3.nav.view, View::Extra(ExtraPage::VehicleGroup(_) | ExtraPage::Saved(_) | ExtraPage::Remove(_), _))
            {
                if matches!(state.v3.nav.view, View::Extra(ExtraPage::Remove(_), _)) { state.v3.nav.back(); }
                state.v3.nav.back();
            } else if (1..=state.stack.len()).contains(&depth) {
                state.stack.truncate(depth);
                state.v3.nav.view = View::Section;
            }
            state.v3.notice = None;
            state.v3.free = false;
            state.v3.revise();
            return None;
        }
        Some(Target::Tab(index)) if index < MAIN.len() => {
            section(state, base, index);
            return None;
        }
        _ => {}
    }
    if let Some(kind) = gallery::kind(&state.v3) {
        return gallery::dispatch(state, kind, base, cmd, pointer,
            |index| crate::overlay::painted_revision(Some(index)));
    }
    let (screen, section_cursor) = *state.stack.last()?;
    let (cursor, len) = match state.v3.nav.view {
        View::Extra(page, cursor) => (cursor, extra_count(&state.v3, page, &state.models)),
        _ => (section_cursor, row_count(screen, &list(state))),
    };
    if len == 0 {
        if hit == Some(Target::Empty) || cmd == Some(Confirm) || (!root && cmd == Some(Left)) {
            if matches!(state.v3.nav.view,View::Extra(ExtraPage::Favorites,_)) && cmd != Some(Left) {
                return activate(state,base,Entry::Npc(npc::Op::Pick));
            }
            if screen == Screen::Categories {
                section(state, base, 4);
                state.stack.truncate(1);
            } else if !root {
                back_page(&mut state.v3.nav, &mut state.stack);
                state.v3.revise();
            }
        }
        return None;
    }
    let cursor = cursor.min(len - 1);
    let count = crate::overlay::capacity(crate::overlay::height());
    let top = reveal(state.v3.top, cursor, len, count, state.v3.free);
    state.v3.top = top;
    if let Some(Target::Scroll(forward)) = hit {
        let next = if forward { (top + 3).min(len.saturating_sub(count)) } else { top.saturating_sub(3) };
        if top != next {
            state.v3.top = next;
            state.v3.free = true;
            state.v3.revise();
        }
        return None;
    }
    let picked = match cmd {
        Some(Up | Down) => move_selection(cursor, cmd == Some(Down), len),
        Some(First) => 0,
        Some(Last) => len - 1,
        Some(Confirm | Left | Right | Bind) => {
            if !(top..top + count).contains(&cursor) {
                state.v3.free = false;
                state.v3.revise();
                return None;
            }
            cursor
        }
        _ => match pointer?.target {
            Target::Row(i) | Target::Adjust(i, _) | Target::Key(i) | Target::Configure(i) if i < len => i,
            _ => return None,
        },
    };
    if picked != cursor {
        state.v3.notice = None;
        state.note.clear();
    }
    match &mut state.v3.nav.view {
        View::Extra(_, i) => *i = picked,
        _ => state.stack.last_mut()?.1 = picked,
    }
    state.v3.free = false;
    state.v3.top = reveal(top, picked, len, count, false);
    if state.v3.top != top {
        state.v3.revise();
    }
    let entry = match state.v3.nav.view {
        View::Extra(page, _) => extra_row(&state.v3, page, picked, &state.models).1,
        _ => row_at(screen, picked, &list(state)).1,
    };
    if cmd == Some(Bind) || matches!(hit, Some(Target::Key(_) | Target::Configure(_))) {
        if let Some(id) = shortcuts::id(state, entry) {
            let i=state.v3.bindings.register(&id);
            edit_binding(&mut state.v3, i);
        }
        return None;
    }
    let direction = match (cmd, hit) {
        (_, Some(Target::Adjust(_, forward))) => Some(forward),
        (Some(Left | Right), _) => Some(cmd == Some(Right)),
        (Some(Confirm), _) | (_, Some(Target::Row(_))) => None,
        _ => return None,
    };
    if let Some((value, options)) = options(&state.v3, entry) {
        if let Entry::Setting(s) = entry
            && !state.v3.gameplay.available(s.feature())
        {
            return activate(state, base, entry);
        }
        if let Some(forward) = direction {
            apply_value(&mut state.v3, entry, move_selection(value, forward, options.len()));
        } else {
            state.v3.picker = Some((entry, value));
            state.v3.keys.stop_repeat();
            state.v3.revise();
        }
        return None;
    }
    if let Some(forward) = direction {
        if let Some(on) = requested(&state.v3, entry) {
            if on == forward {
                return None;
            }
        } else if !forward {
            if !root {
                back_page(&mut state.v3.nav, &mut state.stack);
                state.v3.revise();
            }
            return None;
        } else if !matches!(entry, Entry::Open(_) | Entry::Existing(Choice::Open(_))) {
            return None;
        }
    }
    if let Some((zh, en)) = context_block(state, entry) {
        state.v3.notice(zh, en);
        return None;
    }
    if let Entry::Existing(Choice::AddCash(amount)) = entry {
        submit_cash(state, base, amount, hit.is_none().then_some(picked));
        return None;
    }
    if matches!(entry, Entry::Open(_) | Entry::Existing(Choice::Open(_))) {
        state.v3.top = 0;
    }
    activate(state, base, entry)
}

fn context_block(state: &State, entry: Entry) -> Option<(&'static str, &'static str)> {
    match entry {
        Entry::Existing(Choice::Go(Goal::Saved)) if state.saved.is_none() => {
            Some(("先保存位置", "Save a position first"))
        }
        Entry::Existing(Choice::BecomeClone) if LAST_CLONE.load(Ordering::Relaxed) == u32::MAX => {
            Some(("尚无可切换角色", "No recent character"))
        }
        Entry::Existing(Choice::God(_)) if !state.v3.gameplay.available(Feature::PlayerGod) && !state.v3.prefs.switches.god => {
            Some(result_text(ActionResult::Unavailable, Feature::PlayerGod))
        }
        Entry::Action(Action::RemoveTracker) if state.v3.gameplay.available(Feature::RemoveTracker) => {
            match state.v3.gameplay.setting_status(Feature::RemoveTracker) {
                ActionResult::TrackerAbsent => Some(("未安装追踪器", "No tracker")),
                ActionResult::NotReady => Some(("请先驾驶载具", "Driver required")),
                _ => None,
            }
        }
        _ => None,
    }
}

fn requested(menu: &Menu, entry: Entry) -> Option<bool> {
    let switches = menu.prefs.switches;
    match entry {
        Entry::Setting(s) => s.toggle(&menu.settings),
        Entry::Scene(op) => scene::setting(menu,op),
        Entry::Existing(Choice::God(_)) => Some(switches.god),
        Entry::Existing(Choice::NeverWanted) => Some(switches.wanted),
        Entry::Existing(Choice::MandyMode(_)) => Some(switches.mandy),
        Entry::Existing(Choice::WeatherFix(_)) => Some(switches.weather),
        Entry::Existing(Choice::Remember) => Some(menu.prefs.remember),
        Entry::Existing(Choice::InfiniteAmmo) => Some(switches.ammo),
        _ => None,
    }
}

fn options(menu: &Menu, entry: Entry) -> Option<(usize, Vec<String>)> {
    let (current, values): (u8, &[(&str, &str)]) = match entry {
        Entry::Existing(Choice::Language) => {
            (u8::from(menu.prefs.english), &[("简体中文", "简体中文"), ("English", "English")])
        }
        Entry::Setting(Setting::VehiclePower) => {
            (menu.settings.vehicle_power, &[("原厂", "Stock"), ("2×", "2×"), ("5×", "5×")])
        }
        Entry::Setting(s @ (Setting::Traffic | Setting::Pedestrians)) => (
            if s == Setting::Traffic { menu.settings.traffic } else { menu.settings.pedestrians },
            &[("原始", "Default"), ("减半", "Half"), ("关闭", "Off")],
        ),
        _ => return None,
    };
    Some((usize::from(current), values.iter().map(|&(zh, en)| menu.tr(zh, en).to_owned()).collect()))
}
fn apply_value(menu: &mut Menu, entry: Entry, value: usize) {
    menu.notice = None;
    match entry {
        Entry::Existing(Choice::Language) => {
            menu.prefs.english = value == 1;
            menu.save();
        }
        Entry::Setting(s) => {
            let feature = s.feature();
            if !menu.gameplay.available(feature) {
                menu.notice_result(s.name(), ActionResult::Unavailable, feature);
                return;
            }
            if s != Setting::VehiclePower && menu.gameplay.setting_status(feature) == ActionResult::NotReady && value != 0 {
                menu.notice_result(s.name(), ActionResult::NotReady, feature);
                return;
            }
            match s {
                Setting::Traffic => menu.settings.traffic = value as u8,
                Setting::Pedestrians => menu.settings.pedestrians = value as u8,
                Setting::VehiclePower => menu.settings.vehicle_power = value as u8,
                _ => return,
            }
            menu.save();
            menu.selected_setting = Some(s);
        }
        _ => return,
    }
    menu.revise();
}
fn picker_options(menu: &Menu, entry: Entry) -> Option<(usize, Vec<String>)> {
    if entry == Entry::PoliceDismiss {
        Some((0, vec![menu.tr("保留现场警力", "Keep units on scene").to_owned(),
            menu.tr("确认遣散", "Confirm dismissal").to_owned()]))
    } else {
        options(menu, entry)
    }
}

fn handle_picker(state: &mut State, base: usize, cmd: Option<Command>, hit: Option<Target>) {
    let menu = &mut state.v3;
    use Command::*;
    let Some((entry, index)) = menu.picker else { return };
    let Some((_, values)) = picker_options(menu, entry) else { return };
    let value = match (cmd, hit) {
        (_, Some(Target::Option(i))) if i < values.len() => Some(i),
        (Some(Confirm), _) => Some(index),
        (Some(Back), _) | (_, Some(Target::Back)) => None,
        (Some(Up | Down | Left | Right | Tab), _) => {
            let forward = matches!(cmd, Some(Down | Right)) || cmd == Some(Tab) && !key_down(0x10);
            menu.keys.stop_repeat();
            menu.picker = Some((entry, move_selection(index, forward, values.len())));
            return;
        }
        _ => return,
    };
    menu.picker = None;
    menu.keys.stop_repeat();
    menu.revise();
    if let Some(value) = value {
        if entry == Entry::PoliceDismiss {
            if value == 1 { police::request_dismiss(state, base); }
        } else {
            apply_value(menu, entry, value);
        }
    }
}

fn back_page(nav: &mut Navigation, stack: &mut Vec<(Screen, usize)>) -> bool {
    if nav.view == View::Section && stack.len() > 1 {
        stack.pop();
        true
    } else {
        nav.back()
    }
}

fn key_state(vk: i32) -> i16 {
    // SAFETY: 调用只查询当前桌面的按键状态。
    unsafe { GetAsyncKeyState(vk) }
}

fn key_down(vk: i32) -> bool {
    key_state(vk) < 0
}

fn can_confirm_cash(revision: u64, painted: Option<u64>, foreground: bool) -> bool {
    painted == Some(revision) && foreground
}

fn submit_cash(state: &mut State, base: usize, amount: i64, selection: Option<usize>) {
    let menu = &mut state.v3;
    if !can_confirm_cash(menu.revision, crate::overlay::painted_revision(selection), crate::overlay::capture_active()) {
        return;
    }
    credit_cash(state,base,amount);
}

fn credit_cash(state:&mut State,base:usize,amount:i64){
    let menu=&mut state.v3;
    let availability = cash_availability(menu.gameplay.cash(), menu.gameplay.cash_at_limit_for(amount));
    if availability != CashAvailability::Ready {
        let (zh, en) = availability.detail();
        menu.notice(zh, en);
        return;
    }
    // 每次确认只写一次，并淘汰上一帧排队的鼠标确认。底层再读余额并校验上限。
    menu.revise();
    let result = menu.gameplay.add_cash(base, amount);
    match result {
        CashResult::Balance(before, after, pending) => {
            let change = format!("{} → {}", money(before), money(after));
            let zh = if pending { " · 界面待刷新" } else { "" };
            let en = if pending { " · HUD refresh pending" } else { "" };
            menu.notice(format!("已增加现金 · {change}{zh}"), format!("Cash added · {change}{en}"));
        }
        CashResult::Unavailable => {
            let (zh, en) = CashAvailability::WalletUnavailable.detail();
            menu.notice(zh, en);
        }
        CashResult::Changed => menu.notice("钱包状态已变化，请核对余额后再确认。", "The wallet changed. Check the balance and confirm again."),
        CashResult::AtLimit => {
            let balance = menu.gameplay.cash();
            let (zh, en) = cash_availability(balance, true).detail();
            menu.notice(zh, en);
        }
        CashResult::Unconfirmed => menu.notice("加款结果待确认，请检查余额。", "The deposit is unconfirmed. Check the wallet balance."),
    }
}

fn activate(state: &mut State, base: usize, entry: Entry) -> Option<Choice> {
    state.v3.notice = None;
    let choice = match entry {
        Entry::Npc(op) => return npc::run(state,base,op),
        Entry::Scene(op) => return scene::run(state,base,op),
        Entry::CheckingBalance => return None,
        Entry::PoliceSupport => {
            police::request(state, base);
            return None;
        }
        Entry::PoliceWithdraw => {
            police::request_withdraw(state, base);
            return None;
        }
        Entry::PoliceDismiss => {
            if police::can_dismiss(&state.v3) {
                if !state.open {
                    state.open = true;
                    section(state, base, POLICE_TAB);
                    state.stack.last_mut().unwrap().1 = 4;
                }
                state.v3.picker = Some((entry, 0));
                state.v3.keys.stop_repeat();
                state.v3.revise();
            }
            return None;
        }
        Entry::PoliceResponse | Entry::PoliceIdentity | Entry::PoliceBatch | Entry::PoliceStatus => return None,
        Entry::PlayerAction(op) => {
            task_actions::request(state, base, op);
            return None;
        }
        Entry::Existing(choice) => choice,
        Entry::Open(page) => {
            if matches!(page, ExtraPage::NamedWeapons | ExtraPage::VehicleCatalog | ExtraPage::VehicleGroup(_)) {
                gallery::enter(&mut state.v3, page);
            }
            if page == ExtraPage::NamedWeapons { state.v3.start_catalog(base); }
            if matches!(page, ExtraPage::Wardrobe | ExtraPage::ModelLooks | ExtraPage::Clothing | ExtraPage::ClothesGroup(_)| ExtraPage::Body) {
                avatar::refresh(state,base);
            }
            state.v3.nav.view = View::Extra(page, 0);
            state.v3.revise();
            return None;
        }
        Entry::Setting(setting) => {
            let menu = &mut state.v3;
            let feature = setting.feature();
            if !menu.gameplay.available(feature) {
                state.v3.notice_result(setting.name(), ActionResult::Unavailable, feature);
            } else if setting.resource_refill() || setting == Setting::UnlimitedNitrous {
                setting.change(&mut menu.settings);
                menu.save();
                let (name_zh, name_en) = setting.name();
                let (value_zh, value_en) = setting.value(&menu.settings);
                menu.notice(format!("{name_zh} · {value_zh}"), format!("{name_en} · {value_en}"));
                menu.selected_setting = setting.has_request(&menu.settings).then_some(setting);
            } else if !matches!(setting, Setting::VehicleGod | Setting::VehicleComplete | Setting::VehiclePower) && menu.gameplay.setting_status(feature) == ActionResult::NotReady {
                if setting.has_request(&menu.settings) {
                    setting.clear(&mut menu.settings);
                    menu.save();
                    menu.selected_setting = Some(setting);
                } else {
                    menu.notice_result(setting.name(), ActionResult::NotReady, feature);
                }
            } else {
                setting.change(&mut menu.settings);
                menu.save();
                menu.selected_setting = Some(setting);
            }
            return None;
        }
        Entry::Action(action @ Action::WeaponPreset(index)) => {
            let choice = loadout_choice(&state.items, index);
            if choice.is_none() {
                state.v3.notice_action(action, ActionResult::Unavailable);
            }
            return choice;
        }
        Entry::Action(action @ (Action::Waypoint | Action::ShortTeleport(_))) => {
            let menu = &mut state.v3;
            let readiness = travel_status(menu, action.feature());
            if readiness != ActionResult::Applied {
                menu.notice_action(action, readiness);
                return None;
            }
            let result = menu.gameplay.run(base, action);
            if result == ActionResult::Pending {
                menu.travel_pending = Some(action);
                if menu.toast_until.is_some() { menu.shortcut_action = Some(action); }
            }
            menu.notice_action(action, result);
            return None;
        }
        Entry::Action(Action::SetWeather(choice)) => {
            let menu=&mut state.v3;
            let action=Action::SetWeather(if choice==6 { menu.prefs.weather_type%5+1 } else { choice });
            let result=menu.gameplay.run(base,action);
            if result==ActionResult::Pending {
                if menu.toast_until.is_some(){menu.shortcut_action=Some(action);}
            }
            menu.notice_action(action,result);
            return None;
        }
        Entry::Action(action @ Action::CreditBuckMe(_)) => {
            let menu = &mut state.v3;
            let status = checking_status(menu);
            let result = if status == ActionResult::Applied {
                let result = menu.gameplay.run(base, action);
                menu.checking_pending = result == ActionResult::Pending;
                if menu.toast_until.is_some() && menu.checking_pending { menu.shortcut_action = Some(action); }
                result
            } else { status };
            menu.notice_action(action, result);
            return None;
        }
        Entry::Action(Action::AutoDrive) => {
            let menu = &mut state.v3;
            let result = menu.gameplay.request_drive_stop().unwrap_or_else(|| {
                let readiness = auto_drive_status(menu);
                if readiness != ActionResult::Applied { return readiness; }
                let result = menu.gameplay.run(base, Action::AutoDrive);
                if menu.toast_until.is_some() && result == ActionResult::Pending {
                    menu.shortcut_action = Some(Action::AutoDrive);
                }
                result
            });
            menu.notice_action(Action::AutoDrive, result);
            return None;
        }
        Entry::Action(action) => {
            let result = state.v3.gameplay.run(base, action);
            if state.v3.toast_until.is_some() && result == ActionResult::Pending { state.v3.shortcut_action = Some(action); }
            state.v3.notice_action(action, result);
            return None;
        }
    };
    match choice {
        Choice::Open(screen) => {
            open_screen(state, base, screen);
            state.v3.revise();
            None
        }
        Choice::Language => {
            let selected = gallery::selected(state);
            state.v3.prefs.english = !state.v3.prefs.english;
            if selected.is_some() {
                gallery::restore_selection(state, selected);
            }
            state.v3.save();
            state.v3.revise();
            None
        }
        Choice::InfiniteAmmo => {
            if state.v3.gameplay.ammo_available() || state.v3.gameplay.ammo_applied() {
                state.v3.prefs.switches.ammo =
                    state.v3.gameplay.ammo_available() && !state.v3.prefs.switches.ammo;
                state.v3.gameplay.ammo_changed();
                state.v3.save();
                let (zh, en) = if state.v3.prefs.switches.ammo { ("开启", "On") } else { ("关闭", "Off") };
                state.v3.notice(format!("无限弹药 · {zh}"), format!("Infinite ammunition · {en}"));
            } else {
                state.v3.notice("当前游戏的弹药接口不可用。", "The ammunition binding is unavailable for this title.");
            }
            None
        }
        Choice::Remember => {
            state.v3.prefs.remember = !state.v3.prefs.remember;
            state.v3.save();
            None
        }
        Choice::NeverWanted | Choice::God(_) | Choice::MandyMode(_) | Choice::WeatherFix(_) => {
            let switches = &mut state.v3.prefs.switches;
            match choice {
                Choice::NeverWanted => switches.wanted = !switches.wanted,
                Choice::God(_) => switches.god = !switches.god,
                Choice::MandyMode(_) => switches.mandy = !switches.mandy,
                Choice::WeatherFix(_) => switches.weather = !switches.weather,
                _ => {}
            }
            state.v3.save();
            if matches!(choice, Choice::God(_)) {
                let (zh, en) = if state.v3.prefs.switches.god { ("开启", "On") } else { ("关闭", "Off") };
                state.v3.notice(format!("无敌模式 · {zh}"), format!("God mode · {en}"));
            }
            None
        }
        Choice::WantedUp | Choice::WantedDown | Choice::Wanted(_) if state.v3.prefs.switches.wanted => {
            state.v3.notice("已锁定零通缉。", "Wanted level is locked at zero.");
            None
        }
        Choice::Nothing => None,
        choice => Some(choice),
    }
}

pub(super) fn begin_tick(state: &mut State, base: usize) {
    if *MENU_ON { state.v3.gameplay.bind(base, SCRIPT.hooked.load(Ordering::Relaxed)); }
}

pub(super) fn finish_tick(state: &mut State, base: usize, focused: bool) {
    if !*MENU_ON { return }
    if focused {avatar::tick(state,base);}
    if let Some(generation) = state.v3.catalog_generation {
        let active = state.open && focused && matches!(state.v3.nav.view, View::Extra(ExtraPage::NamedWeapons, _));
        if !active {
            catalog::cancel(generation);
            state.v3.catalog_generation = None;
        } else if let Some(names) = catalog::take(generation) {
            let choice = gallery::selected(state);
            state.v3.weapons = catalog_weapons(&state.items, names);
            state.v3.catalog_generation = None;
            gallery::restore_selection(state, choice);
            state.v3.revise();
        }
    }
    gallery::tick(state, base, focused);
    police::finish_tick(state, base, focused);
    task_actions::finish_tick(state, base, focused);
    let menu = &mut state.v3;
    menu.gameplay.refresh_ammo(base, menu.prefs.switches.ammo);
    menu.settings.foreground = focused;
    menu.settings.player_god=menu.prefs.switches.god;
    menu.applied.god=menu.prefs.switches.god && menu.gameplay.setting_status(Feature::PlayerGod)==ActionResult::Applied;
    menu.settings.never_wanted = menu.prefs.switches.wanted;
    menu.settings.lock_doors=menu.prefs.lock_doors;
    menu.settings.lock_accessories=u8::from(menu.prefs.lock_hat)|(u8::from(menu.prefs.lock_glasses)<<1);
    menu.settings.physique=menu.prefs.body_jason|(menu.prefs.body_lucia<<3)|(u8::from(menu.prefs.body_lock)<<6);
    menu.settings.weather_lock=if menu.prefs.weather_hold {0x80|menu.prefs.weather_type} else {0};
    menu.settings.noclip_movement = focused && !state.open && crate::menu_keys::walk_ready();
    // 保留穿墙开关意图，实际碰撞状态由脚本按焦点和步行状态恢复。
    let teleport_page = state.open && menu.nav.view == View::Section &&
        state.stack.last().is_some_and(|&(screen, _)| screen == Screen::Teleport);
    let bound = |id| menu.bindings.index(id).is_some_and(|index| menu.bindings.get(index).is_some());
    menu.settings.waypoint_poll = focused && (teleport_page || !state.open && bound("waypoint"));
    menu.settings.short_teleport_poll = focused && (teleport_page ||
        !state.open && ["forward", "back", "up"].into_iter().any(bound));
    menu.settings.tracker_poll = focused && if state.open {
        menu.nav.view == View::Section && state.stack.last().is_some_and(|&(screen, _)| screen == Screen::Vehicles)
    } else { menu.bindings.has_prefix("tracker") };
    menu.settings.checking_poll = focused && if state.open { menu.nav.category == Some(3) } else { menu.bindings.has_prefix("bank.") };
    menu.settings.auto_drive_poll = poll_auto_drive(&menu.bindings, focused, state.open, menu.settings.tracker_poll);
    menu.gameplay.refresh_v34(base, menu.settings);
    menu.applied.wanted = menu.settings.never_wanted &&
        menu.gameplay.setting_status(Feature::NeverWanted) == ActionResult::Applied;
    if let Some((action, result)) = menu.gameplay.take_action_result() {
        if menu.shortcut_action == Some(action) {
            menu.shortcut_action = None;
            if focused && !state.open { menu.start_toast(); }
        }
        if menu.travel_pending == Some(action) {
            menu.travel_pending = None;
        }
        if matches!(action, Action::RepairVehicle | Action::WeaponPreset(_) | Action::Waypoint | Action::ShortTeleport(_) | Action::RemoveTracker | Action::SetWeather(_)) {
            tracing::info!(?action, ?result, "mandymenu: gameplay action completed");
        }
        if let Action::SetWeather(preset)=action {
            if result==ActionResult::Applied {
                menu.prefs.weather_type=preset;
                menu.weather_current=preset;
                if preset==0 {menu.prefs.weather_hold=false;}
                // 一次切换只执行一次。锁已打开时将选择带到下次启动。
                menu.save();
            }
        }
        if let Action::CreditBuckMe(requested) = action {
            menu.checking_pending = false;
            let credited = menu.gameplay.credited();
            tracing::info!(requested, credited, ?result, "mandymenu: BuckMe transaction completed");
            if matches!(result, ActionResult::Applied | ActionResult::AccountPartial) {
                let amount = money(credited);
                let (zh, en) = result_text(result, Feature::BuckMe);
                menu.notice(format!("{amount} · {zh}"), format!("{amount} · {en}"));
            } else {
                menu.notice_action(action, result);
            }
        } else {
            menu.notice_action(action, result);
        }
    }
    if let Some(result) = menu.gameplay.take_drive_event() {
        tracing::info!(?result, "mandymenu: auto drive ended");
        if focused && !state.open { menu.start_toast(); }
        menu.notice_action(Action::AutoDrive, result);
    }
    if let Some(setting) = menu.selected_setting {
        let feature = setting.feature();
        let mut result = menu.gameplay.setting_status(feature);
        if matches!(setting, Setting::InfiniteReserve | Setting::NoRagdoll | Setting::VehicleGod | Setting::VehicleComplete | Setting::UnlimitedNitrous) && !menu.gameplay.available(feature) {
            if result == ActionResult::Applied { result = ActionResult::Unavailable; }
        }
        if setting == Setting::InfiniteReserve && result != ActionResult::Pending {
            tracing::info!(?result, enabled = menu.settings.infinite_reserve, "mandymenu: reserve request completed");
        }
        if setting == Setting::NoRagdoll && result != ActionResult::Pending {
            tracing::info!(?result, enabled = menu.settings.no_ragdoll, "mandymenu: no-ragdoll request completed");
        }
        if setting == Setting::Noclip && result != ActionResult::Pending {
            tracing::info!(?result, enabled = menu.settings.noclip, "mandymenu: no-clip request completed");
        }
        if setting == Setting::VehicleGod && result != ActionResult::Pending {
            tracing::info!(?result, enabled = menu.settings.vehicle_god, "mandymenu: vehicle-invulnerability request completed");
        }
        if matches!(result, ActionResult::Applied) {
            let (zh, en) = setting.name();
            let (zh_value, en_value) = setting.value(&menu.settings);
            menu.notice(format!("{zh} · {zh_value}"), format!("{en} · {en_value}"));
        } else {
            menu.notice_result(setting.name(), result, feature);
        }
        if !matches!(result, ActionResult::Pending) { menu.selected_setting = None; }
    }
    if focused && state.open && matches!(menu.nav.view,View::Section|View::Extra(ExtraPage::Cash,_))
        && state.stack.last().is_some_and(|&(screen, _)| screen == Screen::Items)
    {
        if menu.gameplay.refresh_wallet(base) {
            menu.revise();
        }
    } else {
        menu.gameplay.forget_wallet();
    }
}

pub(super) fn wanted_requested(state: &State) -> bool {
    state.v3.prefs.switches.wanted
}

pub(super) fn sync_switches(state: &mut State, base: usize) {
    if !*MENU_ON { return }
    // SAFETY: 菜单已确认映像，只在当前游戏角色存在时同步剩余开关。
    if unsafe { *((base + PLAYER_PED) as *const usize) } == 0 { return }
    let desired = state.v3.prefs.switches;
    let menu = &mut state.v3;
    let running_mandy = MANDY_MODE.load(Ordering::Relaxed);
    if menu.applied.mandy && desired.mandy && !running_mandy {
        menu.prefs.switches.mandy = false;
        menu.applied.mandy = false;
        menu.save();
    } else if desired.mandy != menu.applied.mandy && SCRIPT.hooked.load(Ordering::Relaxed) {
        state.note = mandy_mode(desired.mandy);
        menu.applied.mandy = MANDY_MODE.load(Ordering::Relaxed);
    }
    if desired.weather != menu.applied.weather {
        super::super::vipatch::WEATHER_FIX.store(desired.weather, Ordering::Relaxed);
        menu.applied.weather = desired.weather;
    }
}

fn localized(menu: &Menu, label: &str, choice: Choice) -> String {
    let names = match choice {
        Choice::Heal => ("恢复生命与修理载具", "Heal and repair"),
        Choice::God(_) => ("无敌模式", "God mode"),
        Choice::NeverWanted => ("锁定零通缉", "Never wanted"),
        Choice::WantedUp => ("增加通缉点数", "Increase wanted level"),
        Choice::WantedDown => ("减少通缉点数", "Decrease wanted level"),
        Choice::Wanted(_) => ("清除通缉", "Clear wanted level"),
        Choice::BecomeNearest => ("切换为附近角色", "Become nearest character"),
        Choice::BecomeProtagonist(_) if label == "JASON" => ("切换为 Jason", "Become Jason"),
        Choice::BecomeProtagonist(_) => ("切换为 Lucia", "Become Lucia"),
        Choice::MakeModel(_, true) => ("切换为 Mandy", "Become Mandy"),
        Choice::MakeModel(_, false) => ("生成 Mandy", "Spawn Mandy"),
        Choice::Open(Screen::MandyOutfits) => ("Mandy 服装", "Mandy outfits"),
        Choice::MandyMode(_) => ("Mandy 模式", "Mandy mode"),
        Choice::Clone(Cloned::Nearest) => ("克隆附近角色", "Clone nearest character"),
        Choice::Clone(Cloned::Me) => ("克隆自己", "Clone player"),
        Choice::BecomeClone => ("切换为最近生成或克隆的角色", "Control last spawn or clone"),
        Choice::Go(Goal::Forward) => ("向前传送 25 米", "Move forward 25 m"),
        Choice::Go(Goal::Up) => ("向上传送 25 米", "Move up 25 m"),
        Choice::Go(Goal::Save) => ("保存当前位置", "Save current position"),
        Choice::Go(Goal::Saved) => ("前往已保存位置", "Go to saved position"),
        Choice::NextWeather => ("切换到下一种天气", "Next weather"),
        Choice::HourBy(1) => ("时间快进一小时", "Advance one hour"),
        Choice::HourBy(_) => ("时间倒退一小时", "Go back one hour"),
        Choice::HourAt(12) => ("设为正午", "Set noon"),
        Choice::HourAt(_) => ("设为午夜", "Set midnight"),
        Choice::Language => ("界面语言", "Interface language"),
        Choice::Remember => ("记住功能设置", "Remember settings"),
        Choice::InfiniteAmmo => ("无限弹药", "Unlimited ammo"),
        Choice::SwitchView => ("切换第一／第三人称", "Switch first-/third-person view"),
        Choice::WeatherFix(_) => ("天气修正", "Weather fix"),
        _ => return label.to_owned(),
    };
    menu.tr(names.0, names.1).to_owned()
}

fn detail(menu: &Menu, choice: Choice, disabled: bool) -> String {
    let pair = if disabled {
        match choice {
            Choice::InfiniteAmmo => ("当前游戏的弹药接口不可用。", "The ammunition binding is unavailable for this title."),
            _ => ("零通缉已锁定。关闭后可以手动调整通缉点数。", "Turn off Never wanted to adjust the wanted level manually."),
        }
    } else {
        match choice {
            Choice::NeverWanted => ("开启时清除当前通缉，并将通缉上限设为零。关闭后恢复正常通缉规则。", "Clear the current wanted level and cap it at zero. Turn off to restore standard wanted rules."),
            Choice::Remember => ("保存开关、倍率和密度。语言、收藏和快捷键始终保存。单次操作不会重放。", "Keep switches, power and densities. Language, favorites and shortcuts always persist. Actions never repeat on restart."),
            Choice::InfiniteAmmo => ("当前角色开火不消耗弹匣子弹，无需换弹。关闭后恢复正常消耗。", "Fire without using rounds from the clip. Turn off to resume normal ammunition use."),
            Choice::Language => ("切换整套菜单的简体中文或英文。启动时恢复上次选择。", "Switch the interface between Chinese and English. Your choice is restored on startup."),
            Choice::God(_) => ("跟随当前可操作角色。直接扣除生命值时按该角色生命恢复。","Protect the controlled character and restore direct health losses on that character."),
            Choice::Heal => ("恢复生命并修理当前载具。", "Restore health and repair the current vehicle."),
            Choice::Spawn(_) => ("确认后在当前角色附近生成这款载具。","Spawn the selected model nearby."),
            Choice::BecomeClone => ("支持收藏生成及克隆的角色。","Use a saved model spawn or a clone."),
            Choice::Open(_) => ("进入查看子项。", "Open this group to browse its entries."),
            Choice::WeatherFix(_) => ("使用故事章节对应的季节天气。", "Use the weather for the story chapter's season."),
            Choice::MandyMode(_) => ("将周围角色换为 Mandy。", "Replace nearby characters with Mandy."),
            Choice::Nothing => ("MandyMenu 项目及贡献者。", "MandyMenu and its contributors."),
            _ => ("确认后立即执行此操作。", "Confirm to run this action."),
        }
    };
    menu.tr(pair.0, pair.1).into()
}

fn blocked(menu: &Menu, choice: Choice) -> bool {
    match choice {
        Choice::InfiniteAmmo => !menu.gameplay.ammo_available() && !menu.gameplay.ammo_applied(),
        _ => menu.prefs.switches.wanted && matches!(choice, Choice::WantedUp | Choice::WantedDown | Choice::Wanted(_)),
    }
}

fn action_info(action: Action) -> ((&'static str, &'static str), Feature, (&'static str, &'static str)) {
    match action {
        Action::SetWeather(_) => scene::action_name(action),
        Action::AutoDrive => (("自动驾驶至地图标记", "Auto drive to waypoint"), Feature::AutoDrive,
            ("驾驶地面载具前往地图标记。手动操作立即接管，下车、换车或移除标记时停止。", "Drive a ground vehicle to the waypoint. Manual driving takes over immediately. Exiting, switching, or removing the waypoint stops the route.")),
        Action::CreditBuckMe(_) => (("活期账户入账", "Checking deposit"), Feature::BuckMe,
            ("通过游戏原生交易入账，保留剧情账户额度。金额超过剩余空间时只入账可接收的部分。", "Deposit through the game’s own transaction, up to the available room in the current story tier.")),
        Action::RefillAmmo => (("一键补满弹药", "Refill all ammo"), Feature::RefillAmmo,
            ("将当前角色已持有武器的弹匣和备弹补到游戏允许的上限。", "Fill the clips and reserves of all weapons the current player owns.")),
        Action::RepairVehicle => (("维修当前载具", "Repair current vehicle"), Feature::RepairVehicle,
            ("维修当前角色所在的载具。", "Repair the vehicle the current player is in.")),
        Action::RemoveTracker => (("移除当前载具追踪器", "Remove current vehicle tracker"), Feature::RemoveTracker,
            ("仅作用于当前驾驶的载具，移除后回读追踪器状态。", "Remove the tracker from the vehicle you are driving and verify its status.")),
        Action::Waypoint => (("传送到地图标记", "Teleport to waypoint"), Feature::Waypoint,
            ("加载标记处的地面并移动。驾车时传送同一辆车，保留驾驶位、乘员和车头方向。", "Load ground at the waypoint and move there. When driving, the same vehicle, occupants and heading travel with you.")),
        Action::ShortTeleport(ShortDirection::Forward) => (("向前传送 5 米", "Teleport forward 5 m"), Feature::ShortTeleport,
            ("沿角色或车头朝向水平移动。", "Move horizontally along the character or vehicle heading.")),
        Action::ShortTeleport(ShortDirection::Backward) => (("向后传送 5 米", "Teleport backward 5 m"), Feature::ShortTeleport,
            ("沿角色或车头的反方向水平移动。", "Move horizontally opposite the character or vehicle heading.")),
        Action::ShortTeleport(ShortDirection::Up) => (("向上传送 5 米", "Teleport up 5 m"), Feature::ShortTeleport,
            ("在原地增加高度，保留朝向与座位。", "Gain height in place and keep heading and seats.")),
        Action::WeaponPreset(index) => (LOADOUTS[usize::from(index)].1, Feature::WeaponPresets,
            ("为当前角色发放此套武器预设。", "Give this loadout to the current player.")),
        Action::GiveWeapon(_) => (("发放武器", "Give weapon"), Feature::WeaponByName,
            ("为当前角色发放这把武器。", "Give this weapon to the current player.")),
    }
}

fn auto_drive_status(menu: &Menu) -> ActionResult {
    if menu.gameplay.drive_tracked() { return ActionResult::DriveRunning; }
    if !menu.gameplay.available(Feature::AutoDrive) { return ActionResult::Unavailable; }
    match menu.gameplay.setting_status(Feature::AutoDrive) {
        ActionResult::Unavailable => ActionResult::Pending,
        status => status,
    }
}

fn checking_status(menu: &Menu) -> ActionResult {
    if !menu.gameplay.available(Feature::BuckMe) { return ActionResult::Unavailable; }
    if menu.checking_pending { return ActionResult::Pending; }
    menu.gameplay.setting_status(Feature::BuckMe)
}

fn travel_status(menu: &Menu, feature: Feature) -> ActionResult {
    if !menu.gameplay.available(feature) {
        return ActionResult::Unavailable;
    }
    if menu.travel_pending.is_some() { return ActionResult::Pending; }
    match menu.gameplay.setting_status(feature) {
        ActionResult::Unavailable => ActionResult::Pending,
        status => status,
    }
}

fn result_text(result: ActionResult, feature: Feature) -> (&'static str, &'static str) {
    match result {
        ActionResult::Applied => match feature {
            Feature::RefillAmmo => ("弹药已补满", "Ammo refilled"),
            Feature::RepairVehicle => ("载具已维修", "Vehicle repaired"),
            Feature::RemoveTracker => ("已移除追踪器，回读为空", "Tracker removed; readback clear"),
            Feature::Waypoint => ("已到达地图标记", "Waypoint reached"),
            Feature::ShortTeleport => ("已完成", "Complete"),
            Feature::WeaponPresets => ("已应用武器预设", "Loadout applied"),
            Feature::WeaponByName => ("武器已发放", "Weapon issued"),
            Feature::BuckMe => ("已入账", "Deposited"),
            _ => ("已生效", "Applied"),
        },
        ActionResult::Pending if feature == Feature::Waypoint => ("正在加载目标地面", "Loading destination ground"),
        ActionResult::Pending if feature == Feature::ShortTeleport => ("等待传送", "Waiting to teleport"),
        ActionResult::Pending if feature == Feature::NoRagdoll => ("等待可操作角色", "Waiting for a controllable player"),
        ActionResult::Pending => ("等待游戏处理", "Awaiting game"),
        ActionResult::WaypointNoLanding => ("未取得地面高度，已取消传送", "Ground height unavailable; teleport cancelled"),
        ActionResult::WaypointChanged if feature == Feature::ShortTeleport =>
            ("操控对象已变化，已取消传送", "Controlled entity changed. Teleport cancelled."),
        ActionResult::WaypointChanged => ("标记或角色状态已变化，已取消传送", "Waypoint or player status changed; teleport cancelled"),
        ActionResult::WaypointOnFoot => ("请先下车并恢复角色控制", "Leave the vehicle and regain control first"),
        ActionResult::WaypointNoclip => ("请先关闭穿墙移动", "Switch off no-clip first"),
        ActionResult::TrackerAbsent => ("当前载具没有追踪器", "No tracker fitted"),
        ActionResult::FocusLocked => ("等待剧情解锁专注", "Waiting for the story to unlock focus"),
        ActionResult::AlreadyFull => ("所有武器的弹药已满", "All weapons are fully stocked"),
        ActionResult::AccountClosed => ("未开户", "Account unopened"),
        ActionResult::AccountFull => ("已达剧情额度", "Story tier limit reached"),
        ActionResult::NitrousMissing => ("当前车辆未装氮气", "Nitrous not fitted"),
        ActionResult::DriveGroundOnly => ("仅地面载具", "Ground vehicles only"),
        ActionResult::DriveNoMarker => ("未设置地图标记", "No waypoint set"),
        ActionResult::DriveNoRoad => ("未找到标记附近的道路", "No road near the waypoint"),
        ActionResult::DriveRunning => ("行驶中", "Driving"),
        ActionResult::DriveTakeover => ("检测到手动操作，已接管", "Manual driving resumed"),
        ActionResult::DriveArrived => ("已到达地图标记", "Waypoint reached"),
        ActionResult::DriveStopped => ("自动驾驶已停止", "Auto drive stopped"),
        ActionResult::TravelPassenger => ("请先驾驶或下车", "Take the wheel or exit"),
        ActionResult::TravelGroundOnly => ("仅地面载具", "Ground vehicles only"),
        ActionResult::TravelDriveBusy => ("自动驾驶仍在交接，请稍后重试", "Auto drive is still handing over control. Try again shortly."),
        ActionResult::AccountPartial => ("已入账至剧情额度", "Deposited up to the story tier limit"),
        ActionResult::Unavailable => ("当前游戏版本的功能接口不可用。", "This feature is unavailable for the current title build."),
        ActionResult::NotReady => match feature {
            Feature::PlayerGod | Feature::Physique | Feature::LockAccessories => ("等待可操作角色", "Waiting for a playable character"),
            Feature::LockDoors => ("等待驾驶载具", "Waiting to drive a vehicle"),
            Feature::ManualWeather => ("天气暂未就绪", "Weather is not ready"),
            Feature::RepairVehicle => ("请先进入载具。", "Enter a vehicle first."),
            Feature::RemoveTracker => ("请坐在驾驶位", "Take the driver’s seat"),
            Feature::UnlimitedStamina | Feature::UnlimitedFocus => ("等待可操作角色", "Waiting for a controllable player"),
            Feature::VehicleGod | Feature::VehicleComplete | Feature::VehiclePower | Feature::UnlimitedNitrous => ("等待驾驶载具", "Waiting to drive a vehicle"),
            Feature::AutoDrive => ("需要驾驶地面载具", "Take the driver’s seat in a ground vehicle"),
            Feature::Waypoint | Feature::ShortTeleport => ("等待可操作角色", "Waiting for a controllable player"),
            Feature::NoRagdoll => ("等待可操作角色", "Waiting for a controllable player"),
            Feature::Noclip => ("限步行角色使用", "On foot only"),
            _ => ("游戏尚未准备好。请进入可操作场景后重试。", "The game is not ready. Try again after loading into play."),
        },
        ActionResult::Unconfirmed if feature == Feature::BuckMe => ("入账待确认，请检查游戏账单。", "Deposit unconfirmed. Check the in-game account."),
        ActionResult::Unconfirmed => ("游戏结果待确认。", "The game result is unconfirmed."),
    }
}

fn page_name(menu: &Menu, page: ExtraPage) -> (&'static str, &'static str) {
    match page {
        ExtraPage::Weather|ExtraPage::Body|ExtraPage::Wardrobe|ExtraPage::ModelLooks|ExtraPage::Clothing|ExtraPage::ClothesGroup(_)=>scene::title(page),
        ExtraPage::Locked => ("已锁定的 NPC", "Locked NPC"),
        ExtraPage::Favorites => ("NPC 外观收藏", "Saved NPC appearances"),
        ExtraPage::Saved(_) => ("收藏的模型", "Saved model"),
        ExtraPage::Remove(_) => ("移出收藏", "Remove from list"),
        ExtraPage::Cash => ("随身现金", "Pocket cash"),
        ExtraPage::Checking => ("BuckMe 活期账户", "BuckMe Checking"),
        ExtraPage::NamedWeapons => ("添加物品", "Add items"),
        ExtraPage::Loadouts => ("装备预设", "Loadouts"),
        ExtraPage::VehicleCatalog => ("生成载具", "Spawn vehicle"),
        ExtraPage::VehicleGroup(group) => VEHICLE_GROUP_NAMES[menu.vehicle_groups[group].category],
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CashAvailability {
    Ready,
    WalletUnavailable,
    WouldExceed,
    AtOrAboveLimit,
}

impl CashAvailability {
    fn detail(self) -> (String, String) {
        let limit = money(CASH_LIMIT);
        let (zh, en) = match self {
            Self::Ready => ("确认一次，将所选金额加入当前角色的随身现金。", "Confirm once to add this amount to the current character’s cash."),
            Self::WalletUnavailable => ("当前角色的钱包尚未就绪。进入可操作场景后重试。", "The current character’s wallet is unavailable. Try again after loading into play."),
            Self::WouldExceed => return (format!("这一档会使随身现金超过 {limit}。可选择额度内的档位。"),
                format!("This amount would take cash above {limit}. Choose a preset within the limit.")),
            Self::AtOrAboveLimit => return (format!("当前随身现金已达到或超过 {limit}。"),
                format!("Cash on hand is already at or above {limit}.")),
        };
        (zh.into(), en.into())
    }
}

fn cash_availability(balance: Option<i64>, at_limit_for_amount: bool) -> CashAvailability {
    match balance {
        None => CashAvailability::WalletUnavailable,
        Some(cash) if cash >= CASH_LIMIT => CashAvailability::AtOrAboveLimit,
        Some(_) if at_limit_for_amount => CashAvailability::WouldExceed,
        Some(_) => CashAvailability::Ready,
    }
}

fn render_cash(menu: &Menu, amount: i64) -> (Row, String) {
    let balance = menu.gameplay.cash();
    let status = cash_availability(balance, menu.gameplay.cash_at_limit_for(amount));
    let value = match status {
        CashAvailability::Ready => menu.tr("执行", "Run"),
        CashAvailability::WalletUnavailable => menu.tr("钱包未就绪", "Wallet unavailable"),
        CashAvailability::WouldExceed | CashAvailability::AtOrAboveLimit => menu.tr("超过上限", "Over limit"),
    };
    let amount = money(amount);
    let name = if menu.prefs.english { format!("Add {amount} cash") } else { format!("增加现金 {amount}") };
    let (zh, en) = status.detail();
    let mut detail = menu.tr(&zh, &en).to_owned();
    detail.push_str("\n\n");
    if let Some(cash) = balance {
        detail.push_str(&format!("{} · {}\n", menu.tr("随身现金", "Cash on hand"), money(cash)));
    }
    detail.push_str(&format!("{} · {}", menu.tr("随身现金上限", "Cash limit"), money(CASH_LIMIT)));
    (Row { name, value: value.into(), enabled: status == CashAvailability::Ready, on: false }, detail)
}

fn render_entry(state: &State, label: String, entry: Entry) -> (Row, String) {
    let menu = &state.v3;
    let tr = |(zh, en)| menu.tr(zh, en);
    let run = menu.tr("执行", "Run");
    let unavailable = menu.tr("不可用", "Unavailable");
    let row = |name: String, value: &str, enabled, on, detail: &str| {
        (Row { name, value: value.into(), enabled, on }, detail.to_owned())
    };
    match entry {
        Entry::Scene(op) => scene::row(state,op),
        Entry::Npc(_) => npc::row(menu,entry),
        Entry::PoliceSupport => return police::render(menu),
        Entry::PoliceResponse => row(menu.tr("快速响应规模", "Rapid response size").into(),
            menu.tr("原生派遣", "Native dispatch"), true, false,
            menu.tr("首次呼叫和手动增援由游戏调度。固定车组与警种编成待验证。",
                "The game handles initial dispatch and manual backup. Fixed crews and specialist units await verification.")),
        Entry::PoliceIdentity => row(menu.tr("警察身份", "Police identity").into(),
            menu.tr("待验证", "Awaiting verification"), true, false,
            menu.tr("启用前需要验证警员识别友军，以及再次执行时完整恢复原游戏角色。",
                "Requires verified friendly recognition and restoration of the original character.")),
        Entry::PoliceDismiss => {
            let enabled = police::can_dismiss(menu);
            let (value, detail) = menu.police_dismissal.map_or_else(
                || (menu.tr(if enabled { "执行" } else { "等待警力到场" },
                    if enabled { "Run" } else { "Awaiting arrival" }).to_owned(),
                    menu.tr("确认后停止增援，有原车的警员乘车撤离，无车的步行离场。",
                        "Confirm to stop backup and request departures by original vehicle or on foot.").to_owned()),
                |result| result.labels(menu),
            );
            row(menu.tr("遣散警员", "Dismiss officers").into(), &value, enabled, false, &detail)
        },
        Entry::PoliceBatch => {
            let value = menu.police_batch.map_or_else(
                || menu.tr("暂无派遣", "No dispatch yet").to_owned(),
                |batch| batch.label(menu),
            );
            let detail = menu.police_batch.map_or_else(
                || menu.tr("显示游戏确认的首批或增援回执。", "Shows confirmed initial dispatch and backup results.").to_owned(),
                |batch| batch.detail(menu),
            );
            row(menu.tr("最近一批", "Latest wave").into(), &value, true, false, &detail)
        },
        Entry::PoliceWithdraw => row(menu.tr("解除警情", "End incident").into(),
            if menu.police_withdrawing { menu.tr("正在解除", "Ending incident") }
            else if menu.police_status.can_withdraw() { menu.tr("执行", "Run") }
            else { menu.tr("暂无进行中的警情", "No active incident") },
            menu.police_status.can_withdraw() && !menu.police_withdrawing && !menu.police_dismissing, false,
            menu.tr("结束本次警援跟踪和增援请求。已到场警员继续由游戏控制。",
                "Stop tracking and requesting support for this incident. Officers on scene remain under game control.")),
        Entry::PoliceStatus => {
            let (zh, en) = police::incident_status(menu);
            row(menu.tr("当前警情", "Current incident").into(), menu.tr(zh, en), true, false,
                menu.tr("仍有威胁时保持同案跟踪。现场信息暂缺时保留已确认的统计。",
                    "Tracking continues while threats remain. Confirmed totals stay visible when field reports are incomplete."))
        },
        Entry::PlayerAction(op) => return task_actions::render(menu, op),
        Entry::CheckingBalance => {
            let status = checking_status(menu);
            let value = menu.gameplay.checking().filter(|_| status != ActionResult::AccountClosed)
                .map_or_else(|| tr(result_text(status, Feature::BuckMe)).into(),
                    |(amount, room)| format!("{} / {}", money(amount), money(amount.saturating_add(room))));
            row(menu.tr("当前可用余额", "Available balance").into(), &value, false, false,
                menu.tr("游戏账户的当前余额与可接收额度。", "Current game account balance and available room."))
        }
        Entry::Open(page) => {
            let detail = match page {
                ExtraPage::Locked | ExtraPage::Favorites | ExtraPage::Saved(_) | ExtraPage::Remove(_) => return npc::row(menu, entry),
                ExtraPage::Weather => ("选择天气、锁定或恢复自动循环。","Select, hold or release the weather."),
                ExtraPage::Body => ("选择并锁定当前主角的体型。","Choose and hold the current protagonist’s physique."),
                ExtraPage::Wardrobe => ("给当前角色换装。","Change what the current character is wearing."),
                ExtraPage::ModelLooks => ("浏览当前模型自带外观。","Browse looks made for the current model."),
                ExtraPage::Clothing | ExtraPage::ClothesGroup(_) => ("在当前角色身上试穿可用部件。","Try compatible clothing on the current character."),
                ExtraPage::Cash => ("选择要增加的现金金额，随身上限 $20,000。","Choose an amount. Cash limit $20,000."),
                ExtraPage::Checking => ("直接向当前游戏账户入账。", "Deposit directly into the current game account."),
                ExtraPage::NamedWeapons => ("预览武器与物品的资料，选中后确认发放。", "Preview weapons and items before confirming the grant."),
                ExtraPage::Loadouts => ("浏览四套武器预设。", "Browse four weapon loadouts."),
                ExtraPage::VehicleCatalog | ExtraPage::VehicleGroup(_) => ("按类别查找车型。", "Browse vehicle models by category."),
            };
            let value = if page == ExtraPage::Weather {
                let (zh,en)=scene::weather_title(if menu.prefs.weather_hold {menu.prefs.weather_type}else{menu.weather_current});
                format!("{}  ›",menu.tr(zh,en))
            } else if page == ExtraPage::Checking {
                menu.gameplay.checking().filter(|_| checking_status(menu) != ActionResult::AccountClosed)
                    .map_or_else(|| "›".into(), |(amount, _)| format!("{}  ›", money(amount)))
            } else if page == ExtraPage::Cash { menu.gameplay.cash().map_or_else(||"›".into(), |n|format!("{}  ›",money(n))) } else { "›".into() };
            row(tr(page_name(menu, page)).into(), &value, true, false, tr(detail))
        }
        Entry::Action(Action::CreditBuckMe(amount)) => {
            let status = checking_status(menu);
            let (_, feature, detail) = action_info(Action::CreditBuckMe(amount));
            let name = format!("{} {}", menu.tr("入账", "Deposit"), money(i64::from(amount)));
            let mut line=row(name, if status == ActionResult::Applied { run } else { tr(result_text(status, feature)) },
                status == ActionResult::Applied, false, tr(detail));
            if let Some((balance,room))=menu.gameplay.checking() && matches!(status,ActionResult::Applied|ActionResult::AccountFull) {
                let limit=money(balance.saturating_add(room));
                let credit=money(room.min(i64::from(amount)).max(0));
                let room=money(room);
                line.1=if menu.prefs.english{format!("Account limit {limit}. Available room {room}. This deposit can credit {credit}.")}
                    else{format!("账户上限 {limit}，剩余额度 {room}。本次可入账 {credit}。")};
            }
            line
        }
        Entry::Action(Action::AutoDrive) => {
            let status = auto_drive_status(menu);
            let (name, feature, detail) = action_info(Action::AutoDrive);
            let driving = status == ActionResult::DriveRunning;
            let ready = status == ActionResult::Applied;
            row(tr(name).into(), if ready { menu.tr("启动", "Start") } else { tr(result_text(status, feature)) },
                driving || ready, driving, tr(detail))
        }
        Entry::Action(action @ (Action::Waypoint | Action::ShortTeleport(_))) => {
            let (name, feature, info) = action_info(action);
            let status = travel_status(menu, feature);
            let enabled = status == ActionResult::Applied;
            let detail = match status {
                ActionResult::Applied => info,
                ActionResult::Pending if menu.travel_pending.is_none() => ("正在确认传送条件", "Checking travel readiness"),
                ActionResult::Pending if menu.travel_pending == Some(Action::Waypoint) =>
                    result_text(status, Feature::Waypoint),
                _ => result_text(status, feature),
            };
            let value = match status {
                ActionResult::Applied => run,
                ActionResult::Unavailable => unavailable,
                ActionResult::DriveNoMarker => menu.tr("地图无标记", "No waypoint"),
                ActionResult::WaypointOnFoot => menu.tr("需要步行", "On foot required"),
                ActionResult::WaypointNoclip => menu.tr("请先关闭穿墙", "Disable no-clip first"),
                ActionResult::Pending if menu.travel_pending.is_some() => tr(detail),
                ActionResult::Pending => menu.tr("确认中", "Checking"),
                _ => tr(detail),
            };
            row(tr(name).into(), value, enabled, false, tr(detail))
        }
        Entry::Action(action) => {
            let (name, feature, info) = action_info(action);
            let enabled = match action {
                Action::WeaponPreset(index) => loadout_choice(&state.items, index).is_some(),
                _ => menu.gameplay.available(feature),
            };
            let info = if enabled { info } else { result_text(ActionResult::Unavailable, feature) };
            let value=match action {
                _ if !enabled=>unavailable,
                Action::SetWeather(choice @ 1..=5)=>{
                    if menu.prefs.weather_hold && menu.prefs.weather_type==choice
                        && menu.gameplay.setting_status(Feature::ManualWeather)==ActionResult::Applied {
                        menu.tr("当前","Current")
                    }else if !menu.prefs.weather_hold && menu.weather_current==choice {
                        menu.tr("已选","Selected")
                    }else{
                        menu.tr("切换","Set")
                    }
                }
                _=>run,
            };
            row(tr(name).into(), value, enabled, false, tr(info))
        }
        Entry::Setting(setting) => {
            let feature = setting.feature();
            let status = if menu.gameplay.available(feature) { menu.gameplay.setting_status(feature) }
                else if setting==Setting::VehiclePower && menu.gameplay.setting_status(feature)==ActionResult::Unconfirmed {
                    return row(tr(setting.name()).into(),menu.tr("恢复待确认","Restore unconfirmed"),false,false,
                        menu.tr("引擎强化已停用，原车倍率恢复待确认。","Boost stopped. Previous vehicle restoration is unconfirmed."));
                } else { ActionResult::Unavailable };
            if setting == Setting::UnlimitedNitrous && status != ActionResult::Unavailable {
                let enabled = menu.settings.unlimited_nitrous;
                let on = enabled && status == ActionResult::Applied;
                let value = if !enabled { menu.tr("关闭", "Off") } else if on {
                    menu.tr("已应用", "Applied")
                } else { tr(result_text(status, feature)) };
                return row(tr(setting.name()).into(), value, true, on, tr(setting.detail()));
            }
            if setting.resource_refill() && status != ActionResult::Unavailable {
                let on = setting.has_request(&menu.settings);
                let waiting = on && matches!(status, ActionResult::NotReady | ActionResult::FocusLocked | ActionResult::Unconfirmed);
                let value = if waiting { tr(result_text(status, feature)) } else { tr(setting.value(&menu.settings)) };
                return row(tr(setting.name()).into(), value, true, on, tr(setting.detail()));
            }
            if setting == Setting::VehicleComplete && status == ActionResult::Applied && menu.settings.vehicle_complete {
                return row(tr(setting.name()).into(), menu.tr("已应用", "Applied"), true, true, tr(setting.detail()));
            }
            let (value, info, enabled, on) = match status {
                ActionResult::Applied | ActionResult::AlreadyFull => (tr(setting.value(&menu.settings)), tr(setting.detail()), true, setting.toggle(&menu.settings) == Some(true)),
                ActionResult::NotReady if matches!(feature, Feature::VehicleGod | Feature::VehicleComplete | Feature::VehiclePower) && !setting.has_request(&menu.settings) => {
                    (tr(setting.value(&menu.settings)), tr(setting.detail()), true, false)
                }
                ActionResult::Pending | ActionResult::NotReady | ActionResult::Unconfirmed
                    if matches!(feature, Feature::VehicleGod | Feature::VehicleComplete | Feature::VehiclePower | Feature::Noclip)
                        || feature == Feature::NoRagdoll && status != ActionResult::Unconfirmed => {
                    let waiting = tr(result_text(status, feature));
                    let value = if status == ActionResult::Unconfirmed {
                        menu.tr("待确认", "Unconfirmed")
                    } else {
                        waiting
                    };
                    let requested = setting.has_request(&menu.settings);
                    return (Row { name: tr(setting.name()).into(), value: value.into(), enabled: requested || matches!(feature, Feature::VehicleGod | Feature::VehicleComplete | Feature::VehiclePower | Feature::Noclip), on: false },
                        format!("{waiting} · {}",tr(setting.detail())));
                }
                ActionResult::Pending | ActionResult::Unconfirmed => (tr(setting.value(&menu.settings)), tr(result_text(status, feature)), true, false),
                ActionResult::NotReady => (menu.tr("未就绪", "Not ready"), tr(result_text(status, feature)), setting.has_request(&menu.settings), false),
                _ => (unavailable, tr(result_text(status, feature)), false, false),
            };
            row(tr(setting.name()).into(), value, enabled, on, info)
        }
        Entry::Existing(Choice::AddCash(amount)) => render_cash(menu, amount),
        Entry::Existing(Choice::Open(ADD_ITEMS)) => row(
            menu.tr("添加物品", "Add items").into(), "›", true, false,
            menu.tr("按名称发放武器，或浏览可添加的物品分类。", "Give weapons by name or browse item categories."),
        ),
        Entry::Existing(Choice::Open(FALLBACK_ALL_ITEMS)) => row(
            menu.tr("全部物品", "All items").into(), "›", true, false,
            menu.tr("浏览游戏发放表中的全部物品。", "Browse all entries in the game’s item table."),
        ),
        Entry::Existing(choice) => {
            let label = match choice {
                Choice::Open(Screen::ItemPage(page)) => {
                    let page = &state.item_pages[page];
                    format!("{} {}", item_group(menu, &page.title), page.total)
                }
                Choice::Give(_) if !menu.prefs.english && label.starts_with("ITEM ") => format!("物品 {}", &label[5..]),
                Choice::MandyOutfit(_) if !menu.prefs.english => label.replace("ANY OUTFIT", "任意服装").replace("OUTFIT ", "服装 "),
                Choice::Nothing if !menu.prefs.english => label
                    .replace("DEVELOPED BY ", "开发者 · ").replace("PS5 MENU RESEARCH", "PS5 菜单研究")
                    .replace("GTA6 NATIVE DB", "GTA VI 原生接口数据库").replace("VI-PATCH SETTINGS", "VI-Patch 设置")
                    .replace("WEATHER - ", "天气 · "),
                _ => label,
            };
            let switches = menu.prefs.switches;
            let toggle=requested(menu,entry);
            let enabled = !blocked(menu, choice);
            let pending = match choice {
                Choice::NeverWanted => switches.wanted != menu.applied.wanted,
                Choice::God(_) => switches.god != menu.applied.god,
                Choice::MandyMode(_) => switches.mandy != menu.applied.mandy,
                Choice::WeatherFix(_) => switches.weather != menu.applied.weather,
                Choice::InfiniteAmmo => switches.ammo != menu.gameplay.ammo_applied(),
                _ => false,
            };
            let value = match (toggle, choice) {
                (_, Choice::InfiniteAmmo) if !enabled => unavailable,
                (Some(_), _) if pending => menu.tr("等待生效", "Pending"),
                (Some(true), _) => menu.tr("开启", "On"),
                (Some(false), _) => menu.tr("关闭", "Off"),
                (_, Choice::Open(_)) => "›",
                (_, Choice::Language) => menu.tr("简体中文", "English"),
                (_, Choice::Nothing) => "",
                _ if !enabled => menu.tr("已锁定", "Locked"),
                _ => run,
            }.into();
            let info = detail(menu, choice, !enabled);
            let row = Row { name: localized(menu, &label, choice), value, enabled, on: toggle == Some(true) && !pending };
            (row, info)
        }
    }
}

pub(super) fn render(state: &State) -> Option<Frame> {
    render_at(state, crate::overlay::height())
}

fn render_at(state: &State, height: i32) -> Option<Frame> {
    let menu = &state.v3;
    if !menu.focused {
        return None;
    }
    if let Some(aim)=&menu.npc.aim {
        return Some(Frame{revision:menu.revision,english:menu.prefs.english,sight:Some(aim.sight.clone()),..Frame::default()});
    }
    let note = if menu.changed {
        menu.tr("保存设置失败", "Could not save preferences").into()
    } else if let Some((zh, en)) = &menu.notice {
        menu.tr(zh, en).into()
    } else if state.note.is_empty() {
        menu.tr("准备就绪", "Ready").into()
    } else if menu.prefs.english {
        state.note.clone()
    } else {
        translate_status(&state.note)
    };
    if !state.open {
        return menu.toast_until.map(|_| Frame {
            mode: Mode::Toast,
            note,
            english: menu.prefs.english,
            ..Frame::default()
        });
    }
    if let Some(kind) = gallery::kind(menu) {
        return Some(gallery::frame(state, kind, height, note));
    }
    let lists = list(state);
    let (screen, cursor) = *state.stack.last()?;
    let (cn, en) = menu.nav.category.map_or(("", ""), tabs);
    let section = menu.tr(cn, en);
    let subpage_name = |screen| match screen {
        ADD_ITEMS => menu.tr("添加物品", "Add items").into(),
        FALLBACK_ALL_ITEMS => menu.tr("全部物品", "All items").into(),
        Screen::ItemPage(_) => item_group(menu, &title(screen, &lists)).to_owned(),
        Screen::MandyOutfits => menu.tr("Mandy 服装", "Mandy outfits").into(),
        _ => title(screen, &lists),
    };
    let mut ancestry: Vec<String> = Vec::new();
    let (mode, title, len, picked, extra) =
        match menu.nav.view {
            View::Section => {
                ancestry.extend(state.stack.iter().take(state.stack.len().saturating_sub(1)).enumerate().map(
                    |(depth, (screen, _))| if depth == 0 { section.into() } else { subpage_name(*screen) },
                ));
                let title = if state.stack.len() == 1 { section.into() } else { subpage_name(screen) };
                (Mode::Rows, title, row_count(screen, &lists), cursor, None)
            }
            View::Extra(page, cursor) => {
                ancestry.extend(state.stack.iter().enumerate().map(|(depth, (screen, _))| {
                    if depth == 0 { section.into() } else { subpage_name(*screen) }
                }));
                if matches!(page, ExtraPage::Saved(_) | ExtraPage::Remove(_)) {
                    ancestry.push(menu.tr("NPC 外观收藏", "Saved NPC appearances").into());
                }
                if matches!(page, ExtraPage::VehicleGroup(_)) {
                    let (zh, en) = page_name(menu, ExtraPage::VehicleCatalog);
                    ancestry.push(menu.tr(zh, en).into());
                }
                let (zh, en) = page_name(menu, page);
                (Mode::Rows, menu.tr(zh, en).into(), extra_count(menu, page, &state.models), cursor, Some(page))
            }
        };
    let picked = picked.min(len.saturating_sub(1));
    let count = crate::overlay::capacity(height);
    let first = reveal(menu.top, picked, len, count, menu.free);
    let mut controls = Vec::new();
    let mut persistence = String::new();
    let balance = if extra == Some(ExtraPage::Cash) { menu.gameplay.cash().map_or_else(String::new,|n|format!("{} / $20,000",money(n))) } else if extra == Some(ExtraPage::Checking) {
        render_entry(state, String::new(), Entry::CheckingBalance).0.value
    } else {
        String::new()
    };
    let mut details = match &mode {
        Mode::Rows if extra == Some(ExtraPage::Favorites) && len == 0 =>
            menu.tr("先用光标选取 NPC，再收藏外观。", "Pick an NPC and save its appearance first.").into(),
        Mode::Rows if extra == Some(ExtraPage::NamedWeapons) && len == 0 => menu
            .tr(
                "当前游戏发放表中没有可用的已命名武器。",
                "No named weapons are available from the current title’s item list.",
            )
            .into(),
        Mode::Rows if len == 0 => {
            menu.tr("此分类暂无可用条目。", "No entries are available in this section.").into()
        }
        _ => String::new(),
    };
    let mut shortcut = None;
    let mut row_keys = Vec::new();
    let rows = (first..len)
        .take(count)
        .map(|index| {
            let (label, entry) = extra.map_or_else(
                || row_at(screen, index, &lists),
                |page| extra_row(menu, page, index, &state.models),
            );
            use crate::overlay::Control;
            let (mut row, mut info) = render_entry(state, label, entry);
            if let Some((zh, en)) = context_block(state, entry) {
                row.enabled = false;
                row.value = menu.tr(zh, en).into();
                info = row.value.clone();
            }
            if entry == Entry::Setting(Setting::VehiclePower) && !row.enabled && menu.gameplay.setting_status(Feature::VehiclePower)!=ActionResult::Unconfirmed {
                row.value = menu.tr("暂不支持", "Unsupported").into();
            }
            if matches!(entry, Entry::Existing(Choice::WantedUp | Choice::WantedDown | Choice::Wanted(_)))
                && !row.enabled
            {
                row.value = menu.tr("零通缉已锁定", "Never wanted is on").into();
            }
            let control = if let Some(on) = requested(menu, entry) {
                if index == picked && entry != Entry::Existing(Choice::Remember) {
                    persistence = if menu.prefs.remember {
                        menu.tr("记住开关", "Remembered")
                    } else {
                        menu.tr("仅本次会话", "This session")
                    }
                    .into();
                }
                Control::Switch(on)
            } else if let Some((i, values)) = options(menu, entry) {
                Control::Value(i, values.len())
            } else {
                match entry {
                    Entry::Open(page) => {
                        row.value = match page {
                            ExtraPage::VehicleCatalog => {
                                let groups = menu.vehicle_groups.len();
                                let models = state.models.len();
                                if !menu.prefs.english {
                                    format!("{groups} 类  /  {models} 款  ›")
                                } else {
                                    format!("{groups} groups  /  {models} models  ›")
                                }
                            }
                            ExtraPage::VehicleGroup(group) => {
                                let n = menu.vehicle_groups[group].models.len();
                                if !menu.prefs.english {
                                    format!("{n} 款  ›")
                                } else {
                                    format!("{n} models  ›")
                                }
                            }
                            ExtraPage::ModelLooks => format!("{} {}  ›",menu.looks.len(),menu.tr("套","outfits")),
                            ExtraPage::Clothing => "›".into(),
                            ExtraPage::Locked | ExtraPage::Favorites | ExtraPage::Saved(_) | ExtraPage::Remove(_) |
                            ExtraPage::Checking | ExtraPage::Cash | ExtraPage::NamedWeapons | ExtraPage::Weather => row.value,
                            _ => format!("{}  ›", extra_count(menu, page, &state.models)),
                        };
                        Control::Sub
                    }
                    Entry::Existing(Choice::Open(_)) => Control::Sub,
                    Entry::Existing(Choice::Spawn(_)) => {
                        row.value = menu.tr("生成", "Spawn").into();
                        Control::Run
                    }
                    Entry::Action(Action::AutoDrive) if row.on => Control::Stop,
                    Entry::PoliceResponse | Entry::PoliceIdentity | Entry::PoliceBatch | Entry::PoliceStatus => Control::Info,
                    _ => Control::Run,
                }
            };
            controls.push(control);
            let key =
                shortcuts::id(state,entry).map(|id| (index, menu.bindings.index(&id).and_then(|i|menu.bindings.get(i)).map(|key|key.to_string())));
            row_keys.push(key.as_ref().and_then(|(_, key)| key.clone()));
            if index == picked {
                details = info
                    .replace("仅本次会话。", "")
                    .replace("This session only.", "")
                    .split('\n')
                    .filter(|s| {
                        !s.trim().is_empty() && !s.starts_with("当前状态") && !s.starts_with("Current state")
                    })
                    .collect::<Vec<_>>()
                    .join(" · ");
                shortcut = key;
            }
            row
        })
        .collect();
    if screen == Screen::Credits {
        details = menu.tr("项目与贡献者", "Project credits").into();
    }
    if screen == Screen::Categories && len == 0 {
        details = menu.tr("使用 Q / E 切换分类。", "Use Q / E to change tabs.").into();
    }
    let picker = menu.picker.and_then(|(entry, i)| picker_options(menu, entry).map(|(_, labels)| (i, labels)));
    Some(Frame {
        catalog: None,
        height,
        total: len,
        controls,
        persistence,
        balance,
        picker,
        revision: menu.revision,
        english: menu.prefs.english,
        tab: menu.nav.category,
        tabs: (0..MAIN.len())
            .map(|i| {
                let (cn, en) = tabs(i);
                menu.tr(cn, en).into()
            })
            .collect(),
        title,
        breadcrumb: ancestry.join(" / "),
        mode,
        rows,
        first,
        picked,
        detail: details,
        note,
        shortcut,
        row_keys,
        sight: None,
        editor: menu.binding.map(|edit| render_editor(state, edit)),
    })
}

fn render_editor(state: &State, edit: BindingEdit) -> crate::overlay::Editor {
    let menu=&state.v3;
    let old = menu.bindings.get(edit.index);
    let owner = edit.draft.and_then(|chord| menu.bindings.find(chord)).filter(|&owner| owner != edit.index);
    let message = if let Some((zh, en)) = edit.error {
        menu.tr(zh, en).into()
    } else if edit.recording != KeyRecording::Idle {
        menu.tr("现在可录入 Enter、Esc、Tab 和方向键。", "Enter, Esc, Tab and arrow keys are now recordable.").into()
    } else if let Some(owner) = owner {
        let name = shortcuts::label(state, owner);
        if menu.prefs.english { format!("Already bound to {name}.") } else { format!("当前用于「{name}」。") }
    } else if edit.draft.is_some() {
        menu.tr("仅检查 MandyMenu 内重复绑定。菜单关闭时触发。", "Only MandyMenu duplicates are checked. Active when the menu is closed.").into()
    } else {
        menu.tr("点击按键框可录入 Enter、Esc、Tab 和方向键。", "Select the key field to record Enter, Esc, Tab or the arrow keys.").into()
    };
    let save = if owner.is_some() { menu.tr("替换并保存", "Replace & save") } else { menu.tr("保存", "Save") };
    crate::overlay::Editor {
        title: format!("{} · {}", menu.tr("设置快捷键", "Set shortcut"), shortcuts::label(state, edit.index)),
        previous: format!("{} · {}", menu.tr("当前绑定", "Current shortcut"),
            old.map_or_else(|| menu.tr("未设置", "Unassigned").into(), |key| key.to_string())),
        draft: if edit.recording != KeyRecording::Idle {
            menu.tr("请按一次要绑定的键", "Press the key to bind").into()
        } else {
            edit.draft.map_or_else(|| menu.tr("按键或点击录入", "Press a key or select to record").into(), |key| key.to_string())
        },
        draft_is_key: edit.draft.is_some() && edit.recording == KeyRecording::Idle,
        draft_active: edit.focus == BINDING_DRAFT || edit.recording != KeyRecording::Idle,
        message,
        buttons: [(save.into(), edit.draft.is_some() && edit.recording == KeyRecording::Idle),
            (menu.tr("清除绑定", "Clear shortcut").into(), old.is_some() && edit.recording == KeyRecording::Idle),
            (menu.tr("取消", "Cancel").into(), true)],
        focus: edit.focus,
    }
}

fn item_group<'a>(menu: &Menu, name: &'a str) -> &'a str {
    match (menu.prefs.english, name) {
        (false, "单件武器") => "常规武器",
        (false, "未分类") => "待识别",
        (true, "单件武器") => "Weapons",
        (true, "步枪与狙击枪") => "Rifles and sniper rifles",
        (true, "冲锋枪") => "Submachine guns",
        (true, "近战武器") => "Melee weapons",
        (true, "其他武器") => "Other weapons",
        (true, "手枪与左轮") => "Pistols and revolvers",
        (true, "霰弹枪") => "Shotguns",
        (true, "重型与投掷武器") => "Heavy and thrown weapons",
        (true, "工具") => "Tools",
        (true, "手持工具") => "Handheld tools",
        (true, "装备预设") => "Loadouts",
        (true, "部分组件已识别") => "Partially identified",
        (true, "全部组件已识别") => "Fully identified",
        (true, "未分类") => "Unidentified",
        (true, "全部物品") => "All items",
        _ => name,
    }
}

fn translate_status(note: &str) -> String {
    match note {
        "NPC SPAWNED WITH APPEARANCE" => return "已生成 NPC，已还原收藏外观。".into(),
        "YOU ARE NPC WITH APPEARANCE" => return "已切换到 NPC，已还原收藏外观。".into(),
        "NPC SPAWNED APPEARANCE PARTIAL" => return "已生成 NPC，游戏只应用了可确认的部件。".into(),
        "YOU ARE NPC APPEARANCE PARTIAL" => return "已切换到 NPC，游戏只应用了可确认的部件。".into(),
        _ => {}
    }
    let translated = match note {
        "HEALED AND REPAIRED" => "已恢复生命并修理载具",
        "WANTED LEVEL UP" => "已增加通缉点数",
        "WANTED LEVEL DOWN" => "已减少通缉点数",
        "WANTED LEVEL 0" => "已清除通缉",
        "NO PLAYER YET" => "角色尚未载入",
        "NO PLAYER REFERENCE" => "无法取得当前角色",
        "NO SCRIPT HOOK" => "游戏脚本尚未就绪",
        "NEXT WEATHER" => "已切换天气",
        "ASKED. WAITING FOR THE GAME" => "已请求，等待游戏处理",
        "NO INVENTORY COMPONENT" => "当前角色没有物品栏",
        "INVENTORY ID NOT FOUND" => "无法获取物品栏编号",
        "OFFLINE ID NOT ACCEPTED" => "游戏未接受离线物品编号",
        "NO SPOT SAVED" => "尚未保存位置",
        "PLAYER NOT AS EXPECTED" => "当前角色状态无法执行此操作",
        "TURN OFF MANDY MODE TO CLONE" => "请先关闭 Mandy 模式，再克隆角色",
        "NPC REQUEST CANCELLED" => "场景、焦点或角色已变化，已取消操作",
        "STILL MAKING THE LAST ONE" => "正在生成上一名角色",
        "NPC SPAWNED" => "已生成同模型角色",
        note if note.starts_with("CLONE MADE (KIND ") => "已克隆角色",
        "NPC SPAWN AMBIGUOUS" => "出现多个同模型角色，已取消切换",
        "LOADING THE MODEL" => "正在加载模型",
        "YOU ARE NPC" => "已切换到新角色",
        "NOT BECOME NPC" => "切换到新角色失败",
        "TARGET LOST" => "所选角色已离场或受保护",
        "CLONING SELECTED NPC" => "正在克隆所选 NPC",
        "CLONE ASKED" => "已请求克隆角色",
        "CLONE FAILED" => "克隆角色失败",
        "NO CLONE TURNED UP" => "未找到新克隆角色",
        "BECAME THE CLONE" => "已切换为最近角色",
        "NOT BECOME THE CLONE" => "无法切换为最近角色",
        "YOU ARE THE CLONE" => "当前已是克隆角色",
        "NO CLONE. CLONE SOMEONE FIRST" => "请先生成或克隆一个角色",
        "THE MODEL DID NOT LOAD" => "模型加载失败",
        "OUTFIT ON" => "已应用服装",
        "MANDY MODE ON" => "Mandy 模式已开启",
        "THE NEW PED NEVER TURNED UP" => "未找到新角色",
        "THE NEW PED WENT AWAY" => "新角色已离开场景",
        "NO OUTFITS LISTED FOR HER" => "暂无 Mandy 服装",
        "MANDY MODE: LOADING MANDY" => "Mandy 模式正在加载",
        "MANDY MODE OFF" => "Mandy 模式已关闭",
        "STILL LOADING THE LAST ONE" => "上一个载具还在加载",
        _ => {
            for (prefix, label) in [("LOADING ", "正在加载"), ("SPAWNED ", "已生成"), ("HOUR ", "当前小时"), ("NOT GIVEN ", "发放失败"), ("GIVEN ", "已发放"), ("SAVED ", "已保存位置")] {
                if let Some(value) = note.strip_prefix(prefix) {
                    if matches!(prefix,"LOADING "|"SPAWNED ") && VEHICLE_NAMES.contains_key(value.to_ascii_uppercase().as_str()) {
                        return format!("{label} · {}",vehicle_label(value,false));
                    }
                    return format!("{label} · {value}");
                }
            }
            return note.into();
        }
    };
    translated.into()
}

#[cfg(test)]
mod v34_layout_tests {
    use super::*;

    #[test]
    fn cash_confirmation_requires_foreground_and_current_painted_revision() {
        assert!(can_confirm_cash(5, Some(5), true));
        assert!(!can_confirm_cash(5, Some(4), true));
        assert!(!can_confirm_cash(5, None, true));
        assert!(!can_confirm_cash(5, Some(5), false));
    }

    #[test]
    fn cash_displays_older_balances_without_treating_them_as_eligible() {
        assert_eq!(cash_availability(None, false), CashAvailability::WalletUnavailable);
        assert_eq!(cash_availability(Some(19_900), false), CashAvailability::Ready);
        assert_eq!(cash_availability(Some(19_901), true), CashAvailability::WouldExceed);
        assert_eq!(cash_availability(Some(20_000), true), CashAvailability::AtOrAboveLimit);
        assert_eq!(cash_availability(Some(20_001), true), CashAvailability::AtOrAboveLimit);
        assert_eq!(money(20_001), "$20,001");
    }

    #[test]
    fn vehicle_catalog_groups_only_models_available_to_the_spawner() {
        let names = ["jetmax".into(), "emerus".into(), "custom".into()];
        let groups = vehicle_groups(&names, "4|jetmax\n0|EMERUS\n0|absent\n4|jetmax\n99|custom");
        assert_eq!(groups.iter().map(|group| (group.category, group.models.as_slice())).collect::<Vec<_>>(),
            [(0, [1].as_slice()), (4, [0].as_slice()), (15, [2].as_slice())]);
        assert!(vehicle_groups(&names, "").is_empty());
    }

    #[test]
    fn bundled_vehicle_catalog_has_all_327_unique_models_in_15_groups() {
        let models: Vec<_> = default_vehicle_models().split(',').map(str::to_owned).collect();
        let groups = vehicle_groups(&models, VEHICLE_CATALOG);
        assert_eq!(models.len(), 327);
        assert_eq!(groups.len(), 15);
        assert_eq!(groups.iter().map(|group| group.models.len()).sum::<usize>(), models.len());
        let mut nav = Navigation { category: Some(2), view: View::Extra(ExtraPage::VehicleGroup(3), 7) };
        assert!(nav.back());
        assert_eq!(nav.view, View::Extra(ExtraPage::VehicleCatalog, 3));
    }

    #[test]
    fn checking_page_uses_story_room_and_disables_while_pending_or_full() {
        let mut state = test_state(Screen::Items, vec![]);
        state.v3.focused = true;
        state.v3.nav.enter(3);
        state.stack[0].1 = 3;
        state.v3.gameplay.enable_test_checking(12_500, 2_500);
        activate(&mut state, 0, Entry::Open(ExtraPage::Checking));
        let frame = render(&state).unwrap();
        assert_eq!(frame.balance, "$12,500 / $15,000");
        assert!(frame.detail.contains("本次可入账 $1,000"));
        send_key(&mut state,Command::Down);
        assert!(render(&state).unwrap().detail.contains("本次可入账 $2,500"));
        assert!(frame.rows[2].enabled);
        assert_eq!(frame.rows[2].name, "入账 $50,000");
        let shots = std::env::var_os("MANDYMENU_V1_SHOTS").map(std::path::PathBuf::from);
        crate::tests::draw_test_frame(&frame, shots.as_ref().map(|p| p.join("checking-native.bmp")).as_deref().map(std::path::Path::as_os_str), false);
        state.v3.checking_pending = true;
        assert!(!render(&state).unwrap().rows[2].enabled);
        state.v3.checking_pending = false;
        state.v3.gameplay.enable_test_checking(15_000, 0);
        assert!(!render(&state).unwrap().rows[2].enabled);
        assert!(state.v3.nav.back());
        assert_eq!(state.stack[0].1, 3);
    }

    #[test]
    fn experimental_protection_remembers_parent_and_resets_together() {
        let mut state = test_state(Screen::Vehicles, vec![]);
        state.v3.focused = true;
        state.v3.nav.enter(2);
        state.stack[0].1 = 2;
        state.v3.gameplay.enable_test_vehicle_complete();
        let shots = std::env::var_os("MANDYMENU_V1_SHOTS").map(std::path::PathBuf::from);
        let before = render(&state).unwrap();
        assert_eq!(before.rows[2].name, "完全无敌【实验性】");
        assert!(before.rows[2].enabled);
        activate(&mut state, 0, Entry::Setting(Setting::VehicleComplete));
        let after = render(&state).unwrap();
        assert!(after.rows[2].on);
        assert!(state.v3.settings.vehicle_god);
        assert!(state.v3.prefs.vehicle_god && state.v3.prefs.vehicle_complete);
        crate::tests::draw_test_frame(&after, shots.as_ref().map(|p| p.join("vehicle-native.bmp")).as_deref().map(std::path::Path::as_os_str), false);
        Setting::VehicleGod.change(&mut state.v3.settings);
        assert!(!state.v3.settings.vehicle_complete);
    }

    #[test]
    fn vehicle_switches_restore_requests_even_without_a_driver_or_installed_nitrous() {
        let mut state = test_state(Screen::Vehicles, vec![]);
        state.v3.prefs = Preferences { remember: true, ..Preferences::default() };
        state.v3.settings = Menu::requested_settings(state.v3.prefs);
        state.v3.gameplay.enable_test_vehicle_complete();
        state.v3.gameplay.enable_test_driving(ActionResult::NitrousMissing, ActionResult::DriveNoMarker);
        let god = Entry::Setting(Setting::VehicleGod);
        let nitrous = Entry::Setting(Setting::UnlimitedNitrous);
        activate(&mut state, 0, god);
        activate(&mut state, 0, nitrous);

        let restored = Menu::requested_settings(Preferences::decode(&state.v3.prefs.encode()));
        assert!(restored.vehicle_god && restored.unlimited_nitrous);
        assert!(!restored.vehicle_complete);

        activate(&mut state, 0, god);
        assert!(!state.v3.prefs.vehicle_god && state.v3.prefs.unlimited_nitrous);
        activate(&mut state, 0, nitrous);
        let restored = Menu::requested_settings(Preferences::decode(&state.v3.prefs.encode()));
        assert!(!restored.vehicle_god && !restored.unlimited_nitrous);
    }

    #[test]
    fn items_contains_cash_and_loadouts_above_the_add_items_group() {
        let mut root = ItemPage::new("Items");
        root.rows.extend([ItemRow::Page(1), ItemRow::Page(2), ItemRow::Page(3), ItemRow::Page(4), ItemRow::Page(5)]);
        let pages = [root, ItemPage::new("单件武器"), ItemPage::new("工具"), ItemPage::new("装备预设"),
            ItemPage::new("未分类"), ItemPage::new("全部物品")];
        let lists = Lists { models: &[], items: &[], item_pages: &pages, places: &[], categories: &[], outfits: &[] };
        assert_eq!(row_count(Screen::Items, &lists), 7);
        assert_eq!(row_at(Screen::Items, 3, &lists).1, Entry::Open(ExtraPage::Checking));
        assert_eq!(row_at(Screen::Items, 0, &lists).1, Entry::Existing(Choice::InfiniteAmmo));
        assert_eq!(row_at(Screen::Items, 1, &lists).1, Entry::Action(Action::RefillAmmo));
        assert_eq!(row_at(Screen::Items, 2, &lists).1, Entry::Setting(Setting::InfiniteReserve));
        assert_eq!(row_at(Screen::Items, 4, &lists).1, Entry::Open(ExtraPage::Cash));
        let st=ui_state(3);
        for (index, amount) in [100, 1000, 10000].into_iter().enumerate() {
            assert_eq!(extra_row(&st.v3,ExtraPage::Cash,index,&st.models).1, Entry::Existing(Choice::AddCash(amount)));
        }
        assert_eq!(row_at(Screen::Items, 5, &lists).1, Entry::Open(ExtraPage::Loadouts));
        assert_eq!(row_at(Screen::Items, 6, &lists).1, Entry::Open(ExtraPage::NamedWeapons));
        assert_eq!(row_count(ADD_ITEMS, &lists), 5);
        assert_eq!(row_at(ADD_ITEMS, 0, &lists).1, Entry::Open(ExtraPage::NamedWeapons));
        for (index, page) in [1, 2, 4, 5].into_iter().enumerate() {
            assert_eq!(row_at(ADD_ITEMS, index + 1, &lists).1, Entry::Existing(Choice::Open(Screen::ItemPage(page))));
        }
        assert!((0..row_count(Screen::Player, &lists)).all(|index| {
            !matches!(row_at(Screen::Player, index, &lists).1, Entry::Existing(Choice::AddCash(_)))
        }));
    }

    #[test]
    fn add_items_keeps_a_flat_all_items_fallback() {
        let items = [(41, "某个物品".into())];
        let lists = Lists { models: &[], items: &items, item_pages: &[], places: &[], categories: &[], outfits: &[] };
        assert_eq!(row_count(ADD_ITEMS, &lists), 2);
        assert_eq!(row_at(ADD_ITEMS, 0, &lists).1, Entry::Open(ExtraPage::NamedWeapons));
        assert_eq!(row_at(ADD_ITEMS, 1, &lists).1, Entry::Existing(Choice::Open(FALLBACK_ALL_ITEMS)));
        assert_eq!(row_count(FALLBACK_ALL_ITEMS, &lists), 1);
        assert_eq!(row_at(FALLBACK_ALL_ITEMS, 0, &lists).1, Entry::Existing(Choice::Give(0)));
    }

    #[test]
    fn returning_from_catalog_and_nested_items_restores_parent_selection() {
        let mut nav = Navigation::default();
        nav.enter(3);
        let mut stack = vec![(Screen::Items, 7), (ADD_ITEMS, 0)];
        nav.view = View::Extra(ExtraPage::NamedWeapons, 9);
        assert!(back_page(&mut nav, &mut stack));
        assert_eq!(nav.view, View::Section);
        assert_eq!(stack.last(), Some(&(ADD_ITEMS, 0)));

        stack[1].1 = 1;
        stack.extend([(Screen::ItemPage(1), 2), (Screen::ItemPage(6), 8)]);
        assert!(back_page(&mut nav, &mut stack));
        assert_eq!(stack.last(), Some(&(Screen::ItemPage(1), 2)));
        assert!(back_page(&mut nav, &mut stack));
        assert_eq!(stack.last(), Some(&(ADD_ITEMS, 1)));
        assert!(back_page(&mut nav, &mut stack));
        assert_eq!(stack.last(), Some(&(Screen::Items, 7)));
        assert!(!back_page(&mut nav, &mut stack));
        assert_eq!(nav.view, View::Section);
        assert_eq!(nav.category, Some(3));
    }

    #[test]
    fn named_weapons_use_only_catalog_names_and_existing_give_ids() {
        let items = [(41, "菜单旧名".into()), (13, "项目".into())];
        let names = vec![(41, 4, "游戏名称".to_string()), (99, 9, "不可发放".to_string()),
                         (41, 4, "游戏名称".to_string())];
        let named = catalog_weapons(&items, names);
        assert_eq!(named.len(), 1);
        assert_eq!(named[0].name, "游戏名称");
        assert_eq!(named[0].item_index, 0);
        assert_eq!(named[0].item_type, 4);
    }

    fn test_state(screen: Screen, models: Vec<String>) -> State {
        let menu = Menu::load(&models);
        State {
            base: None,
            models,
            places: Vec::new(),
            categories: Vec::new(),
            held: [false; 7],
            v3: menu,
            open: true,
            stack: vec![(screen, 0)],
            saved: None,
            bench: BenchState::default(),
            items: [0x5576_4E41, 0x8594_97C4, 0x6A9A_1CBE, 0x0DA0_D93D]
                .map(|id| (id, String::new())).into(),
            item_classifications: Vec::new(),
            item_pages: Vec::new(),
            item_names: Vec::new(),
            note: String::new(),
            phase: Phase::Idle,
            last: Instant::now(),
            outfits: Vec::new(),
        }
    }

    #[test]
    fn player_view_renders_two_independent_resource_toggles() {
        let mut state = test_state(Screen::Player, Vec::new());
        state.v3.focused = true;
        state.v3.nav.enter(0);
        state.stack[0].1 = PLAYER_V3.len() + 2;
        state.v3.gameplay.enable_test_resources();
        activate(&mut state, 0, Entry::Setting(Setting::UnlimitedFocus));
        let frame = render(&state).unwrap();
        assert_eq!(frame.rows[frame.rows.len() - 2].name, "无限耐力");
        assert_eq!(frame.rows[frame.rows.len() - 2].value, "关闭");
        assert_eq!(frame.rows.last().unwrap().name, "无限专注度");
        assert!(frame.rows.last().unwrap().enabled && frame.rows.last().unwrap().on);
        assert_eq!(row_at(Screen::Player, PLAYER_V3.len() + 1, &list(&state)).1, Entry::Setting(Setting::UnlimitedStamina));
        assert_eq!(row_at(Screen::Player, PLAYER_V3.len() + 2, &list(&state)).1, Entry::Setting(Setting::UnlimitedFocus));
        let mut settings = Settings::default();
        Setting::UnlimitedStamina.change(&mut settings);
        assert!(settings.unlimited_stamina && !settings.unlimited_focus);
        Setting::UnlimitedFocus.change(&mut settings);
        Setting::UnlimitedStamina.change(&mut settings);
        assert!(!settings.unlimited_stamina && settings.unlimited_focus);
        let path = std::env::var_os("MANDYMENU_RESOURCE_SHOT");
        crate::tests::draw_test_frame(&frame, path.as_deref(), false);
    }

    #[test]
    fn driving_v1_matches_confirmed_rows_and_status_feedback() {
        unsafe extern "C" { fn mandy_test_driving_v1() -> i32; }
        assert_eq!(unsafe { mandy_test_driving_v1() }, 0);
        let mut state = test_state(Screen::Vehicles, vec![]);
        state.v3.focused = true;
        state.v3.nav.enter(2);
        state.stack[0].1 = 3;
        state.v3.gameplay.enable_test_driving(ActionResult::NitrousMissing, ActionResult::DriveNoMarker);
        activate(&mut state, 0, Entry::Setting(Setting::UnlimitedNitrous));
        let waiting = render(&state).unwrap();
        assert_eq!(waiting.rows[3].value, "当前车辆未装氮气");
        assert!(!waiting.rows[4].enabled);
        assert_eq!(waiting.rows[4].value, "未设置地图标记");
        state.v3.gameplay.enable_test_driving(ActionResult::Applied, ActionResult::DriveRunning);
        state.stack[0].1 = 4;
        let active = render(&state).unwrap();
        assert_eq!(active.rows[3].value, "已应用");
        assert!(active.rows[4].on && active.rows[4].enabled);
        assert_eq!(active.rows[4].value, "行驶中");
        let shot = std::env::var_os("MANDYMENU_DRIVING_SHOTS").map(std::path::PathBuf::from);
        crate::tests::draw_test_frame(&active, shot.as_ref().map(|p| p.join("driving-v1-native.bmp")).as_deref().map(std::path::Path::as_os_str), false);
        activate(&mut state, 0, Entry::Setting(Setting::UnlimitedNitrous));
        assert!(!state.v3.settings.unlimited_nitrous);
    }

    #[test]
    fn auto_drive_hotkey_matches_the_vehicle_row_and_editor() {
        let mut state = test_state(Screen::Vehicles, vec![]);
        state.v3.bindings = Bindings::decode("heal=F2\nwaypoint=F12\n");
        state.v3.focused = true;
        state.v3.nav.enter(2);
        state.stack[0].1 = 4;
        let entry = Entry::Action(Action::AutoDrive);
        let index = shortcut_index(entry).unwrap();
        let key = state.v3.bindings.get(index).unwrap();
        assert_eq!(SHORTCUTS[state.v3.bindings.find(key).unwrap()].0, entry);
        let frame = render(&state).unwrap();
        assert_eq!(frame.shortcut, Some((4, Some("F3".into()))));
        assert_eq!(frame.row_keys[4].as_deref(), Some("F3"));

        edit_binding(&mut state.v3, index);
        let frame = render(&state).unwrap();
        let editor = frame.editor.as_ref().unwrap();
        assert_eq!(editor.title, "设置快捷键 · 自动驾驶至地图标记");
        assert_eq!(editor.previous, "当前绑定 · F3");
        let shot = std::env::var_os("MANDYMENU_DRIVING_SHOTS")
            .map(|path| std::path::PathBuf::from(path).join("drive-shortcut-native.bmp"));
        crate::tests::draw_test_frame(&frame, shot.as_deref().map(std::path::Path::as_os_str), false);

        assert!(poll_auto_drive(&state.v3.bindings, true, false, false));
        assert!(!poll_auto_drive(&state.v3.bindings, false, false, false));
        state.v3.bindings = Bindings::decode("auto_drive=none\n");
        assert!(!poll_auto_drive(&state.v3.bindings, true, false, false));
        assert!(poll_auto_drive(&state.v3.bindings, true, true, true));
    }

    #[test]
    fn vehicle_views_render_and_selected_model_reaches_spawn() {
        let models = default_vehicle_models().split(',').map(str::to_owned).collect();
        let mut state = test_state(Screen::Vehicles, models);
        state.v3.focused = true;
        state.v3.nav.enter(2);
        state.stack[0].1 = 2;
        let frame = render(&state).unwrap();
        assert_eq!(frame.rows[2].name, "完全无敌【实验性】");
        assert_eq!(frame.rows[6].name, "移除当前载具追踪器");
        state.stack[0].1 = 8;
        let scrolled = render(&state).unwrap();
        assert_eq!(scrolled.rows.last().unwrap().name, "生成载具");
        let shot = std::env::var_os("MANDYMENU_VEHICLE_SHOTS").map(std::path::PathBuf::from);
        crate::tests::draw_test_frame(&frame, shot.as_ref().map(|p| p.join("mandymenu-vehicles-native.bmp")).as_deref().map(std::path::Path::as_os_str), false);
        activate(&mut state, 0, Entry::Open(ExtraPage::VehicleCatalog));
        let frame = render(&state).unwrap();
        assert_eq!(frame.total, 327);
        assert_eq!(frame.rows[0].name, "培罗艾梅鲁斯");
        assert_eq!(frame.rows[0].value, "EMERUS");
        assert_eq!(frame.breadcrumb, "载具");
        crate::tests::draw_test_frame(&frame, shot.as_ref().map(|p| p.join("mandymenu-vehicle-catalog-native.bmp")).as_deref().map(std::path::Path::as_os_str), false);
        assert_eq!(click(&mut state, Target::Row(0)), None);
        assert_eq!(click(&mut state, Target::CatalogApply), None);
        assert_eq!(gallery_confirm(&mut state, false, true), Some(Choice::Spawn(0)));
    }

    fn ui_state(i: usize) -> State {
        let mut st = test_state(MAIN[i].1, default_vehicle_models().split(',').map(str::to_owned).collect());
        st.v3.nav.enter(i);
        st.v3.focused = true;
        st.v3.prefs.catalog_grid = false;
        st.v3.bindings = Bindings::decode("heal=F2\nwaypoint=F12\nnoclip=F11");
        st.v3.gameplay.enable_test_resources();
        st.v3.gameplay.enable_test_vehicle_complete();
        st.v3.gameplay.enable_test_driving(ActionResult::Applied, ActionResult::DriveRunning);
        st.v3.prefs.remember = true;
        st.v3.settings.unlimited_nitrous = true;
        st.v3.prefs.unlimited_nitrous = true;
        st
    }
    fn ui_snap(st: &State, h: i32, name: &str) -> Frame {
        let frame = render_at(st, h).unwrap();
        let path =
            std::env::var_os("MANDYMENU_V1_SHOTS").map(|p| std::path::PathBuf::from(p).join(format!("{name}.bmp")));
        crate::tests::draw_test_frame(&frame, path.as_deref().map(std::path::Path::as_os_str), false);
        frame
    }
    fn send_key(st: &mut State, command: Command) -> Option<Choice> {
        dispatch(st, 0, Some(command), None)
    }
    fn click(st: &mut State, target: Target) -> Option<Choice> {
        let revision = st.v3.revision;
        dispatch(st, 0, None, Some(crate::overlay::Pointer { revision, target, click: true }))
    }

    fn gallery_confirm(st: &mut State, keyboard: bool, current: bool) -> Option<Choice> {
        let kind = gallery::kind(&st.v3).unwrap();
        let revision = st.v3.revision;
        let pointer = (!keyboard).then_some(crate::overlay::Pointer { revision, target: Target::CatalogApply, click: true });
        gallery::dispatch(st, kind, 0, keyboard.then_some(Command::Confirm), pointer,
            |_| Some(if current { revision } else { revision.wrapping_sub(1) }))
    }

    fn catalog_snap(st: &State, name: &str) -> Frame {
        let frame = render_at(st, 1080).unwrap();
        let dir = std::env::var_os("MANDYMENU_V23_CATALOG_SHOTS").map(std::path::PathBuf::from);
        let shot = dir.as_ref().map(|p| p.join(format!("v23-live-{name}.bmp")));
        crate::tests::draw_test_frame(&frame, shot.as_deref().map(std::path::Path::as_os_str), false);
        assert_eq!(crate::overlay::test_dimensions(&frame), (1180, 700));
        frame
    }

    #[test]
    fn vehicle_travel_v1_rows_and_shortcuts() {
        let mut state = ui_state(4);
        state.v3.gameplay.enable_test_travel(ActionResult::Applied, ActionResult::Applied);
        state.stack[0].1 = 0;
        let frame = catalog_snap(&state, "vehicle-travel-ready");
        assert_eq!(frame.rows.iter().map(|row| row.name.as_str()).collect::<Vec<_>>(), [
            "传送到地图标记", "穿墙移动", "向前传送 5 米", "向后传送 5 米", "向上传送 5 米",
            "保存当前位置", "前往已保存位置",
        ]);
        state.v3.bindings = Bindings::decode("waypoint=F12\nforward=Ctrl+1\nback=Ctrl+2\nup=Ctrl+3\n");
        for (i, id, chord) in [(0,"waypoint","F12"), (2,"forward","Ctrl+1"), (3,"back","Ctrl+2"), (4,"up","Ctrl+3")] {
            assert!(frame.rows[i].enabled);
            let (_, entry) = row_at(Screen::Teleport, i, &list(&state));
            assert!(matches!(entry, Entry::Action(Action::Waypoint | Action::ShortTeleport(_))));
            assert_eq!(shortcuts::id(&state, entry).as_deref(), Some(id));
            assert_eq!(shortcuts::resolve(&state, id), Some(entry));
            assert_eq!(state.v3.bindings.index(id).and_then(|slot| state.v3.bindings.get(slot)).unwrap().to_string(), chord);
        }
        state.stack[0].1 = 3;
        send_key(&mut state, Command::Bind);
        let frame = catalog_snap(&state, "vehicle-travel-bind");
        let editor = frame.editor.unwrap();
        assert_eq!(editor.title, "设置快捷键 · 向后传送 5 米");
        assert_eq!(editor.previous, "当前绑定 · Ctrl+2");
    }

    #[test]
    fn vehicle_travel_v1_readiness_is_per_action_and_pending_is_shared() {
        let mut state = ui_state(4);
        state.v3.gameplay.enable_test_travel(ActionResult::TravelPassenger, ActionResult::TravelPassenger);
        let frame = catalog_snap(&state, "vehicle-travel-passenger");
        for i in [0, 2, 3, 4] {
            assert!(!frame.rows[i].enabled);
            assert_eq!(frame.rows[i].value, "请先驾驶或下车");
        }
        state.v3.gameplay.enable_test_travel(ActionResult::DriveNoMarker, ActionResult::Applied);
        let frame = render(&state).unwrap();
        assert!(!frame.rows[0].enabled);
        assert_eq!(frame.rows[0].value, "地图无标记");
        assert!(frame.rows[3].enabled);

        state.v3.gameplay.enable_test_travel(ActionResult::Applied, ActionResult::Applied);
        state.v3.travel_pending = Some(Action::Waypoint);
        let frame = catalog_snap(&state, "vehicle-travel-pending");
        for i in [0, 2, 3, 4] {
            assert!(!frame.rows[i].enabled);
            assert_eq!(frame.rows[i].value, "正在加载目标地面");
        }
        assert_eq!(frame.detail, "正在加载目标地面");
    }

    #[test]
    fn physique_presets_set_opposed_channels_and_restore_the_captured_body() {
        unsafe extern "C" {
            fn mandy_v24_physique_test() -> i32;
        }
        // SAFETY: 原生回归仅操作合成的体型控制值。
        assert_eq!(unsafe { mandy_v24_physique_test() }, 0);
    }

    #[test]
    fn world_keeps_all_time_controls_and_their_existing_shortcuts() {
        let mut state = ui_state(6);
        state.stack[0].1 = 3;
        let frame = catalog_snap(&state, "world-time-restored");
        assert_eq!(frame.rows.iter().map(|row| row.name.as_str()).collect::<Vec<_>>(), [
            "车流密度", "人流密度", "天气", "时间快进一小时", "时间倒退一小时", "设为正午", "设为午夜", "呼叫警援",
        ]);
        for (i, (choice, key)) in [
            (Choice::HourBy(1), "hour_plus"),
            (Choice::HourBy(-1), "hour_minus"),
            (Choice::HourAt(12), "noon"),
            (Choice::HourAt(0), "midnight"),
        ].into_iter().enumerate() {
            let index = i + 3;
            assert_eq!(click(&mut state, Target::Row(index)), Some(choice));
            assert_eq!(shortcuts::id(&state, Entry::Existing(choice)).as_deref(), Some(key));
            assert_eq!(click(&mut state, Target::Configure(index)), None);
            assert_eq!(state.v3.bindings.id(state.v3.binding.unwrap().index), key);
            close_binding(&mut state.v3);
        }
    }

    #[test]
    fn v24_police_action_uses_world_row_and_persistent_binding() {
        let mut state = ui_state(6);
        state.v3.police_status = police::Status::Ready;
        let last = row_count(Screen::World, &list(&state)) - 1;
        state.stack[0].1 = last;
        let frame = catalog_snap(&state, "police-ready");
        let row = frame.rows.last().unwrap();
        assert_eq!(row.name, "呼叫警援");
        assert!(row.enabled);
        assert!(frame.detail.contains("正在攻击你的 NPC"));
        assert_eq!(click(&mut state, Target::Configure(last)), None);
        assert_eq!(state.v3.bindings.id(state.v3.binding.unwrap().index), "police_support");
        close_binding(&mut state.v3);
        state.v3.bindings = Bindings::decode("police_support=Alt+P\n");
        let binding = state.v3.bindings.index("police_support").unwrap();
        assert_eq!(state.v3.bindings.get(binding).unwrap().to_string(), "Alt+P");
        state.v3.police_status = police::Status::EnRoute;
        let frame = catalog_snap(&state, "police-enroute");
        let row = frame.rows.last().unwrap();
        assert_eq!(row.value, "申请增援");
        assert!(row.enabled);

        state.v3.police_crews = police::CrewProgress::decode(u32::from_le_bytes([3, 0, 0, 0]), false);
        let frame = catalog_snap(&state, "police-v261-enroute");
        assert_eq!(frame.rows.last().unwrap().value, "申请增援");
        assert!(frame.rows.last().unwrap().enabled);
        state.v3.police_status = police::Status::Arrived;
        state.v3.police_crews = police::CrewProgress::decode(u32::from_le_bytes([2, 2, 8, 6]), true);
        let frame = catalog_snap(&state, "police-v261-engaged");
        assert_eq!(frame.rows.last().unwrap().value, "申请增援");
        assert!(frame.rows.last().unwrap().enabled);
    }

    #[test]
    fn v25_both_actions_share_the_player_page_and_save_separate_bindings() {
        use task_actions::{Op, Phase, View};
        let mut state = ui_state(0);
        let first = PLAYER_V3.len() + PLAYER_SETTINGS.len();
        let prepared = [(Op::Explosion, "explode_player", "原地爆炸"), (Op::Skip, "skip_checkpoint", "跳过检查点")];
        state.v3.task_actions = View::demo(Phase::Ready, Phase::Waiting);
        state.stack[0].1 = first + 1;
        for (offset, (op, key, title)) in prepared.into_iter().enumerate() {
            let index = first + offset;
            let entry = row_at(Screen::Player, index, &list(&state)).1;
            assert_eq!(entry, Entry::PlayerAction(op));
            assert_eq!(shortcuts::id(&state, entry).as_deref(), Some(key));
            assert_eq!(shortcuts::resolve(&state, key), Some(entry));
            assert_eq!(render_entry(&state, String::new(), entry).0.name, title);
            assert_eq!(click(&mut state, Target::Configure(index)), None);
            assert_eq!(state.v3.bindings.id(state.v3.binding.unwrap().index), key);
            close_binding(&mut state.v3);
        }
        let path = std::env::temp_dir().join(format!("mandy-v25-bindings-{}.txt", std::process::id()));
        let assigned = Bindings::decode("explode_player=Ctrl+9\nskip_checkpoint=Ctrl+8\n");
        state.v3.bindings = Bindings::decode("");
        for key in ["explode_player", "skip_checkpoint"] {
            let i = state.v3.bindings.register(key);
            let chord = assigned.get(assigned.index(key).unwrap()).unwrap();
            state.v3.bindings.save(&path, i, Some(chord)).unwrap();
        }
        let round_trip = Bindings::decode(&std::fs::read_to_string(&path).unwrap());
        std::fs::remove_file(path).unwrap();
        for (key, chord) in [("explode_player", "Ctrl+9"), ("skip_checkpoint", "Ctrl+8")] {
            let i = round_trip.index(key).unwrap();
            assert_eq!(round_trip.get(i).unwrap().to_string(), chord);
        }
        let frame = render(&state).unwrap();
        assert!(frame.rows.iter().any(|row| row.name == "原地爆炸" && row.enabled));
        assert!(frame.rows.iter().any(|row| row.name == "跳过检查点" && !row.enabled));
        assert!((0..row_count(Screen::World, &list(&state))).all(|index|
            !matches!(row_at(Screen::World, index, &list(&state)).1, Entry::PlayerAction(_))));

        for (file, phase) in [("v261-checkpoint-blocked.bmp", Phase::NoSkip), ("v261-checkpoint-ready.bmp", Phase::Ready)] {
            state.v3.task_actions = View::demo(Phase::Ready, phase);
            state.stack[0].1 = first + 1;
            let frame = render(&state).unwrap();
            assert!(frame.rows.iter().any(|row| row.name == "跳过检查点" && row.enabled == (phase == Phase::Ready)));
            assert!(frame.detail.contains("South Leonida Real Estate"));
            let output = std::env::var_os("MANDYMENU_V25_SHOTS").map(|directory| std::path::PathBuf::from(directory).join(file));
            crate::tests::draw_test_frame(&frame, output.as_deref().map(|path| path.as_os_str()), false);
        }
    }

    #[test]
    fn v24_catalog_keeps_visual_fields_in_place_when_values_are_missing() {
        let mut state = ui_state(2);
        activate(&mut state, 0, Entry::Open(ExtraPage::VehicleCatalog));
        let illustrated = render(&state).unwrap().catalog.unwrap().facts;
        click(&mut state, Target::Row(5));
        let sparse = render(&state).unwrap().catalog.unwrap().facts;
        let names = |facts: Vec<(String, String)>| facts.into_iter().map(|(name, _)| name).collect::<Vec<_>>();
        assert_eq!(names(sparse.clone()), names(illustrated));
        assert_eq!(sparse.len(), 12);
        assert!(sparse.iter().any(|(label, value)| label == "单机现金目录价" && value == "暂无信息"));

        let mut state = ui_state(3);
        state.items = vec![(0x08171D92, "Klose K17".into()), (1, "武器待核对".into()), (2, "物品待核对".into())];
        state.item_classifications = ["08171D92|单件武器|手枪与左轮", "00000001|单件武器|其他武器"].into_iter()
            .map(|row| parse_item_classification(row).unwrap()).collect();
        activate(&mut state, 0, Entry::Open(ExtraPage::NamedWeapons));
        let known = render(&state).unwrap().catalog.unwrap().facts;
        click(&mut state, Target::Row(1));
        let missing = render(&state).unwrap().catalog.unwrap().facts;
        assert_eq!(names(known), names(missing.clone()));
        assert_eq!(missing.len(), 9);
        assert!(missing.iter().any(|(label, value)| label == "弹匣容量" && value == "暂无信息"));
        click(&mut state, Target::CatalogKind(false));
        let other = render(&state).unwrap().catalog.unwrap().facts;
        assert_eq!(other.len(), 4);
        assert!(other.iter().all(|(_, value)| value == "暂无信息"));
    }

    #[test]
    fn v23_catalog_filters_and_binds_without_running_until_confirmed() {
        let mut st = ui_state(2);
        assert!(activate(&mut st, 0, Entry::Open(ExtraPage::VehicleCatalog)).is_none());
        let vehicle = catalog_snap(&st, "vehicles-list");
        assert_eq!(vehicle.rows.len(), 8);
        assert_eq!(vehicle.total, 327);
        assert!(vehicle.catalog.unwrap().facts.iter().any(|(name, value)| name == "默认车身耐久" && value == "1000"));
        assert!(click(&mut st, Target::CatalogMode(true)).is_none());
        assert_eq!(catalog_snap(&st, "vehicles-grid").rows.len(), 6);
        let revision = st.v3.revision;
        let hover = crate::overlay::Pointer { revision, target: Target::Row(1), click: false };
        assert_eq!(dispatch(&mut st, 0, None, Some(hover)), None);
        assert_eq!(gallery::selected(&st), Some(Choice::Spawn(0)));
        assert_eq!(click(&mut st, Target::Row(1)), None);
        let choice = gallery::selected(&st).unwrap();
        assert_ne!(choice, Choice::Spawn(0));
        assert_eq!(gallery_confirm(&mut st, true, false), None);
        assert_eq!(gallery_confirm(&mut st, true, true), Some(choice));

        assert_eq!(click(&mut st, Target::CatalogGroup), None);
        assert_eq!(catalog_snap(&st, "classes").picker.as_ref().unwrap().1.len(), 16);
        gallery::modal_input(&mut st.v3, std::iter::empty(), None, Some(Target::Option(1)));
        assert_eq!(render(&st).unwrap().catalog.unwrap().group.as_deref(), Some("超级跑车"));

        assert_eq!(click(&mut st, Target::CatalogQuery), None);
        let mut edges = Edges::default();
        for key in b"EMERUS" {
            edges.poll(|_| false).for_each(drop);
            gallery::modal_input(&mut st.v3, edges.poll(|vk| vk == i32::from(*key)), None, None);
        }
        let filtered = render(&st).unwrap();
        assert_eq!(filtered.total, 1);
        assert!(filtered.catalog.unwrap().searching);
        assert_eq!(filtered.rows[0].value, "EMERUS");
        assert!(read_input(&mut st, 0, true, Some(Command::Confirm), std::iter::empty()).is_none());
        assert!(!render(&st).unwrap().catalog.unwrap().searching);
        assert_eq!(gallery_confirm(&mut st, false, true), Some(Choice::Spawn(0)));
        assert_eq!(click(&mut st, Target::Configure(0)), None);
        assert_eq!(st.v3.bindings.id(st.v3.binding.unwrap().index), "vehicle.EMERUS");
        close_binding(&mut st.v3);
        let encoded = st.v3.prefs.encode();
        assert!(Preferences::decode(&encoded).catalog_grid);
    }

    #[test]
    fn v23_catalog_keeps_native_give_identity_across_name_refresh() {
        let mut st = ui_state(3);
        st.items = vec![(0x08171D92, "克洛泽K17 08171D92".into()), (0x72ADED29, "羊角锤 72ADED29".into())];
        st.item_classifications = ["08171D92|单件武器|手枪与左轮", "72ADED29|工具|手持工具"].into_iter()
            .map(|row| parse_item_classification(row).unwrap()).collect();
        assert_eq!(click(&mut st, Target::Row(6)), None);
        let selected = gallery::selected(&st);
        st.v3.prefs.catalog_grid = true;
        assert_eq!(selected, Some(Choice::Give(0)));
        st.v3.weapons = catalog_weapons(&st.items, vec![(0x08171D92, 0x5875B5DC, "Klose K17".into())]);
        gallery::restore_selection(&mut st, selected);
        let weapons = catalog_snap(&st, "weapons");
        assert_eq!(weapons.rows[0].value, "08171D92");
        assert!(weapons.catalog.unwrap().facts.contains(&("弹匣容量".into(), "12".into())));
        assert_eq!(gallery_confirm(&mut st, true, true), Some(Choice::Give(0)));
        assert_eq!(click(&mut st, Target::CatalogKind(false)), None);
        let items = catalog_snap(&st, "items");
        assert_eq!(items.rows[0].name, "羊角锤");
        assert!(items.catalog.unwrap().facts.contains(&("分类".into(), "手持工具".into())));
        assert_eq!(click(&mut st, Target::Row(0)), None);
        assert_eq!(gallery_confirm(&mut st, false, true), Some(Choice::Give(1)));
    }

    #[test]
    fn v22_world_doors_and_wardrobe_use_native_controls() {
        let mut st=ui_state(6);
        st.v3.gameplay.enable_test_scene();
        click(&mut st, Target::Row(2));
        assert_eq!(st.v3.nav.view, View::Extra(ExtraPage::Weather,0));
        click(&mut st, Target::Row(0));
        assert!(st.v3.prefs.weather_hold);
        st.v3.prefs.weather_type=3;
        let f=ui_snap(&st,1080,"v22-weather-native");
        assert_eq!(crate::overlay::test_dimensions(&f),(1180,700));
        assert_eq!(f.controls[0],crate::overlay::Control::Switch(true));
        assert_eq!(f.rows[5].name,"降雨");
        assert_eq!(f.rows[5].value,"当前");
        assert_eq!(shortcuts::id(&st,Entry::Action(Action::SetWeather(3))).as_deref(),Some("weather.3"));
        click(&mut st, Target::Row(0));
        assert!(!st.v3.prefs.weather_hold && st.v3.prefs.weather_type==0);
        click(&mut st,Target::Tab(2));
        click(&mut st,Target::Row(7));
        assert!(st.v3.prefs.lock_doors);
        let f=ui_snap(&st,1080,"v22-doors-native");
        assert_eq!(f.controls[7],crate::overlay::Control::Switch(true));
        click(&mut st,Target::Tab(1));
        let rows=list(&st);
        let ward=(0..row_count(Screen::Characters,&rows))
            .find(|&i|row_at(Screen::Characters,i,&rows).1==Entry::Open(ExtraPage::Wardrobe)).unwrap();
        click(&mut st,Target::Row(ward));
        st.v3.wardrobe_ready=true;
        st.v3.clothes_gender=Some(0);
        st.v3.looks_model=PROTAGONISTS[0];
        st.v3.looks=vec![(0xA00,0xB01),(0xA00,0xB02),(0xA00,0xB03)];
        click(&mut st,Target::Row(2));
        let f=ui_snap(&st,1080,"v22-wardrobe-native");
        assert!(st.v3.prefs.lock_hat && !st.v3.prefs.lock_glasses);
        assert_eq!(f.controls[2],crate::overlay::Control::Switch(true));
        assert_eq!(f.controls[3],crate::overlay::Control::Switch(false));
        assert_eq!(f.rows[0].name,"模型自带外观");
        assert_eq!(f.rows[1].name,"服装和发型");
    }

    #[test]
    fn v22_body_preferences_and_look_shortcuts_stay_with_models() {
        let mut st=ui_state(1);
        st.v3.gameplay.enable_test_scene();
        st.v3.nav.view=View::Extra(ExtraPage::Body,0);
        st.v3.body_actor=Some(0);
        click(&mut st,Target::Row(1));
        click(&mut st,Target::Row(0));
        assert!(st.v3.prefs.body_lock);
        assert_eq!(st.v3.prefs.body_jason,1);
        assert_eq!(st.v3.prefs.body_lucia,0);
        ui_snap(&st,1080,"v22-body-native");
        st.v3.body_actor=Some(1);
        click(&mut st,Target::Row(3));
        assert_eq!(st.v3.prefs.body_jason,1);
        assert_eq!(st.v3.prefs.body_lucia,3);
        click(&mut st,Target::Row(5));
        assert!(!st.v3.prefs.body_lock);
        assert_eq!(st.v3.prefs.body_lucia,0);
        assert_eq!(st.v3.prefs.body_jason,1);
        st.v3.looks_model=PROTAGONISTS[1];
        st.v3.looks=vec![(1,2),(1,3)];
        let key=shortcuts::id(&st,Entry::Scene(scene::Op::Look(1))).unwrap();
        let wear=avatar::catalog_index(Some(1),4,0).unwrap();
        let wear_key=shortcuts::id(&st,Entry::Scene(scene::Op::Wear(wear))).unwrap();
        assert_eq!(shortcuts::resolve(&st,&wear_key),Some(Entry::Scene(scene::Op::Wear(wear))));
        st.v3.looks.swap(0,1);
        assert_eq!(shortcuts::resolve(&st,&key),Some(Entry::Scene(scene::Op::Look(0))));
        st.v3.looks_model=PROTAGONISTS[0];
        assert_eq!(shortcuts::resolve(&st,&key),None);
    }

    #[test]
    fn vehicle_labels_keep_all_327_indices_and_both_languages() {
        let mut st=ui_state(2);
        assert_eq!(st.models.len(),327);
        assert_eq!(st.v3.vehicle_groups.len(),15);
        let mut seen=std::collections::HashSet::new();
        for (index,group) in st.v3.vehicle_groups.iter().enumerate(){
            for (i,&model) in group.models.iter().enumerate(){
                assert!(seen.insert(model));
                let page=ExtraPage::VehicleGroup(index);
                let (label,entry)=extra_row(&st.v3,page,i,&st.models);
                let code=st.models[model].to_ascii_uppercase();
                assert!(label.ends_with(&format!("　·　{code}")));
                assert!(label.chars().any(|c|('一'..='鿿').contains(&c)));
                assert_eq!(entry,Entry::Existing(Choice::Spawn(model)));
                st.v3.prefs.english=true;
                assert_eq!(extra_row(&st.v3,page,i,&st.models),(code,entry));
                st.v3.prefs.english=false;
            }
        }
        assert_eq!(seen.len(),327);
        assert_eq!(VEHICLE_NAMES.len(),327);
        assert_eq!(vehicle_label("my_custom_model",false),"MY_CUSTOM_MODEL");
        assert_eq!(translate_status("SPAWNED animus"),"已生成 · 奥北安尼姆斯　·　ANIMUS");
        st.v3.nav.view=View::Extra(ExtraPage::VehicleGroup(0),0);
        for h in [720,1080,1440] {ui_snap(&st,h,&format!("zh-cars-{h}"));}
        st.v3.prefs.english=true;
        ui_snap(&st,1080,"en-cars");
    }

    #[test]
    fn v2_npc_selection_favorites_and_cancel_use_real_menu_dispatch() {
        use Command::*;
        let mut st=ui_state(1);
        st.v3.npc=npc::fixture();
        for h in [720,1080,1440] {
            let frame=ui_snap(&st,h,&format!("npc-{h}"));
            assert_eq!(frame.rows[0].name,"光标选取 NPC");
            assert_eq!(frame.rows[1].value,"NPC · 01860027");
            assert_eq!(frame.rows[2].value,"1 个模型");
            assert_eq!(frame.rows.len(),10);
        }
        click(&mut st, Target::Row(1));
        let frame=ui_snap(&st,1080,"npc-locked");
        assert!(frame.detail.contains("52100AA44F547B20") && frame.detail.contains("01860027"));
        // 空的模拟映像必须使原目标失效，不能兜底成最近的人。
        assert!(send_key(&mut st,Confirm).is_none());
        let lost=render_at(&st,1080).unwrap();
        assert!(lost.rows.iter().take(3).all(|r|!r.enabled));
        click(&mut st,Target::Row(4));
        let saved=ui_snap(&st,1080,"npc-library");
        assert_eq!(saved.rows[0].name,"后备箱 NPC 01");
        assert!(saved.rows[0].value.contains("26C09D3DBE732A9C"));
        send_key(&mut st,Right);
        let model=ui_snap(&st,1080,"npc-saved");
        assert_eq!(model.rows.len(),3);
        st.v3.prefs.switches.mandy=true;
        send_key(&mut st,Confirm);
        assert!(render_at(&st,1080).unwrap().note.contains("请先关闭 Mandy 模式"));
        st.v3.prefs.switches.mandy=false;
        assert_eq!(extra_row(&st.v3,ExtraPage::Saved(0),1,&st.models).1,Entry::Npc(npc::Op::Spawn(0,true)));
        click(&mut st,Target::Row(2));
        assert_eq!(st.v3.nav.view,View::Extra(ExtraPage::Remove(0),0));
        send_key(&mut st,Confirm);
        assert_eq!(st.v3.nav.view,View::Extra(ExtraPage::Saved(0),2));
        send_key(&mut st,Back);
        assert_eq!(st.v3.nav.view,View::Extra(ExtraPage::Favorites,0));
        st.v3.npc.aim=Some(npc::Aim::default());
        npc::aim_input(&mut st,0,Some(Back));
        assert!(st.v3.npc.aim.is_none());
        st.v3.npc.aim=Some(npc::Aim::default());
        read_input(&mut st, 0, false, None, std::iter::empty());
        assert!(st.v3.npc.aim.is_none());
    }

    #[test]
    fn v1_tab_history_and_screen_edges_are_independent() {
        use Command::*;
        let mut st = ui_state(2);
        send_key(&mut st, Last);
        send_key(&mut st, Right);
        click(&mut st, Target::CatalogGroup);
        gallery::modal_input(&mut st.v3, std::iter::empty(), None, Some(Target::Option(2)));
        send_key(&mut st, Last);
        let at = st.v3.nav.view;
        assert!(matches!(at, View::Extra(ExtraPage::VehicleCatalog, _)));
        let before = ui_snap(&st, 1080, "cars");
        assert_eq!(before.catalog.as_ref().unwrap().group.as_deref(), Some("跑车"));
        send_key(&mut st, Prev);
        assert_eq!(st.stack, [(Screen::Characters, 0)]);
        send_key(&mut st, Next);
        assert_eq!(st.v3.nav.view, at);
        let after = render(&st).unwrap();
        assert_eq!(after.rows, before.rows);
        assert_eq!(after.catalog.unwrap().group.as_deref(), Some("跑车"));
        click(&mut st, Target::Breadcrumb(1));
        assert_eq!(st.stack, [(Screen::Vehicles, 8)]);
        assert_eq!(st.v3.nav.view, View::Section);
        send_key(&mut st, Down);
        assert_eq!(st.stack[0].1, 0);
        send_key(&mut st, Back);
        assert!(!st.open);
    }

    #[test]
    fn v1_wheel_never_selects_or_runs_an_offscreen_action() {
        let mut st=ui_state(2);
        let group=st.v3.vehicle_groups.iter().position(|g|g.models.len()>10).unwrap();
        activate(&mut st, 0, Entry::Open(ExtraPage::VehicleGroup(group)));
        let total=extra_count(&st.v3,ExtraPage::VehicleGroup(group),&st.models);
        assert!(total>10);
        for _ in 0..4 {click(&mut st, Target::Scroll(true));}
        let frame = ui_snap(&st, 1080, "scrolled");
        assert!(frame.first>0 && frame.picked==0);
        send_key(&mut st, Command::Confirm);
        assert!(st.v3.binding.is_none());
        assert_eq!(render(&st).unwrap().first, 0);
        send_key(&mut st, Command::Bind);
        assert!(st.v3.binding.is_some());
        close_binding(&mut st.v3);
    }

    #[test]
    fn v21_cold_preset_needs_no_catalog_page(){
        let mut st=ui_state(0);
        st.items.clear();
        let key=shortcuts::id(&st,Entry::Action(Action::WeaponPreset(2))).unwrap();
        st.v3.bindings=Bindings::decode(&format!("{key}=Ctrl+I\n"));
        let i=st.v3.bindings.index(&key).unwrap();
        let table=[LOADOUTS[1].0,LOADOUTS[2].0];
        let mut rows=[0u32;12];
        rows[0]=table[0];rows[6]=table[1];
        let mut header=[rows.as_ptr() as usize,table.len()];
        let base=header.as_mut_ptr() as usize-GIVE_TABLE;
        st.open=false;
        assert_eq!(shortcuts::execute(&mut st,base,i),Some(Choice::Give(1)));
        std::hint::black_box((header,rows));
    }
    #[test]
    fn v21_keys_follow_live_objects_not_row_numbers() {
        let mut st=ui_state(2);
        st.v3.npc=npc::fixture();
        st.items=vec![(123,"A".into()),(234,"B".into())];
        st.outfits=vec![(1,88),(1,99)];
        for &(_,screen) in &MAIN {
            for i in 0..row_count(screen,&list(&st)){
                let (_,e)=row_at(screen,i,&list(&st));
                if matches!(e, Entry::PoliceResponse | Entry::PoliceIdentity |
                    Entry::PoliceBatch | Entry::PoliceStatus | Entry::Open(_) |
                    Entry::Existing(Choice::Language | Choice::Remember | Choice::Open(_) | Choice::Nothing)) { continue }
                let id=shortcuts::id(&st,e).unwrap_or_else(||panic!("{e:?}"));
                assert_eq!(shortcuts::resolve(&st,&id),Some(e),"{id}");
            }
        }
        for page in [ExtraPage::Cash,ExtraPage::Checking,ExtraPage::Loadouts,ExtraPage::Locked,ExtraPage::Saved(0)]{
            for i in 0..extra_count(&st.v3,page,&st.models){
                let e=extra_row(&st.v3,page,i,&st.models).1;
                if matches!(e,Entry::Open(_)){continue}
                let id=shortcuts::id(&st,e).unwrap();
                assert_eq!(shortcuts::resolve(&st,&id),Some(e));
            }
        }
        for i in 0..327{
            let e=Entry::Existing(Choice::Spawn(i));
            let id=shortcuts::id(&st,e).unwrap();
            assert_eq!(shortcuts::resolve(&st,&id),Some(e));
        }
        st.places=vec![Place{category:"地点".into(),name:"大桥".into(),at:[1.5,-300.,2222.]}];
        let spot=Entry::Existing(Choice::Go(Goal::Spot(st.places[0].at)));
        let saved=shortcuts::id(&st,spot).unwrap();
        assert_eq!(shortcuts::resolve(&st,&saved),Some(spot));
        st.places[0].at[0]=2.5;
        assert!(shortcuts::resolve(&st,&saved).is_none());
        let key=shortcuts::id(&st,Entry::Existing(Choice::Spawn(0))).unwrap();
        st.models.swap(0,1);
        assert_eq!(shortcuts::resolve(&st,&key),Some(Entry::Existing(Choice::Spawn(1))));
        st.models.clear();assert!(shortcuts::resolve(&st,&key).is_none());
        let item=shortcuts::id(&st,Entry::Existing(Choice::Give(0))).unwrap();
        let outfit=shortcuts::id(&st,Entry::Existing(Choice::MandyOutfit(0))).unwrap();
        st.items.reverse();st.outfits.reverse();
        assert_eq!(shortcuts::resolve(&st,&item),Some(Entry::Existing(Choice::Give(1))));
        assert_eq!(shortcuts::resolve(&st,&outfit),Some(Entry::Existing(Choice::MandyOutfit(1))));
        let id=shortcuts::id(&st,Entry::Npc(npc::Op::Spawn(0,false))).unwrap();
        st.v3.npc=Default::default();
        assert!(shortcuts::resolve(&st,&id).is_none());
    }

    #[test]
    fn v21_inline_dispatch_and_persistence(){
        let mut st=ui_state(2);
        st.v3.gameplay.demo_v21();
        st.stack[0].1=5;
        send_key(&mut st,Command::Right);
        assert_eq!(st.v3.settings.vehicle_power,1);
        send_key(&mut st,Command::Up);
        send_key(&mut st,Command::Up);
        send_key(&mut st,Command::Up);
        send_key(&mut st,Command::Confirm);
        let reopened=Menu::requested_settings(Preferences::decode(&st.v3.prefs.encode()));
        assert!(reopened.vehicle_complete && reopened.vehicle_god && reopened.unlimited_nitrous);
        assert_eq!(reopened.vehicle_power,1);
        for h in [720,1080,1440]{ui_snap(&st,h,&format!("v21-car-{h}"));}
        // 离屏测试使用物品页夹具，切页时不从空映像读取游戏物品表。
        st.v3.bindings=Bindings::decode("vehicle_power=Ctrl+Shift+A");
        st.stack[0].1=5;
        ui_snap(&st,1080,"v21-power");
        let mut st=ui_state(3);
        st.v3.gameplay.demo_v21();
        st.v3.prefs.switches.ammo=true;
        let items=ui_snap(&st,1080,"v21-items");
        assert_eq!(items.rows[3].name,"BuckMe 活期账户");
        assert_eq!(items.rows[4].name,"随身现金");
        click(&mut st,Target::Row(4));
        let cash=ui_snap(&st,1080,"v21-cash");
        assert_eq!(cash.total,3);
        click(&mut st,Target::Configure(cash.shortcut.unwrap().0));
        assert_eq!(st.v3.bindings.id(st.v3.binding.unwrap().index),"cash.100");
        assert!(ui_snap(&st,1080,"v21-bind").editor.unwrap().title.contains("$100"));
        close_binding(&mut st.v3);
        send_key(&mut st,Command::Back);
        click(&mut st,Target::Row(3));
        assert_eq!(ui_snap(&st,1080,"v21-bank").total,3);
        send_key(&mut st,Command::Bind);
        assert_eq!(st.v3.bindings.id(st.v3.binding.unwrap().index),"bank.1000");
        close_binding(&mut st.v3);
        click(&mut st,Target::Tab(7));
        assert_eq!(ui_snap(&st,1080,"v21-settings").total,4);
        click(&mut st,Target::Tab(1));
        st.v3.npc=npc::fixture();
        st.v3.nav.view=View::Extra(ExtraPage::Saved(0),0);
        send_key(&mut st,Command::Bind);
        assert!(ui_snap(&st,1080,"v21-favorite").editor.unwrap().title.contains("生成"));
    }

    #[test]
    fn v2_editor_is_modal_and_single_shortcuts_stay_local() {
        let mut st = ui_state(2);
        st.stack[0].1 = 4;
        let keys = st.v3.bindings.packed();
        assert_eq!(keys, [0; 8]);
        send_key(&mut st, Command::Bind);
        let menu = &mut st.v3;
        binding_input(menu, menu.bindings.get(0), None, None);
        let f = ui_snap(&st, 720, "conflict");
        assert_eq!(f.editor.unwrap().buttons[0].0, "替换并保存");
        binding_input(&mut st.v3, None, None, Some(Command::Left));
        assert_eq!(st.v3.binding.unwrap().focus, 2);
        binding_input(&mut st.v3, None, None, Some(Command::Back));
        assert!(st.v3.binding.is_none() && st.open);
        assert_eq!(st.v3.bindings.packed(), keys);
        assert_eq!(st.stack[0].1, 4);
        click(&mut st, Target::Key(4));
        assert_eq!(st.v3.binding.unwrap().index, 11);
        close_binding(&mut st.v3);
    }

    #[test]
    fn v2_capture_can_record_navigation_and_keep_modal_controls() {
        let mut st = ui_state(0);
        let keys = Bindings::decode("heal=VK1B\nwaypoint=VK26\nauto_drive=VK0D\n");
        for (slot, command) in [(0, Command::Back), (9, Command::Up), (11, Command::Confirm)] {
            edit_binding(&mut st.v3, 0);
            binding_input(&mut st.v3, None, Some(Target::BindingDraft), None);
            let captured = ui_snap(&st, 1080, "single-v2-recording").editor.unwrap();
            assert!(captured.draft_active && !captured.buttons[BINDING_SAVE].1);
            let key = keys.get(slot).unwrap();
            binding_input(&mut st.v3, Some(key), None, Some(command));
            let edit = st.v3.binding.unwrap();
            assert_eq!(edit.draft, Some(key));
            assert_eq!(edit.focus, BINDING_SAVE);
            assert!(edit.recording == KeyRecording::Idle);
            if command == Command::Up {
                assert!(ui_snap(&st, 720, "single-v2-arrow").editor.unwrap().draft_is_key);
            }
            binding_input(&mut st.v3, None, None, Some(Command::Back));
            assert!(st.v3.binding.is_none());
        }
    }

    #[test]
    fn v2_recording_requires_release_when_started_via_keyboard() {
        let mut st = ui_state(0);
        edit_binding(&mut st.v3, 0);
        st.v3.binding.as_mut().unwrap().focus = BINDING_DRAFT;
        assert_eq!(st.v3.hotkey_edges.poll(|vk| vk == 0x0d).count(), 0);
        binding_input(&mut st.v3, None, None, Some(Command::Confirm));
        assert!(st.v3.binding.unwrap().recording == KeyRecording::WaitForRelease);
        binding_input(&mut st.v3, None, None, None);
        assert!(st.v3.binding.unwrap().recording == KeyRecording::WaitForRelease);
        assert_eq!(st.v3.hotkey_edges.poll(|_| false).count(), 0);
        binding_input(&mut st.v3, None, None, None);
        assert!(st.v3.binding.unwrap().recording == KeyRecording::Recording);
        let key = st.v3.hotkey_edges.poll(|vk| vk == 0x09).next().unwrap();
        binding_input(&mut st.v3, Some(key), None, Some(Command::Tab));
        assert_eq!(st.v3.binding.unwrap().draft, Some(key));
        binding_input(&mut st.v3, None, Some(Target::BindingButton(BINDING_CANCEL)), None);
        assert!(st.v3.binding.is_none());
    }

    #[test]
    fn v2_binding_files_keep_the_v1_fallback_and_rollback() {
        let scratch = std::env::temp_dir().join(format!("mandy-bindings-v2-{}", std::process::id()));
        std::fs::create_dir(&scratch).unwrap();
        let prefs = scratch.join("menu-v3.txt");
        let old = scratch.join(hotkeys::LEGACY_FILE);
        let new = scratch.join(hotkeys::FILE);
        let legacy = "heal=F2\nwaypoint=Ctrl+J\nclear_wanted=G\n";
        std::fs::write(&old, legacy).unwrap();
        let mut bindings = read_bindings(&prefs);
        assert_eq!(bindings.get(0).unwrap().key, 0x71);
        assert_eq!(bindings.get(2), None);
        let replacement = Bindings::decode("heal=VKBA\n").get(0).unwrap();
        bindings.save(&new, 0, Some(replacement)).unwrap();
        assert_eq!(read_bindings(&prefs).get(0), Some(replacement));
        assert_eq!(std::fs::read_to_string(&old).unwrap(), legacy);
        std::fs::remove_file(new).unwrap();
        std::fs::remove_file(old).unwrap();
        std::fs::remove_dir(scratch).unwrap();
    }

    #[test]
    fn v1_directional_commands_do_not_run_actions_and_waiting_is_explicit() {
        use Command::*;
        let mut st = ui_state(2);
        st.stack[0].1 = 4;
        for cmd in [Left, Right] {
            assert_eq!(send_key(&mut st, cmd), None);
        }
        assert!(st.v3.notice.is_none());
        let f = ui_snap(&st, 720, "driving-720");
        assert_eq!(f.rows.len(), 9);
        assert_eq!(f.controls[4], crate::overlay::Control::Stop);
        assert_eq!(f.shortcut, Some((4, Some("F3".into()))));
        st.stack[0].1 = 2;
        send_key(&mut st, Right);
        send_key(&mut st, Right);
        assert!(st.v3.settings.vehicle_complete && st.v3.settings.vehicle_god);
        send_key(&mut st, Up);
        let f = ui_snap(&st, 1080, "pending");
        assert_eq!(f.persistence, "记住开关");
        assert_eq!(f.controls[1], crate::overlay::Control::Switch(true));
        assert!(f.rows[1].value.contains("等待"));
        st.v3.settings.vehicle_god = false;
        st.v3.prefs.vehicle_god = false;
        st.v3.settings.vehicle_complete = false;
        st.stack[0].1 = 3;
        let f = render(&st).unwrap();
        assert_eq!(f.persistence, "记住开关");
    }

    #[test]
    fn police_page_keeps_the_world_binding_and_shows_interrupted_readback() {
        let mut st = ui_state(6);
        st.v3.prefs.english = false;
        st.v3.bindings = Bindings::decode("police_support=F11");
        send_key(&mut st, Command::Next);
        assert_eq!(st.v3.nav.category, Some(POLICE_TAB));
        let police = Screen::Police;
        let lists = list(&st);
        let support = row_at(police, 2, &lists).1;
        let world = row_at(Screen::World, row_count(Screen::World, &lists) - 1, &lists).1;
        assert_eq!(support, world);
        assert_eq!(shortcuts::id(&st, support).as_deref(), Some("police_support"));
        st.v3.police_status = police::Status::Arrived;
        let phase = crate::overlay::PoliceHudPhase::Engaging;
        st.v3.police_hud = Some(crate::overlay::PoliceHud {
            live: true, phase, dispatched: 4, arrived: 4, fighting: 3, patrol: 4, tier: 2, ..Default::default()
        });
        st.stack[0].1 = 2;
        let frame = ui_snap(&st, 1080, "police-engaging");
        assert_eq!(frame.rows[6].value, "接战中");
        assert_eq!(frame.shortcut, Some((2, Some("F11".into()))));
        assert_eq!(frame.controls[6], crate::overlay::Control::Info);
        st.v3.police_hud = Some(crate::overlay::PoliceHud {
            phase: crate::overlay::PoliceHudPhase::Stale, dispatched: 4, patrol: 4, tier: 2, ..Default::default()
        });
        let frame = ui_snap(&st, 1080, "police-readback-interrupted");
        assert_eq!(frame.rows[6].value, "警情进行中");
        assert!(frame.rows[3].enabled);
        send_key(&mut st, Command::Next);
        assert_eq!(st.v3.nav.category, Some(7));
        click(&mut st, Target::Tab(POLICE_TAB));
        assert_eq!(st.v3.nav.category, Some(POLICE_TAB));
        assert_eq!(st.stack[0].1, 2);
    }

    #[test]
    fn dismissal_opens_confirmation_with_cancel_focused() {
        let mut st = ui_state(POLICE_TAB);
        st.v3.prefs.english = false;
        st.stack[0].1 = 4;
        send_key(&mut st, Command::Confirm);
        assert!(st.v3.picker.is_none());
        st.v3.police_status = police::Status::Arrived;
        st.v3.police_hud = Some(crate::overlay::PoliceHud {
            live: true, dispatched: 2, arrived: 2, ..Default::default()
        });
        send_key(&mut st, Command::Confirm);
        let frame = render(&st).unwrap();
        let (selected, labels) = frame.picker.unwrap();
        assert_eq!(selected, 0);
        assert_eq!(labels[1], "确认遣散");
        handle_picker(&mut st, 0, Some(Command::Confirm), None);
        assert!(st.v3.picker.is_none() && !st.v3.police_dismissing);
    }

    #[test]
    fn open_menu_accepts_the_existing_police_shortcut() {
        let mut st = ui_state(POLICE_TAB);
        st.v3.bindings = Bindings::decode("police_support=F10");
        let slot = st.v3.bindings.index("police_support").unwrap();
        let code = st.v3.bindings.get(slot).unwrap();
        assert_eq!(st.v3.police_status, police::Status::Checking);
        read_input(&mut st, 0, true, None, std::iter::once(code));
        assert_eq!(st.v3.police_status, police::Status::Unsupported);
        assert!(st.open);
    }

    #[test]
    fn v1_picker_cancel_empty_places_and_all_tabs() {
        for i in 0..MAIN.len() {
            let mut st = ui_state(i);
            if i == 2 {
                st.stack[0].1 = 4;
            }
            let f = ui_snap(&st, 1080, &format!("tab-{i}"));
            assert_eq!(f.tab, Some(i));
            assert_eq!(f.controls.len(), f.rows.len());
            assert_eq!(f.rows.is_empty(), matches!(i, 5 | 8));
        }
        let mut st = ui_state(5);
        send_key(&mut st, Command::Confirm);
        assert_eq!(st.v3.nav.category, Some(4));
        assert_eq!(click(&mut st, Target::Row(TELEPORT_ROWS.len() - 1)), None);
        assert!(st.v3.notice.is_some());
        click(&mut st, Target::Tab(7));
        assert_eq!(render(&st).unwrap().total,4);
        send_key(&mut st, Command::Confirm);
        handle_picker(&mut st, 0, Some(Command::Down), None);
        let f = ui_snap(&st, 1080, "picker");
        assert_eq!(f.picker.unwrap().0, 1);
        handle_picker(&mut st, 0, Some(Command::Back), None);
        assert!(!st.v3.prefs.english && st.v3.picker.is_none());
        st.v3.prefs.english = true;
        ui_snap(&st, 720, "english");
    }

    #[test]
    fn loadout_rows_dispatch_only_the_selected_title_collection() {
        let mut state = test_state(Screen::Items, Vec::new());
        for (index, item_index) in [2, 3, 0, 1].into_iter().enumerate() {
            let (label, entry) = extra_row(&state.v3, ExtraPage::Loadouts, index, &[]);
            assert!(render_entry(&state, label, entry).0.enabled);
            assert_eq!(activate(&mut state, 0, entry), Some(Choice::Give(item_index)));
            assert!(state.v3.notice.is_none());
        }

        let (label, entry) = extra_row(&state.v3, ExtraPage::Loadouts, 3, &[]);
        state.items.remove(1);
        assert!(!render_entry(&state, label, entry).0.enabled);
        assert_eq!(activate(&mut state, 0, entry), None);
        assert!(state.v3.notice.is_some());
    }
}
