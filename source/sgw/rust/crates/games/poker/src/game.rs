// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cards::{evaluate, handtype, Card, Deck};
use crate::rng::PyRandom;

pub const STARTING_STACK: i64 = 200;
pub const HANDS_PER_BLIND_LEVEL: i64 = 10;
pub const BLIND_LEVELS: [(i64, i64); 10] =
    [(1, 2), (2, 4), (3, 6), (5, 10), (10, 20), (15, 30), (25, 50), (50, 100), (75, 150), (100, 200)];
pub const STREETS: [&str; 4] = ["Preflop", "Flop", "Turn", "River"];

#[derive(Clone, Debug)]
pub struct Player {
    pub name: String,
    pub style: String,
    pub stack: i64,
    pub hand: Vec<Card>,
    pub active: bool,
    pub bet_in_round: i64,
    pub actions_this_round: i64,
    pub total_invested: i64,
}

impl Player {
    pub fn new(name: &str, style: &str) -> Player {
        Player {
            name: name.to_string(),
            style: style.to_string(),
            stack: STARTING_STACK,
            hand: vec![],
            active: true,
            bet_in_round: 0,
            actions_this_round: 0,
            total_invested: 0,
        }
    }
    pub fn reset_for_hand(&mut self) {
        self.hand.clear();
        self.active = true;
        self.bet_in_round = 0;
        self.actions_this_round = 0;
        self.total_invested = 0;
    }
}

#[derive(Clone, Debug)]
pub struct SidePot {
    pub label: String,
    pub amount: i64,
    pub eligible: Vec<usize>,
    pub cap_level: i64,
    pub floor_level: i64,
}

pub fn build_side_pots(players: &[Player]) -> Vec<SidePot> {
    let active: Vec<usize> = (0..players.len()).filter(|&i| players[i].active).collect();
    let mut levels: Vec<i64> = players.iter().map(|p| p.total_invested).filter(|&x| x > 0).collect();
    levels.sort();
    levels.dedup();
    let mut raw: Vec<SidePot> = vec![];
    let mut prev = 0;
    for &level in &levels {
        let band: i64 = players.iter().map(|p| p.total_invested.min(level) - p.total_invested.min(prev)).sum();
        if band > 0 {
            let eligible = active.iter().copied().filter(|&i| players[i].total_invested >= level).collect();
            raw.push(SidePot { label: String::new(), amount: band, eligible, cap_level: level, floor_level: prev });
        }
        prev = level;
    }
    let mut merged: Vec<SidePot> = vec![];
    for band in raw {
        if let Some(last) = merged.last_mut() {
            if last.eligible == band.eligible {
                last.amount += band.amount;
                last.cap_level = band.cap_level;
                continue;
            }
        }
        merged.push(band);
    }
    for (i, p) in merged.iter_mut().enumerate() {
        p.label = if i == 0 { "Main pot".to_string() } else { format!("Side pot {i}") };
    }
    merged
}

pub type Policy<'a> = dyn FnMut(&mut Game, usize, &mut PyRandom) -> (char, i64) + 'a;

