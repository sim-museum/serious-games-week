// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::wire::board_from_wire;
use biq_core::dds;
use biq_core::models::*;
use biq_core::play::alphamu::{self as am, AlphaMu, Hands, Stop};
use biq_core::play::declarer_search::{self as ds, Assign, LTab, PlayInfer, Val, ALL};
use biq_core::play::defender_search::{self as df, DdCache};
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Mutex;

type R<T> = Result<T, String>;

fn u(v: &Value) -> u8 {
    v.as_u64().unwrap() as u8
}
fn jcards(v: &Value) -> Vec<Card> {
    v.as_array().unwrap().iter().map(|c| Card::from_code52(u(c))).collect()
}
fn jcodes(v: &Value) -> Vec<u8> {
    v.as_array().unwrap().iter().map(u).collect()
}
fn jseats(v: &Value) -> Vec<Seat> {
    jcodes(v)
}
fn jopt_seats(v: &Value) -> Option<Vec<Seat>> {
    if v.is_null() { None } else { Some(jseats(v)) }
}
fn jtrump(v: &Value) -> Option<Suit> {
    if v.is_null() { None } else { Some(u(v)) }
}
fn j4(v: &Value) -> [Vec<u8>; 4] {
    let a = v.as_array().unwrap();
    [jcodes(&a[0]), jcodes(&a[1]), jcodes(&a[2]), jcodes(&a[3])]
}
fn jf(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|x| f64::from_bits(x.as_u64().unwrap())).collect()
}
fn assigns_j(out: &[Assign], hidden: &[Seat]) -> Value {
    Value::Array(out.iter().map(|a| Value::Array(hidden.iter().map(|&d| json!(a[d as usize])).collect())).collect())
}
fn shown_j(shown: &[u8; 4], hidden: &[Seat]) -> Value {
    Value::Array(hidden.iter().map(|&d| Value::Array((0..4u8).filter(|s| shown[d as usize] >> s & 1 == 1).map(|s| json!(s)).collect())).collect())
}
fn per_hidden_j(h: &[Vec<u8>; 4], hidden: &[Seat]) -> Value {
    Value::Array(hidden.iter().map(|&d| json!(h[d as usize])).collect())
}
fn ltab_j(t: &[LTab; 4]) -> Value {
    Value::Array((1..4).map(|i| json!([t[i].l, t[i].h])).collect())
}
fn jltab(v: &Value) -> LTab {
    LTab { l: jf(&v[0]), h: jf(&v[1]) }
}

static DD_CACHES: Mutex<Option<HashMap<i64, DdCache>>> = Mutex::new(None);
fn with_cache<T>(id: i64, f: impl FnOnce(&mut DdCache) -> T) -> T {
    let mut g = DD_CACHES.lock().unwrap();
    let m = g.get_or_insert_with(HashMap::new);
    f(m.entry(id).or_default())
}

fn standin(rb: &BoardState, seat: Seat, trick: &[Card]) -> R<Card> {
    let hand = &rb.hands[seat as usize].as_ref().ok_or("no hand")?.cards;
    let follow: Vec<Card> = match trick.first() {
        Some(l) => hand.iter().cloned().filter(|c| c.suit == l.suit).collect(),
        None => vec![],
    };
    let mut legal: Vec<Card> = if follow.is_empty() { hand.clone() } else { follow };
    legal.sort_by_key(|c| c.code52());
    let mut key: i64 = rb.tricks.len() as i64 + seat as i64 * 5 + trick.len() as i64 * 7 + rb.dealer as i64 * 13 + rb.auction.len() as i64 * 19;
    if let Some(c) = &rb.current_trick {
        key += c.cards.len() as i64 * 3 + c.leader as i64 * 11;
    }
    if let Some(c) = &rb.contract {
        key += c.suit as i64 * 17;
    }
    for t in &rb.tricks {
        key += t.winner.map(|w| w as i64).unwrap_or(-1);
    }
    for s in 0..4 {
        if let Some(h) = &rb.hands[s] {
            key += (s as i64 + 1) * h.cards.iter().map(|c| c.code52() as i64).sum::<i64>();
        }
    }
    Ok(legal[(key.rem_euclid(legal.len() as i64)) as usize])
}

