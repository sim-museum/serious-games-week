// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::App;
use go::commentary::{self, Built};
use go::sgf::Colour;
use iq_llm::{Backend, Client, Config, Queue, Ticket};
use std::time::Instant;

pub fn help(b: Backend) -> String {
    const WHAT: &str = "to review the game from the engine's figures: the turning points, two or three lessons and a practice point.";
    match b {
        Backend::Online => format!("Asks the online model {WHAT}"),
        Backend::Local => format!("Asks the local language model on this PC {WHAT}"),
        Backend::None => NONE.to_string(),
    }
}

pub const NONE: &str = "No language model is in use (week menu: Global settings, AI analysis), so there is no commentary; choose the online or the local model there to have one.";

pub(crate) const WAITING: &str = "Asking the local language model...";

struct Run {
    ticket: Ticket,
    built: Built,
    cfg: Config,
    started: Instant,
    last_secs: u64,
    key: String,
}

#[derive(Default)]
pub struct Commentary {
    queue: Option<Queue>,
    run: Option<Run>,
    pub config: Option<Config>,
    pub text: String,
    pub requests: usize,
    pub lines: Vec<go::line_purpose::GoLine>,
    pub purposes: Vec<Option<String>>,
    lines_run: Option<(Ticket, Config)>,
    pub review: Option<(String, go::annotated::Review)>,
}

pub const LINES_HEAD: &str = "The engine's lines here, and what each is trying to do:";

impl App {
    pub fn can_commentary(&self) -> bool {
        let t = &self.game.tree;
        let mut cn = 0;
        while let Some(&c) = t.nodes[cn].children.first() {
            cn = c;
            if t.single_move(cn).ok().flatten().is_some() {
                return true;
            }
        }
        false
    }

    pub fn commentary_backend(&self) -> Backend {
        self.commentary.config.clone().unwrap_or_else(Config::load).current_backend()
    }

    pub fn commentary_running(&self) -> bool {
        self.commentary.run.is_some()
    }

    pub(crate) fn side_name(&self, c: Colour) -> String {
        let key = if c == Colour::B { "PB" } else { "PW" };
        let name = self.game.tree.node(0).get(key).unwrap_or("").to_string();
        let (typ, sub) = self.player_texts(c);
        if !name.is_empty() && !name.contains(go::sgf::SGF_INTERNAL_COMMENTS_MARKER) {
            name
        } else {
            format!("{typ} ({sub})")
        }
    }

    pub fn ask_commentary(&mut self) {
        if self.commentary.run.is_some() {
            self.show_commentary();
            return;
        }
        let thresholds = self.cfg.trainer_thresholds();
        let (b, w) = (self.side_name(Colour::B), self.side_name(Colour::W));
        let result = self.end_result();
        let cfg = self.commentary.config.clone().unwrap_or_else(Config::load);
        if cfg.current_backend() == Backend::None {
            self.commentary.text = NONE.into();
            self.show_commentary();
            return;
        }
        let Some(built) = commentary::build_for(&self.game, (&b, &w), result.as_deref(), &thresholds, &cfg) else {
            self.commentary.text = "There are no moves in this game to comment on.".into();
            self.show_commentary();
            return;
        };
        let queue = self.commentary.queue.get_or_insert_with(|| Queue::new(Client::new(cfg.clone())));
        let ticket = match commentary::cache().filter(|_| !built.cache_key.is_empty()).and_then(|c| c.load(&built.cache_key)) {
            Some(v) => Ticket::ready(Ok(v)),
            None => {
                commentary::note_used(&built);
                queue.submit(built.request.clone())
            }
        };
        self.commentary.requests += 1;
        self.commentary.text = match cfg.current_backend() {
            Backend::Local => format!("{WAITING}\n({})", cfg.base_url),
            Backend::Online => "Asking the online model...".to_string(),
            Backend::None => String::new(),
        };
        let key = go::annotated::line_key(&self.game.tree, self.game.current);
        self.commentary.run = Some(Run { ticket, built, cfg, started: Instant::now(), last_secs: 0, key });
        self.show_commentary();
    }

