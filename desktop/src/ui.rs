//! The whole screen: the two circles, the map, the cards and your dictionary. Knows nothing about Windows or Linux.
use crate::draw::{sqrt, width, wrap, Canvas, Rect, Weight::{self, *}};
use alloc::{format, string::{String, ToString}, vec, vec::Vec};
use combine::{db::Db, mine::{self, Own}, pair::{pair, Answer, Branch, Found, Rng, POS}};

pub enum Key { Char(char), Enter, Tab, BackTab, Back, Del, Left, Right, Up, Down, Home, End, PageUp, PageDown, Esc, All, Copy, Cut }
/// Things only the system can do.
pub enum Ask { Speak(String), Copy(String), Paste, Save(String),
    /// Done reading the dictionary for now: its pages can go.
    Rest }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Act { Field(usize), Go, Lucky, Book, Past(usize), Theme, Teach, Node(usize), Hear, HearLine, Example, PairThis, Keep, Credits, Shut, New, Save, Cancel, Kind(usize), CopyAll, Undo, PairKept(usize), Edit(usize), Drop(usize), Bar }

const DK: u32 = 0x2a1030;
const YELLOW: u32 = 0xffd21f;
const PINK: u32 = 0xff8ab5;
const ORANGE: u32 = 0xff7a2a;
const WHITE: u32 = 0xffffff;
const LUCK: [&str; 32] = ["velvet", "thunder", "butcher", "lullaby", "static", "honey", "teeth", "cathedral", "tantrum", "fog", "sequin", "bruise", "engine", "ghost", "gossip", "rust", "carnival", "hunger", "glitter", "oath", "puddle", "wolf", "biscuit", "doom", "lyric", "funeral", "party", "moon", "widow", "neon", "hymn", "marrow"];
const HINT: &str = "Click anything in the map to open it.";
const CREDITS: &str = "Meanings and most examples: WordNet 3.1, © Princeton University, with spellings changed to British. Quotations: novels in the Project Gutenberg collection. Closeness of meaning: ConceptNet Numberbatch by Luminoso Technologies, cut down to fit. How common a word is: wordfreq. Pronunciations: ipa-dict and Britfone. Type: Lexend, with phonetic letters from DejaVu Sans. The dictionary is shared under CC BY-SA 4.0; the app itself is free for non-commercial use under the PolyForm Noncommercial License 1.0.0. Everything runs on this computer and nothing you type leaves it.";

#[derive(Default, Clone)]
struct Field { t: String, at: usize, from: usize }
impl Field {
    fn set(&mut self, s: &str) { self.t = s.into(); self.at = s.len(); self.from = s.len() }
    fn picked(&self) -> (usize, usize) { (self.at.min(self.from), self.at.max(self.from)) }
    fn put(&mut self, s: &str, max: usize) {
        let (a, b) = self.picked();
        self.t.replace_range(a..b, "");
        let mut n = s.len().min(max.saturating_sub(self.t.len()));
        while !s.is_char_boundary(n) { n -= 1 }
        self.t.insert_str(a, &s[..n]);
        self.at = a + n;
        self.from = self.at;
    }
    fn step(&self, back: bool) -> usize {
        if back { self.t[..self.at].chars().next_back().map_or(0, |c| self.at - c.len_utf8()) } else { self.t[self.at..].chars().next().map_or(self.at, |c| self.at + c.len_utf8()) }
    }
}
/// A word in your dictionary. told: it's something the engine doesn't already know.
#[derive(Clone, Default)]
struct Kept { o: Own, say: String, from: String, made: bool, told: bool }
/// A number that springs towards where it should be.
#[derive(Default, Clone, Copy)]
struct Spring { v: f32, d: f32, to: f32 }
impl Spring {
    fn at(v: f32) -> Self { Spring { v, d: 0.0, to: v } }
    fn step(&mut self, dt: f32, fine: f32) -> bool {
        self.d += (190.0 * (self.to - self.v) - 24.0 * self.d) * dt;
        self.v += self.d * dt;
        if (self.to - self.v).abs() < fine && self.d.abs() < fine * 12.0 { self.v = self.to; self.d = 0.0; return false }
        true
    }
}
struct Node { f: Option<Found>, name: String, col: Branch, hub: bool, made: bool, open: bool, wait: f32, x: Spring, y: Spring, w: Spring, h: Spring, s: Spring, born: bool }
impl Node {
    fn label(&self) -> bool { self.f.is_none() }
    fn dashed(&self) -> bool { self.made }
}

pub struct App {
    db: Db<'static>,
    pub ask: Vec<Ask>,
    pub dark: bool,
    pub voice: bool,
    pub calm: bool,
    pub w: f32,
    pub h: f32,
    f: [Field; 6], // the pair, then the form: word, meaning, how to say it, sentence
    kind: usize,
    nodes: Vec<Node>,
    now: Option<(String, String)>,
    past: Vec<(String, String, u32)>,
    kept: Vec<Kept>,
    records: Vec<Vec<u8>>,
    msg: String,
    note: String,
    teach: Option<String>,
    book: bool,
    form: bool,
    editing: Option<usize>,
    gone: Option<Kept>,
    example: bool,
    credits: bool,
    sep: Spring,
    squeeze: f32,
    scroll: f32,
    goal: f32,
    tall: f32,
    hits: Vec<(Rect, Act)>,
    focus: Option<Act>,
    ringed: bool,
    drag: Option<f32>,
    top: f32,
    moving: bool,
    rng: Rng,
}
fn flat(s: &str) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ") }
fn full(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 1);
    let mut c = s.chars();
    if let Some(f) = c.next() { o.extend(f.to_uppercase()); o.push_str(c.as_str()) }
    if !o.is_empty() && !o.ends_with(['.', '!', '?']) { o.push('.') }
    o
}
fn roots(r: &str) -> String { match r.split_once(' ') { Some((a, b)) => format!(" from {a} + {b}"), None => String::new() } }

