//! KPort: who asked for each big block of the process's memory.
//!
//! A session on a 16 GB PC held 17-18 GB of private memory and paged
//! (19/12/2026); the memory map (`larp_gpu::kportwatch`) showed the blocks
//! but not their owners. This notes every reservation or view of 64 MB or
//! more (1 MB and up since 19/12), with the first two modules on the stack outside the system's own
//! (ntdll, kernelbase, kernel32), so the map can name the title, the layer,
//! the allocator (mimalloc in vodka.exe) or the card's driver.
//!
//! The hooks are on ntdll's four calls under VirtualAlloc(2) and
//! MapViewOfFile(3). They allocate nothing: a fixed table under a spin lock.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

const BIG: usize = 1 << 20;
const KEPT: usize = 8192;
const NAME: usize = 40;

#[derive(Clone, Copy)]
struct Entry {
    base: usize,
    size: usize,
    /// Return addresses on the stack, raw: resolved to modules only when the
    /// map asks (a module lookup in the hook took the loader lock under
    /// allocations and the process died at start, 19/12).
    frames: [usize; FRAMES],
    view: bool,
}

const FRAMES: usize = 12;
const EMPTY: Entry = Entry { base: 0, size: 0, frames: [0; FRAMES], view: false };

struct Table {
    lock: AtomicBool,
    next: std::cell::UnsafeCell<usize>,
    entries: std::cell::UnsafeCell<[Entry; KEPT]>,
}

// SAFETY: every access goes through `with`, under the spin lock.
unsafe impl Sync for Table {}

static TABLE: Table = Table {
    lock: AtomicBool::new(false),
    next: std::cell::UnsafeCell::new(0),
    entries: std::cell::UnsafeCell::new([EMPTY; KEPT]),
};

fn with<R>(f: impl FnOnce(&mut usize, &mut [Entry; KEPT]) -> R) -> R {
    while TABLE.lock.compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
        std::hint::spin_loop();
    }
    // SAFETY: the lock is held.
    let r = unsafe { f(&mut *TABLE.next.get(), &mut *TABLE.entries.get()) };
    TABLE.lock.store(false, Ordering::Release);
    r
}

#[cfg(windows)]
mod sys {
    use super::*;
    use windows_sys::Win32::System::Diagnostics::Debug::RtlCaptureStackBackTrace;
    use windows_sys::Win32::System::LibraryLoader::{
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleFileNameW,
        GetModuleHandleExW, GetModuleHandleW, GetProcAddress,
    };

    type Alloc = unsafe extern "system" fn(*mut c_void, *mut *mut c_void, usize, *mut usize, u32, u32) -> i32;
    type AllocEx = unsafe extern "system" fn(*mut c_void, *mut *mut c_void, *mut usize, u32, u32, *mut c_void, u32) -> i32;
    type Map = unsafe extern "system" fn(
        *mut c_void, *mut c_void, *mut *mut c_void, usize, usize, *mut i64, *mut usize, u32, u32, u32,
    ) -> i32;
    type MapEx = unsafe extern "system" fn(
        *mut c_void, *mut c_void, *mut *mut c_void, *mut i64, *mut usize, u32, u32, *mut c_void, u32,
    ) -> i32;

    static ALLOC: AtomicUsize = AtomicUsize::new(0);
    static ALLOC_EX: AtomicUsize = AtomicUsize::new(0);
    static MAP: AtomicUsize = AtomicUsize::new(0);
    static MAP_EX: AtomicUsize = AtomicUsize::new(0);
    /// The system modules' ranges, skipped on the stack.
    static SYSTEM: [AtomicUsize; 6] = [const { AtomicUsize::new(0) }; 6];

    /// Threads inside `note`, by id. Not a thread_local: the loader reserves
    /// heap for a new thread's TLS block before that block exists, the hook
    /// sees it (1 MB and up), and a TLS read there faulted at start (19/12).
    static INSIDE: [std::sync::atomic::AtomicU32; 64] = [const { std::sync::atomic::AtomicU32::new(0) }; 64];

    /// Claims a slot for this thread; None when it is already inside (a
    /// nested call) or every slot is taken (the block goes unnoted).
    fn enter() -> Option<usize> {
        // SAFETY: reads the TEB, no TLS.
        let me = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
        if INSIDE.iter().any(|s| s.load(Ordering::Acquire) == me) {
            return None;
        }
        INSIDE
            .iter()
            .position(|s| s.compare_exchange(0, me, Ordering::AcqRel, Ordering::Relaxed).is_ok())
    }

    fn ours(process: *mut c_void) -> bool {
        // The current process's pseudo handle.
        process as isize == -1
    }

    fn module_of(at: usize) -> usize {
        let mut m = std::ptr::null_mut();
        // SAFETY: an address lookup that takes no reference.
        let ok = unsafe {
            GetModuleHandleExW(
                GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                at as *const u16,
                &mut m,
            )
        };
        if ok == 0 { 0 } else { m as usize }
    }

