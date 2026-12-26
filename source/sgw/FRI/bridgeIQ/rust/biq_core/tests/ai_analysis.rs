// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::ai_analysis as ai;
use biq_core::bidder::reason_text::bid_from_str;
use biq_core::bidding_systems::get_system;
use biq_core::game::bid_to_str;
use biq_core::models::*;
use serde_json::Value;
use std::path::PathBuf;

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ai_expected.json");
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../bridgeIQ/backend/data")
}

fn py(s: &str) -> String {
    let s = s.replace("\nbiq's ", "\nThe computer's ").replace("biq's", "the computer's");
    match s.strip_prefix("the computer's ") {
        Some(rest) => format!("The computer's {rest}"),
        None => s,
    }
}

fn pv(v: &Value) -> Vec<String> {
    sv(v).iter().map(|x| py(x)).collect()
}

fn sv(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

struct B {
    board: BoardState,
    original: [Vec<Card>; 4],
    ns: String,
    ew: String,
    deal_id: String,
    contract: Option<Contract>,
    tricks: Vec<Trick>,
    rec: Value,
}

fn boards() -> Vec<B> {
    let f = fixture();
    f["boards"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            let hands: Vec<Hand> = sv(&r["hands"]).iter().map(|p| Hand::from_pbn(p).unwrap()).collect();
            let original = [hands[0].cards.clone(), hands[1].cards.clone(), hands[2].cards.clone(), hands[3].cards.clone()];
            let auction: Vec<Bid> = r["auction"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| {
                    let mut b = bid_from_str(c["s"].as_str().unwrap()).unwrap();
                    b.explanation = c["exp"].as_str().unwrap().to_string();
                    b
                })
                .collect();
            let vul = match r["vul_name"].as_str().unwrap() {
                "NS" => Vulnerability::NS,
                "EW" => Vulnerability::EW,
                "Both" => Vulnerability::Both,
                _ => Vulnerability::None,
            };
            let contract = r.get("contract").map(|c| Contract {
                level: c["level"].as_u64().unwrap() as u8,
                suit: c["suit"].as_u64().unwrap() as u8,
                doubled: c["doubled"].as_bool().unwrap(),
                redoubled: c["redoubled"].as_bool().unwrap(),
                declarer: c["declarer"].as_u64().unwrap() as u8,
            });
            let tricks: Vec<Trick> = r
                .get("tricks")
                .map(|t| {
                    t.as_array()
                        .unwrap()
                        .iter()
                        .map(|t| Trick {
                            cards: sv(&t["cards"]).iter().map(|c| Card::from_str(c).unwrap()).collect(),
                            leader: t["leader"].as_u64().unwrap() as u8,
                            winner: Some(t["winner"].as_u64().unwrap() as u8),
                        })
                        .collect()
                })
                .unwrap_or_default();
            let board = BoardState {
                board_number: r["board_number"].as_i64().unwrap(),
                dealer: r["dealer"].as_u64().unwrap() as u8,
                vulnerability: Some(vul),
                hands: [Some(hands[0].clone()), Some(hands[1].clone()), Some(hands[2].clone()), Some(hands[3].clone())],
                auction,
                contract,
                ..Default::default()
            };
            B {
                board,
                original,
                ns: r["ns"].as_str().unwrap().into(),
                ew: r["ew"].as_str().unwrap().into(),
                deal_id: r["deal_id"].as_str().unwrap().into(),
                contract,
                tricks,
                rec: r.clone(),
            }
        })
        .collect()
}

#[test]
fn auction_facts_meanings_legal_calls_system_call() {
    let data = data_dir();
    let sys = data.join("systems");
    for b in boards() {
        let e = &b.rec["expected"];
        let vul = b.board.vul();
        let got = ai::auction_facts(&data, &sys, &b.board.hands, b.board.dealer, vul, &b.board.auction, &b.ns, &b.ew);
        assert_eq!(got, sv(&e["auction_facts"]), "auction_facts {}", b.rec["name"]);
        assert_eq!(ai::public_call_meanings(&b.board.auction, b.board.dealer), sv(&e["public_meanings"]), "meanings");
        for (k, want) in e["legal_calls"].as_array().unwrap().iter().enumerate() {
            let got: Vec<String> = ai::legal_calls(&b.board.auction[..k], b.board.dealer).iter().map(bid_to_str).collect();
            assert_eq!(got, sv(want), "legal_calls after {k} calls, {}", b.rec["name"]);
        }
        for (k, want) in e["system_call"].as_array().unwrap().iter().enumerate() {
            let seat = ((b.board.dealer as usize + k) % 4) as u8;
            let name = if seat_is_ns(seat) { &b.ns } else { &b.ew };
            let (bid, why) = ai::system_call(&data, &sys, name, seat, b.board.hands[seat as usize].as_ref(), b.board.dealer, vul, &b.board.auction[..k]);
            assert_eq!(bid.as_ref().map(bid_to_str), want[0].as_str().map(String::from), "system_call {k}");
            assert_eq!(why, want[1].as_str().unwrap(), "system_call why {k}");
        }
    }
}

