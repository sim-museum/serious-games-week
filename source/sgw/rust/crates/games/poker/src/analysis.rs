// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cards::{evaluate, Card};
use crate::equity::{calc_equity_hidden, calc_equity_perfect};
use crate::game::{BLIND_LEVELS, STREETS};
use crate::hand_text::{made_name, preflop_category, rank_name, start_name};
use crate::rng::PyRandom;
use crate::window::{Ev, Window};
use iq_llm::{AnalysisRequest, Config, LlmError, Question, Transcript};
use serde_json::{json, Value};

pub const LABEL: &str = "Local language model";

pub const MAX_DECISIONS: usize = 10;

const EQUITY_ITERATIONS: i64 = 400;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Player,
    Review,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Price {
    Free,
    Over,
    Close,
    Under,
}

pub const CLOSE: f64 = 0.05;
pub const STRONG: f64 = 0.60;
pub const HINDSIGHT_SWING: f64 = 0.30;
pub const WEAK: f64 = 0.40;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Verdict {
    pub equity: f64,
    pub basis: String,
    pub actual: Option<f64>,
    pub need: Option<f64>,
    pub margin: Option<f64>,
    pub price: Price,
    pub spr: f64,
    #[serde(deserialize_with = "de_static")]
    pub taken: Word,
    pub character: String,
    #[serde(deserialize_with = "de_static_opt")]
    pub expected: Option<Word>,
    pub flagged: bool,
    pub decides: bool,
    pub hand: String,
    pub against: String,
    pub vs: String,
    #[serde(default = "yes")]
    pub can_raise: bool,
}

fn yes() -> bool {
    true
}

impl Verdict {
    pub fn compute(taken: &'static str, to_call: i64, pot: i64, stack: i64, equity: f64) -> Verdict {
        let (call, pot_eff) = effective_call(to_call, pot, stack);
        let need = (call > 0).then(|| call as f64 / (pot_eff + call) as f64);
        let margin = need.map(|n| equity - n);
        let price = match margin {
            None => Price::Free,
            Some(m) if m >= CLOSE => Price::Over,
            Some(m) if m <= -CLOSE => Price::Under,
            Some(_) => Price::Close,
        };
        let spr = stack as f64 / pot.max(1) as f64;
        let (character, flagged): (&str, bool) = match (taken, price) {
            ("fold", Price::Over) => ("over-fold (folded with enough equity)", true),
            ("fold", Price::Free) => ("folded when checking was free", true),
            ("fold", _) => ("fold (the price was not met)", false),
            ("call", Price::Under) => ("calling under the price", true),
            ("call", Price::Free) if equity >= STRONG => ("passive (checked with strong equity)", true),
            ("call", Price::Free) => ("check (nothing to call)", false),
            ("call", _) if equity >= STRONG => ("passive (called with strong equity)", true),
            ("call", _) => ("call (price met or close)", false),
            ("raise", _) if equity < WEAK => ("bluff or semi-bluff (raised with weak equity)", true),
            ("raise", _) if equity >= STRONG => ("value bet or raise (strong equity)", false),
            _ => ("raise with medium equity", false),
        };
        let expected = match price {
            Price::Over => Some("call"),
            Price::Under => Some("fold"),
            _ => None,
        };
        let all_in = call > 0 && call >= stack;
        let behind = (stack - call).max(0) as f64 / (pot_eff + call).max(1) as f64;
        let decides = all_in || (call > 0 && behind < 1.0);
        Verdict {
            equity,
            basis: "random hands".into(),
            actual: None,
            need,
            margin,
            price,
            spr,
            taken,
            character: character.to_string(),
            expected,
            flagged,
            decides,
            hand: String::new(),
            against: "random hands".into(),
            vs: "random hands".into(),
            can_raise: stack > call,
        }
        .raise_possible(true)
    }

    pub fn raise_possible(mut self, others_can_answer: bool) -> Verdict {
        self.can_raise = self.can_raise && others_can_answer;
        if !self.can_raise && self.character.starts_with("passive") {
            self.character = if self.need.is_some() { "call (no raise was possible)".into() } else { "check (no raise was possible)".into() };
            self.flagged = false;
        }
        self
    }

    pub fn on_river(mut self, river: bool) -> Verdict {
        if river && self.need.is_some() {
            self.decides = true;
        }
        self
    }

    pub fn described(mut self, hand: impl Into<String>, against: impl Into<String>) -> Verdict {
        self.hand = hand.into();
        self.against = against.into();
        self
    }

    pub fn versus(mut self, vs: impl Into<String>) -> Verdict {
        self.vs = vs.into();
        self
    }

    pub fn with_basis(mut self, basis: impl Into<String>, actual: Option<f64>) -> Verdict {
        self.basis = basis.into();
        self.actual = actual;
        self
    }

