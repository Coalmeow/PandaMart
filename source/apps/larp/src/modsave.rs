//! The mod's state per story save (merge of 2026-12-11): ONE store and ONE
//! writer for the businesses (business.rs) and the drug empire
//! (shopempire.rs). The save itself is never touched: beside the save
//! folder (`<data>\7952987A\larp-mod\`, never inside a provider folder,
//! which xgamesave would take for a container) each story save container
//! has one small text file, `state-<container>.txt`, written each time the
//! title commits that container (`xgamesave::on_write`, on the title's
//! saving thread) and read when the title reads a container whole (a load,
//! `xgamesave::last_load`). Loading an older save brings back that save's
//! state; another slot has its own file.
//!
//! THE SAVE'S OWN MONEY PICKS THE STATE (version 3). The title takes its
//! snapshot a moment before it commits, so a purchase or sale of the mod's
//! made in between is in the mod's state at the commit but its money is not
//! in the save (or the other way). The mod therefore samples (the cash total
//! of the inventory, the owners' lines) whenever no money request is out
//! (after each one that ends, and once a second), and at the commit writes
//! the state now plus the states of the last minute, each with its cash
//! total. At a load the inventory's cash total is read and the state with
//! the same total is taken (the newest such; the state now when it
//! matches). Each of the mod's money actions moves the total by its own
//! amount, so the state taken is the one the save's money belongs to,
//! whichever side of the snapshot the action fell. No match (the player's
//! own money moved in that moment too): the state now, with a warning.
//!
//! The file: a version line, the container and version it was written with,
//! `cash <total>` (the state's), then one line per thing, tagged by its owner
//! (`b` a business, `e` the empire), `tag name value ...`; `#` starts a
//! comment. Then the earlier states: `alt <k> cash <total> age <ms>` and
//! their lines prefixed `@<k> `. Each owner takes only its own tag and
//! ignores names it does not know; other lines are kept out of the way.
//! Written to a temporary file, then renamed over the old one. Versions 1
//! (`business-<container>.txt`) and 2 are read (the state now only).
//!
//! When the state of a save is not read yet (the title saving before the
//! world), nothing is written (the file of the last mod save stays).

use crate::modaddr::Addr;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

use larp_hle::modules::xgamesave::{self, SaveSeen};

const VERSION: u32 = 3;
const INVENTORY_ID_FROM_PED: Addr = Addr(0x3e8_a2d0);
/// Earlier states kept for a commit: this old at most, this many at most.
const KEEP_MS: u128 = 60_000;
const KEEP: usize = 40;

/// The state of the save in play has been read (or there is no save).
static READY: AtomicBool = AtomicBool::new(false);
/// Counts the loads applied (each owner restores once per new value).
static GENERATION: AtomicU64 = AtomicU64::new(0);
/// Held while a load is applied and while a save is written, so a save
/// never sees half of a load. Taken BEFORE an owner's own lock, never after.
static WRITE: Mutex<()> = Mutex::new(());

struct Store {
    /// Loads seen (xgamesave), when a new one was noticed in the world, and
    /// the player's ped then.
    loads: u64,
    noticed: Option<Instant>,
    ped: [u64; 2],
    /// The container whose state is in play, and its version when read.
    container: Option<String>,
    version: u64,
}

static STORE: Mutex<Store> = Mutex::new(Store { loads: 0, noticed: None, ped: [0; 2], container: None, version: 0 });
static NEXT_MS: AtomicU64 = AtomicU64::new(0);

/// A sampled state: when, the inventory's cash total, the owners' lines.
#[derive(Clone)]
struct Point {
    at: Instant,
    cash: i64,
    lines: Vec<String>,
}

/// The states sampled since the last load (a leaf lock: taken last).
static POINTS: Mutex<Vec<Point>> = Mutex::new(Vec::new());
static SAMPLE_NEXT: AtomicU64 = AtomicU64::new(0);
static SAMPLE_ENDED: AtomicU64 = AtomicU64::new(u64::MAX);

