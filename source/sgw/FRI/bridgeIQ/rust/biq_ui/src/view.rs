// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::after::{Mark, ReviewView, ScoreView};
use crate::deck::Deck;
use crate::{BidBtn, CallV, CardV, InfoRow, MainWindow, RvRow, SlotV};
use biq_core::bid_descriptions::{describe_bid, sym};
use biq_core::bidding_systems::{get_system, BiddingSystem};
use biq_core::game::{sorted_cards, Actor, Env, Game, Phase, Settings};
use biq_core::models::*;
use slint::{Color, Image, ModelRc, SharedString, VecModel};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Debug, Default)]
pub struct Note {
    pub status: String,
    pub thinking: bool,
    pub error: Option<String>,
    pub hint: String,
}

pub const SEAT_NAMES: [&str; 4] = ["North", "East", "South", "West"];
pub const GRID_ROWS: usize = 5;

pub struct Ctx<'a> {
    pub game: Option<&'a Game>,
    pub note: &'a Note,
    pub deck: &'a Deck,
    pub env: Option<&'a Env>,
    pub settings: &'a Settings,
    pub sel: Option<u8>,
    pub pending: &'a str,
    pub can_undo: bool,
    pub can_claim: bool,
    pub can_hint: bool,
    pub can_next_card: bool,
    pub can_review: bool,
    pub autoplay: bool,
    pub review: Option<&'a ReviewView>,
    pub score: Option<&'a ScoreView>,
    pub score_open: bool,
    pub log_text: &'a str,
    pub can_evaluate: bool,
    pub human: Seat,
    pub table: Option<&'a TableInfo>,
}

#[derive(Clone, Debug, Default)]
pub struct TableInfo {
    pub who: [String; 4],
    pub hide_trick: bool,
}

static LEGACY_COLORS: AtomicBool = AtomicBool::new(false);

pub fn set_legacy_colors(on: bool) {
    LEGACY_COLORS.store(on, Ordering::Relaxed);
}

static CARD_STYLE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static SUIT_ORDER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static HIGHLIGHT: AtomicBool = AtomicBool::new(true);
static SHOW_PLAYED: AtomicBool = AtomicBool::new(true);

pub fn set_table_options(style: usize, order: usize, highlight: bool, show_played: bool) {
    CARD_STYLE.store(style, Ordering::Relaxed);
    SUIT_ORDER.store(order, Ordering::Relaxed);
    HIGHLIGHT.store(highlight, Ordering::Relaxed);
    SHOW_PLAYED.store(show_played, Ordering::Relaxed);
}

pub fn card_style() -> usize {
    CARD_STYLE.load(Ordering::Relaxed)
}

pub fn suit_order() -> usize {
    SUIT_ORDER.load(Ordering::Relaxed)
}

fn card_img(deck: &Deck, c: Card) -> Option<Image> {
    if card_style() == 0 { deck.image(c) } else { None }
}

fn card_suit(c: Card) -> String {
    if card_style() == 2 { suit_to_char(c.suit).to_string() } else { suit_symbol(c.suit).to_string() }
}

pub fn display_sorted(cards: &[Card]) -> Vec<Card> {
    let mut v = sorted_cards(cards);
    if suit_order() == 1 {
        v.sort_by_key(|c| ([0u8, 1, 3, 2][c.suit as usize], c.rank));
    }
    v
}

pub fn suit_seq() -> [Suit; 4] {
    if suit_order() == 1 { [SPADES, HEARTS, CLUBS, DIAMONDS] } else { [SPADES, HEARTS, DIAMONDS, CLUBS] }
}

static ALL_HANDS: AtomicBool = AtomicBool::new(false);

pub fn set_all_hands(on: bool) {
    ALL_HANDS.store(on, Ordering::Relaxed);
}

pub fn all_hands() -> bool {
    ALL_HANDS.load(Ordering::Relaxed)
}

static SECRET: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub fn set_secret(seats: [bool; 4]) {
    SECRET.store(seats.iter().enumerate().fold(0u8, |m, (i, on)| if *on { m | (1 << i) } else { m }), Ordering::Relaxed);
}

pub fn secret(seat: Seat) -> bool {
    SECRET.load(Ordering::Relaxed) & (1 << (seat % 4)) != 0
}

pub fn legacy_colors() -> bool {
    LEGACY_COLORS.load(Ordering::Relaxed)
}