impl App {
    pub fn new(words: &'static [u8], saved: &str, dark: bool, voice: bool, seed: u32) -> Option<App> {
        let mut a = App {
            db: Db::open(words)?, ask: Vec::new(), dark, voice, calm: false, w: 900.0, h: 700.0, f: Default::default(), kind: 0, nodes: Vec::new(), now: None, past: Vec::new(), kept: Vec::new(),
            records: Vec::new(), msg: format!("Put in two words and press Pair. {HINT}"), note: String::new(), teach: None, book: false, form: false, editing: None, gone: None, example: false, credits: false,
            sep: Spring::default(), squeeze: 0.0, scroll: 0.0, goal: 0.0, tall: 0.0, hits: Vec::new(), focus: None, ringed: false, drag: None, top: 0.0, moving: true, rng: Rng(seed | 1),
        };
        for l in saved.lines() {
            let v: Vec<&str> = l.split('\t').collect();
            match v[..] {
                ["theme", t] => a.dark = t == "dark",
                ["pair", x, y, s] => a.past.push((x.into(), y.into(), s.parse().unwrap_or(0))),
                ["word", w, pos, ipa, say, def, ex, from, made, told, roots] if !w.is_empty() => a.kept.push(Kept { o: Own { w: w.into(), pos: pos.into(), ipa: ipa.into(), def: def.into(), ex: ex.into(), roots: roots.into() }, say: say.into(), from: from.into(), made: made == "1", told: told == "1" }),
                _ => {}
            }
        }
        a.learn();
        let (x, y, s) = a.past.first().cloned().unwrap_or(("ghost".into(), "lyric".into(), 0));
        a.f[0].set(&x);
        a.f[1].set(&y);
        a.go(s, false);
        a.msg = format!("Put in two words and press Pair. {HINT}");
        a.ask = vec![Ask::Rest];
        Some(a)
    }
    fn learn(&mut self) {
        self.kept.sort_by(|a, b| a.o.w.to_lowercase().cmp(&b.o.w.to_lowercase()));
        self.records = self.kept.iter().filter(|k| k.told).filter_map(|k| mine::record(&self.db, &k.o)).collect();
        self.ask.push(Ask::Rest);
    }
    fn save(&mut self) {
        let mut o = format!("theme\t{}\n", if self.dark { "dark" } else { "light" });
        for (a, b, s) in &self.past { o.push_str(&format!("pair\t{a}\t{b}\t{s}\n")) }
        for k in &self.kept {
            let f = [&k.o.w, &k.o.pos, &k.o.ipa, &k.say, &k.o.def, &k.o.ex, &k.from].map(|s| flat(s)).join("\t");
            o.push_str(&format!("word\t{f}\t{}\t{}\t{}\n", k.made as u8, k.told as u8, k.o.roots));
        }
        self.ask.push(Ask::Save(o));
    }
    fn own(&self, w: &str) -> Option<usize> { self.kept.iter().position(|k| k.o.w.eq_ignore_ascii_case(w)) }
    fn say(&mut self, t: String) { self.msg = t; self.teach = None }

    fn go(&mut self, seed: u32, tell: bool) {
        let (a, b) = (flat(&self.f[0].t), flat(&self.f[1].t));
        if a.is_empty() || b.is_empty() { self.say("It needs two words. That’s the whole trick.".into()); self.focus = Some(Act::Field(if a.is_empty() { 0 } else { 1 })); return }
        self.nodes.clear();
        self.example = false;
        self.now = None;
        self.ask.push(Ask::Rest);
        if tell { self.goal = 0.0 }
        match pair(&self.db.with(&self.records), &a, &b, seed) {
            Answer::Unknown { word, second } => {
                self.msg = if self.own(&word).is_some() { format!("I can’t tell where “{word}” belongs. Give it a meaning made of ordinary words.") } else { format!("“{word}” isn’t in here, and nothing close is either. Try a plainer word, or teach it this one.") };
                self.teach = Some(word);
                self.focus = Some(Act::Field(second as usize));
            }
            Answer::Map(m) => {
                let fixed: Vec<String> = [(&a, &m.a), (&b, &m.b)].iter().filter(|(x, y)| !x.eq_ignore_ascii_case(y)).map(|(x, y)| format!("“{x}” as {y}")).collect();
                let say = if fixed.is_empty() { HINT.into() } else { format!("Read {}. {HINT}", fixed.join(" and ")) };
                self.say(say);
                self.f[0].set(&m.a);
                self.f[1].set(&m.b);
                self.past.retain(|p| p.0 != m.a || p.1 != m.b);
                self.past.insert(0, (m.a.clone(), m.b.clone(), seed));
                self.past.truncate(12);
                let mut wait = 0.0;
                for (col, name) in [(Branch::NearFirst, ""), (Branch::NearSecond, ""), (Branch::Both, "Both at once"), (Branch::Coined, "Made up")] {
                    if !name.is_empty() { self.node(None, name, col, true, &mut wait) }
                    for f in &m.words {
                        let (hub, c) = match f.branch { Branch::First => (true, Branch::NearFirst), Branch::Second => (true, Branch::NearSecond), c => (false, c) };
                        if c == col { let n = f.w.clone(); self.node(Some(f.clone()), &n, col, hub, &mut wait) }
                    }
                }
                self.now = Some((m.a, m.b));
                self.squeeze = if self.calm { 0.0 } else { 0.12 };
                self.save();
            }
        }
        self.moving = true;
    }
    fn node(&mut self, f: Option<Found>, name: &str, col: Branch, hub: bool, wait: &mut f32) {
        let made = f.as_ref().is_some_and(|f| f.branch == Branch::Coined || self.own(&f.w).is_some_and(|i| self.kept[i].made));
        let z = Spring::default();
        self.nodes.push(Node { f, name: name.into(), col, hub, made, open: false, wait: *wait, x: z, y: z, w: z, h: z, s: z, born: false });
        *wait += if self.calm { 0.0 } else { 0.024 };
    }

