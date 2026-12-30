// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::VecDeque;

pub const MAX_CHARS: usize = 300;
pub const KEEP: usize = 200;

pub fn clean(text: &str) -> Option<String> {
    let t: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().trim().chars().take(MAX_CHARS).collect();
    (!t.is_empty()).then_some(t)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChatLog {
    lines: VecDeque<String>,
}

impl ChatLog {
    pub fn push(&mut self, name: &str, text: &str) -> String {
        let name = name.trim();
        let line = if name.is_empty() { text.to_string() } else { format!("{name}: {text}") };
        self.lines.push_back(line.clone());
        while self.lines.len() > KEEP {
            self.lines.pop_front();
        }
        line
    }

    pub fn lines(&self) -> impl Iterator<Item = &String> {
        self.lines.iter()
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn text(&self) -> String {
        self.lines.iter().cloned().collect::<Vec<_>>().join("\n")
    }

    pub fn clear(&mut self) {
        self.lines.clear();
    }
}

