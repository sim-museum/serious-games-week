// SPDX-License-Identifier: MPL-2.0

use crate::canvas::{Align, Canvas, CanvasSet};
use crate::input::Human;
use crate::netplay::{quality_word, NetPhase, NetRole, NetStatus};
use crate::sim::Sim;
use bevy::prelude::*;
use vu_sim::match_::Match;

pub const HOLD: iq_pad::hints::Ctl = iq_pad::hints::Ctl::new("Tab", "LB + RB");

pub const HOLD_SECONDS: f64 = 0.3;

pub struct WhoPlugin;

impl Plugin for WhoPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, draw_who.in_set(CanvasSet::Draw).after(crate::card::draw_card).after(crate::pick::draw_pick));
        if std::env::var("VU_WHO_DEMO").is_ok() {
            app.add_systems(Startup, demo_status);
            app.add_systems(Update, demo_scene.before(CanvasSet::Draw));
        }
    }
}

fn demo_scene(
    mut net: ResMut<NetStatus>,
    mut ui: NonSendMut<crate::ui::Ui>,
    mut h: ResMut<Human>,
    mut sim: NonSendMut<Sim>,
    mut done: Local<bool>,
) {
    use crate::netplay::{Place, PlayerRow};
    use crate::pick::{Entry, PickHuman};
    use vu_net::proto::PickWire;
    let scene = std::env::var("VU_WHO_DEMO").unwrap_or_default();
    let row = |n: u8, name: &str, seat: i8, you: bool, colour: &str| PlayerRow { n, name: name.into(), seat, you, host: n == 0, rtt_ms: if n == 0 { 0.0 } else { 31.0 }, controls: "Pad".into(), colour: colour.into(), ready: true };
    let place = |seat: i8, who: &str| Place { seat, label: format!("Place {}", seat + 1), who: Some(who.into()), open: seat > 0 };
    let m = &mut sim.m;
    match scene.as_str() {
        "join-pick" | "join-choose" | "join-play" | "join-watch" => {
            let seat = if scene == "join-watch" { -1 } else { 1 };
            *net = NetStatus {
                role: Some(NetRole::Join),
                phase: NetPhase::Playing,
                my_name: "guest".into(),
                host_name: "host".into(),
                my_seat: seat,
                my_n: 1,
                my_colour: "green".into(),
                host_started: true,
                players: vec![row(0, "host", 0, false, "orange"), row(1, "guest", seat, true, "green")],
                places: if seat >= 0 { vec![place(0, "host"), place(1, "guest")] } else { vec![place(0, "host")] },
                ..Default::default()
            };
            if scene == "join-play" {
                m.human_team = 1;
                m.own_slot = 2;
                if !*done {
                    h.pick_from_net(false, -1, String::new(), vec![]);
                }
            } else if !*done {
                let guest = if scene == "join-pick" { Some((1i8, 2i8, 0u8)) } else { None };
                let w = |name: &str, pick: Option<(i8, i8, u8)>, colour: &str| PickWire { name: name.into(), pick, ring: pick, colour: colour.into() };
                let you = if seat >= 0 { 1 } else { -1 };
                h.pick_from_net(true, you, String::new(), vec![w("host", Some((0, 3, 0)), "orange"), w("guest", guest, "green")]);
            }
        }
        "host-pick" | "host-play" => {
            *net = NetStatus {
                role: Some(NetRole::Host),
                phase: NetPhase::Playing,
                my_name: "host".into(),
                host_name: "host".into(),
                my_seat: 0,
                my_colour: "orange".into(),
                host_started: true,
                players: vec![row(0, "host", 0, true, "orange"), row(1, "guest", 1, false, "green")],
                places: vec![place(0, "host"), place(1, "guest")],
                ..Default::default()
            };
            if !*done {
                h.here_players = vec![("host".into(), "orange".into(), 0), ("second".into(), "sky".into(), 1)];
                h.here_share = true;
                let ph = |src: &'static str, name: &str, colour: &str, pick: Option<Entry>| PickHuman {
                    src,
                    name: name.into(),
                    lead: src,
                    ring: pick.clone(),
                    pick,
                    seat: -1,
                    col: crate::pick::player_colour(colour).unwrap_or(Color::WHITE),
                    colour: colour.into(),
                    ..Default::default()
                };
                h.pick.humans = vec![
                    ph("pad1", "host", "orange", Some(Entry { team: 0, slot: 3, line: "both" })),
                    ph("pad2", "second", "sky", if scene == "host-play" { Some(Entry { team: 0, slot: 5, line: "both" }) } else { None }),
                    ph("net1", "guest", "green", Some(Entry { team: 1, slot: 2, line: "both" })),
                ];
                h.pick.on = true;
                if scene == "host-play" {
                    h.pick_start(m);
                }
            }
        }
        _ => return,
    }
    if let Ok(k) = std::env::var("VU_AIDS_DEMO") {
        crate::aids::demo(&k, &net, m);
    }
    *done = true;
    ui.net = Some(net.clone());
}

