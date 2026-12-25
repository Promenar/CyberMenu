//! PoliceMenu v3.1 分类清单。目录、快捷键及组合行复用现有动作的稳定标识。
use super::*;
use Entry::{Action as A, Existing as E, Scene as C, Setting as S};

type Text = (&'static str, &'static str);

#[derive(Clone)]
pub(super) struct Item {
    pub id: &'static str,
    pub label: String,
    pub entry: Entry,
    pub folder: bool,
    pub area: usize,
    pub group: usize,
    pub alias: String,
}

struct Definition {
    id: &'static str,
    name: Text,
    entry: Entry,
    children: &'static [Definition],
    keywords: &'static str,
}

impl Definition {
    const fn action(id: &'static str, zh: &'static str, en: &'static str, entry: Entry) -> Self {
        Self {
            id,
            name: (zh, en),
            entry,
            children: &[],
            keywords: "",
        }
    }

    // 候选功能在有实际业务接口之前只显示待适配状态。
    const fn pending(id: &'static str, zh: &'static str, en: &'static str) -> Self {
        Self::action(id, zh, en, PLACEHOLDER)
    }

    const fn trainer(id: &'static str) -> Self {
        Self::action(id, "", "", Entry::Trainer(id))
    }

    const fn with_children(mut self, children: &'static [Self]) -> Self {
        self.children = children;
        self
    }

    const fn keywords(mut self, keywords: &'static str) -> Self {
        self.keywords = keywords;
        self
    }

    fn item(&self, area: usize, group: usize, state: &State) -> Item {
        let (zh, en) = match self.entry {
            Entry::Trainer(id) => trainer::entry_name(id).expect("分类表使用已登记的 Trainer 动作"),
            _ => self.name,
        };
        let menu = &state.v3;
        let (area_name, groups) = AREAS[area];
        let (group_name, _) = groups[group];
        let label = menu.tr(zh, en).to_owned();
        let alias = format!(
            "{} {} {} {} {} {} {} {}",
            if menu.prefs.english { zh } else { en },
            area_name.0,
            area_name.1,
            group_name.0,
            group_name.1,
            self.id,
            self.id.replace('_', " "),
            self.keywords,
        );
        Item {
            id: self.id,
            label,
            entry: self.entry,
            folder: self.entry == PLACEHOLDER
                && ((!self.children.is_empty() && self.id != "damage")
                    || matches!(
                        self.id,
                        "ui_audit"
                            | "appearance_native" | "crime_native"
                            | "ui_inventory"
                            | "appearance_presets"
                            | "appearance_editor" | "appearance_body_editor"
                            | "appearance_favorites"
                            | "crew_roster"
                            | "crew_recruit"
                            | "crew_deploy"
                            | "crew_order"
                            | "crew_dismiss"
                            | "crew_invest"
                    )),
            area,
            group,
            alias,
        }
    }
}

const PLACEHOLDER: Entry = E(Choice::Nothing);

use Definition as D;

use swap::Op as P;
const LUCIA_SWAP: &[D] = &[
    D::action(
        "swap_lucia_model",
        "外观模型",
        "Appearance model",
        Entry::Swap(P::Model(0)),
    ),
    D::action(
        "swap_lucia_look",
        "套装款式",
        "Outfit",
        Entry::Swap(P::Look(0)),
    ),
    D::action(
        "swap_lucia_wardrobe",
        "使用游戏衣柜",
        "Use game wardrobe",
        Entry::Swap(P::Wardrobe(0)),
    ),
    D::action(
        "swap_lucia_body",
        "骨架模式",
        "Skeleton",
        Entry::Swap(P::Body(0)),
    ),
    D::action(
        "swap_lucia_moves",
        "格斗动作来源",
        "Combat moves",
        Entry::Swap(P::Moves(0)),
    ),
];
const JASON_SWAP: &[D] = &[
    D::action(
        "swap_jason_model",
        "外观模型",
        "Appearance model",
        Entry::Swap(P::Model(1)),
    ),
    D::action(
        "swap_jason_look",
        "套装款式",
        "Outfit",
        Entry::Swap(P::Look(1)),
    ),
    D::action(
        "swap_jason_wardrobe",
        "使用游戏衣柜",
        "Use game wardrobe",
        Entry::Swap(P::Wardrobe(1)),
    ),
    D::action(
        "swap_jason_body",
        "骨架模式",
        "Skeleton",
        Entry::Swap(P::Body(1)),
    ),
    D::action(
        "swap_jason_moves",
        "格斗动作来源",
        "Combat moves",
        Entry::Swap(P::Moves(1)),
    ),
];
const MANDY_LEGACY: &[D] = &[
    D::action(
        "mandy_mode",
        "Mandy 模式（旧）",
        "Mandy mode (legacy)",
        E(Choice::MandyMode(true)),
    ),
    D::action(
        "play_mandy",
        "接管 Mandy 实体",
        "Control Mandy entity",
        E(Choice::MakeModel("cs_mandy", true)),
    ),
    D::action(
        "mandy_outfits",
        "Mandy 旧版外观",
        "Mandy appearance (legacy)",
        E(Choice::Open(Screen::MandyOutfits)),
    ),
];

const CASH: &[D] = &[
    D::action(
        "cash100",
        "增加现金 $100",
        "Add $100 cash",
        E(Choice::AddCash(CASH_AMOUNTS[0])),
    ),
    D::action(
        "cash1000",
        "增加现金 $1,000",
        "Add $1,000 cash",
        E(Choice::AddCash(CASH_AMOUNTS[1])),
    ),
    D::action(
        "cash10000",
        "增加现金 $10,000",
        "Add $10,000 cash",
        E(Choice::AddCash(CASH_AMOUNTS[2])),
    ),
];

const BANK: &[D] = &[
    D::action(
        "bank1000",
        "活期入账 $1,000",
        "Deposit $1,000",
        A(Action::CreditBuckMe(CHECKING_AMOUNTS[0])),
    ),
    D::action(
        "bank10000",
        "活期入账 $10,000",
        "Deposit $10,000",
        A(Action::CreditBuckMe(CHECKING_AMOUNTS[1])),
    ),
    D::action(
        "bank50000",
        "活期入账 $50,000",
        "Deposit $50,000",
        A(Action::CreditBuckMe(CHECKING_AMOUNTS[2])),
    ),
    D::action(
        "bank100000",
        "活期入账 $100,000",
        "Deposit $100,000",
        A(Action::CreditBuckMe(CHECKING_AMOUNTS[3])),
    ),
    D::action(
        "bank150000",
        "活期入账 $150,000",
        "Deposit $150,000",
        A(Action::CreditBuckMe(CHECKING_AMOUNTS[4])),
    ),
];

const CLOTHING: &[D] = &[
    D::action(
        "tops",
        "上装",
        "Tops",
        Entry::Open(ExtraPage::ClothesGroup(0)),
    ),
    D::action(
        "bottoms",
        "下装",
        "Bottoms",
        Entry::Open(ExtraPage::ClothesGroup(1)),
    ),
    D::action(
        "hats",
        "帽子",
        "Hats",
        Entry::Open(ExtraPage::ClothesGroup(2)),
    ),
    D::action(
        "glasses",
        "眼镜",
        "Glasses",
        Entry::Open(ExtraPage::ClothesGroup(3)),
    ),
    D::action(
        "hair",
        "发型",
        "Hair",
        Entry::Open(ExtraPage::ClothesGroup(4)),
    ),
];

const WET: &[D] = &[
    D::trainer("wet_all"),
    D::trainer("wet_skin"),
    D::trainer("wet_hair"),
    D::trainer("wet_clothes"),
    D::trainer("dry_off"),
];

const LOADOUT: &[D] = &[
    D::action("basic", "基础", "Basic", A(Action::WeaponPreset(0))),
    D::action("gunner", "枪手", "Gunslinger", A(Action::WeaponPreset(1))),
    D::action("armored", "重装", "Heavy", A(Action::WeaponPreset(2))),
    D::action("stealth", "潜行", "Stealth", A(Action::WeaponPreset(3))),
    D::trainer("give_weapons_police"),
    D::trainer("give_weapons_swat"),
];

const DAMAGE: &[D] = &[D::trainer("more_damage"), D::trainer("one_hit_kill")];

const HOUR: &[D] = &[
    D::action(
        "time_forward",
        "快进一小时",
        "Advance one hour",
        E(Choice::HourBy(1)),
    ),
    D::action(
        "time_back",
        "倒退一小时",
        "Go back one hour",
        E(Choice::HourBy(-1)),
    ),
];

const CLOCK: &[D] = &[
    D::trainer("sync_clock"),
    D::trainer("freeze_time"),
    D::action("tod", "指定时段", "Time of day", PLACEHOLDER).with_children(TOD),
    D::action("hour", "时间微调", "Adjust time", PLACEHOLDER).with_children(HOUR),
    D::trainer("clock_restore"),
];

