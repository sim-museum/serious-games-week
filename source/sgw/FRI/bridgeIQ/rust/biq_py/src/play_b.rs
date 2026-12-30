// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::wire::board_from_wire;
use biq_core::models::{Card, Hand, Trick};
use biq_core::play::{cardplay_plan as cp, cardplay_planner as cpl, dd_cards as ddc, declarer_plan as dp, def_onlead as ol};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PySet};

fn cards(v: Vec<u8>) -> Vec<Card> {
    v.into_iter().map(Card::from_code52).collect()
}
fn code(c: Option<Card>) -> Option<u8> {
    c.map(|c| c.code52())
}
fn mask_list(m: u16) -> Vec<u8> {
    (0..13u8).filter(|r| m & (1 << r) != 0).collect()
}

#[pyfunction]
fn cpl_ranks_in_hand(board: Bound<'_, PyAny>, seat: u8, suit: u8) -> PyResult<Vec<u8>> {
    let b = board_from_wire(&board)?;
    Ok(mask_list(cpl::ranks_in_hand(cpl::hand_of(&b, seat), suit)))
}
#[pyfunction]
fn cpl_played_ranks_in_suit(board: Bound<'_, PyAny>, cur: Vec<u8>, suit: u8) -> PyResult<Vec<u8>> {
    let b = board_from_wire(&board)?;
    Ok(mask_list(cpl::played_ranks_in_suit(&b, &cards(cur), suit)))
}
#[pyfunction]
fn cpl_opponent_could_hold(rank: u8, suit: u8, board: Bound<'_, PyAny>, seat: u8, cur: Vec<u8>, declarer: u8) -> PyResult<bool> {
    let b = board_from_wire(&board)?;
    Ok(cpl::opponent_could_hold(rank, suit, &b, seat, &cards(cur), declarer))
}
#[pyfunction]
fn cpl_is_boss_card(card: u8, board: Bound<'_, PyAny>, seat: u8, cur: Vec<u8>, declarer: u8) -> PyResult<bool> {
    let b = board_from_wire(&board)?;
    Ok(cpl::is_boss_card(Card::from_code52(card), &b, seat, &cards(cur), declarer))
}
#[pyfunction]
fn cpl_own_side_ranks_in_suit(board: Bound<'_, PyAny>, seat: u8, declarer: u8, suit: u8) -> PyResult<Vec<u8>> {
    let b = board_from_wire(&board)?;
    Ok(cpl::own_side_ranks_in_suit(&b, seat, declarer, suit))
}
#[pyfunction]
fn cpl_is_top_of_holding(card: u8, board: Bound<'_, PyAny>, seat: u8, declarer: u8) -> PyResult<bool> {
    let b = board_from_wire(&board)?;
    Ok(cpl::is_top_of_holding(Card::from_code52(card), &b, seat, declarer))
}
#[pyfunction]
fn cpl_should_protect_from_discard(card: u8, board: Bound<'_, PyAny>, seat: u8, cur: Vec<u8>, declarer: u8) -> PyResult<bool> {
    let b = board_from_wire(&board)?;
    Ok(cpl::should_protect_from_discard(Card::from_code52(card), &b, seat, &cards(cur), declarer))
}
#[pyfunction]
fn cpl_filter_safe_discards(candidates: Vec<u8>, board: Bound<'_, PyAny>, seat: u8, cur: Vec<u8>, declarer: u8) -> PyResult<Vec<u8>> {
    let b = board_from_wire(&board)?;
    Ok(cpl::filter_safe_discards(&cards(candidates), &b, seat, &cards(cur), declarer).iter().map(|c| c.code52()).collect())
}

#[pyfunction]
#[pyo3(signature = (board, seat, declarer, trump=None))]
fn dp_plan_lead(board: Bound<'_, PyAny>, seat: u8, declarer: u8, trump: Option<u8>) -> PyResult<Option<u8>> {
    let b = board_from_wire(&board)?;
    Ok(code(dp::plan_lead(&b, seat, declarer, trump)))
}

type CfgT = (bool, bool, bool, bool, bool, bool, bool, bool, bool, bool, bool, bool);

