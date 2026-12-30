// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::forms::{blank, button, line, mono, radio, switch, title, Act, Layout};
use crate::u11_text as t;
use crate::{paths, Ctl, PrefRow, State};
use biq_core::game::{Game, Phase};
use biq_core::models::*;
use iq_common::palette::MenuNode;
use std::collections::BTreeMap;

pub const C_FIRST: usize = 120;
pub const C_DEALER_VUL: usize = 120;
pub const C_BOARD_NO: usize = 121;
pub const C_LOAD_NUM: usize = 122;
pub const C_CONVERT: usize = 123;
pub const C_REMARK_EDIT: usize = 124;
pub const C_REMARK_VIEW: usize = 125;
pub const C_RECORD: usize = 126;
pub const C_EXPORT: usize = 127;
pub const C_SAVE_CFG: usize = 128;
pub const C_RETRIEVE_CFG: usize = 129;
pub const C_CHECK_CFG: usize = 130;
pub const C_IMP: usize = 131;
pub const C_PROB: usize = 132;
pub const C_SCORING: usize = 133;
pub const C_HELP: usize = 134;
pub const C_ROSETTA: usize = 135;
pub const C_PAIRS: usize = 136;
pub const C_TEAMS: usize = 137;
pub const C_LAST: usize = 137;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remark {
    pub text: String,
    pub at: [bool; 4],
}

#[derive(Default)]
pub struct Store {
    pub remarks: BTreeMap<String, Remark>,
    pub loaded: bool,
    pub last_deal: String,
    pub last_stage: i32,
}

pub const AT_NAMES: [&str; 4] = ["Start of deal", "After bidding", "After lead", "End of play"];

fn remarks_file() -> std::path::PathBuf {
    paths::player_dir().join("remarks.txt")
}

fn esc_line(t: &str) -> String {
    t.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t")
}

