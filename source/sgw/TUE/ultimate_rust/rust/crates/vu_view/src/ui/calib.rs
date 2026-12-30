// SPDX-License-Identifier: MPL-2.0

use super::canvas::{Align, Canvas};
use super::*;
use crate::bindings::{Bind, Bindings};
use bevy::prelude::Color;
use std::collections::BTreeMap;

pub const STEPS: [(&str, &str); 19] = [
    ("y", "the TOP face button"), ("b", "the RIGHT face button"), ("x", "the LEFT face button"), ("a", "the BOTTOM face button"),
    ("up", "D-pad UP"), ("down", "D-pad DOWN"), ("left", "D-pad LEFT"), ("right", "D-pad RIGHT"),
    ("lb", "the LEFT shoulder button"), ("rb", "the RIGHT shoulder button"),
    ("lt", "the LEFT trigger (pull it all the way)"), ("rt", "the RIGHT trigger (pull it all the way)"),
    ("back", "the small LEFT middle button (Back, View, Select or minus)"),
    ("start", "the small RIGHT middle button (Start, Menu or plus)"),
    ("guide", "the HOME / Guide button in the middle (if yours has one)"),
    ("l3", "the LEFT stick pressed IN (L3)"), ("r3", "the RIGHT stick pressed IN (R3)"),
    ("ls", "the LEFT stick (push it RIGHT, then DOWN)"), ("rs", "the RIGHT stick (push it RIGHT, then DOWN)"),
];
pub fn step_label(id: &str, label: &'static str, camera_on_l3: bool) -> &'static str {
    match (id, camera_on_l3) {
        ("guide", true) => "the HOME / Guide button: not used on Windows (the camera is L3)",
        ("guide", false) => "the HOME / Guide button in the middle (if yours has one; the camera)",
        ("l3", true) => "the LEFT stick pressed IN (L3; on Windows the camera, held: your own eyes' switch)",
        ("r3", true) => "the RIGHT stick pressed IN (R3; held a second: the head tracker's recentre)",
        _ => label,
    }
}

pub const SKIP: f64 = 7.0;
pub const GAP: f64 = 0.45;
pub const QUIET: f64 = 0.5;
pub fn intro(kind: iq_pad::InputKind) -> &'static str {
    iq_pad::hints::pick(kind, "Calibrate the gamepad. Press Space to begin (Esc skips)", "Calibrate the gamepad. Press A to begin")
}

pub fn intro_room(kind: iq_pad::InputKind) -> &'static str {
    iq_pad::hints::pick(kind, "Calibrate the gamepad (needed once). Press Space to begin, Esc to skip", "Calibrate the gamepad (needed once). Press A to begin, B to skip")
}

pub const SKIP_LABEL: &str = "Skip: use the standard controls";

pub fn finish_hint(kind: iq_pad::InputKind) -> &'static str {
    iq_pad::hints::pick(kind, iq_pad::calib::KEYS_HINT, "The stick or the D-pad chooses, A takes it")
}

