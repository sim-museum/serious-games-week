// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use super::server::{Server, ServerEvent};
use crate::cards::{Card, evaluate, handtype};
use crate::game::{BLIND_LEVELS, STREETS};
use crate::rng::PyRandom;
use crate::window::{Need, Start, Window};
use serde_json::{Map, Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    Hero,
    Guest(usize),
    Local(usize),
    Bot(usize),
    NextCard,
    Over,
}

pub struct Host {
    pub w: Window,
    pub rng: PyRandom,
    pub server: Server,
    pub original: Vec<(String, String)>,
    asked: Option<usize>,
    pub votes: Vec<usize>,
    pub left: Vec<(usize, String)>,
    pub refused: Vec<String>,
    pub chat_in: Vec<(String, String)>,
    pub colour_in: Vec<(usize, String)>,
    god_told: Vec<usize>,
    pub god_figs: Vec<(String, crate::window::GodFigures)>,
    names_told: Vec<String>,
    pub seat_aids: Vec<(usize, std::collections::BTreeSet<String>)>,
    pub aids_off: bool,
    rule_told: Option<(bool, usize)>,
    pub peek: std::collections::BTreeMap<usize, std::collections::BTreeSet<usize>>,
    god_sent: std::collections::BTreeMap<usize, std::collections::BTreeSet<usize>>,
    pub away: std::collections::BTreeMap<usize, (String, std::time::Instant)>,
    pub hold_secs: u64,
    pub rebuys_allowed: bool,
    pub rebuy_wait: std::collections::BTreeMap<usize, std::time::Instant>,
    pub rebuy_secs: u64,
    pub rebuy_default: i64,
}

fn cs(c: &[Card]) -> Vec<String> {
    c.iter().map(|x| x.to_string()).collect()
}

impl Host {
    pub fn new(w: Window, rng: PyRandom, mut server: Server) -> Host {
        let original: Vec<(String, String)> = w.g.players.iter().map(|p| (p.name.clone(), p.style.clone())).collect();
        server.set_personas(original.iter().enumerate().map(|(i, (n, _))| (i, n.clone())).collect());
        let mut h = Host { w, rng, server, original, asked: None, votes: vec![], chat_in: vec![], colour_in: vec![], left: vec![], refused: vec![], god_told: vec![], god_figs: vec![], names_told: vec![], seat_aids: vec![], aids_off: false, rule_told: None, peek: Default::default(), god_sent: Default::default(), away: Default::default(), hold_secs: 600, rebuys_allowed: true, rebuy_wait: Default::default(), rebuy_secs: 60, rebuy_default: crate::game::STARTING_STACK };
        h.w.apply_table_size(h.server.num_seats);
        h
    }

    pub fn table_seats(&self) -> usize {
        self.server.num_seats.clamp(2, self.w.g.players.len().max(2))
    }

    pub fn set_table_seats(&mut self, n: usize) -> bool {
        let n = n.clamp(2, self.w.g.players.len().max(2));
        self.server.num_seats = n;
        if self.w.hand_in_progress || self.w.g.hand_number > 0 {
            return false;
        }
        self.w.reset_game();
        self.w.apply_table_size(n);
        true
    }

    pub fn attach_server(&mut self, mut server: Server) {
        server.set_personas(self.original.iter().enumerate().map(|(i, (n, _))| (i, n.clone())).collect());
        self.server = server;
        self.names_told.clear();
        self.w.apply_table_size(self.server.num_seats);
    }

    pub fn sync_names(&mut self, force: bool) {
        if !self.w.fixes.guest_follow || self.server.client_ids().is_empty() {
            return;
        }
        let n = self.server.num_seats.min(self.w.g.players.len());
        let names: Vec<String> = self.w.g.players[..n].iter().map(|p| p.name.clone()).collect();
        if !force && names == self.names_told {
            return;
        }
        self.server.broadcast(&crate::net::protocol::make_seat_names(&names));
        self.names_told = names;
    }

    pub fn set_lineup(&mut self, lineup: &[(String, String)]) {
        self.w.reset_bots_to_default_lineup(lineup);
        if self.w.fixes.guest_follow {
            for (i, x) in lineup.iter().enumerate() {
                if let Some(o) = self.original.get_mut(i + 1) {
                    *o = x.clone();
                }
            }
        }
        self.sync_names(false);
    }

    pub fn new_game(&mut self) {
        self.w.reset_game();
        self.w.apply_table_size(self.server.num_seats);
        if !self.w.fixes.guest_follow {
            return;
        }
        self.w.mark_open_seats();
        if !self.votes.is_empty() {
            self.votes.clear();
            self.server.broadcast_new_hand_votes(&[], &[]);
        }
        let st = self.stacks();
        let g = &self.w.g;
        let m = crate::net::protocol::make_new_game(g.hand_number, BLIND_LEVELS[g.blind_level.min(BLIND_LEVELS.len() - 1)], &st);
        self.server.broadcast(&m);
        self.server.broadcast_stack_update(&st);
        self.sync_names(false);
        self.god_sync();
    }

    fn stacks(&self) -> Vec<(usize, i64)> {
        self.w.g.players.iter().enumerate().map(|(i, p)| (i, p.stack)).collect()
    }

    pub fn turn(&self) -> Turn {
        match self.w.need() {
            Need::Human => Turn::Hero,
            Need::Bot(s) if self.w.local_seats.contains(&s) => Turn::Local(s),
            Need::Bot(s) if self.w.network_seats.contains(&s) && self.server.client_for_seat(s).is_some() => Turn::Guest(s),
            Need::Bot(s) => Turn::Bot(s),
            Need::NextCard => Turn::NextCard,
            _ => Turn::Over,
        }
    }

