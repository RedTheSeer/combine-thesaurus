//! The point of the whole thing: finds the words that live where two others meet.
use crate::{blend, db::{near, Db, Word}, sound, spell};
use alloc::{format, string::String, vec::Vec};

pub struct Rng(pub u32);
impl Rng {
    pub fn next(&mut self) -> u32 { let mut x = self.0; x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.0 = x; x }
    pub fn unit(&mut self) -> f32 { (self.next() >> 8) as f32 / 16777216.0 }
    pub fn below(&mut self, n: usize) -> usize { self.next() as usize % n }
}
const POS: [&str; 4] = ["noun", "verb", "adjective", "adverb"];

fn js(s: &str, o: &mut String) {
    o.push('"');
    for c in s.chars() { match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), c if (c as u32) < 32 => o.push(' '), c => o.push(c) } }
    o.push('"');
}
#[allow(clippy::too_many_arguments)]
fn line(o: &mut String, g: &str, w: &str, pos: &str, ipa: &str, def: &str, ex: &str, from: &str, roots: &str) {
    if !o.ends_with('[') { o.push(',') }
    for (k, v) in [("{\"g\":", g), (",\"w\":", w), (",\"pos\":", pos), (",\"ipa\":", &format!("/{}/", sound::tidy(ipa))), (",\"say\":", &sound::say(w, ipa)), (",\"def\":", def), (",\"ex\":", ex), (",\"from\":", from), (",\"roots\":", roots)] { o.push_str(k); js(v, o) }
    o.push('}');
}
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
    for (i, s) in w.senses().iter().enumerate() {
        if want_ex && !w.mine && s.ex.is_empty() && w.lit.is_empty() { continue }
        let (sa, sb) = (0.55 * wa + 0.45 * near(s.vec, a), 0.55 * wb + 0.45 * near(s.vec, b));
        let v = sa + sb - late * i as f32 - if s.ex.is_empty() && w.lit.is_empty() { 0.03 } else { 0.0 };
        if best.is_none_or(|t| v > t.3) { best = Some((i, sa, sb, v)) }
    }
    best.map(|t| (t.0, t.1, t.2))
}
fn write(o: &mut String, g: &str, w: &Word, sense: usize, also: Option<usize>) {
    let s = w.senses()[sense];
    let mut def = String::from(s.def);
    if let Some(n) = also { def.push_str(". Also: "); def.push_str(w.senses()[n].def) }
    let (ex, from) = if s.ex.is_empty() { (w.lit, w.book) } else { (s.ex, "") };
    let mut ex = String::from(ex);
    if let Some(c) = ex.chars().next() { ex.replace_range(..c.len_utf8(), &c.to_uppercase().collect::<String>()) }
    if !ex.is_empty() && !ex.ends_with(['.', '!', '?', '"', '”']) { ex.push('.') }
    line(o, g, w.w, POS[s.pos as usize & 3], w.ipa, &def, &ex, from, "");
}
pub fn pair(db: &Db, a: &str, b: &str, seed: u32) -> String {
    let (ia, ib) = (spell::resolve(db, a), spell::resolve(db, b));
    // a word of yours with no usable meaning can't be placed anywhere
    let placed = |i: Option<usize>| i.filter(|&i| db.vec(i).iter().any(|b| *b != 0));
    let (ia, ib) = (placed(ia), placed(ib));
    let (Some(ia), Some(ib)) = (ia, ib) else {
        let mut o = String::from("{\"unknown\":");
        js(if ia.is_none() { a } else { b }, &mut o);
        o.push_str(if ia.is_none() { ",\"side\":\"a\"}" } else { ",\"side\":\"b\"}" });
        return o;
    };
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9) | 1);
    for _ in 0..4 { rng.next(); }
    let (wa, wb) = (db.get(ia), db.get(ib));
    let fresh = if seed == 0 { 0.0 } else { 0.09 };
    // score every word for each branch
    let mut lists: [Vec<(f32, usize, usize)>; 3] = Default::default();
    for i in 0..db.len() {
        if i == ia || i == ib || !db.good(i) { continue }
        let v = db.vec(i);
        if near(v, wa.vec) + near(v, wb.vec) < 0.16 { continue }
        let w = db.get(i);
        if family(w.w, wa.w) || family(w.w, wb.w) { continue }
        let Some((s, sa, sb)) = best_sense(&w, wa.vec, wb.vec, 0.02, true) else { continue };
        let plain = (w.zipf - 3.7).max(0.0) * 0.07 + if w.w.contains(' ') { 0.03 } else { 0.0 } + (2.0 - w.zipf).max(0.0) * 0.05;
        let j = rng.unit() * fresh + if w.mine { 0.05 } else { 0.0 };
        lists[0].push((sa.min(sb) + 0.2 * sa.max(sb) - plain + j, i, s));
        let lean = |near: f32, far: f32| near.min(0.62) + 0.55 * far - plain + j - if near < far + 0.08 { 1.0 } else { 0.0 };
        lists[1].push((lean(sa, sb), i, s));
        lists[2].push((lean(sb, sa), i, s));
    }
    let mut o = String::from("{\"a\":");
    js(wa.w, &mut o);
    o.push_str(",\"b\":");
    js(wb.w, &mut o);
    o.push_str(",\"words\":[");
    for (g, w, other) in [("A", &wa, &wb), ("B", &wb, &wa)] {
        // the two words you typed get their everyday meaning first, then whichever one leans towards the other word
        let s = best_sense(w, other.vec, other.vec, 0.0, false).map_or(0, |s| s.0);
        write(&mut o, g, w, 0, if s > 0 { Some(s) } else { None });
    }
    let mut taken: Vec<usize> = Vec::new();
    for (list, g, want) in [(0, "both", 4), (1, "a", 3), (2, "b", 3)] {
        let l = &mut lists[list];
        l.sort_by(|p, q| q.0.total_cmp(&p.0));
        l.truncate(120);
        for _ in 0..want {
            let mut top: Option<(f32, usize, usize)> = None;
            for &(v, i, s) in l.iter() {
                if taken.iter().any(|&t| t == i || family(db.name(t), db.name(i))) { continue }
                let echo = taken.iter().map(|&t| near(db.vec(t), db.vec(i))).fold(0.0, f32::max);
                let v = v - 0.35 * (echo - 0.35).max(0.0);
                if top.is_none_or(|t| v > t.0) { top = Some((v, i, s)) }
            }
            let Some((_, i, s)) = top else { break };
            taken.push(i);
            write(&mut o, g, &db.get(i), s, None);
        }
    }
    for c in blend::coin(db, ia, ib, &mut rng, if seed == 0 { 0.4 } else { 2.2 }) { line(&mut o, "new", &c.w, POS[c.pos as usize & 3], &c.ipa, &c.def, &c.ex, "", &c.roots) }
    o.push_str("]}");
    o
}
