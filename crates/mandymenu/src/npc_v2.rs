//! 光标只选择已投影的实体。收藏使用模型和可读取的外观部件，场景句柄只用于当次操作。
use super::*;
use crate::overlay::Sight;
use std::sync::atomic::AtomicBool;
use std::{fs, io, io::Write, path::Path};

#[derive(Default, Clone, Copy, Debug, PartialEq)]
#[repr(C)]
struct Sample {
    model: u64,
    handle: u32,
    pop: u32,
    metres: f32,
    x: f32,
    y: f32,
    top: f32,
    bottom: f32,
}
const _: () = assert!(size_of::<Sample>() == 40);
impl Sample {
    fn id(self) -> (u32, u64) {
        (self.handle, self.model)
    }
    fn bounds(self, w: i32, h: i32) -> [i32; 4] {
        let mid = (self.x * w as f32).round() as i32;
        let top = (self.top * h as f32).round() as i32;
        let bottom = (self.bottom * h as f32).round() as i32;
        let r = ((bottom - top) * 18 / 100).max(5);
        [mid - r, top, mid + r, bottom]
    }
}
fn pointed(all: &[Sample], [x, y, w, h]: [i32; 4]) -> Option<Sample> {
    if !(0..w).contains(&x) || !(0..h).contains(&y) {
        return None;
    }
    all.iter()
        .copied()
        .filter_map(|p| {
            let [l, t, r, b] = p.bounds(w, h);
            if !(l..=r).contains(&x) || !(t..=b).contains(&y) {
                return None;
            }
            let centre = (x - (l + r) / 2).abs();
            Some((p, centre))
        })
        .min_by(|(a, x), (b, y)| x.cmp(y).then(a.metres.total_cmp(&b.metres)).then(a.handle.cmp(&b.handle)))
        .map(|(p, _)| p)
}

pub(in super::super) static PENDING: AtomicBool = AtomicBool::new(false);
static SNAP: Mutex<Option<(Instant, Vec<Sample>, bool)>> = Mutex::new(None);
unsafe extern "C" {
    fn mandy_npc_project(base: usize, out: *mut Sample, capacity: i32) -> i32;
}
pub(super) fn script_tick(base: usize) {
    if !PENDING.load(Ordering::Acquire) {
        return;
    }
    let Ok(mut slot) = SNAP.try_lock() else { return };
    if !PENDING.swap(false, Ordering::AcqRel) {
        return;
    }
    let mut samples = vec![Sample::default(); 128];
    // SAFETY: 只在已校验的脚本线程持有游戏桥时调用，缓冲区长度等于传入容量。
    let count = unsafe { mandy_npc_project(base, samples.as_mut_ptr(), 128) };
    samples.truncate(count.max(0) as usize);
    samples.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.handle.cmp(&b.handle)));
    *slot = Some((Instant::now(), samples, count < 0));
}

// 只使用仍然属于同一代的角色，禁止把槽位重用当作原目标。
pub(in super::super) unsafe fn exact(base: usize, handle: u32, model: u64) -> Option<usize> {
    if base == 0 || (handle >> 17) & 31 != 3 || model == 0 {
        return None;
    }
    // SAFETY: 调用者提供已核对的游戏映像，完整句柄先经过活动槽位验证。
    unsafe {
        let me = *((base + PLAYER_PED) as *const usize);
        let entity = by_handle(base, handle)?;
        if me == 0 || me == entity {
            return None;
        }
        let ptr = *((entity + ENTITY_MODEL) as *const usize);
        if ptr == 0 || *((ptr + MODEL_HASH) as *const u64) != model {
            return None;
        }
        Some(entity)
    }
}

