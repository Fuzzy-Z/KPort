//! The card's memory as one budget for the whole layer: what the system
//! allows, what the layer aims to stay under, and what each pool may be
//! asked to give up for it.
//!
//! The system accounts a budget of the card's own memory to the process and
//! does not refuse what goes past it: it moves the excess to the PC's
//! memory, the card then reads it from there, and frames take seconds until
//! the device is removed (two release runs on a card with a budget of
//! 7.1 GB, as a Series S: 11.8 and 13.6 GB in use at the removal). Nothing
//! of the title's sizes itself by the host's card (its budgets are constants
//! by console), so the bound is the layer's to keep. `crate::hostmem` is
//! the account of what each pool holds; this module is what is done with it.
//!
//! **The figures.** The system's budget and use ([`figures`]) are asked once
//! a frame and held: every reader in a frame goes by the same figures, and
//! a copy made on a title thread costs no call into the system. The launch
//! may name a lower budget (`larp run --card-budget`, [`ask`]): for a
//! card other programs share, and for a run on a large card that is to
//! behave as a small one.
//!
//! **The target** is the budget less a margin ([`Figures::target`]): the
//! system's budget moves by hundreds of MB while a title runs, and what no
//! pool names (the runtime's and the driver's own) grows with it. The layer
//! aims to keep the use at or under the target.
//!
//! **The classes.** A pool is of one class ([`Class`]), which says what is
//! done with it when the use nears the target, in this order:
//! - a cache is dropped (the kept mip textures, `crate::mips` `Store::trim`;
//!   free space of the layer's heaps);
//! - what can be placed in the PC's memory instead is placed there
//!   ([`may_place`], asked when a copy is made);
//! - the title's own demand is left to the title, which bounds it by its
//!   stream budget: that budget stepped down while the world ran had the
//!   title retry refused loads tens of thousands of times a frame and shed
//!   slowly, so nothing here moves it; the player can ask for coarser
//!   streamed textures (the texture detail, [`ask_texture_drop`]), and the
//!   streaming pressure ([`StreamPressure`]) thins far textures first while the
//!   pool refuses or the card is past its target, which the title then
//!   streams by its own level choice;
//! - the rest is required and is never refused.
//!
//! What was given up is counted in every build and said with the account's
//! line ([`line`]).

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use crate::hostmem::Pool;

pub(crate) mod placeline;

/// What may be done with a pool's memory when the use nears the target
/// (module comment), in the order it is done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub(crate) enum Class {
    /// Held to save work, made again from what the title or the layer still
    /// has: dropped first.
    Cache = 0,
    /// On the card for speed, with a variant in the PC's memory.
    Placeable,
    /// What the title streams, bounded by its own stream budget.
    TitleDemand,
    /// What the title's frame cannot do without.
    Required,
}

/// Every class, in [`Class`]'s order, with its name in the line.
pub(crate) const CLASSES: [(Class, &str); 4] = [
    (Class::Cache, "cache"),
    (Class::Placeable, "placeable"),
    (Class::TitleDemand, "the title's streaming"),
    (Class::Required, "required"),
];

/// The class of `pool`'s memory on the card. The streamed textures are two
/// classes in one pool: the kept ones are a cache, counted apart by the
/// caller (`crate::mips::kept_bytes`).
pub(crate) fn class(pool: Pool) -> Class {
    match pool {
        Pool::Streamed | Pool::Geometry => Class::TitleDemand,
        Pool::Copies | Pool::Bind => Class::Placeable,
        Pool::Textures
        | Pool::FedHeap
        | Pool::RayTracing
        | Pool::FrameGen
        | Pool::Sharpen
        | Pool::RayReconstruction
        | Pool::Upload
        | Pool::ReadBack
        | Pool::Diagnostics
        | Pool::AliasPool => Class::Required,
    }
}

/// The budget the launch asked for, in bytes; 0: the system's.
static ASKED: AtomicU64 = AtomicU64::new(0);

/// The launch names a budget of the card's memory (`larp run
/// --card-budget`), in bytes: it takes the place of the system's where it
/// is lower. Call before the title runs.
pub fn ask(budget: Option<u64>) {
    ASKED.store(budget.unwrap_or(0), Relaxed);
    if let Some(b) = budget {
        tracing::info!("card memory: budget {} MB (--card-budget); the lower of it and the system's holds", b >> 20);
    }
}

/// The card's memory as the layer goes by it, in bytes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Figures {
    /// The budget: the system's, or the launch's where that is lower.
    pub(crate) budget: u64,
    /// The system's own budget.
    pub(crate) system: u64,
    /// The card's own memory in use, by the system's count.
    pub(crate) used: u64,
}

impl Figures {
    /// What the layer aims to stay under: the budget less a thirty-second
    /// of it, at least [`MARGIN_LEAST`].
    /// (LarpCity PR #5691.)
    pub(crate) fn target(&self) -> u64 {
        self.budget.saturating_sub((self.budget / 32).max(MARGIN_LEAST))
    }

    /// The free space the streamed textures' heaps are held at while the
    /// use is near the target (`crate::mips` `Store::trim`): what the
    /// textures of the next frames take with no heap made. A sixteenth of
    /// the budget, between [`RESERVE_LEAST`] and [`RESERVE_MOST`].
    pub(crate) fn reserve(&self) -> u64 {
        (self.budget / 16).clamp(RESERVE_LEAST, RESERVE_MOST)
    }

    /// Sherex AMD: the free space `crate::mips` `Store::trim` holds the
    /// streamed textures' heaps at: what the use over the target with the
    /// [`Figures::reserve`] asks, at most the textures of a few frames (a
    /// sixty-fourth of the budget, between [`HEAP_FREE_LEAST`] and
    /// [`HEAP_FREE_MOST`]). Pieces freed in the heaps do not lower the card's
    /// use (the heaps stay made), so asking more only dropped every kept
    /// texture at every frame to read it again from the disc a moment later
    /// (RX 6600 and RX 9070 XT logs: thousands a second, the 1% lows).
    pub(crate) fn heap_free_asked(&self) -> u64 {
        let over = self.used.saturating_add(self.reserve()).saturating_sub(self.target());
        over.min((self.budget / 64).clamp(HEAP_FREE_LEAST, HEAP_FREE_MOST))
    }
}

/// Sherex AMD: the bounds of [`Figures::heap_free_asked`]'s cap.
const HEAP_FREE_LEAST: u64 = 64 << 20;
const HEAP_FREE_MOST: u64 = 256 << 20;

/// The least margin between the budget and the target. (A sixteenth of the
/// budget, at least 256 MB, held a 6 GB card at 4.7-4.8 GB of a budget of
/// 5226 MB that never moved, with streamed textures thinned for want of
/// room.)
/// (LarpCity PR #5691.)
const MARGIN_LEAST: u64 = 160 << 20;
/// The bounds of [`Figures::reserve`].
const RESERVE_LEAST: u64 = 256 << 20;
const RESERVE_MOST: u64 = 1 << 30;

/// How long figures are held when no frame begins (a load).
const HELD: Duration = Duration::from_millis(50);

/// The last look at the system: the frame and the time of it, what it
/// gave, and the bytes of the streamed textures' heaps then.
struct Look {
    frame: u64,
    at: Option<Instant>,
    figures: Option<Figures>,
    heaps: u64,
    placed: u64,
}

