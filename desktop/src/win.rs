//! Windows 7 and up. Only calls that Windows 7 already had, or ones it checks for first.
use crate::{draw::Canvas, ui::{App, Ask, Key}, WORDS};
use alloc::{format, string::String, vec, vec::Vec};
use core::{ffi::c_void, ptr::{null, null_mut}};

type H = *mut c_void;
#[repr(C)]
struct Msg { w: H, m: u32, wp: usize, lp: isize, t: u32, x: i32, y: i32, z: u32 }
#[repr(C)]
struct Class { size: u32, style: u32, f: unsafe extern "system" fn(H, u32, usize, isize) -> isize, a: i32, b: i32, inst: H, icon: H, cursor: H, brush: H, menu: *const u16, name: *const u16, small: H }
#[repr(C)]
struct Paint { dc: H, erase: i32, r: [i32; 4], rest: [i32; 12] }
#[repr(C)]
struct Info { size: u32, w: i32, h: i32, planes: u16, bits: u16, rest: [u32; 6] }
#[repr(C)]
struct MinMax { a: [i32; 6], min: [i32; 2], max: [i32; 2] }
#[link(name = "kernel32")]
extern "system" {
    pub fn GetProcessHeap() -> H;
    pub fn HeapAlloc(h: H, f: u32, n: usize) -> *mut u8;
    pub fn HeapReAlloc(h: H, f: u32, p: *mut u8, n: usize) -> *mut u8;
    pub fn HeapFree(h: H, f: u32, p: *mut u8) -> i32;
    fn GetModuleHandleW(n: *const u16) -> H;
    fn LoadLibraryW(n: *const u16) -> H;
    fn GetProcAddress(h: H, n: *const u8) -> Option<unsafe extern "system" fn() -> i32>;
    fn ExitProcess(c: u32) -> !;
    fn Sleep(ms: u32);
    fn VirtualUnlock(p: *const u8, n: usize) -> i32;
    fn GetTickCount() -> u32;
    fn GetEnvironmentVariableW(n: *const u16, b: *mut u16, l: u32) -> u32;
    fn CreateDirectoryW(n: *const u16, s: H) -> i32;
    fn CreateFileW(n: *const u16, a: u32, sh: u32, s: H, d: u32, f: u32, t: H) -> H;
    fn GetFileSize(h: H, hi: *mut u32) -> u32;
    fn ReadFile(h: H, b: *mut u8, n: u32, got: *mut u32, o: H) -> i32;
    fn WriteFile(h: H, b: *const u8, n: u32, got: *mut u32, o: H) -> i32;
    fn CloseHandle(h: H) -> i32;
    fn MoveFileExW(a: *const u16, b: *const u16, f: u32) -> i32;
    fn GlobalAlloc(f: u32, n: usize) -> H;
    fn GlobalLock(h: H) -> *mut u16;
    fn GlobalUnlock(h: H) -> i32;
}
#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(c: *const Class) -> u16;
    fn CreateWindowExW(ex: u32, c: *const u16, t: *const u16, s: u32, x: i32, y: i32, w: i32, h: i32, p: H, m: H, i: H, d: H) -> H;
    fn DefWindowProcW(w: H, m: u32, a: usize, b: isize) -> isize;
    fn PeekMessageW(m: *mut Msg, w: H, a: u32, b: u32, r: u32) -> i32;
    fn TranslateMessage(m: *const Msg) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn WaitMessage() -> i32;
    fn PostQuitMessage(c: i32);
    fn BeginPaint(w: H, p: *mut Paint) -> H;
    fn EndPaint(w: H, p: *const Paint) -> i32;
    fn GetClientRect(w: H, r: *mut [i32; 4]) -> i32;
    fn GetDC(w: H) -> H;
    fn ReleaseDC(w: H, d: H) -> i32;
    fn LoadCursorW(i: H, n: usize) -> H;
    fn SetCursor(c: H) -> H;
    fn LoadIconW(i: H, n: usize) -> H;
    fn GetKeyState(k: i32) -> i16;
    fn SetCapture(w: H) -> H;
    fn ReleaseCapture() -> i32;
    fn MessageBoxW(w: H, t: *const u16, c: *const u16, f: u32) -> i32;
    fn SystemParametersInfoW(a: u32, b: u32, p: *mut i32, f: u32) -> i32;
    fn OpenClipboard(w: H) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn SetClipboardData(f: u32, h: H) -> H;
    fn GetClipboardData(f: u32) -> H;
    fn ShowWindow(w: H, c: i32) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn GetDeviceCaps(d: H, i: i32) -> i32;
    fn SetDIBitsToDevice(d: H, x: i32, y: i32, w: u32, h: u32, sx: i32, sy: i32, a: u32, n: u32, p: *const u32, i: *const Info, u: u32) -> i32;
}
#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(k: usize, n: *const u16, o: u32, s: u32, r: *mut H) -> i32;
    fn RegQueryValueExW(k: H, n: *const u16, r: H, t: *mut u32, d: *mut u32, l: *mut u32) -> i32;
    fn RegCloseKey(k: H) -> i32;
}
#[link(name = "ole32")]
extern "system" {
    fn CoInitialize(p: H) -> i32;
    fn CoCreateInstance(c: *const [u32; 4], o: H, x: u32, i: *const [u32; 4], r: *mut *mut *const usize) -> i32;
}

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
pub fn die(i: &core::panic::PanicInfo) -> ! {
    unsafe { MessageBoxW(null_mut(), wide(&format!("Something went wrong and the app has to close.\n\n{i}")).as_ptr(), wide("Combine Thesaurus").as_ptr(), 0x10); ExitProcess(1) }
}

