//! v2.2 的天气、载具锁、饰品和角色外观页。
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Op {
    Doors,
    WeatherHold,
    BodyHold,
    Body(u8),
    Hat,
    Glasses,
    Look(usize),
    Wear(usize),
}

const WEATHER: [(&str, &str); 6] = [
    ("自动", "Automatic"),
    ("晴朗", "Clear"),
    ("多云", "Cloudy"),
    ("降雨", "Rain"),
    ("雷雨", "Thunderstorm"),
    ("雾", "Fog"),
];
const BODY: [(&str, &str); 5] = [
    ("恢复原体型", "Restore physique"),
    ("精瘦满肌", "Lean and muscular"),
    ("均衡", "Balanced"),
    ("胖子模式", "Heavy"),
    ("瘦子模式", "Slim"),
];
pub(super) fn weather_title(choice: u8) -> (&'static str, &'static str) {
    WEATHER.get(usize::from(choice)).copied().unwrap_or(WEATHER[0])
}
fn body_title(pick: u8) -> (&'static str, &'static str) {
    BODY.get(usize::from(pick)).copied().unwrap_or(BODY[0])
}
pub(super) fn setting(menu: &Menu, op: Op) -> Option<bool> {
    let p = menu.prefs;
    Some(match op {
        Op::Doors => p.lock_doors,
        Op::WeatherHold => p.weather_hold,
        Op::BodyHold => p.body_lock,
        Op::Hat => p.lock_hat,
        Op::Glasses => p.lock_glasses,
        _ => return None,
    })
}
pub(super) fn action_name(
    action: Action,
) -> ((&'static str, &'static str), Feature, (&'static str, &'static str)) {
    let Action::SetWeather(choice) = action else { unreachable!() };
    let text = match choice {
        0 => ("恢复自动天气", "Resume automatic weather"),
        6 => ("切换到下一种天气", "Next weather"),
        _ => weather_title(choice),
    };
    (text, Feature::ManualWeather, ("设置后读取游戏实际天气。", "Read back the game’s weather after applying."))
}
fn key(op: Op) -> (&'static str, &'static str) {
    match op {
        Op::Doors => ("锁车门", "Lock vehicle doors"),
        Op::WeatherHold => ("锁定当前天气", "Hold weather"),
        Op::BodyHold => ("锁定体型", "Hold physique"),
        Op::Body(i) => body_title(i),
        Op::Hat => ("锁定帽子", "Lock hat"),
        Op::Glasses => ("锁定眼镜", "Lock glasses"),
        Op::Look(_) => ("切换模型外观", "Apply model outfit"),
        Op::Wear(_) => ("试穿", "Wear"),
    }
}
pub(super) fn count(menu: &Menu, page: ExtraPage) -> usize {
    match page {
        ExtraPage::Weather => 8 + trainer::group("weather").count(),
        ExtraPage::Body => 6,
        ExtraPage::Wardrobe => 4,
        ExtraPage::ModelLooks => menu.looks.len(),
        ExtraPage::Clothing => 5,
        ExtraPage::ClothesGroup(group) => avatar::catalog_count(menu.clothes_gender, group),
        _ => 0,
    }
}
pub(super) fn entry(menu: &Menu, page: ExtraPage, i: usize) -> (String, Entry) {
    let entry = match page {
        ExtraPage::Weather if i >= 8 => trainer::group("weather").nth(i - 8).expect("受菜单行数限制"),
        ExtraPage::Weather => match i {
            0 => Entry::Scene(Op::WeatherHold),
            1 => Entry::Action(Action::SetWeather(0)),
            2 => Entry::Action(Action::SetWeather(6)),
            _ => Entry::Action(Action::SetWeather((i - 2) as u8)),
        },
        ExtraPage::Body => Entry::Scene(if i == 0 { Op::BodyHold } else { Op::Body((i % 5) as u8) }),
        ExtraPage::Wardrobe => [
            Entry::Open(ExtraPage::ModelLooks),
            Entry::Open(ExtraPage::Clothing),
            Entry::Scene(Op::Hat),
            Entry::Scene(Op::Glasses),
        ][i],
        ExtraPage::ModelLooks => Entry::Scene(Op::Look(i)),
        ExtraPage::Clothing => Entry::Open(ExtraPage::ClothesGroup(i as u8)),
        ExtraPage::ClothesGroup(group) => {
            let index = avatar::catalog_index(menu.clothes_gender, group, i).unwrap_or(usize::MAX);
            Entry::Scene(Op::Wear(index))
        }
        _ => Entry::Existing(Choice::Nothing),
    };
    (String::new(), entry)
}
pub(super) fn title(page: ExtraPage) -> (&'static str, &'static str) {
    match page {
        ExtraPage::Weather => ("天气", "Weather"),
        ExtraPage::Body => ("体型", "Physique"),
        ExtraPage::Wardrobe => ("当前角色衣柜", "Current wardrobe"),
        ExtraPage::ModelLooks => ("模型自带外观", "Model outfits"),
        ExtraPage::Clothing => ("服装和发型", "Clothing and hair"),
        ExtraPage::ClothesGroup(group) => avatar::category_title(group),
        _ => ("", ""),
    }
}
fn feature(op: Op) -> Option<Feature> {
    match op {
        Op::Doors => Some(Feature::LockDoors),
        Op::WeatherHold => Some(Feature::ManualWeather),
        Op::BodyHold | Op::Body(_) => Some(Feature::Physique),
        Op::Hat | Op::Glasses => Some(Feature::LockAccessories),
        Op::Look(_) | Op::Wear(_) => None,
    }
}
pub(super) fn row(state: &State, op: Op) -> (Row, String) {
    let m = &state.v3;
    let on = setting(m, op);
    let name = m.tr(key(op).0, key(op).1);
    let info = match op {
        Op::Doors => (
            "只锁当前驾驶车辆，关闭、下车或换车时还原。",
            "Lock the vehicle you drive and restore its locks when disabled, exiting or changing vehicles.",
        ),
        Op::WeatherHold => (
            "维持选定天气，关闭后交回游戏。",
            "Hold the selected weather. Turn off to resume the game’s weather.",
        ),
        Op::BodyHold | Op::Body(_) => (
            "只改变杰森或露西亚的体型外观。预设按角色记住。",
            "Adjust the physique of Jason or Lucia. Presets are kept per character.",
        ),
        Op::Hat | Op::Glasses => (
            "保持当前角色已经戴上的饰品。主动更换后跟随新饰品。",
            "Keep the current character’s accessory. A new equipped item becomes the target.",
        ),
        Op::Look(_) => ("在当前位置应用此模型自己的外观。", "Apply a look belonging to this model in place."),
        Op::Wear(_) => ("游戏接受该部件后原地试穿。", "Equip this piece in place if accepted by the game."),
    };
    let label = match op {
        Op::Look(i) => m.looks.get(i).map_or_else(
            || name.into(),
            |&(pack, look)| format!("{} {:02} · {pack:08X}/{look:08X}", m.tr("外观", "Look"), i + 1),
        ),
        Op::Wear(i) => avatar::catalog_name(i, m.prefs.english).unwrap_or_else(|| name.into()),
        _ => name.into(),
    };
    let supported = feature(op).map_or(m.wardrobe_ready, |f| m.gameplay.available(f));
    let can_use = supported
        && match op {
            Op::Body(_) | Op::BodyHold => m.body_actor.is_some(),
            _ => true,
        };
    let value = if !supported {
        m.tr("接口不可用", "Unavailable")
    } else if !can_use {
        m.tr("支持杰森和露西亚", "Jason and Lucia only")
    } else if on == Some(true)
        && feature(op).is_some_and(|f| m.gameplay.setting_status(f) != ActionResult::Applied)
    {
        let f = feature(op).unwrap();
        let (zh, en) = result_text(m.gameplay.setting_status(f), f);
        m.tr(zh, en)
    } else if on == Some(true) {
        m.tr("开启", "On")
    } else if on == Some(false) {
        m.tr("关闭", "Off")
    } else if let Op::Body(index) = op {
        if m.body_actor.is_some_and(|p| index == if p == 0 { m.prefs.body_jason } else { m.prefs.body_lucia }) {
            m.tr("当前", "Current")
        } else {
            m.tr("应用", "Apply")
        }
    } else {
        m.tr("执行", "Run")
    };
    (
        Row { name: label, value: value.into(), enabled: can_use || on == Some(true), on: on == Some(true) },
        m.tr(info.0, info.1).into(),
    )
}
pub(super) fn run(state: &mut State, base: usize, op: Op) -> Option<Choice> {
    if matches!(op, Op::Look(_) | Op::Wear(_)) {
        return avatar::run(state, base, op);
    }
    let m = &mut state.v3;
    if let Some(feature) = feature(op)
        && !m.gameplay.available(feature)
        && setting(m, op) != Some(true)
    {
        m.notice_result(key(op), ActionResult::Unavailable, feature);
        return None;
    }
    let p = &mut m.prefs;
    let mut ready = true;
    match op {
        Op::Doors => p.lock_doors = !p.lock_doors,
        Op::WeatherHold => {
            p.weather_hold = !p.weather_hold;
            if !p.weather_hold {
                p.weather_type = 0;
                m.weather_current = 0;
            }
        }
        Op::Hat => p.lock_hat = !p.lock_hat,
        Op::Glasses => p.lock_glasses = !p.lock_glasses,
        Op::BodyHold if m.body_actor.is_some() => p.body_lock = !p.body_lock,
        Op::Body(i) if i <= 4 => {
            if let Some(actor) = m.body_actor {
                if actor == 0 {
                    p.body_jason = i;
                } else {
                    p.body_lucia = i;
                }
                if i == 0 {
                    p.body_lock = false;
                }
            } else {
                ready = false;
            }
        }
        _ => ready = false,
    }
    if ready {
        m.save();
        m.revise();
        if let Some(on) = setting(m, op) {
            m.notice(
                format!("{}　{}", key(op).0, if on { "开启" } else { "关闭" }),
                format!("{}  {}", key(op).1, if on { "On" } else { "Off" }),
            );
        } else {
            m.notice("体型设置已提交", "Physique requested");
        }
    } else {
        m.notice("等待可操作的主角", "Waiting for a playable protagonist");
    }
    None
}
