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
pub(super) const LEGACY_FILE: &str = "menu-hotkeys-v1.txt";
pub(super) const FILE: &str = "menu-hotkeys-v2.txt";
const AUTO_DRIVE: usize = IDS.len() - 1;
const CTRL: u8 = 1;
const ALT: u8 = 2;
const SHIFT: u8 = 4;
const WIN: u8 = 8;
const HOME: u8 = 0x24;
const LEGACY_KEYS: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ\x70\x71\x72\x73\x74\x75\x76\x77\x78\x79\x7a\x7b\x08\x09\x0d\x1b\x2c\x60\x62\x65\x68\x20\xbd";
// 修饰掩码、配置键值、左右 Win32 虚拟键。两侧共用快捷键，但分别跟踪是否单独按下。
const MODIFIERS: [(u8, u8, i32, i32); 4] = [
    (CTRL, 0x11, 0xa2, 0xa3),
    (ALT, 0x12, 0xa4, 0xa5),
    (SHIFT, 0x10, 0xa0, 0xa1),
    (WIN, 0x5b, 0x5b, 0x5c),
];

fn primary_key(key: u8) -> bool {
    // 这些 VK 代表键盘键。鼠标、手柄、IME 合成事件和未定义键值不参与绑定。
    matches!(
        key,
        0x03 | 0x08..=0x09 | 0x0c..=0x0d | 0x13..=0x39
            | b'A'..=b'Z' | 0x5d | 0x5f | 0x60..=0x96 | 0xa6..=0xb7
            | 0xba..=0xc2 | 0xdb..=0xdf | 0xe1..=0xe2 | 0xf6..=0xfb | 0xfd..=0xfe
    )
}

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

    pub fn legacy_sample(self) -> bool {
        LEGACY_KEYS.contains(&self.key)
    }

    pub fn reserved(self) -> bool {
        self.key == HOME || self.key == 0x73 && self.mods & ALT != 0
    }

    pub fn valid(self) -> bool {
        if self.plain() {
            !self.reserved()
                && (primary_key(self.key) || MODIFIERS.iter().any(|&(_, key, _, _)| key == self.key))
        } else {
            !self.reserved() && self.legacy_combination()
        }
    }

    fn legacy_combination(self) -> bool {
        self.mods != 0
            && self.mods & !(CTRL | ALT | SHIFT) == 0
            && matches!(self.key, b'0'..=b'9' | b'A'..=b'Z' | 0x71..=0x73 | 0x7a..=0x7b)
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
            _ => {
                if let Some(hex) = key.strip_prefix("VK").filter(|hex| hex.len() == 2) {
                    if !hex.bytes().all(|digit| digit.is_ascii_hexdigit()) {
                        return None;
                    }
                    u8::from_str_radix(hex, 16).ok()?
                } else {
                    0x6f + key.strip_prefix('F')?.parse::<u8>().ok().filter(|n| (1..=24).contains(n))?
                }
            }
        };
        let key = MODIFIERS.iter().find_map(|&(_, canonical, left, right)| {
            let key = i32::from(key);
            (key == left || key == right).then_some(canonical)
        }).unwrap_or(key);
        let chord = Self { key, mods: mask };
        chord.valid().then_some(chord)
    }

    fn stored(self) -> String {
        if matches!(self.key, b'0'..=b'9' | b'A'..=b'Z' | 0x70..=0x87) {
            self.to_string()
        } else {
            format!("VK{:02X}", self.key)
        }
    }
}

