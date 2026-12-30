// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::wire::board_from_wire;
use biq_core::models::{Bid, Card};
use biq_core::play::decl_infer::PubInfo;
use biq_core::play::disc_read::{self as dr, DiscRec};
use biq_core::play::learned_infer::{self as li, CallArg, PredIn};
use biq_core::play::signal_read::SigRec;
use biq_core::play::signal_trust as st;
use iq_common::pyrandom::PyRandom;
use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PySet, PyString};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

fn err(s: String) -> PyErr {
    PyRuntimeError::new_err(s)
}

fn call_arg(o: &Bound<'_, PyAny>) -> PyResult<CallArg> {
    if o.is_instance_of::<PyString>() {
        return Ok(CallArg::Str(o.extract()?));
    }
    if let Ok(i) = o.extract::<i64>() {
        return Ok(CallArg::Code(i));
    }
    let (level, suit, p, d, r): (i64, Option<u8>, bool, bool, bool) = o.extract()?;
    Ok(CallArg::Bid(Bid { level, suit, is_pass: p, is_double: d, is_redouble: r, ..Default::default() }))
}

#[pyfunction]
fn li_call_code(o: Bound<'_, PyAny>) -> PyResult<i64> {
    li::call_code(&call_arg(&o)?).map_err(err)
}
#[pyfunction]
fn li_sys_index(name: Option<String>) -> usize {
    li::sys_index(name.as_deref())
}
#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn li_active_features(calls: Vec<i64>, dealer: i64, viewer: i64, vul_ns: bool, vul_ew: bool, cards: Vec<i64>, seat_types: Vec<String>,
                      seat_sys: Vec<Option<String>>, done: Option<bool>) -> PyResult<Vec<i64>> {
    li::active_features(&calls, dealer, viewer, vul_ns, vul_ew, &cards, &seat_types, &seat_sys, done).map_err(err)
}
#[pyfunction]
fn li_targets(hands: Vec<Vec<i64>>, viewer: i64) -> PyResult<Vec<i64>> {
    li::targets(&hands, viewer).map_err(err)
}
#[pyfunction]
fn li_reset(dir: Option<String>) {
    li::reset_for_test(dir.map(PathBuf::from));
}
#[pyfunction]
fn li_dir() -> String {
    li::dir().to_string_lossy().to_string()
}
#[pyfunction]
fn li_available() -> bool {
    li::available()
}
#[pyfunction]
fn li_np_sum(a: Vec<f64>) -> f64 {
    li::np_sum_f64(&a)
}

