// SPDX-License-Identifier: MPL-2.0

use super::canvas::{Align, Canvas};
use super::*;
use crate::bindings::{ja, RawPad};
use bevy::prelude::{Color, Vec2};
use vu_sim::match_::Phase;

#[derive(Default)]
pub struct PadTest {
    pub last: String,
}

type Ctl = (i64, &'static str, (f32, f32), &'static str, &'static str);

const FACE: [Ctl; 4] = [
    (jb::Y, "Y", (0.80, 0.29), "high release (held); + D-pad v floater", "mark: tight and low; else Poach!"),
    (jb::X, "X", (0.72, 0.42), "low release (held)", "mark: strike; else I've got deep!"),
    (jb::B, "B", (0.88, 0.42), "play calls menu", "mark: deny high; else Switch!"),
    (jb::A, "A", (0.80, 0.55), "fake (with D-pad)", "Up!"),
];
const DPAD: [(i64, &str, (f32, f32), &str, &str); 4] = [
    (jb::DPAD_UP, "up", (0.0, -1.0), "hammer", "read the hammer"),
    (jb::DPAD_DOWN, "down", (0.0, 1.0), "dump; Y: floater", "read the dump"),
    (jb::DPAD_LEFT, "left", (-1.0, 0.0), "backhand", "read the backhand"),
    (jb::DPAD_RIGHT, "right", (1.0, 0.0), "forehand", "read the forehand"),
];
const CENTRE: [Ctl; 3] = [
    (jb::BACK, "Back", (0.44, 0.36), "tap camera, hold plays", "tap camera, hold calls"),
    (jb::START, "Start", (0.56, 0.36), "menu", "menu"),
    (jb::GUIDE, "Guide", (0.50, 0.46), "menu (if seen)", ""),
];
const SHOULDERS: [Ctl; 2] = [
    (jb::LEFT_SHOULDER, "LB", (0.21, 0.155), "inside-out: hyzer (held); hammer: a blade", "the next defender, nearer the disc"),
    (jb::RIGHT_SHOULDER, "RB", (0.79, 0.155), "outside-in: anhyzer (held); hammer: scoober", "the next defender out (or the one picked)"),
];
const TRIGGERS: [Ctl; 2] = [
    (ja::TRIGGER_LEFT, "LT", (0.21, 0.075), "air bounce (light: touch); with RT: high release; with a bumper: hook high", "lay out (at the disc, else the stick's way)"),
    (ja::TRIGGER_RIGHT, "RT", (0.79, 0.075), "more: bank and bend with a bumper, speed flat, float on Y", "jump"),
];
type Stick = (i64, i64, i64, &'static str, (f32, f32), &'static str, &'static str, &'static str);
const STICKS: [Stick; 2] = [
    (ja::LEFT_X, ja::LEFT_Y, jb::LEFT_STICK, "LEFT STICK", (0.36, 0.76), "aim at a point on the field", "run anywhere (part way: slower)", "click: aim back to 12 m; D: back on the mark"),
    (ja::RIGHT_X, ja::RIGHT_Y, jb::RIGHT_STICK, "RIGHT STICK", (0.64, 0.76), "lock on a team-mate (practice: the basket)", "pick a team-mate (RB: switch to her)", "click: a call (foul, pick) when it lights"),
];
const LIT: Color = Color::srgb(0.3, 1.0, 0.4);
const OFF: Color = Color::srgb(0.32, 0.34, 0.38);
const DEF_TEXT: Color = Color::srgb(0.75, 0.78, 0.82);
const EDGE: Color = Color::srgb(0.6, 0.65, 0.7);

pub fn input(ui: &mut Ui, c: &mut Ctx, ev: MenuEv) {
    let close = match ev {
        MenuEv::Btn { index, .. } => index == jb::B || index == jb::START,
        MenuEv::Key { code, .. } => code == KEY_ESCAPE,
        _ => false,
    };
    if close {
        ui.pad_test = None;
        ui.open_menu(c);
    }
}

struct Ctx2<'a> {
    cv: &'a mut Canvas,
    raw: Option<&'a RawPad>,
    b: &'a crate::bindings::Bindings,
    side: &'a str,
    last: String,
    u: f32,
}

