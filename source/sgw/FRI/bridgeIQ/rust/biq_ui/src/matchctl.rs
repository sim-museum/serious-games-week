// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::dealfile::{self, FileDeal, Recorded};
use crate::scoretab::{self, Row, Table};
use crate::{paths, scores, Ctl, MainWindow, State};
use biq_core::game::{Env, Game, Phase};
use biq_core::models::*;
use biq_core::pavlicek;
use std::collections::BTreeMap;
use slint::{ModelRc, VecModel};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    DealNumber,
    DealFile,
    ScoreTable,
    UserEntered,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scoring {
    Rubber,
    Imp,
    Mp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comparison {
    Closed,
    File,
    None,
}

impl Source {
    pub fn from_idx(i: i32) -> Source {
        [Source::DealNumber, Source::DealFile, Source::ScoreTable, Source::UserEntered][i.clamp(0, 3) as usize]
    }
    pub fn idx(self) -> i32 {
        self as i32
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Choices {
    pub source: Source,
    pub start_number: i64,
    pub file: String,
    pub file_index: usize,
    pub num_boards: usize,
    pub scoring: Scoring,
    pub keep_table: bool,
    pub comparison: Comparison,
}

impl Default for Choices {
    fn default() -> Self {
        Choices { source: Source::DealNumber, start_number: 1, file: String::new(), file_index: 1, num_boards: 16, scoring: Scoring::Imp, keep_table: false, comparison: Comparison::Closed }
    }
}

impl Choices {
    pub fn normalise(&mut self) {
        let is_file = self.is_file();
        if self.source == Source::UserEntered || self.scoring == Scoring::Rubber || (self.comparison == Comparison::File && !is_file) {
            self.comparison = Comparison::None;
        }
    }

    pub fn is_file(&self) -> bool {
        matches!(self.source, Source::DealFile | Source::ScoreTable)
    }

    pub fn from_cfg(text: &str) -> Choices {
        let m = biq_core::game::parse_cfg(text);
        let mut c = Choices::default();
        if let Some(n) = m.get("general.deal_number").and_then(|v| v.parse::<f64>().ok()) {
            c.start_number = (n as i64).max(1);
        }
        match m.get("general.deal_source").map(|s| s.to_ascii_lowercase()).as_deref() {
            Some("file") | Some("deal file") => c.source = Source::DealFile,
            Some("score table") => c.source = Source::ScoreTable,
            _ => {}
        }
        match m.get("general.scoring").map(|s| s.to_ascii_lowercase()).as_deref() {
            Some("rubber") | Some("chicago") => c.scoring = Scoring::Rubber,
            Some("pairs") | Some("pair (mp)") => c.scoring = Scoring::Mp,
            Some("team (imp)") | Some("teams") => c.scoring = Scoring::Imp,
            _ => {}
        }
        c.normalise();
        c
    }

    pub fn method(&self) -> &'static str {
        match self.scoring {
            Scoring::Rubber => "Rubber",
            Scoring::Imp => "Teams",
            Scoring::Mp => "Pairs",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Session {
    pub choices: Choices,
    pub total: Option<usize>,
    pub played: usize,
    pub deals: Vec<FileDeal>,
    pub pos: usize,
    pub records: BTreeMap<i64, Recorded>,
    pub first: i64,
}

impl Session {
    pub fn finished(&self) -> bool {
        self.total.map(|t| self.played >= t).unwrap_or(false)
    }

    pub fn name(&self) -> String {
        match (self.choices.source, self.choices.comparison, self.choices.scoring) {
            (Source::DealFile, _, _) => "Deal file match".into(),
            (Source::ScoreTable, _, _) => "Score table match".into(),
            (_, Comparison::Closed, Scoring::Mp) => "Pairs match against the closed room".into(),
            (_, Comparison::Closed, _) => "Teams match".into(),
            _ => "Match".into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Dialog {
    pub draft: Choices,
    pub note: String,
    pub info: String,
    pub push_text: bool,
}

#[derive(Default)]
pub struct Mc {
    pub choices: Choices,
    pub session: Option<Session>,
    pub dialog: Option<Dialog>,
    pub end_open: bool,
    pub guest_over: bool,
    pub entered: Option<BoardState>,
    pub rubbers: crate::rubber::Rubbers,
    pub cfg_source: String,
    pub serial: u64,
    pub kept: bool,
    pub host_serial: Option<u64>,
}

pub enum Next {
    Game(Game),
    Err(String),
}

impl State {
    pub fn closed_on(&self) -> bool {
        if self.fm.single || self.fm.u14.one.is_some() {
            return false;
        }
        match &self.mc.session {
            Some(s) => s.choices.comparison == Comparison::Closed,
            None => true,
        }
    }

    pub fn mc_over(&self) -> bool {
        match &self.mc.session {
            Some(s) => s.finished() && self.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(true),
            None => false,
        }
    }

    pub fn mc_last_unfinished(&self) -> bool {
        match &self.mc.session {
            Some(s) => s.finished() && self.game.as_ref().map(|g| g.phase != Phase::Done).unwrap_or(false),
            None => false,
        }
    }

    pub fn mc_next(&mut self, env: &Env, net: bool) -> (i64, Result<Game, String>) {
        if self.mc.entered.is_none() {
            if let Some(b) = self.fm.u.queue.pop_front() {
                self.fm.u.deck_done += 1;
                self.fm.u.hint = Some(format!("Lesson deck deal {}/{} ({}): {} deals", self.fm.u.deck_done, self.fm.u.deck_total, self.fm.u.deck_label, seat_to_char(b.dealer)));
                self.mc.entered = Some(b);
            }
        }
        if let Some(b) = self.mc.entered.take() {
            if let Some(s) = self.mc.session.as_mut() {
                s.played += 1;
            }
            self.board_no = b.board_number;
            return (b.board_number, Ok(Game::from_board(b)));
        }
        if let Some(s) = self.mc.session.as_mut() {
            if s.choices.is_file() && s.pos < s.deals.len() {
                let d = &s.deals[s.pos];
                s.pos += 1;
                s.played += 1;
                let n = d.board.board_number;
                let mut g = if s.choices.source == Source::ScoreTable {
                    match Game::new_board(env, n) {
                        Ok(g) => g,
                        Err(e) => return (n, Err(e)),
                    }
                } else {
                    Game::from_board(d.board.clone())
                };
                if !net {
                    if let Some(c) = d.preset() {
                        g.set_contract_direct(c);
                    }
                }
                self.board_no = n;
                return (n, Ok(g));
            }
            s.played += 1;
        }
        self.board_no += 1;
        let n = self.board_no;
        if let Some(f) = self.fm.filter.clone() {
            return match crate::dealfilter::pick(env, n, &f) {
                Ok((g, true)) => (n, Ok(g)),
                Ok((g, false)) => {
                    self.note.hint = "Deal filter: no matching deal in 5000 tries - using the last deal (loosen the filter?).".into();
                    (n, Ok(g))
                }
                Err(e) => (n, Err(e)),
            };
        }
        (n, Game::new_board(env, n))
    }

    pub fn file_row(&self, open: &Row) -> Option<Row> {
        let s = self.mc.session.as_ref()?;
        if s.choices.comparison != Comparison::File || self.table.method != "Teams" {
            return None;
        }
        let rec = s.records.get(&open.board_number)?;
        let c = rec.contract;
        Some(Row {
            board_number: open.board_number,
            pavlicek: open.pavlicek.clone(),
            dealer: open.dealer,
            vul: open.vul,
            contract: c,
            declarer: c.map(|c| c.declarer),
            tricks: rec.tricks.unwrap_or(0),
            ns: rec.ns_score,
            ew: -rec.ns_score,
            ns_system: "file".into(),
            ew_system: "file".into(),
            imps: None,
            mp: None,
            closed: true,
            run: None,
        })
    }

    pub fn rubber_feed(&mut self) {
        let guest_rubber = self.net.as_ref().is_some_and(|n| !n.is_host()) && self.table.method == "Rubber";
        let rubber = guest_rubber || self.mc.session.as_ref().map(|s| s.choices.scoring == Scoring::Rubber).unwrap_or(false);
        if !rubber {
            return;
        }
        let Some(g) = self.game.as_ref() else { return };
        if let Some(o) = g.outcome.as_ref() {
            if let Some(c) = o.contract {
                self.mc.rubbers.add_hand(&c, o.declarer_tricks);
            }
        }
    }

    pub fn match_info(&self) -> serde_json::Value {
        serde_json::json!({"serial": self.mc.serial, "scoring": self.table.method, "kept": self.mc.kept})
    }

    pub fn guest_take_match(&mut self, m: &serde_json::Value) {
        let serial = m.get("serial").and_then(|v| v.as_u64());
        let kept = m.get("kept").and_then(|v| v.as_bool()).unwrap_or(false);
        if self.mc.host_serial.is_some() && serial != self.mc.host_serial && !kept {
            self.table = Table::default();
            self.mc.rubbers.clear();
            self.mc.guest_over = false;
            self.mc.end_open = false;
            self.rooms.session.clear();
            self.scored = None;
            self.scores.sel = None;
        }
        self.mc.host_serial = serial;
        if let Some(method) = m.get("scoring").and_then(|v| v.as_str()).filter(|x| ["Teams", "Pairs", "Rubber"].contains(x)) {
            if self.table.method != method {
                self.table.method = method.to_string();
                self.scores.view = if method == "Pairs" { 1 } else { 0 };
            }
        }
    }

    pub fn guest_has_match(&self) -> bool {
        self.net.as_ref().map(|n| !n.is_host()).unwrap_or(false) && !self.table.groups().is_empty()
    }

    pub fn match_text(&self) -> (String, String) {
        let t = &self.table;
        let human_ns = seat_is_ns(self.human);
        let groups = t.groups();
        let boards = groups.len();
        let title = match self.mc.session.as_ref() {
            Some(s) => {
                let done = s.finished() && self.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false);
                let of = s.total.map(|n| format!(" of {n}")).unwrap_or_default();
                format!("{}{}: {} board{}{}", s.name(), if done { " complete" } else { "" }, boards, if boards == 1 { "" } else { "s" }, of)
            }
            None if self.guest_has_match() => {
                let done = self.mc.guest_over && self.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false);
                format!("Match{}: {} board{}", if done { " complete" } else { "" }, boards, if boards == 1 { "" } else { "s" })
            }
            None => return ("Match".into(), "No match is running: the window deals one board after another.".into()),
        };
        let mut text = String::new();
        let view = if t.method == "Pairs" { scoretab::View::Mp } else { scoretab::View::Imp };
        for (cells, _, _) in scores::cells(t, view).iter() {
            let metric = if cells[2].is_empty() { String::new() } else { format!("   {} {}", cells[2], if t.method == "Pairs" { "MP" } else { "IMP" }) };
            let other = if cells[4].is_empty() { String::new() } else { format!("   |   other room {} ({})", cells[4].trim(), cells[5]) };
            text += &format!("Board {}:   {} ({}){}{}\n", cells[3].split("  ").next().unwrap_or(""), cells[0].trim(), cells[1], other, metric);
        }
        text.push('\n');
        match t.method.as_str() {
            "Teams" => {
                let total = t.ns_imps_total();
                let mine = if human_ns { total } else { -total };
                text += &format!("Total: {mine:+} IMP for you ({}) over {boards} board{}.\n", if human_ns { "N/S" } else { "E/W" }, if boards == 1 { "" } else { "s" });
                text += &format!("North-South {:+} IMP, East-West {:+} IMP.\n", total, -total);
            }
            "Pairs" => {
                let mp = t.ns_mp_total();
                text += &format!("Matchpoints (N/S, your table): {mp:.1} over {boards} board{}.\n", if boards == 1 { "" } else { "s" });
            }
            _ => {
                text += &format!("N/S total {:+}, E/W total {:+}.\n", t.ns_total(), -t.ns_total());
                text += &format!("\n{}", self.mc.rubbers.card_text());
            }
        }
        (title, text)
    }
}

fn read_file_info(path: &str, source: Source) -> Result<String, String> {
    let p = PathBuf::from(path);
    match source {
        Source::ScoreTable => {
            let t = scores::read_table(&p)?;
            let mut seen = vec![];
            for r in &t.rows {
                if !seen.contains(&r.board_number) {
                    seen.push(r.board_number);
                }
            }
            Ok(format!("{} boards", seen.len()))
        }
        _ => {
            let d = dealfile::read_file(&p)?;
            if d.is_empty() {
                return Err(format!("{} holds no playable deals (four 13-card hands).", p.display()));
            }
            let pre = d.iter().filter(|x| x.preset().is_some()).count();
            Ok(format!("{} deals{}", d.len(), if pre > 0 { format!(", {pre} with a contract") } else { String::new() }))
        }
    }
}

fn deals_from_table(env: &Env, t: &Table) -> Result<(Vec<FileDeal>, BTreeMap<i64, Recorded>, usize), String> {
    let mut out = vec![];
    let mut records = BTreeMap::new();
    let mut skipped = 0;
    let mut seen: Vec<i64> = vec![];
    for r in t.rows.iter().filter(|r| !r.closed) {
        if seen.contains(&r.board_number) {
            continue;
        }
        seen.push(r.board_number);
        let g = Game::new_board(env, r.board_number)?;
        if !r.pavlicek.is_empty() && r.pavlicek != pavlicek::deal_id(&g.original) {
            skipped += 1;
            continue;
        }
        records.insert(r.board_number, Recorded { contract: r.contract, ns_score: r.ns, tricks: Some(r.tricks) });
        out.push(FileDeal { board: g.board, contract: None, has_auction: false, recorded: None });
    }
    Ok((out, records, skipped))
}

impl Ctl {
    pub fn open_match_control(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            if s.net.as_ref().map(|n| matches!(n.role, crate::together::Role::Guest(_))).unwrap_or(false) {
                s.note.status = "At a table the host chooses the match.".into();
                drop(s);
                self.show();
                return;
            }
            let draft = s.mc.choices.clone();
            let info = if draft.file.is_empty() { String::new() } else { read_file_info(&draft.file, draft.source).unwrap_or_default() };
            s.mc.dialog = Some(Dialog { draft, note: String::new(), info, push_text: true });
            s.mc.end_open = false;
        }
        self.show();
    }

    pub fn mc_pick(&self, field: i32, value: i32) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(d) = s.mc.dialog.as_mut() else { return };
            match field {
                0 => {
                    d.draft.source = Source::from_idx(value);
                    if !d.draft.is_file() {
                        d.draft.file.clear();
                        d.info.clear();
                    }
                }
                1 => d.draft.scoring = [Scoring::Rubber, Scoring::Imp, Scoring::Mp][value.clamp(0, 2) as usize],
                2 => d.draft.comparison = [Comparison::Closed, Comparison::File, Comparison::None][value.clamp(0, 2) as usize],
                _ => d.draft.keep_table = value != 0,
            }
            d.draft.normalise();
            d.note.clear();
        }
        self.show();
    }

    pub fn mc_cancel(&self) {
        self.shared.lock().unwrap().mc.dialog = None;
        self.show();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    pub fn mc_clear_file(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            if let Some(d) = s.mc.dialog.as_mut() {
                d.draft.file.clear();
                d.draft.file_index = 1;
                d.info.clear();
                d.push_text = true;
            }
        }
        self.show();
    }

    pub fn mc_file_chosen(s: &mut State, path: &std::path::Path) -> Result<(), String> {
        let Some(d) = s.mc.dialog.as_mut() else { return Ok(()) };
        let p = path.to_string_lossy().to_string();
        let info = read_file_info(&p, d.draft.source)?;
        d.draft.file = p;
        d.draft.file_index = 1;
        d.info = info;
        d.push_text = true;
        d.note.clear();
        Ok(())
    }

    pub fn mc_ok(&self, start: &str, index: &str, boards: &str) {
        let accepted = {
            let mut s = self.shared.lock().unwrap();
            let Some(d) = s.mc.dialog.as_mut() else { return };
            let num = |t: &str| t.trim().parse::<i64>().ok().filter(|v| *v >= 0);
            let mut c = d.draft.clone();
            match (num(start), num(index), num(boards)) {
                (Some(st), Some(ix), Some(nb)) => {
                    if c.source == Source::DealNumber && st < 1 {
                        d.note = "The starting number is 1 or more.".into();
                        None
                    } else if c.comparison == Comparison::Closed && nb < 1 {
                        d.note = "The number of boards is 1 or more.".into();
                        None
                    } else if c.is_file() && c.file.is_empty() {
                        d.note = "Choose a file first.".into();
                        None
                    } else {
                        c.start_number = st.max(1);
                        c.file_index = ix.max(1) as usize;
                        c.num_boards = nb.max(1) as usize;
                        Some(c)
                    }
                }
                _ => {
                    d.note = "The numbers must be whole numbers.".into();
                    None
                }
            }
        };
        match accepted {
            Some(c) => match self.match_apply(c.clone()) {
                Ok(()) => {
                    save_choices(&c);
                    self.shared.lock().unwrap().mc.dialog = None;
                    self.show();
                    if let Some(w) = self.win.upgrade() {
                        w.invoke_focus_host();
                    }
                }
                Err(e) => {
                    if let Some(d) = self.shared.lock().unwrap().mc.dialog.as_mut() {
                        d.note = e;
                    }
                    self.show();
                }
            },
            None => self.show(),
        }
    }

    pub fn match_apply(&self, c: Choices) -> Result<(), String> {
        self.match_prepare(c)?;
        if self.shared.lock().unwrap().mc.session.as_ref().is_some_and(|s| s.choices.source == Source::UserEntered) && !self.net_active() {
            self.open_deal_entry();
        } else {
            self.new_deal();
        }
        Ok(())
    }

    pub fn match_prepare(&self, mut c: Choices) -> Result<(), String> {
        c.normalise();
        {
            let mut s = self.shared.lock().unwrap();
            let env = s.env.clone()?;
            let mut deals: Vec<FileDeal> = vec![];
            let mut records: BTreeMap<i64, Recorded> = BTreeMap::new();
            let mut note = String::new();
            match c.source {
                Source::DealFile => {
                    deals = dealfile::read_file(&PathBuf::from(&c.file))?;
                    if deals.is_empty() {
                        return Err(format!("{} holds no playable deals (four 13-card hands).", c.file));
                    }
                    for d in &deals {
                        if let Some(r) = &d.recorded {
                            records.insert(d.board.board_number, r.clone());
                        }
                    }
                }
                Source::ScoreTable => {
                    let t = scores::read_table(&PathBuf::from(&c.file))?;
                    let (d, r, skipped) = deals_from_table(&env, &t)?;
                    if d.is_empty() {
                        return Err("None of the boards of this score table can be dealt again (their deals are not this program's).".into());
                    }
                    if skipped > 0 {
                        note = format!("{skipped} board(s) of the table were left out: their deals are not this program's. ");
                    }
                    deals = d;
                    records = r;
                }
                _ => {}
            }
            if c.comparison == Comparison::File && records.is_empty() {
                return Err("The file records no results to compare with: choose Closed room or None.".into());
            }
            let first_pos = c.file_index.saturating_sub(1);
            if c.is_file() && first_pos >= deals.len() {
                return Err(format!("The file has {} deals; start at a number up to that.", deals.len()));
            }
            let total = if c.is_file() {
                Some(deals.len() - first_pos)
            } else if c.comparison == Comparison::Closed {
                Some(c.num_boards)
            } else {
                None
            };
            s.mc.serial += 1;
            s.mc.kept = c.keep_table && !s.table.rows.is_empty();
            if !c.keep_table || s.table.rows.is_empty() {
                s.table = Table::default();
                s.table.method = c.method().to_string();
                s.mc.rubbers.clear();
            }
            s.table.field.clear();
            if c.comparison == Comparison::File && s.table.method == "Pairs" {
                for (b, r) in &records {
                    s.table.field.insert(*b, vec![r.ns_score]);
                }
            }
            s.rooms.session.clear();
            s.scored = None;
            s.scores.view = if s.table.method == "Pairs" { 1 } else { 0 };
            s.scores.sel = None;
            s.scores.note = note.clone();
            let first = if c.source == Source::DealNumber { c.start_number } else { 1 };
            s.board_no = first - 1;
            s.mc.choices = c.clone();
            s.mc.end_open = false;
            s.mc.session = Some(Session { choices: c, total, played: 0, deals, pos: first_pos, records, first });
            s.note.status = format!("{}{} started.", note, s.mc.session.as_ref().unwrap().name());
        }
        Ok(())
    }

    pub fn open_match_end(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            s.mc.end_open = true;
            s.mc.dialog = None;
        }
        self.show();
    }

    pub fn me_close(&self) {
        self.shared.lock().unwrap().mc.end_open = false;
        self.show();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    pub fn me_scores(&self) {
        self.shared.lock().unwrap().mc.end_open = false;
        self.open_scores();
    }

    pub fn me_control(&self) {
        self.shared.lock().unwrap().mc.end_open = false;
        self.open_match_control();
    }

    pub fn me_new(&self) {
        let c = {
            let mut s = self.shared.lock().unwrap();
            let Some(sess) = s.mc.session.as_ref() else { return };
            let mut c = sess.choices.clone();
            if c.source == Source::DealNumber {
                c.start_number = sess.first + sess.played as i64;
            }
            c.file_index = 1;
            s.mc.end_open = false;
            c
        };
        if let Err(e) = self.match_apply(c) {
            self.shared.lock().unwrap().note.status = e;
            self.show();
        }
    }

    pub fn open_rubber(&self) {
        let text = self.shared.lock().unwrap().mc.rubbers.card_text();
        if let Some(w) = self.win.upgrade() {
            w.set_overlay_title("Rubber bridge scorecard".into());
            w.set_overlay_text(biq_core::bidding_systems::display_text(&text).into());
            w.set_overlay_mono(true);
            w.set_overlay_open(true);
        }
    }

    pub fn closed_later(&self) {
        self.rooms_launch(false, true);
        self.show();
    }
}

pub fn push(w: &MainWindow, s: &State) {
    match s.mc.dialog.as_ref() {
        Some(d) => {
            let c = &d.draft;
            let is_file = c.is_file();
            w.set_mc_source(c.source.idx());
            w.set_mc_scoring(match c.scoring {
                Scoring::Rubber => 0,
                Scoring::Imp => 1,
                Scoring::Mp => 2,
            });
            w.set_mc_comp(match c.comparison {
                Comparison::Closed => 0,
                Comparison::File => 1,
                Comparison::None => 2,
            });
            w.set_mc_keep(c.keep_table);
            w.set_mc_file(c.file.as_str().into());
            w.set_mc_file_info(d.info.as_str().into());
            w.set_mc_note(d.note.as_str().into());
            w.set_mc_en_start(c.source == Source::DealNumber);
            w.set_mc_en_file(is_file);
            let forced_none = c.source == Source::UserEntered || c.scoring == Scoring::Rubber;
            w.set_mc_en_closed(!forced_none);
            w.set_mc_en_fileres(is_file && !forced_none);
            w.set_mc_en_boards(c.comparison == Comparison::Closed && !is_file);
            w.set_mc_en_user(true);
            if d.push_text {
                w.set_mc_start(c.start_number.to_string().into());
                w.set_mc_index(c.file_index.to_string().into());
                w.set_mc_boards(c.num_boards.to_string().into());
            }
            w.set_mc_open(true);
        }
        None => w.set_mc_open(false),
    }
    if s.mc.end_open {
        let (title, text) = s.match_text();
        w.set_me_title(title.into());
        w.set_me_text(text.into());
        w.set_me_can_new(s.mc.session.is_some());
        let table = s.table.method != "Rubber" && !s.table.groups().is_empty();
        w.set_me_table(table);
        if table {
            let view = if s.table.method == "Pairs" { scoretab::View::Mp } else { scoretab::View::Imp };
            let m = if s.table.method == "Pairs" { "MP" } else { "IMP" };
            let heads = ["Open Contract", "Open N/S", m, "Board", "Closed Contract", "Closed N/S", m];
            w.set_me_heads(ModelRc::new(VecModel::from(heads.iter().map(|h| (*h).into()).collect::<Vec<slint::SharedString>>())));
            let rows: Vec<crate::SRow> = scores::cells(&s.table, view).into_iter().map(|(c, sg, both)| scores::row_vm(c, sg, false, both)).collect();
            w.set_me_rows(ModelRc::new(VecModel::from(rows)));
            let name = |i: usize, d: &str| if s.table.names[i].trim().is_empty() { d.to_string() } else { s.table.names[i].clone() };
            w.set_me_ns(name(4, "N/S Team").into());
            w.set_me_ew(name(5, "E/W Team").into());
            let total = s.table.ns_imps_total();
            w.set_me_score(if s.table.method == "Pairs" { format!("Matchpoints: {:.1}", s.table.ns_mp_total()) } else { format!("IMPs: {} - {}", total.max(0), (-total).max(0)) }.into());
        }
        w.set_me_open(true);
    } else {
        w.set_me_open(false);
    }
    if let Some(sess) = s.mc.session.as_ref() {
        if let (Some(g), Some(total)) = (s.game.as_ref(), sess.total) {
            w.set_deal_text(format!("Deal #{}  -  board {} of {}", g.board.board_number, sess.played.min(total), total).into());
        }
        if s.mc_over() && s.net.is_none() {
            w.set_next_deal_text("Match result".into());
        }
    }
}

pub fn guard_new_deal(ctl: &Ctl) -> bool {
    let (over, wait) = {
        let s = ctl.shared.lock().unwrap();
        (s.mc_over(), s.mc_last_unfinished())
    };
    if over {
        ctl.open_match_end();
        return true;
    }
    let typed = {
        let s = ctl.shared.lock().unwrap();
        s.net.is_none() && s.mc.entered.is_none() && s.mc.session.as_ref().is_some_and(|m| m.choices.source == Source::UserEntered)
    };
    if typed {
        ctl.open_deal_entry();
        return true;
    }
    if wait {
        ctl.shared.lock().unwrap().note.status = "Finish the last board of the match first.".into();
        ctl.show();
        return true;
    }
    false
}

pub fn settings_file() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from);
    let base = match std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        Some(x) => PathBuf::from(x),
        None => home?.join(".config"),
    };
    Some(base.join("sgw").join("bridge.toml"))
}

