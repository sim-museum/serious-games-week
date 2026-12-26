// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::bid_sim as bs;
use biq_core::bidder::side_systems::{self, SysArg};
use biq_core::bidder_base as bb;
use biq_core::bidding_systems as sysm;
use biq_core::dds::DdTable;
use biq_core::models::{Bid, Card, Hand, Vulnerability};
use iq_common::pyrandom::PyRandom;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use serde_json::{json, Value};
use std::path::Path;

type BidIn = (i64, Option<u8>, bool, bool, bool, bool, String, String);

fn bid_from(t: BidIn) -> Bid {
    Bid { level: t.0, suit: t.1, is_pass: t.2, is_double: t.3, is_redouble: t.4, alert: t.5, explanation: t.6, rule_reason: t.7 }
}
fn jstr(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}
fn jbid(v: &Value) -> Bid {
    let all = v.as_array().unwrap();
    let a = if all[0].is_string() { &all[1..] } else { &all[..] };
    Bid { level: a[0].as_i64().unwrap(), suit: a[1].as_u64().map(|x| x as u8), is_pass: a[2].as_bool().unwrap(), is_double: a[3].as_bool().unwrap(), is_redouble: a[4].as_bool().unwrap(), alert: a[5].as_bool().unwrap(), explanation: jstr(&a[6]), rule_reason: jstr(&a[7]) }
}
fn bid_j(b: &Bid) -> Value {
    json!(["Bid", b.level, b.suit, b.is_pass, b.is_double, b.is_redouble, b.alert, b.explanation, b.rule_reason])
}
fn con_j(c: &bs::Con) -> Value {
    match c {
        None => Value::Null,
        Some((l, s, d, x)) => json!([l, s, d, x]),
    }
}
fn jcon(v: &Value) -> bs::Con {
    v.as_array().map(|a| (a[0].as_i64().unwrap(), a[1].as_u64().unwrap() as u8, a[2].as_u64().unwrap() as u8, a[3].as_i64().unwrap()))
}
fn jlayout(v: &Value) -> bs::Layout {
    let a = v.as_array().unwrap();
    let mut out: bs::Layout = Default::default();
    for (i, h) in a.iter().enumerate() {
        out[i] = h.as_array().unwrap().iter().map(|c| c.as_u64().unwrap() as u8).collect();
    }
    out
}
fn layout_j(l: &bs::Layout) -> Value {
    json!([l[0], l[1], l[2], l[3]])
}
fn cards_j(v: &Value) -> Vec<u8> {
    v.as_array().unwrap().iter().map(|c| c.as_u64().unwrap() as u8).collect()
}
fn jtab(v: &Value) -> DdTable {
    let mut t: DdTable = [[None; 5]; 4];
    for (si, sn) in ["N", "E", "S", "W"].iter().enumerate() {
        if let Some(row) = v.get(*sn) {
            for (ti, tn) in ["S", "H", "D", "C", "NT"].iter().enumerate() {
                t[si][ti] = row.get(*tn).and_then(|x| x.as_i64()).map(|x| x as i32);
            }
        }
    }
    t
}
fn vulb(v: &Value) -> Vulnerability {
    Vulnerability::from_value(v.as_str().unwrap()).unwrap()
}

fn compare_j(c: &Option<bs::Compare>) -> Value {
    match c {
        None => Value::Null,
        Some(c) => json!({
            "n": c.n,
            "calls": c.calls.iter().map(|r| json!({"call": r.call, "imp": r.imp, "se": r.se, "better": r.better, "worse": r.worse,
                "contracts": r.contracts.iter().map(|(t, a, b)| json!([t, a, b])).collect::<Vec<_>>()})).collect::<Vec<_>>()
        }),
    }
}