struct State { app: App, c: Canvas, win: H, dirty: bool, last: u32, voice: *mut *const usize, tried: bool, flush: Option<unsafe extern "system" fn() -> i32>, cursors: [H; 3] }
static mut S: *mut State = null_mut();

fn home() -> Option<String> {
    let mut b = [0u16; 400];
    let n = unsafe { GetEnvironmentVariableW(wide("APPDATA").as_ptr(), b.as_mut_ptr(), 400) } as usize;
    if n == 0 || n >= 400 { None } else { Some(format!("{}\\Combine Thesaurus", String::from_utf16_lossy(&b[..n]))) }
}
fn load() -> String {
    let Some(d) = home() else { return String::new() };
    unsafe {
        let f = CreateFileW(wide(&format!("{d}\\saved.txt")).as_ptr(), 0x8000_0000, 1, null_mut(), 3, 0, null_mut());
        if f as isize == -1 { return String::new() }
        let n = GetFileSize(f, null_mut()).min(20_000_000);
        let (mut b, mut got) = (vec![0u8; n as usize], 0);
        ReadFile(f, b.as_mut_ptr(), n, &mut got, null_mut());
        CloseHandle(f);
        b.truncate(got as usize);
        String::from_utf8_lossy(&b).into_owned()
    }
}
fn save(t: &str) {
    let Some(d) = home() else { return };
    unsafe {
        CreateDirectoryW(wide(&d).as_ptr(), null_mut());
        // written beside the old one, then swapped, so a crash can't leave half a file
        let (new, real) = (wide(&format!("{d}\\saved.new")), wide(&format!("{d}\\saved.txt")));
        let f = CreateFileW(new.as_ptr(), 0x4000_0000, 0, null_mut(), 2, 0, null_mut());
        if f as isize == -1 { return }
        let mut n = 0;
        let ok = WriteFile(f, t.as_ptr(), t.len() as u32, &mut n, null_mut());
        CloseHandle(f);
        if ok != 0 && n as usize == t.len() { MoveFileExW(new.as_ptr(), real.as_ptr(), 1 | 8); }
    }
}
fn dark() -> bool {
    unsafe {
        let (mut k, mut v, mut n) = (null_mut(), 1u32, 4u32);
        if RegOpenKeyExW(0x8000_0001u32 as i32 as isize as usize, wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize").as_ptr(), 0, 1, &mut k) != 0 { return false }
        let r = RegQueryValueExW(k, wide("AppsUseLightTheme").as_ptr(), null_mut(), null_mut(), &mut v, &mut n);
        RegCloseKey(k);
        r == 0 && v == 0
    }
}
impl State {
    /// Windows' own voice. Only loaded the first time you ask for it.
    fn speak(&mut self, t: &str) {
        unsafe {
            if !self.tried {
                self.tried = true;
                CoInitialize(null_mut());
                let class = [0x96749377u32, 0x11D23391, 0xC000E39E, 0x9673794F];
                let face = [0x6C44DF74u32, 0x499272B9, 0x99EFECA1, 0xD422046E];
                CoCreateInstance(&class, null_mut(), 23, &face, &mut self.voice);
            }
            if self.voice.is_null() { return }
            let f: extern "system" fn(*mut *const usize, *const u16, u32, *mut u32) -> i32 = core::mem::transmute(*(*self.voice).add(20));
            f(self.voice, wide(t).as_ptr(), 1 | 2 | 16, null_mut());
        }
    }
    fn serve(&mut self) {
        for a in core::mem::take(&mut self.app.ask) {
            match a {
                Ask::Speak(t) => self.speak(&t),
                Ask::Save(t) => save(&t),
                Ask::Rest => unsafe { VirtualUnlock(WORDS.as_ptr(), WORDS.len()); }, // on pages nobody locked, this just lets them go
                Ask::Copy(t) => unsafe {
                    let w = wide(&t);
                    if OpenClipboard(self.win) == 0 { continue }
                    EmptyClipboard();
                    let h = GlobalAlloc(2, w.len() * 2);
                    let p = GlobalLock(h);
                    if !p.is_null() { p.copy_from_nonoverlapping(w.as_ptr(), w.len()); GlobalUnlock(h); SetClipboardData(13, h); }
                    CloseClipboard();
                },
                Ask::Paste => unsafe {
                    if OpenClipboard(self.win) == 0 { continue }
                    let h = GetClipboardData(13);
                    let p = if h.is_null() { null_mut() } else { GlobalLock(h) };
                    if !p.is_null() {
                        let mut n = 0;
                        while *p.add(n) != 0 && n < 20000 { n += 1 }
                        let t = String::from_utf16_lossy(core::slice::from_raw_parts(p, n));
                        GlobalUnlock(h);
                        self.app.paste(&t);
                    }
                    CloseClipboard();
                },
            }
        }
    }
    /// One picture. Says whether something is still moving.
    fn frame(&mut self) -> bool {
        let now = unsafe { GetTickCount() };
        let dt = (now.wrapping_sub(self.last) as f32 / 1000.0).clamp(0.001, 0.05);
        self.last = now;
        self.dirty = false;
        if self.c.w == 0 { return false }
        let more = self.app.tick(dt);
        self.app.paint(&mut self.c);
        unsafe { let d = GetDC(self.win); self.show(d); ReleaseDC(self.win, d); }
        more
    }
    unsafe fn show(&self, d: H) {
        let (w, h) = (self.c.w as i32, self.c.h as i32);
        if w == 0 { return }
        let i = Info { size: 40, w, h: -h, planes: 1, bits: 32, rest: [0; 6] };
        SetDIBitsToDevice(d, 0, 0, w as u32, h as u32, 0, 0, 0, h as u32, self.c.px.as_ptr(), &i, 0);
    }
}
fn down(k: i32) -> bool { unsafe { GetKeyState(k) < 0 } }

unsafe extern "system" fn events(w: H, m: u32, a: usize, b: isize) -> isize {
    let s = S;
    if s.is_null() { return DefWindowProcW(w, m, a, b) }
    let s = &mut *s;
    let pos = |s: &State| (b as i16 as f32 / s.c.s, (b >> 16) as i16 as f32 / s.c.s);
    let shift = down(16);
    match m {
        0x0002 => { PostQuitMessage(0); return 0 }
        0x000F => { let mut p: Paint = core::mem::zeroed(); let d = BeginPaint(w, &mut p); s.show(d); EndPaint(w, &p); return 0 }
        0x0014 => return 1,
        0x0024 => { let i = &mut *(b as *mut MinMax); i.min = [(400.0 * s.c.s) as i32, (460.0 * s.c.s) as i32]; return 0 }
        0x0005 => {
            // minimised: let go of the picture altogether
            let (cw, ch) = if a == 1 { (0, 0) } else { (b as u16 as usize, (b >> 16) as u16 as usize) };
            s.c.size(cw, ch);
            if cw > 0 { s.app.w = cw as f32 / s.c.s; s.app.h = ch as f32 / s.c.s; s.frame(); s.dirty = true }
            return 0;
        }
        0x0020 if b as u16 == 1 => return 1,
        0x0200 => {
            let (x, y) = pos(s);
            if s.app.drag(y) { s.dirty = true; return 0 }
            SetCursor(s.cursors[if s.app.typing(x, y) { 2 } else if s.app.mouse(x, y) { 1 } else { 0 }]);
            return 0;
        }
        0x0201 => { let (x, y) = pos(s); SetCapture(w); s.app.press(x, y) }
        0x0202 => { ReleaseCapture(); s.app.release(); return 0 }
        0x020A => { s.app.wheel(-((a >> 16) as i16 as f32) * 0.8); }
        0x0100 => {
            let ctrl = down(17) && !down(18);
            let k = match a {
                0x08 => Key::Back, 0x09 => if shift { Key::BackTab } else { Key::Tab }, 0x0D => Key::Enter, 0x1B => Key::Esc, 0x21 => Key::PageUp, 0x22 => Key::PageDown, 0x23 => Key::End, 0x24 => Key::Home,
                0x25 => Key::Left, 0x26 => Key::Up, 0x27 => Key::Right, 0x28 => Key::Down, 0x2E => Key::Del,
                0x41 if ctrl => Key::All, 0x43 if ctrl => Key::Copy, 0x58 if ctrl => Key::Cut, 0x56 if ctrl => { s.app.ask.push(Ask::Paste); s.dirty = true; s.serve(); return 0 }
                _ => return 0,
            };
            s.app.key(k, shift);
        }
        0x0102 => { if let Some(c) = char::from_u32(a as u32).filter(|c| *c >= ' ' && *c != '\u{7f}') { s.app.key(Key::Char(c), false) } }
        0x02A3 | 0x0113 => return 0,
        _ => return DefWindowProcW(w, m, a, b),
    }
    s.dirty = true;
    s.serve();
    0
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    unsafe {
        let inst = GetModuleHandleW(null());
        let d = GetDC(null_mut());
        let scale = (GetDeviceCaps(d, 88) as f32 / 96.0).clamp(1.0, 4.0);
        ReleaseDC(null_mut(), d);
        let icon = LoadIconW(inst, 1);
        let cursors = [LoadCursorW(null_mut(), 32512), LoadCursorW(null_mut(), 32649), LoadCursorW(null_mut(), 32513)];
        let name = wide("CombineThesaurus");
        RegisterClassExW(&Class { size: core::mem::size_of::<Class>() as u32, style: 3, f: events, a: 0, b: 0, inst, icon, cursor: null_mut(), brush: null_mut(), menu: null(), name: name.as_ptr(), small: icon });
        let mut area = [0i32; 4];
        SystemParametersInfoW(0x30, 0, area.as_mut_ptr(), 0);
        let (sw, sh) = (area[2] - area[0], area[3] - area[1]);
        let (w, h) = (((960.0 * scale) as i32).min(sw), ((820.0 * scale) as i32).min(sh));
        let win = CreateWindowExW(0, name.as_ptr(), wide("Combine Thesaurus").as_ptr(), 0x00CF_0000, area[0] + (sw - w) / 2, area[1] + (sh - h) / 2, w, h, null_mut(), null_mut(), inst, null_mut());
        let Some(app) = App::new(WORDS, &load(), dark(), true, GetTickCount()) else { return 1 };
        let mut c = Canvas::new();
        c.s = scale;
        let mut st = State { app, c, win, dirty: true, last: GetTickCount(), voice: null_mut(), tried: false, flush: None, cursors };
        let mut anim = 1i32;
        if SystemParametersInfoW(0x1042, 0, &mut anim, 0) != 0 { st.app.calm = anim == 0 }
        let dwm = LoadLibraryW(wide("dwmapi.dll").as_ptr());
        if !dwm.is_null() { st.flush = GetProcAddress(dwm, c"DwmFlush".as_ptr() as *const u8) }
        let mut r = [0i32; 4];
        GetClientRect(win, &mut r);
        st.c.size(r[2] as usize, r[3] as usize);
        st.app.w = r[2] as f32 / scale;
        st.app.h = r[3] as f32 / scale;
        S = &mut st;
        st.frame();
        ShowWindow(win, 5);
        let mut m: Msg = core::mem::zeroed();
        let mut moving = true;
        loop {
            while PeekMessageW(&mut m, null_mut(), 0, 0, 1) != 0 {
                if m.m == 0x12 { ExitProcess(0) }
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
            if st.dirty || moving {
                moving = st.frame();
                // in step with the monitor where Windows allows it, and never flat out where it doesn't
                let t = GetTickCount();
                if moving && (st.flush.is_none_or(|f| f() != 0) || GetTickCount() == t) { Sleep(6) }
            } else { st.last = GetTickCount(); WaitMessage(); st.last = GetTickCount() }
        }
    }
}
