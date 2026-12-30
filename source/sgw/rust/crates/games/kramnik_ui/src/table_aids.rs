// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeSet;

use iq_common::aids::{AidBoard, AidDef, AidVisibility};
use kramnik::{Color, Mode};

use crate::App;
use crate::aids::TICKS;

pub const CHESS_AIDS: [AidDef; 14] = [
    AidDef { id: "moves", label: "suggested moves" },
    AidDef { id: "book", label: "opening book" },
    AidDef { id: "bookboard", label: "book on board" },
    AidDef { id: "eval", label: "evaluation" },
    AidDef { id: "threat", label: "threat" },
    AidDef { id: "advice", label: "general advice" },
    AidDef { id: "rows", label: "imbalances" },
    AidDef { id: "heat", label: "control map" },
    AidDef { id: "coach", label: "coach" },
    AidDef { id: "zones", label: "board zones" },
    AidDef { id: "cues", label: "move hints" },
    AidDef { id: "pawn_hints", label: "pawn hints" },
    AidDef { id: "mentor", label: "Mentor" },
    AidDef { id: "targets", label: "where a piece can go" },
];

pub fn chess_board() -> AidBoard {
    AidBoard::new(&CHESS_AIDS).with_visibility(AidVisibility::AfterGame)
}

pub const NOBODY: &str = "Nobody used an aid in this game.";

pub const NOT_YET: &str = "Who used which aid is shown here after the game.";

pub const RULED_OFF: &str = "The host has turned aids off.";

pub fn key_of(c: Color) -> &'static str {
    if c == Color::W { "w" } else { "b" }
}

fn side_word(c: Color) -> &'static str {
    if c == Color::W { "White" } else { "Black" }
}

fn rgb_of(key: &str, white: bool) -> [u8; 3] {
    match iq_sgwplay::seats::colour_rgb(key) {
        Some((r, g, b)) => [r, g, b],
        None if white => [240, 240, 240],
        None => [86, 180, 233],
    }
}

impl App {
    pub fn my_aid_ids(&self) -> Vec<String> {
        let a = &self.aids;
        let mut v: Vec<String> = vec![];
        if self.advice_off() {
            return v;
        }
        if a.visible {
            for (k, _) in TICKS {
                if a.on(k) && (k != "bookboard" || a.on("book")) {
                    v.push(k.to_string());
                }
            }
        }
        let more = [
            (a.coach, "coach"),
            (!a.overlay.is_empty(), "zones"),
            (!a.cues.is_empty(), "cues"),
            (a.pawn_hints, "pawn_hints"),
            (a.mentor_board || !self.mentor_html(self.game.history.len()).is_empty(), "mentor"),
            (self.show_targets, "targets"),
        ];
        v.extend(more.iter().filter(|(on, _)| *on).map(|(_, k)| k.to_string()));
        v
    }

    pub fn aid_table(&self) -> bool {
        self.own_screen_aids() && self.net.as_ref().is_some_and(|n| n.connected && n.room.is_none())
    }

    fn aid_moment(&self) -> String {
        let g = &self.game;
        let n = g.history.len() / 2 + 1;
        let side = if g.turn == Color::W { "White" } else { "Black" };
        let mut s = format!("move {n}, {side} to move");
        if self.clock.timed() {
            let now = self.now();
            s.push_str(&format!(" (White {}, Black {})", crate::clock::fmt(self.clock.remaining(0, now)), crate::clock::fmt(self.clock.remaining(1, now))));
        }
        s
    }

    pub fn update_aid_board(&mut self) {
        if !self.aid_table() {
            return;
        }
        if self.aid_board.defs().is_empty() {
            self.aid_board = chess_board();
            self.aid_board.restart(0);
        }
        if self.game.over.is_some() {
            return;
        }
        let watching = self.watching();
        let me = self.game.human;
        let my_name = self.net.as_ref().map(|n| n.my_name.trim().to_string()).unwrap_or_default();
        let players = self.net.as_ref().map(|n| n.watch.players.clone()).unwrap_or_default();
        if watching {
            for (i, c) in [Color::W, Color::B].into_iter().enumerate() {
                let (name, rgb, _) = &players[i];
                let shown = if name.is_empty() { side_word(c).to_string() } else { name.clone() };
                self.aid_board.set_seat(key_of(c), &shown, rgb.map_or(if i == 0 { [240, 240, 240] } else { [86, 180, 233] }, |(r, g, b)| [r, g, b]));
            }
        } else {
            let peer_name = self.peer_name();
            let my_rgb = rgb_of(&self.seat_colour, me == Color::W);
            let peer_rgb = rgb_of(&self.peer_colour, me != Color::W);
            self.aid_board.set_seat(key_of(Color::W), if me == Color::W { &my_name } else { &peer_name }, if me == Color::W { my_rgb } else { peer_rgb });
            self.aid_board.set_seat(key_of(Color::B), if me == Color::B { &my_name } else { &peer_name }, if me == Color::B { my_rgb } else { peer_rgb });
        }
        let plies = self.game.history.len();
        while self.aid_ply < plies {
            let mover = self.game.history[self.aid_ply].turn;
            let on = self.aid_board.on_now(key_of(mover));
            self.aid_ply += 1;
            if !on.is_empty() {
                self.aid_moves.push((self.aid_ply, on.join(", ")));
            }
        }
        let moment = self.aid_moment();
        self.aid_board.set_moment(plies as u64, &moment);
        if watching {
            for (i, c) in [Color::W, Color::B].into_iter().enumerate() {
                self.aid_board.tell(key_of(c), Some(players[i].2.iter().cloned().collect()));
            }
        } else {
            let mine: BTreeSet<String> = self.my_aid_ids().into_iter().collect();
            self.aid_board.tell(key_of(me), Some(mine));
            let peer = self.net.as_ref().and_then(|n| n.peer_aids.clone()).map(|v| v.into_iter().collect());
            self.aid_board.tell(key_of(me.opp()), peer);
        }
        self.aid_board.set_host_off(self.aids_rule_off);
    }