    // ---- where everything wants to be ----
    fn circle(&self, cw: f32) -> f32 { (cw / 3.56).min(150.0) }
    fn layout(&mut self, cw: f32) {
        let r = self.circle(cw);
        self.sep.to = r * if self.squeeze > 0.0 { 1.12 } else { 1.56 };
        if self.sep.v == 0.0 { self.sep = Spring::at(self.sep.to) }
        let (gap, wide) = (12.0, cw >= 820.0);
        let top = 2.0 * r + if wide { 44.0 } else { 40.0 };
        let mut n = core::mem::take(&mut self.nodes);
        let of = |n: &[Node], c: Branch| -> Vec<usize> { (0..n.len()).filter(|&i| n[i].col == c && !n[i].hub).collect() };
        let hub = |n: &[Node], c: Branch| (0..n.len()).find(|&i| n[i].col == c && n[i].hub);
        let size = |app: &App, n: &mut Node, max: f32| {
            if n.open { n.w.to = max; n.h.to = app.card(&mut dry(), n, 0.0, 0.0, max) }
            else { let (fs, wt) = app.head(n); n.w.to = (width(&n.name, fs, wt) + 36.0).min(max); n.h.to = if n.hub && !n.label() { 48.0 } else { 46.0 } }
        };
        let end = if wide {
            let c = cw * 0.36;
            let s = (cw - c) / 2.0 - 28.0;
            let stack = |app: &App, n: &mut [Node], c: Branch, x0: f32| {
                let mut y = top + 10.0;
                for (i, k) in hub(n, c).into_iter().chain(of(n, c)).enumerate() {
                    size(app, &mut n[k], s);
                    let slack = (s - n[k].w.to) / 2.0;
                    n[k].x.to = x0 + slack + if n[k].open || n[k].hub { 0.0 } else { slack.min(46.0) * if i % 2 == 1 { -1.0 } else { 1.0 } };
                    n[k].y.to = y;
                    y += n[k].h.to + gap;
                }
                y
            };
            let (a, b) = (stack(self, &mut n, Branch::NearFirst, 0.0), stack(self, &mut n, Branch::NearSecond, cw - s));
            let y = self.trunk(&mut n, Branch::Both, (cw - c) / 2.0, c, top, &size);
            a.max(b).max(self.trunk(&mut n, Branch::Coined, (cw - c) / 2.0, c, y, &size))
        } else {
            let l: Vec<usize> = hub(&n, Branch::NearFirst).into_iter().chain(of(&n, Branch::NearFirst)).collect();
            let rr: Vec<usize> = hub(&n, Branch::NearSecond).into_iter().chain(of(&n, Branch::NearSecond)).collect();
            let y = self.lanes(&mut n, &l, &rr, 0.0, cw, (top, top), false, &size) + 14.0;
            let y = self.trunk(&mut n, Branch::Both, 0.0, cw, y, &size);
            self.trunk(&mut n, Branch::Coined, 0.0, cw, y, &size)
        };
        self.tall = end;
        for i in 0..n.len() {
            if n[i].born { continue }
            let from = if n[i].hub { None } else { hub(&n, n[i].col).map(|h| (n[h].x.v + n[h].w.v / 2.0, n[h].y.v)) }.unwrap_or((cw / 2.0, r * 1.6));
            let k = &mut n[i];
            k.born = true;
            k.x.v = from.0 - k.w.to / 2.0;
            k.y.v = from.1;
            k.w.v = k.w.to;
            k.h.v = k.h.to;
            k.s = Spring { v: 0.0, d: 0.0, to: 1.0 };
        }
        self.nodes = n;
    }
    #[allow(clippy::too_many_arguments)]
    fn lanes(&self, n: &mut [Node], l: &[usize], r: &[usize], x0: f32, w: f32, (mut yl, mut yr): (f32, f32), spread: bool, size: &impl Fn(&App, &mut Node, f32)) -> f32 {
        let half = (w - 12.0) / 2.0;
        for i in 0..l.len().max(r.len()) {
            for (side, k) in [l.get(i), r.get(i)].into_iter().enumerate() {
                let Some(&k) = k else { continue };
                let n = &mut n[k];
                size(self, n, if n.open { w } else { half });
                if n.open { n.x.to = x0; n.y.to = yl.max(yr); yl = n.y.to + n.h.to + 12.0; yr = yl; continue }
                let slack = (half - n.w.to) / 2.0;
                let out = if spread { slack * if i % 2 == 1 { -0.35 } else { 0.55 } * if side == 1 { 1.0 } else { -1.0 } } else if n.hub { 0.0 } else { slack * 0.5 * if (i + side) % 2 == 1 { 1.0 } else { -1.0 } };
                n.x.to = x0 + slack + out + if side == 1 { half + 12.0 } else { 0.0 };
                let y = if side == 1 { &mut yr } else { &mut yl };
                n.y.to = *y;
                *y += n.h.to + 12.0;
            }
        }
        yl.max(yr)
    }
    fn trunk(&self, n: &mut [Node], c: Branch, x0: f32, w: f32, mut y: f32, size: &impl Fn(&App, &mut Node, f32)) -> f32 {
        let Some(h) = (0..n.len()).find(|&i| n[i].col == c && n[i].hub) else { return y };
        size(self, &mut n[h], w);
        n[h].x.to = x0 + (w - n[h].w.to) / 2.0;
        n[h].y.to = y;
        y += n[h].h.to + 16.0;
        let k: Vec<usize> = (0..n.len()).filter(|&i| n[i].col == c && !n[i].hub).collect();
        let (l, r): (Vec<_>, Vec<_>) = k.iter().enumerate().partition(|(i, _)| i % 2 == 0);
        let (l, r): (Vec<usize>, Vec<usize>) = (l.into_iter().map(|p| *p.1).collect(), r.into_iter().map(|p| *p.1).collect());
        self.lanes(n, &l, &r, x0, w, (y, y + 20.0), true, size) + 14.0
    }
    /// Moves everything along. Says whether there's more to come.
    pub fn tick(&mut self, dt: f32) -> bool {
        let dt = dt.min(0.05);
        let mut more = false;
        if self.squeeze > 0.0 { self.squeeze -= dt; more = true }
        let (cw, _) = self.column();
        if !self.book { self.layout(cw) }
        let n = (dt / 0.012) as i32 + 1;
        let step = dt / n as f32;
        for _ in 0..n {
            more |= self.sep.step(step, 0.05);
            for k in self.nodes.iter_mut() {
                if self.calm { for s in [&mut k.x, &mut k.y, &mut k.w, &mut k.h, &mut k.s] { *s = Spring::at(s.to) } continue }
                if k.wait > 0.0 { k.wait -= step; more = true; continue }
                for (s, f) in [(&mut k.x, 0.1), (&mut k.y, 0.1), (&mut k.w, 0.1), (&mut k.h, 0.1), (&mut k.s, 0.004)] { more |= s.step(step, f) }
            }
        }
        self.goal = self.goal.clamp(0.0, (self.total() - self.h).max(0.0));
        let d = self.goal - self.scroll;
        if d.abs() < 0.5 || self.calm { self.scroll = self.goal } else { self.scroll += d * (dt * 14.0).min(1.0); more = true }
        self.moving = more;
        more
    }
    fn total(&self) -> f32 { if self.book { self.tall } else { self.top + self.tall + if self.credits { 330.0 } else { 120.0 } } }
    fn column(&self) -> (f32, f32) { let cw = (self.w - 44.0).min(1080.0).max(280.0); (cw, (self.w - cw) / 2.0) }