    fn cards_by_seat(&self) -> Vec<(usize, Vec<String>)> {
        self.w.g.players.iter().enumerate().filter(|(_, p)| !p.hand.is_empty()).map(|(i, p)| (i, cs(&p.hand))).collect()
    }

    pub fn human_seats(&self) -> Vec<usize> {
        let mut v = vec![0, self.server.host_seat];
        v.extend(self.w.local_seats.iter().copied());
        v.extend(self.w.network_seats.iter().copied());
        v.sort();
        v.dedup();
        v.retain(|&s| s < self.w.g.players.len());
        v
    }

    fn cards_for(&self, viewer: usize) -> Vec<(usize, Vec<String>)> {
        if self.w.fixes.guest_view {
            let g = &self.w.g;
            return (0..g.players.len()).filter(|&s| !g.players[s].hand.is_empty() && (s == viewer || g.players[s].active)).map(|s| (s, cs(&g.players[s].hand))).collect();
        }
        let mut by = self.cards_by_seat();
        if self.w.fixes.guest_view {
            let humans = self.human_seats();
            by.retain(|(s, _)| *s == viewer || !humans.contains(s));
        }
        by
    }

    pub fn hidden_from(&self, viewer: Option<usize>) -> Vec<usize> {
        let g = &self.w.g;
        let showdown = g.players.iter().filter(|p| p.active).count() > 1;
        let seen = viewer.and_then(|v| self.peek.get(&v));
        self.human_seats().into_iter().filter(|&s| Some(s) != viewer && !(showdown && g.players[s].active) && !seen.is_some_and(|p| p.contains(&s))).collect()
    }

    pub fn view_for(&self, viewer: Option<usize>) -> Window {
        self.w.redacted_copy(viewer, &self.hidden_from(viewer))
    }

    pub fn summary_for(&self, viewer: Option<usize>) -> Value {
        summary_of(&self.view_for(viewer))
    }

    pub fn entitled(&self, viewer: usize, seat: usize) -> bool {
        viewer == seat || !self.human_seats().contains(&seat) || self.peek.get(&viewer).is_some_and(|p| p.contains(&seat))
    }

    fn fold_peek(&mut self, actor: usize) {
        if self.aids_off || !self.w.hand_in_progress || !self.human_seats().contains(&actor) || self.away.contains_key(&actor) {
            return;
        }
        if self.w.network_seats.is_empty() && self.w.local_seats.is_empty() {
            return;
        }
        let g = &self.w.g;
        let others: Vec<usize> = (0..g.players.len()).filter(|&s| s != actor && g.players[s].active && g.players[s].hand.len() >= 2).collect();
        if others.is_empty() {
            return;
        }
        self.peek.entry(actor).or_default().extend(others.iter().copied());
        if let Some(id) = self.server.client_for_seat(actor) {
            let by = self.cards_for(actor);
            self.server.send_all_hole_cards(&id, &by);
        }
    }

    fn announce_turn(&mut self) {
        let g = &self.w.g;
        let seat = match self.w.need() {
            Need::Human => 0,
            Need::Bot(s) => s,
            _ => return,
        };
        self.server.broadcast_active_player(seat);
        if let Turn::Guest(s) = self.turn() {
            let p = &g.players[s];
            let to_call = g.current_bet - p.bet_in_round;
            let bb = g.bb_amount();
            let valid: &[&str] = if to_call > 0 { &["fold", "call", "raise"] } else { &["check", "raise"] };
            let id = self.server.client_for_seat(s).unwrap();
            self.server.request_action(&id, valid, json!(to_call), json!(to_call + bb), json!(p.stack), json!(g.pot));
            self.asked = Some(s);
        }
    }

    pub fn deal(&mut self) -> Start {
        self.votes.clear();
        self.peek.clear();
        self.god_sent.clear();
        if self.w.fixes.god_all && (!self.w.network_seats.is_empty() || !self.w.local_seats.is_empty()) {
            for s in self.w.god_on_seats() {
                if s == 0 {
                    self.w.toggle_god_mode(false);
                } else {
                    self.w.set_seat_god(s, false);
                }
            }
        }
        self.sync_advice_seats();
        let r = self.w.start_hand(&mut self.rng);
        if r == Start::Dealt {
            self.sync_names(false);
            let g = &self.w.g;
            let st = self.stacks();
            self.server.broadcast_hand_start(g.hand_number, g.dealer_idx, BLIND_LEVELS[g.blind_level], &st);
            for &s in &self.w.network_seats.clone() {
                if let Some(id) = self.server.client_for_seat(s) {
                    if !self.w.g.players[s].hand.is_empty() {
                        let cards = cs(&self.w.g.players[s].hand);
                        self.server.send_hole_cards(&id, &cards);
                    }
                }
            }
            self.announce_turn();
            self.flush_advice();
        }
        self.god_sync();
        r
    }

    fn after(&mut self, actor: usize, wire_action: &str, wire_amount: Value, pre_pot: i64, pre_stacks: Vec<(usize, i64)>, pre_invested: i64, pre_street: usize, pre_msgs: usize, fold: bool) {
        let g = &self.w.g;
        let moved = g.players[actor].total_invested - pre_invested;
        let pot_after = pre_pot + moved;
        let mut stacks = pre_stacks;
        stacks[actor].1 -= moved;
        let name = g.players[actor].name.clone();
        if fold && self.w.fixes.guest_view {
            self.fold_peek(actor);
        } else if fold {
            if let Some(id) = self.server.client_for_seat(actor) {
                let by = self.cards_for(actor);
                self.server.send_all_hole_cards(&id, &by);
            }
        }
        self.server.broadcast_action(actor, &name, wire_action, wire_amount, json!(pot_after), Some(&stacks));
        self.street_traffic(pre_street, pre_msgs);
        let log: Vec<String> = {
            let m = &self.w.messages;
            m[m.len().saturating_sub(5)..].to_vec()
        };
        if matches!(self.w.need(), Need::HandOver | Need::None) && !self.w.hand_in_progress {
            self.hand_end(pot_after, &log);
        } else {
            self.announce_turn();
        }
        self.flush_advice();
        self.god_sync();
    }