    fn system(module: usize) -> bool {
        SYSTEM.iter().any(|s| {
            let s = s.load(Ordering::Relaxed);
            s != 0 && s == module
        })
    }

    fn name(module: usize, out: &mut [u16; NAME]) {
        if module == 0 {
            out[..3].copy_from_slice(&[b'?' as u16, b'?' as u16, b'?' as u16]);
            return;
        }
        let mut path = [0u16; 260];
        // SAFETY: a module handle and a sized buffer on the stack.
        let n = unsafe { GetModuleFileNameW(module as _, path.as_mut_ptr(), path.len() as u32) } as usize;
        let path = &path[..n.min(260)];
        let start = path.iter().rposition(|&c| c == b'\\' as u16 || c == b'/' as u16).map_or(0, |i| i + 1);
        let file = &path[start..];
        let n = file.len().min(NAME);
        out[..n].copy_from_slice(&file[..n]);
    }

    /// Notes a reservation or a view: the stack's raw return addresses only
    /// (no lock, no lookup, nothing allocated).
    fn note(base: usize, size: usize, view: bool) {
        if size < BIG || base == 0 {
            return;
        }
        let Some(slot) = enter() else {
            return;
        };
        let mut frames = [std::ptr::null_mut::<c_void>(); FRAMES];
        // SAFETY: a stack walk into a sized array.
        let n = unsafe { RtlCaptureStackBackTrace(2, FRAMES as u32, frames.as_mut_ptr(), std::ptr::null_mut()) };
        let mut entry = Entry { base, size, view, ..EMPTY };
        for (to, from) in entry.frames.iter_mut().zip(&frames[..usize::from(n).min(FRAMES)]) {
            *to = *from as usize;
        }
        with(|next, entries| {
            entries[*next % KEPT] = entry;
            *next += 1;
        });
        INSIDE[slot].store(0, Ordering::Release);
    }

    /// The first two modules on `frames` outside the system's, as text:
    /// "module+offset < module". Runs on the map's thread, never in a hook.
    pub(super) fn who(frames: &[usize; FRAMES]) -> String {
        let mut out = String::new();
        let mut last = 0usize;
        let mut found = 0;
        for &at in frames.iter().filter(|&&a| a != 0) {
            let m = module_of(at);
            if m == 0 || system(m) || m == last {
                continue;
            }
            let mut buf = [0u16; NAME];
            name(m, &mut buf);
            let n = buf.iter().position(|&c| c == 0).unwrap_or(NAME);
            let text = String::from_utf16_lossy(&buf[..n]);
            if found == 0 {
                out = format!("{text}+{:#x}", at - m);
            } else {
                out.push_str(" < ");
                out.push_str(&text);
            }
            last = m;
            found += 1;
            if found == 2 {
                break;
            }
        }
        if out.is_empty() { "system only".into() } else { out }
    }

    unsafe extern "system" fn alloc(p: *mut c_void, base: *mut *mut c_void, z: usize, size: *mut usize, kind: u32, prot: u32) -> i32 {
        // SAFETY: the original, as installed.
        let f: Alloc = unsafe { std::mem::transmute(ALLOC.load(Ordering::Relaxed)) };
        let r = unsafe { f(p, base, z, size, kind, prot) };
        if r >= 0 && ours(p) && kind & 0x2000 != 0 && !base.is_null() && !size.is_null() {
            note(unsafe { *base } as usize, unsafe { *size }, false);
        }
        r
    }

    unsafe extern "system" fn alloc_ex(
        p: *mut c_void, base: *mut *mut c_void, size: *mut usize, kind: u32, prot: u32, ext: *mut c_void, n: u32,
    ) -> i32 {
        let f: AllocEx = unsafe { std::mem::transmute(ALLOC_EX.load(Ordering::Relaxed)) };
        let r = unsafe { f(p, base, size, kind, prot, ext, n) };
        if r >= 0 && ours(p) && kind & 0x2000 != 0 && !base.is_null() && !size.is_null() {
            note(unsafe { *base } as usize, unsafe { *size }, false);
        }
        r
    }

    unsafe extern "system" fn map(
        s: *mut c_void, p: *mut c_void, base: *mut *mut c_void, z: usize, commit: usize, off: *mut i64, size: *mut usize,
        inherit: u32, kind: u32, prot: u32,
    ) -> i32 {
        let f: Map = unsafe { std::mem::transmute(MAP.load(Ordering::Relaxed)) };
        let r = unsafe { f(s, p, base, z, commit, off, size, inherit, kind, prot) };
        if r >= 0 && ours(p) && !base.is_null() && !size.is_null() {
            note(unsafe { *base } as usize, unsafe { *size }, true);
        }
        r
    }

