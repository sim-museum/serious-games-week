// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::wire::board_from_wire;
use biq_core::bidding_systems as sysm;
use biq_core::models::Card;
use biq_core::play::lead_sim as ls;
use biq_core::play::learned_infer as li;
use biq_core::play::play_infer as pi;
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn err(s: String) -> PyErr {
    PyRuntimeError::new_err(s)
}

type TabOut = Vec<(i64, Vec<f64>, Vec<f64>)>;

fn tables_in(t: TabOut) -> li::Tables {
    t.into_iter().map(|(r, l, h)| (r, (l, h))).collect()
}
fn tables_out(t: &li::Tables) -> TabOut {
    t.iter().map(|(r, (l, h))| (*r, l.clone(), h.clone())).collect()
}

#[pyfunction]
fn ls_setting(name: &str, args_json: &str) -> PyResult<String> {
    let a: Value = serde_json::from_str(args_json).map_err(|x| PyValueError::new_err(x.to_string()))?;
    match name {
        "get" => {
            let s = ls::settings();
            Ok(json!({"enabled": s.enabled, "n_samples": s.n_samples, "budget": s.budget, "lead_stall": s.lead_stall, "sig": s.sig,
                "sig_margin": s.sig_margin, "sig_t": s.sig_t, "learned": s.learned, "learned_alpha": s.learned_alpha,
                "learned_cap": s.learned_cap, "diag": s.diag}).to_string())
        }
        "set_enabled" => {
            ls::set_enabled(a[0].as_bool().unwrap_or(false));
            Ok("null".into())
        }
        "reset_env" => {
            ls::reset_from_env();
            Ok("null".into())
        }
        "set" => {
            let k = a[0].as_str().unwrap_or("").to_string();
            let v = a[1].clone();
            ls::settings_mut(|s| match k.as_str() {
                "enabled" => s.enabled = v.as_bool().unwrap(),
                "n_samples" => s.n_samples = v.as_i64().unwrap(),
                "budget" => s.budget = v.as_f64().unwrap(),
                "lead_stall" => s.lead_stall = v.as_i64().unwrap(),
                "sig" => s.sig = v.as_bool().unwrap(),
                "sig_margin" => s.sig_margin = v.as_f64().unwrap(),
                "sig_t" => s.sig_t = v.as_f64().unwrap(),
                "learned" => s.learned = v.as_str().unwrap().to_string(),
                "learned_alpha" => s.learned_alpha = v.as_f64().unwrap(),
                "learned_cap" => s.learned_cap = v.as_f64().unwrap(),
                "diag" => s.diag = v.as_bool().unwrap(),
                _ => {}
            });
            Ok("null".into())
        }
        _ => Err(PyValueError::new_err(format!("unknown ls setting {name}"))),
    }
}

#[pyfunction]
fn ls_last() -> String {
    let l = ls::last();
    let mut o = serde_json::Map::new();
    if let Some(f) = &l.feats {
        o.insert("feats".into(), json!(f.iter().map(|lay| lay.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>()).collect::<Vec<_>>()));
    }
    if let Some(c) = &l.core {
        o.insert("rule".into(), json!(c.rule));
        o.insert("best".into(), json!(c.best));
        o.insert("gain".into(), json!(c.gain.to_bits().to_string()));
        o.insert("t".into(), json!(c.t.to_bits().to_string()));
        o.insert("n".into(), json!(c.n));
        o.insert("learned".into(), json!(c.learned));
        o.insert("ess".into(), json!(c.ess.to_bits().to_string()));
        o.insert("ess_int".into(), json!(c.ess_is_int));
    }
    if let Some(f) = l.final_ {
        o.insert("final".into(), json!(f));
    }
    Value::Object(o).to_string()
}

#[pyfunction]
fn ls_last_clear() {
    ls::last_clear();
}

#[pyfunction]
fn ls_inject_view(active: bool, view: Option<(TabOut, Vec<i64>)>) {
    *ls::VIEW_OVERRIDE.lock().unwrap() = if active { Some(view.map(|(t, my)| ls::View { tables: tables_in(t), my })) } else { None };
}

#[pyfunction]
fn ls_learned_view(wire: Bound<'_, PyAny>, seat: u8, sys_dir: &str, dd_dir: &str) -> PyResult<Option<(TabOut, Vec<i64>)>> {
    let b = board_from_wire(&wire)?;
    let hand = b.hand(seat).ok_or_else(|| err("KeyError".into()))?.clone();
    let d = ls::Dirs { dd: Path::new(dd_dir), sys: Path::new(sys_dir) };
    Ok(ls::learned_view(&b, seat, &hand, &d).map(|v| (tables_out(&v.tables), v.my)))
}