    fn last5(&self, upto: usize) -> Vec<String> {
        let m = &self.w.messages;
        let u = upto.min(m.len());
        m[u.saturating_sub(5)..u].to_vec()
    }

    fn street_traffic(&mut self, pre_street: usize, pre_msgs: usize) {
        let now = self.w.g.street_idx.min(STREETS.len());
        for e in pre_street..now {
            let board_e: Vec<Card> = if e == 0 { vec![] } else { self.w.board_by_street.iter().find(|(s, _)| *s == STREETS[e]).map(|(_, b)| b.clone()).unwrap_or_default() };
            let marker = if e + 1 < STREETS.len() { format!("--- {} ---", STREETS[e + 1]) } else { String::new() };
            let mpos = self.w.messages.iter().skip(pre_msgs).position(|m| *m == marker).map(|p| p + pre_msgs);
            let end_old = self.w.street_end_msgs.iter().rev().find(|(st, _)| *st == e).map(|(_, n)| *n).or(mpos).unwrap_or(self.w.messages.len());
            let old_log = self.last5(end_old);
            self.server.broadcast_board_snapshot(STREETS[e], e as i64, &cs(&board_e), &old_log);
            if e + 1 < STREETS.len() {
                if let Some((_, b)) = self.w.board_by_street.iter().find(|(s, _)| *s == STREETS[e + 1]) {
                    let cards = cs(b);
                    let new_log = self.last5(mpos.map(|p| p + 1).unwrap_or(self.w.messages.len()));
                    self.server.broadcast_community_cards(&cards, STREETS[e + 1]);
                    self.server.broadcast_board_snapshot(STREETS[e + 1], (e + 1) as i64, &cards, &new_log);
                    for s in self.w.network_seats.clone().into_iter().filter(|_| !self.w.fixes.guest_view) {
                        if !self.w.g.players[s].active {
                            if let Some(id) = self.server.client_for_seat(s) {
                                let by = self.cards_for(s);
                                self.server.send_all_hole_cards(&id, &by);
                            }
                        }
                    }
                }
            }
        }
    }

    fn hand_end(&mut self, pot: i64, log: &[String]) {
        let won = crate::window::contested_pot(&self.w.last_pot_breakdown);
        let pot = if won > 0 && self.w.fixes.uncalled_pot { won } else { pot };
        let g = &self.w.g;
        let active: Vec<usize> = (0..g.players.len()).filter(|&i| g.players[i].active).collect();
        let winners = crate::hand_text::winner_seats(&self.w, &active);
        let shown: Vec<(usize, Vec<String>)> = active.iter().filter(|&&i| !g.players[i].hand.is_empty()).map(|&i| (i, cs(&g.players[i].hand))).collect();
        let text = crate::hand_text::hand_interpretation_now(&self.w);
        let mut assists = Map::new();
        for (n, v) in self.w.assists_with_moments() {
            assists.insert(n, json!(v));
        }
        if self.w.fixes.guest_view {
            let shown: Vec<(usize, Vec<String>)> = if active.len() > 1 { shown } else { vec![] };
            let hand = g.hand_number;
            for id in self.server.client_ids() {
                let seat = self.server.seat_of_client(&id);
                let v = self.view_for(seat);
                let story = crate::hand_text::hand_interpretation_now(&v);
                let built = seat.and_then(|s| crate::analysis::build(&v, s, crate::analysis::Mode::Review));
                let review = built.as_ref().map(crate::analysis::builtin).unwrap_or_default();
                let mut m = crate::net::protocol::make_hand_interpretation(&story, hand, Value::Object(assists.clone()));
                m.payload.insert("review".into(), json!(review));
                let strict = seat.map(|s| {
                    let g = &self.w.g;
                    let showdown = g.players.iter().filter(|p| p.active).count() > 1;
                    let hide: Vec<usize> = (0..g.players.len()).filter(|&o| o != s && !(showdown && g.players[o].active)).collect();
                    self.w.redacted_copy(Some(s), &hide)
                });
                if let Some(b) = strict.zip(seat).and_then(|(w, s)| crate::analysis::build(&w, s, crate::analysis::Mode::Review)) {
                    m.payload.insert("analysis_basis".into(), crate::analysis::basis_json(&b));
                }
                self.server.send_to(&id, &m);
                let sum = summary_of(&v);
                self.server.send_to(&id, &crate::net::protocol::make_hand_end(&winners, pot, &shown, Some(sum)));
            }
        } else {
            self.server.broadcast_hand_interpretation(&text, g.hand_number, Value::Object(assists));
            let summary = self.summary();
            self.server.broadcast_hand_end(&winners, pot, &shown, Some(summary));
        }
        let st = self.stacks();
        self.server.broadcast_stack_update(&st);
        let board = cs(&self.w.g.board);
        self.server.broadcast_board_snapshot("Showdown", STREETS.len() as i64, &board, log);
        self.offer_rebuys();
    }

    pub fn offer_rebuys(&mut self) {
        if !self.w.fixes.guest_view || self.w.hand_in_progress || (self.w.network_seats.is_empty() && self.w.local_seats.is_empty()) {
            return;
        }
        let bb = self.w.g.bb_amount();
        for s in self.human_seats() {
            if self.w.g.players[s].stack >= bb.max(1) || self.away.contains_key(&s) || self.rebuy_wait.contains_key(&s) {
                continue;
            }
            if !self.rebuys_allowed {
                let text = format!("{} is out of chips and sits out (no rebuys at this table).", self.w.g.players[s].name);
                self.table_note(&text);
                continue;
            }
            self.rebuy_wait.insert(s, std::time::Instant::now());
            if let Some(id) = self.server.client_for_seat(s) {
                let m = crate::net::protocol::make_rebuy_offer(self.rebuy_default, self.rebuy_secs as i64);
                self.server.send_to(&id, &m);
            }
        }
    }