type TabOut = Vec<(i64, Vec<f64>, Vec<f64>)>;

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn li_predict(calls: Vec<Bound<'_, PyAny>>, dealer: i64, viewer: i64, vul_ns: bool, vul_ew: bool, cards: Vec<i64>, types: Option<Vec<String>>,
              systems: Option<Vec<Option<String>>>, done: Option<bool>) -> PyResult<Option<TabOut>> {
    let ca: Vec<CallArg> = calls.iter().map(call_arg).collect::<PyResult<_>>()?;
    let r = li::predict(&ca, dealer, viewer, vul_ns, vul_ew, &cards, types.as_deref(), systems.as_deref(), done).map_err(err)?;
    Ok(r.map(|v| v.into_iter().map(|(r, p)| (r, p.len.iter().map(|&x| x as f64).collect(), p.hcp.iter().map(|&x| x as f64).collect())).collect()))
}
#[pyfunction]
fn li_prior_tables(my_cards: Vec<i64>) -> (Vec<f64>, Vec<f64>) {
    li::prior_tables(&my_cards)
}
#[pyfunction]
fn li_logratio_tables(pred: Vec<(i64, Vec<f64>, Vec<f64>, bool)>, prior: (Vec<f64>, Vec<f64>), eps: f64, lo: f64, hi: f64) -> TabOut {
    let p: Vec<(i64, PredIn)> = pred.into_iter().map(|(r, l, h, f)| (r, PredIn { len: l, hcp: h, f32: f })).collect();
    li::logratio_tables(&p, &prior, eps, lo, hi).into_iter().map(|(r, (l, h))| (r, l, h)).collect()
}
fn tables_in(t: TabOut) -> li::Tables {
    t.into_iter().map(|(r, l, h)| (r, (l, h))).collect()
}
#[pyfunction]
fn li_layout_logratio(tables: TabOut, layout: Vec<(i64, Vec<i64>)>, viewer: i64, alpha: f64) -> PyResult<f64> {
    li::layout_logratio(&tables_in(tables), &layout, viewer, alpha).map_err(err)
}
#[pyfunction]
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn li_sample_layouts(tables: TabOut, my_cards: Vec<i64>, viewer: i64, n: i64, seed: u128, burn: i64, thin: i64, alpha: f64) -> PyResult<(Vec<Vec<(i64, Vec<i64>)>>, f64)> {
    let mut rng = PyRandom::new(seed);
    let out = li::sample_layouts(&tables_in(tables), &my_cards, viewer, n, &mut rng, burn, thin, alpha).map_err(err)?;
    Ok((out, rng.random()))
}
#[pyfunction]
fn li_runtime_seat_types() -> Vec<String> {
    li::runtime_seat_types()
}
#[pyfunction]
fn li_set_seat_types(types: Option<Vec<String>>) {
    li::set_seat_types(types.as_deref());
}
#[pyfunction]
fn li_set_seat_provider(f: Option<Py<PyAny>>) {
    li::set_seat_provider(f.map(|f| {
        let p: li::Provider = Arc::new(move || {
            Python::attach(|py| -> Result<Option<Vec<String>>, String> {
                let t = f.call0(py).map_err(|e| e.to_string())?;
                let t = t.bind(py);
                if !t.is_truthy().map_err(|e| e.to_string())? {
                    return Ok(None);
                }
                let n = t.len().map_err(|e| e.to_string())?;
                let mut v = Vec::new();
                for x in t.try_iter().map_err(|e| e.to_string())? {
                    v.push(x.map_err(|e| e.to_string())?.str().map_err(|e| e.to_string())?.to_string());
                }
                if v.len() != n {
                    return Err("len mismatch".into());
                }
                Ok(Some(v))
            })
        });
        p
    }));
}
#[pyfunction]
fn li_seat_types() -> Vec<String> {
    li::seat_types()
}
#[pyfunction]
fn li_types_from_players(py: Python<'_>, players: Bound<'_, PyDict>, rival_names: Option<Vec<String>>) -> PyResult<Vec<String>> {
    let mut seats: Vec<Option<(String, String)>> = Vec::new();
    for s in 0..4i64 {
        let mut found: Option<Bound<'_, PyAny>> = None;
        for (k, v) in players.iter() {
            if k.extract::<i64>().or_else(|_| k.call_method0("__int__").and_then(|x| x.extract::<i64>()))? == s {
                found = Some(v);
                break;
            }
        }
        match found {
            None => seats.push(None),
            Some(pl) => {
                let pt = pl.getattr("player_type").ok();
                let kind = match pt {
                    Some(pt) => match pt.getattr("value") {
                        Ok(v) => v.str()?.to_string(),
                        Err(_) => "computer".to_string(),
                    },
                    None => "computer".to_string(),
                };
                let name = match pl.getattr("name") {
                    Ok(n) => {
                        if n.is_truthy()? {
                            n.str()?.to_string()
                        } else {
                            String::new()
                        }
                    }
                    Err(_) => String::new(),
                };
                seats.push(Some((kind, name)));
            }
        }
    }
    let mut names = || -> Result<Vec<String>, String> {
        match &rival_names {
            Some(n) => Ok(n.clone()),
            None => {
                let m = py.import("backend.refprog").map_err(|e| e.to_string())?;
                m.call_method0("rival_names").and_then(|x| x.extract::<Vec<String>>()).map_err(|e| e.to_string())
            }
        }
    };
    li::types_from_players(&seats, &mut names).map_err(err)
}

fn rec_to_py<'py>(py: Python<'py>, r: &DiscRec) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("t", r.t)?;
    d.set_item("card", r.card)?;
    d.set_item("led", r.led)?;
    d.set_item("trump", r.trump)?;
    d.set_item("before", r.before.clone())?;
    d.set_item("after", r.after.clone())?;
    let p = PyDict::new(py);
    p.set_item("pl_suits", PySet::new(py, r.pubi.pl_suits.clone())?)?;
    p.set_item("dummy_len", r.pubi.dummy_len.clone())?;
    p.set_item("opp_suits", PySet::new(py, r.pubi.opp_suits.clone())?)?;
    d.set_item("pub", p)?;
    Ok(d)
}

