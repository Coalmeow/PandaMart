//! A page of the shop's phone app drawn into pixels, in the look of the
//! title's own phone apps (phone-mod\PHONEAPP.md: a dark page, a header
//! with a back mark and the title in the middle, rounded row cards, the
//! chosen one ringed in white, round icon badges, dark price chips).
//! Text is the system's Segoe UI through GDI (grey-scale smoothing); the
//! icons are Segoe UI Symbol's; pictures are the catalogue's PNG files.
//! Lengths are given for a screen 360 units wide and scaled to the
//! target's width.

use std::path::PathBuf;

use windows::Win32::Foundation::{COLORREF, RECT, SIZE};
use windows::Win32::Graphics::Gdi::*;
use windows::core::PCWSTR;

/// What a row is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    /// A card: icon, label, a second line, a value or a mark on the right.
    Item,
    /// A small heading between cards.
    Header,
    /// A card in the accent colour (the action of a detail page).
    Button,
    /// A card of text lines (what the item is, how it is paid).
    Note,
    /// A bar: the label, the value on the right (`value`), the bar filled
    /// to `fill` (0..1) below them.
    Bar,
    /// A line of state, not selectable: the label and its value on the
    /// right ("Equipment  Bought").
    State,
}

/// One row of a page.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub kind: RowKind,
    /// A symbol (Segoe UI Symbol) in the row's badge.
    pub icon: Option<char>,
    pub label: String,
    /// The second line.
    pub detail: Option<String>,
    /// Shown on the right (a price); a chevron when none and `more`.
    pub value: Option<String>,
    pub more: bool,
    /// A chip beside the label ("Owned").
    pub tag: Option<String>,
    /// A button that does nothing now: drawn dimmed.
    pub disabled: bool,
    /// A bar's fill, 0..1.
    pub fill: f32,
    /// A photo shown small at the row's start (in place of the icon).
    pub thumb: Option<PathBuf>,
}

impl Row {
    pub fn item(icon: Option<char>, label: impl Into<String>) -> Row {
        Row { kind: RowKind::Item, icon, label: label.into(), detail: None, value: None, more: false, tag: None, disabled: false, fill: 0.0, thumb: None }
    }

    pub fn of(kind: RowKind, icon: Option<char>, label: impl Into<String>) -> Row {
        Row { kind, ..Row::item(icon, label) }
    }
}

/// A page: its title, its rows (all of them; the page scrolls to keep the
/// chosen one in view), the chosen row, an optional picture above the
/// rows, an optional notice, and a line at the bottom.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Page {
    pub title: String,
    pub back: bool,
    pub rows: Vec<Row>,
    pub chosen: Option<usize>,
    pub picture: Option<PathBuf>,
    /// A second picture, drawn under the rows (a home's inside).
    pub picture2: Option<PathBuf>,
    /// The picture's caption when the file cannot be read.
    pub no_picture: Option<String>,
    pub notice: Option<String>,
    /// The notice reports a refusal: a marked border (its text says why).
    pub notice_refused: bool,
    pub footer: Option<String>,
    /// The player's money, at the right of the header.
    pub money: Option<String>,
    /// Only the app's icon, in the home screen's empty place
    /// ([`HOME_SLOT`]) with a "Y" badge: the title's home screen around it.
    pub home_icon: bool,
    /// The icon is the chosen one: the title's white ring around it, its
    /// name in the label at the bottom, and the last app's ring taken away
    /// (from a clean picture of the screen, `super::clean`).
    pub home_selected: bool,
    /// While our icon is the chosen one: the title's slot whose ring is
    /// taken away (0..14 row by row; the title's cursor stays there).
    pub ring_off: Option<u8>,
    /// No "Y" mark on the icon (the d-pad reaches it).
    pub no_badge: bool,
    /// The ring around the chosen icon is the title's own (the shop is a
    /// real app in its grid): only the label is ours.
    pub game_ring: bool,
    /// The PandaMart badge before the header's title.
    pub title_mark: bool,
    /// Only a strip at the top of the screen ([`BANNER_UNITS`] tall, over
    /// the title's header): the title's own page stays below it.
    pub banner: bool,
    /// Tabs under the header (none: no tab row), the chosen one marked;
    /// LB and RB at the row's ends say which buttons change it.
    pub tabs: Vec<String>,
    pub tab: usize,
}

/// The screen's width in units: every length below is in these (320 makes
/// the text as large as the title's own apps' on the phone, run 221).
const UNITS: f32 = 320.0;

/// The banner's height in units.
pub const BANNER_UNITS: f32 = 70.0;

/// The home screen's empty place (row 4, column 3 of its 4 x 4 grid) on a
/// 512 x 1024 screen: centre and radius of an app icon there, measured on
/// run 220's dump of the home screen (look220 frame-8081-303): icons 80 px
/// across, columns at x 100 / 206 / 310 / 416, rows at y 372 / 490 / 606 /
/// 724.
pub const HOME_SLOT: (f32, f32, f32) = (310.0, 724.0, 40.0);
/// The "Y" badge on the icon: centre offset and radius.
const BADGE_AT: (f32, f32, f32) = (30.0, -30.0, 14.0);
/// The last app's place (Settings: row 4, column 2), where the title's ring
/// stands while our icon is the chosen one: the box taken from a clean
/// picture.
pub const LAST_APP_BOX: [u32; 4] = [150, 668, 262, 780];
/// The label under the grid that names the chosen app (run 220's dump: a
/// pill centred at 254, 882): the strip drawn anew with our app's name.
pub const LABEL_BOX: [u32; 4] = [80, 844, 432, 922];
/// The app's name in the label.
pub const APP_NAME: &str = "PandaMart";

/// The PandaMart badge's background (looked at over the title's home screen:
/// a green no app next to it uses; `LARP_PHONE_ICON_BG=rrggbb` to try another).
fn badge_colour() -> u32 {
    static C: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *C.get_or_init(|| std::env::var("LARP_PHONE_ICON_BG").ok().and_then(|v| u32::from_str_radix(v.trim_start_matches('#'), 16).ok()).unwrap_or(0x3fae6a))
}

