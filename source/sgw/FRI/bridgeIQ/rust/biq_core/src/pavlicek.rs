// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::models::{Card, Hand};

fn comb(n: u64, k: u64) -> u128 {
    if k > n {
        return 0;
    }
    let k = k.min(n - k);
    let mut r: u128 = 1;
    for i in 0..k {
        r = r * (n - i) as u128 / (i + 1) as u128;
    }
    r
}

fn encode_hand(cards: &[u8], available: &[u8]) -> u128 {
    let mut cs: Vec<u8> = cards.to_vec();
    cs.sort_unstable();
    let mut pos: Vec<u64> = cs.iter().map(|c| available.iter().position(|a| a == c).expect("card not available") as u64).collect();
    pos.sort_unstable();
    pos.iter().enumerate().map(|(i, &p)| comb(p, i as u64 + 1)).sum()
}

fn codes(h: &Hand) -> Vec<u8> {
    let mut v: Vec<u8> = h.cards.iter().map(|c: &Card| c.code52()).collect();
    v.sort_unstable();
    v
}

pub fn deal_to_number(n: &Hand, e: &Hand, s: &Hand) -> u128 {
    let (nc, ec, sc) = (codes(n), codes(e), codes(s));
    let mut avail: Vec<u8> = (0..52).collect();
    let n_index = encode_hand(&nc, &avail);
    avail.retain(|c| !nc.contains(c));
    let e_index = encode_hand(&ec, &avail);
    avail.retain(|c| !ec.contains(c));
    let s_index = encode_hand(&sc, &avail);
    n_index * comb(39, 13) * comb(26, 13) + e_index * comb(26, 13) + s_index
}

const BASE72: &[u8; 72] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz!@#$%^&*()";

pub fn format_deal_base72(mut number: u128) -> String {
    if number == 0 {
        return "0".into();
    }
    let mut out = Vec::new();
    while number > 0 {
        out.push(BASE72[(number % 72) as usize]);
        number /= 72;
    }
    out.reverse();
    String::from_utf8(out).unwrap()
}

pub fn deal_id(hands: &[Vec<Card>; 4]) -> String {
    let h = |i: usize| Hand { cards: hands[i].clone() };
    format_deal_base72(deal_to_number(&h(0), &h(1), &h(2)))
}

fn decode_hand(index: u128, available: &[u8]) -> Vec<u8> {
    let n = available.len() as i64;
    let mut positions: Vec<u64> = vec![];
    let mut remaining = index;
    for k in (1..=13i64).rev() {
        let mut p = n - 1;
        while p >= k - 1 {
            let c = comb(p as u64, k as u64);
            if c <= remaining {
                positions.push(p as u64);
                remaining -= c;
                break;
            }
            p -= 1;
        }
    }
    positions.reverse();
    positions.iter().map(|&p| available[p as usize]).collect()
}

pub fn total_deals() -> u128 {
    comb(52, 13) * comb(39, 13) * comb(26, 13)
}

pub fn number_to_deal(number: u128) -> Option<[Vec<Card>; 4]> {
    if number >= total_deals() {
        return None;
    }
    let c26 = comb(26, 13);
    let c39 = comb(39, 13);
    let s_index = number % c26;
    let rem = number / c26;
    let e_index = rem % c39;
    let n_index = rem / c39;
    let mut avail: Vec<u8> = (0..52).collect();
    let n = decode_hand(n_index, &avail);
    avail.retain(|c| !n.contains(c));
    let e = decode_hand(e_index, &avail);
    avail.retain(|c| !e.contains(c));
    let s = decode_hand(s_index, &avail);
    avail.retain(|c| !s.contains(c));
    let to = |v: &[u8]| v.iter().map(|&c| Card::from_code52(c)).collect::<Vec<_>>();
    Some([to(&n), to(&e), to(&s), to(&avail)])
}

fn from_digits(s: &str, alphabet: &[u8], base: u128) -> Option<u128> {
    let mut r: u128 = 0;
    for ch in s.bytes() {
        let v = alphabet.iter().position(|&a| a == ch)? as u128;
        r = r.checked_mul(base)?.checked_add(v)?;
    }
    Some(r)
}

pub fn parse_deal_number(text: &str) -> Option<u128> {
    const BASE62: &[u8; 62] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let cleaned: String = text.chars().filter(|c| *c != '-' && *c != ' ').collect();
    if cleaned.is_empty() {
        return None;
    }
    let ok = |n: Option<u128>| n.filter(|n| *n < total_deals());
    if cleaned.chars().any(|c| "!@#$%^&*()".contains(c)) {
        return ok(from_digits(&cleaned, BASE72, 72));
    }
    ok(from_digits(&cleaned, BASE72, 72))
        .or_else(|| ok(from_digits(&cleaned, BASE62, 62)))
        .or_else(|| u128::from_str_radix(&cleaned.to_lowercase(), 16).ok().filter(|n| *n < total_deals()))
}

#[cfg(test)]
mod decode_tests {
    use super::*;

    #[test]
    fn a_deal_id_decodes_to_the_deal_it_encodes() {
        let hands: [Vec<Card>; 4] = [0..13u8, 13..26, 26..39, 39..52].map(|r| r.map(Card::from_code52).collect());
        let id = deal_id(&hands);
        let n = parse_deal_number(&id).expect("a deal number");
        let back = number_to_deal(n).expect("a deal");
        for i in 0..4 {
            let mut a: Vec<u8> = hands[i].iter().map(|c| c.code52()).collect();
            let mut b: Vec<u8> = back[i].iter().map(|c| c.code52()).collect();
            a.sort_unstable();
            b.sort_unstable();
            assert_eq!(a, b, "hand {i}");
        }
        assert!(number_to_deal(total_deals()).is_none());
    }
}