#[allow(clippy::too_many_arguments)]
fn run(name: &str, hand: &Hand, state: &bb::AuctionState, system: &sysm::BiddingSystem, dir: &Path, dd: &Path, a: &Value) -> Result<Value, String> {
    let rule_bid = || jbid(&a["rule_bid"]);
    let nosys = a["nosys"].as_bool().unwrap_or(false);
    let far = bs::now() + 1e9;
    Ok(match name {
        "duplicate_score" => json!(bs::duplicate_score(a[0].as_i64().unwrap(), a[1].as_u64().unwrap() as u8, a[2].as_i64().unwrap(), a[3].as_bool().unwrap(), a[4].as_i64().unwrap())),
        "imp" => json!(bs::_imp(a[0].as_f64().unwrap())),
        "key" => json!(bs::_key(&jbid(&a[0]))),
        "exp_score" => json!(bs::_exp_score(
            a[0].as_i64().unwrap(),
            a[1].as_u64().unwrap() as u8,
            a[2].as_i64().unwrap(),
            a[3].as_bool().unwrap(),
            a[4].as_i64().unwrap(),
            a[5].as_bool().unwrap(),
            a[6].as_bool().unwrap()
        )),
        "penx_letters" => json!(bs::penx_letters(a[0].as_str().unwrap())),
        "final_contract" => {
            let au: Vec<Bid> = a["auction"].as_array().unwrap().iter().map(jbid).collect();
            con_j(&bs::final_contract(&au, a["dealer"].as_u64().unwrap() as u8))
        }
        "robust_result" => {
            let r = bs::robust_result(
                jcon(&a["contract"]),
                &jtab(&a["tab"]),
                vulb(&a["vul"]),
                a["noise"].as_bool().unwrap(),
                a["competent_ns"].as_bool(),
                a["risk"].as_str().unwrap(),
                a["down"].as_bool(),
            )?;
            json!(r)
        }
        "should_simulate" => json!(bs::should_simulate(state, &rule_bid(), system)),
        "alert_blocks" => json!(bs::_alert_blocks(state, a["k"].as_u64().unwrap() as usize, a["s"].as_u64().unwrap() as u8)),
        "contested_comp2" => json!(bs::_contested_comp2(state)),
        "layouts" => {
            let mut rng = PyRandom::new(a["seed"].as_u64().unwrap() as u128);
            let (l, info) = bs::_layouts(dd, state, hand, system, &mut rng, far, a["n"].as_u64().unwrap() as usize)?;
            json!({"layouts": l.iter().map(layout_j).collect::<Vec<_>>(), "level": info.level, "ess": info.ess})
        }
        "find_start" => {
            let mut rng = PyRandom::new(a["seed"].as_u64().unwrap() as u128);
            let mut s = bs::Sampler::new(dd, state, hand, system, &mut rng, far, a["stall"].as_i64());
            match s._find_start() {
                None => Value::Null,
                Some((l, e)) => json!([layout_j(&l), e]),
            }
        }
        "candidates" => json!(bs::candidates(dd, state, hand, system, &rule_bid())?.iter().map(bid_j).collect::<Vec<_>>()),
        "slam_candidates" => json!(bs::slam_candidates(dd, state, hand, system).iter().map(bid_j).collect::<Vec<_>>()),
        "partner_min" => json!(biq_core::bidder::nb_l2::_partner_min_hcp(state, Some(system))?),
        "partner_min_nosys" => json!(biq_core::bidder::nb_l2::_partner_min_hcp(state, None)?),
        "partner_floor" => json!(biq_core::bidder::nb_l34b::_partner_floor_hcp(dd, state, Some(system))?),
        "partner_mean" => json!(bs::_partner_mean(dd, state, system)),
        "partner_lengths" => json!(bs::_partner_lengths(dd, state, system)),
        "their_game_stands" => json!(bs::_their_game_stands(state)),
        "freely_bid_game" => json!(bs::_freely_bid_game(state)),
        "strong_artificial" => json!(bs::_strong_artificial(state, if nosys { None } else { Some(system) })),
        "penx_spot" => json!(bs::_penx_spot(state, if nosys { None } else { Some(system) })),
        "penx_cat" => json!(bs::_penx_cat(state, if nosys { None } else { Some(system) })),
        "penx_dt" => json!(bs::_penx_dt(state, hand)),
        "penx_hand_ok" => json!(bs::_penx_hand_ok(state, hand)),
        "maybe_override" => bid_j(&bs::maybe_override(dd, state, hand, system, &rule_bid(), None)?),
        "maybe_slam" => bid_j(&bs::maybe_slam(dd, state, hand, system, &rule_bid(), None)?),
        "maybe_penx" => match bs::maybe_penx(dd, state, hand, system, &rule_bid(), a["budget"].as_f64())? {
            None => Value::Null,
            Some(b) => bid_j(&b),
        },
        "decide" => {
            let cands = a["cands"].as_array().map(|c| c.iter().map(jbid).collect::<Vec<_>>());
            bid_j(&bs::_decide(dd, state, hand, system, &rule_bid(), 1e9, cands)?)
        }
        "rollout" => {
            let lay = jlayout(&a["layout"]);
            let mk = |s: u8| -> bb::HandEval { if s == state.seat { bb::evaluate_hand(hand) } else { bb::evaluate_hand(&bs::_hand_of(&lay[s as usize])) } };
            let evals = [mk(0), mk(1), mk(2), mk(3)];
            con_j(&bs::_rollout(state, system, &evals, &jbid(&a["first"]), dd))
        }
        "seed" => json!(bs::_seed(state, hand)),
        "pbn" => json!(bs::_pbn(&jlayout(&a["layout"]))),
        "compare_calls" => {
            let calls: Vec<Bid> = a["calls"].as_array().unwrap().iter().map(jbid).collect();
            let r = bs::compare_calls(dd, state, hand, system, &calls, a["n_samples"].as_u64().map(|x| x as usize), 1e9)?;
            let txt = bs::compare_text(r.as_ref(), a["your"].as_str().unwrap(), a["biq"].as_str().unwrap());
            json!([compare_j(&r), txt])
        }
        "compare_text_none" => json!(bs::compare_text(None, "x", "y")),
        "auction_mismatch" => {
            let au: Vec<Bid> = a["auction"].as_array().unwrap().iter().map(jbid).collect();
            let cards = cards_j(&a["cards"]);
            let mut cache = std::collections::HashMap::new();
            let sys_opt = if a["system"].as_bool().unwrap_or(true) { Some(system) } else { None };
            let v1 = bs::auction_mismatch(dd, dir, a["dealer"].as_u64().unwrap() as u8, vulb(&a["vul"]), &au, a["seat"].as_u64().unwrap() as u8, &cards, sys_opt, Some(&mut cache), a["opponent"].as_bool().unwrap());
            let v2 = bs::auction_mismatch(dd, dir, a["dealer"].as_u64().unwrap() as u8, vulb(&a["vul"]), &au, a["seat"].as_u64().unwrap() as u8, &cards, sys_opt, Some(&mut cache), a["opponent"].as_bool().unwrap());
            json!([v1, v2])
        }
        other => return Err(format!("not ported: {other}")),
    })
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn sim_call<'py>(py: Python<'py>, name: &str, hand_codes: Vec<u8>, seat: u8, dealer: u8, vul: &str, auction: Vec<BidIn>, system: &str, systems_dir: &str, data_dir: &str, args_json: &str) -> PyResult<Bound<'py, PyTuple>> {
    let vul = Vulnerability::from_value(vul).ok_or_else(|| PyValueError::new_err("bad vulnerability"))?;
    let hand = Hand { cards: hand_codes.into_iter().map(Card::from_code52).collect() };
    let auction: Vec<Bid> = auction.into_iter().map(bid_from).collect();
    let state = bb::parse_auction(seat, dealer, &auction, vul);
    let dir = Path::new(systems_dir);
    let system = sysm::get_system(dir, system);
    let a: Value = serde_json::from_str(args_json).map_err(|x| PyValueError::new_err(x.to_string()))?;
    let _ = py.import("backend.dds");
    biq_core::bidder::auction_context::set_current_system(Some(&system));
    match run(name, &hand, &state, &system, dir, Path::new(data_dir), &a) {
        Ok(v) => PyTuple::new(py, ["ok".into_pyobject(py)?.into_any(), v.to_string().into_pyobject(py)?.into_any()]),
        Err(t) => PyTuple::new(py, ["exc".into_pyobject(py)?.into_any(), t.into_pyobject(py)?.into_any()]),
    }
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn sim_call2<'py>(py: Python<'py>, name: &str, hand_codes: Vec<u8>, seat: u8, dealer: u8, vul: &str, auction: Vec<BidIn>, system: Option<&str>, current: Option<&str>, systems_dir: &str, data_dir: &str, args_json: &str) -> PyResult<Bound<'py, PyTuple>> {
    crate::module_fns::hit(&format!("bid_sim.{name}"));
    if seat > 3 || dealer > 3 {
        return Err(PyValueError::new_err("bad seat"));
    }
    let vul = Vulnerability::from_value(vul).ok_or_else(|| PyValueError::new_err("bad vulnerability"))?;
    let hand = Hand { cards: hand_codes.into_iter().map(Card::from_code52).collect() };
    let auction: Vec<Bid> = auction.into_iter().map(bid_from).collect();
    let state = bb::parse_auction(seat, dealer, &auction, vul);
    let dir = Path::new(systems_dir);
    let mut a: Value = serde_json::from_str(args_json).map_err(|x| PyValueError::new_err(x.to_string()))?;
    let sys = sysm::get_system(dir, system.unwrap_or("SAYC"));
    if system.is_none() {
        if let Some(o) = a.as_object_mut() {
            o.insert("nosys".to_string(), Value::Bool(true));
        }
    }
    let _ = py.import("backend.dds");
    biq_core::bidder::auction_context::set_current_system(current.map(|nm| sysm::get_system(dir, nm)).as_ref());
    match run(name, &hand, &state, &sys, dir, Path::new(data_dir), &a) {
        Ok(v) => PyTuple::new(py, ["ok".into_pyobject(py)?.into_any(), v.to_string().into_pyobject(py)?.into_any()]),
        Err(t) => PyTuple::new(py, ["exc".into_pyobject(py)?.into_any(), t.into_pyobject(py)?.into_any()]),
    }
}

