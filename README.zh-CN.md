# CyberMenu

[English](README.md) · 简体中文

**CyberMenu** 是面向运行在 **Darner**（兼容 Classic 与 Native 双引擎）上的 GTA VI Xbox Series **1.0.2.1** 单机增强菜单与科幻战术目镜 HUD（`CyberMenu.dll`）。

项目脱胎于 VIctory 早期 MandyMenu 基座，现已全面演进为原生 **Direct2D + DirectWrite + WIC** 透明分层渲染架构，提供三套可实时切换的视觉主题与 120Hz 专属呼出/退出动效、独立 240Hz **单兵科幻战术目镜（NEURAL OS / ESP v3.7）**、完整中英双语检索与快捷键系统、左侧停靠衣柜与 36 通道体型编辑及右侧 360° 机位快捷栏。

![CyberMenu 战术目镜 HUD 风格](docs/screenshots/cybermenu-theme-C-visor.png)

## 核心特性

- **原生 1:1 Direct2D 渲染与零延迟交互**：DirectWrite 清晰字形渲染，原生自适应 4K 200% DPI 与 32:9 超宽屏；UI 线程独立即时 Hover 预亮不抢键盘焦点，关闭菜单当帧即刻归还游戏键鼠，零关闭粘滞。
- **三套独立视觉主题与专属 120Hz 呼出/退出动效**（`Home` → 设置与归档 → 菜单 → 菜单视觉风格）：
  - **风格 C · 战术目镜 HUD（NEURAL OS，默认）**：14px 切角主框、四角外置光学 L 角框、28px 战术网格、5 维总线状态条，自动实时联动战术目镜 4 档子主题（本体融合 / 动能青 / Kiroshi 霓虹 / 潜行信标）；呼出为光学角框向内锁定 + 全息扫描线展开，退出为向中心激光束收束。
  - **风格 B · 游戏原版融合（Vice Native）**：2px 纯黑哑光卡片、顶部 2.5px Vice 日落渐变光梁、Rockstar 经典白底黑字反色选中行与主机键帽；呼出/退出为干脆快门展开与日落光梁居中双向射出。
  - **风格 A · 曜石玻璃（Obsidian Glass）**：12px 圆角深色毛玻璃、冰青高光与柔和缩放上浮淡入/淡出。
- **单兵科幻战术目镜 HUD（ESP v3.7 + v5.0 全阶段）**：纯 Win32 240Hz Per-Monitor V2 独立渲染线程，支持 3D 碰撞模型精准射线扫描（未开 ESP 严禁穿墙）、主/被动义眼扫描（自带游戏原生专注与可调时缓倍率）、赛博接入仓 Quickhacks 与 **城市设施黑客**（50 组精准哈希覆盖 CCTV 实时接管与 35m 广域电子干扰、ATM 远程吐钞/过载、警报面板 35m 静默解禁与诱饵、市民电子银行虹吸）、**声呐脉冲 3D 收集品与战利品高亮**（12 秒平滑保持）、3D 黑墙协议、交战前执法/帮派/安保势力识别、原厂本地化车型档案、自适应双翼警情红蓝爆闪、驾驶舱仪表盘、中下方战术姿态栏（人肉盾牌 / 飞扑慢镜 / 匍匐 / 双持）、抓钩弹弓与超人热视线浮层及 **57 协议 NEURAL OS** 主角系统中枢。
- **AR 3D 路面导航与自由世界探索**：支持 **AR 3D 路面发光导航箭头**（含急弯悬空提示牌，脱离目镜总开关可独立运行）与可逆 **x3GPS 智能逆行寻路**；同步集成 **全图自动开门与解锁室内**、**室内无限制奔跑**、**酒店大堂 ↔ 701 套房一步快传**（内置落地防穿模保护）及 **和平持枪不报警**（开火/瞄准即时恢复执法，关闭完整还原原版状态）。
- **私人车库持久化与武器强化**：支持一键/上车自动 **拆除追踪器并登记为私人车**（清除警报与失窃标记）、**12 车位安全屋改装件持久化**（`cybermenu-garage.json` 原子保存 64 位模型哈希、漆面、轮毂、改装件、车牌与自定义安全屋坐标并在新会话自动恢复）、**左手真 3D 武器双持**（自动匹配左手武器模型、交替射弹与枪口火光）、**车内全武器车窗射击** 及 **精准零散布射击**。
- **战术机动与物理引擎扩展**：新增 **马克思佩恩飞扑慢镜射击**（四向飞扑 / 360° 战术翻滚、`0.50×`/`0.35×` 可选子弹时间、`0.35s` 闪避无敌帧与防穿墙贴地）、**人肉盾牌**（挟持周边 NPC、敌军投鼠忌器迟疑压制及 `1–4` 推扔/敲晕/处决/释放）、**原生趴地匍匐**、**TLOU2 八向侧步移动**、**经典高空 Euphoria 坠落** 与 **4 档主动假摔**（空中扑街 / 海豚鱼跃 / 踩香蕉滑倒 / Euphoria 踉跄）。
- **战斗义体沙盒（磁力抓钩与超人神明）**：新增 **200m 磁力抓钩**（建筑高速飞荡 + 自动屋顶翻檐、车顶冲浪稳定、正当防卫式双锚点弹弓拉扯与实时张力 HUD）及 **超人 / 终结者神明模式**（浮空悬停、超音速音障气锥飞行、单手举起与抛甩载具/拽出驾驶员、4 档双眼激光热视线：灼烧 / 切割 / 爆破 / Kiroshi 自动锁头，与磁力抓钩互斥切换）。
- **全套角色、外观、载具、物品与世界工具**：327 款载具与枪械双语检索目录、左侧停靠衣柜（左右键 360° 拖拽 + 滚轮缩放 + 右侧 8 键机位快捷栏）、独立 36 通道连续体型校准、主角模型替换联动、警援调度与实时警情、NPC 克隆/附身/收藏、地图标记传送、自动寻路驾驶及逐项自定义快捷键。

