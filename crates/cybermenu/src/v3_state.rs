#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_survives_even_when_switches_are_session_only() {
        let settings = Preferences {
            english: true,
            remember: false,
            switches: Switches { wanted: true, god: true, mandy: true, weather: true, ammo: true },
            ..Preferences::default()
        };
        let reopened = Preferences::decode(&settings.encode());
        assert!(reopened.english);
        assert_eq!(reopened.switches, Switches::default());
    }

    #[test]
    fn crew_auto_summon_defaults_off_and_persists_independently() {
        assert!(!Preferences::decode("").crew_auto_summon);
        for remember in [false, true] {
            let saved = Preferences { remember, crew_auto_summon: true, ..Preferences::default() };
            assert_eq!(Preferences::decode(&saved.encode()), saved);
        }
        assert!(!Preferences::decode("crew_auto_summon=0\n").crew_auto_summon);
        assert!(!Preferences::decode("crew_auto_summon=invalid\n").crew_auto_summon);
    }

    #[test]
    fn ammunition_migrates_off_and_round_trips_when_remembered() {
        let mut loaded = Preferences::decode("remember=1\nwanted=1\n");
        assert!(!loaded.switches.ammo && loaded.switches.wanted);
        loaded.switches.ammo = true;
        assert!(Preferences::decode(&loaded.encode()).switches.ammo);
        loaded.remember = false;
        assert!(!Preferences::decode(&loaded.encode()).switches.ammo);
    }

    #[test]
    fn mission_timer_switch_starts_off_and_follows_remember_setting() {
        assert!(!Preferences::decode("remember=1\n").freeze_mission_timer);
        let saved = Preferences::decode("remember=1\nfreeze_mission_timer=1\n");
        assert!(Preferences::decode(&saved.encode()).freeze_mission_timer);
        let session = Preferences { remember: false, ..saved };
        assert!(!Preferences::decode(&session.encode()).freeze_mission_timer);
    }

    #[test]
    fn police_response_persists_only_when_remembered() {
        assert_eq!(Preferences::decode("remember=1\n").police_response, 0);
        assert_eq!(Preferences::decode("remember=1\npolice_response=3\n").police_response, 0);
        let picked = Preferences::decode("remember=1\npolice_response=2\n");
        assert_eq!(Preferences::decode(&picked.encode()).police_response, 2);
        let session = Preferences { remember: false, ..picked };
        assert_eq!(Preferences::decode(&session.encode()).police_response, 0);
    }

    #[test]
    fn resource_switches_round_trip_only_when_remembered() {
        let old = Preferences::decode("remember=1\nwanted=1\n");
        let first = Preferences::decode("remember=1\nwanted=1\nunlimited_stamina=1\nunlimited_focus=0\n");
        let second = Preferences::decode("remember=1\nwanted=1\nunlimited_stamina=0\nunlimited_focus=1\n");
        assert_ne!(first, old);
        assert_ne!(second, old);
        assert_ne!(first, second);
        assert_eq!(Preferences::decode(&first.encode()), first);
        assert_eq!(Preferences::decode(&second.encode()), second);
        let disabled = Preferences { remember: false, ..second };
        assert_eq!(Preferences::decode(&disabled.encode()), Preferences::default());
    }

    #[test]
    fn saves_only_supported_toggles_and_handles_incomplete_files() {
        let initial = Preferences::decode("english=1\nremember=1\nwanted=1\nweather=invalid\nheal=1\n");
        assert!(initial.remember && initial.switches.wanted);
        assert!(!initial.switches.god && !initial.switches.mandy && !initial.switches.weather);
        assert_eq!(Preferences::decode(&initial.encode()), initial);
        assert!(Preferences::decode("wanted=1\n").switches == Switches::default());
    }

    #[test]
    fn vehicle_switches_round_trip_only_when_remembered() {
        let old = Preferences::decode("remember=1\nwanted=1\n");
        let vehicle = Preferences::decode("remember=1\nwanted=1\nvehicle_god=1\n");
        let nitrous = Preferences::decode("remember=1\nwanted=1\nunlimited_nitrous=1\n");
        assert_ne!(vehicle, old);
        assert_ne!(nitrous, old);
        assert_ne!(vehicle, nitrous);
        for prefs in [vehicle, nitrous] {
            assert_eq!(Preferences::decode(&prefs.encode()), prefs);
            assert_eq!(
                Preferences::decode(&Preferences { remember: false, ..prefs }.encode()),
                Preferences::default()
            );
        }
    }

    #[test]
    fn v22_locked_scene_preferences_round_trip() {
        let lines = [
            "lock_doors=1",
            "lock_hat=1",
            "lock_glasses=0",
            "weather_hold=1",
            "weather_type=4",
            "body_lock=1",
            "body_jason=1",
            "body_lucia=3",
        ];
        let decoded = Preferences::decode(&format!("remember=1\n{}\n", lines.join("\n")));
        for line in lines {
            assert!(decoded.encode().lines().any(|have| have == line), "{line}");
        }
    }

    #[test]
    fn v21_all_preferences_round_trip() {
        let fields = [
            "vehicle_complete=1",
            "vehicle_power=2",
            "no_ragdoll=1",
            "infinite_reserve=1",
            "noclip=1",
            "traffic=1",
            "pedestrians=2",
            "mandy_look=ABC1234501234DEF",
        ];
        let prefs = Preferences::decode(&format!("remember=1\n{}\n", fields.join("\n")));
        let saved = prefs.encode();
        for field in fields {
            assert!(saved.lines().any(|s| s == field), "{field}");
        }
        assert!(saved.contains("vehicle_god=1"));
        assert_eq!(Preferences::decode(&saved), prefs);
        assert_eq!(
            Preferences::decode(&Preferences { remember: false, ..prefs }.encode()),
            Preferences::default()
        );
        assert_eq!(Preferences::decode("vehicle_power=99\ntraffic=-1\n"), Preferences::default());
    }

    #[test]
    fn navigation_wraps_and_returns_to_the_current_category() {
        let mut nav = Navigation::default();
        assert!(!nav.back());
        assert_eq!(nav.category, None);
        assert_eq!(move_selection(0, false, 9), 8);
        assert_eq!(move_selection(8, true, 9), 0);
        nav.enter(3);
        assert_eq!(nav.category, Some(3));
        assert_eq!(nav.view, View::Section);
        nav.view = View::Extra(ExtraPage::NamedWeapons, 2);
        assert!(nav.back());
        assert_eq!(nav.view, View::Section);
        assert!(!nav.back());
        assert_eq!(nav.view, View::Section);
        assert_eq!(nav.category, Some(3));
    }

    #[test]
    fn esp_preferences_round_trip_and_migrate_legacy_files() {
        // 旧版 menu-v3.txt 缺少 v3.4 键或只含旧版 esp_civilians / esp_layers_v3 时，平滑迁移到 v3.4 默认配置
        let legacy = Preferences::decode(
            "remember=1\nwanted=1\nesp_theme=3\nesp_backend=1\nesp_civilians=2\nesp_veh_dwell=1\nesp_layers_v3=FF23\n",
        );
        assert!(!legacy.esp_enabled);
        assert_eq!(legacy.esp_theme, 0);
        assert_eq!(legacy.esp_reticle_mode, crate::esp_v1::RETICLE_MODE_ACTIVE_ONLY);
        assert_eq!(legacy.esp_reticle, crate::esp_v1::RETICLE_BRACKETS);
        assert_eq!(legacy.esp_anchor, crate::esp_v1::ANCHOR_TARGET);

        // 旧版单键 esp_reticle 无损迁移：0 -> 显示时机关闭+样式保留默认；2 -> 仅主动扫描+Kiroshi 光学环
        let from_legacy_off = Preferences::decode("remember=1\nesp_reticle=0\n");
        assert_eq!(from_legacy_off.esp_reticle_mode, crate::esp_v1::RETICLE_MODE_OFF);
        assert_eq!(from_legacy_off.esp_reticle, crate::esp_v1::RETICLE_BRACKETS);
        let from_legacy_kiroshi = Preferences::decode("remember=1\nesp_reticle=2\n");
        assert_eq!(from_legacy_kiroshi.esp_reticle_mode, crate::esp_v1::RETICLE_MODE_ACTIVE_ONLY);
        assert_eq!(from_legacy_kiroshi.esp_reticle, crate::esp_v1::RETICLE_KIROSHI);
        assert_eq!(legacy.esp_npc_mode, crate::esp_v1::ESP_FILTER_DOTS);
        assert_eq!(legacy.esp_veh_mode, crate::esp_v1::ESP_FILTER_OFF);
        assert_eq!(legacy.esp_snap, 0);
        assert_eq!(legacy.esp_veh_dwell, crate::esp_v1::VEH_SCAN_DWELL);
        assert_eq!(legacy.esp_sys_style, crate::esp_v1::SYS_STYLE_CORE);
        assert_eq!(legacy.esp_range, 2);
        assert_eq!(legacy.esp_opacity, 2);
        assert_eq!(legacy.esp_layers, crate::esp_v1::DEFAULT_LAYERS);

        // v3.3 图层配置自动补齐 v3.4 主角系统中枢与 HUD 通知接管，并保留用户其余自定义图层
        let from_v33 = Preferences::decode("esp_layers_v33=EA02\n");
        assert_ne!(from_v33.esp_layers & crate::esp_v1::LAYER_SYS_CORE, 0);
        assert_ne!(from_v33.esp_layers & crate::esp_v1::LAYER_HUD_NOTIFY, 0);
        assert_eq!(from_v33.esp_layers & crate::esp_v1::LAYER_COCKPIT, 0);

        // 记住开关时启用态与全部 v3.4 配置持久化；不记住开关时视觉配置保留，总开关复位关闭
        let custom = Preferences {
            remember: true,
            esp_enabled: true,
            esp_theme: 2,
            esp_reticle_mode: crate::esp_v1::RETICLE_MODE_ALWAYS,
            esp_reticle: crate::esp_v1::RETICLE_KIROSHI,
            esp_anchor: crate::esp_v1::ANCHOR_CORNER,
            esp_npc_mode: crate::esp_v1::ESP_FILTER_ALL,
            esp_veh_mode: crate::esp_v1::ESP_FILTER_THREATS,
            esp_snap: 3,
            esp_veh_dwell: crate::esp_v1::VEH_SCAN_DEEP,
            esp_sys_style: crate::esp_v1::SYS_STYLE_CHIP,
            esp_range: 4,
            esp_opacity: 1,
            esp_layers: crate::esp_v1::DEFAULT_LAYERS
                & !crate::esp_v1::LAYER_TARGET_SCAN
                & !crate::esp_v1::LAYER_COCKPIT,
            ..Preferences::default()
        };
        assert_eq!(Preferences::decode(&custom.encode()), custom);

        let session_only = Preferences { remember: false, ..custom };
        let reopened = Preferences::decode(&session_only.encode());
        assert!(!reopened.esp_enabled);
        assert_eq!(reopened.esp_theme, 2);
        assert_eq!(reopened.esp_reticle_mode, crate::esp_v1::RETICLE_MODE_ALWAYS);
        assert_eq!(reopened.esp_reticle, crate::esp_v1::RETICLE_KIROSHI);
        assert_eq!(reopened.esp_anchor, crate::esp_v1::ANCHOR_CORNER);
        assert_eq!(reopened.esp_npc_mode, crate::esp_v1::ESP_FILTER_ALL);
        assert_eq!(reopened.esp_veh_mode, crate::esp_v1::ESP_FILTER_THREATS);
        assert_eq!(reopened.esp_snap, 3);
        assert_eq!(reopened.esp_veh_dwell, crate::esp_v1::VEH_SCAN_DEEP);
        assert_eq!(reopened.esp_sys_style, crate::esp_v1::SYS_STYLE_CHIP);
        assert_eq!(reopened.esp_range, 4);
        assert_eq!(reopened.esp_opacity, 1);
        assert_eq!(reopened.esp_layers, custom.esp_layers);
    }

    #[test]
    fn v5_phase1_preferences_round_trip_and_respect_remember_flag() {
        let p = Preferences {
            remember: true,
            esp_city_hack: false,
            esp_city_filter: 2,
            esp_sonar_loot: 1,
            ar_gps_chevrons: true,
            x3gps_smart: true,
            open_all_doors: true,
            sprint_indoors: true,
            open_carry: true,
            ..Preferences::default()
        };
        let rt = Preferences::decode(&p.encode());
        assert_eq!(rt, p);

        let session = Preferences { remember: false, ..p };
        let rt_sess = Preferences::decode(&session.encode());
        // 视觉与扫描偏好不受 remember 重置，玩法型开关在 remember=false 时复位为关闭
        assert!(!rt_sess.esp_city_hack);
        assert_eq!(rt_sess.esp_city_filter, 2);
        assert_eq!(rt_sess.esp_sonar_loot, 1);
        assert!(!rt_sess.ar_gps_chevrons);
        assert!(!rt_sess.x3gps_smart);
        assert!(!rt_sess.open_all_doors);
        assert!(!rt_sess.sprint_indoors);
        assert!(!rt_sess.open_carry);
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ExtraPage {
    NpcHistory,
    Locked,
    Favorites,
    Saved(usize),
    Remove(usize),
    Checking,
    Cash,
    Weather,
    Body,
    Wardrobe,
    ModelLooks,
    Clothing,
    ClothesGroup(u8),
    NamedWeapons,
    Loadouts,
    VehicleCatalog,
    VehicleGroup(usize),
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum View {
    #[default]
    Section,
    Extra(ExtraPage, usize),
}

#[derive(Default)]
pub(super) struct Navigation {
    pub category: Option<usize>,
    pub view: View,
}

impl Navigation {
    pub fn enter(&mut self, category: usize) {
        self.category = Some(category);
        self.view = View::Section;
    }

    pub fn back(&mut self) -> bool {
        self.view = match self.view {
            View::Section => return false,
            View::Extra(ExtraPage::ClothesGroup(group), _) => {
                View::Extra(ExtraPage::Clothing, usize::from(group))
            }
            View::Extra(ExtraPage::Clothing | ExtraPage::ModelLooks, _) => View::Extra(ExtraPage::Wardrobe, 0),
            View::Extra(ExtraPage::Saved(i), _) => View::Extra(ExtraPage::Favorites, i),
            View::Extra(ExtraPage::Remove(i), _) => View::Extra(ExtraPage::Saved(i), 2),
            View::Extra(ExtraPage::VehicleGroup(index), _) => View::Extra(ExtraPage::VehicleCatalog, index),
            View::Extra(_, _) => View::Section,
        };
        true
    }
}

pub(super) fn move_selection(picked: usize, forward: bool, count: usize) -> usize {
    let picked = picked.min(count - 1);
    (picked + if forward { 1 } else { count - 1 }) % count
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct Switches {
    pub wanted: bool,
    pub god: bool,
    pub mandy: bool,
    pub weather: bool,
    pub ammo: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Preferences {
    pub english: bool,
    pub remember: bool,
    pub menu_theme: u8,
    pub catalog_grid: bool,
    pub crew_auto_summon: bool,
    pub police_response: u8,
    pub switches: Switches,
    pub unlimited_stamina: bool,
    pub unlimited_focus: bool,
    pub freeze_mission_timer: bool,
    pub vehicle_god: bool,
    pub unlimited_nitrous: bool,
    pub vehicle_complete: bool,
    pub no_ragdoll: bool,
    pub infinite_reserve: bool,
    pub noclip: bool,
    pub vehicle_power: u8,
    pub traffic: u8,
    pub pedestrians: u8,
    pub mandy_look: u64,
    pub body_lock: bool,
    pub weather_hold: bool,
    pub lock_glasses: bool,
    pub lock_hat: bool,
    pub lock_doors: bool,
    pub body_lucia: u8,
    pub body_jason: u8,
    pub weather_type: u8,
    pub esp_enabled: bool,
    pub esp_theme: u8,
    pub esp_reticle_mode: u8,
    pub esp_reticle: u8,
    pub esp_anchor: u8,
    pub esp_npc_mode: u8,
    pub esp_veh_mode: u8,
    pub esp_snap: u8,
    pub esp_veh_dwell: u8,
    pub esp_sys_style: u8,
    pub esp_range: u8,
    pub esp_opacity: u8,
    pub esp_layers: u32,
    // 义眼扫描与战斗义体配置（默认向后兼容旧版 menu-v3.txt）
    pub esp_scan_mode: u8,
    pub esp_focus_scale: u8,
    pub esp_scanner_hold: bool,
    pub esp_cyberdeck: bool,
    pub esp_aimbot_mode: u8,
    pub esp_aimbot_smooth: u8,
    pub esp_aimbot_fov: u8,
    pub esp_aimbot_filter: u8,
    pub esp_blackwall_filter: u8,
    pub esp_parry_mode: u8,
    // CyberMenu v5.0 Phase 1 配置
    pub esp_city_hack: bool,
    pub esp_city_filter: u8,
    pub esp_sonar_loot: u8,
    pub ar_gps_chevrons: bool,
    pub x3gps_smart: bool,
    pub open_all_doors: bool,
    pub sprint_indoors: bool,
    pub open_carry: bool,
    // CyberMenu v5.0 Phases 2-4 配置
    pub veh_auto_strip: bool,
    pub dual_wield: bool,
    pub driveby_any: bool,
    pub perfect_aim: bool,
    pub dive_shoot: bool,
    pub dive_style_roll: bool,
    pub dive_slomo: u8,
    pub hostage_shield: bool,
    pub prone_restored: bool,
    pub dir_movement: bool,
    pub euphoria_highfall: bool,
    pub ragdoll_demand: u8,
    pub cyber_grapple: bool,
    pub cyber_superman: bool,
    pub cyber_heat_vision: u8,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            english: false,
            remember: false,
            menu_theme: crate::menu_d2d::THEME_VISOR,
            catalog_grid: false,
            crew_auto_summon: false,
            police_response: 0,
            switches: Switches::default(),
            unlimited_stamina: false,
            unlimited_focus: false,
            freeze_mission_timer: false,
            vehicle_god: false,
            unlimited_nitrous: false,
            vehicle_complete: false,
            no_ragdoll: false,
            infinite_reserve: false,
            noclip: false,
            vehicle_power: 0,
            traffic: 0,
            pedestrians: 0,
            mandy_look: 0,
            body_lock: false,
            weather_hold: false,
            lock_glasses: false,
            lock_hat: false,
            lock_doors: false,
            body_lucia: 0,
            body_jason: 0,
            weather_type: 0,
            esp_enabled: false,
            esp_theme: 0,
            esp_reticle_mode: crate::esp_v1::RETICLE_MODE_ACTIVE_ONLY,
            esp_reticle: crate::esp_v1::RETICLE_BRACKETS,
            esp_anchor: crate::esp_v1::ANCHOR_TARGET,
            esp_npc_mode: crate::esp_v1::ESP_FILTER_DOTS,
            esp_veh_mode: crate::esp_v1::ESP_FILTER_OFF,
            esp_snap: 0,
            esp_veh_dwell: crate::esp_v1::VEH_SCAN_DWELL,
            esp_sys_style: crate::esp_v1::SYS_STYLE_CORE,
            esp_range: 2,
            esp_opacity: 2,
            esp_layers: crate::esp_v1::DEFAULT_LAYERS,
            esp_scan_mode: crate::esp_v1::SCAN_MODE_PASSIVE,
            esp_focus_scale: 0,
            esp_scanner_hold: false,
            esp_cyberdeck: true,
            esp_aimbot_mode: crate::esp_v1::AIM_OFF,
            esp_aimbot_smooth: crate::esp_v1::AIM_SMOOTH_TACTICAL,
            esp_aimbot_fov: crate::esp_v1::AIM_FOV_STD,
            esp_aimbot_filter: crate::esp_v1::AIM_FILTER_THREATS,
            esp_blackwall_filter: crate::esp_v1::AIM_FILTER_THREATS,
            esp_parry_mode: crate::esp_v1::PARRY_OFF,
            esp_city_hack: true,
            esp_city_filter: 0,
            esp_sonar_loot: 0,
            ar_gps_chevrons: false,
            x3gps_smart: false,
            open_all_doors: false,
            sprint_indoors: false,
            open_carry: false,
            veh_auto_strip: false,
            dual_wield: false,
            driveby_any: false,
            perfect_aim: false,
            dive_shoot: false,
            dive_style_roll: false,
            dive_slomo: 2,
            hostage_shield: false,
            prone_restored: false,
            dir_movement: false,
            euphoria_highfall: false,
            ragdoll_demand: 0,
            cyber_grapple: false,
            cyber_superman: false,
            cyber_heat_vision: 0,
        }
    }
}

impl Preferences {
    pub fn decode(text: &str) -> Self {
        let mut value = Self::default();
        let mut has_v36_scan_mode = false;
        let mut has_reticle_mode = false;
        let mut legacy_reticle_raw: Option<u8> = None;
        let mut legacy_v35_scan_mode: Option<u8> = None;
        let mut legacy_scan_mode: Option<u8> = None;
        let mut legacy_layers_seen = false;
        for (name, setting) in text.lines().filter_map(|line| line.split_once('=')) {
            let level = setting.trim().parse::<u8>().ok().filter(|v| *v <= 2).unwrap_or(0);
            match name.trim() {
                "weather_type" | "body_jason" | "body_lucia" => {
                    let parsed = setting.trim().parse::<u8>().unwrap_or_default();
                    match name.trim() {
                        "weather_type" => value.weather_type = if parsed <= 5 { parsed } else { 0 },
                        "body_jason" => value.body_jason = if parsed <= 4 { parsed } else { 0 },
                        _ => value.body_lucia = if parsed <= 4 { parsed } else { 0 },
                    }
                    continue;
                }
                "mandy_look" => {
                    if setting.len() == 16 && setting.bytes().all(|b| b.is_ascii_hexdigit()) {
                        value.mandy_look = u64::from_str_radix(setting, 16).unwrap_or(0);
                    }
                    continue;
                }
                "police_response" => {
                    value.police_response = level;
                    continue;
                }
                "vehicle_power" => {
                    value.vehicle_power = level;
                    continue;
                }
                "traffic" => {
                    value.traffic = level;
                    continue;
                }
                "pedestrians" => {
                    value.pedestrians = level;
                    continue;
                }
                "esp_style" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>()
                        && parsed <= 3
                    {
                        value.esp_theme = parsed;
                    }
                    continue;
                }
                "menu_theme" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>()
                        && parsed <= 2
                    {
                        value.menu_theme = parsed;
                    }
                    continue;
                }
                "esp_reticle_mode" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>()
                        && parsed <= 2
                    {
                        value.esp_reticle_mode = parsed;
                        has_reticle_mode = true;
                    }
                    continue;
                }
                "esp_reticle" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>()
                        && parsed <= 3
                    {
                        legacy_reticle_raw = Some(parsed);
                        if parsed >= 1 {
                            value.esp_reticle = parsed;
                        }
                    }
                    continue;
                }
                "esp_anchor" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>()
                        && parsed <= 2
                    {
                        value.esp_anchor = parsed;
                    }
                    continue;
                }
                "esp_npc_mode" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>()
                        && parsed <= 3
                    {
                        value.esp_npc_mode = parsed;
                    }
                    continue;
                }
                "esp_veh_mode" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>()
                        && parsed <= 3
                    {
                        value.esp_veh_mode = parsed;
                    }
                    continue;
                }
                "esp_snap_v34" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>()
                        && parsed <= 3
                    {
                        value.esp_snap = parsed;
                    }
                    continue;
                }
                "esp_veh_scan" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>()
                        && parsed <= 3
                    {
                        value.esp_veh_dwell = parsed;
                    }
                    continue;
                }
                "esp_sys_style" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>()
                        && parsed <= 2
                    {
                        value.esp_sys_style = parsed;
                    }
                    continue;
                }
                "esp_range" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>()
                        && parsed <= 4
                    {
                        value.esp_range = parsed;
                    }
                    continue;
                }
                "esp_opacity" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>()
                        && parsed <= 3
                    {
                        value.esp_opacity = parsed;
                    }
                    continue;
                }
                "esp_layers_v34" => {
                    if let Ok(parsed) = u32::from_str_radix(setting.trim(), 16) {
                        value.esp_layers = parsed & crate::esp_v1::ALL_LAYER_BITS;
                        legacy_layers_seen = true;
                    }
                    continue;
                }
                "esp_layers_v33" => {
                    if let Ok(parsed) = u32::from_str_radix(setting.trim(), 16) {
                        value.esp_layers = (parsed
                            | crate::esp_v1::LAYER_SYS_CORE
                            | crate::esp_v1::LAYER_HUD_NOTIFY)
                            & crate::esp_v1::ALL_LAYER_BITS;
                        legacy_layers_seen = true;
                    }
                    continue;
                }
                "esp_scan_mode_v36" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>() && parsed <= 2 {
                        value.esp_scan_mode = parsed;
                        has_v36_scan_mode = true;
                    }
                    continue;
                }
                "esp_scan_mode_v35" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>() && parsed <= 3 {
                        legacy_v35_scan_mode = Some(parsed);
                    }
                    continue;
                }
                "esp_scan_mode" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>() && parsed <= 2 {
                        legacy_scan_mode = Some(parsed);
                    }
                    continue;
                }
                "esp_focus_scale" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>() && parsed <= 6 {
                        value.esp_focus_scale = parsed;
                    }
                    continue;
                }
                // 自瞄已临时下线：读取旧配置行时平滑忽略并强制保持关闭
                "esp_aimbot_mode" | "esp_aimbot_smooth" | "esp_aimbot_fov" | "esp_aimbot_filter" => {
                    continue;
                }
                "esp_blackwall_filter" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>() && parsed <= 1 {
                        value.esp_blackwall_filter = parsed;
                    }
                    continue;
                }
                "esp_parry_mode" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>() && parsed <= 3 {
                        value.esp_parry_mode = parsed;
                    }
                    continue;
                }
                "esp_city_filter" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>() && parsed <= 2 {
                        value.esp_city_filter = parsed;
                    }
                    continue;
                }
                "esp_sonar_loot" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>() && parsed <= 3 {
                        value.esp_sonar_loot = parsed;
                    }
                    continue;
                }
                "dive_slomo" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>() && parsed <= 2 {
                        value.dive_slomo = parsed;
                    }
                    continue;
                }
                "ragdoll_demand" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>() && parsed <= 4 {
                        value.ragdoll_demand = parsed;
                    }
                    continue;
                }
                "cyber_heat_vision" => {
                    if let Ok(parsed) = setting.trim().parse::<u8>() && parsed <= 3 {
                        value.cyber_heat_vision = parsed;
                    }
                    continue;
                }
                "esp_snap" | "esp_backend" | "esp_layers" | "esp_layers_v3" | "esp_civilians" | "esp_veh_dwell" => {
                    continue;
                }
                _ => {}
            }
            let enabled = match setting.trim() {
                "0" => false,
                "1" => true,
                _ => continue,
            };
            match name.trim() {
                "lock_doors" => value.lock_doors = enabled,
                "lock_hat" => value.lock_hat = enabled,
                "lock_glasses" => value.lock_glasses = enabled,
                "weather_hold" => value.weather_hold = enabled,
                "body_lock" => value.body_lock = enabled,
                "english" => value.english = enabled,
                "catalog_grid" => value.catalog_grid = enabled,
                "crew_auto_summon" => value.crew_auto_summon = enabled,
                "remember" => value.remember = enabled,
                "wanted" => value.switches.wanted = enabled,
                "god" => value.switches.god = enabled,
                "mandy" => value.switches.mandy = enabled,
                "weather" => value.switches.weather = enabled,
                "ammo" => value.switches.ammo = enabled,
                "unlimited_stamina" => value.unlimited_stamina = enabled,
                "unlimited_focus" => value.unlimited_focus = enabled,
                "freeze_mission_timer" => value.freeze_mission_timer = enabled,
                "vehicle_god" => value.vehicle_god = enabled,
                "vehicle_complete" => value.vehicle_complete = enabled,
                "no_ragdoll" => value.no_ragdoll = enabled,
                "infinite_reserve" => value.infinite_reserve = enabled,
                "noclip" => value.noclip = enabled,
                "unlimited_nitrous" => value.unlimited_nitrous = enabled,
                "esp_enabled" => value.esp_enabled = enabled,
                "esp_scanner_hold" => value.esp_scanner_hold = enabled,
                "esp_cyberdeck" => value.esp_cyberdeck = enabled,
                "esp_city_hack" => value.esp_city_hack = enabled,
                "ar_gps_chevrons" => value.ar_gps_chevrons = enabled,
                "x3gps_smart" => value.x3gps_smart = enabled,
                "open_all_doors" => value.open_all_doors = enabled,
                "sprint_indoors" => value.sprint_indoors = enabled,
                "open_carry" => value.open_carry = enabled,
                "veh_auto_strip" => value.veh_auto_strip = enabled,
                "dual_wield" => value.dual_wield = enabled,
                "driveby_any" => value.driveby_any = enabled,
                "perfect_aim" => value.perfect_aim = enabled,
                "dive_shoot" => value.dive_shoot = enabled,
                "dive_style_roll" => value.dive_style_roll = enabled,
                "hostage_shield" => value.hostage_shield = enabled,
                "prone_restored" => value.prone_restored = enabled,
                "dir_movement" => value.dir_movement = enabled,
                "euphoria_highfall" => value.euphoria_highfall = enabled,
                "cyber_grapple" => value.cyber_grapple = enabled,
                "cyber_superman" => value.cyber_superman = enabled,
                "esp_ram_infinite" => {}
                _ => {}
            }
        }
        if !has_v36_scan_mode {
            if let Some(v35) = legacy_v35_scan_mode {
                value.esp_scan_mode = match v35 {
                    0 => crate::esp_v1::SCAN_MODE_OFF,
                    1 => crate::esp_v1::SCAN_MODE_ACTIVE,
                    _ => crate::esp_v1::SCAN_MODE_PASSIVE,
                };
            } else {
                let legacy_card_off = legacy_layers_seen && (value.esp_layers & crate::esp_v1::LAYER_TARGET_SCAN == 0);
                value.esp_scan_mode = match (legacy_scan_mode, legacy_card_off) {
                    (Some(0), true) => crate::esp_v1::SCAN_MODE_OFF,
                    (Some(1), _) | (Some(2), true) | (None, true) => crate::esp_v1::SCAN_MODE_ACTIVE,
                    _ => crate::esp_v1::SCAN_MODE_PASSIVE,
                };
            }
        }
        if !has_reticle_mode
            && let Some(raw) = legacy_reticle_raw
        {
            if raw == crate::esp_v1::RETICLE_OFF {
                value.esp_reticle_mode = crate::esp_v1::RETICLE_MODE_OFF;
                value.esp_reticle = crate::esp_v1::RETICLE_BRACKETS;
            } else {
                value.esp_reticle_mode = crate::esp_v1::RETICLE_MODE_ACTIVE_ONLY;
                value.esp_reticle = raw.clamp(1, 3);
            }
        }
        if value.esp_reticle == 0 || value.esp_reticle > 3 {
            value.esp_reticle = crate::esp_v1::RETICLE_BRACKETS;
        }
        if !value.remember {
            return Self {
                english: value.english,
                menu_theme: value.menu_theme,
                catalog_grid: value.catalog_grid,
                crew_auto_summon: value.crew_auto_summon,
                esp_theme: value.esp_theme,
                esp_reticle_mode: value.esp_reticle_mode,
                esp_reticle: value.esp_reticle,
                esp_anchor: value.esp_anchor,
                esp_npc_mode: value.esp_npc_mode,
                esp_veh_mode: value.esp_veh_mode,
                esp_snap: value.esp_snap,
                esp_veh_dwell: value.esp_veh_dwell,
                esp_sys_style: value.esp_sys_style,
                esp_range: value.esp_range,
                esp_opacity: value.esp_opacity,
                esp_layers: value.esp_layers,
                esp_scan_mode: value.esp_scan_mode,
                esp_focus_scale: value.esp_focus_scale,
                esp_scanner_hold: value.esp_scanner_hold,
                esp_cyberdeck: value.esp_cyberdeck,
                esp_aimbot_smooth: value.esp_aimbot_smooth,
                esp_aimbot_fov: value.esp_aimbot_fov,
                esp_aimbot_filter: value.esp_aimbot_filter,
                esp_blackwall_filter: value.esp_blackwall_filter,
                esp_city_hack: value.esp_city_hack,
                esp_city_filter: value.esp_city_filter,
                esp_sonar_loot: value.esp_sonar_loot,
                dive_style_roll: value.dive_style_roll,
                dive_slomo: value.dive_slomo,
                ragdoll_demand: value.ragdoll_demand,
                cyber_heat_vision: value.cyber_heat_vision,
                ..Default::default()
            };
        }
        if value.cyber_superman && value.cyber_grapple {
            value.cyber_grapple = false;
        }
        value.vehicle_god |= value.vehicle_complete;
        value
    }

    pub fn encode(self) -> String {
        let toggles = if self.remember { self.switches } else { Switches::default() };
        format!(
            "english={}\nremember={}\nmenu_theme={}\ncatalog_grid={}\ncrew_auto_summon={}\npolice_response={}\nwanted={}\ngod={}\nmandy={}\nweather={}\nammo={}\nunlimited_stamina={}\nunlimited_focus={}\nfreeze_mission_timer={}\nvehicle_god={}\nunlimited_nitrous={}\nvehicle_complete={}\nno_ragdoll={}\ninfinite_reserve={}\nnoclip={}\nvehicle_power={}\ntraffic={}\npedestrians={}\nmandy_look={:016X}\nlock_doors={}\nlock_hat={}\nlock_glasses={}\nweather_hold={}\nweather_type={}\nbody_lock={}\nbody_jason={}\nbody_lucia={}\nesp_enabled={}\nesp_style={}\nesp_reticle_mode={}\nesp_reticle={}\nesp_anchor={}\nesp_npc_mode={}\nesp_veh_mode={}\nesp_snap_v34={}\nesp_veh_scan={}\nesp_sys_style={}\nesp_range={}\nesp_opacity={}\nesp_layers_v34={:05X}\nesp_scan_mode_v36={}\nesp_focus_scale={}\nesp_scanner_hold={}\nesp_cyberdeck={}\nesp_aimbot_mode={}\nesp_aimbot_smooth={}\nesp_aimbot_fov={}\nesp_aimbot_filter={}\nesp_blackwall_filter={}\nesp_parry_mode={}\nesp_city_hack={}\nesp_city_filter={}\nesp_sonar_loot={}\nar_gps_chevrons={}\nx3gps_smart={}\nopen_all_doors={}\nsprint_indoors={}\nopen_carry={}\nveh_auto_strip={}\ndual_wield={}\ndriveby_any={}\nperfect_aim={}\ndive_shoot={}\ndive_style_roll={}\ndive_slomo={}\nhostage_shield={}\nprone_restored={}\ndir_movement={}\neuphoria_highfall={}\nragdoll_demand={}\ncyber_grapple={}\ncyber_superman={}\ncyber_heat_vision={}\n",
            u8::from(self.english),
            u8::from(self.remember),
            self.menu_theme.min(2),
            u8::from(self.catalog_grid),
            u8::from(self.crew_auto_summon),
            if self.remember { self.police_response.min(2) } else { 0 },
            u8::from(toggles.wanted),
            u8::from(toggles.god),
            u8::from(toggles.mandy),
            u8::from(toggles.weather),
            u8::from(toggles.ammo),
            u8::from(self.remember && self.unlimited_stamina),
            u8::from(self.remember && self.unlimited_focus),
            u8::from(self.remember && self.freeze_mission_timer),
            u8::from(self.remember && self.vehicle_god),
            u8::from(self.remember && self.unlimited_nitrous),
            u8::from(self.remember && self.vehicle_complete),
            u8::from(self.remember && self.no_ragdoll),
            u8::from(self.remember && self.infinite_reserve),
            u8::from(self.remember && self.noclip),
            if self.remember { self.vehicle_power.min(2) } else { 0 },
            if self.remember { self.traffic.min(2) } else { 0 },
            if self.remember { self.pedestrians.min(2) } else { 0 },
            if self.remember { self.mandy_look } else { 0 },
            u8::from(self.remember && self.lock_doors),
            u8::from(self.remember && self.lock_hat),
            u8::from(self.remember && self.lock_glasses),
            u8::from(self.remember && self.weather_hold),
            if self.remember && self.weather_hold { self.weather_type.min(5) } else { 0 },
            u8::from(self.remember && self.body_lock),
            if self.remember { self.body_jason.min(4) } else { 0 },
            if self.remember { self.body_lucia.min(4) } else { 0 },
            u8::from(self.remember && self.esp_enabled),
            self.esp_theme.min(3),
            self.esp_reticle_mode.min(2),
            self.esp_reticle.clamp(1, 3),
            self.esp_anchor.min(2),
            self.esp_npc_mode.min(3),
            self.esp_veh_mode.min(3),
            self.esp_snap.min(3),
            self.esp_veh_dwell.min(3),
            self.esp_sys_style.min(2),
            self.esp_range.min(4),
            self.esp_opacity.min(3),
            self.esp_layers & crate::esp_v1::ALL_LAYER_BITS,
            self.esp_scan_mode.min(2),
            self.esp_focus_scale.min(6),
            u8::from(self.esp_scanner_hold),
            u8::from(self.esp_cyberdeck),
            0u8, // esp_aimbot_mode: 自瞄已临时下线，恒写 0
            crate::esp_v1::AIM_SMOOTH_TACTICAL,
            crate::esp_v1::AIM_FOV_STD,
            crate::esp_v1::AIM_FILTER_THREATS,
            self.esp_blackwall_filter.min(1),
            if self.remember { self.esp_parry_mode.min(3) } else { 0 },
            u8::from(self.esp_city_hack),
            self.esp_city_filter.min(2),
            self.esp_sonar_loot.min(3),
            u8::from(self.remember && self.ar_gps_chevrons),
            u8::from(self.remember && self.x3gps_smart),
            u8::from(self.remember && self.open_all_doors),
            u8::from(self.remember && self.sprint_indoors),
            u8::from(self.remember && self.open_carry),
            u8::from(self.remember && self.veh_auto_strip),
            u8::from(self.remember && self.dual_wield),
            u8::from(self.remember && self.driveby_any),
            u8::from(self.remember && self.perfect_aim),
            u8::from(self.remember && self.dive_shoot),
            u8::from(self.dive_style_roll),
            self.dive_slomo.min(2),
            u8::from(self.remember && self.hostage_shield),
            u8::from(self.remember && self.prone_restored),
            u8::from(self.remember && self.dir_movement),
            u8::from(self.remember && self.euphoria_highfall),
            self.ragdoll_demand.min(4),
            u8::from(self.remember && self.cyber_grapple && !self.cyber_superman),
            u8::from(self.remember && self.cyber_superman),
            self.cyber_heat_vision.min(3),
        )
    }
}

