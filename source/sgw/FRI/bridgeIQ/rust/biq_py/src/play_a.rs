// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::wire::board_from_wire;
use biq_core::models::{Card, Hand, Seat, Suit};
use biq_core::play::{decl_infer as di, def_follow as df, native_lead as nl, play_belief as pb, signal_read as sr, signals as sg};
use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use std::collections::{BTreeMap, BTreeSet, HashMap};

fn err(s: String) -> PyErr {
    PyRuntimeError::new_err(s)
}
fn cards(v: &[i64]) -> Vec<Card> {
    v.iter().map(|&c| Card::from_code52(c as u8)).collect()
}
fn codes(v: &[Card]) -> Vec<u32> {
    v.iter().map(|c| c.code52() as u32).collect()
}
fn code(c: Card) -> u32 {
    c.code52() as u32
}
fn trump_of(t: Option<u8>) -> Option<Suit> {
    t
}

#[pyfunction]
fn nl_suit_cards(hand: Vec<i64>, suit: u8) -> Vec<u32> {
    codes(&nl::suit_cards(&Hand { cards: cards(&hand) }, suit))
}
#[pyfunction]
fn nl_suit_token_string(cs: Vec<i64>) -> String {
    nl::suit_token_string(&cards(&cs))
}
#[pyfunction]
fn nl_partner_suits(board: Bound<'_, PyAny>, leader: u8) -> PyResult<Vec<u32>> {
    let b = board_from_wire(&board)?;
    Ok(nl::partner_suits(&b.auction, leader, b.dealer).into_iter().map(|x| x as u32).collect())
}
#[pyfunction]
fn nl_opp_suits(board: Bound<'_, PyAny>, leader: u8) -> PyResult<Vec<u32>> {
    let b = board_from_wire(&board)?;
    Ok(nl::opp_suits(&b.auction, leader, b.dealer).into_iter().map(|x| x as u32).collect())
}
#[pyfunction]
fn nl_declarer_suits(board: Bound<'_, PyAny>, declarer: u8) -> PyResult<Vec<u32>> {
    let b = board_from_wire(&board)?;
    Ok(nl::declarer_suits(&b.auction, b.dealer, declarer).into_iter().map(|x| x as u32).collect())
}
#[pyfunction]
fn nl_bid_suits_by_seat(board: Bound<'_, PyAny>, target: u8) -> PyResult<Vec<u32>> {
    let b = board_from_wire(&board)?;
    Ok(nl::bid_suits_by_seat(&b.auction, b.dealer, target).into_iter().map(|x| x as u32).collect())
}
#[pyfunction]
fn nl_pick_card_from_suit(cs: Vec<i64>, is_trump_contract: bool, partners_suit: bool, trump_suit: Option<u8>) -> PyResult<u32> {
    nl::pick_card_from_suit(&cards(&cs), is_trump_contract, partners_suit, trump_suit).map(code).map_err(err)
}
#[pyfunction]
fn nl_fourth_best(cs: Vec<i64>) -> PyResult<u32> {
    nl::fourth_best(&cards(&cs)).map(code).map_err(err)
}
#[pyfunction]
fn nl_score_suit_for_lead(hand: Vec<i64>, suit: u8, board: Bound<'_, PyAny>, partner_suits: Vec<u8>, opp_suits: Vec<u8>, vul: bool) -> PyResult<Option<(u8, f64, String)>> {
    let b = board_from_wire(&board)?;
    let c = b.contract.ok_or_else(|| err("no contract".into()))?;
    Ok(nl::score_suit_for_lead(&Hand { cards: cards(&hand) }, suit, &c, &partner_suits, &opp_suits, vul).map(|s| (s.suit, s.score, s.explanation)))
}
#[pyfunction]
fn nl_select_opening_lead(board: Bound<'_, PyAny>, hand: Vec<i64>, leader: u8) -> PyResult<(u32, String, String)> {
    let b = board_from_wire(&board)?;
    let c = b.contract.ok_or_else(|| err("no contract".into()))?;
    let d = nl::select_opening_lead(&Hand { cards: cards(&hand) }, &c, &b.auction, b.dealer, leader, b.vulnerability).map_err(err)?;
    Ok((code(d.card), d.suit_choice_reason, d.card_choice_reason))
}

