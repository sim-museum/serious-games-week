// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder_base as bb;
use biq_core::bidding_systems as bs;
use biq_core::models::{Bid, Card, Hand, Vulnerability};
use pyo3::exceptions::{PyKeyError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use std::path::Path;

type BidIn = (i64, Option<u8>, bool, bool, bool, bool, String, String);

fn bid_from(t: BidIn) -> Bid {
    Bid { level: t.0, suit: t.1, is_pass: t.2, is_double: t.3, is_redouble: t.4, alert: t.5, explanation: t.6, rule_reason: t.7 }
}

fn bid_dict<'py>(py: Python<'py>, b: &Bid) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("level", b.level)?;
    d.set_item("suit", b.suit.map(|s| s as i64))?;
    d.set_item("is_pass", b.is_pass)?;
    d.set_item("is_double", b.is_double)?;
    d.set_item("is_redouble", b.is_redouble)?;
    d.set_item("alert", b.alert)?;
    d.set_item("explanation", &b.explanation)?;
    d.set_item("rule_reason", &b.rule_reason)?;
    Ok(d)
}

fn bids_list<'py>(py: Python<'py>, bs_: &[Bid]) -> PyResult<Bound<'py, PyList>> {
    let l = PyList::empty(py);
    for b in bs_ {
        l.append(bid_dict(py, b)?)?;
    }
    Ok(l)
}

fn seat_bids_list<'py>(py: Python<'py>, v: &[(u8, Bid)]) -> PyResult<Bound<'py, PyList>> {
    let l = PyList::empty(py);
    for (s, b) in v {
        l.append((*s as i64, bid_dict(py, b)?))?;
    }
    Ok(l)
}

fn ints(v: &[u8]) -> Vec<i64> {
    v.iter().map(|&x| x as i64).collect()
}

fn suit_map<'py>(py: Python<'py>, vals: &[impl IntoPyObject<'py> + Copy]) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    for (i, v) in vals.iter().enumerate() {
        d.set_item(i as i64, *v)?;
    }
    Ok(d)
}

fn kerr(e: String) -> PyErr {
    PyKeyError::new_err(e)
}

fn system_dict<'py>(py: Python<'py>, s: &bs::BiddingSystem) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("name", &s.name)?;
    d.set_item("description", &s.description)?;
    d.set_item("one_nt_min_hcp", s.one_nt_min_hcp)?;
    d.set_item("one_nt_max_hcp", s.one_nt_max_hcp)?;
    d.set_item("one_nt_allow_five_card_heart", s.one_nt_allow_five_card_heart)?;
    d.set_item("one_nt_allow_five_card_spade", s.one_nt_allow_five_card_spade)?;
    d.set_item("one_nt_allow_six_card_minor", s.one_nt_allow_six_card_minor)?;
    d.set_item("two_nt_min_hcp", s.two_nt_min_hcp)?;
    d.set_item("two_nt_max_hcp", s.two_nt_max_hcp)?;
    d.set_item("strong_open_call", &s.strong_open_call)?;
    d.set_item("strong_open_min_hcp", s.strong_open_min_hcp)?;
    d.set_item("one_major_card_min", s.one_major_card_min)?;
    d.set_item("weak_two_diamonds", s.weak_two_diamonds)?;
    d.set_item("weak_two_majors", s.weak_two_majors)?;
    d.set_item("strong_two_diamonds", s.strong_two_diamonds)?;
    d.set_item("strong_two_majors", s.strong_two_majors)?;
    d.set_item("benjamin", s.benjamin)?;
    d.set_item("weak_two_min_hcp", s.weak_two_min_hcp)?;
    d.set_item("weak_two_max_hcp", s.weak_two_max_hcp)?;
    d.set_item("one_diamond_min_hcp", s.one_diamond_min_hcp)?;
    d.set_item("one_diamond_max_hcp", s.one_diamond_max_hcp)?;
    d.set_item("precision_two_clubs_min_hcp", s.precision_two_clubs_min_hcp)?;
    d.set_item("precision_two_clubs_max_hcp", s.precision_two_clubs_max_hcp)?;
    d.set_item("precision_two_diamonds_shape", &s.precision_two_diamonds_shape)?;
    d.set_item("two_over_one_min_hcp", s.two_over_one_min_hcp)?;
    d.set_item("one_nt_response_min_hcp", s.one_nt_response_min_hcp)?;
    d.set_item("one_nt_response_max_hcp", s.one_nt_response_max_hcp)?;
    d.set_item("rebid_one_nt_range", s.rebid_one_nt_range)?;
    d.set_item("jump_rebid_two_nt_range", s.jump_rebid_two_nt_range)?;
    d.set_item("rkc_variant", &s.rkc_variant)?;
    d.set_item("conventions", s.conventions.iter().cloned().collect::<Vec<String>>())?;
    let rr = PyDict::new(py);
    for f in &s.raw_rules.items {
        rr.set_item(&f.name, (&f.name, f.enabled, f.value, &f.raw))?;
    }
    d.set_item("raw_rules", rr)?;
    d.set_item("source_path", &s.source_path)?;
    Ok(d)
}

