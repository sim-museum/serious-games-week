// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(dead_code)]
use biq_core::game::{self, Env, Game, Phase, Settings};
use biq_core::models::*;
use biq_net::host::{Applied, HostTable, Who};
use biq_net::server::{Server, ServerConfig, ServerEvent};
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

pub fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

pub struct Host {
    pub table: HostTable,
    pub rx: Receiver<ServerEvent>,
    pub port: u16,
    pub first_bid: bool,
    pub log: Vec<Applied>,
}

pub fn env() -> Env {
    biq_ui::paths::find_env().expect("the data folder")
}

pub fn start_host(seat: Seat, closed: Vec<Seat>, password: &str) -> Host {
    let mut cfg = ServerConfig::new("Host", seat);
    cfg.closed = closed;
    cfg.password = password.into();
    let (server, rx) = Server::start(cfg).expect("listen on a free port");
    let port = server.port();
    let table = HostTable::new(Arc::new(server), env(), Settings::default(), Some(seat));
    Host { table, rx, port, first_bid: true, log: vec![] }
}

impl Host {
    pub fn pump(&mut self, wait: Duration) {
        let mut first = true;
        loop {
            let ev = if first { self.rx.recv_timeout(wait).ok() } else { self.rx.try_recv().ok() };
            first = false;
            match ev {
                Some(ev) => {
                    let mut a = self.table.on_event(&ev);
                    self.log.append(&mut a);
                }
                None => break,
            }
        }
    }

    pub fn wait_seated(&mut self, n: usize, limit: Duration) -> bool {
        let t0 = Instant::now();
        while self.table.server.guest_seats().len() < n {
            if t0.elapsed() > limit {
                return false;
            }
            self.pump(Duration::from_millis(20));
        }
        true
    }

    pub fn step(&mut self) -> Result<bool, String> {
        self.pump(Duration::from_millis(2));
        let Some((_, who)) = self.table.turn() else { return Ok(false) };
        match who {
            Who::Computer => self.table.computer_step(),
            Who::Local => {
                let g = self.table.game.as_ref().unwrap();
                if g.phase == Phase::Bidding {
                    let legal = g.legal_calls();
                    let bid = if self.first_bid { legal.iter().find(|b| !b.is_pass && !b.is_double && !b.is_redouble).cloned() } else { None }.unwrap_or_else(game::pass);
                    self.first_bid = false;
                    self.table.local_call(bid)?;
                } else {
                    let c = g.legal_plays().first().copied().ok_or("no legal card")?;
                    self.table.local_card(c)?;
                }
                Ok(true)
            }
            Who::Guest => {
                self.pump(Duration::from_millis(10));
                Ok(false)
            }
        }
    }

    pub fn drive(&mut self, limit: Duration) -> Result<(), String> {
        let t0 = Instant::now();
        while self.table.phase() != Some(Phase::Done) {
            if t0.elapsed() > limit {
                return Err("the board did not finish in time".into());
            }
            self.step()?;
        }
        self.pump(Duration::from_millis(50));
        Ok(())
    }

    pub fn deal(&mut self, board: i64) {
        let g = Game::new_board(&self.table.env, board).expect("a deal");
        self.first_bid = true;
        self.table.deal(g);
    }

    pub fn summary(&self) -> Summary {
        let g = self.table.game.as_ref().unwrap();
        let o = g.outcome.clone().unwrap();
        Summary {
            auction: g.board.auction.iter().map(game::bid_to_str).collect(),
            contract: o.contract.map(|c| format!("{}{}{}{}", c.level, suit_to_char(c.suit), if c.redoubled { "XX" } else if c.doubled { "X" } else { "" }, seat_to_char(c.declarer))),
            declarer_tricks: o.declarer_tricks,
            ns_score: o.ns_score,
            ew_score: o.ew_score,
            plays: g.board.tricks.iter().flat_map(|t| t.cards.iter().enumerate().map(move |(i, c)| (((t.leader as usize + i) % 4) as Seat, *c))).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Summary {
    pub auction: Vec<String>,
    pub contract: Option<String>,
    pub declarer_tricks: i64,
    pub ns_score: i64,
    pub ew_score: i64,
    pub plays: Vec<(Seat, Card)>,
}
