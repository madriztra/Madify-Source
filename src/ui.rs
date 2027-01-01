//! Everything visible: toolbar, start page, settings, lists, menus, and dialogs. There are no native Windows
//! widgets here except the address box.
use crate::fx::Glide;
use super::*;

/// Names of the group colors, in the order of `App::GROUP_COLS`.
const GROUP_NAMES: [&str; 6] = ["Merah", "Oranye", "Kuning", "Hijau", "Biru", "Ungu"];

/// `group` marker on the Rename popup that means "create a new profile" instead of renaming a group.
const PROFILE_NEW: u8 = 255;
pub(super) const FOLDER_NEW: u8 = 254;
const AWAKE_NEW: u8 = 252;
/// Add one of the user's own search engines, or edit it when `search_for` is set.
pub(super) const SEARCH_NEW: u8 = 250;
const SEARCH_MAX: usize = 20;
/// Add a site to the list the ad blocker goes by.
const BLOCK_NEW: u8 = 249;
/// The most sites allowed on the list that is never put to sleep.
pub(super) const AWAKE_MAX: usize = 100;
/// Width of the button that removes a suggestion of the address box.
pub(super) const DROP: i32 = 40;
pub(super) const FOLDER_NAME: u8 = 253;
pub(super) const MARK_NAME: u8 = 251;
/// This much of a folder shows in its menu; the rest is on the Bookmarks page.
const FOLDER_SHOW: usize = 14;

/// Themes: name, both ends of the gradient, and the color that tints bars, cards, and background.
pub const THEMES: [(&str, u32, u32, u32); 12] = [
    ("Api", 0xe02a55, 0xffa63a, 0x7a55b0),
    ("Ungu", 0x7b3cff, 0xff6ac8, 0x7b3cff),
    ("Laut", 0x2468ff, 0x2ee6d0, 0x2468d0),
    ("Hutan", 0x12996a, 0xb6e34a, 0x1a9a62),
    ("Emas", 0xb4631a, 0xffdc80, 0xb88020),
    ("Mawar", 0xff2f74, 0xffa9a0, 0xe03a78),
    ("Es", 0x1c8fd6, 0x9be8ff, 0x4aa8d8),
    ("Neon", 0xff2bd6, 0x22e0ff, 0x9a2be8),
    ("Senja", 0xf0562a, 0x9a4dff, 0xc84a60),
    ("Matcha", 0x5a8f3c, 0xd9e8a0, 0x7a9a4a),
    ("Kopi", 0x7a4a2c, 0xe0b083, 0x9a5f38),
    ("Grafit", 0x5a6472, 0xb9c2cf, 0x78828f),
];

/// Encrypted DNS servers (DoH): name, description, address. The first is the system default, the last a custom
/// address.
pub const DNS: [(&str, &str, &str); 8] = [
    ("Sistem", "Ikut pengaturan Windows", ""),
    ("Google", "8.8.8.8", "https://dns.google/dns-query"),
    ("Cloudflare", "1.1.1.1", "https://cloudflare-dns.com/dns-query"),
    ("Quad9", "Blokir situs berbahaya", "https://dns.quad9.net/dns-query"),
    ("AdGuard", "Blokir iklan", "https://dns.adguard-dns.com/dns-query"),
    ("OpenDNS", "208.67.222.222", "https://doh.opendns.com/dns-query"),
    ("CleanBrowsing", "Aman untuk keluarga", "https://doh.cleanbrowsing.org/doh/family-filter/"),
    ("Alamat sendiri", "", ""),
];

/// Sections of the settings: name, description, icon, and the title of the group that starts there.
const SECTIONS: [(&str, &str, &str, &str); 10] = [
    ("Umum", "Bahasa, pencarian, dan browser default", "\u{E713}", "Sehari-hari"),
    ("Tampilan", "Tema, wallpaper, dan bentuk jendela", "\u{E790}", ""),
    ("Tab", "Susunan tab, tab yang tidur, dan Tab Bara", "\u{E737}", ""),
    ("Unduhan", "Tempat berkas disimpan", "\u{E896}", ""),
    ("Privasi", "Iklan, pelacak, dan jejak", "\u{EA18}", "Perlindungan"),
    ("DNS", "Server alamat yang dipakai Madify", "\u{E774}", ""),
    ("Performa", "Memori, cache, dan akselerasi", "\u{EC4A}", "Lainnya"),
    ("Pintasan", "Semua tombol cepat", "\u{E765}", ""),
    ("Akun dan data", "Profil, impor, dan ekspor", "\u{E77B}", ""),
    ("Tentang", "Versi dan mesin", "\u{E946}", ""),
];
const GENERAL: usize = 0;
pub(super) const LOOK: usize = 1;
const TABS: usize = 2;
const LOADS_SEC: usize = 3;
pub(super) const PRIVACY: usize = 4;
pub(super) const DNS_SEC: usize = 5;
const SPEED: usize = 6;
const KEYS: usize = 7;
const ACCOUNT: usize = 8;

/// Where the next setting is drawn, and what is searched for.
#[derive(Default)]
struct Flow {
    x: i32,
    y: i32,
    w: i32,
    /// Nothing has been drawn yet.
    first: bool,
    /// Lowercase words that a setting must contain; empty when nothing is searched for.
    words: Vec<String>,
    /// Section and group being drawn. Both count as part of every setting in them.
    place: String,
    sub: String,
    /// Title waiting for its first setting.
    head: Option<String>,
    /// More words that find the next setting.
    also: &'static str,
    found: usize,
}

// Setting keys carried by Hit::Set.
const WALL: u8 = 0;
const PLAIN: &str = "polos";
/// Places in the wallpaper gallery after the built-in themes.
const OWN_TILE: usize = scene::NAMES.len();
const PLAIN_TILE: usize = OWN_TILE + 1;
const ACCENT: u8 = 1;
const MODE: u8 = 2;
const SLEEP: u8 = 3;
const DISCARD: u8 = 4;
pub(super) const ENGINE: u8 = 5;
const TOGGLE: u8 = 6;
const BUTTON: u8 = 7;
/// Toolbar buttons that can be hidden: icon and name. `Settings::tools` depends on this order, so do not change it.
pub(super) const TOOLS: [(&str, &str); 12] = [
    ("\u{E72A}", "Maju"), ("\u{E72C}", "Muat ulang"), ("\u{E80F}", "Home page"), ("\u{F2B7}", "Terjemahkan halaman"), ("\u{E734}", "Simpan bookmark"),
    ("\u{ECAD}", "Pemakaian memori"), ("\u{EA86}", "Ekstensi"), ("\u{E81C}", "Riwayat"), ("\u{E8A4}", "Halaman bookmark"), ("\u{E896}", "Unduhan"),
    ("\u{E71B}", "Salin alamat"), ("\u{E714}", "Unduh media"),
];
/// Parts of the start page that can be hidden. `Settings::home` depends on this order, so do not change it.
const HOMES: [(&str, &str); 5] = [("\u{E823}", "Jam"), ("\u{E916}", "Format 12 jam"), ("\u{E77B}", "Sapaan dan tanggal"), ("\u{E734}", "Bookmark"), ("\u{E700}", "Tombol di bawah")];
const CLOCK: usize = 0;
const HALF: usize = 1;
const HELLO: usize = 2;
const TILES: usize = 3;
const CHIPS: usize = 4;
const FORWARD: usize = 0;
const RELOAD: usize = 1;
const HOME: usize = 2;
const TRANSLATE: usize = 3;
const STAR: usize = 4;
const METER: usize = 5;
pub(super) const EXTS: usize = 6;
pub(super) const HISTORY: usize = 7;
pub(super) const MARKS: usize = 8;
const LOADS: usize = 9;
/// Shown unless its bit is set, so that it also appears for people who chose their buttons earlier.
const MEDIA: usize = 11;
/// Special number for restoring the default choices.
pub(super) const LINK: usize = 10;
pub(super) const TOOL_RESET: u8 = 99;
const LIMIT: u8 = 8;
const BURN: u8 = 9;
pub(super) const LANG: u8 = 10;
const DNSKEY: u8 = 11;
/// Remove one site from the list that is never put to sleep.
const UNWAKE: u8 = 12;
/// Use, edit, or remove one of the user's own search engines.
const OWN_USE: u8 = 14;
const OWN_EDIT: u8 = 15;
const OWN_DROP: u8 = 16;
/// Change one keyboard shortcut; the number is its place in `keys::ACTS`.
const KEY: u8 = 17;

/// Size of the interface.
const SCALE: u8 = 13;
/// How the vertical tabs open.
const SIDE: u8 = 18;
/// Where ads are blocked, and removing one site from that list.
const BLOCK_AT: u8 = 19;
const UNBLOCK: u8 = 20;
/// Take back the permission of a site whose certificate is not valid.
const UNCERT: u8 = 21;

const SCALES: [u32; 5] = [90, 100, 110, 125, 150];
const SLEEPS: [u64; 4] = [15, 30, 60, 300];
const DISCARDS: [u64; 4] = [0, 5, 15, 30];
const LIMITS: [u64; 4] = [0, 500, 800, 1500];
const BURNS: [u64; 4] = [5, 10, 30, 60];

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Row,
    /// The gradient ribbon at the top of the main menu.
    Banner,
    /// A row of the main menu, lower than the rows of other menus.
    Slim,
    /// Two of these share a row. The shortcut appears at the bottom of the menu while one is selected.
    Half,
    /// An entry that cannot be used right now.
    Off,
    /// Zoom buttons; consecutive ones share a row and do not close the menu.
    Zoom,
    /// The bottom line of the main menu: memory use first, then icons whose name takes its place when selected.
    Foot,
}

/// Icon, shortcut, and Madify's own wording (or none) for an entry of the page's right-click menu.
fn page_look(name: &str) -> (&'static str, &'static str, &'static str) {
    match name {
        "back" => ("\u{E72B}", "", ""),
        "forward" => ("\u{E72A}", "", ""),
        "reload" => ("\u{E72C}", "", ""),
        "saveAs" => ("\u{E74E}", "", ""),
        "print" => ("\u{E749}", "Ctrl+P", ""),
        "copy" => ("\u{E8C8}", "Ctrl+C", ""),
        "cut" => ("\u{E8C6}", "Ctrl+X", ""),
        "paste" => ("\u{E77F}", "Ctrl+V", ""),
        "pasteAndMatchStyle" => ("\u{E77F}", "Ctrl+Shift+V", ""),
        "undo" => ("\u{E7A7}", "Ctrl+Z", ""),
        "redo" => ("\u{E7A6}", "Ctrl+Y", ""),
        "selectAll" => ("\u{E8B3}", "Ctrl+A", ""),
        "copyLinkLocation" => ("\u{E71B}", "", "Salin alamat"),
        "saveLinkAs" => ("\u{E896}", "", ""),
        "saveImageAs" | "saveMediaAs" => ("\u{E74E}", "", ""),
        "copyImage" | "copyVideoFrame" => ("\u{E8C8}", "", ""),
        "copyImageLocation" => ("\u{E71B}", "", ""),
        "inspectElement" => ("\u{E943}", "Ctrl+Shift+I", ""),
        "emoji" => ("\u{E76E}", "Win+.", ""),
        _ => ("", "", ""),
    }
}

pub struct Item {
    look: Look,
    glyph: &'static str,
    text: String,
    key: String,
    on: bool,
    ev: Option<Ev>,
}

enum Kind {
    Menu(Vec<Item>),
    /// Text, label of the main button, action, and whether there is a Cancel button.
    Ask(String, &'static str, Option<Ev>, bool),
    /// Dialog for adding a bookmark by hand, with two input boxes.
    AddMark { title: HWND, url: HWND },
    /// Dialog that waits for a new shortcut: the place in `keys::ACTS`, the chord so far, and why the last one
    /// was refused.
    Keys { act: usize, chord: u32, note: String },
    /// Dialog for renaming a tab group, with one input box.
    Rename { edit: HWND, group: u8 },
}

pub struct Pop {
    kind: Kind,
    sel: i32,
    tag: u8,
    w: i32,
    h: i32,
    /// DPI and fonts for a menu that would otherwise be taller than the screen.
    small: Option<(i32, Fonts)>,
}

pub fn lerp(a: u32, b: u32, t: f32) -> u32 {
    let f = |s: u32| {
        let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
        ((x + (y - x) * t.clamp(0.0, 1.0)) as u32) << s
    };
    f(16) | f(8) | f(0)
}

pub(super) const fn op(c: u32) -> u32 {
    0xff00_0000 | c
}

pub(super) fn inset(r: &RECT, d: i32) -> RECT {
    RECT { left: r.left + d, top: r.top + d, right: r.right - d, bottom: r.bottom - d }
}

pub(super) const TOGGLES: usize = 21;

/// Every switch in the settings, in the order of the numbers used by `toggle_row`.
pub(super) fn toggles(s: &Settings) -> [bool; TOGGLES] {
    [
        s.adblock, s.bookmark_bar, s.restore, s.live_wall, s.updates, s.side_tabs, s.ram_cache, s.drive_sync, s.bar_home, s.side_slim, s.compact, s.mark_icons,
        s.no_autoplay, s.ask_dl, !s.no_gpu, s.web_dark, s.plain_icons, !s.no_notes, !s.no_complete, !s.no_line, s.bar_fixed,
    ]
}

impl App {
    pub(super) fn grad(&self) -> (u32, u32) {
        let a = THEMES[self.set.accent.min(THEMES.len() - 1)];
        (op(a.1), op(a.2))
    }
    /// Plain accent color for text and icons.
    pub(super) fn ac(&self) -> u32 {
        let (a, b) = self.grad();
        lerp(a & 0xffffff, b & 0xffffff, if self.dark { 0.7 } else { 0.15 })
    }
    /// The first theme color, dark enough for white on top of it.
    pub(super) fn deep(&self) -> u32 {
        lerp(self.grad().0 & 0xffffff, 0, 0.18)
    }
    pub(super) fn glow(&self, h: Hit) -> f32 {
        self.anim.get(&h).copied().unwrap_or(0.0)
    }

    // ---- animation ----

    fn toggles(&self) -> [bool; TOGGLES] {
        toggles(&self.set)
    }

    pub(super) fn moving(&self) -> bool {
        !self.minimized && (self.easing() || self.intro.is_some() || self.tabs.iter().any(|t| t.loading))
    }
    /// A button or switch is changing.
    pub(super) fn easing(&self) -> bool {
        self.intro_moving()
            || self.hover.is_some_and(|h| self.glow(h) < 1.0)
            || self.anim.keys().any(|h| Some(*h) != self.hover)
            || self.toggles().iter().zip(self.tog).any(|(t, v)| v != *t as u8 as f32)
            || self.glides.moving()
    }

    /// The value to draw now; starts the animation timer when it still has to move.
    fn glide(&mut self, key: Glide, to: i32, from: i32) -> i32 {
        let (v, moving) = self.glides.to(key, to as f32, from as f32);
        if moving && (self.anim_ms == 0 || self.anim_ms > 20) {
            post(Ev::Anim);
        }
        v.round() as i32
    }

    /// One animation step. The timer only runs while something moves.
    pub(super) fn step(&mut self) {
        if let Some(h) = self.hover {
            self.anim.entry(h).or_insert(0.0);
        }
        let hover = self.hover;
        self.anim.retain(|h, v| {
            let to = if Some(*h) == hover { 1.0 } else { 0.0 };
            *v += (to - *v) * 0.34;
            if (to - *v).abs() < 0.03 {
                *v = to;
            }
            *v > 0.0
        });
        let on = self.toggles();
        for (v, t) in self.tog.iter_mut().zip(on) {
            let to = t as u8 as f32;
            *v += (to - *v) * 0.30;
            if (to - *v).abs() < 0.03 {
                *v = to;
            }
        }
        self.glides.step();
        // By the clock, not by the frame: a late frame then does not slow the loading line down.
        static START: std::sync::LazyLock<Instant> = std::sync::LazyLock::new(Instant::now);
        self.spin = (START.elapsed().as_secs_f32() * 420.0) % 360.0;
    }

    // ---- components ----

    /// Width of the toolbar. With vertical tabs, the window buttons and a gap for dragging are on this row too.
    fn bar_w(&self, w: i32) -> i32 {
        if self.set.side_tabs { w - self.b(138 + 32) } else { w }
    }

    /// Whether this toolbar button was chosen to be visible.
    pub(super) fn tool(&self, i: usize) -> bool {
        (self.set.tools & 1 << i != 0) != (i == MEDIA)
    }
    /// Whether this part of the start page was chosen to be visible.
    fn part(&self, i: usize) -> bool {
        self.set.home & 1 << i != 0
    }
    /// Additional buttons on the right. Narrow windows keep as many as fit beside a usable address box.
    fn extra_tools(&self, w: i32) -> Vec<usize> {
        let mut v: Vec<usize> = [LINK, HISTORY, MARKS, LOADS].into_iter().filter(|i| self.tool(*i)).collect();
        if w < self.b(760) {
            let meter = if self.tool(METER) { self.b(108) } else { 0 };
            let free = w - self.omni_x() - self.b(44 + 10 + 200) - meter - self.dl_pill_w(w) - self.ext_w();
            let n = (free.max(0) / self.b(37)) as usize;
            v.drain(..v.len().saturating_sub(n)); // the last ones are used the most
        }
        v
    }
    /// Left edge of the address box.
    fn omni_x(&self) -> i32 {
        let left = [FORWARD, RELOAD, HOME].into_iter().filter(|i| self.tool(*i)).count() as i32;
        self.b(55 + 37 * (left + self.set.side_tabs as i32))
    }
    /// Width of the toolbar's right end: menu, additional buttons, and memory meter.
    fn tail_w(&self, w: i32) -> i32 {
        self.b(44) + self.extra_tools(w).len() as i32 * self.b(37) + if self.tool(METER) { self.b(108) } else { 0 }
    }
    /// Whether the address bar shows the media button.
    fn has_media(&self) -> bool {
        let t = &self.tabs[self.active];
        t.page == Page::Web && self.tool(MEDIA) && !t.media.is_empty()
    }
    /// Width of the space for icons at the right end of the address box.
    pub(super) fn omni_icons(&self) -> i32 {
        let web = self.tabs[self.active].page == Page::Web;
        let n = (web && self.tool(TRANSLATE)) as i32 + (web && !self.private && self.tool(STAR)) as i32 + (web && self.tabs[self.active].readable) as i32 + self.has_media() as i32;
        self.b(8 + 30 * n)
    }

    pub(super) fn omni_rect(&self, w: i32) -> RECT {
        let x = self.omni_x();
        let w = self.bar_w(w);
        rect(x, self.tool_y(), (w - x - self.tail_w(w) - self.b(10) - self.dl_pill_w(w) - self.ext_w()).max(self.b(60)), self.b(34))
    }

    /// Fire Meter: the color of its flame follows the memory use.
    /// Color of the memory flame: green while there is room, red near the limit.
    fn flame(&self) -> u32 {
        let heat = self.heat();
        let hot = if heat > 0.5 { lerp(0xffa63a, 0xff3b4e, heat * 2.0 - 1.0) } else { lerp(0x3cc98a, 0xffa63a, heat * 2.0) };
        // Bright flames disappear on a light bar.
        if self.dark { hot } else { lerp(hot, 0, 0.45) }
    }

    fn paint_meter(&mut self, c: &Canvas, m: RECT) {
        let (k, dpi) = (self.col(), self.dpi);
        let s = move |v: i32| v * dpi / 96;
        let g = self.glow(Hit::Meter);
        if g > 0.0 {
            c.round(&m, s(16), ((g * 255.0) as u32) << 24 | k.hover);
        }
        let d = rect(m.left + s(7), m.top + s(6), s(20), s(20));
        c.text("\u{ECAD}", &d, &self.fonts.icon, self.flame(), CENTER);
        let label = match &self.doused {
            Some((_, Some(mb), _)) if *mb > 0 => format!("−{mb} MB"),
            Some((_, Some(_), _)) => tr("Sudah hemat").into(),
            Some(_) => tr("Padam…").into(),
            None => format!("{} MB", self.mem_total()),
        };
        c.text(&label, &rect(m.left + s(32), m.top, s(64), s(32)), &self.fonts.small, k.text, LEFT);
        self.hits.push((m, Hit::Meter));
    }

    pub(super) fn button(&mut self, c: &Canvas, r: RECT, glyph: &str, h: Hit, enabled: bool, color: Option<u32>) {
        let k = self.col();
        if enabled {
            let g = self.glow(h);
            if g > 0.0 {
                let press = if self.pressed == Some(h) { self.s(2) } else { 0 };
                c.round(&inset(&r, press), self.s(11), ((g * 255.0) as u32) << 24 | k.hover);
            }
            self.hits.push((r, h));
        }
        let fg = if enabled { lerp(color.unwrap_or(k.text), self.ac(), self.glow(h) * 0.55) } else { lerp(k.bar, k.dim, 0.45) };
        c.text(glyph, &r, &self.fonts.icon, fg, CENTER);
    }

    /// Icon of one pinned extension on the toolbar: a background when hovered, then its real icon.
    pub(super) fn paint_ext_pin(&mut self, c: &Canvas, r: RECT, i: usize, on: bool) {
        let k = self.col();
        let hit = Hit::Ext(i, super::ext::OPEN);
        let g = self.glow(hit);
        if g > 0.0 {
            let press = if self.pressed == Some(hit) { self.s(2) } else { 0 };
            c.round(&inset(&r, press), self.s(11), ((g * 255.0) as u32) << 24 | k.hover);
        }
        self.hits.push((r, hit));
        let cy = (r.top + r.bottom) / 2;
        let d = self.s(20);
        let ir = rect(r.left + (r.right - r.left - d) / 2, cy - d / 2, d, d);
        match self.ext_icon(i) {
            Some(m) => c.image_round(m, &ir, self.s(5)),
            None => c.text("\u{EA86}", &r, &self.fonts.icon, if on { k.text } else { k.dim }, CENTER),
        }
        // Disabled extensions look dimmed.
        if !on {
            c.round(&ir, self.s(5), 0x9e << 24 | (k.bar & 0xffffff));
        }
    }

    /// Pill button. `main` uses the accent gradient.
    pub(super) fn pill(&mut self, c: &Canvas, r: RECT, glyph: &str, text: &str, h: Hit, main: bool) {
        let text = tr(text);
        let k = self.col();
        let g = self.glow(h);
        let (a, b) = self.grad();
        let rad = self.s(10);
        let r = if self.pressed == Some(h) { inset(&r, self.s(1)) } else { r };
        if main {
            if g > 0.0 {
                let e = self.s(3);
                c.round2(&inset(&r, -e), rad + e, ((g * 70.0) as u32) << 24 | a & 0xffffff, ((g * 70.0) as u32) << 24 | b & 0xffffff);
            }
            c.round2(&r, rad, a, b);
        } else {
            c.round(&r, rad, op(lerp(k.hover, self.ac(), g * 0.35)));
            c.round(&inset(&r, 1), rad, op(lerp(lerp(k.field, k.hover, 0.5), k.hover, g)));
        }
        let fg = if main { 0xffffff } else { k.text };
        let tw = c.text_width(text, &self.fonts.semi);
        let gw = if glyph.is_empty() { 0 } else { self.s(24) };
        let x = (r.left + r.right - tw - gw) / 2;
        if gw > 0 {
            c.text(glyph, &rect(x, r.top, self.s(16), r.bottom - r.top), &self.fonts.icon, fg, CENTER);
        }
        c.text(text, &rect(x + gw, r.top, tw + self.s(4), r.bottom - r.top), &self.fonts.semi, fg, LEFT);
        self.hits.push((r, h));
    }

    pub(super) fn toggle(&self, c: &Canvas, right: i32, cy: i32, i: usize) {
        let k = self.col();
        let (s, v) = (|n: i32| self.s(n), self.tog[i]);
        let r = rect(right - s(46), cy - s(13), s(46), s(26));
        c.round(&r, s(13), op(lerp(k.hover, k.dim, 0.35)));
        c.round(&r, s(13), ((v * 255.0) as u32) << 24 | self.deep());
        let x = r.left + s(3) + (s(20) as f32 * v) as i32;
        c.round(&rect(x, r.top + s(4), s(20), s(20)), s(10), 0x33000000);
        c.round(&rect(x, r.top + s(3), s(20), s(20)), s(10), 0xffff_ffff);
    }

    /// Segmented choice. Returns its left edge.
    pub(super) fn segments(&mut self, c: &Canvas, right: i32, cy: i32, labels: &[&str], sel: usize, key: u8) -> i32 {
        self.segments_from(c, right, cy, labels, sel, key, 0)
    }

    /// One line of a longer choice, `from` = the number of its first option.
    #[allow(clippy::too_many_arguments)]
    fn segments_from(&mut self, c: &Canvas, right: i32, cy: i32, labels: &[&str], sel: usize, key: u8, from: usize) -> i32 {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let ws: Vec<i32> = labels.iter().map(|l| c.text_width(tr(l), &self.fonts.semi) + s(26)).collect();
        let total: i32 = ws.iter().sum::<i32>() + s(8);
        let r = rect(right - total, cy - s(18), total, s(36));
        c.round(&r, s(11), op(if self.flat.get() { lerp(k.page, k.field, 0.6) } else { k.page }));
        let mut x = r.left + s(4);
        for (i, l) in labels.iter().enumerate() {
            let h = Hit::Set(key, (from + i) as u8);
            let p = rect(x, r.top + s(4), ws[i], s(28));
            let g = self.glow(h);
            let on = from + i == sel;
            if on {
                c.round(&p, s(8), op(k.hover));
            } else if g > 0.0 {
                c.round(&p, s(8), ((g * 110.0) as u32) << 24 | k.hover);
            }
            c.text(tr(l), &p, &self.fonts.semi, if on { k.text } else { lerp(k.dim, k.text, g) }, CENTER);
            self.hits.push((p, h));
            x += ws[i];
        }
        r.left
    }

    pub(super) fn card(&self, c: &Canvas, r: &RECT, g: f32) {
        let k = self.col();
        c.round(r, self.s(16), op(lerp(k.hover, self.ac(), g * 0.4)));
        c.round(&inset(r, 1), self.s(15), op(lerp(k.field, k.hover, g * 0.35)));
    }