static LOOK: Mutex<Look> = Mutex::new(Look { frame: 0, at: None, figures: None, heaps: 0, placed: 0 });

/// The figures of this frame and the streamed textures' heaps' bytes at the
/// look that gave them; the system is asked at the first call of a frame
/// (and after [`HELD`] where none begins). `None`: the system reports none.
fn look() -> (Option<Figures>, u64) {
    let mut l = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    refresh_look(&mut l);
    (l.figures, l.heaps)
}

fn refresh_look(l: &mut Look) {
    let frame = crate::frame::current();
    if l.at.is_some_and(|at| l.frame == frame && at.elapsed() < HELD) {
        return;
    }
    l.figures = fresh_figures();
    l.heaps = crate::texheap::bytes().map_or(0, |[heaps, _]| heaps);
    l.placed = 0;
    (l.frame, l.at) = (frame, Some(Instant::now()));
    add(LOOKS, 1);
    if l.figures.is_some_and(|f| f.used > f.target()) {
        add(LOOKS_OVER, 1);
    }
}

/// Sample after a large allocation without resetting this frame's placement accounting.
pub(crate) fn fresh_figures() -> Option<Figures> {
    let asked = ASKED.load(Relaxed);
    crate::host::host().and_then(|h| h.video_memory()).map(|[system, used, ..]| Figures {
        budget: if asked == 0 { system } else { system.min(asked) },
        system,
        used,
    })
}

/// The card's memory as the layer goes by it this frame; `None`: the
/// system reports no figures.
pub(crate) fn figures() -> Option<Figures> {
    look().0
}

/// The texture detail the player asked for (`larp_game` `settings.rs`
/// `Target::TextureDetail`): how many levels below the title's choice every
/// streamed texture is asked for, 0 to 2. The title's own band choice is
/// replaced whole by one that takes this many bands off its answer
/// (`apps/larp` `hooks.rs` `stream_band`); the title then drops the
/// levels through its own jobs and sets its own views. Textures loaded
/// whole with their resource have no bands and keep every level.
static TEXTURE_DROP: AtomicU64 = AtomicU64::new(0);

/// Whether the title's band choice is the layer's (`stream_band` placed).
static TEXTURE_DROP_PLACED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The player's texture detail: `levels` below the title's choice.
pub fn ask_texture_drop(levels: u32) {
    let levels = levels.min(MOST_TEXTURE_DROP);
    if TEXTURE_DROP.swap(u64::from(levels), Relaxed) != u64::from(levels) {
        tracing::info!("card memory: streamed textures {levels} levels below the title's choice");
    }
}

/// The most levels [`ask_texture_drop`] takes: the bands are four, and the
/// coarsest stays.
const MOST_TEXTURE_DROP: u32 = 2;

/// Sherex AMD: the most levels the automatic drop takes while the card's use is
/// past the budget itself ([`pressure_step`]): the system then moves memory to
/// the PC's and the frames crawl (RX 6600: 5-10 fps), so every streamed texture
/// goes to the coarsest band until there is room again.
const MOST_AUTO_DROP: u32 = 3;

/// The levels below the title's choice; read at every band the title
/// chooses: the player's, or the automatic drop under VRAM pressure where
/// that is more ([`pressure_second`]).
pub fn texture_drop() -> u32 {
    let player = (TEXTURE_DROP.load(Relaxed) as u32).min(MOST_TEXTURE_DROP);
    let auto = (AUTO_DROP.load(Relaxed) as u32).min(MOST_AUTO_DROP);
    player.max(auto)
}

/// Sherex AMD: the levels the layer itself takes off the streamed textures
/// while the card's memory is short ([`pressure_second`]), 0 to
/// [`MOST_AUTO_DROP`].
static AUTO_DROP: AtomicU64 = AtomicU64::new(0);

/// Sherex AMD: seconds over the target before a level is taken off.
const PRESSURE_OVER_SECS: u32 = 5;
/// Sherex AMD: seconds well under the target before a level is given back.
const PRESSURE_UNDER_SECS: u32 = 120;
/// Sherex AMD: seconds after a step before the next one (the title sheds
/// and streams its levels through its own jobs).
const PRESSURE_COOLDOWN_SECS: u32 = 30;
/// Sherex AMD: the least room under the target that counts as well under it.
const PRESSURE_ROOM_LEAST: u64 = 768 << 20;

/// Sherex AMD: the seconds counted by [`pressure_second`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Pressure {
    over: u32,
    under: u32,
    cooldown: u32,
}

static PRESSURE: Mutex<Pressure> = Mutex::new(Pressure { over: 0, under: 0, cooldown: 0 });

/// Sherex AMD: one second of [`pressure_second`]'s count: the new automatic
/// drop where it steps, with the counts updated in place.
///
/// A level comes off when the use stays over the target for
/// [`PRESSURE_OVER_SECS`] (the caches are dropped first and could not hold
/// it); one goes back when the use stays under the target by an eighth of the
/// budget (at least [`PRESSURE_ROOM_LEAST`]) for [`PRESSURE_UNDER_SECS`].
/// After either step nothing moves for [`PRESSURE_COOLDOWN_SECS`].
///
/// Sherex AMD: on a card with room (`large`, a budget of [`SHARE_UNDER`] or
/// more) only the use past the budget itself counts, where the system moves
/// memory to the PC's and the frames stutter, and [`MOST_LARGE_DROP`] levels
/// at most come off: the quality holds whenever the memory does.
fn pressure_step(p: &mut Pressure, f: Figures, auto: u32, player: u32, large: bool) -> Option<u32> {
    let target = f.target();
    let room = (f.budget / 8).max(PRESSURE_ROOM_LEAST);
    let over = if large { f.used > f.budget } else { f.used > target };
    if over {
        p.over += 1;
        p.under = 0;
    } else if f.used.saturating_add(room) < target {
        p.under += 1;
        p.over = 0;
    } else {
        p.over = 0;
        p.under = 0;
    }
    if p.cooldown > 0 {
        p.cooldown -= 1;
        return None;
    }
    // Sherex AMD: steps from the level in effect (the player's where it drops
    // more), so a player already at two levels gets the third at once instead of
    // after levels that change nothing; past the budget itself one more level
    // ([`MOST_AUTO_DROP`]). Back down only to the player's.
    let now = auto.max(player);
    let most = if large {
        MOST_LARGE_DROP
    } else if f.used > f.budget {
        MOST_AUTO_DROP
    } else {
        MOST_TEXTURE_DROP
    };
    let next = if p.over >= PRESSURE_OVER_SECS && now < most {
        now + 1
    } else if p.under >= PRESSURE_UNDER_SECS && auto > player {
        auto - 1
    } else {
        return None;
    };
    *p = Pressure { over: 0, under: 0, cooldown: PRESSURE_COOLDOWN_SECS };
    Some(next)
}

/// Sherex AMD: the most levels the automatic drop takes on a card with room
/// ([`pressure_step`]'s `large`).
const MOST_LARGE_DROP: u32 = 1;

/// Sherex AMD: `LARP_AUTO_TEXTURES=0` turns the automatic drop off.
fn auto_textures_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        !std::env::var("LARP_AUTO_TEXTURES")
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"))
    })
}

