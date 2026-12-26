// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_core::models::*;
use iq_common::aids::{AidBoard, AidDef, AidVisibility, NOT_TOLD};

use crate::together::Role;
use crate::State;

pub const BRIDGE_AIDS: [AidDef; 7] = [
    AidDef { id: "all_hands", label: "open all hands" },
    AidDef { id: "hint", label: "hint" },
    AidDef { id: "ai_hint", label: "AI hint" },
    AidDef { id: "infer", label: "auction inferences" },
    AidDef { id: "sig_warn", label: "signal warning" },
    AidDef { id: "evaluate", label: "Evaluate during the board" },
    AidDef { id: "check_actions", label: "weak call or card warning" },
];

pub const VISIBILITY: AidVisibility = AidVisibility::AfterGame;

pub const RULED_OFF: &str = "The host has turned aids off.";

fn key(seat: Seat) -> String {
    seat_to_char(seat).to_string()
}

pub fn my_ids(s: &State) -> Vec<String> {
    if s.game.as_ref().is_some_and(|g| g.phase == Phase::Done) {
        return vec![];
    }
    let on = [
        (s.pf.extra.all_hands == Some(s.epoch), "all_hands"),
        (!s.note.hint.is_empty() && !s.note.hint.starts_with(RULED_OFF) && !s.note.hint.starts_with(EVAL_NOTE), "hint"),
        (s.ai_hint_on, "ai_hint"),
        (s.fm.u.infer_on, "infer"),
        (s.pf.extra.sig_warn, "sig_warn"),
        (s.eval_on, "evaluate"),
        (crate::blunder::enabled(s), "check_actions"),
    ];
    on.iter().filter(|(x, _)| *x).map(|(_, k)| k.to_string()).collect()
}

pub fn ruled_off(s: &State) -> bool {
    match s.net.as_ref().map(|n| &n.role) {
        Some(Role::Host(h)) => h.table.aids_off,
        Some(Role::Guest(g)) => g.table.aids_off == Some(true),
        None => false,
    }
}

pub fn rule_shown(s: &State) -> i32 {
    match s.net.as_ref().map(|n| &n.role) {
        Some(Role::Host(h)) => if h.table.aids_off { 2 } else { 1 },
        Some(Role::Guest(g)) => match g.table.aids_off {
            Some(true) => 2,
            Some(false) => 1,
            None => 0,
        },
        None => 0,
    }
}

pub fn set_rule(s: &mut State, off: bool) {
    if let Some(Role::Host(h)) = s.net.as_mut().map(|n| &mut n.role) {
        h.table.aids_off = off;
    }
    sync(s);
}

pub const EVAL_NOTE: &str = "Evaluate: ";

pub const EVAL_OWN: &str = "at a network table it asks as your own seat during the board (what you can know); any seat after the board.";

fn obey(s: &mut State) {
    if s.aids_kept.is_none() {
        s.aids_kept = Some(s.pf.extra.sig_warn);
    }
    s.pf.extra.all_hands = None;
    s.fm.u.infer_on = false;
    s.pf.extra.sig_warn = false;
    s.ai_hint_on = false;
    s.eval_on = false;
    crate::blunder::table_off();
    if !s.note.hint.is_empty() {
        s.note.hint.clear();
    }
}