#[cfg(test)]
mod v35_prefs_tests {
    use super::*;

    #[test]
    fn preferences_roundtrip_preserves_esp_v36_and_migrates_legacy() {
        let legacy = Preferences::decode("english=0\nremember=1\nesp_enabled=1\n");
        assert_eq!(legacy.esp_scan_mode, crate::esp_v1::SCAN_MODE_PASSIVE);
        assert_eq!(legacy.esp_focus_scale, 0);
        assert!(!legacy.esp_scanner_hold);
        assert!(legacy.esp_cyberdeck);
        assert_eq!(legacy.esp_aimbot_mode, crate::esp_v1::AIM_OFF);
        assert_eq!(legacy.esp_parry_mode, crate::esp_v1::PARRY_OFF);

        // v3.5 旧档位迁移：0->关闭，1->主动扫描，2/3->被动扫描
        assert_eq!(Preferences::decode("esp_scan_mode_v35=0\n").esp_scan_mode, crate::esp_v1::SCAN_MODE_OFF);
        assert_eq!(Preferences::decode("esp_scan_mode_v35=1\n").esp_scan_mode, crate::esp_v1::SCAN_MODE_ACTIVE);
        assert_eq!(Preferences::decode("esp_scan_mode_v35=2\n").esp_scan_mode, crate::esp_v1::SCAN_MODE_PASSIVE);
        assert_eq!(Preferences::decode("esp_scan_mode_v35=3\n").esp_scan_mode, crate::esp_v1::SCAN_MODE_PASSIVE);

        let migrated_active = Preferences::decode("esp_layers_v34=3F202\nesp_scan_mode=2\n");
        assert_eq!(migrated_active.esp_scan_mode, crate::esp_v1::SCAN_MODE_ACTIVE);
        let migrated_off = Preferences::decode("esp_layers_v34=3F202\nesp_scan_mode=0\n");
        assert_eq!(migrated_off.esp_scan_mode, crate::esp_v1::SCAN_MODE_OFF);

        // 自瞄临时下线：即便历史配置含 esp_aimbot_mode=3 也必须强制解码为 AIM_OFF
        let offline_aim = Preferences::decode("remember=1\nesp_aimbot_mode=3\nesp_aimbot_fov=2\n");
        assert_eq!(offline_aim.esp_aimbot_mode, crate::esp_v1::AIM_OFF);

        let custom = Preferences {
            remember: true,
            esp_enabled: true,
            esp_scan_mode: crate::esp_v1::SCAN_MODE_ACTIVE,
            esp_focus_scale: 3,
            esp_scanner_hold: true,
            esp_cyberdeck: false,
            esp_blackwall_filter: crate::esp_v1::AIM_FILTER_ALL,
            esp_parry_mode: crate::esp_v1::PARRY_COUNTER,
            ..Default::default()
        };
        let encoded = custom.encode();
        let decoded = Preferences::decode(&encoded);
        assert_eq!(decoded.esp_scan_mode, custom.esp_scan_mode);
        assert_eq!(decoded.esp_focus_scale, custom.esp_focus_scale);
        assert_eq!(decoded.esp_scanner_hold, custom.esp_scanner_hold);
        assert_eq!(decoded.esp_cyberdeck, custom.esp_cyberdeck);
        assert_eq!(decoded.esp_aimbot_mode, crate::esp_v1::AIM_OFF);
        assert_eq!(decoded.esp_blackwall_filter, custom.esp_blackwall_filter);
        assert_eq!(decoded.esp_parry_mode, custom.esp_parry_mode);
    }