#[pyfunction]
fn bs_get_system<'py>(py: Python<'py>, dir: &str, name: &str) -> PyResult<Bound<'py, PyDict>> {
    system_dict(py, &bs::get_system(Path::new(dir), name))
}

#[pyfunction]
fn bs_clear_cache() {
    bs::clear_cache();
}

#[pyfunction]
fn bs_list_systems() -> Vec<String> {
    crate::module_fns::hit("bidding_systems.list_systems");
    bs::list_systems()
}

#[pyfunction]
fn bs_catalog() -> Vec<(String, String)> {
    bs::CATALOG.iter().map(|(n, c, _)| (n.to_string(), c.to_string())).collect()
}

#[pyfunction]
fn bs_aliases() -> Vec<(String, String)> {
    bs::ALIASES.iter().map(|(a, c)| (a.to_string(), c.to_string())).collect()
}

#[pyfunction]
fn bs_system_has(dir: &str, name: &str, flag: &str) -> bool {
    bs::get_system(Path::new(dir), name).has(flag)
}

#[pyfunction]
#[pyo3(signature = (dir, name, flag, default=None))]
fn bs_system_value(dir: &str, name: &str, flag: &str, default: Option<i64>) -> Option<i64> {
    bs::get_system(Path::new(dir), name).value(flag, default)
}

#[pyfunction]
fn bs_system_name_for_refprog_code(code: &str) -> Option<String> {
    bs::system_name_for_refprog_code(code)
}

#[pyfunction]
fn bb_evaluate_hand<'py>(py: Python<'py>, codes: Vec<u8>) -> PyResult<Bound<'py, PyDict>> {
    crate::module_fns::hit("native_bidder.evaluate_hand");
    if codes.iter().any(|&c| c >= 52) {
        return Err(PyValueError::new_err("bad card code"));
    }
    let hand = Hand { cards: codes.into_iter().map(Card::from_code52).collect() };
    let e = bb::evaluate_hand(&hand);
    let d = PyDict::new(py);
    d.set_item("hcp", e.hcp)?;
    d.set_item("suit_lengths", suit_map(py, &e.suit_lengths)?)?;
    d.set_item("suit_hcp", suit_map(py, &e.suit_hcp)?)?;
    d.set_item("distribution", e.distribution.to_vec())?;
    d.set_item("longest_suit", e.longest_suit as i64)?;
    d.set_item("second_suit", e.second_suit.map(|s| s as i64))?;
    d.set_item("is_balanced", e.is_balanced)?;
    d.set_item("is_semi_balanced", e.is_semi_balanced)?;
    d.set_item("voids", e.voids)?;
    d.set_item("singletons", e.singletons)?;
    d.set_item("doubletons", e.doubletons)?;
    d.set_item("losers", e.losers)?;
    d.set_item("controls", e.controls)?;
    d.set_item("quick_tricks", e.quick_tricks)?;
    d.set_item("playing_tricks", e.playing_tricks)?;
    d.set_item("five_card_majors", ints(&e.five_card_majors))?;
    d.set_item("six_card_suits", ints(&e.six_card_suits))?;
    d.set_item("has_ace", suit_map(py, &e.has_ace)?)?;
    d.set_item("has_king", suit_map(py, &e.has_king)?)?;
    d.set_item("has_queen", suit_map(py, &e.has_queen)?)?;
    d.set_item("top5", suit_map(py, &e.top5)?)?;
    Ok(d)
}