    unsafe extern "system" fn map_ex(
        s: *mut c_void, p: *mut c_void, base: *mut *mut c_void, off: *mut i64, size: *mut usize, kind: u32, prot: u32,
        ext: *mut c_void, n: u32,
    ) -> i32 {
        let f: MapEx = unsafe { std::mem::transmute(MAP_EX.load(Ordering::Relaxed)) };
        let r = unsafe { f(s, p, base, off, size, kind, prot, ext, n) };
        if r >= 0 && ours(p) && !base.is_null() && !size.is_null() {
            note(unsafe { *base } as usize, unsafe { *size }, true);
        }
        r
    }

    /// Hooks one ntdll system-call stub (`mov r10, rcx; mov eax, n`).
    fn hook(ntdll: *mut c_void, export: &std::ffi::CStr, with: usize, original: &AtomicUsize) -> Result<(), String> {
        // SAFETY: a lookup in a loaded module.
        let Some(at) = (unsafe { GetProcAddress(ntdll as _, export.as_ptr().cast()) }) else {
            return Err(format!("{export:?} not found"));
        };
        let at = at as usize;
        // SAFETY: the stub's first eight bytes, in mapped code.
        let head = unsafe { std::slice::from_raw_parts(at as *const u8, 8) }.to_vec();
        if head[..4] != [0x4C, 0x8B, 0xD1, 0xB8] || head[6..] != [0, 0] {
            return Err(format!("{export:?} begins {head:02x?}"));
        }
        // SAFETY: whole instructions (mov r10, rcx; mov eax, imm32), no branch, no RIP-relative operand.
        unsafe { larp_loader::detour(at, &head, &[], with, original) }.map_err(|e| format!("{export:?}: {e}"))
    }

    pub(super) fn install() {
        // SAFETY: lookups of loaded system modules.
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let ntdll = unsafe { GetModuleHandleW(wide("ntdll.dll").as_ptr()) };
        for (i, m) in ["ntdll.dll", "kernelbase.dll", "kernel32.dll"].into_iter().enumerate() {
            SYSTEM[i].store(unsafe { GetModuleHandleW(wide(m).as_ptr()) } as usize, Ordering::Relaxed);
        }
        if ntdll.is_null() {
            return;
        }
        let results = [
            hook(ntdll, c"NtAllocateVirtualMemory", alloc as Alloc as usize, &ALLOC),
            hook(ntdll, c"NtAllocateVirtualMemoryEx", alloc_ex as AllocEx as usize, &ALLOC_EX),
            hook(ntdll, c"NtMapViewOfSection", map as Map as usize, &MAP),
            hook(ntdll, c"NtMapViewOfSectionEx", map_ex as MapEx as usize, &MAP_EX),
        ];
        let failed: Vec<_> = results.iter().filter_map(|r| r.as_ref().err()).collect();
        tracing::info!(hooked = results.len() - failed.len(), ?failed, "KPort: memory blocks noted with who asked (1 MB and up)");
        larp_gpu::kportwatch::set_owner_lookup(owner);
    }
}

/// The owner of the block at allocation base `base`, as the map names it:
/// "module+offset < module", "(view)" for a section's view.
fn owner(base: usize) -> Option<(String, usize)> {
    let e = with(|_, entries| entries.iter().rev().find(|e| e.base == base).copied())?;
    #[cfg(windows)]
    let mut s = sys::who(&e.frames);
    #[cfg(not(windows))]
    let mut s = String::new();
    if e.view {
        s.push_str(" (view)");
    }
    Some((s, e.size))
}

static INSTALLED: AtomicBool = AtomicBool::new(false);

/// Places the hooks once (before the title and the card's driver load).
pub fn install() {
    if INSTALLED.swap(true, Ordering::Relaxed) {
        return;
    }
    if std::env::var("LARP_KPORT_ALLOCWATCH").is_ok_and(|v| v.trim() == "0") {
        return;
    }
    #[cfg(windows)]
    sys::install();
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_big_reservation_is_noted_with_this_module() {
        install();
        let size = 96 << 20;
        // SAFETY: a plain reservation, released below.
        let p = unsafe {
            windows_sys::Win32::System::Memory::VirtualAlloc(
                std::ptr::null(),
                size,
                windows_sys::Win32::System::Memory::MEM_RESERVE,
                windows_sys::Win32::System::Memory::PAGE_READWRITE,
            )
        };
        assert!(!p.is_null());
        let who = owner(p as usize);
        unsafe { windows_sys::Win32::System::Memory::VirtualFree(p, 0, windows_sys::Win32::System::Memory::MEM_RELEASE) };
        let (who, asked) = who.expect("noted");
        assert_eq!(asked, size);
        assert!(!who.starts_with("ntdll") && !who.starts_with("KERNEL"), "{who}");
    }
}
