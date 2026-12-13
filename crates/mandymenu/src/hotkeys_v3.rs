//! MandyMenu 快捷键的格式、按键边沿和配置保存。
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

pub(super) const IDS: [&str; 12] = [
    "heal",
    "god",
    "clear_wanted",
    "no_ragdoll",
    "repair_vehicle",
    "vehicle_god",
    "refill_ammo",
    "infinite_ammo",
    "infinite_reserve",
    "waypoint",
    "noclip",
    "auto_drive",
];
pub(super) const FILE: &str = "menu-hotkeys-v1.txt";
const AUTO_DRIVE: usize = IDS.len() - 1;
const CTRL: u8 = 1;
const ALT: u8 = 2;
const SHIFT: u8 = 4;
const WIN: u8 = 8;
const KEYS: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ\x70\x71\x72\x73\x74\x75\x76\x77\x78\x79\x7a\x7b\x08\x09\x0d\x1b\x2c\x60\x62\x65\x68\x20\xbd";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Chord {
    pub key: u8,
    mods: u8,
}

impl Chord {
    pub fn plain(self) -> bool {
        self.mods == 0
    }

    pub fn ctrl_only(self) -> bool {
        self.mods == CTRL
    }

    pub fn reserved(self) -> bool {
        self.mods & WIN != 0 || matches!(self.key, 0x2c | 0x60 | 0x62 | 0x65 | 0x68 | 0x70 | 0x73..=0x79)
    }

    pub fn valid(self) -> bool {
        if self.reserved() {
            return false;
        }
        match self.key {
            0x70..=0x7b => true,
            b'0'..=b'9' | b'A'..=b'Z' => self.mods != 0,
            _ => false,
        }
    }

    fn parse(value: &str) -> Option<Self> {
        let (mods, key) = value.rsplit_once('+').map_or(("", value), |pair| pair);
        let mut mask = 0;
        for modifier in mods.split('+').filter(|_| !mods.is_empty()) {
            let bit = match modifier {
                "Ctrl" => CTRL,
                "Alt" => ALT,
                "Shift" => SHIFT,
                _ => return None,
            };
            if mask & bit != 0 {
                return None;
            }
            mask |= bit;
        }
        let key = match key.as_bytes() {
            &[key] => key,
            _ => 0x6f + key.strip_prefix('F')?.parse::<u8>().ok().filter(|n| (1..=12).contains(n))?,
        };
        let chord = Self { key, mods: mask };
        chord.valid().then_some(chord)
    }
}

impl std::fmt::Display for Chord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (bit, name) in [(CTRL, "Ctrl+"), (ALT, "Alt+"), (SHIFT, "Shift+")] {
            if self.mods & bit != 0 {
                f.write_str(name)?;
            }
        }
        match self.key {
            0x70..=0x7b => write!(f, "F{}", self.key - 0x6f),
            key => write!(f, "{}", char::from(key)),
        }
    }
}

#[derive(Default)]
pub(super) struct Edges {
    held: u64,
    mods: u8,
    live: bool,
}

impl Edges {
    pub fn reset(&mut self) {
        self.live = false;
    }
    pub fn keys_held(&self) -> bool {
        self.held != 0 || self.mods != 0
    }

    pub fn poll<F: Fn(i32) -> bool>(&mut self, down: F) -> impl Iterator<Item = Chord> + use<F> {
        let mods = u8::from(down(0x11)) * CTRL
            | u8::from(down(0x12)) * ALT
            | u8::from(down(0x10)) * SHIFT
            | u8::from(down(0x5b) || down(0x5c)) * WIN;
        let held = KEYS
            .iter()
            .enumerate()
            .fold(0, |mask, (index, key)| mask | (u64::from(down(i32::from(*key))) << index));
        let pressed = if self.live { held & !self.held } else { 0 };
        self.live = true;
        self.held = held;
        self.mods = mods;
        KEYS.iter()
            .enumerate()
            .filter_map(move |(index, &key)| (pressed & (1 << index) != 0).then_some(Chord { key, mods }))
    }
}

#[derive(Clone)]
pub(super) struct Bindings {
    entries: Vec<(String, Option<Chord>)>,
}
impl Default for Bindings {
    fn default() -> Self {
        Self { entries: IDS.iter().map(|id| (id.to_string(), None)).collect() }
    }
}

