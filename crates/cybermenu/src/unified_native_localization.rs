//! 社区 MOD 的原版展示文本翻译；不修改菜单行身份、模型名或请求数据。
//! 精确字典及固定动态格式均来自对应原版源码，未知文本原样展示。
type Dictionary = &'static [(&'static str, &'static str)];
const COMMON: Dictionary = &[
    ("On", "开启"),
    ("Off", "关闭"),
    ("ON", "开启"),
    ("OFF", "关闭"),
    ("Yes", "是"),
    ("No", "否"),
    ("Active", "进行中"),
    ("ACTIVE", "进行中"),
    ("Idle", "待命"),
    ("Ready", "就绪"),
    ("Standby", "待命"),
    ("Unavailable", "暂不可用"),
    ("Available", "可用"),
    ("Disabled", "已禁用"),
    ("Enabled", "已启用"),
    ("None", "暂无"),
    ("Unknown", "未知"),
    ("Pending", "等待中"),
    ("Completed", "已完成"),
    ("Complete", "完成"),
    ("Failed", "失败"),
    ("Cancelled", "已取消"),
    ("Success", "成功"),
    ("Locked", "未解锁"),
    ("Unlocked", "已解锁"),
    ("Default", "默认"),
    ("default", "默认"),
    ("Auto", "自动"),
    ("Manual", "手动"),
    ("All", "全部"),
    ("Other", "其他"),
    ("Settings", "设置"),
    ("Debug", "调试"),
    ("Status", "状态"),
    ("Menu", "菜单"),
    ("Info", "信息"),
    ("Reset", "重置"),
    ("Delete", "删除"),
    ("Remove", "移除"),
    ("Save", "保存"),
    ("Cancel", "取消"),
    ("Confirm", "确认"),
    ("Back", "返回"),
    ("Previous", "上一项"),
    ("Next", "下一项"),
    ("Search", "搜索"),
    ("Set GPS", "设置导航"),
    ("No matching results", "无匹配结果"),
    ("Component ready", "组件已就绪"),
    ("Page display data unavailable", "页面显示数据暂不可用"),
    (
        "The owned screen has no projected actions.",
        "此页面暂无可显示的原版操作。",
    ),
    ("Copy/Paste", "复制/粘贴"),
    ("Customize", "自定义"),
    ("Root", "主菜单"),
];

const CRIME: Dictionary = &[
    ("Crime Syndicate", "犯罪集团"),
    ("Syndicate Vault", "集团金库"),
    ("Dispatch Squad Mission", "派遣小队任务"),
    ("Garage", "车库"),
    ("Operations Managers", "行动经理"),
    ("Crew", "成员管理"),
    ("Backup", "增援"),
    ("Orders", "常设指令"),
    ("Investments & Properties", "投资与房产"),
    ("Scan & Recruit", "扫描与招募"),
    ("Crew Group Chat (Ops Log)", "成员群聊（行动日志）"),
    ("Specialists & Contacts", "专家与联系人"),
    ("Backup Stance", "增援姿态"),
    ("Defuse / Stand Down Crew", "命令成员停止冲突"),
    ("Lethality Directive", "交战指令"),
    ("Fences (per loot)", "销赃渠道（按战利品）"),
    (
        "Crew Diversion (Police Distraction)",
        "成员牵制（转移警方注意）",
    ),
    (
        "Quick Diversion (Auto — Matches Vehicle)",
        "快速牵制（自动匹配载具）",
    ),
    (
        "Override: Aircraft Diversion (Opposite Heli)",
        "指定空中牵制（反向直升机）",
    ),
    (
        "Override: Car Diversion (Same-Lane Ambush)",
        "指定地面牵制（同车道伏击）",
    ),
    (
        "Override: Boat Diversion (Open-Water Gunboat)",
        "指定水面牵制",
    ),
    (
        "Override: Jet Diversion (P-996 LAZER)",
        "指定战机牵制（P-996 LAZER）",
    ),
    (
        "Override: Twin Semi-Truck Blockade (+ Switch Car)",
        "指定双卡车封锁（含换乘车辆）",
    ),
    ("Gang Colour", "帮派颜色"),
    ("Notifications", "通知"),
    ("Hint notifications", "操作提示"),
    ("Crew speech", "成员对话"),
    ("Button prompts", "按键提示"),
    ("Controller menu", "手柄菜单"),
    ("Heli passenger camera", "直升机乘客摄像机"),
    ("3D Phone UI", "3D 手机界面"),
    ("Heist crew masks", "劫案成员面罩"),
    ("Keys", "按键"),
    ("No open request", "暂无请求"),
    ("Family fund", "家庭保障基金"),
    ("All-night party", "通宵聚会"),
    ("+50 Rep", "增加 50 声望"),
    ("+250 Rep", "增加 250 声望"),
    ("+1000 Rep", "增加 1000 声望"),
    ("Set Rep to 0", "声望重置为 0"),
    ("Unlock All Tiers", "解锁全部等级"),
    ("Finish Running Jobs Now", "立即完成进行中的任务"),
    ("Release All Jailed", "释放全部被监禁成员"),
    ("Skip 3 Game Hours (jobs)", "跳过 3 游戏小时（任务）"),
    ("+$250,000 to the Safe", "集团金库增加 $250,000"),
    ("Check Garage Models", "检查车库车型"),
    ("+4 Soldiers", "增加 4 名成员"),
    ("Own Every Garage Vehicle", "拥有全部车库载具"),
    ("Check Called Vehicle", "检查召唤载具"),
    ("Reset All Gang Investments", "重置全部帮派投资"),
    ("Log My Position", "记录当前位置"),
    ("Unlock High-Risk Ops", "解锁高风险行动"),
    ("Free Vehicle Calls", "免费呼叫载具"),
    ("Debug: Own Luxury Yacht Now", "调试 · 拥有豪华游艇"),
    ("Debug: Own Military Jet Now", "调试 · 拥有军用战机"),
    (
        "Debug: Trigger Dirty Cop Incident",
        "调试 · 触发腐败警员事件",
    ),
    (
        "Debug: Trigger Elite Prison Arrest",
        "调试 · 触发精锐成员入狱",
    ),
    ("Debug: Complete Bank Heist Now", "调试 · 完成银行劫案"),
    ("+$250,000 Dirty Cash", "增加 $250,000 集团黑钱"),
    ("Reset Diversion Cooldown", "重置牵制行动冷却"),
    (
        "Reset Daily Caps (Bail All / Wash)",
        "重置每日保释和清洗限额",
    ),
    (
        "Export Locations -> syndicate_locations.txt",
        "导出地点至 syndicate_locations.txt",
    ),
    ("Debug: Unlock Operation Skyfall", "调试 · 解锁天幕行动"),
    ("Reset Garage Vehicles", "重置车库载具"),
    ("Reset Soldier Roster", "重置成员名单"),
    ("Reset Managers & Specialists", "重置经理与专家"),
    ("Reset Vault Cash (Clean & Dirty)", "重置金库资金"),
    ("Reset Properties & Fronts", "重置房产和经营据点"),
    ("Reset High-Risk Ops & Skyfall", "重置高风险和天幕行动"),
    ("FULL MOD RESET (Fresh Start)", "完整重置 MOD（重新开始）"),
    (
        "Debug: Unlock Operation Debt Ceiling",
        "调试 · 解锁债务上限行动",
    ),
    (
        "Debug: Complete Debt Ceiling Preps",
        "调试 · 完成债务上限准备",
    ),
    (
        "Debug: Trigger Billionaire Hit Squad",
        "调试 · 触发亿万富翁追击队",
    ),
    ("Debug: Skip Skyfall Part 1", "调试 · 跳过天幕行动第一阶段"),
    ("Empire Properties & Fronts", "集团房产与经营据点"),
    ("Ride to Waypoint", "乘车前往地图标记"),
    ("Skip the Trip", "跳过行程"),
    ("Take the Wheel", "接管驾驶"),
    ("Vehicles", "载具"),
    ("Syndicate Yacht", "集团游艇"),
    ("Military Jet (P-996 LAZER)", "军用战机（P-996 LAZER）"),
    ("Paint the car I'm in", "为当前载具喷涂帮派颜色"),
    ("Crew markers", "成员地图标记"),
    ("Clothes: not yet", "服装 · 尚未支持"),
    ("Best fences pay 130%", "最佳销赃渠道支付 130%"),
    ("Mission Type", "任务类型"),
    ("Target Location", "目标地点"),
    ("Lead It Yourself", "亲自带队"),
    (">> DISPATCH NOW <<", "立即派遣"),
    ("High-Risk Ops (Yacht / Jet)", "高风险行动（游艇 / 战机）"),
    ("Known Gang Bases (Leonida)", "已知帮派据点（Leonida）"),
    ("Known Jewelry Stores (Leonida)", "已知珠宝店（Leonida）"),
    ("Big Arm #1", "主武器 1"),
    ("Big Arm #2", "主武器 2"),
    ("Small Arm", "随身武器"),
    (">> EQUIP LOADOUT NOW <<", "立即装备配装"),
    ("Leek (C. Leek — Hacker)", "Leek（C. Leek · 黑客）"),
    ("The Soviet Connection (Viktor)", "苏联关系人（Viktor）"),
    ("Dirty Cop (Sgt. Kovacs)", "腐败警员（Kovacs 警长）"),
    (
        "Call Clear Wanted (Sgt. Kovacs)",
        "请求清除通缉（Kovacs 警长）",
    ),
    (
        "Pay Kovacs Weekly Bribe (Clean)",
        "支付 Kovacs 每周费用（合法资金）",
    ),
    ("Kovacs Passive Dispatch Assist", "Kovacs 被动调度协助"),
    ("Track Dirty Cop Back-Road Meet", "标记腐败警员会面地点"),
    ("The Accountant (Elena Vance)", "会计师（Elena Vance）"),
    (
        "The Lawyer (Saul 'Slick' Mercer)",
        "律师（Saul 'Slick' Mercer）",
    ),
    ("Politician (Senator Armstrong)", "政客（Armstrong 参议员）"),
    ("Launder Dirty Cash Now", "立即清洗集团黑钱"),
    ("No high-profile contacts yet", "暂无重要联系人"),
    ("Soldier has left the crew", "成员已离开集团"),
    ("\"Come to me\"", "到我这里来"),
    ("\"Go home\"", "返回基地"),
    ("Pay bail", "缴纳保释金"),
    ("Cut loose", "解除成员关系"),
    ("Meet up with Managers", "与经理会面"),
    ("High-Risk Ops", "高风险行动"),
    ("Idle Soldier Reserve", "预留待命成员"),
    ("Manager not found", "未找到经理"),
    ("Standing Order", "常设指令"),
    ("Assigned Squad", "已分配小队"),
    ("Squad Status", "小队状态"),
    ("Manager Briefing (Reply)", "经理简报（回复）"),
    ("Op 1: The Yacht Job", "行动 1：游艇任务"),
    ("Op 2: Reserve Bank Heist", "行动 2：储备银行劫案"),
    ("Op 3: Military Jet Heist", "行动 3：军用战机劫案"),
    (
        "Op 4: Operation Skyfall (2-Part Finale)",
        "行动 4：天幕行动（两阶段终章）",
    ),
    (
        "Op 5: Operation Debt Ceiling (Orbital Strike)",
        "行动 5：债务上限行动",
    ),
    ("Meet Managers: Yacht Briefing", "会见经理：游艇行动简报"),
    ("Meet Managers: Bank Briefing", "会见经理：银行行动简报"),
    ("Meet Managers: Jet Briefing", "会见经理：战机行动简报"),
    ("Meet Managers: Skyfall Briefing", "会见经理：天幕行动简报"),
    (
        "Meet Managers: Debt Ceiling Briefing",
        "会见经理：债务上限行动简报",
    ),
    (
        "Prep 1: High-Altitude Lazer Upgrade (Viktor)",
        "准备 1：Lazer 高空升级（Viktor）",
    ),
    (
        "Prep 2: Shell Company Loans (Elena)",
        "准备 2：空壳公司贷款（Elena）",
    ),
    (
        "Prep 3: Orbital Telemetry Lock (C. Leek)",
        "准备 3：轨道遥测锁定（C. Leek）",
    ),
    (
        "LAUNCH Operation Debt Ceiling (Fly Yourself)",
        "启动债务上限行动（亲自飞行）",
    ),
    (
        "Pay & Reassure Sen. Armstrong ($150K Clean)",
        "向 Armstrong 参议员支付 $150K 合法资金",
    ),
    ("Prerequisites (Late-Game Finale)", "前置条件（后期终章）"),
    ("Part 1 Route", "第一阶段路线"),
    ("Part 1 Base Fighter Targets", "第一阶段基地战机目标"),
    (
        "Train Jet Crew (Viktor — Former MiG Pilot)",
        "训练战机组（Viktor · 前米格飞行员）",
    ),
    (
        "Launch Part 1: Destroy Mile Zero's Jets",
        "开始第一阶段：摧毁 Mile Zero 战机",
    ),
    (
        "Part 2 Prep 1: VCIA Apron Clearance",
        "第二阶段准备 1：VCIA 停机坪许可",
    ),
    (
        "Part 2 Prep 2: Cabin Sticky Bomb & Chutes",
        "第二阶段准备 2：机舱设备与降落伞",
    ),
    (
        "Part 2 Prep 3: Schedule & Terabyte Dirt Dossier",
        "第二阶段准备 3：行程与机密资料",
    ),
    (
        "Pin VCIA Boarding Apron Here (Scout)",
        "在此标记 VCIA 登机停机坪",
    ),
    ("Pin Kidnap Drop Zone Here (Scout)", "在此标记行动降落区"),
    (
        "Launch Part 2: Midair Senator Kidnapping",
        "开始第二阶段：空中绑架参议员",
    ),
    (
        "Live Jet: Skip Flight to Next Stage",
        "跳过飞机行程至下一阶段",
    ),
    ("Live Jet: Cabin / Outside Camera", "飞机机舱 / 外部摄像机"),
    ("Live Jet: DETONATE Sticky Bomb!", "机上行动：引爆黏弹！"),
    ("Prep 1: Vault Blueprints & Drill", "准备 1：金库蓝图及钻机"),
    (
        "Prep 2: Train Vault-Breach Squad",
        "准备 2：训练金库行动小队",
    ),
    (
        "Prep 3: Armored Getaway & Blackout",
        "准备 3：装甲撤离及断电",
    ),
    (">> LAUNCH RESERVE BANK HEIST <<", "启动储备银行劫案"),
    ("Prep 1: Chopper Extraction Rig", "准备 1：直升机撤离设备"),
    ("Prep 2: Guard Shift Intel", "准备 2：警卫交班情报"),
    (">> LAUNCH STRIKE CREW (8 CREW) <<", "派出行动小队（8 人）"),
    (">> LEAD LIVE PRISON BREAK <<", "亲自带队越狱"),
    (
        ">> SKIP CHOPPER CRUISE -> PRISON YARD <<",
        "跳过直升机巡航至监狱院内",
    ),
    ("No active manager briefing", "暂无经理简报"),
    ("Travel to Yacht (CB69)", "前往游艇（CB69）"),
    (
        "Ride to Yacht (Boat / Sea Heli)",
        "乘艇 / 水上直升机前往游艇",
    ),
    ("Relocate Yacht to Waypoint", "将游艇移至地图标记"),
    ("Skip Yacht Transit", "跳过游艇行程"),
    ("Spawn on Yacht", "在游艇上出现"),
    (
        "Boat Armory (2 Big + 1 Small)",
        "游艇军械库（2 主武器 + 1 随身武器）",
    ),
    ("Yacht Deck Radio", "游艇甲板电台"),
    ("Yacht Radio Station", "游艇电台频道"),
    ("Scuba Gear", "潜水装备"),
    ("Prep 1a: Speedboat Approach", "准备 1a：快艇接近"),
    (
        "Prep 1b: Sea Helicopter Approach",
        "准备 1b：水上直升机接近",
    ),
    ("Prep 2: Train Elite Squad", "准备 2：训练精锐小队"),
    ("Prep 3: Harbor Patrol Bribe", "准备 3：港口巡逻费用"),
    (">> LAUNCH THE YACHT JOB <<", "启动游艇任务"),
    (
        "Call Military Jet (P-996 LAZER)",
        "呼叫军用战机（P-996 LAZER）",
    ),
    ("Travel to Military Jet", "前往军用战机"),
    ("Prep 1: Airfield Inside Man", "准备 1：机场内应"),
    (
        "Prep 2: Train Elite Air-Raid Squad",
        "准备 2：训练精锐空中小队",
    ),
    (
        "Prep 3: Radar Jammer & Chopper",
        "准备 3：雷达干扰机与直升机",
    ),
    (">> LAUNCH MILITARY JET HEIST <<", "启动军用战机劫案"),
    ("Use On-Site Property Perk", "使用房产现场权益"),
    ("Sleep & Autosave (+8h)", "休息并自动存档（+8 小时）"),
    ("Wardrobe (3 Outfit Slots)", "衣柜（3 个套装槽）"),
    ("Clear Interior Stray NPCs", "清理室内闲杂 NPC"),
    ("Safehouse Guards", "安全屋警卫"),
    ("Spawn Vice Tower HQ Chopper", "生成 Vice Tower 总部直升机"),
    ("Buy Current Location...", "购买当前位置…"),
    (
        "Pin / Move Locations (Set to My Spot)",
        "标记 / 移动地点至当前位置",
    ),
    (
        "Export All Locations -> syndicate_locations.txt",
        "导出全部地点至 syndicate_locations.txt",
    ),
    (
        "Reset All Pinned Locations to Default",
        "全部标记位置恢复默认",
    ),
    (
        "Withdraw Clean Cash -> Wallet / BuckMe",
        "提取合法资金至钱包 / BuckMe",
    ),
    ("Manual Launder Dirty Cash", "手动清洗集团黑钱"),
    ("Accountant Laundering Active", "会计师清洗资金中"),
    ("No messages yet.", "暂无消息"),
    ("Manager Briefing", "经理简报"),
    ("Dispatch", "派遣任务"),
    ("Managers", "经理"),
    ("Crew Requests", "成员请求"),
    ("Crew Roster", "成员名单"),
    ("Ops Log", "行动日志"),
    ("Specialists", "专家"),
    ("Crew Diversion (1/day)", "成员牵制（每日 1 次）"),
    ("Properties & Fronts", "房产与经营据点"),
    ("Leonida Gang Bases", "Leonida 帮派据点"),
    ("Leonida Jewelry Stores", "Leonida 珠宝店"),
    ("Soldier", "成员"),
    ("Manager", "经理"),
    ("Prison Break Heist", "越狱行动"),
    ("Reserve Bank Heist", "储备银行劫案"),
    ("Operation Skyfall", "天幕行动"),
    ("Operation Debt Ceiling", "债务上限行动"),
    ("Wardrobe", "衣柜"),
    ("Buy Current Location", "购买当前位置"),
    ("Pin / Move Locations", "标记 / 移动地点"),
    ("Boat Armory", "游艇军械库"),
    ("Crew Messages", "成员消息"),
    ("Property GPS", "房产导航"),
    ("Calm all", "全部冷静"),
    ("4 kinds", "4 类"),
    ("AUTO | 3 crew", "自动 · 3 名成员"),
    ("3 crew | RPG", "3 名成员 · RPG"),
    ("Everything", "全部"),
    ("Digest", "摘要"),
    ("Quiet", "安静"),
    ("Always", "始终"),
    ("Occasional", "偶尔"),
    ("Never", "从不"),
    ("Reinforcements", "增援"),
    ("Hang Out", "跟随"),
    ("Final Approach", "最终进场"),
    ("Pilot/Captain", "飞行员 / 船长"),
    ("Fleet Convoy", "车队"),
    ("Safehouse / HQ", "安全屋 / 总部"),
    ("Safehouse", "安全屋"),
    ("Save / Wear", "保存 / 穿戴"),
    ("OWNED (Travel)", "已拥有（前往）"),
    ("2 Big + 1 Small", "2 主武器 + 1 随身武器"),
    ("Mark as read", "标为已读"),
    ("Mark all as read", "全部标为已读"),
    ("Unread", "未读"),
    ("Read", "已读"),
    ("Pull Over", "靠边停车"),
    ("No property pins", "暂无房产标记"),
    ("Set GPS", "设置导航"),
    ("Allowed", "允许"),
    ("Blocked", "已拦截"),
    ("Not owned", "尚未拥有"),
    ("Recruiting", "招募中"),
    ("Recruit", "招募"),
    ("Purchased", "已购买"),
    ("Stored", "已停放"),
    ("In custody", "拘留中"),
    ("Arrested", "被捕"),
    ("Not ready", "未就绪"),
    ("Active jobs", "进行中任务"),
    ("Cash", "现金"),
    ("Dirty Cash", "黑钱"),
    ("Clean Cash", "合法资金"),
    ("Rep", "声望"),
    ("Morale", "士气"),
    ("Professional", "专业"),
    ("Ruthless", "冷酷"),
    ("Balanced", "均衡"),
    ("Neutral", "中立"),
    ("Low", "低"),
    ("Medium", "中"),
    ("High", "高"),
    ("None available", "暂无可用"),
    ("Family", "家庭"),
    ("Loyal", "忠诚"),
    ("Content", "满意"),
    ("Restless", "不安"),
    ("Miserable", "低落"),
    ("No active mission", "暂无进行中任务"),
    ("No active jobs", "暂无进行中任务"),
    ("No crew available", "暂无可用成员"),
    ("Garage Vehicles", "车库载具"),
];

