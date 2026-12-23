//! Invents words by welding two real ones together where they already nearly touch.
use crate::{db::{near, Db}, pair::Rng, sound};
use alloc::{format, string::String, vec::Vec};

type Join = (f32, String, usize, usize, usize, usize, usize);
pub struct Coined { pub w: String, pub ipa: String, pub def: String, pub ex: String }

const HOW: &[&str] = &[
    "The first one, with the second one’s fingerprints all over it.", "Starts as one, ends up as the other.",
    "For when neither word will do the job on its own.", "Too much of the first to be the second, and too much of the second to be safe.",
    "What’s left in the room after both have been in it.", "The exact point where you can’t tell them apart.",
];
const USE: &[&str] = &[
    "“That’s not weather,” said Nan. “That’s {}.”", "There was {} all over the kitchen, and nobody would say whose.",
    "He called it art. The neighbours called it {}.", "By midnight the whole house smelled of {}.",
    "You could have spread the {} in that room on toast.", "“No {} at the table,” said Mum, for the second time that week.",
    "We don’t talk about the {}, and we don’t go in that shed.", "She came home with one shoe and a head full of {}.",
];
fn vowel(c: u8) -> bool { b"aeiouy".contains(&c) }
fn kin(db: &Db, me: usize) -> Vec<(usize, f32)> {
    let v = db.vec(me);
    let mut o: Vec<(usize, f32)> = Vec::new();
    for i in 0..db.len() {
        if i == me || !db.good(i) || db.zipf(i) < 2.6 { continue }
        let n = db.name(i);
        if !(4..=9).contains(&n.len()) || !n.bytes().all(|c| c.is_ascii_lowercase()) { continue }
        let s = near(v, db.vec(i));
        if s > 0.42 { o.push((i, s)) }
    }
    o.sort_by(|a, b| b.1.total_cmp(&a.1));
    o.truncate(9);
    if db.name(me).bytes().all(|c| c.is_ascii_lowercase()) && db.name(me).len() <= 11 { o.insert(0, (me, 1.0)) }
    o
}
pub fn coin(db: &Db, a: usize, b: usize, rng: &mut Rng) -> Vec<Coined> {
    let (ka, kb) = (kin(db, a), kin(db, b));
    let mut found: Vec<Join> = Vec::new(); // score, word, x, cut in x, y, start in y, letters shared
    for (p, q) in [(&ka, &kb), (&kb, &ka)] { for &(xi, xs) in p.iter() { for &(yi, ys) in q.iter() {
        let (x, y) = (db.name(xi).as_bytes(), db.name(yi).as_bytes());
        if xi == yi || !db.get(yi).senses().iter().any(|s| s.pos == 0) { continue }
        let base = (xs + ys) * 1.6;
        let mut offer = |cut: usize, from: usize, k: usize, s: f32| {
            let (kx, ky) = (cut as f32 / x.len() as f32, (y.len() - from) as f32 / y.len() as f32);
            let len = cut + y.len() - from;
            if kx < 0.34 || ky < 0.5 || !(5..=11).contains(&len) || cut < 2 { return }
            let mut w = String::from(core::str::from_utf8(&x[..cut]).unwrap_or(""));
            w.push_str(core::str::from_utf8(&y[from..]).unwrap_or(""));
            let wb = w.as_bytes();
            if db.find(&w).is_some() || w.contains(db.name(xi)) && y.len() - from < 3 || wb.windows(3).any(|t| t[0] == t[1] && t[1] == t[2]) { return }
            // no four-consonant pile-ups at the join
            if (cut.saturating_sub(3)..=cut).any(|i| i + 4 <= wb.len() && wb[i..i + 4].iter().all(|c| !vowel(*c))) { return }
            if wb.strip_suffix(b"s").is_some_and(|t| t == x || t == y) { return }
            found.push((base + s + kx + ky - (len as f32 - 8.0).max(0.0) * 0.35 + rng.unit() * 0.9, w, xi, cut, yi, from, k));
        };
        for i in 1..x.len() { for j in 0..y.len().min(4) {
            let mut k = 0;
            while i + k < x.len() && j + k < y.len() && x[i + k] == y[j + k] { k += 1 }
            if k == 0 { continue }
            let clean = i + k == x.len() || j == 0;
            if k == 1 && !(clean && vowel(x[i])) { continue }
            offer(i + k, j + k, k, k as f32 * 0.8 + if clean { 0.9 } else { 0.0 });
        } }
        // swap the front of one word on to the back of the other: gr + iggle
        let (ox, oy) = (x.iter().position(|c| vowel(*c)).unwrap_or(0), y.iter().position(|c| vowel(*c)).unwrap_or(0));
        if ox >= 2 && oy >= 1 { found_front(db, x, y, ox, oy, base + 1.0 + rng.unit() * 0.9, xi, yi, &mut found) }
    } } }
    found.sort_by(|p, q| q.0.total_cmp(&p.0));
    let mut out: Vec<Coined> = Vec::new();
    let mut used: Vec<usize> = Vec::new();
    let (h, u) = (rng.below(HOW.len()), rng.below(USE.len()));
    for (_, w, xi, cut, yi, from, k) in found {
        if used.contains(&xi) || used.contains(&yi) || out.iter().any(|c| c.w[..2] == w[..2]) { continue }
        used.push(xi);
        used.push(yi);
        let (x, y) = (db.get(xi), db.get(yi));
        let (px, py) = (sound::parse(x.ipa), sound::parse(y.ipa));
        let (ax, ay) = (sound::align(x.w.as_bytes(), &px), sound::align(y.w.as_bytes(), &py));
        let tail: Vec<_> = py.iter().zip(&ay).filter(|(_, l)| **l >= from - k).map(|(p, _)| *p).collect();
        let loud = tail.iter().any(|p| p.stress == 2);
        let mut ph: Vec<_> = px.iter().zip(&ax).filter(|(_, l)| **l < cut - k).map(|(p, _)| { let mut p = *p; if loud { p.stress = 0 } p }).collect();
        ph.extend(tail);
        ph.dedup_by(|a, b| a.s == b.s && !a.vowel);
        if !ph.iter().any(|p| p.vowel) && !x.ipa.is_empty() && !y.ipa.is_empty() { continue }
        if !ph.iter().any(|p| p.stress == 2) { if let Some(p) = ph.iter_mut().find(|p| p.vowel) { p.stress = 2 } }
        let n = out.len();
        out.push(Coined {
            ipa: if x.ipa.is_empty() || y.ipa.is_empty() { String::new() } else { sound::write(&ph) },
            def: format!("{} welded to {}. {}", cap(x.w), y.w, HOW[(h + n) % HOW.len()]),
            ex: USE[(u + n) % USE.len()].replace("{}", &w),
            w,
        });
        if out.len() == 2 { break }
    }
    out
}
fn cap(s: &str) -> String { let mut o = s[..1].to_uppercase(); o.push_str(&s[1..]); o }
#[allow(clippy::too_many_arguments)]
fn found_front(db: &Db, x: &[u8], y: &[u8], ox: usize, oy: usize, s: f32, xi: usize, yi: usize, f: &mut Vec<Join>) {
    if x[..ox] == y[..oy] || y.len() - oy < 4 || y.len() - oy + ox > 11 { return }
    let mut w = String::from(core::str::from_utf8(&x[..ox]).unwrap_or(""));
    w.push_str(core::str::from_utf8(&y[oy..]).unwrap_or(""));
    if db.find(&w).is_none() { f.push((s, w, xi, ox, yi, oy, 0)) }
}