fn demo_status(mut commands: Commands) {
    use crate::netplay::{Place, PlayerRow};
    let lost = std::env::var("VU_WHO_DEMO").is_ok_and(|v| v == "lost");
    commands.insert_resource(NetStatus {
        role: Some(NetRole::Host),
        phase: if lost { NetPhase::Reconnecting } else if std::env::var("VU_WHO_DEMO").is_ok_and(|v| v == "panel") { NetPhase::Joined } else { NetPhase::Playing },
        my_name: "Hosta".into(),
        host_name: "Hosta".into(),
        my_seat: 0,
        retry_left: 22.0,
        players: vec![
            PlayerRow { n: 0, name: "Hosta".into(), seat: 0, you: true, host: true, rtt_ms: 0.0, controls: "Keyboard and mouse".into(), colour: String::new(), ready: false },
            PlayerRow { n: 1, name: "Joiner".into(), seat: 1, you: false, host: false, rtt_ms: 48.0, controls: "Pad Alpha".into(), colour: String::new(), ready: false },
        ],
        places: vec![
            Place { seat: 0, label: "Place 1".into(), who: Some("Hosta".into()), open: false },
            Place { seat: 1, label: "Place 2".into(), who: Some("Joiner".into()), open: true },
        ],
        ..Default::default()
    });
}

pub fn seat_colour(seat: i8) -> (Color, Color) {
    match seat {
        0 => (Color::srgb(0.31, 0.56, 0.91), Color::WHITE),
        1 => (Color::srgb(0.69, 0.16, 0.22), Color::WHITE),
        2 => (Color::srgb(0.2, 0.62, 0.34), Color::WHITE),
        _ => (Color::srgb(0.85, 0.65, 0.15), Color::srgb(0.1, 0.1, 0.1)),
    }
}

pub fn tag_colours(c: (u8, u8, u8)) -> (Color, Color) {
    let l = 0.2126 * c.0 as f32 + 0.7152 * c.1 as f32 + 0.0722 * c.2 as f32;
    (Color::srgb_u8(c.0, c.1, c.2), if l > 140.0 { Color::srgb(0.08, 0.08, 0.1) } else { Color::WHITE })
}

fn net_up(net: &NetStatus) -> bool {
    net.role.is_some() && matches!(net.phase, NetPhase::Playing | NetPhase::Joined | NetPhase::Reconnecting)
}

