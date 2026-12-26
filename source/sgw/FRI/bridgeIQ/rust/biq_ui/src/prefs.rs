// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{deck, paths, view, Ctl, MainWindow, PrefRow, State, DECK};
use biq_core::bidding_systems::list_systems;
use biq_core::game::Phase;
use slint::{ModelRc, SharedString, VecModel};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Extra {
    pub bid_info: bool,
    pub hover_explain: bool,
    pub show_hcp: bool,
    pub show_len: bool,
    pub log_enabled: bool,
    pub carding_ns: usize,
    pub carding_ew: usize,
    pub smith_echo: usize,
    pub all_hands: Option<u64>,
    pub card_style: usize,
    pub suit_order: usize,
    pub highlight: bool,
    pub show_played: bool,
    pub log_format: usize,
    pub pav_numbers: bool,
    pub log_dir: String,
    pub sig_warn: bool,
}

impl Default for Extra {
    fn default() -> Self {
        Extra { bid_info: true, hover_explain: true, show_hcp: true, show_len: true, log_enabled: true, carding_ns: 0, carding_ew: 0, smith_echo: 0, all_hands: None, card_style: 0, suit_order: 0, highlight: true, show_played: true, log_format: 0, pav_numbers: true, log_dir: String::new(), sig_warn: true }
    }
}

#[derive(Default)]
pub struct Ui {
    pub open: bool,
    pub note: String,
    pub extra: Extra,
    pub baseline: BTreeMap<String, String>,
}