impl Choices {
    pub fn to_toml(&self) -> String {
        let esc = |t: &str| t.replace('\\', "\\\\").replace('"', "\\\"");
        format!(
            "[match]\nsource = \"{}\"\nstart_number = {}\nfile = \"{}\"\nfile_index = {}\nnum_boards = {}\nscoring = \"{}\"\nkeep_table = {}\ncomparison = \"{}\"\n",
            ["number", "file", "table", "user"][self.source.idx() as usize],
            self.start_number,
            esc(&self.file),
            self.file_index,
            self.num_boards,
            ["rubber", "imp", "mp"][match self.scoring {
                Scoring::Rubber => 0,
                Scoring::Imp => 1,
                Scoring::Mp => 2,
            }],
            self.keep_table,
            ["closed", "file", "none"][match self.comparison {
                Comparison::Closed => 0,
                Comparison::File => 1,
                Comparison::None => 2,
            }],
        )
    }

    pub fn apply_toml(&mut self, text: &str) -> bool {
        let mut any = false;
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            let s = v.trim_matches('"').replace("\\\"", "\"").replace("\\\\", "\\");
            let before = any;
            match k {
                "source" => match s.as_str() {
                    "number" => self.source = Source::DealNumber,
                    "file" => self.source = Source::DealFile,
                    "table" => self.source = Source::ScoreTable,
                    "user" => self.source = Source::UserEntered,
                    _ => any = before,
                },
                "start_number" => match v.parse::<i64>() {
                    Ok(n) if n >= 1 => self.start_number = n,
                    _ => any = before,
                },
                "file" => self.file = s,
                "file_index" => match v.parse::<usize>() {
                    Ok(n) if n >= 1 => self.file_index = n,
                    _ => any = before,
                },
                "num_boards" => match v.parse::<usize>() {
                    Ok(n) if n >= 1 => self.num_boards = n,
                    _ => any = before,
                },
                "scoring" => match s.as_str() {
                    "rubber" => self.scoring = Scoring::Rubber,
                    "imp" => self.scoring = Scoring::Imp,
                    "mp" => self.scoring = Scoring::Mp,
                    _ => any = before,
                },
                "keep_table" => self.keep_table = v == "true",
                "comparison" => match s.as_str() {
                    "closed" => self.comparison = Comparison::Closed,
                    "file" => self.comparison = Comparison::File,
                    "none" => self.comparison = Comparison::None,
                    _ => any = before,
                },
                _ => any = before,
            }
            if !(k == "source" || k == "start_number" || k == "file" || k == "file_index" || k == "num_boards" || k == "scoring" || k == "keep_table" || k == "comparison") {
                continue;
            }
            any = true;
        }
        if any {
            if self.is_file() && !std::path::Path::new(&self.file).is_file() {
                self.file.clear();
                self.source = Source::DealNumber;
            }
            self.normalise();
        }
        any
    }
}

