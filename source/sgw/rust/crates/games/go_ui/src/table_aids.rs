// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeSet;

use go::sgf::Colour;
use iq_common::aids::{AidBoard, AidDef, AidVisibility};

use crate::App;

pub const GO_AIDS: [AidDef; 5] = [
    AidDef { id: "dots", label: "evaluation dots" },
    AidDef { id: "top", label: "hints" },
    AidDef { id: "policy", label: "policy" },
    AidDef { id: "own", label: "territory" },
    AidDef { id: PANEL, label: "analysis" },
];

pub const PANEL: &str = "analysis";

pub const RULED_OFF: &str = "The host has turned aids off.";

pub fn go_board() -> AidBoard {
    AidBoard::new(&GO_AIDS).with_visibility(AidVisibility::AfterGame)
}

pub const NOBODY: &str = "Nobody used an aid in this game.";

pub const NOT_YET: &str = "Who used which aid is shown here after the game.";

pub fn label_of(id: &str) -> String {
    GO_AIDS.iter().find(|d| d.id == id).map_or_else(|| id.to_string(), |d| d.label.to_string())
}

pub(crate) fn key(c: Colour) -> &'static str {
    if c == Colour::B { "B" } else { "W" }
}

fn rgb(k: &str, fallback: [u8; 3]) -> [u8; 3] {
    iq_sgwplay::seats::colour_rgb(k).map(|(r, g, b)| [r, g, b]).unwrap_or(fallback)
}

impl App {
    pub fn aid_ids(&self) -> Vec<String> {
        let a = &self.aids;
        [(a.dots, "dots"), (a.top, "top"), (a.policy, "policy"), (a.own, "own"), (self.panel_is_aid() && self.panel_aid, PANEL)]
            .iter()
            .filter(|(on, _)| *on)
            .map(|(_, k)| k.to_string())
            .collect()
    }

    pub fn panel_is_aid(&self) -> bool {
        self.aids_kept.is_some()
    }

    pub fn analysis_shown(&self) -> bool {
        !self.panel_is_aid() || (self.panel_aid && !self.aids_ruled_off())
    }

    pub fn toggle_panel_aid(&mut self) {
        if !self.panel_is_aid() || self.aids_ruled_off() {
            return;
        }
        self.panel_aid = !self.panel_aid;
        if self.panel_aid {
            self.request_analysis();
        }
        self.say(if self.panel_aid { "Analysis panel on (only in this window)." } else { "Analysis panel off." }, false);
    }

    pub fn analysis_note(&self) -> String {
        let t = &self.game.tree;
        if t.nodes_from_root(self.game.current).into_iter().any(|n| t.analysis_exists(n)) {
            return String::new();
        }
        match self.engine_state() {
            "error" => format!("Analysis is not available: {}", self.engine_error.clone().unwrap_or_else(|| "the KataGo engine stopped.".into())),
            "off" if !self.engine_allowed => "Analysis is not available: the KataGo engine is not used in this window.".into(),
            "off" => "The analysis engine is not running yet. The win rate, score and point loss appear here once it has looked at the position.".into(),
            _ => "The analysis engine is starting (the first start can take a minute or two). The win rate, score and point loss appear here when it is ready.".into(),
        }
    }

    pub fn aid_table(&self) -> bool {
        self.net_in_game() || (self.watching() && self.room.is_none())
    }

