// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub fn f64_to_f16_bits(x: f64) -> u16 {
    let b = x.to_bits();
    let sign = ((b >> 48) & 0x8000) as u16;
    let exp = ((b >> 52) & 0x7ff) as i32;
    let man = b & 0x000f_ffff_ffff_ffff;
    if exp == 0x7ff {
        if man == 0 { return sign | 0x7c00; }
        return sign | 0x7c00 | 0x0200 | ((man >> 42) as u16);
    }
    let e = exp - 1023;
    if e > 15 { return sign | 0x7c00; }
    if e >= -14 {
        let full = man;
        let mut m = (full >> 42) as u32;
        let rem = full & ((1u64 << 42) - 1);
        let half = 1u64 << 41;
        if rem > half || (rem == half && (m & 1) == 1) { m += 1; }
        let mut he = (e + 15) as u32;
        if m == 0x400 { m = 0; he += 1; }
        if he >= 31 { return sign | 0x7c00; }
        return sign | ((he << 10) | m) as u16;
    }
    if e < -25 { return sign; }
    let full = man | (1u64 << 52);
    let shift = (42 + (-14 - e)) as u32;
    let mut m = (full >> shift) as u32;
    let rem = full & ((1u64 << shift) - 1);
    let half = 1u64 << (shift - 1);
    if rem > half || (rem == half && (m & 1) == 1) { m += 1; }
    sign | (m as u16)
}

pub fn f16_bits_to_f64(h: u16) -> f64 {
    let sign = ((h >> 15) as u64) << 63;
    let exp = ((h >> 10) & 0x1f) as i32;
    let man = (h & 0x3ff) as u64;
    if exp == 0x1f {
        return f64::from_bits(sign | 0x7ff0_0000_0000_0000 | (man << 42));
    }
    if exp == 0 {
        if man == 0 { return f64::from_bits(sign); }
        let v = man as f64 * (2.0f64).powi(-24);
        return if sign != 0 { -v } else { v };
    }
    f64::from_bits(sign | (((exp - 15 + 1023) as u64) << 52) | (man << 42))
}