pub struct Game {
    pub players: Vec<Player>,
    pub deck: Deck,
    pub board: Vec<Card>,
    pub pot: i64,
    pub dealer_idx: usize,
    pub current_bet: i64,
    pub street_idx: usize,
    pub raises_this_round: i64,
    pub hand_number: i64,
    pub blind_level: usize,
    pub last_raise_size: i64,
    pub sb_idx: usize,
    pub bb_idx: usize,
    pub starting_stacks: Vec<i64>,
    pub current_player_idx: usize,
    pub log: Vec<String>,
    pub include_stats: bool,
    pub action_log: Vec<String>,
    pub hand_in_progress: bool,
    pub clock: Option<fn() -> String>,
    pub showdown: Vec<String>,
    pub summary: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quit;

pub trait Ui {
    fn act(&mut self, g: &mut Game, seat: usize, rng: &mut PyRandom) -> Result<(char, i64), Quit>;
    fn after_street(&mut self, _g: &mut Game, _rng: &mut PyRandom) -> Result<(), Quit> {
        Ok(())
    }
    fn after_hand(&mut self, _g: &mut Game, _rng: &mut PyRandom) -> Result<(), Quit> {
        Ok(())
    }
    fn game_over(&mut self, _g: &mut Game, _won: bool) -> Result<(), Quit> {
        Ok(())
    }
    fn flush(&mut self, _g: &mut Game) {}
}

struct PolicyUi<'a, 'b> {
    p: &'a mut Policy<'b>,
}
impl Ui for PolicyUi<'_, '_> {
    fn act(&mut self, g: &mut Game, seat: usize, rng: &mut PyRandom) -> Result<(char, i64), Quit> {
        Ok((self.p)(g, seat, rng))
    }
}

fn fmt_cards(c: &[Card]) -> String {
    c.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")
}

impl Game {
    pub fn new(players: Vec<Player>) -> Game {
        let n = players.len();
        Game {
            players,
            deck: Deck::new(),
            board: vec![],
            pot: 0,
            dealer_idx: 0,
            current_bet: 0,
            street_idx: 0,
            raises_this_round: 0,
            hand_number: 0,
            blind_level: 0,
            last_raise_size: BLIND_LEVELS[0].1,
            sb_idx: n,
            bb_idx: n,
            starting_stacks: vec![],
            current_player_idx: 0,
            log: vec![],
            include_stats: false,
            action_log: vec![],
            hand_in_progress: false,
            clock: None,
            showdown: vec![],
            summary: vec![],
        }
    }

    pub fn bb_amount(&self) -> i64 {
        BLIND_LEVELS[self.blind_level].1
    }
    pub fn count_active(&self) -> usize {
        self.players.iter().filter(|p| p.active).count()
    }
    pub fn count_active_with_chips(&self) -> usize {
        self.players.iter().filter(|p| p.active && p.stack > 0).count()
    }
    pub fn reset_game(&mut self) {
        for p in &mut self.players {
            p.stack = STARTING_STACK;
            p.active = true;
        }
        self.hand_number = 0;
        self.blind_level = 0;
    }

    fn log(&mut self, s: impl Into<String>) {
        self.log.push(s.into());
    }
    fn log_act(&mut self, s: impl Into<String>) {
        let s = s.into();
        self.action_log.push(s.clone());
        self.log.push(s);
    }

    pub fn deal_hand(&mut self, rng: &mut PyRandom, policy: &mut Policy) {
        let _ = self.deal_hand_ui(rng, &mut PolicyUi { p: policy });
    }

    pub fn deal_hand_ui(&mut self, rng: &mut PyRandom, ui: &mut dyn Ui) -> Result<(), Quit> {
        let r = self.deal_hand_inner(rng, ui);
        ui.flush(self);
        r
    }