pub fn seat_team(m: &Match, net: &NetStatus, h: &Human, seat: i8) -> i64 {
    if net.role == Some(NetRole::Join) {
        if net.my_seat < 0 {
            return -1;
        }
        return if seat == net.my_seat { m.human_team } else { -2 };
    }
    if m.multi() {
        let src = if seat == 0 { h.pick.humans.iter().find(|x| x.lead == x.src && crate::pick::net_seat_of(x.src).is_none()).map(|x| x.src) } else { Some(crate::pick::net_src(seat)) };
        if let Some(x) = src.and_then(|s| h.pick.humans.iter().find(|x| x.src == s)) {
            return if x.seat >= 0 { x.pick.as_ref().map_or(-1, |e| e.team) } else { -1 };
        }
    }
    if seat == 0 {
        m.human_team
    } else if m.human_team2 >= 0 {
        m.human_team2
    } else {
        -1
    }
}

pub fn seat_player(m: &mut Match, team: i64) -> Option<usize> {
    if team < 0 || m.pl.is_empty() {
        return None;
    }
    if m.offence == team {
        if let Some(h) = m.holder.filter(|&h| m.pl[h].team == team) {
            return Some(h);
        }
        return m.teams[team as usize].get(m.own_slot.clamp(0, 6) as usize).copied().filter(|&p| !m.pl[p].benched);
    }
    m.marker_()
}

fn team_words(m: &Match, team: i64) -> String {
    if team == -2 {
        return "playing".into();
    }
    if team < 0 {
        return "watching".into();
    }
    let side = if team == 0 { "the light team" } else { "the dark team" };
    let name = m.names.get(team as usize).cloned().unwrap_or_default();
    if name.is_empty() { side.to_string() } else { format!("{name}, {side}") }
}

