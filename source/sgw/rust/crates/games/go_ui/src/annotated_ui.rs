// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::App;
use go::annotated::{self, Annotated, Describer, Ideas, Outcome};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const MENU_SAVE: &str = "Save game with all variations and notes (SGF + PDF)";
pub const CARD_SAVE: &str = "Save with variations (SGF + PDF)";
pub const MENU_REPLAY: &str = "Open saved game / Replay";
pub const MENU_OPEN: &str = "Open the folder of the saved games";
pub const AUTO_WAIT: Duration = Duration::from_secs(40);

#[derive(Default)]
struct Shared {
    done: usize,
    total: usize,
    finished: Option<Outcome>,
}

struct Run {
    shared: Arc<Mutex<Shared>>,
    cancel: Arc<AtomicBool>,
    annotated: Annotated,
    base: PathBuf,
    saved: String,
}

#[derive(Default)]
pub struct Annot {
    pub auto: bool,
    saved_for: Option<(usize, String)>,
    end_seen: Option<(usize, Instant)>,
    run: Option<Run>,
    pub last: Option<(PathBuf, PathBuf)>,
    pub describer: Option<Arc<dyn Describer>>,
    pub opened: Option<Option<PathBuf>>,
    pub replaying: Option<PathBuf>,
    saved: Option<Saved>,
    aids_used: [Option<BTreeSet<String>>; 2],
    cut: Option<String>,
    left_table: Option<String>,
}

struct Saved {
    annotated: Annotated,
    ideas: Ideas,
    base: PathBuf,
    sig: (usize, usize),
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

pub fn base_in(folder: &Path) -> PathBuf {
    base_tagged(folder, "")
}

pub fn base_tagged(folder: &Path, tag: &str) -> PathBuf {
    let [y, m, d, hh, mm, ss] = iq_common::localtime::local_now();
    let tag = if tag.is_empty() { String::new() } else { format!("_{tag}") };
    let stem = format!("go_{y:04}{m:02}{d:02}_{hh:02}{mm:02}{ss:02}{tag}_annotated");
    let mut base = folder.join(&stem);
    let mut k = 2;
    while base.with_extension("sgf").exists() || base.with_extension("pdf").exists() {
        base = folder.join(format!("{stem}_{k}"));
        k += 1;
    }
    base
}

impl App {
    pub fn annotated_running(&self) -> bool {
        self.annot.run.is_some()
    }

    pub fn save_annotated(&mut self, auto: bool) {
        if self.annot.run.is_some() {
            self.say("The annotated files are still being written: the explanations are being added.", false);
            return;
        }
        if let Some(f) = self.annot.replaying.clone().filter(|_| !self.game.tree.nodes.iter().enumerate().any(|(i, _)| self.game.tree.analysis_exists(i))) {
            if !auto {
                self.say(format!("This game is the annotated file {} (the .pdf is beside it); it is saved already.", f.display()), false);
            }
            return;
        }
        let names = (self.side_name(go::sgf::Colour::B), self.side_name(go::sgf::Colour::W));
        let ok = |r: &String| r.contains('+') || r.eq_ignore_ascii_case("draw") || r == "0";
        let end = *self.main_line().last().unwrap_or(&self.game.current);
        let result = self.game.end_states.get(&end).cloned().filter(ok).or_else(|| self.end_result().filter(ok));
        let mut a = annotated::collect(&self.game.tree, end, (&names.0, &names.1), result.as_deref(), annotated::DEFAULT_MAX_MOMENTS);
        a.table = self.table_line();
        if a.moves.is_empty() {
            if !auto {
                self.say("There are no moves in this game to save.", false);
            }
            return;
        }
        let folder = PathBuf::from(self.sgf_folder());
        let base = match self.net.as_ref().and_then(|n| n.colour) {
            Some(c) => base_tagged(&folder, if c == go::sgf::Colour::B { "black" } else { "white" }),
            None => base_in(&folder),
        };
        let ideas = Ideas { review: self.review_for(&a.key()), ..Ideas::default() };
        let with = if ideas.review.is_some() { " with the language model's review" } else { "" };
        match annotated::save(&a, &ideas, &base) {
            Ok((sgf, pdf)) => {
                let saved = format!("{} and {} in {}", file_name(&sgf), file_name(&pdf), folder.display());
                self.say(format!("Saved{with}: {saved}. \"{MENU_REPLAY}\" replays it with its notes."), false);
                self.annot.last = Some((sgf, pdf));
                self.annot.saved = Some(Saved { annotated: a.clone(), ideas, base: base.clone(), sig: self.tree_sig() });
                self.start_annotated_ideas(a, base, saved);
            }
            Err(e) => self.say(format!("Could not save the annotated game in {}: {e}", folder.display()), true),
        }
    }

