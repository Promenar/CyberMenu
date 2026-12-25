//! PoliceMenu 通过 Darner 已匹配的脚本线程执行迁移的功能。
use super::*;
use std::collections::{HashMap, VecDeque};
use std::sync::LazyLock;

#[path = "trainer_v21.rs"]
mod v21;

const VERSION: u32 = 0;
const SUPPORTED: u32 = 1;
const SET_SWITCH: u32 = 2;
const RUN: u32 = 3;
const POLL: u32 = 4;
const WEATHER: u32 = 6;
const AIM_DELTA: u32 = 10;
const FOCUS_SYNC: u32 = 11;
const PULSE_CONTROL: u32 = 12;
const TIMESCALE: u32 = 13;
const UNAVAILABLE: i64 = -5;

type Call = unsafe extern "system" fn(u32, u64, u64) -> i64;

static API: LazyLock<Option<Call>> = LazyLock::new(|| {
    #[cfg(windows)]
    {
        // SAFETY: Classic 位于主模块，Native 位于 darner_native.dll；解析失败时继续使用旧菜单。
        let raw = unsafe { crate::start::resolve_darner_export(c"DarnerPoliceTrainerV1")? };
        // SAFETY: V1 的宿主导出固定为这三个整数参数和 i64 返回值。
        let api = unsafe { std::mem::transmute::<unsafe extern "system" fn() -> isize, Call>(raw) };
        // SAFETY: 不传地址或引用。调用者仅在宿主确认协议后使用其它操作。
        (unsafe { api(VERSION, 0, 0) } == 1).then_some(api)
    }
    #[cfg(not(windows))]
    None
});

#[cfg(test)]
thread_local! {
    static TEST_LINK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static TEST_V21_LINK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static TEST_PARAM_GET: std::cell::Cell<i64> = const { std::cell::Cell::new(-2) };
    static TEST_CALLS: std::cell::RefCell<Vec<(u32, u64, u64)>> = const { std::cell::RefCell::new(Vec::new()) };
    static TEST_POLL_RESULT: std::cell::Cell<i64> = const { std::cell::Cell::new(2) };
}

#[cfg(test)]
pub(super) fn with_test_link<T>(run: impl FnOnce() -> T) -> T {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            TEST_LINK.set(self.0);
        }
    }
    let _restore = Restore(TEST_LINK.replace(true));
    run()
}

#[cfg(test)]
pub(super) fn with_v21_link<T>(run: impl FnOnce() -> T) -> T {
    struct Restore(bool, i64, i64);
    impl Drop for Restore {
        fn drop(&mut self) {
            TEST_V21_LINK.set(self.0);
            TEST_POLL_RESULT.set(self.1);
            TEST_PARAM_GET.set(self.2);
            TEST_CALLS.with_borrow_mut(Vec::clear);
        }
    }
    with_test_link(|| {
        let _restore = Restore(
            TEST_V21_LINK.replace(true),
            TEST_POLL_RESULT.replace(2),
            TEST_PARAM_GET.replace(-2),
        );
        TEST_CALLS.with_borrow_mut(Vec::clear);
        run()
    })
}

fn command(op: u32, key: u64, arg: u64) -> i64 {
    #[cfg(test)]
    if TEST_LINK.get() {
        if TEST_V21_LINK.get() {
            TEST_CALLS.with_borrow_mut(|calls| calls.push((op, key, arg)));
        }
        return match op {
            POLL => TEST_POLL_RESULT.get(),
            7 => i64::from(TEST_V21_LINK.get()),
            9 => TEST_PARAM_GET.get(),
            _ => 1,
        };
    }
    API.map_or(UNAVAILABLE, |api| {
        // SAFETY: 版本探测成功。公开 ABI 只接收整数，宿主验证命令和动作。
        unsafe { api(op, key, arg) }
    })
}

pub(super) fn enabled() -> bool {
    #[cfg(test)]
    if TEST_LINK.get() {
        return true;
    }
    API.is_some()
}

/// v3.5 智能自瞄：向 Darner 240Hz 直通视角钩子提交单帧弧度增量 `(dh, dp)`。
pub(crate) fn send_smart_aim_delta(dh: f32, dp: f32) -> bool {
    if !dh.is_finite() || !dp.is_finite() {
        return false;
    }
    let key = u64::from(dh.to_bits()) | (u64::from(dp.to_bits()) << 32);
    command(AIM_DELTA, key, 0) > 0
}

/// 义眼扫描：实时无锁回读游戏原生专注状态（`Some(true/false)`，尚未就绪返回 `None`）。
pub(crate) fn focus_active_state() -> Option<bool> {
    match command(FOCUS_SYNC, 0, 2) {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

/// 义眼扫描：通知 Darner 将游戏原生专注同步至 `want_on`（开启前自动补满专注槽，状态已一致时不重复切换）。
pub(crate) fn request_focus_sync(want_on: bool) -> bool {
    command(FOCUS_SYNC, 0, u64::from(want_on)) > 0
}

/// v3.5 空手接白刃：向游戏脚本线程投递单帧控件上升沿脉冲（如 `INPUT_MELEE_COUNTER`）。
pub(crate) fn pulse_game_control(control_hash: u32, pad_bits: u32, frames: u8) -> bool {
    let arg = u64::from(pad_bits) | (u64::from(frames.clamp(1, 4)) << 32);
    command(PULSE_CONTROL, u64::from(control_hash), arg) > 0
}

/// v3.5 反射神经可选微慢放闪避窗（仅在近战闪避窗激活时临时下调，绝不与原生专注叠加）。
pub(crate) fn set_timescale(scale: Option<f32>) -> bool {
    match scale {
        Some(s) if s.is_finite() => {
            let clamped = s.clamp(0.15, 1.0);
            command(TIMESCALE, u64::from(clamped.to_bits()), 1) > 0
        }
        _ => command(TIMESCALE, 0, 0) > 0,
    }
}

const fn action_key(name: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let bytes = name.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        hash = (hash ^ bytes[index] as u64).wrapping_mul(0x0100_0000_01b3);
        index += 1;
    }
    hash
}

fn supports(key: &str) -> bool {
    command(SUPPORTED, action_key(key), 0) == 1
}

struct Definition {
    group: &'static str,
    key: &'static str,
    toggle: bool,
    name: (&'static str, &'static str),
    description: (&'static str, &'static str),
}

static DEFS: LazyLock<Vec<Definition>> = LazyLock::new(|| {
    include_str!("../data/trainer-police-v1.tsv")
        .lines()
        .map(|line| {
            let mut parts = line.split('\t');
            let [group, key, mode, zh, en, zh_help, en_help] =
                std::array::from_fn(|_| parts.next().expect("动作定义字段完整"));
            assert!(parts.next().is_none() && matches!(mode, "t" | "a"));
            Definition {
                group,
                key,
                toggle: mode == "t",
                name: (zh, en),
                description: (zh_help, en_help),
            }
        })
        .collect()
});

fn definition(key: &str) -> Option<&'static Definition> {
    DEFS.iter().find(|entry| entry.key == key)
}