const APPEARANCE: Dictionary = &[
    ("Appearance", "角色外观"),
    ("Appearance: Jason", "角色外观 · Jason"),
    ("Appearance: Lucia", "角色外观 · Lucia"),
    ("Target character", "目标角色"),
    ("Current Player", "当前可操作角色"),
    ("Current player", "当前可操作角色"),
    ("Current preset", "当前预设"),
    ("Presets", "外观预设"),
    ("Favorites", "收藏"),
    ("NPC", "NPC 模型"),
    ("Clothes", "服装"),
    ("Body editor", "身体编辑器"),
    ("Custom models", "自定义模型"),
    ("Put everything back", "恢复原外观"),
    ("Test pieces", "测试部件"),
    ("Wearing now", "当前穿戴"),
    ("Clothes that fit", "适配当前角色的服装"),
    ("Next outfit of this body", "当前角色的下一套服装"),
    ("All clothing", "全部服装"),
    ("All accessories", "全部配饰"),
    ("Ready-made outfits", "成套服装"),
    ("Search everything", "搜索全部"),
    ("By ID", "按 ID"),
    ("On this body now", "当前身体部件"),
    ("Body shape", "身体形态"),
    ("Body sliders (Beta)", "体型滑块（测试版）"),
    ("Height scale", "身高比例"),
    ("Head size scale", "头部大小"),
    ("Face sculptor", "脸部编辑"),
    ("Breast jiggle physics", "胸部动态物理"),
    ("Scene / intimacy alignment", "场景对齐"),
    (
        "Clear Body Shape morphs (for CBBE)",
        "清除体型变形预设（CBBE）",
    ),
    ("Parts that fit", "适配当前角色的身体部件"),
    ("All body parts", "全部身体部件"),
    ("Shave / remove genital & body hair", "移除体毛"),
    ("Reset saved body & genital hair", "重置已保存体毛"),
    ("Moved from the body", "从身体移出的部件"),
    ("Random", "随机"),
    ("People", "人物"),
    ("Animals", "动物"),
    ("Other", "其他"),
    ("Next outfit", "下一套服装"),
    ("Back to my character", "切回原角色"),
    ("Preview before wearing", "穿戴前预览"),
    ("Wardrobe screen", "衣柜界面"),
    ("Camera in the menu", "菜单中的摄像机"),
    ("Only this character's clothes", "仅当前角色适配服装"),
    ("Replace the same place", "替换相同部位"),
    ("Preset & persist mode", "预设与持久化模式"),
    (
        "Keep lower-body details under clothes",
        "衣物下保留身体细节",
    ),
    (
        "No body culling under tights & socks",
        "紧身衣袜下保留身体网格",
    ),
    (
        "Native Wardrobe integration (Beta)",
        "原生衣柜整合（测试版）",
    ),
    (
        "CBBE / External Body Mod compat",
        "兼容 CBBE / 外部体型 MOD",
    ),
    (
        "Keep anchor accessory (anti-reset)",
        "保留辅助配饰（防重置）",
    ),
    ("Persist body & genital hair", "持续保持体毛设置"),
    ("Reset scale during intimacy", "特殊场景中重置比例"),
    ("Revert moved-from-body pieces", "还原从身体移出的部件"),
    ("Debug: rescan NPC clothes", "调试 · 重新扫描 NPC 服装"),
    ("Bring them back", "恢复部件"),
    ("This body", "当前身体"),
    ("Outfits", "套装"),
    ("Everything", "全部"),
    ("Type an ID...", "输入 ID…"),
    ("Browse all IDs", "查看全部 ID"),
    ("No type", "未分类"),
    ("Nothing here", "暂无项目"),
    ("Show me where it is", "查看部件位置"),
    ("Swap for another", "换为其它部件"),
    ("Change its style", "更换款式"),
    ("Hide it", "隐藏部件"),
    ("Set custom name...", "设置自定义名称…"),
    ("This is clothes", "标记为服装"),
    ("Models", "模型"),
    ("No models here", "暂无模型"),
    ("Keep it", "保留当前预览"),
    ("Cancel preview", "取消预览"),
    ("Next style", "下一款式"),
    (
        "No moved-from-body kinds in custom_names.txt",
        "custom_names.txt 中无移出的身体部件",
    ),
    ("All favorites", "全部收藏"),
    ("No favorites yet", "暂无收藏"),
    ("Star from currently worn", "从当前穿戴收藏"),
    ("Remove a favorite", "移除收藏"),
    ("Clear all favorites", "清空收藏"),
    ("Star worn parts", "收藏当前部件"),
    ("Remove favorite", "移除收藏"),
    ("Nothing worn", "暂无穿戴"),
    ("No favorites match", "无匹配收藏"),
    (
        "Starter presets (CBBE-compatible)",
        "初始体型预设（兼容 CBBE）",
    ),
    ("Uncapped slider range", "扩展滑块范围"),
    ("Reset all sliders to Stock", "全部滑块恢复默认"),
    ("Body slider presets", "体型滑块预设"),
    ("Increase +0.10", "增加 +0.10"),
    ("Decrease -0.10", "减少 -0.10"),
    ("Increase +0.05 (fine)", "微调增加 +0.05"),
    ("Decrease -0.05 (fine)", "微调减少 -0.05"),
    ("Increase +0.25 (fast)", "快速增加 +0.25"),
    ("Decrease -0.25 (fast)", "快速减少 -0.25"),
    ("Reset to 0.00", "重置为 0.00"),
    ("Increase +0.05x", "增加 +0.05x"),
    ("Decrease -0.05x", "减少 -0.05x"),
    ("Increase +0.02x (fine)", "微调增加 +0.02x"),
    ("Decrease -0.02x (fine)", "微调减少 -0.02x"),
    ("Increase +0.25x (fast)", "快速增加 +0.25x"),
    ("Decrease -0.25x (fast)", "快速减少 -0.25x"),
    ("Restore Height to Vanilla (1.00x)", "恢复原版身高（1.00x）"),
    ("Increase +10%", "增加 +10%"),
    ("Decrease -10%", "减少 -10%"),
    ("Increase +5% (fine)", "微调增加 +5%"),
    ("Decrease -5% (fine)", "微调减少 -5%"),
    ("Increase +25% (fast)", "快速增加 +25%"),
    ("Decrease -25% (fast)", "快速减少 -25%"),
    (
        "Restore Head Size to Vanilla (100%)",
        "恢复原版头部大小（100%）",
    ),
    ("Increase +25%", "增加 +25%"),
    ("Decrease -25%", "减少 -25%"),
    (
        "Restore Breast Jiggle to Vanilla (100%)",
        "恢复原版胸部动态（100%）",
    ),
    ("Reset to 0.00 (Vanilla)", "恢复原版（0.00）"),
    ("Auto-align scaled peds in intimacy", "特殊场景自动对齐角色"),
    ("Auto-align contact mode", "自动对齐方式"),
    (
        "Auto-reset manual alignment on scene end",
        "场景结束自动重置对齐",
    ),
    ("Height Up +2 cm (Z+)", "向上 +2 cm（Z+）"),
    ("Height Down -2 cm (Z-)", "向下 -2 cm（Z-）"),
    ("Height Up +5 cm (fast)", "快速向上 +5 cm"),
    ("Height Down -5 cm (fast)", "快速向下 -5 cm"),
    ("Height Up +15 cm (large)", "大幅向上 +15 cm"),
    ("Height Down -15 cm (large)", "大幅向下 -15 cm"),
    ("Forward +2 cm (Y+)", "向前 +2 cm（Y+）"),
    ("Back -2 cm (Y-)", "向后 -2 cm（Y-）"),
    ("Right +2 cm (X+)", "向右 +2 cm（X+）"),
    ("Left -2 cm (X-)", "向左 -2 cm（X-）"),
    ("Reset Manual Alignment to 0 cm", "手动对齐重置为 0 cm"),
    ("All IDs", "全部 ID"),
    ("Save current look here...", "在此保存当前外观…"),
    ("New folder...", "新建文件夹…"),
    ("Rename this folder...", "重命名文件夹…"),
    ("Delete this folder", "删除此文件夹"),
    ("No presets here", "暂无预设"),
    ("Wear", "穿戴"),
    ("Hotkey", "快捷键"),
    ("Persist for character", "角色外观持久化"),
    ("Replace with the look now", "用当前外观替换"),
    ("Rename...", "重命名…"),
    ("Move to a folder", "移动到文件夹"),
    ("No other folders", "暂无其它文件夹"),
    ("Move to", "移动至"),
    ("Preset name", "预设名称"),
    ("Folder name", "文件夹名称"),
    ("Custom name", "自定义名称"),
    ("Type an ID", "输入 ID"),
    ("Active (chained)", "已启用（联动）"),
    ("External mod", "外部 MOD"),
    ("bbc-mods safe", "bbc-mods 兼容"),
    ("Yielding to CBBE/vi_body", "由 CBBE/vi_body 控制"),
    ("Vanilla stock", "原版默认"),
    ("Vanilla", "原版"),
    ("Male lead", "男主角"),
    ("Female lead", "女主角"),
    ("one click", "单击"),
    ("Preset", "预设"),
    ("Full", "完整"),
    ("Clothing Only", "仅服装"),
    ("Body Only", "仅身体"),
    ("From the launcher", "启动器预设"),
    ("No presets", "暂无预设"),
    ("No preset", "暂无预设"),
    ("Tops", "上衣"),
    ("Outerwear", "外套"),
    ("Bottoms", "下装"),
    ("Full outfits", "连体服装"),
    ("Underwear", "内衣"),
    ("Footwear", "鞋靴"),
    ("Armor", "护甲"),
    ("Headwear", "头饰"),
    ("Eyewear", "眼镜"),
    ("Face wear", "面部配饰"),
    ("Hands", "手部"),
    ("Jewelry", "首饰"),
    ("Bags", "包袋"),
    ("Belts", "腰带"),
    ("Gear", "装备"),
    ("Extras", "额外部件"),
    ("Special", "特殊"),
    ("Custom", "自定义"),
    ("Unnamed", "未命名"),
    ("Body parts", "身体部件"),
    ("Hair", "毛发"),
    ("Makeup", "妆容"),
    ("Skin", "皮肤"),
    ("Marks", "身体痕迹"),
    ("Tattoos", "纹身"),
    ("Piercings", "穿孔饰品"),
    ("T-shirts", "T 恤"),
    ("Shirts", "衬衫"),
    ("Hoodies", "连帽衫"),
    ("Jackets", "夹克"),
    ("Coats", "大衣"),
    ("Vests", "背心"),
    ("Pants", "长裤"),
    ("Shorts", "短裤"),
    ("Skirts", "裙装"),
    ("Leggings", "打底裤"),
    ("Tights", "紧身袜"),
    ("Dresses", "连衣裙"),
    ("Swimsuits", "泳装"),
    ("Socks", "袜子"),
    ("Shoes", "鞋"),
    ("Boots", "靴子"),
    ("Hats", "帽子"),
    ("Helmets", "头盔"),
    ("Glasses", "眼镜"),
    ("Masks", "面罩"),
    ("Gloves", "手套"),
    ("Rings", "戒指"),
    ("Watches", "手表"),
    ("Necklaces", "项链"),
    ("Bracelets", "手链"),
    ("Head", "头部"),
    ("Eyes", "眼部"),
    ("Teeth", "牙齿"),
    ("Upper body", "上半身"),
    ("Lower body", "下半身"),
    ("Nails", "指甲"),
    ("Nipples", "乳头"),
    ("Genitals", "私密部位"),
    ("Breast & chest", "胸部"),
    ("Butt", "臀部"),
    ("Hips", "胯部"),
    ("Belly", "腹部"),
    ("Obliques", "侧腰"),
    ("Shoulders", "肩部"),
    ("Neck", "颈部"),
    ("Arms", "手臂"),
    ("Thighs", "大腿"),
    ("Calves", "小腿"),
    ("Overall", "整体"),
    ("Back", "背部"),
    ("Head hair", "头发"),
    ("Eyebrows", "眉毛"),
    ("Eyelashes", "睫毛"),
    ("Skin tone", "肤色"),
    ("Tan", "晒痕"),
    ("Wet", "湿润"),
    ("Dirt", "污渍"),
    ("Pigment", "色素"),
    ("Other marks", "其它痕迹"),
    ("Style", "款式"),
    ("Color", "颜色"),
    ("Colour", "颜色"),
    ("Volume", "体积"),
    ("Weight", "体重"),
    ("Muscle", "肌肉"),
    ("Height", "高度"),
    ("Width", "宽度"),
    ("Length", "长度"),
    ("Left", "左侧"),
    ("Right", "右侧"),
    ("Upper", "上部"),
    ("Lower", "下部"),
    ("Main characters", "主要角色"),
    ("Story characters", "剧情角色"),
    ("Men", "男性"),
    ("Women", "女性"),
    ("Workers: men", "男性工作者"),
    ("Workers: women", "女性工作者"),
    ("Gangs: men", "男性帮派成员"),
    ("Gangs: women", "女性帮派成员"),
    ("Mission: men", "男性任务角色"),
    ("Mission: women", "女性任务角色"),
    ("Unnamed: men", "未命名男性"),
    ("Unnamed: women", "未命名女性"),
    ("Unnamed: workers, men", "未命名男性工作者"),
    ("Unnamed: workers, women", "未命名女性工作者"),
    ("Unnamed: story men", "未命名男性剧情角色"),
    ("Unnamed: story women", "未命名女性剧情角色"),
    ("Unnamed: other", "未命名其它模型"),
    ("Mammals", "哺乳动物"),
    ("Birds", "鸟类"),
    ("Fish and sea", "鱼类及海洋动物"),
    ("Reptiles", "爬行动物"),
    ("Amphibians", "两栖动物"),
    ("Crabs", "蟹类"),
    ("Insects", "昆虫"),
    ("Appearance (closed)", "角色外观（已关闭）"),
    ("[ Favorited ]", "已收藏"),
    ("[Favorited]", "已收藏"),
    ("on now", "穿戴中"),
];