    /// An icon in a rounded box with a translucent accent color.
    pub(super) fn chip(&self, c: &Canvas, x: i32, cy: i32, d: i32, glyph: &str) {
        let (a, b) = self.grad();
        let r = rect(x, cy - d / 2, d, d);
        c.round2(&r, d / 3, 0x38 << 24 | a & 0xffffff, 0x38 << 24 | b & 0xffffff);
        c.text(glyph, &r, &self.fonts.icon, self.ac(), CENTER);
    }

    /// A settings row: title and description. `end` = right limit of the text. Rows that touch share one card, with
    /// a thin line between them.
    pub(super) fn row_card(&self, c: &Canvas, r: RECT, title: &str, sub: &str, end: i32, g: f32) {
        let k = self.col();
        let s = |v: i32| self.s(v);
        let (rad, w) = (s(16), r.right - r.left);
        if self.flat.get() {
            // In the settings: straight on the page, with a thin line between rows that touch.
            if self.last_row.replace((r.bottom, 0)).0 == r.top {
                c.fill(&rect(r.left + s(18), r.top, w - s(36), 1), k.hover);
            }
            if g > 0.0 {
                c.round(&inset(&r, s(2)), s(12), ((g * 150.0) as u32) << 24 | k.field);
            }
            let (cy, l) = ((r.top + r.bottom) / 2, r.left + s(18));
            c.text(tr(title), &RECT { left: l, top: cy - s(21), right: end - s(12), bottom: cy + s(1) }, &self.fonts.bold, k.text, LEFT);
            c.text(tr(sub), &RECT { left: l, top: cy, right: end - s(12), bottom: cy + s(20) }, &self.fonts.small, k.dim, LEFT);
            return;
        }
        let color = lerp(k.field, k.hover, g * 0.35);
        c.round(&r, rad, op(k.hover));
        c.round(&inset(&r, 1), rad - 1, op(color));
        let (bottom, above) = self.last_row.replace((r.bottom, color));
        if bottom == r.top {
            // Square off the corners where the two rows meet.
            for (y, h, col) in [(r.top - rad, rad, above), (r.top, rad, color)] {
                c.fill(&rect(r.left, y, 1, h), k.hover);
                c.fill(&rect(r.right - 1, y, 1, h), k.hover);
                c.fill(&rect(r.left + 1, y, rad, h), col);
                c.fill(&rect(r.right - 1 - rad, y, rad, h), col);
            }
            c.fill(&rect(r.left + 1, r.top - 1, w - 2, 1), above);
            c.fill(&rect(r.left + 1, r.top, w - 2, 1), color);
            c.fill(&rect(r.left + s(18), r.top, w - s(36), 1), k.hover);
        }
        let cy = (r.top + r.bottom) / 2;
        let l = r.left + s(20);
        c.text(tr(title), &RECT { left: l, top: cy - s(21), right: end - s(12), bottom: cy + s(1) }, &self.fonts.bold, k.text, LEFT);
        c.text(tr(sub), &RECT { left: l, top: cy, right: end - s(12), bottom: cy + s(20) }, &self.fonts.small, k.dim, LEFT);
    }

    pub(super) fn badge(&self, c: &Canvas, url: &str, title: &str, x: i32, y: i32, d: i32, icon: Option<&Rc<Image>>) {
        let r = rect(x, y, d, d);
        if let Some(i) = icon {
            if i.is_black() {
                c.round(&inset(&r, -(d / 12).max(1)), d / 4, op(0xf2f0f6));
            }
            c.image(i, &r);
            return;
        }
        let sum: usize = host_of(url).bytes().map(usize::from).sum();
        let (_, a, b, _) = THEMES[sum % THEMES.len()];
        c.round2(&r, d / 3, op(a), op(lerp(a, b, 0.6)));
        let ch: String = title.chars().find(|c| c.is_alphanumeric()).unwrap_or('?').to_uppercase().collect();
        c.text(&ch, &r, if d > self.s(24) { &self.fonts.bold } else { &self.fonts.small }, 0xffffff, CENTER);
    }

    /// Width of one item on the bookmarks bar, including the gap to the next one.
    fn mark_w(&self, c: &Canvas, e: &Entry) -> i32 {
        let name = match *e {
            Entry::Folder(i, _) => store::child(&self.marks[i].folder, "").unwrap_or_default(),
            Entry::Mark(_) if self.set.mark_icons => return self.s(32 + 4),
            Entry::Mark(i) => &self.marks[i].title,
            Entry::Up => return 0,
        };
        (c.text_width(name, &self.fonts.small) + self.s(40)).min(self.s(180)) + self.s(4)
    }

    /// Site logo, or a folder symbol.
    fn mark_badge(&self, c: &Canvas, e: Entry, x: i32, y: i32, d: i32) {
        match e {
            Entry::Mark(i) => {
                let m = &self.marks[i];
                self.badge(c, &m.url, &m.title, x, y, d, self.logo(logo_key(&m.url)).as_ref());
            }
            _ => {
                let (ga, gb) = self.grad();
                let r = rect(x, y, d, d);
                c.round2(&r, d / 3, ga, gb);
                // The symbol is drawn here so that it stays sharp at every size.
                let u = |n: i32| (d * n + 15) / 30;
                if e == Entry::Up {
                    c.text("\u{E72B}", &r, &self.fonts.icon, 0xffffff, CENTER);
                } else {
                    c.round(&rect(x + u(7), y + u(8), u(8), u(6)), u(2), op(0xffffff));
                    c.round(&rect(x + u(7), y + u(10), u(16), u(12)), u(2), op(0xffffff));
                }
            }
        }
    }

    // ---- main painting ----

    pub fn paint(&mut self, dc: HDC) {
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(self.hwnd, &mut r) };
        if r.right <= 0 || r.bottom <= 0 {
            return;
        }
        if self.intro.is_some() {
            let buf = Surface::new(dc, r.right, r.bottom);
            self.hits.clear();
            self.paint_intro(&buf);
            buf.copy_to(dc, 0, 0);
            return;
        }
        let web = self.tabs[self.active].shown;
        let top = self.chrome_h();
        if web {
            self.seen_page = None; // coming back from a website counts as a new page
        }
        if self.seen_width != r.right {
            // Resizing the window moves tabs at once; only changes among the tabs glide.
            self.seen_width = r.right;
            self.glides.retain(|k| !matches!(k, Glide::TabX(_) | Glide::TabW(_) | Glide::GroupX(_) | Glide::NewTab));
        }
        let ids: Vec<u64> = self.tabs.iter().map(|t| t.id).collect();
        // A tab that has just been closed leaves a shape behind, which shrinks as its neighbors close in.
        for &(id, at, side) in &self.drawn {
            if !ids.contains(&id) {
                let size = if side { Some(self.s(33) as f32) } else { self.glides.get(Glide::TabW(id)) };
                if let Some(size) = size {
                    self.glides.put(Glide::Gone(id), size, 0.0);
                    self.leaving.push((id, at, side));
                }
            }
        }
        self.drawn.clear();
        self.glides.retain(|k| match k {
            Glide::TabX(i) | Glide::TabW(i) | Glide::TabOn(i) | Glide::SideY(i) | Glide::SideX(i) => ids.contains(&i),
            _ => true,
        });
        let h = if web { top } else { r.bottom };
        if h == 0 {
            return;
        }
        let buf = Surface::new(dc, r.right, h);
        self.hits.clear();
        let side = self.content.left;
        if !web {
            self.scroll_max = 0;
            // A page is always drawn from zero on the left, then moved to the right of the side tab bar.
            let real = self.content;
            let part = (side > 0).then(|| Surface::new(dc, real.right - side, h));
            let whole = &buf;
            let buf = part.as_ref().unwrap_or(whole);
            self.content = RECT { left: 0, right: real.right - side, ..real };
            let goal = self.scroll;
            let (shown, enter) = self.page_motion();
            let lift = self.s(22) * (1000 - enter) / 1000;
            self.scroll = shown - lift;
            match self.tabs[self.active].page {
                Page::Home => self.paint_home(buf),
                Page::Settings => self.paint_settings(buf),
                Page::Downloads => self.paint_downloads(buf),
                Page::Extensions => self.paint_exts(buf),
                Page::Web if self.tabs[self.active].err.is_some() => {
                    let (t, u) = self.tabs[self.active].err.unwrap_or_default();
                    self.paint_error(&Canvas::new(&buf), t, u);
                }
                Page::Web => {
                    let c = Canvas::new(&buf);
                    let a = self.content;
                    c.fill(&a, self.col().page);
                    let (cx, cy, d) = (a.right / 2, (a.top + a.bottom) / 2, self.s(76));
                    c.logo(cx - self.s(19), cy - self.s(20), self.s(38));
                    c.arc(&rect(cx - d / 2, cy - d / 2, d, d), self.s(3), op(self.ac()), self.spin, 100.0);
                }
                _ => self.paint_list(buf),
            }
            if enter < 1000 {
                let alpha = (255 * (1000 - enter) / 1000) as u32;
                Canvas::new(buf).round(&self.content, 0, alpha << 24 | self.col().page & 0xffffff);
            }
            self.scroll = shown;
            self.paint_bar(buf);
            self.scroll = goal;
            self.content = real;
            if let Some(p) = &part {
                self.hits.iter_mut().for_each(|(r, _)| (r.left, r.right) = (r.left + side, r.right + side));
                p.place(whole, side, 0);
            }
        }
        if top > 0 {
            // Parts of the page scrolled under the toolbar must not catch clicks.
            self.hits.iter_mut().for_each(|(r, _)| r.top = r.top.max(top));
            self.bar_size();
            self.paint_chrome(&buf, r.right);
            self.bar_size();
        }
        if side > 0 {
            let bar = Surface::new(dc, side, r.bottom - top);
            self.bar_size();
            self.paint_side(&bar, top);
            self.bar_size();
            bar.copy_to(if web { dc } else { buf.dc }, side_x(0, side, r.right), top);
        }
        buf.copy_to(dc, 0, 0);
        if self.scroll > self.scroll_max {
            // The page became shorter (a row was deleted, the window grew): paint again at a valid position.
            self.scroll = self.scroll_max;
            post(Ev::Anim);
        }
    }

    /// Scroll position to draw and how far (0..1000) the page has appeared.
    fn page_motion(&mut self) -> (i32, i32) {
        let t = &self.tabs[self.active];
        let now = Some((t.id, t.page, self.section));
        let goal = self.scroll as f32;
        let from = if t.page == Page::Web { 1000.0 } else { 0.0 };
        if self.seen_page != now {
            self.seen_page = now;
            self.glides.put(Glide::Scroll, goal, goal);
            self.glides.put(Glide::Enter, from, 1000.0);
        } else if self.pressed == Some(Hit::Bar) {
            self.glides.put(Glide::Scroll, goal, goal); // a dragged bar follows the cursor at once
        }
        let shown = self.glide(Glide::Scroll, self.scroll, self.scroll);
        (shown, self.glide(Glide::Enter, 1000, 1000))
    }

    /// Scroll bar of Madify's own pages, only when there is more than fits.
    fn paint_bar(&mut self, buf: &Surface) {
        let Some((_, top, size)) = self.bar() else { return };
        let a = self.content;
        let g = if self.pressed == Some(Hit::Bar) { 1.0 } else { self.glow(Hit::Bar) };
        let w = self.s(6) + (self.s(4) as f32 * g) as i32;
        let k = self.col();
        let r = rect(a.right - self.s(4) - w, a.top + top, w, size);
        Canvas::new(buf).round(&r, w / 2, op(lerp(lerp(k.page, k.dim, 0.45), k.dim, g)));
        self.hits.push((RECT { left: a.right - self.s(16), ..a }, Hit::Bar));
    }

    /// Search box above the bookmarks. It stays in place while the list scrolls under it.
    fn paint_seek(&mut self, c: &Canvas, from: usize) {
        let k = self.col();
        let b = self.seek_rect();
        let a = self.content;
        let end = b.bottom + self.s(8);
        for (r, _) in &mut self.hits[from..] {
            r.top = r.top.max(end);
        }
        c.fill(&RECT { bottom: end, ..a }, k.page);
        self.paint_seek_box(c, b, "Cari bookmark");
    }

    pub(super) fn paint_seek_box(&mut self, c: &Canvas, b: RECT, hint: &str) {
        let k = self.col();
        let (ga, gb) = self.grad();
        let typing = unsafe { GetFocus() } == self.seek_box;
        if typing {
            c.round2(&inset(&b, -self.s(2)), self.s(14), ga, gb);
        } else {
            c.round(&inset(&b, -1), self.s(13), op(lerp(k.hover, self.ac(), self.glow(Hit::Seek) * 0.6)));
        }
        c.round(&b, self.s(12), op(k.field));
        c.text("\u{E721}", &rect(b.left + self.s(10), b.top, self.s(24), b.bottom - b.top), &self.fonts.icon, k.dim, CENTER);
        if !typing && self.seek.is_empty() {
            c.text(tr(hint), &rect(b.left + self.s(40), b.top, b.right - b.left - self.s(80), b.bottom - b.top), &self.fonts.bold, k.dim, LEFT);
        }
        self.hits.push((b, Hit::Seek));
        if !self.seek.is_empty() {
            self.button(c, rect(b.right - self.s(35), b.top + self.s(5), self.s(28), self.s(28)), "\u{E8BB}", Hit::SeekClear, true, Some(k.dim));
        }
    }

    fn paint_chrome(&mut self, buf: &Surface, w: i32) {
        let c = Canvas::new(&buf);
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let h = self.chrome_h();
        let (ga, gb) = self.grad();
        let ac = self.ac();
        let base = if self.private { lerp(k.bar, 0x4a2a86, 0.45) } else { k.bar };
        c.fill(&rect(0, 0, w, h), base);

        // card announcing a new version
        if let Some(v) = self.news.as_ref().map(|n| n.version.clone()) {
            let r = rect(s(10), h - s(NOTICE) + s(4), w - s(20), s(NOTICE - 12));
            c.round2(&r, s(16), ga, gb);
            c.round(&inset(&r, s(1)), s(15), op(lerp(k.field, ga & 0xffffff, 0.10)));
            c.logo(r.left + s(16), r.top + s(11), s(32));
            let close = rect(r.right - s(42), r.top + s(11), s(32), s(32));
            self.button(&c, close, "\u{E8BB}", Hit::NoNews, true, Some(k.dim));
            let label = if self.fetching { "Mengunduh…" } else { "Perbarui" };
            let bw = c.text_width(tr(label), &self.fonts.semi) + s(62);
            let b = rect(close.left - s(8) - bw, r.top + s(9), bw, s(36));
            self.pill(&c, b, "\u{E896}", label, Hit::Upgrade, !self.fetching);
            let l = r.left + s(62);
            c.text(&trf("Madify {} sudah tersedia", &[&v]), &RECT { left: l, top: r.top + s(8), right: b.left - s(10), bottom: r.top + s(29) }, &self.fonts.bold, k.text, LEFT);
            let sub = tr("Madify dibuka ulang setelah diperbarui, tab kamu tetap ada");
            c.text(sub, &RECT { left: l, top: r.top + s(28), right: b.left - s(10), bottom: r.top + s(47) }, &self.fonts.small, k.dim, LEFT);
        }

        // window buttons
        let zoomed = unsafe { IsZoomed(self.hwnd) }.as_bool();
        for (i, (g, hit)) in [("\u{E8BB}", Hit::Close), (if zoomed || self.full() { "\u{E923}" } else { "\u{E922}" }, Hit::Max), ("\u{E921}", Hit::Min)].into_iter().enumerate() {
            let r = rect(w - s(46) * (i as i32 + 1), 0, s(46), s(if self.set.compact { 33 } else { 36 }));
            let v = self.glow(hit);
            if v > 0.0 {
                c.fill(&r, lerp(base, if hit == Hit::Close { 0xe0263c } else { k.hover }, v));
            }
            c.text(g, &r, &self.fonts.tiny, k.text, CENTER);
            self.hits.push((r, hit));
        }

        // Compact mode: tabs are shorter and closer to the top.
        let (ty, th) = if self.set.compact { (s(3), s(30)) } else { (s(6), s(33)) };
        if !self.set.side_tabs {
            let avail = w - s(10 + 44 + 138 + 24);
            let pin_w = s(44);
            enum Slot { Head(u8), Tab(usize) }
            let mut slots: Vec<Slot> = Vec::new();
            let (mut headw, mut vis, mut prev) = (0, 0, 0u8);
            for i in 0..self.tabs.len() {
                let g = self.tabs[i].group;
                if g != 0 && g != prev {
                    headw += self.head_w(&c, g);
                    slots.push(Slot::Head(g));
                }
                prev = g;
                if g != 0 && self.groups.get(g as usize - 1).is_some_and(|gr| gr.collapsed) {
                    continue;
                }
                if !self.tabs[i].pinned {
                    vis += 1;
                }
                slots.push(Slot::Tab(i));
            }
            let pins = slots.iter().filter(|sl| matches!(sl, Slot::Tab(i) if self.tabs[*i].pinned)).count() as i32;
            self.tab_w = ((avail - pins * pin_w - headw) / vis.max(1)).clamp(1, s(224));
            self.paint_leaving(&c, false, |at, size| rect(at, ty, (size - s(4)).max(0), th));
            let mut x = s(10);
            // The first layout is drawn in place; a tab that appears later grows from nothing.
            let grow = self.glides.has_tabs();
            for sl in &slots {
                match *sl {
                    Slot::Head(g) => {
                        let hw = self.head_w(&c, g);
                        let hx = self.glide(Glide::GroupX(g), x, x);
                        self.paint_group_head(&c, g, rect(hx, ty, hw - s(4), th), 0);
                        x += hw;
                    }
                    Slot::Tab(i) => {
                        let tw = if self.tabs[i].pinned { pin_w } else { self.tab_w };
                        let id = self.tabs[i].id;
                        let tx = self.glide(Glide::TabX(id), x, x);
                        let now = self.glide(Glide::TabW(id), tw, if grow { 0 } else { tw });
                        self.drawn.push((id, tx, false));
                        self.paint_tab(&c, i, rect(tx, ty, (now - s(4)).max(1), th), now, 0);
                        x += tw;
                    }
                }
            }
            let x = self.glide(Glide::NewTab, x, x);
            self.button(&c, rect(x + s(2), ty + s(1), s(32), th - s(2)), "\u{E710}", Hit::NewTab, true, None);
        }

        let t = &self.tabs[self.active];
        let (page, loading, burn) = (t.page, t.loading, t.burn.is_some());
        let shaky = t.err.is_some_and(|e| e.1 == engine::BAD_CERT) || engine::cert_ignored(&t.url);
        let back = page != Page::Home;
        let fwd = if page == Page::Web { t.fwd } else { !t.url.is_empty() };
        let url = t.url.clone();
        // With vertical tabs the toolbar takes the topmost row, to the left of the window buttons.
        let (full_w, w, y) = (w, self.bar_w(w), self.tool_y());
        let mut x = s(10);
        if self.set.side_tabs {
            // Opens and closes the vertical tabs; colored while they are open.
            let glyph = if lang::rtl() { "\u{E90D}" } else { "\u{E90C}" };
            self.button(&c, rect(x, y, s(34), s(34)), glyph, Hit::Side, true, (!self.set.side_shut).then_some(ac));
            x += s(37);
        }
        self.button(&c, rect(x, y, s(34), s(34)), "\u{E72B}", Hit::Back, back, None);
        let g = if loading && page == Page::Web { "\u{E711}" } else { "\u{E72C}" };
        x += s(37);
        for (i, g, hit, on) in [(FORWARD, "\u{E72A}", Hit::Forward, fwd), (RELOAD, g, Hit::Reload, true), (HOME, "\u{E80F}", Hit::Home, true)] {
            if self.tool(i) {
                self.button(&c, rect(x, y, s(34), s(34)), g, hit, on, None);
                x += s(37);
            }
        }

        let o = self.omni_rect(full_w);
        let focused = unsafe { GetFocus() } == self.edit;
        if focused {
            c.round2(&inset(&o, -s(5)), s(22), 0x30 << 24 | ga & 0xffffff, 0x30 << 24 | gb & 0xffffff);
            c.round2(&inset(&o, -s(2)), s(19), ga, gb);
        } else {
            let g = self.glow(Hit::Omni);
            c.round(&inset(&o, -1), s(18), op(lerp(k.hover, ac, g * 0.6)));
        }
        c.round(&o, s(17), op(k.field));
        self.hits.push((o, Hit::Omni));
        let (g, fg) = match page {
            Page::Web if burn => ("\u{ECAD}", 0xffa63a),
            Page::Web if shaky && url.starts_with("https://") => ("\u{E7BA}", 0xe0263c),
            Page::Web if url.starts_with("https://") => ("\u{E72E}", ac),
            Page::Web if url.starts_with("chrome-extension://") => ("\u{E721}", k.dim),
            Page::Web => ("\u{E7BA}", 0xffb03a),
            _ => ("\u{E721}", k.dim),
        };
        c.text(g, &rect(o.left + s(9), o.top, s(22), s(34)), &self.fonts.icon, fg, CENTER);
        let starred = !self.private && self.tool(STAR);
        if page == Page::Web && self.tool(TRANSLATE) {
            let x = o.right - s(if starred { 64 } else { 34 });
            let on = self.tabs[self.active].translated || self.tabs[self.active].translating;
            self.button(&c, rect(x, o.top + s(3), s(28), s(28)), "\u{F2B7}", Hit::Translate, true, Some(if on { ac } else { k.dim }));
        }
        if self.has_media() {
            let x = o.right - self.omni_icons() + s(4);
            let busy = self.tabs[self.active].media_wait > 0;
            self.button(&c, rect(x, o.top + s(3), s(28), s(28)), if busy { "\u{E916}" } else { "\u{E714}" }, Hit::Media, true, Some(ac));
        }
        if page == Page::Web && self.tabs[self.active].readable {
            let x = o.right - self.omni_icons() + s(if self.has_media() { 34 } else { 4 });
            self.button(&c, rect(x, o.top + s(3), s(28), s(28)), "\u{E736}", Hit::Reader, true, Some(k.dim));
        }
        if page == Page::Web && starred {
            let marked = self.marks.iter().any(|m| m.url == url);
            let (g, col) = if marked { ("\u{E735}", ac) } else { ("\u{E734}", k.dim) };
            self.button(&c, rect(o.right - s(34), o.top + s(3), s(28), s(28)), g, Hit::Star, true, Some(col));
        }

        let offer = std::mem::take(&mut self.offer_w);
        if let Some(label) = self.ext_offer() {
            let bw = c.text_width(tr(label), &self.fonts.semi) + s(28);
            // In narrow windows the address matters more than the button.
            if o.right - o.left > bw + s(170) {
                let r = rect(o.right - self.omni_icons() - bw, o.top + s(4), bw, s(26));
                let hit = Hit::Ext(0, super::ext::INSTALL);
                let main = label != "Terpasang";
                if main {
                    c.round2(&inset(&r, -(s(2) as f32 * self.glow(hit)) as i32), s(14), ga, gb);
                } else {
                    c.round(&r, s(13), op(k.hover));
                }
                c.text(tr(label), &r, &self.fonts.semi, if main { 0xffffff } else { k.text }, CENTER);
                self.hits.push((r, hit));
                self.offer_w = bw + s(8);
            }
        }
        if offer != self.offer_w {
            post(Ev::Anim); // the address box adjusts its width as well
        }

        let pw = self.dl_pill_w(w);
        let tail = self.tail_w(w);
        if self.ext_w() > 0 {
            let px = w - tail - pw - s(40);
            let bar = self.ext_bar();
            let n = bar.len() as i32;
            for (idx, (i, on)) in bar.into_iter().enumerate() {
                let bx = px - (n - idx as i32) * s(34);
                self.paint_ext_pin(&c, rect(bx, y, s(34), s(34)), i, on);
            }
            self.button(&c, rect(px, y, s(34), s(34)), "\u{EA86}", Hit::Ext(0, super::ext::PUZZLE), true, None);
        }
        if pw > 0 {
            self.paint_dl_pill(&c, rect(w - tail - pw, y + s(1), pw - s(8), s(32)));
        }
        if self.tool(METER) {
            self.paint_meter(&c, rect(w - tail, y + s(1), s(98), s(32)));
        }
        for (n, i) in self.extra_tools(w).into_iter().rev().enumerate() {
            self.button(&c, rect(w - s(44) - s(37) * (n as i32 + 1), y, s(34), s(34)), if i == LINK && self.copied { "\u{E73E}" } else { TOOLS[i].0 }, Hit::Tool(i as u8), true, None);
        }
        self.button(&c, rect(w - s(44), y, s(34), s(34)), "\u{E712}", Hit::Menu, true, None);

        let w = full_w;
        if self.bar_on() {
            let mut x = s(10);
            let all = entries(&self.marks, "");
            // Do they all fit? Measuring stops at the first one that does not: there may be thousands.
            let mut end = x;
            let more = all.iter().any(|e| {
                end += self.mark_w(&c, e);
                end - s(4) > w - s(8)
            });
            for (n, e) in all.into_iter().enumerate() {
                let (name, hit) = match e {
                    Entry::Folder(i, _) => (store::child(&self.marks[i].folder, "").unwrap_or_default(), Hit::Folder(i)),
                    Entry::Mark(i) => (self.marks[i].title.as_str(), Hit::Mark(i)),
                    Entry::Up => continue,
                };
                let bw = self.mark_w(&c, &e) - s(4);
                // Leave room for the arrow when the rest does not fit.
                if x + bw > w - s(8) || more && x + bw > w - s(46) {
                    let r = rect(w - s(40), self.base_h(), s(32), s(27));
                    self.button(&c, r, "\u{E76C}", Hit::MoreMarks(n), true, None);
                    break;
                }
                let r = rect(x, self.base_h(), bw, s(27));
                let g = self.glow(hit);
                if g > 0.0 {
                    c.round(&r, s(9), ((g * 255.0) as u32) << 24 | k.hover);
                }
                self.mark_badge(&c, e, x + s(8), r.top + s(5), s(16));
                if !(self.set.mark_icons && matches!(e, Entry::Mark(_))) {
                    c.text(name, &rect(x + s(30), r.top, bw - s(36), s(27)), &self.fonts.small, lerp(k.dim, k.text, 0.5 + g * 0.5), LEFT);
                }
                self.hits.push((r, hit));
                x += bw + s(4);
            }
        }
        if loading && page == Page::Web {
            // the running loading line
            let seg = w / 3;
            let x = ((self.spin / 360.0) * (w + seg) as f32) as i32 - seg;
            c.fill(&rect(0, h - s(2), w, s(2)), k.hover);
            c.round2(&rect(x, h - s(2), seg, s(3)), s(1), ga, gb);
        } else if page != Page::Home {
            c.fill(&rect(0, h - 1, w, 1), k.field);
        }
    }

