// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::logic::{DecisionJournal, Json, SessionStats};
use poker::pystats::Num;
use poker::rng::PyRandom;
use poker::trainers::*;
use serde_json::Value;

fn peek(rng: &PyRandom) -> f64 {
    rng.clone().random()
}

fn num(v: &Value) -> Num {
    match v.as_i64() {
        Some(i) if v.is_i64() => Num::I(i),
        _ => Num::F(v.as_f64().unwrap()),
    }
}

fn s(v: &Value) -> String {
    v.as_str().unwrap().to_string()
}

fn lines(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(s).collect()
}

fn btn_is(b: &Btn, v: &Value) -> bool {
    b.text == v[0].as_str().unwrap() && b.enabled == v[1].as_bool().unwrap()
}

struct Tally {
    n: usize,
    bad: usize,
}

impl Tally {
    fn check(&mut self, ok: bool, what: impl FnOnce() -> String) {
        self.n += 1;
        if !ok {
            self.bad += 1;
            if self.bad <= 12 {
                eprintln!("MISMATCH {}", what());
            }
        }
    }
}

#[test]
fn trainers_match_python() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/poker/trainers_corpus.jsonl");
    let text = std::fs::read_to_string(path).unwrap();
    let mut t = Tally { n: 0, bad: 0 };
    let mut counts: std::collections::BTreeMap<String, usize> = Default::default();
    for line in text.lines() {
        let r: Value = poker::plain::plain_value(serde_json::from_str(line).unwrap());
        let kind = r["k"].as_str().unwrap().to_string();
        *counts.entry(kind.clone()).or_default() += 1;
        match kind.as_str() {
            "akq" => {
                let seed = r["seed"].as_u64().unwrap();
                let mut rng = PyRandom::new(seed as u128);
                let mut g = Akq::new();
                let mut seen = 0;
                for (i, st) in r["steps"].as_array().unwrap().iter().enumerate() {
                    if i > 0 {
                        match st["op"].as_str().unwrap() {
                            "deal" => g.deal(&mut rng),
                            "a" => g.act("bet", &mut rng),
                            _ => g.act("check", &mut rng),
                        }
                    }
                    let ok = g.state == st["state"].as_str().unwrap()
                        && g.score == st["score"].as_str().unwrap()
                        && btn_is(&g.act_a, &st["a"])
                        && btn_is(&g.act_b, &st["b"])
                        && btn_is(&g.act_c, &st["c"])
                        && g.deal_btn == st["deal"].as_bool().unwrap();
                    t.check(ok, || format!("akq seed {seed} step {i}: {:?} / {:?}", g.state, st["state"]));
                    if i > 0 {
                        let want = lines(&st["log"]);
                        t.check(g.log[seen..] == want[..], || format!("akq seed {seed} step {i} log {:?} vs {want:?}", &g.log[seen..]));
                        seen = g.log.len();
                        let w: f64 = st["rng"].as_str().unwrap().parse().unwrap();
                        t.check(peek(&rng).to_bits() == w.to_bits(), || format!("akq seed {seed} step {i} rng"));
                    }
                }
            }
            "jam" => {
                let seed = r["seed"].as_u64().unwrap();
                let mut rng = PyRandom::new(seed as u128);
                let mut j = JamOrFold::new(&mut rng);
                let mut seen = 0;
                for (i, st) in r["steps"].as_array().unwrap().iter().enumerate() {
                    if i > 0 {
                        j.answer(st["choice"].as_str().unwrap());
                        let want = lines(&st["log"]);
                        t.check(j.feedback[seen..] == want[..], || format!("jam seed {seed} step {i} log {:?} vs {want:?}", &j.feedback[seen..]));
                        seen = j.feedback.len();
                        t.check(j.score == st["score"].as_str().unwrap(), || format!("jam score {i}"));
                        j.next(&mut rng);
                    }
                    t.check(j.scenario == st["scenario"].as_str().unwrap(), || format!("jam seed {seed} step {i} scenario {:?} vs {:?}", j.scenario, st["scenario"]));
                    let c = j.current.as_ref().unwrap();
                    let cur = &st["cur"];
                    t.check(
                        c.stack == cur[0].as_i64().unwrap()
                            && c.pct.to_bits() == cur[2].as_f64().unwrap().to_bits()
                            && c.push_band.to_bits() == cur[3].as_f64().unwrap().to_bits()
                            && c.truth == cur[4].as_str().unwrap(),
                        || format!("jam seed {seed} step {i} scenario numbers"),
                    );
                    let w: f64 = st["rng"].as_str().unwrap().parse().unwrap();
                    t.check(peek(&rng).to_bits() == w.to_bits(), || format!("jam seed {seed} step {i} rng"));
                }
            }
            "indiff" => {
                let (b, p, x) = indifference(r["bet"].as_i64().unwrap(), r["bluff"].as_i64().unwrap());
                t.check(b == r["bet_lbl"].as_str().unwrap() && p == r["bluff_lbl"].as_str().unwrap() && x == r["text"].as_str().unwrap(), || {
                    format!("indiff bet {} bluff {}:\n{x}\n{}", r["bet"], r["bluff"], r["text"])
                });
            }
            "mtt" => {
                let seed = r["seed"].as_u64().unwrap();
                let mut rng = PyRandom::new(seed as u128);
                let mut m = MttDrill::new(&mut rng);
                let mut seen = 0;
                for (i, st) in r["steps"].as_array().unwrap().iter().enumerate() {
                    if i > 0 {
                        m.answer(st["choice"].as_str().unwrap());
                        let want = lines(&st["log"]);
                        t.check(m.feedback[seen..] == want[..], || format!("mtt seed {seed} step {i} log {:?} vs {want:?}", &m.feedback[seen..]));
                        seen = m.feedback.len();
                        m.next(&mut rng);
                    }
                    t.check(m.scenario == st["scenario"].as_str().unwrap(), || format!("mtt seed {seed} step {i}: {:?} vs {:?}", m.scenario, st["scenario"]));
                    let w: f64 = st["rng"].as_str().unwrap().parse().unwrap();
                    t.check(peek(&rng).to_bits() == w.to_bits(), || format!("mtt seed {seed} step {i} rng"));
                }
            }
            "variance" => {
                let mut st = SessionStats::new(r["lh"].as_i64().unwrap(), r["lp"].as_f64().unwrap(), r["ls"].as_f64().unwrap());
                st.bb_amount = r["bb"].as_f64().unwrap();
                st.hand_results = r["results"].as_array().unwrap().iter().map(num).collect();
                let got = variance_body(&st, r["bankroll"].as_i64().unwrap() as f64);
                t.check(got == r["text"].as_str().unwrap(), || format!("variance:\n{got}\n{}", r["text"]));
            }
            "handclass" => {
                let stats: Vec<(String, ClassStat)> = r["stats"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|e| {
                        let d = &e[1];
                        (
                            s(&e[0]),
                            ClassStat {
                                hands_seen: d["hands_seen"].as_i64().unwrap(),
                                hands_played: d["hands_played"].as_i64().unwrap(),
                                hands_won: d["hands_won"].as_i64().unwrap(),
                                hands_lost: d["hands_lost"].as_i64().unwrap(),
                                net_cash: num(&d["net_cash"]),
                            },
                        )
                    })
                    .collect();
                let got = hand_class_table(&stats, r["bb"].as_f64().unwrap());
                t.check(got == r["text"].as_str().unwrap(), || format!("handclass:\n{got}\n{}", r["text"]));
            }
            "mindset" => {
                let mut stats = SessionStats::new(0, 0.0, 0.0);
                stats.bb_amount = 2.0;
                let mut j = DecisionJournal::default();
                for (i, op) in r["ops"].as_array().unwrap().iter().enumerate() {
                    match op["op"].as_str().unwrap() {
                        "init" => t.check(Mindset::initial_emotion(&stats) == op["emo"].as_i64().unwrap(), || "mindset initial emotion".into()),
                        "emo" => Mindset::log_emotion(&mut stats, op["r"].as_i64().unwrap()),
                        "note" => {
                            Mindset::save_note(&mut j, op["t"].as_str().unwrap());
                        }
                        "blank" => {
                            t.check(!Mindset::save_note(&mut j, "   "), || "blank note refused".into());
                        }
                        "hand" => {
                            stats.hand_results.push(num(&op["p"]));
                            stats.lifetime_hands += 1;
                        }
                        _ => stats.record_decision_time(op["d"].as_f64().unwrap()),
                    }
                    let got = Mindset::body(&j, &stats);
                    t.check(got == op["text"].as_str().unwrap(), || format!("mindset op {i} {}:\n{got}\n{}", op["op"], op["text"]));
                }
            }
            "calibration" => {
                let mut j = DecisionJournal::default();
                for e in r["entries"].as_array().unwrap() {
                    let h = e[0].as_i64().unwrap();
                    j.record("", vec![("predicted_equity".into(), Json::Float(e[1].as_f64().unwrap())), ("hand_number".into(), Json::Int(h))]);
                    if !e[2].is_null() {
                        let res = if e[2].is_i64() { Json::Int(e[2].as_i64().unwrap()) } else { Json::Float(e[2].as_f64().unwrap()) };
                        j.attach_result(h, res);
                    }
                }
                let got = calibration_body(&j);
                t.check(got == r["text"].as_str().unwrap(), || format!("calibration:\n{got}\n{}", r["text"]));
            }
            "range" => {
                let got = range_narrowing(&lines(&r["history"]));
                t.check(got == r["text"].as_str().unwrap(), || format!("range:\n{got}\n{}", r["text"]));
            }
            "tilt" => {
                let mut stats = SessionStats::new(0, 0.0, 0.0);
                for d in r["times"].as_array().unwrap() {
                    stats.record_decision_time(d.as_f64().unwrap());
                }
                let got = tilt_text(&stats);
                t.check(got == r["text"].as_str().unwrap(), || format!("tilt:\n{got}\n{}", r["text"]));
            }
            other => panic!("unknown record {other}"),
        }
    }
    eprintln!("trainers corpus: {} checks over {:?}, {} mismatches", t.n, counts, t.bad);
    assert_eq!(t.bad, 0);
    assert!(t.n > 5000);
}