    pub fn computed_rating(&self) -> Option<&'static str> {
        let m = self.margin?.abs();
        match (self.taken, self.price) {
            ("call", Price::Under) | ("fold", Price::Over) => Some(if self.decides && m >= 0.10 { "mistake" } else { "dubious" }),
            _ => None,
        }
    }

    pub fn plain(&self, rating: &str) -> Vec<String> {
        let eq = pct(self.equity);
        let hand = if self.hand.is_empty() { "your hand".to_string() } else { self.hand.clone() };
        let gap = |m: f64| -> String {
            let pts = (m * 100.0).abs().round();
            if m.abs() < CLOSE {
                "close to the price".into()
            } else if m < 0.0 {
                format!("{pts:.0} points short")
            } else {
                format!("{pts:.0} points more than the price")
            }
        };
        let (head, mut why) = match (self.computed_rating(), self.need, self.margin) {
            (Some(c), Some(n), Some(m)) => {
                let cost = if self.taken == "call" { "Calling cost" } else { "Calling would have cost" };
                let mut w = format!("{cost} {} of the final pot (the price). Against {}, {hand} wins about {eq}: {}.", pct(n), self.against, gap(m));
                let head = if self.decides {
                    format!("{}: the price decides this one.", cap(c))
                } else {
                    w.push_str(if self.taken == "fold" {
                        " With deep stacks the hand could also have won more on later streets (implied odds), so the fold is dubious, not a clear mistake."
                    } else {
                        " With deep stacks the call can still pay if you win more on later streets (implied odds), so it is dubious, not a clear mistake."
                    });
                    format!("{}.", cap(c))
                };
                (head, w)
            }
            (_, Some(n), Some(m)) => (
                format!("{}.", cap(rating)),
                format!("Calling {} {} of the final pot (the price). Against {}, {hand} wins about {eq}: {}.", if self.taken == "call" { "cost" } else { "would have cost" }, pct(n), self.against, gap(m)),
            ),
            _ => (format!("{}.", cap(rating)), format!("Nothing to call. Against {}, {hand} wins about {eq}.", self.against)),
        };
        if self.flagged && self.computed_rating().is_none() {
            why.push_str(match self.character.as_str() {
                c if c.starts_with("passive") => " With that much, a bet or raise would win more than checking or calling.",
                c if c.starts_with("bluff") => " Raising with that little is a bluff or semi-bluff: it needs folds.",
                c if c.starts_with("folded when checking") => " Folding when checking was free gives the pot away.",
                _ => "",
            });
        }
        let mut out = vec![head, why];
        if let Some(a) = self.actual {
            out.push(format!("Hindsight: against the actual cards you had {}. The rating uses only what you could know.", pct(a)));
        }
        out
    }

    pub fn brief(&self, rating: &str) -> Vec<String> {
        let eq = pct(self.equity);
        let hand = if self.hand.is_empty() { "your hand".to_string() } else { self.hand.clone() };
        let gap = |m: f64| -> String {
            let pts = (m * 100.0).abs().round();
            if m.abs() < CLOSE {
                "close".into()
            } else if m < 0.0 {
                format!("{pts:.0} points short")
            } else {
                format!("{pts:.0} points over")
            }
        };
        let mut line = match (self.computed_rating(), self.need, self.margin) {
            (Some(c), Some(n), Some(m)) => {
                let why = if self.decides { "the price decides" } else { "deep stacks leave implied odds" };
                format!("{} ({why}): {hand}, {eq} equity vs {}; pot odds need {} ({}).", cap(c), self.vs, pct(n), gap(m))
            }
            (_, Some(n), Some(m)) => format!("{}: {hand}, {eq} equity vs {}; pot odds need {} ({}).", cap(rating), self.vs, pct(n), gap(m)),
            _ => format!("{}: nothing to call; {hand}, {eq} equity vs {}.", cap(rating), self.vs),
        };
        if self.flagged && self.computed_rating().is_none() {
            line.push_str(match self.character.as_str() {
                c if c.starts_with("passive") => " Strong enough to bet or raise for value.",
                c if c.starts_with("bluff") => " A bluff: it needs folds.",
                c if c.starts_with("folded when checking") => " Never fold when you can check.",
                _ => "",
            });
        }
        let mut out = vec![line];
        if let Some(a) = self.actual.filter(|a| (a - self.equity).abs() >= HINDSIGHT_SWING) {
            out.push(format!("Hindsight (not rated): {} vs the actual cards.", pct(a)));
        }
        out
    }

    fn eq_text(&self) -> String {
        format!("equity {} against {}", pct(self.equity), self.basis)
    }

    fn actual_text(&self) -> String {
        match self.actual {
            Some(a) => format!("; result: {} against the actual cards (hindsight, not used for the rating)", pct(a)),
            None => String::new(),
        }
    }

    fn spr_word(&self) -> &'static str {
        if self.spr < 4.0 {
            "low: stacks are committed quickly"
        } else if self.spr <= 10.0 {
            "medium"
        } else {
            "high: deep stacks, room to manoeuvre"
        }
    }

    fn price_word(&self) -> &'static str {
        match self.price {
            Price::Over => "over the price",
            Price::Under => "under the price",
            Price::Close => "close to the price",
            Price::Free => "nothing to call",
        }
    }

    pub fn price_text(&self) -> String {
        match (self.need, self.margin) {
            (Some(n), Some(m)) => format!(
                "{} vs {} needed: margin {:+.0} points, {}{}",
                self.eq_text(),
                pct(n),
                m * 100.0,
                self.price_word().to_uppercase(),
                match self.price {
                    Price::Over => " (a call or raise is right, a fold is a mistake)",
                    Price::Under => " (a fold is right unless a raise wins the pot at once)",
                    _ => " (either is acceptable)",
                }
            ),
            _ => format!("{}; nothing to call, so there is no price (checking or betting is free; folding is wrong)", self.eq_text()),
        }
    }

    pub fn line(&self) -> String {
        let p = match (self.need, self.margin) {
            (Some(n), Some(m)) => format!("{} vs {} needed, margin {:+.0} points, {}", self.eq_text(), pct(n), m * 100.0, self.price_word()),
            _ => format!("{}, nothing to call", self.eq_text()),
        };
        format!("computed: {p}; line: {}; SPR {:.1}{}", self.character, self.spr, self.actual_text())
    }

    pub fn contradiction(&self, best: &str, rating: &str) -> Option<String> {
        if best == "raise" && !self.can_raise {
            return Some("the model prefers raise, but no raise was possible (the call took the player's last chips, or nobody left could call a raise)".into());
        }
        match (self.expected, best) {
            (Some("call"), "fold") | (Some("fold"), "call") => {
                return Some(format!("the model prefers {best}, but the computed facts say {} ({})", self.expected.unwrap(), self.price_word()));
            }
            _ => {}
        }
        if self.price == Price::Free && best == "fold" {
            return Some("the model prefers fold, but there was nothing to call".into());
        }
        if self.flagged && rating == "good" {
            return Some(format!("the model rates it good, but the computed line is flagged: {}", self.character));
        }
        None
    }
}

pub fn effective_call(to_call: i64, pot: i64, stack: i64) -> (i64, i64) {
    let call = to_call.min(stack).max(0);
    (call, pot - (to_call - call))
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn range_words(action: &str) -> &'static str {
    match action {
        a if a.starts_with("5-bet") => "re-raising again and again before the flop (premium hands only",
        a if a.starts_with("4-bet") => "re-raising a re-raise before the flop (",
        a if a.starts_with("3-bet") => "re-raising before the flop (",
        a if a.starts_with("opened") => "raising before the flop (",
        a if a.starts_with("called") => "calling before the flop (",
        _ => "acting this way (",
    }
}

fn short_ranges(ranges: &[crate::window::RangeNote]) -> String {
    let kind = |r: &crate::window::RangeNote| -> &'static str {
        if r.action.is_empty() || r.notation.starts_with('(') {
            return "full";
        }
        match r.action.as_str() {
            a if a.starts_with("5-bet") => "premium",
            a if a.starts_with("4-bet") => "4-bet",
            a if a.starts_with("3-bet") => "3-bet",
            a if a.starts_with("opened") => "opening",
            a if a.starts_with("called") => "calling",
            _ => "",
        }
    };
    let and = |v: Vec<String>| match v.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => v.join(""),
    };
    let k0 = ranges.first().map(kind).unwrap_or("");
    if ranges.len() > 1 && ranges.iter().all(|r| kind(r) == k0) {
        let names: Vec<String> = ranges.iter().map(|r| format!("{}'s", r.name)).collect();
        return if k0.is_empty() { format!("{} ranges", and(names)) } else { format!("{} {k0} ranges", and(names)) };
    }
    and(ranges.iter().map(|r| if kind(r).is_empty() { format!("{}'s range", r.name) } else { format!("{}'s {} range", r.name, kind(r)) }).collect())
}

