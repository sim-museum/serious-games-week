// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::analysis::*;
use crate::{ARow, ASpan, AData, AHand, AHandRow, APane, Ctl, MainWindow, State};
use biq_core::bidding_systems::get_system;
use biq_core::game::Phase;
use biq_core::models::*;
use iq_common::zoom::{Pane as ZPane, Screen};
use slint::{Color, ComponentHandle, ModelRc, VecModel};

const SUIT_SYM: [&str; 4] = ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}"];

fn color(c: u32) -> Color {
    Color::from_rgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

fn aspan(s: &Sp) -> ASpan {
    ASpan {
        text: s.t.clone().into(),
        fg: color(if s.fg == 0 { INK } else { s.fg }),
        bg: color(s.bg),
        bd: color(s.bd),
        filled: s.bg != 0,
        boxed: s.bd != 0,
        bold: s.bold,
        small: s.small,
        italic: s.italic,
    }
}

fn aspans(v: &[Sp]) -> ModelRc<ASpan> {
    ModelRc::new(VecModel::from(v.iter().flat_map(crate::suittext::split_sp).map(|s| aspan(&s)).collect::<Vec<_>>()))
}

fn arow(v: &[Sp], rule: bool) -> ARow {
    ARow { spans: aspans(v), rule }
}

fn budget(px: f32, fs: f32) -> f32 {
    (px / (fs * 0.56)).max(8.0)
}

fn weight(s: &Sp) -> f32 {
    let n = s.t.chars().count() as f32;
    if s.bg != 0 || s.bd != 0 {
        n + 0.6
    } else if s.small {
        n * 0.86
    } else {
        n
    }
}

pub fn wrap(lines: &[Line], chars: f32) -> Vec<(Vec<Sp>, bool)> {
    let mut out: Vec<(Vec<Sp>, bool)> = vec![];
    for l in lines {
        if l.len() == 1 && l[0].rule {
            out.push((vec![], true));
            continue;
        }
        let mut row: Vec<Sp> = vec![];
        let mut w = 0.0f32;
        for s in l {
            let atoms: Vec<Sp> = if s.bg != 0 || s.bd != 0 {
                vec![s.clone()]
            } else {
                let mut v = vec![];
                let mut cur = String::new();
                for ch in s.t.chars() {
                    cur.push(ch);
                    if ch == ' ' || ch == '\u{3000}' {
                        v.push(Sp { t: std::mem::take(&mut cur), ..s.clone() });
                    }
                }
                if !cur.is_empty() {
                    v.push(Sp { t: cur, ..s.clone() });
                }
                v
            };
            for a in atoms {
                let aw = weight(&Sp { t: a.t.trim_end().to_string(), ..a.clone() });
                if w + aw > chars && !row.is_empty() {
                    out.push((std::mem::take(&mut row), false));
                    w = 0.0;
                }
                if row.is_empty() && a.bg == 0 && a.bd == 0 && a.t.trim().is_empty() {
                    continue;
                }
                w += weight(&a);
                row.push(a);
            }
        }
        out.push((row, false));
    }
    out
}

pub(crate) fn apane(p: &Pane, chars: f32) -> APane {
    let rows: Vec<ARow> = wrap(&p.lines, chars).iter().map(|(r, rule)| arow(r, *rule)).collect();
    APane { title: p.title.clone().into(), accent: color(p.accent), rows: ModelRc::new(VecModel::from(rows)) }
}

fn ahand(h: &HandDoc, cw: f32, fs: f32) -> AHand {
    let other_chars = budget(cw * 0.60 - 14.0, fs * 1.1);
    let rows: Vec<AHandRow> = (0..4usize)
        .map(|su| {
            let r = &h.rows[su];
            let other: Vec<ARow> = wrap(&[r.other.clone()], other_chars).iter().map(|(x, rule)| arow(x, *rule)).collect();
            AHandRow { sym: SUIT_SYM[su].into(), symcol: color(crate::suittext::dark_rgb(su)), trump: r.trump, known: aspans(&r.known), other: ModelRc::new(VecModel::from(other)) }
        })
        .collect();
    AHand { title: h.title.clone().into(), accent: color(h.accent), shape: aspans(&h.shape), rows: ModelRc::new(VecModel::from(rows)) }
}

pub fn adata(a: &Analysis, cw: f32, fs: f32, names: [&str; 4]) -> AData {
    let chars = budget(cw - 22.0, fs);
    let blank = ASpan { text: "".into(), fg: color(INK), bg: color(0), bd: color(0), filled: false, boxed: false, bold: false, small: false, italic: false };
    let mut cells = vec![];
    let mut tags = vec![];
    for s in 0..4usize {
        match &a.centre.cells[s] {
            Some((g, t)) => {
                cells.push(aspan(g));
                tags.push(t.as_ref().map(aspan).unwrap_or_else(|| blank.clone()));
            }
            None => {
                cells.push(blank.clone());
                tags.push(blank.clone());
            }
        }
    }
    AData {
        contract: apane(&a.contract, chars),
        plan: apane(&a.plan, chars),
        count: apane(&a.count, chars),
        coach: apane(&a.coach, chars),
        hands: ModelRc::new(VecModel::from(a.hands.iter().map(|h| ahand(h, cw, fs)).collect::<Vec<_>>())),
        cells: ModelRc::new(VecModel::from(cells)),
        tags: ModelRc::new(VecModel::from(tags)),
        on_lead: a.centre.on_lead.clone().into(),
        detail: names[0].into(),
        ns: names[1].into(),
        ew: names[2].into(),
        smith: names[3].into(),
        systems: a.systems.clone().into(),
    }
}

#[derive(Clone, Debug)]
pub struct An {
    pub open: bool,
    pub detail: u8,
    pub frame: usize,
}

impl An {
    pub fn new() -> An {
        let mut a = An { open: false, detail: INTERMEDIATE, frame: 0 };
        if let Some(t) = crate::matchctl::settings_file().and_then(|f| std::fs::read_to_string(f).ok()) {
            a.apply_toml(&t);
        }
        a
    }

    pub fn to_toml(&self) -> String {
        format!("[analysis]\ndetail = \"{}\"\n", DETAIL_NAMES[self.detail as usize])
    }

    pub fn apply_toml(&mut self, text: &str) {
        let mut in_table = false;
        for line in text.lines() {
            let l = line.trim();
            if l.starts_with('[') {
                in_table = l == "[analysis]";
                continue;
            }
            if !in_table {
                continue;
            }
            let Some((k, v)) = l.split_once('=') else { continue };
            let v = v.trim().trim_matches('"');
            match k.trim() {
                "detail" => {
                    if let Some(i) = DETAIL_NAMES.iter().position(|n| *n == v) {
                        self.detail = i as u8;
                    }
                }
                _ => {}
            }
        }
    }
}

impl Default for An {
    fn default() -> Self {
        An::new()
    }
}

pub fn save_table(new_table: &str) {
    crate::prefs::write_block("analysis", new_table);
}

pub struct Geo {
    pub x: f32,
    pub y: f32,
    pub cw: f32,
    pub ch: f32,
    pub gap: f32,
    pub bel: u8,
}

pub fn geo(w: &MainWindow) -> Geo {
    Geo { x: w.get_an_gx(), y: w.get_body_y() + w.get_an_gy(), cw: w.get_an_cw(), ch: w.get_an_ch(), gap: 6.0, bel: w.get_an_belief_mask() as u8 }
}

pub fn pane_rect(g: &Geo, d: u8) -> (i32, i32, i32, i32) {
    let (col, row) = iq_common::zoom::cell_of_digit(d).unwrap_or((0, 0));
    ((g.x + col as f32 * (g.cw + g.gap)) as i32, (g.y + row as f32 * (g.ch + g.gap)) as i32, g.cw as i32, g.ch as i32)
}

pub fn zoom_rect(g: &Geo, d: u8) -> (i32, i32, i32, i32) {
    pane_rect(g, d)
}

pub fn hand_digit(seat: usize) -> u8 {
    [8u8, 6, 2, 4][seat % 4]
}

pub fn seat_of_digit(d: u8) -> Option<usize> {
    [8u8, 6, 2, 4].iter().position(|x| *x == d)
}

pub fn beliefs_rect(g: &Geo, seat: usize) -> (i32, i32, i32, i32) {
    let (col, row) = match seat {
        0 => (1usize, 1usize),
        1 => (2, 2),
        2 => (1, 1),
        _ => (0, 2),
    };
    pane_rect(g, iq_common::zoom::digit_of_cell(col, row))
}

pub fn zoom_screen(s: Screen, g: &Geo) -> Screen {
    let ids = ["an1", "an2", "an3", "an4", "an5", "an6", "an7", "an8", "an9"];
    let mut s = s;
    for (i, id) in ids.iter().enumerate() {
        let (x, y, w, h) = zoom_rect(g, i as u8 + 1);
        s = s.pane(ZPane::new(id, x, y, w, h));
    }
    let cells: Vec<(u8, &str)> = ids.iter().enumerate().map(|(i, id)| (i as u8 + 1, *id)).collect();
    s.with_cells(&cells)
}

pub struct AnIn {
    pub board: BoardState,
    pub contract: Option<Contract>,
    pub declarer: Option<Seat>,
    pub dummy: Option<Seat>,
    pub visible: [bool; 4],
}

pub fn an_input(s: &State) -> Option<AnIn> {
    let g = s.game.as_ref()?;
    let done = g.phase == Phase::Done;
    let playing = g.phase == Phase::Play || done;
    let exposed = g.dummy_exposed();
    let mut visible = [false; 4];
    for seat in 0..4u8 {
        visible[seat as usize] = if done || seat == g.human {
            true
        } else if !playing {
            false
        } else if Some(seat) == g.dummy() {
            exposed
        } else {
            g.human_plays(seat)
        };
    }
    let contract = g.board.contract.or(g.contract);
    let declarer = g.declarer().or(contract.map(|c| c.declarer));
    let board = if s.net.is_some() { crate::table_aids::public_board(s, &g.board) } else { g.board.clone() };
    Some(AnIn { board, contract, declarer, dummy: declarer.map(seat_partner), visible })
}

pub fn table_carding(s: &State) -> impl Fn(Seat) -> Carding + 'static {
    let (ns, ew) = (CARDING_NAMES[s.pf.extra.carding_ns.min(CARDING_NAMES.len() - 1)], CARDING_NAMES[s.pf.extra.carding_ew.min(CARDING_NAMES.len() - 1)]);
    let (smith, biq) = (s.pf.extra.smith_echo as u8, BiqSignals { udca: s.settings.udca, signalling: s.settings.signalling });
    move |seat: Seat| carding_preset(if seat_is_ns(seat) { ns } else { ew }, biq, smith)
}