#[pyfunction]
fn ls_choose(wire: Bound<'_, PyAny>, seat: u8, rule_card: u8, system: Option<&str>, sys_dir: &str, dd_dir: &str) -> PyResult<Option<(u8, String)>> {
    let b = board_from_wire(&wire)?;
    let d = ls::Dirs { dd: Path::new(dd_dir), sys: Path::new(sys_dir) };
    let sys = system.map(|n| sysm::get_system(Path::new(sys_dir), n));
    Ok(ls::choose_opening_lead(&b, seat, Card::from_code52(rule_card), sys.as_ref(), &d).map(|(c, w)| (c.code52(), w)))
}

#[pyfunction]
fn pi_consts() -> String {
    json!({
        "N_FEAT": pi::N_FEAT, "N_OUT": pi::N_OUT, "N_HEADS": pi::N_HEADS, "HONOURS": pi::HONOURS, "HON_CARDS": pi::hon_cards(),
        "GROUP_OFF": pi::group_off(), "GROUPS": pi::groups(), "MASK": pi::MASK, "BASE_FLOOR": pi::BASE_FLOOR,
        "OFFS": [pi::OFF_PLAYED, pi::OFF_POS, pi::OFF_WHEN, pi::OFF_LED, pi::OFF_WON, pi::OFF_SHOW, pi::OFF_SEQ, pi::OFF_DISC,
                 pi::OFF_NTR, pi::OFF_NCUR, pi::OFF_DUMMY, pi::OFF_DUMLEN, pi::OFF_DECL, pi::OFF_CONTRACT],
    })
    .to_string()
}

#[pyfunction]
fn pi_bucket(t: i64) -> i64 {
    pi::bucket(t)
}