fn cfg_to_tuple(c: cp::PlannerConfig) -> CfgT {
    (
        c.phase_1_trump_lead,
        c.phase_2_defender_follow,
        c.phase_3_opening_lead,
        c.phase_4d_defender_cover,
        c.phase_5_cash_short,
        c.phase_7_8_plan_unblock,
        c.phase_9_length_dev,
        c.phase_11_return_partner,
        c.phase_13_4th_best,
        c.phase_15_extended_cover,
        c.phase_23_entries,
        c.phase_25_k_loc_finesse,
    )
}

#[pyfunction]
fn cp_set_planner_config(t: CfgT) {
    cp::set_planner_config(cp::PlannerConfig {
        phase_1_trump_lead: t.0,
        phase_2_defender_follow: t.1,
        phase_3_opening_lead: t.2,
        phase_4d_defender_cover: t.3,
        phase_5_cash_short: t.4,
        phase_7_8_plan_unblock: t.5,
        phase_9_length_dev: t.6,
        phase_11_return_partner: t.7,
        phase_13_4th_best: t.8,
        phase_15_extended_cover: t.9,
        phase_23_entries: t.10,
        phase_25_k_loc_finesse: t.11,
    });
}
#[pyfunction]
fn cp_get_planner_config() -> CfgT {
    cfg_to_tuple(cp::get_planner_config())
}

#[pyfunction]
fn cp_played_trump_ranks(board: Bound<'_, PyAny>, trump: u8, cur: Vec<u8>) -> PyResult<Vec<u8>> {
    let b = board_from_wire(&board)?;
    Ok(mask_list(cp::played_trump_ranks(&b, trump, &cards(cur))))
}
#[pyfunction]
fn cp_trump_cards_sorted_high(board: Bound<'_, PyAny>, seat: u8, trump: u8) -> PyResult<Vec<u8>> {
    let b = board_from_wire(&board)?;
    Ok(cp::trump_cards_sorted_high(&b, seat, trump).iter().map(|c| c.code52()).collect())
}
#[pyfunction]
fn cp_highest_outstanding_opp_trump(board: Bound<'_, PyAny>, seat: u8, declarer: u8, trump: u8, cur: Vec<u8>) -> PyResult<Option<u8>> {
    let b = board_from_wire(&board)?;
    Ok(cp::highest_outstanding_opp_trump(&b, seat, declarer, trump, &cards(cur)))
}
#[pyfunction]
fn cp_opponent_trump_count(board: Bound<'_, PyAny>, declarer: u8, trump: u8, cur: Vec<u8>) -> PyResult<i32> {
    let b = board_from_wire(&board)?;
    Ok(cp::opponent_trump_count(&b, declarer, trump, &cards(cur)))
}
#[pyfunction]
fn cp_planned_lead(board: Bound<'_, PyAny>, seat: u8, cur: Vec<u8>) -> PyResult<Option<u8>> {
    let b = board_from_wire(&board)?;
    Ok(code(cp::planned_lead(&b, seat, &cards(cur))))
}
#[pyfunction]
fn cp_card_beats(candidate: u8, winner: u8, lead_suit: u8, trump: Option<u8>) -> bool {
    cp::card_beats(Card::from_code52(candidate), Card::from_code52(winner), lead_suit, trump)
}
#[pyfunction]
fn cp_winning_index(trick: Vec<u8>, trump: Option<u8>) -> usize {
    cp::winning_index(&cards(trick), trump)
}
#[pyfunction]
fn cp_max_opp_rank_in_suit(suit: u8, board: Bound<'_, PyAny>, seat: u8, cur: Vec<u8>, declarer: u8) -> PyResult<Option<u8>> {
    let b = board_from_wire(&board)?;
    Ok(cp::max_opp_rank_in_suit(suit, &b, seat, &cards(cur), declarer))
}
#[pyfunction]
fn cp_partner_safe(partner_card: u8, board: Bound<'_, PyAny>, seat: u8, declarer: u8, cur: Vec<u8>, trump: Option<u8>) -> PyResult<bool> {
    let b = board_from_wire(&board)?;
    Ok(cp::partner_safe(Card::from_code52(partner_card), &b, seat, declarer, &cards(cur), trump))
}
#[pyfunction]
fn cp_cover_honor_with_next(my_in_suit: Vec<u8>, lead_card: u8) -> Option<u8> {
    code(cp::cover_honor_with_next(&cards(my_in_suit), Card::from_code52(lead_card)))
}
#[pyfunction]
fn cp_unblock_card(my_in_suit: Vec<u8>, winning_card: u8, board: Bound<'_, PyAny>, seat: u8, declarer: u8) -> PyResult<Option<u8>> {
    let b = board_from_wire(&board)?;
    Ok(code(cp::unblock_card(&cards(my_in_suit), Card::from_code52(winning_card), &b, seat, declarer)))
}
#[pyfunction]
fn cp_planned_follow(board: Bound<'_, PyAny>, seat: u8, cur: Vec<u8>) -> PyResult<Option<u8>> {
    let b = board_from_wire(&board)?;
    Ok(code(cp::planned_follow(&b, seat, &cards(cur))))
}
#[pyfunction]
fn cp_three_card_sequence_top(cs: Vec<u8>) -> Option<u8> {
    code(cp::three_card_sequence_top(&cards(cs)))
}
#[pyfunction]
fn cp_partner_bid_suit(board: Bound<'_, PyAny>, seat: u8) -> PyResult<Option<u8>> {
    let b = board_from_wire(&board)?;
    Ok(cp::partner_bid_suit(&b, seat))
}
#[pyfunction]
fn cp_count_top_winners(combined_ranks: Vec<u8>, played_ranks: Option<Vec<u8>>) -> i32 {
    let m = |v: &Vec<u8>| v.iter().fold(0u16, |a, r| a | (1 << r));
    cp::count_top_winners(m(&combined_ranks), played_ranks.as_ref().map(m))
}