const LFR: Dictionary = &[
    ("Court Docket Empty", "暂无模拟案卷"),
    ("View Court Docket", "查看法院案卷"),
    ("Cadet", "警校学员"),
    ("Probationary Officer", "见习警员"),
    ("Patrol Officer", "巡逻警员"),
    ("Senior Officer", "高级警员"),
    ("Corporal", "警士"),
    ("Sergeant", "警长"),
    ("Lieutenant", "警督"),
    ("Captain", "警监"),
    ("Clean Record", "无不良记录"),
    ("Expired Registration", "登记过期"),
    ("Active Felony Warrant", "有效重罪通缉令"),
    ("Aggravated Armed Assault", "严重持械袭击"),
    ("Grand Theft Auto / Evading", "盗窃机动车 / 逃逸"),
    ("Felony Hit-and-Run (10-50)", "重罪肇事逃逸（10-50）"),
    ("Resisting / Disorderly Conduct", "拒捕 / 扰乱秩序"),
    ("Disputed Detention (No Warrant)", "争议拘留（无逮捕令）"),
    (
        "Bail Posted ($5,000) — Trial Set",
        "已缴保释金（$5,000）· 等待庭审",
    ),
    (
        "Guilty Plea — $1,250 Fine & Probation",
        "认罪 · $1,250 罚款及缓刑",
    ),
    ("Convicted — 18 Mo. County Jail", "定罪 · 郡监狱 18 个月"),
    (
        "Convicted — 4 Yr. Leonida State Prison",
        "定罪 · Leonida 州监狱 4 年",
    ),
    (
        "Plea Deal — Fine & Community Service",
        "认罪协议 · 罚款及社区服务",
    ),
    ("Dismissed — Insufficient Evidence", "撤销案件 · 证据不足"),
    ("Stage 0 (Off)", "0 档（关闭）"),
    ("Stage 1 (Silent)", "1 档（静默）"),
    ("Stage 0 — Off", "0 档 · 关闭"),
    ("Stage 1 — Lights Only (Silent)", "1 档 · 静默警灯"),
    ("Stage 2 — Lights + Primary Siren", "2 档 · 警灯与主要警笛"),
    ("Stage 3 — Full Code-3", "3 档 · 完整 Code-3"),
    ("STAGE 1: LIGHTS ONLY (SILENT)", "1 档 · 静默警灯"),
    ("STAGE 2: LIGHTS + SIREN", "2 档 · 警灯及警笛"),
    ("STAGE 3: CODE-3", "3 档 · Code-3"),
    ("Wail", "长鸣（Wail）"),
    ("Yelp", "短鸣（Yelp）"),
    ("Priority", "急促鸣叫（Priority）"),
    ("Your camera", "当前摄像机"),
    ("Chest mount", "胸前视角"),
    ("REC", "录制中"),
    (
        "Officer Needs Assistance / Shots Fired",
        "警员求援 / 发生枪击",
    ),
    ("High-Speed Vehicle Pursuit", "高速车辆追捕"),
    (
        "Crime in Progress / Violent Assault",
        "犯罪进行中 / 暴力袭击",
    ),
    ("Collision / Felony Hit-and-Run", "碰撞 / 重罪肇事逃逸"),
    ("Wanted Felony Subject Spotted", "发现通缉重犯"),
    ("10-99 OFFICER NEEDS ASSISTANCE", "10-99 警员求援"),
    ("10-80 PURSUIT IN PROGRESS", "10-80 追捕进行中"),
    ("10-31 CRIME IN PROGRESS", "10-31 犯罪进行中"),
    ("10-50 HIT-AND-RUN COLLISION", "10-50 肇事逃逸碰撞"),
    ("10-29 WANTED SUBJECT", "10-29 通缉对象"),
    ("Police", "警察"),
    ("Sheriff", "县警"),
    ("SWAT", "特警"),
    ("Fire", "消防"),
    ("EMS", "急救"),
    ("Police Department", "警察局"),
    ("Park Ranger", "公园巡警"),
    ("Corrections", "监狱警务"),
    ("Coast Guard", "海岸警卫队"),
    ("Security", "安保人员"),
    ("EMT / Paramedic", "急救员"),
    ("No stop", "暂无拦查"),
    ("Original", "原角色"),
    ("Swapped", "已切换"),
    ("Docket", "案卷"),
    ("Court Record", "法院记录"),
    ("Pending", "待审"),
    ("PENDING", "待审"),
    ("No callout", "暂无警情"),
    ("No suspect", "暂无嫌疑人"),
    ("No transport", "暂无押送车组"),
    (
        "On foot: travel to your precinct. In a vehicle: sets GPS route to your precinct.",
        "步行时前往所属警局；驾车时设置前往警局的导航。",
    ),
    (
        "Persisted career rank & department standing earned from stops, bookings, court rulings & callouts.",
        "根据执法拦查、登记、法院裁决和警情积累并保存警衔与部门评价。",
    ),
    (
        "Resolved convictions vs dismissed cases from your precinct bookings.",
        "查看警局登记案件的定罪与撤销统计。",
    ),
    (
        "Inspect pending and resolved court rulings for suspects you booked into custody.",
        "查看已登记嫌疑人的待审案件和法院裁决。",
    ),
    (
        "Book a detained suspect at a precinct or via Prisoner Transport to log cases here.",
        "在警局或通过押送车组登记嫌疑人后，案件将记录在此。",
    ),
    (
        "Switches back to your original player character (on foot only).",
        "切换回原来的玩家角色（仅步行时）。",
    ),
    (
        "Halts the nearest occupied civilian vehicle within 25 m and blips it.",
        "拦停 25 米内最近的载人民用车辆并标记。",
    ),
    (
        "Runs driver license, plate & Leonida warrant check via Dispatch.",
        "通过调度查询驾驶证、车牌及 Leonida 通缉记录。",
    ),
    (
        "Gives a verbal warning and scores your stop decision against the driver's record.",
        "口头警告，并按司机记录评价此次拦查。",
    ),
    (
        "Issues a $185 citation and scores your stop decision against the driver's record.",
        "开具 $185 罚单，并按司机记录评价此次拦查。",
    ),
    (
        "Orders driver out, scores the arrest decision, and places them into custody for booking.",
        "命令司机下车，评价逮捕决定并拘留登记。",
    ),
    (
        "Disarms and detains the closest non-player ped within 10 m and blips nearest precinct.",
        "缴械并拘留 10 米内最近 NPC，同时标记最近警局。",
    ),
    (
        "Sets GPS route to the nearest precinct drop-off (auto-books within 45 m!).",
        "导航至最近警局交接点（45 米内自动登记）。",
    ),
    (
        "Dispatches an AI Prisoner Transport cruiser to pick up and book your suspect.",
        "派遣 AI 押送车辆接收并登记嫌疑人。",
    ),
    (
        "Completes booking immediately, logs the case to the Court Docket, and awards career reputation.",
        "完成登记，将案件记录到法院案卷，并增加职业声望。",
    ),
    (
        "Check pending & resolved court outcomes for your booked suspects.",
        "查看已登记嫌疑人的待审及已裁决案件。",
    ),
    (
        "Releases the currently detained suspect to wander away.",
        "释放当前拘留的嫌疑人。",
    ),
    (
        "Automatically dispatches random 10-code Leonida callouts while On Duty.",
        "值勤时自动派发随机 10 代码警情。",
    ),
    (
        "Immediately dispatches a random 10-31, 10-50, 10-80, 10-29, or 10-99 callout.",
        "立即派发随机 10-31、10-50、10-80、10-29 或 10-99 警情。",
    ),
    (
        "Violent suspect attacking a civilian nearby.",
        "附近发生暴力嫌疑人袭击平民的警情。",
    ),
    (
        "Reckless driver fleeing the scene of a collision.",
        "危险驾驶人逃离碰撞现场。",
    ),
    (
        "Stolen vehicle fleeing at high speed — intercept and terminate pursuit.",
        "失窃载具高速逃逸，执行拦截和追捕。",
    ),
    (
        "Armed suspects firing weapons — Code 3 response requested.",
        "持械嫌疑人开火，请求 Code 3 响应。",
    ),
    (
        "Sets your map GPS waypoint to the active callout location.",
        "将地图导航目标设为当前警情地点。",
    ),
    (
        "Teleports you on foot ~20 m from the active callout scene.",
        "步行时传送至距离警情现场约 20 米的位置。",
    ),
    (
        "Marks the current callout Code 4, awards career reputation, and clears suspects/blips.",
        "将当前警情标为 Code 4，增加职业声望并清理标记和嫌疑人。",
    ),
    (
        "Switch the Law Enforcement and Call 911 parts of LFR on or off.",
        "开启或关闭 LFR 的职业执法及 911 呼叫功能。",
    ),
    (
        "Select to stream and deploy this emergency vehicle ahead of you.",
        "载入并在前方生成所选应急载具。",
    ),
    (
        "Select to equip this Law Enforcement model & save as your On-Duty uniform.",
        "装备所选执法角色模型并保存为值勤制服。",
    ),
    (
        "Select to step the 3-position slide switch upward (0 -> 1 -> 2 -> 3 -> 0).",
        "循环切换警灯警笛档位（0 → 1 → 2 → 3 → 0）。",
    ),
    (
        "Turns emergency lightbar and siren audio completely off.",
        "完全关闭应急灯和警笛。",
    ),
    (
        "Activates emergency lightbar with muted siren audio for silent approach & traffic stops.",
        "开启应急灯并静音警笛，用于静默接近和交通拦查。",
    ),
    (
        "Primary emergency lighting pattern with audible Wail siren and traffic awareness.",
        "主要应急灯效与长鸣警笛，并启用交通提醒。",
    ),
    (
        "Fast-flash Code-3 pattern, Yelp/Priority tone, enhanced reflections, and faster NPC traffic pull-over.",
        "Code-3 快闪灯效、短鸣或急促警笛，增强反光及 NPC 交通让行。",
    ),
    (
        "Manually switch active siren tone between Wail, Yelp, and Priority.",
        "手动切换长鸣、短鸣和急促警笛音调。",
    ),
    (
        "Fires a crisp airhorn burst that cleanly cuts over an active siren (also works holding vehicle horn).",
        "短鸣气笛覆盖当前警笛（按住车辆喇叭时也有效）。",
    ),
    (
        "Short manual siren wind-up burst to clear an intersection or warn traffic.",
        "短促警笛预警用于路口及交通提醒。",
    ),
    (
        "Slight fisheye, lens fringes, vignette and grain over the picture.",
        "使用轻微鱼眼、镜头色边、暗角和颗粒滤镜。",
    ),
    (
        "Record only while you are On Duty (10-8); otherwise whenever Bodycam Mode is on.",
        "仅值勤时录制；若关闭此限制，则记录仪开启时一直录制。",
    ),
    (
        "Your station's callsign and your badge number. Select for a new badge number.",
        "显示所属警局呼号和警员编号，可选择刷新编号。",
    ),
    (
        "Minimum time between 911 calls.",
        "两次 911 呼叫之间的最短间隔。",
    ),
    (
        "Go On Duty: suppresses wanted level, equips officer uniform & loadout, starts siren & dispatch.",
        "开始值勤：抑制通缉、装备警员制服和配装，开启警笛及调度。",
    ),
    (
        "3-stage emergency lightbar & siren slide-switch, Wail/Yelp/Priority tones, airhorn & horn-over-siren.",
        "三档应急警灯警笛、长鸣/短鸣/急促警笛、气笛与喇叭覆盖。",
    ),
    (
        "Police body camera mode: camera-feed look, REC / BODY CAM / date-time / unit ID overlay, optional chest mount.",
        "执法记录仪模式，摄像机滤镜、录制标识、日期时间、单位编号及可选胸前视角。",
    ),
    (
        "Choose your Leonida patrol station/agency, inspect Officer Career & Reputation, and view the Court Docket.",
        "选择 Leonida 警局、查看职业声望及法院案卷。",
    ),
    (
        "Spawn Police, Sheriff, SWAT, Fire & EMS vehicles, pick Law Enforcement models, restock loadout.",
        "生成警察、县警、特警、消防和急救载具，选择执法模型及补给配装。",
    ),
    (
        "Initiate traffic stops, run 10-28/10-29 ID checks, and make scored Warning / Citation / Arrest decisions.",
        "交通拦查、10-28/10-29 身份核查及警告、罚单、逮捕评价。",
    ),
    (
        "Detain suspects, drive to nearest precinct booking drop-off, or call a Prisoner Transport Unit.",
        "拘留嫌疑人，驾车前往最近警局登记点或呼叫押送车组。",
    ),
    (
        "Auto-dispatch toggle, 10-31 / 10-50 / 10-80 / 10-29 / 10-99 callouts, GPS/Code 3 respond, and Code 4 clear.",
        "自动派案、各 10 代码警情、导航或 Code 3 响应及 Code 4 结案。",
    ),
    (
        "Call Local Patrol or SWAT backup arriving in real police vehicles from 55–80 m away.",
        "呼叫普通巡逻或特警增援，警队从约 55–80 米处驾车到场。",
    ),
    (
        "On Duty, 3-stage lights/siren, patrol stations, traffic stops, arrests, callouts and backup.",
        "值勤、三档警灯警笛、警局、交通拦查、逮捕、警情和增援。",
    ),
];

