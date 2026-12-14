//! PE64 header & x86_64 function prologue verification for `game_scarlett_master.exe` (`v1.0.2.1`).
//!
//! Ensures zero crashes or wild pointer dereferences if loaded into a mismatched binary
//! or non-game process (`vodka-launcher.exe`, unit-test runner, etc.).

use crate::rva::{
    GAME_IMAGE_BASE, MIN_GAME_IMAGE_SIZE, VERIFIED_CODE_RVAS, VERIFIED_DATA_RVAS, resolve_va,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{
    MEMORY_BASIC_INFORMATION, MEM_COMMIT, PAGE_EXECUTE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE,
    PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_NOACCESS, PAGE_READONLY, PAGE_READWRITE,
    PAGE_WRITECOPY, VirtualQuery,
};

const DOS_MAGIC_MZ: u16 = 0x5A4D;
const NT_MAGIC_PE: u32 = 0x0000_4550;
const IMAGE_FILE_MACHINE_AMD64: u16 = 0x8664;
const PE32_PLUS_OPTIONAL_MAGIC: u16 = 0x020B;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PeVerifyError {
    UnmappedBaseAddress(usize),
    DosHeaderInvalid,
    NtHeaderOutOfBounds,
    NtSignatureInvalid,
    NotAmd64Binary(u16),
    NotPe32Plus(u16),
    ImageTooSmall { found: u32, min_required: usize },
    CodeRvaNotExecutable { name: &'static str, va: usize },
    CodePrologueRejected { name: &'static str, bytes: [u8; 4] },
    DataRvaNotReadable { name: &'static str, va: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerifiedPeSummary {
    pub image_base: usize,
    pub size_of_image: u32,
    pub entry_point_rva: u32,
}

/// Pure-Rust validator over the first 4096 bytes of a PE64 image header.
/// Unit-testable offline without touching process memory.
pub fn validate_pe64_header_slice(
    header: &[u8],
    image_base: usize,
    min_image_size: usize,
) -> Result<VerifiedPeSummary, PeVerifyError> {
    if header.len() < 0x200 {
        return Err(PeVerifyError::DosHeaderInvalid);
    }
    let mz = u16::from_le_bytes([header[0], header[1]]);
    if mz != DOS_MAGIC_MZ {
        return Err(PeVerifyError::DosHeaderInvalid);
    }
    let lfanew = u32::from_le_bytes([
        header[0x3C],
        header[0x3D],
        header[0x3E],
        header[0x3F],
    ]) as usize;
    if lfanew < 0x40 || lfanew + 0x90 > header.len() {
        return Err(PeVerifyError::NtHeaderOutOfBounds);
    }

    let pe_sig = u32::from_le_bytes([
        header[lfanew],
        header[lfanew + 1],
        header[lfanew + 2],
        header[lfanew + 3],
    ]);
    if pe_sig != NT_MAGIC_PE {
        return Err(PeVerifyError::NtSignatureInvalid);
    }

    let machine = u16::from_le_bytes([header[lfanew + 4], header[lfanew + 5]]);
    if machine != IMAGE_FILE_MACHINE_AMD64 {
        return Err(PeVerifyError::NotAmd64Binary(machine));
    }

    let opt_offset = lfanew + 24;
    let opt_magic = u16::from_le_bytes([header[opt_offset], header[opt_offset + 1]]);
    if opt_magic != PE32_PLUS_OPTIONAL_MAGIC {
        return Err(PeVerifyError::NotPe32Plus(opt_magic));
    }

    let entry_point_rva = u32::from_le_bytes([
        header[opt_offset + 16],
        header[opt_offset + 17],
        header[opt_offset + 18],
        header[opt_offset + 19],
    ]);
    let size_of_image = u32::from_le_bytes([
        header[opt_offset + 56],
        header[opt_offset + 57],
        header[opt_offset + 58],
        header[opt_offset + 59],
    ]);
    if (size_of_image as usize) < min_image_size {
        return Err(PeVerifyError::ImageTooSmall {
            found: size_of_image,
            min_required: min_image_size,
        });
    }

    Ok(VerifiedPeSummary {
        image_base,
        size_of_image,
        entry_point_rva,
    })
}

/// Validates that the leading bytes at a function RVA look like a genuine compiled
/// Win64 x86_64 function prologue rather than zeroed memory, INT3 padding, or uninitialized data.
pub fn validate_x64_function_prologue(bytes: &[u8]) -> bool {
    if bytes.len() < 4 {
        return false;
    }
    let b0 = bytes[0];
    let b1 = bytes[1];

    // Reject zero-filled pages, INT3 breakpoint padding, bare RET stubs, or 0xFF 0xFF invalid opcodes
    if (b0 == 0x00 && b1 == 0x00)
        || b0 == 0xCC
        || b0 == 0xC3
        || (b0 == 0xFF && b1 == 0xFF)
    {
        return false;
    }

    // Standard Win64 prologues:
    // - REX prefix (0x40..=0x4F): `mov [rsp+..], rbx`, `sub rsp, imm`, `push r12..r15`, `lea ...`
    // - Non-REX `push rbx/rbp/rsi/rdi` (0x53, 0x55, 0x56, 0x57)
    // - Direct near/short jump or call thunk (`0xE8`, `0xE9`, `0xEB`, `0xFF 0x25`)
    // - `mov eax/ecx/edx` or `xor` (`0x31`, `0x33`, `0x83`, `0x89`, `0x8B`, `0xB8..=0xBF`)
    matches!(b0, 0x40..=0x4F | 0x53 | 0x55 | 0x56 | 0x57 | 0xE8 | 0xE9 | 0xEB | 0x31 | 0x33 | 0x83 | 0x89 | 0x8B | 0xB8..=0xBF)
        || (b0 == 0xFF && b1 == 0x25)
}

fn query_page_protection(addr: usize, min_bytes: usize) -> Option<u32> {
    let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { core::mem::zeroed() };
    let queried = unsafe {
        VirtualQuery(
            addr as *const core::ffi::c_void,
            &mut mbi,
            core::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
        )
    };
    if queried == 0 || mbi.State != MEM_COMMIT {
        return None;
    }
    if (mbi.Protect & (PAGE_NOACCESS | PAGE_GUARD)) != 0 {
        return None;
    }
    let region_end = (mbi.BaseAddress as usize).saturating_add(mbi.RegionSize);
    if addr.saturating_add(min_bytes) > region_end {
        return None;
    }
    Some(mbi.Protect)
}

fn is_executable_protect(protect: u32) -> bool {
    (protect
        & (PAGE_EXECUTE
            | PAGE_EXECUTE_READ
            | PAGE_EXECUTE_READWRITE
            | PAGE_EXECUTE_WRITECOPY))
        != 0
}

fn is_readable_protect(protect: u32) -> bool {
    is_executable_protect(protect)
        || (protect & (PAGE_READONLY | PAGE_READWRITE | PAGE_WRITECOPY)) != 0
}

/// Locates `game_scarlett_master.exe` mapped in the current VODKA process (either via module
/// list or directly at `0x140000000`) and verifies PE headers + all 17 code/data RVAs.
pub fn locate_and_verify_scarlett_image() -> Result<VerifiedPeSummary, PeVerifyError> {
    let wide_name: [u16; 25] = [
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
    let module_handle = unsafe { GetModuleHandleW(wide_name.as_ptr()) };
    let candidate_base = if !module_handle.is_null() {
        module_handle as usize
    } else {
        GAME_IMAGE_BASE
    };

    verify_mapped_game_at_base(candidate_base)
}

pub fn verify_mapped_game_at_base(image_base: usize) -> Result<VerifiedPeSummary, PeVerifyError> {
    let Some(hdr_prot) = query_page_protection(image_base, 0x1000) else {
        return Err(PeVerifyError::UnmappedBaseAddress(image_base));
    };
    if !is_readable_protect(hdr_prot) {
        return Err(PeVerifyError::UnmappedBaseAddress(image_base));
    }

    let header_slice =
        unsafe { core::slice::from_raw_parts(image_base as *const u8, 0x1000) };
    let summary = validate_pe64_header_slice(header_slice, image_base, MIN_GAME_IMAGE_SIZE)?;

    for &(name, rva) in VERIFIED_CODE_RVAS {
        let va = resolve_va(image_base, rva);
        let Some(prot) = query_page_protection(va, 16) else {
            return Err(PeVerifyError::CodeRvaNotExecutable { name, va });
        };
        if !is_executable_protect(prot) {
            return Err(PeVerifyError::CodeRvaNotExecutable { name, va });
        }
        let prologue = unsafe { core::slice::from_raw_parts(va as *const u8, 8) };
        if !validate_x64_function_prologue(prologue) {
            return Err(PeVerifyError::CodePrologueRejected {
                name,
                bytes: [prologue[0], prologue[1], prologue[2], prologue[3]],
            });
        }
    }

    for &(name, rva) in VERIFIED_DATA_RVAS {
        let va = resolve_va(image_base, rva);
        let Some(prot) = query_page_protection(va, 8) else {
            return Err(PeVerifyError::DataRvaNotReadable { name, va });
        };
        if !is_readable_protect(prot) {
            return Err(PeVerifyError::DataRvaNotReadable { name, va });
        }
    }

    Ok(summary)
}
