// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::nb_l34a as l;
use biq_core::bidder_base as bb;
use biq_core::bidding_systems as bs;
use biq_core::models::{Bid, Card, Hand, Vulnerability};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyList, PyTuple};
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
    List(Vec<V>),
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
        V::List(xs) => PyList::new(py, xs.iter().map(|x| to_py(py, x)).collect::<PyResult<Vec<_>>>()?)?.into_any(),
    })
}

fn run(name: &str, st: &bb::AuctionState, e: &bb::HandEval, system: &bs::BiddingSystem, a: &Bound<'_, PyTuple>) -> PyResult<Result<V, String>> {
    macro_rules! arg {
        ($i:expr, $t:ty) => {
            a.get_item($i)?.extract::<$t>()?
        };
    }
    let bid_arg = |i: usize| -> PyResult<Bid> {
        Ok(bid_from(a.get_item(i)?.extract::<BidIn>()?))
    };
    Ok(match name {
        "_trump_set_level" => l::_trump_set_level(st)
            .map(|o| o.map_or(V::None, |(lv, s)| V::Tuple(vec![V::Int(lv), V::Int(s as i64)]))),
        "_cuebids_made_so_far" => l::_cuebids_made_so_far(st, arg!(0, u8)).map(|(m, p)| {
            V::Tuple(vec![
                V::List(m.into_iter().map(|s| V::Int(s as i64)).collect()),
                V::List(p.into_iter().map(|s| V::Int(s as i64)).collect()),
            ])
        }),
        "_is_gerber_4c" => l::_is_gerber_4c(st, &bid_arg(0)?).map(V::Bool),
        "_benjamin_auction" => l::_benjamin_auction(st, e, system, arg!(0, bool)).map(ob),
        "_maybe_initiate_cuebid" => l::_maybe_initiate_cuebid(st, e, arg!(0, u8)).map(ob),
        "_cue_no_pass" => l::_cue_no_pass(&bid_arg(0)?, st, e).map(ob),
        "_opener_suit_rebid" => l::_opener_suit_rebid(st, e, &bid_arg(0)?, &bid_arg(1)?, system).map(V::Bid),
        _ => return Err(PyValueError::new_err(format!("not ported: {name}"))),
    })
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn nb_l34a_extra_call<'py>(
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
    m.add_function(wrap_pyfunction!(nb_l34a_extra_call, m)?)?;
    Ok(())
}