const TOD: &[D] = &[
    D::action(
        "midnight",
        "00:00 · 午夜",
        "00:00 · Midnight",
        E(Choice::HourAt(0)),
    ),
    D::trainer("time03"),
    D::trainer("time06"),
    D::trainer("time09"),
    D::action(
        "noon",
        "12:00 · 正午",
        "12:00 · Noon",
        E(Choice::HourAt(12)),
    ),
    D::trainer("time15"),
    D::trainer("time18"),
    D::trainer("time21"),
];

const WEATHER: &[D] = &[
    D::action("sky_type", "天气类型", "Weather type", PLACEHOLDER).with_children(SKY),
    D::action(
        "weather_hold",
        "锁定当前天气",
        "Hold weather",
        C(scene::Op::WeatherHold),
    ),
    D::trainer("weather_cycle"),
    D::action("no_rain", "", "", Entry::Trainer("weather_rain")).keywords("雨强 持续防雨 无雨"),
    D::trainer("wind"),
    D::action(
        "season",
        "跟随剧情季节",
        "Follow story season",
        E(Choice::WeatherFix(false)),
    ),
    D::action(
        "automatic",
        "恢复自动天气",
        "Resume automatic weather",
        A(Action::SetWeather(0)),
    ),
];

const SKY: &[D] = &[
    D::action("clear", "晴朗", "Clear", A(Action::SetWeather(1))),
    D::action("cloudy", "多云", "Cloudy", A(Action::SetWeather(2))),
    D::trainer("sky03"),
    D::trainer("sky04"),
    D::trainer("sky07"),
    D::trainer("sky05"),
    D::action("fog", "雾", "Fog", A(Action::SetWeather(5))),
    D::action("rain", "降雨", "Rain", A(Action::SetWeather(3))),
    D::trainer("sky09"),
    D::action("storm", "雷雨", "Thunderstorm", A(Action::SetWeather(4))),
    D::trainer("sky11"),
    D::trainer("sky12"),
    D::trainer("weather_prev"),
    D::action(
        "weather_next",
        "下一种天气",
        "Next weather",
        A(Action::SetWeather(6)),
    ),
];

const OCEAN: &[D] = &[
    D::action("waves_next", "", "", Entry::Trainer("waves")).keywords("波浪 浪高 蒲福"),
    D::action("flood_next", "", "", Entry::Trainer("sea_level")).keywords("洪水 水位 海平面"),
    D::trainer("sea_restore"),
];

