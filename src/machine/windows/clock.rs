//! What a clock on the wall says here.

/// As C knows it: second, minute, hour, day, month from 0, year from 1900, day of the week from Sunday, and more.
#[repr(C, align(8))]
#[derive(Default)]
struct Parts([i32; 16]);

extern "C" {
    fn _localtime64_s(to: *mut Parts, time: *const i64) -> i32;
}

/// Year, month and day, day of the week from Sunday, hour and minute, so many seconds after 1970 began.
pub fn local(seconds: u64) -> [i32; 6] {
    let mut p = Parts::default();
    unsafe { _localtime64_s(&mut p, &(seconds as i64)) };
    let p = p.0;
    [p[5] + 1900, p[4] + 1, p[3], p[6], p[2], p[1]]
}
