// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::auction_context as ac;
use biq_core::bidder::bid_sim as bsim;
use biq_core::bidder::nb_top as n;
use biq_core::bidder_base as bb;
use biq_core::bidding_systems as bs;
use biq_core::models::{Bid, Card, Hand, Vulnerability};
use biq_core::nb_switches as nbs;
use biq_core::ovcell::SwVal;
use pyo3::exceptions::{PyKeyError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyFloat, PyInt, PyList, PyString, PyTuple};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

type BidIn = (i64, Option<u8>, bool, bool, bool, bool, String, String);
type BidOut = (i64, Option<u8>, bool, bool, bool, bool, String, String);

static HITS: Mutex<BTreeMap<String, u64>> = Mutex::new(BTreeMap::new());

pub fn hit(name: &str) {
    *HITS.lock().unwrap().entry(name.to_string()).or_insert(0) += 1;
}

#[pyfunction]
fn mf_hit(name: &str) {
    hit(name);
}

#[pyfunction]
fn mf_counts() -> BTreeMap<String, u64> {
    HITS.lock().unwrap().clone()
}

#[pyfunction]
fn mf_reset() {
    HITS.lock().unwrap().clear();
}

fn bid_from(t: BidIn) -> Bid {
    Bid { level: t.0, suit: t.1, is_pass: t.2, is_double: t.3, is_redouble: t.4, alert: t.5, explanation: t.6, rule_reason: t.7 }
}

fn bid_out(b: &Bid) -> BidOut {
    (b.level, b.suit, b.is_pass, b.is_double, b.is_redouble, b.alert, b.explanation.clone(), b.rule_reason.clone())
}

#[pyfunction]
fn mf_switch_names(group: &str) -> PyResult<Vec<String>> {
    Ok(match group {
        "nb" => nbs::dump().into_iter().map(|(n, _)| n.to_string()).collect(),
        "bs" => bsim::SWITCH_NAMES.iter().map(|s| s.to_string()).collect(),
        "rt" => vec!["ENABLED".to_string()],
        "ac" => ["STRONG_2C_4NT_RKC", "BERGEN_NOT_GF", "A1_NOT_RAISE", "GF_BERGEN_FSF", "GF_P2NT_RAISE", "GF_P21_PREF"]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        other => return Err(PyValueError::new_err(format!("unknown switch group {other}"))),
    })
}

fn swval(v: &Bound<'_, PyAny>) -> PyResult<SwVal> {
    if v.is_instance_of::<PyBool>() {
        return Ok(SwVal::B(v.extract::<bool>()?));
    }
    if v.is_instance_of::<PyInt>() {
        return Ok(SwVal::I(v.extract::<i64>()?));
    }
    if v.is_instance_of::<PyFloat>() {
        return Ok(SwVal::F(v.extract::<f64>()?));
    }
    if v.is_instance_of::<PyString>() {
        return Ok(SwVal::S(v.extract::<String>()?));
    }
    if v.is_instance_of::<PyTuple>() || v.is_instance_of::<PyList>() {
        return Ok(SwVal::L(v.extract::<Vec<f64>>()?));
    }
    Err(PyValueError::new_err(format!("unsupported switch value {}", v.repr()?)))
}

#[pyfunction]
fn mf_set_switches(group: &str, items: &Bound<'_, PyDict>) -> PyResult<()> {
    let verr = |e: String| PyValueError::new_err(e);
    match group {
        "nb" => {
            let mut s: nbs::NbSwitches = nbs::SW.get().clone();
            for (k, v) in items.iter() {
                nbs::set_field(&mut s, &k.extract::<String>()?, &swval(&v)?).map_err(verr)?;
            }
            nbs::SW.set(s);
        }
        "bs" => {
            for (k, v) in items.iter() {
                bsim::set_switch(&k.extract::<String>()?, &swval(&v)?).map_err(verr)?;
            }
        }
        "rt" => {
            for (k, v) in items.iter() {
                let k = k.extract::<String>()?;
                if k != "ENABLED" {
                    return Err(PyValueError::new_err(format!("no such reason_text switch: {k}")));
                }
                biq_core::bidder::reason_text::ENABLED.set(swval(&v)?.b(&k).map_err(verr)?);
            }
        }
        "ac" => {
            for (k, v) in items.iter() {
                ac::set_switch(&k.extract::<String>()?, &swval(&v)?).map_err(verr)?;
            }
        }
        other => return Err(PyValueError::new_err(format!("unknown switch group {other}"))),
    }
    Ok(())
}