impl Bindings {
    // 与 Darner 的八组修饰键位图一致。每组包含数字、字母和可用功能键。
    pub fn packed(&self) -> [u64; 8] {
        let mut masks = [0; 8];
        for chord in self.entries.iter().filter_map(|r| r.1) {
            let bit = if chord.key >= 0x70 { 48 + chord.key - 0x70 } else { chord.key - 0x30 };
            masks[chord.mods as usize] |= 1u64 << bit;
        }
        masks
    }
    pub fn register(&mut self, id: &str) -> usize {
        if let Some(i) = self.index(id) {
            return i;
        }
        self.entries.push((id.to_owned(), None));
        self.entries.len() - 1
    }
    pub fn index(&self, id: &str) -> Option<usize> {
        self.entries.iter().position(|r| r.0 == id)
    }
    pub fn id(&self, i: usize) -> &str {
        &self.entries[i].0
    }
    pub fn has_prefix(&self, prefix: &str) -> bool {
        self.entries.iter().any(|(s, c)| c.is_some() && s.starts_with(prefix))
    }
    pub fn decode(text: &str) -> Self {
        let mut bindings = Self::default();
        let mut has_auto_drive_setting = false;
        for (id, value) in text.lines().filter_map(|line| line.split_once('=')) {
            if !super::shortcuts::valid_id(id) {
                continue;
            }
            has_auto_drive_setting |= id == IDS[AUTO_DRIVE];
            let Some(chord) = Chord::parse(value) else { continue };
            if bindings.find(chord).is_none() {
                let i = bindings.register(id);
                bindings.entries[i].1.get_or_insert(chord);
            }
        }
        let f3 = Chord { key: 0x72, mods: 0 };
        if !has_auto_drive_setting && bindings.find(f3).is_none() {
            bindings.entries[AUTO_DRIVE].1 = Some(f3);
        }
        bindings
    }
    pub fn get(&self, index: usize) -> Option<Chord> {
        self.entries.get(index)?.1
    }
    pub fn find(&self, chord: Chord) -> Option<usize> {
        self.entries.iter().position(|r| r.1 == Some(chord))
    }
    pub fn active(&self) -> bool {
        self.entries.iter().any(|r| r.1.is_some())
    }

    pub fn save(&mut self, path: &Path, index: usize, chord: Option<Chord>) -> io::Result<()> {
        let mut next = self.clone();
        if let Some(previous) = chord.and_then(|chord| self.find(chord)) {
            next.entries[previous].1 = None;
        }
        next.entries[index].1 = chord;
        let contents: String = next
            .entries
            .iter()
            .enumerate()
            .filter_map(|(index, (id, value))| match value {
                Some(value) => Some(format!("{id}={value}\n")),
                None if index == AUTO_DRIVE => Some(format!("{id}=none\n")),
                None => None,
            })
            .collect();
        static SEQUENCE: AtomicU64 = AtomicU64::new(0);
        let serial = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let temporary = path.with_file_name(format!("menu-hotkeys-{}-{serial}.tmp", std::process::id()));
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&temporary)?;
        let written = file.write_all(contents.as_bytes()).and_then(|()| file.sync_all());
        drop(file);
        if let Err(error) = written.and_then(|()| std::fs::rename(&temporary, path)) {
            let _ = std::fs::remove_file(&temporary);
            return Err(error);
        }
        *self = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn darner_keys_and_f4_are_reserved_without_erasing_free_shortcuts() {
        for key in ["F1", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "Ctrl+F4"] {
            assert_eq!(Chord::parse(key), None, "{key}");
        }
        for key in ["F2", "F3", "F11", "F12"] {
            assert_eq!(Chord::parse(key).unwrap().to_string(), key);
        }
    }
    #[test]
    fn v21_specific_entries_survive_reload() {
        let bindings = Bindings::decode("cash.100=Ctrl+J\nvehicle.JETMAX=Alt+P\nheal=F2\n");
        for key in ["Ctrl+J", "Alt+P", "F2", "F3"] {
            assert!(bindings.find(Chord::parse(key).unwrap()).is_some(), "{key}");
        }
    }
    #[test]
    fn decoding_keeps_first_valid_owner_and_rejects_reserved_keys() {
        let bindings = Bindings::decode(
            "heal=F5\ngod=Alt+F4\nwaypoint=K\nheal=Shift+Ctrl+K\nnoclip=Ctrl+Shift+K\nrefill_ammo=F12\n",
        );
        assert_eq!(bindings.get(0).unwrap().to_string(), "Ctrl+Shift+K");
        assert_eq!(bindings.get(6).unwrap().to_string(), "F12");
        for index in [1, 9, 10] {
            assert_eq!(bindings.get(index), None);
        }
    }