    fn group_label(&self, g: u8) -> String {
        match self.groups.get(g as usize - 1) {
            Some(info) if info.collapsed => {
                let n = self.tabs.iter().filter(|t| t.group == g).count();
                format!("{} {}", info.name, n)
            }
            Some(info) => info.name.clone(),
            None => String::new(),
        }
    }

    fn head_w(&self, c: &Canvas, g: u8) -> i32 {
        self.s(34) + c.text_width(&self.group_label(g), &self.fonts.ui)
    }

    /// Group header on the tab bar: a colored dot plus the name; click to collapse or expand.
    fn paint_group_head(&mut self, c: &Canvas, g: u8, r: RECT, dy: i32) {
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let k = self.col();
        let Some(col) = self.groups.get(g as usize - 1).map(|g| Self::GROUP_COLS[(g.color as usize - 1) % 6]) else { return };
        let label = self.group_label(g);
        c.round(&r, s(9), 0x3300_0000 | (col & 0xff_ffff));
        c.round(&rect(r.left + s(9), r.top + s(12), s(9), s(9)), s(4), 0xff00_0000 | col);
        c.text(&label, &RECT { left: r.left + s(24), top: r.top, right: r.right - s(6), bottom: r.bottom }, &self.fonts.ui, k.text, LEFT);
        self.hits.push((RECT { top: if dy == 0 { 0 } else { r.top + dy }, bottom: r.bottom + dy, ..r }, Hit::Group(g)));
    }

    /// Strip color for tab groups 1..=6.
    const GROUP_COLS: [u32; 6] = [0x00e0_263c, 0x00ff_8a2a, 0x00f2_c230, 0x003e_c46d, 0x003a_88ff, 0x009b_6bff];

    /// One tab in `r`. `tw` = its share of the width; `dy` = distance of the canvas from the top of the window
    /// (zero for the top tab bar).
    fn paint_tab(&mut self, c: &Canvas, i: usize, r: RECT, tw: i32, dy: i32) {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let (ga, gb) = self.grad();
        let ac = self.ac();
        let down = |r: RECT| RECT { top: r.top + dy, bottom: r.bottom + dy, ..r };
        let t = &self.tabs[i];
        let (id, on) = (t.id, i == self.active);
        let v = self.glow(Hit::Tab(id)).max(self.glow(Hit::TabClose(id))).max(self.glow(Hit::TabAudio(id)));
        if !on && v > 0.0 {
            c.round(&r, s(11), ((v * 255.0) as u32) << 24 | k.field);
        } else if dy == 0 && i + 1 < self.tabs.len() && i + 1 != self.active {
            c.fill(&rect(r.right + s(1), r.top + s(10), 1, s(13)), k.hover);
        }
        let target = if on { 1000 } else { 0 };
        let sel = self.glide(Glide::TabOn(id), target, target);
        let t = &self.tabs[i];
        if sel > 0 {
            let alpha = ((255 * sel / 1000) as u32) << 24;
            c.round(&r, s(11), alpha | lerp(k.hover, ac, 0.22) & 0xffffff);
            c.round(&inset(&r, 1), s(10), alpha | k.hover & 0xffffff);
        }
        if let Some(end) = t.burn {
            // the fuse of an Ember tab: shortens until the tab burns out
            let total = (self.set.burn_min * 60).max(1) as f32;
            let left = (end.saturating_duration_since(Instant::now()).as_secs_f32() / total).clamp(0.0, 1.0);
            let full = r.right - r.left - s(20);
            let len = ((full as f32 * left) as i32).max(s(4));
            c.round(&rect(r.left + s(10), r.bottom - s(3), full, s(2)), s(1), op(k.field));
            c.round2(&rect(r.left + s(10), r.bottom - s(3), len, s(2)), s(1), 0xffe0_2a55, 0xffff_a63a);
            c.round(&rect(r.left + s(8) + len, r.bottom - s(5), s(6), s(6)), s(3), 0xffff_d070);
        } else if on && !self.set.no_line {
            let (m, half) = ((r.left + r.right) / 2, s(32).min(tw / 4) * sel / 1000);
            c.round2(&rect(m - half, r.bottom - s(3), half * 2, s(3)), s(2), ga, gb);
        }
        if t.group != 0 {
            if let Some(col) = self.groups.get(t.group as usize - 1).map(|g| g.color) {
                let gc = 0xff00_0000 | Self::GROUP_COLS[(col as usize - 1) % 6];
                c.round(&rect(r.left + s(7), r.top + s(2), (r.right - r.left - s(14)).max(s(4)), s(3)), s(2), gc);
            }
        }
        // On the top tab bar, the screen's top edge belongs to the tab: a cursor pushed all the way up still hits
        // it.
        self.hits.push((if dy == 0 { RECT { top: 0, ..r } } else { down(r) }, Hit::Tab(id)));
        let mut x = r.left + s(11);
        let mut right = r.right - s(6);
        // A narrow active tab shows its close button in place of the icon.
        let tight = on && !t.pinned && tw < s(64) && tw >= s(26);
        if tw >= s(40) && !tight {
            let iy = r.top + s(8);
            let ir = rect(x, iy, s(16), s(16));
            if t.loading {
                c.arc(&ir, s(2), op(ac), self.spin, 260.0);
            } else if t.burn.is_some() && t.page != Page::Web {
                c.text("\u{ECAD}", &ir, &self.fonts.icon, 0xffa63a, CENTER);
            } else if t.page == Page::Web {
                self.badge(c, &t.url, t.label(), x, iy, s(16), t.icon.as_ref());
            } else {
                let g = match t.page {
                    Page::History => "\u{E81C}",
                    Page::Bookmarks => "\u{E734}",
                    Page::Settings => "\u{E713}",
                    Page::Memory => "\u{E950}",
                    Page::Downloads => "\u{E896}",
                    Page::Extensions => "\u{EA86}",
                    _ => "",
                };
                if g.is_empty() {
                    c.logo(x - s(1), iy - s(1), s(18));
                } else {
                    c.text(g, &ir, &self.fonts.icon, ac, CENTER);
                }
            }
            x += s(25);
        }
        let close = !t.pinned && (tw >= s(64) || tight);
        let sleeping = t.page == Page::Web && t.view.as_ref().is_none_or(|v| v.suspended) && !t.creating;
        let audio = (t.audio || t.muted).then_some(t.muted);
        if close {
            let cr = if tight { rect((r.left + r.right - s(21)) / 2, r.top + s(6), s(21), s(21)) } else { rect(right - s(21), r.top + s(6), s(21), s(21)) };
            if on || v > 0.0 {
                let g = self.glow(Hit::TabClose(id));
                if g > 0.0 {
                    c.round(&cr, s(7), ((g * 255.0) as u32) << 24 | 0xe0263c);
                }
                c.text("\u{E8BB}", &cr, &self.fonts.tiny, lerp(k.dim, 0xffffff, g), CENTER);
            }
            self.hits.push((down(cr), Hit::TabClose(id)));
            right -= s(25);
        }
        if let (Some(m), true) = (audio, tw >= s(110)) {
            let ar = rect(right - s(20), r.top + s(6), s(20), s(21));
            c.text(if m { "\u{E74F}" } else { "\u{E767}" }, &ar, &self.fonts.icon, ac, CENTER);
            self.hits.push((down(ar), Hit::TabAudio(id)));
            right -= s(24);
        }
        if right > x + s(12) {
            let fg = if on { k.text } else if sleeping { lerp(k.bar, k.dim, 0.6) } else { lerp(k.dim, k.text, v) };
            c.text(t.label(), &RECT { left: x, top: r.top, right, bottom: r.bottom - s(1) }, &self.fonts.ui, fg, LEFT);
        }
    }

    /// Draw the shrinking shapes of closed tabs; `place` turns a position and a size into a rectangle.
    fn paint_leaving(&mut self, c: &Canvas, side: bool, place: impl Fn(i32, i32) -> RECT) {
        let k = self.col();
        for i in (0..self.leaving.len()).rev() {
            let (id, at, on_side) = self.leaving[i];
            let full = self.s(if on_side { 33 } else { 224 }).max(1);
            let size = self.glide(Glide::Gone(id), 0, 0);
            if size <= 0 {
                self.leaving.remove(i);
                self.glides.retain(|g| g != Glide::Gone(id));
            } else if on_side == side {
                let alpha = (220 * size.min(full) / full) as u32;
                c.round(&place(at, size), self.s(11), alpha << 24 | k.hover & 0xffffff);
            }
        }
    }

    /// The side tab bar, drawn on its own canvas that starts at `dy`.
    fn paint_side(&mut self, buf: &Surface, dy: i32) {
        let c = Canvas::new(&buf);
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let base = if self.private { lerp(k.bar, 0x4a2a86, 0.45) } else { k.bar };
        c.fill(&rect(0, 0, buf.w, buf.h), base);
        if buf.w < s(40) {
            // Closed until the cursor touches it: only a strip with a small grip.
            c.round(&rect((buf.w - s(3)) / 2, buf.h / 2 - s(22), s(3), s(44)), s(1), op(lerp(k.hover, k.dim, 0.5)));
            return;
        }
        let (w, step, top) = (buf.w - s(16), s(37), s(46));
        enum Slot { Head(u8), Tab(usize) }
        let mut slots: Vec<Slot> = Vec::new();
        let mut prev = 0u8;
        for i in 0..self.tabs.len() {
            let g = self.tabs[i].group;
            if g != 0 && g != prev {
                slots.push(Slot::Head(g));
            }
            prev = g;
            if g != 0 && self.groups.get(g as usize - 1).is_some_and(|gr| gr.collapsed) {
                continue;
            }
            slots.push(Slot::Tab(i));
        }
        let n = slots.len() as i32;
        let act = slots.iter().position(|sl| matches!(sl, Slot::Tab(i) if *i == self.active)).unwrap_or(0) as i32;
        let view = (buf.h - top - s(6)).max(step);
        let id = self.tabs[self.active].id;
        if id != self.side_seen {
            self.side_seen = id;
            let y = act * step;
            self.side_scroll = self.side_scroll.min(y).max(y + step - view);
        }
        self.side_scroll = self.side_scroll.clamp(0, (n * step - view).max(0));
        let scroll = self.glide(Glide::SideScroll, self.side_scroll, self.side_scroll);
        let grow = self.glides.has_tabs();
        self.paint_leaving(&c, true, |at, size| rect(s(8), top + at - scroll, w, size));
        for (si, sl) in slots.iter().enumerate() {
            let mut y = top + si as i32 * step - scroll;
            let mut x = s(8);
            if let Slot::Tab(i) = *sl {
                let (id, at) = (self.tabs[i].id, si as i32 * step);
                y = top + self.glide(Glide::SideY(id), at, at) - scroll;
                x = self.glide(Glide::SideX(id), s(8), if grow { -w } else { s(8) });
                self.drawn.push((id, at, true));
            }
            if y + step > top && y < buf.h {
                match *sl {
                    Slot::Head(g) => self.paint_group_head(&c, g, rect(s(8), y, w, s(33)), dy),
                    Slot::Tab(i) => self.paint_tab(&c, i, rect(x, y, w, s(33)), w + s(4), dy),
                }
            }
        }
        // The header is drawn last so that scrolled tabs do not show through it.
        c.fill(&rect(0, 0, buf.w, top), base);
        let r = rect(s(8), s(6), w, s(33));
        let real = RECT { top: r.top + dy, bottom: r.bottom + dy, ..r };
        self.hits.iter_mut().filter(|(_, h)| matches!(h, Hit::Tab(_) | Hit::TabClose(_) | Hit::TabAudio(_) | Hit::Group(_))).for_each(|(r, _)| r.top = r.top.max(dy + top));
        let g = self.glow(Hit::NewTab);
        c.round(&r, s(11), op(lerp(lerp(k.field, base, 0.35), k.hover, g)));
        let wide = w > s(100);
        c.text("\u{E710}", &rect(r.left + if wide { s(9) } else { (w - s(20)) / 2 }, r.top, s(20), s(33)), &self.fonts.icon, self.ac(), CENTER);
        if wide {
            c.text(tr("Tab baru"), &RECT { left: r.left + s(36), right: r.right - s(8), ..r }, &self.fonts.semi, k.text, LEFT);
        }
        self.hits.push((real, Hit::NewTab));
        c.fill(&rect(buf.w - 1, 0, 1, buf.h), k.field);
    }

    // ---- start page ----

    /// The start page without a wallpaper: one flat color that follows the theme.
    fn plain_wall(&self) -> bool {
        self.set.wallpaper == PLAIN
    }

    /// Wallpaper key; the Living Crater changes with the memory use and the time of day.
    fn wall_key(&self) -> String {
        if self.set.wallpaper == "tema:0" && self.set.live_wall {
            let hour = unsafe { GetLocalTime() }.wHour;
            return format!("tema:0|{}|{}", self.lava, scene::phase(hour));
        }
        self.set.wallpaper.clone()
    }

    /// Prepare the wallpaper bitmap. Built-in themes are painted on another thread so that the interface does not
    /// stutter.
    pub(super) fn prepare_wall(&mut self, dc: HDC, w: i32, h: i32) {
        let key = self.wall_key();
        self.wall_used = Instant::now();
        // While the window is being resized, the old bitmap is stretched. The new one is made once it stops.
        if self.wall.is_some() && self.sized.elapsed().as_millis() < WALL_MS {
            return;
        }
        if self.wall.as_ref().is_some_and(|(k, s)| *k == key && s.w == w && s.h == h) {
            return;
        }
        if let Some(i) = key.strip_prefix("file:").and_then(|n| Image::from_file(&self.dir.join(n))) {
            let sf = Surface::new(dc, w, h);
            let c = Canvas::hq(sf.dc);
            c.cover(&i, w, h);
            c.round(&rect(-9, -9, w + 18, h + 18), 1, 0x4d000000); // darken it so that text stays readable
            drop(c);
            self.wall = Some((key, sf));
        } else if self.painting.is_none() {
            let mut p = key.strip_prefix("tema:").unwrap_or("0").split('|').map(|n| n.parse::<usize>().unwrap_or(0));
            let (n, heat, phase) = (p.next().unwrap_or(0), p.next().unwrap_or(2), p.next().unwrap_or(3));
            if self.wall.is_none() {
                // A version at one eighth of the size, ready in an instant, so that the screen is never empty.
                let (sw, sh) = ((w / 8).max(1), (h / 8).max(1));
                let px = scene::render(n, heat as f32 / 4.0, phase, sw as usize, sh as usize);
                self.wall = Some(("kecil".into(), Surface::from_pixels(dc, &px, sw, sh)));
            }
            let (tx, rx) = std::sync::mpsc::channel();
            self.painting = Some(rx);
            let hwnd = self.hwnd.0 as isize;
            std::thread::spawn(move || {
                let px = scene::render(n, heat as f32 / 4.0, phase, w as usize, h as usize);
                let _ = tx.send((key, w, h, px));
                let _ = unsafe { PostMessageW(Some(HWND(hwnd as _)), WM_SCENE, WPARAM(0), LPARAM(0)) };
            });
        }
    }

    fn paint_home(&mut self, buf: &Surface) {
        let (w, h) = (self.content.right.max(1), (self.content.bottom - self.content.top).max(1));
        let top = self.content.top;
        let (plain, k) = (self.plain_wall(), self.col());
        if plain {
            self.wall = None;
        } else {
            self.prepare_wall(buf.dc, w, h);
        }
        let c = Canvas::new(&buf);
        match &self.wall {
            _ if plain => c.fill(&self.content, k.page),
            Some((_, sf)) if sf.w == w && sf.h == h => sf.copy_to(buf.dc, 0, top),
            Some((_, sf)) => sf.cover_to(buf.dc, 0, top, w, h),
            None => c.fill(&self.content, 0x120a1c),
        }
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let (ga, gb) = self.grad();
        let ink = if plain { k.text } else { 0xffffff };
        // Text with a shadow, readable on any wallpaper. A flat background needs no shadow.
        let shadow = |t: &str, r: RECT, f: &Font| {
            let d = s(1);
            if !plain {
                c.text(t, &RECT { top: r.top + d, bottom: r.bottom + d, ..r }, f, 0x140a18, CENTER);
            }
            c.text(t, &r, f, ink, CENTER);
        };
        let t = unsafe { GetLocalTime() };
        let y = top + (h / 2 - s(232)).max(s(4));
        let burn = self.tabs[self.active].burn;
        let line = match burn {
            Some(end) => {
                let left = end.saturating_duration_since(Instant::now()).as_secs();
                trf("Tab Bara  ·  hangus dalam {} menit  ·  tanpa riwayat", &[&left.div_ceil(60)])
            }
            None => {
                let hello = match t.wHour {
                    4..=10 => tr("Selamat pagi"),
                    11..=14 => tr("Selamat siang"),
                    15..=17 => tr("Selamat sore"),
                    _ => tr("Selamat malam"),
                };
                match self.first_name() {
                    Some(n) => format!("{hello}, {n}  ·  {}", date(&t, false)),
                    None => format!("{hello}  ·  {}", date(&t, false)),
                }
            }
        };
        if self.part(CLOCK) {
            let time = if self.part(HALF) { format!("{}:{:02}", (t.wHour + 11) % 12 + 1, t.wMinute) } else { format!("{:02}:{:02}", t.wHour, t.wMinute) };
            shadow(&time, rect(0, y, w, s(112)), &self.fonts.clock);
            if self.part(HALF) {
                let half = c.text_width(&time, &self.fonts.clock) / 2;
                let r = rect(w / 2 + half + s(8), y + s(62), s(60), s(32));
                let (am, f) = (if t.wHour < 12 { "AM" } else { "PM" }, &self.fonts.title);
                if !plain {
                    c.text(am, &RECT { top: r.top + s(1), bottom: r.bottom + s(1), ..r }, f, 0x140a18, LEFT);
                }
                c.text(am, &r, f, ink, LEFT);
            }
        }
        // The time left in an Ember tab is always visible.
        if self.part(HELLO) || burn.is_some() {
            shadow(&line, rect(0, y + s(112), w, s(26)), &self.fonts.bold);
        }

        let bw = s(600).min(w - s(40));
        let b = rect((w - bw) / 2, y + s(164), bw, s(56));
        let v = self.glow(Hit::Omni);
        let al = |lo: f32, hi: f32| ((lo + (hi - lo) * v) as u32) << 24;
        c.round2(&inset(&b, -s(6)), s(34), al(0.0, 70.0) | ga & 0xffffff, al(0.0, 70.0) | gb & 0xffffff);
        let line = (dpi * 3 / 192).max(1);
        c.round2(&inset(&b, -line), s(28) + line, op(ga), op(gb));
        c.round(&b, s(28), if plain { op(k.field) } else { 0xff241c2a });
        c.logo(b.left + s(17), b.top + s(14), s(27));
        c.text(tr("Cari di web atau ketik alamat"), &rect(b.left + s(58), b.top, bw - s(120), s(56)), &self.fonts.bold, lerp(if plain { k.dim } else { 0xb9b1c8 }, ink, v), LEFT);
        let go = rect(b.right - s(48), b.top + s(8), s(40), s(40));
        c.text("\u{E721}", &go, &self.fonts.icon, ink, CENTER);
        self.hits.push((b, Hit::Omni));

        let tiles = entries(&self.marks, "");
        let n = if self.part(TILES) { tiles.len().min(12) } else { 0 };
        let per = ((w - s(20)) / s(108)).clamp(1, 6) as usize;
        for i in 0..n {
            let row = i / per;
            let cols = per.min(n - row * per) as i32;
            let x = (w - cols * s(108)) / 2 + (i % per) as i32 * s(108);
            let r = rect(x + s(4), b.bottom + s(28) + row as i32 * s(108), s(100), s(100));
            if r.bottom > top + h {
                break;
            }
            let (name, hit) = match tiles[i] {
                Entry::Folder(i, _) => (store::child(&self.marks[i].folder, "").unwrap_or_default(), Hit::Folder(i)),
                Entry::Mark(i) => (self.marks[i].title.as_str(), Hit::Mark(i)),
                Entry::Up => continue,
            };
            let v = self.glow(hit);
            let lift = (s(4) as f32 * v) as i32;
            let tile = rect(x + s(22), r.top + s(6) - lift, s(64), s(64));
            if v > 0.0 {
                let a = ((v * 255.0) as u32) << 24;
                c.round2(&inset(&tile, -s(2)), s(18), a | ga & 0xffffff, a | gb & 0xffffff);
            }
            c.round(&tile, s(16), if plain { op(k.field) } else { 0xff2a2130 });
            self.mark_badge(&c, tiles[i], tile.left + s(17), tile.top + s(17), s(30));
            shadow(name, rect(x + s(4), r.top + s(74), s(100), s(22)), &self.fonts.small);
            self.hits.push((r, hit));
        }

        if !self.part(CHIPS) {
            return;
        }
        // the row of buttons at the bottom
        let by = top + h - s(52);
        let mut x = s(16);
        let count = engine::BLOCK_COUNT.get();
        let mut chips: Vec<(&str, String, Hit)> = vec![("\u{ECAD}", tr("Tab Bara").into(), Hit::Burn)];
        if count > 0 {
            chips.push(("\u{EA18}", trf("{} iklan dan pelacak diblokir", &[&count]), Hit::Shield));
        }
        chips.push(("\u{E790}", tr("Wallpaper").into(), Hit::Wall));
        for (g, text, hit) in chips {
            let tw = c.text_width(&text, &self.fonts.semi);
            let cw = tw + s(54);
            if hit == Hit::Wall {
                x = w - cw - s(16);
            }
            let r = rect(x, by, cw, s(38));
            let v = self.glow(hit);
            if v > 0.0 {
                let a = ((v * 255.0) as u32) << 24;
                c.round2(&inset(&r, -s(2)), s(14), a | ga & 0xffffff, a | gb & 0xffffff);
            }
            c.round(&r, s(12), if plain { op(k.field) } else { 0xe61a141e });
            c.text(g, &rect(r.left + s(14), r.top, s(20), s(38)), &self.fonts.icon, if plain { self.ac() } else { gb & 0xffffff }, CENTER);
            c.text(&text, &rect(r.left + s(40), r.top, tw + s(6), s(38)), &self.fonts.semi, ink, LEFT);
            self.hits.push((r, hit));
            x += cw + s(10);
        }
    }

    // ---- settings ----

    // ---- settings ----

    /// True when the texts of a setting contain every word searched for, or when nothing is searched for.
    fn want(&self, f: &mut Flow, texts: &[&str]) -> bool {
        let also = std::mem::take(&mut f.also);
        if f.words.is_empty() {
            return true;
        }
        let mut all = format!("{} {} {also}", f.place, f.sub);
        for t in texts {
            all.push(' ');
            all.push_str(tr(t));
        }
        let all = all.to_lowercase();
        let ok = f.words.iter().all(|w| all.contains(w.as_str()));
        f.found += ok as usize;
        ok
    }

    /// Starts a group of settings. The title is drawn together with the first setting in the group.
    fn group(&self, f: &mut Flow, title: &str) {
        f.sub = tr(title).into();
        if f.words.is_empty() {
            f.head = Some(f.sub.clone());
        }
    }

    /// Room for the next setting, as wide as the column plus a margin on both sides for the hover color.
    fn next(&self, c: &Canvas, f: &mut Flow, h: i32) -> RECT {
        let s = |v: i32| self.s(v);
        if let Some(t) = f.head.take() {
            f.y += if f.first { 0 } else { s(24) };
            c.text(&t, &rect(f.x, f.y, f.w, s(30)), &self.fonts.title, self.col().text, LEFT);
            f.y += s(36);
            self.last_row.set((i32::MIN, 0));
        }
        f.first = false;
        let r = rect(f.x - s(18), f.y, f.w + s(36), h);
        f.y += h;
        r
    }

    fn set_toggle(&mut self, c: &Canvas, f: &mut Flow, title: &str, sub: &str, i: usize) {
        if self.want(f, &[title, sub]) {
            let r = self.next(c, f, self.s(60));
            self.toggle_row(c, r, title, sub, i);
        }
    }

    fn set_button(&mut self, c: &Canvas, f: &mut Flow, title: &str, sub: &str, label: &str, id: u8, main: bool) {
        if self.want(f, &[title, sub, label]) {
            let r = self.next(c, f, self.s(60));
            self.button_row(c, r, title, sub, label, id, main);
        }
    }

    fn set_note(&mut self, c: &Canvas, f: &mut Flow, title: &str, sub: &str) {
        if self.want(f, &[title, sub]) {
            let r = self.next(c, f, self.s(60));
            self.row_card(c, r, title, sub, r.right - self.s(18), 0.0);
        }
    }

    /// A choice next to its title, or below it when there is no room for both.
    #[allow(clippy::too_many_arguments)]
    fn set_pick(&mut self, c: &Canvas, f: &mut Flow, title: &str, sub: &str, labels: &[&str], sel: usize, key: u8) {
        let mut texts = vec![title, sub];
        texts.extend(labels);
        if !self.want(f, &texts) {
            return;
        }
        let s = |v: i32| self.s(v);
        let (row, line, need) = (s(60), s(40), s(240).max(c.text_width(tr(title), &self.fonts.bold).max(c.text_width(tr(sub), &self.fonts.small)) + s(16)));
        if self.probe(c, f.x + f.w, labels) - f.x >= need {
            let r = self.next(c, f, row);
            return self.pick_row(c, r, title, sub, labels, sel, key);
        }
        // As many choices per line as fit.
        let mut lines: Vec<(usize, usize)> = vec![(0, 0)];
        for i in 0..labels.len() {
            let (from, to) = *lines.last().unwrap();
            if to > from && f.x + f.w - self.probe(c, f.x + f.w, &labels[from..=i]) > f.w {
                lines.push((i, i + 1));
            } else {
                lines.last_mut().unwrap().1 = i + 1;
            }
        }
        let r = self.next(c, f, row + lines.len() as i32 * line + self.s(6));
        self.row_card(c, RECT { bottom: r.top + row, ..r }, title, sub, f.x + f.w, 0.0);
        self.last_row.set((r.bottom, 0));
        for (n, (from, to)) in lines.into_iter().enumerate() {
            let part = &labels[from..to];
            let right = f.x + f.x + f.w - self.probe(c, f.x + f.w, part);
            let cy = r.top + row + n as i32 * line + line / 2 - self.s(4);
            self.segments_from(c, right, cy, part, sel, key, from);
        }
    }

