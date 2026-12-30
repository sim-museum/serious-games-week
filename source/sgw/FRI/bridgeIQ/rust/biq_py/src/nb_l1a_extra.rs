// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::nb_l1a as l1;
use biq_core::bidder_base as bb;
use biq_core::bidding_systems as bs;
use biq_core::models::{Bid, Card, Hand, Vulnerability};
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

fn vb(b: Option<Bid>) -> V {
    b.map_or(V::None, V::Bid)
}

#[allow(clippy::too_many_arguments)]
fn run(
    name: &str,
    st: &bb::AuctionState,
    e: &bb::HandEval,
    system: &bs::BiddingSystem,
    hand_seat: (u8, u8, Vulnerability),
    systems_dir: &str,
    a: &Bound<'_, PyTuple>,
) -> PyResult<Result<V, String>> {
    macro_rules! arg {
        ($i:expr, $t:ty) => {
            a.get_item($i)?.extract::<$t>()?
        };
    }
    let bidarg = |i: usize| -> PyResult<Bid> {
        a.get_item(i)?.extract::<Option<BidIn>>()?.map(bid_from).ok_or_else(|| PyValueError::new_err("bid"))
    };
    let sys_opt = |flag: bool| if flag { Some(system) } else { None };
    let data_dir = Path::new(systems_dir).parent().unwrap_or(Path::new("."));
    Ok(match name {
        "_resolve_rkc_keys" => {
            let r = l1::_resolve_rkc_keys(e, st, &bidarg(0)?, &arg!(1, String), sys_opt(arg!(2, bool)), data_dir);
            r.map(|(k, q)| V::Tuple(vec![V::Int(k), q.map_or(V::None, V::Bool)]))
        }
        "_s2_try" => l1::_s2_try(&bidarg(0)?, st).map(vb),
        "_nt_after_1c_fix" => {
            l1::_nt_after_1c_fix(&bidarg(0)?, st, arg!(1, Option<i64>), e).map(V::Bid)
        }
        "_nt_after_2c_fix" => {
            let view_auction = a.get_item(1)?.extract::<Option<Vec<BidIn>>>()?;
            let b = bidarg(0)?;
            match view_auction {
                None => l1::_nt_after_2c_fix(&b, st, true, st, e).map(V::Bid),
                Some(va) => {
                    let va: Vec<Bid> = va.into_iter().map(bid_from).collect();
                    let view = bb::parse_auction(hand_seat.0, hand_seat.1, &va, hand_seat.2);
                    l1::_nt_after_2c_fix(&b, &view, false, st, e).map(V::Bid)
                }
            }
        }
        "_benj_out" => l1::_benj_out(&bidarg(0)?, &arg!(1, String), st).map(V::Bid),
        "_strong_2c_second_calls" => l1::_strong_2c_second_calls(st, e, system, &bidarg(0)?).map(vb),
        "_opening_min_hcp" => Ok(V::Int(l1::_opening_min_hcp(&bidarg(0)?, sys_opt(arg!(1, bool))))),
        "_response_min_hcp" => {
            let opening = a.get_item(1)?.extract::<Option<BidIn>>()?.map(bid_from);
            l1::_response_min_hcp(&bidarg(0)?, opening.as_ref(), sys_opt(arg!(2, bool))).map(V::Int)
        }
        "_balance_1m2m" => Ok(vb(l1::_balance_1m2m(st, e, &bidarg(0)?))),
        "_negx_2l_min8" => Ok(vb(l1::_negx_2l_min8(st, e, &bidarg(0)?))),
        _ => return Err(PyValueError::new_err(format!("not ported: {name}"))),
    })
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn nb_l1a_extra_call<'py>(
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
    match run(name, &st, &e, &sys, (seat, dealer, vul), systems_dir, &args)? {
        Ok(v) => PyTuple::new(py, ["ok".into_pyobject(py)?.into_any(), to_py(py, &v)?]),
        Err(t) => PyTuple::new(py, ["exc".into_pyobject(py)?.into_any(), t.into_pyobject(py)?.into_any()]),
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(nb_l1a_extra_call, m)?)?;
    Ok(())
}
