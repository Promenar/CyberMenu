//! 目录预览从本地精简事实表读取。发放和生成继续使用已有入口。

const VEHICLES: &str = include_str!("../data/catalog-vehicles-v23.tsv");
const WEAPONS: &str = include_str!("../data/catalog-weapons-v23.tsv");
const ITEMS: &str = include_str!("../data/catalog-items-v23.tsv");

// Leonida Racing 的原厂车辆实录。登记费只取游戏扫描器读数。
const SCANNED_CARS: [(&str, u8, &str, Option<u32>); 5] = [
    ("EMERUS", 2, "rwd", Some(59_900)),
    ("FURIA", 2, "awd", Some(66_250)),
    ("TEMPESTA", 2, "awd", Some(38_750)),
    ("THRAX", 2, "awd", None),
    ("VITELLO", 2, "", Some(43_750)),
];

#[derive(Default)]
pub(super) struct Details {
    pub facts: Vec<(String, String)>,
    pub origin: String,
}

fn choose<'a>(english: bool, zh: &'a str, en: &'a str) -> &'a str {
    if english { en } else { zh }
}

fn fields<const N: usize>(line: &str) -> Option<[&str; N]> {
    let mut parts = line.split('\t');
    let mut values = [""; N];
    for value in &mut values {
        *value = parts.next()?;
    }
    parts.next().is_none().then_some(values)
}

fn data_lines(table: &str) -> impl Iterator<Item = &str> {
    table.lines().filter(|line| !line.is_empty() && !line.starts_with('#'))
}

fn id_matches(id: u32, key: &str) -> bool {
    id != 0 && u32::from_str_radix(key, 16).ok() == Some(id)
}

fn name_matches(name: &str, key: &str) -> bool {
    !key.is_empty() && key.eq_ignore_ascii_case(name.trim())
}

fn unique<'a>(mut rows: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let row = rows.next()?;
    rows.next().is_none().then_some(row)
}

impl Details {
    fn add(&mut self, english: bool, zh: &str, en: &str, value: &str) {
        if !value.is_empty() {
            self.facts.push((choose(english, zh, en).to_owned(), value.to_owned()));
        }
    }

    fn quantity(&mut self, english: bool, zh: &str, en: &str, value: &str, suffix: &str) {
        if !value.is_empty() {
            self.add(english, zh, en, &format!("{value}{suffix}"));
        }
    }

    fn rating(&mut self, english: bool, zh: &str, en: &str, value: &str) {
        if let Ok(value) = value.parse::<f32>() && value.is_finite() {
            self.add(english, zh, en, &format!("{value:.1}/10"));
        }
    }

    fn price(&mut self, english: bool, value: &str) {
        if let Ok(price) = value.parse::<u32>() {
            self.add(english, "单机现金目录价", "Story-mode cash list price", &format_money(price));
        }
    }
}

fn format_money(price: u32) -> String {
    let digits = price.to_string();
    let mut amount = String::from("$");
    for (index, digit) in digits.bytes().enumerate() {
        if index != 0 && (digits.len() - index).is_multiple_of(3) {
            amount.push(',');
        }
        amount.push(char::from(digit));
    }
    amount
}

