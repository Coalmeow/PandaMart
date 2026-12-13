//! The mod's map blips, all of them (merge of 2026-12-11): the mod's homes
//! once owned (shopentry.rs: the title's safehouse sprite), the businesses
//! once owned (business.rs), the empire's operations once owned and its six
//! buyers while a load is carried (shopempire.rs). Each blip is made once
//! and its handle kept; one that is gone (the world made anew, its script
//! ended) is made again, one no longer wanted is removed. On with the shop
//! (`LARP_SHOP=1`).
//!
//! Natives [D, Ghidra pm88-pm90, offsets from the image start]:
//! BLIP_ADD_FOR_COORDS 0x44bbfe0 (cell 0 a u32 handle of a blip to copy,
//! 0 for none; cells 1-2 the place, x/y then z) -> the new blip's handle;
//! SET_BLIP_SPRITE 0x44c29c0 (blip, sprite hash, flag); _SET_BLIP_LABEL_KEY
//! 0x44bc690 (blip, text label hash); REMOVE_BLIP 0x44c2080 (a POINTER to
//! the handle, zeroed when removed). A blip is applied a frame later [M,
//! run 184].
//!
//! Two lessons, one from each feature:
//! - Whether a blip is there is read in the title's blip pool (handle =
//!   slot << 8 | generation, the entry's +0x140 holds it): DOES_BLIP_EXIST
//!   answers for the calling script only and said no for blips the pool held
//!   (run 104: each was made again, a leak of 200 blips).
//! - A blip belongs to the script thread that made it and goes when that
//!   script ends (run 180: blips made on passing threads were gone within
//!   seconds). So all blips are made and removed on ONE host thread: of the
//!   threads seen calling the hook in the last 10 s (20 times at least), the
//!   one seen most; it is kept while it is seen every 10 s (run 182: a 3 s
//!   window moved it to a passing thread). A host whose blips vanish is not
//!   chosen again (until the next load).

use crate::modaddr::Addr;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

use crate::shop::call;

const BLIP_ADD_FOR_COORDS: Addr = Addr(0x44b_bfe0);
const SET_BLIP_SPRITE: Addr = Addr(0x44c_29c0);
const SET_BLIP_LABEL: Addr = Addr(0x44b_c690);
/// The blip pool [D: FUN_140c1c150; shopgoto.rs]: +0 base, +8 stride,
/// +0xc capacity, +0x28 flags (u32 a slot), +0x30 mask.
const BLIP_POOL: Addr = Addr(0x7bc_6828);
const REMOVE_BLIP: Addr = Addr(0x44c_2080);
/// GET_ID_OF_THIS_THREAD, GET_HASH_OF_THIS_SCRIPT_NAME (no argument).
const THIS_THREAD: Addr = Addr(0x446_8ff0);
const THIS_SCRIPT: Addr = Addr(0x445_e0b0);

/// A blip wanted: whose (a property or business key, an empire spot),
/// where, its sprite and its text label (0: the sprite's own name).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Want {
    pub(crate) key: u32,
    pub(crate) at: [f32; 3],
    pub(crate) sprite: u32,
    pub(crate) label: u32,
}

/// The title's safehouse sprite (run 91: "Y Hotel", "Bayside Apartment").
pub(crate) const HOME_SPRITE: u32 = 0x9386_a142;

/// A script thread seen calling the hook: id, script name hash, first and
/// last seen (ms), times seen.
#[derive(Clone, Copy)]
struct Seen {
    thread: u32,
    script: u32,
    first: u64,
    last: u64,
    times: u32,
}

struct State {
    /// The homes' blips wanted (set by shopentry).
    homes: Vec<Want>,
    /// Ours that are there: what, and the handle.
    have: Vec<(Want, u32)>,
    threads: Vec<Seen>,
    host: Option<u32>,
    bad_hosts: Vec<u32>,
    /// The load (modsave generation) the bad hosts were found in.
    bad_generation: u64,
    checked: u64,
    wanted_at: u64,
    wanted: Vec<Want>,
}

static STATE: Mutex<State> = Mutex::new(State {
    homes: Vec::new(),
    have: Vec::new(),
    threads: Vec::new(),
    host: None,
    bad_hosts: Vec::new(),
    bad_generation: 0,
    checked: 0,
    wanted_at: 0,
    wanted: Vec::new(),
});
static OFF: AtomicBool = AtomicBool::new(false);
static BUSY: AtomicBool = AtomicBool::new(false);
static STARTED: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
static NEXT_MS: AtomicU64 = AtomicU64::new(0);