pub fn suit_color(s: Suit) -> Color {
    let legacy = legacy_colors();
    match s {
        SPADES => Color::from_rgb_u8(0, 0, 0),
        HEARTS => Color::from_rgb_u8(0xd2, 0x3b, 0x3b),
        DIAMONDS if legacy => Color::from_rgb_u8(0xd2, 0x3b, 0x3b),
        DIAMONDS => Color::from_rgb_u8(0, 0, 0xcc),
        CLUBS if legacy => Color::from_rgb_u8(0, 0, 0),
        CLUBS => Color::from_rgb_u8(0, 0x64, 0),
        _ => Color::from_rgb_u8(0x20, 0x20, 0x20),
    }
}

fn suit_tint(s: Suit) -> Color {
    let legacy = legacy_colors();
    match s {
        CLUBS if legacy => Color::from_rgb_u8(0xe8, 0xe8, 0xe8),
        CLUBS => Color::from_rgb_u8(0xe0, 0xf2, 0xe0),
        DIAMONDS if legacy => Color::from_rgb_u8(0xff, 0xe8, 0xe8),
        DIAMONDS => Color::from_rgb_u8(0xe0, 0xe6, 0xfa),
        HEARTS => Color::from_rgb_u8(0xfa, 0xe2, 0xe2),
        SPADES => Color::from_rgb_u8(0xe6, 0xe6, 0xf4),
        _ => Color::from_rgb_u8(0xff, 0xff, 0xff),
    }
}

pub fn suit_symbol(s: Suit) -> &'static str {
    sym(s)
}

pub fn rank_text(r: Rank) -> String {
    match rank_to_char(r) {
        'T' => "10".to_string(),
        c => c.to_string(),
    }
}

const BLACK: Color = Color::from_rgb_u8(0, 0, 0);

fn card_v(deck: &Deck, c: Card, legal: bool, sel: bool, x: f32, y: f32, m: &Mark) -> CardV {
    let img = card_img(deck, c);
    CardV {
        code: c.code52() as i32,
        has_img: img.is_some(),
        img: img.unwrap_or_default(),
        rank: rank_text(c.rank).into(),
        suit: card_suit(c).into(),
        color: suit_color(c.suit),
        legal,
        hl: legal && HIGHLIGHT.load(Ordering::Relaxed),
        sel,
        x,
        y,
        lost: m.lost,
        badge: m.badge.clone().into(),
        bkind: m.kind,
    }
}

pub const CARD_W: f32 = 160.0;
pub const CARD_H: f32 = 224.0;
const FAN_STEP: f32 = 76.0;
const SUIT_GAP: f32 = 105.0;
const ROW_STEP: f32 = 60.0;

pub fn row_hand(deck: &Deck, cards: &[Card], legal: &dyn Fn(Card) -> bool, sel: Option<u8>, mark: &dyn Fn(Card) -> Mark) -> (Vec<CardV>, f32) {
    let sorted = display_sorted(cards);
    let mut x = 0.0;
    let mut out = vec![];
    let mut last: Option<Suit> = None;
    for c in &sorted {
        if last.is_some() && last != Some(c.suit) {
            x += SUIT_GAP;
        }
        last = Some(c.suit);
        out.push(card_v(deck, *c, legal(*c), sel == Some(c.code52()), x, 0.0, &mark(*c)));
        x += FAN_STEP;
    }
    let w = if out.is_empty() { 0.0 } else { x - FAN_STEP + CARD_W };
    (out, w)
}

pub fn rows_hand(deck: &Deck, cards: &[Card], mark: &dyn Fn(Card) -> Mark) -> (Vec<CardV>, f32, f32) {
    let sorted = display_sorted(cards);
    let mut out = vec![];
    let mut widest = 0.0f32;
    for (row, suit) in suit_seq().into_iter().enumerate() {
        let mut x = 0.0;
        for c in sorted.iter().filter(|c| c.suit == suit) {
            out.push(card_v(deck, *c, false, false, x, row as f32 * ROW_STEP, &mark(*c)));
            widest = widest.max(x + CARD_W);
            x += FAN_STEP;
        }
    }
    let h = if out.is_empty() { 0.0 } else { 3.0 * ROW_STEP + CARD_H };
    (out, widest, h)
}

pub fn call_text(b: &Bid) -> (String, Color) {
    if b.is_pass {
        ("Pass".into(), Color::from_rgb_u8(0, 0x64, 0))
    } else if b.is_double {
        ("X".into(), Color::from_rgb_u8(0xc0, 0, 0))
    } else if b.is_redouble {
        ("XX".into(), Color::from_rgb_u8(0, 0, 0xc0))
    } else {
        let s = b.suit.unwrap_or(NOTRUMP);
        (format!("{}{}", b.level, suit_symbol(s)), suit_color(s))
    }
}

fn call_v(b: &Bid, mine: bool, marks: bool) -> CallV {
    let (text, color) = call_text(b);
    CallV { text: text.into(), color, alert: marks && b.alert, mine, blank: false }
}

