// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
const RANKS: &[u8; 13] = b"AKQJT98765432";

pub fn parse_pbn(pbn: &str) -> Option<[Vec<u8>; 4]> {
    let (first, rest) = pbn.split_once(':')?;
    let first = "NESW".find(first.trim().chars().next()?.to_ascii_uppercase())?;
    let toks: Vec<&str> = rest.split(' ').collect();
    if toks.len() != 4 {
        return None;
    }
    let mut hands: [Vec<u8>; 4] = Default::default();
    for (i, t) in toks.iter().enumerate() {
        let seat = (first + i) % 4;
        let suits: Vec<&str> = t.split('.').collect();
        if t.is_empty() {
            continue;
        }
        if suits.len() != 4 {
            return None;
        }
        for (su, s) in suits.iter().enumerate() {
            for ch in s.bytes() {
                if ch == b'-' {
                    continue;
                }
                let r = RANKS.iter().position(|&x| x == ch)?;
                hands[seat].push((su * 13 + r) as u8);
            }
        }
    }
    Some(hands)
}

pub fn check_solve_sizes(pbn: &str, leader: i32, k: usize) -> Result<(), String> {
    let Some(h) = parse_pbn(pbn) else { return Ok(()) };
    let k = k.min(3);
    let leader = leader.rem_euclid(4) as usize;
    let m = h[(leader + k) % 4].len();
    for i in 0..4 {
        let seat = (leader + i) % 4;
        let want = if i < k { m.wrapping_sub(1) } else { m };
        if h[seat].len() != want {
            return Err(format!(
                "hands of unequal size (N/E/S/W hold {}/{}/{} /{}, {k} card(s) in the trick led by seat {leader}): libdds would crash",
                h[0].len(), h[1].len(), h[2].len(), h[3].len()
            ));
        }
    }
    Ok(())
}

pub fn check_table_sizes(pbn: &str) -> Result<(), String> {
    let Some(h) = parse_pbn(pbn) else { return Ok(()) };
    if h.iter().any(|x| x.len() != h[0].len()) {
        return Err(format!("hands of unequal size ({}/{}/{}/{}): libdds would crash", h[0].len(), h[1].len(), h[2].len(), h[3].len()));
    }
    Ok(())
}

pub fn is_tiny(h: &[Vec<u8>; 4]) -> bool {
    h.iter().all(|x| x.len() <= 3) && h.iter().any(|x| !x.is_empty())
}

fn beats(trump: i32, led: u8, a: u8, b: u8) -> bool {
    let (sa, sb) = ((a / 13) as i32, (b / 13) as i32);
    if sa == sb {
        return a % 13 < b % 13;
    }
    if sa == trump {
        return true;
    }
    if sb == trump {
        return false;
    }
    let _ = led;
    false
}

fn rec(trump: i32, hands: &mut [Vec<u8>; 4], trick: &mut Vec<(usize, u8)>, next: usize) -> i32 {
    if trick.len() == 4 {
        let led = trick[0].1 / 13;
        let mut best = trick[0];
        for &(s, c) in &trick[1..] {
            if beats(trump, led, c, best.1) {
                best = (s, c);
            }
        }
        let gain = (best.0 % 2 == 0) as i32;
        if hands.iter().all(|h| h.is_empty()) {
            return gain;
        }
        let saved = std::mem::take(trick);
        let v = rec(trump, hands, trick, best.0);
        *trick = saved;
        return gain + v;
    }
    let cards: Vec<u8> = hands[next].clone();
    let legal: Vec<u8> = match trick.first() {
        Some(&(_, lc)) => {
            let f: Vec<u8> = cards.iter().copied().filter(|c| c / 13 == lc / 13).collect();
            if f.is_empty() { cards } else { f }
        }
        None => cards,
    };
    let maximise = next % 2 == 0;
    let mut best = if maximise { i32::MIN } else { i32::MAX };
    for c in legal {
        let pos = hands[next].iter().position(|&x| x == c).unwrap();
        hands[next].remove(pos);
        trick.push((next, c));
        let v = rec(trump, hands, trick, (next + 1) % 4);
        trick.pop();
        hands[next].insert(pos, c);
        best = if maximise { best.max(v) } else { best.min(v) };
    }
    best
}

