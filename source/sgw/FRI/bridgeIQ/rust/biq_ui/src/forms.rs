// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::dealfilter::{self, Filter};
use crate::{paths, Ctl, MainWindow, PrefRow, State};
use biq_core::game::Phase;
use biq_core::models::*;
use iq_common::palette::MenuNode;
use slint::{ModelRc, SharedString, VecModel};

pub const C_DEAL_FILTER: usize = 100;
pub const C_PLAYERS: usize = 101;
pub const C_PRINT: usize = 102;
pub const C_COMPETE: usize = 103;
pub const C_DEFENCE: usize = 104;
pub const C_SINGLE: usize = 105;

#[derive(Clone, Debug)]
pub struct DfState {
    pub f: Filter,
    pub on: bool,
}

#[derive(Clone, Debug)]
pub struct PlState {
    pub mode: usize,
    pub kinds: [usize; 4],
    pub visible: bool,
}

#[derive(Clone, Debug)]
pub struct PrState {
    pub o: crate::printout::PrintOpts,
}

#[derive(Clone, Debug)]
pub enum Form {
    DealFilter(DfState),
    Players(PlState),
    Print(PrState),
    Compete(crate::competeq::Quiz),
    Defence(crate::defence::Trainer),
    U10(crate::u10::Page),
    U11(crate::u11::Page),
    U13(crate::u13::Page),
    U14(crate::u14::Page),
}

pub struct Forms {
    pub active: Option<Form>,
    pub filter: Option<Filter>,
    pub note: String,
    pub single: bool,
    pub u: crate::u10::Store,
    pub u11: crate::u11::Store,
    pub u13: crate::u13::Store,
    pub u14: crate::u14::Store,
}