/// Whether the state of the save in play has been read.
pub(crate) fn ready() -> bool {
    READY.load(Ordering::Acquire)
}

/// Starts the store (with the shop): the title's commits are watched. Once.
pub(crate) fn install() {
    xgamesave::on_write(saved);
}

fn safe(name: &str) -> String {
    name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect()
}

fn file_of(seen: &SaveSeen) -> PathBuf {
    seen.mod_dir.join(format!("state-{}.txt", safe(&seen.name)))
}

fn legacy_file_of(seen: &SaveSeen) -> PathBuf {
    seen.mod_dir.join(format!("business-{}.txt", safe(&seen.name)))
}

fn owners_lines() -> Vec<String> {
    let mut lines = crate::business::save_lines();
    lines.extend(crate::shopempire::save_lines());
    lines.extend(crate::shopstash::save_lines());
    lines.extend(crate::shoprooms::fixture_save_lines());
    lines.extend(crate::shoprooms::yacht::save_lines());
    lines.extend(crate::shoprooms::cruise::save_lines());
    lines.extend(crate::shoprooms::guards::save_lines());
    lines.extend(crate::business::upgrades::save_lines());
    lines.extend(crate::shoprooms::fitness::save_lines());
    lines.extend(crate::shoprooms::lot::save_lines());
    lines
}

fn strip(l: &str) -> String {
    l.split('#').next().unwrap_or("").trim().to_owned()
}

/// The file's text: the state now (`lines`, with the cash total it goes
/// with if known) and the earlier states (newest first, one per total).
fn compose(seen: &SaveSeen, from: &str, lines: &[String], cash: Option<i64>, earlier: &[(i64, u128, Vec<String>)]) -> String {
    let mut text = format!("larp-mod-state {VERSION}\ncontainer {} version {}\nfrom {from}\ncash {}\n", seen.name, seen.version, cash.map_or_else(|| "-".to_owned(), |c| c.to_string()));
    for l in lines {
        text.push_str(l);
        text.push('\n');
    }
    for (k, (c, age, ls)) in earlier.iter().enumerate() {
        text.push_str(&format!("alt {} cash {c} age {age}\n", k + 1));
        for l in ls {
            text.push_str(&format!("@{} {l}\n", k + 1));
        }
    }
    text
}

/// The title committed a save (its saving thread): the state is written
/// beside it, if it is the state of the game in play.
fn saved(seen: &SaveSeen) {
    // Story saves only (the title also commits its profile, `Player`).
    if !seen.name.starts_with("SARC") {
        return;
    }
    let _write = WRITE.lock().unwrap_or_else(|e| e.into_inner());
    if !READY.load(Ordering::Acquire) {
        tracing::info!("mod state: the title saved {} v{} before the state of the save in play was read; nothing written", seen.name, seen.version);
        return;
    }
    let from = {
        let s = STORE.lock().unwrap_or_else(|e| e.into_inner());
        s.container.as_ref().map_or_else(|| "-".to_owned(), |c| format!("{c} version {}", s.version))
    };
    let lines = owners_lines();
    // The cash total the state now goes with (the newest sample, if it is
    // this state), and the earlier states of the last minute, newest first,
    // one per cash total.
    let (cash, earlier) = {
        let points = POINTS.lock().unwrap_or_else(|e| e.into_inner());
        // The newest sample's total is the state now's, unless a money
        // request ended after it (the state may hold that request's
        // outcome, the sample not): then unknown. A change of the state with
        // no money (a load picked up) leaves the total as it was.
        let fresh = SAMPLE_ENDED.load(Ordering::Relaxed) == crate::shopmoney::ended();
        let cash = points.last().filter(|_| fresh).map(|p| p.cash);
        let mut earlier: Vec<(i64, u128, Vec<String>)> = Vec::new();
        for p in points.iter().rev() {
            let age = p.at.elapsed().as_millis();
            if age > KEEP_MS || earlier.len() >= KEEP {
                break;
            }
            if Some(p.cash) == cash || earlier.iter().any(|e| e.0 == p.cash) {
                continue;
            }
            earlier.push((p.cash, age, p.lines.clone()));
        }
        (cash, earlier)
    };
    let text = compose(seen, &from, &lines, cash, &earlier);
    let path = file_of(seen);
    let tmp = path.with_extension("tmp");
    let done = std::fs::create_dir_all(&seen.mod_dir).and_then(|()| std::fs::write(&tmp, text.as_bytes())).and_then(|()| std::fs::rename(&tmp, &path));
    match done {
        Ok(()) => {
            // The save in play is this container now (a save to another slot).
            let mut s = STORE.lock().unwrap_or_else(|e| e.into_inner());
            s.container = Some(seen.name.clone());
            s.version = seen.version;
            drop(s);
            WRITES.fetch_add(1, Ordering::AcqRel);
            // The parking lot's cars, beside the state (shoplot.rs).
            crate::shoprooms::lot::saved(&seen.mod_dir, &seen.name);
            tracing::info!(
                "mod state: the title saved {} v{}; state written to {} ({} lines, cash {cash:?}, {} earlier states {:?}): {}",
                seen.name,
                seen.version,
                path.display(),
                lines.len(),
                earlier.len(),
                earlier.iter().map(|e| (e.0, e.1)).collect::<Vec<_>>(),
                lines.join("; ")
            );
        }
        Err(e) => tracing::warn!("mod state: state for {} not written to {}: {e}", seen.name, path.display()),
    }
}

