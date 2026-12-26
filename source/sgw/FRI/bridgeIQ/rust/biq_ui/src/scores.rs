// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::scoretab::{self, Row, Table, View};
use crate::{paths, rooms, Ctl, FbPlace, FbRow, FileBrowserData, MainWindow, SRow, State};
use biq_core::game::Phase;
use biq_core::models::*;
use iq_common::files::{self, Event, FileBrowser, Mode, Outcome};
use slint::{ModelRc, VecModel};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Save,
    Export,
    Load,
    Retrieve,
    Restore,
    MatchFile,
    Extra(u8),
}

#[derive(Default)]
pub struct Ui {
    pub open: bool,
    pub view: usize,
    pub sel: Option<usize>,
    pub names_open: bool,
    pub clear_ask: bool,
    pub note: String,
    pub fb: Option<(FileBrowser, Purpose)>,
    pub recent: Vec<PathBuf>,
}

impl State {
    pub fn table_sync(&mut self) {
        let Some(g) = self.game.as_ref() else { return };
        if g.phase != Phase::Done {
            return;
        }
        let key = (self.rooms.epoch, g.board.board_number);
        let (dealer, vul) = (g.board.dealer, g.board.vul());
        let mut closed_added = match self.scored {
            Some((e, b, c)) if (e, b) == key => c,
            _ => false,
        };
        if self.scored.map(|(e, b, _)| (e, b)) != Some(key) {
            let open = rooms::run_of_game(g, "open", &self.settings);
            self.table.rows.push(Row::from_run(&open, false, dealer, vul));
            closed_added = false;
        }
        if !closed_added {
            let file_row = match self.table.rows.iter().rev().find(|r| !r.closed && r.board_number == key.1) {
                Some(o) if self.mc.session.as_ref().map(|s| s.choices.comparison == crate::matchctl::Comparison::File).unwrap_or(false) => self.file_row(o),
                _ => None,
            };
            if let Some(r) = file_row {
                self.table.rows.push(r);
                closed_added = true;
            }
        }
        if !closed_added {
            if let Some(c) = self.rooms.closed.clone().filter(|c| c.played && c.board_number == key.1 && rooms::matches_board(c, &g.board, &g.original)) {
                let crow = Row::from_run(&c, true, dealer, vul);
                self.table.rows.push(crow);
                closed_added = true;
            }
        }
        self.scored = Some((key.0, key.1, closed_added));
        self.table.recalc();
        if closed_added && self.mc.session.as_ref().map(|s| s.choices.comparison == crate::matchctl::Comparison::File).unwrap_or(false) {
            self.session_from_table();
        }
    }

    pub fn session_from_table(&mut self) {
        self.rooms.session.clear();
        for (b, o, c) in self.table.board_pairs() {
            self.rooms.session.insert(b, (o, c));
        }
    }

    pub fn scores_line(&self) -> Option<usize> {
        let n = self.table.groups().len();
        self.scores.sel.filter(|&i| i < n).or(if n == 1 { Some(0) } else { None })
    }
}

fn played(r: Option<&Row>) -> Option<&Row> {
    r.filter(|r| r.has_played_run())
}

fn row_runs(t: &Table, g: scoretab::Group) -> (Option<&Row>, Option<&Row>) {
    (g.open.map(|i| &t.rows[i]), g.closed.map(|i| &t.rows[i]))
}

fn summary_text(t: &Table, human_ns: bool) -> String {
    let n = t.groups().len();
    match t.method.as_str() {
        "Pairs" => {
            let mp = t.ns_mp_total();
            let top: f64 = t.groups().iter().filter_map(|g| g.open).map(|i| t.rows.iter().filter(|r| r.board_number == t.rows[i].board_number).count().saturating_sub(1) as f64 + t.field.get(&t.rows[i].board_number).map(|f| f.len()).unwrap_or(0) as f64).sum();
            let pct = if top > 0.0 { format!("{:.0}%", 100.0 * mp / top) } else { "-".to_string() };
            format!("Scoring: {}     Boards: {}     Matchpoints (N/S, your table): {:.1} of {:.0} ({})", t.method, n, mp, top, pct)
        }
        "Rubber" | "Chicago" => format!("Scoring: {}     Boards: {}     N/S total: {:+}     E/W total: {:+}", t.method, n, t.ns_total(), -t.ns_total()),
        _ => {
            let imps = t.ns_imps_total();
            let mine = if human_ns { imps } else { -imps };
            format!("Scoring: {}     Boards: {}     Running IMPs (N/S): {:+}     Running IMPs (E/W): {:+}     You ({}): {:+} IMPs", t.method, n, imps, -imps, if human_ns { "N/S" } else { "E/W" }, mine)
        }
    }
}

