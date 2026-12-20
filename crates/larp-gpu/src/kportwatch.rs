//! KPort: one line a minute on what a long session wears down.
//!
//! On an RX 7600 with a Ryzen 5 5500X3D, a session fell from 28 to 20 frames a
//! second over 1 h 40 with the scene no heavier (19/12/2026). The five-second
//! lines show the frame rate but not why it fell. This line puts, for the
//! minute past: the frame rate and its parts, the hitches, the processor time
//! of each kind of thread (by the name it was given, else the module it
//! started in), the process's memory and page faults, and the PC's free
//! memory, so that a session's log says which of them moved with the fall.
//!
//! Costs one thread snapshot a minute (a few hundred threads, a millisecond).

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Hitches since the last line, and their summed length in microseconds.
static HITCHES: AtomicU64 = AtomicU64::new(0);
static HITCH_US: AtomicU64 = AtomicU64::new(0);

/// A hitch the frame loop logged (an interval past the threshold).
pub(crate) fn hitch(dt_us: u32) {
    HITCHES.fetch_add(1, Ordering::Relaxed);
    HITCH_US.fetch_add(u64::from(dt_us), Ordering::Relaxed);
}

const EVERY: Duration = Duration::from_secs(60);

/// Names who asked for a block, by its allocation base (`larp_hle::allocwatch`).
static OWNER: std::sync::OnceLock<fn(usize) -> Option<(String, usize)>> = std::sync::OnceLock::new();

/// Lets the memory map name each block's owner (and the size it asked).
pub fn set_owner_lookup(lookup: fn(usize) -> Option<(String, usize)>) {
    let _ = OWNER.set(lookup);
}

/// Who holds the block at `base`: its range, then the caller that asked
/// ("no record" when no hooked call made it: the kernel's graphics driver
/// maps the card's system-memory allocations itself), and what it asked.
fn owner(base: usize) -> (String, Option<usize>) {
    // The title's memory: XMem keeps it from 4 GiB up to 1 TiB (`xmem::address_range`).
    let range = if (1usize << 32..1usize << 40).contains(&base) { "title range" } else { "host" };
    match OWNER.get().and_then(|f| f(base)) {
        Some((who, asked)) => (format!("{range}, {who}"), Some(asked)),
        None => (format!("{range}, no record"), None),
    }
}

#[derive(Default)]
struct Minute {
    /// Sums of the five-second reports' values, each weighted by its frames.
    reports: u32,
    frames: f64,
    seconds: f64,
    prep_ms: f64,
    gpu_ms: f64,
    draws: f64,
}

struct Watch {
    started: Instant,
    last: Instant,
    minute: Minute,
    /// Each thread's processor time (100 ns units) at the last line.
    threads: HashMap<u32, u64>,
    /// Each thread's kind, found once.
    kinds: HashMap<u32, String>,
    process_100ns: u64,
    faults: u64,
    index: u32,
}

static WATCH: Mutex<Option<Watch>> = Mutex::new(None);

/// A five-second report: the title's `frames` over `seconds`, the
/// preparation and GPU milliseconds a frame, draws a frame.
pub(crate) fn report(frames: f64, seconds: f64, prep_ms: f64, gpu_ms: f64, draws: f64) {
    if !(frames.is_finite() && seconds.is_finite() && frames > 0.0 && seconds > 0.0) {
        return;
    }
    let mut guard = WATCH.lock().unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    let watch = guard.get_or_insert_with(|| {
        let (threads, _) = sys::threads(&mut HashMap::new(), false);
        Watch {
            started: now,
            last: now,
            minute: Minute::default(),
            threads,
            kinds: HashMap::new(),
            process_100ns: sys::process_time(),
            faults: sys::memory().page_faults,
            index: 0,
        }
    });
    let m = &mut watch.minute;
    m.reports += 1;
    m.frames += frames;
    m.seconds += seconds;
    m.prep_ms += prep_ms * frames;
    m.gpu_ms += gpu_ms * frames;
    m.draws += draws * frames;
    if now.duration_since(watch.last) < EVERY {
        return;
    }
    line(watch, now);
}