fn plan_dict<'py>(py: Python<'py>, p: &cp::DeclarerPlan) -> PyResult<Bound<'py, PyDict>> {
    let out = PyDict::new(py);
    out.set_item("target_tricks", p.target_tricks)?;
    out.set_item("total_winners", p.total_winners)?;
    out.set_item("deficit", p.deficit)?;
    let per = PyDict::new(py);
    for s in p.per_suit.iter() {
        per.set_item(s.suit, (s.declarer_count, s.dummy_count, s.own_count, s.opp_count, s.top_winners, s.length_winners, s.expected_winners, s.entries_declarer, s.entries_dummy))?;
    }
    out.set_item("per_suit", per)?;
    Ok(out)
}
#[pyfunction]
fn cp_build_declarer_plan<'py>(py: Python<'py>, board: Bound<'py, PyAny>, declarer: u8) -> PyResult<Option<Bound<'py, PyDict>>> {
    let b = board_from_wire(&board)?;
    match cp::build_declarer_plan(&b, declarer) {
        None => Ok(None),
        Some(p) => Ok(Some(plan_dict(py, &p)?)),
    }
}
#[pyfunction]
fn cp_plan_aware_unblock(board: Bound<'_, PyAny>, seat: u8, declarer: u8, winning_card: u8, my_in_suit: Vec<u8>) -> PyResult<Option<u8>> {
    let b = board_from_wire(&board)?;
    Ok(code(cp::plan_aware_unblock(&b, seat, declarer, Card::from_code52(winning_card), &cards(my_in_suit))))
}
#[pyfunction]
fn cp_opp_who_bid_suit(board: Bound<'_, PyAny>, suit: u8, declarer: u8) -> PyResult<Option<u8>> {
    let b = board_from_wire(&board)?;
    Ok(cp::opp_who_bid_suit(&b, suit, declarer))
}
#[pyfunction]
fn cp_infer_k_with_rho(board: Bound<'_, PyAny>, suit: u8, declarer: u8) -> PyResult<bool> {
    let b = board_from_wire(&board)?;
    Ok(cp::infer_k_with_rho(&b, suit, declarer))
}