const CRIME_DYNAMIC: Dictionary = &[
    ("Call Backup ({})", "呼叫增援（{}）"),
    ("Send Backup Home ({})", "遣散增援（{}）"),
    ("Crew morale {}/100", "成员士气 {}/100"),
    ("Funeral: {}", "葬礼：{}"),
    ("No soldiers - press {}", "暂无成员 · 按 {}"),
    ("Funds: {}", "资金：{}"),
    ("Call again: {}", "再次呼叫：{}"),
    ("Scan Nearby ({})", "扫描附近人员（{}）"),
    ("Trips -{}% | Score +{}%", "行程 -{}% · 得分 +{}%"),
    ("Squad Size (1-{})", "小队人数（1-{}）"),
    ("Odds {}% | ~{}", "成功率 {}% · 约 {}"),
    ("Bail All Arrested ({})", "保释全部被捕成员（{}）"),
    (
        "Slots: {} squads + {} recruit",
        "容量：{} 支小队 + {} 名招募者",
    ),
    ("RESCUE: Prison Break ({})", "救援：越狱行动（{}）"),
    ("Captive Elite: {}", "被拘禁精锐成员：{}"),
    ("Briefing ({}/4): {}", "简报（{}/4）：{}"),
    ("Claim Here as {}", "将当前位置设为 {}"),
    ("Pin Here: {}", "在此标记：{}"),
    ("Scout Waypoint: {}", "勘察地图标记：{}"),
    ("Wear Outfit Slot {}", "穿戴套装槽 {}"),
    ("Save Current Outfit -> Slot {}", "保存当前外观至套装槽 {}"),
    (
        "Emergency Instant Launder ({}% fee)",
        "紧急清洗资金（{}% 费用）",
    ),
    ("Owed (Family Payouts): {}", "待付家庭补偿：{}"),
    ("Next Weekly Payroll: {}", "下次每周薪资：{}"),
    (
        "Send {} Clean to {}'s Family",
        "支付 {} 合法资金给 {} 的家属",
    ),
    ("Keep {}'s 2nd Half ({})", "保留 {} 的另一半（{}）"),
    ("Rehire {}", "重新雇佣 {}"),
    ("Clean {} | Dirty {}", "合法资金 {} · 黑钱 {}"),
    ("{} out", "{} 人外出"),
    ("{}/{} owned", "{}/{} 已拥有"),
    ("{} owned", "{} 项已拥有"),
    ("{} active", "{} 项进行中"),
    ("{} jailed", "{} 人入狱"),
    ("{} found", "找到 {} 项"),
    ("{} msgs", "{} 条消息"),
    ("{} crew", "{} 名成员"),
    ("{} props", "{} 处房产"),
    ("{} ops", "{} 项行动"),
    ("{} mgrs", "{} 名经理"),
    ("{} pinned", "{} 个标记"),
    ("{} bases", "{} 处据点"),
    ("{} stores", "{} 家商店"),
    ("{} Rep", "{} 声望"),
    ("Rep {}", "声望 {}"),
    ("Morale {}", "士气 {}"),
    ("{} / {} / {}", "{} / {} / {}"),
    ("{} props | {}/{} tiers", "{} 处房产 · {}/{} 个等级"),
    ("{}/{} ({} running)", "{}/{}（{} 进行中）"),
    ("{} (Avail: {})", "{}（可用：{}）"),
    ("{} ({}% cut)", "{}（{}% 提成）"),
    ("Keep {} idle", "预留 {} 人待命"),
    ("Today {} / {}", "今天 {} / {}"),
    ("Clear {}", "清除 {}"),
    ("clock {}", "任务时钟 {}"),
    ("+{} Morale", "+{} 士气"),
    ("-{} Morale", "-{} 士气"),
    ("{} (no LOS)", "{}（不可见）"),
    ("{} custom", "{} 个自定义"),
    ("{} ({} jailed)", "{}（{} 人入狱）"),
];

const APPEARANCE_DYNAMIC: Dictionary = &[
    (
        "Restore ALL ({}) back to Body",
        "全部恢复为身体部件（{} 项）",
    ),
    ("{} saved", "已保存 {} 项"),
    ("{} pieces", "{} 件"),
    ("{} parts", "{} 个部件"),
    ("{} of this kind", "此类共 {} 项"),
    ("{} styles", "{} 款式"),
    ("Style {}", "款式 {}"),
    ("{} active", "{} 项启用"),
    ("{}/{} edited", "已编辑 {}/{}"),
    ("folder, {}", "文件夹 · {}"),
    ("Body sliders: {}", "体型滑块 · {}"),
    ("Take it off. ID {} {}", "脱下该部件。ID {} {}"),
    (
        "Choose to remove from Favorites. ID {} {}",
        "选择并移除收藏。ID {} {}",
    ),
    ("Toggle favorite. ID {} {}", "切换收藏。ID {} {}"),
    (
        "Become this character. Game name: {}  ID {}",
        "切换到此角色。游戏名称：{} · ID {}",
    ),
    (
        "Range {} to {}. Select to adjust live in real time.",
        "范围 {} 至 {}。选择实时调整。",
    ),
    (
        "Current: {} (range {}..{}). Applies live at 60 FPS with zero outfit rebuild.",
        "当前：{}（范围 {} 至 {}）。实时应用，无需重建服装。",
    ),
];

const LFR_DYNAMIC: Dictionary = &[
    ("{} | Rep {}", "{} · 声望 {}"),
    ("Rep {} ({})", "声望 {}（{}）"),
    ("{}% acc | {} booked", "{}% 准确率 · {} 已登记"),
    ("{} conv / {} dism", "{} 定罪 / {} 撤案"),
    ("{} pending / {} total", "{} 待审 / {} 共计"),
    ("{} * ACTIVE", "{} · 当前警局"),
    ("{} | {} case(s)", "{} · {} 案件"),
    ("{} unit(s)", "{} 个车组"),
    ("{} issued", "{} 已开具"),
    ("{} booked", "{} 已登记"),
    ("{} pending", "{} 待审"),
    ("{} active", "{} 在场"),
    ("{} (en route)", "{}（在途）"),
    ("{} resolved", "{} 已完成"),
    ("{} cases", "{} 案件"),
    ("Stage 2 ({})", "2 档（{}）"),
    ("Stage 3 ({})", "3 档（{}）"),
    ("Officer Rank: {}", "警衔：{}"),
    ("Case #{} — {}", "案件 #{} · {}"),
    (
        "Active station: {}. Shift — Stops:{} Arrests:{} Calls:{}.",
        "所属警局：{}。本次值勤 · 拦查 {}、逮捕 {}、警情 {}。",
    ),
    (
        "Current assignment: {} — {}. Pick from 4 Leonida agencies.",
        "当前所属：{} · {}。可选择 4 个 Leonida 执法单位。",
    ),
    (
        "Good calls: {} | Bad calls: {} | Warnings: {} | Citations: {} | Callouts: {}.",
        "正确决策 {} · 错误决策 {} · 警告 {} · 罚单 {} · 警情 {}。",
    ),
    (
        "{} — District: {} (saved across sessions).",
        "{} · 辖区：{}（跨会话保存）。",
    ),
    ("Agency: {} | Charge: {}", "所属单位：{} · 指控：{}"),
    (
        "Dial 911 as a civilian: police come to you or your map waypoint. On duty, {} calls backup.",
        "平民身份拨打 911 至当前位置或地图标记。值勤时，{} 呼叫增援。",
    ),
    (
        "Civilian 911 calls ({} off duty): police to you or your waypoint.",
        "平民 911 呼叫（非值勤时 {}），警员前往你的位置或地图标记。",
    ),
];