/// A state file, read.
#[derive(Debug, Default, PartialEq)]
struct Parsed {
    version: u32,
    /// The container version it was written with.
    written: Option<u64>,
    /// The state now and its cash total.
    lines: Vec<String>,
    cash: Option<i64>,
    /// The earlier states: (cash total, lines).
    earlier: Vec<(i64, Vec<String>)>,
}

fn parse(text: &str) -> Parsed {
    let mut p = Parsed::default();
    for line in text.lines() {
        let line = strip(line);
        let mut words = line.split_whitespace();
        match words.next() {
            Some("larp-mod-state") => p.version = words.next().and_then(|v| v.parse().ok()).unwrap_or(0),
            Some("larp-business") => p.version = 1,
            Some("container") => p.written = words.nth(1).filter(|w| *w == "version").and_then(|_| words.next()).and_then(|v| v.parse().ok()),
            Some("cash") => p.cash = words.next().and_then(|v| v.parse().ok()),
            Some("from") => {}
            Some("alt") => {
                let w: Vec<&str> = words.collect();
                if let Some(c) = field::<i64>(&w, "cash") {
                    p.earlier.push((c, Vec::new()));
                }
            }
            Some(at) if at.starts_with('@') => {
                let k: usize = at[1..].parse().unwrap_or(0);
                if let Some(e) = k.checked_sub(1).and_then(|k| p.earlier.get_mut(k)) {
                    e.1.push(words.collect::<Vec<_>>().join(" "));
                }
            }
            Some(_) => p.lines.push(line.clone()),
            None => {}
        }
    }
    p
}

/// Which state of a file goes with a save whose inventory holds `cash`:
/// the state now when its total matches (or is unknown and nothing else
/// matches), else the newest earlier state with that total. Its lines and
/// a word for the log.
fn choose(p: &Parsed, cash: Option<i64>) -> (Vec<String>, String) {
    let Some(cash) = cash else { return (p.lines.clone(), "the state now (the save's cash not read)".into()) };
    if p.cash == Some(cash) {
        return (p.lines.clone(), format!("the state now (cash {cash} matches)"));
    }
    if let Some((k, e)) = p.earlier.iter().enumerate().find(|(_, e)| e.0 == cash) {
        return (e.1.clone(), format!("EARLIER STATE {} (cash {cash} matches it; the state now was at {:?}): the save was taken before the mod's last money action(s)", k + 1, p.cash));
    }
    if p.cash.is_none() && p.earlier.is_empty() {
        return (p.lines.clone(), format!("the state now (a version {} file: no cash recorded)", p.version));
    }
    (p.lines.clone(), format!("the state now, but NO recorded state has the save's cash {cash} (the state now: {:?}; earlier: {:?}): the player's own money moved too; check", p.cash, p.earlier.iter().map(|e| e.0).collect::<Vec<_>>()))
}

