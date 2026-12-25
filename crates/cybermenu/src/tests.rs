//! Checks that need no game: the XInput stand-in, finding and hooking a
//! made-up game image, and the box's picture.

use std::sync::atomic::{AtomicU32, Ordering};

use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc};

#[test]
fn xinput_calls_reach_the_system_dll() {
    let mut state = [0u8; 16];
    let r = crate::xinput::XInputGetState(0, state.as_mut_ptr().cast());
    // 0: a pad in slot 0; 1167: none. Anything else: not the system's answer.
    assert!(r == 0 || r == 1167, "XInputGetState gave {r}");
    assert_eq!(crate::xinput::XInputGetState(9, state.as_mut_ptr().cast()), 160, "a bad slot is ERROR_BAD_ARGUMENTS");
}

static READS: AtomicU32 = AtomicU32::new(0);

extern "system" fn fake_reading(_this: usize, kind: u32, _device: usize, out: usize) -> i32 {
    READS.fetch_add(1, Ordering::Relaxed);
    (kind + out as u32) as i32
}
static mut FAKE_VTABLE: [usize; 8] = [0; 8];
static mut FAKE_OBJECT: [usize; 2] = [0, 0];

extern "system" fn fake_create(out: *mut usize) -> i32 {
    // SAFETY: test-only statics, set up before.
    unsafe {
        FAKE_OBJECT[0] = &raw mut FAKE_VTABLE as usize;
        *out = &raw const FAKE_OBJECT as usize;
    }
    0
}

/// Commits `[at, at + size)` of a reservation.
unsafe fn commit(at: usize, size: usize) {
    // SAFETY: inside the reservation made by the test.
    let p = unsafe { VirtualAlloc(at as *const _, size, MEM_COMMIT, PAGE_READWRITE) };
    assert!(!p.is_null());
}

#[test]
fn a_game_image_is_found_and_its_input_reads_come_through_the_menu() {
    const CHEAT_TABLE: usize = 0x63B_6D10;
    const GAMEINPUT_SLOT: usize = 0x679_3F10;
    const SIZE: usize = 0x700_0000;
    // SAFETY: a test image of our own, written before it is looked for.
    unsafe {
        let base = VirtualAlloc(std::ptr::null(), SIZE, MEM_RESERVE, PAGE_READWRITE) as usize;
        assert_ne!(base, 0);
        commit(base, 0x1000);
        commit(base + (CHEAT_TABLE & !0xFFF), 0x2000);
        commit(base + 0x10_0000, 0x1000);
        commit(base + (GAMEINPUT_SLOT & !0xFFF), 0x1000);
        // Headers: MZ, PE at 0x80, SizeOfImage, the import directory.
        *(base as *mut u16) = 0x5A4D;
        *((base + 0x3C) as *mut u32) = 0x80;
        *((base + 0x80) as *mut u32) = 0x4550;
        *((base + 0x80 + 0x50) as *mut u32) = SIZE as u32;
        *((base + 0x80 + 0x18 + 0x78) as *mut u32) = 0x10_0000;
        // One import: GameInput.dll, its slot filled with our GameInputCreate.
        let d = base + 0x10_0000;
        *((d + 12) as *mut u32) = 0x10_0100;
        *((d + 16) as *mut u32) = 0x10_0200;
        let name = c"GameInput.dll".to_bytes_with_nul();
        std::ptr::copy_nonoverlapping(name.as_ptr(), (base + 0x10_0100) as *mut u8, name.len());
        *((base + 0x10_0200) as *mut usize) = fake_create as *const () as usize;
        // The cheat table's two checked pointers.
        let table = (base + CHEAT_TABLE) as *mut usize;
        *table.add(8) = base + 0x301_3300;
        *table.add(15) = base + 0x301_3470;
        // The fake interface's GetCurrentReading.
        let vtable = &raw mut FAKE_VTABLE as *mut usize;
        *vtable.add(4) = fake_reading as *const () as usize;

        assert_eq!(crate::start::find_title_for_test(), Some(base));
        assert!(crate::start::hook_input_for_test(base));
        // Twice is the same as once.
        assert!(crate::start::hook_input_for_test(base));
        assert_ne!(*vtable.add(4), fake_reading as *const () as usize, "the slot now leads through the menu");
        let reading = std::mem::transmute::<usize, extern "system" fn(usize, u32, usize, usize) -> i32>(*vtable.add(4));
        assert_eq!(reading(0, 5, 0, 7), 12, "the game's own reading is passed on unchanged");
        assert_eq!(READS.load(Ordering::Relaxed), 1);
        // 模拟 VIctory 将导入目录移到空终止项，同时填好原有的 GameInput 槽位。
        *((base + 0x80 + 0x18 + 0x78) as *mut u32) = 0x10_0040;
        *((base + 0x80 + 0x18 + 0x7C) as *mut u32) = 20;
        *vtable.add(4) = fake_reading as *const () as usize;
        assert!(!crate::start::hook_input_for_test(base), "an empty GameInput slot is not ready");
        *((base + GAMEINPUT_SLOT) as *mut usize) = base + 0x10_0100;
        assert!(!crate::start::hook_input_for_test(base), "an unbound import is not a function");
        *((base + GAMEINPUT_SLOT) as *mut usize) = &raw const FAKE_OBJECT as usize;
        assert!(!crate::start::hook_input_for_test(base), "non-executable memory is not an entry point");
        *((base + GAMEINPUT_SLOT) as *mut usize) = fake_create as *const () as usize;
        *table.add(8) = 0;
        assert!(!crate::start::hook_input_for_test(base), "unknown images must not use the fixed slot");
        *table.add(8) = base + 0x301_3300;
        *((base + 0x10_0040) as *mut u32) = 1;
        assert!(!crate::start::hook_input_for_test(base), "a nameless descriptor with data is not a terminator");
        *((base + 0x10_0040) as *mut u32) = 0;
        assert!(crate::start::hook_input_for_test(base), "the filled GameInput slot remains reachable with an empty import directory");
        assert!(crate::start::hook_input_for_test(base));
        let reading = std::mem::transmute::<usize, extern "system" fn(usize, u32, usize, usize) -> i32>(*vtable.add(4));
        assert_eq!(reading(0, 4, 0, 8), 12);
        assert_eq!(READS.load(Ordering::Relaxed), 2);
    }
}