fn pub_from_py(d: &Bound<'_, PyAny>) -> PyResult<PubInfo> {
    let d = d.cast::<PyDict>()?;
    let get = |k: &str| -> PyResult<Bound<'_, PyAny>> { d.get_item(k)?.ok_or_else(|| err(format!("KeyError: {}", k))) };
    Ok(PubInfo {
        pl_suits: get("pl_suits")?.extract::<BTreeSet<i64>>()?.into_iter().collect(),
        dummy_len: get("dummy_len")?.extract()?,
        opp_suits: get("opp_suits")?.extract::<BTreeSet<i64>>()?.into_iter().collect(),
    })
}

fn rec_from_py(d: &Bound<'_, PyAny>) -> PyResult<DiscRec> {
    let d = d.cast::<PyDict>()?;
    let get = |k: &str| -> PyResult<Bound<'_, PyAny>> { d.get_item(k)?.ok_or_else(|| err(format!("KeyError: {}", k))) };
    Ok(DiscRec {
        t: get("t")?.extract()?,
        card: get("card")?.extract()?,
        led: get("led")?.extract()?,
        trump: get("trump")?.extract()?,
        before: get("before")?.extract()?,
        after: get("after")?.extract()?,
        pubi: pub_from_py(&get("pub")?)?,
    })
}

fn recs_from_py(l: &Bound<'_, PyAny>) -> PyResult<Vec<DiscRec>> {
    l.try_iter()?.map(|x| rec_from_py(&x?)).collect()
}

#[pyfunction]
fn dr_cfg() -> (String, f64) {
    let c = dr::cfg();
    (c.mode, c.alpha)
}
#[pyfunction]
fn dr_set_cfg(mode: Option<String>, alpha: Option<f64>) {
    dr::set_cfg(mode.as_deref(), alpha);
}
#[pyfunction]
fn dr_consts() -> (f64, f64, f64, f64) {
    let c = dr::consts();
    (c.w_hi, c.w_lo, c.suit_bh, c.suit_bl)
}
#[pyfunction]
fn dr_set_consts(w_hi: f64, w_lo: f64, suit_bh: f64, suit_bl: f64) {
    dr::set_consts(dr::Consts { w_hi, w_lo, suit_bh, suit_bl });
}
#[pyfunction]
fn dr_reset_model(file: Option<String>) {
    dr::reset_model_for_test(file.map(PathBuf::from));
}
#[pyfunction]
fn dr_model() -> Option<Vec<(String, Vec<f64>)>> {
    dr::model().map(|m| (*m).clone())
}
#[pyfunction]
fn dr_reader_for(ptype: String, cfg_mode: Option<String>) -> Option<&'static str> {
    dr::reader_for(&ptype, cfg_mode.as_deref())
}
#[pyfunction]
fn dr_partner_type(partner: u8) -> String {
    dr::partner_type(partner)
}
#[pyfunction]
fn dr_records<'py>(py: Python<'py>, board: Bound<'py, PyAny>, seat: u8, declarer: u8, trump: Option<u8>, trick: Vec<u8>) -> PyResult<Vec<Bound<'py, PyDict>>> {
    let b = board_from_wire(&board)?;
    let tr: Vec<Card> = trick.into_iter().map(Card::from_code52).collect();
    dr::records(&b, seat, declarer, trump, &tr).iter().map(|r| rec_to_py(py, r)).collect()
}
#[pyfunction]
fn dr_emitter_rank(hand: Vec<i64>, card: i64, trump: Option<i64>) -> PyResult<(bool, bool, Option<&'static str>)> {
    dr::emitter_rank(&hand, card, trump).map_err(err)
}
#[pyfunction]
fn dr_suit_logp(hand: Vec<i64>, card: i64, led: i64, trump: Option<i64>) -> f64 {
    dr::suit_logp(&hand, card, led, trump)
}
#[pyfunction]
fn dr_biq_logw(rec: Bound<'_, PyAny>, hand: Vec<i64>) -> PyResult<f64> {
    dr::biq_logw(&rec_from_py(&rec)?, &hand).map_err(err)
}
#[pyfunction]
fn dr_model_rows(hand: Vec<i64>, trick: Vec<i64>, trump: Option<i64>, pubd: Bound<'_, PyAny>) -> PyResult<Vec<(i64, Vec<f64>)>> {
    dr::model_rows(&hand, &trick, trump, &pub_from_py(&pubd)?).map_err(err)
}
#[pyfunction]
fn dr_model_logp(w: Option<Vec<f64>>, hand: Vec<i64>, card: i64, trick: Vec<i64>, trump: Option<i64>, pubd: Bound<'_, PyAny>) -> PyResult<f64> {
    dr::model_logp(w.as_deref(), &hand, card, &trick, trump, &pub_from_py(&pubd)?).map_err(err)
}
#[pyfunction]
fn dr_layout_logw(recs: Bound<'_, PyAny>, partner_remaining: Vec<i64>, reader: String, ptype: String, alpha: f64) -> PyResult<f64> {
    dr::layout_logw(&recs_from_py(&recs)?, &partner_remaining, &reader, &ptype, alpha).map_err(err)
}
#[pyfunction]
fn dr_weights(recs: Bound<'_, PyAny>, partner_hands: Vec<Vec<i64>>, reader: Option<String>, ptype: String, alpha: f64) -> PyResult<Option<Vec<f64>>> {
    dr::weights(&recs_from_py(&recs)?, &partner_hands, reader.as_deref(), &ptype, alpha).map_err(err)
}
#[pyfunction]
fn dr_trust_weights(ptype: String) -> Option<Vec<f64>> {
    dr::trust_weights(&ptype)
}
#[pyfunction]
fn dr_model_lp_entropy(w: Option<Vec<f64>>, hand: Vec<i64>, card: i64, trick: Vec<i64>, trump: Option<i64>, pubd: Bound<'_, PyAny>) -> PyResult<Option<(f64, f64)>> {
    dr::model_lp_entropy(w.as_deref(), &hand, card, &trick, trump, &pub_from_py(&pubd)?).map_err(err)
}
#[pyfunction]
fn dr_surprise(recs: Bound<'_, PyAny>, partner_remaining: Vec<i64>, w: Option<Vec<f64>>, k: f64) -> PyResult<(f64, i64)> {
    dr::surprise(&recs_from_py(&recs)?, &partner_remaining, w.as_deref(), k).map_err(err)
}
#[pyfunction]
fn dr_consistent_misses(recs: Bound<'_, PyAny>, partner_remaining: Vec<i64>) -> PyResult<i64> {
    dr::consistent_misses(&recs_from_py(&recs)?, &partner_remaining).map_err(err)
}

