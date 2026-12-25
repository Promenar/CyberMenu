//! 主角个人系统（NEURAL OS // 个人系统中枢）45 项持久化协议目录与 Menu 通知世界观转译器。
//! 将 Menu 持久化功能全面转化为游戏世界观内的个人系统协议与权限觉醒播报，零“修改器/外挂”违和感。

pub(crate) const PROTOCOL_COUNT: usize = 57;

pub(crate) const BUS_BIO: u8 = 0; // 生物力场 BIO (18 项)
pub(crate) const BUS_ARM: u8 = 1; // 武装超频 ARM (12 项)
pub(crate) const BUS_LAW: u8 = 2; // 司法豁免 LAW (6 项)
pub(crate) const BUS_VEH: u8 = 3; // 座驾矩阵 VEH (13 项)
pub(crate) const BUS_TIM: u8 = 4; // 时空锚点 TIM (8 项)

// 通用系统通知图标 ID（70..80 供单次动作与 v5 城市黑客/快传/车库/义体播报使用，0..56 与 57 项协议一一对应）
pub(crate) const ICON_SYS_GENERIC: u8 = 70;
pub(crate) const ICON_SYS_TELEPORT: u8 = 71;
pub(crate) const ICON_SYS_HEAL: u8 = 72;
pub(crate) const ICON_SYS_SONAR: u8 = 73;
pub(crate) const ICON_SYS_MOLECULAR: u8 = 74;
pub(crate) const ICON_SYS_BLACKWALL: u8 = 75;
pub(crate) const ICON_SYS_HACK: u8 = 76;
pub(crate) const ICON_SYS_AIM: u8 = 77;
pub(crate) const ICON_SYS_PARRY: u8 = 78;
pub(crate) const ICON_SYS_WARP: u8 = 79;
pub(crate) const ICON_SYS_WARN: u8 = 80;
pub(crate) const ICON_SYS_VCPD_CREST: u8 = 19; // 与 wanted 共享 VCPD 金蓝警徽

// 协议位索引常量（与 `PROTOCOLS` 数组顺序严格 1:1 对齐）
pub(crate) const BIT_GOD: usize = 0;
pub(crate) const BIT_BULLETPROOF: usize = 1;
pub(crate) const BIT_FIREPROOF: usize = 2;
pub(crate) const BIT_EXPLOSION_PROOF: usize = 3;
pub(crate) const BIT_NO_FALL: usize = 4;
pub(crate) const BIT_STAGGER_PROOF: usize = 5;
pub(crate) const BIT_NEVER_DROWN: usize = 6;
pub(crate) const BIT_FAST_REGEN: usize = 7;
pub(crate) const BIT_NO_RAGDOLL: usize = 8;
pub(crate) const BIT_STAMINA: usize = 9;

pub(crate) const BIT_AMMO: usize = 10;
pub(crate) const BIT_INF_RESERVE: usize = 11;
pub(crate) const BIT_FOCUS: usize = 12;
pub(crate) const BIT_ONE_HIT: usize = 13;
pub(crate) const BIT_MORE_DAMAGE: usize = 14;
pub(crate) const BIT_FIRE_AMMO: usize = 15;
pub(crate) const BIT_EXPLOSIVE_AMMO: usize = 16;
pub(crate) const BIT_SUPER_STRENGTH: usize = 17;
pub(crate) const BIT_NO_WEAPON_WEAR: usize = 18;

pub(crate) const BIT_WANTED: usize = 19;
pub(crate) const BIT_POLICE_IGNORE: usize = 20;
pub(crate) const BIT_EVERYONE_IGNORES: usize = 21;
pub(crate) const BIT_HIDE_ME: usize = 22;
pub(crate) const BIT_POLICE_ID: usize = 23;

pub(crate) const BIT_VEH_GOD: usize = 24;
pub(crate) const BIT_NITRO: usize = 25;
pub(crate) const BIT_AUTO_REPAIR: usize = 26;
pub(crate) const BIT_ALWAYS_CLEAN: usize = 27;
pub(crate) const BIT_INF_FUEL: usize = 28;
pub(crate) const BIT_SEATBELT: usize = 29;
pub(crate) const BIT_AUTO_FLIP: usize = 30;
pub(crate) const BIT_NOCLIP: usize = 31;
pub(crate) const BIT_FLY: usize = 32;

pub(crate) const BIT_FREEZE_TIME: usize = 33;
pub(crate) const BIT_SYNC_CLOCK: usize = 34;
pub(crate) const BIT_FREEZE_MISSION: usize = 35;
pub(crate) const BIT_WEATHER_HOLD: usize = 36;
pub(crate) const BIT_NO_RAIN: usize = 37;
pub(crate) const BIT_SLOW_MO: usize = 38;
// CyberMenu v5.0 Phase 1 新增 6 项协议（39..45）
pub(crate) const BIT_OPEN_CARRY: usize = 39;
pub(crate) const BIT_OPEN_ALL_DOORS: usize = 40;
pub(crate) const BIT_SPRINT_INDOORS: usize = 41;
pub(crate) const BIT_AR_GPS: usize = 42;
pub(crate) const BIT_X3GPS: usize = 43;
pub(crate) const BIT_CITY_HACK: usize = 44;
// CyberMenu v5.0 Phases 2-4 新增 12 项协议（45..57）
pub(crate) const BIT_AUTO_STRIP_TRACKER: usize = 45;
pub(crate) const BIT_DUAL_WIELD: usize = 46;
pub(crate) const BIT_DRIVEBY_ANY: usize = 47;
pub(crate) const BIT_PERFECT_AIM: usize = 48;
pub(crate) const BIT_DIVE_SHOOT: usize = 49;
pub(crate) const BIT_HOSTAGE_SHIELD: usize = 50;
pub(crate) const BIT_PRONE_RESTORED: usize = 51;
pub(crate) const BIT_DIR_MOVEMENT: usize = 52;
pub(crate) const BIT_EUPHORIA_HIGHFALL: usize = 53;
pub(crate) const BIT_RAGDOLL_DEMAND: usize = 54;
pub(crate) const BIT_CYBER_GRAPPLE: usize = 55;
pub(crate) const BIT_CYBER_SUPERMAN: usize = 56;

#[derive(Clone, Copy, Debug)]
pub(crate) struct ProtocolSpec {
    pub bus: u8,
    pub rgb: [u8; 3],
    pub name_zh: &'static str,
    pub name_en: &'static str,
    pub lore_on_zh: &'static str,
    pub sub_on_zh: &'static str,
    pub lore_on_en: &'static str,
    pub sub_on_en: &'static str,
}

