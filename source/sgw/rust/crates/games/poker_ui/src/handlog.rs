// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::HashMap;

use iq_ui::scroll::{self, Cmd};

pub const ROW_H: f32 = 22.0;
pub const PAD_X: f32 = 10.0;
pub const PAD_Y: f32 = 2.0;
pub const BAR_W: f32 = 8.0;
pub const INDENT: f32 = 24.0;
pub const MAX_ENTRIES: usize = 400;

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub text: String,
    pub hot: bool,
    pub cont: bool,
    pub entry: usize,
}

pub fn is_hot(text: &str) -> bool {
    let l = text.to_lowercase();
    l.contains("raise") || l.contains("all-in") || l.contains("all in")
}

#[derive(Debug)]
pub struct HandLog {
    source: (i64, i64),
    entries: Vec<String>,
    rows: Vec<Row>,
    pane_w: f32,
    pane_h: f32,
    scale: f32,
    offset: f32,
    follow: bool,
    widths: HashMap<(String, bool), f32>,
}

impl Default for HandLog {
    fn default() -> Self {
        HandLog { source: (0, -1), entries: vec![], rows: vec![], pane_w: 600.0, pane_h: 70.0, scale: 1.0, offset: 0.0, follow: true, widths: HashMap::new() }
    }
}

impl HandLog {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn entries(&self) -> &[String] {
        &self.entries
    }
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }
    pub fn offset(&self) -> f32 {
        self.offset
    }
    pub fn following(&self) -> bool {
        self.follow
    }
    pub fn view_h(&self) -> f32 {
        (self.pane_h - 2.0 * PAD_Y).max(ROW_H)
    }
    pub fn text_w(&self) -> f32 {
        (self.pane_w - 2.0 * PAD_X - BAR_W).max(40.0)
    }
    pub fn content_h(&self) -> f32 {
        self.rows.len() as f32 * ROW_H
    }
    pub fn max(&self) -> f32 {
        scroll::snap_max(self.content_h() - self.view_h(), self.scale)
    }

    pub fn thumb(&self) -> Option<(f32, f32)> {
        let (c, v) = (self.content_h(), self.view_h());
        if c <= v + 0.5 {
            return None;
        }
        let track = self.pane_h - 2.0 * PAD_Y;
        let h = (track * v / c).max(10.0).min(track);
        let m = self.max();
        let y = PAD_Y + if m > 0.0 { (track - h) * (self.offset / m).clamp(0.0, 1.0) } else { 0.0 };
        Some((scroll::snap(y, self.scale), scroll::snap(h, self.scale)))
    }

    pub fn set_size(&mut self, w: f32, h: f32, scale: f32, measure: impl FnMut(&str, bool) -> f32) -> bool {
        let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        let (w, h) = (if w.is_finite() && w > 0.0 { w } else { self.pane_w }, if h.is_finite() && h > 0.0 { h } else { self.pane_h });
        if w == self.pane_w && h == self.pane_h && scale == self.scale {
            return false;
        }
        let rewrap = w != self.pane_w;
        self.pane_w = w;
        self.pane_h = h;
        self.scale = scale;
        if rewrap {
            self.wrap_all(measure);
        }
        self.settle();
        true
    }

    pub fn set_entries(&mut self, source: (i64, i64), entries: &[String], mut measure: impl FnMut(&str, bool) -> f32) -> bool {
        let entries = if entries.len() > MAX_ENTRIES { &entries[entries.len() - MAX_ENTRIES..] } else { entries };
        let same = source == self.source;
        self.source = source;
        if same && entries == self.entries.as_slice() {
            return false;
        }
        if same && !self.entries.is_empty() && entries.starts_with(&self.entries) {
            let from = self.entries.len();
            self.entries = entries.to_vec();
            for i in from..self.entries.len() {
                let t = self.entries[i].clone();
                self.wrap_entry(i, &t, &mut measure);
            }
        } else {
            self.entries = entries.to_vec();
            self.follow = true;
            self.wrap_all(measure);
        }
        self.settle();
        true
    }

    pub fn apply(&mut self, cmd: Cmd) -> bool {
        let v = scroll::View { offset: self.offset, max: self.content_h() - self.view_h(), page: self.view_h(), line: ROW_H, overlap: ROW_H, scale: self.scale };
        let y = scroll::apply(&v, cmd);
        let before = self.offset;
        self.offset = y;
        self.follow = y >= self.max();
        y != before
    }

    fn settle(&mut self) {
        let m = self.max();
        if self.follow {
            self.offset = m;
        } else {
            self.offset = scroll::reclamp(self.offset, self.content_h() - self.view_h(), self.scale);
            if self.offset >= m {
                self.follow = true;
            }
        }
    }

    fn wrap_all(&mut self, mut measure: impl FnMut(&str, bool) -> f32) {
        self.rows.clear();
        for i in 0..self.entries.len() {
            let t = self.entries[i].clone();
            self.wrap_entry(i, &t, &mut measure);
        }
    }

    fn width_of(&mut self, word: &str, hot: bool, measure: &mut impl FnMut(&str, bool) -> f32) -> f32 {
        if let Some(w) = self.widths.get(&(word.to_string(), hot)) {
            return *w;
        }
        let w = measure(word, hot).max(0.0);
        self.widths.insert((word.to_string(), hot), w);
        w
    }

    fn wrap_entry(&mut self, entry: usize, text: &str, measure: &mut impl FnMut(&str, bool) -> f32) {
        let hot = is_hot(text);
        let space = self.width_of(" ", hot, measure);
        let full = self.text_w() - 2.0;
        let mut line = String::new();
        let mut w = 0.0f32;
        let mut cont = false;
        for word in text.split_whitespace() {
            let ww = self.width_of(word, hot, measure);
            let room = if cont { full - INDENT } else { full };
            if !line.is_empty() && w + space + ww > room {
                self.rows.push(Row { text: std::mem::take(&mut line), hot, cont, entry });
                cont = true;
                w = 0.0;
            }
            if !line.is_empty() {
                line.push(' ');
                w += space;
            }
            line.push_str(word);
            w += ww;
        }
        if !line.is_empty() || !cont {
            self.rows.push(Row { text: line, hot, cont, entry });
        }
    }
}
