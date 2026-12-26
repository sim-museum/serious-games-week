// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[cfg(unix)]
#[repr(C)]
struct Tm {
    tm_sec: i32,
    tm_min: i32,
    tm_hour: i32,
    tm_mday: i32,
    tm_mon: i32,
    tm_year: i32,
    tm_wday: i32,
    tm_yday: i32,
    tm_isdst: i32,
    tm_gmtoff: i64,
    tm_zone: *const u8,
}

#[cfg(unix)]
unsafe extern "C" {
    fn localtime_r(t: *const i64, out: *mut Tm) -> *mut Tm;
}

pub fn unix_now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

pub fn utc_parts(secs: i64) -> [i32; 6] {
    let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    [y as i32, m as i32, d as i32, (rem / 3600) as i32, (rem % 3600 / 60) as i32, (rem % 60) as i32]
}

pub fn local_parts(secs: i64) -> [i32; 6] {
    #[cfg(unix)]
    {
        let mut tm = Tm { tm_sec: 0, tm_min: 0, tm_hour: 0, tm_mday: 0, tm_mon: 0, tm_year: 0, tm_wday: 0, tm_yday: 0, tm_isdst: 0, tm_gmtoff: 0, tm_zone: std::ptr::null() };
        let r = unsafe { localtime_r(&secs, &mut tm) };
        if !r.is_null() {
            return [tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec];
        }
    }
    #[cfg(windows)]
    {
        #[repr(C)]
        struct WinTm([i32; 9]);
        unsafe extern "C" {
            fn _localtime64_s(tm: *mut WinTm, t: *const i64) -> i32;
        }
        let mut tm = WinTm([0; 9]);
        if unsafe { _localtime64_s(&mut tm, &secs) } == 0 {
            let t = tm.0;
            return [t[5] + 1900, t[4] + 1, t[3], t[2], t[1], t[0]];
        }
    }
    utc_parts(secs)
}

pub fn days_from_civil(y: i32, m: i32, d: i32) -> i64 {
    let (y, m) = (i64::from(y) - i64::from(m <= 2), i64::from(m));
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn weekday(days: i64) -> i32 {
    (days + 4).rem_euclid(7) as i32
}

pub fn utc_offset_min() -> i64 {
    let now = unix_now();
    let [y, mo, d, h, mi, s] = local_parts(now);
    let local = days_from_civil(y, mo, d) * 86400 + i64::from(h) * 3600 + i64::from(mi) * 60 + i64::from(s);
    (local - now).div_euclid(60)
}

pub fn local_now() -> [i32; 6] {
    local_parts(unix_now())
}

#[cfg(test)]
mod civil_tests {
    use super::*;

    #[test]
    fn civil_days_round_trip() {
        for days in [-1000i64, 0, 1, 59, 365, 20000, 20803] {
            let [y, m, d, ..] = utc_parts(days * 86400);
            assert_eq!(days_from_civil(y, m, d), days);
        }
        assert_eq!(weekday(0), 4, "1970-01-01 was a Thursday");
        assert_eq!(weekday(days_from_civil(2026, 12, 16)), 3, "2026-12-16 is a Wednesday");
        assert_eq!(days_from_civil(2026, 12, 32), days_from_civil(2027, 1, 1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_known_days() {
        assert_eq!(utc_parts(0), [1970, 1, 1, 0, 0, 0]);
        assert_eq!(utc_parts(951_782_400), [2000, 2, 29, 0, 0, 0]);
        assert_eq!(utc_parts(1_796_145_999), [2026, 12, 1, 17, 26, 39]);
        assert_eq!(utc_parts(-1), [1969, 12, 31, 23, 59, 59]);
    }

    #[test]
    fn local_differs_from_utc_by_whole_quarter_hours() {
        let t = 1_796_143_599;
        let (l, u) = (local_parts(t), utc_parts(t));
        assert_eq!(l[5], u[5], "{l:?} {u:?}");
        assert_eq!((l[4] - u[4]).rem_euclid(15), 0, "{l:?} {u:?}");
    }
}