#[pyfunction]
fn sg_set_convention(udca: bool) {
    sg::set_convention(udca)
}
#[pyfunction]
fn sg_is_udca() -> bool {
    sg::is_udca()
}
#[pyfunction]
fn sg_set_enabled(on: bool) {
    sg::set_enabled(on)
}
#[pyfunction]
fn sg_is_enabled() -> bool {
    sg::is_enabled()
}
#[pyfunction]
fn sg_flags() -> (bool, bool, bool) {
    (*sg::SAFE, *sg::SELECTIVE, *sg::COMMON_VIEW)
}
#[pyfunction]
fn sg_lowest_card(cands: Vec<i64>) -> PyResult<u32> {
    sg::lowest_card(&cards(&cands)).map(code).map_err(err)
}
#[pyfunction]
fn sg_winner_seat(trick: Vec<i64>, leader: u8, trump: Option<u8>) -> PyResult<u8> {
    sg::winner_seat(&cards(&trick), leader, trump_of(trump)).map_err(err)
}
#[pyfunction]
fn sg_hl(cands: Vec<i64>, high: bool) -> PyResult<u32> {
    sg::hl(&cards(&cands), high).map(code).map_err(err)
}
#[pyfunction]
fn sg_like_suit(suit_cards: Vec<i64>, trump: Option<u8>) -> bool {
    sg::like_suit(&cards(&suit_cards), trump)
}
#[pyfunction]
fn sg_discard_signal(cands: Vec<i64>, board: Bound<'_, PyAny>, seat: u8, trump: Option<u8>) -> PyResult<u32> {
    let b = board_from_wire(&board)?;
    sg::discard_signal(&cards(&cands), &b, seat, trump).map(code).map_err(err)
}
#[pyfunction]
fn sg_attitude_like(lead_rank: Option<i32>, ranks: Vec<i32>, trump_contract: bool) -> bool {
    sg::attitude_like(lead_rank, &ranks, trump_contract)
}
#[pyfunction]
fn sg_count_wanted(hidden_ak: i64) -> bool {
    sg::count_wanted(hidden_ak)
}
#[pyfunction]
fn sg_hidden_ak(board: Bound<'_, PyAny>, seat: u8, trick: Vec<i64>, declarer: u8, led: u8) -> PyResult<i64> {
    let b = board_from_wire(&board)?;
    sg::hidden_ak(&b, seat, &cards(&trick), declarer, led).map_err(err)
}
#[pyfunction]
fn sg_choose_signal_card(cands: Vec<i64>, board: Bound<'_, PyAny>, seat: u8, trick: Vec<i64>, declarer: u8, trump: Option<u8>) -> PyResult<u32> {
    let b = board_from_wire(&board)?;
    sg::choose_signal_card(&cards(&cands), &b, seat, &cards(&trick), declarer, trump).map(code).map_err(err)
}