pub struct Calib {
    pads: Vec<i64>,
    i: i64,
    step: usize,
    t: f64,
    gap: f64,
    letters: bool,
    saved: [BTreeMap<&'static str, Bind>; 2],
    done: Vec<(usize, bool)>,
    pub traded: bool,
    every: bool,
    pub intro: bool,
    quiet: f64,
    armed: bool,
    pub finish: Option<iq_pad::calib::DoneMenu>,
    run: Option<iq_pad::calib::Run<(BTreeMap<&'static str, Bind>, bool)>>,
    nav: iq_pad::calib::StickNav,
    finish_armed: bool,
    who: Vec<String>,
    pub room: bool,
}

fn names(s: &str) -> Vec<&str> {
    s.split(';').filter(|x| !x.is_empty()).collect()
}

pub fn start(ui: &mut Ui, c: &mut Ctx, every: bool) {
    let mut pads: Vec<i64> = Vec::new();
    for d in [c.h.pad_device(), c.h.pad2_device()] {
        if d >= 0 && !pads.contains(&d) && (every || !names(&c.h.s.calibrated).contains(&c.h.dev_name(d).as_str())) {
            pads.push(d);
        }
    }
    if pads.is_empty() {
        return;
    }
    ui.calib = Some(Calib { pads, i: -1, step: 0, t: 0.0, gap: 0.0, letters: false, saved: [c.h.bind1.map.clone(), c.h.bind2.map.clone()], done: Vec::new(), traded: false, every, intro: true, quiet: QUIET, armed: false, finish: None, run: None, nav: Default::default(), finish_armed: false, who: Vec::new(), room: false });
    next_pad(ui, c);
}

pub fn start_for(ui: &mut Ui, c: &mut Ctx, pads: Vec<(i64, String)>) {
    let mut ds: Vec<i64> = Vec::new();
    let mut who: Vec<String> = Vec::new();
    for (d, n) in pads {
        if d >= 0 && !ds.contains(&d) {
            ds.push(d);
            who.push(n);
        }
    }
    if ds.is_empty() {
        return;
    }
    ui.calib = Some(Calib { pads: ds, i: -1, step: 0, t: 0.0, gap: 0.0, letters: false, saved: [c.h.bind1.map.clone(), c.h.bind2.map.clone()], done: Vec::new(), traded: false, every: false, intro: true, quiet: QUIET, armed: false, finish: None, run: None, nav: Default::default(), finish_armed: false, who, room: true });
    next_pad(ui, c);
}

pub fn is_calibrated(c: &Ctx, name: &str) -> bool {
    names(&c.h.s.calibrated).contains(&name)
}

impl Calib {
    pub fn current(&self) -> Option<i64> {
        (self.i >= 0).then(|| self.pads.get(self.i as usize).copied()).flatten()
    }

    pub fn current_player(&self) -> String {
        (self.i >= 0).then(|| self.who.get(self.i as usize).cloned()).flatten().unwrap_or_default()
    }
}

fn skip_pad(ui: &mut Ui, c: &mut Ctx) {
    if let Some(k) = ui.calib.as_mut() {
        binds(k, c).defaults();
        binds(k, c).cancel_capture();
        if std::env::var("VU_UI_LOG").is_ok() {
            eprintln!("[calib] skip pad {} ({}): the standard controls", k.i + 1, k.current_player());
        }
    }
    next_pad(ui, c);
}

pub fn skip_button(size: bevy::prelude::Vec2) -> (f32, f32, f32, f32) {
    let (_, by, _, bh) = begin_button(size);
    let (w, h) = (420.0, 48.0);
    ((size.x - w) * 0.5, (by + bh + 20.0).min(size.y - h - 10.0), w, h)
}

fn first_slot(k: &Calib, c: &Ctx) -> bool {
    (k.i == 0 && !k.room) || k.pads[k.i as usize] == c.h.pad_device()
}

fn binds<'a>(k: &Calib, c: &'a mut Ctx) -> &'a mut Bindings {
    if first_slot(k, c) { &mut c.h.bind1 } else { &mut c.h.bind2 }
}

fn next_pad(ui: &mut Ui, c: &mut Ctx) {
    let Some(k) = ui.calib.as_mut() else { return };
    k.i += 1;
    if k.i as usize >= k.pads.len() {
        end(ui, c, true);
        return;
    }
    let before = (binds(k, c).map.clone(), k.traded);
    k.run = Some(iq_pad::calib::Run::new(&before));
    first_step(k, c);
}

fn first_step(k: &mut Calib, c: &mut Ctx) {
    k.finish = None;
    binds(k, c).defaults();
    k.step = 0;
    k.letters = false;
    k.done.clear();
    k.intro = true;
    k.quiet = QUIET;
    k.armed = false;
    binds(k, c).cancel_capture();
}

fn finish(ui: &mut Ui, c: &mut Ctx) {
    let Some(k) = ui.calib.as_mut() else { return };
    binds(k, c).cancel_capture();
    let more = (k.i as usize + 1) < k.pads.len();
    let (keep, note) = if more { ("Keep and go on to the next pad", "this pad's controls as just set") } else { ("Keep these controls", "the game uses them from now on") };
    k.finish = Some(iq_pad::calib::DoneMenu::new(keep, note));
    k.nav = Default::default();
    k.finish_armed = false;
}

