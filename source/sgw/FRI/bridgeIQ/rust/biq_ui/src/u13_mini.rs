// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::forms::{blank, button, line, mono, radio, switch, title, Act, Layout};
use crate::view::SEAT_NAMES;
use crate::{prefs, Ctl, PrefRow, State};
use biq_core::game::Phase;
use biq_core::models::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MiniCfg {
    pub on: bool,
    pub one: bool,
    pub one_seat: usize,
    pub one_sim: bool,
    pub show_all_hcp: bool,
    pub auto_declarer: bool,
    pub suggest: bool,
}

impl Default for MiniCfg {
    fn default() -> Self {
        MiniCfg { on: false, one: false, one_seat: 2, one_sim: true, show_all_hcp: true, auto_declarer: true, suggest: true }
    }
}

pub fn cfg_block(c: &MiniCfg) -> String {
    format!(
        "[minibridge]\nmode = \"{}\"\nshow_all_hcp = {}\nauto_declarer = {}\nsuggest_contract = {}\none_player_seat = \"{}\"\none_player_use_for_sim = {}\n",
        if c.one { "one_player" } else if c.on { "minibridge" } else { "off" },
        c.show_all_hcp,
        c.auto_declarer,
        c.suggest,
        ["N", "E", "S", "W"][c.one_seat.min(3)],
        c.one_sim
    )
}

pub fn parse_cfg(text: &str) -> MiniCfg {
    let mut c = MiniCfg::default();
    if let Some(b) = prefs::read_block(text, "minibridge") {
        for l in b.lines() {
            if let Some((k, v)) = l.split_once('=') {
                let (k, v) = (k.trim(), v.trim().trim_matches('"'));
                match k {
                    "mode" => {
                        c.on = v == "minibridge";
                        c.one = v == "one_player";
                    }
                    "one_player_seat" => c.one_seat = ["N", "E", "S", "W"].iter().position(|x| *x == v.to_uppercase()).unwrap_or(2),
                    "one_player_use_for_sim" => c.one_sim = v == "true",
                    "show_all_hcp" => c.show_all_hcp = v == "true",
                    "auto_declarer" => c.auto_declarer = v == "true",
                    "suggest_contract" => c.suggest = v == "true",
                    _ => {}
                }
            }
        }
    }
    c
}

pub fn load_cfg() -> MiniCfg {
    crate::matchctl::settings_file().and_then(|f| std::fs::read_to_string(f).ok()).map(|t| parse_cfg(&t)).unwrap_or_default()
}

pub fn hcp(cards: &[Card]) -> i64 {
    cards.iter().map(|c| [4, 3, 2, 1].get(c.rank as usize).copied().unwrap_or(0)).sum()
}

pub fn declarer_by_points(hps: &[i64; 4]) -> Seat {
    let ns = hps[NORTH as usize] + hps[SOUTH as usize];
    let ew = hps[EAST as usize] + hps[WEST as usize];
    if ns >= ew {
        if hps[NORTH as usize] >= hps[SOUTH as usize] { NORTH } else { SOUTH }
    } else if hps[EAST as usize] >= hps[WEST as usize] {
        EAST
    } else {
        WEST
    }
}

pub fn auto_contract(declarer_hand: &[Card], dummy_hand: &[Card], declarer: Seat) -> Contract {
    let pts = hcp(declarer_hand) + hcp(dummy_hand);
    let len = |h: &[Card], s: Suit| h.iter().filter(|c| c.suit == s).count();
    let comb = |s: Suit| len(declarer_hand, s) + len(dummy_hand, s);
    let mut strain = NOTRUMP;
    if comb(SPADES) >= 8 {
        strain = SPADES;
    } else if comb(HEARTS) >= 8 {
        strain = HEARTS;
    } else if comb(DIAMONDS) >= 9 {
        strain = DIAMONDS;
    } else if comb(CLUBS) >= 9 {
        strain = CLUBS;
    }
    let major = strain == SPADES || strain == HEARTS;
    let minor = strain == DIAMONDS || strain == CLUBS;
    let level: i64 = if pts >= 37 {
        7
    } else if pts >= 33 {
        6
    } else if pts >= 25 {
        if major { 4 } else if minor { 5 } else { 3 }
    } else if pts >= 23 {
        if major { 3 } else { 2 }
    } else if pts >= 19 {
        if major || minor { 2 } else { 1 }
    } else {
        1
    };
    Contract { level: level.clamp(1, 7) as u8, suit: strain, doubled: false, redoubled: false, declarer }
}