    pub fn set_rebuys_allowed(&mut self, on: bool) {
        self.rebuys_allowed = on;
        if !on {
            for s in self.rebuy_wait.keys().copied().collect::<Vec<_>>() {
                self.rebuy(s, 0);
            }
        }
    }

    fn table_note(&mut self, text: &str) {
        self.server.broadcast(&crate::net::protocol::make_chat_message("Table", text));
        self.chat_in.push(("Table".into(), text.to_string()));
    }

    pub fn rebuy(&mut self, seat: usize, amount: i64) -> Option<String> {
        if self.w.hand_in_progress || self.rebuy_wait.remove(&seat).is_none() || seat >= self.w.g.players.len() {
            return None;
        }
        let name = self.w.g.players[seat].name.clone();
        if amount <= 0 {
            let text = format!("{name} sits out (out of chips).");
            self.table_note(&text);
            return Some(text);
        }
        let amount = amount.min(1_000_000);
        let p = &mut self.w.g.players[seat];
        p.stack += amount;
        let stack = p.stack;
        if let Some(st) = self.w.g.starting_stacks.get_mut(seat) {
            *st = stack;
        }
        match self.w.rebuys.iter_mut().find(|(n, _)| *n == name) {
            Some((_, t)) => *t += amount,
            None => self.w.rebuys.push((name.clone(), amount)),
        }
        self.server.broadcast_stack_update(&[(seat, stack)]);
        let text = format!("{name} bought ${amount} more chips.");
        self.table_note(&text);
        Some(text)
    }

    fn expire_rebuys(&mut self) -> bool {
        let late: Vec<usize> = self.rebuy_wait.iter().filter(|(_, t)| t.elapsed().as_secs() >= self.rebuy_secs).map(|(s, _)| *s).collect();
        for s in &late {
            self.rebuy(*s, 0);
        }
        !late.is_empty()
    }

    fn expire_away(&mut self) {
        let late: Vec<usize> = self.away.iter().filter(|(_, (_, t))| t.elapsed().as_secs() >= self.hold_secs).map(|(s, _)| *s).collect();
        for s in late {
            let Some((who, _)) = self.away.remove(&s) else { continue };
            self.w.sitting_out.retain(|x| *x != s);
            self.server.release_held(s);
            let (pot, st, inv, sidx, ml) = self.snapshot(s);
            if self.w.fold_out(s, &mut self.rng) {
                self.after(s, "fold", json!(0), pot, st, inv, sidx, ml, false);
            }
            self.w.network_seats.retain(|x| *x != s);
            if !self.w.open_seats.contains(&s) {
                self.w.open_seats.push(s);
            }
            self.left.push((s, who.clone()));
            let p = &mut self.w.g.players[s];
            p.name = crate::window::OPEN_SEAT.into();
            p.style = self.original[s].1.clone();
            p.active = false;
            self.table_note(&format!("{who} did not come back: the seat is open again."));
            self.sync_names(true);
        }
    }

    fn resume(&mut self, seat: usize, id: &str) {
        self.sync_names(true);
        if !self.w.hand_in_progress {
            return;
        }
        let g = &self.w.g;
        let start: Vec<(usize, i64)> = g.players.iter().enumerate().map(|(i, p)| (i, g.starting_stacks.get(i).copied().unwrap_or(p.stack))).collect();
        let mut msgs = vec![crate::net::protocol::make_hand_start(g.hand_number, g.dealer_idx as i64, BLIND_LEVELS[g.blind_level.min(BLIND_LEVELS.len() - 1)], &start)];
        if !g.players[seat].hand.is_empty() {
            msgs.push(crate::net::protocol::make_hole_cards(&cs(&g.players[seat].hand)));
        }
        if !g.board.is_empty() {
            msgs.push(crate::net::protocol::make_community_cards(&cs(&g.board), STREETS[g.street_idx.min(STREETS.len() - 1)]));
        }
        for (i, p) in g.players.iter().enumerate() {
            if !p.hand.is_empty() && !p.active {
                msgs.push(crate::net::protocol::make_action_broadcast(i as i64, &p.name, "fold", json!(0), json!(g.pot)));
            }
        }
        msgs.push(crate::net::protocol::make_stack_update(&self.stacks()));
        for m in msgs {
            self.server.send_to(id, &m);
        }
        if self.w.need() == Need::Bot(seat) {
            self.asked = None;
            self.announce_turn();
        }
    }

    pub fn summary(&self) -> Value {
        summary_of(&self.w)
    }

    fn snapshot(&self, seat: usize) -> (i64, Vec<(usize, i64)>, i64, usize, usize) {
        let g = &self.w.g;
        (g.pot, self.stacks(), g.players[seat].total_invested, g.street_idx, self.w.messages.len())
    }

