// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::auction_context as ac;
use biq_core::bidder::callspec as cs;
use biq_core::bidder::nb_l34b as n;
use biq_core::bidder::partner_model as pm;
use biq_core::bidder::side_systems as ss;
use biq_core::bidder::Val;
use biq_core::bidder_base as bb;
use biq_core::bidding_systems as bs;
use biq_core::models::{Bid, Card, Hand, Vulnerability};
use pyo3::exceptions::PyValueError;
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

fn optsys(env: &Env, v: &Value) -> Option<bs::BiddingSystem> {
    v.as_str().map(|nm| bs::get_system(env.dir, nm))
}

fn trump_v(t: &Option<ac::TrumpAgreement>) -> Val {
    match t {
        None => Val::None,
        Some(t) => Val::Tuple(vec![Val::Int(t.suit as i64), Val::Int(t.level), Val::Str(t.mechanism.value().into()), Val::Int(t.setter as i64), Val::Int(t.bid_index as i64)]),
    }
}

fn profile_v(p: Option<Value>) -> Val {
    match p {
        None => Val::None,
        Some(p) => {
            let il = |v: &Value| Val::List(v.as_array().unwrap().iter().map(|x| Val::Int(x.as_i64().unwrap())).collect());
            Val::Tuple(vec![
                Val::Str(p["level"].as_str().unwrap().into()),
                Val::Int(p["n"].as_i64().unwrap()),
                il(&p["hcp"]),
                Val::Float(p["hcp_mean"].as_f64().unwrap()),
                Val::List(p["len"].as_array().unwrap().iter().map(il).collect()),
                Val::List(p["len_mean"].as_array().unwrap().iter().map(|x| Val::Float(x.as_f64().unwrap())).collect()),
            ])
        }
    }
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

fn run_chart(env: &Env, a: &Value, op: &str) -> Result<Val, String> {
    let (e, sysm) = (env.e, env.system);
    let ch = cs::standard_openings(if a["with_system"].as_bool().unwrap_or(false) { Some(sysm) } else { None });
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
                        match &s.calls {
                            None => Val::None,
                            Some(v) => Val::List(v.iter().cloned().map(Val::Str).collect()),
                        },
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
                        match s.make(e, &ctx) {
                            Ok(b) => Val::from(b),
                            Err(_) => Val::Str("EXC".into()),
                        }
                    } else {
                        Val::Str("skip".into())
                    }
                })
                .collect(),
        ),
        "shows" => Val::List(ch.iter().map(|s| shows_val(&s.shows.as_ref().map(|f| f(sysm)))).collect()),
        "asktext" => Val::List(ch.iter().map(|s| Val::List(s.asks.iter().map(|k| Val::Str(cs::ask_text(k, sysm))).collect())).collect()),
        other => return Err(format!("unknown chart op {other}")),
    })
}

fn with_current<T>(env: &Env, a: &Value, f: impl FnOnce() -> T) -> T {
    ac::set_current_system(optsys(env, &a["current"]).as_ref());
    let r = f();
    ac::set_current_system(None);
    r
}

fn run(name: &str, env: &Env, a: &Value) -> Result<Val, String> {
    let (st, e, sysm) = (env.state, env.e, env.system);
    let data = || Path::new(a["data_dir"].as_str().unwrap());
    let opt_sys = |b: bool| if b { Some(sysm) } else { None };
    let use_sys = || a["use_system"].as_bool().unwrap_or(false);
    Ok(match name {
        "native_bidder._is_rkc_context" => Val::Bool(with_current(env, a, || n::_is_rkc_context(st, &jbid(&a["bid"])))?),
        "native_bidder._michaels_by" => match n::_michaels_by(st, jint(&a["who"]) as u8, opt_sys(use_sys())) {
            None => Val::None,
            Some((v, b)) => Val::Tuple(vec![Val::List(v.iter().map(|&s| Val::Int(s as i64)).collect()), Val::Bool(b)]),
        },
        "native_bidder._their_system" => {
            ss::set_sides(env.dir, &ss::SysArg::Name(jstr(&a["ns"])), &ss::SysArg::Name(jstr(&a["ew"])));
            let d = optsys(env, &a["default"]);
            let r = Val::List((0..4u8).map(|s| Val::from(n::_their_system(s, d.as_ref()).map(|x| x.name))).collect());
            ss::clear(env.dir);
            r
        }
        "native_bidder._precision_1c_rebid" => Val::Bid(n::_precision_1c_rebid(st, e, &jbid(&a["p_last"]), sysm)?),
        "native_bidder._try_cuebid_pipeline" => Val::from(with_current(env, a, || n::_try_cuebid_pipeline(data(), st, e, sysm))?),
        "native_bidder._partner_floor_hcp" => Val::Int(with_current(env, a, || n::_partner_floor_hcp(data(), st, opt_sys(use_sys())))?),
        "native_bidder._partner_was_forcing.cur" => Val::Bool(with_current(env, a, || n::_partner_was_forcing(st))?),
        "native_bidder._rkc_trump.sys" => Val::from(n::_rkc_trump(st, opt_sys(use_sys()))?.map(|s| s as i64)),
        "auction_context.trump_set_via" => trump_v(&with_current(env, a, || ac::trump_set_via(st))?),
        "partner_model.partner_view" => profile_v(pm::partner_view(data(), st, &ss::SysArg::Name(jstr(&a["system"])))?),
        "partner_model.partner_range" => profile_v(pm::partner_range(data(), st, &ss::SysArg::Name(jstr(&a["system"])))?),
        "side_systems.set_from_prefs" => {
            let p = if a["prefs"].is_null() {
                None
            } else {
                let g = |k: &str| a["prefs"][k].as_str().map(|s| s.to_string());
                Some(ss::Prefs { native_bidding_system: g("native"), ns_bidding_system: g("ns"), ew_bidding_system: g("ew") })
            };
            let (nn, ew) = ss::set_from_prefs(env.dir, p.as_ref());
            let r = Val::Tuple(vec![
                Val::Str(nn),
                Val::Str(ew),
                Val::Bool(ss::active()),
                Val::List(ss::names().into_iter().map(|(k, v)| Val::Tuple(vec![Val::Str(k.into()), Val::from(v)])).collect()),
            ]);
            ss::clear(env.dir);
            r
        }
        "callspec.precision_shown" => shows_val(&cs::precision_shown(a["name"].as_str().unwrap(), sysm)),
        n2 if n2.starts_with("callspec.std.") => run_chart(env, a, &n2["callspec.std.".len()..])?,
        other => return Err(format!("not ported: {other}")),
    })
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn nb_l34b_extra_call<'py>(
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
    match run(name, &env, &a) {
        Ok(v) => PyTuple::new(py, ["ok".into_pyobject(py)?.into_any(), to_py(py, &v)?]),
        Err(t) => PyTuple::new(py, ["exc".into_pyobject(py)?.into_any(), t.into_pyobject(py)?.into_any()]),
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(nb_l34b_extra_call, m)?)?;
    Ok(())
}
