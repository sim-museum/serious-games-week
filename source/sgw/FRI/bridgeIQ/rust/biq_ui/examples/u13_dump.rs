// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_ui::u13_lin;
use serde_json::{json, Value};

fn card_s(c: &Card) -> String {
    format!("{}{}", suit_to_char(c.suit), rank_to_char(c.rank))
}

fn bid_s(b: &Bid) -> String {
    if b.is_pass {
        "P".into()
    } else if b.is_double {
        "X".into()
    } else if b.is_redouble {
        "XX".into()
    } else {
        format!("{}{}", b.level, suit_to_char(b.suit.unwrap_or(NOTRUMP)))
    }
}

fn deal_json(d: &u13_lin::LinDeal) -> Value {
    let hands: Vec<Value> = (0..4).map(|s| d.hands[s].as_ref().map(|h| json!(h.iter().map(card_s).collect::<Vec<_>>())).unwrap_or(Value::Null)).collect();
    json!({
        "board": d.board_number,
        "closed": d.closed,
        "dealer": seat_to_char(d.dealer).to_string(),
        "vul": format!("{:?}", d.vul),
        "hands": hands,
        "auction": d.auction.iter().map(bid_s).collect::<Vec<_>>(),
        "tricks": d.tricks.iter().map(|t| json!({"leader": seat_to_char(t.leader).to_string(), "cards": t.cards.iter().map(card_s).collect::<Vec<_>>(), "winner": t.winner.map(|w| seat_to_char(w).to_string())})).collect::<Vec<_>>(),
        "contract": d.contract.map(|c| format!("{}{}{}{}", c.level, suit_to_char(c.suit), if c.redoubled { "XX" } else if c.doubled { "X" } else { "" }, seat_to_char(c.declarer))),
        "declarer": d.declarer.map(|s| seat_to_char(s).to_string()),
        "dt": d.declarer_tricks,
        "ns": d.ns_score,
        "ew": d.ew_score,
    })
}

fn seat_of(c: &str) -> Seat {
    seat_from_char(c.chars().next().unwrap()).unwrap()
}

fn card_of(s: &str) -> Card {
    Card::from_str(s).unwrap()
}

fn bid_of(s: &str) -> Bid {
    match s {
        "P" => biq_core::game::pass(),
        "X" => biq_core::game::double(),
        "XX" => biq_core::game::redouble(),
        _ => {
            let l = s[..1].parse::<i64>().unwrap();
            biq_core::game::level_bid(l, suit_from_char(s.chars().nth(1).unwrap()).unwrap())
        }
    }
}

fn flow(input: &Value) -> Value {
    let env = biq_ui::paths::find_env().expect("env");
    json!(input
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let mut hands: [Option<Hand>; 4] = [None, None, None, None];
            for s in ["N", "E", "S", "W"] {
                hands[seat_of(s) as usize] = Some(Hand { cards: c["hands"][s].as_array().unwrap().iter().map(|x| card_of(x.as_str().unwrap())).collect() });
            }
            let vul = Vulnerability::from_value(c["vul"].as_str().unwrap()).unwrap();
            let board = BoardState { dealer: seat_of(c["dealer"].as_str().unwrap()), vulnerability: Some(vul), hands, auction: c["auction"].as_array().unwrap().iter().map(|b| bid_of(b.as_str().unwrap())).collect(), ..Default::default() };
            let sys = biq_core::bidding_systems::get_system(&env.sys_dir, c["system"].as_str().unwrap());
            let f = biq_ui::u13_flow::flowchart_for(&board, seat_of(c["seat"].as_str().unwrap()), &sys).unwrap();
            json!({"puml": f.puml.unwrap_or_default(), "commentary": f.commentary, "text": f.text})
        })
        .collect::<Vec<_>>())
}

fn sim(input: &Value) -> Value {
    json!(input
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let samples: Vec<[Vec<Card>; 4]> = c["samples"]
                .as_array()
                .unwrap()
                .iter()
                .map(|h| {
                    let mut hands: [Vec<Card>; 4] = Default::default();
                    for s in ["N", "E", "S", "W"] {
                        hands[seat_of(s) as usize] = h[s].as_array().unwrap().iter().map(|x| card_of(x.as_str().unwrap())).collect();
                    }
                    hands
                })
                .collect();
            let names: Vec<String> = c["candidates"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
            let bids: Vec<Bid> = names.iter().map(|n| biq_ui::u13_sim::bid_of(n)).collect();
            let auction: Vec<Bid> = c["auction"].as_array().unwrap().iter().map(|b| bid_of(b.as_str().unwrap())).collect();
            let vul = Vulnerability::from_value(c["vul"].as_str().unwrap()).unwrap();
            let cancel = std::sync::atomic::AtomicBool::new(false);
            let res = biq_ui::u13_sim::run(&samples, seat_of(c["seat"].as_str().unwrap()), seat_of(c["dealer"].as_str().unwrap()), vul, &auction, &bids, &names, &cancel, &mut |_, _| {});
            json!(res.iter().map(|r| json!({"bid": r.bid, "avg_score": r.avg_score, "avg_imp": r.avg_imp, "avg_mp": r.avg_mp, "avg_tricks": r.avg_tricks, "samples": r.samples})).collect::<Vec<_>>())
        })
        .collect::<Vec<_>>())
}

fn imp(input: &Value) -> Value {
    json!(input.as_array().unwrap().iter().map(|d| biq_ui::u13_sim::score_to_imp(d.as_f64().unwrap())).collect::<Vec<_>>())
}

fn mini(input: &Value) -> Value {
    json!(input
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let cards = |k: &str| -> Vec<Card> { c[k].as_array().unwrap().iter().map(|x| card_of(x.as_str().unwrap())).collect() };
            let k = biq_ui::u13_mini::auto_contract(&cards("declarer"), &cards("dummy"), seat_of(c["seat"].as_str().unwrap()));
            format!("{}{}", k.level, suit_to_char(k.suit))
        })
        .collect::<Vec<_>>())
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (cmd, inp, out) = (a[1].as_str(), &a[2], &a[3]);
    let input: Value = serde_json::from_str(&std::fs::read_to_string(inp).unwrap()).unwrap();
    let res = match cmd {
        "lin" => json!(input.as_array().unwrap().iter().map(|t| json!(u13_lin::parse_lin_text(t.as_str().unwrap(), false).iter().map(deal_json).collect::<Vec<_>>())).collect::<Vec<_>>()),
        "flow" => flow(&input),
        "mini" => mini(&input),
        "sim" => sim(&input),
        "imp" => imp(&input),
        _ => panic!("unknown command {cmd}"),
    };
    std::fs::write(out, serde_json::to_string(&res).unwrap()).unwrap();
    biq_core::game::exit_clean(0);
}