### 主题与界面预览

| 主题 / 视图 | 预览图 |
| --- | --- |
| 风格 C · 战术目镜 HUD（NEURAL OS） | [查看截图](docs/screenshots/cybermenu-theme-C-visor.png) |
| 风格 B · 游戏原版融合（Vice Native） | [查看截图](docs/screenshots/cybermenu-theme-B-vice.png) |
| 风格 A · 曜石玻璃（Obsidian Glass） | [查看截图](docs/screenshots/cybermenu-theme-A-obsidian.png) |
| 左侧停靠衣柜（Vice Native） | [查看截图](docs/screenshots/cybermenu-wardrobe.png) |
| 左侧停靠体型校准（NEURAL OS） | [查看截图](docs/screenshots/cybermenu-body-sliders.png) |
| v5.0 · AR 3D 路面导航箭头与声呐战利品信标（32:9） | [查看截图](docs/screenshots/cybermenu-v5-ar-gps-loot.png) |
| v5.0 · 城市网联 ATM 黑客与广域电子干扰 | [查看截图](docs/screenshots/cybermenu-v5-city-atm-hack.png) |
| v5.0 · CCTV 监控探头实时接管取景器 | [查看截图](docs/screenshots/cybermenu-v5-cctv-feed.png) |
| v5.0 · 人肉盾牌战术栏与 57 协议 NEURAL OS | [查看截图](docs/screenshots/cybermenu-v5-hostage-dual.png) |
| v5.0 · 200m 双锚弹弓抓钩与 0.35× 飞扑慢镜（32:9） | [查看截图](docs/screenshots/cybermenu-v5-grapple-dive.png) |
| v5.0 · 超人音障飞行与双束锁头热视线 | [查看截图](docs/screenshots/cybermenu-v5-superman-heat.png) |

## 编译与安装

### 环境要求
- Windows x64、Rust（`rustup`，版本固定于 `rust-toolchain.toml`）、Visual Studio Build Tools（勾选 **使用 C++ 的桌面开发** 与 Windows SDK）。
- 兼容的 **Darner**（Classic 或 Native 引擎）及自备支持的 Xbox Series **1.0.2.1** 游戏文件。

### 从源码编译

```powershell
git clone https://github.com/Promenar/CyberMenu.git
Set-Location CyberMenu
cargo test --lib -p cybermenu -- --test-threads=1
cargo build --release -p cybermenu
```

### 安装到 Darner

1. 完全关闭 Darner 进程。
2. 在 `darner.exe` 同级（Native 模式下为 `native\darner.exe` 上一级宿主根目录）创建 `mods` 目录。
3. 将 `target\release\cybermenu.dll` 复制为 `mods\CyberMenu.dll`（若同目录存在旧版 `MandyMenu.dll`，请先移除以避免重复加载）。
4. 在启动环境中设置 `DARNER_NO_MODS=0` 与 `VICTORY_SPAWN=1`，进入可游玩场景后按 **Home** 打开或关闭 CyberMenu。

## 常用操作与数据目录

| 操作 / 路径 | 说明 |
| --- | --- |
| **Home** | 打开或关闭 CyberMenu。 |
| **Q / E**、**Tab**、**↑ / ↓**、**← / →** | 切换大类、切换分组、选择行与调整数值。 |
| **Enter**、**Esc**、鼠标 | 确认执行、返回上一级、即时悬停点击与滚轮滚动。 |
| **Ctrl + F** / **/** | 全局即时搜索（支持中文、英文、拼音、首字母、代号与快捷键）。 |
| **K** / **P** / **H** | 逐项录制/清除快捷键、收藏置顶、归档隐藏。 |
| **数据目录** | 默认兼容 `文档\MandyMenu`（可通过 `VICTORY_SPAWN_DATA` 指定），无缝保留既有 `menu-v3.txt`（偏好）、`menu-f4-v2.txt`（置顶/归档）、`menu-hotkeys-v2.txt`（快捷键）与 `mandymenu.log`。 |

## 致谢与许可

CyberMenu 源自 VIctory 项目中 **Tsuremen** 开发的原始 MandyMenu 基座，保留完整 **GPL-3.0-or-later** 开源许可与第三方归属声明。

- [开源许可（GPL-3.0-or-later）](LICENSE)
- [致谢与第三方声明](THIRD-PARTY.md)