    // ---- drawing ----
    fn ink(&self) -> u32 { if self.dark { 0xf6ecff } else { DK } }
    fn bg(&self) -> u32 { if self.dark { 0x23102f } else { 0xe6d9fb } }
    fn panel(&self) -> u32 { if self.dark { 0x3b2149 } else { WHITE } }
    fn head(&self, n: &Node) -> (f32, Weight) { if n.label() { (16.0, Medium) } else if n.hub { (20.0, Bold) } else if n.open { (17.0, Bold) } else { (17.0, Medium) } }
    fn paint_of(&self, n: &Node) -> (u32, u32) {
        if n.label() { return (self.ink(), self.bg()) }
        match n.col { Branch::NearFirst => (YELLOW, DK), Branch::NearSecond => (PINK, DK), Branch::Both => (ORANGE, DK), _ => (self.panel(), self.ink()) }
    }
    fn hit(&mut self, c: &mut Canvas, r: Rect, a: Act, rad: f32, ring: u32) {
        if c.dry { return }
        self.hits.push((r, a));
        if self.ringed && self.focus == Some(a) { c.ring(Rect { x: r.x - 4.0, y: r.y - 4.0, w: r.w + 8.0, h: r.h + 8.0 }, rad + 4.0, 3.0, ring, false) }
    }
    /// A pill you can press. Returns its width.
    #[allow(clippy::too_many_arguments)]
    fn pill(&mut self, c: &mut Canvas, x: f32, y: f32, t: &str, a: Act, fill: Option<u32>, ink: u32) -> f32 {
        let w = width(t, 15.0, Medium) + 32.0;
        let r = Rect { x, y, w, h: 40.0 };
        match fill { Some(f) => c.round(r, 20.0, f), None => c.ring(r, 20.0, 2.0, ink, false) }
        c.text(x + 16.0, y + 25.5, 15.0, Medium, false, ink, t);
        let ring = self.ink();
        self.hit(c, r, a, 20.0, ring);
        w
    }
    /// A row of pills that wraps. Returns its height.
    fn pills(&mut self, c: &mut Canvas, x: f32, y: f32, w: f32, list: &[(&str, Act, Option<u32>, u32)]) -> f32 {
        let (mut at, mut row) = (x, y);
        for (t, a, f, i) in list {
            let pw = width(t, 15.0, Medium) + 32.0;
            if at > x && at + pw > x + w { at = x; row += 48.0 }
            self.pill(c, at, row, t, *a, *f, *i);
            at += pw + 8.0;
        }
        row + 40.0 - y
    }
    /// Flowing text, the first part slanted. Returns its height.
    #[allow(clippy::too_many_arguments)]
    fn para(&self, c: &mut Canvas, x: f32, y: f32, w: f32, lead: &str, t: &str, size: f32, ink: u32) -> f32 {
        let lh = size * 1.55;
        let gap = width(" ", size, Book);
        let (mut at, mut row) = (0.0, y);
        for (lean, part) in [(true, lead), (false, t)] {
            for word in part.split(' ').filter(|s| !s.is_empty()) {
                let ww = width(word, size, Book);
                if at > 0.0 && at + ww > w { at = 0.0; row += lh }
                if ww > w { // a word too long for the line
                    for (a, b) in wrap(word, size, Book, w) { c.text(x, row + lh * 0.7, size, Book, lean, ink, &word[a..b]); at = width(&word[a..b], size, Book); if b < word.len() { row += lh } }
                    at += gap;
                    continue;
                }
                c.text(x + at, row + lh * 0.7, size, Book, lean, ink, word);
                at += ww + gap;
            }
        }
        row + lh - y
    }
    fn ear(&mut self, c: &mut Canvas, x: f32, y: f32, a: Act, fill: u32, ink: u32) {
        let r = Rect { x, y, w: 40.0, h: 40.0 };
        c.round(r, 20.0, fill);
        let p = |a: f32, b: f32| (x + 10.0 + a * 0.84, y + 10.0 + b * 0.84);
        c.shape(&[p(2.0, 8.5), p(6.0, 8.5), p(11.5, 4.0), p(11.5, 20.0), p(6.0, 15.5), p(2.0, 15.5)], ink);
        c.line(&[p(15.0, 8.5), p(16.8, 10.0), p(17.4, 12.0), p(16.8, 14.0), p(15.0, 15.5)], 2.0, ink, 0.0);
        c.line(&[p(18.0, 5.5), p(20.8, 8.2), p(21.8, 12.0), p(20.8, 15.8), p(18.0, 18.5)], 2.0, ink, 0.0);
        let ring = self.ink();
        self.hit(c, r, a, 20.0, ring);
    }
    /// Everything inside an open word. Returns how tall it is.
    fn card(&self, c: &mut Canvas, n: &Node, x: f32, y: f32, w: f32) -> f32 { self.card_hits(c, n, x, y, w, &mut Vec::new()) }
    fn card_hits(&self, c: &mut Canvas, n: &Node, x: f32, y: f32, w: f32, acts: &mut Vec<(f32, f32, u8)>) -> f32 {
        let Some(f) = &n.f else { return 46.0 };
        let (_, ink) = self.paint_of(n);
        let mine = self.own(&f.w).map(|i| &self.kept[i]);
        let (ix, iw) = (x + 18.0, w - 36.0);
        let mut at = y + 46.0;
        let say = mine.filter(|m| !m.say.is_empty()).map_or(&f.say, |m| &m.say);
        if self.voice || !say.is_empty() {
            let mut tx = ix;
            if self.voice { acts.push((ix, at, 0)); tx += 50.0 }
            tx += c.text(tx, at + 26.0, 18.0, Bold, false, ink, say) + 10.0;
            if !f.ipa.is_empty() && f.ipa.trim() != "" && tx + width(&f.ipa, 15.0, Book) + 12.0 < x + w { c.text(tx, at + 26.0, 15.0, Book, false, ink, &format!("/{}/", f.ipa)); }
            at += 48.0;
        }
        let lead = format!("{}{}.", POS[f.pos as usize & 3], if n.made { format!(", made up{}", roots(mine.map_or(&f.roots, |m| &m.o.roots))) } else { String::new() });
        at += self.para(c, ix, at, iw, &lead, &full(&f.def), 16.0, ink) + 10.0;
        acts.push((ix, at, 1));
        at += self.pill_rows(&self.card_pills(f), iw);
        if self.example && !f.ex.is_empty() {
            at += 12.0;
            let tx = if self.voice { acts.push((ix, at, 2)); ix + 50.0 } else { ix };
            at += self.para(c, tx, at, x + w - 18.0 - tx, "", &format!("“{}”", f.ex), 17.0, ink).max(if self.voice { 42.0 } else { 0.0 });
            if !f.from.is_empty() { at += self.para(c, tx, at, x + w - 18.0 - tx, "", &f.from, 14.0, ink) }
        }
        at + 18.0 - y
    }
    fn card_pills(&self, f: &Found) -> Vec<(&'static str, Act)> {
        let mut v = Vec::new();
        if !f.ex.is_empty() { v.push((if self.example { "Hide example" } else { "Read example" }, Act::Example)) }
        v.push(("Pair this word", Act::PairThis));
        v.push((if self.own(&f.w).is_some() { "In my dictionary" } else { "Add to dictionary" }, Act::Keep));
        v
    }
    fn pill_rows(&self, v: &[(&str, Act)], w: f32) -> f32 {
        let (mut at, mut h) = (0.0, 40.0);
        for (t, _) in v { let pw = width(t, 15.0, Medium) + 32.0; if at > 0.0 && at + pw > w { at = 0.0; h += 48.0 } at += pw + 8.0 }
        h
    }
    /// A box to type in. Returns its height.
    #[allow(clippy::too_many_arguments)]
    fn input(&mut self, c: &mut Canvas, i: usize, r: Rect, size: f32, wt: Weight, many: bool, middle: bool, hint: &str) -> f32 {
        let f = self.f[i].clone();
        let on = self.focus == Some(Act::Field(i));
        let pad = if middle { 2.0 } else { 14.0 };
        let lh = size * 1.45;
        let lines = if many { wrap(&f.t, size, wt, r.w - pad * 2.0 - 2.0) } else { vec![(0, f.t.len())] };
        let h = if many { r.h.max(lines.len() as f32 * lh + 22.0) } else { r.h };
        let r = Rect { h, ..r };
        if !middle { c.round(r, 14.0, WHITE); if on { c.ring(Rect { x: r.x - 3.0, y: r.y - 3.0, w: r.w + 6.0, h: r.h + 6.0 }, 17.0, 3.0, DK, false) } }
        let old = self.view();
        c.clip(r.meet(&old));
        let (a, b) = f.picked();
        if f.t.is_empty() { let x = if middle && !on { r.x + (r.w - width(hint, size, Medium)) / 2.0 } else { r.x + pad }; if !(middle && on) { c.text(x, r.y + if many { 11.0 + lh * 0.72 } else { r.h / 2.0 + size * 0.35 }, size, Book, false, 0x8a7a90, hint); } }
        for (k, &(s, e)) in lines.iter().enumerate() {
            let t = &f.t[s..e];
            let full = width(t, size, wt);
            // keep the caret in sight when the text is longer than the box
            let caret = width(&f.t[s..f.at.clamp(s, e)], size, wt);
            let room = r.w - pad * 2.0;
            let x = r.x + pad + if full <= room { if middle { (room - full) / 2.0 } else { 0.0 } } else if many { 0.0 } else { -(caret - room * 0.7).clamp(0.0, full - room + 3.0) };
            let y = r.y + if many { 11.0 + k as f32 * lh + lh * 0.72 } else { r.h / 2.0 + size * 0.35 };
            let last = k + 1 == lines.len();
            if on && a < b && a < e.max(s + 1) && b > s {
                let (p, q) = (a.max(s), b.min(e));
                let (px, qx) = (width(&f.t[s..p], size, wt), width(&f.t[s..q], size, wt));
                c.round(Rect { x: x + px, y: y - size * 0.95, w: qx - px, h: size * 1.25 }, 3.0, if middle { WHITE } else { 0xffd9a8 });
            }
            c.text(x, y, size, wt, false, DK, t);
            if on && f.at >= s && (f.at < e || last && f.at == e || f.at == e && lines[k + 1..].first().is_none_or(|n| n.0 != e)) { c.round(Rect { x: x + caret, y: y - size * 0.95, w: 2.0, h: size * 1.25 }, 0.0, DK) }
        }
        c.clip(old);
        if !c.dry { self.hits.push((r, Act::Field(i))) }
        h
    }
    fn view(&self) -> Rect { Rect { x: 0.0, y: 0.0, w: self.w, h: self.h } }