/// The PandaMart badge: a panda face (an original drawing: white face, black
/// ears, eye patches and nose) on a round badge of `bg`, in the title's flat
/// icon style. Drawn straight into RGBA `px` (w x h) at centre (cx, cy),
/// radius r, 4 x 4 samples a pixel, over what is there.
fn panda(px: &mut [[u8; 4]], w: u32, h: u32, cx: f32, cy: f32, r: f32, bg: u32) {
    const BLACK: u32 = 0x1c1c1e;
    const WHITE: u32 = 0xf8f8f6;
    // One sample in badge units (the badge is the unit circle): its colour,
    // or none outside the badge.
    let shade = |u: f32, v: f32| -> Option<u32> {
        if u * u + v * v > 1.0 {
            return None;
        }
        let ell = |x: f32, y: f32, ex: f32, ey: f32, rx: f32, ry: f32, turn: f32| {
            let (s, c) = turn.to_radians().sin_cos();
            let (dx, dy) = (x - ex, y - ey);
            let (a, b) = (dx * c + dy * s, -dx * s + dy * c);
            (a / rx) * (a / rx) + (b / ry) * (b / ry) <= 1.0
        };
        let side = if u < 0.0 { -1.0 } else { 1.0 };
        let au = u.abs();
        if ell(u, v, 0.0, 0.25, 0.105, 0.075, 0.0) {
            return Some(BLACK);
        }
        if ell(au, v, 0.215, -0.02, 0.05, 0.05, 0.0) {
            return Some(WHITE);
        }
        // Eye patches, tilted outward and down.
        if ell(au, v, 0.235, 0.01, 0.15, 0.205, 32.0) {
            return Some(BLACK);
        }
        let _ = side;
        if ell(u, v, 0.0, 0.1, 0.66, 0.57, 0.0) {
            return Some(WHITE);
        }
        if ell(au, v, 0.5, -0.45, 0.24, 0.24, 0.0) {
            return Some(BLACK);
        }
        Some(bg)
    };
    const S: usize = 4;
    let (x0, x1) = ((cx - r - 1.0).floor().max(0.0) as u32, ((cx + r + 1.0).ceil() as u32).min(w.saturating_sub(1)));
    let (y0, y1) = ((cy - r - 1.0).floor().max(0.0) as u32, ((cy + r + 1.0).ceil() as u32).min(h.saturating_sub(1)));
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (mut acc, mut n) = ([0f32; 3], 0usize);
            for sy in 0..S {
                for sx in 0..S {
                    let fx = x as f32 + (sx as f32 + 0.5) / S as f32;
                    let fy = y as f32 + (sy as f32 + 0.5) / S as f32;
                    if let Some(c) = shade((fx - cx) / r, (fy - cy) / r) {
                        acc[0] += (c >> 16 & 0xff) as f32;
                        acc[1] += (c >> 8 & 0xff) as f32;
                        acc[2] += (c & 0xff) as f32;
                        n += 1;
                    }
                }
            }
            if n == 0 {
                continue;
            }
            let cover = n as f32 / (S * S) as f32;
            let p = &mut px[(y * w + x) as usize];
            for i in 0..3 {
                let ours = acc[i] / n as f32;
                p[i] = (ours * cover + f32::from(p[i]) * (1.0 - cover)).round() as u8;
            }
        }
    }
}

/// The centre of the title's home-screen slot `slot` (row by row, four to
/// a row) on a 512 x 1024 screen.
pub fn slot_centre(slot: u8) -> (f32, f32) {
    const COLUMNS: [f32; 4] = [100.0, 206.0, 310.0, 416.0];
    const ROWS: [f32; 4] = [372.0, 490.0, 606.0, 724.0];
    (COLUMNS[usize::from(slot % 4)], ROWS[usize::from(slot / 4).min(3)])
}

/// The ring's room around a slot's icon: from just outside the icon to
/// just outside the ring (run 220: the ring reads white 44-46 px out).
const RING_FROM: f32 = 41.0;
const RING_TO: f32 = 50.0;

/// The parts of a `width` x `height` screen the page covers, as boxes
/// (x0, y0, x1, y1): the whole screen, the banner's strip, or for the
/// home-screen icon one box per pixel row of the icon's circle and its
/// badge's (the title's wallpaper shows around them).
pub fn region(page: &Page, width: u32, height: u32) -> Vec<[u32; 4]> {
    if page.banner {
        let (y0, y1) = banner_rows(width, height);
        return vec![[0, y0, width, y1]];
    }
    if !page.home_icon {
        return vec![[0, 0, width, height]];
    }
    let s = width as f32 / 512.0;
    let (cx, cy, mut r) = (HOME_SLOT.0 * s, HOME_SLOT.1 * s, HOME_SLOT.2 * s);
    let mut boxes = Vec::new();
    if page.home_selected {
        // The ring's room, the last app's place and the label.
        if !page.game_ring {
            r += 8.0 * s;
        }
        let sc = |b: [u32; 4]| {
            let v = b.map(|v| (v as f32 * s) as u32);
            [v[0].min(width), v[1].min(height), v[2].min(width), v[3].min(height)]
        };
        if let Some(slot) = page.ring_off {
            let (x, y) = slot_centre(slot);
            let m = RING_TO + 2.0;
            boxes.push(sc([(x - m) as u32, (y - m) as u32, (x + m) as u32, (y + m) as u32]));
        }
        boxes.push(sc(LABEL_BOX));
    }
    let (bx, by, br) = if page.no_badge { (cx, cy, 0.0) } else { (cx + BADGE_AT.0 * s, cy + BADGE_AT.1 * s, BADGE_AT.2 * s) };
    let top = (by - br).min(cy - r).floor().max(0.0) as u32;
    let bottom = ((cy + r).ceil() as u32).min(height);
    for y in top..bottom {
        let fy = y as f32 + 0.5;
        let mut span: Option<(f32, f32)> = None;
        for (x, yc, rad) in [(cx, cy, r), (bx, by, br)] {
            let dy = (fy - yc).abs();
            if dy < rad {
                let dx = (rad * rad - dy * dy).sqrt();
                span = Some(match span {
                    Some((a, b)) => (a.min(x - dx), b.max(x + dx)),
                    None => (x - dx, x + dx),
                });
            }
        }
        if let Some((a, b)) = span {
            let (x0, x1) = (a.round().max(0.0) as u32, (b.round() as u32).min(width));
            if x1 > x0 {
                boxes.push([x0, y, x1, y + 1]);
            }
        }
    }
    boxes
}

/// The rows of a `width` x `height` screen the banner covers: the top,
/// where the title's apps have their header (a banner at the bottom hid
/// the vehicle list's last, chosen row: run 222).
pub fn banner_rows(width: u32, height: u32) -> (u32, u32) {
    let h = ((BANNER_UNITS * width as f32 / UNITS).round() as u32).min(height);
    (0, h)
}

const BACKGROUND: u32 = 0x16181e;
const HEADER: u32 = 0x22252d;
const CARD: u32 = 0x2b2f38;
const CARD_CHOSEN: u32 = 0x353a45;
const RING: u32 = 0xf2f3f5;
const TEXT: u32 = 0xf2f4f7;
const SOFT: u32 = 0xaeb3bd;
const DIM: u32 = 0x8a909c;
const BADGE: u32 = 0x1c1f26;
const ACCENT: u32 = 0x58d1bf;
const BUTTON: u32 = 0x2f8f80;
const CHIP: u32 = 0x121419;
const NOTICE: u32 = 0x0f1114;

/// The page drawn at `width` x `height`: RGBA rows top to bottom.
pub fn draw(page: &Page, width: u32, height: u32) -> Vec<[u8; 4]> {
    draw_on(page, width, height, None)
}

