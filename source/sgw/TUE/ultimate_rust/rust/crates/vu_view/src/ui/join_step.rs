// SPDX-License-Identifier: MPL-2.0

use super::canvas::{Align, Canvas};
use super::*;
use crate::netplay::{JoinScreen, NetRole, NetStatus, PlayerRow};
use bevy::prelude::Color;

const INK: Color = Color::WHITE;
const DIM: Color = Color::srgb(0.72, 0.76, 0.84);

fn host_of(n: &NetStatus) -> String {
    if n.host_name.trim().is_empty() { "the host".to_string() } else { n.host_name.clone() }
}

pub fn people_lines(n: &NetStatus) -> Vec<(i8, String)> {
    n.players
        .iter()
        .map(|p: &PlayerRow| {
            let ctl = if p.controls.is_empty() { "choosing controls".to_string() } else { p.controls.clone() };
            let tag = match (p.host, p.you) {
                (true, true) => " (you, the host)",
                (true, false) => " (the host)",
                (false, true) => " (you)",
                _ => "",
            };
            let who = format!("{}{}", p.name, tag);
            (p.seat, format!("{who}:  {ctl}"))
        })
        .collect()
}

fn people_panel(cv: &mut Canvas, n: &NetStatus, x: f32, y: f32, w: f32) -> f32 {
    let rows = people_lines(n);
    let h = 44.0 + rows.len() as f32 * 32.0;
    cv.rect(x, y, w, h, Color::srgba(0.05, 0.07, 0.11, 0.9));
    cv.frame(x, y, w, h, Color::srgb(0.45, 0.55, 0.75), 2.0);
    cv.text(x + 16.0, y + 28.0, w - 32.0, "Connected, and the controls each plays with", 16.0, DIM, Align::Left);
    for (i, (seat, line)) in rows.iter().enumerate() {
        let (col, ink) = if *seat >= 0 { crate::who::seat_colour(*seat) } else { (Color::srgb(0.3, 0.3, 0.35), Color::WHITE) };
        let ry = y + 40.0 + i as f32 * 32.0;
        cv.rect(x + 12.0, ry, w - 24.0, 28.0, col.with_alpha(0.85));
        cv.text(x + 24.0, ry + 20.0, w - 48.0, line, 17.0, ink, Align::Left);
    }
    h
}

pub fn settings_lines(n: &NetStatus) -> Vec<String> {
    n.host_settings
        .iter()
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| format!("{} {}: the host's setting", menu::host_setting_name(k), v))
        .filter(|l| !l.starts_with(' '))
        .collect()
}

fn settings_panel(cv: &mut Canvas, n: &NetStatus, x: f32, y: f32, w: f32) {
    let lines = settings_lines(n);
    if lines.is_empty() {
        return;
    }
    cv.text(x, y, w, "While you are in the host's game its settings rule; yours come back when you leave", 15.0, DIM, Align::Center);
    for (i, l) in lines.iter().enumerate() {
        cv.text(x, y + 26.0 + i as f32 * 24.0, w, l, 18.0, INK, Align::Center);
    }
}

