// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::auction_context as ac;
use biq_core::bidder::callspec as cs;
use biq_core::bidder::partner_model as pm;
use biq_core::bidder::reason_text as rt;
use biq_core::bidder::side_systems as ss;
use biq_core::bidder::Val;
use biq_core::bidder_base as bb;
use biq_core::bidding_systems as bs;
use biq_core::models::{Bid, Card, Hand, Suit, Vulnerability};
use pyo3::exceptions::{PyKeyError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyList, PyTuple};
use serde_json::Value;
use std::path::Path;

type BidIn = (i64, Option<u8>, bool, bool, bool, bool, String, String);

fn bid_from(t: BidIn) -> Bid {
    Bid { level: t.0, suit: t.1, is_pass: t.2, is_double: t.3, is_redouble: t.4, alert: t.5, explanation: t.6, rule_reason: t.7 }
}

fn to_py<'py>(py: Python<'py>, v: &Val) -> PyResult<Bound<'py, PyAny>> {
    Ok(match v {
        Val::None => py.None().into_bound(py),
        Val::Bool(b) => b.into_pyobject(py)?.to_owned().into_any(),
        Val::Int(i) => i.into_pyobject(py)?.into_any(),
        Val::Float(f) => f.into_pyobject(py)?.into_any(),
        Val::Str(s) => s.into_pyobject(py)?.into_any(),
        Val::Bid(b) => PyTuple::new(
            py,
            [
                "Bid".into_pyobject(py)?.into_any(),
                b.level.into_pyobject(py)?.into_any(),
                b.suit.map(|s| s as i64).into_pyobject(py)?.into_any(),
                b.is_pass.into_pyobject(py)?.to_owned().into_any(),
                b.is_double.into_pyobject(py)?.to_owned().into_any(),
                b.is_redouble.into_pyobject(py)?.to_owned().into_any(),
                b.alert.into_pyobject(py)?.to_owned().into_any(),
                b.explanation.as_str().into_pyobject(py)?.into_any(),
                b.rule_reason.as_str().into_pyobject(py)?.into_any(),
            ],
        )?
        .into_any(),
        Val::List(xs) => PyList::new(py, xs.iter().map(|x| to_py(py, x)).collect::<PyResult<Vec<_>>>()?)?.into_any(),
        Val::Tuple(xs) => PyTuple::new(py, xs.iter().map(|x| to_py(py, x)).collect::<PyResult<Vec<_>>>()?)?.into_any(),
    })
}

fn jstr(v: &Value) -> String {
    v.as_str().unwrap().to_string()
}
fn jint(v: &Value) -> i64 {
    v.as_i64().unwrap()
}
fn jbid(v: &Value) -> Bid {
    let a = v.as_array().unwrap();
    Bid {
        level: jint(&a[0]),
        suit: a[1].as_i64().map(|x| x as u8),
        is_pass: a[2].as_bool().unwrap(),
        is_double: a[3].as_bool().unwrap(),
        is_redouble: a[4].as_bool().unwrap(),
        alert: a[5].as_bool().unwrap(),
        explanation: jstr(&a[6]),
        rule_reason: jstr(&a[7]),
    }
}

struct Env<'a> {
    dir: &'a Path,
    state: &'a bb::AuctionState,
    e: &'a bb::HandEval,
    system: &'a bs::BiddingSystem,
}

fn sysarg(env: &Env, v: &Value) -> ss::SysArg {
    match v {
        Value::Null => ss::SysArg::None,
        Value::String(s) => ss::SysArg::Name(s.clone()),
        _ => ss::SysArg::Obj(bs::get_system(env.dir, v["obj"].as_str().unwrap())),
    }
}

fn optsys(env: &Env, v: &Value) -> Option<bs::BiddingSystem> {
    v.as_str().map(|n| bs::get_system(env.dir, n))
}