fn arr4<T: Copy + Default>(d: &Bound<'_, PyDict>, k: &str, f: impl Fn(&Bound<'_, PyAny>) -> PyResult<T>) -> PyResult<[T; 4]> {
    let item = item(d, k)?;
    let l = item.cast::<PyList>().map_err(|_| PyValueError::new_err(k.to_string()))?;
    if l.len() != 4 {
        return Err(PyValueError::new_err(format!("{k}: want 4 items")));
    }
    let mut out = [T::default(); 4];
    for (i, x) in l.iter().enumerate() {
        out[i] = f(&x)?;
    }
    Ok(out)
}

fn item<'py>(d: &Bound<'py, PyDict>, k: &str) -> PyResult<Bound<'py, PyAny>> {
    d.get_item(k)?.ok_or_else(|| PyKeyError::new_err(k.to_string()))
}
fn gi(d: &Bound<'_, PyDict>, k: &str) -> PyResult<i64> {
    item(d, k)?.extract::<i64>()
}
fn gf(d: &Bound<'_, PyDict>, k: &str) -> PyResult<f64> {
    item(d, k)?.extract::<f64>()
}
fn gb(d: &Bound<'_, PyDict>, k: &str) -> PyResult<bool> {
    item(d, k)?.extract::<bool>()
}
fn gu8(d: &Bound<'_, PyDict>, k: &str) -> PyResult<u8> {
    item(d, k)?.extract::<u8>()
}
fn gou8(d: &Bound<'_, PyDict>, k: &str) -> PyResult<Option<u8>> {
    item(d, k)?.extract::<Option<u8>>()
}
fn gvu8(d: &Bound<'_, PyDict>, k: &str) -> PyResult<Vec<u8>> {
    item(d, k)?.extract::<Vec<u8>>()
}

fn eval_from(d: &Bound<'_, PyDict>) -> PyResult<bb::HandEval> {
    let li = |x: &Bound<'_, PyAny>| x.extract::<i64>();
    let lb = |x: &Bound<'_, PyAny>| x.extract::<bool>();
    let dist: [i64; 4] = arr4(d, "distribution", li)?;
    Ok(bb::HandEval {
        hcp: gi(d, "hcp")?,
        suit_lengths: arr4(d, "suit_lengths", li)?,
        suit_hcp: arr4(d, "suit_hcp", li)?,
        distribution: dist,
        longest_suit: gu8(d, "longest_suit")?,
        second_suit: gou8(d, "second_suit")?,
        is_balanced: gb(d, "is_balanced")?,
        is_semi_balanced: gb(d, "is_semi_balanced")?,
        voids: gi(d, "voids")?,
        singletons: gi(d, "singletons")?,
        doubletons: gi(d, "doubletons")?,
        losers: gi(d, "losers")?,
        controls: gi(d, "controls")?,
        quick_tricks: gf(d, "quick_tricks")?,
        playing_tricks: gf(d, "playing_tricks")?,
        five_card_majors: gvu8(d, "five_card_majors")?,
        six_card_suits: gvu8(d, "six_card_suits")?,
        has_ace: arr4(d, "has_ace", lb)?,
        has_king: arr4(d, "has_king", lb)?,
        has_queen: arr4(d, "has_queen", lb)?,
        top5: arr4(d, "top5", li)?,
    })
}

