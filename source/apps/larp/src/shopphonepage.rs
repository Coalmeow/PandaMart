//! Which page the title's phone shows (phone-mod\PHONEAPP.md, run 224):
//! the phone's scripts open a screen with native 0x44ccee0
//! (id 0xA6F162820AC173A1: a 32-bit screen hash, then a struct whose first
//! word is the screen's view type) and close it with 0x44ce460 (id
//! 0x74EC2C525D399F5C: the view, the same type in its first word) when B
//! goes back to the home screen. Measured hashes: My Vehicles 0x824b06cf,
//! WhatUp 0xface6fbe, Camera 0xafa5c049; taking the phone out opens the
//! phone's shell 0xdbc891b6 and its HOME SCREEN 0x5af9e133, putting it away
//! closes them (runs 224-225). So the home screen shows while 0x5af9e133 is
//! the newest screen open and the phone is out (its UI events are read
//! every frame: shop.rs PHONE_PEEK); an app shows while a screen opened
//! after it is open. Both natives are only watched: the handlers run as
//! they were.

use crate::modaddr::Addr;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use larp_hle::settings::shop::{self as menu, Screen};

const OPEN_SCREEN: Addr = Addr(0x44c_cee0);
const CLOSE_VIEW: Addr = Addr(0x44c_e460);
/// The phone's home screen (runs 224-225).
pub(crate) const HOME: u32 = 0x5af9_e133;
/// My Vehicles' screen (run 224).
#[allow(dead_code)]
pub(crate) const MY_VEHICLES: u32 = 0x824b_06cf;

static OPEN_ORIGINAL: AtomicUsize = AtomicUsize::new(0);
static CLOSE_ORIGINAL: AtomicUsize = AtomicUsize::new(0);
/// The screens open, oldest first: (view type, screen hash).
static STACK: Mutex<Vec<(u64, u32)>> = Mutex::new(Vec::new());

#[repr(C)]
struct Context {
    args: *mut u64,
    results: *mut u64,
    argc: i32,
    reserved: u32,
}

unsafe extern "system" {
    fn GetCurrentProcess() -> isize;
    fn ReadProcessMemory(process: isize, at: usize, to: *mut u8, len: usize, read: *mut usize) -> i32;
}

/// The u64 at `at`, if it can be read.
fn word(at: u64) -> Option<u64> {
    if at < 0x1_0000 || at >> 47 != 0 {
        return None;
    }
    let mut v = 0u64;
    let mut got = 0usize;
    // SAFETY: writes at most 8 bytes into `v`; fails, not faults.
    let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), at as usize, std::ptr::from_mut(&mut v).cast(), 8, &mut got) };
    (ok != 0 && got == 8).then_some(v)
}

extern "C" fn open_screen(context: *mut Context) {
    // SAFETY: the context a native handler is given: two cells.
    let (hash, view) = unsafe { (*(*context).args as u32, *(*context).args.add(1)) };
    crate::phonegrid::opened(hash, view);
    if let Some(kind) = word(view) {
        let mut stack = STACK.lock().unwrap_or_else(|e| e.into_inner());
        stack.push((kind, hash));
        tracing::info!("phone page: screen {hash:#010x} opened (view type {kind:#x}; {} open)", stack.len());
    }
    // SAFETY: the handler as it was (the detour's trampoline).
    unsafe {
        let handler: extern "C" fn(*mut Context) = std::mem::transmute(OPEN_ORIGINAL.load(Ordering::Acquire));
        handler(context);
    }
}

extern "C" fn close_view(context: *mut Context) {
    // SAFETY: the context a native handler is given: one cell.
    let view = unsafe { *(*context).args };
    crate::phonegrid::closed(view);
    if let Some(kind) = word(view) {
        let mut stack = STACK.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(at) = stack.iter().rposition(|s| s.0 == kind) {
            let (_, hash) = stack.remove(at);
            tracing::info!("phone page: screen {hash:#010x} closed ({} open)", stack.len());
        }
    }
    // SAFETY: as above.
    unsafe {
        let handler: extern "C" fn(*mut Context) = std::mem::transmute(CLOSE_ORIGINAL.load(Ordering::Acquire));
        handler(context);
    }
}

/// Watches the two natives (with the shop on). Before the title runs.
pub(crate) fn install(image: usize) {
    for (rva, hook, original) in [(OPEN_SCREEN, open_screen as *const () as usize, &OPEN_ORIGINAL), (CLOSE_VIEW, close_view as *const () as usize, &CLOSE_ORIGINAL)] {
        let at = image + rva;
        // SAFETY: a native handler of this image (the shop checks the build);
        // the hook has a handler's shape and calls the original.
        if let Err(e) = unsafe { larp_loader::detour_found(at, at + 0x30, hook, original) } {
            tracing::warn!("phone page: the native at title+{rva:#x} not watched: {e}");
        }
    }
    crate::phonegrid::install(image);
    crate::phonegrid::install_focus(image);
}

/// On the shop's hook, often: the page the phone shows, given to the menu
/// when it changes. The phone is away when its UI events have not been
/// read for 2 s (after 5 s more every screen is taken as closed, in case
/// a close was missed), or when its home screen is not open.
pub(crate) fn tick() {
    let now = crate::shop::now_ms();
    let peek = crate::shop::PHONE_PEEK.load(Ordering::Relaxed);
    // (2 s: a purchase's hitch held the UI events back 0.8 s once and
    // closed the shop for nothing, run 232.)
    let out = peek != 0 && now < peek + 2000;
    let screen = {
        let mut stack = STACK.lock().unwrap_or_else(|e| e.into_inner());
        if !out && peek != 0 && now > peek + 7000 && !stack.is_empty() {
            stack.clear();
        }
        match stack.iter().rposition(|s| s.1 == HOME) {
            _ if !out => Screen::Away,
            None => Screen::Away,
            Some(at) if at + 1 == stack.len() => Screen::Home,
            Some(_) => stack.last().map_or(Screen::Away, |s| Screen::App(s.1)),
        }
    };
    if menu::screen() != screen {
        tracing::info!("phone page: now {screen:?}");
        menu::set_screen(screen);
    }
}
