//! What a clock on the wall says here.

/// As C knows it: second, minute, hour, day, month from 0, year from 1900, day of the week from Sunday, and more.
#[repr(C, align(8))]
#[derive(Default)]
struct Parts([i32; 16]);

extern "C" {
    fn localtime_r(time: *const i64, to: *mut Parts) -> *mut Parts;
}

/// Year, month and day, day of the week from Sunday, hour and minute, so many seconds after 1970 began.
pub fn local(seconds: u64) -> [i32; 6] {
    let mut p = Parts::default();
    unsafe { localtime_r(&(seconds as i64), &mut p) };
    let p = p.0;
    [p[5] + 1900, p[4] + 1, p[3], p[6], p[2], p[1]]
}