    /// Theme choices as strips in their own gradient.
    fn set_themes(&mut self, c: &Canvas, f: &mut Flow) {
        if !self.want(f, &THEMES.map(|t| t.0)) {
            return;
        }
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let n = THEMES.len() as i32;
        let cols = if f.w >= s(560) { 6 } else if f.w >= s(380) { 4 } else { 3 };
        let tw = (f.w - (cols - 1) * s(14)) / cols;
        let step = s(72);
        let top = self.next(c, f, (n + cols - 1) / cols * step).top + s(4);
        for (i, t) in THEMES.iter().enumerate() {
            let r = rect(f.x + i as i32 % cols * (tw + s(14)), top + i as i32 / cols * step, tw, s(34));
            let hit = Hit::Set(ACCENT, i as u8);
            let (on, g, a, b) = (self.set.accent == i, self.glow(hit), op(t.1), op(t.2));
            if on {
                c.ring(&inset(&r, -s(4)), s(12), s(2), a, b);
            } else if g > 0.0 {
                c.ring(&inset(&r, -s(3)), s(11), s(2), ((g * 160.0) as u32) << 24 | t.1, ((g * 160.0) as u32) << 24 | t.2);
            }
            c.round2(&r, s(8), a, b);
            c.text(tr(t.0), &rect(r.left, r.bottom + s(6), tw, s(20)), &self.fonts.semi, if on { k.text } else { lerp(k.dim, k.text, g) }, CENTER);
            self.hits.push((RECT { bottom: r.bottom + s(28), ..r }, hit));
        }
    }

    /// Wallpapers: three of them, or all when asked for. The one in use is always among them.
    fn set_walls(&mut self, c: &Canvas, buf: &Surface, f: &mut Flow) {
        let mut texts = scene::NAMES.to_vec();
        texts.extend(["Wallpaper home page", "Gambar sendiri", "Polos"]);
        if !self.want(f, &texts) {
            return;
        }
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let (more, pick) = (if self.walls_all { "Tampilkan sedikit" } else { "Lihat semua" }, "Pilih gambar");
        let bw = [more, pick].map(|t| c.text_width(tr(t), &self.fonts.semi) + s(40));
        let beside = f.w >= s(520) + bw[0].max(bw[1]);
        let room = if beside { f.w - bw[0].max(bw[1]) - s(32) } else { f.w };
        // All of them fill the whole width.
        let cols = if self.walls_all { ((f.w + s(14)) / s(194)).max(2) } else { 3 };
        let tw = if self.walls_all { (f.w - (cols - 1) * s(14)) / cols } else { ((room - s(28)) / 3).min(s(210)) };
        let (th, step) = (tw * 9 / 16, tw * 9 / 16 + s(38));
        let used = if self.set.wallpaper.starts_with("file:") {
            OWN_TILE
        } else if self.plain_wall() {
            PLAIN_TILE
        } else {
            (0..OWN_TILE).find(|i| self.set.wallpaper == format!("tema:{i}")).unwrap_or(0)
        };
        let tiles: Vec<usize> = if self.walls_all { (0..=PLAIN_TILE).collect() } else { vec![0, 1, used.max(2)] };
        let side = beside && !self.walls_all;
        let h = (tiles.len() as i32 + cols - 1) / cols * step;
        let top = self.next(c, f, h + if side { 0 } else { s(48) }).top + s(4);
        self.make_thumbs(buf.dc, tw, th);
        let own = self.set.wallpaper.strip_prefix("file:").map(str::to_string);
        if own.is_some() && self.own_thumb.as_ref().is_none_or(|(n, t)| Some(n) != own.as_ref() || t.w != tw) {
            let sf = Surface::new(buf.dc, tw, th);
            let name = own.unwrap_or_default();
            if let Some(i) = Image::from_file(&self.dir.join(&name)) {
                Canvas::hq(sf.dc).cover(&i, tw, th);
            }
            self.own_thumb = Some((name, sf));
        }
        for (n, i) in tiles.into_iter().enumerate() {
            let n = n as i32;
            self.wall_tile(c, buf, rect(f.x + n % cols * (tw + s(14)), top + n / cols * step, tw, th), i, k.page);
        }
        let (a, b) = if side {
            let x = f.x + 3 * (tw + s(14)) + s(4);
            (rect(x, top + th / 2 - s(41), bw[0], s(36)), rect(x, top + th / 2 + s(5), bw[1], s(36)))
        } else {
            (rect(f.x, top + h, bw[0], s(36)), rect(f.x + bw[0] + s(10), top + h, bw[1], s(36)))
        };
        self.pill(c, a, "", more, Hit::Set(BUTTON, 18), false);
        self.pill(c, b, "", pick, Hit::Set(BUTTON, 19), false);
    }

    /// The sites on a list, each with a button that removes it.
    fn site_rows(&mut self, c: &Canvas, f: &mut Flow, list: &[String], name: &str, key: u8) {
        let (k, area, right) = (self.col(), self.content, f.x + f.w);
        for (i, d) in list.iter().enumerate() {
            if !self.want(f, &[d, name]) {
                continue;
            }
            let r = self.next(c, f, self.s(52));
            let r = RECT { left: f.x, right, top: r.top, bottom: r.bottom - self.s(8) };
            if r.bottom > area.top && r.top < area.bottom {
                self.card(c, &r, 0.0);
                c.text(d, &RECT { left: r.left + self.s(18), right: right - self.s(56), ..r }, &self.fonts.ui, k.text, LEFT);
                self.button(c, rect(right - self.s(46), r.top + self.s(5), self.s(34), self.s(34)), "\u{E74D}", Hit::Set(key, i as u8), true, Some(k.dim));
            }
        }
    }

    /// Every setting of one section.
    fn paint_section(&mut self, c: &Canvas, buf: &Surface, f: &mut Flow, sec: usize) {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let area = self.content;
        let (ga, ac) = (self.grad().0, self.ac());
        let right = f.x + f.w;
        match sec {
            GENERAL => {
                self.set_pick(c, f, "Bahasa", "Bahasa halaman web ikut berubah setelah Madify dibuka ulang", &lang::LANGS.map(|l| l.0), self.set.lang, LANG);
                if crate::store::package().is_none() {
                    if self.is_default {
                        self.set_note(c, f, "Browser default", "Tautan dari aplikasi lain dibuka di Madify");
                    } else {
                        self.set_button(c, f, "Browser default", "Buka pengaturan Windows, lalu pilih Madify", "Jadikan default", 8, false);
                    }
                }
                self.group(f, "Pencarian");
                self.set_pick(c, f, "Mesin pencari", "Dipakai saat ketikan bukan alamat", &ENGINES.map(|e| e.0), self.engine_shown(), ENGINE);
                self.set_button(c, f, "Mesin pencari sendiri", "Misalnya SearXNG atau Kagi, lewat alamat pencariannya", "Tambah", 16, false);
                for (i, u) in self.set.searches.clone().iter().enumerate() {
                    if !self.want(f, &[u, "Mesin pencari sendiri"]) {
                        continue;
                    }
                    let r = self.next(c, f, s(64));
                    let r = RECT { left: f.x, right, top: r.top, bottom: r.bottom - s(8) };
                    if r.bottom > area.top && r.top < area.bottom {
                        let (h, on) = (Hit::Set(OWN_USE, i as u8), self.set.own_search() == Some(i));
                        let end = right - s(94);
                        self.card(c, &r, self.glow(h));
                        self.hits.push((r, h));
                        if on {
                            c.text("\u{E73E}", &rect(r.left + s(12), r.top, s(28), s(56)), &self.fonts.icon, ac, CENTER);
                        }
                        c.text(host_of(u).trim_start_matches("www."), &rect(r.left + s(46), r.top + s(7), end - r.left - s(46), s(22)), &self.fonts.bold, k.text, LEFT);
                        c.text(u, &rect(r.left + s(46), r.top + s(28), end - r.left - s(46), s(20)), &self.fonts.small, k.dim, LEFT);
                        self.button(c, rect(right - s(84), r.top + s(11), s(34), s(34)), "\u{E70F}", Hit::Set(OWN_EDIT, i as u8), true, Some(k.dim));
                        self.button(c, rect(right - s(46), r.top + s(11), s(34), s(34)), "\u{E74D}", Hit::Set(OWN_DROP, i as u8), true, Some(k.dim));
                    }
                }
                self.set_toggle(c, f, "Lengkapi alamat saat mengetik", "Dari bookmark dan situs yang pernah kamu buka, lalu tekan Enter", 18);
            }
            LOOK => {
                self.group(f, "Tema");
                self.set_themes(c, f);
                self.group(f, "Wallpaper");
                self.set_walls(c, buf, f);
                self.set_toggle(c, f, "Kawah Hidup", "Lava di wallpaper Kawah membesar saat memori naik, langitnya ikut jam", 3);
                self.group(f, "Jendela");
                self.set_pick(c, f, "Mode warna", "Otomatis mengikuti Windows. AMOLED memakai hitam pekat", &["Otomatis", "Gelap", "Terang", "AMOLED"], self.set.mode.min(3) as usize, MODE);
                let sel = SCALES.iter().position(|v| *v == self.set.scale).unwrap_or(1);
                self.set_pick(c, f, "Ukuran tampilan", "Tab, toolbar, dan menu. Halaman web tidak ikut", &["90%", "100%", "110%", "125%", "150%"], sel, SCALE);
                if self.set.scale != 100 {
                    self.set_toggle(c, f, "Bar atas tetap ukuran normal", "Tab dan toolbar tidak ikut diperbesar atau diperkecil", 20);
                }
                self.set_toggle(c, f, "Garis di bawah tab aktif", "Tanpa garis, tab aktif tetap terlihat dari warnanya", 19);
                self.set_toggle(c, f, "Tampilan ringkas", "Bar tab dan toolbar lebih pendek, halaman lebih luas", 10);
                self.set_toggle(c, f, "Gelapkan situs", "Situs tanpa mode gelap ikut gelap selama Madify memakai warna gelap", 15);
                self.set_button(c, f, "Tombol toolbar", "Pilih tombol yang tampil, atau klik kanan di toolbar", "Atur", 11, false);
                self.set_button(c, f, "Halaman awal", "Pilih yang tampil: jam, sapaan, bookmark, dan tombol", "Atur", 12, false);
                self.set_toggle(c, f, "Bar bookmark", "Deretan bookmark di bawah kotak alamat", 1);
                if self.set.bookmark_bar {
                    self.set_toggle(c, f, "Bar bookmark hanya di tab baru", "Disembunyikan saat membuka situs", 8);
                    self.set_toggle(c, f, "Bar bookmark hanya ikon", "Logo situs tanpa nama, jadi muat lebih banyak", 11);
                }
            }
            TABS => {
                self.set_toggle(c, f, "Tab vertikal", &trf("Tab berjajar ke bawah di sisi kiri. {}", &[&keys::text(Cmd::SideTabs)]), 5);
                if self.set.side_tabs {
                    let sel = if self.set.side_shut { 0 } else if self.set.side_slim { 2 } else { 1 };
                    self.set_pick(c, f, "Panel tab vertikal", "Arahkan kursor ke tepi kiri jendela untuk membukanya", &["Buka saat disentuh", "Selalu terbuka", "Hanya ikon"], sel, SIDE);
                }
                self.set_toggle(c, f, "Pulihkan tab saat Madify dibuka", "Halaman baru dimuat ketika tabnya diklik", 2);
                self.group(f, "Tab yang tidur");
                let sel = SLEEPS.iter().position(|v| *v == self.set.sleep_secs).unwrap_or(1);
                self.set_pick(c, f, "Tidurkan tab", "Kecuali yang bersuara atau mengunduh", &["15 dtk", "30 dtk", "1 mnt", "5 mnt"], sel, SLEEP);
                let sel = DISCARDS.iter().position(|v| *v == self.set.discard_min).unwrap_or(0);
                self.set_pick(c, f, "Lepas dari memori", "Paling hemat, tapi isian formulir hilang", &["Tidak", "5 mnt", "15 mnt", "30 mnt"], sel, DISCARD);
                self.set_button(c, f, "Situs yang tidak ditidurkan", "Tetap jalan di belakang, misalnya musik atau obrolan", "Tambah", 13, false);
                self.site_rows(c, f, &self.set.awake.clone(), "Situs yang tidak ditidurkan", UNWAKE);
                self.set_button(c, f, "Padamkan", "Tidurkan semua tab lain sekarang, tanpa menutupnya", "Padamkan", 5, false);
                self.group(f, "Tab Bara");
                let sel = BURNS.iter().position(|v| *v == self.set.burn_min).unwrap_or(1);
                self.set_pick(c, f, "Tab Bara: waktu hangus", "Tab privat yang menutup dirinya sendiri", &["5 menit", "10 menit", "30 menit", "1 jam"], sel, BURN);
                self.set_button(c, f, "Buka Tab Bara", &trf("Riwayat dan cookie-nya ikut hangus. {}", &[&keys::text(Cmd::Burn)]), "Nyalakan", 4, false);
            }
            LOADS_SEC => {
                let to = if self.set.downloads.is_empty() { crate::media::default_dir().display().to_string() } else { self.set.downloads.clone() };
                self.set_button(c, f, "Folder unduhan", &to, "Ganti", 14, false);
                self.set_toggle(c, f, "Tanya lokasi setiap mengunduh", "Pilih folder dan nama berkas sebelum unduhan dimulai", 13);
            }
            PRIVACY => {
                let n = engine::BLOCK_COUNT.get();
                self.set_toggle(c, f, "Blokir iklan dan pelacak", &trf("{} permintaan diblokir sejak Madify dibuka", &[&n]), 0);
                if self.set.adblock {
                    self.set_pick(c, f, "Iklan diblokir di", "Pilih situs yang memakai pemblokir iklan", &["Semua situs", "Kecuali daftar", "Hanya daftar"], self.set.block_at.min(2) as usize, BLOCK_AT);
                    if self.set.block_at != 0 {
                        let sub = if self.set.block_at == 1 { "Iklan di situs ini dibiarkan tampil" } else { "Iklan hanya diblokir di situs ini" };
                        self.set_button(c, f, "Daftar situs", sub, "Tambah", 20, false);
                        self.site_rows(c, f, &self.set.block_sites.clone(), "Daftar situs", UNBLOCK);
                    }
                }
                self.set_toggle(c, f, "Tahan video otomatis", "Video dan suara menunggu sampai kamu mengeklik halamannya", 12);
                self.set_toggle(c, f, "Notifikasi Windows", "Pesan dari situs yang kamu izinkan, unduhan selesai, dan versi baru", 17);
                if !self.set.certs.is_empty() {
                    self.set_note(c, f, "Situs dengan sertifikat bermasalah", "Kamu mengizinkannya, tetapi orang lain di jaringan bisa mengintip isinya");
                    self.site_rows(c, f, &self.set.certs.clone(), "Situs dengan sertifikat bermasalah", UNCERT);
                }
                self.set_button(c, f, "Riwayat", &trf("{} halaman tersimpan di komputer ini", &[&self.history.len()]), "Hapus riwayat", 0, false);
                self.set_button(c, f, "Cookie, cache, dan data situs", "Kamu akan keluar dari semua akun di Madify", "Hapus data", 1, false);
            }
            DNS_SEC => {
                if self.want(f, &DNS.map(|d| d.0)) {
                    let top = self.next(c, f, 0).top;
                    f.y = self.paint_dns(c, f.x, top, f.w);
                }
            }
            SPEED => {
                if self.want(f, &["Pemakaian memori", "Rincian"]) {
                    let y = self.next(c, f, s(124)).top;
                    let total = self.mem_total();
                    let ring = rect(f.x, y + s(4), s(92), s(92));
                    c.arc(&ring, s(9), op(k.hover), 0.0, 360.0);
                    c.arc(&ring, s(9), ga, -90.0, (360.0 * self.heat()).max(4.0));
                    c.text(&format!("{:.0}%", self.heat() * 100.0), &ring, &self.fonts.bold, k.text, CENTER);
                    let bw = c.text_width(tr("Rincian"), &self.fonts.semi) + s(64);
                    let (tx, tw) = (f.x + s(116), f.w - s(128) - bw);
                    c.text(&format!("{total} MB"), &rect(tx, y + s(6), tw, s(40)), &self.fonts.head, k.text, LEFT);
                    let asleep = self.tabs.iter().filter(|t| t.view.as_ref().is_some_and(|v| v.suspended)).count();
                    let unloaded = self.tabs.iter().filter(|t| t.page == Page::Web && t.view.is_none()).count();
                    let own = self.mem.first().map_or(0.0, |m| m.1 as f64 / 1048576.0);
                    c.text(&trf("Aplikasi Madify {} MB, sisanya mesin web", &[&format!("{own:.1}")]), &rect(tx, y + s(48), tw, s(22)), &self.fonts.ui, k.dim, LEFT);
                    c.text(&trf("{} tab tidur  ·  {} tab belum dimuat", &[&asleep, &unloaded]), &rect(tx, y + s(70), tw, s(22)), &self.fonts.ui, k.dim, LEFT);
                    self.pill(c, rect(right - bw, y + s(31), bw, s(38)), "\u{E950}", "Rincian", Hit::Set(BUTTON, 2), false);
                }
                let sel = LIMITS.iter().position(|v| *v == self.set.mem_limit).unwrap_or(2);
                self.set_pick(c, f, "Batas memori", "Lewat batas, tab lain langsung ditidurkan", &["Mati", "500 MB", "800 MB", "1.5 GB"], sel, LIMIT);
                self.set_toggle(c, f, "Kurangi penulisan ke SSD", "Cache web hanya di memori. Halaman yang pernah dibuka bisa dimuat lebih lama", 6);
                self.set_toggle(c, f, "Akselerasi hardware", "Matikan jika video buram atau tampilan situs rusak", 14);
            }
            KEYS => {
                let sub = "Klik salah satu di bawah, lalu tekan kombinasi tombol yang baru";
                if self.set.keys.is_empty() {
                    self.set_note(c, f, "Ubah pintasan", sub);
                } else {
                    self.set_button(c, f, "Ubah pintasan", sub, "Kembalikan bawaan", 17, false);
                }
                // Find in page belongs to the web engine, so it comes last and cannot be changed.
                let shown: Vec<usize> = (0..=keys::ACTS.len()).filter(|i| self.want(f, &[keys::ACTS.get(*i).map_or("Cari di halaman", |a| a.label)])).collect();
                if shown.is_empty() {
                    return;
                }
                let gap = s(10);
                let cols = if f.w >= s(620) { 2 } else { 1 };
                let cw = (f.w - (cols - 1) * gap) / cols;
                let top = self.next(c, f, (shown.len() as i32 + cols - 1) / cols * s(58) + gap).top + gap;
                for (n, i) in shown.into_iter().enumerate() {
                    let n = n as i32;
                    let r = rect(f.x + n % cols * (cw + gap), top + n / cols * s(58), cw, s(50));
                    if r.bottom < area.top || r.top > area.bottom {
                        continue;
                    }
                    let (name, names, h) = match keys::ACTS.get(i) {
                        Some(a) => (a.label, keys::names(keys::now(i)), Some(Hit::Set(KEY, i as u8))),
                        None => ("Cari di halaman", vec!["Ctrl".into(), "F".into()], None),
                    };
                    self.card(c, &r, h.map_or(0.0, |h| self.glow(h)));
                    if let Some(h) = h {
                        self.hits.push((r, h));
                    }
                    let mut kx = r.right - s(12);
                    for key in names.iter().rev() {
                        let kw = (c.text_width(key, &self.fonts.semi) + s(18)).max(s(30));
                        self.key_cap(c, rect(kx - kw, r.top + s(11), kw, s(27)), key, &self.fonts.semi);
                        kx -= kw + s(6);
                    }
                    c.text(tr(name), &RECT { left: r.left + s(18), top: r.top, right: kx, bottom: r.bottom }, &self.fonts.bold, if h.is_some() { k.text } else { k.dim }, LEFT);
                }
            }
            ACCOUNT => {
                f.also = "Google";
                if self.want(f, &["Akun", "Masuk dengan Google", "Keluar dari akun"]) {
                    let r = self.next(c, f, s(116));
                    self.account_card(c, rect(f.x, r.top, f.w, s(104)));
                }
                self.set_note(c, f, "Privasi akun", "Hanya nama, email, dan foto yang disimpan, di komputer ini saja");
                // Sync goes through the Google account, so it is left out of builds that cannot sign in.
                if self.account.is_some() || crate::google::config(&self.dir).is_some() {
                    self.set_toggle(c, f, "Sinkron antarperangkat (opsional)", "Menyalin bookmark, riwayat, dan pengaturan ke Google Drive milikmu", 7);
                }
                self.group(f, "Data");
                f.also = "Chrome Edge Firefox Brave Opera";
                self.set_button(c, f, "Impor dari browser lain", "Bookmark dan riwayat ikut pindah, juga cookie yang tidak dikunci browser itu. Bisa juga dari berkas HTML", "Impor", 9, false);
                if !self.private {
                    self.set_button(c, f, "Impor kata sandi", "Berkas CSV hasil ekspor dari browser atau pengelola kata sandi lain", "Impor", 15, false);
                }
                self.set_button(c, f, "Ekspor bookmark", "Berkas HTML yang bisa dibuka browser lain", "Ekspor", 10, false);
                let dir = self.dir.display().to_string();
                self.set_button(c, f, "Folder data", &dir, "Buka folder", 3, false);
            }
            _ => {
                f.also = "Madify WebView2";
                let v = trf("Versi {}", &[&env!("CARGO_PKG_VERSION")]);
                if self.want(f, &[&v]) {
                    let y = self.next(c, f, s(112)).top;
                    c.logo(f.x, y + s(4), s(84));
                    c.text("Madify", &rect(f.x + s(108), y + s(2), f.w - s(108), s(40)), &self.fonts.head, k.text, LEFT);
                    c.text(&v, &rect(f.x + s(108), y + s(42), f.w - s(108), s(24)), &self.fonts.bold, ac, LEFT);
                    let e = trf("Aplikasi ditulis dengan Rust  ·  Mesin web: WebView2 {}", &[&engine::version()]);
                    c.text(&e, &rect(f.x + s(108), y + s(66), f.w - s(108), s(24)), &self.fonts.ui, k.dim, LEFT);
                }
                if crate::store::package().is_none() {
                    self.set_toggle(c, f, "Beri tahu versi baru", "Madify menanyakan rilis terbaru ke GitHub", 4);
                }
                self.set_button(c, f, "Situs web Madify", "getmadify.github.io", "Buka", 21, false);
                self.set_button(c, f, "Putar ulang sambutan", "Animasi pembuka dan pilihan awal", "Putar", 6, false);
            }
        }
    }

    /// Width of the settings menu on the left. In a narrow window only its icons are left.
    fn nav_w(&self, w: i32) -> (bool, i32) {
        let wide = w >= self.s(820);
        (wide, self.s(if wide { 256 } else { 64 }))
    }

    /// Box around the search in the settings: in the menu, or above the settings when the menu is narrow.
    pub(super) fn find_rect(&self) -> RECT {
        let s = |v: i32| self.s(v);
        let w = self.content.right - self.content.left;
        let (wide, nw) = self.nav_w(w);
        if wide {
            rect(s(16), self.content.top + s(20), nw - s(32), s(38))
        } else {
            rect(nw + s(26), self.content.top + s(12), (w - nw - s(52)).max(s(120)), s(38))
        }
    }

    fn paint_settings(&mut self, buf: &Surface) {
        let c = Canvas::new(&buf);
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let area = self.content;
        let (ga, gb) = self.grad();
        let ac = self.ac();
        c.fill(&area, k.page);

        let (wide, nw) = self.nav_w(area.right);
        let side = if area.right >= s(1040) { s(60) } else { s(34) };
        let x = nw + side;
        let w = (area.right - x - side).clamp(s(200), s(860));
        let sec = self.section.min(SECTIONS.len() - 1);
        let words: Vec<String> = self.seek.to_lowercase().split_whitespace().map(str::to_string).collect();
        let finding = !words.is_empty();
        let pin = if wide { 0 } else { s(54) };
        let y0 = area.top + pin + s(26) - self.scroll;

        self.flat.set(true);
        self.last_row.set((i32::MIN, 0));
        let mut f = Flow { x, w, y: y0 + s(96), first: true, words, ..Default::default() };
        let (title, sub) = if finding {
            for (i, (name, ..)) in SECTIONS.iter().enumerate() {
                (f.place, f.sub, f.head) = (tr(name).into(), String::new(), Some(tr(name).into()));
                self.paint_section(&c, buf, &mut f, i);
            }
            if f.found == 0 {
                self.empty(&c, rect(x, f.y, w, s(160)), "\u{E721}", tr("Tidak ada pengaturan dengan kata itu"));
                f.y += s(160);
            }
            (tr("Cari pengaturan").to_string(), trf("{} pengaturan cocok", &[&f.found]))
        } else {
            self.paint_section(&c, buf, &mut f, sec);
            (tr(SECTIONS[sec].0).to_string(), tr(SECTIONS[sec].1).to_string())
        };
        self.flat.set(false);
        self.last_row.set((i32::MIN, 0));

        // title, with the Madify volcano at the far end
        let hill = if w >= s(480) { s(200) } else { 0 };
        c.text(&title, &rect(x, y0, w - hill, s(40)), &self.fonts.head, k.text, LEFT);
        c.text(&sub, &rect(x, y0 + s(40), w - hill, s(24)), &self.fonts.ui, k.dim, LEFT);
        if hill > 0 {
            c.volcano(&RECT { left: x + w - hill, top: y0 + s(4), right: x + w, bottom: y0 + s(68) }, op(lerp(k.page, ga, 0.24)), op(gb));
        }
        self.scroll_max = (f.y + self.scroll + s(28) - area.bottom).max(0);

        // the menu and the search box, drawn last so that they are always on top
        if !wide {
            c.fill(&RECT { bottom: area.top + pin, ..area }, k.page);
            self.hits.iter_mut().for_each(|(r, _)| r.top = r.top.max(area.top + pin));
        }
        c.fill(&RECT { right: nw, ..area }, k.page);
        c.fill(&RECT { left: nw - 1, right: nw, ..area }, k.hover);
        // In short windows the spacing tightens so that every entry stays visible.
        let top = area.top + if wide { s(64) } else { s(16) };
        let groups = SECTIONS.iter().filter(|x| !x.3.is_empty()).count() as i32;
        let full = area.bottom - top - s(12);
        let head = if wide && full >= groups * s(30) + SECTIONS.len() as i32 * s(28) { s(30) } else { 0 };
        let step = ((full - groups * head) / SECTIONS.len() as i32).clamp(s(20), s(42));
        let mut y = top;
        for (i, (name, _, g, group)) in SECTIONS.iter().enumerate() {
            if !group.is_empty() && head > 0 {
                c.text(tr(group), &rect(s(28), y, nw - s(40), head), &self.fonts.small, k.dim, LEFT);
                y += head;
            }
            let hit = Hit::Nav(i);
            let edge = if wide { s(16) } else { s(9) };
            let r = rect(edge, y, nw - 2 * edge, step - s(3).min(step / 8));
            y += step;
            let v = self.glow(hit);
            let on = i == sec && !finding;
            if on {
                c.round2(&r, s(10), 0x59 << 24 | ga & 0xffffff, 0x2b << 24 | gb & 0xffffff);
            } else if v > 0.0 {
                c.round(&r, s(10), ((v * 255.0) as u32) << 24 | k.field);
            }
            let fg = if on { k.text } else { lerp(k.dim, k.text, v.max(0.5)) };
            c.text(g, &rect(r.left + s(12), r.top, s(22), r.bottom - r.top), &self.fonts.icon, if on { ac } else { lerp(k.dim, k.text, v) }, CENTER);
            if wide {
                c.text(tr(name), &rect(r.left + s(46), r.top, r.right - r.left - s(54), r.bottom - r.top), &self.fonts.bold, fg, LEFT);
            }
            self.hits.push((r, hit));
        }
        self.paint_seek_box(&c, self.find_rect(), "Cari pengaturan");
    }

