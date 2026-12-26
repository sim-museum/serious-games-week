// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::reason_text::bid_from_str;
use biq_core::bidder::side_systems::Prefs;
use biq_core::game::*;
use biq_core::models::*;
use biq_core::play::declarer_search as ds;
use serde_json::{json, Value};
use std::io::{BufRead, Write};

fn seat_of(v: &Value) -> Seat {
    v.as_u64().unwrap_or(0) as Seat
}

fn call_str(b: &Bid) -> String {
    bid_to_str(b)
}

fn parse_card(s: &str) -> Option<Card> {
    Card::from_str(s)
}

fn trick_of(v: &Value, trump: Option<Suit>) -> Option<Trick> {
    let leader = seat_of(&v["leader"]);
    let cards: Vec<Card> = v["cards"].as_array()?.iter().filter_map(|c| c.as_str().and_then(parse_card)).collect();
    let winner = if cards.len() == 4 { Some(trick_winner(&cards, leader, trump)) } else { None };
    Some(Trick { cards, leader, winner })
}

fn board_of(r: &Value) -> Result<BoardState, String> {
    let mut b = BoardState { board_number: r["board"].as_i64().unwrap_or(1), dealer: seat_of(&r["dealer"]), ..Default::default() };
    b.vulnerability = Vulnerability::from_value(r["vul"].as_str().unwrap_or("None"));
    if let Some(hs) = r["hands"].as_array() {
        for (i, h) in hs.iter().enumerate().take(4) {
            let s = h.as_str().unwrap_or("");
            b.hands[i] = Some(if s.is_empty() { Hand::default() } else { Hand::from_pbn(s).ok_or("bad hand")? });
        }
    } else if let (Some(h), Some(s)) = (r["hand"].as_str(), r["seat"].as_u64()) {
        b.hands[s as usize] = Some(Hand::from_pbn(h).ok_or("bad hand")?);
    }
    for c in r["auction"].as_array().cloned().unwrap_or_default() {
        b.auction.push(bid_from_str(c.as_str().unwrap_or("P"))?);
    }
    b.contract = determine_contract(&b.auction, b.dealer);
    let trump = b.contract.and_then(|c| if c.suit == NOTRUMP { None } else { Some(c.suit) });
    for t in r["tricks"].as_array().cloned().unwrap_or_default() {
        if let Some(t) = trick_of(&t, trump) {
            if let (Some(w), Some(c)) = (t.winner, b.contract) {
                if seat_is_ns(w) == seat_is_ns(c.declarer) {
                    b.declarer_tricks += 1;
                } else {
                    b.defense_tricks += 1;
                }
            }
            b.tricks.push(t);
        }
    }
    if let Some(t) = trick_of(&r["cur"], trump) {
        if !t.cards.is_empty() {
            b.current_trick = Some(t);
        }
    }
    Ok(b)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (sys, data) = (&a[1], &a[2]);
    ds::set_paths(data, sys);
    let env = Env { sys_dir: sys.into(), data_dir: data.into() };
    let mut st = Settings::default();
    st.apply_process();
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let ans = (|| -> Result<Value, String> {
            let r: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
            match r["cmd"].as_str().unwrap_or("") {
                "set" => {
                    if let Some(s) = r["system"].as_str() {
                        st.prefs = Prefs {
                            native_bidding_system: Some(s.into()),
                            ns_bidding_system: Some(r["ns_system"].as_str().unwrap_or("").into()),
                            ew_bidding_system: Some(r["ew_system"].as_str().unwrap_or("").into()),
                        };
                    }
                    if let Some(b) = r["sim_bidding"].as_bool() {
                        st.sim_bidding = b;
                    }
                    if let Some(b) = r["signalling"].as_bool() {
                        st.signalling = b;
                    }
                    st.apply_process();
                    st.begin_play(&env);
                    if let Some(n) = r["seed"].as_u64() {
                        ds::seed_global(n as u128);
                    }
                    if let Some(t) = r["types"].as_array() {
                        let t: Vec<String> = t.iter().map(|x| x.as_str().unwrap_or("biq").to_string()).collect();
                        biq_core::play::learned_infer::set_seat_types(Some(&t));
                    }
                    Ok(json!({"ok": true}))
                }
                "call" => {
                    if let Some(n) = r["seed"].as_u64() {
                        ds::seed_global(n as u128);
                    }
                    let b = board_of(&r)?;
                    st.begin_auction(&env);
                    let (bid, who) = computer_call(&env, &st, &b, seat_of(&r["seat"]));
                    Ok(json!({"call": call_str(&bid), "alert": bid.alert, "why": if bid.explanation.is_empty() { bid.rule_reason.clone() } else { bid.explanation.clone() }, "rule": bid.rule_reason, "who": who}))
                }
                "card" => {
                    if let Some(n) = r["seed"].as_u64() {
                        ds::seed_global(n as u128);
                    }
                    let b = board_of(&r)?;
                    st.begin_play(&env);
                    match computer_card(&env, &st, &b, seat_of(&r["seat"])) {
                        Some(c) => Ok(json!({"card": c.to_str()})),
                        None => Err("no card".into()),
                    }
                }
                other => Err(format!("unknown cmd {other}")),
            }
        })();
        let v = ans.unwrap_or_else(|e| json!({"error": e}));
        let _ = writeln!(out, "{v}");
        let _ = out.flush();
    }
    exit_clean(0);
}
