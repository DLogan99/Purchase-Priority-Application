//! Today's local date. The standard library has no time zone support and the library only
//! offers UTC, so this asks the C library, as the GTK application asks GLib.

use std::ffi::{c_char, c_int, c_long};

// `struct tm` and `time_t` as defined for 64-bit Linux.
#[repr(C)]
struct Tm {
    second: c_int,
    minute: c_int,
    hour: c_int,
    day: c_int,
    month: c_int,
    year: c_int,
    week_day: c_int,
    year_day: c_int,
    is_dst: c_int,
    utc_offset: c_long,
    zone: *const c_char,
}

extern "C" {
    fn time(out: *mut i64) -> i64;
    fn localtime_r(time: *const i64, out: *mut Tm) -> *mut Tm;
}

pub fn today() -> Result<String, String> {
    let mut tm = std::mem::MaybeUninit::<Tm>::uninit();
    // SAFETY: both pointers are valid, and `tm` is read only after localtime_r filled it in.
    let tm = unsafe {
        let now = time(std::ptr::null_mut());
        if localtime_r(&now, tm.as_mut_ptr()).is_null() {
            return Err("cannot read the local date".into());
        }
        tm.assume_init()
    };
    Ok(format!(
        "{:04}-{:02}-{:02}",
        tm.year + 1900,
        tm.month + 1,
        tm.day
    ))
}