#[derive(Clone, Debug)]
pub enum MiniPage {
    Mode(MiniCfg),
    Points { n: String, info: Vec<String>, hint: i64, suggest: bool, shown: String },
    Contract { level: usize, strain: usize, dbl: bool, rdbl: bool, info: Vec<String>, hint: Contract, suggest: bool },
}

pub const STRAINS: [(&str, Suit); 5] = [("\u{2663} clubs", CLUBS), ("\u{2666} diamonds", DIAMONDS), ("\u{2665} hearts", HEARTS), ("\u{2660} spades", SPADES), ("NT no-trumps", NOTRUMP)];

fn wide(label: &str, text: &str, a: Act) -> (PrefRow, Act) {
    (PrefRow { kind: 9, label: label.into(), text: text.into(), ..blank() }, a)
}

pub fn layout(p: &MiniPage) -> Layout {
    let mut rows: Vec<(PrefRow, Act)> = vec![];
    match p {
        MiniPage::Mode(c) => {
            rows.push(title("Mode"));
            rows.push(radio("Standard Bridge (with bidding)", !c.on && !c.one, Act::U13(20, 0)));
            rows.push(radio("MiniBridge (points, then the contract; no auction)", c.on, Act::U13(20, 1)));
            rows.push(radio("One Player mode (the program sees only one seat; you type the other calls and cards)", c.one, Act::U13(20, 2)));
            rows.push(title("One Player options"));
            for (i, n) in ["North", "East", "South", "West"].iter().enumerate() {
                rows.push(radio(&format!("Played seat: {n}"), c.one_seat == i, Act::U13(29, i)));
            }
            rows.push(switch("Use the player for simulation (Bid Simulation runs for this seat during the auction)", c.one_sim, Act::U13(21, 3)));
            rows.push(title("MiniBridge options"));
            rows.push(switch("Show the points of all four hands", c.show_all_hcp, Act::U13(21, 0)));
            rows.push(switch("Pick the declarer by points (off: you always declare)", c.auto_declarer, Act::U13(21, 1)));
            rows.push(switch("Suggest the contract (the Hint button of round 2)", c.suggest, Act::U13(21, 2)));
            Layout {
                title: "MiniBridge Mode".into(),
                intro: "MiniBridge: no auction. Round 1, the declaring side announces its points; round 2, the declarer picks the contract. The side with more points declares. It starts with the next deal.".into(),
                btn0: "Cancel".into(),
                btn1: "".into(),
                btn2: "OK".into(),
                rows,
            }
        }
        MiniPage::Points { n, info, suggest, shown, .. } => {
            for l in info {
                rows.push(mono(l));
            }
            rows.push(wide("Your side's high-card points (0-40)", n, Act::U13(22, 0)));
            if *suggest {
                rows.push(button("Hint: fill in the program's count", false, true, Act::U13(23, 0)));
            }
            if !shown.is_empty() {
                rows.push(line(shown));
            }
            Layout { title: "MiniBridge round 1: announce the points".into(), intro: "You declare. Count the points of your hand and the dummy's and announce them.".into(), btn0: "Cancel".into(), btn1: "".into(), btn2: "OK".into(), rows }
        }
        MiniPage::Contract { level, strain, dbl, rdbl, info, suggest, .. } => {
            for l in info {
                rows.push(mono(l));
            }
            if *suggest {
                rows.push(button("Hint: the program's contract", false, true, Act::U13(28, 0)));
            }
            rows.push(title("Level"));
            for l in 1..=7 {
                rows.push(radio(&l.to_string(), *level == l, Act::U13(24, l)));
            }
            rows.push(title("Strain"));
            for (i, (n, _)) in STRAINS.iter().enumerate() {
                rows.push(radio(n, *strain == i, Act::U13(25, i)));
            }
            rows.push(switch("doubled", *dbl, Act::U13(26, 0)));
            rows.push(switch("redoubled", *rdbl, Act::U13(27, 0)));
            Layout { title: "MiniBridge round 2: pick the contract".into(), intro: "Pick the level and the strain of the contract.".into(), btn0: "Cancel".into(), btn1: "".into(), btn2: "OK".into(), rows }
        }
    }
}

