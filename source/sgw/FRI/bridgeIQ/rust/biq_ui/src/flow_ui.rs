// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::flowtree::{self, Boxx, Drawing, Feat};
use crate::view::SEAT_NAMES;
use crate::{u13_flow, Ctl, FBox, FHead, FSeg};
use biq_core::bidder::nb_top;
use biq_core::bidding_systems::BiddingSystem;
use biq_core::models::*;
use slint::{ModelRc, VecModel};
use std::path::PathBuf;
use std::sync::Mutex;

pub const SAMPLES: usize = 700;

#[derive(Clone, Debug)]
pub struct Shown {
    pub drawing: Drawing,
    pub sub: String,
    pub note: String,
    pub system_call: String,
    pub rule_call: String,
    pub actual: Option<String>,
    pub marked: String,
    pub fit: Option<f64>,
}

struct FlowSt {
    seat: Seat,
    dealer: Seat,
    board: BoardState,
    system: BiddingSystem,
    data_dir: PathBuf,
    positions: Vec<usize>,
    cur: usize,
    shown: Vec<Option<Shown>>,
    serial: u64,
}

static FLOW: Mutex<Option<FlowSt>> = Mutex::new(None);

pub fn auction_line(auction: &[Bid]) -> String {
    if auction.is_empty() {
        return "no calls yet: you are first to speak".into();
    }
    auction.iter().map(|b| flowtree::call_name(b)).collect::<Vec<_>>().join(" - ")
}

pub fn shape_line(f: &Feat, h: &Hand) -> String {
    let mut s = String::new();
    for su in [SPADES, HEARTS, DIAMONDS, CLUBS] {
        let mut ranks: Vec<u8> = h.cards.iter().filter(|c| c.suit == su).map(|c| c.rank).collect();
        ranks.sort();
        let t: String = ranks.iter().map(|r| if *r == 4 { "10".to_string() } else { rank_to_char(*r).to_string() }).collect();
        s += &format!("{}{} ", ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}"][su as usize], if t.is_empty() { "-".into() } else { t });
    }
    format!("{}  ({} HCP)", s.trim_end(), f.hcp)
}

fn to_box(b: &Boxx) -> FBox {
    let (head, body) = match b.text.split_once('\n') {
        Some((h, r)) if b.kind != 6 && b.kind != 2 => (h.to_string(), r.to_string()),
        _ if b.kind == 6 => (String::new(), b.text.clone()),
        _ => (b.text.clone(), String::new()),
    };
    FBox { x: b.x, y: b.y, w: b.w, h: b.h, head: head.into(), body: body.into(), kind: b.kind, hot: b.hot }
}

