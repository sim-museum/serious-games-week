// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::callspec::{self, CallKind, CallSpec, Route};
use biq_core::bidder_base::{evaluate_hand, parse_auction};
use biq_core::bidding_systems::BiddingSystem;
use biq_core::models::*;

pub struct Flow {
    pub puml: Option<String>,
    pub commentary: String,
    pub text: String,
    pub entries: Vec<crate::flowtree::Entry>,
    pub title: String,
    pub generic: bool,
    pub call: Option<Bid>,
}

fn suit_name(s: Suit) -> &'static str {
    ["spades", "hearts", "diamonds", "clubs", "notrump"][s as usize % 5]
}

fn shows_tail(sh: &callspec::Shows, with_lengths: bool) -> String {
    let mut c = format!(". Partner may count on {}-{} HCP", sh.hcp.0, sh.hcp.1);
    if with_lengths && !sh.lengths.is_empty() {
        let parts: Vec<String> = sh.lengths.iter().map(|(su, (lo, hi))| if *hi >= 13 { format!("{lo}+ {}", suit_name(*su)) } else { format!("{lo}-{hi} {}", suit_name(*su)) }).collect();
        c += &format!(", {}", parts.join(", "));
    }
    if !sh.notes.is_empty() {
        c += &format!(" ({})", sh.notes);
    }
    c + "."
}

pub fn chart_text(chart: &[CallSpec], system: &BiddingSystem, route: &Route, title: &str) -> String {
    let ctx = callspec::Ctx { system, state: None };
    let mut chosen_names: Vec<&str> = vec![];
    let mut on_route: Vec<(&str, &Vec<(usize, bool)>, bool)> = vec![];
    for (si, answers, chosen) in route {
        let name = chart[*si].name.as_str();
        on_route.retain(|x| x.0 != name);
        on_route.push((name, answers, *chosen));
        if *chosen {
            chosen_names.push(name);
        }
    }
    let mut out = vec![title.to_string(), String::new(), "Each box asks questions top to bottom; the first whose answers are all yes gives the call.".to_string(), String::new()];
    let mut n = 0;
    for spec in chart.iter().filter(|s| s.active(&ctx) && (s.level == "beginner" || chosen_names.contains(&s.name.as_str()))) {
        n += 1;
        let call_txt = match &spec.call {
            CallKind::Func(_) => spec.name.clone(),
            CallKind::Pass => "Pass".to_string(),
            CallKind::Bid(l, s) => format!("{}{}", l, if *s != NOTRUMP { suit_to_char(*s).to_string() } else { "NT".to_string() }),
        };
        let sh = spec.shows.as_ref().map(|f| f(system));
        let mut leaf = call_txt;
        if let Some(sh) = &sh {
            leaf += &format!("   {}-{} HCP", sh.hcp.0, sh.hcp.1);
            if !sh.notes.is_empty() {
                leaf += &format!("   {}", sh.notes);
            }
        }
        let hit = on_route.iter().find(|x| x.0 == spec.name);
        let chosen = hit.is_some_and(|h| h.2);
        out.push(format!("{} {n}.", if chosen { ">>" } else { "  " }));
        for (k, a) in spec.asks.iter().enumerate() {
            let q = callspec::ask_text(a, system).replace('"', "'");
            let mark = match hit.and_then(|h| h.1.get(k)).map(|x| x.1) {
                Some(true) => "   [you: yes]",
                Some(false) => "   [you: no]",
                None => "",
            };
            for (i, l) in crate::forms::wrap(&q, 74).iter().enumerate() {
                out.push(format!("      {}{l}{}", if i == 0 { "? " } else { "  " }, if i == crate::forms::wrap(&q, 74).len() - 1 { mark } else { "" }));
            }
        }
        out.push(format!("      => {leaf}{}", if chosen { "     <== YOUR CALL" } else { "" }));
        out.push(String::new());
    }
    out.join("\n")
}

pub fn chart_entries(chart: &[CallSpec], system: &BiddingSystem, route: &Route) -> Vec<crate::flowtree::Entry> {
    let ctx = callspec::Ctx { system, state: None };
    let mut chosen_names: Vec<&str> = vec![];
    let mut on_route: Vec<(&str, &Vec<(usize, bool)>, bool)> = vec![];
    for (si, answers, chosen) in route {
        let name = chart[*si].name.as_str();
        on_route.retain(|x| x.0 != name);
        on_route.push((name, answers, *chosen));
        if *chosen {
            chosen_names.push(name);
        }
    }
    let mut out = vec![];
    for spec in chart.iter().filter(|s| s.active(&ctx) && (s.level == "beginner" || chosen_names.contains(&s.name.as_str()))) {
        let call_txt = match &spec.call {
            CallKind::Func(_) => spec.name.clone(),
            CallKind::Pass => "Pass".to_string(),
            CallKind::Bid(l, s) => format!("{}{}", l, if *s != NOTRUMP { suit_to_char(*s).to_string() } else { "NT".to_string() }),
        };
        let mut leaf = call_txt;
        if let Some(sh) = spec.shows.as_ref().map(|f| f(system)) {
            leaf += &format!("   {}-{} HCP", sh.hcp.0, sh.hcp.1);
            if !sh.notes.is_empty() {
                leaf += &format!("   {}", sh.notes);
            }
        }
        let hit = on_route.iter().find(|x| x.0 == spec.name);
        let lines = spec.asks.iter().enumerate().map(|(k, a)| {
            let q = callspec::ask_text(a, system).replace('"', "'");
            (q, hit.and_then(|h| h.1.get(k)).map(|x| x.1 as i8).unwrap_or(-1))
        }).collect();
        out.push(crate::flowtree::Entry { chosen: hit.is_some_and(|h| h.2), lines, leaf });
    }
    out
}

