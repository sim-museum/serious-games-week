// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ai::HintInput;
use crate::plan::{self, Plan};
use crate::{toolwin, Ctl};
use biq_core::game::{Env, Settings};
use biq_core::models::*;
use slint::ComponentHandle;

#[derive(Clone)]
pub struct HintCtx {
    pub epoch: u64,
    pub env: Env,
    pub settings: Settings,
    pub input: HintInput,
    pub seat: Seat,
}

pub const DETAILED_PLAN: &str = "Detailed plan ...";

impl Ctl {
    pub fn hint_window(&self, epoch: u64, head: &str, body: &str) {
        let can_plan = {
            let s = self.shared.lock().unwrap();
            s.epoch == epoch && s.settings.ai_analysis && s.ai.is_some() && s.hint_ctx.as_ref().map(|c| c.epoch == epoch).unwrap_or(false)
        };
        if self.shared.lock().unwrap().epoch != epoch {
            return;
        }
        self.open_overlay("Hint", &format!("{head}\n\n{body}"));
        if let Some(w) = self.win.upgrade() {
            w.set_overlay_extra_label(if can_plan { DETAILED_PLAN.into() } else { "".into() });
        }
    }

    pub fn overlay_extra(&self) {
        if self.open_offered() {
            return;
        }
        let job = {
            let s = self.shared.lock().unwrap();
            if !s.settings.ai_analysis || s.ai.is_none() || s.ai_run.is_some() || s.note.thinking {
                return;
            }
            let Some(c) = s.hint_ctx.clone() else { return };
            if c.epoch != s.epoch {
                return;
            }
            c
        };
        self.shared.lock().unwrap().plan_made_for = made_for(&job.input);
        if let Some(w) = self.win.upgrade() {
            w.set_overlay_open(false);
            w.set_overlay_extra_label("".into());
        }
        self.ai_start(plan::plan_job(job.env, job.settings, job.input, job.seat), job.epoch);
    }

    pub fn open_plan(&self, header: &str, p: &Plan) {
        let d = plan::layout(p);
        let (title, made_for) = self.plan_labels();
        let c = plan_content(&title, &made_for, header, p, &d);
        let table = self.win.upgrade();
        toolwin::open(toolwin::PLAN, &c, table.as_ref().map(|w| w.window()));
    }

    pub fn open_plan_text(&self, text: &str) {
        let (title, made_for) = self.plan_labels();
        let c = toolwin::Content { title, heading: plan::PLAN_TITLE.into(), made_for, text: biq_core::bidding_systems::display_text(text), ..Default::default() };
        let table = self.win.upgrade();
        toolwin::open(toolwin::PLAN, &c, table.as_ref().map(|w| w.window()));
    }

    fn plan_labels(&self) -> (String, String) {
        let s = self.shared.lock().unwrap();
        (tool_title(plan::PLAN_TITLE, &s.me_name, s.human), s.plan_made_for.clone())
    }

    pub fn plan_close(&self) {
        if let Some(w) = toolwin::window(toolwin::PLAN) {
            let _ = w.hide();
        }
    }
}

pub fn tool_title(what: &str, name: &str, seat: Seat) -> String {
    format!("{what}: {}", iq_sgwplay::seats::window_label(name, crate::youare::SEAT_NAMES[(seat as usize).min(3)]))
}

pub fn made_for(input: &HintInput) -> String {
    let b = &input.board;
    let seat = |s: usize| crate::youare::SEAT_NAMES[s % 4];
    if input.bidding {
        if b.auction.is_empty() {
            return format!("Made for board {}, before the first call.", b.board_number);
        }
        let last = (b.dealer as usize + b.auction.len() - 1) % 4;
        let calls: Vec<String> = b.auction.iter().map(biq_core::ai_analysis::bid_symbol).collect();
        return format!(
            "Made for board {}, the auction as it was after {}'s {} ({}).",
            b.board_number,
            seat(last),
            calls.last().cloned().unwrap_or_default(),
            calls.join(" ")
        );
    }
    let trick = b.tricks.len() + 1;
    match b.current_trick.as_ref().filter(|t| !t.cards.is_empty()) {
        Some(t) => {
            let by = (t.leader as usize + t.cards.len() - 1) % 4;
            format!("Made for board {}, the play at trick {trick}, after {}'s {}.", b.board_number, seat(by), crate::defence::card_text(*t.cards.last().unwrap()))
        }
        None => format!("Made for board {}, the play at trick {trick}, before its lead.", b.board_number),
    }
}

pub fn plan_content(title: &str, made_for: &str, header: &str, p: &Plan, d: &plan::Drawing) -> toolwin::Content {
    let nodes: Vec<crate::PNode> = d
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| crate::PNode { x: n.x, y: n.y, w: n.w, h: n.h, title: n.title.clone().into(), body: n.body.clone().into(), kind: if i == 0 && n.kind == 0 { 1 } else { n.kind } })
        .collect();
    let edges: Vec<crate::PEdge> = d
        .edges
        .iter()
        .map(|e| crate::PEdge { path: e.path.clone().into(), head: e.head.clone().into(), label: e.label.clone().into(), lx: e.lx, ly: e.ly, lw: e.lw })
        .collect();
    toolwin::Content {
        title: title.into(),
        heading: plan::PLAN_TITLE.into(),
        made_for: made_for.into(),
        header: header.into(),
        goal: format!("Goal: {}", p.goal),
        takeaway: if p.takeaway.is_empty() { String::new() } else { format!("Takeaway: {}", p.takeaway) },
        text: plan::steps_text(p),
        nodes,
        edges,
        cw: d.w,
        ch: d.h,
        diagram: true,
    }
}
