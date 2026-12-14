//! # `another-life-plugin` (`another_life.dll`)
//!
//! Runtime bridge for **Leonida: Another Life — Free Public Edition** on **VODKA**
//! (`game_scarlett_master.exe` `v1.0.2.1`, ImageBase `0x140000000`).
//!
//! - Prologue-verified RAGE9 symbol bindings across all 17 verified RVAs.
//! - Exposes `bbc_mod_init` C-ABI entry point for seamless `fxceless/bbc-mods` bus compatibility.
//! - Live `mods.ini` hot-reload and non-invasive JSON sidecar persistence.

pub mod bridge;
pub mod pe_verify;
pub mod rva;

use crate::bridge::{UiSurvivalDataModelSnapshot, VodkaRage9Bridge};
use crate::pe_verify::locate_and_verify_scarlett_image;
use al_core::{
    AnotherLifeEngine, ModsIniConfig, ModsIniHotReloader, PublicCatalog, SidecarSaveData,
};
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::HINSTANCE;
use windows_sys::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

const DLL_PROCESS_DETACH: u32 = 0;
const DLL_PROCESS_ATTACH: u32 = 1;

static INITIALIZED: AtomicBool = AtomicBool::new(false);
static SHUTTING_DOWN: AtomicBool = AtomicBool::new(false);
static RUNTIME_STATE: OnceLock<Mutex<PluginRuntime>> = OnceLock::new();

const EDITION_CSTR: &[u8] = b"Leonida: Another Life - Free Public Edition v0.1.0 (VODKA v1.0.2.1)\0";

/// Real-time to in-game time scale: 2000 ms real time = 1 in-game minute (`1/60` hour).
const REAL_MS_PER_GAME_HOUR: f32 = 120_000.0;

pub struct PluginRuntime {
    pub root_dir: PathBuf,
    pub engine: AnotherLifeEngine,
    pub hot_reloader: ModsIniHotReloader,
    pub rage_bridge: Option<VodkaRage9Bridge>,
    pub ui_snapshot: Box<UiSurvivalDataModelSnapshot>,
    last_engine_time_ms: Option<u32>,
    last_hot_reload_check: Instant,
    last_autosave: Instant,
    prev_f7: bool,
    prev_f8: bool,
    prev_f9: bool,
    prev_f10: bool,
}

impl PluginRuntime {
    pub fn bootstrap(root_dir: PathBuf) -> Result<Self, String> {
        let ini_path = root_dir.join("mods.ini");
        let hot_reloader = ModsIniHotReloader::new(&ini_path);
        let config = hot_reloader.config().clone();

        let catalog_override = root_dir
            .join("data")
            .join("another_life")
            .join("catalog_public.json");
        let catalog = if catalog_override.exists() {
            let raw = std::fs::read_to_string(&catalog_override)
                .map_err(|e| format!("Failed reading catalog {}: {e}", catalog_override.display()))?;
            PublicCatalog::from_json_str(&raw)?
        } else {
            PublicCatalog::embedded()?
        };

        let save_path = SidecarSaveData::resolve_path(&root_dir, config.save_slot);
        let engine = if save_path.exists() {
            match SidecarSaveData::load_from_path(&save_path) {
                Ok(saved) => AnotherLifeEngine::from_loaded_save(catalog, config.clone(), saved),
                Err(_) => AnotherLifeEngine::new_with_archetype(
                    catalog,
                    config.clone(),
                    &config.starting_archetype,
                )
                .map_err(|e| format!("Engine bootstrap error: {e:?}"))?,
            }
        } else {
            let eng = AnotherLifeEngine::new_with_archetype(
                catalog,
                config.clone(),
                &config.starting_archetype,
            )
            .map_err(|e| format!("Engine bootstrap error: {e:?}"))?;
            let _ = eng.save_sidecar(&root_dir);
            eng
        };

        let rage_bridge = locate_and_verify_scarlett_image()
            .ok()
            .map(|verified| unsafe { VodkaRage9Bridge::bind(verified) });

        let ui_snapshot = Box::new(UiSurvivalDataModelSnapshot {
            hunger_pct: engine.state.survival.hunger,
            thirst_pct: engine.state.survival.thirst,
            fatigue_pct: engine.state.survival.fatigue,
            cash_dollars: engine.state.portfolio.cash,
        });

        if let Some(ref bridge) = rage_bridge {
            let _ = bridge.register_ui_datamodel(&ui_snapshot);
        }

        Ok(Self {
            root_dir,
            engine,
            hot_reloader,
            rage_bridge,
            ui_snapshot,
            last_engine_time_ms: None,
            last_hot_reload_check: Instant::now(),
            last_autosave: Instant::now(),
            prev_f7: false,
            prev_f8: false,
            prev_f9: false,
            prev_f10: false,
        })
    }

