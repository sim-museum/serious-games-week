// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/b797.rs"]
mod b797;

use biq_core::ai_analysis as aa;
use biq_core::game::{bid_to_str, Game, Settings};
use biq_core::models::*;
use biq_ui::ai::{Ai, HintInput, Outcome};
use biq_ui::fake_llm::{self, test_config, DEAD_URL};
use biq_ui::plan;
use biq_ui::paths;
use serde_json::{json, Value};
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {what}", if ok { "ok  " } else { "FAIL" });
    if !ok {
        fails.push(what.to_string());
    }
}

fn run_wait(a: &Ai, job: biq_ui::ai::Job, secs: u64) -> (Outcome, f64) {
    let (tx, rx) = mpsc::channel();
    let t0 = Instant::now();
    let _h = a.run(job, |_| {}, move |o| {
        let _ = tx.send(o);
    });
    let o = rx.recv_timeout(Duration::from_secs(secs)).expect("the run ended");
    (o, t0.elapsed().as_secs_f64())
}

fn step(id: u32, act: &str, why: &str, next: Vec<(&str, u32)>) -> Value {
    json!({"id": id, "do": act, "why": why, "next": next.iter().map(|(w, g)| json!({"when": w, "go": g})).collect::<Vec<_>>()})
}

fn good_plan() -> Value {
    json!({"goal": "Take one more trick to beat 3NT.", "first": "H2", "takeaway": "Lead the suit where partner may hold the last card.", "steps": [
        step(1, "Lead the \u{2665}2", "It beats 3NT in most sampled layouts; partner may hold the \u{2665}J.", vec![("Partner wins with the \u{2665}J", 2), ("North wins with the \u{2665}J", 3)]),
        step(2, "Count your tricks: the fifth defensive trick is made", "Your side then has five tricks.", vec![("The contract is beaten", 0)]),
        step(3, "Win the next trick you can with a spade or a diamond", "Declarer must still find a ninth trick.", vec![("Partner holds the entry", 4), ("No entry is left", 0)]),
        step(4, "Return the suit that partner shows", "Partner's card shows where the setting trick is.", vec![]),
    ]})
}

fn with(mut v: Value, f: impl FnOnce(&mut Value)) -> String {
    f(&mut v);
    v.to_string()
}