#[test]
fn empty_about_rows_do_not_call_draw_text_with_a_dangling_buffer() {
    use crate::overlay::{Frame, Mode, Row};
    use windows_sys::Win32::Graphics::Gdi::*;

    let about = Frame {
        revision: 1, english: false, tabs: vec!["关于".into()], tab: Some(0),
        breadcrumb: "主菜单".into(), title: "关于".into(), mode: Mode::Rows,
        rows: vec![
            Row { name: "开发者".into(), value: String::new(), enabled: true, on: false },
            Row { name: String::new(), value: String::new(), enabled: true, on: false },
        ],
        first: 0, picked: 1, detail: String::new(), note: String::new(),
        ..Frame::default()
    };
    // SAFETY: 测试持有绘制目标，返回前释放 GDI 对象。
    unsafe {
        let memory = CreateCompatibleDC(std::ptr::null_mut());
        let (w,h)=crate::overlay::dimensions(&about);
        let bitmap = CreateBitmap(w,h, 1, 32, std::ptr::null());
        assert!(!memory.is_null() && !bitmap.is_null());
        let old = SelectObject(memory, bitmap);
        crate::overlay::draw_for_test(memory, &about);
        SelectObject(memory, old);
        DeleteObject(bitmap);
        DeleteDC(memory);
    }
}

/// `MANDYMENU_SHOT=<file.bmp>`: the box as the menu would draw it, to look at.
#[test]
fn the_box_can_be_drawn() {
    use crate::overlay::{Frame, Mode, Row};
    let frame = Frame {
        revision: 1, english: false, tab: Some(3), breadcrumb: "主菜单".into(), title: "物品".into(), mode: Mode::Rows,
        tabs: ["玩家", "角色", "载具", "物品", "传送", "地点", "世界", "设置", "关于"].into_iter().map(str::to_owned).collect(),
        rows: ["增加现金 $100", "增加现金 $1,000", "增加现金 $10,000"].into_iter()
            .map(|name| Row { name: name.into(), value: "执行".into(), enabled: true, on: false }).collect(),
        first: 0, picked: 0,
        detail: "确认一次，将所选金额加入当前角色的随身现金。\n\n随身现金 · $1,250\n随身现金上限 · $20,000".into(),
        note: "准备就绪".into(),
        ..Frame::default()
    };
    draw_test_frame(&frame, std::env::var_os("MANDYMENU_SHOT").as_deref(), true);
}

