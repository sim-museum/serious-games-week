// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{Ctl, MainWindow, PadKey, PadPtr, PadRing, State};
use biq_core::game::{self, Phase};
use biq_core::models::*;
use iq_sgwplay::lobby::Outcome;
use iq_sgwplay::pads::{PadEvent, PadInfo, PadSource};
use iq_ui::padnav::LbRb;
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::cell::RefCell;
use std::time::Instant;

pub const STRAINS: [Suit; 5] = [CLUBS, DIAMONDS, HEARTS, SPADES, NOTRUMP];
const STRAIN_TEXT: [&str; 5] = ["\u{2663}", "\u{2666}", "\u{2665}", "\u{2660}", "NT"];

thread_local! {
    static SOURCE: RefCell<Option<Box<dyn PadSource>>> = const { RefCell::new(None) };
    static LOBBY_GRID: RefCell<Option<iq_ui::pointpad::WindowGrid>> = const { RefCell::new(None) };
}

fn lobby_rings(w: &MainWindow, g: &iq_ui::pointpad::WindowGrid) -> ModelRc<PadRing> {
    let rows: Vec<PadRing> = g.rings(w, None).into_iter().map(|r| PadRing { x: r.x, y: r.y, w: r.w, h: r.h, colour: r.colour, label: r.label, kind: r.kind }).collect();
    ModelRc::new(VecModel::from(rows))
}

pub fn set_source(s: Box<dyn PadSource>) {
    SOURCE.with(|c| *c.borrow_mut() = Some(s));
}

pub fn local_pad_id(id: &str) -> String {
    SOURCE.with(|c| c.borrow_mut().as_mut().map(|s| iq_pad::seat::local_id(&mut **s, id)).unwrap_or_else(|| id.to_string()))
}

pub fn stable_pad_id(id: &str) -> String {
    SOURCE.with(|c| c.borrow_mut().as_mut().map(|s| iq_pad::seat::stable_id(&mut **s, id)).unwrap_or_else(|| id.to_string()))
}

fn owner_of(owners: &mut iq_pad::seat::PadOwners, e: &PadEvent) -> iq_pad::seat::Owner {
    SOURCE.with(|c| match c.borrow_mut().as_mut() {
        Some(s) => owners.owner(e, &mut **s),
        None => owners.owner(e, &mut iq_pad::dev::InjectedPads::new()),
    })
}

pub fn pads() -> Vec<PadInfo> {
    SOURCE.with(|c| c.borrow_mut().as_mut().map(|s| s.pads()).unwrap_or_default())
}

fn poll(now: Instant) -> Vec<PadEvent> {
    SOURCE.with(|c| c.borrow_mut().as_mut().map(|s| s.poll(now)).unwrap_or_default())
}

pub struct PadNav {
    pub list: Vec<PadInfo>,
    pub drivers: Vec<String>,
    pub bid: (usize, usize),
    pub last: String,
    pub keys_last: bool,
    pub pointing: bool,
    pub focus: usize,
    pub lbrb: LbRb,
    pub ptr: Option<(Ctx, usize)>,
    pub layer: Option<iq_pad::screen::Dispatcher>,
    pub owners: iq_pad::seat::PadOwners,
}

impl PadNav {
    pub fn new() -> PadNav {
        PadNav { list: vec![], drivers: vec![], bid: (1, 0), last: String::new(), keys_last: false, pointing: false, focus: 0, lbrb: (None, None), ptr: None, layer: Some(crate::padlayer::new_dispatcher()), owners: Default::default() }
    }
}

impl Default for PadNav {
    fn default() -> Self {
        PadNav::new()
    }
}

pub fn bid_move(bid: (usize, usize), name: &str) -> Option<(usize, usize)> {
    let (mut level, mut col) = bid;
    let last = if level == 0 { 2 } else { 4 };
    if (name == "up" && level == 0) || (name == "down" && level == 7) || (name == "left" && col == 0) || (name == "right" && col == last) {
        return None;
    }
    match name {
        "up" => level = level.saturating_sub(1),
        "down" => level = (level + 1).min(7),
        "left" => col = col.saturating_sub(1),
        "right" => col = (col + 1).min(if level == 0 { 2 } else { 4 }),
        _ => return None,
    }
    if level == 0 {
        col = col.min(2);
    }
    Some((level, col))
}

pub fn bid_call(bid: (usize, usize)) -> Bid {
    match bid {
        (0, 0) => game::pass(),
        (0, 1) => game::double(),
        (0, _) => game::redouble(),
        (l, c) => game::level_bid(l as i64, STRAINS[c.min(4)]),
    }
}

