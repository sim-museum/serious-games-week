// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::Instant;

use iq_llm::{Client, Config, Queue, Ticket};
use poker::analysis::{self, Built, Mode};
use serde_json::Value;

use crate::App;

struct Running {
    hand: i64,
    cfg: Config,
    started: Instant,
    items: Vec<(usize, String, Built, Ticket)>,
    last_secs: u64,
}

#[derive(Default)]
pub struct State {
    queue: Option<Queue>,
    pub config: Option<Config>,
    running: Option<Running>,
    pub done: Vec<(i64, String)>,
    note: Option<(i64, String)>,
    builtin: std::cell::RefCell<Option<(i64, usize, String)>>,
}

impl App {
    pub fn saved_hand_blocks(&self) -> &[Value] {
        &self.saved_hands
    }

    pub fn current_hand(&self) -> i64 {
        match self.guest.as_ref().filter(|g| g.my_seat().is_some()) {
            Some(g) => g.t.hand_number,
            None => self.sess.window().g.hand_number,
        }
    }

    pub fn analysis_enabled(&self) -> bool {
        if self.llm.running.is_some() || self.current_hand() <= 0 {
            return false;
        }
        match self.guest.as_ref().filter(|g| g.my_seat().is_some()) {
            Some(g) => !g.t.view.in_hand && g.t.view.analysis_basis.is_some(),
            None => !self.sess.window().hand_in_progress,
        }
    }

    pub fn interpretation_text(&self) -> String {
        if let Some(g) = self.guest.as_ref().filter(|g| g.my_seat().is_some()) {
            let (story, review) = (&g.t.view.interpretation, g.t.view.review.trim());
            return if review.is_empty() || story.is_empty() { format!("{story}{review}") } else { format!("{story}\n\n{review}") };
        }
        let w = self.sess.window();
        if w.hand_in_progress || w.g.hand_number <= 0 || w.street_stats.is_empty() {
            return String::new();
        }
        let review = self.builtin_review();
        let story = poker::hand_text::hand_interpretation_now(w);
        if review.is_empty() { story } else { format!("{story}\n\n{review}") }
    }

    pub fn builtin_review(&self) -> String {
        if self.is_guest() {
            return String::new();
        }
        let w = self.sess.window();
        if w.hand_in_progress || w.g.hand_number <= 0 || w.street_stats.is_empty() {
            return String::new();
        }
        let key = (w.g.hand_number, w.events.len());
        if let Some((h, n, t)) = self.llm.builtin.borrow().as_ref() {
            if (*h, *n) == key {
                return t.clone();
            }
        }
        let text = analysis::build(w, 0, Mode::Review).map(|b| analysis::builtin(&b)).unwrap_or_default();
        *self.llm.builtin.borrow_mut() = Some((key.0, key.1, text.clone()));
        text
    }

    pub fn review_text(&self) -> String {
        let model = self.analysis_text();
        let hand = self.current_hand();
        if let Some(g) = self.guest.as_ref().filter(|g| g.my_seat().is_some()) {
            let review = g.t.view.review.clone();
            if self.llm.done.iter().any(|(h, _)| *h == hand) || review.is_empty() {
                return model;
            }
            return if model.is_empty() { review } else { format!("{model}\n{review}") };
        }
        if self.llm.done.iter().any(|(h, _)| *h == hand) {
            return model;
        }
        let review = self.builtin_review();
        match (model.is_empty(), review.is_empty()) {
            (_, true) => model,
            (true, false) => review,
            (false, false) => format!("{model}\n{review}"),
        }
    }

    pub fn assists_banner(&self) -> String {
        let rows = self.assists_rows();
        if rows.is_empty() {
            return String::new();
        }
        let mut lines = vec!["\u{26a0} ASSISTS USED WHILE STILL IN THE HAND \u{26a0}".to_string()];
        for (name, used) in rows {
            lines.push(format!("  {name}: {}", used.join(", ")));
        }
        lines.join("\n")
    }

    pub fn assists_rows(&self) -> Vec<(String, Vec<String>)> {
        let mut rows: Vec<(String, Vec<String>)> = if let Some(g) = self.guest.as_ref().filter(|g| g.my_seat().is_some()) {
            g.t.view
                .assists_used
                .as_object()
                .map(|o| {
                    o.iter()
                        .map(|(n, v)| (n.clone(), v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()))
                        .collect()
                })
                .unwrap_or_default()
        } else {
            self.sess.window().assists_with_moments()
        };
        for (_, used) in rows.iter_mut() {
            used.retain(|a| !poker::aids::not_an_aid(a));
        }
        rows.retain(|(_, v)| !v.is_empty());
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        for (_, used) in rows.iter_mut() {
            used.sort();
        }
        rows
    }

    pub fn analysis_text(&self) -> String {
        if let Some(g) = self.guest.as_ref().filter(|g| g.my_seat().is_some()) {
            let hand = self.current_hand();
            let own = match (self.llm.done.iter().find(|(h, _)| *h == hand), &self.llm.note) {
                (Some((_, t)), _) => t.clone(),
                (None, Some((h, t))) if *h == hand => t.clone(),
                _ => String::new(),
            };
            let host = g
                .t
                .view
                .analyses
                .iter()
                .filter_map(|a| {
                    let text = a.get("text").and_then(Value::as_str).unwrap_or("").trim().to_string();
                    let who = a.get("player").and_then(Value::as_str).unwrap_or("?");
                    let model = a.get("model").and_then(Value::as_str).unwrap_or(analysis::LABEL);
                    (!text.is_empty()).then(|| format!("{model} - {who} (host):\n{text}"))
                })
                .collect::<Vec<_>>()
                .join("\n");
            return [own, host].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n");
        }
        let hand = self.current_hand();
        if let Some((_, t)) = self.llm.done.iter().find(|(h, _)| *h == hand) {
            return t.clone();
        }
        match &self.llm.note {
            Some((h, t)) if *h == hand => t.clone(),
            _ => String::new(),
        }
    }

