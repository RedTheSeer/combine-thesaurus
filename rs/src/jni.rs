//! The door between Rust and Android. Two functions, bytes in and bytes out.
use crate::{db::Db, mine, pair};
use alloc::{string::String, vec, vec::Vec};
use core::ffi::c_void;

type Env = *mut *const *const c_void;
type Obj = *mut c_void;
macro_rules! call { ($e:expr, $n:expr, fn($($t:ty),*) $(-> $r:ty)?, $($a:expr),*) => {
    core::mem::transmute::<*const c_void, extern "system" fn(Env, $($t),*) $(-> $r)?>(*(*$e).add($n))($e, $($a),*)
} }
unsafe fn read(e: Env, a: Obj) -> Vec<u8> {
    if a.is_null() { return Vec::new() }
    let n = call!(e, 171, fn(Obj) -> i32, a);
    let mut v = vec![0u8; n.max(0) as usize];
    call!(e, 200, fn(Obj, i32, i32, *mut u8), a, 0, n, v.as_mut_ptr());
    v
}
unsafe fn give(e: Env, s: &str) -> Obj {
    let a = call!(e, 176, fn(i32) -> Obj, s.len() as i32);
    if !a.is_null() { call!(e, 208, fn(Obj, i32, i32, *const u8), a, 0, s.len() as i32, s.as_ptr()) }
    a
}
/// # Safety
/// Called by the JVM with a valid environment and a direct buffer that outlives the call.
#[no_mangle]
pub unsafe extern "system" fn Java_app_combine_Engine_pair(e: Env, _c: Obj, buf: Obj, a: Obj, b: Obj, seed: i32, own: Obj) -> Obj {
    let p = call!(e, 230, fn(Obj) -> *const u8, buf);
    let n = call!(e, 231, fn(Obj) -> i64, buf);
    let out = if p.is_null() || n < 16 { String::from("{\"broken\":1}") } else {
        let d = core::slice::from_raw_parts(p, n as usize);
        let (a, b) = (read(e, a), read(e, b));
        match Db::open(d) { Some(db) => {
            let own = mine::read(&db, &String::from_utf8_lossy(&read(e, own)));
            pair::json(&pair::pair(&db.with(&own), &String::from_utf8_lossy(&a), &String::from_utf8_lossy(&b), seed as u32))
        } None => String::from("{\"broken\":1}") }
    };
    give(e, &out)
}