pub fn load_saved(c: &mut Choices) -> bool {
    match settings_file().and_then(|f| std::fs::read_to_string(f).ok()) {
        Some(t) => crate::prefs::read_block(&t, "match").map(|b| c.apply_toml(&b)).unwrap_or(false),
        None => false,
    }
}

pub fn save_choices(c: &Choices) {
    crate::prefs::write_block("match", &c.to_toml());
}

pub fn load_cfg(env: &Result<Env, String>) -> (Choices, String) {
    if let Ok(e) = env {
        if let Some(dir) = paths::find_config_dir(Some(&e.data_dir)) {
            let f = dir.join("B-MATCH.CFG");
            if let Ok(t) = std::fs::read_to_string(&f) {
                return (Choices::from_cfg(&t), f.display().to_string());
            }
        }
    }
    (Choices::default(), "built-in defaults (B-MATCH.CFG not found)".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dependencies() {
        let mut c = Choices { source: Source::DealNumber, comparison: Comparison::File, ..Default::default() };
        c.normalise();
        assert_eq!(c.comparison, Comparison::None);
        let mut c = Choices { source: Source::DealFile, comparison: Comparison::File, ..Default::default() };
        c.normalise();
        assert_eq!(c.comparison, Comparison::File);
        c.scoring = Scoring::Rubber;
        c.normalise();
        assert_eq!(c.comparison, Comparison::None);
    }

    #[test]
    fn cfg_seeds_the_dialog() {
        let c = Choices::from_cfg("general.deal_number = 7.0\ngeneral.deal_source = File\ngeneral.scoring = \"Pairs\"\ngeneral.comparison = None\n");
        assert_eq!((c.start_number, c.source, c.scoring, c.comparison), (7, Source::DealFile, Scoring::Mp, Comparison::Closed));
    }
}
