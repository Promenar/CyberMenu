# PoliceMenu

简体中文 · [English](README.md)

PoliceMenu 是通过 **Darner** 运行的 GTA VI Xbox Series **1.0.2.1** 的 Windows x64 单机工具菜单。这个修改版加入了中英文界面、可搜索的载具和物品目录、逐项快捷键、角色工具和带车传送。本快照在基于 [Darner v2026.12.12.03](https://git.gtahub.st/TrustNo1/Darner/releases/tag/v2026.12.12.03) 且使用原生 DLL 模组加载器的构建中测试。

![中文载具目录，显示分类筛选、搜索和车型详情](docs/screenshots/vehicles-zh.png)

## 安装与启动

| 步骤 | 操作 |
| --- | --- |
| 1. 准备 | 使用 Windows x64、通过 `rustup` 安装 Rust，并安装 Visual Studio Build Tools 的 **使用 C++ 的桌面开发**工作负载和 Windows SDK。准备可运行的 Darner 和自己的匹配版 Xbox 游戏文件。 |
| 2. 构建 | 克隆仓库后，在项目根目录运行下方构建命令。仓库的工具链版本和锁文件与本次构建验证一致。 |
| 3. 安装 | 关闭 Darner。在 `darner.exe` 旁创建 `mods`，将 `target\x86_64-pc-windows-msvc\release\xinput1_4.dll` 复制为 `mods\MandyMenu.dll`。更新时先备份旧 DLL。 |
| 4. 启动 | 用下方 PowerShell 命令启用玩法功能组并运行。先填写 Darner 目录和 `game_scarlett_master.exe` 的路径。 |
| 5. 打开菜单 | 进入可操作场景后按 **F4**。菜单顶部的语言按钮可切换简体中文和英文。 |
| 6. 核对加载 | 在 Darner 启动日志中查看 `Mod MandyMenu loaded`。使用独立模组目录的 Darner 打包版本按其说明选择目录和启用选项。 |
| 7. 更新或移除 | 关闭 Darner 后替换或移除 `mods\MandyMenu.dll`。单次禁用可在本次启动环境设置 `VICTORY_SPAWN=0`。 |

```powershell
git clone https://github.com/Promenar/MandyMenu.git
Set-Location MandyMenu
cargo build --locked --release -p mandymenu --target x86_64-pc-windows-msvc
```

```powershell
$darnerDir = 'C:\Path\To\Darner'
$gameExe = 'C:\Path\To\game_scarlett_master.exe'
$modsDir = Join-Path $darnerDir 'mods'
New-Item -ItemType Directory -Path $modsDir -Force | Out-Null
Copy-Item -LiteralPath 'target\x86_64-pc-windows-msvc\release\xinput1_4.dll' `
    -Destination (Join-Path $modsDir 'MandyMenu.dll')

$env:DARNER_MODS = '1'
$env:DARNER_NO_MODS = '0'
$env:VICTORY_SPAWN = '1'
$featureGroups = @(
    'AMMO_C5', 'RAGDOLL_C6', 'VEHICLE_C7', 'BODY_C8', 'TRAVEL_C9',
    'RESOURCES', 'BUCKME', 'VEHICLE_COMPLETE', 'DRIVING'
)
foreach ($group in $featureGroups) {
    [Environment]::SetEnvironmentVariable("MANDYMENU_$group", '1', 'Process')
}
& (Join-Path $darnerDir 'darner.exe') run $gameExe --execute
```

## 操作与设置

| 按键或路径 | 用途 |
| --- | --- |
| **F4** | 打开或关闭 PoliceMenu。 |
| **Q / E**、**↑ / ↓**、**← / →** | 切换页签、选择条目和调节数值。 |
| **Enter**、**Esc**、鼠标 | 执行或进入选中项、返回或关闭，以及点击和滚轮浏览。 |
| **K** | 在当前条目就地录入或清除快捷键。支持普通单键和现有组合键。点击按键框可录入方向键、Enter、Esc 或 Tab。具体车型、物品和收藏外观可分别绑定。 |
| **F3** | 键位空闲时默认绑定自动驾驶。宿主已占用 F3 时，可在载具页用 **K** 改键。 |
| **F2**、**F11**、**F12** | 可按宿主键位选择绑定。本地测试分别用于治疗和修车、穿墙、地图标记传送。 |
| **Windows 文档 → `MandyMenu`** | 默认数据目录。`VICTORY_SPAWN_DATA` 可指定其它目录。`menu-v3.txt` 保存偏好，`menu-hotkeys-v2.txt` 保存绑定，首次读取时兼容原 `menu-hotkeys-v1.txt`，`mandymenu.log` 记录启动和执行结果。 |
| `previews/` | 数据目录下的可选缩略图缓存。目录可用文本和元数据浏览，缺图时显示占位。 |

## 已在游戏中验证

以下是各轮测试中已观察到的结果。后续改动和补测范围见下一节。

| 功能 | 已观察到的结果 |
| --- | --- |
| 菜单、治疗与通缉操作 | 菜单可导航，治疗和清除通缉生效。切换到 NPC 后也能通过一键治疗恢复生命。 |
| 弹药操作 | 已持有武器一键补弹、无限备弹实测通过。 |
| 随身现金与维修 | 测试场景中可增加随身现金和维修载具。现金可用额度受游戏与角色状态影响。 |
| 基础载具无敌 | 受击时引擎保持耐久。测试版仍可能脱落外饰件。 |
| 无限氮气与自动驾驶 | 已安装氮气的载具能补充氮气。自动驾驶可以沿地图标记行驶，后续实测确认可交还手动。新标记的一次启动仍需复测。 |
| NPC 选择与收藏 | 光标选人、克隆附近角色和生成收藏模型已观察到成功。完整外观恢复和控制最近生成角色需单独验收。 |
| 呼叫警援 | 实测呼叫过两辆巡逻车，每辆两名警员。到场时机和接战行为受当前警情影响。 |

## 待游戏内验证

| 功能 | 当前状态与待验证项 |
| --- | --- |
| 带车地图标记、5 米短距与地点 | 已接入步行和驾驶，待验乘员留座、车头朝向、着地和自动驾驶交接，以及当前宿主下的保存地点和返回流程。 |
| 无敌跟随当前角色 | 待验男女主角互切、切换操控 NPC 及在车内受击时的保护。 |
| 实验性完全无敌 | 待验外壳防脱落和下车恢复。引擎强化、锁车门和移除追踪器也需逐项实测。 |
| 随身现金与 BuckMe 活期 | 待验不同场景的现金可用性，以及原生入账后消费、存档重进和转家庭储蓄。 |
| 载具、装备预设、武器和物品目录 | 待验具体发放、预设、独立无限弹药开关、搜索和预览。基础载具目录分 15 类，共 327 款。 |
| 角色与世界控制 | 待验保留剧情解锁的专注、耐力、穿墙、防倒地、衣柜、外观收藏、配饰锁定、体型、视角、天气、时间和密度。 |
| 记住功能设置 | 待验车辆保护、氮气等选项重启后恢复。快捷键使用独立文件保存。 |
| 跳过检查点与原地爆炸 | 任务中跳过接入了 **South Leonida Real Estate** 的 `Put Away` 检查点。该检查点和原地爆炸效果待实测。 |
| 警务页、HUD 与升级增援 | 按现有「呼叫警援」快捷键发起警情，警情期间再次按键请求同案增援。最多排队一批，最近一批显示原生回执。到场与接战分开统计，现场信息暂缺时继续跟踪，直至确认威胁解除或手动解除警情。「遣散警员」按已确认的来车座位安排撤离，无可用来车的步行警员徒步离场。HUD 使用 11 像素红蓝警灯，启用 HDR 的显示器支持 scRGB 光效。遣散和 HDR 实机表现仍待验收，固定快速响应编成、直升机返航和警察身份仍待验证。 |
| 车辆登记与取车修车服务 | 正在研究游戏原生的车辆所有权流程及飞车兄弟服务积分。 |

## 截图与构建验证

截图由正式 Windows GDI 绘制路径使用测试数据生成，图中数值用于展示界面。

| 页面 | 预览 |
| --- | --- |
| 英文载具目录 | [查看截图](docs/screenshots/vehicles-en.png) |
| 地图标记与短距传送 | [查看截图](docs/screenshots/teleport-zh.png) |
| 武器资料与图片模式 | [查看截图](docs/screenshots/weapons-zh.png) |
| 警援接战 HUD | ![四名警员的 HUD 测试画面](docs/screenshots/police-hud-zh.png) |

独立仓库已通过 **160 项串行 Release 测试**、严格 Clippy 和 Windows x64 MSVC Release 构建。原生调用契约和界面状态使用测试夹具验证。

```powershell
cargo test --locked --release -p mandymenu --lib --target x86_64-pc-windows-msvc -- --test-threads=1
cargo clippy --locked --release -p mandymenu --lib --target x86_64-pc-windows-msvc -- -D warnings
```

## 致谢与许可

原始 MandyMenu 由 Tsuremen 在 VIctory 项目中开发。本仓库沿用 GPL-3.0-or-later，并保留第三方许可和归属说明。 [许可证](LICENSE) · [致谢与数据来源](THIRD-PARTY.md)
