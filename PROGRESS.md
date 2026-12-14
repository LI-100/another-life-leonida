# Development Progress — ANOTHER LIFE: LEONIDA (Free Public Edition)

**Repository**: `another-life-public`  
**Brand Identity**: **ANOTHER LIFE: LEONIDA** (`assets/logo.jpg`)  
**Target Binary**: `game_scarlett_master.exe` `v1.0.2.1` on **VODKA** (`ImageBase = 0x140000000`)  
**Current Release**: `v0.1.1`  
**Build & Test Status**: 100% Passing (`cargo test` & `cargo build --release`)

---

## 1. Milestone Checklist

- [x] **M1 — Cargo Workspace & Configuration Scaffold**
  - [x] Workspace `Cargo.toml` (`resolver = "2"`, `edition = "2024"`, `GPL-3.0-or-later`)
  - [x] `.gitignore` excluding `/target/`, linker intermediates, and transient user save files while tracking `data/catalog_public.json`
  - [x] `config/mods.ini` template with live hot-reloadable `[another_life]` parameters
- [x] **M2 — Pure-Rust Core Gameplay Engine (`crates/al-core`) & Public Catalog (`data/catalog_public.json`)**
  - [x] **3-Dimension Survival System**: `Hunger`, `Thirst`, and `Fatigue` ONLY (strictly zero `Stress` attribute), supporting `0x`, `0.5x`, `1.0x`, and `2.0x` rates
  - [x] **Seamless Main-Story Enhancement**: Runs continuously alongside Rockstar's main story (zero artificial `Story-Yield` pause/suppression split)
  - [x] **Dual-Protagonist Freeroam Stage Bootstrap**: One-flag jump into the stage where both **Jason** and **Lucia** are unlocked and switchable while keeping 100% of main story playable
  - [x] **Free Edition Content Gating**:
    - [x] **Fade-to-Black Romance Cutscene ONLY (`CutsceneFadeTransition`)**: `+7h` safehouse overnight & `+2h` parked-car date transitions restoring `Fatigue = 0`, `Hunger/Thirst >= 85`, 12h well-rested buff, and `+15` companion affinity (zero explicit animations, `.panim`, or nude hooks)
    - [x] **3 Starter Archetypes**: `neon_bouncer`, `gellhorn_mechanic`, `street_zero`
    - [x] **3 Legal Daily Jobs**: `club_bouncer`, `port_logistics`, `leonida_tow`
    - [x] **6 Starter/Mid Residential Properties** with max **2** properties rented out for weekly passive income
    - [x] **4 Small/Medium Garages** (`2-car` & `6-car`) with persistent vehicle storage & Mechanic roadside delivery
    - [x] ***The Neon Crown (霓虹王冠)*** **Act 1 (Chapters 1–2)** multi-stage side storyline with branching finale choices and clean Free Edition cap on Act 2+
  - [x] **Sidecar Save System**: Atomic `.tmp` + rename JSON persistence (`data/another_life/another_life_public_save.json`) with zero mutation of vanilla GTA VI saves
- [x] **M3 — VODKA Runtime Bridge (`crates/another-life-plugin`), XInput Proxy (`crates/xinput-proxy`) & Scripts**
  - [x] `xinput1_4.dll` cdylib + `exports.def` forwarding all 7 standard XInput symbols dynamically to `%SystemRoot%\System32\xinput1_4.dll`
  - [x] Host process & PE64/prologue guard ensuring `vodka-launcher.exe` is completely untouched
  - [x] Automatic chain-loading of `bbc_mods.dll` (if present) and `mods\another_life.dll`
  - [x] `another_life.dll` binding all 17 verified `v1.0.2.1` RVAs after `VirtualQuery` + PE64 `SizeOfImage` + x86_64 prologue validation, exposing `bbc_mod_init` C-ABI and live `mods.ini` hot-reload
  - [x] Non-destructive PowerShell 5.1 `scripts/Install-To-Vodka.ps1` and `scripts/Uninstall-From-Vodka.ps1` defaulting to safe `-DryRun` verification
- [x] **M4 — Bilingual Documentation, Open-Source Credits & Release Verification**
  - [x] Bilingual CN/EN `README.md` with full Open-Source Projects & Credits (`VODKA`, `LarpCity/Darner`, `fxceless/bbc-mods`, `serde`, `serde_json`, `windows-sys`)
  - [x] `PROGRESS.md` & `CHANGELOG.md`
- [x] **M5 — Official Branding & Visual Identity (`ANOTHER LIFE: LEONIDA`)**
  - [x] Integrated official Vice City sunset gradient emblem at `assets/logo.jpg`
  - [x] Centered logo banner and unified **ANOTHER LIFE: LEONIDA** branding across `README.md`, `PROGRESS.md`, and `CHANGELOG.md`

---

## 2. Architecture & Crate Status

| Crate / Path | Output Target | Responsibility | Test Status |
| :--- | :--- | :--- | :--- |
| `crates/al-core` | `libal_core.rlib` | Pure-Rust 3-need survival, dual-protagonist bootstrap, fade-to-black romance, gated real estate/garage/quest engine, `mods.ini` hot-reloader & atomic sidecar saves | 8/8 unit & integration tests passing |
| `crates/another-life-plugin` | `another_life.dll` (`cdylib` + `rlib`) | VODKA `v1.0.2.1` PE64/prologue verifier, 17-RVA typed RAGE9 bridge, `bbc_mod_init` C-ABI export, pause-aware tick supervisor & hotkey handler | 3/3 RVA, PE64/prologue & host-guard tests passing |
| `crates/xinput-proxy` | `xinput1_4.dll` (`cdylib` + `.def`) | 7-export System32 XInput dynamic proxy, launcher exclusion guard, Scarlett PE/prologue check, `bbc_mods.dll` + `mods\another_life.dll` chain-loader | Release DLL verified (`exports.def` linked cleanly) |

---

## 3. Public Edition Catalog Inventory (`data/catalog_public.json`)

| Category | Public Edition Cap | Authored Count | IDs Included |
| :--- | :---: | :---: | :--- |
| Starter Archetypes | `3` | **3** | `neon_bouncer`, `gellhorn_mechanic`, `street_zero` |
| Legal Daily Jobs | `3` | **3** | `club_bouncer`, `port_logistics`, `leonida_tow` |
| Residential Properties | `6` (Max `2` rented) | **6** | `prop_south_vice_motel`, `prop_gellhorn_port_studio`, `prop_ambrosia_bungalow`, `prop_little_cuba_duplex`, `prop_vice_beach_artdeco_1br`, `prop_downtown_brickell_loft` |
| Small/Medium Garages | `4` (`2-car` / `6-car`) | **4** | `garage_vice_alley_2`, `garage_gellhorn_dock_2`, `garage_little_cuba_6`, `garage_downtown_parkade_6` |
| Consumables | Open | **4** | `cuban_cafecito`, `chilled_coconut_water`, `croqueta_medianoche_combo`, `calle_ocho_ropa_vieja` |
| Romance Companions (SFW Fade-to-Black) | Open | **2** | `partner_valeria_dj`, `partner_mateo_harbor` |
| *The Neon Crown* Storyline | Act 1 (`Ch. 1–2`) | **2 Chapters** | `neon_crown_act1_ch1`, `neon_crown_act1_ch2` |