type Group = (Text, &'static [D]);

const AREAS: &[(Text, &[Group])] = &[
    (
        ("常用", "Favorites"),
        &[
            (("已固定", "Pinned"), &[]),
            (("已开启", "Enabled"), &[]),
            (("已绑键", "Bound keys"), &[]),
        ],
    ),
    (
        ("警务", "Police"),
        &[
            (
                ("警援", "Support"),
                &[
                    D::action(
                        "police_support",
                        "呼叫警援",
                        "Call police support",
                        Entry::PoliceSupport,
                    )
                    .keywords("增援 派遣 backup dispatch"),
                    D::action(
                        "response",
                        "快速响应规模",
                        "Rapid response size",
                        Entry::PoliceResponse,
                    ),
                    D::action(
                        "identity",
                        "警察身份",
                        "Police identity",
                        Entry::PoliceIdentity,
                    ),
                    D::action(
                        "end_case",
                        "解除警情",
                        "End incident",
                        Entry::PoliceWithdraw,
                    ),
                    D::action(
                        "dismiss",
                        "遣散警员",
                        "Dismiss officers",
                        Entry::PoliceDismiss,
                    ),
                ],
            ),
            (
                ("通缉", "Wanted level"),
                &[
                    D::action(
                        "wanted",
                        "锁定零通缉",
                        "Never wanted",
                        E(Choice::NeverWanted),
                    ),
                    D::action(
                        "clear_wanted",
                        "清除通缉",
                        "Clear wanted level",
                        E(Choice::Wanted(0)),
                    ),
                    D::action(
                        "wanted_up",
                        "增加通缉等级",
                        "Increase wanted level",
                        E(Choice::WantedUp),
                    ),
                    D::action(
                        "wanted_down",
                        "降低通缉点数",
                        "Decrease wanted level",
                        E(Choice::WantedDown),
                    ),
                    D::trainer("max_wanted"),
                    D::trainer("police_ignore"),
                ],
            ),
            (
                ("嫌疑与档案", "Suspect and profiles"),
                &[
                    D::trainer("suspect_up"),
                    D::trainer("suspect_down"),
                    D::trainer("lock_suspect_stars"),
                    D::trainer("jason_profile"),
                    D::trainer("lucia_profile"),
                ],
            ),
            (
                ("现场规则", "Scene rules"),
                &[
                    D::trainer("everyone_ignores"),
                    D::trainer("no_random_police"),
                ],
            ),
        ],
    ),
    (
        ("", ""), // 保留历史区域编号，界面导航跳过该位置。
        &[],
    ),
    (
        ("玩家", "Player"),
        &[
            (
                ("核心防护", "Core protection"),
                &[
                    D::action("heal", "恢复生命与修车", "Heal and repair", E(Choice::Heal)),
                    D::action("god", "玩家无敌", "God mode", E(Choice::God(false)))
                        .keywords("无敌模式 invincible"),
                    D::action(
                        "stamina",
                        "无限耐力",
                        "Unlimited stamina",
                        S(Setting::UnlimitedStamina),
                    ),
                    D::action(
                        "focus",
                        "无限专注",
                        "Unlimited focus",
                        S(Setting::UnlimitedFocus),
                    ),
                    D::action("ragdoll", "防止摔倒", "No ragdoll", S(Setting::NoRagdoll)),
                    D::action(
                        "esp_parry_mode",
                        "100% 空手接白刃",
                        "Reflex Auto-Parry",
                        Entry::Esp(crate::esp_v1::EspOp::ParryMode),
                    )
                    .keywords("空手接白刃 近战 自动 闪避 格挡 反击 melee parry dodge counter reflex"),
                    D::action(
                        "open_carry",
                        "和平持枪不报警",
                        "Peaceful Open Carry",
                        Entry::V5(crate::v5_features::V5Op::OpenCarry),
                    )
                    .keywords("和平 持枪 不报警 拔枪 恐慌 通缉 open carry weapon holster peaceful"),
                ],
            ),
            (
                ("战术机动与物理", "Tactical movement and physics"),
                &[
                    D::action(
                        "dive_shoot",
                        "马克思佩恩飞扑慢镜射击",
                        "Shootdodge Dive & Shoot",
                        Entry::V5(crate::v5_features::V5Op::DiveShoot),
                    )
                    .keywords("飞扑 慢镜 子弹时间 马克思佩恩 翻滚 max payne shootdodge dive shoot"),
                    D::action(
                        "dive_style",
                        "飞扑姿态样式",
                        "Dive Style",
                        Entry::V5(crate::v5_features::V5Op::DiveStyle),
                    )
                    .keywords("飞扑 翻滚 360 姿态 dive style tactical roll"),
                    D::action(
                        "dive_slomo",
                        "飞扑慢镜 · 子弹时间倍率",
                        "Shootdodge · Bullet Time",
                        Entry::V5(crate::v5_features::V5Op::DiveSlomo),
                    )
                    .keywords("飞扑 子弹时间 慢镜 倍率 slomo bullet time"),
                    D::action(
                        "dive_trigger",
                        "飞扑慢镜 · 独立触发键",
                        "Shootdodge · Trigger Key",
                        Entry::V5(crate::v5_features::V5Op::DiveTrigger),
                    )
                    .keywords("飞扑 触发 快捷键 dive trigger hotkey"),
                    D::action(
                        "hostage_shield",
                        "人肉盾牌",
                        "Human Shield",
                        Entry::V5(crate::v5_features::V5Op::HostageShield),
                    )
                    .keywords("人肉盾牌 挟持 人质 挡子弹 推扔 处决 hostage shield grab"),
                    D::action(
                        "hostage_trigger",
                        "人肉盾牌 · 挟持与释放键",
                        "Human Shield · Grab / Release",
                        Entry::V5(crate::v5_features::V5Op::HostageTrigger),
                    )
                    .keywords("人肉盾牌 挟持 释放 快捷键 hostage grab key"),
                    D::action(
                        "prone_restored",
                        "原生趴地匍匐",
                        "Native Prone Stance",
                        Entry::V5(crate::v5_features::V5Op::ProneRestored),
                    )
                    .keywords("趴地 匍匐 卧倒 卧射 爬行 prone crawl stance"),
                    D::action(
                        "dir_movement",
                        "TLOU2 八向侧步移动",
                        "8-Way Strafe Movement",
                        Entry::V5(crate::v5_features::V5Op::DirMovement),
                    )
                    .keywords("八向 侧步 平移 倒退 tlou2 directional strafe movement"),
                    D::action(
                        "euphoria_highfall",
                        "经典高空 Euphoria 坠落",
                        "Euphoria Highfall Physics",
                        Entry::V5(crate::v5_features::V5Op::EuphoriaHighfall),
                    )
                    .keywords("高空 坠落 布娃娃 euphoria highfall nm physics"),
                    D::action(
                        "ragdoll_demand",
                        "主动假摔 · 姿态模式",
                        "Ragdoll On Demand · Mode",
                        Entry::V5(crate::v5_features::V5Op::RagdollDemand),
                    )
                    .keywords("主动假摔 扑街 海豚 飞扑 滑倒 踉跄 ragdoll flop dolphin"),
                    D::action(
                        "ragdoll_trigger",
                        "主动假摔 · 触发键",
                        "Ragdoll On Demand · Trigger",
                        Entry::V5(crate::v5_features::V5Op::RagdollTrigger),
                    )
                    .keywords("主动假摔 触发 快捷键 ragdoll trigger key"),
                ],
            ),
            (
                ("专项防护", "Specific protection"),
                &[
                    D::trainer("stagger_proof"),
                    D::trainer("never_drown"),
                    D::trainer("fast_regen"),
                    D::trainer("bulletproof"),
                    D::trainer("fireproof"),
                    D::trainer("explosion_proof"),
                    D::trainer("no_fall_damage"),
                ],
            ),
            (
                ("资金", "Money"),
                &[
                    D::action("cash", "随身现金", "Cash", Entry::Open(ExtraPage::Cash))
                        .with_children(CASH),
                    D::action(
                        "bank",
                        "BuckMe 活期入账",
                        "BuckMe checking deposits",
                        Entry::Open(ExtraPage::Checking),
                    )
                    .with_children(BANK)
                    .keywords("银行 活期 bank balance"),
                ],
            ),
        ],
    ),
    (
        ("角色与外观", "Characters and look"),
        &[
            (
                ("主角模型", "Model swap"),
                &[
                    D::action(
                        "swap_enabled",
                        "启用主角模型替换",
                        "Enable protagonist appearance swap",
                        Entry::Swap(P::Enabled),
                    ),
                    D::action("swap_lucia", "露西亚外观", "Lucia appearance", PLACEHOLDER)
                        .with_children(LUCIA_SWAP),
                    D::action("swap_jason", "杰森外观", "Jason appearance", PLACEHOLDER)
                        .with_children(JASON_SWAP),
                    D::action(
                        "swap_places",
                        "交换原角色出场外观",
                        "Swap original appearances",
                        Entry::Swap(P::Places),
                    ),
                ],
            ),
            (
                ("衣柜与收藏", "Wardrobe and favorites"),
                &[
                    D::pending("appearance_native", "Appearance 外观中心", "Appearance Center"),
                    D::pending("appearance_target", "编辑对象", "Editing target"),
                    D::pending(
                        "appearance_editor",
                        "外观编辑",
                        "Appearance editor",
                    ),
                    D::pending("appearance_read", "读取当前外观", "Read current appearance"),
                    D::pending("appearance_presets", "外观预设管理", "Appearance presets"),
                    D::pending(
                        "appearance_save",
                        "收藏当前完整外观",
                        "Save current appearance",
                    ),
                    D::pending(
                        "appearance_favorites",
                        "单件外观收藏",
                        "Favorite appearance components",
                    ),
                    D::pending(
                        "appearance_recover",
                        "恢复原外观",
                        "Restore previous appearance",
                    ),
                    D::pending(
                        "appearance_mode",
                        "预设持久化范围",
                        "Preset persistence scope",
                    ),
                    D::action(
                        "clothing",
                        "服装和发型",
                        "Clothing and hair",
                        Entry::Open(ExtraPage::Clothing),
                    )
                    .with_children(CLOTHING),
                    D::action(
                        "wardrobe",
                        "原模型套装",
                        "Model outfits",
                        Entry::Open(ExtraPage::ModelLooks),
                    ),
                    D::action("lock_hat", "锁定帽子", "Lock hat", C(scene::Op::Hat)),
                    D::action(
                        "lock_glasses",
                        "锁定眼镜",
                        "Lock glasses",
                        C(scene::Op::Glasses),
                    ),
                    D::action("wet", "淋湿与擦干", "Wet and dry", PLACEHOLDER).with_children(WET),
                ],
            ),
            (
                ("体型调整", "Body adjustment"),
                &[
                    D::pending(
                        "appearance_body_editor",
                        "体型调整",
                        "Body adjustment",
                    ),
                ],
            ),
            (
                ("NPC 管理", "NPC management"),
                &[
                    D::action(
                        "pick",
                        "光标选取 NPC",
                        "Aim to select NPC",
                        Entry::Npc(npc::Op::Pick),
                    ),
                    D::action(
                        "locked",
                        "已选 NPC",
                        "Selected NPC",
                        Entry::Open(ExtraPage::Locked),
                    ),
                    D::action(
                        "favorites",
                        "NPC 读取与收藏",
                        "NPC readings and favorites",
                        Entry::Open(ExtraPage::NpcHistory),
                    )
                    .keywords("NPC 读取 本局 收藏 history favorite"),
                    D::pending(
                        "npc_capture_current",
                        "收藏当前角色外观",
                        "Capture current appearance",
                    ),
                    D::action(
                        "clone_near",
                        "克隆附近角色",
                        "Clone nearest character",
                        E(Choice::Clone(Cloned::Nearest)),
                    ),
                    D::action(
                        "clone_me",
                        "克隆自己",
                        "Clone player",
                        E(Choice::Clone(Cloned::Me)),
                    ),
                    D::action(
                        "mandy",
                        "生成 Mandy NPC",
                        "Spawn Mandy NPC",
                        E(Choice::MakeModel("cs_mandy", false)),
                    ),
                ],
            ),
            (
                ("实体接管", "Entity control"),
                &[
                    D::action(
                        "last_clone",
                        "接管最近生成或克隆的角色",
                        "Control last spawn or clone",
                        E(Choice::BecomeClone),
                    ),
                    D::action(
                        "nearest",
                        "接管附近角色",
                        "Control nearest character",
                        E(Choice::BecomeNearest),
                    ),
                    D::action(
                        "jason",
                        "接管杰森实体",
                        "Control Jason entity",
                        E(Choice::BecomeProtagonist(PROTAGONISTS[0])),
                    ),
                    D::action(
                        "lucia",
                        "接管露西亚实体",
                        "Control Lucia entity",
                        E(Choice::BecomeProtagonist(PROTAGONISTS[1])),
                    ),
                    D::action(
                        "mandy_legacy",
                        "Mandy 旧版角色工具",
                        "Legacy Mandy tools",
                        PLACEHOLDER,
                    )
                    .with_children(MANDY_LEGACY),
                ],
            ),
            (
                ("外观效果", "Effects"),
                &[D::trainer("see_through"), D::trainer("hide_me")],
            ),
        ],
    ),
    (
        ("载具", "Vehicles"),
        &[
            (
                ("驾驶与生成", "Driving and spawn"),
                &[
                    D::action(
                        "cars",
                        "生成载具",
                        "Spawn vehicles",
                        Entry::Open(ExtraPage::VehicleCatalog),
                    )
                    .keywords("刷车 载具目录 vehicle catalog"),
                    D::action(
                        "auto_drive",
                        "自动驾驶至地图标记",
                        "Auto drive to waypoint",
                        A(Action::AutoDrive),
                    ),
                    D::trainer("nearest_vehicle"),
                    D::trainer("flip"),
                    D::trainer("auto_flip"),
                    D::trainer("freeze_vehicle"),
                    D::trainer("stop_vehicle"),
                    D::trainer("boost"),
                    D::action(
                        "repair",
                        "维修当前载具",
                        "Repair current vehicle",
                        A(Action::RepairVehicle),
                    ),
                    D::action(
                        "vehicle_god",
                        "载具无敌",
                        "Vehicle invulnerability",
                        S(Setting::VehicleGod),
                    ),
                    D::action(
                        "nitro",
                        "无限氮气",
                        "Unlimited nitrous",
                        S(Setting::UnlimitedNitrous),
                    ),
                    D::action(
                        "power",
                        "引擎强化",
                        "Engine power",
                        S(Setting::VehiclePower),
                    ),
                ],
            ),
            (
                ("防护与补给", "Protection and supplies"),
                &[
                    D::action(
                        "lock_doors",
                        "锁车门",
                        "Lock vehicle doors",
                        C(scene::Op::Doors),
                    ),
                    D::trainer("seatbelt"),
                    D::trainer("auto_repair"),
                    D::trainer("refuel"),
                    D::trainer("infinite_fuel"),
                    D::action(
                        "tracker",
                        "移除当前车追踪器",
                        "Remove current vehicle tracker",
                        A(Action::RemoveTracker),
                    ),
                    D::trainer("auto_spawn_tracker"),
                    D::action(
                        "vehicle_complete",
                        "完全无敌【实验性】",
                        "Full invulnerability [Experimental]",
                        S(Setting::VehicleComplete),
                    ),
                ],
            ),
            (
                ("车身与灯光", "Body and lights"),
                &[
                    D::trainer("engine"),
                    D::trainer("doors"),
                    D::trainer("lights"),
                    D::trainer("hazards"),
                    D::trainer("sirens"),
                    D::trainer("neon"),
                    D::trainer("radio_next"),
                ],
            ),
            (
                ("外观", "Appearance"),
                &[
                    D::trainer("always_clean"),
                    D::trainer("make_filthy"),
                    D::trainer("invisible_vehicle"),
                ],
            ),
            (
                ("私人车库与持久化", "Personal garage and persistence"),
                &[
                    D::action(
                        "veh_strip_tracker",
                        "一键拆追踪器并登记为私人车",
                        "Strip Tracker & Claim Vehicle",
                        Entry::V5(crate::v5_features::V5Op::VehStripTracker),
                    )
                    .keywords("拆追踪器 私人车 防盗 偷车 登记 tracker strip claim"),
                    D::action(
                        "veh_auto_strip",
                        "上车自动拆除追踪器",
                        "Auto-Strip Vehicle Tracker",
                        Entry::V5(crate::v5_features::V5Op::VehAutoStrip),
                    )
                    .keywords("自动 拆追踪器 上车 auto strip tracker"),
                    D::action(
                        "persistent_car_save",
                        "持久化爱车 · 保存当前座驾",
                        "Persistent Garage · Save Current",
                        Entry::V5(crate::v5_features::V5Op::PersistentCarSave),
                    )
                    .keywords("私人车库 持久化 爱车 保存 改装 涂装 persistent garage save"),
                    D::action(
                        "persistent_car_select",
                        "我的持久化爱车 · 切换与召唤",
                        "Saved Vehicles · Select & Summon",
                        Entry::V5(crate::v5_features::V5Op::PersistentCarSelect),
                    )
                    .keywords("持久化 爱车 召唤 空投 车库 summon garage saved"),
                    D::action(
                        "persistent_set_slot",
                        "将当前位置设为安全屋停泊位",
                        "Set Safehouse Parking Slot",
                        Entry::V5(crate::v5_features::V5Op::PersistentSetSlot),
                    )
                    .keywords("安全屋 停泊位 车位 摩托位 safehouse slot parking"),
                    D::action(
                        "persistent_car_remove",
                        "移除选中持久化爱车",
                        "Remove Selected Saved Vehicle",
                        Entry::V5(crate::v5_features::V5Op::PersistentCarRemove),
                    )
                    .keywords("删除 移除 爱车 车位 garage remove delete"),
                ],
            ),
            (
                ("AR 导航与寻路", "AR navigation and routing"),
                &[
                    D::action(
                        "ar_gps_chevrons",
                        "AR 3D 路面导航箭头",
                        "AR 3D Roadway Chevrons",
                        Entry::V5(crate::v5_features::V5Op::ArGps),
                    )
                    .keywords("AR 导航 路面 箭头 全息 路线 寻路 gps hud chevron nav"),
                    D::action(
                        "x3gps_smart",
                        "x3GPS 智能逆行寻路",
                        "x3GPS Smart Routing",
                        Entry::V5(crate::v5_features::V5Op::X3Gps),
                    )
                    .keywords("x3gps 逆行 最短 路线 寻路 导航 smart gps routing shortcut"),
                ],
            ),
        ],
    ),
    (
        ("小队与行动", "Crew and operations"),
        &[
            (
                ("成员与指挥", "Members and commands"),
                &[
                    D::pending("crew_mode", "队伍类型", "Crew type"),
                    D::pending(
                        "crew_recruit_aim",
                        "准星招募 NPC",
                        "Recruit aimed NPC",
                    ).keywords("瞄准 十字准星 crosshair aim"),
                    D::pending(
                        "crew_recruit",
                        "从外观预设招募",
                        "Recruit from appearance presets",
                    ),
                    D::pending(
                        "crew_auto_summon",
                        "招募后自动召集",
                        "Automatically summon after recruitment",
                    ),
                    D::pending("crew_roster", "成员档案", "Member roster"),
                    D::pending("crew_deploy", "召集队员", "Deploy members"),
                    D::pending("crew_order", "小队指令", "Crew orders"),
                    D::pending("crew_dismiss", "遣散小队成员", "Dismiss squad members"),
                ],
            ),
            (
                ("载具接送", "Transport"),
                &[
                    D::pending("crew_transport", "调度接送载具", "Request transport"),
                    D::pending("crew_destination", "接送目的地", "Transport destination"),
                    D::pending("crew_board", "乘坐接送车辆", "Board transport"),
                    D::pending("crew_ride", "让司机驶向目的地", "Drive to destination"),
                    D::pending("crew_takeover", "接管驾驶", "Take over driving"),
                ],
            ),
            (
                ("独立行动", "Independent operations"),
                &[
                    D::pending("crew_op_type", "自由行动类型", "Operation type"),
                    D::pending("crew_op_start", "组织行动", "Start operation"),
                    D::pending("crew_op_status", "行动任务与进度", "Operation progress"),
                    D::pending("crew_op_end", "结束当前行动", "End operation"),
                ],
            ),
            (
                ("组织经营", "Organization"),
                &[
                    D::pending("crime_native", "Crime Syndicate 组织中心", "Crime Syndicate Center"),
                    D::pending(
                        "crew_account",
                        "组织资金与声誉",
                        "Crew funds and reputation",
                    ),
                    D::pending("crew_invest", "组织发展", "Crew development"),
                ],
            ),
        ],
    ),
    (
        ("装备与物品", "Equipment and items"),
        &[
            (
                ("目录", "Catalogs"),
                &[
                    D::action(
                        "weapons",
                        "武器目录",
                        "Weapon catalog",
                        Entry::Open(ExtraPage::NamedWeapons),
                    ),
                    D::action(
                        "loadouts",
                        "装备预设",
                        "Equipment loadouts",
                        Entry::Open(ExtraPage::Loadouts),
                    )
                    .with_children(LOADOUT),
                    D::action(
                        "supplies",
                        "物品目录",
                        "Item catalog",
                        E(Choice::Open(ADD_ITEMS)),
                    ),
                ],
            ),
            (
                ("弹药与维护", "Ammunition and maintenance"),
                &[
                    D::action(
                        "ammo",
                        "无限弹药",
                        "Infinite ammunition",
                        E(Choice::InfiniteAmmo),
                    )
                    .keywords("子弹 rounds bullets"),
                    D::action(
                        "reserve",
                        "无限备弹",
                        "Unlimited reserve",
                        S(Setting::InfiniteReserve),
                    ),
                    D::action(
                        "refill",
                        "一键补满弹药",
                        "Refill all ammunition",
                        A(Action::RefillAmmo),
                    ),
                    D::trainer("clean_weapon"),
                    D::trainer("no_weapon_wear"),
                ],
            ),
            (
                ("武器强化", "Weapon enhancements"),
                &[
                    D::action(
                        "dual_wield",
                        "左手真 3D 双持",
                        "True 3D Dual Wield",
                        Entry::V5(crate::v5_features::V5Op::DualWield),
                    )
                    .keywords("双持 左手 双枪 akimbo dual wield 3d"),
                    D::action(
                        "driveby_any",
                        "车内全武器车窗射击",
                        "Drive-By Any Weapon",
                        Entry::V5(crate::v5_features::V5Op::DrivebyAny),
                    )
                    .keywords("车内 车窗 重武器 步枪 狙击 火箭筒 driveby any weapon"),
                    D::action(
                        "perfect_aim",
                        "精准零散布射击",
                        "Perfect Aim (Zero Spread)",
                        Entry::V5(crate::v5_features::V5Op::PerfectAim),
                    )
                    .keywords("精准 零散布 无扩散 无后座 perfect aim zero spread"),
                ],
            ),
            (
                ("效果", "Effects"),
                &[
                    D::action("damage", "伤害倍率", "Damage multiplier", PLACEHOLDER)
                        .with_children(DAMAGE),
                    D::trainer("super_strength"),
                    D::trainer("fire_ammo"),
                    D::trainer("explosive_ammo"),
                ],
            ),
        ],
    ),
    (
        ("移动与传送", "Travel"),
        &[
            (
                ("目的地", "Destinations"),
                &[
                    D::action(
                        "waypoint",
                        "传送到地图标记",
                        "Teleport to waypoint",
                        A(Action::Waypoint),
                    )
                    .keywords("标点 地图目的地 map marker"),
                    D::trainer("auto_waypoint"),
                    D::trainer("objective"),
                    D::trainer("nearest_road"),
                    D::trainer("go_back"),
                    D::action(
                        "save_position",
                        "保存当前位置",
                        "Save current position",
                        E(Choice::Go(Goal::Save)),
                    ),
                    D::action(
                        "load_position",
                        "返回保存位置",
                        "Go to saved position",
                        E(Choice::Go(Goal::Saved)),
                    ),
                    D::trainer("reveal_map"),
                    D::action(
                        "places",
                        "地点",
                        "Places",
                        E(Choice::Open(Screen::Categories)),
                    ),
                ],
            ),
            (
                ("自由移动", "Free movement"),
                &[
                    D::action("noclip", "穿墙移动", "No-clip", S(Setting::Noclip)),
                    D::trainer("fly"),
                    D::action(
                        "forward",
                        "向前传送 5 米",
                        "Teleport forward 5 m",
                        A(Action::ShortTeleport(ShortDirection::Forward)),
                    ),
                    D::action(
                        "backward",
                        "向后传送 5 米",
                        "Teleport backward 5 m",
                        A(Action::ShortTeleport(ShortDirection::Backward)),
                    ),
                    D::action(
                        "up",
                        "向上传送 5 米",
                        "Teleport up 5 m",
                        A(Action::ShortTeleport(ShortDirection::Up)),
                    ),
                ],
            ),
            (
                ("安全屋与快速移动", "Safehouses and fast transit"),
                &[
                    D::action(
                        "hotel_elevator_skip",
                        "酒店大堂 ↔ 套房快传",
                        "Hotel Lobby ↔ Suite Skip",
                        Entry::V5(crate::v5_features::V5Op::HotelElevatorSkip),
                    )
                    .keywords("酒店 电梯 套房 701 大堂 安全屋 跳电梯 快传 hotel elevator suite safehouse"),
                ],
            ),
        ],
    ),
    (
        ("世界", "World"),
        &[
            (
                ("时间与天气", "Time and weather"),
                &[
                    D::action("clock", "时间控制", "Time", PLACEHOLDER)
                        .with_children(CLOCK)
                        .keywords("快速校时"),
                    D::action("weather", "天气控制", "Weather", PLACEHOLDER)
                        .with_children(WEATHER)
                        .keywords("选择天气"),
                    D::action("ocean", "海面控制", "Ocean", PLACEHOLDER).with_children(OCEAN),
                    D::trainer("slow_motion"),
                    D::trainer("lightning"),
                ],
            ),
            (
                ("环境", "Environment"),
                &[
                    D::action(
                        "traffic",
                        "车流密度",
                        "Traffic density",
                        S(Setting::Traffic),
                    ),
                    D::action(
                        "pedestrians",
                        "人流密度",
                        "Pedestrian density",
                        S(Setting::Pedestrians),
                    ),
                    D::trainer("no_trains"),
                    D::trainer("no_boats"),
                    D::trainer("blackout"),
                ],
            ),
            (
                ("视角与画面", "Camera and visuals"),
                &[
                    D::action(
                        "camera",
                        "切换第一 / 第三人称",
                        "Switch first-/third-person view",
                        E(Choice::SwitchView),
                    ),
                    D::trainer("free_camera"),
                    D::trainer("hide_hud"),
                    D::trainer("night_vision"),
                    D::trainer("thermal_vision"),
                    D::trainer("screen_look_next"),
                ],
            ),
            (
                ("特殊效果", "Special effects"),
                &[
                    D::action(
                        "blast",
                        "原地爆炸",
                        "Explosion at player",
                        Entry::PlayerAction(task_actions::Op::Explosion),
                    ),
                    D::trainer("nuke_waypoint"),
                ],
            ),
            (
                ("探索与门禁", "Exploration and access"),
                &[
                    D::action(
                        "open_all_doors",
                        "全图自动开门与解锁室内",
                        "Open All Doors & Interiors",
                        Entry::V5(crate::v5_features::V5Op::OpenAllDoors),
                    )
                    .keywords("开门 门锁 解锁 室内 建筑 探索 open all doors interior unlock"),
                    D::action(
                        "sprint_indoors",
                        "室内无限制奔跑",
                        "Sprint Indoors",
                        Entry::V5(crate::v5_features::V5Op::SprintIndoors),
                    )
                    .keywords("室内 奔跑 冲刺 安全屋 限速 sprint indoors safehouse run"),
                ],
            ),
        ],
    ),
    (
        ("任务", "Missions"),
        &[(
            ("任务流程", "Mission flow"),
            &[
                D::action(
                    "skip",
                    "跳过检查点",
                    "Skip checkpoint",
                    Entry::PlayerAction(task_actions::Op::Skip),
                ),
                D::action(
                    "skip_mission",
                    "跳过整关",
                    "Skip entire mission",
                    Entry::PlayerAction(task_actions::Op::PassMission),
                )
                .keywords("整关 直接通过 完成任务 主线 story mission pass"),
                D::trainer("auto_skip_fail"),
                D::action(
                    "timer",
                    "冻结小游戏倒计时",
                    "Freeze minigame timer",
                    Entry::MissionTimer,
                )
                .keywords("电钻 内窥镜 任务计时 drill scope countdown"),
                D::trainer("skip_cutscenes"),
            ],
        )],
    ),
    (
        ("设置与归档", "Settings and archive"),
        &[
            (
                ("菜单", "Menu"),
                &[
                    D::action(
                        "menu_theme",
                        "菜单视觉风格",
                        "Menu visual theme",
                        Entry::MenuTheme,
                    )
                    .keywords("主题 皮肤 风格 曜石玻璃 游戏原版 战术目镜 cybermenu theme style skin"),
                    D::action(
                        "remember",
                        "记住功能设置",
                        "Remember feature settings",
                        E(Choice::Remember),
                    ),
                    D::action(
                        "language",
                        "界面语言",
                        "Interface language",
                        E(Choice::Language),
                    ),
                    D::action(
                        "about",
                        "关于 CyberMenu",
                        "About CyberMenu",
                        E(Choice::Open(Screen::Credits)),
                    ),
                ],
            ),
            (("功能归档", "Archive"), &[]),
            (
                ("整理依据", "Organization rationale"),
                &[
                    D::action(
                        "ui_audit",
                        "功能整理依据",
                        "Organization rationale",
                        PLACEHOLDER,
                    ),
                    D::action(
                        "ui_inventory",
                        "全量功能清单",
                        "Feature inventory",
                        PLACEHOLDER,
                    ),
                ],
            ),
        ],
    ),
    (
        ("战术目镜", "Tactical Visor"),
        &[
            (
                ("总控与义眼扫描", "Core and optic scan"),
                &[
                    D::action(
                        "esp_toggle",
                        "战术目镜总开关",
                        "Tactical Visor",
                        Entry::Esp(crate::esp_v1::EspOp::Toggle),
                    )
                    .keywords("战斗目镜 战术目镜 esp 透视 潜入 雷达 声呐 科幻 目镜 stealth radar visor hud"),
                    D::action(
                        "esp_scan_mode",
                        "义眼扫描 · 模式",
                        "Optic Scan · Mode",
                        Entry::Esp(crate::esp_v1::EspOp::ScanMode),
                    )
                    .keywords("战斗目镜 义眼 扫描 目标 分析 信息卡 档案卡 被动 主动 专注 kiroshi optic scan passive active off"),
                    D::action(
                        "esp_cyberdeck",
                        "赛博接入仓 · 黑客选项单",
                        "Cyberdeck · Quickhacks",
                        Entry::Esp(crate::esp_v1::EspOp::CyberdeckToggle),
                    )
                    .keywords("黑客 破解 赛博 接入仓 cyberdeck quickhack hack"),
                    D::action(
                        "esp_city_hack",
                        "城市设施黑客",
                        "City Facility Hacks",
                        Entry::V5(crate::v5_features::V5Op::CityHack),
                    )
                    .keywords("城市 设施 黑客 监控 摄像头 cctv atm 吐钞 警报 虹吸 钱包 patchbay city hack"),
                    D::action(
                        "esp_city_filter",
                        "城市设施扫描筛选",
                        "City Facility Filter",
                        Entry::V5(crate::v5_features::V5Op::CityFilter),
                    )
                    .keywords("城市 设施 筛选 监控 警报 atm 虹吸 city filter cctv atm alarm"),
                    D::action(
                        "esp_scanner",
                        "义眼扫描 · 主动热键",
                        "Optic Scan · Active Key",
                        Entry::Esp(crate::esp_v1::EspOp::ScannerToggle),
                    )
                    .keywords("义眼 扫描 主动 开关 热键 快捷键 专注 caps lock kiroshi scanner focus"),
                    D::action(
                        "esp_scanner_hold",
                        "义眼扫描 · 主动触发方式",
                        "Optic Scan · Trigger",
                        Entry::Esp(crate::esp_v1::EspOp::ScannerHold),
                    )
                    .keywords("按住 切换 义眼 扫描 hold toggle scanner"),
                    D::action(
                        "esp_focus_scale",
                        "原生专注 · 时间倍率",
                        "Native Focus · Time Scale",
                        Entry::Esp(crate::esp_v1::EspOp::FocusScale),
                    )
                    .keywords("原生 专注 时间 倍率 慢动作 缓速 时停 focus time scale slow motion speed"),
                    D::action(
                        "esp_veh_dwell",
                        "义眼扫描 · 载具驻留延时",
                        "Optic Scan · Vehicle Dwell",
                        Entry::Esp(crate::esp_v1::EspOp::VehicleDwell),
                    )
                    .keywords("载具 扫描 义眼 意图 驻留 蓄力 延时 dwell intent vehicle"),
                    D::action(
                        "esp_snap",
                        "义眼扫描 · 命中判定",
                        "Optic Scan · Hit Detection",
                        Entry::Esp(crate::esp_v1::EspOp::SnapRadius),
                    )
                    .keywords("命中 判定 3D 射线 模型 磁吸 准星 范围 精准 锁定 义眼 扫描 snap raycast model lock"),
                    D::action(
                        "esp_anchor",
                        "义眼扫描 · 信息卡展开位置",
                        "Optic Scan · Card Anchor",
                        Entry::Esp(crate::esp_v1::EspOp::Anchor),
                    )
                    .keywords("展开 位置 目标旁 准星 右下 信息卡 档案卡 义眼 anchor card"),
                ],
            ),
            (
                ("战斗义体", "Combat cyberware"),
                &[
                    D::action(
                        "esp_blackwall",
                        "黑墙技能 · 触电起火处决",
                        "Blackwall · Electrocute & Burn",
                        Entry::Esp(crate::esp_v1::EspOp::BlackwallCast),
                    )
                    .keywords("战斗目镜 黑墙 技能 意念 秒杀 焦黑 触电 起火 blackwall gateway"),
                    D::action(
                        "esp_blackwall_filter",
                        "黑墙技能 · 作用对象筛选",
                        "Blackwall · Target Filter",
                        Entry::Esp(crate::esp_v1::EspOp::BlackwallFilter),
                    )
                    .keywords("黑墙 威胁 平民 筛选 blackwall filter"),
                    D::action(
                        "cyber_grapple",
                        "200m 磁力抓钩",
                        "200m Mag-Grapple",
                        Entry::V5(crate::v5_features::V5Op::CyberGrapple),
                    )
                    .keywords("抓钩 磁力 绳索 正当防卫 飞荡 翻檐 弹弓 grapple hook just cause"),
                    D::action(
                        "grapple_fire_zip",
                        "磁力抓钩 · 单点飞荡键",
                        "Mag-Grapple · Zip Fire",
                        Entry::V5(crate::v5_features::V5Op::GrappleFireZip),
                    )
                    .keywords("抓钩 飞荡 发射 快捷键 grapple zip fire"),
                    D::action(
                        "grapple_fire_dual",
                        "磁力抓钩 · 双锚弹弓键",
                        "Mag-Grapple · Dual Slingshot",
                        Entry::V5(crate::v5_features::V5Op::GrappleFireDual),
                    )
                    .keywords("抓钩 双锚 弹弓 连车 grapple dual slingshot tether"),
                    D::action(
                        "cyber_superman",
                        "超人 / 终结者神明模式",
                        "Superman / Apex God Mode",
                        Entry::V5(crate::v5_features::V5Op::CyberSuperman),
                    )
                    .keywords("超人 终结者 神明 飞行 音障 举车 甩车 superman apex flight"),
                    D::action(
                        "superman_flight",
                        "超人神明 · 起飞与降落键",
                        "Apex · Toggle Flight",
                        Entry::V5(crate::v5_features::V5Op::SupermanFlight),
                    )
                    .keywords("超人 起飞 悬停 飞行 superman flight toggle"),
                    D::action(
                        "superman_grab_throw",
                        "超人神明 · 举甩载具键",
                        "Apex · Grab & Throw Vehicle",
                        Entry::V5(crate::v5_features::V5Op::SupermanGrabThrow),
                    )
                    .keywords("超人 举车 扔车 载具 superman grab throw vehicle"),
                    D::action(
                        "cyber_heat_vision",
                        "超人热视线 · 激光档位",
                        "Heat Vision · Beam Mode",
                        Entry::V5(crate::v5_features::V5Op::CyberHeatVision),
                    )
                    .keywords("热视线 激光 灼烧 切割 爆破 锁头 heat vision laser"),
                    D::action(
                        "superman_heat_fire",
                        "超人热视线 · 发射键",
                        "Heat Vision · Fire Beam",
                        Entry::V5(crate::v5_features::V5Op::SupermanHeatFire),
                    )
                    .keywords("热视线 发射 激光 快捷键 heat vision fire key"),
                ],
            ),
            (
                ("ESP 线框", "ESP wireframes"),
                &[
                    D::action(
                        "esp_npc_mode",
                        "ESP · NPC 线框",
                        "ESP · NPC Wireframes",
                        Entry::Esp(crate::esp_v1::EspOp::NpcEsp),
                    )
                    .keywords("战斗目镜 esp 线框 npc 平民 威胁 帮派 警察 安保 微点 透视 方框 civilians gang law filter wireframe"),
                    D::action(
                        "esp_veh_mode",
                        "ESP · 载具线框",
                        "ESP · Vehicle Wireframes",
                        Entry::Esp(crate::esp_v1::EspOp::VehEsp),
                    )
                    .keywords("esp 线框 车辆 载具 威胁 微点 透视 方框 vehicle wireframe"),
                    D::action(
                        "esp_corpses",
                        "ESP · 尸体 × 标记",
                        "ESP · Corpse × Markers",
                        Entry::Esp(crate::esp_v1::EspOp::Layer(crate::esp_v1::LAYER_SHOW_CORPSES)),
                    )
                    .keywords("尸体 阵亡 倒地 标记 corpse dead"),
                    D::action(
                        "esp_cones",
                        "ESP · 3D 地面视线锥体",
                        "ESP · 3D Vision Cones",
                        Entry::Esp(crate::esp_v1::EspOp::Layer(crate::esp_v1::LAYER_CONES)),
                    )
                    .keywords("视线 视野 扇形 潜入 cones fov"),
                    D::action(
                        "esp_range",
                        "ESP · 线框扫描半径",
                        "ESP · Wireframe Radius",
                        Entry::Esp(crate::esp_v1::EspOp::Range),
                    )
                    .keywords("距离 范围 半径 线框 range"),
                    D::action(
                        "esp_sonar",
                        "发射战术声呐脉冲",
                        "Trigger Sonar Pulse",
                        Entry::Esp(crate::esp_v1::EspOp::SonarPulse),
                    )
                    .keywords("声呐 脉冲 扫描 波纹 sonar pulse ping"),
                    D::action(
                        "esp_sonar_loot",
                        "声呐收集品与战利品高亮",
                        "Sonar Loot & Collectibles",
                        Entry::V5(crate::v5_features::V5Op::SonarLoot),
                    )
                    .keywords("声呐 收集品 战利品 珠宝 武器 弹药 拾取 高亮 sonar loot collectibles pickup"),
                ],
            ),
            (
                ("外观与融合 HUD", "Visuals and HUD"),
                &[
                    D::action("esp_theme", "视觉风格", "Visual Style", Entry::Esp(crate::esp_v1::EspOp::Theme))
                        .keywords("主题 风格 本体融合 精密光学 义眼扫描 潜行信标 native kinetic kiroshi stealth"),
                    D::action(
                        "esp_reticle_mode",
                        "中心动态准星 · 显示时机",
                        "Center Reticle · Visibility",
                        Entry::Esp(crate::esp_v1::EspOp::ReticleMode),
                    )
                    .keywords("准星 显示时机 主动扫描 常驻 关闭 reticle visibility active scan"),
                    D::action(
                        "esp_reticle",
                        "中心动态准星 · 样式",
                        "Center Reticle · Style",
                        Entry::Esp(crate::esp_v1::EspOp::Reticle),
                    )
                    .keywords("准星 样式 动画 支架 光学环 终结者 reticle style crosshair kiroshi terminator"),
                    D::action("esp_opacity", "目镜透明度", "HUD Opacity", Entry::Esp(crate::esp_v1::EspOp::Opacity))
                        .keywords("透明度 亮度 opacity"),
                    D::action(
                        "esp_sys_style",
                        "主角系统常驻形态",
                        "Neural OS Style",
                        Entry::Esp(crate::esp_v1::EspOp::SysStyle),
                    )
                    .keywords("主角 系统 中枢 常驻 形态 图标 印记 觉醒 neural os style dock"),
                    D::action(
                        "esp_sys_core",
                        "主角个人系统中枢",
                        "Protagonist Neural OS",
                        Entry::Esp(crate::esp_v1::EspOp::Layer(crate::esp_v1::LAYER_SYS_CORE)),
                    )
                    .keywords("主角 系统 中枢 持久 协议 状态 neural os core"),
                    D::action(
                        "esp_hud_notify",
                        "HUD 接管通知与觉醒横幅",
                        "HUD Unified Notifications",
                        Entry::Esp(crate::esp_v1::EspOp::Layer(crate::esp_v1::LAYER_HUD_NOTIFY)),
                    )
                    .keywords("通知 横幅 觉醒 警徽 屏蔽 旧通知 toast notify banner vcpd"),
                    D::action(
                        "esp_cockpit",
                        "赛博驾驶舱仪表盘",
                        "Cyber Driving Cockpit",
                        Entry::Esp(crate::esp_v1::EspOp::Layer(crate::esp_v1::LAYER_COCKPIT)),
                    )
                    .keywords("驾驶 仪表盘 车速 赛博 载具 cockpit dashboard speed"),
                    D::action(
                        "esp_wings",
                        "双翼状态与警情融合",
                        "Dual Wings & Police HUD",
                        Entry::Esp(crate::esp_v1::EspOp::Layer(crate::esp_v1::LAYER_WINGS)),
                    )
                    .keywords("双翼 警情 涉案 目标 威胁 侧栏 wings police dispatch"),
                    D::action(
                        "esp_world_bar",
                        "底部地理位置与世界时钟",
                        "Location & World Clock",
                        Entry::Esp(crate::esp_v1::EspOp::Layer(crate::esp_v1::LAYER_WORLD_BAR)),
                    )
                    .keywords("位置 地区 时间 天气 坐标 location clock weather"),
                    D::action(
                        "esp_clear_toast",
                        "脱战全清提示",
                        "Sector-Clear Toast",
                        Entry::Esp(crate::esp_v1::EspOp::Layer(crate::esp_v1::LAYER_CLEAR_TOAST)),
                    )
                    .keywords("脱战 清空 全清 提示 clear toast"),
                ],
            ),
        ],
    ),
];

fn localized((zh, en): Text, english: bool) -> String {
    if english { en } else { zh }.into()
}

pub(super) const HOME: usize = 0;
pub(super) const POLICE: usize = 1;
pub(super) const LFR: usize = 2;
pub(super) const PLAYER: usize = 3;
pub(super) const CHARACTER: usize = 4;
pub(super) const VEHICLE: usize = 5;
pub(super) const CREW: usize = 6;
pub(super) const GEAR: usize = 7;
pub(super) const TRAVEL: usize = 8;
pub(super) const WORLD: usize = 9;
pub(super) const MISSIONS: usize = 10;
pub(super) const SETTINGS: usize = 11;
pub(super) const VISOR: usize = 12;
pub(super) const AREA_COUNT: usize = AREAS.len();
pub(super) const VISIBLE_AREAS: [usize; 12] = [HOME, POLICE, PLAYER, CHARACTER, VEHICLE, CREW, GEAR, TRAVEL, VISOR, WORLD, MISSIONS, SETTINGS];

pub(super) fn visible_areas() -> &'static [usize] {
    const WITHOUT_SQUAD: [usize; 11] = [HOME, POLICE, PLAYER, CHARACTER, VEHICLE, GEAR, TRAVEL, VISOR, WORLD, MISSIONS, SETTINGS];
    if crate::menu_keys::squad_disabled() { &WITHOUT_SQUAD } else { &VISIBLE_AREAS }
}

