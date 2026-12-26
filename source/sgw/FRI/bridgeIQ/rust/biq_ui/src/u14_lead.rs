// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::forms::{blank, line, radio, switch, title, Act, Form, Layout};
use crate::{prefs, Ctl, PrefRow, State};
use biq_core::game::SideConv;
use biq_core::play::native_lead::LeadConv;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SideCfg {
    pub suit_ak: usize,
    pub suit_kq: usize,
    pub suit_small: usize,
    pub mud: bool,
    pub nt_ak: usize,
    pub nt_small: usize,
    pub att_up: bool,
    pub cnt_up: bool,
    pub pref_rev: bool,
    pub disc: usize,
    pub subseq_same: bool,
}

impl Default for SideCfg {
    fn default() -> SideCfg {
        SideCfg::defaults(false)
    }
}

impl SideCfg {
    pub fn defaults(udca: bool) -> SideCfg {
        SideCfg { suit_ak: 0, suit_kq: 0, suit_small: 0, mud: false, nt_ak: 0, nt_small: 0, att_up: udca, cnt_up: udca, pref_rev: false, disc: 0, subseq_same: true }
    }

    pub fn lead(&self) -> LeadConv {
        LeadConv { suit_ak_king: self.suit_ak == 1, kq_queen: self.suit_kq == 1, suit_small: self.suit_small as u8, mud: self.mud, nt_ak_king: self.nt_ak == 1, nt_small: self.nt_small as u8 }
    }

    pub fn preset(&self) -> usize {
        match (self.att_up, self.disc == 1) {
            (false, false) => 1,
            (true, false) => 2,
            (false, true) => 3,
            (true, true) => 4,
        }
    }

    pub fn block(&self, side: usize) -> String {
        format!(
            "[lead_signals_{}]\nsuit_ak = {}\nsuit_kq = {}\nsuit_small = {}\nmud = {}\nnt_ak = {}\nnt_small = {}\natt_upside = {}\ncount_upside = {}\npref_reverse = {}\ndiscard = {}\nsubsequent_same = {}\n",
            ["ns", "ew"][side], self.suit_ak, self.suit_kq, self.suit_small, self.mud, self.nt_ak, self.nt_small, self.att_up, self.cnt_up, self.pref_rev, self.disc, self.subseq_same
        )
    }

    pub fn parse(text: &str, side: usize) -> Option<SideCfg> {
        let b = prefs::read_block(text, &format!("lead_signals_{}", ["ns", "ew"][side]))?;
        let mut c = SideCfg::defaults(false);
        for l in b.lines() {
            let Some((k, v)) = l.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim().trim_matches('"'));
            let n = v.parse::<usize>().unwrap_or(0);
            let f = v == "true";
            match k {
                "suit_ak" => c.suit_ak = n.min(1),
                "suit_kq" => c.suit_kq = n.min(1),
                "suit_small" => c.suit_small = n.min(3),
                "mud" => c.mud = f,
                "nt_ak" => c.nt_ak = n.min(1),
                "nt_small" => c.nt_small = n.min(3),
                "att_upside" => c.att_up = f,
                "count_upside" => c.cnt_up = f,
                "pref_reverse" => c.pref_rev = f,
                "discard" => c.disc = n.min(3),
                "subsequent_same" => c.subseq_same = f,
                _ => {}
            }
        }
        Some(c)
    }
}

#[derive(Clone, Debug)]
pub struct Dlg {
    pub side: usize,
    pub c: SideCfg,
}

const AK_SUIT: [&str; 2] = ["Ace (A from AK)", "King (K from AK)"];
const KQ: [&str; 2] = ["King", "Queen"];
const SMALL_SUIT: [&str; 4] = ["4th best", "3rd/5th (3rd from even, 5th from odd)", "2nd/4th (2nd from bad, 4th from good)", "Top of nothing"];
const AK_NT: [&str; 2] = ["Ace", "King"];
const SMALL_NT: [&str; 4] = ["4th best", "3rd/5th", "2nd from bad, 4th from good", "Attitude (low = encouraging)"];
const DISC: [&str; 4] = ["Attitude (high = wants suit)", "Lavinthal (suit preference)", "Odd-Even (odd = wants, even = suit pref)", "Revolving (asks for touching suit)"];

fn combo(label: &str, options: &[&str], index: usize, a: Act) -> (PrefRow, Act) {
    let o: Vec<slint::SharedString> = options.iter().map(|x| (*x).into()).collect();
    (PrefRow { kind: 2, label: label.into(), options: slint::ModelRc::new(slint::VecModel::from(o)), index: index as i32, ..blank() }, a)
}

