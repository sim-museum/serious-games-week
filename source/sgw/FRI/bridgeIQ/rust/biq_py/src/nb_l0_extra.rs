// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::nb_l0 as l0;
use biq_core::bidder_base as bb;
use biq_core::bidding_systems as bs;
use biq_core::models::{Bid, Card, Hand, Suit, Vulnerability};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyList, PyTuple};
use std::collections::BTreeSet;
use std::path::Path;

type BidIn = (i64, Option<u8>, bool, bool, bool, bool, String, String);

fn bid_from(t: BidIn) -> Bid {
    Bid { level: t.0, suit: t.1, is_pass: t.2, is_double: t.3, is_redouble: t.4, alert: t.5, explanation: t.6, rule_reason: t.7 }
}

enum V {
    None,
    Bool(bool),
    Int(i64),
    Str(String),
    Bid(Bid),
    List(Vec<V>),
    Tuple(Vec<V>),
}

fn oi(o: Option<i64>) -> V {
    o.map_or(V::None, V::Int)
}
fn os(o: Option<Suit>) -> V {
    o.map_or(V::None, |s| V::Int(s as i64))
}

fn to_py<'py>(py: Python<'py>, v: &V) -> PyResult<Bound<'py, PyAny>> {
    Ok(match v {
        V::None => py.None().into_bound(py),
        V::Bool(b) => b.into_pyobject(py)?.to_owned().into_any(),
        V::Int(i) => i.into_pyobject(py)?.into_any(),
        V::Str(s) => s.into_pyobject(py)?.into_any(),
        V::Bid(b) => PyTuple::new(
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
        V::List(xs) => PyList::new(py, xs.iter().map(|x| to_py(py, x)).collect::<PyResult<Vec<_>>>()?)?.into_any(),
        V::Tuple(xs) => PyTuple::new(py, xs.iter().map(|x| to_py(py, x)).collect::<PyResult<Vec<_>>>()?)?.into_any(),
    })
}

fn set_of(v: Vec<u8>) -> BTreeSet<Suit> {
    v.into_iter().collect()
}

fn ntsys(kind: i64, s: &bs::BiddingSystem) -> l0::NtSys<'_> {
    match kind {
        0 => l0::NtSys::Plain(s),
        1 => l0::NtSys::Overcall(s),
        _ => l0::NtSys::Overcall16(s),
    }
}

