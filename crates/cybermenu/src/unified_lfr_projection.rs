//! LFR 页面数据的本地化与身份校验，独立于实际菜单绘制。
use super::unified_lfr_client as lfr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Identity {
    pub epoch: u64,
    pub revision: u64,
    pub page: u32,
    pub row: u32,
}

impl Identity {
    pub fn of(page: &lfr::PageSnapshot, row: &lfr::Row) -> Self {
        Self { epoch: page.epoch, revision: page.revision, page: page.page_id, row: row.id }
    }

    pub fn id(self) -> String {
        format!("lfr.row.{:016X}.{:016X}.{:08X}.{:08X}", self.epoch, self.revision, self.page, self.row)
    }

    pub fn parse(id: &str) -> Option<Self> {
        let mut fields = id.strip_prefix("lfr.row.")?.split('.');
        let epoch = fields.next()?;
        let revision = fields.next()?;
        let page = fields.next()?;
        let row = fields.next()?;
        if epoch.len() != 16 || revision.len() != 16 || page.len() != 8 || row.len() != 8 || fields.next().is_some() {
            return None;
        }
        Some(Self {
            epoch: u64::from_str_radix(epoch, 16).ok()?,
            revision: u64::from_str_radix(revision, 16).ok()?,
            page: u32::from_str_radix(page, 16).ok()?,
            row: u32::from_str_radix(row, 16).ok()?,
        })
    }

    pub fn resolve(self, page: &lfr::PageSnapshot) -> Option<&lfr::Row> {
        if self.epoch != page.epoch || self.revision != page.revision || self.page != page.page_id {
            return None;
        }
        page.rows.iter().find(|row| row.id == self.row)
    }
}

pub(super) const QUICK_IDS: &[&str] = &[
    "toggle_duty", "traffic_stop", "detain_ped", "request_callout", "toggle_bodycam", "call_911", "call_911_waypoint", "backup_patrol", "backup_swat", "siren_stage_up", "siren_stage_down", "siren_tone_cycle", "siren_airhorn", "siren_windup",
];

pub(super) fn quick_label(id: &str, english: bool) -> Option<String> {
    let (zh, en) = match id {
        "toggle_duty" => ("LFR · 切换值勤", "LFR · Toggle duty"),
        "traffic_stop" => ("LFR · 拦停车辆", "LFR · Traffic stop"),
        "detain_ped" => ("LFR · 拘留附近人员", "LFR · Detain person"),
        "request_callout" => ("LFR · 随机警情", "LFR · Request callout"),
        "toggle_bodycam" => ("LFR · 执法记录仪", "LFR · Bodycam"),
        "call_911" => ("LFR · 呼叫911", "LFR · Call 911"),
        "call_911_waypoint" => ("LFR · 地图标记呼叫911", "LFR · Call 911 at waypoint"),
        "backup_patrol" => ("LFR · 巡逻车组", "LFR · Patrol backup"),
        "backup_swat" => ("LFR · 特警车组", "LFR · SWAT backup"),
        "siren_stage_up" => ("LFR · 提高警灯档位", "LFR · Increase light stage"),
        "siren_stage_down" => ("LFR · 降低警灯档位", "LFR · Decrease light stage"),
        "siren_tone_cycle" => ("LFR · 循环警笛音调", "LFR · Cycle siren tone"),
        "siren_airhorn" => ("LFR · 气笛", "LFR · Airhorn"),
        "siren_windup" => ("LFR · 警笛预警", "LFR · Siren wind-up"),
        _ => return None,
    };
    Some(if english { en } else { zh }.into())
}