macro_rules! lead_fn {
    ($py:ident, $rs:path) => {
        #[pyfunction]
        fn $py(board: Bound<'_, PyAny>, seat: u8) -> PyResult<Option<u8>> {
            let b = board_from_wire(&board)?;
            Ok(code($rs(&b, seat)))
        }
    };
}
lead_fn!(cp_planned_lead_cash_short_side, cp::planned_lead_cash_short_side);
lead_fn!(cp_planned_lead_finesse, cp::planned_lead_finesse);
lead_fn!(cp_planned_lead_develop_length, cp::planned_lead_develop_length);
lead_fn!(cp_planned_lead_toward_partner_trump, cp::planned_lead_toward_partner_trump);
lead_fn!(cp_planned_lead_trump_disrupt, cp::planned_lead_trump_disrupt);
lead_fn!(cp_planned_lead_partner_bid_suit, cp::planned_lead_partner_bid_suit);
lead_fn!(cp_planned_lead_defender_continuation, cp::planned_lead_defender_continuation);
lead_fn!(cp_planned_lead_toward_strength, cp::planned_lead_toward_strength);
lead_fn!(cp_planned_lead_return_partner_suit, cp::planned_lead_return_partner_suit);
lead_fn!(cp_planned_opening_lead, cp::planned_opening_lead);

#[pyfunction]
fn cp_planned_card(board: Bound<'_, PyAny>, seat: u8, cur: Vec<u8>) -> PyResult<Option<u8>> {
    let b = board_from_wire(&board)?;
    Ok(code(cp::planned_card(&b, seat, &cards(cur))))
}

type TricksIn = Vec<(char, Vec<String>)>;

fn set_of<'py, T: IntoPyObject<'py> + Clone>(py: Python<'py>, it: impl IntoIterator<Item = T>) -> PyResult<Bound<'py, PySet>> {
    PySet::new(py, it.into_iter().collect::<Vec<_>>())
}

fn view_dict<'py>(py: Python<'py>, v: &ol::View) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("level", v.level)?;
    d.set_item("trump", v.trump.map(|c| c.to_string()))?;
    d.set_item("decl", v.decl.to_string())?;
    d.set_item("dummy", v.dummy.to_string())?;
    d.set_item("me", v.me.to_string())?;
    d.set_item("partner", v.partner.to_string())?;
    d.set_item("mine", v.mine.clone())?;
    d.set_item("dummy_cards", v.dummy_cards.clone())?;
    d.set_item("tricks", v.tricks.iter().map(|(l, cs)| (l.to_string(), cs.clone())).collect::<Vec<_>>())?;
    d.set_item("plays", v.plays.iter().map(|(t, k, s, c, l)| (*t, *k, s.to_string(), c.clone(), l.to_string())).collect::<Vec<_>>())?;
    d.set_item("played", set_of(py, v.played.iter().cloned())?)?;
    let so = PyDict::new(py);
    for s in "NESW".chars() {
        so.set_item(s.to_string(), set_of(py, v.shown_out[&s].iter().map(|c| c.to_string()))?)?;
    }
    d.set_item("shown_out", so)?;
    d.set_item("def_tricks", v.def_tricks)?;
    d.set_item("need", v.need)?;
    d.set_item("tno", v.tno)?;
    Ok(d)
}

fn view_in(me: char, decl: char, level: i64, trump: Option<char>, mine: &[String], dummy_cards: &[String], tricks: &TricksIn) -> ol::View {
    ol::make_view(me, decl, level, trump, mine, dummy_cards, tricks)
}

