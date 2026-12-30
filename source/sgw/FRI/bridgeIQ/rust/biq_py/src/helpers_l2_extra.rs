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
use biq_core::models::{Bid, Card, Hand, Vulnerability};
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
fn strs(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(jstr).collect()
}

struct Env<'a> {
    dir: &'a Path,
    state: &'a bb::AuctionState,
    e: &'a bb::HandEval,
    system: &'a bs::BiddingSystem,
    dealer: u8,
    vul: Vulnerability,
    auction: &'a [Bid],
}

fn optsys(env: &Env, v: &Value) -> Option<bs::BiddingSystem> {
    v.as_str().map(|n| bs::get_system(env.dir, n))
}

fn opt_name(s: Option<bs::BiddingSystem>) -> Val {
    Val::from(s.map(|x| x.name))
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

fn thresholds(t: &biq_core::bidder::nb_l0::NtThresholds) -> Val {
    Val::List([t.pass_max, t.invite_lo, t.invite_hi, t.game_lo, t.quant_lo, t.quant_hi, t.slam_lo, t.texas_min].iter().map(|&x| Val::Int(x)).collect())
}

fn opt_strs(v: &Option<Vec<String>>) -> Val {
    match v {
        None => Val::None,
        Some(x) => Val::List(x.iter().cloned().map(Val::Str).collect()),
    }
}

fn chart_by_name(env: &Env, a: &Value, name: &str) -> Vec<cs::CallSpec> {
    match name {
        "nt" => cs::nt_responses(),
        "p1d" => cs::precision_1d_responses(),
        "open" => cs::precision_openings(),
        "p1c" => cs::precision_1c_responses(if a["with_system"].as_bool().unwrap_or(false) { Some(env.system) } else { None }),
        other => panic!("unknown chart {other}"),
    }
}

fn run_chart(env: &Env, a: &Value, chart: &str, op: &str) -> Result<Val, String> {
    let (e, sysm) = (env.e, env.system);
    let ch = chart_by_name(env, a, chart);
    let state = if a["state"].as_bool().unwrap_or(false) { Some(env.state) } else { None };
    let ctx = cs::Ctx { system: sysm, state };
    Ok(match op {
        "struct" => Val::List(
            ch.iter()
                .map(|s| {
                    Val::Tuple(vec![
                        Val::Str(s.name.clone()),
                        Val::List(s.asks.iter().map(|k| Val::Str(k.text.clone())).collect()),
                        Val::Str(s.reason.clone()),
                        Val::Bool(s.alert),
                        Val::Str(s.level.clone()),
                        Val::from(s.switch.clone()),
                        opt_strs(&s.calls),
                        match &s.call {
                            cs::CallKind::Pass => Val::Str("PASS".into()),
                            cs::CallKind::Func(_) => Val::Str("F".into()),
                            cs::CallKind::Bid(l, su) => Val::Tuple(vec![Val::Int(*l), Val::Int(*su as i64)]),
                        },
                        Val::Bool(s.shows.is_some()),
                        Val::Bool(s.shows_for.is_some()),
                    ])
                })
                .collect(),
        ),
        "asks" => Val::List(ch.iter().map(|s| Val::List(s.asks.iter().map(|k| Val::Bool((k.test)(e, &ctx))).collect())).collect()),
        "active" => Val::List(ch.iter().map(|s| Val::Bool(s.active(&ctx))).collect()),
        "choose" => match cs::choose(&ch, e, sysm, state)? {
            None => Val::Tuple(vec![Val::None, Val::None]),
            Some((i, b)) => Val::Tuple(vec![Val::Int(i as i64), Val::Bid(b)]),
        },
        "walk" => Val::List(
            cs::walk(&ch, e, sysm, state, a["level"].as_str().unwrap())?
                .into_iter()
                .map(|(i, ans, m)| {
                    Val::Tuple(vec![
                        Val::Int(i as i64),
                        Val::List(ans.into_iter().map(|(k, v)| Val::Tuple(vec![Val::Int(k as i64), Val::Bool(v)])).collect()),
                        Val::Bool(m),
                    ])
                })
                .collect(),
        ),
        "shown" => shows_val(&cs::shown_by_call(&ch, a["call"].as_str().unwrap(), sysm, state)?),
        "make" => Val::List(
            ch.iter()
                .map(|s| {
                    if s.active(&ctx) && s.asks.iter().all(|k| (k.test)(e, &ctx)) {
                        exc_str(s.make(e, &ctx), Val::from)
                    } else {
                        Val::Str("skip".into())
                    }
                })
                .collect(),
        ),
        "shows" => Val::List(ch.iter().map(|s| shows_val(&s.shows.as_ref().map(|f| f(sysm)))).collect()),
        "asktext" => Val::List(ch.iter().map(|s| Val::List(s.asks.iter().map(|k| Val::Str(cs::ask_text(k, sysm))).collect())).collect()),
        "plantuml" => {
            let route = if a["route"].as_bool().unwrap_or(false) { Some(cs::walk(&ch, e, sysm, state, a["wlevel"].as_str().unwrap())?) } else { None };
            let title = a["title"].as_str().unwrap_or("Opening the bidding (Precision)");
            Val::Str(cs::plantuml(&ch, sysm, route.as_ref(), a["level"].as_str().unwrap(), title))
        }
        other => return Err(format!("unknown chart op {other}")),
    })
}

fn run(name: &str, env: &Env, a: &Value) -> Result<Val, String> {
    let (st, e, sysm) = (env.state, env.e, env.system);
    Ok(match name {
        "side_systems.clear" => {
            ss::set_sides(env.dir, &ss::SysArg::Name(jstr(&a["ns"])), &ss::SysArg::Name(jstr(&a["ew"])));
            let before = ss::active();
            ss::clear(env.dir);
            Val::Tuple(vec![
                Val::Bool(before),
                Val::Bool(ss::active()),
                Val::List(ss::names().into_iter().map(|(k, v)| Val::Tuple(vec![Val::Str(k.into()), Val::from(v)])).collect()),
            ])
        }
        "side_systems.opponents_of" => {
            ss::set_sides(env.dir, &ss::SysArg::Name(jstr(&a["ns"])), &ss::SysArg::Name(jstr(&a["ew"])));
            let d = optsys(env, &a["default"]);
            let r = Val::List((0..4u8).map(|s| opt_name(ss::opponents_of(s, d.as_ref()))).collect());
            ss::clear(env.dir);
            r
        }
        "partner_model.built_with" => {
            let v = pm::built_with(Path::new(a["data_dir"].as_str().unwrap()), a["system"].as_str().unwrap());
            Val::Str(v.as_str().unwrap_or("").to_string())
        }
        "partner_model.lookup" => {
            let data = Path::new(a["data_dir"].as_str().unwrap());
            match pm::lookup(data, &strs(&a["ctx"]), a["system"].as_str().unwrap())? {
                None => Val::None,
                Some((p, lvl)) => {
                    let ints = |v: &Value| Val::List(v.as_array().unwrap().iter().map(|x| Val::Int(x.as_i64().unwrap())).collect());
                    Val::Tuple(vec![
                        Val::Str(lvl.into()),
                        Val::Int(p["n"].as_i64().unwrap()),
                        ints(&p["hcp"]),
                        Val::Float(p["hcp_mean"].as_f64().unwrap()),
                        Val::List(p["len"].as_array().unwrap().iter().map(ints).collect()),
                        Val::List(p["len_mean"].as_array().unwrap().iter().map(|x| Val::Float(x.as_f64().unwrap())).collect()),
                    ])
                }
            }
        }
        "reason_text._forced" => {
            let c = rt::_Ctx::new(st, e, sysm);
            Val::from(rt::_forced(&c, a["raw"].as_str().unwrap(), &jbid(&a["out"]))?)
        }
        "reason_text._opening" => {
            let c = rt::_Ctx::new(st, e, sysm);
            Val::from(rt::_opening(a["raw"].as_str().unwrap(), &jbid(&a["out"]), &c)?)
        }
        "reason_text._pass_vs_them" => {
            let c = rt::_Ctx::new(st, e, sysm);
            Val::Str(rt::_pass_vs_them(&c)?)
        }
        "auction_context.derive_context" => {
            let state = bb::parse_auction(jint(&a["seat"]) as u8, env.dealer, env.auction, env.vul);
            ac::set_current_system(optsys(env, &a["current"]).as_ref());
            let r = ac::derive_context(&state, optsys(env, &a["system"]).as_ref());
            ac::set_current_system(None);
            let c = r?;
            Val::Tuple(vec![
                match &c.trump {
                    None => Val::None,
                    Some(t) => Val::Tuple(vec![Val::Int(t.suit as i64), Val::Int(t.level), Val::Str(t.mechanism.value().into()), Val::Int(t.setter as i64), Val::Int(t.bid_index as i64)]),
                },
                Val::Bool(c.gf_established),
                Val::Bool(c.slam_zone_entered),
                Val::List(c.controls_shown.iter().map(|(s, v)| Val::Tuple(vec![Val::Int(*s as i64), Val::List(v.iter().map(|&x| Val::Int(x as i64)).collect())])).collect()),
                Val::from(c.last_4nt_bidder.map(|x| x as i64)),
                Val::Bool(c.last_4nt_is_rkc),
                Val::Bool(c.last_4nt_is_quantitative),
                Val::Bool(c.opener_rebid_nt),
                Val::from(c.opening_bid.clone()),
                Val::from(c.opener_seat.map(|x| x as i64)),
                Val::Bool(c.opening_was_strong_artificial),
                Val::Str(c.forcing.value().into()),
                Val::from(c.convention.clone()),
                Val::Int(c.convention_step),
                Val::from(c.captain.map(|x| x as i64)),
                Val::Bool(c.last_4c_is_gerber),
                Val::from(c.last_4c_bidder.map(|x| x as i64)),
                Val::from(c.fallback_last_suit.map(|x| x as i64)),
            ])
        }
        "callspec._ntt" => thresholds(&cs::_ntt(sysm)),
        "callspec.ask_text" => {
            let text = a["text"].as_str().unwrap().to_string();
            Val::Str(cs::ask_text(&cs::Ask { text, test: Box::new(|_, _| false) }, sysm))
        }
        n if n.starts_with("callspec.mk.") => {
            let rest = &n["callspec.mk.".len()..];
            let (chart, op) = rest.split_once('.').unwrap();
            run_chart(env, a, chart, op)?
        }
        n if n.starts_with("callspec.") => {
            let state = if a["state"].as_bool().unwrap_or(false) { Some(st) } else { None };
            let ctx = cs::Ctx { system: sysm, state };
            let ob = |b: Option<Bid>| Val::from(b);
            match &n["callspec.".len()..] {
                "_t" => thresholds(&cs::_t(&ctx)),
                "_weak_nt_answer" => ob(cs::_weak_nt_answer(e, &ctx)),
                "_texas" => ob(cs::_texas(e, &ctx)),
                "_flat_4333" => Val::Bool(cs::_flat_4333(e, &ctx)),
                "_flat_answer" => Val::Bid(cs::_flat_answer(e, &ctx)),
                "_invite_answer" => Val::Bid(cs::_invite_answer(e, &ctx)),
                "_no_bad_5m" => Val::Bool(cs::_no_bad_5m(e, &ctx)),
                "_nt_reason" => Val::Bid(cs::_nt_reason(e, &ctx)),
                "_nt_shape_ok" => Val::Bool(cs::_nt_shape_ok(e, &ctx)),
                "_sayc_nt_shape" => {
                    let (x, y, z) = cs::_sayc_nt_shape(e, &ctx);
                    Val::Tuple(vec![Val::Bool(x), Val::Bool(y), Val::Bool(z)])
                }
                "_sayc_strong" => ob(cs::_sayc_strong(e, &ctx)),
                "_sayc_nt" => ob(cs::_sayc_nt(e, &ctx)),
                "_one_major_strength" => Val::Bool(cs::_one_major_strength(e, &ctx)),
                "_sayc_too_weak" => Val::Bool(cs::_sayc_too_weak(e, &ctx)),
                "_sayc_too_weak2" => Val::Bool(cs::_sayc_too_weak2(e, &ctx)),
                other => return Err(format!("unknown callspec helper {other}")),
            }
        }
        other => return Err(format!("not ported: {other}")),
    })
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn helpers_l2_call<'py>(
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
    let env = Env { dir, state: &state, e: &e, system: &sysm, dealer, vul, auction: &auction };
    if name.is_empty() {
        return Err(PyKeyError::new_err("empty name"));
    }
    match run(name, &env, &a) {
        Ok(v) => PyTuple::new(py, ["ok".into_pyobject(py)?.into_any(), to_py(py, &v)?]),
        Err(t) => PyTuple::new(py, ["exc".into_pyobject(py)?.into_any(), t.into_pyobject(py)?.into_any()]),
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(helpers_l2_call, m)?)?;
    Ok(())
}