fn choose(ui: &mut Ui, c: &mut Ctx, ch: iq_pad::calib::Choice) {
    use iq_pad::calib::Choice;
    match ch {
        Choice::Keep | Choice::Extra(_) => next_pad(ui, c),
        Choice::Cancel => end(ui, c, false),
        Choice::Restart => {
            let Some(k) = ui.calib.as_mut() else { return };
            if let Some(mut run) = k.run.take() {
                let mut now = (binds(k, c).map.clone(), k.traded);
                run.restart(&mut now);
                binds(k, c).map = now.0;
                k.traded = now.1;
                k.run = Some(run);
            }
            first_step(k, c);
            if std::env::var("VU_UI_LOG").is_ok() {
                eprintln!("[calib] restart pad {} ({} times)", k.i + 1, k.run.as_ref().map_or(0, |r| r.restarts));
            }
        }
    }
}

pub fn choice_buttons(size: bevy::prelude::Vec2) -> [(f32, f32, f32, f32); 3] {
    let (w, h, gap) = (380.0f32.min((size.x - 80.0) / 3.0 - 20.0), 56.0, 24.0);
    let total = 3.0 * w + 2.0 * gap;
    let (x0, y) = ((size.x - total) * 0.5, size.y - h - 70.0);
    [0.0, 1.0, 2.0].map(|i| (x0 + i * (w + gap), y, w, h))
}

fn finish_input(ui: &mut Ui, c: &mut Ctx, ev: MenuEv) {
    use iq_pad::calib::Press;
    let Some(k) = ui.calib.as_mut() else { return };
    let dev = k.pads[k.i as usize];
    let press = match ev {
        MenuEv::Key { code, shift, .. } => match code {
            KEY_UP | KEY_LEFT => Some(Press::Prev),
            KEY_TAB if shift => Some(Press::Prev),
            KEY_DOWN | KEY_RIGHT | KEY_TAB => Some(Press::Next),
            KEY_ENTER | KEY_KP_ENTER | KEY_SPACE => Some(Press::Activate),
            KEY_R => Some(Press::Restart),
            KEY_ESCAPE => Some(Press::Cancel),
            _ => None,
        },
        MenuEv::Click { x, y, right: false } => choice_buttons(ui.size).iter().position(|(bx, by, bw, bh)| x >= *bx && x <= bx + bw && y >= *by && y <= by + bh).map(Press::Click),
        MenuEv::Hover { x, y, .. } => {
            if let Some(i) = choice_buttons(ui.size).iter().position(|(bx, by, bw, bh)| x >= *bx && x <= bx + bw && y >= *by && y <= by + bh) {
                if let Some(m) = k.finish.as_mut() { m.focus = i; }
            }
            None
        }
        MenuEv::Raw(crate::bindings::PadEvent::Button { device, index, pressed: true }) if device == dev && k.finish_armed => {
            let b = binds(k, c);
            let is = |id: &str| b.map.get(id) == Some(&Bind::Button(index));
            if is("up") || is("left") { Some(Press::Prev) } else if is("down") || is("right") { Some(Press::Next) } else if index == 0 || is("a") { Some(Press::Activate) } else { None }
        }
        _ => None,
    };
    let Some(p) = press else { return };
    let Some(ch) = k.finish.as_mut().and_then(|m| m.press(p)) else { return };
    choose(ui, c, ch);
}

fn finish_tick(ui: &mut Ui, c: &mut Ctx) {
    let Some(k) = ui.calib.as_mut() else { return };
    let dev = k.pads[k.i as usize];
    let Some(raw) = c.h.raw_of(dev).cloned() else { return };
    if !k.finish_armed {
        k.finish_armed = raw.buttons.iter().all(|b| !b);
    }
    let axes: Vec<(u16, f64, f64)> = raw.axes.iter().enumerate().map(|(i, v)| (i as u16, *v as f64, 0.0)).collect();
    if let Some(p) = k.nav.read(&axes, &[]) {
        if let Some(ch) = k.finish.as_mut().and_then(|m| m.press(p)) {
            choose(ui, c, ch);
        }
    }
}

fn begin(ui: &mut Ui, c: &mut Ctx) {
    let Some(k) = ui.calib.as_mut() else { return };
    k.intro = false;
    listen(k, c);
}

