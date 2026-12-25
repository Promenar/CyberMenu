//! 原生体型调整。会话内预览由 Appearance 组件持有，菜单仅提交有期限的编辑请求。
use super::*;
use crate::overlay::{BODY_SLIDER_CAPACITY, BodySliderFrame, BodySliderRow};
use std::path::Path;
use std::time::{Duration, Instant};
use windows_sys::Win32::System::SystemInformation::GetTickCount64;

pub(super) const FOLDER: &str = "appearance_body_editor";
const CHANNEL_COUNT: usize = 36;
const GROUPS: [(&str, &str, usize, usize); 5] = [
    ("胸部", "Chest", 0, 8),
    ("臀胯", "Butt & hips", 8, 15),
    ("腰腹", "Waist & abs", 15, 19),
    ("四肢", "Legs & arms", 19, 29),
    ("躯干与比例", "Torso & proportions", 29, 36),
];

struct Channel {
    zh: &'static str,
    en: &'static str,
    min: i32,
    max: i32,
    male: bool,
}

// 与原 Appearance CHANNELS 顺序、标准范围和主角适用性严格对应。
const CHANNELS: [Channel; CHANNEL_COUNT] = [
    Channel {
        zh: "胸部大小",
        en: "Breast Size",
        min: -100,
        max: 100,
        male: true,
    },
    Channel {
        zh: "胸部高低",
        en: "Breast Height (Perk / Sag)",
        min: -100,
        max: 100,
        male: true,
    },
    Channel {
        zh: "胸部间距",
        en: "Breast Spacing (Close / Wide)",
        min: -100,
        max: 100,
        male: true,
    },
    Channel {
        zh: "胸部聚拢",
        en: "Cleavage / Push-Up",
        min: -100,
        max: 100,
        male: false,
    },
    Channel {
        zh: "胸部圆润度",
        en: "Breast Roundness",
        min: -100,
        max: 100,
        male: false,
    },
    Channel {
        zh: "胸廓高度",
        en: "Chest Height",
        min: -100,
        max: 100,
        male: true,
    },
    Channel {
        zh: "胸部厚度",
        en: "Chest Fullness / Volume",
        min: -100,
        max: 100,
        male: true,
    },
    Channel {
        zh: "胸肌",
        en: "Chest / Pecs Muscle",
        min: 0,
        max: 100,
        male: true,
    },
    Channel {
        zh: "臀部形状",
        en: "Butt Shape / Projection",
        min: -100,
        max: 100,
        male: true,
    },
    Channel {
        zh: "臀部大小 / 饱满度",
        en: "Butt Size / Fullness",
        min: -100,
        max: 100,
        male: true,
    },
    Channel {
        zh: "臀肌 / 提升",
        en: "Glute Muscle / Lift",
        min: 0,
        max: 100,
        male: true,
    },
    Channel {
        zh: "胯部宽度",
        en: "Hip Width",
        min: -50,
        max: 100,
        male: true,
    },
    Channel {
        zh: "胯部高度",
        en: "Hip Height",
        min: -100,
        max: 100,
        male: true,
    },
    Channel {
        zh: "胯部曲线 / 体积",
        en: "Hip Curves / Volume",
        min: -100,
        max: 100,
        male: true,
    },
    Channel {
        zh: "胯部肌肉",
        en: "Hip Muscle",
        min: 0,
        max: 100,
        male: true,
    },
    Channel {
        zh: "腰部宽度",
        en: "Waist Width (Neg=Snatched)",
        min: -100,
        max: 100,
        male: true,
    },
    Channel {
        zh: "腹部饱满度",
        en: "Belly (Neg=Flat, Pos=Full)",
        min: -100,
        max: 100,
        male: true,
    },
    Channel {
        zh: "腹肌 / 核心塑形",
        en: "Abs / Core Sculpt",
        min: 0,
        max: 100,
        male: true,
    },
    Channel {
        zh: "侧腹肌",
        en: "Obliques / Side Abs",
        min: 0,
        max: 100,
        male: true,
    },
    Channel {
        zh: "大腿厚度 / 曲线",
        en: "Thigh Thickness / Curves",
        min: -100,
        max: 100,
        male: true,
    },
    Channel {
        zh: "大腿肌肉",
        en: "Thigh / Quad Muscle",
        min: 0,
        max: 100,
        male: true,
    },
    Channel {
        zh: "小腿体积",
        en: "Calf Volume",
        min: -100,
        max: 100,
        male: true,
    },
    Channel {
        zh: "小腿肌肉",
        en: "Calf Muscle",
        min: 0,
        max: 100,
        male: true,
    },
    Channel {
        zh: "上臂饱满度",
        en: "Upper Arm Fullness",
        min: -100,
        max: 100,
        male: true,
    },
    Channel {
        zh: "上臂肌肉",
        en: "Upper Arm Muscle",
        min: 0,
        max: 100,
        male: true,
    },
    Channel {
        zh: "肱二头肌",
        en: "Biceps Peak",
        min: 0,
        max: 100,
        male: true,
    },
    Channel {
        zh: "肱三头肌",
        en: "Triceps Definition",
        min: 0,
        max: 100,
        male: true,
    },
    Channel {
        zh: "前臂饱满度",
        en: "Forearm Fullness",
        min: -100,
        max: 100,
        male: true,
    },
    Channel {
        zh: "前臂肌肉",
        en: "Forearm Muscle",
        min: 0,
        max: 100,
        male: true,
    },
    Channel {
        zh: "肩部宽度 / 体积",
        en: "Shoulder Width / Mass",
        min: -100,
        max: 100,
        male: true,
    },
    Channel {
        zh: "三角肌",
        en: "Shoulder / Deltoid Muscle",
        min: 0,
        max: 100,
        male: true,
    },
    Channel {
        zh: "背部饱满度",
        en: "Back Fullness",
        min: -100,
        max: 100,
        male: true,
    },
    Channel {
        zh: "背阔肌",
        en: "Back / Lats Muscle",
        min: 0,
        max: 100,
        male: true,
    },
    Channel {
        zh: "颈部粗细",
        en: "Neck Thickness",
        min: -100,
        max: 100,
        male: true,
    },
    Channel {
        zh: "颈部 / 斜方肌",
        en: "Neck / Traps Muscle",
        min: 0,
        max: 100,
        male: true,
    },
    Channel {
        zh: "头部大小",
        en: "Head Scale",
        min: -50,
        max: 50,
        male: false,
    },
];