/// The state file of the container read (or none: a new game), parsed.
fn read_state(seen: Option<&SaveSeen>) -> Option<(Parsed, PathBuf)> {
    let Some(seen) = seen else {
        tracing::info!("mod state: no save was read whole; nothing owned");
        return None;
    };
    let path = file_of(seen);
    let (text, path) = match std::fs::read_to_string(&path) {
        Ok(t) => (t, path),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let old = legacy_file_of(seen);
            match std::fs::read_to_string(&old) {
                Ok(t) => (t, old),
                Err(_) => {
                    tracing::info!("mod state: {} (v{}) has no state file ({}): nothing owned", seen.name, seen.version, path.display());
                    return None;
                }
            }
        }
        Err(e) => {
            tracing::warn!("mod state: {} cannot be read: {e}; nothing owned", path.display());
            return None;
        }
    };
    let p = parse(&text);
    if p.version > VERSION {
        tracing::warn!("mod state: {} is version {} (this build knows {VERSION}); the lines it knows are read", path.display(), p.version);
    }
    if let Some(w) = p.written.filter(|w| *w < seen.version) {
        tracing::warn!(
            "mod state: {} was written with {} v{w}, the save read is v{}: the title saved it since without the mod (or before the state was read); the older state is used",
            path.display(),
            seen.name,
            seen.version
        );
    }
    Some((p, path))
}

/// Applies the state of the save read (or none) to every owner; `cash` is
/// the inventory's cash total now (the save's).
fn apply(seen: Option<SaveSeen>, cash: Option<i64>) {
    let _write = WRITE.lock().unwrap_or_else(|e| e.into_inner());
    READY.store(false, Ordering::Release);
    let lines = match read_state(seen.as_ref()) {
        Some((p, path)) => {
            let (lines, why) = choose(&p, cash);
            let s = seen.as_ref().expect("a state file belongs to a save");
            tracing::info!("mod state: state of {} (read v{}) from {} (version {}): {why}; {} lines: {}", s.name, s.version, path.display(), p.version, lines.len(), lines.join("; "));
            lines
        }
        None => Vec::new(),
    };
    {
        let mut s = STORE.lock().unwrap_or_else(|e| e.into_inner());
        s.container = seen.as_ref().map(|v| v.name.clone());
        s.version = seen.as_ref().map_or(0, |v| v.version);
    }
    crate::business::restore(&lines);
    crate::shopempire::restore(&lines);
    crate::shopstash::restore(&lines);
    crate::shoprooms::fixture_restore(&lines);
    crate::shoprooms::yacht::restore(&lines);
    crate::shoprooms::cruise::restore(&lines);
    crate::shoprooms::guards::restore(&lines);
    crate::business::upgrades::restore(&lines);
    crate::shoprooms::fitness::restore(&lines);
    crate::shoprooms::lot::restore(&lines, seen.as_ref().map(|v| (v.mod_dir.clone(), v.name.clone())));
    // (A load ends the police's look-away: it is not saved.)
    crate::shoprooms::bribes::reset();
    crate::shophome::reset_lie();
    // What the owners hold now, as they would write it (a check against the
    // lines taken: the same but for comments and line order).
    // (Every owner's tag: b businesses, e the empire, s the stash, f fixtures,
    // g bodyguards, u upgrades, y a yacht's crew, c the cruise ship, t the
    // days a Work out raised stamina, l the parking lot.)
    // ("s amount 0", written by builds before 4756bef, is what no stash line
    // restores: left out on both sides.)
    let read: Vec<String> = lines.iter().filter(|l| ["b ", "e ", "s ", "f ", "g ", "u ", "y ", "c ", "t ", "l "].iter().any(|t| l.starts_with(t))).map(|l| strip(l)).filter(|l| l != "s amount 0").collect();
    let held: Vec<String> = owners_lines().iter().map(|l| strip(l)).collect();
    let same = read.iter().all(|l| held.contains(l)) && held.iter().all(|l| read.contains(l));
    tracing::info!("mod state: applied; the owners hold {} lines, {} the lines taken: {}", held.len(), if same { "the same as" } else { "NOT the same as" }, held.join("; "));
    POINTS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    SAMPLE_NEXT.store(0, Ordering::Relaxed);
    GENERATION.fetch_add(1, Ordering::AcqRel);
    READY.store(true, Ordering::Release);
}