pub(crate) fn bus_tag(bus: u8, english: bool) -> &'static str {
    match (bus, english) {
        (BUS_BIO, false) => "BIO-FIELD // 生存协议",
        (BUS_BIO, true) => "BIO-FIELD // SURVIVAL",
        (BUS_ARM, false) => "ARMORY // 武装协议",
        (BUS_ARM, true) => "ARMORY // OVERCLOCK",
        (BUS_LAW, false) => "VCPD CLEARANCE // 司法权限",
        (BUS_LAW, true) => "VCPD CLEARANCE // IMMUNITY",
        (BUS_VEH, false) => "CHASSIS // 机动协议",
        (BUS_VEH, true) => "CHASSIS // MOBILITY",
        (_, false) => "CHRONOS // 时空协议",
        (_, true) => "CHRONOS // TEMPORAL",
    }
}

pub(crate) const PROTOCOLS: [ProtocolSpec; PROTOCOL_COUNT] = [
    // ===== 生物力场 BIO (0..10) =====
    ProtocolSpec {
        bus: BUS_BIO,
        rgb: [75, 240, 168],
        name_zh: "绝对生物力场",
        name_en: "Absolute Bio-Field",
        lore_on_zh: "绝对生物力场 · 已覆写躯体",
        sub_on_zh: "纳米力场包裹全身 · 常规物理与致命损伤免疫",
        lore_on_en: "BIO-FIELD // OVERRIDE ACTIVE",
        sub_on_en: "Full-body nano-shield online — lethal trauma negated",
    },
    ProtocolSpec {
        bus: BUS_BIO,
        rgb: [75, 240, 168],
        name_zh: "表皮防弹纤维",
        name_en: "Subdermal Ballistic Weave",
        lore_on_zh: "表皮防弹纤维 · 已激活",
        sub_on_zh: "皮下凯夫拉微网展开 · 动能弹丸全面偏转",
        lore_on_en: "BALLISTIC WEAVE // ENGAGED",
        sub_on_en: "Subdermal Kevlar lattice deflecting kinetic projectiles",
    },
    ProtocolSpec {
        bus: BUS_BIO,
        rgb: [88, 232, 176],
        name_zh: "热能隔绝涂层",
        name_en: "Thermal Barrier Coating",
        lore_on_zh: "热能隔绝涂层 · 已覆盖",
        sub_on_zh: "体表高温阻断屏障上线 · 火焰灼烧免疫",
        lore_on_en: "THERMAL BARRIER // ONLINE",
        sub_on_en: "Surface heat-rejection layer active — fire immune",
    },
    ProtocolSpec {
        bus: BUS_BIO,
        rgb: [75, 240, 168],
        name_zh: "冲击波吸收矩阵",
        name_en: "Blast Damping Matrix",
        lore_on_zh: "冲击波吸收矩阵 · 已就绪",
        sub_on_zh: "震荡阻尼协议生效 · 爆轰冲击全面抵消",
        lore_on_en: "BLAST DAMPING // ARMED",
        sub_on_en: "Shockwave attenuation matrix absorbing concussive force",
    },
    ProtocolSpec {
        bus: BUS_BIO,
        rgb: [94, 240, 180],
        name_zh: "微重力缓冲着陆",
        name_en: "Micro-G Impact Damper",
        lore_on_zh: "微重力缓冲着陆 · 已锁定",
        sub_on_zh: "骨骼动能卸力协议生效 · 高空坠落无伤",
        lore_on_en: "MICRO-G LANDING // LOCKED",
        sub_on_en: "Skeletal impact dissipation online — zero fall damage",
    },
    ProtocolSpec {
        bus: BUS_BIO,
        rgb: [77, 232, 164],
        name_zh: "陀螺仪姿态稳控",
        name_en: "Gyro Posture Stabilizer",
        lore_on_zh: "陀螺仪姿态稳控 · 已介入",
        sub_on_zh: "神经平衡锁同步 · 免疫重击与碰撞硬直",
        lore_on_en: "GYRO STABILIZER // SYNCED",
        sub_on_en: "Neural balance lock active — stagger & flinch immune",
    },
    ProtocolSpec {
        bus: BUS_BIO,
        rgb: [94, 232, 200],
        name_zh: "闭环水下供氧",
        name_en: "Closed-Loop Rebreather",
        lore_on_zh: "闭环水下供氧 · 已接管",
        sub_on_zh: "血液微氧循环启动 · 深水潜行无限呼吸",
        lore_on_en: "AQUA REBREATHER // ACTIVE",
        sub_on_en: "Blood-oxygen micro-loop online — unlimited dive time",
    },
    ProtocolSpec {
        bus: BUS_BIO,
        rgb: [75, 240, 168],
        name_zh: "纳米细胞极速再生",
        name_en: "Nano-Cell Rapid Regen",
        lore_on_zh: "纳米细胞再生 · 800% 超频",
        sub_on_zh: "组织修复工蜂全面注入 · 创伤瞬时愈合",
        lore_on_en: "NANO REGEN // 800% OVERCLOCK",
        sub_on_en: "Cellular repair swarms active — rapid tissue recovery",
    },
    ProtocolSpec {
        bus: BUS_BIO,
        rgb: [86, 232, 184],
        name_zh: "外骨骼重心锚定",
        name_en: "Exo-Frame Center Anchor",
        lore_on_zh: "外骨骼重心锚定 · 已锁死",
        sub_on_zh: "躯干刚性姿态保护生效 · 抵御击飞失衡",
        lore_on_en: "EXO-ANCHOR // RIGID LOCK",
        sub_on_en: "Kinetic balance stabilizer preventing knockdown ragdoll",
    },
    ProtocolSpec {
        bus: BUS_BIO,
        rgb: [94, 240, 168],
        name_zh: "肾上腺素无限循环",
        name_en: "Adrenaline Closed-Loop",
        lore_on_zh: "肾上腺素无限循环 · 阈限解除",
        sub_on_zh: "生物体能电闭环供给 · 冲刺搏击零衰减",
        lore_on_en: "ADRENALINE LOOP // UNBOUND",
        sub_on_en: "Metabolic stamina feedback active — zero fatigue decay",
    },
    // ===== 武装超频 ARM (10..19) =====
    ProtocolSpec {
        bus: BUS_ARM,
        rgb: [255, 110, 90],
        name_zh: "弹仓相位供弹",
        name_en: "Phase-Linked Magazine",
        lore_on_zh: "弹仓相位供弹 · 免装填上线",
        sub_on_zh: "亚空间弹药同步链路接通 · 连续射击零消耗",
        lore_on_en: "PHASE FEED // NO-RELOAD LIVE",
        sub_on_en: "Subspace magazine link active — zero clip consumption",
    },
    ProtocolSpec {
        bus: BUS_ARM,
        rgb: [255, 125, 102],
        name_zh: "战术弹药库直连",
        name_en: "Armory Reserve Uplink",
        lore_on_zh: "战术弹药库直连 · 补给常驻",
        sub_on_zh: "随身备弹量子同步补给 · 弹药储量无限",
        lore_on_en: "ARMORY UPLINK // FULL RESERVE",
        sub_on_en: "Continuous reserve ammunition telemetry synchronized",
    },
    ProtocolSpec {
        bus: BUS_ARM,
        rgb: [255, 138, 92],
        name_zh: "斯安威斯坦神经超频",
        name_en: "Neural Focus Overclock",
        lore_on_zh: "斯安威斯坦超频 · 专注无尽",
        sub_on_zh: "视觉中枢时钟倍频展开 · 专注槽永不枯竭",
        lore_on_en: "NEURAL OVERCLOCK // FOCUS MAX",
        sub_on_en: "Optic-cortex clock sustained — unlimited focus pool",
    },
    ProtocolSpec {
        bus: BUS_ARM,
        rgb: [255, 66, 90],
        name_zh: "弱点必杀演算",
        name_en: "Lethal Vector Solver",
        lore_on_zh: "弱点必杀演算 · 致命穿透",
        sub_on_zh: "终端弹道破坏力百倍增幅 · 单发击穿目标",
        lore_on_en: "LETHAL SOLVER // 100× IMPACT",
        sub_on_en: "Terminal ballistic amplification online — instant takedown",
    },
    ProtocolSpec {
        bus: BUS_ARM,
        rgb: [255, 92, 114],
        name_zh: "动能过载增幅",
        name_en: "Kinetic Overdrive ×3",
        lore_on_zh: "动能过载增幅 · ×300% 激活",
        sub_on_zh: "枪械动能输出三倍超载 · 全面压制火力",
        lore_on_en: "KINETIC OVERDRIVE // 300%",
        sub_on_en: "Weapon muzzle energy tripled across active loadout",
    },
    ProtocolSpec {
        bus: BUS_ARM,
        rgb: [255, 142, 60],
        name_zh: "白磷引燃弹芯",
        name_en: "Thermite Incendiary Core",
        lore_on_zh: "白磷引燃弹芯 · 实时覆膜",
        sub_on_zh: "弹头出膛自动附着高热引燃剂 · 命中即燃",
        lore_on_en: "THERMITE CORE // COATING LIVE",
        sub_on_en: "Incendiary payload bound to outgoing rounds",
    },
    ProtocolSpec {
        bus: BUS_ARM,
        rgb: [255, 66, 90],
        name_zh: "微装药高爆弹头",
        name_en: "Micro-HE Warheads",
        lore_on_zh: "微装药高爆弹头 · 装填完毕",
        sub_on_zh: "弹丸触碰即刻引爆定向破片 · 毁伤半径倍增",
        lore_on_en: "MICRO-HE ROUNDS // LOADED",
        sub_on_en: "Impact detonation micro-charges active on all firearms",
    },
    ProtocolSpec {
        bus: BUS_ARM,
        rgb: [255, 100, 116],
        name_zh: "大猩猩臂液压超载",
        name_en: "Hydraulic Melee Surge",
        lore_on_zh: "大猩猩臂液压超载 · 已注入",
        sub_on_zh: "近战爆发力场全功率释放 · 重击直接击飞目标",
        lore_on_en: "HYDRAULIC SURGE // FULL POWER",
        sub_on_en: "Close-quarters kinetic actuators primed for launch hits",
    },
    ProtocolSpec {
        bus: BUS_ARM,
        rgb: [255, 156, 130],
        name_zh: "疏尘纳米枪械镀膜",
        name_en: "Hydrophobic Nano-Coat",
        lore_on_zh: "纳米枪械镀膜 · 持久洁净",
        sub_on_zh: "枪身自洁涂层常驻 · 免疫硝烟泥污与锈蚀",
        lore_on_en: "WEAPON NANO-COAT // SEALED",
        sub_on_en: "Self-cleaning barrel film repelling soot, mud, and rust",
    },
    // ===== 司法豁免 LAW (19..24) =====
    ProtocolSpec {
        bus: BUS_LAW,
        rgb: [77, 184, 255],
        name_zh: "VCPD 执法豁免权",
        name_en: "VCPD Enforcement Immunity",
        lore_on_zh: "已获得 VCPD 执法豁免权",
        sub_on_zh: "雷奥尼达警务白名单已覆写 · 全辖区执法响应自动豁免",
        lore_on_en: "VCPD ENFORCEMENT IMMUNITY GRANTED",
        sub_on_en: "Leonida precinct whitelist overridden — dispatch suppressed",
    },
    ProtocolSpec {
        bus: BUS_LAW,
        rgb: [92, 194, 255],
        name_zh: "警务调度盲区伪装",
        name_en: "Precinct Blind-Spot Spoof",
        lore_on_zh: "警务调度盲区 · 信号已抹除",
        sub_on_zh: "VCPD 指挥终端已屏蔽宿主生物特征",
        lore_on_en: "DISPATCH BLIND-SPOT // ACTIVE",
        sub_on_en: "Host biometric signature scrubbed from VCPD dispatch",
    },
    ProtocolSpec {
        bus: BUS_LAW,
        rgb: [130, 158, 255],
        name_zh: "存在感认知滤网",
        name_en: "Cognitive Presence Filter",
        lore_on_zh: "认知滤网展开 · 存在感抹除",
        sub_on_zh: "周边人群与执勤单位自动忽略宿主行踪",
        lore_on_en: "COGNITIVE FILTER // ENGAGED",
        sub_on_en: "Surrounding civs & units bypassing host presence",
    },
    ProtocolSpec {
        bus: BUS_LAW,
        rgb: [163, 140, 255],
        name_zh: "光学迷彩隐匿场",
        name_en: "Optical Camo Shroud",
        lore_on_zh: "光学迷彩隐匿场 · 感知脱离",
        sub_on_zh: "折射力场覆盖全身 · 常规目视探测完全失效",
        lore_on_en: "OPTICAL SHROUD // GHOST MODE",
        sub_on_en: "Refractive field online — visual detection bypassed",
    },
    ProtocolSpec {
        bus: BUS_LAW,
        rgb: [77, 184, 255],
        name_zh: "VCPD 加密警籍认证",
        name_en: "VCPD Officer Credentials",
        lore_on_zh: "VCPD 加密警籍 · 认证通过",
        sub_on_zh: "已植入雷奥尼达正式警官密钥 · 执法身份生效",
        lore_on_en: "VCPD OFFICER KEY // VERIFIED",
        sub_on_en: "Encrypted Leonida law-enforcement credentials active",
    },
    // ===== 座驾矩阵 VEH (24..33) =====
    ProtocolSpec {
        bus: BUS_VEH,
        rgb: [66, 227, 255],
        name_zh: "座驾纳米装甲覆膜",
        name_en: "Chassis Nano-Armor",
        lore_on_zh: "座驾纳米装甲 · 全面覆膜",
        sub_on_zh: "当前载具骨架粒子强化 · 免疫撞击弹火与爆轰",
        lore_on_en: "CHASSIS ARMOR // FULL SEAL",
        sub_on_en: "Active vehicle reinforced against impact, fire & blast",
    },
    ProtocolSpec {
        bus: BUS_VEH,
        rgb: [255, 190, 59],
        name_zh: "过载涡轮无限推进",
        name_en: "Infinite Overdrive Nitrous",
        lore_on_zh: "过载涡轮推进 · 闭环循环",
        sub_on_zh: "高能推进剂再生回路接通 · 极速爆发无上限",
        lore_on_en: "TURBO NITROUS // CLOSED LOOP",
        sub_on_en: "Propellant regeneration circuit online — unlimited boost",
    },
    ProtocolSpec {
        bus: BUS_VEH,
        rgb: [76, 232, 255],
        name_zh: "车载纳米自愈工蜂",
        name_en: "Auto-Repair Nano-Swarm",
        lore_on_zh: "车载自愈工蜂 · 自动驻场",
        sub_on_zh: "车身划痕与结构损伤实时纳米焊接修复",
        lore_on_en: "CHASSIS AUTO-HEAL // STANDBY",
        sub_on_en: "Micro-welding swarm restoring body & engine integrity",
    },
    ProtocolSpec {
        bus: BUS_VEH,
        rgb: [110, 238, 255],
        name_zh: "车体斥污离子膜",
        name_en: "Ionic Repellent Finish",
        lore_on_zh: "车体斥污离子膜 · 恒久崭新",
        sub_on_zh: "静电场自动排斥泥水灰尘 · 保持出厂光泽",
        lore_on_en: "IONIC FINISH // SHOWROOM SEAL",
        sub_on_en: "Electrostatic shell repelling mud, dust & debris",
    },
    ProtocolSpec {
        bus: BUS_VEH,
        rgb: [66, 227, 255],
        name_zh: "微核闭环供能核心",
        name_en: "Micro-Core Fuel Cell",
        lore_on_zh: "微核闭环供能 · 能源满载",
        sub_on_zh: "座驾燃料槽永久维持 100% 满额输出",
        lore_on_en: "MICRO-CORE CELL // 100% FULL",
        sub_on_en: "Closed-loop energy core sustaining infinite fuel",
    },
    ProtocolSpec {
        bus: BUS_VEH,
        rgb: [88, 216, 255],
        name_zh: "磁吸座舱拘束力场",
        name_en: "Mag-Lock Cabin Harness",
        lore_on_zh: "磁吸座舱拘束 · 碰撞锁定",
        sub_on_zh: "极限撞击瞬间激活磁力束缚 · 杜绝甩出车外",
        lore_on_en: "MAG-LOCK HARNESS // ARMED",
        sub_on_en: "Crash inertia clamps engaged — zero cabin ejection",
    },
    ProtocolSpec {
        bus: BUS_VEH,
        rgb: [66, 227, 255],
        name_zh: "车载陀螺自稳回正",
        name_en: "Gyro Auto-Righting Thrusters",
        lore_on_zh: "车载陀螺自稳 · 姿态托管",
        sub_on_zh: "侧翻倒扣 2 秒内自动矢量推力回正车身",
        lore_on_en: "GYRO RIGHTING // ARMED",
        sub_on_en: "Rollover recovery thrusters stabilizing chassis upright",
    },
    ProtocolSpec {
        bus: BUS_VEH,
        rgb: [199, 125, 255],
        name_zh: "量子相位穿透协议",
        name_en: "Quantum Phase Shift",
        lore_on_zh: "量子相位穿透 · 实体束缚解除",
        sub_on_zh: "分子碰撞判定已解除 · 自由穿行建筑与地形",
        lore_on_en: "QUANTUM PHASE // NOCLIP LIVE",
        sub_on_en: "Molecular collision decoupled — free spatial transit",
    },
    ProtocolSpec {
        bus: BUS_VEH,
        rgb: [110, 231, 255],
        name_zh: "反重力矢量悬浮",
        name_en: "Anti-Grav Vector Flight",
        lore_on_zh: "反重力矢量悬浮 · 立体机动",
        sub_on_zh: "局域重力场屏蔽 · 解锁自由三维浮空移动",
        lore_on_en: "ANTI-GRAV FLIGHT // ENGAGED",
        sub_on_en: "Local gravity damped — 3D aerial mobility unlocked",
    },
    // ===== 时空锚点 TIM (33..39) =====
    ProtocolSpec {
        bus: BUS_TIM,
        rgb: [255, 210, 90],
        name_zh: "局部时停锚点",
        name_en: "Chronos Time Anchor",
        lore_on_zh: "局部时停锚点 · 光阴已定格",
        sub_on_zh: "当前世界昼夜流逝已被系统锁定 · 天色静止",
        lore_on_en: "CHRONOS ANCHOR // CLOCK FROZEN",
        sub_on_en: "World day-night cycle suspended at current solar mark",
    },
    ProtocolSpec {
        bus: BUS_TIM,
        rgb: [255, 223, 120],
        name_zh: "现实维度时钟同步",
        name_en: "Real-Time Dimension Sync",
        lore_on_zh: "现实维度时钟 · 同步接轨",
        sub_on_zh: "当前世界昼夜时刻已与现实本机时间对齐",
        lore_on_en: "DIMENSION CLOCK // REALTIME SYNC",
        sub_on_en: "In-world solar time locked to host system clock",
    },
    ProtocolSpec {
        bus: BUS_TIM,
        rgb: [255, 198, 74],
        name_zh: "因果倒计时锁定",
        name_en: "Causal Mission Timer Lock",
        lore_on_zh: "因果倒计时 · 已被系统冻结",
        sub_on_zh: "当前行动时限暂停流逝 · 从容掌控节奏",
        lore_on_en: "CAUSAL LOCK // TIMER SUSPENDED",
        sub_on_en: "Active operation countdown paused indefinitely",
    },
    ProtocolSpec {
        bus: BUS_TIM,
        rgb: [255, 210, 90],
        name_zh: "气象矩阵锚定",
        name_en: "Atmospheric Matrix Lock",
        lore_on_zh: "气象矩阵锚定 · 天象锁定",
        sub_on_zh: "局域大气环流已稳定维持当前天气态",
        lore_on_en: "WEATHER MATRIX // HELD",
        sub_on_en: "Local atmospheric circulation fixed to target preset",
    },
    ProtocolSpec {
        bus: BUS_TIM,
        rgb: [255, 224, 130],
        name_zh: "晴空电离驱云场",
        name_en: "Ionized Clear-Sky Field",
        lore_on_zh: "晴空电离场 · 降水云层驱离",
        sub_on_zh: "头顶空域持续维持晴朗干燥环境",
        lore_on_en: "CLEAR-SKY FIELD // DRY AIRSPACE",
        sub_on_en: "Precipitation fronts dispersed above active sector",
    },
    ProtocolSpec {
        bus: BUS_TIM,
        rgb: [183, 140, 255],
        name_zh: "神经时间膨胀 0.4×",
        name_en: "Neural Time Dilation 0.4×",
        lore_on_zh: "神经时间膨胀 · 0.4× 展开",
        sub_on_zh: "主观意识流速 2.5 倍加速 · 掌控战局每一帧",
        lore_on_en: "TIME DILATION // 0.4× FIELD",
        sub_on_en: "Perceptual frame rate accelerated 2.5× across sector",
    },
    // ===== CyberMenu v5.0 Phase 1 扩展协议 (39..45) =====
    ProtocolSpec {
        bus: BUS_LAW,
        rgb: [92, 224, 255],
        name_zh: "合法持枪豁免协议",
        name_en: "Open Carry Exemption",
        lore_on_zh: "合法持枪豁免 · 和平态生效",
        sub_on_zh: "和平持枪不触发恐慌与一星报警 · 开火瞄准即自动恢复常规执法",
        lore_on_en: "OPEN CARRY // PEACEFUL EXEMPTION",
        sub_on_en: "Non-hostile carry ignored by civs & police — reverts on hostile action",
    },
    ProtocolSpec {
        bus: BUS_TIM,
        rgb: [76, 232, 188],
        name_zh: "全域门禁覆盖协议",
        name_en: "Universal Door Override",
        lore_on_zh: "全域门禁覆盖 · 室内通道解封",
        sub_on_zh: "周边封锁门与未开放室内空间已实时解锁 · 关闭自动还原",
        lore_on_en: "ACCESS OVERRIDE // ALL DOORS OPEN",
        sub_on_en: "Nearby locked doors & sealed interiors unlocked cleanly",
    },
    ProtocolSpec {
        bus: BUS_BIO,
        rgb: [94, 240, 168],
        name_zh: "室内动能解限协议",
        name_en: "Indoor Kinetic Uncap",
        lore_on_zh: "室内动能解限 · 全速奔跑就绪",
        sub_on_zh: "安全屋与建筑内部步速限制已解除 · 自由冲刺无阻",
        lore_on_en: "KINETIC UNCAP // INDOOR SPRINT",
        sub_on_en: "Indoor & safehouse locomotion speed caps lifted",
    },
    ProtocolSpec {
        bus: BUS_VEH,
        rgb: [66, 227, 255],
        name_zh: "AR 路面导引投影",
        name_en: "AR Roadway Nav Projection",
        lore_on_zh: "AR 路面导航 · 全息箭头已投影",
        sub_on_zh: "3D 透视发光路标沿 GPS 路径实时铺展 · 急弯提前预警",
        lore_on_en: "AR NAVIGATION // CHEVRONS ONLINE",
        sub_on_en: "Perspective glowing road arrows synced with GPS route",
    },
    ProtocolSpec {
        bus: BUS_VEH,
        rgb: [110, 238, 255],
        name_zh: "智能全向最短寻路",
        name_en: "Smart Omni-Route GPS",
        lore_on_zh: "x3GPS 寻路 · 逆行捷径已启用",
        sub_on_zh: "导航引擎自动规划无视单行线的最短驾驶路线",
        lore_on_en: "x3GPS // OMNI-DIRECTIONAL ROUTE",
        sub_on_en: "Navigation solver plotting shortest paths ignoring one-way rules",
    },
    ProtocolSpec {
        bus: BUS_TIM,
        rgb: [204, 118, 255],
        name_zh: "城市设施网联入侵",
        name_en: "City Grid Intrusion",
        lore_on_zh: "城市网联入侵 · 设施节点已接入",
        sub_on_zh: "义眼自动识别 CCTV 探头、ATM 终端、警报面板与路人电子钱包",
        lore_on_en: "CITY GRID // PATCHBAY LINKED",
        sub_on_en: "Optic scan linked to CCTV, ATMs, alarms & civilian e-wallets",
    },
    // ===== v5.0 Phases 2-4 新增 12 项协议 (45..56) =====
    ProtocolSpec {
        bus: BUS_VEH,
        rgb: [76, 232, 255],
        name_zh: "载具信标自动剥离",
        name_en: "Auto-Tracker Purger",
        lore_on_zh: "信标净洗协议 · 上车自动解绑追踪",
        sub_on_zh: "进入陌生载具自动静默清除防盗追踪器、警报与失窃标记",
        lore_on_en: "CHASSIS CLEANSE // AUTO-STRIP ON",
        sub_on_en: "Anti-theft trackers & alarms automatically purged upon boarding",
    },
    ProtocolSpec {
        bus: BUS_ARM,
        rgb: [255, 118, 86],
        name_zh: "双臂同步火力矩阵",
        name_en: "Akimbo Dual-Wield Link",
        lore_on_zh: "双持神经同步 · 左手实弹副武器上线",
        sub_on_zh: "左手挂载独立 3D 副武器并与主手同步瞄准倾泻火力",
        lore_on_en: "AKIMBO MATRIX // DUAL WIELD ONLINE",
        sub_on_en: "Left-hand 3D sidearm synchronized with primary trigger",
    },
    ProtocolSpec {
        bus: BUS_ARM,
        rgb: [255, 92, 114],
        name_zh: "车载全武器射界解禁",
        name_en: "All-Weapon Drive-By",
        lore_on_zh: "车载重火力协议 · 全武器车窗开火就绪",
        sub_on_zh: "驾驶与乘车状态全面解锁步枪、霰弹、狙击与重武射击",
        lore_on_en: "DRIVE-BY UNCAP // HEAVY ARMS READY",
        sub_on_en: "Full arsenal vehicle firing unlocked for operator",
    },
    ProtocolSpec {
        bus: BUS_ARM,
        rgb: [255, 190, 61],
        name_zh: "弹道零散布火控稳定",
        name_en: "Zero-Spread Ballistic Lock",
        lore_on_zh: "火控零散布 · 弹道偏差全面归零",
        sub_on_zh: "消除腰射、移动与连发随机散布 · 仅对主角生效",
        lore_on_en: "BALLISTIC LOCK // PERFECT AIM",
        sub_on_en: "Random firearm dispersion negated for operator only",
    },
    ProtocolSpec {
        bus: BUS_BIO,
        rgb: [66, 227, 255],
        name_zh: "神经飞扑慢镜机动",
        name_en: "Shootdodge Reflex Engine",
        lore_on_zh: "飞扑慢镜协议 · 360° 空中射击就绪",
        sub_on_zh: "支持全向飞扑与战术翻滚 · 0.35s 闪避无敌帧与子弹时间联动",
        lore_on_en: "SHOOTDODGE // REFLEX DIVE ARMED",
        sub_on_en: "Omnidirectional bullet-time dive & 360° firing ready",
    },
    ProtocolSpec {
        bus: BUS_BIO,
        rgb: [255, 190, 61],
        name_zh: "近战人质护盾战术",
        name_en: "Tactical Human Shield",
        lore_on_zh: "人肉盾牌协议 · 近身挟持战术激活",
        sub_on_zh: "可随时挟持近距目标吸收火力并执行推扔、敲晕或近距处决",
        lore_on_en: "HUMAN SHIELD // TACTICAL GRAB ARMED",
        sub_on_en: "Close-quarters shield capture & finisher suite active",
    },
    ProtocolSpec {
        bus: BUS_BIO,
        rgb: [94, 240, 168],
        name_zh: "原生卧倒潜行姿态",
        name_en: "Native Prone Stance",
        lore_on_zh: "潜行卧姿协议 · 原生匍匐动作解锁",
        sub_on_zh: "长按蹲键贴地卧倒爬行与卧射 · 切高倍镜或第一人称自动护稳起身",
        lore_on_en: "STANCE PROTOCOL // NATIVE PRONE",
        sub_on_en: "Hold crouch to go prone, crawl & fire with safety stand-up",
    },
    ProtocolSpec {
        bus: BUS_BIO,
        rgb: [88, 232, 196],
        name_zh: "全向八向战术侧步",
        name_en: "8-Way Strafe Locomotion",
        lore_on_zh: "八向侧步协议 · 运动图谱已锁定",
        sub_on_zh: "启用全向平移、倒退与室内精准转身步态 · 零代码侵入",
        lore_on_en: "MOTION GRAPH // 8-WAY STRAFE",
        sub_on_en: "Omnidirectional strafe & pivot locomotion engaged",
    },
    ProtocolSpec {
        bus: BUS_BIO,
        rgb: [130, 214, 255],
        name_zh: "高空自然物理坠落",
        name_en: "Euphoria Highfall Physics",
        lore_on_zh: "高空 Euphoria 协议 · 自然失重物理上线",
        sub_on_zh: "高空自由落体自动接入原版 NaturalMotion 肢体挣扎物理",
        lore_on_en: "NATURAL MOTION // HIGHFALL ONLINE",
        sub_on_en: "High-altitude freefall routed to Euphoria NM physics",
    },
    ProtocolSpec {
        bus: BUS_BIO,
        rgb: [255, 164, 88],
        name_zh: "主动布娃娃特技协议",
        name_en: "On-Demand Ragdoll Stunts",
        lore_on_zh: "主动假摔协议 · 四态特技物理就绪",
        sub_on_zh: "随时一键触发空中扑街、海豚鱼跃、滑倒或踉跄特技",
        lore_on_en: "STUNT PHYSICS // RAGDOLL ON DEMAND",
        sub_on_en: "4-mode on-demand ragdoll stunts armed via hotkey",
    },
    ProtocolSpec {
        bus: BUS_VEH,
        rgb: [94, 240, 168],
        name_zh: "200m 磁力抓钩义体",
        name_en: "200m Mag-Grapple Rig",
        lore_on_zh: "磁力抓钩义体 · 200m 牵引锚链上线",
        sub_on_zh: "支持屋顶飞荡自动翻檐、车顶稳定冲浪与双锚点弹弓互撞",
        lore_on_en: "MAG-GRAPPLE // 200M TETHER ARMED",
        sub_on_en: "Single-point rooftop zip & dual-anchor vehicle slingshot ready",
    },
    ProtocolSpec {
        bus: BUS_BIO,
        rgb: [255, 66, 90],
        name_zh: "超人终结者神明协议",
        name_en: "Apex Superhuman Protocol",
        lore_on_zh: "APEX 协议觉醒 · 超人神明模式激活",
        sub_on_zh: "1200 MPH 音障飞行、单手举甩载具与四档双目热视线已就绪",
        lore_on_en: "APEX PROTOCOL // SUPERHUMAN ACTIVE",
        sub_on_en: "Supersonic flight, vehicle hurl & 4-tier heat vision online",
    },
];

