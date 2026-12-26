// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{self, Game, Phase};
use biq_core::models::*;
use biq_core::sgw::{self, LogExtras, SgwBoard, SgwFile};
use iq_vision::calib::Calibration;
use iq_vision::camera::{Camera, CameraError, PictureCamera};
use iq_vision::cards::{self, AskModel, CardId, Deck, FoundCard, ReadBy, Reading};
use iq_vision::image::Gray;
use iq_vision::status::Steadiness;
use iq_vision::Pt;
use std::path::{Path, PathBuf};

pub const CARD_W_MM: f64 = 63.0;
pub const CARD_H_MM: f64 = 88.0;

const SEAT_WORDS: [&str; 4] = ["North", "East", "South", "West"];

pub fn to_card(c: CardId) -> Card {
    Card::new(3 - c.suit(), 12 - c.rank())
}

pub fn to_card_id(c: Card) -> CardId {
    CardId::new(12 - c.rank, 3 - c.suit)
}

fn ids(cards: &[Card]) -> Vec<CardId> {
    cards.iter().map(|&c| to_card_id(c)).collect()
}

fn score_fn(c: &Contract, tricks: i32, vul: bool) -> i64 {
    biq_core::scoring::calculate_contract_score(c, tricks, vul) as i64
}

#[derive(Clone, Debug)]
pub struct SeenCard {
    pub found: FoundCard,
    pub at_mm: Pt,
    pub seat: Option<Seat>,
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
            let seat = cal.seat_of(at_mm);
            Some(SeenCard { found: f, at_mm, seat })
        })
        .collect()
}

pub use iq_vision::cards::{FACE_H, FACE_W};

pub fn card_face(g: &Gray, c: &FoundCard) -> Gray {
    cards::rectify(g, c)
}

pub fn card_face_at(g: &Gray, c: &FoundCard, size: (usize, usize)) -> Gray {
    let (fw, fh) = size;
    let (w, h) = (fw as f64, fh as f64);
    let dst = [Pt::new(0.0, 0.0), Pt::new(w, 0.0), Pt::new(w, h), Pt::new(0.0, h)];
    let m = iq_vision::Homography::from_points(&dst, &c.corners).unwrap_or(iq_vision::Homography::IDENTITY);
    let mut out = Gray::new(fw, fh, 0);
    for y in 0..fh {
        for x in 0..fw {
            let p = m.apply(Pt::new(x as f64 + 0.5, y as f64 + 0.5));
            out.set(x, y, g.sample(p.x - 0.5, p.y - 0.5).round().clamp(0.0, 255.0) as u8);
        }
    }
    out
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
}

#[derive(Clone, Debug, Default)]
pub struct DealScan {
    pub hands: [Vec<Slot>; 4],
    pub notes: Vec<String>,
}

impl DealScan {
    pub fn to_fix(&self) -> Vec<(Seat, usize)> {
        (0..4).flat_map(|s| self.hands[s].iter().enumerate().filter(|(_, x)| x.card().is_none()).map(move |(i, _)| (s as Seat, i))).collect()
    }
    pub fn accepted(&self) -> usize {
        self.hands.iter().flatten().filter(|x| matches!(x, Slot::Read { .. })).count()
    }
    fn holder(&self, card: Card) -> Option<(Seat, usize)> {
        (0..4).find_map(|s| self.hands[s].iter().position(|x| x.card() == Some(card)).map(|i| (s as Seat, i)))
    }
    pub fn fill(&mut self, seat: Seat, slot: usize, card: Card) -> Result<(), String> {
        if let Some((s, i)) = self.holder(card) {
            if (s, i) != (seat, slot) {
                return Err(format!("{} is already in {}'s hand.", sgw::card_text(card), SEAT_WORDS[s as usize]));
            }
        }
        let h = &mut self.hands[seat as usize];
        if slot >= h.len() {
            return Err("There is no such card place.".into());
        }
        h[slot] = Slot::Filled { card };
        Ok(())
    }
    pub fn unclaimed(&self) -> Vec<Card> {
        CardId::all().map(to_card).filter(|&c| self.holder(c).is_none()).collect()
    }
    pub fn hands(&self) -> Result<[Vec<Card>; 4], String> {
        let mut out: [Vec<Card>; 4] = Default::default();
        let mut seen = std::collections::HashSet::new();
        for s in 0..4 {
            if self.hands[s].len() != 13 {
                return Err(format!("{} shows {} cards, not 13.", SEAT_WORDS[s], self.hands[s].len()));
            }
            for x in &self.hands[s] {
                let c = x.card().ok_or_else(|| format!("A card of {} is not known yet.", SEAT_WORDS[s]))?;
                if !seen.insert(c) {
                    return Err(format!("{} is in two hands.", sgw::card_text(c)));
                }
                out[s].push(c);
            }
        }
        Ok(out)
    }
}