fn hand_lines(h: &[Card], who: &str) -> String {
    let mut by = vec![];
    for su in [SPADES, HEARTS, DIAMONDS, CLUBS] {
        let mut cs: Vec<&Card> = h.iter().filter(|c| c.suit == su).collect();
        cs.sort_by_key(|c| c.rank);
        by.push(format!("{} {}", ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}"][su as usize], if cs.is_empty() { "-".to_string() } else { cs.iter().map(|c| rank_to_char(c.rank)).collect() }));
    }
    format!("{who}: {}   ({} points)", by.join("  "), hcp(h))
}

impl Ctl {
    pub fn mini_open(&self) {
        let cfg = {
            let mut s = self.shared.lock().unwrap();
            s.fm.u13.mini_load();
            s.fm.u13.mini
        };
        self.u13_open_mini(MiniPage::Mode(cfg));
    }

    fn u13_open_mini(&self, p: MiniPage) {
        {
            let mut s = self.shared.lock().unwrap();
            s.fm.note.clear();
            s.fm.active = Some(crate::forms::Form::U13(crate::u13::Page::Mini(p)));
        }
        self.show();
    }

    pub fn mini_click(&self, k: usize, i: usize) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(crate::forms::Form::U13(crate::u13::Page::Mini(p))) = s.fm.active.as_mut() else { return };
            match (p, k) {
                (MiniPage::Mode(c), 20) => {
                    c.on = i == 1;
                    c.one = i == 2;
                }
                (MiniPage::Mode(c), 29) => c.one_seat = i.min(3),
                (MiniPage::Mode(c), 21) => match i {
                    0 => c.show_all_hcp = !c.show_all_hcp,
                    1 => c.auto_declarer = !c.auto_declarer,
                    3 => c.one_sim = !c.one_sim,
                    _ => c.suggest = !c.suggest,
                },
                (MiniPage::Contract { level, .. }, 24) => *level = i,
                (MiniPage::Contract { strain, .. }, 25) => *strain = i,
                (MiniPage::Contract { dbl, rdbl, .. }, 26) => {
                    *dbl = !*dbl;
                    if *dbl {
                        *rdbl = false;
                    }
                }
                (MiniPage::Contract { dbl, rdbl, .. }, 27) => {
                    *rdbl = !*rdbl;
                    if *rdbl {
                        *dbl = false;
                    }
                }
                (MiniPage::Points { n, hint, .. }, 23) => *n = hint.to_string(),
                (MiniPage::Contract { level, strain, hint, .. }, 28) => {
                    *level = hint.level as usize;
                    *strain = STRAINS.iter().position(|x| x.1 == hint.suit).unwrap_or(4);
                }
                _ => {}
            }
        }
        self.show();
    }

    pub fn mini_edited(&self, text: &str) {
        let mut s = self.shared.lock().unwrap();
        if let Some(crate::forms::Form::U13(crate::u13::Page::Mini(MiniPage::Points { n, .. }))) = s.fm.active.as_mut() {
            *n = text.to_string();
        }
    }

    pub fn mini_btn(&self, page: &MiniPage, b: i32) {
        match (page, b) {
            (MiniPage::Mode(_), 2) => {
                let c = match self.shared.lock().unwrap().fm.active.as_ref() {
                    Some(crate::forms::Form::U13(crate::u13::Page::Mini(MiniPage::Mode(c)))) => *c,
                    _ => return,
                };
                {
                    let mut s = self.shared.lock().unwrap();
                    s.fm.u13.mini = c;
                    s.fm.u13.mini_loaded = true;
                    s.fm.active = None;
                    s.note.status = if c.one {
                        format!("One Player mode on ({}): the next deal asks for your hand.", ["North", "East", "South", "West"][c.one_seat.min(3)])
                    } else if c.on {
                        "MiniBridge mode on: the next deal starts without an auction.".into()
                    } else {
                        "Standard Bridge mode.".into()
                    };
                }
                prefs::write_block("minibridge", &cfg_block(&c));
                self.show();
            }
            (MiniPage::Points { n, .. }, 2) => match n.trim().parse::<i64>() {
                Ok(v) if (0..=40).contains(&v) => self.mini_round2(Some(v)),
                _ => {
                    self.shared.lock().unwrap().fm.note = "The points are a whole number from 0 to 40.".into();
                    self.show();
                }
            },
            (MiniPage::Contract { level, strain, dbl, rdbl, .. }, 2) => {
                let c = {
                    let s = self.shared.lock().unwrap();
                    s.fm.u13.mini_decl.map(|d| Contract { level: *level as u8, suit: STRAINS[*strain].1, doubled: *dbl, redoubled: *rdbl, declarer: d })
                };
                if let Some(c) = c {
                    self.mini_play(c, true);
                }
            }
            _ => {
                {
                    let mut s = self.shared.lock().unwrap();
                    s.fm.u13.mini_hold = false;
                    s.fm.u13.mini_decl = None;
                }
                self.fm_close();
                self.drive();
            }
        }
    }

    pub fn mini_after_deal(&self) {
        enum Step {
            None,
            Person(Vec<String>, i64, bool),
            Computer(Contract, String),
        }
        let step = {
            let mut s = self.shared.lock().unwrap();
            s.fm.u13.mini_load();
            s.fm.u13.mini_hold = false;
            s.fm.u13.mini_decl = None;
            let cfg = s.fm.u13.mini;
            if !cfg.on || s.net.is_some() {
                return;
            }
            let human = s.human;
            let Some(g) = s.game.as_mut() else { return };
            if g.phase != Phase::Bidding || !g.board.auction.is_empty() {
                return;
            }
            let h = |seat: Seat| g.board.hand(seat).map(|x| x.cards.clone()).unwrap_or_default();
            let hps = [hcp(&h(NORTH)), hcp(&h(EAST)), hcp(&h(SOUTH)), hcp(&h(WEST))];
            let declarer = if cfg.auto_declarer { declarer_by_points(&hps) } else { human };
            let dummy = seat_partner(declarer);
            let side = hps[declarer as usize] + hps[dummy as usize];
            let all = format!("Points: N {}  E {}  S {}  W {}", hps[0], hps[1], hps[2], hps[3]);
            if declarer == human {
                let mut info = vec![hand_lines(&h(declarer), &format!("{} (you)", SEAT_NAMES[declarer as usize])), hand_lines(&h(dummy), &format!("{} (dummy)", SEAT_NAMES[dummy as usize]))];
                if cfg.show_all_hcp {
                    info.push(all);
                }
                s.fm.u13.mini_decl = Some(declarer);
                s.fm.u13.mini_hold = true;
                Step::Person(info, side, cfg.suggest)
            } else {
                let c = auto_contract(&h(declarer), &h(dummy), declarer);
                let mut msg = format!("{} has the stronger side ({} HCP) and declares {}.", SEAT_NAMES[declarer as usize], side, c.to_str());
                if cfg.show_all_hcp {
                    msg += &format!("\n\n{all}");
                }
                g.set_contract_direct(c);
                Step::Computer(c, msg)
            }
        };
        match step {
            Step::None => {}
            Step::Person(info, side, suggest) => {
                self.u13_open_mini(MiniPage::Points { n: String::new(), info, hint: side, suggest, shown: String::new() });
            }
            Step::Computer(c, msg) => {
                self.shared.lock().unwrap().note.status = format!("MiniBridge: {} by {} \u{2014} opening lead", c.to_str(), seat_to_char(c.declarer));
                self.u13_overlay("MiniBridge", &msg, false);
            }
        }
    }

    fn mini_round2(&self, announced: Option<i64>) {
        let page = {
            let s = self.shared.lock().unwrap();
            let (Some(g), Some(d)) = (s.game.as_ref(), s.fm.u13.mini_decl) else { return };
            let dummy = seat_partner(d);
            let h = |seat: Seat| g.board.hand(seat).map(|x| x.cards.clone()).unwrap_or_default();
            let hint = auto_contract(&h(d), &h(dummy), d);
            let side = hcp(&h(d)) + hcp(&h(dummy));
            let mut info = vec![hand_lines(&h(d), &format!("{} (you)", SEAT_NAMES[d as usize])), hand_lines(&h(dummy), &format!("{} (dummy)", SEAT_NAMES[dummy as usize]))];
            if let Some(a) = announced {
                info.push(format!("You announced {a} points; the side holds {side}."));
            }
            MiniPage::Contract { level: 1, strain: 4, dbl: false, rdbl: false, info, hint, suggest: s.fm.u13.mini.suggest }
        };
        self.u13_open_mini(page);
    }

    fn mini_play(&self, c: Contract, person: bool) {
        {
            let mut s = self.shared.lock().unwrap();
            s.fm.u13.mini_hold = false;
            s.fm.u13.mini_decl = None;
            s.fm.active = None;
            if let Some(g) = s.game.as_mut() {
                if g.phase == Phase::Bidding && g.board.auction.is_empty() {
                    g.set_contract_direct(c);
                }
            }
            s.note.status = format!("MiniBridge: {} by {} \u{2014} opening lead", c.to_str(), seat_to_char(c.declarer));
        }
        let _ = person;
        self.show();
        self.drive();
    }
}