pub fn contract_box(g: &Game) -> String {
    match g.contract {
        Some(c) => format!("{} {}", seat_to_char(c.declarer), c.to_str()),
        None => {
            if g.phase == Phase::Done { "Passed out".to_string() } else { String::new() }
        }
    }
}

pub fn result_lines(g: &Game) -> (String, String) {
    let Some(o) = &g.outcome else { return (String::new(), String::new()) };
    match &o.contract {
        None => ("Passed out".into(), "Nobody bid: no score on this board.".into()),
        Some(c) => {
            let need = c.target_tricks() as i64;
            let made = o.declarer_tricks;
            let diff = made - need;
            let res = if diff >= 0 { if diff == 0 { "made".to_string() } else { format!("made +{diff}") } } else { format!("down {}", -diff) };
            let (scoring_side, pts) = if o.ns_score >= 0 { ("North-South", o.ns_score) } else { ("East-West", o.ew_score) };
            let title = format!("{} by {}: {}", c.to_str(), SEAT_NAMES[c.declarer as usize], res);
            let detail = format!(
                "Declarer took {} tricks, needed {}.\n{} score {} points.\nTricks: North-South {}, East-West {}.",
                made, need, scoring_side, pts, g.ns_tricks, g.ew_tricks
            );
            (title, detail)
        }
    }
}

pub fn system_of(env: &Env, settings: &Settings, seat: Seat) -> BiddingSystem {
    let (ns, ew) = settings.side_names();
    get_system(&env.sys_dir, if seat_is_ns(seat) { &ns } else { &ew })
}

pub fn systems_line(settings: &Settings) -> String {
    let (ns, ew) = settings.side_names();
    format!("NS: {}   EW: {}", biq_core::bidding_systems::display_name(&ns), biq_core::bidding_systems::display_name(&ew))
}

fn system_title(settings: &Settings) -> String {
    let (ns, ew) = settings.side_names();
    let (ns, ew) = (biq_core::bidding_systems::display_name(&ns), biq_core::bidding_systems::display_name(&ew));
    if ns == ew { ns } else { format!("NS: {ns} / EW: {ew}") }
}

fn points_text(d: &biq_core::bid_descriptions::Desc) -> String {
    crate::hover::points_text(d)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    pub viewer: Seat,
    pub people: [bool; 4],
}

impl Seen {
    pub fn of(g: &Game, t: Option<&TableInfo>) -> Option<Seen> {
        let t = t?;
        let mut people = [false; 4];
        for (i, p) in people.iter_mut().enumerate() {
            *p = i == g.human as usize || !t.who[i].is_empty();
        }
        Some(Seen { viewer: g.human, people })
    }

    pub fn told(&self, bidder: Seat, b: &Bid) -> bool {
        b.alert && !b.explanation.trim().is_empty() && self.people[bidder as usize % 4] && (bidder == self.viewer || seat_is_ns(bidder) != seat_is_ns(self.viewer))
    }
}

pub fn history_rows(g: &Game, env: &Env, settings: &Settings) -> Vec<InfoRow> {
    history_rows_seen(g, env, settings, None)
}

pub fn history_rows_seen(g: &Game, env: &Env, settings: &Settings, seen: Option<&Seen>) -> Vec<InfoRow> {
    let dealer = g.board.dealer;
    let mut rows = vec![];
    for (i, b) in g.board.auction.iter().enumerate() {
        let seat = ((dealer as usize + i) % 4) as Seat;
        let sys = system_of(env, settings, seat);
        let d = describe_bid(b, &g.board.auction[..i], seat, dealer, &sys);
        let (text, color) = call_text(b);
        let colored = !b.is_pass && !b.is_double && !b.is_redouble;
        rows.push(InfoRow {
            who: seat_to_char(seat).to_string().into(),
            bid: text.into(),
            color: if colored { color } else { BLACK },
            points: points_text(&d).into(),
            help: if seen.is_some_and(|v| v.told(seat, b)) { format!("\u{201c}{}\u{201d}", b.explanation.trim()) } else { d.help.clone() }.into(),
            alert: settings.show_alert_marks && (b.alert || d.artificial),
        });
    }
    rows
}

pub fn available_rows(g: &Game, env: &Env, settings: &Settings) -> Vec<InfoRow> {
    let seat = g.to_act;
    let sys = system_of(env, settings, seat);
    let dealer = g.board.dealer;
    let mut rows = vec![];
    let mut count = 0;
    for b in g.legal_calls() {
        let contract = !b.is_pass && !b.is_double && !b.is_redouble;
        if contract {
            if count >= 12 {
                continue;
            }
            count += 1;
        }
        let d = describe_bid(&b, &g.board.auction, seat, dealer, &sys);
        let (text, color) = call_text(&b);
        let short = biq_core::bid_descriptions::Desc { length: if d.length == "Balanced" { "bal.".to_string() } else { d.length.clone() }, ..d.clone() };
        let pts = crate::hover::points_text(&short);
        let help = if d.artificial { format!("[Art] {}", d.help) } else { d.help.clone() };
        rows.push(InfoRow { who: "".into(), bid: text.into(), color: if contract { color } else { BLACK }, points: pts.into(), help: help.into(), alert: false });
    }
    rows
}