const CRIME_MORE: Dictionary = &[
    (
        "Send 1-10 soldiers to your waypoint or a district, or lead the job yourself. Jobs take in-game hours.",
        "向地图标记或指定区域派遣 1–10 名成员，也可亲自带队。任务按游戏内时间推进。",
    ),
    (
        "Call your cars, boat and aircraft (the last one you called is at the top), buy more, rides.",
        "呼叫、购买车辆、船只、飞行器或选择乘坐，最近呼叫的载具位于列表顶部。",
    ),
    (
        "Up to 6 job managers plus up to 2 Recruiters who keep bringing in soldiers (by Rep).",
        "最多 6 名任务经理和最多 2 名负责按声望招募成员的招募者。",
    ),
    (
        "Standing orders for the whole crew: the Lethality Directive and a fence for each kind of loot.",
        "设置全体成员的常设指令，包括交战规则和各战利品的销赃渠道。",
    ),
    (
        "Gang colour, notifications, crew speech, keys.",
        "设置帮派颜色、通知、成员对话与键位。",
    ),
    (
        "Testing tools: Rep, unlock tiers, finish jobs, skip job time, release jailed crew, log your position.",
        "调试工具：声望、等级解锁、完成任务、跳过时间、释放被监禁成员及记录位置。",
    ),
    (
        "Answer what your people ask of you (yes pays, no hurts morale), and see crew morale.",
        "回复成员请求并查看士气。接受需付费，拒绝会降低士气。",
    ),
    (
        "Each soldier's page: call them, send them home, pay bail or cut them loose.",
        "各成员的详情页，支持召集、遣散、保释或解除关系。",
    ),
    (
        "Recent dispatches, payouts, bailouts, requests and manager reports.",
        "查看近期派遣、分红、保释、请求及经理报告。",
    ),
    (
        "Manage unlocked High-Profile Specialists & syndicate contacts.",
        "管理已解锁的重要专家与集团联系人。",
    ),
    (
        "Spawns Available soldiers next to you, armed; they follow you and ride along.",
        "在玩家附近召唤待命成员，提供装备并跟随、同行。",
    ),
    (
        "Your followers walk off and are Available again.",
        "遣散跟随成员，使其恢复待命。",
    ),
    (
        "Reinforcements fight back when you get hurt; Hang Out only follows you.",
        "增援模式在玩家受到攻击时反击；跟随模式只会跟随。",
    ),
    (
        "Immediately stands down all nearby syndicate soldiers & clears any accidental friendly aggro (works even holding grenades).",
        "命令附近集团成员立即停战，并清除意外友军敌意。",
    ),
    (
        "Shifts mission odds, KIA vs jail risk, and Professional/Ruthless Alignment.",
        "调整任务成功率、阵亡与入狱风险及专业/冷酷倾向。",
    ),
    (
        "Pick who buys each kind of loot: Tyrone, Yasmani, a street fence, a broker or a collector.",
        "选择各类战利品的收购渠道：Tyrone、Yasmani、街头销赃者、中介或收藏家。",
    ),
    (
        "Once per in-game day (1–5 stars, needs 3 idle crew): send a visible Aircraft, Car, or Boat crew firing rifles & RPGs to pin the wanted search area while you escape!",
        "每游戏日一次（1–5 星，需要 3 名待命成员），派遣对应载具小队牵制游戏内警方。",
    ),
    (
        "Automatically matches your current vehicle/medium: Aircraft/Jet in the air, Harbor Gunboat on water, or Same-Lane Road Ambush on land! Or pick a specific override below.",
        "自动匹配当前载具和环境：空中、水上或地面；也可在下方指定响应类型。",
    ),
    (
        "The colour gang vehicles are painted in, and crew markers.",
        "设置帮派载具与成员标记颜色。",
    ),
    (
        "Everything / Digest (manager news bundled every few minutes) / Quiet (own jobs only).",
        "全部 / 摘要（经理消息定时汇总）/ 安静（仅自有任务）。",
    ),
    (
        "How often control hints show (ride prompts, bail-out, boarding): Always, Occasional (default), or Never. Zero notifications during cutscenes.",
        "设置乘坐、跳伞、登乘等提示频率：始终、偶尔（默认）或从不。过场动画中不提示。",
    ),
    (
        "Drivers, pilots, soldiers and managers say short lines over their heads (or as subtitles): greetings, reports, requests, fight callouts.",
        "司机、飞行员、成员及经理的问候、报告、请求和交战台词以头顶文字或字幕显示。",
    ),
    (
        "Choose which button or key names Crime Syndicate shows: Auto (last device used), PlayStation (Triangle / L1), Xbox (Y / LB), or Keyboard (F / K).",
        "设置按键显示：自动（最近设备）、PlayStation（△/L1）、Xbox（Y/LB）或键盘（F/K）。",
    ),
    (
        "Use the normal outside third-person follow camera behind the helicopter when riding as a passenger (still lets you toggle first-person). Game default keeps the interior cabin view.",
        "乘坐直升机时使用外部第三人称跟随摄像机，仍可切换第一人称。游戏默认使用机舱内部视角。",
    ),
    (
        "Choose what opens on D-Pad Up / Up Arrow: Syndicate OS or Stock GTA Phone. Press Y / Triangle / Tab anytime while holding the phone to switch between both!",
        "设置方向键上打开集团界面或游戏原生手机；持有手机时按 Y/△/Tab 切换。",
    ),
    (
        "Equip robbery masks & balaclavas on Prison Break strike soldiers, Pilot Vega, and the freed prisoner when armed (gracefully skips incompatible models).",
        "为越狱行动成员、飞行员 Vega 和获释人员装备适配的行动面罩。",
    ),
    (
        "Your drivers and pilots ask now and then during rides.",
        "司机和飞行员有时会在行程中提出请求。",
    ),
    ("Add 50 Rep.", "增加 50 声望。"),
    ("Add 250 Rep.", "增加 250 声望。"),
    ("Add 1000 Rep.", "增加 1000 声望。"),
    (
        "Reset Rep to 0 (crew you already have stays).",
        "将声望重置为 0，现有成员保留。",
    ),
    (
        "Raise Rep to the top tier: elite soldiers, 96 crew, 6 squad managers + 1 Recruiter (7 max).",
        "将声望升至最高级，解锁精锐成员、96 人规模及最多 7 名经理/招募者。",
    ),
    (
        "Bring every running job back now (normal success/fail rolls, one per second).",
        "立即逐项结算进行中的任务，沿用原版成功率和结算规则。",
    ),
    (
        "Free every jailed soldier without paying bail.",
        "无需支付保释金释放所有被监禁成员。",
    ),
    (
        "Moves the syndicate's job clock 3 game hours ahead (not the world clock).",
        "集团任务时钟前进 3 游戏小时，游戏世界时间保持。",
    ),
    (
        "Test money for investments and the garage.",
        "用于投资及车库的测试资金。",
    ),
    (
        "Looks up the game model for each garage vehicle and writes it to the mod log.",
        "查询各车库载具的游戏模型并记录至 MOD 日志。",
    ),
    (
        "Adds 4 test soldiers to the roster (up to the crew cap).",
        "向成员名单增加 4 名测试成员，遵循成员上限。",
    ),
    (
        "Marks every garage vehicle as bought (no money taken).",
        "将全部车库载具标记为已购买。",
    ),
    (
        "Shows the nearest called vehicle's lock state, stolen flag, driver and stage (also in the mod log).",
        "查看最近呼叫载具的车锁、追踪状态、驾驶员及当前阶段，并记录日志。",
    ),
    (
        "Sets Armory, Intel Network and Front Businesses back to level 0 (no refund), to test them from the start.",
        "将军械库、情报网络及经营据点等级恢复为 0（不退款）。",
    ),
    (
        "Waive vehicle call-in fees in Garage and Military Jet for this session.",
        "本次会话免收车库及战机呼叫费用。",
    ),
    (
        "The vehicle you called last, called again in one press.",
        "一键再次呼叫最近一次呼叫的载具。",
    ),
    (
        "With a called car, bike, or helicopter near you and its driver or pilot still around: you ride as a passenger to your map waypoint.",
        "已呼叫的车辆、摩托车或直升机及驾驶员在附近时，可作为乘客前往地图标记。",
    ),
    (
        "Sitting in a gang car you called: it goes straight to your map waypoint.",
        "乘坐已呼叫的帮派车辆时，直接前往地图标记。",
    ),
    (
        "Upgraded: called vehicles come out of the gang's shop with more engine power (+30%), run-flat tyres and the gang colour. Street: stock.",
        "强化车辆具有 +30% 引擎动力、防爆胎及帮派颜色；街头模式为原厂。",
    ),
    (
        "Travel to your Luxury Yacht, send your boat/Sea Heli there, set it as your spawn point, or arm up from the deck.",
        "前往豪华游艇，派遣船只或水上直升机前往、设置出生点或在甲板装备武器。",
    ),
    (
        "Scrambles your stolen P-996 LAZER onto Wild Hog Airfield's runway (green blip & waypoint).",
        "在 Wild Hog 机场跑道召唤拥有的 P-996 LAZER（绿色地图标记及导航）。",
    ),
    (
        "Any car, bike, or boat cuts job trips 25%, an aircraft 50%. Each vehicle adds 3% to every score (max 15%).",
        "车辆、摩托车或船只可缩短任务行程 25%，飞行器为 50%。每款载具增加 3% 得分，最多 15%。",
    ),
    (
        "Select to make it the gang colour. Gang vehicles you call get it as their tint (experimental: how it looks varies by vehicle).",
        "选择帮派颜色，之后呼叫的帮派车辆采用此喷涂（实际效果因车型而异）。",
    ),
    (
        "Paints the vehicle you are sitting in with the gang colour.",
        "为当前乘坐的载具喷涂帮派颜色。",
    ),
    (
        "Marks your soldiers, backup and drivers on the map and radar in the gang colour (named), so you can tell them from the enemy.",
        "以帮派颜色在地图及雷达标记成员、增援和司机。",
    ),
    (
        "Mods can't recolour NPC clothing yet (the game's outfit items have no colour we can set), so only vehicles take the gang colour.",
        "当前帮派颜色支持载具喷涂，暂不支持 NPC 服装颜色。",
    ),
    (
        "Tyrone pays 130% for drugs, Yasmani 130% for jewelry. Mods can't read which fences your save has unlocked yet, so every fence is offered.",
        "Tyrone 与 Yasmani 对应特定战利品可支付 130%，目前列表提供全部销赃渠道。",
    ),
    (
        "Scans the living people within 12 m for soldiers and Operations Managers.",
        "扫描 12 米内存活人员，提供可招募成员与行动经理。",
    ),
    (
        "More soldiers: better odds and a bigger haul, but each takes a cut.",
        "成员越多，任务成功率和收益越高，同时每人需要分红。",
    ),
    (
        "Major multi-step heists with real casualty risk: Steal a Luxury Yacht (25 crew, 10 wins) and Steal a Military Jet (50 crew, 30 wins).",
        "多阶段高风险行动：豪华游艇（25 人、10 次胜利）和军用战机（50 人、30 次胜利），包含原版伤亡机制。",
    ),
    (
        "Cycle primary heavy weapon category (Sniper Rifle, Assault Rifle, Shotgun, SMG / LMG).",
        "循环选择主武器类别（狙击步枪、突击步枪、霰弹枪、冲锋枪/轻机枪）。",
    ),
    (
        "Cycle secondary heavy weapon category (automatically kept distinct from Big Arm #1).",
        "循环选择第二主武器类别，自动与第一主武器区分。",
    ),
    (
        "Cycle sidearm category (Heavy Pistol, Tactical Sidearm, Magnum Revolver).",
        "循环选择随身武器类别（重型手枪、战术手枪、马格南左轮）。",
    ),
    (
        "Arms you immediately with your chosen Boat Armory loadout + 8 Frag Grenades.",
        "立即装备当前游艇军械库配装和 8 枚手雷。",
    ),
    (
        "Grow your syndicate and watch SYNDICATE OS Messages for incoming contacts.",
        "发展集团，并在集团成员消息中关注新联系人。",
    ),
    (
        "Calls just this soldier to your side as backup.",
        "只召唤此成员至玩家身旁增援。",
    ),
    (
        "This soldier leaves you and is Available again.",
        "遣散此成员，使其恢复待命。",
    ),
    (
        "Pays their bail from your cash.",
        "使用资金支付此成员保释金。",
    ),
    (
        "Removes them from the crew for good.",
        "将此成员永久移出集团。",
    ),
    (
        "Calls a gang SUV with 3 managers (2 if your partner is nearby) to cruise around and brief you on High-Risk Ops. Always repeatable.",
        "呼叫搭乘 3 位经理（伙伴在附近时为 2 位）的集团 SUV，进行高风险行动简报，可重复使用。",
    ),
    (
        "View prep checklists, odds, launch The Yacht Job or Military Jet Heist, or manage your owned Yacht & P-996 LAZER.",
        "查看准备进度及成功率，启动游艇或战机行动，管理已拥有的游艇与 P-996 LAZER。",
    ),
    (
        "Managers always leave at least this many soldiers idle for Crew Diversion, backup, or manual ops (default 3; select to cycle 0-6).",
        "经理始终预留一定数量的待命成员用于牵制、增援或手动任务，默认 3 人，可循环设置 0–6 人。",
    ),
    (
        "Up to 6 squad managers (Alpha-Foxtrot, 16 soldiers each, concurrent ops) + 1 Recruitment manager (7 max).",
        "最多 6 位小队经理（Alpha–Foxtrot，每队 16 人且可并行任务）及 1 位招募经理。",
    ),
    (
        "Select to cycle order (Idle / Gang Raids / Jewelry / Convoys / Ransom / Recruiter).",
        "循环选择常设任务：待命 / 帮派行动 / 珠宝 / 车队 / 赎金 / 招募。",
    ),
    (
        "Jump into the live SUV briefing dialogue with your managers.",
        "进入 SUV 中与经理进行现场简报对话。",
    ),
    (
        "Summon the Manager SUV to cruise and discuss The Yacht Job (always repeatable).",
        "呼叫经理 SUV，乘坐并讨论游艇行动，可重复使用。",
    ),
    (
        "Summon the Manager SUV to cruise and discuss the Leonida Reserve Bank Heist.",
        "呼叫经理 SUV，乘坐并讨论 Leonida 储备银行劫案。",
    ),
    (
        "Summon the Manager SUV to cruise and discuss the Military Jet Heist (always repeatable).",
        "呼叫经理 SUV，乘坐并讨论军用战机劫案，可重复使用。",
    ),
    (
        "Summon the Manager SUV to cruise and plan Operation Skyfall (Airbase Strike + Midair Senator Kidnapping).",
        "呼叫经理 SUV，规划天幕行动的空军基地和空中阶段。",
    ),
    (
        "Summon the Manager SUV to cruise and plan Operation Debt Ceiling (High-Altitude Lazer Orbital Strike).",
        "呼叫经理 SUV，规划高空 Lazer 债务上限行动。",
    ),
    (
        "Summon the Manager SUV to cruise and plan Operation Debt Ceiling.",
        "呼叫经理 SUV，规划债务上限行动。",
    ),
    (
        "Toggle between interior cabin view and exterior 3rd-person orbit camera during the private jet flight.",
        "在私人飞机行程中切换机舱内景与外部第三人称环绕摄像机。",
    ),
    (
        "Pick Meet up with Managers to call the gang SUV.",
        "选择与经理会面以呼叫集团 SUV。",
    ),
    (
        "Head straight onto your Calder CB69 Superyacht deck (living crew, dancers, Captain & moored fleet).",
        "直接前往 Calder CB69 超级游艇甲板，包含船员、船长和停泊船队。",
    ),
    (
        "Sets Yacht waypoint and sends your gang Speedboat or Sea Helicopter straight to your CB69.",
        "设置游艇导航，并派遣集团快艇或水上直升机前往 CB69。",
    ),
    (
        "Moves CB69 + Sea Sparrow + Speedboat + Jet Ski together (works remotely; beaches auto-offset offshore + beach pickup!).",
        "同时迁移 CB69、Sea Sparrow、快艇和摩托艇，支持远程及海滩附近偏移。",
    ),
    (
        "Instantly finishes an active Calder CB69 fleet relocation.",
        "立即完成当前 Calder CB69 船队迁移。",
    ),
    (
        "When On, you spawn directly on your Calder CB69 deck on game start and after respawning.",
        "开启后在游戏启动或复活时直接出现在 Calder CB69 甲板。",
    ),
    (
        "Pick 2 Big Arms (Sniper / Assault / Shotgun / SMG-LMG) + 1 Small Arm and arm up on deck.",
        "在甲板选择两种主武器及一种随身武器并装备。",
    ),
    (
        "Toggle loud exterior music & deck radio aboard your Calder CB69 Superyacht.",
        "切换 Calder CB69 超级游艇的外部音乐及甲板电台。",
    ),
    (
        "Cycle live GTA VI radio stations playing on your Calder CB69 Superyacht speakers.",
        "切换 Calder CB69 游艇扬声器播放的游戏原生电台。",
    ),
    (
        "Equip real wearable GTA VI Scuba Gear (wetsuit/tank/goggles/flippers) with full underwater air, restoring your outfit when stowed.",
        "装备原生潜水服、气瓶、护目镜及脚蹼并获得水下供气；收起时恢复原外观。",
    ),
    (
        "Save up to 3 character outfits and equip them cleanly at your Safehouses or Vice Tower HQ.",
        "保存最多 3 套角色服装，在安全屋或 Vice Tower 总部应用。",
    ),
    (
        "Advances the clock +8 hours, heals you, clears wanted level, and triggers a game autosave at any owned Safehouse or Vice Tower HQ.",
        "在安全屋或 Vice Tower 总部休息：时间前进 8 小时、治疗、清除通缉并自动存档。",
    ),
    (
        "Equip the outfit saved in this Wardrobe slot.",
        "穿戴此衣柜槽位保存的套装。",
    ),
    (
        "Save everything your character is currently wearing into this slot.",
        "将当前角色全部穿戴保存到此槽位。",
    ),
    (
        "Restores all built-in Safehouse, HQ & Front Business coordinates back to default.",
        "将全部原生安全屋、总部及经营据点坐标恢复默认。",
    ),
    (
        "Clean Vault feeds your GTA VI wallet, BuckMe bank, Safehouses, Vice Tower HQ & Weekly Payroll. Dirty Cash covers Garage, Armory, Heist Preps & Front Businesses.",
        "合法金库资金用于钱包、BuckMe 银行、安全屋、Vice Tower 总部及薪资；集团黑钱用于车库、军械库及行动准备和经营据点。",
    ),
    (
        "Delegates your $10,000/day Vault laundering to an Operations Manager automatically (automatically replaced once you unlock The Accountant!).",
        "将每日 $10,000 金库资金清洗自动交由行动经理处理，解锁会计师后自动由其接管。",
    ),
    (
        "Keep the fallen soldier's unpaid second half in the Syndicate treasury.",
        "在集团金库中保留阵亡成员未支付的另一半分红。",
    ),
    (
        "Syndicate inbox and original specialist actions",
        "集团消息收件箱及原版专家操作",
    ),
    ("Original phone property actions", "原手机房产操作"),
    ("Original passenger prompt action", "原版乘客提示操作"),
    ("Mark all messages as read", "将所有消息标为已读"),
    (
        "Use map waypoint to navigate to the property.",
        "使用地图导航前往房产。",
    ),
    ("Fly Lazer to Vice City", "驾驶 Lazer 前往 Vice City"),
    (
        "Part 1: Low Dogfight (<320m)",
        "第一阶段：低空交战（<320m）",
    ),
    (
        "Part 2: Climb & Destroy Satellite",
        "第二阶段：爬升及卫星行动",
    ),
    (
        "Part 3: Defend Wild Hog & Land",
        "第三阶段：防守 Wild Hog 并降落",
    ),
    ("Aircraft", "飞行器"),
    ("Car", "汽车"),
    ("Boat", "船只"),
    ("Jet Crew (Lazer)", "战机组（Lazer）"),
    ("Semi Blockade", "重型卡车封锁"),
    ("Tactical Chopper", "战术直升机"),
    ("Chopper", "直升机"),
    ("Cruiser", "巡逻车"),
    ("Patrol Boat", "巡逻艇"),
    ("Jet", "战机"),
    ("Armory", "军械库"),
    ("Intel Network", "情报网络"),
    ("Front Businesses", "经营据点"),
    ("Cars", "汽车"),
    ("Motorcycles", "摩托车"),
    ("Boats", "船只"),
    ("Skyfall Jet", "天幕行动战机"),
    ("Prison Break Chopper", "越狱行动直升机"),
    ("Skyfall Soldier Sortie", "天幕行动成员出动"),
    ("Sniper Rifle", "狙击步枪"),
    ("Assault Rifle", "突击步枪"),
    ("Shotgun", "霰弹枪"),
    ("SMG / LMG", "冲锋枪 / 轻机枪"),
    ("Heavy Pistol", "重型手枪"),
    ("Tactical Sidearm", "战术手枪"),
    ("Magnum Revolver", "马格南左轮"),
    ("The Yacht Job", "游艇任务"),
    ("Military Jet Heist", "军用战机劫案"),
    ("Leonida Reserve Bank Heist", "Leonida 储备银行劫案"),
    (
        "Operation Skyfall (Senator Armstrong)",
        "天幕行动（Armstrong 参议员）",
    ),
    (
        "Operation Debt Ceiling (Orbital Strike)",
        "债务上限行动（轨道打击）",
    ),
    ("Yacht Elite CQB Training", "游艇精锐近距离交战训练"),
    (
        "Harbor Patrol Bribe & Coastal Intel",
        "港口巡逻费用与沿海情报",
    ),
    (
        "Airfield Inside Man & Security Keycards",
        "机场内应与通行卡",
    ),
    (
        "Military Jet Elite Air-Raid Training",
        "军用战机精锐空中训练",
    ),
    (
        "Radar Jammer & Extraction Chopper",
        "雷达干扰机与撤离直升机",
    ),
    ("Vault Blueprints & Thermal Drill Rig", "金库蓝图与热力钻机"),
    ("Bank Elite Vault-Breach Training", "银行精锐金库训练"),
    ("Armored Getaway & Traffic Blackout", "装甲撤离与交通断电"),
    ("Prison Chopper Extraction Rig", "监狱直升机撤离设备"),
    ("Penitentiary Guard Shift Intel", "监狱警卫交班情报"),
    ("Not picked", "尚未选择"),
    ("Speedboat (+10%)", "快艇（+10%）"),
    ("Sea Heli (+20%)", "水上直升机（+20%）"),
    ("SUV Pickup -> Wild Hog", "SUV 接送至 Wild Hog"),
    ("Wild Hog Helipad", "Wild Hog 直升机坪"),
    ("Flying to Prison", "飞往监狱"),
    ("Prison Rescue", "监狱救援"),
    ("Chopper Escape", "直升机撤离"),
    ("Debrief & Waiting SUV", "总结及等待 SUV"),
    ("Willing Soldier", "可招募成员"),
    ("Elite Soldier", "精锐成员"),
    ("Uninterested", "无意加入"),
    ("Low / Non-Lethal", "低 / 非致命"),
    ("High Lethality", "高致命性"),
    ("Drugs", "违禁品"),
    ("Jewelry", "珠宝"),
    ("Marked Bills", "标记钞票"),
    ("Ransom", "赎金"),
    ("Fast & Safe drop", "快速安全交接"),
    ("Balanced handoff", "均衡交接"),
    ("High-Value (risky)", "高价值（高风险）"),
    ("Street Fence", "街头销赃者"),
    ("Black Market Broker", "黑市中介"),
    ("High-End Collector", "高端收藏家"),
    ("Gang Base Raid", "帮派据点突袭"),
    ("Jewelry Heist", "珠宝劫案"),
    ("Armored Convoy Hit", "装甲车队行动"),
    ("VIP Ransom Op", "VIP 赎金行动"),
    ("International Syndicate Op", "国际集团行动"),
    ("Map Waypoint", "地图标记"),
    ("Vice Beach Strip", "Vice Beach 街区"),
    ("Port Gellhorn Docks", "Port Gellhorn 码头"),
    ("Starfish Island Estates", "Starfish Island 住宅区"),
    ("Leonida Keys Highway", "Leonida Keys 公路"),
    ("Little Cuba Warehouse", "Little Cuba 仓库"),
    ("Runs Gang Raids", "派发帮派据点行动"),
    ("Runs Jewelry Heists", "派发珠宝行动"),
    ("Runs Convoy Hits", "派发车队行动"),
    ("Runs Ransom Ops", "派发赎金行动"),
    ("Recruiter", "招募经理"),
    ("Launders Cash", "清洗集团资金"),
    ("Clean. In and out.", "快速完成并撤离。"),
    ("No witnesses", "不留目击者"),
    ("Digest (bundled)", "摘要（汇总）"),
    ("Quiet (own jobs only)", "安静（仅自有任务）"),
    ("OPEN", "开启"),
    ("PASS", "通过"),
    ("ISSUE", "问题"),
    ("SKIP", "跳过"),
    ("Keyboard", "键盘"),
    ("Vice Tower HQ", "Vice Tower 总部"),
    ("Gas Station", "加油站"),
    ("Restaurant", "餐厅"),
    ("Gym", "健身房"),
    ("Pawn Shop", "当铺"),
    ("Nightclub", "夜总会"),
    ("Choose Route", "选择路线"),
    ("Soviet Jet Crew", "苏联战机机组"),
    ("Fly Lazer Yourself", "亲自驾驶 Lazer"),
    ("Fly to Mile Zero", "飞往 Mile Zero"),
    ("Destroy Base Jets", "摧毁基地战机"),
    ("Escape Airspace", "撤离空域"),
    ("Board Jet -> VCIA", "登机前往 VCIA"),
    ("VCIA Boarding", "VCIA 登机"),
    ("Climb to Drop Zone", "爬升至行动降落区"),
    ("Midair Confrontation", "空中对峙"),
    ("Sticky Bomb & Bailout", "黏弹与跳伞撤离"),
    ("Parachute & Surrender", "跳伞与投降"),
];