fn rec_from_py(d: &Bound<'_, PyAny>) -> PyResult<sr::SigRec> {
    let d = d.cast::<PyDict>()?;
    let get = |k: &str| -> PyResult<Bound<'_, PyAny>> { d.get_item(k)?.ok_or_else(|| err(format!("record: missing {}", k))) };
    let played_d = get("played")?;
    let played_d = played_d.cast::<PyDict>()?;
    let mut played = Vec::new();
    for (k, v) in played_d.iter() {
        played.push((k.extract::<i64>()?, v.extract::<i32>()?));
    }
    Ok(sr::SigRec {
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

fn recs_from_py(l: &Bound<'_, PyAny>) -> PyResult<Vec<sr::SigRec>> {
    let l = l.cast::<PyList>()?;
    l.iter().map(|x| rec_from_py(&x)).collect()
}

#[pyfunction]
fn sr_read<'py>(py: Python<'py>, board: Bound<'py, PyAny>, seat: u8, declarer: u8, trump: Option<u8>) -> PyResult<Vec<Bound<'py, PyDict>>> {
    let b = board_from_wire(&board)?;
    let recs = sr::read(&b, seat, declarer, trump).map_err(err)?;
    let mut out = Vec::new();
    for r in recs {
        let d = PyDict::new(py);
        d.set_item("trick", r.trick)?;
        d.set_item("suit", r.suit)?;
        d.set_item("attitude", r.attitude)?;
        d.set_item("card52", r.card52)?;
        d.set_item("played", r.played.iter().cloned().collect::<BTreeMap<i64, i32>>())?;
        d.set_item("before", r.before)?;
        d.set_item("trump", r.trump)?;
        d.set_item("lead", r.lead)?;
        d.set_item("seen", r.seen)?;
        d.set_item("dummy_known", r.dummy_known)?;
        out.push(d);
    }
    Ok(out)
}
#[pyfunction]
fn sr_winner_pos(cs: Vec<i64>, trump: Option<u8>) -> PyResult<usize> {
    sr::winner_pos(&cards(&cs), trump).map_err(err)
}
#[pyfunction]
fn sr_could_win(rec: Bound<'_, PyAny>, in_suit: Vec<i32>) -> PyResult<bool> {
    let d = rec.cast::<PyDict>()?;
    let suit: i32 = d.get_item("suit")?.ok_or_else(|| err("suit".into()))?.extract()?;
    let trump: Option<i32> = d.get_item("trump")?.ok_or_else(|| err("trump".into()))?.extract()?;
    let before: Vec<i32> = d.get_item("before")?.ok_or_else(|| err("before".into()))?.extract()?;
    Ok(sr::could_win(suit, trump, &before, &in_suit))
}
#[pyfunction]
fn sr_convention_card(rec: Bound<'_, PyAny>, hand_at_trick: BTreeSet<i32>) -> PyResult<Option<i32>> {
    Ok(sr::convention_card(&rec_from_py(&rec)?, &hand_at_trick))
}
#[pyfunction]
fn sr_is_clear_spot(rec: Bound<'_, PyAny>, hand_at_trick: BTreeSet<i32>) -> PyResult<bool> {
    Ok(sr::is_clear_spot(&rec_from_py(&rec)?, &hand_at_trick))
}
#[pyfunction]
fn sr_hand_at(rec: Bound<'_, PyAny>, remaining: BTreeSet<i32>) -> PyResult<BTreeSet<i32>> {
    Ok(sr::hand_at(&rec_from_py(&rec)?, &remaining))
}
#[pyfunction]
fn sr_consistent(records: Bound<'_, PyAny>, remaining: BTreeSet<i32>) -> PyResult<bool> {
    Ok(sr::consistent(&recs_from_py(&records)?, &remaining))
}
#[pyfunction]
fn sr_mis_signals<'py>(py: Python<'py>, records: Bound<'py, PyAny>, actual_remaining: BTreeSet<i32>) -> PyResult<Vec<Bound<'py, PyDict>>> {
    let mut out = Vec::new();
    for (trick, suit, played, expected) in sr::mis_signals(&recs_from_py(&records)?, &actual_remaining) {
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
fn sr_readable_now(board: Bound<'_, PyAny>, seat: u8, trick: Vec<i64>, trump: Option<u8>) -> PyResult<bool> {
    let b = board_from_wire(&board)?;
    sr::readable_now(&b, seat, &cards(&trick), trump).map_err(err)
}

fn nm(s: &str) -> PyResult<df::Nm> {
    df::Nm::parse(s).map_err(err)
}
fn nms(v: &[String]) -> PyResult<Vec<df::Nm>> {
    v.iter().map(|s| nm(s)).collect()
}
fn ch(s: &str) -> PyResult<u8> {
    let b = s.as_bytes();
    if b.len() != 1 {
        return Err(err(format!("bad letter {:?}", s)));
    }
    Ok(b[0])
}
fn chs(s: &Option<String>) -> PyResult<Option<u8>> {
    match s {
        None => Ok(None),
        Some(x) => Ok(Some(ch(x)?)),
    }
}
fn nm_set(v: &[String]) -> PyResult<std::collections::HashSet<df::Nm>> {
    Ok(nms(v)?.into_iter().collect())
}

fn feat_from_py(d: &Bound<'_, PyAny>) -> PyResult<df::Feat> {
    let d = d.cast::<PyDict>()?;
    let get = |k: &str| -> PyResult<Bound<'_, PyAny>> { d.get_item(k)?.ok_or_else(|| err(format!("KeyError: {}", k))) };
    let opt = |k: &str| -> PyResult<Option<Bound<'_, PyAny>>> { Ok(d.get_item(k)?) };
    let mine: Vec<String> = get("mine")?.extract()?;
    let psuits: Vec<String> = get("psuits")?.extract()?;
    Ok(df::Feat {
        type_: get("type")?.extract()?,
        strain: get("strain")?.extract()?,
        pos: get("pos")?.extract()?,
        lrole: get("lrole")?.extract()?,
        pw: get("pw")?.extract()?,
        t1: get("t1")?.extract()?,
        tno: get("tno")?.extract()?,
        dummy_before: get("dummy_before")?.extract()?,
        trump_led: get("trump_led")?.extract()?,
        hon_led: get("hon_led")?.extract()?,
        dummy_after: get("dummy_after")?.extract()?,
        dummy_can_top: match opt("dummy_can_top")? {
            Some(x) => Some(x.extract()?),
            None => None,
        },
        n_classes: match opt("n_classes")? {
            Some(x) => Some(x.extract()?),
            None => None,
        },
        my_len: match opt("my_len")? {
            Some(x) => Some(x.extract()?),
            None => None,
        },
        avail: get("avail")?.extract()?,
        mine: nms(&mine)?,
        psuits: psuits.iter().map(|s| ch(s)).collect::<PyResult<_>>()?,
    })
}

fn feat_to_py<'py>(py: Python<'py>, f: &df::Feat) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("type", &f.type_)?;
    d.set_item("strain", &f.strain)?;
    d.set_item("pos", f.pos)?;
    d.set_item("lrole", &f.lrole)?;
    d.set_item("pw", f.pw)?;
    d.set_item("t1", f.t1)?;
    d.set_item("tno", f.tno)?;
    d.set_item("dummy_before", f.dummy_before)?;
    d.set_item("trump_led", f.trump_led)?;
    d.set_item("hon_led", f.hon_led)?;
    d.set_item("dummy_after", f.dummy_after)?;
    if let Some(x) = f.dummy_can_top {
        d.set_item("dummy_can_top", x)?;
    }
    if let Some(x) = f.n_classes {
        d.set_item("n_classes", x)?;
    }
    if let Some(x) = f.my_len {
        d.set_item("my_len", x)?;
    }
    d.set_item("avail", f.avail.clone())?;
    d.set_item("mine", f.mine.iter().map(|c| c.to_s()).collect::<Vec<_>>())?;
    d.set_item("psuits", f.psuits.iter().map(|&c| (c as char).to_string()).collect::<Vec<_>>())?;
    Ok(d)
}

fn kinds_from_py(d: &Bound<'_, PyAny>) -> PyResult<df::Kinds> {
    let m: HashMap<String, String> = d.extract()?;
    let mut out = HashMap::new();
    for (k, v) in m {
        out.insert(nm(&k)?, v);
    }
    Ok(out)
}

fn avg_from_py(d: &Bound<'_, PyAny>) -> PyResult<df::Avg> {
    let d = d.cast::<PyDict>()?;
    let mut out = Vec::new();
    for (k, v) in d.iter() {
        out.push((nm(&k.extract::<String>()?)?, v.extract::<f64>()?));
    }
    Ok(out)
}

fn kinds_to_py(k: &df::Kinds) -> HashMap<String, String> {
    k.iter().map(|(c, v)| (c.to_s(), v.clone())).collect()
}

#[pyfunction]
fn df_nxt(s: &str, k: i64) -> PyResult<String> {
    Ok((df::nxt(ch(s)?, k).map_err(err)? as char).to_string())
}
#[pyfunction]
fn df_rk(c: &str) -> PyResult<i64> {
    df::rk(nm(c)?).map_err(err)
}
#[pyfunction]
fn df_winner_idx(trick: Vec<String>, trump: Option<String>) -> PyResult<usize> {
    df::winner_idx(&nms(&trick)?, chs(&trump)?).map_err(err)
}
#[pyfunction]
fn df_beats(c: &str, w: &str, trump: Option<String>) -> PyResult<bool> {
    df::beats(nm(c)?, nm(w)?, chs(&trump)?).map_err(err)
}
#[pyfunction]
fn df_classes(cs: Vec<String>, suit: &str, mine_all: Vec<String>, gone: Vec<String>, cur: Vec<String>) -> PyResult<Vec<Vec<String>>> {
    let r = df::classes(&nms(&cs)?, ch(suit)?, &nm_set(&mine_all)?, &nm_set(&gone)?, &nm_set(&cur)?).map_err(err)?;
    Ok(r.into_iter().map(|g| g.into_iter().map(|c| c.to_s()).collect()).collect())
}
#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn df_analyse_core<'py>(
    py: Python<'py>,
    me: &str,
    decl: &str,
    trump: Option<String>,
    leader: &str,
    trick: Vec<String>,
    tricks: Vec<(String, Vec<String>)>,
    mine: Vec<String>,
    dum: Vec<String>,
) -> PyResult<(Bound<'py, PyDict>, HashMap<String, String>)> {
    let tk: Vec<(u8, Vec<df::Nm>)> = tricks.iter().map(|(l, cs)| Ok((ch(l)?, nms(cs)?))).collect::<PyResult<_>>()?;
    let (f, k) = df::analyse_core(ch(me)?, ch(decl)?, chs(&trump)?, ch(leader)?, &nms(&trick)?, &tk, &nms(&mine)?, &nms(&dum)?).map_err(err)?;
    Ok((feat_to_py(py, &f)?, kinds_to_py(&k)))
}
#[pyfunction]
fn df_keys(f: Bound<'_, PyAny>) -> PyResult<Vec<String>> {
    df::keys(&feat_from_py(&f)?).map_err(err)
}
#[pyfunction]
fn df_name(c: i64) -> String {
    df::name_of(Card::from_code52(c as u8)).to_s()
}
#[pyfunction]
fn df_analyse_board<'py>(py: Python<'py>, board: Bound<'py, PyAny>, seat: u8, trick: Vec<i64>) -> PyResult<(Bound<'py, PyDict>, HashMap<String, String>)> {
    let b = board_from_wire(&board)?;
    let (f, k) = df::analyse_board(&b, seat, &cards(&trick)).map_err(err)?;
    Ok((feat_to_py(py, &f)?, kinds_to_py(&k)))
}

macro_rules! df_rule {
    ($pyname:ident, $rust:path) => {
        #[pyfunction]
        fn $pyname(f: Bound<'_, PyAny>, kinds: Bound<'_, PyAny>, avg: Bound<'_, PyAny>, pick: &str) -> PyResult<Option<String>> {
            let r = $rust(&feat_from_py(&f)?, &kinds_from_py(&kinds)?, &avg_from_py(&avg)?, nm(pick)?).map_err(err)?;
            Ok(r.map(|c| c.to_s()))
        }
    };
}
df_rule!(df_tie_beat, df::tie_beat);
df_rule!(df_third_tie, df::third_tie);
df_rule!(df_fourth_tie, df::fourth_tie);
df_rule!(df_keep_psuit, df::keep_psuit);
df_rule!(df_parity_suit, df::parity_suit);

#[pyfunction]
fn df_beats_now(k: &str) -> bool {
    df::beats_now(k)
}
#[pyfunction]
fn df_disc_margin() -> f64 {
    df::disc_margin()
}
#[pyfunction]
fn df_any_on() -> bool {
    df::any_on()
}
#[pyfunction]
fn df_set_rule_enabled(name: &str, on: bool) -> PyResult<()> {
    df::set_rule_enabled(name, on).map_err(err)
}
#[pyfunction]
fn df_enabled() -> Vec<(String, bool)> {
    df::RULES.iter().map(|r| (r.0.to_string(), df::is_rule_enabled(r.0))).collect()
}
#[pyfunction]
fn df_apply_rules(f: Bound<'_, PyAny>, kinds: Bound<'_, PyAny>, avg: Bound<'_, PyAny>, pick: &str, names: Option<Vec<String>>) -> PyResult<Option<(String, String)>> {
    let r = df::apply_rules(&feat_from_py(&f)?, &kinds_from_py(&kinds)?, &avg_from_py(&avg)?, nm(pick)?, names.as_deref()).map_err(err)?;
    Ok(r.map(|(c, n)| (c.to_s(), n.to_string())))
}
#[pyfunction]
fn df_rule_pick(board: Bound<'_, PyAny>, seat: u8, trick: Vec<i64>, avg: Vec<(u8, f64)>, pick: i64, only: Option<String>) -> PyResult<Option<(u32, String)>> {
    let b = board_from_wire(&board)?;
    let r = df::rule_pick(&b, seat, &cards(&trick), &avg, Card::from_code52(pick as u8), only.as_deref()).map_err(err)?;
    Ok(r.map(|(c, n)| (c as u32, n.to_string())))
}

fn ctx_from_py(d: &Bound<'_, PyAny>) -> PyResult<di::LeadCtx> {
    let d = d.cast::<PyDict>()?;
    let get = |k: &str| -> PyResult<Bound<'_, PyAny>> { d.get_item(k)?.ok_or_else(|| err(format!("KeyError: {}", k))) };
    Ok(di::LeadCtx {
        nt: get("nt")?.extract()?,
        trump: get("trump")?.extract()?,
        p_suits: get("p_suits")?.extract::<BTreeSet<i64>>()?.into_iter().collect(),
        me_suits: get("me_suits")?.extract::<BTreeSet<i64>>()?.into_iter().collect(),
        decl_suits: get("decl_suits")?.extract::<BTreeSet<i64>>()?.into_iter().collect(),
        dummy_suits: get("dummy_suits")?.extract::<BTreeSet<i64>>()?.into_iter().collect(),
    })
}

fn ctx_to_py<'py>(py: Python<'py>, c: &di::LeadCtx) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("nt", c.nt)?;
    d.set_item("trump", c.trump)?;
    d.set_item("p_suits", c.p_suits.iter().cloned().collect::<BTreeSet<i64>>())?;
    d.set_item("me_suits", c.me_suits.iter().cloned().collect::<BTreeSet<i64>>())?;
    d.set_item("decl_suits", c.decl_suits.iter().cloned().collect::<BTreeSet<i64>>())?;
    d.set_item("dummy_suits", c.dummy_suits.iter().cloned().collect::<BTreeSet<i64>>())?;
    Ok(d)
}