/// As [`draw`], over `base` (RGBA rows of the same size) where the page
/// leaves the picture as it is (the home-screen icon's surroundings).
pub fn draw_on(page: &Page, width: u32, height: u32, base: Option<&[[u8; 4]]>) -> Vec<[u8; 4]> {
    let mut c = Canvas::new(width, height);
    if let Some(base) = base.filter(|b| b.len() == (width * height) as usize) {
        c.fill_from(base);
    }
    c.based = base.is_some();
    c.paint(page);
    let mut px = c.pixels();
    let s = width as f32 / 512.0;
    if page.home_icon {
        panda(&mut px, width, height, HOME_SLOT.0 * s, HOME_SLOT.1 * s, HOME_SLOT.2 * s, badge_colour());
    } else if page.title_mark && !page.banner {
        // In the header, left of the title (units of UNITS across).
        let u = width as f32 / UNITS;
        panda(&mut px, width, height, 51.0 * u, 27.0 * u, 12.0 * u, badge_colour());
    }
    // The title's ring taken off the slot its cursor stays on: each pixel
    // of the ring's room becomes the picture's pixel just outside it on the
    // same line from the centre (the wallpaper; a ring in an older picture
    // does not reach that far).
    if let (true, Some(slot), Some(base)) = (page.home_icon && page.home_selected, page.ring_off, base.filter(|b| b.len() == (width * height) as usize)) {
        let s = width as f32 / 512.0;
        let (cx, cy) = slot_centre(slot);
        let (cx, cy) = (cx * s, cy * s);
        let (r0, r1) = (RING_FROM * s, RING_TO * s);
        let take = (RING_TO + 1.5) * s;
        let (x0, x1) = ((cx - r1).floor().max(0.0) as u32, ((cx + r1).ceil() as u32).min(width - 1));
        let (y0, y1) = ((cy - r1).floor().max(0.0) as u32, ((cy + r1).ceil() as u32).min(height - 1));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let d = (dx * dx + dy * dy).sqrt();
                if d < r0 || d > r1 || d == 0.0 {
                    continue;
                }
                let (sx, sy) = ((cx + dx / d * take) as i64, (cy + dy / d * take) as i64);
                if sx >= 0 && sy >= 0 && (sx as u32) < width && (sy as u32) < height {
                    // Only what is whiter than the wallpaper there (the ring
                    // and its soft edge; an app's red notice dot stays).
                    let wall = base[(sy as u32 * width + sx as u32) as usize];
                    let here = px[(y * width + x) as usize];
                    let low = |p: [u8; 4]| p[0].min(p[1]).min(p[2]);
                    if low(here) > low(wall).saturating_add(14) {
                        px[(y * width + x) as usize] = wall;
                    }
                }
            }
        }
    }
    px
}

/// A GDI memory picture (32-bit, top-down) the page is drawn into.
struct Canvas {
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    w: i32,
    h: i32,
    /// Pixels per unit.
    u: f32,
    /// The picture began as a given one (the home screen).
    based: bool,
    /// How far text may shrink to fit before an ellipsis (a share).
    shrink: f32,
}

