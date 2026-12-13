//! The shop page of the mods-folder DLL: the Vehicles page of larp's menu
//! (crates\larp-hle\src\settings\menu.rs), with the same keys, rules and
//! text, without larp's settings pages. Drawn by `crate::overlay`; driven
//! by `crate::input` from the title's own pad reads.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::shop;
use crate::overlay::{self, Band, Panel, Row, Span, Tone};

pub const UP: u32 = 1;
pub const DOWN: u32 = 2;
pub const LEFT: u32 = 4;
pub const RIGHT: u32 = 8;
pub const CONFIRM: u32 = 0x10;
pub const BACK: u32 = 0x20;
pub const PREV_PAGE: u32 = 0x40;
pub const NEXT_PAGE: u32 = 0x80;
/// Opens the shop page while the phone shows its vehicle app.
pub const SHOP_KEY: u32 = 0x200;
/// How long Y is held at a "Hold Y" line to act there (larp's DOOR_HOLD).
const DOOR_HOLD: Duration = Duration::from_millis(600);
/// A shorter press at such a line is given to the title on release, this long.
const TAP_GIVEN: Duration = Duration::from_millis(150);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Share {
    All,
    Nothing,
    NoY,
    WithY,
}

const DIRECTIONS: u32 = UP | DOWN | LEFT | RIGHT;
const REPEAT_AFTER: Duration = Duration::from_millis(350);
const REPEAT_EVERY: Duration = Duration::from_millis(90);
const COLUMNS: u16 = 64;
const VISIBLE: usize = 14;
const LABEL_AT: u16 = 2;
const VALUE_AT: u16 = 34;
const STATUS_ROWS: usize = 4;

struct Menu {
    open: bool,
    held: u32,
    repeat: Option<(u32, Instant)>,
    swallow: bool,
    note: Option<String>,
    at: usize,
    top: usize,
    sure: bool,
    door_since: Option<Instant>,
    door_fired: bool,
    tap_until: Option<Instant>,
}

static MENU: Mutex<Menu> = Mutex::new(Menu {
    open: false,
    held: 0,
    repeat: None,
    swallow: false,
    note: None,
    at: 0,
    top: 0,
    sure: false,
    door_since: None,
    door_fired: false,
    tap_until: None,
});

fn menu() -> std::sync::MutexGuard<'static, Menu> {
    MENU.lock().unwrap_or_else(|e| e.into_inner())
}

/// Drawn again if the page shows (the purchase's line changed).
pub fn refresh() {
    let m = menu();
    if m.open {
        show_shop(&m);
    }
}

/// The phone's vehicle app or a line came or went: the hint with it.
pub fn hint() {
    let m = menu();
    if !m.open {
        show_hint();
    }
}

fn show_hint() {
    let line = if shop::phone() { Some("Y   Vehicle and house shop".to_owned()) } else { shop::door() };
    match line {
        Some(line) => {
            let columns = (line.chars().count() as u16 + 3).max(30);
            overlay::show(Panel { columns, rows: vec![Row { band: Band::Title, spans: vec![span(1, line, Tone::Heading)] }] });
        }
        None => overlay::hide(),
    }
}

/// The menu's share of one pad read: `held` the actions held now,
/// `anything` whether anything at all is pressed. Same rules as larp's.
pub fn input(held: u32, anything: bool) -> Share {
    let mut m = menu();
    let pressed = held & !m.held;
    m.held = held;
    if !m.open && pressed & SHOP_KEY != 0 && shop::phone() && !shop::catalog().is_empty() {
        m.open = true;
        m.swallow = false;
        show_shop(&m);
        return Share::Nothing;
    }
    let now = Instant::now();
    let y = held & SHOP_KEY != 0;
    let mut share = Share::All;
    if !m.open && !shop::phone() && pressed & SHOP_KEY != 0 && shop::door_takes_y() {
        m.door_since = Some(now);
        m.door_fired = false;
    }
    if let (Some(since), true) = (m.door_since, y) {
        if !m.door_fired && shop::door_takes_y() && now.duration_since(since) >= DOOR_HOLD {
            m.door_fired = true;
            shop::press_door();
        }
        share = Share::NoY;
    } else if !y {
        if let Some(since) = m.door_since.take()
            && !m.door_fired
            && now.duration_since(since) < DOOR_HOLD
        {
            m.tap_until = Some(now + TAP_GIVEN);
            tracing::info!("menu: a tap of Y at a Hold Y line ({} ms) is given to the title", now.duration_since(since).as_millis());
        }
        m.door_fired = false;
    }
    if !m.open {
        if m.swallow && anything {
            return Share::Nothing;
        }
        m.swallow = false;
        if share == Share::All && m.tap_until.is_some_and(|t| now < t) {
            return Share::WithY;
        }
        return share;
    }
    let mut act = pressed;
    match m.repeat {
        _ if pressed & DIRECTIONS != 0 => {
            let d = pressed & DIRECTIONS;
            m.repeat = Some((d & d.wrapping_neg(), now + REPEAT_AFTER));
        }
        Some((d, _)) if held & d == 0 => m.repeat = None,
        Some((d, at)) if now >= at => {
            act |= d;
            m.repeat = Some((d, now + REPEAT_EVERY));
        }
        _ => {}
    }
    if act != 0 {
        act_on(&mut m, act);
        if m.open {
            show_shop(&m);
        }
    }
    Share::Nothing
}