/// Sherex AMD: once a second (`crate::hostmem` `second`). On a card whose
/// budget is under [`SHARE_UNDER`] (8 GB cards), takes streamed textures a
/// level coarser while the card's memory stays over the target and gives the
/// level back once there is room again ([`pressure_step`]); on a larger card,
/// one level only, while the use stays past the budget itself. It is the texture
/// detail's own path ([`ask_texture_drop`]): the title streams the levels by
/// its own choice, so the card's memory and the PC's both shrink; nothing is
/// moved to the PC's memory. The player's choice holds where it drops more.
pub(crate) fn pressure_second() {
    // Sherex AMD (VIctory 8 GB): the reservation of the card's memory (`LARP_VRAM_RESERVE_PCT`,
    // nothing unless it is set).
    if let (Some(f), Some(h)) = (figures(), crate::host::host()) {
        h.reserve_video_memory(f.budget);
    }
    let shared_held = shared_rising();
    if !auto_textures_enabled() || !TEXTURE_DROP_PLACED.load(Relaxed) {
        return;
    }
    let Some(f) = figures() else { return };
    let large = !tight_budget();
    let auto = AUTO_DROP.load(Relaxed) as u32;
    let mut p = PRESSURE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let player = (TEXTURE_DROP.load(Relaxed) as u32).min(MOST_TEXTURE_DROP);
    let Some(next) = pressure_step(&mut p, f, auto, player, large) else { return };
    // Sherex AMD (VIctory 8 GB): no level back while the system is moving the game's memory to the
    // PC's (`LARP_SHARED_GUARD`, [`shared_rising`]): the textures given back would push more out.
    if next < auto && shared_held {
        tracing::info!(
            used_mb = f.used >> 20,
            target_mb = f.target() >> 20,
            "card memory: room again, but the PC's memory shared with the card grew lately: the streamed textures \
             stay {} levels below the title's choice (LARP_SHARED_GUARD)",
            texture_drop()
        );
        return;
    }
    AUTO_DROP.store(u64::from(next), Relaxed);
    tracing::info!(
        used_mb = f.used >> 20,
        target_mb = f.target() >> 20,
        budget_mb = f.budget >> 20,
        "card memory: {} streamed textures are now {} levels below the title's choice (automatic on this card, \
         the player's texture detail is {}; LARP_AUTO_TEXTURES=0 turns it off)",
        if next > auto { "short of memory:" } else { "room again:" },
        texture_drop(),
        TEXTURE_DROP.load(Relaxed)
    );
}

/// Sherex AMD (VIctory 8 GB): the seconds [`shared_rising`] looks back over.
const SHARED_WINDOW: usize = 120;
/// What the PC's shared memory in use must grow by over [`SHARED_WINDOW`] for [`shared_rising`].
const SHARED_RISE: u64 = 192 << 20;
/// How long, in seconds, [`shared_rising`] holds after the growth was last seen.
const SHARED_HOLD: u64 = 300;

struct SharedWatch {
    samples: std::collections::VecDeque<u64>,
    tick: u64,
    hold_until: u64,
}

static SHARED_WATCH: Mutex<SharedWatch> =
    Mutex::new(SharedWatch { samples: std::collections::VecDeque::new(), tick: 0, hold_until: 0 });

/// Sherex AMD (VIctory 8 GB): `LARP_SHARED_GUARD=1` (off unless set), once a second: whether this
/// process' use of the PC's memory shared with the card grew by [`SHARED_RISE`] or more over the
/// last [`SHARED_WINDOW`] seconds, or did within the last [`SHARED_HOLD`]: the system moving the
/// game's memory off the card (RX 6600: 1.47 -> 2.59 GB in 20 minutes, the frames waiting 3.5 -> 22
/// ms for the card, and none of it came back). The layer's own upload heaps and the title's
/// write-combined heap lie there too, but they are made at the start and stay.
fn shared_rising() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let on = *ON.get_or_init(|| {
        std::env::var("LARP_SHARED_GUARD").is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on"))
    });
    if !on {
        return false;
    }
    let Some(shared) = crate::host::host().and_then(|h| h.video_memory()).map(|m| m[3]) else { return false };
    let mut w = SHARED_WATCH.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    w.tick += 1;
    w.samples.push_back(shared);
    while w.samples.len() > SHARED_WINDOW {
        w.samples.pop_front();
    }
    let least = w.samples.iter().copied().min().unwrap_or(shared);
    if shared > least.saturating_add(SHARED_RISE) {
        if w.tick >= w.hold_until {
            tracing::info!(
                shared_mb = shared >> 20,
                least_mb = least >> 20,
                "card memory: the PC's memory shared with the card grew {} MB in {} s: the system is moving the \
                 game's memory off the card (LARP_SHARED_GUARD holds the texture level for {} s)",
                (shared - least) >> 20,
                w.samples.len(),
                SHARED_HOLD
            );
        }
        w.hold_until = w.tick + SHARED_HOLD;
    }
    w.tick < w.hold_until
}

/// The levels below the title's choice for a texture the title put in
/// `band` (0 the coarsest, 3 the finest and nearest): the player's texture
/// detail, or the streaming pressure's where that asks for more
/// ([`StreamPressure`]). Called at every band the title chooses; the pressure is
/// stepped by the frame ([`pressure_tick`]), not here: the title chooses
/// bands only when it looks at a texture again, which may be seldom.
/// (LarpCity PR #5691.)
pub fn band_drop(band: u32) -> u32 {
    BAND_CALLS.fetch_add(1, Relaxed);
    texture_drop().max(adaptive_drop(PRESSURE_LEVEL.load(Relaxed) as u32, band))
}

/// Bands chosen since the start, for the pressure's periodic line.
static BAND_CALLS: AtomicU64 = AtomicU64::new(0);

/// The levels the streaming pressure `level` takes off a texture in `band`:
/// the farthest bands first, the nearest last, so what is in front of the
/// camera keeps its detail longest.
///
/// | level | bands 0-1 (far) | band 2 | band 3 (near) |
/// |-------|-----------------|--------|---------------|
/// | 0     | 0               | 0      | 0             |
/// | 1     | 1               | 0      | 0             |
/// | 2     | 1               | 1      | 0             |
/// | 3     | 2               | 1      | 1             |
/// | 4     | 2               | 2      | 2             |
/// (LarpCity PR #5691.)
pub(crate) fn adaptive_drop(level: u32, band: u32) -> u32 {
    let far = band <= 1;
    match level {
        0 => 0,
        1 => u32::from(far),
        2 => u32::from(band <= 2),
        3 => 1 + u32::from(far),
        _ => MOST_TEXTURE_DROP,
    }
}