pub fn last_alert_text(g: &Game, env: &Env, settings: &Settings) -> String {
    last_alert_text_seen(g, env, settings, None)
}

pub fn last_alert_text_seen(g: &Game, env: &Env, settings: &Settings, seen: Option<&Seen>) -> String {
    let dealer = g.board.dealer;
    for (i, b) in g.board.auction.iter().enumerate().rev() {
        let seat = ((dealer as usize + i) % 4) as Seat;
        let sys = system_of(env, settings, seat);
        let d = describe_bid(b, &g.board.auction[..i], seat, dealer, &sys);
        if b.alert || d.artificial {
            let (t, _) = call_text(b);
            let why = match seen {
                Some(v) if v.told(seat, b) => b.explanation.trim().to_string(),
                Some(_) => d.help,
                None if b.explanation.is_empty() => d.help,
                None => b.explanation.clone(),
            };
            return format!("Alert: {} {} \u{2014} {}", seat_to_char(seat), t, why);
        }
    }
    String::new()
}

fn blank_slot() -> SlotV {
    SlotV { img: Image::default(), has_img: false, rank: "".into(), suit: "".into(), color: BLACK, filled: false, lead: false, lost: false, badge: "".into(), bkind: 0 }
}

const GOLD: Color = Color::from_rgb_u8(0xd9, 0xb2, 0x5b);
const GREEN: Color = Color::from_rgb_u8(0x3f, 0xb9, 0x50);
const BLUE: Color = Color::from_rgb_u8(0x58, 0xa6, 0xff);
const INK: Color = Color::from_rgb_u8(0xee, 0xf3, 0xf7);

fn seat_label(g: &Game, seat: Seat, table: Option<&TableInfo>) -> (String, Color) {
    if let Some(t) = table {
        return net_seat_label(g, seat, t);
    }
    let ch = seat_to_char(seat);
    let human = |s: Seat| s == g.human;
    if g.phase == Phase::Bidding || g.contract.is_none() {
        return if human(seat) { (format!("{ch}: You"), BLUE) } else { (format!("{ch}: Computer"), INK) };
    }
    let (decl, dummy) = (g.declarer(), g.dummy());
    if Some(seat) == decl {
        (format!("{ch}: Declarer{}", if human(seat) { " (you)" } else { "" }), GOLD)
    } else if Some(seat) == dummy {
        (format!("{ch}: Dummy{}", if human(seat) { " (you)" } else { "" }), GREEN)
    } else if human(seat) {
        (format!("{ch}: HUMAN"), BLUE)
    } else {
        (format!("{ch}: Computer"), INK)
    }
}

const YELLOW: Color = Color::from_rgb_u8(0xff, 0xe6, 0x4d);

fn net_seat_label(g: &Game, seat: Seat, t: &TableInfo) -> (String, Color) {
    let ch = seat_to_char(seat);
    let who = if seat == g.human {
        "You".to_string()
    } else if t.who[seat as usize].is_empty() {
        "Computer".to_string()
    } else {
        t.who[seat as usize].clone()
    };
    let in_play = g.phase != Phase::Bidding && g.contract.is_some();
    let role = if !in_play {
        None
    } else if Some(seat) == g.declarer() {
        Some(("Declarer", GOLD))
    } else if Some(seat) == g.dummy() {
        Some(("Dummy", GREEN))
    } else {
        None
    };
    let mut text = match role {
        Some((r, _)) => format!("{ch}: {r} ({})", if seat == g.human { "you".to_string() } else if who == "Computer" { "computer".to_string() } else { who.clone() }),
        None => format!("{ch}: {who}"),
    };
    let mut color = match role {
        Some((_, c)) => c,
        None if seat == g.human => BLUE,
        None => INK,
    };
    if g.phase != Phase::Done && seat == g.to_act {
        let mine = if g.phase == Phase::Bidding { seat == g.human } else { g.human_plays(seat) };
        text.push_str(match (g.phase == Phase::Bidding, mine) {
            (true, true) => "  -  YOUR CALL",
            (true, false) => "  -  to call",
            (false, true) => "  -  YOUR PLAY",
            (false, false) => "  -  to play",
        });
        color = YELLOW;
    }
    (text, color)
}