/// 单条协议觉醒 / 解除播报内容。
#[derive(Clone, Debug)]
pub(crate) struct AwakeningEvent {
    pub proto_tag: String,
    pub title: String,
    pub sub: String,
    pub rgb: [u8; 3],
    pub icon_id: u8,
    pub bus: u8,
    pub revoked: bool,
}

/// 由 39 项持久化协议的位跳变生成世界观沉浸式觉醒/解除播报。
pub(crate) fn build_protocol_event(bit: usize, enabled: bool, english: bool) -> AwakeningEvent {
    let spec = &PROTOCOLS[bit.min(PROTOCOL_COUNT - 1)];
    if enabled {
        AwakeningEvent {
            proto_tag: bus_tag(spec.bus, english).to_owned(),
            title: if english { spec.lore_on_en } else { spec.lore_on_zh }.to_owned(),
            sub: if english { spec.sub_on_en } else { spec.sub_on_zh }.to_owned(),
            rgb: spec.rgb,
            icon_id: bit as u8,
            bus: spec.bus,
            revoked: false,
        }
    } else {
        AwakeningEvent {
            proto_tag: if english {
                "PROTOCOL REVOKED // STANDBY".to_owned()
            } else {
                "PROTOCOL REVOKED // 协议已解除".to_owned()
            },
            title: if english {
                format!("{} · Disengaged", spec.name_en)
            } else {
                format!("{} · 已解除", spec.name_zh)
            },
            sub: if english {
                "Subsystem returned to baseline physical parameters".to_owned()
            } else {
                "系统权限已主动收回 · 恢复常规物理规则".to_owned()
            },
            rgb: [255, 190, 59],
            icon_id: bit as u8,
            bus: spec.bus,
            revoked: true,
        }
    }
}