#[allow(dead_code)]
fn _unused(_: &State) {}

#[cfg(test)]
mod tests {
    use super::*;

    fn hand(s: &str) -> Vec<Card> {
        s.split_whitespace().map(|c| Card::from_str(c).unwrap()).collect()
    }

    #[test]
    fn points_and_declarer() {
        assert_eq!(hcp(&hand("SA SK SQ SJ H2")), 10);
        assert_eq!(declarer_by_points(&[12, 8, 12, 8]), NORTH);
        assert_eq!(declarer_by_points(&[10, 9, 9, 12]), WEST);
        assert_eq!(declarer_by_points(&[10, 12, 9, 12]), EAST);
    }

    #[test]
    fn contracts_follow_points_and_fit() {
        let d = hand("SA SK SQ S5 S4 HA HK H3 D3 D2 C4 C3 C2");
        let m = hand("S9 S8 S3 HQ HJ H5 DA DK D9 D8 C7 C6 C5");
        let c = auto_contract(&d, &m, SOUTH);
        assert_eq!((c.level, c.suit), (4, SPADES));
        let weak = hand("S9 S8 S3 H5 H4 H3 D9 D8 D7 C7 C6 C5 C2");
        let c = auto_contract(&weak, &weak.iter().map(|x| Card::new((x.suit + 1) % 4, x.rank)).collect::<Vec<_>>(), NORTH);
        assert_eq!(c.suit, NOTRUMP);
        assert_eq!(c.level, 1);
    }

    #[test]
    fn config_round_trip() {
        let c = MiniCfg { on: true, one: false, one_seat: 2, one_sim: true, show_all_hcp: false, auto_declarer: true, suggest: false };
        assert_eq!(parse_cfg(&cfg_block(&MiniCfg { on: false, one: true, one_seat: 3, one_sim: false, ..c })), MiniCfg { on: false, one: true, one_seat: 3, one_sim: false, ..c });
        assert_eq!(parse_cfg(&cfg_block(&c)), c);
        assert_eq!(parse_cfg(""), MiniCfg::default());
    }
}