pub fn layout(d: &Dlg) -> Layout {
    let c = &d.c;
    let mut rows: Vec<(PrefRow, Act)> = vec![];
    rows.push(title("Opening leads: suit contracts"));
    rows.push(combo("Lead from AK", &AK_SUIT, c.suit_ak, Act::U14(40, 0)));
    rows.push(combo("Lead from KQ", &KQ, c.suit_kq, Act::U14(41, 0)));
    rows.push(combo("From small cards", &SMALL_SUIT, c.suit_small, Act::U14(42, 0)));
    rows.push(switch("MUD (middle, up, down from three small cards: the middle card is led)", c.mud, Act::U14(43, 0)));
    rows.push(title("Opening leads: notrump contracts"));
    rows.push(combo("Lead from AKx", &AK_NT, c.nt_ak, Act::U14(44, 0)));
    rows.push(combo("From small cards", &SMALL_NT, c.nt_small, Act::U14(45, 0)));
    rows.push(line("The computer leads this way when it is on opening lead, and reads the lead of this side this way."));
    rows.push(title("Attitude signals"));
    rows.push(radio("Standard (high = encouraging)", !c.att_up, Act::U14(46, 0)));
    rows.push(radio("Upside-down (low = encouraging)", c.att_up, Act::U14(46, 1)));
    rows.push(title("Count signals"));
    rows.push(radio("Standard (high-low = even)", !c.cnt_up, Act::U14(47, 0)));
    rows.push(radio("Upside-down (low-high = even)", c.cnt_up, Act::U14(47, 1)));
    rows.push(line("The computer signals attitude and count this way and reads its partner's signals this way."));
    rows.push(title("Suit preference signals"));
    rows.push(radio("Standard (high = higher suit)", !c.pref_rev, Act::U14(48, 0)));
    rows.push(radio("Reverse (low = higher suit)", c.pref_rev, Act::U14(48, 1)));
    rows.push(title("First discard"));
    for (i, n) in DISC.iter().enumerate() {
        rows.push(radio(n, c.disc == i, Act::U14(49, i)));
    }
    rows.push(switch("Subsequent discards: same as the first", c.subseq_same, Act::U14(50, 0)));
    rows.push(line("Not modelled by the computer: suit preference, the discard methods and later discards (it discards by its own rule). They are kept as your agreement."));
    rows.push(line(&format!("Lavinthal here and the carding in Preferences are the same choice: saving sets {}'s carding to \"{}\".", ["North-South", "East-West"][d.side], crate::prefs::CARDING[c.preset()].0)));
    Layout {
        title: format!("Lead & Signalling Conventions ({})", ["N/S", "E/W"][d.side]),
        intro: "Leads and signals of this partnership. With the choices at their defaults the computer plays exactly as before.".into(),
        btn0: "Cancel".into(),
        btn1: "Defaults".into(),
        btn2: "OK".into(),
        rows,
    }
}

impl State {
    pub fn lead_cfg(&self, side: usize) -> SideCfg {
        if self.fm.u14.sig_saved[side] { self.fm.u14.sig[side] } else { SideCfg::defaults(self.settings.udca) }
    }

    pub fn lead_apply(&mut self) {
        self.settings.conv = if self.fm.u14.sig_saved.iter().any(|b| *b) {
            let c = [self.lead_cfg(0), self.lead_cfg(1)];
            Some(SideConv { att_up: [c[0].att_up, c[1].att_up], cnt_up: [c[0].cnt_up, c[1].cnt_up], lead: [c[0].lead(), c[1].lead()] })
        } else {
            None
        };
        if let Some((udca, conv)) = self.host_rules().map(|r| (r.udca, r.conv)) {
            if (self.settings.udca, self.settings.conv) != (udca, conv) {
                self.note.hint = "Lead and signal agreements are set by the host.".into();
            }
            self.settings.udca = udca;
            self.settings.conv = conv;
        }
        self.settings.apply_process();
    }

    pub fn u14_ensure_loaded(&mut self) {
        if self.fm.u14.loaded {
            return;
        }
        self.fm.u14.loaded = true;
        let text = crate::matchctl::settings_file().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
        for side in 0..2 {
            if let Some(c) = SideCfg::parse(&text, side) {
                self.fm.u14.sig[side] = c;
                self.fm.u14.sig_saved[side] = true;
            }
        }
        self.lead_apply();
        self.fm.u14.rules = crate::u14_rules::load_player();
        crate::u14_rules::install(&self.fm.u14.rules);
    }

