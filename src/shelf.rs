//! The launcher's screen: the games' posters on a shelf, the chosen one's name and a button to play it; without games,
//! how to add them. Always sideways, to either side, and clear of the camera's cutout.
use crate::games::{Game, State};
use image::{imageops, RgbaImage};
use std::path::PathBuf;
use ui::anim::Anim;
use ui::sys::now;
use ui::theme::{self, Theme};
use ui::{cover, fade, icon, rgb, Align, Canvas, Color, Gesture, Gestures, Rect, Style, Tex, Touch, Weight, WHITE, WHOLE};

/// A picture of the game: pixels until the first frame puts them on the graphics chip.
enum Pic {
    Pixels(RgbaImage),
    Ready(Tex),
    None,
}
impl Pic {
    fn tex(&mut self) -> Option<&Tex> {
        if let Pic::Pixels(px) = self {
            *self = Pic::Ready(Tex::rgba(px.width() as i32, px.height() as i32, px.as_raw()));
        }
        match self {
            Pic::Ready(t) => Some(t),
            _ => None,
        }
    }
}

/// The poster as it is shown, and a small blurred one for the background.
pub fn pictures(poster: Option<&PathBuf>) -> (Option<RgbaImage>, Option<RgbaImage>) {
    let Some(path) = poster else { return (None, None) };
    let item = library::index::Item { path: path.clone(), ..Default::default() };
    match library::decode::fit(&item, (480, 680)) {
        Ok(px) => {
            // small, blurred, and stretched by the graphics chip: that is the backdrop's soft look
            let small = imageops::blur(&imageops::thumbnail(&px, 48, 68), 2.0);
            (Some(px), Some(small))
        }
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            (None, None)
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Hit {
    Poster(usize),
    Chip(usize),
    Play,
    Gear,
    Always,
}

pub struct Shelf {
    pub games: Vec<Game>,
    pub state: State,
    pub state_file: PathBuf,
    posters: Vec<(Pic, Pic)>,
    icon: Pic,
    scrim: Pic,
    chosen: usize,
    /// The chip chosen for each game.
    pub choice: Vec<usize>,
    rings: Vec<Anim>,
    scroll: f32,
    most_scroll: f32,
    /// The chosen poster is to be scrolled into view at the next frame.
    reveal: bool,
    menu: bool,
    /// 1 or 3: see App::turned.
    held: usize,
    gestures: Gestures,
    /// Places to tap in the last frame.
    hits: Vec<(Rect, Hit)>,
    /// The game to start: the window closes for it.
    pub launch: Option<usize>,
}

impl Shelf {
    pub fn new(games: Vec<Game>, pictures: Vec<(Option<RgbaImage>, Option<RgbaImage>)>, state: State, state_file: PathBuf) -> Shelf {
        let n = games.len();
        let last = state.last.clone();
        let chosen = last.as_ref().and_then(|(id, _)| games.iter().position(|g| g.id == *id)).unwrap_or(0);
        let mut choice = vec![0; n];
        if let Some((_, c)) = last {
            if chosen < n && c < games[chosen].choices.len() {
                choice[chosen] = c;
            }
        }
        let pic = |p: Option<RgbaImage>| p.map_or(Pic::None, Pic::Pixels);
        let icon = image::load_from_memory(include_bytes!("../install/raze.png")).map(|i| i.to_rgba8());
        Shelf {
            games,
            state,
            state_file,
            posters: pictures.into_iter().map(|(a, b)| (pic(a), pic(b))).collect(),
            icon: pic(icon.ok()),
            scrim: Pic::Pixels(scrim()),
            chosen,
            choice,
            rings: (0..n).map(|i| Anim::at((i == chosen) as u8 as f32)).collect(),
            scroll: 0.0,
            most_scroll: 0.0,
            reveal: true,
            menu: false,
            held: 3,
            gestures: Gestures::default(),
            hits: vec![],
            launch: None,
        }
    }
    fn choose(&mut self, i: usize) {
        self.chosen = i;
        self.reveal = true;
        for (j, r) in self.rings.iter_mut().enumerate() {
            r.go((i == j) as u8 as f32, 300.0, now());
        }
    }
    fn tap(&mut self, x: f32, y: f32) {
        let hit = self.hits.iter().rev().find(|h| h.0.has(x, y)).map(|h| h.1);
        if self.menu {
            self.menu = false;
            if hit == Some(Hit::Always) {
                self.state.always = !self.state.always;
                if let Err(e) = self.state.save(&self.state_file) {
                    eprintln!("{}: {e}", self.state_file.display());
                }
            }
            return;
        }
        match hit {
            Some(Hit::Poster(i)) => self.choose(i),
            Some(Hit::Chip(j)) => self.choice[self.chosen] = j,
            Some(Hit::Play) => self.launch = Some(self.chosen),
            Some(Hit::Gear) => self.menu = true,
            Some(Hit::Always) | None => {}
        }
    }

    fn draw_side(&mut self, c: &mut Canvas, th: &Theme, q: f32, x: f32) {
        let w = 31.0 * q;
        let g = &self.games[self.chosen];
        let title_font = (3.6 * q, Weight::Semibold);
        let title = wrap(c, &g.title, title_font, w);
        let played = self.state.played(&g.id).map_or("not played yet".to_string(), |t| format!("last played {}", when(t)));
        let mut meta = [g.edition.as_str(), &played].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" · ");
        if let Some(first) = meta.get(..1) {
            meta = first.to_uppercase() + &meta[1..];
        }
        // the chips in rows
        let chip_font = (1.1 * q, Weight::Medium);
        let (chip_h, chip_gap) = (2.65 * q, 0.7 * q);
        let mut chips = vec![];
        if g.choices.len() > 1 {
            let (mut cx, mut row) = (0.0, 0);
            for (j, ch) in g.choices.iter().enumerate() {
                let cw = c.width(&ch.label, chip_font) + 2.4 * q;
                if cx > 0.0 && cx + cw > w {
                    (cx, row) = (0.0, row + 1);
                }
                chips.push((j, cx, row, cw));
                cx += cw + chip_gap;
            }
        }
        let rows = chips.last().map_or(0, |c| c.2 + 1) as f32;
        let gap = 1.2 * q;
        let (title_line, meta_h, button_h) = (3.78 * q, 1.8 * q, 4.45 * q);
        let chips_h = if rows > 0.0 { 0.4 * q + rows * chip_h + (rows - 1.0) * chip_gap + gap } else { 0.0 };
        let total = title.len() as f32 * title_line + gap + meta_h + chips_h + gap + 1.2 * q + button_h;
        let mut y = (c.h - q) / 2.0 - total / 2.0;
        for line in &title {
            c.text(line, x, y + title_line / 2.0, title_font, Align::Left, th.on);
            y += title_line;
        }
        y += gap;
        c.text(&meta, x, y + meta_h / 2.0, (1.2 * q, Weight::Medium), Align::Left, th.sub);
        y += meta_h + gap;
        if rows > 0.0 {
            y += 0.4 * q;
            for &(j, cx, row, cw) in &chips {
                let r = Rect::new(x + cx, y + row as f32 * (chip_h + chip_gap), cw, chip_h);
                let on = self.choice[self.chosen] == j;
                c.rect(r, chip_h / 2.0, if on { fade(th.accent, 0.28) } else { fade(th.on, 0.08) });
                c.ring(r, chip_h / 2.0, 0.1 * q, if on { fade(th.accent, 0.85) } else { fade(th.on, 0.2) });
                c.text(&g.choices[j].label, r.x + 1.2 * q, r.center().1, chip_font, Align::Left, th.on);
                self.hits.push((r.grow(0.3 * q), Hit::Chip(j)));
            }
            y += chips_h - 0.4 * q;
        }
        y += 1.2 * q;
        let font = (1.5 * q, Weight::Semibold);
        let label = "Play";
        let bw = 2.2 * q + 1.5 * q + q + c.width(label, font) + 2.8 * q;
        let b = Rect::new(x, y, bw, button_h);
        c.rect(b, button_h / 2.0, th.accent);
        c.icon(icon::PLAYER_PLAY_FILLED, x + 2.2 * q + 0.75 * q, b.center().1, 1.5 * q, th.on_accent);
        c.text(label, x + 2.2 * q + 2.5 * q, b.center().1, font, Align::Left, th.on_accent);
        self.hits.push((b.grow(q), Hit::Play));
    }

    /// The posters from `x` on, as far as `end`. True: something moves.
    fn draw_posters(&mut self, c: &mut Canvas, th: &Theme, q: f32, x: f32, end: f32) -> bool {
        let t = now();
        let ph = 0.64 * c.h;
        let pw = ph * 342.0 / 482.0;
        let add_w = ph * 0.62;
        let gap = 2.0 * q;
        let n = self.games.len();
        self.most_scroll = (n as f32 * (pw + gap) + add_w - (end - x)).max(0.0);
        if std::mem::take(&mut self.reveal) {
            // the whole of the chosen poster on the screen, with its neighbours where there is room
            let left = self.chosen as f32 * (pw + gap);
            self.scroll = self.scroll.min(left - gap).max(left + pw + gap - (end - x));
        }
        self.scroll = self.scroll.clamp(0.0, self.most_scroll);
        let cy = c.h / 2.0;
        // room for the ring of the first one; on the cutout's side the posters stop at the margin, on the other at the edge
        let stop = if self.held == 1 { end } else { c.w };
        c.clip(Some(Rect::new(x - 2.0 * q, 0.0, stop - x + 2.0 * q, c.h)));
        let mut moving = false;
        for i in 0..n {
            let k = self.rings[i].value(t);
            moving |= self.rings[i].moving(t);
            let s = 0.9 + 0.1 * k;
            let left = x - self.scroll + i as f32 * (pw + gap);
            let r = Rect::around(left + pw / 2.0, cy, pw * s, ph * s);
            let corner = 1.4 * q * s;
            let a = 0.78 + 0.22 * k;
            match self.posters[i].0.tex() {
                Some(tex) => c.picture(tex, cover(tex.w, tex.h, pw / ph, 0, false), r, corner, fade(WHITE, a)),
                None => made_poster(c, &self.games[i].title, r, corner, a),
            }
            if k > 0.0 {
                let d = 0.5 * q + 0.28 * q;
                c.ring(r.grow(d), corner + d, 0.28 * q, fade(th.accent, k));
            }
            self.hits.push((r, Hit::Poster(i)));
        }
        // where another game goes
        let left = x - self.scroll + n as f32 * (pw + gap);
        let r = Rect::around(left + add_w / 2.0, cy, add_w * 0.9, ph * 0.9);
        c.rect(r, 1.4 * q, fade(th.on, 0.04));
        c.ring(r, 1.4 * q, 0.14 * q, fade(th.on, 0.22));
        let font = (1.05 * q, Weight::Medium);
        let lines = wrap(c, "Add a game: copy its folder into Documents/Games", font, r.w - 3.2 * q);
        let line = 1.5 * font.0;
        let top = cy - (3.4 * q + 0.8 * q + lines.len() as f32 * line) / 2.0;
        c.text("+", r.center().0, top + 1.7 * q, (3.4 * q, Weight::Medium), Align::Center, th.on);
        for (j, l) in lines.iter().enumerate() {
            c.text(l, r.center().0, top + 4.2 * q + (j as f32 + 0.5) * line, font, Align::Center, th.sub);
        }
        c.clip(None);
        moving
    }

    fn draw_empty(&mut self, c: &mut Canvas, th: &Theme, q: f32, (x, end): (f32, f32)) {
        let (top, bottom) = (0.22 * c.h, 0.9 * c.h);
        let mid = (top + bottom) / 2.0;
        let col = (end - x - 4.0 * q) / 2.0;
        let head = (2.6 * q, Weight::Semibold);
        let body = (1.25 * q, Weight::Medium);
        let text = "Raze plays games you own: it needs their original files. Put each game in a folder of its own in `Documents/Games`, from a computer over USB, or in `Games` on a memory card, then come back here.";
        let lines = wrap(c, text, body, col);
        let h = 2.6 * q * 1.2 + q + lines.len() as f32 * 1.6 * body.0;
        let mut y = mid - h / 2.0;
        c.text("No Games Yet", x, y + 1.3 * q, head, Align::Left, th.on);
        y += 2.6 * q * 1.2 + q;
        for l in &lines {
            words(c, l, x, y + 0.8 * body.0, body, q, th);
            y += 1.6 * body.0;
        }
        let steps = [
            ("Duke Nukem 3D", "DUKE3D.GRP, from any edition (GOG, Steam, the CD)"),
            ("Blood", "BLOOD.RFF, SOUNDS.RFF, the tiles files, from One Unit Whole Blood or Fresh Supply"),
            ("Shadow Warrior, Redneck Rampage, Exhumed", "Raze finds them the same way"),
        ];
        let (name, sub) = ((1.2 * q, Weight::Semibold), (1.05 * q, Weight::Medium));
        let x = x + col + 4.0 * q;
        let cards: Vec<_> = steps.iter().map(|(n, s)| (n, wrap(c, s, sub, col - 3.6 * q))).collect();
        let card_h = |subs: usize| 2.8 * q + 1.5 * name.0 + 0.3 * q + subs as f32 * 1.5 * sub.0;
        let total = cards.iter().map(|(_, s)| card_h(s.len())).sum::<f32>() + 1.2 * q * (cards.len() - 1) as f32;
        let mut y = mid - total / 2.0;
        for (n, subs) in cards {
            let r = Rect::new(x, y, col, card_h(subs.len()));
            c.rect(r, 1.4 * q, fade(th.on, 0.05));
            c.ring(r, 1.4 * q, 0.1 * q, fade(th.on, 0.1));
            let mut ty = y + 1.4 * q + 0.75 * name.0;
            c.text(n, x + 1.8 * q, ty, name, Align::Left, th.on);
            ty += 0.75 * name.0 + 0.3 * q;
            for s in &subs {
                c.text(s, x + 1.8 * q, ty + 0.75 * sub.0, sub, Align::Left, th.sub);
                ty += 1.5 * sub.0;
            }
            y += r.h + 1.2 * q;
        }
    }

    fn draw_gear(&mut self, c: &mut Canvas, th: &Theme, q: f32, end: f32) {
        let d = 3.2 * q;
        let r = Rect::new(end - d, 0.065 * c.h, d, d);
        c.rect(r, d / 2.0, fade(th.on, 0.07));
        c.ring(r, d / 2.0, 0.1 * q, fade(th.on, 0.12));
        c.icon(icon::SETTINGS, r.center().0, r.center().1, 1.7 * q, th.on);
        self.hits.push((r.grow(q), Hit::Gear));
        if !self.menu {
            return;
        }
        let font = (1.25 * q, Weight::Medium);
        let label = "Always Start the Last Game";
        let w = c.width(label, font) + 3.6 * q + 5.4 * q;
        let card = Rect::new(end - w, r.y + d + q, w, 5.2 * q);
        c.rect(card, 1.4 * q, th.sheet);
        c.ring(card, 1.4 * q, 0.1 * q, th.line);
        let cy = card.center().1;
        c.text(label, card.x + 1.8 * q, cy, font, Align::Left, th.on);
        let on = self.state.always;
        let pill = Rect::new(card.x + card.w - 1.8 * q - 4.2 * q, cy - 1.2 * q, 4.2 * q, 2.4 * q);
        c.rect(pill, 1.2 * q, if on { th.accent } else { th.chip });
        let knob = if on { pill.x + pill.w - 1.2 * q } else { pill.x + 1.2 * q };
        c.rect(Rect::around(knob, cy, 1.9 * q, 1.9 * q), 0.95 * q, WHITE);
        self.hits.push((card, Hit::Always));
    }
}

impl ui::App for Shelf {
    fn draw(&mut self, c: &mut Canvas) -> bool {
        let th = theme::get();
        self.hits.clear();
        // 1% of the screen's long side, the measure of the design
        let q = c.h * 2272.0 / 1032.0 / 100.0;
        // the canvas stops 27 units before the cutout; with the margin the cutout is 7% away, the other edge 4.5%
        let (notch, far) = (7.0 * q - 27.0, 4.5 * q);
        let (x, end) = if self.held == 3 { (notch, c.w - far) } else { (far, c.w - notch) };
        let whole = c.whole();
        c.rect(whole, 0.0, th.page);
        if !self.games.is_empty() {
            match self.posters[self.chosen].1.tex() {
                Some(tex) => c.picture(tex, cover(tex.w, tex.h, whole.w / whole.h, 0, false), whole, 0.0, [0.4, 0.4, 0.4, 1.0]),
                None => c.rect(whole, 0.0, dim(made_color(&self.games[self.chosen].title), 0.4)),
            }
        }
        if let Some(tex) = self.scrim.tex() {
            c.picture(tex, WHOLE, whole, 0.0, th.page);
        }
        let mut moving = false;
        if self.games.is_empty() {
            self.draw_empty(c, &th, q, (x, end));
        } else {
            let top = 0.065 * c.h;
            let d = 3.2 * q;
            if let Some(tex) = self.icon.tex() {
                c.picture(tex, WHOLE, Rect::new(x, top, d, d), 0.0, WHITE);
            }
            c.text("Raze", x + d + q, top + d / 2.0, (1.35 * q, Weight::Semibold), Align::Left, th.sub);
            self.draw_side(c, &th, q, x);
            moving = self.draw_posters(c, &th, q, x + 34.0 * q, end);
        }
        self.draw_gear(c, &th, q, end);
        moving
    }
    fn touch(&mut self, t: &Touch) {
        match self.gestures.touch(t) {
            Some(Gesture::Tap(x, y)) => self.tap(x, y),
            Some(Gesture::Drag { dx, .. }) => self.scroll = (self.scroll - dx).clamp(0.0, self.most_scroll),
            _ => {}
        }
    }
    /// Always sideways: upright, flat, or under a portrait lock, it stays as it was.
    fn turned(&mut self) -> usize {
        let t = ui::held::turned();
        if t == 1 || t == 3 {
            self.held = t;
        }
        self.held
    }
    fn visible(&mut self, on: bool) {
        ui::held::in_sight(on);
    }
    fn done(&mut self) -> bool {
        self.launch.is_some()
    }
}

/// The text in lines no wider than `w`. Backticks do not count.
fn wrap(c: &mut Canvas, s: &str, font: Style, w: f32) -> Vec<String> {
    let mut lines: Vec<String> = vec![];
    let mut line = String::new();
    for word in s.split(' ') {
        let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if !line.is_empty() && c.width(&next.replace('`', ""), font) > w {
            lines.push(std::mem::replace(&mut line, word.into()));
        } else {
            line = next;
        }
    }
    lines.extend((!line.is_empty()).then_some(line));
    lines
}
/// One line of text whose parts in backticks are names of files or folders, on a background of their own.
fn words(c: &mut Canvas, line: &str, mut x: f32, cy: f32, font: Style, q: f32, th: &Theme) {
    for (i, part) in line.split('`').enumerate() {
        if i % 2 == 1 {
            let w = c.width(part, font);
            c.rect(Rect::new(x, cy - 0.8 * font.0, w + q, 1.6 * font.0), 0.5 * q, fade(th.on, 0.08));
            c.text(part, x + 0.5 * q, cy, font, Align::Left, th.on);
            x += w + q;
        } else {
            x += c.text(part, x, cy, font, Align::Left, th.sub);
        }
    }
}

/// The background's light falls off to the right, where the posters are: the screen's own color, see-through by so much.
fn scrim() -> RgbaImage {
    RgbaImage::from_fn(64, 1, |x, _| {
        let k = x as f32 / 63.0;
        let a = if k < 0.36 { 0.94 - (0.94 - 0.78) * k / 0.36 } else { 0.78 - (0.78 - 0.30) * (k - 0.36) / 0.64 };
        image::Rgba([255, 255, 255, (a * 255.0).round() as u8])
    })
}

/// A color for a game without a poster, always the same for the same name.
fn made_color(name: &str) -> Color {
    const COLORS: [u32; 6] = [0x7AA2F7, 0xBB9AF7, 0xFF9E64, 0x9ECE6A, 0xF7768E, 0x2AC3DE];
    let h = name.bytes().fold(0usize, |h, b| h.wrapping_mul(31).wrapping_add(b as usize));
    rgb(COLORS[h % COLORS.len()])
}
fn dim(c: Color, k: f32) -> Color {
    [c[0] * k, c[1] * k, c[2] * k, c[3]]
}
/// A poster made of the game's name, for a game folder without poster.jpg.
fn made_poster(c: &mut Canvas, name: &str, r: Rect, corner: f32, a: f32) {
    let color = made_color(name);
    c.rect(r, corner, fade(dim(color, 0.35), a));
    c.ring(r, corner, r.w * 0.012, fade(color, a * 0.6));
    let font = (r.w * 0.13, Weight::Semibold);
    let lines = wrap(c, name, font, r.w * 0.8);
    let line = font.0 * 1.15;
    let top = r.y + r.h * 0.62 - lines.len() as f32 * line / 2.0;
    for (i, l) in lines.iter().enumerate() {
        c.text(l, r.center().0, top + (i as f32 + 0.5) * line, font, Align::Center, fade(WHITE, a));
    }
}

/// When a game was last played, in words: "today", "yesterday" or "on Dec 12".
fn when(at: i64) -> String {
    let (day, month, mday) = local(at);
    let today = local(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)).0;
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    match today - day {
        0 => "today".into(),
        1 => "yesterday".into(),
        _ => format!("on {} {mday}", MONTHS[month.clamp(0, 11) as usize]),
    }
}
/// The day number in the phone's time zone, the month (0 to 11) and the day of the month.
fn local(at: i64) -> (i64, i32, i32) {
    // SAFETY: localtime_r fills the tm it is given and keeps nothing
    let tm = unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&at, &mut tm);
        tm
    };
    ((at + tm.tm_gmtoff).div_euclid(86_400), tm.tm_mon, tm.tm_mday)
}
