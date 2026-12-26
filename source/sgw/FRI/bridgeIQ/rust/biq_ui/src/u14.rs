// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::forms::{Form, Layout};
use crate::{Ctl, State};
use biq_core::game::Phase;
use iq_common::palette::MenuNode;

pub const C_RULES: usize = 148;
pub const C_LEAD_NS: usize = 149;
pub const C_LEAD_EW: usize = 150;
pub const C_ONE_NEXT: usize = 151;

#[derive(Default)]
pub struct Store {
    pub loaded: bool,
    pub one: Option<crate::u14_one::OneRun>,
    pub human_before: Option<biq_core::models::Seat>,
    pub sig: [crate::u14_lead::SideCfg; 2],
    pub sig_saved: [bool; 2],
    pub syncing: bool,
    pub rules: crate::u14_rules::Rules,
}

#[derive(Clone, Debug)]
pub enum Page {
    Hand(crate::u14_one::OneHand),
    Call(crate::u14_one::OneCall),
    Card(crate::u14_one::OneCard),
    Rules(crate::u14_rules::Edit),
    Lead(crate::u14_lead::Dlg),
}

pub fn layout(p: &Page, s: &State) -> Layout {
    match p {
        Page::Hand(h) => crate::u14_one::hand_layout(h),
        Page::Call(c) => crate::u14_one::call_layout(c, s.game.as_ref()),
        Page::Card(c) => crate::u14_one::card_layout(c, s.game.as_ref()),
        Page::Rules(e) => crate::u14_rules::layout(e, true),
        Page::Lead(d) => crate::u14_lead::layout(d),
    }
}

pub fn menu_items(s: &State) -> (Vec<MenuNode>, Vec<MenuNode>) {
    let own = s.env.is_ok() && s.net.is_none();
    let mut play = vec![];
    play.push(MenuNode::item(C_LEAD_NS, "Lead && signals N/S ...", ""));
    play.push(MenuNode::item(C_LEAD_EW, "Lead && signals E/W ...", ""));
    let waiting = s.fm.u14.one.is_some() && s.game.as_ref().map(|g| g.phase != Phase::Done).unwrap_or(false);
    let mut n = MenuNode::item(C_ONE_NEXT, "One Player: enter the next call or card", "");
    n.enabled = waiting;
    play.push(n);
    let mut r = MenuNode::item(C_RULES, "Bid meanings (edit) ...", "");
    r.enabled = own;
    (play, vec![r])
}

impl Ctl {
    pub fn run_u14(&self, id: usize) {
        match id {
            C_RULES => self.rules_open(),
            C_LEAD_NS => self.lead_open(0),
            C_LEAD_EW => self.lead_open(1),
            C_ONE_NEXT => self.one_next(),
            _ => {}
        }
    }

    pub fn u14_click(&self, k: usize, j: usize) {
        match k {
            1..=6 => self.one_click(k, j),
            20..=32 => self.rules_click(k, j),
            _ => self.lead_click(k, j),
        }
    }

    pub fn u14_pick(&self, k: usize, v: usize) {
        match k {
            20 | 21 => self.rules_pick(k, v),
            _ => self.lead_pick(k, v),
        }
    }

    pub fn u14_edited(&self, k: usize, j: usize, bx: usize, t: &str) {
        if k == 1 {
            self.one_edited(j, t);
        } else {
            self.rules_edited(k, j, bx, t);
        }
    }

    pub fn u14_btn(&self, b: i32) {
        let page = match self.shared.lock().unwrap().fm.active.as_ref() {
            Some(Form::U14(p)) => p.clone(),
            _ => return,
        };
        match &page {
            Page::Hand(_) | Page::Call(_) | Page::Card(_) => self.one_btn(&page, b),
            Page::Rules(_) => self.fm_close(),
            Page::Lead(d) => self.lead_btn(d, b),
        }
    }
}