#[test]
fn bdl_snapshots_equal() {
    for b in boards() {
        let e = &b.rec["expected"];
        let n = b.board.auction.len();
        let mut mid = b.board.clone();
        mid.auction.truncate(1.max(n / 2));
        mid.contract = None;
        let mut o = ai::SnapOpts { viewer: Some(SOUTH), phase: Some("bidding".into()), dummy_visible: false, deal_id: b.deal_id.clone(), current_seat: Some(SOUTH), include_footer: false, ..Default::default() };
        assert_eq!(ai::bdl_snapshot(&mid, Some(&b.original), &o), e["snap_bidding"].as_str().unwrap(), "snap_bidding {}", b.rec["name"]);
        o.include_footer = true;
        o.current_seat = None;
        assert_eq!(ai::bdl_snapshot(&mid, Some(&b.original), &o), e["snap_bidding_footer"].as_str().unwrap(), "snap_bidding_footer");
        let Some(c) = b.contract else { continue };
        let mut fin = b.board.clone();
        fin.contract = Some(c);
        fin.tricks = b.tricks.clone();
        let o = ai::SnapOpts {
            viewer: None,
            phase: Some("finished".into()),
            dummy_visible: true,
            contract: Some(c),
            result_summary: Some("Result: 8 tricks (=), declarer-side score +110.".into()),
            deal_id: b.deal_id.clone(),
            include_footer: true,
            ..Default::default()
        };
        let got = ai::bdl_snapshot(&fin, Some(&b.original), &o) + "\n";
        assert_eq!(got, e["snap_finished"].as_str().unwrap(), "snap_finished {}", b.rec["name"]);
        let pm = &b.rec["play_mid"];
        let mut part = b.board.clone();
        part.contract = Some(c);
        part.tricks = b.tricks[..pm["tricks"].as_u64().unwrap() as usize].to_vec();
        part.current_trick = Some(Trick { cards: sv(&pm["current"]).iter().map(|c| Card::from_str(c).unwrap()).collect(), leader: pm["leader"].as_u64().unwrap() as u8, winner: None });
        let o = ai::SnapOpts { viewer: Some(SOUTH), phase: Some("play".into()), dummy_visible: true, deal_id: b.deal_id.clone(), current_seat: Some(pm["next"].as_u64().unwrap() as u8), include_footer: true, ..Default::default() };
        assert_eq!(ai::bdl_snapshot(&part, Some(&b.original), &o), e["snap_play"].as_str().unwrap(), "snap_play {}", b.rec["name"]);
        let li = &b.rec["legal_cards_in"];
        let hand: Vec<Card> = sv(&li["hand"]).iter().map(|c| Card::from_str(c).unwrap()).collect();
        let trick: Vec<Card> = sv(&li["trick"]).iter().map(|c| Card::from_str(c).unwrap()).collect();
        let got: Vec<String> = ai::legal_cards(&hand, &trick).iter().map(|c| c.to_str()).collect();
        assert_eq!(got, sv(&e["legal_cards"]), "legal_cards");
    }
}

