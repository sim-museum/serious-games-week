// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::auction_context as ac;
use biq_core::bidder::nb_top as n;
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
        Val::Bid(b) => bid_py(py, b)?,
        Val::List(xs) => PyList::new(py, xs.iter().map(|x| to_py(py, x)).collect::<PyResult<Vec<_>>>()?)?.into_any(),
        Val::Tuple(xs) => PyTuple::new(py, xs.iter().map(|x| to_py(py, x)).collect::<PyResult<Vec<_>>>()?)?.into_any(),
    })
}

fn bid_py<'py>(py: Python<'py>, b: &Bid) -> PyResult<Bound<'py, PyAny>> {
    Ok(PyTuple::new(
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
    .into_any())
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
    vul: Vulnerability,
    seat: u8,
    dealer: u8,
    auction: &'a [Bid],
    hand: &'a Hand,
}

fn run(name: &str, env: &Env, a: &Value) -> Result<Val, String> {
    let (st, e, sysm) = (env.state, env.e, env.system);
    let data = Path::new(a["data_dir"].as_str().unwrap());
    let fl = n::Flags::default();
    ac::set_current_system(a["current"].as_str().map(|nm| bs::get_system(env.dir, nm)).as_ref());
    let r = (|| -> Result<Val, String> {
        Ok(match name {
            "native_bidder._responder_rebid" => Val::Bid(n::_responder_rebid(data, st, e, sysm, &fl)?),
            "native_bidder._advance_partner_overcall" => Val::Bid(n::_advance_partner_overcall(st, e, sysm)?),
            "native_bidder._decide_bid_impl" => Val::Bid(n::_decide_bid_impl(data, st, &fl, e, sysm)?),
            "native_bidder._rules_call" => Val::Bid(n::_rules_call(data, st, e, sysm)?),
            "native_bidder._kokish_21" => Val::from(n::_kokish_21(data, st, e, sysm)?),
            "native_bidder.decide_bid" => Val::Bid(n::decide_bid(data, st, e, sysm, None)?),
            "native_bidder.decide_bid.hand" => Val::Bid(n::decide_bid(data, st, e, sysm, Some(env.hand))?),
            "native_bidder._sanity_wrap" => Val::Bid(n::_sanity_wrap(data, &jbid(&a["raw"]), st, &fl, e, sysm)),
            "native_bidder._mark_system_alerts" => {
                let o = n::_mark_system_alerts(data, st, sysm)?;
                let s2 = o.as_ref().unwrap_or(st);
                Val::List(s2.bids.iter().map(|(_, b)| Val::Bid(b.clone())).collect())
            }
            "native_bidder._rules_alert" => {
                let prefix: Vec<Bid> = a["prefix"].as_array().unwrap().iter().map(jbid).collect();
                Val::from(n::_rules_alert(data, env.seat, env.dealer, &prefix, &jbid(&a["call"]), env.vul, sysm)?)
            }
            other => return Err(format!("not ported: {other}")),
        })
    })();
    ac::set_current_system(None);
    let _ = env.auction;
    r
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn nb_top_extra_call<'py>(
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
    let env = Env { dir, state: &state, e: &e, system: &sysm, vul, seat, dealer, auction: &auction, hand: &hand };
    match run(name, &env, &a) {
        Ok(v) => PyTuple::new(py, ["ok".into_pyobject(py)?.into_any(), to_py(py, &v)?]),
        Err(t) => PyTuple::new(py, ["exc".into_pyobject(py)?.into_any(), t.into_pyobject(py)?.into_any()]),
    }
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn rust_get_bid<'py>(
    py: Python<'py>,
    hand_codes: Vec<u8>,
    seat: u8,
    dealer: u8,
    vul: &str,
    auction: Vec<BidIn>,
    system: &str,
    systems_dir: &str,
    data_dir: &str,
) -> PyResult<Bound<'py, PyTuple>> {
    let vul = Vulnerability::from_value(vul).ok_or_else(|| PyValueError::new_err("bad vulnerability"))?;
    let hand = Hand { cards: hand_codes.into_iter().map(Card::from_code52).collect() };
    let auction: Vec<Bid> = auction.into_iter().map(bid_from).collect();
    let sysm = bs::get_system(Path::new(systems_dir), system);
    let (b, who) = crate::nogil(py, || n::get_bid(Path::new(data_dir), &hand, seat, dealer, vul, &auction, &sysm));
    PyTuple::new(py, [bid_py(py, &b)?, who.into_pyobject(py)?.into_any()])
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(nb_top_extra_call, m)?)?;
    m.add_function(wrap_pyfunction!(rust_get_bid, m)?)?;
    Ok(())
}