    #[test]
    fn menu_theme_persists_independently_of_remember_and_clamps_invalid() {
        assert_eq!(Preferences::default().menu_theme, crate::menu_d2d::THEME_VISOR);
        assert_eq!(Preferences::decode("english=0\nremember=0\n").menu_theme, crate::menu_d2d::THEME_VISOR);
        assert_eq!(Preferences::decode("menu_theme=99\n").menu_theme, crate::menu_d2d::THEME_VISOR);

        for theme in [
            crate::menu_d2d::THEME_OBSIDIAN,
            crate::menu_d2d::THEME_VICE,
            crate::menu_d2d::THEME_VISOR,
        ] {
            let p = Preferences { remember: false, menu_theme: theme, ..Default::default() };
            let encoded = p.encode();
            let decoded = Preferences::decode(&encoded);
            assert_eq!(decoded.menu_theme, theme);
        }
    }

    #[test]
    fn v5_phase234_preferences_round_trip_and_exclusion() {
        let p = Preferences {
            remember: true,
            veh_auto_strip: true,
            dual_wield: true,
            driveby_any: true,
            perfect_aim: true,
            dive_shoot: true,
            dive_style_roll: true,
            dive_slomo: 1,
            hostage_shield: true,
            prone_restored: true,
            dir_movement: true,
            euphoria_highfall: true,
            ragdoll_demand: 3,
            cyber_grapple: false,
            cyber_superman: true,
            cyber_heat_vision: 2,
            ..Default::default()
        };
        assert_eq!(Preferences::decode(&p.encode()), p);
        // 互斥保护：同时写 grapple=1 和 superman=1 时 superman 优先并关闭 grapple
        let conflict = Preferences::decode("remember=1\ncyber_grapple=1\ncyber_superman=1\n");
        assert!(conflict.cyber_superman && !conflict.cyber_grapple);
        // 不记住开关时模式选项保留，功能开关复位关闭
        let session = Preferences { remember: false, ..p };
        let reopened = Preferences::decode(&session.encode());
        assert!(!reopened.dual_wield && !reopened.dive_shoot && !reopened.cyber_superman);
        assert_eq!(reopened.dive_slomo, 1);
        assert_eq!(reopened.ragdoll_demand, 3);
        assert_eq!(reopened.cyber_heat_vision, 2);
        assert!(reopened.dive_style_roll);
    }
}
