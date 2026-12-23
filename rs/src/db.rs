//! Reads words.bin where it lies. Nothing is unpacked up front: only the few words on screen are ever turned into text.
use alloc::{string::String, vec::Vec};

#[derive(Clone, Copy)]
pub struct Db<'a> { pub k: usize, book: &'a [u8], words: Table<'a>, alias: Table<'a>, mine: &'a [Vec<u8>] }
#[derive(Clone, Copy)]
struct Table<'a> { big: &'a [u8], small: &'a [u8], body: &'a [u8], n: usize }

fn u32at(d: &[u8], i: usize) -> usize { u32::from_le_bytes([d[i], d[i + 1], d[i + 2], d[i + 3]]) as usize }
fn bytes<'a>(d: &'a [u8], p: &mut usize) -> &'a [u8] {
    let (n, at) = if d[*p] < 255 { (d[*p] as usize, *p + 1) } else { (d[*p + 1] as usize | (d[*p + 2] as usize) << 8, *p + 3) };
    *p = at + n;
    &d[at..at + n]
}
fn text<'a>(d: &'a [u8], p: &mut usize) -> &'a str { core::str::from_utf8(bytes(d, p)).unwrap_or("") }
impl<'a> Table<'a> {
    fn new(d: &'a [u8]) -> Self {
        let n = u32at(d, 0);
        let (a, b) = (4 + n.div_ceil(16) * 4, 4 + n.div_ceil(16) * 4 + n * 2);
        Table { big: &d[4..a], small: &d[a..b], body: &d[b..], n }
    }
    fn rec(&self, i: usize) -> &'a [u8] { &self.body[u32at(self.big, i / 16 * 4) + (self.small[i * 2] as usize | (self.small[i * 2 + 1] as usize) << 8)..] }
    fn find(&self, w: &str, name: impl Fn(&'a [u8]) -> &'a str) -> Option<usize> {
        let (mut lo, mut hi) = (0, self.n);
        while lo < hi {
            let m = (lo + hi) / 2;
            match name(self.rec(m)).as_bytes().cmp(w.as_bytes()) {
                core::cmp::Ordering::Equal => return Some(m),
                core::cmp::Ordering::Less => lo = m + 1,
                _ => hi = m,
            }
        }
        None
    }
}

/// Text still in its packed form. One byte from 128 up stands for a common pair, which may be made of pairs itself.
#[derive(Clone, Copy)]
pub struct Packed<'a> { b: &'a [u8], book: &'a [u8] }
impl Packed<'_> {
    pub fn is_empty(&self) -> bool { self.b.is_empty() }
    pub fn get(&self) -> String {
        let mut o = Vec::with_capacity(self.b.len() * 2);
        let mut stack = [0u8; 64];
        let mut i = 0;
        while i < self.b.len() {
            if self.b[i] == 1 { if let Some(c) = self.b.get(i + 1) { o.push(*c) } i += 2; continue }
            let mut n = 1;
            stack[0] = self.b[i];
            while n > 0 {
                n -= 1;
                let c = stack[n];
                if c < 128 || n + 2 > stack.len() { o.push(c); continue }
                let p = (c as usize - 128) * 2;
                stack[n] = self.book[p + 1];
                stack[n + 1] = self.book[p];
                n += 2;
            }
            i += 1;
        }
        String::from_utf8(o).unwrap_or_default()
    }
}
/// Plain text in the same form, for words the dictionary didn't come with.
pub fn pack(s: &str) -> Vec<u8> { let mut o = Vec::new(); for b in s.bytes() { if b > 127 { o.push(1) } o.push(b) } o }