/// 判断一条来自 `Menu::notice` 的原始菜单提示是否已由 39 项持久化协议的位跳变接管（避免同一开关弹出两次横幅）。
pub(crate) fn is_redundant_protocol_toggle_notice(zh: &str, en: &str) -> bool {
    const PREFIXES_ZH: &[&str] = &[
        "无敌模式 · ",
        "锁定零通缉 · ",
        "无限弹药 · ",
        "无限耐力 · ",
        "无限专注 · ",
        "冻结任务计时 · ",
        "载具无敌 · ",
        "载具完全保护 · ",
        "无限氮气 · ",
        "防摔倒 · ",
        "无限备弹 · ",
        "穿墙飞行 · ",
        "防坠落伤害 · ",
        "加快生命恢复 · ",
        "防弹 · ",
        "防火 · ",
        "防爆炸伤害 · ",
        "防受击硬直 · ",
        "水下不溺水 · ",
        "近战击飞 · ",
        "自由飞行 · ",
        "一击重伤 · ",
        "三倍伤害 · ",
        "燃烧弹 · ",
        "爆炸弹 · ",
        "保持武器洁净 · ",
        "自动维修载具 · ",
        "保持载具洁净 · ",
        "无限燃油 · ",
        "系安全带 · ",
        "警察忽略玩家 · ",
        "所有人忽略玩家 · ",
        "冻结昼夜时钟 · ",
        "持续防雨 · ",
        "慢动作 · ",
        "对 NPC 隐藏角色 · ",
        "自动扶正 · ",
        "同步电脑时钟 · ",
        "锁定当前天气 · ",
        "和平持枪不报警 · ",
        "全图自动开门与解锁室内 · ",
        "室内无限制奔跑 · ",
        "AR 3D 路面导航箭头 · ",
        "x3GPS 智能逆行寻路 · ",
        "城市设施黑客 · ",
        "上车自动拆除追踪器 · ",
        "左手真 3D 双持 · ",
        "车内全武器车窗射击 · ",
        "精准零散布射击 · ",
        "马克思佩恩飞扑慢镜射击 · ",
        "人肉盾牌 · ",
        "原生趴地匍匐 · ",
        "TLOU2 八向侧步移动 · ",
        "经典高空 Euphoria 坠落 · ",
        "200m 磁力抓钩 · ",
        "超人 / 终结者神明模式 · ",
    ];
    if PREFIXES_ZH.iter().any(|p| zh.starts_with(p))
        && (zh.ends_with("开启") || zh.ends_with("关闭") || en.ends_with("On") || en.ends_with("Off"))
    {
        return true;
    }
    false
}

