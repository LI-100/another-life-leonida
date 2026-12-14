<p align="center"><img src="assets/logo.jpg" alt="ANOTHER LIFE: LEONIDA" width="320" /></p>

<h1 align="center">ANOTHER LIFE: LEONIDA — Free Public Edition<br/><sub>另一段人生：莱昂尼达 · 免费公开版</sub></h1>

> **Target Game**: Grand Theft Auto VI (`game_scarlett_master.exe` `v1.0.2.1`)  
> **Target Runtime**: **VODKA** (`ImageBase = 0x140000000`)  
> **Architecture**: Plug-and-Play Drop-In (`xinput1_4.dll` Dynamic Proxy + `mods\another_life.dll`, `bbc-mods` C-ABI Compatible)  
> **License**: GPL-3.0-or-later

---

## 1. Project Overview | 项目概述

**ANOTHER LIFE: LEONIDA — Free Public Edition** is an open-source, plug-and-play life-simulation and world-enhancement expansion for **GTA VI (`v1.0.2.1`)** running on **VODKA**.

Unlike invasive script hooks or save-file patchers, **ANOTHER LIFE: LEONIDA** deploys as a zero-modification drop-in package (`xinput1_4.dll` + `mods\another_life.dll`) modeled on the `fxceless/bbc-mods` plugin loader standard. It runs **continuously alongside Rockstar's main story** as an organic open-world enhancement—your meals, restful sleep buffs, owned safehouses, persistent garage cars, Mechanic roadside deliveries, and legal career earnings actively support your journey across Vice City and Leonida without ever mutating `vodka.exe` or vanilla GTA VI save binaries.

**《另一段人生：莱昂尼达 · 免费公开版》（ANOTHER LIFE: LEONIDA）** 是专为 **VODKA** 运行时下的 **GTA VI (`v1.0.2.1`)** 打造的即插即用生活模拟与开放世界增强模组。模组采用零侵入式 `xinput1_4.dll` 动态代理与 `mods\another_life.dll` 插件总线架构（完全兼容 `bbc-mods` 生态），**零修改游戏本体与 `vodka.exe`**，并以独立 JSON 旁路存档（Sidecar Save）持久化全部人生进度。

---

## 2. Core Highlights | 核心特性

- **Zero-Modification Drop-In Loader (`bbc-mods` Style) | 零侵入即插即用加载器**
  - `xinput1_4.dll` dynamically resolves and forwards all 7 standard XInput exports (`XInputGetState`, `XInputSetState`, `XInputGetCapabilities`, `XInputEnable`, `XInputGetBatteryInformation`, `XInputGetKeystroke`, `XInputGetDSoundAudioDeviceGuids`) to `%SystemRoot%\System32\xinput1_4.dll`.
  - Automatically chain-loads `bbc_mods.dll` if present beside `vodka.exe`, then loads `mods\another_life.dll` via `bbc_mod_init`.
  - Host process & PE64 prologue verification ensures `vodka-launcher.exe` is never touched—activation occurs strictly inside the mapped `game_scarlett_master.exe` (`v1.0.2.1`) host.
- **Seamless Main-Story Enhancement & Dual-Protagonist Bootstrap | 无缝主线增强与双主角自由探索直达**
  - **No Artificial Story-Yield Split**: Another Life never pauses, freezes, or suppresses your simulation systems during Rockstar's main story missions—food/hydration/rest buffs, cash, safehouses, and garage vehicles remain organically active at all times.
  - **Dual-Protagonist (Jason & Lucia) Freeroam Stage Bootstrap**: Optional one-toggle configuration (`dual_protagonist_freeroam_bootstrap = true` in `mods.ini`) lets players jump directly into the Leonida open-world stage where **both Jason and Lucia are unlocked and switchable**, while preserving **100% of Rockstar's main story playability**.
- **3-Dimension Tropical Survival (`Hunger`, `Thirst`, `Fatigue` ONLY) | 纯粹三维生存系统**
  - Clean 3-stat model (**Hunger / 饥饿**, **Thirst / 口渴**, **Fatigue / 疲劳** — zero artificial `Stress` meter) with live hot-reloadable decay pacing (`0x`, `0.5x`, `1.0x`, `2.0x`) in `mods.ini`.
