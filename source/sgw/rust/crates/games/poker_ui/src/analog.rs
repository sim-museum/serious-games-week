// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_vision::calib::{Calibration, Surface};
use iq_vision::cards::{self, AskModel, CardId, Deck, FoundCard};
use iq_vision::image::Gray;
use iq_vision::Pt;
use poker::cards::Card;
use poker::game::{Player, STREETS};
use poker::rng::PyRandom;
use poker::window::{Need, Start, Window};
use std::path::{Path, PathBuf};

pub const TABLE_MM: f64 = 900.0;
pub const CARD_W_MM: f64 = 63.0;
pub const CARD_H_MM: f64 = 88.0;
pub const BOARD_HALF_W_MM: f64 = 230.0;
pub const BOARD_HALF_D_MM: f64 = 75.0;
pub const SURE_GAP: f64 = 0.02;
pub const SURE_SCORE: f64 = 0.6;
pub const MIN_SEATS: usize = 2;
pub const MAX_SEATS: usize = 9;

const ORDINAL: [&str; 5] = ["first", "second", "third", "fourth", "fifth"];

pub fn to_card(c: CardId) -> Card {
    Card::new(c.rank(), c.suit())
}

pub fn to_card_id(c: Card) -> CardId {
    CardId::new(c.rank(), c.suit())
}

pub fn card_short(c: Card) -> String {
    let r = match c.rank() {
        8 => "10".to_string(),
        r => (poker::cards::RANKS[r as usize] as char).to_string(),
    };
    format!("{r}{}", ["♣", "♦", "♥", "♠"][c.suit() as usize])
}

pub fn card_words(c: Card) -> String {
    to_card_id(c).words()
}

pub fn seat_name(i: usize) -> String {
    format!("Seat {}", i + 1)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Board,
    Seat(usize),
}

pub fn poker_calibration(cal: &Calibration, seats: usize) -> Calibration {
    let first = match cal.surface {
        Surface::CardTable { north } => north,
        Surface::PokerTable { first_seat_edge, .. } => first_seat_edge,
        _ => 0,
    };
    let mut c = cal.clone();
    c.surface = Surface::PokerTable { seats: seats.clamp(MIN_SEATS, MAX_SEATS) as u8, first_seat_edge: first };
    c
}

pub fn seats_of(cal: &Calibration) -> usize {
    match cal.surface {
        Surface::PokerTable { seats, .. } => seats as usize,
        _ => 4,
    }
}

pub fn place_of(cal: &Calibration, mm: Pt) -> Option<Place> {
    let c = Pt::new(cal.width_mm / 2.0, cal.height_mm / 2.0);
    if (mm.x - c.x).abs() <= BOARD_HALF_W_MM && (mm.y - c.y).abs() <= BOARD_HALF_D_MM {
        return Some(Place::Board);
    }
    if mm.x < 0.0 || mm.y < 0.0 || mm.x > cal.width_mm || mm.y > cal.height_mm {
        return None;
    }
    cal.seat_of(mm).map(|s| Place::Seat(s as usize))
}

#[derive(Clone, Debug)]
pub struct SeenCard {
    pub found: FoundCard,
    pub at_mm: Pt,
    pub place: Option<Place>,
}

fn px_per_mm(cal: &Calibration, mm: Pt) -> f64 {
    let a = cal.picture_point(mm);
    let b = cal.picture_point(Pt::new(mm.x + 10.0, mm.y));
    let c = cal.picture_point(Pt::new(mm.x, mm.y + 10.0));
    (a.dist(b) + a.dist(c)) / 20.0
}

pub fn cards_on_table(g: &Gray, cal: &Calibration) -> Vec<SeenCard> {
    let centre = Pt::new(cal.width_mm / 2.0, cal.height_mm / 2.0);
    let k = px_per_mm(cal, centre);
    let min_side = ((CARD_W_MM * k * 0.6) as usize).max(12);
    cards::find_cards(g, min_side)
        .into_iter()
        .filter_map(|f| {
            let at_mm = cal.table_point(f.centre);
            let k = px_per_mm(cal, at_mm);
            let short = f.corners[0].dist(f.corners[1]).max(f.corners[2].dist(f.corners[3]));
            let long = f.corners[1].dist(f.corners[2]).max(f.corners[3].dist(f.corners[0]));
            let (sw, sl) = (short / (CARD_W_MM * k), long / (CARD_H_MM * k));
            if !(0.75..=1.3).contains(&sw) || !(0.75..=1.3).contains(&sl) {
                return None;
            }
            let place = place_of(cal, at_mm);
            Some(SeenCard { found: f, at_mm, place })
        })
        .collect()
}

