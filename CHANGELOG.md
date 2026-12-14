# Changelog — ANOTHER LIFE: LEONIDA (Free Public Edition)

All notable changes to **ANOTHER LIFE: LEONIDA — Free Public Edition** (`another-life-public`) are documented in this file.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

---

## [0.1.1] — 2026-12-14

### Added
- **Official Branding & Logo Asset (`assets/logo.jpg`)**
  - Integrated the official **ANOTHER LIFE: LEONIDA** Vice City sunset amber-magenta-purple gradient emblem on midnight dark background into `assets/logo.jpg`.
  - Embedded centered logo banner at the top of `README.md` and aligned repository branding to **ANOTHER LIFE: LEONIDA — Free Public Edition** (`另一段人生：莱昂尼达 · 免费公开版`) across `README.md`, `PROGRESS.md`, and `CHANGELOG.md`.

---

## [0.1.0] — 2026-12-14

### Added
- **Workspace & Configuration (`7fdcb3f` — Stage 1)**
  - Initialized standalone Git repository (`main`) and 3-crate Rust 2024 workspace (`al-core`, `another-life-plugin`, `xinput-proxy`).
  - Added `config/mods.ini` plug-and-play template supporting live hot-reload (`enabled`, `survival_rate`, `dual_protagonist_freeroam_bootstrap`, `starting_archetype`, `save_slot`, `hud_notifications`, and customizable function-key bindings).
- **Core Gameplay Engine & Gated Public Catalog (`9a8f8f7` — Stage 2)**
  - Implemented **3-Dimension Survival System** (`Hunger`, `Thirst`, `Fatigue` ONLY — zero `Stress` attribute) in `crates/al-core/src/survival.rs` with `0x`, `0.5x`, `1.0x`, and `2.0x` decay scaling and organic combat/stamina/focus buffs.
  - Implemented **Seamless Main-Story Enhancement** & **Dual-Protagonist (Jason & Lucia) Freeroam Stage Bootstrap** in `crates/al-core/src/story_bridge.rs` (runs continuously alongside Rockstar's main story without any artificial `Story-Yield` mission freeze).
  - Implemented **Free Public Fade-to-Black Romance Cutscene State Machine** (`CutsceneFadeTransition`) in `crates/al-core/src/romance.rs` for safehouse overnight (`+7h`) and parked-car date (`+2h`) interactions, restoring `Fatigue = 0.0`, `Hunger/Thirst >= 85.0`, 12h well-rested stamina/health buff, and `+15` companion affinity with zero explicit animations or anatomy hooks.
  - Implemented gated real-estate & garage economy (`crates/al-core/src/economy.rs`): 6 starter/mid residential properties (max 2 rented out for weekly passive income), 4 small/medium (`2-car` & `6-car`) persistent vehicle garages, and Mechanic roadside vehicle delivery.
  - Implemented *The Neon Crown (霓虹王冠)* Act 1 (Chapters 1–2) quest state machine (`crates/al-core/src/quest.rs`) and schema-validated `data/catalog_public.json`.
  - Implemented non-invasive atomic JSON sidecar save manager (`data/another_life/another_life_public_save.json`) in `crates/al-core/src/save.rs`.
- **VODKA `v1.0.2.1` Runtime Bridge DLL, XInput Proxy & Installers (Stage 3)**
  - Built `crates/another-life-plugin` (`another_life.dll`) binding all 17 verified `game_scarlett_master.exe` (`v1.0.2.1`, `ImageBase = 0x140000000`) RVAs after `VirtualQuery` memory-protection checks, PE64 `SizeOfImage` verification, and Win64 x86_64 function prologue validation.
  - Exposed `bbc_mod_init` C-ABI entry point for drop-in `fxceless/bbc-mods` bus compatibility alongside live `mods.ini` hot-reloading.
  - Built `crates/xinput-proxy` (`xinput1_4.dll` + `exports.def`) dynamically forwarding all 7 standard XInput symbols to `%SystemRoot%\System32\xinput1_4.dll`, skipping `vodka-launcher.exe`, chain-loading `bbc_mods.dll` if present, and initializing `mods\another_life.dll`.
  - Added non-destructive PowerShell 5.1 deployment scripts (`scripts/Install-To-Vodka.ps1` and `scripts/Uninstall-From-Vodka.ps1`) defaulting to safe `-DryRun` verification.
- **Documentation & Open-Source Attribution (Stage 4)**
  - Authored bilingual Chinese & English `README.md` with installation guide, Free Public vs. Enhanced VIP comparison matrix, verified `v1.0.2.1` RVA table, and complete **Open-Source Projects & Credits (`开源项目致谢与引用声明`)** crediting **VODKA** (skuza), **LarpCity / LARP & Darner** (TrustNo1, GPL-3.0), **fxceless/bbc-mods** (fxceless, GPL-3.0), and Rust crates (`serde`, `serde_json`, `windows-sys`).
  - Added `PROGRESS.md` and `CHANGELOG.md`.