    fn deal_hand_inner(&mut self, rng: &mut PyRandom, ui: &mut dyn Ui) -> Result<(), Quit> {
        for p in &mut self.players {
            p.reset_for_hand();
            if p.stack <= 0 {
                p.active = false;
            }
        }
        if self.players[0].stack <= 0 {
            return ui.game_over(self, false);
        }
        if self.count_active() < 2 {
            return ui.game_over(self, true);
        }
        self.hand_number += 1;
        self.hand_in_progress = true;
        self.action_log.clear();
        self.log(format!("\n{}", "=".repeat(60)));
        if let Some(clock) = self.clock {
            let line = format!("HAND #{} - {}", self.hand_number, clock());
            self.log(line);
            self.log("=".repeat(60));
        }
        self.deck = Deck::new();
        self.deck.shuffle(rng);
        self.board.clear();
        self.pot = 0;
        self.current_bet = 0;
        self.street_idx = 0;
        self.raises_this_round = 0;
        self.starting_stacks = self.players.iter().map(|p| p.stack).collect();

        let n = self.players.len();
        self.dealer_idx = (self.dealer_idx + 1) % n;
        while !self.players[self.dealer_idx].active {
            self.dealer_idx = (self.dealer_idx + 1) % n;
        }
        let active: Vec<usize> = (0..n).filter(|&i| self.players[i].active).collect();
        for _ in 0..2 {
            for &i in &active {
                let c = self.deck.deal(1)[0];
                self.players[i].hand.push(c);
            }
        }
        self.log(format!("Dealer: {}", self.players[self.dealer_idx].name));
        self.log("Hole Cards Dealt:");
        for &i in &active {
            self.log(format!("  {}: {}", self.players[i].name, fmt_cards(&self.players[i].hand)));
        }
        let mut sb = (self.dealer_idx + 1) % n;
        while !self.players[sb].active {
            sb = (sb + 1) % n;
        }
        let mut bb = (sb + 1) % n;
        while !self.players[bb].active {
            bb = (bb + 1) % n;
        }
        self.sb_idx = sb;
        self.bb_idx = bb;
        let (sb_amount, bb_amount) = BLIND_LEVELS[self.blind_level];
        self.post_blind(sb, sb_amount);
        self.post_blind(bb, bb_amount);
        self.current_bet = bb_amount;

        if self.hand_number % HANDS_PER_BLIND_LEVEL == 0 && self.blind_level < BLIND_LEVELS.len() - 1 {
            self.blind_level += 1;
            let (a, b) = BLIND_LEVELS[self.blind_level];
            self.log_act(format!("*** BLINDS INCREASE: ${a}/${b} (next hand) ***"));
        }

        let played = (|| -> Result<(), Quit> {
            if self.run_betting_round((bb + 1) % n, rng, ui)? {
                while self.street_idx < STREETS.len() - 1 {
                    self.next_street(rng);
                    ui.after_street(self, rng)?;
                    if self.count_active_with_chips() <= 1 {
                        continue;
                    }
                    if !self.run_betting_round((self.dealer_idx + 1) % n, rng, ui)? {
                        break;
                    }
                }
            }
            Ok(())
        })();
        self.hand_in_progress = false;
        played?;
        self.end_hand();
        ui.after_hand(self, rng)
    }

    fn post_blind(&mut self, i: usize, amount: i64) {
        let p = &mut self.players[i];
        let amount = p.stack.min(amount);
        p.stack -= amount;
        p.bet_in_round = amount;
        p.total_invested += amount;
        self.pot += amount;
        let name = p.name.clone();
        self.log_act(format!("{name} posts ${amount}"));
    }

    fn run_betting_round(&mut self, start_idx: usize, rng: &mut PyRandom, ui: &mut dyn Ui) -> Result<bool, Quit> {
        let bb_amount = self.bb_amount();
        self.raises_this_round = 0;
        self.last_raise_size = bb_amount;
        for p in &mut self.players {
            p.actions_this_round = 0;
        }
        let mut idx = start_idx;
        let n = self.players.len();
        loop {
            if self.count_active() < 2 {
                return Ok(false);
            }
            let mut nxt = None;
            for k in 0..n {
                let j = (idx + k) % n;
                let p = &self.players[j];
                if !(p.active && p.stack > 0) {
                    continue;
                }
                let to_call = self.current_bet - p.bet_in_round;
                if to_call <= 0 && (p.actions_this_round > 0 || self.count_active_with_chips() <= 1) {
                    continue;
                }
                nxt = Some(j);
                break;
            }
            let Some(nxt) = nxt else { return Ok(true) };
            self.current_player_idx = nxt;
            let (action, amount) = ui.act(self, nxt, rng)?;
            self.process_action(nxt, action, amount);
            idx = (nxt + 1) % n;
        }
    }