pub fn begin_button(size: bevy::prelude::Vec2) -> (f32, f32, f32, f32) {
    let (w, h) = (220.0, 56.0);
    ((size.x - w) * 0.5, (size.y * 0.5 + 40.0).min(size.y - h - 20.0), w, h)
}

fn listen(k: &mut Calib, c: &mut Ctx) {
    k.t = 0.0;
    k.gap = GAP;
    binds(k, c).cancel_capture();
}

fn advance(ui: &mut Ui, c: &mut Ctx, got: bool) {
    let Some(k) = ui.calib.as_mut() else { return };
    k.done.push((k.step, got));
    k.step += 1;
    while crate::pad::CAMERA_ON_L3 && k.step < STEPS.len() && STEPS[k.step].0 == "guide" {
        k.done.push((k.step, false));
        k.step += 1;
    }
    if k.step >= STEPS.len() {
        k.letters = true;
        binds(k, c).cancel_capture();
        k.t = 0.0;
        k.gap = GAP;
        return;
    }
    listen(k, c);
}

pub fn tick(ui: &mut Ui, c: &mut Ctx, dt: f64) {
    let Some(k) = ui.calib.as_mut() else { return };
    if k.finish.is_some() {
        finish_tick(ui, c);
        return;
    }
    if k.intro {
        k.quiet = (k.quiet - dt).max(0.0);
        if k.quiet <= 0.0 && !k.armed {
            let dev = k.pads[k.i as usize];
            k.armed = c.h.raw_of(dev).is_none_or(|r| r.buttons.iter().all(|b| !b));
        }
        return;
    }
    if k.gap > 0.0 {
        k.gap -= dt;
        if k.gap <= 0.0 && !k.letters {
            let dev = k.pads[k.i as usize];
            let raw = c.h.raw_of(dev).cloned();
            let id = STEPS[k.step].0;
            binds(k, c).begin_capture(id, raw.as_ref());
        }
    } else {
        k.t += dt;
        if !k.letters && k.t >= SKIP {
            advance(ui, c, false);
        }
    }
}

pub fn input(ui: &mut Ui, c: &mut Ctx, ev: MenuEv) {
    let Some(k) = ui.calib.as_mut() else { return };
    if k.finish.is_some() {
        finish_input(ui, c, ev);
        return;
    }
    if k.intro {
        let ready = k.quiet <= 0.0;
        if k.room {
            let skip = match ev {
                MenuEv::Key { code, .. } => code == KEY_ESCAPE,
                MenuEv::Raw(crate::bindings::PadEvent::Button { device, index: 1, pressed: true }) => k.armed && k.pads.contains(&device),
                MenuEv::Click { x, y, right: false } => {
                    let (bx, by, bw, bh) = skip_button(ui.size);
                    ready && x >= bx && x <= bx + bw && y >= by && y <= by + bh
                }
                _ => false,
            };
            if skip {
                skip_pad(ui, c);
                return;
            }
        }
        match ev {
            MenuEv::Key { code, .. } if code == KEY_ESCAPE => end(ui, c, false),
            MenuEv::Key { code, .. } if ready && [KEY_ENTER, KEY_KP_ENTER, KEY_SPACE].contains(&code) => begin(ui, c),
            MenuEv::Raw(crate::bindings::PadEvent::Button { device, index: 0, pressed: true }) if k.armed && k.pads.contains(&device) => begin(ui, c),
            MenuEv::Click { x, y, right: false } if ready => {
                let (bx, by, bw, bh) = begin_button(ui.size);
                if x >= bx && x <= bx + bw && y >= by && y <= by + bh {
                    begin(ui, c);
                }
            }
            _ => {}
        }
        return;
    }
    match ev {
        MenuEv::Key { code, .. } => {
            if code == KEY_ESCAPE {
                end(ui, c, false);
            } else if [KEY_ENTER, KEY_KP_ENTER, KEY_SPACE].contains(&code) {
                if !k.letters {
                    advance(ui, c, false);
                } else {
                    finish(ui, c);
                }
            }
        }
        MenuEv::Raw(pe) => {
            let device = match pe {
                crate::bindings::PadEvent::Button { device, .. } | crate::bindings::PadEvent::Motion { device, .. } => device,
            };
            if k.gap > 0.0 || device != k.pads[k.i as usize] {
                return;
            }
            if !k.letters {
                let b = binds(k, c);
                if !b.capturing.is_empty() && b.capture(pe) {
                    k.t = 0.0;
                    if b.capturing.is_empty() {
                        advance(ui, c, true);
                    }
                }
            } else if let crate::bindings::PadEvent::Button { index, pressed: true, .. } = pe {
                let b = binds(k, c);
                if b.map.get("b") == Some(&Bind::Button(index)) {
                    b.swap("a", "b");
                    b.swap("x", "y");
                    k.traded = true;
                }
                finish(ui, c);
            }
        }
        _ => {}
    }
}