    /// Gradient title ribbon, 88 high, with the Madify volcano. `taken` = width used by buttons at the right end.
    pub(super) fn hero(&self, c: &Canvas, r: RECT, title: &str, sub: &str, taken: i32) {
        let s = |v: i32| self.s(v);
        let (a, b) = self.grad();
        let (a, b) = (a & 0xffffff, b & 0xffffff);
        // Darker behind the title, so that white stays readable in every theme.
        let (d0, d1) = (op(lerp(a, 0, 0.22)), op(lerp(a, 0, 0.18)));
        c.ribbon(&r, s(16), &[(d0, 0.0), (d0, 0.12), (d1, 0.26), (op(lerp(a, b, 0.28)), 0.62), (op(b), 1.0)]);
        let mut right = r.right - s(20) - taken;
        if right - r.left >= s(560) {
            c.volcano(&RECT { left: right - s(240), top: r.top + s(10), right, bottom: r.bottom }, 0xd11d1020, op(b));
            right -= s(240);
        }
        let w = right - r.left - s(36);
        c.text(title, &rect(r.left + s(24), r.top + s(13), w, s(38)), &self.fonts.head, 0xffffff, LEFT);
        c.text(sub, &rect(r.left + s(24), r.top + s(50), w, s(22)), &self.fonts.bold, 0xffffff, LEFT);
    }

    /// One key of a shortcut, drawn as a key cap.
    fn key_cap(&self, c: &Canvas, r: RECT, name: &str, font: &Font) {
        let (k, s) = (self.col(), |v: i32| self.s(v));
        c.round(&RECT { bottom: r.bottom + s(2), ..r }, s(7), op(lerp(k.hover, self.ac(), 0.35)));
        c.round(&r, s(7), op(k.hover));
        c.text(name, &r, font, k.text, CENTER);
    }

    /// Card for a list that is still empty.
    pub(super) fn empty(&self, c: &Canvas, r: RECT, glyph: &str, text: &str) {
        let s = |v: i32| self.s(v);
        self.card(c, &r, 0.0);
        self.chip(c, (r.left + r.right) / 2 - s(26), r.top + s(56), s(52), glyph);
        c.text(text, &rect(r.left + s(16), r.top + s(94), r.right - r.left - s(32), s(32)), &self.fonts.bold, self.col().dim, CENTER);
    }

    /// Thumbnails of every theme, rebuilt when their size changes.
    pub(super) fn make_thumbs(&mut self, dc: HDC, w: i32, h: i32) {
        if self.thumbs.first().is_none_or(|t| t.w != w || t.h != h) {
            self.thumbs = (0..scene::NAMES.len())
                .map(|i| Surface::from_pixels(dc, &scene::render(i, 0.5, 3, w as usize, h as usize), w, h))
                .collect();
        }
    }

    /// One wallpaper tile; the index after the last theme means the user's own image. `bg` = the color behind it.
    pub(super) fn wall_tile(&mut self, c: &Canvas, buf: &Surface, r: RECT, i: usize, bg: u32) {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let (ga, gb) = self.grad();
        let ac = self.ac();
        let hit = Hit::Set(WALL, i as u8);
        let (last, plain) = (i == OWN_TILE, i == PLAIN_TILE);
        let own = self.set.wallpaper.starts_with("file:");
        let on = if last { own } else if plain { self.plain_wall() } else { self.set.wallpaper == format!("tema:{i}") };
        let g = self.glow(hit);
        if plain {
            c.fill(&r, k.page);
        } else if last && !own {
            c.fill(&r, k.page);
            c.text("\u{E710}", &r, &self.fonts.big, lerp(k.dim, ac, g), CENTER);
        } else if last {
            if let Some((_, t)) = &self.own_thumb {
                t.place(buf, r.left, r.top);
            }
        } else {
            self.thumbs[i].place(buf, r.left, r.top);
        }
        c.corners(&r, s(14), op(bg));
        if plain || last && !own {
            // These two have the color of the page, so an outline shows where they are.
            c.ring(&r, s(14), 1, op(k.hover), op(k.hover));
        }
        if on {
            c.ring(&inset(&r, -s(3)), s(17), s(3), ga, gb);
            let b = rect(r.right - s(32), r.top + s(8), s(24), s(24));
            c.round2(&b, s(12), ga, gb);
            c.text("\u{E73E}", &b, &self.fonts.tiny, 0xffffff, CENTER);
        } else if g > 0.0 {
            let a = ((g * 255.0) as u32) << 24;
            c.ring(&inset(&r, -s(2)), s(16), s(2), a | ga & 0xffffff, a | gb & 0xffffff);
        }
        let name = if last { "Gambar sendiri" } else if plain { "Polos" } else { scene::NAMES[i] };
        c.text(tr(name), &rect(r.left + s(4), r.bottom + s(5), r.right - r.left - s(8), s(24)), &self.fonts.semi, if on { k.text } else { lerp(k.dim, k.text, g) }, LEFT);
        self.hits.push((RECT { bottom: r.bottom + s(28), ..r }, hit));
    }

    pub(super) fn accent_row(&mut self, c: &Canvas, r: RECT) {
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let left = r.right - s(14) - THEMES.len() as i32 * s(37);
        self.row_card(c, r, "Tema", THEMES[self.set.accent.min(THEMES.len() - 1)].0, left, 0.0);
        for (i, a) in THEMES.iter().enumerate() {
            let hit = Hit::Set(ACCENT, i as u8);
            let d = rect(left + i as i32 * s(37) + s(5), r.top + s(20), s(28), s(28));
            let g = self.glow(hit);
            if self.set.accent == i {
                c.ring(&inset(&d, -s(4)), s(18), s(2), op(a.1), op(a.2));
            }
            let p = inset(&d, s(2) - (g * s(2) as f32) as i32);
            c.round2(&p, (p.right - p.left) / 2, op(a.1), op(a.2));
            if self.set.accent == i {
                c.text("\u{E73E}", &d, &self.fonts.icon, 0xffffff, CENTER);
            }
            self.hits.push((d, hit));
        }
    }

    // ---- DNS ----

    /// The chosen DoH address; empty means the system default.
    pub(super) fn dns_url(&self) -> String {
        match self.set.dns {
            0 => String::new(),
            i if i < DNS.len() - 1 => DNS[i].2.into(),
            _ => self.set.dns_own.clone(),
        }
    }

    fn pick_dns(&mut self, i: usize) {
        let own = DNS.len() - 1;
        if i >= own && (self.set.dns_own.is_empty() || self.set.dns == own) {
            // The address is typed into the address box, the only permanent input box in Madify.
            self.set_edit("dns:https://");
            self.typed = true;
            unsafe {
                let _ = SetFocus(Some(self.edit));
                SendMessageW(self.edit, 0x00B1, Some(WPARAM(99)), Some(LPARAM(99))); // EM_SETSEL: cursor at the end
            }
            return;
        }
        self.set.dns = i.min(own);
    }

    /// Handle "dns:https://…" typed by the user. True when it really was a DNS command.
    pub(super) fn typed_dns(&mut self, t: &str) -> bool {
        let Some(v) = t.trim().strip_prefix("dns:") else { return false };
        match store::doh_url(v) {
            Some(u) => {
                self.set.dns_own = u;
                self.set.dns = DNS.len() - 1;
                self.save_settings();
            }
            None => self.modals.push(Modal::Msg(tr("Alamat DNS harus berupa server DoH, contohnya dns:https://dns.google/dns-query").into())),
        }
        self.typed = false;
        self.shown_url.1 = "\0".into();
        self.section = DNS_SEC;
        self.open_page(Page::Settings);
        true
    }

    fn paint_dns(&mut self, c: &Canvas, x: i32, mut y: i32, w: i32) -> i32 {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let gap = s(12);
        let (ga, gb) = self.grad();
        let cols = if w >= s(640) { 4 } else { 2 };
        let tw = (w - (cols - 1) * gap) / cols;
        for (i, d) in DNS.iter().enumerate() {
            let r = rect(x + (i as i32 % cols) * (tw + gap), y + (i as i32 / cols) * (s(100) + gap), tw, s(100));
            let hit = Hit::Set(DNSKEY, i as u8);
            let on = self.set.dns == i;
            let g = self.glow(hit);
            if on {
                c.round2(&inset(&r, -s(2)), s(18), ga, gb);
                c.round(&r, s(16), op(lerp(k.field, k.hover, g * 0.35)));
            } else {
                self.card(c, &r, g);
            }
            let glyph = match i { 0 => "\u{E7F8}", 3 => "\u{EA18}", 4 => "\u{E733}", 6 => "\u{E716}", 7 => "\u{E70F}", _ => "\u{E774}" };
            self.chip(c, r.left + s(14), r.top + s(30), s(34), glyph);
            if on {
                c.text("\u{E73E}", &rect(r.right - s(38), r.top + s(16), s(28), s(28)), &self.fonts.icon, self.ac(), CENTER);
            }
            let sub = if i + 1 < DNS.len() { tr(d.1) } else if self.set.dns_own.is_empty() { tr("Server DoH pilihanmu") } else { host_of(&self.set.dns_own) };
            c.text(tr(d.0), &rect(r.left + s(16), r.top + s(50), tw - s(28), s(24)), &self.fonts.bold, k.text, LEFT);
            c.text(sub, &rect(r.left + s(16), r.top + s(72), tw - s(28), s(20)), &self.fonts.small, k.dim, LEFT);
            self.hits.push((r, hit));
        }
        y += (DNS.len() as i32 + cols - 1) / cols * (s(100) + gap);
        let r = rect(x - s(18), y, w + s(36), s(68));
        if self.env.is_some() && engine::dns_active() != self.dns_url() {
            self.button_row(c, r, "Terapkan sekarang", "Semua halaman yang terbuka akan dimuat ulang", "Terapkan", 7, true);
        } else {
            let safe = if self.set.dns == 0 { "DNS Windows kamu tidak diubah" } else { "Terenkripsi, dan hanya berlaku di Madify" };
            let t = if self.set.dns == 0 { "DNS bawaan sistem dipakai" } else { "DNS pilihanmu dipakai" };
            self.row_card(c, r, t, safe, r.right - s(18), 0.0);
        }
        y + s(68) + s(10)
    }

    // ---- error page ----

    fn paint_error(&mut self, c: &Canvas, title: &str, sub: &str) {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let a = self.content;
        c.fill(&a, k.page);
        let w = s(620).min(a.right - s(40));
        let x = (a.right - w) / 2;
        let y = ((a.top + a.bottom) / 2 - s(170)).max(a.top + s(16));
        self.card(c, &rect(x, y, w, s(320)), 0.0);
        let (ga, gb) = self.grad();
        c.round2(&rect(a.right / 2 - s(40), y + s(30), s(80), s(80)), s(26), 0x38 << 24 | ga & 0xffffff, 0x38 << 24 | gb & 0xffffff);
        c.logo(a.right / 2 - s(24), y + s(46), s(48));
        c.text(tr(title), &rect(x + s(16), y + s(126), w - s(32), s(40)), &self.fonts.head, k.text, CENTER);
        let host = host_of(&self.tabs[self.active].url).to_string();
        c.text(&host, &rect(x + s(16), y + s(166), w - s(32), s(24)), &self.fonts.semi, self.ac(), CENTER);
        c.text(tr(sub), &rect(x + s(16), y + s(192), w - s(32), s(24)), &self.fonts.ui, k.dim, CENTER);
        let bw = c.text_width(tr("Coba lagi"), &self.fonts.semi) + s(70);
        let risky = sub == engine::BAD_CERT;
        let dw = c.text_width(tr(if risky { "Tetap buka" } else { "Pilih DNS" }), &self.fonts.semi) + s(70);
        let l = a.right / 2 - (bw + dw + s(10)) / 2;
        self.pill(c, rect(l, y + s(242), bw, s(42)), "\u{E72C}", "Coba lagi", Hit::Reload, true);
        let (glyph, name, hit) = if risky { ("\u{E7BA}", "Tetap buka", Hit::TrustCert) } else { ("\u{E774}", "Pilih DNS", Hit::PickDns) };
        self.pill(c, rect(l + bw + s(10), y + s(242), dw, s(42)), glyph, name, hit, false);
    }

    pub(super) fn mode_row(&mut self, c: &Canvas, r: RECT) {
        let sel = self.set.mode.min(3) as usize;
        self.pick_row(c, r, "Mode warna", "Otomatis mengikuti Windows. AMOLED memakai hitam pekat", &["Otomatis", "Gelap", "Terang", "AMOLED"], sel, MODE);
    }

    pub(super) fn limit_row(&mut self, c: &Canvas, r: RECT) {
        let sel = LIMITS.iter().position(|v| *v == self.set.mem_limit).unwrap_or(2);
        self.pick_row(c, r, "Batas memori", "Lewat batas, tab lain langsung ditidurkan", &["Mati", "500 MB", "800 MB", "1.5 GB"], sel, LIMIT);
    }

    /// A row with a segmented choice on the right.
    #[allow(clippy::too_many_arguments)]
    /// The built-in search engine to mark as chosen; past the end when the user's own is in use.
    pub(super) fn engine_shown(&self) -> usize {
        if self.set.own_search().is_some() { ENGINES.len() } else { self.set.engine }
    }

    pub(super) fn pick_row(&mut self, c: &Canvas, r: RECT, title: &str, sub: &str, labels: &[&str], sel: usize, key: u8) {
        let right = r.right - self.s(18);
        let l = self.probe(c, right, labels);
        self.row_card(c, r, title, sub, l, 0.0);
        self.segments(c, right, (r.top + r.bottom) / 2, labels, sel, key);
    }

    /// Left edge of a segmented choice, without drawing it.
    pub(super) fn probe(&self, c: &Canvas, right: i32, labels: &[&str]) -> i32 {
        right - self.s(8) - labels.iter().map(|l| c.text_width(tr(l), &self.fonts.semi) + self.s(26)).sum::<i32>()
    }

    pub(super) fn toggle_row(&mut self, c: &Canvas, r: RECT, title: &str, sub: &str, i: usize) {
        let hit = Hit::Set(TOGGLE, i as u8);
        let right = r.right - self.s(18);
        self.row_card(c, r, title, sub, right - self.s(50), self.glow(hit));
        self.toggle(c, right, (r.top + r.bottom) / 2, i);
        self.hits.push((r, hit));
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn button_row(&mut self, c: &Canvas, r: RECT, title: &str, sub: &str, label: &str, id: u8, main: bool) {
        let bw = c.text_width(tr(label), &self.fonts.semi) + self.s(40);
        let right = r.right - self.s(18);
        self.row_card(c, r, title, sub, right - bw, 0.0);
        let cy = (r.top + r.bottom) / 2;
        self.pill(c, rect(right - bw, cy - self.s(18), bw, self.s(36)), "", label, Hit::Set(BUTTON, id), main);
    }

    fn toggle_drive(&mut self) {
        self.set.drive_sync = !self.set.drive_sync;
        if !self.set.drive_sync {
            self.forget_sync(); // the Drive permission is removed from this computer too
        } else if self.refresh.is_some() {
            self.start_sync();
        } else {
            let m = if self.account.is_some() { "Keluar dari akun lalu masuk lagi, supaya Google menanyakan izin Drive." } else { "Sinkron mulai setelah kamu masuk dengan Google." };
            self.modals.push(Modal::Msg(tr(m).into()));
        }
    }

    pub(super) fn set_option(&mut self, key: u8, v: u8) {
        let i = v as usize;
        match key {
            WALL if i < scene::NAMES.len() => self.handle(Ev::Wallpaper(format!("tema:{i}"))),
            WALL if i == PLAIN_TILE => self.handle(Ev::Wallpaper(PLAIN.into())),
            WALL => self.modals.push(Modal::PickImage),
            ACCENT => {
                self.set.accent = i.min(THEMES.len() - 1);
                self.apply_mode();
            }
            UNWAKE if i < self.set.awake.len() => {
                self.set.awake.remove(i);
            }
            UNWAKE => {}
            BLOCK_AT => {
                self.set.block_at = v.min(2);
                self.switch_blocker();
            }
            UNBLOCK if i < self.set.block_sites.len() => {
                self.set.block_sites.remove(i);
                self.switch_blocker();
            }
            UNBLOCK => {}
            UNCERT if i < self.set.certs.len() => {
                self.set.certs.remove(i);
                engine::set_certs(&self.set.certs);
                if let Some(v) = self.tabs.iter().find_map(|t| t.view.as_ref()) {
                    v.forget_certs();
                }
            }
            UNCERT => {}
            DNSKEY => self.pick_dns(i),
            MODE => {
                self.set.mode = v;
                self.apply_mode();
            }
            SCALE => {
                self.set.scale = SCALES[i.min(4)];
                self.rescale();
            }
            SLEEP => self.set.sleep_secs = SLEEPS[i.min(3)],
            DISCARD => self.set.discard_min = DISCARDS[i.min(3)],
            SIDE => {
                (self.set.side_shut, self.set.side_slim) = (i == 0, i == 2);
                self.side_show(false);
            }
            LIMIT => self.set.mem_limit = LIMITS[i.min(3)],
            BURN => self.set.burn_min = BURNS[i.min(3)],
            LANG => {
                self.set.lang = i.min(lang::LANGS.len() - 1);
                lang::set(self.set.lang);
                self.turn_around();
            }
            ENGINE => {
                self.set.engine = i.min(ENGINES.len() - 1);
                self.set.search_own.clear();
            }
            OWN_USE => {
                if let Some(u) = self.set.searches.get(i) {
                    self.set.search_own = u.clone();
                }
            }
            OWN_EDIT => self.handle(Ev::SearchEdit(i)),
            OWN_DROP if i < self.set.searches.len() => {
                if self.set.searches.remove(i) == self.set.search_own {
                    self.set.search_own.clear();
                }
            }
            OWN_DROP => {}
            KEY => self.open_keys(i.min(keys::ACTS.len() - 1)),
            TOGGLE => match i {
                0 => {
                    self.set.adblock = !self.set.adblock;
                    self.switch_blocker();
                }
                1 => self.set.bookmark_bar = !self.set.bookmark_bar,
                2 => self.set.restore = !self.set.restore,
                3 => self.set.live_wall = !self.set.live_wall,
                5 => self.side_turn(),
                8 => self.set.bar_home = !self.set.bar_home,
                9 => self.set.side_slim = !self.set.side_slim,
                10 => self.set.compact = !self.set.compact,
                11 => self.set.mark_icons = !self.set.mark_icons,
                12 => {
                    self.set.no_autoplay = !self.set.no_autoplay;
                    self.sync_still();
                }
                7 => self.toggle_drive(),
                6 => {
                    self.set.ram_cache = !self.set.ram_cache;
                    self.ask_engine();
                }
                13 => {
                    self.set.ask_dl = !self.set.ask_dl;
                    engine::ASK.set(self.set.ask_dl);
                }
                14 => {
                    self.set.no_gpu = !self.set.no_gpu;
                    self.ask_engine();
                }
                15 => {
                    self.set.web_dark = !self.set.web_dark;
                    self.apply_mode();
                }
                16 => self.set.plain_icons = !self.set.plain_icons,
                17 => self.set.no_notes = !self.set.no_notes,
                18 => self.set.no_complete = !self.set.no_complete,
                19 => self.set.no_line = !self.set.no_line,
                20 => {
                    self.set.bar_fixed = !self.set.bar_fixed;
                    self.rescale();
                }
                _ => self.set.updates = !self.set.updates,
            },
            _ => match i {
                0 => self.modals.push(Modal::ConfirmClearHistory),
                1 => self.modals.push(Modal::ConfirmClearData),
                2 => self.open_page(Page::Memory),
                3 => {
                    let _ = std::process::Command::new("explorer.exe").arg(&self.dir).spawn();
                }
                4 => self.command(Cmd::Burn),
                21 => self.open_new("https://getmadify.github.io/"),
                6 => self.intro_start(),
                7 => self.restart_engine(),
                8 => {
                    if let Err(e) = crate::shell::ask_default() {
                        self.modals.push(Modal::Msg(format!("{}\n\n{e}", tr("Pengaturan Windows tidak bisa dibuka."))));
                    }
                }
                9 => self.modals.push(Modal::ImportMenu),
                15 => self.modals.push(Modal::ImportPass),
                11 => self.modals.push(Modal::ToolMenu),
                12 => self.modals.push(Modal::HomeMenu),
                13 => self.open_name(AWAKE_NEW, ""),
                20 => self.open_name(BLOCK_NEW, ""),
                16 => {
                    self.search_for = None;
                    self.open_name(SEARCH_NEW, "");
                }
                14 => self.modals.push(Modal::DownloadDir),
                10 => self.modals.push(Modal::ExportMarks),
                18 => self.walls_all = !self.walls_all,
                19 => self.modals.push(Modal::PickImage),
                17 => {
                    self.set.keys.clear();
                    keys::set(&[]);
                    self.save_settings();
                }
                _ => self.handle(Ev::Douse),
            },
        }
        if key != BUTTON {
            self.save_settings();
        }
    }

    /// Offer to restart the engine when it still runs with the old settings.
    fn ask_engine(&mut self) {
        if self.env.is_some() && self.engine_differs() {
            self.modals.push(Modal::AskEngineRestart);
        }
    }

    // ---- history, bookmarks, memory ----

    fn paint_list(&mut self, buf: &Surface) {
        let c = Canvas::new(&buf);
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let area = self.content;
        let (ga, gb) = self.grad();
        c.fill(&area, k.page);
        let page = self.tabs[self.active].page;
        let w = s(860).min(area.right - s(40));
        let x = (area.right - w) / 2;
        let rh = s(64);
        let marks = if page == Page::Bookmarks { self.mark_rows() } else { Vec::new() };
        let n = if page == Page::Bookmarks { marks.len() } else { self.row_count() };
        let finding = page == Page::Bookmarks && !self.seek.trim().is_empty();
        let pin = if self.seek_shown() { s(48) } else { 0 };
        let from = self.hits.len();
        self.scroll_max = (pin + s(130) + n as i32 * rh + s(20) - (area.bottom - area.top)).max(0);
        let y0 = area.top + pin + s(20) - self.scroll;
        let hero = rect(x, y0, w, s(88));
        let (glyph, sub) = match page {
            Page::Bookmarks if finding => ("\u{E721}", trf("{} bookmark cocok", &[&n])),
            Page::History => ("\u{E81C}", trf("{} kunjungan tersimpan di komputer ini", &[&n])),
            Page::Bookmarks if self.open_dir().is_empty() => ("\u{E735}", trf("{} situs tersimpan", &[&self.marks.len()])),
            Page::Bookmarks => ("\u{E8B7}", trf("{} situs tersimpan", &[&(n - 1)])),
            _ => ("\u{E950}", trf("Total {} MB  ·  diperbarui otomatis", &[&self.mem_total()])),
        };
        let head = match page {
            Page::Bookmarks if !finding && !self.open_dir().is_empty() => self.open_dir().to_string(),
            _ => tr(page.info().map_or("", |p| p.2)).to_string(),
        };
        let button = match page {
            Page::History if n > 0 => tr("Hapus semua"),
            Page::Bookmarks => tr("Tambah"),
            _ => "",
        };
        let bw = if button.is_empty() { 0 } else { c.text_width(button, &self.fonts.semi) + s(62) };
        self.hero(&c, hero, &head, &sub, bw);
        if page == Page::History && n > 0 {
            self.pill(&c, rect(hero.right - s(20) - bw, y0 + s(25), bw, s(38)), "\u{E74D}", "Hapus semua", Hit::ClearHistory, false);
        } else if page == Page::Bookmarks {
            self.pill(&c, rect(hero.right - s(20) - bw, y0 + s(25), bw, s(38)), "\u{E710}", "Tambah", Hit::AddMark, false);
        }
        let y1 = y0 + s(100);
        if n == 0 {
            let m = if page == Page::History { tr("Belum ada riwayat") } else if finding { tr("Tidak ada bookmark dengan judul atau alamat itu") } else { tr("Belum ada bookmark. Klik bintang di kotak alamat untuk menambah.") };
            self.empty(&c, rect(x, y1, w, s(160)), glyph, m);
        }
        let first = ((area.top - y1) / rh).max(0) as usize;
        for i in first..n {
            let y = y1 + i as i32 * rh;
            if y > area.bottom {
                break;
            }
            let (title, sub, right, del) = self.row(i, &marks);
            let r = rect(x, y, w, rh - s(8));
            let g = self.glow(Hit::Row(i)).max(self.glow(Hit::RowDel(i)));
            self.card(&c, &r, if page == Page::Memory { 0.0 } else { g });
            if page != Page::Memory {
                self.hits.push((r, Hit::Row(i)));
            }
            let cy = (r.top + r.bottom) / 2;
            let mut end = r.right - s(16);
            let mut l = x + s(18);
            if page == Page::Memory {
                self.chip(&c, l, cy, s(34), if i == 0 { "\u{ECAD}" } else { "\u{E950}" });
                l += s(48);
                let max = self.mem.iter().map(|m| m.1).max().unwrap_or(1).max(1);
                let full = s(240).min(w / 3);
                let bar = rect(end - s(84) - full, cy - s(4), full, s(8));
                c.round(&bar, s(4), op(k.hover));
                let bw = (full as u64 * self.mem[i].1 / max) as i32;
                c.round2(&rect(bar.left, bar.top, bw.max(s(8)), s(8)), s(4), ga, gb);
                c.text(&right, &rect(end - s(78), r.top, s(78), r.bottom - r.top), &self.fonts.semi, k.text, RIGHT);
                end = bar.left - s(12);
            } else {
                match marks.get(i) {
                    Some(e) => self.mark_badge(&c, *e, l, cy - s(13), s(26)),
                    None => self.badge(&c, &sub, &title, l, cy - s(13), s(26), self.logo(logo_key(&sub)).as_ref()),
                }
                l += s(42);
                if del {
                    let d = rect(end - s(32), cy - s(16), s(32), s(32));
                    let v = self.glow(Hit::RowDel(i));
                    if v > 0.0 {
                        c.round(&d, s(10), ((v * 255.0) as u32) << 24 | 0xe0263c);
                    }
                    if g > 0.0 {
                        c.text("\u{E74D}", &d, &self.fonts.icon, lerp(k.dim, 0xffffff, v), CENTER);
                    }
                    self.hits.push((d, Hit::RowDel(i)));
                    end -= s(42);
                }
                if !right.is_empty() {
                    let tw = c.text_width(&right, &self.fonts.small) + s(4);
                    c.text(&right, &rect(end - tw, r.top, tw, r.bottom - r.top), &self.fonts.small, k.dim, RIGHT);
                    end -= tw + s(12);
                }
            }
            let title = if title.is_empty() { &sub } else { &title };
            if sub.is_empty() {
                c.text(title, &RECT { left: l, top: r.top, right: end, bottom: r.bottom }, &self.fonts.bold, k.text, LEFT);
            } else {
                c.text(title, &RECT { left: l, top: cy - s(21), right: end, bottom: cy + s(1) }, &self.fonts.bold, k.text, LEFT);
                c.text(&sub, &RECT { left: l, top: cy, right: end, bottom: cy + s(20) }, &self.fonts.small, k.dim, LEFT);
            }
        }
        if pin > 0 {
            self.paint_seek(&c, from);
        }
    }

    pub fn paint_suggest(&self, dc: HDC) {
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(self.popup, &mut r) };
        let buf = Surface::new(dc, r.right, r.bottom);
        let k = self.col();
        let c = Canvas::new(&buf);
        c.fill(&r, k.field);
        let h = self.s(40);
        for (i, b) in self.sugg.iter().enumerate() {
            let y = i as i32 * h;
            if i as i32 == self.sugg_sel {
                c.round(&rect(self.s(4), y + self.s(2), r.right - self.s(8), h - self.s(4)), self.s(8), op(k.hover));
            }
            self.badge(&c, &b.url, &b.title, self.s(12), y + self.s(12), self.s(16), self.logo(logo_key(&b.url)).as_ref());
            let x = self.s(38);
            let w = r.right - x - self.s(DROP + 4);
            c.text("\u{E8BB}", &rect(r.right - self.s(DROP), y, self.s(DROP - 6), h), &self.fonts.icon, k.dim, CENTER);
            c.text(&b.title, &rect(x, y + self.s(3), w, self.s(18)), &self.fonts.ui, k.text, LEFT);
            c.text(&b.url, &rect(x, y + self.s(20), w, self.s(16)), &self.fonts.small, k.dim, LEFT);
        }
        buf.copy_to(dc, 0, 0);
    }