#[test]
fn hint_texts_equal() {
    let p = &fixture()["pure"];
    assert_eq!(ai::SYSTEM_PROMPT, p["system_prompt"].as_str().unwrap());
    assert_eq!(ai::no_model_text("the model server at http://127.0.0.1:9/v1 is not reachable"), p["no_model"].as_str().unwrap());
    let lb: Vec<String> = ["PASS", "X", "1C", "1D", "1H", "1S", "1NT", "2C"].iter().map(|s| s.to_string()).collect();
    let lc: Vec<String> = ["SA", "SK", "S5"].iter().map(|s| s.to_string()).collect();
    assert_eq!(ai::hint_schema("bidding", &lb), p["hint_schema_bid"]);
    assert_eq!(ai::hint_schema("play", &lc), p["hint_schema_play"]);
    let q = &p["hint_question"];
    assert_eq!(ai::hint_question("bidding", SOUTH, &lb, "1S", "5+ spades and 12 HCP", &["  call #1  N  1C  means: strong".to_string()]), py(q["bid"].as_str().unwrap()));
    assert_eq!(ai::hint_question("bidding", NORTH, &lb, "", "", &[]), py(q["bid_nobiq"].as_str().unwrap()));
    assert_eq!(ai::hint_question("play", EAST, &lc, "SK", "second hand low", &[]), py(q["play"].as_str().unwrap()));
    assert_eq!(ai::hint_question("play", WEST, &lc, "", "", &[]), py(q["play_nobiq"].as_str().unwrap()));
    for c in p["hint_check"].as_array().unwrap() {
        assert_eq!(ai::hint_check(&c["ans"], c["choice"].as_str().unwrap()), pv(&c["errs"]), "hint_check {}", c["ans"]);
    }
    for c in p["render_hint"].as_array().unwrap() {
        assert_eq!(ai::render_hint(&c["ans"], c["phase"].as_str().unwrap(), c["choice"].as_str().unwrap()), py(c["text"].as_str().unwrap()));
    }
    let sys = data_dir().join("systems");
    for (name, want) in p["system_summary"].as_object().unwrap() {
        if let Some(w) = want.as_str() {
            assert_eq!(ai::system_summary(&get_system(&sys, name)), w, "system_summary {name}");
        }
    }
}

