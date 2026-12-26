// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::advisor::*;
use poker::cards::Card;
use poker::game::{Game, Player};
use poker::logic::*;
use poker::pystats::Num;
use poker::rng::PyRandom;
use serde_json::Value;
use std::collections::HashMap;

fn fl(v: &Value) -> f64 {
    match v {
        Value::String(s) if s.starts_with("f:") => f64::from_bits(u64::from_str_radix(&s[2..], 16).unwrap()),
        Value::Number(n) => n.as_i64().map(|i| i as f64).unwrap_or_else(|| n.as_f64().unwrap()),
        other => panic!("not a number: {other:?}"),
    }
}
fn num(v: &Value) -> Num {
    match v {
        Value::String(s) if s.starts_with("f:") => Num::F(fl(v)),
        Value::Number(n) => Num::I(n.as_i64().unwrap()),
        other => panic!("not a Num: {other:?}"),
    }
}
fn opt<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    v.get(k).filter(|x| !x.is_null())
}
fn s(v: &Value) -> String {
    v.as_str().unwrap().to_string()
}
fn strs(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(s).collect()
}
fn opps(v: &Value) -> Vec<Opp> {
    v.as_array().unwrap().iter().map(|o| Opp { name: s(&o["name"]), style: s(&o["style"]) }).collect()
}
fn ctx_from(v: &Value) -> Ctx {
    let mut c = Ctx::default();
    c.hero_hand = opt(v, "hero_hand").map(strs);
    c.street = opt(v, "street").map(s);
    c.equity = opt(v, "equity").map(fl);
    c.pot = opt(v, "pot").map(num);
    c.pot_odds = opt(v, "pot_odds").map(fl);
    c.to_call = opt(v, "to_call").map(num);
    c.num_opponents = opt(v, "num_opponents").map(|x| x.as_i64().unwrap());
    c.opponents = opt(v, "opponents").map(opps);
    c.players = opt(v, "players").map(opps);
    c.board = opt(v, "board").map(strs);
    c.texture = opt(v, "texture").and_then(|t| {
        let o = t.as_object().unwrap();
        if o.is_empty() {
            None
        } else {
            Some(Texture {
                texture: o.get("texture").map(s),
                flush: o.get("flush").map(s),
                straight: o.get("straight").map(s),
            })
        }
    });
    c.hero_stack = opt(v, "hero_stack").map(num);
    c.hero_position = opt(v, "hero_position").map(s);
    c.implied_odds = opt(v, "implied_odds").map(fl);
    c.current_bet = opt(v, "current_bet").map(num);
    c.bb_amount = opt(v, "bb_amount").map(num);
    c.no_peek_equity = opt(v, "no_peek_equity").map(fl);
    c
}
fn json_from(v: &Value) -> Json {
    match v {
        Value::Null => Json::Null,
        Value::Bool(b) => Json::Bool(*b),
        Value::Number(n) => Json::Int(n.as_i64().unwrap()),
        Value::String(x) if x.starts_with("f:") && x.len() == 18 && u64::from_str_radix(&x[2..], 16).is_ok() => Json::Float(fl(v)),
        Value::String(x) => Json::Str(x.clone()),
        Value::Array(a) => Json::List(a.iter().map(json_from).collect()),
        Value::Object(o) => Json::Obj(o.iter().map(|(k, x)| (k.clone(), json_from(x))).collect()),
    }
}
fn same_f(a: f64, b: &Value) -> bool {
    a.to_bits() == fl(b).to_bits()
}

#[derive(Default)]
struct Tally {
    n: usize,
    bad: usize,
}