    fn start_annotated_ideas(&mut self, a: Annotated, base: PathBuf, saved: String) {
        let max = annotated::max_ideas();
        if a.moments.is_empty() || max == 0 {
            return;
        }
        let describer: Option<Arc<dyn Describer>> = self.annot.describer.clone().or_else(|| {
            let cfg = self.commentary.config.clone().unwrap_or_else(iq_llm::Config::load);
            annotated::describer_for(&cfg).map(Arc::from)
        });
        let Some(d) = describer else { return };
        let shared = Arc::new(Mutex::new(Shared::default()));
        let cancel = Arc::new(AtomicBool::new(false));
        let (sh, stop, game) = (shared.clone(), cancel.clone(), a.clone());
        std::thread::spawn(move || {
            let cancelled = || stop.load(Ordering::SeqCst);
            let mut progress = |done: usize, total: usize, _: &Ideas| {
                if let Ok(mut s) = sh.lock() {
                    (s.done, s.total) = (done, total);
                }
            };
            let out = annotated::explain_for_game(&game, &*d, max, &cancelled, &mut progress);
            if let Ok(mut s) = sh.lock() {
                s.finished = Some(out);
            }
        });
        let total = a.moments.len().min(max);
        self.say(format!("Saved {saved}. {}", annotated::progress_text(0, total)), false);
        self.annot.run = Some(Run { shared, cancel, annotated: a, base, saved });
    }

    pub fn cancel_annotated(&mut self) {
        if let Some(r) = self.annot.run.as_ref() {
            r.cancel.store(true, Ordering::SeqCst);
        }
    }

    pub fn annotated_step(&mut self) -> bool {
        let mut changed = self.pump_annotated();
        changed |= self.auto_annotated();
        changed
    }

    fn pump_annotated(&mut self) -> bool {
        let Some(r) = self.annot.run.as_ref() else { return false };
        let (finished, done, total) = match r.shared.lock() {
            Ok(mut s) => (s.finished.take(), s.done, s.total),
            Err(_) => (Some(Outcome::default()), 0, 0),
        };
        let Some(out) = finished else {
            let t = format!("Saved {}. {}", r.saved, annotated::progress_text(done, total.max(1)));
            let changed = t != self.status;
            if changed {
                self.say(t, false);
            }
            return changed;
        };
        let r = self.annot.run.take().expect("a run");
        let mut out = out;
        out.ideas.review = self.review_for(&r.annotated.key());
        let had_review = self.annot.saved.as_ref().and_then(|s| s.ideas.review.clone());
        if out.ideas.is_empty() && out.ideas.review.is_some() && out.ideas.review != had_review {
            let _ = annotated::save(&r.annotated, &out.ideas, &r.base);
        }
        let sig = self.annot.saved.as_ref().map_or((0, 0), |s| s.sig);
        self.annot.saved = Some(Saved { annotated: r.annotated.clone(), ideas: out.ideas.clone(), base: r.base.clone(), sig });
        let n = out.ideas.len();
        let msg = if n == 0 {
            let answered = out.total.saturating_sub(out.no_answer);
            match (out.no_answer, out.unusable) {
                (_, 0) if out.no_answer > 0 => format!("Saved {}. No explanations were added: the language model did not answer ({} of {} key moments).", r.saved, out.no_answer, out.total),
                (_, 0) => format!("Saved {}. No explanations were added.", r.saved),
                _ => format!("Saved {}. No explanations were added: the language model answered {answered} of {} key moments, but none of the answers could be used (they named points outside the line, gave numbers or judged).", r.saved, out.total),
            }
        } else {
            match annotated::save(&r.annotated, &out.ideas, &r.base) {
                Ok(_) if out.cancelled => format!("Saved {}; explanations stopped: {n} of {} key moments explained.", r.saved, out.total),
                Ok(_) => {
                    let mut why = String::new();
                    if out.no_answer > 0 {
                        why += &format!(" ({} without an answer from the language model", out.no_answer);
                    }
                    if out.unusable > 0 {
                        why += &format!("{}{} answer{} could not be used", if why.is_empty() { " (" } else { "; " }, out.unusable, if out.unusable == 1 { "" } else { "s" });
                    }
                    if !why.is_empty() {
                        why.push(')');
                    }
                    format!("Saved with {n} of {} key moments explained{why}: {}.", out.total, r.saved)
                }
                Err(e) => format!("Saved {}; the explanations could not be added: {e}", r.saved),
            }
        };
        self.say(format!("{msg} \"{MENU_REPLAY}\" replays it with its notes."), false);
        true
    }