impl Ctx2<'_> {
    fn at(&self, f: (f32, f32)) -> Vec2 {
        Vec2::new(f.0 * self.cv.size.x, f.1 * self.cv.size.y)
    }
    fn fs(&self, n: f32) -> f32 {
        (n * self.cv.size.y / 900.0).round()
    }
    fn down(&self, button: i64) -> bool {
        self.raw.is_some_and(|r| self.b.pressed(r, button))
    }
    fn axis(&self, a: i64) -> f64 {
        self.raw.map_or(0.0, |r| self.b.axis(r, a))
    }
    fn j<'a>(&self, off: &'a str, def: &'a str) -> &'a str {
        let d = def.strip_prefix("defence: ").unwrap_or(def);
        if self.side == "d" && !d.is_empty() && d != "-" { d } else { off }
    }
    fn two(&mut self, c: Vec2, w: f32, off: &str, def: &str, big: f32, ink: Color) {
        let fs = self.fs(big);
        if !self.side.is_empty() {
            let off = if self.side == "d" { self.j(off, def).to_string() } else { off.to_string() };
            self.cv.fit(c.x - w * 0.5, c.y, &off, Align::Center, w, fs, ink);
            return;
        }
        self.cv.fit(c.x - w * 0.5, c.y, off, Align::Center, w, fs, ink);
        if !def.is_empty() && def != off {
            let col = if ink != Color::BLACK { DEF_TEXT } else { Color::srgb(0.1, 0.25, 0.1) };
            self.cv.fit(c.x - w * 0.5, c.y + fs * 1.1, def, Align::Center, w, self.fs((big * 0.8).max(11.0)), col);
        }
    }
}

pub const LEAVE: iq_pad::hints::Ctl = iq_pad::hints::Ctl::new("Esc", "B or Start");