pub const PLAY_MODES: [&str; 4] = [
    "No-peek: the computer plays as a fair player (recommended)",
    "Monte Carlo simulation (the engine's play)",
    "The neural-net engine's play",
    "Double-dummy play (the engine's play)",
];
pub const CARDING: [(&str, &str); 5] = [
    ("As the computer plays (the convention above, Lavinthal discards)", ""),
    ("Standard", "Standard"),
    ("Upside-down (UDCA)", "Upside-down"),
    ("Std + Lavinthal", "Std + Lavinthal"),
    ("UDCA + Lavinthal", "UDCA + Lavinthal"),
];
pub const SMITH: [&str; 3] = ["Off", "Standard", "Reverse"];
pub const CARD_STYLES: [(&str, &str); 3] = [("Graphical cards", "graphical"), ("Symbol cards", "symbol"), ("Text cards", "text")];
pub const SUIT_ORDERS: [(&str, &str); 2] = [("Spades - Hearts - Diamonds - Clubs (SHDC)", "SHDC"), ("Spades - Hearts - Clubs - Diamonds (SHCD)", "SHCD")];
pub const LOG_FORMATS: [(&str, &str); 3] = [("The game's own format (.sgw) and PBN", "both"), ("The game's own format (.sgw) only", "sgw"), ("PBN (Portable Bridge Notation) only", "pbn")];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Item {
    Title(&'static str),
    NsSys,
    EwSys,
    SimBid,
    Alerts,
    BidInfo,
    Hover,
    ShowHcp,
    ShowLen,
    PlayMode,
    SimLeads,
    Signal,
    Conv,
    CardNs,
    CardEw,
    Smith,
    SigWarn,
    Legacy,
    CardStyle,
    SuitOrder,
    SwapNs,
    Highlight,
    ShowPlayed,
    Pause,
    PauseMs,
    AnalysisModel,
    Blunder,
    LogOn,
    LogFmt,
    LogDirItem,
    PavNum,
    TextSize,
    FullScreen,
    WinSize,
}

pub const ITEMS: [Item; 41] = [
    Item::Title("Window and text"),
    Item::TextSize,
    Item::FullScreen,
    Item::WinSize,
    Item::Title("Bidding"),
    Item::NsSys,
    Item::EwSys,
    Item::SimBid,
    Item::Alerts,
    Item::BidInfo,
    Item::Hover,
    Item::ShowHcp,
    Item::ShowLen,
    Item::Title("Card play (the computer)"),
    Item::PlayMode,
    Item::SimLeads,
    Item::Title("Defensive signalling"),
    Item::Signal,
    Item::Conv,
    Item::CardNs,
    Item::CardEw,
    Item::Smith,
    Item::SigWarn,
    Item::Title("Table"),
    Item::Legacy,
    Item::CardStyle,
    Item::SuitOrder,
    Item::SwapNs,
    Item::Highlight,
    Item::ShowPlayed,
    Item::Pause,
    Item::PauseMs,
    Item::Title("AI analysis"),
    Item::AnalysisModel,
    Item::Title("Teaching"),
    Item::Blunder,
    Item::Title("Game logging"),
    Item::LogOn,
    Item::LogFmt,
    Item::LogDirItem,
    Item::PavNum,
];

pub fn play_mode_of(s: &biq_core::game::Settings) -> usize {
    if s.use_nopeek {
        0
    } else if s.use_mc_play {
        1
    } else if s.use_dd_play {
        3
    } else {
        2
    }
}

fn set_play_mode(s: &mut biq_core::game::Settings, m: usize) {
    s.use_nopeek = m == 0;
    s.use_mc_play = m == 1;
    s.use_dd_play = m == 3;
}

fn b(v: bool) -> String {
    if v { "true" } else { "false" }.to_string()
}

pub fn pairs(s: &State) -> BTreeMap<String, String> {
    let st = &s.settings;
    let (ns, ew) = s.own_systems.clone().unwrap_or_else(|| st.side_names());
    let mut m = BTreeMap::new();
    m.insert("ns_system".into(), ns);
    m.insert("ew_system".into(), ew);
    m.insert("sim_bidding".into(), b(st.sim_bidding));
    m.insert("alert_marks".into(), b(st.show_alert_marks));
    m.insert("bid_info".into(), b(s.pf.extra.bid_info));
    m.insert("hover_explain".into(), b(s.pf.extra.hover_explain));
    m.insert("show_hcp".into(), b(s.pf.extra.show_hcp));
    m.insert("show_len".into(), b(s.pf.extra.show_len));
    m.insert("play_mode".into(), ["nopeek", "mc", "engine", "dd"][play_mode_of(st)].into());
    m.insert("sim_leads".into(), b(st.sim_leads));
    m.insert("signalling".into(), b(st.signalling));
    m.insert("udca".into(), b(st.udca));
    m.insert("carding_ns".into(), CARDING[s.pf.extra.carding_ns].1.into());
    m.insert("carding_ew".into(), CARDING[s.pf.extra.carding_ew].1.into());
    m.insert("smith_echo".into(), SMITH[s.pf.extra.smith_echo].into());
    m.insert("legacy_colors".into(), b(st.legacy_colors));
    m.insert("pause_ms".into(), if s.pause_enabled { s.trick_pause_ms.to_string() } else { "0".into() });
    m.insert("log_enabled".into(), b(s.pf.extra.log_enabled));
    m.insert("card_style".into(), CARD_STYLES[s.pf.extra.card_style.min(2)].1.into());
    m.insert("suit_order".into(), SUIT_ORDERS[s.pf.extra.suit_order.min(1)].1.into());
    m.insert("swap_ns".into(), b(st.swap_ns_declarer));
    m.insert("highlight".into(), b(s.pf.extra.highlight));
    m.insert("show_played".into(), b(s.pf.extra.show_played));
    m.insert("log_format".into(), LOG_FORMATS[s.pf.extra.log_format.min(2)].1.into());
    m.insert("pav_numbers".into(), b(s.pf.extra.pav_numbers));
    m.insert("log_dir".into(), s.pf.extra.log_dir.clone());
    m.insert("sig_warn".into(), b(s.pf.extra.sig_warn));
    m
}

pub fn apply_pairs(s: &mut State, kv: &BTreeMap<String, String>) {
    let flag = |v: &str| v == "true";
    let mut systems = false;
    for (k, v) in kv {
        match k.as_str() {
            "ns_system" | "ew_system" if s.own_systems.is_some() && s.net.as_ref().is_some_and(|n| !n.is_host()) => s.note.hint = "Bidding systems are set by the host.".into(),
            "ns_system" | "ew_system" => {
                if list_systems().iter().any(|n| n == v) {
                    let (ns, ew) = s.settings.side_names();
                    s.settings.prefs.ns_bidding_system = Some(ns);
                    s.settings.prefs.ew_bidding_system = Some(ew);
                    if k == "ns_system" {
                        s.settings.prefs.ns_bidding_system = Some(v.clone());
                    } else {
                        s.settings.prefs.ew_bidding_system = Some(v.clone());
                    }
                    systems = true;
                }
            }
            "sim_bidding" => s.settings.sim_bidding = flag(v),
            "alert_marks" => s.settings.show_alert_marks = flag(v),
            "bid_info" => s.pf.extra.bid_info = flag(v),
            "hover_explain" => s.pf.extra.hover_explain = flag(v),
            "show_hcp" => s.pf.extra.show_hcp = flag(v),
            "show_len" => s.pf.extra.show_len = flag(v),
            "play_mode" => {
                if let Some(i) = ["nopeek", "mc", "engine", "dd"].iter().position(|n| n == v) {
                    set_play_mode(&mut s.settings, i);
                }
            }
            "sim_leads" => s.settings.sim_leads = flag(v),
            "signalling" => s.settings.signalling = flag(v),
            "udca" if s.host_rules().is_some() => s.note.hint = "Lead and signal agreements are set by the host.".into(),
            "udca" => s.settings.udca = flag(v),
            "carding_ns" => s.pf.extra.carding_ns = CARDING.iter().position(|c| c.1 == v).unwrap_or(0),
            "carding_ew" => s.pf.extra.carding_ew = CARDING.iter().position(|c| c.1 == v).unwrap_or(0),
            "smith_echo" => s.pf.extra.smith_echo = SMITH.iter().position(|c| c == v).unwrap_or(0),
            "legacy_colors" => s.settings.legacy_colors = flag(v),
            "pause_ms" => {
                if let Ok(ms) = v.parse::<u64>() {
                    s.pause_enabled = ms > 0;
                    if ms > 0 {
                        s.trick_pause_ms = ms;
                    }
                }
            }
            "ai_analysis" => {}
            "log_enabled" => s.pf.extra.log_enabled = flag(v),
            "card_style" => s.pf.extra.card_style = CARD_STYLES.iter().position(|c| c.1 == v).unwrap_or(0),
            "suit_order" => s.pf.extra.suit_order = SUIT_ORDERS.iter().position(|c| c.1 == v).unwrap_or(0),
            "swap_ns" => s.settings.swap_ns_declarer = flag(v),
            "highlight" => s.pf.extra.highlight = flag(v),
            "show_played" => s.pf.extra.show_played = flag(v),
            "log_format" => s.pf.extra.log_format = LOG_FORMATS.iter().position(|c| c.1 == v || (v == "bdl" && c.1 == "sgw")).unwrap_or(0),
            "pav_numbers" => s.pf.extra.pav_numbers = flag(v),
            "sig_warn" => s.pf.extra.sig_warn = flag(v),
            "log_dir" => {
                if s.pf.extra.log_dir != *v {
                    s.pf.extra.log_dir = v.clone();
                    s.log = None;
                }
            }
            _ => {}
        }
    }
    s.settings.apply_process();
    crate::hover::set_options(s.pf.extra.hover_explain, s.pf.extra.show_hcp, s.pf.extra.show_len);
    view::set_legacy_colors(s.settings.legacy_colors);
    view::set_table_options(s.pf.extra.card_style, s.pf.extra.suit_order, s.pf.extra.highlight, s.pf.extra.show_played);
    if systems {
        let phase = s.game.as_ref().map(|g| g.phase);
        if let (Ok(env), Some(ph)) = (s.env.clone(), phase) {
            match ph {
                Phase::Bidding => s.settings.begin_auction(&env),
                Phase::Play => s.settings.begin_play(&env),
                Phase::Done => {}
            }
        }
        s.note.hint.clear();
    }
}

pub fn read_block(text: &str, name: &str) -> Option<String> {
    let head = format!("[{name}]");
    let mut inside = false;
    let mut found = false;
    let mut out = String::new();
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') && t.ends_with(']') {
            inside = t == head;
            found |= inside;
            continue;
        }
        if inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    found.then_some(out)
}