/// The mod's homes the player owns, with their doors (shopentry.rs).
pub(crate) fn set_homes(homes: Vec<Want>) {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if s.homes != homes {
        s.homes = homes;
        s.wanted_at = 0;
    }
}

/// What is wanted changed (a purchase, a load picked up): looked at soon.
/// Takes no lock (the empire calls it holding its own, and this module's
/// step asks the empire for its blips holding this module's).
pub(crate) fn refresh() {
    REFRESH.store(true, Ordering::Release);
}

static REFRESH: AtomicBool = AtomicBool::new(false);

unsafe extern "system" {
    fn GetCurrentProcess() -> isize;
    fn ReadProcessMemory(process: isize, at: usize, to: *mut u8, len: usize, read: *mut usize) -> i32;
}

/// `len` bytes at `at`, or none if any cannot be read.
fn read(at: usize, len: usize) -> Option<Vec<u8>> {
    if at < 0x1_0000 || at >> 47 != 0 || len == 0 || len > 0x2_0000 {
        return None;
    }
    let mut to = vec![0u8; len];
    let mut got = 0usize;
    // SAFETY: writes at most `len` bytes into `to`; fails, not faults.
    let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), at, to.as_mut_ptr(), len, &mut got) };
    (ok != 0 && got == len).then_some(to)
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    b.get(at..at + 4).map_or(0, |c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
}
fn u64_at(b: &[u8], at: usize) -> u64 {
    b.get(at..at + 8).map_or(0, |c| u64::from_le_bytes(c.try_into().unwrap_or_default()))
}

/// Whether blip `h` is in the title's blip pool: its slot is live and
/// holds that handle. None when the pool cannot be read.
fn in_pool(image: usize, h: u32) -> Option<bool> {
    let pool = u64_at(&read(image + BLIP_POOL, 8)?, 0) as usize;
    let head = read(pool, 0x38)?;
    let (base, stride, capacity) = (u64_at(&head, 0) as usize, u32_at(&head, 8) as usize, u32_at(&head, 0xc) as usize);
    let (flags, mask) = (u64_at(&head, 0x28) as usize, u32_at(&head, 0x30));
    if !(0x150..=0x1000).contains(&stride) || capacity == 0 || capacity > 20_000 || mask == 0 {
        return None;
    }
    let slot = (h >> 8) as usize;
    if slot >= capacity {
        return Some(false);
    }
    let flag = u32_at(&read(flags + slot * 4, 4)?, 0);
    if !flag & mask != 0 {
        return Some(false);
    }
    Some(u32_at(&read(base + slot * stride + 0x140, 4)?, 0) == h)
}

/// How many blips the pool holds (for the log: a leak shows as a rise).
fn pool_live(image: usize) -> Option<usize> {
    let pool = u64_at(&read(image + BLIP_POOL, 8)?, 0) as usize;
    let head = read(pool, 0x38)?;
    let (capacity, flags, mask) = (u32_at(&head, 0xc) as usize, u64_at(&head, 0x28) as usize, u32_at(&head, 0x30));
    if capacity == 0 || capacity > 20_000 || mask == 0 {
        return None;
    }
    let all = read(flags, capacity * 4)?;
    // Live as in_pool reads it: every bit of the mask set.
    Some((0..capacity).filter(|i| !u32_at(&all, i * 4) & mask == 0).count())
}

fn place(v: [f32; 3]) -> [u64; 2] {
    [u64::from(v[0].to_bits()) | u64::from(v[1].to_bits()) << 32, u64::from(v[2].to_bits())]
}

/// On every call of the shop's hook.
pub(crate) fn tick(image: usize) {
    if OFF.load(Ordering::Relaxed) || image == 0 {
        return;
    }
    let now = STARTED.get_or_init(Instant::now).elapsed().as_millis() as u64;
    if now < NEXT_MS.load(Ordering::Relaxed) || BUSY.swap(true, Ordering::Acquire) {
        return;
    }
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    // SAFETY: on the hook's script thread inside a native call; the
    // natives are this build's (business.rs checked the build).
    let rest = unsafe { step(image, &mut s, now) };
    drop(s);
    NEXT_MS.store(now + rest, Ordering::Relaxed);
    BUSY.store(false, Ordering::Release);
}

/// The script thread the mod's blips are made on, if one is chosen (the
/// HUD's prompts are made there too: shophud.rs).
pub(crate) fn host() -> Option<u32> {
    STATE.try_lock().ok().and_then(|s| s.host)
}