/// 将单次 Menu 操作通知转译为主角个人系统（NEURAL OS）沉浸播报，自动匹配协议源标签、色系与矢量图标。
#[allow(dead_code)]
pub(crate) fn translate_menu_notice(zh: &str, en: &str, english: bool) -> AwakeningEvent {
    translate_menu_notice_ctx(zh, en, english, false)
}

/// 带持久化无敌上下文的通知转译器（F2 治疗/修车在双无敌态下自动转译为分子外观重构焕新）。
pub(crate) fn translate_menu_notice_ctx(
    zh: &str,
    en: &str,
    english: bool,
    god_and_veh_god: bool,
) -> AwakeningEvent {
    let en_upper = en.trim().to_ascii_uppercase();
    if en_upper == "HEALED AND REPAIRED" || zh.contains("恢复生命并修理") || zh.contains("恢复生命与修理") {
        if god_and_veh_god {
            return AwakeningEvent {
                proto_tag: if english {
                    "BIO-CHASSIS // MOLECULAR REFRESH"
                } else {
                    "BIO-CHASSIS // 分子外观重构"
                }
                .to_owned(),
                title: if english {
                    "Appearance & Chassis · Molecular Refresh"
                } else {
                    "角色与座驾外观 · 分子级重构焕新"
                }
                .to_owned(),
                sub: if english {
                    "Blood, scuffs & chassis damage purged — factory finish restored"
                } else {
                    "体表血迹伤痕与车身战损全部擦除 · 漆面恢复出厂光泽"
                }
                .to_owned(),
                rgb: [61, 229, 154],
                icon_id: ICON_SYS_MOLECULAR,
                bus: BUS_BIO,
                revoked: false,
            };
        }
        return AwakeningEvent {
            proto_tag: if english {
                "BIO-REPAIR // VITAL & CHASSIS RESTORE"
            } else {
                "BIO-REPAIR // 躯体与座驾整备"
            }
            .to_owned(),
            title: if english {
                "Vitals & Active Vehicle Restored"
            } else {
                "生命护甲与当前座驾 · 全面重构完毕"
            }
            .to_owned(),
            sub: if english {
                "Cellular integrity maxed and chassis bodywork restored"
            } else {
                "躯体状态已回满 · 座驾结构与外观同步焕新"
            }
            .to_owned(),
            rgb: [75, 240, 168],
            icon_id: ICON_SYS_MOLECULAR,
            bus: BUS_BIO,
            revoked: false,
        };
    }

    let raw = if english { en } else { zh };
    let (title_part, sub_part) = raw
        .split_once(" · ")
        .or_else(|| raw.split_once(" — "))
        .unwrap_or((raw, if english { "Neural OS directive executed" } else { "主角系统指令已实时同步生效" }));

    // 按语义自动归类图标、协议标签与色系
    let (proto_tag, rgb, icon_id, revoked) = if zh.contains("黑墙") || en.contains("Blackwall") {
        (
            if english { "BLACKWALL GATEWAY // BREACH" } else { "BLACKWALL GATEWAY // 黑墙协议" },
            [255, 23, 68],
            ICON_SYS_BLACKWALL,
            false,
        )
    } else if zh.contains("破解") || zh.contains("义眼") || en.contains("Quickhack") || en.contains("Scanner") {
        (
            if english { "KIROSHI NETLINK // QUICKHACK" } else { "KIROSHI NETLINK // 义眼网络" },
            [56, 232, 255],
            ICON_SYS_HACK,
            false,
        )
    } else if zh.contains("自瞄") || zh.contains("锁头") || zh.contains("锁心") || en.contains("Smart-Link") {
        (
            if english { "SMART-LINK // BALLISTIC CORE" } else { "SMART-LINK // 智能瞄准核心" },
            [255, 66, 90],
            ICON_SYS_AIM,
            false,
        )
    } else if zh.contains("白刃") || zh.contains("闪避") || zh.contains("格挡") || en.contains("Reflex") {
        (
            if english { "REFLEX ENGINE // AUTO-PARRY" } else { "REFLEX ENGINE // 神经反射" },
            [255, 190, 59],
            ICON_SYS_PARRY,
            false,
        )
    } else if zh.contains("警") || zh.contains("通缉") || zh.contains("嫌疑") || en_upper.contains("WANTED") {
        (
            if english { "VCPD LINK // DISPATCH OVERRIDE" } else { "VCPD LINK // 警务指令同步" },
            [77, 184, 255],
            ICON_SYS_VCPD_CREST,
            false,
        )
    } else if zh.contains("声呐") || en.contains("Sonar") {
        (
            if english { "OPTIC SONAR // ACTIVE SWEEP" } else { "OPTIC SONAR // 光学声呐发射" },
            [92, 230, 255],
            ICON_SYS_SONAR,
            false,
        )
    } else if zh.contains("传送") || zh.contains("导航") || zh.contains("位置") || en.contains("Teleport") || en_upper.contains("POSITION") {
        (
            if english { "QUANTUM JUMP // SPATIAL SHIFT" } else { "QUANTUM JUMP // 空间跃迁指令" },
            [199, 125, 255],
            ICON_SYS_TELEPORT,
            false,
        )
    } else if zh.contains("恢复") || zh.contains("生命") || zh.contains("修理") || zh.contains("治疗") {
        (
            if english { "BIO-REPAIR // VITAL RESTORE" } else { "BIO-REPAIR // 躯体与载具整备" },
            [75, 240, 168],
            ICON_SYS_HEAL,
            false,
        )
    } else if zh.contains("武器") || zh.contains("弹药") || zh.contains("装备") || en_upper.starts_with("GAVE ") {
        (
            if english { "ARMORY // TACTICAL DROP" } else { "ARMORY // 战术军械投送" },
            [255, 110, 90],
            BIT_AMMO as u8,
            false,
        )
    } else if zh.contains("载具") || zh.contains("车") || zh.contains("燃油") || zh.contains("扶正") || en_upper.starts_with("SPAWNED ") {
        (
            if english { "CHASSIS // VEHICLE DIRECTIVE" } else { "CHASSIS // 座驾矩阵指令" },
            [66, 227, 255],
            BIT_VEH_GOD as u8,
            false,
        )
    } else if zh.contains("天气") || zh.contains("时间") || zh.contains("午") || zh.contains("时钟") || zh.contains("海") || en_upper.contains("WEATHER") || en_upper.starts_with("HOUR ") {
        (
            if english { "CHRONOS // ENVIRONMENT SHIFT" } else { "CHRONOS // 天象时空微调" },
            [255, 210, 90],
            BIT_FREEZE_TIME as u8,
            false,
        )
    } else if zh.contains("失败") || zh.contains("不可用") || zh.contains("无法") || en.contains("unavailable") || en.contains("failed") || en_upper.starts_with("NO ") {
        (
            if english { "SYSTEM NOTICE // CONSTRAINT" } else { "NEURAL OS // 执行条件受限" },
            [255, 190, 59],
            ICON_SYS_GENERIC,
            true,
        )
    } else {
        (
            if english { "NEURAL OS // DIRECTIVE EXECUTED" } else { "NEURAL OS // 个人系统同步" },
            [66, 227, 255],
            ICON_SYS_GENERIC,
            false,
        )
    };

    AwakeningEvent {
        proto_tag: proto_tag.to_owned(),
        title: title_part.trim().to_owned(),
        sub: sub_part.trim().to_owned(),
        rgb,
        icon_id,
        bus: 255,
        revoked,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vcpd_wanted_protocol_matches_approved_diegetic_wording() {
        let ev = build_protocol_event(BIT_WANTED, true, false);
        assert_eq!(ev.proto_tag, "VCPD CLEARANCE // 司法权限");
        assert_eq!(ev.title, "已获得 VCPD 执法豁免权");
        assert!(ev.sub.contains("白名单"));
        assert_eq!(ev.icon_id, ICON_SYS_VCPD_CREST);
        assert!(!ev.revoked);
    }

    #[test]
    fn all_39_protocols_have_clean_diegetic_copy_without_cheat_jargon() {
        for (idx, p) in PROTOCOLS.iter().enumerate() {
            assert!(p.bus <= BUS_TIM, "bad bus at {idx}");
            for s in [p.name_zh, p.lore_on_zh, p.sub_on_zh] {
                assert!(!s.contains("修改器") && !s.contains("外挂") && !s.contains("MOD"), "jargon leaked at {idx}: {s}");
            }
        }
    }

    #[test]
    fn redundant_toggle_notice_filter_catches_god_and_keeps_one_shot_actions() {
        assert!(is_redundant_protocol_toggle_notice("无敌模式 · 开启", "God mode · On"));
        assert!(is_redundant_protocol_toggle_notice("防弹 · 关闭", "Bulletproof · Off"));
        assert!(!is_redundant_protocol_toggle_notice("恢复生命与修理载具 · 已执行", "Heal and repair · Applied"));
        assert!(!is_redundant_protocol_toggle_notice("战术声呐脉冲 · 已发射（3.8s 全向扫描）", "Tactical Sonar Pulse · Fired"));
    }

    #[test]
    fn f2_heal_notice_switches_to_molecular_refresh_when_both_god_modes_active() {
        let normal = translate_menu_notice_ctx("已恢复并修好", "HEALED AND REPAIRED", false, false);
        assert_eq!(normal.icon_id, ICON_SYS_MOLECULAR);
        assert!(normal.title.contains("生命护甲"));

        let molecular = translate_menu_notice_ctx("已恢复并修好", "HEALED AND REPAIRED", false, true);
        assert_eq!(molecular.icon_id, ICON_SYS_MOLECULAR);
        assert!(molecular.proto_tag.contains("分子外观重构"));
        assert!(molecular.title.contains("分子级重构焕新"));
        assert!(molecular.sub.contains("血迹伤痕"));
    }
}