pub(super) fn entry_id(key: &str) -> Option<Entry> {
    definition(key)
        .map(|def| Entry::Trainer(def.key))
        .or_else(|| v21::entry_id(key))
}

pub(super) fn entry_name(key: &str) -> Option<(&'static str, &'static str)> {
    definition(key)
        .map(|def| def.name)
        .or_else(|| v21::entry_name(key))
}

pub(super) fn group(group: &str) -> impl Iterator<Item = Entry> + '_ {
    DEFS.iter()
        .filter(move |def| enabled() && def.group == group)
        .map(|def| Entry::Trainer(def.key))
}

fn group_for(screen: Screen) -> &'static str {
    match screen {
        Screen::Player => "player",
        Screen::Characters => "characters",
        Screen::Vehicles => "vehicles",
        Screen::Items => "items",
        Screen::Teleport => "teleport",
        Screen::World => "world",
        Screen::Police => "police",
        _ => "",
    }
}

pub(super) fn for_screen(screen: Screen) -> impl Iterator<Item = Entry> {
    group(group_for(screen))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Switch {
    God,
    Wanted,
    Ragdoll,
    Stamina,
    Focus,
    Noclip,
    Nitrous,
    Extra(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DamageMode {
    Normal,
    Triple,
    OneHit,
}

impl DamageMode {
    pub(super) const ALL: [Self; 3] = [Self::Normal, Self::Triple, Self::OneHit];
    const TRIPLE_KEY: &'static str = "more_damage";
    const ONE_HIT_KEY: &'static str = "one_hit_kill";

    pub(super) fn current(menu: &Menu) -> Self {
        if menu.trainer.extra(Self::ONE_HIT_KEY) {
            Self::OneHit
        } else if menu.trainer.extra(Self::TRIPLE_KEY) {
            Self::Triple
        } else {
            Self::Normal
        }
    }

    pub(super) fn label(self, menu: &Menu) -> String {
        let (zh, en) = match self {
            Self::Normal => ("原始", "Normal"),
            Self::Triple => ("三倍伤害", "Triple damage"),
            Self::OneHit => ("一击重伤", "One-hit kill"),
        };
        menu.tr(zh, en).into()
    }

    pub(super) fn available(self) -> bool {
        self.key().is_none_or(supports)
    }

    fn key(self) -> Option<&'static str> {
        match self {
            Self::Normal => None,
            Self::Triple => Some(Self::TRIPLE_KEY),
            Self::OneHit => Some(Self::ONE_HIT_KEY),
        }
    }

    pub(super) fn select(self, menu: &mut Menu) {
        let extras = &mut menu.trainer.extras;
        extras.insert(Self::TRIPLE_KEY, self == Self::Triple);
        extras.insert(Self::ONE_HIT_KEY, self == Self::OneHit);
    }
}

impl Switch {
    // 零通缉沿用当前角色的原生保护，避免宿主改写 NPC 警情共用的全局上限。
    const HOST_SWITCHES: [Self; 6] = [
        Self::God,
        Self::Ragdoll,
        Self::Stamina,
        Self::Focus,
        Self::Noclip,
        Self::Nitrous,
    ];

    fn key(self) -> &'static str {
        match self {
            Self::God => "invincible",
            Self::Wanted => "never_wanted",
            Self::Ragdoll => "no_ragdoll",
            Self::Stamina => "infinite_stamina",
            Self::Focus => "infinite_focus",
            Self::Noclip => "noclip",
            Self::Nitrous => "unlimited_nitrous",
            Self::Extra(key) => key,
        }
    }

    fn value(self, menu: &Menu) -> bool {
        match self {
            Self::God => menu.prefs.switches.god,
            Self::Wanted => menu.prefs.switches.wanted,
            Self::Ragdoll => menu.settings.no_ragdoll,
            Self::Stamina => menu.settings.unlimited_stamina,
            Self::Focus => menu.settings.unlimited_focus,
            Self::Noclip => menu.settings.noclip,
            Self::Nitrous => menu.settings.unlimited_nitrous,
            Self::Extra(key) => menu.trainer.extra(key),
        }
    }

    fn set(self, menu: &mut Menu, value: bool) {
        match self {
            Self::God => menu.prefs.switches.god = value,
            Self::Wanted => menu.prefs.switches.wanted = value,
            Self::Ragdoll => menu.settings.no_ragdoll = value,
            Self::Stamina => menu.settings.unlimited_stamina = value,
            Self::Focus => menu.settings.unlimited_focus = value,
            Self::Noclip => menu.settings.noclip = value,
            Self::Nitrous => menu.settings.unlimited_nitrous = value,
            Self::Extra(DamageMode::TRIPLE_KEY) => {
                if value {
                    DamageMode::Triple
                } else {
                    DamageMode::Normal
                }
                .select(menu);
            }
            Self::Extra(DamageMode::ONE_HIT_KEY) => {
                if value {
                    DamageMode::OneHit
                } else {
                    DamageMode::Normal
                }
                .select(menu);
            }
            Self::Extra(key) => {
                menu.trainer.extras.insert(key, value);
            }
        };
    }

    fn details(self) -> ((&'static str, &'static str), (&'static str, &'static str)) {
        match self {
            Self::God => (
                ("无敌模式", "God mode"),
                (
                    "由 Trainer 保护当前角色。切换角色后保护跟随新角色。",
                    "Trainer protection follows the controlled character.",
                ),
            ),
            Self::Wanted => (
                ("锁定零通缉", "Never wanted"),
                (
                    "通过 Trainer 保持零通缉。关闭后恢复原版通缉规则。",
                    "Hold zero wanted level until disabled.",
                ),
            ),
            Self::Ragdoll => (Setting::NoRagdoll.name(), Setting::NoRagdoll.detail()),
            Self::Stamina => (
                Setting::UnlimitedStamina.name(),
                (
                    "通过 Trainer 保持当前角色的耐力。",
                    "Keep stamina using Trainer.",
                ),
            ),
            Self::Focus => (
                Setting::UnlimitedFocus.name(),
                Setting::UnlimitedFocus.detail(),
            ),
            Self::Noclip => (
                Setting::Noclip.name(),
                (
                    "通过 Trainer 步行或带车穿墙。关闭后恢复碰撞。",
                    "Fly through obstacles on foot or with your vehicle.",
                ),
            ),
            Self::Nitrous => (
                Setting::UnlimitedNitrous.name(),
                (
                    "当前驾驶的车辆可装上氮气并持续补满。关闭后恢复正常消耗。",
                    "Installs nitrous on the vehicle you drive and keeps it full. Normal consumption resumes when disabled.",
                ),
            ),
            Self::Extra(key) => {
                let def = definition(key).expect("已登记的动作");
                (def.name, def.description)
            }
        }
    }

    fn available(self) -> bool {
        supports(self.key())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    Toggle(Switch),
    Action(&'static str),
    PresetWeather(u8),
    HoldWeather,
    StoryWeather,
}

fn route(entry: Entry) -> Option<Route> {
    use Route::*;
    Some(match entry {
        Entry::Trainer(key) if definition(key)?.toggle => Toggle(Switch::Extra(key)),
        Entry::Trainer(key) => Action(definition(key)?.key),
        Entry::Existing(Choice::God(_)) => Toggle(Switch::God),
        Entry::Existing(Choice::NeverWanted) => Toggle(Switch::Wanted),
        Entry::Setting(Setting::NoRagdoll) => Toggle(Switch::Ragdoll),
        Entry::Setting(Setting::UnlimitedStamina) => Toggle(Switch::Stamina),
        Entry::Setting(Setting::UnlimitedFocus) => Toggle(Switch::Focus),
        Entry::Setting(Setting::Noclip) => Toggle(Switch::Noclip),
        Entry::Setting(Setting::UnlimitedNitrous) => Toggle(Switch::Nitrous),
        Entry::Existing(Choice::WantedUp) => Action("wanted_up"),
        Entry::Existing(Choice::Wanted(0)) => Action("clear_wanted"),
        Entry::Existing(Choice::HourBy(1)) => Action("time_forward"),
        Entry::Existing(Choice::HourBy(-1)) => Action("time_back"),
        Entry::Existing(Choice::NextWeather) | Entry::Action(super::Action::SetWeather(6)) => {
            Action("weather_next")
        }
        Entry::Action(super::Action::SetWeather(index @ 0..=5)) => PresetWeather(index),
        Entry::Scene(scene::Op::WeatherHold) => HoldWeather,
        Entry::Existing(Choice::WeatherFix(_)) => StoryWeather,
        Entry::Action(super::Action::Waypoint) => Action("waypoint"),
        Entry::Existing(Choice::Go(Goal::Save)) => Action("save_position"),
        Entry::Existing(Choice::Go(Goal::Saved)) => Action("load_position"),
        Entry::Action(super::Action::WeaponPreset(0)) => Action("give_weapons_basic"),
        Entry::Action(super::Action::WeaponPreset(2)) => Action("give_weapons_heavy"),
        _ => return None,
    })
}

fn action_details(
    key: &'static str,
) -> ((&'static str, &'static str), (&'static str, &'static str)) {
    let (name, description) = match key {
        "wanted_up" => (("增加通缉等级", "Increase wanted level"), "提高一级通缉。"),
        "clear_wanted" => (
            ("清除通缉", "Clear wanted level"),
            "清除当前通缉、犯罪记录及追捕热度。",
        ),
        "time_forward" => (
            ("时间快进一小时", "Advance one hour"),
            "用 Trainer 将世界时间向前调一小时。",
        ),
        "time_back" => (
            ("时间倒退一小时", "Go back one hour"),
            "用 Trainer 将世界时间向后调一小时。",
        ),
        "weather_next" => (
            ("切换到下一种天气", "Next weather"),
            "按 Trainer 的原版天气顺序切换。",
        ),
        "waypoint" => (
            ("传送到地图标记", "Teleport to waypoint"),
            "等待地图标记的地面加载，适用时带当前驾驶车辆。",
        ),
        "save_position" => (
            ("保存当前位置", "Save current position"),
            "保存当前位置，退出游戏后清除。",
        ),
        "load_position" => (
            ("前往已保存位置", "Go to saved position"),
            "返回 Trainer 记下的位置。",
        ),
        "give_weapons_basic" => (
            ("基础", "Basic"),
            "发放原版基础装备包，可能替换当前携带装备。",
        ),
        "give_weapons_heavy" => (
            ("重装", "Heavy"),
            "发放原版重装装备包，可能替换当前携带装备。",
        ),
        _ => {
            let def = definition(key).expect("已登记的动作");
            return (def.name, def.description);
        }
    };
    (name, (description, name.1))
}

type Text = (&'static str, &'static str);

#[derive(Clone, Copy)]
struct Weather {
    index: u8,
    hold: bool,
}

impl Weather {
    fn preset(preset: u8, hold: bool) -> Self {
        let index = MENU_WEATHER[usize::from(preset)];
        Self {
            index: if index == 0 && hold { 0xff } else { index },
            hold,
        }
    }

    fn menu_index(self) -> u8 {
        MENU_WEATHER
            .iter()
            .position(|&index| index == self.index)
            .unwrap_or(0) as u8
    }

    fn arg(self) -> u64 {
        u64::from(self.index) | (u64::from(self.hold) << 8)
    }
}

#[derive(Clone, Copy)]
enum WeatherRequest {
    Manual(Weather),
    Story,
}

impl WeatherRequest {
    fn selection(self) -> Weather {
        match self {
            Self::Manual(weather) => weather,
            Self::Story => Weather::preset(0, false),
        }
    }
}

#[derive(Clone, Copy)]
struct Pending {
    id: u64,
    name: Text,
    weather: Option<WeatherRequest>,
    movement: bool,
}

#[derive(Default)]
pub(super) struct TrainerMenu {
    v21: v21::Data,
    extras: HashMap<&'static str, bool>,
    sent: HashMap<&'static str, bool>,
    pending: VecDeque<Pending>,
    weather_restored: bool,
    weather_retry_at: Option<Instant>,
    weather_index: u8,
    pub(super) combined_vehicle: Option<bool>,
}

impl TrainerMenu {
    pub(super) fn load(text: &str, remember: bool) -> Self {
        let mut menu = Self::default();
        if remember {
            menu.v21.load(text);
            for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
                if key.trim() == "trainer_vehicle_god" {
                    menu.combined_vehicle = match value.trim() {
                        "0" => Some(false),
                        "1" => Some(true),
                        _ => None,
                    };
                }
                if key.trim() == "trainer_weather_index" {
                    menu.weather_index = value
                        .trim()
                        .parse::<u8>()
                        .ok()
                        .filter(|&n| n < WEATHER_COUNT || n == 0xff)
                        .unwrap_or(0);
                }
                if value.trim() == "1"
                    && let Some(def) = key
                        .trim()
                        .strip_prefix("trainer.")
                        .and_then(definition)
                        .filter(|def| def.toggle)
                {
                    menu.extras.insert(def.key, true);
                }
            }
            // 旧存档允许两种倍率同时打开，并以一击重伤为准。
            if menu.extra(DamageMode::ONE_HIT_KEY) {
                menu.extras.remove(DamageMode::TRIPLE_KEY);
            }
        }
        menu
    }

    pub(super) fn append_settings(&self, prefs: &mut String, remember: bool) {
        if !remember {
            return;
        }
        use std::fmt::Write;
        for def in DEFS.iter().filter(|def| def.toggle && self.extra(def.key)) {
            let _ = writeln!(prefs, "trainer.{}=1", def.key);
        }
        self.v21.append(prefs);
        let _ = writeln!(prefs, "trainer_weather_index={}", self.weather_index);
        if let Some(enabled) = self.combined_vehicle {
            let _ = writeln!(prefs, "trainer_vehicle_god={}", u8::from(enabled));
        }
    }

    pub(super) fn normalize_weather(&mut self, prefs: &mut Preferences) {
        if v21::supports_param("weather_type") {
            v21::normalize(self, prefs);
            return;
        }
        // 旧配置允许同时保存多项。恢复时沿用既有宿主的天气锁定优先级。
        if prefs.weather_hold {
            self.extras.remove("no_rain");
        }
        if prefs.weather_hold || self.extra("no_rain") {
            prefs.switches.weather = false;
        }
    }

    pub(super) fn extra(&self, key: &str) -> bool {
        self.extras.get(key).copied().unwrap_or(false)
    }

    pub(super) fn v21_nonzero(&self, key: &str) -> bool {
        self.v21.get(key) != 0
    }

    fn weather_pending(&self) -> bool {
        self.pending.iter().any(|pending| pending.weather.is_some())
    }

    fn sync(&mut self, key: &'static str, desired: bool) {
        if self.sent.get(key).copied().unwrap_or(false) == desired {
            return;
        }
        if command(SET_SWITCH, action_key(key), u64::from(desired)) == 1 {
            self.sent.insert(key, desired);
        }
    }
}

// 既有菜单的天气 ID 对应 Trainer 名字列表，保留原有快捷键身份。
const MENU_WEATHER: [u8; 6] = [0, 2, 3, 9, 12, 7];
const WEATHER_COUNT: u8 = 20;

fn cycle_weather(current: u8, previous: bool) -> Weather {
    let current = if current < WEATHER_COUNT { current } else { 0 };
    let step = if previous { WEATHER_COUNT - 1 } else { 1 };
    let index = (current + step) % WEATHER_COUNT;
    Weather {
        index,
        hold: index != 0,
    }
}

fn feedback(code: i64) -> Text {
    match code {
        0 => ("等待游戏执行", "Waiting for game update"),
        1 => ("已执行", "Completed"),
        2 => ("已提交游戏", "Submitted to the game"),
        -2 => ("等待可操作场景", "Waiting for active gameplay"),
        -3 => ("请先驾驶适用载具", "Drive an applicable vehicle first"),
        -4 => ("当前没有可用目标", "No valid target"),
        UNAVAILABLE => ("当前接口不可用", "Unavailable on this host"),
        -6 => ("正在处理上一条请求", "Previous request still in progress"),
        _ => ("游戏未确认执行结果", "Game result unconfirmed"),
    }
}

fn notice(menu: &mut Menu, label: Text, detail: Text) {
    menu.notice(
        format!("{} · {}", label.0, detail.0),
        format!("{} · {}", label.1, detail.1),
    );
}

fn submit(
    menu: &mut Menu,
    op: u32,
    key: u64,
    arg: u64,
    name: Text,
    weather: Option<WeatherRequest>,
) -> i64 {
    let response = command(op, key, arg);
    if response > 0 {
        let movement = op == RUN
            && TRAVEL_ACTIONS
                .iter()
                .any(|action| action_key(action) == key);
        menu.trainer.pending.push_back(Pending {
            id: response as u64,
            name,
            weather,
            movement,
        });
        notice(menu, name, feedback(0));
    } else {
        notice(menu, name, feedback(response));
    }
    response
}

fn submit_weather(menu: &mut Menu, request: WeatherRequest, name: Text) -> i64 {
    if menu.trainer.weather_pending() {
        notice(menu, name, feedback(-6));
        return -6;
    }
    submit(
        menu,
        WEATHER,
        0,
        request.selection().arg(),
        name,
        Some(request),
    )
}

const STORY_WEATHER_NAME: Text = ("跟随剧情季节", "Follow story season");

fn toggle_story_weather(menu: &mut Menu) {
    if menu.trainer.weather_pending() {
        notice(menu, STORY_WEATHER_NAME, feedback(-6));
        return;
    }
    let on = !menu.prefs.switches.weather;
    if on
        && (menu.prefs.weather_hold
            || menu.trainer.extra("no_rain")
            || menu.trainer.sent.contains_key("no_rain")
            || menu.trainer.weather_index != 0)
    {
        // 宿主确认释放旧天气后，才能启用另一处脚本维护的季节天气。
        submit_weather(menu, WeatherRequest::Story, STORY_WEATHER_NAME);
        return;
    }
    menu.prefs.switches.weather = on;
    menu.save();
    let value = if on {
        ("开启", "On")
    } else {
        ("关闭", "Off")
    };
    notice(menu, STORY_WEATHER_NAME, value);
}

const TRAVEL_ACTIONS: &[&str] = &[
    "waypoint",
    "objective",
    "nearest_road",
    "go_back",
    "load_position",
];

pub(super) fn travel_block(menu: &Menu) -> Option<ActionResult> {
    if !enabled() {
        return None;
    }
    if v21::frozen(menu)
        || menu.settings.noclip
        || menu.trainer.extra("fly")
        || menu.trainer.extra("free_camera")
    {
        return Some(ActionResult::WaypointNoclip);
    }
    if menu.travel_pending.is_some() || trainer_travelling(menu) {
        return Some(ActionResult::Pending);
    }
    None
}

pub(super) fn trainer_travelling(menu: &Menu) -> bool {
    menu.trainer.pending.iter().any(|pending| pending.movement)
}

pub(super) fn activate(state: &mut State, entry: Entry) -> bool {
    if enabled() && v21::activate(state, entry) {
        return true;
    }
    let Some(route) = route(entry).filter(|_| enabled()) else {
        return false;
    };
    let menu = &mut state.v3;
    match route {
        Route::Toggle(switch @ (Switch::Wanted | Switch::Extra("police_ignore"))) => {
            let on = !switch.value(menu);
            switch.set(menu, on);
            menu.save();
            menu.gameplay.audit_wanted_request(menu.prefs.switches.wanted, menu.trainer.extra("police_ignore"));
            let status = if !on { ("关闭", "Off") }
                else if menu.gameplay.available(Feature::NeverWanted) { ("等待生效", "Pending") }
                else { ("接口不可用，已保存请求", "Unavailable; request saved") };
            notice(menu, switch.details().0, status);
        }
        Route::Toggle(switch) if switch.available() => {
            let on = !switch.value(menu);
            if on
                && matches!(
                    switch,
                    Switch::Noclip | Switch::Extra("fly" | "free_camera")
                )
                && v21::frozen(menu)
            {
                notice(
                    menu,
                    switch.details().0,
                    ("请先解除定点悬停", "Release vehicle freeze first"),
                );
                return true;
            }
            if on
                && matches!(
                    switch,
                    Switch::Noclip | Switch::Extra("fly" | "free_camera")
                )
                && (menu.travel_pending.is_some() || trainer_travelling(menu))
            {
                notice(
                    menu,
                    switch.details().0,
                    (
                        "请等本次传送完成",
                        "Wait for the current teleport to finish",
                    ),
                );
                return true;
            }
            if switch == Switch::Extra("no_rain") {
                let name = switch.details().0;
                if menu.trainer.weather_pending() {
                    notice(menu, name, feedback(-6));
                    return true;
                }
                let response = command(SET_SWITCH, action_key(switch.key()), u64::from(on));
                if response != 1 {
                    notice(menu, name, feedback(response));
                    return true;
                }
                menu.trainer.sent.insert(switch.key(), on);
                if on {
                    menu.prefs.switches.weather = false;
                    menu.prefs.weather_hold = false;
                    menu.prefs.weather_type = 0;
                    menu.weather_current = 0;
                    menu.trainer.weather_index = 0;
                }
            }
            switch.set(menu, on);
            menu.save();
            let value = if on {
                ("开启", "On")
            } else {
                ("关闭", "Off")
            };
            notice(menu, switch.details().0, value);
        }
        Route::Toggle(Switch::Extra(key)) => notice(
            menu,
            definition(key).expect("已登记的动作").name,
            feedback(UNAVAILABLE),
        ),
        Route::Toggle(_) => return false,
        Route::Action(key) => {
            let label = action_details(key).0;
            if matches!(key, "wanted_up" | "max_wanted" | "clear_wanted")
                && menu.prefs.switches.wanted
            {
                notice(menu, label, ("零通缉已锁定", "Never wanted is on"));
                return true;
            }
            if TRAVEL_ACTIONS.contains(&key) {
                if let Some(result) = travel_block(menu) {
                    notice(menu, label, result_text(result, Feature::Waypoint));
                    return true;
                }
                if menu.gameplay.request_drive_stop().is_some() {
                    notice(
                        menu,
                        label,
                        (
                            "正在交还手动驾驶，请稍后重试",
                            "Returning manual control. Try again shortly.",
                        ),
                    );
                    return true;
                }
            }
            if matches!(key, "weather_prev" | "weather_next") {
                let weather = cycle_weather(menu.trainer.weather_index, key == "weather_prev");
                submit_weather(menu, WeatherRequest::Manual(weather), label);
            } else {
                if key == "dry_off" {
                    for wet_key in ["wet_all", "wet_skin", "wet_hair", "wet_clothes"] {
                        menu.trainer.extras.insert(wet_key, false);
                        menu.trainer.sync(wet_key, false);
                    }
                    menu.save();
                }
                submit(menu, RUN, action_key(key), 0, label, None);
            }
        }
        Route::PresetWeather(index) => {
            let held = menu.prefs.weather_hold && index != 0;
            submit_weather(
                menu,
                WeatherRequest::Manual(Weather::preset(index, held)),
                scene::weather_title(index),
            );
        }
        Route::HoldWeather => {
            let hold = !menu.prefs.weather_hold;
            let index = if !hold {
                0
            } else if menu.trainer.weather_index != 0 {
                menu.trainer.weather_index
            } else {
                0xff
            };
            submit_weather(
                menu,
                WeatherRequest::Manual(Weather { index, hold }),
                ("锁定当前天气", "Hold weather"),
            );
        }
        Route::StoryWeather => toggle_story_weather(menu),
    }
    true
}

pub(super) fn handles(entry: Entry) -> bool {
    enabled()
        && (v21::handles(entry)
            || match route(entry) {
                Some(Route::Toggle(switch)) => switch.available(),
                Some(Route::Action(key)) => supports(key),
                Some(Route::PresetWeather(_) | Route::HoldWeather | Route::StoryWeather) => true,
                None => false,
            })
}

pub(super) fn requested(menu: &Menu, entry: Entry) -> Option<bool> {
    if !enabled() {
        return None;
    }
    if let Some(value) = v21::requested(menu, entry) {
        return Some(value);
    }
    match route(entry)? {
        Route::Toggle(switch) if switch.available() => Some(switch.value(menu)),
        Route::HoldWeather => Some(menu.prefs.weather_hold),
        Route::StoryWeather => Some(menu.prefs.switches.weather),
        _ => None,
    }
}

pub(super) fn render(menu: &Menu, entry: Entry) -> Option<(Row, String)> {
    if enabled()
        && let Some(row) = v21::render(menu, entry)
    {
        return Some(row);
    }
    let route = route(entry).filter(|_| enabled())?;
    let (name, description, status, can_use, on) = match route {
        Route::Toggle(switch @ (Switch::Wanted | Switch::Extra("police_ignore"))) => {
            let on = switch.value(menu);
            let (name, detail) = switch.details();
            let native = menu.gameplay.setting_status(Feature::NeverWanted);
            let status = if !on { ("关闭", "Off") }
                else if !menu.gameplay.available(Feature::NeverWanted) { ("接口不可用", "Unavailable") }
                else if native == ActionResult::Applied && (switch != Switch::Wanted || menu.applied.wanted) { ("开启", "On") }
                else if native == ActionResult::Unconfirmed { ("结果待确认", "Unconfirmed") }
                else { ("等待生效", "Pending") };
            (name, detail, status, true, on)
        }
        Route::Toggle(switch) if switch.available() => {
            let on = switch.value(menu);
            let (name, detail) = switch.details();
            (
                name,
                detail,
                if on {
                    ("开启", "On")
                } else {
                    ("关闭", "Off")
                },
                true,
                on,
            )
        }
        Route::Toggle(Switch::Extra(key)) => {
            let def = definition(key)?;
            (
                def.name,
                def.description,
                feedback(UNAVAILABLE),
                false,
                false,
            )
        }
        Route::Toggle(_) => return None,
        Route::Action(key) => {
            let (name, detail) = action_details(key);
            let can_use = supports(key);
            let wanted = matches!(key, "wanted_up" | "max_wanted" | "clear_wanted")
                && menu.prefs.switches.wanted;
            let status = if !can_use {
                feedback(UNAVAILABLE)
            } else if wanted {
                ("零通缉已锁定", "Never wanted is on")
            } else {
                ("执行", "Run")
            };
            (name, detail, status, can_use && !wanted, false)
        }
        Route::PresetWeather(index) => {
            let selected = menu.weather_current == index && index != 0;
            (
                scene::weather_title(index),
                (
                    "使用 Trainer 设置所选天气。",
                    "Apply the selected weather through Trainer.",
                ),
                if selected {
                    ("已选", "Selected")
                } else {
                    ("切换", "Set")
                },
                true,
                false,
            )
        }
        Route::HoldWeather => {
            let held = menu.prefs.weather_hold;
            (
                ("锁定当前天气", "Hold weather"),
                (
                    "维持所选天气，关闭后恢复游戏天气。",
                    "Hold the selected weather until disabled.",
                ),
                if held {
                    ("开启", "On")
                } else {
                    ("关闭", "Off")
                },
                true,
                held,
            )
        }
        Route::StoryWeather => return None,
    };
    Some((
        Row {
            name: menu.tr(name.0, name.1).into(),
            value: menu.tr(status.0, status.1).into(),
            enabled: can_use,
            on,
        },
        menu.tr(description.0, description.1).into(),
    ))
}

pub(super) fn tick(menu: &mut Menu, focused: bool, open: bool) {
    if !enabled() {
        return;
    }
    v21::tick(menu, focused, open);
    for switch in Switch::HOST_SWITCHES {
        if switch.available() {
            let value = switch.value(menu) && (switch != Switch::Noclip || focused && !open);
            menu.trainer.sync(switch.key(), value);
        }
    }
    let damage = DamageMode::current(menu).key();
    // 宿主按入队顺序执行。上一档位成功入队关闭后，才能提交开启新档位。
    let old_damage_closed = [DamageMode::TRIPLE_KEY, DamageMode::ONE_HIT_KEY]
        .into_iter()
        .filter(|&key| Some(key) != damage)
        .all(|key| {
            menu.trainer.sync(key, false);
            !menu.trainer.sent.get(key).copied().unwrap_or(false)
        });
    if old_damage_closed && let Some(key) = damage {
        menu.trainer.sync(key, true);
    }
    for def in DEFS.iter().filter(|def| {
        def.toggle
            && !(def.key == "no_rain" && v21::supports_param("weather_rain"))
            && !matches!(
                def.key,
                "auto_spawn_tracker"
                    | "police_ignore"
                    | DamageMode::TRIPLE_KEY
                    | DamageMode::ONE_HIT_KEY
            )
    }) {
        let value = menu.trainer.extra(def.key)
            && (!matches!(def.key, "fly" | "free_camera") || focused && !open);
        if value || menu.trainer.sent.get(def.key).copied().unwrap_or(false) {
            menu.trainer.sync(def.key, value);
        }
    }
    if (!v21::supports_param("weather_type") || v21::uses_legacy_weather(menu))
        && !menu.trainer.weather_restored
        && focused
        && menu.prefs.weather_hold
    {
        let now = Instant::now();
        if menu
            .trainer
            .weather_retry_at
            .is_none_or(|retry| now >= retry)
            && !menu.trainer.weather_pending()
        {
            let index = menu.trainer.weather_index;
            let weather = if index == 0 {
                Weather::preset(menu.prefs.weather_type, true)
            } else {
                Weather { index, hold: true }
            };
            menu.trainer.weather_retry_at = Some(now + std::time::Duration::from_millis(750));
            submit_weather(
                menu,
                WeatherRequest::Manual(weather),
                ("恢复天气锁定", "Restore weather lock"),
            );
        }
    } else if !menu.prefs.weather_hold {
        menu.trainer.weather_restored = true;
    }
    let count = menu.trainer.pending.len();
    for _ in 0..count {
        let result = menu.trainer.pending.pop_front().expect("请求计数固定");
        let response = command(POLL, result.id, 0);
        if response == 0 {
            menu.trainer.pending.push_back(result);
        } else {
            if response > 0
                && let Some(weather) = result.weather
            {
                accept_weather(menu, weather);
            }
            notice(menu, result.name, feedback(response));
            if focused && !open {
                menu.start_toast();
            }
            tracing::info!(
                ticket = result.id,
                response,
                action = result.name.1,
                "mandymenu: Trainer request completed"
            );
        }
    }
}

fn accept_weather(menu: &mut Menu, request: WeatherRequest) {
    let weather = request.selection();
    let index = weather.menu_index();
    menu.weather_current = index;
    menu.prefs.weather_type = index;
    menu.prefs.weather_hold = weather.hold;
    menu.prefs.switches.weather = matches!(request, WeatherRequest::Story);
    menu.trainer.weather_index = weather.index;
    menu.trainer.weather_restored = true;
    // 宿主切换天气时已撤销无雨，避免下次启动再次启用互斥的选项。
    Switch::Extra("no_rain").set(menu, false);
    menu.trainer.sent.remove("no_rain");
    menu.save();
}

pub(super) fn apply_ownership(trainer: &TrainerMenu, settings: &mut Settings) {
    if !enabled() {
        return;
    }
    if Switch::God.available() {
        settings.player_god = false;
    }
    settings.police_ignore = trainer.extra("police_ignore");
    if Switch::Ragdoll.available() {
        settings.no_ragdoll = false;
    }
    if Switch::Stamina.available() {
        settings.unlimited_stamina = false;
    }
    if Switch::Focus.available() {
        settings.unlimited_focus = false;
    }
    if Switch::Noclip.available() {
        settings.noclip = false;
    }
    if Switch::Nitrous.available() {
        settings.unlimited_nitrous = false;
    }
    settings.weather_lock = 0;
}

pub(super) fn v21_names(key: &str) -> Option<Text> {
    v21::names(key)
}
pub(super) fn v21_value(menu: &Menu, key: &str) -> Option<usize> {
    v21::value(menu, key)
}
pub(super) fn v21_set(state: &mut State, key: &str, index: usize) {
    v21::set(state, key, index);
}
pub(super) fn give_weapon(menu: &mut Menu, kind: u32, label: String) {
    v21::give_weapon(menu, kind, label);
}
pub(super) fn drive_block(menu: &Menu) -> bool {
    v21::drive_block(menu)
}
pub(super) fn prepare_drive(menu: &mut Menu) -> bool {
    v21::prepare_drive(menu)
}
pub(super) fn cancel_drive_resume(menu: &mut Menu) {
    v21::cancel_drive_resume(menu);
}
pub(super) fn take_drive_resume(menu: &mut Menu) -> bool {
    v21::take_drive_resume(menu)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_sources_preserve_menu_only_actions_and_use_trainer_for_saved_position() {
        assert!(matches!(
            route(Entry::Existing(Choice::God(false))),
            Some(Route::Toggle(Switch::God))
        ));
        assert_eq!(route(Entry::Existing(Choice::Heal)), None);
        assert_eq!(route(Entry::Existing(Choice::InfiniteAmmo)), None);
        assert_eq!(
            route(Entry::Action(super::super::Action::ShortTeleport(
                ShortDirection::Forward
            ))),
            None
        );
        assert_eq!(
            route(Entry::Existing(Choice::Go(Goal::Saved))),
            Some(Route::Action("load_position"))
        );
        assert_eq!(
            route(Entry::Action(super::super::Action::WeaponPreset(2))),
            Some(Route::Action("give_weapons_heavy"))
        );
        assert_eq!(
            route(Entry::Action(super::super::Action::WeaponPreset(3))),
            None
        );
    }

    #[test]
    fn extras_round_trip_by_name_only_when_remembered() {
        let initial = TrainerMenu::load(
            "trainer.fly=1\ntrainer.clean_weapon=1\ntrainer.auto_spawn_tracker=1\ntrainer.unknown=1\n",
            true,
        );
        let mut saved = String::new();
        initial.append_settings(&mut saved, true);
        assert!(saved.contains("trainer.fly=1\n"));
        assert!(saved.contains("trainer.auto_spawn_tracker=1\n"));
        assert!(!saved.contains("clean_weapon"));
        assert!(!saved.contains("unknown"));
        assert!(!TrainerMenu::load(&saved, false).extra("fly"));
        assert!(TrainerMenu::load(&saved, true).extra("fly"));
        let parked = TrainerMenu::load("trainer_vehicle_god=0\nvehicle_god=1\n", true);
        assert_eq!(parked.combined_vehicle, Some(false));
        let mut text = String::from("vehicle_god=1\nvehicle_complete=0\n");
        parked.append_settings(&mut text, true);
        assert!(text.contains("vehicle_god=1\nvehicle_complete=0\n"));
        assert_eq!(TrainerMenu::load(&text, true).combined_vehicle, Some(false));
    }

    #[test]
    fn legacy_damage_options_are_exclusive_and_preserve_one_hit_priority() {
        let mut menu = Menu::load(&[]);
        menu.trainer = TrainerMenu::load("trainer.more_damage=1\ntrainer.one_hit_kill=1\n", true);
        let triple = Switch::Extra(DamageMode::TRIPLE_KEY);
        let one_hit = Switch::Extra(DamageMode::ONE_HIT_KEY);
        assert_eq!(DamageMode::current(&menu), DamageMode::OneHit);
        assert!(!triple.value(&menu));
        assert!(one_hit.value(&menu));

        let mut saved = String::new();
        menu.trainer.append_settings(&mut saved, true);
        assert!(saved.contains("trainer.one_hit_kill=1\n"));
        assert!(!saved.contains("trainer.more_damage=1\n"));

        triple.set(&mut menu, true);
        assert_eq!(DamageMode::current(&menu), DamageMode::Triple);
        assert!(!one_hit.value(&menu));
        triple.set(&mut menu, false);
        assert_eq!(DamageMode::current(&menu), DamageMode::Normal);
        one_hit.set(&mut menu, true);
        assert_eq!(DamageMode::current(&menu), DamageMode::OneHit);
    }

    #[test]
    fn story_weather_switches_only_after_the_host_releases_the_previous_mode() {
        with_test_link(|| {
            let mut state = super::super::v34_layout_tests::test_state(Screen::World, Vec::new());
            state.v3.trainer = TrainerMenu::default();
            state.v3.prefs = Preferences::default();
            let story = Entry::Existing(Choice::WeatherFix(false));
            let hold = Entry::Scene(scene::Op::WeatherHold);
            let no_rain = Entry::Trainer("no_rain");
            assert!(activate(&mut state, story));
            assert_eq!(requested(&state.v3, story), Some(true));
            assert!(activate(&mut state, hold));
            tick(&mut state.v3, true, true);
            assert_eq!(requested(&state.v3, hold), Some(true));
            assert_eq!(requested(&state.v3, story), Some(false));

            assert!(activate(&mut state, story));
            assert!(activate(&mut state, no_rain));
            assert_eq!(requested(&state.v3, no_rain), Some(false));
            assert_eq!(requested(&state.v3, hold), Some(true));
            assert_eq!(requested(&state.v3, story), Some(false));
            let original = TEST_POLL_RESULT.replace(-2);
            tick(&mut state.v3, true, true);
            TEST_POLL_RESULT.set(original);
            assert_eq!(requested(&state.v3, hold), Some(true));
            assert_eq!(requested(&state.v3, story), Some(false));

            assert!(activate(&mut state, story));
            tick(&mut state.v3, true, true);
            assert_eq!(requested(&state.v3, hold), Some(false));
            assert_eq!(requested(&state.v3, story), Some(true));
            assert!(activate(&mut state, no_rain));
            assert_eq!(requested(&state.v3, story), Some(false));
            assert_eq!(requested(&state.v3, no_rain), Some(true));
            assert!(activate(&mut state, story));
            assert_eq!(requested(&state.v3, story), Some(false));
            tick(&mut state.v3, true, true);
            assert_eq!(requested(&state.v3, no_rain), Some(false));
            assert_eq!(requested(&state.v3, story), Some(true));
        });
    }

    #[test]
    fn legacy_weather_preferences_restore_only_the_highest_priority_mode() {
        let competing =
            "remember=1\nweather=1\nweather_hold=1\nweather_type=4\ntrainer.no_rain=1\n";
        let mut prefs = Preferences::decode(competing);
        let mut trainer = TrainerMenu::load(competing, true);
        trainer.normalize_weather(&mut prefs);
        assert!(prefs.weather_hold);
        assert_eq!(prefs.weather_type, 4);
        assert!(!prefs.switches.weather);
        assert!(!trainer.extra("no_rain"));

        let no_hold = "remember=1\nweather=1\ntrainer.no_rain=1\n";
        let mut prefs = Preferences::decode(no_hold);
        let mut trainer = TrainerMenu::load(no_hold, true);
        trainer.normalize_weather(&mut prefs);
        assert!(!prefs.weather_hold);
        assert!(!prefs.switches.weather);
        assert!(trainer.extra("no_rain"));
    }

    #[test]
    fn zero_wanted_requested_state_does_not_claim_native_success() {
        with_test_link(|| {
            let mut state = super::super::v34_layout_tests::test_state(Screen::Player, vec![]);
            let entry = Entry::Existing(Choice::NeverWanted);
            state.v3.gameplay = gameplay::Gameplay::default();
            Switch::Wanted.set(&mut state.v3, true);
            let row = render(&state.v3, entry).unwrap().0;
            assert_eq!(row.value, "接口不可用");
            assert!(row.enabled);
            assert!(activate(&mut state, entry));
            assert!(!state.v3.prefs.switches.wanted);
        });
    }

    #[test]
    fn saved_zero_wanted_uses_player_policy_without_toggling_host_limit() {
        with_test_link(|| {
            let mut state = super::super::v34_layout_tests::test_state(Screen::Police, Vec::new());
            let saved = "remember=1\nwanted=1\ngod=1\ntrainer.police_ignore=1\n";
            state.v3.prefs = Preferences::decode(saved);
            state.v3.trainer = TrainerMenu::load(saved, true);
            let wanted = Entry::Existing(Choice::NeverWanted);
            let wanted_up = Entry::Existing(Choice::WantedUp);
            assert_eq!(requested(&state.v3, wanted), Some(true));
            assert!(activate(&mut state, wanted_up));
            assert!(state.v3.trainer.pending.is_empty());

            tick(&mut state.v3, true, false);
            assert_eq!(state.v3.trainer.sent.get("never_wanted"), None);
            assert_eq!(state.v3.trainer.sent.get("invincible"), Some(&true));
            assert_eq!(state.v3.trainer.sent.get("police_ignore"), None);
            let native_settings = |menu: &Menu| {
                let mut settings = Settings {
                    never_wanted: menu.prefs.switches.wanted,
                    ..Settings::default()
                };
                apply_ownership(&menu.trainer, &mut settings);
                settings
            };
            assert!(native_settings(&state.v3).never_wanted);
            assert!(native_settings(&state.v3).police_ignore);

            let police_ignore = Switch::Extra("police_ignore");
            police_ignore.set(&mut state.v3, false);
            tick(&mut state.v3, true, false);
            assert_eq!(state.v3.trainer.sent.get("police_ignore"), None);
            assert!(native_settings(&state.v3).never_wanted);
            assert!(!native_settings(&state.v3).police_ignore);
            police_ignore.set(&mut state.v3, true);

            Switch::Wanted.set(&mut state.v3, false);
            assert_eq!(requested(&state.v3, wanted), Some(false));
            assert!(
                !Preferences::decode(&state.v3.prefs.encode())
                    .switches
                    .wanted
            );
            assert!(!native_settings(&state.v3).never_wanted);
            assert!(native_settings(&state.v3).police_ignore);
            assert!(activate(&mut state, wanted_up));
            assert_eq!(state.v3.trainer.pending.len(), 1);
            tick(&mut state.v3, true, false);
            assert_eq!(state.v3.trainer.sent.get("never_wanted"), None);
            assert_eq!(state.v3.trainer.sent.get("police_ignore"), None);
        });
    }

    #[test]
    fn native_ownership_preserves_menu_heal_damage_and_ammo_routes() {
        let settings = Settings {
            player_god: true,
            never_wanted: true,
            vehicle_god: true,
            vehicle_complete: true,
            infinite_reserve: true,
            no_ragdoll: true,
            unlimited_stamina: true,
            unlimited_focus: true,
            unlimited_nitrous: true,
            noclip: true,
            ..Settings::default()
        };
        let mut untouched = settings;
        let trainer = TrainerMenu::default();
        apply_ownership(&trainer, &mut untouched);
        assert!(untouched.player_god && untouched.unlimited_focus);
        with_test_link(|| {
            let mut native = settings;
            apply_ownership(&trainer, &mut native);
            assert!(native.vehicle_god && native.vehicle_complete && native.infinite_reserve);
            assert!(native.never_wanted);
            assert!(!native.player_god && !native.noclip);
            assert!(!native.unlimited_focus && !native.unlimited_nitrous && !native.no_ragdoll);
        });
    }

    #[test]
    fn exposed_rows_use_existing_tabs_and_single_vehicle_protection() {
        with_test_link(|| {
            let state = super::super::v34_layout_tests::test_state(Screen::Vehicles, Vec::new());
            let lists = list(&state);
            let get = |screen| {
                (0..row_count(screen, &lists))
                    .map(|index| row_at(screen, index, &lists).1)
                    .collect::<Vec<_>>()
            };
            let vehicles = get(Screen::Vehicles);
            assert_eq!(
                vehicles
                    .iter()
                    .filter(|entry| **entry == Entry::Setting(Setting::VehicleGod))
                    .count(),
                1
            );
            assert!(!vehicles.contains(&Entry::Setting(Setting::VehicleComplete)));
            assert!(vehicles.contains(&Entry::Trainer("refuel")));
            assert!(vehicles.contains(&Entry::Trainer("auto_spawn_tracker")));
            assert!(get(Screen::World).contains(&Entry::Trainer("freeze_time")));
            assert!(get(Screen::Teleport).contains(&Entry::Trainer("go_back")));
            let (row, _) = render(&state.v3, Entry::Trainer("refuel")).expect("行渲染");
            assert_eq!(row.name, "加满燃油");
            assert!(shortcuts::valid_id("trainer.refuel"));
            assert_eq!(
                shortcuts::resolve(&state, "trainer.refuel"),
                Some(Entry::Trainer("refuel"))
            );
            assert_eq!(
                super::super::context_block(&state, Entry::Existing(Choice::Go(Goal::Saved))),
                None
            );
            assert_eq!(
                super::super::context_block(&state, Entry::Existing(Choice::God(false))),
                None
            );
            assert_eq!(
                super::super::requested(&state.v3, Entry::Trainer("refuel")),
                None
            );
        });
    }

    #[test]
    fn cross_provider_travel_coordination_blocks_position_writes() {
        with_test_link(|| {
            let mut state =
                super::super::v34_layout_tests::test_state(Screen::Teleport, Vec::new());
            state.v3.settings.noclip = true;
            assert_eq!(travel_block(&state.v3), Some(ActionResult::WaypointNoclip));
            state.v3.settings.noclip = false;
            assert_eq!(travel_block(&state.v3), None);
            assert!(activate(&mut state, Entry::Trainer("nearest_road")));
            assert!(trainer_travelling(&state.v3));
            assert_eq!(travel_block(&state.v3), Some(ActionResult::Pending));
            assert!(activate(&mut state, Entry::Setting(Setting::Noclip)));
            assert!(!state.v3.settings.noclip);
            tick(&mut state.v3, true, false);
            assert_eq!(travel_block(&state.v3), None);
        });
    }

    #[test]
    fn trainer_rows_draw_at_native_menu_size() {
        use super::super::v34_layout_tests::{ui_snap, ui_state};
        with_test_link(|| {
            for (tab, screen, id, name) in [
                (2, Screen::Vehicles, "refuel", "trainer-fuel"),
                (4, Screen::Teleport, "nearest_road", "trainer-road"),
                (6, Screen::World, "freeze_time", "trainer-world"),
            ] {
                let mut state = ui_state(tab);
                let lists = list(&state);
                let index = (0..row_count(screen, &lists))
                    .position(|n| row_at(screen, n, &lists).1 == Entry::Trainer(id))
                    .expect("原分类入口");
                state.stack[0].1 = index;
                let frame = ui_snap(&state, 1080, name);
                assert_eq!(crate::overlay::test_dimensions(&frame), (1180, 700));
                assert!(frame.shortcut.is_some());
            }
        });
    }

    #[test]
    fn all_seventy_three_menu_additions_have_unique_stable_action_keys() {
        let keys = DEFS
            .iter()
            .map(|entry| action_key(entry.key))
            .collect::<std::collections::HashSet<_>>();
        assert_eq!(DEFS.len(), 73);
        assert_eq!(keys.len(), DEFS.len());
        assert_eq!(Weather::preset(4, true).arg(), 0x10c);
        assert_eq!(Weather::preset(0, false).arg(), 0);
        assert_eq!(Weather::preset(0, true).arg(), 0x1ff);
        assert_eq!(cycle_weather(19, false).arg(), 0);
        assert_eq!(cycle_weather(0, true).arg(), 0x113);
    }
}
