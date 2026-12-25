//! Getting the menu going inside someone's VIctory build: find the game's
//! image in the process, then make the game's input reads come through the
//! menu's tick first, the way our own build calls it (from GameInput's
//! `GetCurrentReading`, on whichever game thread reads input).

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, VirtualProtect, VirtualQuery};
use windows_sys::Win32::System::Threading::GetCurrentProcess;
use windows_sys::Win32::UI::Shell::SHGetFolderPathW;

#[path = "start_log.rs"]
mod start_log;

/// The game image's checks, as `spawn.rs` makes them: its cheat table and two
/// of the function pointers in it.
const CHEAT_TABLE: usize = 0x63B_6D10;
const CHEAT_8: usize = 0x301_3300;
const CHEAT_15: usize = 0x301_3470;
/// 该游戏构建固定的 GameInput 导入槽。
const GAMEINPUT_SLOT: usize = 0x679_3F10;
/// `IGameInput::GetCurrentReading`'s place in the interface.
const CURRENT_READING: usize = 4;

static ORIGINAL: AtomicUsize = AtomicUsize::new(0);
static STARTED: AtomicBool = AtomicBool::new(false);
static DRIVE_INPUT_ARMED: AtomicBool = AtomicBool::new(false);
static DRIVE_INPUT: AtomicBool = AtomicBool::new(false);
static DRIVE_READING_TIME: AtomicU64 = AtomicU64::new(0);
const DRIVE_GAMEPAD_KIND: u32 = 0x4_0000;

pub(crate) fn monitor_drive_input(active: bool) {
    DRIVE_INPUT_ARMED.store(active, Ordering::Relaxed);
    if !active {
        DRIVE_INPUT.store(false, Ordering::Relaxed);
        DRIVE_READING_TIME.store(0, Ordering::Relaxed);
    }
}

pub(crate) fn take_drive_input() -> bool { DRIVE_INPUT.swap(false, Ordering::Relaxed) }

pub(crate) fn latch_drive_input() { DRIVE_INPUT.store(true, Ordering::Relaxed); }

#[repr(C)]
#[derive(Default)]
struct DrivePadReading {
    buttons: u32,
    left_trigger: f32,
    right_trigger: f32,
    left_x: f32,
    left_y: f32,
    right_x: f32,
    right_y: f32,
}

impl DrivePadReading {
    fn manual_input(&self) -> bool {
        const HANDBRAKE: u32 = 0x4; // GameInput A，Darner 的 DriverHandbrake 也映射到此位。
        const EXIT_VEHICLE: u32 = 0x20; // GameInput Y，进入或离开载具。
        self.left_x.abs() > 0.25 || self.left_y.abs() > 0.25 || self.left_trigger > 0.12 ||
            self.right_trigger > 0.12 || self.buttons & (HANDBRAKE | EXIT_VEHICLE) != 0
    }
}

fn com_method(object: usize, offset: usize) -> Option<usize> {
    let read_pointer = |at| read_own_bytes::<{ size_of::<usize>() }>(at).map(usize::from_le_bytes).filter(|p| *p != 0);
    let table = read_pointer(object)?;
    let handler = read_pointer(table.checked_add(offset)?)?;
    // SAFETY: 来源是本次成功返回的 GameInput 读取。复核方法位于可执行页，读取对象仍归调用方持有。
    unsafe { region(handler) }.is_some_and(|info| info.Protect & 0xF0 != 0).then_some(handler)
}

fn pad_intent(reading: usize) -> bool {
    let Some(handler) = com_method(reading, 0xB0) else { return false };
    let mut pad = DrivePadReading::default();
    // SAFETY: Xbox GameInputReading 的 0xB0 方法接收对象地址与 28 字节游戏手柄状态。
    let gamepad = unsafe { std::mem::transmute::<usize, extern "system" fn(usize, *mut DrivePadReading) -> bool>(handler) };
    gamepad(reading, &mut pad) && pad.manual_input()
}