fn finish(chart: &[CallSpec], system: &BiddingSystem, route: &Route, title: &str, commentary: String, call: Option<Bid>) -> Flow {
    Flow { puml: Some(callspec::plantuml(chart, system, Some(route), "beginner", title)), text: chart_text(chart, system, route, title), commentary, entries: chart_entries(chart, system, route), title: title.to_string(), generic: false, call }
}

pub fn flowchart_for(board: &BoardState, seat: Seat, system: &BiddingSystem) -> Result<Flow, String> {
    let Some(hand) = board.hand(seat) else {
        return Ok(Flow { puml: None, commentary: "Need a hand to render a flowchart.".into(), text: String::new(), entries: vec![], title: String::new(), generic: false, call: None });
    };
    let e = evaluate_hand(hand);
    let auction = &board.auction;
    let all_pass = auction.iter().all(|b| b.is_pass);
    let vul = board.vul();
    let sys_name = biq_core::bidding_systems::display_name(&system.name);
    let state = parse_auction(seat, board.dealer, auction, vul);
    if all_pass && system.strong_open_call == "1C" {
        let chart = callspec::precision_openings();
        let route = callspec::walk(&chart, &e, system, Some(&state), "advanced")?;
        let title = format!("Deciding on an Opening Bid ({sys_name})");
        let mut commentary = String::new();
        if let Some((i, made)) = callspec::choose(&chart, &e, system, Some(&state))? {
            commentary = if made.explanation.is_empty() { chart[i].name.clone() } else { made.explanation.clone() };
            if let Some(f) = &chart[i].shows {
                commentary += &shows_tail(&f(system), true);
            }
        }
        let call = callspec::choose(&chart, &e, system, Some(&state)).ok().flatten().map(|(_, b)| b);
        return Ok(finish(&chart, system, &route, &title, commentary, call));
    }
    if !auction.is_empty() {
        if let Some(op) = state.opening_bid.as_ref() {
            let partner_opened = state.opener_seat == Some(seat_partner(seat));
            let quiet = state.partner_bids.len() == 1 && state.rho_bids.iter().all(|b| b.is_pass) && state.my_bids.is_empty();
            if op.level == 1 && op.suit == Some(NOTRUMP) && partner_opened && quiet && biq_core::bidder::nb_l0::_nt_transfers(biq_core::bidder::nb_l0::NtSys::Plain(system), "1NT") {
                let chart = callspec::nt_responses();
                let route = callspec::walk(&chart, &e, system, Some(&state), "advanced")?;
                let title = format!("Answering partner's 1NT ({}-{})", system.one_nt_min_hcp, system.one_nt_max_hcp);
                let commentary = match callspec::choose(&chart, &e, system, Some(&state))? {
                    Some((i, made)) => {
                        if made.explanation.is_empty() {
                            chart[i].name.clone()
                        } else {
                            made.explanation.clone()
                        }
                    }
                    None => String::new(),
                };
                let call = callspec::choose(&chart, &e, system, Some(&state)).ok().flatten().map(|(_, b)| b);
                return Ok(finish(&chart, system, &route, &title, commentary, call));
            }
            if system.strong_open_call == "1C" && op.level == 1 && matches!(op.suit, Some(CLUBS) | Some(DIAMONDS)) && partner_opened && quiet {
                let (chart, ttl) = if op.suit == Some(CLUBS) { (callspec::precision_1c_responses(Some(system)), "Answering partner's strong 1C") } else { (callspec::precision_1d_responses(), "Answering partner's 1D (11-15)") };
                let route = callspec::walk(&chart, &e, system, Some(&state), "advanced")?;
                let mut commentary = String::new();
                if let Some((i, made)) = callspec::choose(&chart, &e, system, Some(&state))? {
                    commentary = if made.explanation.is_empty() { chart[i].name.clone() } else { made.explanation.clone() };
                    if let Some(f) = &chart[i].shows {
                        commentary += &shows_tail(&f(system), false);
                    }
                }
                let call = callspec::choose(&chart, &e, system, Some(&state)).ok().flatten().map(|(_, b)| b);
                return Ok(finish(&chart, system, &route, ttl, commentary, call));
            }
        }
    }
    if all_pass {
        let chart = callspec::standard_openings(Some(system));
        let route = callspec::walk(&chart, &e, system, Some(&state), "advanced")?;
        let title = format!("Deciding on an Opening Bid ({sys_name})");
        let commentary = match callspec::choose(&chart, &e, system, Some(&state))? {
            Some((i, made)) => {
                if made.explanation.is_empty() {
                    chart[i].name.clone()
                } else {
                    made.explanation.clone()
                }
            }
            None => String::new(),
        };
        let call = callspec::choose(&chart, &e, system, Some(&state)).ok().flatten().map(|(_, b)| b);
        return Ok(finish(&chart, system, &route, &title, commentary, call));
    }
    Ok(Flow { puml: None, commentary: String::new(), text: String::new(), entries: vec![], title: String::new(), generic: true, call: None })
}