    fn review_for(&self, key: &str) -> Option<annotated::Review> {
        self.commentary.review.as_ref().filter(|(k, _)| k == key).map(|(_, r)| r.clone())
    }

    pub fn review_arrived(&mut self) -> bool {
        if self.annot.run.is_some() {
            return false;
        }
        let Some(s) = self.annot.saved.as_mut() else { return false };
        let review = self.commentary.review.as_ref().filter(|(k, _)| *k == s.annotated.key()).map(|(_, r)| r.clone());
        if review.is_none() || review == s.ideas.review {
            return false;
        }
        s.ideas.review = review;
        let msg = match annotated::save(&s.annotated, &s.ideas, &s.base) {
            Ok((sgf, pdf)) => format!("Added the language model's review to {} and {}.", file_name(&sgf), file_name(&pdf)),
            Err(e) => format!("Could not add the language model's review to the saved game: {e}"),
        };
        let bad = msg.starts_with("Could not");
        self.say(msg, bad);
        true
    }

    fn auto_annotated(&mut self) -> bool {
        self.track_aids();
        self.auto_annotated_now(false)
    }

    fn auto_end(&self) -> Option<(usize, String)> {
        if let Some(tip) = self.net.as_ref().filter(|n| n.colour.is_some()).map(|n| n.tip) {
            return self.net_game_over().then(|| (tip, String::new()));
        }
        let result = self.end_result()?;
        let cur = self.game.current;
        if !self.any_ai() || !self.game.tree.node(cur).children.is_empty() {
            return None;
        }
        Some((cur, result))
    }

    fn auto_annotated_now(&mut self, now: bool) -> bool {
        if !self.annot.auto || self.watching() {
            return false;
        }
        let Some(key) = self.auto_end() else {
            self.annot.end_seen = None;
            return false;
        };
        if self.annot.saved_for.as_ref() == Some(&key) {
            return false;
        }
        let line = annotated::line_key(&self.game.tree, key.0);
        if self.annot.saved.as_ref().is_some_and(|s| s.annotated.key() == line) {
            self.annot.saved_for = Some(key);
            return false;
        }
        let end = key.0;
        let seen = match self.annot.end_seen {
            Some((n, t)) if n == end => t,
            _ => {
                let t = Instant::now();
                self.annot.end_seen = Some((end, t));
                t
            }
        };
        let path = self.game.tree.nodes_from_root(end);
        let analysed = path.iter().all(|&id| self.game.tree.analysis_exists(id));
        if !(now || analysed || self.analyzer.is_none() || seen.elapsed() >= AUTO_WAIT) {
            return false;
        }
        self.annot.saved_for = Some(key);
        self.save_annotated(true);
        true
    }

    pub fn tree_sig(&self) -> (usize, usize) {
        let t = &self.game.tree;
        (t.nodes.iter().filter(|n| !n.taken_back && n.auto_undo != Some(true)).count(), t.nodes.iter().map(|n| n.note.trim().len()).sum())
    }

    pub fn save_on_leaving(&mut self) -> bool {
        if !self.annot.auto || self.annot.run.is_some() || self.watching() || !self.game_finished() {
            return false;
        }
        if self.annot.replaying.is_some() && self.annot.saved.is_none() {
            return false;
        }
        let sig = self.tree_sig();
        let Some(s) = self.annot.saved.as_ref() else {
            let end = *self.main_line().last().unwrap_or(&self.game.current);
            let a = annotated::collect(&self.game.tree, end, ("", ""), None, 0);
            if a.vars.is_empty() {
                return false;
            }
            self.save_annotated(true);
            return self.annot.saved.is_some();
        };
        if s.sig == sig {
            return false;
        }
        let names = (self.side_name(go::sgf::Colour::B), self.side_name(go::sgf::Colour::W));
        let end = *self.main_line().last().unwrap_or(&self.game.current);
        let mut a = annotated::collect(&self.game.tree, end, (&names.0, &names.1), Some(s.annotated.setup.result.as_str()).filter(|r| !r.is_empty()), annotated::DEFAULT_MAX_MOMENTS);
        if a.key() != s.annotated.key() {
            if a.vars.is_empty() {
                return false;
            }
            self.annot.saved = None;
            self.save_annotated(true);
            return self.annot.saved.is_some();
        }
        a.table = s.annotated.table.clone();
        let (ideas, base) = (s.ideas.clone(), s.base.clone());
        let n = a.vars.len();
        match annotated::save(&a, &ideas, &base) {
            Ok((sgf, pdf)) => {
                let folder = sgf.parent().map(|p| p.display().to_string()).unwrap_or_default();
                let what = match n {
                    0 => "your notes".to_string(),
                    1 => "your variation".to_string(),
                    _ => format!("your {n} variations"),
                };
                self.say(format!("Saved {what} into this game's files: {} and {} in {folder}.", file_name(&sgf), file_name(&pdf)), false);
                self.annot.last = Some((sgf, pdf));
                self.annot.saved = Some(Saved { annotated: a, ideas, base, sig });
                true
            }
            Err(e) => {
                self.say(format!("Could not save your variations in {}: {e}", base.display()), true);
                false
            }
        }
    }

