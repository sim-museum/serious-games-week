// SPDX-License-Identifier: MPL-2.0

use crate::canvas::{Align, Canvas, CanvasSet};
use crate::input::Human;
use crate::netplay::{NetPhase, NetStatus};
use crate::sim::Sim;
use bevy::prelude::*;

pub const CARD_SECONDS: f32 = 8.0;
const KEY_F1: i64 = 4194332;

#[derive(Resource, Default)]
pub struct CardState {
    pub left: f32,
    pub shown: bool,
    seen: Option<(bool, i8, i64)>,
    f1_was: bool,
    toggle_seen: u32,
    logged: bool,
    pub page: usize,
}

pub struct CardPlugin;

impl Plugin for CardPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CardState>().init_resource::<NetStatus>().add_systems(Update, draw_card.in_set(CanvasSet::Draw).after(crate::command_sheet::draw_sheet));
    }
}

pub fn who_line(number: Option<i64>, team: i64) -> String {
    let side = if team == 0 { "the light team" } else { "the dark team" };
    match number {
        Some(n) => format!("#{n}, {side}"),
        None => side.to_string(),
    }
}

fn flip(st: &mut CardState, practice_card: bool) {
    st.left = 0.0;
    if practice_card && st.shown && st.page + 1 < crate::practice_card::PAGES {
        st.page += 1;
    } else {
        st.shown = !st.shown;
        st.page = 0;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_card(
    mut cv: ResMut<Canvas>,
    mut st: ResMut<CardState>,
    time: Res<Time<Real>>,
    h: Option<ResMut<Human>>,
    mut sim: NonSendMut<Sim>,
    net: Res<NetStatus>,
    sheet: Res<crate::command_sheet::SheetState>,
) {
    let Some(mut h) = h else { return };
    let dt = time.delta_secs();
    let m = &mut sim.m;
    let team = m.human_team;
    let net_on = net.role.is_some() && net.phase == NetPhase::Playing;
    let key = (net_on, net.my_seat, team);
    if st.seen != Some(key) {
        st.seen = Some(key);
        if team >= 0 && (net_on || std::env::var("VU_CARD").is_ok()) {
            st.left = CARD_SECONDS;
            st.shown = true;
            st.logged = false;
        }
    }
    let f1 = h.held.contains(&KEY_F1);
    let practice_card = crate::practice_card::card_for(&m.practice).is_some();
    if f1 && !st.f1_was {
        flip(&mut st, practice_card);
    }
    st.f1_was = f1;
    if h.card_toggle != st.toggle_seen {
        st.toggle_seen = h.card_toggle;
        flip(&mut st, practice_card);
    }
    if st.shown && st.left > 0.0 {
        st.left -= dt;
        if st.left <= 0.0 {
            st.shown = false;
        }
    }
    let up = st.shown && !h.dialog_up && !h.menu_up && !sheet.visible && team >= 0 && !m.ttb;
    if h.card_up != up {
        h.card_up = up;
    }
    if !up {
        return;
    }
    let who = m.human.filter(|&p| m.pl[p].team == team).or_else(|| m.seat_for(team));
    let number = who.map(|p| m.pl[p].number);
    let (col, ink) = if net_on && net.my_seat >= 0 {
        crate::who::seat_colour(net.my_seat)
    } else if team == 0 { (Color::srgb(0.93, 0.94, 0.98), Color::srgb(0.08, 0.08, 0.12)) } else { (Color::srgb(0.6, 0.12, 0.17), Color::WHITE) };
    let size = cv.size;
    let cv = &mut *cv;
    let kind = h.hint_kind();
    let keyboard = kind.has_keyboard();
    if let Some(pc) = crate::practice_card::card_for(&m.practice) {
        let w = (size.x - 80.0).min(760.0);
        let hmax = size.y - 80.0;
        crate::practice_card::draw_play(cv, Vec2::new((size.x - w) * 0.5, 50.0), w, hmax - 10.0, pc, keyboard, st.page);
        cv.keep_out(Vec2::new((size.x - w) * 0.5, 50.0), Vec2::new(w, hmax - 10.0));
        return;
    }
    let simple = h.pad.scheme == "simple";
    let joypads = h.pad_device() >= 0;
    let max = Vec2::new((size.x - 80.0).min(1180.0) - 44.0, size.y - 160.0);
    let body = crate::command_sheet::controls_size(max, keyboard, simple, joypads);
    let pad = 14.0;
    let head = 64.0;
    let (pw, ph) = (body.x + 2.0 * pad + 16.0, head + body.y + 2.0 * pad + 12.0);
    let at = Vec2::new((size.x - pw) * 0.5, 50.0);
    cv.rect(at, Vec2::new(pw, ph), col.with_alpha(0.97));
    cv.keep_out(at, Vec2::new(pw, ph));
    let title = format!("You are: {}", who_line(number, team));
    if !st.logged {
        st.logged = true;
        if crate::netplay::net_log() || std::env::var("VU_CARD").is_ok() {
            eprintln!("vu_view: card: \"{title}\" ({} controls, {})", if keyboard { "keyboard" } else { "pad" }, if net_on { "network game" } else { "local game" });
        }
    }
    cv.fit(at + Vec2::new(pad + 4.0, 38.0), &title, Align::Left, pw - 2.0 * pad, 30, ink);
    let note = card_note(kind, net_on);
    cv.fit(at + Vec2::new(pad + 4.0, 58.0), &note, Align::Left, pw - 2.0 * pad, 13, ink.with_alpha(0.75));
    let inner = at + Vec2::new(pad, head);
    cv.rect(inner, Vec2::new(pw - 2.0 * pad, ph - head - pad), Color::srgba(0.03, 0.06, 0.1, 0.985));
    crate::command_sheet::draw_controls(cv, inner + Vec2::new(8.0, 6.0), Vec2::new(pw - 2.0 * pad - 16.0, ph - head - pad - 12.0), keyboard, simple, joypads);
}

pub fn card_note(kind: iq_pad::InputKind, net_on: bool) -> String {
    let sub = if kind.has_keyboard() { "your controls: the keyboard" } else { "your controls: the pad" };
    let key = iq_pad::hints::hint(&crate::practice_card::CARD, kind);
    if net_on { format!("{sub}   ·   {key}: show or hide") } else { format!("{sub}   ·   {key}: hide") }
}