fn names_line(t: &Table) -> String {
    let labels = ["North", "East", "South", "West", "N/S team", "E/W team"];
    labels.iter().zip(&t.names).filter(|(_, n)| !n.is_empty()).map(|(l, n)| format!("{l}: {n}")).collect::<Vec<_>>().join("     ")
}

pub fn cells(t: &Table, view: View) -> Vec<([String; 7], [i32; 7], bool)> {
    let sgn = |v: i64| if v > 0 { 1 } else if v < 0 { -1 } else { 0 };
    t.groups()
        .iter()
        .map(|g| {
            let (o, c) = row_runs(t, *g);
            let mut cells: [String; 7] = Default::default();
            let mut signs = [0i32; 7];
            if let Some(o) = o {
                cells[0] = scoretab::contract_cell(o);
                cells[1] = o.ns.to_string();
                signs[1] = sgn(o.ns);
                let m = t.metric(g.open.unwrap(), view);
                cells[2] = m.text();
                signs[2] = m.sign();
            }
            cells[3] = scoretab::board_cell(o.or(c).unwrap());
            if let Some(c) = c {
                cells[4] = scoretab::contract_cell(c);
                cells[5] = c.ns.to_string();
                signs[5] = sgn(c.ns);
                let m = t.metric(g.closed.unwrap(), view);
                cells[6] = m.text();
                signs[6] = m.sign();
            }
            let both = matches!((o, c), (Some(o), Some(c)) if o.has_played_run() && c.has_played_run());
            (cells, signs, both)
        })
        .collect()
}

pub fn row_vm(c: [String; 7], s: [i32; 7], sel: bool, both: bool) -> SRow {
    SRow {
        cells: ModelRc::new(VecModel::from(c.iter().map(|x| x.as_str().into()).collect::<Vec<slint::SharedString>>())),
        signs: ModelRc::new(VecModel::from(s.to_vec())),
        sel,
        both,
    }
}

pub fn push(w: &MainWindow, s: &State) {
    let u = &s.scores;
    w.set_scores_open(u.open);
    let view = View::ALL[u.view.min(3)];
    if u.open {
        let t = &s.table;
        let (ho, hc) = view.heads();
        let heads = ["Open: Contract", "Open N/S", ho, "Board / Dlr / Vul", "Closed: Contract", "Closed N/S", hc];
        w.set_sc_heads(ModelRc::new(VecModel::from(heads.iter().map(|h| (*h).into()).collect::<Vec<slint::SharedString>>())));
        let line = s.scores_line();
        let rows: Vec<SRow> = cells(t, view).into_iter().enumerate().map(|(i, (c, sg, both))| row_vm(c, sg, u.sel == Some(i), both)).collect();
        let groups = t.groups();
        let (can_c, can_r) = match line.and_then(|i| groups.get(i)) {
            Some(g) => {
                let (o, c) = row_runs(t, *g);
                let both = matches!((o, c), (Some(o), Some(c)) if o.has_played_run() && c.has_played_run());
                (both, o.map(|r| r.has_played_run()).unwrap_or(false) || c.map(|r| r.has_played_run()).unwrap_or(false))
            }
            None => (false, false),
        };
        w.set_sc_rows(ModelRc::new(VecModel::from(rows)));
        w.set_sc_summary(summary_text(t, seat_is_ns(s.human)).into());
        w.set_sc_names_line(names_line(t).into());
        w.set_sc_view(u.view as i32);
        w.set_sc_can_compare(can_c);
        w.set_sc_can_replay(can_r);
        w.set_sc_note(u.note.as_str().into());
        w.set_sc_clear_ask(u.clear_ask);
        w.set_sc_names_open(u.names_open);
    }
    match u.fb.as_ref() {
        Some((b, _)) => {
            w.set_fb_data(iq_ui::file_browser_data!(b, FileBrowserData, FbRow, FbPlace));
            w.set_fb_open(true);
        }
        None => {
            if w.get_fb_open() {
                w.set_fb_open(false);
                w.invoke_focus_host();
            }
        }
    }
}