    #[test]
    fn focus_and_held_keys_never_repeat_or_trigger_on_modifier_change() {
        let mut edges = Edges::default();
        fn held(keys: &[i32]) -> impl Fn(i32) -> bool + '_ {
            |key| keys.contains(&key)
        }
        assert_eq!(edges.poll(held(&[0x11, 0x4b])).count(), 0);
        assert_eq!(edges.poll(held(&[0x11])).count(), 0);
        assert_eq!(edges.poll(held(&[0x11, 0x4b])).next(), Chord::parse("Ctrl+K"));
        assert_eq!(edges.poll(held(&[0x11, 0x10, 0x4b])).count(), 0);
        edges.reset();
        assert_eq!(edges.poll(held(&[0x11, 0x4b])).count(), 0);
    }

    #[test]
    fn v21_more_than_twelve_bindings_replace_clear_and_persist() {
        let path = std::env::temp_dir().join(format!("mandy-extended-{}.txt", std::process::id()));
        let mut map = Bindings::decode("heal=F2\nauto_drive=none");
        for letter in b'A'..=b'Z' {
            let i = map.register(&format!("vehicle.MODEL{letter}"));
            map.save(&path, i, Some(Chord { key: letter, mods: 1 })).unwrap();
        }
        let mut map = Bindings::decode(&std::fs::read_to_string(&path).unwrap());
        assert_eq!(map.packed()[1].count_ones(), 26);
        let key = Chord::parse("Ctrl+Z").unwrap();
        let i = map.register("bank.1000");
        map.save(&path, i, Some(key)).unwrap();
        let mut map = Bindings::decode(&std::fs::read_to_string(&path).unwrap());
        let i = map.find(key).unwrap();
        assert_eq!(map.id(i), "bank.1000");
        map.save(&path, i, None).unwrap();
        let map = Bindings::decode(&std::fs::read_to_string(&path).unwrap());
        assert!(map.get(AUTO_DRIVE).is_none() && map.find(key).is_none());
        assert_eq!(map.packed()[1].count_ones(), 25);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn replace_and_clear_are_persisted_and_failure_leaves_live_mapping() {
        let path = std::env::temp_dir().join(format!("mandy-hotkeys-test-{}.txt", std::process::id()));
        let chord = Chord::parse("Ctrl+K");
        let mut bindings = Bindings::default();
        bindings.save(&path, 0, chord).unwrap();
        bindings.save(&path, 1, chord).unwrap();
        assert_eq!(Bindings::decode(&std::fs::read_to_string(&path).unwrap()).get(1), chord);
        assert_eq!(bindings.get(0), None);
        assert!(bindings.save(&path.join(FILE), 1, None).is_err());
        assert_eq!(bindings.get(1), chord);
        bindings.save(&path, 1, None).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "auto_drive=none\n");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn vehicle_travel_v1_shortcut_round_trip_keeps_existing_bindings() {
        let path = std::env::temp_dir().join(format!("mandy-travel-shortcuts-{}.txt", std::process::id()));
        let mut bindings = Bindings::decode("waypoint=F12\nforward=Ctrl+1\nup=Ctrl+3\n");
        let index = bindings.register("back");
        bindings.save(&path, index, Chord::parse("Ctrl+2")).unwrap();
        let reloaded = Bindings::decode(&std::fs::read_to_string(&path).unwrap());
        for (id, key) in [("waypoint", "F12"), ("forward", "Ctrl+1"), ("back", "Ctrl+2"), ("up", "Ctrl+3")] {
            assert_eq!(reloaded.index(id).and_then(|i| reloaded.get(i)), Chord::parse(key));
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn auto_drive_defaults_to_f3_and_persists_remapping_and_clearing() {
        let f3 = Chord::parse("F3");
        let mut bindings = Bindings::decode("heal=F2\nwaypoint=F12\nnoclip=F11\n");
        assert_eq!(bindings.get(AUTO_DRIVE), f3);
        assert_eq!(bindings.get(0), Chord::parse("F2"));
        assert_eq!(Bindings::decode("heal=F3\n").get(AUTO_DRIVE), None);
        let path = std::env::temp_dir().join(format!("mandy-drive-hotkey-test-{}.txt", std::process::id()));
        let changed = Chord::parse("Ctrl+J");
        bindings.save(&path, AUTO_DRIVE, changed).unwrap();
        assert_eq!(Bindings::decode(&std::fs::read_to_string(&path).unwrap()).get(AUTO_DRIVE), changed);
        bindings.save(&path, AUTO_DRIVE, None).unwrap();
        assert_eq!(Bindings::decode(&std::fs::read_to_string(&path).unwrap()).get(AUTO_DRIVE), None);
        std::fs::remove_file(path).unwrap();
    }
}