fn main() {
    biq_ui::testenv::isolate();
    unsafe {
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("BIQ_LOG_DIR", std::env::temp_dir().join(format!("biq_fri_b7_{}", std::process::id())));
    }
    let mut fails: Vec<String> = vec![];
    let env = paths::find_env().expect("engine environment");
    let settings = Settings::default();
    let g = b797::at_trick5(&env);
    let input = HintInput::from_game(&g);
    let job = || plan::plan_job(env.clone(), settings.clone(), input.clone(), EAST);

    let stub = fake_llm::serve(vec![good_plan().to_string()], 0);
    let a = Ai::new(test_config(&stub.base_url));
    let (o, dt) = run_wait(&a, job(), 120);
    println!("a good plan took {dt:.1} s (the engine's hint included)");
    let mut header = String::new();
    match &o {
        Outcome::Answer { text, attempts } => {
            check(*attempts == 1 && text.starts_with(plan::PLAN_MARK), "(a) a good plan is accepted at the first ask and carries the drawing mark", &mut fails);
            let (h, p) = plan::open_payload(text).expect("a drawable plan");
            header = h;
            check(p.steps.len() == 4 && p.first == "H2" && p.steps[0].next.len() == 2 && p.goal.contains("beat 3NT"), "(a) the plan has its four steps, the first branch splits two ways", &mut fails);
        }
        other => check(false, &format!("(a) a good plan: got {other:?}"), &mut fails),
    }
    check(header.starts_with("The computer recommends: play \u{2665}2") && header.contains("beats 3NT in") && header.contains("sampled layouts"), &format!("(a) the header is the engine's recommendation with its counts: {header}"), &mut fails);
    let prompt = stub.prompts.lock().unwrap()[0].clone();
    for (needle, what) in [
        ("FACTS FOR E", "the facts are for East"),
        ("Contract 3NT by N; E is defending. Tricks so far: North-South 0, East-West 4.", "the contract and the tricks so far"),
        ("E's side needs 1 more trick to beat the contract.", "what East needs"),
        ("Cards nobody has shown E (so they are in the hidden hands):", "the unseen cards"),
        ("\u{2665} J ", "the last heart is unseen"),
        ("sampled layouts of the hidden hands", "the sampled layouts"),
        ("\u{2665}2: beats the contract in", "the candidate card with its count"),
        ("The engine's reason:", "the engine's reason"),
        ("Step 1 is to play \u{2665}2.", "the first step is fixed to the engine's card"),
        ("you only ORDER and EXPLAIN", "the model only orders and explains"),
        ("DOCTYPE: BDL", "the transcript"),
    ] {
        check(prompt.contains(needle), &format!("(a) the prompt holds {what}"), &mut fails);
    }
    check(!prompt.contains("23T.49A") && !prompt.contains("Q T 7 4 3 2"), "(a) the prompt shows no hidden hand (West's cards)", &mut fails);

    let cases: Vec<(&str, String, &str)> = vec![
        ("the plan does not start with the engine's card", with(good_plan(), |v| v["first"] = json!("S4")), "first must be H2"),
        ("a branch goes back to an earlier step", with(good_plan(), |v| v["steps"][2]["next"][0]["go"] = json!(1)), "later step"),
        ("a step nobody reaches", with(good_plan(), |v| v["steps"][0]["next"] = json!([{"when": "Partner wins", "go": 2}, {"when": "North wins", "go": 0}])), "step 3 is never reached"),
        ("step 1 does not say to play the card", with(good_plan(), |v| v["steps"][0]["do"] = json!("Lead a heart")), "step 1 must say to play"),
        ("a step tells East to play a card already played", with(good_plan(), |v| v["steps"][2]["do"] = json!("Win with the \u{2666}A")), "already been played"),
        ("step numbers out of order", with(good_plan(), |v| v["steps"][1]["id"] = json!(5)), "step ids must run"),
    ];
    for (what, bad, err) in cases {
        let stub = fake_llm::serve(vec![bad, good_plan().to_string()], 0);
        let a = Ai::new(test_config(&stub.base_url));
        let (o, _) = run_wait(&a, job(), 120);
        let ok = matches!(&o, Outcome::Answer { attempts: 2, text } if text.starts_with(plan::PLAN_MARK)) && stub.chats.load(std::sync::atomic::Ordering::SeqCst) == 2;
        let p2 = stub.prompts.lock().unwrap().get(1).cloned().unwrap_or_default();
        check(ok && p2.contains(err), &format!("(b) {what}: refused with \"{err}\", asked again, the good plan shown"), &mut fails);
    }

    for (what, reply, absent) in [
        ("broken JSON", "{\"goal\": \"Take a trick\", \"steps\": [".to_string(), ""),
        ("not JSON at all", "First lead a heart, then wait and see what happens.".to_string(), ""),
        ("a refusal", "I cannot help with that request.".to_string(), "I cannot"),
        ("steps of the wrong shape (readable ones are kept)", json!({"goal": "g", "first": "H2", "steps": [{"id": 1, "do": "Lead the \u{2665}2", "why": "partner may have the J", "next": []}, {"id": 2, "do": "Wait", "why": "", "next": [{"when": "x", "go": 1}]}], "takeaway": "t"}).to_string(), ""),
    ] {
        let stub = fake_llm::serve(vec![reply.clone()], 0);
        let a = Ai::new(test_config(&stub.base_url));
        let (o, _) = run_wait(&a, job(), 120);
        match o {
            Outcome::Answer { text, attempts } => {
                let ok = attempts == 3 && !text.starts_with(plan::PLAN_MARK) && text.starts_with("The computer recommends: play \u{2665}2") && text.contains("could not be drawn") && text.contains("does not depend on the model");
                check(ok && (absent.is_empty() || !text.contains(absent)), &format!("(c) {what}: three asks, then the engine's recommendation as text"), &mut fails);
                if what.starts_with("steps of") {
                    check(text.contains("1. Lead the \u{2665}2"), "(c) the readable steps of the reply are kept", &mut fails);
                }
                if what == "not JSON at all" {
                    check(text.contains("First lead a heart"), "(c) the model's own prose is kept when it is not a refusal", &mut fails);
                }
            }
            other => check(false, &format!("(c) {what}: got {other:?}"), &mut fails),
        }
    }

    let a = Ai::new(test_config(DEAD_URL));
    let (o, dt) = run_wait(&a, job(), 20);
    check(matches!(&o, Outcome::NoModel(t) if t.starts_with("No local model")) && dt < 5.0, &format!("(d) a dead endpoint answers \"No local model\" at once ({dt:.2} s)"), &mut fails);
    let slow = fake_llm::serve(vec![good_plan().to_string()], 3000);
    let a = Ai::new(test_config(&slow.base_url));
    let (tx, rx) = mpsc::channel();
    let h = a.run(job(), |_| {}, move |o| {
        let _ = tx.send(o);
    });
    std::thread::sleep(Duration::from_millis(1500));
    let t0 = Instant::now();
    h.cancel();
    let o = rx.recv_timeout(Duration::from_secs(5)).expect("cancelled");
    check(o == Outcome::Cancelled && t0.elapsed().as_secs_f64() < 1.0, "(d) Cancel ends the plan at once while the request is still on the wire", &mut fails);

    let mut gb: Game = b797::board797();
    gb.seat_person(EAST, true);
    for c in ["1C"] {
        gb.call(biq_core::bidder::reason_text::bid_from_str(c).unwrap()).unwrap();
    }
    let bin = HintInput::from_game(&gb);
    let (ns, _ew) = settings.side_names();
    let (b, why) = aa::system_call(&env.data_dir, &env.sys_dir, &ns, EAST, gb.board.hands[EAST as usize].as_ref(), gb.board.dealer, gb.board.vul(), &gb.board.auction);
    let call = bid_to_str(&b.expect("the engine has a call for East"));
    let sym = aa::bid_symbol(&biq_core::bidder::reason_text::bid_from_str(&call).unwrap());
    let bidplan = json!({"goal": "Describe the hand and find the right level.", "first": call, "takeaway": "Bid what the hand shows.", "steps": [
        step(1, &format!("Bid {sym}"), "It is the system's own call for this hand.", vec![("Partner bids again", 2), ("Both opponents pass", 0)]),
        step(2, "Raise or pass according to partner's range", "Partner's second call shows the strength.", vec![]),
    ]});
    let stub = fake_llm::serve(vec![bidplan.to_string()], 0);
    let a = Ai::new(test_config(&stub.base_url));
    let (o, _) = run_wait(&a, plan::plan_job(env.clone(), settings.clone(), bin, EAST), 120);
    match o {
        Outcome::Answer { text, attempts } => {
            let (h, p) = plan::open_payload(&text).expect("a drawable bidding plan");
            check(attempts == 1 && h.starts_with(&format!("The computer recommends: bid {sym}")) && p.first == call, &format!("(e) the bidding plan starts with the engine's call {call}: {h} [{why}]"), &mut fails);
        }
        other => check(false, &format!("(e) bidding plan: got {other:?}"), &mut fails),
    }
    let bp = stub.prompts.lock().unwrap()[0].clone();
    check(bp.contains("Legal calls now:") && bp.contains("the computer's recommendation") && bp.contains(&format!("Step 1 is to bid {sym}")), "(e) the bidding prompt holds the legal calls, the computer's recommendation and the fixed first step", &mut fails);

    let p = plan::parse_plan(&good_plan()).unwrap();
    let d = plan::layout(&p);
    let inside = d.nodes.iter().all(|n| n.x >= 0.0 && n.y >= 0.0 && n.x + n.w <= d.w + 0.01 && n.y + n.h <= d.h + 0.01);
    let mut overlap = false;
    for (i, a) in d.nodes.iter().enumerate() {
        for b in d.nodes.iter().skip(i + 1) {
            if a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h {
                overlap = true;
            }
        }
    }
    let branches: usize = p.steps.iter().map(|s| s.next.len()).sum();
    check(d.nodes.len() == 5 && d.edges.len() == branches && branches == 5, "(f) five boxes (four steps and the end box) and an arrow per branch", &mut fails);
    check(inside && !overlap, "(f) every box is inside the canvas and none overlaps another", &mut fails);
    check(d.edges.iter().all(|e| e.path.starts_with("M ") && e.head.ends_with('Z') && !e.label.is_empty() && e.lx >= 0.0 && e.lx + e.lw <= d.w + 0.01), "(f) every arrow has its line, head and a label inside the canvas", &mut fails);
    let first = &d.nodes[0];
    let e0 = &d.edges[0];
    let nums: Vec<f32> = e0.path.split_whitespace().filter_map(|t| t.parse::<f32>().ok()).collect();
    check((nums[1] - (first.y + first.h)).abs() < 0.01, "(f) the first arrow leaves the bottom of step 1", &mut fails);
    let t = plan::plan_text(&p);
    check(t.contains("Goal:") && t.contains("\n1. Lead the \u{2665}2") && t.contains("go to step 3") && t.contains("the plan ends") && t.contains("Takeaway:"), "(f) the plan as numbered text", &mut fails);
    let toks = plan::card_tokens("Lead the \u{2665}2, then HJ or S10 but not the Hand or DAD or 10 tricks");
    let names: Vec<String> = toks.iter().map(|c| c.to_str()).collect();
    check(names == vec!["H2".to_string(), "HJ".to_string(), "ST".to_string()], &format!("(f) card names are read in both forms and words are not: {names:?}"), &mut fails);

    println!("{} failures", fails.len());
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
