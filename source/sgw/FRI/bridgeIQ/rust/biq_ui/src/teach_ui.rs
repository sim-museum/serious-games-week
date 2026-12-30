// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::analysis::*;
use crate::analysis_ui::apane;
use crate::quiz::{card_name, QuizSession};
use crate::{AExtra, APane, MainWindow};
use biq_core::models::*;
use slint::{Model, ModelRc, VecModel};
use std::cell::RefCell;

#[derive(Default)]
struct Qz {
    on: bool,
    session: QuizSession,
    board: Option<i64>,
    q_text: String,
    open: bool,
    a: String,
    b: String,
    res: String,
}

thread_local! {
    static QZ: RefCell<Qz> = RefCell::new(Qz::default());
}

fn title(s: Seat) -> &'static str {
    ["North", "East", "South", "West"][s as usize]
}

pub fn quiz_on() -> bool {
    QZ.with(|q| q.borrow().on)
}

pub fn set_quiz(on: bool) {
    QZ.with(|q| {
        let mut q = q.borrow_mut();
        q.on = on;
        if !on {
            q.q_text.clear();
            q.open = false;
        }
    });
}

fn update_quiz(a: &Analysis, board: &BoardState, visible: &[bool; 4]) {
    QZ.with(|q| {
        let mut q = q.borrow_mut();
        if !q.on {
            q.open = false;
            q.q_text.clear();
            return;
        }
        let bno = board.board_number;
        q.board = Some(bno);
        let over = board.tricks.len() == 13 && board.tricks.iter().all(|t| t.cards.len() == 4);
        if over {
            let done = q.session.resolve(board);
            q.open = false;
            if !done.is_empty() {
                q.q_text = q.session.resolved(&done).join("  |  ");
            }
            q.res = q.session.summary();
            return;
        }
        let hidden: Vec<Seat> = (0..4u8).filter(|&s| !visible[s as usize]).collect();
        let Some(i) = q.session.ask(bno, board.tricks.len() + 1, a.post.as_ref(), &hidden) else {
            q.open = false;
            return;
        };
        let qu = q.session.questions[i].clone();
        if qu.guess.is_none() {
            q.q_text = format!("Where is the {}?", card_name(qu.cid));
            q.a = title(qu.seats.0).to_string();
            q.b = title(qu.seats.1).to_string();
            q.open = true;
        }
        q.res = q.session.summary();
    });
}

pub fn answer(k: usize) {
    QZ.with(|q| {
        let mut q = q.borrow_mut();
        let Some(bno) = q.board else { return };
        let Some(i) = q.session.open_question(bno) else { return };
        let seat = if k == 0 { q.session.questions[i].seats.0 } else { q.session.questions[i].seats.1 };
        q.session.answer(bno, seat);
        let cid = q.session.questions[i].cid;
        q.open = false;
        q.q_text = format!("You said {} has the {}: scored after the hand.", title(seat), card_name(cid));
    });
}

pub fn push(w: &MainWindow, a: &Analysis, board: &BoardState, visible: &[bool; 4], cw: f32, fs: f32) {
    update_quiz(a, board, visible);
    let chars = (cw - 22.0) / (fs * 0.85 * 0.56);
    let mut mask = 0;
    let mut panes: Vec<APane> = vec![];
    let mut bel: Vec<bool> = vec![];
    for s in 0..4u8 {
        let hidden = !visible[s as usize];
        let pane = Pane { title: format!("Beliefs: {}", title(s)), accent: ACC_ORANGE, lines: a.beliefs[s as usize].clone() };
        panes.push(apane(&pane, chars));
        bel.push(hidden);
        if hidden {
            mask |= 1 << s;
        }
    }
    w.set_an_belief_mask(mask);
    set_extra(w, panes, bel);
}

fn set_extra(w: &MainWindow, panes: Vec<APane>, bel: Vec<bool>) {
    let (on, open, qt, qa, qb, res) = QZ.with(|q| {
        let q = q.borrow();
        (q.on, q.open, q.q_text.clone(), q.a.clone(), q.b.clone(), q.res.clone())
    });
    w.set_an_extra(AExtra {
        beliefs: ModelRc::new(VecModel::from(panes)),
        bel: ModelRc::new(VecModel::from(bel)),
        quiz_on: on,
        quiz_open: open,
        quiz_q: qt.into(),
        quiz_a: qa.into(),
        quiz_b: qb.into(),
        quiz_res: res.into(),
    });
}

impl crate::Ctl {
    pub fn an_quiz(&self, k: i32) {
        match k {
            0 => {
                set_quiz(!quiz_on());
                self.show();
            }
            1 | 2 => {
                answer((k - 1) as usize);
                if let Some(w) = self.win.upgrade() {
                    refresh_bar(&w);
                }
            }
            _ => {}
        }
    }
}

pub fn refresh_bar(w: &MainWindow) {
    let cur = w.get_an_extra();
    let panes: Vec<APane> = (0..cur.beliefs.row_count()).filter_map(|i| cur.beliefs.row_data(i)).collect();
    let bel: Vec<bool> = (0..cur.bel.row_count()).filter_map(|i| cur.bel.row_data(i)).collect();
    set_extra(w, panes, bel);
}
