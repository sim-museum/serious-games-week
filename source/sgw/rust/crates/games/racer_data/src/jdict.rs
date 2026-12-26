// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
const SEED: u64 = 0x71e729fd56419c81;
const TUPLE_SEED: u64 = 0x77cfa1eef01bca90;

fn rotl(x: u64, r: u32) -> u64 { x.rotate_left(r) }
fn fmix(mut k: u64) -> u64 {
    k ^= k >> 33; k = k.wrapping_mul(0xff51afd7ed558ccd); k ^= k >> 33; k = k.wrapping_mul(0xc4ceb9fe1a85ec53); k ^= k >> 33; k
}
pub fn murmur3_128(data: &[u8], seed: u32) -> (u64, u64) {
    let n = data.len(); let (mut h1, mut h2) = (seed as u64, seed as u64);
    let (c1, c2) = (0x87c37b91114253d5u64, 0x4cf5ad432745937fu64);
    let nb = n / 16;
    for i in 0..nb {
        let mut k1 = u64::from_le_bytes(data[16 * i..16 * i + 8].try_into().unwrap()); let mut k2 = u64::from_le_bytes(data[16 * i + 8..16 * i + 16].try_into().unwrap());
        k1 = k1.wrapping_mul(c1); k1 = rotl(k1, 31); k1 = k1.wrapping_mul(c2); h1 ^= k1;
        h1 = rotl(h1, 27); h1 = h1.wrapping_add(h2); h1 = h1.wrapping_mul(5).wrapping_add(0x52dce729);
        k2 = k2.wrapping_mul(c2); k2 = rotl(k2, 33); k2 = k2.wrapping_mul(c1); h2 ^= k2;
        h2 = rotl(h2, 31); h2 = h2.wrapping_add(h1); h2 = h2.wrapping_mul(5).wrapping_add(0x38495ab5);
    }
    let t = &data[16 * nb..]; let (mut k1, mut k2) = (0u64, 0u64);
    for i in (8..t.len()).rev() { k2 ^= (t[i] as u64) << (8 * (i - 8)); }
    if t.len() > 8 { k2 = k2.wrapping_mul(c2); k2 = rotl(k2, 33); k2 = k2.wrapping_mul(c1); h2 ^= k2; }
    for i in (0..t.len().min(8)).rev() { k1 ^= (t[i] as u64) << (8 * i); }
    if !t.is_empty() { k1 = k1.wrapping_mul(c1); k1 = rotl(k1, 31); k1 = k1.wrapping_mul(c2); h1 ^= k1; }
    h1 ^= n as u64; h2 ^= n as u64; h1 = h1.wrapping_add(h2); h2 = h2.wrapping_add(h1); h1 = fmix(h1); h2 = fmix(h2); h1 = h1.wrapping_add(h2); h2 = h2.wrapping_add(h1);
    (h1, h2)
}
pub fn hash_str(s: &str) -> u64 { let h = SEED; murmur3_128(s.as_bytes(), h as u32).1.wrapping_add(h) }
fn hash_64_64(n: u64) -> u64 {
    let mut a = n;
    a = (!a).wrapping_add(a << 21); a ^= a >> 24; a = a.wrapping_add(a << 3).wrapping_add(a << 8); a ^= a >> 14;
    a = a.wrapping_add(a << 2).wrapping_add(a << 4); a ^= a >> 28; a = a.wrapping_add(a << 31); a
}
pub fn hash_int(x: i64, h: u64) -> u64 { hash_64_64(x as u64).wrapping_sub(h.wrapping_mul(3)) }
pub fn hash_int2(a: i64, b: i64) -> u64 { hash_int(a, hash_int(b, TUPLE_SEED)) }

pub fn dict_order(hashes: &[u64]) -> Vec<usize> {
    let tablesz = |x: usize| if x < 16 { 16 } else { x.next_power_of_two() };
    let mut sz = 0usize; let mut slots: Vec<Option<usize>> = vec![]; let mut count = 0usize; let mut maxprobe = 0usize;
    for (n, &h) in hashes.iter().enumerate() {
        if sz == 0 { sz = 16; slots = vec![None; sz]; maxprobe = 0; }
        loop {
            let mut idx = (h as usize) & (sz - 1); let mut iter = 0usize;
            let maxallowed = 16usize.max(sz >> 6);
            let mut at = None;
            while iter <= maxprobe.max(0) || iter < maxallowed {
                if slots[idx].is_none() { at = Some(idx); break; }
                idx = (idx + 1) & (sz - 1); iter += 1;
            }
            match at {
                Some(i) => { if iter > maxprobe { maxprobe = iter; } slots[i] = Some(n); break; }
                None => { let newsz = tablesz(if count > 64000 { sz * 2 } else { sz * 4 }); rehash(&mut slots, hashes, newsz, &mut maxprobe); sz = newsz; }
            }
        }
        count += 1;
        if count * 3 > sz * 2 { let newsz = tablesz(if count > 64000 { count * 2 } else { (count * 4).max(4) }); rehash(&mut slots, hashes, newsz, &mut maxprobe); sz = newsz; }
    }
    slots.into_iter().flatten().collect()
}
fn rehash(slots: &mut Vec<Option<usize>>, hashes: &[u64], newsz: usize, maxprobe: &mut usize) {
    let mut ns: Vec<Option<usize>> = vec![None; newsz]; *maxprobe = 0;
    for s in slots.iter().flatten() {
        let i0 = (hashes[*s] as usize) & (newsz - 1); let mut i = i0;
        while ns[i].is_some() { i = (i + 1) & (newsz - 1); }
        let probe = (i + newsz - i0) & (newsz - 1); if probe > *maxprobe { *maxprobe = probe; }
        ns[i] = Some(*s);
    }
    *slots = ns;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hashes_match_julia() {
        assert_eq!(hash_str(""), 0xbd32f78d463d7cfb); assert_eq!(hash_str("a"), 0xfa232f94411b00cd); assert_eq!(hash_str("armco"), 0xa1607b52ee0e7940);
        assert_eq!(hash_str("asphalt"), 0xd2d43531f3898e40);
        assert_eq!(hash_int(7, 0), 0x828a4cc485149963); assert_eq!(hash_int2(3, -4), 0xacef5dcf5cc9e33c);
    }
    #[test]
    fn dict_order_matches_julia() {
        let keys = ["zeta", "alpha", "grass", "asphalt", "armco", "tree", "hay"];
        let hs: Vec<u64> = keys.iter().map(|k| hash_str(k)).collect();
        let o: Vec<&str> = dict_order(&hs).into_iter().map(|i| keys[i]).collect();
        assert_eq!(o, ["grass", "asphalt", "armco", "alpha", "tree", "zeta", "hay"]);
    }
}