fn quality_line(p: &crate::netplay::PlayerRow, me_is_host: bool) -> String {
    if p.you {
        return "this computer".into();
    }
    if me_is_host || p.host {
        if p.rtt_ms > 0.0 { format!("{}  ({:.0} ms)", quality_word(p.rtt_ms), p.rtt_ms) } else { "connected".into() }
    } else {
        "connected".into()
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_who(
    mut cv: ResMut<Canvas>,
    h: Option<Res<Human>>,
    mut sim: NonSendMut<Sim>,
    net: Res<NetStatus>,
    sheet: Res<crate::command_sheet::SheetState>,
    cams: Query<(&Camera, &GlobalTransform), With<crate::MainCam>>,
    labels: Option<Res<crate::labels::WindowLabels>>,
) {
    let Some(h) = h else { return };
    let labelled = labels.as_deref().is_some_and(|l| !l.main.is_empty());
    if sheet.visible {
        return;
    }
    let cv = &mut *cv;
    let size = cv.size;
    let m = &mut sim.m;
    let on = net_up(&net);
    if net.phase == NetPhase::Reconnecting {
        let host = if net.host_name.is_empty() { "the host".to_string() } else { net.host_name.clone() };
        let (w, hh) = (640.0, 120.0);
        let at = Vec2::new((size.x - w) * 0.5, size.y * 0.5 - hh * 0.5);
        cv.rect(at, Vec2::new(w, hh), Color::srgba(0.05, 0.05, 0.08, 0.92));
        cv.rect_outline(at, Vec2::new(w, hh), Color::srgb(0.95, 0.7, 0.2), 3.0);
        cv.string(at + Vec2::new(0.0, 52.0), &format!("Lost {host}'s game. Trying again..."), Align::Center, w, 30.0, Color::WHITE);
        cv.string(at + Vec2::new(0.0, 92.0), &format!("Back to the lobby in {:.0} s if the game does not come back.", net.retry_left.ceil()), Align::Center, w, 18.0, Color::srgb(0.8, 0.8, 0.85));
    }
    if !on {
        if m.two_players() && h.remote2.is_none() && m.human_team >= 0 && !labelled {
            let labels: Vec<(i8, String)> = [(0i8, m.human_team), (1i8, m.human_team2)]
                .into_iter()
                .filter(|(_, t)| *t >= 0)
                .map(|(seat, _)| (seat, format!("Player {}  ·  {}", seat + 1, crate::labels::status_here(&h, m, "", seat as usize))))
                .collect();
            let widths: Vec<f32> = labels.iter().map(|(_, t)| cv.text_width(t, 18.0) + 28.0).collect();
            let total: f32 = widths.iter().sum::<f32>() + 10.0 * (labels.len() as f32 - 1.0);
            let Some(at) = cv.place(Vec2::new((size.x - total) * 0.5, 6.0), Vec2::new(total, 28.0)) else { return };
            let mut x = at.x;
            for ((seat, text), tw) in labels.iter().zip(widths) {
                let (col, ink) = seat_colour(*seat);
                let at = Vec2::new(x, at.y);
                cv.rect(at, Vec2::new(tw, 28.0), col.with_alpha(0.93));
                cv.rect_outline(at, Vec2::new(tw, 28.0), Color::WHITE.with_alpha(0.8), 2.0);
                cv.string(at + Vec2::new(14.0, 20.0), text, Align::Left, -1.0, 18.0, ink);
                x += tw + 10.0;
            }
        }
        return;
    }
    if !labelled {
        let what = if net.role == Some(NetRole::Join) { crate::labels::status_joined(&h, &net, m) } else { crate::labels::status_here(&h, m, net.my_name.trim(), 0) };
        let name = if net.my_name.trim().is_empty() { "You" } else { net.my_name.trim() };
        let text = format!("{name}  ·  {what}");
        let (col, ink) = if net.my_seat >= 0 { seat_colour(net.my_seat) } else { (Color::srgb(0.25, 0.25, 0.3), Color::WHITE) };
        let tw = cv.text_width(&text, 18.0) + 28.0;
        if let Some(at) = cv.place(Vec2::new((size.x - tw) * 0.5, 6.0), Vec2::new(tw, 28.0)) {
            cv.rect(at, Vec2::new(tw, 28.0), col.with_alpha(0.93));
            cv.rect_outline(at, Vec2::new(tw, 28.0), Color::WHITE.with_alpha(0.8), 2.0);
            cv.string(at + Vec2::new(14.0, 20.0), &text, Align::Left, -1.0, 18.0, ink);
        }
    }
    let (aid_tags, _aid_rows) = crate::aids::hud();
    let aid_tags: Vec<(u8, Vec<String>, [u8; 3])> = if LIVE_AIDS { aid_tags } else { vec![] };
    if LIVE_AIDS {
        draw_aids_strip(cv, &_aid_rows);
    }
    let tags_of = |seat: i8| -> Option<(Vec<String>, Color)> {
        let n = net.players.iter().find(|p| (if p.host { 0 } else { p.seat }) == seat && !p.you).map(|p| if p.host { 0 } else { p.n })?;
        aid_tags.iter().find(|t| t.0 == n).map(|t| (t.1.clone(), Color::srgb_u8(t.2[0], t.2[1], t.2[2])))
    };
    if let (false, Ok((cam, gt))) = (crate::headset::on(), cams.single()) {
        if let Some(vp) = cam.logical_viewport_size() {
            let places: Vec<(i8, String)> = net.places.iter().filter_map(|p| p.who.clone().map(|w| (p.seat, w))).collect();
            let rings = if crate::netplay::not_joiner() { crate::pick::feet_marks(&h, m) } else { crate::netplay::joiner_feet() };
            for (seat, name) in places {
                let chosen = net.players.iter().find(|p| (if p.host { 0 } else { p.seat }) == seat).and_then(|p| iq_sgwplay::seats::colour_rgb(&p.colour));
                let ring = chosen.and_then(|c| rings.iter().find(|r| r.1 == c)).copied();
                let team = seat_team(m, &net, &h, seat);
                let Some(p) = ring.map(|r| r.0).or_else(|| seat_player(m, team)) else { continue };
                let top = m.pl[p].pos;
                let world = Vec3::new(top.x as f32, (m.pl[p].height as f32).max(1.5) + 0.45, top.z as f32);
                let Ok(q) = cam.world_to_viewport(gt, world) else { continue };
                let q = Vec2::new(q.x / vp.x * size.x, q.y / vp.y * size.y);
                let mine = seat == net.my_seat;
                let (col, ink) = chosen.map_or_else(|| seat_colour(seat), tag_colours);
                let fs = if mine { 17.0 } else { 14.0 };
                let aids = tags_of(seat);
                let aw = aids.as_ref().map_or(0.0, |(t, _)| t.iter().map(|w| 14.0 + cv.text_width(w, 12.0) + 6.0).sum::<f32>() + 4.0);
                let nw = cv.text_width(&name, fs) + 14.0;
                let tw = nw + aw;
                let want = q - Vec2::new(tw * 0.5, 22.0);
                let Some(at) = cv.place(want, Vec2::new(tw, fs + 8.0)) else { continue };
                cv.rect(at, Vec2::new(tw, fs + 8.0), col.with_alpha(if mine { 0.98 } else { 0.8 }));
                if mine {
                    cv.rect_outline(at, Vec2::new(tw, fs + 8.0), Color::WHITE, 2.0);
                }
                cv.string(at + Vec2::new(7.0, fs + 3.0), &name, Align::Left, -1.0, fs, ink);
                if let Some((words, pc)) = &aids {
                    let mut x = at.x + nw;
                    for w in words {
                        let c = Vec2::new(x + 5.0, at.y + (fs + 8.0) * 0.5);
                        cv.circle(c, 5.5, Color::BLACK);
                        cv.circle(c, 4.5, *pc);
                        cv.string(Vec2::new(x + 13.0, at.y + fs + 2.0), w, Align::Left, -1.0, 12.0, ink);
                        x += 14.0 + cv.text_width(w, 12.0) + 6.0;
                    }
                }
                if at.distance(want) < 1.0 {
                    cv.polygon(&[q - Vec2::new(6.0, 2.0), q + Vec2::new(6.0, -2.0), q + Vec2::new(0.0, 8.0)], col.with_alpha(0.95));
                } else {
                    let from = Vec2::new(q.x.clamp(at.x, at.x + tw), if q.y > at.y { at.y + fs + 8.0 } else { at.y });
                    cv.line(from, q, col.with_alpha(0.9), 2.0);
                }
            }
        }
    }
    if h.who_held() >= HOLD_SECONDS || std::env::var("VU_WHO").is_ok() {
        draw_panel(cv, m, &net, &h);
    }
}

const LIVE_AIDS: bool = false;

fn draw_aids_strip(cv: &mut Canvas, rows: &[(String, Option<[u8; 3]>)]) {
    if rows.is_empty() {
        return;
    }
    let (fs, lh) = (15.0, 21.0);
    let title = "Aids in use";
    let tw0 = cv.text_width(title, fs);
    let w = rows.iter().map(|r| cv.text_width(&r.0, fs) + 22.0).fold(tw0, f32::max) + 20.0;
    let hh = (rows.len() + 1) as f32 * lh + 12.0;
    let want = Vec2::new(cv.size.x - w - 18.0, 60.0);
    let Some(at) = cv.place(want, Vec2::new(w, hh)) else { return };
    cv.rect(at, Vec2::new(w, hh), Color::srgba(0.04, 0.05, 0.08, 0.88));
    cv.string(at + Vec2::new(10.0, 4.0 + fs), title, Align::Left, -1.0, fs, Color::srgb(0.78, 0.8, 0.85));
    for (i, (t, c)) in rows.iter().enumerate() {
        let col = c.map_or(Color::srgb(0.65, 0.65, 0.7), |c| Color::srgb_u8(c[0], c[1], c[2]));
        let y = at.y + 4.0 + (i + 1) as f32 * lh;
        cv.circle(Vec2::new(at.x + 16.0, y + fs * 0.62), 5.0, col);
        cv.string(Vec2::new(at.x + 28.0, y + fs), t, Align::Left, -1.0, fs, col);
    }
}

fn draw_panel(cv: &mut Canvas, m: &Match, net: &NetStatus, h: &Human) {
    let size = cv.size;
    let rows = net.players.len().max(1);
    let (w, hh) = (860.0f32.min(size.x - 40.0), 150.0 + rows as f32 * 34.0 + net.places.len() as f32 * 28.0);
    let at = Vec2::new((size.x - w) * 0.5, (size.y - hh) * 0.4);
    cv.rect(at, Vec2::new(w, hh), Color::srgba(0.04, 0.05, 0.08, 0.95));
    cv.rect_outline(at, Vec2::new(w, hh), Color::srgb(0.5, 0.6, 0.8), 2.0);
    cv.string(at + Vec2::new(24.0, 40.0), "Who is playing", Align::Left, -1.0, 28.0, Color::WHITE);
    let me_host = net.role == Some(NetRole::Host);
    let mut y = at.y + 78.0;
    cv.string(Vec2::new(at.x + 24.0, y), "Players   (place, and the controls each plays with)", Align::Left, -1.0, 15.0, Color::srgb(0.6, 0.7, 0.9));
    y += 10.0;
    for p in &net.players {
        let (col, ink) = if p.seat >= 0 { seat_colour(p.seat) } else { (Color::srgb(0.3, 0.3, 0.35), Color::WHITE) };
        cv.rect(Vec2::new(at.x + 24.0, y), Vec2::new(w - 48.0, 28.0), col.with_alpha(if p.you { 0.95 } else { 0.7 }));
        let place = if p.seat >= 0 { format!("Place {}", p.seat + 1) } else { "watching".to_string() };
        let label = format!("{}{}{}", p.name, if p.you { "  (you)" } else { "" }, if p.host { "  host" } else { "" });
        cv.string(Vec2::new(at.x + 36.0, y + 20.0), &label, Align::Left, -1.0, 17.0, ink);
        cv.string(Vec2::new(at.x + 290.0, y + 20.0), &place, Align::Left, -1.0, 17.0, ink);
        let ctl = if p.controls.is_empty() { "choosing controls".to_string() } else { p.controls.clone() };
        cv.string(Vec2::new(at.x + 380.0, y + 20.0), &ctl, Align::Left, -1.0, 17.0, ink);
        cv.string(Vec2::new(at.x + 330.0, y + 20.0), &quality_line(p, me_host), Align::Right, w - 360.0, 17.0, ink);
        y += 34.0;
    }
    y += 14.0;
    cv.string(Vec2::new(at.x + 24.0, y), "Places", Align::Left, -1.0, 15.0, Color::srgb(0.6, 0.7, 0.9));
    y += 8.0;
    for pl in &net.places {
        let team = seat_team(m, net, h, pl.seat);
        let who = pl.who.clone().unwrap_or_else(|| if pl.open { "free: the computer plays it".into() } else { "the computer".into() });
        let line = format!("{}:  {}   ({})", pl.label, who, team_words(m, team));
        let (col, _) = seat_colour(pl.seat);
        cv.rect(Vec2::new(at.x + 24.0, y + 6.0), Vec2::new(10.0, 14.0), col);
        cv.string(Vec2::new(at.x + 44.0, y + 20.0), &line, Align::Left, -1.0, 16.0, Color::srgb(0.9, 0.9, 0.95));
        y += 28.0;
    }
    cv.string(Vec2::new(at.x + 24.0, at.y + hh - 14.0), &hide_hint(h.hint_kind()), Align::Left, -1.0, 13.0, Color::srgb(0.65, 0.65, 0.7));
}

pub fn hide_hint(kind: iq_pad::InputKind) -> String {
    format!("Let go of {} to hide this", iq_pad::hints::hint(&HOLD, kind))
}