    fn process_action(&mut self, i: usize, action: char, amount: i64) {
        let to_call = self.current_bet - self.players[i].bet_in_round;
        let name = self.players[i].name.clone();
        if action == 'f' {
            self.players[i].active = false;
            self.log_act(format!("{name}: Folds"));
        } else if action == 'r' {
            if self.raises_this_round >= 4 {
                let p = &mut self.players[i];
                let amt = p.stack.min(to_call);
                p.stack -= amt;
                p.bet_in_round += amt;
                p.total_invested += amt;
                self.pot += amt;
                self.log_act(format!("{name}: Calls ${amt} (cap)"));
            } else {
                let bb_amount = self.bb_amount();
                let min_raise_above = bb_amount.max(self.last_raise_size);
                let min_total = to_call + min_raise_above;
                let mut actual_raise = amount.max(min_total);
                let p = &mut self.players[i];
                if p.stack <= actual_raise {
                    actual_raise = p.stack;
                }
                p.stack -= actual_raise;
                p.bet_in_round += actual_raise;
                p.total_invested += actual_raise;
                let new_raise_size = (p.bet_in_round - self.current_bet).max(0);
                self.current_bet = self.current_bet.max(p.bet_in_round);
                self.pot += actual_raise;
                let allin = if p.stack == 0 { " (ALL-IN)" } else { "" };
                let line = format!("{name}: Raises to ${}{allin}", p.bet_in_round);
                self.log_act(line);
                self.raises_this_round += 1;
                if new_raise_size >= min_raise_above {
                    self.last_raise_size = new_raise_size;
                }
                for (j, q) in self.players.iter_mut().enumerate() {
                    if j != i {
                        q.actions_this_round = 0;
                    }
                }
            }
        } else if to_call > 0 {
            let p = &mut self.players[i];
            let amt = p.stack.min(to_call);
            p.stack -= amt;
            p.bet_in_round += amt;
            p.total_invested += amt;
            self.pot += amt;
            let allin = if p.stack == 0 { " (ALL-IN)" } else { "" };
            self.log_act(format!("{name}: Calls ${amt}{allin}"));
        } else {
            self.log_act(format!("{name}: Checks"));
        }
        self.players[i].actions_this_round += 1;
    }

    fn next_street(&mut self, rng: &mut PyRandom) {
        for p in &mut self.players {
            p.bet_in_round = 0;
        }
        self.current_bet = 0;
        self.street_idx += 1;
        let street = STREETS[self.street_idx];
        let k = if street == "Flop" { 3 } else { 1 };
        let cards = self.deck.deal(k);
        self.board.extend(cards);
        self.log_act(format!("--- {street} ---"));
        if self.include_stats {
            let s = crate::bots::stats_block(self, rng);
            self.log(s);
        }
        self.log(format!("Board: {}", fmt_cards(&self.board)));
    }

