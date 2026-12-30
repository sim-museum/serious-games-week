// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cards::{pack, Card};

fn straight_high(mask: u32) -> Option<u32> {
    for top in (4..=12u32).rev() {
        let m = 0x1Fu32 << (top - 4);
        if mask & m == m {
            return Some(top);
        }
    }
    if mask & 0x100F == 0x100F {
        return Some(3);
    }
    None
}

fn top_ranks(mut mask: u32, k: usize, out: &mut [u32; 5]) -> usize {
    let mut n = 0;
    while mask != 0 && n < k {
        let r = 31 - mask.leading_zeros();
        out[n] = r;
        n += 1;
        mask &= !(1 << r);
    }
    n
}

pub fn evaluate(cards: &[Card]) -> u32 {
    let n = cards.len();
    assert!((5..=7).contains(&n), "need 5-7 cards");
    let mut cnt = [0u8; 13];
    let mut suit_mask = [0u32; 4];
    let mut suit_cnt = [0u8; 4];
    for c in cards {
        cnt[c.rank() as usize] += 1;
        suit_mask[c.suit() as usize] |= 1 << c.rank();
        suit_cnt[c.suit() as usize] += 1;
    }
    let mut all_mask = 0u32;
    for r in 0..13 {
        if cnt[r] > 0 {
            all_mask |= 1 << r;
        }
    }
    let mut buf = [0u32; 5];
    let mut flush_mask = 0u32;
    for s in 0..4 {
        if suit_cnt[s] >= 5 {
            flush_mask = suit_mask[s];
        }
    }
    if flush_mask != 0 {
        if let Some(h) = straight_high(flush_mask) {
            return pack(8, &[h]);
        }
    }
    let (mut quad, mut trips, mut pairs) = (None, [0u32; 2], [0u32; 3]);
    let (mut nt, mut np) = (0, 0);
    for r in (0..13u32).rev() {
        match cnt[r as usize] {
            4 => {
                if quad.is_none() {
                    quad = Some(r)
                }
            }
            3 => {
                if nt < 2 {
                    trips[nt] = r;
                    nt += 1
                }
            }
            2 => {
                if np < 3 {
                    pairs[np] = r;
                    np += 1
                }
            }
            _ => {}
        }
    }
    if let Some(q) = quad {
        let k = top_ranks(all_mask & !(1 << q), 1, &mut buf);
        return pack(7, &[&[q][..], &buf[..k]].concat());
    }
    if nt >= 1 && (nt >= 2 || np >= 1) {
        let p = if nt >= 2 { trips[1].max(if np >= 1 { pairs[0] } else { 0 }) } else { pairs[0] };
        return pack(6, &[trips[0], p]);
    }
    if flush_mask != 0 {
        let k = top_ranks(flush_mask, 5, &mut buf);
        return pack(5, &buf[..k]);
    }
    if let Some(h) = straight_high(all_mask) {
        return pack(4, &[h]);
    }
    if nt >= 1 {
        let k = top_ranks(all_mask & !(1 << trips[0]), 2, &mut buf);
        return pack(3, &[&[trips[0]][..], &buf[..k]].concat());
    }
    if np >= 2 {
        let k = top_ranks(all_mask & !(1 << pairs[0]) & !(1 << pairs[1]), 1, &mut buf);
        return pack(2, &[&[pairs[0], pairs[1]][..], &buf[..k]].concat());
    }
    if np == 1 {
        let k = top_ranks(all_mask & !(1 << pairs[0]), 3, &mut buf);
        return pack(1, &[&[pairs[0]][..], &buf[..k]].concat());
    }
    let k = top_ranks(all_mask, 5, &mut buf);
    pack(0, &buf[..k])
}