#[pyfunction]
fn d_nopeek(on: bool) {
    *ds::NOPEEK.write().unwrap() = if on { Some(standin) } else { None };
}

#[pyfunction]
fn d_setup(data_dir: &str, systems_dir: &str) {
    ds::set_paths(data_dir, systems_dir);
}

#[pyfunction]
fn rust_random_seed(n: u128) {
    ds::seed_global(n);
}
#[pyfunction]
fn rust_random_next() -> f64 {
    ds::rnd_random()
}

#[pyfunction]
fn d_set(name: &str, value: &str) -> PyResult<()> {
    let bad = || PyValueError::new_err(format!("d_set {}={}", name, value));
    let b = |v: &str| v == "1" || v == "True";
    {
        let mut s = ds::SETTINGS.write().unwrap();
        match name {
            "_PLAY_AUCTION" => s.play_auction = b(value),
            "_OVERSAMPLE" => s.oversample = value.parse().map_err(|_| bad())?,
            "_PLAY_MINLEN" => s.play_minlen = b(value),
            "_LEARNED_DEF" => s.learned_def = value.to_string(),
            "_PLAYINF_TERMS" => s.playinf_terms = value.split(',').map(|t| t.trim().to_string()).collect(),
            "_LEARNED_DEF_ALPHA" => s.learned_def_alpha = value.parse().map_err(|_| bad())?,
            "_LEARNED_DEF_POOL" => s.learned_def_pool = value.parse().map_err(|_| bad())?,
            "_DEF_PARTNER_W" => s.def_partner_w = value.parse().map_err(|_| bad())?,
            "_DEF_PARTNER_OPP" => s.def_partner_opp = b(value),
            "_DEF_FIT_SOFT" => s.def_fit_soft = value.parse().map_err(|_| bad())?,
            "_DEF_MINLEN" => s.def_minlen = value.to_string(),
            _ => {
                drop(s);
                let mut a = am::SETTINGS.write().unwrap();
                match name {
                    "_COLLAPSE" => a.collapse = b(value),
                    "_ORDER" => a.order = b(value),
                    "_SIGNAL_SAME_CLASS" => a.signal_same_class = b(value),
                    "HANG_FACTOR" => a.hang_factor = value.parse().map_err(|_| bad())?,
                    _ => return Err(bad()),
                }
            }
        }
    }
    Ok(())
}

#[pyfunction]
fn d_inject(name: &str, json_s: &str) -> PyResult<()> {
    let v: Value = serde_json::from_str(json_s).map_err(|e| PyValueError::new_err(e.to_string()))?;
    match name {
        "li_avail" => *ds::LI_AVAIL.write().unwrap() = v.as_bool(),
        "learned_view" => {
            *ds::LEARNED_VIEW.write().unwrap() = if v.is_null() {
                None
            } else {
                let z = LTab { l: vec![], h: vec![] };
                Some([z.clone(), jltab(&v[0]), jltab(&v[1]), jltab(&v[2])])
            }
        }
        "play_infer" => {
            *ds::PLAY_INFER.write().unwrap() = if v.is_null() {
                None
            } else {
                Some(PlayInfer {
                    available: v["available"].as_bool().unwrap(),
                    lr: jf(&v["lr"]),
                    hr: jf(&v["hr"]),
                    hw: v["hw"].as_array().unwrap().iter().map(|p| (u(&p[0]), f64::from_bits(p[1].as_u64().unwrap()))).collect(),
                })
            }
        }
        _ => return Err(PyValueError::new_err("d_inject name")),
    }
    Ok(())
}