impl Default for Forms {
    fn default() -> Self {
        Forms { active: None, filter: dealfilter::load(), note: String::new(), single: false, u: Default::default(), u11: crate::u11::Store { last_stage: -1, ..Default::default() }, u13: Default::default(), u14: Default::default() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    None,
    DfEnable,
    DfHcp(usize),
    DfLen(bool, usize),
    DfFeature(usize),
    PlMode(usize),
    PlKind(usize),
    PlVisible,
    PrLayout(bool),
    PrOpt(usize),
    QzAnswer(usize),
    QzNext,
    DtCard(usize),
    DtRow,
    DtNext,
    U10(usize, usize),
    U11(usize, usize),
    U13(usize, usize),
    U14(usize, usize),
}

pub struct Layout {
    pub title: String,
    pub intro: String,
    pub btn0: String,
    pub btn1: String,
    pub btn2: String,
    pub rows: Vec<(PrefRow, Act)>,
}

fn opts(v: Vec<String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(v.into_iter().map(SharedString::from).collect::<Vec<_>>()))
}

pub(crate) fn blank() -> PrefRow {
    PrefRow { kind: 0, label: "".into(), on: false, options: opts(vec![]), index: 0, text: "".into(), enabled: true }
}

pub(crate) fn title(t: &str) -> (PrefRow, Act) {
    (PrefRow { label: t.into(), ..blank() }, Act::None)
}
pub(crate) fn switch(t: &str, on: bool, a: Act) -> (PrefRow, Act) {
    (PrefRow { kind: 1, label: t.into(), on, ..blank() }, a)
}
pub(crate) fn radio(t: &str, on: bool, a: Act) -> (PrefRow, Act) {
    (PrefRow { kind: 4, label: t.into(), on, ..blank() }, a)
}
pub(crate) fn boxes(t: &str, v: Vec<String>, a: Act) -> (PrefRow, Act) {
    (PrefRow { kind: 7, label: t.into(), options: opts(v), ..blank() }, a)
}
pub(crate) fn line(t: &str) -> (PrefRow, Act) {
    (PrefRow { kind: 5, label: t.into(), ..blank() }, Act::None)
}
pub(crate) fn mono(t: &str) -> (PrefRow, Act) {
    (PrefRow { kind: 5, label: t.into(), on: true, ..blank() }, Act::None)
}
pub(crate) fn button(t: &str, primary: bool, enabled: bool, a: Act) -> (PrefRow, Act) {
    (PrefRow { kind: 6, label: t.into(), on: primary, enabled, ..blank() }, a)
}

pub fn wrap(text: &str, w: usize) -> Vec<String> {
    let mut out = vec![];
    for para in text.split('\n') {
        let mut cur = String::new();
        for word in para.split_whitespace() {
            if !cur.is_empty() && cur.chars().count() + 1 + word.chars().count() > w {
                out.push(std::mem::take(&mut cur));
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
        out.push(cur);
    }
    out
}

const SUITS: &str = "♠ ♥ ♦ ♣";

pub fn layout(form: &Form, s: &State) -> Layout {
    let mut rows: Vec<(PrefRow, Act)> = vec![];
    match form {
        Form::U10(p) => return crate::u10::layout(p, s),
        Form::U11(p) => return crate::u11::layout(p, s),
        Form::U13(p) => return crate::u13::layout(p, s),
        Form::U14(p) => return crate::u14::layout(p, s),
        Form::DealFilter(d) => {
            rows.push(switch("Enable Deal Filter", d.on, Act::DfEnable));
            rows.push(title("High card points (minimum, maximum)"));
            for (i, name) in dealfilter::SEATS.iter().enumerate() {
                rows.push(boxes(name, vec![d.f.hcp[i].0.to_string(), d.f.hcp[i].1.to_string()], Act::DfHcp(i)));
            }
            for (who, v) in [("South", &d.f.south), ("North", &d.f.north)] {
                rows.push(title(&format!("{who} hand shape: length of {SUITS}")));
                for max in [false, true] {
                    let off = if max { 4 } else { 0 };
                    rows.push(boxes(&format!("{who} {}", if max { "maximum" } else { "minimum" }), (0..4).map(|k| v[off + k].to_string()).collect(), Act::DfLen(who == "South", max as usize)));
                }
            }
            rows.push(title("Special features (South's hand and the N-S total)"));
            for (i, name) in dealfilter::FEATURES.iter().enumerate() {
                rows.push(switch(name, d.f.features[i], Act::DfFeature(i)));
            }
            Layout {
                title: "Deal Filter".into(),
                intro: "New random deals are searched until one matches the filter (at most 5000 tries; then the last deal is used). Only random deals are filtered, not a deal file or a typed deal.".into(),
                btn0: "Cancel".into(),
                btn1: "Clear All".into(),
                btn2: "OK".into(),
                rows,
            }
        }
        Form::Players(p) => {
            rows.push(title("Game mode"));
            for (i, t) in ["4 Players (Human South)", "1 Player (Human South, hidden hands)", "All Computer (Auto-play)"].iter().enumerate() {
                rows.push(radio(t, p.mode == i, Act::PlMode(i)));
            }
            rows.push(title("Player settings"));
            for (i, n) in ["North (N)", "East (E)", "South (S)", "West (W)"].iter().enumerate() {
                rows.push((PrefRow { kind: 2, label: (*n).into(), options: opts(vec!["Human".into(), "Computer".into()]), index: p.kinds[i] as i32, ..blank() }, Act::PlKind(i)));
            }
            rows.push(title("Hands"));
            rows.push(switch("Show all four hands face up (Open All Hands)", p.visible, Act::PlVisible));
            Layout {
                title: "Players".into(),
                intro: "The Human seat is the one the person plays (the table turns to put it at the bottom); the computer plays the others. The seat takes effect from the next deal.".into(),
                btn0: "Cancel".into(),
                btn1: "".into(),
                btn2: "OK".into(),
                rows,
            }
        }
        Form::Print(p) => {
            rows.push(title("Card layout"));
            rows.push(radio("Diagram (N/W-E/S)", p.o.diagram, Act::PrLayout(true)));
            rows.push(radio("Compact (one line per hand)", !p.o.diagram, Act::PrLayout(false)));
            rows.push(title("Include"));
            rows.push(switch("Header (board / dealer / vulnerability)", p.o.header, Act::PrOpt(0)));
            rows.push(switch("Contract and result", p.o.contract, Act::PrOpt(1)));
            rows.push(switch("Auction", p.o.auction, Act::PrOpt(2)));
            rows.push(switch("Played tricks", p.o.tricks, Act::PrOpt(3)));
            let _ = s;
            Layout {
                title: "Print current hand".into(),
                intro: format!("Only the current deal can be printed. The page is saved in {} as HTML and as PDF: open it in any viewer and print it from there.", paths::player_dir().display()),
                btn0: "Cancel".into(),
                btn1: "Save as HTML".into(),
                btn2: "Save as PDF".into(),
                rows,
            }
        }
        Form::Compete(q) => {
            if q.pack.is_empty() {
                for l in wrap(&format!("No problems found ({}: backend.compete_quiz.make_pack, developer data that is not shipped; BIQ_TOOLS_DIR names its folder).", crate::competeq::pack_path().display()), 90) {
                    rows.push(line(&l));
                }
            } else {
                let p = &q.pack[q.idx as usize];
                for l in crate::competeq::head_lines(p) {
                    for w in wrap(&l, 90) {
                        rows.push(line(&w));
                    }
                }
                rows.push(line(""));
                if q.answered.is_none() {
                    let bid = p["bid"].as_str().unwrap_or("").to_uppercase();
                    rows.push(button(&format!("Bid {bid}"), true, true, Act::QzAnswer(0)));
                    rows.push(button("Pass", false, true, Act::QzAnswer(1)));
                } else {
                    for w in wrap(&q.result, 90) {
                        rows.push(line(&w));
                    }
                    rows.push(line(""));
                    rows.push(button("Next problem", true, true, Act::QzNext));
                }
                rows.push(line(""));
                rows.push(line(&q.score_line()));
            }
            Layout { title: "Compete or pass?".into(), intro: "Bid on over the opponents' contract, or pass and defend.".into(), btn0: "".into(), btn1: "".into(), btn2: "Close".into(), rows }
        }
        Form::Defence(t) => {
            let (head, tail) = crate::defence::lines(t);
            for l in head {
                rows.push(if l.starts_with('\u{1}') { mono(&l[1..]) } else { line(&l) });
            }
            let (labels, answered) = crate::defence::buttons(t);
            for chunk in labels.chunks(8) {
                rows.push((PrefRow { kind: 8, options: opts(chunk.to_vec()), on: !answered, enabled: !answered, ..blank() }, Act::DtRow));
            }
            if answered {
                rows.push(button("Next problem", true, true, Act::DtNext));
            }
            for l in tail {
                rows.push(line(&l));
            }
            rows.push(line(""));
            rows.push(line(&crate::defence::score_line(t)));
            Layout { title: "Defence trainer".into(), intro: "A real defensive position: pick the defender's card, then see what it cost.".into(), btn0: "".into(), btn1: "".into(), btn2: "Close".into(), rows }
        }
    }
}

fn item(id: usize, text: &str, key: &str, enabled: bool) -> MenuNode {
    let mut n = MenuNode::item(id, text, key);
    n.enabled = enabled;
    n
}

fn splice(v: &mut Vec<MenuNode>, items: Vec<MenuNode>) {
    let at = v.iter().position(|n| n.separator).unwrap_or(v.len());
    v.splice(at..at, items);
}

pub fn file_items(s: &State, file: &mut Vec<MenuNode>) {
    splice(file, vec![item(C_PRINT, "Print Current Hand ...", "Ctrl+P", s.game.is_some() && !crate::table_aids::board_on(s))]);
}

pub fn deal_items(s: &State, deal: &mut Vec<MenuNode>) {
    let mut f = item(C_DEAL_FILTER, "Deal Filter (find deals of a type) ...", "", s.env.is_ok() && s.net.is_none());
    f.checked = Some(s.fm.filter.is_some());
    let at = deal.iter().position(|n| n.id == crate::C_ENTER_DEAL).map(|i| i + 1).unwrap_or(deal.len());
    let mut single = item(C_SINGLE, "Single deal (no closed room for new boards)", "", s.env.is_ok() && s.net.is_none());
    single.checked = Some(s.fm.single);
    deal.splice(at..at, vec![single, f, item(C_PLAYERS, "Players (who plays which seat) ...", "", s.env.is_ok() && s.net.is_none())]);
    let (u_deal, _, _) = crate::u10::menu_items(s);
    let at = deal.iter().position(|n| n.id == C_PLAYERS).map(|i| i + 1).unwrap_or(deal.len());
    deal.splice(at..at, u_deal);
}

pub fn play_items(_s: &State, play: &mut Vec<MenuNode>) {
    play.push(MenuNode::sep());
    play.push(item(C_COMPETE, "Compete or Pass Quiz ...", "", true));
    play.push(item(C_DEFENCE, "Defence Trainer ...", "", true));
    let (_, _, u_play) = crate::u10::menu_items(_s);
    play.extend(u_play);
}

pub fn push(w: &MainWindow, s: &State) {
    let Some(form) = &s.fm.active else {
        w.set_fm_open(false);
        return;
    };
    let l = layout(form, s);
    w.set_fm_title(l.title.as_str().into());
    w.set_fm_intro(l.intro.as_str().into());
    w.set_fm_btn0(l.btn0.as_str().into());
    w.set_fm_btn1(l.btn1.as_str().into());
    w.set_fm_btn2(l.btn2.as_str().into());
    w.set_fm_note(s.fm.note.as_str().into());
    w.set_fm_rows(ModelRc::new(VecModel::from(l.rows.into_iter().map(|r| r.0).collect::<Vec<_>>())));
    w.set_fm_open(true);
}

fn parse(t: &str, lo: i32, hi: i32) -> Option<i32> {
    t.trim().parse::<i32>().ok().map(|v| v.clamp(lo, hi))
}

impl Ctl {
    pub fn run_form(&self, id: usize) {
        match id {
            C_SINGLE => {
                {
                    let mut s = self.shared.lock().unwrap();
                    s.fm.single = !s.fm.single;
                    s.note.hint = if s.fm.single { "Single deal: new boards are played without the closed room.".into() } else { "The closed room plays every new board again.".into() };
                }
                self.show();
            }
            C_DEAL_FILTER => {
                let f = {
                    let s = self.shared.lock().unwrap();
                    DfState { f: s.fm.filter.clone().unwrap_or_default(), on: s.fm.filter.is_some() }
                };
                self.fm_open(Form::DealFilter(f));
            }
            C_PLAYERS => {
                let st = {
                    let s = self.shared.lock().unwrap();
                    let mut kinds = [1usize; 4];
                    kinds[s.human as usize] = 0;
                    PlState { mode: 0, kinds, visible: s.pf.extra.all_hands == Some(s.epoch) }
                };
                self.fm_open(Form::Players(st));
            }
            C_PRINT => {
                if self.shared.lock().unwrap().game.is_none() {
                    self.open_overlay("Print Current Hand", "There is no deal to print yet: deal a hand or enter one first.");
                    return;
                }
                if crate::table_aids::board_on(&self.shared.lock().unwrap()) {
                    self.open_overlay("Print Current Hand", crate::table_aids::AFTER_BOARD);
                    return;
                }
                let mut o: crate::printout::PrintOpts = Default::default();
                o.remark = self.shared.lock().unwrap().game.as_ref().map(|g| !crate::u11::remark_for(&g.original).trim().is_empty()).unwrap_or(false);
                self.fm_open(Form::Print(PrState { o }));
            }
            C_COMPETE => {
                let q = crate::competeq::Quiz::new(crate::competeq::load_pack(&crate::competeq::pack_path(), None));
                self.fm_open(Form::Compete(q));
            }
            C_DEFENCE => {
                let t = crate::defence::Trainer::new(crate::defence::load_pack(&crate::defence::pack_path()));
                self.fm_open(Form::Defence(t));
            }
            _ => {}
        }
    }

    fn fm_open(&self, f: Form) {
        {
            let mut s = self.shared.lock().unwrap();
            if s.net.is_some() && matches!(f, Form::DealFilter(_) | Form::Players(_)) {
                drop(s);
                self.open_overlay("Not at a shared table", "This is offered at a table of your own, not at a table with other people.");
                return;
            }
            s.fm.note.clear();
            s.fm.active = Some(f);
        }
        self.show();
    }

    pub fn fm_close(&self) {
        self.shared.lock().unwrap().fm.active = None;
        self.show();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    fn fm_act(&self, i: usize) -> Act {
        let s = self.shared.lock().unwrap();
        match &s.fm.active {
            Some(f) => layout(f, &s).rows.get(i).map(|r| r.1).unwrap_or(Act::None),
            None => Act::None,
        }
    }

    pub fn fm_toggled(&self, i: i32) {
        if i < 1000 {
            match self.fm_act(i as usize) {
                Act::U10(k, j) => {
                    self.u10_click(k, j);
                    return;
                }
                Act::U11(k, j) => {
                    self.u11_click(k, j);
                    return;
                }
                Act::U13(k, j) => {
                    self.u13_click(k, j);
                    return;
                }
                Act::U14(k, j) => {
                    self.u14_click(k, j);
                    return;
                }
                _ => {}
            }
        }
        let a = if i >= 1000 {
            let (row, j) = (((i - 1000) / 100) as usize, ((i - 1000) % 100) as usize);
            let first = (0..row).filter(|r| self.fm_act(*r) == Act::DtRow).count();
            let _ = first;
            if self.fm_act(row) == Act::DtRow {
                let earlier = (0..row).filter(|r| self.fm_act(*r) == Act::DtRow).count();
                Act::DtCard(earlier * 8 + j)
            } else {
                Act::None
            }
        } else {
            self.fm_act(i as usize)
        };
        let mut quiz_next = false;
        {
            let mut s = self.shared.lock().unwrap();
            s.fm.note.clear();
            let epoch = s.epoch;
            let Some(form) = s.fm.active.as_mut() else { return };
            match (form, a) {
                (Form::DealFilter(d), Act::DfEnable) => d.on = !d.on,
                (Form::DealFilter(d), Act::DfFeature(k)) => d.f.features[k] = !d.f.features[k],
                (Form::Players(p), Act::PlMode(m)) => {
                    p.mode = m;
                    p.kinds = if m == 2 { [1; 4] } else { [1, 1, 0, 1] };
                    p.visible = m != 1;
                }
                (Form::Players(p), Act::PlVisible) => p.visible = !p.visible,
                (Form::Print(p), Act::PrLayout(d)) => p.o.diagram = d,
                (Form::Print(p), Act::PrOpt(k)) => match k {
                    0 => p.o.header = !p.o.header,
                    1 => p.o.contract = !p.o.contract,
                    2 => p.o.auction = !p.o.auction,
                    _ => p.o.tricks = !p.o.tricks,
                },
                (Form::Compete(q), Act::QzAnswer(k)) => q.answer(if k == 0 { "bid" } else { "pass" }),
                (Form::Compete(q), Act::QzNext) => {
                    q.next();
                    quiz_next = true;
                }
                (Form::Defence(t), Act::DtCard(k)) => {
                    let _ = epoch;
                    t.answer(k);
                }
                (Form::Defence(t), Act::DtNext) => t.next(),
                _ => {}
            }
        }
        let _ = quiz_next;
        self.show();
    }

    pub fn fm_picked(&self, i: i32, v: i32) {
        let a = self.fm_act(i as usize);
        if let Act::U10(_, j) = a {
            self.u10_pick(j, v.max(0) as usize);
            return;
        }
        if let Act::U14(k, _) = a {
            self.u14_pick(k, v.max(0) as usize);
            return;
        }
        {
            let mut s = self.shared.lock().unwrap();
            if let (Some(Form::Players(p)), Act::PlKind(k)) = (s.fm.active.as_mut(), a) {
                p.kinds[k] = v.clamp(0, 1) as usize;
            }
        }
        self.show();
    }

    pub fn fm_edited(&self, i: i32, t: &str) {
        let (row, bx) = ((i / 10) as usize, (i % 10) as usize);
        let a = self.fm_act(row);
        if a == Act::U10(6, 0) {
            self.deck_count_edited(t);
            return;
        }
        if let Act::U11(k, _) = a {
            self.u11_edited(k, t);
            return;
        }
        if let Act::U13(k, _) = a {
            self.u13_edited(k, t);
            return;
        }
        if let Act::U14(k, j) = a {
            self.u14_edited(k, j, bx, t);
            return;
        }
        let mut s = self.shared.lock().unwrap();
        if let Some(Form::DealFilter(d)) = s.fm.active.as_mut() {
            match a {
                Act::DfHcp(k) => {
                    if let Some(v) = parse(t, 0, 40) {
                        if bx == 0 {
                            d.f.hcp[k].0 = v;
                        } else {
                            d.f.hcp[k].1 = v;
                        }
                    }
                }
                Act::DfLen(south, max) => {
                    if let Some(v) = parse(t, 0, 13) {
                        let arr = if south { &mut d.f.south } else { &mut d.f.north };
                        arr[max * 4 + bx.min(3)] = v;
                    }
                }
                _ => {}
            }
        }
    }

    pub fn fm_btn(&self, b: i32) {
        let kind = {
            let s = self.shared.lock().unwrap();
            match &s.fm.active {
                Some(Form::DealFilter(_)) => 0,
                Some(Form::Players(_)) => 1,
                Some(Form::Print(_)) => 2,
                Some(Form::U10(_)) => 4,
                Some(Form::U11(_)) => 5,
                Some(Form::U13(_)) => 6,
                Some(Form::U14(_)) => 7,
                _ => 3,
            }
        };
        match (kind, b) {
            (4, _) => self.u10_btn(b),
            (5, _) => self.u11_btn(b),
            (6, _) => self.u13_btn(b),
            (7, _) => self.u14_btn(b),
            (_, 0) | (3, _) => self.fm_close(),
            (0, 1) => {
                let mut s = self.shared.lock().unwrap();
                s.fm.note.clear();
                s.fm.active = Some(Form::DealFilter(DfState { f: Filter::default(), on: false }));
                drop(s);
                self.show();
            }
            (0, 2) => self.df_ok(),
            (1, 2) => self.pl_ok(),
            (2, 1) => self.print_save(false),
            (2, 2) => self.print_save(true),
            _ => {}
        }
    }

    fn df_ok(&self) {
        let msg = {
            let mut s = self.shared.lock().unwrap();
            let Some(Form::DealFilter(d)) = s.fm.active.clone() else { return };
            let errs = if d.on { d.f.errors() } else { vec![] };
            if !errs.is_empty() {
                s.fm.note = format!("Please fix: {}", errs.join("; "));
                None
            } else {
                s.fm.filter = d.on.then(|| d.f.clone());
                dealfilter::save(s.fm.filter.as_ref());
                s.fm.active = None;
                let m = if d.on { "Deal filter active: new random deals will match it (open the dialog and disable it to clear)." } else { "Deal filter cleared." };
                s.note.hint = m.to_string();
                Some(m)
            }
        };
        self.show();
        if msg.is_some() {
            if let Some(w) = self.win.upgrade() {
                w.invoke_focus_host();
            }
        }
    }

    fn pl_ok(&self) {
        let (human, visible) = {
            let s = self.shared.lock().unwrap();
            let Some(Form::Players(p)) = s.fm.active.clone() else { return };
            (p.kinds.iter().position(|k| *k == 0).map(|x| x as Seat), p.visible)
        };
        {
            let mut s = self.shared.lock().unwrap();
            s.fm.active = None;
            let e = s.epoch;
            if visible != (s.pf.extra.all_hands == Some(e)) {
                s.pf.extra.all_hands = if visible { Some(e) } else { None };
            }
            if let Some(h) = human {
                s.human = h;
                s.note.hint = format!("{} plays {}: from the next deal.", if h == SOUTH { "The person" } else { "The person" }, seat_to_char(h));
            }
        }
        match human {
            Some(_) => {}
            None => {
                let on = self.shared.lock().unwrap().autoplay;
                if !on {
                    self.toggle_autoplay();
                }
            }
        }
        self.show();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    fn print_data(&self) -> Option<crate::printout::PrintData> {
        let s = self.shared.lock().unwrap();
        if crate::table_aids::board_on(&s) {
            return None;
        }
        let g = s.game.as_ref()?;
        let done = g.phase == Phase::Done;
        let v = if done { Some(crate::after::score_view(g, &s.after)) } else { None };
        Some(crate::printout::PrintData {
            board_no: g.board.board_number,
            dealer: g.board.dealer,
            vul: g.board.vul(),
            hands: [g.original[0].clone(), g.original[1].clone(), g.original[2].clone(), g.original[3].clone()],
            contract: if done { g.outcome.as_ref().and_then(|o| o.contract) } else { g.contract },
            result: v.as_ref().map(|v| v.result.clone()).filter(|r| r != "-").unwrap_or_default(),
            banner: v.map(|v| v.banner).unwrap_or_default(),
            auction: g.board.auction.clone(),
            tricks: g.board.tricks.clone(),
            remark: crate::u11::remark_for(&g.original),
            legacy: s.settings.legacy_colors,
        })
    }

    fn print_save(&self, pdf: bool) {
        let Some(d) = self.print_data() else { return };
        let o = {
            let s = self.shared.lock().unwrap();
            match &s.fm.active {
                Some(Form::Print(p)) => p.o,
                _ => return,
            }
        };
        let dir = paths::player_dir();
        let _ = std::fs::create_dir_all(&dir);
        let mut n = 1;
        while dir.join(format!("print-{n:03}.html")).exists() || dir.join(format!("print-{n:03}.pdf")).exists() {
            n += 1;
        }
        let path = dir.join(format!("print-{n:03}.{}", if pdf { "pdf" } else { "html" }));
        let res = if pdf { std::fs::write(&path, crate::printout::pdf(&crate::printout::plain_lines(&d, &o))) } else { std::fs::write(&path, crate::printout::html(&d, &o)) };
        let msg = match res {
            Ok(()) => format!("Saved {}", path.display()),
            Err(e) => format!("Could not save {}: {e}", path.display()),
        };
        self.shared.lock().unwrap().fm.note = msg;
        self.show();
    }
}
