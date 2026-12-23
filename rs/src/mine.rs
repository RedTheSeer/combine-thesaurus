//! Your own words. Each one is written out as a dictionary record, so the rest of the engine can't tell the difference.
use crate::{db::{numbers, pack, Db, Sense, STEP}, spell};
use alloc::{string::String, vec, vec::Vec};

/// One of your words, as you'd type it. roots: the two words it was welded from, if it was.
#[derive(Clone, Default, PartialEq)]
pub struct Own { pub w: String, pub pos: String, pub ipa: String, pub def: String, pub ex: String, pub roots: String }

fn put(b: &[u8], o: &mut Vec<u8>) {
    let n = b.len().min(4000);
    if n < 255 { o.push(n as u8) } else { o.push(255); o.extend_from_slice(&(n as u16).to_le_bytes()) }
    o.extend_from_slice(&b[..n]);
}
pub fn root(n: f32) -> f32 {
    if n <= 0.0 { return 0.0 }
    let mut r = if n > 1.0 { n / 2.0 } else { 1.0 };
    for _ in 0..40 { let q = 0.5 * (r + n / r); if (q - r).abs() < r * 1e-6 { return q } r = q }
    r
}
/// Brings a sum of meanings back to the length every stored meaning has.
fn settle(v: &[f32]) -> Option<Vec<u8>> {
    let sq: f32 = v.iter().map(|x| x * x).sum();
    if sq < 1.0 { return None }
    let by = 1.0 / (root(sq) * STEP);
    let q = |x: f32| { let x = x * by; (if x < 0.0 { x - 0.5 } else { x + 0.5 }).clamp(-7.0, 7.0) as i8 as u8 & 15 };
    Some(v.chunks(2).map(|p| q(p[0]) | q(p[1]) << 4).collect())
}
fn pour(v: &mut [f32], from: &[u8], weight: f32) { for (a, b) in v.iter_mut().zip(numbers(from)) { *a += b as f32 * weight } }
/// Places a new word by the ordinary words used to describe it.
fn place(db: &Db, me: &str, about: &str) -> Option<Vec<u8>> {
    let mut v = vec![0f32; db.k];
    for t in about.split(|c: char| !c.is_alphabetic() && c != '-') {
        let t = spell::clean(t);
        if t.len() < 3 || t == me { continue }
        if let Some(i) = db.find(&t) { let z = db.zipf(i); if z < 5.7 { pour(&mut v, db.vec(i), if z > 5.0 { 0.4 } else { 1.0 }) } }
    }
    settle(&v)
}
fn fit(s: &str, max: usize) -> &str { let mut n = s.len().min(max); while !s.is_char_boundary(n) { n -= 1 } &s[..n] }
pub fn record(db: &Db, m: &Own) -> Option<Vec<u8>> {
    let w = spell::clean(&m.w);
    if w.is_empty() || w.len() > 60 { return None }
    let pos = ["noun", "verb", "adjective", "adverb"].iter().position(|p| *p == m.pos).unwrap_or(0) as u8;
    let old = db.find(&w).filter(|&i| db.name(i) == w).map(|i| db.get(i));
    // an invented word sits between the two it was made from; anything else sits where its meaning says
    let own = place(db, &w, if m.roots.is_empty() { &m.def } else { &m.roots });
    // a new meaning for a word the dictionary already had sits next to the old ones
    let (vec, ipa, rest): (Vec<u8>, &str, Vec<Sense>) = match (&old, &own) {
        (Some(o), Some(h)) => { let mut v = vec![0f32; db.k]; pour(&mut v, h, 1.0); pour(&mut v, o.vec, 1.0); (settle(&v).unwrap_or_else(|| h.clone()), o.ipa, o.senses().take(7).collect()) }
        (Some(o), None) => (o.vec.to_vec(), o.ipa, o.senses().take(7).collect()),
        (None, Some(h)) => (h.clone(), &m.ipa, Vec::new()),
        (None, None) => (vec![0; db.k / 2], &m.ipa, Vec::new()),
    };
    let known = vec.iter().any(|b| *b != 0);
    let mut r = vec![known as u8, 96, 1 + rest.len() as u8];
    r.extend_from_slice(&vec);
    put(w.as_bytes(), &mut r);
    put(fit(ipa, 200).as_bytes(), &mut r);
    put(&[], &mut r);
    put(&[], &mut r);
    r.push(pos);
    r.extend_from_slice(own.as_ref().unwrap_or(&vec));
    put(&pack(if m.def.is_empty() { "One of yours" } else { fit(&m.def, 1500) }), &mut r);
    put(&pack(fit(&m.ex, 1500)), &mut r);
    for s in rest { r.push(s.pos | s.kind << 2); r.extend_from_slice(s.vec); put(&pack(&s.def.get()), &mut r); put(&pack(&s.ex.get()), &mut r) }
    Some(r)
}
/// One word per line: word, kind, phonetics, meaning, example, and the words it came from, with tabs between.
pub fn read(db: &Db, list: &str) -> Vec<Vec<u8>> {
    list.lines().take(5000).filter_map(|l| {
        let f: Vec<&str> = l.split('\t').collect();
        let [w, pos, ipa, def, ex, roots] = f[..] else { return None };
        record(db, &Own { w: w.into(), pos: pos.into(), ipa: ipa.into(), def: def.into(), ex: ex.into(), roots: roots.into() })
    }).collect()
}