    fn action_word(&self, action: char, to_call: i64) -> &'static str {
        match action {
            'f' => "fold",
            'r' => "raise",
            _ if to_call == 0 => "check",
            _ => "call",
        }
    }

    pub fn hero_act(&mut self, action: char, amount: i64) {
        if self.turn() != Turn::Hero {
            return;
        }
        self.sync_advice_seats();
        let to_call = self.w.g.current_bet - self.w.g.players[0].bet_in_round;
        let (pot, st, inv, sidx, ml) = self.snapshot(0);
        self.w.apply_human_action(&mut self.rng, action, amount);
        let word = self.action_word(action, to_call);
        self.after(0, word, json!(amount), pot, st, inv, sidx, ml, action == 'f');
    }

    pub fn bot_go(&mut self) {
        if matches!(self.turn(), Turn::Guest(_) | Turn::Local(_)) {
            return;
        }
        self.sync_advice_seats();
        match self.w.need() {
            Need::Bot(seat) if self.away.contains_key(&seat) && self.w.network_seats.contains(&seat) => {
                let to_call = self.w.g.current_bet - self.w.g.players[seat].bet_in_round;
                self.seat_act(seat, if to_call > 0 { "fold" } else { "check" }, json!(0));
            }
            Need::Bot(seat) => {
                let to_call = self.w.g.current_bet - self.w.g.players[seat].bet_in_round;
                let (pot, st, inv, sidx, ml) = self.snapshot(seat);
                let (a, amt) = self.w.bot_step(&mut self.rng);
                let word = self.action_word(a, to_call);
                self.after(seat, word, json!(amt), pot, st, inv, sidx, ml, false);
            }
            Need::NextCard => {
                let (_, _, _, sidx, ml) = self.snapshot(0);
                self.w.next_card(&mut self.rng);
                self.street_traffic(sidx, ml);
                let log: Vec<String> = {
                    let m = &self.w.messages;
                    m[m.len().saturating_sub(5)..].to_vec()
                };
                if matches!(self.w.need(), Need::HandOver | Need::None) && !self.w.hand_in_progress {
                    let pot = self.w.g.pot;
                    self.hand_end(pot, &log);
                } else {
                    self.announce_turn();
                }
                self.flush_advice();
                self.god_sync();
            }
            _ => {}
        }
    }

    pub fn guest_act(&mut self, action: &str, amount: Value) {
        let Turn::Guest(seat) = self.turn() else { return };
        self.seat_act(seat, action, amount);
    }

    pub fn local_act(&mut self, action: &str, amount: Value) {
        let Turn::Local(seat) = self.turn() else { return };
        self.seat_act(seat, action, amount);
    }

    fn seat_act(&mut self, seat: usize, action: &str, amount: Value) {
        self.sync_advice_seats();
        let (pot, st, inv, sidx, ml) = self.snapshot(seat);
        let amt = amount.as_f64().unwrap_or(0.0);
        self.asked = None;
        let amount = json!(amt);
        if !self.w.apply_network_action(&mut self.rng, action, amt) {
            return;
        }
        self.after(seat, action, amount, pot, st, inv, sidx, ml, action.to_lowercase() == "fold");
    }

    pub fn pump(&mut self) -> Vec<ServerEvent> {
        self.server.relay_features = !self.w.fixes.god_all;
        self.server.hold_seats = self.w.fixes.guest_leaves && self.w.fixes.guest_view;
        let evs = self.server.poll();
        let mut voted = false;
        for e in &evs {
            match e {
                ServerEvent::SeatAssigned(id, seat) => {
                    let name = self.server.client_name(id).unwrap_or_default();
                    for s in self.w.network_seats.clone().into_iter().filter(|s| s != seat && self.server.client_for_seat(*s).is_none() && !self.away.contains_key(s)) {
                        self.w.network_seats.retain(|x| *x != s);
                        if !self.w.open_seats.contains(&s) {
                            self.w.open_seats.push(s);
                        }
                        let p = &mut self.w.g.players[s];
                        p.name = crate::window::OPEN_SEAT.into();
                        p.style = self.original[s].1.clone();
                        p.active = false;
                    }
                    if !self.w.network_seats.contains(seat) {
                        self.w.network_seats.push(*seat);
                        self.w.network_seats.sort();
                    }
                    let own: Vec<usize> = self.god_told.iter().copied().filter(|s| s == seat).collect();
                    if !own.is_empty() {
                        let names = self.god_names(&own);
                        self.server.send_to(id, &crate::net::protocol::make_god_mode_seats(&own, &names));
                    }
                    self.w.god_seats.retain(|s| s != seat);
                    let p = &mut self.w.g.players[*seat];
                    p.style = "network_human".into();
                    p.name = name;
                    if !p.hand.is_empty() {
                        let cards = cs(&p.hand);
                        self.server.send_hole_cards(id, &cards);
                    }
                    if self.w.need() == Need::Bot(*seat) && self.asked != Some(*seat) {
                        self.announce_turn();
                    }
                }
                ServerEvent::SeatHeld(s, name) => {
                    self.away.insert(*s, (name.clone(), std::time::Instant::now()));
                    if !self.w.sitting_out.contains(s) {
                        self.w.sitting_out.push(*s);
                    }
                    self.rebuy_wait.remove(s);
                    if self.asked == Some(*s) {
                        self.asked = None;
                    }
                    let text = format!("{name} lost the connection (their seat is held).");
                    self.server.broadcast(&crate::net::protocol::make_chat_message("Table", &text));
                    self.chat_in.push(("Table".into(), text));
                    voted = true;
                }
                ServerEvent::Rejoined(id, seat) => {
                    let seat = *seat;
                    if let Some((name, _)) = self.away.remove(&seat) {
                        self.w.sitting_out.retain(|s| *s != seat);
                        self.resume(seat, &id.clone());
                        let text = format!("{name} is back at the table.");
                        self.server.broadcast(&crate::net::protocol::make_chat_message("Table", &text));
                        self.chat_in.push(("Table".into(), text));
                    }
                }
                ServerEvent::RebuyAnswer(id, amount) => {
                    if let Some(seat) = self.server.seat_of_client(id) {
                        self.rebuy(seat, *amount);
                        voted = true;
                    }
                }
                ServerEvent::ClientDisconnected(_) => {
                    for s in self.w.network_seats.clone() {
                        if self.server.client_for_seat(s).is_none() && !self.away.contains_key(&s) {
                            if self.w.god_seats.contains(&s) {
                                self.w.set_seat_god(s, false);
                            }
                            let who = self.w.g.players[s].name.clone();
                            if self.w.fixes.guest_leaves {
                                let (pot, st, inv, sidx, ml) = self.snapshot(s);
                                if self.asked == Some(s) {
                                    self.asked = None;
                                }
                                if self.w.fold_out(s, &mut self.rng) {
                                    self.after(s, "fold", json!(0), pot, st, inv, sidx, ml, false);
                                }
                                self.w.network_seats.retain(|x| *x != s);
                                if !self.w.open_seats.contains(&s) {
                                    self.w.open_seats.push(s);
                                }
                                self.left.push((s, who.clone()));
                                let p = &mut self.w.g.players[s];
                                p.name = crate::window::OPEN_SEAT.into();
                                p.style = self.original[s].1.clone();
                                p.active = false;
                                self.server.broadcast(&crate::net::protocol::make_chat_message("Table", &format!("{who} left the table.")));
                                voted = true;
                                continue;
                            }
                            self.w.network_seats.retain(|x| *x != s);
                            let (n, st) = self.original[s].clone();
                            let open = self.w.open_seats.contains(&s);
                            self.left.push((s, who));
                            let p = &mut self.w.g.players[s];
                            p.name = if open { crate::window::OPEN_SEAT.into() } else { n };
                            p.style = st;
                            if self.asked == Some(s) {
                                self.asked = None;
                            }
                        }
                    }
                    self.server.broadcast_seat_list();
                }
                ServerEvent::ActionReceived(id, a, amt) => {
                    if let (Some(seat), Some(asked)) = (self.server.seat_of_client(id), self.asked) {
                        if seat == asked {
                            self.guest_act(&a.clone(), amt.clone());
                        }
                    }
                }
                ServerEvent::ChatReceived(id, text) => {
                    let (id, text) = (id.clone(), text.clone());
                    self.mirror_buy_in(&id, &text);
                    if let Some(name) = self.server.client_name(&id) {
                        if !text.starts_with("[buy-in] ") {
                            self.server.broadcast(&crate::net::protocol::make_chat_message(&name, &text));
                        }
                        self.chat_in.push((name, text));
                    }
                }
                ServerEvent::FeatureToggled(name, f) => {
                    let seat = self.w.g.players.iter().position(|p| p.name == *name);
                    let on = |k: &str| f.get(k).and_then(Value::as_bool).unwrap_or(false);
                    if let Some(seat) = seat {
                        self.seat_aids.retain(|(s, _)| *s != seat);
                        self.seat_aids.push((seat, crate::aids::ids_from_features(f)));
                    }
                    if self.aids_off && (on("god_mode") || on("tells")) {
                        if let Some(seat) = seat.filter(|&s| s != 0 && self.w.seat_god_on(s)) {
                            self.w.set_seat_god(seat, false);
                        }
                    } else if let (Some(seat), true) = (seat, self.w.fixes.god_all) {
                        let folded = self.w.hand_in_progress && !self.w.g.players[seat].active;
                        if seat != 0 && self.w.network_seats.contains(&seat) && !(on("god_mode") && folded) {
                            self.w.set_seat_god(seat, on("god_mode"));
                        }
                        if on("tells") {
                            if self.w.g.players[seat].active {
                                self.w.add_assist(name, "Show Tells");
                            }
                        }
                    } else if let Some(seat) = seat {
                        if self.w.g.players[seat].active {
                            if on("god_mode") {
                                self.w.add_assist(name, "God Mode");
                            }
                            if on("tells") {
                                self.w.add_assist(name, "Show Tells");
                            }
                        }
                        if on("god_mode") || on("tells") {
                            if let Some(id) = self.server.client_for_seat(seat) {
                                let by = self.cards_for(seat);
                                self.server.send_all_hole_cards(&id, &by);
                            }
                        }
                    }
                }
                ServerEvent::ColourChosen(id, c) => {
                    if let Some(seat) = self.server.seat_of_client(id) {
                        self.colour_in.push((seat, c.clone()));
                    }
                }
                ServerEvent::Refused(why) => self.refused.push(why.clone()),
                ServerEvent::NewHandVoted(id) => {
                    if let Some(n) = self.server.client_name(id) {
                        let _ = n;
                    }
                    if let Some(seat) = self.server.seat_of_client(id) {
                        if !self.votes.contains(&seat) {
                            self.votes.push(seat);
                        }
                    }
                    voted = true;
                }
                _ => {}
            }
        }
        self.expire_away();
        if self.expire_rebuys() {
            voted = true;
        }
        if !self.votes.is_empty() {
            self.check_votes(voted);
        }
        if evs.iter().any(|e| matches!(e, ServerEvent::SeatAssigned(..) | ServerEvent::ClientDisconnected(_))) {
            self.sync_names(true);
        }
        self.god_sync();
        evs
    }

    pub fn humans(&self) -> Vec<(usize, String)> {
        let mut v = vec![(self.server.host_seat, self.server.host_name.clone())];
        for &s in &self.w.network_seats {
            let out_of_chips = self.w.fixes.guest_view && !self.w.hand_in_progress && self.w.g.players[s].stack <= 0 && !self.rebuy_wait.contains_key(&s);
            if self.server.client_for_seat(s).is_some() && s != self.server.host_seat && !out_of_chips {
                v.push((s, self.w.g.players[s].name.clone()));
            }
        }
        v.sort();
        v
    }

    pub fn vote_host(&mut self) -> Option<Start> {
        let seat = self.server.host_seat;
        if !self.votes.contains(&seat) {
            self.votes.push(seat);
        }
        self.check_votes(true)
    }

    pub fn check_votes(&mut self, broadcast: bool) -> Option<Start> {
        let humans = self.humans();
        self.votes.retain(|s| humans.iter().any(|(h, _)| h == s));
        if self.votes.is_empty() {
            return None;
        }
        let mut waiting: Vec<String> = humans.iter().filter(|(s, _)| !self.votes.contains(s)).map(|(_, n)| n.clone()).collect();
        for s in self.rebuy_wait.keys() {
            let n = format!("{} (out of chips)", self.w.g.players[*s].name);
            waiting.retain(|w| *w != self.w.g.players[*s].name);
            waiting.push(n);
        }
        let ready: Vec<String> = humans.iter().filter(|(s, _)| self.votes.contains(s)).map(|(_, n)| n.clone()).collect();
        if !waiting.is_empty() {
            if broadcast {
                self.server.broadcast_new_hand_votes(&ready, &waiting);
            }
            return None;
        }
        if self.w.hand_in_progress {
            return None;
        }
        self.votes.clear();
        self.server.broadcast_new_hand_votes(&[], &[]);
        Some(self.deal())
    }

    pub fn buy(&mut self, amount: i64) -> Option<String> {
        let t = crate::savegame::buy_chips(&mut self.w, amount)?;
        let st = vec![(0usize, self.w.g.players[0].stack)];
        self.server.broadcast_stack_update(&st);
        Some(t)
    }

    fn mirror_buy_in(&mut self, id: &str, text: &str) {
        if !self.w.fixes.guest_buyin {
            return;
        }
        let Some(rest) = text.strip_prefix("[buy-in] ") else { return };
        let Some(seat) = self.server.seat_of_client(id) else { return };
        let Some(after) = rest.split_once(" bought $").map(|(_, a)| a) else { return };
        let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
        let Ok(amount) = digits.parse::<i64>() else { return };
        if amount <= 0 || self.w.hand_in_progress || seat >= self.w.g.players.len() {
            return;
        }
        let amount = amount.min(1_000_000);
        let p = &mut self.w.g.players[seat];
        p.stack += amount;
        let stack = p.stack;
        if let Some(s) = self.w.g.starting_stacks.get_mut(seat) {
            *s = stack;
        }
        self.server.broadcast_stack_update(&[(seat, stack)]);
    }

    pub fn broadcast_features(&mut self) {
        if self.w.fixes.god_all {
            return;
        }
        let features = json!({"god_mode": self.w.god_mode, "tells": self.w.show_stats, "theory_of_mind": self.w.tom_visible});
        let name = self.w.g.players.first().map(|p| p.name.clone()).unwrap_or_else(|| "Server".into());
        self.server.broadcast_feature_toggle(&name, features);
    }

    pub fn toggle_god(&mut self, on: bool) {
        self.w.toggle_god_mode(on);
        self.broadcast_features();
        self.god_sync();
    }

    pub fn set_seat_god(&mut self, seat: usize, on: bool) {
        if !self.w.fixes.god_all {
            return;
        }
        self.w.set_seat_god(seat, on);
        self.god_sync();
    }

    pub fn god_own_only(&self) -> bool {
        self.w.fixes.god_all && !self.w.local_seats.is_empty()
    }

    pub fn god_figures_of(&self, seat: usize) -> Option<&crate::window::GodFigures> {
        self.god_figs.iter().map(|(_, f)| f).find(|f| f.seat == seat)
    }

    fn god_names(&self, seats: &[usize]) -> Vec<String> {
        seats.iter().filter_map(|&s| self.w.g.players.get(s).map(|p| p.name.clone())).collect()
    }

    pub fn god_sync(&mut self) {
        self.sync_rule();
        if !self.w.fixes.god_all {
            return;
        }
        let seats = self.w.god_on_seats();
        if seats != self.god_told {
            for id in self.server.client_ids() {
                let Some(mine) = self.server.seat_of_client(&id) else { continue };
                let (was, now) = (self.god_told.contains(&mine), seats.contains(&mine));
                if was != now {
                    let own: Vec<usize> = if now { vec![mine] } else { vec![] };
                    let names = self.god_names(&own);
                    self.server.send_to(&id, &crate::net::protocol::make_god_mode_seats(&own, &names));
                }
            }
            self.god_told = seats.clone();
        }
        self.god_cards(&seats);
        let own_only = self.god_own_only();
        let mut keep = vec![];
        for &s in &seats {
            let guest = self.server.client_for_seat(s).filter(|_| s != 0 && self.w.network_seats.contains(&s));
            if !own_only && guest.is_none() {
                continue;
            }
            let key = self.w.god_key(s);
            if let Some(old) = self.god_figs.iter().find(|(k, f)| f.seat == s && *k == key) {
                keep.push(old.clone());
                continue;
            }
            let f = self.w.god_figures(s);
            if let Some(id) = guest {
                self.server.send_to(&id, &crate::net::protocol::make_god_figures(&f));
            }
            keep.push((key, f));
        }
        self.god_figs = keep;
    }

    fn god_cards(&mut self, seats: &[usize]) {
        if !self.w.fixes.guest_view {
            return;
        }
        self.god_sent.retain(|s, _| seats.contains(s));
        if self.aids_off || !self.w.hand_in_progress {
            return;
        }
        for &s in seats {
            let g = &self.w.g;
            if s >= g.players.len() || !g.players[s].active || g.players[s].hand.is_empty() {
                continue;
            }
            let others: std::collections::BTreeSet<usize> = (0..g.players.len()).filter(|&o| o != s && g.players[o].active && g.players[o].hand.len() >= 2).collect();
            self.peek.entry(s).or_default().extend(others.iter().copied());
            let guest = self.server.client_for_seat(s).filter(|_| s != 0 && self.w.network_seats.contains(&s));
            let Some(id) = guest else { continue };
            let sent = self.god_sent.entry(s).or_default();
            if others.is_subset(sent) {
                continue;
            }
            sent.extend(others.iter().copied());
            let mut by: Vec<(usize, Vec<String>)> = vec![(s, cs(&self.w.g.players[s].hand))];
            by.extend(others.iter().map(|&o| (o, cs(&self.w.g.players[o].hand))));
            by.sort();
            self.server.send_all_hole_cards(&id, &by);
        }
    }

    pub fn set_aids_off(&mut self, off: bool) {
        self.aids_off = off;
        if off {
            if self.w.god_mode {
                self.toggle_god(false);
            }
            if self.w.show_stats {
                self.toggle_tells(false);
            }
            if self.w.tom_visible {
                self.w.tom_visible = false;
                self.broadcast_features();
            }
            for s in self.w.god_on_seats() {
                self.set_seat_god(s, false);
            }
        }
        self.sync_rule();
    }

    fn sync_rule(&mut self) {
        let n = self.server.client_ids().len();
        if n == 0 || self.rule_told == Some((self.aids_off, n)) {
            return;
        }
        if !self.w.fixes.aids_seen || (!self.aids_off && self.rule_told.is_none()) {
            return;
        }
        self.server.broadcast(&crate::net::protocol::make_aids_rule(self.aids_off));
        self.rule_told = Some((self.aids_off, n));
    }

    pub fn toggle_tells(&mut self, on: bool) {
        self.w.toggle_stats(on, &mut self.rng);
        self.broadcast_features();
    }

    pub fn toggle_tom(&mut self, on: bool) {
        self.sync_advice_seats();
        self.w.toggle_tom(on, &mut self.rng);
        self.flush_advice();
        self.broadcast_features();
    }

    pub fn set_range_mode(&mut self, mode: &str) {
        self.sync_advice_seats();
        self.w.set_range_mode(mode, &mut self.rng);
        self.flush_advice();
    }

    fn sync_advice_seats(&mut self) {
        let seats: Vec<(usize, String)> = self
            .server
            .get_seats()
            .into_iter()
            .filter(|(s, _)| *s != self.server.host_seat && self.server.client_for_seat(*s).is_some())
            .filter_map(|(s, n)| n.filter(|n| !n.is_empty()).map(|n| (s, n)))
            .collect();
        self.w.tom_advice_seats = seats;
    }

    pub fn flush_advice(&mut self) {
        let out = std::mem::take(&mut self.w.tom_advice_out);
        for (seat, text) in out {
            if let Some(id) = self.server.client_for_seat(seat) {
                self.server.send_tom_advice(&id, &text, "", seat as i64);
            }
        }
    }

    pub fn send_chat(&mut self, text: &str) {
        let name = self.w.g.players[0].name.clone();
        self.server.broadcast(&crate::net::protocol::make_chat_message(&name, text));
    }

    pub fn broadcast_analysis(&mut self, analyses: Vec<Value>) {
        if !analyses.is_empty() {
            let n = self.w.g.hand_number;
            self.server.broadcast_hand_analysis(analyses, n);
        }
    }
}