pub fn solve_sample(trump: i32, leader: usize, cur: &[u8], hands: &[Vec<u8>; 4], solutions: i32) -> Vec<(u8, i32)> {
    let k = cur.len().min(3);
    let mut hands = hands.clone();
    let mut trick: Vec<(usize, u8)> = cur.iter().take(3).enumerate().map(|(i, &c)| ((leader + i) % 4, c)).collect();
    let next = (leader + k) % 4;
    let total = hands[next].len() as i32;
    let mut cards = hands[next].clone();
    cards.sort();
    let legal: Vec<u8> = match trick.first() {
        Some(&(_, lc)) => {
            let f: Vec<u8> = cards.iter().copied().filter(|c| c / 13 == lc / 13).collect();
            if f.is_empty() { cards } else { f }
        }
        None => cards,
    };
    let mut out: Vec<(u8, i32)> = Vec::new();
    for c in legal {
        let pos = hands[next].iter().position(|&x| x == c).unwrap();
        hands[next].remove(pos);
        trick.push((next, c));
        let ns = rec(trump, &mut hands, &mut trick, (next + 1) % 4);
        trick.pop();
        hands[next].insert(pos, c);
        out.push((c, if next % 2 == 0 { ns } else { total - ns }));
    }
    let best = out.iter().map(|x| x.1).max().unwrap_or(0);
    match solutions {
        1 => out.into_iter().filter(|x| x.1 == best).take(1).collect(),
        2 => out.into_iter().filter(|x| x.1 == best).collect(),
        _ => out,
    }
}

pub static TINY: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];

pub fn parse_all_tiny(pbns: &[&str]) -> Option<Vec<[Vec<u8>; 4]>> {
    let mut parsed = Vec::with_capacity(pbns.len());
    for p in pbns {
        let h = parse_pbn(p)?;
        if !is_tiny(&h) {
            return None;
        }
        parsed.push(h);
    }
    if parsed.is_empty() {
        return None;
    }
    Some(parsed)
}

pub fn lib_answer_is_exact(trump: i32, leader: usize, cur: &[u8], h: &[Vec<u8>; 4], solutions: i32, lib: &[(u8, i32)]) -> bool {
    let full = solve_sample(trump, leader, cur, h, 3);
    let best = full.iter().map(|x| x.1).max().unwrap_or(0);
    match solutions {
        3 => {
            let mut a = full.clone();
            let mut b = lib.to_vec();
            a.sort();
            b.sort();
            a == b
        }
        2 => {
            let mut a: Vec<(u8, i32)> = full.into_iter().filter(|x| x.1 == best).collect();
            let mut b = lib.to_vec();
            a.sort();
            b.sort();
            a == b
        }
        _ => !lib.is_empty() && lib.iter().all(|(c, sc)| *sc == best && full.iter().any(|(fc, fs)| fc == c && *fs == best)),
    }
}

pub fn table_tiny(pbn: &str) -> Option<[[i32; 5]; 4]> {
    let h = parse_pbn(pbn)?;
    if !is_tiny(&h) || h.iter().any(|x| x.len() != h[0].len()) {
        return None;
    }
    let m = h[0].len() as i32;
    let mut out = [[0i32; 5]; 4];
    for st in 0..5usize {
        for d in 0..4usize {
            let mut hh = h.clone();
            let mut trick = Vec::new();
            let ns = rec(st as i32, &mut hh, &mut trick, (d + 1) % 4);
            out[d][st] = (if d % 2 == 0 { ns } else { m - ns }) + (13 - m);
        }
    }
    Some(out)
}