pub fn replace_block(text: &str, name: &str, block: &str) -> String {
    let head = format!("[{name}]");
    let mut kept: Vec<&str> = vec![];
    let mut inside = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') && t.ends_with(']') {
            inside = t == head;
        }
        if !inside {
            kept.push(line);
        }
    }
    while kept.last().is_some_and(|l| l.trim().is_empty()) {
        kept.pop();
    }
    let mut out = kept.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    if !block.is_empty() {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(block);
        if !block.ends_with('\n') {
            out.push('\n');
        }
    }
    out
}

pub fn write_block(name: &str, block: &str) {
    let Some(f) = crate::matchctl::settings_file() else { return };
    if let Some(d) = f.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let old = std::fs::read_to_string(&f).unwrap_or_default();
    let _ = std::fs::write(&f, replace_block(&old, name, block));
}

fn esc(t: &str) -> String {
    t.replace('\\', "\\\\").replace('"', "\\\"")
}

fn parse_block(block: &str) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for line in block.lines() {
        if let Some((k, v)) = line.split_once('=') {
            let v = v.trim();
            let v = v.trim_matches('"').replace("\\\"", "\"").replace("\\\\", "\\");
            m.insert(k.trim().to_string(), v);
        }
    }
    m
}

pub fn save(s: &State) {
    let mut now = pairs(s);
    if let Some(sig_warn) = s.aids_kept {
        now.insert("sig_warn".into(), b(sig_warn));
    }
    let mut block = String::new();
    for (k, v) in &now {
        if s.pf.baseline.get(k) != Some(v) {
            let quoted = !(v == "true" || v == "false" || v.parse::<u64>().is_ok());
            if quoted {
                block.push_str(&format!("{k} = \"{}\"\n", esc(v)));
            } else {
                block.push_str(&format!("{k} = {v}\n"));
            }
        }
    }
    write_block("prefs", &if block.is_empty() { String::new() } else { format!("[prefs]\n{block}") });
}

