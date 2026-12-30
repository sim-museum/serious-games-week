// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::annotate::{self, AiText, Dd, Facts, Room, Saved, Signal};
use crate::{after, analysis, plan, Ctl, State, ToolWindow};
use biq_core::game::Phase;
use biq_core::models::*;
use slint::ComponentHandle;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct Annot {
    pub epoch: u64,
    pub texts: Vec<AiText>,
    pub base: Option<PathBuf>,
    pub last: Option<Saved>,
    pub busy: bool,
    pub opened: Option<Option<PathBuf>>,
    pub copied: Option<Option<String>>,
    pub sync: bool,
}

impl Annot {
    fn for_board(&mut self, epoch: u64) {
        if self.epoch != epoch {
            *self = Annot { epoch, opened: self.opened.take(), copied: self.copied.take(), sync: self.sync, ..Default::default() };
        }
    }
}

pub fn folder() -> PathBuf {
    if let Some(d) = std::env::var_os("BIQ_COPY_DIR").filter(|v| !v.is_empty()) {
        return PathBuf::from(d).join("Bridge");
    }
    iq_common::files::player_dir("Bridge")
}

pub(crate) fn when_now() -> [i32; 5] {
    let [y, m, d, hh, mm, _] = iq_common::localtime::local_now();
    [y, m, d, hh, mm]
}

fn kind_of(title: &str) -> Option<&'static str> {
    if title == "AI comparison" {
        Some(annotate::LABEL_COMPARISON)
    } else if title == "AI Analysis" {
        Some(annotate::LABEL_ANALYSIS)
    } else if title == plan::PLAN_TITLE {
        Some(annotate::LABEL_PLAN)
    } else {
        None
    }
}

fn plan_text(text: &str) -> String {
    match plan::open_payload(text) {
        Some((header, p)) => format!("{header}\n\n{}", plan::plan_text(&p)),
        None => text.to_string(),
    }
}

pub fn facts_of(s: &State) -> Option<Facts> {
    let g = s.game.as_ref()?;
    if g.phase != Phase::Done {
        return None;
    }
    let (ns_sys, ew_sys) = s.settings.side_names();
    let x = s.log_extras();
    let full: Vec<Trick> = g.board.tricks.iter().filter(|t| t.cards.len() == 4).cloned().collect();
    let have_after = s.after.epoch == s.after_epoch;
    let mut open = Room {
        players: x.players.clone(),
        auction: g.board.auction.clone(),
        tricks: full,
        contract: g.contract,
        declarer_tricks: g.outcome.as_ref().map(|o| o.declarer_tricks).unwrap_or(g.board.declarer_tricks),
        ns_score: g.outcome.as_ref().map(|o| o.ns_score).unwrap_or(0),
        ns_system: ns_sys.clone(),
        ew_system: ew_sys.clone(),
        lost: if have_after { s.after.steps.as_ref().map(|st| st.lost.clone()) } else { None },
        signals: vec![],
    };
    if let Some(c) = g.contract {
        let trump = if c.suit == NOTRUMP { None } else { Some(c.suit) };
        let names = analysis::CARDING_NAMES;
        let biq = analysis::BiqSignals { udca: s.settings.udca, signalling: s.settings.signalling };
        let (ns_c, ew_c, smith) = (names[s.pf.extra.carding_ns.min(names.len() - 1)], names[s.pf.extra.carding_ew.min(names.len() - 1)], s.pf.extra.smith_echo as u8);
        let carding = move |seat: Seat| analysis::carding_preset(if seat_is_ns(seat) { ns_c } else { ew_c }, biq, smith);
        let visible = [true; 4];
        let sc = analysis::SigCtx { board: &g.board, declarer: c.declarer, trump, carding: &carding, visible: &visible };
        let reads = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| analysis::signal_reads(&sc))).unwrap_or_default();
        open.signals = reads
            .into_iter()
            .map(|r| Signal { seat: r.seat, trick: r.trick as usize + 1, card: r.card, meaning: r.meaning, honest: r.honest, expected: r.expected })
            .collect();
    }
    let closed = if s.can_compare() {
        s.rooms.closed.as_ref().map(|r| Room {
            players: ["Computer"; 4].map(String::from),
            auction: r.auction.clone(),
            tricks: r.tricks.iter().filter(|t| t.cards.len() == 4).cloned().collect(),
            contract: r.contract,
            declarer_tricks: r.declarer_tricks,
            ns_score: r.ns_score,
            ns_system: r.ns_system.clone(),
            ew_system: r.ew_system.clone(),
            lost: None,
            signals: vec![],
        })
    } else {
        None
    };
    let dd = match (&s.after.dd, have_after) {
        (Some(Ok(d)), true) => Some(Dd { table: d.table, par_score: d.par_score.clone(), par_contracts: d.par_contracts.clone() }),
        _ => None,
    };
    let texts = if s.annot.epoch == s.epoch { s.annot.texts.clone() } else { vec![] };
    Some(Facts {
        board: g.board.board_number,
        dealer: g.board.dealer,
        vul: g.board.vul(),
        hands: g.original.clone(),
        when: when_now(),
        event: annotate::PROGRAM.into(),
        scoring: "IMP".into(),
        human: g.human,
        human_name: s.me_name.clone(),
        conventions: biq_core::sgw::conventions_of(&s.settings),
        open,
        closed,
        dd,
        ai: texts,
        table_notes: s.left.notes_for(g.board.board_number),
        variations: s.vars.of(&crate::variations::key_of(g.board.board_number, &g.original)).to_vec(),
    })
}

