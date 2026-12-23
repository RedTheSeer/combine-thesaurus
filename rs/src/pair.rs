//! The point of the whole thing: finds the words that live where two others meet.
use crate::{blend, db::{near, Db, Word}, sound, spell};
use alloc::{format, string::String, vec::Vec};

pub struct Rng(pub u32);
impl Rng {
    pub fn next(&mut self) -> u32 { let mut x = self.0; x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.0 = x; x }
    pub fn unit(&mut self) -> f32 { (self.next() >> 8) as f32 / 16777216.0 }
    pub fn below(&mut self, n: usize) -> usize { self.next() as usize % n }
}
pub const POS: [&str; 4] = ["noun", "verb", "adjective", "adverb"];

/// Where a word sits on the map: the two you typed, then the branches.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Branch { First, Second, Both, NearFirst, NearSecond, Coined }
#[derive(Clone)]
pub struct Found { pub branch: Branch, pub w: String, pub pos: u8, pub ipa: String, pub say: String, pub def: String, pub ex: String, pub from: String, pub roots: String }
pub struct Map { pub a: String, pub b: String, pub words: Vec<Found> }
pub enum Answer { Map(Map), Unknown { word: String, second: bool } }

/// Same family: grief and grieve, laugh and laughter.
fn family(a: &str, b: &str) -> bool {
    a.split([' ', '-']).any(|x| b.split([' ', '-']).any(|y| {
        let same = x.bytes().zip(y.bytes()).take_while(|(p, q)| p == q).count();
        let short = x.len().min(y.len());
        same >= 4 && same + 2 >= short || same == short && short >= 3 || short >= 4 && (x.contains(y) || y.contains(x))
    }))
}
/// The sense of a word that sits closest to both ideas, and how close it gets to each.
pub fn best_sense(w: &Word, a: &[u8], b: &[u8], late: f32, want_ex: bool) -> Option<(usize, f32, f32)> {
    let (wa, wb) = (near(w.vec, a), near(w.vec, b));
    let mut best: Option<(usize, f32, f32, f32)> = None;
    for (i, s) in w.senses().enumerate() {
        if want_ex && !w.mine && s.ex.is_empty() && w.lit.is_empty() { continue }
        let (sa, sb) = (0.55 * wa + 0.45 * near(s.vec, a), 0.55 * wb + 0.45 * near(s.vec, b));
        let v = sa + sb - late * i as f32 - if s.ex.is_empty() && w.lit.is_empty() { 0.03 } else { 0.0 };
        if best.is_none_or(|t| v > t.3) { best = Some((i, sa, sb, v)) }
    }
    best.map(|t| (t.0, t.1, t.2))
}
fn entry(branch: Branch, w: &Word, sense: usize, also: Option<usize>) -> Found {
    let s = w.sense(sense);
    let mut def = s.def.get();
    if let Some(n) = also { def.push_str(". Also: "); def.push_str(&w.sense(n).def.get()) }
    let (mut ex, from) = if s.ex.is_empty() { (w.lit.get(), w.book.get()) } else { (s.ex.get(), String::new()) };
    if let Some(c) = ex.chars().next() { ex.replace_range(..c.len_utf8(), &c.to_uppercase().collect::<String>()) }
    if !ex.is_empty() && !ex.ends_with(['.', '!', '?', '"', '”']) { ex.push('.') }
    Found { branch, w: w.w.into(), pos: s.pos, ipa: sound::tidy(w.ipa), say: sound::say(w.w, w.ipa), def, ex, from, roots: String::new() }
}
pub fn pair(db: &Db, a: &str, b: &str, seed: u32) -> Answer {
    // a word of yours with no usable meaning can't be placed anywhere
    let place = |t: &str| spell::resolve(db, t).filter(|&i| db.vec(i).iter().any(|b| *b != 0));
    let Some(ia) = place(a) else { return Answer::Unknown { word: a.into(), second: false } };
    let Some(ib) = place(b) else { return Answer::Unknown { word: b.into(), second: true } };
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9) | 1);
    for _ in 0..4 { rng.next(); }
    let (wa, wb) = (db.get(ia), db.get(ib));
    let fresh = if seed == 0 { 0.0 } else { 0.09 };
    // score every word for each branch, keeping only the front-runners
    let mut lists: [Vec<(f32, u32, u8)>; 3] = Default::default();
    let keep = |l: &mut Vec<(f32, u32, u8)>, n: usize| if l.len() > n { l.sort_unstable_by(|p, q| q.0.total_cmp(&p.0)); l.truncate(120) };
    for i in 0..db.len() {
        if i == ia || i == ib || !db.good(i) { continue }
        let v = db.vec(i);
        if near(v, wa.vec) + near(v, wb.vec) < 0.16 { continue }
        let w = db.get(i);
        if family(w.w, wa.w) || family(w.w, wb.w) { continue }
        let Some((s, sa, sb)) = best_sense(&w, wa.vec, wb.vec, 0.02, true) else { continue };
        let plain = (w.zipf - 3.7).max(0.0) * 0.07 + if w.w.contains(' ') { 0.03 } else { 0.0 } + (2.0 - w.zipf).max(0.0) * 0.05;
        let j = rng.unit() * fresh + if w.mine { 0.05 } else { 0.0 };
        let lean = |near: f32, far: f32| near.min(0.62) + 0.55 * far - plain + j - if near < far + 0.08 { 1.0 } else { 0.0 };
        for (l, v) in lists.iter_mut().zip([sa.min(sb) + 0.2 * sa.max(sb) - plain + j, lean(sa, sb), lean(sb, sa)]) { l.push((v, i as u32, s as u8)); keep(l, 480) }
    }
    let mut words = Vec::with_capacity(14);
    for (g, w, other) in [(Branch::First, &wa, &wb), (Branch::Second, &wb, &wa)] {
        // the two words you typed get their everyday meaning first, then whichever one leans towards the other word
        let s = best_sense(w, other.vec, other.vec, 0.0, false).map_or(0, |s| s.0);
        words.push(entry(g, w, 0, if s > 0 { Some(s) } else { None }));
    }
    let mut taken: Vec<usize> = Vec::new();
    for (l, g, want) in [(0, Branch::Both, 4), (1, Branch::NearFirst, 3), (2, Branch::NearSecond, 3)] {
        let l = &mut lists[l];
        keep(l, 0);
        for _ in 0..want {
            let mut top: Option<(f32, usize, usize)> = None;
            for &(v, i, s) in l.iter() {
                let i = i as usize;
                if taken.iter().any(|&t| t == i || family(db.name(t), db.name(i))) { continue }
                let echo = taken.iter().map(|&t| near(db.vec(t), db.vec(i))).fold(0.0, f32::max);
                let v = v - 0.35 * (echo - 0.35).max(0.0);
                if top.is_none_or(|t| v > t.0) { top = Some((v, i, s as usize)) }
            }
            let Some((_, i, s)) = top else { break };
            taken.push(i);
            words.push(entry(g, &db.get(i), s, None));
        }
    }
    words.extend(blend::coin(db, ia, ib, &mut rng, if seed == 0 { 0.4 } else { 2.2 }).into_iter().map(|c| Found {
        branch: Branch::Coined, say: sound::say(&c.w, &c.ipa), ipa: sound::tidy(&c.ipa), w: c.w, pos: c.pos, def: c.def, ex: c.ex, from: String::new(), roots: c.roots,
    }));
    Answer::Map(Map { a: wa.w.into(), b: wb.w.into(), words })
}