    pub fn paint(&mut self, c: &mut Canvas) {
        c.dry = false;
        c.unclip();
        c.fill(self.bg());
        self.hits.clear();
        if self.book { self.paint_book(c) } else { self.paint_map(c) }
        c.unclip();
        // where you are on the page
        let all = self.total();
        if all > self.h + 1.0 {
            let len = (self.h * self.h / all).max(36.0);
            let y = self.scroll / (all - self.h) * (self.h - len);
            let r = Rect { x: self.w - 10.0, y: y + 3.0, w: 7.0, h: len - 6.0 };
            c.round(r, 3.5, if self.dark { 0x6d4f80 } else { 0xb79fd6 });
            self.hits.push((Rect { x: self.w - 14.0, y: 0.0, w: 14.0, h: self.h }, Act::Bar));
        }
    }
    fn paint_map(&mut self, c: &mut Canvas) {
        let (cw, x0) = self.column();
        let (ink, bg, panel) = (self.ink(), self.bg(), self.panel());
        let mut y = 20.0 - self.scroll;
        c.text(x0, y + 32.0, 34.0, Bold, false, ink, "Combine thesaurus");
        y += 48.0;
        let msg = self.msg.clone();
        y += self.para(c, x0, y, cw.min(640.0), "", &msg, 16.0, ink) + 10.0;
        if self.teach.is_some() { self.pill(c, x0, y, "Add it to my dictionary", Act::Teach, Some(ink), bg); y += 50.0 }
        // the row along the top
        let theme = if self.dark { "Light" } else { "Dark" };
        let tw = width(theme, 15.0, Medium) + 32.0;
        let mut x = x0;
        x += self.pill(c, x, y, "Surprise me", Act::Lucky, Some(ink), bg) + 8.0;
        let n = self.kept.len();
        x += self.pill(c, x, y, &if n > 0 { format!("My dictionary ({n})") } else { "My dictionary".to_string() }, Act::Book, Some(panel), ink) + 8.0;
        for i in 0..self.past.len() {
            let t = format!("{} + {}", self.past[i].0, self.past[i].1);
            if x + width(&t, 15.0, Medium) + 40.0 > x0 + cw - tw { break }
            x += self.pill(c, x, y, &t, Act::Past(i), Some(panel), ink) + 8.0;
        }
        self.pill(c, x0 + cw - tw, y, theme, Act::Theme, None, ink);
        y += 60.0;
        self.top = y + self.scroll;

        // the two circles and the bit they share
        let (r, sep) = (self.circle(cw), self.sep.v);
        let mid = x0 + cw / 2.0;
        let (xa, xb, cy) = (mid - sep / 2.0, mid + sep / 2.0, y + r);
        let hy = sqrt(r * r - sep * sep / 4.0);
        // lines go underneath
        let n = core::mem::take(&mut self.nodes);
        for k in &n {
            if k.wait > 0.0 && !self.calm { continue }
            let h = if k.hub { None } else { n.iter().find(|h| h.hub && h.col == k.col) };
            let (px, py) = match (h, k.col) {
                (Some(h), _) => (x0 + h.x.v + h.w.v / 2.0, y + h.y.v + h.h.v / 2.0),
                (None, Branch::NearFirst) => (xa, y + r * 1.7),
                (None, Branch::NearSecond) => (xb, y + r * 1.7),
                (None, Branch::Coined) => (mid, n.iter().find(|h| h.hub && h.col == Branch::Both).map_or(y + r * 1.7, |h| y + h.y.v + h.h.v / 2.0)),
                _ => (mid, y + r * 1.7),
            };
            let (kx, ky) = (x0 + k.x.v, y + k.y.v);
            let my = ky + k.h.v.min(46.0) / 2.0;
            let mut p = vec![(px, py)];
            let bend = |p: &mut Vec<(f32, f32)>, a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32)| for i in 1..=10 {
                let t = i as f32 / 10.0;
                let u = 1.0 - t;
                let q = |f: fn((f32, f32)) -> f32| u * u * u * f(a) + 3.0 * u * u * t * f(b) + 3.0 * u * t * t * f(c) + t * t * t * f(d);
                p.push((q(|v| v.0), q(|v| v.1)));
            };
            if px > kx + 8.0 && px < kx + k.w.v - 8.0 {
                let (cx, m) = (kx + k.w.v / 2.0, (py + ky) / 2.0);
                bend(&mut p, (px, py), (px, m), (cx, m), (cx, ky + 10.0));
            } else {
                let t = py.max(my - 34.0);
                p.push((px, t));
                bend(&mut p, (px, t), (px, t + (my - t) * 0.67), (px, my), (if px < kx { kx + 12.0 } else { kx + k.w.v - 12.0 }, my));
            }
            let col = match k.col { Branch::NearFirst => YELLOW, Branch::NearSecond => PINK, Branch::Both => ORANGE, _ => ink };
            c.line(&p, 5.0, col, if k.col == Branch::Coined && !k.hub { 11.0 } else { 0.0 });
        }
        c.dot(xa, cy, r, YELLOW);
        c.dot(xb, cy, r, PINK);
        let mut lens = Vec::with_capacity(66);
        for i in 0..=32 { let dy = -hy + hy * i as f32 / 16.0; lens.push((xa + sqrt(r * r - dy * dy), cy + dy)) }
        for i in (0..=32).rev() { let dy = -hy + hy * i as f32 / 16.0; lens.push((xb - sqrt(r * r - dy * dy), cy + dy)) }
        c.shape(&lens, ORANGE);
        let iw = (sep - if cw < 500.0 { 26.0 } else { 54.0 }).max(60.0);
        let off = r - sep / 2.0;
        for i in 0..2 {
            let x = if i == 0 { mid - off - iw - 3.0 } else { mid + off + 3.0 };
            let t = &self.f[i].t;
            let mut fs: f32 = if r > 120.0 { 34.0 } else { 26.0 };
            if !t.is_empty() { fs = fs.min(fs * (iw - 6.0) / width(t, fs, Bold)).max(15.0) }
            c.round(Rect { x, y: cy + 20.0, w: iw, h: 3.0 }, 1.5, DK);
            if self.focus == Some(Act::Field(i)) { c.round(Rect { x, y: cy + 18.0, w: iw, h: 6.0 }, 3.0, DK) }
            self.input(c, i, Rect { x, y: cy - 36.0, w: iw, h: 56.0 }, fs, Bold, false, true, "word");
        }
        let by = (cy + hy).min(y + 2.0 * r - 24.0);
        c.dot(mid, by, 34.0, DK);
        if self.dark { c.ring(Rect { x: mid - 34.0, y: by - 34.0, w: 68.0, h: 68.0 }, 34.0, 1.5, 0x5a3a6b, false) }
        let same = self.now.as_ref().is_some_and(|(a, b)| *a == self.f[0].t && *b == self.f[1].t);
        let t = if same { "Again" } else { "Pair" };
        c.text(mid - width(t, 16.0, Bold) / 2.0, by + 5.5, 16.0, Bold, false, WHITE, t);
        self.hit(c, Rect { x: mid - 34.0, y: by - 34.0, w: 68.0, h: 68.0 }, Act::Go, 34.0, ink);