impl Ctl {
    pub fn an_push(&self, w: &MainWindow, s: &State) {
        w.set_an_open(s.an.open);
        w.set_an_frame(s.an.frame as i32);
        if !s.an.open {
            return;
        }
        let Some(i) = an_input(s) else {
            w.set_an_open(false);
            return;
        };
        let (ns_name, ew_name) = s.settings.side_names();
        let (ns, ew) = match &s.env {
            Ok(e) => (Some(get_system(&e.sys_dir, &ns_name)), Some(get_system(&e.sys_dir, &ew_name))),
            Err(_) => (None, None),
        };
        let a = render_with(&Input {
            board: &i.board,
            contract: i.contract,
            declarer: i.declarer,
            dummy: i.dummy,
            visible: i.visible,
            ns_sys: ns.as_ref(),
            ew_sys: ew.as_ref(),
            detail: s.an.detail,
            carding_ns: CARDING_NAMES[s.pf.extra.carding_ns],
            carding_ew: CARDING_NAMES[s.pf.extra.carding_ew],
            smith: s.pf.extra.smith_echo as u8,
            biq: BiqSignals { udca: s.settings.udca, signalling: s.settings.signalling },
            systems: format!("N/S: {ns_name}   E/W: {ew_name}"),
        }, &Extra { seed: Some(crate::beliefs::position_seed(&i.board)), quiz: crate::teach_ui::quiz_on(), ..Default::default() });
        let g = geo(w);
        let fs = (g.cw / 33.0).min(g.ch / 15.5).max(9.0) * w.get_an_text();
        crate::teach_ui::push(w, &a, &i.board, &i.visible, g.cw, fs);
        w.set_an(adata(&a, g.cw, fs, [DETAIL_NAMES[s.an.detail as usize], CARDING_NAMES[s.pf.extra.carding_ns], CARDING_NAMES[s.pf.extra.carding_ew], SMITH_NAMES[s.pf.extra.smith_echo]]));
    }