    pub fn start_analysis(&mut self) {
        if !self.analysis_enabled() {
            return;
        }
        let hand = self.current_hand();
        let cfg = analysis::answer_config(self.llm.config.clone().unwrap_or_else(Config::load));
        if let Some(g) = self.guest.as_ref().filter(|g| g.my_seat().is_some()) {
            let seat = g.my_seat().unwrap_or(0);
            let b = g.t.view.analysis_basis.as_ref().and_then(|v| analysis::built_from_basis(v, &cfg));
            match b {
                Some(b) => {
                    let name = b.hero_name.clone();
                    self.queue_analysis(hand, cfg, vec![(seat, name, b)]);
                }
                None => self.llm.note = Some((hand, "There is nothing to analyse: you made no decision in this hand.".into())),
            }
            return;
        }
        let povs = analysis::povs(self.sess.window());
        let mut items = vec![];
        let private = self.sess.window().fixes.guest_view;
        for seat in povs {
            let view = (private && seat != 0).then(|| self.sess.host().view_for(Some(seat)));
            if let Some(b) = analysis::build_for(view.as_ref().unwrap_or(self.sess.window()), seat, Mode::Review, &cfg) {
                items.push((seat, self.sess.window().g.players[seat].name.clone(), b));
            }
        }
        if items.is_empty() {
            self.llm.note = Some((hand, "There is nothing to analyse: you made no decision in this hand.".into()));
            return;
        }
        self.queue_analysis(hand, cfg, items);
    }

    fn queue_analysis(&mut self, hand: i64, cfg: Config, items: Vec<(usize, String, Built)>) {
        let queue = self.llm.queue.get_or_insert_with(|| Queue::new(Client::new(cfg.clone())));
        let items = items
            .into_iter()
            .map(|(seat, name, b)| {
                let t = match analysis::cache().filter(|_| !b.cache_key.is_empty()).and_then(|c| c.load(&b.cache_key)) {
                    Some(v) => Ticket::ready(Ok(v)),
                    None => {
                        analysis::note_used(&b);
                        queue.submit(b.request.clone())
                    }
                };
                (seat, name, b, t)
            })
            .collect::<Vec<_>>();
        self.llm.note = Some((hand, format!("Asking the {} ...", who(&cfg))));
        self.llm.running = Some(Running { hand, cfg, started: Instant::now(), items, last_secs: 0 });
    }

    pub fn pump_analysis(&mut self) -> bool {
        let Some(r) = self.llm.running.as_mut() else { return false };
        if !r.items.iter().all(|(_, _, _, t)| t.is_done()) {
            let secs = r.started.elapsed().as_secs();
            if secs != r.last_secs {
                r.last_secs = secs;
                let hand = r.hand;
                self.llm.note = Some((hand, format!("Waiting for the {}: {secs} s ...", who(&r.cfg))));
                return true;
            }
            return false;
        }
        let r = self.llm.running.take().unwrap();
        let mut texts: Vec<String> = vec![];
        let mut entries: Vec<Value> = vec![];
        let mut failure: Option<String> = None;
        for (seat, name, b, t) in &r.items {
            match t.wait() {
                Ok(v) => {
                    if let Some(c) = analysis::cache().filter(|_| !b.cache_key.is_empty()) {
                        let _ = c.store(&b.cache_key, &v);
                    }
                    let text = format!("{}\n{}", analysis::render(b, &v).trim_end(), analysis::written_by(r.cfg.current_backend().writer()));
                    entries.push(analysis::analysis_entry(name, *seat, &text));
                    texts.push(text);
                }
                Err(e) => {
                    let msg = analysis::error_text(&e, &r.cfg);
                    failure.get_or_insert_with(|| msg.clone());
                    texts.push(format!("{name}: {msg}"));
                }
            }
        }
        if entries.is_empty() {
            self.llm.note = Some((r.hand, failure.unwrap_or_default()));
            return true;
        }
        let text = texts.join("\n");
        self.llm.done.retain(|(h, _)| *h != r.hand);
        self.llm.done.push((r.hand, text.clone()));
        analysis::attach_to_hands(&mut self.saved_hands, r.hand, &self.llm.done.last().unwrap().1);
        if self.sess.server().is_running() {
            let host = self.sess.host_mut();
            if host.w.fixes.guest_view {
                for id in host.server.client_ids() {
                    let Some(seat) = host.server.seat_of_client(&id) else { continue };
                    let own: Vec<Value> = entries.iter().filter(|e| e.get("seat").and_then(Value::as_u64) == Some(seat as u64)).cloned().collect();
                    if !own.is_empty() {
                        host.server.send_to(&id, &poker::net::protocol::make_hand_analysis(own, r.hand));
                    }
                }
            } else {
                host.server.broadcast_hand_analysis(entries, r.hand);
            }
        }
        true
    }

    pub fn attach_analyses(&mut self) {
        for (h, t) in &self.llm.done {
            analysis::attach_to_hands(&mut self.saved_hands, *h, t);
        }
    }
}

fn who(cfg: &iq_llm::Config) -> String {
    match cfg.current_backend() {
        iq_llm::Backend::Local => format!("local language model ({})", cfg.base_url),
        iq_llm::Backend::Online => "online model".into(),
        iq_llm::Backend::None => "no language model".into(),
    }
}
