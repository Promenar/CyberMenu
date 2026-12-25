# CyberMenu

English · [简体中文](README.zh-CN.md)

**CyberMenu** is a Windows x64 single-player overlay menu and tactical visor HUD (`CyberMenu.dll`) for GTA VI Xbox Series build **1.0.2.1** running on **Darner** (supporting both Classic and Native engines).

Originally forked from MandyMenu in the VIctory project, CyberMenu has been rewritten with a native **Direct2D + DirectWrite + WIC** layered renderer, three switchable visual themes with per-theme 120Hz open/close animations, an integrated **Tactical Visor HUD (NEURAL OS / ESP v3.7)**, full bilingual search & keybinding management, docked wardrobe/body editors with a 360° camera dock, and native Darner/VIper gameplay integrations.

![CyberMenu NEURAL OS Tactical Visor Theme](docs/screenshots/cybermenu-theme-C-visor.png)

## Highlights

- **Native 1:1 Direct2D Rendering & Zero-Lag Hover**: Crisp DirectWrite typography with automatic 4K 200% DPI & 32:9 ultrawide scaling, UI-thread instant hover preview without stealing keyboard focus, and instant input handback on close.
- **3 Switchable Visual Themes + Tailored Animations** (*Settings → Menu → Menu visual theme*):
  - **Tactical Visor HUD (`NEURAL OS`, default)**: 14px chamfered frame, optical corner brackets, 28px tactical grid, 5-bus status bar, live-synced with Tactical Visor sub-themes (`Native / Kinetic Cyan / Kiroshi Neon / Stealth Beacon`). Opens with optical bracket convergence + holographic scanline reveal; closes into a center horizontal beam.
  - **Vice Native**: 2px matte pure-black cards, 2.5px Vice sunset gradient beam, inverted white active selection, and console keycaps. Opens/closes with a shutter reveal and center-expanding sunset beam.
  - **Obsidian Glass**: 12px rounded dark translucent glass with ice-cyan accents and smooth scale/float transitions.
- **Tactical Visor HUD (ESP v3.7 + v5.0)**: Pure Win32 240Hz Per-Monitor V2 overlay with 3D model-precision raycast scanning (no unintended wall bleed), Active & Passive Kiroshi optic scanning with native focus integration, Cyberdeck Quickhacks + **Urban Infrastructure Hacking** (50-hash CCTV live viewfinder hijack & 35m ECM jam, ATM remote payout & overload, Alarm 35m disarm/unlock & decoy, Civilian bank siphon), **Sonar Pulse 3D Loot & Collectibles Beacons** (12s smooth fadeout), 3D Blackwall Protocol, pre-combat Law/Gang/Security faction identification, localized vehicle dossier, adaptive dual-wing police/status HUD, driving cockpit telemetry, tactical stance bar (Human Shield / Shootdodge / Prone / Dual-Wield), Mag-Grapple & Apex God Mode overlays, and a **57-protocol NEURAL OS** status hub.
- **AR 3D Roadway GPS & Free-Roam Exploration**: Standalone 240Hz Direct2D perspective **AR 3D Roadway Chevrons** with sharp-turn cues (`≥55°`) and reversible **x3GPS Smart Routing** (shortest path ignoring one-way restrictions, works even with Tactical Visor off), plus **Open All Doors & Interiors**, **Sprint Indoors**, **Hotel Lobby ↔ Suite 701 Skip** with floor settle guard, and **Peaceful Open Carry** with instant hostile-action reversion and clean vanilla restoration when disabled.
- **Private Garage, Tracker Removal & Firearm Upgrades**: One-click or automatic **Vehicle Tracker Removal** (strips anti-theft tracker, alarm, and stolen flag), **12-Slot Persistent Private Garage** (`cybermenu-garage.json` storing 64-bit model hash, paint, wheel, tuning, plate, and custom safehouse coordinates with automatic session restore), **True 3D Left-Hand Dual-Wield** (matched one-handed weapon mesh + recoil & muzzle alternation), **Drive-By Any Weapon** (unlocks rifles/launchers from vehicle windows), and **Perfect Zero-Spread Accuracy**.
- **Tactical Movement & Ragdoll Physics**: **Max Payne Shootdodge Dive & 360° Tactical Roll** (optional `0.50×`/`0.35×` bullet time + `0.35s` dodge i-frames + wall-clip guard), **Human Shield** (grab nearby NPC, enemy hesitation suppression, throw/knockout/execute/release with `1–4` or hotkeys), **Native Prone Stance**, **TLOU2 8-Way Strafe Movement**, **Euphoria Highfall Physics**, and **4-Mode Ragdoll On Demand** (Classic Flop / Dolphin Dive / Banana Slip / Euphoria Stumble).
- **Combat Cyberware Sandbox (Mag-Grapple & Apex God Mode)**: **200m Magnetic Grapple Hook** (building zip + auto ledge-vault, vehicle roof surfing stabilization, and Just Cause-style dual-anchor slingshot with live tension HUD) and **Superman / Apex God Mode** (supersonic hover & Mach-cone flight, lift/throw/rip-driver vehicle strength, and 4-mode Twin Heat Vision: Burn / Cut / Blast / Kiroshi Headlock with automatic mutual exclusion against Mag-Grapple).
- **Complete Character, Wardrobe, Body, Catalog & World Suite**: Searchable vehicle (327 models) & firearm catalogs, docked Wardrobe with left/right 360° orbit drag & 8-button Camera Preset Dock, independent docked 36-channel Body Sliders, Protagonist Swap integration, Police Support dispatch, NPC cloning/possession/favorites, waypoint teleport, auto-drive, and per-action hotkey recording.