    fn end_hand(&mut self) {
        let n = self.players.len();
        let active: Vec<usize> = (0..n).filter(|&i| self.players[i].active).collect();
        let side_pots = build_side_pots(&self.players);
        let mut total_won = vec![0i64; n];
        self.showdown.clear();
        self.summary.clear();
        let mut lines: Vec<String> = vec![];
        if active.len() == 1 {
            let w = active[0];
            for pot in &side_pots {
                if pot.amount != 0 {
                    self.players[w].stack += pot.amount;
                    total_won[w] += pot.amount;
                }
            }
            let net = total_won[w] - self.players[w].total_invested;
            let name = self.players[w].name.clone();
            self.log_act(format!("{name} wins ${net}!"));
            self.log(format!("Winner: {name} - ${net} (others folded)"));
            lines.push(format!("  {name} wins ${net} (others folded)"));
        } else {
            while self.board.len() < 5 {
                let c = self.deck.deal(1);
                self.board.extend(c);
            }
            let mut ranks = vec![0u32; n];
            for &i in &active {
                let mut cs = self.players[i].hand.clone();
                cs.extend(self.board.iter().copied());
                let r = evaluate(&cs);
                ranks[i] = r;
                let name = self.players[i].name.clone();
                let (c0, c1) = (self.players[i].hand[0], self.players[i].hand[1]);
                self.showdown.push(format!("    {name}: [{c0}] [{c1}] - {}", handtype(r)));
                self.log_act(format!("{name}: {}", handtype(r)));
            }
            let mut winners: Vec<usize> = vec![];
            for (pi, pot) in side_pots.iter().enumerate() {
                let amount = pot.amount;
                if amount <= 0 {
                    continue;
                }
                if pot.eligible.is_empty() {
                    let prev = if pi > 0 { side_pots[pi - 1].cap_level } else { 0 };
                    for j in 0..n {
                        let ti = self.players[j].total_invested;
                        let share = ti.min(pot.cap_level) - ti.min(prev);
                        if share > 0 {
                            self.players[j].stack += share;
                            total_won[j] += share;
                        }
                    }
                    self.log(format!("  {}: ${amount} refunded (no active claimant)", pot.label));
                    continue;
                }
                if pot.eligible.len() == 1 {
                    let sole = pot.eligible[0];
                    let ti = self.players[sole].total_invested;
                    let sole_share = ti.min(pot.cap_level) - ti.min(pot.floor_level);
                    self.players[sole].stack += amount;
                    total_won[sole] += amount;
                    let name = self.players[sole].name.clone();
                    if sole_share == amount {
                        self.log(format!("  {}: ${amount} returned to {name} (uncalled)", pot.label));
                        lines.push(format!("  {}: ${amount} returned to {name} (uncalled)", pot.label));
                    } else {
                        if !winners.contains(&sole) {
                            winners.push(sole);
                        }
                        self.log(format!("  {}: ${amount} -> {name} (uncontested)", pot.label));
                        lines.push(format!("  {}: ${amount} -> {name}", pot.label));
                    }
                    continue;
                }
                let best = pot.eligible.iter().map(|&i| ranks[i]).max().unwrap();
                let pot_winners: Vec<usize> = pot.eligible.iter().copied().filter(|&i| ranks[i] == best).collect();
                let cnt = pot_winners.len() as i64;
                let share = amount.div_euclid(cnt);
                let remainder = amount - share * cnt;
                for (k, &w) in pot_winners.iter().enumerate() {
                    let got = share + if k == 0 { remainder } else { 0 };
                    self.players[w].stack += got;
                    total_won[w] += got;
                    if !winners.contains(&w) {
                        winners.push(w);
                    }
                }
                let names: Vec<String> = pot_winners.iter().map(|&w| self.players[w].name.clone()).collect();
                self.log(format!("  {}: ${amount} -> {}", pot.label, names.join(", ")));
                lines.push(format!(
                    "  {}: ${amount} -> {}{}",
                    pot.label,
                    names.join(", "),
                    if pot_winners.len() > 1 { " (split)" } else { "" }
                ));
            }
            if !winners.is_empty() {
                let msgs: Vec<String> = winners
                    .iter()
                    .map(|&w| format!("{} (${})", self.players[w].name, total_won[w] - self.players[w].total_invested))
                    .collect();
                self.log(format!("WINNER: {}!", msgs.join(", ")));
                lines.push(format!("\n  >>> Winner: {} <<<", msgs.join(", ")));
            }
        }
        self.log("Final Stacks:");
        for i in 0..n {
            self.log(format!("  {}: ${}", self.players[i].name, self.players[i].stack));
        }
        self.log("Hand Results (Gain/Loss):");
        for i in 0..n {
            let change = self.players[i].stack - self.starting_stacks[i];
            let name = self.players[i].name.clone();
            if change > 0 {
                self.log(format!("  {name}: +${change}"));
            } else if change < 0 {
                self.log(format!("  {name}: -${}", change.abs()));
            } else {
                self.log(format!("  {name}: $0 (broke even)"));
            }
        }
        self.street_idx = 4;
        self.current_player_idx = usize::MAX;
        if side_pots.len() == 1 {
            lines.retain(|l| !l.starts_with("  Main pot"));
        }
        self.summary = lines;
    }
}
