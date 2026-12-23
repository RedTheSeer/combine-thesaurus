//! Works out which word was meant. Sound counts for more than letters.
use crate::db::Db;
use alloc::{string::String, vec, vec::Vec};

pub fn clean(s: &str) -> String {
    let mut o = String::new();
    for c in s.trim().chars().flat_map(|c| c.to_lowercase()) {
        let c = if c == '\u{2019}' { '\'' } else { c };
        if c.is_whitespace() { if !o.ends_with(' ') { o.push(' ') } } else { o.push(c) }
    }
    o
}
fn distance(a: &[u8], b: &[u8], max: usize) -> usize {
    if a.len().abs_diff(b.len()) > max { return 99 }
    let n = b.len() + 1;
    let (mut p2, mut p, mut c) = (vec![0; n], (0..n).collect::<Vec<usize>>(), vec![0; n]);
    for i in 1..=a.len() {
        c[0] = i;
        for j in 1..n {
            let same = a[i - 1] == b[j - 1];
            c[j] = (p[j] + 1).min(c[j - 1] + 1).min(p[j - 1] + !same as usize);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] { c[j] = c[j].min(p2[j - 2] + 1) }
        }
        core::mem::swap(&mut p2, &mut p);
        core::mem::swap(&mut p, &mut c);
    }
    p[n - 1]
}
/// A rough skeleton of how a spelling sounds: fonetic and phonetic come out alike.
fn key(w: &str, vowels: bool, o: &mut Vec<u8>) {
    o.clear();
    let b = w.as_bytes();
    let at = |i: usize| b.get(i).copied().unwrap_or(0);
    let mut i = 0;
    while i < b.len() {
        let (c, step): (&[u8], usize) = match (b[i], at(i + 1)) {
            (b'p', b'h') => (b"f", 2),
            (b'g', b'h') if i > 0 => (b"", 2),
            (b'k', b'n') | (b'g', b'n') | (b'w', b'r') | (b'p', b's') if i == 0 => (b"", 1),
            (b'w', b'h') => (b"w", 2),
            (b's', b'c') if matches!(at(i + 2), b'e' | b'i') => (b"s", 2),
            (b's', b'h') | (b't', b'i') if b[i] == b's' || at(i + 2) == b'o' => (b"x", 2),
            (b'c', b'h') if matches!(at(i + 2), b'r' | b'l') || i > 0 && matches!(b[i - 1], b's' | b'y') => (b"k", 2),
            (b'c', b'h') => (b"x", 2),
            (b'c', b'e' | b'i' | b'y') => (b"s", 1),
            (b'c', b'k') => (b"k", 2),
            (b'c' | b'q', _) => (b"k", 1),
            (b'x', _) => (b"ks", 1),
            (b'z', _) => (b"s", 1),
            (b'd', b'g') => (b"j", 2),
            (b'g', b'e' | b'i' | b'y') => (b"j", 1),
            (b'a' | b'e' | b'i' | b'o' | b'u' | b'y', _) => (if vowels { &b[i..i + 1] } else if i == 0 { b"a" } else { b"" }, 1),
            (b'h', _) if i > 0 => (b"", 1),
            _ => (&b[i..i + 1], 1),
        };
        for x in c { if o.last() != Some(x) { o.push(*x) } }
        i += step;
    }
}
pub fn resolve(db: &Db, raw: &str) -> Option<usize> {
    let w = clean(raw);
    if w.is_empty() || w.len() > 60 { return None }
    if let Some(i) = db.find(&w) { return Some(i) }
    for (f, t) in [("-", " "), (" ", "-"), (" ", ""), ("-", "")] { if let Some(i) = db.find(&w.replace(f, t)) { return Some(i) } }
    for (end, put) in [("s", ""), ("es", ""), ("ing", ""), ("ing", "e"), ("ed", ""), ("ly", ""), ("ness", ""), ("y", ""), ("ier", "y"), ("in'", "")] {
        if let Some(s) = w.strip_suffix(end) {
            if s.len() > 2 { let mut s = String::from(s); s.push_str(put); if let Some(i) = db.find(&s) { return Some(i) } }
        }
    }
    let (mut kw, mut k, mut vw, mut v) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    key(&w, false, &mut kw);
    key(&w, true, &mut vw);
    let mut best = (f32::MAX, 0);
    for i in 0..db.len() {
        let n = db.name(i);
        if n.len().abs_diff(w.len()) > 3 { continue }
        key(n, false, &mut k);
        let alike = k == kw;
        let max = if alike { 4 } else if w.len() <= 4 { 1 } else { 2 };
        let d = distance(w.as_bytes(), n.as_bytes(), max);
        if d > max { continue }
        let first = n.as_bytes()[0] != w.as_bytes()[0];
        key(n, true, &mut v);
        let s = 0.5 * (d + d.min(distance(&vw, &v, 3))) as f32 - if alike { 1.2 } else { 0.0 } - db.zipf(i) * 0.25 + if first { 0.5 } else { 0.0 };
        if s < best.0 { best = (s, i) }
    }
    if best.0 < f32::MAX { Some(best.1) } else { None }
}
