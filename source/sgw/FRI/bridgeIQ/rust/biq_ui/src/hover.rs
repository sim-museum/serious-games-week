// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bid_descriptions::{Desc, describe_bid};
use biq_core::game::{Env, Game, Settings};
use biq_core::models::*;
use std::sync::atomic::{AtomicBool, Ordering};

static EXPLAIN: AtomicBool = AtomicBool::new(true);
static HCP: AtomicBool = AtomicBool::new(true);
static LEN: AtomicBool = AtomicBool::new(true);

pub fn set_options(explain: bool, hcp: bool, len: bool) {
    EXPLAIN.store(explain, Ordering::Relaxed);
    HCP.store(hcp, Ordering::Relaxed);
    LEN.store(len, Ordering::Relaxed);
}

pub fn explain_on() -> bool {
    EXPLAIN.load(Ordering::Relaxed)
}

pub fn points_text_with(d: &Desc, hcp: bool, len: bool) -> String {
    let p = if hcp { d.points.as_str() } else { "" };
    let l = if len { d.length.as_str() } else { "" };
    match (p.is_empty(), l.is_empty()) {
        (true, true) => String::new(),
        (false, true) => p.to_string(),
        (true, false) => l.to_string(),
        (false, false) => format!("{p}  {l}"),
    }
}

pub fn points_text(d: &Desc) -> String {
    points_text_with(d, HCP.load(Ordering::Relaxed), LEN.load(Ordering::Relaxed))
}

pub fn tip_text(seat: Seat, call: &Bid, d: &Desc, hcp: bool, len: bool) -> String {
    let (name, _) = crate::view::call_text(call);
    let mut t = format!("{}: {}", seat_to_char(seat), name);
    let pts = points_text_with(d, hcp, len);
    if !pts.is_empty() {
        t.push('\n');
        t.push_str(&pts);
    }
    if !d.help.is_empty() {
        t.push('\n');
        t.push_str(&d.help);
    }
    t
}

pub fn auction_tips(g: &Game, env: &Env, settings: &Settings) -> Vec<String> {
    auction_tips_with(g, env, settings, explain_on(), HCP.load(Ordering::Relaxed), LEN.load(Ordering::Relaxed))
}

pub fn auction_tips_with(g: &Game, env: &Env, settings: &Settings, explain: bool, hcp: bool, len: bool) -> Vec<String> {
    tips_of(&g.board.auction, g.board.dealer, env, settings, explain, hcp, len)
}

pub fn tips_of(auction: &[Bid], dealer: Seat, env: &Env, settings: &Settings, explain: bool, hcp: bool, len: bool) -> Vec<String> {
    auction
        .iter()
        .enumerate()
        .map(|(i, b)| {
            if !explain {
                return String::new();
            }
            let seat = ((dealer as usize + i) % 4) as Seat;
            let sys = crate::view::system_of(env, settings, seat);
            let d = describe_bid(b, &auction[..i], seat, dealer, &sys);
            tip_text(seat, b, &d, hcp, len)
        })
        .collect()
}
