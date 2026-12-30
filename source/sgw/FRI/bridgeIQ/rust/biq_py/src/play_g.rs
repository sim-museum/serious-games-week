// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::wire::board_from_wire;
use biq_core::bidding_systems as sysm;
use biq_core::models::*;
use biq_core::play::engine as en;
use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple};
use std::path::Path;

fn err(s: String) -> PyErr {
    PyRuntimeError::new_err(s)
}

fn bid_t<'py>(py: Python<'py>, b: &Bid) -> PyResult<Bound<'py, PyAny>> {
    Ok(PyTuple::new(
        py,
        [
            "bid".into_pyobject(py)?.into_any(),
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

fn resp_t<'py>(py: Python<'py>, r: &en::EngineResponse) -> PyResult<Bound<'py, PyAny>> {
    let action: Bound<'py, PyAny> = match &r.action {
        en::Action::None => py.None().into_bound(py),
        en::Action::Bid(b) => bid_t(py, b)?,
        en::Action::Card(c) => ("card", c.code52()).into_pyobject(py)?.into_any(),
    };
    let cands: Bound<'py, PyAny> = match &r.candidates {
        None => py.None().into_bound(py),
        Some(en::Candidates::Bids(v)) => {
            let items = v.iter().map(|c| Ok((bid_t(py, &c.bid)?, c.score, c.explanation.clone()).into_pyobject(py)?.into_any())).collect::<PyResult<Vec<_>>>()?;
            ("bids", PyList::new(py, items)?).into_pyobject(py)?.into_any()
        }
        Some(en::Candidates::Cards(v)) => {
            let items: Vec<(u8, f64, Option<f64>)> = v.iter().map(|c| (c.card.code52(), c.score, c.expected_tricks)).collect();
            ("cards", items).into_pyobject(py)?.into_any()
        }
    };
    Ok((action, cands, r.quality, r.who.clone(), r.auction_inferences.clone(), r.reason.clone(), r.reason_tag.clone()).into_pyobject(py)?.into_any())
}

fn cards_in(v: Option<Vec<u8>>) -> Vec<Card> {
    v.unwrap_or_default().into_iter().map(Card::from_code52).collect()
}

const SEATS: [&str; 4] = ["N", "E", "S", "W"];
const STRAINS: [&str; 5] = ["S", "H", "D", "C", "NT"];

#[pyclass(name = "RsEngine")]
struct RsEngine {
    e: en::Engine,
}

#[pymethods]
impl RsEngine {
    #[new]
    #[pyo3(signature = (sys_dir, data_dir, config_path=None, verbose=false))]
    fn new(sys_dir: &str, data_dir: &str, config_path: Option<String>, verbose: bool) -> Self {
        RsEngine { e: en::Engine::new(sys_dir, data_dir, config_path, verbose) }
    }
    fn set_prefs(&mut self, name: Option<String>) {
        self.e.native_bidding_system = name;
    }
    fn set_relax(&mut self, n: i64) {
        self.e.cardplay_relax_inference = n;
    }
    fn set_verbose(&mut self, v: bool) {
        self.e.verbose = v;
    }
    fn state(&self) -> (bool, bool, String, i64, bool, Option<String>) {
        let e = &self.e;
        (e.initialized, e.dds_present, e.current_system.clone(), e.cardplay_relax_inference, e.verbose, e.config_path.clone())
    }
    fn initialize(&mut self) -> bool {
        self.e.initialize()
    }
    fn set_bidding_system(&mut self, name: &str) -> bool {
        self.e.set_bidding_system(name)
    }
    fn get_available_systems(&self) -> Vec<&'static str> {
        self.e.get_available_systems()
    }
    fn get_current_system(&self) -> String {
        self.e.get_current_system().to_string()
    }
    fn is_ready(&self) -> bool {
        self.e.is_ready()
    }
    fn cleanup(&mut self) {
        self.e.cleanup();
    }
    fn shutdown(&mut self) {
        self.e.shutdown();
    }
    fn get_bid<'py>(&self, py: Python<'py>, wire: Bound<'py, PyAny>, seat: u8) -> PyResult<Bound<'py, PyAny>> {
        let b = board_from_wire(&wire)?;
        let r = crate::nogil(py, || self.e.get_bid(&b, seat));
        resp_t(py, &r)
    }
    fn get_opening_lead<'py>(&self, py: Python<'py>, wire: Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
        let b = board_from_wire(&wire)?;
        let r = crate::nogil(py, || self.e.get_opening_lead(&b));
        resp_t(py, &r)
    }
    #[pyo3(signature = (wire, seat, cur=None))]
    fn get_card_play<'py>(&self, py: Python<'py>, wire: Bound<'py, PyAny>, seat: u8, cur: Option<Vec<u8>>) -> PyResult<Bound<'py, PyAny>> {
        let b = board_from_wire(&wire)?;
        let cur = cards_in(cur);
        let r = crate::nogil(py, || self.e.get_card_play(&b, seat, &cur)).map_err(err)?;
        resp_t(py, &r)
    }
    #[pyo3(signature = (wire, seat, cur=None, num_samples=40))]
    fn get_mc_card_play<'py>(&mut self, py: Python<'py>, wire: Bound<'py, PyAny>, seat: u8, cur: Option<Vec<u8>>, num_samples: i64) -> PyResult<Bound<'py, PyAny>> {
        let b = board_from_wire(&wire)?;
        let cur = cards_in(cur);
        let r = crate::nogil(py, || self.e.get_mc_card_play(&b, seat, &cur, num_samples)).map_err(err)?;
        resp_t(py, &r)
    }
    #[pyo3(signature = (wire, seat, cur=None))]
    fn get_dd_card_play<'py>(&mut self, py: Python<'py>, wire: Bound<'py, PyAny>, seat: u8, cur: Option<Vec<u8>>) -> PyResult<Bound<'py, PyAny>> {
        let b = board_from_wire(&wire)?;
        let cur = cards_in(cur);
        let r = crate::nogil(py, || self.e.get_dd_card_play(&b, seat, &cur)).map_err(err)?;
        resp_t(py, &r)
    }
    fn analyze_double_dummy<'py>(&mut self, py: Python<'py>, wire: Bound<'py, PyAny>) -> PyResult<Bound<'py, PyDict>> {
        let b = board_from_wire(&wire)?;
        let out = PyDict::new(py);
        if let Some(t) = crate::nogil(py, || self.e.analyze_double_dummy(&b)) {
            for (se, row) in t.iter().enumerate() {
                let d = PyDict::new(py);
                for (st, v) in row.iter().enumerate() {
                    if let Some(n) = v {
                        d.set_item(STRAINS[st], n)?;
                    }
                }
                out.set_item(SEATS[se], d)?;
            }
        }
        Ok(out)
    }
    fn get_dd_tricks(&mut self, py: Python<'_>, wire: Bound<'_, PyAny>, suit: u8, seat: u8) -> PyResult<Option<i32>> {
        let b = board_from_wire(&wire)?;
        Ok(crate::nogil(py, || self.e.get_dd_tricks(&b, suit, seat)))
    }
    fn can_claim_remaining(&self, py: Python<'_>, wire: Bound<'_, PyAny>) -> PyResult<Option<(String, i64, i64, i64)>> {
        let b = board_from_wire(&wire)?;
        Ok(crate::nogil(py, || self.e.can_claim_remaining(&b)).map(|c| (c.claimer_side.to_string(), c.tricks_to_claim, c.declarer_side_tricks, c.defense_side_tricks)))
    }
    #[pyo3(signature = (board_number=None))]
    fn random_deal<'py>(&self, py: Python<'py>, board_number: Option<i64>) -> PyResult<Bound<'py, PyAny>> {
        let b = self.e.random_deal(board_number).map_err(err)?;
        let hands: Vec<Option<Vec<u8>>> = b.hands.iter().map(|h| h.as_ref().map(|h| h.cards.iter().map(|c| c.code52()).collect())).collect();
        Ok((b.board_number, b.dealer, b.vulnerability.map(|v| v.value()), hands).into_pyobject(py)?.into_any())
    }
    fn calculate_score(&self, contract: Option<(u8, u8, bool, bool, u8)>, tricks: i32, vulnerable: bool) -> i64 {
        let c = contract.map(|c| Contract { level: c.0, suit: c.1, doubled: c.2, redoubled: c.3, declarer: c.4 });
        self.e.calculate_score(c.as_ref(), tricks, vulnerable)
    }
}