fn line(w: &mut Watch, now: Instant) {
    let wall = now.duration_since(w.last).as_secs_f64().max(1.0);
    w.last = now;
    w.index += 1;
    let m = std::mem::take(&mut w.minute);
    let frames = m.frames.max(1.0);
    let hitches = HITCHES.swap(0, Ordering::Relaxed);
    let hitch_ms = HITCH_US.swap(0, Ordering::Relaxed) as f64 / 1e3;

    // Processor: the whole process, then the busiest kinds of thread.
    let process = sys::process_time();
    let cores = process.saturating_sub(w.process_100ns) as f64 / 1e7 / wall;
    w.process_100ns = process;
    let (now_threads, kinds_new) = sys::threads(&mut w.kinds, true);
    let _ = kinds_new;
    let mut by_kind: HashMap<String, (f64, u32)> = HashMap::new();
    for (tid, t) in &now_threads {
        let before = w.threads.get(tid).copied().unwrap_or(*t);
        let used = t.saturating_sub(before) as f64 / 1e7 / wall;
        let kind = w.kinds.get(tid).cloned().unwrap_or_else(|| "?".into());
        let e = by_kind.entry(kind).or_default();
        e.0 += used;
        e.1 += 1;
    }
    w.kinds.retain(|tid, _| now_threads.contains_key(tid));
    w.threads = now_threads;
    let mut kinds: Vec<_> = by_kind.into_iter().filter(|(_, (c, _))| *c >= 0.02).collect();
    kinds.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
    let threads = kinds
        .iter()
        .take(10)
        .map(|(k, (c, n))| format!("{k} x{n} {c:.2}"))
        .collect::<Vec<_>>()
        .join(", ");

    // KPort T5: where the private memory is, off the frame thread (the walk
    // over the address space takes some milliseconds).
    if w.index == 1 || w.index % 5 == 0 {
        let index = w.index;
        let _ = std::thread::Builder::new().name("kport-memmap".into()).spawn(move || sys::memory_map(index));
    }
    let mem = sys::memory();
    let faults = mem.page_faults.saturating_sub(w.faults) as f64 / wall;
    w.faults = mem.page_faults;
    tracing::info!(
        "KPort minute {} ({:.0} min in): {:.1} fps, {:.1} ms preparing, {:.1} ms on the GPU, {:.0} draws a frame; \
         hitches {} ({:.0} ms in all); processor {:.2} cores, by kind of thread (cores): {}; process memory: \
         working set {} MB, private {} MB, page faults {:.0}/s; the PC: {} MB free of {} MB, commit {} of {} MB",
        w.index,
        now.duration_since(w.started).as_secs_f64() / 60.0,
        m.frames / m.seconds.max(1.0),
        m.prep_ms / frames,
        m.gpu_ms / frames,
        m.draws / frames,
        hitches,
        hitch_ms,
        cores,
        threads,
        mem.working_set >> 20,
        mem.private >> 20,
        faults,
        mem.avail_phys >> 20,
        mem.total_phys >> 20,
        mem.commit >> 20,
        mem.commit_limit >> 20,
    );
}

#[derive(Default)]
struct Memory {
    working_set: u64,
    private: u64,
    page_faults: u64,
    avail_phys: u64,
    total_phys: u64,
    commit: u64,
    commit_limit: u64,
}