#[derive(Default, Debug, PartialEq, Clone)]
struct Library(Vec<(u64, String)>);
const FILE: &str = "npc-models-v1.txt";
const HEADER: &str = "# MandyMenu npc-models-v1";
impl Library {
    fn load(file: &Path) -> io::Result<Self> {
        let text = match fs::read_to_string(file) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            other => other?,
        };
        let mut lines = text.trim_start_matches('\u{feff}').lines();
        let bad = || io::Error::from(io::ErrorKind::InvalidData);
        if lines.next() != Some(HEADER) {
            return Err(bad());
        }
        let mut rows = Vec::new();
        for line in lines {
            let (key, name) = line.split_once('\t').ok_or_else(bad)?;
            let model = u64::from_str_radix(key, 16).map_err(|_| bad())?;
            if key.len() != 16
                || !key.bytes().all(|c| c.is_ascii_hexdigit())
                || model == 0
                || name.trim().is_empty()
                || name.chars().any(char::is_control)
                || name.chars().count() > 64
                || rows.iter().any(|(m, _)| *m == model)
            {
                return Err(bad());
            }
            rows.push((model, name.to_owned()));
        }
        Ok(Self(rows))
    }
    fn update(&mut self, file: &Path, model: u64, add: bool) -> io::Result<()> {
        if *self != Self::load(file)? || model == 0 || self.0.iter().any(|(m, _)| *m == model) == add {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut next = self.clone();
        if add {
            next.0.push((model, format!("NPC · {model:016X}")))
        } else {
            next.0.retain(|(m, _)| *m != model)
        }
        let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
        let mut f = fs::File::create_new(&tmp)?;
        let write = || -> io::Result<()> {
            writeln!(f, "{HEADER}")?;
            for (m, name) in &next.0 {
                writeln!(f, "{m:016X}\t{name}")?
            }
            f.sync_all()?;
            drop(f);
            if *self != Self::load(file)? {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            fs::rename(&tmp, file)
        };
        if let Err(e) = write() {
            let _ = fs::remove_file(tmp);
            return Err(e);
        }
        *self = next;
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Book {
    saved: Library,
    appearances: avatar::Library,
    locked: Option<Sample>,
    lost: bool,
    pub(super) aim: Option<Aim>,
}
impl Book {
    pub(super) fn load() -> Self {
        let saved = path().and_then(|p| Library::load(&p.with_file_name(FILE)).ok()).unwrap_or_default();
        Self { saved, appearances: avatar::Library::load(), ..Self::default() }
    }
    fn change(&mut self, model: u64, add: bool) -> bool {
        path().is_some_and(|p| self.saved.update(&p.with_file_name(FILE), model, add).is_ok())
    }
    pub(super) fn count(&self) -> usize {
        self.saved.0.len()
    }
    pub(super) fn refresh(&mut self, base: usize) {
        if base == 0 {
            self.lost = true;
            return;
        }
        if let Some(p) = self.locked
            && !self.lost
        {
            // SAFETY: 菜单 tick 只复核完整句柄与当前模型。
            self.lost = unsafe { with_script_lock(base, || exact(base, p.handle, p.model)) }.is_none();
        }
    }
    pub(super) fn model(&self, index: usize) -> Option<u64> {
        self.saved.0.get(index).map(|r| r.0)
    }
    fn blocked(&self) -> Option<(&'static str, &'static str)> {
        match self.locked {
            None => Some(("请先选取", "Pick first")),
            _ if self.lost => Some(("目标已离场", "Target lost")),
            _ => None,
        }
    }
}

#[derive(Default)]
pub(super) struct Aim {
    current: Option<Sample>,
    last_pointer: Option<[i32; 4]>,
    keyboard: bool,
    down: Option<(u32, u64)>,
    held: bool,
    right: bool,
    pub(super) sight: Sight,
}
pub(super) fn cancel(menu: &mut Menu) {
    PENDING.store(false, Ordering::Release);
    menu.npc.aim = None;
    menu.keys.stop_repeat();
    menu.revise();
    menu.notice("已取消选取", "Selection cancelled");
}
pub(super) fn aim_input(st: &mut State, base: usize, cmd: Option<Command>) {
    let menu = &mut st.v3;
    let aim = menu.npc.aim.as_mut().unwrap();
    let right = key_down(2);
    if matches!(cmd, Some(Command::Back | Command::Toggle)) || right && !aim.right {
        cancel(menu);
        return;
    }
    aim.right = right;
    let Some(pointer) = crate::overlay::scene_pointer() else {
        cancel(menu);
        return;
    };
    let Ok(snapshot) = SNAP.try_lock() else { return };
    let age = snapshot.as_ref().map(|(at, _, _)| at.elapsed());
    if age.is_none_or(|d| d >= Duration::from_millis(33)) {
        PENDING.store(true, Ordering::Release)
    }
    let fresh = age.is_some_and(|d| d < Duration::from_millis(250));
    let Some((_, samples, error)) = snapshot.as_ref() else { return };
    let samples = if fresh { samples.as_slice() } else { &[] };
    if aim.last_pointer != Some(pointer) {
        aim.keyboard = false;
        aim.last_pointer = Some(pointer)
    }
    let cycle = matches!(cmd, Some(Command::Left | Command::Right));
    let old = aim.current.and_then(|p| samples.iter().position(|s| s.id() == p.id()));
    if cycle {
        aim.keyboard = true
    }
    aim.current = if cycle && !samples.is_empty() {
        let next = cmd == Some(Command::Right);
        let i =
            old.map_or(if next { 0 } else { samples.len() - 1 }, |i| move_selection(i, next, samples.len()));
        Some(samples[i])
    } else if aim.keyboard {
        old.map(|i| samples[i])
    } else {
        pointed(samples, pointer)
    };
    let [_, _, w, h] = pointer;
    let p = aim.current;
    aim.sight = Sight {
        width: w,
        height: h,
        failed: *error,
        selected: p.map(|s| (s.handle, s.model, s.metres, s.bounds(w, h))),
    };
    let target = p.map(Sample::id);
    let painted = crate::overlay::painted_npc(menu.revision);
    let left = key_down(1);
    let hit = pointed(samples, pointer).map(Sample::id);
    if left && !aim.held {
        aim.down = hit.filter(|id| Some(*id) == painted)
    }
    let click = !left && aim.held && aim.down.take().is_some_and(|id| Some(id) == hit);
    aim.held = left;
    if !(click || cmd == Some(Command::Confirm)) || target != painted || (click && hit != target) {
        return;
    }
    let Some(p) = p else { return };
    drop(snapshot);
    // SAFETY: 只接受与屏幕上刚刚确认的编号和模型都相同的角色。
    if unsafe { with_script_lock(base, || exact(base, p.handle, p.model)) }.is_none() {
        return;
    }
    cancel(menu);
    menu.npc.locked = Some(p);
    menu.npc.lost = false;
    if let Some((_, cursor)) = st.stack.last_mut() {
        *cursor = 1
    }
    menu.nav.view = View::Extra(ExtraPage::Locked, 0);
    menu.top = 0;
    menu.free = false;
    menu.notice("已锁定目标", "Target locked")
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Op {
    Pick,
    Copy,
    Control,
    Keep,
    Spawn(usize, bool),
    Cancel,
    Remove(usize),
}
use Op::*;
pub(super) fn count(menu: &Menu, page: ExtraPage) -> usize {
    match page {
        ExtraPage::Locked if menu.npc.locked.is_none() => 1,
        ExtraPage::Locked => 5,
        ExtraPage::Saved(_) => 3,
        ExtraPage::Remove(_) => 2,
        _ => menu.npc.count(),
    }
}
pub(super) fn entry(menu: &Menu, page: ExtraPage, i: usize) -> Entry {
    let op = Entry::Npc;
    match page {
        ExtraPage::Locked if menu.npc.locked.is_none() => op(Pick),
        ExtraPage::Locked => [op(Copy), op(Control), op(Keep), op(Pick), Entry::Open(ExtraPage::Favorites)][i],
        ExtraPage::Saved(idx) => {
            [op(Spawn(idx, false)), op(Spawn(idx, true)), Entry::Open(ExtraPage::Remove(idx))][i]
        }
        ExtraPage::Remove(idx) => [op(Cancel), op(Remove(idx))][i],
        _ => Entry::Open(ExtraPage::Saved(i)),
    }
}
pub(super) fn row(menu: &Menu, entry: Entry) -> (Row, String) {
    let tr = |(zh, en)| menu.tr(zh, en);
    let book = &menu.npc;
    let mut enabled = true;
    let (name, value, info) = match entry {
        Entry::Open(ExtraPage::Locked) => {
            let status = match book.locked {
                None => menu.tr("未锁定", "Not locked").into(),
                _ if book.lost => menu.tr("目标已离场", "Target lost").into(),
                Some(p) => format!("NPC · {:08X}", p.handle),
            };
            (
                menu.tr("已锁定的 NPC", "Locked NPC").into(),
                status,
                menu.tr(
                    "确认模型和本次会话编号，再克隆、切换或收藏。",
                    "Check the model and session ID before acting.",
                )
                .into(),
            )
        }
        Entry::Open(ExtraPage::Favorites) => (
            menu.tr("NPC 外观收藏", "Saved NPC appearances").into(),
            format!("{} {}", book.count(), menu.tr("个模型", "models")),
            menu.tr(
                "保留模型和可读取的衣服、发型及饰品。",
                "Keeps the model and readable clothing, hair and accessories.",
            )
            .into(),
        ),
        Entry::Open(ExtraPage::Saved(i)) => {
            let (m, n) = &book.saved.0[i];
            (
                n.clone(),
                if book.appearances.has(*m) {
                    menu.tr("已存外观", "Appearance saved").into()
                } else {
                    format!("{m:016X}")
                },
                menu.tr("生成收藏角色，或生成并切换。", "Spawn the saved character or spawn and control it.")
                    .into(),
            )
        }
        Entry::Open(ExtraPage::Remove(_)) => (
            menu.tr("移出收藏", "Remove from list").into(),
            String::new(),
            menu.tr("仅移除此条收藏，不影响场景角色。", "Only remove this entry.").into(),
        ),
        Entry::Npc(Pick) => (
            menu.tr("光标选取 NPC", "Pick an NPC").into(),
            menu.tr("开始选取", "Pick").into(),
            menu.tr(
                "移动鼠标指向角色，单击锁定。按 Esc 取消，未命中时不会改选最近的人。",
                "Point at a character and click to lock. Esc cancels. No nearest-person fallback.",
            )
            .into(),
        ),
        Entry::Npc(op @ (Copy | Control | Keep)) => {
            let (name, value) = match op {
                Copy => (("克隆所选 NPC", "Clone selected NPC"), ("克隆", "Clone")),
                Control => (("切换到所选 NPC", "Control selected NPC"), ("切换", "Switch")),
                _ => (("收藏所选外观", "Save selected appearance"), ("收藏", "Save")),
            };
            let error = book.blocked();
            enabled = error.is_none();
            (
                tr(name).into(),
                tr(error.unwrap_or(value)).into(),
                book.locked.map_or_else(String::new, |p| {
                    format!(
                        "NPC   ·   {:016X}   ·   {} {:08X}",
                        p.model,
                        menu.tr("会话编号", "Session ID"),
                        p.handle
                    )
                }),
            )
        }
        Entry::Npc(Spawn(i, take)) => {
            let model = book.saved.0[i].0;
            (
                if take {
                    menu.tr("生成并切换", "Spawn and control")
                } else {
                    menu.tr("生成收藏 NPC", "Spawn saved NPC")
                }
                .into(),
                if take { menu.tr("切换", "Switch") } else { menu.tr("生成", "Spawn") }.into(),
                format!(
                    "{model:016X} · {}",
                    if book.appearances.has(model) {
                        menu.tr(
                            "生成后应用记录的衣服、发型及饰品。",
                            "Apply the saved clothing, hair and accessories after spawning.",
                        )
                    } else {
                        menu.tr(
                            "按收藏模型生成，游戏决定初始外观。",
                            "Spawn from the saved model with a game-selected look.",
                        )
                    }
                ),
            )
        }
        Entry::Npc(Cancel) => (
            menu.tr("取消", "Cancel").into(),
            menu.tr("返回", "Back").into(),
            menu.tr("保留收藏。", "Keep saved model.").into(),
        ),
        _ => (
            menu.tr("确认移出收藏", "Confirm removal").into(),
            menu.tr("移出", "Remove").into(),
            menu.tr("仅移除收藏记录。", "Remove only this saved model.").into(),
        ),
    };
    (Row { name, value, enabled, on: false }, info)
}

pub(super) fn run(st: &mut State, base: usize, op: Op) -> Option<Choice> {
    let menu = &mut st.v3;
    menu.revise();
    match op {
        Pick => {
            if !SCRIPT.hooked.load(Ordering::Relaxed) {
                menu.notice("游戏脚本尚未就绪", "No script hook");
                return None;
            }
            *SNAP.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            let Some([_, _, width, height]) = crate::overlay::scene_pointer() else { return None };
            menu.npc.aim = Some(Aim {
                held: key_down(1),
                right: key_down(2),
                sight: Sight { width, height, ..Default::default() },
                ..Default::default()
            });
            PENDING.store(true, Ordering::Release);
            menu.keys.stop_repeat();
        }
        Copy | Control | Keep => {
            menu.npc.refresh(base);
            if let Some((zh, en)) = menu.npc.blocked() {
                menu.notice(zh, en);
                return None;
            }
            let p = menu.npc.locked?;
            if op == Keep {
                let already = menu.npc.saved.0.iter().any(|(m, _)| *m == p.model);
                if already || menu.npc.change(p.model, true) {
                    match menu.npc.appearances.capture(base, p.handle, p.model) {
                        Ok(true) => {
                            menu.notice("模型和可读取的外观已收藏", "Model and readable appearance saved")
                        }
                        Ok(false) if already => menu.notice(
                            "外观读取未就绪，原收藏有效",
                            "Appearance unavailable. Saved entry retained",
                        ),
                        Ok(false) => {
                            menu.notice("模型已收藏，当前外观暂无法读取", "Model saved. Appearance unavailable")
                        }
                        Err(_) => {
                            menu.notice("模型已收藏，外观写入失败", "Model saved. Could not save appearance")
                        }
                    }
                } else {
                    menu.notice("收藏写入失败，请检查文件", "Could not save the model list");
                }
            } else if op == Copy {
                // SAFETY: 发起者身份在下次菜单 tick 和异步生成阶段重新验证。
                let actor = unsafe { with_script_lock(base, || player_id(base)) }?;
                return Some(Choice::Clone(Cloned::Selected(p.handle, p.model, actor)));
            } else {
                // SAFETY: 锁内重新核对完整句柄和模型。游戏脚本锁允许同线程重入。
                let result = unsafe {
                    with_script_lock(base, || {
                        if !crate::overlay::focused() || crate::overlay::host_busy() {
                            return None;
                        }
                        player_id(base)?;
                        exact(base, p.handle, p.model).map(|ped| take_over(base, ped))
                    })
                };
                match result {
                    Some(true) => {
                        menu.npc.lost = true;
                        menu.notice("已切换到所选 NPC", "Now controlling selected NPC")
                    }
                    Some(false) => menu.notice("切换失败", "Switch failed"),
                    None => menu.notice("目标已离场", "Target lost"),
                }
            }
        }
        Spawn(i, take) => {
            let hash = menu.npc.saved.0.get(i)?.0;
            if MANDY_MODE.load(Ordering::Relaxed) || menu.prefs.switches.mandy {
                menu.notice(
                    "请先关闭 Mandy 模式，再生成收藏角色",
                    "Turn off Mandy mode before spawning saved NPCs",
                );
                return None;
            }
            if !SCRIPT.hooked.load(Ordering::Relaxed) {
                menu.notice("游戏脚本尚未就绪", "No script hook");
                return None;
            }
            let mut making = MAKING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if making.is_some() || copying() {
                menu.notice("正在生成上一名角色", "Already creating an NPC");
                return None;
            }
            // SAFETY: 仅保存发起角色的完整句柄，不把地址带到下一帧。
            let Some(owner) = (unsafe { with_script_lock(base, || player_id(base)) }) else {
                menu.notice("角色尚未载入", "Player unavailable");
                return None;
            };
            LAST_CLONE.store(u32::MAX, Ordering::Relaxed);
            *making = Some(Making {
                owner: Some(owner),
                candidate: None,
                appearance: menu.npc.appearances.job(hash),
                hash,
                name: "NPC",
                take,
                phase: MakePhase::Asked,
                since: Instant::now(),
                looked: Instant::now(),
                before: Vec::new(),
                spot: [0.; 3],
                heading: 0.,
                place: None,
                replace: None,
            });
            st.note = "LOADING THE MODEL".into();
        }
        Cancel => {
            menu.nav.back();
        }
        Remove(i) => {
            let model = menu.npc.saved.0.get(i)?.0;
            if menu.npc.change(model, false) {
                menu.nav.view = View::Extra(ExtraPage::Favorites, i.min(menu.npc.count().saturating_sub(1)));
                menu.top = 0;
                menu.free = false;
                if menu.npc.appearances.remove(model).is_ok() {
                    menu.notice("已移出收藏", "Removed from list");
                } else {
                    menu.notice(
                        "模型已移出，外观文件写入失败",
                        "Model removed. Could not update the appearance file",
                    );
                }
            } else {
                menu.notice("收藏写入失败，请检查文件", "Could not save the model list")
            }
        }
    }
    None
}

// 制作器的返回值是请求编号，不能用作实体句柄。先做两次候选快照，角色稳定后才落位。
// 整个阶段由菜单线程在游戏脚本锁内执行，不在不同帧之间保留裸指针作为唯一身份。
pub(in super::super) unsafe fn player_id(base: usize) -> Option<u32> {
    if base == 0 {
        return None;
    }
    // SAFETY: 当前线程已验证游戏映像与脚本锁。
    unsafe {
        let ped = *((base + PLAYER_PED) as *const usize);
        if ped == 0 {
            return None;
        }
        let h = *((ped + ENTITY_HANDLE) as *const u32);
        ((h >> 17) & 31 == 3 && by_handle(base, h) == Some(ped)).then_some(h)
    }
}
// 生成的角色有时在落点上方出现。验证水平距离，允许落地前高度不同。
fn near_spawn(at: [f32; 3], spot: [f32; 3]) -> bool {
    at.into_iter().chain(spot).all(f32::is_finite) && (at[0] - spot[0]).hypot(at[1] - spot[1]) < 8.0
}
fn remember_actor(handle: u32, model: u64) {
    LAST_MODEL.store(model, Ordering::Relaxed);
    LAST_CLONE.store(handle, Ordering::Release);
    tracing::info!(handle, model, "mandymenu: recent actor confirmed");
}
fn unique_spawn(
    mut candidates: impl Iterator<Item = (usize, u32)>,
    expected: Option<u32>,
) -> Result<Option<(usize, u32)>, &'static str> {
    let first = candidates.next();
    if candidates.next().is_some() {
        return Err("NPC SPAWN AMBIGUOUS");
    }
    if expected.is_some() && first.map(|(_, h)| h) != expected {
        return Err("THE NEW PED WENT AWAY");
    }
    Ok(first)
}
pub(in super::super) unsafe fn favorite_step(base: usize, job: &mut Making, owner: u32) -> Option<String> {
    // SAFETY: 脚本锁保护从发起者确认到最终应用。所有异步阶段重新取得实际活动实体。
    unsafe {
        if !crate::overlay::focused()
            || crate::overlay::host_busy()
            || player_id(base) != Some(owner)
            || MANDY_MODE.load(Ordering::Relaxed)
        {
            return Some("NPC REQUEST CANCELLED".into());
        }
        let player = by_handle(base, owner)?;
        match job.phase {
            MakePhase::Asked => {
                model_native(base, REQUEST_MODEL, job.hash);
                job.phase = MakePhase::Loading;
                job.since = Instant::now();
                return None;
            }
            MakePhase::Loading => {
                if !model_native(base, HAS_MODEL_LOADED, job.hash) {
                    return (job.since.elapsed() >= MAKE_WAIT).then(|| "THE MODEL DID NOT LOAD".to_owned());
                }
                let value = match ped_model_value(base, job.hash) {
                    Ok(v) => v,
                    Err(reason) => return Some(reason),
                };
                let here = position(player);
                let fwd = *((player + 0x50) as *const [f32; 3]);
                job.spot = [here[0] + 1.5 * fwd[0], here[1] + 1.5 * fwd[1], here[2]];
                job.heading = heading_of(player);
                // 在这个流程中用完整句柄保存生成前的身份，槽位复用时不会漏掉新角色。
                job.before = peds_of(base, job.hash)
                    .into_iter()
                    .map(|p| *((p + ENTITY_HANDLE) as *const u32) as usize)
                    .collect();
                let look = if job.hash == model_hash(MANDY_MODEL) { chosen_look(base) } else { None };
                match make_at(base, value, None, job.spot, look) {
                    Ok(receipt) => {
                        tracing::info!(receipt, model = job.hash, "mandymenu: saved model creation requested");
                        job.phase = MakePhase::Coming;
                        job.since = Instant::now();
                        return None;
                    }
                    Err(s) => return Some(s),
                }
            }
            _ => {}
        }
        if let MakePhase::Settling(original) = job.phase {
            let handle = job.candidate?;
            if exact(base, handle, job.hash) != Some(original) {
                return Some("THE NEW PED WENT AWAY".into());
            }
            if job.since.elapsed() < MAKE_SETTLE {
                return None;
            }
            let outcome = if let Some(appearance) = &mut job.appearance {
                Some(appearance.step(base, handle, job.hash, Instant::now())?)
            } else {
                None
            };
            remember_actor(handle, job.hash);
            let took = !job.take || take_over(base, original);
            if !took {
                return Some("NOT BECOME NPC".into());
            }
            return Some(
                match (job.take, outcome) {
                    (false, Some(true)) => "NPC SPAWNED WITH APPEARANCE",
                    (true, Some(true)) => "YOU ARE NPC WITH APPEARANCE",
                    (false, Some(false)) => "NPC SPAWNED APPEARANCE PARTIAL",
                    (true, Some(false)) => "YOU ARE NPC APPEARANCE PARTIAL",
                    (false, None) => "NPC SPAWNED",
                    (true, None) => "YOU ARE NPC",
                }
                .into(),
            );
        }
        let expected = job.candidate;
        let candidates = peds_of(base, job.hash).into_iter().filter_map(|ped| {
            let handle = *((ped + ENTITY_HANDLE) as *const u32);
            if job.before.contains(&(handle as usize)) || ped == player || !near_spawn(position(ped), job.spot)
            {
                return None;
            }
            (handle != owner && exact(base, handle, job.hash) == Some(ped)).then_some((ped, handle))
        });
        let (ped, handle) = match unique_spawn(candidates, expected) {
            Err(reason) => return Some(reason.into()),
            Ok(None) => {
                return (job.since.elapsed() >= MAKE_WAIT).then(|| "THE NEW PED NEVER TURNED UP".into());
            }
            Ok(Some(p)) => p,
        };
        if expected.is_none() {
            job.candidate = Some(handle);
            job.since = Instant::now();
            return None;
        }
        if job.since.elapsed() < MAKE_SETTLE {
            return None;
        }
        if player_id(base) != Some(owner)
            || exact(base, handle, job.hash) != Some(ped)
            || !crate::overlay::focused()
        {
            return Some("NPC REQUEST CANCELLED".into());
        }
        if matches!(job.phase, MakePhase::Coming) {
            put(base, ped, job.spot, Some(job.heading));
            if !job.take && job.appearance.is_none() {
                remember_actor(handle, job.hash);
                return Some("NPC SPAWNED".into());
            }
            job.phase = MakePhase::Settling(ped);
            job.since = Instant::now();
            return None;
        }
        None
    }
}

// 只接收场景内新增的同模型角色。沿用游戏早期异步克隆的五米范围，歧义时不选择。
fn clone_candidate(receipt: u32, candidates: &[(u32, f32)]) -> Result<Option<u32>, &'static str> {
    if receipt == u32::MAX {
        return Ok(None);
    }
    let mut near = candidates.iter().filter(|(_, d)| (0.0..5.0).contains(d));
    let first = near.next().map(|(h, _)| *h);
    if near.next().is_some() {
        return Err("NPC SPAWN AMBIGUOUS");
    }
    Ok(first)
}

// 克隆回执是异步任务编号。按原角色位置和本次新增的唯一同模型角色确认，禁止按编号推算槽位。
pub(in super::super) struct CloneReceipt {
    owner: u32,
    source: u32,
    model: u64,
    existing: Vec<usize>,
    receipt: u32,
    source_at: [f32; 3],
    candidate: Option<(u32, Instant)>,
    since: Instant,
}
pub(in super::super) static COPYING: Mutex<Option<CloneReceipt>> = Mutex::new(None);
static LAST_MODEL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub(in super::super) fn copying() -> bool {
    COPYING.try_lock().map_or(true, |job| job.is_some())
        || CLONE_ASKED.try_lock().map_or(true, |job| job.is_some())
}
pub(in super::super) unsafe fn request_clone(
    base: usize,
    of: Cloned,
    source: usize,
    make: impl FnOnce() -> u32,
) -> u32 {
    // SAFETY: 由 world_step 在脚本锁内发起，生成前建立同模型存量快照。
    unsafe {
        if MANDY_MODE.load(Ordering::Relaxed) {
            return u32::MAX;
        }
        let Some(owner) = player_id(base) else { return u32::MAX };
        if !crate::overlay::focused() || crate::overlay::host_busy() {
            return u32::MAX;
        }
        let Some(mut pending) = COPYING.try_lock().ok() else { return u32::MAX };
        if pending.is_some() {
            return u32::MAX;
        }
        let h = *((source + ENTITY_HANDLE) as *const u32);
        let ptr = *((source + ENTITY_MODEL) as *const usize);
        if ptr == 0 || by_handle(base, h) != Some(source) {
            return u32::MAX;
        }
        let hash = *((ptr + MODEL_HASH) as *const u64);
        if let Cloned::Selected(id, model, actor) = of
            && (id != h || model != hash || actor != owner)
        {
            return u32::MAX;
        }
        if of != Cloned::Me && exact(base, h, hash) != Some(source) {
            return u32::MAX;
        }
        let existing = peds_of(base, hash);
        let source_at = position(source);
        let receipt = make();
        if receipt != u32::MAX {
            LAST_CLONE.store(u32::MAX, Ordering::Relaxed);
            *pending = Some(CloneReceipt {
                owner,
                source: h,
                model: hash,
                existing,
                receipt,
                source_at,
                candidate: None,
                since: Instant::now(),
            });
        }
        receipt
    }
}
pub(in super::super) unsafe fn clone_arrived(base: usize) -> Option<String> {
    let mut pending = COPYING.try_lock().ok()?;
    let job = pending.as_mut()?;
    if job.since.elapsed() > CLONE_WAIT {
        tracing::warn!(receipt = job.receipt, model = job.model, "mandymenu: clone identity not confirmed");
        *pending = None;
        return Some("NO CLONE TURNED UP".into());
    }
    // SAFETY: 完整句柄回读后再次确认新角色，移动和写入最近克隆时仍在脚本锁中。
    let result = unsafe {
        with_script_lock(base, || {
            if MANDY_MODE.load(Ordering::Relaxed) {
                return Some("TURN OFF MANDY MODE TO CLONE".into());
            }
            if !crate::overlay::focused() || crate::overlay::host_busy() || player_id(base) != Some(job.owner) {
                return Some("NPC REQUEST CANCELLED".into());
            }
            let candidates: Vec<_> = peds_of(base, job.model)
                .into_iter()
                .filter_map(|ped| {
                    if job.existing.contains(&ped) {
                        return None;
                    }
                    let handle = *((ped + ENTITY_HANDLE) as *const u32);
                    if handle == job.owner || handle == job.source || by_handle(base, handle) != Some(ped) {
                        return None;
                    }
                    Some((handle, distance(position(ped), job.source_at)))
                })
                .collect();
            let handle = match clone_candidate(job.receipt, &candidates) {
                Ok(Some(h)) => h,
                Ok(None) if job.candidate.is_none() => return None,
                Ok(None) => return Some("TARGET LOST".into()),
                Err(reason) => return Some(reason.into()),
            };
            match job.candidate {
                None => {
                    job.candidate = Some((handle, Instant::now()));
                    return None;
                }
                Some((h, _)) if h != handle => return Some("TARGET LOST".into()),
                Some((_, start)) if start.elapsed() < Duration::from_millis(180) => return None,
                _ => {}
            }
            let clone = by_handle(base, handle)?;
            let model = *((clone + ENTITY_MODEL) as *const usize);
            if model == 0 || *((model + MODEL_HASH) as *const u64) != job.model {
                return Some("TARGET LOST".into());
            }
            let pop = (*((clone + POP_FLAGS) as *const u32) >> 19) & 7;
            let player = by_handle(base, job.owner)?;
            let here = position(player);
            let fwd = *((player + 0x50) as *const [f32; 3]);
            put(
                base,
                clone,
                [here[0] + 1.5 * fwd[0], here[1] + 1.5 * fwd[1], here[2] + 0.3],
                Some(heading_of(player)),
            );
            tracing::info!(
                receipt = job.receipt,
                handle,
                model = job.model,
                "mandymenu: clone entity confirmed"
            );
            remember_actor(handle, job.model);
            Some(format!("CLONE MADE (KIND {pop})"))
        })
    };
    if result.is_some() {
        *pending = None;
    }
    result
}
pub(in super::super) unsafe fn become_clone(base: usize) -> String {
    // SAFETY: 不允许近似槽位匹配，最近克隆的完整句柄和模型必须仍然有效。
    unsafe {
        with_script_lock(base, || {
            let handle = LAST_CLONE.load(Ordering::Acquire);
            if player_id(base).is_none() || !crate::overlay::focused() {
                return "NPC REQUEST CANCELLED".into();
            }
            let Some(ped) = exact(base, handle, LAST_MODEL.load(Ordering::Relaxed)) else {
                return "TARGET LOST".into();
            };
            if take_over(base, ped) { "BECAME THE CLONE".into() } else { "NOT BECOME THE CLONE".into() }
        })
    }
}

#[cfg(test)]
pub(super) fn fixture() -> Book {
    Book {
        saved: Library(vec![(0x26C09D3DBE732A9C, "后备箱 NPC 01".into())]),
        locked: Some(Sample { model: 0x52100AA44F547B20, handle: 0x01860027, ..Default::default() }),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn clone_receipt_is_not_a_ped_slot() {
        let spawned = 0x0D46010A;
        for receipt in [0x46129E, 0x46561C] {
            assert!(receipt & 0x1ffff >= 600);
            assert_eq!(super::clone_candidate(receipt, &[(spawned, 1.9)]), Ok(Some(spawned)));
            assert_eq!(super::clone_candidate(receipt, &[(spawned, 9.)]), Ok(None));
            assert!(super::clone_candidate(receipt, &[(spawned, 1.9), (0x01460024, 2.2)]).is_err());
        }
    }

    use super::*;
    #[test]
    fn saved_spawn_requires_a_unique_stable_generation() {
        assert!(near_spawn([0., 1., 60.], [0.; 3]));
        assert!(!near_spawn([0., 8., 0.], [0.; 3]));
        assert!(!near_spawn([0., 0., f32::NAN], [0.; 3]));
        let a = (12usize, 0x60001u32);
        let b = (12usize, 0x460001u32);
        assert_eq!(unique_spawn([a].into_iter(), None), Ok(Some(a)));
        let original = LAST_CLONE.load(Ordering::Acquire);
        let model = LAST_MODEL.load(Ordering::Relaxed);
        remember_actor(a.1, 0x26C09D3DBE732A9C);
        assert_eq!(LAST_CLONE.load(Ordering::Acquire), a.1);
        assert_eq!(LAST_MODEL.load(Ordering::Relaxed), 0x26C09D3DBE732A9C);
        LAST_MODEL.store(model, Ordering::Relaxed);
        LAST_CLONE.store(original, Ordering::Release);
        assert_eq!(unique_spawn([a].into_iter(), Some(a.1)), Ok(Some(a)));
        assert!(unique_spawn([a, b].into_iter(), None).is_err());
        assert!(unique_spawn([b].into_iter(), Some(a.1)).is_err());
        assert!(unique_spawn([].into_iter(), Some(a.1)).is_err());
    }
    #[test]
    fn v21_exact_rechecks_identity_without_population_gate() {
        let mut table = vec![0u64; (POOLS - PLAYER_PED + 64) / 8];
        let base = table.as_ptr() as usize - PLAYER_PED;
        let mut pool = [0u64; 8];
        let mut ped = [0u64; 40];
        let mut model = [0u64; 18];
        let mut mark = 1u32;
        let hash = 0x26C09D3DBE732A9C;
        let handle = 3u32 << 17;
        // SAFETY: 基址只参与整数运算，所有被读写的偏移均落在本地模拟池内。
        unsafe {
            table[0] = 1;
            table[(POOLS - PLAYER_PED) / 8 + 3] = pool.as_ptr() as u64;
            pool[0] = ped.as_ptr() as u64;
            pool[1] = (1 << 32) | 320;
            pool[5] = std::ptr::addr_of_mut!(mark) as u64;
            pool[6] = 1;
            let entity = ped.as_mut_ptr() as usize;
            ped[ENTITY_MODEL / 8] = model.as_ptr() as u64;
            model[MODEL_HASH / 8] = hash;
            *((entity + ENTITY_HANDLE) as *mut u32) = handle;
            assert_eq!(exact(base, handle, hash), Some(entity));
            assert!(exact(base, handle, hash + 1).is_none());
            assert!(exact(base, handle + (1 << 22), hash).is_none());
            table[0] = entity as u64;
            assert!(exact(base, handle, hash).is_none());
            table[0] = 1;
            for population in [0, POP_KIND_2, POP_SCRIPT, 5 << 19] {
                *((entity + POP_FLAGS) as *mut u32) = population;
                assert_eq!(exact(base, handle, hash), Some(entity));
            }
            *((entity + POP_FLAGS) as *mut u32) = 0;
            std::ptr::addr_of_mut!(mark).write_volatile(0);
            assert!(exact(base, handle, hash).is_none());
            std::hint::black_box((pool, model, table, mark, ped));
        }
    }

    #[test]
    fn projected_pick_uses_cursor_and_never_falls_back() {
        let a = Sample {
            handle: 0x60001,
            model: 100,
            x: 0.2,
            y: 0.45,
            top: 0.3,
            bottom: 0.6,
            metres: 2.,
            ..Default::default()
        };
        let b = Sample { x: 0.5, metres: 11., handle: 0x60002, ..a };
        for (w, h) in [(1280, 720), (1920, 1080), (2560, 1440)] {
            assert_eq!(pointed(&[a, b], [w / 2, h / 2, w, h]), Some(b));
            assert_eq!(pointed(&[a, b], [w / 3, h / 2, w, h]), None);
            assert_eq!(pointed(&[a, b], [w / 2, h / 5, w, h]), None);
            assert_eq!(pointed(&[a, b], [w, h, w, h]), None);
            assert_eq!(pointed(&[b, Sample { x: b.x, ..a }], [w / 2, h / 2, w, h]).unwrap().handle, a.handle);
        }
        assert_ne!(a.id(), Sample { handle: a.handle + (1 << 22), ..a }.id());
        assert_ne!(a.id(), Sample { model: 101, ..a }.id());
    }
    #[test]
    fn library_round_trips_without_session_ids_or_silent_overwrite() {
        let file = std::env::temp_dir().join(format!(
            "mandy-{}-{:?}.txt",
            std::process::id(),
            std::thread::current().id()
        ));
        let mut book = Library::default();
        let hash = 0x26C09D3DBE732A9C;
        book.update(&file, hash, true).unwrap();
        assert!(book.update(&file, hash, true).is_err());
        assert_eq!(Library::load(&file).unwrap(), book);
        book.update(&file, PROTAGONISTS[0], true).unwrap();
        book.update(&file, PROTAGONISTS[0], false).unwrap();
        book.update(&file, hash, false).unwrap();
        assert_eq!(Library::load(&file).unwrap().0.len(), 0);
        fs::write(&file, format!("{HEADER}\n{hash:016X}\t后备箱 NPC 01\n")).unwrap();
        assert!(book.update(&file, 101, true).is_err());
        assert_eq!(Library::load(&file).unwrap().0[0].1, "后备箱 NPC 01");
        fs::write(&file, "bad data").unwrap();
        assert!(book.update(&file, 101, true).is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), "bad data");
        fs::remove_file(file).unwrap();
    }
}