fn sig_rec_from_py(d: &Bound<'_, PyAny>) -> PyResult<SigRec> {
    let d = d.cast::<PyDict>()?;
    let get = |k: &str| -> PyResult<Bound<'_, PyAny>> { d.get_item(k)?.ok_or_else(|| err(format!("record: missing {}", k))) };
    let played_d = get("played")?;
    let played_d = played_d.cast::<PyDict>()?;
    let mut played = Vec::new();
    for (k, v) in played_d.iter() {
        played.push((k.extract::<i64>()?, v.extract::<i32>()?));
    }
    Ok(SigRec {
        trick: get("trick")?.extract()?,
        suit: get("suit")?.extract()?,
        attitude: get("attitude")?.extract()?,
        card52: get("card52")?.extract()?,
        played,
        before: get("before")?.extract()?,
        trump: get("trump")?.extract()?,
        lead: get("lead")?.extract()?,
        seen: get("seen")?.extract::<BTreeSet<i32>>()?,
        dummy_known: get("dummy_known")?.extract()?,
    })
}

fn sig_recs_from_py(l: &Bound<'_, PyAny>) -> PyResult<Vec<SigRec>> {
    let l = l.cast::<PyList>()?;
    l.iter().map(|x| sig_rec_from_py(&x)).collect()
}