#[test]
fn logic_and_advisor_match_python() {
    let path = format!("{}/../../../tools/poker/logic_corpus.jsonl", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).unwrap();
    let recs: Vec<Value> = text.lines().map(|l| poker::plain::plain_value(serde_json::from_str(l).unwrap())).collect();
    let mut tally: HashMap<String, Tally> = HashMap::new();
    let mut shown: HashMap<String, usize> = HashMap::new();

    let mut events: HashMap<i64, Vec<Value>> = HashMap::new();
    for r in &recs {
        if r["fn"] == "opponent_events" {
            events.insert(r["in"]["match"].as_i64().unwrap(), r["out"].as_array().unwrap().clone());
        }
    }
    let mut models: HashMap<i64, (OpponentModel, usize)> = HashMap::new();
    let mut sessions: HashMap<i64, SessionStats> = HashMap::new();

    for r in &recs {
        let fname = r["fn"].as_str().unwrap().to_string();
        let i = &r["in"];
        let o = &r["out"];
        let (ok, desc): (bool, String) = match fname.as_str() {
            "classify_board" => {
                let t = classify_board(&strs(&i["board"]));
                let mut ok = o["label"] == t.label.as_str() && o["cbet"] == t.cbet.as_str();
                match t.flags {
                    Some((p, f, c)) => ok &= o["paired"] == p && o["flushy"] == f && o["connected"] == c,
                    None => ok &= o.as_object().unwrap().len() == 2,
                }
                (ok, format!("{t:?}"))
            }
            "hand_strength_percentile" => {
                let v = hand_strength_percentile(&strs(&i["hole"]));
                (same_f(v, o), format!("{v}"))
            }
            "hand_key" => {
                let v = hand_to_range_notation(&strs(&i["hole"]));
                let ok = match &v {
                    Some(x) => o == x.as_str(),
                    None => o.is_null(),
                };
                (ok, format!("{v:?}"))
            }
            "strategy_advice" => {
                let v = get_strategy_advice(fl(&i["equity"]), &s(&i["street"]), &strs(&i["hole"]), &strs(&i["board"]));
                (o == v.as_str(), v)
            }
            "strategy_advice_v2" => {
                let v = get_strategy_advice_v2(&ctx_from(&i["ctx"]));
                (o == v.as_str(), v)
            }
            "pot_odds_header" => {
                let v = build_pot_odds_header(&ctx_from(&i["ctx"]));
                (o == v.as_str(), v)
            }
            "card_advice" => {
                let hist: Option<Vec<(String, History169)>> = if i["has_window"].as_bool().unwrap() {
                    Some(
                        i["history"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|e| {
                                let nm = s(&e[0]);
                                let hs: History169 = vec![(
                                    String::new(),
                                    e[1].as_array()
                                        .unwrap()
                                        .iter()
                                        .map(|t| HandCounts {
                                            seen: t[0].as_i64().unwrap(),
                                            played: t[1].as_i64().unwrap(),
                                            raised: t[2].as_i64().unwrap(),
                                        })
                                        .collect(),
                                )];
                                (nm, hs)
                            })
                            .collect(),
                    )
                } else {
                    None
                };
                let src = SetupSource { history: hist.as_deref() };
                let v = build_card_advice(&ctx_from(&i["ctx"]), &s(&i["hand_key"]), fl(&i["bb"]), &src);
                (o == v.as_str(), v)
            }
            "opponent_advice" => {
                let f = &i["fiona"];
                let fh = StyleHistory {
                    vpip: 0,
                    pfr: 0,
                    hands: f["hands"].as_i64().unwrap(),
                    aggression: f["aggression"].as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect(),
                };
                let v = get_opponent_advice(&fh, &s(&i["style"]), i["n"].as_i64().unwrap(), opt(i, "name").map(|x| x.as_str().unwrap()));
                (o == v.as_str(), v)
            }
            "tells_for" => {
                let st = TellState {
                    decision_times: opt(i, "dt").map(|a| a.as_array().unwrap().iter().map(fl).collect()),
                    last_action: opt(i, "last").map(s),
                    bet_sizes_bb: opt(i, "bets").map(|a| a.as_array().unwrap().iter().map(fl).collect()),
                    history: i["hist"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|t| HandCounts { seen: t[0].as_i64().unwrap(), played: t[1].as_i64().unwrap(), raised: t[2].as_i64().unwrap() })
                        .collect(),
                    shown: opt(i, "shown").map(strs),
                };
                let v = tells_for(&st);
                (o == v.as_str(), v)
            }
            "action_title" => {
                let rows: Vec<StatRow> = i["rows"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| StatRow {
                        god_equity: if r[1].is_null() { None } else { Some(fl(&r[1])) },
                        equity: if r[2].is_null() { None } else { Some(fl(&r[2])) },
                        pot_odds: fl(&r[3]),
                        is_active: r[4].as_bool().unwrap(),
                        is_hero: r[5].as_bool().unwrap(),
                    })
                    .collect();
                let v = action_title(&rows, i["god"].as_bool().unwrap(), i["tells"].as_bool().unwrap());
                (o == v.as_str(), v)
            }
            "hero_action_ev" => {
                let players: Vec<Player> = i["players"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|p| {
                        let mut q = Player::new(&s(&p["name"]), &s(&p["style"]));
                        q.stack = p["stack"].as_i64().unwrap();
                        q.active = p["active"].as_bool().unwrap();
                        q.bet_in_round = p["bet"].as_i64().unwrap();
                        q.hand = strs(&p["hand"]).iter().map(|c| Card::parse(c).unwrap()).collect();
                        q
                    })
                    .collect();
                let mut g = Game::new(players);
                g.pot = i["pot"].as_i64().unwrap();
                g.current_bet = i["current_bet"].as_i64().unwrap();
                g.board = strs(&i["board"]).iter().map(|c| Card::parse(c).unwrap()).collect();
                let mut rng = PyRandom::new(i["seed"].as_u64().unwrap() as u128);
                let ra = fl(&i["raise"]);
                let eq = opt(i, "equity").map(fl);
                let action = s(&i["action"]).chars().next().unwrap();
                let v = hero_action_ev(&g, i["seat"].as_u64().unwrap() as usize, fl(&i["bb"]), action, ra, eq, &mut rng);
                (same_f(v, o), format!("{v}"))
            }
            "card_keys" => {
                let k = s(&i["key"]);
                let (t, d) = (card_tier(&k), card_combo_description(&k));
                (o["tier"].as_i64().unwrap() == t && o["desc"] == d.as_str(), format!("{t} {d}"))
            }
            "open_size" => {
                let v = card_open_size(&s(&i["pos"]), fl(&i["bb"]));
                (o == v.as_str(), v)
            }
            "sklansky_distance" => {
                let amt = |k: &str| fl(&i[k]);
                let v = sklansky_distance(&s(&i["a"]), amt("aa"), &s(&i["p"]), amt("pa"), if i["pot"].is_null() { 0.0 } else { amt("pot") });
                (same_f(v, o), format!("{v}"))
            }
            "nash_push_pct" => {
                let v = nash_push_pct(fl(&i["s"]));
                (same_f(v, o), format!("{v}"))
            }
            "session" => {
                let id = i["id"].as_i64().unwrap();
                let st = sessions
                    .entry(id)
                    .or_insert_with(|| SessionStats::new(i["lh"].as_i64().unwrap(), fl(&i["lp"]), fl(&i["lq"])));
                st.bb_amount = fl(&i["bb"]);
                for op in i["ops"].as_array().unwrap() {
                    if op[0] == "h" {
                        st.record_hand_result(num(&op[1]));
                    } else {
                        st.record_decision_time(fl(&op[1]));
                    }
                }
                let ci = st.edge_confidence_interval();
                let ror: Vec<Option<f64>> = [250.0, 1000.0, 5000.0].iter().map(|b| st.risk_of_ruin(*b)).collect();
                let tilt = tilt_score(st);
                let mut ok = o["hands"].as_u64().unwrap() as usize == st.session_hands();
                ok &= same_f(st.session_bb_per_100(), &o["bb100"]);
                ok &= same_f(st.session_std(), &o["std"]);
                ok &= same_f(st.lifetime_bb_per_100(), &o["lbb100"]);
                ok &= same_f(st.lifetime_std(), &o["lstd"]);
                ok &= same_f(ci.0, &o["ci"][0]) && same_f(ci.1, &o["ci"][1]);
                for (k, v) in ror.iter().enumerate() {
                    ok &= match v {
                        Some(x) => same_f(*x, &o["ror"][k]),
                        None => o["ror"][k].is_null(),
                    };
                }
                ok &= same_f(st.kelly_fraction(), &o["kelly"]);
                ok &= o["tilt"][0].as_i64().unwrap() == tilt.0 && o["tilt"][1] == tilt.1.as_str();
                (
                    ok,
                    format!(
                        "bb100 {} std {} lbb100 {} lstd {} ci {:?} ror {:?} kelly {} tilt {:?}",
                        st.session_bb_per_100(),
                        st.session_std(),
                        st.lifetime_bb_per_100(),
                        st.lifetime_std(),
                        ci,
                        ror,
                        st.kelly_fraction(),
                        tilt
                    ),
                )
            }
            "journal" => {
                let mut j = DecisionJournal::default();
                let mut lines: Vec<String> = vec![];
                for op in i["ops"].as_array().unwrap() {
                    if op[0] == "rec" {
                        let fields: Vec<(String, Json)> = match json_from(&op[1]) {
                            Json::Obj(v) => v,
                            _ => unreachable!(),
                        };
                        lines.push(j.record("2026-01-02T03:04:05.678901", fields));
                    } else {
                        let hn = op[1].as_i64().unwrap();
                        let res = json_from(&op[2]);
                        j.attach_result(hn, res);
                    }
                }
                let want_lines = strs(&o["lines"]);
                let want_pending = strs(&o["pending"]);
                let got_pending: Vec<String> = j.pending.iter().map(|e| Json::Obj(e.clone()).dumps()).collect();
                let pred = j.session_predictions();
                let want_pred = o["pred"].as_array().unwrap();
                let mut ok = lines == want_lines && got_pending == want_pending && pred.len() == want_pred.len();
                if ok {
                    for (k, (p, y)) in pred.iter().enumerate() {
                        ok &= same_f(*p, &want_pred[k][0]) && same_f(*y, &want_pred[k][1]);
                    }
                }
                (ok, format!("{lines:?}\n{pred:?}"))
            }
            "opponents" => {
                let m = i["match"].as_i64().unwrap();
                let names = strs(&i["names"]);
                let upto = i["upto"].as_u64().unwrap() as usize;
                let ev = &events[&m];
                let entry = models.entry(m).or_insert_with(|| (OpponentModel::default(), 0));
                while entry.1 < upto {
                    let e = &ev[entry.1];
                    if e[0] == "a" {
                        let nm = &names[e[1].as_u64().unwrap() as usize];
                        entry.0.record_action(nm, &s(&e[2]), &s(&e[3]), e[4].as_bool().unwrap(), e[5].as_bool().unwrap());
                    } else {
                        entry.0.record_hand(&names[e[1].as_u64().unwrap() as usize]);
                    }
                    entry.1 += 1;
                }
                let om = &entry.0;
                let levels: Vec<i64> = names.iter().map(|n| om.level_of(n)).collect();
                let leaks: Vec<Option<String>> = names.iter().map(|n| om.biggest_leak(n)).collect();
                let want_levels: Vec<i64> = o["levels"].as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect();
                let want_leaks: Vec<Option<String>> = o["leaks"].as_array().unwrap().iter().map(|x| x.as_str().map(|y| y.to_string())).collect();
                let ok = levels == want_levels
                    && leaks == want_leaks
                    && o["json"] == om.to_json().as_str()
                    && o["unknown"][0].as_i64().unwrap() == om.level_of("nobody")
                    && o["unknown"][1].is_null()
                    && om.biggest_leak("nobody").is_none();
                (ok, format!("{levels:?} {leaks:?}\n{}", om.to_json()))
            }
            "opponent_events" => continue,
            other => panic!("unknown fn {other}"),
        };
        let t = tally.entry(fname.clone()).or_default();
        t.n += 1;
        if !ok {
            t.bad += 1;
            let c = shown.entry(fname.clone()).or_default();
            if *c < 3 {
                *c += 1;
                eprintln!("MISMATCH {fname}\n in:   {}\n rust: {desc}\n py:   {}", i, o);
            }
        }
    }
    let mut total = 0;
    let mut bad = 0;
    let mut names: Vec<&String> = tally.keys().collect();
    names.sort();
    for n in names {
        let t = &tally[n];
        eprintln!("{n:28} compared {:6}  mismatching {}", t.n, t.bad);
        total += t.n;
        bad += t.bad;
    }
    eprintln!("TOTAL compared {total}, mismatching {bad}");
    assert_eq!(bad, 0);
}