#[pyfunction]
fn pi_trick_winner(leader: i64, cards: Vec<i64>, trump: Option<i64>) -> i64 {
    pi::trick_winner(leader, &cards, trump)
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn pi_features(calls: Vec<i64>, dealer: i64, viewer: i64, vul_ns: bool, vul_ew: bool, my_cards: Vec<i64>, declarer: i64, dummy_cards: Vec<i64>,
               tricks: Vec<(i64, Vec<i64>)>, seat_types: Vec<String>, seat_sys: Vec<Option<String>>, contract: (i64, i64, i64)) -> PyResult<Vec<i64>> {
    pi::features(&calls, dealer, viewer, vul_ns, vul_ew, &my_cards, declarer, &dummy_cards, &tricks, &seat_types, &seat_sys, contract).map_err(err)
}

#[pyfunction]
fn pi_targets(decl_cards: Vec<i64>, my_cards: Vec<i64>, dummy_cards: Vec<i64>, played: Vec<i64>) -> PyResult<Vec<i64>> {
    pi::targets(&decl_cards, &my_cards, &dummy_cards, &played).map_err(err)
}

#[pyfunction]
fn pi_reset(dir: Option<String>) {
    pi::reset_for_test(dir.map(PathBuf::from));
}
#[pyfunction]
fn pi_dir() -> String {
    pi::dir().to_string_lossy().to_string()
}
#[pyfunction]
fn pi_available() -> bool {
    pi::available()
}

#[pyfunction]
fn pi_group_log_softmax(logits: Vec<f64>) -> PyResult<Vec<Vec<f64>>> {
    let l: Vec<f32> = logits.iter().map(|&x| x as f32).collect();
    Ok(pi::group_log_softmax(&l).map_err(err)?.into_iter().map(|g| g.into_iter().map(|x| x as f64).collect()).collect())
}

type PredOut = (Vec<f64>, Vec<f64>, Vec<(f64, f64)>);

fn pred_out(p: pi::Pred) -> PredOut {
    (p.len.iter().map(|&x| x as f64).collect(), p.hcp.iter().map(|&x| x as f64).collect(), p.hon.iter().map(|h| (h[0] as f64, h[1] as f64)).collect())
}

#[pyfunction]
fn pi_predict_features(active: Vec<i64>, base: Option<Vec<f64>>) -> PyResult<Option<PredOut>> {
    let b: Option<Vec<f32>> = base.map(|v| v.iter().map(|&x| x as f32).collect());
    Ok(pi::predict_features(&active, b.as_deref()).map_err(err)?.map(pred_out))
}

#[pyfunction]
fn pi_board_view(wire: Bound<'_, PyAny>, seat: u8, current: Vec<u8>, sys_dir: &str) -> PyResult<Option<(Vec<i64>, Vec<i64>, i64, Vec<f64>)>> {
    let b = board_from_wire(&wire)?;
    let cur: Vec<Card> = current.into_iter().map(Card::from_code52).collect();
    Ok(pi::board_view(&b, seat, &cur, Path::new(sys_dir)).map_err(err)?.map(|v| (v.f, v.mine, v.declarer, v.base.iter().map(|&x| x as f64).collect())))
}

#[pyfunction]
#[allow(clippy::type_complexity)]
fn pi_tables(wire: Bound<'_, PyAny>, seat: u8, current: Vec<u8>, sys_dir: &str) -> PyResult<Option<(Vec<f64>, Vec<f64>, Vec<(i64, f64, f64)>, i64)>> {
    let b = board_from_wire(&wire)?;
    let cur: Vec<Card> = current.into_iter().map(Card::from_code52).collect();
    Ok(pi::tables(&b, seat, &cur, Path::new(sys_dir)).map(|t| (t.len.iter().map(|&x| x as f64).collect(), t.hcp.iter().map(|&x| x as f64).collect(), t.hon, t.declarer)))
}

#[pyfunction]
fn pi_uniform_tables(fixed_d: Vec<i64>, free: Vec<i64>, need_d: i64, played_d: Vec<i64>) -> PyResult<(Vec<f64>, Vec<f64>, f64)> {
    let u = pi::uniform_tables(&fixed_d, &free, need_d, &played_d).map_err(err)?;
    Ok((u.len, u.hcp, u.p_decl))
}

#[pyfunction]
#[allow(clippy::type_complexity)]
fn pi_split_state(viewer: i64, declarer: i64, my_cards: Vec<i64>, dummy_cards: Vec<i64>, tricks: Vec<(i64, Vec<i64>)>) -> Option<(Vec<i64>, Vec<i64>, Vec<i64>, i64, Vec<i64>)> {
    pi::split_state(viewer, declarer, &my_cards, &dummy_cards, &tricks)
}

#[pyfunction]
fn pi_base_vector(viewer: i64, declarer: i64, my_cards: Vec<i64>, dummy_cards: Vec<i64>, tricks: Vec<(i64, Vec<i64>)>) -> Vec<f64> {
    pi::base_vector(viewer, declarer, &my_cards, &dummy_cards, &tricks).iter().map(|&x| x as f64).collect()
}

#[pyfunction]
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn pi_ratio_terms(tab: (Vec<f64>, Vec<f64>, Vec<(i64, f64, f64)>, bool), uni: (Vec<f64>, Vec<f64>, f64), free: Vec<i64>, eps: f64, lo: f64, hi: f64,
                  w_len: f64, w_hcp: f64, w_hon: f64) -> PyResult<(Vec<f64>, Vec<f64>, Vec<(i64, f64)>)> {
    let t = pi::Tab { len: tab.0, hcp: tab.1, hon: tab.2.into_iter().map(|(c, p, d)| (c, (p, d))).collect(), f32: tab.3 };
    let u = pi::Uni { len: uni.0, hcp: uni.1, p_decl: uni.2 };
    pi::ratio_terms(&t, &u, &free, eps, lo, hi, w_len, w_hcp, w_hon).map_err(err)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(ls_setting, m)?)?;
    m.add_function(wrap_pyfunction!(ls_last, m)?)?;
    m.add_function(wrap_pyfunction!(ls_last_clear, m)?)?;
    m.add_function(wrap_pyfunction!(ls_inject_view, m)?)?;
    m.add_function(wrap_pyfunction!(ls_learned_view, m)?)?;
    m.add_function(wrap_pyfunction!(ls_choose, m)?)?;
    m.add_function(wrap_pyfunction!(pi_consts, m)?)?;
    m.add_function(wrap_pyfunction!(pi_bucket, m)?)?;
    m.add_function(wrap_pyfunction!(pi_trick_winner, m)?)?;
    m.add_function(wrap_pyfunction!(pi_features, m)?)?;
    m.add_function(wrap_pyfunction!(pi_targets, m)?)?;
    m.add_function(wrap_pyfunction!(pi_reset, m)?)?;
    m.add_function(wrap_pyfunction!(pi_dir, m)?)?;
    m.add_function(wrap_pyfunction!(pi_available, m)?)?;
    m.add_function(wrap_pyfunction!(pi_group_log_softmax, m)?)?;
    m.add_function(wrap_pyfunction!(pi_predict_features, m)?)?;
    m.add_function(wrap_pyfunction!(pi_board_view, m)?)?;
    m.add_function(wrap_pyfunction!(pi_tables, m)?)?;
    m.add_function(wrap_pyfunction!(pi_uniform_tables, m)?)?;
    m.add_function(wrap_pyfunction!(pi_split_state, m)?)?;
    m.add_function(wrap_pyfunction!(pi_base_vector, m)?)?;
    m.add_function(wrap_pyfunction!(pi_ratio_terms, m)?)?;
    Ok(())
}
