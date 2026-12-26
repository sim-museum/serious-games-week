// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::bidder::side_systems::{self, SysArg};
use crate::bidder::{bid_sim, nb_top};
use crate::bidder_base as bb;
use crate::bidding_systems as sysm;
use crate::models::*;
use crate::play::engine::{Action, Engine};
use crate::play::{lead_sim, nopeek, signals};
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Env {
    pub sys_dir: PathBuf,
    pub data_dir: PathBuf,
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub prefs: side_systems::Prefs,
    pub use_nopeek: bool,
    pub sim_bidding: bool,
    pub sim_leads: bool,
    pub signalling: bool,
    pub udca: bool,
    pub use_dd_play: bool,
    pub use_mc_play: bool,
    pub swap_ns_declarer: bool,
    pub show_alert_marks: bool,
    pub legacy_colors: bool,
    pub ai_analysis: bool,
    pub conv: Option<SideConv>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SideConv {
    pub att_up: [bool; 2],
    pub cnt_up: [bool; 2],
    pub lead: [crate::play::native_lead::LeadConv; 2],
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            prefs: side_systems::Prefs { native_bidding_system: Some("Precision90M".into()), ns_bidding_system: Some(String::new()), ew_bidding_system: Some(String::new()) },
            use_nopeek: true,
            sim_bidding: true,
            sim_leads: true,
            signalling: true,
            udca: false,
            use_dd_play: false,
            use_mc_play: false,
            swap_ns_declarer: true,
            show_alert_marks: true,
            legacy_colors: false,
            ai_analysis: false,
            conv: None,
        }
    }
}

pub fn parse_cfg(text: &str) -> std::collections::BTreeMap<String, String> {
    let mut m = std::collections::BTreeMap::new();
    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = l.split_once('=') {
            m.insert(k.trim().to_string(), v.trim().trim_matches('"').to_string());
        }
    }
    m
}

impl Settings {
    pub fn from_cfg(text: &str) -> Settings {
        let m = parse_cfg(text);
        let mut s = Settings::default();
        let flag = |k: &str, d: bool| m.get(k).map(|v| v == "1").unwrap_or(d);
        s.use_nopeek = flag("preference.use_nopeek_play", s.use_nopeek);
        s.sim_bidding = flag("preference.sim_bidding_enabled", s.sim_bidding);
        s.sim_leads = flag("preference.sim_leads_enabled", s.sim_leads);
        s.signalling = flag("preference.signalling_enabled", s.signalling);
        s.use_dd_play = flag("preference.use_dd_play", s.use_dd_play);
        s.use_mc_play = flag("preference.use_mc_play", s.use_mc_play);
        s.swap_ns_declarer = flag("preference.swap_ns_declarer", s.swap_ns_declarer);
        s.show_alert_marks = flag("preference.show_alert_marks", s.show_alert_marks);
        s.legacy_colors = flag("preference.legacy_colors", s.legacy_colors);
        s.ai_analysis = flag("preference.claude_code_enabled", s.ai_analysis);
        if let Some(v) = m.get("preference.signalling") {
            s.udca = v.eq_ignore_ascii_case("udca");
        }
        if let Some(v) = m.get("preference.native_bidding_system") {
            if !v.is_empty() {
                s.prefs.native_bidding_system = Some(v.clone());
            }
        }
        if let Some(v) = m.get("preference.ns_bidding_system") {
            s.prefs.ns_bidding_system = Some(v.clone());
        }
        if let Some(v) = m.get("preference.ew_bidding_system") {
            s.prefs.ew_bidding_system = Some(v.clone());
        }
        s
    }

    pub fn side_names(&self) -> (String, String) {
        side_systems::side_names_from_prefs(Some(&self.prefs))
    }

    pub fn apply_process(&self) {
        bid_sim::set_enabled(self.sim_bidding);
        lead_sim::set_enabled(self.sim_leads);
        signals::set_enabled(self.signalling);
        signals::apply_conventions(self.udca, self.conv.as_ref().map(|c| (c.att_up, c.cnt_up)));
        match &self.conv {
            Some(c) => crate::play::native_lead::set_side_leads(c.lead),
            None => crate::play::native_lead::set_side_leads(Default::default()),
        }
    }

    pub fn begin_auction(&self, env: &Env) {
        let (ns, ew) = self.side_names();
        if ns == ew {
            side_systems::set_sides(&env.sys_dir, &SysArg::None, &SysArg::None);
        } else {
            side_systems::set_sides(&env.sys_dir, &SysArg::Name(ns), &SysArg::Name(ew));
        }
    }