#[derive(Clone, Copy)]
pub struct Sense<'a> {
    pub pos: u8,
    /// WordNet's own drawer for it: 5 animals, 12 feelings, 13 food, 18 people...
    pub kind: u8,
    pub vec: &'a [u8],
    pub def: Packed<'a>,
    pub ex: Packed<'a>,
}
pub struct Word<'a> {
    pub id: usize,
    pub good: bool,
    /// a smile, but not a laughter
    pub count: bool,
    pub mine: bool,
    pub zipf: f32,
    pub vec: &'a [u8],
    pub w: &'a str,
    pub ipa: &'a str,
    pub lit: Packed<'a>,
    pub book: Packed<'a>,
    n: usize,
    rest: &'a [u8],
    pairs: &'a [u8],
}
impl<'a> Word<'a> {
    pub fn senses(&self) -> impl ExactSizeIterator<Item = Sense<'a>> {
        let (mut p, rest, k, book) = (0, self.rest, self.vec.len(), self.pairs);
        (0..self.n).map(move |_| {
            let (pos, kind, vec) = (rest[p] & 3, rest[p] >> 2, &rest[p + 1..p + 1 + k]);
            p += 1 + k;
            Sense { pos, kind, vec, def: Packed { b: bytes(rest, &mut p), book }, ex: Packed { b: bytes(rest, &mut p), book } }
        })
    }
    pub fn sense(&self, i: usize) -> Sense<'a> { self.senses().nth(i).unwrap() }
}
impl<'a> Db<'a> {
    pub fn open(d: &'a [u8]) -> Option<Self> {
        if d.len() < 300 || &d[..4] != b"CTH2" { return None }
        Some(Db { k: u32at(d, 4), book: &d[12..264], words: Table::new(&d[264..]), alias: Table::new(&d[u32at(d, 8)..]), mine: &[] })
    }
    /// The same dictionary with your own words on the end.
    pub fn with<'b>(self, mine: &'b [Vec<u8>]) -> Db<'b> where 'a: 'b { Db { mine, ..self } }
    fn rec(&self, i: usize) -> &'a [u8] { if i < self.words.n { self.words.rec(i) } else { &self.mine[i - self.words.n] } }
    pub fn is_mine(&self, i: usize) -> bool { i >= self.words.n }
    pub fn len(&self) -> usize { self.words.n + self.mine.len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn good(&self, i: usize) -> bool { self.rec(i)[0] & 1 == 1 }
    pub fn zipf(&self, i: usize) -> f32 { self.rec(i)[1] as f32 / 30.0 }
    pub fn vec(&self, i: usize) -> &'a [u8] { &self.rec(i)[3..3 + self.k / 2] }
    pub fn name(&self, i: usize) -> &'a str { text(self.rec(i), &mut (3 + self.k / 2)) }
    pub fn get(&self, i: usize) -> Word<'a> {
        let r = self.rec(i);
        let mut p = 3 + self.k / 2;
        let (w, ipa) = (text(r, &mut p), text(r, &mut p));
        let (lit, book) = (Packed { b: bytes(r, &mut p), book: self.book }, Packed { b: bytes(r, &mut p), book: self.book });
        Word { id: i, good: r[0] & 1 == 1, count: r[0] & 2 == 2, mine: self.is_mine(i), zipf: r[1] as f32 / 30.0, vec: self.vec(i), w, ipa, lit, book, n: r[2] as usize, rest: &r[p..], pairs: self.book }
    }
    /// The word itself, or the base form or British spelling it stands for.
    pub fn find(&self, w: &str) -> Option<usize> {
        if let Some(i) = (self.words.n..self.len()).find(|&i| self.name(i) == w) { return Some(i) }
        let at = 3 + self.k / 2;
        self.words.find(w, |r| text(r, &mut at.clone())).or_else(|| {
            let r = self.alias.rec(self.alias.find(w, |r| text(r, &mut 0))?);
            let mut p = 0;
            text(r, &mut p);
            Some(r[p] as usize | (r[p + 1] as usize) << 8 | (r[p + 2] as usize) << 16)
        })
    }
}
/// A meaning is a list of numbers from -7 to 7, two to a byte.
pub fn numbers(v: &[u8]) -> impl Iterator<Item = i8> + '_ { v.iter().flat_map(|b| [((*b << 4) as i8) >> 4, (*b as i8) >> 4]) }
pub const STEP: f32 = 0.0352;
/// How close two meanings are, 1 being the same.
pub fn near(a: &[u8], b: &[u8]) -> f32 {
    let s: i32 = a.iter().zip(b).map(|(x, y)| {
        let (x, y) = (*x as i8 as i16, *y as i8 as i16);
        (((x << 12) >> 12) * ((y << 12) >> 12) + (x >> 4) * (y >> 4)) as i32
    }).sum();
    s as f32 * (STEP * STEP)
}