        for pass in [false, true] { for (i, k) in n.iter().enumerate() {
            if k.open != pass || k.wait > 0.0 && !self.calm { continue }
            let s = k.s.v.clamp(0.0, 1.2);
            let (w, h) = (k.w.v * s, k.h.v * s);
            let r = Rect { x: x0 + k.x.v + (k.w.v - w) / 2.0, y: y + k.y.v, w, h };
            let home = Rect { x: x0 + k.x.to, y: y + k.y.to, w: k.w.to, h: k.h.to };
            if r.y > self.h || r.y + r.h < 0.0 { if !k.label() { self.hits.push((home, Act::Node(i))) } continue }
            let (fill, fg) = self.paint_of(k);
            c.round(r, 24.0, fill);
            if k.dashed() { c.ring(r, 24.0, 2.0, fg, true) }
            if s < 0.6 { continue }
            let (fs, wt) = self.head(k);
            c.clip(r.meet(&self.view()));
            // the name fits its pill
            let room = r.w - 24.0;
            let fs = (fs * s).min(fs * room.max(20.0) / width(&k.name, fs, wt).max(1.0));
            let line = if k.hub && !k.label() { 24.0 } else { 23.0 } * s;
            c.text(r.x + 18.0 * s, r.y + line + fs * 0.35, fs, wt, false, fg, &k.name);
            let mut acts = Vec::new();
            if k.open { self.card_hits(c, k, r.x, r.y, k.w.to.min(r.w + 4.0).max(200.0), &mut acts); }
            if !k.label() { self.hit(c, Rect { h: r.h.min(46.0), ..r }, Act::Node(i), 23.0, ink) }
            if let (true, Some(f)) = (k.open, &k.f) {
                let (solid, on) = if fill == panel { (ink, bg) } else { (DK, WHITE) };
                let list: Vec<(&str, Act, Option<u32>, u32)> = self.card_pills(f).into_iter().map(|(t, a)| if a == Act::Example { (t, a, Some(solid), on) } else { (t, a, None, fg) }).collect();
                for (x, y, what) in acts { match what {
                    0 => self.ear(c, x, y, Act::Hear, solid, on),
                    2 => self.ear(c, x, y, Act::HearLine, solid, on),
                    _ => { self.pills(c, x, y, k.w.to - 36.0, &list); }
                } }
            }
            c.unclip();
        } }
        self.nodes = n;