    pub fn tick(&mut self, fallback_dt_ms: u32) {
        // 1. Poll live `mods.ini` hot-reload
        let reload_interval = Duration::from_millis(self.engine.config.hot_reload_interval_ms);
        if self.last_hot_reload_check.elapsed() >= reload_interval {
            self.last_hot_reload_check = Instant::now();
            if let Some(new_cfg) = self.hot_reloader.poll_reload() {
                self.engine.apply_hot_reloaded_config(new_cfg);
            }
        }

        if !self.engine.config.enabled {
            return;
        }

        // 2. Late-bind RAGE9 bridge if game image finished mapping after plugin attach
        if self.rage_bridge.is_none() {
            if let Ok(verified) = locate_and_verify_scarlett_image() {
                let bound = unsafe { VodkaRage9Bridge::bind(verified) };
                let _ = bound.register_ui_datamodel(&self.ui_snapshot);
                self.rage_bridge = Some(bound);
            }
        }

        // 3. Compute pause-aware delta time from `ENGINE_TIME_MS` & `USER_PAUSE`
        let dt_ms = if let Some(ref bridge) = self.rage_bridge {
            if bridge.is_user_paused() || !bridge.has_active_player_ped() {
                0
            } else {
                let now_ms = bridge.read_engine_time_ms();
                let delta = match self.last_engine_time_ms {
                    Some(prev) => now_ms.wrapping_sub(prev).min(5_000),
                    None => fallback_dt_ms,
                };
                self.last_engine_time_ms = Some(now_ms);
                delta
            }
        } else {
            fallback_dt_ms
        };

        if dt_ms > 0 {
            let game_hours = (dt_ms as f32) / REAL_MS_PER_GAME_HOUR;
            self.engine.advance_game_hours(game_hours);
            self.poll_hotkeys();
        }

        // 4. Refresh UI DataModel snapshot & flush pending commands to RAGE9
        self.ui_snapshot.hunger_pct = self.engine.state.survival.hunger;
        self.ui_snapshot.thirst_pct = self.engine.state.survival.thirst;
        self.ui_snapshot.fatigue_pct = self.engine.state.survival.fatigue;
        self.ui_snapshot.cash_dollars = self.engine.state.portfolio.cash;

        let cmds = self.engine.drain_commands();
        if let Some(ref bridge) = self.rage_bridge {
            for cmd in &cmds {
                bridge.dispatch_command(cmd);
            }
        }

        // 5. Periodic non-invasive sidecar autosave every 90 seconds
        if self.last_autosave.elapsed() >= Duration::from_secs(90) {
            self.last_autosave = Instant::now();
            let _ = self.engine.save_sidecar(&self.root_dir);
        }
    }

