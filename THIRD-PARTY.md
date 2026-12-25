# Credits and data sources

The original MandyMenu foundation was developed by **Tsuremen** in VIctory. CyberMenu evolved from that foundation and preserves the upstream notices and GPL-3.0-or-later license. [VIctory source archive](https://git.gtahub.st/github/trustno1-coder--VIctory-NVIDIA) · [License](LICENSE)

| Contributor or project | Material and attribution |
| --- | --- |
| KillianG's GTA VI Mod SDK | Wallet access and catalog ABI references from commit `0f89a9a`. [SDK source](https://github.com/KillianG/gta6-mod-sdk) · [MIT notice](crates/cybermenu/LICENSE-wallet-MIT.txt) |
| ViceHook by Ethan Aldrich | Native invocation and gameplay references from commit `1328ab43`, adapted to the Xbox title build. [ViceHook](https://github.com/0x000NULL/vicehook/tree/1328ab43) · [MIT notice](licenses/ViceHook-MIT.txt) |
| ScriptHook VI GTA VI NativeDB | Native identifiers and signatures from modpapi and contributors at commit `505c54a`, cross-checked and adapted through ViceHook. [ScriptHook VI](https://github.com/modpapi/scripthook-vi) · [Original attribution](https://raw.githubusercontent.com/0x000NULL/vicehook/1328ab43/NOTICE.md) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| ACDevkit and Kerosene contributors | Wardrobe identifiers and references for native calling conventions and the driving workflow. [Kerosene](https://github.com/ACDevkit/Kerosene) · [MIT notice](crates/cybermenu/data/LICENSE-kerosene-MIT.txt) |
| OnlyMoisties | Menu, model spawning, and native-reference research. [Basic menu source](https://github.com/OnlyMoisties/basic-menu-src) · [Native DB](https://github.com/OnlyMoisties/gta6-native-db) |
| ZiZc3, TaPiOn-, and idarius | VI-Patch references for first-person view and weather behavior. [VI-Patch](https://github.com/ZiZc3/VI-Patch) |
| DurtyFree and LeonidaPedia | Catalog tables use selected model identifiers and factual fields matched and reformatted for the menu. Each table records its sources and matching criteria. [DurtyFree](https://github.com/DurtyFree/gta-vi-data-dumps) · [LeonidaPedia game data](https://leonidapedia.wiki/downloads/game-data) |
| mod-model-replacement & Appearance Menu contributors | 64-bit ped model hash classification references (`esp_faction_hashes.hpp` / `esp_factions.rs`) for pre-combat Law, Gang, and Security faction recognition. [LGPL-2.1](https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html) |

Game names, marks, and original game material belong to their respective rights holders. Screenshots in this repository are rendered directly by CyberMenu's Direct2D engine with test fixtures.
