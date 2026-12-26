// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::ai_analysis as aa;
use biq_core::bidder::reason_text::bid_from_str;
use biq_core::game::{bid_to_str, Settings};
use biq_core::models::*;
use biq_core::play::dd_cards::Lost;
use biq_ui::ai::{self, Ai, Closed, FinishedBoard, HintInput, Outcome};
use biq_ui::fake_llm::{self, test_config, DEAD_URL};
use biq_ui::paths;
use serde_json::{json, Value};
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn sv(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

struct Fx {
    board: BoardState,
    original: [Vec<Card>; 4],
    contract: Contract,
    ns_score: i64,
    declarer_tricks: i64,
}

fn load() -> Fx {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../biq_core/tests/fixtures/ai_expected.json");
    let f: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    let r = f["boards"].as_array().unwrap().iter().find(|b| b.get("tricks").is_some()).unwrap().clone();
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
    let c = &r["contract"];
    let contract = Contract { level: c["level"].as_u64().unwrap() as u8, suit: c["suit"].as_u64().unwrap() as u8, doubled: c["doubled"].as_bool().unwrap(), redoubled: c["redoubled"].as_bool().unwrap(), declarer: c["declarer"].as_u64().unwrap() as u8 };
    let tricks: Vec<Trick> = r["tricks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| Trick { cards: sv(&t["cards"]).iter().map(|c| Card::from_str(c).unwrap()).collect(), leader: t["leader"].as_u64().unwrap() as u8, winner: Some(t["winner"].as_u64().unwrap() as u8) })
        .collect();
    let decl_won = tricks.iter().filter(|t| seat_is_ns(t.winner.unwrap()) == seat_is_ns(contract.declarer)).count() as i64;
    let score = biq_core::scoring::calculate_contract_score(&contract, decl_won as i32, vul.is_vulnerable(contract.declarer)) as i64;
    let ns_score = if seat_is_ns(contract.declarer) { score } else { -score };
    let board = BoardState {
        board_number: r["board_number"].as_i64().unwrap(),
        dealer: r["dealer"].as_u64().unwrap() as u8,
        vulnerability: Some(vul),
        hands: [0, 1, 2, 3].map(|s: usize| Some(hands[s].clone())),
        auction,
        contract: Some(contract),
        tricks,
        declarer_tricks: decl_won,
        ..Default::default()
    };
    Fx { board, original, contract, ns_score, declarer_tricks: decl_won }
}

fn kp(room: &str, who: &str, when: &str, action: &str, cost: &str) -> Value {
    json!({"room": room, "who": who, "when": when, "action": action, "better": "the best card the solver lists", "cost": cost, "why": "it gave a trick away"})
}

fn run_wait(ai_: &Ai, job: ai::Job, secs: u64) -> (Outcome, f64) {
    let (tx, rx) = mpsc::channel();
    let t0 = Instant::now();
    let _h = ai_.run(job, |_| {}, move |o| {
        let _ = tx.send(o);
    });
    let o = rx.recv_timeout(Duration::from_secs(secs)).expect("the run ended");
    (o, t0.elapsed().as_secs_f64())
}

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    if ok {
        println!("ok   {what}");
    } else {
        println!("FAIL {what}");
        fails.push(what.to_string());
    }
}

fn main() {
    biq_ui::testenv::isolate();
    unsafe {
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("BIQ_LOG_DIR", std::env::temp_dir().join(format!("biq_ai_stub_{}", std::process::id())));
    }
    let mut fails: Vec<String> = vec![];
    let env = paths::find_env().expect("engine environment (data folder and libdds)");
    let settings = Settings::default();
    let fx = load();
    let t5 = &fx.board.tricks[4];
    let t6 = &fx.board.tricks[5];
    let (s5, c5) = (t5.leader, t5.cards[0]);
    let (s6, c6) = (t6.leader, t6.cards[0]);
    let lost = vec![Lost { trick: 5, seat: s5, card: c5, lost: 1, step: 16, best: vec![] }];
    let fin = FinishedBoard { board: fx.board.clone(), original: fx.original.clone(), contract: Some(fx.contract), declarer_tricks: fx.declarer_tricks, ns_score: fx.ns_score };
    let closed = Closed {
        auction: fx.board.auction.clone(),
        original: fx.original.clone(),
        tricks: fx.board.tricks.clone(),
        contract: fx.contract,
        declarer_tricks: fx.declarer_tricks,
        ns_score: fx.ns_score - 500,
        ns_system: "SAYC".into(),
        ew_system: "SAYC".into(),
        lost: Some(vec![]),
    };
    let job = |lost: Vec<Lost>| ai::analysis_job(env.clone(), settings.clone(), fin.clone(), Some(lost), Some(closed.clone()));
    let seat_c = |s: Seat| seat_to_char(s).to_string();
    let act = |s: Seat, c: Card| format!("{} played {}", seat_c(s), c.to_str());
    let good_kp = kp("open", &seat_c(s5), "trick 5", &act(s5, c5), "cost 1 trick (the solver lists it)");
    let free_kp = kp("open", &seat_c(s6), "trick 6", &act(s6, c6), "no measurable cost");
    let right = json!({"verdict": "open room better", "key_points": [good_kp.clone(), free_kp.clone()], "takeaway": "Count the tricks before you lead."}).to_string();
    let wrong_verdict = json!({"verdict": "closed room better", "key_points": [good_kp.clone()], "takeaway": "t"}).to_string();
    let other = (s5 + 1) % 4;
    let wrong_seat = json!({"verdict": "open room better", "key_points": [kp("open", &seat_c(other), "trick 5", &act(s5, c5), "cost 1 trick")], "takeaway": "t"}).to_string();
    let not_a_loss = json!({"verdict": "open room better", "key_points": [kp("open", &seat_c(s6), "trick 6", &act(s6, c6), "cost 1 trick")], "takeaway": "t"}).to_string();
    println!("board {}: contract {} by {}, trick 5 lead {} {}, verdict fixed by the scores: {}", fx.board.board_number, fx.contract.to_str(), seat_c(fx.contract.declarer), seat_c(s5), c5.to_str(), aa::room_verdict(fx.ns_score, fx.ns_score - 500));

    let stub = fake_llm::serve(vec![right.clone()], 0);
    let a = Ai::new(test_config(&stub.base_url));
    let (o, dt) = run_wait(&a, job(lost.clone()), 60);
    println!("(a) {:?} in {dt:.2}s", match &o { Outcome::Answer { attempts, .. } => format!("answer after {attempts}"), x => format!("{x:?}") });
    check(matches!(&o, Outcome::Answer { attempts: 1, .. }), "(a) a right answer is accepted at once (1 ask)", &mut fails);
    if let Outcome::Answer { text, .. } = &o {
        check(text.contains("Verdict: open room better") && text.contains(&c5.to_str()) && text.contains("Takeaway: Count the tricks"), "(a) the rendered answer carries verdict, key point and takeaway", &mut fails);
        std::fs::create_dir_all(dirs_out()).ok();
        std::fs::write(dirs_out().join("u4_analysis_text.txt"), text).ok();
    }
    check(stub.chats.load(std::sync::atomic::Ordering::SeqCst) == 1, "(a) exactly one model call", &mut fails);
    let p0 = stub.prompts.lock().unwrap()[0].clone();
    check(p0.contains("Double-dummy solver facts") && p0.contains("AUCTION FACTS") && p0.contains("It is fixed by the scores above (for North-South): 'open room better'") && p0.contains("DOCTYPE: BDL 17.1"), "(a) the prompt carries the DD facts, the auction facts, the verdict and the BDL", &mut fails);
    check(p0.contains("ROLES (fixed by the contract") && p0.contains("trick 5, ") && p0.contains(&format!("plays {}, cost 1 trick (DD-best", c5.to_str())), "(a) the solver's loss is in the prompt", &mut fails);

    let stub = fake_llm::serve(vec![wrong_verdict.clone(), right.clone()], 0);
    let a = Ai::new(test_config(&stub.base_url));
    let (o, _) = run_wait(&a, job(lost.clone()), 60);
    check(matches!(&o, Outcome::Answer { attempts: 2, .. }), "(b) a wrong verdict is retried and the second answer accepted", &mut fails);
    check(stub.prompts.lock().unwrap()[1].contains("verdict must be 'open room better': the scores decide it"), "(b) the retry tells the model what was wrong", &mut fails);
    let stub = fake_llm::serve(vec![wrong_verdict.clone()], 0);
    let a = Ai::new(test_config(&stub.base_url));
    let (o, _) = run_wait(&a, job(lost.clone()), 60);
    check(matches!(&o, Outcome::Failed(t) if t.contains("did not fit after 3 tries") && t.contains("verdict must be")), "(b) three wrong verdicts end as a failure with the reason", &mut fails);
    check(stub.chats.load(std::sync::atomic::Ordering::SeqCst) == 3, "(b) three asks, no more", &mut fails);

    let stub = fake_llm::serve(vec![wrong_seat.clone(), right.clone()], 0);
    let a = Ai::new(test_config(&stub.base_url));
    let (o, _) = run_wait(&a, job(lost.clone()), 60);
    check(matches!(&o, Outcome::Answer { attempts: 2, .. }), "(c) a wrong 'who' is retried and the second answer accepted", &mut fails);
    check(stub.prompts.lock().unwrap()[1].contains("who must be the seat that acted"), "(c) the retry names the problem (who must be the seat that acted)", &mut fails);

    let stub = fake_llm::serve(vec![not_a_loss.clone(), right.clone()], 0);
    let a = Ai::new(test_config(&stub.base_url));
    let (o, _) = run_wait(&a, job(lost.clone()), 60);
    check(matches!(&o, Outcome::Answer { attempts: 2, .. }), "(d) a costly play that is no solver loss is retried and the second answer accepted", &mut fails);
    check(stub.prompts.lock().unwrap()[1].contains("list no lost trick for that card at trick 6"), "(d) the retry says the double-dummy facts list no lost trick there", &mut fails);
    let stub = fake_llm::serve(vec![not_a_loss.clone()], 0);
    let a = Ai::new(test_config(&stub.base_url));
    let (o, _) = run_wait(&a, job(lost.clone()), 60);
    check(matches!(&o, Outcome::Failed(t) if t.contains("did not fit after 3 tries")), "(d) a play the solver does not list is dropped when the model insists", &mut fails);

    let stub = fake_llm::serve(vec!["I think the bidding was fine.".into(), right.clone()], 0);
    let a = Ai::new(test_config(&stub.base_url));
    let (o, _) = run_wait(&a, job(lost.clone()), 60);
    check(matches!(&o, Outcome::Answer { attempts: 2, .. }), "(e) a reply with no JSON is asked again", &mut fails);

    let n = fx.board.auction.len();
    let mut hb = fx.board.clone();
    hb.contract = None;
    hb.tricks.clear();
    hb.auction.truncate(2.min(n));
    let seat = ((hb.dealer as usize + hb.auction.len()) % 4) as u8;
    let hi = HintInput { board: hb.clone(), original: fx.original.clone(), bidding: true, dummy_exposed: false, public: false };
    let (biq, _) = aa::system_call(&env.data_dir, &env.sys_dir, &{ let (ns, ew) = settings.side_names(); if seat_is_ns(seat) { ns } else { ew } }, seat, hb.hands[seat as usize].as_ref(), hb.dealer, hb.vul(), &hb.auction);
    let biq_s = biq.as_ref().map(bid_to_str).unwrap_or_default();
    let legal: Vec<String> = aa::legal_calls(&hb.auction, hb.dealer).iter().map(bid_to_str).collect();
    let call = legal.iter().find(|c| **c != biq_s).cloned().unwrap_or("PASS".into());
    let good_hint = json!({"call": call, "agree_with_biq": false, "reason": "A different call from the one the system makes, for the test."}).to_string();
    let bad_hint = json!({"call": call, "agree_with_biq": true, "reason": "same as biq"}).to_string();
    let stub = fake_llm::serve(vec![bad_hint.clone(), good_hint.clone()], 0);
    let a = Ai::new(test_config(&stub.base_url));
    let (o, _) = run_wait(&a, ai::hint_job(env.clone(), settings.clone(), hi.clone(), seat), 60);
    check(matches!(&o, Outcome::Answer { attempts: 2, text } if text.contains("Recommendation:")), "(f) Hint (AI): a wrong agree_with_biq is retried, the checked answer is shown", &mut fails);
    let hp = stub.prompts.lock().unwrap()[0].clone();
    check(hp.contains("Legal calls now:") && hp.contains("QUESTION: Which call should") && !hp.contains("double-dummy"), "(f) the hint prompt has the legal calls and the question, and no double-dummy fact", &mut fails);
    check(stub.prompts.lock().unwrap()[1].contains("agree_with_biq must be false"), "(f) the retry quotes the rule", &mut fails);
    check(hp.contains("Cards        :") && hp.matches('?').count() >= 8, "(f) hidden hands are masked in the hint's BDL", &mut fails);

    let dead = Ai::new(test_config(DEAD_URL));
    let (o1, dt1) = run_wait(&dead, ai::hint_job(env.clone(), settings.clone(), hi.clone(), seat), 10);
    let (o2, dt2) = run_wait(&dead, job(lost.clone()), 10);
    println!("dead endpoint: hint {dt1:.3}s, analysis {dt2:.3}s -> {:?}", o2);
    check(matches!(&o1, Outcome::NoModel(t) if t.starts_with("No local model: ")) && dt1 < 1.0, "(g) Hint (AI) with no model: 'No local model' text in under 1 s", &mut fails);
    check(matches!(&o2, Outcome::NoModel(t) if t.starts_with("No local model: ")) && dt2 < 1.0, "(g) AI analysis with no model: 'No local model' text in under 1 s", &mut fails);

    let stub = fake_llm::serve(vec![right.clone()], 3000);
    let a = Ai::new(test_config(&stub.base_url));
    let (tx, rx) = mpsc::channel();
    let t0 = Instant::now();
    let h = a.run(job(lost.clone()), |_| {}, move |o| {
        let _ = tx.send(o);
    });
    std::thread::sleep(Duration::from_millis(700));
    h.cancel();
    let o = rx.recv_timeout(Duration::from_secs(10)).expect("ended");
    check(o == Outcome::Cancelled && t0.elapsed() < Duration::from_millis(2500), "(h) Cancel ends the run at once (the request on the wire is discarded)", &mut fails);

    println!("\n{} failure(s)", fails.len());
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}

fn dirs_out() -> std::path::PathBuf {
    biq_ui::testenv::real_home().join("sgw/out/u4_shots")
}
