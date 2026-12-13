//! Pad input for the mods-folder DLL, taken where the title takes it: the
//! title's GameInput. The DLL calls the loader's `GameInputCreate` through
//! the title's own bound import (larp hands every caller the one input
//! object), and wraps the object's reading methods; the first reading seen
//! gets its `GetGamepadState` slot (0xb0) wrapped. Each pad read the title
//! makes then goes to the shop menu first (`settings::menu::input`, larp's
//! rules), and the title gets what the menu leaves it: nothing while the
//! page is open, no Y during a "Hold Y" hold, a given-back tap of Y.
//!
//! Slots per the GDK's IGameInput / IGameInputReading order (larp-hle
//! gameinput.rs lists the same): 4 current, 5 next, 6 previous reading;
//! reading slot 22 the gamepad state.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

use crate::settings::menu::{self, Share};
use crate::title;

const CURRENT: usize = 4;
const NEXT: usize = 5;
const PREVIOUS: usize = 6;
const GAMEPAD_STATE: usize = 22;

const A: u32 = 0x4;
const B: u32 = 0x8;
const Y: u32 = 0x20;
const UP: u32 = 0x40;
const DOWN: u32 = 0x80;
const LEFT: u32 = 0x100;
const RIGHT: u32 = 0x200;
const LEFT_SHOULDER: u32 = 0x400;
const RIGHT_SHOULDER: u32 = 0x800;

#[repr(C)]
struct GamepadState {
    buttons: u32,
    left_trigger: f32,
    right_trigger: f32,
    left_x: f32,
    left_y: f32,
    right_x: f32,
    right_y: f32,
}

static ORIGINAL_CURRENT: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_NEXT: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_PREVIOUS: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_STATE: AtomicUsize = AtomicUsize::new(0);
static READING_WRAPPED: AtomicBool = AtomicBool::new(false);
/// Pad reads seen and reads changed, for the log.
static READS: AtomicU64 = AtomicU64::new(0);
static CHANGED: AtomicU64 = AtomicU64::new(0);

type Current = unsafe extern "system" fn(*mut c_void, u32, *mut c_void, *mut *mut c_void) -> i32;
type Other = unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut c_void, *mut *mut c_void) -> i32;
type State = unsafe extern "system" fn(*mut c_void, *mut GamepadState) -> bool;

/// Wraps the title's input once the loader has bound its GameInput import.
pub fn install(title_base: usize) -> Result<(), String> {
    let slot = title::import_slot_or(title_base, "gameinput.dll", "GameInputCreate", Some(1)).ok_or("the title imports no GameInputCreate")?;
    let create = title::bound(title_base, slot, 600).ok_or("GameInputCreate was not bound within 10 minutes")?;
    // SAFETY: the loader's GameInputCreate, as the title calls it.
    let create: unsafe extern "system" fn(*mut *mut c_void) -> i32 = unsafe { std::mem::transmute(create) };
    let mut input: *mut c_void = std::ptr::null_mut();
    // SAFETY: as above; `input` receives the object.
    let hr = unsafe { create(&mut input) };
    if hr < 0 || input.is_null() {
        return Err(format!("GameInputCreate failed ({:#010x})", hr as u32));
    }
    // SAFETY: a COM-style object: its first word is its method table.
    let table = unsafe { *(input as *const *mut usize) };
    // SAFETY: slots 4..6 of IGameInput take these signatures.
    unsafe {
        let was = title::swap_slot(table.add(CURRENT) as usize, current as *const () as usize).ok_or("the input object's table is not writable")?;
        ORIGINAL_CURRENT.store(was, Ordering::Release);
        if let Some(was) = title::swap_slot(table.add(NEXT) as usize, next as *const () as usize) {
            ORIGINAL_NEXT.store(was, Ordering::Release);
        }
        if let Some(was) = title::swap_slot(table.add(PREVIOUS) as usize, previous as *const () as usize) {
            ORIGINAL_PREVIOUS.store(was, Ordering::Release);
        }
        let release: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*table.add(2));
        release(input);
    }
    tracing::info!("input: the title's GameInput is wrapped (object {input:p}): the pad reaches the shop menu first");
    Ok(())
}