fn pub_from_py(d: &Bound<'_, PyAny>) -> PyResult<di::PubInfo> {
    let d = d.cast::<PyDict>()?;
    let get = |k: &str| -> PyResult<Bound<'_, PyAny>> { d.get_item(k)?.ok_or_else(|| err(format!("KeyError: {}", k))) };
    Ok(di::PubInfo {
        pl_suits: get("pl_suits")?.extract::<BTreeSet<i64>>()?.into_iter().collect(),
        dummy_len: get("dummy_len")?.extract()?,
        opp_suits: get("opp_suits")?.extract::<BTreeSet<i64>>()?.into_iter().collect(),
    })
}

fn model_or_err() -> PyResult<&'static di::Model> {
    di::model().ok_or_else(|| err("'NoneType' object has no attribute".into()))
}

#[pyfunction]
fn di_model_info() -> (bool, HashMap<String, usize>, HashMap<String, f64>, Option<Vec<f64>>) {
    match di::model() {
        None => (false, HashMap::new(), HashMap::new(), None),
        Some(m) => {
            let mut w = HashMap::new();
            for (k, v) in [("lead_suit", &m.lead_suit), ("lead_card", &m.lead_card), ("follow", &m.follow), ("discard", &m.discard)] {
                if let Some(x) = v {
                    w.insert(k.to_string(), x.len());
                }
            }
            (true, w, m.alpha.clone(), m.lead_miss.clone())
        }
    }
}
#[pyfunction]
fn di_available() -> bool {
    di::available()
}
#[pyfunction]
fn di_model_file() -> String {
    di::model_file().to_string_lossy().to_string()
}
#[pyfunction]
fn di_lead_suit_feats(ranks: Vec<i64>, ctx: Bound<'_, PyAny>, s: i64) -> PyResult<Vec<f64>> {
    di::lead_suit_feats(&ranks, &ctx_from_py(&ctx)?, s).map_err(err)
}
#[pyfunction]
fn di_seq_flags(ranks_desc: Vec<i64>, i: usize, gone: Vec<i64>) -> PyResult<(bool, bool)> {
    di::seq_flags(&ranks_desc, i, &gone).map_err(err)
}
#[pyfunction]
fn di_lead_card_feats(ranks_desc: Vec<i64>, i: usize, nt: bool, partners_suit: bool) -> PyResult<Vec<f64>> {
    di::lead_card_feats(&ranks_desc, i, nt, partners_suit).map_err(err)
}
#[pyfunction]
fn di_lead_context<'py>(py: Python<'py>, board: Bound<'py, PyAny>, leader: u8) -> PyResult<Bound<'py, PyDict>> {
    let b = board_from_wire(&board)?;
    ctx_to_py(py, &di::lead_context(&b, leader).map_err(err)?)
}
#[pyfunction]
fn di_beats(a: i64, b: i64, trump: Option<i64>) -> bool {
    di::beats(a, b, trump)
}
#[pyfunction]
fn di_win_idx(cs: Vec<i64>, trump: Option<i64>) -> usize {
    di::win_idx(&cs, trump)
}
#[pyfunction]
fn di_follow_ctx(pos: i64, first_in_suit: bool, n: i64, trump_follow: bool) -> i64 {
    di::follow_ctx(pos, first_in_suit, n, trump_follow)
}
#[pyfunction]
fn di_follow_feats(hold: Vec<i64>, trick: Vec<i64>, trump: Option<i64>, ctx: i64, gone: Vec<i64>) -> PyResult<Vec<(i64, Vec<f64>)>> {
    di::follow_feats(&hold, &trick, trump, ctx, &gone.into_iter().collect()).map_err(err)
}
#[pyfunction]
fn di_discard_feats(hand: Vec<i64>, trick: Vec<i64>, trump: Option<i64>, nt: bool, pubi: Bound<'_, PyAny>) -> PyResult<Vec<(i64, Vec<f64>)>> {
    di::discard_feats(&hand, &trick, trump, nt, &pub_from_py(&pubi)?).map_err(err)
}
#[pyfunction]
fn di_lead_logp(hand: Vec<i64>, lead: i64, ctx: Bound<'_, PyAny>) -> PyResult<f64> {
    model_or_err()?.lead_logp(&hand, lead, &ctx_from_py(&ctx)?).map_err(err)
}
#[pyfunction]
fn di_follow_logp(hold: Vec<i64>, card: i64, trick: Vec<i64>, trump: Option<i64>, ctx: i64, gone: Vec<i64>) -> PyResult<f64> {
    model_or_err()?.follow_logp(&hold, card, &trick, trump, ctx, &gone.into_iter().collect()).map_err(err)
}
#[pyfunction]
fn di_discard_logp(hand: Vec<i64>, card: i64, trick: Vec<i64>, trump: Option<i64>, nt: bool, pubi: Bound<'_, PyAny>) -> PyResult<f64> {
    model_or_err()?.discard_logp(&hand, card, &trick, trump, nt, &pub_from_py(&pubi)?).map_err(err)
}
#[pyfunction]
fn di_play_events<'py>(py: Python<'py>, tricks: Vec<(i64, Vec<i64>)>, hidden: Vec<i64>, trump: Option<i64>, dummy_orig: Vec<i64>, opp_suits: Vec<i64>) -> PyResult<Vec<Bound<'py, PyAny>>> {
    let ev = di::play_events(&tricks, &hidden, trump, &dummy_orig, &opp_suits);
    let mut out: Vec<Bound<'py, PyAny>> = Vec::new();
    for e in ev {
        let info: Bound<'py, PyAny> = match &e.info {
            di::Info::Follow(p, f) => (*p, *f).into_pyobject(py)?.into_any(),
            di::Info::Discard(p) => {
                let d = PyDict::new(py);
                d.set_item("pl_suits", p.pl_suits.clone())?;
                d.set_item("dummy_len", p.dummy_len.clone())?;
                d.set_item("opp_suits", p.opp_suits.clone())?;
                d.into_any()
            }
        };
        let gone: Vec<i64> = e.gone.iter().cloned().collect();
        out.push((e.who, e.kind.to_string(), e.card, e.trick.clone(), info, e.k, gone).into_pyobject(py)?.into_any());
    }
    Ok(out)
}
#[pyfunction]
fn di_plays_of(tricks: Vec<(i64, Vec<i64>)>, seat: i64) -> Vec<i64> {
    di::plays_of(&tricks, seat)
}
#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn di_events_logp(tricks: Vec<(i64, Vec<i64>)>, hidden: Vec<i64>, trump: Option<i64>, dummy_orig: Vec<i64>, opp_suits: Vec<i64>, remaining: HashMap<i64, Vec<i64>>, plays: HashMap<i64, Vec<i64>>, nt: bool) -> PyResult<f64> {
    let m = model_or_err()?;
    let ev = di::play_events(&tricks, &hidden, trump, &dummy_orig, &opp_suits);
    let rem: HashMap<i64, BTreeSet<i64>> = remaining.into_iter().map(|(k, v)| (k, v.into_iter().collect())).collect();
    di::events_logp(m, &ev, &rem, &plays, trump, nt).map_err(err)
}
#[pyfunction]
fn di_neumaier_sum(xs: Vec<f64>) -> f64 {
    di::neumaier_sum(&xs)
}