pub fn row_summary(r: &Row) -> String {
    let contract = r.contract.map(|c| c.to_str()).unwrap_or_else(|| "Passed out".into());
    let declarer = r.declarer.map(|d| seat_to_char(d).to_string()).unwrap_or_else(|| "-".into());
    let result = match &r.contract {
        Some(c) => {
            let d = r.tricks - c.target_tricks() as i64;
            if d > 0 {
                format!("made with {d} overtrick{}", if d > 1 { "s" } else { "" })
            } else if d == 0 {
                "made exactly".to_string()
            } else {
                format!("down {}", -d)
            }
        }
        None => String::new(),
    };
    let hands = match biq_core::pavlicek::parse_deal_number(&r.pavlicek).and_then(biq_core::pavlicek::number_to_deal) {
        Some(h) => {
            let mut t = String::new();
            for (i, hand) in h.iter().enumerate() {
                let suits: Vec<String> = [(SPADES, "\u{2660}"), (HEARTS, "\u{2665}"), (DIAMONDS, "\u{2666}"), (CLUBS, "\u{2663}")]
                    .iter()
                    .map(|(su, sym)| {
                        let mut cs: Vec<&Card> = hand.iter().filter(|c| c.suit == *su).collect();
                        cs.sort_by_key(|c| c.rank);
                        format!("{sym} {}", cs.iter().map(|c| rank_to_char(c.rank)).collect::<String>())
                    })
                    .collect();
                t += &format!("  {}: {}{}\n", seat_to_char(i as Seat), suits.join(" "), if r.declarer == Some(i as Seat) { " \u{2605}" } else { "" });
            }
            t
        }
        None => "  (the deal id cannot be read, so the hands are not shown)\n".into(),
    };
    format!(
        "Board {}\n\n{} {} {}\nN/S: {:+}    E/W: {:+}\n\n{}\nDeal ID: {}    Dealer: {}    Vulnerability: {}\nSystems: N/S {}, E/W {}\n\nThis line was read from a saved score sheet, which holds no play, so there is nothing to replay.",
        r.board_number,
        declarer,
        contract,
        result,
        r.ns,
        r.ew,
        hands,
        if r.pavlicek.is_empty() { "(none)" } else { &r.pavlicek },
        seat_to_char(r.dealer),
        r.vul.value(),
        r.ns_system,
        r.ew_system
    )
}

impl Ctl {
    pub(crate) fn scores_changed(&self) {
        self.show();
    }

    pub fn open_scores(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            s.scores.open = true;
            s.scores.clear_ask = false;
            s.scores.names_open = false;
            s.scores.note.clear();
        }
        self.scores_changed();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    pub fn close_scores(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            s.scores.open = false;
            s.scores.names_open = false;
            s.scores.clear_ask = false;
            s.scores.fb = None;
            s.rooms.compare = None;
            s.rooms.cmp = None;
        }
        self.scores_changed();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    pub fn scores_view(&self, v: usize) {
        self.shared.lock().unwrap().scores.view = v.min(3);
        self.scores_changed();
    }

    pub fn scores_cell(&self, row: usize, col: usize) {
        let open_cmp = {
            let mut s = self.shared.lock().unwrap();
            s.scores.sel = Some(row);
            s.scores.clear_ask = false;
            col == 3 && cells(&s.table, View::Imp).get(row).map(|c| c.2).unwrap_or(false)
        };
        if open_cmp {
            self.scores_compare();
        } else {
            self.scores_changed();
        }
    }

