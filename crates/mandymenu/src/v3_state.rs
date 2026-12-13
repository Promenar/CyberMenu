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
    fn ammunition_migrates_off_and_round_trips_when_remembered() {
        let mut loaded = Preferences::decode("remember=1\nwanted=1\n");
        assert!(!loaded.switches.ammo && loaded.switches.wanted);
        loaded.switches.ammo = true;
        assert!(Preferences::decode(&loaded.encode()).switches.ammo);
        loaded.remember = false;
        assert!(!Preferences::decode(&loaded.encode()).switches.ammo);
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
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ExtraPage {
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

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct Preferences {
    pub english: bool,
    pub remember: bool,
    pub catalog_grid: bool,
    pub switches: Switches,
    pub unlimited_stamina: bool,
    pub unlimited_focus: bool,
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
}

impl Preferences {
    pub fn decode(text: &str) -> Self {
        let mut value = Self::default();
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
                "remember" => value.remember = enabled,
                "wanted" => value.switches.wanted = enabled,
                "god" => value.switches.god = enabled,
                "mandy" => value.switches.mandy = enabled,
                "weather" => value.switches.weather = enabled,
                "ammo" => value.switches.ammo = enabled,
                "unlimited_stamina" => value.unlimited_stamina = enabled,
                "unlimited_focus" => value.unlimited_focus = enabled,
                "vehicle_god" => value.vehicle_god = enabled,
                "vehicle_complete" => value.vehicle_complete = enabled,
                "no_ragdoll" => value.no_ragdoll = enabled,
                "infinite_reserve" => value.infinite_reserve = enabled,
                "noclip" => value.noclip = enabled,
                "unlimited_nitrous" => value.unlimited_nitrous = enabled,
                _ => {}
            }
        }
        if !value.remember {
            return Self { english: value.english, catalog_grid: value.catalog_grid, ..Default::default() };
        }
        value.vehicle_god |= value.vehicle_complete;
        value
    }

    pub fn encode(self) -> String {
        let toggles = if self.remember { self.switches } else { Switches::default() };
        format!(
            "english={}\nremember={}\ncatalog_grid={}\nwanted={}\ngod={}\nmandy={}\nweather={}\nammo={}\nunlimited_stamina={}\nunlimited_focus={}\nvehicle_god={}\nunlimited_nitrous={}\nvehicle_complete={}\nno_ragdoll={}\ninfinite_reserve={}\nnoclip={}\nvehicle_power={}\ntraffic={}\npedestrians={}\nmandy_look={:016X}\nlock_doors={}\nlock_hat={}\nlock_glasses={}\nweather_hold={}\nweather_type={}\nbody_lock={}\nbody_jason={}\nbody_lucia={}\n",
            u8::from(self.english),
            u8::from(self.remember),
            u8::from(self.catalog_grid),
            u8::from(toggles.wanted),
            u8::from(toggles.god),
            u8::from(toggles.mandy),
            u8::from(toggles.weather),
            u8::from(toggles.ammo),
            u8::from(self.remember && self.unlimited_stamina),
            u8::from(self.remember && self.unlimited_focus),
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
        )
    }
}
