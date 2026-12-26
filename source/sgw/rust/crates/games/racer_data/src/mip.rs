// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[derive(Clone, Debug)]
pub struct Rgba {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}

fn u32at(b: &[u8], o: usize) -> u32 {
    if o + 4 > b.len() { 0 } else { u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) }
}
fn tag(b: &[u8], o: usize) -> &[u8] { b.get(o..o + 4).unwrap_or(&[]) }

fn read_cmap(b: &[u8], off: usize, sz: usize) -> Vec<[u8; 4]> {
    (0..sz / 4).filter(|i| off + i * 4 + 3 < b.len()).map(|i| [b[off + i * 4 + 2], b[off + i * 4 + 1], b[off + i * 4], b[off + i * 4 + 3]]).collect()
}

pub fn decode_srb(b: &[u8]) -> Result<Rgba, String> {
    let p = b.windows(4).position(|w| w == b"PIM ").ok_or("no embedded MIP in SRB")?;
    decode_mip(&b[p..])
}

pub fn decode_mip(b: &[u8]) -> Result<Rgba, String> {
    if tag(b, 0) != b"PIM " { return Err("not a MIP".into()); }
    if tag(b, 12) != b"DHPM" { return Err("no MPHD".into()); }
    let mp = 24usize;
    let mtype = *b.get(mp).ok_or("short")? as i32;
    let (pw, ph) = (u32at(b, mp + 1), u32at(b, mp + 5));
    if pw > 12 || ph > 12 { return Err(format!("odd mip size 2^{pw} x 2^{ph}")); }
    let (w, h) = (1usize << pw, 1usize << ph);
    let mut cmap: Vec<[u8; 4]> = Vec::new();
    let mut bmaps: Vec<(usize, usize)> = Vec::new();
    let mut o = 12usize;
    while o + 12 <= b.len() {
        let t = tag(b, o);
        let sz = u32at(b, o + 8) as usize;
        let data = o + 12;
        if t == b"PAMC" { cmap = read_cmap(b, data, sz); } else if t == b"PAMB" { bmaps.push((data, sz)); }
        o = data + sz;
        o += (4 - o % 4) % 4;
    }
    let &(b0, bsz) = bmaps.first().ok_or("no BMAP")?;
    let (mut px_off, mut px_sz) = (0usize, 0usize);
    let mut pal = cmap;
    let mut o = b0;
    let stop = b0 + bsz;
    while o + 12 <= stop {
        let t = tag(b, o);
        let sz = u32at(b, o + 8) as usize;
        let data = o + 12;
        if t == b"ATAD" { px_off = data; px_sz = sz; } else if t == b"PAMC" { pal = read_cmap(b, data, sz); }
        o = data + sz;
        o += (4 - o % 4) % 4;
    }
    if px_off == 0 { return Err("no DATA in first BMAP".into()); }
    let at = |i: usize| -> u8 { b.get(px_off + i).copied().unwrap_or(0) };
    let mut px = vec![0u8; w * h * 4];
    let npal = pal.len();
    let bytesper = px_sz as f64 / (w * h) as f64;
    let mut put = |i: usize, idx: usize| {
        let c = if idx < npal { pal[idx] } else { [0xff, 0x00, 0xff, 0xff] };
        px[i * 4..i * 4 + 4].copy_from_slice(&c);
    };
    if npal > 0 && bytesper <= 0.6 {
        for i in 0..w * h {
            let byte = at(i >> 1);
            put(i, (if i & 1 == 0 { byte & 0x0f } else { byte >> 4 }) as usize);
        }
    } else if npal > 0 && bytesper <= 1.2 {
        for i in 0..w * h { put(i, at(i) as usize); }
    } else {
        let v16 = |i: usize| at(i * 2) as u32 | (at(i * 2 + 1) as u32) << 8;
        for i in 0..w * h {
            let v = v16(i);
            let c = match mtype {
                3 => [(((v >> 11) & 0x1f) * 255 / 31) as u8, (((v >> 5) & 0x3f) * 255 / 63) as u8, ((v & 0x1f) * 255 / 31) as u8, 255],
                4 => [(((v >> 10) & 0x1f) * 255 / 31) as u8, (((v >> 5) & 0x1f) * 255 / 31) as u8, ((v & 0x1f) * 255 / 31) as u8, if v >> 15 == 1 { 255 } else { 0 }],
                _ => [(((v >> 8) & 0xf) * 17) as u8, (((v >> 4) & 0xf) * 17) as u8, ((v & 0xf) * 17) as u8, (((v >> 12) & 0xf) * 17) as u8],
            };
            px[i * 4..i * 4 + 4].copy_from_slice(&c);
        }
    }
    Ok(Rgba { w: w as u32, h: h as u32, px })
}

pub fn alpha_bleed(t: &mut Rgba) {
    let (w, h) = (t.w as usize, t.h as usize);
    for _ in 0..4 {
        let mut changed = false;
        for y in 0..h {
            for x in 0..w {
                let i = 4 * (y * w + x);
                if t.px[i + 3] >= 0x80 { continue; }
                let (mut sr, mut sg, mut sb, mut n) = (0u32, 0u32, 0u32, 0u32);
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        if dx == 0 && dy == 0 { continue; }
                        let (xx, yy) = (x as i32 + dx, y as i32 + dy);
                        if xx < 0 || yy < 0 || xx >= w as i32 || yy >= h as i32 { continue; }
                        let j = 4 * (yy as usize * w + xx as usize);
                        if t.px[j + 3] < 0x80 { continue; }
                        sr += t.px[j] as u32; sg += t.px[j + 1] as u32; sb += t.px[j + 2] as u32; n += 1;
                    }
                }
                if n > 0 {
                    t.px[i] = (sr / n) as u8; t.px[i + 1] = (sg / n) as u8; t.px[i + 2] = (sb / n) as u8; t.px[i + 3] = 1;
                    changed = true;
                }
            }
        }
        if !changed { break; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_garbage() {
        assert!(decode_mip(b"nope").is_err());
        assert!(decode_srb(b"no pim here").is_err());
    }
    #[test]
    fn bleed_fills_transparent_neighbours() {
        let mut t = Rgba { w: 2, h: 1, px: vec![200, 100, 50, 255, 0, 0, 0, 0] };
        alpha_bleed(&mut t);
        assert_eq!(&t.px[4..8], &[200, 100, 50, 1]);
    }
}