#[pyfunction]
fn d_learned_last() -> String {
    let g = ds::LEARNED_LAST.lock().unwrap();
    let m: Vec<Value> = g
        .iter()
        .map(|(k, v)| match v {
            Val::S(s) => json!([k, "s", s]),
            Val::I(i) => json!([k, "i", i]),
            Val::F(f) => json!([k, "f", f]),
        })
        .collect();
    Value::Array(m).to_string()
}

#[pyfunction]
fn d_cache_clear() {
    *DD_CACHES.lock().unwrap() = None;
}

fn run(name: &str, board: Option<&BoardState>, a: &Value) -> R<Value> {
    let bd = || board.ok_or_else(|| "board needed".to_string());
    Ok(match name {
        "ds_last_clear" => {
            ds::LEARNED_LAST.lock().unwrap().clear();
            Value::Null
        }
        "ds_c52" => json!(ds::_c52(&Card::from_code52(u(&a[0])))),
        "ds_winner" => json!(ds::_winner(&jcards(&a[0]), u(&a[1]), jtrump(&a[2]))),
        "ds_defending" => json!(ds::_defending(u(&a[0]), u(&a[1]), jopt_seats(&a[2]).as_deref())),
        "ds_rank" => json!(ds::_rank(u(&a[0]))),
        "ds_soft_pick" => json!(ds::_soft_pick(&jf(&a[0]), a[1].as_u64().unwrap() as usize, a[2].as_f64().unwrap())),
        "ds_min_lengths" => {
            let m = ds::_min_lengths(bd()?, &jseats(&a[0]), a[1].as_bool().unwrap());
            json!(m.iter().map(|(d, v)| json!([d, v.iter().map(|(s, n)| json!([s, n])).collect::<Vec<_>>()])).collect::<Vec<_>>())
        }
        "ds_min_lengths_eff" => {
            let m = ds::_min_lengths_eff(bd()?, &jseats(&a[0]), a[1].as_bool().unwrap());
            json!(m.iter().map(|(d, v)| json!([d, v.iter().map(|(s, n)| json!([s, n])).collect::<Vec<_>>()])).collect::<Vec<_>>())
        }
        "ds_sample_defenders" => {
            let (out, h) = ds::_sample_defenders(bd()?, u(&a[0]), &jcards(&a[1]), u(&a[2]), a[3].as_i64().unwrap(), jopt_seats(&a[4]).as_deref())?;
            json!([assigns_j(&out, &h), h])
        }
        "ds_sample_defenders_raw" => {
            let (out, h) = ds::_sample_defenders_raw(bd()?, u(&a[0]), &jcards(&a[1]), u(&a[2]), a[3].as_i64().unwrap(), jopt_seats(&a[4]).as_deref());
            json!([assigns_j(&out, &h), h])
        }
        "ds_played_by_seat" => json!(ds::_played_by_seat(bd()?, u(&a[0]), &jcards(&a[1]))),
        "ds_learned_tables" => match ds::_learned_tables(bd()?, u(&a[0]), &j4(&a[1])) {
            None => Value::Null,
            Some(t) => ltab_j(&t),
        },
        "ds_seat_lr" => {
            let t = LTab { l: jf(&a[0]), h: jf(&a[1]) };
            let l = jcodes(&a[2]);
            json!(ds::_seat_lr(&t, &[l[0] as i64, l[1] as i64, l[2] as i64, l[3] as i64], a[3].as_i64().unwrap()))
        }
        "ds_orig_stats" => {
            let (l, h) = ds::_orig_stats(&jcodes(&a[0]), &jcodes(&a[1]));
            json!([l, h])
        }
        "ds_learned_defenders" => match ds::_learned_defenders(bd()?, u(&a[0]), &jcards(&a[1]), u(&a[2]), a[3].as_i64().unwrap(), jopt_seats(&a[4]).as_deref())? {
            None => Value::Null,
            Some((out, h)) => json!([assigns_j(&out, &h), h]),
        },
        "ds_play_start" => {
            let hidden = jseats(&a[2]);
            match ds::_play_start(bd()?, u(&a[0]), &jcards(&a[1]), &hidden, &jseats(&a[3]), &j4(&a[4])) {
                None => Value::Null,
                Some((hands, shown, fixed, free)) => json!([per_hidden_j(&hands, &hidden), shown_j(&shown, &hidden), per_hidden_j(&fixed, &hidden), free]),
            }
        }
        "ds_play_defenders" => {
            let hidden = jseats(&a[4]);
            match ds::_play_defenders(bd()?, u(&a[0]), &jcards(&a[1]), u(&a[2]), a[3].as_i64().unwrap(), &hidden, &jseats(&a[5]), &j4(&a[6]))? {
                None => Value::Null,
                Some((out, h)) => json!([assigns_j(&out, &h), h]),
            }
        }
        "ds_rollout" => {
            let mut asg: Assign = Default::default();
            for p in a[4].as_array().unwrap() {
                asg[u(&p[0]) as usize] = jcodes(&p[1]);
            }
            json!(ds::_rollout(bd()?, u(&a[0]), &jcards(&a[1]), u(&a[2]), jtrump(&a[3]), &asg, &jseats(&a[5]), Card::from_code52(u(&a[6])))?)
        }
        "ds_best_lead" => json!(ds::best_lead(bd()?, u(&a[0]), u(&a[1]), jtrump(&a[2]), &jcards(&a[3]), a[4].as_i64().unwrap())?.map(|c| c.code52())),
        "df_strain_i" => json!(df::_strain_i(jtrump(&a[0]))),
        "df_pbn" => {
            let h = j4(&a[0]);
            json!(df::_pbn(&[h[0].iter().map(|&c| Card::from_code52(c)).collect(), h[1].iter().map(|&c| Card::from_code52(c)).collect(), h[2].iter().map(|&c| Card::from_code52(c)).collect(), h[3].iter().map(|&c| Card::from_code52(c)).collect()]))
        }
        "df_dd_card" => {
            let h = j4(&a[1]);
            let hands: [Vec<Card>; 4] = [0, 1, 2, 3].map(|i| h[i].iter().map(|&c| Card::from_code52(c)).collect());
            let (c, n) = with_cache(a[5].as_i64().unwrap(), |cache| (df::_dd_card(a[0].as_i64().unwrap() as i32, &hands, u(&a[2]), u(&a[3]), &jcards(&a[4]), cache), cache.len()));
            json!([c?.code52(), n])
        }
        "df_rollout" => {
            let h = j4(&a[4]);
            let hands: [Vec<Card>; 4] = [0, 1, 2, 3].map(|i| h[i].iter().map(|&c| Card::from_code52(c)).collect());
            let r = with_cache(a[7].as_i64().unwrap(), |cache| df::_rollout(bd()?, u(&a[0]), &jcards(&a[1]), u(&a[2]), jtrump(&a[3]), &hands, Card::from_code52(u(&a[5])), a[6].as_i64().unwrap() as i32, cache))?;
            json!(r)
        }
        "df_rollout_from" => {
            let vul = a[4].as_str().and_then(Vulnerability::from_value);
            let (r, n) = with_cache(a[5].as_i64().unwrap(), |cache| (df::rollout_from(&j4(&a[0]), u(&a[1]), u(&a[2]), jtrump(&a[3]), vul, cache), cache.len()));
            json!([r?, n])
        }
        "df_best_defense" => json!(df::best_defense(bd()?, u(&a[0]), &jcards(&a[1]), u(&a[2]), jtrump(&a[3]), &jcards(&a[4]), a[5].as_i64().unwrap(), a[6].as_f64().unwrap())?.map(|c| c.code52())),
        "am_legal" => json!(am::_legal(mask(&a[0]), a[1].as_u64().map(|x| x as u8))),
        "am_runs" => json!(am::_runs(&jcodes(&a[0])).iter().map(|(r, v)| json!([r, v])).collect::<Vec<_>>()),
        "am_collapse" => json!(am::_collapse(&jcodes(&a[0]))),
        "am_trick_winner" => {
            let cs: Vec<(Seat, u8)> = a[0].as_array().unwrap().iter().map(|p| (u(&p[0]), u(&p[1]))).collect();
            json!(am::_trick_winner(&cs, a[1].as_u64().map(|x| x as u8)))
        }
        "am_pbn" => json!(am::_pbn(&hands4(&a[0]))),
        "am_beats52" => json!(am::_beats52(u(&a[0]), u(&a[1]), u(&a[2]), a[3].as_u64().map(|x| x as u8))),
        "am_strain_i" => json!(am::_strain_i(jtrump(&a[0]))),
        _ => return Err(format!("unknown function {}", name)),
    })
}

