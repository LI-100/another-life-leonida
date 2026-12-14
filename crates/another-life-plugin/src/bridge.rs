//! Typed Win64 C-ABI bridge bindings to `game_scarlett_master.exe` (`v1.0.2.1`) inside VODKA.

use crate::pe_verify::VerifiedPeSummary;
use crate::rva::*;
use al_core::BridgeCommand;
use std::ffi::CString;

type FnEveryFrameStream = unsafe extern "C" fn();
type FnSetEntityCoords =
    unsafe extern "C" fn(entity: *mut core::ffi::c_void, x: f32, y: f32, z: f32, clear_area: u8);
type FnGetProgressionMgr = unsafe extern "C" fn() -> *mut core::ffi::c_void;
type FnGetLocalInventory = unsafe extern "C" fn() -> *mut core::ffi::c_void;
type FnGetCurrencyBalance = unsafe extern "C" fn(inv: *const core::ffi::c_void) -> i64;
type FnHudRefreshAllCash = unsafe extern "C" fn();
type FnBlipCreate =
    unsafe extern "C" fn(sprite_id: i32, x: f32, y: f32, z: f32) -> i32;
type FnMapSetBlipRoute = unsafe extern "C" fn(blip_handle: i32, enabled: u8);
type FnUiDataModelRegisterRoot =
    unsafe extern "C" fn(model_name: *const i8, root_ctx: *const core::ffi::c_void) -> u8;
type FnFeedPostType1 = unsafe extern "C" fn(title: *const i8, body: *const i8) -> i32;
type FnFeedPostModal = unsafe extern "C" fn(title: *const i8, body: *const i8) -> i32;

/// Bound RAGE9 pointers constructed ONLY after `locate_and_verify_scarlett_image()` succeeds.
#[derive(Clone, Copy)]
pub struct VodkaRage9Bridge {
    pub image_base: usize,
    pub player_ped_ptr: *const *mut core::ffi::c_void,
    pub ped_pool_ptr: *const *mut core::ffi::c_void,
    pub vehicle_pool_ptr: *const *mut core::ffi::c_void,
    pub progression_root_ptr: *const *mut core::ffi::c_void,
    pub engine_time_ms_ptr: *const u32,
    pub user_pause_ptr: *const u8,
    pub every_frame_stream_va: usize,
    set_entity_coords: FnSetEntityCoords,
    get_progression_mgr: FnGetProgressionMgr,
    get_local_inventory: FnGetLocalInventory,
    get_currency_balance: FnGetCurrencyBalance,
    hud_refresh_all_cash: FnHudRefreshAllCash,
    blip_create: FnBlipCreate,
    map_set_blip_route: FnMapSetBlipRoute,
    ui_datamodel_register_root: FnUiDataModelRegisterRoot,
    feed_post_type1: FnFeedPostType1,
    feed_post_modal: FnFeedPostModal,
}

unsafe impl Send for VodkaRage9Bridge {}
unsafe impl Sync for VodkaRage9Bridge {}

#[repr(C)]
#[derive(Debug, Default)]
pub struct UiSurvivalDataModelSnapshot {
    pub hunger_pct: f32,
    pub thirst_pct: f32,
    pub fatigue_pct: f32,
    pub cash_dollars: i64,
}

impl VodkaRage9Bridge {
    /// Binds all 17 verified RVAs against a prologue-verified `game_scarlett_master.exe` image.
    ///
    /// # Safety
    /// Caller must supply a `VerifiedPeSummary` returned by `locate_and_verify_scarlett_image`.
    pub unsafe fn bind(verified: VerifiedPeSummary) -> Self {
        let base = verified.image_base;
        let _every_frame_fn: FnEveryFrameStream =
            unsafe { core::mem::transmute(resolve_va(base, RVA_EVERY_FRAME_STREAM)) };

        Self {
            image_base: base,
            player_ped_ptr: resolve_va(base, RVA_PLAYER_PED) as *const *mut core::ffi::c_void,
            ped_pool_ptr: resolve_va(base, RVA_PED_POOL) as *const *mut core::ffi::c_void,
            vehicle_pool_ptr: resolve_va(base, RVA_VEHICLE_POOL) as *const *mut core::ffi::c_void,
            progression_root_ptr: resolve_va(base, RVA_PROGRESSION_ROOT_PTR)
                as *const *mut core::ffi::c_void,
            engine_time_ms_ptr: resolve_va(base, ENGINE_TIME_MS) as *const u32,
            user_pause_ptr: resolve_va(base, USER_PAUSE) as *const u8,
            every_frame_stream_va: resolve_va(base, RVA_EVERY_FRAME_STREAM),
            set_entity_coords: unsafe {
                core::mem::transmute(resolve_va(base, RVA_SET_ENTITY_COORDS))
            },
            get_progression_mgr: unsafe {
                core::mem::transmute(resolve_va(base, RVA_GET_PROGRESSION_MGR))
            },
            get_local_inventory: unsafe {
                core::mem::transmute(resolve_va(base, RVA_GET_LOCAL_INVENTORY))
            },
            get_currency_balance: unsafe {
                core::mem::transmute(resolve_va(base, RVA_GET_CURRENCY_BALANCE))
            },
            hud_refresh_all_cash: unsafe {
                core::mem::transmute(resolve_va(base, RVA_HUD_REFRESH_ALL_CASH))
            },
            blip_create: unsafe { core::mem::transmute(resolve_va(base, RVA_BLIP_CREATE)) },
            map_set_blip_route: unsafe {
                core::mem::transmute(resolve_va(base, RVA_MAP_SET_BLIP_ROUTE))
            },
            ui_datamodel_register_root: unsafe {
                core::mem::transmute(resolve_va(base, RVA_UI_DATAMODEL_REGISTER_ROOT))
            },
            feed_post_type1: unsafe {
                core::mem::transmute(resolve_va(base, RVA_FEED_POST_TYPE1))
            },
            feed_post_modal: unsafe {
                core::mem::transmute(resolve_va(base, RVA_FEED_POST_MODAL))
            },
        }
    }

