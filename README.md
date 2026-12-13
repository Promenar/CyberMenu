# PoliceMenu

English · [简体中文](README.zh-CN.md)

PoliceMenu is a Windows x64 single-player menu for the Xbox Series build **1.0.2.1** of GTA VI running through **Darner**. This fork adds a bilingual interface, searchable vehicle and item catalogs, per-action shortcuts, character tools, and vehicle teleportation. This snapshot was tested with a build based on [Darner v2026.12.12.03](https://git.gtahub.st/TrustNo1/Darner/releases/tag/v2026.12.12.03) using its native DLL loader.

![English vehicle catalog with class filters, search, and vehicle details](docs/screenshots/vehicles-en.png)

## Install and launch

| Step | What to do |
| --- | --- |
| 1. Prepare | Use Windows x64, Rust via `rustup`, and Visual Studio Build Tools with the **Desktop development with C++** workload and Windows SDK. Prepare a working Darner installation and your own supported Xbox title files. |
| 2. Build | Clone this repository and run the build commands below from its root. The pinned toolchain and lockfile define the builds checked here. |
| 3. Install | With Darner closed, create `mods` beside `darner.exe`. Copy `target\x86_64-pc-windows-msvc\release\xinput1_4.dll` there as `MandyMenu.dll`. Back up the previous DLL if updating. |
| 4. Start | Use the PowerShell block below to enable the native feature groups and launch your game. Set the Darner directory and the path to `game_scarlett_master.exe` first. |
| 5. Open | Enter a playable scene and press **F4**. Use the language button at the top to switch between English and Simplified Chinese. |
| 6. Check loading | Look for `Mod MandyMenu loaded` in Darner's startup log. Darner packages with a separate mod directory use the path and enable switch documented by that package. |
| 7. Update or remove | Close Darner before replacing or removing `mods\MandyMenu.dll`. To disable the menu for one launch, set `VICTORY_SPAWN=0` in that launch environment. |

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

## Controls and data

| Input or path | Use |
| --- | --- |
| **F4** | Open or close PoliceMenu. |
| **Q / E**, **↑ / ↓**, **← / →** | Switch tabs, select rows, and change values. |
| **Enter**, **Esc**, mouse | Run or open the selected action, go back or close, and navigate with clicks or the wheel. |
| **K** | Record or clear a shortcut on the selected action. Single keys and existing combinations are supported. Select the key field to record arrows, Enter, Esc, or Tab. Individual vehicles, items, and saved appearances can have their own bindings. |
| **F3** | Default auto-drive shortcut when available. Use **K** to change it if the host already uses F3. |
| **F2**, **F11**, **F12** | Bind these in the menu if available. The local test setup uses them for Heal and repair, No-clip, and Teleport to waypoint, respectively. |
| **Windows Documents → `MandyMenu`** | Default data directory. Set `VICTORY_SPAWN_DATA` to select another directory. `menu-v3.txt` stores preferences, `menu-hotkeys-v2.txt` stores bindings and reads an existing `menu-hotkeys-v1.txt` on first use, and `mandymenu.log` records startup and action results. |
| `previews/` | Optional catalog preview cache inside the data directory. Catalogs also work with text, metadata, and a placeholder for missing previews. |

## Verified in game

These are observed results from the test series. Follow-up changes and additional cases appear in the next table.

| Feature | Observed result |
| --- | --- |
| Menu, player recovery, and wanted controls | Menu navigation, one-shot healing, and manual wanted clearing worked. Healing also worked after taking control of an NPC. |
| Ammo actions | Refill owned weapons and infinite reserve ammo passed in-game testing. |
| Cash and vehicle repair | Cash deposits to the wallet and repairs worked in tested scenes. Available cash still depends on the title and current player state. |
| Standard vehicle invulnerability | Engine durability held during damage. Body trim could still detach in the tested build. |
| Nitrous and auto drive | A vehicle fitted with nitrous replenished it. Ground auto drive followed a waypoint, and manual handover worked in a later test. Starting a route at a fresh marker remains a re-test case. |
| NPC selection and favorites | Cursor selection, nearby cloning, and spawning a saved model were observed. Precise appearance restoration and taking control of the latest spawn are separate checks. |
| Police support | An in-game test produced two patrol cars with two officers each. Response time and unit behavior depend on the active incident. |

## Pending in-game verification

| Feature | Status and remaining check |
| --- | --- |
| Vehicle waypoint, 5 m teleports, and places | Implemented for walking and driving. Verify occupants, heading, landing, and handover when moving a vehicle. Verify saving and revisiting locations with the current host. |
| Invulnerability across character changes | Verify protection across protagonist swaps, NPC control, and gunfire while seated in a vehicle. |
| Experimental full vehicle protection | Verify exterior parts and the return to normal behavior after leaving the vehicle. Verify boost presets, door lock, and tracker removal separately. |
| Wallet and BuckMe Checking | Verify cash availability across scenes and native deposits through spending, save reload, and transfer to family savings. |
| Catalogs and loadouts | Verify item grants, loadouts, the separate unlimited-ammo toggle, searchable previews, and the vehicle roster on the title. The base catalog has 327 vehicle entries in 15 groups. |
| Character and world controls | Verify story-gated focus, stamina, no-clip, anti-ragdoll, wardrobe, saved outfits, accessory locks, physique, view switching, weather, time, and density controls across applicable scenes. |
| Saved feature settings | Verify restoration after restarting for vehicle protection, nitrous, and other remembered options. The shortcut file is tracked separately from feature settings. |
| Mission checkpoint skip and explosion | The in-mission skip targets **South Leonida Real Estate** at `Put Away`. This checkpoint and the explosion action await game testing. |
| Police tab, HUD and escalation | Use the bound police support shortcut to open an incident, then press it again to request same-incident backup. One manual request can wait in the queue, and the latest wave shows native dispatch evidence. Arrival and engagement are counted separately. Incomplete field reports keep the HUD active until confirmed resolution or manual release. Dismiss Officers directs confirmed responders back to their original vehicle and seat, or on foot when they are on foot and their original ride is unavailable. The HUD has an 11-pixel red and blue light bar with scRGB output on HDR displays. Dismissal and visible HDR await game testing. Fixed formations, helicopter return, and police identity remain under investigation. |
| Vehicle ownership and roadside app | Researching the title's vehicle ownership workflow and roadside-service points. |

## Screenshots and build verification

The menu screenshots are captures from the production Windows GDI renderer with test data. Values shown in the captures illustrate the interface.

| Screen | Preview |
| --- | --- |
| Vehicle catalog in Simplified Chinese | [Open screenshot](docs/screenshots/vehicles-zh.png) |
| Waypoint and short-distance teleportation | [Open screenshot](docs/screenshots/teleport-zh.png) |
| Weapon details and image mode | [Open screenshot](docs/screenshots/weapons-zh.png) |
| Police support HUD with missing telemetry | ![Police support HUD in an English telemetry fixture](docs/screenshots/police-hud-en.png) |

This standalone snapshot passed **160 serial Release tests**, strict Clippy, and a Windows x64 MSVC Release build. The tests use fixtures for native contracts and render states.

```powershell
cargo test --locked --release -p mandymenu --lib --target x86_64-pc-windows-msvc -- --test-threads=1
cargo clippy --locked --release -p mandymenu --lib --target x86_64-pc-windows-msvc -- -D warnings
```

## Credits and license

The original MandyMenu was developed by Tsuremen in the VIctory project. This repository preserves the fork's GPL-3.0-or-later source and third-party notices. [License](LICENSE) · [Credits and data sources](THIRD-PARTY.md)