### Theme & Editor Previews

| Theme / View | Preview |
| --- | --- |
| Style C · Tactical Visor HUD (`NEURAL OS`) | [Open](docs/screenshots/cybermenu-theme-C-visor.png) |
| Style B · Vice Native | [Open](docs/screenshots/cybermenu-theme-B-vice.png) |
| Style A · Obsidian Glass | [Open](docs/screenshots/cybermenu-theme-A-obsidian.png) |
| Docked Wardrobe Editor (Vice Native) | [Open](docs/screenshots/cybermenu-wardrobe.png) |
| Docked Body Sliders (NEURAL OS) | [Open](docs/screenshots/cybermenu-body-sliders.png) |
| v5.0 · AR 3D Roadway Chevrons & Sonar Loot (32:9) | [Open](docs/screenshots/cybermenu-v5-ar-gps-loot.png) |
| v5.0 · Urban Grid ATM Quickhack & ECM Jammer | [Open](docs/screenshots/cybermenu-v5-city-atm-hack.png) |
| v5.0 · Live CCTV Hijack Viewfinder | [Open](docs/screenshots/cybermenu-v5-cctv-feed.png) |
| v5.0 · Human Shield Stance & 57-Protocol NEURAL OS | [Open](docs/screenshots/cybermenu-v5-hostage-dual.png) |
| v5.0 · 200m Dual-Anchor Grapple Slingshot & Shootdodge (32:9) | [Open](docs/screenshots/cybermenu-v5-grapple-dive.png) |
| v5.0 · Apex Supersonic Flight & Twin Heat Vision Headlock | [Open](docs/screenshots/cybermenu-v5-superman-heat.png) |

## Build & Install

### Prerequisites
- Windows x64, Rust (`rustup`, toolchain pinned in `rust-toolchain.toml`), Visual Studio Build Tools (**Desktop development with C++** + Windows SDK).
- A compatible **Darner** installation (Classic or Native engine) and your own supported Xbox Series **1.0.2.1** title files.

### Build from Source

```powershell
git clone https://github.com/Promenar/CyberMenu.git
Set-Location CyberMenu
cargo test --lib -p cybermenu -- --test-threads=1
cargo build --release -p cybermenu
```

### Install into Darner

1. Close Darner completely.
2. Create a `mods` folder next to `darner.exe` (for Native mode, `<host-root>\mods` above `native\darner.exe`).
3. Copy `target\release\cybermenu.dll` to `mods\CyberMenu.dll` (remove any legacy `mods\MandyMenu.dll` in the same folder so Darner does not load two menu DLLs).
4. Launch Darner with `DARNER_NO_MODS=0` and `VICTORY_SPAWN=1`, enter a playable scene, and press **Home** to open or close CyberMenu.

## Controls & Data Files

| Control / Path | Description |
| --- | --- |
| **Home** | Open or close CyberMenu. |
| **Q / E**, **Tab**, **↑ / ↓**, **← / →** | Switch categories, switch groups, select rows, and adjust values. |
| **Enter**, **Esc**, Mouse | Confirm, go back, instant hover & click navigation, wheel scroll. |
| **Ctrl + F** / **/** | Instant search across Chinese, English, pinyin, initials, model codes, and shortcuts. |
| **K** / **P** / **H** | Bind/clear per-action hotkey, pin/unpin favorite, or hide/archive row. |
| **Data Directory** | Defaults to `Documents\MandyMenu` (override via `VICTORY_SPAWN_DATA`) to preserve existing preferences (`menu-v3.txt`), layout pins (`menu-f4-v2.txt`), hotkeys (`menu-hotkeys-v2.txt`), and logs (`mandymenu.log`). |

## Credits & License

CyberMenu evolved from the original MandyMenu by **Tsuremen** in the VIctory project and retains full **GPL-3.0-or-later** licensing and third-party attributions.

- [License (GPL-3.0-or-later)](LICENSE)
- [Credits & Third-Party Notices](THIRD-PARTY.md)
