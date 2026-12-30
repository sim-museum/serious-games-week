// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;

use iq_sgwplay::seats;
use poker::match_pdf::{file_name, free_path, match_pdf, PdfOptions};
use poker::match_report::{record_from_guest, record_from_window};
use serde_json::Value;

use crate::App;

#[derive(Default)]
pub struct MatchPdf {
    pub rec: poker::match_report::Match,
    pub dir: Option<PathBuf>,
    pub opened: Option<PathBuf>,
    pub quit: bool,
    pub metaphors: Option<(usize, Vec<(String, String)>)>,
    metaphor_run: Option<(usize, iq_llm::Ticket)>,
    metaphor_queue: Option<iq_llm::Queue>,
}

const METAPHOR_STALE_HANDS: usize = 2;
const METAPHOR_WAIT_SECS: u64 = 25;

impl App {
    pub fn seat_rgb(&self, seat: usize) -> Option<(u8, u8, u8)> {
        let mine = match self.guest.as_ref() {
            Some(g) => g.my_seat(),
            None => Some(crate::session::HERO),
        };
        let key = if Some(seat) == mine && !self.seat_colour.is_empty() { self.seat_colour.clone() } else { self.table_colours.get(&seat).cloned().unwrap_or_default() };
        seats::colour_rgb(&key)
    }

    pub fn record_match_hand(&mut self) {
        let rec = if let Some(g) = self.guest.as_ref().filter(|g| g.my_seat().is_some()) {
            let me = g.my_seat().unwrap_or(0);
            let name = g.t.view.seats.get(me).map(|s| s.name.clone()).unwrap_or_default();
            let model = g
                .t
                .view
                .analyses
                .iter()
                .filter(|a| a.get("player").and_then(Value::as_str) == Some(name.as_str()))
                .filter_map(|a| a.get("text").and_then(Value::as_str).map(|t| t.trim().to_string()))
                .collect::<Vec<_>>()
                .join("\n");
            let own = self.llm.done.iter().find(|(h, _)| *h == g.t.hand_number).map(|(_, t)| t.clone());
            let model = own.filter(|t| !t.trim().is_empty()).unwrap_or(model);
            record_from_guest(&g.t, &|s| self.seat_rgb(s), &model)
        } else {
            let w = self.sess.window();
            let viewer = crate::session::HERO;
            let hero = w.g.players.get(viewer).map(|p| p.name.clone()).unwrap_or_default();
            let used_god = w.assists_used.iter().any(|(n, v)| *n == hero && v.iter().any(|a| a == "God Mode"));
            let god_reveal = (self.god_on() || used_god) && !self.god_own_only();
            let n = w.g.hand_number;
            let model = if poker::analysis::povs(w).iter().all(|&s| s == viewer) { self.llm.done.iter().find(|(h, _)| *h == n).map(|(_, t)| t.clone()).unwrap_or_default() } else { String::new() };
            if self.aid_table() && w.fixes.guest_view {
                let host = self.sess.host();
                let v = host.view_for(Some(viewer));
                let seen = host.peek.get(&viewer).is_some_and(|p| !p.is_empty());
                record_from_window(&v, viewer, seen, &|s| self.seat_rgb(s), &model)
            } else {
                record_from_window(w, viewer, god_reveal, &|s| self.seat_rgb(s), &model)
            }
        };
        if let Some(r) = rec {
            let n = r.number;
            let used: Vec<String> = self.assists_rows().into_iter().map(|(name, v)| format!("{name} {}", v.join(", "))).collect();
            self.match_pdf.rec.aid_hands.retain(|(h, _)| *h != n);
            if !used.is_empty() {
                self.match_pdf.rec.aid_hands.push((n, used.join("; ")));
            }
            self.match_pdf.rec.upsert(r);
        }
        let (summary, timeline) = self.aid_report();
        if !summary.is_empty() {
            self.match_pdf.rec.aid_summary = summary;
            self.match_pdf.rec.aid_timeline = timeline;
        }
        if self.auto_match_pdf && !self.in_hand {
            self.ask_metaphors();
        }
    }

    fn metaphor_config(&self) -> Option<iq_llm::Config> {
        let cfg = self.llm.config.clone().unwrap_or_else(iq_llm::Config::load);
        (cfg.current_backend() != iq_llm::Backend::None).then_some(cfg)
    }

    pub fn ask_metaphors(&mut self) {
        let n = self.match_pdf.rec.hands.len();
        if n == 0 || self.match_pdf.metaphors.as_ref().is_some_and(|(h, _)| *h == n) || self.match_pdf.metaphor_run.is_some() {
            return;
        }
        let Some(cfg) = self.metaphor_config() else { return };
        let stats = poker::match_report::match_stats(&self.match_pdf.rec.hands);
        let Some(req) = poker::match_metaphor::request(&stats) else { return };
        let q = self.match_pdf.metaphor_queue.get_or_insert_with(|| iq_llm::Queue::new(iq_llm::Client::new(cfg)));
        self.match_pdf.metaphor_run = Some((n, q.submit(req)));
    }