/// The streaming pressure: how far the streamed textures are thinned below
/// the title's choice, by distance ([`adaptive_drop`]), so the title's
/// streamed pool and the card hold what is near and needed now.
///
/// The title's streaming is sized for a console's memory. On a small card
/// its pool fills, and the title then retries the loads refused at the
/// pool's budget without end: tens of millions of refusals a minute, each
/// under its pager's lock, the CPU spent on them and the refused models
/// (roads, faces) and their lighting left out (#3080). Thinning far textures
/// gives that room back to what is near, which the title then streams by its
/// own jobs; its own priorities and prefetch by motion stay its own.
///
/// Stepped once a frame: up one level after [`RAISE_FRAMES`] frames in a row
/// with refusals at the pool's budget or the card's use past its target;
/// down one after a calm of [`LOWER_FRAMES`] frames (no refusals, the pool
/// under nine tenths of its budget, the card under its target), the calm
/// asked for doubling each time a lowering is undone soon after
/// ([`BOUNCE_FRAMES`]), up to [`MOST_BOUNCES`] doublings. A card with room
/// stays at level 0: nothing changes there.
/// (LarpCity PR #5691.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StreamPressure {
    pub(crate) level: u32,
    /// Frames in a row under pressure, and calm.
    hot: u32,
    calm: u32,
    /// Lowerings undone soon after, which lengthen the calm asked for.
    bounces: u32,
    /// Frames since the last lowering (saturating).
    since_lower: u32,
}

/// One frame's figures for [`StreamPressure::step`].
/// (LarpCity PR #5691.)
#[derive(Debug, Clone, Copy)]
pub(crate) struct Sample {
    /// Hand-outs refused at the pool's budget or for room since the last step.
    pub(crate) refused: u64,
    /// The pool's use in thousandths of its budget.
    pub(crate) pool_milli: u64,
    /// The card's use is past the layer's target.
    pub(crate) card_over: bool,
    /// Sherex AMD (VIctory 8 GB): the card's use at the system's own budget (less
    /// [`PAST_MARGIN`]), where the system starts moving the game's memory to the
    /// PC's and the frames crawl and stay so (RX 6600, 12/12 tests 22 and 23).
    pub(crate) card_past: bool,
    /// Sherex AMD (VIctory 8 GB): the card's use within [`NEAR_ROOM`] of the
    /// system's budget: a level raised for [`Sample::card_past`] holds.
    pub(crate) card_near: bool,
}

pub(crate) const MOST_PRESSURE: u32 = 4;
/// The most the card past its target raises the pressure to (far and middle
/// bands thinned, the nearest whole).
const CARD_OVER_MOST: u32 = 2;
/// Sherex AMD (VIctory 8 GB): frames in a row with the card at the system's
/// budget before the next level past [`CARD_OVER_MOST`] (the title sheds the
/// levels taken only as it looks at its textures again, which takes seconds).
const PAST_RAISE_FRAMES: u32 = 60;
/// Sherex AMD (VIctory 8 GB): [`Sample::card_past`] counts this far under the
/// system's budget, and [`Sample::card_near`] this far.
const PAST_MARGIN: u64 = 32 << 20;
const NEAR_ROOM: u64 = 128 << 20;
const RAISE_FRAMES: u32 = 8;
const LOWER_FRAMES: u32 = 450;
const BOUNCE_FRAMES: u32 = 300;
const MOST_BOUNCES: u32 = 3;

impl Default for StreamPressure {
    fn default() -> Self {
        Self::NEW
    }
}

impl StreamPressure {
    /// At level 0, with no lowering behind it.
    const NEW: StreamPressure = StreamPressure { level: 0, hot: 0, calm: 0, bounces: 0, since_lower: u32::MAX };

    /// Steps by one frame's figures; the new level if it changed.
    pub(crate) fn step(&mut self, s: Sample) -> Option<u32> {
        self.since_lower = self.since_lower.saturating_add(1);
        // The card past its target raises only to CARD_OVER_MOST and holds
        // there: much of its use is no streamed texture's (the runtime's,
        // the title's targets and geometry), and thinning the near ones for
        // it would leave them blurred for good. Refusals raise to the top.
        let card_pressed = s.card_over && self.level < CARD_OVER_MOST;
        // Sherex AMD (VIctory 8 GB): at the system's own budget the far textures
        // go first up to the most, more slowly: thinner textures for a while
        // rather than the game's memory moved to the PC's for good.
        let past_pressed = s.card_past && self.level < MOST_PRESSURE;
        let pressed = s.refused > 0 || card_pressed || past_pressed;
        if pressed {
            self.calm = 0;
            self.hot += 1;
            let need = if s.refused > 0 || card_pressed { RAISE_FRAMES } else { PAST_RAISE_FRAMES };
            if self.hot >= need && self.level < MOST_PRESSURE {
                self.hot = 0;
                if self.since_lower <= BOUNCE_FRAMES {
                    self.bounces = (self.bounces + 1).min(MOST_BOUNCES);
                }
                self.level += 1;
                return Some(self.level);
            }
            return None;
        }
        // Sherex AMD (VIctory 8 GB): the use swinging around the system's budget
        // (past one frame, near the next) keeps counting toward the next level
        // (test 26: 39 s between levels 3 and 4 while the card was past it).
        if !(s.card_near && self.level >= CARD_OVER_MOST && self.level < MOST_PRESSURE) {
            self.hot = 0;
        }
        if s.pool_milli >= 900
            || (s.card_over && self.level <= CARD_OVER_MOST)
            || (s.card_near && self.level > CARD_OVER_MOST)
        {
            // Full but taking what it asks: hold.
            self.calm = 0;
            return None;
        }
        self.calm += 1;
        if self.level > 0 && self.calm >= LOWER_FRAMES << self.bounces {
            self.calm = 0;
            self.level -= 1;
            self.since_lower = 0;
            if self.level == 0 {
                self.bounces = self.bounces.saturating_sub(1);
            }
            return Some(self.level);
        }
        None
    }
}

/// Sherex AMD (VIctory 8 GB): `LARP_PRESSURE_PAST_BUDGET=0` turns off the
/// pressure at the system's own budget ([`Sample::card_past`]).
fn past_budget_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let on = !std::env::var("LARP_PRESSURE_PAST_BUDGET")
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"));
        tracing::info!(
            on,
            "streaming pressure: at the system's own budget far textures are thinned up to level {MOST_PRESSURE} \
             (Sherex VIctory 8 GB; LARP_PRESSURE_PAST_BUDGET=0 turns it off)"
        );
        on
    })
}

/// Sherex AMD (VIctory 8 GB): the card's use at the system's own budget, less
/// [`PAST_MARGIN`] ([`Sample::card_past`]; also `crate::mips` compaction).
pub(crate) fn card_past() -> bool {
    past_budget_enabled() && figures().is_some_and(|f| f.system > 0 && f.used.saturating_add(PAST_MARGIN) > f.system)
}

/// [`StreamPressure::level`], read at every band.
static PRESSURE_LEVEL: AtomicU64 = AtomicU64::new(0);
/// The frame the pressure was last stepped in.
static PRESSURE_FRAME: AtomicU64 = AtomicU64::new(u64::MAX);
/// The pressure and the refusal count at its last step.
static STREAM_PRESSURE: Mutex<(StreamPressure, u64)> = Mutex::new((StreamPressure::NEW, 0));