impl std::fmt::Display for Chord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (bit, name) in [(CTRL, "Ctrl+"), (ALT, "Alt+"), (SHIFT, "Shift+")] {
            if self.mods & bit != 0 {
                f.write_str(name)?;
            }
        }
        let name = match self.key {
            b'0'..=b'9' | b'A'..=b'Z' => return write!(f, "{}", char::from(self.key)),
            0x60..=0x69 => return write!(f, "Num {}", self.key - 0x60),
            0x70..=0x87 => return write!(f, "F{}", self.key - 0x6f),
            0x03 => "Break",
            0x08 => "Backspace",
            0x09 => "Tab",
            0x0c => "Clear",
            0x0d => "Enter",
            0x10 => "Shift",
            0x11 => "Ctrl",
            0x12 => "Alt",
            0x13 => "Pause",
            0x14 => "Caps Lock",
            0x1b => "Esc",
            0x20 => "Space",
            0x21 => "Page Up",
            0x22 => "Page Down",
            0x23 => "End",
            0x24 => "Home",
            0x25 => "Left",
            0x26 => "Up",
            0x27 => "Right",
            0x28 => "Down",
            0x2c => "Print Screen",
            0x2d => "Insert",
            0x2e => "Delete",
            0x5b => "Win",
            0x5d => "Menu",
            0x5f => "Sleep",
            0x6a => "Num *",
            0x6b => "Num +",
            0x6c => "Num Separator",
            0x6d => "Num -",
            0x6e => "Num .",
            0x6f => "Num /",
            0x90 => "Num Lock",
            0x91 => "Scroll Lock",
            0xa6 => "Browser Back",
            0xa7 => "Browser Forward",
            0xa8 => "Browser Refresh",
            0xa9 => "Browser Stop",
            0xaa => "Browser Search",
            0xab => "Browser Favorites",
            0xac => "Browser Home",
            0xad => "Volume Mute",
            0xae => "Volume Down",
            0xaf => "Volume Up",
            0xb0 => "Next Track",
            0xb1 => "Previous Track",
            0xb2 => "Media Stop",
            0xb3 => "Play/Pause",
            0xb4 => "Mail",
            0xb5 => "Media Select",
            0xb6 => "Launch App 1",
            0xb7 => "Launch App 2",
            0xba => ";",
            0xbb => "+",
            0xbc => ",",
            0xbd => "-",
            0xbe => ".",
            0xbf => "/",
            0xc0 => "\x60",
            0xdb => "[",
            0xdc => "\\",
            0xdd => "]",
            0xde => "'",
            0xe2 => "OEM 102",
            _ => return write!(f, "VK{:02X}", self.key),
        };
        f.write_str(name)
    }
}

#[derive(Default)]
pub(super) struct Edges {
    held: [u64; 4],
    modifier_buttons: u16,
    modifier_candidate: Option<u8>,
    live: bool,
}

impl Edges {
    pub fn reset(&mut self) {
        self.live = false;
        self.cancel_modifier();
    }

    pub fn cancel_modifier(&mut self) {
        self.modifier_candidate = None;
    }

    pub fn keys_held(&self) -> bool {
        self.held != [0; 4] || self.modifier_buttons != 0
    }

    #[cfg(test)]
    pub fn poll<F: Fn(i32) -> bool>(&mut self, down: F) -> impl Iterator<Item = Chord> + use<F> {
        self.poll_state(move |key| if down(key) { i16::MIN } else { 0 })
    }

    pub fn poll_state<F: Fn(i32) -> i16>(&mut self, sample: F) -> impl Iterator<Item = Chord> + use<F> {
        let (mods, modifier_buttons) = modifier_state(&|key| sample(key) < 0);
        let mut held = [0; 4];
        let mut recently_pressed = false;
        for key in (u8::MIN..=u8::MAX).filter(|&key| primary_key(key)) {
            let state = sample(i32::from(key));
            if state < 0 {
                let (word, bit) = key_bit(key);
                held[word] |= bit;
            }
            recently_pressed |= state & 1 != 0;
        }

        // 低位只能提示采样之间可能按放过主键。它可取消单修饰候选，不能产生按键边沿。
        let primary_observed = held != [0; 4] || recently_pressed;
        // 修饰键在干净释放后触发。与任何主键、另一个修饰键重叠后，需要重新按下。
        let released_modifier = if self.live && !primary_observed && modifier_buttons == 0 {
            self.modifier_candidate.map(|key| Chord { key, mods: 0 })
        } else {
            None
        };
        self.modifier_candidate = if !self.live || primary_observed || modifier_buttons.count_ones() != 1 {
            None
        } else if self.modifier_buttons == 0 && self.held == [0; 4] {
            MODIFIERS.iter().find_map(|&(mask, key, _, _)| (mods == mask).then_some(key))
        } else if self.modifier_buttons == modifier_buttons {
            self.modifier_candidate
        } else {
            None
        };

        let pressed: [u64; 4] = if self.live {
            std::array::from_fn(|word| held[word] & !self.held[word])
        } else {
            [0; 4]
        };
        self.live = true;
        self.held = held;
        self.modifier_buttons = modifier_buttons;

        let rising = move |&key: &u8| {
            let (word, bit) = key_bit(key);
            pressed[word] & bit != 0
        };
        // 保持旧菜单输入同时按键时的取样顺序。
        LEGACY_KEYS
            .iter()
            .copied()
            .filter(rising)
            .chain((u8::MIN..=u8::MAX).filter(rising).filter(|key| !LEGACY_KEYS.contains(key)))
            .map(move |key| Chord { key, mods })
            .chain(released_modifier)
    }
}