fn vehicle_type(vehicle_type: &str, class: &str, english: bool) -> &'static str {
    let (zh, en) = match (vehicle_type, class) {
        ("BIKE", _) => ("摩托车", "Motorcycle"),
        ("BICYCLE", _) => ("自行车", "Bicycle"),
        ("QUADBIKE", _) => ("全地形四轮车", "Quad bike"),
        ("CANOE", _) => ("划艇", "Canoe"),
        ("BOAT", _) => ("船艇", "Boat"),
        ("PLANE", _) => ("飞机", "Plane"),
        ("HELI", _) => ("直升机", "Helicopter"),
        ("TRAIN_ENGINE", _) => ("列车机车", "Locomotive"),
        ("TRAIN", _) => ("轨道车辆", "Rail vehicle"),
        ("CAR", "UTILITY") => ("多用途车辆", "Utility vehicle"),
        ("CAR", "SEDAN") => ("轿车", "Sedan"),
        ("CAR", "PICKUP") => ("皮卡", "Pickup"),
        ("CAR", "SUV") => ("运动型多用途车", "SUV"),
        ("CAR", "MUSCLE") => ("肌肉车", "Muscle car"),
        ("CAR", "VAN") => ("厢式车", "Van"),
        ("CAR", "COUPE") => ("双门轿跑", "Coupe"),
        ("CAR", "SPORT") => ("跑车", "Sports car"),
        ("CAR", "SUPER") => ("超级跑车", "Supercar"),
        ("CAR", "COMMERCIAL") => ("商用车辆", "Commercial vehicle"),
        ("CAR", "INDUSTRIAL" | "INDUSTRIAL_VEHICLE") => ("工业车辆", "Industrial vehicle"),
        ("CAR", "SPORT_CLASSIC") => ("经典跑车", "Classic sports car"),
        ("CAR", "SERVICE") => ("服务车辆", "Service vehicle"),
        ("CAR", "OFF_ROAD") => ("越野车辆", "Off-road vehicle"),
        ("CAR", "MILITARY") => ("军用车辆", "Military vehicle"),
        ("CAR", "COMPACT") => ("紧凑型车", "Compact car"),
        ("CAR", "EMERGENCY") => ("应急车辆", "Emergency vehicle"),
        ("CAR", _) => ("汽车", "Automobile"),
        _ => ("", ""),
    };
    choose(english, zh, en)
}

pub(super) fn vehicle(model: &str, seats: Option<u8>, english: bool) -> Details {
    let mut details = Details::default();
    let row = data_lines(VEHICLES).find(|line| line.split_once('\t').is_some_and(|(key, _)| name_matches(model, key)));
    let values = row.and_then(fields::<12>);
    if let Some([_, kind, class, ..]) = values {
        details.add(english, "类型", "Type", vehicle_type(kind, class, english));
    }
    let scan = SCANNED_CARS.iter().find(|(code, ..)| name_matches(model, code));
    if let Some(value) = seats.or_else(|| scan.map(|entry| entry.1)) {
        details.add(english, "座位", "Seats", &value.to_string());
    }
    if seats.is_some() {
        details.origin = choose(english, "游戏原生座位", "Game-native seat count").into();
    }
    let Some([_, _, _, body, drive, mass, speed, acceleration, asphalt, off_road, strength, price]) = values else {
        return details;
    };
    details.add(english, "默认车身耐久", "Default body health", body);
    let drive = if drive.is_empty() { scan.map_or("", |entry| entry.2) } else { drive };
    let drivetrain = match drive {
        "fwd" => choose(english, "前轮驱动", "Front-wheel drive"),
        "rwd" => choose(english, "后轮驱动", "Rear-wheel drive"),
        "awd" => choose(english, "全轮驱动", "All-wheel drive"),
        _ => "",
    };
    details.add(english, "驱动", "Drive", drivetrain);
    details.quantity(english, "车辆质量", "Vehicle mass", mass, " kg");
    if let Some(registration) = scan.and_then(|entry| entry.3) {
        details.add(english, "参考登记费", "Registration estimate", &format_money(registration));
    }
    details.rating(english, "速度评分", "Speed rating", speed);
    details.rating(english, "加速评分", "Acceleration rating", acceleration);
    details.rating(english, "公路操控", "On-road handling", asphalt);
    details.rating(english, "越野操控", "Off-road handling", off_road);
    details.rating(english, "强度评分", "Strength rating", strength);
    details.price(english, price);
    let mut sources = vec!["DurtyFree"];
    if [speed, acceleration, asphalt, off_road, strength, price].iter().any(|value| !value.is_empty()) {
        sources.push("LeonidaPedia");
    }
    if scan.is_some() {
        sources.push("Leonida Racing");
    }
    if seats.is_some() {
        sources.push(choose(english, "游戏原生座位", "Game-native seat count"));
    }
    details.origin = sources.join(" · ");
    details
}