fn opt_name(s: Option<bs::BiddingSystem>) -> Val {
    Val::from(s.map(|x| x.name))
}

fn strs(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(jstr).collect()
}

fn pairs(ps: Vec<(String, String)>) -> Val {
    Val::List(ps.into_iter().map(|(a, b)| Val::Tuple(vec![Val::Str(a), Val::Str(b)])).collect())
}

fn spec_set_current(env: &Env, a: &Value) {
    ac::set_current_system(optsys(env, &a["current"]).as_ref());
}

fn test_fn(name: &str) -> cs::TestFn {
    match name {
        "hcp12" => Box::new(|e, _| e.hcp >= 12),
        "bal" => Box::new(|e, _| e.is_balanced),
        "s5" => Box::new(|e, _| cs::_L(e, 0) >= 5),
        "h5" => Box::new(|e, _| cs::_L(e, 1) >= 5),
        "ntband" => Box::new(|e, c| cs::_strong_nt_band(e, c)),
        "r20" => Box::new(|e, c| cs::_rule20_1d(e, c)),
        "hasstate" => Box::new(|_, c| c.state.is_some()),
        "false" => Box::new(|_, _| false),
        other => panic!("unknown test {other}"),
    }
}

fn make_fn(name: &str) -> cs::MakeFn {
    match name {
        "f_solid" => Box::new(|e, c| cs::_solid_minor_4nt(e, c)),
        "f_none" => Box::new(|_, _| None),
        "f_jump" => Box::new(|e, c| cs::_p1d_jump_shift(e, c)),
        "f_light" => Box::new(|e, c| Some(cs::_p1d_light_call(e, c))),
        other => panic!("unknown func {other}"),
    }
}

fn lengths_from(v: &Value) -> Vec<(Suit, (i64, i64))> {
    v.as_array().unwrap().iter().map(|t| (jint(&t[0]) as Suit, (jint(&t[1]), jint(&t[2])))).collect()
}

fn shows_fn(v: &Value) -> cs::ShowsFn {
    let hcp: Box<dyn Fn(&bs::BiddingSystem) -> (i64, i64)> = match &v["hcp"] {
        Value::String(s) if s == "nt" => Box::new(|s| (s.one_nt_min_hcp, s.one_nt_max_hcp)),
        Value::String(s) if s == "strong" => Box::new(|s| (s.strong_open_min_hcp, 37)),
        t => {
            let (a, b) = (jint(&t[0]), jint(&t[1]));
            Box::new(move |_| (a, b))
        }
    };
    let balanced = v["balanced"].as_bool();
    cs::_sh(hcp, lengths_from(&v["lengths"]), balanced, v["notes"].as_str().unwrap())
}

fn shows_for_fn(name: &str) -> cs::ShowsForFn {
    match name {
        "preempt" => Box::new(|c, s| cs::preempt_shows(c, s)),
        "none" => Box::new(|_, _| Ok(None)),
        "transfer" => Box::new(|call, _| {
            Ok(Some(cs::Shows { hcp: (6, 12), lengths: vec![(if call == "4C" { 1 } else { 0 }, (8, 13))], notes: "transfer".into(), ..Default::default() }))
        }),
        other => panic!("unknown shows_for {other}"),
    }
}

fn chart_from(v: &Value) -> Vec<cs::CallSpec> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| {
            let asks = s["asks"].as_array().unwrap().iter().map(|t| cs::Ask { text: jstr(t), test: test_fn(t.as_str().unwrap()) }).collect();
            let call = match &s["call"] {
                Value::String(x) if x == "PASS" => cs::CallKind::Pass,
                Value::String(x) => cs::CallKind::Func(make_fn(x)),
                t => cs::CallKind::Bid(jint(&t[0]), jint(&t[1]) as Suit),
            };
            let mut spec = cs::CallSpec::new(s["name"].as_str().unwrap(), asks, call, s["reason"].as_str().unwrap());
            spec.alert = s["alert"].as_bool().unwrap();
            spec.level = jstr(&s["level"]);
            spec.switch = s["switch"].as_str().map(|x| x.to_string());
            spec.calls = s["calls"].as_array().map(|a| a.iter().map(jstr).collect());
            if !s["shows"].is_null() {
                spec.shows = Some(shows_fn(&s["shows"]));
            }
            if let Some(n) = s["shows_for"].as_str() {
                spec.shows_for = Some(shows_for_fn(n));
            }
            spec
        })
        .collect()
}

