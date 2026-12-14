//! Verified `game_scarlett_master.exe` (`v1.0.2.1`) RVAs for **VODKA** runtime bridging.
//!
//! Reference architecture & verified address map credit:
//! - **VODKA** by skuza
//! - **fxceless/bbc-mods** (GPL-3.0) `v1.0.2.1` RAGE9 symbol & UI DataModel research

/// Default mapped image base of `game_scarlett_master.exe` (`v1.0.2.1`) inside VODKA.
pub const GAME_IMAGE_BASE: usize = 0x1_4000_0000;

/// Minimum expected mapped `SizeOfImage` covering all verified code & data sections.
pub const MIN_GAME_IMAGE_SIZE: usize = 0x0AC0_0000;

// --- Entity & Pool Globals ---
pub const RVA_PLAYER_PED: usize = 0x0AB5_6E38;
pub const RVA_PED_POOL: usize = 0x0ABB_6918;
pub const RVA_VEHICLE_POOL: usize = 0x0ABB_E8C8;

// --- Frame Tick & Entity Transform Functions ---
pub const RVA_EVERY_FRAME_STREAM: usize = 0x00C4_CE10;
pub const RVA_SET_ENTITY_COORDS: usize = 0x01B7_4350;

// --- Progression, Inventory & Cash Economy ---
pub const RVA_GET_PROGRESSION_MGR: usize = 0x0020_3E00;
pub const RVA_PROGRESSION_ROOT_PTR: usize = 0x0A92_2F98;
pub const RVA_GET_LOCAL_INVENTORY: usize = 0x00D0_C870;
pub const RVA_GET_CURRENCY_BALANCE: usize = 0x00B1_EF00;
pub const RVA_HUD_REFRESH_ALL_CASH: usize = 0x05B7_6B10;

// --- Map Blips, UI DataModel & Feed Notifications ---
pub const RVA_BLIP_CREATE: usize = 0x00C1_C150;
pub const RVA_MAP_SET_BLIP_ROUTE: usize = 0x02D1_EC70;
pub const RVA_UI_DATAMODEL_REGISTER_ROOT: usize = 0x01B1_8260;
pub const RVA_FEED_POST_TYPE1: usize = 0x0225_C6F0;
pub const RVA_FEED_POST_MODAL: usize = 0x0225_CCB0;

// --- Engine Clock & Pause State Globals ---
pub const ENGINE_TIME_MS: usize = 0x0ABB_EF40;
pub const USER_PAUSE: usize = 0x0ABB_E2E0;

/// All executable function RVAs that must pass `VirtualQuery` + x86_64 prologue validation
/// before runtime pointers are bound.
pub const VERIFIED_CODE_RVAS: &[(&str, usize)] = &[
    ("RVA_EVERY_FRAME_STREAM", RVA_EVERY_FRAME_STREAM),
    ("RVA_SET_ENTITY_COORDS", RVA_SET_ENTITY_COORDS),
    ("RVA_GET_PROGRESSION_MGR", RVA_GET_PROGRESSION_MGR),
    ("RVA_GET_LOCAL_INVENTORY", RVA_GET_LOCAL_INVENTORY),
    ("RVA_GET_CURRENCY_BALANCE", RVA_GET_CURRENCY_BALANCE),
    ("RVA_HUD_REFRESH_ALL_CASH", RVA_HUD_REFRESH_ALL_CASH),
    ("RVA_BLIP_CREATE", RVA_BLIP_CREATE),
    ("RVA_MAP_SET_BLIP_ROUTE", RVA_MAP_SET_BLIP_ROUTE),
    (
        "RVA_UI_DATAMODEL_REGISTER_ROOT",
        RVA_UI_DATAMODEL_REGISTER_ROOT,
    ),
    ("RVA_FEED_POST_TYPE1", RVA_FEED_POST_TYPE1),
    ("RVA_FEED_POST_MODAL", RVA_FEED_POST_MODAL),
];

/// All global data RVAs that must reside within committed readable/writable pages.
pub const VERIFIED_DATA_RVAS: &[(&str, usize)] = &[
    ("RVA_PLAYER_PED", RVA_PLAYER_PED),
    ("RVA_PED_POOL", RVA_PED_POOL),
    ("RVA_VEHICLE_POOL", RVA_VEHICLE_POOL),
    ("RVA_PROGRESSION_ROOT_PTR", RVA_PROGRESSION_ROOT_PTR),
    ("ENGINE_TIME_MS", ENGINE_TIME_MS),
    ("USER_PAUSE", USER_PAUSE),
];

#[inline]
pub const fn resolve_va(image_base: usize, rva: usize) -> usize {
    image_base.wrapping_add(rva)
}
