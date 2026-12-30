// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::Instant;

use crate::{App, MainWindow};

pub const CARD_KEYS: &str = "Your controls\n\
\n\
Keyboard and mouse:  the buttons on the table, or\n\
F  fold      C  call      K  check      Space  check or call      R or B  raise      N  new hand\n\
H  hand summary      T  Theory of Mind      G  God mode      S  tells      Y  opponent history      ?  help\n\
Ctrl+S / Ctrl+O  save / load a game      Ctrl+N  new hand      Ctrl+Q  quit      Help (Alt+L)  every command and its keys\n\
The hand's log:  wheel, Page Up / Page Down  scroll      Home  first entry      End  newest\n\
In the raise box:  type an amount      Up / Down  one big blind      Page Up / Page Down  five      Home  the least      End  all in\n\
Q T H W E P  1/4 1/3 1/2 2/3 3/4 pot      F2 F3 F4 F5 F10  2 3 4 5 10 big blinds      Enter  OK      Esc  cancel";

pub const CARD_PAD: &str = "Pad:  A  check or call      D-pad  frame Fold, Check, Call or Raise, then A      X  raise      RB  new hand\n\
Y  the Theory of Mind board (D-pad a pane, A magnify, B back) and back to the table\n\
In the raise box:  left / right  one big blind      LT / RT  five      X  the least      Y  all in      A  OK      B  cancel";

impl App {
    pub fn controls_text(&self) -> String {
        iq_ui::padnav::card_for(CARD_KEYS, CARD_PAD, self.pad_last)
    }

    pub fn who_text(&self) -> String {
        let pads = match self.pad_list.len() {
            0 => "no pads".to_string(),
            1 => "1 pad".to_string(),
            n => format!("{n} pads"),
        };
        let here = if self.pad_list.is_empty() { "keyboard and mouse" } else { "keyboard, mouse and pad" };
        let mut s = String::from("Who is playing\n");
        for (i, p) in self.snap.players.iter().enumerate() {
            let who = if i == 0 { format!("you ({here})") } else if self.is_guest() { "at the table".to_string() } else { "computer".to_string() };
            s.push_str(&format!("Seat {}: {} ({who})\n", i + 1, p.name));
        }
        let link = if self.is_guest() {
            "joined a table at another computer".to_string()
        } else if self.sess_server_running() {
            format!("hosting on port {}", self.sess_server_port())
        } else {
            "not a network game".to_string()
        };
        s.push_str(&format!("Connection: {link}\nThis computer: {pads}"));
        s
    }

    pub(crate) fn overlays_open(&self) -> (bool, bool) {
        (self.card_open, self.who_held || self.who_until.is_some_and(|t| t > Instant::now()))
    }
}

pub(crate) fn sync_overlays(win: &MainWindow, a: &App) {
    let (card, who) = a.overlays_open();
    win.set_card_open(card);
    if card {
        win.set_card_text(a.controls_text().into());
    }
    win.set_who_open(who);
    if who {
        win.set_who_text(a.who_text().into());
    }
}