pub fn screen_pos(human: Seat, seat: Seat) -> usize {
    (seat as usize + 6 - human as usize) % 4
}

pub fn seat_at(human: Seat, pos: usize) -> Seat {
    ((pos + human as usize + 2) % 4) as Seat
}

pub fn render(w: &MainWindow, cx: &Ctx) {
    let note = cx.note;
    w.set_thinking(note.thinking);
    w.set_status_text(note.status.clone().into());
    w.set_systems_text(systems_line(cx.settings).into());
    w.set_system_name(system_title(cx.settings).into());
    w.set_can_hint(cx.can_hint);
    w.set_can_undo(cx.can_undo);
    w.set_can_claim(cx.can_claim);
    w.set_can_next_card(cx.can_next_card);
    w.set_can_review(cx.can_review);
    w.set_autoplay_on(cx.autoplay);
    w.set_pending_text(cx.pending.into());
    w.set_color_clubs(suit_color(CLUBS));
    w.set_color_diamonds(suit_color(DIAMONDS));
    w.set_color_hearts(suit_color(HEARTS));
    if let Some(e) = &note.error {
        w.set_phase("error".into());
        w.set_error_text(e.clone().into());
    }
    let empty = || ModelRc::new(VecModel::<CardV>::default());
    let Some(g) = cx.game else {
        if note.error.is_none() {
            w.set_phase("starting".into());
        }
        w.set_flow_step(0);
        w.set_board_text("No board".into());
        w.set_deal_text("".into());
        w.set_dealer_text("Dealer: -".into());
        w.set_vul_text("Vul.: -".into());
        w.set_contract_text("".into());
        w.set_tricks_text("".into());
        w.set_north(empty());
        w.set_east(empty());
        w.set_south(empty());
        w.set_west(empty());
        w.set_north_w(0.0);
        w.set_south_w(0.0);
        w.set_east_w(0.0);
        w.set_west_w(0.0);
        w.set_east_h(0.0);
        w.set_west_h(0.0);
        for seat in 0..4usize {
            let ch = seat_to_char(seat as Seat);
            let me = seat as Seat == cx.human;
            let named = cx.table.map(|t| t.who[seat].trim().to_string()).filter(|n| !n.is_empty() && !me);
            let label = if me { "You".to_string() } else { named.unwrap_or_else(|| "Computer".to_string()) };
            set_label(w, screen_pos(cx.human, seat as Seat) as i32, &format!("{ch}: {label}"), if me { BLUE } else { INK });
        }
        for (pos, set) in [(0usize, MainWindow::set_letter_top as fn(&MainWindow, SharedString)), (1, MainWindow::set_letter_right), (2, MainWindow::set_letter_bottom), (3, MainWindow::set_letter_left)] {
            set(w, seat_to_char(seat_at(cx.human, pos)).to_string().into());
        }
        w.set_vul_ns(false);
        w.set_vul_ew(false);
        w.set_trick(ModelRc::new(VecModel::from(vec![blank_slot(); 4])));
        w.set_trick_text("".into());
        w.set_note_text("".into());
        w.set_auction(ModelRc::new(VecModel::<CallV>::default()));
        w.set_auction_rows(0);
        w.set_history(ModelRc::new(VecModel::<InfoRow>::default()));
        w.set_avail(ModelRc::new(VecModel::<InfoRow>::default()));
        w.set_avail_title("Available bids:".into());
        w.set_bid_buttons(ModelRc::new(VecModel::from(bid_buttons(&[], false))));
        w.set_bidding_open(false);
        w.set_bidder_text(format!("Bidder: {}", seat_to_char(cx.human)).into());
        w.set_can_pass(false);
        w.set_can_double(false);
        w.set_can_redouble(false);
        w.set_play_south(false);
        w.set_play_north(false);
        return;
    };
    if note.error.is_none() {
        w.set_phase(
            match g.phase {
                Phase::Bidding => "bidding",
                Phase::Play => "play",
                Phase::Done => "done",
            }
            .into(),
        );
    }
    w.set_flow_step(match g.phase {
        Phase::Bidding => 0,
        Phase::Play => 1,
        Phase::Done => 2,
    });
    w.set_board_text(format!("Board {}", g.board.board_number).into());
    w.set_deal_text(format!("Deal #{}", g.board.board_number).into());
    w.set_dealer_text(format!("Dealer: {}", seat_to_char(g.board.dealer)).into());
    w.set_vul_text(format!("Vul.: {}", g.board.vul().value()).into());
    w.set_contract_text(contract_box(g).into());
    w.set_tricks_text(if g.phase == Phase::Bidding || g.contract.is_none() { String::new() } else { format!("NS {} \u{2013} EW {}", g.ns_tricks, g.ew_tricks) }.into());
    let vul = g.board.vul();
    w.set_vul_ns(vul.is_vulnerable(NORTH));
    w.set_vul_ew(vul.is_vulnerable(EAST));
    let at = |pos: usize| seat_at(g.human, pos);
    w.set_letter_top(seat_to_char(at(0)).to_string().into());
    w.set_letter_right(seat_to_char(at(1)).to_string().into());
    w.set_letter_bottom(seat_to_char(at(2)).to_string().into());
    w.set_letter_left(seat_to_char(at(3)).to_string().into());
    w.set_vul_top(vul.is_vulnerable(at(0)));
    w.set_vul_right(vul.is_vulnerable(at(1)));
    w.set_vul_bottom(vul.is_vulnerable(at(2)));
    w.set_vul_left(vul.is_vulnerable(at(3)));

    let actor = g.actor();
    let passed_out = g.phase == Phase::Done;
    let exposed = g.dummy_exposed();
    let playing = g.phase == Phase::Play || g.phase == Phase::Done;
    let face_up = |seat: Seat| -> bool {
        if passed_out || seat == g.human || (all_hands() && !secret(seat)) {
            return true;
        }
        if !playing {
            return false;
        }
        if Some(seat) == g.dummy() {
            return exposed;
        }
        g.human_plays(seat)
    };
    let human_turn_seat = match actor {
        Actor::Human(s) if g.phase == Phase::Play => Some(s),
        _ => None,
    };
    let legal_now = g.legal_plays();
    let cards_of = |seat: Seat| -> Vec<Card> {
        if passed_out { g.original[seat as usize].clone() } else { g.hand(seat).to_vec() }
    };
    let legal_f = |seat: Seat| {
        let on = human_turn_seat == Some(seat);
        let l = legal_now.clone();
        move |c: Card| on && l.contains(&c)
    };
    let no_mark = |_: Card| Mark::default();
    let rv_cards = |seat: Seat| -> Vec<Card> { cx.review.map(|r| r.hands[seat as usize].iter().map(|(c, _)| *c).collect()).unwrap_or_default() };
    let rv_mark = |seat: Seat| {
        let v: Vec<(Card, Mark)> = cx.review.map(|r| r.hands[seat as usize].clone()).unwrap_or_default();
        move |c: Card| v.iter().find(|(x, _)| *x == c).map(|(_, m)| m.clone()).unwrap_or_default()
    };
    let horizontal = |seat: Seat| {
        if cx.review.is_some() {
            row_hand(cx.deck, &rv_cards(seat), &|_| false, None, &rv_mark(seat))
        } else if face_up(seat) {
            row_hand(cx.deck, &cards_of(seat), &legal_f(seat), cx.sel, &no_mark)
        } else {
            (vec![], 0.0)
        }
    };
    let (n, nw) = horizontal(at(0));
    let (s, sw) = horizontal(at(2));
    let side = |seat: Seat| {
        if cx.review.is_some() {
            rows_hand(cx.deck, &rv_cards(seat), &rv_mark(seat))
        } else if face_up(seat) {
            rows_hand(cx.deck, &cards_of(seat), &no_mark)
        } else {
            (vec![], 0.0, 0.0)
        }
    };
    let (e, ew_, eh) = side(at(1));
    let (wv, ww, wh) = side(at(3));
    w.set_north(ModelRc::new(VecModel::from(n)));
    w.set_south(ModelRc::new(VecModel::from(s)));
    w.set_east(ModelRc::new(VecModel::from(e)));
    w.set_west(ModelRc::new(VecModel::from(wv)));
    w.set_all_open(all_hands());
    w.set_north_w(nw);
    w.set_south_w(sw);
    w.set_east_w(ew_);
    w.set_west_w(ww);
    w.set_east_h(eh);
    w.set_west_h(wh);
    w.set_play_south(human_turn_seat == Some(at(2)));
    w.set_play_north(human_turn_seat == Some(at(0)));
    for seat in [NORTH, EAST, SOUTH, WEST] {
        let (t, c) = seat_label(g, seat, cx.table);
        set_label(w, screen_pos(g.human, seat) as i32, &t, c);
    }

    let mut slots = vec![blank_slot(); 4];
    let mut ttext = String::new();
    let cur = g.board.current_trick.as_ref().filter(|t| !t.cards.is_empty());
    let hide = cx.table.is_some_and(|t| t.hide_trick);
    let shown = if g.phase == Phase::Done { None } else if hide { cur } else { cur.or(g.last_trick.as_ref()) };
    if let Some(t) = shown {
        for (i, c) in t.cards.iter().enumerate().filter(|_| SHOW_PLAYED.load(Ordering::Relaxed)) {
            let seat = (t.leader as usize + i) % 4;
            let img = card_img(cx.deck, *c);
            slots[screen_pos(g.human, seat as Seat)] = SlotV { has_img: img.is_some(), img: img.unwrap_or_default(), rank: rank_text(c.rank).into(), suit: card_suit(*c).into(), color: suit_color(c.suit), filled: true, lead: i == 0, lost: false, badge: "".into(), bkind: 0 };
        }
        ttext = if cur.is_some() {
            format!("Led by {}", SEAT_NAMES[t.leader as usize])
        } else {
            format!("Last trick: led by {}, won by {}", SEAT_NAMES[t.leader as usize], t.winner.map(|x| SEAT_NAMES[x as usize]).unwrap_or("?"))
        };
    } else if g.phase == Phase::Play {
        ttext = format!("{} to lead", SEAT_NAMES[g.to_act as usize]);
    }
    if let Some(r) = cx.review {
        slots = vec![blank_slot(); 4];
        for (seat, c, m) in &r.trick {
            let img = card_img(cx.deck, *c);
            slots[screen_pos(g.human, *seat)] = SlotV {
                has_img: img.is_some(),
                img: img.unwrap_or_default(),
                rank: rank_text(c.rank).into(),
                suit: card_suit(*c).into(),
                color: suit_color(c.suit),
                filled: true,
                lead: false,
                lost: m.lost,
                badge: m.badge.clone().into(),
                bkind: m.kind,
            };
        }
        ttext = r.trick_text.clone();
    }
    w.set_trick(ModelRc::new(VecModel::from(slots)));
    w.set_trick_text(ttext.into());

    let my_call = g.phase == Phase::Bidding && actor == Actor::Human(g.human);
    let dealer = g.board.dealer;
    let heads: Vec<SharedString> = (0..4).map(|i| seat_to_char(((dealer as usize + i) % 4) as Seat).to_string().into()).collect();
    w.set_grid_heads(ModelRc::new(VecModel::from(heads)));
    let marks = cx.settings.show_alert_marks;
    let mut cells: Vec<CallV> = vec![];
    for (i, b) in g.board.auction.iter().enumerate() {
        let seat = ((dealer as usize + i) % 4) as Seat;
        cells.push(call_v(b, seat == g.human, marks));
    }
    let mut tips: Vec<SharedString> = match cx.env {
        Some(env) => crate::hover::auction_tips(g, env, cx.settings).into_iter().map(SharedString::from).collect(),
        None => vec![],
    };
    tips.resize(cells.len(), SharedString::default());
    if my_call {
        cells.push(CallV { text: "?".into(), color: Color::from_rgb_u8(0x70, 0x70, 0x70), alert: false, mine: true, blank: false });
        tips.push(SharedString::default());
    }
    let rows = cells.len().div_ceil(4);
    if rows > GRID_ROWS {
        cells.drain(0..(rows - GRID_ROWS) * 4);
        tips.drain(0..(rows - GRID_ROWS) * 4);
    }
    w.set_call_tips(ModelRc::new(VecModel::from(tips)));
    w.set_auction_rows(cells.len().div_ceil(4) as i32);
    w.set_auction(ModelRc::new(VecModel::from(cells)));

    let legal = if my_call { g.legal_calls() } else { vec![] };
    w.set_bidding_open(g.phase == Phase::Bidding);
    w.set_bidder_text(format!("Bidder: {}", seat_to_char(if g.phase == Phase::Bidding { g.to_act } else { g.human })).into());
    w.set_bid_buttons(ModelRc::new(VecModel::from(bid_buttons(&legal, my_call))));
    w.set_can_pass(legal.iter().any(|b| b.is_pass));
    w.set_can_double(legal.iter().any(|b| b.is_double));
    w.set_can_redouble(legal.iter().any(|b| b.is_redouble));

    if let Some(env) = cx.env {
        let seen = Seen::of(g, cx.table);
        w.set_history(ModelRc::new(VecModel::from(history_rows_seen(g, env, cx.settings, seen.as_ref()))));
        if g.phase == Phase::Bidding {
            w.set_avail_title(format!("Available bids for {}:", SEAT_NAMES[g.to_act as usize]).into());
            w.set_avail(ModelRc::new(VecModel::from(available_rows(g, env, cx.settings))));
        } else {
            w.set_avail_title("Bidding complete".into());
            w.set_avail(ModelRc::new(VecModel::<InfoRow>::default()));
        }
        let alert = if g.phase == Phase::Bidding && cx.settings.show_alert_marks { last_alert_text_seen(g, env, cx.settings, seen.as_ref()) } else { String::new() };
        w.set_note_text(if note.hint.is_empty() { alert } else { note.hint.clone() }.into());
    } else {
        w.set_note_text(note.hint.clone().into());
    }

    let (rt, rd) = result_lines(g);
    w.set_result_title(rt.into());
    w.set_result_detail(rd.into());
    set_after(w, cx);
}