struct Pos {
    state: bb::AuctionState,
    e: bb::HandEval,
    sysm: bs::BiddingSystem,
}

#[allow(clippy::too_many_arguments)]
fn position(seat: u8, dealer: u8, auction: Vec<BidIn>, vul: &str, eval: &Bound<'_, PyDict>, system: &str, systems_dir: &str) -> PyResult<(Pos, Vec<Bid>, Vulnerability)> {
    if seat > 3 || dealer > 3 {
        return Err(PyValueError::new_err("bad seat"));
    }
    let vul = Vulnerability::from_value(vul).ok_or_else(|| PyValueError::new_err("bad vulnerability"))?;
    let auction: Vec<Bid> = auction.into_iter().map(bid_from).collect();
    let state = bb::parse_auction(seat, dealer, &auction, vul);
    let e = eval_from(eval)?;
    let sysm = bs::get_system(Path::new(systems_dir), system);
    Ok((Pos { state, e, sysm }, auction, vul))
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn mf_decide_bid<'py>(
    py: Python<'py>,
    seat: u8,
    dealer: u8,
    auction: Vec<BidIn>,
    vul: &str,
    eval: &Bound<'py, PyDict>,
    system: &str,
    systems_dir: &str,
    data_dir: &str,
    hand_codes: Option<Vec<u8>>,
    current: Option<&str>,
) -> PyResult<BidOut> {
    hit("native_bidder.decide_bid");
    let (p, _, _) = position(seat, dealer, auction, vul, eval, system, systems_dir)?;
    let hand = hand_codes.map(|c| Hand { cards: c.into_iter().map(Card::from_code52).collect() });
    let cur = current.map(|nm| bs::get_system(Path::new(systems_dir), nm));
    let _ = py.import("backend.dds");
    let data = data_dir.to_string();
    let r = crate::nogil(py, move || {
        ac::set_current_system(cur.as_ref());
        n::decide_bid(Path::new(&data), &p.state, &p.e, &p.sysm, hand.as_ref())
    });
    r.map(|b| bid_out(&b)).map_err(pyo3::exceptions::PyRuntimeError::new_err)
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn mf_mark_system_alerts(
    seat: u8,
    dealer: u8,
    auction: Vec<BidIn>,
    vul: &str,
    system: &str,
    systems_dir: &str,
    data_dir: &str,
    current: Option<&str>,
) -> PyResult<Option<Vec<BidOut>>> {
    hit("native_bidder._mark_system_alerts");
    if seat > 3 || dealer > 3 {
        return Err(PyValueError::new_err("bad seat"));
    }
    let vul = Vulnerability::from_value(vul).ok_or_else(|| PyValueError::new_err("bad vulnerability"))?;
    let auction: Vec<Bid> = auction.into_iter().map(bid_from).collect();
    let state = bb::parse_auction(seat, dealer, &auction, vul);
    let sysm = bs::get_system(Path::new(systems_dir), system);
    ac::set_current_system(current.map(|nm| bs::get_system(Path::new(systems_dir), nm)).as_ref());
    let r = n::_mark_system_alerts(Path::new(data_dir), &state, &sysm).map_err(pyo3::exceptions::PyRuntimeError::new_err)?;
    Ok(r.map(|s| s.bids.iter().map(|(_, b)| bid_out(b)).collect()))
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(mf_hit, m)?)?;
    m.add_function(wrap_pyfunction!(mf_counts, m)?)?;
    m.add_function(wrap_pyfunction!(mf_reset, m)?)?;
    m.add_function(wrap_pyfunction!(mf_switch_names, m)?)?;
    m.add_function(wrap_pyfunction!(mf_set_switches, m)?)?;
    m.add_function(wrap_pyfunction!(mf_decide_bid, m)?)?;
    m.add_function(wrap_pyfunction!(mf_mark_system_alerts, m)?)?;
    Ok(())
}
