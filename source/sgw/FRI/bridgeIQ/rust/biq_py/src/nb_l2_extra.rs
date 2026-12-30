// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::nb_l2 as l2;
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
    Str(String),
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
        V::Str(s) => s.as_str().into_pyobject(py)?.into_any(),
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

fn bids_v(st: &bb::AuctionState) -> V {
    V::Tuple(
        st.bids
            .iter()
            .map(|(s, b)| {
                V::Tuple(vec![
                    V::Int(*s as i64),
                    V::Int(b.level),
                    b.suit.map_or(V::None, |x| V::Int(x as i64)),
                    V::Bool(b.is_pass),
                    V::Bool(b.is_double),
                    V::Bool(b.is_redouble),
                    V::Bool(b.alert),
                    V::Str(b.explanation.clone()),
                    V::Str(b.rule_reason.clone()),
                ])
            })
            .collect(),
    )
}

fn view_v(view: Option<bb::AuctionState>, attr: V, mode: Option<&str>) -> V {
    let m = mode.map_or(V::None, |s| V::Str(s.to_string()));
    match view {
        None => V::Tuple(vec![V::Str("same".into()), V::None, V::None, m, V::None, V::None]),
        Some(st) => V::Tuple(vec![
            V::Str("view".into()),
            bids_v(&st),
            attr,
            m,
            st.opener_seat.map_or(V::None, |s| V::Int(s as i64)),
            V::Int(st.last_level),
        ]),
    }
}

fn run(name: &str, st: &bb::AuctionState, e: &bb::HandEval, system: &bs::BiddingSystem, a: &Bound<'_, PyTuple>) -> PyResult<Result<V, String>> {
    macro_rules! arg {
        ($i:expr, $t:ty) => {
            a.get_item($i)?.extract::<$t>()?
        };
    }
    let sys_opt = |uses: bool| if uses { Some(system) } else { None };
    Ok(match name {
        "_benj_2c_second" => {
            let x = a.get_item(0)?.extract::<Option<BidIn>>()?.map(bid_from).ok_or_else(|| PyValueError::new_err("bid"))?;
            l2::_benj_2c_second(st, e, system, &x).map(ob)
        }
        "_benj_view" => {
            let (v, mode) = l2::_benj_view(st, system);
            let gf = if v.is_some() { V::Bool(true) } else { V::None };
            Ok(view_v(v, gf, mode))
        }
        "_nt_after_2c_view" => {
            let v = l2::_nt_after_2c_view(st, system);
            let at = if v.is_some() { V::Bool(true) } else { V::None };
            Ok(view_v(v, at, None))
        }
        "_nt_after_1c_view" => Ok(match l2::_nt_after_1c_view(st, system) {
            None => view_v(None, V::None, None),
            Some((v, lvl)) => view_v(Some(v), V::Int(lvl), None),
        }),
        "_switch_1c_view" => {
            let (v, mode) = l2::_switch_1c_view(st, system);
            Ok(view_v(v, V::None, mode))
        }
        "_minor_3m_invite_read" => l2::_minor_3m_invite_read(st, e, arg!(0, Option<u8>), sys_opt(arg!(1, bool))).map(ob),
        "_minor_3m_opener_signoff" => l2::_minor_3m_opener_signoff(st, e, sys_opt(arg!(0, bool))).map(ob),
        "_minor_3m_resp_cont" => l2::_minor_3m_resp_cont(st, e, sys_opt(arg!(0, bool))).map(ob),
        "_strong_2c_second" => l2::_strong_2c_second(st, e, system, arg!(0, bool)).map(ob),
        "_partner_min_hcp" => l2::_partner_min_hcp(st, sys_opt(arg!(0, bool))).map(V::Int),
        "_open_sayc" => l2::_open_sayc(e, system, if arg!(0, bool) { Some(st) } else { None }).map(V::Bid),
        "_open_precision" => l2::_open_precision(e, system, if arg!(0, bool) { Some(st) } else { None }).map(V::Bid),
        _ => return Err(PyValueError::new_err(format!("not ported: {name}"))),
    })
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn nb_l2_extra_call<'py>(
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
    m.add_function(wrap_pyfunction!(nb_l2_extra_call, m)?)?;
    Ok(())
}