    pub fn aid_viewer(&self) -> &'static str {
        key(self.net.as_ref().and_then(|n| n.colour).unwrap_or(Colour::B))
    }

    pub fn aid_labels(&self, ids: &[String]) -> Vec<String> {
        let mut v = ids.to_vec();
        v.sort_by_key(|id| GO_AIDS.iter().position(|d| d.id == id.as_str()).unwrap_or(99));
        v.iter().map(|id| self.aid_board.label(id)).collect()
    }

    pub fn update_aid_board(&mut self) {
        if !self.aid_table() {
            return;
        }
        if self.aid_board.defs().is_empty() {
            self.aid_board = go_board();
            self.aid_board.restart(0);
        }
        if self.table_game_over() {
            return;
        }
        let watching = self.watching();
        let me = self.net.as_ref().and_then(|n| n.colour).unwrap_or(Colour::B);
        let them = if me == Colour::B { Colour::W } else { Colour::B };
        let my_name = self.net.as_ref().map(|n| n.name.trim().to_string()).unwrap_or_default();
        let colour_word = |c: Colour| if c == Colour::B { "Black".to_string() } else { "White".to_string() };
        let players = self.net.as_ref().map(|n| n.watch.players.clone()).unwrap_or_default();
        if watching {
            for (i, c) in [Colour::B, Colour::W].into_iter().enumerate() {
                let (name, rgbk, _) = &players[i];
                let v: Vec<u8> = rgbk.split(',').filter_map(|x| x.parse::<u8>().ok()).collect();
                let rgb = if v.len() == 3 { [v[0], v[1], v[2]] } else if i == 0 { [40, 40, 40] } else { [240, 240, 240] };
                let shown = if name.is_empty() { colour_word(c) } else { name.clone() };
                self.aid_board.set_seat(key(c), &shown, rgb);
            }
        } else {
            let my = if my_name.is_empty() { colour_word(me) } else { my_name.clone() };
            let peer_name = self.net.as_ref().map(|n| n.link.peer_name()).filter(|s| !s.is_empty()).unwrap_or_else(|| colour_word(them));
            self.aid_board.set_seat(key(me), &my, rgb(&self.seat_colour, [240, 240, 240]));
            self.aid_board.set_seat(key(them), &peer_name, rgb(&self.peer_colour, [86, 180, 233]));
        }
        let depth = self.game.tree.depth(self.game.current).unwrap_or(0).max(0) as usize;
        while self.aid_ply < depth {
            self.aid_ply += 1;
            let mover = if self.aid_ply % 2 == 1 { Colour::B } else { Colour::W };
            let on = self.aid_board.on_now(key(mover));
            if !on.is_empty() {
                self.aid_moves.push((self.aid_ply, on.join(", ")));
            }
        }
        self.aid_board.set_moment(depth as u64, &format!("move {}", depth + 1));
        if watching {
            for (i, c) in [Colour::B, Colour::W].into_iter().enumerate() {
                self.aid_board.tell(key(c), Some(players[i].2.iter().cloned().collect()));
            }
        } else {
            let mine: BTreeSet<String> = self.aid_ids().into_iter().collect();
            self.aid_board.tell(key(me), Some(mine));
            let peer = self.net.as_ref().and_then(|n| n.peer_aids.clone()).map(|v| v.into_iter().collect());
            self.aid_board.tell(key(them), peer);
        }
        self.aid_board.set_host_off(self.aids_rule_off);
    }

    pub fn table_game_over(&self) -> bool {
        if self.net_game_over() {
            return true;
        }
        let Some(n) = self.net.as_ref().filter(|n| n.watch.on) else { return false };
        let t = &self.game.tree;
        n.tip < t.nodes.len() && n.tip != 0 && (self.game.end_states.contains_key(&n.tip) || (t.is_pass(n.tip).unwrap_or(false) && t.node(n.tip).parent.is_some_and(|p| t.is_pass(p).unwrap_or(false))))
    }

    pub fn aids_used_ready(&self) -> bool {
        self.aids_last.is_some() || (self.table_game_over() && !self.aid_board.seats().is_empty())
    }

    pub fn aids_used_rows(&self) -> Vec<String> {
        if self.table_game_over() && !self.aid_board.seats().is_empty() {
            return self.aids_record();
        }
        self.aids_last.clone().unwrap_or_else(|| vec![NOT_YET.to_string()])
    }

    fn aids_record(&self) -> Vec<String> {
        let end = self.game.tree.depth(self.game.current).unwrap_or(0).max(0) as u64;
        let users: Vec<String> = self.aid_board.report(end, "positions").into_iter().filter(|r| !r.uses.is_empty()).map(|r| format!("{}: {}", r.name, r.text)).collect();
        let when: Vec<String> = self.aid_board.timeline().into_iter().map(|l| format!("{}.", l.text)).collect();
        if users.is_empty() {
            let mut v = vec![NOBODY.to_string()];
            v.extend(when);
            return v;
        }
        let mut v: Vec<String> = users.into_iter().map(|u| format!("{u}.")).collect();
        v.extend(when);
        v
    }

    pub(crate) fn keep_aids_record(&mut self) {
        if self.table_game_over() && !self.aid_board.seats().is_empty() {
            self.aids_last = Some(self.aids_record());
        }
    }

    pub fn restart_aid_board(&mut self) {
        self.aid_board = go_board();
        self.aid_board.set_host_off(self.aids_rule_off);
        self.aid_board.restart(0);
        self.aid_ply = 0;
        self.aid_moves.clear();
    }

    pub(crate) fn send_aids_if_changed(&mut self) {
        if !self.aid_table() {
            return;
        }
        if self.aids_ruled_off() && !self.aid_ids().is_empty() {
            self.multiplayer_aids_off();
        }
        let ids = self.aid_ids();
        let names = self.aid_labels(&ids);
        let rule = self.aids_rule_off;
        let host = !self.net_guest();
        if let Some(n) = self.net.as_mut() {
            if n.link.connected() && n.sent_aids.as_ref() != Some(&ids) && n.link.send(&[("t", serde_json::json!("aids")), ("on", serde_json::json!(names)), ("ids", serde_json::json!(ids))]) {
                n.sent_aids = Some(ids);
            }
            if host && n.link.connected() && n.sent_rule != Some(rule) && n.link.send(&[("t", serde_json::json!("aid_rule")), ("off", serde_json::json!(rule))]) {
                n.sent_rule = Some(rule);
            }
        }
        self.update_aid_board();
    }

    pub fn aids_ruled_off(&self) -> bool {
        self.aids_rule_off && self.net.is_some()
    }

    pub fn set_aids_rule(&mut self, off: bool) {
        if self.net.is_none() || self.net_guest() {
            return;
        }
        self.apply_aids_rule(off);
    }

    pub fn apply_aids_rule(&mut self, off: bool) {
        if off && !self.aids_rule_off {
            self.aids_rule_kept = Some(self.aids);
            self.panel_rule_kept = self.panel_aid;
            self.multiplayer_aids_off();
        } else if !off && self.aids_rule_off {
            if let Some(mut k) = self.aids_rule_kept.take() {
                k.coords = self.aids.coords;
                self.aids = k;
                self.panel_aid = std::mem::take(&mut self.panel_rule_kept);
                if self.aids.wants_engine() || self.panel_aid {
                    self.request_analysis();
                }
            }
        }
        if off != self.aids_rule_off {
            self.net_status(if off { "The host has turned aids off for both players." } else { "The host allows aids again." }, false);
        }
        self.aids_rule_off = off;
        self.aid_board.set_host_off(off);
    }

    pub fn aids_used(&self) -> Option<(Vec<String>, Vec<(usize, String)>)> {
        if self.aid_board.seats().is_empty() {
            return None;
        }
        let end = self.game.tree.depth(self.game.current).unwrap_or(0).max(0) as u64;
        let player = |k: &str| !k.starts_with("w:");
        let lines: Vec<String> = self.aid_board.report(end, "positions").into_iter().filter(|r| player(&r.key)).map(|r| format!("{}: {}", r.name, r.text)).collect();
        let mut head = vec![format!("Aids used: {}.", lines.join("; "))];
        let when: Vec<String> = self.aid_board.timeline().into_iter().filter(|l| player(&l.key)).map(|l| l.text).collect();
        if !when.is_empty() {
            head.push(format!("When: {}.", when.join("; ")));
        }
        Some((head, self.aid_moves.clone()))
    }
}