pub fn complete(f: &mut Facts) {
    biq_core::dds::set_background_thread();
    let hands: [Option<Hand>; 4] = [0, 1, 2, 3].map(|s| Some(Hand { cards: f.hands[s].clone() }));
    let rooms: Vec<&mut Room> = std::iter::once(&mut f.open).chain(f.closed.as_mut()).collect();
    for r in rooms {
        if let (None, Some(c), false) = (&r.lost, r.contract, r.tricks.is_empty()) {
            let trump = if c.suit == NOTRUMP { None } else { Some(c.suit) };
            r.lost = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| biq_core::play::dd_cards::tricks_lost(&hands, &r.tricks, trump))).ok();
        }
    }
    if f.dd.is_none() {
        if let Ok(Ok(d)) = std::panic::catch_unwind(|| after::compute_dd(&f.hands, f.vul)) {
            f.dd = Some(Dd { table: d.table, par_score: d.par_score, par_contracts: d.par_contracts });
        }
    }
}

pub fn write(f: &Facts, base: &Path) -> Result<Saved, String> {
    write_with(f, base, None)
}

pub fn column_of(f: &Facts, cfg: Option<&iq_llm::Config>) -> crate::annotate_pdf::column::Column {
    let mut col = crate::annotate_pdf::column::Column::build(f);
    let Some(cfg) = cfg.filter(|c| c.current_backend() != iq_llm::Backend::None) else { return col };
    let mut cfg = cfg.clone();
    cfg.timeout_secs = cfg.timeout_secs.min(120);
    let client = iq_llm::Client::new(cfg);
    let st = client.status();
    if !st.reachable || st.chosen_model.is_none() {
        return col;
    }
    let ask = |req: &iq_llm::Request| -> Result<serde_json::Value, String> {
        let mut r = req.clone();
        r.max_retries = 1;
        client.ask_json(&r).map_err(|e| e.to_string())
    };
    let writer = client.config().current_backend().writer();
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| col.with_model(f, writer, &ask)));
    col
}

pub fn write_with(f: &Facts, base: &Path, cfg: Option<&iq_llm::Config>) -> Result<Saved, String> {
    let col = column_of(f, cfg);
    let pdf = crate::annotate_pdf::report_with(f, &col).to_bytes();
    annotate::write_all(f, base, &pdf)
}

pub fn status_line(s: &Saved) -> String {
    format!("Saved {} .pdf .sgw .bdl", s.pbn.display())
}

pub fn window_lines(s: &Saved) -> String {
    let mut v = vec!["Saved as:".to_string()];
    v.extend(s.all().iter().map(|p| format!("  {}", p.display())));
    v.push(format!("Hand string (deal code; Deal > Enter Deal reads it): {}", s.deal_code));
    v.join("\n")
}

impl Ctl {
    pub fn annot_answer(&self, title: &str, text: &str, who: iq_llm::Backend) {
        let Some(kind) = kind_of(title) else { return };
        {
            let mut s = self.shared.lock().unwrap();
            let epoch = s.epoch;
            s.annot.for_board(epoch);
            if who == iq_llm::Backend::Online {
                let made_for = if kind == annotate::LABEL_PLAN { s.plan_made_for.clone() } else { String::new() };
                let text = if kind == annotate::LABEL_PLAN { plan_text(text) } else { text.to_string() };
                s.annot.texts.push(AiText { kind: kind.into(), writer: who.writer().into(), text, made_for });
            }
            let done = s.game.as_ref().is_some_and(|g| g.phase == Phase::Done);
            if kind == annotate::LABEL_PLAN || !done {
                return;
            }
        }
        self.save_annotated(true);
    }

    pub fn annot_no_model(&self) {
        self.save_annotated(true);
    }