#[test]
fn analysis_texts_and_checks_equal() {
    let p = &fixture()["pure"];
    for (k, want) in p["analysis_schema"].as_object().unwrap() {
        let (scope, hc) = k.split_once('/').unwrap();
        assert_eq!(&ai::analysis_schema(scope, hc == "True"), want, "analysis_schema {k}");
    }
    for (k, want) in p["analysis_question"].as_object().unwrap() {
        let mut it = k.split('/');
        let (scope, hc, v) = (it.next().unwrap(), it.next().unwrap(), it.next().unwrap_or(""));
        assert_eq!(ai::analysis_question(scope, hc == "True", v), want.as_str().unwrap(), "analysis_question {k}");
    }
    for r in p["room_verdict"].as_array().unwrap() {
        assert_eq!(ai::room_verdict(r[0].as_i64().unwrap(), r[1].as_i64().unwrap()), r[2].as_str().unwrap(), "room_verdict {r}");
    }
    let rows = p["lost_rows"].as_object().unwrap();
    let mk = |room: &str| -> Vec<biq_core::play::dd_cards::Lost> {
        rows[room]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| biq_core::play::dd_cards::Lost {
                trick: r[0].as_i64().unwrap() as i32,
                seat: seat_from_char(r[1].as_str().unwrap().chars().next().unwrap()).unwrap(),
                card: Card::from_str(r[2].as_str().unwrap()).unwrap(),
                lost: r[3].as_i64().unwrap() as i32,
                step: 0,
                best: vec![],
            })
            .collect()
    };
    let (lo, lc) = (mk("open"), mk("closed"));
    let lost = ai::lost_index(&[("open", Some(&lo[..])), ("closed", Some(&lc[..]))]);
    let decl: Vec<(String, char)> = p["declarers"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_str().unwrap().chars().next().unwrap())).collect();
    for c in p["analysis_checks"].as_array().unwrap() {
        let ans = &p["answers"][c["name"].as_str().unwrap()];
        let d: &[(String, char)] = if c["decl"].as_bool().unwrap() { &decl } else { &[] };
        let got = ai::analysis_check(c["scope"].as_str().unwrap(), c["n_calls"].as_i64().unwrap(), 13, c["verdict"].as_str().unwrap(), if c["lost"].as_bool().unwrap() { Some(&lost) } else { None }, d, ans);
        assert_eq!(got, sv(&c["errs"]), "analysis_check {} {} {} lost={} decl={}", c["name"], c["scope"], c["verdict"], c["lost"], c["decl"]);
    }
    for (n, want) in p["render_analysis"].as_object().unwrap() {
        assert_eq!(ai::render_analysis(&p["answers"][n], None), want.as_str().unwrap(), "render_analysis {n}");
    }
    for (n, want) in p["render_analysis_lost"].as_object().unwrap() {
        assert_eq!(ai::render_analysis(&p["answers"][n], Some(&lost)), want.as_str().unwrap(), "render_analysis_lost {n}");
    }
    let errs = ai::analysis_check("hand", 12, 13, "open room better", Some(&lost), &decl, &p["answers"]["dummy_called_defender_why"]);
    assert!(errs.iter().any(|e| e.contains("calls seat N a defender")), "{errs:?}");
    let text = ai::render_analysis(&p["answers"]["cost_disagrees"], Some(&lost));
    assert!(text.contains("Cost: 1 trick (double-dummy solver)") && !text.contains("5 tricks"), "{text}");
    let r = &p["roles"];
    for row in r["role_of"].as_array().unwrap() {
        let (s_, d_) = (row[0].as_str().unwrap().chars().next().unwrap(), row[1].as_str().unwrap().chars().next().unwrap());
        assert_eq!(ai::role_of(s_, d_), row[2].as_str().unwrap());
        assert_eq!(ai::seat_role_text(s_, d_), r["seat_role_text"].as_array().unwrap().iter().find(|x| x[0] == row[0] && x[1] == row[1]).unwrap()[2].as_str().unwrap());
    }
    let rt = &r["roles_text"];
    assert_eq!(ai::roles_text(&[("Open room", Some('S')), ("Closed room", Some('W'))]), rt["both"].as_str().unwrap());
    assert_eq!(ai::roles_text(&[("Open room", Some('N')), ("Closed room", None)]), rt["open"].as_str().unwrap());
    assert_eq!(ai::roles_text(&[("Open room", None)]), rt["none"].as_str().unwrap());
    let dl = r["dd_fact_line"].as_array().unwrap();
    assert_eq!(ai::dd_fact_line("Open room", 7, 'N', "S5", 1, "S2, S3", Some('S')), dl[0].as_str().unwrap());
    assert_eq!(ai::dd_fact_line("Open room", 9, 'E', "HT", 2, "H3", Some('S')), dl[1].as_str().unwrap());
    assert_eq!(ai::dd_fact_line("Closed room", 3, 'W', "DK", 0, "DA", Some('W')), dl[2].as_str().unwrap());
    assert_eq!(ai::dd_fact_line("Open room", 1, 'S', "C2", 1, "C3", None), dl[3].as_str().unwrap());
    for (n, want) in r["cost_text"].as_array().unwrap().iter().zip([0, 1, 2, 5]) {
        assert_eq!(ai::cost_text(want), n.as_str().unwrap());
    }
    let kps = p["answers"]["right"]["key_points"].clone();
    assert_eq!(ai::render_analysis(&serde_json::json!({"key_points": kps, "takeaway": " Slow down. "}), None), p["render_analysis_noverdict"].as_str().unwrap());
    for c in p["validate"].as_array().unwrap() {
        let schema = ai::analysis_schema(c["scope"].as_str().unwrap(), c["closed"].as_bool().unwrap());
        let mut got = ai::validate(&c["ans"], &schema, "answer");
        got.sort();
        assert_eq!(got, sv(&c["errs"]), "validate {}", c["name"]);
    }
}

#[test]
fn hand_analysis_prompts_equal() {
    let f = fixture();
    let p = &f["pure"];
    let b0 = f["boards"].as_array().unwrap().iter().find(|b| b.get("tricks").is_some()).unwrap();
    let e = &b0["expected"];
    let facts = format!("AUCTION FACTS \u{2014} OPEN ROOM:\n{}\n\n", sv(&e["auction_facts"]).join("\n"));
    let got = ai::hand_analysis_prompt(
        "Open room systems \u{2014} N/S: SAYC, E/W: SAYC.",
        "SIG\n",
        "S (You)",
        " Compare the open-room result.",
        "",
        "CL room reads",
        &facts,
        e["snap_finished"].as_str().unwrap(),
        true,
        "open room better",
        &ai::roles_text(&[("Open room", Some('S')), ("Closed room", Some('W'))]),
    );
    assert_eq!(got, py(p["hand_analysis_prompt"].as_str().unwrap()));
    let got = ai::hand_analysis_prompt("S", "", "South", "", "OPEN reads", "", "", "BDL TEXT\n", false, "", "");
    assert_eq!(got, py(p["hand_analysis_prompt_nc"].as_str().unwrap()));
}