pub fn end(ui: &mut Ui, c: &mut Ctx, keep: bool) {
    let Some(k) = ui.calib.take() else { return };
    if !keep {
        let [a, b] = k.saved;
        c.h.bind1.map = a;
        c.h.bind2.map = b;
    }
    c.h.bind1.cancel_capture();
    c.h.bind2.cancel_capture();
    for d in &k.pads {
        let n = c.h.dev_name(*d);
        if !names(&c.h.s.calibrated).contains(&n.as_str()) {
            c.h.s.calibrated.push_str(&format!("{n};"));
        }
    }
    c.h.calib_up = false;
    if std::env::var("VU_UI_LOG").is_ok() {
        let d = |id: &str| c.h.bind1.describe(id);
        eprintln!("[calib] end keep={keep} traded={} y={} b={} x={} a={} up={} calibrated={}", k.traded, d("y"), d("b"), d("x"), d("a"), d("up"), c.h.s.calibrated);
    }
    ui.save_settings(c);
    if keep && k.traded {
        ui.say("Nintendo-layout pad: A/B and X/Y now as printed");
    }
    if keep && k.every {
        ui.pad_test = Some(super::padtest::PadTest::default());
        c.h.pad.paused = true;
    }
}

pub fn draw(ui: &Ui, c: &Ctx, cv: &mut Canvas) {
    let Some(k) = &ui.calib else { return };
    let dev = k.pads[k.i as usize];
    let (w, h) = (cv.size.x, cv.size.y);
    cv.rect(0.0, 0.0, w, h, Color::srgba(0.02, 0.04, 0.05, 0.97));
    if k.intro {
        cv.text(80.0, 60.0, -1.0, &title(k, c, dev), 22.0, Color::WHITE, Align::Left);
        let player = k.current_player();
        if !player.is_empty() {
            cv.text(0.0, h * 0.5 - 130.0, w, &format!("{player}'s gamepad"), 34.0, Color::WHITE, Align::Center);
        }
        cv.text(0.0, h * 0.5 - 70.0, w, if k.room { intro_room(c.h.hint_kind()) } else { intro(c.h.hint_kind()) }, 30.0, Color::srgb(1.0, 0.9, 0.5), Align::Center);
        let more = "You will be asked for each button and stick in turn: press only the one asked for. A is the bottom face button.";
        cv.text(0.0, h * 0.5 - 20.0, w, more, 18.0, Color::srgb(0.82, 0.88, 0.84), Align::Center);
        let (bx, by, bw, bh) = begin_button(cv.size);
        let on = k.quiet <= 0.0;
        cv.rect(bx, by, bw, bh, if on { Color::srgb(0.1, 0.4, 0.9) } else { Color::srgb(0.25, 0.3, 0.38) });
        cv.frame(bx, by, bw, bh, Color::WHITE, 2.0);
        cv.text(bx, by + bh * 0.68, bw, "Begin", 24.0, Color::WHITE, Align::Center);
        if k.room {
            let (sx, sy, sw, sh) = skip_button(cv.size);
            cv.rect(sx, sy, sw, sh, if on { Color::srgb(0.18, 0.22, 0.28) } else { Color::srgb(0.25, 0.3, 0.38) });
            cv.frame(sx, sy, sw, sh, Color::WHITE, 1.5);
            cv.text(sx, sy + sh * 0.68, sw, SKIP_LABEL, 20.0, Color::WHITE, Align::Center);
        }
        return;
    }
    let mut lines: Vec<String> = vec![title(k, c, dev), String::new()];
    if let Some(seen) = iq_pad::sdl::seen_line() {
        lines.insert(1, seen);
    }
    let note = if first_slot(k, c) { &c.h.bind1.capture_note } else { &c.h.bind2.capture_note };
    for (i, (id, label)) in STEPS.iter().enumerate() {
        let label = step_label(id, label, crate::pad::CAMERA_ON_L3);
        let mark = match k.done.iter().find(|d| d.0 == i) {
            Some((_, true)) => "  ✓  ",
            Some((_, false)) => "  –  ",
            None if i == k.step && !k.letters => "  ▶  ",
            None => "     ",
        };
        let mut line = format!("{mark}{label}");
        if let Some((_, got)) = k.done.iter().find(|d| d.0 == i) {
            let b = if first_slot(k, c) { &c.h.bind1 } else { &c.h.bind2 };
            line += &format!("      {}", if *got { b.describe(STEPS[i].0) } else { format!("skipped: {}", b.describe(STEPS[i].0)) });
        }
        if i == k.step && !k.letters {
            line += &format!("      {}", if note.is_empty() || !note.contains("DOWN") { "press it now" } else { "now push it DOWN" });
        }
        lines.push(line);
    }
    lines.push(String::new());
    if let Some(m) = &k.finish {
        lines.push(format!("  ✓  Pad {} calibrated{}.", k.i + 1, if k.traded { " (Nintendo layout: A/B and X/Y as printed)" } else { "" }));
        lines.push(finish_hint(c.h.hint_kind()).to_string());
        let step_h = ((h - 190.0) / lines.len() as f32).min(30.0);
        for (i, l) in lines.iter().enumerate() {
            let col = if i == 0 { Color::WHITE } else if l.starts_with("  ✓  Pad") { Color::srgb(1.0, 0.9, 0.5) } else { Color::srgb(0.82, 0.88, 0.84) };
            cv.text(80.0, 50.0 + i as f32 * step_h, -1.0, l, 22.0f32.min(step_h * 0.8), col, Align::Left);
        }
        for (i, ((_, label, _), (bx, by, bw, bh))) in m.items.iter().zip(choice_buttons(cv.size)).enumerate() {
            let on = i == m.focus;
            cv.rect(bx, by, bw, bh, if on { Color::srgb(0.1, 0.4, 0.9) } else { Color::srgb(0.18, 0.22, 0.28) });
            cv.frame(bx, by, bw, bh, if on { Color::srgb(1.0, 0.9, 0.5) } else { Color::WHITE }, if on { 3.0 } else { 1.5 });
            cv.text(bx, by + bh * 0.66, bw, label, 22.0, Color::WHITE, Align::Center);
        }
        let (_, by, _, bh) = choice_buttons(cv.size)[0];
        cv.text(0.0, by + bh + 32.0, w, &m.items[m.focus].2, 18.0, Color::srgb(0.82, 0.88, 0.84), Align::Center);
        return;
    }
    if k.letters {
        lines.push("  ▶  Last: press the button marked A (so the game's A is your pad's A)".into());
    }
    lines.push(String::new());
    lines.push(format!("Enter (or {SKIP:.0} s with nothing pressed) skips a control  ·  Esc keeps your old bindings"));
    let step_h = ((h - 80.0) / lines.len() as f32).min(30.0);
    for (i, l) in lines.iter().enumerate() {
        let col = if i == 0 { Color::WHITE } else if l.starts_with("  ▶") { Color::srgb(1.0, 0.9, 0.5) } else { Color::srgb(0.82, 0.88, 0.84) };
        cv.text(80.0, 50.0 + i as f32 * step_h, -1.0, l, 22.0f32.min(step_h * 0.8), col, Align::Left);
    }
}

fn title(k: &Calib, c: &Ctx, dev: i64) -> String {
    let player = k.current_player();
    let whose = if player.is_empty() { String::new() } else { format!("{player}'s ") };
    format!("CONTROLLER CALIBRATION  ·  {whose}pad {} of {}: {}", k.i + 1, k.pads.len(), c.h.dev_name(dev))
}

#[allow(dead_code)]
fn _unused(_: &Calib) {}