    // ---- menus and dialogs ----

    /// Turn menu and dialog requests into our own windows; the rest goes back to the queue.
    pub(super) fn flush_modals(&mut self) {
        for m in std::mem::take(&mut self.modals) {
            let item = |glyph, text: &str, key: &str, ev| Item { look: Look::Row, glyph, text: tr(text).into(), key: key.into(), on: false, ev };
            // The shortcut shown is the one in use; `key` is for commands without a changeable one.
            let cmd = |glyph, text: &str, key: &str, c| {
                let own = keys::text(c);
                item(glyph, text, if own.is_empty() { key } else { &own }, Some(Ev::Cmd(c)))
            };
            let sep = || Item { look: Look::Row, glyph: "", text: String::new(), key: String::new(), on: false, ev: None };
            match m {
                Modal::MainMenu => {
                    let t = &self.tabs[self.active];
                    let zoom = t.view.as_ref().filter(|_| t.page == Page::Web).map(|v| v.zoom_now());
                    let slim = |glyph, text: &str, c| Item { look: Look::Slim, ..cmd(glyph, text, "", c) };
                    let half = |glyph, text: &str, c| Item { look: Look::Half, ..cmd(glyph, text, "", c) };
                    let step = |glyph, text: &str, c| Item { look: Look::Zoom, ev: zoom.map(|_| Ev::Cmd(c)), ..item(glyph, text, "", None) };
                    let foot = |glyph, text: &str, ev| Item { look: Look::Foot, ..item(glyph, text, "", Some(ev)) };
                    let mut v = vec![
                        slim("\u{E710}", "Tab baru", Cmd::NewTab),
                        slim("\u{E727}", "Jendela privat", Cmd::Private),
                        slim("\u{ECAD}", "Tab Bara", Cmd::Burn),
                        slim("\u{E7A7}", "Buka lagi tab tertutup", Cmd::Reopen),
                        sep(),
                        step("\u{E738}", "", Cmd::ZoomOut),
                        step("", &format!("{:.0}%", zoom.unwrap_or(1.0) * 100.0), Cmd::ZoomReset),
                        step("\u{E710}", "", Cmd::ZoomIn),
                        Item { look: Look::Zoom, ..item("\u{E740}", "", "", Some(Ev::Cmd(Cmd::Fullscreen))) },
                        half("\u{F2B7}", if t.translated { "Tampilkan halaman asli" } else { "Terjemahkan" }, Cmd::Translate),
                        half("\u{E736}", "Mode Baca", Cmd::Reader),
                        half("\u{E8A7}", "Jendela kecil", Cmd::Pip),
                        half("\u{E714}", "Unduh media", Cmd::Media),
                        half("\u{E74E}", "Simpan", Cmd::SavePage),
                        Item { key: "Ctrl+P".into(), ..half("\u{E749}", "Cetak", Cmd::Print) },
                        sep(),
                        half("\u{E81C}", "Riwayat", Cmd::History),
                        half("\u{E734}", "Bookmark", Cmd::Bookmarks),
                        half("\u{E896}", "Unduhan", Cmd::Downloads),
                        half("\u{EA86}", "Ekstensi", Cmd::Extensions),
                        foot("\u{ECAD}", &format!("{} MB", self.mem_total()), Ev::Cmd(Cmd::Memory)),
                        foot("\u{E771}", "Tema", Ev::Section(LOOK)),
                        foot("\u{E77B}", "Profil", Ev::ProfileMenu),
                        foot("\u{E713}", "Pengaturan", Ev::Cmd(Cmd::Settings)),
                        foot("\u{E7E8}", "Keluar", Ev::Cmd(Cmd::Quit)),
                    ];
                    self.widen(&mut v, 318);
                    self.open_menu(v, 318, 1, Some(Hit::Menu));
                }
                Modal::ProfileMenu => {
                    let cur = self.current_profile();
                    let row = |name: String, on: bool, ev| Item { look: Look::Row, glyph: "\u{E77B}", text: name, key: String::new(), on, ev: Some(ev) };
                    let mut v = vec![
                        Item { look: Look::Banner, ..item("", "Tiap profil punya bookmark, riwayat, dan akun sendiri", "", None) },
                        row(tr("Utama").to_string(), cur == "default", Ev::SwitchProfile("default".into())),
                    ];
                    for p in crate::store::profiles() {
                        let on = cur == p;
                        v.push(row(p.clone(), on, Ev::SwitchProfile(p)));
                    }
                    v.push(sep());
                    v.push(item("\u{E710}", "Profil baru…", "", Some(Ev::NewProfile)));
                    self.open_menu(v, 260, 9, None);
                }
                Modal::Meter => {
                    let n = self.sleepable();
                    let limit = if self.set.mem_limit == 0 { tr("tanpa batas").to_string() } else { trf("batas {} MB", &[&self.set.mem_limit]) };
                    let v = vec![
                        item("", &trf("{} MB terpakai, {}", &[&self.mem_total(), &limit]), "", None),
                        sep(),
                        item("\u{E708}", &if n > 0 { trf("Padamkan {} tab lain", &[&n]) } else { "Padamkan tab lain".into() }, "", Some(Ev::Douse)),
                        cmd("\u{E950}", "Rincian memori", "", Cmd::Memory),
                        item("\u{E713}", "Atur batas memori", "", Some(Ev::Section(SPEED))),
                    ];
                    self.open_menu(v, 280, 2, Some(Hit::Meter));
                }
                Modal::PageMenu(id, m) => {
                    let at = m.at;
                    let v = self.page_menu(id, m);
                    self.pop_closed = None;
                    self.menu_at = Some(at);
                    self.open_menu(v, 310, 9, None);
                }
                Modal::TabMenu(id, muted) => {
                    let mut v = vec![
                        item("\u{E8C8}", "Duplikat tab", "", Some(Ev::Duplicate(id))),
                        item(if muted { "\u{E767}" } else { "\u{E74F}" }, if muted { "Bunyikan tab" } else { "Bisukan tab" }, "", Some(Ev::Mute(id))),
                    ];
                    if self.index(id).is_some_and(|i| self.tabs[i].burn.is_some()) {
                        v.push(item("\u{ECAD}", "Isi ulang waktu hangus", "", Some(Ev::Refuel(id))));
                    }
                    let side = if self.set.side_tabs { "Tab mendatar" } else { "Tab vertikal" };
                    v.push(cmd("\u{E8FD}", side, "", Cmd::SideTabs));
                    let pinned = self.index(id).is_some_and(|i| self.tabs[i].pinned);
                    v.push(item(if pinned { "\u{E77A}" } else { "\u{E718}" }, if pinned { "Lepas sematan" } else { "Sematkan tab" }, "", Some(Ev::Pin(id))));
                    // Ember tabs and private windows must not leave site names in the settings.
                    let site = self.index(id).map(|i| &self.tabs[i]).filter(|t| t.page == Page::Web && t.burn.is_none() && !self.private);
                    if let Some(u) = site.map(|t| t.url.clone()).filter(|u| store::site_of(u).is_some()) {
                        v.push(Item { on: store::on_site(&self.set.awake, &u), ..item("\u{E706}", "Jangan tidurkan situs ini", "", Some(Ev::Awake(u))) });
                    }
                    let page = self.index(id).map(|i| &self.tabs[i]).filter(|t| t.page == Page::Web && t.burn.is_none() && !self.private && self.set.adblock);
                    if let Some(u) = page.map(|t| t.url.clone()).filter(|u| store::site_of(u).is_some()) {
                        v.push(Item { on: crate::blocker::on_page(&u), ..item("\u{E72E}", "Blokir iklan di situs ini", "", Some(Ev::BlockSite(u))) });
                    }
                    let site = self.index(id).and_then(|i| crate::note::origin(&self.tabs[i].url)).map(String::from);
                    if let Some(o) = site.filter(|o| self.set.notes.contains(o)) {
                        v.push(Item { on: true, ..item("\u{EA8F}", "Notifikasi situs ini", "", Some(Ev::NoteForget(o))) });
                    }
                    v.push(item("\u{E790}", "Grup warna", "", Some(Ev::GroupMenu(id))));
                    v.push(sep());
                    v.push(item("\u{E711}", "Tutup tab", &keys::text(Cmd::CloseTab), Some(Ev::CloseTab(id))));
                    v.push(item("\u{E8BB}", "Tutup tab lainnya", "", Some(Ev::CloseOthers(id))));
                    for after in [false, true] {
                        if !self.beside(id, after).is_empty() {
                            // In a right-to-left window the next tab is on the left.
                            let text = match (self.set.side_tabs, after != lang::rtl()) {
                                (true, _) if after => "Tutup tab di bawahnya",
                                (true, _) => "Tutup tab di atasnya",
                                (_, true) => "Tutup tab di sebelah kanan",
                                (_, false) => "Tutup tab di sebelah kiri",
                            };
                            v.push(item("\u{E8BB}", text, "", Some(Ev::CloseSide(id, after))));
                        }
                    }
                    if !self.closed.is_empty() {
                        v.push(sep());
                        v.push(cmd("\u{E7A7}", "Buka lagi tab tertutup", "Ctrl+Shift+T", Cmd::Reopen));
                    }
                    self.open_menu(v, 300, 3, None);
                }
                Modal::GroupHead(g) => {
                    let Some((shut, color)) = self.groups.get(g as usize - 1).map(|i| (i.collapsed, i.color)) else { continue };
                    let mut v = vec![
                        item("\u{E710}", "Tab baru di grup ini", "", Some(Ev::TabIn(g))),
                        item("\u{E8AC}", "Ganti nama grup", "", Some(Ev::RenameGroup(g))),
                        item(if shut { "\u{E710}" } else { "\u{E738}" }, if shut { "Buka grup" } else { "Lipat grup" }, "", Some(Ev::Collapse(g))),
                        sep(),
                    ];
                    for (n, name) in GROUP_NAMES.iter().enumerate() {
                        let c = n as u8 + 1;
                        v.push(Item { on: color == c, ..item("\u{EA3B}", name, "", Some(Ev::Recolor(g, c))) });
                    }
                    v.push(sep());
                    v.push(item("\u{E711}", "Bubarkan grup", "", Some(Ev::Ungroup(g))));
                    self.open_menu(v, 240, 3, None);
                }
                Modal::GroupMenu(id) => {
                    let cur = self.index(id).map_or(0, |i| self.tabs[i].group);
                    let mut v = vec![item("\u{E710}", "Grup baru", "", Some(Ev::NewGroup(id)))];
                    for (gi, grp) in self.groups.iter().enumerate() {
                        let gid = gi as u8 + 1;
                        v.push(Item { look: Look::Row, glyph: "\u{EA3B}", text: grp.name.clone(), key: String::new(), on: cur == gid, ev: Some(Ev::Group(id, gid)) });
                    }
                    if cur != 0 {
                        let collapsed = self.groups.get(cur as usize - 1).is_some_and(|g| g.collapsed);
                        let color = self.groups.get(cur as usize - 1).map_or(0, |g| g.color);
                        v.push(sep());
                        v.push(item("\u{E710}", "Tab baru di grup ini", "", Some(Ev::TabIn(cur))));
                        v.push(item("\u{E8AC}", "Ganti nama grup", "", Some(Ev::RenameGroup(cur))));
                        v.push(item(if collapsed { "\u{E710}" } else { "\u{E738}" }, if collapsed { "Buka grup" } else { "Lipat grup" }, "", Some(Ev::Collapse(cur))));
                        for (n, name) in GROUP_NAMES.iter().enumerate() {
                            let c = n as u8 + 1;
                            v.push(Item { look: Look::Row, glyph: "\u{EA3B}", text: tr(name).to_string(), key: String::new(), on: color == c, ev: Some(Ev::Recolor(cur, c)) });
                        }
                        v.push(sep());
                        v.push(item("\u{E711}", "Keluarkan dari grup", "", Some(Ev::Group(id, 0))));
                    }
                    self.open_menu(v, 240, 3, None);
                }
                Modal::StarMenu(i) => {
                    if self.marks.get(i).is_none() {
                        continue;
                    }
                    let v = vec![
                        item("\u{E8AC}", "Ganti nama", "", Some(Ev::MarkRename(i))),
                        item("\u{E8DE}", "Pindahkan ke folder", "", Some(Ev::MoveMenu(i))),
                        sep(),
                        item("\u{E74D}", "Hapus bookmark", "", Some(Ev::DelBookmark(i))),
                    ];
                    self.open_menu(v, 230, 4, Some(Hit::Star));
                }
                Modal::AskMark(i) => {
                    let Some(m) = self.marks.get(i) else { continue };
                    self.open_ask(trf("{} tersimpan sebagai bookmark. Hapus bookmark ini?", &[&m.title]), "Hapus", Some(Ev::DelBookmark(i)), true)
                }
                Modal::MarkMenu(i) => {
                    let Some(b) = self.marks.get(i) else { continue };
                    let v = vec![
                        item("\u{E8A7}", "Buka di tab baru", "", Some(Ev::Go(b.url.clone()))),
                        item("\u{E8AC}", "Ganti nama", "", Some(Ev::MarkRename(i))),
                        item("\u{E8DE}", "Pindahkan ke folder", "", Some(Ev::MoveMenu(i))),
                        sep(),
                        item("\u{E74D}", "Hapus bookmark", "", Some(Ev::DelBookmark(i))),
                    ];
                    self.open_menu(v, 230, 4, None);
                }
                Modal::MoveMenu(i) => {
                    let Some(here) = self.marks.get(i).map(|m| m.folder.clone()) else { continue };
                    let names = store::all_dirs(&self.marks);
                    let row = |glyph, text: String, on, ev| Item { look: Look::Row, glyph, text, key: String::new(), on, ev: Some(ev) };
                    let mut v: Vec<Item> = names.into_iter().take(FOLDER_SHOW).map(|f| row("\u{E8B7}", f.clone(), f == here, Ev::MoveMark(i, f))).collect();
                    if !v.is_empty() {
                        v.push(sep());
                    }
                    v.push(item("\u{E8F4}", "Folder baru…", "", Some(Ev::FolderNew(i))));
                    if !here.is_empty() {
                        v.push(item("\u{E711}", "Keluarkan dari folder", "", Some(Ev::MoveMark(i, String::new()))));
                    }
                    self.open_menu(v, 250, 9, None);
                }
                Modal::FolderList(i) => {
                    let f = self.dir_at(i, "");
                    if f.is_empty() {
                        continue;
                    }
                    let all: Vec<Entry> = entries(&self.marks, &f).into_iter().filter(|e| *e != Entry::Up).collect();
                    let row = |glyph, text: String, ev| Item { look: Look::Row, glyph, text, key: String::new(), on: false, ev: Some(ev) };
                    let mut v: Vec<Item> = all.iter().take(FOLDER_SHOW).map(|e| match *e {
                        Entry::Folder(i, _) => {
                            let d = self.dir_at(i, &f);
                            row("\u{E8B7}", store::split_dir(&d).1.into(), Ev::MarkDir(d))
                        }
                        Entry::Mark(i) => row("", self.marks[i].title.clone(), Ev::OpenMark(self.marks[i].url.clone())),
                        Entry::Up => sep(),
                    }).collect();
                    v.push(sep());
                    v.push(row("\u{E8B7}", trf("Lihat semua ({})", &[&all.len()]), Ev::MarkDir(f.clone())));
                    self.open_menu(v, 290, 10, Some(Hit::Folder(i)));
                }
                Modal::MoreMarks(n) => {
                    // As many as fit on the screen; the rest is on the Bookmarks page.
                    let room = (unsafe { GetSystemMetrics(SM_CYFULLSCREEN) } / self.s(38) - 4).clamp(5, 18) as usize;
                    let row = |glyph, text: String, ev| Item { look: Look::Row, glyph, text, key: String::new(), on: false, ev: Some(ev) };
                    let mut v: Vec<Item> = entries(&self.marks, "").into_iter().skip(n).take(room).filter_map(|e| match e {
                        Entry::Mark(i) => Some(row("", self.marks[i].title.clone(), Ev::OpenMark(self.marks[i].url.clone()))),
                        Entry::Folder(i, _) => Some(row("\u{E8B7}", self.dir_at(i, ""), Ev::MarkDir(self.dir_at(i, "")))),
                        Entry::Up => None,
                    }).collect();
                    v.push(sep());
                    v.push(cmd("\u{E734}", "Semua bookmark", "Ctrl+Shift+O", Cmd::Bookmarks));
                    self.open_menu(v, 260, 12, Some(Hit::MoreMarks(n)));
                }
                Modal::FolderMenu(f) => {
                    let v = vec![
                        item("\u{E8A7}", "Buka semua di tab baru", "", Some(Ev::FolderOpen(f.clone()))),
                        item("\u{E8AC}", "Ganti nama folder", "", Some(Ev::FolderRename(f.clone()))),
                        item("\u{E711}", "Keluarkan semua isinya", "", Some(Ev::FolderFree(f.clone()))),
                        sep(),
                        item("\u{E74D}", "Hapus folder dan isinya", "", Some(Ev::FolderAsk(f))),
                    ];
                    self.open_menu(v, 270, 11, None);
                }
                Modal::AskNotes(ask, o) => {
                    let host = o.split("://").nth(1).unwrap_or(&o).to_string();
                    self.open_ask(trf("Izinkan {} mengirim notifikasi Windows? Tabnya tidak akan ditidurkan supaya pesan tetap masuk.", &[&host]), "Izinkan", Some(Ev::NoteAllow(ask, o)), true)
                }
                Modal::AskCert(url) => {
                    let host = host_of(&url).to_string();
                    self.open_ask(trf("Sertifikat {} tidak bisa dipercaya. Orang lain di jaringan bisa membaca atau mengubah isi halaman, termasuk kata sandi. Lanjutkan hanya kalau situs ini milikmu atau kamu kenal.", &[&host]), "Tetap buka", Some(Ev::CertAllow(url)), true)
                }
                Modal::NotesOff => self.open_ask("Notifikasi sedang dimatikan di Windows, jadi pesan dari situs belum akan muncul. Buka pengaturan Windows untuk menyalakannya?".into(), "Buka", Some(Ev::WinNotes), true),
                Modal::AskFolder(f) => {
                    let n = self.marks.iter().filter(|m| store::inside(&m.folder, &f)).count();
                    self.open_ask(trf("Hapus folder {} beserta {} bookmark di dalamnya? Tindakan ini tidak bisa dibatalkan.", &[&f, &n]), "Hapus", Some(Ev::FolderDel(f)), true)
                }
                Modal::WallMenu => {
                    let cur = self.set.wallpaper.clone();
                    let mut v: Vec<Item> = scene::NAMES
                        .iter()
                        .enumerate()
                        .map(|(i, n)| {
                            let w = format!("tema:{i}");
                            Item { look: Look::Row, glyph: "\u{E91B}", text: tr(n).to_string(), key: String::new(), on: cur == w, ev: Some(Ev::Wallpaper(w)) }
                        })
                        .collect();
                    v.push(Item { look: Look::Row, glyph: "\u{E91B}", text: tr("Polos").into(), key: String::new(), on: cur == PLAIN, ev: Some(Ev::Wallpaper(PLAIN.into())) });
                    v.push(sep());
                    v.push(Item { look: Look::Row, glyph: "\u{E8B9}", text: tr("Pilih gambar sendiri").into(), key: String::new(), on: cur.starts_with("file:"), ev: Some(Ev::PickImage) });
                    v.push(item("\u{E713}", "Pengaturan tampilan", "", Some(Ev::Section(LOOK))));
                    self.open_menu(v, 250, 5, Some(Hit::Wall));
                }
                Modal::ImportMenu => {
                    let mut v: Vec<Item> = crate::shell::sources().into_iter().map(|(n, f)| item("\u{E734}", &n, "", Some(Ev::Import(f)))).collect();
                    if !v.is_empty() {
                        v.push(sep());
                    }
                    v.push(item("\u{E8E5}", "Dari berkas HTML…", "", Some(Ev::ImportFile)));
                    self.open_menu(v, 260, 6, Some(Hit::Set(BUTTON, 9)));
                }
                Modal::RowMenu(i) => {
                    let page = self.tabs[self.active].page;
                    let url = match page {
                        Page::Bookmarks => self.marks.get(i).map(|b| b.url.clone()),
                        Page::History => {
                            let n = self.history.len();
                            n.checked_sub(1 + i).and_then(|k| self.history.get(k)).map(|v| v.url.clone())
                        }
                        _ => None,
                    };
                    let Some(url) = url else { continue };
                    let del = if page == Page::Bookmarks { Ev::DelBookmark(i) } else { Ev::DelHistory(i) };
                    let name = if page == Page::Bookmarks { "Hapus bookmark" } else { "Hapus dari riwayat" };
                    let v = vec![
                        item("\u{E8A7}", "Buka di tab baru", "", Some(Ev::Go(url))),
                        sep(),
                        item("\u{E74D}", name, "", Some(del)),
                    ];
                    self.open_menu(v, 240, 8, None);
                }
                Modal::ExtMenu => {
                    let mut v: Vec<Item> = self.ext_items().into_iter().map(|(id, name, on)| Item { look: Look::Row, glyph: "\u{EA86}", text: name, key: if on { "" } else { tr("Nonaktif") }.into(), on: false, ev: Some(Ev::Ext(ExtEv::Open(id))) }).collect();
                    v.push(sep());
                    v.push(item("\u{E8E5}", "Muat dari berkas .crx", "", Some(Ev::LoadCrx)));
                    v.push(item("\u{E8B7}", "Muat dari folder", "", Some(Ev::LoadFolder)));
                    v.push(cmd("\u{E713}", "Kelola ekstensi", "", Cmd::Extensions));
                    self.open_menu(v, 280, 7, Some(Hit::Ext(0, super::ext::PUZZLE)));
                }
                Modal::ToolMenu => {
                    let mut v = vec![item("", "Tombol di toolbar", "", None)];
                    v.extend(TOOLS.iter().enumerate().map(|(i, t)| Item { on: self.tool(i), ..item(t.0, t.1, "", Some(Ev::Tool(i as u8))) }));
                    v.push(sep());
                    v.push(item("\u{E7A7}", "Kembalikan bawaan", "", Some(Ev::Tool(TOOL_RESET))));
                    self.open_menu(v, 280, 14, None);
                }
                Modal::HomeMenu => {
                    let mut v = vec![item("", "Yang tampil di halaman awal", "", None)];
                    v.extend(HOMES.iter().enumerate().map(|(i, t)| Item { on: self.part(i), ..item(t.0, t.1, "", Some(Ev::HomePart(i as u8))) }));
                    v.push(sep());
                    v.push(item("\u{E7A7}", "Kembalikan bawaan", "", Some(Ev::HomePart(TOOL_RESET))));
                    self.open_menu(v, 290, 15, None);
                }
                Modal::LoadMenu => {
                    let v = vec![
                        item("\u{E8E5}", "Muat dari berkas .crx", "", Some(Ev::LoadCrx)),
                        item("\u{E8B7}", "Muat dari folder", "", Some(Ev::LoadFolder)),
                    ];
                    self.open_menu(v, 260, 10, Some(Hit::Ext(0, super::ext::LOAD)));
                }
                Modal::EditMenu => {
                    let (mut a, mut b) = (0u32, 0u32);
                    unsafe { SendMessageW(self.edit, 0x00B0 /* EM_GETSEL */, Some(WPARAM(&mut a as *mut _ as usize)), Some(LPARAM(&mut b as *mut _ as isize))) };
                    let clip = crate::clip_has_text();
                    let act = |glyph, text: &str, key: &str, m: u32, on: bool| item(glyph, text, key, on.then_some(Ev::EditDo(m)));
                    let v = vec![
                        act("\u{E8C6}", "Potong", "Ctrl+X", WM_CUT, a != b),
                        act("\u{E8C8}", "Salin", "Ctrl+C", WM_COPY, a != b),
                        act("\u{E77F}", "Tempel", "Ctrl+V", WM_PASTE, clip),
                        item("\u{E8A7}", "Tempel dan buka", "Ctrl+Shift+V", clip.then_some(Ev::PasteGo)),
                        sep(),
                        act("\u{E8B3}", "Pilih semua", "Ctrl+A", 0x00B1, !self.edit_text().is_empty()),
                    ];
                    self.open_menu(v, 280, 11, None);
                }
                Modal::TranslateMenu => {
                    let t = &self.tabs[self.active];
                    let mut v = vec![if t.translating {
                        item("\u{E711}", "Menerjemahkan… klik untuk batal", "", Some(Ev::TrRestore))
                    } else if t.translated {
                        item("\u{E72C}", "Tampilkan halaman asli", &keys::text(Cmd::Translate), Some(Ev::TrRestore))
                    } else {
                        item("\u{F2B7}", "Terjemahkan halaman", &keys::text(Cmd::Translate), Some(Ev::TrPage))
                    }];
                    let row = |glyph, text: &str, on, ev| Item { look: Look::Row, glyph, text: tr(text).into(), key: String::new(), on, ev };
                    v.push(row("\u{E8AC}", "Terjemahan cepat saat memilih teks", self.set.tr_quick, Some(Ev::TrQuick)));
                    v.push(sep());
                    v.push(row("", "Bahasa tujuan", false, None));
                    let now = crate::translate::valid_target(&self.set.tr_lang);
                    for (code, name) in crate::translate::TARGETS {
                        v.push(row("", name, now == code, Some(Ev::TrLang(code.into()))));
                    }
                    self.open_menu(v, 300, 13, Some(Hit::Translate));
                }
                Modal::MediaMenu => {
                    let row = |glyph, text, key: &str, ev| Item { look: Look::Row, glyph, text, key: key.into(), on: false, ev };
                    let mut v = vec![row("\u{E714}", tr("Media di halaman ini").into(), "", None), sep()];
                    // As many as fit on a small screen; the best ones come first.
                    for m in self.tabs[self.active].media.iter().take(14) {
                        let glyph = if m.kind == crate::media::Kind::Audio { "\u{E8D6}" } else { "\u{E768}" };
                        v.push(row(glyph, m.display_label(), m.badge(), Some(Ev::MediaDl(m.clone()))));
                    }
                    v.push(sep());
                    v.push(cmd("\u{E896}", "Buka daftar unduhan", "Ctrl+J", Cmd::Downloads));
                    let at = if self.has_media() { Hit::Media } else { Hit::Menu };
                    self.open_menu(v, 380, 16, Some(at));
                }
                Modal::ExtOne(i) => {
                    if let Some((id, name, on, pinned)) = self.ext_at(i) {
                        let mut v = vec![Item { look: Look::Row, glyph: "\u{EA86}", text: name, key: String::new(), on: false, ev: None }];
                        v.push(sep());
                        if on {
                            v.push(item("\u{E8A7}", "Buka", "", Some(Ev::Ext(ExtEv::Open(id.clone())))));
                        }
                        v.push(item("\u{E7E8}", if on { "Nonaktifkan" } else { "Aktifkan" }, "", Some(Ev::Ext(ExtEv::Switch(id.clone())))));
                        v.push(item("\u{E718}", if pinned { "Lepas dari toolbar" } else { "Sematkan ke toolbar" }, "", Some(Ev::Ext(ExtEv::Pin(id.clone())))));
                        v.push(sep());
                        v.push(item("\u{E74D}", "Hapus", "", Some(Ev::Ext(ExtEv::Confirm(id)))));
                        self.open_menu(v, 240, 8, Some(Hit::Ext(i, super::ext::OPEN)));
                    }
                }
                Modal::AskExt(id, i) => {
                    let mut t = format!("{}\n\n", trf("Pasang {}?", &[&i.name]));
                    if i.access.is_empty() {
                        t.push_str(tr("Ekstensi ini tidak meminta izin khusus."));
                    } else {
                        t.push_str(tr("Ekstensi ini bisa:"));
                        i.access.iter().for_each(|a| t.push_str(&format!("\n·  {a}")));
                    }
                    self.open_ask(t, "Pasang", Some(Ev::Ext(ExtEv::Install(id))), true)
                }
                Modal::AskEngineRestart => self.open_ask(
                    "Setelan ini berlaku setelah mesin web dinyalakan ulang. Semua tab akan dimuat ulang. Lanjutkan sekarang?".into(),
                    "Nyalakan ulang",
                    Some(Ev::Ext(ExtEv::Restart)),
                    true,
                ),
                Modal::AskPass(v, skipped) => {
                    let mut t = trf("Impor {} kata sandi? Mesin web dinyalakan ulang dan semua tab dimuat ulang.", &[&v.len()]);
                    if skipped > 0 {
                        t = format!("{t}\n\n{}", trf("{} baris dilewati karena bukan untuk situs web atau tanpa kata sandi.", &[&skipped]));
                    }
                    self.open_ask(t, "Impor", Some(Ev::PassGo(v)), true)
                }
                Modal::AskExtRestart(name) => self.open_ask(
                    trf("{} perlu menyalakan ulang mesin web supaya bisa mengatur suara tab. Semua tab akan dimuat ulang. Lanjutkan sekarang?", &[&name]),
                    "Nyalakan ulang",
                    Some(Ev::Ext(ExtEv::Restart)),
                    true,
                ),
                Modal::AskExtGone(id) => {
                    let name = self.ext_items().into_iter().find(|e| e.0 == id).map(|e| e.1).unwrap_or_default();
                    self.open_ask(trf("Hapus {}? Pengaturan ekstensi ini ikut terhapus.", &[&name]), "Hapus", Some(Ev::Ext(ExtEv::Remove(id))), true)
                }
                Modal::Msg(t) => self.open_ask(t, "Oke", None, false),
                Modal::ConfirmQuit => {
                    self.open_ask("Masih ada unduhan yang berjalan. Keluar dan batalkan unduhannya?".into(), "Keluar", Some(Ev::ForceQuit), true)
                }
                Modal::ConfirmClearHistory => {
                    self.open_ask("Hapus semua riwayat? Tindakan ini tidak bisa dibatalkan.".into(), "Hapus", Some(Ev::ClearHistory), true)
                }
                Modal::ConfirmClearData => self.open_ask(
                    "Hapus semua cookie, cache, data situs, dan password tersimpan? Kamu akan keluar dari semua akun di Madify.".into(),
                    "Hapus",
                    Some(Ev::ClearData),
                    true,
                ),
                other => self.modals.push(other),
            }
        }
    }

