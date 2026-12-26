// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::*;
use iq_llm::{Client, Config, LlmError, Queue};
use poker::analysis::{self, Mode};
use poker::game::Player;
use poker::rng::PyRandom;
use poker::window::{Need, Start, Window};
use serde_json::{json, Value};

fn play(seed: u64, mut hero: impl FnMut(usize) -> (char, i64)) -> Window {
    let mut rng = PyRandom::new(seed as u128);
    let mut players = vec![Player::new("Hero (You)", "human")];
    for (n, s) in poker::bots::make_random_bot_lineup(&mut rng) {
        players.push(Player::new(n, s));
    }
    let mut w = Window::new(players);
    w.engine_bots = false;
    assert_eq!(w.start_hand(&mut rng), Start::Dealt);
    let mut k = 0;
    for _ in 0..200 {
        match w.need() {
            Need::Human => {
                let (a, amt) = hero(k);
                k += 1;
                w.apply_human_action(&mut rng, a, amt);
            }
            Need::Bot(_) => {
                w.bot_step(&mut rng);
            }
            Need::NextCard => w.next_card(&mut rng),
            _ => break,
        }
    }
    assert_eq!(w.need(), Need::HandOver);
    w
}

fn corpus() -> Vec<(&'static str, Window)> {
    vec![
        ("a", play(11, |_| ('c', 0))),
        ("b", play(23, |_| ('f', 0))),
        ("c", play(5, |k| if k == 0 { ('r', 12) } else { ('c', 0) })),
    ]
}