fn js(s: &str, o: &mut String) {
    o.push('"');
    for c in s.chars() { match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), c if (c as u32) < 32 => o.push(' '), c => o.push(c) } }
    o.push('"');
}
/// The same answer as text, for the phone's screen.
pub fn json(r: &Answer) -> String {
    let mut o = String::new();
    match r {
        Answer::Unknown { word, second } => { o.push_str("{\"unknown\":"); js(word, &mut o); o.push_str(if *second { ",\"side\":\"b\"}" } else { ",\"side\":\"a\"}" }) }
        Answer::Map(m) => {
            o.push_str("{\"a\":"); js(&m.a, &mut o); o.push_str(",\"b\":"); js(&m.b, &mut o); o.push_str(",\"words\":[");
            for (n, w) in m.words.iter().enumerate() {
                let g = match w.branch { Branch::First => "A", Branch::Second => "B", Branch::Both => "both", Branch::NearFirst => "a", Branch::NearSecond => "b", Branch::Coined => "new" };
                if n > 0 { o.push(',') }
                for (k, v) in [("{\"g\":", g), (",\"w\":", &w.w), (",\"pos\":", POS[w.pos as usize & 3]), (",\"ipa\":", &format!("/{}/", w.ipa)), (",\"say\":", &w.say), (",\"def\":", &w.def), (",\"ex\":", &w.ex), (",\"from\":", &w.from), (",\"roots\":", &w.roots)] { o.push_str(k); js(v, &mut o) }
                o.push('}');
            }
            o.push_str("]}");
        }
    }
    o
}
