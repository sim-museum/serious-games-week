// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::Instant;

use go::sgf::Colour;

use crate::App;

impl App {
    pub fn controls_text(&self) -> String {
        let mut s = String::from(
            "Controls (keyboard and mouse)\n\
             Click an empty point: play    P: pass    Ctrl+Z: undo    Enter: AI move (network game: chat)\n\
             Left / Right, Z / X: one move    Shift: ten    Ctrl, Home / End: first or last    Wheel: step\n\
             Variations: in Analysis mode (or after a game) click a point to try a move there; the game stays as it was\n\
             Up / Down: the variation above / below    B: back to where it starts    Shift+B: back to the game\n\
             N / Shift+N: next / previous mistake    PageUp: make main branch    C: collapse branch    Ctrl+Delete: delete node\n\
             Over a top move: preview the variation; wheel steps it; middle button plays it\n\
             A S D F G: extra analysis, equalize, sweep, alternatives, region    Ctrl+H: reset analysis\n\
             Space: continuous analysis (Shift+Space: quietly)    F2: re-analyze    F3: report    F10: tsumego frame\n\
             Q W E R T: children, eval dots, hints, policy, ownership    M: move numbers    K: coordinates\n\
             I: insert moves    L: play to the end    Pause: clock\n\
             Review: J / Shift+J next / previous key moment    V: the engine's line, and back    Ctrl+E: save game (SGF + PDF)    Ctrl+O: open saved game\n\
             Ctrl+C / Ctrl+V: copy / load SGF (clipboard)    ` or ~ or F12: zen mode (three states)\n\
             F1: this card    Tab (hold): who is playing    Esc: game menu (a dialog closes first)    Ctrl+K: search every command\n\
             Numpad 1-9: zoom",
        );
        if self.pad_prompts() {
            return format!("Controls (gamepad)\n{}", GO_PAD_LINES.trim_start_matches(['\n', ' ']).trim_start_matches("Pad:").trim_start());
        }
        s
    }

    pub fn pad_prompts(&self) -> bool {
        match self.controls {
            iq_sgwplay::controls::Controls::Auto => !self.pad_list.is_empty() && (self.follow.kind().is_pad() || self.keys_off),
            c => c.pad_prompts(!self.pad_list.is_empty()),
        }
    }

    pub fn choose_controls(&mut self, c: iq_sgwplay::controls::Controls) {
        use iq_sgwplay::controls::Controls;
        self.controls = c;
        self.controls_strict = false;
        if !c.takes_pads() {
            self.drop_pad_marks();
        }
        let note = match c {
            Controls::Keyboard => "You play with the keyboard and mouse.",
            Controls::Pad => "You play with a gamepad: its buttons are on the controls card (Back) and the hint bar.",
            Controls::Auto => "Automatic: the hints follow what you last touched.",
        };
        self.say(note, false);
    }

    pub fn drop_pad_marks(&mut self) {
        self.pads.clear();
        self.pad_queue.clear();
        self.pad_key_shown = false;
        self.pad_grid_hint.clear();
        self.pad_key_last.clear();
    }
}

const GO_PAD_LINES: &str = "\n\
             \n\
             Pad:  D-pad  frame a point or a button (your ring); Pass, Undo and Resign are on the way out of the board\n\
             A  play there / press the button    X  pass    R3 (joystick: Back, then A)  the point grid: any point or button\n\
             The host's pad also has the analysis tick boxes and the graph tabs.\n\
             After a game or in a saved game: the review card's buttons are on the D-pad's way; LT / RT  previous / next move\n\
             Variations (Analysis mode, after a game): A on a point plays a new variation; Start: the menu's Variations\n\
             Start  the menu; a guest's Start is the your-seat menu: controls card, pass, undo, resign, text size, leave this game\n\
             Back  this card    LB + RB  who is playing    In a menu or dialog:  D-pad  choose    A  use    B  close    Start  OK";

pub const VARIATION_KEYS: &str = "Variations: click a point to try a move there (a new variation; the game stays as it was).  \
Left / Right: a move back / on.  Up / Down: the variation above / below.  B: back to where this variation starts.  \
Shift+B: back to the game.  PageUp: make this variation the game's line.  C: fold or unfold it.  Ctrl+Delete: delete \
this move and what follows.  Ctrl+E: save the game with all variations (SGF + PDF).  Esc: the menu (Variations).";

pub const VARIATION_PAD: &str = "Variations: frame a point with the D-pad, A plays there (a new variation; the game \
stays as it was).  LT / RT: a move back / on.  Start: the menu's Variations commands (the variation above or below, back \
to the game, make it the game's line, delete, save with all variations).";

impl App {

    pub fn who_text(&self) -> String {
        let mut s = String::from("Who is playing\n");
        for c in [Colour::B, Colour::W] {
            let (typ, text) = self.player_texts(c);
            let colour = if c == Colour::B { "Black" } else { "White" };
            let mut line = format!("{colour}: {typ}, {text}");
            if let Some(n) = self.net.as_ref().filter(|n| n.colour.is_some()) {
                let me = n.colour == Some(c);
                let who = if me { n.name.clone() } else { n.link.peer_name() };
                let who = if who.is_empty() { if me { "you".to_string() } else { "opponent".to_string() } } else { who };
                line = format!("{colour}: {who}{}", if me { " (you)" } else { "" });
            }
            s.push_str(&line);
            s.push('\n');
        }
        match &self.net {
            Some(n) if n.colour.is_some() => s.push_str(if n.link.connected() { "Network game: connected" } else { "Network game: connection lost" }),
            Some(n) if n.link.connected() => s.push_str("Network: connected, no game started"),
            Some(_) => s.push_str("Network: waiting for a player"),
            None => s.push_str("Not a network game"),
        }
        s
    }

    pub fn toggle_card(&mut self) {
        self.card_open = !self.card_open;
        self.card_until = None;
    }

    pub fn card_step(&mut self) -> bool {
        if self.card_until.is_some_and(|t| Instant::now() >= t) {
            self.card_until = None;
            self.card_open = false;
            return true;
        }
        false
    }

    pub fn escape_pressed(&mut self) -> bool {
        if self.card_open {
            self.card_open = false;
            self.card_until = None;
            return false;
        }
        if self.selfplay.take().is_some() {
            return false;
        }
        true
    }

    pub fn variation_help(&self) -> String {
        if self.watching() || self.zen > 0 || !(self.play_mode == 1 || self.review_on()) {
            return String::new();
        }
        if self.pad_prompts() {
            return VARIATION_PAD.to_string();
        }
        VARIATION_KEYS.to_string()
    }

    pub fn enter_pressed(&mut self) -> bool {
        self.net.is_some()
    }
}