pub fn bid_label(bid: (usize, usize)) -> String {
    match bid {
        (0, c) => ["Pass", "Double", "Redouble"][c.min(2)].to_string(),
        (l, c) => format!("{l}{}", STRAIN_TEXT[c.min(4)]),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ctx {
    LeftPrompt,
    Palette,
    Overlay,
    Blunder,
    Busy,
    Panel,
    Eval,
    Files,
    Entry,
    Match,
    MatchEnd,
    Scores,
    Room,
    Compare,
    Analysis,
    Review,
    ScoreDialog,
    Pointing,
    Bidding,
    NextCard,
    Play,
    Table,
}

fn dir(name: &str) -> bool {
    matches!(name, "up" | "down" | "left" | "right")
}

pub(crate) fn toolbar(w: &MainWindow) -> Vec<(bool, String)> {
    vec![
        (w.get_next_deal_enabled(), w.get_next_deal_text().to_string()),
        (w.get_can_next_card(), "Next card".into()),
        (w.get_can_hint(), "Hint".into()),
        (w.get_can_undo(), "Undo".into()),
        (w.get_can_claim(), "Claim".into()),
        (w.get_can_evaluate(), "Evaluate".into()),
        (w.get_autoplay_enabled(), "Autoplay".into()),
        (w.get_can_review(), "Review".into()),
        (true, "Scores".into()),
        (w.get_ai_on() && w.get_ai_can_hint(), "Hint (AI)".into()),
    ]
}

fn stops(w: &MainWindow) -> Vec<usize> {
    toolbar(w).iter().enumerate().filter(|(_, (on, _))| *on).map(|(i, _)| i).collect()
}

pub(crate) fn bidding_turn(w: &MainWindow) -> bool {
    w.get_bidding() && w.get_bidding_open() && w.get_can_pass()
}

fn grid(w: &MainWindow, c: Ctx) -> Vec<Vec<usize>> {
    let rows: Vec<Vec<(usize, bool)>> = match c {
        Ctx::Match => {
            let file = w.get_mc_en_file();
            vec![
                vec![(100, true), (101, true), (102, true), (103, w.get_mc_en_user())],
                vec![(104, w.get_mc_en_start())],
                vec![(105, file), (106, file && !w.get_mc_file().is_empty()), (107, file)],
                vec![(108, true), (109, true), (110, true), (111, true)],
                vec![(112, w.get_mc_en_closed()), (113, w.get_mc_en_fileres()), (114, true)],
                vec![(115, w.get_mc_en_boards())],
                vec![(116, true), (117, true)],
            ]
        }
        Ctx::MatchEnd => vec![vec![(400, true), (401, true), (402, w.get_me_can_new()), (403, true)]],
        Ctx::Blunder => vec![vec![(603, !w.get_bl_tick().is_empty()), (600, true), (601, w.get_bl_sim()), (602, true)]],
        Ctx::ScoreDialog => vec![vec![(700, true), (701, w.get_can_compare()), (702, true)], vec![(703, true), (704, w.get_ai_on()), (705, true)]],
        Ctx::Entry => vec![vec![(500, true), (501, true), (502, true), (503, true)], vec![(504, true), (505, true), (506, true), (507, true)], vec![(508, true)], vec![(509, true), (510, true)]],
        Ctx::Eval => {
            let mut v: Vec<Vec<(usize, bool)>> = (0..4).map(|r| (0..4).map(|c| (200 + c * 4 + r, true)).collect()).collect();
            v.push(vec![(216, true), (217, true), (218, true)]);
            v
        }
        Ctx::Files => {
            let d = w.get_fb_data();
            let mut v: Vec<Vec<(usize, bool)>> = vec![vec![(300, true)]];
            for i in 0..d.places.row_count() {
                v.push(vec![(310 + i, true)]);
            }
            v.push(vec![(301, d.rows.row_count() > 0)]);
            v.push(vec![(302, d.save_mode)]);
            v.push(vec![(303, true), (304, true)]);
            v
        }
        _ => vec![],
    };
    rows.into_iter().map(|r| r.into_iter().filter(|x| x.1).map(|x| x.0).collect::<Vec<_>>()).filter(|r: &Vec<usize>| !r.is_empty()).collect()
}

fn default_stop(c: Ctx, grid: &[Vec<usize>]) -> Option<usize> {
    let want = match c {
        Ctx::Match => 117,
        Ctx::MatchEnd => 403,
        Ctx::Eval => 216,
        Ctx::Entry => 510,
        Ctx::Files => 301,
        Ctx::Blunder => 600,
        Ctx::ScoreDialog => 700,
        _ => 0,
    };
    let flat: Vec<usize> = grid.iter().flatten().copied().collect();
    if flat.contains(&want) {
        Some(want)
    } else {
        flat.first().copied()
    }
}

pub fn stop(s: &State, w: &MainWindow, c: Ctx) -> Option<usize> {
    let g = grid(w, c);
    match s.pad.ptr {
        Some((pc, id)) if pc == c && g.iter().flatten().any(|&x| x == id) => Some(id),
        _ => default_stop(c, &g),
    }
}

fn stop_name(id: usize) -> String {
    let ask = ["North", "East", "South", "West"];
    match id {
        100 => "Deal number".into(),
        101 => "Deal file".into(),
        102 => "Score table".into(),
        103 => "User entered".into(),
        104 => "the starting number (type it)".into(),
        105 => "choose the file".into(),
        106 => "Clear".into(),
        107 => "the start deal (type it)".into(),
        108 => "Rubber".into(),
        109 => "Team (IMP)".into(),
        110 => "Pair (MP)".into(),
        111 => "Keep scoring table".into(),
        112 => "Closed room".into(),
        113 => "Results of file".into(),
        114 => "None or later".into(),
        115 => "the number of boards (type it)".into(),
        116 | 304 | 218 => "Cancel".into(),
        117 | 216 => "Ok".into(),
        200..=215 => format!("{} about {}", ask[(id - 200) / 4], ask[(id - 200) % 4]),
        217 => "Own Hand".into(),
        300 => "Up".into(),
        301 => "the list".into(),
        302 => "the name".into(),
        303 => "Open / Save".into(),
        310..=399 => "the place".into(),
        500..=503 => format!("{} deals", ask[id - 500]),
        504 => "nobody vulnerable".into(),
        505 => "N/S vulnerable".into(),
        506 => "E/W vulnerable".into(),
        507 => "both vulnerable".into(),
        508 => "the deal (type it)".into(),
        509 => "Cancel".into(),
        510 => "Ok".into(),
        400 => "Scoring table".into(),
        401 => "Match control".into(),
        402 => "New match".into(),
        403 => "Close".into(),
        600 if crate::sigwarn::is_open() => crate::sigwarn::PLAY.into(),
        602 if crate::sigwarn::is_open() => crate::sigwarn::OTHER.into(),
        603 => crate::sigwarn::TICK.into(),
        600 => "Hint".into(),
        601 => "Simulate both calls".into(),
        602 => "Cancel".into(),
        700 => "Next deal".into(),
        701 => "Compare".into(),
        702 => "Review".into(),
        703 => "DD review".into(),
        704 => "AI analysis".into(),
        705 => "Close".into(),
        _ => String::new(),
    }
}

fn stop_move(g: &[Vec<usize>], cur: Option<usize>, name: &str) -> Option<usize> {
    if g.is_empty() {
        return None;
    }
    let flat: Vec<usize> = g.iter().flatten().copied().collect();
    let (r, c) = cur.and_then(|id| g.iter().enumerate().find_map(|(r, row)| row.iter().position(|&x| x == id).map(|c| (r, c)))).unwrap_or((0, 0));
    let at = |r: usize, c: usize| g[r][c.min(g[r].len() - 1)];
    Some(match name {
        "up" => at(r.saturating_sub(1), c),
        "down" => at((r + 1).min(g.len() - 1), c),
        "left" | "lb" | "right" | "rb" => {
            let i = flat.iter().position(|&x| Some(x) == cur).unwrap_or(0) as i64;
            let step = if matches!(name, "left" | "lb") { -1 } else { 1 };
            flat[(i + step).clamp(0, flat.len() as i64 - 1) as usize]
        }
        _ => return cur,
    })
}

pub fn bid_ok(s: &State, bid: (usize, usize)) -> bool {
    s.game.as_ref().is_some_and(|g| game::call_is_legal(&g.board.auction, g.board.dealer, &bid_call(bid)))
}

pub fn ctx(s: &State, w: &MainWindow) -> Ctx {
    let done = s.game.as_ref().is_some_and(|g| g.phase == Phase::Done);
    if w.get_lp_open() {
        Ctx::LeftPrompt
    } else if w.get_palette_open() {
        Ctx::Palette
    } else if w.get_overlay_open() || w.get_about_open() {
        Ctx::Overlay
    } else if w.get_bl_open() {
        Ctx::Blunder
    } else if w.get_ai_busy() {
        Ctx::Busy
    } else if panel_open(w) {
        Ctx::Panel
    } else if w.get_eval_open() {
        Ctx::Eval
    } else if w.get_fb_open() {
        Ctx::Files
    } else if w.get_de_open() {
        Ctx::Entry
    } else if w.get_mc_open() {
        Ctx::Match
    } else if w.get_me_open() {
        Ctx::MatchEnd
    } else if w.get_scores_open() {
        Ctx::Scores
    } else if w.get_room_open() {
        Ctx::Room
    } else if s.rooms.compare.is_some() {
        Ctx::Compare
    } else if s.review.is_some() {
        Ctx::Review
    } else if s.an.open {
        Ctx::Analysis
    } else if s.score_open && done {
        Ctx::ScoreDialog
    } else if s.pad.pointing {
        Ctx::Pointing
    } else if bidding_turn(w) {
        Ctx::Bidding
    } else if s.waiting_next {
        Ctx::NextCard
    } else if s.game.as_ref().is_some_and(|g| g.phase == Phase::Play) && (w.get_play_south() || w.get_play_north()) {
        Ctx::Play
    } else {
        Ctx::Table
    }
}

fn text_ctx(c: Ctx) -> bool {
    matches!(c, Ctx::Overlay | Ctx::Panel | Ctx::Match | Ctx::Entry | Ctx::Scores | Ctx::Analysis | Ctx::ScoreDialog)
}

fn panel_open(w: &MainWindow) -> bool {
    w.get_pf_open() || w.get_flow_open() || w.get_lessons_open() || w.get_ea_open() || w.get_rp_open() || w.get_wi_open() || w.get_fm_open()
}

fn commands(s: &State, w: &MainWindow, c: Ctx) -> Vec<(&'static str, &'static str, String)> {
    let v = |a: &'static str, b: &'static str, t: &str| (a, b, t.to_string());
    let cur = if s.rooms.compare.is_some() { 2 } else if s.an.open { 1 } else { 0 };
    let names: Vec<String> = ["Table", "Analysis", "Compare"].iter().enumerate().map(|(i, n)| if i == cur { format!("[{n}]") } else { (*n).to_string() }).collect();
    let screens = v("lb/rb", "LB/RB", &names.join(" "));
    let yscreens = v("y/lb/rb", "Y LB/RB", &names.join(" "));
    let start = v("start", "Start", "commands");
    let done = s.game.as_ref().is_some_and(|g| g.phase == Phase::Done);
    let mut out = match c {
        Ctx::Palette => vec![v("dpad", "D-pad", "choose"), v("a", "A", "run it"), v("b/start", "B", "close")],
        Ctx::Overlay => vec![v("a/b/start", "A/B", "close")],
        Ctx::LeftPrompt => vec![v("dpad", "D-pad", "Continue / Quit"), v("a", "A", if w.get_lp_focus() == 0 { "Continue with computer players" } else { "Quit to the menu" })],
        Ctx::Busy => vec![v("b", "B", "cancel")],
        Ctx::Panel => vec![v("b/start", "B", "close")],
        Ctx::Blunder => {
            let on = stop(s, w, c).map(stop_name).unwrap_or_default();
            vec![v("dpad", "D-pad", "move over the buttons"), v("a", "A", &format!("press {on}")), v("b", "B", if crate::sigwarn::is_open() { crate::sigwarn::OTHER } else if w.get_bl_sim() { "Cancel (re-bid)" } else { "Cancel (pick again)" })]
        }
        Ctx::Eval | Ctx::Files | Ctx::Match | Ctx::MatchEnd | Ctx::Entry => {
            let on = stop(s, w, c).map(stop_name).unwrap_or_default();
            let mut o = vec![v("dpad", "D-pad", "move over the controls (LB/RB: next, previous)"), v("a", "A", &format!("press {on}")), v("b", "B", if c == Ctx::Files { "cancel" } else { "close" })];
            if c == Ctx::Files {
                o.push(v("start", "Start", "use this"));
            }
            o
        }
        Ctx::Scores => vec![v("dpad", "D-pad", "move"), v("a", "A", "open the line"), v("b", "B", "close")],
        Ctx::Room => vec![v("a/start", "A", if w.get_room_host() { "start the game" } else { "take the first free seat" }), v("b", "B", "leave")],
        Ctx::Compare => vec![v("dpad", "D-pad / left stick", "left/right: a card, up/down: a trick"), v("back/a", "View/A", "start / end"), v("lt/rt", "LT/RT", "text smaller / larger"), v("b", "B", "close"), yscreens.clone()],
        Ctx::Analysis => vec![v("dpad", "D-pad", "move the frame over the nine panes"), v("a", "A", "magnify the framed pane (again: back)"), v("b", "B", "back (from a magnified pane, then the table)"), yscreens.clone(), start.clone()],
        Ctx::Review => vec![v("dpad", "D-pad", "step"), v("back/a", "View/A", "start / end"), v("x", "X", "next error"), v("lt/rt", "LT/RT", "text smaller / larger"), v("b", "B", "close"), screens.clone()],
        Ctx::ScoreDialog => {
            let on = match stop(s, w, c) {
                Some(700) => w.get_next_deal_text().to_string(),
                Some(i) => stop_name(i),
                None => String::new(),
            };
            vec![v("dpad", "D-pad", "move over the buttons"), v("a", "A", &format!("press {on}")), v("x", "X", "review"), v("y", "Y", "compare"), v("b", "B", "close"), screens.clone()]
        }
        Ctx::Pointing => vec![v("dpad", "D-pad", "left / right: the buttons, up: back to the table"), v("a", "A", &format!("press {}", toolbar(w).get(s.pad.focus).map_or("", |t| t.1.as_str()))), v("b", "B", "back to the table"), yscreens.clone(), start.clone()],
        Ctx::Bidding => vec![
            v("dpad", "D-pad", "choose a bid (past the edge: the buttons)"),
            v("a", "A", &format!("bid {}{}", bid_label(s.pad.bid), if bid_ok(s, s.pad.bid) { "" } else { " (not allowed now)" })),
            v("x", "X", "Pass"),
            v("y", "Y", "Double"),
            screens.clone(),
            start.clone(),
        ],
        Ctx::NextCard => vec![v("a", "A", "next card"), start.clone(), yscreens.clone()],
        Ctx::Play => vec![v("dpad", "D-pad", "left/right: choose a card (lit), up/down: the buttons"), v("a", "A", "play it"), yscreens.clone(), start.clone()],
        Ctx::Table => vec![v("dpad", "D-pad", "the buttons"), yscreens.clone(), start.clone()],
    };
    if done && matches!(c, Ctx::Table | Ctx::Pointing | Ctx::ScoreDialog) {
        out.push(v("back", "Back", "next board"));
    }
    if text_ctx(c) && crate::viewtext::top_view(w).is_some() {
        out.push(v("lt/rt", "LT/RT", "text smaller / larger"));
    }
    if let Some(h) = crate::padlayer::grid_hint_of(w, s) {
        return vec![v("rs", "Grid", &h)];
    }
    out.push(v("rs", "R3", "pick with the pad"));
    out
}

pub fn key_items(s: &State, w: &MainWindow) -> Vec<(String, String, bool)> {
    let last = s.pad.last.as_str();
    commands(s, w, ctx(s, w))
        .into_iter()
        .map(|(id, label, text)| {
            let lit = !last.is_empty() && (id.split('/').any(|k| k == last) || (id == "dpad" && dir(last)));
            (label.to_string(), text, lit)
        })
        .collect()
}

pub fn push(w: &MainWindow, s: &State) {
    let on_pad = !s.pad.drivers.is_empty() && !s.pad.keys_last;
    w.global::<crate::InputHints>().set_pad(on_pad);
    if !on_pad || s.lobby.is_some() {
        w.set_pad_level(-1);
        w.set_pad_focus(-1);
        w.global::<PadPtr>().set_ptr(-1);
        w.set_pad_keys(ModelRc::new(VecModel::from(Vec::<PadKey>::new())));
        w.set_pad_keys2(ModelRc::new(VecModel::from(Vec::<PadKey>::new())));
        w.set_pad_rings(ModelRc::new(VecModel::from(Vec::<PadRing>::new())));
        if s.lobby.is_none() {
            w.set_pad_grid_rings(ModelRc::new(VecModel::from(Vec::<PadRing>::new())));
        }
        return;
    }
    let grid: Vec<PadRing> = iq_ui::pad::ring_views(&crate::padlayer::grid_rings_of(w, s))
        .into_iter()
        .map(|r| PadRing { x: r.x, y: r.y, w: r.w, h: r.h, colour: r.colour, label: r.label, kind: r.kind })
        .collect();
    w.set_pad_grid_rings(ModelRc::new(VecModel::from(grid)));
    let rings: Vec<PadRing> = iq_ui::pad::ring_views(&crate::padlayer::rings_of(w, s))
        .into_iter()
        .map(|r| PadRing { x: r.x, y: r.y, w: r.w, h: r.h, colour: r.colour, label: r.label, kind: r.kind })
        .collect();
    w.set_pad_rings(ModelRc::new(VecModel::from(rings)));
    let c = ctx(s, w);
    if c == Ctx::Bidding {
        w.set_pad_level(s.pad.bid.0 as i32);
        w.set_pad_col(s.pad.bid.1 as i32);
    } else {
        w.set_pad_level(-1);
    }
    w.set_pad_focus(if c == Ctx::Pointing { s.pad.focus as i32 } else { -1 });
    w.set_pad_ok(bid_ok(s, s.pad.bid));
    let (_, _, colour, _) = crate::padlayer::seat_look(s);
    w.global::<PadPtr>().set_colour(slint::Color::from_rgb_u8((colour >> 16) as u8, (colour >> 8) as u8, colour as u8));
    w.global::<PadPtr>().set_ptr(if c == Ctx::LeftPrompt { 990 + w.get_lp_focus() } else if matches!(c, Ctx::Eval | Ctx::Files | Ctx::Match | Ctx::MatchEnd | Ctx::Entry | Ctx::Blunder | Ctx::ScoreDialog) { stop(s, w, c).map(|i| i as i32).unwrap_or(-1) } else { -1 });
    let items: Vec<(String, String, bool)> = key_items(s, w);
    let sz = w.window().size().to_logical(w.window().scale_factor());
    let (one, two) = split_rows(&items, sz.width);
    let model = |v: &[(String, String, bool)]| -> ModelRc<PadKey> { ModelRc::new(VecModel::from(v.iter().map(|(k, t, lit)| PadKey { key: k.into(), text: t.into(), lit: *lit }).collect::<Vec<_>>())) };
    w.set_pad_keys(model(&one));
    w.set_pad_keys2(model(&two));
}

impl Ctl {
    pub fn pad_attach(&self, path: &str) {
        let given = path.to_string();
        let path = &local_pad_id(path);
        let mut s = self.shared.lock().unwrap();
        s.pad.owners.add_mine(&given);
        s.pad.owners.add_mine(path);
        if !path.is_empty() && !s.pad.drivers.iter().any(|p| p == path) {
            s.pad.drivers.push(path.to_string());
        }
    }

    pub fn pad_detach_all(&self) {
        let mut s = self.shared.lock().unwrap();
        s.pad.drivers.clear();
        s.pad.owners.reset();
        s.pad.pointing = false;
        s.pad.bid = (1, 0);
        s.pad.last.clear();
        s.pad.layer = Some(crate::padlayer::new_dispatcher());
    }

    pub fn pad_tick(&self, now: Instant) -> bool {
        let mut changed = false;
        let infos = pads();
        {
            let mut s = self.shared.lock().unwrap();
            if infos != s.pad.list {
                s.pad.list = infos.clone();
                s.pad.owners.pads_changed();
                if let Some(l) = s.lobby.as_mut() {
                    l.set_pads(infos);
                }
                changed = true;
            }
        }
        for e in poll(now) {
            changed |= self.pad_event(e, now);
        }
        if let Some(w) = self.win.upgrade() {
            changed |= self.pad_layer_tick(&w, now);
            changed |= self.lobby_grid_tick(&w, now);
        }
        if changed {
            self.show();
        }
        changed
    }

    pub fn start_pad_timer(&self) {
        let me = self.clone();
        let t = slint::Timer::default();
        t.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(33), move || {
            me.pad_tick(Instant::now());
        });
        std::mem::forget(t);
    }

    pub fn pad_event(&self, e: PadEvent, now: Instant) -> bool {
        let Some(w) = self.win.upgrade() else { return false };
        let owner = {
            let mut s = self.shared.lock().unwrap();
            let o = owner_of(&mut s.pad.owners, &e);
            if o == iq_pad::seat::Owner::Other || (o == iq_pad::seat::Owner::Free && s.pad.owners.exclusive()) {
                return false;
            }
            o
        };
        if let Some(l) = crate::analog_live::current()
            && l.pad(&e)
        {
            return true;
        }
        let lobby_open = self.shared.lock().unwrap().lobby.is_some();
        if lobby_open {
            if self.lobby_grid_feed(&w, &e, now) {
                return true;
            }
            let outcome = {
                let mut s = self.shared.lock().unwrap();
                s.lobby.as_mut().map_or(Outcome::None, |l| l.pad_pressed(&e.pad, &e.name, e.repeat))
            };
            match outcome {
                Outcome::Accept => self.lobby_finish(),
                Outcome::Cancel => self.close_lobby(),
                Outcome::None => {}
            }
            return true;
        }
        let mine = {
            let mut s = self.shared.lock().unwrap();
            let mine = owner == iq_pad::seat::Owner::Mine;
            if mine && !e.repeat && e.stick().is_none() {
                s.pad.last = e.name.clone();
                s.pad.keys_last = false;
            }
            mine
        };
        if !mine {
            return false;
        }
        if crate::toolwin::pad(&e) {
            return true;
        }
        self.pad_layer(&w, &e.pad, &e.name, e.repeat, now);
        true
    }

    fn lobby_grid_feed(&self, w: &MainWindow, e: &PadEvent, now: Instant) -> bool {
        let taken = LOBBY_GRID.with(|g| g.borrow_mut().take()).unwrap_or_default();
        let mut g = taken;
        let colour = crate::youare::COLOURS[2];
        let took = g.feed(w, None, e, colour, now);
        let rings = lobby_rings(w, &g);
        LOBBY_GRID.with(|c| *c.borrow_mut() = Some(g));
        if took {
            w.set_pad_grid_rings(rings);
        }
        took
    }

    fn lobby_grid_tick(&self, w: &MainWindow, now: Instant) -> bool {
        if self.shared.lock().unwrap().lobby.is_none() {
            return false;
        }
        let taken = LOBBY_GRID.with(|g| g.borrow_mut().take());
        let Some(mut g) = taken else { return false };
        let changed = g.open() && g.tick(w, None, now);
        if changed {
            w.set_pad_grid_rings(lobby_rings(w, &g));
        }
        LOBBY_GRID.with(|c| *c.borrow_mut() = Some(g));
        changed
    }

    fn pad_pointing(&self, on: bool, w: &MainWindow) {
        let first = stops(w).first().copied().unwrap_or(0);
        let mut s = self.shared.lock().unwrap();
        s.pad.pointing = on;
        if on && !stops(w).contains(&s.pad.focus) {
            s.pad.focus = first;
        }
    }

    fn pad_screen_step(&self, d: i64) {
        let (cur, avail) = {
            let s = self.shared.lock().unwrap();
            let cur = if s.rooms.compare.is_some() {
                2
            } else if s.an.open {
                1
            } else {
                0
            };
            (cur, [true, s.game.is_some(), s.can_compare()])
        };
        let mut i = cur;
        for _ in 0..3 {
            i = ((i as i64 + 3 + d) % 3) as usize;
            if avail[i] {
                break;
            }
        }
        self.pad_screen_go(cur, i);
    }

    pub(crate) fn pad_screen_go(&self, cur: usize, i: usize) {
        if i == cur {
            return;
        }
        match cur {
            1 => self.an_show(false),
            2 => self.close_compare(),
            _ => {}
        }
        match i {
            0 => self.close_score(),
            1 => self.an_show(true),
            _ => self.open_compare(),
        }
    }

    pub(crate) fn pad_ctx_press(&self, w: &MainWindow, name: &str, repeat: bool) {
        if repeat && !dir(name) {
            return;
        }
        let c = {
            let s = self.shared.lock().unwrap();
            ctx(&s, w)
        };
        let step = match name {
            "up" | "left" | "lb" => -1,
            "down" | "right" | "rb" => 1,
            "lt" => -8,
            "rt" => 8,
            _ => 0,
        };
        if matches!(name, "lb" | "rb") && matches!(c, Ctx::Table | Ctx::Bidding | Ctx::NextCard | Ctx::Play | Ctx::Pointing | Ctx::Review | Ctx::Compare | Ctx::Analysis | Ctx::ScoreDialog) {
            self.pad_screen_step(step as i64);
            self.show();
            return;
        }
        if matches!(name, "lt" | "rt") && text_ctx(c) {
            if let Some(view) = crate::viewtext::top_view(w) {
                if crate::viewtext::view_step(w, view, if name == "rt" { 1 } else { -1 }) && view == "analysis" {
                    self.show();
                }
                return;
            }
        }
        match c {
            Ctx::Palette => match name {
                "up" | "left" | "lb" | "down" | "right" | "rb" | "lt" | "rt" => w.invoke_palette_navigate(step),
                "a" => w.invoke_palette_activate(-1),
                "b" | "start" => w.invoke_palette_close(),
                _ => {}
            },
            Ctx::LeftPrompt => match name {
                "up" | "down" | "left" | "right" => w.set_lp_focus(1 - w.get_lp_focus()),
                "a" => {
                    let cont = w.get_lp_focus() == 0;
                    self.left_choose(cont);
                    return;
                }
                _ => {}
            },
            Ctx::Overlay => {
                if matches!(name, "a" | "b" | "start") {
                    w.set_overlay_open(false);
                    w.set_overlay_rich(Default::default());
                    w.set_about_open(false);
                    w.invoke_focus_host();
                }
            }
            Ctx::Busy => {
                if name == "b" {
                    self.ai_cancel();
                }
            }
            Ctx::Eval | Ctx::Files | Ctx::Match | Ctx::MatchEnd | Ctx::Entry | Ctx::Blunder => self.pad_box(w, c, name),
            Ctx::Panel => {
                if matches!(name, "b" | "start") {
                    self.panel_close(w);
                }
            }
            Ctx::Scores => match name {
                "b" | "start" => {
                    if w.get_sc_names_open() {
                        self.scores_names_cancel();
                    } else {
                        self.close_scores();
                    }
                }
                "up" => {
                    self.scores_key(false, true, false, false);
                }
                "down" => {
                    self.scores_key(false, false, true, false);
                }
                "a" => {
                    self.scores_key(false, false, false, true);
                }
                _ => {}
            },
            Ctx::Room => match name {
                "a" | "start" => {
                    if w.get_room_host() {
                        self.room_start();
                    } else {
                        let seats = w.get_room_seats();
                        if let Some(i) = (0..seats.row_count()).find(|i| seats.row_data(*i).is_some_and(|r| r.state == 0)) {
                            self.room_seat(i);
                        }
                    }
                }
                "b" => self.room_cancel(),
                _ => {}
            },
            Ctx::Compare => {
                let k = match name {
                    "up" => Some(1),
                    "left" => Some(2),
                    "right" => Some(3),
                    "down" => Some(4),
                    "back" => Some(0),
                    "a" => Some(5),
                    _ => None,
                };
                if matches!(name, "lt" | "rt") {
                    crate::viewtext::compare_step(w, if name == "rt" { 1 } else { -1 });
                } else if let Some(k) = k {
                    self.compare_nav(k);
                    cmp_flash(w, k);
                } else if name == "b" {
                    self.close_compare();
                } else if name == "start" {
                    self.open_palette();
                }
            }
            Ctx::Analysis => {
                if !self.an_pad(w, name) && name == "start" {
                    self.open_palette();
                }
            }
            Ctx::Review => {
                let k = match name {
                    "up" => Some(1),
                    "left" => Some(2),
                    "right" => Some(3),
                    "down" => Some(4),
                    "back" => Some(0),
                    "a" => Some(5),
                    "x" => Some(6),
                    _ => None,
                };
                if matches!(name, "lt" | "rt") {
                    crate::viewtext::review_step(w, if name == "rt" { 1 } else { -1 });
                } else if let Some(k) = k {
                    self.review_nav(k);
                } else if name == "b" {
                    self.close_review();
                } else if name == "start" {
                    self.open_palette();
                }
            }
            Ctx::ScoreDialog => match name {
                "a" => {
                    let cur = stop(&self.shared.lock().unwrap(), w, c);
                    if let Some(id) = cur {
                        self.stop_press(w, id);
                    }
                }
                "up" | "down" | "left" | "right" => {
                    let (cur, g) = {
                        let s = self.shared.lock().unwrap();
                        (stop(&s, w, c), grid(w, c))
                    };
                    if let Some(id) = stop_move(&g, cur, name) {
                        self.shared.lock().unwrap().pad.ptr = Some((c, id));
                    }
                }
                "back" => {
                    if !self.guest_deal_blocked() {
                        w.invoke_new_deal()
                    }
                }
                "b" => self.close_score(),
                "x" => self.open_review(false),
                "y" => {
                    if self.shared.lock().unwrap().can_compare() {
                        self.open_compare();
                    }
                }
                "start" => self.open_palette(),
                _ => {}
            },
            Ctx::Pointing => {
                let st = stops(w);
                let cur = self.shared.lock().unwrap().pad.focus;
                match name {
                    "up" => self.pad_pointing(false, w),
                    "left" | "down" | "right" => {
                        if let Some(p) = st.iter().position(|&i| i == cur).or(Some(0)).filter(|_| !st.is_empty()) {
                            let n = st.len() as i64;
                            let np = (p as i64 + if name == "left" { -1 } else { 1 }).clamp(0, n - 1) as usize;
                            self.shared.lock().unwrap().pad.focus = st[np];
                        }
                    }
                    "a" => {
                        if st.contains(&cur) {
                            self.pad_button(w, cur);
                        }
                    }
                    "b" => self.pad_pointing(false, w),
                    "start" => self.open_palette(),
                    _ => {}
                }
            }
            Ctx::Bidding => {
                let bid = self.shared.lock().unwrap().pad.bid;
                match name {
                    "up" | "down" | "left" | "right" => match bid_move(bid, name) {
                        Some(b) => self.shared.lock().unwrap().pad.bid = b,
                        None => self.pad_pointing(true, w),
                    },
                    "a" => {
                        let ok = bid_ok(&self.shared.lock().unwrap(), bid);
                        if ok {
                            self.human_call(bid_call(bid));
                        } else {
                            self.shared.lock().unwrap().note.status = format!("{} is not a legal call now: move the frame to a lit one.", bid_label(bid));
                        }
                    }
                    "x" => self.human_call(game::pass()),
                    "y" => {
                        let (can_x, can_xx) = {
                            let s = self.shared.lock().unwrap();
                            s.game.as_ref().map(|g| (game::call_is_legal(&g.board.auction, g.board.dealer, &game::double()), game::call_is_legal(&g.board.auction, g.board.dealer, &game::redouble()))).unwrap_or((false, false))
                        };
                        if can_x {
                            self.human_call(game::double());
                        } else if can_xx {
                            self.human_call(game::redouble());
                        }
                    }
                    "start" => self.open_palette(),
                    _ => {}
                }
            }
            Ctx::NextCard => match name {
                "a" => self.next_card(),
                "start" => self.open_palette(),
                _ if dir(name) => self.pad_pointing(true, w),
                _ => {}
            },
            Ctx::Play => match name {
                "left" => {
                    self.play_key("", true, false, false, false);
                }
                "right" => {
                    self.play_key("", false, true, false, false);
                }
                "a" => {
                    if self.shared.lock().unwrap().sel.is_none() {
                        self.play_key("", false, true, false, false);
                    }
                    self.play_key("", false, false, true, false);
                }
                "up" | "down" => self.pad_pointing(true, w),
                "start" => self.open_palette(),
                _ => {}
            },
            Ctx::Table => match name {
                "start" => self.open_palette(),
                "back" => {
                    let done = self.shared.lock().unwrap().game.as_ref().is_some_and(|g| g.phase == Phase::Done);
                    if done {
                        w.invoke_new_deal();
                    }
                }
                _ if dir(name) => self.pad_pointing(true, w),
                _ => {}
            },
        }
        self.show();
    }

    fn pad_box(&self, w: &MainWindow, c: Ctx, name: &str) {
        let (cur, g) = {
            let s = self.shared.lock().unwrap();
            (stop(&s, w, c), grid(w, c))
        };
        let close = |me: &Ctl| match c {
            Ctx::Match => w.invoke_mc_cancel(),
            Ctx::Entry => w.invoke_de_cancel(),
            Ctx::MatchEnd => w.invoke_me_close(),
            Ctx::Eval => me.close_eval(),
            Ctx::Blunder => w.invoke_bl_act(2),
            _ => w.invoke_fb_cancel(),
        };
        match name {
            "b" => close(self),
            "start" => {
                if c == Ctx::Files {
                    w.invoke_fb_choose();
                } else {
                    close(self);
                }
            }
            "a" => {
                if let Some(id) = cur {
                    self.stop_press(w, id);
                }
            }
            _ => {
                if c == Ctx::Files && cur == Some(301) {
                    let d = w.get_fb_data();
                    let n = d.rows.row_count() as i32;
                    let sel = d.selected;
                    let list_step = match name {
                        "up" | "left" if sel > 0 => Some(-1),
                        "down" | "right" if sel < n - 1 => Some(1),
                        "lt" => Some(-8),
                        "rt" => Some(8),
                        _ => None,
                    };
                    if let Some(k) = list_step {
                        w.invoke_fb_navigate(k);
                        return;
                    }
                }
                if let Some(id) = stop_move(&g, cur, name) {
                    self.shared.lock().unwrap().pad.ptr = Some((c, id));
                }
            }
        }
    }

    fn stop_press(&self, w: &MainWindow, id: usize) {
        match id {
            100..=103 => w.invoke_mc_pick(0, (id - 100) as i32),
            105 => w.invoke_mc_pick_file(),
            106 => w.invoke_mc_clear_file(),
            108..=110 => w.invoke_mc_pick(1, (id - 108) as i32),
            111 => w.invoke_mc_pick(3, if w.get_mc_keep() { 0 } else { 1 }),
            112..=114 => w.invoke_mc_pick(2, (id - 112) as i32),
            116 => w.invoke_mc_cancel(),
            117 => w.invoke_mc_ok(w.get_mc_start(), w.get_mc_index(), w.get_mc_boards()),
            200..=215 => w.set_eval_sel((id - 200) as i32),
            216 => w.invoke_eval_ok(),
            217 => w.invoke_eval_own(),
            218 => w.invoke_eval_cancel(),
            300 => w.invoke_fb_up(),
            301 => w.invoke_fb_activate(),
            302 | 303 => w.invoke_fb_choose(),
            304 => w.invoke_fb_cancel(),
            310..=399 => w.invoke_fb_place((id - 310) as i32),
            500..=503 => w.invoke_de_pick(0, (id - 500) as i32),
            504..=507 => w.invoke_de_pick(1, (id - 504) as i32),
            509 => w.invoke_de_cancel(),
            510 => w.invoke_de_ok(w.get_de_board(), w.get_de_text()),
            400 => w.invoke_me_scores(),
            401 => w.invoke_me_control(),
            402 => w.invoke_me_new(),
            403 => w.invoke_me_close(),
            600..=602 => w.invoke_bl_act((id - 600) as i32),
            603 => w.set_bl_tick_on(!w.get_bl_tick_on()),
            700 => {
                if !self.guest_deal_blocked() {
                    w.invoke_new_deal()
                }
            }
            701 => w.invoke_compare(),
            702 => w.invoke_review(),
            703 => w.invoke_dd_review(),
            704 => w.invoke_ai_analysis(),
            705 => w.invoke_score_close(),
            _ => {}
        }
    }

    fn panel_close(&self, w: &MainWindow) {
        if w.get_pf_open() {
            w.invoke_pf_close();
        } else if w.get_wi_open() {
            w.invoke_wi_close();
        } else if w.get_ea_open() {
            w.invoke_ea_close();
        } else if w.get_lessons_open() {
            w.invoke_lessons_close();
        } else if w.get_flow_open() {
            w.invoke_flow_close();
        } else if w.get_rp_open() {
            w.invoke_rp_cancel();
        } else if w.get_fm_open() {
            self.fm_close();
        }
    }

    pub fn guest_deal_blocked(&self) -> bool {
        let s = self.shared.lock().unwrap();
        crate::padlayer::is_guest(&s) && s.net.is_none()
    }

    pub(crate) fn pad_button(&self, w: &MainWindow, i: usize) {
        match i {
            0 => {
                if !self.guest_deal_blocked() {
                    w.invoke_new_deal()
                }
            }
            1 => w.invoke_next_card(),
            2 => w.invoke_hint(),
            3 => w.invoke_undo(),
            4 => w.invoke_claim(),
            5 => w.invoke_evaluate(),
            6 => w.invoke_autoplay(),
            7 => w.invoke_review(),
            8 => w.invoke_scores(),
            _ => w.invoke_ai_hint(),
        }
    }
}

thread_local! {
    static CMP_FLASH: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

pub(crate) fn cmp_flash(w: &MainWindow, k: i32) {
    w.set_cmp_lit(k);
    let serial = CMP_FLASH.with(|c| {
        c.set(c.get() + 1);
        c.get()
    });
    let ww = w.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(CMP_FLASH_MS), move || {
        if CMP_FLASH.with(|c| c.get()) == serial {
            if let Some(w) = ww.upgrade() {
                w.set_cmp_lit(-1);
            }
        }
    });
}

pub const CMP_FLASH_MS: u64 = 700;

pub fn split_rows(items: &[(String, String, bool)], width: f32) -> (Vec<(String, String, bool)>, Vec<(String, String, bool)>) {
    let est = |it: &(String, String, bool)| (it.0.chars().count() + 2 + it.1.chars().count()) as f32 * 7.0 + 14.0 + 14.0;
    let lead = 10.0 + 30.0 + 14.0;
    let total: f32 = lead + items.iter().map(est).sum::<f32>();
    if total <= width - 10.0 {
        return (items.to_vec(), vec![]);
    }
    let mut x = lead;
    let mut cut = items.len();
    for (i, it) in items.iter().enumerate() {
        x += est(it);
        if x > width - 10.0 {
            cut = i.max(1);
            break;
        }
    }
    (items[..cut].to_vec(), items[cut..].to_vec())
}