fn mask(v: &Value) -> u64 {
    jcodes(v).iter().fold(0u64, |m, &c| m | 1u64 << c)
}
fn hands4(v: &Value) -> Hands {
    let a = v.as_array().unwrap();
    [mask(&a[0]), mask(&a[1]), mask(&a[2]), mask(&a[3])]
}
fn bits(h: u64) -> Vec<u8> {
    (0..52u8).filter(|&c| h >> c & 1 == 1).collect()
}

#[pyfunction]
fn d_call(py: Python<'_>, name: &str, board: Option<Bound<'_, PyAny>>, args_json: &str) -> PyResult<(String, String)> {
    let b = match board {
        Some(w) if !w.is_none() => Some(board_from_wire(&w)?),
        _ => None,
    };
    let a: Value = serde_json::from_str(args_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
    let _ = py.import("backend.dds");
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(name, b.as_ref(), &a)));
    Ok(match r {
        Ok(Ok(v)) => ("ok".into(), v.to_string()),
        Ok(Err(e)) => ("exc".into(), e),
        Err(_) => ("exc".into(), "panic".into()),
    })
}

#[pyclass(unsendable)]
struct AmuRs {
    inner: AlphaMu,
}

fn guarded<T>(f: impl FnOnce() -> T) -> Result<T, Stop> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|_| Stop::Err("panic".into()))
}
fn stop_s(r: Result<Value, Stop>) -> (String, String) {
    match r {
        Ok(v) => ("ok".into(), v.to_string()),
        Err(Stop::Budget) => ("budget".into(), String::new()),
        Err(Stop::Err(e)) => ("exc".into(), e),
    }
}
fn vals_j(mut v: Vec<(usize, i64)>) -> Value {
    v.sort();
    json!(v)
}

