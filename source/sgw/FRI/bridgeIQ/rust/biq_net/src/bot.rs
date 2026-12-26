// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::client::{Guest, GuestConfig, GuestEvent};
use crate::guest::{GuestTable, Turn, Update};
use crate::protocol::*;
use biq_core::game::{self, Outcome, Phase};
use biq_core::models::*;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct BotConfig {
    pub guest: GuestConfig,
    pub first_bid: bool,
    pub limit: Duration,
}

#[derive(Clone, Debug, Default)]
pub struct BotReport {
    pub seat: Option<Seat>,
    pub received: Vec<Message>,
    pub auction: Vec<String>,
    pub outcome: Option<Outcome>,
    pub host_result: Option<(i64, i64, i64)>,
    pub cards_played: Vec<(Seat, Card)>,
    pub tricks: Vec<Trick>,
    pub errors: Vec<String>,
    pub sent_calls: usize,
    pub sent_cards: usize,
}

impl BotReport {
    pub fn seats_seen_face_up(&self) -> Vec<(Seat, usize, bool)> {
        let mut out = vec![];
        for (i, m) in self.received.iter().enumerate() {
            let (hands, reveal) = match m.ty {
                MessageType::DealStart if m.payload.get("reveal_dummy").is_some() => {
                    let s = m.str_of("dummy_seat").chars().next().and_then(seat_from_char);
                    if let Some(s) = s {
                        out.push((s, i, true));
                    }
                    continue;
                }
                MessageType::DealStart => (m.payload.get("hands"), false),
                MessageType::StateResponse => (m.payload.get("board_state").and_then(|b| b.get("hands")), false),
                _ => continue,
            };
            if let Some(h) = hands.and_then(|h| h.as_object()) {
                for (k, v) in h {
                    if v.get("cards").is_some() {
                        if let Some(s) = k.chars().next().and_then(seat_from_char) {
                            out.push((s, i, reveal));
                        }
                    }
                }
            }
        }
        out
    }
}

fn cheapest_bid(t: &GuestTable) -> Option<Bid> {
    t.legal_calls().into_iter().find(|b| !b.is_pass && !b.is_double && !b.is_redouble)
}

pub fn act(t: &mut GuestTable, guest: &Guest, first_bid: &mut bool, rep: &mut BotReport) {
    while let Some(turn) = t.turn() {
        let msg = match turn {
            Turn::Call => {
                let bid = if *first_bid { cheapest_bid(t) } else { None }.unwrap_or_else(game::pass);
                *first_bid = false;
                t.make_call(bid).map(|m| {
                    rep.sent_calls += 1;
                    m
                })
            }
            Turn::Card(seat) => match t.legal_plays().first().copied() {
                Some(c) => t.make_card(c).map(|m| {
                    rep.sent_cards += 1;
                    rep.cards_played.push((seat, c));
                    m
                }),
                None => Err("no legal card".into()),
            },
        };
        match msg {
            Ok(m) => {
                guest.send(&m);
            }
            Err(e) => {
                rep.errors.push(e);
                return;
            }
        }
    }
}

pub fn feed(t: &mut GuestTable, guest: &Guest, ev: GuestEvent, rep: &mut BotReport) -> bool {
    match ev {
        GuestEvent::Message(m) => {
            rep.received.push(m.clone());
            match t.on_message(&m) {
                Ok(ups) => ups.iter().any(|u| *u == Update::BoardDone),
                Err(e) => {
                    rep.errors.push(e);
                    guest.send(&make_state_request());
                    false
                }
            }
        }
        GuestEvent::Failed { reason, .. } => {
            rep.errors.push(reason);
            true
        }
        GuestEvent::Disconnected | GuestEvent::HostLeft => {
            rep.errors.push("disconnected".into());
            true
        }
        _ => false,
    }
}

pub fn finish(t: &GuestTable, rep: &mut BotReport) {
    if let Some(g) = &t.game {
        rep.auction = g.board.auction.iter().map(game::bid_to_str).collect();
        rep.outcome = g.outcome.clone();
        rep.host_result = t.host_result;
        rep.tricks = g.board.tricks.clone();
        if g.phase != Phase::Done {
            rep.outcome = None;
        }
    }
}

pub fn run_bot(cfg: BotConfig) -> BotReport {
    let mut rep = BotReport::default();
    let (guest, rx): (Guest, Receiver<GuestEvent>) = Guest::start(cfg.guest.clone());
    let t0 = Instant::now();
    let mut table: Option<GuestTable> = None;
    let mut first_bid = cfg.first_bid;
    let mut done_at: Option<Instant> = None;
    while t0.elapsed() < cfg.limit {
        let Ok(ev) = rx.recv_timeout(Duration::from_millis(100)) else {
            if done_at.is_some_and(|d| d.elapsed() > Duration::from_millis(400)) {
                break;
            }
            continue;
        };
        match &ev {
            GuestEvent::Connected { seat, .. } => {
                rep.seat = Some(*seat);
                table = Some(GuestTable::new(*seat));
                continue;
            }
            GuestEvent::SeatTaken { reason, .. } => {
                rep.errors.push(reason.clone());
                break;
            }
            _ => {}
        }
        let Some(t) = table.as_mut() else {
            if let GuestEvent::Failed { reason, .. } = ev {
                rep.errors.push(reason);
                break;
            }
            continue;
        };
        let over = feed(t, &guest, ev, &mut rep);
        if over && done_at.is_none() {
            done_at = Some(Instant::now());
        }
        act(t, &guest, &mut first_bid, &mut rep);
        if rep.errors.last().is_some_and(|e| e == "disconnected") {
            break;
        }
    }
    if let Some(t) = &table {
        finish(t, &mut rep);
    }
    guest.leave();
    rep
}