#[pyfunction]
fn st_reset(cb: Option<Py<PyAny>>) {
    st::reset(cb.map(|f| {
        let c: st::Callback = Arc::new(move |m: &str| {
            Python::attach(|py| {
                let _ = f.call1(py, (m,));
            })
        });
        c
    }));
}
#[pyfunction]
fn st_review_hand(records: Bound<'_, PyAny>, remaining: BTreeSet<i32>) -> PyResult<(String, Vec<String>)> {
    st::review_hand(&sig_recs_from_py(&records)?, &remaining).map_err(err)
}
#[pyfunction]
fn st_reading_active() -> bool {
    st::reading_active()
}
#[pyfunction]
fn st_status_flag() -> Option<String> {
    st::status_flag()
}
#[pyfunction]
fn st_trust_state() -> (f64, bool, i64, i64) {
    st::trust_state()
}
#[pyfunction]
fn st_last_mis<'py>(py: Python<'py>) -> PyResult<Vec<Bound<'py, PyDict>>> {
    let mut out = Vec::new();
    for (trick, suit, played, expected) in st::last_mis_signals() {
        let d = PyDict::new(py);
        d.set_item("trick", trick)?;
        d.set_item("suit", suit)?;
        d.set_item("played52", played)?;
        d.set_item("expected52", expected)?;
        out.push(d);
    }
    Ok(out)
}
#[pyfunction]
fn st_review_discards(recs: Bound<'_, PyAny>, remaining: Vec<i64>) -> PyResult<i64> {
    st::review_discards(&recs_from_py(&recs)?, &remaining).map_err(err)
}
#[pyfunction]
fn st_trust_method(ptype: Option<String>) -> &'static str {
    st::trust_method(ptype.as_deref())
}
#[pyfunction]
fn st_discard_reading_active(partner: Option<i64>, ptype: Option<String>) -> bool {
    st::discard_reading_active(partner, ptype.as_deref())
}
#[pyfunction]
fn st_review_partner_discards<'py>(py: Python<'py>, recs: Bound<'py, PyAny>, remaining: Vec<i64>, partner: i64, ptype: String) -> PyResult<Bound<'py, PyAny>> {
    match st::review_partner_discards(&recs_from_py(&recs)?, &remaining, partner, &ptype).map_err(err)? {
        st::Step::Int(i) => Ok(i.into_pyobject(py)?.into_any()),
        st::Step::Float(f) => Ok(f.into_pyobject(py)?.into_any()),
    }
}
#[pyfunction]
fn st_review_board(board: Bound<'_, PyAny>, seat: u8, declarer: u8, trump: Option<u8>, measure: bool) -> PyResult<Option<String>> {
    let b = board_from_wire(&board)?;
    st::review_board(&b, seat, declarer, trump, measure).map_err(err)
}
#[pyfunction]
fn st_disc_state() -> (f64, bool, i64, i64) {
    let d = st::disc_state();
    (d.pressure, d.disabled, d.total, d.hands)
}
#[pyfunction]
#[allow(clippy::type_complexity)]
fn st_disc_by_state() -> Vec<((i64, String), (f64, bool, i64, i64, f64, i64))> {
    st::disc_by_state().into_iter().map(|(k, d)| (k, (d.pressure, d.disabled, d.total, d.hands, d.c, d.n))).collect()
}
#[pyfunction]
fn st_disc_trust() -> (String, f64, f64) {
    let d = st::disc_trust();
    (d.mode, d.k, d.h)
}
#[pyfunction]
fn st_set_disc_trust(mode: Option<String>, k: Option<f64>, h: Option<f64>) {
    st::set_disc_trust(mode.as_deref(), k, h);
}

#[pyfunction]
fn li_load_error(path: String) -> Option<String> {
    li::Mlp::load(std::path::Path::new(&path)).err()
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    macro_rules! add {
        ($($f:ident),* $(,)?) => { $( m.add_function(wrap_pyfunction!($f, m)?)?; )* };
    }
    add!(
        li_call_code, li_sys_index, li_active_features, li_targets, li_reset, li_dir, li_available, li_np_sum, li_predict,
        li_prior_tables, li_logratio_tables, li_layout_logratio, li_sample_layouts, li_runtime_seat_types, li_set_seat_types,
        li_set_seat_provider, li_seat_types, li_types_from_players, li_load_error,
        dr_cfg, dr_set_cfg, dr_consts, dr_set_consts, dr_reset_model, dr_model, dr_reader_for, dr_partner_type, dr_records,
        dr_emitter_rank, dr_suit_logp, dr_biq_logw, dr_model_rows, dr_model_logp, dr_layout_logw, dr_weights, dr_trust_weights,
        dr_model_lp_entropy, dr_surprise, dr_consistent_misses,
        st_reset, st_review_hand, st_reading_active, st_status_flag, st_trust_state, st_last_mis, st_review_discards,
        st_trust_method, st_discard_reading_active, st_review_partner_discards, st_review_board, st_disc_state,
        st_disc_by_state, st_disc_trust, st_set_disc_trust,
    );
    Ok(())
}