    /// The page's right-click menu: the engine's entries with Madify's icons, plus Madify's own.
    fn page_menu(&self, id: u64, m: engine::PageMenu) -> Vec<Item> {
        let engine::PageMenu { ask, items, at, link, text, image, word } = m;
        let (link, text) = (link.as_str(), text.as_str());
        let row = |glyph, text: String, key: &str, ev| Item { look: Look::Row, glyph, text, key: key.into(), on: false, ev };
        let mut v = Vec::new();
        if let (true, Some(w)) = (id != 0, crate::spell::word(&word)) {
            v.extend(crate::spell::suggest(w, 5).into_iter().map(|s| row("", s.clone(), "", Some(Ev::Spell(id, s)))));
            if !v.is_empty() {
                v.push(row("", String::new(), "", None));
            }
        }
        if id != 0 && !text.is_empty() {
            let mut short: String = text.chars().take(24).collect();
            if text.chars().count() > 24 {
                short.push('…');
            }
            v.push(row("\u{E721}", trf("Cari “{}” di web", &[&short]), "", Some(Ev::Search(id, text.chars().take(500).collect()))));
            // The translator only runs on websites.
            if self.tabs[self.active].url.starts_with("http") && text.chars().any(char::is_alphabetic) {
                // A longer text is cut off, and the dots show it.
                let max = crate::translate::QUICK_MAX_CHARS;
                let part = if text.chars().count() > max { text.chars().take(max - 1).chain(['…']).collect() } else { text.to_string() };
                let mut p = at;
                let _ = unsafe { ScreenToClient(self.hwnd, &mut p) };
                let p = POINT { x: p.x - self.content.left, y: p.y - self.content.top };
                v.push(row("\u{F2B7}", tr("Terjemahkan teks yang dipilih").into(), "", Some(Ev::TrText(id, part, p))));
            }
        }
        if id != 0 && link.starts_with("http") {
            v.push(row("\u{E8A7}", tr("Buka di tab baru").into(), "", Some(Ev::OpenTab(id, link.into()))));
            v.push(row("\u{E7C4}", tr("Buka tautan di tab latar belakang").into(), "", Some(Ev::OpenBack(id, link.into()))));
        }
        if id != 0 && image.starts_with("http") {
            v.push(row("\u{E8B9}", tr("Buka gambar di tab baru").into(), "", Some(Ev::OpenTab(id, image))));
        }
        for i in items {
            // A new window is a tab in Madify, and that entry is already there.
            if i.name == "openLinkInNewWindow" && link.starts_with("http") {
                continue;
            }
            if i.label.is_empty() {
                if v.last().is_some_and(|l| !l.text.is_empty()) {
                    v.push(row("", String::new(), "", None));
                }
                continue;
            }
            let (glyph, key, own) = page_look(&i.name);
            let key = match i.name.as_str() {
                "back" => keys::text(Cmd::Back),
                "forward" => keys::text(Cmd::Forward),
                "reload" => keys::text(Cmd::Reload),
                "saveAs" => keys::text(Cmd::SavePage),
                _ => key.into(),
            };
            let text = if own.is_empty() { i.label } else { tr(own).to_string() };
            let mut it = if i.more.is_empty() {
                Item { on: i.on, ..row(glyph, text, &key, Some(Ev::PagePick(ask.clone(), i.id))) }
            } else {
                let m = engine::PageMenu { ask: ask.clone(), items: i.more, at, link: String::new(), text: String::new(), image: String::new(), word: String::new() };
                row(glyph, text, if lang::rtl() { "‹" } else { "›" }, Some(Ev::PageMore(m)))
            };
            if !i.live {
                (it.look, it.ev) = (Look::Off, None);
            }
            v.push(it);
        }
        while v.last().is_some_and(|l| l.text.is_empty()) {
            v.pop();
        }
        v
    }

    /// Names too long for half a row, as in some languages, get a whole row, together with their neighbor.
    fn widen(&self, v: &mut [Item], width: i32) {
        let room = (self.s(width) - self.s(12)) / 2 - self.s(47);
        let dc = unsafe { GetDC(Some(self.hwnd)) };
        {
            let c = Canvas::measure(dc);
            let mut i = 0;
            while i < v.len() {
                if v[i].look != Look::Half {
                    i += 1;
                    continue;
                }
                let n = 1 + v.get(i + 1).is_some_and(|x| x.look == Look::Half) as usize;
                let pair = &mut v[i..i + n];
                if pair.iter().any(|x| c.text_width(&x.text, &self.fonts.ui) > room) {
                    pair.iter_mut().for_each(|x| x.look = Look::Slim);
                }
                i += n;
            }
        }
        unsafe { ReleaseDC(Some(self.hwnd), dc) };
    }

