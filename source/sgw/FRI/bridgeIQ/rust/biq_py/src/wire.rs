// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::{Bid, BoardState, Card, Contract, Hand, Trick, Vulnerability};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDict;

pub type BidIn = (i64, Option<u8>, bool, bool, bool, bool, String, String);
type TrickIn = (u8, Vec<u8>, Option<u8>);

pub fn bid_from(t: BidIn) -> Bid {
    Bid { level: t.0, suit: t.1, is_pass: t.2, is_double: t.3, is_redouble: t.4, alert: t.5, explanation: t.6, rule_reason: t.7 }
}

fn trick_from(t: TrickIn) -> Trick {
    Trick { leader: t.0, cards: t.1.into_iter().map(Card::from_code52).collect(), winner: t.2 }
}

macro_rules! get {
    ($d:expr, $k:expr, $t:ty) => {
        $d.get_item($k)?
            .ok_or_else(|| PyValueError::new_err(format!("board wire: missing {}", $k)))?
            .extract::<$t>()?
    };
}

pub fn board_from_wire(obj: &Bound<'_, PyAny>) -> PyResult<BoardState> {
    let d = obj.cast::<PyDict>()?;
    let vul = get!(d, "vul", Option<String>);
    let vulnerability = match vul {
        None => None,
        Some(v) => Some(Vulnerability::from_value(&v).ok_or_else(|| PyValueError::new_err("board wire: bad vul"))?),
    };
    let hands_in = get!(d, "hands", Vec<Option<Vec<u8>>>);
    if hands_in.len() != 4 {
        return Err(PyValueError::new_err("board wire: hands needs 4 entries"));
    }
    let mut hands: [Option<Hand>; 4] = Default::default();
    for (i, h) in hands_in.into_iter().enumerate() {
        hands[i] = h.map(|codes| Hand { cards: codes.into_iter().map(Card::from_code52).collect() });
    }
    let auction = get!(d, "auction", Vec<BidIn>);
    let contract = get!(d, "contract", Option<(u8, u8, bool, bool, u8)>);
    let tricks = get!(d, "tricks", Vec<TrickIn>);
    let current = get!(d, "current", Option<TrickIn>);
    Ok(BoardState {
        board_number: get!(d, "board_number", i64),
        dealer: get!(d, "dealer", u8),
        vulnerability,
        hands,
        auction: auction.into_iter().map(bid_from).collect(),
        contract: contract.map(|c| Contract { level: c.0, suit: c.1, doubled: c.2, redoubled: c.3, declarer: c.4 }),
        tricks: tricks.into_iter().map(trick_from).collect(),
        current_trick: current.map(trick_from),
        declarer_tricks: get!(d, "declarer_tricks", i64),
        defense_tricks: get!(d, "defense_tricks", i64),
    })
}

#[pyfunction]
fn board_roundtrip<'py>(py: Python<'py>, wire: Bound<'py, PyAny>) -> PyResult<Bound<'py, PyDict>> {
    let b = board_from_wire(&wire)?;
    let out = PyDict::new(py);
    out.set_item("board_number", b.board_number)?;
    out.set_item("dealer", b.dealer)?;
    out.set_item("vul", b.vulnerability.map(|v| v.value()))?;
    let hands: Vec<Option<Vec<u32>>> = b.hands.iter().map(|h| h.as_ref().map(|h| h.cards.iter().map(|c| c.code52() as u32).collect())).collect();
    out.set_item("hands", hands)?;
    let auction: Vec<BidIn> = b.auction.iter().map(|x| (x.level, x.suit, x.is_pass, x.is_double, x.is_redouble, x.alert, x.explanation.clone(), x.rule_reason.clone())).collect();
    out.set_item("auction", auction)?;
    out.set_item("contract", b.contract.map(|c| (c.level, c.suit, c.doubled, c.redoubled, c.declarer)))?;
    let tw = |t: &Trick| (t.leader, t.cards.iter().map(|c| c.code52() as u32).collect::<Vec<_>>(), t.winner);
    out.set_item("tricks", b.tricks.iter().map(tw).collect::<Vec<_>>())?;
    out.set_item("current", b.current_trick.as_ref().map(tw))?;
    out.set_item("declarer_tricks", b.declarer_tricks)?;
    out.set_item("defense_tricks", b.defense_tricks)?;
    Ok(out)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(board_roundtrip, m)?)?;
    Ok(())
}