type PlayIn = (u8, i64, Option<bool>);
type TricksIn = Vec<(u8, Vec<i64>)>;

#[pyfunction]
fn pb_plays_so_far(board: Bound<'_, PyAny>, trick: Option<Vec<i64>>, seat: Option<u8>) -> PyResult<Vec<(u8, i64, Option<bool>)>> {
    let b = board_from_wire(&board)?;
    let t = trick.map(|t| cards(&t));
    pb::plays_so_far(&b, t.as_deref(), seat).map_err(err)
}
#[pyfunction]
fn pb_equivalents(card: i64, holding: Vec<i64>, gone: Vec<i64>) -> i64 {
    pb::equivalents(card, &holding.into_iter().collect(), &gone.into_iter().collect())
}
#[pyfunction]
fn pb_restricted_choice(plays: Vec<PlayIn>, seat: u8, remaining: Vec<i64>) -> (f64, Vec<(i64, i64)>) {
    pb::restricted_choice(&plays, seat, &remaining.into_iter().collect())
}
#[pyfunction]
fn pb_honour_discard(plays: Vec<PlayIn>, seat: u8, remaining: Vec<i64>) -> (f64, Vec<(i64, i64)>) {
    pb::honour_discard(&plays, seat, &remaining.into_iter().collect())
}
#[pyfunction]
fn pb_last_play_note(plays: Vec<PlayIn>, hidden: Vec<u8>) -> Option<String> {
    pb::last_play_note(&plays, &hidden)
}
#[pyfunction]
fn pb_lead_factor(board: Bound<'_, PyAny>, leader_original: Vec<i64>, misses: Option<(f64, f64)>) -> PyResult<f64> {
    let b = board_from_wire(&board)?;
    Ok(pb::lead_factor(&b, &leader_original.into_iter().collect(), misses))
}
#[pyfunction]
fn pb_tricks_so_far(board: Bound<'_, PyAny>, trick: Option<Vec<i64>>, seat: Option<u8>) -> PyResult<Vec<(u8, Vec<i64>)>> {
    let b = board_from_wire(&board)?;
    let t = trick.map(|t| cards(&t));
    pb::tricks_so_far(&b, t.as_deref(), seat).map_err(err)
}
#[pyfunction]
fn pb_beats(a: i64, b: i64, trump: Option<i64>) -> bool {
    pb::beats(a, b, trump)
}
#[pyfunction]
fn pb_winner_idx(cs: Vec<i64>, trump: Option<i64>) -> usize {
    pb::winner_idx(&cs, trump)
}
#[pyfunction]
fn pb_third_hand_low(tricks: TricksIn, seat: u8, remaining: Vec<i64>, trump: Option<i64>) -> (f64, Vec<(i64, i64)>) {
    pb::third_hand_low(&tricks, seat, &remaining.into_iter().collect(), trump)
}
#[pyfunction]
fn pb_fourth_hand_wins(tricks: TricksIn, seat: u8, remaining: Vec<i64>, trump: Option<i64>) -> (f64, Vec<(i64, i64)>) {
    pb::fourth_hand_wins(&tricks, seat, &remaining.into_iter().collect(), trump)
}
#[pyfunction]
fn pb_readings(board: Bound<'_, PyAny>, hidden: Vec<u8>, last: usize) -> PyResult<Vec<String>> {
    let b = board_from_wire(&board)?;
    pb::readings(&b, &hidden, last).map_err(err)
}
#[pyfunction]
fn pb_consts() -> (f64, f64, f64) {
    (*pb::HONOUR_DISCARD_MISS, *pb::THIRD_LOW_MISS, *pb::FOURTH_WIN_MISS)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    macro_rules! add {
        ($($f:ident),* $(,)?) => { $( m.add_function(wrap_pyfunction!($f, m)?)?; )* };
    }
    add!(
        nl_suit_cards, nl_suit_token_string, nl_partner_suits, nl_opp_suits, nl_declarer_suits, nl_bid_suits_by_seat, nl_pick_card_from_suit,
        nl_fourth_best, nl_score_suit_for_lead, nl_select_opening_lead,
        sg_set_convention, sg_is_udca, sg_set_enabled, sg_is_enabled, sg_flags, sg_lowest_card, sg_winner_seat, sg_hl, sg_like_suit,
        sg_discard_signal, sg_attitude_like, sg_count_wanted, sg_hidden_ak, sg_choose_signal_card,
        sr_read, sr_winner_pos, sr_could_win, sr_convention_card, sr_is_clear_spot, sr_hand_at, sr_consistent, sr_mis_signals, sr_readable_now,
        df_nxt, df_rk, df_winner_idx, df_beats, df_classes, df_analyse_core, df_keys, df_name, df_analyse_board, df_tie_beat, df_third_tie,
        df_fourth_tie, df_keep_psuit, df_parity_suit, df_beats_now, df_disc_margin, df_any_on, df_set_rule_enabled, df_enabled, df_apply_rules,
        df_rule_pick,
        di_model_info, di_available, di_model_file, di_lead_suit_feats, di_seq_flags, di_lead_card_feats, di_lead_context, di_beats, di_win_idx,
        di_follow_ctx, di_follow_feats, di_discard_feats, di_lead_logp, di_follow_logp, di_discard_logp, di_play_events, di_plays_of,
        di_events_logp, di_neumaier_sum,
        pb_plays_so_far, pb_equivalents, pb_restricted_choice, pb_honour_discard, pb_last_play_note, pb_lead_factor, pb_tricks_so_far, pb_beats,
        pb_winner_idx, pb_third_hand_low, pb_fourth_hand_wins, pb_readings, pb_consts
    );
    let _ = std::marker::PhantomData::<Seat>;
    Ok(())
}
