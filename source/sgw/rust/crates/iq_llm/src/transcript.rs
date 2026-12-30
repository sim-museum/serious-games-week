// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::client::Request;
use crate::config::Config;
use crate::CHARS_PER_TOKEN;
use serde_json::{json, Map, Value};

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Event {
    pub text: String,
    pub facts: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Transcript {
    pub game: String,
    pub variant: String,
    pub players: Vec<(String, String)>,
    pub notes: Vec<String>,
    pub events: Vec<Event>,
}

impl Transcript {
    pub fn new(game: impl Into<String>, variant: impl Into<String>) -> Self {
        Transcript { game: game.into(), variant: variant.into(), ..Default::default() }
    }
    pub fn player(mut self, seat: impl Into<String>, desc: impl Into<String>) -> Self {
        self.players.push((seat.into(), desc.into()));
        self
    }
    pub fn note(mut self, n: impl Into<String>) -> Self {
        self.notes.push(n.into());
        self
    }
    pub fn event(&mut self, text: impl Into<String>, facts: &[(&str, &str)]) -> usize {
        self.events.push(Event {
            text: text.into(),
            facts: facts.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        });
        self.events.len()
    }

    pub fn header(&self) -> String {
        let mut s = format!("GAME: {}\nRULES VARIANT: {}\n", self.game, self.variant);
        if !self.players.is_empty() {
            s.push_str("PLAYERS:\n");
            for (seat, d) in &self.players {
                s.push_str(&format!("- {seat}: {d}\n"));
            }
        }
        for n in &self.notes {
            s.push_str(&format!("{n}\n"));
        }
        s.push_str("EVENTS (numbered, with the engine's facts):\n");
        s
    }

    fn event_text(&self, i: usize) -> String {
        let e = &self.events[i];
        let mut s = format!("{}. {}\n", i + 1, e.text);
        for (k, v) in &e.facts {
            s.push_str(&format!("   - {k}: {v}\n"));
        }
        s
    }

    pub fn render(&self) -> String {
        self.render_budgeted(usize::MAX, &[])
    }

    pub fn render_budgeted(&self, max_chars: usize, keep: &[usize]) -> String {
        let n = self.events.len();
        let texts: Vec<String> = (0..n).map(|i| self.event_text(i)).collect();
        let header = self.header();
        if header.len() + texts.iter().map(|t| t.len()).sum::<usize>() <= max_chars {
            return header + &texts.concat();
        }
        let mut anchors: Vec<usize> =
            keep.iter().filter(|&&k| k >= 1 && k <= n).map(|k| k - 1).collect();
        if anchors.is_empty() && n > 0 {
            anchors.push(n - 1);
        }
        let marker_reserve = 40 * 8;
        let mut used = header.len() + marker_reserve;
        let mut included = vec![false; n];
        for &a in &anchors {
            if !included[a] {
                included[a] = true;
                used += texts[a].len();
            }
        }
        let dist = |i: usize| anchors.iter().map(|&a| a.abs_diff(i)).min().unwrap_or(0);
        let mut order: Vec<usize> = (0..n).filter(|&i| !included[i]).collect();
        order.sort_by_key(|&i| (dist(i), i));
        for i in order {
            if used + texts[i].len() > max_chars {
                break;
            }
            included[i] = true;
            used += texts[i].len();
        }
        let mut out = header;
        let mut i = 0;
        while i < n {
            if included[i] {
                out.push_str(&texts[i]);
                i += 1;
            } else {
                let start = i;
                while i < n && !included[i] {
                    i += 1;
                }
                if i - start == 1 {
                    out.push_str(&format!("[event {} omitted]\n", start + 1));
                } else {
                    out.push_str(&format!("[events {}-{} omitted]\n", start + 1, i));
                }
            }
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Question {
    pub id: String,
    pub text: String,
    pub answer_schema: Value,
    pub events: Vec<usize>,
}
impl Question {
    pub fn new(id: impl Into<String>, text: impl Into<String>, answer_schema: Value) -> Self {
        Question { id: id.into(), text: text.into(), answer_schema, events: vec![] }
    }
    pub fn about(mut self, events: &[usize]) -> Self {
        self.events = events.to_vec();
        self
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AnalysisRequest {
    pub system_role: String,
    pub transcript: Transcript,
    pub questions: Vec<Question>,
    pub max_retries: u32,
    pub background: String,
}

impl AnalysisRequest {
    pub fn new(system_role: impl Into<String>, transcript: Transcript, questions: Vec<Question>) -> Self {
        AnalysisRequest { system_role: system_role.into(), transcript, questions, max_retries: 2, background: String::new() }
    }

    pub fn schema(&self) -> Value {
        let mut props = Map::new();
        for q in &self.questions {
            props.insert(q.id.clone(), q.answer_schema.clone());
        }
        let ids: Vec<Value> = self.questions.iter().map(|q| json!(q.id)).collect();
        json!({"type": "object", "properties": props, "required": ids})
    }

    pub fn prompt(&self, cfg: &Config) -> String {
        let mut qs = String::from("QUESTIONS (answer only these, nothing else):\n");
        for (i, q) in self.questions.iter().enumerate() {
            qs.push_str(&format!("{}. [id: {}] {}", i + 1, q.id, q.text));
            if !q.events.is_empty() {
                let ev: Vec<String> = q.events.iter().map(|e| e.to_string()).collect();
                qs.push_str(&format!(" (see event(s) {})", ev.join(", ")));
            }
            qs.push('\n');
        }
        let ids: Vec<String> = self.questions.iter().map(|q| format!("\"{}\"", q.id)).collect();
        qs.push_str(&format!(
            "\nGive ONE JSON object with exactly these keys: {}. Base every answer only on the \
             transcript and the engine facts above; do not add other remarks.\n",
            ids.join(", ")
        ));
        let schema_len = serde_json::to_string_pretty(&self.schema()).map(|s| s.len()).unwrap_or(0);
        let overhead = qs.len() + schema_len + self.system_role.len() + self.background.len() + 300;
        let budget = cfg.prompt_char_budget().saturating_sub(overhead);
        let keep: Vec<usize> = self.questions.iter().flat_map(|q| q.events.iter().copied()).collect();
        let body = self.transcript.render_budgeted(budget, &keep);
        if self.background.is_empty() {
            format!("{body}\n{qs}")
        } else {
            format!("{body}\n{}\n\n{qs}", self.background.trim_end())
        }
    }

    pub fn to_request(&self, cfg: &Config) -> Request {
        let mut r = Request::new(self.prompt(cfg), self.schema()).with_system(self.system_role.clone());
        r.max_retries = self.max_retries;
        r
    }
}

pub fn estimate_tokens(s: &str) -> usize {
    (s.len() as f64 / CHARS_PER_TOKEN).ceil() as usize
}
