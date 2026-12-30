// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod app_switch;
mod bidder_call;
mod play_b;
mod play_sim;
pub mod wire;
mod nb_l0_extra;
mod nb_l1b_extra;
mod nb_l1c_extra;
mod nb_l2_extra;
mod nb_l34a_extra;
mod nb_l34b_extra;
mod nb_l5a_extra;
mod nb_l5b_extra;
mod nb_l6_extra;
mod nb_top_extra;
mod nb_l1a_extra;
pub mod module_fns;
mod bidding;
mod helpers_extra;
mod helpers_l2_extra;
mod infer_rt_extra;
mod play_a;
mod play_c;
mod play_d;
mod play_e;
mod play_g;
mod play_n;
use biq_core::models::{self, Card, Contract, Hand, Vulnerability};
use biq_core::scoring;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use biq_core::dds;

fn dds_exit_hook(py: Python<'_>) {
    let _ = py.import("backend.dds");
}

pub fn nogil<T: pyo3::marker::Ungil, F: FnOnce() -> T + pyo3::marker::Ungil>(py: Python<'_>, f: F) -> T {
    static HOLD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *HOLD.get_or_init(|| std::env::var("BIQ_RS_HOLD_GIL").map(|v| v == "1").unwrap_or(false)) {
        f()
    } else {
        py.detach(f)
    }
}

const SEATS: [&str; 4] = ["N", "E", "S", "W"];
const STRAINS: [&str; 5] = ["S", "H", "D", "C", "NT"];

fn table_dict<'py>(py: Python<'py>, t: &dds::DdTable) -> PyResult<Bound<'py, PyDict>> {
    let out = PyDict::new(py);
    for (se, row) in t.iter().enumerate() {
        let d = PyDict::new(py);
        for (st, v) in row.iter().enumerate() {
            if let Some(n) = v {
                d.set_item(STRAINS[st], n)?;
            }
        }
        out.set_item(SEATS[se], d)?;
    }
    Ok(out)
}

#[pyfunction]
#[pyo3(signature = (strain_i, leader, current_trick_52, sample_pbns, solutions=3))]
fn dds_solve<'py>(py: Python<'py>, strain_i: i32, leader: i32, current_trick_52: Vec<u8>, sample_pbns: Vec<String>, solutions: i32) -> PyResult<Bound<'py, PyDict>> {
    dds_exit_hook(py);
    let refs: Vec<&str> = sample_pbns.iter().map(|s| s.as_str()).collect();
    let r = py.detach(|| dds::solve_checked(strain_i, leader, &current_trick_52, &refs, solutions)).map_err(pyo3::exceptions::PyRuntimeError::new_err)?;
    let out = PyDict::new(py);
    for (c, v) in r {
        out.set_item(c, v)?;
    }
    Ok(out)
}

#[pyfunction]
fn dds_solve_dd_table<'py>(py: Python<'py>, pbn: &str) -> PyResult<Bound<'py, PyDict>> {
    dds_exit_hook(py);
    let t = py.detach(|| dds::solve_dd_table(pbn)).map_err(pyo3::exceptions::PyRuntimeError::new_err)?;
    table_dict(py, &t)
}

#[pyfunction]
fn dds_solve_dd_tables_par<'py>(py: Python<'py>, pbns: Vec<String>, vul_mode: i32) -> PyResult<Vec<(Bound<'py, PyDict>, i64)>> {
    dds_exit_hook(py);
    let refs: Vec<&str> = pbns.iter().map(|s| s.as_str()).collect();
    let r = py.detach(|| dds::solve_dd_tables_par(&refs, vul_mode)).map_err(pyo3::exceptions::PyRuntimeError::new_err)?;
    r.iter().map(|(t, p)| Ok((table_dict(py, t)?, *p))).collect()
}

#[pyfunction]
#[pyo3(signature = (pbns, strains=vec!["S".to_string(), "H".to_string(), "D".to_string(), "C".to_string(), "NT".to_string()]))]
fn dds_solve_dd_tables<'py>(py: Python<'py>, pbns: Vec<String>, strains: Vec<String>) -> PyResult<Vec<Bound<'py, PyDict>>> {
    dds_exit_hook(py);
    let refs: Vec<&str> = pbns.iter().map(|s| s.as_str()).collect();
    let mask = STRAINS.map(|st| strains.iter().any(|s| s == st));
    let r = py.detach(|| dds::solve_dd_tables(&refs, mask)).map_err(pyo3::exceptions::PyRuntimeError::new_err)?;
    r.iter().map(|t| table_dict(py, t)).collect()
}

#[pyfunction]
fn dds_hold_for_exit(py: Python<'_>, timeout_s: f64) -> bool {
    py.detach(|| dds::hold_for_exit(std::time::Duration::from_secs_f64(timeout_s.max(0.0))))
}

#[pyfunction]
fn fixes_set_actor(side: u8) {
    biq_core::fixes::set_actor(side);
}

#[pyfunction]
fn dds_tiny_stats() -> Vec<u64> {
    use std::sync::atomic::Ordering::Relaxed;
    biq_core::dds_exact::TINY.iter().map(|a| a.load(Relaxed)).collect()
}