/// Steps the pressure once for the title's frame `frame`; called as the
/// frame begins (`crate::frame`). A second call for the same frame does
/// nothing.
/// (LarpCity PR #5691: compaction cadence hook.)
pub(crate) fn pressure_tick(frame: u64) {
    let last = PRESSURE_FRAME.load(Relaxed);
    if last == frame || PRESSURE_FRAME.compare_exchange(last, frame, Relaxed, Relaxed).is_err() {
        return;
    }
    let Some((refused_total, used, budget)) = crate::pager::pressure_sample() else { return };
    let Ok(mut g) = STREAM_PRESSURE.try_lock() else { return };
    let (p, seen) = &mut *g;
    let refused = refused_total.saturating_sub(*seen);
    *seen = refused_total;
    let card_over = figures().is_some_and(|f| f.used > f.target());
    let card_past = card_past();
    let card_near = past_budget_enabled() && figures().is_some_and(|f| f.system > 0 && f.used.saturating_add(NEAR_ROOM) > f.system);
    let pool_milli = if budget == 0 { 0 } else { (u128::from(used) * 1000 / u128::from(budget)) as u64 };
    if frame % SUMMARY_FRAMES == 0 {
        summary(p.level, used, budget, refused);
    }
    if let Some(level) = p.step(Sample { refused, pool_milli, card_over, card_past, card_near }) {
        PRESSURE_LEVEL.store(u64::from(level), Relaxed);
        tracing::info!(
            level,
            pool_mb = used >> 20,
            budget_mb = budget >> 20,
            refused,
            card_over,
            card_past,
            card_mb = figures().map_or(0, |f| f.used >> 20),
            system_mb = figures().map_or(0, |f| f.system >> 20),
            "streaming pressure: far streamed textures thinned to level {level} of {MOST_PRESSURE} (0: as the title \
             chooses); the nearest keep their detail longest"
        );
    }
    drop(g);
    // The pool's budget follows a new scene's demand while the card has room
    // (`crate::pager` "The elastic budget"), outside the pressure's lock.
    if let Some(f) = figures() {
        crate::pager::elastic_tick(f.used, texture_heap_room(), f.target());
    }
}

/// Free space in the texture heaps the pool's next textures are placed in,
/// less one heap (the allocator keeps one empty): room under the card's
/// target for the elastic budget (`crate::pager`).
/// (LarpCity PR #5691.)
fn texture_heap_room() -> u64 {
    crate::texheap::bytes().map_or(0, |[heaps, taken]| {
        heaps.saturating_sub(taken).saturating_sub(crate::texheap::block())
    })
}

/// Frames between two [`summary`] lines (about half a minute at 30).
const SUMMARY_FRAMES: u64 = 900;

/// The card's memory in one line, in every build: the use against the
/// budget and target, the streamed textures' heaps and what they hold, the
/// compaction (`crate::mips` `compact`), the pool and the pressure. The
/// figures a run on a small card is judged by.
/// (LarpCity PR #5691.)
fn summary(level: u32, pool: u64, pool_budget: u64, refused: u64) {
    let mb = |b: u64| b >> 20;
    let Some(f) = figures() else { return };
    let (heaps, taken) = crate::texheap::blocks()
        .zip(crate::texheap::bytes())
        .map_or((0, 0), |([_, pooled, all], [_, taken])| (pooled, taken.saturating_sub(all.saturating_sub(pooled))));
    let [moved, moved_bytes, dropped, no_room] = crate::mips::compacted();
    let a = crate::hostmem::now();
    let pools = a
        .largest(crate::hostmem::Place::Card)
        .iter()
        .map(|(pool, bytes)| format!("{pool:?} {}", mb(*bytes)))
        .collect::<Vec<_>>()
        .join(", ");
    let free = mb(a.free[crate::hostmem::Place::Card as usize]);
    tracing::info!(
        pools = %pools,
        free_in_layer_heaps_mb = free,
        card_mb = mb(f.used),
        budget_mb = mb(f.budget),
        target_mb = mb(f.target()),
        heaps_mb = mb(heaps),
        taken_mb = mb(taken),
        kept_mb = mb(crate::mips::kept_bytes()),
        moved,
        moved_mb = mb(moved_bytes),
        dropped,
        no_room,
        pool_mb = mb(pool),
        pool_budget_mb = mb(pool_budget),
        refused,
        level,
        // (Each host pipeline's code lies in the card's memory in no pool:
        // what the driver holds grows with them.)
        pipelines = { let [made, loaded, ..] = crate::pipeline::host_counts(); made + loaded },
        "card memory summary"
    );
    crate::shadow::card_idle_line();
}

/// The streaming pressure's level now, for the menu and the panel.
/// (LarpCity PR #5691.)
pub fn pressure_level() -> u32 {
    PRESSURE_LEVEL.load(Relaxed) as u32
}

/// The title's band choice is the layer's: [`ask_texture_drop`] reaches it.
pub fn texture_drop_placed() {
    TEXTURE_DROP_PLACED.store(true, Relaxed);
}

/// The texture detail's line for the menu: empty when it takes effect.
pub fn texture_drop_status() -> String {
    if TEXTURE_DROP_PLACED.load(Relaxed) {
        String::new()
    } else {
        "not in effect: the title's band choice is not the layer's on this build".to_owned()
    }
}

/// Whether the streamed textures' heaps may grow by `bytes`: the use, with
/// what those heaps grew by since the frame's look, stays at or under the
/// target. With no figures, they may.
pub(crate) fn may_grow(bytes: u64) -> bool {
    let (Some(f), at_look) = look() else { return true };
    let grown = crate::texheap::bytes().map_or(0, |[heaps, _]| heaps.saturating_sub(at_look));
    f.used + grown + bytes <= f.target()
}

/// Whether a copy of title memory of `bytes` may be made in the card's
/// memory instead of the PC's (`crate::shadow`): with it the use stays
/// under four fifths of the budget ([`placement_cap`]). Copies are made as
/// the world loads, before its textures and targets are on the card: the
/// fifth is theirs.
/// With no figures, it may. What was allowed since the frame's look is
/// counted with the use: a load makes many copies between two looks.
pub(crate) fn may_place(bytes: u64) -> bool {
    let mut look = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    refresh_look(&mut look);
    let Some(f) = look.figures else { return true };
    if bytes > placement_room_since(f, look.placed, upscaler_on()) {
        return false;
    }
    look.placed += bytes;
    true
}

fn placement_room_since(f: Figures, placed: u64, upscaler: bool) -> u64 {
    placement_cap(f.budget, upscaler).saturating_sub(f.used.saturating_add(placed))
}

/// What the copies leave on a card under [`SHARE_UNDER`] for Ray
/// Reconstruction or frame generation, past the fifth: their own targets
/// and input copies, and what NGX and Streamline make for themselves, which
/// no pool names. An estimate, not a measurement: at a 1440p render the
/// guides are about 100 MB and frame generation's input copies 30 to 45 MB
/// a frame held, and the runtimes' own share is not reported.
const UPSCALER_ROOM: u64 = 512 << 20;

/// The use the copies placed on the card may bring the card's to: four
/// fifths of the budget, less [`UPSCALER_ROOM`] on a card under
/// [`SHARE_UNDER`] with Ray Reconstruction or frame generation on. A copy
/// past it is placed in the PC's memory, which costs reads over the bus;
/// past the budget the system pages and the device is removed.
fn placement_cap(budget: u64, upscaler: bool) -> u64 {
    let cap = budget / 10 * 8;
    if upscaler && budget < SHARE_UNDER { cap.saturating_sub(UPSCALER_ROOM) } else { cap }
}

/// Whether Ray Reconstruction or frame generation is on, so takes card
/// memory of its own ([`placement_cap`]).
fn upscaler_on() -> bool {
    crate::rr::ready() || crate::dlssfg::generated_each() > 0
}

