//! Linux. Talks to the display server directly over its socket, so there are no libraries to have or not have.
use crate::{draw::Canvas, ui::{App, Ask, Key}, WORDS};
use alloc::{collections::VecDeque, ffi::CString, format, string::String, vec, vec::Vec};
use core::ffi::{c_char, c_int, c_void, CStr};

extern "C" {
    pub fn malloc(n: usize) -> *mut u8;
    pub fn realloc(p: *mut u8, n: usize) -> *mut u8;
    pub fn free(p: *mut u8);
    fn socket(a: c_int, b: c_int, c: c_int) -> c_int;
    fn connect(f: c_int, a: *const c_void, n: u32) -> c_int;
    fn read(f: c_int, b: *mut u8, n: usize) -> isize;
    fn write(f: c_int, b: *const u8, n: usize) -> isize;
    fn poll(p: *mut Poll, n: u64, t: c_int) -> c_int;
    fn open(p: *const c_char, f: c_int, m: c_int) -> c_int;
    fn close(f: c_int) -> c_int;
    fn getenv(n: *const c_char) -> *const c_char;
    fn mkdir(p: *const c_char, m: u32) -> c_int;
    fn rename(a: *const c_char, b: *const c_char) -> c_int;
    fn access(p: *const c_char, m: c_int) -> c_int;
    fn clock_gettime(c: c_int, t: *mut [i64; 2]) -> c_int;
    fn signal(s: c_int, h: usize) -> usize;
    fn kill(p: c_int, s: c_int) -> c_int;
    fn posix_spawn(pid: *mut c_int, p: *const c_char, a: *const c_void, b: *const c_void, argv: *const *const c_char, env: *const *const c_char) -> c_int;
    fn madvise(p: *const u8, n: usize, a: c_int) -> c_int;
    fn _exit(c: c_int) -> !;
    static environ: *const *const c_char;
}
#[repr(C)]
struct Poll { fd: c_int, want: i16, got: i16 }

fn complain(s: &str) { unsafe { write(2, s.as_ptr(), s.len()); } }
pub fn die(i: &core::panic::PanicInfo) -> ! { complain(&format!("Combine Thesaurus had to close: {i}\n")); unsafe { _exit(1) } }
fn c(s: &str) -> CString { CString::new(s.replace('\0', "")).unwrap() }
fn env(n: &str) -> Option<String> { unsafe { let p = getenv(c(n).as_ptr()); if p.is_null() { None } else { Some(CStr::from_ptr(p).to_string_lossy().into_owned()) } } }
fn file(p: &str) -> Option<Vec<u8>> {
    unsafe {
        let f = open(c(p).as_ptr(), 0, 0);
        if f < 0 { return None }
        let mut o = Vec::new();
        let mut b = [0u8; 4096];
        loop { let n = read(f, b.as_mut_ptr(), 4096); if n <= 0 { break } o.extend_from_slice(&b[..n as usize]) }
        close(f);
        Some(o)
    }
}
fn now() -> f64 { let mut t = [0i64; 2]; unsafe { clock_gettime(1, &mut t); } t[0] as f64 + t[1] as f64 / 1e9 }
fn folder() -> Option<String> { env("XDG_DATA_HOME").filter(|s| s.starts_with('/')).or_else(|| env("HOME").map(|h| format!("{h}/.local/share"))).map(|d| format!("{d}/combine-thesaurus")) }
fn save(t: &str) {
    let Some(d) = folder() else { return };
    unsafe {
        for (i, _) in d.match_indices('/').skip(1) { mkdir(c(&d[..i]).as_ptr(), 0o755); }
        mkdir(c(&d).as_ptr(), 0o755);
        // written beside the old one, then swapped, so a crash can't leave half a file
        let new = c(&format!("{d}/saved.new"));
        let f = open(new.as_ptr(), 0o1101, 0o644);
        if f < 0 { return }
        let mut b = t.as_bytes();
        while !b.is_empty() { let n = write(f, b.as_ptr(), b.len()); if n <= 0 { break } b = &b[n as usize..] }
        close(f);
        if b.is_empty() { rename(new.as_ptr(), c(&format!("{d}/saved.txt")).as_ptr()); }
    }
}
fn dark() -> bool {
    if env("GTK_THEME").is_some_and(|t| t.to_lowercase().contains("dark")) { return true }
    let d = env("XDG_CONFIG_HOME").or_else(|| env("HOME").map(|h| format!("{h}/.config"))).unwrap_or_default();
    ["gtk-4.0", "gtk-3.0"].iter().any(|v| file(&format!("{d}/{v}/settings.ini")).is_some_and(|f| { let t = String::from_utf8_lossy(&f).to_lowercase().replace(' ', ""); t.contains("prefer-dark-theme=1") || t.contains("prefer-dark-theme=true") || t.lines().any(|l| l.starts_with("gtk-theme-name=") && l.contains("dark")) }))
}
/// Whichever speaking program is already installed.
fn voice() -> Option<(String, bool)> {
    let path = env("PATH").unwrap_or_default();
    for (n, daemon) in [("spd-say", true), ("espeak-ng", false), ("espeak", false)] {
        for d in path.split(':') { let p = format!("{d}/{n}"); if unsafe { access(c(&p).as_ptr(), 1) } == 0 { return Some((p, daemon)) } }
    }
    None
}