fn street_words(street: &str) -> String {
    if street == "Preflop" { "preflop".into() } else { format!("on the {}", street.to_lowercase()) }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DecisionInfo {
    pub qid: String,
    pub event: usize,
    #[serde(deserialize_with = "de_static")]
    pub street: Word,
    pub action: String,
    pub verdict: Verdict,
    pub spot: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Built {
    pub request: AnalysisRequest,
    pub decisions: Vec<DecisionInfo>,
    pub hero_name: String,
    pub hand_number: i64,
    pub position: &'static str,
    pub cache_key: String,
    pub books: Option<iq_books::Background>,
}

const ROLE: &str = "You are a careful no-limit hold'em coach reviewing one finished hand. Use ONLY the numbered \
transcript and the engine facts under each event; never invent cards, bets or numbers. Chips are given in dollars \
and in big blinds (BB). Pot odds: calling C into a pot of P needs equity of at least C / (P + C) to break even, so \
if the equity listed is clearly above the equity needed a call or raise is correct and a fold is a mistake; if it is \
clearly below, a fold is correct unless a raise would win the pot at once. Checking when there is nothing to call is \
the 'call' answer. The equity numbers are Monte Carlo estimates against random opponent hands, so treat a gap of \
less than 5 points as close. Facts marked COMPUTED are calculated by the program, not estimated: take them as true and never contradict \
them. Before the flop there are no board cards: for a Preflop decision talk only about the position, the stacks, the \
action before the player, the hand's class and range, and the price, never about draws, outs, made hands or board \
texture. Answer each question with the exact JSON shape requested. Be brief and to the point, in the words club \
players use at the table (pot odds, equity, range, value bet, bluff, SPR, position): one short sentence per answer, \
no lists, no repeating the facts back.";

pub const PREFLOP_RULE: &str = " This is a PRE-FLOP decision: no board card is dealt yet. Judge it only by the position, the effective stack, the action before the player, the hand's class (and the range it belongs to) and the price; do not mention draws, outs, made hands or board texture.";

const POSTFLOP_WORDS: [&str; 7] = ["outs", "draw", "draws", "drawing", "board", "boards", "texture"];

pub fn fits_preflop(text: &str) -> bool {
    let t = text.to_lowercase();
    !t.contains("made hand") && !t.split(|c: char| !c.is_alphanumeric()).any(|w| POSTFLOP_WORDS.contains(&w))
}

pub fn position_words(pos: &str) -> &'static str {
    match pos {
        "BTN" => "the button: you act last on every street after the flop",
        "CO" => "the cutoff: only the button and the blinds act after you",
        "MP" => "middle position: several players still act after you",
        "UTG" => "under the gun: first to act before the flop, everyone else acts after you",
        "SB" => "the small blind: half a blind is in already, and you act first on every street after the flop",
        "BB" => "the big blind: a full blind is in already, and you act last before the flop",
        _ => "your seat",
    }
}

pub fn class_words(class: &str) -> &'static str {
    match class {
        "premium pair" => "one of the strongest starting hands: raise, and re-raise a raise, from any seat",
        "high pair" => "a raising hand from any seat; against a re-raise it is often a call or a fold",
        "medium pair" | "small pair" => "plays best cheaply, hoping for three of a kind; calling a raise for that needs deep stacks (about 15 times the call behind)",
        "big slick" | "big slick offsuit" => "a premium hand: raise, and usually re-raise",
        "suited broadway" | "broadway" => "good for raising from late seats and for calling one raise when you act after the raiser",
        "suited connector" | "suited one-gapper" => "a speculative hand: play it cheaply, from late seats, with deep stacks",
        "suited ace" => "playable from late seats, weak against a raise",
        "ace-rag" => "often beaten by a better ace: fold it from early seats and against raises",
        _ => "a fold from most seats",
    }
}

pub fn positions(w: &Window) -> Vec<&'static str> {
    let g = &w.g;
    let n = g.players.len();
    let mut out = vec![""; n];
    if n == 0 {
        return out;
    }
    let dealt: Vec<bool> = (0..n).map(|i| dealt_in(w, i)).collect();
    let (sb, bb) = (g.sb_idx, g.bb_idx);
    if sb < n {
        out[sb] = "SB";
    }
    if bb < n {
        out[bb] = "BB";
    }
    if bb >= n {
        return out;
    }
    let rest: Vec<usize> = (1..n).map(|k| (bb + k) % n).filter(|&s| s != sb && s != bb && dealt[s]).collect();
    let k = rest.len();
    for (i, &s) in rest.iter().enumerate() {
        out[s] = if i + 1 == k {
            "BTN"
        } else if i + 2 == k {
            "CO"
        } else if i == 0 {
            "UTG"
        } else {
            "MP"
        };
    }
    out
}

fn cards_text(c: &[Card]) -> String {
    c.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")
}

fn bb_text(chips: i64, bb: i64) -> String {
    let x = chips as f64 / bb.max(1) as f64;
    if (x - x.round()).abs() < 0.05 {
        format!("{} BB", x.round() as i64)
    } else {
        format!("{x:.1} BB")
    }
}

fn dollars(chips: i64, bb: i64) -> String {
    format!("${chips} ({})", bb_text(chips, bb))
}

pub fn texture(board: &[Card]) -> String {
    if board.len() < 3 {
        return "no board yet".into();
    }
    let mut parts: Vec<String> = vec![];
    let mut suits = [0usize; 4];
    let mut ranks = [0usize; 13];
    for c in board {
        suits[c.suit() as usize] += 1;
        ranks[c.rank() as usize] += 1;
    }
    let ms = *suits.iter().max().unwrap();
    parts.push(
        match (board.len(), ms) {
            (3, 3) => "monotone (a flush is already possible)",
            (3, 2) => "two suits (a flush draw is possible)",
            (3, _) => "three different suits (no flush draw)",
            (_, m) if m >= 5 => "five cards of one suit (a flush is on the board)",
            (_, 4) => "four cards of one suit (a flush needs one card of it)",
            (_, 3) => "three cards of one suit (a flush draw is possible)",
            _ => "no flush draw",
        }
        .into(),
    );
    let top_count = *ranks.iter().max().unwrap();
    if top_count >= 2 {
        let paired: Vec<String> = (0..13)
            .rev()
            .filter(|&r| ranks[r] >= 2)
            .map(|r| format!("{}s", rank_name(crate::cards::RANKS[r] as char)))
            .collect();
        let kind = if top_count >= 4 { "quads" } else if top_count == 3 { "trips" } else { "paired" };
        parts.push(format!("{kind} ({})", paired.join(", ")));
    } else {
        parts.push("unpaired".into());
    }
    let mut have = [false; 14];
    for r in 0..13 {
        have[r + 1] = ranks[r] > 0;
    }
    have[0] = ranks[12] > 0;
    let best = (0..=9).map(|s| (s..s + 5).filter(|&i| have[i]).count()).max().unwrap_or(0);
    parts.push(
        match best {
            0..=2 => "disconnected (few straight draws)",
            3 => "connected (straight draws are possible)",
            _ => "very connected (a straight is possible or close)",
        }
        .into(),
    );
    let high = board.iter().map(|&c| c.rank()).max().unwrap();
    parts.push(format!("{} high", rank_name(crate::cards::RANKS[high as usize] as char)));
    parts.join(", ")
}

fn dealt_in(w: &Window, seat: usize) -> bool {
    let Some(p) = w.g.players.get(seat) else { return false };
    !p.hand.is_empty()
        || w.events.iter().any(|e| matches!(e, Ev::Act { seat: s, .. } if *s == seat))
        || w.messages.iter().any(|m| m.strip_prefix(p.name.as_str()).is_some_and(|r| r.starts_with(" posts $")))
}

fn street_board(w: &Window, street: usize) -> Vec<Card> {
    let n = [0usize, 3, 4, 5][street.min(3)];
    w.g.board.iter().take(n).copied().collect()
}

fn pct(x: f64) -> String {
    format!("{:.0}%", x * 100.0)
}

fn street_row<'a>(w: &'a Window, street: &str, name: &str) -> Option<&'a crate::window::SummaryRow> {
    w.street_stats.iter().find(|(k, _)| k == street).and_then(|(_, rows)| rows.iter().find(|r| r.name == name))
}

