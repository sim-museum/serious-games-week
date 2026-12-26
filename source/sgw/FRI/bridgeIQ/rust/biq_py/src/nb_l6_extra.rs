// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::auction_context as ac;
use biq_core::bidder::nb_l6 as n;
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

fn with_current<T>(env: &Env, a: &Value, f: impl FnOnce() -> T) -> T {
    ac::set_current_system(optsys(env, &a["current"]).as_ref());
    let r = f();
    ac::set_current_system(None);
    r
}

fn run(name: &str, env: &Env, a: &Value) -> Result<Val, String> {
    let (st, e, sysm) = (env.state, env.e, env.system);
    let data = || Path::new(a["data_dir"].as_str().unwrap());
    Ok(match name {
        "native_bidder._nt_slam_net" => Val::from(with_current(env, a, || n::_nt_slam_net(st, e, sysm, &jbid(&a["out"]), data()))?),
        "native_bidder._suit_slam_net" => Val::from(with_current(env, a, || n::_suit_slam_net(st, e, sysm, &jbid(&a["out"]), data()))?),
        "native_bidder._maybe_slam_try" => Val::from(with_current(env, a, || n::_maybe_slam_try(st, e, sysm, data()))?),
        "native_bidder._try_rkc_pipeline" => Val::from(with_current(env, a, || n::_try_rkc_pipeline(st, e, sysm, data()))?),
        "native_bidder._game_values_net" => Val::from(with_current(env, a, || n::_game_values_net(st, e, sysm, data(), false))?),
        "native_bidder._overcall.cur" => Val::Bid(with_current(env, a, || n::_overcall(st, e, sysm))?),
        "native_bidder._convention_followups.cur" => Val::from(with_current(env, a, || n::_convention_followups(st, e, sysm))?),
        "native_bidder._overcaller_rebid.cur" => Val::Bid(with_current(env, a, || n::_overcaller_rebid(st, e, sysm))?),
        other => return Err(format!("not ported: {other}")),
    })
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn nb_l6_extra_call<'py>(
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
    m.add_function(wrap_pyfunction!(nb_l6_extra_call, m)?)?;
    Ok(())
}