pub fn card_face(g: &Gray, c: &FoundCard) -> Gray {
    cards::rectify(g, c)
}

pub fn upright(face: Gray) -> Gray {
    let (w, h) = (face.width, face.height);
    let ink = |f: &Gray| (0..h * 3 / 14).flat_map(|y| (0..w / 4).map(move |x| (x, y))).filter(|&(x, y)| f.get(x, y) < 128).count();
    let turned = face.rotated_180();
    if ink(&turned) > ink(&face) { turned } else { face }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Slot {
    Read { card: Card, confidence: f32 },
    Filled { card: Card },
    Unknown { likely: Vec<Card> },
}

impl Slot {
    pub fn card(&self) -> Option<Card> {
        match self {
            Slot::Read { card, .. } | Slot::Filled { card } => Some(*card),
            Slot::Unknown { .. } => None,
        }
    }
    pub fn likely(&self) -> Vec<Card> {
        match self {
            Slot::Unknown { likely } => likely.clone(),
            Slot::Read { card, .. } | Slot::Filled { card } => vec![*card],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Board(usize),
    Seat(usize, usize),
}

impl Spot {
    pub fn words(self) -> String {
        match self {
            Spot::Seat(s, i) => format!("{}, {} card", seat_name(s), ORDINAL[i.min(4)]),
            Spot::Board(i) => {
                let street = match i {
                    0..=2 => "the flop",
                    3 => "the turn",
                    _ => "the river",
                };
                format!("Board, {} card ({street})", ORDINAL[i.min(4)])
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Known {
    pub holes: Vec<Option<[Card; 2]>>,
    pub board: Vec<Card>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Showdown {
    pub seats: Vec<Vec<Slot>>,
    pub mucked: Vec<bool>,
    pub board: Vec<Slot>,
    pub notes: Vec<String>,
}

impl Showdown {
    pub fn new(seats: usize) -> Showdown {
        Showdown { seats: vec![vec![]; seats], mucked: vec![false; seats], board: vec![], notes: vec![] }
    }

    pub fn slot(&self, s: Spot) -> Option<&Slot> {
        match s {
            Spot::Board(i) => self.board.get(i),
            Spot::Seat(seat, i) => self.seats.get(seat)?.get(i),
        }
    }

    pub fn spots(&self) -> Vec<Spot> {
        let mut v: Vec<Spot> = (0..self.board.len()).map(Spot::Board).collect();
        for (s, cards) in self.seats.iter().enumerate() {
            if !self.mucked[s] {
                v.extend((0..cards.len()).map(|i| Spot::Seat(s, i)));
            }
        }
        v
    }

    pub fn to_fix(&self) -> Vec<Spot> {
        self.spots().into_iter().filter(|&s| self.slot(s).is_some_and(|x| x.card().is_none())).collect()
    }

    pub fn read_count(&self) -> usize {
        self.spots().into_iter().filter(|&s| matches!(self.slot(s), Some(Slot::Read { .. }))).count()
    }

    pub fn holder(&self, card: Card) -> Option<Spot> {
        self.spots().into_iter().find(|&s| self.slot(s).and_then(Slot::card) == Some(card))
    }

    pub fn fill(&mut self, spot: Spot, card: Card) -> Result<(), String> {
        if let Some(other) = self.holder(card).filter(|&o| o != spot) {
            return Err(format!("The {} is already read at {}: a card cannot lie on the table twice.", card_words(card), other.words()));
        }
        let slot = match spot {
            Spot::Board(i) => self.board.get_mut(i),
            Spot::Seat(s, i) => self.seats.get_mut(s).and_then(|v| v.get_mut(i)),
        };
        let Some(slot) = slot else { return Err("There is no such card place.".into()) };
        *slot = Slot::Filled { card };
        Ok(())
    }

    pub fn muck(&mut self, seat: usize) {
        if let Some(m) = self.mucked.get_mut(seat) {
            *m = true;
        }
    }

    pub fn unused(&self) -> Vec<Card> {
        (0..52u8).map(Card).filter(|&c| self.holder(c).is_none()).collect()
    }

    pub fn check(&self) -> Result<Known, String> {
        let n = self.board.len();
        if !matches!(n, 0 | 3 | 4 | 5) {
            return Err(format!(
                "The board shows {n} card{}: lay 3, 4 or 5 board cards in the middle row (none when the hand ended before the flop).",
                if n == 1 { "" } else { "s" }
            ));
        }
        let mut seen: Vec<(Card, Spot)> = vec![];
        let mut check_card = |spot: Spot, slot: &Slot| -> Result<Card, String> {
            let c = slot.card().ok_or_else(|| format!("{} is not known yet.", spot.words()))?;
            if let Some((_, other)) = seen.iter().find(|(x, _)| *x == c) {
                return Err(format!("The {} lies twice ({} and {}): correct one of them.", card_words(c), other.words(), spot.words()));
            }
            seen.push((c, spot));
            Ok(c)
        };
        let mut board = vec![];
        for (i, s) in self.board.iter().enumerate() {
            board.push(check_card(Spot::Board(i), s)?);
        }
        let mut holes = vec![];
        for (seat, cards) in self.seats.iter().enumerate() {
            if self.mucked[seat] || cards.is_empty() {
                holes.push(None);
                continue;
            }
            if cards.len() != 2 {
                return Err(format!(
                    "{} shows {} card{}: lay exactly its two cards, or choose Mucked for it.",
                    seat_name(seat),
                    cards.len(),
                    if cards.len() == 1 { "" } else { "s" }
                ));
            }
            let a = check_card(Spot::Seat(seat, 0), &cards[0])?;
            let b = check_card(Spot::Seat(seat, 1), &cards[1])?;
            holes.push(Some([a, b]));
        }
        if holes.iter().flatten().count() == 0 {
            return Err("No seat shows its cards: at least one player must lay down both hole cards.".into());
        }
        Ok(Known { holes, board })
    }

    pub fn seats_without_cards(&self) -> Vec<usize> {
        (0..self.seats.len()).filter(|&i| self.seats[i].is_empty() && !self.mucked[i]).collect()
    }

    pub fn summary(&self) -> String {
        let cards = |v: &[Slot]| v.iter().map(|s| s.card().map_or("?".to_string(), card_short)).collect::<Vec<_>>().join(" ");
        let mut lines = vec![format!("Board: {}", if self.board.is_empty() { "no cards".to_string() } else { cards(&self.board) })];
        for (s, v) in self.seats.iter().enumerate() {
            let what = if self.mucked[s] {
                "not shown (mucked)".to_string()
            } else if v.is_empty() {
                "no cards (folded)".to_string()
            } else {
                cards(v)
            };
            lines.push(format!("{}: {what}", seat_name(s)));
        }
        lines.join("\n")
    }
}

pub fn read_showdown(g: &Gray, cal: &Calibration, deck: &Deck, model: Option<&dyn AskModel>) -> Showdown {
    let mut sd = Showdown::new(seats_of(cal));
    let mut seen = cards_on_table(g, cal);
    let stray = seen.iter().filter(|s| s.place.is_none()).count();
    if stray > 0 {
        sd.notes.push(format!("{stray} card{} lie outside the table and {} left out.", if stray == 1 { "" } else { "s" }, if stray == 1 { "is" } else { "are" }));
    }
    seen.retain(|s| s.place.is_some());
    seen.sort_by(|a, b| {
        let key = |s: &SeenCard| match s.place {
            Some(Place::Board) => (0usize, s.at_mm.x),
            Some(Place::Seat(k)) => (k + 1, s.at_mm.x + s.at_mm.y),
            None => (usize::MAX, 0.0),
        };
        let (ka, kb) = (key(a), key(b));
        ka.0.cmp(&kb.0).then(ka.1.total_cmp(&kb.1))
    });
    if seen.len() > 52 {
        sd.notes.push(format!("The camera sees {} card shapes, more than a deck holds: clear the table and read again.", seen.len()));
        seen.truncate(52);
    }
    let all: Vec<CardId> = CardId::all().collect();
    let faces: Vec<Gray> = seen.iter().map(|s| card_face(g, &s.found)).collect();
    let mut score: Vec<[f32; 52]> = Vec::with_capacity(seen.len());
    for f in &faces {
        let m = cards::match_card(f, &all, deck);
        let mut row = [-1.0f32; 52];
        for (c, v) in m.ranking {
            row[c.0 as usize] = v;
        }
        score.push(row);
    }
    let n = seen.len();
    let mut m: Vec<Vec<f64>> = (0..52).map(|i| if i < n { score[i].iter().map(|&v| v as f64).collect() } else { vec![0.0; 52] }).collect();
    let mut read: Vec<Option<(Card, f32)>> = vec![None; n];
    if n > 0 {
        let (best, total) = assign_max(&m);
        for i in 0..n {
            let c = best[i];
            let keep = m[i][c];
            m[i][c] = -10.0;
            let (_, without) = assign_max(&m);
            m[i][c] = keep;
            if total - without >= SURE_GAP && keep >= SURE_SCORE {
                read[i] = Some((to_card(CardId(c as u8)), score[i][c]));
            }
        }
    }
    let taken = |read: &[Option<(Card, f32)>]| -> Vec<Card> { read.iter().flatten().map(|r| r.0).collect() };
    let likely_of = |i: usize, taken: &[Card]| -> Vec<Card> {
        let mut v: Vec<(Card, f32)> = (0..52).map(|c| (to_card(CardId(c as u8)), score[i][c])).collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v.into_iter().map(|r| r.0).filter(|c| !taken.contains(c)).take(5).collect()
    };
    if let Some(model) = model {
        for i in 0..n {
            if read[i].is_some() {
                continue;
            }
            let cands: Vec<CardId> = likely_of(i, &taken(&read)).into_iter().map(to_card_id).collect();
            if cands.is_empty() {
                continue;
            }
            if let Some(c) = model.ask(&upright(faces[i].clone()).to_png(), &cands).filter(|c| cands.contains(c)) {
                read[i] = Some((to_card(c), 0.6));
            }
        }
    }
    let done = taken(&read);
    for (i, s) in seen.iter().enumerate() {
        let slot = match read[i] {
            Some((card, confidence)) => Slot::Read { card, confidence },
            None => Slot::Unknown { likely: likely_of(i, &done) },
        };
        match s.place {
            Some(Place::Board) => sd.board.push(slot),
            Some(Place::Seat(k)) if k < sd.seats.len() => sd.seats[k].push(slot),
            _ => {}
        }
    }
    sd
}

fn assign_max(w: &[Vec<f64>]) -> (Vec<usize>, f64) {
    let n = w.len();
    let inf = f64::INFINITY;
    let (mut u, mut v, mut p, mut way) = (vec![0.0; n + 1], vec![0.0; n + 1], vec![0usize; n + 1], vec![0usize; n + 1]);
    for i in 1..=n {
        p[0] = i;
        let mut j0 = 0;
        let mut minv = vec![inf; n + 1];
        let mut used = vec![false; n + 1];
        loop {
            used[j0] = true;
            let (i0, mut delta, mut j1) = (p[j0], inf, 0);
            for j in 1..=n {
                if !used[j] {
                    let cur = -w[i0 - 1][j - 1] - u[i0] - v[j];
                    if cur < minv[j] {
                        minv[j] = cur;
                        way[j] = j0;
                    }
                    if minv[j] < delta {
                        delta = minv[j];
                        j1 = j;
                    }
                }
            }
            for j in 0..=n {
                if used[j] {
                    u[p[j]] += delta;
                    v[j] -= delta;
                } else {
                    minv[j] -= delta;
                }
            }
            j0 = j1;
            if p[j0] == 0 {
                break;
            }
        }
        loop {
            let j1 = way[j0];
            p[j0] = p[j1];
            j0 = j1;
            if j0 == 0 {
                break;
            }
        }
    }
    let mut col_of = vec![0usize; n];
    for j in 1..=n {
        if p[j] > 0 {
            col_of[p[j] - 1] = j - 1;
        }
    }
    let total = (0..n).map(|i| w[i][col_of[i]]).sum();
    (col_of, total)
}

pub fn learn_order(k: usize) -> Card {
    Card::new(12 - (k % 13) as u8, 3 - (k / 13) as u8)
}

pub struct DeckLearner {
    cal: Calibration,
    faces: Vec<(Card, Gray)>,
    steady: iq_vision::status::Steadiness,
    await_clear: bool,
    pub note: String,
}

impl DeckLearner {
    pub fn new(cal: Calibration, steady_frames: u32) -> DeckLearner {
        let mut steady = iq_vision::status::Steadiness::default();
        steady.need = steady_frames.max(1);
        DeckLearner { cal, faces: vec![], steady, await_clear: false, note: String::new() }
    }
    pub fn learned(&self) -> usize {
        self.faces.len()
    }
    pub fn wanted(&self) -> Option<Card> {
        (self.faces.len() < 52).then(|| learn_order(self.faces.len()))
    }
    pub fn done(&self) -> bool {
        self.faces.len() == 52
    }
    pub fn feed(&mut self, g: &Gray) -> Option<Card> {
        if self.done() || !self.steady.feed(g) {
            return None;
        }
        let seen = cards_on_table(g, &self.cal);
        if self.await_clear {
            if seen.is_empty() {
                self.await_clear = false;
            }
            return None;
        }
        match seen.len() {
            0 => None,
            1 => {
                let c = self.wanted()?;
                self.faces.push((c, upright(card_face(g, &seen[0].found))));
                self.await_clear = true;
                self.note.clear();
                Some(c)
            }
            n => {
                self.note = format!("The camera sees {n} cards: lay one card at a time.");
                None
            }
        }
    }
    pub fn back(&mut self) {
        self.faces.pop();
        self.await_clear = false;
        self.note.clear();
    }
    pub fn prompt(&self) -> String {
        match (self.wanted(), self.await_clear, self.faces.last()) {
            (None, _, _) => "All 52 cards are learned.".into(),
            (Some(_), true, Some((c, _))) => format!("The {} is learned ({} of 52). Take it away.", card_words(*c), self.faces.len()),
            (Some(c), _, _) => format!("Card {} of 52: lay the {} face up in the middle of the table, alone.", self.faces.len() + 1, card_words(c)),
        }
    }
    pub fn save(&self, dir: &Path) -> Result<Deck, String> {
        if !self.done() {
            return Err(format!("Only {} of 52 cards are learned.", self.faces.len()));
        }
        let mut deck = Deck::default();
        for (c, face) in &self.faces {
            deck.learn(to_card_id(*c), face);
        }
        deck.save(dir).map_err(|e| e.to_string())?;
        Ok(deck)
    }
}

pub fn load_deck(dir: &Path) -> (Deck, Option<String>) {
    match Deck::load(dir) {
        Ok(d) => (d, None),
        Err(iq_vision::cards::DeckError::Missing(_)) => (Deck::default(), None),
        Err(e) => (Deck::default(), Some(format!("{e}: learn this deck again."))),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Fold,
    CheckCall,
    RaiseTo(i64),
    AllIn,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HandSetup {
    pub known: Known,
    pub button: usize,
    pub hand_number: i64,
    pub seed: u128,
}

fn deal_order(setup: &HandSetup) -> Vec<Card> {
    let k = &setup.known;
    let shown: Vec<Card> = k.holes.iter().flatten().flatten().chain(k.board.iter()).copied().collect();
    let mut rest: Vec<Card> = (0..52u8).map(Card).filter(|c| !shown.contains(c)).collect();
    PyRandom::new(setup.seed ^ 0x5eed).shuffle(&mut rest);
    let holes: Vec<[Card; 2]> = k.holes.iter().map(|h| h.unwrap_or_else(|| [rest.pop().unwrap_or(Card(0)), rest.pop().unwrap_or(Card(1))])).collect();
    let mut deck: Vec<Card> = holes.iter().map(|h| h[0]).collect();
    deck.extend(holes.iter().map(|h| h[1]));
    deck.extend(k.board.iter().copied());
    deck.extend(rest);
    deck
}

pub struct Betting {
    pub setup: HandSetup,
    acts: Vec<Act>,
    pub w: Window,
    rng: PyRandom,
}

fn replay(setup: &HandSetup, acts: &[Act]) -> Result<(Window, PyRandom), String> {
    let n = setup.known.holes.len();
    if !(MIN_SEATS..=MAX_SEATS).contains(&n) {
        return Err(format!("A table of {n} seats cannot be played: {MIN_SEATS} to {MAX_SEATS}."));
    }
    let players: Vec<Player> = (0..n).map(|i| Player::new(&seat_name(i), if i == 0 { "human" } else { "network_human" })).collect();
    let mut w = Window::new(players);
    w.randomize_bots_enabled = false;
    w.engine_bots = false;
    w.local_seats = (1..n).collect();
    w.g.dealer_idx = setup.button % n;
    w.g.hand_number = setup.hand_number - 1;
    w.preset_deck = Some(deal_order(setup));
    let mut rng = PyRandom::new(setup.seed);
    if w.start_hand(&mut rng) != Start::Dealt {
        return Err("The hand could not be dealt.".into());
    }
    run_out(&mut w, &mut rng);
    for (k, a) in acts.iter().enumerate() {
        apply(&mut w, &mut rng, *a).map_err(|e| format!("Action {}: {e}", k + 1))?;
    }
    Ok((w, rng))
}

fn run_out(w: &mut Window, rng: &mut PyRandom) {
    let mut guard = 0;
    while w.need() == Need::NextCard && guard < 8 {
        w.next_card(rng);
        guard += 1;
    }
}

fn to_act_of(w: &Window) -> Option<usize> {
    match w.need() {
        Need::Human => Some(0),
        Need::Bot(s) => Some(s),
        _ => None,
    }
}

fn check_act(w: &Window, a: Act) -> Result<usize, String> {
    let seat = to_act_of(w).ok_or("The betting of this hand is over.")?;
    let p = &w.g.players[seat];
    let to_call = (w.g.current_bet - p.bet_in_round).max(0);
    if let Act::RaiseTo(t) = a {
        let most = p.bet_in_round + p.stack;
        if p.stack <= to_call {
            return Err(format!("{} cannot raise: calling takes all of its chips.", seat_name(seat)));
        }
        let least = w.g.current_bet + w.g.bb_amount().max(w.g.last_raise_size);
        if t > most {
            return Err(format!("{} has only {most} in chips for this round: choose All in.", seat_name(seat)));
        }
        if t < least && t < most {
            return Err(format!("The least raise is to {least}."));
        }
    }
    Ok(seat)
}

fn apply(w: &mut Window, rng: &mut PyRandom, a: Act) -> Result<(), String> {
    let seat = check_act(w, a)?;
    let (bet, stack) = (w.g.players[seat].bet_in_round, w.g.players[seat].stack);
    let to_call = (w.g.current_bet - bet).max(0);
    if seat == 0 && w.need() == Need::Human {
        let (c, amount) = match a {
            Act::Fold => ('f', 0),
            Act::CheckCall => ('c', 0),
            Act::RaiseTo(t) => ('r', t - bet),
            Act::AllIn => ('r', stack),
        };
        w.apply_human_action(rng, c, amount);
    } else {
        let (word, amount) = match a {
            Act::Fold => ("fold", 0),
            Act::CheckCall if to_call > 0 => ("call", 0),
            Act::CheckCall => ("check", 0),
            Act::RaiseTo(t) => ("raise", t - bet),
            Act::AllIn => ("all-in", stack),
        };
        if !w.apply_network_action(rng, word, amount as f64) {
            return Err(format!("{} cannot act now.", seat_name(seat)));
        }
    }
    run_out(w, rng);
    Ok(())
}

impl Betting {
    pub fn new(setup: HandSetup) -> Result<Betting, String> {
        let (w, rng) = replay(&setup, &[])?;
        Ok(Betting { setup, acts: vec![], w, rng })
    }
    pub fn acts(&self) -> &[Act] {
        &self.acts
    }
    pub fn to_act(&self) -> Option<usize> {
        to_act_of(&self.w)
    }
    pub fn done(&self) -> bool {
        self.to_act().is_none()
    }
    pub fn street(&self) -> &'static str {
        STREETS[self.w.g.street_idx.min(STREETS.len() - 1)]
    }
    pub fn pot(&self) -> i64 {
        self.w.g.pot
    }
    pub fn big_blind(&self) -> i64 {
        self.w.g.bb_amount()
    }
    pub fn to_call(&self) -> i64 {
        self.to_act().map_or(0, |s| (self.w.g.current_bet - self.w.g.players[s].bet_in_round).max(0))
    }
    pub fn raise_range(&self) -> Option<(i64, i64)> {
        let s = self.to_act()?;
        let p = &self.w.g.players[s];
        if p.stack <= self.to_call() {
            return None;
        }
        let most = p.bet_in_round + p.stack;
        let least = (self.w.g.current_bet + self.big_blind().max(self.w.g.last_raise_size)).min(most);
        Some((least, most))
    }
    pub fn is_bet(&self) -> bool {
        self.w.g.current_bet == 0
    }
    pub fn act(&mut self, a: Act) -> Result<(), String> {
        check_act(&self.w, a)?;
        apply(&mut self.w, &mut self.rng, a)?;
        self.acts.push(a);
        Ok(())
    }
    pub fn undo(&mut self) {
        if self.acts.pop().is_some()
            && let Ok((w, rng)) = replay(&self.setup, &self.acts)
        {
            self.w = w;
            self.rng = rng;
        }
    }
    pub fn log_tail(&self, n: usize) -> Vec<String> {
        let m = &self.w.messages;
        m[m.len().saturating_sub(n)..].to_vec()
    }
    pub fn finish_check(&self) -> Result<(), String> {
        if !self.done() {
            return Err("The betting is not finished yet.".into());
        }
        let known = &self.setup.known;
        let dealt = self.w.g.board.len();
        let laid = known.board.len();
        if dealt != laid {
            let reached = match dealt {
                0 => "ended before the flop".to_string(),
                3 => "ended on the flop".to_string(),
                4 => "ended on the turn".to_string(),
                _ => "went to the river".to_string(),
            };
            return Err(format!(
                "The betting {reached} ({dealt} board cards), but the board on the table shows {laid}: undo the last action, or read the showdown again."
            ));
        }
        let contested = self.w.g.players.iter().filter(|p| p.active).count() > 1;
        if contested {
            for (i, p) in self.w.g.players.iter().enumerate() {
                if p.active && known.holes[i].is_none() {
                    return Err(format!("{} reached the showdown, so its two cards must be shown: lay them down and read again.", seat_name(i)));
                }
            }
        }
        Ok(())
    }
    pub fn analysed_seats(&self) -> Vec<usize> {
        (0..self.setup.known.holes.len()).filter(|&s| self.setup.known.holes[s].is_some()).collect()
    }
    pub fn analysis_table(&self) -> Result<(Window, poker::analysis::Mode), String> {
        let (mut w, _) = replay(&self.setup, &self.acts)?;
        if self.setup.known.holes.iter().all(Option::is_some) {
            return Ok((w, poker::analysis::Mode::Review));
        }
        w.at_showdown = false;
        Ok((w, poker::analysis::Mode::Player))
    }
}

pub fn hand_record(w: &Window, hms: &str) -> String {
    poker::savegame::hand_log_block(w, hms)
}

pub fn story(w: &Window) -> String {
    poker::hand_text::hand_interpretation_now(w)
}

pub fn save_hand(w: &Window, analysis: Option<&str>, dir: &Path, iso_now: &str) -> Result<PathBuf, String> {
    let hms = iso_now.get(11..19).unwrap_or("00:00:00");
    let mut hands = vec![];
    poker::savegame::archive_finished_hand(w, &mut hands, 0, hms);
    if hands.is_empty() {
        return Err("The hand is not finished.".into());
    }
    if let Some(t) = analysis.filter(|t| !t.trim().is_empty()) {
        poker::analysis::attach_to_hands(&mut hands, w.g.hand_number, t);
    }
    let payload = poker::savegame::build(w, &hands, iso_now);
    std::fs::create_dir_all(dir).map_err(|e| format!("The folder {} could not be made: {e}", dir.display()))?;
    let stamp: String = iso_now.chars().filter(|c| c.is_ascii_digit()).take(14).collect();
    let path = dir.join(format!("analog_hand_{}_{stamp}.json", w.g.hand_number));
    std::fs::write(&path, poker::savegame::dumps_indent2(&payload)).map_err(|e| format!("The hand could not be saved: {e}"))?;
    Ok(path)
}
