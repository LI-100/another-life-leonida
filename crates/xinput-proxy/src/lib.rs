//! # `xinput-proxy` (`xinput1_4.dll`)
//!
//! Plug-and-play drop-in XInput 1.4 dynamic proxy & mod loader for **VODKA**
//! (`game_scarlett_master.exe` `v1.0.2.1`), inspired by the `fxceless/bbc-mods` architecture:
//! - Dynamically forwards all 7 standard XInput exports (`XInputGetState`, `XInputSetState`,
//!   `XInputGetCapabilities`, `XInputEnable`, `XInputGetBatteryInformation`,
//!   `XInputGetKeystroke`, `XInputGetDSoundAudioDeviceGuids`) to
//!   `%SystemRoot%\System32\xinput1_4.dll`.
//! - Leaves `vodka-launcher.exe` and non-game tools completely untouched: only activates mod
//!   chain-loading once mapped `game_scarlett_master.exe` PE64 headers & prologue bytes are
//!   verified in process memory.
//! - Chain-loads `bbc_mods.dll` if present beside `vodka.exe`, then loads `mods\another_life.dll`
//!   and invokes its `bbc_mod_init` C-ABI entry point.

use std::ffi::{CString, c_void};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use windows_sys::Win32::Foundation::{HINSTANCE, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{
    DisableThreadLibraryCalls, GetModuleFileNameW, GetModuleHandleW, GetProcAddress, LoadLibraryW,
};
use windows_sys::Win32::System::Memory::{
    MEMORY_BASIC_INFORMATION, MEM_COMMIT, PAGE_EXECUTE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE,
    PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_NOACCESS, PAGE_READONLY, PAGE_READWRITE,
    PAGE_WRITECOPY, VirtualQuery,
};
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;

const DLL_PROCESS_ATTACH: u32 = 1;
const ERROR_DEVICE_NOT_CONNECTED: u32 = 1167;

const SCARLETT_IMAGE_BASE: usize = 0x1_4000_0000;
const SCARLETT_MIN_IMAGE_SIZE: u32 = 0x0AC0_0000;
const RVA_EVERY_FRAME_STREAM: usize = 0x00C4_CE10;

#[repr(C)]
pub struct XInputGamepad {
    pub buttons: u16,
    pub left_trigger: u8,
    pub right_trigger: u8,
    pub thumb_lx: i16,
    pub thumb_ly: i16,
    pub thumb_rx: i16,
    pub thumb_ry: i16,
}

#[repr(C)]
pub struct XInputState {
    pub packet_number: u32,
    pub gamepad: XInputGamepad,
}

#[repr(C)]
pub struct XInputVibration {
    pub left_motor_speed: u16,
    pub right_motor_speed: u16,
}

#[repr(C)]
pub struct XInputCapabilities {
    pub r#type: u8,
    pub sub_type: u8,
    pub flags: u16,
    pub gamepad: XInputGamepad,
    pub vibration: XInputVibration,
}

#[repr(C)]
pub struct XInputBatteryInformation {
    pub battery_type: u8,
    pub battery_level: u8,
}

#[repr(C)]
pub struct XInputKeystroke {
    pub virtual_key: u16,
    pub unicode: u16,
    pub flags: u16,
    pub user_index: u8,
    pub hid_code: u8,
}

#[repr(C)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

type FnXInputGetState = unsafe extern "system" fn(u32, *mut XInputState) -> u32;
type FnXInputSetState = unsafe extern "system" fn(u32, *const XInputVibration) -> u32;
type FnXInputGetCapabilities =
    unsafe extern "system" fn(u32, u32, *mut XInputCapabilities) -> u32;
type FnXInputEnable = unsafe extern "system" fn(i32);
type FnXInputGetBatteryInformation =
    unsafe extern "system" fn(u32, u8, *mut XInputBatteryInformation) -> u32;
type FnXInputGetKeystroke = unsafe extern "system" fn(u32, u32, *mut XInputKeystroke) -> u32;
type FnXInputGetDSoundAudioDeviceGuids =
    unsafe extern "system" fn(u32, *mut Guid, *mut Guid) -> u32;
type FnBbcModInit = unsafe extern "C" fn(*const c_void) -> i32;

struct SystemXInputTable {
    _module: HMODULE,
    get_state: Option<FnXInputGetState>,
    set_state: Option<FnXInputSetState>,
    get_capabilities: Option<FnXInputGetCapabilities>,
    enable: Option<FnXInputEnable>,
    get_battery_info: Option<FnXInputGetBatteryInformation>,
    get_keystroke: Option<FnXInputGetKeystroke>,
    get_dsound_guids: Option<FnXInputGetDSoundAudioDeviceGuids>,
}

unsafe impl Send for SystemXInputTable {}
unsafe impl Sync for SystemXInputTable {}

static SYSTEM_XINPUT: OnceLock<SystemXInputTable> = OnceLock::new();
static LOADER_SPAWNED: AtomicBool = AtomicBool::new(false);

fn to_wide_null(path: &Path) -> Vec<u16> {
    path.as_os_str()
        .encode_wide()
        .chain(core::iter::once(0))
        .collect()
}

unsafe fn resolve_proc<T: Copy>(module: HMODULE, name: &str) -> Option<T> {
    let c_name = CString::new(name).ok()?;
    let addr = unsafe { GetProcAddress(module, c_name.as_ptr().cast()) }?;
    Some(unsafe { core::mem::transmute_copy(&addr) })
}

fn load_system_xinput() -> &'static SystemXInputTable {
    SYSTEM_XINPUT.get_or_init(|| {
        let mut sys_buf = [0u16; 512];
        let len = unsafe { GetSystemDirectoryW(sys_buf.as_mut_ptr(), sys_buf.len() as u32) };
        let sys_dir = if len > 0 {
            PathBuf::from(String::from_utf16_lossy(&sys_buf[..len as usize]))
        } else {
            PathBuf::from(r"C:\Windows\System32")
        };
        let dll_path = sys_dir.join("xinput1_4.dll");
        let wide = to_wide_null(&dll_path);
        let module = unsafe { LoadLibraryW(wide.as_ptr()) };

        if module.is_null() {
            return SystemXInputTable {
                _module: core::ptr::null_mut(),
                get_state: None,
                set_state: None,
                get_capabilities: None,
                enable: None,
                get_battery_info: None,
                get_keystroke: None,
                get_dsound_guids: None,
            };
        }

        unsafe {
            SystemXInputTable {
                _module: module,
                get_state: resolve_proc(module, "XInputGetState"),
                set_state: resolve_proc(module, "XInputSetState"),
                get_capabilities: resolve_proc(module, "XInputGetCapabilities"),
                enable: resolve_proc(module, "XInputEnable"),
                get_battery_info: resolve_proc(module, "XInputGetBatteryInformation"),
                get_keystroke: resolve_proc(module, "XInputGetKeystroke"),
                get_dsound_guids: resolve_proc(module, "XInputGetDSoundAudioDeviceGuids"),
            }
        }
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XInputGetState(
    dw_user_index: u32,
    p_state: *mut XInputState,
) -> u32 {
    match load_system_xinput().get_state {
        Some(f) => unsafe { f(dw_user_index, p_state) },
        None => ERROR_DEVICE_NOT_CONNECTED,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XInputSetState(
    dw_user_index: u32,
    p_vibration: *const XInputVibration,
) -> u32 {
    match load_system_xinput().set_state {
        Some(f) => unsafe { f(dw_user_index, p_vibration) },
        None => ERROR_DEVICE_NOT_CONNECTED,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XInputGetCapabilities(
    dw_user_index: u32,
    dw_flags: u32,
    p_capabilities: *mut XInputCapabilities,
) -> u32 {
    match load_system_xinput().get_capabilities {
        Some(f) => unsafe { f(dw_user_index, dw_flags, p_capabilities) },
        None => ERROR_DEVICE_NOT_CONNECTED,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XInputEnable(enable: i32) {
    if let Some(f) = load_system_xinput().enable {
        unsafe { f(enable) };
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XInputGetBatteryInformation(
    dw_user_index: u32,
    dev_type: u8,
    p_battery_information: *mut XInputBatteryInformation,
) -> u32 {
    match load_system_xinput().get_battery_info {
        Some(f) => unsafe { f(dw_user_index, dev_type, p_battery_information) },
        None => ERROR_DEVICE_NOT_CONNECTED,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XInputGetKeystroke(
    dw_user_index: u32,
    dw_reserved: u32,
    p_keystroke: *mut XInputKeystroke,
) -> u32 {
    match load_system_xinput().get_keystroke {
        Some(f) => unsafe { f(dw_user_index, dw_reserved, p_keystroke) },
        None => ERROR_DEVICE_NOT_CONNECTED,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XInputGetDSoundAudioDeviceGuids(
    dw_user_index: u32,
    p_dsound_render_guid: *mut Guid,
    p_dsound_capture_guid: *mut Guid,
) -> u32 {
    match load_system_xinput().get_dsound_guids {
        Some(f) => unsafe { f(dw_user_index, p_dsound_render_guid, p_dsound_capture_guid) },
        None => ERROR_DEVICE_NOT_CONNECTED,
    }
}

fn current_exe_path() -> Option<PathBuf> {
    let mut buf = [0u16; 1024];
    let len =
        unsafe { GetModuleFileNameW(core::ptr::null_mut(), buf.as_mut_ptr(), buf.len() as u32) };
    if len == 0 {
        return None;
    }
    Some(PathBuf::from(String::from_utf16_lossy(&buf[..len as usize])))
}

/// Immediately excludes `vodka-launcher.exe` and other launcher/helper processes so
/// only the actual game host process can ever activate mod loading.
fn is_excluded_launcher_process(exe_path: &Path) -> bool {
    let Some(name) = exe_path.file_name().and_then(|s| s.to_str()) else {
        return true;
    };
    let lower = name.to_ascii_lowercase();
    lower.contains("launcher") || lower.contains("unins") || lower.contains("crash")
}

/// Verifies that `game_scarlett_master.exe` (`v1.0.2.1`) is mapped with valid PE64 headers
/// and valid x86_64 function prologue bytes at `RVA_EVERY_FRAME_STREAM`.
fn is_scarlett_pe_and_prologue_mapped() -> bool {
    let scarlett_wide: [u16; 25] = [
        b'g' as u16,
        b'a' as u16,
        b'm' as u16,
        b'e' as u16,
        b'_' as u16,
        b's' as u16,
        b'c' as u16,
        b'a' as u16,
        b'r' as u16,
        b'l' as u16,
        b'e' as u16,
        b't' as u16,
        b't' as u16,
        b'_' as u16,
        b'm' as u16,
        b'a' as u16,
        b's' as u16,
        b't' as u16,
        b'e' as u16,
        b'r' as u16,
        b'.' as u16,
        b'e' as u16,
        b'x' as u16,
        b'e' as u16,
        0,
    ];
    let handle = unsafe { GetModuleHandleW(scarlett_wide.as_ptr()) };
    let base = if !handle.is_null() {
        handle as usize
    } else {
        SCARLETT_IMAGE_BASE
    };

    if !is_page_readable(base, 0x1000, false) {
        return false;
    }

    let hdr = unsafe { core::slice::from_raw_parts(base as *const u8, 0x400) };
    if hdr[0] != b'M' || hdr[1] != b'Z' {
        return false;
    }
    let lfanew = u32::from_le_bytes([hdr[0x3C], hdr[0x3D], hdr[0x3E], hdr[0x3F]]) as usize;
    if lfanew < 0x40 || lfanew + 0x90 > hdr.len() {
        return false;
    }
    if &hdr[lfanew..lfanew + 4] != b"PE\0\0" {
        return false;
    }
    let machine = u16::from_le_bytes([hdr[lfanew + 4], hdr[lfanew + 5]]);
    if machine != 0x8664 {
        return false;
    }
    let opt = lfanew + 24;
    let size_of_image =
        u32::from_le_bytes([hdr[opt + 56], hdr[opt + 57], hdr[opt + 58], hdr[opt + 59]]);
    if size_of_image < SCARLETT_MIN_IMAGE_SIZE {
        return false;
    }

    // Verify executable prologue bytes at `RVA_EVERY_FRAME_STREAM`
    let code_va = base.wrapping_add(RVA_EVERY_FRAME_STREAM);
    if !is_page_readable(code_va, 16, true) {
        return false;
    }
    let prologue = unsafe { core::slice::from_raw_parts(code_va as *const u8, 4) };
    !((prologue[0] == 0x00 && prologue[1] == 0x00)
        || prologue[0] == 0xCC
        || prologue[0] == 0xC3
        || (prologue[0] == 0xFF && prologue[1] == 0xFF))
}

fn is_page_readable(addr: usize, len: usize, require_exec: bool) -> bool {
    let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { core::mem::zeroed() };
    let res = unsafe {
        VirtualQuery(
            addr as *const c_void,
            &mut mbi,
            core::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
        )
    };
    if res == 0 || mbi.State != MEM_COMMIT {
        return false;
    }
    if (mbi.Protect & (PAGE_NOACCESS | PAGE_GUARD)) != 0 {
        return false;
    }
    let end = (mbi.BaseAddress as usize).saturating_add(mbi.RegionSize);
    if addr.saturating_add(len) > end {
        return false;
    }
    let exec_mask =
        PAGE_EXECUTE | PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY;
    if require_exec {
        (mbi.Protect & exec_mask) != 0
    } else {
        (mbi.Protect & (exec_mask | PAGE_READONLY | PAGE_READWRITE | PAGE_WRITECOPY)) != 0
    }
}

fn chain_load_mods(host_dir: PathBuf) {
    // Wait up to 30 seconds for VODKA to finish mapping `game_scarlett_master.exe`
    let mut verified = false;
    for _ in 0..120 {
        if is_scarlett_pe_and_prologue_mapped() {
            verified = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    if !verified {
        return;
    }

    // 1. Chain-load `bbc_mods.dll` if present beside `vodka.exe`
    let bbc_mods_path = host_dir.join("bbc_mods.dll");
    if bbc_mods_path.exists() {
        let wide = to_wide_null(&bbc_mods_path);
        let _ = unsafe { LoadLibraryW(wide.as_ptr()) };
    }

    // 2. Load `mods\another_life.dll` and invoke `bbc_mod_init` (idempotent if bbc_mods already initialized it)
    let plugin_path = host_dir.join("mods").join("another_life.dll");
    if plugin_path.exists() {
        let wide = to_wide_null(&plugin_path);
        let module = unsafe { LoadLibraryW(wide.as_ptr()) };
        if !module.is_null() {
            if let Some(init_fn) = unsafe { resolve_proc::<FnBbcModInit>(module, "bbc_mod_init") }
            {
                unsafe {
                    let _ = init_fn(core::ptr::null());
                }
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn DllMain(
    hinst_dll: HINSTANCE,
    fdw_reason: u32,
    _lpv_reserved: *mut c_void,
) -> i32 {
    if fdw_reason == DLL_PROCESS_ATTACH {
        unsafe {
            let _ = DisableThreadLibraryCalls(hinst_dll);
        }
        if let Some(exe_path) = current_exe_path() {
            if !is_excluded_launcher_process(&exe_path) {
                if let Some(host_dir) = exe_path.parent().map(Path::to_path_buf) {
                    if LOADER_SPAWNED
                        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                        .is_ok()
                    {
                        let _ = std::thread::Builder::new()
                            .name("xinput-another-life-chainloader".to_string())
                            .spawn(move || chain_load_mods(host_dir));
                    }
                }
            }
        }
    }
    1
}