    pub fn begin_play(&self, env: &Env) {
        self.begin_auction(env);
        bid_sim::set_table_system_from_prefs(&env.sys_dir, Some(&self.prefs));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Bidding,
    Play,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Actor {
    Human(Seat),
    Computer(Seat),
    Nobody,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub contract: Option<Contract>,
    pub declarer_tricks: i64,
    pub ns_score: i64,
    pub ew_score: i64,
}

#[derive(Clone, Debug)]
pub struct Game {
    pub board: BoardState,
    pub original: [Vec<Card>; 4],
    pub phase: Phase,
    pub to_act: Seat,
    pub human: Seat,
    pub partner_human: bool,
    pub contract: Option<Contract>,
    pub ns_tricks: i64,
    pub ew_tricks: i64,
    pub last_trick: Option<Trick>,
    pub outcome: Option<Outcome>,
}

pub fn bid_to_str(b: &Bid) -> String {
    if b.is_pass {
        return "PASS".into();
    }
    if b.is_double {
        return "X".into();
    }
    if b.is_redouble {
        return "XX".into();
    }
    let s = match b.suit {
        Some(NOTRUMP) => "NT".to_string(),
        Some(s) => suit_to_char(s).to_string(),
        None => "?".to_string(),
    };
    format!("{}{}", b.level, s)
}

pub fn pass() -> Bid {
    Bid { is_pass: true, ..Default::default() }
}
pub fn double() -> Bid {
    Bid { is_double: true, ..Default::default() }
}
pub fn redouble() -> Bid {
    Bid { is_redouble: true, ..Default::default() }
}
pub fn level_bid(level: i64, suit: Suit) -> Bid {
    Bid { level, suit: Some(suit), ..Default::default() }
}

fn seat_at(dealer: Seat, i: usize) -> Seat {
    ((dealer as usize + i) % 4) as Seat
}

pub fn call_is_legal(auction: &[Bid], dealer: Seat, b: &Bid) -> bool {
    let seat = seat_at(dealer, auction.len());
    let mut bids: Vec<(Seat, Bid)> = Vec::with_capacity(auction.len());
    for (i, x) in auction.iter().enumerate() {
        bids.push((seat_at(dealer, i), x.clone()));
    }
    bb::is_legal_bid(Some(b), seat, &bids).unwrap_or(false)
}

pub fn auction_over(auction: &[Bid]) -> bool {
    let first_bid_made = auction.iter().any(|b| !b.is_pass);
    let mut run = 0;
    for b in auction.iter().rev() {
        if b.is_pass {
            run += 1;
        } else {
            break;
        }
    }
    if first_bid_made {
        run >= 3
    } else {
        run >= 4
    }
}

pub fn determine_contract(auction: &[Bid], dealer: Seat) -> Option<Contract> {
    let mut level = 0u8;
    let mut suit: Option<Suit> = None;
    let mut declarer: Option<Seat> = None;
    let mut doubled = false;
    let mut redoubled = false;
    for (i, bid) in auction.iter().enumerate() {
        if !bid.is_pass && !bid.is_double && !bid.is_redouble {
            level = bid.level as u8;
            suit = bid.suit;
            let bidder = seat_at(dealer, i);
            let side_ns = seat_is_ns(bidder);
            for (j, b) in auction[..=i].iter().enumerate() {
                if !b.is_pass && !b.is_double && !b.is_redouble && b.suit == suit {
                    let bs = seat_at(dealer, j);
                    if seat_is_ns(bs) == side_ns {
                        declarer = Some(bs);
                        break;
                    }
                }
            }
            doubled = false;
            redoubled = false;
        } else if bid.is_double {
            doubled = true;
            redoubled = false;
        } else if bid.is_redouble {
            redoubled = true;
        }
    }
    if level == 0 {
        return None;
    }
    Some(Contract { level, suit: suit?, doubled, redoubled, declarer: declarer? })
}

pub fn legal_cards(hand: &[Card], lead: Option<Suit>) -> Vec<Card> {
    match lead {
        Some(s) if hand.iter().any(|c| c.suit == s) => hand.iter().copied().filter(|c| c.suit == s).collect(),
        _ => hand.to_vec(),
    }
}

pub fn sorted_cards(cards: &[Card]) -> Vec<Card> {
    let mut v = cards.to_vec();
    v.sort_by_key(|c| (c.suit, c.rank));
    v
}

impl Game {
    pub fn from_board(board: BoardState) -> Game {
        let mut original: [Vec<Card>; 4] = Default::default();
        for s in 0..4 {
            original[s] = board.hands[s].as_ref().map(|h| h.cards.clone()).unwrap_or_default();
        }
        let to_act = board.dealer;
        Game { board, original, phase: Phase::Bidding, to_act, human: SOUTH, partner_human: true, contract: None, ns_tricks: 0, ew_tricks: 0, last_trick: None, outcome: None }
    }

    pub fn new_board(env: &Env, number: i64) -> Result<Game, String> {
        let e = Engine::new(&env.sys_dir.to_string_lossy(), &env.data_dir.to_string_lossy(), None, false);
        let board = e.random_deal(Some(number))?;
        Ok(Game::from_board(board))
    }

    pub fn seat_person(&mut self, human: Seat, partner_human: bool) {
        self.human = human;
        self.partner_human = partner_human;
    }

    pub fn hand(&self, seat: Seat) -> &[Card] {
        self.board.hands[seat as usize].as_ref().map(|h| h.cards.as_slice()).unwrap_or(&[])
    }

    pub fn declarer(&self) -> Option<Seat> {
        self.contract.map(|c| c.declarer)
    }
    pub fn dummy(&self) -> Option<Seat> {
        self.declarer().map(seat_partner)
    }

    pub fn dummy_exposed(&self) -> bool {
        self.phase != Phase::Bidding && (!self.board.tricks.is_empty() || self.board.current_trick.as_ref().is_some_and(|t| !t.cards.is_empty()))
    }

    pub fn human_plays(&self, seat: Seat) -> bool {
        if !self.partner_human {
            return match self.contract {
                Some(c) if self.phase == Phase::Play => (seat == self.human && c.declarer != seat_partner(self.human)) || (c.declarer == self.human && seat == seat_partner(self.human)),
                _ => seat == self.human,
            };
        }
        if seat == self.human {
            return true;
        }
        match self.contract {
            Some(c) if self.phase == Phase::Play => seat_is_ns(c.declarer) == seat_is_ns(self.human) && seat == seat_partner(self.human),
            _ => false,
        }
    }

    pub fn actor(&self) -> Actor {
        match self.phase {
            Phase::Done => Actor::Nobody,
            Phase::Bidding => {
                if self.to_act == self.human {
                    Actor::Human(self.to_act)
                } else {
                    Actor::Computer(self.to_act)
                }
            }
            Phase::Play => {
                if self.human_plays(self.to_act) {
                    Actor::Human(self.to_act)
                } else {
                    Actor::Computer(self.to_act)
                }
            }
        }
    }

    pub fn legal_calls(&self) -> Vec<Bid> {
        if self.phase != Phase::Bidding {
            return vec![];
        }
        let mut v = vec![pass()];
        for b in [double(), redouble()] {
            if call_is_legal(&self.board.auction, self.board.dealer, &b) {
                v.push(b);
            }
        }
        for level in 1..=7 {
            for suit in [CLUBS, DIAMONDS, HEARTS, SPADES, NOTRUMP] {
                let b = level_bid(level, suit);
                if call_is_legal(&self.board.auction, self.board.dealer, &b) {
                    v.push(b);
                }
            }
        }
        v
    }

    pub fn call(&mut self, bid: Bid) -> Result<(), String> {
        if self.phase != Phase::Bidding {
            return Err("not bidding".into());
        }
        if !call_is_legal(&self.board.auction, self.board.dealer, &bid) {
            return Err(format!("illegal call {}", bid_to_str(&bid)));
        }
        self.board.auction.push(bid);
        if !auction_over(&self.board.auction) {
            self.to_act = seat_next(self.to_act);
            return Ok(());
        }
        match determine_contract(&self.board.auction, self.board.dealer) {
            None => {
                self.phase = Phase::Done;
                self.outcome = Some(Outcome { contract: None, declarer_tricks: 0, ns_score: 0, ew_score: 0 });
            }
            Some(c) => {
                self.contract = Some(c);
                self.board.contract = Some(c);
                self.phase = Phase::Play;
                let leader = seat_next(c.declarer);
                self.to_act = leader;
                self.board.current_trick = Some(Trick { cards: vec![], leader, winner: None });
            }
        }
        Ok(())
    }

    pub fn set_contract_direct(&mut self, c: Contract) {
        self.board.auction = vec![Bid { level: c.level as i64, suit: Some(c.suit), is_double: c.doubled, is_redouble: c.redoubled, ..Default::default() }];
        self.contract = Some(c);
        self.board.contract = Some(c);
        self.phase = Phase::Play;
        let leader = seat_next(c.declarer);
        self.to_act = leader;
        self.board.current_trick = Some(Trick { cards: vec![], leader, winner: None });
    }

    fn trump(&self) -> Option<Suit> {
        self.contract.and_then(|c| if c.suit != NOTRUMP { Some(c.suit) } else { None })
    }

    pub fn lead_suit(&self) -> Option<Suit> {
        self.board.current_trick.as_ref().and_then(|t| t.cards.first().map(|c| c.suit))
    }

    pub fn legal_plays(&self) -> Vec<Card> {
        if self.phase != Phase::Play {
            return vec![];
        }
        legal_cards(self.hand(self.to_act), self.lead_suit())
    }

    pub fn play(&mut self, card: Card, score: &dyn Fn(&Contract, i32, bool) -> i64) -> Result<(), String> {
        if self.phase != Phase::Play {
            return Err("not playing".into());
        }
        if !self.legal_plays().contains(&card) {
            return Err(format!("illegal card {}", card.to_str()));
        }
        self.play_recorded(card, score)
    }

    pub fn play_recorded(&mut self, card: Card, score: &dyn Fn(&Contract, i32, bool) -> i64) -> Result<(), String> {
        if self.phase != Phase::Play {
            return Err("not playing".into());
        }
        if !self.hand(self.to_act).contains(&card) {
            return Err(format!("card {} is not in the hand", card.to_str()));
        }
        let seat = self.to_act;
        let trump = self.trump();
        let contract = self.contract.unwrap();
        if let Some(h) = self.board.hands[seat as usize].as_mut() {
            if let Some(p) = h.cards.iter().position(|c| *c == card) {
                h.cards.remove(p);
            }
        }
        let trick = self.board.current_trick.as_mut().expect("trick in progress");
        trick.cards.push(card);
        if trick.cards.len() < 4 {
            self.to_act = seat_next(seat);
            return Ok(());
        }
        let winner = trick_winner(&trick.cards, trick.leader, trump);
        trick.winner = Some(winner);
        let done = self.board.current_trick.take().unwrap();
        if seat_is_ns(winner) == seat_is_ns(contract.declarer) {
            self.board.declarer_tricks += 1;
        } else {
            self.board.defense_tricks += 1;
        }
        if seat_is_ns(winner) {
            self.ns_tricks += 1;
        } else {
            self.ew_tricks += 1;
        }
        self.board.tricks.push(done.clone());
        self.last_trick = Some(done);
        if self.board.tricks.len() < 13 {
            self.to_act = winner;
            self.board.current_trick = Some(Trick { cards: vec![], leader: winner, winner: None });
            return Ok(());
        }
        let vulnerable = self.board.vul().is_vulnerable(contract.declarer);
        let s = score(&contract, self.board.declarer_tricks as i32, vulnerable);
        let (ns, ew) = if seat_is_ns(contract.declarer) { (s, -s) } else { (-s, s) };
        self.outcome = Some(Outcome { contract: Some(contract), declarer_tricks: self.board.declarer_tricks, ns_score: ns, ew_score: ew });
        self.phase = Phase::Done;
        Ok(())
    }

    pub fn apply_claim(&mut self, declarer_total: i64, score: &dyn Fn(&Contract, i32, bool) -> i64) -> Result<(), String> {
        if self.phase != Phase::Play {
            return Err("nothing to claim".into());
        }
        let contract = self.contract.ok_or("no contract")?;
        let declarer_total = declarer_total.clamp(self.board.declarer_tricks, 13 - self.board.defense_tricks);
        let defense_total = 13 - declarer_total;
        self.board.declarer_tricks = declarer_total;
        self.board.defense_tricks = defense_total;
        let (ns, ew) = if seat_is_ns(contract.declarer) { (declarer_total, defense_total) } else { (defense_total, declarer_total) };
        self.ns_tricks = ns;
        self.ew_tricks = ew;
        self.board.current_trick = None;
        let vulnerable = self.board.vul().is_vulnerable(contract.declarer);
        let s = score(&contract, declarer_total as i32, vulnerable);
        let (ns_score, ew_score) = if seat_is_ns(contract.declarer) { (s, -s) } else { (-s, s) };
        self.outcome = Some(Outcome { contract: Some(contract), declarer_tricks: declarer_total, ns_score, ew_score });
        self.phase = Phase::Done;
        Ok(())
    }

    pub fn snapshot(&self) -> BoardState {
        let mut b = self.board.clone();
        if self.phase == Phase::Play {
            fill_unknown_hands(&mut b);
        }
        b
    }
}

pub fn fill_unknown_hands(b: &mut BoardState) {
    let mut played = [0usize; 4];
    let mut seen = [false; 52];
    for t in b.tricks.iter().chain(b.current_trick.iter()) {
        for (i, c) in t.cards.iter().enumerate() {
            played[(t.leader as usize + i) % 4] += 1;
            seen[c.code52() as usize] = true;
        }
    }
    let mut need = [0usize; 4];
    for s in 0..4 {
        let have = b.hands[s].as_ref().map(|h| h.cards.len()).unwrap_or(0);
        for c in b.hands[s].iter().flat_map(|h| h.cards.iter()) {
            seen[c.code52() as usize] = true;
        }
        need[s] = 13usize.saturating_sub(played[s] + have);
    }
    if need.iter().all(|n| *n == 0) {
        return;
    }
    let unseen: Vec<u8> = (0..52u8).filter(|c| !seen[*c as usize]).collect();
    if unseen.len() != need.iter().sum::<usize>() {
        return;
    }
    let mut give: [Vec<Card>; 4] = Default::default();
    let mut seat = 0usize;
    for code in unseen {
        while give[seat].len() >= need[seat] {
            seat = (seat + 1) % 4;
        }
        give[seat].push(Card::from_code52(code));
        seat = (seat + 1) % 4;
    }
    for s in 0..4 {
        if need[s] > 0 {
            let h = b.hands[s].get_or_insert_with(|| Hand { cards: vec![] });
            h.cards.extend(give[s].iter().copied());
        }
    }
}

pub fn exit_clean(code: i32) -> ! {
    let _ = crate::dds::hold_for_exit(std::time::Duration::from_secs(10));
    iq_common::procs::hard_exit(code)
}

pub fn engine(env: &Env) -> Engine {
    Engine::new(&env.sys_dir.to_string_lossy(), &env.data_dir.to_string_lossy(), None, false)
}

pub fn engine_score(env: &Env) -> impl Fn(&Contract, i32, bool) -> i64 {
    let e = engine(env);
    move |c, t, v| e.calculate_score(Some(c), t, v)
}

pub fn computer_call(env: &Env, st: &Settings, board: &BoardState, seat: Seat) -> (Bid, String) {
    let (ns, ew) = st.side_names();
    let name = if seat_is_ns(seat) { ns } else { ew };
    let system = sysm::get_system(&env.sys_dir, &name);
    match board.hand(seat) {
        Some(h) if !h.cards.is_empty() => nb_top::get_bid(&env.data_dir, h, seat, board.dealer, board.vul(), &board.auction, &system),
        _ => (pass(), "NoHand".into()),
    }
}

pub fn computer_card(env: &Env, st: &Settings, board: &BoardState, seat: Seat) -> Option<Card> {
    signals::set_reader(Some(seat));
    let r = computer_card_inner(env, st, board, seat);
    signals::set_reader(None);
    r
}

fn computer_card_inner(env: &Env, st: &Settings, board: &BoardState, seat: Seat) -> Option<Card> {
    let trick_cards: Vec<Card> = board.current_trick.as_ref().map(|t| t.cards.clone()).unwrap_or_default();
    let mut card: Option<Card> = None;
    if st.use_nopeek {
        card = nopeek::decide(board, seat, &trick_cards, true, &mut nopeek::Explain::off()).ok().flatten();
    }
    if card.is_none() {
        let mut e = engine(env);
        let resp = if trick_cards.is_empty() && board.tricks.is_empty() { Some(e.get_opening_lead(board)) } else { e.get_mc_card_play(board, seat, &trick_cards, 40).ok() };
        if let Some(r) = resp {
            if let Action::Card(c) = r.action {
                card = Some(c);
            }
        }
    }
    if card.is_none() {
        let hand = board.hand(seat).map(|h| h.cards.clone()).unwrap_or_default();
        let lead = trick_cards.first().map(|c| c.suit);
        card = match lead {
            Some(s) => hand.iter().copied().find(|c| c.suit == s).or_else(|| hand.first().copied()),
            None => hand.first().copied(),
        };
    }
    card
}

pub fn card_hint(env: &Env, st: &Settings, board: &BoardState, seat: Seat) -> Option<(Card, String)> {
    card_hint_report(env, st, board, seat).map(|(c, why, _)| (c, why))
}

pub fn card_hint_report(env: &Env, st: &Settings, board: &BoardState, seat: Seat) -> Option<(Card, String, Option<crate::hint_why::HintReport>)> {
    signals::set_reader(Some(seat));
    nopeek::clear_hint_stats();
    nopeek::set_hint_samples(Some(crate::hint_why::HINT_LAYOUTS));
    let _own = if hint_seed_on() { Some(seed_hint_stream(board, seat)) } else { None };
    let r = card_hint_inner(env, st, board, seat);
    drop(_own);
    nopeek::set_hint_samples(None);
    signals::set_reader(None);
    r
}

thread_local! {
    static HINT_SEED_SALT: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

pub fn set_hint_seed_salt(salt: &str) {
    HINT_SEED_SALT.with(|s| *s.borrow_mut() = salt.to_string());
}

pub fn hint_seed_on() -> bool {
    std::env::var("BIQ_HINT_SEED").map(|v| v.trim() != "0").unwrap_or(true)
}

fn seed_hint_stream(board: &BoardState, seat: Seat) -> crate::play::declarer_search::OwnStream {
    let trick: Vec<Card> = board.current_trick.as_ref().map(|t| t.cards.clone()).unwrap_or_default();
    let salt = HINT_SEED_SALT.with(|s| format!("hint|{}", s.borrow()));
    let n = nopeek::decision_seed(board, seat, Some(&trick), &salt).unwrap_or(0);
    crate::play::declarer_search::OwnStream::begin_scoped(n as u128)
}

fn card_hint_inner(env: &Env, st: &Settings, board: &BoardState, seat: Seat) -> Option<(Card, String, Option<crate::hint_why::HintReport>)> {
    let trick_cards: Vec<Card> = board.current_trick.as_ref().map(|t| t.cards.clone()).unwrap_or_default();
    if st.use_nopeek {
        let mut ex = nopeek::Explain::dict();
        if let Ok(Some(c)) = nopeek::decide(board, seat, &trick_cards, true, &mut ex) {
            let why = ex.reason.clone().or(ex.tag.clone()).unwrap_or_default();
            if let Some(stats) = nopeek::take_hint_stats() {
                if stats.cards.contains(&c.code52()) {
                    if let Some(rep) = crate::hint_why::report(board, &stats, c) {
                        return Some((rep.card, rep.text.clone(), Some(rep)));
                    }
                }
            }
            return Some((c, why, None));
        }
    }
    computer_card(env, st, board, seat).map(|c| (c, "the engine's play".to_string(), None))
}

pub fn claim_check(env: &Env, board: &BoardState) -> Option<(String, i64, i64)> {
    let e = engine(env);
    e.can_claim_remaining(board).map(|c| (c.claimer_side.to_string(), c.declarer_side_tricks, c.defense_side_tricks))
}

pub fn claim_check_by(env: &Env, board: &BoardState, claimer: Seat) -> Option<(String, i64, i64)> {
    let e = engine(env);
    e.can_claim_by(board, seat_is_ns(claimer)).map(|c| (c.claimer_side.to_string(), c.declarer_side_tricks, c.defense_side_tricks))
}

impl Game {
    pub fn step_computer(&mut self, env: &Env, st: &Settings) -> Result<(), String> {
        match self.phase {
            Phase::Bidding => {
                if self.board.auction.is_empty() {
                    st.begin_auction(env);
                }
                let (b, _who) = computer_call(env, st, &self.board, self.to_act);
                self.call(b)?;
                if self.phase == Phase::Play {
                    st.begin_play(env);
                }
                Ok(())
            }
            Phase::Play => {
                let seat = self.to_act;
                let card = computer_card(env, st, &self.board, seat).ok_or("no card")?;
                self.play(card, &engine_score(env))
            }
            Phase::Done => Err("board is over".into()),
        }
    }

    pub fn play_all_computer(&mut self, env: &Env, st: &Settings) -> Result<(), String> {
        while self.phase != Phase::Done {
            self.step_computer(env, st)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn auc(s: &str) -> Vec<Bid> {
        s.split_whitespace()
            .map(|t| match t {
                "P" => pass(),
                "X" => double(),
                "XX" => redouble(),
                _ => {
                    let level = t[..1].parse::<i64>().unwrap();
                    let suit = match &t[1..] {
                        "S" => SPADES,
                        "H" => HEARTS,
                        "D" => DIAMONDS,
                        "C" => CLUBS,
                        _ => NOTRUMP,
                    };
                    level_bid(level, suit)
                }
            })
            .collect()
    }

    #[test]
    fn auction_end_rules() {
        assert!(!auction_over(&auc("")));
        assert!(!auction_over(&auc("P P P")));
        assert!(auction_over(&auc("P P P P")));
        assert!(!auction_over(&auc("1C P P")));
        assert!(auction_over(&auc("1C P P P")));
        assert!(!auction_over(&auc("1C P P X")));
        assert!(auction_over(&auc("1C P P X P P P")));
        assert!(!auction_over(&auc("P P P 1C")));
        assert!(auction_over(&auc("P 1C P P P")));
        assert!(!auction_over(&auc("1C P P 1H")));
    }

    #[test]
    fn declarer_is_first_to_name_the_strain() {
        let c = determine_contract(&auc("1H P 2H P 4H P P P"), NORTH).unwrap();
        assert_eq!((c.level, c.suit, c.declarer), (4, HEARTS, NORTH));
        let c = determine_contract(&auc("1D 1S 1NT 2S P P 2NT P P P"), NORTH).unwrap();
        assert_eq!((c.level, c.suit, c.declarer), (2, NOTRUMP, SOUTH));
        let c = determine_contract(&auc("P 1H 2D 2H 3D P P P"), NORTH).unwrap();
        assert_eq!((c.level, c.suit, c.declarer), (3, DIAMONDS, SOUTH));
        let c = determine_contract(&auc("1C 1H 2H P P P"), SOUTH);
        assert!(c.is_some());
        let c = determine_contract(&auc("1C P 1S P 2S P P P"), WEST).unwrap();
        assert_eq!((c.level, c.suit, c.declarer), (2, SPADES, EAST));
        assert!(determine_contract(&auc("P P P P"), NORTH).is_none());
    }

    #[test]
    fn doubles() {
        let c = determine_contract(&auc("1S X P P P"), NORTH).unwrap();
        assert_eq!(c.to_str(), "1SX");
        assert_eq!(c.declarer, NORTH);
        let c = determine_contract(&auc("1S X XX P P P"), NORTH).unwrap();
        assert!(c.redoubled);
        assert_eq!(c.to_str(), "1SXX");
        let c = determine_contract(&auc("1S X 2S P P P"), NORTH).unwrap();
        assert!(!c.doubled && !c.redoubled);
    }

    #[test]
    fn legal_calls_follow_the_rules() {
        let dealer = NORTH;
        let ok = |a: &str, b: Bid| call_is_legal(&auc(a), dealer, &b);
        assert!(ok("", pass()));
        assert!(!ok("", double()));
        assert!(!ok("", redouble()));
        assert!(ok("", level_bid(7, NOTRUMP)));
        assert!(!ok("1H", level_bid(1, HEARTS)));
        assert!(!ok("1H", level_bid(1, CLUBS)));
        assert!(ok("1H", level_bid(1, SPADES)));
        assert!(ok("1H", level_bid(2, CLUBS)));
        assert!(ok("1H", double()));
        assert!(!ok("1H P", double()));
        assert!(ok("1H P P", double()));
        assert!(!ok("1H X", double()));
        assert!(ok("1H X", redouble()));
        assert!(!ok("1H X P", redouble()));
        assert!(!ok("1H", redouble()));
    }

    #[test]
    fn trick_winner_with_trumps() {
        let c = |s: Suit, r: Rank| Card::new(s, r);
        let cards = [c(SPADES, 5), c(SPADES, 0), c(HEARTS, 0), c(SPADES, 12)];
        assert_eq!(trick_winner(&cards, NORTH, None), EAST);
        assert_eq!(trick_winner(&cards, NORTH, Some(HEARTS)), SOUTH);
        let cards = [c(SPADES, 5), c(HEARTS, 8), c(HEARTS, 3), c(SPADES, 0)];
        assert_eq!(trick_winner(&cards, WEST, Some(HEARTS)), EAST);
        let cards = [c(CLUBS, 9), c(DIAMONDS, 0), c(CLUBS, 4), c(SPADES, 0)];
        assert_eq!(trick_winner(&cards, SOUTH, Some(HEARTS)), NORTH);
    }

    #[test]
    fn follow_suit() {
        let h = [Card::new(SPADES, 3), Card::new(HEARTS, 0), Card::new(SPADES, 9)];
        assert_eq!(legal_cards(&h, Some(SPADES)).len(), 2);
        assert_eq!(legal_cards(&h, Some(CLUBS)).len(), 3);
        assert_eq!(legal_cards(&h, None).len(), 3);
    }

    fn full_deal() -> BoardState {
        let mut b = BoardState { board_number: 1, dealer: NORTH, vulnerability: Some(Vulnerability::None), ..Default::default() };
        for (seat, suit) in [(NORTH, SPADES), (EAST, HEARTS), (SOUTH, DIAMONDS), (WEST, CLUBS)] {
            b.hands[seat as usize] = Some(Hand { cards: (0..13).map(|r| Card::new(suit, r)).collect() });
        }
        b
    }

    #[test]
    fn a_board_by_hand_scores() {
        let mut g = Game::from_board(full_deal());
        for b in [level_bid(1, SPADES), pass(), pass(), pass()] {
            g.call(b).unwrap();
        }
        assert_eq!(g.phase, Phase::Play);
        assert_eq!(g.declarer(), Some(NORTH));
        assert_eq!(g.to_act, EAST);
        assert!(!g.dummy_exposed());
        let score = |c: &Contract, t: i32, v: bool| crate::scoring::calculate_contract_score(c, t, v) as i64;
        let mut n = 0;
        while g.phase == Phase::Play {
            let card = g.legal_plays()[0];
            g.play(card, &score).unwrap();
            n += 1;
            if n == 1 {
                assert!(g.dummy_exposed());
            }
        }
        assert_eq!(n, 52);
        let o = g.outcome.clone().unwrap();
        assert_eq!(o.ns_score, -o.ew_score);
        assert_eq!(g.ns_tricks + g.ew_tricks, 13);
        assert_eq!(o.declarer_tricks, g.board.declarer_tricks);
    }

    #[test]
    fn score_rules() {
        let s = |level: u8, suit: Suit, dbl: bool, tricks: i32, vul: bool| {
            let c = Contract { level, suit, doubled: dbl, redoubled: false, declarer: NORTH };
            crate::scoring::calculate_contract_score(&c, tricks, vul) as i64
        };
        assert_eq!(s(4, HEARTS, false, 10, false), 420);
        assert_eq!(s(3, NOTRUMP, false, 9, true), 600);
        assert_eq!(s(1, CLUBS, false, 7, false), 70);
        assert_eq!(s(4, SPADES, false, 9, false), -50);
        assert_eq!(s(4, SPADES, true, 9, false), -100);
        assert_eq!(s(4, SPADES, false, 9, true), -100);
        assert_eq!(s(6, NOTRUMP, false, 12, false), 990);
    }

    #[test]
    fn passed_out_scores_nothing() {
        let mut g = Game::from_board(full_deal());
        for _ in 0..4 {
            g.call(pass()).unwrap();
        }
        assert_eq!(g.phase, Phase::Done);
        let o = g.outcome.unwrap();
        assert!(o.contract.is_none());
        assert_eq!((o.ns_score, o.ew_score), (0, 0));
    }

    #[test]
    fn illegal_input_is_refused() {
        let mut g = Game::from_board(full_deal());
        assert!(g.call(double()).is_err());
        g.call(level_bid(2, HEARTS)).unwrap();
        assert!(g.call(level_bid(1, SPADES)).is_err());
        assert!(g.call(level_bid(2, HEARTS)).is_err());
        for b in [pass(), pass(), pass()] {
            g.call(b).unwrap();
        }
        let score = |c: &Contract, t: i32, v: bool| crate::scoring::calculate_contract_score(c, t, v) as i64;
        assert_eq!(g.declarer(), Some(NORTH));
        assert!(g.play(Card::new(SPADES, 0), &score).is_err());
        assert!(g.play(Card::new(HEARTS, 0), &score).is_ok());
    }

    #[test]
    fn who_plays_the_hands_any_seat() {
        let mut g = Game::from_board(full_deal());
        g.seat_person(WEST, true);
        for b in [pass(), pass(), pass(), level_bid(1, CLUBS), pass(), pass(), pass()] {
            g.call(b).unwrap();
        }
        assert_eq!(g.declarer(), Some(WEST));
        assert!(g.human_plays(WEST) && g.human_plays(EAST) && !g.human_plays(NORTH) && !g.human_plays(SOUTH));
        let mut g = Game::from_board(full_deal());
        g.seat_person(WEST, false);
        for b in [pass(), pass(), pass(), level_bid(1, CLUBS), pass(), pass(), pass()] {
            g.call(b).unwrap();
        }
        assert!(g.human_plays(WEST) && g.human_plays(EAST));
        let mut g = Game::from_board(full_deal());
        g.seat_person(WEST, false);
        for b in [pass(), level_bid(1, CLUBS), pass(), pass(), pass()] {
            g.call(b).unwrap();
        }
        assert_eq!(g.declarer(), Some(EAST));
        assert!(!g.human_plays(WEST) && !g.human_plays(EAST));
        let mut g = Game::from_board(full_deal());
        g.seat_person(WEST, false);
        for b in [level_bid(1, SPADES), pass(), pass(), pass()] {
            g.call(b).unwrap();
        }
        assert!(g.human_plays(WEST) && !g.human_plays(EAST) && !g.human_plays(NORTH));
    }

    #[test]
    fn who_plays_the_hands() {
        let mut g = Game::from_board(full_deal());
        for b in [level_bid(1, SPADES), pass(), pass(), pass()] {
            g.call(b).unwrap();
        }
        assert!(g.human_plays(SOUTH) && g.human_plays(NORTH));
        assert!(!g.human_plays(EAST) && !g.human_plays(WEST));
        let mut g = Game::from_board(full_deal());
        for b in [pass(), pass(), pass(), level_bid(1, CLUBS), pass(), pass(), pass()] {
            g.call(b).unwrap();
        }
        assert_eq!(g.declarer(), Some(WEST));
        assert!(g.human_plays(SOUTH) && !g.human_plays(NORTH));
        assert!(!g.human_plays(EAST) && !g.human_plays(WEST));
    }
}