pub fn sync(s: &mut State) {
    if s.net.is_none() {
        if let Some(sig_warn) = s.aids_kept.take() {
            s.pf.extra.sig_warn = sig_warn;
            crate::blunder::table_restore();
        }
        return;
    }
    if s.aids_kept.is_none() {
        obey(s);
    }
    if ruled_off(s) && !my_ids(s).is_empty() {
        obey(s);
    }
    let mine = my_ids(s);
    let me_name = s.net.as_ref().map(|n| n.name.clone()).unwrap_or_default();
    let who = s.net.as_ref().map(|n| n.who()).unwrap_or_default();
    let mut people: Vec<(Seat, String, Option<Vec<String>>)> = vec![];
    let mut off = false;
    match s.net.as_mut().map(|n| &mut n.role) {
        Some(Role::Host(h)) => {
            let name_of = |seat: Seat| who[seat as usize].clone();
            let table = h.table.table_aids(Some((me_name.clone(), mine.clone())), &name_of);
            h.table.sync_aids(&table);
            off = h.table.aids_off;
            if let Some(l) = h.table.local {
                people.push((l, me_name.clone(), Some(mine.clone())));
            }
            for seat in h.table.server.guest_seats() {
                people.push((seat, who[seat as usize].clone(), h.table.seat_aids.get(&seat).cloned()));
            }
        }
        Some(Role::Guest(g)) => {
            if g.connected && g.table.rules.is_some() && s.aid_sent.as_ref() != Some(&mine) && g.guest.send(&biq_net::protocol::make_my_aids(&mine)) {
                s.aid_sent = Some(mine.clone());
            }
            off = g.table.aids_off == Some(true);
            let my_seat = g.seat;
            if let Some(m) = my_seat {
                people.push((m, me_name.clone(), Some(mine.clone())));
            }
            for (c, n) in &g.people {
                let Some(seat) = seat_from_char(*c) else { continue };
                let Some(n) = n.clone().filter(|n| n != crate::together::COMPUTER) else { continue };
                if Some(seat) == my_seat {
                    continue;
                }
                let told = g.table.aids.iter().find(|(st, _, _)| *st == seat).map(|(_, _, ids)| ids.clone());
                people.push((seat, n, told.or_else(|| g.table.aids_off.map(|_| vec![]))));
            }
        }
        None => {}
    }
    let (board, moment) = moment_of(s);
    if s.game.is_none() {
        return;
    }
    if s.aid_board.defs().is_empty() {
        s.aid_board = AidBoard::new(&BRIDGE_AIDS).with_visibility(VISIBILITY);
        s.aid_board.set_moment(board, &moment);
        s.aid_board.restart(board);
    }
    s.aid_board.set_moment(board, &moment);
    let keys: Vec<String> = people.iter().map(|(st, _, _)| key(*st)).collect();
    s.aid_board.keep_seats(&keys.iter().map(|k| k.as_str()).collect::<Vec<_>>());
    let colours = s.net.as_ref().map(|n| match &n.role {
        Role::Guest(g) => g.colours.clone(),
        Role::Host(h) => h.table.server.seat_colours(),
    });
    for (seat, name, told) in people {
        let c = colours.as_ref().and_then(|v| v.iter().find(|(ch, _)| seat_from_char(*ch) == Some(seat)).map(|(_, c)| c.clone())).unwrap_or_default();
        let c = if Some(seat) == s.net.as_ref().and_then(|n| if let Role::Host(h) = &n.role { h.table.local } else { None }) && c.is_empty() { s.me_colour.clone() } else { c };
        let rgb = iq_sgwplay::seats::colour_rgb(&c).map(|(r, g, b)| [r, g, b]).unwrap_or([86, 180, 233]);
        s.aid_board.set_seat(&key(seat), if name.is_empty() { SEAT_NAMES_PLAIN[seat as usize % 4] } else { &name }, rgb);
        s.aid_board.tell(&key(seat), told.map(|v| v.into_iter().collect()));
    }
    s.aid_board.set_host_off(off);
}

const SEAT_NAMES_PLAIN: [&str; 4] = ["North", "East", "South", "West"];

fn moment_of(s: &State) -> (u64, String) {
    let Some(g) = s.game.as_ref() else { return (0, String::new()) };
    let n = g.board.board_number.max(0) as u64;
    let words = match g.phase {
        Phase::Bidding => format!("board {n}, the auction (call {})", g.board.auction.len() + 1),
        Phase::Play => format!("board {n}, trick {}", g.board.tricks.len() + 1),
        Phase::Done => format!("after board {n}"),
    };
    (n, words)
}

pub fn viewer(s: &State) -> String {
    match s.net.as_ref().map(|n| &n.role) {
        Some(Role::Host(h)) => h.table.local.map(key).unwrap_or_default(),
        Some(Role::Guest(g)) => g.seat.map(key).unwrap_or_default(),
        None => String::new(),
    }
}

pub fn who(s: &State) -> [String; 4] {
    let mut v: [String; 4] = Default::default();
    for st in s.aid_board.seats() {
        if let Some(seat) = st.key.chars().next().and_then(seat_from_char) {
            v[seat as usize % 4] = st.name.clone();
        }
    }
    v
}

pub fn report(s: &State) -> Vec<String> {
    if s.aid_board.seats().is_empty() {
        return vec![];
    }
    let end = s.game.as_ref().map(|g| g.board.board_number.max(0) as u64).unwrap_or(0);
    let mut v = vec![format!("Aids used: {}.", s.aid_board.report_lines(end, "boards").join("; "))];
    let t: Vec<String> = s.aid_board.timeline().into_iter().map(|l| l.text).collect();
    if !t.is_empty() {
        v.push(format!("When: {}.", t.join("; ")));
    }
    v
}

pub fn push(w: &crate::MainWindow, s: &State) {
    use crate::{AidBadge, AidStripRow};
    use slint::{ModelRc, SharedString, VecModel};
    if s.net.is_none() || s.aid_board.seats().is_empty() {
        w.set_aid_badges(ModelRc::default());
        w.set_aid_rows(ModelRc::default());
    } else {
        let v = viewer(s);
        w.set_aid_badges(iq_ui::aid_badges!(&s.aid_board, &v, AidBadge));
        w.set_aid_rows(iq_ui::aid_strip!(&s.aid_board, &v, AidStripRow));
    }
    let who = who(s);
    w.set_aid_who(ModelRc::new(VecModel::from(who.iter().map(|n| SharedString::from(n.as_str())).collect::<Vec<_>>())));
    w.set_room_aids_rule(rule_shown(s));
    w.set_score_aids(after_text(s).into());
}