pub fn draw(ui: &mut Ui, c: &mut Ctx, cv: &mut Canvas) {
    let kind = c.h.hint_kind();
    let dev = c.h.pad_device();
    let name = if dev == c.h.pad2_device() && dev != c.h.pad_device() { "gamepad 2" } else { "gamepad 1" }.to_string();
    let team = c.h.pad.team_of(&c.sim.m);
    let playing = team >= 0 && ui.watch.is_none() && c.sim.m.phase != Phase::OVER;
    let side = if playing { if c.sim.m.offence == team { "o" } else { "d" } } else { "" };
    let raw = c.h.devices.iter().find(|d| d.id == dev).map(|d| d.raw.clone());
    let b = c.h.bind1.clone();
    let size = cv.size;
    cv.rect(0.0, 0.0, size.x, size.y, Color::srgb(0.03, 0.06, 0.05));
    let u = size.y / 900.0;
    let mut x = Ctx2 { cv, raw: raw.as_ref(), b: &b, side, last: String::new(), u };
    let (a, bb) = (x.at((0.5, 0.0)), x.at((0.5, 0.19)));
    x.cv.line(a, bb, Color::srgb(0.1, 0.1, 0.1), 10.0 * u);
    let p = x.at((0.505, 0.04));
    let f14 = x.fs(14.0);
    x.cv.text(p.x, p.y, -1.0, "USB cable", f14, Color::srgb(0.6, 0.6, 0.6), Align::Left);
    let outline = [(0.10, 0.20), (0.90, 0.20), (0.96, 0.32), (0.97, 0.55), (0.95, 0.80), (0.90, 0.95), (0.80, 0.97), (0.74, 0.90), (0.66, 0.92), (0.50, 0.93),
        (0.34, 0.92), (0.26, 0.90), (0.20, 0.97), (0.10, 0.95), (0.05, 0.80), (0.03, 0.55), (0.04, 0.32)];
    let pts: Vec<Vec2> = outline.iter().map(|p| x.at(*p)).collect();
    x.cv.polygon(&pts, Color::srgb(0.15, 0.17, 0.19));
    for i in 0..pts.len() {
        x.cv.line(pts[i], pts[(i + 1) % pts.len()], Color::srgb(0.5, 0.55, 0.6), 3.0 * u);
    }
    for t in TRIGGERS.iter() {
        let c0 = x.at(t.2);
        let (w, h) = (size.x * 0.30, size.y * 0.062);
        let v = x.axis(t.0) as f32;
        let (rx, ry) = (c0.x - w * 0.5, c0.y - h * 0.5);
        x.cv.rect(rx, ry, w, h, OFF);
        x.cv.rect(rx, ry, w * v.clamp(0.0, 1.0), h, if v >= crate::pad::TRIGGER_FEEL as f32 { LIT } else { Color::srgb(0.5, 0.5, 0.55) });
        x.cv.frame(rx, ry, w, h, EDGE, 2.0 * u);
        let f22 = x.fs(22.0);
        x.cv.text(rx + 10.0 * u, ry + h * 0.62, -1.0, t.1, f22, Color::WHITE, Align::Left);
        let def = if t.1 == "LT" { t.4.to_string() } else { format!("defence: {}", t.4) };
        x.two(c0 + Vec2::new(20.0 * u, -h * 0.08), w - 60.0 * u, t.3, &def, 15.0, Color::WHITE);
        if v >= crate::pad::TRIGGER_FEEL as f32 {
            x.last = format!("{} {}%: {}", t.1, (v * 100.0) as i64, x.j(t.3, t.4));
        }
    }
    let both = x.axis(ja::TRIGGER_LEFT) >= crate::pad::TRIGGER_FEEL && x.axis(ja::TRIGGER_RIGHT) >= crate::pad::TRIGGER_FEEL;
    if both {
        x.last = if side != "d" { "LT + RT: the high release over the mark".into() } else { "LT + RT: lay out and jump".into() };
    }
    for s in SHOULDERS.iter() {
        let c0 = x.at(s.2);
        let (w, h) = (size.x * 0.30, size.y * 0.055);
        let down = x.down(s.0);
        let (rx, ry) = (c0.x - w * 0.5, c0.y - h * 0.5);
        x.cv.rect(rx, ry, w, h, if down { LIT } else { OFF });
        x.cv.frame(rx, ry, w, h, EDGE, 2.0 * u);
        let ink = if down { Color::BLACK } else { Color::WHITE };
        let f22 = x.fs(22.0);
        x.cv.text(rx + 10.0 * u, ry + h * 0.65, -1.0, s.1, f22, ink, Align::Left);
        x.two(c0 + Vec2::new(20.0 * u, -h * 0.05), w - 60.0 * u, s.3, s.4, 15.0, ink);
        if down {
            x.last = format!("{}: {}", s.1, x.j(s.3, s.4));
        }
    }
    let c0 = x.at((0.20, 0.42));
    let arm = size.y * 0.095;
    let half = size.y * 0.06;
    x.cv.rect(c0.x - half, c0.y - half, half * 2.0, half * 2.0, OFF);
    for d in DPAD.iter() {
        let dv = Vec2::new(d.2 .0, d.2 .1);
        let mid = c0 + dv * arm * 1.15;
        let ext = if dv.x != 0.0 { Vec2::new(half * 2.6, half * 1.7) } else { Vec2::new(half * 2.1, half * 1.7) };
        let down = x.down(d.0);
        x.cv.rect(mid.x - ext.x * 0.5, mid.y - ext.y * 0.5, ext.x, ext.y, if down { LIT } else { OFF });
        x.cv.frame(mid.x - ext.x * 0.5, mid.y - ext.y * 0.5, ext.x, ext.y, EDGE, 2.0 * u);
        let ink = if down { Color::BLACK } else { Color::WHITE };
        let def = if side == "d" { d.4.trim_start_matches("read the ").to_uppercase() } else { d.4.to_string() };
        x.two(mid + Vec2::new(0.0, -ext.y * 0.08), ext.x - 6.0 * u, &d.3.to_uppercase(), &def, 17.0, ink);
        if down {
            x.last = format!("D-pad {}: {}", d.1, x.j(d.3, d.4));
        }
    }
    let f15 = x.fs(15.0);
    x.cv.text(c0.x - 110.0 * u, c0.y + arm * 2.35, 220.0 * u, if side == "d" { "D-pad: read the throw" } else { "D-pad: throws" }, f15, DEF_TEXT, Align::Center);
    for f in FACE.iter() {
        let c0 = x.at(f.2);
        let r = size.y * 0.072;
        let col = match f.1 { "A" => Color::srgb(0.2, 0.62, 0.3), "B" => Color::srgb(0.8, 0.22, 0.22), "X" => Color::srgb(0.2, 0.42, 0.85), _ => Color::srgb(0.85, 0.7, 0.1) };
        let down = x.down(f.0);
        let dark = col.to_srgba();
        x.cv.disc(c0, r, if down { LIT } else { Color::srgb(dark.red * 0.65, dark.green * 0.65, dark.blue * 0.65) });
        x.cv.ring(c0, r, col, 3.0 * u);
        let ink = if down { Color::BLACK } else { Color::WHITE };
        let f24 = x.fs(24.0);
        x.cv.text(c0.x - r, c0.y - r * 0.18, r * 2.0, f.1, f24, ink, Align::Center);
        x.two(c0 + Vec2::new(0.0, r * 0.32), r * 2.1, f.3, f.4, 13.0, ink);
        if down {
            x.last = format!("{}: {}", f.1, x.j(f.3, f.4));
        }
    }
    for cb in CENTRE.iter() {
        let c0 = x.at(cb.2);
        let ext = Vec2::new(size.x * 0.085, size.y * 0.075);
        let down = x.down(cb.0);
        x.cv.rect(c0.x - ext.x * 0.5, c0.y - ext.y * 0.5, ext.x, ext.y, if down { LIT } else { Color::srgb(0.42, 0.44, 0.48) });
        x.cv.frame(c0.x - ext.x * 0.5, c0.y - ext.y * 0.5, ext.x, ext.y, Color::srgb(0.65, 0.7, 0.75), 2.0 * u);
        let ink = if down { Color::BLACK } else { Color::WHITE };
        let f15 = x.fs(15.0);
        x.cv.text(c0.x - ext.x * 0.5, c0.y - ext.y * 0.5 + ext.y * 0.32, ext.x, cb.1, f15, ink, Align::Center);
        x.two(c0 + Vec2::new(0.0, ext.y * 0.2), ext.x - 4.0 * u, cb.3, cb.4, 12.0, ink);
        if down {
            x.last = format!("{}: {}", cb.1, x.j(cb.3, cb.4));
        }
    }
    for st in STICKS.iter() {
        let c0 = x.at(st.4);
        let r = size.y * 0.15;
        let clicked = x.down(st.2);
        x.cv.disc(c0, r, Color::srgb(0.08, 0.08, 0.1));
        x.cv.ring(c0, r, if clicked { LIT } else { Color::srgb(0.6, 0.6, 0.65) }, 3.0 * u);
        let v = if dev >= 0 { Vec2::new(x.axis(st.0) as f32, x.axis(st.1) as f32) } else { Vec2::ZERO };
        let pushed = v.length() > crate::pad::DEADZONE as f32;
        x.cv.disc(c0 + v.clamp_length_max(1.0) * r * 0.62, r * 0.3, if pushed { LIT } else { Color::srgb(0.45, 0.45, 0.5) });
        let f16 = x.fs(16.0);
        x.cv.text(c0.x - r, c0.y - r * 0.55, r * 2.0, st.3, f16, Color::srgb(0.85, 0.85, 0.9), Align::Center);
        x.two(c0 + Vec2::new(0.0, r * 0.55), r * 1.9, st.5, st.6, 15.0, Color::WHITE);
        if !st.7.is_empty() {
            let f12 = x.fs(12.0);
            x.cv.text(c0.x - r, c0.y + r * 1.16, r * 2.0, st.7, f12, DEF_TEXT, Align::Center);
        }
        if pushed {
            x.last = format!("{}: {}", st.3.to_lowercase(), x.j(st.5, st.6));
        } else if clicked {
            x.last = format!("{} {}", st.3.to_lowercase(), st.7);
        }
    }
    let who = if dev >= 0 { name } else { "no gamepad found: plug one in".to_string() };
    let whose = match side {
        "o" => "OFFENCE: your team has the disc",
        "d" => "DEFENCE: they have the disc",
        _ => "large: offence (you hold the disc), small: defence",
    };
    let f15 = x.fs(15.0);
    x.cv.fit(0.0, size.y * 0.985, &format!("GAMEPAD TEST  ·  {who}  ·  {whose}  ·  {}: leave it", iq_pad::hints::hint(&LEAVE, kind)), Align::Center, size.x, f15, Color::srgb(0.8, 0.9, 0.8));
    let mut last = x.last.clone();
    if last.is_empty() {
        last = ui.pad_test.as_ref().map(|p| p.last.clone()).unwrap_or_default();
    }
    if !last.is_empty() {
        let f26 = x.fs(26.0);
        x.cv.fit(0.0, size.y * 0.62, &last, Align::Center, size.x, f26, LIT);
    }
    let _ = x.u;
    if let Some(p) = ui.pad_test.as_mut() {
        p.last = last;
    }
}
