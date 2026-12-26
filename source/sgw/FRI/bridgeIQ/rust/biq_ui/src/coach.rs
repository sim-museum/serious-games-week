// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::analysis::{boss_rank, danger_info, finesse_hints, holder_of, holdup_rule_of_seven, side_top_tricks, split_odds, suit_loser_ranks, suit_sym, winners_in_hand, Cons, Layout};
use biq_core::models::*;
use serde_json::Value;
use std::collections::BTreeMap;

const CATALOG: &str = include_str!("../../../bridgeIQ/backend/data/coach/note_catalog.json");

fn rules() -> Vec<Value> {
    serde_json::from_str::<Value>(CATALOG).ok().and_then(|v| v["rules"].as_array().cloned()).unwrap_or_default()
}

fn is_ns(s: Seat) -> bool {
    seat_is_ns(s)
}

fn rch(r: Rank) -> char {
    rank_to_char(r)
}

fn vis(v: &[bool; 4], s: Seat) -> bool {
    v[s as usize]
}

type Vals = BTreeMap<String, String>;
type Feats = BTreeMap<String, Value>;

fn render_template(t: &str, vals: &Vals) -> String {
    let mut out = String::new();
    let mut rest = t;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        match after.find('}') {
            Some(j) => {
                out.push_str(vals.get(&after[..j]).map(|s| s.as_str()).unwrap_or(""));
                rest = &after[j + 1..];
            }
            None => {
                out.push_str(&rest[i..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn fallback(feats: &Feats) -> String {
    match feats.get("role").and_then(|v| v.as_str()) {
        Some("declarer") => "Make a plan before trick one: count winners and losers, then decide trumps, entries and which suit to develop.".into(),
        Some("defender") => "Count declarer's tricks, signal honestly, and decide active vs passive defence before you commit.".into(),
        _ => "Make a plan: count your tricks before you play.".into(),
    }
}

fn longest_combined(declarer: Seat, dummy: Seat, lay: &Layout) -> (Option<Suit>, usize) {
    let (mut best, mut best_n) = (None, 0usize);
    for su in 0..4u8 {
        let n = lay.known[declarer as usize][su as usize].len() + lay.known[dummy as usize][su as usize].len();
        if n > best_n {
            best = Some(su);
            best_n = n;
        }
    }
    (best, best_n)
}

fn play_features(board: &BoardState, seat: Option<Seat>, declarer: Seat, dummy: Seat, contract: &Contract, visible: &[bool; 4], lay: &Layout) -> (Feats, Vals) {
    let mut feats = Feats::new();
    let mut vals = Vals::new();
    feats.insert("phase".into(), "play".into());
    let trump = if contract.suit != NOTRUMP { Some(contract.suit) } else { None };
    feats.insert("trump".into(), if trump.is_some() { "yes" } else { "no" }.into());
    let declarer_side = seat.map_or(true, |s| is_ns(s) == is_ns(declarer));
    feats.insert("role".into(), if declarer_side { "declarer" } else { "defender" }.into());
    let rem = &lay.rem_ranks;
    if vis(visible, declarer) && vis(visible, dummy) {
        let (best, n) = longest_combined(declarer, dummy, lay);
        if let Some(b) = best {
            vals.insert("long_suit".into(), suit_sym(b).into());
            vals.insert("long_n".into(), n.to_string());
        }
    }
    let cons: Cons = [None, None, None, None];
    if declarer_side {
        if let Some(t) = trump {
            vals.insert("trump_sym".into(), suit_sym(t).into());
            let held = if vis(visible, declarer) && vis(visible, dummy) { lay.known[declarer as usize][t as usize].len() + lay.known[dummy as usize][t as usize].len() } else { 0 } as i32;
            let out = (rem[t as usize].len() as i32 - held).max(0);
            vals.insert("out".into(), out.to_string());
            vals.insert("split".into(), if out != 0 { split_odds(out).map(|(s, p)| format!("{s} {p}%")).unwrap_or_else(|| "drawing".into()) } else { "drawing".into() });
            let boss_t = boss_rank(rem, t);
            let holder = holder_of(lay, t, boss_t);
            feats.insert("opp_master_trump".into(), Value::Bool(boss_t.is_some() && holder.is_some_and(|h| h != declarer && h != dummy)));
            if let Some(dg) = danger_info(board, Some(contract), Some(declarer), visible, lay, &cons) {
                if dg.ruff {
                    feats.insert("danger_ruff".into(), Value::Bool(true));
                    vals.insert("danger_seat".into(), seat_to_char(dg.seat).to_string());
                    vals.insert("threat".into(), suit_sym(dg.threat).into());
                }
            }
        } else {
            if let Some(hu) = holdup_rule_of_seven(board, Some(contract), Some(declarer), Some(dummy), visible, lay) {
                if hu.n_total > 0 {
                    feats.insert("holdup".into(), Value::Bool(true));
                    vals.insert("holdup_suit".into(), suit_sym(hu.suit).into());
                    vals.insert("holdup_n".into(), hu.n_total.to_string());
                }
            }
            let ds = danger_info(board, Some(contract), Some(declarer), visible, lay, &cons).map(|d| seat_to_char(d.seat).to_string()).unwrap_or_else(|| "the danger hand".into());
            vals.insert("danger_seat".into(), ds);
        }
        let hints = finesse_hints(Some(declarer), Some(dummy), visible, lay);
        vals.insert("finesse".into(), hints.first().cloned().unwrap_or_default());
    } else {
        vals.insert("set_target".into(), (14 - (6 + contract.level as i32)).to_string());
        if let Some(t) = trump {
            vals.insert("trump_sym".into(), suit_sym(t).into());
        }
    }
    (feats, vals)
}

pub fn is_play_start(board: &BoardState) -> bool {
    board.tricks.is_empty()
}

fn mid_play_note(board: &BoardState, seat: Option<Seat>, declarer: Seat, dummy: Seat, contract: &Contract, visible: &[bool; 4], lay: &Layout) -> String {
    let trump = if contract.suit != NOTRUMP { Some(contract.suit) } else { None };
    let rem = &lay.rem_ranks;
    let ct = board.current_trick.as_ref();
    let trick_cards: Vec<Card> = ct.map(|t| t.cards.clone()).unwrap_or_default();
    let led = trick_cards.first().map(|c| c.suit);
    let on_lead = led.is_none();
    let declarer_side = seat.map_or(true, |s| is_ns(s) == is_ns(declarer));
    if declarer_side {
        if on_lead {
            if let Some(t) = trump {
                if vis(visible, declarer) && vis(visible, dummy) {
                    let held = (lay.known[declarer as usize][t as usize].len() + lay.known[dummy as usize][t as usize].len()) as i32;
                    let out = (rem[t as usize].len() as i32 - held).max(0);
                    let boss_t = boss_rank(rem, t);
                    let holder = holder_of(lay, t, boss_t);
                    let opp_master = boss_t.is_some() && holder.is_some_and(|h| h != declarer && h != dummy);
                    if out > 0 && !opp_master {
                        return format!("Draw the last {out} trump(s), then cash your side winners.");
                    }
                    if out > 0 && opp_master {
                        return "Keep trump control \u{2014} take your winners and concede the master trump late.".into();
                    }
                }
            }
            let cash: Vec<Suit> = (0..4u8)
                .filter(|&su| boss_rank(rem, su).is_some_and(|b| lay.known[declarer as usize][su as usize].contains(&b) || lay.known[dummy as usize][su as usize].contains(&b)))
                .collect();
            if !cash.is_empty() {
                let syms: String = cash.iter().map(|&s| suit_sym(s)).collect();
                return format!("On lead: cash your winners ({syms}) \u{2014} high card from the short hand first.");
            }
            return "On lead: lead toward your high cards or cross for a marked finesse; save entries for the long suit.".into();
        }
        return "Win in the hand that protects your entries; duck when you can spare it to keep communications.".into();
    }
    if on_lead {
        return "On lead: continue your established suit or return partner's; shift only with a clear reason.".into();
    }
    let led = led.unwrap();
    let have_led = seat.is_some_and(|s| !lay.known[s as usize][led as usize].is_empty());
    if !have_led && trump.is_some() {
        return format!("Out of {} \u{2014} ruff if it gains a trick, else pitch a loser and signal.", suit_sym(led));
    }
    let mut pos = 1;
    if let (Some(s), Some(t)) = (seat, ct) {
        if !trick_cards.is_empty() {
            pos = ((s as i32 - t.leader as i32).rem_euclid(4)) + 1;
        }
    }
    match pos {
        2 => "Second hand low \u{2014} keep your honours to capture declarer's, unless you must grab a setting trick.".into(),
        3 => "Third hand high \u{2014} play high to force declarer's honour (finesse against dummy only when it's marked).".into(),
        _ => "Follow suit and signal honestly (attitude/count) so partner can read the position.".into(),
    }
}

pub fn coaching_note_play(board: &BoardState, contract: Option<Contract>, seat: Option<Seat>, visible: &[bool; 4], lay: &Layout) -> String {
    let Some(c) = contract else { return fallback(&Feats::new()) };
    let declarer = c.declarer;
    let dummy = seat_partner(declarer);
    if !is_play_start(board) {
        return mid_play_note(board, seat, declarer, dummy, &c, visible, lay);
    }
    let (feats, vals) = play_features(board, seat, declarer, dummy, &c, visible, lay);
    for r in rules() {
        if r["phase"].as_str() != Some("play") {
            continue;
        }
        let when = r["when"].as_object().cloned().unwrap_or_default();
        if when.iter().all(|(k, v)| feats.get(k) == Some(v)) {
            let text = render_template(r["template"].as_str().unwrap_or(""), &vals);
            if !text.is_empty() {
                return text;
            }
        }
    }
    fallback(&feats)
}

#[derive(Clone, Debug)]
pub struct Step {
    pub trick: usize,
    pub seat: Seat,
    pub card: Card,
    pub step: String,
    pub detail: String,
    pub notes: Vec<String>,
}

impl Step {
    pub fn text(&self) -> String {
        let mut s = format!("Trick {}: {} {}", self.trick, ["North", "East", "South", "West"][self.seat as usize], ctxt(self.card));
        if !self.step.is_empty() {
            s.push_str(&format!(" - {}", self.step));
            if !self.detail.is_empty() {
                s.push_str(&format!(" ({})", self.detail));
            }
        }
        for n in &self.notes {
            s.push_str(&format!(". {n}"));
        }
        s
    }
}

fn ctxt(c: Card) -> String {
    let r = match c.rank {
        0 => "A".to_string(),
        1 => "K".to_string(),
        2 => "Q".to_string(),
        3 => "J".to_string(),
        4 => "10".to_string(),
        r => (14 - r as i32).to_string(),
    };
    format!("{r}{}", suit_to_char(c.suit))
}

fn higher(a: Rank, b: Rank) -> bool {
    a < b
}

struct View {
    decl: Seat,
    dummy: Seat,
    cards0: [Vec<Card>; 4],
    played: std::collections::BTreeSet<(u8, u8)>,
    opp_void: [Vec<Suit>; 4],
}

impl View {
    fn new(h0: [Vec<Card>; 4], decl: Seat) -> View {
        View { decl, dummy: seat_partner(decl), cards0: h0, played: Default::default(), opp_void: Default::default() }
    }
    fn held(&self, seat: Seat, suit: Option<Suit>) -> Vec<Card> {
        self.cards0[seat as usize].iter().copied().filter(|c| !self.played.contains(&(c.suit, c.rank)) && suit.map_or(true, |s| c.suit == s)).collect()
    }
    fn ours(&self, c: Card) -> bool {
        self.cards0[self.decl as usize].contains(&c) || self.cards0[self.dummy as usize].contains(&c)
    }
    fn outstanding(&self, suit: Suit) -> Vec<Rank> {
        (0..13u8).filter(|&r| !self.ours(Card::new(suit, r)) && !self.played.contains(&(suit, r))).collect()
    }
    fn boss(&self, c: Card) -> bool {
        !self.outstanding(c.suit).iter().any(|&r| higher(r, c.rank))
    }
}

fn beats(c: Card, w: Card, trump: Option<Suit>) -> bool {
    if c.suit == w.suit {
        return higher(c.rank, w.rank);
    }
    trump == Some(c.suit)
}

fn winner(cards: &[Card], trump: Option<Suit>) -> usize {
    let mut best = 0;
    for i in 1..cards.len() {
        if beats(cards[i], cards[best], trump) {
            best = i;
        }
    }
    best
}

fn lead_step(v: &View, seat: Seat, c: Card, trump: Option<Suit>) -> (String, String) {
    let other = if seat == v.decl { v.dummy } else { v.decl };
    let out = v.outstanding(c.suit);
    if trump == Some(c.suit) && !out.is_empty() {
        return ("Draw trumps".into(), if out.len() > 1 { format!("{} still out", out.len()) } else { "the last one out".into() });
    }
    if v.boss(c) {
        return ("Cash a winner".into(), String::new());
    }
    let partner_suit = v.held(other, Some(c.suit));
    if trump.is_some() && trump != Some(c.suit) && partner_suit.is_empty() && !v.held(other, trump).is_empty() && !out.is_empty() {
        return ("Ruff in the other hand".into(), format!("{} is void", if other == v.dummy { "dummy" } else { "hand" }));
    }
    let mut honours: Vec<Card> = partner_suit.iter().copied().filter(|x| x.rank <= 4).collect();
    honours.sort_by_key(|x| x.rank);
    for h in honours {
        if v.boss(h) {
            continue;
        }
        let above_out: Vec<Rank> = out.iter().copied().filter(|&r| higher(r, h.rank)).collect();
        let tenace = partner_suit.iter().any(|x| above_out.iter().any(|&r| higher(x.rank, r)));
        if tenace && !higher(c.rank, h.rank) {
            return ("Finesse".into(), format!("leading toward the {}", ctxt(h)));
        }
        if !higher(c.rank, h.rank) {
            return ("Lead toward an honour".into(), format!("the {}", ctxt(h)));
        }
    }
    if partner_suit.iter().any(|&x| v.boss(x)) && !v.boss(c) {
        return (format!("Cross to {}", if other == v.dummy { "dummy" } else { "hand" }), String::new());
    }
    let combined = v.cards0[v.decl as usize].iter().chain(v.cards0[v.dummy as usize].iter()).filter(|k| k.suit == c.suit).count();
    if combined >= 7 && trump != Some(c.suit) {
        return ("Set up a long suit".into(), format!("{combined} cards between the two hands"));
    }
    ("Give up a trick".into(), String::new())
}

fn follow_step(v: &View, seat: Seat, c: Card, trick: &[Card], trump: Option<Suit>, pos: usize) -> (String, String) {
    let lead = trick[0].suit;
    if c.suit != lead {
        if trump == Some(c.suit) {
            return ("Ruff".into(), String::new());
        }
        return ("Discard".into(), if !v.boss(c) { "a loser".into() } else { String::new() });
    }
    let w = winner(trick, trump);
    let wins_now = beats(c, trick[w], trump);
    let partner_winning = w as i64 == pos as i64 - 2;
    let mine = v.held(seat, Some(lead));
    let higher_mine: Vec<Card> = mine.iter().copied().filter(|&x| x != c && higher(x.rank, c.rank)).collect();
    if wins_now && !partner_winning && !higher_mine.is_empty() && !v.boss(c) {
        let gap = v.outstanding(lead).iter().any(|&r| higher(r, c.rank) && higher_mine.iter().any(|x| higher(x.rank, r)));
        if gap && pos == 2 {
            return ("Finesse".into(), format!("the {}, hoping the missing honour is on the right", ctxt(c)));
        }
    }
    if !wins_now && !partner_winning && mine.iter().any(|&x| beats(x, trick[w], trump)) {
        return ("Duck".into(), "keeping the winner for later".into());
    }
    if wins_now && !partner_winning && v.boss(c) {
        return ("Win".into(), String::new());
    }
    (String::new(), String::new())
}

pub fn narrate(hands0: [Vec<Card>; 4], declarer: Seat, trump: Option<Suit>, tricks: &[(Seat, Vec<Card>)]) -> Vec<Step> {
    let mut v = View::new(hands0, declarer);
    let mut steps: Vec<Step> = vec![];
    let ours = [v.decl, v.dummy];
    let sname = |s: Seat| ["North", "East", "South", "West"][s as usize];
    for (t_i, (leader, cards)) in tricks.iter().enumerate() {
        let t_i = t_i + 1;
        let mut trick_steps: Vec<usize> = vec![];
        for (pos, &c) in cards.iter().enumerate() {
            let seat = (leader + pos as u8) % 4;
            if ours.contains(&seat) {
                let (name, det) = if pos == 0 { lead_step(&v, seat, c, trump) } else { follow_step(&v, seat, c, &cards[..pos], trump, pos) };
                steps.push(Step { trick: t_i, seat, card: c, step: name, detail: det, notes: vec![] });
                trick_steps.push(steps.len() - 1);
            } else if pos > 0 && c.suit != cards[0].suit && !v.opp_void[seat as usize].contains(&cards[0].suit) {
                v.opp_void[seat as usize].push(cards[0].suit);
                let what = if trump == Some(cards[0].suit) { "trumps".to_string() } else { ["spades", "hearts", "diamonds", "clubs"][cards[0].suit as usize].to_string() };
                let target = trick_steps.last().copied().or(if steps.is_empty() { None } else { Some(steps.len() - 1) });
                if let Some(i) = target {
                    steps[i].notes.push(format!("{} shows out of {what}", sname(seat)));
                }
            }
            v.played.insert((c.suit, c.rank));
        }
        if cards.len() == 4 && !trick_steps.is_empty() {
            let w = winner(cards, trump);
            let wseat = (leader + w as u8) % 4;
            if let Some(&fi) = trick_steps.iter().find(|&&i| steps[i].step == "Finesse") {
                steps[fi].notes.push(if !ours.contains(&wseat) { "The finesse lost" } else { "The finesse worked" }.into());
            }
            for &i in &trick_steps {
                if steps[i].step == "Cash a winner" && !ours.contains(&wseat) && cards[w].suit != steps[i].card.suit {
                    steps[i].notes.push(format!("{} ruffed it", sname(wseat)));
                }
            }
        }
    }
    steps
}

pub fn line_summary(steps: &[Step], last: usize) -> String {
    let named: Vec<&Step> = steps.iter().filter(|s| !s.step.is_empty()).collect();
    let from = named.len().saturating_sub(last);
    named[from..].iter().map(|s| s.text().split_once(": ").map(|x| x.1.to_string()).unwrap_or_default()).collect::<Vec<_>>().join("; ")
}

pub fn narrate_board(board: &BoardState, contract: Option<Contract>, declarer: Seat) -> Vec<Step> {
    let trump = contract.filter(|c| c.suit != NOTRUMP).map(|c| c.suit);
    let mut tricks: Vec<(Seat, Vec<Card>)> = board.tricks.iter().map(|t| (t.leader, t.cards.clone())).collect();
    if let Some(cur) = &board.current_trick {
        if !cur.cards.is_empty() && !board.tricks.iter().any(|t| t == cur) {
            tricks.push((cur.leader, cur.cards.clone()));
        }
    }
    let mut h0: [Vec<Card>; 4] = Default::default();
    for seat in [declarer, seat_partner(declarer)] {
        let mut cards = board.hands[seat as usize].as_ref().map(|h| h.cards.clone()).unwrap_or_default();
        for (leader, tc) in &tricks {
            for (pos, &card) in tc.iter().enumerate() {
                if (leader + pos as u8) % 4 == seat {
                    cards.push(card);
                }
            }
        }
        if cards.len() != 13 {
            return vec![];
        }
        h0[seat as usize] = cards;
    }
    narrate(h0, declarer, trump, &tricks)
}

pub struct PlanStep {
    pub text: String,
}

pub struct WholeDealPlan {
    pub declarer_side: bool,
    pub target: i32,
    pub top_tricks: Option<i32>,
    pub losers: Option<i32>,
    pub steps: Vec<PlanStep>,
}

impl WholeDealPlan {
    pub fn headline(&self) -> String {
        if self.declarer_side {
            let mut bits = vec![format!("need {}", self.target)];
            if let Some(t) = self.top_tricks {
                bits.push(format!("{t} on top"));
            }
            if let Some(l) = self.losers {
                bits.push(format!("~{l} losers"));
            }
            format!("Declarer plan \u{2014} {}.", bits.join(", "))
        } else {
            format!("Defenders' plan \u{2014} need {} tricks to beat it.", self.target)
        }
    }
}

fn combined_losers(declarer: Seat, dummy: Seat, visible: &[bool; 4], lay: &Layout) -> Option<i32> {
    let mut total = 0;
    let mut seen = false;
    for su in 0..4usize {
        let holds: Vec<&Vec<Rank>> = [declarer, dummy].iter().filter(|&&s| visible[s as usize]).map(|&s| &lay.known[s as usize][su]).collect();
        if holds.is_empty() {
            continue;
        }
        seen = true;
        let mut longer = holds[0];
        for h in &holds {
            if h.len() > longer.len() {
                longer = h;
            }
        }
        total += suit_loser_ranks(longer, &lay.rem_ranks[su]).difference(&winners_in_hand(longer, &lay.rem_ranks[su])).count() as i32;
    }
    if seen {
        Some(total)
    } else {
        None
    }
}

fn declarer_steps(board: &BoardState, contract: &Contract, declarer: Seat, dummy: Seat, visible: &[bool; 4], lay: &Layout, trump: Option<Suit>) -> Vec<PlanStep> {
    let mut steps = vec![];
    let rem = &lay.rem_ranks;
    let mut push = |t: String| steps.push(PlanStep { text: t });
    if trump.is_none() {
        push("No-trump: count sure winners, then build the rest in your longest combined suit before cashing.".into());
        let (su, n) = longest_combined(declarer, dummy, lay);
        if let (Some(su), true) = (su, n >= 6) {
            push(format!("Develop {} ({n} together) for length tricks \u{2014} knock out the high cards while you hold entries.", suit_sym(su)));
        }
        if let Some(hu) = holdup_rule_of_seven(board, Some(contract), Some(declarer), Some(dummy), visible, lay) {
            if hu.n_total > 0 {
                push(format!("Hold up {}A (Rule of 7: duck {}, {} to go) to cut the defence's link.", suit_sym(hu.suit), hu.n_total, hu.remaining));
            }
        }
    } else {
        let t = trump.unwrap();
        let held = (lay.known[declarer as usize][t as usize].len() + lay.known[dummy as usize][t as usize].len()) as i32;
        let out = (rem[t as usize].len() as i32 - held).max(0);
        let boss_t = boss_rank(rem, t);
        let holder = holder_of(lay, t, boss_t);
        let opp = boss_t.is_some() && holder.is_some_and(|h| h != declarer && h != dummy);
        if opp {
            push(format!("An opponent holds the master trump ({}{}) \u{2014} keep trump control; don't blindly draw all {out}.", suit_sym(t), rch(boss_t.unwrap())));
        } else {
            let tail = if out != 0 { split_odds(out).map(|(s, p)| format!(" \u{2014} {s} likely ({p}%)")).unwrap_or_default() } else { String::new() };
            push(format!("Shall I draw trumps? {out} out{tail}. Draw them unless you need a ruff or an entry first."));
        }
        let (su, n) = longest_combined(declarer, dummy, lay);
        if let Some(su) = su {
            if su != t && n >= 7 {
                push(format!("Side length in {} ({n}) \u{2014} set it up and use trumps as entries/ruffs.", suit_sym(su)));
            }
        }
    }
    let cons: Cons = [None, None, None, None];
    if let Some(dg) = danger_info(board, Some(contract), Some(declarer), visible, lay, &cons) {
        let ds = seat_to_char(dg.seat);
        if dg.ruff {
            push(format!("Danger: {ds} is void in {} and can ruff \u{2014} draw trumps before conceding the lead.", suit_sym(dg.threat)));
        } else {
            push(format!("Keep {ds} off lead (can run {}); don't finesse into {ds}.", suit_sym(dg.threat)));
        }
    }
    for h in finesse_hints(Some(declarer), Some(dummy), visible, lay) {
        push(h);
    }
    let mut entries = vec![];
    for (hs, tag) in [(declarer, "your hand"), (dummy, "dummy")] {
        let suits: String = (0..4u8).filter(|&su| boss_rank(rem, su).is_some_and(|b| lay.known[hs as usize][su as usize].contains(&b))).map(suit_sym).collect();
        if !suits.is_empty() {
            entries.push(format!("{tag}: {suits}"));
        }
    }
    if !entries.is_empty() {
        push(format!("Sure entries \u{2014} {}. Cash from the short hand first.", entries.join("; ")));
    }
    steps
}

fn defender_steps(dummy: Seat, visible: &[bool; 4], lay: &Layout, trump: Option<Suit>, set_target: i32) -> Vec<PlanStep> {
    let mut steps = vec![];
    let mut push = |t: String| steps.push(PlanStep { text: t });
    if trump.is_none() {
        push("Defending no-trump: establish your (or partner's) longest suit \u{2014} fourth-best from length, top of a sequence. Count declarer's tricks and hold up your stoppers.".into());
    } else {
        push("Defending a suit contract: cash or set up winners before they're discarded; consider a forcing lead or a ruff. Lead trumps if declarer is cross-ruffing.".into());
    }
    if vis(visible, dummy) {
        let mut long = 0usize;
        for su in 1..4usize {
            if lay.known[dummy as usize][su].len() > lay.known[dummy as usize][long].len() {
                long = su;
            }
        }
        let n = lay.known[dummy as usize][long].len();
        if n >= 5 {
            push(format!("Dummy's long suit is {} ({n}) \u{2014} attack entries or force it before that suit runs.", suit_sym(long as u8)));
        }
    }
    push(format!("You need {set_target} tricks to set it \u{2014} count partner's likely cards from the bidding and signals; signal honestly to share the count."));
    steps
}

pub fn whole_deal_plan(board: &BoardState, contract: Option<Contract>, seat: Option<Seat>, visible: &[bool; 4], lay: &Layout) -> Option<WholeDealPlan> {
    let contract = contract?;
    let declarer = contract.declarer;
    let dummy = seat_partner(declarer);
    let trump = if contract.suit != NOTRUMP { Some(contract.suit) } else { None };
    let target = 6 + contract.level as i32;
    let declarer_side = seat.map_or(true, |s| is_ns(s) == is_ns(declarer));
    if declarer_side {
        if !vis(visible, declarer) || !vis(visible, dummy) {
            return None;
        }
        return Some(WholeDealPlan {
            declarer_side: true,
            target,
            top_tricks: side_top_tricks((declarer, dummy), visible, lay),
            losers: combined_losers(declarer, dummy, visible, lay),
            steps: declarer_steps(board, &contract, declarer, dummy, visible, lay, trump),
        });
    }
    if let Some(s) = seat {
        if !vis(visible, s) {
            return None;
        }
    }
    let set_target = 14 - target;
    Some(WholeDealPlan { declarer_side: false, target: set_target, top_tricks: None, losers: None, steps: defender_steps(dummy, visible, lay, trump, set_target) })
}

pub fn plan_lines(plan: &WholeDealPlan) -> Vec<String> {
    let mut v = vec![plan.headline()];
    for (i, s) in plan.steps.iter().enumerate() {
        v.push(format!("{}. {}", i + 1, s.text));
    }
    v
}