fn placement_room() -> u64 {
    let mut look = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    refresh_look(&mut look);
    look.figures.map_or(0, |f| placement_room_since(f, look.placed, upscaler_on()))
}

/// Whether the host copies of the title's alias pool share memory as the
/// title's resources share pages (`crate::poolheap`): on a card whose
/// budget is under [`SHARE_UNDER`]. Sharing saves memory and nothing else,
/// so a card with room keeps a host copy of its own for each resource.
/// `LARP_ALIAS_SHARE=1` or `0` says it for the run, whatever the card.
pub(crate) fn share_pool() -> bool {
    static ASKED: std::sync::LazyLock<Option<bool>> =
        std::sync::LazyLock::new(|| match std::env::var("LARP_ALIAS_SHARE").as_deref() {
            Ok("1") => Some(true),
            Ok("0") => Some(false),
            _ => None,
        });
    // By the first figures there are, and then for the run: the budget
    // moves while the title runs, and a pool laid out is not taken apart.
    static BY_BUDGET: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    ASKED.unwrap_or_else(|| match BY_BUDGET.get() {
        Some(&share) => share,
        None => figures().is_some_and(|f| *BY_BUDGET.get_or_init(|| f.budget < SHARE_UNDER)),
    })
}

static AMD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The host device is AMD's under Windows (said once, when it is made).
pub(crate) fn set_amd(on: bool) {
    AMD.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Sherex AMD: whether the host device is AMD's under Windows ([`set_amd`]).
pub(crate) fn amd() -> bool {
    AMD.load(std::sync::atomic::Ordering::Relaxed)
}

/// Sherex AMD (from jaxe AMD / clancy-larp): whether the small buffer-object
/// copies are packed into heaps they share (`crate::copyheaps`): on an AMD
/// card, where a committed buffer of 64 KiB takes 256 KiB. Packing saves
/// memory and nothing else. `LARP_PACK_COPIES=1` or `0` says it for the run.
pub(crate) fn pack_copies() -> bool {
    static ASKED: std::sync::LazyLock<Option<bool>> =
        std::sync::LazyLock::new(|| match std::env::var("LARP_PACK_COPIES").as_deref() {
            Ok("1") => Some(true),
            Ok("0") => Some(false),
            _ => None,
        });
    ASKED.unwrap_or_else(|| AMD.load(std::sync::atomic::Ordering::Relaxed))
}

/// Whether the card's budget is under [`SHARE_UNDER`] (e.g. 8 GB GPUs),
/// independent of `LARP_ALIAS_SHARE`: used to pick smaller streamed-texture
/// pool blocks to curb heap slack and WDDM paging near the VRAM budget.
pub(crate) fn tight_budget() -> bool {
    static TIGHT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    match TIGHT.get() {
        Some(&tight) => tight,
        None => figures().is_some_and(|f| *TIGHT.get_or_init(|| f.budget < SHARE_UNDER)),
    }
}

/// The budget under which the alias pool's host copies share memory
/// ([`share_pool`]): as a Series S, with a host copy each, the layer held
/// 9.4 to 9.7 GB on the card. (The system's budget is under the card's
/// size: a card of 10 GB has about 9.)
const SHARE_UNDER: u64 = 10 << 30;

// What was given up and what went past the target, since the last line.
const LOOKS: usize = 0;
const LOOKS_OVER: usize = 1;
/// Kept textures dropped for the target, and their bytes.
pub(crate) const KEPT_DROPPED: usize = 2;
pub(crate) const KEPT_DROPPED_BYTES: usize = 3;
/// Textures placed in a heap made past the target (no room in the heaps
/// there were), and textures larger than a heap, given one of their own.
pub(crate) const PAST_TARGET: usize = 4;
pub(crate) const OWN_HEAP: usize = 5;
/// Streamed textures placed; those of them placed on 4 KiB, and the bytes
/// that took less than the default alignment would have
/// (`crate::texheap`).
pub(crate) const PLACED: usize = 6;
pub(crate) const PLACED_SMALL: usize = 7;
pub(crate) const PLACED_SMALL_SAVED: usize = 8;
const COUNTS: usize = 9;

static COUNT: [AtomicU64; COUNTS] = [const { AtomicU64::new(0) }; COUNTS];

/// Counts `n` of `what` (one of the constants above).
pub(crate) fn add(what: usize, n: u64) {
    COUNT[what].fetch_add(n, Relaxed);
}

/// The budget's part of the account's line (`crate::hostmem` `line`), with
/// `kept` bytes of kept textures and the account `a`; the counts are since
/// the last call.
pub(crate) fn line(a: &crate::hostmem::Account, kept: u64) -> String {
    let c: [u64; COUNTS] = std::array::from_fn(|i| COUNT[i].swap(0, Relaxed));
    let mb = |b: u64| b >> 20;
    let Some(f) = figures() else {
        return "; the card's budget: the system reports no figures, so nothing is bounded".to_owned();
    };
    let mut by = [0u64; CLASSES.len()];
    for (pool, bytes) in a.largest(crate::hostmem::Place::Card) {
        by[class(pool) as usize] += bytes;
    }
    // The kept textures are the streamed pool's cache; the heaps' free
    // space is nobody's.
    let kept = kept.min(by[Class::TitleDemand as usize]);
    by[Class::TitleDemand as usize] -= kept;
    by[Class::Cache as usize] += kept + a.free[crate::hostmem::Place::Card as usize];
    let named: u64 = by.iter().sum();
    by[Class::Required as usize] += f.used.saturating_sub(named);
    let classes = CLASSES.iter().map(|&(class, name)| format!("{name} {}", mb(by[class as usize]))).collect::<Vec<_>>().join(", ");
    let heaps = crate::texheap::blocks().map_or(String::new(), |[blocks, pooled, all]| {
        let taken = crate::texheap::bytes().map_or(0, |[_, taken]| taken.saturating_sub(all.saturating_sub(pooled)));
        let [moved, moved_bytes, dropped, no_room] = crate::mips::compacted();
        format!(
            "; the streamed textures' heaps: {blocks} blocks ({} MB pooled, {} MB of them taken), {} MB in heaps of one \
             texture; compacted since the start: {moved} textures moved ({} MB), {dropped} kept ones dropped from \
             sparse heaps, {no_room} moves with no room",
            mb(pooled),
            mb(taken),
            mb(all.saturating_sub(pooled)),
            mb(moved_bytes)
        )
    });
    format!(
        "; the card's budget: target {} of a budget of {}{}, the use {} it by {}; by class: {classes} (what no pool names \
         is with the required){heaps}; since the last line: {} of {} looks over the target, {} kept textures dropped for \
         it ({} MB), {} textures placed in a heap made past it, {} given a heap of their own; of {} streamed textures \
         placed {} on 4 KiB, {} MB less than at 64 KiB",
        mb(f.target()),
        mb(f.budget),
        if f.budget < f.system { " (--card-budget)" } else { "" },
        if f.used > f.target() { "over" } else { "under" },
        mb(f.used.abs_diff(f.target())),
        c[LOOKS_OVER],
        c[LOOKS],
        c[KEPT_DROPPED],
        mb(c[KEPT_DROPPED_BYTES]),
        c[PAST_TARGET],
        c[OWN_HEAP],
        c[PLACED],
        c[PLACED_SMALL],
        mb(c[PLACED_SMALL_SAVED]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const GB: u64 = 1 << 30;

    /// An 8 GB card as the system budgets it (~7.5 GB): target ~7.03 GB.
    fn eight(used: u64) -> Figures {
        let budget = 7680 << 20;
        Figures { budget, system: budget, used }
    }

    fn run(p: &mut Pressure, used: u64, auto: u32, player: u32, secs: u32) -> Option<u32> {
        let mut out = None;
        for _ in 0..secs {
            if let Some(n) = pressure_step(p, eight(used), auto, player, false) {
                out = Some(n);
                break;
            }
        }
        out
    }

    #[test]
    fn steps_down_only_after_sustained_pressure() {
        let mut p = Pressure::default();
        // Over the target for 4 s: nothing yet.
        assert_eq!(run(&mut p, 7 * GB + GB / 2, 0, 0, PRESSURE_OVER_SECS - 1), None);
        // A second under the target resets the count.
        assert_eq!(pressure_step(&mut p, eight(6 * GB + GB / 2), 0, 0, false), None);
        assert_eq!(run(&mut p, 7 * GB + GB / 2, 0, 0, PRESSURE_OVER_SECS - 1), None);
        assert_eq!(pressure_step(&mut p, eight(7 * GB + GB / 2), 0, 0, false), Some(1));
        assert_eq!(p.cooldown, PRESSURE_COOLDOWN_SECS);
    }

    #[test]
    fn cooldown_then_second_level_then_cap() {
        let mut p = Pressure::default();
        // Over the target, not past the budget itself: two levels at most.
        let over = 7 * GB + GB / 2;
        assert_eq!(run(&mut p, over, 0, 0, PRESSURE_OVER_SECS), Some(1));
        // Still over: nothing during the cooldown, then the second level.
        assert_eq!(run(&mut p, over, 1, 0, PRESSURE_COOLDOWN_SECS), None);
        assert_eq!(run(&mut p, over, 1, 0, PRESSURE_OVER_SECS), Some(2));
        // Never past the most under the budget.
        assert_eq!(run(&mut p, over, 2, 0, 1000), None);
    }

    #[test]
    fn past_the_budget_a_third_level_from_the_players() {
        let mut p = Pressure::default();
        // The player at two levels, the card past its budget: the third at once.
        assert_eq!(run(&mut p, 8 * GB, 0, 2, PRESSURE_OVER_SECS), Some(3));
        // Never past the coarsest band.
        assert_eq!(run(&mut p, 8 * GB, 3, 2, 1000), None);
        // Room again: back to the player's two levels, and no further.
        assert_eq!(run(&mut p, 5 * GB, 3, 2, PRESSURE_COOLDOWN_SECS + PRESSURE_UNDER_SECS), Some(2));
        assert_eq!(run(&mut p, 5 * GB, 2, 2, 1000), None);
    }

    #[test]
    fn gives_back_only_with_real_room() {
        let mut p = Pressure::default();
        // Just under the target (no room): never steps up.
        assert_eq!(run(&mut p, 6 * GB + 900 * (1 << 20), 1, 0, 1000), None);
        // Well under it for two minutes: one level back.
        assert_eq!(run(&mut p, 5 * GB, 1, 0, PRESSURE_UNDER_SECS - 1), None);
        assert_eq!(pressure_step(&mut p, eight(5 * GB), 1, 0, false), Some(0));
        // At 0 nothing more is given back.
        assert_eq!(run(&mut p, 5 * GB, 0, 0, 1000), None);
    }

    const GIB: u64 = 1 << 30;
    /// A Series S-like budget: what the system gives an 8 GB card.
    const EIGHT_GB_BUDGET: u64 = 71 * GIB / 10;

    #[test]
    fn an_eight_gb_card_keeps_room_for_the_upscaler_and_frame_generation() {
        let plain = placement_cap(EIGHT_GB_BUDGET, false);
        let upscaled = placement_cap(EIGHT_GB_BUDGET, true);
        assert_eq!(plain, EIGHT_GB_BUDGET / 10 * 8, "with neither on, as before");
        assert_eq!(plain - upscaled, UPSCALER_ROOM);
        let f = Figures { budget: EIGHT_GB_BUDGET, system: EIGHT_GB_BUDGET, used: 4 * GIB };
        assert_eq!(placement_room_since(f, 0, true), upscaled - 4 * GIB);
        assert_eq!(placement_room_since(f, 0, false), plain - 4 * GIB);
        // A placement that fits under four fifths but eats the upscaler's room is refused.
        let f = Figures { used: upscaled, ..f };
        assert_eq!(placement_room_since(f, 0, true), 0);
        assert!(placement_room_since(f, 0, false) >= UPSCALER_ROOM);
    }

    #[test]
    fn cards_with_room_place_as_before_with_the_upscaler_on() {
        for budget in [SHARE_UNDER, 15 * GIB, 16 * GIB, 22 * GIB, 24 * GIB] {
            assert_eq!(placement_cap(budget, true), budget / 10 * 8, "budget {} MB", budget >> 20);
            assert_eq!(placement_cap(budget, false), budget / 10 * 8);
        }
    }

    /// A 16 GB card with other programs open (RX 9070 XT log): ~13.2 GB.
    fn sixteen(used: u64) -> Figures {
        let budget = 13509 << 20;
        Figures { budget, system: budget, used }
    }

    #[test]
    fn a_large_card_drops_one_level_only_past_its_budget() {
        let mut p = Pressure::default();
        let step = |p: &mut Pressure, used: u64, auto: u32, secs: u32| {
            (0..secs).find_map(|_| pressure_step(p, sixteen(used), auto, 0, true))
        };
        // Over the target, under the budget: the quality holds.
        assert_eq!(step(&mut p, 13400 << 20, 0, 1000), None);
        // Past the budget for the seconds: one level.
        assert_eq!(step(&mut p, 13600 << 20, 0, PRESSURE_OVER_SECS), Some(1));
        // Never a second one, even far past it.
        assert_eq!(step(&mut p, 15 * GB, 1, 1000), None);
        // Room again: given back.
        assert_eq!(step(&mut p, 9 * GB, 1, PRESSURE_COOLDOWN_SECS + PRESSURE_UNDER_SECS), Some(0));
    }

    #[test]
    fn the_heaps_are_held_at_a_few_frames_of_textures_only() {
        // At or under the target nothing is asked.
        assert_eq!(sixteen(11 * GB).heap_free_asked(), 0);
        // Past the budget: a sixty-fourth of it, not the whole overage
        // (which once dropped every kept texture at every frame).
        let f = sixteen(13516 << 20);
        assert_eq!(f.heap_free_asked(), f.budget / 64);
        assert!(f.heap_free_asked() <= HEAP_FREE_MOST);
        // An 8 GB card: at least the floor.
        let f = eight(8 * GB);
        assert_eq!(f.heap_free_asked(), (f.budget / 64).max(HEAP_FREE_LEAST));
    }

    #[test]
    fn the_target_is_unchanged_by_the_upscaler_room() {
        // (LarpCity PR #5691: the margin is a thirty-second now.)
        let f = Figures { budget: EIGHT_GB_BUDGET, system: EIGHT_GB_BUDGET, used: 0 };
        assert_eq!(f.target(), EIGHT_GB_BUDGET - EIGHT_GB_BUDGET / 32);
    }

    // LarpCity PR #5691: the streaming pressure.
    const PRESSED: Sample = Sample { refused: 1000, pool_milli: 1000, card_over: false, card_past: false, card_near: false };
    const CALM: Sample = Sample { refused: 0, pool_milli: 700, card_over: false, card_past: false, card_near: false };

    fn run_stream(p: &mut StreamPressure, s: Sample, frames: u32) -> Vec<u32> {
        (0..frames).filter_map(|_| p.step(s)).collect()
    }

    #[test]
    fn far_bands_are_thinned_first_and_the_nearest_last() {
        for level in 0..=MOST_PRESSURE {
            for band in 0..3 {
                assert!(adaptive_drop(level, band) >= adaptive_drop(level, band + 1), "level {level} band {band}");
            }
            if level < MOST_PRESSURE {
                for band in 0..=3 {
                    assert!(adaptive_drop(level, band) <= adaptive_drop(level + 1, band));
                }
            }
        }
        assert_eq!((0..=3).map(|b| adaptive_drop(0, b)).collect::<Vec<_>>(), [0, 0, 0, 0]);
        assert_eq!((0..=3).map(|b| adaptive_drop(1, b)).collect::<Vec<_>>(), [1, 1, 0, 0]);
        assert_eq!((0..=3).map(|b| adaptive_drop(MOST_PRESSURE, b)).collect::<Vec<_>>(), [2, 2, 2, 2]);
    }

    #[test]
    fn a_card_with_room_is_never_thinned() {
        let mut p = StreamPressure::default();
        assert!(run_stream(&mut p, CALM, 10_000).is_empty());
        assert!(run_stream(&mut p, Sample { refused: 0, pool_milli: 950, card_over: false, card_past: false, card_near: false }, 10_000).is_empty());
        assert_eq!(p.level, 0);
    }

    #[test]
    fn refusals_raise_fast_and_calm_lowers_slowly() {
        let mut p = StreamPressure::default();
        assert_eq!(run_stream(&mut p, PRESSED, RAISE_FRAMES * MOST_PRESSURE), [1, 2, 3, 4]);
        // Held at the most.
        assert!(run_stream(&mut p, PRESSED, 1000).is_empty());
        // A full pool that takes what it asks for holds the level.
        assert!(run_stream(&mut p, Sample { refused: 0, pool_milli: 990, card_over: false, card_past: false, card_near: false }, 10_000).is_empty());
        assert_eq!(run_stream(&mut p, CALM, LOWER_FRAMES - 1), Vec::<u32>::new());
        assert_eq!(run_stream(&mut p, CALM, 1), [3]);
        // The card past its target presses as refusals do.
        let mut q = StreamPressure::default();
        assert_eq!(run_stream(&mut q, Sample { refused: 0, pool_milli: 500, card_over: true, card_past: false, card_near: false }, RAISE_FRAMES), [1]);
    }

    #[test]
    fn a_small_cards_target_leaves_a_thirty_second_of_its_budget() {
        let f = |budget: u64| Figures { budget, system: budget, used: 0 };
        // A 6 GB laptop's budget: 5226 MB, the target 163 MB under it.
        assert_eq!(f(5226 << 20).target() >> 20, 5226 - 5226 / 32 - 1);
        // A small budget keeps the least margin.
        assert_eq!(f(4096 << 20).target(), (4096 - 160) << 20);
        // A large one a thirty-second.
        assert_eq!(f(16 << 30).target(), (16 << 30) - (512 << 20));
    }

    #[test]
    fn the_card_past_its_target_thins_far_bands_only_and_holds() {
        const OVER: Sample = Sample { refused: 0, pool_milli: 500, card_over: true, card_past: false, card_near: false };
        let mut p = StreamPressure::default();
        // Raised to the card's most and held there, however long.
        assert_eq!(run_stream(&mut p, OVER, 100_000), (1..=CARD_OVER_MOST).collect::<Vec<_>>());
        // Refusals raise past it; the card past its target alone then
        // lowers back to its most, not below.
        let hot = Sample { refused: 5, pool_milli: 1000, card_over: true, card_past: false, card_near: false };
        assert_eq!(run_stream(&mut p, hot, RAISE_FRAMES * 2), [3, 4]);
        let levels = run_stream(&mut p, OVER, 1_000_000);
        assert_eq!(levels.last(), Some(&CARD_OVER_MOST));
        assert!(levels.iter().all(|&l| l >= CARD_OVER_MOST));
    }

    #[test]
    fn the_card_at_the_systems_budget_thins_past_the_cards_most_slowly_and_holds_near_it() {
        // Sherex AMD (VIctory 8 GB).
        const OVER: Sample = Sample { refused: 0, pool_milli: 500, card_over: true, card_past: false, card_near: false };
        const PAST: Sample = Sample { refused: 0, pool_milli: 500, card_over: true, card_past: true, card_near: true };
        const NEAR: Sample = Sample { refused: 0, pool_milli: 500, card_over: true, card_past: false, card_near: true };
        let mut p = StreamPressure::default();
        assert_eq!(run_stream(&mut p, OVER, 1000), [1, 2]);
        // At the system's budget: one level more after PAST_RAISE_FRAMES, not RAISE_FRAMES.
        assert!(run_stream(&mut p, PAST, PAST_RAISE_FRAMES - 1).is_empty());
        assert_eq!(run_stream(&mut p, PAST, 1), [3]);
        assert_eq!(run_stream(&mut p, PAST, PAST_RAISE_FRAMES), [4]);
        assert!(run_stream(&mut p, PAST, 10_000).is_empty());
        // Swinging between past and near still counts toward the next level.
        let mut q = StreamPressure::default();
        assert_eq!(run_stream(&mut q, OVER, 1000), [1, 2]);
        let swing: Vec<u32> = (0..PAST_RAISE_FRAMES * 2).filter_map(|i| q.step(if i % 2 == 0 { PAST } else { NEAR })).collect();
        assert_eq!(swing, [3]);
        // Near the system's budget it holds; under it, back to the card's most.
        assert!(run_stream(&mut p, NEAR, 100_000).is_empty());
        let levels = run_stream(&mut p, OVER, 1_000_000);
        assert_eq!(levels, [3, 2]);
    }

    #[test]
    fn a_lowering_undone_soon_after_asks_for_a_longer_calm() {
        let mut p = StreamPressure::default();
        run_stream(&mut p, PRESSED, RAISE_FRAMES * 2);
        assert_eq!(p.level, 2);
        assert_eq!(run_stream(&mut p, CALM, LOWER_FRAMES), [1]);
        // Pressed again at once: a bounce.
        assert_eq!(run_stream(&mut p, PRESSED, RAISE_FRAMES), [2]);
        assert_eq!(p.bounces, 1);
        assert!(run_stream(&mut p, CALM, LOWER_FRAMES * 2 - 1).is_empty());
        assert_eq!(run_stream(&mut p, CALM, 1), [1]);
        // Bounces are bounded.
        for _ in 0..10 {
            run_stream(&mut p, PRESSED, RAISE_FRAMES);
            run_stream(&mut p, CALM, LOWER_FRAMES << MOST_BOUNCES);
        }
        assert!(p.bounces <= MOST_BOUNCES);
    }
}
