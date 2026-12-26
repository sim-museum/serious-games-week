// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::lessons::{self, Lessons};
use crate::{Ctl, LRow, MainWindow};
use biq_core::models::*;
use biq_net::protocol::BoardRun;
use slint::{ModelRc, VecModel};
use std::cell::RefCell;
use std::collections::BTreeMap;

#[derive(Default)]
struct Ls {
    key: Option<(usize, i64)>,
    lessons: Lessons,
    runs: BTreeMap<i64, (BoardRun, Option<BoardRun>, Seat)>,
    serial: u64,
}

thread_local! {
    static LS: RefCell<Ls> = RefCell::new(Ls::default());
}

fn rows_of(l: &Lessons) -> Vec<LRow> {
    let row = |text: String, head: bool, kind: i32, idx: usize, a: &str, b: &str| LRow { text: text.into(), head, kind, idx: idx as i32, a: a.into(), b: b.into() };
    let mut v = vec![];
    v.push(row(format!("Contracts ({} boards worse than the other room)", l.contracts.len()), true, -1, 0, "", ""));
    if l.contracts.is_empty() {
        v.push(row("None: no board scored worse than the other room.".into(), false, -1, 0, "", ""));
    }
    for (i, x) in l.contracts.iter().enumerate().take(lessons::MAX_ROWS) {
        v.push(row(lessons::contract_row(x), false, 0, i, "Compare", "Try another call..."));
    }
    v.push(row(format!("Your cards that gave tricks away ({})", l.cards.len()), true, -1, 0, "", ""));
    if l.cards.is_empty() {
        v.push(row("None: every card of yours kept the double-dummy result.".into(), false, -1, 0, "", ""));
    }
    for (i, x) in l.cards.iter().enumerate().take(lessons::MAX_ROWS) {
        v.push(row(lessons::card_row(x), false, 1, i, "Show", "Try another card..."));
    }
    if l.contracts.len() > lessons::MAX_ROWS || l.cards.len() > lessons::MAX_ROWS {
        v.push(row(format!("(The {} costliest of each are listed.)", lessons::MAX_ROWS), false, -1, 0, "", ""));
    }
    v
}

pub fn row_texts(l: &Lessons) -> Vec<String> {
    rows_of(l).into_iter().map(|r| r.text.to_string()).collect()
}

fn set_rows(w: &MainWindow, rows: Vec<LRow>, wait: &str) {
    w.set_lessons_rows(ModelRc::new(VecModel::from(rows)));
    w.set_lessons_wait(wait.into());
}

impl Ctl {
    pub fn open_lessons(&self) {
        let (key, runs, human) = {
            let s = self.shared.lock().unwrap();
            let mut runs: BTreeMap<i64, (BoardRun, Option<BoardRun>, Seat)> = BTreeMap::new();
            for g in s.table.groups() {
                let o = g.open.and_then(|i| s.table.rows[i].run.clone().map(|r| (r, s.table.rows[i].dealer)));
                let c = g.closed.and_then(|i| s.table.rows[i].run.clone());
                if let Some((o, d)) = o {
                    runs.insert(o.board_number, (o, c, d));
                }
            }
            let mut human = vec![s.human];
            if s.partner_human {
                human.push(seat_partner(s.human));
            }
            ((s.table.rows.len(), runs.keys().sum::<i64>()), runs, human)
        };
        let Some(w) = self.win.upgrade() else { return };
        w.set_lessons_open(true);
        let cached = LS.with(|l| {
            let l = l.borrow();
            l.key == Some(key) && !l.runs.is_empty()
        });
        if cached {
            LS.with(|l| {
                let l = l.borrow();
                set_rows(&w, rows_of(&l.lessons), "");
            });
            return;
        }
        set_rows(&w, vec![], "Working out the double-dummy results\u{2026}");
        let serial = LS.with(|l| {
            let mut l = l.borrow_mut();
            l.serial += 1;
            l.serial
        });
        let me = self.clone();
        std::thread::spawn(move || {
            let boards: BTreeMap<i64, lessons::Pair> = runs.iter().map(|(n, (o, c, _))| (*n, (Some(o), c.as_ref()))).collect();
            let l = lessons::lessons(&boards, &human);
            let _ = slint::invoke_from_event_loop(move || me.lessons_done(serial, key, runs, l));
        });
    }

    fn lessons_done(&self, serial: u64, key: (usize, i64), runs: BTreeMap<i64, (BoardRun, Option<BoardRun>, Seat)>, l: Lessons) {
        let ok = LS.with(|s| s.borrow().serial == serial);
        if !ok {
            return;
        }
        let Some(w) = self.win.upgrade() else { return };
        set_rows(&w, rows_of(&l), "");
        LS.with(|s| {
            let mut s = s.borrow_mut();
            s.key = Some(key);
            s.runs = runs;
            s.lessons = l;
        });
    }

    pub fn lessons_close(&self) {
        LS.with(|l| l.borrow_mut().serial += 1);
        if let Some(w) = self.win.upgrade() {
            w.set_lessons_open(false);
            w.invoke_focus_host();
        }
    }

    pub fn lessons_act(&self, kind: i32, idx: i32, which: i32) {
        let target = LS.with(|l| {
            let l = l.borrow();
            if kind == 0 {
                let x = l.lessons.contracts.get(idx as usize)?;
                let (o, c, d) = l.runs.get(&x.board)?;
                Some((o.clone(), c.clone(), *d, 0usize))
            } else {
                let x = l.lessons.cards.get(idx as usize)?;
                let (o, _, d) = l.runs.get(&x.board)?;
                Some((o.clone(), None, *d, x.step.max(0) as usize))
            }
        });
        let Some((open, closed, dealer, step)) = target else { return };
        {
            let mut s = self.shared.lock().unwrap();
            s.rooms.cmp = Some((open, closed, dealer));
            s.rooms.compare = Some(step);
            s.rooms.compare_closed = None;
        }
        self.lessons_close();
        match (kind, which) {
            (0, 1) => self.wi_open_call(),
            (1, 1) => self.wi_open(0),
            _ => self.show(),
        }
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }
}