    pub fn ask_lines(&mut self) {
        let id = self.game.current;
        let t = &self.game.tree;
        let cands: Vec<go::line_purpose::Candidate> = match t.candidate_moves(id) {
            Ok(v) => v
                .iter()
                .filter_map(|d| {
                    let pv: Vec<String> = d.get("pv")?.as_array()?.iter().filter_map(|m| m.as_str().map(String::from)).collect();
                    Some(go::line_purpose::Candidate { pv, score_lead: d.get("scoreLead")?.as_f64()? })
                })
                .filter(|c| !c.pv.is_empty())
                .collect(),
            Err(_) => vec![],
        };
        let size = self.game.board_size().unwrap_or((19, 19));
        let next = t.next_player(id);
        self.commentary.lines = go::line_purpose::lines(size, &self.game.stones(), next, t.score(id), &cands);
        self.commentary.purposes = vec![None; self.commentary.lines.len()];
        if let Some((tk, _)) = self.commentary.lines_run.take() {
            tk.cancel();
        }
        if self.commentary.lines.is_empty() {
            self.commentary.text = "The engine has not analysed this position yet. Let the analysis run for a moment and ask again.".into();
            self.show_commentary();
            return;
        }
        let cfg = self.commentary.config.clone().unwrap_or_else(Config::load);
        let pos = go::line_purpose::position_text(size, next, t.depth(id).unwrap_or(0) as usize + 1, self.game.prisoner_count());
        let req = go::line_purpose::request(&pos, &self.commentary.lines);
        let queue = self.commentary.queue.get_or_insert_with(|| Queue::new(Client::new(cfg.clone())));
        let ticket = queue.submit(req);
        self.commentary.requests += 1;
        let asking = match cfg.current_backend() {
            Backend::Local => format!("Asking the local language model ({}) what each line is trying to do...", cfg.base_url),
            Backend::Online => "Asking the online model what each line is trying to do...".to_string(),
            Backend::None => String::new(),
        };
        self.commentary.lines_run = Some((ticket, cfg));
        self.commentary.text = format!("{LINES_HEAD}\n\n{}\n\n{asking}", go::line_purpose::render(&self.commentary.lines, &self.commentary.purposes));
        self.show_commentary();
    }

    pub fn lines_running(&self) -> bool {
        self.commentary.lines_run.is_some()
    }

    fn poll_lines(&mut self) -> bool {
        let Some((ticket, cfg)) = self.commentary.lines_run.as_ref() else { return false };
        if !ticket.is_done() {
            return false;
        }
        let (ticket, cfg) = (ticket.clone(), cfg.clone());
        self.commentary.lines_run = None;
        let c = &mut self.commentary;
        let note = match ticket.wait() {
            Ok(v) => {
                c.purposes = go::line_purpose::accept(&v, &c.lines);
                match c.purposes.iter().filter(|p| p.is_some()).count() {
                    0 => "The language model's descriptions did not keep to the lines, so the descriptions are computed from the moves.".to_string(),
                    k if k == c.lines.len() => format!("The moves and scores are the engine's; the descriptions were written by the {}.", cfg.current_backend().writer()),
                    _ => format!("The moves and scores are the engine's; the descriptions were written by the {}, except those marked \"computed\".", cfg.current_backend().writer()),
                }
            }
            Err(e) => format!("{} The descriptions are computed from the moves.", cfg.plain_error(&e)),
        };
        c.text = format!("{LINES_HEAD}\n\n{}\n\n{note}", go::line_purpose::render(&c.lines, &c.purposes));
        if self.dialog == 7 {
            self.dialog_text = self.commentary.text.clone();
        }
        true
    }

    fn show_commentary(&mut self) {
        self.form = None;
        self.dialog_error.clear();
        self.dialog = 7;
        self.dialog_text = self.commentary.text.clone();
    }

    pub fn close_commentary(&mut self) {
        if let Some(r) = self.commentary.run.take() {
            r.ticket.cancel();
        }
        if let Some((t, _)) = self.commentary.lines_run.take() {
            t.cancel();
        }
    }

    pub fn poll_commentary(&mut self) -> bool {
        if self.poll_lines() {
            return true;
        }
        let Some(r) = self.commentary.run.as_mut() else { return false };
        if !r.ticket.is_done() {
            let secs = r.started.elapsed().as_secs();
            if secs == r.last_secs {
                return false;
            }
            r.last_secs = secs;
            self.commentary.text = match r.cfg.current_backend() {
                Backend::Local => format!("{WAITING} {secs} s\n({})", r.cfg.base_url),
                Backend::Online => format!("Asking the online model... {secs} s"),
                Backend::None => String::new(),
            };
        } else {
            let r = self.commentary.run.take().unwrap();
            let mut answered = false;
            self.commentary.text = match r.ticket.wait() {
                Ok(v) => {
                    if let Some(c) = commentary::cache().filter(|_| !r.built.cache_key.is_empty()) {
                        let _ = c.store(&r.built.cache_key, &v);
                    }
                    self.commentary.review = Some((r.key.clone(), commentary::review(&v, r.cfg.current_backend().writer())));
                    answered = true;
                    format!("{}{}", commentary::render(&r.built, &v), commentary::written_by(r.cfg.current_backend().writer()))
                }
                Err(e) => commentary::error_text(&e, &r.cfg),
            };
            if answered && self.review_arrived() {
                self.commentary.text.push_str("\nThis review is now in the saved annotated game (SGF and PDF).\n");
            }
        }
        if self.dialog == 7 {
            self.dialog_text = self.commentary.text.clone();
        }
        true
    }
}
