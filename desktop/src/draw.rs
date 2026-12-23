//! Draws shapes and letters straight into memory. No graphics library, no font library.
use alloc::{vec, vec::Vec};

static TYPE: &[u8] = include_bytes!("../assets/type.bin");
#[derive(Clone, Copy, PartialEq)]
pub enum Weight { Book = 0, Medium = 1, Bold = 2 }
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
impl Rect {
    pub fn has(&self, x: f32, y: f32) -> bool { x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h }
    pub fn meet(&self, o: &Rect) -> Rect {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        Rect { x, y, w: ((self.x + self.w).min(o.x + o.w) - x).max(0.0), h: ((self.y + self.h).min(o.y + o.h) - y).max(0.0) }
    }
}
pub fn sqrt(x: f32) -> f32 {
    if x <= 0.0 { return 0.0 }
    #[cfg(target_arch = "x86")]
    use core::arch::x86::*;
    #[cfg(target_arch = "x86_64")]
    use core::arch::x86_64::*;
    unsafe { _mm_cvtss_f32(_mm_sqrt_ss(_mm_set_ss(x))) }
}
pub fn floor(x: f32) -> f32 { let i = x as i32 as f32; if i > x { i - 1.0 } else { i } }

pub struct Canvas {
    pub px: Vec<u32>, pub w: usize, pub h: usize,
    /// screen pixels per unit
    pub s: f32,
    /// measuring only: nothing is drawn
    pub dry: bool,
    clip: [i32; 4],
    cover: Vec<f32>,
}
fn mix(d: &mut u32, c: u32, a: u32) { // a: 0..=256
    if a >= 256 { *d = c; return }
    let (rb, g) = (*d & 0xff00ff, *d & 0xff00);
    let (crb, cg) = (c & 0xff00ff, c & 0xff00);
    *d = ((rb * (256 - a) + crb * a) >> 8 & 0xff00ff) | ((g * (256 - a) + cg * a) >> 8 & 0xff00);
}
type Seg = (f32, f32, f32, f32);
impl Canvas {
    pub fn new() -> Self { Canvas { px: Vec::new(), w: 0, h: 0, s: 1.0, dry: false, clip: [0; 4], cover: Vec::new() } }
    pub fn size(&mut self, w: usize, h: usize) { if (w, h) != (self.w, self.h) { self.px = Vec::new(); self.px = vec![0; w * h]; self.w = w; self.h = h } self.unclip() }
    pub fn unclip(&mut self) { self.clip = [0, 0, self.w as i32, self.h as i32] }
    pub fn clip(&mut self, r: Rect) {
        let s = self.s;
        self.clip = [floor(r.x * s).max(0.0) as i32, floor(r.y * s).max(0.0) as i32, (floor((r.x + r.w) * s + 0.99) as i32).clamp(0, self.w as i32), (floor((r.y + r.h) * s + 0.99) as i32).clamp(0, self.h as i32)];
    }
    pub fn fill(&mut self, c: u32) { self.px.fill(c) }
    /// A rounded box. With the corner radius at half the size it's a circle.
    pub fn round(&mut self, r: Rect, rad: f32, c: u32) {
        if self.dry { return }
        let s = self.s;
        let (x0, y0, x1, y1) = (r.x * s, r.y * s, (r.x + r.w) * s, (r.y + r.h) * s);
        let rad = (rad * s).min((x1 - x0) / 2.0).min((y1 - y0) / 2.0).max(0.0);
        let [cx0, cy0, cx1, cy1] = self.clip;
        for y in (floor(y0) as i32).max(cy0)..(floor(y1) as i32 + 1).min(cy1) {
            let m = y as f32 + 0.5;
            let row = (m + 0.5 - y0).min(y1 - m + 0.5).clamp(0.0, 1.0);
            if row <= 0.0 { continue }
            let dy = if m < y0 + rad { y0 + rad - m } else if m > y1 - rad { m - (y1 - rad) } else { -1.0 };
            // solid from a to b, softened over the pixels either side
            let (soft, hard) = if dy < 0.0 { (0.0, 0.0) } else { (rad - sqrt((rad + 0.5) * (rad + 0.5) - dy * dy), rad - sqrt((rad - 0.5).max(0.0) * (rad - 0.5).max(0.0) - dy * dy)) };
            let (from, to) = ((floor(x0 + soft) as i32).max(cx0), (floor(x1 - soft) as i32 + 1).min(cx1));
            let (a, b) = (floor(x0 + hard) as i32 + 1, floor(x1 - hard) as i32);
            let base = y as usize * self.w;
            for x in from..to {
                if x >= a && x < b && row >= 1.0 { let e = b.min(to); self.px[base + x as usize..base + e as usize].fill(c); break }
                self.edge(base, x, m, (x0, x1), rad, dy, row, c);
            }
            if row >= 1.0 && a < b { for x in b.max(from)..to { self.edge(base, x, m, (x0, x1), rad, dy, row, c) } }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn edge(&mut self, base: usize, x: i32, _m: f32, (x0, x1): (f32, f32), rad: f32, dy: f32, row: f32, c: u32) {
        let m = x as f32 + 0.5;
        let dx = if m < x0 + rad { x0 + rad - m } else if m > x1 - rad { m - (x1 - rad) } else { 0.0 };
        let k = if dy >= 0.0 && dx > 0.0 { (rad + 0.5 - sqrt(dx * dx + dy * dy)).clamp(0.0, 1.0) } else { (m + 0.5 - x0).min(x1 - m + 0.5).clamp(0.0, 1.0) * row };
        mix(&mut self.px[base + x as usize], c, (k * 256.0) as u32);
    }
    /// Fills any outline. Works in strips of 64 rows so it never needs much memory.
    fn outline(&mut self, segs: &[Seg], c: u32) {
        let (mut lx, mut ly, mut hx, mut hy) = (1e9f32, 1e9f32, -1e9f32, -1e9f32);
        for s in segs { lx = lx.min(s.0).min(s.2); hx = hx.max(s.0).max(s.2); ly = ly.min(s.1).min(s.3); hy = hy.max(s.1).max(s.3) }
        let [cx0, cy0, cx1, cy1] = self.clip;
        let (x0, x1) = ((floor(lx) as i32).max(cx0), (floor(hx) as i32 + 1).min(cx1));
        let (y0, y1) = ((floor(ly) as i32).max(cy0), (floor(hy) as i32 + 1).min(cy1));
        if x0 >= x1 || y0 >= y1 { return }
        let w = (x1 - x0) as usize;
        let mut top = y0;
        while top < y1 {
            let rows = (y1 - top).min(64) as usize;
            self.cover.clear();
            self.cover.resize((w + 2) * rows, 0.0);
            for &(ax, ay, bx, by) in segs {
                if ay == by { continue }
                let (dir, ax, ay, bx, by) = if ay < by { (1.0, ax, ay, bx, by) } else { (-1.0, bx, by, ax, ay) };
                let slope = (bx - ax) / (by - ay);
                let (t, b) = (ay.max(top as f32), by.min((top + rows as i32) as f32));
                if t >= b { continue }
                let mut x = ax + (t - ay) * slope;
                let mut y = t;
                for row in floor(t) as i32 - top..rows as i32 {
                    let end = ((top + row + 1) as f32).min(b);
                    let dy = end - y;
                    if dy <= 0.0 { break }
                    let next = x + slope * dy;
                    let lim = |v: f32| (v - x0 as f32).clamp(0.0, w as f32);
                    let (l, r) = if x < next { (lim(x), lim(next)) } else { (lim(next), lim(x)) };
                    let base = row as usize * (w + 2);
                    let d = dy * dir;
                    let (li, ri) = (l as i32, r as i32);
                    if ri <= li || r - l < 1e-4 {
                        let k = (l + r) * 0.5 - li as f32;
                        self.cover[base + li as usize] += d * (1.0 - k);
                        self.cover[base + li as usize + 1] += d * k;
                    } else {
                        // spread over the pixels it crosses
                        let per = d / (r - l);
                        let mut px = l;
                        for i in li..=ri {
                            let e = ((i + 1) as f32).min(r);
                            if e <= px { break }
                            let (part, k) = (per * (e - px), (px + e) * 0.5 - i as f32);
                            self.cover[base + i as usize] += part * (1.0 - k);
                            self.cover[base + i as usize + 1] += part * k;
                            px = e;
                        }
                    }
                    x = next;
                    y = end;
                }
            }
            for row in 0..rows {
                let mut sum = 0.0;
                let at = (top as usize + row) * self.w + x0 as usize;
                for (v, d) in self.cover[row * (w + 2)..][..w].iter().zip(&mut self.px[at..at + w]) {
                    sum += v;
                    let a = (if sum < 0.0 { -sum } else { sum }).min(1.0);
                    if a > 0.004 { mix(d, c, (a * 256.0) as u32) }
                }
            }
            top += rows as i32;
        }
    }
    /// A line through some points, with round ends. gap: draw it as dots that far apart.
    pub fn line(&mut self, pts: &[(f32, f32)], width: f32, c: u32, gap: f32) {
        if self.dry || pts.is_empty() { return }
        let (s, r) = (self.s, width / 2.0);
        if gap > 0.0 {
            let mut left = 0.0;
            for p in pts.windows(2) {
                let (dx, dy) = (p[1].0 - p[0].0, p[1].1 - p[0].1);
                let len = sqrt(dx * dx + dy * dy);
                while left <= len && len > 0.0 { let t = left / len; self.dot(p[0].0 + dx * t, p[0].1 + dy * t, r, c); left += gap }
                left -= len;
            }
            return;
        }
        let mut segs: Vec<Seg> = Vec::with_capacity(pts.len() * 12);
        for p in pts.windows(2) {
            let (dx, dy) = (p[1].0 - p[0].0, p[1].1 - p[0].1);
            let len = sqrt(dx * dx + dy * dy);
            if len < 0.01 { continue }
            let (nx, ny) = (-dy / len * r, dx / len * r);
            let q = [(p[0].0 + nx, p[0].1 + ny), (p[0].0 - nx, p[0].1 - ny), (p[1].0 - nx, p[1].1 - ny), (p[1].0 + nx, p[1].1 + ny)];
            for i in 0..4 { let (a, b) = (q[i], q[(i + 1) % 4]); segs.push((a.0 * s, a.1 * s, b.0 * s, b.1 * s)) }
        }
        self.outline(&segs, c);
        for (i, p) in pts.iter().enumerate() { if i == 0 || i + 1 == pts.len() { self.dot(p.0, p.1, r, c) } }
    }
    pub fn dot(&mut self, x: f32, y: f32, r: f32, c: u32) { self.round(Rect { x: x - r, y: y - r, w: r * 2.0, h: r * 2.0 }, r, c) }
    /// A closed shape made of points.
    pub fn shape(&mut self, pts: &[(f32, f32)], c: u32) {
        if self.dry { return }
        let s = self.s;
        let segs: Vec<Seg> = (0..pts.len()).map(|i| { let (a, b) = (pts[i], pts[(i + 1) % pts.len()]); (a.0 * s, a.1 * s, b.0 * s, b.1 * s) }).collect();
        self.outline(&segs, c);
    }
    /// The outline of a rounded box, solid or dashed.
    pub fn ring(&mut self, r: Rect, rad: f32, t: f32, c: u32, dash: bool) {
        if self.dry { return }
        let r = Rect { x: r.x + t / 2.0, y: r.y + t / 2.0, w: r.w - t, h: r.h - t };
        let rad = (rad - t / 2.0).min(r.w / 2.0).min(r.h / 2.0).max(0.0);
        let mut p: Vec<(f32, f32)> = Vec::with_capacity(44);
        // quarter turns
        const Q: [(f32, f32); 9] = [(1.0, 0.0), (0.981, 0.195), (0.924, 0.383), (0.831, 0.556), (0.707, 0.707), (0.556, 0.831), (0.383, 0.924), (0.195, 0.981), (0.0, 1.0)];
        for (cx, cy, k) in [(r.x + r.w - rad, r.y + r.h - rad, 0), (r.x + rad, r.y + r.h - rad, 1), (r.x + rad, r.y + rad, 2), (r.x + r.w - rad, r.y + rad, 3)] {
            for (a, b) in Q { let (dx, dy) = match k { 0 => (a, b), 1 => (-b, a), 2 => (-a, -b), _ => (b, -a) }; p.push((cx + dx * rad, cy + dy * rad)) }
        }
        p.push(p[0]);
        if !dash { for w in p.windows(2) { self.line(w, t, c, 0.0) } return }
        let (on, off) = (6.0, 5.0);
        let (mut left, mut draw) = (on, true);
        let mut run = vec![p[0]];
        for w in p.windows(2) {
            let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let len = sqrt(dx * dx + dy * dy);
            let mut at = 0.0;
            while len - at > left {
                at += left;
                let q = (w[0].0 + dx * at / len, w[0].1 + dy * at / len);
                if draw { run.push(q); self.line(&run, t, c, 0.0) }
                run.clear();
                run.push(q);
                draw = !draw;
                left = if draw { on } else { off };
            }
            left -= len - at;
            run.push(w[1]);
        }
        if draw { self.line(&run, t, c, 0.0) }
    }

    /// Writes one line with its baseline at y. Returns how far it got.
    pub fn text(&mut self, x: f32, y: f32, size: f32, wt: Weight, lean: bool, c: u32, t: &str) -> f32 {
        let (s, mut at) = (self.s, x);
        let k = size / 1000.0;
        let mut segs: Vec<Seg> = Vec::with_capacity(96);
        for ch in t.chars() {
            let (g, adv) = glyph(ch, wt);
            let left = at;
            at += adv as f32 * k;
            if self.dry || g.is_empty() || at * s < self.clip[0] as f32 - 4.0 || left * s > self.clip[2] as f32 { continue }
            segs.clear();
            let mut p = 1;
            let i16at = |p: &mut usize| { let v = i16::from_le_bytes([g[*p], g[*p + 1]]); *p += 2; v as f32 };
            let steps = if size * s > 60.0 { 7 } else if size * s > 22.0 { 4 } else { 3 };
            for _ in 0..g[0] {
                let n = g[p];
                p += 1;
                let pt = |p: &mut usize| { let (a, b) = (i16at(p), i16at(p)); ((left + (a + if lean { b * 0.18 } else { 0.0 }) * k) * s, (y - b * k) * s) };
                let start = pt(&mut p);
                let mut from = start;
                for _ in 0..n {
                    let curve = g[p] == 1;
                    p += 1;
                    if curve {
                        let (q, to) = (pt(&mut p), pt(&mut p));
                        let mut last = from;
                        for i in 1..=steps {
                            let t = i as f32 / steps as f32;
                            let u = 1.0 - t;
                            let nx = (u * u * from.0 + 2.0 * u * t * q.0 + t * t * to.0, u * u * from.1 + 2.0 * u * t * q.1 + t * t * to.1);
                            segs.push((last.0, last.1, nx.0, nx.1));
                            last = nx;
                        }
                        from = to;
                    } else {
                        let to = pt(&mut p);
                        segs.push((from.0, from.1, to.0, to.1));
                        from = to;
                    }
                }
                segs.push((from.0, from.1, start.0, start.1));
            }
            self.outline(&segs, c);
        }
        at - x
    }
}
/// The outline of a letter and its width, from whichever weight has it.
fn glyph(ch: char, w: Weight) -> (&'static [u8], i16) {
    let u16at = |i: usize| u16::from_le_bytes([TYPE[i], TYPE[i + 1]]) as usize;
    let find = |w: usize, c: u32| -> Option<usize> {
        let b = u32::from_le_bytes([TYPE[w * 4], TYPE[w * 4 + 1], TYPE[w * 4 + 2], TYPE[w * 4 + 3]]) as usize;
        let n = u16at(b);
        let (mut lo, mut hi) = (0, n);
        while lo < hi { let m = (lo + hi) / 2; if (u16at(b + 2 + m * 2) as u32) < c { lo = m + 1 } else { hi = m } }
        if lo < n && u16at(b + 2 + lo * 2) as u32 == c { Some(b + 2 + n * 4 + u16at(b + 2 + n * 2 + lo * 2) * 2) } else { None }
    };
    let c = ch as u32;
    let at = find(w as usize, c).or_else(|| find(0, c)).or_else(|| find(0, '?' as u32)).unwrap();
    (&TYPE[at + 2..], i16::from_le_bytes([TYPE[at], TYPE[at + 1]]))
}
pub fn width(t: &str, size: f32, w: Weight) -> f32 { t.chars().map(|c| glyph(c, w).1 as f32).sum::<f32>() * size / 1000.0 }
/// Breaks text into lines that fit, at spaces where it can.
pub fn wrap(t: &str, size: f32, w: Weight, max: f32) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let (mut start, mut space, mut at) = (0, None, 0.0);
    let k = size / 1000.0;
    let mut since = 0.0; // width after the last space
    for (i, c) in t.char_indices() {
        let a = glyph(c, w).1 as f32 * k;
        if c == '\n' { out.push((start, i)); start = i + 1; space = None; at = 0.0; since = 0.0; continue }
        if at + a > max && i > start && c != ' ' {
            if let Some(s) = space { out.push((start, s)); start = s + 1; at = since } else { out.push((start, i)); start = i; at = 0.0 }
            space = None;
        }
        at += a;
        since += a;
        if c == ' ' { space = Some(i); since = 0.0 }
    }
    out.push((start.min(t.len()), t.len()));
    out
}