pub(super) fn text(value: &str, english: bool) -> String {
    if english { return value.into(); }
    let label = match value {
        "Leonida First Response" => "LFR 原版职业",
        "On Duty (10-8 / 10-7)" => "开始 / 结束值勤（10-8 / 10-7）",
        "Lighting & Siren Control" => "警灯与警笛",
        "Slide-Switch Status" => "警灯警笛档位（循环）",
        "Stage 0 — Lights & Siren Off" => "0 档 · 全部关闭",
        "Stage 1 — Lights Only (Silent Approach)" => "1 档 · 静默警灯",
        "Stage 2 — Lights + Primary Siren (Wail)" => "2 档 · 警灯与 Wail 警笛",
        "Stage 3 — Full Code-3 Pattern + Yield Clearing" => "3 档 · Code 3 强化警灯警笛",
        "Cycle Siren Tone (Wail / Yelp / Priority)" => "循环警笛音调",
        "Airhorn Tap (Horn-Over-Siren)" => "气笛短鸣",
        "Manual Siren Wind-Up Chirp" => "手动警笛预警",
        "Slide-Switch Status HUD Indicator" => "档位状态 HUD",
        "Stage 3 Traffic Pull-Over Clearing Boost" => "3 档交通避让强化",
        "Emergency Vehicles" => "应急载具",
        "Dispatch 10-29: Wanted Felony Subject" => "10-29 通缉重犯",
        "Police Officer (Male 1)" => "男警员 1",
        "Police Officer (Male 2)" => "男警员 2",
        "Police Officer (Female)" => "女警员",
        "Detective / Plainclothes (Male 1)" => "男便衣 1",
        "Detective / Plainclothes (Male 2)" => "男便衣 2",
        "Parole Officer" => "假释监督官",
        "Armored SWAT Officer" => "装甲特警",
        "Tactical Response Unit" => "战术响应警员",
        "Elite Tactical Officer" => "精锐战术警员",
        "Tactical Combat Officer" => "战术作战警员",
        "Park Ranger (Male)" => "男性公园巡警",
        "Park Ranger (Female)" => "女性公园巡警",
        "Corrections Officer (Male)" => "男性狱警",
        "Corrections Officer (Female)" => "女性狱警",
        "Coast Guard Officer (Male)" => "男性海岸警卫队员",
        "Coast Guard Officer (Female)" => "女性海岸警卫队员",
        "Security Officer (Male)" => "男性安保员",
        "Security Officer (Female)" => "女性安保员",
        "EMT / Paramedic (Male)" => "男性急救员",
        "EMT / Paramedic (Female)" => "女性急救员",
        "Lighting / Siren Unavailable" => "警灯与警笛暂不可用",
        "Bodycam" => "执法记录仪",
        "Patrol Station, Career & Docket" => "警局、职业与案卷",
        "Emergency Vehicles & Equipment" => "应急载具与装备",
        "Traffic Stops" => "交通拦查",
        "Detain, Transport & Booking" => "拘留、押送与登记",
        "10-Code Radio Dispatch" => "10 代码警情",
        "AI Police Backup" => "AI 警援",
        "Call 911" => "呼叫 911",
        "Features" => "功能设置",
        "Bodycam Mode" => "记录仪模式",
        "Camera" => "摄像机视角",
        "Camera-Feed Look" => "摄像机滤镜",
        "Only While On Duty" => "仅值勤时启用",
        "Officer / Unit ID" => "警员 / 单位编号",
        "Select Patrol Station / Agency" => "选择所属警局",
        "Report to Active Precinct (Travel / GPS)" => "前往所属警局 / 导航",
        "Stop Decisions & Bookings" => "执法与登记统计",
        "Court Record" => "法院记录",
        "View Simulated Court Docket" | "Court Docket" => "模拟法院案卷",
        "Simulated Court Docket Empty" => "暂无模拟案卷",
        "Spawn Emergency Vehicles" => "生成应急载具",
        "Restock Officer Loadout + Armor" => "补给警用装备与护甲",
        "Auto-Equip Officer Model On Duty" => "值勤自动换制服",
        "Law Enforcement Models" => "执法角色模型",
        "Restore Original Model" => "恢复原角色模型",
        "Initiate Traffic Stop (Nearest Vehicle)" => "拦停最近车辆",
        "Run 10-28 / 10-29 ID & Warrant Check" => "查询 10-28 / 10-29 身份及通缉",
        "Issue Warning & Release (Scored)" => "警告并释放",
        "Issue Citation & Release (Scored)" => "开具罚单并释放",
        "Order Out & Detain Driver (10-15, Scored)" => "命令下车并拘留",
        "Detain Nearest Ped (10 m)" => "拘留最近人员（10 米）",
        "Escort / Load Into Cruiser" => "押送 / 登乘巡逻车",
        "Set GPS to Nearest Precinct Booking" => "导航至最近警局登记点",
        "Call Prisoner Transport Unit" => "呼叫押送车组",
        "Complete Precinct Booking (10-15)" => "完成警局登记",
        "Release Detained Suspect" => "释放嫌疑人",
        "Auto-Dispatch (every ~90s)" => "自动派案（约 90 秒）",
        "Request Random 10-Code Callout" => "请求随机 10 代码警情",
        "Dispatch 10-31: Crime in Progress / Assault" => "10-31 暴力袭击",
        "Dispatch 10-50: Collision / Felony Hit-and-Run" => "10-50 肇事逃逸",
        "Dispatch 10-80: High-Speed Vehicle Pursuit" => "10-80 载具追捕",
        "Dispatch 10-99: Officer Needs Assistance" => "10-99 警员求援",
        "Accept / Respond (Set GPS Waypoint)" => "接案 / 设置地图导航",
        "Respond Code 3 (Teleport to Scene)" => "Code 3 赶赴现场（传送）",
        "Code 4 (Complete / Clear Callout)" => "Code 4 完成 / 清除警情",
        "Call Local Patrol Unit (2 Officers)" => "呼叫普通巡逻车组（2 人）",
        "Call Tactical / SWAT Unit (2 Officers)" => "呼叫特警车组（2 人）",
        "Order Backup to Engage Callout" => "命令警援接战",
        "Dismiss All Backup" => "遣散全部警援",
        "Dial 911 (My Location)" => "呼叫 911 至当前位置",
        "Dial 911 (Map Waypoint)" => "呼叫 911 至地图标记",
        "Dismiss Active Dispatch" => "取消当前派遣",
        "Units Per Call" => "派遣规模",
        "Call Cooldown" => "呼叫冷却",
        "Law Enforcement" => "执法职业系统",
        "No matching emergency vehicles found" => "暂无匹配应急载具",
        "Off" => "关闭", "On" => "开启", "Ready" => "已就绪", "None" => "暂无", "Idle" => "待命",
        "ACTIVE" | "Active" => "进行中", "Standby" => "待命", "Unavailable" => "暂不可用",
        "TRANSPORT EN ROUTE" | "EN ROUTE" => "押送车组在途", "10-15 IN CUSTODY" | "10-15 active" => "10-15 拘留中",
        "PENDING" => "待审", "No stop" => "暂无拦查", "0 cases" => "0 案件",
        "Original" => "原角色", "Swapped" => "已换模",
        _ => return value.replace("10-8 ON DUTY", "10-8 值勤中").replace("10-7 OFF DUTY", "10-7 未值勤")
            .replace("Officer Rank: ", "警衔：").replace("Case #", "案件 #").replace(" pending", " 待审").replace(" total", " 共计").replace(" booked", " 已登记").replace(" active", " 在场").replace(" (en route)", " （在途）").replace(" case(s)", " 案件").replace(" resolved", " 已完成"),
    };
    label.into()
}