pub fn draw_position(data_dir: &std::path::Path, system: &BiddingSystem, board: &BoardState, seat: Seat, idx: usize, n: usize) -> Result<Shown, String> {
    let mut prefix = board.clone();
    prefix.auction.truncate(idx);
    let hand = prefix.hand(seat).cloned().ok_or("This seat has no hand yet.")?;
    let f = flowtree::feat_of(&hand);
    let actual = board.auction.get(idx).map(flowtree::call_name);
    let (sys_bid, _) = nb_top::get_bid(data_dir, &hand, seat, board.dealer, board.vul(), &prefix.auction, system);
    let system_call = flowtree::call_name(&sys_bid);
    let rule = flowtree::rule_call(data_dir, &hand, seat, board.dealer, board.vul(), &prefix.auction, system).map(|b| flowtree::call_name(&b)).unwrap_or_else(|| system_call.clone());
    let why = if sys_bid.explanation.is_empty() { sys_bid.rule_reason.clone() } else { sys_bid.explanation.clone() };
    let position = format!("{} at the table, system {}. Auction: {}", SEAT_NAMES[seat as usize], system.name, auction_line(&prefix.auction));
    let mut hand_line = format!("Your hand: {}", shape_line(&f, &hand));
    if let Some(a) = &actual {
        hand_line += &format!("     You bid {a}");
        if *a != system_call {
            hand_line += &format!(" (the system bids {system_call} here)");
        }
    }
    let flow = u13_flow::flowchart_for(&prefix, seat, system)?;
    let (drawing, marked, fit, note);
    if flow.generic {
        let samples = flowtree::sample(data_dir, &prefix.auction, seat, board.dealer, board.vul(), system, n, flowtree::seed_of(&prefix.auction, seat));
        let tree = flowtree::learn(&samples);
        let (leaf, _) = flowtree::route(&tree.root, &f);
        marked = flowtree::leaf_call(leaf).to_string();
        let mut extra = String::new();
        if marked != rule {
            extra += &format!("Most hands that answer the questions this way call {marked}; this hand is an exception, the rules call {rule}. ");
        }
        if rule != system_call {
            extra += &format!("The rules call {rule}; the bidder's simulation check then changes it to {system_call}.");
        }
        drawing = flowtree::layout_tree(&tree, &position, &hand_line, &f, &system_call, &why, &extra);
        fit = Some(tree.fit);
        note = format!(
            "Read from the bidder's rules: its call for {} sample hands at this position; the questions give the same call for {}% of them. The hand's own call below is the bidder's own.",
            tree.total,
            (tree.fit * 100.0).round() as i64
        );
    } else {
        drawing = flowtree::layout_entries(&flow.entries, &format!("{position}\n{}", flow.title), &format!("{hand_line}     System call: {system_call}"));
        marked = flow.call.as_ref().map(flowtree::call_name).unwrap_or_default();
        fit = None;
        note = if flow.commentary.is_empty() { "The questions the system asks here, in order; the first box whose answers are all yes gives the call.".into() } else { format!("{} The first box whose answers are all yes gives the call.", flow.commentary) };
    }
    let sub = format!("{}  -  {}", position, if actual.is_some() { "this call is made" } else { "this call is being made" });
    Ok(Shown { drawing, sub, note, system_call, rule_call: rule, actual, marked, fit })
}

impl Ctl {
    pub fn flow_open(&self) {
        let st = {
            let s = self.shared.lock().unwrap();
            let (Some(g), Ok(env)) = (s.game.as_ref(), s.env.as_ref()) else { return };
            let seat = s.human;
            if g.original[seat as usize].is_empty() {
                drop(s);
                self.u13_overlay("Bidding flowchart", &format!("Seat {} doesn't have a hand yet.", SEAT_NAMES[seat as usize]), false);
                return;
            }
            let mut board = g.board.clone();
            board.hands[seat as usize] = Some(Hand { cards: g.original[seat as usize].clone() });
            let mut positions = vec![];
            for i in 0..=board.auction.len() {
                if (board.dealer as usize + i) % 4 == seat as usize && (i < board.auction.len() || (g.phase == biq_core::game::Phase::Bidding && g.to_act == seat)) {
                    positions.push(i);
                }
            }
            let system = crate::view::system_of(env, &s.settings, seat);
            let shown = vec![None; positions.len()];
            let cur = positions.len().saturating_sub(1);
            FlowSt { seat, dealer: g.board.dealer, board, system, data_dir: env.data_dir.clone(), positions, cur, shown, serial: 0 }
        };
        *FLOW.lock().unwrap() = Some(st);
        self.flow_show();
    }

    pub fn flow_nav(&self, k: i32) {
        {
            let mut g = FLOW.lock().unwrap();
            let Some(st) = g.as_mut() else { return };
            if k == 0 && st.cur > 0 {
                st.cur -= 1;
            } else if k == 1 && st.cur + 1 < st.positions.len() {
                st.cur += 1;
            }
        }
        self.flow_show();
    }

    pub fn flow_close(&self) {
        *FLOW.lock().unwrap() = None;
        if let Some(w) = self.win.upgrade() {
            w.set_flow_open(false);
            w.invoke_focus_host();
        }
    }