pub fn build(w: &Window, hero: usize, mode: Mode) -> Option<Built> {
    let g = &w.g;
    if hero >= g.players.len() || g.hand_number <= 0 || g.players[hero].hand.is_empty() {
        return None;
    }
    let hero_name = g.players[hero].name.clone();
    let bb = g.bb_amount();
    let sb = BLIND_LEVELS[g.blind_level.min(BLIND_LEVELS.len() - 1)].0;
    let pos = positions(w);
    let showdown_hands = w.at_showdown;
    let see = |seat: usize| -> bool { mode == Mode::Review || seat == hero || showdown_hands };

    let mut t = Transcript::new(
        "Texas hold'em, no limit, six-handed cash table",
        format!("blinds ${sb}/${bb}, everybody started the session with $200, no ante"),
    );
    for (i, p) in g.players.iter().enumerate() {
        let start = g.starting_stacks.get(i).copied().unwrap_or(p.stack);
        let who = if i == hero { format!("{} (THE ANALYSED PLAYER)", p.name) } else { p.name.clone() };
        let cards = if p.hand.is_empty() && !dealt_in(w, i) {
            "not dealt in this hand".to_string()
        } else if p.hand.is_empty() {
            "hole cards not known to the analysed player".to_string()
        } else if see(i) {
            format!("hole cards {}", cards_text(&p.hand))
        } else {
            "hole cards not known to the analysed player".to_string()
        };
        let place = if pos[i].is_empty() { String::new() } else { format!("{}, ", pos[i]) };
        t = t.player(format!("Seat {}", i + 1), format!("{who}: {place}stack {}, {cards}", dollars(start, bb)));
    }
    t = t.note(format!("Hand number {}. The analysed player is {hero_name} ({}).", g.hand_number, pos[hero]));
    t = t.note(match mode {
        Mode::Review => "Review mode: every dealt hand is shown (hindsight); judge each decision by what the player could know then.".to_string(),
        Mode::Player => "Only the analysed player's cards and the hands shown at a showdown are known.".to_string(),
    });
    t = t.note("Equity figures: 'equity now' is the analysed player's chance to win against the opponents' ranges as the game's Theory of Mind read them at that moment from their actions (named in the fact; random hands only when no range was recorded), so it judges the decision by what the player could know then; 'result' is the equity against the actual cards (hindsight, not for the rating); 'street snapshot' is the engine's number at the end of that street's betting against the opponents' real hands (review mode only).");

    t = t.note("COMPUTED facts under each hero decision are exact: equity vs the equity needed (pot odds) with the margin and 'over/under the price' (within 5 points is close); the line's character (passive = checked or called with 60% or more equity; bluff = raised with under 40%; over-fold = folded with enough equity); SPR = the hero's stack divided by the pot.");

    let blind_lines: Vec<&String> = w.messages.iter().filter(|m| m.contains(" posts $")).take(2).collect();
    for l in &blind_lines {
        t.event(format!("Blind: {l}"), &[("street", "Preflop")]);
    }

    let action_lines: Vec<&String> = w
        .messages
        .iter()
        .filter(|m| {
            m.split_once(": ").is_some_and(|(_, r)| {
                r == "Folds" || r == "Checks" || r.starts_with("Calls $") || r.starts_with("Raises to $") || r.starts_with("All-in $")
            })
        })
        .collect();
    let mut active: Vec<bool> = (0..g.players.len()).map(|i| dealt_in(w, i)).collect();
    let mut decisions: Vec<DecisionInfo> = vec![];
    let mut acts_seen = 0usize;
    let mut act_no = 0usize;
    let mut street_log: Vec<String> = vec![];
    let (sb_amt, bb_amt) = BLIND_LEVELS[g.blind_level.min(BLIND_LEVELS.len() - 1)];
    let mut street_bet: Vec<i64> = (0..g.players.len()).map(|i| if i == g.sb_idx { sb_amt } else if i == g.bb_idx { bb_amt } else { 0 }).collect();
    let mut left: Vec<i64> = (0..g.players.len()).map(|i| (g.starting_stacks.get(i).copied().unwrap_or(g.players[i].stack) - street_bet[i]).max(0)).collect();
    for (i, b) in street_bet.iter_mut().enumerate() {
        *b = (*b).min(g.starting_stacks.get(i).copied().unwrap_or(*b));
    }
    for (k, e) in w.events.iter().enumerate() {
        match *e {
            Ev::Act { seat, action, amount, pot, stack, to_call, street } => {
                acts_seen += 1;
                let put = match action {
                    'f' => 0,
                    'r' => (amount - street_bet[seat]).clamp(0, stack),
                    _ => to_call.min(stack).max(0),
                };
                let others_can_answer = (0..g.players.len()).any(|s| s != seat && active[s] && left[s] > 0);
                left[seat] = (stack - put).max(0);
                street_bet[seat] += put;
                let line = action_lines.get(act_no).copied();
                act_no += 1;
                let st = STREETS[street.min(3)];
                let name = &g.players[seat].name;
                let who = if seat == hero { format!("{name} (THE ANALYSED PLAYER, {})", pos[seat]) } else { format!("{name} ({})", pos[seat]) };
                let mut verdict: Option<Verdict> = None;
                let (verb, short) = verb_of(line, &g.players[seat].name, action, amount, to_call, stack, bb);
                let mut spot: Vec<String> = vec![];
                let mut facts: Vec<(String, String)> = vec![
                    ("street".into(), st.into()),
                    ("pot before the action".into(), dollars(pot, bb)),
                    ("amount to call".into(), if to_call > 0 { dollars(to_call, bb) } else { "$0 (nothing to call)".into() }),
                    ("stack before the action".into(), dollars(stack, bb)),
                ];
                if to_call > 0 {
                    let (call, pot_eff) = effective_call(to_call, pot, stack);
                    let need = call as f64 / (pot_eff + call).max(1) as f64;
                    let short = if call < to_call { format!(" (all the player has; ${} of the bet goes back)", to_call - call) } else { String::new() };
                    facts.push(("pot odds".into(), format!("call ${call}{short} into ${pot_eff} needs {} equity to break even", pct(need))));
                }
                if seat == hero {
                    let board = street_board(w, street);
                    let hand_now = if board.len() >= 3 { made_name(&g.players[hero].hand, &board) } else { start_name(&g.players[hero].hand) };
                    let opps = (0..g.players.len()).filter(|&s| s != hero && active[s]).count().max(1);
                    let mut rng = PyRandom::new((g.hand_number as u128) * 1000 + k as u128);
                    let rec = w.decision_ranges.iter().find(|d| d.event == k && d.seat == hero);
                    let mut against = format!("{opps} random hand{}", if opps == 1 { "" } else { "s" });
                    let mut vs = against.clone();
                    let (eq, basis, basis_fact) = match rec.and_then(|d| d.equity.map(|e| (d, e))) {
                        Some((d, e)) if !d.ranges.is_empty() => {
                            let names: Vec<String> = d
                                .ranges
                                .iter()
                                .map(|r| {
                                    if r.action.is_empty() { format!("{}'s Theory of Mind map", r.name) } else { format!("{}'s Theory of Mind map ({})", r.name, r.action) }
                                })
                                .collect();
                            let detail: Vec<String> = d
                                .ranges
                                .iter()
                                .map(|r| {
                                    let (top, more) = crate::tom::map_top(&r.map, 8);
                                    format!("{}: most likely {}{} (from the range {}; each hand class counted by its weight)", r.name, if top.is_empty() { "any hand".to_string() } else { top.join(", ") }, if more { ", ..." } else { "" }, r.notation)
                                })
                                .collect();
                            let list = match names.split_last() {
                                Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
                                _ => names.join(""),
                            };
                            let words: Vec<String> = d
                                .ranges
                                .iter()
                                .map(|r| {
                                    if r.action.is_empty() || r.notation.starts_with('(') {
                                        return format!("any hand {} may hold (no action yet)", r.name);
                                    }
                                    let (top, more) = crate::tom::map_top(&r.map, 8);
                                    let w = range_words(&r.action).trim_end_matches(" (").trim_end_matches('(');
                                    let w = w.replace(" (premium hands only", ": premium hands only");
                                    if top.is_empty() {
                                        format!("the hands {} plays after {w} ({})", r.name, r.notation)
                                    } else {
                                        format!("the hands the Theory of Mind map gives {} after {w} (most likely {}{})", r.name, top.join(", "), if more { ", ..." } else { "" })
                                    }
                                })
                                .collect();
                            against = match words.split_last() {
                                Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
                                _ => words.join(""),
                            };
                            vs = short_ranges(&d.ranges);
                            (e, list, Some(detail.join("; ")))
                        }
                        _ => (calc_equity_hidden(&g.players[hero].hand, &board, EQUITY_ITERATIONS, opps, &mut rng), format!("random hands ({opps} opponent(s))"), None),
                    };
                    let villains: Vec<Vec<Card>> = (0..g.players.len()).filter(|&s| s != hero && active[s] && see(s)).map(|s| g.players[s].hand.clone()).collect();
                    let actual = (villains.len() == opps && !villains.iter().any(|h| h.is_empty()))
                        .then(|| calc_equity_perfect(&g.players[hero].hand, &villains, &board, EQUITY_ITERATIONS, &mut rng));
                    facts.push(("HERO DECISION".into(), format!("yes; {} opponent(s) still in the hand", opps)));
                    if !board.is_empty() {
                        facts.push(("board now".into(), format!("{} ({})", cards_text(&board), texture(&board))));
                    }
                    facts.push(("hero hand now".into(), format!("{} {}", cards_text(&g.players[hero].hand), hand_now)));
                    facts.push(("equity now".into(), format!("{} against {basis}", pct(eq))));
                    if let Some(bf) = basis_fact {
                        facts.push(("opponents' ranges (Theory of Mind, at this moment)".into(), bf));
                    }
                    if let Some(a) = actual {
                        facts.push(("result (hindsight, not for the rating)".into(), format!("{} against the actual cards", pct(a))));
                    }
                    let taken = if short.starts_with("folds") { "fold" } else if short.starts_with("raises") { "raise" } else { "call" };
                    let v = Verdict::compute(taken, to_call, pot, stack, eq).raise_possible(others_can_answer).with_basis(basis, actual).on_river(street >= 3).described(hand_now.clone(), against).versus(vs);
                    spot = spot_lines(w, hero, street, &board, &hand_now, &street_log, &active, to_call, pot, stack, bb);
                    facts.push(("the spot in plain words".into(), spot.join(" ")));
                    let vid = decisions.len() + 1;
                    facts.push((format!("COMPUTED d{vid} equity vs price"), v.price_text()));
                    facts.push((format!("COMPUTED d{vid} line character"), v.character.clone()));
                    if !v.can_raise {
                        let why = if stack <= to_call { "the call took all the player's chips" } else { "every other player still in was all in" };
                        facts.push((format!("COMPUTED d{vid} legal actions"), format!("fold or call only: no raise was possible ({why})")));
                    }
                    facts.push((format!("COMPUTED d{vid} SPR"), format!("{:.1} (hero stack ${stack} / pot ${pot}): {}", v.spr, v.spr_word())));
                    verdict = Some(v);
                    if let Some(r) = street_row(w, st, name) {
                        if mode == Mode::Review && r.active {
                            if let Some(te) = r.true_eq {
                                facts.push((
                                    "street snapshot (end of this street's betting)".into(),
                                    format!("{} against the opponents' real hands; the player's own estimate {}", pct(te), pct(r.perceived_eq)),
                                ));
                            }
                        }
                    }
                }
                let text = format!("{st}: {who} {verb}");
                let fr: Vec<(&str, &str)> = facts.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
                let n = t.event(text, &fr);
                if seat == hero {
                    let d = decisions.len() + 1;
                    decisions.push(DecisionInfo { qid: format!("d{d}"), event: n, street: st, action: short.clone(), verdict: verdict.take().expect("hero verdict"), spot: std::mem::take(&mut spot) });
                }
                street_log.push(if seat == hero { format!("you {short}") } else { format!("{name} ({}) {short}", pos[seat]) });
                if action == 'f' {
                    active[seat] = false;
                }
            }
            Ev::StreetEnd { street, pot } => {
                street_log.clear();
                street_bet.iter_mut().for_each(|b| *b = 0);
                let next = street + 1;
                let still = active.iter().filter(|&&a| a).count();
                if next < STREETS.len() && still > 1 {
                    let board = street_board(w, next);
                    if board.len() >= 3 {
                        let mut facts: Vec<(String, String)> = vec![
                            ("board".into(), format!("{} ({})", cards_text(&board), texture(&board))),
                            ("pot".into(), dollars(pot, bb)),
                            ("players still in".into(), g.players.iter().enumerate().filter(|(i, _)| active[*i]).map(|(_, p)| p.name.clone()).collect::<Vec<_>>().join(", ")),
                        ];
                        if active[hero] {
                            facts.push(("hero hand".into(), format!("{} {}", cards_text(&g.players[hero].hand), made_name(&g.players[hero].hand, &board))));
                        }
                        let fr: Vec<(&str, &str)> = facts.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
                        t.event(format!("{} dealt: {}", STREETS[next], cards_text(&board[board.len() - if next == 1 { 3 } else { 1 }..])), &fr);
                    }
                }
            }
            Ev::NextCard => {}
        }
    }
    if acts_seen == 0 || decisions.is_empty() {
        return None;
    }

    let final_board = &g.board;
    if showdown_hands {
        let mut facts: Vec<(String, String)> = vec![("final board".into(), format!("{} ({})", cards_text(final_board), texture(final_board)))];
        let mut rows: Vec<(usize, u32)> = vec![];
        for (i, p) in g.players.iter().enumerate() {
            if p.active && !p.hand.is_empty() && final_board.len() == 5 {
                let mut all = p.hand.clone();
                all.extend(final_board.iter().copied());
                rows.push((i, evaluate(&all)));
            }
        }
        for (i, _) in &rows {
            let p = &g.players[*i];
            facts.push((p.name.clone(), format!("{} - {}", cards_text(&p.hand), made_name(&p.hand, final_board))));
        }
        let fr: Vec<(&str, &str)> = facts.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        t.event("Showdown", &fr);
    }
    if !w.winner_nets.is_empty() {
        let winners: Vec<String> = w.winner_nets.iter().map(|(n, net)| format!("{n} (net {}{})", if *net >= 0 { "+$" } else { "-$" }, net.abs())).collect();
        let mut facts: Vec<(String, String)> = vec![];
        for p in w.last_pot_breakdown.iter().filter(|p| !p.uncalled) {
            facts.push((p.label.clone(), format!("${} to {}", p.amount, p.winners.join(", "))));
        }
        let start = g.starting_stacks.first().copied().unwrap_or(0);
        let hero_start = g.starting_stacks.get(hero).copied().unwrap_or(start);
        let change = g.players[hero].stack - hero_start;
        facts.push((
            format!("{hero_name} result"),
            match change {
                c if c > 0 => format!("won ${c}"),
                c if c < 0 => format!("lost ${}", -c),
                _ => "broke even ($0)".to_string(),
            },
        ));
        let fr: Vec<(&str, &str)> = facts.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let how = if showdown_hands { "won at the showdown" } else { "won without a showdown" };
        t.event(format!("Result: {} {how}", winners.join(", ")), &fr);
    }

    let skip = decisions.len().saturating_sub(MAX_DECISIONS);
    decisions.drain(..skip);
    let mut qs: Vec<Question> = vec![];
    let mut kept: Vec<DecisionInfo> = vec![];
    for d in decisions.iter() {
        let id = d.qid.clone();
        let (choice, actions) = if d.verdict.can_raise {
            ("Which action was best: \"fold\", \"call\" (also for checking) or \"raise\"?", json!(["fold", "call", "raise"]))
        } else {
            ("No raise was possible here (see the COMPUTED legal actions): which action was best, \"fold\" or \"call\" (also for checking)?", json!(["fold", "call"]))
        };
        let q = Question::new(
            id.clone(),
            format!(
                "Decision {} on the {}: {hero_name} {} (event {}). Judge it WITH the COMPUTED facts {id} listed in that event (equity vs price, line character, SPR); they are exact, so do not contradict them. {choice} Rate the action actually taken as \"good\", \"dubious\" or \"mistake\" (a fold OVER the price, a call UNDER the price, a passive line with strong equity are not \"good\" unless you can say why). Give the reason in ONE short sentence (at most 25 words): the deciding factor, with the numbers (equity vs pot odds).",
                id.trim_start_matches('d'),
                d.street,
                d.action,
                d.event
            ),
            json!({"type":"object","required":["best_action","rating","reason"],"properties":{
                "best_action":{"type":"string","enum":actions},
                "rating":{"type":"string","enum":["good","dubious","mistake"]},
                "reason":{"type":"string"}}}),
        )
        .about(&[d.event]);
        let mut q = q;
        if d.street == "Preflop" {
            q.text.push_str(PREFLOP_RULE);
        }
        qs.push(q);
        kept.push(d.clone());
    }
    let mut events: Vec<Value> = vec![json!(0)];
    events.extend(kept.iter().map(|d| json!(d.event)));
    let evs: Vec<usize> = kept.iter().map(|d| d.event).collect();
    qs.push(
        Question::new(
            "biggest_mistake",
            format!("Which of {hero_name}'s decisions was the biggest mistake of the hand? Give the event number of that decision (one of {}), or 0 if there was no real mistake, and why in ONE short sentence (at most 20 words).", evs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(", ")),
            json!({"type":"object","required":["event","what"],"properties":{"event":{"type":"integer","enum":events},"what":{"type":"string"}}}),
        )
        .about(&evs),
    );
    qs.push(Question::new(
        "practice_point",
        format!("Give {hero_name} the ONE main lesson of this hand for similar spots, in ONE short sentence (at most 25 words): what to do and why, with a number from the hand."),
        json!({"type":"string"}),
    ));
    let request = AnalysisRequest::new(ROLE, t, qs);
    Some(Built { request, decisions: kept, hero_name, hand_number: g.hand_number, position: pos[hero], cache_key: String::new(), books: None })
}