#[cfg(windows)]
mod sys {
    use super::Memory;
    use std::collections::HashMap;
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HMODULE, INVALID_HANDLE_VALUE, LocalFree};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
    };
    use windows_sys::Win32::System::LibraryLoader::{
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleFileNameW,
        GetModuleHandleExW,
    };
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, GetCurrentProcessId, GetProcessTimes, GetThreadTimes, OpenThread,
        THREAD_QUERY_LIMITED_INFORMATION,
    };

    #[link(name = "ntdll", kind = "raw-dylib")]
    unsafe extern "system" {
        fn NtQueryInformationThread(thread: *mut c_void, class: u32, info: *mut c_void, len: u32, ret: *mut u32) -> i32;
    }
    #[link(name = "kernelbase", kind = "raw-dylib")]
    unsafe extern "system" {
        fn GetThreadDescription(thread: *mut c_void, description: *mut *mut u16) -> i32;
    }

    fn t100(f: FILETIME) -> u64 {
        (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime)
    }

    /// The process's processor time so far, user and kernel, in 100 ns units.
    pub(super) fn process_time() -> u64 {
        let z = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let (mut a, mut b, mut k, mut u) = (z, z, z, z);
        // SAFETY: our own process and four valid out pointers.
        unsafe { GetProcessTimes(GetCurrentProcess(), &mut a, &mut b, &mut k, &mut u) };
        t100(k) + t100(u)
    }

    pub(super) fn memory() -> Memory {
        let mut c: PROCESS_MEMORY_COUNTERS_EX = unsafe { std::mem::zeroed() };
        c.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        // SAFETY: our own process and a sized structure.
        unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut c).cast(), c.cb) };
        let mut s: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        s.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        // SAFETY: a sized structure.
        unsafe { GlobalMemoryStatusEx(&mut s) };
        Memory {
            working_set: c.WorkingSetSize as u64,
            private: c.PrivateUsage as u64,
            page_faults: u64::from(c.PageFaultCount),
            avail_phys: s.ullAvailPhys,
            total_phys: s.ullTotalPhys,
            commit: s.ullTotalPageFile.saturating_sub(s.ullAvailPageFile),
            commit_limit: s.ullTotalPageFile,
        }
    }

    fn utf16z(p: *const u16) -> String {
        // SAFETY: the caller passes a NUL-terminated string.
        unsafe {
            let mut n = 0;
            while *p.add(n) != 0 && n < 256 {
                n += 1;
            }
            String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
        }
    }

    /// A thread's kind: its name without trailing numbers, else "@module" of
    /// where it started.
    fn kind(h: *mut c_void) -> String {
        let mut desc: *mut u16 = std::ptr::null_mut();
        // SAFETY: a thread handle we opened; the string is freed below.
        if unsafe { GetThreadDescription(h, &mut desc) } >= 0 && !desc.is_null() {
            let name = utf16z(desc);
            unsafe { LocalFree(desc.cast()) };
            let name = name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '-' || c == '_' || c == ' ' || c == '#');
            if !name.is_empty() {
                return name.to_string();
            }
        }
        let mut start: usize = 0;
        // SAFETY: class 9 is the thread's Win32 start address, pointer sized.
        let ok = unsafe {
            NtQueryInformationThread(h, 9, (&raw mut start).cast(), size_of::<usize>() as u32, std::ptr::null_mut())
        } >= 0;
        if !ok || start == 0 {
            return "?".into();
        }
        let mut module: HMODULE = std::ptr::null_mut();
        // SAFETY: looks the address up among loaded modules without a reference.
        let found = unsafe {
            GetModuleHandleExW(
                GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                start as *const u16,
                &mut module,
            )
        } != 0;
        if !found {
            return "@(no module)".into();
        }
        let mut buf = [0u16; 260];
        // SAFETY: a module handle and a sized buffer.
        let n = unsafe { GetModuleFileNameW(module, buf.as_mut_ptr(), buf.len() as u32) } as usize;
        let path = String::from_utf16_lossy(&buf[..n.min(buf.len())]);
        format!("@{}", path.rsplit(['\\', '/']).next().unwrap_or(&path))
    }

    /// Committed memory by what holds it, logged as one line: each region's
    /// type (private, a section's view, an image) and protection, and the
    /// biggest allocations with their base, so a log says whether the
    /// title's memory, the card's upload heaps (write-combined) or many
    /// small blocks (the driver's pipelines, our own heap) fill the RAM.
    pub(super) fn memory_map(index: u32) {
        use std::fmt::Write as _;
        use windows_sys::Win32::System::Memory::{
            MEM_COMMIT, MEM_IMAGE, MEM_MAPPED, MEM_PRIVATE, MEMORY_BASIC_INFORMATION, PAGE_WRITECOMBINE,
            VirtualQuery,
        };
        let started = std::time::Instant::now();
        let mut at: usize = 0x10000;
        // Committed bytes: [private rw, private write-combined, mapped, image].
        let mut kinds = [0u64; 4];
        // Private committed by allocation: base -> (bytes, write-combined).
        let mut allocs: HashMap<usize, (u64, bool)> = HashMap::new();
        // Of it, in section views, by allocation.
        let mut mapped: HashMap<usize, u64> = HashMap::new();
        // One page every STRIDE of committed memory (and one per smaller
        // region), asked whether it is in the working set: (allocation,
        // address, bytes it stands for).
        const STRIDE: usize = 256 << 10;
        let mut samples: Vec<(usize, usize, u64)> = Vec::new();
        let mut regions = 0u32;
        // Committed in the title's range (4 GiB to 1 TiB) and above it.
        let mut ranges = [0u64; 2];
        loop {
            let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
            // SAFETY: a query of our own address space into a sized structure.
            let got = unsafe { VirtualQuery(at as *const c_void, &mut mbi, size_of::<MEMORY_BASIC_INFORMATION>()) };
            if got == 0 || mbi.RegionSize == 0 {
                break;
            }
            regions += 1;
            if mbi.State == MEM_COMMIT {
                let size = mbi.RegionSize as u64;
                let wc = mbi.Protect & PAGE_WRITECOMBINE != 0;
                ranges[usize::from(!(1usize << 32..1usize << 40).contains(&(mbi.BaseAddress as usize)))] += size;
                match mbi.Type {
                    MEM_PRIVATE if wc => kinds[1] += size,
                    MEM_PRIVATE => kinds[0] += size,
                    MEM_MAPPED => kinds[2] += size,
                    MEM_IMAGE => kinds[3] += size,
                    _ => {}
                }
                if mbi.Type == MEM_PRIVATE || mbi.Type == MEM_MAPPED {
                    let e = allocs.entry(mbi.AllocationBase as usize).or_insert((0, wc));
                    e.0 += size;
                    e.1 |= wc;
                    if mbi.Type == MEM_MAPPED {
                        *mapped.entry(mbi.AllocationBase as usize).or_default() += size;
                    }
                    let start = mbi.BaseAddress as usize;
                    let mut page = start;
                    while page < start + mbi.RegionSize {
                        let weight = STRIDE.min(start + mbi.RegionSize - page) as u64;
                        samples.push((mbi.AllocationBase as usize, page, weight));
                        page += STRIDE;
                    }
                }
            }
            let next = (mbi.BaseAddress as usize).saturating_add(mbi.RegionSize);
            if next <= at {
                break;
            }
            at = next;
        }
        // In RAM by allocation, estimated from the samples (committed pages
        // out of the working set are paged out or never touched: they cost
        // commit charge, not RAM).
        let mut resident: HashMap<usize, u64> = HashMap::new();
        {
            // PSAPI_WORKING_SET_EX_INFORMATION: the address in, bit 0 of
            // the flags out (the page is in the working set).
            #[repr(C)]
            #[derive(Clone, Copy)]
            #[allow(dead_code)]
            struct Ws {
                at: usize,
                flags: usize,
            }
            let mut ws: Vec<Ws> = samples.iter().map(|s| Ws { at: s.1, flags: 0 }).collect();
            for (chunk, info) in samples.chunks(65536).zip(ws.chunks_mut(65536)) {
                // SAFETY: our own process's pseudo handle and a sized array of entries.
                let ok = unsafe {
                    windows_sys::Win32::System::ProcessStatus::K32QueryWorkingSetEx(
                        windows_sys::Win32::System::Threading::GetCurrentProcess(),
                        info.as_mut_ptr().cast(),
                        (info.len() * size_of::<Ws>()) as u32,
                    )
                };
                if ok == 0 {
                    continue;
                }
                for (s, w) in chunk.iter().zip(info.iter()) {
                    if w.flags & 1 != 0 {
                        *resident.entry(s.0).or_default() += s.2;
                    }
                }
            }
        }
        let mb = |b: u64| b >> 20;
        // Allocations by size: under 1 MB, 1-64 MB, 64 MB and up.
        let mut by_size = [(0u32, 0u64); 3];
        for (bytes, _) in allocs.values() {
            let i = if *bytes < 1 << 20 { 0 } else if *bytes < 64 << 20 { 1 } else { 2 };
            by_size[i].0 += 1;
            by_size[i].1 += bytes;
        }
        let mut big: Vec<_> = allocs.iter().filter(|(_, (b, _))| *b >= 64 << 20).collect();
        big.sort_by(|a, b| b.1.0.cmp(&a.1.0));
        let mut list = String::new();
        for (base, (bytes, wc)) in big.iter().take(16) {
            let (who, asked) = super::owner(**base);
            let asked = asked.map(|a| format!(", asked {} MB", a >> 20)).unwrap_or_default();
            let _ = write!(list, "{:#x} {}{} MB [{who}{asked}], ", base, if *wc { "wc " } else { "" }, mb(*bytes));
        }
        // Every block of 1 MB or more, summed by who holds it: (blocks,
        // committed, of it write-combined).
        // In RAM (sampled) and in section views ride along.
        let mut owners: HashMap<String, (u32, u64, u64, u64, u64)> = HashMap::new();
        for (base, (bytes, wc)) in allocs.iter().filter(|(_, (b, _))| *b >= 1 << 20) {
            let e = owners.entry(super::owner(*base).0).or_default();
            e.0 += 1;
            e.1 += bytes;
            if *wc {
                e.2 += bytes;
            }
            e.3 += resident.get(base).copied().unwrap_or(0).min(*bytes);
            e.4 += mapped.get(base).copied().unwrap_or(0);
        }
        let mut owners: Vec<_> = owners.into_iter().collect();
        owners.sort_by(|a, b| b.1.1.cmp(&a.1.1));
        let mut by_owner = String::new();
        for (who, (n, bytes, wc, ram, views)) in owners.iter().take(14) {
            let _ = write!(
                by_owner,
                "[{who}] x{n} {} MB (wc {} MB, in RAM ~{} MB, views {} MB), ",
                mb(*bytes),
                mb(*wc),
                mb(*ram),
                mb(*views)
            );
        }
        let ram_all: u64 = resident.values().sum();
        tracing::info!(
            "KPort memory by owner (minute {index}), blocks of 1 MB and up (committed; in RAM sampled every 256 KB, all \
             of the process ~{} MB): {by_owner}",
            mb(ram_all)
        );
        tracing::info!(
            "KPort memory map (minute {index}): committed in the title's range {} MB, above it (the layer, the driver, the allocator) {} MB; private {} MB, private write-combined {} MB, section \
             views {} MB, images {} MB; by allocation: {} under 1 MB ({} MB), {} of 1-64 MB ({} MB), {} of 64 MB \
             or more ({} MB); the biggest: {}{} regions in {} ms",
            mb(ranges[0]),
            mb(ranges[1]),
            mb(kinds[0]),
            mb(kinds[1]),
            mb(kinds[2]),
            mb(kinds[3]),
            by_size[0].0,
            mb(by_size[0].1),
            by_size[1].0,
            mb(by_size[1].1),
            by_size[2].0,
            mb(by_size[2].1),
            list,
            regions,
            started.elapsed().as_millis(),
        );
    }

    /// Every thread of ours with its processor time (100 ns units); finds the
    /// kind of the ones `kinds` lacks when `name` is set.
    pub(super) fn threads(kinds: &mut HashMap<u32, String>, name: bool) -> (HashMap<u32, u64>, usize) {
        let mut out = HashMap::new();
        let mut added = 0;
        // SAFETY: a snapshot of the system's threads, closed below.
        let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
        if snap == INVALID_HANDLE_VALUE || snap.is_null() {
            return (out, 0);
        }
        let me = unsafe { GetCurrentProcessId() };
        let mut e: THREADENTRY32 = unsafe { std::mem::zeroed() };
        e.dwSize = size_of::<THREADENTRY32>() as u32;
        let mut more = unsafe { Thread32First(snap, &mut e) } != 0;
        while more {
            if e.th32OwnerProcessID == me {
                let tid = e.th32ThreadID;
                // SAFETY: a thread of our own process, closed below.
                let h = unsafe { OpenThread(THREAD_QUERY_LIMITED_INFORMATION, 0, tid) };
                if !h.is_null() {
                    let z = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
                    let (mut a, mut b, mut k, mut u) = (z, z, z, z);
                    if unsafe { GetThreadTimes(h, &mut a, &mut b, &mut k, &mut u) } != 0 {
                        out.insert(tid, t100(k) + t100(u));
                    }
                    if name && !kinds.contains_key(&tid) {
                        kinds.insert(tid, kind(h));
                        added += 1;
                    }
                    unsafe { CloseHandle(h) };
                }
            }
            e.dwSize = size_of::<THREADENTRY32>() as u32;
            more = unsafe { Thread32Next(snap, &mut e) } != 0;
        }
        unsafe { CloseHandle(snap) };
        (out, added)
    }
}