#[pyfunction]
fn ol_nxt(s: char, k: i64) -> String {
    ol::nxt(s, k).to_string()
}
#[pyfunction]
fn ol_winner(leader: char, cs: Vec<String>, trump: Option<char>) -> String {
    ol::winner(leader, &cs, trump).to_string()
}
#[pyfunction]
fn ol_suit_of(cs: Vec<String>, su: char) -> Vec<String> {
    ol::suit_of(&cs, su)
}
#[pyfunction]
fn ol_make_view<'py>(py: Python<'py>, me: char, decl: char, level: i64, trump: Option<char>, mine: Vec<String>, dummy_cards: Vec<String>, tricks: TricksIn) -> PyResult<Bound<'py, PyDict>> {
    view_dict(py, &view_in(me, decl, level, trump, &mine, &dummy_cards, &tricks))
}
#[pyfunction]
fn ol_view_from_board<'py>(py: Python<'py>, board: Bound<'py, PyAny>, seat: u8, declarer: u8, trump_suit: Option<u8>) -> PyResult<Option<Bound<'py, PyDict>>> {
    let b = board_from_wire(&board)?;
    match ol::view_from_board(&b, seat, declarer, trump_suit) {
        None => Ok(None),
        Some(v) => Ok(Some(view_dict(py, &v)?)),
    }
}
#[pyfunction]
fn ol_is_master(me: char, decl: char, level: i64, trump: Option<char>, mine: Vec<String>, dummy_cards: Vec<String>, tricks: TricksIn, card: &str) -> bool {
    ol::is_master(&view_in(me, decl, level, trump, &mine, &dummy_cards, &tricks), card)
}
#[pyfunction]
fn ol_sure_winners(me: char, decl: char, level: i64, trump: Option<char>, mine: Vec<String>, dummy_cards: Vec<String>, tricks: TricksIn) -> i64 {
    ol::sure_winners(&view_in(me, decl, level, trump, &mine, &dummy_cards, &tricks))
}

fn sit_dict<'py>(py: Python<'py>, s: &ol::Situation) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("nt", s.nt)?;
    d.set_item("seatrel", s.seatrel)?;
    d.set_item("prev_by", s.prev_by)?;
    d.set_item("prev_suit", s.prev_suit.to_string())?;
    d.set_item("op_by", s.op_by)?;
    d.set_item("op_suit", s.op_suit.to_string())?;
    d.set_item("tno", s.tno)?;
    d.set_item("need", s.need)?;
    d.set_item("sure", s.sure)?;
    d.set_item("cashout", s.cashout)?;
    d.set_item("have_same", s.have_same)?;
    d.set_item("same_len", s.same_len)?;
    d.set_item("same_master", s.same_master)?;
    d.set_item("dummy_same", s.dummy_same)?;
    d.set_item("decl_out_same", s.decl_out_same)?;
    d.set_item("dummy_trumps", s.dummy_trumps)?;
    d.set_item("my_trumps", s.my_trumps)?;
    let lb = PyDict::new(py);
    for (k, v) in &s.led_by {
        lb.set_item(k.to_string(), set_of(py, v.iter().map(|c| c.to_string()))?)?;
    }
    d.set_item("led_by", lb)?;
    Ok(d)
}
#[pyfunction]
fn ol_situation<'py>(py: Python<'py>, me: char, decl: char, level: i64, trump: Option<char>, mine: Vec<String>, dummy_cards: Vec<String>, tricks: TricksIn) -> PyResult<Bound<'py, PyDict>> {
    sit_dict(py, &ol::situation(&view_in(me, decl, level, trump, &mine, &dummy_cards, &tricks)))
}
#[pyfunction]
fn ol_card_kind<'py>(py: Python<'py>, me: char, decl: char, level: i64, trump: Option<char>, mine: Vec<String>, dummy_cards: Vec<String>, tricks: TricksIn, card: &str) -> PyResult<Bound<'py, PyDict>> {
    let v = view_in(me, decl, level, trump, &mine, &dummy_cards, &tricks);
    let k = ol::card_kind(&v, &ol::situation(&v), card);
    let d = PyDict::new(py);
    d.set_item("suit", k.suit)?;
    d.set_item("lvl", k.lvl)?;
    d.set_item("win", k.win)?;
    d.set_item("dlen", k.dlen)?;
    d.set_item("dhon", k.dhon)?;
    Ok(d)
}
#[pyfunction]
fn ol_on(name: &str) -> bool {
    ol::on(name)
}
#[pyfunction]
fn ol_low_first(c52: i64) -> i64 {
    ol::low_first(c52)
}
#[pyfunction]
fn ol_rules() -> Vec<(&'static str, f64)> {
    ol::RULES.iter().map(|r| (r.name, r.margin)).collect()
}
#[pyfunction]
fn ol_last<'py>(py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
    let l = ol::last();
    let d = PyDict::new(py);
    if let Some(x) = l.rule {
        d.set_item("rule", x)?;
    }
    if let Some(x) = l.cand {
        d.set_item("cand", x)?;
    }
    if let Some(x) = l.gap {
        d.set_item("gap", x)?;
    }
    if let Some(x) = l.on {
        d.set_item("on", x)?;
    }
    if let Some(x) = l.fired {
        d.set_item("fired", x)?;
    }
    if let Some(x) = l.why {
        d.set_item("why", x)?;
    }
    Ok(d)
}
#[pyfunction]
fn ol_choose(board: Bound<'_, PyAny>, seat: u8, declarer: u8, trump_suit: Option<u8>, avg: Vec<(u8, f64)>, current: u8) -> PyResult<Option<u8>> {
    let b = board_from_wire(&board)?;
    ol::choose(&b, seat, declarer, trump_suit, &avg, current).map_err(pyo3::exceptions::PyKeyError::new_err)
}
#[pyfunction]
fn ol_round4(x: f64) -> f64 {
    ol::round4(x)
}