#[pyfunction]
fn dds_stats() -> Vec<f64> {
    use std::sync::atomic::Ordering::Relaxed;
    dds::STATS.iter().enumerate().map(|(i, a)| a.load(Relaxed) as f64 / if i % 3 == 1 { 1e9 } else { 1.0 }).collect()
}

#[pyfunction]
fn dds_threads() -> usize {
    dds::dds_threads()
}

#[pyfunction]
fn dds_error_message(py: Python<'_>, code: i32) -> String {
    dds_exit_hook(py);
    dds::error_message(code)
}

#[pyfunction]
fn diff_to_imps(diff: i64) -> i32 {
    scoring::diff_to_imps(diff)
}

#[pyfunction]
fn calculate_contract_score(level: u8, suit: u8, doubled: bool, redoubled: bool, tricks_made: i32, vulnerable: bool) -> i32 {
    let c = Contract { level, suit, doubled, redoubled, declarer: models::SOUTH };
    scoring::calculate_contract_score(&c, tricks_made, vulnerable)
}

#[pyfunction]
#[pyo3(signature = (codes, leader, trump=None))]
fn trick_winner(codes: Vec<u8>, leader: u8, trump: Option<u8>) -> PyResult<u8> {
    if codes.len() != 4 {
        return Err(PyValueError::new_err("a trick has 4 cards"));
    }
    let cards: Vec<Card> = codes.into_iter().map(Card::from_code52).collect();
    Ok(models::trick_winner(&cards, leader, trump))
}

#[pyfunction]
fn hand_from_pbn(pbn: &str) -> PyResult<Vec<u32>> {
    Hand::from_pbn(pbn).map(|h| h.cards.iter().map(|c| c.code52() as u32).collect()).ok_or_else(|| PyValueError::new_err("bad PBN hand"))
}

#[pyfunction]
fn hand_to_pbn(codes: Vec<u8>) -> String {
    Hand { cards: codes.into_iter().map(Card::from_code52).collect() }.to_pbn()
}

#[pyfunction]
fn hand_hcp(codes: Vec<u8>) -> i32 {
    Hand { cards: codes.into_iter().map(Card::from_code52).collect() }.hcp()
}

#[pyfunction]
fn card_from_str(s: &str) -> PyResult<u8> {
    Card::from_str(s).map(|c| c.code52()).ok_or_else(|| PyValueError::new_err("bad card"))
}

#[pyfunction]
fn is_vulnerable(vul: &str, seat: u8) -> PyResult<bool> {
    Vulnerability::from_value(vul).map(|v| v.is_vulnerable(seat)).ok_or_else(|| PyValueError::new_err("bad vulnerability"))
}

#[pymodule]
fn biq_rs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add_function(wrap_pyfunction!(diff_to_imps, m)?)?;
    m.add_function(wrap_pyfunction!(calculate_contract_score, m)?)?;
    m.add_function(wrap_pyfunction!(trick_winner, m)?)?;
    m.add_function(wrap_pyfunction!(hand_from_pbn, m)?)?;
    m.add_function(wrap_pyfunction!(hand_to_pbn, m)?)?;
    m.add_function(wrap_pyfunction!(hand_hcp, m)?)?;
    m.add_function(wrap_pyfunction!(card_from_str, m)?)?;
    m.add_function(wrap_pyfunction!(is_vulnerable, m)?)?;
    m.add_function(wrap_pyfunction!(dds_solve, m)?)?;
    m.add_function(wrap_pyfunction!(dds_solve_dd_table, m)?)?;
    m.add_function(wrap_pyfunction!(dds_solve_dd_tables_par, m)?)?;
    m.add_function(wrap_pyfunction!(dds_solve_dd_tables, m)?)?;
    m.add_function(wrap_pyfunction!(dds_error_message, m)?)?;
    m.add_function(wrap_pyfunction!(dds_hold_for_exit, m)?)?;
    m.add_function(wrap_pyfunction!(dds_threads, m)?)?;
    m.add_function(wrap_pyfunction!(dds_stats, m)?)?;
    m.add_function(wrap_pyfunction!(dds_tiny_stats, m)?)?;
    m.add_function(wrap_pyfunction!(fixes_set_actor, m)?)?;
    bidding::register(m)?;
    app_switch::register(m)?;
    bidder_call::register(m)?;
    wire::register(m)?;
    play_b::register(m)?;
    play_sim::register(m)?;
    nb_l0_extra::register(m)?;
    nb_l1b_extra::register(m)?;
    nb_l1c_extra::register(m)?;
    nb_l2_extra::register(m)?;
    nb_l34a_extra::register(m)?;
    nb_l34b_extra::register(m)?;
    nb_l5a_extra::register(m)?;
    nb_l5b_extra::register(m)?;
    nb_l6_extra::register(m)?;
    nb_top_extra::register(m)?;
    nb_l1a_extra::register(m)?;
    module_fns::register(m)?;
    helpers_extra::register(m)?;
    helpers_l2_extra::register(m)?;
    infer_rt_extra::register(m)?;
    play_a::register(m)?;
    play_c::register(m)?;
    play_d::register(m)?;
    play_e::register(m)?;
    play_g::register(m)?;
    play_n::register(m)?;
    m.add_function(wrap_pyfunction!(nb_switches_dump, m)?)?;
    Ok(())
}

#[pyfunction]
fn nb_switches_dump() -> Vec<(&'static str, String)> {
    biq_core::nb_switches::dump()
}
