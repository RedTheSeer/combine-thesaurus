//! Reads words.bin where it lies: nothing is copied or parsed up front.
use alloc::vec::Vec;

#[derive(Clone, Copy)]
pub struct Db<'a> { d: &'a [u8], pub k: usize, words: Table<'a>, alias: Table<'a>, mine: &'a [Vec<u8>] }
#[derive(Clone, Copy)]
struct Table<'a> { off: &'a [u8], body: &'a [u8], n: usize }

fn u32at(d: &[u8], i: usize) -> usize { u32::from_le_bytes([d[i], d[i + 1], d[i + 2], d[i + 3]]) as usize }
fn text<'a>(d: &'a [u8], p: &mut usize) -> &'a str {
    let n = d[*p] as usize | (d[*p + 1] as usize) << 8;
    let s = &d[*p + 2..*p + 2 + n];
    *p += 2 + n;
    core::str::from_utf8(s).unwrap_or("")
}
impl<'a> Table<'a> {
    fn new(d: &'a [u8]) -> Self { let n = u32at(d, 0); Table { off: &d[4..4 + 4 * n], body: &d[4 + 4 * n..], n } }
    fn rec(&self, i: usize) -> &'a [u8] { &self.body[u32at(self.off, i * 4)..] }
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

#[derive(Clone, Copy)]
pub struct Sense<'a> { pub pos: u8, /// WordNet's own drawer for it: 5 animals, 12 feelings, 13 food, 18 people...
    pub kind: u8, pub vec: &'a [u8], pub def: &'a str, pub ex: &'a str }
pub struct Word<'a> {
    pub id: usize, pub good: bool, /// a smile, but not a laughter
    pub count: bool, pub mine: bool, pub zipf: f32, pub vec: &'a [u8], pub w: &'a str, pub ipa: &'a str,
    pub lit: &'a str, pub book: &'a str, n: usize, rest: &'a [u8], k: usize,
}
impl<'a> Word<'a> {
    pub fn senses(&self) -> Vec<Sense<'a>> {
        let mut p = 0;
        (0..self.n).map(|_| {
            let (pos, kind) = (self.rest[p] & 3, self.rest[p] >> 2);
            let vec = &self.rest[p + 1..p + 1 + self.k];
            p += 1 + self.k;
            Sense { pos, kind, vec, def: text(self.rest, &mut p), ex: text(self.rest, &mut p) }
        }).collect()
    }
}
impl<'a> Db<'a> {
    pub fn open(d: &'a [u8]) -> Option<Self> {
        if d.len() < 16 || &d[..4] != b"CTH1" { return None }
        Some(Db { d, k: u32at(d, 4), words: Table::new(&d[12..]), alias: Table::new(&d[u32at(d, 8)..]), mine: &[] })
    }
    /// The same dictionary with your own words on the end.
    pub fn with<'b>(self, mine: &'b [Vec<u8>]) -> Db<'b> where 'a: 'b { Db { mine, ..self } }
    pub fn is_mine(&self, i: usize) -> bool { i >= self.words.n }
    fn rec(&self, i: usize) -> &'a [u8] { if i < self.words.n { self.words.rec(i) } else { &self.mine[i - self.words.n] } }
    pub fn len(&self) -> usize { self.words.n + self.mine.len() }
    pub fn is_empty(&self) -> bool { self.d.is_empty() }
    pub fn good(&self, i: usize) -> bool { self.rec(i)[0] & 1 == 1 }
    pub fn name(&self, i: usize) -> &'a str { let r = self.rec(i); text(r, &mut (3 + self.k)) }
    pub fn zipf(&self, i: usize) -> f32 { self.rec(i)[1] as f32 / 30.0 }
    pub fn get(&self, i: usize) -> Word<'a> {
        let r = self.rec(i);
        let mut p = 3 + self.k;
        let (w, ipa, lit, book) = (text(r, &mut p), text(r, &mut p), text(r, &mut p), text(r, &mut p));
        Word { id: i, good: r[0] & 1 == 1, count: r[0] & 2 == 2, mine: self.is_mine(i), zipf: r[1] as f32 / 30.0, vec: &r[3..3 + self.k], w, ipa, lit, book, n: r[2] as usize, rest: &r[p..], k: self.k }
    }
    pub fn vec(&self, i: usize) -> &'a [u8] { &self.rec(i)[3..3 + self.k] }
    /// The word itself, or the base form or British spelling it stands for.
    pub fn find(&self, w: &str) -> Option<usize> {
        let k = self.k;
        if let Some(i) = (self.words.n..self.len()).find(|&i| self.name(i) == w) { return Some(i) }
        self.words.find(w, |r| text(r, &mut (3 + k))).or_else(|| {
            let i = self.alias.find(w, |r| text(r, &mut 0))?;
            let r = self.alias.rec(i);
            let mut p = 0;
            text(r, &mut p);
            Some(u32at(r, p))
        })
    }
}
/// How close two meanings are, 1 being the same. Vectors are stored at length 320.
pub fn near(a: &[u8], b: &[u8]) -> f32 {
    let s: i32 = a.iter().zip(b).map(|(x, y)| (*x as i8 as i16 * *y as i8 as i16) as i32).sum();
    s as f32 / 102400.0
}