#[pymethods]
impl AmuRs {
    #[new]
    #[pyo3(signature = (trump, declarer, depth=2, time_budget=5.0, biq_seats=None, defense_rollout_leaf=false, vul=None, signal_margin=0.0, second_low_margin=0.0, solve_budget=0))]
    #[allow(clippy::too_many_arguments)]
    fn new(trump: Option<u8>, declarer: u8, depth: i64, time_budget: f64, biq_seats: Option<Vec<u8>>, defense_rollout_leaf: bool, vul: Option<String>, signal_margin: f64, second_low_margin: f64, solve_budget: i64) -> AmuRs {
        let v = vul.as_deref().and_then(Vulnerability::from_value);
        AmuRs { inner: AlphaMu::new(trump, declarer, depth, time_budget, biq_seats.as_deref(), defense_rollout_leaf, v, signal_margin, second_low_margin, solve_budget) }
    }
    fn effort(&self) -> Vec<i64> {
        self.inner.effort()
    }
    fn start_phase(&mut self, fraction: f64) {
        self.inner._start_phase(fraction);
    }
    fn tick(&mut self) -> bool {
        self.inner._tick().is_err()
    }
    fn is_max(&self, seat: u8) -> bool {
        self.inner._is_max(seat)
    }
    fn state(&self) -> (i64, Vec<i64>, bool, bool, bool, u8, Option<u8>, i32) {
        (self.inner.solves, self.inner.solves_used.clone(), self.inner.hang_guard_fired, self.inner.biq_ns, self.inner.roll_leaf, self.inner.dummy, self.inner.trump, self.inner.strain)
    }
    fn decl_future(&mut self, hands: &str, leader: u8) -> PyResult<(String, String)> {
        let h = hands4(&serde_json::from_str(hands).map_err(|e| PyValueError::new_err(e.to_string()))?);
        Ok(stop_s(guarded(|| self.inner._decl_future(&h, leader).map(|v| json!(v))).and_then(|x| x)))
    }
    fn defender_card(&mut self, hands: &str, seat: u8, leader: u8, trick52: Vec<u8>) -> PyResult<(String, String)> {
        let h = hands4(&serde_json::from_str(hands).map_err(|e| PyValueError::new_err(e.to_string()))?);
        Ok(stop_s(guarded(|| self.inner._defender_card(&h, seat, leader, &trick52).map(|v| json!(v))).and_then(|x| x)))
    }
    #[pyo3(signature = (group_json, leader, decl_tricks, depth, max_choice=None))]
    fn play_trick(&mut self, group_json: &str, leader: u8, decl_tricks: i64, depth: i64, max_choice: Option<Vec<u8>>) -> PyResult<(String, String)> {
        let g: Value = serde_json::from_str(group_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let group: Vec<(usize, Hands)> = g.as_array().unwrap().iter().map(|p| (p[0].as_u64().unwrap() as usize, hands4(&p[1]))).collect();
        Ok(stop_s(guarded(|| self.inner._play_trick(&group, leader, decl_tricks, depth, &max_choice.unwrap_or_default()).map(vals_j)).and_then(|x| x)))
    }
    #[pyo3(signature = (seat, cards, worlds_json, tiebreak=None))]
    fn choose(&mut self, py: Python<'_>, seat: u8, cards: Vec<u8>, worlds_json: &str, tiebreak: Option<Py<PyAny>>) -> PyResult<Option<u8>> {
        let w: Value = serde_json::from_str(worlds_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let worlds: Vec<Hands> = w.as_array().unwrap().iter().map(hands4).collect();
        let cur: Vec<Card> = cards.into_iter().map(Card::from_code52).collect();
        let mut err: Option<PyErr> = None;
        let mut cb = |tied: &[u8]| -> Option<u8> {
            let f = tiebreak.as_ref()?;
            match f.call1(py, (tied.to_vec(),)).and_then(|r| r.extract::<Option<u8>>(py)) {
                Ok(v) => v,
                Err(e) => {
                    err = Some(e);
                    None
                }
            }
        };
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| if tiebreak.is_some() { self.inner.choose(seat, &cur, &worlds, Some(&mut cb)) } else { self.inner.choose(seat, &cur, &worlds, None) }))
            .unwrap_or_else(|_| Err("panic".to_string()));
        if let Some(e) = err {
            return Err(e);
        }
        r.map_err(PyRuntimeError::new_err)
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<AmuRs>()?;
    m.add_function(wrap_pyfunction!(d_call, m)?)?;
    m.add_function(wrap_pyfunction!(d_nopeek, m)?)?;
    m.add_function(wrap_pyfunction!(d_setup, m)?)?;
    m.add_function(wrap_pyfunction!(d_set, m)?)?;
    m.add_function(wrap_pyfunction!(d_inject, m)?)?;
    m.add_function(wrap_pyfunction!(d_learned_last, m)?)?;
    m.add_function(wrap_pyfunction!(d_cache_clear, m)?)?;
    m.add_function(wrap_pyfunction!(rust_random_seed, m)?)?;
    m.add_function(wrap_pyfunction!(rust_random_next, m)?)?;
    let _ = (ALL, bits(0), dds::solve_mode());
    Ok(())
}
