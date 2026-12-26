// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::wire::board_from_wire;
use biq_core::models::*;
use biq_core::play::declarer_search::{Assign, ALL};
use biq_core::play::{def_follow, nopeek as nk};
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use serde_json::Value;
use std::collections::BTreeMap;

fn err(s: String) -> PyErr {
    PyRuntimeError::new_err(s)
}
fn cards(v: Vec<u8>) -> Vec<Card> {
    v.into_iter().map(Card::from_code52).collect()
}
fn codes(v: &[Card]) -> Vec<u32> {
    v.iter().map(|c| c.code52() as u32).collect()
}
fn assigns(samples: Vec<Vec<Vec<u8>>>, hidden: &[u8]) -> Vec<Assign> {
    samples
        .into_iter()
        .map(|s| {
            let mut a: Assign = Default::default();
            for (i, &d) in hidden.iter().enumerate() {
                a[d as usize] = s[i].clone();
            }
            a
        })
        .collect()
}
fn exp(on: bool) -> nk::Explain {
    if on { nk::Explain::dict() } else { nk::Explain::off() }
}
type Ex = (Option<String>, Option<String>);
fn exo(e: nk::Explain) -> Ex {
    (e.tag, e.reason)
}
fn jf(s: &str) -> PyResult<f64> {
    s.trim().parse::<f64>().map_err(|_| PyValueError::new_err(format!("float {}", s)))
}
fn cfg_in(c: Vec<(String, Option<f64>)>) -> BTreeMap<String, Option<f64>> {
    c.into_iter().collect()
}

fn jmap(v: &Value) -> BTreeMap<String, Option<f64>> {
    v.as_object().map(|o| o.iter().map(|(k, x)| (k.clone(), x.as_str().map(|s| s.parse::<f64>().unwrap()))).collect()).unwrap_or_default()
}

#[pyfunction]
fn nk_set(name: &str, value: &str) -> PyResult<()> {
    let bad = || PyValueError::new_err(format!("nk_set {}={}", name, value));
    let b = |v: &str| v == "1" || v == "True";
    let i = |v: &str| v.parse::<i64>().map_err(|_| bad());
    let f = |v: &str| v.parse::<f64>().map_err(|_| bad());
    nk::settings_mut(|s| -> PyResult<()> {
        match name {
            "_AMU_WORLDS" => s.amu_worlds = i(value)?,
            "_AMU_DEPTH" => s.amu_depth = i(value)?,
            "_AMU_BUDGET" => s.amu_budget = f(value)?,
            "_AMU_SOLVES" => s.amu_solves = i(value)?,
            "_AMU_DEFENSE" => s.amu_defense = b(value),
            "_DEF_PIMC" => s.def_pimc = i(value)?,
            "_DEF_PIMC_WEIGHT" => s.def_pimc_weight = b(value),
            "_DEF_ALGO" => s.def_algo = value.to_string(),
            "_DEF_LINE_K" => s.def_line_k = i(value)?,
            "_DEF_LINE_SOLVES" => s.def_line_solves = i(value)?,
            "_DEF_LINE_FROM" => s.def_line_from = i(value)?,
            "_DEF_SIG_SOFT" => s.def_sig_soft = f(value)?,
            "_DEF_ONLEAD_BEST" => s.def_onlead_best = b(value),
            "_DEF_SIG_FILL" => s.def_sig_fill = f(value)?,
            "_DEF_ROLLOUT" => s.def_rollout = b(value),
            "_DEF_ROLLOUT_LEAF" => s.def_rollout_leaf = b(value),
            "_READ_SIGNALS" => s.read_signals = b(value),
            "_SIGNAL_MARGIN" => s.signal_margin = f(value)?,
            "_SIGNAL_SAFE" => s.signal_safe = b(value),
            "_SECOND_LOW" => s.second_low = f(value)?,
            "_PLAY_WEIGHT" => s.play_weight = b(value),
            "_PLAY_SIG_MISS" => s.play_sig_miss = f(value)?,
            "_PLAY_SIG_CLEAR" => s.play_sig_clear = b(value),
            "_PLAY_LEAD" => s.play_lead = b(value),
            "_PLAY_HDISC" => s.play_hdisc = b(value),
            "_PLAY_THIRD_LOW" => s.play_third_low = b(value),
            "_PLAY_FOURTH_WIN" => s.play_fourth_win = b(value),
            "_DECL_INFER" => s.decl_infer = value.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect(),
            "_DECL_PIMC" => s.decl_pimc = i(value)?,
            "_DECL_GOAL" => s.decl_goal = value.to_string(),
            "_FORK_RESEED" => s.fork_reseed = b(value),
            "_FORK_SEED_SALT" => s.fork_seed_salt = value.to_string(),
            "SIG_M" => s.sig_m = jmap(&serde_json::from_str(value).map_err(|_| bad())?),
            "SIG_M_SHADOW" => {
                let v: Value = serde_json::from_str(value).map_err(|_| bad())?;
                s.sig_m_shadow = v.as_array().unwrap().iter().map(|p| (p[0].as_str().unwrap().to_string(), jmap(&p[1]))).collect();
            }
            "DISC_SHADOW" => {
                let v: Value = serde_json::from_str(value).map_err(|_| bad())?;
                s.disc_shadow = v
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|p| {
                        let disc = if p[1].is_null() { None } else { Some((p[1][0].as_str().map(|x| x.to_string()), p[1][1].as_str().map(|x| x.parse::<f64>().unwrap()))) };
                        let sigm = if p[2].is_null() { None } else { Some(jmap(&p[2])) };
                        (p[0].as_str().unwrap().to_string(), nk::DiscShadowCfg { disc, sigm })
                    })
                    .collect();
            }
            "DEF_FOLLOW_SHADOW" => s.def_follow_shadow = value.split(',').filter(|x| !x.is_empty()).map(|x| x.to_string()).collect(),
            _ => return Err(bad()),
        }
        Ok(())
    })
}

