//! 菜单按键归属和按住重复规则。独立于 UI 绘制频率及游戏帧率。
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

#[cfg(test)]
thread_local! {
    static TEST_SQUAD_DISABLED: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

pub(crate) fn squad_disabled() -> bool {
    #[cfg(test)]
    if let Some(disabled) = TEST_SQUAD_DISABLED.get() {
        return disabled;
    }
    fn read_environment() -> bool {
        std::env::var_os("MANDYMENU_SQUAD_DISABLED").as_deref() == Some(std::ffi::OsStr::new("1"))
    }
    #[cfg(test)]
    return read_environment();
    #[cfg(not(test))]
    {
        static DISABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *DISABLED.get_or_init(read_environment)
    }
}

#[cfg(test)]
pub(crate) fn with_test_squad_disabled<T>(disabled: bool, run: impl FnOnce() -> T) -> T {
    struct Reset(Option<bool>);
    impl Drop for Reset {
        fn drop(&mut self) { TEST_SQUAD_DISABLED.set(self.0); }
    }
    let _reset = Reset(TEST_SQUAD_DISABLED.replace(Some(disabled)));
    run()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Command {
    Toggle,
    Back,
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Next,
    Prev,
    First,
    Last,
    Bind,
    Tab,
}
use Command::*;
const KEYS: [(i32, Command); 18] = [
    (0x24, Toggle),
    (0x1b, Back),
    (0x60, Back),
    (0x0d, Confirm),
    (0x65, Confirm),
    (0x51, Prev),
    (0x45, Next),
    (0x21, Prev),
    (0x22, Next),
    (9, Tab),
    (0x23, Last),
    (0x4b, Bind),
    (0x25, Left),
    (0x27, Right),
    (0x26, Up),
    (0x28, Down),
    (0x68, Up),
    (0x62, Down),
];
#[derive(Default)]
pub(crate) struct Keyboard {
    held: u32,
    repeat: Option<(usize, Instant)>,
    live: bool,
}
impl Keyboard {
    pub fn poll(&mut self, active: bool, now: Instant, down: impl Fn(i32) -> bool) -> Option<Command> {
        if !active {
            *self = Self::default();
            return None;
        }
        let mask = KEYS.iter().enumerate().fold(0, |n, (i, (vk, _))| n | (u32::from(down(*vk)) << i));
        let edge = mask & !self.held;
        self.held = mask;
        if !std::mem::replace(&mut self.live, true) {
            return None;
        }
        if edge != 0 {
            let i = edge.trailing_zeros() as usize;
            let cmd = if KEYS[i].1 == Toggle && down(0x11) { First } else { KEYS[i].1 };
            self.repeat = matches!(cmd, Up | Down).then_some((i, now + Duration::from_millis(340)));
            return Some(cmd);
        }
        if let Some((i, when)) = self.repeat {
            if mask & (1 << i) == 0 {
                self.repeat = None
            } else if now >= when {
                self.repeat = Some((i, now + Duration::from_millis(76)));
                return Some(KEYS[i].1);
            }
        }
        None
    }
    pub fn stop_repeat(&mut self) {
        self.repeat = None;
    }
}
const MOVEMENT: [i32; 10] = [0x57, 0x41, 0x53, 0x44, 0x46, 0x20, 0x25, 0x26, 0x27, 0x28];
const OWNS: u32 = 1 << 31;
static BLOCK: AtomicU32 = AtomicU32::new(0);

fn down(vk: i32) -> bool {
    // SAFETY: 仅检查按键高位，不使用全局边沿。
    unsafe { GetAsyncKeyState(vk) < 0 }
}
fn movement() -> u32 {
    MOVEMENT.iter().enumerate().fold(0, |m, (i, &vk)| m | (u32::from(down(vk)) << i))
}
fn next_block(previous: u32, active: bool, keys: u32) -> u32 {
    if active {
        OWNS
    } else if previous & OWNS != 0 {
        keys
    } else {
        previous & keys
    }
}
static SHORTCUTS: [std::sync::atomic::AtomicU64; 8] = [const { std::sync::atomic::AtomicU64::new(0) }; 8];
pub(crate) fn set_shortcuts(table: [u64; 8]) {
    for (word, value) in SHORTCUTS.iter().zip(table) {
        word.store(value, Ordering::Release);
    }
}
fn shortcut_keys(words: [u64; 8], mods: u8) -> u32 {
    let Some(bits) = words.get(usize::from(mods)) else { return 0 };
    MOVEMENT
        .iter()
        .enumerate()
        .filter(|&(_, &vk)| (0x41..=0x5a).contains(&vk) && bits & (1u64 << (vk - 0x30)) != 0)
        .fold(0, |mask, (i, _)| mask | (1 << i))
}
fn matched(keys: u32) -> u32 {
    if keys & 31 == 0 {
        return 0;
    }
    let mods = u8::from(down(0x11))
        | (u8::from(down(0x12)) << 1)
        | (u8::from(down(0x10)) << 2)
        | (u8::from(down(0x5b) || down(0x5c)) << 3);
    if mods == 0 {
        return 0;
    }
    keys & shortcut_keys(SHORTCUTS.each_ref().map(|w| w.load(Ordering::Acquire)), mods)
}
// 高 16 位记录上一次按下的主键，低 16 位记录等待松开的键。只有主键新按下时才认组合键。
fn movement_state(old: u32, keys: u32, shortcuts: u32) -> u32 {
    let rising = keys & !(old >> 16);
    (keys << 16) | next_block(old, false, keys) | (shortcuts & rising)
}

pub(crate) fn capture(active: bool) {
    if active {
        BLOCK.store(OWNS, Ordering::Release);
        return;
    }
    let keys = movement();
    let shortcuts = matched(keys);
    let _ = BLOCK
        .fetch_update(Ordering::AcqRel, Ordering::Acquire, |old| Some(movement_state(old, keys, shortcuts)));
}
pub(crate) fn manual_drive() -> bool {
    if BLOCK.load(Ordering::Acquire) == OWNS {
        return false;
    }
    let keys = movement();
    let matched = matched(keys);
    let updated = BLOCK.fetch_update(Ordering::AcqRel, Ordering::Acquire, |old| {
        (old & OWNS == 0).then(|| movement_state(old, keys, matched))
    });
    updated.is_ok_and(|old| keys & !movement_state(old, keys, matched) != 0)
}
pub(crate) fn walk_ready() -> bool {
    BLOCK.load(Ordering::Acquire) & (OWNS | 15) == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortcut_movement_is_specific_to_its_modifiers() {
        let table = [0, 1u64 << 17, 1 << 22, 0, 1 << 39, 0, 0, 0];
        assert_eq!(shortcut_keys(table, 0), 0);
        assert_eq!(shortcut_keys(table, 1), 2);
        assert_eq!(shortcut_keys(table, 4), 1);
        assert_eq!(shortcut_keys(table, 2), 16);
        assert_eq!(shortcut_keys(table, 3), 0);
    }
    #[test]
    fn modifier_after_motion_does_not_cancel_steering() {
        let w = movement_state(0, 1, 0);
        assert_eq!(movement_state(w, 1, 1) & 1, 0);
        let chord = movement_state(0, 1, 1);
        assert_eq!(chord & 1, 1);
        assert_eq!(movement_state(chord, 1, 0) & 1, 1);
        let released = movement_state(chord, 0, 0);
        assert_eq!(movement_state(released, 1, 0) & 1, 0);
    }
    #[test]
    fn key_ownership_transfers_only_after_release() {
        let blocked = next_block(0, true, 0);
        assert_eq!(blocked, OWNS);
        let arrows = next_block(blocked, false, 0x3c0);
        assert_eq!(arrows, 0x3c0);
        assert_eq!(next_block(arrows, false, 0x81), 0x80);
        assert_eq!(next_block(arrows, false, 0), 0);
        assert_eq!(next_block(0, false, 0x80), 0);
    }
    #[test]
    fn only_directions_repeat_and_focus_needs_release() {
        let mut keys = Keyboard::default();
        let t = Instant::now();
        let mut press = |ms, vk, active| keys.poll(active, t + Duration::from_millis(ms), |key| key == vk);
        assert_eq!(press(0, 0x0d, true), None);
        assert_eq!(press(1, 0, true), None);
        assert_eq!(press(2, 0x0d, true), Some(Confirm));
        assert_eq!(press(500, 0x0d, true), None);
        assert_eq!(press(510, 0x28, true), Some(Down));
        assert_eq!(press(850, 0x28, true), Some(Down));
        assert_eq!(press(870, 0x28, false), None);
        assert_eq!(press(880, 0x28, true), None);
        assert_eq!(press(890, 0x68, true), Some(Up));
    }

    #[test]
    fn home_is_menu_toggle_and_f4_is_released() {
        let mut keys = Keyboard::default();
        let t = Instant::now();
        assert_eq!(keys.poll(true, t, |_| false), None);
        assert_eq!(keys.poll(true, t + Duration::from_millis(5), |key| key == 0x73), None);
        assert_eq!(keys.poll(true, t + Duration::from_millis(10), |key| key == 0x24), Some(Toggle));
        assert_eq!(keys.poll(true, t + Duration::from_millis(500), |key| key == 0x24), None);
        assert_eq!(keys.poll(true, t + Duration::from_millis(510), |_| false), None);
        assert_eq!(keys.poll(true, t + Duration::from_millis(520), |key| matches!(key, 0x11 | 0x24)), Some(First));
    }
}