fn unesc_line(t: &str) -> String {
    let mut out = String::new();
    let mut it = t.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn parse_remarks(text: &str) -> BTreeMap<String, Remark> {
    let mut m = BTreeMap::new();
    for l in text.lines() {
        let p: Vec<&str> = l.splitn(3, '\t').collect();
        if p.len() == 3 && p[1].len() == 4 {
            let f: Vec<bool> = p[1].chars().map(|c| c == '1').collect();
            m.insert(p[0].to_string(), Remark { text: unesc_line(p[2]), at: [f[0], f[1], f[2], f[3]] });
        }
    }
    m
}

pub fn remarks_text(m: &BTreeMap<String, Remark>) -> String {
    m.iter().map(|(k, r)| format!("{k}\t{}\t{}\n", r.at.iter().map(|b| if *b { '1' } else { '0' }).collect::<String>(), esc_line(&r.text))).collect()
}

impl Store {
    pub fn load(&mut self) {
        if !self.loaded {
            self.loaded = true;
            self.remarks = std::fs::read_to_string(remarks_file()).map(|t| parse_remarks(&t)).unwrap_or_default();
        }
    }
    fn save(&self) {
        let f = remarks_file();
        if let Some(d) = f.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(f, remarks_text(&self.remarks));
    }
}

pub fn stage_of(g: Option<&Game>) -> i32 {
    match g {
        None => -1,
        Some(g) => match g.phase {
            Phase::Bidding => 0,
            Phase::Play => {
                if g.board.tricks.is_empty() && g.board.current_trick.as_ref().map(|t| t.cards.is_empty()).unwrap_or(true) {
                    1
                } else {
                    2
                }
            }
            Phase::Done => 3,
        },
    }
}

#[derive(Clone, Debug)]
pub enum Page {
    DealerVul { dealer: Seat, vul: usize },
    BoardNo { text: String, rotate: bool },
    Remark { text: String, at: [bool; 4] },
    Convert { code: String, pbn: String, info: Vec<String> },
    SaveCfg { name: String },
    Retrieve { names: Vec<String>, sel: usize },
}

pub const VULS: [(Vulnerability, &str); 4] = [(Vulnerability::None, "None"), (Vulnerability::NS, "N-S"), (Vulnerability::EW, "E-W"), (Vulnerability::Both, "Both")];

fn wide(label: &str, text: &str, a: Act) -> (PrefRow, Act) {
    (PrefRow { kind: 9, label: label.into(), text: text.into(), ..blank() }, a)
}

pub fn layout(p: &Page, s: &State) -> Layout {
    let mut rows: Vec<(PrefRow, Act)> = vec![];
    let _ = s;
    match p {
        Page::DealerVul { dealer, vul } => {
            rows.push(title("Dealer"));
            for (i, n) in ["North", "East", "South", "West"].iter().enumerate() {
                rows.push(radio(n, *dealer as usize == i, Act::U11(0, i)));
            }
            rows.push(title("Vulnerability"));
            for (i, (_, n)) in VULS.iter().enumerate() {
                rows.push(radio(n, *vul == i, Act::U11(1, i)));
            }
            Layout { title: "Dealer and Vulnerability".into(), intro: "Change the dealer and vulnerability for the current deal. The auction is reset.".into(), btn0: "Cancel".into(), btn1: "".into(), btn2: "OK".into(), rows }
        }
        Page::BoardNo { text, rotate } => {
            rows.push(wide("Board number", text, Act::U11(3, 0)));
            rows.push(switch("Apply standard dealer/vulnerability rotation", *rotate, Act::U11(2, 0)));
            Layout {
                title: "Set Board Number".into(),
                intro: "Board number determines the default dealer and vulnerability under the standard 16-board rotation. Pick a number to relabel and re-rotate the current deal.".into(),
                btn0: "Cancel".into(),
                btn1: "".into(),
                btn2: "OK".into(),
                rows,
            }
        }
        Page::Remark { text, at } => {
            rows.push(title("Show remark at:"));
            for (i, n) in AT_NAMES.iter().enumerate() {
                rows.push(switch(n, at[i], Act::U11(4, i)));
            }
            rows.push(title("Remark text:"));
            rows.push(wide("Remark", text, Act::U11(5, 0)));
            Layout { title: "Edit Remark".into(), intro: "A remark belongs to the deal: it comes back whenever this deal is played, and it goes into Print Current Hand.".into(), btn0: "Cancel".into(), btn1: "Clear".into(), btn2: "OK".into(), rows }
        }
        Page::Convert { code, pbn, info } => {
            rows.push(wide("Hand code (base 72)", code, Act::U11(6, 0)));
            rows.push(wide("PBN deal", pbn, Act::U11(7, 0)));
            rows.push(button("Code \u{2192} PBN", true, true, Act::U11(8, 0)));
            rows.push(button("PBN \u{2192} Code", true, true, Act::U11(8, 1)));
            rows.push(title("Deal Information"));
            if info.is_empty() {
                rows.push(line("No deal loaded"));
            }
            for l in info {
                rows.push(mono(l));
            }
            rows.push(button("Load into table", false, !info.is_empty(), Act::U11(8, 2)));
            Layout {
                title: "Convert Hand Code / PBN".into(),
                intro: "Convert between compact hand codes and PBN deal notation. Hand codes use base-72 encoding of the Pavlicek deal number (older base-62 and hex codes are read too).".into(),
                btn0: "".into(),
                btn1: "".into(),
                btn2: "Close".into(),
                rows,
            }
        }
        Page::SaveCfg { name } => {
            rows.push(wide("Name", name, Act::U11(9, 0)));
            rows.push(line(&format!("Saved in {}", config_dir().display())));
            Layout { title: "Save Configuration".into(), intro: "Keep the settings as they are now (Preferences, Match control, the deal filter) under a name, to retrieve later.".into(), btn0: "Cancel".into(), btn1: "".into(), btn2: "Save".into(), rows }
        }
        Page::Retrieve { names, sel } => {
            if names.is_empty() {
                rows.push(line("No saved configuration yet: use File > Save configuration first."));
            }
            for (i, n) in names.iter().enumerate() {
                rows.push(radio(n, *sel == i, Act::U11(10, i)));
            }
            Layout { title: "Retrieve Configuration".into(), intro: "Pick a saved configuration. Its settings replace the current ones; a change of bidding system applies from the next call.".into(), btn0: "Cancel".into(), btn1: "".into(), btn2: "Retrieve".into(), rows }
        }
    }
}

pub fn config_dir() -> std::path::PathBuf {
    paths::player_dir().join("Configurations")
}

pub fn clean_name(n: &str) -> String {
    n.trim().chars().filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_').collect::<String>().trim().to_string()
}

fn quote(v: &str) -> String {
    if v == "true" || v == "false" || v.parse::<u64>().is_ok() {
        v.to_string()
    } else {
        format!("\"{}\"", v.replace('\\', "\\\\").replace('"', "\\\""))
    }
}

pub fn config_text(s: &State) -> String {
    let mut out = String::from("# Bridge configuration (File > Save configuration)\n\n[prefs]\n");
    for (k, v) in crate::prefs::pairs(s) {
        out.push_str(&format!("{k} = {}\n", quote(&v)));
    }
    out.push('\n');
    out.push_str(&s.mc.choices.to_toml());
    if let Some(f) = &s.fm.filter {
        out.push_str(&format!("\n[deal_filter]\n{}", f.to_toml()));
    }
    out
}

fn parse_kv(block: &str) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for line in block.lines() {
        if let Some((k, v)) = line.split_once('=') {
            m.insert(k.trim().to_string(), v.trim().trim_matches('"').replace("\\\"", "\"").replace("\\\\", "\\"));
        }
    }
    m
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout9 {
    pub width: u32,
    pub height: u32,
    pub analysis: bool,
}

pub fn layout_block(l: &Layout9) -> String {
    format!("[layout]\nwidth = {}\nheight = {}\nview = \"{}\"\n", l.width, l.height, if l.analysis { "analysis" } else { "table" })
}

pub fn parse_layout(text: &str) -> Option<Layout9> {
    let b = crate::prefs::read_block(text, "layout")?;
    let m = parse_kv(&b);
    let width: u32 = m.get("width")?.parse().ok()?;
    let height: u32 = m.get("height")?.parse().ok()?;
    if !(1000..=8000).contains(&width) || !(700..=6000).contains(&height) {
        return None;
    }
    Some(Layout9 { width, height, analysis: m.get("view").map(|v| v == "analysis").unwrap_or(false) })
}

pub fn load_layout() -> Option<Layout9> {
    let f = crate::matchctl::settings_file()?;
    parse_layout(&std::fs::read_to_string(f).ok()?)
}

impl Ctl {
    pub fn restore_layout(&self, win: &crate::MainWindow) -> Option<Layout9> {
        use slint::ComponentHandle;
        let l = load_layout()?;
        win.window().set_size(slint::LogicalSize::new(l.width as f32, l.height as f32));
        Some(l)
    }

    pub fn save_layout(&self, win: &crate::MainWindow) {
        use slint::ComponentHandle;
        let sz = win.window().size().to_logical(self.base_scale(win));
        let (analysis, keep_size) = {
            let s = self.shared.lock().unwrap();
            (s.an.open, !s.wm.is_full && s.wm.seat.is_none())
        };
        let mut l = Layout9 { width: sz.width.round() as u32, height: sz.height.round() as u32, analysis };
        if !keep_size {
            match load_layout() {
                Some(old) => (l.width, l.height) = (old.width, old.height),
                None => (l.width, l.height) = (1400, 860),
            }
        }
        if l.width >= 1000 && l.height >= 700 {
            crate::prefs::write_block("layout", &layout_block(&l));
        }
    }
}

pub fn turn_for_declarer(g: &mut Game, on: bool) {
    if on && g.partner_human && g.phase == Phase::Play && g.contract.map(|c| c.declarer) == Some(seat_partner(g.human)) {
        g.human = seat_partner(g.human);
    }
}

pub fn remark_for(original: &[Vec<Card>; 4]) -> String {
    let id = biq_core::pavlicek::deal_id(original);
    std::fs::read_to_string(remarks_file()).map(|t| parse_remarks(&t)).ok().and_then(|m| m.get(&id).map(|r| r.text.clone())).unwrap_or_default()
}

pub fn visible_seats(g: &Game, all: bool) -> [bool; 4] {
    let done = g.phase == Phase::Done;
    let playing = g.phase == Phase::Play || done;
    let exposed = g.dummy_exposed();
    let mut v = [false; 4];
    for seat in 0..4u8 {
        v[seat as usize] = if done || seat == g.human || all {
            true
        } else if !playing {
            false
        } else if Some(seat) == g.dummy() {
            exposed
        } else {
            g.human_plays(seat)
        };
    }
    v
}

pub fn rec_input(g: &Game, all: bool) -> t::RecInput {
    t::RecInput {
        dealer: g.board.dealer,
        auction: g.board.auction.clone(),
        tricks: g.board.tricks.clone(),
        current: g.board.current_trick.clone(),
        hands: [0, 1, 2, 3].map(|s| g.hand(s).to_vec()),
        visible: visible_seats(g, all),
    }
}

pub fn export_of(g: &Game) -> String {
    let hands: [Option<Hand>; 4] = [0, 1, 2, 3].map(|s| Some(Hand { cards: g.original[s].clone() }));
    t::export_html(&t::ExportInput { number: g.board.board_number, dealer: g.board.dealer, vul: g.board.vul(), hands: &hands, auction: &g.board.auction, tricks: &g.board.tricks, contract: g.board.contract, declarer_tricks: g.board.declarer_tricks })
}

pub fn cfg_view(s: &State) -> t::CfgView {
    let st = &s.settings;
    let (ns, ew) = st.side_names();
    let kind = |seat: Seat| -> String {
        let me = seat == s.human || (s.partner_human && seat == seat_partner(s.human));
        if me { "HUMAN".into() } else { "COMPUTER".into() }
    };
    let sys = |seat: Seat| if seat_is_ns(seat) { ns.clone() } else { ew.clone() };
    let mode = crate::prefs::PLAY_MODES[crate::prefs::play_mode_of(st)].to_string();
    let c = &s.mc.choices;
    t::CfgView {
        version: env!("CARGO_PKG_VERSION").to_string(),
        players: [0, 1, 2, 3].map(|x| (kind(x), sys(x))),
        strength_ns: mode.clone(),
        strength_ew: mode,
        system_ns: ns,
        system_ew: ew,
        scoring: match c.scoring {
            crate::matchctl::Scoring::Rubber => "rubber",
            crate::matchctl::Scoring::Imp => "imp",
            crate::matchctl::Scoring::Mp => "mp",
        }
        .into(),
        deal_source: match c.source {
            crate::matchctl::Source::DealNumber => "number",
            crate::matchctl::Source::DealFile => "file",
            crate::matchctl::Source::ScoreTable => "score table",
            crate::matchctl::Source::UserEntered => "user entered",
        }
        .into(),
        comparison: match c.comparison {
            crate::matchctl::Comparison::Closed => "closed room",
            crate::matchctl::Comparison::File => "file",
            crate::matchctl::Comparison::None => "none",
        }
        .into(),
        single_click: true,
        shdc: s.pf.extra.suit_order == 0,
        swap_ns: st.swap_ns_declarer,
        logging: s.pf.extra.log_enabled,
        cheating: if crate::view::all_hands() { "open hands".into() } else { "none".into() },
    }
}

impl Ctl {
    fn no_deal(&self) -> bool {
        let none = self.shared.lock().unwrap().game.is_none();
        if none {
            self.shared.lock().unwrap().note.status = "Deal a hand first.".into();
            self.show();
        }
        none
    }

    fn overlay_mono(&self, title: &str, text: &str) {
        if let Some(w) = self.win.upgrade() {
            w.set_overlay_title(title.into());
            w.set_overlay_text(biq_core::bidding_systems::display_text(&text).into());
            w.set_overlay_mono(true);
            w.set_overlay_open(true);
        }
    }

    fn overlay_rich(&self, title: &str, text: &str) {
        if let Some(w) = self.win.upgrade() {
            w.set_overlay_title(title.into());
            w.set_overlay_text("".into());
            w.set_overlay_rich(slint::ModelRc::new(slint::VecModel::from(rich_lines(&biq_core::bidding_systems::display_text(text)))));
            w.set_overlay_mono(true);
            w.set_overlay_open(true);
        }
    }

    fn u11_open(&self, p: Page) {
        {
            let mut s = self.shared.lock().unwrap();
            s.fm.note.clear();
            s.fm.active = Some(crate::forms::Form::U11(p));
        }
        self.show();
    }

    pub fn run_u11(&self, id: usize) {
        match id {
            C_DEALER_VUL => {
                if self.no_deal() {
                    return;
                }
                let p = {
                    let s = self.shared.lock().unwrap();
                    let g = s.game.as_ref().unwrap();
                    Page::DealerVul { dealer: g.board.dealer, vul: VULS.iter().position(|v| v.0 == g.board.vul()).unwrap_or(0) }
                };
                self.u11_open(p);
            }
            C_BOARD_NO => {
                if self.no_deal() {
                    return;
                }
                let n = self.shared.lock().unwrap().game.as_ref().unwrap().board.board_number;
                self.u11_open(Page::BoardNo { text: n.to_string(), rotate: true });
            }
            C_LOAD_NUM => {
                self.open_deal_entry();
                if let Some(e) = self.shared.lock().unwrap().entry.as_mut() {
                    e.title = "Load a deal by number (type the deal id, base 72)".into();
                }
                self.show();
            }
            C_CONVERT => {
                let info = vec![];
                self.u11_open(Page::Convert { code: String::new(), pbn: String::new(), info });
            }
            C_REMARK_EDIT => {
                if self.no_deal() {
                    return;
                }
                let r = {
                    let mut s = self.shared.lock().unwrap();
                    s.fm.u11.load();
                    let id = biq_core::pavlicek::deal_id(&s.game.as_ref().unwrap().original);
                    s.fm.u11.remarks.get(&id).cloned()
                };
                let r = r.unwrap_or(Remark { text: String::new(), at: [false, false, false, true] });
                self.u11_open(Page::Remark { text: r.text, at: r.at });
            }
            C_REMARK_VIEW => {
                if self.no_deal() {
                    return;
                }
                let (num, r) = {
                    let mut s = self.shared.lock().unwrap();
                    s.fm.u11.load();
                    let g = s.game.as_ref().unwrap();
                    let id = biq_core::pavlicek::deal_id(&g.original);
                    (g.board.board_number, s.fm.u11.remarks.get(&id).cloned())
                };
                match r.filter(|r| !r.text.trim().is_empty()) {
                    None => {
                        self.shared.lock().unwrap().note.status = "No remark for this deal".into();
                        self.show();
                    }
                    Some(r) => {
                        let at: Vec<&str> = (0..4).filter(|i| r.at[*i]).map(|i| AT_NAMES[i]).collect();
                        let shown = if at.is_empty() { "never by itself (View Remark only)".to_string() } else { at.join(", ") };
                        self.open_overlay(&format!("Remark \u{2014} Deal {num}"), &format!("{}\n\nShown at: {shown}", r.text));
                    }
                }
            }
            C_RECORD => {
                if self.no_deal() {
                    return;
                }
                let text = {
                    let s = self.shared.lock().unwrap();
                    t::record_text(&t::record(&rec_input(s.game.as_ref().unwrap(), crate::view::all_hands())))
                };
                self.overlay_rich("Record (current)", &text);
            }
            C_EXPORT => {
                if self.shared.lock().unwrap().game.is_none() {
                    self.open_overlay("Export HTML", "There's no deal to export yet.");
                    return;
                }
                let html = export_of(self.shared.lock().unwrap().game.as_ref().unwrap());
                let dir = paths::player_dir().join("Export");
                let _ = std::fs::create_dir_all(&dir);
                let mut n = 1;
                while dir.join(format!("export-{n:03}.html")).exists() {
                    n += 1;
                }
                let path = dir.join(format!("export-{n:03}.html"));
                match std::fs::write(&path, html) {
                    Ok(()) => self.shared.lock().unwrap().note.status = format!("Exported: {}", path.display()),
                    Err(e) => self.open_overlay("Export failed", &format!("Could not write HTML file:\n{e}")),
                }
                self.show();
            }
            C_SAVE_CFG => self.u11_open(Page::SaveCfg { name: "my-settings".into() }),
            C_RETRIEVE_CFG => {
                let mut names: Vec<String> = std::fs::read_dir(config_dir())
                    .map(|rd| rd.flatten().filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_suffix(".toml").map(String::from))).collect())
                    .unwrap_or_default();
                names.sort();
                self.u11_open(Page::Retrieve { names, sel: 0 });
            }
            C_CHECK_CFG => {
                let text = {
                    let s = self.shared.lock().unwrap();
                    t::config_summary(&cfg_view(&s))
                };
                self.overlay_mono("Configuration Check", &text);
            }
            C_IMP => self.overlay_mono("IMP Conversion Table", &t::imp_text()),
            C_PROB => self.overlay_mono("Bridge Probabilities", &t::probabilities_text()),
            C_SCORING => self.overlay_mono("Scoring Reference", &t::scoring_text()),
            C_HELP => self.open_overlay("Help", t::HELP_TEXT),
            C_ROSETTA => self.open_overlay("Bridge for Programmers", &t::rosetta_text()),
            C_PAIRS | C_TEAMS => {
                self.open_match_control();
                if let Some(d) = self.shared.lock().unwrap().mc.dialog.as_mut() {
                    d.draft.scoring = if id == C_PAIRS { crate::matchctl::Scoring::Mp } else { crate::matchctl::Scoring::Imp };
                    d.draft.normalise();
                }
                self.show();
            }
            _ => {}
        }
    }

    pub fn u11_click(&self, k: usize, i: usize) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(crate::forms::Form::U11(p)) = s.fm.active.as_mut() else { return };
            match (p, k) {
                (Page::DealerVul { dealer, .. }, 0) => *dealer = i as Seat,
                (Page::DealerVul { vul, .. }, 1) => *vul = i,
                (Page::BoardNo { rotate, .. }, 2) => *rotate = !*rotate,
                (Page::Remark { at, .. }, 4) => at[i] = !at[i],
                (Page::Retrieve { sel, .. }, 10) => *sel = i,
                _ => {}
            }
        }
        if k == 8 {
            self.convert_button(i);
            return;
        }
        self.show();
    }

    pub fn u11_edited(&self, k: usize, text: &str) {
        let mut s = self.shared.lock().unwrap();
        let Some(crate::forms::Form::U11(p)) = s.fm.active.as_mut() else { return };
        match (p, k) {
            (Page::BoardNo { text: t, .. }, 3) => *t = text.to_string(),
            (Page::Remark { text: t, .. }, 5) => *t = text.to_string(),
            (Page::Convert { code, .. }, 6) => *code = text.to_string(),
            (Page::Convert { pbn, .. }, 7) => *pbn = text.to_string(),
            (Page::SaveCfg { name }, 9) => *name = text.to_string(),
            _ => {}
        }
    }

    fn convert_button(&self, which: usize) {
        let mut load: Option<[Hand; 4]> = None;
        {
            let mut s = self.shared.lock().unwrap();
            s.fm.note.clear();
            let mut note = String::new();
            if let Some(crate::forms::Form::U11(Page::Convert { code, pbn, info })) = s.fm.active.as_mut() {
                let res = match which {
                    0 => t::code_to_hands(code),
                    1 => t::pbn_to_hands(pbn),
                    _ => Err(String::new()),
                };
                match (which, res) {
                    (0, Ok(h)) => {
                        *pbn = t::hands_to_pbn(&h);
                        *info = t::deal_info(&h).split('\n').map(String::from).collect();
                    }
                    (1, Ok(h)) => {
                        *code = t::hands_to_code(&h);
                        *info = t::deal_info(&h).split('\n').map(String::from).collect();
                    }
                    (2, _) => match t::pbn_to_hands(pbn).or_else(|_| t::code_to_hands(code)) {
                        Ok(h) => load = Some(h),
                        Err(_) => note = "Please convert a hand code or PBN first.".into(),
                    },
                    (_, Err(e)) => note = format!("Could not convert: {e}"),
                    _ => {}
                }
            }
            s.fm.note = note;
        }
        if let Some(h) = load {
            let n = {
                let mut s = self.shared.lock().unwrap();
                s.fm.active = None;
                let n = s.board_no + 1;
                let (dealer, vul) = crate::dealfile::dealer_vul(n);
                let hands: [Option<Hand>; 4] = h.map(Some);
                s.mc.entered = Some(BoardState { board_number: n, dealer, vulnerability: Some(vul), hands, ..Default::default() });
                n
            };
            let _ = n;
            if let Some(w) = self.win.upgrade() {
                w.invoke_focus_host();
            }
            self.new_deal();
            return;
        }
        self.show();
    }

    pub fn u11_btn(&self, b: i32) {
        let page = {
            let s = self.shared.lock().unwrap();
            match &s.fm.active {
                Some(crate::forms::Form::U11(p)) => p.clone(),
                _ => return,
            }
        };
        match (&page, b) {
            (_, 0) | (Page::Convert { .. }, _) => self.fm_close(),
            (Page::DealerVul { dealer, vul }, 2) => self.restart_board(None, Some(*dealer), Some(VULS[*vul].0), None),
            (Page::BoardNo { text, rotate }, 2) => match text.trim().parse::<i64>() {
                Ok(n) if (1..=9999).contains(&n) => self.set_board_number(n, *rotate),
                _ => {
                    self.shared.lock().unwrap().fm.note = "The board number is a whole number from 1 to 9999.".into();
                    self.show();
                }
            },
            (Page::Remark { .. }, 1) => {
                if let Some(crate::forms::Form::U11(Page::Remark { text, at })) = self.shared.lock().unwrap().fm.active.as_mut() {
                    text.clear();
                    *at = [false, false, false, true];
                }
                self.show();
            }
            (Page::Remark { text, at }, 2) => self.remark_ok(text.clone(), *at),
            (Page::SaveCfg { name }, 2) => self.save_config(name),
            (Page::Retrieve { names, sel }, 2) => match names.get(*sel) {
                Some(n) => self.retrieve_config(n),
                None => self.fm_close(),
            },
            _ => {}
        }
    }

    fn restart_board(&self, number: Option<i64>, dealer: Option<Seat>, vul: Option<Vulnerability>, hint: Option<String>) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(g) = s.game.clone() else { return };
            let n = number.unwrap_or(g.board.board_number);
            let d = dealer.unwrap_or(g.board.dealer);
            let v = vul.unwrap_or(g.board.vul());
            let mut board = BoardState { board_number: n, dealer: d, vulnerability: Some(v), ..Default::default() };
            for seat in 0..4 {
                board.hands[seat] = Some(Hand { cards: g.original[seat].clone() });
            }
            let mut ng = Game::from_board(board);
            ng.seat_person(s.human, s.partner_human);
            s.fm.active = None;
            if !s.rooms.running {
                s.rooms.epoch += 1;
            }
            s.reset_board();
            if let Ok(env) = s.env.clone() {
                s.settings.apply_process();
                s.settings.begin_auction(&env);
            }
            if number.is_some() {
                s.board_no = n;
            }
            s.game = Some(ng);
            s.note.hint = hint.unwrap_or_else(|| format!("Dealer {}, vul {} \u{2014} auction reset.", seat_to_char(d), v.value()));
        }
        self.show();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
        self.drive();
    }

    fn set_board_number(&self, n: i64, rotate: bool) {
        if rotate {
            let (d, v) = crate::dealfile::dealer_vul(n);
            self.restart_board(Some(n), Some(d), Some(v), Some(format!("Board {n} \u{2014} dealer {}, vul {}.", seat_to_char(d), v.value())));
        } else {
            let hint = {
                let mut s = self.shared.lock().unwrap();
                let Some(g) = s.game.as_mut() else { return };
                g.board.board_number = n;
                let h = format!("Board {n} \u{2014} dealer {}, vul {}.", seat_to_char(g.board.dealer), g.board.vul().value());
                s.board_no = n;
                s.fm.active = None;
                h
            };
            self.shared.lock().unwrap().note.hint = hint;
            self.show();
            if let Some(w) = self.win.upgrade() {
                w.invoke_focus_host();
            }
        }
    }

    fn remark_ok(&self, text: String, at: [bool; 4]) {
        {
            let mut s = self.shared.lock().unwrap();
            s.fm.u11.load();
            let Some(g) = s.game.as_ref() else { return };
            let id = biq_core::pavlicek::deal_id(&g.original);
            if text.trim().is_empty() {
                s.fm.u11.remarks.remove(&id);
            } else {
                s.fm.u11.remarks.insert(id, Remark { text, at });
            }
            s.fm.u11.save();
            s.fm.active = None;
            s.note.status = "Remark saved".into();
        }
        self.show();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    fn save_config(&self, name: &str) {
        let n = clean_name(name);
        if n.is_empty() {
            self.shared.lock().unwrap().fm.note = "Give the configuration a name (letters, digits, space, - and _).".into();
            self.show();
            return;
        }
        let text = config_text(&self.shared.lock().unwrap());
        let dir = config_dir();
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(format!("{n}.toml"));
        let msg = match std::fs::write(&path, text) {
            Ok(()) => format!("Configuration saved to {}.", path.display()),
            Err(e) => format!("Save configuration failed: {e}"),
        };
        {
            let mut s = self.shared.lock().unwrap();
            s.fm.active = None;
            s.note.status = msg;
        }
        self.show();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    fn retrieve_config(&self, name: &str) {
        let path = config_dir().join(format!("{name}.toml"));
        let Ok(text) = std::fs::read_to_string(&path) else {
            self.shared.lock().unwrap().fm.note = format!("Cannot read {}.", path.display());
            self.show();
            return;
        };
        if let Some(b) = crate::prefs::read_block(&text, "prefs") {
            let kv: Vec<(String, String)> = parse_kv(&b).into_iter().collect();
            let refs: Vec<(&str, String)> = kv.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
            self.prefs_change(&refs);
        }
        {
            let mut s = self.shared.lock().unwrap();
            if let Some(b) = crate::prefs::read_block(&text, "match") {
                let mut c = s.mc.choices.clone();
                if c.apply_toml(&b) {
                    s.mc.choices = c;
                    crate::matchctl::save_choices(&s.mc.choices);
                }
            }
            match crate::prefs::read_block(&text, "deal_filter").and_then(|b| crate::dealfilter::Filter::from_toml(&b)) {
                Some(f) => {
                    s.fm.filter = Some(f);
                    crate::dealfilter::save(s.fm.filter.as_ref());
                }
                None => {
                    s.fm.filter = None;
                    crate::dealfilter::save(None);
                }
            }
            s.fm.active = None;
            s.note.status = "Configuration retrieved. Player/system changes apply from the next deal.".into();
        }
        self.show();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    pub fn u11_remark_tick(&self) {
        let shown: Option<(i64, String)> = {
            let mut s = self.shared.lock().unwrap();
            let stage = stage_of(s.game.as_ref());
            let Some(g) = s.game.as_ref() else { return };
            let (num, id) = (g.board.board_number, biq_core::pavlicek::deal_id(&g.original));
            s.fm.u11.load();
            if s.fm.u11.last_deal != id {
                s.fm.u11.last_deal = id.clone();
                s.fm.u11.last_stage = -1;
            }
            if stage < s.fm.u11.last_stage {
                s.fm.u11.last_stage = stage;
            }
            let from = s.fm.u11.last_stage;
            s.fm.u11.last_stage = stage;
            match s.fm.u11.remarks.get(&id) {
                Some(r) if stage > from && !r.text.trim().is_empty() && (from + 1..=stage).any(|k| r.at[k as usize]) => Some((num, r.text.clone())),
                _ => None,
            }
        };
        if let Some((n, text)) = shown {
            self.open_overlay(&format!("Remark \u{2014} Deal {n}"), &text);
        }
    }
}

pub fn menu_items(s: &State) -> (Vec<MenuNode>, Vec<MenuNode>, Vec<MenuNode>, Vec<MenuNode>) {
    let item = |id: usize, text: &str, enabled: bool| {
        let mut n = MenuNode::item(id, text, "");
        n.enabled = enabled;
        n
    };
    let deal_on = s.game.is_some() && s.net.is_none();
    let own = s.env.is_ok() && s.net.is_none();
    let file = vec![
        MenuNode::sep(),
        item(C_EXPORT, "Export HTML (this hand) ...", s.game.is_some()),
        item(C_SAVE_CFG, "Save configuration ...", true),
        item(C_RETRIEVE_CFG, "Retrieve configuration ...", true),
        item(C_CHECK_CFG, "Check configuration ...", true),
    ];
    let deal = vec![
        item(C_DEALER_VUL, "Dealer and Vulnerability ...", deal_on),
        item(C_BOARD_NO, "Set Board Number ...", deal_on),
        item(C_LOAD_NUM, "Load deal by number ...", own),
        item(C_CONVERT, "Convert hand code / PBN ...", true),
        item(C_REMARK_EDIT, "Remark: Edit ...", s.game.is_some()),
        item(C_REMARK_VIEW, "Remark: View", s.game.is_some()),
        MenuNode::sep(),
        item(0, "Other ways to play:", false),
        item(C_PAIRS, "   Pairs tournament (matchpoints) ...", own),
        item(C_TEAMS, "   Teams tournament (IMPs) ...", own),
    ];
    let play = vec![MenuNode::sep(), item(C_RECORD, "Auction and Played Tricks (Record) ...", s.game.is_some())];
    let help = vec![
        item(C_HELP, "Help Contents", true),
        MenuNode::sep(),
        item(C_IMP, "IMP conversion table", true),
        item(C_PROB, "Probabilities table", true),
        item(C_SCORING, "Scoring reference", true),
        item(C_ROSETTA, "Bridge for Programmers", true),
        MenuNode::sep(),
    ];
    (file, deal, play, help)
}

pub fn suit_symbol_color(c: char) -> Option<slint::Color> {
    let s = match c {
        '\u{2660}' => SPADES,
        '\u{2665}' => HEARTS,
        '\u{2666}' => DIAMONDS,
        '\u{2663}' => CLUBS,
        _ => return None,
    };
    Some(crate::view::suit_color(s))
}

pub fn rich_lines(text: &str) -> Vec<crate::OvLine> {
    crate::suittext::ov_lines(text)
}