    fn poll_hotkeys(&mut self) {
        if self.rage_bridge.is_none() {
            return;
        }
        let f7 = key_down(vk_from_name(&self.engine.config.key_open_life_menu, 0x76));
        let f8 = key_down(vk_from_name(&self.engine.config.key_quick_eat_drink, 0x77));
        let f9 = key_down(vk_from_name(&self.engine.config.key_mechanic_delivery, 0x78));
        let f10 = key_down(vk_from_name(&self.engine.config.key_quick_save_sidecar, 0x79));

        if f7 && !self.prev_f7 {
            let s = &self.engine.state.survival;
            if let Some(ref bridge) = self.rage_bridge {
                bridge.dispatch_command(&al_core::BridgeCommand::FeedToast {
                    title: "Another Life Status (Public)".to_string(),
                    body: format!(
                        "Hunger {:.0}% | Thirst {:.0}% | Fatigue {:.0}% | Cash ${}",
                        s.hunger, s.thirst, s.fatigue, self.engine.state.portfolio.cash
                    ),
                });
            }
        }
        if f8 && !self.prev_f8 {
            let _ = self.engine.buy_and_consume("croqueta_medianoche_combo");
            let _ = self.engine.buy_and_consume("chilled_coconut_water");
        }
        if f9 && !self.prev_f9 {
            let first_plate = self
                .engine
                .state
                .portfolio
                .garages
                .values()
                .flat_map(|g| g.vehicles.iter())
                .map(|v| v.plate.clone())
                .next();
            if let Some(plate) = first_plate {
                let coords = self.engine.state.story_bridge.freeroam_hub_coords;
                let _ = self.engine.call_mechanic_roadside_delivery(&plate, coords);
            }
        }
        if f10 && !self.prev_f10 {
            if self.engine.save_sidecar(&self.root_dir).is_ok() {
                if let Some(ref bridge) = self.rage_bridge {
                    bridge.dispatch_command(&al_core::BridgeCommand::FeedToast {
                        title: "Another Life Sidecar Saved".to_string(),
                        body: "Saved data/another_life/another_life_public_save.json".to_string(),
                    });
                }
            }
        }

        self.prev_f7 = f7;
        self.prev_f8 = f8;
        self.prev_f9 = f9;
        self.prev_f10 = f10;
    }
}

fn key_down(vk: i32) -> bool {
    (unsafe { GetAsyncKeyState(vk) } as u16 & 0x8000) != 0
}

pub fn vk_from_name(name: &str, default_vk: i32) -> i32 {
    match name.trim().to_ascii_uppercase().as_str() {
        "F1" => 0x70,
        "F2" => 0x71,
        "F3" => 0x72,
        "F4" => 0x73,
        "F5" => 0x74,
        "F6" => 0x75,
        "F7" => 0x76,
        "F8" => 0x77,
        "F9" => 0x78,
        "F10" => 0x79,
        "F11" => 0x7A,
        "F12" => 0x7B,
        _ => default_vk,
    }
}

fn detect_host_exe_path() -> Option<PathBuf> {
    let mut buf = [0u16; 1024];
    let len = unsafe { GetModuleFileNameW(core::ptr::null_mut(), buf.as_mut_ptr(), buf.len() as u32) };
    if len == 0 {
        return None;
    }
    Some(PathBuf::from(String::from_utf16_lossy(&buf[..len as usize])))
}

fn is_target_vodka_game_process(exe_path: &Path) -> bool {
    let Some(stem) = exe_path.file_name().and_then(|s| s.to_str()) else {
        return false;
    };
    let lower = stem.to_ascii_lowercase();
    if lower.contains("launcher") || lower.contains("cargo") || lower.contains("test") {
        return false;
    }
    lower == "vodka.exe"
        || lower == "game_scarlett_master.exe"
        || locate_and_verify_scarlett_image().is_ok()
}