    pub fn pump_metaphors(&mut self) -> bool {
        let done = self.match_pdf.metaphor_run.as_ref().is_some_and(|(_, t)| t.is_done());
        if !done {
            return false;
        }
        let (n, t) = self.match_pdf.metaphor_run.take().unwrap();
        if let Ok(v) = t.wait() {
            let stats = poker::match_report::match_stats(&self.match_pdf.rec.hands[..n.min(self.match_pdf.rec.hands.len())]);
            self.match_pdf.metaphors = Some((n, poker::match_metaphor::checked(&stats, &v)));
        }
        true
    }

    fn metaphors_for_pdf(&mut self, wait_secs: u64) -> Vec<(String, String)> {
        let n = self.match_pdf.rec.hands.len();
        if wait_secs > 0 {
            self.ask_metaphors();
            let until = std::time::Instant::now() + std::time::Duration::from_secs(wait_secs);
            while self.match_pdf.metaphor_run.is_some() && std::time::Instant::now() < until {
                if !self.pump_metaphors() {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
            }
        }
        self.pump_metaphors();
        match &self.match_pdf.metaphors {
            Some((h, v)) if *h + METAPHOR_STALE_HANDS >= n => v.clone(),
            _ => vec![],
        }
    }

    pub fn save_match_pdf(&mut self) -> bool {
        self.save_match_pdf_waiting(METAPHOR_WAIT_SECS)
    }

    fn save_match_pdf_waiting(&mut self, wait_secs: u64) -> bool {
        self.record_match_hand();
        if self.match_pdf.rec.hands.is_empty() {
            self.message = "No hand has been played in this match yet: there is nothing to save.".into();
            return false;
        }
        let dir = iq_common::files::ensure_player_dir("Poker");
        let now = poker::savegame::local_iso_now();
        let path = free_path(&dir, &file_name(&now));
        let table = if self.is_guest() {
            "Network game, at another computer's table"
        } else if self.sess_server_running() {
            "Network game, hosted at this computer"
        } else if self.shared_active() {
            "Several players at this computer"
        } else {
            "Against the computer players"
        };
        let metaphors = self.metaphors_for_pdf(wait_secs);
        let o = PdfOptions { table: table.into(), saved: now.replace('T', " ").chars().take(16).collect(), two_colour_cards: iq_ui::cardtext::legacy(), metaphors, ..PdfOptions::default() };
        match std::fs::write(&path, match_pdf(&self.match_pdf.rec, &o)) {
            Ok(()) => {
                self.match_pdf.rec.saved_hands = self.match_pdf.rec.hands.len();
                self.message = format!("Match PDF saved: {} ({} hands). Open folder: O on the Hand Summary, or File menu.", path.display(), self.match_pdf.rec.hands.len());
                self.match_pdf.dir = Some(dir);
                true
            }
            Err(e) => {
                self.message = format!("Could not save the match PDF {}: {e}", path.display());
                false
            }
        }
    }

    pub fn open_pdf_folder(&mut self) {
        let Some(dir) = self.match_pdf.dir.clone() else {
            self.message = "No match PDF has been saved yet.".into();
            return;
        };
        self.match_pdf.opened = Some(dir.clone());
        if std::env::var_os("POKER_NO_OPEN").is_none() && std::env::var_os("SGW_SMOKE").is_none() {
            if let Err(e) = std::process::Command::new("xdg-open").arg(&dir).spawn() {
                self.message = format!("Could not open {}: {e}", dir.display());
            }
        }
    }

    pub fn auto_save_match_pdf(&mut self) -> Option<String> {
        if !self.auto_match_pdf {
            return None;
        }
        self.record_match_hand();
        if !self.match_pdf.rec.unsaved() {
            return None;
        }
        self.save_match_pdf_waiting(0);
        Some(self.message.clone())
    }

    pub fn request_exit(&mut self) -> bool {
        if self.match_pdf.quit {
            return true;
        }
        if let Some(line) = self.auto_save_match_pdf() {
            eprintln!("poker: {line}");
        }
        self.match_pdf.quit = true;
        true
    }

    pub fn new_match(&mut self) -> Option<String> {
        let saved = self.auto_save_match_pdf();
        let dir = self.match_pdf.dir.take();
        self.match_pdf = MatchPdf { dir, ..MatchPdf::default() };
        saved
    }
}
