//! 统一菜单投影独立犯罪组织与原版外观组件的页面、回执。
use super::*;
use super::super::unified_lfr_client::{Endpoint, NativeNav, NativeUi, PageSnapshot, Receipt, ResultCode, RowKind};
use super::super::unified_lfr_projection as lfr_text;
use super::super::unified_native_localization as native_text;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone, Default, PartialEq, Eq)]
struct Observation {
    page: Option<Arc<PageSnapshot>>,
    receipt: Option<Receipt>,
    busy: bool,
}

impl Observation {
    fn read(endpoint: Endpoint) -> Self {
        let (page, receipt, busy) = endpoint.observation();
        Self { page, receipt, busy }
    }
}

struct NativeTextDraft {
    endpoint: Endpoint,
    ui: NativeUi,
    draft: String,
    submitted: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NamePhase { Editing, Search, Confirm, Closing }
struct WardrobeNameDraft { page: u32, epoch: u64, draft: String, phase: NamePhase }

pub(super) fn unified_wardrobe() -> bool {
    #[cfg(test)] if WARDROBE_TEST.with(std::cell::Cell::get) { return true; }
    std::env::var_os("MANDYMENU_UNIFIED_WARDROBE").as_deref() == Some(std::ffi::OsStr::new("1"))
}
#[cfg(test)]
thread_local! { static WARDROBE_TEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
#[cfg(test)]
pub(super) fn with_test_wardrobe(test: impl FnOnce()) {
    struct Reset;
    impl Drop for Reset { fn drop(&mut self) { WARDROBE_TEST.with(|v|v.set(false)); } }
    WARDROBE_TEST.with(|v|v.set(true)); let _reset=Reset; test();
}

fn appearance_enabled() -> bool { unified_wardrobe() || !body_editor::standalone() }

const WARDROBE_TABS: [&str; 4] = ["tab_clothing", "tab_hair", "tab_makeup", "tab_presets"];
const WARDROBE_FILTERS: [&str; 3] = ["filter_all", "filter_current", "filter_favorites"];

#[derive(Default)]
pub(super) struct Runtime {
    observations: [Observation; 2],
    appearance_active: bool,
    close_appearance: bool,
    native_closing: bool,
    appearance_epoch: Option<u64>,
    appearance_open_request: Option<u128>,
    next_pulse: Option<Instant>,
    next_idle_poll: Option<Instant>,
    text: Option<NativeTextDraft>,
    wardrobe_name: Option<WardrobeNameDraft>,
    camera_seq: u64,
    camera_values: [i32; 3],
    camera_sent: [i32; 3],
    camera_keys: u8,
    next_camera_send: Option<Instant>,
}

impl Runtime {
    fn sync_appearance_session(&mut self, observed: &Observation) -> bool {
        let Some(page) = observed.page.as_ref() else { return false; };
        let mut changed = false;
        if self.appearance_epoch.is_some_and(|epoch| epoch != page.epoch || page.station == "Appearance (closed)") {
            self.appearance_epoch = None;
            self.next_pulse = None;
            self.camera_values = [0; 3];
            self.camera_sent = [0; 3];
            self.next_camera_send = None;
            changed = true;
        }
        if let Some(id) = self.appearance_open_request {
            if let Some(receipt) = observed.receipt.filter(|r| r.id == id && r.code != ResultCode::Pending) {
                self.appearance_open_request = None;
                if receipt.code == ResultCode::Accepted && page.station == "Appearance"
                    && page.revision >= receipt.revision
                {
                    self.appearance_epoch = Some(page.epoch);
                    self.next_pulse = None;
                }
                changed = true;
            } else if !observed.busy {
                // 新世代或已经终结的请求不能阻止后续打开。
                self.appearance_open_request = None;
                changed = true;
            }
        }
        changed
    }
}

pub(super) fn source(workspace: &Workspace) -> Option<Endpoint> {
    match workspace.area {
        CHARACTER if appearance_enabled() && workspace.track().layers.iter().any(|layer| layer.folder == if unified_wardrobe() { "appearance_editor" } else { "appearance_native" }) => Some(Endpoint::Appearance),
        CREW if !Endpoint::crime_disabled() && workspace.track().layers.iter().any(|layer| layer.folder == "crime_native") => Some(Endpoint::Crime),
        _ => None,
    }
}

pub(super) fn folder_source(id: &str) -> Option<Endpoint> {
    match id {
        "appearance_editor" if unified_wardrobe() => Some(Endpoint::Appearance),
        "appearance_native" if !body_editor::standalone() && !unified_wardrobe() => Some(Endpoint::Appearance),
        "crime_native" if !Endpoint::crime_disabled() => Some(Endpoint::Crime),
        _ => None,
    }
}

fn source_area(endpoint: Endpoint) -> (usize, usize) {
    match endpoint {
        Endpoint::Lfr => (POLICE, 0), // 退役端点仅用于历史协议解析。
        Endpoint::Crime => (CREW, 3),
        Endpoint::Appearance => (CHARACTER, 1),
    }
}

// 保留历史快捷键和收藏的文件记录，退役的分类及旧体型动作不再执行。
pub(super) fn retired_career_id(id: &str) -> bool {
    let id = id.strip_prefix("key.").unwrap_or(id);
    (body_editor::standalone() && !unified_wardrobe() && (id == "appearance_native" || id.starts_with("appearance_native."))) ||
        (Endpoint::crime_disabled() && (id == "crime_native" || id.starts_with("crime."))) ||
        id.starts_with("lfr.") || matches!(id, "duty" | "station" | "career_profile" | "auto_calls" | "callout_type" |
        "callout_request" | "callout_accept" | "callout_complete" | "officer_loadout" |
        "body_lock" | "body_hold" | "lean" | "balanced" | "heavy" | "slim" | "restore_body") ||
        id.strip_prefix("body.").is_some_and(|n| matches!(n, "0" | "1" | "2" | "3" | "4"))
}

// 原外观的体型滑块入口已由角色页承接，保留其余组件的页面协议。
fn body_menu_name(name: &str) -> bool {
    name.get(..11).is_some_and(|prefix| prefix.eq_ignore_ascii_case("body slider"))
}
fn body_menu_page(page: &PageSnapshot) -> bool {
    body_menu_name(&page.title) || page.path.iter().any(|part| body_menu_name(part)) ||
        // 原版 SDK 的三个固定 body 页面 ID，涵盖父路径缺失时的类别页。
        std::env::var("MANDYMENU_NATIVE_APPEARANCE").as_deref() == Ok("1") && matches!(page.page_id, 24..=26)
}
fn hidden_row(endpoint: Endpoint, page: &PageSnapshot, row: &super::super::unified_lfr_client::Row) -> bool {
    endpoint == Endpoint::Appearance && (body_menu_name(&row.label) || body_menu_page(page) || unified_wardrobe()
        && row.action_id.as_deref().is_some_and(|id| WARDROBE_TABS.contains(&id) || WARDROBE_FILTERS.contains(&id)
            || matches!(id, "preview_keep" | "preview_cancel" | "camera_left" | "camera_right" | "camera_up" | "camera_down" | "camera_near" | "camera_far" | "preset_bind" | "character" | "feedback" | "catalog_group" | "catalog_favorite" | "preset_entry_favorite" | "preset_save")
            || id == "preset_body" && matches!(page.page_id,8|9|11)))
}

pub(super) fn dynamic_id(id: &str) -> bool {
    endpoint_identity(id).is_some()
}

fn endpoint_identity(id: &str) -> Option<(Endpoint, lfr_text::Identity)> {
    for endpoint in Endpoint::ALL {
        if endpoint == Endpoint::Appearance && !appearance_enabled() { continue; }
        if endpoint == Endpoint::Crime && Endpoint::crime_disabled() { continue; }
        if let Some(suffix) = id.strip_prefix(endpoint.prefix()).and_then(|rest| rest.strip_prefix(".row.")) {
            return Some((endpoint, lfr_text::Identity::parse(&format!("lfr.row.{suffix}"))?));
        }
    }
    None
}

fn resolve(id: &str) -> Option<(Endpoint, Arc<PageSnapshot>, lfr_text::Identity)> {
    let (endpoint, identity) = endpoint_identity(id)?;
    let page = endpoint.snapshot()?;
    let row = identity.resolve(&page)?;
    if hidden_row(endpoint, &page, row) { return None; }
    Some((endpoint, page, identity))
}

fn localized(endpoint: Endpoint, value: &str, english: bool) -> String {
    match endpoint {
        Endpoint::Appearance if unified_wardrobe() && !english => {
            let zh=match value {
                "Clothing"=>"服饰", "Hair"=>"发型", "Makeup"=>"妆容", "Presets"=>"预设", "All categories"=>"全部分类", "Native outfits"=>"原生套装", "Worn"=>"已穿戴", "Favorite"=>"已收藏",
                "Preset ID"=>"预设编号", "Exact items"=>"精确部件数量", "Update appearance"=>"更新外观", "Different model"=>"不同模型", "Catalog unavailable"=>"目录暂不可用", "No active character"=>"当前没有可操作角色", "Previous results"=>"上一页", "Next results"=>"下一页",
                "Preview full appearance"=>"试穿完整外观", "Preview clothing only"=>"仅试穿服饰", "Preview identity only"=>"仅试穿身份外观", "Include body snapshot"=>"包含体型快照", "Body snapshot"=>"体型快照",
                _=>return native_text::appearance_text(value,english),
            }; zh.into()
        },
        Endpoint::Appearance => native_text::appearance_text(value, english),
        Endpoint::Crime => native_text::crime_text(value, english),
        Endpoint::Lfr => value.into(),
    }
}

fn status(menu: &Menu, endpoint: Endpoint) -> String {
    if endpoint.busy() { return menu.tr("正在提交 · 等待组件回执", "Submitting · awaiting component receipt").into(); }
    let (zh,en) = match endpoint.last_result().map(|r| r.code) {
        Some(ResultCode::Accepted) => ("已受理", "Accepted"),
        Some(ResultCode::Stale | ResultCode::Expired) => ("界面状态已更新，请重试", "Page changed; retry"),
        Some(ResultCode::Invalid) => ("当前操作不可用", "Action unavailable"),
        Some(ResultCode::Failed) => ("组件操作失败", "Component action failed"),
        Some(ResultCode::Unconfirmed) => ("结果尚未确认", "Result not confirmed"),
        Some(ResultCode::Pending) => ("等待回执", "Awaiting receipt"),
        None => ("组件已就绪", "Component ready"),
    };
    menu.tr(zh,en).into()
}

pub(super) fn rows(menu: &Menu, endpoint: Endpoint, query: Option<&str>, title: &mut String, meta: &mut F4Frame) -> Vec<Link> {
    if endpoint == Endpoint::Lfr { return Vec::new(); }
    let (area, group) = source_area(endpoint);
    if endpoint == Endpoint::Appearance && unified_wardrobe() {
        meta.appearance_preview = true;
        meta.wardrobe = Some(crate::overlay::WardrobeFrame::default());
        *title = menu.tr("外观编辑", "Appearance editor").into();
    }
    let Some(page) = endpoint.snapshot() else {
        meta.subpage = true;
        meta.empty = Some((menu.tr("组件尚未返回运行页面", "Component has not returned a live page").into(), menu.tr("返回", "Back").into()));
        return Vec::new();
    };
    meta.subpage = true;
    meta.appearance_preview = endpoint == Endpoint::Appearance && (unified_wardrobe()
        || std::env::var("MANDYMENU_NATIVE_APPEARANCE").as_deref() == Ok("1") && page.station == "Appearance");
    *title = localized(endpoint, &page.title, menu.prefs.english);
    meta.receipt = status(menu, endpoint);
    if endpoint == Endpoint::Appearance && unified_wardrobe() && meta.appearance_preview {
        let action = |id: &str| page.rows.iter().find(|row| row.action_id.as_deref() == Some(id));
        let active = |id: &str| action(id).is_some_and(|row| row.kind == RowKind::Toggle(true));
        let enabled = |id: &str| action(id).is_some_and(|row| matches!(row.kind, RowKind::Action | RowKind::Toggle(_)));
        meta.wardrobe = Some(crate::overlay::WardrobeFrame {
            tab: WARDROBE_TABS.iter().position(|id| active(id)).unwrap_or_else(|| {
                let root = page.path.first().map(String::as_str).unwrap_or(&page.title);
                match root { "Hair" => 1, "Makeup" => 2, "Presets" => 3, _ => 0 }
            }),
            filters: WARDROBE_FILTERS.iter().any(|id| action(id).is_some()),
            filter: WARDROBE_FILTERS.iter().position(|id| active(id)).unwrap_or(0),
            can_keep: enabled("preview_keep") && !endpoint.busy(),
            can_cancel: enabled("preview_cancel") && !endpoint.busy(),
            can_save: action("preset_save").is_some_and(|row|row.kind==RowKind::Submenu) && !endpoint.busy(),
            preset_id: action("preset_id").and_then(|row| row.detail.parse().ok()),
            actor: action("character").map(|row| row.detail.clone()).unwrap_or_default(),
            body_snapshot: action("preset_body").and_then(|row| match row.kind { RowKind::Toggle(on) => Some(on), _ => None }),
            categories: page.rows.iter().filter(|row|row.action_id.as_deref()==Some("catalog_group")).map(|row|(localized(endpoint,&row.label,menu.prefs.english),row.detail=="Selected")).collect(),
        });
        if let Some(row) = action("feedback").filter(|row| !row.detail.is_empty()) { meta.receipt = localized(endpoint,&row.detail,menu.prefs.english); }
    }
    if endpoint == Endpoint::Appearance && std::env::var("MANDYMENU_NATIVE_APPEARANCE").as_deref() == Ok("1")
        && page.station == "Appearance" {
        meta.receipt.push_str(menu.tr(" · 镜头 Ins/Del 旋转 · 小键盘3/9 高度 · +/- 缩放", " · Camera Ins/Del orbit · Num3/9 height · Num +/- zoom"));
    }
    if let Some(query) = query {
        meta.search = Some(query.into());
        meta.native_search = true;
    }
    let query = query.unwrap_or("").trim().to_lowercase();
    let rows: Vec<Link> = page.rows.iter().filter_map(|row| {
        if hidden_row(endpoint, &page, row) { return None; }
        let label = localized(endpoint, &row.label, menu.prefs.english);
        if page.search.is_none() && !query.is_empty() && ![&label, &row.label, &row.detail, &row.description].iter()
            .any(|text| text.to_lowercase().contains(&query) || phonetic(text, &query)) {
            return None;
        }
        let identity = lfr_text::Identity::of(&page, row);
        let id = identity.id().replacen("lfr", endpoint.prefix(), 1);
        let key = (endpoint == Endpoint::Appearance && unified_wardrobe() && row.action_id.as_deref() == Some("preset_entry"))
            .then(|| row.description.strip_prefix("ID=")?.split(' ').next()?.parse::<u64>().ok().filter(|id| *id != 0))
            .flatten().map(|id| format!("appearance.apply.{id:016X}"));
        Some(Link {
            id, label,
            entry: Entry::Existing(Choice::Nothing), folder: row.kind == RowKind::Submenu,
            area, group,
            key,
        })
    }).collect();
    if rows.is_empty() { meta.empty = Some((menu.tr("没有匹配项目", "No matching items").into(), menu.tr("返回", "Back").into())); }
    rows
}

pub(super) fn display(menu: &Menu, link: &Link) -> Option<(Row, String, Control)> {
    let (endpoint, page, identity) = endpoint_identity(&link.id).and_then(|_| resolve(&link.id))?;
    let row = identity.resolve(&page)?;
    let on = row.kind == RowKind::Toggle(true);
    let enabled = !endpoint.busy() && (endpoint != Endpoint::Appearance || menu.f4.native_mods.appearance_epoch == Some(page.epoch) || cfg!(test)) && matches!(row.kind, RowKind::Action | RowKind::Submenu | RowKind::Toggle(_));
    let mut detail = localized(endpoint, &row.description, menu.prefs.english);
    let control = match row.kind {
        RowKind::Submenu => Control::Sub,
        RowKind::Toggle(_) => Control::SwitchWithStatus(on),
        RowKind::Action if endpoint.ui().is_some_and(|ui| ui.matches(&page) && ui.adjustable(identity.row)) => Control::Value(0, 2),
        RowKind::Action => Control::Run,
        RowKind::Info | RowKind::Disabled => Control::Info,
    };
    let mut value = if !row.detail.is_empty() { localized(endpoint, &row.detail, menu.prefs.english) }
        else { match row.kind {
            RowKind::Toggle(true) => menu.tr("开启", "On").into(),
            RowKind::Toggle(false) => menu.tr("关闭", "Off").into(),
            RowKind::Submenu => menu.tr("进入", "Open").into(),
            RowKind::Action => menu.tr("执行", "Run").into(),
            RowKind::Disabled => menu.tr("不可用", "Unavailable").into(),
            RowKind::Info => String::new(),
        }};
    if endpoint==Endpoint::Appearance && unified_wardrobe() && row.action_id.as_deref()==Some("catalog_part") {
        let count=row.description.split("Variants=").nth(1).and_then(|s|s.split_whitespace().next()).and_then(|s|s.parse::<usize>().ok());
        if let Some(count)=count { value=format!("{}{} {}",if row.description.contains("Worn") {menu.tr("已穿 · ","Worn · ")}else{""},count,menu.tr("款","styles")); }
        detail=format!("{} · {}",row.detail,detail);
    }
    Some((Row { name: link.label.clone(), value, enabled, on }, detail, control))
}

fn feedback(menu: &mut Menu, accepted: bool) {
    if accepted { menu.notice("请求已提交，等待组件回执", "Request submitted; awaiting component receipt"); }
    else { menu.notice("组件未受理，请等待状态更新", "Component did not accept; wait for state update"); }
    menu.revise();
}

pub(super) fn execute(menu: &mut Menu, id: &str, direction: Option<bool>) -> bool {
    if retired_career_id(id) { return true; }
    if !dynamic_id(id) { return false; }
    let Some((endpoint, page, identity)) = resolve(id) else {
        feedback(menu, false); return true;
    };
    let Some(row) = identity.resolve(&page) else { feedback(menu, false); return true; };
    if endpoint == Endpoint::Appearance && !cfg!(test) && menu.f4.native_mods.appearance_epoch != Some(page.epoch) {
        feedback(menu, false); return true;
    }
    if let Some(right) = direction
        && let Some(ui) = endpoint.ui().filter(|ui| ui.matches(&page) && ui.own_screen)
    {
        if ui.adjustable(identity.row) {
            feedback(menu, endpoint.side(identity.epoch, identity.revision, identity.page, identity.row, right));
        }
        return true;
    }
    let act = match row.kind {
        RowKind::Toggle(on) => direction.is_none_or(|desired| desired != on),
        RowKind::Action | RowKind::Submenu => direction != Some(false),
        RowKind::Info | RowKind::Disabled => false,
    };
    if act {
        let accepted = endpoint.activate(identity.epoch, identity.revision, identity.page, identity.row);
        if accepted && row.kind == RowKind::Submenu {
            if menu.f4.layer().query.is_some() { menu.f4.track_mut().layers.pop(); menu.f4.editing = false; }
            menu.f4.track_mut().current_mut().cursor = Cursor::default();
        }
        feedback(menu, accepted);
    }
    true
}

// 原目录的选择变化驱动其自身预览；使用原页面版本和行身份，不执行确认动作。
pub(super) fn move_selection(id: &str) {
    if let Some((endpoint, page, identity)) = resolve(id)
        && endpoint.ui().is_some_and(|ui| ui.matches(&page) && (ui.own_screen || ui.total_rows > page.rows.len()))
    {
        let _ = endpoint.move_row(identity.epoch, identity.revision, identity.page, identity.row);
    }
}

pub(super) fn move_window(menu: &Menu, old: usize, down: bool) -> bool {
    let Some(endpoint) = source(&menu.f4) else { return false; };
    let Some(page) = endpoint.snapshot() else { return false; };
    let Some(ui) = endpoint.ui().filter(|ui| ui.matches(&page)) else { return false; };
    if endpoint == Endpoint::Appearance && body_menu_page(&page) { return false; }
    let visible = page.rows.iter().filter(|row| !hidden_row(endpoint, &page, row)).count();
    let crosses = if down { old + 1 == visible && ui.window_start + page.rows.len() < ui.total_rows }
        else { old == 0 && ui.window_start > 0 };
    if crosses {
        let _ = endpoint.navigate(page.epoch, page.revision, page.page_id, if down { NativeNav::Down } else { NativeNav::Up });
    }
    crosses
}

pub(super) fn text_frame(menu: &Menu) -> Option<AppearanceNameFrame> {
    if let Some(draft) = menu.f4.native_mods.wardrobe_name.as_ref() {
        if source(&menu.f4) != Some(Endpoint::Appearance) { return None; }
        return Some(AppearanceNameFrame {
            native_limit: Some(40),
            title: match draft.page { 9 => menu.tr("重命名预设","Rename preset"), 11 => menu.tr("更新外观预设","Update preset"), _ => menu.tr("保存当前外观","Save appearance") }.into(),
            description: menu.tr("名称将与精确外观记录一同保存。", "The name is saved with the exact appearance.").into(),
            draft: draft.draft.clone(),
            message: if draft.phase != NamePhase::Editing { status(menu,Endpoint::Appearance) } else { String::new() },
        });
    }
    let draft = menu.f4.native_mods.text.as_ref()?;
    if source(&menu.f4) != Some(draft.endpoint) { return None; }
    let prompt = draft.ui.prompt.as_ref()?;
    Some(AppearanceNameFrame {
        native_limit: Some(prompt.max_chars),
        title: localized(draft.endpoint, &prompt.title, menu.prefs.english),
        description: menu.tr("输入内容，确认后交还原组件。", "Enter the requested text and confirm.").into(),
        draft: draft.draft.clone(),
        message: if draft.submitted || draft.endpoint.busy() { status(menu, draft.endpoint) } else { String::new() },
    })
}

pub(super) fn text_editing(state: &mut State, chord: Option<Chord>, cmd: Option<Command>, hit: Option<Target>) -> bool {
    let menu = &mut state.v3;
    if let Some(mut draft) = menu.f4.native_mods.wardrobe_name.take() {
        if source(&menu.f4) != Some(Endpoint::Appearance) { return false; }
        let endpoint = Endpoint::Appearance;
        if draft.phase == NamePhase::Editing && !endpoint.busy() {
            if let Some(page) = endpoint.snapshot().filter(|p|p.epoch == draft.epoch && p.page_id == draft.page) {
                if hit == Some(Target::WardrobeBody) {
                    if let Some(row) = page.rows.iter().find(|r|r.action_id.as_deref()==Some("preset_body") && matches!(r.kind,RowKind::Toggle(_))) { let _=endpoint.activate(page.epoch,page.revision,page.page_id,row.id); }
                } else if hit == Some(Target::NpcRenameCancel) || cmd == Some(Command::Back) {
                    if endpoint.back(page.epoch,page.revision,page.page_id) { draft.phase=NamePhase::Closing; }
                } else if hit == Some(Target::NpcRenameSave) || cmd == Some(Command::Confirm) && chord.is_none_or(|key| !(0x60..=0x69).contains(&key.key)) {
                    if !draft.draft.trim().is_empty() {
                        if page.search.as_deref()==Some(draft.draft.as_str()) { draft.phase=NamePhase::Search; }
                        else if endpoint.search(page.epoch,page.revision,page.page_id,&draft.draft) { draft.phase=NamePhase::Search; }
                    }
                } else if let Some(key) = chord { edit_name_with_limit(&mut draft.draft,key,40); }
            }
        }
        menu.f4.native_mods.wardrobe_name=Some(draft);
        menu.revise();
        return true;
    }
    let Some(mut draft) = menu.f4.native_mods.text.take() else { return false; };
    if source(&menu.f4) != Some(draft.endpoint) { return false; }
    let navigation = chord.is_none_or(|key| !(0x60..=0x69).contains(&key.key));
    if !draft.submitted && !draft.endpoint.busy() {
        if hit == Some(Target::NpcRenameCancel) || cmd == Some(Command::Back) && navigation {
            draft.submitted = draft.endpoint.text_cancel(&draft.ui);
        } else if hit == Some(Target::NpcRenameSave) || cmd == Some(Command::Confirm) && navigation {
            draft.submitted = draft.endpoint.text(&draft.ui, &draft.draft);
        } else if let Some(key) = chord {
            let limit = draft.ui.prompt.as_ref().map_or(40, |prompt| prompt.max_chars);
            edit_name_with_limit(&mut draft.draft, key, limit);
        }
    }
    menu.f4.native_mods.text = Some(draft);
    menu.revise();
    true
}

pub(super) fn native_appearance_in_use(menu: &Menu) -> bool {
    if !unified_wardrobe() && std::env::var("MANDYMENU_NATIVE_APPEARANCE").as_deref() != Ok("1") { return false; }
    let runtime = &menu.f4.native_mods;
    runtime.appearance_active || runtime.close_appearance || runtime.native_closing || Endpoint::Appearance.busy() ||
        Endpoint::Appearance.snapshot().is_some_and(|page| page.station != "Appearance (closed)")
}

pub(super) fn wardrobe_control(menu: &mut Menu, hit: Option<Target>, command: Option<Command>) -> bool {
    if !unified_wardrobe() || source(&menu.f4) != Some(Endpoint::Appearance) { return false; }
    let endpoint = Endpoint::Appearance;
    let Some(page) = endpoint.snapshot() else { return false; };
    if hit == Some(Target::WardrobeBind) {
        if let Some(id) = page.rows.iter().find(|r| r.action_id.as_deref() == Some("preset_id")).and_then(|r|r.detail.parse::<u64>().ok()).filter(|id|*id != 0) {
            let key = format!("appearance.apply.{id:016X}");
            let index = menu.bindings.register(&key);
            edit_binding(menu,index);
        }
        return true;
    }
    let active_tab = WARDROBE_TABS.iter().position(|id| page.rows.iter().any(|r| r.action_id.as_deref() == Some(id) && r.kind == RowKind::Toggle(true)))
        .unwrap_or_else(|| match page.path.first().map(String::as_str).unwrap_or(&page.title) { "Hair" => 1, "Makeup" => 2, "Presets" => 3, _ => 0 });
    let quick = match (hit, command) {
        (Some(Target::WardrobeTab(i)), _) => WARDROBE_TABS.get(i).copied(),
        (_, Some(Command::Prev)) => Some(WARDROBE_TABS[(active_tab + 3) % 4]),
        (_, Some(Command::Next)) => Some(WARDROBE_TABS[(active_tab + 1) % 4]),
        (_, Some(Command::Left)) if page.page_id == 5 => Some("variant_prev"),
        (_, Some(Command::Right)) if page.page_id == 5 => Some("variant_next"),
        (Some(Target::WardrobeKeep), _) => Some("preview_keep"),
        (Some(Target::WardrobeCancel), _) => Some("preview_cancel"),
        _ => None,
    };
    if let Some(id) = quick {
        let accepted = (cfg!(test) || menu.f4.native_mods.appearance_epoch == Some(page.epoch)) && endpoint.quick(id);
        if accepted && WARDROBE_TABS.contains(&id) {
            menu.f4.track_mut().current_mut().cursor = Cursor::default();
        }
        feedback(menu, accepted);
        return true;
    }
    if let Some(Target::WardrobeFilter(i)) = hit {
        let accepted = WARDROBE_FILTERS.get(i).and_then(|id| page.rows.iter().find(|r| r.action_id.as_deref() == Some(id)))
            .is_some_and(|r| endpoint.activate(page.epoch, page.revision, page.page_id, r.id));
        if accepted { menu.f4.track_mut().current_mut().cursor = Cursor::default(); }
        feedback(menu, accepted);
        return true;
    }
    if let Some(Target::WardrobeCategory(i))=hit {
        let accepted=page.rows.iter().filter(|row|row.action_id.as_deref()==Some("catalog_group")).nth(i).is_some_and(|row|endpoint.activate(page.epoch,page.revision,page.page_id,row.id));
        if accepted { menu.f4.track_mut().current_mut().cursor=Cursor::default(); }
        feedback(menu,accepted); return true;
    }
    if hit==Some(Target::WardrobeSave) {
        let accepted=page.rows.iter().find(|row|row.action_id.as_deref()==Some("preset_save") && row.kind==RowKind::Submenu).is_some_and(|row|endpoint.activate(page.epoch,page.revision,page.page_id,row.id));
        feedback(menu,accepted); return true;
    }
    false
}

fn camera_tick(runtime: &mut Runtime, now: Instant, active: bool) {
    let delta = crate::overlay::wardrobe_camera_delta();
    let preset = crate::overlay::wardrobe_camera_preset();
    if !active { runtime.camera_keys=0; return; }
    let keys = [0x2d,0x2e,0x63,0x69,0x6b,0x6d].iter().enumerate().fold(0u8, |mask,(i,&key)| mask | (u8::from(key_down(key)) << i));
    let pressed = keys & !std::mem::replace(&mut runtime.camera_keys, keys);
    let step = |positive: u8, negative: u8| i32::from(pressed & (1<<positive) != 0) - i32::from(pressed & (1<<negative) != 0);
    if let Some(p) = preset {
        match p {
            crate::overlay::CameraPreset::Yaw(yaw) => runtime.camera_values[0] = yaw,
            crate::overlay::CameraPreset::Framing(h, z) => {
                runtime.camera_values[1] = h;
                runtime.camera_values[2] = z;
            }
            crate::overlay::CameraPreset::Reset => runtime.camera_values = [0, 0, 0],
        }
    } else {
        runtime.camera_values[0] = runtime.camera_values[0].saturating_add(delta[0].saturating_mul(45) + step(1,0)*1200).clamp(-3_600_000,3_600_000);
        runtime.camera_values[1] = runtime.camera_values[1].saturating_add(-delta[1].saturating_mul(5) + step(3,2)*220).clamp(-100_000,100_000);
        runtime.camera_values[2] = runtime.camera_values[2].saturating_add(-delta[2].saturating_mul(3) + step(5,4)*350).clamp(-100_000,100_000);
    }
    if runtime.camera_values == runtime.camera_sent || (preset.is_none() && runtime.next_camera_send.is_some_and(|at| now < at)) { return; }
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1,|d| d.as_micros().min(u128::from(u64::MAX)) as u64);
    runtime.camera_seq = runtime.camera_seq.saturating_add(1).max(seed);
    let [yaw,height,zoom] = runtime.camera_values;
    if let Some(epoch) = runtime.appearance_epoch
        && Endpoint::Appearance.appearance_camera(epoch,runtime.camera_seq,yaw,height,zoom)
    { runtime.camera_sent = runtime.camera_values; }
    runtime.next_camera_send = Some(now + Duration::from_millis(35));
}

pub(super) fn camera_input_tick(state: &mut State, now: Instant, focused: bool) {
    if !unified_wardrobe() || !state.v3.f4.native_mods.appearance_active { return; }
    let active=focused && state.open && state.v3.binding.is_none() && !state.v3.f4.editing && state.v3.f4.native_mods.wardrobe_name.is_none() && state.v3.f4.native_mods.text.is_none()
        && state.v3.f4.native_mods.appearance_epoch.is_some() && crate::overlay::capture_active();
    camera_tick(&mut state.v3.f4.native_mods,now,active);
}

pub(super) fn favorite_state(id: &str) -> Option<bool> {
    let (endpoint, page, identity) = resolve(id)?;
    if endpoint != Endpoint::Appearance { return None; }
    if unified_wardrobe() {
        let auxiliary=wardrobe_favorite(&page,identity.row)?;
        return match auxiliary.kind { RowKind::Toggle(on)=>Some(on), _=>None };
    }
    endpoint.ui().filter(|ui| ui.matches(&page))?.favorite(identity.row)
}

fn wardrobe_favorite(page: &PageSnapshot, row: u32) -> Option<&super::super::unified_lfr_client::Row> {
    let source=page.rows.get(row as usize)?;
    let expected=match source.action_id.as_deref()? { "catalog_part"=>"catalog_favorite", "preset_entry"=>"preset_entry_favorite", _=>return None };
    page.rows.get(row as usize+1).filter(|r|r.action_id.as_deref()==Some(expected))
}

pub(super) fn favorite(menu: &mut Menu, id: &str) -> bool {
    let Some((endpoint, page, identity)) = resolve(id) else { return false; };
    if endpoint != Endpoint::Appearance || favorite_state(id).is_none() { return false; }
    if !cfg!(test) && menu.f4.native_mods.appearance_epoch != Some(page.epoch) { return true; }
    let accepted=if unified_wardrobe() { wardrobe_favorite(&page,identity.row).is_some_and(|row|endpoint.activate(identity.epoch,identity.revision,identity.page,row.id)) } else { endpoint.favorite(identity.epoch, identity.revision, identity.page, identity.row) };
    feedback(menu, accepted);
    true
}

pub(super) fn back(menu: &mut Menu) -> bool {
    let Some(endpoint) = source(&menu.f4) else { return false; };
    if menu.f4.layer().query.is_some() { return false; }
    let Some(page) = endpoint.snapshot() else { return false; };
    if page.path.is_empty() || endpoint == Endpoint::Appearance && unified_wardrobe() && page.path.len() == 1 {
        if endpoint == Endpoint::Appearance { menu.f4.native_mods.close_appearance = true; }
        return false;
    }
    let accepted = endpoint.back(page.epoch, page.revision, page.page_id);
    if accepted { menu.f4.track_mut().current_mut().cursor = Cursor::default(); }
    feedback(menu, accepted);
    true
}

pub(super) fn tick(state: &mut State, now: Instant) {
    let selected = if state.open && normal(state) && (!unified_wardrobe() || state.v3.focused) { source(&state.v3.f4) } else { None };
    let query = state.v3.f4.layer().query.clone().unwrap_or_default();
    let menu = &mut state.v3;
    let runtime = &mut menu.f4.native_mods;
    let idle = selected.is_none() && !runtime.appearance_active && !runtime.close_appearance
        && !runtime.native_closing && runtime.text.is_none() && !runtime.observations.iter().any(|o| o.busy);
    if idle && runtime.next_idle_poll.is_some_and(|at| now < at) { return; }
    runtime.next_idle_poll = if idle { Some(now + Duration::from_millis(500)) } else { None };
    let mut changed = false;
    let mut native_selection = None;
    for (idx, endpoint) in Endpoint::ALL.into_iter().enumerate() {
        if endpoint == Endpoint::Appearance && !appearance_enabled() { continue; }
        if endpoint == Endpoint::Crime && Endpoint::crime_disabled() { continue; }
        let next = Observation::read(endpoint);
        if runtime.observations[idx] != next {
            if selected == Some(endpoint) && query.is_empty()
                && let Some(page) = &next.page
                && runtime.observations[idx].page.as_ref().is_none_or(|old|
                    old.page_id != page.page_id || old.epoch != page.epoch ||
                    endpoint.ui().is_some_and(|ui| ui.matches(page) && old.selected != page.selected))
            { native_selection = Some(page.rows.iter().filter(|row| !hidden_row(endpoint, page, row)).take_while(|row| (row.id as usize) < page.selected).count()); }
            runtime.observations[idx] = next;
            changed = true;
        }
    }
    if let Some(endpoint) = selected
        && (endpoint != Endpoint::Appearance || runtime.appearance_epoch.is_some())
        && !endpoint.busy()
        && let Some(page) = endpoint.snapshot()
        && !(unified_wardrobe() && endpoint == Endpoint::Appearance && matches!(page.page_id,8|9|11))
        && page.search.as_ref().is_some_and(|current| current != &query)
    {
        let bounded: String = query.chars().take(40).collect();
        let _ = endpoint.search(page.epoch, page.revision, page.page_id, &bounded);
    }
    let active = selected == Some(Endpoint::Appearance);
    if runtime.appearance_active != active {
        runtime.appearance_epoch = None;
        runtime.appearance_open_request = None;
        runtime.next_pulse = None;
        runtime.camera_values = [0;3];
        runtime.camera_sent = [0;3];
        runtime.next_camera_send = None;
        changed = true;
    }
    if runtime.appearance_active && !active {
        runtime.close_appearance = true;
        runtime.native_closing = true;
        changed = true;
    }
    if runtime.native_closing && !active && !Endpoint::Appearance.busy()
        && Endpoint::Appearance.snapshot().is_some_and(|page| page.station == "Appearance (closed)") {
        runtime.native_closing = false;
        runtime.close_appearance = false;
        changed = true;
    }
    if runtime.close_appearance && !active && !Endpoint::Appearance.busy() {
        if Endpoint::Appearance.quick("close") { runtime.close_appearance = false; }
    }
    if active {
        let observed = Observation::read(Endpoint::Appearance);
        changed |= runtime.sync_appearance_session(&observed);
        if let Some(page) = observed.page {
            if runtime.appearance_epoch.is_none() && runtime.appearance_open_request.is_none() && !observed.busy && !appearance::preview_active() && !matches!(appearance::status(), appearance::Status::Busy | appearance::Status::Pending) && page.station != "Appearance (restoring)" {
                if Endpoint::Appearance.reset() {
                    runtime.close_appearance = false;
                    runtime.native_closing = false;
                    runtime.appearance_open_request = Endpoint::Appearance.last_result().map(|r| r.id);
                }
            }
            if runtime.appearance_epoch == Some(page.epoch) && runtime.next_pulse.is_none_or(|at| now >= at) {
                if Endpoint::Appearance.appearance_lease(page.epoch) { runtime.next_pulse = Some(now + Duration::from_secs(1)); }
            }
        }
    }
    runtime.appearance_active = active;
    if unified_wardrobe() {
        let appearance_page = active.then(||Endpoint::Appearance.snapshot()).flatten();
        if let Some(page)=appearance_page.as_ref().filter(|p| matches!(p.page_id,8|9|11) && p.station=="Appearance") {
            let draft=runtime.wardrobe_name.get_or_insert_with(||WardrobeNameDraft { page:page.page_id,epoch:page.epoch,draft:page.search.clone().unwrap_or_default(),phase:NamePhase::Editing });
            if draft.epoch != page.epoch || draft.page != page.page_id { *draft=WardrobeNameDraft {page:page.page_id,epoch:page.epoch,draft:page.search.clone().unwrap_or_default(),phase:NamePhase::Editing}; changed=true; }
            if !Endpoint::Appearance.busy() && draft.phase==NamePhase::Search {
                if page.search.as_deref()==Some(draft.draft.as_str()) {
                    if let Some(row)=page.rows.iter().find(|r|r.action_id.as_deref()==Some("name_confirm") && r.kind==RowKind::Action) {
                        if Endpoint::Appearance.activate(page.epoch,page.revision,page.page_id,row.id) { draft.phase=NamePhase::Confirm; changed=true; }
                    } else { draft.phase=NamePhase::Editing; changed=true; }
                } else if Endpoint::Appearance.last_result().is_some_and(|r|r.code!=ResultCode::Accepted) { draft.phase=NamePhase::Editing; changed=true; }
            } else if !Endpoint::Appearance.busy() && matches!(draft.phase,NamePhase::Confirm|NamePhase::Closing) && Endpoint::Appearance.last_result().is_some_and(|r| !matches!(r.code,ResultCode::Accepted|ResultCode::Pending)) { draft.phase=NamePhase::Editing; changed=true; }
        } else if (!active || appearance_page.is_some()) && runtime.wardrobe_name.take().is_some() { changed=true; }
    }
    let current_ui = selected.and_then(|endpoint| {
        let ui = endpoint.ui()?;
        let page = endpoint.snapshot()?;
        ui.matches(&page).then_some((endpoint, ui))
    });
    match current_ui {
        Some((endpoint, ui)) if ui.prompt.is_some() => {
            let prompt = ui.prompt.as_ref().unwrap();
            let previous = runtime.text.as_mut().filter(|draft|
                draft.endpoint == endpoint && draft.ui.epoch == ui.epoch
                    && draft.ui.prompt.as_ref().is_some_and(|old| old.id == prompt.id));
            if let Some(draft) = previous {
                // 回执失败可重新输入；成功后等待原组件关闭当前提示。
                if draft.submitted && !endpoint.busy()
                    && endpoint.last_result().is_some_and(|result| result.code != ResultCode::Accepted && result.code != ResultCode::Pending) {
                    draft.submitted = false;
                    changed = true;
                }
                if draft.ui.revision != ui.revision || draft.ui.page_id != ui.page_id { changed = true; }
                draft.ui = ui;
            } else {
                runtime.text = Some(NativeTextDraft { endpoint, draft: prompt.initial.clone(), ui, submitted: false });
                changed = true;
            }
        }
        None if runtime.text.as_ref().is_some_and(|draft| {
            // 页面与扩展元数据分开发布，短暂的版本错位不得清空正在编辑的名称。
            selected == Some(draft.endpoint)
                && draft.endpoint.snapshot().is_some_and(|page| page.epoch == draft.ui.epoch)
        }) => {}
        _ => {
            if runtime.text.take().is_some() { changed = true; }
        }
    }
    if let Some(index) = native_selection { menu.f4.track_mut().current_mut().cursor = Cursor { index, ..Default::default() }; }
    if changed { menu.revise(); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wardrobe_back_at_each_tab_leaves_editor_and_child_returns_to_tab() {
        use super::super::super::unified_lfr_client::{test_page, test_requests, with_test_pages};
        use super::super::super::v34_layout_tests::ui_state;
        with_test_wardrobe(|| with_test_pages(|| {
            let mut state = ui_state(0);
            state.v3.f4.area = CHARACTER;
            state.v3.f4.track_mut().layers.push(Layer { folder: "appearance_editor".into(), ..Default::default() });
            for (id, title) in ["Clothing", "Hair", "Makeup", "Presets"].into_iter().enumerate() {
                let page = PageSnapshot { epoch: 5, revision: 4, page_id: id as u32, title: title.into(),
                    path: vec![title.into()], search: Some(String::new()), rows: Vec::new(), selected: 0,
                    on_duty: false, station: "Appearance".into(), docket_cases: 0, backup_count: 0 };
                test_page(Endpoint::Appearance, page.clone());
                assert!(!back(&mut state.v3), "root tab {title} must leave editor");
                assert!(state.v3.f4.native_mods.close_appearance);
                assert_eq!(test_requests().len(), id);
                state.v3.f4.native_mods.close_appearance = false;
                test_page(Endpoint::Appearance, PageSnapshot { page_id: 4, title: "Group".into(),
                    path: vec![title.into(), "Group".into()], ..page });
                assert!(back(&mut state.v3));
                assert!(!state.v3.f4.native_mods.close_appearance);
                assert_eq!(test_requests().last(), Some(&(Endpoint::Appearance, "back 4 4".into())));
            }
        }));
    }

    #[test]
    fn wardrobe_session_preserves_open_request_and_camera_during_read_gap() {
        let now = Instant::now();
        let mut runtime = Runtime {
            appearance_open_request: Some(23),
            ..Default::default()
        };
        let open = Arc::new(PageSnapshot { epoch: 5, revision: 4, page_id: 0, title: "Clothing".into(),
            path: vec!["Clothing".into()], search: Some(String::new()), rows: Vec::new(), selected: 0,
            on_duty: false, station: "Appearance".into(), docket_cases: 0, backup_count: 0 });
        let closed = Arc::new(PageSnapshot { station: "Appearance (closed)".into(), path: Vec::new(),
            search: None, revision: 3, ..open.as_ref().clone() });
        assert!(!runtime.sync_appearance_session(&Observation { busy: true, page: Some(closed), receipt: None }));
        assert!(!runtime.sync_appearance_session(&Observation { busy: true, ..Default::default() }));
        assert_eq!(runtime.appearance_open_request, Some(23));
        let accepted = Receipt { id: 23, revision: 4, code: ResultCode::Accepted };
        assert!(runtime.sync_appearance_session(&Observation { page: Some(open.clone()), receipt: Some(accepted), busy: false }));
        assert_eq!(runtime.appearance_epoch, Some(5));
        assert!(runtime.appearance_open_request.is_none());
        runtime.camera_values = [20, 30, 40];
        runtime.camera_sent = runtime.camera_values;
        runtime.next_pulse = Some(now);
        assert!(!runtime.sync_appearance_session(&Observation::default()));
        assert_eq!(runtime.appearance_epoch, Some(5));
        assert_eq!(runtime.camera_values, [20, 30, 40]);
        assert_eq!(runtime.next_pulse, Some(now));
        assert!(!runtime.sync_appearance_session(&Observation { page: Some(open.clone()), ..Default::default() }));
        let next = Arc::new(PageSnapshot { epoch: 6, ..open.as_ref().clone() });
        assert!(runtime.sync_appearance_session(&Observation { page: Some(next.clone()), ..Default::default() }));
        assert_eq!(runtime.appearance_epoch, None);
        assert_eq!(runtime.camera_values, [0; 3]);
        assert_eq!(runtime.next_pulse, None);
        runtime.appearance_open_request = Some(24);
        assert!(runtime.sync_appearance_session(&Observation { page: Some(next), receipt: Some(Receipt {
            id: 24, code: ResultCode::Unconfirmed, revision: 0
        }), busy: false }));
        assert_eq!(runtime.appearance_open_request, None);
        assert_eq!(runtime.appearance_epoch, None);
    }

    #[test]
    fn stable_shortcuts_and_page_ids_do_not_cross_components() {
        let id = "lfr.row.0000000000000001.0000000000000002.00000003.00000004";
        assert!(endpoint_identity(id).is_none());
        assert_eq!(endpoint_identity(&id.replacen("lfr", "crime", 1)).unwrap().0, Endpoint::Crime);
        assert_eq!(endpoint_identity(&id.replacen("lfr", "appearance_native", 1)).unwrap().0, Endpoint::Appearance);
        assert!(retired_career_id("lfr.quick.toggle_duty"));
        assert!(!retired_career_id("crime.quick.toggle_duty"));
        assert!(retired_career_id("lfr.quick.duty"));
    }
}