fn run(name: &str, st: &bb::AuctionState, e: &bb::HandEval, system: &bs::BiddingSystem, a: &Bound<'_, PyTuple>) -> PyResult<Result<V, String>> {
    macro_rules! arg {
        ($i:expr, $t:ty) => {
            a.get_item($i)?.extract::<$t>()?
        };
    }
    let bidarg = |i: usize| -> PyResult<Option<Bid>> { Ok(a.get_item(i)?.extract::<Option<BidIn>>()?.map(bid_from)) };
    let sys_opt = |flag: bool| if flag { Some(system) } else { None };
    Ok(match name {
        "_cheapest_level_over_auction" => l0::_cheapest_level_over_auction(st, arg!(0, u8)).map(V::Int),
        "_cheapest_level_over_auction_before" => {
            l0::_cheapest_level_over_auction_before(st, arg!(0, Option<usize>)).map(V::Int)
        }
        "_opps_bid_since" => Ok(V::Bool(l0::_opps_bid_since(st, arg!(0, Option<usize>)))),
        "_has_stopper" => Ok(V::Bool(l0::_has_stopper(e, arg!(0, u8)))),
        "_keycard_count" => Ok(V::Int(l0::_keycard_count(e, arg!(0, Option<u8>), sys_opt(arg!(1, bool))))),
        "_has_trump_queen" => Ok(V::Bool(l0::_has_trump_queen(e, arg!(0, Option<u8>)))),
        "_cheapest_cuebid" => Ok(l0::_cheapest_cuebid(
            arg!(0, u8),
            arg!(1, i64),
            arg!(2, Option<u8>),
            &set_of(arg!(3, Vec<u8>)),
            &set_of(arg!(4, Vec<u8>)),
        )
        .map_or(V::None, |(l, s)| V::Tuple(vec![V::Int(l), V::Int(s as i64)]))),
        "_parse_rkc_response" => {
            let b = bidarg(0)?.ok_or_else(|| PyValueError::new_err("bid"))?;
            let (k, q) = l0::_parse_rkc_response(&b, &arg!(1, String));
            Ok(V::Tuple(vec![oi(k), q.map_or(V::None, V::Bool)]))
        }
        "_rkc_response_levels" => Ok(V::List(
            l0::_rkc_response_levels(&arg!(0, String))
                .into_iter()
                .map(|((k, q), (l, s))| {
                    V::Tuple(vec![V::Tuple(vec![V::Int(k), V::Bool(q)]), V::Tuple(vec![V::Int(l), V::Int(s as i64)])])
                })
                .collect(),
        )),
        "_is_call" => {
            let b = bidarg(0)?.ok_or_else(|| PyValueError::new_err("bid"))?;
            Ok(V::Bool(l0::_is_call(&b, arg!(1, i64), arg!(2, u8))))
        }
        "_call_key" => l0::_call_key(&bidarg(0)?.ok_or_else(|| PyValueError::new_err("bid"))?).map(V::Str),
        "_swap_1c_answer" => Ok(V::Bid(l0::_swap_1c_answer(&bidarg(0)?.ok_or_else(|| PyValueError::new_err("bid"))?))),
        "_s2_side_suit" => Ok(os(l0::_s2_side_suit(e, arg!(0, u8)))),
        "_game_level" => Ok(V::Int(l0::_game_level(arg!(0, u8)))),
        "_nt_five_major_quality_ok" => Ok(V::Bool(l0::_nt_five_major_quality_ok(sys_opt(arg!(1, bool)), e, arg!(0, u8)))),
        "_nt_response_thresholds" => {
            let t = l0::_nt_response_thresholds(ntsys(arg!(0, i64), system));
            let items = [
                ("pass_max", t.pass_max),
                ("invite_lo", t.invite_lo),
                ("invite_hi", t.invite_hi),
                ("game_lo", t.game_lo),
                ("quant_lo", t.quant_lo),
                ("quant_hi", t.quant_hi),
                ("slam_lo", t.slam_lo),
                ("texas_min", t.texas_min),
            ];
            Ok(V::List(items.iter().map(|(k, v)| V::Tuple(vec![V::Str(k.to_string()), V::Int(*v)])).collect()))
        }
        "_nt_transfers" => Ok(V::Bool(l0::_nt_transfers(ntsys(arg!(0, i64), system), &arg!(1, String)))),
        "_nt_overcall_range" => {
            let r = l0::_nt_overcall_range(system);
            Ok(V::Int(if r.is_overcall16() { 2 } else { 1 }))
        }
        "_strong_two" => Ok(V::Bool(l0::_strong_two(bidarg(0)?.as_ref(), sys_opt(arg!(1, bool))))),
        "_partner_suit_lengths" => Ok(V::List(
            l0::_partner_suit_lengths(st, sys_opt(arg!(0, bool)))
                .into_iter()
                .map(|(s, n)| V::Tuple(vec![V::Int(s as i64), V::Int(n)]))
                .collect(),
        )),
        "_benj_solid" => Ok(os(l0::_benj_solid(e, arg!(0, i64)))),
        "_nt_after_1c_eval" => {
            let r = l0::_nt_after_1c_eval(arg!(0, Option<i64>), arg!(1, Option<u8>), st.seat, e);
            Ok(V::Int(r.hcp))
        }
        _ => return Err(PyValueError::new_err(format!("not ported: {name}"))),
    })
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn nb_l0_extra_call<'py>(
    py: Python<'py>,
    name: &str,
    hand_codes: Vec<u8>,
    seat: u8,
    dealer: u8,
    vul: &str,
    auction: Vec<BidIn>,
    system: &str,
    systems_dir: &str,
    args: Bound<'py, PyTuple>,
) -> PyResult<Bound<'py, PyTuple>> {
    let vul = Vulnerability::from_value(vul).ok_or_else(|| PyValueError::new_err("bad vulnerability"))?;
    let hand = Hand { cards: hand_codes.into_iter().map(Card::from_code52).collect() };
    let auction: Vec<Bid> = auction.into_iter().map(bid_from).collect();
    let st = bb::parse_auction(seat, dealer, &auction, vul);
    let e = bb::evaluate_hand(&hand);
    let sys = bs::get_system(Path::new(systems_dir), system);
    match run(name, &st, &e, &sys, &args)? {
        Ok(v) => PyTuple::new(py, ["ok".into_pyobject(py)?.into_any(), to_py(py, &v)?]),
        Err(t) => PyTuple::new(py, ["exc".into_pyobject(py)?.into_any(), t.into_pyobject(py)?.into_any()]),
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(nb_l0_extra_call, m)?)?;
    Ok(())
}