        let mut y = self.top + self.tall + 20.0 - self.scroll;
        y += self.para(c, x0, y, cw.min(680.0), "", "Words with a dashed edge are made up. Add one to your dictionary and it can turn up in later maps like any other word. Press Again on the same pair for different words.", 14.0, ink) + 8.0;
        let t = if self.credits { "Hide where the words come from" } else { "Where the words come from" };
        let w = c.text(x0, y + 20.0, 14.0, Bold, false, ink, t);
        self.hit(c, Rect { x: x0, y, w, h: 30.0 }, Act::Credits, 6.0, ink);
        if self.credits { self.para(c, x0, y + 34.0, cw.min(680.0), "", CREDITS, 14.0, ink); }
    }
    fn paint_book(&mut self, c: &mut Canvas) {
        let cw = (self.w - 44.0).min(680.0);
        let x0 = (self.w - cw) / 2.0;
        let (ink, bg, panel) = (self.ink(), self.bg(), self.panel());
        let mut y = 20.0 - self.scroll;
        c.text(x0, y + 30.0, 28.0, Bold, false, ink, "My dictionary");
        let sw = width("Close", 15.0, Medium) + 32.0;
        let nw = width("Add a word", 15.0, Medium) + 32.0;
        if cw < 420.0 { y += 46.0 }
        self.pill(c, x0 + cw - sw - nw - 8.0, y, "Add a word", Act::New, Some(ink), bg);
        self.pill(c, x0 + cw - sw, y, "Close", Act::Shut, Some(panel), ink);
        y += 58.0;
        if self.form {
            // measured first, so the box behind it is the right height
            let mut h = 0.0;
            for real in [false, true] {
                c.dry = !real;
                c.round(Rect { x: x0, y, w: cw, h }, 20.0, ORANGE);
                let (ix, iw) = (x0 + 18.0, cw - 36.0);
                let mut at = y + 16.0;
                for (i, label, hint, many) in [(2, "Word", "", false), (3, "What it means", "", true), (9, "Kind of word", "", false), (4, "How to say it, if you like", "GHOST-li-rik", false), (5, "Used in a sentence, if you like", "", true)] {
                    c.text(ix, at + 17.0, 16.0, Medium, false, DK, label);
                    at += 28.0;
                    if i == 9 {
                        let kind = self.kind;
                        let list: Vec<(&str, Act, Option<u32>, u32)> = POS.iter().enumerate().map(|(k, t)| (*t, Act::Kind(k), if k == kind { Some(DK) } else { None }, if k == kind { WHITE } else { DK })).collect();
                        at += self.pills(c, ix, at, iw, &list) + 14.0;
                    } else { at += self.input(c, i, Rect { x: ix, y: at, w: iw, h: if many { 70.0 } else { 46.0 } }, 16.0, Book, many, false, hint) + 14.0 }
                }
                at += self.pills(c, ix, at, iw, &[("Save word", Act::Save, Some(DK), WHITE), ("Cancel", Act::Cancel, None, DK)]);
                h = at + 18.0 - y;
            }
            y += h + 16.0;
        }
        if !self.note.is_empty() {
            let t = self.note.clone();
            y += self.para(c, x0, y, cw, "", &t, 16.0, ink) + 10.0;
            if self.gone.is_some() { self.pill(c, x0, y, "Put it back", Act::Undo, Some(panel), ink); y += 50.0 }
        }
        for i in 0..self.kept.len() {
            let k = self.kept[i].clone();
            let (ix, iw) = (x0 + 18.0, cw - 36.0);
            let lead = format!("{}{}.", k.o.pos, if k.made { format!(", made up{}", roots(&k.o.roots)) } else { String::new() });
            let ex = if k.o.ex.is_empty() { String::new() } else { format!("“{}”{}{}", k.o.ex, if k.from.is_empty() { "" } else { " " }, k.from) };
            let mut h = 0.0;
            for real in [false, true] {
                c.dry = !real || y > self.h || y + h < 0.0;
                c.round(Rect { x: x0, y, w: cw, h }, 20.0, panel);
                let mut at = y + 14.0;
                c.text(ix, at + 21.0, 20.0, Bold, false, ink, &k.o.w);
                at += 32.0;
                if !k.say.is_empty() { at += self.para(c, ix, at, iw, "", &k.say, 15.0, ink) + 2.0 }
                at += self.para(c, ix, at, iw, &lead, &full(&k.o.def), 16.0, ink) + 4.0;
                if !ex.is_empty() { at += self.para(c, ix, at, iw, "", &ex, 16.0, ink) + 4.0 }
                at += 8.0;
                if real { let d = c.dry; c.dry = false; self.pills(c, ix, at, iw, &[("Pair", Act::PairKept(i), Some(bg), ink), ("Edit", Act::Edit(i), Some(bg), ink), ("Remove", Act::Drop(i), Some(bg), ink)]); c.dry = d }
                h = at + 40.0 + 16.0 - y;
            }
            c.dry = false;
            y += h + 12.0;
        }
        if !self.kept.is_empty() { self.pill(c, x0, y, "Copy the whole list", Act::CopyAll, Some(panel), ink); y += 48.0 }
        self.tall = y + self.scroll + 40.0;
    }

    // ---- what you do to it ----
    pub fn mouse(&mut self, x: f32, y: f32) -> bool { self.at(x, y).is_some() }
    /// Over something you can type in?
    pub fn typing(&self, x: f32, y: f32) -> bool { matches!(self.at(x, y), Some(Act::Field(_))) }
    fn at(&self, x: f32, y: f32) -> Option<Act> { self.hits.iter().rev().find(|(r, _)| r.has(x, y)).map(|h| h.1) }
    pub fn press(&mut self, x: f32, y: f32) {
        self.ringed = false;
        match self.at(x, y) {
            Some(Act::Bar) => { self.drag = Some(y); self.pull(y) }
            Some(Act::Field(i)) => {
                let again = self.focus == Some(Act::Field(i));
                self.focus = Some(Act::Field(i));
                let f = &mut self.f[i];
                if i < 2 && !again { f.from = 0; f.at = f.t.len() } else { f.at = f.t.len(); f.from = f.at }
            }
            Some(a) => { self.focus = None; self.act(a) }
            None => self.focus = None,
        }
    }
    fn pull(&mut self, y: f32) { let all = self.total(); let len = (self.h * self.h / all).max(36.0); self.goal = (y - len / 2.0) / (self.h - len).max(1.0) * (all - self.h); self.scroll = self.goal.clamp(0.0, (all - self.h).max(0.0)) }
    pub fn drag(&mut self, y: f32) -> bool { if self.drag.is_some() { self.pull(y) } self.drag.is_some() }
    pub fn release(&mut self) { self.drag = None }
    pub fn wheel(&mut self, by: f32) { self.goal += by }
    pub fn paste(&mut self, t: &str) { if let Some(Act::Field(i)) = self.focus { let t = flat(t); self.f[i].put(&t, if i < 3 { 40 } else { 400 }) } }

    pub fn key(&mut self, k: Key, shift: bool) {
        let field = if let Some(Act::Field(i)) = self.focus { Some(i) } else { None };
        match (k, field) {
            (Key::Tab, _) => self.hop(1),
            (Key::BackTab, _) => self.hop(-1),
            (Key::Esc, _) => {
                if self.book { if self.form { self.form = false } else { self.act(Act::Shut) } }
                else if let Some(n) = self.nodes.iter_mut().find(|n| n.open) { n.open = false } else { self.focus = None }
            }
            (Key::Enter, Some(0)) if self.f[1].t.trim().is_empty() => { self.focus = Some(Act::Field(1)) }
            (Key::Enter, Some(0 | 1)) => { self.focus = None; self.act(Act::Go) }
            (Key::Enter, Some(_)) => self.act(Act::Save),
            (Key::Enter | Key::Char(' '), None) => match self.focus { Some(a) if self.ringed => self.act(a), _ => self.wheel(self.h * 0.8) },
            (Key::PageDown, _) => self.wheel(self.h * 0.85),
            (Key::PageUp, _) => self.wheel(-self.h * 0.85),
            (Key::Down, _) => self.wheel(60.0),
            (Key::Up, _) => self.wheel(-60.0),
            (Key::Home, None) => self.goal = 0.0,
            (Key::End, None) => self.goal = 1e9,
            (k, Some(i)) => {
                let max = if i < 3 { 40 } else { 400 };
                let f = &mut self.f[i];
                let (a, b) = f.picked();
                match k {
                    Key::Char(c) if c >= ' ' && c != '\u{7f}' => { let mut s = [0; 4]; f.put(c.encode_utf8(&mut s), max) }
                    Key::Back | Key::Del => { if a == b { f.from = f.step(matches!(k, Key::Back)) } f.put("", max) }
                    Key::Left | Key::Right => { let l = matches!(k, Key::Left); f.at = if a != b && !shift { if l { a } else { b } } else { f.step(l) }; if !shift { f.from = f.at } }
                    Key::Home => { f.at = 0; if !shift { f.from = 0 } }
                    Key::End => { f.at = f.t.len(); if !shift { f.from = f.at } }
                    Key::All => { f.from = 0; f.at = f.t.len() }
                    Key::Copy | Key::Cut if a != b => { let t = f.t[a..b].to_string(); if matches!(k, Key::Cut) { f.put("", max) } self.ask.push(Ask::Copy(t)) }
                    _ => {}
                }
            }
            // start typing without clicking anything first
            (Key::Char(c), None) if !self.book && c.is_alphabetic() => { self.f[0].set(""); self.focus = Some(Act::Field(0)); self.goal = 0.0; self.key(Key::Char(c), shift) }
            _ => {}
        }
    }
    /// Tab: on to the next thing you can use.
    fn hop(&mut self, by: isize) {
        let list: Vec<(Rect, Act)> = self.hits.iter().filter(|h| h.1 != Act::Bar).cloned().collect();
        if list.is_empty() { return }
        let n = list.len() as isize;
        let i = match list.iter().position(|h| Some(h.1) == self.focus) { Some(i) => (i as isize + by).rem_euclid(n), None => if by > 0 { 0 } else { n - 1 } } as usize;
        let (r, a) = list[i];
        self.focus = Some(a);
        self.ringed = true;
        if let Act::Field(i) = a { self.f[i].from = 0; self.f[i].at = self.f[i].t.len() }
        if r.y < 20.0 { self.goal = self.scroll + r.y - 60.0 } else if r.y + r.h > self.h - 20.0 { self.goal = self.scroll + r.y + r.h - self.h + 60.0 }
    }
    fn open_book(&mut self, w: Option<&str>) {
        self.book = true;
        self.form = false;
        self.note = if self.kept.is_empty() { "Nothing in here yet. Open any word in a map and press Add to dictionary, or add one of your own.".into() } else { String::new() };
        self.gone = None;
        self.focus = None;
        self.scroll = 0.0;
        self.goal = 0.0;
        if let Some(i) = w.and_then(|w| self.own(w)) { let k = self.kept.remove(i); self.kept.insert(0, k) } // show it first
    }
    fn fill_form(&mut self, k: &Kept, editing: Option<usize>) {
        self.editing = editing;
        self.form = true;
        self.note.clear();
        for (i, t) in [(2, &k.o.w), (3, &k.o.def), (4, &k.say), (5, &k.o.ex)] { self.f[i].set(t) }
        self.kind = POS.iter().position(|p| *p == k.o.pos).unwrap_or(0);
        self.focus = Some(Act::Field(if k.o.w.is_empty() { 2 } else { 3 }));
        self.goal = 0.0;
    }
    fn use_word(&mut self, w: &str) {
        self.book = false;
        self.f[0].set(w);
        self.f[1].set("");
        self.focus = Some(Act::Field(1));
        self.goal = 0.0;
        self.scroll = 0.0;
        self.say(format!("Now give “{w}” something to fight with."));
    }
    fn opened(&self) -> Option<&Found> { self.nodes.iter().find(|n| n.open).and_then(|n| n.f.as_ref()) }
    fn act(&mut self, a: Act) {
        self.moving = true;
        match a {
            Act::Go => {
                let same = self.now.as_ref().is_some_and(|(a, b)| *a == self.f[0].t && *b == self.f[1].t);
                let seed = if same { self.rng.next() | 1 } else { 0 };
                self.go(seed, true);
            }
            Act::Lucky => {
                let i = self.rng.below(LUCK.len());
                let j = (i + 1 + self.rng.below(LUCK.len() - 1)) % LUCK.len();
                self.f[0].set(LUCK[i]);
                self.f[1].set(LUCK[j]);
                self.go(0, true);
            }
            Act::Past(i) => { let (a, b, s) = self.past[i].clone(); self.f[0].set(&a); self.f[1].set(&b); self.go(s, true) }
            Act::Theme => { self.dark = !self.dark; self.save() }
            Act::Credits => self.credits = !self.credits,
            Act::Node(i) => {
                let o = !self.nodes[i].open;
                for (k, n) in self.nodes.iter_mut().enumerate() { n.open = k == i && o }
                self.example = false;
                self.show(i);
            }
            Act::Example => { self.example = !self.example; if let Some(i) = self.nodes.iter().position(|n| n.open) { self.show(i) } }
            Act::Hear | Act::HearLine => { if let Some(f) = self.opened() { let t = if a == Act::Hear { f.w.clone() } else { f.ex.clone() }; self.ask.push(Ask::Speak(t)) } }
            Act::PairThis => { if let Some(f) = self.opened() { let w = f.w.clone(); self.use_word(&w) } }
            Act::Keep => {
                let Some(f) = self.opened().cloned() else { return };
                if self.own(&f.w).is_some() { self.open_book(Some(&f.w)); return }
                let made = f.branch == Branch::Coined;
                self.say(format!("“{}” is in your dictionary.", f.w));
                self.kept.push(Kept { o: Own { w: f.w, pos: POS[f.pos as usize & 3].into(), ipa: f.ipa, def: f.def, ex: f.ex, roots: f.roots }, say: f.say, from: f.from, made, told: made });
                self.learn();
                self.save();
            }
            Act::Teach => { let w = self.teach.clone().unwrap_or_default(); let i = self.own(&w); self.open_book(None); let k = i.map_or_else(|| Kept { o: Own { w, ..Default::default() }, ..Default::default() }, |i| self.kept[i].clone()); self.fill_form(&k, i) }
            Act::Book => self.open_book(None),
            Act::Shut => { self.book = false; self.scroll = 0.0; self.goal = 0.0; self.focus = None; self.learn() }
            Act::New => self.fill_form(&Kept::default(), None),
            Act::Cancel => self.form = false,
            Act::Kind(k) => self.kind = k,
            Act::Edit(i) => { let k = self.kept[i].clone(); self.fill_form(&k, Some(i)) }
            Act::Save => {
                let [w, def, say, ex] = [2, 3, 4, 5].map(|i| flat(&self.f[i].t));
                if w.is_empty() || def.is_empty() { self.note = "It needs a word and a meaning. The meaning is how it knows where the word belongs.".into(); self.focus = Some(Act::Field(if w.is_empty() { 2 } else { 3 })); return }
                let old = self.editing.take().map(|i| self.kept.remove(i));
                let same = |f: fn(&Kept) -> &String, v: &str| old.as_ref().is_some_and(|o| f(o) == v);
                let (sw, sd, sx) = (same(|o| &o.o.w, &w), same(|o| &o.o.def, &def), same(|o| &o.o.ex, &ex));
                let pick = |ok: bool, f: fn(&Kept) -> &String| if ok { old.as_ref().map(|o| f(o).clone()).unwrap_or_default() } else { String::new() };
                let k = Kept { say, made: old.as_ref().is_some_and(|o| o.made), told: !(sw && sd && sx) || old.as_ref().is_some_and(|o| o.told), from: pick(sx, |o| &o.from), o: Own { ipa: pick(sw, |o| &o.o.ipa), roots: pick(sd, |o| &o.o.roots), pos: POS[self.kind].into(), w: w.clone(), def, ex } };
                self.kept.retain(|x| !x.o.w.eq_ignore_ascii_case(&w));
                self.kept.push(k);
                self.learn();
                self.save();
                self.form = false;
                self.gone = None;
                self.focus = None;
                self.note = format!("Saved “{w}”.");
            }
            Act::Drop(i) => { let k = self.kept.remove(i); self.note = format!("Removed “{}”.", k.o.w); self.gone = Some(k); self.form = false; self.editing = None; self.learn(); self.save(); self.goal = 0.0 }
            Act::Undo => { if let Some(k) = self.gone.take() { self.kept.push(k); self.learn(); self.save(); self.note.clear() } }
            Act::PairKept(i) => { let w = self.kept[i].o.w.clone(); self.use_word(&w) }
            Act::CopyAll => {
                let t: Vec<String> = self.kept.iter().map(|k| format!("{}{}, {}. {}{}", k.o.w, if k.say.is_empty() { String::new() } else { format!(" ({})", k.say) }, k.o.pos, k.o.def, if k.o.ex.is_empty() { String::new() } else { format!("\r\n“{}”", k.o.ex) })).collect();
                self.ask.push(Ask::Copy(t.join("\r\n\r\n")));
                self.note = "Copied. Paste it anywhere.".into();
            }
            Act::Field(_) | Act::Bar => {}
        }
    }
    /// Scrolls so an opened card is all in view.
    fn show(&mut self, i: usize) {
        let (cw, _) = self.column();
        self.layout(cw);
        let n = &self.nodes[i];
        if !n.open { return }
        let (a, b) = (self.top + n.y.to - 16.0, self.top + n.y.to + n.h.to + 24.0);
        if b > self.goal + self.h { self.goal = (b - self.h).min(a) } else if a < self.goal { self.goal = a }
    }
}
fn dry() -> Canvas { let mut c = Canvas::new(); c.dry = true; c }
