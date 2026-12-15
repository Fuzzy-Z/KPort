//! KPort: reads the source bytes of submitted file requests ahead of the
//! workers, into Windows' file cache, and throws them away.
//!
//! The workers stay as they are (two on a 6C/12T CPU), so the order in
//! which reads finish and status entries are written, which is all the
//! title sees, is unchanged. Only their reads get faster: on a SATA SSD a
//! read at queue depth 1 takes about 0.8 ms, and with thousands of small
//! requests queued while driving through the city the title waited 1-2 s
//! for textures and models. A few more reads in flight let the disk work
//! at the depth it is fast at, and the workers then read from memory.
//!
//! Requests are taken highest priority class first, then in submission
//! order, like the workers take them. At most `MAX_ITEMS` requests and
//! `MAX_BYTES` wait; past that, new ones are not read ahead (the worker
//! reads them as before). `LARP_DSTORAGE_PREFETCH` sets the number of
//! threads (4 by default, 0 turns it off).

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

use super::{File, Instance, add_ref_instance, read_exact_at, release};

/// Requests waiting to be read ahead.
const MAX_ITEMS: usize = 8192;
/// Their bytes.
const MAX_BYTES: u64 = 384 << 20;
/// Larger reads are left to the workers.
const MAX_ONE: u32 = 8 << 20;

struct Item {
    file: *mut Instance<File>,
    offset: u64,
    size: u32,
}

// SAFETY: the item holds a reference on its file object, which counts its
// references atomically.
unsafe impl Send for Item {}

struct Queues {
    by_class: [VecDeque<Item>; 4],
    len: usize,
    bytes: u64,
}

struct Prefetch {
    queues: Mutex<Queues>,
    work: Condvar,
}

static READ: AtomicU64 = AtomicU64::new(0);
static READ_BYTES: AtomicU64 = AtomicU64::new(0);
static DROPPED: AtomicU64 = AtomicU64::new(0);
static FAILED: AtomicU64 = AtomicU64::new(0);

fn threads() -> usize {
    std::env::var("LARP_DSTORAGE_PREFETCH")
        .ok()
        .and_then(|s| s.trim().parse::<usize>().ok())
        .map_or(4, |n| n.min(16))
}

fn get() -> Option<&'static Prefetch> {
    static PREFETCH: OnceLock<Option<Prefetch>> = OnceLock::new();
    PREFETCH
        .get_or_init(|| {
            let n = threads();
            if n == 0 {
                tracing::info!("dstorage prefetch: off (LARP_DSTORAGE_PREFETCH=0)");
                return None;
            }
            tracing::info!(
                threads = n,
                "dstorage prefetch: reading queued requests ahead into the file cache (LARP_DSTORAGE_PREFETCH sets the threads, 0 turns it off)"
            );
            Some(Prefetch {
                queues: Mutex::new(Queues {
                    by_class: Default::default(),
                    len: 0,
                    bytes: 0,
                }),
                work: Condvar::new(),
            })
        })
        .as_ref()
}

fn start(prefetch: &'static Prefetch) {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        for i in 0..threads() {
            let _ = std::thread::Builder::new()
                .name(format!("larp-dstorage-prefetch-{i}"))
                .stack_size(256 << 10)
                .spawn(move || run(prefetch, i == 0));
        }
    });
}

/// A file request was submitted in priority class `class`: read its
/// source range ahead, if there is room.
pub(super) fn ahead(class: usize, file: *mut Instance<File>, offset: u64, size: u32) {
    if size == 0 || size > MAX_ONE || file.is_null() {
        return;
    }
    let Some(prefetch) = get() else {
        return;
    };
    start(prefetch);
    let mut queues = prefetch.queues.lock().unwrap_or_else(|e| e.into_inner());
    if queues.len >= MAX_ITEMS || queues.bytes + u64::from(size) > MAX_BYTES {
        DROPPED.fetch_add(1, Relaxed);
        return;
    }
    add_ref_instance(file);
    queues.by_class[class.min(3)].push_back(Item { file, offset, size });
    queues.len += 1;
    queues.bytes += u64::from(size);
    drop(queues);
    prefetch.work.notify_one();
}

fn run(prefetch: &'static Prefetch, reporter: bool) {
    #[cfg(windows)]
    // SAFETY: pseudo-handle of the current thread. Below normal for the CPU
    // only: the thread mostly waits on the disk, and its I/O priority stays
    // normal (no background mode, which would starve it).
    unsafe {
        windows_sys::Win32::System::Threading::SetThreadPriority(
            windows_sys::Win32::System::Threading::GetCurrentThread(),
            windows_sys::Win32::System::Threading::THREAD_PRIORITY_BELOW_NORMAL,
        );
    }
    let mut buf: Vec<u8> = Vec::new();
    let mut last_report = Instant::now();
    loop {
        let item = {
            let mut queues = prefetch.queues.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if let Some(item) = (0..4).rev().find_map(|c| queues.by_class[c].pop_front()) {
                    queues.len -= 1;
                    queues.bytes -= u64::from(item.size);
                    break item;
                }
                queues = prefetch.work.wait(queues).unwrap_or_else(|e| e.into_inner());
            }
        };
        let size = item.size as usize;
        // SAFETY: the item holds a reference on the file object.
        let state = &unsafe { &*item.file }.state;
        let in_file = state
            .length
            .is_some_and(|len| item.offset.checked_add(u64::from(item.size)).is_some_and(|end| end <= len));
        if in_file {
            if buf.len() < size {
                buf.resize(size, 0);
            }
            let owned = state.reader();
            let file = owned.as_ref().unwrap_or(&state.file);
            match read_exact_at(file, &mut buf[..size], item.offset) {
                Ok(()) => {
                    READ.fetch_add(1, Relaxed);
                    READ_BYTES.fetch_add(u64::from(item.size), Relaxed);
                }
                Err(_) => {
                    FAILED.fetch_add(1, Relaxed);
                }
            }
            if let Some(reader) = owned {
                state.readers.lock().unwrap_or_else(|e| e.into_inner()).push(reader);
            }
        }
        release(item.file);
        if reporter && last_report.elapsed() >= Duration::from_secs(10) {
            last_report = Instant::now();
            let waiting = prefetch.queues.lock().map(|q| q.len).unwrap_or(0);
            tracing::info!(
                read = READ.swap(0, Relaxed),
                read_mb = READ_BYTES.swap(0, Relaxed) >> 20,
                not_read_queue_full = DROPPED.swap(0, Relaxed),
                failed = FAILED.swap(0, Relaxed),
                waiting,
                "dstorage prefetch, last 10 s"
            );
        }
    }
}