const APPEARANCE_MORE: Dictionary = &[
    (
        "Choose who edits and presets apply to: Current Player, Jason, or Lucia. Live when spawned nearby; staged and auto-applied on spawn/switch when offline.",
        "选择编辑或应用预设的目标角色：当前玩家、Jason 或 Lucia。角色在附近时实时应用，未加载时暂存并在生成或切换后应用。",
    ),
    (
        "The preset this character wears now, with its folder path.",
        "查看此角色当前使用的预设及其文件夹路径。",
    ),
    (
        "Save your whole look under a name, in folders, and put it on again later.",
        "将完整外观按名称保存到文件夹，以便以后再次穿戴。",
    ),
    (
        "Your starred clothes, hair, makeup, tattoos and body morphs for this character. Press Tab (KB) or Y/Triangle (controller) while browsing to star any part.",
        "查看此角色的收藏服装、头发、妆容、纹身和体型预设。浏览时按 Tab 或手柄 Y/△ 收藏。",
    ),
    (
        "Become any person or animal in the game, or go back to your own character.",
        "切换至游戏中的人物或动物模型，或恢复自己的角色。",
    ),
    (
        "See what you wear, take it off, and try on any clothes or accessories.",
        "查看当前穿戴、脱下衣物及试穿服装或配饰。",
    ),
    (
        "Change the body itself: head, shape, hair, makeup, skin, tattoos.",
        "编辑头部、体型、头发、妆容、皮肤及纹身。",
    ),
    (
        "Your own models from the custom_models folder, sorted as the clothes and body parts are.",
        "查看 custom_models 文件夹内按服饰和身体部件类别整理的自定义模型。",
    ),
    (
        "Gives this character the clothes and body from before the first change you made here.",
        "将此角色恢复到首次使用本菜单修改前的服装和身体状态。",
    ),
    (
        "How trying on works, what the lists show, and a tool for debugging.",
        "设置试穿方式、列表内容及调试工具。",
    ),
    (
        "Takes off all clothes and puts on the custom models that have test = yes in their model.txt.",
        "试用 model.txt 中标记 test = yes 的自定义部件。",
    ),
    (
        "Everything this character wears. Choose a piece to take it off.",
        "查看此角色当前穿戴的全部物品，选择可脱下。",
    ),
    (
        "All clothes and accessories made for a man or a woman, whichever you are now.",
        "显示适配当前角色性别的服装和配饰。",
    ),
    (
        "Puts on the next complete outfit the game has for this character. Choose again for another.",
        "为当前角色换上下一套原生套装，可重复切换。",
    ),
    (
        "All clothes in the game by kind. Those made for another body may look wrong.",
        "按类型浏览游戏内全部服装，部分其它模型专用服装可能不适配。",
    ),
    (
        "Hats, glasses, masks, jewelry, bags and gear, by kind.",
        "按类别浏览帽子、眼镜、面罩、首饰、包袋及装备。",
    ),
    (
        "Complete outfits from the game. One replaces everything you wear.",
        "游戏原生完整套装，应用后替换当前穿戴。",
    ),
    (
        "One long list of all clothes. Type a part of a name, color or ID.",
        "统一浏览全部服装，输入名称、颜色或 ID 搜索。",
    ),
    (
        "For people who know the ID of a piece: type it, or browse every piece by ID.",
        "输入已知部件 ID 或按 ID 浏览全部部件。",
    ),
    (
        "Every part this body is made of. Choose one to swap, restyle, hide or name it.",
        "查看当前身体的全部部件，选择可替换、改款、隐藏或命名。",
    ),
    (
        "All 13 body regions and 539 game morph presets. Camera: Right Stick turns & moves up/down, LT/RT (L2/R2) zooms (KB: Ins/Del, Home/End, Num9/Num3).",
        "浏览 13 个体型区域及 539 款原生体型预设。手柄右摇杆旋转和上下移动，LT/RT（L2/R2）缩放；键盘 Insert/Delete 旋转、小键盘 +/− 缩放、小键盘 9/3 调高度。",
    ),
    (
        "36 real-time continuous native body sliders + CBBE-compatible starter presets. Smooth Left/Right adjustment with zero outfit rebuild; automatically yields if vi_body / CBBE is installed.",
        "36 个实时原生体型滑块和兼容 CBBE 的预设。左右平滑调节，无需重建服装；安装 vi_body / CBBE 时自动让出控制。",
    ),
    (
        "Scale character height cleanly from 0.50x to 2.00x (or restore to exact Vanilla 1.00x) with zero frame flicker — locks CPed::SetMatrix, ApplyScale, and crSkeleton::m_Parent together so body & head stay in lockstep alongside CBBE / bbc-mods.",
        "调节身高至 0.50x–2.00x 或恢复原版 1.00x，同时保持身体和头部比例同步并兼容 CBBE / bbc-mods。",
    ),
    (
        "Scale head size independently from 25% (Pinhead) to 300% (Donkey Kong Mode), or restore to Vanilla (100%). Scales SKEL_Head and all face/eye/hair descendants cleanly after CBBE / vi_body.",
        "独立调节头部大小至 25%–300%，或恢复原版 100%，兼容 CBBE / vi_body。",
    ),
    (
        "Sculpt live FACIAL/FB face bones (jaw, chin, cheekbones, eyes, brows, lips, mouth width, face width/length) + starter presets. Works alongside CBBE / vi_body, Head Size Scale, and live facial expressions!",
        "实时编辑下颌、下巴、颧骨、眼眉、嘴唇、脸部宽度和长度，并提供初始预设。",
    ),
    (
        "Tune live dynamic breast jiggle motion from 0% (Frozen/Off) to 250% (Maximum), with 100% = Vanilla. Uses EMA rest-pose tracking so static CBBE/Wardrobe breast shapes NEVER stretch while dynamic bounce scales cleanly.",
        "调节胸部动态物理至 0%–250%，100% 为原版，保持静态体型不变。",
    ),
    (
        "Auto-align scaled characters cleanly during bbc-mods intimacy (Pelvis / Oral / Hand contact detection) + manual X/Y/Z fine-tune (±50 cm in 2 cm steps, plus bindable align_* hotkeys).",
        "特殊场景中自动对齐不同体型的角色，并支持 X/Y/Z 手动微调（±50 cm，每次 2 cm）及快捷键。",
    ),
    (
        "Only the kinds of body parts this body has now, and only those made for a man or a woman, whichever you are.",
        "显示此角色当前使用的身体部件种类及适配部件。",
    ),
    (
        "Every body part in the game (head, hair, skin, makeup, tattoos, marks). Parts made for another body may look wrong or not show.",
        "浏览全部头部、头发、皮肤、妆容、纹身和痕迹等身体部件。其它模型专用部件可能不适配。",
    ),
    (
        "Become anyone: a random person, animal or other model.",
        "随机切换游戏中的人物、动物或其它模型。",
    ),
    (
        "All people: story characters, people in the streets, workers, gangs.",
        "浏览剧情人物、街头行人、工作者和帮派成员。",
    ),
    (
        "All animals. Not all of them can move well on land.",
        "浏览全部动物，部分动物无法在陆地正常活动。",
    ),
    (
        "Models that are neither sorted people nor animals.",
        "浏览未归类为人物或动物的模型。",
    ),
    (
        "Puts on the next complete outfit the game has for this character.",
        "为当前角色换上下一套游戏原生服装。",
    ),
    (
        "Turns you back into your own character.",
        "切回自己的原角色。",
    ),
    (
        "On: you try things on first, and they go away unless you keep them. Off: a choice is worn at once.",
        "开启时先试穿，确认保留后才正式穿戴；关闭时直接穿戴。",
    ),
    (
        "On: pieces are chosen on a screen like the game's wardrobe, with a camera. Off: in plain lists.",
        "开启时在带摄像机的衣柜界面试穿；关闭时采用普通列表。",
    ),
    (
        "On: while the menu is open, the camera frames the character. Controller: Right Stick turns & moves up/down, LT/RT (L2/R2) zooms. KB: Ins/Del turn, Home/End zoom, Num9/Num3 or Shift+Home/End up/down.",
        "开启时摄像机聚焦角色。手柄右摇杆旋转和上下移动，LT/RT（L2/R2）缩放。键盘 Insert/Delete 旋转、小键盘 +/− 缩放、小键盘 9/3 调高度。",
    ),
    (
        "On: the lists leave out clothes made for the other main character. Off: they show both.",
        "开启时仅列出当前角色适配的服装；关闭时显示两个主角的服装。",
    ),
    (
        "On: a new hat takes the old hat off. Off: pieces are worn on top of each other and may overlap.",
        "开启时新部件替换相同部位的旧部件；关闭时叠加穿戴，可能出现重叠。",
    ),
    (
        "Cycles Full / Clothing Only / Body Only. Full: clothes + body. Clothing Only: clothes/accessories only (keeps hair/skin/body/tattoos). Body Only: persists body parts, morphs & body/genital hair while leaving clothes free for the regular wardrobe.",
        "循环完整外观 / 仅服装 / 仅身体。完整包含服装与身体；仅服装保留头发、皮肤、身体及纹身；仅身体持久化身体设置，原生衣柜仍可更衣。",
    ),
    (
        "Not needed to play. Looks for NPC clothes again after a game update. It explains itself and asks first; choose it again to stop.",
        "游戏更新后可重新扫描 NPC 服装，开始前会显示说明并询问，重复选择可停止。",
    ),
    (
        "Undoes a replacement: this person is who they were before.",
        "撤销角色替换，恢复原角色。",
    ),
    (
        "Replace this person with any person or animal in the game.",
        "将当前角色换为游戏中的人物或动物模型。",
    ),
    (
        "Closes the menu and asks for an ID (8 letters and digits), an ID and a style, or a name from the game's files.",
        "关闭当前菜单并输入 8 位字母数字 ID、部件及款式 ID，或游戏文件中的名称。",
    ),
    (
        "Every piece of clothing and every body part, sorted by ID.",
        "按 ID 排序显示全部服装和身体部件。",
    ),
    (
        "Become a random one from all the sections below.",
        "从下方全部类别随机选择模型。",
    ),
    (
        "Become a random one from this list. With a search: from what it found.",
        "从当前列表随机选择模型；搜索后仅在搜索结果中选择。",
    ),
    (
        "Everything in this section in one list. Type to search by name, color or ID.",
        "统一显示此类别的全部部件，可按名称、颜色或 ID 搜索。",
    ),
    (
        "Pieces of this kind whose type the game doesn't say.",
        "游戏内未提供细分类的此类部件。",
    ),
    (
        "No piece matches. Settings may hide some.",
        "暂无匹配部件，部分部件可能被设置隐藏。",
    ),
    (
        "Part of the body: taking it off removes part of the character.",
        "身体部件，移除会改变角色外观。",
    ),
    (
        "Star or unstar this part for the current character.",
        "切换此角色对此部件的收藏状态。",
    ),
    (
        "Opens the body editor, the same one as in the main menu: hair, skin, shape and the rest.",
        "打开身体编辑器，编辑头发、皮肤、体型等。",
    ),
    (
        "Hides this part for a moment, so you see which one it is.",
        "暂时隐藏此部件，以便确认其位置。",
    ),
    (
        "Goes through all parts of the same kind one by one. Undone unless you keep one.",
        "逐一试用同类部件，确认前可以还原。",
    ),
    (
        "Goes through the colors and variants of this same part.",
        "切换此部件的颜色和样式。",
    ),
    (
        "Star or unstar this body part or morph for the current character.",
        "切换此身体部件或体型预设的收藏状态。",
    ),
    (
        "Your own name for this kind of part, used in all lists. Leave it empty to get the usual name back.",
        "为此类部件设置自定义名称，应用到列表。留空恢复原名。",
    ),
    (
        "If this is really clothing: moves every piece of this kind from the body to the clothes.",
        "将此类部件从身体分类移到服装分类。",
    ),
    (
        "Your models in this section, on the wardrobe screen.",
        "在衣柜界面浏览此类别的自定义模型。",
    ),
    (
        "Every starred part for this character in one list. Select to wear; press Tab (KB) or Y/Triangle (controller) to unstar.",
        "显示当前角色全部收藏。选择后穿戴，按 Tab 或手柄 Y/△ 取消收藏。",
    ),
    (
        "Search your starred parts for this character and choose one to remove it.",
        "搜索此角色的收藏部件并选择移除。",
    ),
    (
        "Removes every favorite for this character (other characters keep theirs). Asks once more.",
        "清除此角色全部收藏，保留其他角色收藏，执行前二次确认。",
    ),
    (
        "No pieces reported on this character.",
        "此角色未报告任何穿戴部件。",
    ),
    ("Press Backspace to go back.", "按 Backspace 返回。"),
    (
        "Off: safe standard range (-1.0 to +1.0). On: extended BodySlide range (-1.5 to +2.2).",
        "关闭时使用标准范围（-1.0 至 +1.0）；开启时扩展 BodySlide 范围（-1.5 至 +2.2）。",
    ),
    (
        "Clears all continuous body slider overrides for this character and restores vanilla stock shape.",
        "清除此角色全部连续体型滑块修改，恢复原版体型。",
    ),
    (
        "Returns this single channel to vanilla stock (0.00).",
        "将此滑块恢复原版值（0.00）。",
    ),
    (
        "Opens this preset: wear, persist across switches/loads, hotkey, rename, move or delete it.",
        "打开预设，支持穿戴、角色切换和读档持久化、快捷键、重命名、移动及删除。",
    ),
    (
        "Asks for a name, then makes a folder here.",
        "输入名称后在此新建文件夹。",
    ),
    ("A folder of presets.", "外观预设文件夹。"),
    (
        "Presets made in the launcher. They change only the clothes.",
        "启动器制作的服装预设。",
    ),
    (
        "Closes the menu and asks for a new name.",
        "关闭当前菜单并输入新名称。",
    ),
    (
        "Deletes the folder and every preset in it. Asks once more.",
        "删除此文件夹及全部预设，执行前二次确认。",
    ),
    (
        "Save a look first: open the menu and choose Presets.",
        "先打开菜单选择预设，保存一套外观。",
    ),
    (
        "Choose to go through the five preset hotkeys. The keys themselves are set in the launcher.",
        "循环选择五个预设快捷键槽。",
    ),
    (
        "Auto-reapplies this preset for Jason or Lucia across character switches, save loads, and forced outfit changes.",
        "在 Jason 或 Lucia 切换角色、读档和剧情换装后自动重新应用此预设。",
    ),
    (
        "Keeps the name, but saves how this character looks now in it. The old look is lost.",
        "以当前角色外观替换此预设内容，名称保持不变。",
    ),
    (
        "Puts this preset in another folder.",
        "将此预设移动到其它文件夹。",
    ),
    (
        "Asks once more. A deleted preset can't be brought back.",
        "执行前再次确认，删除后无法恢复。",
    ),
    ("Moves the preset here.", "将预设移动到此处。"),
    ("Make one first: New folder.", "先通过新建文件夹创建目标。"),
    (
        "Enter/A wear  B back  Tab/Y fav  RS turn+height  LT-RT zoom",
        "Enter/A 穿戴 · B 返回 · Tab/Y 收藏 · 右摇杆旋转/升降 · LT/RT 缩放",
    ),
    (
        "T-shirts, shirts, hoodies and other things worn on the upper body.",
        "T 恤、衬衫、连帽衫等上身服装。",
    ),
    (
        "Jackets, coats, vests and capes, worn over a top.",
        "夹克、大衣、背心和披风等外套。",
    ),
    (
        "Pants, shorts, skirts, leggings and tights.",
        "长裤、短裤、裙装、打底裤及紧身袜。",
    ),
    (
        "Pieces that cover the whole body: dresses, swimsuits, costumes. They replace tops and bottoms.",
        "连衣裙、泳装等完整服装，替换上衣和下装。",
    ),
    ("Bras, underwear, lingerie and socks.", "内衣与袜类。"),
    ("Shoes and boots.", "鞋靴。"),
    (
        "Body armor for the torso, arms and legs.",
        "躯干及四肢护甲。",
    ),
    (
        "Hats, helmets, bandanas, headphones and wigs.",
        "帽子、头盔、头巾、耳机和假发。",
    ),
    ("Sunglasses, glasses and goggles.", "太阳镜、眼镜及护目镜。"),
    ("Masks and face wraps.", "面罩及面部包裹配饰。"),
    ("Gloves.", "手套。"),
    (
        "Necklaces, rings, watches, bracelets, piercings and body chains.",
        "项链、戒指、手表、手链、穿孔饰品和身体链。",
    ),
    (
        "Backpacks, straps, loot bags and parachutes.",
        "背包、肩带、袋子和降落伞。",
    ),
    (
        "Belt buckles and things hung on a belt.",
        "腰带扣及腰带挂件。",
    ),
    (
        "Holsters, gun straps, slings, cameras and lights.",
        "枪套、武器背带、相机及灯具。",
    ),
    (
        "Small things: badges, pins, patches, tags, neckwear, towels, aprons.",
        "徽章、胸针、补丁、挂牌、颈饰、毛巾和围裙等配饰。",
    ),
    (
        "Pieces of a kind the mod has no section for.",
        "未归入现有类别的部件。",
    ),
    (
        "Kinds you gave your own name.",
        "已设置自定义名称的部件类别。",
    ),
    (
        "Kinds the mod knows nothing about. Try one on and give it a name.",
        "未知类别，可试穿并自行命名。",
    ),
    (
        "Hair on the head, face and body. The style and the color of the same hair are side by side.",
        "头发、面部及身体毛发，相同类别的发型和发色相邻排列。",
    ),
    (
        "Makeup for the face, eyes, lips and body.",
        "脸部、眼部、嘴唇及身体妆容。",
    ),
    (
        "Skin tone, tan, freckles, dirt, water and other layers on the skin.",
        "肤色、晒痕、雀斑、污渍、水分及其它皮肤图层。",
    ),
    (
        "Tattoos by place: where on the body, then which side.",
        "按身体位置及左右侧分类的纹身。",
    ),
    ("Piercings that are part of the body.", "身体穿孔饰品。"),
    (
        "Eyeballs give the color. Eye caps are the lids around them.",
        "眼球控制颜色，眼周部件控制眼睑外观。",
    ),
    (
        "Whole heads: another head is another face.",
        "完整头部模型，切换后呈现不同面容。",
    ),
    (
        "The skin and shape of the torso and arms under the clothes.",
        "服装下的躯干和手臂皮肤及形状。",
    ),
    (
        "The skin and shape of the hips and legs under the clothes.",
        "服装下的臀部和腿部皮肤及形状。",
    ),
    ("Fingernails and toenails.", "手指甲和脚趾甲。"),
    (
        "Hairstyles, hair color, color of the skin under short hair, and hair accessories.",
        "发型、发色、短发下的皮肤颜色及发饰。",
    ),
    (
        "Eyebrow hair, its color, and eyebrow makeup.",
        "眉毛、眉色及眉妆。",
    ),
    (
        "Eyelashes, their color, and lash makeup.",
        "睫毛、睫毛颜色及妆容。",
    ),
    (
        "The color of all skin. Pick the one that matches the head.",
        "全部皮肤颜色，请选择与头部匹配的颜色。",
    ),
    (
        "Suntan, sunburn, spray tan and peeling skin.",
        "晒黑、晒伤、美黑及脱皮效果。",
    ),
    (
        "Water, oil and lotion: makes the skin shiny.",
        "水、油和乳液等皮肤光泽效果。",
    ),
    ("Dirt and mud on the skin.", "皮肤上的污渍和泥土。"),
    (
        "Freckles, moles, liver spots, mottling and vitiligo.",
        "雀斑、痣、色斑及色素变化。",
    ),
    ("The main characters as NPC models.", "主角的 NPC 模型。"),
    ("Everyone with a name in the story.", "剧情中的具名角色。"),
    (
        "Men you meet in the streets, by who they are and how rich they look.",
        "街头男性角色，按身份和服饰风格分类。",
    ),
    (
        "Women you meet in the streets, by who they are and how rich they look.",
        "街头女性角色，按身份和服饰风格分类。",
    ),
    (
        "Men at work: police, drivers, shop and bar staff, guards.",
        "男性工作者：警员、司机、店员、酒吧工作人员和守卫。",
    ),
    (
        "Women at work: police, drivers, shop and bar staff, guards.",
        "女性工作者：警员、司机、店员、酒吧工作人员和守卫。",
    ),
    ("Gang members.", "帮派成员。"),
    (
        "Men made for one mission. The name is the game's short name of the mission.",
        "特定任务男性角色，名称为游戏任务简称。",
    ),
    (
        "Women made for one mission. The name is the game's short name of the mission.",
        "特定任务女性角色，名称为游戏任务简称。",
    ),
    (
        "Models that fit no other section.",
        "无法归入其它类别的模型。",
    ),
    ("Body sliders: Jason", "体型滑块 · Jason"),
    ("Body sliders: Lucia", "体型滑块 · Lucia"),
    ("Breasts & Chest", "胸部"),
    ("Butt & Hips", "臀胯"),
    ("Waist, Belly & Abs", "腰腹及腹肌"),
    ("Legs & Arms", "四肢"),
    ("Torso & Proportions", "躯干与比例"),
    (
        "Continuous bust size, height, spacing, cleavage, roundness, and chest fullness/muscle.",
        "连续调节胸部大小、高度、间距、轮廓、圆润度及胸肌。",
    ),
    (
        "Continuous butt projection, fullness, glute lift, hip width, height, and curves.",
        "连续调节臀部形状、饱满度、提升、胯宽、高度及曲线。",
    ),
    (
        "Continuous waist snatch, belly flatness/fullness, abs sculpt, and obliques.",
        "连续调节腰部、腹部饱满度、腹肌及侧腰。",
    ),
    (
        "Continuous thigh, calf, upper arm, biceps, triceps, and forearm fullness/muscle.",
        "连续调节大腿、小腿、上臂、肱二头肌、肱三头肌及前臂形状。",
    ),
    (
        "Continuous shoulders, back/lats, neck thickness/traps, and head scale.",
        "连续调节肩部、背部、颈部及头部比例。",
    ),
    ("Breast Size", "胸部大小"),
    ("Breast Height (Perk / Sag)", "胸部高度"),
    ("Breast Spacing (Close / Wide)", "胸部间距"),
    ("Cleavage / Push-Up", "胸部聚拢 / 提升"),
    ("Breast Roundness", "胸部圆润度"),
    ("Chest Height", "胸部高度"),
    ("Chest Fullness / Volume", "胸部饱满度"),
    ("Chest / Pecs Muscle", "胸肌"),
    ("Butt Shape / Projection", "臀部形状"),
    ("Butt Size / Fullness", "臀部大小 / 饱满度"),
    ("Glute Muscle / Lift", "臀肌 / 提升"),
    ("Hip Width", "胯部宽度"),
    ("Hip Height", "胯部高度"),
    ("Hip Curves / Volume", "胯部曲线 / 体积"),
    ("Hip Muscle", "胯部肌肉"),
    ("Waist Width (Neg=Snatched)", "腰部宽度"),
    ("Belly (Neg=Flat, Pos=Full)", "腹部饱满度"),
    ("Abs / Core Sculpt", "腹肌 / 核心塑形"),
    ("Obliques / Side Abs", "侧腹肌"),
    ("Thigh Thickness / Curves", "大腿厚度 / 曲线"),
    ("Thigh / Quad Muscle", "大腿肌肉"),
    ("Calf Volume", "小腿体积"),
    ("Calf Muscle", "小腿肌肉"),
    ("Upper Arm Fullness", "上臂饱满度"),
    ("Upper Arm Muscle", "上臂肌肉"),
    ("Biceps Peak", "肱二头肌"),
    ("Triceps Definition", "肱三头肌"),
    ("Face Width", "面部宽度"),
    ("Face Length", "面部长度"),
    ("Jaw Width & Size", "下颌宽度与大小"),
    ("Chin Length & Forward", "下巴长度与突出度"),
    ("Cheekbones (Fullness & Lift)", "颧骨饱满度与提升"),
    ("Eye Size", "眼睛大小"),
    ("Eye Spacing", "眼距"),
    ("Brow Height & Arch", "眉毛高度及弧度"),
    ("Lip Fullness", "嘴唇饱满度"),
    ("Mouth Width", "嘴部宽度"),
    ("Restore Face to Vanilla (Default)", "恢复原版脸部"),
    ("Sculpted / Sharp Jaw", "立体下颌"),
    ("Soft / Doll Face", "柔和娃娃脸"),
    ("Runway Model", "时装模特脸型"),
    ("Caricature / Stylized", "风格化脸型"),
    ("Auto (Pelvis / Oral / Hand)", "自动（多部位接触）"),
    ("Pelvis <-> Pelvis", "骨盆对齐"),
    ("Oral (Mouth <-> Pelvis)", "口部接触对齐"),
    ("Hand <-> Pelvis", "手部接触对齐"),
    ("Idle (no close contact)", "待命（未近距离接触）"),
    ("Oral (Head -> Partner Pelvis)", "头部与伙伴对齐"),
    ("Oral (Partner Head -> Pelvis)", "伙伴头部与骨盆对齐"),
    ("Hand -> Partner Pelvis", "手部与伙伴骨盆对齐"),
    ("Partner Hand -> Pelvis", "伙伴手部与骨盆对齐"),
];