pub fn draw(ui: &Ui, c: &Ctx, cv: &mut Canvas) -> bool {
    let Some(n) = ui.net.as_ref() else { return false };
    let (w, h) = (cv.size.x, cv.size.y);
    if n.role == Some(NetRole::Host) {
        if n.players.len() > 1 && (ui.menu.visible || !n.host_started) {
            let pw = 520.0f32.min(w - 20.0);
            let x = w - pw - 12.0;
            let ph = people_panel(cv, n, x, 12.0, pw);
            if !n.host_started {
                cv.rect(x, 12.0 + ph + 4.0, pw, 34.0, Color::srgba(0.05, 0.07, 0.11, 0.9));
                cv.text(x + 12.0, 12.0 + ph + 27.0, pw - 24.0, "They wait for you: choose a match, pickup or practice", 16.0, INK, Align::Left);
            }
            return true;
        }
        return false;
    }
    if n.role == Some(NetRole::Join) && n.join_screen == JoinScreen::Play && !n.host_hold.is_empty() && !ui.menu.visible {
        let bw = 640.0f32.min(w - 20.0);
        let x = (w - bw) * 0.5;
        cv.rect(x, h * 0.22, bw, 44.0, Color::srgba(0.05, 0.07, 0.11, 0.88));
        cv.text(x, h * 0.22 + 29.0, bw, &n.host_hold, 20.0, INK, Align::Center);
        return true;
    }
    if n.role != Some(NetRole::Join) || n.join_screen == JoinScreen::Play {
        return false;
    }
    let host = host_of(n);
    cv.rect(0.0, 0.0, w, h, Color::srgb(0.04, 0.06, 0.1));
    let cx = (w - 760.0).max(0.0) * 0.5;
    let pw = 760.0f32.min(w - 20.0);
    match n.join_screen {
        JoinScreen::Controls => {
            cv.text(cx, 90.0, pw, &format!("You joined {host}'s game"), 26.0, DIM, Align::Center);
            cv.text(cx, 150.0, pw, "Your controls", 44.0, INK, Align::Center);
            let opts = c.h.controls_options();
            let now = c.h.controls_name();
            cv.text(cx, 215.0, pw, "Press a button on the game pad you want to use,", 22.0, INK, Align::Center);
            cv.text(cx, 245.0, pw, "or press Enter (or click) for keyboard and mouse.", 22.0, INK, Align::Center);
            let mut y = 300.0;
            cv.text(cx, y, pw, "Found here:", 16.0, DIM, Align::Center);
            y += 8.0;
            for (_, name) in &opts {
                y += 30.0;
                cv.text(cx, y, pw, name, 20.0, if *name == now { Color::srgb(0.6, 0.95, 0.65) } else { INK }, Align::Center);
            }
            if opts.len() == 1 {
                y += 30.0;
                cv.text(cx, y, pw, "No game pad found: plug one in and press its button, or use keyboard and mouse", 16.0, DIM, Align::Center);
            }
            y += 40.0;
            people_panel(cv, n, cx, y, pw);
            cv.text(cx, h - 30.0, pw, "Esc: the menu (leave this game)", 16.0, DIM, Align::Center);
        }
        JoinScreen::Waiting => return false,
        JoinScreen::SoloNotice => {
            cv.text(cx, 100.0, pw, &format!("{host} started a practice for one player"), 36.0, INK, Align::Center);
            cv.text(cx, 160.0, pw, "This practice is for one player: watch, or pick another.", 24.0, INK, Align::Center);
            cv.text(cx, 200.0, pw, "Press any button, or Enter, to watch it.", 20.0, Color::srgb(0.6, 0.95, 0.65), Align::Center);
            cv.text(cx, 230.0, pw, &format!("Or wait: when {host} picks a game for two, you join it."), 18.0, DIM, Align::Center);
            let hh = people_panel(cv, n, cx, 280.0, pw);
            settings_panel(cv, n, cx, 280.0 + hh + 36.0, pw);
            cv.text(cx, h - 30.0, pw, "Esc: the menu (leave this game)", 16.0, DIM, Align::Center);
        }
        JoinScreen::Play => {}
    }
    true
}

pub fn demo(ui: &mut Ui) {
    let Ok(kind) = std::env::var("VU_JOIN_DEMO") else { return };
    let colour = |n: &str| if n == "Hosta" { "orange".to_string() } else { "sky".to_string() };
    let row = |n: u8, name: &str, seat: i8, you: bool, host: bool, controls: &str| PlayerRow { n, name: name.into(), seat, you, host, rtt_ms: 0.0, controls: controls.into(), colour: colour(name), ready: !host && kind == "room_host" };
    let room_host = kind == "room_host";
    let host_view = kind == "host" || room_host;
    let mut st = NetStatus {
        role: Some(if host_view { NetRole::Host } else { NetRole::Join }),
        phase: crate::netplay::NetPhase::Joined,
        host_name: "Hosta".into(),
        my_name: if host_view { "Hosta".into() } else { "Joanna".into() },
        join_screen: match kind.as_str() {
            "controls" => JoinScreen::Controls,
            "waiting" => JoinScreen::Waiting,
            "solo" => JoinScreen::SoloNotice,
            _ => JoinScreen::Play,
        },
        my_n: if host_view { 0 } else { 1 },
        my_seat: if host_view { 0 } else { 1 },
        my_colour: if host_view { "orange".into() } else { "sky".into() },
        port: 47070,
        addresses: if host_view { vec!["192.168.1.20".into(), "100.101.102.103".into()] } else { vec![] },
        peer_addr: if host_view { String::new() } else { "192.168.1.20:47070".into() },
        controls: if kind == "controls" { String::new() } else { "Pad Beta".into() },
        host_started: kind == "solo",
        host_solo: kind == "solo",
        host_choosing: kind == "waiting",
        host_choice: "Practice: Cuts: throw the leg that is open".into(),
        host_settings: vec!["speed=100%".into(), "speed_d=100%".into(), "wind=none".into(), "realism=0%".into()],
        ..Default::default()
    };
    st.players = vec![
        row(0, "Hosta", 0, host_view, true, "Keyboard and mouse"),
        row(1, "Joanna", if kind == "solo" { -1 } else { 1 }, !host_view, false, if kind == "controls" { "" } else { "Pad Beta" }),
    ];
    let k = if room_host { 3 } else { 2 };
    st.places = (0..k).map(|i| crate::netplay::Place { seat: i, label: format!("Place {}", i + 1), who: None, open: i > 0 }).collect();
    ui.net = Some(st);
    if room_host {
        ui.lobby.open = true;
        ui.lobby.waiting = true;
    }
}