#[pyfunction]
fn nk_reset_env() {
    nk::settings_mut(|s| *s = nk::settings_from_env());
}

#[pyfunction]
fn nk_def_last() -> (bool, Vec<(u8, f64)>, usize, f64, Option<Vec<(String, u8)>>, Option<Vec<(String, u8)>>, Option<(String, u8)>, Option<Vec<(String, u8)>>) {
    let d = nk::def_last();
    (d.set, d.avg, d.n, d.margin, d.mshadow, d.shadow, d.rule, d.dshadow)
}
#[pyfunction]
fn nk_def_last_clear() {
    *nk::DEF_LAST.lock().unwrap() = nk::DefLast::default();
}
#[pyfunction]
fn nk_line_stats() -> (i64, i64, i64, i64, i64) {
    let s = nk::def_line_stats();
    (s.calls, s.changed, s.solves, s.mismatch, s.capped)
}
#[pyfunction]
fn nk_line_stats_reset() {
    nk::def_line_stats_reset();
}
#[pyfunction]
fn nk_amu_effort() -> Vec<(Vec<i64>, bool)> {
    nk::AMU_EFFORT.lock().unwrap().iter().map(|(e, _, h)| (e.clone(), *h)).collect()
}
#[pyfunction]
fn nk_amu_effort_clear() {
    nk::AMU_EFFORT.lock().unwrap().clear();
}
#[pyfunction]
fn nk_sig_m() -> Vec<(String, Option<f64>)> {
    nk::settings().sig_m.into_iter().collect()
}
#[pyfunction]
fn nk_fork_reseed(wire: Bound<'_, PyAny>, seat: u8, trick: Option<Vec<u8>>) -> PyResult<bool> {
    let b = board_from_wire(&wire)?;
    let t = trick.map(cards);
    nk::fork_reseed(&b, seat, t.as_deref()).map_err(err)
}
#[pyfunction]
fn nk_decision_seed(wire: Bound<'_, PyAny>, seat: u8, trick: Option<Vec<u8>>, salt: &str) -> PyResult<u64> {
    let b = board_from_wire(&wire)?;
    let t = trick.map(cards);
    nk::decision_seed(&b, seat, t.as_deref(), salt).map_err(err)
}