pub(super) fn enabled() -> bool {
    std::env::var_os("MANDYMENU_NATIVE_BODY").as_deref() == Some(std::ffi::OsStr::new("1"))
        && (standalone() || std::env::var_os("MANDYMENU_NATIVE_APPEARANCE").as_deref()
            == Some(std::ffi::OsStr::new("1")))
}

pub(super) fn standalone() -> bool {
    std::env::var_os("MANDYMENU_BODY_ONLY").as_deref() == Some(std::ffi::OsStr::new("1"))
}

fn root() -> Option<std::path::PathBuf> {
    if !enabled() { return None; }
    if standalone() {
        super::super::unified_lfr_client::component_root("police-native-body")
    } else {
        super::super::unified_lfr_client::root(Endpoint::Appearance)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Ready,
    Editing,
    Unavailable,
    Yielding,
    Busy,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Receipt {
    Idle,
    Ok,
    Stale,
    Busy,
    Invalid,
    Failed,
    Expired,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Live {
    epoch: u64,
    tick: u64,
    phase: Phase,
    slot: u8,
    session: u64,
    revision: u64,
    last_id: u64,
    last_result: Receipt,
    dirty: bool,
    values: [i32; CHANNEL_COUNT],
}

fn parse_live(text: &str) -> Option<Live> {
    let mut fields = text.split_ascii_whitespace();
    if fields.next()? != "BS1" {
        return None;
    }
    let epoch: u64 = fields.next()?.parse().ok()?;
    let tick: u64 = fields.next()?.parse().ok()?;
    if epoch == 0 {
        return None;
    }
    let phase = match fields.next()? {
        "ready" => Phase::Ready,
        "editing" => Phase::Editing,
        "unavailable" => Phase::Unavailable,
        "yielding" => Phase::Yielding,
        "busy" => Phase::Busy,
        _ => return None,
    };
    let slot: u8 = fields.next()?.parse().ok()?;
    let session: u64 = fields.next()?.parse().ok()?;
    if slot > 2
        || phase == Phase::Ready && (slot == 2 || session != 0)
        || phase == Phase::Editing && (slot == 2 || session == 0)
    {
        return None;
    }
    let revision = fields.next()?.parse().ok()?;
    let last_id = fields.next()?.parse().ok()?;
    let last_result = match fields.next()? {
        "idle" => Receipt::Idle,
        "ok" => Receipt::Ok,
        "stale" => Receipt::Stale,
        "busy" => Receipt::Busy,
        "invalid" => Receipt::Invalid,
        "failed" => Receipt::Failed,
        "expired" => Receipt::Expired,
        _ => return None,
    };
    let dirty = match fields.next()? {
        "0" => false,
        "1" => true,
        _ => return None,
    };
    let mut values = [0; CHANNEL_COUNT];
    for value in &mut values {
        *value = fields.next()?.parse::<i32>().ok()?;
        // 原生扩展范围也可能来自已有的原版设置。
        if !(-1000..=1000).contains(value) {
            return None;
        }
    }
    if fields.next().is_some() {
        return None;
    }
    Some(Live {
        epoch,
        tick,
        phase,
        slot,
        session,
        revision,
        last_id,
        last_result,
        dirty,
        values,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Owner {
    epoch: u64,
    session: u64,
    slot: u8,
}
impl Owner {
    fn matches(self, live: &Live) -> bool {
        self.epoch == live.epoch && self.session == live.session && self.slot == live.slot
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Operation {
    Begin,
    Set(usize, i32),
    Reset,
    Save,
    Cancel,
}
impl Operation {
    fn encode(self, owner: Owner, id: u64, deadline: u64) -> String {
        let prefix = format!("BS1 {} {id} {deadline} {}", owner.epoch, owner.session);
        let slot = owner.slot;
        match self {
            Self::Begin => format!("{prefix} begin {slot}"),
            Self::Set(index, value) => format!("{prefix} set {slot} {index} {value}"),
            Self::Reset => format!("{prefix} reset {slot}"),
            Self::Save => format!("{prefix} save {slot}"),
            Self::Cancel => format!("{prefix} cancel {slot}"),
        }
    }
}
#[derive(Clone, Copy, Debug)]
struct Pending {
    owner: Owner,
    id: u64,
    deadline: u64,
    op: Operation,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Completion {
    Saved,
    Cancelled,
    Expired,
    Restoring,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Message {
    Waiting,
    Editing,
    Applying,
    Cancelling,
    Unavailable,
    Busy,
    Yielding,
    Stale,
    Failed,
    Invalid,
}

pub(super) struct Editor {
    visible: bool,
    begin: bool,
    live: Option<Live>,
    owner: Option<Owner>,
    pending: Option<Pending>,
    desired: [Option<i32>; CHANNEL_COUNT],
    reset: bool,
    terminal: Option<Operation>,
    message: Message,
    group: usize,
    selected: usize,
    first: usize,
    next_poll: Option<Instant>,
    last_id: u64,
    last_pulse: u64,
}
impl Default for Editor {
    fn default() -> Self {
        Self {
            visible: false,
            begin: false,
            live: None,
            owner: None,
            pending: None,
            desired: [None; CHANNEL_COUNT],
            reset: false,
            terminal: None,
            message: Message::Waiting,
            group: 0,
            selected: 0,
            first: 0,
            next_poll: None,
            last_id: 0,
            last_pulse: 0,
        }
    }
}
impl Editor {
    pub(super) fn enter(&mut self) {
        if self.owner.is_none() && self.pending.is_none() {
            self.terminal = None;
        }
        self.visible = true;
        self.begin = true;
        self.group = 0;
        self.selected = 0;
        self.first = 0;
        self.next_poll = None;
        self.message = Message::Waiting;
    }
    pub(super) fn leave(&mut self) {
        self.visible = false;
        self.begin = false;
        if self.owner.is_some() || self.pending.is_some() {
            self.request_cancel();
        } else {
            self.terminal = None;
        }
    }
    pub(super) fn active(&self) -> bool {
        self.visible || self.owner.is_some() || self.pending.is_some()
    }
    fn request_cancel(&mut self) {
        self.begin = false;
        self.desired.fill(None);
        self.reset = false;
        self.terminal = Some(Operation::Cancel);
        self.message = Message::Cancelling;
    }
    pub(super) fn hit_identity(&self) -> (bool, Option<u8>) {
        (
            self.ready(),
            self.owner
                .map(|owner| owner.slot)
                .or_else(|| self.live.as_ref().map(|live| live.slot)),
        )
    }
    fn ready(&self) -> bool {
        self.visible
            && self.terminal.is_none()
            && self
                .owner
                .zip(self.live.as_ref())
                .is_some_and(|(owner, live)| owner.matches(live) && live.phase == Phase::Editing)
    }
    fn value(&self, id: usize) -> i32 {
        if let Some(value) = self.desired[id] {
            return value;
        }
        if self.reset {
            return 0;
        }
        if let Some(pending) = self.pending {
            match pending.op {
                Operation::Set(index, value) if index == id => return value,
                Operation::Reset => return 0,
                _ => {}
            }
        }
        self.live.as_ref().map_or(0, |live| live.values[id])
    }
    fn applicable(&self, id: usize) -> bool {
        self.ready()
            && self
                .owner
                .is_some_and(|owner| owner.slot == 1 || CHANNELS[id].male)
    }
    fn set(&mut self, id: usize, value: i32) {
        if !self.applicable(id) {
            return;
        }
        let channel = &CHANNELS[id];
        let value = value.clamp(channel.min, channel.max);
        if self.value(id) == value {
            return;
        }
        self.desired[id] = Some(value);
    }
    fn select(&mut self, index: usize) -> bool {
        let (_, _, start, end) = GROUPS[self.group];
        if index >= end - start {
            return false;
        }
        self.selected = index;
        let first = reveal(self.first, index, end - start, BODY_SLIDER_CAPACITY, false);
        let changed = first != self.first;
        self.first = first;
        changed
    }
    fn select_group(&mut self, group: usize) -> bool {
        if group >= GROUPS.len() || group == self.group {
            return false;
        }
        self.group = group;
        self.selected = 0;
        self.first = 0;
        true
    }
    // 返回值表示命中区域发生变化，需要使旧指针事件失效。
    pub(super) fn input(
        &mut self,
        command: Option<Command>,
        hit: Option<Target>,
        coarse: bool,
    ) -> bool {
        use Command::*;
        let (_, _, start, end) = GROUPS[self.group];
        let len = end - start;
        match hit {
            Some(Target::BodyGroup(group)) => return self.select_group(group),
            Some(Target::BodySliderValue(id, value)) if (start..end).contains(&id) => {
                let changed = self.select(id - start);
                self.set(id, value);
                return changed;
            }
            Some(Target::BodyReset(id)) if (start..end).contains(&id) => {
                let changed = self.select(id - start);
                self.set(id, 0);
                return changed;
            }
            Some(Target::BodyResetAll) if self.ready() => {
                self.desired.fill(None);
                self.reset = true;
            }
            Some(Target::BodyApply) if self.ready() => {
                self.terminal = Some(Operation::Save);
                self.message = Message::Applying;
                return true;
            }
            Some(Target::BodyCancel | Target::Back) => {
                self.request_cancel();
                return true;
            }
            Some(Target::Scroll(forward)) => {
                let previous = self.first;
                self.first = if forward {
                    (self.first + 1).min(len.saturating_sub(BODY_SLIDER_CAPACITY))
                } else {
                    self.first.saturating_sub(1)
                };
                return previous != self.first;
            }
            Some(_) => return false,
            None => match command {
                Some(Prev | Next) => {
                    return self.select_group(move_selection(
                        self.group,
                        command == Some(Next),
                        GROUPS.len(),
                    ));
                }
                Some(Up | Down) => {
                    return self.select(move_selection(self.selected, command == Some(Down), len));
                }
                Some(First) => return self.select(0),
                Some(Last) => return self.select(len - 1),
                Some(Left | Right) => {
                    let id = start + self.selected;
                    let step = if coarse { 25 } else { 5 };
                    let value = self.value(id) + if command == Some(Right) { step } else { -step };
                    self.set(id, value);
                }
                Some(Back) => {
                    self.request_cancel();
                    return true;
                }
                Some(Confirm) if self.ready() => {
                    self.terminal = Some(Operation::Save);
                    self.message = Message::Applying;
                    return true;
                }
                _ => {}
            },
        }
        false
    }
    fn finish(&mut self, completion: Completion) -> Option<Completion> {
        // 用户离开后立即重新进入时，先完成上一会话的恢复，再开始新会话。
        let reopen = self.visible && self.begin && self.terminal == Some(Operation::Cancel);
        self.owner = None;
        self.pending = None;
        self.terminal = None;
        self.desired.fill(None);
        self.reset = false;
        self.begin = reopen;
        self.visible = reopen;
        if reopen {
            self.message = Message::Waiting;
            None
        } else {
            Some(completion)
        }
    }
    fn expire(&mut self) -> Option<Completion> {
        self.finish(Completion::Expired)
    }
    fn update(
        &mut self,
        live: Option<Live>,
        tick: u64,
        mut write: impl FnMut(&str, &str) -> bool,
    ) -> Option<Completion> {
        self.live = live.filter(|next| {
            self.live
                .as_ref()
                .is_none_or(|previous| previous.epoch != next.epoch || previous.tick <= next.tick)
        });
        if let Some(pending) = self.pending {
            if let Some(live) = &self.live {
                if live.epoch != pending.owner.epoch || live.last_id > pending.id {
                    return self.expire();
                }
                if live.last_id == pending.id {
                    let result = live.last_result;
                    let valid = match pending.op {
                        Operation::Begin => {
                            live.phase == Phase::Editing
                                && live.session == pending.id
                                && live.slot == pending.owner.slot
                        }
                        Operation::Set(..) | Operation::Reset => pending.owner.matches(live),
                        Operation::Save | Operation::Cancel => live.session == 0,
                    };
                    self.pending = None;
                    if result == Receipt::Ok && valid {
                        match pending.op {
                            Operation::Begin => {
                                self.owner = Some(Owner {
                                    session: pending.id,
                                    ..pending.owner
                                });
                                self.last_pulse = 0;
                            }
                            Operation::Save => return self.finish(Completion::Saved),
                            Operation::Cancel => return self.finish(Completion::Cancelled),
                            _ => {}
                        }
                        self.message = Message::Editing;
                    } else if pending.op == Operation::Cancel && live.session == 0 {
                        return self.finish(Completion::Restoring);
                    } else if result == Receipt::Expired
                        || result == Receipt::Ok
                        || self.owner.is_some_and(|owner| !owner.matches(live))
                    {
                        return self.expire();
                    } else {
                        // 保存失败后留在编辑页，允许重试；取消失败时停止租约并等待回收。
                        self.message = match result {
                            Receipt::Busy => Message::Busy,
                            Receipt::Invalid => Message::Invalid,
                            Receipt::Stale => Message::Stale,
                            _ => Message::Failed,
                        };
                        if pending.op == Operation::Begin {
                            self.begin = false;
                        }
                        if self.terminal == Some(Operation::Save) {
                            self.terminal = None;
                        }
                        if pending.op == Operation::Cancel {
                            self.terminal = Some(Operation::Cancel);
                        }
                    }
                }
            }
            if self.pending.is_some() && tick > pending.deadline.saturating_add(2000) {
                // 结果不可判定；请求的有效期已届满，终止租约，交给组件恢复。
                return self.expire();
            }
        }
        if let Some(owner) = self.owner {
            if let Some(live) = &self.live {
                if !owner.matches(live) {
                    return self.expire();
                }
            }
            if self.terminal != Some(Operation::Cancel)
                && self.visible
                && self.live.is_some()
                && tick.saturating_sub(self.last_pulse) >= 1000
            {
                if write(
                    "body-lease.txt",
                    &format!("BS1 {} {} {tick}", owner.epoch, owner.session),
                ) {
                    self.last_pulse = tick;
                }
            }
            if self.live.is_none() && tick.saturating_sub(self.last_pulse) > 5000 {
                return self.expire();
            }
        }
        if self.pending.is_some() {
            return None;
        }
        if self.terminal == Some(Operation::Cancel) && self.owner.is_none() {
            return self.finish(Completion::Cancelled);
        }
        let Some(live) = &self.live else {
            if self.begin {
                self.message = Message::Unavailable;
            }
            return None;
        };
        let (owner, operation) = if let Some(owner) = self.owner {
            if self.terminal == Some(Operation::Cancel) {
                (owner, Operation::Cancel)
            } else if live.phase != Phase::Editing {
                return None;
            } else if self.reset {
                (owner, Operation::Reset)
            } else if let Some((index, value)) = self
                .desired
                .iter()
                .enumerate()
                .find_map(|(i, v)| v.map(|v| (i, v)))
            {
                (owner, Operation::Set(index, value))
            } else if self.terminal == Some(Operation::Save) {
                (owner, Operation::Save)
            } else {
                return None;
            }
        } else if self.visible && self.begin {
            if live.phase != Phase::Ready {
                self.message = match live.phase {
                    Phase::Yielding => Message::Yielding,
                    Phase::Busy | Phase::Editing => Message::Busy,
                    _ => Message::Unavailable,
                };
                return None;
            }
            (
                Owner {
                    epoch: live.epoch,
                    session: 0,
                    slot: live.slot,
                },
                Operation::Begin,
            )
        } else {
            return None;
        };
        let Some(id) = self
            .last_id
            .max(live.last_id)
            .max(tick.saturating_mul(65536))
            .checked_add(1)
        else {
            return self.expire();
        };
        // Viper 使用 QPC 时钟，等待回执则采用本地 GetTickCount64 时钟，互不比较。
        let deadline = tick.saturating_add(2000);
        let provider_deadline = live.tick.saturating_add(2000);
        if !write(
            "body-request.txt",
            &operation.encode(owner, id, provider_deadline),
        ) {
            self.message = Message::Failed;
            return None;
        }
        self.last_id = id;
        match operation {
            Operation::Begin => self.begin = false,
            Operation::Set(index, _) => self.desired[index] = None,
            Operation::Reset => self.reset = false,
            _ => {}
        }
        self.pending = Some(Pending {
            owner,
            id,
            deadline,
            op: operation,
        });
        None
    }
    pub(super) fn tick(&mut self, now: Instant) -> Option<Completion> {
        if !self.active() || self.next_poll.is_some_and(|at| now < at) {
            return None;
        }
        self.next_poll = Some(now + Duration::from_millis(50));
        // SAFETY: Windows 单调系统计数用于本地等待期限、请求编号和租约脉冲。
        let tick = unsafe { GetTickCount64() };
        let root = root();
        self.update(root.as_deref().and_then(read_live), tick, |name, data| {
            root.as_deref().is_some_and(|path| {
                super::super::unified_lfr_client::write_record(path, name, data).is_ok()
            })
        })
    }
    pub(super) fn frame(&self, english: bool) -> BodySliderFrame {
        let (_, _, start, end) = GROUPS[self.group];
        let text = |zh: &str, en: &str| {
            if english {
                en.to_owned()
            } else {
                zh.to_owned()
            }
        };
        let ready = self.ready();
        let status = if self.terminal == Some(Operation::Cancel) {
            Message::Cancelling
        } else if self.terminal == Some(Operation::Save) {
            Message::Applying
        } else if self.pending.is_some_and(|p| p.op == Operation::Begin) {
            Message::Waiting
        } else if self.live.is_none() {
            Message::Unavailable
        } else {
            self.message
        };
        let status = match status {
            Message::Waiting => text("正在进入体型编辑", "Entering body adjustment"),
            Message::Editing => text("实时预览", "Live preview"),
            Message::Applying => text("正在保存调整", "Saving changes"),
            Message::Cancelling => text("正在恢复体型", "Restoring physique"),
            Message::Unavailable => text(
                "原生体型组件或当前角色不可用",
                "Body component or protagonist unavailable",
            ),
            Message::Busy => text("组件忙，请稍候", "Component busy; please wait"),
            Message::Yielding => text("外部体型组件正在接管", "External body component is active"),
            Message::Stale => text("状态已更新，请重试", "State changed; retry"),
            Message::Failed => text("操作失败，请重试", "Operation failed; retry"),
            Message::Invalid => text("操作不可用", "Operation unavailable"),
        };
        BodySliderFrame {
            lead: match self
                .owner
                .map(|owner| owner.slot)
                .or_else(|| self.live.as_ref().map(|live| live.slot))
            {
                Some(0) => "Jason".into(),
                Some(1) => "Lucia".into(),
                _ => String::new(),
            },
            groups: GROUPS.iter().map(|(zh, en, _, _)| text(zh, en)).collect(),
            group: self.group,
            rows: (start..end)
                .map(|id| {
                    let channel = &CHANNELS[id];
                    BodySliderRow {
                        id,
                        name: text(channel.zh, channel.en),
                        min: channel.min,
                        max: channel.max,
                        value: self.value(id),
                        enabled: self.applicable(id),
                    }
                })
                .collect(),
            selected: self.selected,
            first: self.first,
            dirty: self.live.as_ref().is_some_and(|live| live.dirty)
                || self.desired.iter().any(Option::is_some)
                || self.reset
                || self
                    .pending
                    .is_some_and(|p| matches!(p.op, Operation::Set(..) | Operation::Reset)),
            ready,
            status,
        }
    }
}

fn read_live(root: &Path) -> Option<Live> {
    let record =
        super::super::unified_lfr_client::read_record(&root.join("body-state.txt"), 4096, true)?;
    parse_live(&record)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(phase: Phase, slot: u8, session: u64, last_id: u64, result: Receipt) -> Live {
        Live {
            epoch: 7,
            tick: 80_000,
            phase,
            slot,
            session,
            revision: 1,
            last_id,
            last_result: result,
            dirty: false,
            values: [0; CHANNEL_COUNT],
        }
    }
    fn poll(
        editor: &mut Editor,
        state: Option<Live>,
        tick: u64,
        writes: &mut Vec<(String, String)>,
    ) -> Option<Completion> {
        editor.update(state, tick, |name, text| {
            writes.push((name.into(), text.into()));
            true
        })
    }
    fn last_request(writes: &[(String, String)]) -> &str {
        writes
            .iter()
            .rev()
            .find(|(name, _)| name == "body-request.txt")
            .unwrap()
            .1
            .as_str()
    }
    fn begin(editor: &mut Editor, writes: &mut Vec<(String, String)>, slot: u8) -> Live {
        editor.enter();
        poll(
            editor,
            Some(record(Phase::Ready, slot, 0, 0, Receipt::Idle)),
            1000,
            writes,
        );
        let pending = editor.pending.unwrap();
        assert_eq!(
            last_request(writes),
            format!("BS1 7 {} 82000 0 begin {slot}", pending.id)
        );
        let editing = record(Phase::Editing, slot, pending.id, pending.id, Receipt::Ok);
        poll(editor, Some(editing.clone()), 1050, writes);
        assert!(editor.ready());
        editing
    }

    #[test]
    fn protocol_is_strict_and_groups_cover_original_channels_with_applicability() {
        let text = format!(
            "BS1 7 80000 editing 1 3 2 4 ok 0 {}",
            (0..36).map(|_| "0").collect::<Vec<_>>().join(" ")
        );
        assert_eq!(
            parse_live(&text).unwrap(),
            Live {
                revision: 2,
                ..record(Phase::Editing, 1, 3, 4, Receipt::Ok)
            }
        );
        assert!(parse_live(&(text.clone() + " 0")).is_none());
        assert!(parse_live(&text.replace("editing 1 3", "editing 2 3")).is_none());
        assert!(parse_live(&text.replace("editing 1 3", "ready 1 3")).is_none());
        assert!(parse_live(&text.replace("BS1", "BS2")).is_none());
        let mut editor = Editor::default();
        let mut writes = Vec::new();
        begin(&mut editor, &mut writes, 0);
        let mut rows = Vec::new();
        for group in 0..GROUPS.len() {
            editor.select_group(group);
            rows.extend(editor.frame(false).rows);
        }
        assert_eq!(
            rows.iter().map(|row| row.id).collect::<Vec<_>>(),
            (0..36).collect::<Vec<_>>()
        );
        assert_eq!(
            rows.iter()
                .filter(|row| !row.enabled)
                .map(|row| row.id)
                .collect::<Vec<_>>(),
            [3, 4, 35]
        );
        assert_eq!((rows[11].min, rows[11].max), (-50, 100));
        assert_eq!((rows[35].min, rows[35].max), (-50, 50));
        assert_eq!(rows[7].min, 0);
    }

    #[test]
    fn changes_coalesce_until_receipts_and_save_waits_for_latest_value() {
        let mut editor = Editor::default();
        let mut writes = Vec::new();
        let mut live = begin(&mut editor, &mut writes, 1);
        editor.input(None, Some(Target::BodySliderValue(0, 5)), false);
        poll(&mut editor, Some(live.clone()), 1100, &mut writes);
        let first = editor.pending.unwrap();
        assert_eq!(first.op, Operation::Set(0, 5));
        editor.input(Some(Command::Right), None, false);
        editor.input(Some(Command::Right), None, true);
        assert_eq!(editor.frame(false).rows[0].value, 35);
        editor.input(None, Some(Target::BodyApply), false);
        let count = writes.len();
        poll(&mut editor, Some(live.clone()), 1150, &mut writes);
        assert_eq!(writes.len(), count);
        live.last_id = first.id;
        live.values[0] = 5;
        poll(&mut editor, Some(live.clone()), 1200, &mut writes);
        let second = editor.pending.unwrap();
        assert_eq!(second.op, Operation::Set(0, 35));
        assert!(second.id > first.id);
        live.last_id = second.id;
        live.values[0] = 35;
        poll(&mut editor, Some(live.clone()), 1250, &mut writes);
        assert_eq!(editor.pending.unwrap().op, Operation::Save);
        live.last_id = editor.pending.unwrap().id;
        live.last_result = Receipt::Failed;
        poll(&mut editor, Some(live.clone()), 1300, &mut writes);
        assert!(editor.ready());
        assert_eq!(editor.frame(false).rows[0].value, 35);
        assert_eq!(editor.message, Message::Failed);
        editor.input(None, Some(Target::BodyApply), false);
        poll(&mut editor, Some(live.clone()), 1350, &mut writes);
        live.last_id = editor.pending.unwrap().id;
        live.session = 0;
        live.phase = Phase::Ready;
        live.last_result = Receipt::Ok;
        assert_eq!(
            poll(&mut editor, Some(live), 1400, &mut writes),
            Some(Completion::Saved)
        );
        assert!(!editor.active());
    }

    #[test]
    fn release_or_cancel_never_sends_queued_changes_and_disables_lease() {
        let mut editor = Editor::default();
        let mut writes = Vec::new();
        let mut live = begin(&mut editor, &mut writes, 1);
        editor.set(0, 25);
        poll(&mut editor, Some(live.clone()), 1100, &mut writes);
        let pending = editor.pending.unwrap();
        editor.set(0, 90);
        editor.leave();
        let count = writes.len();
        poll(&mut editor, Some(live.clone()), 2200, &mut writes);
        assert_eq!(writes.len(), count);
        live.last_id = pending.id;
        live.values[0] = 25;
        poll(&mut editor, Some(live.clone()), 2250, &mut writes);
        assert_eq!(editor.pending.unwrap().op, Operation::Cancel);
        assert!(editor.desired.iter().all(Option::is_none));
        live.last_id = editor.pending.unwrap().id;
        live.session = 0;
        live.phase = Phase::Unavailable;
        live.slot = 2;
        live.last_result = Receipt::Failed;
        assert_eq!(
            poll(&mut editor, Some(live), 2300, &mut writes),
            Some(Completion::Restoring)
        );
        assert!(!editor.active());
    }

    #[test]
    fn reset_while_inflight_and_expired_session_cannot_send_more_requests() {
        let mut editor = Editor::default();
        let mut writes = Vec::new();
        let mut live = begin(&mut editor, &mut writes, 0);
        editor.set(3, 50);
        assert!(editor.desired[3].is_none());
        editor.set(0, 250);
        poll(&mut editor, Some(live.clone()), 1100, &mut writes);
        assert_eq!(editor.pending.unwrap().op, Operation::Set(0, 100));
        editor.input(None, Some(Target::BodyResetAll), false);
        editor.set(0, -25);
        live.last_id = editor.pending.unwrap().id;
        poll(&mut editor, Some(live.clone()), 1150, &mut writes);
        assert_eq!(editor.pending.unwrap().op, Operation::Reset);
        assert_eq!(editor.frame(false).rows[0].value, -25);
        live.last_id = editor.pending.unwrap().id;
        poll(&mut editor, Some(live.clone()), 1200, &mut writes);
        assert_eq!(editor.pending.unwrap().op, Operation::Set(0, -25));
        live.last_id = editor.pending.unwrap().id;
        live.last_result = Receipt::Expired;
        live.session = 0;
        live.phase = Phase::Ready;
        let count = writes.len();
        assert_eq!(
            poll(&mut editor, Some(live.clone()), 1250, &mut writes),
            Some(Completion::Expired)
        );
        assert_eq!(poll(&mut editor, Some(live), 1300, &mut writes), None);
        assert_eq!(writes.len(), count);
    }

    #[test]
    fn unavailable_entry_cancel_and_lease_timeout_are_safe_to_reenter() {
        let mut editor = Editor::default();
        let mut writes = Vec::new();
        editor.enter();
        poll(&mut editor, None, 1000, &mut writes);
        assert!(!editor.ready());
        editor.leave();
        assert!(!editor.active());
        let live = begin(&mut editor, &mut writes, 1);
        assert!(writes.iter().any(|(name, _)| name == "body-lease.txt"));
        let count = writes.len();
        poll(&mut editor, None, 2000, &mut writes);
        assert!(!editor.ready());
        assert_eq!(
            poll(&mut editor, None, 6100, &mut writes),
            Some(Completion::Expired)
        );
        assert_eq!(writes.len(), count);
        assert!(!editor.active());
        assert!(live.session > 0);
    }
}