    pub fn save_annotated(&self, auto: bool) {
        let job = {
            let mut s = self.shared.lock().unwrap();
            let epoch = s.epoch;
            s.annot.for_board(epoch);
            if s.annot.busy {
                if !auto {
                    s.note.status = "The annotated board is being written: a moment.".into();
                }
                None
            } else {
                match facts_of(&s) {
                    Some(f) => {
                        let base = s.annot.base.clone().unwrap_or_else(|| annotate::base_in(&folder(), iq_common::localtime::local_now(), f.board));
                        s.annot.busy = true;
                        let cfg = s.ai.as_ref().map(|a| a.config().clone());
                        Some((f, base, epoch, s.annot.sync, cfg))
                    }
                    None => {
                        if !auto {
                            drop(s);
                            self.open_overlay("Save annotated PBN and PDF", "The annotated board is saved once the board is over: play it to the end first.");
                        }
                        return;
                    }
                }
            }
        };
        let Some((mut f, base, epoch, sync, cfg)) = job else {
            self.show();
            return;
        };
        if sync {
            complete(&mut f);
            let r = write_with(&f, &base, cfg.as_ref());
            self.annot_saved(epoch, base, r);
            return;
        }
        let me = self.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                complete(&mut f);
                write_with(&f, &base, cfg.as_ref())
            }))
            .unwrap_or_else(|_| Err("the annotated board could not be made".into()));
            let _ = slint::invoke_from_event_loop(move || me.annot_saved(epoch, base, r));
        });
    }

    fn annot_saved(&self, epoch: u64, base: PathBuf, r: Result<Saved, String>) {
        {
            let mut s = self.shared.lock().unwrap();
            if s.annot.epoch == epoch {
                s.annot.busy = false;
            }
            match &r {
                Ok(saved) => {
                    s.note.status = status_line(saved);
                    if s.annot.epoch == epoch {
                        s.annot.base = Some(base);
                        s.annot.last = Some(saved.clone());
                    }
                }
                Err(e) => s.note.status = format!("The annotated board could not be saved in {}: {e}", folder().display()),
            }
        }
        if let (Ok(saved), Some(w)) = (&r, crate::toolwin::window(crate::toolwin::ANALYSIS)) {
            w.set_saved_text(window_lines(saved).into());
        }
        self.show();
    }

    pub fn annot_window(&self, w: &ToolWindow) {
        let saved = {
            let s = self.shared.lock().unwrap();
            if s.annot.epoch == s.epoch { s.annot.last.clone() } else { None }
        };
        w.set_can_save(true);
        w.set_saved_text(saved.as_ref().map(window_lines).unwrap_or_default().into());
        let me = self.clone();
        w.on_save_annotation(move || me.save_annotated(false));
        let me = self.clone();
        w.on_open_folder(move || me.annot_open_folder());
        let me = self.clone();
        let ww = w.as_weak();
        w.on_copy_hand(move || {
            if let Some(w) = ww.upgrade() {
                me.annot_copy(Some(&w));
            }
        });
    }

    pub fn annot_open_folder(&self) {
        let dir = {
            let mut s = self.shared.lock().unwrap();
            let dir = s.annot.last.as_ref().map(|l| l.folder()).unwrap_or_else(folder);
            if let Some(o) = s.annot.opened.as_mut() {
                *o = Some(dir);
                return;
            }
            dir
        };
        let cmd = if cfg!(target_os = "macos") {
            "open"
        } else if cfg!(target_os = "windows") {
            "explorer"
        } else {
            "xdg-open"
        };
        let msg = match std::process::Command::new(cmd).arg(&dir).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn() {
            Ok(mut child) => {
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                format!("Opened {}", dir.display())
            }
            Err(e) => format!("The annotated boards are in {} (the file manager could not be started: {e})", dir.display()),
        };
        self.shared.lock().unwrap().note.status = msg;
        self.show();
    }

    pub fn annot_copy(&self, tool: Option<&ToolWindow>) {
        let code = {
            let mut s = self.shared.lock().unwrap();
            let code = s.annot.last.as_ref().map(|l| l.deal_code.clone());
            if let Some(c) = s.annot.copied.as_mut() {
                *c = code;
                return;
            }
            code
        };
        let Some(code) = code else { return };
        match tool {
            Some(w) => w.invoke_copy_text(code.clone().into()),
            None => {
                if let Some(w) = self.win.upgrade() {
                    w.invoke_annot_copy_text(code.clone().into());
                }
            }
        }
        self.shared.lock().unwrap().note.status = format!("Copied the hand string (deal code) {code}: Deal > Enter Deal reads it.");
        self.show();
    }
}

pub fn push(w: &crate::MainWindow, s: &State) {
    let on = s.annot.epoch == s.epoch && s.annot.last.is_some();
    w.set_annot_saved(on);
}