#[pyfunction]
fn bb_parse_auction<'py>(py: Python<'py>, seat: u8, dealer: u8, auction: Vec<BidIn>, vul: &str) -> PyResult<Bound<'py, PyDict>> {
    crate::module_fns::hit("native_bidder.parse_auction");
    if seat > 3 || dealer > 3 {
        return Err(PyValueError::new_err("bad seat"));
    }
    let vulnerability = Vulnerability::from_value(vul).ok_or_else(|| PyValueError::new_err("bad vulnerability"))?;
    let auction: Vec<Bid> = auction.into_iter().map(bid_from).collect();
    let st = bb::parse_auction(seat, dealer, &auction, vulnerability);
    let d = PyDict::new(py);
    d.set_item("seat", st.seat as i64)?;
    d.set_item("dealer", st.dealer as i64)?;
    d.set_item("bids", seat_bids_list(py, &st.bids)?)?;
    match &st.last_non_pass {
        Some((s, b)) => d.set_item("last_non_pass", (*s as i64, bid_dict(py, b)?))?,
        None => d.set_item("last_non_pass", py.None())?,
    }
    d.set_item("consecutive_passes", st.consecutive_passes)?;
    d.set_item("opener_seat", st.opener_seat.map(|s| s as i64))?;
    match &st.opening_bid {
        Some(b) => d.set_item("opening_bid", bid_dict(py, b)?)?,
        None => d.set_item("opening_bid", py.None())?,
    }
    d.set_item("partner_bids", bids_list(py, &st.partner_bids)?)?;
    d.set_item("my_bids", bids_list(py, &st.my_bids)?)?;
    d.set_item("rho_bids", bids_list(py, &st.rho_bids)?)?;
    d.set_item("lho_bids", bids_list(py, &st.lho_bids)?)?;
    d.set_item("suit_bid_by_partner", ints(&st.suit_bid_by_partner))?;
    d.set_item("suit_bid_by_me", ints(&st.suit_bid_by_me))?;
    d.set_item("suit_bid_by_opps", ints(&st.suit_bid_by_opps))?;
    d.set_item("opp_overcalled", st.opp_overcalled)?;
    d.set_item("is_competitive", st.is_competitive)?;
    d.set_item("last_suit_bid", st.last_suit_bid.map(|s| s as i64))?;
    d.set_item("last_level", st.last_level)?;
    d.set_item("vulnerability", st.vulnerability.value())?;
    Ok(d)
}

#[pyfunction]
fn bb_is_legal_after(prev_level: i64, prev_suit: Option<u8>, level: i64, suit: Option<u8>) -> PyResult<bool> {
    bb::is_legal_after(prev_level, prev_suit, level, suit).map_err(kerr)
}

fn seat_bids_in(v: Vec<(u8, BidIn)>) -> Vec<(u8, Bid)> {
    v.into_iter().map(|(s, b)| (s, bid_from(b))).collect()
}

#[pyfunction]
fn bb_is_legal_bid(b: Option<BidIn>, seat: u8, bids: Vec<(u8, BidIn)>) -> PyResult<bool> {
    crate::module_fns::hit("native_bidder._is_legal_bid");
    let b = b.map(bid_from);
    bb::is_legal_bid(b.as_ref(), seat, &seat_bids_in(bids)).map_err(kerr)
}

#[pyfunction]
fn bb_highest_strain_bid<'py>(py: Python<'py>, auction: Vec<BidIn>) -> PyResult<Option<Bound<'py, PyDict>>> {
    let a: Vec<Bid> = auction.into_iter().map(bid_from).collect();
    bb::highest_strain_bid(&a).map_err(kerr)?.map(|b| bid_dict(py, &b)).transpose()
}

#[pyfunction]
fn bb_legalize_bid<'py>(py: Python<'py>, chosen: Option<BidIn>, seat: u8, bids: Vec<(u8, BidIn)>) -> PyResult<Bound<'py, PyDict>> {
    let c = chosen.map(bid_from);
    let r = bb::legalize_bid(c.as_ref(), seat, &seat_bids_in(bids)).map_err(kerr)?;
    bid_dict(py, &r)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(bs_get_system, m)?)?;
    m.add_function(wrap_pyfunction!(bs_clear_cache, m)?)?;
    m.add_function(wrap_pyfunction!(bs_list_systems, m)?)?;
    m.add_function(wrap_pyfunction!(bs_catalog, m)?)?;
    m.add_function(wrap_pyfunction!(bs_aliases, m)?)?;
    m.add_function(wrap_pyfunction!(bs_system_has, m)?)?;
    m.add_function(wrap_pyfunction!(bs_system_value, m)?)?;
    m.add_function(wrap_pyfunction!(bs_system_name_for_refprog_code, m)?)?;
    m.add_function(wrap_pyfunction!(bb_evaluate_hand, m)?)?;
    m.add_function(wrap_pyfunction!(bb_parse_auction, m)?)?;
    m.add_function(wrap_pyfunction!(bb_is_legal_after, m)?)?;
    m.add_function(wrap_pyfunction!(bb_is_legal_bid, m)?)?;
    m.add_function(wrap_pyfunction!(bb_highest_strain_bid, m)?)?;
    m.add_function(wrap_pyfunction!(bb_legalize_bid, m)?)?;
    Ok(())
}
