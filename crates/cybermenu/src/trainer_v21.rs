use super::*;
use std::time::Duration;

const PARAM_SUPPORT: u32 = 7;
const PARAM_SET: u32 = 8;
const PARAM_GET: u32 = 9;
const SEA_NORMAL: u64 = 20;
const HOLD: u64 = 0x100;

const PARAMS: [(&str, u64); 10] = [
    ("auto_flip", 0),
    ("freeze_vehicle", 0),
    ("auto_waypoint", 0),
    ("sync_clock", 0),
    ("weather_type", 0),
    ("weather_rain", 0),
    ("wind", 0),
    ("weather_cycle", 0),
    ("waves", 0),
    ("sea_level", SEA_NORMAL),
];

const RAIN: Text = (
    "随天气|无雨|10%|20%|30%|40%|50%|60%|70%|80%|90%|100%",
    "Follow weather|No rain|10%|20%|30%|40%|50%|60%|70%|80%|90%|100%",
);
const WIND: Text = (
    "随天气|2.5|5|7.5|10|12.5|15|17.5|20|22.5|25",
    "Follow weather|2.5|5|7.5|10|12.5|15|17.5|20|22.5|25",
);
const CYCLE: Text = (
    "关闭|1 分钟|2 分钟|5 分钟|10 分钟|30 分钟",
    "Off|1 minute|2 minutes|5 minutes|10 minutes|30 minutes",
);
const WAVES: Text = (
    "随天气|0 级 · 平静|1 级 · 微波|2 级 · 小浪|3 级 · 轻浪|4 级 · 中浪|5 级 · 大浪|6 级 · 强浪|7 级 · 涌浪|8 级 · 巨浪|9 级 · 烈浪|10 级 · 狂浪|11 级 · 暴浪|12 级 · 飓风",
    "Follow weather|0 · Calm|1 · Light air|2 · Light breeze|3 · Gentle breeze|4 · Moderate breeze|5 · Fresh breeze|6 · Strong breeze|7 · High wind|8 · Gale|9 · Strong gale|10 · Storm|11 · Violent storm|12 · Hurricane",
);
const SEA: Text = (
    "−100 米|−95 米|−90 米|−85 米|−80 米|−75 米|−70 米|−65 米|−60 米|−55 米|−50 米|−45 米|−40 米|−35 米|−30 米|−25 米|−20 米|−15 米|−10 米|−5 米|0 米|+0.5 米|+1 米|+1.5 米|+2 米|+5 米（旧高水位）|+10 米（旧高水位）|+25 米（旧高水位）",
    "−100 m|−95 m|−90 m|−85 m|−80 m|−75 m|−70 m|−65 m|−60 m|−55 m|−50 m|−45 m|−40 m|−35 m|−30 m|−25 m|−20 m|−15 m|−10 m|−5 m|0 m|+0.5 m|+1 m|+1.5 m|+2 m|+5 m (legacy flood)|+10 m (legacy flood)|+25 m (legacy flood)",
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Toggle(&'static str),
    Dial(&'static str),
    Time(u64),
    Sky(u64),
    WeatherShift(bool),
    Hold,
    Season,
    RainLegacy,
    WaveLegacy,
    FloodLegacy,
    FreezeTime,
    AdjustTime(&'static str),
    RestoreClock,
    RestoreWeather,
    RestoreSea,
    Nearest,
}

const TIME: [(&str, Text); 8] = [
    ("time00", ("午夜　00:00", "Midnight 00:00")),
    ("time03", ("凌晨　03:00", "Early morning 03:00")),
    ("time06", ("清晨　06:00", "Dawn 06:00")),
    ("time09", ("上午　09:00", "Morning 09:00")),
    ("time12", ("正午　12:00", "Noon 12:00")),
    ("time15", ("下午　15:00", "Afternoon 15:00")),
    ("time18", ("傍晚　18:00", "Evening 18:00")),
    ("time21", ("夜晚　21:00", "Night 21:00")),
];
const SKY: [(&str, Text); 12] = [
    ("sky01", ("晴朗", "Sunny")),
    ("sky02", ("多云", "Clouds")),
    ("sky03", ("薄云", "Light overcast")),
    ("sky04", ("阴天", "Overcast")),
    ("sky05", ("薄雾", "Misty")),
    ("sky06", ("浓雾", "Fog")),
    ("sky07", ("霾", "Haze")),
    ("sky08", ("降雨", "Rain")),
    ("sky09", ("大雨", "Heavy rain")),
    ("sky10", ("雷雨", "Thunderstorm")),
    ("sky11", ("飓风", "Hurricane")),
    ("sky12", ("沙尘暴", "Sandstorm")),
];

fn info(key: &str) -> Option<(&'static str, Kind, Text, Text)> {
    for (index, (id, name)) in TIME.iter().enumerate() {
        if key == *id {
            return Some((
                id,
                Kind::Time(index as u64 + 1),
                *name,
                (
                    "设置时段，保留当前日期。",
                    "Set the time of day, keeping the date.",
                ),
            ));
        }
    }
    for (index, (id, name)) in SKY.iter().enumerate() {
        if key == *id {
            return Some((
                id,
                Kind::Sky(index as u64 + 1),
                *name,
                (
                    "立即切换天气，保留雨强和风力设置。",
                    "Change weather, retaining rain and wind settings.",
                ),
            ));
        }
    }
    Some(match key {
        "auto_flip" => (
            "auto_flip",
            Kind::Toggle("auto_flip"),
            ("自动扶正", "Auto flip"),
            (
                "地面载具侧翻或倒扣持续 2 秒后自动扶正。",
                "Right an overturned ground vehicle after 2 seconds.",
            ),
        ),
        "freeze_vehicle" => (
            "freeze_vehicle",
            Kind::Toggle("freeze_vehicle"),
            ("载具定点悬停", "Freeze vehicle"),
            (
                "锁住当前驾驶的载具位置，下车或换车释放。",
                "Lock the current vehicle in place until leaving or changing it.",
            ),
        ),
        "nearest_vehicle" => (
            "nearest_vehicle",
            Kind::Nearest,
            ("进入最近载具", "Enter nearest vehicle"),
            (
                "进入 30 米内最近的空闲驾驶位。",
                "Enter the nearest free driver's seat within 30 m.",
            ),
        ),
        "auto_waypoint" => (
            "auto_waypoint",
            Kind::Toggle("auto_waypoint"),
            ("新标记自动传送", "Auto teleport to new waypoint"),
            (
                "响应开启后的新标记。步行或驾驶时触发。",
                "Follow waypoints placed after enabling, on foot or as driver.",
            ),
        ),
        "sync_clock" => (
            "sync_clock",
            Kind::Toggle("sync_clock"),
            ("同步电脑时间", "Sync computer clock"),
            (
                "游戏时钟跟随本机时间。冻结或手调退出同步。",
                "Follow the local clock. Freezing or manual time changes end sync.",
            ),
        ),
        "weather_rain" => (
            "weather_rain",
            Kind::Dial("weather_rain"),
            ("降雨强度", "Rain intensity"),
            (
                "选择随天气、无雨或指定雨强。",
                "Follow weather, disable rain, or choose rain strength.",
            ),
        ),
        "wind" => (
            "wind",
            Kind::Dial("wind"),
            ("风力下限", "Minimum wind"),
            (
                "随天气或指定最低风力，最大 25。",
                "Follow weather or set a minimum wind up to 25.",
            ),
        ),
        "weather_cycle" => (
            "weather_cycle",
            Kind::Dial("weather_cycle"),
            ("随机天气轮换", "Random weather cycle"),
            (
                "按现实分钟轮换，停止天气锁定和剧情季节。",
                "Rotate weather in real minutes, releasing hold and story season.",
            ),
        ),
        "waves" => (
            "waves",
            Kind::Dial("waves"),
            ("海浪等级", "Ocean waves"),
            (
                "随天气或选择蒲福 0 至 12 级。",
                "Follow weather or select Beaufort 0–12.",
            ),
        ),
        "sea_level" => (
            "sea_level",
            Kind::Dial("sea_level"),
            ("海平面", "Sea level"),
            (
                "相对正常海平面。旧高水位仅限会话，水面可能不可见。",
                "Relative sea level. Legacy flood levels last this session and may hide the surface.",
            ),
        ),
        "clock_restore" => (
            "clock_restore",
            Kind::RestoreClock,
            ("恢复自然走时", "Resume natural clock"),
            (
                "结束同步和冻结，让时钟继续走时。",
                "End syncing and freezing; resume the natural clock.",
            ),
        ),
        "weather_restore" => (
            "weather_restore",
            Kind::RestoreWeather,
            ("恢复自动天气", "Resume automatic weather"),
            (
                "清除天气、锁定、轮换、季节、雨强与风力覆盖。",
                "Clear weather, hold, cycling, season, rain and wind overrides.",
            ),
        ),
        "sea_restore" => (
            "sea_restore",
            Kind::RestoreSea,
            ("恢复自然海况", "Restore natural sea"),
            (
                "海浪随天气，海平面恢复正常。",
                "Let waves follow weather and restore normal sea level.",
            ),
        ),
        _ => return None,
    })
}

pub(super) fn entry_id(key: &str) -> Option<Entry> {
    info(key).map(|(id, _, _, _)| Entry::Trainer(id))
}
pub(super) fn entry_name(key: &str) -> Option<Text> {
    info(key).map(|(_, _, name, _)| name)
}

pub(super) fn supports_param(key: &str) -> bool {
    command(PARAM_SUPPORT, action_key(key), 0) == 1
}

pub(super) fn names(key: &str) -> Option<Text> {
    Some(match key {
        "weather_rain" => RAIN,
        "wind" => WIND,
        "weather_cycle" => CYCLE,
        "waves" => WAVES,
        "sea_level" => SEA,
        _ => return None,
    })
}

fn valid(key: &str, value: u64) -> bool {
    match key {
        "auto_flip" | "freeze_vehicle" | "auto_waypoint" | "sync_clock" => value <= 1,
        "weather_type" => value & !HOLD <= 12 && value & !(HOLD | 0xff) == 0,
        key => names(key).is_some_and(|options| value < options.0.split('|').count() as u64),
    }
}

pub(super) fn value(menu: &Menu, key: &str) -> Option<usize> {
    names(key)?;
    Some(menu.trainer.v21.get(key) as usize)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Param(&'static str, u64),
    Switch(&'static str, bool),
    Run(&'static str),
    Season(bool),
}

struct Work {
    steps: VecDeque<Step>,
    active: Option<(u64, Step)>,
    label: (String, String),
    silent: bool,
    restore: bool,
}

pub(super) struct Data {
    values: HashMap<&'static str, u64>,
    work: Option<Work>,
    restored: bool,
    restore_at: Option<Instant>,
    drive_resume: Option<Instant>,
    drive_close_failed: bool,
    movement_wait: Option<Instant>,
}

impl Default for Data {
    fn default() -> Self {
        Self {
            values: HashMap::new(),
            work: None,
            restored: true,
            restore_at: None,
            drive_resume: None,
            drive_close_failed: false,
            movement_wait: None,
        }
    }
}

impl Data {
    pub(super) fn get(&self, key: &str) -> u64 {
        self.values
            .get(key)
            .copied()
            .unwrap_or_else(|| if key == "sea_level" { SEA_NORMAL } else { 0 })
    }
    fn set(&mut self, key: &'static str, value: u64) {
        self.values.insert(key, value);
    }
    pub(super) fn load(&mut self, text: &str) {
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            let Some(key) = key.trim().strip_prefix("trainer.v21.") else {
                continue;
            };
            let Some((id, _)) = PARAMS.iter().find(|(id, _)| *id == key) else {
                continue;
            };
            if *id == "freeze_vehicle" {
                continue;
            }
            if let Ok(value) = value.trim().parse::<u64>()
                && valid(id, value)
            {
                self.restored = false;
                self.set(
                    id,
                    if *id == "sea_level" && value > 24 {
                        SEA_NORMAL
                    } else {
                        value
                    },
                );
            }
        }
    }
    pub(super) fn append(&self, text: &mut String) {
        use std::fmt::Write;
        for (key, default) in PARAMS {
            if key == "freeze_vehicle" {
                continue;
            }
            let value = self.get(key);
            if value != default && !(key == "sea_level" && value > 24) {
                let _ = writeln!(text, "trainer.v21.{key}={value}");
            }
        }
    }
    fn busy(&self) -> bool {
        self.work.is_some()
    }
    fn motion_active(&self) -> bool {
        self.get("auto_waypoint") != 0 || self.get("freeze_vehicle") != 0 || self.motion_pending()
    }
    fn motion_pending(&self) -> bool {
        let motion =
            |step: &Step| matches!(step, Step::Param("auto_waypoint" | "freeze_vehicle", _));
        self.work.as_ref().is_some_and(|work| {
            work.steps.iter().any(motion)
                || work.active.as_ref().is_some_and(|(_, step)| motion(step))
        })
    }
}

fn legacy_sky(index: u8) -> u64 {
    match index {
        1 | 2 | 20 => 1,
        3 => 2,
        4 => 3,
        5 => 4,
        6 => 5,
        7 => 6,
        8 | 9 => 8,
        10 => 9,
        12 | 13 => 10,
        14 => 11,
        15 => 12,
        0xff => HOLD,
        _ => 0,
    }
}

pub(super) fn uses_legacy_weather(menu: &Menu) -> bool {
    menu.prefs.weather_hold && !menu.trainer.v21.values.contains_key("weather_type")
}

pub(super) fn normalize(trainer: &mut TrainerMenu, prefs: &mut Preferences) {
    if !supports_param("weather_type") {
        return;
    }
    let data = &mut trainer.v21;
    // 旧表独有的晴空、毛毛雨、冰雹和雪景由原协议按原索引恢复。
    let legacy_hold = !data.values.contains_key("weather_type")
        && prefs.weather_hold
        && data.get("weather_cycle") == 0
        && matches!(trainer.weather_index, 2 | 8 | 11 | 16..=19);
    if !legacy_hold && !data.values.contains_key("weather_type") && prefs.weather_hold {
        let sky = if trainer.weather_index == 0 {
            [0, 1, 2, 8, 10, 6][usize::from(prefs.weather_type.min(5))]
        } else {
            legacy_sky(trainer.weather_index)
        };
        data.set("weather_type", HOLD | sky);
        data.restored = false;
    }
    if trainer.extras.remove("no_rain").unwrap_or(false)
        && !data.values.contains_key("weather_rain")
    {
        data.set("weather_rain", 1);
        data.restored = false;
    }
    if data.get("weather_cycle") != 0 {
        data.set("weather_type", data.get("weather_type") & 0xff);
    }
    prefs.weather_hold = legacy_hold || data.get("weather_type") & HOLD != 0;
    if prefs.weather_hold || data.get("weather_cycle") != 0 {
        prefs.switches.weather = false;
    }
    if data.get("sync_clock") != 0 {
        trainer.extras.remove("freeze_time");
    }
}

fn resolve(entry: Entry) -> Option<(Kind, Text, Text)> {
    let (kind, name, detail) = match entry {
        Entry::Trainer(key) => {
            if let Some((_, kind, name, detail)) = info(key) {
                (kind, name, detail)
            } else {
                let def = definition(key)?;
                (
                    match key {
                        "no_rain" => Kind::RainLegacy,
                        "waves_next" => Kind::WaveLegacy,
                        "flood_next" => Kind::FloodLegacy,
                        "freeze_time" => Kind::FreezeTime,
                        "weather_prev" => Kind::WeatherShift(true),
                        _ => return None,
                    },
                    def.name,
                    def.description,
                )
            }
        }
        Entry::Existing(Choice::HourAt(hour @ (0 | 12))) => {
            let index = (hour / 3) as usize;
            (
                Kind::Time(index as u64 + 1),
                TIME[index].1,
                ("设置时段，保留当前日期。", "Set time, keeping the date."),
            )
        }
        Entry::Existing(Choice::HourBy(1)) => (
            Kind::AdjustTime("time_forward"),
            action_details("time_forward").0,
            action_details("time_forward").1,
        ),
        Entry::Existing(Choice::HourBy(-1)) => (
            Kind::AdjustTime("time_back"),
            action_details("time_back").0,
            action_details("time_back").1,
        ),
        Entry::Existing(Choice::NextWeather)
        | Entry::Action(super::super::Action::SetWeather(6)) => (
            Kind::WeatherShift(false),
            action_details("weather_next").0,
            action_details("weather_next").1,
        ),
        Entry::Action(super::super::Action::SetWeather(0)) => {
            let (_, kind, name, detail) = info("weather_restore")?;
            (kind, name, detail)
        }
        Entry::Action(super::super::Action::SetWeather(index @ 1..=5)) => {
            let sky = [0, 1, 2, 8, 10, 6][usize::from(index)];
            (
                Kind::Sky(sky),
                scene::weather_title(index),
                (
                    "立即切换天气，保留雨强和风力设置。",
                    "Change weather, retaining rain and wind settings.",
                ),
            )
        }
        Entry::Scene(scene::Op::WeatherHold) => (
            Kind::Hold,
            ("锁定当前天气", "Hold weather"),
            (
                "锁定当前天气，关闭后恢复自然天气。",
                "Hold the current weather; release to resume automatic weather.",
            ),
        ),
        Entry::Existing(Choice::WeatherFix(_)) => (
            Kind::Season,
            STORY_WEATHER_NAME,
            (
                "采用剧情章节的季节天气。",
                "Use the weather for the story chapter's season.",
            ),
        ),
        _ => return None,
    };
    Some((kind, name, detail))
}

fn available(kind: Kind) -> bool {
    match kind {
        Kind::Toggle(key) | Kind::Dial(key) => supports_param(key),
        Kind::Nearest => supports_param("nearest_vehicle"),
        Kind::Time(_) => supports_param("time_of_day"),
        Kind::FreezeTime | Kind::AdjustTime(_) | Kind::RestoreClock => supports_param("sync_clock"),
        Kind::Sky(_) | Kind::WeatherShift(_) | Kind::Hold | Kind::Season => {
            supports_param("weather_type")
        }
        Kind::RainLegacy => supports_param("weather_rain"),
        Kind::WaveLegacy => supports_param("waves"),
        Kind::FloodLegacy => supports_param("sea_level"),
        Kind::RestoreWeather => ["weather_type", "weather_rain", "wind"]
            .into_iter()
            .all(supports_param),
        Kind::RestoreSea => ["waves", "sea_level"].into_iter().all(supports_param),
    }
}

pub(super) fn handles(entry: Entry) -> bool {
    resolve(entry).is_some_and(|(kind, _, _)| available(kind))
}

fn toggle_value(menu: &Menu, kind: Kind) -> Option<bool> {
    let data = &menu.trainer.v21;
    Some(match kind {
        Kind::Toggle(key) => data.get(key) != 0,
        Kind::FreezeTime => menu.trainer.extra("freeze_time"),
        Kind::Hold => menu.prefs.weather_hold,
        Kind::Season => menu.prefs.switches.weather,
        Kind::RainLegacy => data.get("weather_rain") == 1,
        _ => return None,
    })
}

pub(super) fn requested(menu: &Menu, entry: Entry) -> Option<bool> {
    let (kind, _, _) = resolve(entry)?;
    available(kind).then(|| toggle_value(menu, kind)).flatten()
}

pub(super) fn render(menu: &Menu, entry: Entry) -> Option<(Row, String)> {
    let (kind, name, detail) = resolve(entry)?;
    let can_use = available(kind);
    // 旧菜单项在 V1 宿主上继续走原路径，新项明确显示不可用。
    if !can_use && !matches!(entry, Entry::Trainer(key) if info(key).is_some()) {
        return None;
    }
    let on = toggle_value(menu, kind).unwrap_or(false);
    let value = if !can_use {
        menu.tr("当前接口不可用", "Unavailable").into()
    } else if let Kind::Dial(key) = kind {
        let options = names(key)?;
        menu.tr(options.0, options.1)
            .split('|')
            .nth(menu.trainer.v21.get(key) as usize)
            .unwrap_or("")
            .into()
    } else if toggle_value(menu, kind).is_some() {
        menu.tr(
            if on { "开启" } else { "关闭" },
            if on { "On" } else { "Off" },
        )
        .into()
    } else if let Kind::Sky(index) = kind {
        if menu.trainer.v21.get("weather_type") & 0xff == index {
            menu.tr("已选", "Selected").into()
        } else {
            menu.tr("切换", "Set").into()
        }
    } else {
        menu.tr("执行", "Run").into()
    };
    Some((
        Row {
            name: menu.tr(name.0, name.1).into(),
            value,
            enabled: can_use,
            on,
        },
        menu.tr(detail.0, detail.1).into(),
    ))
}

fn steps(menu: &Menu, kind: Kind) -> VecDeque<Step> {
    use Step::*;
    let data = &menu.trainer.v21;
    let v = |key| data.get(key);
    let sky = v("weather_type") | if menu.prefs.weather_hold { HOLD } else { 0 };
    VecDeque::from(match kind {
        Kind::Toggle(key) => vec![Param(key, u64::from(v(key) == 0))],
        Kind::Dial(key) => vec![Param(
            key,
            (v(key) + 1) % names(key).unwrap().0.split('|').count() as u64,
        )],
        Kind::Time(index) => vec![Param("time_of_day", index)],
        Kind::Sky(index) => vec![Param("weather_type", (sky & HOLD) | index)],
        Kind::WeatherShift(previous) => {
            let index = sky & 0xff;
            let next = if previous {
                if index <= 1 { 12 } else { index - 1 }
            } else if index >= 12 {
                1
            } else {
                index + 1
            };
            vec![Param("weather_type", (sky & HOLD) | next)]
        }
        Kind::Hold => vec![Param("weather_type", sky ^ HOLD)],
        Kind::Season if menu.prefs.switches.weather => vec![Season(false)],
        Kind::Season => vec![Param("weather_type", 0), Season(true)],
        Kind::RainLegacy => vec![Param("weather_rain", u64::from(v("weather_rain") != 1))],
        Kind::WaveLegacy => vec![Param(
            "waves",
            match v("waves") {
                0 => 1,
                1..=3 => 4,
                4..=6 => 7,
                7..=9 => 10,
                10..=12 => 13,
                _ => 0,
            },
        )],
        Kind::FloodLegacy => vec![Param(
            "sea_level",
            match v("sea_level") {
                20 => 24,
                24 => 25,
                25 => 26,
                26 => 27,
                _ => 20,
            },
        )],
        Kind::FreezeTime => vec![Switch("freeze_time", !menu.trainer.extra("freeze_time"))],
        Kind::AdjustTime(key) => vec![Run(key)],
        Kind::RestoreClock => vec![Param("sync_clock", 0), Switch("freeze_time", false)],
        Kind::RestoreWeather => vec![
            Param("weather_type", 0),
            Param("weather_rain", 0),
            Param("wind", 0),
            Season(false),
        ],
        Kind::RestoreSea => vec![Param("waves", 0), Param("sea_level", SEA_NORMAL)],
        Kind::Nearest => vec![Param("nearest_vehicle", 0)],
    })
}

fn localized(text: Text) -> (String, String) {
    (text.0.into(), text.1.into())
}
fn report(menu: &mut Menu, name: &(String, String), result: i64) {
    let detail = feedback(result);
    menu.notice(
        format!("{} · {}", name.0, detail.0),
        format!("{} · {}", name.1, detail.1),
    );
}

fn begin(
    menu: &mut Menu,
    steps: VecDeque<Step>,
    label: (String, String),
    silent: bool,
    restore: bool,
) {
    if menu.trainer.v21.busy() {
        if !silent {
            report(menu, &label, -6);
        }
        return;
    }
    menu.trainer.v21.work = Some(Work {
        steps,
        active: None,
        label,
        silent,
        restore,
    });
    pump(menu, false);
}

pub(super) fn set(state: &mut State, key: &str, index: usize) {
    let Some((id, Kind::Dial(_), name, _)) = info(key) else {
        return;
    };
    let menu = &mut state.v3;
    if !valid(id, index as u64) || !supports_param(id) {
        notice(menu, name, feedback(UNAVAILABLE));
        return;
    }
    begin(
        menu,
        VecDeque::from([Step::Param(id, index as u64)]),
        localized(name),
        false,
        false,
    );
}

pub(super) fn activate(state: &mut State, entry: Entry) -> bool {
    let Some((kind, name, _)) = resolve(entry) else {
        return false;
    };
    let menu = &mut state.v3;
    if !available(kind) {
        if matches!(entry, Entry::Trainer(key) if info(key).is_some()) {
            notice(menu, name, feedback(UNAVAILABLE));
            return true;
        }
        return false;
    }
    if menu.trainer.v21.busy() {
        notice(menu, name, feedback(-6));
        return true;
    }
    let work = steps(menu, kind);
    if work
        .iter()
        .any(|step| matches!(step, Step::Param("freeze_vehicle" | "auto_waypoint", 1)))
    {
        if menu.travel_pending.is_some() || trainer_travelling(menu) {
            notice(menu, name, feedback(-6));
            return true;
        }
        menu.trainer.v21.movement_wait = Some(Instant::now() + Duration::from_secs(5));
    }
    begin(menu, work, localized(name), false, false);
    true
}

pub(super) fn give_weapon(menu: &mut Menu, kind: u32, name: String) {
    let label = (name.clone(), name);
    if !supports_param("weapon") {
        report(menu, &label, UNAVAILABLE);
        return;
    }
    begin(
        menu,
        VecDeque::from([Step::Param("weapon", u64::from(kind))]),
        label,
        false,
        false,
    );
}

// 天气选择与旧快捷键的偏好字段共同更新，轮换回读沿用同一状态。
fn set_sky(menu: &mut Menu, value: u64) {
    menu.trainer.weather_restored = true;
    menu.trainer.v21.set("weather_type", value);
    menu.prefs.weather_hold = value & HOLD != 0;
    menu.prefs.switches.weather = false;
    menu.prefs.weather_type = match value & 0xff {
        1 => 1,
        2 => 2,
        8 => 3,
        10 => 4,
        6 => 5,
        _ => 0,
    };
    menu.weather_current = menu.prefs.weather_type;
    menu.trainer.weather_index = match value & 0xff {
        0 if value & HOLD != 0 => 0xff,
        1 => 2,
        2 => 3,
        3 => 4,
        4 => 5,
        5 => 6,
        6 => 7,
        8 => 9,
        9 => 10,
        10 => 12,
        11 => 14,
        12 => 15,
        _ => 0,
    };
}

fn accept(menu: &mut Menu, step: Step) {
    use Step::*;
    match step {
        Param(key, value) if PARAMS.iter().any(|(id, _)| *id == key) => {
            menu.trainer.v21.set(key, value);
            match key {
                "weather_type" => {
                    menu.trainer.v21.set("weather_cycle", 0);
                    set_sky(menu, value);
                    menu.trainer.extras.remove("no_rain");
                    menu.trainer.sent.remove("no_rain");
                }
                "weather_cycle" if value != 0 => {
                    let sky = menu.trainer.v21.get("weather_type") & 0xff;
                    set_sky(menu, sky);
                }
                "freeze_vehicle" | "auto_waypoint" if value != 0 => {
                    let other = if key == "freeze_vehicle" {
                        "auto_waypoint"
                    } else {
                        "freeze_vehicle"
                    };
                    menu.trainer.v21.set(other, 0);
                    menu.settings.noclip = false;
                    menu.trainer.sent.insert("noclip", false);
                    for key in ["fly", "free_camera"] {
                        menu.trainer.extras.remove(key);
                        menu.trainer.sent.insert(key, false);
                    }
                }
                "weather_rain" => {
                    menu.trainer.extras.remove("no_rain");
                    menu.trainer.sent.remove("no_rain");
                }
                "sync_clock" if value != 0 => {
                    menu.trainer.extras.remove("freeze_time");
                    menu.trainer.sent.insert("freeze_time", false);
                }
                _ => {}
            }
        }
        Param("time_of_day", _) | Run("time_forward" | "time_back") => {
            menu.trainer.v21.set("sync_clock", 0)
        }
        Switch(key, on) => {
            if key == "noclip" {
                menu.settings.noclip = on;
            } else {
                menu.trainer.extras.insert(key, on);
            }
            menu.trainer.sent.insert(key, on);
            if key == "freeze_time" && on {
                menu.trainer.v21.set("sync_clock", 0);
            }
        }
        Season(on) => menu.prefs.switches.weather = on,
        _ => {}
    }
    menu.save();
}

fn complete(menu: &mut Menu, work: Work, result: i64) {
    if result < 0 && work.restore {
        menu.trainer.v21.restore_at = Some(Instant::now() + Duration::from_millis(750));
    } else if work.restore {
        menu.trainer.v21.restored = true;
    }
    if result < 0 && menu.trainer.v21.drive_resume.is_some() {
        menu.trainer.v21.drive_close_failed = true;
    }
    menu.trainer.v21.movement_wait = None;
    if !work.silent {
        report(menu, &work.label, result);
    }
}

fn pump(menu: &mut Menu, poll: bool) {
    let Some(mut work) = menu.trainer.v21.work.take() else {
        return;
    };
    if let Some((ticket, step)) = work.active {
        if !poll {
            menu.trainer.v21.work = Some(work);
            return;
        }
        let result = command(POLL, ticket, 0);
        if result == 0 {
            menu.trainer.v21.work = Some(work);
            return;
        }
        work.active = None;
        if result < 0 {
            complete(menu, work, result);
            return;
        }
        // 恢复时天气先于轮换下发。全部回执到齐之前保留轮换目标，重试仍使用原值。
        if !(work.restore
            && matches!(step, Step::Param("weather_type", _))
            && menu.trainer.v21.get("weather_cycle") != 0)
        {
            accept(menu, step);
        }
        if work.steps.is_empty() {
            complete(menu, work, result);
            return;
        }
    }
    while let Some(step) = work.steps.pop_front() {
        if matches!(step, Step::Param("freeze_vehicle" | "auto_waypoint", 1))
            && menu.gameplay.request_drive_stop().is_some()
        {
            menu.trainer
                .v21
                .movement_wait
                .get_or_insert_with(|| Instant::now() + Duration::from_secs(5));
            if menu
                .trainer
                .v21
                .movement_wait
                .is_some_and(|until| Instant::now() >= until)
            {
                complete(menu, work, -6);
                return;
            }
            work.steps.push_front(step);
            if !work.silent {
                menu.notice("正在交还手动驾驶", "Returning manual control");
            }
            menu.trainer.v21.work = Some(work);
            return;
        }
        let response = match step {
            Step::Param(key, value) => command(PARAM_SET, action_key(key), value),
            Step::Run(key) => command(RUN, action_key(key), 0),
            Step::Switch(key, on) => {
                let result = command(SET_SWITCH, action_key(key), u64::from(on));
                if result == 1 {
                    accept(menu, step);
                    continue;
                } else {
                    result
                }
            }
            Step::Season(_) => {
                accept(menu, step);
                continue;
            }
        };
        if response <= 0 {
            complete(menu, work, response);
            return;
        }
        work.active = Some((response as u64, step));
        if !work.silent {
            report(menu, &work.label, 0);
        }
        menu.trainer.v21.work = Some(work);
        return;
    }
    complete(menu, work, 1);
}

pub(super) fn drive_block(menu: &Menu) -> bool {
    menu.trainer.v21.motion_active()
        || (supports_param("auto_waypoint") && (menu.settings.noclip || menu.trainer.extra("fly")))
}

pub(super) fn prepare_drive(menu: &mut Menu) -> bool {
    if menu.trainer.v21.drive_resume.take().is_some() {
        menu.notice("已取消自动驾驶交接", "Auto drive handover canceled");
        return false;
    }
    if !drive_block(menu) {
        return true;
    }
    menu.trainer.v21.drive_resume = Some(Instant::now() + Duration::from_secs(5));
    menu.trainer.v21.drive_close_failed = false;
    menu.notice(
        "正在释放载具悬停或自动传送",
        "Releasing vehicle freeze or auto teleport",
    );
    false
}

pub(super) fn cancel_drive_resume(menu: &mut Menu) {
    menu.trainer.v21.drive_resume = None;
}

pub(super) fn take_drive_resume(menu: &mut Menu) -> bool {
    if menu.trainer.v21.drive_resume.is_some()
        && !drive_block(menu)
        && !menu.trainer.v21.drive_close_failed
    {
        menu.trainer.v21.drive_resume = None;
        return true;
    }
    false
}

pub(super) fn frozen(menu: &Menu) -> bool {
    menu.trainer.v21.get("freeze_vehicle") != 0
        || menu.trainer.v21.work.as_ref().is_some_and(|work| {
            work.steps
                .iter()
                .any(|step| *step == Step::Param("freeze_vehicle", 1))
                || work
                    .active
                    .is_some_and(|(_, step)| step == Step::Param("freeze_vehicle", 1))
        })
}
fn motion_closes(menu: &Menu) -> VecDeque<Step> {
    let mut work: VecDeque<_> = ["freeze_vehicle", "auto_waypoint"]
        .into_iter()
        .filter(|key| menu.trainer.v21.get(key) != 0)
        .map(|key| Step::Param(key, 0))
        .collect();
    if menu.settings.noclip {
        work.push_back(Step::Switch("noclip", false));
    }
    if menu.trainer.extra("fly") {
        work.push_back(Step::Switch("fly", false));
    }
    work
}

pub(super) fn tick(menu: &mut Menu, focused: bool, open: bool) {
    if !PARAMS.iter().any(|(key, _)| supports_param(key)) {
        return;
    }
    if !focused {
        cancel_drive_resume(menu);
    }
    let active = menu
        .trainer
        .v21
        .work
        .as_ref()
        .is_some_and(|work| !work.silent);
    pump(menu, true);
    if active && !menu.trainer.v21.busy() && focused && !open {
        menu.start_toast();
    }
    if menu
        .trainer
        .v21
        .drive_resume
        .is_some_and(|until| Instant::now() >= until)
        || menu.trainer.v21.drive_close_failed
    {
        cancel_drive_resume(menu);
        menu.trainer.v21.drive_close_failed = false;
        menu.notice("自动驾驶交接未完成", "Auto drive handover incomplete");
    }
    if menu.trainer.v21.drive_resume.is_some() && !menu.trainer.v21.busy() && drive_block(menu) {
        let work = motion_closes(menu);
        begin(
            menu,
            work,
            localized((
                "释放悬停及自动传送",
                "Release vehicle freeze and auto teleport",
            )),
            false,
            false,
        );
    }
    if focused
        && !menu.trainer.v21.restored
        && !menu.trainer.v21.busy()
        && menu
            .trainer
            .v21
            .restore_at
            .is_none_or(|at| Instant::now() >= at)
    {
        let work: VecDeque<_> = PARAMS
            .into_iter()
            .filter_map(|(key, default)| {
                let value = menu.trainer.v21.get(key);
                (key != "freeze_vehicle" && value != default && supports_param(key))
                    .then_some(Step::Param(key, value))
            })
            .collect();
        begin(
            menu,
            work,
            localized(("恢复 Trainer 设置", "Restore Trainer settings")),
            true,
            true,
        );
    }
    if menu.trainer.v21.restored && !menu.trainer.v21.busy() {
        for key in ["freeze_vehicle", "auto_waypoint"] {
            if menu.trainer.v21.get(key) != 0 && command(PARAM_GET, action_key(key), 0) == 0 {
                menu.trainer.v21.set(key, 0);
                if key == "freeze_vehicle" {
                    menu.notice("当前载具已释放悬停", "Vehicle freeze released");
                } else {
                    menu.notice("新标记自动传送已停止", "Auto waypoint teleport stopped");
                    menu.save();
                }
                if focused && !open {
                    menu.start_toast();
                }
            }
        }
        if menu.trainer.v21.get("weather_cycle") != 0 {
            let sky = command(PARAM_GET, action_key("weather_type"), 0);
            if sky > 0
                && valid("weather_type", sky as u64)
                && sky as u64 != menu.trainer.v21.get("weather_type")
            {
                set_sky(menu, sky as u64);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linked(run: impl FnOnce()) {
        with_v21_link(run);
    }

    fn test_state() -> State {
        let mut state =
            super::super::super::v34_layout_tests::test_state(Screen::World, Vec::new());
        state.v3.trainer = TrainerMenu::default();
        state.v3.prefs = Preferences::default();
        state
    }

    fn flush(state: &mut State) {
        for _ in 0..12 {
            super::super::tick(&mut state.v3, true, false);
        }
    }

    fn sent(op: u32, key: &str, arg: u64) -> bool {
        TEST_CALLS.with_borrow(|calls| calls.contains(&(op, action_key(key), arg)))
    }

    #[test]
    fn v21_values_are_bounded_and_old_action_ids_resolve_to_new_protocol() {
        for (key, count) in [
            ("weather_rain", 12),
            ("wind", 11),
            ("weather_cycle", 6),
            ("waves", 14),
            ("sea_level", 28),
        ] {
            let (zh, en) = names(key).unwrap();
            assert_eq!(zh.split('|').count(), count);
            assert_eq!(en.split('|').count(), count);
            assert!(valid(key, count as u64 - 1));
            assert!(!valid(key, count as u64));
        }
        assert_eq!(
            resolve(Entry::Existing(Choice::HourAt(12))).unwrap().0,
            Kind::Time(5)
        );
        assert_eq!(
            resolve(Entry::Action(super::super::super::Action::SetWeather(5)))
                .unwrap()
                .0,
            Kind::Sky(6)
        );
        assert_eq!(
            resolve(Entry::Trainer("waves_next")).unwrap().0,
            Kind::WaveLegacy
        );
        assert_eq!(
            resolve(Entry::Trainer("flood_next")).unwrap().0,
            Kind::FloodLegacy
        );
        for (index, (key, _)) in SKY.iter().enumerate() {
            assert_eq!(
                resolve(entry_id(key).unwrap()).unwrap().0,
                Kind::Sky(index as u64 + 1)
            );
        }
    }

    #[test]
    fn v21_confirmed_values_round_trip_and_session_only_states_are_discarded() {
        linked(|| {
            let text = "remember=1\nweather_hold=1\ntrainer_weather_index=9\ntrainer.no_rain=1\ntrainer.freeze_time=1\ntrainer.v21.sync_clock=1\ntrainer.v21.freeze_vehicle=1\ntrainer.v21.auto_waypoint=1\ntrainer.v21.sea_level=27\ntrainer.v21.wind=999\n";
            let mut prefs = Preferences::decode(text);
            let mut trainer = TrainerMenu::load(text, true);
            trainer.normalize_weather(&mut prefs);
            assert_eq!(trainer.v21.get("weather_type"), HOLD | 8);
            assert_eq!(trainer.v21.get("weather_rain"), 1);
            assert_eq!(trainer.v21.get("freeze_vehicle"), 0);
            assert_eq!(trainer.v21.get("sea_level"), SEA_NORMAL);
            assert_eq!(trainer.v21.get("wind"), 0);
            assert!(!trainer.extra("freeze_time"));
            assert!(prefs.weather_hold);
            let mut output = String::new();
            trainer.append_settings(&mut output, true);
            assert!(output.contains("trainer.v21.auto_waypoint=1\n"));
            assert!(output.contains("trainer.v21.weather_rain=1\n"));
            assert!(!output.contains("freeze_vehicle"));
            assert!(!output.contains("sea_level=27"));
            assert_eq!(
                TrainerMenu::load(&output, false).v21.get("auto_waypoint"),
                0
            );
        });
    }

    #[test]
    fn legacy_locked_indices_survive_until_the_player_picks_a_new_sky() {
        linked(|| {
            for index in [2, 8, 11, 16, 17, 18, 19] {
                let text = format!("remember=1\nweather_hold=1\ntrainer_weather_index={index}\n");
                let mut state = test_state();
                let m = &mut state.v3;
                m.trainer = TrainerMenu::load(&text, true);
                m.prefs = Preferences::decode(&text);
                m.trainer.normalize_weather(&mut m.prefs);
                assert!(m.prefs.weather_hold);
                assert!(!m.trainer.v21.values.contains_key("weather_type"));
                assert_eq!(
                    steps(m, Kind::Hold).front(),
                    Some(&Step::Param("weather_type", 0))
                );
                let mut saved = String::new();
                m.trainer.append_settings(&mut saved, true);
                assert!(saved.contains(&format!("trainer_weather_index={index}\n")));
                assert!(!saved.contains("trainer.v21.weather_type="));
                set_sky(m, HOLD | 3);
                assert_eq!(m.trainer.weather_index, 4);
            }
        });
    }

    #[test]
    fn partial_restore_retries_the_saved_cycle_after_a_failed_wind_receipt() {
        linked(|| {
            let mut state = test_state();
            let m = &mut state.v3;
            m.trainer.v21.load(
                "trainer.v21.weather_type=3\ntrainer.v21.wind=6\ntrainer.v21.weather_cycle=4\n",
            );
            tick(m, true, false);
            tick(m, true, false);
            assert!(sent(PARAM_SET, "wind", 6));
            TEST_POLL_RESULT.set(-2);
            tick(m, true, false);
            TEST_POLL_RESULT.set(2);
            assert_eq!(m.trainer.v21.get("weather_cycle"), 4);
            m.trainer.v21.restore_at = None;
            flush(&mut state);
            assert!(sent(PARAM_SET, "weather_cycle", 4));
        });
    }

    #[test]
    fn v21_weather_and_clock_modes_follow_successful_receipts() {
        linked(|| {
            let mut state = test_state();
            assert!(activate(&mut state, Entry::Trainer("sync_clock")));
            assert_eq!(
                requested(&state.v3, Entry::Trainer("sync_clock")),
                Some(false)
            );
            flush(&mut state);
            assert_eq!(
                requested(&state.v3, Entry::Trainer("sync_clock")),
                Some(true)
            );
            assert!(activate(&mut state, Entry::Trainer("freeze_time")));
            assert_eq!(
                requested(&state.v3, Entry::Trainer("sync_clock")),
                Some(false)
            );
            assert_eq!(
                requested(&state.v3, Entry::Trainer("freeze_time")),
                Some(true)
            );
            assert!(activate(&mut state, Entry::Trainer("time03")));
            flush(&mut state);
            assert!(sent(PARAM_SET, "time_of_day", 2));
            assert!(activate(&mut state, Entry::Trainer("clock_restore")));
            flush(&mut state);
            assert_eq!(
                requested(&state.v3, Entry::Trainer("freeze_time")),
                Some(false)
            );

            set(&mut state, "weather_rain", 7);
            flush(&mut state);
            let hold = Entry::Scene(scene::Op::WeatherHold);
            assert!(activate(&mut state, hold));
            flush(&mut state);
            assert!(activate(&mut state, Entry::Trainer("sky09")));
            flush(&mut state);
            assert!(sent(PARAM_SET, "weather_type", HOLD | 9));
            assert_eq!(value(&state.v3, "weather_rain"), Some(7));
            set(&mut state, "weather_cycle", 2);
            TEST_POLL_RESULT.set(-2);
            flush(&mut state);
            assert_eq!(requested(&state.v3, hold), Some(true));
            assert_eq!(value(&state.v3, "weather_cycle"), Some(0));
            TEST_POLL_RESULT.set(2);
            set(&mut state, "weather_cycle", 2);
            flush(&mut state);
            assert_eq!(requested(&state.v3, hold), Some(false));
            assert_eq!(value(&state.v3, "weather_cycle"), Some(2));
            assert!(activate(&mut state, Entry::Trainer("weather_restore")));
            flush(&mut state);
            assert_eq!(value(&state.v3, "weather_rain"), Some(0));
            assert_eq!(value(&state.v3, "weather_cycle"), Some(0));
        });
    }

    #[test]
    fn v21_freeze_readback_handover_and_weapon_receipts_use_parameter_commands() {
        linked(|| {
            let mut state = test_state();
            let frozen = Entry::Trainer("freeze_vehicle");
            assert!(activate(&mut state, frozen));
            flush(&mut state);
            assert_eq!(requested(&state.v3, frozen), Some(true));
            TEST_PARAM_GET.set(0);
            flush(&mut state);
            assert_eq!(requested(&state.v3, frozen), Some(false));
            TEST_PARAM_GET.set(-2);
            assert!(activate(&mut state, Entry::Trainer("auto_waypoint")));
            flush(&mut state);
            assert!(!prepare_drive(&mut state.v3));
            assert!(!take_drive_resume(&mut state.v3));
            flush(&mut state);
            assert!(sent(PARAM_SET, "auto_waypoint", 0));
            assert!(take_drive_resume(&mut state.v3));
            assert!(!take_drive_resume(&mut state.v3));
            give_weapon(&mut state.v3, 0x1234_abcd, "单件示例".into());
            assert!(sent(PARAM_SET, "weapon", 0x1234_abcd));
            TEST_POLL_RESULT.set(-4);
            flush(&mut state);
            assert!(state.v3.notice.as_ref().unwrap().0.contains("单件示例"));
            assert!(state.v3.notice.as_ref().unwrap().0.contains("目标"));
        });
    }
}