    pub fn an_show(&self, on: bool) {
        {
            let mut s = self.shared.lock().unwrap();
            if on && s.game.is_none() {
                return;
            }
            s.an.open = on;
            s.an.frame = 0;
            if on {
                s.rooms.compare = None;
            }
            s.zoom.restore();
        }
        if let Some(w) = self.win.upgrade() {
            w.set_zoomed(false);
        }
        self.show();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    pub fn an_toggle(&self) {
        let open = self.shared.lock().unwrap().an.open;
        self.an_show(!open);
    }

    pub fn an_step(&self, which: i32) {
        if which == 0 {
            let mut s = self.shared.lock().unwrap();
            s.an.detail = (s.an.detail + 1) % 3;
            save_table(&s.an.to_toml());
        } else {
            let (key, val) = {
                let s = self.shared.lock().unwrap();
                match which {
                    1 => ("carding_ns", crate::prefs::CARDING[(s.pf.extra.carding_ns + 1) % crate::prefs::CARDING.len()].1.to_string()),
                    2 => ("carding_ew", crate::prefs::CARDING[(s.pf.extra.carding_ew + 1) % crate::prefs::CARDING.len()].1.to_string()),
                    _ => ("smith_echo", crate::prefs::SMITH[(s.pf.extra.smith_echo + 1) % crate::prefs::SMITH.len()].to_string()),
                }
            };
            self.prefs_change(&[(key, val)]);
        }
        self.show();
    }

    pub fn an_flip(&self, win: &MainWindow, follow: Option<u8>) {
        self.an_toggle();
        if let Some(d) = follow {
            let scr = self.screen(win, false);
            let e = self.shared.lock().unwrap().zoom.zoom_digit(&scr, d);
            self.apply_zoom(win, e);
        }
    }

    pub fn an_pad(&self, w: &MainWindow, name: &str) -> bool {
        let (mut c, mut r, zoomed) = {
            let s = self.shared.lock().unwrap();
            let d = if s.an.frame == 0 { 5 } else { s.an.frame as u8 };
            let (c, r) = iq_common::zoom::cell_of_digit(d).unwrap_or((1, 1));
            (c as i32, r as i32, s.zoom.is_zoomed())
        };
        match name {
            "left" => c -= 1,
            "right" => c += 1,
            "up" => r -= 1,
            "down" => r += 1,
            "a" => {
                let d = {
                    let mut s = self.shared.lock().unwrap();
                    if s.an.frame == 0 {
                        s.an.frame = 5;
                    }
                    s.an.frame as u8
                };
                let (cc, rr) = iq_common::zoom::cell_of_digit(d).unwrap();
                let scr = self.screen(w, false);
                let e = self.shared.lock().unwrap().zoom.zoom(&scr, cc, rr);
                self.apply_zoom(w, e);
                return true;
            }
            "b" => {
                if zoomed {
                    self.shared.lock().unwrap().zoom.restore();
                    w.set_zoomed(false);
                } else {
                    self.an_show(false);
                }
                return true;
            }
            _ => return false,
        }
        let (c, r) = (c.clamp(0, 2) as usize, r.clamp(0, 2) as usize);
        let d = iq_common::zoom::digit_of_cell(c, r) as usize;
        self.shared.lock().unwrap().an.frame = d;
        if zoomed {
            let scr = self.screen(w, false);
            let e = self.shared.lock().unwrap().zoom.zoom_digit(&scr, d as u8);
            self.apply_zoom(w, e);
        }
        self.show();
        true
    }
}
