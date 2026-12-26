// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ai::FinishedBoard;
use crate::evalactions::{self, EvalRow, Opts, Status};
use crate::{Ctl, EaRow, MainWindow};
use biq_core::models::*;
use biq_core::play::dd_cards::Lost;
use slint::{ModelRc, VecModel};
use std::cell::RefCell;

struct Ea {
    opts: Opts,
    serial: u64,
}

thread_local! {
    static EA: RefCell<Ea> = RefCell::new(Ea { opts: Opts::default(), serial: 0 });
}

fn kind_of(s: Status) -> i32 {
    match s {
        Status::Good => 0,
        Status::Bad => 1,
        Status::Neutral => 2,
    }
}

pub fn ea_rows(rows: &[EvalRow]) -> Vec<EaRow> {
    rows.iter().map(|r| EaRow { label: r.label.clone().into(), detail: r.detail.clone().into(), kind: kind_of(r.status) }).collect()
}

fn show_setup(w: &MainWindow) {
    EA.with(|e| {
        let o = e.borrow().opts;
        w.set_ea_auction(o.auction);
        w.set_ea_cards(o.cards);
        w.set_ea_seat(o.seat as i32);
    });
}

impl Ctl {
    pub fn ea_open(&self) {
        let Some(w) = self.win.upgrade() else { return };
        EA.with(|e| {
            let mut e = e.borrow_mut();
            e.opts = Opts::default();
            e.serial += 1;
        });
        show_setup(&w);
        w.set_ea_page(0);
        w.set_ea_progress("finished".into());
        w.set_ea_can_start(true);
        w.set_ea_rows(ModelRc::new(VecModel::<EaRow>::default()));
        w.set_ea_open(true);
    }

    pub fn ea_toggle(&self, which: i32) {
        EA.with(|e| {
            let mut e = e.borrow_mut();
            if which == 0 { e.opts.auction = !e.opts.auction } else { e.opts.cards = !e.opts.cards }
        });
        if let Some(w) = self.win.upgrade() {
            show_setup(&w);
        }
    }

    pub fn ea_seat(&self, seat: i32) {
        EA.with(|e| e.borrow_mut().opts.seat = (seat.clamp(0, 3)) as Seat);
        if let Some(w) = self.win.upgrade() {
            show_setup(&w);
        }
    }

    pub fn ea_back(&self) {
        let Some(w) = self.win.upgrade() else { return };
        w.set_ea_page(0);
    }

    pub fn ea_close(&self) {
        EA.with(|e| e.borrow_mut().serial += 1);
        if let Some(w) = self.win.upgrade() {
            w.set_ea_open(false);
            w.invoke_focus_host();
        }
    }

    pub fn ea_start(&self) {
        let (fb, env, settings, steps) = {
            let s = self.shared.lock().unwrap();
            let (Some(g), Ok(env)) = (s.game.as_ref(), s.env.as_ref()) else { return };
            (FinishedBoard::from_game(g), env.clone(), s.settings.clone(), s.after.steps.as_ref().map(|st| st.lost.clone()))
        };
        let Some(w) = self.win.upgrade() else { return };
        let (opts, serial) = EA.with(|e| {
            let mut e = e.borrow_mut();
            e.serial += 1;
            (e.opts, e.serial)
        });
        w.set_ea_progress("analysing\u{2026}".into());
        w.set_ea_can_start(false);
        let me = self.clone();
        std::thread::spawn(move || {
            let checkable = fb.contract.is_some() && !fb.board.tricks.is_empty() && fb.original.iter().all(|h| h.len() == 13);
            let lost: Option<Vec<Lost>> = if !opts.cards || !checkable {
                None
            } else if let Some(l) = steps {
                Some(l)
            } else {
                let trump = fb.contract.map(|c| c.suit).filter(|s| *s != NOTRUMP);
                let hs: [Option<Hand>; 4] = [0, 1, 2, 3].map(|s| Some(Hand { cards: fb.original[s].clone() }));
                Some(biq_core::play::dd_cards::tricks_lost(&hs, &fb.board.tricks, trump))
            };
            let rows = evalactions::evaluate(&fb, &env, &settings, lost.as_deref(), opts);
            let note = if opts.auction || opts.cards { "No actions of that seat to analyse.".to_string() } else { "Nothing is ticked: tick the auction and/or the card play.".to_string() };
            let _ = slint::invoke_from_event_loop(move || me.ea_done(serial, rows, note));
        });
    }

    fn ea_done(&self, serial: u64, rows: Vec<EvalRow>, note: String) {
        if EA.with(|e| e.borrow().serial) != serial {
            return;
        }
        let Some(w) = self.win.upgrade() else { return };
        w.set_ea_rows(ModelRc::new(VecModel::from(ea_rows(&rows))));
        w.set_ea_note(note.into());
        w.set_ea_progress("finished".into());
        w.set_ea_can_start(true);
        w.set_ea_page(1);
    }
}