/// The number of loads applied so far.
/// State files written so far (one per story save the title commits).
static WRITES: AtomicU64 = AtomicU64::new(0);

pub(crate) fn writes() -> u64 {
    WRITES.load(Ordering::Acquire)
}

pub(crate) fn generation() -> u64 {
    GENERATION.load(Ordering::Acquire)
}

/// The inventory's cash total.
///
/// # Safety
/// As `shop::call`.
unsafe fn cash_of(image: usize, inventory: u32) -> i64 {
    // SAFETY: by contract.
    crate::shopmoney::total(&unsafe { crate::shopmoney::stacks(image, inventory) })
}

/// On the hook's calls: the first time in the world, the state of the save
/// read whole (or none); a save read whole later counts as a load once the
/// player's ped is another (the world made anew); a read with the same ped
/// (the title checking a slot) is left alone after a minute. While ready:
/// the state sampled with its cash total (after each money request that
/// ended, and once a second) when no request is out.
///
/// # Safety
/// On the hook's script thread inside a native call (as `shop::call`).
pub(crate) unsafe fn tick(image: usize, handler: usize, now: u64) {
    if now < NEXT_MS.load(Ordering::Relaxed) || image == 0 || handler == 0 {
        return;
    }
    NEXT_MS.store(now + 100, Ordering::Relaxed);
    // SAFETY: by contract, throughout.
    let me = unsafe { crate::shop::call(handler, &[]) };
    let me = [me[0], me[1]];
    if me == [0, 0] {
        return;
    }
    // SAFETY: by contract.
    let inventory = unsafe { crate::shop::call(image + INVENTORY_ID_FROM_PED, &[me[0], me[1]]) }[0] as u32;
    // SAFETY: by contract.
    if !unsafe { crate::shopmoney::inventory_ready(image, inventory) } {
        return;
    }
    let (loads, seen) = xgamesave::last_load();
    let mut s = STORE.lock().unwrap_or_else(|e| e.into_inner());
    let first = !READY.load(Ordering::Acquire) && s.noticed.is_none() && GENERATION.load(Ordering::Acquire) == 0;
    if first {
        s.loads = loads;
        s.ped = me;
        drop(s);
        // SAFETY: by contract.
        apply(seen, Some(unsafe { cash_of(image, inventory) }));
        return;
    }
    if loads != s.loads {
        let since = *s.noticed.get_or_insert_with(|| {
            tracing::info!("mod state: a save was read whole ({:?}) while in the world; waiting for the world to be made anew", seen.as_ref().map(|v| (&v.name, v.version)));
            Instant::now()
        });
        if me != s.ped {
            // A new world: nothing is acted on until its state is read.
            READY.store(false, Ordering::Release);
            if since.elapsed().as_secs() < 5 {
                return;
            }
            s.loads = loads;
            s.ped = me;
            s.noticed = None;
            drop(s);
            // SAFETY: by contract.
            apply(seen, Some(unsafe { cash_of(image, inventory) }));
            return;
        } else if since.elapsed().as_secs() >= 60 {
            tracing::info!("mod state: the read of {:?} was no load (same player ped a minute on); state kept", seen.as_ref().map(|v| &v.name));
            s.loads = loads;
            s.noticed = None;
        }
    }
    s.ped = me;
    drop(s);
    // A sample of (cash, state) when they agree: no request out.
    let ended = crate::shopmoney::ended();
    if READY.load(Ordering::Acquire) && (now >= SAMPLE_NEXT.load(Ordering::Relaxed) || ended != SAMPLE_ENDED.load(Ordering::Relaxed)) && crate::shopmoney::idle() {
        SAMPLE_NEXT.store(now + 1000, Ordering::Relaxed);
        SAMPLE_ENDED.store(ended, Ordering::Relaxed);
        // SAFETY: by contract.
        let cash = unsafe { cash_of(image, inventory) };
        let lines = owners_lines();
        let mut points = POINTS.lock().unwrap_or_else(|e| e.into_inner());
        if points.last().is_none_or(|p| p.cash != cash || p.lines != lines) {
            points.push(Point { at: Instant::now(), cash, lines });
            points.retain(|p| p.at.elapsed().as_millis() <= KEEP_MS * 2);
            let n = points.len();
            if n > KEEP * 2 {
                points.drain(..n - KEEP * 2);
            }
        }
    }
}