    pub fn read_engine_time_ms(&self) -> u32 {
        unsafe { core::ptr::read_volatile(self.engine_time_ms_ptr) }
    }

    pub fn is_user_paused(&self) -> bool {
        unsafe { core::ptr::read_volatile(self.user_pause_ptr) != 0 }
    }

    pub fn has_active_player_ped(&self) -> bool {
        let ped = unsafe { core::ptr::read_volatile(self.player_ped_ptr) };
        !ped.is_null()
    }

    pub fn query_vanilla_currency_balance(&self) -> Option<i64> {
        let inv = unsafe { (self.get_local_inventory)() };
        if inv.is_null() {
            return None;
        }
        Some(unsafe { (self.get_currency_balance)(inv) })
    }

    pub fn progression_manager_ready(&self) -> bool {
        let root = unsafe { core::ptr::read_volatile(self.progression_root_ptr) };
        if root.is_null() {
            return false;
        }
        let mgr = unsafe { (self.get_progression_mgr)() };
        !mgr.is_null()
    }

    pub fn register_ui_datamodel(&self, snapshot: &UiSurvivalDataModelSnapshot) -> bool {
        let Ok(name) = CString::new("another_life_public") else {
            return false;
        };
        let res = unsafe {
            (self.ui_datamodel_register_root)(
                name.as_ptr(),
                (snapshot as *const UiSurvivalDataModelSnapshot).cast(),
            )
        };
        res != 0
    }

    pub fn dispatch_command(&self, cmd: &BridgeCommand) {
        match cmd {
            BridgeCommand::FeedToast { title, body } => {
                if let (Ok(c_title), Ok(c_body)) =
                    (CString::new(title.as_str()), CString::new(body.as_str()))
                {
                    unsafe {
                        let _ = (self.feed_post_type1)(c_title.as_ptr(), c_body.as_ptr());
                    }
                }
            }
            BridgeCommand::ModalAlert { title, body } => {
                if let (Ok(c_title), Ok(c_body)) =
                    (CString::new(title.as_str()), CString::new(body.as_str()))
                {
                    unsafe {
                        let _ = (self.feed_post_modal)(c_title.as_ptr(), c_body.as_ptr());
                    }
                }
            }
            BridgeCommand::SyncHudCash { .. } => unsafe {
                (self.hud_refresh_all_cash)();
            },
            BridgeCommand::TeleportPlayer { coords } => {
                let ped = unsafe { core::ptr::read_volatile(self.player_ped_ptr) };
                if !ped.is_null() {
                    unsafe {
                        (self.set_entity_coords)(ped, coords[0], coords[1], coords[2], 1);
                    }
                }
            }
            BridgeCommand::SetMapBlipAndRoute { coords, .. } => unsafe {
                let blip = (self.blip_create)(1, coords[0], coords[1], coords[2]);
                if blip > 0 {
                    (self.map_set_blip_route)(blip, 1);
                }
            },
            BridgeCommand::SpawnDeliveredVehicle { plate, coords, .. } => {
                if let (Ok(c_title), Ok(c_body)) = (
                    CString::new("Mechanic Roadside Delivery"),
                    CString::new(format!(
                        "Vehicle [{}] delivered at ({:.0}, {:.0}).",
                        plate, coords[0], coords[1]
                    )),
                ) {
                    unsafe {
                        let _ = (self.feed_post_type1)(c_title.as_ptr(), c_body.as_ptr());
                    }
                }
            }
            BridgeCommand::ScreenBlackFade { .. } => {
                // Handled by cutscene transition timing & ambient toast notifications
            }
        }
    }
}