    pub fn restart_aid_board(&mut self) {
        self.aid_board = chess_board();
        self.aid_board.set_host_off(self.aids_rule_off);
        self.aid_ply = 0;
        self.aid_moves.clear();
        self.aid_board.restart(0);
        self.update_aid_board();
    }

    pub fn aids_used_ready(&self) -> bool {
        self.aids_last.is_some() || (self.game.over.is_some() && !self.aid_board.seats().is_empty())
    }

    pub fn aids_used_rows(&self) -> Vec<String> {
        if self.game.over.is_some() && !self.aid_board.seats().is_empty() {
            return self.aids_record();
        }
        self.aids_last.clone().unwrap_or_else(|| vec![NOT_YET.to_string()])
    }

    fn aids_record(&self) -> Vec<String> {
        let end = self.game.history.len() as u64;
        let users: Vec<String> = self.aid_board.report(end, "positions").into_iter().filter(|r| !r.uses.is_empty()).map(|r| format!("{}: {}.", r.name, r.text)).collect();
        let when: Vec<String> = self.aid_board.timeline().into_iter().map(|l| format!("{}.", l.text)).collect();
        let mut v = if users.is_empty() { vec![NOBODY.to_string()] } else { users };
        v.extend(when);
        v
    }

    pub(crate) fn keep_aids_record(&mut self) {
        if self.game.over.is_some() && !self.aid_board.seats().is_empty() {
            self.aids_last = Some(self.aids_record());
        }
    }

    pub fn aid_viewer(&self) -> &'static str {
        key_of(self.game.human)
    }

    pub fn aids_used(&self) -> Option<kramnik::summary::AidsUsed> {
        if self.aid_board.seats().is_empty() {
            return None;
        }
        let end = self.game.history.len() as u64;
        let player = |k: &str| !k.starts_with("w:");
        Some(kramnik::summary::AidsUsed {
            summary: self.aid_board.report(end, "positions").into_iter().filter(|r| player(&r.key)).map(|r| format!("{}: {}", r.name, r.text)).collect(),
            timeline: self.aid_board.timeline().into_iter().filter(|l| player(&l.key)).map(|l| l.text).collect(),
            moves: self.aid_moves.clone(),
        })
    }
}

impl App {
    pub fn aids_ruled_off(&self) -> bool {
        self.aids_rule_off && self.net.is_some() && self.game.mode == Mode::Net
    }

    pub fn set_aids_rule(&mut self, off: bool) {
        if !self.net.as_ref().is_some_and(|n| n.is_host) {
            return;
        }
        self.apply_aids_rule(off);
        self.send_rule_if_changed();
    }

    pub fn apply_aids_rule(&mut self, off: bool) {
        if off && !self.aids_rule_off {
            self.aids_rule_kept = Some((self.aids.choices(), self.show_targets));
            self.aids.set_choices(&crate::aids::AidChoices::default());
            self.show_targets = false;
            self.aids.stop();
            self.aids.pos = None;
            self.aids.coach_word = None;
            self.aids.alert_move = None;
            self.aids.hover_line = None;
            self.note = "The host has turned aids off for both players.".into();
        } else if !off && self.aids_rule_off {
            if let Some((c, t)) = self.aids_rule_kept.take() {
                self.aids.set_choices(&c);
                self.show_targets = t;
                self.aids.pos = None;
            }
            self.note = "The host allows aids again.".into();
        }
        self.aids_rule_off = off;
        self.aid_board.set_host_off(off);
    }

    pub(crate) fn send_rule_if_changed(&mut self) {
        let off = self.aids_rule_off;
        if let Some(n) = self.net.as_mut().filter(|n| n.is_host && n.connected) {
            if n.sent_rule != Some(off) {
                n.link.send(&[("t", serde_json::json!("aid_rule")), ("off", serde_json::json!(off))]);
                n.sent_rule = Some(off);
            }
        }
    }
}