    pub(crate) fn annotated_new_game(&mut self) {
        if self.annot.end_seen.is_some() {
            self.auto_annotated_now(true);
        }
        self.save_on_leaving();
        self.annot.end_seen = None;
        self.annot.saved_for = None;
        self.annot.aids_used = Default::default();
        self.annot.cut = None;
        self.annot.left_table = None;
    }

    pub(crate) fn annot_left(&mut self, table: String) {
        self.annot.left_table = Some(table);
    }

    pub(crate) fn annotated_game_cut(&mut self, why: &str) {
        if !self.annot.auto || !self.net_in_game() {
            return;
        }
        if self.net_game_over() {
            self.auto_annotated_now(true);
            return;
        }
        let tip = self.net.as_ref().map_or(0, |n| n.tip);
        if tip == 0 || self.annot.saved_for.as_ref().is_some_and(|k| k.0 == tip) {
            return;
        }
        self.annot.saved_for = Some((tip, String::new()));
        self.annot.cut = Some(why.to_string());
        self.save_annotated(true);
        self.annot.cut = None;
    }

    fn track_aids(&mut self) {
        let Some((me, peer)) = self.net.as_ref().and_then(|n| n.colour.map(|c| (c, n.peer_aids.clone()))) else { return };
        if self.net_game_over() {
            return;
        }
        let mine = self.aid_names();
        self.annot.aids_used[crate::play::idx(me)].get_or_insert_with(BTreeSet::new).extend(mine);
        if let Some(p) = peer {
            self.annot.aids_used[crate::play::idx(me.opponent())].get_or_insert_with(BTreeSet::new).extend(p.iter().map(|id| crate::table_aids::label_of(id)));
        }
    }

    pub fn table_line(&self) -> String {
        if self.net.is_none() {
            if let Some(t) = &self.annot.left_table {
                return t.clone();
            }
        }
        let Some((me, host_here, peer)) = self.net.as_ref().and_then(|n| n.colour.map(|c| (c, n.link.is_host, n.link.peer_name()))) else { return String::new() };
        let side = |c: go::sgf::Colour| {
            let whose = match (c == me, host_here) {
                (true, true) => "this computer, the host",
                (true, false) => "this computer",
                (false, true) => "the guest's computer",
                (false, false) => "the host's computer",
            };
            let word = if c == go::sgf::Colour::B { "Black" } else { "White" };
            let aids = match &self.annot.aids_used[crate::play::idx(c)] {
                Some(s) if s.is_empty() => "none".to_string(),
                Some(s) => s.iter().cloned().collect::<Vec<_>>().join(", "),
                None if c == me => "none".to_string(),
                None => "not reported by that computer".to_string(),
            };
            (format!("{word} {} ({whose})", self.side_name(c)), format!("{word} {aids}"))
        };
        let (b, w) = (side(go::sgf::Colour::B), side(go::sgf::Colour::W));
        let mut t = format!("Network game: {}, {}. Aids used: {}; {}.", b.0, w.0, b.1, w.1);
        if let Some(when) = self.aids_used().and_then(|(head, _)| head.into_iter().find(|l| l.starts_with("When: "))) {
            t.push(' ');
            t.push_str(&when);
        }
        if let Some(why) = &self.annot.cut {
            let peer = if peer.is_empty() { "the other player".to_string() } else { peer };
            t.push_str(&format!(" The game was not finished: {}.", why.replace("{peer}", &peer)));
        }
        t
    }

    pub fn open_saved_folder(&mut self) {
        let folder = self.annot.last.as_ref().and_then(|(s, _)| s.parent().map(Path::to_path_buf)).unwrap_or_else(|| PathBuf::from(self.sgf_folder()));
        if let Some(o) = self.annot.opened.as_mut() {
            *o = Some(folder);
            return;
        }
        let cmd = if cfg!(target_os = "macos") {
            "open"
        } else if cfg!(target_os = "windows") {
            "explorer"
        } else {
            "xdg-open"
        };
        match std::process::Command::new(cmd).arg(&folder).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn() {
            Ok(mut child) => {
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                self.say(format!("Opened {}", folder.display()), false);
            }
            Err(e) => self.say(format!("The saved games are in {} (the file manager could not be started: {e})", folder.display()), true),
        }
    }
}