const LFR_MORE: Dictionary = &[
    ("Internal Affairs Watch", "内务监察"),
    ("Exemplary", "模范"),
    ("Good Standing", "良好"),
    ("Probationary Review", "见习考核"),
    ("VCPD Vice Beach Precinct", "VCPD Vice Beach 分局"),
    ("Leonida Keys Sheriff's Office", "Leonida Keys 县警局"),
    ("Port Gellhorn Police Dept", "Port Gellhorn 警察局"),
    ("Leonida Highway Patrol", "Leonida 公路巡警"),
    ("Vice Beach", "Vice Beach 区"),
    ("Key Lento", "Key Lento 区"),
    ("Port Gellhorn", "Port Gellhorn 区"),
    ("Belville Highway Corridor", "Belville 公路辖区"),
];

// 动态字段只在固定原文外壳完整匹配后翻译；插值按原值保留。
// 例如玩家名称、车型、文件路径、模型 ID、价格及按键不会被全局替换。
fn format_dynamic(value: &str, source: &str, translated: &str) -> Option<String> {
    let mut parts = source.split("{}").peekable();
    let prefix = parts.next()?;
    let mut rest = value.strip_prefix(prefix)?;
    let mut fields = Vec::new();
    while let Some(separator) = parts.next() {
        let (field, next) = if parts.peek().is_none() {
            (rest.strip_suffix(separator)?, "")
        } else {
            // 相邻占位符无法确定分界，拒绝推测。
            if separator.is_empty() {
                return None;
            }
            rest.split_once(separator)?
        };
        if field.is_empty() {
            return None;
        }
        fields.push(field);
        rest = next;
    }
    if !rest.is_empty() || fields.is_empty() {
        return None;
    }
    // 无前缀的短状态字段必须从数值开始，避免翻译名称等任意文本。
    if prefix.is_empty()
        && !fields[0]
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_digit() || matches!(ch, '$' | '+' | '-'))
    {
        return None;
    }
    let mut output = String::new();
    let mut parts = translated.split("{}");
    output.push_str(parts.next()?);
    for field in fields {
        output.push_str(field);
        output.push_str(parts.next()?);
    }
    if parts.next().is_some() {
        return None;
    }
    Some(output)
}