fn snapshot_path(name: &str) -> String {
    format!("{}/../../../tools/poker/analysis_prompt_{name}.txt", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn prompt_snapshots_of_three_fixed_hands() {
    for (name, w) in corpus() {
        let b = analysis::build(&w, 0, Mode::Review).expect("built");
        let p = b.request.prompt(&Config::default()) + "\n--- system ---\n" + &b.request.system_role + "\n";
        let path = snapshot_path(name);
        if std::env::var("UPDATE_SNAPSHOTS").is_ok() {
            std::fs::write(&path, &p).unwrap();
        }
        let want = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("missing {path}"));
        assert_eq!(p, want, "hand {name}: prompt changed (UPDATE_SNAPSHOTS=1 rewrites, then review)");
    }
}

fn cfg(f: &Fake) -> Config {
    Config { base_url: f.base_url.clone(), timeout_secs: 5, ..Config::default() }
}

fn answer_for(body: &Value) -> Value {
    let ids = body["response_format"]["json_schema"]["schema"]["required"].as_array().cloned().unwrap_or_default();
    let mut o = serde_json::Map::new();
    for id in ids {
        let id = id.as_str().unwrap().to_string();
        let v = if id.starts_with('d') {
            json!({"best_action": "call", "rating": "good", "reason": "equity is above the 40% needed"})
        } else if id == "biggest_mistake" {
            json!({"event": 0, "what": "no real mistake"})
        } else {
            json!("Ask what the opponent can beat before betting for value.")
        };
        o.insert(id, v);
    }
    Value::Object(o)
}

fn good_server() -> Fake {
    serve(|p, body, _| {
        if p.ends_with("/models") {
            return (200, models(&["m"]));
        }
        (200, reply(&answer_for(body).to_string()))
    })
}

fn user_prompt(f: &Fake, call: usize) -> String {
    let log = f.log.lock().unwrap();
    let chats: Vec<&(String, Value)> = log.iter().filter(|(p, _)| p.ends_with("chat/completions")).collect();
    let msgs = chats[call].1["messages"].as_array().unwrap();
    msgs.iter().map(|m| m["content"].as_str().unwrap().to_string()).collect::<Vec<_>>().join("\n")
}

fn chat_calls(f: &Fake) -> usize {
    f.log.lock().unwrap().iter().filter(|(p, _)| p.ends_with("chat/completions")).count()
}

#[test]
fn every_logged_action_is_in_the_transcript() {
    for (name, w) in corpus() {
        let b = analysis::build(&w, 0, Mode::Review).unwrap();
        let text = b.request.transcript.render();
        for m in w.messages.iter().filter(|m| m.contains(": ") && !m.starts_with("---")) {
            let (who, what) = m.split_once(": ").unwrap();
            let verb = if what == "Folds" {
                "folds".to_string()
            } else if what == "Checks" {
                "checks".to_string()
            } else if let Some(a) = what.strip_prefix("Calls ") {
                format!("calls {a}")
            } else if let Some(a) = what.strip_prefix("Raises to ") {
                format!("raises to {a} in total")
            } else {
                continue;
            };
            assert!(text.lines().any(|l| l.contains(who) && l.contains(&verb)), "hand {name}: no event for log line {m:?}");
        }
        for l in w.messages.iter().filter(|m| m.contains(" posts $")) {
            assert!(text.contains(l.as_str()), "hand {name}: blind {l}");
        }
        for p in w.g.players.iter().filter(|p| !p.hand.is_empty()) {
            let c = p.hand.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ");
            assert!(text.contains(&format!("hole cards {c}")), "hand {name}: cards of {}", p.name);
        }
        let hero_acts = w.events.iter().filter(|e| matches!(e, poker::window::Ev::Act { seat: 0, .. })).count();
        assert_eq!(b.decisions.len(), hero_acts.min(analysis::MAX_DECISIONS), "hand {name}");
    }
}

#[test]
fn player_mode_hides_cards_nobody_showed() {
    let w = (1..120u64).map(|s| play(s, |k| if k == 0 { ('r', 60) } else { ('c', 0) })).find(|w| !w.at_showdown).expect("a fold-out hand");
    let review = analysis::build(&w, 0, Mode::Review).unwrap().request.transcript.render();
    let player = analysis::build(&w, 0, Mode::Player).unwrap().request.transcript.render();
    for p in w.g.players.iter().skip(1).filter(|p| !p.hand.is_empty()) {
        let c = p.hand.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ");
        assert!(review.contains(&c));
        assert!(!player.contains(&c), "{} shown to the player", p.name);
    }
    assert!(player.contains("not known to the analysed player"));
    assert!(!player.contains("street snapshot (end"), "real-hand equity must not reach a player-mode prompt");
}

#[test]
fn answers_parse_and_render() {
    let f = good_server();
    let (_, w) = corpus().remove(2);
    let b = analysis::build(&w, 0, Mode::Review).unwrap();
    let v = Client::new(cfg(&f)).analyze(&b.request).unwrap();
    let text = analysis::render(&b, &v);
    assert!(text.starts_with("Analysis of hand 1 for Hero (You)\n"), "{text}");
    assert!(text.contains("\n4 decisions from the BTN: 4 good, 0 dubious, 0 mistakes.\n"), "{text}");
    assert!(text.contains("Preflop - decision 1: raises to $12 (event 6)\n  Good: Queen-Four, 19% equity vs Tight Tim's and Loose Bruce's calling ranges; pot odds need 40% (21 points short)."), "{text}");
    assert!(text.contains("  Coach: equity is above the 40% needed (the coach would call)\n"), "{text}");
    assert!(text.contains("River - decision 4: checks (event 17)\n  Good: nothing to call;"), "{text}");
    assert!(text.contains("Biggest mistake: none. no real mistake"), "{text}");
    assert!(text.contains("Practice point: Ask what the opponent can beat"), "{text}");
    let sent = user_prompt(&f, 0);
    for needle in ["THE ANALYSED PLAYER", "pot odds: call $2 into $3 needs 40% equity", "equity now: 19% against Tight Tim's Theory of Mind map (called preflop) and Loose Bruce's Theory of Mind map (called preflop)", "[id: d1]", "[id: biggest_mistake]", "\"best_action\""] {
        assert!(sent.contains(needle), "prompt lacks {needle:?}");
    }
    let log = f.log.lock().unwrap();
    let body = &log.iter().find(|(p, _)| p.ends_with("chat/completions")).unwrap().1;
    assert_eq!(body["response_format"]["type"], "json_schema");
}

#[test]
fn an_invalid_answer_is_asked_again() {
    let f = serve(|p, body, i| {
        if p.ends_with("/models") {
            return (200, models(&["m"]));
        }
        if i == 0 {
            let mut a = answer_for(body);
            a["d1"]["best_action"] = json!("shove");
            a.as_object_mut().unwrap().remove("biggest_mistake");
            return (200, reply(&a.to_string()));
        }
        (200, reply(&answer_for(body).to_string()))
    });
    let (_, w) = corpus().remove(1);
    let b = analysis::build(&w, 0, Mode::Review).unwrap();
    let v = Client::new(cfg(&f)).analyze(&b.request).unwrap();
    assert_eq!(chat_calls(&f), 2);
    assert_eq!(v["d1"]["best_action"], "call");
    assert!(analysis::render(&b, &v).contains("Biggest mistake: none."));
}

#[test]
fn a_model_that_keeps_answering_badly_gives_a_message_not_a_panic() {
    let f = serve(|p, _, _| {
        if p.ends_with("/models") {
            return (200, models(&["m"]));
        }
        (200, reply("I think the hero played well."))
    });
    let (_, w) = corpus().remove(0);
    let b = analysis::build(&w, 0, Mode::Review).unwrap();
    let c = cfg(&f);
    let e = Client::new(c.clone()).analyze(&b.request).unwrap_err();
    assert!(matches!(e, LlmError::Invalid { .. }));
    assert_eq!(chat_calls(&f), 3);
    let t = analysis::error_text(&e, &c);
    assert!(t.starts_with("The local language model gave no usable answer"), "{t}");
}

#[test]
fn server_down_message_names_the_url() {
    let c = Config { base_url: "http://127.0.0.1:1/v1".into(), timeout_secs: 2, ..Config::default() };
    let (_, w) = corpus().remove(0);
    let b = analysis::build(&w, 0, Mode::Review).unwrap();
    let q = Queue::new(Client::new(c.clone()));
    let e = q.submit(b.request.clone()).wait().unwrap_err();
    let t = analysis::error_text(&e, &c);
    assert_eq!(t, "No local language model is running (http://127.0.0.1:1/v1).");
}

#[test]
fn queue_runs_the_requests_in_order() {
    let f = good_server();
    let q = Queue::new(Client::new(cfg(&f)));
    let hands: Vec<_> = corpus().into_iter().map(|(_, w)| analysis::build(&w, 0, Mode::Review).unwrap()).collect();
    let tickets: Vec<_> = hands.iter().map(|b| q.submit(b.request.clone())).collect();
    for (b, t) in hands.iter().zip(&tickets) {
        let v = t.wait().unwrap();
        assert!(analysis::render(b, &v).contains("Practice point:"));
    }
    assert_eq!(chat_calls(&f), 3);
}

#[test]
fn povs_and_seats_without_cards() {
    let mut w = play(11, |_| ('c', 0));
    assert_eq!(analysis::povs(&w), vec![0]);
    w.network_seats = vec![2, 3];
    assert_eq!(analysis::povs(&w), vec![0, 2, 3]);
    let seat = (1..6).find(|&s| w.events.iter().any(|e| matches!(e, poker::window::Ev::Act { seat, .. } if *seat == s))).expect("a seat that acted");
    let b = analysis::build(&w, seat, Mode::Review).unwrap();
    let text = b.request.transcript.render();
    assert!(text.contains(&format!("{} (THE ANALYSED PLAYER)", w.g.players[seat].name)));
    assert!(!text.contains("Hero (You) (THE ANALYSED PLAYER)"));
    w.g.players[4].hand.clear();
    assert!(analysis::build(&w, 4, Mode::Review).is_none());
}

#[test]
fn attach_stores_the_text_with_the_hand() {
    let mut hands = vec![json!({"hand": 3, "log": "x"}), json!({"hand": 4, "log": "y"})];
    analysis::attach_to_hands(&mut hands, 4, "text");
    assert_eq!(hands[1]["analysis"], "text");
    assert!(hands[0].get("analysis").is_none());
}

#[test]
fn live_analysis_of_a_corpus_hand() {
    if std::env::var("POKERIQ_LLM_LIVE").as_deref() != Ok("1") {
        eprintln!("skipped (set POKERIQ_LLM_LIVE=1)");
        return;
    }
    let cfg = Config::load().with_backend(iq_llm::Backend::Local);
    let st = Client::new(Config { timeout_secs: 10, ..cfg.clone() }).status();
    if !st.reachable || st.chosen_model.is_none() {
        eprintln!("skipped: server not answering: {:?}", st.error);
        return;
    }
    let (_, w) = corpus().remove(2);
    let b = analysis::build(&w, 0, Mode::Review).unwrap();
    let t0 = std::time::Instant::now();
    let v = Client::new(cfg).analyze(&b.request).expect("live analysis");
    eprintln!("live: {:.1}s on {:?}\n{}", t0.elapsed().as_secs_f64(), st.chosen_model, analysis::render(&b, &v));
}

#[test]
fn computed_verdicts_of_the_snapshot_hands() {
    use poker::analysis::Price;
    let (_, w) = corpus().remove(2);
    let b = analysis::build(&w, 0, Mode::Review).unwrap();
    let v: Vec<_> = b.decisions.iter().map(|d| &d.verdict).collect();
    assert_eq!(v.len(), 4);
    assert_eq!(v[0].price, Price::Under);
    assert_eq!((v[0].equity * 100.0).round() as i64, 19);
    assert!(v[0].basis.starts_with("Tight Tim's Theory of Mind map (called preflop)"), "{}", v[0].basis);
    assert_eq!((v[0].need.unwrap() * 100.0).round() as i64, 40);
    assert!(v[0].flagged && v[0].character.starts_with("bluff"));
    assert!((v[0].margin.unwrap() + 0.21).abs() < 0.01);
    assert!((v[0].spr - 200.0 / 3.0).abs() < 0.01);
    for (i, eq, passive) in [(1usize, 74i64, true), (2, 71, true), (3, 60, false)] {
        assert_eq!(v[i].price, Price::Free);
        assert_eq!((v[i].equity * 100.0).round() as i64, eq);
        assert_eq!(v[i].flagged && v[i].character.starts_with("passive"), passive, "{:?}", v[i]);
    }
    let text = b.request.transcript.render();
    assert!(text.contains("COMPUTED d1 equity vs price: equity 19% against Tight Tim's Theory of Mind map (called preflop) and Loose Bruce's Theory of Mind map (called preflop) vs 40% needed: margin -21 points, UNDER THE PRICE"), "{text}");
    assert!(text.contains("COMPUTED d2 line character: passive (checked with strong equity)"));
    assert!(text.contains("COMPUTED d1 SPR: 66.7"));
    let (_, w) = corpus().remove(1);
    let b = analysis::build(&w, 0, Mode::Review).unwrap();
    assert_eq!(b.decisions[0].verdict.price, Price::Under);
    assert!(!b.decisions[0].verdict.flagged);
    let (_, w) = corpus().remove(0);
    let b = analysis::build(&w, 0, Mode::Review).unwrap();
    assert_eq!(b.decisions[0].verdict.price, Price::Under);
    assert!(b.decisions[0].verdict.flagged);
}

#[test]
fn verdict_arithmetic_and_flags() {
    use poker::analysis::{Price, Verdict};
    let over_fold = Verdict::compute("fold", 2, 6, 100, 0.60);
    assert_eq!(over_fold.price, Price::Over);
    assert!(over_fold.flagged && over_fold.character.starts_with("over-fold"));
    let bad_call = Verdict::compute("call", 20, 40, 100, 0.20);
    assert_eq!(bad_call.price, Price::Under);
    assert!(bad_call.flagged && bad_call.character == "calling under the price");
    assert!(Verdict::compute("fold", 0, 10, 100, 0.5).flagged);
    assert!(!Verdict::compute("raise", 0, 10, 100, 0.8).flagged);
}

#[test]
fn render_prints_the_computed_verdict_and_flags_a_contradiction() {
    let f = good_server();
    let (_, w) = corpus().remove(2);
    let b = analysis::build(&w, 0, Mode::Review).unwrap();
    let v = Client::new(cfg(&f)).analyze(&b.request).unwrap();
    let text = analysis::render(&b, &v);
    assert!(text.contains("Queen-Four, 19% equity vs Tight Tim's and Loose Bruce's calling ranges; pot odds need 40% (21 points short). A bluff: it needs folds."), "{text}");
    assert!(text.contains("top pair (Qs), 74% equity vs Loose Bruce's calling range. Strong enough to bet or raise for value."), "{text}");
    assert!(text.contains("  Hindsight (not rated): 3% vs the actual cards.\n") && !text.contains("16% vs the actual"), "{text}");
    for gone in ["Note:", "trust the computed facts", "SPR", "margin", "computed:"] {
        assert!(!text.contains(gone), "{gone:?} in {text}");
    }
    let mut a = v.clone();
    a["d1"] = json!({"best_action": "fold", "rating": "dubious", "reason": "19% against 40%"});
    let t2 = analysis::render(&b, &a);
    assert!(t2.contains("raises to $12 (event 6)\n  Dubious: Queen-Four, 19% equity"), "{t2}");
    assert!(t2.contains("  Coach: 19% against 40% (the coach would fold)\n"), "{t2}");
}

fn poker_book() -> iq_books::Book {
    iq_books::Book::load("poker", &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../data/books/poker")).expect("repo data/books/poker")
}
fn books_temp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("poker_books_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
fn local_cfg() -> Config {
    Config { base_url: "http://127.0.0.1:9/v1".into(), ..Config::default() }
}
fn hand_with_culture() -> Window {
    let book = poker_book();
    for seed in 1..40u64 {
        for w in [play(seed, |_| ('c', 0)), play(seed, |k| if k == 0 { ('r', 12) } else { ('c', 0) })] {
            let Some(b) = analysis::build_with_books(&w, 0, Mode::Review, Some(&book), &[], &local_cfg()) else { continue };
            if !b.books.as_ref().unwrap().culture_used.is_empty() {
                return w;
            }
        }
    }
    panic!("no hand with a fitting culture tag");
}

#[test]
fn books_the_prompt_holds_framework_sections_and_culture() {
    let (book, cfg) = (poker_book(), local_cfg());
    let w = hand_with_culture();
    let b = analysis::build_with_books(&w, 0, Mode::Review, Some(&book), &[], &cfg).unwrap();
    let p = b.request.prompt(&cfg);
    assert!(p.contains(book.framework.trim()), "the whole framework");
    let bg = b.books.as_ref().unwrap();
    println!("sections: {:?}\nculture: {:?}\ntags: {:?}\nchars: {}", bg.sections, bg.culture_used, bg.tags_matched, bg.text.len());
    assert!(bg.cut.is_empty(), "{:?}", bg.cut);
    assert!(bg.sections.iter().any(|s| s.starts_with("1.1 Required equity")), "{:?}", bg.sections);
    let ref_chars: usize = iq_books::reference::parse(&book.reference).iter().filter(|s| bg.sections.contains(&s.heading)).map(|s| s.text.len() + 2).sum();
    assert!(ref_chars <= iq_books::chars_for_tokens(analysis::REFERENCE_CAP_TOKENS), "{ref_chars}");
    assert!((1..=2).contains(&bg.culture_used.len()));
    assert!(p.contains("=== CULTURE ===") && p.contains("Rules of use") && p.contains("Tie every reference to the actual situation"));
    assert!(b.request.questions.iter().find(|q| q.id == "practice_point").unwrap().text.contains("CULTURE section"));
    let (i_fw, i_q) = (p.find("=== FRAMEWORK ===").unwrap(), p.find("QUESTIONS (answer only these").unwrap());
    assert!(i_fw < i_q);
}

#[test]
fn books_culture_choice_rotates_across_calls() {
    let (book, cfg) = (poker_book(), local_cfg());
    let w = hand_with_culture();
    let mut recent: Vec<String> = vec![];
    let mut seen: Vec<Vec<String>> = vec![];
    for _ in 0..3 {
        let b = analysis::build_with_books(&w, 0, Mode::Review, Some(&book), &recent, &cfg).unwrap();
        let used = b.books.unwrap().culture_used;
        assert!(!used.is_empty());
        iq_books::culture::push_recent(&mut recent, &used);
        seen.push(used);
    }
    assert_ne!(seen[0], seen[1], "{seen:?}");
    assert!(seen[1].iter().all(|n| !seen[0].contains(n)), "the second call skips the first call's entries: {seen:?}");
}

#[test]
fn books_cache_answers_a_repeat_without_a_model_call() {
    let f = good_server();
    let cfg = cfg(&f);
    let (book, cache) = (poker_book(), iq_books::cache::Cache::at(books_temp("cache")));
    let w = hand_with_culture();
    let client = Client::new(cfg.clone());
    let b1 = analysis::build_with_books(&w, 0, Mode::Review, Some(&book), &[], &cfg).unwrap();
    let (r1, hit1) = iq_books::cache::ask_cached(Some(&cache), &b1.cache_key, || client.analyze(&b1.request));
    assert!(!hit1 && r1.is_ok());
    let b2 = analysis::build_with_books(&w, 0, Mode::Review, Some(&book), &b1.books.as_ref().unwrap().culture_used, &cfg).unwrap();
    assert_eq!(b1.cache_key, b2.cache_key, "the culture choice is not part of the key");
    let (r2, hit2) = iq_books::cache::ask_cached(Some(&cache), &b2.cache_key, || client.analyze(&b2.request));
    assert!(hit2);
    assert_eq!(r1.unwrap(), r2.unwrap());
    assert_eq!(chat_calls(&f), 1, "no second model call");
    assert!(user_prompt(&f, 0).contains("=== FRAMEWORK ==="));
}

#[test]
fn books_missing_data_gives_the_old_prompt() {
    let cfg = local_cfg();
    let gone = iq_books::data_dir_with("poker", &|k| (k == "SGW_BOOKS_DIR").then(|| "/nonexistent/books".to_string()), None);
    assert!(iq_books::Book::load("poker", &gone).is_none());
    for (_, w) in corpus() {
        let b = analysis::build_with_books(&w, 0, Mode::Review, None, &[], &cfg).unwrap();
        let plain = analysis::build(&w, 0, Mode::Review).unwrap();
        assert!(b.books.is_none());
        assert_eq!(b.request.prompt(&cfg), plain.request.prompt(&cfg));
        assert_eq!(b.request.questions, plain.request.questions);
    }
}

#[test]
fn books_no_fitting_tag_gives_no_culture_text() {
    let d = books_temp("notag");
    let book = poker_book();
    std::fs::write(d.join("framework.md"), &book.framework).unwrap();
    std::fs::write(d.join("reference.md"), &book.reference).unwrap();
    let rules = book.culture.split("\n## 1.").next().unwrap();
    std::fs::write(d.join("culture.md"), format!("{rules}\n## 3. People\n1. **Nobody** -- an entry. Tags: unrelated-tag, nothing. Tie: none.\n")).unwrap();
    let nb = iq_books::Book::load("poker", &d).unwrap();
    let cfg = local_cfg();
    let b = analysis::build_with_books(&hand_with_culture(), 0, Mode::Review, Some(&nb), &[], &cfg).unwrap();
    let p = b.request.prompt(&cfg);
    assert!(b.books.unwrap().culture_used.is_empty());
    assert!(p.contains("=== FRAMEWORK ===") && !p.contains("CULTURE") && !p.contains("Rules of use") && !p.contains("Nobody"));
}

#[test]
fn a_preflop_decision_is_judged_as_a_preflop_spot() {
    use poker::analysis::fits_preflop;
    assert!(fits_preflop("A small pair from the cutoff can call one raise with deep stacks."));
    assert!(!fits_preflop("You have a flush draw and nine outs."));
    assert!(!fits_preflop("The board texture is dry."));
    assert!(fits_preflop("Return the favour: re-raise from the button."), "words inside words do not count");
    for (name, w) in corpus() {
        let b = analysis::build(&w, 0, Mode::Review).expect("built");
        let pre: Vec<_> = b.decisions.iter().filter(|d| d.street == "Preflop").collect();
        assert!(!pre.is_empty(), "hand {name} has a pre-flop decision");
        for d in &pre {
            let spot = d.spot.join(" ");
            for need in ["Position: ", "Before you: ", "Effective stack: ", "Your hand: "] {
                assert!(spot.contains(need), "hand {name}: {need:?} missing in {spot}");
            }
            assert!(fits_preflop(&spot), "hand {name}: post-flop words in the pre-flop spot: {spot}");
            let q = b.request.questions.iter().find(|q| q.id == d.qid).unwrap();
            assert!(q.text.contains("PRE-FLOP decision"), "{}", q.text);
        }
        for d in b.decisions.iter().filter(|d| d.street != "Preflop") {
            assert!(d.spot.join(" ").contains("Board: "), "a post-flop spot names the board");
            let q = b.request.questions.iter().find(|q| q.id == d.qid).unwrap();
            assert!(!q.text.contains("PRE-FLOP"), "{}", q.text);
        }
        assert!(b.request.system_role.contains("Before the flop there are no board cards"));
    }
    let f = good_server();
    let (_, w) = corpus().remove(2);
    let b = analysis::build(&w, 0, Mode::Review).unwrap();
    let mut v = Client::new(cfg(&f)).analyze(&b.request).unwrap();
    let d1 = b.decisions.iter().find(|d| d.street == "Preflop").unwrap().qid.clone();
    v[&d1] = json!({"best_action": "raise", "rating": "dubious", "reason": "Raise for value from this seat."});
    assert!(analysis::render(&b, &v).contains("Coach: Raise for value from this seat."));
    v[&d1] = json!({"best_action": "raise", "rating": "dubious", "reason": "The board gives you a flush draw with nine outs."});
    let text = analysis::render(&b, &v);
    assert!(!text.contains("nine outs") && !text.contains("Coach:"), "{text}");
    assert!(text.contains("Preflop - decision 1: raises to $12 (event 6)\n  Dubious: Queen-Four"), "{text}");
}

#[test]
fn the_analysis_is_short_with_and_without_the_model() {
    for (name, w) in corpus() {
        let b = analysis::build(&w, 0, Mode::Review).expect("built");
        let text = analysis::builtin(&b);
        assert!(text.starts_with(&analysis::builtin_title(&b)), "{text}");
        assert!(text.contains(", by the numbers: "), "{text}");
        for d in &b.decisions {
            let head = format!("{} - {}: {}", d.street, d.qid.replace('d', "decision "), d.action);
            let at = text.find(&head).unwrap_or_else(|| panic!("hand {name}: {head:?} missing in {text}"));
            let block: Vec<&str> = text[at..].lines().skip(1).take_while(|l| l.starts_with("  ")).collect();
            assert!((1..=2).contains(&block.len()), "hand {name}: {head}: {block:?}");
            assert!(block[0].contains('%') && block[0].contains("equity"), "the numbers: {block:?}");
            if d.street == "Preflop" {
                assert!(block.iter().all(|l| analysis::fits_preflop(l)), "hand {name}: post-flop words before the flop: {block:?}");
            }
        }
        assert!(text.contains("Biggest mistake (by the numbers): "), "{text}");
        assert!(text.contains("Practice point: "), "{text}");
        assert!(text.lines().count() <= 4 + 3 * b.decisions.len(), "{text}");
        assert!(text.lines().all(|l| l.chars().count() <= 320), "{text}");
        for gone in ["SPR", "margin", "computed:", "The spot:", "Next time:"] {
            assert!(!text.contains(gone), "{gone:?} in {text}");
        }
        for d in &b.decisions {
            let q = b.request.questions.iter().find(|q| q.id == d.qid).unwrap();
            assert!(q.text.contains("ONE short sentence"), "{}", q.text);
        }
        assert!(!b.request.questions.iter().any(|q| q.id.starts_with("next_")));
        let pp = b.request.questions.iter().find(|q| q.id == "practice_point").unwrap();
        assert!(pp.text.contains("ONE short sentence"), "{}", pp.text);
        assert!(b.request.system_role.contains("Be brief"));
    }
    assert_eq!(analysis::answer_config(Config::default()).max_tokens, analysis::ANSWER_TOKENS);
    assert_eq!(analysis::answer_config(Config { max_tokens: 16000, ..Config::default() }).max_tokens, 16000);
    let f = good_server();
    let (_, w) = corpus().remove(2);
    let b = analysis::build(&w, 0, Mode::Review).unwrap();
    let mut v = Client::new(analysis::answer_config(cfg(&f))).analyze(&b.request).unwrap();
    {
        let log = f.log.lock().unwrap();
        let body = &log.iter().find(|(p, _)| p.ends_with("chat/completions")).unwrap().1;
        assert_eq!(body["max_tokens"], 8192);
    }
    v["d1"] = json!({"best_action": "fold", "rating": "dubious", "reason": "Fold: 19% is well short of the 40% the call needs. A raise needs folds. Two players called already. They will call again."});
    v["practice_point"] = json!("Value-bet top pair on a dry board. 74% is far ahead. Checking three times gave free cards. More words.");
    let text = analysis::render(&b, &v);
    assert!(text.contains("  Coach: Fold: 19% is well short of the 40% the call needs. (the coach would fold)\n"), "{text}");
    assert!(text.contains("Practice point: Value-bet top pair on a dry board. 74% is far ahead.\n"), "{text}");
    v["practice_point"] = json!("word ".repeat(80));
    let text = analysis::render(&b, &v);
    let pp = text.lines().find(|l| l.starts_with("Practice point: ")).unwrap();
    assert!(!pp.contains("word") && pp.len() < 300, "{pp}");
}

#[test]
fn no_raise_is_asked_for_when_none_was_possible() {
    use poker::analysis::Verdict;
    let v = Verdict::compute("call", 67, 400, 65, 0.78);
    assert!(!v.can_raise && !v.flagged && !v.character.starts_with("passive"), "{v:?}");
    assert!(v.contradiction("raise", "dubious").is_some_and(|c| c.contains("no raise was possible")));
    let v = Verdict::compute("call", 0, 400, 300, 0.9).raise_possible(false);
    assert!(!v.flagged && v.character.starts_with("check (no raise"), "{v:?}");
    let v = Verdict::compute("call", 20, 400, 300, 0.8).raise_possible(true);
    assert!(v.can_raise && v.flagged && v.character.starts_with("passive"), "{v:?}");
}
