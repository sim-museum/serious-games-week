// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::reason_text::bid_from_str;
use biq_core::game::Settings;
use biq_core::models::*;
use biq_core::play::dd_cards::Lost;
use biq_ui::ai::{self, Ai, Closed, FinishedBoard, Outcome};
use biq_ui::ai_books::{self, BoardFacts};
use biq_ui::fake_llm::{self, test_config};
use biq_ui::paths;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::time::Duration;

fn sv(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

fn load() -> (BoardState, [Vec<Card>; 4], Contract, i64, i64) {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../biq_core/tests/fixtures/ai_expected.json");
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
    (board, original, contract, ns_score, decl_won)
}

fn run_wait(ai_: &Ai, job: ai::Job) -> Outcome {
    let (tx, rx) = mpsc::channel();
    let _h = ai_.run(job, |_| {}, move |o| {
        let _ = tx.send(o);
    });
    rx.recv_timeout(Duration::from_secs(120)).expect("the run ended")
}

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {what}", if ok { "ok  " } else { "FAIL" });
    if !ok {
        fails.push(what.to_string());
    }
}

fn set(k: &str, v: &Path) {
    unsafe { std::env::set_var(k, v) }
}

fn sent(stub: &fake_llm::Stub, i: usize) -> String {
    let m = stub.prompts.lock().unwrap().get(i).cloned().unwrap_or_default();
    m.split("\n\nReply with ONLY one JSON value").next().unwrap_or_default().to_string()
}

fn culture_names(prompt: &str) -> Vec<String> {
    let Some(i) = prompt.find("=== CULTURE ===") else { return vec![] };
    prompt[i..]
        .lines()
        .filter_map(|l| {
            let r = l.strip_prefix("- **")?;
            Some(r[..r.find("**")?].to_string())
        })
        .collect()
}

fn facts_checks(fails: &mut Vec<String>) {
    let c = Contract { level: 3, suit: NOTRUMP, doubled: false, redoubled: false, declarer: SOUTH };
    let lead = Lost { trick: 1, seat: WEST, card: Card::from_str("S5").unwrap(), lost: 1, step: 0, best: vec![] };
    let decl = Lost { trick: 4, seat: SOUTH, card: Card::from_str("HQ").unwrap(), lost: 2, step: 13, best: vec![] };
    let lines = vec!["  call #1  S  1N  [means: x]  [the SAYC system's own call here: the same]".to_string(), "  call #3  S  3N  [means: y]  [the SAYC system's own call here: 4H (z)]".to_string()];
    let auction = ["1N", "P", "3N", "P", "P", "P"].map(|s| bid_from_str(s).unwrap());
    let f = ai_books::board_facts(Some(&c), &auction, SOUTH, 8, Some(&[lead, decl]), &lines, Some(-10)).unwrap();
    check(
        f == BoardFacts { level: 3, strain: NOTRUMP, doubled: false, human_declares: true, result: -1, declarer_lost: 2, defence_lost: 1, lead_lost: 1, off_system_calls: 1, competitive: false, has_closed: true, imps: -10 },
        "facts: result, the solver's losses by side and lead, off-system calls, the second table",
        fails,
    );
    let s = ai_books::situation(&f);
    let has = |k: &str| s.reference.iter().any(|x| x == k);
    check(has("D2. No-trump contracts") && !has("D3. Suit contracts") && has("E3. Hold-up and communication") && !has("E5. Trump management"), "situation: a no-trump lead and declarer play pick the no-trump sections", fails);
    check(has("H1. Bidding errors") && has("G1. IMP table") && s.reference.last().map(String::as_str) == Some("J. Questions an analyst"), "situation: the off-system call and the second table, the analyst's questions last", fails);
    check(s.tags.contains(&"declarer play".to_string()) && s.tags.contains(&"system".to_string()) && s.tags.contains(&"nerve".to_string()) && !s.tags.contains(&"slam".to_string()), "situation: tags from the facts only", fails);
    let slam = BoardFacts { level: 6, strain: SPADES, human_declares: false, ..Default::default() };
    let s = ai_books::situation(&slam);
    check(s.reference.first().map(String::as_str) == Some("L1. What a slam needs") && s.tags == ["slam", "slam defence", "fundamentals", "accuracy"], "situation: a slam defended without a loss", fails);
    check(ai_books::board_facts(None, &[], NORTH, 0, None, &[], None).is_none(), "facts: a passed-out board has none", fails);
}