fn reading_timestamp(reading: usize) -> Option<u64> {
    let handler = com_method(reading, 0x28)?;
    // SAFETY: GameInputReading 的时间戳方法仅接收对象地址。
    let timestamp = unsafe { std::mem::transmute::<usize, extern "system" fn(usize) -> u64>(handler) };
    Some(timestamp(reading))
}

fn release_reading(reading: usize) {
    let Some(handler) = com_method(reading, 0x10) else { return };
    // SAFETY: 仅释放本插件从 GameInput 主动取得的读取对象。
    let release = unsafe { std::mem::transmute::<usize, extern "system" fn(usize) -> u32>(handler) };
    release(reading);
}

fn observe_drive_reading(input: usize, reading: usize) {
    if !crate::overlay::focused() {
        monitor_drive_input(false);
        return;
    }
    if reading == 0 { return }
    let Some(handler) = com_method(reading, 0x18) else { return };
    // SAFETY: Xbox GameInputReading 的 GetInputKind 只接收读数对象地址。
    let kind = unsafe { std::mem::transmute::<usize, extern "system" fn(usize) -> u32>(handler) };
    if kind(reading) & DRIVE_GAMEPAD_KIND == 0 { return }
    let present = reading_timestamp(reading).unwrap_or(0);
    let since = if present == 0 { 0 } else { DRIVE_READING_TIME.fetch_max(present, Ordering::Relaxed) };
    if pad_intent(reading) { latch_drive_input(); return; }
    if since == 0 || present <= since { return }
    let Some(handler) = com_method(input, 0x30) else { return };
    // SAFETY: Xbox IGameInput 的 0x30 方法沿着引用读取对象所属设备查找前一个 Gamepad 读取。
    let previous = unsafe { std::mem::transmute::<usize, extern "system" fn(usize, usize, u32, usize, *mut usize) -> i32>(handler) };
    let mut cursor = reading;
    // 找回两次游戏读取之间短暂按下后又松开的驾驶输入。读取历史不转交给游戏。
    for _ in 0..16 {
        let mut item = 0;
        let status = previous(input, cursor, DRIVE_GAMEPAD_KIND, 0, &mut item);
        if cursor != reading { release_reading(cursor); }
        if status < 0 || item == 0 { return; }
        cursor = item;
        if reading_timestamp(item).is_none_or(|timestamp| timestamp <= since) { break; }
        if pad_intent(item) { latch_drive_input(); break; }
    }
    if cursor != reading { release_reading(cursor); }
}

/// Called once, from `DllMain`: the rest runs on a thread of its own.
pub fn begin() {
    if STARTED.swap(true, Ordering::Relaxed) {
        return;
    }
    std::thread::Builder::new()
        .name("mandymenu".into())
        .spawn(|| {
            if let Err(why) = std::panic::catch_unwind(run) {
                tracing::error!(?why, "mandymenu: stopped");
            }
        })
        .ok();
}

/// The menu's data folder, made if missing: `VICTORY_SPAWN_DATA` when set,
/// else `Documents\MandyMenu`.
fn data_folder() -> Option<std::path::PathBuf> {
    if let Some(set) = std::env::var_os("VICTORY_SPAWN_DATA").filter(|v| !v.is_empty()) {
        let folder = std::path::PathBuf::from(set);
        std::fs::create_dir_all(&folder).ok()?;
        return Some(folder);
    }
    let mut path = [0u16; 260];
    // SAFETY: CSIDL_PERSONAL (5) into a MAX_PATH buffer.
    let hr = unsafe { SHGetFolderPathW(std::ptr::null_mut(), 5, std::ptr::null_mut(), 0, path.as_mut_ptr()) };
    if hr < 0 {
        return None;
    }
    let n = path.iter().position(|&c| c == 0).unwrap_or(0);
    let folder = std::path::PathBuf::from(String::from_utf16_lossy(&path[..n])).join("MandyMenu");
    std::fs::create_dir_all(&folder).ok()?;
    Some(folder)
}

