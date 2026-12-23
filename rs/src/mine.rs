//! Your own words. Each one is written out as a dictionary record, so the rest of the engine can't tell the difference.
use crate::{db::{Db, Sense}, spell};
use alloc::{string::String, vec, vec::Vec};

fn text(s: &str, o: &mut Vec<u8>) {
    let mut n = s.len().min(4000);
    while !s.is_char_boundary(n) { n -= 1 }
    o.extend_from_slice(&(n as u16).to_le_bytes());
    o.extend_from_slice(&s.as_bytes()[..n]);
}
/// Brings a sum of meanings back to the length every stored meaning has.
fn settle(v: &[f32]) -> Option<Vec<u8>> {
    let sq: f32 = v.iter().map(|x| x * x).sum();
    if sq < 1.0 { return None }
    let mut r = if sq > 1.0 { sq / 2.0 } else { 1.0 };
    for _ in 0..40 { r = 0.5 * (r + sq / r) }
    Some(v.iter().map(|x| (x * 320.0 / r).clamp(-127.0, 127.0) as i8 as u8).collect())
}
fn pour(v: &mut [f32], from: &[u8], weight: f32) { for (a, b) in v.iter_mut().zip(from) { *a += *b as i8 as f32 * weight } }
/// Places a new word by the ordinary words used to describe it.
fn place(db: &Db, me: &str, about: &str) -> Option<Vec<u8>> {
    let mut v = vec![0f32; db.k];
    for t in about.split(|c: char| !c.is_alphabetic() && c != '-') {
        let t = spell::clean(t);
        if t.len() < 3 || t == me || matches!(t.as_str(), "welded" | "first" | "second" | "one" | "other") { continue }
        if let Some(i) = db.find(&t) { let z = db.zipf(i); if z < 5.7 { pour(&mut v, db.vec(i), if z > 5.0 { 0.4 } else { 1.0 }) } }
    }
    settle(&v)
}
/// One word per line: word, kind, phonetics, meaning, example, and the words it came from, with tabs between.
pub fn read(db: &Db, list: &str) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    for l in list.lines().take(5000) {
        let f: Vec<&str> = l.split('\t').collect();
        let [w, pos, ipa, def, ex, roots] = f[..] else { continue };
        let w = spell::clean(w);
        if w.is_empty() || w.len() > 60 { continue }
        let pos = ["noun", "verb", "adjective", "adverb"].iter().position(|p| *p == pos).unwrap_or(0) as u8;
        // an invented word sits between the two it was made from; anything else sits where its meaning says
        let about = String::from(if roots.is_empty() { def } else { roots });
        let old = db.find(&w).filter(|&i| db.name(i) == w).map(|i| db.get(i));
        let mut said = String::from(def);
        if said.is_empty() { said.push_str("One of yours") }
        let here = place(db, &w, &about);
        // a new meaning for a word the dictionary already had sits next to the old ones
        let (vec, ipa, rest): (Vec<u8>, &str, Vec<Sense>) = match (&old, here) {
            (Some(o), Some(h)) => { let mut v = vec![0f32; db.k]; pour(&mut v, &h, 1.0); pour(&mut v, o.vec, 1.0); (settle(&v).unwrap_or(h), o.ipa, o.senses()) }
            (Some(o), None) => (o.vec.to_vec(), o.ipa, o.senses()),
            (None, Some(h)) => (h, ipa, Vec::new()),
            (None, None) => (vec![0; db.k], ipa, Vec::new()),
        };
        let known = vec.iter().any(|b| *b != 0);
        let own = place(db, &w, &about).unwrap_or_else(|| vec.clone());
        let mut r = vec![known as u8, 96, 1 + rest.len().min(7) as u8];
        r.extend_from_slice(&vec);
        text(&w, &mut r);
        text(ipa, &mut r);
        text("", &mut r);
        text("", &mut r);
        r.push(pos);
        r.extend_from_slice(&own);
        text(&said, &mut r);
        text(ex, &mut r);
        for s in rest.iter().take(7) { r.push(s.pos | s.kind << 2); r.extend_from_slice(s.vec); text(s.def, &mut r); text(s.ex, &mut r) }
        out.push(r);
    }
    out
}