pub fn board_report(s: &State) -> Vec<String> {
    if s.aid_board.seats().is_empty() {
        return vec![];
    }
    let n = s.game.as_ref().map(|g| g.board.board_number.max(0) as u64).unwrap_or(0);
    let mut v: Vec<String> = s.aid_board.timeline().into_iter().filter(|l| l.from <= n && l.to.unwrap_or(u64::MAX) >= n).map(|l| format!("{}.", l.text)).collect();
    if v.is_empty() {
        v.push("Nobody used an aid in this board.".into());
    }
    v.push(format!("So far: {}.", s.aid_board.report_lines(n, "boards").join("; ")));
    v
}

pub fn new_deal(s: &mut State) {
    if s.net.is_none() {
        return;
    }
    if !my_ids(s).is_empty() || s.pf.extra.sig_warn || crate::blunder::enabled(s) {
        obey(s);
    }
    match s.net.as_mut().map(|n| &mut n.role) {
        Some(Role::Host(h)) => h.table.seat_aids.values_mut().for_each(|v| v.clear()),
        Some(Role::Guest(g)) => g.table.aids.iter_mut().for_each(|(_, _, ids)| ids.clear()),
        None => {}
    }
    let told: Vec<String> = s.aid_board.seats().iter().filter(|st| !s.aid_board.shown_of(&st.key).contains(NOT_TOLD)).map(|st| st.key.clone()).collect();
    for k in told {
        s.aid_board.tell(&k, Some(Default::default()));
    }
}

pub fn after_text(s: &State) -> String {
    if s.net.is_none() || !s.game.as_ref().is_some_and(|g| g.phase == Phase::Done) {
        return String::new();
    }
    let v: Vec<String> = board_report(s).into_iter().filter(|l| !l.starts_with("So far: ")).collect();
    if v.is_empty() {
        return String::new();
    }
    format!("Aids used: {}", v.join("\n"))
}

pub const AFTER_BOARD: &str = "At a network table this waits until the board is over: no one sees a hidden hand during play.";

pub fn board_on(s: &State) -> bool {
    s.net.is_some() && s.game.as_ref().is_some_and(|g| g.phase != Phase::Done)
}

pub fn other_people(s: &State) -> [bool; 4] {
    let mut v = [false; 4];
    match s.net.as_ref().map(|n| &n.role) {
        Some(Role::Host(h)) => {
            for seat in h.table.server.guest_seats() {
                v[seat as usize % 4] = true;
            }
        }
        Some(Role::Guest(g)) => {
            for (c, n) in &g.people {
                let Some(seat) = seat_from_char(*c) else { continue };
                if Some(seat) != g.seat && n.as_deref().is_some_and(|n| n != crate::together::COMPUTER) {
                    v[seat as usize % 4] = true;
                }
            }
        }
        None => {}
    }
    v
}

pub fn secret_seats(s: &State) -> [bool; 4] {
    let mut v = [false; 4];
    if !board_on(s) {
        return v;
    }
    let Some(g) = s.game.as_ref() else { return v };
    let others = other_people(s);
    for seat in 0..4u8 {
        let seen = seat == g.human || g.human_plays(seat) || (g.dummy() == Some(seat) && g.dummy_exposed());
        v[seat as usize] = others[seat as usize] && !seen;
    }
    v
}

pub fn public_board(s: &State, b: &BoardState) -> BoardState {
    let sec = secret_seats(s);
    let mut b = b.clone();
    for seat in 0..4 {
        if sec[seat] {
            b.hands[seat] = Some(Hand::default());
        }
    }
    b
}

pub fn own_view(b: &BoardState, seat: Seat) -> BoardState {
    let trick: Vec<Card> = b.current_trick.as_ref().map(|t| t.cards.clone()).unwrap_or_default();
    biq_core::play::nopeek::redact(b, seat, &trick)
}

pub fn own_original(original: &[Vec<Card>; 4], view: &BoardState, seat: Seat) -> [Vec<Card>; 4] {
    let played = biq_core::hand_evaluation::played_cards(view);
    let mut o: [Vec<Card>; 4] = Default::default();
    for s in 0..4 {
        let open = s == seat as usize || view.hands[s].as_ref().is_some_and(|h| !h.cards.is_empty());
        o[s] = if open { original[s].clone() } else { played[s].clone() };
    }
    o
}

pub fn gone(s: &mut State, seat: Seat) {
    s.aid_board.remove_seat(&key(seat));
}