pub const BOOK_TOPIC: &str = "poker";
pub const CACHE_GAME: &str = "poker";
pub const PROMPT_VERSION: &str = "pk-brief-1";

pub const ANSWER_TOKENS: u32 = 8192;

pub fn answer_config(mut cfg: Config) -> Config {
    cfg.max_tokens = cfg.max_tokens.max(ANSWER_TOKENS);
    cfg
}

pub fn next_id(street: &str) -> String {
    format!("next_{}", street.to_lowercase())
}
pub const REFERENCE_CAP_TOKENS: usize = 1500;

const PRACTICE_CULTURE: &str = " If an entry of the CULTURE section truly fits this hand, you may add one short clause that ties it to the hand, following its rules of use.";

pub fn situation(b: &Built) -> iq_books::Situation {
    let mut s = iq_books::Situation::default().reference("1.1 Required equity");
    for d in &b.decisions {
        let v = &d.verdict;
        let c = v.character.as_str();
        if c.starts_with("over-fold") || c.starts_with("folded when checking") {
            s = s.reference("6.3 Defending against bluffs").tag("caution").tag("nerve");
        } else if c.starts_with("calling under the price") && d.street == "Preflop" {
            s = s.reference("2.1 Implied odds").tag("discipline").tag("long run");
        } else if c.starts_with("calling under the price") {
            s = s.reference("2.1 Implied odds").reference("2.2 Reverse implied odds").reference("1.2 Counting outs").tag("discipline").tag("long run");
        } else if c.starts_with("passive") {
            s = s.reference("7. Value betting").tag("aggression").tag("trap");
        } else if c.starts_with("bluff") {
            s = s.reference("6.1 Break-even").reference("6.2 What makes a bluff credible").tag("bluff").tag("nerve");
        } else if c.starts_with("value bet") {
            s = s.reference("5.2 How to choose").reference("7. Value betting").tag("aggression");
        }
        if d.street == "Preflop" {
            s = s.reference("8. Preflop notes");
        }
        if v.decides {
            s = s.reference("5.3 Stack-to-pot").tag("risk");
        }
        if v.actual.is_some_and(|a| (a - v.equity).abs() >= 0.3) {
            s = s.reference("11. Variance").tag("luck").tag("decision quality");
        }
    }
    if matches!(b.position, "BTN" | "CO") {
        s = s.reference("4. Position").tag("position");
    }
    if b.decisions.iter().filter(|d| d.verdict.flagged).count() >= 2 {
        s = s.reference("15. Common leaks");
    }
    s.reference("17. Checklist")
}