fn set_after(w: &MainWindow, cx: &Ctx) {
    w.set_can_evaluate(cx.can_evaluate);
    w.set_log_text(cx.log_text.into());
    w.set_score_open(cx.score_open && cx.score.is_some());
    if let Some(sv) = cx.score {
        w.set_score_banner(sv.banner.clone().into());
        w.set_score_contract(sv.contract.clone().into());
        w.set_score_result(sv.result.clone().into());
        w.set_score_result_color(sv.result_color.unwrap_or(Color::from_rgb_u8(0x20, 0x20, 0x20)));
        w.set_score_score(sv.score.clone().into());
        w.set_score_score_color(sv.score_color.unwrap_or(Color::from_rgb_u8(0x20, 0x20, 0x20)));
        w.set_dd_cells(ModelRc::new(VecModel::from(sv.cells.iter().map(|c| SharedString::from(c.as_str())).collect::<Vec<_>>())));
        w.set_dd_hi(sv.hi);
        w.set_dd_state(sv.state.clone().into());
        w.set_par_text(sv.par_text.clone().into());
    }
    w.set_review_open(cx.review.is_some());
    if let Some(r) = cx.review {
        w.set_rv_rows(ModelRc::new(VecModel::from(
            r.rows.iter().map(|x| RvRow { text: x.text.clone().into(), color: x.color, bold: x.bold, step: x.step, cur: x.cur }).collect::<Vec<_>>(),
        )));
        w.set_rv_pos(r.pos_text.clone().into());
        w.set_rv_action(r.action.clone().into());
        w.set_rv_dd(r.dd);
        w.set_rv_can_prev(r.can_prev);
        w.set_rv_can_next(r.can_next);
        w.set_rv_can_prev_trick(r.can_prev_trick);
        w.set_rv_can_next_trick(r.can_next_trick);
        w.set_rv_can_next_dd(r.can_next_dd);
    }
}