fn initialize_runtime_once() -> i32 {
    if INITIALIZED
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return 0;
    }

    let root_dir = detect_host_exe_path()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));

    let Ok(runtime) = PluginRuntime::bootstrap(root_dir) else {
        INITIALIZED.store(false, Ordering::SeqCst);
        return -1;
    };

    let _ = RUNTIME_STATE.set(Mutex::new(runtime));

    // Spawn lightweight background frame/hot-reload supervisor thread
    let _ = std::thread::Builder::new()
        .name("another-life-public-worker".to_string())
        .spawn(|| {
            while !SHUTTING_DOWN.load(Ordering::Relaxed) {
                if let Some(lock) = RUNTIME_STATE.get() {
                    if let Ok(mut rt) = lock.lock() {
                        rt.tick(100);
                    }
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        });

    0
}

/// `fxceless/bbc-mods` C-ABI plugin bus entry point.
#[unsafe(no_mangle)]
pub extern "C" fn bbc_mod_init(_host_ctx: *const c_void) -> i32 {
    initialize_runtime_once()
}

/// Explicit standalone C-ABI initialization entry point for `xinput1_4.dll` proxy loader.
#[unsafe(no_mangle)]
pub extern "C" fn another_life_init() -> i32 {
    initialize_runtime_once()
}

/// Manual frame-step C-ABI entry point for deterministic host drivers & tests.
#[unsafe(no_mangle)]
pub extern "C" fn another_life_tick(dt_ms: u32) -> i32 {
    if let Some(lock) = RUNTIME_STATE.get() {
        if let Ok(mut rt) = lock.lock() {
            rt.tick(dt_ms);
            return 0;
        }
    }
    -1
}

/// Flushes sidecar JSON save and stops the background worker cleanly.
#[unsafe(no_mangle)]
pub extern "C" fn another_life_shutdown() {
    SHUTTING_DOWN.store(true, Ordering::SeqCst);
    if let Some(lock) = RUNTIME_STATE.get() {
        if let Ok(rt) = lock.lock() {
            let _ = rt.engine.save_sidecar(&rt.root_dir);
        }
    }
}

/// Returns a static NUL-terminated edition identifier string.
#[unsafe(no_mangle)]
pub extern "C" fn another_life_edition() -> *const core::ffi::c_char {
    EDITION_CSTR.as_ptr().cast()
}

#[unsafe(no_mangle)]
pub extern "system" fn DllMain(
    _hinst_dll: HINSTANCE,
    fdw_reason: u32,
    _lpv_reserved: *mut c_void,
) -> i32 {
    match fdw_reason {
        DLL_PROCESS_ATTACH => {
            if let Some(exe) = detect_host_exe_path() {
                if is_target_vodka_game_process(&exe) {
                    let _ = std::thread::spawn(|| {
                        std::thread::sleep(Duration::from_millis(350));
                        let _ = initialize_runtime_once();
                    });
                }
            }
        }
        DLL_PROCESS_DETACH => {
            another_life_shutdown();
        }
        _ => {}
    }
    1
}

/// Unused helper keeping `ModsIniConfig` directly accessible from `another_life` rlib consumers.
pub fn default_plugin_config() -> ModsIniConfig {
    ModsIniConfig::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pe_verify::{
        PeVerifyError, validate_pe64_header_slice, validate_x64_function_prologue,
    };
    use crate::rva::*;

    #[test]
    fn verified_rva_table_matches_scarlett_v1_0_2_1_spec() {
        assert_eq!(GAME_IMAGE_BASE, 0x1_4000_0000);
        assert_eq!(RVA_PLAYER_PED, 0x0AB5_6E38);
        assert_eq!(RVA_PED_POOL, 0x0ABB_6918);
        assert_eq!(RVA_VEHICLE_POOL, 0x0ABB_E8C8);
        assert_eq!(RVA_EVERY_FRAME_STREAM, 0x00C4_CE10);
        assert_eq!(RVA_SET_ENTITY_COORDS, 0x01B7_4350);
        assert_eq!(RVA_GET_PROGRESSION_MGR, 0x0020_3E00);
        assert_eq!(RVA_PROGRESSION_ROOT_PTR, 0x0A92_2F98);
        assert_eq!(RVA_GET_LOCAL_INVENTORY, 0x00D0_C870);
        assert_eq!(RVA_GET_CURRENCY_BALANCE, 0x00B1_EF00);
        assert_eq!(RVA_HUD_REFRESH_ALL_CASH, 0x05B7_6B10);
        assert_eq!(RVA_BLIP_CREATE, 0x00C1_C150);
        assert_eq!(RVA_MAP_SET_BLIP_ROUTE, 0x02D1_EC70);
        assert_eq!(RVA_UI_DATAMODEL_REGISTER_ROOT, 0x01B1_8260);
        assert_eq!(RVA_FEED_POST_TYPE1, 0x0225_C6F0);
        assert_eq!(RVA_FEED_POST_MODAL, 0x0225_CCB0);
        assert_eq!(ENGINE_TIME_MS, 0x0ABB_EF40);
        assert_eq!(USER_PAUSE, 0x0ABB_E2E0);
        assert_eq!(VERIFIED_CODE_RVAS.len() + VERIFIED_DATA_RVAS.len(), 17);
    }

    #[test]
    fn pe64_header_and_x64_prologue_verifiers_accept_valid_and_reject_corrupt() {
        let mut fake_pe = vec![0u8; 0x400];
        // MZ
        fake_pe[0] = b'M';
        fake_pe[1] = b'Z';
        // e_lfanew = 0x80
        fake_pe[0x3C..0x40].copy_from_slice(&(0x80u32).to_le_bytes());
        // PE\0\0
        fake_pe[0x80..0x84].copy_from_slice(b"PE\0\0");
        // AMD64 machine 0x8664
        fake_pe[0x84..0x86].copy_from_slice(&(0x8664u16).to_le_bytes());
        // PE32+ magic 0x020B at 0x80 + 24 = 0x98
        fake_pe[0x98..0x9A].copy_from_slice(&(0x020Bu16).to_le_bytes());
        // SizeOfImage at 0x98 + 56 = 0xD0 -> 0x0C00_0000
        fake_pe[0xD0..0xD4].copy_from_slice(&(0x0C00_0000u32).to_le_bytes());

        let summary =
            validate_pe64_header_slice(&fake_pe, GAME_IMAGE_BASE, MIN_GAME_IMAGE_SIZE).unwrap();
        assert_eq!(summary.image_base, GAME_IMAGE_BASE);
        assert_eq!(summary.size_of_image, 0x0C00_0000);

        // Too-small launcher PE must be rejected
        fake_pe[0xD0..0xD4].copy_from_slice(&(0x0010_0000u32).to_le_bytes());
        assert!(matches!(
            validate_pe64_header_slice(&fake_pe, GAME_IMAGE_BASE, MIN_GAME_IMAGE_SIZE),
            Err(PeVerifyError::ImageTooSmall { .. })
        ));

        // Typical Win64 function prologue: `mov [rsp+8], rbx; push rdi; sub rsp, 0x20`
        assert!(validate_x64_function_prologue(&[
            0x48, 0x89, 0x5C, 0x24, 0x08, 0x57, 0x48, 0x83
        ]));
        // Reject zeroed, int3, or bare ret
        assert!(!validate_x64_function_prologue(&[0x00, 0x00, 0x00, 0x00]));
        assert!(!validate_x64_function_prologue(&[0xCC, 0xCC, 0xCC, 0xCC]));
        assert!(!validate_x64_function_prologue(&[0xC3, 0x90, 0x90, 0x90]));
    }

    #[test]
    fn launcher_and_test_executables_are_never_treated_as_vodka_game_host() {
        assert!(!is_target_vodka_game_process(Path::new(
            r"F:\Game\GTA VI\Vodka\vodka-launcher.exe"
        )));
        assert!(!is_target_vodka_game_process(Path::new(
            r"C:\Tools\cargo-test.exe"
        )));
    }
}