pub fn build_with_books(w: &Window, hero: usize, mode: Mode, book: Option<&iq_books::Book>, recent: &[String], cfg: &Config) -> Option<Built> {
    let b = build(w, hero, mode)?;
    Some(add_books(b, book, recent, cfg))
}

fn add_books(mut b: Built, book: Option<&iq_books::Book>, recent: &[String], cfg: &Config) -> Built {
    b.cache_key = iq_books::cache::key(&b.request, &book.map(|x| x.hash()).unwrap_or_default(), PROMPT_VERSION, cfg);
    let sit = situation(&b);
    let cap = iq_books::chars_for_tokens(REFERENCE_CAP_TOKENS);
    b.books = iq_books::attach(&mut b.request, "poker", book, &sit, recent, cap, iq_books::max_background_chars(cfg));
    if b.books.as_ref().is_some_and(|x| !x.culture_used.is_empty()) {
        if let Some(q) = b.request.questions.iter_mut().find(|q| q.id == "practice_point") {
            q.text.push_str(PRACTICE_CULTURE);
        }
    }
    b
}

pub fn basis_json(b: &Built) -> Value {
    json!({
        "request": serde_json::to_value(&b.request).unwrap_or(Value::Null),
        "decisions": serde_json::to_value(&b.decisions).unwrap_or(Value::Null),
        "hero_name": b.hero_name,
        "hand_number": b.hand_number,
        "position": b.position,
    })
}