/// The first reading's method table gets the gamepad wrapper (one table
/// serves every reading).
fn reading(out: *mut *mut c_void) {
    if READING_WRAPPED.load(Ordering::Acquire) || out.is_null() {
        return;
    }
    // SAFETY: the loader wrote a reading object (or null) there.
    let r = unsafe { *out };
    if r.is_null() || READING_WRAPPED.swap(true, Ordering::AcqRel) {
        return;
    }
    // SAFETY: a reading object's table; slot 22 is GetGamepadState.
    unsafe {
        let table = *(r as *const *mut usize);
        match title::swap_slot(table.add(GAMEPAD_STATE) as usize, gamepad_state as *const () as usize) {
            Some(was) => {
                ORIGINAL_STATE.store(was, Ordering::Release);
                tracing::info!("input: the readings' gamepad state is wrapped");
            }
            None => tracing::warn!("input: the reading's table is not writable; the pad does not reach the shop"),
        }
    }
}

unsafe extern "system" fn current(this: *mut c_void, kind: u32, device: *mut c_void, out: *mut *mut c_void) -> i32 {
    // SAFETY: the method we replaced, with its own arguments.
    let hr = unsafe { std::mem::transmute::<usize, Current>(ORIGINAL_CURRENT.load(Ordering::Acquire))(this, kind, device, out) };
    if hr >= 0 {
        reading(out);
    }
    hr
}

unsafe extern "system" fn next(this: *mut c_void, from: *mut c_void, kind: u32, device: *mut c_void, out: *mut *mut c_void) -> i32 {
    // SAFETY: as above.
    let hr = unsafe { std::mem::transmute::<usize, Other>(ORIGINAL_NEXT.load(Ordering::Acquire))(this, from, kind, device, out) };
    if hr >= 0 {
        reading(out);
    }
    hr
}

unsafe extern "system" fn previous(this: *mut c_void, from: *mut c_void, kind: u32, device: *mut c_void, out: *mut *mut c_void) -> i32 {
    // SAFETY: as above.
    let hr = unsafe { std::mem::transmute::<usize, Other>(ORIGINAL_PREVIOUS.load(Ordering::Acquire))(this, from, kind, device, out) };
    if hr >= 0 {
        reading(out);
    }
    hr
}

unsafe extern "system" fn gamepad_state(this: *mut c_void, state: *mut GamepadState) -> bool {
    // SAFETY: the method we replaced.
    let ok = unsafe { std::mem::transmute::<usize, State>(ORIGINAL_STATE.load(Ordering::Acquire))(this, state) };
    if !ok || state.is_null() {
        return ok;
    }
    // SAFETY: the loader filled the state.
    let s = unsafe { &mut *state };
    READS.fetch_add(1, Ordering::Relaxed);
    let b = s.buttons;
    let mut held = 0;
    for (bit, action) in [
        (UP, menu::UP),
        (DOWN, menu::DOWN),
        (LEFT, menu::LEFT),
        (RIGHT, menu::RIGHT),
        (A, menu::CONFIRM),
        (B, menu::BACK),
        (LEFT_SHOULDER, menu::PREV_PAGE),
        (RIGHT_SHOULDER, menu::NEXT_PAGE),
        (Y, menu::SHOP_KEY),
    ] {
        if b & bit != 0 {
            held |= action;
        }
    }
    for (on, action) in [(s.left_y > 0.5, menu::UP), (s.left_y < -0.5, menu::DOWN), (s.left_x < -0.5, menu::LEFT), (s.left_x > 0.5, menu::RIGHT)] {
        if on {
            held |= action;
        }
    }
    let anything = b != 0 || [s.left_x, s.left_y, s.right_x, s.right_y].iter().any(|v| v.abs() > 0.3) || s.left_trigger > 0.1 || s.right_trigger > 0.1;
    let share = menu::input(held, anything);
    match share {
        Share::All => {}
        Share::Nothing => {
            *s = GamepadState { buttons: 0, left_trigger: 0.0, right_trigger: 0.0, left_x: 0.0, left_y: 0.0, right_x: 0.0, right_y: 0.0 };
        }
        Share::NoY => s.buttons &= !Y,
        Share::WithY => s.buttons |= Y,
    }
    if share != Share::All {
        CHANGED.fetch_add(1, Ordering::Relaxed);
    }
    ok
}

/// Pad reads seen and how many the menu changed.
pub fn counts() -> (u64, u64) {
    (READS.load(Ordering::Relaxed), CHANGED.load(Ordering::Relaxed))
}
