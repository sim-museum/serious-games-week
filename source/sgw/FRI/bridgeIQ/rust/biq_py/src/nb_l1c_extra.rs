// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::nb_l0::NtSys;
use biq_core::bidder::nb_l1c as l1;
use biq_core::bidder_base as bb;
use biq_core::bidding_systems as bs;
use biq_core::models::{Bid, Card, Hand, Suit, Vulnerability};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use std::path::Path;

type BidIn = (i64, Option<u8>, bool, bool, bool, bool, String, String);

fn bid_from(t: BidIn) -> Bid {
    Bid { level: t.0, suit: t.1, is_pass: t.2, is_double: t.3, is_redouble: t.4, alert: t.5, explanation: t.6, rule_reason: t.7 }
}

enum V {
    None,
    Bool(bool),
    Int(i64),
    Bid(Bid),
    Tuple(Vec<V>),
}

fn ob(o: Option<Bid>) -> V {
    o.map_or(V::None, V::Bid)
}

fn to_py<'py>(py: Python<'py>, v: &V) -> PyResult<Bound<'py, PyAny>> {
    Ok(match v {
        V::None => py.None().into_bound(py),
        V::Bool(b) => b.into_pyobject(py)?.to_owned().into_any(),
        V::Int(i) => i.into_pyobject(py)?.into_any(),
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
        V::Tuple(xs) => PyTuple::new(py, xs.iter().map(|x| to_py(py, x)).collect::<PyResult<Vec<_>>>()?)?.into_any(),
    })
}

fn ntsys(kind: i64, s: &bs::BiddingSystem) -> NtSys<'_> {
    match kind {
        0 => NtSys::Plain(s),
        1 => NtSys::Overcall(s),
        _ => NtSys::Overcall16(s),
    }
}

fn run(name: &str, st: &bb::AuctionState, e: &bb::HandEval, system: &bs::BiddingSystem, a: &Bound<'_, PyTuple>) -> PyResult<Result<V, String>> {
    macro_rules! arg {
        ($i:expr, $t:ty) => {
            a.get_item($i)?.extract::<$t>()?
        };
    }
    let bidarg = |i: usize| -> PyResult<Bid> {
        a.get_item(i)?.extract::<Option<BidIn>>()?.map(bid_from).ok_or_else(|| PyValueError::new_err("bid"))
    };
    Ok(match name {
        "_respond_to_1nt" => Ok(V::Bid(l1::_respond_to_1nt(e, ntsys(arg!(0, i64), system)))),
        "_respond_to_2nt" => Ok(V::Bid(l1::_respond_to_2nt(e, ntsys(arg!(0, i64), system)))),
        "_xfer_4c_4m" => l1::_xfer_4c_4m(st, e, ntsys(arg!(0, i64), system)).map(ob),
        "_nt_top_inv_game" => {
            let kind = arg!(1, i64);
            let sys = if kind < 0 { None } else { Some(ntsys(kind, system)) };
            Ok(V::Bool(l1::_nt_top_inv_game(st, arg!(0, i64), sys)))
        }
        "_stayman_2nt_game" => {
            let sys = if arg!(0, bool) { None } else { Some(system) };
            l1::_stayman_2nt_game(st, e, sys, arg!(1, bool), arg!(2, bool)).map(ob)
        }
        "_p1c1d_nt_rebid" => l1::_p1c1d_nt_rebid(st, e, &bidarg(0)?).map(ob),
        "_precision_2c_rebid" => Ok(V::Bid(l1::_precision_2c_rebid(st, e, &bidarg(0)?))),
        "_precision_2d_rebid" => Ok(V::Bid(l1::_precision_2d_rebid(st, e, &bidarg(0)?))),
        "_precision_2d_relay_followup" => Ok(V::Bid(l1::_precision_2d_relay_followup(st, e, &bidarg(0)?))),
        "_stayman_3s_slam_try" => Ok(ob(l1::_stayman_3s_slam_try(st, e, &bidarg(0)?, &bidarg(1)?))),
        "_jacoby_3m_cont" => Ok(ob(l1::_jacoby_3m_cont(st, e, &bidarg(0)?, &bidarg(1)?, system))),
        "_weak_two_2nt_rebid" => l1::_weak_two_2nt_rebid(st, e, &bidarg(0)?, system).map(V::Bid),
        "_nmf_responder_rebid" => Ok(V::Bid(l1::_nmf_responder_rebid(e, &bidarg(0)?, arg!(1, Option<u8>)))),
        "_minor_3m_seq" => {
            let sys = if arg!(1, bool) { Some(system) } else { None };
            Ok(l1::_minor_3m_seq(st, arg!(0, bool), sys).map_or(V::None, |(m, r)| V::Tuple(vec![V::Int(m as i64), V::Int(r as i64)])))
        }
        "_multi_landy_overcall" => Ok(ob(l1::_multi_landy_overcall(e, arg!(0, i64)))),
        "_advance_new_suit_or_nt" => {
            let levels = arg!(0, Vec<i64>);
            let exclude = arg!(1, Vec<u8>);
            let f = |s: Suit| -> Result<i64, String> { levels.get(s as usize).copied().ok_or_else(|| "IndexError".to_string()) };
            l1::_advance_new_suit_or_nt(st, e, &f, &exclude).map(ob)
        }
        "_legalize_bid" => {
            let chosen = a.get_item(0)?.extract::<Option<BidIn>>()?.map(bid_from);
            bb::legalize_bid(chosen.as_ref(), st.seat, &st.bids).map(V::Bid)
        }
        _ => return Err(PyValueError::new_err(format!("not ported: {name}"))),
    })
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn nb_l1c_extra_call<'py>(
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
    m.add_function(wrap_pyfunction!(nb_l1c_extra_call, m)?)?;
    Ok(())
}