struct X { fd: c_int, buf: Vec<u8>, at: usize, late: VecDeque<Vec<u8>>, base: u32, next: u32, max: usize, root: u32, depth: u8, kc: (u8, u8), size: (u16, u16) }
fn u16a(b: &[u8], i: usize) -> u16 { u16::from_le_bytes([b[i], b[i + 1]]) }
fn u32a(b: &[u8], i: usize) -> u32 { u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) }
/// A request to the display: a code, a small number, then the rest in whole words.
struct Req(Vec<u8>);
impl Req {
    fn new(op: u8, d: u8) -> Self { Req(vec![op, d, 0, 0]) }
    fn w(mut self, v: u32) -> Self { self.0.extend_from_slice(&v.to_le_bytes()); self }
    fn h(mut self, v: u16) -> Self { self.0.extend_from_slice(&v.to_le_bytes()); self }
    fn b(mut self, v: &[u8]) -> Self { self.0.extend_from_slice(v); self }
    fn done(mut self) -> Vec<u8> { while self.0.len() % 4 > 0 { self.0.push(0) } let n = (self.0.len() / 4) as u16; self.0[2..4].copy_from_slice(&n.to_le_bytes()); self.0 }
}
impl X {
    fn open() -> Result<X, String> {
        let d = env("DISPLAY").filter(|d| !d.is_empty()).ok_or("there’s no display to draw on (DISPLAY isn’t set). On Wayland, install XWayland.")?;
        let (host, num) = d.rsplit_once(':').ok_or("DISPLAY makes no sense")?;
        let num = num.split('.').next().unwrap_or("0");
        if !(host.is_empty() || host == "unix" || host.starts_with('/')) { return Err("it can only draw on this computer’s own display".into()) }
        let real = format!("/tmp/.X11-unix/X{num}");
        let mut fd = -1;
        for name in [format!("\0{real}"), real] {
            unsafe {
                let f = socket(1, 1, 0);
                let mut a = vec![1u8, 0];
                a.extend_from_slice(name.as_bytes());
                if !name.starts_with('\0') { a.push(0) }
                if connect(f, a.as_ptr() as *const c_void, a.len() as u32) == 0 { fd = f; break }
                close(f);
            }
        }
        if fd < 0 { return Err(format!("it couldn’t reach the display {d}")) }
        let mut x = X { fd, buf: Vec::new(), at: 0, late: VecDeque::new(), base: 0, next: 0, max: 65535, root: 0, depth: 24, kc: (8, 255), size: (0, 0) };
        // the pass that says we're allowed in
        let mut pass = (Vec::new(), Vec::new());
        let auth = env("XAUTHORITY").or_else(|| env("HOME").map(|h| format!("{h}/.Xauthority"))).and_then(|p| file(&p)).unwrap_or_default();
        let mut p = 0;
        let be = |p: &mut usize| -> Option<&[u8]> { let n = (*auth.get(*p)? as usize) << 8 | *auth.get(*p + 1)? as usize; let r = auth.get(*p + 2..*p + 2 + n)?; *p += 2 + n; Some(r) };
        while p + 2 < auth.len() {
            p += 2;
            let (Some(_), Some(n), Some(name), Some(data)) = (be(&mut p), be(&mut p), be(&mut p), be(&mut p)) else { break };
            if (n.is_empty() || n == num.as_bytes()) && name == b"MIT-MAGIC-COOKIE-1" { pass = (name.to_vec(), data.to_vec()); break }
        }
        let mut r = vec![b'l', 0, 11, 0, 0, 0];
        r.extend_from_slice(&(pass.0.len() as u16).to_le_bytes());
        r.extend_from_slice(&(pass.1.len() as u16).to_le_bytes());
        r.extend_from_slice(&[0, 0]);
        for s in [&pass.0, &pass.1] { r.extend_from_slice(s); while r.len() % 4 > 0 { r.push(0) } }
        x.send(&r);
        let h = x.take(8);
        let b = x.take(u16a(&h, 6) as usize * 4);
        if h[0] != 1 { return Err(format!("the display said no: {}", String::from_utf8_lossy(&b[..(h[1] as usize).min(b.len())]))) }
        x.base = u32a(&b, 4);
        x.max = u16a(&b, 18) as usize;
        x.kc = (b[26], b[27]);
        let s = 32 + (u16a(&b, 16) as usize).div_ceil(4) * 4 + b[21] as usize * 8;
        x.root = u32a(&b, s);
        x.size = (u16a(&b, s + 20), u16a(&b, s + 22));
        x.depth = b[s + 38];
        if x.depth < 24 { return Err("the display needs to be set to full colour".into()) }
        Ok(x)
    }
    fn gone(&self) -> ! { unsafe { _exit(0) } }
    fn send(&mut self, mut b: &[u8]) { while !b.is_empty() { let n = unsafe { write(self.fd, b.as_ptr(), b.len()) }; if n <= 0 { self.gone() } b = &b[n as usize..] } }
    fn take(&mut self, n: usize) -> Vec<u8> {
        while self.buf.len() - self.at < n {
            if self.at > 0 { self.buf.drain(..self.at); self.at = 0 }
            let old = self.buf.len();
            self.buf.resize(old + (n - old).max(4096), 0);
            let got = unsafe { read(self.fd, self.buf.as_mut_ptr().add(old), self.buf.len() - old) };
            if got <= 0 { self.gone() }
            self.buf.truncate(old + got as usize);
        }
        self.at += n;
        let o = self.buf[self.at - n..self.at].to_vec();
        if self.at == self.buf.len() { self.buf.clear(); self.at = 0; self.buf.shrink_to(8192) }
        o
    }
    fn packet(&mut self) -> Vec<u8> { let mut p = self.take(32); if p[0] == 1 || p[0] & 127 == 35 { let n = u32a(&p, 4) as usize * 4; p.extend(self.take(n)) } p }
    fn ask(&mut self, r: Req) -> Option<Vec<u8>> { let r = r.done(); self.send(&r); loop { let p = self.packet(); match p[0] { 1 => return Some(p), 0 => return None, _ => self.late.push_back(p) } } }
    fn tell(&mut self, r: Req) { let r = r.done(); self.send(&r) }
    fn id(&mut self) -> u32 { self.next += 1; self.base | self.next }
    fn atom(&mut self, n: &str) -> u32 { self.ask(Req::new(16, 0).h(n.len() as u16).h(0).b(n.as_bytes())).map_or(0, |r| u32a(&r, 8)) }
    fn property(&mut self, w: u32, p: u32, t: u32, bits: u8, d: &[u8]) { self.tell(Req::new(18, 0).w(w).w(p).w(t).b(&[bits, 0, 0, 0]).w((d.len() / (bits as usize / 8)) as u32).b(d)) }
    fn ready(&self, ms: c_int) -> bool { if !self.late.is_empty() || self.at < self.buf.len() { return true } let mut p = Poll { fd: self.fd, want: 1, got: 0 }; unsafe { poll(&mut p, 1, ms) > 0 } }
}

