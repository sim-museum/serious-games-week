// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use kramnik::cmbook::{Comment, find_book, read_comments};

use crate::App;

type Comments = HashMap<String, Comment>;

#[derive(Default)]
pub struct Mentor {
    started: std::cell::Cell<bool>,
    cell: Arc<Mutex<Option<Comments>>>,
}

pub fn books_dir() -> Option<PathBuf> {
    let ok = |p: &PathBuf| p.join("Data").join("Personalities").is_dir();
    if let Some(d) = std::env::var_os("KRAMNIK_BOOKS_DIR").map(PathBuf::from) {
        return ok(&d).then_some(d);
    }
    let wed = crate::play::find_root().parent()?.to_path_buf();
    for inst in std::fs::read_dir(&wed).ok()?.flatten() {
        for pf in ["Program Files (x86)", "Program Files"] {
            let base = inst.path().join("WP").join("drive_c").join(pf);
            for vendor in std::fs::read_dir(&base).into_iter().flatten().flatten() {
                for product in std::fs::read_dir(vendor.path()).into_iter().flatten().flatten() {
                    if ok(&product.path()) {
                        return Some(product.path());
                    }
                }
            }
        }
    }
    None
}

fn load() -> Comments {
    let Some(dir) = books_dir() else { return Comments::new() };
    let Some(path) = find_book(&dir, "Mentor.OBK") else { return Comments::new() };
    let Ok(data) = std::fs::read(path) else { return Comments::new() };
    read_comments(&data, 24).map(|m| m.into_iter().collect()).unwrap_or_default()
}

impl Mentor {
    pub fn set(&mut self, comments: Comments) {
        self.started.set(true);
        *self.cell.lock().unwrap() = Some(comments);
    }

    fn comment(&self, key: &str) -> Option<Comment> {
        if !self.started.get() {
            self.started.set(true);
            let cell = self.cell.clone();
            std::thread::spawn(move || {
                let c = load();
                *cell.lock().unwrap() = Some(c);
            });
        }
        self.cell.lock().unwrap().as_ref()?.get(key).cloned()
    }
}

impl App {
    pub fn mentor_marks(&self, ply: usize) -> (Vec<usize>, Vec<(usize, usize)>) {
        if self.advice_off() {
            return (vec![], vec![]);
        }
        let key = self.game.history.iter().take(ply).map(|h| kramnik::ai::strip_checks(&h.san)).collect::<Vec<_>>().join(" ");
        if key.is_empty() {
            return (vec![], vec![]);
        }
        self.mentor.comment(&key).map_or((vec![], vec![]), |c| (c.squares, c.arrows))
    }

    pub fn mentor_html(&self, ply: usize) -> String {
        if self.advice_off() || !self.aids.mentor_comment {
            return String::new();
        }
        let key = self.game.history.iter().take(ply).map(|h| kramnik::ai::strip_checks(&h.san)).collect::<Vec<_>>().join(" ");
        if key.is_empty() {
            return String::new();
        }
        let Some(c) = self.mentor.comment(&key) else { return String::new() };
        let head = [c.eco.as_str(), c.name.as_str()].iter().filter(|x| !x.is_empty()).cloned().collect::<Vec<_>>().join(" ");
        let text = if c.text.is_empty() { String::new() } else { format!(": {}", c.text) };
        format!("<b>Mentor{}</b>{}", if head.is_empty() { String::new() } else { format!(": {head}") }, text)
    }
}