pub fn saved_pairs() -> BTreeMap<String, String> {
    let text = crate::matchctl::settings_file().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
    read_block(&text, "prefs").map(|b| parse_block(&b)).unwrap_or_default()
}

fn reload_deck(s: &State) {
    if let Ok(e) = &s.env {
        if let Some(d) = paths::find_deck_dir(Some(&e.data_dir)) {
            let legacy = s.settings.legacy_colors;
            DECK.with(|k| *k.borrow_mut() = deck::Deck::load(&d, legacy));
        }
    }
}

impl Ctl {
    pub fn prefs_init(&self) {
        let mut s = self.shared.lock().unwrap();
        s.pf.baseline = pairs(&s);
        let saved = saved_pairs();
        if !saved.is_empty() {
            apply_pairs(&mut s, &saved);
            let src = format!("{} + the changes of the last run (bridge.toml)", s.prefs_source);
            s.prefs_source = src;
        }
        reload_deck(&s);
    }

    pub fn open_prefs(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            s.pf.open = true;
            s.pf.note.clear();
        }
        self.show();
    }

    pub fn pf_close(&self) {
        self.shared.lock().unwrap().pf.open = false;
        self.show();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    pub fn prefs_change(&self, kv: &[(&str, String)]) {
        let map: BTreeMap<String, String> = kv.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
        let (legacy_before, ai_before) = {
            let s = self.shared.lock().unwrap();
            (s.settings.legacy_colors, s.settings.ai_analysis)
        };
        {
            let mut s = self.shared.lock().unwrap();
            apply_pairs(&mut s, &map);
            s.lead_prefs_changed(&map.keys().cloned().collect::<Vec<_>>());
            save(&s);
            if s.settings.legacy_colors != legacy_before {
                reload_deck(&s);
            }
        }
        let (ai_now, has_ai) = {
            let s = self.shared.lock().unwrap();
            (s.settings.ai_analysis, s.ai.is_some())
        };
        if ai_now && !ai_before && !has_ai {
            self.set_ai_config(iq_llm::Config::load());
        } else if !ai_now && ai_before {
            let mut s = self.shared.lock().unwrap();
            if let Some(r) = s.ai_run.take() {
                r.handle.cancel();
            }
            s.ai = None;
            s.ai_keep = None;
        }
        self.show();
    }

    pub fn pf_toggled(&self, i: i32) {
        let Some(item) = ITEMS.get(i as usize).copied() else { return };
        let cur = pairs(&self.shared.lock().unwrap());
        let flip = |k: &str| (k.to_string(), if cur.get(k).map(|v| v == "true").unwrap_or(false) { "false".to_string() } else { "true".to_string() });
        let (k, v) = match item {
            Item::SimBid => flip("sim_bidding"),
            Item::Alerts => flip("alert_marks"),
            Item::BidInfo => flip("bid_info"),
            Item::Hover => flip("hover_explain"),
            Item::ShowHcp => flip("show_hcp"),
            Item::ShowLen => flip("show_len"),
            Item::SimLeads => flip("sim_leads"),
            Item::Signal => flip("signalling"),
            Item::Legacy => flip("legacy_colors"),
            Item::LogOn => flip("log_enabled"),
            Item::SwapNs => flip("swap_ns"),
            Item::Highlight => flip("highlight"),
            Item::ShowPlayed => flip("show_played"),
            Item::PavNum => flip("pav_numbers"),
            Item::SigWarn => flip("sig_warn"),
            Item::FullScreen => {
                self.toggle_full();
                return;
            }
            Item::Blunder => {
                self.blunder_toggle();
                return;
            }
            Item::Pause => {
                let on = cur.get("pause_ms").map(|v| v != "0").unwrap_or(false);
                ("pause_ms".to_string(), if on { "0".into() } else { self.shared.lock().unwrap().trick_pause_ms.max(1).to_string() })
            }
            _ => return,
        };
        self.prefs_change(&[(k.as_str(), v)]);
    }

    pub fn pf_picked(&self, i: i32, v: i32) {
        let Some(item) = ITEMS.get(i as usize).copied() else { return };
        let v = v.max(0) as usize;
        let sys = || list_systems().get(v).cloned();
        match item {
            Item::NsSys => {
                if let Some(n) = sys() {
                    self.prefs_change(&[("ns_system", n)]);
                }
            }
            Item::EwSys => {
                if let Some(n) = sys() {
                    self.prefs_change(&[("ew_system", n)]);
                }
            }
            Item::PlayMode => self.prefs_change(&[("play_mode", ["nopeek", "mc", "engine", "dd"][v.min(3)].into())]),
            Item::Conv => self.prefs_change(&[("udca", (v == 1).to_string())]),
            Item::CardNs => self.prefs_change(&[("carding_ns", CARDING[v.min(4)].1.into())]),
            Item::CardEw => self.prefs_change(&[("carding_ew", CARDING[v.min(4)].1.into())]),
            Item::Smith => self.prefs_change(&[("smith_echo", SMITH[v.min(2)].into())]),
            Item::CardStyle => self.prefs_change(&[("card_style", CARD_STYLES[v.min(2)].1.into())]),
            Item::SuitOrder => self.prefs_change(&[("suit_order", SUIT_ORDERS[v.min(1)].1.into())]),
            Item::LogFmt => self.prefs_change(&[("log_format", LOG_FORMATS[v.min(2)].1.into())]),
            Item::TextSize => self.font_scale_step(if v == 0 { -1 } else { 1 }),
            Item::WinSize => self.window_size_pick(v),
            _ => {}
        }
    }

    pub fn pf_edited(&self, i: i32, text: &str) {
        if ITEMS.get(i as usize) == Some(&Item::LogDirItem) {
            self.prefs_change(&[("log_dir", text.trim().to_string())]);
            return;
        }
        if ITEMS.get(i as usize) != Some(&Item::PauseMs) {
            return;
        }
        match text.trim().parse::<u64>() {
            Ok(ms) if ms <= 10_000 => {
                self.shared.lock().unwrap().pf.note.clear();
                self.prefs_change(&[("pause_ms", ms.to_string())]);
            }
            _ => {
                self.shared.lock().unwrap().pf.note = "The pause is a whole number of milliseconds, 0 to 10000 (0 = none).".into();
                self.show();
            }
        }
    }

    pub fn pf_defaults(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            let base = s.pf.baseline.clone();
            apply_pairs(&mut s, &base);
            save(&s);
            reload_deck(&s);
        }
        self.show();
    }
}