fn main() {
    biq_ui::testenv::isolate();
    let scratch = std::env::temp_dir().join(format!("biq_ai_books_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(&scratch).unwrap();
    unsafe {
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("BIQ_LOG_DIR", scratch.join("log"));
    }
    let mut fails: Vec<String> = vec![];
    facts_checks(&mut fails);

    let env = paths::find_env().expect("engine environment (data folder and libdds)");
    let settings = Settings::default();
    let (board, original, contract, ns_score, tricks) = load();
    let t5 = &board.tricks[4];
    let (s5, c5) = (t5.leader, t5.cards[0]);
    let lost = vec![Lost { trick: 5, seat: s5, card: c5, lost: 1, step: 16, best: vec![] }];
    let fin = FinishedBoard { board: board.clone(), original: original.clone(), contract: Some(contract), declarer_tricks: tricks, ns_score };
    let closed = Closed { auction: board.auction.clone(), original: original.clone(), tricks: board.tricks.clone(), contract, declarer_tricks: tricks, ns_score: ns_score - 500, ns_system: "SAYC".into(), ew_system: "SAYC".into(), lost: Some(vec![]) };
    let job = || ai::analysis_job(env.clone(), settings.clone(), fin.clone(), Some(lost.clone()), Some(closed.clone()));
    let who = seat_to_char(s5).to_string();
    let kp = json!({"room": "open", "who": who, "when": "trick 5", "action": format!("{who} played {}", c5.to_str()), "better": "the best card the solver lists", "cost": "per solver", "why": "it gave a trick away"});
    let right = json!({"verdict": "open room better", "key_points": [kp], "takeaway": "Count the tricks before you lead."}).to_string();
    let built = (job().build)();
    let plan = built.books.clone();
    check(plan.is_some(), "the analysis job hands over a book plan (a contract was played)", &mut fails);
    let plan = plan.unwrap_or_default();
    println!("situation of board {}: {} by {}, reference keys {:?}, tags {:?}", board.board_number, contract.to_str(), seat_to_char(contract.declarer), plan.situation.reference, plan.situation.tags);

    set("SGW_BOOKS_DIR", &scratch.join("no_such_books"));
    set("SGW_ANALYSIS_CACHE", &scratch.join("cache_a"));
    let stub = fake_llm::serve(vec![right.clone()], 0);
    let a = Ai::new(test_config(&stub.base_url));
    let o = run_wait(&a, job());
    check(matches!(o, Outcome::Answer { attempts: 1, .. }), "(a) no book: answered as before (1 ask)", &mut fails);
    check(sent(&stub, 0) == built.prompt, "(a) no book: the prompt is exactly the old one", &mut fails);
    check(!scratch.join("cache_a").exists(), "(a) no book: nothing cached", &mut fails);

    let books_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/books");
    let book = iq_books::Book::load("bridge", &books_root.join("bridge")).expect("the repo's bridge book");
    set("SGW_BOOKS_DIR", &books_root);
    set("SGW_ANALYSIS_CACHE", &scratch.join("cache_b"));
    let stub = fake_llm::serve(vec![right.clone()], 0);
    let cfg = test_config(&stub.base_url);
    let a = Ai::new(cfg.clone());
    let expect = ai_books::apply(&built.prompt, plan.at, &built.system, &built.schema, &plan.situation, Some(&book), &iq_books::culture::recent("bridge"), &cfg);
    let o = run_wait(&a, job());
    let first = match &o {
        Outcome::Answer { text, attempts: 1 } => text.clone(),
        x => format!("{x:?}"),
    };
    check(matches!(o, Outcome::Answer { attempts: 1, .. }), "(b) book: answered (1 ask)", &mut fails);
    let p1 = sent(&stub, 0);
    check(p1 == expect.prompt, "(b) book: the prompt is ai_books::apply on the job's own prompt, situation and place", &mut fails);
    check(p1.contains(book.framework.trim()) && p1.contains("=== FRAMEWORK ==="), "(b) book: the whole framework is in the prompt", &mut fails);
    let bg = expect.books.clone().unwrap_or_default();
    check(!bg.sections.is_empty() && bg.sections.iter().all(|h| p1.contains(&format!("## {h}"))) && bg.cut.is_empty(), "(b) book: the reference sections that fit are in it, nothing cut", &mut fails);
    let ref_chars: usize = iq_books::reference::parse(&book.reference).iter().filter(|s| bg.sections.contains(&s.heading)).map(|s| s.text.len() + 2).sum();
    check(ref_chars <= iq_books::chars_for_tokens(ai_books::REFERENCE_CAP_TOKENS), "(b) book: the reference sections stay within the cap", &mut fails);
    let names1 = culture_names(&p1);
    check(!names1.is_empty() && names1.len() <= 2 && names1 == bg.culture_used && p1.contains("Rules of use") && p1.contains(ai_books::QUESTION_CULTURE), "(b) book: one or two culture entries with the rules of use", &mut fails);
    let fw = p1.find("=== FRAMEWORK ===").unwrap_or(usize::MAX);
    let q = p1.rfind("QUESTION:").unwrap_or(0);
    let bdl = p1.find("BDL (auction, play").unwrap_or(usize::MAX);
    check(bdl < fw && fw < q && p1.ends_with(ai_books::QUESTION_CULTURE) && p1.contains(ai_books::QUESTION_BOOKS), "(b) book: the background stands between the facts and the QUESTION", &mut fails);
    check(p1.starts_with(&built.prompt[..plan.at]) && p1.contains(&built.prompt[plan.at..]), "(b) book: the old prompt's parts are all there, unchanged", &mut fails);
    println!("(b) {} chars (old prompt {}), reference sections {:?}, culture {} entr(ies) from tags {:?}", p1.len(), built.prompt.len(), bg.sections, names1.len(), bg.tags_matched);
    std::fs::write(scratch.join("prompt_b.txt"), &p1).ok();
    if let Some(dir) = std::env::var_os("BIQ_BOOKS_PROMPT_OUT") {
        std::fs::write(Path::new(&dir).join("ai_books_prompt.txt"), &p1).ok();
    }

    let o = run_wait(&a, job());
    check(matches!(&o, Outcome::Answer { attempts: 0, text } if *text == first), "(c) cache: the same answer, from the cache (0 asks)", &mut fails);
    check(stub.chats.load(Ordering::SeqCst) == 1, "(c) cache: no second model call", &mut fails);
    check(std::fs::read_dir(scratch.join("cache_b")).map(|d| d.count()).unwrap_or(0) == 1, "(c) cache: one stored answer", &mut fails);

    set("SGW_ANALYSIS_CACHE", &scratch.join("cache_d"));
    let recent = iq_books::culture::recent("bridge");
    check(names1.iter().all(|n| recent.contains(n)), "(d) the first ask's entries are on the recently used list", &mut fails);
    let o = run_wait(&a, job());
    check(matches!(o, Outcome::Answer { attempts: 1, .. }), "(d) asked again (1 ask)", &mut fails);
    let p2 = sent(&stub, 1);
    let names2 = culture_names(&p2);
    println!("(d) culture entries: first ask {} entr(ies), second ask {} other(s)", names1.len(), names2.len());
    check(!names2.is_empty() && names2.iter().all(|n| !names1.contains(n)), "(d) rotation: other entries on the second ask", &mut fails);
    check(p2.contains(book.framework.trim()), "(d) the framework stays", &mut fails);

    let synth = scratch.join("synth_books");
    std::fs::create_dir_all(synth.join("bridge")).unwrap();
    std::fs::write(synth.join("bridge/framework.md"), "# Frame\n\n## 1. First\nFind the first real error.\n\n## 2. Second\nThen the counterfactual.\n").unwrap();
    std::fs::write(synth.join("bridge/reference.md"), "# Ref\n\n## H. Error taxonomy\n### H4. Luck versus skill tests\nA line is good if it wins in most layouts.\n").unwrap();
    std::fs::write(synth.join("bridge/culture.md"), "# C\n\n## 0. Rules of use (read first)\n1. Tie every reference to the facts.\n\n## 3. People\n1. **Alpha** -- a go master. Tags: ko, ladder.\n2. **Beta** -- a poker player. Tags: river, bluff.\n").unwrap();
    set("SGW_BOOKS_DIR", &synth);
    set("SGW_ANALYSIS_CACHE", &scratch.join("cache_e"));
    let o = run_wait(&a, job());
    check(matches!(o, Outcome::Answer { attempts: 1, .. }), "(e) answered (1 ask)", &mut fails);
    let p3 = sent(&stub, 2);
    check(p3.contains("Find the first real error.") && p3.contains("A line is good if it wins in most layouts."), "(e) framework and the fitting reference section are in", &mut fails);
    check(!p3.contains("=== CULTURE") && !p3.contains("Rules of use") && !p3.contains("Alpha") && !p3.contains(ai_books::QUESTION_CULTURE) && p3.ends_with(ai_books::QUESTION_BOOKS), "(e) no fitting tag: no culture text, no rules, no culture line in the question", &mut fails);

    let local = iq_llm::Config { backend: iq_llm::Backend::Local, ..cfg.clone() };
    let online = iq_llm::Config { backend: iq_llm::Backend::Online, ..cfg.clone() };
    let k = |c: &iq_llm::Config| ai_books::cache_key(&built.prompt, &built.system, &built.schema, &book, c);
    check(k(&local) != k(&online) && k(&local) == k(&local.clone()), "the cache key follows the Online/Local setting", &mut fails);
    check(ai_books::apply(&built.prompt, plan.at, &built.system, &built.schema, &plan.situation, None, &[], &cfg) == ai_books::Applied { prompt: built.prompt.clone(), key: String::new(), books: None }, "apply without a book: the prompt unchanged, no key", &mut fails);

    let _ = std::fs::remove_dir_all(&scratch);
    println!("\n{} failure(s)", fails.len());
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
