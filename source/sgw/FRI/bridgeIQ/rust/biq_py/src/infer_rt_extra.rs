// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::auction_inference as ai;
use biq_core::bidder::reason_text as rt;
use biq_core::bidder_base as bb;
use biq_core::bidder::side_systems::{self, SysArg};
use biq_core::bidding_systems as bs;
use biq_core::models::{Bid, Card, Hand, Vulnerability};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use serde_json::{json, Value};
use std::path::Path;

fn jint(v: &Value) -> i64 {
    v.as_i64().unwrap()
}

pub fn jbid(v: &Value) -> Bid {
    let a = v.as_array().unwrap();
    Bid {
        level: jint(&a[0]),
        suit: a[1].as_i64().map(|x| x as u8),
        is_pass: a[2].as_bool().unwrap(),
        is_double: a[3].as_bool().unwrap(),
        is_redouble: a[4].as_bool().unwrap(),
        alert: a[5].as_bool().unwrap(),
        explanation: a[6].as_str().unwrap().to_string(),
        rule_reason: a[7].as_str().unwrap().to_string(),
    }
}

fn jtrick(v: &Value) -> ai::Trick {
    let a = v.as_array().unwrap();
    ai::Trick { leader: jint(&a[0]) as u8, cards: a[1].as_array().unwrap().iter().map(|c| Card::from_code52(jint(c) as u8)).collect() }
}

pub fn jboard(a: &Value) -> Result<ai::Board, String> {
    let vul = Vulnerability::from_value(a["vul"].as_str().unwrap()).ok_or("bad vulnerability")?;
    Ok(ai::Board {
        dealer: jint(&a["dealer"]) as u8,
        vulnerability: vul,
        auction: a["auction"].as_array().unwrap().iter().map(jbid).collect(),
        tricks: a["tricks"].as_array().map(|t| t.iter().map(jtrick).collect()).unwrap_or_default(),
        current_trick: if a["current"].is_null() { None } else { Some(jtrick(&a["current"])) },
    })
}

fn cons_json(c: &ai::Constraints) -> Value {
    Value::Array(
        c.iter()
            .map(|s| json!([s.hcp_min, s.hcp_max, s.suit_len.iter().map(|(k, (lo, hi))| json!([k, lo, hi])).collect::<Vec<_>>(), s.reasons]))
            .collect(),
    )
}

fn sys_arg(v: &Value) -> SysArg {
    match v.as_str() {
        None => SysArg::None,
        Some(n) => SysArg::Name(n.to_string()),
    }
}

fn bid_json(b: &Bid) -> Value {
    json!([b.level, b.suit, b.is_pass, b.is_double, b.is_redouble, b.alert, b.explanation, b.rule_reason])
}

fn opt_str(r: Result<Option<String>, String>) -> Result<Value, String> {
    r.map(|o| o.map_or(Value::Null, Value::from))
}

fn run_rt(name: &str, a: &Value) -> Result<Value, String> {
    let dir = Path::new(a["systems_dir"].as_str().unwrap());
    let system = bs::get_system(dir, a["system"].as_str().unwrap());
    let vul = Vulnerability::from_value(a["vul"].as_str().unwrap()).ok_or("bad vulnerability")?;
    let hand = Hand { cards: a["hand"].as_array().unwrap().iter().map(|c| Card::from_code52(jint(c) as u8)).collect() };
    let auction: Vec<Bid> = a["auction"].as_array().unwrap().iter().map(jbid).collect();
    let state = bb::parse_auction(jint(&a["seat"]) as u8, jint(&a["dealer"]) as u8, &auction, vul);
    let e = bb::evaluate_hand(&hand);
    let c = rt::_Ctx::new(&state, &e, &system);
    let raw = a["raw"].as_str().unwrap_or("");
    let out = if a["out"].is_null() { Bid::default() } else { jbid(&a["out"]) };
    Ok(match name {
        "reason_text.p_range" => c.p_range().map_or(Value::Null, |(lo, hi)| json!([lo, hi])),
        "reason_text._partner_clause" => Value::from(rt::_partner_clause(&c)?),
        "reason_text._pass_with_partner" => Value::from(rt::_pass_with_partner(&c)?),
        "reason_text.pass_reason" => Value::from(rt::pass_reason(&c)?),
        "reason_text._not_why" => opt_str(rt::_not_why(raw, &out, &c))?,
        "reason_text.rewrite" => opt_str(rt::rewrite(raw, &out, &c))?,
        "reason_text.teach" => bid_json(&rt::teach(&out, &state, &e, &system)),
        other => return Err(format!("not ported: {other}")),
    })
}

fn run(name: &str, a: &Value) -> Result<Value, String> {
    if name.starts_with("reason_text.") {
        return run_rt(name, a);
    }
    let dir = Path::new(a["systems_dir"].as_str().unwrap());
    let system = a["system"].as_str().map(|n| bs::get_system(dir, n));
    let sides = &a["sides"];
    let have_sides = !sides.is_null();
    if have_sides {
        side_systems::set_sides(dir, &sys_arg(&sides[0]), &sys_arg(&sides[1]));
    }
    let r = (|| -> Result<Value, String> {
        Ok(match name {
            "infer_constraints" => cons_json(&ai::infer_constraints(&jboard(a)?, system.as_ref())),
            "adapters" => {
                let c = ai::infer_constraints(&jboard(a)?, system.as_ref());
                json!([
                    ai::hcp_ranges_from_constraints(&c).iter().map(|(s, (lo, hi))| json!([s, lo, hi])).collect::<Vec<_>>(),
                    ai::shape_ranges_from_constraints(&c)
                        .iter()
                        .map(|(s, m)| json!([s, m.iter().map(|(k, (lo, hi))| json!([k, lo, hi])).collect::<Vec<_>>()]))
                        .collect::<Vec<_>>()
                ])
            }
            "tighten_from_play" => {
                let board = jboard(a)?;
                let mut c = ai::infer_constraints(&board, system.as_ref());
                ai::tighten_from_play(&board, &mut c);
                cons_json(&c)
            }
            "explain" => json!(ai::explain(&jboard(a)?, system.as_ref())),
            "explain_each_bid" => Value::Array(
                ai::explain_each_bid(&jboard(a)?, system.as_ref())
                    .iter()
                    .map(|r| json!([r.index, r.bidder, [r.bid.level, r.bid.suit, r.bid.is_pass, r.bid.is_double, r.bid.is_redouble], r.reasons]))
                    .collect(),
            ),
            other => return Err(format!("not ported: {other}")),
        })
    })();
    if have_sides {
        side_systems::clear(dir);
    }
    r
}

#[pyfunction]
fn infer_rt_call<'py>(py: Python<'py>, name: &str, args_json: &str) -> PyResult<Bound<'py, PyTuple>> {
    let a: Value = serde_json::from_str(args_json).map_err(|x| PyValueError::new_err(x.to_string()))?;
    match run(name, &a) {
        Ok(v) => PyTuple::new(py, ["ok".into_pyobject(py)?.into_any(), v.to_string().into_pyobject(py)?.into_any()]),
        Err(t) => PyTuple::new(py, ["exc".into_pyobject(py)?.into_any(), t.into_pyobject(py)?.into_any()]),
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(infer_rt_call, m)?)?;
    Ok(())
}