/// A log of what the menu does, `mandymenu.log` in the data folder.
fn log_to(folder: &std::path::Path) {
    if let Ok(file) = start_log::open(folder) {
        let _ = tracing_subscriber::fmt()
            .with_writer(std::sync::Mutex::new(file))
            .with_ansi(false)
            .with_max_level(tracing::Level::INFO)
            .try_init();
    }
}

/// 在当前进程中查找 Darner 宿主导出符号：优先主模块（Classic `darner.exe`），
/// 未命中时回退至 Native 运行时模块（`darner_native.dll`）。
pub(crate) unsafe fn resolve_darner_export(name: &std::ffi::CStr) -> Option<unsafe extern "system" fn() -> isize> {
    const NATIVE_DLL: &[u16] = &[
        b'd' as u16, b'a' as u16, b'r' as u16, b'n' as u16, b'e' as u16, b'r' as u16,
        b'_' as u16, b'n' as u16, b'a' as u16, b't' as u16, b'i' as u16, b'v' as u16,
        b'e' as u16, b'.' as u16, b'd' as u16, b'l' as u16, b'l' as u16, 0,
    ];
    // SAFETY: 仅查询当前进程已加载模块的导出表，不加载新模块。
    unsafe {
        let main = GetModuleHandleW(std::ptr::null());
        if !main.is_null()
            && let Some(sym) = GetProcAddress(main, name.as_ptr().cast())
        {
            return Some(sym);
        }
        let native = GetModuleHandleW(NATIVE_DLL.as_ptr());
        if !native.is_null() {
            return GetProcAddress(native, name.as_ptr().cast());
        }
        None
    }
}

/// 返回宿主 `darner.exe` 对应的 `mods` 目录：Classic 为 `<exe_dir>\mods`，
/// Native（`<root>\native\darner.exe`）自动上溯至 `<root>\mods`。
pub(crate) fn darner_mods_root() -> Option<std::path::PathBuf> {
    let host = std::env::current_exe().ok()?;
    darner_mods_root_for(&host)
}

fn darner_mods_root_for(host: &std::path::Path) -> Option<std::path::PathBuf> {
    if !host
        .file_name()?
        .to_str()?
        .eq_ignore_ascii_case("darner.exe")
    {
        return None;
    }
    let dir = host.parent()?;
    let direct = dir.join("mods");
    if direct.is_dir() {
        return Some(direct);
    }
    if dir
        .file_name()
        .and_then(|v| v.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case("native"))
        && let Some(parent) = dir.parent()
    {
        let upper = parent.join("mods");
        if upper.is_dir() {
            return Some(upper);
        }
    }
    Some(direct)
}

/// Native 模式宿主注册回调：不依赖 `GameInputCreate`，直接挂入 `darner_native.dll` 每帧输入钩子。
unsafe fn hook_native_host() -> bool {
    type NativeHostApi = unsafe extern "system" fn(u32, usize, usize) -> i64;
    // SAFETY: 仅调用约定好的整型 ABI `DarnerNativeMenuHostV1`。
    let Some(raw) = (unsafe { resolve_darner_export(c"DarnerNativeMenuHostV1") }) else {
        return false;
    };
    let api = unsafe { std::mem::transmute::<unsafe extern "system" fn() -> isize, NativeHostApi>(raw) };
    if unsafe { api(0, 0, 0) } != 1 {
        return false;
    }
    let cb = native_host_tick as *const () as usize;
    unsafe { api(1, cb, 0) == 1 }
}

extern "system" fn native_host_tick(flags: u32) -> u32 {
    const FLAG_FOCUSED: u32 = 1 << 0;
    const FLAG_MANUAL_DRIVE: u32 = 1 << 1;
    const RET_MENU_CAPTURED: u32 = 1 << 0;
    const RET_BINDING_CAPTURED: u32 = 1 << 1;
    if DRIVE_INPUT_ARMED.load(Ordering::Relaxed) {
        if flags & FLAG_FOCUSED == 0 {
            monitor_drive_input(false);
        } else if flags & FLAG_MANUAL_DRIVE != 0 {
            latch_drive_input();
        }
    }
    let _ = std::panic::catch_unwind(crate::spawn::tick);
    let mut ret = 0u32;
    #[cfg(mandy_v3)]
    {
        let editing = crate::overlay::binding_capture();
        if crate::overlay::keyboard_active() || crate::overlay::capture_active() || editing {
            ret |= RET_MENU_CAPTURED;
        }
        if editing {
            ret |= RET_BINDING_CAPTURED;
        }
    }
    ret
}