fn exact(value: &str, dict: Dictionary) -> Option<&'static str> {
    dict.iter()
        .find(|(source, _)| *source == value)
        .map(|(_, translated)| *translated)
}

fn lookup(value: &str, dict: Dictionary, more: Dictionary, dynamic: Dictionary) -> Option<String> {
    exact(value, dict)
        .or_else(|| exact(value, more))
        .or_else(|| exact(value, COMMON))
        .map(str::to_owned)
        .or_else(|| {
            dynamic
                .iter()
                .find_map(|(source, translated)| format_dynamic(value, source, translated))
        })
}

fn translate_parts(
    value: &str,
    separator: &str,
    translate: impl Fn(&str) -> Option<String>,
) -> Option<String> {
    if !value.contains(separator) {
        return None;
    }
    let mut changed = false;
    let result = value
        .split(separator)
        .map(|part| {
            translate(part).map_or_else(
                || part.to_owned(),
                |translated| {
                    changed |= translated != part;
                    translated
                },
            )
        })
        .collect::<Vec<_>>()
        .join(separator);
    changed.then_some(result)
}

pub(super) fn crime_text(value: &str, english: bool) -> String {
    if english {
        return value.into();
    }
    let lookup_crime = |text: &str| lookup(text, CRIME, CRIME_MORE, CRIME_DYNAMIC);
    lookup_crime(value)
        .or_else(|| translate_parts(value, " | ", lookup_crime))
        .unwrap_or_else(|| value.into())
}

fn appearance_atom(value: &str) -> Option<String> {
    lookup(value, APPEARANCE, APPEARANCE_MORE, APPEARANCE_DYNAMIC).or_else(|| {
        // 原版 SHOP 标题使用大写，普通页标题最多十五字符（末尾为省略号）。
        if !value.chars().any(char::is_lowercase) {
            if let Some((_, translated)) = APPEARANCE
                .iter()
                .chain(APPEARANCE_MORE)
                .find(|(source, _)| source.eq_ignore_ascii_case(value))
            {
                return Some((*translated).into());
            }
        }
        if value.ends_with('…') && value.chars().count() == 15 {
            if let Some((_, translated)) =
                APPEARANCE
                    .iter()
                    .chain(APPEARANCE_MORE)
                    .find(|(source, _)| {
                        source.chars().count() > 15
                            && format!(
                                "{}…",
                                source.chars().take(14).collect::<String>().trim_end()
                            ) == value
                    })
            {
                return Some((*translated).into());
            }
        }
        None
    })
}

fn appearance_line(value: &str) -> Option<String> {
    appearance_atom(value)
        .or_else(|| {
            value
                .strip_suffix("  [Favorited]")
                .filter(|id| id.starts_with("ID "))
                .map(|id| format!("{id}  [已收藏]"))
        })
        .or_else(|| {
            // 只对原版分类路径翻译；未知自定义名称、服装名和模型名保留。
            let (top, _) = value.split_once(" / ")?;
            if ![
                "Tops",
                "Outerwear",
                "Bottoms",
                "Full outfits",
                "Underwear",
                "Footwear",
                "Armor",
                "Headwear",
                "Eyewear",
                "Face wear",
                "Hands",
                "Jewelry",
                "Bags",
                "Belts",
                "Gear",
                "Extras",
                "Special",
                "Body parts",
                "Body shape",
                "Hair",
                "Makeup",
                "Skin",
                "Marks",
                "Tattoos",
                "Piercings",
            ]
            .iter()
            .any(|key| key.eq_ignore_ascii_case(top))
            {
                return None;
            }
            translate_parts(value, " / ", appearance_atom)
        })
        .or_else(|| translate_parts(value, " · ", appearance_atom))
}

pub(super) fn appearance_text(value: &str, english: bool) -> String {
    if english {
        return match value {
            "All 13 body regions and 539 game morph presets. Camera: Right Stick turns & moves up/down, LT/RT (L2/R2) zooms (KB: Ins/Del, Home/End, Num9/Num3)." =>
                value.replace("Home/End", "Num+/Num-"),
            "On: while the menu is open, the camera frames the character. Controller: Right Stick turns & moves up/down, LT/RT (L2/R2) zooms. KB: Ins/Del turn, Home/End zoom, Num9/Num3 or Shift+Home/End up/down." =>
                value.replace("Home/End zoom, Num9/Num3 or Shift+Home/End", "Num+/Num- zoom, Num9/Num3"),
            _ => value.into(),
        };
    }
    appearance_line(value)
        .or_else(|| translate_parts(value, "\n", appearance_line))
        .unwrap_or_else(|| value.into())
}

fn lfr_atom(value: &str) -> Option<String> {
    let status = |text: &str| exact(text, LFR).or_else(|| exact(text, LFR_MORE));
    if let Some(callsign) = value.strip_suffix(" * ACTIVE") {
        if !callsign.is_empty()
            && callsign
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
        {
            return Some(format!("{callsign} · 当前警局"));
        }
    }
    if let Some((rank, rep)) = value.split_once(" | Rep ") {
        if let Some(rank) = status(rank) {
            return Some(format!("{rank} · 声望 {rep}"));
        }
    }
    if let Some(rank) = value.strip_prefix("Officer Rank: ") {
        if let Some(rank) = status(rank) {
            return Some(format!("警衔：{rank}"));
        }
    }
    if let Some((rep, standing)) = value
        .strip_prefix("Rep ")
        .and_then(|rest| rest.strip_suffix(')'))
        .and_then(|rest| rest.split_once(" ("))
    {
        return Some(format!(
            "声望 {rep}（{}）",
            status(standing).unwrap_or(standing)
        ));
    }
    for (prefix, label) in [("Stage 2 (", "2 档"), ("Stage 3 (", "3 档")] {
        if let Some(tone) = value
            .strip_prefix(prefix)
            .and_then(|rest| rest.strip_suffix(')'))
        {
            return Some(format!("{label}（{}）", status(tone).unwrap_or(tone)));
        }
    }
    if let Some((agency, charge)) = value
        .strip_prefix("Agency: ")
        .and_then(|rest| rest.split_once(" | Charge: "))
    {
        return Some(format!(
            "所属单位：{agency} · 指控：{}",
            status(charge).unwrap_or(charge)
        ));
    }
    lookup(value, LFR, LFR_MORE, LFR_DYNAMIC)
}

pub(super) fn lfr_fallback(value: &str, english: bool) -> String {
    if english {
        return value.into();
    }
    lfr_atom(value)
        .or_else(|| translate_parts(value, " | ", lfr_atom))
        .unwrap_or_else(|| value.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn dictionaries_have_unique_nonempty_entries() {
        for dictionary in [
            COMMON,
            CRIME,
            APPEARANCE,
            LFR,
            CRIME_MORE,
            APPEARANCE_MORE,
            LFR_MORE,
            CRIME_DYNAMIC,
            APPEARANCE_DYNAMIC,
            LFR_DYNAMIC,
        ] {
            let mut unique = BTreeSet::new();
            for (source, translated) in dictionary {
                assert!(!source.is_empty() && !translated.is_empty());
                assert!(unique.insert(source), "{source}");
                assert_eq!(
                    source.matches("{}").count(),
                    translated.matches("{}").count(),
                    "{source}"
                );
            }
        }
    }

    #[test]
    fn hosted_camera_descriptions_use_the_approved_keyboard_controls() {
        let descriptions: Vec<_> = APPEARANCE.iter().chain(APPEARANCE_MORE.iter())
            .filter(|(source, _)| source.contains("Home/End"))
            .collect();
        assert_eq!(descriptions.len(), 2);
        for (source, _) in descriptions {
            let english = appearance_text(source, true);
            let chinese = appearance_text(source, false);
            assert!(!english.contains("Home/End"));
            assert!(english.contains("Num+/Num-"));
            assert!(!chinese.contains("Home/End"));
            assert!(chinese.contains("小键盘 +/−"));
        }
        assert_eq!(appearance_text("Home/End", true), "Home/End");
    }

    #[test]
    fn native_english_and_opaque_user_data_are_unchanged() {
        for translate in [crime_text, appearance_text, lfr_fallback] {
            for sample in [
                "71458D0B04B43BE6",
                "0x00BA1234",
                "My blue hat",
                "BlueHat_NPC",
                "MOD: Jacket_03",
                "Call Backup (F11)",
                "Items / Player folder",
                "Tops / T-shirts",
            ] {
                assert_eq!(translate(sample, true), sample);
            }
            for sample in [
                "71458D0B04B43BE6",
                "0x00BA1234",
                "My blue hat",
                "BlueHat_NPC",
                "MOD: Jacket_03",
            ] {
                assert_eq!(translate(sample, false), sample);
            }
        }
    }

    #[test]
    fn crime_native_static_and_formatted_fields_keep_values() {
        assert_eq!(crime_text("Syndicate Vault", false), "集团金库");
        assert_eq!(
            crime_text("Clean $1,234 | Dirty $500", false),
            "合法资金 $1,234 · 黑钱 $500"
        );
        assert_eq!(crime_text("Crew morale 70/100", false), "成员士气 70/100");
        assert_eq!(crime_text("Call Backup (F11)", false), "呼叫增援（F11）");
        assert_eq!(
            crime_text("Send $340 Clean to Maria's Family", false),
            "支付 $340 合法资金给 Maria 的家属"
        );
        assert_eq!(crime_text("BlueHat active", false), "BlueHat active");
    }

    #[test]
    fn appearance_categories_hash_marks_and_camera_details() {
        assert_eq!(appearance_text("CLOTHES", false), "服装");
        assert_eq!(
            appearance_text("Appearance: Ja…", false),
            "角色外观 · Jason"
        );
        assert_eq!(appearance_text("Tops / T-shirts", false), "上衣 / T 恤");
        assert_eq!(
            appearance_text("2 styles · 2/2 · on now", false),
            "2 款式 · 2/2 · 穿戴中"
        );
        assert_eq!(
            appearance_text("ID 12345678  [Favorited]\nHair", false),
            "ID 12345678  [已收藏]\n毛发"
        );
        assert_eq!(
            appearance_text("Personal folder / Tops", false),
            "Personal folder / Tops"
        );
        assert_eq!(
            appearance_text("Custom models / BlueHat 01", false),
            "Custom models / BlueHat 01"
        );
        assert_eq!(
            appearance_text("Camera in the menu", false),
            "菜单中的摄像机"
        );
    }

    #[test]
    fn lfr_dynamic_status_keeps_callsign_and_numbers() {
        assert_eq!(lfr_fallback("Officer Rank: Cadet", false), "警衔：警校学员");
        assert_eq!(lfr_fallback("Cadet | Rep 20", false), "警校学员 · 声望 20");
        assert_eq!(
            lfr_fallback("Rep 20 (Probationary Review)", false),
            "声望 20（见习考核）"
        );
        assert_eq!(
            lfr_fallback("2-KING-4 * ACTIVE", false),
            "2-KING-4 · 当前警局"
        );
        assert_eq!(lfr_fallback("10-99", false), "10-99");
        assert_eq!(
            lfr_fallback("Agency: LKSO | Charge: Active Felony Warrant", false),
            "所属单位：LKSO · 指控：有效重罪通缉令"
        );
    }
}
