// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::grids::{history_paint_ops, RangeGrid};
use poker::logic::json_str;
use poker::pystats::float_repr;
use poker::rng::PyRandom;
use poker::tom::*;
use serde_json::Value;

fn fnv(b: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &c in b {
        h ^= c as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}
fn hh(t: &str) -> String {
    format!("{}:{:016x}", t.len(), fnv(t.as_bytes()))
}
fn f(x: f64) -> String {
    format!("f:{:016x}", x.to_bits())
}
fn fo(x: Option<f64>) -> String {
    x.map(f).unwrap_or_else(|| "None".into())
}
fn io(x: Option<i64>) -> String {
    x.map(|v| v.to_string()).unwrap_or_else(|| "None".into())
}
fn canon_items(r: &Range) -> String {
    r.iter().map(|(k, v)| format!("{k}={}", f(v))).collect::<Vec<_>>().join(";")
}
fn norm(t: &str, ambig: bool) -> String {
    if !ambig {
        return t.to_string();
    }
    let mut out = String::new();
    let mut rest = t;
    while let Some(p) = rest.find("flush draw on ") {
        let a = p + "flush draw on ".len();
        out.push_str(&rest[..a]);
        let b: Vec<char> = rest[a..].chars().take(2).collect();
        if b.len() == 2 && "shdc".contains(b[0]) && b[1] == ' ' {
            out.push('?');
            rest = &rest[a + 1..];
        } else {
            rest = &rest[a..];
        }
    }
    out.push_str(rest);
    out
}
fn s(v: &Value) -> String {
    v.as_str().unwrap().to_string()
}
fn strs(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(s).collect()
}
fn i(v: &Value) -> i64 {
    v.as_i64().unwrap()
}
fn fl(v: &Value) -> f64 {
    match v {
        Value::String(x) if x.starts_with("f:") => f64::from_bits(u64::from_str_radix(&x[2..], 16).unwrap()),
        Value::Number(n) => n.as_f64().unwrap(),
        o => panic!("float? {o:?}"),
    }
}

fn plist(v: &Value) -> PlayerHist {
    let mut out = vec![];
    for (hand, c) in v.as_object().unwrap() {
        out.push((
            hand.clone(),
            Cell169 {
                seen: i(&c["seen"]),
                played: i(&c["played"]),
                raised: i(&c["raised"]),
                called: i(&c["called"]),
                folded: i(&c["folded"]),
                won: i(&c["won"]),
                lost: i(&c["lost"]),
                net_cash: i(&c["net_cash"]),
            },
        ));
    }
    out
}

fn window_of(sess: &Value) -> Option<WindowCtx> {
    let w = &sess["win"];
    if w.is_null() {
        return None;
    }
    let mut ctx = WindowCtx::default();
    for (name, h) in w["hist"].as_object().unwrap() {
        ctx.history.players.push((name.clone(), plist(h)));
    }
    let bankroll = i(&sess["bankroll"]) as f64;
    let hub = &w["hub"];
    if !hub.is_null() {
        let stats = &hub["stats"];
        ctx.hub = Some(HubInfo {
            tilt_score: hub["tilt"].as_i64(),
            stats: if stats.is_null() {
                None
            } else {
                Some(HubStats {
                    bankroll,
                    ror: if stats["ror"].is_null() { None } else { Some(stats["ror"].as_f64().unwrap()) },
                    lifetime_hands: i(&stats["hands"]),
                    ror_min_hands: i(&stats["min"]),
                })
            },
        });
    }
    ctx.hero_aggressive_acts = i(&w["agg"]);
    ctx.hero_passive_acts = i(&w["pas"]);
    ctx.hero_realized_sum = w["rsum"].as_f64().unwrap();
    ctx.hero_raw_equity_sum = w["raw"].as_f64().unwrap();
    ctx.hero_equity_n = i(&w["n"]);
    Some(ctx)
}

#[test]
fn tom_matches_python() {
    let path = std::env::var("TOM_CORPUS").unwrap_or_else(|_| format!("{}/../../../tools/poker/tom_corpus.jsonl", env!("CARGO_MANIFEST_DIR")));
    let text = std::fs::read_to_string(path).unwrap();
    let mut st = TomState { raise_level_fix: false, adapt_fix: false, ..TomState::default() };
    let mut rng = PyRandom::new(0);
    let mut win: Option<WindowCtx> = None;
    let mut sess = Value::Null;
    let (mut n, mut bad, mut grids, mut hgrids) = (0usize, 0usize, 0usize, 0usize);
    let mut shown = 0;
    let mut cov: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for line in text.lines() {
        let rec: Value = poker::plain::plain_value(serde_json::from_str(line).unwrap());
        if rec["t"] == "session" {
            st = TomState { raise_level_fix: false, adapt_fix: false, ..TomState::default() };
            st.range_mode = s(&rec["mode"]);
            st.use_visible_cards_only = rec["vis"].as_bool().unwrap();
            rng = PyRandom::new(i(&rec["seed"]) as u128);
            win = window_of(&rec);
            sess = rec;
            continue;
        }
        let inp = &rec["in"];
        let players: Vec<PlayerIn> = inp["players"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| PlayerIn {
                name: s(&p["name"]),
                style: s(&p["style"]),
                active: p["active"].as_bool().unwrap(),
                stack: i(&p["stack"]),
                total_invested: i(&p["inv"]),
                hand: strs(&p["hand"]),
            })
            .collect();
        let board = strs(&inp["board"]);
        let hero: Vec<String> = if inp["hero"].is_null() { vec![] } else { strs(&inp["hero"]) };
        let hist = strs(&inp["hist"]);
        let sa: StreetActions = inp["sa"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), strs(v))).collect();
        let street = s(&inp["street"]);
        let pos = s(&inp["pos"]);
        let ui = UpdateIn {
            players: &players,
            street: &street,
            board: &board,
            hero_hand: &hero,
            action_history: &hist,
            pot: inp["pot"].as_i64(),
            current_bet: i(&inp["cb"]),
            hero_bet: i(&inp["hb"]),
            hero_position: &pos,
            bb_amount: i(&inp["bb"]),
            street_actions: Some(&sa),
            window: win.as_ref(),
        };
        let out = st.update_analysis(&ui, &mut rng);
        let ambig = !board.is_empty() && (3..=4).contains(&board.len()) && street != "River" && suit_order_ambiguous(&board);
        let mut lines: Vec<String> = vec![];
        let mut grid_of: Vec<(String, RangeGrid)> = vec![];
        for t in &out.tabs {
            let mut g = RangeGrid::new();
            g.set_range(&t.range, if t.board_hits.is_empty() { None } else { Some(&t.board_hits) });
            lines.push(format!(
                "t|{}|{}|{}|{}|{}:{}|{}:{}|{}|{}",
                t.name,
                json_str(&t.notation),
                json_str(&norm(&headline_of(&t.explanation), ambig)),
                hh(&norm(&t.explanation, ambig)),
                t.range.len(),
                hh(&canon_items(&t.range)),
                t.board_hits.len(),
                hh(&canon_items(&t.board_hits)),
                hh(&canon_items(&g.weights)),
                hh(&canon_items(&g.board_hits))
            ));
            grid_of.push((t.name.clone(), g));
        }
        for (k, pat) in [
            ("spike", "[Spike"),
            ("calibration", "[Session calibration"),
            ("aggression", "[Aggression"),
            ("3-bet", "3-bet preflop"),
            ("4-bet", "4-bet preflop"),
            ("5-bet+", "5-bet+"),
            ("board connection", "Range narrowed by board"),
            ("betting pattern", "BETTING PATTERN"),
            ("possible outs", "POSSIBLE OUTS"),
            ("folded", "[FOLDED]"),
            ("awaiting", "(awaiting action)"),
        ] {
            if out.tabs.iter().any(|t| t.explanation.contains(pat) || t.notation.contains(pat)) {
                *cov.entry(k).or_default() += 1;
            }
        }
        if out.dashboard.is_some() {
            *cov.entry("dashboard").or_default() += 1;
        }
        if out.equity_label.contains("vs Actual") {
            *cov.entry("vs Actual").or_default() += 1;
        }
        if out.outs_label.contains("to hit") {
            *cov.entry("outs").or_default() += 1;
        }
        if out.scare_cards_label.contains("(straight)") {
            *cov.entry("scare straight").or_default() += 1;
        }
        if st.fiona_history.adjusted_range().is_some() {
            *cov.entry("fiona override").or_default() += 1;
        }
        let hv = out.hero_view.as_ref().unwrap();
        for (k, v) in [
            ("pot", &out.pot_label),
            ("equity", &out.equity_label),
            ("potodds", &out.pot_odds_label),
            ("implied", &out.implied_odds_label),
            ("outs", &out.outs_label),
            ("scare", &out.scare_cards_label),
            ("texture", &out.board_texture_label),
            ("made", out.hero_made_label.as_ref().unwrap()),
        ] {
            lines.push(format!("l|{k}|{}", json_str(v)));
        }
        for (k, v) in [("outs", out.outs_style), ("scare", out.scare_style), ("equity", out.equity_style)] {
            lines.push(format!("s|{k}|{}", hh(v)));
        }
        lines.push(format!("adv|{}", hh(&poker::plain::original(&out.advisor_advice))));
        lines.push(format!("advs|{}", hh(&poker::plain::original(&out.advisor_summary))));
        lines.push(format!("act|{}", hh(&out.actions_label)));
        lines.push(format!("hero|count|{}", json_str(&hv.outs_count)));
        lines.push(format!("hero|text|{}", json_str(&hv.outs_text)));
        lines.push(format!("hero|made|{}", json_str(&hv.made_label)));
        lines.push(format!("hero|c|{}", hh(&[hv.commit.ratio.as_str(), &hv.commit.spr, &hv.commit.equity, &hv.commit.math].join("\n"))));
        match &out.dashboard {
            Some(d) => {
                let mut kv: Vec<(&str, String)> = vec![
                    ("equity_pct", f(d.equity_pct)),
                    ("pot_odds_pct", fo(d.pot_odds_pct)),
                    ("implied_pct", fo(d.implied_pct)),
                    ("spr", fo(d.spr)),
                    ("commit_pct", fo(d.commit_pct)),
                    ("outs", io(d.outs)),
                    ("stack_bb", fo(d.stack_bb)),
                    ("unraised_preflop", if d.unraised_preflop { "True".into() } else { "False".into() }),
                    ("reverse_implied_pct", fo(d.reverse_implied_pct)),
                    ("mdf_pct", fo(d.mdf_pct)),
                    ("bluff_catch_pct", fo(d.bluff_catch_pct)),
                    ("range_adv_pct", fo(d.range_adv_pct)),
                    ("tilt_score", io(d.tilt_score)),
                    ("hero_vpip_pct", fo(d.hero_vpip_pct)),
                    ("hero_pfr_pct", fo(d.hero_pfr_pct)),
                    ("hero_agf", fo(d.hero_agf)),
                    ("ror_pct", fo(d.ror_pct)),
                    ("ror_note", d.ror_note.as_ref().map(|x| json_str(x)).unwrap_or_else(|| "None".into())),
                    ("realized_ratio_pct", fo(d.realized_ratio_pct)),
                    ("m_ratio", fo(d.m_ratio)),
                    ("bankroll_buyins", fo(d.bankroll_buyins)),
                    ("lifetime_hands", io(d.lifetime_hands)),
                ];
                kv.sort_by(|a, b| a.0.cmp(b.0));
                lines.push(format!("d|{}", kv.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("|")));
            }
            None => lines.push("d|none".into()),
        }
        match &out.wsop {
            Some(w) => lines.push(format!("w|{}|{}|{}|{}|{}|{}", f(w.equity), w.pot, w.to_call, w.stack, w.invested, w.bb)),
            None => lines.push("w|none".into()),
        }
        lines.push(format!(
            "fin|{}",
            st.final_range_estimates.iter().map(|(nm, r)| format!("{nm}={}:{}", r.len(), hh(&canon_items(r)))).collect::<Vec<_>>().join("|")
        ));
        lines.push(format!("eqv|{}", fo(st.last_hero_equity_vs_ranges)));
        for (k, h) in [("fh", &st.fiona_history), ("hh", &st.hero_history)] {
            lines.push(format!(
                "{k}|{}|{}|{}|{}",
                h.vpip,
                h.pfr,
                h.hands,
                hh(&h.aggression.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","))
            ));
        }
        let mut peek = rng.clone();
        lines.push(format!("rng|{}", f(peek.random())));

        let want = strs(&rec["out"]);
        n += 1;
        let mut errs: Vec<String> = vec![];
        if rec["ambig"].as_bool().unwrap() != ambig {
            errs.push("ambig flag".into());
        }
        if want != lines {
            for (k, (a, b)) in want.iter().zip(lines.iter()).enumerate() {
                if a != b {
                    errs.push(format!("line {k}:\n   py  {a}\n   rs  {b}"));
                    break;
                }
            }
            if want.len() != lines.len() {
                errs.push(format!("{} vs {} lines", want.len(), lines.len()));
            }
        }
        if !rec["grid"].is_null() {
            let g = &rec["grid"];
            let (w, h) = (i(&g["w"]), i(&g["h"]));
            let name = s(&g["tab"]);
            let grid = &grid_of.iter().find(|(nm, _)| *nm == name).unwrap().1;
            let ops = grid.paint_ops(w, h);
            let want_n = i(&g["n"]) as usize;
            if ops.len() != want_n || hh(&ops.join("\n")) != s(&g["ops"]) {
                errs.push(format!("range grid ops ({} vs {})", ops.len(), want_n));
                if let (Ok(d), true) = (std::env::var("TOM_DUMP"), std::env::var("TOM_STATE").ok() == Some(format!("{}:{}", rec["s"], rec["i"]))) {
                    std::fs::write(format!("{d}/rs_ops.txt"), ops.join("\n")).unwrap();
                }
            }
            grids += 1;
            let hp = s(&g["hist_player"]);
            let hist_cells: PlayerHist = win.as_ref().and_then(|w| w.history.history_of(&hp).cloned()).unwrap_or_default();
            let (w2, h2) = (i(&g["hw"]), i(&g["hh"]));
            let hops = history_paint_ops(&hist_cells, w2, h2);
            if hops.len() != i(&g["hn"]) as usize || hh(&hops.join("\n")) != s(&g["hops"]) {
                errs.push(format!("history grid ops ({} vs {})", hops.len(), i(&g["hn"])));
                if let (Ok(d), true) = (std::env::var("TOM_DUMP"), std::env::var("TOM_STATE").ok() == Some(format!("{}:{}", rec["s"], rec["i"]))) {
                    std::fs::write(format!("{d}/rs_hops.txt"), hops.join("\n")).unwrap();
                }
            }
            hgrids += 1;
        }
        if !errs.is_empty() {
            bad += 1;
            if let (Ok(d), true) = (std::env::var("TOM_DUMP"), std::env::var("TOM_STATE").ok() == Some(format!("{}:{}", rec["s"], rec["i"]))) {
                std::fs::write(format!("{d}/rs_adv.txt"), &out.advisor_advice).unwrap();
            }
            if shown < 8 {
                shown += 1;
                eprintln!("MISMATCH session {} state {}: {}", rec["s"], rec["i"], errs.join("\n"));
            }
        }
    }
    eprintln!("tom states {n}, mismatches {bad}, range grids {grids}, history grids {hgrids}");
    eprintln!("coverage {cov:?}");
    assert!(n >= 1);
    assert_eq!(bad, 0, "{bad} of {n} ToM states differ");
    let _ = float_repr;
}