/// What a key types, given its symbol number.
fn typed(k: u32) -> Option<char> {
    match k {
        0x20..=0x7e | 0xa0..=0xff => char::from_u32(k),
        0x0100_0000..=0x0110_ffff => char::from_u32(k - 0x0100_0000),
        0xffaa..=0xffaf | 0xffb0..=0xffb9 => char::from_u32(k - 0xff80),
        0x0ad0 => Some('‘'), 0x0ad1 => Some('’'), 0x0ad2 => Some('“'), 0x0ad3 => Some('”'), 0x0aa9 => Some('—'), 0x0aaa => Some('–'), 0x20ac => Some('€'), 0x13bc => Some('Œ'), 0x13bd => Some('œ'),
        _ => None,
    }
}
/// é and friends, from an accent key and then a letter.
fn accent(dead: u32, c: char) -> char {
    let (from, to) = match dead { 0xfe50 => ("aeiouAEIOU", "àèìòùÀÈÌÒÙ"), 0xfe51 => ("aeiouyAEIOUY", "áéíóúýÁÉÍÓÚÝ"), 0xfe52 => ("aeiouAEIOU", "âêîôûÂÊÎÔÛ"), 0xfe53 => ("anoANO", "ãñõÃÑÕ"), 0xfe57 => ("aeiouyAEIOU", "äëïöüÿÄËÏÖÜ"), 0xfe5b => ("cC", "çÇ"), _ => ("", "") };
    from.chars().position(|f| f == c).and_then(|i| to.chars().nth(i)).unwrap_or(c)
}