pub fn scan_deal(g: &Gray, cal: &Calibration, deck: &Deck, sure_at: f32) -> DealScan {
    scan_deal_at(g, cal, deck, sure_at, (FACE_W, FACE_H))
}

pub fn scan_deal_at(g: &Gray, cal: &Calibration, deck: &Deck, sure_at: f32, size: (usize, usize)) -> DealScan {
    let seen = cards_on_table(g, cal);
    let all: Vec<CardId> = CardId::all().collect();
    let faces: Vec<Gray> = seen.iter().map(|s| card_face_at(g, &s.found, size)).collect();
    let mut score: Vec<[f32; 52]> = Vec::with_capacity(seen.len());
    for f in &faces {
        let m = cards::match_card(f, &all, deck);
        let mut row = [-1.0f32; 52];
        for (c, v) in m.ranking {
            row[c.0 as usize] = v;
        }
        score.push(row);
    }
    let n = seen.len().min(52);
    let mut read: Vec<Option<(Card, f32)>> = vec![None; seen.len()];
    let margin = (1.0 - sure_at) * 0.1;
    let mut m: Vec<Vec<f64>> = (0..52).map(|i| if i < n && seen[i].seat.is_some() { score[i].iter().map(|&v| v as f64).collect() } else { vec![0.0; 52] }).collect();
    let (best, total) = assign_max(&m);
    for i in 0..n {
        if seen[i].seat.is_none() {
            continue;
        }
        let c = best[i];
        let keep = m[i][c];
        m[i][c] = -10.0;
        let (_, without) = assign_max(&m);
        m[i][c] = keep;
        if total - without >= margin as f64 && keep >= (sure_at * 0.8) as f64 {
            read[i] = Some((to_card(CardId(c as u8)), score[i][c]));
        }
    }
    let rank52: Vec<Vec<(CardId, f32)>> = score
        .iter()
        .map(|row| {
            let mut v: Vec<(CardId, f32)> = (0..52).map(|c| (CardId(c as u8), row[c])).collect();
            v.sort_by(|a, b| b.1.total_cmp(&a.1));
            v
        })
        .collect();
    let mut scan = DealScan::default();
    for (i, s) in seen.iter().enumerate() {
        let Some(seat) = s.seat else { continue };
        let taken: Vec<Card> = read.iter().flatten().map(|r| r.0).collect();
        scan.hands[seat as usize].push(match read[i] {
            Some((card, confidence)) => Slot::Read { card, confidence },
            None => Slot::Unknown { likely: rank52[i].iter().map(|r| to_card(r.0)).filter(|c| !taken.contains(c)).take(5).collect() },
        });
    }
    for s in 0..4 {
        let n = scan.hands[s].len();
        if n > 13 {
            scan.notes.push(format!("{} shows {n} cards: please check that hand.", SEAT_WORDS[s]));
        }
        while scan.hands[s].len() < 13 {
            scan.hands[s].push(Slot::Unknown { likely: vec![] });
        }
    }
    if scan.to_fix().len() == 1 {
        let free = scan.unclaimed();
        if free.len() == 1 {
            let (s, i) = scan.to_fix()[0];
            scan.hands[s as usize][i] = Slot::Read { card: free[0], confidence: 1.0 };
        }
    }
    scan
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

pub fn learn_suit_row(deck: &mut Deck, g: &Gray, cal: &Calibration, suit: Suit) -> Result<(), String> {
    let mut seen = cards_on_table(g, cal);
    if seen.len() != 13 {
        return Err(format!("The camera sees {} cards, not the 13 of one suit.", seen.len()));
    }
    seen.sort_by(|a, b| a.at_mm.x.total_cmp(&b.at_mm.x));
    for (k, s) in seen.iter().enumerate() {
        deck.learn(to_card_id(Card::new(suit, 12 - k as u8)), &upright(card_face(g, &s.found)));
    }
    Ok(())
}

pub fn upright(face: Gray) -> Gray {
    let ink = |f: &Gray| (0..FACE_H * 3 / 14).flat_map(|y| (0..FACE_W / 4).map(move |x| (x, y))).filter(|&(x, y)| f.get(x, y) < 128).count();
    let turned = face.rotated_180();
    if ink(&turned) > ink(&face) { turned } else { face }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AuctionEntry {
    pub dealer: Seat,
    calls: Vec<Bid>,
}

impl AuctionEntry {
    pub fn new(dealer: Seat) -> AuctionEntry {
        AuctionEntry { dealer, calls: vec![] }
    }
    pub fn calls(&self) -> &[Bid] {
        &self.calls
    }
    pub fn to_call(&self) -> Seat {
        ((self.dealer as usize + self.calls.len()) % 4) as Seat
    }
    pub fn done(&self) -> bool {
        game::auction_over(&self.calls)
    }
    pub fn contract(&self) -> Option<Contract> {
        if self.done() { game::determine_contract(&self.calls, self.dealer) } else { None }
    }
    pub fn legal(&self) -> Vec<Bid> {
        if self.done() {
            return vec![];
        }
        let mut v = vec![game::pass(), game::double(), game::redouble()];
        for level in 1..=7 {
            for suit in [CLUBS, DIAMONDS, HEARTS, SPADES, NOTRUMP] {
                v.push(game::level_bid(level, suit));
            }
        }
        v.retain(|b| game::call_is_legal(&self.calls, self.dealer, b));
        v
    }
    pub fn enter(&mut self, call: Bid) -> Result<(), String> {
        if self.done() {
            return Err("The auction is over.".into());
        }
        if !game::call_is_legal(&self.calls, self.dealer, &call) {
            return Err(format!("{} may not call {} now.", SEAT_WORDS[self.to_call() as usize], sgw::call_text(&call)));
        }
        self.calls.push(call);
        Ok(())
    }
    pub fn enter_text(&mut self, text: &str) -> Result<(), String> {
        let mut trial = self.clone();
        for tok in text.split(|c: char| c.is_whitespace() || c == ',').filter(|t| !t.is_empty()) {
            let b = sgw::parse_call(tok).ok_or_else(|| format!("\"{tok}\" is not a call."))?;
            trial.enter(b)?;
        }
        *self = trial;
        Ok(())
    }
    pub fn undo(&mut self) {
        self.calls.pop();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Matcher,
    Model,
    LastCard,
    Player,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Doubt {
    Unsure { seat: Seat, likely: Vec<Card> },
    NotLegal { seat: Seat, read: Card, why: String, legal: Vec<Card> },
    OutOfTurn { seen_at: Seat, to_play: Seat },
}

impl Doubt {
    pub fn words(&self) -> String {
        match self {
            Doubt::Unsure { seat, likely } => {
                let l: Vec<String> = likely.iter().take(3).map(|c| sgw::card_text(*c)).collect();
                format!("Not sure about {}'s card{}. Which card was played?", SEAT_WORDS[*seat as usize], if l.is_empty() { String::new() } else { format!(" (perhaps {})", l.join(" or ")) })
            }
            Doubt::NotLegal { seat, read, why, .. } => {
                format!("The camera read {} for {}, but {why}. Which card was played?", sgw::card_text(*read), SEAT_WORDS[*seat as usize])
            }
            Doubt::OutOfTurn { seen_at, to_play } => format!(
                "A card lies in front of {}, but it is {}'s turn. Which card did {} play?",
                SEAT_WORDS[*seen_at as usize], SEAT_WORDS[*to_play as usize], SEAT_WORDS[*to_play as usize]
            ),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    DummyExposed { dummy: Seat, cards: Vec<Card> },
    Played { seat: Seat, card: Card, by: By, confidence: f32 },
    TrickDone { number: usize, winner: Seat },
    Claimed { declarer_total: i64 },
    BoardDone,
    Doubt(Doubt),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReadCounts {
    pub accepted: usize,
    pub asked: usize,
    pub caught: usize,
}

#[derive(Clone, Debug)]
pub struct TrackerConfig {
    pub sure_at: f32,
    pub play_radius_mm: f64,
    pub steady_frames: u32,
    pub boundary_deg: f64,
    pub patience: u32,
}

impl Default for TrackerConfig {
    fn default() -> Self {
        TrackerConfig { sure_at: 0.5, play_radius_mm: 220.0, steady_frames: 4, boundary_deg: 12.0, patience: 3 }
    }
}

pub struct TrickTracker {
    pub game: Game,
    cal: Calibration,
    deck: Deck,
    pub cfg: TrackerConfig,
    steady: Steadiness,
    await_clear: bool,
    doubt: Option<Doubt>,
    stuck: u32,
    pub counts: ReadCounts,
    model: Option<Box<dyn AskModel + Send>>,
}

#[derive(Clone, Debug)]
pub struct BoardSetup {
    pub number: i64,
    pub dealer: Seat,
    pub vul: Vulnerability,
}

impl BoardSetup {
    pub fn for_number(number: i64) -> BoardSetup {
        let n = (number.max(1) - 1) as usize;
        let vul = [Vulnerability::None, Vulnerability::NS, Vulnerability::EW, Vulnerability::Both, Vulnerability::NS, Vulnerability::EW, Vulnerability::Both, Vulnerability::None, Vulnerability::EW, Vulnerability::Both, Vulnerability::None, Vulnerability::NS, Vulnerability::Both, Vulnerability::None, Vulnerability::NS, Vulnerability::EW][n % 16];
        BoardSetup { number: number.max(1), dealer: (n % 4) as Seat, vul }
    }
}

pub fn game_after_auction(hands: &[Vec<Card>; 4], setup: &BoardSetup, auction: &[Bid]) -> Result<Game, String> {
    let board = BoardState {
        board_number: setup.number,
        dealer: setup.dealer,
        vulnerability: Some(setup.vul),
        hands: [0, 1, 2, 3].map(|s| Some(Hand { cards: hands[s].clone() })),
        ..Default::default()
    };
    let mut g = Game::from_board(board);
    for b in auction {
        g.call(b.clone()).map_err(|e| format!("The auction does not stand: {e}."))?;
    }
    match g.phase {
        Phase::Play => Ok(g),
        Phase::Done => Err("Passed out: there is nothing to play.".into()),
        Phase::Bidding => Err("The auction is not finished.".into()),
    }
}

fn angle_deg(cal: &Calibration, mm: Pt) -> f64 {
    let c = Pt::new(cal.width_mm / 2.0, cal.height_mm / 2.0);
    (mm.y - c.y).atan2(mm.x - c.x).to_degrees()
}

impl TrickTracker {
    pub fn new(game: Game, cal: Calibration, deck: Deck, cfg: TrackerConfig) -> TrickTracker {
        let mut steady = Steadiness::default();
        steady.need = cfg.steady_frames.max(1);
        TrickTracker { game, cal, deck, cfg, steady, await_clear: false, doubt: None, stuck: 0, counts: ReadCounts::default(), model: None }
    }
    pub fn wait_for_clear_table(&mut self) {
        self.await_clear = true;
    }
    pub fn set_model(&mut self, m: Option<Box<dyn AskModel + Send>>) {
        self.model = m;
    }
    pub fn doubt(&self) -> Option<&Doubt> {
        self.doubt.as_ref()
    }
    pub fn finished(&self) -> bool {
        self.game.phase == Phase::Done
    }

    pub fn feed(&mut self, g: &Gray) -> Vec<Event> {
        if !self.steady.feed(g) {
            return vec![];
        }
        self.observe(g)
    }

    fn played_this_trick(&self) -> Vec<Seat> {
        match &self.game.board.current_trick {
            Some(t) => (0..t.cards.len()).map(|i| ((t.leader as usize + i) % 4) as Seat).collect(),
            None => vec![],
        }
    }

    pub fn observe(&mut self, g: &Gray) -> Vec<Event> {
        let mut ev = vec![];
        if self.game.phase != Phase::Play || self.doubt.is_some() {
            return ev;
        }
        let c = Pt::new(self.cal.width_mm / 2.0, self.cal.height_mm / 2.0);
        let in_zone: Vec<SeenCard> = cards_on_table(g, &self.cal).into_iter().filter(|s| s.at_mm.dist(c) <= self.cfg.play_radius_mm && s.seat.is_some()).collect();
        if self.await_clear {
            if in_zone.is_empty() {
                self.await_clear = false;
            }
            return ev;
        }
        let mut used = vec![false; in_zone.len()];
        for seat in self.played_this_trick() {
            if let Some(i) = (0..in_zone.len()).filter(|&i| !used[i] && in_zone[i].seat == Some(seat)).min_by(|&a, &b| in_zone[a].at_mm.dist(c).total_cmp(&in_zone[b].at_mm.dist(c))) {
                used[i] = true;
            }
        }
        loop {
            if self.game.phase != Phase::Play || self.doubt.is_some() || self.await_clear {
                break;
            }
            let to_act = self.game.to_act;
            let pick = (0..in_zone.len()).find(|&i| !used[i] && in_zone[i].seat == Some(to_act)).or_else(|| {
                (0..in_zone.len()).find(|&i| {
                    if used[i] {
                        return false;
                    }
                    let a = angle_deg(&self.cal, in_zone[i].at_mm);
                    let mid = angle_deg(&self.cal, self.cal_seat_mid(to_act));
                    let d = ((a - mid + 540.0).rem_euclid(360.0) - 180.0).abs();
                    (45.0 - self.cfg.boundary_deg..=45.0 + self.cfg.boundary_deg).contains(&d)
                })
            });
            let Some(i) = pick else {
                if let Some(j) = (0..in_zone.len()).find(|&i| !used[i]) {
                    self.stuck += 1;
                    if self.stuck >= self.cfg.patience {
                        let d = Doubt::OutOfTurn { seen_at: in_zone[j].seat.unwrap_or(to_act), to_play: to_act };
                        self.counts.asked += 1;
                        self.doubt = Some(d.clone());
                        ev.push(Event::Doubt(d));
                    }
                }
                break;
            };
            used[i] = true;
            self.stuck = 0;
            let face = card_face(g, &in_zone[i].found);
            ev.extend(self.read_and_play(&face, to_act));
        }
        ev
    }

    fn cal_seat_mid(&self, seat: Seat) -> Pt {
        let (w, h) = (self.cal.width_mm, self.cal.height_mm);
        let mids = [Pt::new(w / 2.0, 0.0), Pt::new(w, h / 2.0), Pt::new(w / 2.0, h), Pt::new(0.0, h / 2.0)];
        mids.into_iter().find(|&m| self.cal.seat_of(m) == Some(seat)).unwrap_or(mids[seat as usize % 4])
    }

    fn read_and_play(&mut self, face: &Gray, seat: Seat) -> Vec<Event> {
        let hand: Vec<Card> = self.game.hand(seat).to_vec();
        let legal = self.game.legal_plays();
        let reading = cards::read_card(face, &ids(&hand), &self.deck, self.model.as_deref().map(|m| m as &dyn AskModel), self.cfg.sure_at);
        let (card, by, conf, ranking) = match reading {
            Reading::Sure { card, confidence, by } => {
                let by = if hand.len() == 1 {
                    By::LastCard
                } else if by == ReadBy::Model {
                    By::Model
                } else {
                    By::Matcher
                };
                (Some(to_card(card)), by, confidence, vec![])
            }
            Reading::AskPlayer { ranking } => {
                let strict = (self.cfg.sure_at + 0.25).min(0.95);
                let m = cards::match_card(face, &ids(&legal), &self.deck);
                let eyes_first_legal = ranking.first().is_some_and(|r| legal.contains(&to_card(r.0)));
                match m.best() {
                    Some(best) if legal.len() < hand.len() && eyes_first_legal && m.confidence >= strict => (Some(to_card(best)), By::Matcher, m.confidence, vec![]),
                    _ => (None, By::Matcher, 0.0, ranking.into_iter().map(|r| to_card(r.0)).collect::<Vec<_>>()),
                }
            }
        };
        match card {
            Some(card) if legal.contains(&card) => {
                self.counts.accepted += 1;
                self.play(seat, card, by, conf)
            }
            Some(card) => {
                self.counts.caught += 1;
                self.counts.asked += 1;
                let led = self.game.lead_suit().unwrap_or(card.suit);
                let why = format!("{} still holds {} and must follow suit", SEAT_WORDS[seat as usize], suit_words(led));
                let d = Doubt::NotLegal { seat, read: card, why, legal };
                self.doubt = Some(d.clone());
                vec![Event::Doubt(d)]
            }
            None => {
                self.counts.asked += 1;
                let mut likely: Vec<Card> = ranking.iter().copied().filter(|c| legal.contains(c)).collect();
                likely.extend(ranking.iter().copied().filter(|c| !legal.contains(c)));
                let d = Doubt::Unsure { seat, likely };
                self.doubt = Some(d.clone());
                vec![Event::Doubt(d)]
            }
        }
    }

    fn play(&mut self, seat: Seat, card: Card, by: By, confidence: f32) -> Vec<Event> {
        let first = self.game.board.tricks.is_empty() && self.game.board.current_trick.as_ref().is_some_and(|t| t.cards.is_empty());
        if self.game.play(card, &score_fn).is_err() {
            return vec![];
        }
        let mut ev = vec![Event::Played { seat, card, by, confidence }];
        if first && let Some(d) = self.game.dummy() {
            ev.push(Event::DummyExposed { dummy: d, cards: self.game.hand(d).to_vec() });
        }
        if self.game.board.current_trick.as_ref().is_none_or(|t| t.cards.is_empty()) {
            if let Some(t) = self.game.board.tricks.last() {
                ev.push(Event::TrickDone { number: self.game.board.tricks.len(), winner: t.winner.unwrap_or(seat) });
            }
            self.await_clear = true;
        }
        if self.game.phase == Phase::Done {
            ev.push(Event::BoardDone);
        }
        ev
    }

    pub fn correct(&mut self, card: Card) -> Result<Vec<Event>, String> {
        if self.doubt.is_none() {
            return Err("There is no question open.".into());
        }
        let seat = self.game.to_act;
        if !self.game.hand(seat).contains(&card) {
            return Err(format!("{} is not in {}'s hand (or was played already).", sgw::card_text(card), SEAT_WORDS[seat as usize]));
        }
        if !self.game.legal_plays().contains(&card) {
            let led = self.game.lead_suit().map(suit_words).unwrap_or("the suit led");
            return Err(format!("{} must follow suit with {led}; choose the card that was played.", SEAT_WORDS[seat as usize]));
        }
        self.doubt = None;
        self.stuck = 0;
        Ok(self.play(seat, card, By::Player, 1.0))
    }

    pub fn claim(&mut self, declarer_total: i64) -> Result<Vec<Event>, String> {
        self.game.apply_claim(declarer_total, &score_fn)?;
        self.doubt = None;
        Ok(vec![Event::Claimed { declarer_total: self.game.board.declarer_tricks }, Event::BoardDone])
    }
}

fn suit_words(s: Suit) -> &'static str {
    ["a spade", "a heart", "a diamond", "a club", "no trump"][s.min(4) as usize]
}

pub fn board_record(g: &Game) -> SgwBoard {
    let mut b = sgw::board_from_game(&g.board, &g.original, &LogExtras::default());
    b.title = "Played at a real table, read by the camera".into();
    b
}

pub fn sgw_text(boards: &[SgwBoard]) -> String {
    let f = SgwFile { description: "Analog table: boards played at a real table, read by the camera".into(), boards: boards.to_vec(), ..Default::default() };
    sgw::write_sgw(&f)
}

pub fn game_from_board(b: &SgwBoard) -> Result<Game, String> {
    let setup = BoardSetup { number: b.number, dealer: b.dealer, vul: b.vul };
    let mut g = if b.auction.is_empty() {
        let c = b.contract.ok_or("The board has no auction and no contract.")?;
        let mut g = game_after_auction(&b.hands, &setup, &[]).or_else(|_| {
            let board = BoardState { board_number: b.number, dealer: b.dealer, vulnerability: Some(b.vul), hands: [0, 1, 2, 3].map(|s| Some(Hand { cards: b.hands[s].clone() })), ..Default::default() };
            Ok::<Game, String>(Game::from_board(board))
        })?;
        g.set_contract_direct(c);
        g
    } else {
        game_after_auction(&b.hands, &setup, &b.auction)?
    };
    for t in &b.tricks {
        for &c in &t.cards {
            g.play(c, &score_fn).map_err(|e| format!("The play does not stand: {e}."))?;
        }
    }
    if g.phase == Phase::Play {
        let total = b.declarer_tricks.ok_or("The board ends before the last trick with no claim.")?;
        g.apply_claim(total, &score_fn)?;
    }
    Ok(g)
}

pub trait TableScreens {
    fn camera(&mut self) -> Result<Box<dyn Camera>, String>;
    fn calibration(&mut self) -> Result<Calibration, String>;
    fn deck(&mut self) -> Result<Deck, String>;
    fn setup(&mut self) -> BoardSetup;
    fn auction(&mut self, setup: &BoardSetup, hands: &[Vec<Card>; 4]) -> Option<Vec<Bid>>;
    fn pick_card(&mut self, ask: &Ask) -> Option<Card>;
    fn claim(&mut self, _game: &Game, _camera_ended: bool) -> Option<i64> {
        None
    }
    fn status(&mut self, _line: &str) {}
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    pub question: String,
    pub seat: Seat,
    pub likely: Vec<Card>,
    pub allowed: Vec<Card>,
    pub play_index: Option<usize>,
}

pub struct SessionResult {
    pub game: Game,
    pub deal_read: usize,
    pub deal_asked: usize,
    pub counts: ReadCounts,
    pub events: Vec<Event>,
}

fn gray_of(f: &iq_vision::Frame) -> Result<Gray, String> {
    f.to_rgb().map(|r| r.to_gray()).map_err(|e| e.to_string())
}

pub fn run_session(screens: &mut dyn TableScreens, cfg: TrackerConfig) -> Result<SessionResult, String> {
    let cal = screens.calibration()?;
    let deck = screens.deck()?;
    if deck.len() < 52 {
        return Err(format!("The deck is not learned yet ({} of 52 cards).", deck.len()));
    }
    let setup = screens.setup();
    let mut cam = screens.camera()?;
    let mut steady = Steadiness::default();
    steady.need = cfg.steady_frames.max(1);
    screens.status("Please lay out the four hands face up, each in front of its seat.");
    let scan = loop {
        let f = match cam.grab() {
            Ok(f) => f,
            Err(CameraError::End) => return Err("The pictures ended before the four hands were seen.".into()),
            Err(e) => return Err(e.to_string()),
        };
        let g = gray_of(&f)?;
        if steady.feed(&g) && cards_on_table(&g, &cal).len() >= 40 {
            break scan_deal(&g, &cal, &deck, cfg.sure_at);
        }
    };
    let mut scan = scan;
    let deal_read = scan.accepted();
    let mut deal_asked = 0;
    for (seat, i) in scan.to_fix() {
        let likely = match &scan.hands[seat as usize][i] {
            Slot::Unknown { likely } => likely.clone(),
            _ => vec![],
        };
        let free = scan.unclaimed();
        let question = format!("A card of {} could not be read. Which card is it?", SEAT_WORDS[seat as usize]);
        deal_asked += 1;
        let ask = Ask { question, seat, likely, allowed: free, play_index: None };
        let c = screens.pick_card(&ask).ok_or_else(|| format!("Stopped: {}", ask.question))?;
        scan.fill(seat, i, c)?;
    }
    let hands = scan.hands()?;
    let auction = screens.auction(&setup, &hands).ok_or("Stopped before the auction was entered.")?;
    let game = game_after_auction(&hands, &setup, &auction)?;
    let mut t = TrickTracker::new(game, cal, deck, cfg);
    t.wait_for_clear_table();
    let mut events = vec![];
    screens.status("Waiting for the opening lead.");
    loop {
        if t.finished() {
            break;
        }
        let f = match cam.grab() {
            Ok(f) => Some(f),
            Err(CameraError::End) => None,
            Err(e) => return Err(e.to_string()),
        };
        let ended = f.is_none();
        if let Some(f) = f {
            let ev = t.feed(&gray_of(&f)?);
            events.extend(ev);
        }
        while let Some(d) = t.doubt().cloned() {
            let (likely, allowed) = match &d {
                Doubt::Unsure { likely, .. } => (likely.clone(), t.game.legal_plays()),
                Doubt::NotLegal { legal, .. } => (legal.clone(), legal.clone()),
                Doubt::OutOfTurn { .. } => (t.game.legal_plays(), t.game.legal_plays()),
            };
            screens.status(&d.words());
            let n = t.game.board.tricks.len() * 4 + t.game.board.current_trick.as_ref().map_or(0, |x| x.cards.len());
            let ask = Ask { question: d.words(), seat: t.game.to_act, likely, allowed, play_index: Some(n) };
            let c = screens.pick_card(&ask).ok_or_else(|| format!("Stopped: {}", ask.question))?;
            events.extend(t.correct(c)?);
        }
        if !t.finished()
            && let Some(n) = screens.claim(&t.game, ended)
        {
            events.extend(t.claim(n)?);
        }
        if ended && !t.finished() {
            return Err(format!("The pictures ended after {} tricks, with no claim.", t.game.board.tricks.len()));
        }
    }
    Ok(SessionResult { game: t.game, deal_read, deal_asked, counts: t.counts, events })
}

pub struct RecordedSession {
    pub dir: PathBuf,
    keys: Vec<(String, String)>,
    answers: std::collections::VecDeque<Card>,
    expected: Option<SgwBoard>,
}

impl RecordedSession {
    pub fn open(dir: &Path) -> Result<RecordedSession, String> {
        let text = std::fs::read_to_string(dir.join("session.txt")).map_err(|e| format!("{}: {e}", dir.join("session.txt").display()))?;
        let keys: Vec<(String, String)> = text
            .lines()
            .filter(|l| !l.trim_start().starts_with('#'))
            .filter_map(|l| l.split_once('=').map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().trim_matches('"').to_string())))
            .collect();
        let expected = match dir.join("expected.sgw") {
            p if p.exists() => sgw::read_file(&p)?.boards.into_iter().next(),
            _ => None,
        };
        let mut s = RecordedSession { dir: dir.to_path_buf(), keys, answers: Default::default(), expected };
        let answers = s.key("answers").unwrap_or_default();
        for tok in answers.split_whitespace() {
            s.answers.push_back(sgw::parse_card(tok).ok_or_else(|| format!("\"{tok}\" is not a card (answers in session.txt)."))?);
        }
        Ok(s)
    }
    fn key(&self, k: &str) -> Option<String> {
        self.keys.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone())
    }
    pub fn config(&self) -> TrackerConfig {
        let mut c = TrackerConfig::default();
        if let Some(n) = self.key("steady").and_then(|v| v.parse().ok()) {
            c.steady_frames = n;
        }
        c
    }
}

fn pngs(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")))
        .collect();
    v.sort();
    Ok(v)
}

impl TableScreens for RecordedSession {
    fn camera(&mut self) -> Result<Box<dyn Camera>, String> {
        Ok(Box::new(PictureCamera::from_folder(&self.dir.join("frames"), false).map_err(|e| e.to_string())?))
    }
    fn calibration(&mut self) -> Result<Calibration, String> {
        iq_vision::calib::load(&self.dir.join("analog_table.toml"))
    }
    fn deck(&mut self) -> Result<Deck, String> {
        let cal = self.calibration()?;
        let files = pngs(&self.dir.join("deck"))?;
        if files.len() != 4 {
            return Err("The deck folder needs four pictures (clubs, diamonds, hearts, spades).".into());
        }
        let mut deck = Deck::default();
        for (f, suit) in files.iter().zip([CLUBS, DIAMONDS, HEARTS, SPADES]) {
            let bytes = std::fs::read(f).map_err(|e| format!("{}: {e}", f.display()))?;
            let g = iq_vision::image::decode_png(&bytes)?.to_gray();
            learn_suit_row(&mut deck, &g, &cal, suit).map_err(|e| format!("{}: {e}", f.display()))?;
        }
        Ok(deck)
    }
    fn setup(&mut self) -> BoardSetup {
        let mut s = BoardSetup::for_number(self.key("board").and_then(|v| v.parse().ok()).unwrap_or(1));
        if let Some(d) = self.key("dealer").and_then(|v| v.chars().next()).and_then(seat_from_char) {
            s.dealer = d;
        }
        if let Some(v) = self.key("vulnerable").and_then(|v| Vulnerability::from_value(&v)) {
            s.vul = v;
        }
        s
    }
    fn auction(&mut self, setup: &BoardSetup, _hands: &[Vec<Card>; 4]) -> Option<Vec<Bid>> {
        let mut a = AuctionEntry::new(setup.dealer);
        a.enter_text(&self.key("auction")?).ok()?;
        a.done().then(|| a.calls().to_vec())
    }
    fn pick_card(&mut self, ask: &Ask) -> Option<Card> {
        if let Some(c) = self.answers.pop_front() {
            return ask.allowed.contains(&c).then_some(c);
        }
        let b = self.expected.as_ref()?;
        let c = match ask.play_index {
            None => b.hands[ask.seat as usize].iter().copied().find(|c| ask.allowed.contains(c)),
            Some(n) => b.tricks.iter().flat_map(|t| t.cards.iter().copied()).nth(n),
        }?;
        ask.allowed.contains(&c).then_some(c)
    }
    fn claim(&mut self, _game: &Game, camera_ended: bool) -> Option<i64> {
        if camera_ended { self.key("claim").and_then(|v| v.parse().ok()) } else { None }
    }
}

pub fn run_recorded(dir: &Path) -> Result<(SessionResult, String), String> {
    let mut s = RecordedSession::open(dir)?;
    let cfg = s.config();
    let r = run_session(&mut s, cfg)?;
    let text = session_text(&r);
    Ok((r, text))
}

pub fn session_text(r: &SessionResult) -> String {
    let claim = r.events.iter().find_map(|e| match e {
        Event::Claimed { declarer_total } => Some(format!("\nClaimed: {declarer_total} tricks to the declaring side.")),
        _ => None,
    });
    format!(
        "Deal: {} of 52 cards read by the camera, {} chosen by the player.\nPlay: {} cards read by the camera, {} questions to the player ({} readings stopped by the rules).{}",
        r.deal_read, r.deal_asked, r.counts.accepted, r.counts.asked, r.counts.caught, claim.unwrap_or_default()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_mapping_round_trips() {
        for c in CardId::all() {
            assert_eq!(to_card_id(to_card(c)), c);
        }
        assert_eq!(to_card(CardId::parse("AS").unwrap()), Card::new(SPADES, 0));
        assert_eq!(to_card(CardId::parse("2C").unwrap()), Card::new(CLUBS, 12));
    }

    #[test]
    fn auction_entry_checks_calls() {
        let mut a = AuctionEntry::new(NORTH);
        assert!(a.enter_text("1NT P 1S").is_err());
        assert!(a.calls().is_empty());
        a.enter_text("1NT, P 3NT P P P").unwrap();
        assert!(a.done());
        assert_eq!(a.contract().map(|c| c.declarer), Some(NORTH));
        assert!(a.enter(game::pass()).is_err());
    }
}