fn run() {
    let folder = data_folder();
    if let Some(folder) = &folder {
        log_to(folder);
    }
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "mandymenu: loaded");
    if std::env::var_os("VICTORY_SPAWN").is_some_and(|v| v == "0") {
        tracing::info!("mandymenu: VICTORY_SPAWN=0, staying off");
        return;
    }
    // SAFETY: the process's own main image.
    if unsafe { built_in() } {
        tracing::info!("mandymenu: this VIctory build has MandyMenu built in (start it with VICTORY_SPAWN=1); staying off");
        return;
    }
    // The menu's own switches (spawn.rs reads them).
    // SAFETY: before the menu's first tick, which is the first to read them;
    // no other code in the process reads these names.
    unsafe {
        std::env::set_var("VICTORY_SPAWN", "1");
        if let Some(folder) = &folder
            && std::env::var_os("VICTORY_SPAWN_DATA").is_none()
        {
            std::env::set_var("VICTORY_SPAWN_DATA", folder);
        }
    }
    crate::overlay::start();
    let mut said = false;
    loop {
        // 进程中的候选地址通过 Windows 复制读取。
        match find_title() {
            Some(base) => {
                tracing::info!(base = format_args!("{base:#x}"), "mandymenu: found the game");
                // SAFETY: 优先尝试 Native 模式导出桥，未命中再回退 Classic GameInput IAT 钩子。
                if unsafe { hook_native_host() } {
                    tracing::info!("mandymenu: on via DarnerNativeMenuHostV1 (Home opens the menu)");
                    return;
                }
                // SAFETY: the checked game image.
                if unsafe { hook_input(base) } {
                    tracing::info!("mandymenu: on (Home opens the menu)");
                    return;
                }
            }
            None if !said => {
                said = true;
                tracing::info!("mandymenu: waiting for the game (GTA VI, Xbox Series 1.0.2.1)");
            }
            None => {}
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// Whether victory.exe is a build with MandyMenu inside (ours): then that one
/// is used, never both.
unsafe fn built_in() -> bool {
    const MARK: &[u8] = b"spawn: MandyMenu on (F5";
    unsafe {
        let base = GetModuleHandleW(std::ptr::null()) as usize;
        if base == 0 {
            return false;
        }
        let pe = base + *((base + 0x3C) as *const u32) as usize;
        let sections = *((pe + 6) as *const u16) as usize;
        let first = pe + 0x18 + *((pe + 0x14) as *const u16) as usize;
        for i in 0..sections {
            let header = first + i * 40;
            let size = *((header + 8) as *const u32) as usize;
            let at = *((header + 12) as *const u32) as usize;
            let flags = *((header + 36) as *const u32);
            if flags & 0x4000_0000 == 0 || size == 0 {
                continue;
            }
            let bytes = std::slice::from_raw_parts((base + at) as *const u8, size);
            if bytes.windows(MARK.len()).any(|w| w == MARK) {
                return true;
            }
        }
        false
    }
}

fn readable(protect: u32) -> bool {
    protect & 0x100 == 0 && protect & (0x02 | 0x04 | 0x08 | 0x20 | 0x40 | 0x80) != 0
}

/// The committed, readable region `at` is in, if it is.
unsafe fn region(at: usize) -> Option<MEMORY_BASIC_INFORMATION> {
    unsafe {
        let mut info: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
        let n = VirtualQuery(at as *const _, &mut info, size_of::<MEMORY_BASIC_INFORMATION>());
        (n != 0 && info.State == MEM_COMMIT && readable(info.Protect)).then_some(info)
    }
}

/// 候选分配可以在扫描线程与游戏线程之间变化，地址属性只用于筛选。
fn is_title(base: usize) -> bool {
    let Some(header) = read_own_bytes::<64>(base) else { return false };
    if header[..2] != *b"MZ" { return false }
    let offset = u32::from_le_bytes([header[60], header[61], header[62], header[63]]) as usize;
    if !(0x40..0x1000).contains(&offset) { return false }
    let Some(pe) = base.checked_add(offset).and_then(read_own_bytes::<0x54>) else { return false };
    if pe[..4] != *b"PE\0\0" { return false }
    let size = u32::from_le_bytes([pe[0x50], pe[0x51], pe[0x52], pe[0x53]]) as usize;
    if size < CHEAT_TABLE + 16 * size_of::<usize>() { return false }
    let Some(table) = base.checked_add(CHEAT_TABLE) else { return false };
    // SAFETY: 仅通过 Windows 查询地址区域属性，随后另行复制校验字节。
    if !unsafe { region(table) }.is_some_and(|info| info.AllocationBase as usize == base) {
        return false;
    }
    let Some(bytes) = read_own_bytes::<{ 16 * size_of::<usize>() }>(table) else { return false };
    let entries = bytes.as_chunks::<{ size_of::<usize>() }>().0;
    base.checked_add(CHEAT_8) == Some(usize::from_le_bytes(entries[8]))
        && base.checked_add(CHEAT_15) == Some(usize::from_le_bytes(entries[15]))
}

/// 扫描当前进程的内存区域，只对分配起始页进行识别。
fn find_title() -> Option<usize> {
    let mut at = 0x1_0000usize;
    while at < 0x7FFF_FFFF_0000 {
        // SAFETY: Windows 将区域描述写入当前栈上的有效缓冲区。
        let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        if unsafe { VirtualQuery(at as *const _, &mut info, size_of::<MEMORY_BASIC_INFORMATION>()) } == 0 {
            break;
        }
        let base = info.BaseAddress as usize;
        if info.State == MEM_COMMIT
            && base == info.AllocationBase as usize
            && readable(info.Protect)
            && info.RegionSize >= 0x1000
            && is_title(base)
        {
            return Some(base);
        }
        let next = base.checked_add(info.RegionSize.max(0x1000))?;
        if next <= at { break }
        at = next;
    }
    None
}

/// 通过 Windows 读取本进程内存，由系统验证地址范围并复制数据。
fn read_own_bytes<const LEN: usize>(address: usize) -> Option<[u8; LEN]> {
    let mut bytes = [0; LEN];
    // SAFETY: 目标是当前进程，输出缓冲区至少有 LEN 字节。
    let copied = unsafe {
        ReadProcessMemory(
            GetCurrentProcess(), address as *const _, bytes.as_mut_ptr().cast(), LEN, std::ptr::null_mut(),
        )
    };
    (copied != 0).then_some(bytes)
}

/// 从当前进程中已确认身份的游戏映像读取 VIctory 绑定的 GameInput 入口。
fn prepared_gameinput_slot(base: usize) -> Option<usize> {
    let slot = base.checked_add(GAMEINPUT_SLOT)?;
    // SAFETY: region 通过系统查询映像所在的内存区域。
    let source = unsafe { region(slot) }?;
    if source.AllocationBase as usize != base {
        return None;
    }
    let bound = usize::from_ne_bytes(read_own_bytes(slot)?);
    // SAFETY: 查询地址属性及当前进程的主模块，不调用槽位内容。
    let target = unsafe { region(bound) }?;
    let host = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
    let executable = matches!(target.Protect & 0xff, PAGE_EXECUTE | PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY);
    (host != 0 && target.AllocationBase as usize == host && executable).then_some(bound)
}

/// GameInput's import slot in the game, once the emulator has filled it.
unsafe fn gameinput_slot(base: usize) -> Option<usize> {
    unsafe {
        let pe = base + *((base + 0x3C) as *const u32) as usize;
        let size = *((pe + 0x50) as *const u32) as usize;
        let imports = *((pe + 0x18 + 0x78) as *const u32) as usize;
        const DESCRIPTOR_SIZE: usize = 20;
        if imports == 0 || imports > size.saturating_sub(DESCRIPTOR_SIZE) {
            return None;
        }
        let mut d = base + imports;
        // VIctory 把导入目录指向空终止项，实际导入槽由加载器另行绑定。
        if *((pe + 0x18 + 0x7C) as *const u32) as usize == DESCRIPTOR_SIZE {
            let descriptor = read_own_bytes::<DESCRIPTOR_SIZE>(d)?;
            if descriptor[12..16] == [0; 4] {
                if descriptor != [0; DESCRIPTOR_SIZE] || !is_title(base) {
                    return None;
                }
                return prepared_gameinput_slot(base);
            }
        }
        while *((d + 12) as *const u32) != 0 {
            let name = std::ffi::CStr::from_ptr((base + *((d + 12) as *const u32) as usize) as *const i8);
            if name.to_bytes().to_ascii_lowercase().starts_with(b"gameinput") {
                let slot = base + *((d + 16) as *const u32) as usize;
                let bound = *(slot as *const usize);
                if slot - base != GAMEINPUT_SLOT {
                    tracing::info!(slot = format_args!("{:#x}", slot - base), "mandymenu: GameInput's import is not where this build has it");
                }
                // Filled: a function outside the image (unfilled, it names the import).
                return (bound != 0 && bound >> 63 == 0 && !(base..base + size).contains(&bound)).then_some(bound);
            }
            d += 20;
        }
        None
    }
}

/// Makes GameInput's `GetCurrentReading` call the menu's tick first.
unsafe fn hook_input(base: usize) -> bool {
    unsafe {
        let Some(create) = gameinput_slot(base) else { return false };
        let mut object = 0usize;
        let hr = std::mem::transmute::<usize, unsafe extern "system" fn(*mut usize) -> i32>(create)(&mut object);
        if hr < 0 || object == 0 {
            tracing::warn!(hr, "mandymenu: GameInputCreate failed");
            return false;
        }
        let vtable = *(object as *const usize);
        let slot = (vtable + 8 * CURRENT_READING) as *mut usize;
        if *slot == current_reading as *const () as usize {
            return true;
        }
        let mut old = 0u32;
        if VirtualProtect(slot.cast(), 8, 0x04, &mut old) == 0 {
            tracing::warn!("mandymenu: GameInput's table could not be written");
            return false;
        }
        ORIGINAL.store(*slot, Ordering::SeqCst);
        *slot = current_reading as *const () as usize;
        let mut ignored = 0u32;
        VirtualProtect(slot.cast(), 8, old, &mut ignored);
        true
    }
}

/// `IGameInput::GetCurrentReading`: the menu's tick, then the emulator's own.
extern "system" fn current_reading(this: usize, kind: u32, device: usize, out: usize) -> i32 {
    let _ = std::panic::catch_unwind(crate::spawn::tick);
    let original = ORIGINAL.load(Ordering::Relaxed);
    // SAFETY: 这是被替换的原始 COM 方法，签名与当前调用一致。
    let original = unsafe { std::mem::transmute::<usize, extern "system" fn(usize, u32, usize, usize) -> i32>(original) };
    let watch_drive = kind & DRIVE_GAMEPAD_KIND != 0 && DRIVE_INPUT_ARMED.load(Ordering::Relaxed);
    #[cfg(mandy_v3)]
    let kind = {
        let editing = crate::overlay::binding_capture();
        let filtered = if crate::overlay::keyboard_active() || crate::overlay::capture_active() || editing {
            menu_read_kinds(kind, simulated_mouse_capture())
        } else {
            kind
        };
        let filtered = if editing { binding_read_kinds(filtered, simulated_mouse_capture()) } else { filtered };
        if watch_drive && filtered & DRIVE_GAMEPAD_KIND == 0 {
            let mut pad = 0usize;
            if original(this, DRIVE_GAMEPAD_KIND, device, std::ptr::from_mut(&mut pad) as usize) >= 0 && pad != 0 {
                observe_drive_reading(this, pad);
                release_reading(pad);
            }
        }
        if kind != 0 && filtered == 0 {
            if out != 0 {
                // SAFETY: GetCurrentReading 的输出参数指向调用者提供的指针槽。
                unsafe { (out as *mut usize).write(0) };
            }
            return 0x838A_0003u32 as i32;
        }
        filtered
    };
    let result = original(this, kind, device, out);
    if result >= 0 && kind & DRIVE_GAMEPAD_KIND != 0 && out != 0 && watch_drive &&
        let Some(bytes) = read_own_bytes::<{ size_of::<usize>() }>(out) {
        observe_drive_reading(this, usize::from_le_bytes(bytes));
    }
    result
}

#[cfg(test)]
#[test]
fn darner_mods_root_resolves_both_classic_and_native_layouts() {
    let tmp = std::env::temp_dir().join(format!("mandy-mods-root-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let mods = tmp.join("mods");
    let native = tmp.join("native");
    std::fs::create_dir_all(&mods).unwrap();
    std::fs::create_dir_all(&native).unwrap();
    assert_eq!(darner_mods_root_for(&tmp.join("darner.exe")), Some(mods.clone()));
    assert_eq!(darner_mods_root_for(&native.join("darner.exe")), Some(mods.clone()));
    assert_eq!(darner_mods_root_for(&tmp.join("other.exe")), None);
    let _ = std::fs::remove_dir_all(&tmp);
}

#[cfg(test)]
#[test]
fn manual_driving_input_accepts_steering_pedals_and_handbrake() {
    assert!(DrivePadReading { left_x: -0.4, ..DrivePadReading::default() }.manual_input());
    assert!(DrivePadReading { right_trigger: 0.3, ..DrivePadReading::default() }.manual_input());
    assert!(DrivePadReading { buttons: 4, ..DrivePadReading::default() }.manual_input());
    assert!(DrivePadReading { buttons: 0x20, ..DrivePadReading::default() }.manual_input());
    assert!(!DrivePadReading { right_x: 1.0, left_x: 0.05, ..DrivePadReading::default() }.manual_input());
}

/// Darner 的模拟鼠标会通过手柄轴和扳机上报移动和点击。
#[cfg(mandy_v3)]
fn simulated_mouse_capture() -> bool {
    static SIMULATED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SIMULATED.get_or_init(|| {
        std::env::var_os("DARNER_MOUSE_CAPTURE").is_some_and(|value| value == "1")
            && !std::env::var_os("DARNER_CONTROLS").is_some_and(|value| {
                value.eq_ignore_ascii_case("gamepad") || value.eq_ignore_ascii_case("dualsense")
            })
    })
}

#[cfg(mandy_v3)]
pub(crate) fn menu_read_kinds(kind: u32, simulated: bool) -> u32 {
    const MOUSE: u32 = 0x20;
    const KEYBOARD: u32 = 0x10;
    const GAMEPAD: u32 = 0x4_0000;
    kind & !(KEYBOARD | MOUSE | if simulated { GAMEPAD } else { 0 })
}

#[cfg(mandy_v3)]
pub(crate) fn binding_read_kinds(kind: u32, simulated: bool) -> u32 {
    const KEYBOARD: u32 = 0x10;
    const GAMEPAD: u32 = 0x4_0000;
    kind & !(KEYBOARD | if simulated { GAMEPAD } else { 0 })
}

#[cfg(test)]
pub(crate) unsafe fn find_title_for_test() -> Option<usize> {
    find_title()
}

#[cfg(test)]
pub(crate) unsafe fn hook_input_for_test(base: usize) -> bool {
    // SAFETY: as hook_input.
    unsafe { hook_input(base) }
}

#[cfg(test)]
pub(crate) fn title_for_test(base: usize) -> bool {
    is_title(base)
}