/// The words after `tag` of each line of `lines` that starts with it.
pub(crate) fn tagged<'a>(lines: &'a [String], tag: &str) -> impl Iterator<Item = Vec<&'a str>> + 'a {
    let tag = tag.to_owned();
    lines.iter().filter_map(move |l| {
        let mut w = l.split_whitespace();
        (w.next() == Some(tag.as_str())).then(|| w.collect())
    })
}

/// The value after `name` in `words` (name value pairs), parsed.
pub(crate) fn field<T: std::str::FromStr>(words: &[&str], name: &str) -> Option<T> {
    words.windows(2).find(|p| p[0] == name).and_then(|p| p[1].parse().ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_version_and_ignores_unknown_lines() {
        let v1 = "larp-business 1\ncontainer SARC0015 version 28\nfrom SARC0015\nb 4d4a6161 1 1567370531 # Bump & Grind Coffee\n";
        let p = parse(v1);
        assert_eq!((p.version, p.written, p.cash), (1, Some(28), None));
        assert_eq!(p.lines, vec!["b 4d4a6161 1 1567370531".to_owned()]);
        let v2 = "larp-mod-state 2\ncontainer SARC0015 version 30\nfrom SARC0015 version 28\nb 4d4a6161 1 15\ne op 1 owned 1 stock 4 future 9\nz something new\n";
        let p = parse(v2);
        assert_eq!((p.version, p.written), (2, Some(30)));
        let e: Vec<Vec<&str>> = tagged(&p.lines, "e").collect();
        assert_eq!(e.len(), 1);
        assert_eq!(field::<u32>(&e[0], "stock"), Some(4));
        assert_eq!(field::<u32>(&e[0], "missing"), None);
        assert_eq!(tagged(&p.lines, "b").count(), 1);
    }

    #[test]
    fn the_saves_cash_picks_the_state() {
        let seen = SaveSeen { name: "SARC0015".into(), version: 31, mod_dir: PathBuf::from(".") };
        // Now: two businesses at cash 940,000; a minute ago one at 1,000,000.
        let now = vec!["b 4d4a6161 1 15 # Bump".to_owned(), "b ea17bc53 1 20 # RON".to_owned()];
        let before = vec!["b 4d4a6161 1 15 # Bump".to_owned()];
        let text = compose(&seen, "SARC0015 version 30", &now, Some(940_000), &[(1_000_000, 1800, before.clone())]);
        let p = parse(&text);
        assert_eq!((p.version, p.cash, p.earlier.len()), (3, Some(940_000), 1));
        // The save has the purchase's money taken: the state now.
        assert_eq!(choose(&p, Some(940_000)).0.len(), 2);
        // The save was taken before it: the state before it.
        assert_eq!(choose(&p, Some(1_000_000)).0, vec!["b 4d4a6161 1 15".to_owned()]);
        // Neither: the state now, with a warning.
        let (l, why) = choose(&p, Some(5));
        assert_eq!(l.len(), 2);
        assert!(why.contains("NO recorded state"));
        // Owners never see the earlier states' lines.
        assert_eq!(tagged(&p.lines, "b").count(), 2);
    }
}