pub fn summary_of(w: &Window) -> Value {
    let g = &w.g;
    let mut m = Map::new();
    let mut ss = Map::new();
    for (street, rows) in &w.street_stats {
        let list: Vec<Value> = rows
            .iter()
            .map(|r| match r.true_eq {
                None => json!([r.name, Value::Null, 0, 0, r.active, r.hero]),
                Some(t) => match r.range_eq {
                    Some(e) => json!([r.name, t, r.perceived_eq, r.pot_odds, r.active, r.hero, e]),
                    None => json!([r.name, t, r.perceived_eq, r.pot_odds, r.active, r.hero]),
                },
            })
            .collect();
        ss.insert(street.clone(), Value::Array(list));
    }
    m.insert("street_stats".into(), Value::Object(ss));
    let mut sa = Map::new();
    for (street, v) in &w.street_actions {
        sa.insert(street.clone(), json!(v));
    }
    m.insert("street_actions".into(), Value::Object(sa));
    let mut bs = Map::new();
    for (street, b) in &w.board_by_street {
        bs.insert(street.clone(), json!(cs(b)));
    }
    m.insert("board_by_street".into(), Value::Object(bs));
    let mut pr = Map::new();
    for (i, p) in g.players.iter().enumerate() {
        let start = g.starting_stacks.get(i).copied().unwrap_or(p.stack);
        pr.insert(p.name.clone(), json!([start, p.stack, p.stack - start]));
    }
    m.insert("player_results".into(), Value::Object(pr));
    let mut ph = Map::new();
    for p in &g.players {
        if !p.hand.is_empty() {
            ph.insert(p.name.clone(), json!(cs(&p.hand)));
        }
    }
    m.insert("player_hands".into(), Value::Object(ph));
    let mut pb = Map::new();
    for (street, pot) in &w.pot_by_street {
        pb.insert(street.clone(), json!(pot));
    }
    m.insert("made_hands_by_street".into(), crate::hand_text::made_hands_by_street(w));
    m.insert("pot_by_street".into(), Value::Object(pb));
    let folds: Vec<Value> = w
        .fold_streets
        .iter()
        .map(|(st, n)| {
            let eq = w.fold_equity.iter().find(|(_, x, _)| x == n).map(|(_, _, e)| json!(e)).unwrap_or(Value::Null);
            json!([st, n, eq])
        })
        .collect();
    if !folds.is_empty() && w.fixes.guest_view {
        m.insert("folds".into(), Value::Array(folds));
    }
    if !w.rebuys.is_empty() && w.fixes.guest_view {
        m.insert("rebuys".into(), Value::Object(w.rebuys.iter().map(|(n, a)| (n.clone(), json!(a))).collect()));
    }
    Value::Object(m)
}