fn shows_val(s: &Option<cs::Shows>) -> Val {
    match s {
        None => Val::None,
        Some(s) => Val::Tuple(vec![
            Val::Tuple(vec![Val::Int(s.hcp.0), Val::Int(s.hcp.1)]),
            Val::List(s.lengths.iter().map(|(k, (a, b))| Val::Tuple(vec![Val::Int(*k as i64), Val::Tuple(vec![Val::Int(*a), Val::Int(*b)])])).collect()),
            Val::from(s.balanced),
            Val::Str(s.notes.clone()),
        ]),
    }
}

fn exc_str<T>(r: Result<T, String>, f: impl Fn(T) -> Val) -> Val {
    match r {
        Ok(v) => f(v),
        Err(_) => Val::Str("EXC".into()),
    }
}

fn run(name: &str, env: &Env, a: &Value) -> Result<Val, String> {
    let (st, e, sysm) = (env.state, env.e, env.system);
    Ok(match name {
        "side_systems._resolve" => opt_name(ss::_resolve(env.dir, &sysarg(env, &a["s"]))),
        "side_systems.sides" => {
            ss::set_sides(env.dir, &sysarg(env, &a["ns"]), &sysarg(env, &a["ew"]));
            let d = optsys(env, &a["default"]);
            let r = Val::Tuple(vec![
                Val::Bool(ss::active()),
                Val::List(ss::names().into_iter().map(|(k, v)| Val::Tuple(vec![Val::Str(k.into()), Val::from(v)])).collect()),
                Val::List((0..4u8).map(|s| opt_name(ss::for_seat(s, d.as_ref()))).collect()),
                Val::List((0..4u8).map(|s| Val::Str(ss::side_of(s).into())).collect()),
            ]);
            ss::set_sides(env.dir, &ss::SysArg::None, &ss::SysArg::None);
            r
        }
        "side_systems.same" => Val::Bool(ss::same(&sysarg(env, &a["a"]), &sysarg(env, &a["b"]), a["identical"].as_bool().unwrap())),
        "side_systems.prefs" => {
            let p = if a["prefs"].is_null() {
                None
            } else {
                let g = |k: &str| a["prefs"][k].as_str().map(|s| s.to_string());
                Some(ss::Prefs { native_bidding_system: g("native"), ns_bidding_system: g("ns"), ew_bidding_system: g("ew") })
            };
            let (n, w) = ss::side_names_from_prefs(p.as_ref());
            Val::Tuple(vec![Val::Str(n), Val::Str(w)])
        }
        "partner_model.call_key" => Val::Str(pm::call_key(&jbid(&a["bid"]))?),
        "partner_model.context" => {
            Val::List(pm::context(&strs(&a["calls"]), jint(&a["dealer"]), jint(&a["seat"])).into_iter().map(Val::Str).collect())
        }
        "partner_model.keys" => pairs(pm::keys(&strs(&a["ctx"]))),
        "partner_model.pack" => {
            let lens: Vec<i64> = a["lens"].as_array().unwrap().iter().map(jint).collect();
            Val::Int(pm::pack(jint(&a["hcp"]), &lens))
        }
        "partner_model.unpack" => {
            let (h, l) = pm::unpack(jint(&a["v"]));
            Val::Tuple(vec![Val::Int(h), Val::List(l.iter().map(|&x| Val::Int(x)).collect())])
        }
        "partner_model.summarize" => {
            let samples: Vec<i64> = a["samples"].as_array().unwrap().iter().map(jint).collect();
            let s = pm::summarize(&samples)?;
            let ints = |v: &[i64]| Val::List(v.iter().map(|&x| Val::Int(x)).collect());
            Val::Tuple(vec![
                Val::Int(s.n),
                ints(&s.hcp),
                Val::Float(s.hcp_mean),
                Val::List(s.len.iter().map(|r| ints(r)).collect()),
                Val::List(s.len_mean.iter().map(|&x| Val::Float(x)).collect()),
            ])
        }
        "partner_model.path_for" => Val::Str(pm::path_for(Path::new(a["data_dir"].as_str().unwrap()), a["system"].as_str().unwrap()).to_string_lossy().into_owned()),
        "partner_model.system_name" => Val::Str(pm::system_name(&sysarg(env, &a["system"]))),
        "partner_model.bidder_fingerprint" => Val::Str(pm::bidder_fingerprint(Path::new(a["backend_dir"].as_str().unwrap()))?),
        "partner_model.table" => {
            pm::reset();
            let system = a["system"].as_str().unwrap();
            if !a["table"].is_null() {
                pm::set_table(a["table"].clone(), system);
            }
            let t = pm::_table(Path::new(a["data_dir"].as_str().unwrap()), system);
            let prof = t.get("profiles").and_then(|p| p.as_object());
            let n = prof.map_or(0, |p| p.len() as i64);
            let first: Vec<String> = prof.map_or(vec![], |p| p.keys().take(3).cloned().collect());
            let ns: Vec<Val> = first.iter().map(|k| Val::from(prof.unwrap()[k].get("n").and_then(|x| x.as_i64()))).collect();
            let r = Val::Tuple(vec![
                Val::Int(n),
                Val::Str(t.get("bidder").and_then(|b| b.as_str()).unwrap_or("").to_string()),
                Val::List(first.into_iter().map(Val::Str).collect()),
                Val::List(ns),
            ]);
            pm::reset();
            r
        }
        "auction_context._sys_has" => {
            spec_set_current(env, a);
            Val::Bool(ac::_sys_has(optsys(env, &a["system"]).as_ref(), a["flag"].as_str().unwrap()))
        }
        "auction_context._strong_club_sys" => {
            spec_set_current(env, a);
            Val::Bool(ac::_strong_club_sys(optsys(env, &a["system"]).as_ref()))
        }
        "auction_context._real_calls" => Val::List(ac::_real_calls(&st.bids, jint(&a["seat"]) as u8).into_iter().map(|b| Val::Bid(b.clone())).collect()),
        "auction_context._p21_preference" => {
            spec_set_current(env, a);
            Val::Bool(ac::_p21_preference(st, jint(&a["opener"]) as u8, optsys(env, &a["system"]).as_ref()))
        }
        "auction_context._weak_minor_transfer" => {
            spec_set_current(env, a);
            let opening = if a["opening"].is_null() { None } else { Some(jbid(&a["opening"])) };
            Val::Bool(ac::_weak_minor_transfer(opening.as_ref(), &jbid(&a["b"])))
        }
        "auction_context._plays_transfers" => Val::Bool(ac::_plays_transfers(optsys(env, &a["system"]).as_ref(), jint(&a["nt_level"]))),
        "auction_context._bergen_raise_first" | "auction_context._suit_at_4_after_strong_2c_nt" => {
            let ctx = ac::AuctionContext { opening_bid: st.opening_bid.clone(), opener_seat: st.opener_seat, ..Default::default() };
            let idx = jint(&a["idx"]);
            Val::Bool(if name.ends_with("first") { ac::_bergen_raise_first(st, &ctx, idx)? } else { ac::_suit_at_4_after_strong_2c_nt(st, &ctx, idx)? })
        }
        "auction_context.defaults" => {
            let c = ac::AuctionContext::default();
            Val::Tuple(vec![
                Val::List(ac::TrumpMechanism::ALL.iter().map(|m| Val::Str(m.value().into())).collect()),
                Val::List(ac::ForcingContext::ALL.iter().map(|m| Val::Str(m.value().into())).collect()),
                Val::from(c.trump.is_some()),
                Val::from(c.gf_established),
                Val::from(c.slam_zone_entered),
                Val::Int(c.controls_shown.len() as i64),
                Val::from(c.last_4nt_bidder.map(|x| x as i64)),
                Val::from(c.last_4nt_is_rkc),
                Val::from(c.last_4nt_is_quantitative),
                Val::from(c.opener_rebid_nt),
                Val::from(c.opening_bid.is_some()),
                Val::from(c.opener_seat.map(|x| x as i64)),
                Val::from(c.opening_was_strong_artificial),
                Val::Str(c.forcing.value().into()),
                Val::from(c.convention),
                Val::Int(c.convention_step),
                Val::from(c.captain.map(|x| x as i64)),
                Val::from(c.last_4c_is_gerber),
                Val::from(c.last_4c_bidder.map(|x| x as i64)),
                Val::from(c.fallback_last_suit.map(|x| x as i64)),
            ])
        }
        "auction_context.switches" => {
            let s = &*ac::SW;
            Val::List(vec![s.STRONG_2C_4NT_RKC, s.BERGEN_NOT_GF, s.A1_NOT_RAISE, s.GF_BERGEN_FSF, s.GF_P2NT_RAISE, s.GF_P21_PREF].into_iter().map(Val::Bool).collect())
        }
        "reason_text.switches" => Val::List(vec![Val::Bool(*rt::ENABLED)]),
        "reason_text.call" => Val::Str(rt::call(&jbid(&a["bid"]))?),
        "reason_text._short" => Val::Str(rt::_short(&jbid(&a["bid"]))?),
        "reason_text._n" => Val::Str(rt::_n(jint(&a["k"]))),
        "reason_text._cards" => Val::Str(rt::_cards(jint(&a["k"]), jint(&a["s"]) as Suit)?),
        "reason_text._suits_in_text" => Val::from(rt::_suits_in_text(a["text"].as_str().unwrap()).map(|s| s as i64)),
        "reason_text._game_level" => Val::Int(rt::_game_level(a["s"].as_i64().map(|x| x as Suit))),
        "reason_text._range_text" => Val::Str(rt::_range_text((jint(&a["r"][0]), jint(&a["r"][1])))),
        "reason_text._sim_call" => Val::Str(rt::_sim_call(a["k"].as_str().unwrap())),
        "reason_text.rule_of" => Val::Str(rt::rule_of(&jbid(&a["bid"]))),
        "reason_text._Ctx" | "reason_text._had_turn_over_them" | "reason_text._i_overcalled" | "reason_text._whose" | "reason_text._contract_text"
        | "reason_text._pass_opening" | "reason_text._shape" => {
            let c = rt::_Ctx::new(st, e, sysm);
            match name {
                "reason_text._had_turn_over_them" => Val::Bool(rt::_had_turn_over_them(&c)),
                "reason_text._i_overcalled" => Val::Bool(rt::_i_overcalled(&c)),
                "reason_text._whose" => Val::Str(rt::_whose(&c).into()),
                "reason_text._contract_text" => Val::Str(rt::_contract_text(&c)?),
                "reason_text._pass_opening" => Val::Str(rt::_pass_opening(&c)?),
                "reason_text._shape" => Val::Str(rt::_shape(&c)?),
                _ => Val::Tuple(vec![
                    Val::Int(c.me as i64),
                    Val::Int(c.pd as i64),
                    Val::from(c.p_idx.map(|x| x as i64)),
                    match &c.p_last {
                        Some(b) => Val::Str(rt::call(b)?),
                        None => Val::None,
                    },
                    Val::Bool(c.ends),
                    match c.contract {
                        Some(i) => Val::Tuple(vec![Val::Int(c.bids[i].0 as i64), Val::Str(rt::call(&c.bids[i].1)?)]),
                        None => Val::None,
                    },
                    Val::from(c.p_suit().map(|s| s as i64)),
                    Val::List(c.their_suits().into_iter().map(|s| Val::Int(s as i64)).collect()),
                    Val::Str(c.hcp()),
                    Val::List((0..5u8).map(|s| Val::Int(c.len(s))).collect()),
                ]),
            }
        }
        "callspec.call_key" => Val::Str(cs::call_key(&jbid(&a["bid"]))?),
        "callspec._wrap" => Val::Str(cs::_wrap(a["q"].as_str().unwrap(), 38)),
        "callspec._wrap_w" => Val::Str(cs::_wrap(a["q"].as_str().unwrap(), jint(&a["w"]) as usize)),
        "callspec._close_noops" => Val::List(cs::_close_noops(strs(&a["lines"])).into_iter().map(Val::Str).collect()),
        "callspec.preempt_shows" => {
            let s = cs::preempt_shows(a["call"].as_str().unwrap(), sysm)?;
            shows_val(&s)
        }
        "callspec._sh" => {
            let f = cs::_sh(
                match &a["hcp"] {
                    Value::String(_) => Box::new(|s: &bs::BiddingSystem| (s.one_nt_min_hcp, s.one_nt_max_hcp)),
                    t => {
                        let (x, y) = (jint(&t[0]), jint(&t[1]));
                        Box::new(move |_: &bs::BiddingSystem| (x, y))
                    }
                },
                lengths_from(&a["lengths"]),
                a["balanced"].as_bool(),
                a["notes"].as_str().unwrap(),
            );
            shows_val(&Some(f(sysm)))
        }
        "callspec._mm" => Val::Int(cs::_mm(sysm)),
        n if n.starts_with("callspec.chart.") => {
            let chart = chart_from(&a["chart"]);
            let state = if a["state"].as_bool().unwrap_or(false) { Some(st) } else { None };
            let ctx = cs::Ctx { system: sysm, state };
            match &n["callspec.chart.".len()..] {
                "choose" => match cs::choose(&chart, e, sysm, state)? {
                    None => Val::Tuple(vec![Val::None, Val::None]),
                    Some((i, b)) => Val::Tuple(vec![Val::Int(i as i64), Val::Bid(b)]),
                },
                "walk" => Val::List(
                    cs::walk(&chart, e, sysm, state, a["level"].as_str().unwrap())?
                        .into_iter()
                        .map(|(i, ans, ch)| {
                            Val::Tuple(vec![
                                Val::Int(i as i64),
                                Val::List(ans.into_iter().map(|(k, v)| Val::Tuple(vec![Val::Int(k as i64), Val::Bool(v)])).collect()),
                                Val::Bool(ch),
                            ])
                        })
                        .collect(),
                ),
                "shown" => shows_val(&cs::shown_by_call(&chart, a["call"].as_str().unwrap(), sysm, state)?),
                "keys" => Val::List(
                    chart
                        .iter()
                        .map(|s| match s.call_keys() {
                            None => Val::None,
                            Some(k) => Val::List(k.into_iter().map(Val::Str).collect()),
                        })
                        .collect(),
                ),
                "active" => Val::List(chart.iter().map(|s| Val::Bool(s.active(&ctx))).collect()),
                "make" => Val::List(chart.iter().map(|s| exc_str(s.make(e, &ctx), Val::from)).collect()),
                "fmt" => Val::List(cs::_fmt(e, &ctx).into_iter().map(|(k, v)| Val::Tuple(vec![Val::Str(k.into()), Val::Int(v)])).collect()),
                other => return Err(format!("unknown chart op {other}")),
            }
        }
        n if n.starts_with("callspec.") => {
            let state = if a["state"].as_bool().unwrap_or(false) { Some(st) } else { None };
            let ctx = cs::Ctx { system: sysm, state };
            let ob = |b: Option<Bid>| Val::from(b);
            match &n["callspec.".len()..] {
                "_L" => Val::Int(cs::_L(e, jint(&a["s"]) as Suit)),
                "_nt_pts" => Val::Int(cs::_nt_pts(e, &ctx)),
                "_solid_minor_4nt" => ob(cs::_solid_minor_4nt(e, &ctx)),
                "_two_nt_ok" => Val::Bool(cs::_two_nt_ok(e, &ctx)),
                "_strong_nt_band" => Val::Bool(cs::_strong_nt_band(e, &ctx)),
                "_strong_5m" => Val::Bool(cs::_strong_5m(e, &ctx)),
                "_light5332" => Val::Bool(cs::_light5332(e, &ctx)),
                "_rule20_1d" => Val::Bool(cs::_rule20_1d(e, &ctx)),
                "_p1c_weak_minor_bal" => Val::Bool(cs::_p1c_weak_minor_bal(e, &ctx)),
                "_p1d_light" => Val::Bool(cs::_p1d_light(e, &ctx)),
                "_p1d_light_call" => Val::Bid(cs::_p1d_light_call(e, &ctx)),
                "_p1d_jump_shift" => ob(cs::_p1d_jump_shift(e, &ctx)),
                "_sayc_nt_hcp" => Val::Int(cs::_sayc_nt_hcp(e, &ctx)),
                "_sayc_oh" => Val::Int(cs::_sayc_oh(e, &ctx)),
                "_sayc_pearson" => Val::Bool(cs::_sayc_pearson(e, &ctx)),
                "_sayc_longest_minor" => Val::Int(cs::_sayc_longest_minor(e, &ctx)),
                "_sayc_acol4441" => ob(cs::_sayc_acol4441(e, &ctx)),
                "_sayc_third_seat_major" => ob(cs::_sayc_third_seat_major(e, &ctx)),
                "_three_suiter" => ob(cs::_three_suiter(e, &ctx)),
                other => return Err(format!("unknown callspec helper {other}")),
            }
        }
        other => return Err(format!("not ported: {other}")),
    })
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn helper_call<'py>(
    py: Python<'py>,
    name: &str,
    hand_codes: Vec<u8>,
    seat: u8,
    dealer: u8,
    vul: &str,
    auction: Vec<BidIn>,
    system: &str,
    systems_dir: &str,
    args_json: &str,
) -> PyResult<Bound<'py, PyTuple>> {
    let vul = Vulnerability::from_value(vul).ok_or_else(|| PyValueError::new_err("bad vulnerability"))?;
    let hand = Hand { cards: hand_codes.into_iter().map(Card::from_code52).collect() };
    let auction: Vec<Bid> = auction.into_iter().map(bid_from).collect();
    let state = bb::parse_auction(seat, dealer, &auction, vul);
    let e = bb::evaluate_hand(&hand);
    let dir = Path::new(systems_dir);
    let sysm = bs::get_system(dir, system);
    let a: Value = serde_json::from_str(args_json).map_err(|x| PyValueError::new_err(x.to_string()))?;
    let env = Env { dir, state: &state, e: &e, system: &sysm };
    if name.is_empty() {
        return Err(PyKeyError::new_err("empty name"));
    }
    match run(name, &env, &a) {
        Ok(v) => PyTuple::new(py, ["ok".into_pyobject(py)?.into_any(), to_py(py, &v)?]),
        Err(t) => PyTuple::new(py, ["exc".into_pyobject(py)?.into_any(), t.into_pyobject(py)?.into_any()]),
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(helper_call, m)?)?;
    Ok(())
}