type HandsIn = [Option<Vec<u8>>; 4];
type TrickIn = (u8, Vec<u8>, Option<u8>);

fn hands_in(h: HandsIn) -> [Option<Hand>; 4] {
    h.map(|o| o.map(|v| Hand { cards: cards(v) }))
}
fn tricks_in(t: Vec<TrickIn>) -> Vec<Trick> {
    t.into_iter().map(|(l, cs, w)| Trick { cards: cards(cs), leader: l, winner: w }).collect()
}
fn dd_init(py: Python<'_>) {
    let _ = py.import("backend.dds");
}

#[pyfunction]
fn ddc_position(hands: HandsIn, tricks: Vec<TrickIn>, step: i64) -> Option<([Vec<u8>; 4], u8, Vec<u8>, u8, (i32, i32))> {
    crate::module_fns::hit("dd_cards.position");
    let p = ddc::position(&hands_in(hands), &tricks_in(tricks), step)?;
    let rem = p.remaining.map(|m| (0..52u8).filter(|c| m & (1u64 << c) != 0).collect::<Vec<u8>>());
    Some((rem, p.leader, p.cur, p.to_play, (p.won_ns, p.won_ew)))
}
#[pyfunction]
fn ddc_pbn(remaining: [Vec<u8>; 4]) -> String {
    crate::module_fns::hit("dd_cards._pbn");
    let mut m = [0u64; 4];
    for (i, v) in remaining.iter().enumerate() {
        for &c in v {
            m[i] |= 1u64 << c;
        }
    }
    ddc::pbn_of(&m)
}
#[pyfunction]
fn ddc_card_tricks(py: Python<'_>, hands: HandsIn, tricks: Vec<TrickIn>, step: i64, trump: Option<u8>) -> Option<(u8, Vec<(u8, i32)>)> {
    crate::module_fns::hit("dd_cards.card_tricks");
    dd_init(py);
    let (h, t) = (hands_in(hands), tricks_in(tricks));
    let (seat, v) = py.detach(|| ddc::card_tricks(&h, &t, step, trump))?;
    Some((seat, v.into_iter().map(|(c, n)| (c.code52(), n)).collect()))
}
#[pyfunction]
fn ddc_declarer_dd(py: Python<'_>, hands: HandsIn, tricks: Vec<TrickIn>, step: i64, trump: Option<u8>, declarer: u8) -> Option<i32> {
    crate::module_fns::hit("dd_cards.declarer_dd");
    dd_init(py);
    let (h, t) = (hands_in(hands), tricks_in(tricks));
    py.detach(|| ddc::declarer_dd(&h, &t, step, trump, declarer))
}
fn lost_tuple(d: &ddc::Lost) -> (i32, u8, u8, i32, i64, Vec<u8>) {
    (d.trick, d.seat, d.card.code52(), d.lost, d.step, d.best.iter().map(|c| c.code52()).collect())
}
#[pyfunction]
fn ddc_tricks_lost(py: Python<'_>, hands: HandsIn, tricks: Vec<TrickIn>, trump: Option<u8>) -> Vec<(i32, u8, u8, i32, i64, Vec<u8>)> {
    crate::module_fns::hit("dd_cards.tricks_lost");
    dd_init(py);
    let (h, t) = (hands_in(hands), tricks_in(tricks));
    py.detach(|| ddc::tricks_lost(&h, &t, trump)).iter().map(lost_tuple).collect()
}
#[pyfunction]
#[pyo3(signature = (hands, tricks, step, trump, card, extra_tricks=2))]
fn ddc_dd_line(py: Python<'_>, hands: HandsIn, tricks: Vec<TrickIn>, step: i64, trump: Option<u8>, card: u8, extra_tricks: i64) -> Vec<(i32, u8, u8, Option<u8>)> {
    crate::module_fns::hit("dd_cards.dd_line");
    dd_init(py);
    let (h, t) = (hands_in(hands), tricks_in(tricks));
    py.detach(|| ddc::dd_line(&h, &t, step, trump, Card::from_code52(card), extra_tricks)).iter().map(|e| (e.trick, e.seat, e.card.code52(), e.won_by)).collect()
}
#[pyfunction]
fn ddc_hands_text(hands: HandsIn, tricks: Vec<TrickIn>, step: i64) -> String {
    crate::module_fns::hit("dd_cards.hands_text");
    ddc::hands_text(&hands_in(hands), &tricks_in(tricks), step)
}
#[pyfunction]
fn ddc_line_text(line: Vec<(i32, u8, u8, Option<u8>)>) -> String {
    crate::module_fns::hit("dd_cards.line_text");
    let l: Vec<ddc::LineEntry> = line.into_iter().map(|(t, s, c, w)| ddc::LineEntry { trick: t, seat: s, card: Card::from_code52(c), won_by: w }).collect();
    ddc::line_text(&l)
}
#[pyfunction]
fn ddc_lost_keys<'py>(py: Python<'py>, lost: Vec<(i32, u8, u8, i32, i64, Vec<u8>)>) -> PyResult<Bound<'py, PySet>> {
    crate::module_fns::hit("dd_cards.lost_keys");
    let l: Vec<ddc::Lost> = lost
        .into_iter()
        .map(|(t, s, c, n, st, b)| ddc::Lost { trick: t, seat: s, card: Card::from_code52(c), lost: n, step: st, best: cards(b) })
        .collect();
    PySet::new(py, ddc::lost_keys(&l).into_iter().collect::<Vec<_>>())
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    macro_rules! add {
        ($($f:ident),* $(,)?) => { $( m.add_function(wrap_pyfunction!($f, m)?)?; )* };
    }
    add!(
        cpl_ranks_in_hand, cpl_played_ranks_in_suit, cpl_opponent_could_hold, cpl_is_boss_card, cpl_own_side_ranks_in_suit,
        cpl_is_top_of_holding, cpl_should_protect_from_discard, cpl_filter_safe_discards, dp_plan_lead,
        cp_set_planner_config, cp_get_planner_config, cp_played_trump_ranks, cp_trump_cards_sorted_high,
        cp_highest_outstanding_opp_trump, cp_opponent_trump_count, cp_planned_lead, cp_card_beats, cp_winning_index,
        cp_max_opp_rank_in_suit, cp_partner_safe, cp_cover_honor_with_next, cp_unblock_card, cp_planned_follow,
        cp_three_card_sequence_top, cp_partner_bid_suit, cp_count_top_winners, cp_build_declarer_plan,
        cp_plan_aware_unblock, cp_opp_who_bid_suit, cp_infer_k_with_rho, cp_planned_lead_cash_short_side,
        cp_planned_lead_finesse, cp_planned_lead_develop_length, cp_planned_lead_toward_partner_trump,
        cp_planned_lead_trump_disrupt, cp_planned_lead_partner_bid_suit, cp_planned_lead_defender_continuation,
        cp_planned_lead_toward_strength, cp_planned_lead_return_partner_suit, cp_planned_opening_lead, cp_planned_card,
        ol_nxt, ol_winner, ol_suit_of, ol_make_view, ol_view_from_board, ol_is_master, ol_sure_winners, ol_situation,
        ol_card_kind, ol_on, ol_low_first, ol_rules, ol_last, ol_choose, ol_round4,
        ddc_position, ddc_pbn, ddc_card_tricks, ddc_declarer_dd, ddc_tricks_lost, ddc_dd_line, ddc_hands_text,
        ddc_line_text, ddc_lost_keys,
    );
    Ok(())
}