fn set_label(w: &MainWindow, seat: i32, t: &str, fg: Color) {
    let s: SharedString = t.into();
    match seat {
        0 => {
            w.set_north_label(s);
            w.set_north_fg(fg);
        }
        1 => {
            w.set_east_label(s);
            w.set_east_fg(fg);
        }
        2 => {
            w.set_south_label(s);
            w.set_south_fg(fg);
        }
        _ => {
            w.set_west_label(s);
            w.set_west_fg(fg);
        }
    }
}

pub fn bid_buttons(legal: &[Bid], on: bool) -> Vec<BidBtn> {
    let mut v = vec![];
    for level in 1..=7i64 {
        for suit in [CLUBS, DIAMONDS, HEARTS, SPADES, NOTRUMP] {
            let ok = on && legal.iter().any(|b| !b.is_pass && !b.is_double && !b.is_redouble && b.level == level && b.suit == Some(suit));
            v.push(BidBtn { level: level as i32, strain: suit as i32, level_text: level.to_string().into(), suit: suit_symbol(suit).into(), color: suit_color(suit), tint: suit_tint(suit), enabled: ok });
        }
    }
    v
}

pub fn auction_text(g: &Game, env: &Env, settings: &Settings) -> String {
    let mut out = format!("Board {}, dealer {}, vulnerability {}.\n\n", g.board.board_number, seat_to_char(g.board.dealer), g.board.vul().value());
    for r in history_rows(g, env, settings) {
        let meaning = if r.points.is_empty() { r.help.to_string() } else { format!("{}  {}", r.points, r.help) };
        out.push_str(&format!("{}: {}{}   {}\n", r.who, r.bid, if r.alert { " (alert)" } else { "" }, meaning));
    }
    out
}

pub fn review_text(g: &Game, env: &Env, settings: &Settings) -> String {
    let mut out = auction_text(g, env, settings);
    out.push('\n');
    let (title, detail) = result_lines(g);
    out.push_str(&format!("{title}\n{detail}\n\n"));
    for (i, t) in g.board.tricks.iter().enumerate() {
        let cards: Vec<String> = t
            .cards
            .iter()
            .enumerate()
            .map(|(k, c)| format!("{} {}{}", seat_to_char(((t.leader as usize + k) % 4) as Seat), suit_symbol(c.suit), rank_text(c.rank)))
            .collect();
        out.push_str(&format!("Trick {:2}: {}  -> {}\n", i + 1, cards.join("  "), t.winner.map(seat_to_char).map(|c| c.to_string()).unwrap_or_default()));
    }
    out
}