pub(crate) fn draw_test_frame(frame: &crate::overlay::Frame, path: Option<&std::ffi::OsStr>, sample: bool) {
    use windows_sys::Win32::Graphics::Gdi::*;
    let (w,h)=crate::overlay::test_dimensions(frame);
    // SAFETY: GDI objects of our own, freed below.
    unsafe {
        let screen = GetDC(std::ptr::null_mut());
        let memory = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(memory, bitmap);
        crate::overlay::draw_for_test(memory, frame);
        if sample {
            assert_eq!(GetPixel(memory, 0, 1), 0xA34FFF);
            assert_eq!(GetPixel(memory, w - 1, 1), 0xFFEB5C);
            assert_ne!(GetPixel(memory, 680, 320), GetPixel(memory, 100, 320));
            assert_eq!(GetPixel(memory, 26, 171), 0xA34FFF);
        }
        SelectObject(memory, old);
        if let Some(path) = path {
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = w;
            info.bmiHeader.biHeight = h;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            let mut pixels = vec![0u8; (w * h * 4) as usize];
            GetDIBits(memory, bitmap, 0, h as u32, pixels.as_mut_ptr().cast(), &mut info, DIB_RGB_COLORS);
            let mut file = Vec::new();
            file.extend(b"BM");
            file.extend(((54 + pixels.len()) as u32).to_le_bytes());
            file.extend([0u8; 4]);
            file.extend(54u32.to_le_bytes());
            file.extend(40u32.to_le_bytes());
            file.extend(w.to_le_bytes());
            file.extend(h.to_le_bytes());
            file.extend(1u16.to_le_bytes());
            file.extend(32u16.to_le_bytes());
            file.extend([0u8; 24]);
            file.extend(&pixels);
            std::fs::write(path, file).unwrap();
        }
        DeleteObject(bitmap);
        DeleteDC(memory);
        ReleaseDC(std::ptr::null_mut(), screen);
        assert!(w > 200 && h > 200, "box {w}x{h}");
    }
}

#[test]
fn menu_capture_blocks_keyboard_mouse_and_simulated_gamepad() {
    use crate::start::menu_read_kinds;
    const KEYBOARD: u32 = 0x10;
    const MOUSE: u32 = 0x20;
    const GAMEPAD: u32 = 0x4_0000;
    assert_eq!(menu_read_kinds(MOUSE, false), 0);
    assert_eq!(menu_read_kinds(KEYBOARD | MOUSE | GAMEPAD, false), GAMEPAD);
    assert_eq!(menu_read_kinds(KEYBOARD | MOUSE | GAMEPAD, true), 0);
}

#[test]
fn shortcut_editor_blocks_keyboard_and_keeps_real_controller() {
    use crate::start::binding_read_kinds;
    const KEYBOARD: u32 = 0x10;
    const GAMEPAD: u32 = 0x4_0000;
    assert_eq!(binding_read_kinds(KEYBOARD | GAMEPAD, false), GAMEPAD);
    assert_eq!(binding_read_kinds(KEYBOARD | GAMEPAD, true), 0);
}

#[test]
fn title_probe_skips_a_header_crossing_into_an_uncommitted_page() {
    use windows_sys::Win32::System::Memory::{MEM_RELEASE, VirtualFree};

    // SAFETY: 测试拥有预留的两页，只提交第一页并写入自己的 PE 头。
    unsafe {
        let base = VirtualAlloc(std::ptr::null(), 0x2000, MEM_RESERVE, PAGE_READWRITE);
        assert!(!base.is_null());
        commit(base as usize, 0x1000);
        base.cast::<u16>().write(0x5A4D);
        (base as usize as *mut u8).add(0x3C).cast::<u32>().write(0x0FFE);
        assert!(!crate::start::title_for_test(base as usize));
        // 签名有效，SizeOfImage 落在第二页未提交的内存中。
        (base as usize as *mut u8).add(0x3C).cast::<u32>().write(0x0FB0);
        (base as usize as *mut u8).add(0x0FB0).cast::<u32>().write(0x4550);
        assert!(!crate::start::title_for_test(base as usize));
        assert_ne!(VirtualFree(base, 0, MEM_RELEASE), 0);
    }
}

#[test]
fn menu_keyboard_is_not_forwarded_to_the_game() {
    assert_eq!(crate::start::menu_read_kinds(0x10 | 0x20 | 0x40000, false), 0x40000);
}