impl Canvas {
    fn new(width: u32, height: u32) -> Canvas {
        let (w, h) = (width.max(1) as i32, height.max(1) as i32);
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        // SAFETY: plain GDI object creation; the bits live as long as the
        // bitmap, which `Drop` deletes after the DC lets go of it.
        unsafe {
            let dc = CreateCompatibleDC(None);
            let bitmap = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0).unwrap_or_default();
            let old = SelectObject(dc, bitmap.into());
            SetBkMode(dc, TRANSPARENT);
            Canvas { dc, bitmap, old, bits: bits.cast(), w, h, u: w as f32 / UNITS, based: false, shrink: 0.78 }
        }
    }

    /// The bitmap takes `base`'s pixels (RGBA, w x h).
    fn fill_from(&mut self, base: &[[u8; 4]]) {
        for (i, p) in base.iter().enumerate() {
            let (x, y) = ((i as i32) % self.w, (i as i32) / self.w);
            if let Some(q) = self.at(x, y) {
                q.copy_from_slice(&[p[2], p[1], p[0], 255]);
            }
        }
    }

    fn px(&self, units: f32) -> i32 {
        (units * self.u).round() as i32
    }

    /// The BGRA bytes of pixel (x, y).
    fn at(&mut self, x: i32, y: i32) -> Option<&mut [u8]> {
        if self.bits.is_null() || x < 0 || y < 0 || x >= self.w || y >= self.h {
            return None;
        }
        let i = ((y * self.w + x) * 4) as usize;
        // SAFETY: inside the bitmap's w x h x 4 bytes.
        Some(unsafe { std::slice::from_raw_parts_mut(self.bits.add(i), 4) })
    }

    /// `rgb` laid over pixel (x, y) by `cover` (0..1).
    fn blend(&mut self, x: i32, y: i32, rgb: u32, cover: f32) {
        if cover <= 0.0 {
            return;
        }
        let c = cover.min(1.0);
        if let Some(p) = self.at(x, y) {
            let src = [(rgb & 0xff) as f32, ((rgb >> 8) & 0xff) as f32, ((rgb >> 16) & 0xff) as f32];
            for k in 0..3 {
                p[k] = (f32::from(p[k]) * (1.0 - c) + src[k] * c).round() as u8;
            }
            p[3] = 255;
        }
    }

    /// A rectangle with corners of radius `r` (pixels), smoothed.
    fn round_rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, r: f32, rgb: u32) {
        let r = r.min((x1 - x0) as f32 / 2.0).min((y1 - y0) as f32 / 2.0).max(0.0);
        for y in y0.max(0)..y1.min(self.h) {
            for x in x0.max(0)..x1.min(self.w) {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let cx = fx.clamp(x0 as f32 + r, x1 as f32 - r);
                let cy = fy.clamp(y0 as f32 + r, y1 as f32 - r);
                let d = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
                self.blend(x, y, rgb, r - d + 0.5);
            }
        }
    }

    /// A ring of `t` pixels along the edge of a rounded rectangle.
    fn round_ring(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, r: f32, t: f32, rgb: u32) {
        for y in y0.max(0)..y1.min(self.h) {
            for x in x0.max(0)..x1.min(self.w) {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let cx = fx.clamp(x0 as f32 + r, x1 as f32 - r);
                let cy = fy.clamp(y0 as f32 + r, y1 as f32 - r);
                let d = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
                // Inside the outer edge and outside the inner one.
                let outer = r - d + 0.5;
                let inner = d - (r - t) + 0.5;
                self.blend(x, y, rgb, outer.min(inner).min(1.0));
            }
        }
    }

    fn circle(&mut self, cx: f32, cy: f32, r: f32, rgb: u32) {
        let (x0, x1) = ((cx - r - 1.0) as i32, (cx + r + 1.0) as i32);
        let (y0, y1) = ((cy - r - 1.0) as i32, (cy + r + 1.0) as i32);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                self.blend(x, y, rgb, r - d + 0.5);
            }
        }
    }

    fn font(&self, units: f32, weight: i32, face: &str) -> HFONT {
        let name: Vec<u16> = face.encode_utf16().chain([0]).collect();
        // SAFETY: a plain font creation; the name lives through the call.
        unsafe {
            CreateFontW(
                -self.px(units),
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_TT_ONLY_PRECIS,
                CLIP_DEFAULT_PRECIS,
                ANTIALIASED_QUALITY,
                0,
                PCWSTR(name.as_ptr()),
            )
        }
    }

    /// The width of `text` in pixels with `font`.
    fn measure(&self, font: HFONT, text: &str) -> i32 {
        let wide: Vec<u16> = text.encode_utf16().collect();
        let mut size = SIZE::default();
        // SAFETY: a live DC and font; `size` is written.
        unsafe {
            let old = SelectObject(self.dc, font.into());
            let _ = GetTextExtentPoint32W(self.dc, &wide, &mut size);
            SelectObject(self.dc, old);
        }
        size.cx
    }

    /// `text` with its top left at (x, y), cut with an ellipsis to `max`
    /// pixels wide. `align`: 0 left, 1 centred on x, 2 right-aligned to x.
    fn text(&mut self, x: i32, y: i32, units: f32, weight: i32, face: &str, rgb: u32, text: &str, max: i32, align: u8) {
        if text.is_empty() {
            return;
        }
        // Smaller (down to 78 %, not under 10 units) before cutting with an
        // ellipsis.
        let least = (units * self.shrink).max(10.0);
        let mut units = units;
        let mut font = self.font(units, weight, face);
        while self.measure(font, text) > max && units - 0.5 >= least {
            // SAFETY: the font made above, let go of before the next.
            unsafe {
                let _ = DeleteObject(font.into());
            }
            units -= 0.5;
            font = self.font(units, weight, face);
        }
        let mut shown = text.to_owned();
        while self.measure(font, &shown) > max && shown.chars().count() > 1 {
            shown.pop();
            while shown.ends_with(' ') {
                shown.pop();
            }
            if !shown.ends_with('\u{2026}') {
                shown.pop();
                shown.push('\u{2026}');
            }
        }
        let width = self.measure(font, &shown);
        let x = match align {
            1 => x - width / 2,
            2 => x - width,
            _ => x,
        };
        let wide: Vec<u16> = shown.encode_utf16().collect();
        // SAFETY: a live DC; the font is let go of and deleted after.
        unsafe {
            let old = SelectObject(self.dc, font.into());
            SetTextColor(self.dc, COLORREF(rgb_to_colorref(rgb)));
            let _ = ExtTextOutW(self.dc, x, y, ETO_OPTIONS(0), None::<*const RECT>, PCWSTR(wide.as_ptr()), wide.len() as u32, None);
            SelectObject(self.dc, old);
            let _ = DeleteObject(font.into());
        }
    }

    /// The picture at `path` scaled to cover the box, its corners rounded.
    fn picture(&mut self, path: &std::path::Path, x0: i32, y0: i32, x1: i32, y1: i32, r: f32) -> bool {
        let (bw, bh) = ((x1 - x0).max(1) as u32, (y1 - y0).max(1) as u32);
        let Some(img) = scaled(path, bw, bh) else { return false };
        for y in y0.max(0)..y1.min(self.h) {
            for x in x0.max(0)..x1.min(self.w) {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let cx = fx.clamp(x0 as f32 + r, x1 as f32 - r);
                let cy = fy.clamp(y0 as f32 + r, y1 as f32 - r);
                let cover = r - ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt() + 0.5;
                let p = img.pixels[((y - y0) as u32 * bw + (x - x0) as u32) as usize];
                self.blend(x, y, u32::from(p[0]) << 16 | u32::from(p[1]) << 8 | u32::from(p[2]), cover);
            }
        }
        true
    }

    fn paint(&mut self, page: &Page) {
        let (w, h) = (self.w, self.h);
        if page.home_icon {
            // The icon as the title's: a round badge with a symbol; the
            // "Y" badge where the title puts its red notice dots. Only the
            // circles are copied (`region`), so what is drawn around them
            // does not show.
            let s = w as f32 / 512.0;
            let (cx, cy, r) = (HOME_SLOT.0 * s, HOME_SLOT.1 * s, HOME_SLOT.2 * s);
            if !self.based {
                self.round_rect(0, 0, w, h, 0.0, BACKGROUND);
            }
            if page.home_selected {
                // The title's ring: white, a few pixels out (the title's
                // own when the shop is in its grid).
                if !page.game_ring {
                    self.round_ring((cx - r - 7.0 * s) as i32, (cy - r - 7.0 * s) as i32, (cx + r + 7.0 * s) as i32, (cy + r + 7.0 * s) as i32, r + 7.0 * s, 3.0 * s, 0xf6f6f6);
                }
                // The label: a dark pill with the app's name.
                let font = self.font(14.0, 400, "Segoe UI");
                let tw = self.measure(font, APP_NAME);
                // SAFETY: the font made just above.
                unsafe {
                    let _ = DeleteObject(font.into());
                }
                let (lx, ly) = (254.0 * s, 882.0 * s);
                let (pw, ph) = (tw as f32 + 36.0 * s, 38.0 * s);
                let (x0, y0, x1, y1) = ((lx - pw / 2.0) as i32, (ly - ph / 2.0) as i32, (lx + pw / 2.0) as i32, (ly + ph / 2.0) as i32);
                self.round_rect(x0, y0, x1, y1, ph / 2.0, 0x2c3036);
                self.round_ring(x0, y0, x1, y1, ph / 2.0, 1.5 * s, 0x6a6f78);
                self.text(lx as i32, (ly - 12.0 * s) as i32, 14.0, 400, "Segoe UI", 0xf0f0f0, APP_NAME, (pw as i32).max(10), 1);
            }
            // (The badge itself: `panda`, after GDI.)
            if !page.no_badge {
                let (bx, by, br) = (cx + BADGE_AT.0 * s, cy + BADGE_AT.1 * s, BADGE_AT.2 * s);
                self.circle(bx, by, br, 0xf2c230);
                self.text(bx as i32, (by - 10.0 * s) as i32, 13.0, 700, "Segoe UI Semibold", 0x1a1a1a, "Y", (2.0 * br) as i32, 1);
            }
            return;
        }
        if page.banner {
            let (y0, y1) = banner_rows(w as u32, h as u32);
            let (y0, y1) = (y0 as i32, y1 as i32);
            self.round_rect(0, y0, w, y1, 0.0, BACKGROUND);
            let margin = self.px(12.0);
            if let Some(row) = page.rows.first() {
                self.row(row, false, margin, y0 + self.px(8.0), w - margin, y1 - self.px(8.0));
            }
            return;
        }
        self.round_rect(0, 0, w, h, 0.0, BACKGROUND);
        // The header: back mark, title in the middle.
        let header = self.px(54.0);
        self.round_rect(0, 0, w, header, 0.0, HEADER);
        if page.back {
            self.text(self.px(16.0), self.px(11.0), 24.0, 400, "Segoe UI", TEXT, "\u{2039}", self.px(30.0), 0);
        }
        self.shrink = 0.66;
        if let Some(m) = &page.money {
            // The title left of the middle, the money on the right.
            let font = self.font(13.0, 600, "Segoe UI Semibold");
            let mw = self.measure(font, m);
            // SAFETY: the font made just above.
            unsafe {
                let _ = DeleteObject(font.into());
            }
            let left = self.px(if page.title_mark { 70.0 } else { 40.0 });
            let title_max = w - left - mw - self.px(26.0);
            self.text(left, self.px(15.0), 17.0, 600, "Segoe UI Semibold", TEXT, &page.title, title_max, 0);
            self.text(w - self.px(14.0), self.px(18.0), 13.0, 600, "Segoe UI Semibold", SOFT, m, mw + 4, 2);
        } else {
            let title_max = w - self.px(100.0);
            self.text(w / 2, self.px(15.0), 17.0, 600, "Segoe UI Semibold", TEXT, &page.title, title_max, 1);
        }
        self.shrink = 0.78;
        let mut y = header + self.px(10.0);
        let margin = self.px(12.0);
        // The tab row: the names spread between "LB" and "RB", the chosen
        // one in the text colour over an accent bar, the others dim.
        if !page.tabs.is_empty() {
            let row_h = self.px(30.0);
            let top = header;
            self.round_rect(0, top, w, top + row_h, 0.0, HEADER);
            // (Run 765: at 11 units with 26 for each hint "Businesses" was cut.)
            let hint = self.px(14.0);
            self.text(self.px(4.0), top + self.px(9.0), 8.5, 600, "Segoe UI Semibold", DIM, "LB", hint, 0);
            self.text(w - self.px(4.0), top + self.px(9.0), 8.5, 600, "Segoe UI Semibold", DIM, "RB", hint, 2);
            let (x0, x1) = (self.px(18.0), w - self.px(18.0));
            // The largest type at which all the names fit with a gap between
            // them; each name's cell as wide as the name, the room left shared.
            let gap = self.px(6.0);
            let mut size = 13.0;
            let mut widths: Vec<i32>;
            loop {
                let font = self.font(size, 600, "Segoe UI Semibold");
                widths = page.tabs.iter().map(|t| self.measure(font, t)).collect();
                // SAFETY: the font made just above.
                unsafe {
                    let _ = DeleteObject(font.into());
                }
                let used: i32 = widths.iter().sum::<i32>() + gap * (page.tabs.len() as i32 - 1);
                if used <= x1 - x0 || size <= 8.0 {
                    break;
                }
                size -= 0.5;
            }
            let spare = ((x1 - x0) - widths.iter().sum::<i32>()).max(0) / page.tabs.len() as i32;
            let mut x = x0;
            for (i, name) in page.tabs.iter().enumerate() {
                let cell = widths[i] + spare;
                let cx = x + cell / 2;
                let chosen = i == page.tab;
                let rgb = if chosen { TEXT } else { DIM };
                self.text(cx, top + self.px(15.0 - size * 0.55), size, 600, "Segoe UI Semibold", rgb, name, cell + gap, 1);
                if chosen {
                    self.round_rect(cx - widths[i] / 2 - self.px(2.0), top + row_h - self.px(3.0), cx + widths[i] / 2 + self.px(2.0), top + row_h, 1.5, ACCENT);
                }
                x += cell;
            }
            y = top + row_h + self.px(10.0);
        }
        // The picture, 16:9, the width of the cards.
        if let Some(path) = &page.picture {
            let ph = ((w - 2 * margin) as f32 * 9.0 / 16.0) as i32;
            self.round_rect(margin, y, w - margin, y + ph, self.px(12.0) as f32, CARD);
            if !self.picture(path, margin, y, w - margin, y + ph, self.px(12.0) as f32) {
                let caption = page.no_picture.clone().unwrap_or_else(|| "No photo yet".into());
                self.text(w / 2, y + ph / 2 - self.px(8.0), 13.0, 400, "Segoe UI", DIM, &caption, w - 4 * margin, 1);
            }
            y += ph + self.px(10.0);
        }
        // The rows: heights, then the first shown so the chosen one is in view.
        let heights: Vec<i32> = page.rows.iter().map(|r| self.row_height(r)).collect();
        let gap = self.px(8.0);
        let bottom = h - self.px(if page.footer.is_some() { 34.0 } else { 12.0 });
        let room = bottom - y;
        let mut first = 0;
        if let Some(chosen) = page.chosen.filter(|&c| c < page.rows.len()) {
            // Scroll down until the chosen row (and a little after) fits.
            loop {
                let used: i32 = heights[first..=chosen].iter().map(|v| v + gap).sum();
                let next = heights.get(chosen + 1).map_or(0, |v| v / 2);
                if used + next <= room || first == chosen {
                    break;
                }
                first += 1;
            }
        }
        for (i, row) in page.rows.iter().enumerate().skip(first) {
            let rh = heights[i];
            if y + rh > bottom {
                break;
            }
            self.row(row, page.chosen == Some(i), margin, y, w - margin, y + rh);
            y += rh + gap;
        }
        // The second picture under the rows, if there is room for it.
        if let Some(path) = &page.picture2 {
            let ph = ((w - 2 * margin) as f32 * 9.0 / 16.0) as i32;
            let y0 = y + self.px(4.0);
            if y0 + ph <= bottom {
                self.round_rect(margin, y0, w - margin, y0 + ph, self.px(12.0) as f32, CARD);
                self.picture(path, margin, y0, w - margin, y0 + ph, self.px(12.0) as f32);
                self.round_rect(margin + self.px(8.0), y0 + self.px(8.0), margin + self.px(64.0), y0 + self.px(28.0), self.px(10.0) as f32, CHIP);
                self.text(margin + self.px(36.0), y0 + self.px(10.0), 12.0, 600, "Segoe UI Semibold", TEXT, "Inside", self.px(54.0), 1);
            }
        }
        if let Some(footer) = &page.footer {
            self.text(w / 2, h - self.px(28.0), 12.0, 400, "Segoe UI", DIM, footer, w - 2 * margin, 1);
        }
        if let Some(notice) = &page.notice {
            // A banner over the top of the page, as the phone's own notices.
            let (x0, x1) = (self.px(10.0), w - self.px(10.0));
            let lines = wrap_words(notice, 44);
            let nh = self.px(22.0 + 18.0 * lines.len().min(4) as f32);
            let y0 = self.px(62.0);
            self.round_rect(x0, y0, x1, y0 + nh, self.px(14.0) as f32, NOTICE);
            let edge = if page.notice_refused { 0xd9a441 } else { 0x2a2e36 };
            self.round_ring(x0, y0, x1, y0 + nh, self.px(14.0) as f32, self.px(1.0).max(1) as f32, edge);
            for (n, line) in lines.iter().take(4).enumerate() {
                self.text(x0 + self.px(14.0), y0 + self.px(10.0 + 18.0 * n as f32), 13.5, 400, "Segoe UI", TEXT, line, x1 - x0 - self.px(28.0), 0);
            }
        }
    }

    fn row_height(&self, row: &Row) -> i32 {
        match row.kind {
            RowKind::Header => self.px(22.0),
            RowKind::Note => self.px(24.0 + 18.0 * wrap_words(row.detail.as_deref().unwrap_or(""), 42).len().max(1) as f32 + if row.label.is_empty() { 0.0 } else { 26.0 }),
            RowKind::Button if row.detail.is_some() => self.px(24.0 + 22.0 + 18.0 * wrap_words(row.detail.as_deref().unwrap_or(""), 40).len().max(1) as f32),
            RowKind::Button => self.px(52.0),
            RowKind::Bar => self.px(54.0),
            RowKind::State => self.px(40.0),
            RowKind::Item if row.detail.is_some() => self.px(64.0),
            RowKind::Item => self.px(52.0),
        }
    }

    fn row(&mut self, row: &Row, chosen: bool, x0: i32, y0: i32, x1: i32, y1: i32) {
        let r = self.px(12.0) as f32;
        let pad = self.px(14.0);
        match row.kind {
            RowKind::Header => {
                self.text(x0 + self.px(4.0), y0 + self.px(4.0), 12.0, 600, "Segoe UI Semibold", DIM, &row.label.to_uppercase(), x1 - x0, 0);
                return;
            }
            RowKind::State => {
                self.round_rect(x0, y0, x1, y1, r, CARD);
                let pad = self.px(14.0);
                let ty = (y0 + y1) / 2 - self.px(10.0);
                self.text(x0 + pad, ty, 14.0, 400, "Segoe UI", SOFT, &row.label, (x1 - x0) * 2 / 3, 0);
                if let Some(v) = &row.value {
                    self.text(x1 - pad, ty, 14.0, 600, "Segoe UI Semibold", TEXT, v, (x1 - x0) / 3, 2);
                }
                return;
            }
            RowKind::Button => {
                // A button is a card like the title's ("Request $385"): the
                // ring says it is chosen; no fill colour of its own.
                self.round_rect(x0, y0, x1, y1, r, if chosen { CARD_CHOSEN } else { CARD });
            }
            RowKind::Bar => {
                self.round_rect(x0, y0, x1, y1, r, CARD);
                let pad = self.px(14.0);
                self.text(x0 + pad, y0 + self.px(7.0), 14.0, 600, "Segoe UI Semibold", TEXT, &row.label, (x1 - x0) / 2, 0);
                if let Some(v) = &row.value {
                    self.text(x1 - pad, y0 + self.px(8.0), 13.0, 400, "Segoe UI", SOFT, v, (x1 - x0) / 2, 2);
                }
                let (bx0, bx1) = (x0 + pad, x1 - pad);
                let (by0, by1) = (y0 + self.px(32.0), y0 + self.px(42.0));
                let br = (by1 - by0) as f32 / 2.0;
                self.round_rect(bx0, by0, bx1, by1, br, BADGE);
                let fx = bx0 + ((bx1 - bx0) as f32 * row.fill.clamp(0.0, 1.0)).round() as i32;
                if fx > bx0 + 2 {
                    self.round_rect(bx0, by0, fx.max(bx0 + (2.0 * br) as i32), by1, br, ACCENT);
                }
                return;
            }
            _ => self.round_rect(x0, y0, x1, y1, r, if chosen { CARD_CHOSEN } else { CARD }),
        }
        if chosen {
            self.round_ring(x0, y0, x1, y1, r, self.px(2.0).max(2) as f32, RING);
        }
        let mut tx = x0 + pad;
        if let Some(path) = &row.thumb {
            // The row's photo, small (16:10, rounded like the cards).
            let th = (y1 - y0) - 2 * self.px(9.0);
            let tw = th * 16 / 10;
            let ty = y0 + self.px(9.0);
            self.round_rect(tx, ty, tx + tw, ty + th, self.px(7.0) as f32, BADGE);
            self.picture(path, tx, ty, tx + tw, ty + th, self.px(7.0) as f32);
            tx += tw + self.px(12.0);
        } else if let Some(icon) = row.icon {
            let d = self.px(36.0) as f32;
            let (cx, cy) = (tx as f32 + d / 2.0, (y0 + y1) as f32 / 2.0);
            self.circle(cx, cy, d / 2.0, BADGE);
            let glyph = icon.to_string();
            self.text(cx as i32, (cy - self.px(13.0) as f32) as i32, 20.0, 400, "Segoe UI Symbol", SOFT, &glyph, d as i32, 1);
            tx += d as i32 + self.px(12.0);
        }
        // The value on the right: a dark chip with the price, or a chevron
        // (a note's chip stands on its first line).
        let mut right = x1 - pad;
        // (A button with a text under it: the chip on its first line too.)
        let tall = row.kind == RowKind::Button && row.detail.is_some();
        let chip_mid = if row.kind == RowKind::Note || tall { y0 + self.px(22.0) } else { (y0 + y1) / 2 };
        if let Some(value) = &row.value {
            let font = self.font(14.0, 600, "Segoe UI Semibold");
            let vw = self.measure(font, value);
            // SAFETY: the font made just above.
            unsafe {
                let _ = DeleteObject(font.into());
            }
            let (cx1, cx0) = (right, right - vw - self.px(20.0));
            let (cy0, cy1) = (chip_mid - self.px(14.0), chip_mid + self.px(14.0));
            self.round_rect(cx0, cy0, cx1, cy1, self.px(14.0) as f32, CHIP);
            self.text((cx0 + cx1) / 2, cy0 + self.px(5.0), 14.0, 600, "Segoe UI Semibold", TEXT, value, vw + 4, 1);
            right = cx0 - self.px(8.0);
        } else if row.more {
            self.text(right, (y0 + y1) / 2 - self.px(14.0), 22.0, 400, "Segoe UI", DIM, "\u{203a}", self.px(20.0), 2);
            right -= self.px(18.0);
        }
        let max = (right - tx).max(self.px(40.0));
        match row.kind {
            RowKind::Note => {
                let mut ty = y0 + self.px(10.0);
                if !row.label.is_empty() {
                    self.text(tx, ty + self.px(2.0), 15.5, 600, "Segoe UI Semibold", TEXT, &row.label, max, 0);
                    ty += self.px(30.0);
                }
                for line in wrap_words(row.detail.as_deref().unwrap_or(""), 42) {
                    self.text(tx, ty, 13.5, 400, "Segoe UI", SOFT, &line, x1 - pad - tx, 0);
                    ty += self.px(18.0);
                }
            }
            _ => {
                let colour = if row.disabled { DIM } else { TEXT };
                let ty = if row.detail.is_some() { y0 + self.px(12.0) } else { (y0 + y1) / 2 - self.px(11.0) };
                // A chip beside the label takes its room first.
                let mut label_max = max;
                if let Some(tag) = &row.tag {
                    let font = self.font(11.5, 600, "Segoe UI Semibold");
                    let tw = self.measure(font, tag) + self.px(14.0);
                    // SAFETY: the font made just above.
                    unsafe {
                        let _ = DeleteObject(font.into());
                    }
                    label_max = (max - tw - self.px(8.0)).max(self.px(40.0));
                    let lfont = self.font(15.5, 600, "Segoe UI Semibold");
                    let lw = self.measure(lfont, &row.label).min(label_max);
                    // SAFETY: as above.
                    unsafe {
                        let _ = DeleteObject(lfont.into());
                    }
                    let cx0 = tx + lw + self.px(8.0);
                    let (cy0, cy1) = (ty + self.px(2.0), ty + self.px(20.0));
                    self.round_rect(cx0, cy0, cx0 + tw, cy1, self.px(9.0) as f32, BUTTON);
                    self.text(cx0 + tw / 2, cy0 + self.px(1.5), 11.5, 600, "Segoe UI Semibold", TEXT, tag, tw, 1);
                }
                self.text(tx, ty, 15.5, 600, "Segoe UI Semibold", colour, &row.label, label_max, 0);
                if let Some(detail) = &row.detail {
                    if tall {
                        // A pack's line of text, wrapped under its name.
                        let mut ly = y0 + self.px(40.0);
                        for line in wrap_words(detail, 40) {
                            self.text(tx, ly, 13.0, 400, "Segoe UI", SOFT, &line, x1 - pad - tx, 0);
                            ly += self.px(18.0);
                        }
                    } else {
                        self.text(tx, y0 + self.px(34.0), 12.5, 400, "Segoe UI", SOFT, detail, max, 0);
                    }
                }
            }
        }
    }

    /// The picture as RGBA, every pixel opaque.
    fn pixels(&mut self) -> Vec<[u8; 4]> {
        // SAFETY: GDI's queued drawing is finished before the bits are read.
        unsafe {
            let _ = GdiFlush();
        }
        let n = (self.w * self.h) as usize;
        let mut out = Vec::with_capacity(n);
        if self.bits.is_null() {
            out.resize(n, [0, 0, 0, 255]);
            return out;
        }
        // SAFETY: the bitmap's n pixels of 4 bytes.
        let bytes = unsafe { std::slice::from_raw_parts(self.bits, n * 4) };
        for p in bytes.chunks_exact(4) {
            out.push([p[2], p[1], p[0], 255]);
        }
        out
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: the objects made in `new`, let go of in order.
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

/// 0xRRGGBB as GDI's 0x00BBGGRR.
fn rgb_to_colorref(rgb: u32) -> u32 {
    ((rgb & 0xff) << 16) | (rgb & 0xff00) | ((rgb >> 16) & 0xff)
}

/// Words of `text` in lines of at most `width` characters.
fn wrap_words(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= width => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_owned()),
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes RGBA pixels as an RGB PNG (for looking at a page by eye).
    fn write_png(path: &std::path::Path, w: u32, h: u32, px: &[[u8; 4]]) {
        fn crc(bytes: &[u8]) -> u32 {
            let mut c = !0u32;
            for &b in bytes {
                c ^= u32::from(b);
                for _ in 0..8 {
                    c = (c >> 1) ^ (0xedb8_8320 & (c & 1).wrapping_neg());
                }
            }
            !c
        }
        fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
            out.extend((data.len() as u32).to_be_bytes());
            let start = out.len();
            out.extend(kind);
            out.extend(data);
            let c = crc(&out[start..]);
            out.extend(c.to_be_bytes());
        }
        let mut raw = Vec::new();
        for y in 0..h as usize {
            raw.push(0);
            for p in &px[y * w as usize..(y + 1) * w as usize] {
                raw.extend_from_slice(&p[..3]);
            }
        }
        let mut z = vec![0u8; zlib_rs::compress_bound(raw.len())];
        let (idat, _) = zlib_rs::compress_slice(&mut z, &raw, zlib_rs::DeflateConfig::new(6));
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        let mut head = Vec::new();
        head.extend(w.to_be_bytes());
        head.extend(h.to_be_bytes());
        head.extend([8, 2, 0, 0, 0]);
        chunk(&mut png, b"IHDR", &head);
        chunk(&mut png, b"IDAT", idat);
        chunk(&mut png, b"IEND", &[]);
        std::fs::write(path, png).unwrap();
    }

    /// `LARP_PHONE_PAGE_OUT=<folder>`: sample pages drawn to PNG files.
    #[test]
    fn sample_pages() {
        let Some(out) = std::env::var_os("LARP_PHONE_PAGE_OUT") else { return };
        let out = std::path::PathBuf::from(out);
        let pictures = std::env::var_os("LARP_SHOP_PICTURES").map(std::path::PathBuf::from).unwrap_or_default();
        let groups = [("Cars", '\u{1F697}', 98), ("Motorcycles & bicycles", '\u{1F3CD}', 16), ("Boats", '\u{1F6A4}', 5), ("Garages", '\u{1F17F}', 21), ("Homes", '\u{1F3E0}', 9)];
        let mut rows: Vec<Row> = groups.iter().map(|(n, i, c)| Row { detail: Some(format!("{c} for sale")), more: true, ..Row::item(Some(*i), *n) }).collect();
        rows.push(Row { detail: Some("A changes it".into()), value: Some("Game's price".into()), ..Row::item(Some('\u{1F4B0}'), "Price") });
        let home = Page { title: "PandaMart".into(), title_mark: true, back: true, chosen: Some(1), money: Some("$1,234,567".into()), rows, ..Page::default() };
        let cars = ["Banshee", "Buffalo", "Carbonizzare", "Cheetah Classic", "Comet S2", "Coquette", "Dominator", "Elegy", "Emerus", "Sultan", "Tempesta"];
        let list = Page {
            title: "Cars".into(),
            back: true,
            chosen: Some(9),
            rows: cars.iter().enumerate().map(|(i, c)| Row { value: Some(format!("${},{:03}", 5 + i * 3, (i * 250) % 1000)), tag: (i == 3).then(|| "Owned".to_owned()), thumb: Some(pictures.join("vehicles").join(["207709b7.png", "66a60ae5.png", "10b20896.png"][i % 3])), ..Row::item(None, *c) }).collect(),
            money: Some("$1,234,567".into()),
            footer: Some("10 / 98".into()),
            ..Page::default()
        };
        let item = Page {
            title: "Sultan".into(),
            back: true,
            chosen: Some(1),
            rows: vec![
                Row { detail: Some("Car. Parked in a free spot of a garage you own; it is in My Vehicles at once and can be requested.".into()), value: Some("$5,400".into()), ..Row::of(RowKind::Note, None, "Cars") },
                Row { tag: None, ..Row::of(RowKind::Button, Some('\u{2714}'), "Buy for $5,400") },
                Row { value: Some("12/40".into()), fill: 0.3, ..Row::of(RowKind::Bar, None, "Supplies") },
                Row { disabled: true, ..Row::of(RowKind::Button, Some('\u{2714}'), "Staff: bought") },
            ],
            picture: Some(pictures.join("vehicles").join("207709b7.png")),
            no_picture: Some("No photo yet".into()),
            ..Page::default()
        };
        let home2 = Page {
            title: "Port Gellhorn Motel Suite".into(),
            back: true,
            chosen: Some(1),
            rows: vec![
                Row { detail: Some("A home of your own: its blip shows on the map; hold Y at its door to go in. This home is yours. Garage spots: 1, vehicles parked: 0.".into()), value: Some("Owned".into()), ..Row::of(RowKind::Note, None, "Homes") },
                Row { disabled: true, ..Row::of(RowKind::Button, Some('\u{2022}'), "Owned") },
            ],
            picture: Some(pictures.join("buildings").join("85e736e9.png")),
            picture2: Some(pictures.join("buildings").join("85e736e9-inside.png")),
            money: Some("$1,234,567".into()),
            ..Page::default()
        };
        let px = draw(&home2, 512, 1024);
        write_png(&out.join("page-home2.png"), 512, 1024, &px);
        // A home's Customize page (shoppacks.rs): packs with their text.
        let packs = Page {
            title: "Customize: Vice Seven Condo".into(),
            back: true,
            chosen: Some(1),
            rows: vec![
                Row { detail: Some("Add to Vice Seven Condo. What you buy is in place at once if you are inside, and stays with the home.".into()), value: Some("2 of 4 installed".into()), ..Row::of(RowKind::Note, None, "Homes") },
                Row { value: Some("$2,500".into()), detail: Some("A shower. Hold Y in it to get clean: 20 minutes pass.".into()), ..Row::of(RowKind::Button, None, "Buy shower") },
                Row { value: Some("$6,000".into()), detail: Some("A treadmill. Press Y at it to run. It takes the kettlebell's corner: buying it takes the kettlebell out.".into()), ..Row::of(RowKind::Button, None, "Buy treadmill") },
                Row { value: Some("Installed".into()), ..Row::of(RowKind::State, None, "Kettlebell") },
                Row { value: Some("Installed".into()), ..Row::of(RowKind::State, None, "25 lb kettlebell") },
            ],
            picture: Some(pictures.join("buildings").join("5c9c70e7.png")),
            money: Some("$1,234,567".into()),
            ..Page::default()
        };
        let px = draw(&packs, 512, 1024);
        write_png(&out.join("page-packs.png"), 512, 1024, &px);
        let bought = Page { notice: Some("Sultan: bought for $5,400 and parked. It is in the phone's My Vehicles list, under Garage.".into()), ..item.clone() };
        let banner = Page {
            rows: vec![Row { detail: Some("Press Y: vehicles and property".into()), value: Some("Y".into()), ..Row::of(RowKind::Button, Some('\u{1F6CD}'), "Shop") }],
            chosen: Some(0),
            banner: true,
            ..Page::default()
        };
        for (name, page) in [("home", &home), ("list", &list), ("item", &item), ("bought", &bought), ("banner", &banner)] {
            let px = draw(page, 512, 1024);
            write_png(&out.join(format!("page-{name}.png")), 512, 1024, &px);
        }
        // The home-screen icon over the title's home screen (run 220's dump,
        // half size: doubled), only the region copied.
        if let Some(home) = std::env::var_os("LARP_PHONE_HOME_DUMP").and_then(|p| std::fs::read(p).ok()).and_then(|b| super::super::png::decode(&b).ok()) {
            let page = Page { home_icon: true, ..Page::default() };
            let px = draw(&page, 512, 1024);
            let mut out_px: Vec<[u8; 4]> = (0..1024u32 * 512).map(|i| {
                let (x, y) = (i % 512, i / 512);
                let p = home.pixels[((y / 2).min(home.height - 1) * home.width + (x / 2).min(home.width - 1)) as usize];
                [p[0], p[1], p[2], 255]
            }).collect();
            for [x0, y0, x1, y1] in region(&page, 512, 1024) {
                for y in y0..y1 {
                    for x in x0..x1 {
                        out_px[(y * 512 + x) as usize] = px[(y * 512 + x) as usize];
                    }
                }
            }
            write_png(&out.join("page-home-icon.png"), 512, 1024, &out_px);
            // Chosen with the d-pad, the title's ring (on slot
            // LARP_PHONE_RING_SLOT, else 0) taken away.
            let ring: u8 = std::env::var("LARP_PHONE_RING_SLOT").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
            let base: Vec<[u8; 4]> = if home.width == 512 {
                home.pixels.iter().map(|p| [p[0], p[1], p[2], 255]).collect()
            } else {
                (0..1024u32 * 512).map(|i| {
                    let (x, y) = (i % 512, i / 512);
                    let p = home.pixels[((y / 2).min(home.height - 1) * home.width + (x / 2).min(home.width - 1)) as usize];
                    [p[0], p[1], p[2], 255]
                }).collect()
            };
            let page = Page { home_icon: true, home_selected: true, ring_off: Some(ring), no_badge: true, ..Page::default() };
            let px = draw_on(&page, 512, 1024, Some(&base));
            let mut out_px = base.clone();
            for [x0, y0, x1, y1] in region(&page, 512, 1024) {
                for y in y0..y1 {
                    for x in x0..x1 {
                        out_px[(y * 512 + x) as usize] = px[(y * 512 + x) as usize];
                    }
                }
            }
            write_png(&out.join("page-home-chosen.png"), 512, 1024, &out_px);
        }
    }
}