#[pyfunction]
fn eng_all_hands_visible(wire: Bound<'_, PyAny>) -> PyResult<bool> {
    Ok(en::Engine::all_hands_visible(&board_from_wire(&wire)?))
}

#[pyfunction]
fn eng_np_seed(n: i64) -> PyResult<()> {
    en::np_seed(n).map_err(err)
}

#[pyfunction]
fn eng_system_configs() -> Vec<(&'static str, &'static str)> {
    en::SYSTEM_CONFIGS.to_vec()
}

#[pyfunction]
#[pyo3(signature = (tied, wire, seat, cur, lead_suit, declarer, legal_in_suit=None))]
fn eng_position_override(tied: Vec<u8>, wire: Bound<'_, PyAny>, seat: u8, cur: Vec<u8>, lead_suit: Option<u8>, declarer: Option<u8>, legal_in_suit: Option<Vec<u8>>) -> PyResult<Option<u8>> {
    let b = board_from_wire(&wire)?;
    en::position_override_card(&tied, &b, seat, &cards_in(Some(cur)), lead_suit, declarer, legal_in_suit.as_deref()).map_err(err)
}

#[pyfunction]
fn eng_derive_hcp(wire: Bound<'_, PyAny>, system: Option<&str>, sys_dir: &str) -> PyResult<Vec<(i64, i64)>> {
    let b = board_from_wire(&wire)?;
    let s = system.map(|n| sysm::get_system(Path::new(sys_dir), n));
    Ok(en::derive_hcp_constraints(&b, s.as_ref()).to_vec())
}

#[pyfunction]
fn eng_derive_shape(wire: Bound<'_, PyAny>, system: Option<&str>, sys_dir: &str) -> PyResult<Vec<Vec<(i64, (i64, i64))>>> {
    let b = board_from_wire(&wire)?;
    let s = system.map(|n| sysm::get_system(Path::new(sys_dir), n));
    Ok(en::derive_shape_constraints(&b, s.as_ref()).to_vec())
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let msg = info.payload().downcast_ref::<String>().cloned().or_else(|| info.payload().downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        if !msg.starts_with("KeyError") {
            prev(info);
        }
    }));
    m.add_class::<RsEngine>()?;
    m.add_function(wrap_pyfunction!(eng_all_hands_visible, m)?)?;
    m.add_function(wrap_pyfunction!(eng_np_seed, m)?)?;
    m.add_function(wrap_pyfunction!(eng_system_configs, m)?)?;
    m.add_function(wrap_pyfunction!(eng_position_override, m)?)?;
    m.add_function(wrap_pyfunction!(eng_derive_hcp, m)?)?;
    m.add_function(wrap_pyfunction!(eng_derive_shape, m)?)?;
    Ok(())
}