#[pyfunction]
fn nk_redact(wire: Bound<'_, PyAny>, seat: u8, trick: Vec<u8>) -> PyResult<(Vec<Option<Vec<u32>>>, usize, Option<u8>, i64)> {
    let b = board_from_wire(&wire)?;
    let r = nk::redact(&b, seat, &cards(trick));
    Ok((r.hands.iter().map(|h| h.as_ref().map(|h| codes(&h.cards))).collect(), r.tricks.len(), r.vulnerability.map(|v| v as u8), r.auction.len() as i64))
}
#[pyfunction]
fn nk_dummy_exposed(wire: Bound<'_, PyAny>, trick: Vec<u8>) -> PyResult<bool> {
    let b = board_from_wire(&wire)?;
    Ok(nk::_dummy_exposed(&b, &cards(trick)))
}
#[pyfunction]
fn nk_dummy_seat(wire: Bound<'_, PyAny>) -> PyResult<Option<u8>> {
    let b = board_from_wire(&wire)?;
    Ok(nk::_dummy_seat(&b))
}
#[pyfunction]
fn nk_legal(hand: Vec<u8>, lead_suit: Option<u8>) -> Vec<u32> {
    codes(&nk::_legal(&Hand { cards: cards(hand) }, lead_suit))
}
#[pyfunction]
fn nk_hi_lo(cs: Vec<u8>) -> Vec<u32> {
    codes(&nk::_hi_lo(&cards(cs)))
}
#[pyfunction]
fn nk_by_suit(cs: Vec<u8>) -> Vec<(u8, Vec<u32>)> {
    nk::_by_suit(&cards(cs)).into_iter().map(|(s, v)| (s, codes(&v))).collect()
}
#[pyfunction]
fn nk_winning_index(trick: Vec<u8>, trump: Option<u8>) -> usize {
    nk::_winning_index(&cards(trick), trump)
}
#[pyfunction]
fn nk_beats(card: u8, win: u8, lead: u8, trump: Option<u8>) -> bool {
    nk::_beats(&Card::from_code52(card), &Card::from_code52(win), lead, trump)
}
#[pyfunction]
fn nk_played_values(wire: Bound<'_, PyAny>, suit: u8) -> PyResult<Vec<i64>> {
    let b = board_from_wire(&wire)?;
    Ok(nk::_played_values(&b, suit).into_iter().collect())
}
#[pyfunction]
fn nk_outstanding_trumps(wire: Bound<'_, PyAny>, trump: Option<u8>, declarer: u8) -> PyResult<i64> {
    let b = board_from_wire(&wire)?;
    Ok(nk::_outstanding_trumps(&b, trump, declarer))
}
#[pyfunction]
fn nk_lead_candidates(legal: Vec<u8>) -> Vec<u32> {
    codes(&nk::_lead_candidates(&cards(legal)))
}
#[pyfunction]
fn nk_line_tiebreak(cs: Vec<u8>) -> u8 {
    nk::_line_tiebreak(&cs)
}