pub(super) fn step_area(area: usize, forward: bool) -> usize {
    let areas = visible_areas();
    let index = areas.iter().position(|&value| value == area).unwrap_or(0);
    areas[super::move_selection(index, forward, areas.len())]
}

pub(super) fn tabs(english: bool) -> Vec<String> {
    visible_areas()
        .iter()
        .map(|&area| localized(AREAS[area].0, english))
        .collect()
}

pub(super) fn groups(area: usize, english: bool) -> Vec<String> {
    if area == CREW && crate::menu_keys::squad_disabled() { return Vec::new(); }
    AREAS
        .get(area)
        .into_iter()
        .flat_map(|&(_, groups)| groups)
        .map(|&(name, _)| localized(name, english))
        .collect()
}

fn definitions(area: usize, group: usize) -> &'static [D] {
    if area == CREW && crate::menu_keys::squad_disabled() { return &[]; }
    AREAS
        .get(area)
        .and_then(|&(_, groups)| groups.get(group))
        .map_or(&[], |&(_, defs)| defs)
}

fn visible(def: &D) -> bool {
    !f4::unified_wardrobe() || !matches!(
        def.id,
        "appearance_native" | "appearance_target" | "appearance_read" | "appearance_presets" |
        "appearance_save" | "appearance_favorites" | "appearance_recover" | "appearance_mode" | "clothing" | "wardrobe"
    )
}