pub fn built_from_basis(v: &Value, cfg: &Config) -> Option<Built> {
    let request: AnalysisRequest = serde_json::from_value(v.get("request")?.clone()).ok()?;
    let decisions: Vec<DecisionInfo> = serde_json::from_value(v.get("decisions")?.clone()).ok()?;
    if decisions.is_empty() {
        return None;
    }
    let b = Built {
        request,
        decisions,
        hero_name: v.get("hero_name")?.as_str()?.to_string(),
        hand_number: v.get("hand_number")?.as_i64()?,
        position: intern(v.get("position").and_then(Value::as_str).unwrap_or("")),
        cache_key: String::new(),
        books: None,
    };
    Some(add_books(b, iq_books::Book::for_topic(BOOK_TOPIC).as_ref(), &iq_books::culture::recent(BOOK_TOPIC), cfg))
}

pub type Word = &'static str;

fn intern(s: &str) -> &'static str {
    const WORDS: [&str; 15] = ["Preflop", "Flop", "Turn", "River", "SB", "BB", "UTG", "MP", "CO", "BTN", "fold", "call", "raise", "check", "bet"];
    WORDS.iter().copied().find(|w| *w == s).unwrap_or("")
}

fn de_static<'de, D: serde::Deserializer<'de>>(d: D) -> Result<&'static str, D::Error> {
    let s: String = serde::Deserialize::deserialize(d)?;
    Ok(intern(&s))
}

fn de_static_opt<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<&'static str>, D::Error> {
    let s: Option<String> = serde::Deserialize::deserialize(d)?;
    Ok(s.map(|s| intern(&s)))
}

pub fn build_for(w: &Window, hero: usize, mode: Mode, cfg: &Config) -> Option<Built> {
    build_with_books(w, hero, mode, iq_books::Book::for_topic(BOOK_TOPIC).as_ref(), &iq_books::culture::recent(BOOK_TOPIC), cfg)
}

pub fn note_used(b: &Built) {
    if let Some(x) = &b.books {
        iq_books::culture::record(BOOK_TOPIC, &x.culture_used);
    }
}

pub fn cache() -> Option<iq_books::cache::Cache> {
    iq_books::cache::Cache::for_game(CACHE_GAME)
}

#[allow(clippy::too_many_arguments)]
fn spot_lines(w: &Window, hero: usize, street: usize, board: &[Card], hand_now: &str, before: &[String], active: &[bool], to_call: i64, pot: i64, stack: i64, bb: i64) -> Vec<String> {
    let g = &w.g;
    let pos = positions(w);
    let hand = &g.players[hero].hand;
    let opps: Vec<usize> = (0..g.players.len()).filter(|&s| s != hero && active[s]).collect();
    let mut out = vec![];
    let price = if to_call > 0 {
        let (call, pot_eff) = effective_call(to_call, pot, stack);
        format!("The price: calling ${call} into ${pot_eff} needs {} equity to break even.", pct(call as f64 / (pot_eff + call).max(1) as f64))
    } else {
        "Nothing to call: checking is free, or you may bet.".to_string()
    };
    if street == 0 {
        out.push(format!("Position: {} ({}).", pos[hero], position_words(pos[hero])));
        let raises = before.iter().filter(|a| a.contains(" raises") || a.contains(" all-in")).count();
        out.push(if before.is_empty() {
            "Before you: nobody has acted yet; the pot holds the blinds only.".to_string()
        } else {
            let kind = match raises {
                0 => "nobody has raised (the pot is unopened or limped)",
                1 => "you face one raise",
                _ => "you face a re-raise",
            };
            format!("Before you: {}; {kind}.", before.join(", "))
        });
        let start = |s: usize| g.starting_stacks.get(s).copied().unwrap_or(g.players[s].stack);
        let biggest = opps.iter().map(|&s| start(s)).max().unwrap_or(0);
        let eff = start(hero).min(biggest);
        out.push(format!("Effective stack: {} (the smaller of your stack and the biggest stack against you).", dollars(eff, bb)));
        let class = preflop_category(hand);
        out.push(format!("Your hand: {} {} ({class}): {}.", cards_text(hand), start_name(hand), class_words(&class)));
        out.push(price);
    } else {
        out.push(format!("Board: {} ({}).", cards_text(board), texture(board)));
        out.push(format!("Your hand: {} {hand_now}; {} opponent{} still in.", cards_text(hand), opps.len(), if opps.len() == 1 { "" } else { "s" }));
        out.push(price);
    }
    out
}

fn verb_of(line: Option<&String>, name: &str, action: char, amount: i64, to_call: i64, stack: i64, bb: i64) -> (String, String) {
    let rest = line.and_then(|l| l.strip_prefix(name)).and_then(|r| r.strip_prefix(": "));
    let money = |r: &str, key: &str| -> Option<i64> {
        r.strip_prefix(key).and_then(|x| x.split(|c: char| !c.is_ascii_digit()).next()).and_then(|x| x.parse().ok())
    };
    match rest {
        Some("Folds") => ("folds".into(), "folds".into()),
        Some("Checks") => ("checks".into(), "checks".into()),
        Some(r) if r.starts_with("Calls $") => {
            let a = money(r, "Calls $").unwrap_or(to_call.min(stack));
            let cap = if r.ends_with("(cap)") { " (the raise limit of the round was reached, so this is only a call)" } else { "" };
            (format!("calls ${a}{cap}"), format!("calls ${a}"))
        }
        Some(r) if r.starts_with("Raises to $") => {
            let a = money(r, "Raises to $").unwrap_or(amount);
            (format!("raises to ${a} in total this street ({})", bb_text(a, bb)), format!("raises to ${a}"))
        }
        Some(r) if r.starts_with("All-in $") => {
            let a = money(r, "All-in $").unwrap_or(stack);
            (format!("goes all-in for ${a} in total this street, less than the bet ({})", bb_text(a, bb)), format!("all-in for ${a}"))
        }
        _ => match action {
            'f' => ("folds".into(), "folds".into()),
            'r' => (format!("raises to ${amount} in total this street ({})", bb_text(amount, bb)), format!("raises to ${amount}")),
            _ if to_call > 0 => (format!("calls ${}", to_call.min(stack)), format!("calls ${}", to_call.min(stack))),
            _ => ("checks".into(), "checks".into()),
        },
    }
}

pub fn render(b: &Built, answers: &Value) -> String {
    render_with(b, Some(answers))
}

pub fn builtin(b: &Built) -> String {
    render_with(b, None)
}

pub fn builtin_title(b: &Built) -> String {
    format!("Built-in review of hand {} for {} (no language model)", b.hand_number, b.hero_name)
}

pub fn numbers_rating(v: &Verdict) -> &'static str {
    v.computed_rating().unwrap_or(if v.flagged { "dubious" } else { "good" })
}