- **Clean Fade-to-Black Romance & Companion Rest | 纯净黑屏过场恋爱与休息恢复**
  - In the Free Public Edition, companion overnight safehouse stays (`+7h`) and scenic parked-car dates (`+2h`) execute a clean **`CutsceneFadeTransition`** (fade to black -> game clock advance & ambient audio transition -> fade in) and restore `Fatigue = 0%`, `Hunger/Thirst >= 85%`, a 12-hour Well-Rested stamina/health buff, and `+15` companion affinity (strictly zero explicit animations, `.panim` clips, or nude hooks).
- **Starter Careers, Real Estate, Garages & *The Neon Crown* Act 1 | 起步职业、房产收租、车库技师与《霓虹王冠》第一幕**
  - **3 Starter Archetypes**: Ocean Drive Bouncer (`neon_bouncer`), Port Gellhorn Mechanic (`gellhorn_mechanic`), and `$35` Street Zero Hobo (`street_zero`).
  - **3 Legal Daily Jobs**: Ocean Drive Club Security (`club_bouncer`), Port Gellhorn Container Logistics (`port_logistics`), and Leonida Roadside Tow (`leonida_tow`).
  - **6 Starter/Mid Residential Properties** (sleep/safehouse recovery + up to **2 properties rented out** simultaneously for weekly passive rental income).
  - **4 Small/Medium Garages** (`2-car` & `6-car` bays with persistent vehicle storage and **Mechanic Roadside Delivery**).
  - **Exclusive Side Storyline**: **Act 1 (Chapters 1–2)** of *The Neon Crown (霓虹王冠)* with multi-stage objectives and branching payout/reputation choices.

---

## 3. Free Public vs. Enhanced VIP Edition Comparison | 免费公开版与增强 VIP 版对比

| Feature Category / 功能模块 | Free Public Edition (免费公开版 — This Repo) | Enhanced VIP Edition (增强 VIP 版) |
| :--- | :--- | :--- |
| **VODKA Drop-In Loader (`xinput1_4.dll` + `bbc-mods` Bus)** | Included (Zero Game/Vodka Modification) | Included (Zero Game/Vodka Modification) |
| **3-Need Survival (`Hunger`, `Thirst`, `Fatigue` — No `Stress`)** | Full (`0x` / `0.5x` / `1.0x` / `2.0x` via `mods.ini`) | Full + Luxury Chef / Penthouse Buff Presets |
| **Seamless Main-Story Enhancement & Dual-Protagonist Bootstrap** | Full (Jason & Lucia Freeroam Stage + 100% Main Story) | Full + Couple Mogul Shared Portfolio Perks |
| **Starter Archetypes / 开局出身** | **3 Archetypes** (Bouncer, Mechanic, `$35` Street Zero) | **8 Archetypes** (incl. Keys Smuggler, Crosstown Racer, Couple Startup, Starfish Bankrupt Heir) |
| **Daily Careers & Enterprises / 职业与商业帝国** | **3 Legal Daily Jobs** | **8 Legal & Illegal Careers** + **6 Purchasable Businesses & Money-Laundering Fronts** |
| **Residential Properties & Landlord Rent / 住宅与房东收租** | **6 Starter/Mid Properties** (Max **2** rented out) | **24 Properties across all 6 Leonida Regions** (incl. Starfish Mega-Mansions, Helipads & Unlimited Rental Portfolio) |
| **Garages, Showrooms & Fleet / 车库与载具展厅** | **4 Small/Medium Garages** (`2-car` & `6-car`) + Mechanic Roadside Delivery | **18 Facilities (`>150` Vehicles)** incl. `20-car` Underground Super-Showrooms, Deepwater Marinas & Private Hangars |
| **Exclusive Side Storylines / 原创支线剧情** | ***The Neon Crown (霓虹王冠)*** — **Act 1 (Chapters 1–2)** | **4 Complete 6-Act Storylines (24 Multi-Stage Quests)**: *Neon Crown*, *Reef Runners*, *Midnight Apex*, *Gold Coast Mogul* |
| **Romance, Companions & Body Integration / 恋爱与角色扩展** | **Clean Fade-to-Black Cutscene Transition ONLY** + Full Parameter & Affinity Recovery (SFW, zero `.panim`/nude hooks) | Full **`fxceless/VISF`** Intimacy Bridge + **`fxceless/VICBBE`** Body Preset & Wardrobe Integration |
| **Sidecar Save System / 独立旁路存档** | `data/another_life/another_life_public_save.json` | Multi-Profile Encrypted/JSON VIP Sidecar + Public Save Upgrade Import |