    fn flow_push(&self, shown: Option<&Shown>, nav: String, can_prev: bool, can_next: bool, sub: String, note: String) {
        let Some(w) = self.win.upgrade() else { return };
        let (boxes, segs, heads, vw, vh) = match shown {
            Some(s) => (
                s.drawing.boxes.iter().map(to_box).collect::<Vec<_>>(),
                s.drawing.segs.iter().map(|g| FSeg { x: g.x, y: g.y, w: g.w, h: g.h, hot: g.hot }).collect::<Vec<_>>(),
                s.drawing.heads.iter().map(|h| FHead { x: h.0, y: h.1, hot: h.2 }).collect::<Vec<_>>(),
                s.drawing.w,
                s.drawing.h,
            ),
            None => (vec![], vec![], vec![], 600.0, 200.0),
        };
        w.set_flow_boxes(ModelRc::new(VecModel::from(boxes)));
        w.set_flow_segs(ModelRc::new(VecModel::from(segs)));
        w.set_flow_heads(ModelRc::new(VecModel::from(heads)));
        w.set_flow_vw(vw);
        w.set_flow_vh(vh);
        w.set_flow_hot_x(shown.map(|s| s.drawing.hot_x).unwrap_or(0.0));
        w.set_flow_hot_y(shown.map(|s| s.drawing.hot_y).unwrap_or(0.0));
        w.set_flow_sub(sub.into());
        w.set_flow_note(note.into());
        w.set_flow_nav_text(nav.into());
        w.set_flow_can_prev(can_prev);
        w.set_flow_can_next(can_next);
        w.set_flow_open(true);
    }

    fn flow_show(&self) {
        let job = {
            let mut g = FLOW.lock().unwrap();
            let Some(st) = g.as_mut() else { return };
            let n = st.positions.len();
            if n == 0 {
                drop(g);
                self.flow_push(None, "No call of yours".into(), false, false, String::new(), "You made no call in this auction, so there is no chart for you.".into());
                return;
            }
            let idx = st.positions[st.cur];
            let nav = format!("Call {} of {}: {}", st.cur + 1, n, st.board.auction.get(idx).map(flowtree::call_name).unwrap_or_else(|| "to make now".into()));
            let (cp, cn) = (st.cur > 0, st.cur + 1 < n);
            if let Some(sh) = st.shown[st.cur].clone() {
                drop(g);
                self.flow_push(Some(&sh), nav, cp, cn, sh.sub.clone(), sh.note.clone());
                return;
            }
            st.serial += 1;
            (st.serial, st.cur, idx, st.data_dir.clone(), st.system.clone(), st.board.clone(), st.seat, nav, cp, cn)
        };
        let (serial, cur, idx, dd, system, board, seat, nav, cp, cn) = job;
        self.flow_push(None, nav.clone(), cp, cn, String::new(), "Reading the bidder at this position ...".into());
        let me = self.clone();
        std::thread::spawn(move || {
            let r = draw_position(&dd, &system, &board, seat, idx, SAMPLES);
            let _ = slint::invoke_from_event_loop(move || me.flow_done(serial, cur, r, nav, cp, cn));
        });
    }

    fn flow_done(&self, serial: u64, cur: usize, r: Result<Shown, String>, nav: String, cp: bool, cn: bool) {
        let shown = {
            let mut g = FLOW.lock().unwrap();
            let Some(st) = g.as_mut() else { return };
            if st.serial != serial || st.cur != cur {
                return;
            }
            if let Ok(sh) = &r {
                st.shown[cur] = Some(sh.clone());
            }
            r
        };
        match shown {
            Ok(sh) => self.flow_push(Some(&sh), nav, cp, cn, sh.sub.clone(), sh.note.clone()),
            Err(e) => self.flow_push(None, nav, cp, cn, String::new(), format!("Couldn't build the flowchart: {e}")),
        }
    }

    pub fn flow_shown(&self) -> Option<Shown> {
        let g = FLOW.lock().unwrap();
        let st = g.as_ref()?;
        st.shown.get(st.cur)?.clone()
    }
}