    pub fn lead_prefs_changed(&mut self, keys: &[String]) {
        if self.fm.u14.syncing {
            return;
        }
        self.u14_ensure_loaded();
        let mut changed = false;
        for (side, key) in [(0usize, "carding_ns"), (1, "carding_ew")] {
            if keys.iter().any(|k| k == key) && self.fm.u14.sig_saved[side] {
                let ix = if side == 0 { self.pf.extra.carding_ns } else { self.pf.extra.carding_ew };
                let c = &mut self.fm.u14.sig[side];
                match ix {
                    1..=4 => {
                        let up = ix == 2 || ix == 4;
                        c.att_up = up;
                        c.cnt_up = up;
                        c.disc = if ix >= 3 { 1 } else if c.disc == 1 { 0 } else { c.disc };
                    }
                    _ => {
                        c.att_up = self.settings.udca;
                        c.cnt_up = self.settings.udca;
                    }
                }
                changed = true;
            }
        }
        if keys.iter().any(|k| k == "udca") {
            for side in 0..2 {
                if self.fm.u14.sig_saved[side] {
                    self.fm.u14.sig[side].att_up = self.settings.udca;
                    self.fm.u14.sig[side].cnt_up = self.settings.udca;
                    changed = true;
                }
            }
        }
        if changed {
            for side in 0..2 {
                if self.fm.u14.sig_saved[side] {
                    prefs::write_block(&format!("lead_signals_{}", ["ns", "ew"][side]), &self.fm.u14.sig[side].block(side));
                }
            }
            self.lead_apply();
        }
    }
}

impl Ctl {
    pub fn lead_open(&self, side: usize) {
        let c = {
            let mut s = self.shared.lock().unwrap();
            s.u14_ensure_loaded();
            s.lead_cfg(side)
        };
        self.u14_open(crate::u14::Page::Lead(Dlg { side, c }));
    }

    pub fn lead_pick(&self, k: usize, v: usize) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(Form::U14(crate::u14::Page::Lead(d))) = s.fm.active.as_mut() else { return };
            match k {
                40 => d.c.suit_ak = v.min(1),
                41 => d.c.suit_kq = v.min(1),
                42 => d.c.suit_small = v.min(3),
                44 => d.c.nt_ak = v.min(1),
                45 => d.c.nt_small = v.min(3),
                _ => return,
            }
        }
        self.show();
    }

    pub fn lead_click(&self, k: usize, j: usize) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(Form::U14(crate::u14::Page::Lead(d))) = s.fm.active.as_mut() else { return };
            match k {
                43 => d.c.mud = !d.c.mud,
                46 => d.c.att_up = j == 1,
                47 => d.c.cnt_up = j == 1,
                48 => d.c.pref_rev = j == 1,
                49 => d.c.disc = j.min(3),
                50 => d.c.subseq_same = !d.c.subseq_same,
                _ => return,
            }
        }
        self.show();
    }

    pub fn lead_btn(&self, d: &Dlg, b: i32) {
        match b {
            1 => {
                {
                    let mut s = self.shared.lock().unwrap();
                    let u = s.settings.udca;
                    if let Some(Form::U14(crate::u14::Page::Lead(x))) = s.fm.active.as_mut() {
                        x.c = SideCfg::defaults(u);
                    }
                }
                self.show();
            }
            2 => {
                let side = d.side;
                let preset = d.c.preset();
                {
                    let mut s = self.shared.lock().unwrap();
                    s.fm.u14.sig[side] = d.c;
                    s.fm.u14.sig_saved[side] = true;
                    prefs::write_block(&format!("lead_signals_{}", ["ns", "ew"][side]), &d.c.block(side));
                    s.lead_apply();
                    s.fm.active = None;
                    s.note.status = format!("{} lead and signal conventions saved; the computer uses them from the next play.", ["North-South", "East-West"][side]);
                }
                self.shared.lock().unwrap().fm.u14.syncing = true;
                self.prefs_change(&[(["carding_ns", "carding_ew"][side], crate::prefs::CARDING[preset].1.to_string())]);
                self.shared.lock().unwrap().fm.u14.syncing = false;
                self.show();
            }
            _ => self.fm_close(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_round_trips() {
        let c = SideCfg { suit_ak: 1, suit_kq: 1, suit_small: 2, mud: true, nt_ak: 1, nt_small: 3, att_up: true, cnt_up: false, pref_rev: true, disc: 1, subseq_same: false };
        assert_eq!(SideCfg::parse(&c.block(1), 1), Some(c));
        assert_eq!(SideCfg::parse(&c.block(1), 0), None);
    }

    #[test]
    fn presets_follow_attitude_and_discard() {
        let mut c = SideCfg::defaults(false);
        assert_eq!(c.preset(), 1);
        c.att_up = true;
        assert_eq!(c.preset(), 2);
        c.disc = 1;
        assert_eq!(c.preset(), 4);
        c.att_up = false;
        assert_eq!(c.preset(), 3);
    }

    #[test]
    fn defaults_are_the_engines_own_leads() {
        assert_eq!(SideCfg::defaults(false).lead(), LeadConv::default());
    }
}