pub fn next_time(d: &DecisionInfo) -> String {
    let v = &d.verdict;
    let pre = d.street == "Preflop";
    let eq = pct(v.equity);
    let need = v.need.map(pct).unwrap_or_default();
    let c = v.character.as_str();
    if c.starts_with("over-fold") {
        format!("Compare your equity with the price before you fold: {eq} was more than the {need} needed, so calling pays in the long run.")
    } else if c.starts_with("folded when checking") {
        "When there is nothing to call, check: folding gives the pot away for nothing.".into()
    } else if c.starts_with("calling under the price") {
        if pre {
            format!("Before the flop, call a raise with hands that do well against the raiser's range, or with a pair and deep stacks (about 15 times the call behind); here {eq} against a price of {need} says fold.")
        } else if v.decides {
            format!("With little left behind the price decides: {eq} against {need} needed is a fold.")
        } else {
            format!("You needed {need} and had {eq}. Call short of the price only when the bets you can still win on later streets clearly pay for the gap.")
        }
    } else if c.starts_with("passive") {
        if pre {
            "With a hand this strong before the flop, raise or re-raise to build the pot while you are ahead.".into()
        } else {
            format!("With {eq} equity, bet or raise for value: checking or calling lets weaker hands stay in cheaply.")
        }
    } else if c.starts_with("bluff") {
        if pre {
            format!("Raise a weak hand before the flop only from a late seat into players who fold often; from {} a fold is the standard play.", d.spot.first().and_then(|p| p.strip_prefix("Position: ")).and_then(|p| p.split(' ').next()).unwrap_or("this seat"))
        } else {
            format!("A raise with {eq} needs folds: bluff when few players are in and your earlier bets tell a believable story.")
        }
    } else if c.starts_with("value bet") {
        "Keep betting strong hands for value, with a size that weaker hands can still call.".into()
    } else if c.starts_with("fold (") {
        format!("The same fold is right next time: {eq} did not meet the {need} needed.")
    } else if c.starts_with("check (") {
        if pre {
            "A free check in the big blind is fine with a weak hand; raise the strong ones.".into()
        } else {
            "A check is fine with a medium hand; bet when you can name worse hands that would call.".into()
        }
    } else if c.starts_with("call (") {
        format!("The call is fine ({eq} against {need} needed); think about a raise when your equity is well above the price.")
    } else {
        "A raise with a medium hand works best against one opponent who folds often; against several, calling keeps the pot small.".into()
    }
}

fn render_with(b: &Built, answers: Option<&Value>) -> String {
    use iq_llm::brief::{clip, NOTE_CHARS, ONE_SENTENCE, SENTENCE_CHARS, TWO_SENTENCES};
    let title = match answers {
        Some(_) => format!("Analysis of hand {} for {}", b.hand_number, b.hero_name),
        None => builtin_title(b),
    };
    let mut out = format!("{title}\n");
    let none = Value::Null;
    let ans = answers.unwrap_or(&none);
    let shown = |d: &DecisionInfo| -> String {
        match answers {
            Some(_) => d.verdict.computed_rating().unwrap_or(ans[&d.qid]["rating"].as_str().unwrap_or("?")).to_string(),
            None => numbers_rating(&d.verdict).to_string(),
        }
    };
    let count = |r: &str| b.decisions.iter().filter(|d| shown(d) == r).count();
    let n = b.decisions.len();
    out.push_str(&format!(
        "{n} decision{} from the {}{}: {} good, {} dubious, {} mistake{}.\n",
        if n == 1 { "" } else { "s" },
        b.position,
        if answers.is_some() { "" } else { ", by the numbers" },
        count("good"),
        count("dubious"),
        count("mistake"),
        if count("mistake") == 1 { "" } else { "s" }
    ));
    for d in &b.decisions {
        let a = &ans[&d.qid];
        let best = a["best_action"].as_str().unwrap_or("?");
        let rating = if answers.is_some() { a["rating"].as_str().unwrap_or("?") } else { numbers_rating(&d.verdict) };
        let reason = clip(a["reason"].as_str().unwrap_or(""), ONE_SENTENCE, SENTENCE_CHARS);
        let reason = if d.street == "Preflop" && !fits_preflop(&reason) { String::new() } else { reason };
        let taken = match d.action.as_str() {
            s if s.starts_with("folds") => "fold",
            s if s.starts_with("raises") => "raise",
            _ => "call",
        };
        out.push_str(&format!("{} - {}: {} (event {})\n", d.street, d.qid.replace('d', "decision "), d.action, d.event));
        let lines = d.verdict.brief(rating);
        out.push_str(&format!("  {}\n", lines[0]));
        let differs = best != taken && ["fold", "call", "raise"].contains(&best);
        let shown_rating = d.verdict.computed_rating().unwrap_or(rating);
        if answers.is_some() && (differs || (shown_rating != "good" && !reason.is_empty())) {
            let would = if differs { format!("(the coach would {best})") } else { String::new() };
            let sep = if reason.is_empty() || would.is_empty() { "" } else { " " };
            out.push_str(&format!("  Coach: {reason}{sep}{would}\n"));
        }
        for l in &lines[1..] {
            out.push_str(&format!("  {l}\n"));
        }
    }
    let worst = b
        .decisions
        .iter()
        .filter(|d| d.verdict.flagged || d.verdict.computed_rating().is_some())
        .max_by(|x, y| {
            let k = |d: &DecisionInfo| (d.verdict.computed_rating() == Some("mistake"), (d.verdict.margin.unwrap_or(0.0).abs() * 1000.0) as i64);
            k(x).cmp(&k(y))
        });
    let by_numbers = match worst {
        Some(d) => format!("{} {} (event {}): {}.", d.action, street_words(d.street), d.event, d.verdict.character),
        None => "none.".to_string(),
    };
    match answers {
        Some(ans) => {
            let m = &ans["biggest_mistake"];
            let ev = m["event"].as_i64().unwrap_or(0);
            let what = clip(m["what"].as_str().unwrap_or(""), ONE_SENTENCE, SENTENCE_CHARS);
            let sep = if what.is_empty() { "" } else { " " };
            if ev == 0 {
                out.push_str(&format!("Biggest mistake: none.{sep}{what}\n"));
            } else {
                out.push_str(&format!("Biggest mistake: event {ev}.{sep}{what}\n"));
            }
        }
        None => out.push_str(&format!("Biggest mistake (by the numbers): {by_numbers}\n")),
    }
    let own = worst.map(next_time).unwrap_or_else(|| "Keep comparing your equity with the pot odds at every decision: it held up in this hand.".into());
    let point = answers.map(|a| clip(a["practice_point"].as_str().unwrap_or(""), TWO_SENTENCES, NOTE_CHARS)).filter(|p| !p.is_empty()).unwrap_or(own);
    out.push_str(&format!("Practice point: {point}\n"));
    out
}

pub fn error_text(e: &LlmError, cfg: &Config) -> String {
    match e {
        LlmError::Cancelled => "The analysis was cancelled.".to_string(),
        other => cfg.plain_error(other),
    }
}

pub fn written_by(writer: &str) -> String {
    format!("written by: {writer}")
}

pub fn povs(w: &Window) -> Vec<usize> {
    let mut v = vec![0usize];
    for &s in &w.network_seats {
        if s < w.g.players.len() && !w.g.players[s].hand.is_empty() && !v.contains(&s) {
            v.push(s);
        }
    }
    v
}

pub fn analysis_entry(player: &str, seat: usize, text: &str) -> Value {
    json!({"player": player, "seat": seat, "text": text, "model": LABEL})
}

pub fn attach_to_hands(hands: &mut [Value], hand: i64, text: &str) {
    for h in hands.iter_mut() {
        if h.get("hand").and_then(Value::as_i64) == Some(hand) {
            if let Some(o) = h.as_object_mut() {
                o.insert("analysis".into(), json!(text));
            }
        }
    }
}