#[cfg(not(windows))]
mod sys {
    use super::Memory;
    use std::collections::HashMap;
    pub(super) fn process_time() -> u64 {
        0
    }
    pub(super) fn memory() -> Memory {
        Memory::default()
    }
    pub(super) fn threads(_: &mut HashMap<u32, String>, _: bool) -> (HashMap<u32, u64>, usize) {
        (HashMap::new(), 0)
    }
    pub(super) fn memory_map(_: u32) {}
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_snapshot_names_this_thread_and_counts_its_time() {
        let mut kinds = HashMap::new();
        let (threads, added) = sys::threads(&mut kinds, true);
        assert!(!threads.is_empty());
        assert_eq!(added, kinds.len());
        assert!(kinds.values().all(|k| !k.is_empty()));
        let m = sys::memory();
        assert!(m.total_phys > 0 && m.working_set > 0 && m.commit_limit >= m.commit);
        assert!(sys::process_time() > 0);
    }

    #[test]
    fn the_memory_map_walks_the_whole_address_space() {
        // A 96 MB private block shows among the biggest; the walk ends.
        let block = vec![1u8; 96 << 20];
        sys::memory_map(0);
        assert_eq!(block[block.len() - 1], 1);
    }

    #[test]
    fn a_line_after_a_minute_of_reports() {
        let now = Instant::now();
        let mut w = Watch {
            started: now - Duration::from_secs(120),
            last: now - Duration::from_secs(61),
            minute: Minute::default(),
            threads: HashMap::new(),
            kinds: HashMap::new(),
            process_100ns: 0,
            faults: 0,
            index: 0,
        };
        w.minute = Minute { reports: 12, frames: 1800.0, seconds: 60.0, prep_ms: 1800.0 * 6.0, gpu_ms: 1800.0 * 3.0, draws: 1800.0 * 5000.0 };
        hitch(80_000);
        line(&mut w, now);
        assert_eq!(w.index, 1);
        assert_eq!(w.minute.reports, 0);
        assert_eq!(HITCHES.load(Ordering::Relaxed), 0);
        assert!(!w.threads.is_empty());
    }
}