pub fn push(w: &MainWindow, s: &State) {
    let all_hands_bidding = s.pf.extra.all_hands == Some(s.epoch) && s.game.as_ref().map(|g| g.phase == Phase::Bidding).unwrap_or(false);
    w.set_info_on(s.pf.extra.bid_info && !all_hands_bidding);
    w.set_pf_open(s.pf.open);
    w.set_pf_note(SharedString::from(s.pf.note.as_str()));
    if !s.pf.open {
        return;
    }
    w.set_pf_rows(ModelRc::new(VecModel::from(rows(s))));
}

fn opts(v: Vec<String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(v.into_iter().map(SharedString::from).collect::<Vec<_>>()))
}

pub fn rows(s: &State) -> Vec<PrefRow> {
    let st = &s.settings;
    let (ns, ew) = st.side_names();
    let systems = list_systems();
    let pos = |n: &String| systems.iter().position(|x| x == n).unwrap_or(0) as i32;
    let blank = || PrefRow { kind: 0, label: "".into(), on: false, options: opts(vec![]), index: 0, text: "".into(), enabled: true };
    ITEMS
        .iter()
        .map(|it| match *it {
            Item::Title(t) => PrefRow { label: t.into(), ..blank() },
            Item::NsSys => PrefRow { kind: 2, label: "North-South system".into(), options: opts(systems.iter().map(|n| biq_core::bidding_systems::display_name(n)).collect()), index: pos(&ns), ..blank() },
            Item::EwSys => PrefRow { kind: 2, label: "East-West system".into(), options: opts(systems.iter().map(|n| biq_core::bidding_systems::display_name(n)).collect()), index: pos(&ew), ..blank() },
            Item::SimBid => PrefRow { kind: 1, label: "Choose bids by simulation (stronger, slower)".into(), on: st.sim_bidding, ..blank() },
            Item::Alerts => PrefRow { kind: 1, label: "Show alert marks on artificial and alertable bids".into(), on: st.show_alert_marks, ..blank() },
            Item::BidInfo => PrefRow { kind: 1, label: "Show the bidding-information panel".into(), on: s.pf.extra.bid_info, ..blank() },
            Item::Hover => PrefRow { kind: 1, label: "Auto-explain bids on hover (the auction shows each call's meaning)".into(), on: s.pf.extra.hover_explain, ..blank() },
            Item::ShowHcp => PrefRow { kind: 1, label: "Show the HCP range of bids".into(), on: s.pf.extra.show_hcp, ..blank() },
            Item::ShowLen => PrefRow { kind: 1, label: "Show the suit-length requirements of bids".into(), on: s.pf.extra.show_len, ..blank() },
            Item::PlayMode => PrefRow { kind: 2, label: "How the computer plays the cards".into(), options: opts(PLAY_MODES.iter().map(|x| x.to_string()).collect()), index: play_mode_of(st) as i32, ..blank() },
            Item::SimLeads => PrefRow { kind: 1, label: "Choose opening leads by simulation".into(), on: st.sim_leads, ..blank() },
            Item::Signal => PrefRow { kind: 1, label: "The computer signals as a defender".into(), on: st.signalling, ..blank() },
            Item::Conv => PrefRow {
                kind: 2,
                label: "Signalling convention".into(),
                options: opts(vec!["Standard".into(), "Upside-down count and attitude (UDCA)".into()]),
                index: st.udca as i32,
                enabled: st.signalling,
                ..blank()
            },
            Item::CardNs => PrefRow { kind: 2, label: "North-South carding".into(), options: opts(CARDING.iter().map(|c| c.0.to_string()).collect()), index: s.pf.extra.carding_ns as i32, ..blank() },
            Item::CardEw => PrefRow { kind: 2, label: "East-West carding".into(), options: opts(CARDING.iter().map(|c| c.0.to_string()).collect()), index: s.pf.extra.carding_ew as i32, ..blank() },
            Item::Smith => PrefRow { kind: 2, label: "Smith echo (no-trump)".into(), options: opts(SMITH.iter().map(|c| c.to_string()).collect()), index: s.pf.extra.smith_echo as i32, ..blank() },
            Item::SigWarn => PrefRow { kind: 1, label: "Warn before a misleading signal".into(), on: s.pf.extra.sig_warn, ..blank() },
            Item::Legacy => PrefRow { kind: 1, label: "Legacy colours (red and black only)".into(), on: st.legacy_colors, ..blank() },
            Item::CardStyle => PrefRow { kind: 2, label: "Card style".into(), options: opts(CARD_STYLES.iter().map(|c| c.0.to_string()).collect()), index: s.pf.extra.card_style as i32, ..blank() },
            Item::SuitOrder => PrefRow { kind: 2, label: "Suit order in a hand".into(), options: opts(SUIT_ORDERS.iter().map(|c| c.0.to_string()).collect()), index: s.pf.extra.suit_order as i32, ..blank() },
            Item::SwapNs => PrefRow { kind: 1, label: "When your computer partner declares, turn the table so you play the declarer's hand from the bottom".into(), on: st.swap_ns_declarer, ..blank() },
            Item::Highlight => PrefRow { kind: 1, label: "Highlight playable cards".into(), on: s.pf.extra.highlight, ..blank() },
            Item::ShowPlayed => PrefRow { kind: 1, label: "Show played cards on the table".into(), on: s.pf.extra.show_played, ..blank() },
            Item::Pause => PrefRow { kind: 1, label: "Pause before a finished trick clears".into(), on: s.pause_enabled, ..blank() },
            Item::PauseMs => PrefRow { kind: 3, label: "Pause length in milliseconds".into(), text: s.trick_pause_ms.to_string().into(), enabled: s.pause_enabled, ..blank() },
            Item::AnalysisModel => PrefRow { kind: 5, label: iq_llm::Config::load().current_backend().setting_line().into(), ..blank() },
            Item::Blunder => PrefRow { kind: 1, label: "Check my calls and cards for blunders before they are made".into(), on: crate::blunder::enabled(s), ..blank() },
            Item::LogOn => PrefRow { kind: 1, label: "Write every completed hand to the hand log (~/sgw/Bridge)".into(), on: s.pf.extra.log_enabled, ..blank() },
            Item::LogFmt => PrefRow { kind: 2, label: "Log format".into(), options: opts(LOG_FORMATS.iter().map(|c| c.0.to_string()).collect()), index: s.pf.extra.log_format as i32, ..blank() },
            Item::LogDirItem => PrefRow { kind: 3, label: "Log folder (empty = the default folder)".into(), text: s.pf.extra.log_dir.clone().into(), ..blank() },
            Item::TextSize => PrefRow {
                kind: 10,
                label: "Text size (Ctrl + / Ctrl - / Ctrl 0)".into(),
                text: if (s.fs.scale - s.fs.used).abs() > 0.05 { format!("{:.0} percent ({:.0} in this window)", s.fs.scale * 100.0, s.fs.used * 100.0) } else { format!("{:.0} percent", s.fs.scale * 100.0) }.into(),
                options: opts(vec!["Smaller text".into(), "Larger text".into()]),
                ..blank()
            },
            Item::FullScreen => PrefRow { kind: 1, label: "Full screen (F11 switches at any time)".into(), on: s.wm.is_full, ..blank() },
            Item::WinSize => PrefRow {
                kind: 2,
                label: "Window size".into(),
                options: opts(iq_ui::winmode::WinMode::choices().into_iter().map(iq_ui::winmode::size_label).collect()),
                index: iq_ui::winmode::WinMode::choices().iter().position(|c| *c == s.wm.size).unwrap_or(0) as i32,
                enabled: !s.wm.is_full && s.wm.seat.is_none(),
                ..blank()
            },
            Item::PavNum => PrefRow { kind: 1, label: "Write the deal code in the logs (to deal the board again exactly)".into(), on: s.pf.extra.pav_numbers, ..blank() },
        })
        .collect()
}

pub fn log_dir(s: &State) -> Option<PathBuf> {
    if !s.pf.extra.log_dir.trim().is_empty() {
        return Some(PathBuf::from(s.pf.extra.log_dir.trim()));
    }
    s.env.as_ref().ok().map(|e| biq_core::board_log::log_dir(&e.data_dir))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_keep_each_other() {
        let a = replace_block("", "match", "[match]\nsource = \"file\"\n");
        let b = replace_block(&a, "prefs", "[prefs]\nudca = true\n");
        assert_eq!(read_block(&b, "match").unwrap().trim(), "source = \"file\"");
        assert_eq!(read_block(&b, "prefs").unwrap().trim(), "udca = true");
        let c = replace_block(&b, "match", "[match]\nsource = \"number\"\n");
        assert_eq!(read_block(&c, "prefs").unwrap().trim(), "udca = true");
        assert_eq!(read_block(&c, "match").unwrap().trim(), "source = \"number\"");
        let d = replace_block(&c, "prefs", "");
        assert!(read_block(&d, "prefs").is_none() && read_block(&d, "match").is_some());
    }
}