#[pyfunction]
fn nk_opening_lead(wire: Bound<'_, PyAny>, seat: u8, explain: bool) -> PyResult<(u8, Ex)> {
    let b = board_from_wire(&wire)?;
    let mut e = exp(explain);
    let c = nk::_opening_lead(&b, seat, &mut e).map_err(err)?;
    Ok((c.code52(), exo(e)))
}
#[pyfunction]
fn nk_safe_defender_lead(wire: Bound<'_, PyAny>, seat: u8, legal: Vec<u8>, trump: Option<u8>, explain: bool) -> PyResult<(u8, Ex)> {
    let b = board_from_wire(&wire)?;
    let mut e = exp(explain);
    let c = nk::_safe_defender_lead(&b, seat, &cards(legal), trump, &mut e).map_err(err)?;
    Ok((c.code52(), exo(e)))
}
#[pyfunction]
fn nk_develop_finesse(wire: Bound<'_, PyAny>, seat: u8, legal: Vec<u8>, trump: Option<u8>, declarer: u8, explain: bool) -> PyResult<(Option<u8>, Ex)> {
    let b = board_from_wire(&wire)?;
    let mut e = exp(explain);
    let c = nk::_develop_finesse(&b, seat, &cards(legal), trump, declarer, &mut e).map_err(err)?;
    Ok((c.map(|c| c.code52()), exo(e)))
}
#[pyfunction]
fn nk_establish_suit(wire: Bound<'_, PyAny>, seat: u8, legal: Vec<u8>, trump: Option<u8>, declarer: u8, explain: bool) -> PyResult<(Option<u8>, Ex)> {
    let b = board_from_wire(&wire)?;
    let mut e = exp(explain);
    let c = nk::_establish_suit(&b, seat, &cards(legal), trump, declarer, &mut e).map_err(err)?;
    Ok((c.map(|c| c.code52()), exo(e)))
}
#[pyfunction]
fn nk_lead(wire: Bound<'_, PyAny>, seat: u8, legal: Vec<u8>, trump: Option<u8>, declarer: u8, explain: bool) -> PyResult<(u8, Ex)> {
    let b = board_from_wire(&wire)?;
    let mut e = exp(explain);
    let c = nk::_lead(&b, seat, &cards(legal), trump, declarer, &mut e).map_err(err)?;
    Ok((c.code52(), exo(e)))
}
#[pyfunction]
fn nk_should_holdup(wire: Bound<'_, PyAny>, seat: u8, trick: Vec<u8>, declarer: u8, legal: Vec<u8>) -> PyResult<bool> {
    let b = board_from_wire(&wire)?;
    nk::_should_holdup(&b, seat, &cards(trick), declarer, &cards(legal)).map_err(err)
}
#[pyfunction]
fn nk_follow(wire: Bound<'_, PyAny>, seat: u8, legal: Vec<u8>, trick: Vec<u8>, trump: Option<u8>, declarer: u8, explain: bool) -> PyResult<(u8, Ex)> {
    let b = board_from_wire(&wire)?;
    let mut e = exp(explain);
    let c = nk::_follow(&b, seat, &cards(legal), &cards(trick), trump, declarer, &mut e).map_err(err)?;
    Ok((c.code52(), exo(e)))
}
#[pyfunction]
fn nk_discard(wire: Bound<'_, PyAny>, seat: u8, legal: Vec<u8>, trick: Vec<u8>, declarer: u8, explain: bool) -> PyResult<(u8, Ex)> {
    let b = board_from_wire(&wire)?;
    let mut e = exp(explain);
    let c = nk::_discard(&b, seat, &cards(legal), &cards(trick), declarer, &mut e).map_err(err)?;
    Ok((c.code52(), exo(e)))
}