fn present(def: &D, state: &State) -> bool {
    if def.id == "appearance_native" && f4::standalone_body_enabled() { return false; }
    if def.id == "crime_native" && unified_lfr_client::Endpoint::crime_disabled() { return false; }
    def.id != "places" || !state.places.is_empty() && !state.categories.is_empty()
}

pub(super) fn entries(area: usize, group: usize, state: &State) -> Vec<Item> {
    definitions(area, group)
        .iter()
        .filter(|def| visible(def) && present(def, state) && (def.id != "vehicle_complete" || !trainer::enabled()))
        .map(|def| def.item(area, group, state))
        .collect()
}

fn registered(state: &State) -> impl Iterator<Item = (usize, usize, &D)> {
    AREAS
        .iter()
        .enumerate()
        .filter(|&(area, _)| area != CREW || !crate::menu_keys::squad_disabled())
        .flat_map(move |(area, &(_, groups))| {
            groups
                .iter()
                .enumerate()
                .flat_map(move |(group, &(_, defs))| {
                    defs.iter()
                        .filter(move |def| present(def, state))
                        .flat_map(move |def| {
                            std::iter::once(def)
                                .chain(
                                    def.children.iter().flat_map(|child| {
                                        std::iter::once(child).chain(child.children)
                                    }),
                                )
                                .map(move |found| (area, group, found))
                        })
                })
        })
}

