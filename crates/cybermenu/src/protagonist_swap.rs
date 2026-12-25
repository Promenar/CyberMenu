//! 主角模型替换仅通过已加载模组公开的版本化接口完成。
use super::*;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Op { Enabled, Places, Model(u8), Look(u8), Wardrobe(u8), Body(u8), Moves(u8) }

impl Op {
    fn field(self) -> (u32, u32) {
        match self {
            Self::Enabled => (2, 0), Self::Places => (3, 0),
            Self::Model(lead) => (6, lead.into()), Self::Look(lead) => (7, lead.into()),
            Self::Wardrobe(lead) => (9, lead.into()), Self::Body(lead) => (10, lead.into()),
            Self::Moves(lead) => (11, lead.into()),
        }
    }
    pub fn toggle(self) -> bool { matches!(self, Self::Enabled | Self::Places | Self::Wardrobe(_)) }
}

#[cfg(not(test))]
fn call(op: u32, lead: u32, value: u64) -> Option<i64> {
    if std::env::var_os("VICTORY_POLICEMENU_SWAP").as_deref() != Some(std::ffi::OsStr::new("1")) { return None; }
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    let name: Vec<u16> = "protagonist-swap.dll\0".encode_utf16().collect();
    // SAFETY: 只查询已由宿主加载的 DLL 和约定的版本化导出。
    unsafe {
        let module = GetModuleHandleW(name.as_ptr());
        if module.is_null() { return None; }
        let raw = GetProcAddress(module, c"PoliceProtagonistSwapV1".as_ptr().cast())?;
        let bridge: unsafe extern "system" fn(u32, u32, u64) -> i64 = std::mem::transmute(raw);
        if bridge(0, 0, 0) != 1 { return None; }
        Some(bridge(op, lead, value))
    }
}

#[cfg(test)]
thread_local! { static FIXTURE: std::cell::RefCell<Option<Box<dyn FnMut(u32, u32, u64) -> i64>>> = Default::default(); }
#[cfg(test)]
fn call(op: u32, lead: u32, value: u64) -> Option<i64> {
    FIXTURE.with(|f| f.borrow_mut().as_mut().map(|func| func(op, lead, value)))
}

fn number(op: u32, lead: u32) -> Option<usize> { usize::try_from(call(op, lead, 0)?).ok() }