fn named_type(kind: &str, group: &str, english: bool) -> &'static str {
    let (zh, en) = match (kind, group) {
        (_, "group_pistol") => ("手枪", "Pistol"),
        (_, "group_smg") => ("冲锋枪", "Submachine gun"),
        (_, "group_rifle" | "group_autorifle") => ("步枪", "Rifle"),
        (_, "group_sniper") => ("狙击步枪", "Sniper rifle"),
        (_, "group_shotgun") => ("霰弹枪", "Shotgun"),
        (_, "group_melee") | ("melee", _) => ("近战武器", "Melee weapon"),
        (_, "group_thrown") => ("投掷武器", "Thrown weapon"),
        ("weapon", _) => ("武器", "Weapon"),
        ("sport", _) => ("运动用具", "Sports equipment"),
        ("ammo", _) => ("弹药", "Ammunition"),
        ("tool", _) => ("工具", "Tool"),
        ("consumable", _) => ("消耗品", "Consumable"),
        ("currency", _) => ("货币", "Currency"),
        ("document", _) => ("文档", "Document"),
        ("mission", _) => ("任务物品", "Mission item"),
        ("container", _) => ("容器", "Container"),
        ("commodity", _) => ("商品", "Commodity"),
        ("collectible", _) => ("收藏品", "Collectible"),
        ("valuable", _) => ("贵重物品", "Valuable"),
        _ => ("", ""),
    };
    choose(english, zh, en)
}

/// `item_type` 是目录的物品定义标识。它必须与同一规格的商店和进度标识同时相符，才可用数字查询。
pub(super) fn weapon(item_type: u32, name: &str, english: bool) -> Details {
    weapon_details(item_type, name, english, true)
}

fn weapon_details(item_type: u32, name: &str, english: bool, priced: bool) -> Details {
    let by_id = unique(data_lines(WEAPONS).filter(|line| line.split_once('\t').is_some_and(|(key, _)| id_matches(item_type, key))));
    let by_name = unique(data_lines(WEAPONS).filter(|line| line.split('\t').nth(1).is_some_and(|key| name_matches(name, key))));
    let mut details = Details::default();
    let row = match (by_id, by_name) {
        (Some(id), Some(named)) if id != named => return details,
        _ => by_id.or(by_name),
    };
    let Some([_, _, kind, group, damage, clip, range, damage_rating, accuracy, handling, price]) = row.and_then(fields::<11>) else {
        return details;
    };
    details.add(english, "类型", "Type", named_type(kind, group, english));
    details.add(english, "基础伤害", "Base damage", damage);
    details.add(english, "弹匣容量", "Magazine capacity", clip);
    details.quantity(english, "定义射程", "Defined range", range, " m");
    details.quantity(english, "伤害评分", "Damage rating", damage_rating, "/10");
    details.quantity(english, "精度评分", "Accuracy rating", accuracy, "/10");
    details.quantity(english, "操控评分", "Handling rating", handling, "/10");
    if priced { details.price(english, price); }
    details.origin = "DurtyFree · LeonidaPedia".into();
    details
}