pub(super) fn children(id: &str, state: &State) -> Vec<Item> {
    let Some((area, group, def)) = registered(state).find(|&(_, _, def)| def.id == id) else {
        return Vec::new();
    };
    if !def.item(area, group, state).folder {
        return Vec::new();
    }
    def.children
        .iter()
        .map(|child| child.item(area, group, state))
        .collect()
}

pub(super) fn lookup(state: &State, id: &str) -> Option<Item> {
    registered(state)
        .find(|&(_, _, def)| def.id == id)
        .map(|(area, group, def)| def.item(area, group, state))
}

pub(super) fn roots(state: &State) -> Vec<Item> {
    AREAS
        .iter()
        .enumerate()
        .flat_map(|(area, (_, groups))| {
            (0..groups.len()).flat_map(move |group| entries(area, group, state))
        })
        .collect()
}

pub(super) fn all(state: &State) -> Vec<Item> {
    registered(state)
        .filter(|&(_, _, def)| visible(def))
        .map(|(area, group, def)| def.item(area, group, state))
        .collect()
}

pub(super) fn damage_label(menu: &Menu) -> String {
    trainer::DamageMode::current(menu).label(menu)
}

pub(super) fn damage_active(menu: &Menu) -> bool {
    trainer::DamageMode::current(menu) != trainer::DamageMode::Normal
}