#[pyfunction]
fn sim_setting(name: &str, args_json: &str, systems_dir: &str) -> PyResult<String> {
    let a: Value = serde_json::from_str(args_json).map_err(|x| PyValueError::new_err(x.to_string()))?;
    let dir = Path::new(systems_dir);
    let sa = |v: &Value| match v.as_str() {
        Some(s) => SysArg::Name(s.to_string()),
        None => SysArg::None,
    };
    let out = match name {
        "set_enabled" => {
            bs::set_enabled(a[0].as_bool().unwrap());
            json!(null)
        }
        "enabled" => json!(bs::enabled()),
        "set_play_system" => {
            bs::set_play_system(dir, a[0].as_str());
            json!(null)
        }
        "play_system" => json!(bs::play_system(dir).map(|s| s.name)),
        "sampler_system" => {
            let g = a[0].as_str().map(|n| sysm::get_system(dir, n));
            json!(bs::sampler_system(dir, g.as_ref()).map(|s| s.name))
        }
        "sampler_table" => json!(bs::sampler_table()),
        "set_table_system_from_prefs" => {
            if a[0].is_null() {
                bs::set_table_system_from_prefs(dir, None);
            } else {
                let p = side_systems::Prefs { native_bidding_system: a[0][0].as_str().map(String::from), ns_bidding_system: a[0][1].as_str().map(String::from), ew_bidding_system: a[0][2].as_str().map(String::from) };
                bs::set_table_system_from_prefs(dir, Some(&p));
            }
            json!(null)
        }
        "set_sides" => {
            side_systems::set_sides(dir, &sa(&a[0]), &sa(&a[1]));
            json!(null)
        }
        "stats" => {
            let g = |x: &std::sync::atomic::AtomicI64| x.load(std::sync::atomic::Ordering::Relaxed);
            json!({"slam": bs::SLAM_STATS.iter().map(g).collect::<Vec<_>>(), "penx": bs::PENX_STATS.iter().map(g).collect::<Vec<_>>(), "game": bs::GAME_STATS.iter().map(g).collect::<Vec<_>>()})
        }
        "slam_on" => json!(bs::_slam_on(&sysm::get_system(dir, a[0].as_str().unwrap()))),
        "sha1" => json!(bs::sha1_hex(a[0].as_str().unwrap().as_bytes())),
        "sw" => json!({"n_samples": bs::SW.n_samples, "budget": bs::SW.budget, "margin": bs::SW.margin, "stall": bs::SW.stall, "t_min": bs::SW.t_min,
            "keep_action": bs::SW.keep_action, "sim_slam": bs::SW.sim_slam, "sim_slam_min": bs::SW.sim_slam_min, "sim_slam_ask": bs::SW.sim_slam_ask,
            "sim_pm": bs::SW.sim_pm, "down_noise": bs::SW.down_noise, "down_noise_def": bs::SW.down_noise_def, "dbl_risk": bs::SW.dbl_risk,
            "alert_gate": bs::SW.alert_gate, "learned_bid": bs::SW.learned_bid, "learned_bid_pool": bs::SW.learned_bid_pool, "learned_bid_alpha": bs::SW.learned_bid_alpha,
            "penx": bs::SW.penx, "penx_hcp": bs::SW.penx_hcp, "penx_dt": bs::SW.penx_dt, "penx_bar": bs::SW.penx_bar, "penx_esc": bs::SW.penx_esc,
            "sim_save": bs::SW.sim_save, "sim_game": bs::SW.sim_game, "sim_game_min": bs::SW.sim_game_min, "sampler_system": bs::SW.sampler_system}),
        other => return Err(PyValueError::new_err(format!("unknown setting {other}"))),
    };
    Ok(out.to_string())
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(sim_call, m)?)?;
    m.add_function(wrap_pyfunction!(sim_call2, m)?)?;
    m.add_function(wrap_pyfunction!(sim_setting, m)?)?;
    Ok(())
}
