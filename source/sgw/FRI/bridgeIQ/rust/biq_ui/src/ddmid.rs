// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::Ctl;
use biq_core::dds::DdTable;
use biq_core::game;

pub const TITLE: &str = "Double Dummy Analysis";

pub fn table_text(t: &DdTable) -> String {
    let mut s = String::from("          NT    \u{2660}    \u{2665}    \u{2666}    \u{2663}\n");
    for (i, name) in ["North", "East", "South", "West"].iter().enumerate() {
        s.push_str(&format!("{name:<8}"));
        for k in [4usize, 0, 1, 2, 3] {
            let v = t[i][k].map(|x| x.to_string()).unwrap_or_else(|| "-".into());
            s.push_str(&format!("{v:>5}"));
        }
        s.push('\n');
    }
    s
}

impl Ctl {
    pub fn dd_analysis(&self) {
        let job = {
            let s = self.shared.lock().unwrap();
            let Some(g) = s.game.as_ref() else {
                drop(s);
                return self.open_overlay(TITLE, "No deal loaded - press Ctrl+N for new deal");
            };
            let Some(env) = s.env.clone().ok() else { return };
            if crate::table_aids::board_on(&s) {
                drop(s);
                return self.open_overlay(TITLE, crate::table_aids::AFTER_BOARD);
            }
            (env, g.snapshot())
        };
        let (env, board) = job;
        let missing: Vec<char> = (0..4u8).filter(|&x| board.hand(x).map_or(true, |h| h.cards.is_empty())).map(biq_core::models::seat_to_char).collect();
        if !missing.is_empty() {
            let m: Vec<String> = missing.iter().map(|c| c.to_string()).collect();
            return self.open_overlay(TITLE, &format!("DD analysis requires all hands (missing: {})", m.join(", ")));
        }
        let sizes: Vec<usize> = (0..4u8).map(|x| board.hand(x).map_or(0, |h| h.cards.len())).collect();
        if sizes.iter().any(|&n| n != sizes[0]) {
            return self.open_overlay(TITLE, "A trick is in progress, so the hands hold different numbers of cards. Finish the trick (Next card), then ask again: the double-dummy solver needs hands of the same size.");
        }
        self.open_overlay(TITLE, "Running double dummy analysis ...");
        let me = self.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| game::engine(&env).analyze_double_dummy(&board))).unwrap_or(None);
            let _ = slint::invoke_from_event_loop(move || me.dd_analysis_done(r));
        });
    }

    fn dd_analysis_done(&self, r: Option<DdTable>) {
        let Some(w) = self.win.upgrade() else { return };
        match r {
            Some(t) => {
                w.set_overlay_title(TITLE.into());
                w.set_overlay_text(biq_core::bidding_systems::display_text(&table_text(&t)).into());
                w.set_overlay_mono(true);
                w.set_overlay_open(true);
            }
            None => self.open_overlay(TITLE, "DD analysis returned no results - check engine"),
        }
    }
}