/// The picture at `path` read and scaled to cover `w` x `h` (centred),
/// kept for the next drawing (lists draw the same thumbnails again).
fn scaled(path: &std::path::Path, w: u32, h: u32) -> Option<std::sync::Arc<super::png::Image>> {
    use std::collections::HashMap;
    static CACHE: std::sync::Mutex<Option<HashMap<(PathBuf, u32, u32), Option<std::sync::Arc<super::png::Image>>>>> = std::sync::Mutex::new(None);
    let key = (path.to_path_buf(), w, h);
    if let Some(hit) = CACHE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).get(&key) {
        return hit.clone();
    }
    let made = std::fs::read(path).ok().and_then(|bytes| super::png::decode(&bytes).ok()).map(|img| {
        // Cover: the larger scale, centred; each target pixel the average
        // of the source pixels it covers (area), so thumbnails stay sharp
        // without shimmer.
        let s = (w as f32 / img.width as f32).max(h as f32 / img.height as f32);
        let (ox, oy) = ((img.width as f32 * s - w as f32) / 2.0, (img.height as f32 * s - h as f32) / 2.0);
        let mut pixels = Vec::with_capacity((w * h) as usize);
        for y in 0..h {
            for x in 0..w {
                let sx0 = ((x as f32 + ox) / s).floor().max(0.0) as u32;
                let sy0 = ((y as f32 + oy) / s).floor().max(0.0) as u32;
                let sx1 = (((x + 1) as f32 + ox) / s).ceil().min(img.width as f32) as u32;
                let sy1 = (((y + 1) as f32 + oy) / s).ceil().min(img.height as f32) as u32;
                let (mut acc, mut n) = ([0u32; 3], 0u32);
                for sy in sy0.min(img.height - 1)..sy1.max(sy0 + 1).min(img.height) {
                    for sx in sx0.min(img.width - 1)..sx1.max(sx0 + 1).min(img.width) {
                        let p = img.pixels[(sy * img.width + sx) as usize];
                        for k in 0..3 {
                            acc[k] += u32::from(p[k]);
                        }
                        n += 1;
                    }
                }
                let n = n.max(1);
                pixels.push([(acc[0] / n) as u8, (acc[1] / n) as u8, (acc[2] / n) as u8]);
            }
        }
        std::sync::Arc::new(super::png::Image { width: w, height: h, pixels })
    });
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let map = cache.get_or_insert_with(HashMap::new);
    if map.len() > 400 {
        map.clear();
    }
    map.insert(key, made.clone());
    made
}