fn close(m: &mut Menu) {
    crate::phonescreen::want(false);
    m.open = false;
    m.repeat = None;
    m.note = None;
    m.swallow = true;
    show_hint();
}

/// Row 0 is the price; the catalogue's listed rows follow. A twice buys.
fn act_on(m: &mut Menu, act: u32) {
    let list = shop::listed();
    let n = list.len() + 1;
    m.at = m.at.min(n - 1);
    if m.sure {
        m.sure = false;
        if act & CONFIRM != 0
            && let Some(&e) = m.at.checked_sub(1).and_then(|i| list.get(i))
        {
            shop::want(e.key);
            m.note = Some(format!("{}: asked for.", shop::shown(e)));
        }
        return;
    }
    m.note = None;
    if act & UP != 0 {
        m.at = (m.at + n - 1) % n;
    } else if act & DOWN != 0 {
        m.at = (m.at + 1) % n;
    } else if act & CONFIRM != 0 && m.at == 0 {
        shop::set_free(!shop::free());
    } else if act & CONFIRM != 0 {
        m.sure = true;
    } else if act & BACK != 0 {
        close(m);
        return;
    }
    tracing::info!("menu shop: at {}", m.at.checked_sub(1).and_then(|i| list.get(i)).map_or("price", |e| e.name.as_str()));
    if m.at < m.top {
        m.top = m.at;
    } else if m.at >= m.top + VISIBLE {
        m.top = m.at + 1 - VISIBLE;
    }
}

fn span(column: u16, text: impl Into<String>, tone: Tone) -> Span {
    Span { column, text: text.into(), tone }
}

fn row(band: Band, spans: Vec<Span>) -> Row {
    Row { band, spans }
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let line = lines.last_mut().expect("one line at least");
        if !line.is_empty() && line.len() + 1 + word.len() > width {
            lines.push(word.to_owned());
        } else {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
    }
    lines
}

fn show_shop(m: &Menu) {
    crate::phonescreen::want(shop::phone());
    let list = shop::listed();
    let at = m.at.min(list.len());
    let mut rows = vec![row(Band::Title, vec![span(1, "Vehicle and house shop", Tone::Heading), span(COLUMNS - 10, format!("{}/{}", at, list.len()), Tone::Dim)])];
    rows.push(row(Band::Rule, Vec::new()));
    for slot in 0..VISIBLE {
        let selected = m.top + slot == at;
        let band = if selected { Band::Selected } else { Band::Plain };
        if m.top + slot == 0 {
            let value = if shop::free() { "free (where the game allows it)" } else { "the game's price" };
            rows.push(row(band, vec![span(LABEL_AT, "Price", if selected { Tone::Heading } else { Tone::Text }), span(VALUE_AT, value, Tone::Value)]));
            continue;
        }
        let Some(&e) = list.get(m.top + slot - 1) else {
            rows.push(row(Band::Plain, Vec::new()));
            continue;
        };
        let mut spans = vec![span(LABEL_AT, shop::shown(e), if selected { Tone::Heading } else { Tone::Text })];
        if selected && m.sure {
            spans.push(span(VALUE_AT, "A again buys it", Tone::Value));
        }
        rows.push(row(band, spans));
    }
    rows.push(row(Band::Rule, Vec::new()));
    let mut lines = wrap(&shop::status_text(), (COLUMNS - 2) as usize);
    lines.resize(STATUS_ROWS, String::new());
    for line in lines.into_iter().take(STATUS_ROWS) {
        rows.push(row(Band::Plain, vec![span(1, line, Tone::Now)]));
    }
    rows.push(row(Band::Plain, vec![span(1, m.note.clone().unwrap_or_default(), Tone::Later)]));
    rows.push(row(Band::Rule, Vec::new()));
    rows.push(row(Band::Plain, vec![span(1, "Up/Down move   A buy or change   B close", Tone::Dim)]));
    overlay::show(Panel { columns: COLUMNS, rows });
}