    pub fn scores_dbl(&self, row: usize, col: usize) {
        enum Act {
            Compare,
            Replay(bool),
            Text(String),
            None,
        }
        let act = {
            let mut s = self.shared.lock().unwrap();
            s.scores.sel = Some(row);
            let t = &s.table;
            let groups = t.groups();
            match groups.get(row) {
                None => Act::None,
                Some(g) => {
                    let (o, c) = row_runs(t, *g);
                    let both = matches!((o, c), (Some(o), Some(c)) if o.has_played_run() && c.has_played_run());
                    if both {
                        if col != 3 { Act::Compare } else { Act::None }
                    } else {
                        let pick = if col >= 4 && c.is_some() { c } else { o.or(c) };
                        match pick {
                            Some(r) if r.has_played_run() => Act::Replay(r.closed),
                            Some(r) => Act::Text(row_summary(r)),
                            None => Act::None,
                        }
                    }
                }
            }
        };
        match act {
            Act::Compare => self.scores_compare(),
            Act::Replay(closed) => self.scores_replay_room(Some(closed)),
            Act::Text(t) => {
                self.scores_changed();
                self.open_overlay("Review", &t);
            }
            Act::None => self.scores_changed(),
        }
    }

    pub fn scores_compare(&self) {
        let ok = {
            let mut s = self.shared.lock().unwrap();
            let Some(i) = s.scores_line() else { return };
            let groups = s.table.groups();
            let Some(g) = groups.get(i) else { return };
            let (o, c) = row_runs(&s.table, *g);
            match (o.and_then(|r| r.run.clone()), c.and_then(|r| r.run.clone()), o.map(|r| r.dealer)) {
                (Some(or), Some(cr), Some(d)) if or.played && cr.played => {
                    s.rooms.cmp = Some((or, Some(cr), d));
                    s.rooms.compare = Some(0);
                    s.rooms.compare_closed = None;
                    true
                }
                _ => false,
            }
        };
        if ok {
            self.show();
            if let Some(w) = self.win.upgrade() {
                w.invoke_focus_host();
            }
        }
    }

    pub fn scores_replay(&self) {
        self.scores_replay_room(None)
    }

    fn scores_replay_room(&self, closed: Option<bool>) {
        let ok = {
            let mut s = self.shared.lock().unwrap();
            let Some(i) = s.scores_line() else { return };
            let groups = s.table.groups();
            let Some(g) = groups.get(i) else { return };
            let (o, c) = row_runs(&s.table, *g);
            let pick = match closed {
                Some(true) => played(c).or(played(o)),
                Some(false) => played(o).or(played(c)),
                None => played(o).or(played(c)),
            };
            match pick.and_then(|r| r.run.clone().map(|run| (run, r.dealer))) {
                Some((run, d)) => {
                    s.rooms.cmp = Some((run, None, d));
                    s.rooms.compare = Some(0);
                    s.rooms.compare_closed = None;
                    true
                }
                None => false,
            }
        };
        if ok {
            self.show();
            if let Some(w) = self.win.upgrade() {
                w.invoke_focus_host();
            }
        }
    }

    pub fn scores_names(&self) {
        if let Some(w) = self.win.upgrade() {
            let s = self.shared.lock().unwrap();
            let n = &s.table.names;
            w.set_sc_n0(n[0].as_str().into());
            w.set_sc_n1(n[1].as_str().into());
            w.set_sc_n2(n[2].as_str().into());
            w.set_sc_n3(n[3].as_str().into());
            w.set_sc_n4(n[4].as_str().into());
            w.set_sc_n5(n[5].as_str().into());
        }
        self.shared.lock().unwrap().scores.names_open = true;
        self.scores_changed();
    }

