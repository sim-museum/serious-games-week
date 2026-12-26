// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::nb_l1b as l1;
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

enum V {
    None,
    Bool(bool),
    Bid(Bid),
}

fn ob(r: Result<Option<Bid>, String>) -> Result<V, String> {
    r.map(|o| o.map_or(V::None, V::Bid))
}

fn run(name: &str, st: &bb::AuctionState, e: &bb::HandEval, system: &bs::BiddingSystem, a: &Bound<'_, PyTuple>) -> PyResult<Result<V, String>> {
    let bidarg = |i: usize| -> PyResult<Option<Bid>> { Ok(a.get_item(i)?.extract::<Option<BidIn>>()?.map(bid_from)) };
    let need = |i: usize| -> PyResult<Bid> { bidarg(i)?.ok_or_else(|| PyValueError::new_err("bid")) };
    Ok(match name {
        "_resp_1nt_misfit" => ob(l1::_resp_1nt_misfit(&need(0)?, st, e, system)),
        "_negx_raise_comp" => ob(l1::_negx_raise_comp(&need(0)?, st, e)),
        "_legalize" => ob(l1::_legalize(bidarg(0)?.as_ref(), st)),
        "_switch_1c_out" => {
            let mode = a.get_item(1)?.extract::<Option<String>>()?;
            let hcp = a.get_item(2)?.extract::<i64>()?;
            Ok(V::Bid(l1::_switch_1c_out(&need(0)?, mode.as_deref(), hcp)))
        }
        "_bid_minor_naturally" => Ok(V::Bool(l1::_bid_minor_naturally(st, a.get_item(0)?.extract::<u8>()?))),
        _ => return Err(PyValueError::new_err(format!("not ported: {name}"))),
    })
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn nb_l1b_extra_call<'py>(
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
    let val = match run(name, &st, &e, &sys, &args)? {
        Ok(V::None) => py.None().into_bound(py),
        Ok(V::Bool(b)) => b.into_pyobject(py)?.to_owned().into_any(),
        Ok(V::Bid(b)) => bid_py(py, &b)?,
        Err(t) => return PyTuple::new(py, ["exc".into_pyobject(py)?.into_any(), t.into_pyobject(py)?.into_any()]),
    };
    PyTuple::new(py, ["ok".into_pyobject(py)?.into_any(), val])
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(nb_l1b_extra_call, m)?)?;
    Ok(())
}