#[pyfunction]
fn nk_sig_situation(wire: Bound<'_, PyAny>, seat: u8, trick: Vec<u8>, trump: Option<u8>) -> PyResult<Option<&'static str>> {
    let b = board_from_wire(&wire)?;
    nk::_sig_situation(&b, seat, &cards(trick), trump).map_err(err)
}
#[pyfunction]
fn nk_sig_margin(wire: Bound<'_, PyAny>, seat: u8, trick: Vec<u8>, trump: Option<u8>, base: f64, cfg: Option<Vec<(String, Option<f64>)>>) -> PyResult<f64> {
    let b = board_from_wire(&wire)?;
    let c = cfg.map(cfg_in);
    nk::_sig_margin(&b, seat, &cards(trick), trump, base, c.as_ref()).map_err(err)
}
#[pyfunction]
fn nk_goal_utility(wire: Bound<'_, PyAny>, seat: u8, trick: Vec<u8>, trump: Option<u8>) -> PyResult<Option<Vec<i64>>> {
    let b = board_from_wire(&wire)?;
    Ok(nk::_goal_utility(&b, seat, &cards(trick), trump))
}
#[pyfunction]
fn nk_natural_declarer_card(tied: Vec<u8>, wire: Bound<'_, PyAny>, seat: u8, trick: Vec<u8>, trump: Option<u8>) -> PyResult<Option<u8>> {
    let b = board_from_wire(&wire)?;
    Ok(nk::_natural_declarer_card(&cards(tied), &b, seat, &cards(trick), trump).map(|c| c.code52()))
}

#[pyfunction]
fn nk_play_weights(wire: Bound<'_, PyAny>, seat: u8, trick: Vec<u8>, declarer: u8, trump: Option<u8>, samples: Vec<Vec<Vec<u8>>>, hidden: Vec<u8>) -> PyResult<Vec<f64>> {
    let b = board_from_wire(&wire)?;
    let a = assigns(samples, &hidden);
    nk::play_weights(&b, seat, &cards(trick), declarer, trump, &a, &hidden).map_err(err)
}
#[pyfunction]
fn nk_decl_infer_logw(wire: Bound<'_, PyAny>, seat: u8, trick: Vec<u8>, declarer: u8, trump: Option<u8>, samples: Vec<Vec<Vec<u8>>>, hidden: Vec<u8>) -> PyResult<(bool, Vec<f64>, (bool, bool, bool))> {
    let b = board_from_wire(&wire)?;
    let a = assigns(samples, &hidden);
    match nk::_decl_infer_setup(&b, seat, &cards(trick), declarer, trump, &hidden).map_err(err)? {
        None => Ok((false, vec![], (false, false, false))),
        Some(f) => {
            let mut out = vec![];
            for x in &a {
                out.push(nk::_decl_infer_logw(&f, x, &hidden).map_err(err)?);
            }
            Ok((true, out, (f.lead.is_some(), f.card.is_some(), f.recal.is_some())))
        }
    }
}
#[pyfunction]
fn nk_defence_weights(wire: Bound<'_, PyAny>, seat: u8, trick: Vec<u8>, declarer: u8, samples: Vec<Vec<Vec<u8>>>, hidden: Vec<u8>) -> PyResult<Vec<f64>> {
    let b = board_from_wire(&wire)?;
    let a = assigns(samples, &hidden);
    nk::_defence_weights(&b, seat, &cards(trick), declarer, &a, &hidden).map_err(err)
}
#[pyfunction]
fn nk_signal_misses(wire: Bound<'_, PyAny>, seat: u8, declarer: u8, trump: Option<u8>, partner_remaining: Vec<u8>) -> PyResult<i64> {
    let b = board_from_wire(&wire)?;
    let recs = biq_core::play::signal_read::read(&b, seat, declarer, trump).map_err(err)?;
    let rem: std::collections::BTreeSet<i32> = partner_remaining.iter().map(|&c| c as i32).collect();
    Ok(nk::_signal_misses(&recs, &rem))
}
#[pyfunction]
fn nk_disc_weights(wire: Bound<'_, PyAny>, seat: u8, trick: Vec<u8>, declarer: u8, trump: Option<u8>, samples: Vec<Vec<Vec<u8>>>, hidden: Vec<u8>) -> PyResult<(Option<Vec<f64>>, Vec<(String, Option<Vec<f64>>)>)> {
    let b = board_from_wire(&wire)?;
    let a = assigns(samples, &hidden);
    nk::_disc_weights(&b, seat, &cards(trick), declarer, trump, &a).map_err(err)
}
#[pyfunction]
fn nk_variant_margin(wire: Bound<'_, PyAny>, seat: u8, trick: Vec<u8>, trump: Option<u8>, signalling: bool, sigm: Option<Vec<(String, Option<f64>)>>) -> PyResult<f64> {
    let b = board_from_wire(&wire)?;
    let s = sigm.map(cfg_in);
    nk::_variant_margin(&b, seat, &cards(trick), trump, signalling, s.as_ref()).map_err(err)
}
#[pyfunction]
fn nk_pimc_pick(avg: Vec<(u8, f64)>, margin: f64, signalling: bool, wire: Bound<'_, PyAny>, seat: u8, trick: Vec<u8>, declarer: u8, trump: Option<u8>) -> PyResult<u8> {
    let b = board_from_wire(&wire)?;
    nk::_pimc_pick(&avg, margin, signalling, &b, seat, &cards(trick), declarer, trump).map(|c| c.code52()).map_err(err)
}
#[pyfunction]
fn nk_final_card(avg: Vec<(u8, f64)>, margin: f64, wire: Bound<'_, PyAny>, seat: u8, trick: Vec<u8>, declarer: u8, trump: Option<u8>, signalling: bool) -> PyResult<u8> {
    let b = board_from_wire(&wire)?;
    nk::_final_card(&avg, margin, &b, seat, &cards(trick), declarer, trump, signalling).map(|c| c.code52()).map_err(err)
}

#[pyfunction]
fn nk_alphamu_card(wire: Bound<'_, PyAny>, seat: u8, trick: Vec<u8>, declarer: u8, trump: Option<u8>, explain: bool) -> PyResult<(Option<u8>, Ex)> {
    let b = board_from_wire(&wire)?;
    let mut e = exp(explain);
    let c = nk::_alphamu_card(&b, seat, &cards(trick), declarer, trump, &mut e).map_err(err)?;
    Ok((c.map(|c| c.code52()), exo(e)))
}
#[pyfunction]
fn nk_defence_pimc(wire: Bound<'_, PyAny>, seat: u8, trick: Vec<u8>, declarer: u8, trump: Option<u8>, samples: Vec<Vec<Vec<u8>>>, hidden: Vec<u8>, signalling: bool, sig_wts: Option<Vec<f64>>) -> PyResult<Option<u8>> {
    let b = board_from_wire(&wire)?;
    let a = assigns(samples, &hidden);
    nk::_defence_pimc(&b, seat, &cards(trick), declarer, trump, &a, &hidden, signalling, sig_wts.as_deref(), None).map(|c| c.map(|c| c.code52())).map_err(err)
}
#[pyfunction]
fn nk_line_play_on(hands: Vec<Vec<u8>>, trick: Vec<(u8, u8)>, leader: u8, me: u8, card: u8, strain_i: i32, trump_i: Option<u8>) -> PyResult<(Option<Vec<u32>>, i64, Option<Vec<(u8, i64)>>, i64)> {
    let mut h = [0u64; 4];
    for (s, v) in hands.iter().enumerate() {
        for &c in v {
            h[s] |= 1u64 << c;
        }
    }
    let r = nk::_line_play_on(&h, &trick, leader, me, card, strain_i, trump_i).map_err(err)?;
    Ok((r.seen.map(|v| v.into_iter().map(|x| x as u32).collect()), r.won, r.nxt, r.solves))
}
#[pyfunction]
fn nk_defence_line(
    wire: Bound<'_, PyAny>,
    seat: u8,
    trick: Vec<u8>,
    declarer: u8,
    trump: Option<u8>,
    samples: Vec<Vec<Vec<u8>>>,
    hidden: Vec<u8>,
    res: Vec<(u8, Vec<i32>)>,
    avg: Vec<(u8, f64)>,
    n: usize,
    wts: Option<Vec<f64>>,
    margin: f64,
) -> PyResult<Option<Vec<(u8, f64)>>> {
    let b = board_from_wire(&wire)?;
    let a = assigns(samples, &hidden);
    nk::_defence_line(&b, seat, &cards(trick), declarer, trump, &a, &hidden, &res, &avg, n, wts.as_deref(), margin).map_err(err)
}
#[pyfunction]
fn nk_defense_rollout_card(wire: Bound<'_, PyAny>, seat: u8, trick: Vec<u8>, declarer: u8, trump: Option<u8>, legal: Vec<u8>) -> PyResult<Option<u8>> {
    let b = board_from_wire(&wire)?;
    nk::_defense_rollout_card(&b, seat, &cards(trick), declarer, trump, &cards(legal)).map(|c| c.map(|c| c.code52())).map_err(err)
}
#[pyfunction]
fn nk_decide(py: Python<'_>, wire: Bound<'_, PyAny>, seat: u8, trick: Vec<u8>, search: bool, explain: bool) -> PyResult<(Option<u8>, Ex)> {
    let b = board_from_wire(&wire)?;
    let mut e = exp(explain);
    let trick = cards(trick);
    let c = crate::nogil(py, || nk::decide(&b, seat, &trick, search, &mut e)).map_err(err)?;
    Ok((c.map(|c| c.code52()), exo(e)))
}


fn fb(x: f64) -> Value {
    Value::from(x.to_bits())
}
#[pyfunction]
fn nk_settings_json() -> String {
    let s = nk::settings();
    let mut o = serde_json::Map::new();
    o.insert("_AMU_WORLDS".into(), s.amu_worlds.into());
    o.insert("_AMU_DEPTH".into(), s.amu_depth.into());
    o.insert("_AMU_BUDGET".into(), fb(s.amu_budget));
    o.insert("_AMU_SOLVES".into(), s.amu_solves.into());
    o.insert("_AMU_DEFENSE".into(), s.amu_defense.into());
    o.insert("_DEF_PIMC".into(), s.def_pimc.into());
    o.insert("_DEF_PIMC_WEIGHT".into(), s.def_pimc_weight.into());
    o.insert("_DEF_ALGO".into(), s.def_algo.clone().into());
    o.insert("_DEF_LINE_K".into(), s.def_line_k.into());
    o.insert("_DEF_LINE_SOLVES".into(), s.def_line_solves.into());
    o.insert("_DEF_LINE_FROM".into(), s.def_line_from.into());
    o.insert("_DEF_SIG_SOFT".into(), fb(s.def_sig_soft));
    o.insert("_DEF_ONLEAD_BEST".into(), s.def_onlead_best.into());
    o.insert("_DEF_SIG_FILL".into(), fb(s.def_sig_fill));
    o.insert("_DEF_ROLLOUT".into(), s.def_rollout.into());
    o.insert("_DEF_ROLLOUT_LEAF".into(), s.def_rollout_leaf.into());
    o.insert("_READ_SIGNALS".into(), s.read_signals.into());
    o.insert("_SIGNAL_MARGIN".into(), fb(s.signal_margin));
    o.insert("_SIGNAL_SAFE".into(), s.signal_safe.into());
    o.insert("_SECOND_LOW".into(), fb(s.second_low));
    o.insert("_PLAY_WEIGHT".into(), s.play_weight.into());
    o.insert("_PLAY_SIG_MISS".into(), fb(s.play_sig_miss));
    o.insert("_PLAY_SIG_CLEAR".into(), s.play_sig_clear.into());
    o.insert("_PLAY_LEAD".into(), s.play_lead.into());
    o.insert("_PLAY_HDISC".into(), s.play_hdisc.into());
    o.insert("_PLAY_THIRD_LOW".into(), s.play_third_low.into());
    o.insert("_PLAY_FOURTH_WIN".into(), s.play_fourth_win.into());
    o.insert("_DECL_INFER".into(), Value::Array(s.decl_infer.iter().map(|x| Value::from(x.clone())).collect()));
    o.insert("_DECL_PIMC".into(), s.decl_pimc.into());
    o.insert("_DECL_GOAL".into(), s.decl_goal.clone().into());
    o.insert("_FORK_RESEED".into(), s.fork_reseed.into());
    o.insert("_FORK_SEED_SALT".into(), s.fork_seed_salt.clone().into());
    o.insert("SIG_M".into(), Value::Object(s.sig_m.iter().map(|(k, v)| (k.clone(), v.map(fb).unwrap_or(Value::Null))).collect()));
    Value::Object(o).to_string()
}

#[pyfunction]
fn nk_rollout_contract_suit(trump: Option<u8>, declarer: u8) -> u8 {
    biq_core::play::defender_search::placeholder_contract(trump, declarer).suit
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    macro_rules! add {
        ($($f:ident),* $(,)?) => { $( m.add_function(wrap_pyfunction!($f, m)?)?; )* };
    }
    let _ = (ALL, def_follow::any_on as fn() -> bool);
    add!(
        nk_set, nk_reset_env, nk_def_last, nk_def_last_clear, nk_line_stats, nk_line_stats_reset, nk_amu_effort, nk_amu_effort_clear, nk_sig_m, nk_fork_reseed,
        nk_decision_seed, nk_redact, nk_dummy_exposed, nk_dummy_seat, nk_legal, nk_hi_lo, nk_by_suit, nk_winning_index, nk_beats, nk_played_values,
        nk_outstanding_trumps, nk_lead_candidates, nk_line_tiebreak, nk_opening_lead, nk_safe_defender_lead, nk_develop_finesse, nk_establish_suit,
        nk_lead, nk_should_holdup, nk_follow, nk_discard, nk_sig_situation, nk_sig_margin, nk_goal_utility, nk_natural_declarer_card, nk_play_weights,
        nk_decl_infer_logw, nk_defence_weights, nk_signal_misses, nk_disc_weights, nk_variant_margin, nk_pimc_pick, nk_final_card, nk_alphamu_card,
        nk_settings_json, nk_rollout_contract_suit, nk_defence_pimc, nk_line_play_on, nk_defence_line, nk_defense_rollout_card, nk_decide,
    );
    Ok(())
}