#[no_mangle]
pub extern "C" fn main(_n: c_int, _a: *const *const c_char) -> c_int {
    let mut x = match X::open() { Ok(x) => x, Err(e) => { complain(&format!("Combine Thesaurus can’t open: {e}\n")); return 1 } };
    unsafe { signal(17, 1); signal(13, 1); } // finished voices tidy themselves up
    // how big things should be
    let root = x.root;
    let dpi = x.ask(Req::new(20, 0).w(root).w(23).w(31).w(0).w(16384)).and_then(|r| { let n = u32a(&r, 16) as usize; String::from_utf8_lossy(&r[32..32 + n.min(r.len() - 32)]).lines().find_map(|l| l.strip_prefix("Xft.dpi:").and_then(|v| v.trim().parse::<f32>().ok())) });
    let scale = (env("GDK_SCALE").and_then(|s| s.parse::<f32>().ok()).unwrap_or(1.0)).max(dpi.unwrap_or(96.0) / 96.0).clamp(1.0, 4.0);
    let (mut w, mut h) = (((960.0 * scale) as u16).min(x.size.0), ((820.0 * scale) as u16).min(x.size.1.saturating_sub(60)).max(300));
    let [protocols, delete, name, utf8, clip, targets, sel, icon, pid] = ["WM_PROTOCOLS", "WM_DELETE_WINDOW", "_NET_WM_NAME", "UTF8_STRING", "CLIPBOARD", "TARGETS", "COMBINE_PASTE", "_NET_WM_ICON", "WM_CLIENT_MACHINE"].map(|n| x.atom(n));
    let _ = pid;
    let win = x.id();
    let gc = x.id();
    let at = ((x.size.0 - w) / 2, (x.size.1 - h) / 2);
    let mask = 1 | 4 | 8 | 64 | 0x8000 | 0x20000; // keys, buttons, movement, showing, resizing
    x.tell(Req::new(1, 0).w(win).w(root).h(at.0).h(at.1).h(w).h(h).h(0).h(1).w(0).w(1 << 11).w(mask));
    x.tell(Req::new(55, 0).w(gc).w(win).w(0));
    x.property(win, 39, 31, 8, b"Combine Thesaurus");
    x.property(win, name, utf8, 8, b"Combine Thesaurus");
    x.property(win, 67, 31, 8, b"combine-thesaurus\0Combine Thesaurus\0");
    x.property(win, protocols, 4, 32, &delete.to_le_bytes());
    let mut hints = vec![0u8; 72];
    hints[0] = 16;
    hints[20..24].copy_from_slice(&((400.0 * scale) as u32).to_le_bytes());
    hints[24..28].copy_from_slice(&((460.0 * scale) as u32).to_le_bytes());
    x.property(win, 40, 41, 32, &hints);
    {
        // the icon, drawn on the spot
        let mut c = Canvas::new();
        c.s = 48.0 / 108.0;
        c.size(48, 48);
        crate::x11::icon_art(&mut c);
        let mut d = Vec::with_capacity(8 + 48 * 48 * 4);
        for v in [48u32, 48].iter().chain(c.px.iter()) { d.extend_from_slice(&(if *v == 48 { 48 } else if *v == 0 { 0 } else { *v | 0xff00_0000 }).to_le_bytes()) }
        x.property(win, icon, 6, 32, &d);
    }
    // arrow, hand, text bar
    let font = x.id();
    x.tell(Req::new(45, 0).w(font).h(6).h(0).b(b"cursor"));
    let cursors = [68u16, 60, 152].map(|g| { let id = x.id(); x.tell(Req::new(94, 0).w(id).w(font).w(font).h(g).h(g + 1).h(0).h(0).h(0).h(65535).h(65535).h(65535)); id });
    let mut shown = 9;
    let count = x.kc.1 - x.kc.0 + 1;
    let first = x.kc.0;
    let keys = |x: &mut X| x.ask(Req::new(101, 0).b(&[first, count, 0, 0])).unwrap_or_else(|| vec![0; 32]);
    let mut map = keys(&mut x);
    x.tell(Req::new(8, 0).w(win));

    let speaker = voice();
    let saved = folder().and_then(|d| file(&format!("{d}/saved.txt"))).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let Some(mut app) = App::new(WORDS, &saved, dark(), speaker.is_some(), (now() * 1000.0) as u32) else { return 1 };
    let mut cv = Canvas::new();
    cv.s = scale;
    let (mut last, mut moving, mut dirty, mut seen) = (now(), true, true, false);
    let (mut copied, mut speaking, mut dead) = (String::new(), 0, 0u32);
    loop {
        while x.ready(if moving || dirty { 0 } else { -1 }) {
            let e = match x.late.pop_front() { Some(e) => e, None => x.packet() };
            let (px, py) = (u16a(&e, 24) as i16 as f32 / scale, u16a(&e, 26) as i16 as f32 / scale);
            let state = u16a(&e, 28);
            match e[0] & 127 {
                12 => { seen = true; dirty = true }
                22 => { let (nw, nh) = (u16a(&e, 20), u16a(&e, 22)); if (nw, nh) != (w, h) { w = nw; h = nh; dirty = true } }
                2 => {
                    let per = map[1] as usize;
                    let sym = |i: usize| { let o = 32 + ((e[1] - first) as usize * per + i) * 4; if i < per && o + 4 <= map.len() { u32a(&map, o) } else { 0 } };
                    let (shift, caps, ctrl, alt3) = (state & 1 != 0, state & 2 != 0, state & 4 != 0, state & 0x80 != 0);
                    let group = if state >> 13 & 3 > 0 { 2 } else { 0 };
                    let base = sym(group);
                    let letter = typed(base).is_some_and(|c| c.is_alphabetic());
                    let up = shift ^ (caps && letter);
                    let mut k = if alt3 { [sym(4 + up as usize), sym(4)].into_iter().find(|k| *k != 0).unwrap_or(base) } else if up { [sym(group + 1), base].into_iter().find(|k| *k != 0).unwrap_or(base) } else { base };
                    // the number pad
                    if state & 0x10 != 0 && (0xff95..=0xff9f).contains(&base) { k = sym(1) }
                    let key = match k {
                        0xff08 => Key::Back, 0xff09 if shift => Key::BackTab, 0xff09 => Key::Tab, 0xfe20 => Key::BackTab, 0xff0d | 0xff8d => Key::Enter, 0xff1b => Key::Esc, 0xffff | 0xff9f => Key::Del,
                        0xff50 | 0xff95 => Key::Home, 0xff51 | 0xff96 => Key::Left, 0xff52 | 0xff97 => Key::Up, 0xff53 | 0xff98 => Key::Right, 0xff54 | 0xff99 => Key::Down, 0xff55 | 0xff9a => Key::PageUp, 0xff56 | 0xff9b => Key::PageDown, 0xff57 | 0xff9c => Key::End,
                        k if ctrl => match typed(k).map(|c| c.to_ascii_lowercase()) { Some('a') => Key::All, Some('c') => Key::Copy, Some('x') => Key::Cut, Some('v') => { app.ask.push(Ask::Paste); Key::Char('\0') } Some('q' | 'w') => return 0, _ => continue },
                        0xfe50..=0xfe5b => { dead = k; continue }
                        k => match typed(k) { Some(c) => { let c = accent(dead, c); dead = 0; Key::Char(c) } None => continue },
                    };
                    if !matches!(key, Key::Char('\0')) { app.key(key, shift) }
                    dirty = true;
                }
                4 => { match e[1] { 1 => app.press(px, py), 4 => app.wheel(-90.0), 5 => app.wheel(90.0), _ => {} } dirty = true }
                5 => app.release(),
                6 => {
                    if app.drag(py) { dirty = true } else {
                        let k = if app.typing(px, py) { 2 } else if app.mouse(px, py) { 1 } else { 0 };
                        if k != shown { shown = k; x.tell(Req::new(2, 0).w(win).w(1 << 14).w(cursors[k])) }
                    }
                }
                33 => if u32a(&e, 12) == delete { return 0 },
                34 => map = keys(&mut x),
                // someone wants what we copied
                30 => {
                    let (time, to, which, want, mut prop) = (u32a(&e, 4), u32a(&e, 12), u32a(&e, 16), u32a(&e, 20), u32a(&e, 24));
                    if prop == 0 { prop = want }
                    if want == targets { let mut d = targets.to_le_bytes().to_vec(); d.extend_from_slice(&utf8.to_le_bytes()); d.extend_from_slice(&31u32.to_le_bytes()); x.property(to, prop, 4, 32, &d) }
                    else if want == utf8 || want == 31 { let n = copied.len().min(200_000); let mut n2 = n; while !copied.is_char_boundary(n2) { n2 -= 1 } x.property(to, prop, want, 8, &copied.as_bytes()[..n2]) }
                    else { prop = 0 }
                    let mut n = vec![31u8, 0, 0, 0];
                    for v in [time, to, which, want, prop, 0, 0] { n.extend_from_slice(&v.to_le_bytes()) }
                    x.tell(Req::new(25, 0).w(to).w(0).b(&n));
                }
                // what we asked to paste
                31 => if u32a(&e, 20) != 0 {
                    if let Some(r) = x.ask(Req::new(20, 1).w(win).w(sel).w(0).w(0).w(5000)) { let n = (u32a(&r, 16) as usize).min(r.len() - 32); app.paste(&String::from_utf8_lossy(&r[32..32 + n])); dirty = true }
                },
                _ => {}
            }
        }
        for a in core::mem::take(&mut app.ask) {
            match a {
                Ask::Save(t) => save(&t),
                Ask::Rest => { let a = (WORDS.as_ptr() as usize + 4095) & !4095; let b = (WORDS.as_ptr() as usize + WORDS.len()) & !4095; unsafe { madvise(a as *const u8, b - a, 4); } }
                Ask::Copy(t) => { copied = t.replace("\r\n", "\n"); x.tell(Req::new(22, 0).w(win).w(clip).w(0)) }
                Ask::Paste => x.tell(Req::new(24, 0).w(win).w(clip).w(utf8).w(sel).w(0)),
                Ask::Speak(t) => if let Some((p, daemon)) = &speaker {
                    let args: Vec<CString> = if *daemon { vec![c("spd-say"), c("-C"), c("-l"), c("en-GB"), c("--"), c(&t)] } else { vec![c("espeak"), c("-v"), c("en-gb"), c("--"), c(&t)] };
                    let run = |a: &[CString]| { let mut v: Vec<*const c_char> = a.iter().map(|s| s.as_ptr()).collect(); v.push(core::ptr::null()); let mut pid = 0; unsafe { posix_spawn(&mut pid, c(p).as_ptr(), core::ptr::null(), core::ptr::null(), v.as_ptr(), environ); } pid };
                    if *daemon { run(&[c("spd-say"), c("-l"), c("en-GB"), c("--"), c(&t)]); let _ = args; } else { if speaking > 0 { unsafe { kill(speaking, 15); } } speaking = run(&args) }
                },
            }
        }
        if !(moving || dirty) { last = now(); continue }
        let t = now();
        let dt = ((t - last) as f32).clamp(0.001, 0.05);
        last = t;
        app.w = w as f32 / scale;
        app.h = h as f32 / scale;
        cv.size(w as usize, h as usize);
        moving = app.tick(dt);
        dirty = false;
        app.paint(&mut cv);
        if seen {
            // sent in strips, because the display only takes so much at once
            let rows = ((x.max * 4 - 24) / (w as usize * 4)).max(1);
            for top in (0..h as usize).step_by(rows) {
                let n = rows.min(h as usize - top);
                let len = (6 + n * w as usize) as u16;
                let mut hd = Req::new(72, 2).w(win).w(gc).h(w).h(n as u16).h(0).h(top as u16).b(&[0, x.depth, 0, 0]).0;
                hd[2..4].copy_from_slice(&len.to_le_bytes());
                x.send(&hd);
                let p = &cv.px[top * w as usize..(top + n) * w as usize];
                let bytes = unsafe { core::slice::from_raw_parts(p.as_ptr() as *const u8, p.len() * 4) };
                x.send(bytes);
            }
        }
        if moving { let spare = 1.0 / 60.0 - (now() - t); if spare > 0.001 { let mut p = Poll { fd: x.fd, want: 1, got: 0 }; unsafe { poll(&mut p, 1, (spare * 1000.0) as c_int); } } }
    }
}
/// Two circles and what grows out of them.
pub fn icon_art(c: &mut Canvas) {
    c.dot(54.0, 54.0, 52.0, 0x23102f);
    c.dot(37.3, 48.0, 27.0, 0xffd21f);
    c.dot(70.7, 48.0, 27.0, 0xff8ab5);
    let mut p = Vec::new();
    for i in 0..=16 { let dy = -21.0 + 42.0 * i as f32 / 16.0; p.push((37.3 + crate::draw::sqrt(729.0 - dy * dy), 48.0 + dy)) }
    for i in (0..=16).rev() { let dy = -21.0 + 42.0 * i as f32 / 16.0; p.push((70.7 - crate::draw::sqrt(729.0 - dy * dy), 48.0 + dy)) }
    c.shape(&p, 0xff7a2a);
    c.line(&[(54.0, 66.0), (54.0, 88.0)], 5.0, 0xff7a2a, 0.0);
    c.dot(54.0, 90.0, 7.0, 0xf6ecff);
}