pub(super) fn item(id: u32, name: &str, english: bool) -> Details {
    let by_id = unique(data_lines(ITEMS).filter(|line| line.split_once('\t').is_some_and(|(key, _)| id_matches(id, key))));
    let by_name = unique(data_lines(ITEMS).filter(|line| line.split('\t').nth(1).is_some_and(|key| name_matches(name, key))));
    let mut details = Details::default();
    let row = match (by_id, by_name) {
        (Some(id), Some(named)) if id != named => return details,
        _ => by_id.or(by_name),
    };
    let Some([_, _, kind, amount, price]) = row.and_then(fields::<5>) else {
        // 普通发放哈希不作为武器物品定义 ID；精确名称仍能核对游戏基础资料。
        return weapon_details(0, name, english, false);
    };
    details.add(english, "类型", "Type", named_type(kind, "", english));
    if by_id.is_some() {
        details.add(english, "每次购买数量", "Quantity per purchase", amount);
        details.price(english, price);
    }
    details.origin = "LeonidaPedia".into();
    details
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn fact<'a>(details: &'a Details, label: &str) -> Option<&'a str> {
        details.facts.iter().find(|(name, _)| name == label).map(|(_, value)| value.as_str())
    }

    #[test]
    fn scanner_facts_keep_native_seats_and_label_registration_cost() {
        let reference = vehicle("emerus", None, false);
        assert_eq!(fact(&reference, "座位"), Some("2"));
        assert_eq!(fact(&reference, "驱动"), Some("后轮驱动"));
        assert_eq!(fact(&reference, "参考登记费"), Some("$59,900"));
        assert_eq!(fact(&reference, "强度评分"), Some("3.0/10"));
        assert_eq!(fact(&vehicle("emerus", Some(3), false), "座位"), Some("3"));
        assert!(fact(&vehicle("thrax", None, false), "参考登记费").is_none());
    }

    #[test]
    fn includes_all_327_menu_vehicles_and_presents_native_seats() {
        let source = include_str!("../data/vehicle-categories.txt");
        let catalog: HashSet<_> = data_lines(source).map(|line| line.split_once('|').unwrap().1).collect();
        let models: HashSet<_> = data_lines(VEHICLES).map(|line| fields::<12>(line).unwrap()[0]).collect();
        assert_eq!(models.len(), 327);
        assert_eq!(models, catalog);
        assert!(models.iter().all(|model| fact(&vehicle(model, None, false), "类型").is_some()));
        let motorcycle = vehicle("FCR", Some(2), true);
        assert_eq!(fact(&motorcycle, "Type"), Some("Motorcycle"));
        assert_eq!(fact(&motorcycle, "Seats"), Some("2"));
        assert!(motorcycle.origin.contains("Game-native"));
    }

    #[test]
    fn preserves_unknown_values_without_inventing_facts() {
        assert!(vehicle("unknown", None, true).facts.is_empty());
        let unknown = vehicle("unknown", Some(3), false);
        assert_eq!(unknown.facts, [("座位".into(), "3".into())]);
        assert_eq!(fact(&vehicle("vitello", None, true), "Drive"), None);
        assert!(weapon(0, "Nipper", true).facts.is_empty());
        assert!(item(0xDEAD_BEEF, "unknown", true).facts.is_empty());
    }

    #[test]
    fn verifies_a_weapon_by_item_type_and_exact_game_name() {
        let id = 0xA0F6_D6A7;
        let by_id = weapon(id, "", true);
        let by_name = weapon(0, "Scorpio Nipper .38", true);
        assert_eq!(by_id.facts, by_name.facts);
        assert_eq!(fact(&by_id, "Type"), Some("Pistol"));
        assert_eq!(fact(&by_id, "Magazine capacity"), Some("8"));
        assert_eq!(fact(&by_id, "Story-mode cash list price"), Some("$550"));
        assert!(weapon(id, "Klose K17", true).facts.is_empty());
        assert!(weapon(0x8092_94A5, "", true).facts.is_empty());
    }

    #[test]
    fn keeps_item_class_and_list_price_on_exact_item_id() {
        let result = item(0x016F_1802, "ITEM 016F1802", false);
        assert_eq!(fact(&result, "类型"), Some("消耗品"));
        assert_eq!(fact(&result, "单机现金目录价"), Some("$1"));
        let weapon_name = item(0, "Scorpio Nipper .38", true);
        assert_eq!(fact(&weapon_name, "Magazine capacity"), Some("8"));
        assert_eq!(fact(&weapon_name, "Story-mode cash list price"), None);
    }
}