pub(super) fn damage_available() -> bool {
    trainer::DamageMode::Triple.available() || trainer::DamageMode::OneHit.available()
}

pub(super) fn step_damage(menu: &mut Menu, direction: i32) {
    let modes = trainer::DamageMode::ALL;
    let current = trainer::DamageMode::current(menu) as usize;
    let step = if direction < 0 { modes.len() - 1 } else { 1 };
    // 部分宿主只提供一种倍率时，继续保留可用档位和恢复原始伤害的操作。
    let next = (1..=modes.len())
        .map(|n| modes[(current + n * step) % modes.len()])
        .find(|&mode| mode.available())
        .expect("原始伤害始终可用");
    next.select(menu);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn confirmed_index_keeps_order_and_every_trainer_action_once() {
        trainer::with_test_link(|| {
            let mut state = v34_layout_tests::test_state(Screen::Player, Vec::new());
            state.v3.prefs.english = false;
            assert_eq!(
                tabs(false),
                [
                    "常用",
                    "警务",
                    "玩家",
                    "角色与外观",
                    "载具",
                    "小队与行动",
                    "装备与物品",
                    "移动与传送",
                    "战术目镜",
                    "世界",
                    "任务",
                    "设置与归档"
                ]
            );
            let expected: &[&[&str]] = &[
                &["", "", ""],
                &[
                    "police_support response identity end_case dismiss",
                    "wanted clear_wanted wanted_up wanted_down max_wanted police_ignore",
                    "suspect_up suspect_down lock_suspect_stars jason_profile lucia_profile",
                    "everyone_ignores no_random_police",
                ],
                &[],
                &[
                    "heal god stamina focus ragdoll esp_parry_mode open_carry",
                    "dive_shoot dive_style dive_slomo dive_trigger hostage_shield hostage_trigger prone_restored dir_movement euphoria_highfall ragdoll_demand ragdoll_trigger",
                    "stagger_proof never_drown fast_regen bulletproof fireproof explosion_proof no_fall_damage",
                    "cash bank",
                ],
                &[
                    "swap_enabled swap_lucia swap_jason swap_places",
                    "appearance_native appearance_target appearance_editor appearance_read appearance_presets appearance_save appearance_favorites appearance_recover appearance_mode clothing wardrobe lock_hat lock_glasses wet",
                    "appearance_body_editor",
                    "pick locked favorites npc_capture_current clone_near clone_me mandy",
                    "last_clone nearest jason lucia mandy_legacy",
                    "see_through hide_me",
                ],
                &[
                    "cars auto_drive nearest_vehicle flip auto_flip freeze_vehicle stop_vehicle boost repair vehicle_god nitro power",
                    "lock_doors seatbelt auto_repair refuel infinite_fuel tracker auto_spawn_tracker",
                    "engine doors lights hazards sirens neon radio_next",
                    "always_clean make_filthy invisible_vehicle",
                    "veh_strip_tracker veh_auto_strip persistent_car_save persistent_car_select persistent_set_slot persistent_car_remove",
                    "ar_gps_chevrons x3gps_smart",
                ],
                &[
                    "crew_mode crew_recruit_aim crew_recruit crew_auto_summon crew_roster crew_deploy crew_order crew_dismiss",
                    "crew_transport crew_destination crew_board crew_ride crew_takeover",
                    "crew_op_type crew_op_start crew_op_status crew_op_end",
                    "crime_native crew_account crew_invest",
                ],
                &[
                    "weapons loadouts supplies",
                    "ammo reserve refill clean_weapon no_weapon_wear",
                    "dual_wield driveby_any perfect_aim",
                    "damage super_strength fire_ammo explosive_ammo",
                ],
                &[
                    "waypoint auto_waypoint objective nearest_road go_back save_position load_position reveal_map",
                    "noclip fly forward backward up",
                    "hotel_elevator_skip",
                ],
                &[
                    "clock weather ocean slow_motion lightning",
                    "traffic pedestrians no_trains no_boats blackout",
                    "camera free_camera hide_hud night_vision thermal_vision screen_look_next",
                    "blast nuke_waypoint",
                    "open_all_doors sprint_indoors",
                ],
                &["skip skip_mission auto_skip_fail timer skip_cutscenes"],
                &["menu_theme remember language about", "", "ui_audit ui_inventory"],
                &[
                    "esp_toggle esp_scan_mode esp_cyberdeck esp_city_hack esp_city_filter esp_scanner esp_scanner_hold esp_focus_scale esp_veh_dwell esp_snap esp_anchor",
                    "esp_blackwall esp_blackwall_filter cyber_grapple grapple_fire_zip grapple_fire_dual cyber_superman superman_flight superman_grab_throw cyber_heat_vision superman_heat_fire",
                    "esp_npc_mode esp_veh_mode esp_corpses esp_cones esp_range esp_sonar esp_sonar_loot",
                    "esp_theme esp_reticle_mode esp_reticle esp_opacity esp_sys_style esp_sys_core esp_hud_notify esp_cockpit esp_wings esp_world_bar esp_clear_toast",
                ],
            ];
            for (area, expected) in expected.iter().enumerate() {
                assert_eq!(groups(area, false).len(), expected.len());
                assert_eq!(groups(area, true).len(), expected.len());
                for (group, &ids) in expected.iter().enumerate() {
                    let rows = entries(area, group, &state);
                    let actual = rows.iter().map(|item| item.id).collect::<Vec<_>>();
                    assert_eq!(
                        actual,
                        ids.split_whitespace().collect::<Vec<_>>(),
                        "{area}:{group}"
                    );
                }
            }
            let all = all(&state);
            let ids: BTreeSet<_> = all.iter().map(|item| item.id).collect();
            assert_eq!(ids.len(), all.len());
            let registered: BTreeSet<_> = all
                .iter()
                .filter_map(|item| match item.entry {
                    Entry::Trainer(id) => Some(id),
                    _ => None,
                })
                .collect();
            let source: BTreeSet<_> = include_str!("../data/trainer-police-v1.tsv")
                .lines()
                .map(|line| line.split('\t').nth(1).unwrap())
                .collect();
            let mut expected_keys = source;
            for legacy in ["no_rain", "waves_next", "flood_next"] {
                assert!(expected_keys.remove(legacy));
            }
            expected_keys.extend("sync_clock clock_restore auto_flip freeze_vehicle nearest_vehicle auto_waypoint weather_cycle weather_rain wind waves sea_level sea_restore time03 time06 time09 time15 time18 time21 sky03 sky04 sky05 sky07 sky09 sky11 sky12".split_whitespace());
            assert_eq!(registered, expected_keys);
            for item in all {
                let resolved = lookup(&state, item.id).unwrap();
                assert_eq!(resolved.entry, item.entry);
                assert!(!resolved.label.is_empty());
                assert!(!resolved.alias.is_empty());
                assert_eq!(
                    resolved.folder,
                    !children(item.id, &state).is_empty()
                        || matches!(
                            item.id,
                            "ui_audit"
                                | "appearance_native" | "crime_native"
                                | "ui_inventory"
                                | "appearance_presets"
                                | "appearance_editor" | "appearance_body_editor"
                                | "appearance_favorites"
                                | "crew_roster"
                                | "crew_recruit"
                                | "crew_deploy"
                                | "crew_order"
                                | "crew_dismiss"
                                | "crew_invest"
                        )
                );
                if let Some(key) = shortcuts::id(&state, item.entry) {
                    assert_eq!(shortcuts::resolve(&state, &key), Some(item.entry));
                }
            }
            state.v3.prefs.english = true;
            assert_eq!(lookup(&state, "god").unwrap().label, "God mode");
            assert!(lookup(&state, "god").unwrap().alias.contains("玩家无敌"));
        });
    }

    #[test]
    fn live_catalogs_and_synthetic_pages_preserve_their_entry_routes() {
        let mut state = v34_layout_tests::test_state(Screen::Player, Vec::new());
        for (id, expected) in [
            ("cars", Entry::Open(ExtraPage::VehicleCatalog)),
            ("weapons", Entry::Open(ExtraPage::NamedWeapons)),
            ("supplies", E(Choice::Open(ADD_ITEMS))),
            ("loadouts", Entry::Open(ExtraPage::Loadouts)),
            ("wardrobe", Entry::Open(ExtraPage::ModelLooks)),
            ("clothing", Entry::Open(ExtraPage::Clothing)),
            ("favorites", Entry::Open(ExtraPage::NpcHistory)),
            ("bank", Entry::Open(ExtraPage::Checking)),
            ("mandy_outfits", E(Choice::Open(Screen::MandyOutfits))),
            ("about", E(Choice::Open(Screen::Credits))),
        ] {
            let item = lookup(&state, id).unwrap();
            assert_eq!(item.entry, expected);
            assert!(!item.folder);
        }
        for (id, expected) in [
            (
                "wet",
                ["wet_all", "wet_skin", "wet_hair", "wet_clothes", "dry_off"].as_slice(),
            ),
            ("hour", ["time_forward", "time_back"].as_slice()),
            (
                "clock",
                ["sync_clock", "freeze_time", "tod", "hour", "clock_restore"].as_slice(),
            ),
            (
                "tod",
                [
                    "midnight", "time03", "time06", "time09", "noon", "time15", "time18", "time21",
                ]
                .as_slice(),
            ),
            (
                "weather",
                [
                    "sky_type",
                    "weather_hold",
                    "weather_cycle",
                    "no_rain",
                    "wind",
                    "season",
                    "automatic",
                ]
                .as_slice(),
            ),
            (
                "sky_type",
                [
                    "clear",
                    "cloudy",
                    "sky03",
                    "sky04",
                    "sky07",
                    "sky05",
                    "fog",
                    "rain",
                    "sky09",
                    "storm",
                    "sky11",
                    "sky12",
                    "weather_prev",
                    "weather_next",
                ]
                .as_slice(),
            ),
            (
                "ocean",
                ["waves_next", "flood_next", "sea_restore"].as_slice(),
            ),
        ] {
            let child_ids: Vec<_> = children(id, &state).iter().map(|item| item.id).collect();
            assert_eq!(child_ids, expected);
        }
        assert!(lookup(&state, "places").is_none());
        state.places = vec![Place {
            category: "市区".into(),
            name: "广场".into(),
            at: [0., 0., 10.],
        }];
        state.categories = categories(&state.places);
        assert_eq!(
            entries(TRAVEL, 0, &state).last().unwrap().entry,
            E(Choice::Open(Screen::Categories))
        );
    }

    #[test]
    fn damage_selector_cycles_and_both_old_shortcuts_stay_addressable() {
        trainer::with_test_link(|| {
            let mut state = v34_layout_tests::test_state(Screen::Player, Vec::new());
            state.v3.trainer = trainer::TrainerMenu::default();
            state.v3.prefs.english = false;
            assert!(damage_available());
            assert!(!damage_active(&state.v3));
            assert_eq!(damage_label(&state.v3), "原始");
            for (step, expected) in [
                (1, "三倍伤害"),
                (1, "一击重伤"),
                (1, "原始"),
                (-1, "一击重伤"),
                (-1, "三倍伤害"),
            ] {
                step_damage(&mut state.v3, step);
                assert_eq!(damage_label(&state.v3), expected);
                assert_eq!(damage_active(&state.v3), expected != "原始");
            }
            for (key, id, expected) in [
                ("trainer.more_damage", "more_damage", true),
                ("trainer.one_hit_kill", "one_hit_kill", false),
            ] {
                let entry = lookup(&state, id).unwrap().entry;
                assert_eq!(shortcuts::resolve(&state, key), Some(entry));
                assert_eq!(trainer::requested(&state.v3, entry), Some(expected));
            }
        });
    }
}