---

## 4. Drop-In Installation on VODKA | VODKA 即插即用安装指南

### Option A: Automated Non-Destructive PowerShell Installer (Recommended)

1. Build the release DLLs from the repository root:
   ```powershell
   cargo test
   cargo build --release
   ```
2. Run a **safe Dry-Run check** first (writes zero files, verifies compiled artifacts and target paths):
   ```powershell
   powershell -ExecutionPolicy Bypass -File .\scripts\Install-To-Vodka.ps1 -DryRun
   ```
3. Deploy into your VODKA directory (never modifies `vodka.exe` or GTA VI game files; automatically backs up any pre-existing `xinput1_4.dll` and preserves existing `mods.ini` sections):
   ```powershell
   powershell -ExecutionPolicy Bypass -File .\scripts\Install-To-Vodka.ps1 -VodkaDir "D:\Games\Vodka"
   ```
4. To uninstall cleanly (restoring any backed-up `xinput1_4.dll` while keeping your sidecar save JSON by default):
   ```powershell
   powershell -ExecutionPolicy Bypass -File .\scripts\Uninstall-From-Vodka.ps1 -VodkaDir "D:\Games\Vodka"
   ```

### Option B: Manual Drop-In File Layout

Copy the built files into your VODKA root folder (beside `vodka.exe`):

```text
<VODKA_ROOT>\
├── vodka.exe                                      # Untouched original VODKA host
├── bbc_mods.dll                                   # (Optional) Automatically chain-loaded if present
├── xinput1_4.dll                                  # From target\release\xinput1_4.dll
├── mods.ini                                       # From config\mods.ini (or merged [another_life] section)
├── mods\
│   └── another_life.dll                           # From target\release\another_life.dll
└── data\
    └── another_life\
        ├── catalog_public.json                    # From data\catalog_public.json
        └── another_life_public_save.json          # Auto-created runtime sidecar save
```

---

## 5. Controls & `mods.ini` Live Hot-Reload Configuration | 按键与热重载配置

All settings under `[another_life]` in `mods.ini` are **live hot-reloaded every 1.5 seconds** while playing—edit and save `mods.ini` at any time without restarting VODKA!

| Key / 配置项 | Default | Accepted Values & Description |
| :--- | :--- | :--- |
| `enabled` | `true` | `true` / `false` — Master toggle for Another Life simulation ticks |
| `survival_rate` | `1.0x` | `0x` (Off), `0.5x` (Relaxed), `1.0x` (Standard), `2.0x` (Hardcore) |
| `dual_protagonist_freeroam_bootstrap` | `true` | Unlocks both Jason & Lucia freeroam stage while keeping 100% of main story playable |
| `starting_archetype` | `neon_bouncer` | `neon_bouncer` \| `gellhorn_mechanic` \| `street_zero` |
| `save_slot` | `0` | `0..7` — Sidecar JSON save slot index |
| `hud_notifications` | `true` | Posts RAGE9 feed notifications & quest modals |
| `key_open_life_menu` | `F7` | Displays current Hunger / Thirst / Fatigue / Cash HUD toast |
| `key_quick_eat_drink` | `F8` | Quick-consumes food & chilled coconut water refreshment |
| `key_mechanic_delivery` | `F9` | Requests Mechanic roadside delivery for your primary stored garage vehicle |
| `key_quick_save_sidecar` | `F10` | Immediately flushes atomic JSON sidecar save to disk |

---

## 6. Verified `game_scarlett_master.exe` (`v1.0.2.1`) RVA Table | 已验证 RVA 映射表

All pointers are bound relative to `IMAGE_BASE = 0x140000000` **only after** `VirtualQuery` page-protection checks, PE64 `SizeOfImage` bounds verification, and Win64 x86_64 function prologue validation pass:

| Symbol Constant | Verified RVA | Role in Another Life Runtime Bridge |
| :--- | :--- | :--- |
| `RVA_PLAYER_PED` | `0x0AB5_6E38` | Active player `CPed*` pointer resolution |
| `RVA_PED_POOL` | `0x0ABB_6918` | Global RAGE9 Ped pool pointer |
| `RVA_VEHICLE_POOL` | `0x0ABB_E8C8` | Global RAGE9 Vehicle pool pointer |
| `RVA_EVERY_FRAME_STREAM` | `0x00C4_CE10` | Main simulation stream frame tick anchor |
| `RVA_SET_ENTITY_COORDS` | `0x01B7_4350` | Safe entity transform & archetype spawn placement |
| `RVA_GET_PROGRESSION_MGR` | `0x0020_3E00` | Progression manager accessor (non-invasive main story sync) |
| `RVA_PROGRESSION_ROOT_PTR` | `0x0A92_2F98` | Progression root state pointer |
| `RVA_GET_LOCAL_INVENTORY` | `0x00D0_C870` | Local player inventory container accessor |
| `RVA_GET_CURRENCY_BALANCE` | `0x00B1_EF00` | Wallet currency query |
| `RVA_HUD_REFRESH_ALL_CASH` | `0x05B7_6B10` | Native RAGE9 HUD cash balance refresh trigger |
| `RVA_BLIP_CREATE` | `0x00C1_C150` | World map blip creation for jobs, properties & quests |
| `RVA_MAP_SET_BLIP_ROUTE` | `0x02D1_EC70` | GPS waypoint route line binding |
| `RVA_UI_DATAMODEL_REGISTER_ROOT` | `0x01B1_8260` | RAGE9 UI DataModel root registration (`another_life_public`) |
| `RVA_FEED_POST_TYPE1` | `0x0225_C6F0` | Native HUD feed toast notification dispatch |
| `RVA_FEED_POST_MODAL` | `0x0225_CCB0` | Storyline briefing & milestone modal alert dispatch |
| `ENGINE_TIME_MS` | `0x0ABB_EF40` | Engine monotonic millisecond timer |
| `USER_PAUSE` | `0x0ABB_E2E0` | Pause-menu state flag for pause-aware survival ticking |

---

## 7. Open-Source Projects & Credits | 开源项目致谢与引用声明

**ANOTHER LIFE: LEONIDA — Free Public Edition** stands on the shoulders of pioneering open-source work across the GTA VI / RAGE9 runtime and Rust systems communities. We gratefully acknowledge every project referenced or used:

| Project / Crate | Author / Maintainer | Link | License | Technical Role in This Repository |
| :--- | :--- | :--- | :--- | :--- |
| **VODKA** | **skuza** | Community VODKA Runtime Release | Proprietary / Community Runtime Host | Target Scarlett-to-Windows x86_64 execution host running `game_scarlett_master.exe` (`v1.0.2.1`) at `0x140000000` without patching game binaries. |
| **LarpCity / LARP** & **Darner** | **TrustNo1** | `https://github.com/TrustNo1/LarpCity` / `Darner` | **GPL-3.0** | Foundational open-source Scarlett PE64 execution research, RAGE9 subsystem lifecycle study, and memory layout conventions informing safe host detection. |
| **fxceless/bbc-mods** | **fxceless** | `https://github.com/fxceless/bbc-mods` | **GPL-3.0** | Architectural blueprint for our plug-and-play `xinput1_4.dll` dynamic forwarder, `bbc_mod_init` C-ABI plugin loader bus, `mods.ini` / `Mod Settings` configuration pattern, and verified `v1.0.2.1` RAGE9 RVAs & UI DataModel hooks. |
| **`serde`** | **Erick Tryzelaar, David Tolnay** | `https://github.com/serde-rs/serde` | **MIT OR Apache-2.0** | Compile-time derive serialization/deserialization for strongly typed catalog schemas, survival state, real estate portfolios, and quest state machines. |
| **`serde_json`** | **Erick Tryzelaar, David Tolnay** | `https://github.com/serde-rs/json` | **MIT OR Apache-2.0** | RFC 8259 UTF-8 parsing of `data/catalog_public.json` and atomic `.tmp`-swap persistence for `another_life_public_save.json`. |
| **`windows-sys`** | **Microsoft (`windows-rs`)** | `https://github.com/microsoft/windows-rs` | **MIT OR Apache-2.0** | Zero-overhead Win32 FFI bindings (`GetSystemDirectoryW`, `LoadLibraryW`, `GetProcAddress`, `VirtualQuery`, `GetModuleFileNameW`, `GetAsyncKeyState`) powering `xinput-proxy` and `another-life-plugin`. |

> **License Compliance Notice**: In accordance with the **GNU General Public License v3.0 (GPL-3.0)** terms of **fxceless/bbc-mods** and **LarpCity / Darner**, this repository (**ANOTHER LIFE: LEONIDA — Free Public Edition**) is distributed as free and open-source software under `GPL-3.0-or-later`.
