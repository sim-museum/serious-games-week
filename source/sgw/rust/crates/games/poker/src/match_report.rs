// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cards::Card;
use crate::game::{BLIND_LEVELS, STREETS};
use crate::window::{Ev, Window, OPEN_SEAT};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Fold,
    Check,
    Call,
    Bet,
    Raise,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ActRec {
    pub seat: usize,
    pub street: usize,
    pub kind: Kind,
    pub put: i64,
    pub to: i64,
    pub to_call: i64,
    pub all_in: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SeatRec {
    pub seat: usize,
    pub name: String,
    pub colour: Option<(u8, u8, u8)>,
    pub human: bool,
    pub dealt: bool,
    pub start: i64,
    pub end: i64,
    pub cards: Vec<Card>,
    pub showdown: bool,
    pub folded_on: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StreetEq {
    pub street: String,
    pub actual: Option<f64>,
    pub random: Option<f64>,
    pub ranges: Option<f64>,
    pub players: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PotRec {
    pub label: String,
    pub amount: i64,
    pub winners: Vec<String>,
    pub refund: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Flagged {
    pub street: String,
    pub action: String,
    pub cost: f64,
    pub line: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HandRecord {
    pub number: i64,
    pub blinds: (i64, i64),
    pub button: usize,
    pub sb: usize,
    pub bb: usize,
    pub viewer: usize,
    pub seats: Vec<SeatRec>,
    pub board: Vec<Card>,
    pub actions: Vec<ActRec>,
    pub pots: Vec<PotRec>,
    pub pot_total: i64,
    pub showdown: bool,
    pub equity: Vec<(String, Vec<StreetEq>)>,
    pub story: String,
    pub review: String,
    pub model_text: String,
    pub flagged: Vec<Flagged>,
}

impl HandRecord {
    pub fn seat_named(&self, name: &str) -> Option<&SeatRec> {
        self.seats.iter().find(|s| s.name == name)
    }
    pub fn winners(&self) -> Vec<String> {
        let mut v: Vec<String> = vec![];
        for p in self.pots.iter().filter(|p| !p.refund) {
            for w in &p.winners {
                if !v.contains(w) {
                    v.push(w.clone());
                }
            }
        }
        v
    }
    pub fn last_street(&self) -> usize {
        self.actions.iter().map(|a| a.street).max().unwrap_or(0)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Match {
    pub started: String,
    pub hands: Vec<HandRecord>,
    pub saved_hands: usize,
    pub aid_summary: Vec<String>,
    pub aid_timeline: Vec<String>,
    pub aid_hands: Vec<(i64, String)>,
}

impl Match {
    pub fn upsert(&mut self, h: HandRecord) {
        match self.hands.iter_mut().find(|x| x.number == h.number) {
            Some(x) => *x = h,
            None => {
                if self.hands.is_empty() && self.started.is_empty() {
                    self.started = crate::savegame::local_iso_now().replace('T', " ").chars().take(16).collect();
                }
                self.hands.push(h);
            }
        }
    }
    pub fn clear(&mut self) {
        *self = Match::default();
    }
    pub fn unsaved(&self) -> bool {
        self.hands.len() > self.saved_hands
    }
}

fn street_name(i: usize) -> &'static str {
    STREETS[i.min(STREETS.len() - 1)]
}

fn actions_of(w: &Window, blinds: (i64, i64)) -> Vec<ActRec> {
    let g = &w.g;
    let n = g.players.len();
    let mut bet = vec![0i64; n];
    let start = |i: usize| g.starting_stacks.get(i).copied().unwrap_or(0);
    if g.sb_idx < n {
        bet[g.sb_idx] = start(g.sb_idx).min(blinds.0);
    }
    if g.bb_idx < n {
        bet[g.bb_idx] = start(g.bb_idx).min(blinds.1);
    }
    let mut level = blinds.1;
    let mut street = 0usize;
    let mut out = vec![];
    for (k, e) in w.events.iter().enumerate() {
        let Ev::Act { seat, action, amount, pot, stack, to_call, street: st } = *e else { continue };
        if st != street {
            street = st;
            bet = vec![0; n];
            level = 0;
        }
        let next_pot = w.events[k + 1..].iter().find_map(|e| match e {
            Ev::Act { pot, .. } | Ev::StreetEnd { pot, .. } => Some(*pot),
            Ev::NextCard => None,
        });
        let put = match next_pot {
            Some(p) => (p - pot).max(0),
            None => match action {
                'f' => 0,
                'c' => stack.min(to_call),
                _ => stack.min(amount.max(to_call)),
            },
        };
        let kind = match action {
            'f' => Kind::Fold,
            'c' if to_call <= 0 && put == 0 => Kind::Check,
            'c' => Kind::Call,
            _ if put > to_call && bet[seat.min(n - 1)] + put > level => {
                if level == 0 { Kind::Bet } else { Kind::Raise }
            }
            _ if put == 0 && to_call <= 0 => Kind::Check,
            _ => Kind::Call,
        };
        let s = seat.min(n - 1);
        bet[s] += put;
        level = level.max(bet[s]);
        out.push(ActRec { seat, street: st, kind, put, to: bet[s], to_call, all_in: put > 0 && put >= stack });
    }
    out
}

fn blinds_of(w: &Window) -> (i64, i64) {
    let mut level = w.g.blind_level;
    if level > 0 && w.messages.iter().any(|m| m.contains("BLINDS INCREASE")) {
        level -= 1;
    }
    BLIND_LEVELS[level.min(BLIND_LEVELS.len() - 1)]
}

fn button_of(starts: &[i64], sb: usize) -> usize {
    let n = starts.len().max(1);
    let mut b = (sb + n - 1) % n;
    for _ in 0..n {
        if starts.get(b).copied().unwrap_or(0) > 0 {
            break;
        }
        b = (b + n - 1) % n;
    }
    b
}

pub fn record_from_window(w: &Window, viewer: usize, god_reveal: bool, colour: &dyn Fn(usize) -> Option<(u8, u8, u8)>, model_text: &str) -> Option<HandRecord> {
    let g = &w.g;
    if w.hand_in_progress || g.hand_number <= 0 || w.events.is_empty() || viewer >= g.players.len() {
        return None;
    }
    let n = g.players.len();
    let blinds = blinds_of(w);
    let actions = actions_of(w, blinds);
    let active: Vec<usize> = (0..n).filter(|&i| g.players[i].active && g.players[i].hand.len() >= 2).collect();
    let showdown = active.len() > 1;
    let visible = |i: usize| i == viewer || god_reveal || (showdown && active.contains(&i));
    let hidden: Vec<usize> = (0..n).filter(|&i| !visible(i) && !g.players[i].hand.is_empty()).collect();
    let view = w.redacted_copy(Some(viewer), &hidden);
    let seats: Vec<SeatRec> = g
        .players
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let start = g.starting_stacks.get(i).copied().unwrap_or(p.stack);
            SeatRec {
                seat: i,
                name: p.name.clone(),
                colour: colour(i),
                human: i == viewer || p.style == "human" || p.style == "network_human" || w.network_seats.contains(&i) || w.local_seats.contains(&i),
                dealt: p.hand.len() >= 2 && p.name != OPEN_SEAT,
                start,
                end: p.stack,
                cards: if visible(i) && p.hand.len() >= 2 { p.hand.clone() } else { vec![] },
                showdown: showdown && active.contains(&i),
                folded_on: actions.iter().find(|a| a.seat == i && a.kind == Kind::Fold).map(|a| a.street),
            }
        })
        .collect();
    let pot_total = (0..n).map(|i| g.starting_stacks.get(i).copied().unwrap_or(0).min(if i == g.sb_idx { blinds.0 } else if i == g.bb_idx { blinds.1 } else { 0 })).sum::<i64>() + actions.iter().map(|a| a.put).sum::<i64>();
    let refunded: i64 = w.last_pot_breakdown.iter().filter(|p| p.uncalled).map(|p| p.amount).sum();
    let pot_total = (pot_total - refunded).max(0);
    let pots = w.last_pot_breakdown.iter().map(|p| PotRec { label: p.label.clone(), amount: p.amount, winners: p.winners.clone(), refund: p.uncalled }).collect();
    let equity = seats
        .iter()
        .filter(|s| s.human && !s.cards.is_empty())
        .map(|s| {
            let rows = view
                .street_stats
                .iter()
                .filter_map(|(street, rows)| {
                    let r = rows.iter().find(|r| r.name == s.name && r.active)?;
                    let players = rows.iter().filter(|r| r.active && r.true_eq.is_some()).count();
                    Some(StreetEq { street: street.clone(), actual: r.true_eq, random: r.true_eq.map(|_| r.perceived_eq), ranges: r.range_eq, players })
                })
                .collect::<Vec<_>>();
            (s.name.clone(), rows)
        })
        .filter(|(_, v)| !v.is_empty())
        .collect();
    let story = crate::hand_text::hand_interpretation_now(&view);
    let built = crate::analysis::build(&view, viewer, crate::analysis::Mode::Review);
    let review = built.as_ref().map(crate::analysis::builtin).unwrap_or_default();
    let flagged = built
        .map(|b| {
            b.decisions
                .iter()
                .filter(|d| d.verdict.flagged)
                .map(|d| {
                    let pot = w.pot_by_street.iter().find(|(s, _)| s == d.street).map(|(_, p)| *p).unwrap_or(pot_total);
                    let gap = d.verdict.margin.unwrap_or(d.verdict.equity - 0.5).abs();
                    Flagged { street: d.street.to_string(), action: d.action.clone(), cost: gap * pot as f64, line: d.verdict.line() }
                })
                .collect()
        })
        .unwrap_or_default();
    Some(HandRecord {
        number: g.hand_number,
        blinds,
        button: button_of(&g.starting_stacks, g.sb_idx),
        sb: g.sb_idx,
        bb: g.bb_idx,
        viewer,
        seats,
        board: g.board.clone(),
        actions,
        pots,
        pot_total,
        showdown,
        equity,
        story,
        review,
        model_text: model_text.trim().to_string(),
        flagged,
    })
}

pub fn uncalled_excess(put_in: &[i64]) -> (usize, i64) {
    let Some((top, &most)) = put_in.iter().enumerate().max_by_key(|(_, v)| **v) else { return (0, 0) };
    let second = put_in.iter().enumerate().filter(|(i, _)| *i != top).map(|(_, v)| *v).max().unwrap_or(0);
    (top, (most - second).max(0))
}

pub fn record_from_guest(t: &crate::net::guest::Table, colour: &dyn Fn(usize) -> Option<(u8, u8, u8)>, model_text: &str) -> Option<HandRecord> {
    use serde_json::Value;
    let v = &t.view;
    let me = v.my_seat?;
    if v.in_hand || t.hand_number <= 0 || !v.dealt {
        return None;
    }
    let n = v.n_seats.min(v.seats.len()).max(1);
    let summary = v.summary.as_ref();
    let results = summary.and_then(|s| s.get("player_results")).and_then(Value::as_object);
    let blinds = t.blinds;
    let showdown = v.shown.len() > 1;
    let parse = |cs: &[String]| cs.iter().filter_map(|c| Card::parse(c)).collect::<Vec<Card>>();
    let mut bet = vec![0i64; n];
    let starts: Vec<i64> = (0..n).map(|i| v.start_stacks.get(i).copied().unwrap_or(0)).collect();
    if v.sb < n {
        bet[v.sb] = starts[v.sb].min(blinds.0);
    }
    if v.bb < n {
        bet[v.bb] = starts[v.bb].min(blinds.1);
    }
    let mut stack: Vec<i64> = (0..n).map(|i| starts[i] - bet[i]).collect();
    let mut level = blinds.1;
    let mut street = 0usize;
    let mut actions = vec![];
    for a in &v.acts {
        if a.seat >= n {
            continue;
        }
        if a.street != street {
            street = a.street;
            bet = vec![0; n];
            level = 0;
        }
        let to_call = (level - bet[a.seat]).max(0);
        let put = a.put.min(stack[a.seat]).max(0);
        let kind = match a.action.as_str() {
            "fold" => Kind::Fold,
            "check" => Kind::Check,
            "call" => Kind::Call,
            _ if bet[a.seat] + put > level => {
                if level == 0 { Kind::Bet } else { Kind::Raise }
            }
            _ if put == 0 => Kind::Check,
            _ => Kind::Call,
        };
        let all_in = put > 0 && put >= stack[a.seat];
        stack[a.seat] -= put;
        bet[a.seat] += put;
        level = level.max(bet[a.seat]);
        actions.push(ActRec { seat: a.seat, street: a.street, kind, put, to: bet[a.seat], to_call, all_in });
    }
    let seats: Vec<SeatRec> = (0..n)
        .map(|i| {
            let p = &v.seats[i];
            let (start, end) = results
                .and_then(|r| r.get(&p.name))
                .and_then(|x| Some((x.get(0)?.as_i64()?, x.get(1)?.as_i64()?)))
                .unwrap_or((starts[i], p.stack));
            let visible = i == me || v.shown.contains(&i);
            SeatRec {
                seat: i,
                name: p.name.clone(),
                colour: colour(i),
                human: i == me || p.style == "human" || p.style == "network_human",
                dealt: start > 0 && p.name != OPEN_SEAT,
                start,
                end,
                cards: if visible { parse(&p.hand) } else { vec![] },
                showdown: v.shown.contains(&i),
                folded_on: actions.iter().find(|a| a.seat == i && a.kind == Kind::Fold).map(|a| a.street),
            }
        })
        .collect();
    let mut put_in: Vec<i64> = (0..n).map(|i| starts[i].min(if i == v.sb { blinds.0 } else if i == v.bb { blinds.1 } else { 0 })).collect();
    for a in &actions {
        put_in[a.seat] += a.put;
    }
    let (refund_seat, refund) = if showdown { uncalled_excess(&put_in) } else { (0, 0) };
    let pot_total = put_in.iter().sum::<i64>() - refund;
    let winners: Vec<String> = t.last_winners.iter().filter(|w| **w >= 0 && (**w as usize) < n).map(|w| v.seats[*w as usize].name.clone()).collect();
    let mut pots = vec![PotRec { label: "Pot".into(), amount: pot_total, winners, refund: false }];
    if refund > 0 {
        pots.push(PotRec { label: "Uncalled".into(), amount: refund, winners: vec![v.seats[refund_seat].name.clone()], refund: true });
    }
    let my_name = v.seats[me].name.clone();
    let rows = summary.and_then(|s| s.get("street_stats")).and_then(Value::as_object);
    let mut mine = vec![];
    for st in STREETS {
        let Some(list) = rows.and_then(|r| r.get(st)).and_then(Value::as_array) else { continue };
        let Some(r) = list.iter().filter_map(Value::as_array).find(|r| r.first().and_then(Value::as_str) == Some(my_name.as_str())) else { continue };
        if !r.get(4).and_then(Value::as_bool).unwrap_or(false) {
            continue;
        }
        let actual = r.get(1).and_then(Value::as_f64);
        let players = list.iter().filter_map(Value::as_array).filter(|r| r.get(4).and_then(Value::as_bool).unwrap_or(false) && r.get(1).and_then(Value::as_f64).is_some()).count();
        mine.push(StreetEq { street: st.to_string(), actual, random: actual.and(r.get(2).and_then(Value::as_f64)), ranges: r.get(6).and_then(Value::as_f64), players });
    }
    let equity = if mine.is_empty() { vec![] } else { vec![(my_name, mine)] };
    let hidden: Vec<String> = seats.iter().filter(|s| s.dealt && s.cards.is_empty()).map(|s| s.name.clone()).collect();
    let mut seen: Vec<Card> = seats.iter().flat_map(|s| s.cards.iter().copied()).collect();
    seen.extend(parse(&t.board));
    let story = redact_text(&v.interpretation, &hidden, &seen);
    let review = redact_text(&v.review, &hidden, &seen);
    Some(HandRecord {
        number: t.hand_number,
        blinds,
        button: v.dealer.min(n - 1),
        sb: v.sb,
        bb: v.bb,
        viewer: me,
        seats,
        board: parse(&t.board),
        actions,
        pots,
        pot_total,
        showdown,
        equity,
        story,
        review,
        model_text: model_text.trim().to_string(),
        flagged: vec![],
    })
}

pub fn cards_named(line: &str) -> Vec<Card> {
    let mut out = vec![];
    let chars: Vec<char> = line.chars().collect();
    for i in 0..chars.len().saturating_sub(1) {
        let (r, su) = (chars[i], chars[i + 1]);
        let before_ok = i == 0 || !chars[i - 1].is_alphanumeric();
        let after_ok = i + 2 >= chars.len() || !chars[i + 2].is_alphanumeric();
        if !before_ok || !after_ok || !"AKQJT98765432".contains(r) {
            continue;
        }
        let suit = match su {
            's' | '\u{2660}' => 's',
            'h' | '\u{2665}' => 'h',
            'd' | '\u{2666}' => 'd',
            'c' | '\u{2663}' => 'c',
            _ => continue,
        };
        if let Some(c) = Card::parse(&format!("{r}{suit}")) {
            out.push(c);
        }
    }
    out
}

pub fn redact_text(text: &str, hidden: &[String], seen: &[Card]) -> String {
    text.lines()
        .filter(|l| {
            let t = l.trim_start();
            !hidden.iter().any(|n| t.starts_with(&format!("{n}:")) || t.starts_with(&format!("{n} held")) || t.starts_with(&format!("{n} had")))
        })
        .filter(|l| cards_named(l).iter().all(|c| seen.contains(c)))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerStats {
    pub name: String,
    pub colour: Option<(u8, u8, u8)>,
    pub human: bool,
    pub hands: u32,
    pub vpip: u32,
    pub pfr: u32,
    pub post_aggr: u32,
    pub post_calls: u32,
    pub three_bet_chances: u32,
    pub three_bets: u32,
    pub cbet_chances: u32,
    pub cbets: u32,
    pub faced_bets: u32,
    pub folds_to_bets: u32,
    pub saw_flop: u32,
    pub showdowns: u32,
    pub showdowns_won: u32,
    pub biggest_pot_won: i64,
    pub biggest_loss: i64,
    pub net: i64,
    pub net_bb: f64,
    pub stacks: Vec<(i64, i64)>,
    pub first_stack: i64,
}

pub fn pct(a: u32, b: u32) -> Option<f64> {
    (b > 0).then(|| 100.0 * a as f64 / b as f64)
}

impl PlayerStats {
    pub fn vpip_pct(&self) -> Option<f64> {
        pct(self.vpip, self.hands)
    }
    pub fn pfr_pct(&self) -> Option<f64> {
        pct(self.pfr, self.hands)
    }
    pub fn aggression(&self) -> Option<f64> {
        match (self.post_aggr, self.post_calls) {
            (0, 0) => None,
            (_, 0) => Some(f64::INFINITY),
            (a, c) => Some(a as f64 / c as f64),
        }
    }
    pub fn three_bet_pct(&self) -> Option<f64> {
        pct(self.three_bets, self.three_bet_chances)
    }
    pub fn cbet_pct(&self) -> Option<f64> {
        pct(self.cbets, self.cbet_chances)
    }
    pub fn fold_to_bet_pct(&self) -> Option<f64> {
        pct(self.folds_to_bets, self.faced_bets)
    }
    pub fn wtsd_pct(&self) -> Option<f64> {
        pct(self.showdowns, self.saw_flop)
    }
    pub fn wsd_pct(&self) -> Option<f64> {
        pct(self.showdowns_won, self.showdowns)
    }
    pub fn bb_per_100(&self) -> Option<f64> {
        (self.hands > 0).then(|| 100.0 * self.net_bb / self.hands as f64)
    }
}

pub fn match_stats(hands: &[HandRecord]) -> Vec<PlayerStats> {
    let mut out: Vec<PlayerStats> = vec![];
    let idx = |out: &mut Vec<PlayerStats>, s: &SeatRec| -> usize {
        if let Some(i) = out.iter().position(|p| p.name == s.name) {
            return i;
        }
        out.push(PlayerStats { name: s.name.clone(), colour: s.colour, human: s.human, first_stack: s.start, ..PlayerStats::default() });
        out.len() - 1
    };
    for h in hands {
        let winners = h.winners();
        let pre_raiser = h.actions.iter().filter(|a| a.street == 0 && matches!(a.kind, Kind::Bet | Kind::Raise)).last().map(|a| a.seat);
        let flop_seen = h.board.len() >= 3 && (h.last_street() >= 1 || h.showdown);
        for s in h.seats.iter().filter(|s| s.dealt) {
            let i = idx(&mut out, s);
            let p = &mut out[i];
            if s.colour.is_some() {
                p.colour = s.colour;
            }
            p.human |= s.human;
            p.hands += 1;
            let mine: Vec<&ActRec> = h.actions.iter().filter(|a| a.seat == s.seat).collect();
            if mine.iter().any(|a| a.street == 0 && matches!(a.kind, Kind::Call | Kind::Bet | Kind::Raise)) {
                p.vpip += 1;
            }
            if mine.iter().any(|a| a.street == 0 && matches!(a.kind, Kind::Bet | Kind::Raise)) {
                p.pfr += 1;
            }
            for a in mine.iter().filter(|a| a.street > 0) {
                match a.kind {
                    Kind::Bet | Kind::Raise => p.post_aggr += 1,
                    Kind::Call => p.post_calls += 1,
                    _ => {}
                }
                if a.to_call > 0 {
                    p.faced_bets += 1;
                    if a.kind == Kind::Fold {
                        p.folds_to_bets += 1;
                    }
                }
            }
            let mut raises = 0;
            for a in h.actions.iter().filter(|a| a.street == 0) {
                if a.seat == s.seat && raises == 1 {
                    p.three_bet_chances += 1;
                    if a.kind == Kind::Raise {
                        p.three_bets += 1;
                    }
                    break;
                }
                if matches!(a.kind, Kind::Bet | Kind::Raise) {
                    raises += 1;
                }
                if raises > 1 {
                    break;
                }
            }
            if pre_raiser == Some(s.seat) {
                let mut bet_before = false;
                for a in h.actions.iter().filter(|a| a.street == 1) {
                    if a.seat == s.seat {
                        if !bet_before {
                            p.cbet_chances += 1;
                            if a.kind == Kind::Bet {
                                p.cbets += 1;
                            }
                        }
                        break;
                    }
                    if matches!(a.kind, Kind::Bet | Kind::Raise) {
                        bet_before = true;
                    }
                }
            }
            let in_at_flop = s.folded_on.is_none_or(|st| st >= 1);
            if flop_seen && in_at_flop {
                p.saw_flop += 1;
            }
            if s.showdown {
                p.showdowns += 1;
                if winners.contains(&s.name) {
                    p.showdowns_won += 1;
                }
            }
            let net = s.end - s.start;
            if winners.contains(&s.name) {
                p.biggest_pot_won = p.biggest_pot_won.max(h.pot_total);
            }
            if net < 0 {
                p.biggest_loss = p.biggest_loss.max(-net);
            }
            p.net += net;
            p.net_bb += net as f64 / h.blinds.1.max(1) as f64;
            p.stacks.push((h.number, s.end));
        }
    }
    out
}

pub const MAX_MOMENTS: usize = 12;

#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    pub hand: usize,
    pub reasons: Vec<String>,
}

fn swing(h: &HandRecord) -> Option<(String, f64, String, String)> {
    let mut best: Option<(String, f64, String, String)> = None;
    for (name, rows) in &h.equity {
        for w in rows.windows(2) {
            if let (Some(a), Some(b)) = (w[0].actual, w[1].actual) {
                let d = (b - a) * 100.0;
                if best.as_ref().is_none_or(|x| d.abs() > x.1.abs()) {
                    best = Some((name.clone(), d, w[0].street.clone(), w[1].street.clone()));
                }
            }
        }
    }
    best
}

pub fn key_moments(m: &Match) -> Vec<Moment> {
    let mut picks: Vec<Moment> = vec![];
    let add = |picks: &mut Vec<Moment>, hand: usize, why: String, cap: usize| {
        if let Some(p) = picks.iter_mut().find(|p| p.hand == hand) {
            p.reasons.push(why);
            return true;
        }
        if picks.len() >= cap {
            return false;
        }
        picks.push(Moment { hand, reasons: vec![why] });
        true
    };
    let hs = &m.hands;
    let mut by_pot: Vec<usize> = (0..hs.len()).collect();
    by_pot.sort_by_key(|&i| (std::cmp::Reverse(hs[i].pot_total), hs[i].number));
    let mut by_swing: Vec<(usize, (String, f64, String, String))> = (0..hs.len()).filter_map(|i| swing(&hs[i]).filter(|s| s.1.abs() >= 15.0).map(|s| (i, s))).collect();
    by_swing.sort_by(|a, b| b.1 .1.abs().partial_cmp(&a.1 .1.abs()).unwrap_or(std::cmp::Ordering::Equal));
    let mut costly: Vec<(usize, &Flagged)> = hs.iter().enumerate().flat_map(|(i, h)| h.flagged.iter().map(move |f| (i, f))).collect();
    costly.sort_by(|a, b| b.1.cost.partial_cmp(&a.1.cost).unwrap_or(std::cmp::Ordering::Equal));
    let mut shows: Vec<usize> = (0..hs.len()).filter(|&i| hs[i].showdown && hs[i].seats.iter().filter(|s| s.showdown && !s.cards.is_empty()).count() > 1).collect();
    shows.sort_by_key(|&i| std::cmp::Reverse(hs[i].pot_total));
    for &i in by_pot.iter().take(4) {
        add(&mut picks, i, format!("one of the largest pots (${})", hs[i].pot_total), MAX_MOMENTS);
    }
    for (i, (name, d, a, b)) in by_swing.iter().take(3) {
        add(&mut picks, *i, format!("{name}'s equity went {} by {:.0} points from the {} to the {}", if *d > 0.0 { "up" } else { "down" }, d.abs(), a.to_lowercase(), b.to_lowercase()), MAX_MOMENTS);
    }
    for (i, f) in costly.iter().take(3) {
        add(&mut picks, *i, format!("a costly decision: {} ({}), flagged by the review", f.action, f.street.to_lowercase()), MAX_MOMENTS);
    }
    for &i in shows.iter().take(3) {
        add(&mut picks, i, "the cards were shown at the showdown".into(), MAX_MOMENTS);
    }
    for &i in by_pot.iter().skip(4) {
        if picks.len() >= MAX_MOMENTS {
            break;
        }
        if hs[i].pot_total > hs[i].blinds.0 + hs[i].blinds.1 {
            add(&mut picks, i, format!("a large pot (${})", hs[i].pot_total), MAX_MOMENTS);
        }
    }
    picks.sort_by_key(|p| hs[p.hand].number);
    picks
}

pub fn action_text(h: &HandRecord, a: &ActRec) -> String {
    let name = h.seats.get(a.seat).map(|s| s.name.as_str()).unwrap_or("?");
    let all = if a.all_in { " (all in)" } else { "" };
    match a.kind {
        Kind::Fold => format!("{name} folds"),
        Kind::Check => format!("{name} checks"),
        Kind::Call => format!("{name} calls ${}{all}", a.put),
        Kind::Bet => format!("{name} bets ${}{all}", a.to),
        Kind::Raise => format!("{name} raises to ${}{all}", a.to),
    }
}

pub fn street_of(i: usize) -> &'static str {
    street_name(i)
}