/// Notes the thread of this call and keeps or picks the host.
fn host_pick(s: &mut State, thread: u32, script: u32, now: u64) {
    if let Some(t) = s.threads.iter_mut().find(|t| t.thread == thread) {
        t.last = now;
        t.times += 1;
    } else if s.threads.len() < 512 {
        s.threads.push(Seen { thread, script, first: now, last: now, times: 1 });
    }
    let alive = |t: &Seen| now.saturating_sub(t.last) < 10_000;
    if s.host.is_some_and(|h| s.threads.iter().any(|t| t.thread == h && alive(t))) {
        return;
    }
    let pick = s.threads.iter().filter(|t| alive(t) && t.times >= 20 && !s.bad_hosts.contains(&t.thread)).max_by_key(|t| t.times).copied();
    if let Some(t) = pick {
        if s.host != Some(t.thread) {
            tracing::info!("shop map: blips are made on script thread {:#x} (script {:08x}, seen {} times since {} s) from now; was {:x?}", t.thread, t.script, t.times, t.first / 1000, s.host);
            s.host = Some(t.thread);
            s.wanted_at = 0;
        }
    }
}

/// The work due; how long until the next look (ms).
///
/// # Safety
/// As `call`.
unsafe fn step(image: usize, s: &mut State, now: u64) -> u64 {
    // SAFETY: by contract, throughout.
    unsafe {
        let thread = call(image + THIS_THREAD, &[])[0] as u32;
        let script = call(image + THIS_SCRIPT, &[])[0] as u32;
        // A new load: every thread may be a host again.
        let generation = crate::modsave::generation();
        if generation != s.bad_generation {
            s.bad_generation = generation;
            s.bad_hosts.clear();
        }
        host_pick(s, thread, script, now);
        if REFRESH.swap(false, Ordering::AcqRel) {
            s.wanted_at = 0;
        }
        if now >= s.wanted_at {
            s.wanted_at = now + 2000;
            let mut wanted = s.homes.clone();
            wanted.extend(crate::business::wanted_blips());
            wanted.extend(crate::shopempire::wanted_blips());
            s.wanted = wanted;
        }
        if now >= s.checked && !s.have.is_empty() {
            s.checked = now + 5000;
            let before = s.have.len();
            s.have.retain(|(w, h)| {
                // Unreadable: kept (never made twice).
                let there = in_pool(image, *h).unwrap_or(true);
                if !there {
                    tracing::info!("shop map: blip {h:#x} for {:08x} is gone; made again", w.key);
                }
                there
            });
            if s.have.len() != before {
                // Its host's script ended (or the world was made anew): not
                // that host again.
                if let Some(h) = s.host.take() {
                    tracing::info!("shop map: {} of ours gone; host thread {h:#x} is dropped", before - s.have.len());
                    s.bad_hosts.push(h);
                }
                s.wanted_at = 0;
            }
        }
        let extra: Vec<usize> = (0..s.have.len()).filter(|&i| !s.wanted.contains(&s.have[i].0)).collect();
        let missing: Vec<Want> = s.wanted.iter().copied().filter(|w| !s.have.iter().any(|(h, _)| h == w)).collect();
        if extra.is_empty() && missing.is_empty() {
            return 100;
        }
        if s.host != Some(thread) {
            // Soon again: the host calls the hook often.
            return 0;
        }
        for i in extra.into_iter().rev() {
            let (w, h) = s.have.remove(i);
            let cell = crate::shop::cells(1);
            cell[0] = u64::from(h);
            call(image + REMOVE_BLIP, &[cell.as_ptr() as u64]);
            tracing::info!("shop map: blip {h:#x} for {:08x} removed (handle after: {:#x})", w.key, cell[0]);
        }
        for w in missing {
            let p = place(w.at);
            let h = call(image + BLIP_ADD_FOR_COORDS, &[0, p[0], p[1]])[0] as u32;
            if h == 0 {
                tracing::warn!("shop map: no blip made for {:08x} at ({:.2} {:.2} {:.2})", w.key, w.at[0], w.at[1], w.at[2]);
                continue;
            }
            call(image + SET_BLIP_SPRITE, &[u64::from(h), u64::from(w.sprite), 1]);
            if w.label != 0 {
                call(image + SET_BLIP_LABEL, &[u64::from(h), u64::from(w.label)]);
            } else if let Some(name) = crate::shophud::home_name(w.key) {
                // A mod home the title has no text for: its own name.
                crate::shophud::name_blip(image, h, name);
            }
            tracing::info!("shop map: blip {h:#x} made for {:08x} at ({:.2} {:.2} {:.2}), sprite {:08x} label {:08x}; pool {:?} live", w.key, w.at[0], w.at[1], w.at[2], w.sprite, w.label, pool_live(image));
            s.have.push((w, h));
        }
        s.checked = now + 1000;
        100
    }
}