pub(super) fn description(row: &lfr::Row, english: bool) -> String {
    if english { return row.description.clone(); }
    let hint = match row.label.as_str() {
        "On Duty (10-8 / 10-7)" => "切换 LFR 自己的警察职业状态，值勤与离岗由原版后端处理。",
        "Traffic Stops" => "拦停车辆、核实驾驶员记录、警告、开具罚单或拘留。",
        "Detain, Transport & Booking" => "拘留嫌疑人、驾车押送或申请押送车组，确认到警局后登记。",
        "10-Code Radio Dispatch" => "随机派案、选择警情、接案导航、赶赴现场及结案。",
        "Patrol Station, Career & Docket" => "选择警局，查看职业声誉和模拟法院案卷。",
        "AI Police Backup" => "请求原版 LFR 警援车组并管理已到场警员。",
        "Initiate Traffic Stop (Nearest Vehicle)" => "选择并拦停 25 米内载员环境车辆，核实实际停车状态。",
        "Run 10-28 / 10-29 ID & Warrant Check" => "查询当前已拦停司机的模拟证件、车牌及通缉记录。",
        "Order Out & Detain Driver (10-15, Scored)" => "命令拦停司机下车并拘留，实际状态确认后登记。",
        "Complete Precinct Booking (10-15)" => "实际嫌疑人到达警局且接近现场时登记模拟案卷。",
        "Request Random 10-Code Callout" => "生成原版随机职业警情；已有案件时避免重复派遣。",
        "Call Prisoner Transport Unit" => "申请独立押送车组，确认嫌疑人实际登车后移交。",
        "View Simulated Court Docket" => "浏览已登记案件及模拟司法进度。",
        _ => return row.description.clone(),
    };
    hint.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identity_rejects_old_sessions_and_pages() {
        let row = lfr::Row { id: 3, kind: lfr::RowKind::Action, label: "Traffic Stops".into(), detail: String::new(), description: String::new(), action_id: None };
        let mut page = lfr::PageSnapshot { epoch: 10, revision: 4, page_id: 2, title: "LFR".into(), path: vec![], search: None, rows: vec![row], selected: 0, on_duty: false, station: "VCPD".into(), docket_cases: 0, backup_count: 0 };
        let identity = Identity::of(&page, &page.rows[0]);
        assert_eq!(Identity::parse(&identity.id()), Some(identity));
        assert!(identity.resolve(&page).is_some());
        page.epoch += 1;
        assert!(identity.resolve(&page).is_none());
        assert!(Identity::parse("lfr.row.invalid").is_none());
        assert_eq!(text("Traffic Stops", false), "交通拦查");
        assert!(QUICK_IDS.iter().all(|id| lfr::quick_valid(id) && quick_label(id, false).is_some()));
    }
}