    fn open_menu(&mut self, v: Vec<Item>, width: i32, tag: u8, anchor: Option<Hit>) {
        // A second click on the same button closes the menu instead of opening it again.
        if self.pop_closed.is_some_and(|(t, at)| t == tag && at.elapsed() < Duration::from_millis(250)) {
            self.pop_closed = None;
            return;
        }
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = unsafe { GetMonitorInfoW(MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST), &mut mi) };
        let m = mi.rcWork;
        let measure = |a: &Self| (a.s(width), a.menu_rects(&v, a.s(width)).last().map_or(0, |r| r.bottom) + a.s(6));
        let (mut w, mut h) = measure(self);
        let mut small = None;
        let room = m.bottom - m.top;
        if room > 0 && h > room {
            // The rows are rounded one by one, so leave a little room for that.
            let dpi = (self.dpi * (room - v.len() as i32) / h).max(60);
            let normal = std::mem::replace(&mut self.dpi, dpi);
            (w, h) = measure(self);
            self.dpi = normal;
            small = Some((dpi, Fonts::new(dpi)));
        }
        let mut p = POINT::default();
        let a = anchor.and_then(|a| self.hits.iter().rev().find(|x| x.1 == a).map(|x| x.0));
        unsafe {
            match a {
                Some(r) => {
                    p = POINT { x: side_x(r.right - w, w, self.client_w()), y: r.bottom + self.s(6) };
                    let _ = ClientToScreen(self.hwnd, &mut p);
                }
                None => {
                    match self.menu_at.take() {
                        Some(at) => p = at,
                        None => _ = GetCursorPos(&mut p),
                    }
                    // Right-click menus open in the reading direction.
                    if lang::rtl() {
                        p.x -= w;
                    }
                }
            }
            if p.y + h > m.bottom {
                p.y = match a {
                    Some(r) => p.y - (r.bottom - r.top) - self.s(12) - h,
                    None => p.y - h,
                };
            }
            p.x = p.x.min(m.right - w).max(m.left);
            p.y = p.y.min(m.bottom - h).max(m.top);
        }
        self.show_pop(Pop { kind: Kind::Menu(v), sel: -1, tag, w, h, small }, p);
    }

    /// Position of every menu item.
    fn menu_rects(&self, v: &[Item], w: i32) -> Vec<RECT> {
        let s = |n: i32| self.s(n);
        let mut y = s(6);
        let mut out: Vec<RECT> = Vec::with_capacity(v.len());
        for (i, it) in v.iter().enumerate() {
            let same = |j: usize| v[j].look == it.look;
            let first = (0..=i).rev().take_while(|j| same(*j)).last().unwrap_or(i);
            let n = (first..v.len()).take_while(|j| same(*j)).count() as i32;
            let at = (i - first) as i32;
            let (r, h) = match it.look {
                Look::Row if it.text.is_empty() => (rect(s(6), y, w - s(12), s(11)), s(11)),
                Look::Row | Look::Off => (rect(s(6), y, w - s(12), s(38)), s(38)),
                Look::Banner => (rect(s(6), y, w - s(12), s(66)), s(74)),
                Look::Slim => (rect(s(6), y, w - s(12), s(32)), s(32)),
                Look::Half => {
                    let cw = (w - s(12)) / 2;
                    (rect(s(6) + at % 2 * cw, y, cw, s(32)), s(32))
                }
                // the word "Zoom" on the left, the buttons on the right
                Look::Zoom => {
                    let wide = |j: usize| if v[j].text.is_empty() { s(36) } else { s(52) };
                    let after: i32 = (i..first + n as usize).map(wide).sum();
                    (rect(w - s(8) - after, y + s(2), wide(i), s(30)), s(36))
                }
                Look::Foot if at == 0 => (rect(s(6), y + s(11), w - s(12) - (n - 1) * s(36), s(32)), s(43)),
                Look::Foot => (rect(w - s(6) - (n - at) * s(36), y + s(11), s(36), s(32)), s(43)),
            };
            out.push(r);
            if at == n - 1 || matches!(it.look, Look::Row | Look::Off | Look::Slim) || it.look == Look::Half && at % 2 == 1 {
                y += h;
            }
        }
        out
    }

    /// Dialog for adding a bookmark by hand: two native EDIT boxes on top of the menu window.
    pub(super) fn open_add_mark(&mut self) {
        let (w, h) = (self.s(430), self.s(226));
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        let p = POINT { x: (r.left + r.right - w) / 2, y: (r.top + r.bottom - h) / 2 };
        let inst = HINSTANCE(unsafe { GetWindowLongPtrW(self.menu, GWLP_HINSTANCE) } as *mut _);
        let mk = |y: i32| -> HWND {
            unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE(0), w!("EDIT"), None,
                    WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
                    self.s(20), y, w - self.s(40), self.s(30),
                    Some(self.menu), None, Some(inst), None,
                ).unwrap_or_default()
            }
        };
        let (title, url) = (mk(self.s(50)), mk(self.s(120)));
        for e in [title, url] {
            unsafe { SendMessageW(e, WM_SETFONT, Some(WPARAM(self.fonts.ui.0 .0 as usize)), Some(LPARAM(1))); }
        }
        [title, url].into_iter().for_each(crate::edit_side);
        self.show_pop(Pop { kind: Kind::AddMark { title, url }, sel: 1, tag: 0, w, h, small: None }, p);
        let _ = unsafe { SetFocus(Some(title)) };
    }

    /// Name of the running profile ("default" = the main one).
    pub(super) fn current_profile(&self) -> String {
        if self.dir.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()) == Some("profiles") {
            self.dir.file_name().and_then(|n| n.to_str()).unwrap_or("default").to_string()
        } else {
            "default".to_string()
        }
    }

    /// Start Madify for another profile (a separate window). The new instance creates its own folder.
    pub(super) fn switch_profile(&self, name: &str) {
        if name == self.current_profile() {
            return;
        }
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe).arg(format!("--profile={name}")).spawn();
        }
    }

    pub(super) fn open_new_profile(&mut self) {
        self.open_name(PROFILE_NEW, "");
    }

    /// Dialog for renaming a tab group.
    pub(super) fn open_rename(&mut self, group: u8) {
        let Some(name) = self.groups.get(group as usize - 1).map(|g| g.name.clone()) else { return };
        self.open_name(group, &name);
    }

    /// Dialog with one input box: a group, profile, or bookmark folder name, depending on the marker.
    pub(super) fn open_name(&mut self, group: u8, text: &str) {
        let (w, h) = (self.s(430), self.s(156));
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        let p = POINT { x: (r.left + r.right - w) / 2, y: (r.top + r.bottom - h) / 2 };
        let inst = HINSTANCE(unsafe { GetWindowLongPtrW(self.menu, GWLP_HINSTANCE) } as *mut _);
        let edit = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0), w!("EDIT"), None,
                WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
                self.s(20), self.s(50), w - self.s(40), self.s(30),
                Some(self.menu), None, Some(inst), None,
            ).unwrap_or_default()
        };
        let hs = HSTRING::from(text);
        unsafe {
            let _ = SendMessageW(edit, WM_SETFONT, Some(WPARAM(self.fonts.ui.0 .0 as usize)), Some(LPARAM(1)));
            let _ = SendMessageW(edit, WM_SETTEXT, None, Some(LPARAM(hs.as_ptr() as isize)));
            let _ = SendMessageW(edit, 0x00B1, Some(WPARAM(0)), Some(LPARAM(-1)));
        }
        crate::edit_side(edit);
        self.show_pop(Pop { kind: Kind::Rename { edit, group }, sel: 1, tag: 0, w, h, small: None }, p);
        let _ = unsafe { SetFocus(Some(edit)) };
    }

    fn open_ask(&mut self, text: String, ok: &'static str, ev: Option<Ev>, cancel: bool) {
        let text = tr(&text).to_string();
        let w = self.s(430);
        let body = unsafe {
            let dc = GetDC(Some(self.hwnd));
            let h = Canvas::measure(dc).para_height(&text, w - self.s(108), &self.fonts.bold);
            ReleaseDC(Some(self.hwnd), dc);
            h
        };
        let h = self.s(112) + body.max(self.s(44));
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        let p = POINT { x: (r.left + r.right - w) / 2, y: (r.top + r.bottom - h) / 2 };
        // Actions that delete something: Cancel has the initial focus.
        let sel = if cancel { 0 } else { 1 };
        self.show_pop(Pop { kind: Kind::Ask(text, ok, ev, cancel), sel, tag: 0, w, h, small: None }, p);
    }

    fn show_pop(&mut self, pop: Pop, p: POINT) {
        let (w, h) = (pop.w, pop.h);
        // Dialogs with an EDIT box must not capture the mouse, so that the box can be clicked.
        let grab = !matches!(pop.kind, Kind::AddMark { .. } | Kind::Rename { .. });
        self.hide_suggest();
        KEYS_WAIT.set(matches!(pop.kind, Kind::Keys { .. }));
        self.pop = Some(pop);
        POP_OPEN.set(true);
        unsafe {
            crate::fx::veil(self.menu);
            let _ = SetWindowPos(self.menu, Some(HWND_TOP), p.x, p.y, w, h, SWP_SHOWWINDOW);
            crate::fx::appear(self.menu);
            let _ = SetForegroundWindow(self.menu);
            let _ = SetFocus(Some(self.menu));
            if grab {
                SetCapture(self.menu);
            }
            let _ = InvalidateRect(Some(self.menu), None, false);
        }
    }

    /// What is open is a question dialog, not a menu.
    pub(super) fn asking(&self) -> bool {
        matches!(self.pop, Some(Pop { kind: Kind::Ask(..), .. }))
    }

    pub(super) fn close_pop(&mut self) {
        if self.pop.is_some() {
            crate::fx::depart(self.menu);
            let _ = unsafe { ReleaseCapture() };
        }
        if let Some(p) = self.pop.take() {
            match &p.kind {
                Kind::AddMark { title, url } => unsafe {
                    let _ = DestroyWindow(*title);
                    let _ = DestroyWindow(*url);
                },
                Kind::Rename { edit, .. } => unsafe {
                    let _ = DestroyWindow(*edit);
                },
                _ => {}
            }
            POP_OPEN.set(false);
            KEYS_WAIT.set(false);
            self.pop_closed = Some((p.tag, Instant::now()));
            let _ = unsafe { ShowWindow(self.menu, SW_HIDE) };
            // The page's own menu gives the keyboard back to the page, unless the user went to another program.
            let mut pid = 0;
            unsafe { GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid)) };
            if p.tag == 9 && (pid == 0 || pid == std::process::id()) {
                post(Ev::Focus);
            }
        }
    }

    fn ask_buttons(&self, p: &Pop) -> [RECT; 2] {
        let s = |v: i32| self.s(v);
        let y = p.h - s(56);
        [rect(p.w - s(20) - s(120) - s(10) - s(110), y, s(110), s(38)), rect(p.w - s(20) - s(120), y, s(120), s(38))]
    }

    /// Cancel, Save, and "Restore defaults" on the left.
    fn key_buttons(&self, p: &Pop) -> [RECT; 3] {
        let [a, b] = self.ask_buttons(p);
        [a, b, RECT { left: self.s(20), right: a.left - self.s(10), ..a }]
    }

    fn open_keys(&mut self, act: usize) {
        let (w, h) = (self.s(470), self.s(206));
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        let p = POINT { x: (r.left + r.right - w) / 2, y: (r.top + r.bottom - h) / 2 };
        self.show_pop(Pop { kind: Kind::Keys { act, chord: keys::now(act), note: String::new() }, sel: 1, tag: 0, w, h, small: None }, p);
    }

    /// A key pressed in the shortcut dialog, with the modifiers already held. False when the dialog should treat it
    /// as an ordinary key (Tab, Enter, Esc).
    fn key_caught(&mut self, vk: u16) -> bool {
        let Some(Pop { kind: Kind::Keys { act, chord, note }, sel, .. }) = &mut self.pop else { return false };
        let k = VIRTUAL_KEY(vk);
        let new = keys::held(vk);
        if k == VK_ESCAPE || new & (keys::CTRL | keys::ALT) == 0 && matches!(k, VK_RETURN | VK_SPACE | VK_TAB | VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN) {
            return false;
        }
        if matches!(k, VK_CONTROL | VK_SHIFT | VK_MENU | VK_LWIN | VK_RWIN | VK_CAPITAL | VK_NUMLOCK | VK_PROCESSKEY) {
            return true;
        }
        if !keys::allowed(new) {
            *note = tr("Tidak bisa dipakai. Coba Ctrl atau Alt dengan satu huruf.").into();
        } else if let Some(other) = keys::taken(*act, new) {
            *note = trf("{} sudah dipakai untuk {}", &[&keys::names(new).join("+"), &tr(other.label)]);
        } else {
            (*chord, *sel) = (new, 1);
            note.clear();
        }
        let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
        true
    }

    /// Swap in the size of a shrunken menu; calling it again puts the normal size back.
    fn swap_size(&mut self) {
        if let Some((dpi, fonts)) = self.pop.as_mut().and_then(|p| p.small.as_mut()) {
            std::mem::swap(&mut self.dpi, dpi);
            std::mem::swap(&mut self.fonts, fonts);
        }
    }

    fn pop_at(&mut self, x: i32, y: i32) -> i32 {
        self.swap_size();
        let at = self.pop_find(x, y);
        self.swap_size();
        at
    }

    fn pop_find(&self, x: i32, y: i32) -> i32 {
        let Some(p) = &self.pop else { return -1 };
        match &p.kind {
            Kind::Menu(v) => {
                let rs = self.menu_rects(v, p.w);
                (0..v.len()).find(|i| v[*i].ev.is_some() && hit(&rs[*i], x, y)).map_or(-1, |i| i as i32)
            }
            Kind::Ask(.., cancel) => {
                let b = self.ask_buttons(p);
                (0..2).find(|i| (*i == 1 || *cancel) && hit(&b[*i as usize], x, y)).unwrap_or(-1)
            }
            Kind::AddMark { .. } | Kind::Rename { .. } => {
                let b = self.ask_buttons(p);
                (0..2).find(|i| hit(&b[*i as usize], x, y)).unwrap_or(-1)
            }
            Kind::Keys { act, chord, .. } => {
                let b = self.key_buttons(p);
                let n = if *chord == keys::ACTS[*act].main { 2 } else { 3 };
                (0..n).find(|i| hit(&b[*i as usize], x, y)).unwrap_or(-1)
            }
        }
    }

    pub(super) fn pop_move(&mut self, x: i32, y: i32) {
        let at = self.pop_at(x, y);
        if let Some(p) = &mut self.pop {
            if p.sel != at && (at >= 0 || matches!(p.kind, Kind::Menu(_))) {
                p.sel = at;
                let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
            }
        }
    }

    pub(super) fn pop_click(&mut self, x: i32, y: i32) {
        let at = self.pop_at(x, y);
        if at >= 0 {
            self.pop_choose(at);
        }
    }

    /// Save the search address from the dialog, and use it when it is new.
    fn keep_search(&mut self, text: &str) {
        let Some(u) = store::search_template(text) else {
            if !text.trim().is_empty() {
                self.modals.push(Modal::Msg("Alamat pencariannya belum lengkap. Tulis %s di tempat kata kunci, contohnya https://kagi.com/search?q=%s".into()));
            }
            return;
        };
        let old = self.search_for.take().filter(|i| *i < self.set.searches.len());
        if let Some(i) = self.set.searches.iter().position(|x| *x == u) {
            // Already on the list.
            if old.is_none() {
                self.set.search_own = self.set.searches[i].clone();
            }
        } else if let Some(i) = old {
            let was = std::mem::replace(&mut self.set.searches[i], u.clone());
            if was == self.set.search_own {
                self.set.search_own = u;
            }
        } else if self.set.searches.len() < SEARCH_MAX {
            self.set.searches.push(u.clone());
            self.set.search_own = u;
        }
        self.save_settings();
    }

    fn pop_choose(&mut self, at: i32) {
        if let Some(Pop { kind: Kind::Keys { act, chord, note }, .. }) = &mut self.pop {
            let (i, new) = (*act, *chord);
            if at == 2 {
                let main = keys::ACTS[i].main;
                if let Some(other) = keys::taken(i, main) {
                    *note = trf("{} sudah dipakai untuk {}", &[&keys::names(main).join("+"), &tr(other.label)]);
                } else {
                    *chord = main;
                    note.clear();
                }
                self.pop.as_mut().unwrap().sel = 1;
                let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
                return;
            }
            if at == 1 {
                self.set.keys = keys::choose(i, new);
                self.save_settings();
            }
            self.close_pop();
            let _ = unsafe { InvalidateRect(Some(self.hwnd), None, false) };
            return;
        }
        // Zoom buttons can be clicked repeatedly: the menu stays open. Full screen sits beside them but closes it.
        if let Some(Kind::Menu(v)) = self.pop.as_ref().map(|p| &p.kind) {
            if let Some(Item { look: Look::Zoom, ev: Some(Ev::Cmd(c)), .. }) = v.get(at as usize) {
                let c = *c;
                if c == Cmd::Fullscreen {
                    self.close_pop();
                    self.pop_closed = None;
                    post(Ev::Cmd(c));
                    return;
                }
                self.command(c);
                let t = &self.tabs[self.active];
                let z = t.view.as_ref().map_or(1.0, |v| v.zoom_now());
                if let Some(Kind::Menu(v)) = self.pop.as_mut().map(|p| &mut p.kind) {
                    if let Some(i) = v.iter_mut().find(|i| i.look == Look::Zoom && !i.text.is_empty()) {
                        i.text = format!("{:.0}%", z * 100.0);
                    }
                }
                let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
                return;
            }
        }
        // So can the toolbar and start page choices: several can be set in one go.
        let tool = match self.pop.as_ref().map(|p| &p.kind) {
            Some(Kind::Menu(v)) => v.get(at as usize).and_then(|i| match i.ev {
                Some(Ev::Tool(t)) => Some(Ev::Tool(t)),
                Some(Ev::HomePart(t)) => Some(Ev::HomePart(t)),
                _ => None,
            }),
            _ => None,
        };
        if let Some(ev) = tool {
            self.handle(ev);
            let (set, home) = (std::array::from_fn::<bool, { TOOLS.len() }, _>(|i| self.tool(i)), self.set.home);
            if let Some(Kind::Menu(v)) = self.pop.as_mut().map(|p| &mut p.kind) {
                for i in v {
                    match i.ev {
                        Some(Ev::Tool(t @ 0..TOOL_RESET)) => i.on = set.get(t as usize).copied().unwrap_or(false),
                        Some(Ev::HomePart(t @ 0..TOOL_RESET)) => i.on = home & 1 << t != 0,
                        _ => {}
                    }
                }
            }
            let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
            return;
        }
        if let Some(Kind::AddMark { title, url }) = self.pop.as_ref().map(|p| &p.kind) {
            let (te, ue) = (*title, *url);
            if at == 1 {
                let (name, addr) = (win_text(te), win_text(ue));
                if !addr.trim().is_empty() {
                    let u = store::resolve(addr.trim(), self.set.search_base());
                    let title = if name.trim().is_empty() { host_of(&u).to_string() } else { name.trim().to_string() };
                    if !self.marks.iter().any(|m| m.url == u) {
                        if let Some(bytes) = self.fav_bytes.get(logo_key(&u)) {
                            let _ = std::fs::write(store::icon_file(&self.dir, logo_key(&u)), bytes);
                        }
                        let folder = if self.tabs[self.active].page == Page::Bookmarks { self.open_dir().to_string() } else { String::new() };
                        self.marks.push(Bookmark { url: u, title, folder });
                        self.save_marks();
                        self.load_icons();
                    }
                }
            }
            self.close_pop();
            self.pop_closed = None;
            return;
        }
        if let Some(Kind::Rename { edit, group }) = self.pop.as_ref().map(|p| &p.kind) {
            let (ed, g) = (*edit, *group);
            if at == 1 {
                let name = win_text(ed);
                if g == PROFILE_NEW {
                    let clean = crate::store::clean_profile(&name);
                    if !clean.is_empty() && clean != "default" {
                        self.switch_profile(&clean);
                    }
                } else if g == AWAKE_NEW {
                    if !name.trim().is_empty() && store::site_of(&name).is_none() {
                        self.modals.push(Modal::Msg("Alamat situsnya belum lengkap. Contoh: spotify.com".into()));
                    }
                    self.keep_awake(&name);
                    self.save_settings();
                } else if g == BLOCK_NEW {
                    match store::site_of(&name) {
                        Some(d) if !self.set.block_sites.contains(&d) && self.set.block_sites.len() < AWAKE_MAX => {
                            self.set.block_sites.push(d);
                            self.save_settings();
                            self.switch_blocker();
                        }
                        None if !name.trim().is_empty() => self.modals.push(Modal::Msg("Alamat situsnya belum lengkap. Contoh: spotify.com".into())),
                        _ => {}
                    }
                } else if g == SEARCH_NEW {
                    self.keep_search(&name);
                } else if g == MARK_NAME {
                    let name: String = name.trim().chars().take(200).collect();
                    if let (Some(m), false) = (self.marks.get_mut(self.mark_for), name.is_empty()) {
                        m.title = name;
                        self.save_marks();
                    }
                } else if g == FOLDER_NEW || g == FOLDER_NAME {
                    let name: String = name.trim().chars().take(60).collect();
                    if name.is_empty() {
                    } else if g == FOLDER_NEW {
                        if let Some(m) = self.marks.get_mut(self.mark_for) {
                            m.folder = name;
                            self.save_marks();
                        }
                    } else {
                        let old = std::mem::take(&mut self.dir_for);
                        let new = store::join_dir(store::split_dir(&old).0, &name);
                        if !old.is_empty() {
                            if store::inside(&self.mark_dir, &old) {
                                self.mark_dir = format!("{new}{}", &self.mark_dir[old.len()..]);
                            }
                            store::rename_dir(&mut self.marks, &old, &new);
                            self.save_marks();
                        }
                    }
                } else if !name.trim().is_empty() {
                    if let Some(info) = self.groups.get_mut(g as usize - 1) {
                        info.name = name.trim().to_string();
                        self.save_all();
                    }
                }
            }
            self.close_pop();
            self.pop_closed = None;
            return;
        }
        let ev = match self.pop.as_mut().map(|p| &mut p.kind) {
            Some(Kind::Menu(v)) => v.get_mut(at as usize).and_then(|i| i.ev.take()),
            Some(Kind::Ask(_, _, ev, _)) if at == 1 => ev.take(),
            _ => None,
        };
        if let (Some(p), Some(Ev::PageMore(_))) = (&mut self.pop, &ev) {
            p.tag = 0; // another menu follows: the page must not take the keyboard back in between
        }
        self.close_pop();
        self.pop_closed = None;
        if let Some(ev) = ev {
            post(ev);
        }
    }

    /// The entry of the main menu one line below or above the selected one, as close to its column as possible.
    /// Past the last line it goes on at the other end.
    fn pop_beside(&self, down: bool) -> i32 {
        let Some(Pop { kind: Kind::Menu(v), sel, w, .. }) = &self.pop else { return -1 };
        let rs = self.menu_rects(v, *w);
        let Some(from) = rs.get(*sel as usize) else { return -1 };
        let live = || (0..v.len()).filter(|i| v[*i].ev.is_some());
        let line = |i: usize| (rs[i].top + rs[i].bottom) / 2;
        let here = (from.top + from.bottom) / 2;
        let next = if down {
            live().map(line).filter(|y| *y > here + 4).min().or_else(|| live().map(line).min())
        } else {
            live().map(line).filter(|y| *y < here - 4).max().or_else(|| live().map(line).max())
        };
        let Some(y) = next else { return *sel };
        live().filter(|i| (line(*i) - y).abs() <= 4).min_by_key(|i| (rs[*i].left - from.left).abs()).map_or(*sel, |i| i as i32)
    }

    pub(super) fn pop_key(&mut self, vk: u16) {
        if self.key_caught(vk) {
            return;
        }
        let Some(p) = &mut self.pop else { return };
        match VIRTUAL_KEY(vk) {
            VK_ESCAPE => return self.close_pop(),
            VK_RETURN | VK_SPACE => {
                let sel = p.sel;
                if sel >= 0 {
                    self.pop_choose(sel);
                }
                return;
            }
            VK_DOWN | VK_UP if p.tag == 1 && p.sel >= 0 => {
                let at = self.pop_beside(VIRTUAL_KEY(vk) == VK_DOWN);
                self.pop.as_mut().unwrap().sel = at;
            }
            VK_DOWN | VK_UP | VK_LEFT | VK_RIGHT | VK_TAB => match &p.kind {
                Kind::Menu(v) => {
                    let n = v.len() as i32;
                    let back = match VIRTUAL_KEY(vk) {
                        VK_LEFT => !lang::rtl(),
                        VK_RIGHT => lang::rtl(),
                        VK_TAB => unsafe { GetKeyState(VK_SHIFT.0 as i32) < 0 },
                        k => k == VK_UP,
                    };
                    let d = if back { -1 } else { 1 };
                    let mut i = if p.sel < 0 && d < 0 { n } else { p.sel };
                    for _ in 0..n {
                        i = (i + d).rem_euclid(n);
                        if v[i as usize].ev.is_some() {
                            break;
                        }
                    }
                    p.sel = i;
                }
                Kind::Ask(.., cancel) => p.sel = if *cancel { 1 - p.sel.clamp(0, 1) } else { 1 },
                Kind::AddMark { .. } | Kind::Rename { .. } => p.sel = 1 - p.sel.clamp(0, 1),
                Kind::Keys { act, chord, .. } => {
                    let n = if *chord == keys::ACTS[*act].main { 2 } else { 3 };
                    p.sel = (p.sel + 1).rem_euclid(n);
                }
            },
            _ => return,
        }
        let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
    }

    pub fn paint_pop(&mut self, dc: HDC) {
        self.swap_size();
        self.paint_menu(dc);
        self.swap_size();
    }

    fn paint_menu(&self, dc: HDC) {
        let Some(p) = &self.pop else { return };
        let buf = Surface::new(dc, p.w, p.h);
        let c = Canvas::new(&buf);
        let k = self.col();
        let s = |v: i32| self.s(v);
        let (ga, gb) = self.grad();
        c.fill(&rect(0, 0, p.w, p.h), lerp(k.field, k.bar, 0.35));
        match &p.kind {
            Kind::Menu(v) => {
                let rs = self.menu_rects(v, p.w);
                for (i, it) in v.iter().enumerate() {
                    let r = rs[i];
                    let on = p.sel == i as i32;
                    match it.look {
                        Look::Banner => {
                            c.round2(&r, s(14), ga, gb);
                            c.round(&rect(r.right - s(64), r.top, s(66), s(66)), s(33), 0x1cffffff);
                            c.round(&rect(r.right - s(38), r.top + s(20), s(38), s(38)), s(19), 0x22ffffff);
                            if self.account.is_some() {
                                self.avatar(&c, &rect(r.left + s(12), r.top + s(11), s(44), s(44)));
                            } else {
                                c.round(&rect(r.left + s(12), r.top + s(11), s(44), s(44)), s(14), 0xf01a1522);
                                c.logo(r.left + s(19), r.top + s(18), s(30));
                            }
                            let who = self.account.as_ref().map_or("Madify", |a| &a.name);
                            c.text(who, &rect(r.left + s(68), r.top + s(10), s(200), s(26)), &self.fonts.title, 0xffffff, LEFT);
                            c.text(&it.text, &RECT { left: r.left + s(68), top: r.top + s(35), right: r.right - s(8), bottom: r.top + s(55) }, &self.fonts.small, 0xffffff, LEFT);
                            continue;
                        }
                        Look::Slim | Look::Half => {
                            if on {
                                c.round(&r, s(9), op(k.hover));
                            }
                            c.text(it.glyph, &rect(r.left + s(8), r.top, s(24), s(32)), &self.fonts.icon, if on { self.ac() } else { k.dim }, CENTER);
                            let key = if it.look == Look::Slim { it.key.as_str() } else { "" };
                            let kw = if key.is_empty() { s(4) } else { c.text_width(key, &self.fonts.small) + s(18) };
                            c.text(&it.text, &RECT { left: r.left + s(41), right: r.right - kw, ..r }, &self.fonts.ui, k.text, LEFT);
                            c.text(key, &RECT { right: r.right - s(10), ..r }, &self.fonts.small, k.dim, RIGHT);
                            continue;
                        }
                        Look::Zoom => {
                            if v[i - 1].look != Look::Zoom {
                                let end = (i..v.len()).take_while(|j| v[*j].look == Look::Zoom).last().unwrap_or(i);
                                c.round(&RECT { right: rs[end].right, ..r }, s(9), op(lerp(k.field, k.hover, 0.45)));
                                c.fill(&rect(rs[end].left, r.top, 1, r.bottom - r.top), k.hover);
                                c.text("\u{E8A3}", &rect(s(14), r.top, s(24), s(30)), &self.fonts.icon, k.dim, CENTER);
                                c.text(tr("Zoom"), &rect(s(47), r.top, r.left - s(53), s(30)), &self.fonts.ui, k.text, LEFT);
                            }
                            let live = it.ev.is_some();
                            if on {
                                c.round(&r, s(9), op(k.hover));
                            }
                            let fg = if !live { lerp(k.bar, k.dim, 0.5) } else if on { self.ac() } else { k.text };
                            if it.text.is_empty() {
                                c.text(it.glyph, &r, &self.fonts.icon, fg, CENTER);
                            } else {
                                c.text(&it.text, &r, &self.fonts.ui, fg, CENTER);
                            }
                            continue;
                        }
                        Look::Foot => {
                            if on {
                                c.round(&r, s(9), op(k.hover));
                            }
                            if v[i - 1].look == Look::Foot {
                                c.text(it.glyph, &r, &self.fonts.icon, if on { self.ac() } else { k.text }, CENTER);
                                continue;
                            }
                            c.fill(&rect(0, r.top - s(6), p.w, 1), k.hover);
                            // The selected icon's name, or the selected entry's shortcut, stands here for the moment.
                            let sel = v.get(p.sel.max(0) as usize).filter(|_| p.sel >= 0);
                            let (glyph, text, fg) = match sel {
                                Some(x) if x.look == Look::Foot => (x.glyph, &x.text, self.ac()),
                                Some(x) if x.look == Look::Half && !x.key.is_empty() => (x.glyph, &x.key, k.dim),
                                _ => (it.glyph, &it.text, self.flame()),
                            };
                            c.text(glyph, &rect(r.left + s(8), r.top, s(24), s(32)), &self.fonts.icon, fg, CENTER);
                            c.text(text, &RECT { left: r.left + s(41), ..r }, &self.fonts.ui, k.text, LEFT);
                            continue;
                        }
                        Look::Off => {
                            let fg = lerp(k.bar, k.dim, 0.5);
                            c.text(it.glyph, &rect(r.left + s(7), r.top + s(5), s(28), s(28)), &self.fonts.icon, fg, CENTER);
                            c.text(&it.text, &RECT { left: r.left + s(44), ..r }, &self.fonts.ui, fg, LEFT);
                            c.text(&it.key, &RECT { right: r.right - s(12), ..r }, &self.fonts.small, fg, RIGHT);
                            continue;
                        }
                        Look::Row => {}
                    }
                    if it.text.is_empty() {
                        c.fill(&rect(s(14), r.top + s(5), p.w - s(28), 1), k.hover);
                        continue;
                    }
                    if it.ev.is_none() {
                        // Section title; only the Fire Meter menu uses the memory bar.
                        if p.tag != 2 {
                            c.text(&it.text, &rect(r.left + s(12), r.top, r.right - s(24), s(38)), &self.fonts.semi, k.dim, LEFT);
                            continue;
                        }
                        c.text(&it.text, &rect(r.left + s(12), r.top, r.right - s(24), s(24)), &self.fonts.semi, k.text, LEFT);
                        let b = rect(r.left + s(12), r.top + s(27), r.right - r.left - s(24), s(5));
                        c.round(&b, s(2), op(k.hover));
                        let w = ((b.right - b.left) as f32 * self.heat()) as i32;
                        c.round2(&RECT { right: b.left + w.max(s(5)), ..b }, s(2), ga, gb);
                        continue;
                    }
                    if on {
                        c.round2(&r, s(10), 0x4c << 24 | ga & 0xffffff, 0x24 << 24 | gb & 0xffffff);
                    }
                    let g = rect(r.left + s(7), r.top + s(5), s(28), s(28));
                    let fg = if on || it.on { self.ac() } else { k.dim };
                    match &it.ev {
                        Some(Ev::OpenMark(u)) => self.badge(&c, u, &it.text, g.left + s(5), g.top + s(5), s(18), self.logo(logo_key(u)).as_ref()),
                        _ => c.text(it.glyph, &g, &self.fonts.icon, fg, CENTER),
                    }
                    let kw = if it.key.is_empty() { s(12) } else { c.text_width(&it.key, &self.fonts.small) + s(18) };
                    c.text(&it.text, &RECT { left: r.left + s(44), top: r.top, right: r.right - kw, bottom: r.bottom }, &self.fonts.ui, k.text, LEFT);
                    c.text(&it.key, &RECT { right: r.right - s(12), ..r }, &self.fonts.small, k.dim, RIGHT);
                    if it.on {
                        c.text("\u{E73E}", &rect(r.right - s(34), r.top, s(22), s(38)), &self.fonts.icon, self.ac(), CENTER);
                    }
                }
            }
            Kind::Rename { group, .. } => {
                let (head, label, ok) = match *group {
                    PROFILE_NEW => (tr("Profil baru"), tr("Nama profil"), tr("Buat")),
                    AWAKE_NEW => (tr("Situs yang tidak ditidurkan"), tr("Alamat situs, misalnya spotify.com"), tr("Tambah")),
                    BLOCK_NEW => (tr("Daftar situs"), tr("Alamat situs, misalnya spotify.com"), tr("Tambah")),
                    SEARCH_NEW => (tr("Mesin pencari sendiri"), tr("Alamat pencarian, dengan %s di tempat kata kunci"), tr("Simpan")),
                    MARK_NAME => (tr("Ganti nama bookmark"), tr("Nama"), tr("Simpan")),
                    FOLDER_NEW => (tr("Folder baru"), tr("Nama folder"), tr("Buat")),
                    FOLDER_NAME => (tr("Ganti nama folder"), tr("Nama folder"), tr("Simpan")),
                    _ => (tr("Ganti nama grup"), tr("Nama grup"), tr("Simpan")),
                };
                c.round2(&rect(-s(4), -s(6), p.w + s(8), s(10)), s(2), ga, gb);
                c.text(head, &rect(s(20), s(9), p.w - s(40), s(24)), &self.fonts.title, k.text, LEFT);
                c.text(label, &rect(s(22), s(34), p.w - s(40), s(16)), &self.fonts.small, k.dim, LEFT);
                let b = self.ask_buttons(p);
                for i in 0..2 {
                    let on = p.sel == i as i32;
                    if on {
                        c.round2(&inset(&b[i], -s(3)), s(22), 0x60 << 24 | ga & 0xffffff, 0x60 << 24 | gb & 0xffffff);
                    }
                    if i == 1 {
                        c.round2(&b[i], s(19), ga, gb);
                    } else {
                        c.round(&b[i], s(19), op(k.hover));
                    }
                    c.text(if i == 1 { ok } else { tr("Batal") }, &b[i], &self.fonts.semi, if i == 1 { 0xffffff } else { k.text }, CENTER);
                }
            }
            Kind::AddMark { .. } => {
                c.round2(&rect(-s(4), -s(6), p.w + s(8), s(10)), s(2), ga, gb);
                c.text(tr("Tambah bookmark"), &rect(s(20), s(9), p.w - s(40), s(24)), &self.fonts.title, k.text, LEFT);
                c.text(tr("Nama"), &rect(s(22), s(34), p.w - s(40), s(16)), &self.fonts.small, k.dim, LEFT);
                c.text(tr("Alamat"), &rect(s(22), s(104), p.w - s(40), s(16)), &self.fonts.small, k.dim, LEFT);
                let b = self.ask_buttons(p);
                for i in 0..2 {
                    let on = p.sel == i as i32;
                    if on {
                        c.round2(&inset(&b[i], -s(3)), s(22), 0x60 << 24 | ga & 0xffffff, 0x60 << 24 | gb & 0xffffff);
                    }
                    if i == 1 {
                        c.round2(&b[i], s(19), ga, gb);
                    } else {
                        c.round(&b[i], s(19), op(k.hover));
                    }
                    c.text(tr(if i == 1 { "Simpan" } else { "Batal" }), &b[i], &self.fonts.semi, if i == 1 { 0xffffff } else { k.text }, CENTER);
                }
            }
            Kind::Keys { act, chord, note } => {
                c.round2(&rect(-s(4), -s(6), p.w + s(8), s(10)), s(2), ga, gb);
                c.text(tr(keys::ACTS[*act].label), &rect(s(20), s(14), p.w - s(40), s(26)), &self.fonts.title, k.text, LEFT);
                let line = rect(s(22), s(42), p.w - s(44), s(20));
                if note.is_empty() {
                    c.text(tr("Tekan kombinasi tombol yang baru"), &line, &self.fonts.small, k.dim, LEFT);
                } else {
                    c.text("\u{E7BA}", &RECT { right: line.left + s(16), ..line }, &self.fonts.icon, 0xe0263c, CENTER);
                    c.text(note, &RECT { left: line.left + s(24), ..line }, &self.fonts.small, k.text, LEFT);
                }
                let names = keys::names(*chord);
                let wide: Vec<i32> = names.iter().map(|n| (c.text_width(n, &self.fonts.title) + s(28)).max(s(46))).collect();
                let mut x = (p.w - wide.iter().sum::<i32>() - (wide.len() as i32 - 1) * s(8)) / 2;
                for (name, w) in names.iter().zip(wide) {
                    self.key_cap(&c, rect(x, s(82), w, s(42)), name, &self.fonts.title);
                    x += w + s(8);
                }
                let b = self.key_buttons(p);
                let n = if *chord == keys::ACTS[*act].main { 2 } else { 3 };
                for (i, r) in b.iter().enumerate().take(n) {
                    if p.sel == i as i32 {
                        c.round2(&inset(r, -s(3)), s(22), 0x60 << 24 | ga & 0xffffff, 0x60 << 24 | gb & 0xffffff);
                    }
                    if i == 1 {
                        c.round2(r, s(19), ga, gb);
                    } else {
                        c.round(r, s(19), op(k.hover));
                    }
                    c.text(tr(["Batal", "Simpan", "Kembalikan bawaan"][i]), r, &self.fonts.semi, if i == 1 { 0xffffff } else { k.text }, CENTER);
                }
            }
            Kind::Ask(text, ok, ev, cancel) => {
                c.round2(&rect(-s(4), -s(6), p.w + s(8), s(10)), s(2), ga, gb);
                self.chip(&c, s(22), s(24) + s(22), s(44), if ev.is_some() { "\u{E7BA}" } else { "\u{E946}" });
                c.para(text, &RECT { left: s(84), top: s(30), right: p.w - s(24), bottom: p.h - s(66) }, &self.fonts.bold, k.text);
                let b = self.ask_buttons(p);
                for i in 0..2 {
                    if i == 0 && !cancel {
                        continue;
                    }
                    let on = p.sel == i as i32;
                    if on {
                        c.round2(&inset(&b[i], -s(3)), s(22), 0x60 << 24 | ga & 0xffffff, 0x60 << 24 | gb & 0xffffff);
                    }
                    if i == 1 {
                        c.round2(&b[i], s(19), ga, gb);
                    } else {
                        c.round(&b[i], s(19), op(k.hover));
                    }
                    c.text(tr(if i == 1 { ok } else { "Batal" }), &b[i], &self.fonts.semi, if i == 1 { 0xffffff } else { k.text }, CENTER);
                }
            }
        }
        buf.copy_to(dc, 0, 0);
    }
}
