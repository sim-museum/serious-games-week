// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{Ctl, MainWindow, State};
use biq_core::models::*;

pub struct Entry {
    pub title: String,
    pub board: String,
    pub dealer: Seat,
    pub vul: Vulnerability,
    pub text: String,
    pub note: String,
    pub preview: String,
    pub opened_for: i64,
}

fn hand_line(seat: Seat, h: &Hand) -> String {
    let suits: Vec<String> = [(SPADES, "\u{2660}"), (HEARTS, "\u{2665}"), (DIAMONDS, "\u{2666}"), (CLUBS, "\u{2663}")]
        .iter()
        .map(|(su, sym)| {
            let mut cs: Vec<&Card> = h.cards.iter().filter(|c| c.suit == *su).collect();
            cs.sort_by_key(|c| c.rank);
            format!("{sym} {}", if cs.is_empty() { "-".to_string() } else { cs.iter().map(|c| rank_to_char(c.rank)).collect::<String>() })
        })
        .collect();
    format!("{}: {}   ({} cards)", seat_to_char(seat), suits.join("  "), h.cards.len())
}

pub fn parse(text: &str) -> Result<[Hand; 4], String> {
    let t = text.trim();
    if t.is_empty() {
        return Err("Type the deal.".into());
    }
    let hands: [Option<Hand>; 4] = if t.contains(':') || t.contains('.') {
        crate::dealfile::pbn_deal(t).ok_or("That is not a PBN deal (N:AKQ.JT9.87.6543 T98.A32.KQJ.AK72 ...).")?
    } else {
        let n = biq_core::pavlicek::parse_deal_number(t).ok_or("That is neither a PBN deal nor a deal id.")?;
        let d = biq_core::pavlicek::number_to_deal(n).ok_or("That deal id is out of range.")?;
        [0, 1, 2, 3].map(|i| Some(Hand { cards: d[i].clone() }))
    };
    let mut out: [Hand; 4] = Default::default();
    for s in 0..4 {
        match &hands[s] {
            Some(h) if h.cards.len() == 13 => out[s] = h.clone(),
            Some(h) => return Err(format!("{} holds {} cards, not 13.", ["North", "East", "South", "West"][s], h.cards.len())),
            None => return Err(format!("{}'s hand is missing.", ["North", "East", "South", "West"][s])),
        }
    }
    let mut seen = [false; 52];
    for h in &out {
        for c in &h.cards {
            if std::mem::replace(&mut seen[c.code52() as usize], true) {
                return Err(format!("The {} of {} is in two hands.", rank_to_char(c.rank), suit_to_char(c.suit)));
            }
        }
    }
    Ok(out)
}

fn preview(text: &str) -> (String, String) {
    match parse(text) {
        Ok(h) => ((0..4).map(|s| hand_line(s as Seat, &h[s])).collect::<Vec<_>>().join("\n"), String::new()),
        Err(e) => (String::new(), if text.trim().is_empty() { String::new() } else { e }),
    }
}

pub fn push(w: &MainWindow, s: &State) {
    match s.entry.as_ref() {
        Some(e) => {
            w.set_de_title(e.title.as_str().into());
            w.set_de_dealer(e.dealer as i32);
            w.set_de_vul(match e.vul {
                Vulnerability::None => 0,
                Vulnerability::NS => 1,
                Vulnerability::EW => 2,
                Vulnerability::Both => 3,
            });
            w.set_de_preview(e.preview.as_str().into());
            w.set_de_note(e.note.as_str().into());
            w.set_de_open(true);
        }
        None => w.set_de_open(false),
    }
}

impl Ctl {
    pub fn open_deal_entry(&self) {
        let (board, title) = {
            let s = self.shared.lock().unwrap();
            if s.env.is_err() || s.net.is_some() {
                return;
            }
            match s.mc.session.as_ref() {
                Some(m) if m.choices.source == crate::matchctl::Source::UserEntered => {
                    {
                    let n = if m.played == 0 { m.first } else { s.board_no + 1 };
                    (n, format!("Enter the hands of board {n} (User entered)"))
                }
                }
                _ => (s.board_no + 1, "Enter Deal".to_string()),
            }
        };
        let (dealer, vul) = crate::dealfile::dealer_vul(board);
        {
            let mut s = self.shared.lock().unwrap();
            s.entry = Some(Entry { title, board: board.to_string(), dealer, vul, text: String::new(), note: String::new(), preview: String::new(), opened_for: board });
            s.mc.dialog = None;
            s.mc.end_open = false;
        }
        if let Some(w) = self.win.upgrade() {
            w.set_de_board(board.to_string().into());
            w.set_de_text("".into());
        }
        self.show();
    }

    pub fn de_pick(&self, field: i32, value: i32) {
        if let Some(e) = self.shared.lock().unwrap().entry.as_mut() {
            if field == 0 {
                e.dealer = value.clamp(0, 3) as Seat;
            } else {
                e.vul = [Vulnerability::None, Vulnerability::NS, Vulnerability::EW, Vulnerability::Both][value.clamp(0, 3) as usize];
            }
        }
        self.show();
    }

    pub fn de_edited(&self, text: &str) {
        if let Some(e) = self.shared.lock().unwrap().entry.as_mut() {
            let (p, n) = preview(text);
            e.text = text.to_string();
            e.preview = p;
            e.note = n;
        }
        self.show();
    }

    pub fn de_cancel(&self) {
        self.shared.lock().unwrap().entry = None;
        self.show();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    pub fn de_ok(&self, board: &str, text: &str) {
        let made = {
            let mut s = self.shared.lock().unwrap();
            let Some(e) = s.entry.as_mut() else { return };
            let number = board.trim().parse::<i64>().ok().filter(|n| *n >= 1);
            match (number, parse(text)) {
                (None, _) => {
                    e.note = "The board number is a whole number, 1 or more.".into();
                    None
                }
                (_, Err(m)) => {
                    e.note = m;
                    None
                }
                (Some(n), Ok(h)) => {
                    let (dealer, vul) = (e.dealer, e.vul);
                    let hands: [Option<Hand>; 4] = h.map(Some);
                    Some(BoardState { board_number: n, dealer, vulnerability: Some(vul), hands, ..Default::default() })
                }
            }
        };
        match made {
            Some(b) => {
                {
                    let mut s = self.shared.lock().unwrap();
                    s.entry = None;
                    s.mc.entered = Some(b);
                }
                if let Some(w) = self.win.upgrade() {
                    w.invoke_focus_host();
                }
                self.new_deal();
            }
            None => self.show(),
        }
    }
}