fn key_bit(key: u8) -> (usize, u64) {
    (usize::from(key / 64), 1 << (key % 64))
}

fn modifier_state(down: &impl Fn(i32) -> bool) -> (u8, u16) {
    let mut mods = 0;
    let mut buttons = 0;
    for (index, (mask, key, left, right)) in MODIFIERS.into_iter().enumerate() {
        let sides = u16::from(down(left)) | (u16::from(down(right)) << 1);
        let held = if sides == 0 && mask != WIN && down(i32::from(key)) { 4 } else { sides };
        if held != 0 {
            mods |= mask;
            buttons |= held << (index * 3);
        }
    }
    (mods, buttons)
}

#[derive(Clone)]
pub(super) struct Bindings {
    entries: Vec<(String, Option<Chord>)>,
    suspended_home: Vec<String>,
}
impl Default for Bindings {
    fn default() -> Self {
        Self {
            entries: IDS.iter().copied().chain(["crew_recruit_aim"])
                .map(|id| (id.to_string(), None)).collect(),
            suspended_home: Vec::new(),
        }
    }
}

impl Bindings {
    pub fn assigned(&self) -> impl Iterator<Item = (usize, &str, Chord)> {
        self.entries.iter().enumerate().filter_map(|(i, (id, value))| value.map(|key| (i, id.as_str(), key)))
    }
    // 只向 Darner 发布原有的修饰键组合，单键只在菜单内部匹配。
    pub fn packed(&self) -> [u64; 8] {
        let mut masks = [0; 8];
        for (_, _, chord) in self.assigned().filter(|(_, id, chord)| !super::f4::retired_shortcut_id(id) && chord.legacy_combination()) {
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
        self.entries.iter().any(|(s, c)| c.is_some() && s.starts_with(prefix) && !super::f4::retired_squad_id(s))
    }
    pub fn decode(text: &str) -> Self {
        Self::decode_with(text, Chord::parse)
    }

    pub fn decode_legacy(text: &str) -> Self {
        Self::decode_with(text, |value| {
            if value.rsplit('+').next()?.starts_with("VK") {
                return None;
            }
            Chord::parse(value).filter(|chord| {
                chord.legacy_combination() || matches!(chord.key, 0x71..=0x72 | 0x7a..=0x7b)
            })
        })
    }

    fn decode_with(text: &str, parse: impl Fn(&str) -> Option<Chord>) -> Self {
        let mut bindings = Self::default();
        let mut has_auto_drive_setting = false;
        for (id, value) in text.lines().filter_map(|line| line.split_once('=')) {
            if !super::shortcuts::valid_id(id) {
                continue;
            }
            has_auto_drive_setting |= id == IDS[AUTO_DRIVE];
            // 旧版允许单键 Home（磁盘格式 VK24）。保留于配置，直到用户明确改绑或清除。
            if matches!(value, "VK24" | "Home" | "HOME") {
                bindings.register(id);
                if !bindings.suspended_home.iter().any(|saved| saved == id) {
                    bindings.suspended_home.push(id.to_owned());
                }
                continue;
            }
            let Some(chord) = parse(value) else { continue };
            // 已退役的绑定仍按原值保存，允许现用功能占用相同按键。
            if super::f4::retired_squad_id(id) || bindings.find(chord).is_none() {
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
    pub fn home_suspended(&self, index: usize) -> bool {
        self.entries.get(index).is_some_and(|(id, chord)| chord.is_none() && self.suspended_home.contains(id))
    }
    pub fn find(&self, chord: Chord) -> Option<usize> {
        self.entries.iter().position(|r| r.1 == Some(chord) && !super::f4::retired_squad_id(&r.0))
    }
    pub fn active(&self) -> bool {
        self.entries.iter().any(|r| r.1.is_some() && !super::f4::retired_squad_id(&r.0))
    }

    pub fn save(&mut self, path: &Path, index: usize, chord: Option<Chord>) -> io::Result<()> {
        let mut next = self.clone();
        if let Some(previous) = chord.and_then(|chord| self.find(chord)) {
            next.entries[previous].1 = None;
        }
        next.entries[index].1 = chord;
        next.suspended_home.retain(|id| id != &next.entries[index].0);
        let contents: String = next
            .entries
            .iter()
            .enumerate()
            .filter_map(|(index, (id, value))| match value {
                Some(value) => Some(format!("{id}={}\n", value.stored())),
                None if next.suspended_home.contains(id) => Some(format!("{id}=VK24\n")),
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

    fn held(keys: &[i32]) -> impl Fn(i32) -> bool + '_ {
        |key| keys.contains(&key)
    }

    #[test]
    fn retired_squad_bindings_roundtrip_without_owning_reused_keys() {
        crate::menu_keys::with_test_squad_disabled(true, || {
            let mut bindings = Bindings::decode(
                "crew_recruit_aim=F3\ncrew_op_start=Ctrl+W\ncrime_native=F11\n");
            let f3 = Chord::parse("F3").unwrap();
            let ctrl_w = Chord::parse("Ctrl+W").unwrap();
            let f11 = Chord::parse("F11").unwrap();
            assert_eq!(bindings.get(bindings.index("crew_recruit_aim").unwrap()), Some(f3));
            assert_eq!(bindings.find(f3), Some(AUTO_DRIVE));
            assert_eq!(bindings.find(ctrl_w), None);
            assert_eq!(bindings.find(f11), None);
            assert_eq!(bindings.packed(), [0; 8]);
            let dir = std::env::temp_dir().join(format!("retired-squad-bindings-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let file = dir.join(FILE);
            let heal = bindings.index("heal").unwrap();
            let police = bindings.register("police_support");
            bindings.save(&file, heal, Some(ctrl_w)).unwrap();
            bindings.save(&file, police, Some(f11)).unwrap();
            let saved = std::fs::read_to_string(&file).unwrap();
            for id in ["crew_recruit_aim", "crew_op_start", "crime_native"] {
                assert!(saved.lines().any(|line| line.split_once('=').is_some_and(|(key, _)| key == id)));
            }
            let restored = Bindings::decode(&saved);
            assert_eq!(restored.get(restored.index("crew_op_start").unwrap()), Some(ctrl_w));
            assert_eq!(restored.get(restored.index("crime_native").unwrap()), Some(f11));
            assert_eq!(restored.find(ctrl_w).map(|i| restored.id(i)), Some("heal"));
            assert_eq!(restored.find(f11).map(|i| restored.id(i)), Some("police_support"));
            assert_eq!(restored.packed(), bindings.packed());
            std::fs::remove_file(file).unwrap();
            std::fs::remove_dir(dir).unwrap();
        });
    }

    #[test]
    fn aim_recruit_has_no_default_and_round_trips_single_and_chord_bindings() {
        let mut bindings = Bindings::decode("");
        let index = bindings.index("crew_recruit_aim").unwrap();
        assert_eq!(bindings.get(index), None);
        let dir = std::env::temp_dir().join(format!("aim-recruit-hotkeys-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(FILE);
        for chord in [Chord::parse("F10"), Chord::parse("Ctrl+K"), None] {
            bindings.save(&file, index, chord).unwrap();
            let reopened = Bindings::decode(&std::fs::read_to_string(&file).unwrap());
            assert_eq!(reopened.get(reopened.index("crew_recruit_aim").unwrap()), chord);
        }
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn finish_legacy_decoder_does_not_activate_new_binding_syntax() {
        let text = "heal=A\ngod=F1\nclear_wanted=VK25\nno_ragdoll=Ctrl+VK4B\nwaypoint=F12\nnoclip=Shift+Ctrl+K\n";
        let legacy = Bindings::decode_legacy(text);
        let modern = Bindings::decode(text);
        for index in 0..4 {
            assert_eq!(legacy.get(index), None, "{}", IDS[index]);
            assert!(modern.get(index).is_some(), "{}", IDS[index]);
        }
        assert_eq!(legacy.get(9), Chord::parse("F12"));
        assert_eq!(legacy.get(10), Chord::parse("Ctrl+Shift+K"));
        assert_eq!(legacy.get(AUTO_DRIVE), Chord::parse("F3"));
        assert_eq!(Bindings::decode_legacy("auto_drive=none\n").get(AUTO_DRIVE), None);
        assert_eq!(Bindings::decode_legacy("auto_drive=A\n").get(AUTO_DRIVE), None);
        assert_eq!(Bindings::decode_legacy("heal=F3\n").get(AUTO_DRIVE), None);
    }

    #[test]
    fn finish_async_low_bit_only_cancels_a_modifier_tap() {
        fn state<'a>(high: &'a [i32], low: &'a [i32]) -> impl Fn(i32) -> i16 + 'a {
            move |key| (if high.contains(&key) { i16::MIN } else { 0 }) | i16::from(low.contains(&key))
        }

        let mut edges = Edges::default();
        assert_eq!(edges.poll_state(state(&[], &[])).count(), 0);
        assert_eq!(edges.poll_state(state(&[], &[0x41])).count(), 0);

        assert_eq!(edges.poll_state(state(&[0x11], &[])).count(), 0);
        assert_eq!(edges.poll_state(state(&[0x11], &[0x41])).count(), 0);
        assert_eq!(edges.poll_state(state(&[], &[])).count(), 0);

        assert_eq!(edges.poll_state(state(&[0x11], &[])).count(), 0);
        assert_eq!(edges.poll_state(state(&[], &[0xaf])).count(), 0);

        assert_eq!(edges.poll_state(state(&[0x11], &[])).count(), 0);
        assert_eq!(edges.poll_state(state(&[], &[0x01])).next(), Chord::parse("VK11"));
        assert_eq!(edges.poll_state(state(&[0x25], &[0x25])).next(), Chord::parse("VK25"));
        assert_eq!(edges.poll_state(state(&[0x25], &[])).count(), 0);
    }

    #[test]
    fn v2_accepts_reported_single_keys_without_expanding_legacy_combinations() {
        for key in [
            0x08, 0x09, 0x0d, 0x10, 0x11, 0x12, 0x14, 0x1b, 0x20, 0x25, 0x2c,
            0x2d, 0x2e, b'0', b'9', b'A', b'Z', 0x5b, 0x5d, 0x60, 0x69, 0x6b, 0x6f,
            0x70, 0x73, 0x74, 0x79, 0x87, 0x90, 0xa6, 0xaf, 0xb3, 0xbb, 0xba, 0xe2,
        ] {
            let chord = Chord { key, mods: 0 };
            assert!(chord.valid(), "VK{key:02X}");
        }
        for key in ["Home", "Ctrl+Home", "Alt+F4", "Ctrl+F1", "Alt+F5", "Shift+F24", "Ctrl+VK25"] {
            assert_eq!(Chord::parse(key), None, "{key}");
        }
        for key in ["Ctrl+W", "Alt+F2", "Shift+F11", "Ctrl+Shift+F12", "F1", "F4", "Ctrl+F4", "F5", "F24"] {
            assert_eq!(Chord::parse(key).map(|chord| chord.to_string()).as_deref(), Some(key));
        }
        for key in [0x01, 0x07, HOME, 0xc3, 0xe5, 0xe7, 0xff] {
            assert!(!Chord { key, mods: 0 }.valid(), "VK{key:02X}");
        }
    }

    #[test]
    fn v2_round_trip_keeps_legacy_bindings_and_replaces_only_the_same_chord() {
        let path = std::env::temp_dir().join(format!("mandy-v2-hotkeys-test-{}.txt", std::process::id()));
        let plus = Chord { key: 0xbb, mods: 0 };
        let ctrl = Chord { key: 0x11, mods: 0 };
        let mut bindings = Bindings::decode("heal=F2\ngod=Ctrl+W\n");
        bindings.save(&path, 2, Some(plus)).unwrap();
        bindings.save(&path, 3, Some(plus)).unwrap();
        bindings.save(&path, 4, Some(ctrl)).unwrap();
        let stored = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        let reloaded = Bindings::decode(&stored);
        assert_eq!(reloaded.get(0), Chord::parse("F2"));
        assert_eq!(reloaded.get(1), Chord::parse("Ctrl+W"));
        assert_eq!(reloaded.get(2), None);
        assert_eq!(reloaded.get(3), Some(plus));
        assert_eq!(reloaded.get(4), Some(ctrl));
        assert_eq!(plus.to_string(), "+");
        assert_eq!(ctrl.to_string(), "Ctrl");
    }

    #[test]
    fn v2_external_bitmap_contains_only_legacy_combinations() {
        let bindings = Bindings::decode("heal=F2\ngod=Ctrl+W\nwaypoint=Alt+F12\nnoclip=VKAF\n");
        assert_eq!(bindings.get(10), Some(Chord { key: 0xaf, mods: 0 }));
        assert_eq!(bindings.packed(), [0, 1 << (b'W' - b'0'), 1 << 59, 0, 0, 0, 0, 0]);
        assert_eq!(Bindings::decode("heal=F1\n").packed(), [0; 8]);
    }

    #[test]
    fn v2_new_primary_edges_do_not_repeat_or_reappear_after_focus_reset() {
        let mut edges = Edges::default();
        assert_eq!(edges.poll(held(&[])).count(), 0);
        for key in [0x25, 0x87, 0xaf, 0xe2] {
            assert_eq!(edges.poll(held(&[key])).next(), Some(Chord { key: key as u8, mods: 0 }));
            assert_eq!(edges.poll(held(&[key])).count(), 0);
            edges.reset();
            assert_eq!(edges.poll(held(&[key])).count(), 0);
            assert_eq!(edges.poll(held(&[])).count(), 0);
        }
    }

    #[test]
    fn v2_modifier_only_releases_trigger_and_legacy_chords_use_press_edges() {
        let mut edges = Edges::default();
        assert_eq!(edges.poll(held(&[])).count(), 0);
        for (physical, canonical) in [(0xa3, 0x11), (0xa0, 0x10), (0xa5, 0x12), (0x5c, 0x5b)] {
            assert_eq!(edges.poll(held(&[physical])).count(), 0);
            assert_eq!(edges.poll(held(&[physical])).count(), 0);
            assert_eq!(edges.poll(held(&[])).next(), Some(Chord { key: canonical, mods: 0 }));
            assert_eq!(edges.poll(held(&[])).count(), 0);
        }
        assert_eq!(edges.poll(held(&[0x11])).count(), 0);
        assert_eq!(edges.poll(held(&[0x11, 0x4b])).next(), Chord::parse("Ctrl+K"));
        assert_eq!(edges.poll(held(&[0x11])).count(), 0);
        assert_eq!(edges.poll(held(&[])).count(), 0);
        assert_eq!(edges.poll(held(&[0x11])).count(), 0);
        edges.reset();
        assert_eq!(edges.poll(held(&[0x11])).count(), 0);
        assert_eq!(edges.poll(held(&[])).count(), 0);
    }

    #[test]
    fn v2_modifier_candidate_is_discarded_by_other_keys_and_context_changes() {
        for observed in [
            vec![vec![0x11, 0x10], vec![0x11]],
            vec![vec![0x11, 0xaf], vec![0x11]],
            vec![vec![0xa2, 0xa3], vec![0xa2]],
            vec![vec![0xa3]],
            vec![vec![0x25], vec![]],
        ] {
            let mut edges = Edges::default();
            assert_eq!(edges.poll(held(&[])).count(), 0);
            assert_eq!(edges.poll(held(&[0xa2])).count(), 0);
            for keys in observed {
                assert!(edges.poll(held(&keys)).all(|chord| chord.key != 0x11));
            }
            assert_eq!(edges.poll(held(&[])).count(), 0);
        }

        let mut edges = Edges::default();
        assert_eq!(edges.poll(held(&[])).count(), 0);
        assert_eq!(edges.poll(held(&[0xa2])).count(), 0);
        edges.cancel_modifier();
        assert!(edges.keys_held());
        assert_eq!(edges.poll(held(&[0xa2])).count(), 0);
        assert_eq!(edges.poll(held(&[])).count(), 0);
        assert!(!edges.keys_held());
        assert_eq!(edges.poll(held(&[0xa2])).count(), 0);
        assert_eq!(edges.poll(held(&[])).next(), Chord::parse("VK11"));
    }

    #[test]
    fn v2_every_supported_single_round_trips_through_its_storage_token() {
        for key in u8::MIN..=u8::MAX {
            let chord = Chord { key, mods: 0 };
            if chord.valid() {
                assert_eq!(Chord::parse(&chord.stored()), Some(chord), "VK{key:02X}");
            }
        }
        for (token, key, label) in [
            ("VK09", 0x09, "Tab"),
            ("VK1B", 0x1b, "Esc"),
            ("VK60", 0x60, "Num 0"),
            ("VK6B", 0x6b, "Num +"),
            ("VKBB", 0xbb, "+"),
            ("VK5C", 0x5b, "Win"),
        ] {
            let chord = Chord::parse(token).unwrap();
            assert_eq!(chord.key, key);
            assert_eq!(chord.to_string(), label);
        }
    }

    #[test]
    fn home_is_reserved_and_legacy_samples_keep_the_same_scope() {
        for key in ["Home", "Ctrl+Home", "Alt+F4"] {
            assert_eq!(Chord::parse(key), None, "{key}");
        }
        let home = Chord { key: HOME, mods: 0 };
        assert!(home.reserved());
        let f4 = Chord::parse("F4").unwrap();
        assert!(!f4.reserved() && f4.legacy_sample());
        assert!(Chord::parse("F1").unwrap().legacy_sample());
        assert!(Chord::parse("Ctrl+F11").unwrap().legacy_sample());
        assert!(!Chord::parse("F24").unwrap().legacy_sample());
        assert!(!Chord::parse("VK25").unwrap().legacy_sample());
    }
    #[test]
    fn old_home_binding_is_suspended_and_only_replaced_by_its_own_edit() {
        let path = std::env::temp_dir().join(format!("police-home-migration-{}.txt", std::process::id()));
        let mut bindings = Bindings::decode("god=VK24\nheal=F2\n");
        let god = bindings.index("god").unwrap();
        let heal = bindings.index("heal").unwrap();
        assert!(bindings.home_suspended(god));
        assert_eq!(bindings.get(god), None);
        bindings.save(&path, heal, Chord::parse("F4")).unwrap();
        let saved = std::fs::read_to_string(&path).unwrap();
        assert!(saved.contains("god=VK24\n"));
        assert!(Bindings::decode(&saved).home_suspended(god));
        bindings.save(&path, god, Chord::parse("F5")).unwrap();
        assert!(!std::fs::read_to_string(&path).unwrap().contains("god=VK24\n"));
        let _ = std::fs::remove_file(path);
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
            "heal=Ctrl+F5\ngod=Alt+F4\nwaypoint=K\nno_ragdoll=K\nheal=Shift+Ctrl+K\nnoclip=Ctrl+Shift+K\nrefill_ammo=F12\n",
        );
        assert_eq!(bindings.get(0).unwrap().to_string(), "Ctrl+Shift+K");
        assert_eq!(bindings.get(6).unwrap().to_string(), "F12");
        assert_eq!(bindings.get(9), Chord::parse("K"));
        for index in [1, 3, 10] {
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