fn string(op: u32, lead: u32, index: usize) -> Option<String> {
    let mut bytes = Vec::new();
    for chunk in 0..16 {
        let value = call(op, lead, (index * 16 + chunk) as u64)?;
        if value == -1 { return None; }
        let part = value.to_le_bytes();
        let end = part.iter().position(|&b| b == 0).unwrap_or(8);
        bytes.extend_from_slice(&part[..end]);
        if end < 8 { break; }
    }
    String::from_utf8(bytes).ok().filter(|s| !s.is_empty())
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Model { pub index: usize, pub id: String, pub name: String }

impl Model {
    fn label(&self, lead: u8, english: bool) -> String {
        if english { return self.name.clone(); }
        match self.id.as_str() {
            "lucia" if lead == 0 => "原版露西亚".into(),
            "jason" if lead == 1 => "原版杰森".into(),
            "lucia" => "露西亚 · Lucia".into(),
            "jason" => "杰森 · Jason".into(),
            "mandy" => "曼迪 · Mandy".into(),
            "vicki" => "薇琪 · Vicki".into(),
            _ => self.name.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
struct Lead { roster: Vec<Model>, model: usize, look: usize, count: usize, wardrobe: bool, body: bool, moves: usize, status: usize }

#[derive(Clone, Debug, PartialEq, Default)]
struct Snapshot { ready: bool, enabled: bool, places: bool, saved: bool, leads: [Lead; 2] }

#[derive(Default)]
pub(super) struct State { snapshot: Snapshot, at: Option<Instant>, pub picker: Option<Picker> }

#[derive(Debug)]
pub(super) struct Picker { pub lead: u8, pub query: String, pub picked: Option<usize>, pub top: usize }

const VISIBLE: usize = 7;

impl State {
    pub fn refresh(&mut self, force: bool) -> bool {
        if !force && self.at.is_some_and(|t| t.elapsed() < Duration::from_millis(350)) { return false; }
        self.at = Some(Instant::now());
        let mut next = Snapshot::default();
        if number(0, 0) == Some(1) && number(1, 0) == Some(1) {
            next.ready = true;
            next.enabled = number(2, 0) == Some(1);
            next.places = number(3, 0) == Some(1);
            next.saved = number(13, 0) == Some(1);
            for (i, lead) in next.leads.iter_mut().enumerate() {
                let id = i as u32;
                let total = number(4, id).unwrap_or_default().min(4096);
                let previous = &self.snapshot.leads[i].roster;
                lead.roster = if total > 0 && previous.len() == total { previous.clone() } else {
                    (0..total).filter_map(|index| Some(Model { index, id: string(20, id, index)?, name: string(21, id, index)? })).collect()
                };
                lead.model = number(6, id).unwrap_or(usize::MAX);
                lead.look = number(7, id).unwrap_or_default();
                lead.count = number(8, id).unwrap_or_default().min(4096);
                lead.wardrobe = number(9, id) == Some(1);
                lead.body = number(10, id) == Some(1);
                lead.moves = number(11, id).unwrap_or_default();
                lead.status = number(12, id).unwrap_or_default();
            }
        }
        let changed = self.snapshot != next;
        self.snapshot = next;
        if !self.snapshot.ready { self.picker = None; }
        changed
    }

    fn lead(&self, op: Op) -> &Lead { &self.snapshot.leads[op.field().1 as usize] }
    pub fn requested(&self, op: Op) -> Option<bool> {
        if !op.toggle() { return None; }
        Some(match op { Op::Enabled => self.snapshot.enabled, Op::Places => self.snapshot.places,
            Op::Wardrobe(_) => self.lead(op).wardrobe, _ => false })
    }
    pub fn options(&self, op: Op, english: bool) -> Option<(usize, Vec<String>)> {
        if !self.snapshot.ready { return None; }
        let lead = self.lead(op);
        let tr = |zh: &'static str, en| if english { en } else { zh };
        let (current, values) = match op {
            Op::Look(_) if lead.count > 0 => (lead.look, (0..lead.count).map(|i| format!("{} {:02}", tr("套装", "Outfit"), i)).collect()),
            Op::Body(_) => (usize::from(lead.body), vec![tr("原主角骨架", "Original skeleton").into(), tr("模型骨架（实验）", "Model skeleton (experimental)").into()]),
            Op::Moves(_) => (lead.moves, vec![tr("原主角", "Original protagonist").into(), tr("另一主角", "Other protagonist").into(), tr("模型自身", "Selected model").into()]),
            _ => return None,
        };
        (current < values.len()).then_some((current, values))
    }
    pub fn model_name(&self, lead: u8) -> Option<&str> {
        let actor = &self.snapshot.leads[lead as usize];
        actor.roster.iter().find(|m| m.index == actor.model).map(|m| m.name.as_str())
    }
    fn model_label(&self, lead: u8, english: bool) -> Option<String> {
        let actor = &self.snapshot.leads[lead as usize];
        actor.roster.iter().find(|m| m.index == actor.model).map(|m| m.label(lead, english))
    }
    pub fn folder_value(&self, lead: u8, english: bool) -> String {
        if let Some(name) = self.model_label(lead, english) {
            let actor = &self.snapshot.leads[lead as usize];
            return format!("{name} · {:02}", actor.look);
        }
        if english { "Waiting" } else { "等待加载" }.into()
    }
    fn status(&self, op: Op, english: bool) -> &'static str {
        let tr = |zh: &'static str, en| if english { en } else { zh };
        if !self.snapshot.ready { return tr("模组未就绪", "Mod not ready"); }
        let lead = self.lead(op);
        match op {
            Op::Look(_) if lead.count == 0 => match lead.status {
                2 => tr("无可选套装", "No outfits"), 3 => tr("模型未找到", "Model not found"),
                _ => tr("等待加载", "Loading"),
            },
            _ => tr("设置不可用", "Setting unavailable"),
        }
    }
    pub fn row(&self, op: Op, name: String, english: bool) -> (Row, String) {
        let tr = |zh: &'static str, en| if english { en } else { zh };
        let ready = self.snapshot.ready;
        let (enabled, on, value) = if !ready { (false, false, self.status(op, english).into()) }
        else if let Some(on) = self.requested(op) { (true, on, tr(if on { "开启" } else { "关闭" }, if on { "On" } else { "Off" }).into()) }
        else if let Op::Model(lead) = op { (true, false, self.model_label(lead, english).unwrap_or_else(|| tr("选择模型", "Choose model").into())) }
        else if let Some((current, values)) = self.options(op, english) { (true, false, values[current].clone()) }
        else { (false, false, self.status(op, english).into()) };
        let info = match op {
            Op::Enabled => tr("保留原主角的剧情身份、骨架、动作和语音，替换模型外观。两位主角的选择及开关自动保存，下次启动直接应用。", "Replace appearance while retaining protagonist identity, missions, voice and original-skeleton animations. Both protagonists' settings save automatically."),
            Op::Places => tr("交换原角色出场的外观，设置自动保存。", "Swap the appearances of the original protagonists. Settings save automatically."),
            Op::Model(_) => tr("搜索模型名称或代号，选定后确认应用外观。", "Search models by name or ID, then confirm to apply."),
            Op::Look(_) => tr("按实际加载的模型套装列表选款。选择套装会自动关闭游戏衣柜。", "Select from the loaded model's outfits. Selecting an outfit disables the game wardrobe."),
            Op::Wardrobe(_) => tr("开启后允许游戏衣柜、理发店、商店及剧情换装应用到所选模型；关闭后保留选定套装。", "Allow the native wardrobe, barbers, shops and story outfit changes to apply to the selected model. Turn off to retain the selected outfit."),
            Op::Body(_) => tr("默认保留原主角骨架。模型自身骨架为实验选项。", "Defaults to the original protagonist skeleton. The model skeleton is experimental."),
            Op::Moves(_) => tr("选择格斗与动作来源（原主角骨架与模型骨架均支持，读档或切人后生效）。", "Choose combat movement source (supported on both original and model skeletons; applies after reload or lead switch)."),
        };
        let detail = if !enabled { format!("{} · {info}", self.status(op, english)) }
            else if ready && !self.snapshot.saved { format!("{info} {}", tr("设置尚未确认保存。", "Settings are not confirmed saved.")) }
            else { info.into() };
        (Row { name, value, enabled, on }, detail)
    }
    fn write(&mut self, op: Op, value: usize) -> i64 {
        self.refresh(false);
        if !self.snapshot.ready { return 0; }
        let (field, lead) = op.field();
        let result = call(100 + field, lead, value as u64).unwrap_or(0);
        self.refresh(true);
        result
    }
    pub fn open_picker(&mut self, lead: u8) -> bool {
        self.refresh(false);
        if !self.snapshot.ready { return false; }
        let actor = &self.snapshot.leads[lead as usize];
        let picked = actor.roster.iter().position(|m| m.index == actor.model);
        self.picker = Some(Picker { lead, query: String::new(), picked, top: picked.unwrap_or_default().saturating_sub(VISIBLE - 1) });
        true
    }
    fn matches(&self) -> Vec<usize> {
        let Some(picker) = &self.picker else { return Vec::new(); };
        let query = picker.query.trim().to_lowercase();
        self.snapshot.leads[picker.lead as usize].roster.iter().enumerate().filter_map(|(i, model)| {
            (query.is_empty() || model.name.to_lowercase().contains(&query) || model.id.to_lowercase().contains(&query) || model.label(picker.lead, false).to_lowercase().contains(&query)).then_some(i)
        }).collect()
    }
    pub fn update_query(&mut self, query: String) {
        if let Some(picker) = &mut self.picker { picker.query = query; picker.top = 0; }
        let matches = self.matches();
        if let Some(picker) = &mut self.picker { if !picker.picked.is_some_and(|i| matches.contains(&i)) { picker.picked = None; } }
    }
    pub fn select_row(&mut self, row: usize) {
        let matches = self.matches();
        if let Some(picker) = &mut self.picker { picker.picked = matches.get(picker.top + row).copied(); }
    }
    pub fn move_selection(&mut self, forward: bool) {
        let matches = self.matches();
        if let Some(picker) = &mut self.picker {
            let index = picker.picked.and_then(|id| matches.iter().position(|&i| i == id));
            let next = index.map_or(0, |i| if forward { (i + 1).min(matches.len().saturating_sub(1)) } else { i.saturating_sub(1) });
            picker.picked = matches.get(next).copied();
            if next < picker.top { picker.top = next; }
            if next >= picker.top + VISIBLE { picker.top = next + 1 - VISIBLE; }
        }
    }
    pub fn scroll(&mut self, forward: bool) {
        let len = self.matches().len();
        if let Some(picker) = &mut self.picker {
            picker.top = if forward { (picker.top + 1).min(len.saturating_sub(VISIBLE)) } else { picker.top.saturating_sub(1) };
        }
    }
    pub fn frame(&self, english: bool) -> Option<crate::overlay::SwapPickerFrame> {
        let picker = self.picker.as_ref()?;
        let matches = self.matches();
        let actor = &self.snapshot.leads[picker.lead as usize];
        Some(crate::overlay::SwapPickerFrame {
            lead: picker.lead, query: picker.query.clone(), count: matches.len(), top: picker.top,
            rows: matches.iter().skip(picker.top).take(VISIBLE).filter_map(|&i| actor.roster.get(i).map(|m| (m.label(picker.lead, english), m.id.clone(), picker.picked == Some(i)))).collect(),
            selected: picker.picked.and_then(|i| actor.roster.get(i)).map(|m| m.label(picker.lead, english)),
        })
    }
    pub fn apply_picker(&mut self) -> Option<i64> {
        let picker = self.picker.as_ref()?;
        let actor = &self.snapshot.leads[picker.lead as usize];
        let index = actor.roster.get(picker.picked?)?.index;
        let op = Op::Model(picker.lead);
        self.picker = None;
        Some(self.write(op, index))
    }
}

pub(super) fn report(menu: &mut Menu, result: i64) {
    match result {
        1 => menu.notice("已应用并保存", "Applied and saved"),
        -1 => menu.notice("保存失败，请重试", "Save failed; try again"),
        _ => menu.notice("主角模型设置暂不可用", "Protagonist model setting unavailable"),
    }
}

pub(super) fn apply(menu: &mut Menu, op: Op, value: usize) {
    let result = menu.swap.write(op, value);
    report(menu, result);
    menu.revise();
}

pub(super) fn activate(menu: &mut Menu, op: Op) {
    menu.swap.refresh(false);
    if let Op::Model(lead) = op {
        if !menu.swap.open_picker(lead) { report(menu, 0); }
    } else if let Some(on) = menu.swap.requested(op) { apply(menu, op, usize::from(!on)); }
    else { report(menu, 0); }
    menu.revise();
}

#[cfg(test)]
pub(super) fn with_fixture<T>(test: impl FnOnce() -> T) -> T {
    let mut enabled = true;
    let mut places = false;
    let mut saved = true;
        let mut actors = [(1usize, 7usize, true, false, 0usize), (7, 0, false, false, 0)];
    FIXTURE.with(|f| *f.borrow_mut() = Some(Box::new(move |op, lead, value| {
        let names = ["Lucia", "Mandy", "Andrea", "Cal", "Annabelle", "Beatrix", "Camila", "Jason", "Abe", "Vicki"];
        let ids = ["lucia", "mandy", "andrea", "cal", "annabelle", "beatrix", "camila", "jason", "abe", "vicki"];
        let actor = &mut actors[lead as usize];
        match op {
            0 | 1 | 12 => 1,
            2 => enabled.into(), 3 => places.into(), 4 => names.len() as i64,
            6 => actor.0 as i64, 7 => actor.1 as i64, 8 => 13,
            9 => actor.2.into(), 10 => actor.3.into(), 11 => actor.4 as i64, 13 => saved.into(),
            20 | 21 => {
                let items = if op == 20 { &ids } else { &names };
                let Some(s) = items.get((value / 16) as usize) else { return -1; };
                let mut bytes = [0u8; 8];
                let offset = (value % 16) as usize * 8;
                if let Some(tail) = s.as_bytes().get(offset..) { let len = tail.len().min(8); bytes[..len].copy_from_slice(&tail[..len]); }
                i64::from_le_bytes(bytes)
            }
            102 => { enabled = value == 1; 1 },
            103 => { places = value == 1; 1 },
            106 if (value as usize) < names.len() => { actor.0 = value as usize; actor.1 = 0; 1 },
            107 if value < 13 => { actor.1 = value as usize; actor.2 = false; 1 },
            109 => { actor.2 = value == 1; 1 },
            110 => { actor.3 = value == 1; 1 },
            111 if value == 2 => { saved = false; -1 },
            111 if value < 3 => { actor.4 = value as usize; 1 },
            _ => 0,
        }
    })));
    struct Reset;
    impl Drop for Reset { fn drop(&mut self) { FIXTURE.with(|f| *f.borrow_mut() = None); } }
    let _reset = Reset;
    test()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bridge_reads_real_values_and_reloads_after_writes() {
        with_fixture(|| {
            let mut state = State::default();
            assert!(state.refresh(true));
            assert_eq!(state.model_name(0), Some("Mandy"));
            assert_eq!(state.options(Op::Look(0), false).unwrap().0, 7);
            assert_eq!(state.options(Op::Look(0), false).unwrap().1.len(), 13);
            assert_eq!(state.options(Op::Moves(0), false).unwrap().0, 0);
            assert_eq!(state.write(Op::Look(0), 8), 1);
            assert_eq!(state.requested(Op::Wardrobe(0)), Some(false));
            assert_eq!(state.options(Op::Look(0), false).unwrap().0, 8);
            assert_eq!(state.write(Op::Body(0), 1), 1);
            assert_eq!(state.write(Op::Moves(0), 1), 1);
            assert_eq!(state.options(Op::Moves(0), false).unwrap().0, 1);
            assert_eq!(state.write(Op::Moves(0), 2), -1);
            assert_eq!(state.options(Op::Moves(0), false).unwrap().0, 1);
            assert!(!state.snapshot.saved);
            assert_eq!(state.options(Op::Look(1), false).unwrap().0, 0);
        });
    }

    #[test]
    fn model_search_keeps_actual_roster_index_and_confirms_only_selected_model() {
        with_fixture(|| {
            let mut state = State::default();
            assert!(state.open_picker(0));
            assert_eq!(state.frame(false).unwrap().count, 10);
            state.update_query("Andrea".into());
            assert_eq!(state.frame(false).unwrap().count, 1);
            assert_eq!(state.apply_picker(), None);
            assert_eq!(state.model_name(0), Some("Mandy"));
            state.select_row(0);
            assert_eq!(state.apply_picker(), Some(1));
            assert_eq!(state.model_name(0), Some("Andrea"));
            assert_eq!(state.options(Op::Look(0), false).unwrap().0, 0);
            assert_eq!(state.model_name(1), Some("Jason"));
        });
        let mut state = State::default();
        assert!(!state.open_picker(0));
        assert_eq!(state.write(Op::Enabled, 1), 0);
    }
}