    pub fn scores_names_ok(&self, names: [String; 6]) {
        {
            let mut s = self.shared.lock().unwrap();
            for (i, n) in names.iter().enumerate() {
                s.table.names[i] = n.trim().to_string();
            }
            s.scores.names_open = false;
        }
        self.scores_changed();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    pub fn scores_names_cancel(&self) {
        self.shared.lock().unwrap().scores.names_open = false;
        self.scores_changed();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    pub fn scores_clear(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            if !s.scores.clear_ask {
                s.scores.clear_ask = true;
                s.scores.note = "Press Clear again to remove every result, or any other button to keep them.".into();
            } else {
                s.scores.clear_ask = false;
                s.table.rows.clear();
                s.rooms.session.clear();
                s.scores.sel = None;
                s.scores.note = "The results are cleared.".into();
            }
        }
        self.scores_changed();
    }

    fn browser_places(recent: &[PathBuf]) -> Vec<files::Place> {
        let dir = paths::player_dir();
        files::places_with_earlier(files::home_dir().as_deref(), Some(("Bridge files", &dir)), &paths::older_match_dirs(), recent)
    }

    pub fn scores_browse(&self, purpose: Purpose) {
        if let Purpose::Extra(k) = purpose {
            {
                let mut s = self.shared.lock().unwrap();
                let (title, mode, start, exts, pl) = crate::commands_extra::browse_spec(k, &s);
                s.scores.fb = Some((FileBrowser::new(mode, title, &start, &exts, pl), purpose));
                s.scores.clear_ask = false;
            }
            self.scores_changed();
            return;
        }
        {
            let mut s = self.shared.lock().unwrap();
            let dir = paths::player_dir();
            let (title, mode, start, exts): (&str, Mode, PathBuf, &[&str]) = match purpose {
                Purpose::Save => {
                    let _ = std::fs::create_dir_all(&dir);
                    ("Save scoring table", Mode::Save, dir.join(scoretab::next_match_name(&dir)), &["qss"])
                }
                Purpose::Export => {
                    let _ = std::fs::create_dir_all(&dir);
                    ("Export to HTML", Mode::Save, dir.join("scoring-table.html"), &["html"])
                }
                Purpose::Load => ("Load scoring table", Mode::Open, s.scores.recent.first().cloned().unwrap_or(dir), &["qss"]),
                Purpose::Retrieve => ("Retrieve scoring table", Mode::Open, dir, &["qss"]),
                Purpose::Restore => ("Restore score table", Mode::Open, dir, &["qss"]),
                Purpose::Extra(_) => unreachable!("handled above"),
                Purpose::MatchFile => {
                    let (score, last) = s.mc.dialog.as_ref().map(|d| (d.draft.source == crate::matchctl::Source::ScoreTable, d.draft.file.clone())).unwrap_or((false, String::new()));
                    let start = std::path::Path::new(&last).parent().filter(|p| p.is_dir()).map(|p| p.to_path_buf()).or_else(|| s.scores.recent.first().cloned()).unwrap_or(dir);
                    if score { ("Choose a score table", Mode::Open, start, &["qss"]) } else { ("Choose a deal file", Mode::Open, start, &["sgw", "pbn", "bdl", "lin"]) }
                }
            };
            let pl = Self::browser_places(&s.scores.recent);
            s.scores.fb = Some((FileBrowser::new(mode, title, &start, exts, pl), purpose));
            s.scores.clear_ask = false;
        }
        self.scores_changed();
    }

    pub fn fb_event(&self, ev: Event) {
        let (out, purpose) = {
            let mut s = self.shared.lock().unwrap();
            let Some((b, p)) = s.scores.fb.as_mut() else { return };
            (b.handle(ev), *p)
        };
        if let Outcome::Chosen(path) = out {
            self.fb_chosen(&path, purpose);
            if matches!(purpose, Purpose::Extra(_)) {
                self.extra_after();
            }
        }
        self.scores_changed();
    }

    pub fn fb_cancel(&self) {
        self.shared.lock().unwrap().scores.fb = None;
        self.scores_changed();
    }

    fn fb_chosen(&self, path: &Path, purpose: Purpose) {
        let mut s = self.shared.lock().unwrap();
        let fail = |s: &mut State, msg: String| {
            if let Some((b, _)) = s.scores.fb.as_mut() {
                b.fail(&msg);
            }
        };
        match purpose {
            Purpose::Save | Purpose::Export => {
                let text = if purpose == Purpose::Save {
                    s.table.to_qss()
                } else {
                    scoretab::export_html(&s.table)
                };
                match write_file(path, &text) {
                    Ok(()) => {
                        s.scores.note = format!("{} {}", if purpose == Purpose::Save { "Scoring table saved to" } else { "Exported to" }, path.display());
                    }
                    Err(e) => {
                        fail(&mut s, e);
                        return;
                    }
                }
            }
            Purpose::Extra(k) => {
                if let Err(e) = crate::commands_extra::chosen(&mut s, k, path) {
                    fail(&mut s, e);
                    return;
                }
            }
            Purpose::MatchFile => {
                if let Err(e) = Ctl::mc_file_chosen(&mut s, path) {
                    fail(&mut s, e);
                    return;
                }
            }
            Purpose::Load | Purpose::Retrieve | Purpose::Restore => match read_table(path) {
                Ok(t) => {
                    let n = t.rows.len();
                    s.table = t;
                    s.session_from_table();
                    s.scores.sel = None;
                    s.scores.open = true;
                    s.scores.note = format!("Loaded {n} rows from {}", path.display());
                }
                Err(e) => {
                    fail(&mut s, e);
                    return;
                }
            },
        }
        if let Some(d) = path.parent() {
            files::remember_recent(&mut s.scores.recent, d, 6);
        }
        s.scores.fb = None;
    }

    pub fn restore_score_table(&self) {
        self.shared.lock().unwrap().scores.open = true;
        self.scores_browse(Purpose::Restore);
    }

    pub fn save_match(&self) -> Result<PathBuf, String> {
        let s = self.shared.lock().unwrap();
        let path = paths::player_dir().join("SAVED-MATCH.qss");
        write_file(&path, &s.table.to_qss()).map_err(|e| format!("Could not save the match: {e}"))?;
        Ok(path)
    }

    pub fn save_match_and_exit(&self) {
        match self.save_match() {
            Ok(_) => {
                crate::local::note_quit("Save Match + Exit");
                let _ = slint::quit_event_loop();
            }
            Err(e) => self.open_overlay("Save Match failed", &e),
        }
    }

    pub fn resume_saved_match(&self) -> bool {
        let path = paths::player_dir().join("SAVED-MATCH.qss");
        if !path.is_file() {
            return false;
        }
        match read_table(&path) {
            Ok(t) => {
                {
                    let mut s = self.shared.lock().unwrap();
                    let n = t.groups().len();
                    s.table = t;
                    s.session_from_table();
                    s.scores.note = format!("Resumed saved match ({n} board{}).", if n == 1 { "" } else { "s" });
                    s.note.status = "Resumed saved match (Save Match + Exit).".into();
                }
                if let Err(e) = std::fs::rename(&path, path.with_file_name("SAVED-MATCH.qss.restored")) {
                    eprintln!("Bridge: the saved match was resumed but could not be renamed: {e}");
                }
                self.show();
                true
            }
            Err(e) => {
                eprintln!("Bridge: saved-match restore failed: {e}");
                false
            }
        }
    }

    pub fn autosave_at_close(&self) -> Option<PathBuf> {
        let mut s = self.shared.lock().unwrap();
        if s.table.rows.is_empty() {
            return None;
        }
        let dir = paths::player_dir();
        if s.table.date.is_empty() {
            s.table.date = scoretab::today();
        }
        let path = dir.join(scoretab::next_match_name(&dir));
        match write_file(&path, &s.table.to_qss()) {
            Ok(()) => {
                println!("Match scores auto-saved to {}", path.display());
                Some(path)
            }
            Err(e) => {
                println!("Could not auto-save scores: {e}");
                None
            }
        }
    }

    pub fn scores_key(&self, esc: bool, up: bool, down: bool, enter: bool) -> bool {
        let (names, rows) = {
            let s = self.shared.lock().unwrap();
            (s.scores.names_open, s.table.groups().len())
        };
        if esc {
            if names {
                self.scores_names_cancel();
            } else {
                self.close_scores();
            }
            return true;
        }
        if names {
            return false;
        }
        if up || down {
            {
                let mut s = self.shared.lock().unwrap();
                let cur = s.scores.sel.unwrap_or(if down { usize::MAX } else { 0 });
                let next = if rows == 0 {
                    None
                } else if up {
                    Some(cur.min(rows - 1).saturating_sub(1))
                } else {
                    Some(if cur == usize::MAX { 0 } else { (cur + 1).min(rows - 1) })
                };
                s.scores.sel = next;
            }
            self.scores_changed();
            return true;
        }
        if enter {
            let row = self.shared.lock().unwrap().scores_line();
            if let Some(r) = row {
                self.scores_dbl(r, 0);
            }
            return true;
        }
        false
    }
}

fn write_file(path: &Path, text: &str) -> Result<(), String> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn read_table(path: &Path) -> Result<Table, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Could not read {}: {e}", path.display()))?;
    Table::from_qss(&String::from_utf8_lossy(&bytes)).map_err(|e| format!("{} is not a score sheet: {e}", path.display()))
}
