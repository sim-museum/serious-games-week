// SPDX-License-Identifier: MPL-2.0

use super::canvas::{Align, Canvas};
use super::*;
use bevy::prelude::{Color, Vec2};
use vu_sim::throw_bundle as tb;
use vu_sim::var::{Dict, Var};

const ROW_H: f32 = 21.0;
const BAR: f32 = 46.0;
const NAME: f32 = 300.0;
const CW: f32 = 32.0;
const GAP: f32 = 7.0;
const KEYS: f32 = 112.0;
const HEAD_H: f32 = 92.0;
const FOOT_H: f32 = 82.0;
const KB_KEYS: f32 = 420.0;
const INK: Color = Color::srgb(0.92, 0.94, 0.98);
const DIM: Color = Color::srgb(0.55, 0.58, 0.62);
const DONE: Color = Color::srgb(0.55, 0.9, 0.6);
const BLUE: Color = Color::srgb(0.3, 0.6, 1.0);
const HEAD: Color = Color::srgb(1.0, 0.9, 0.5);
const LIT: Color = Color::srgb(1.0, 0.85, 0.3);
const COLS: [(&str, usize, [f32; 3]); 10] = [
    ("◀", 0, [0.95, 0.6, 0.25]), ("▶", 0, [0.95, 0.6, 0.25]), ("▲", 0, [0.95, 0.6, 0.25]), ("▼", 0, [0.95, 0.6, 0.25]),
    ("LB", 1, [0.7, 0.5, 1.0]), ("RB", 1, [0.7, 0.5, 1.0]), ("LT", 2, [0.3, 0.85, 0.95]), ("RT", 2, [0.3, 0.85, 0.95]),
    ("X", 3, [0.35, 0.55, 1.0]), ("Y", 3, [1.0, 0.85, 0.25]),
];
const GROUPS: [&str; 4] = ["D-pad", "bumpers", "triggers", "buttons"];
const KEY_HEADS: [&str; 10] = ["←", "→", "↑", "↓", "4", "6", "7", "9", "2", "8"];

fn dpad_of(b: &str) -> i64 {
    match b { "backhand" => 0, "forehand" => 1, "hammer" => 2, "floater" | "dump" => 3, _ => -1 }
}
fn arrow_of(b: &str) -> &'static str {
    match b { "backhand" => "←", "forehand" => "→", "hammer" => "↑", "floater" | "dump" => "↓", _ => "?" }
}
fn s(d: &Dict, k: &str) -> String {
    match d.get(k, "") {
        Var::Str(x) => x.to_string(),
        _ => String::new(),
    }
}
fn b(d: &Dict, k: &str) -> bool {
    d.get(k, false).b()
}

pub(crate) fn key_recipe(r: &Dict) -> String {
    let btn = s(r, "button");
    if btn.is_empty() {
        return s(r, "keys");
    }
    let (lb, rb, x, y) = (b(r, "lb"), b(r, "rb"), b(r, "x"), b(r, "y"));
    let bent = lb || rb;
    let axis = s(r, "axis");
    let mut parts: Vec<String> = vec![format!("hold {}", arrow_of(&btn))];
    if btn == "hammer" {
        if lb { parts.push("4 blade".into()); }
        if rb { parts.push("6 scoober".into()); }
        if y { parts.push("8 upside-down backhand".into()); }
    } else if btn == "floater" {
        if y { parts.push("8 floater".into()); }
    } else {
        if lb { parts.push("4 inside-out".into()); }
        if rb { parts.push("6 outside-in".into()); }
        if x { parts.push(if !(bent && axis == "lt") { "2 low".into() } else { "2 (with 7: the bounce)".into() }); }
        if y { parts.push("8 high release".into()); }
    }
    let sweep = match axis.as_str() {
        "lt" => {
            let m7 = if btn == "hammer" { "arc: low to high" } else if bent && x { "air bounce" } else if bent { "hook height" } else { "touch to air bounce" };
            format!("7 {m7}")
        }
        "rt" => {
            let m9 = if btn == "hammer" {
                if y { "roll-over" } else if bent { "angle off vertical" } else { "tilt" }
            } else if btn == "floater" { "float (all the way: the cloud)" } else if bent { "more bend" } else { "more speed" };
            format!("9 {m9}")
        }
        "both" => "7 + 9 high release (or 8)".into(),
        _ => String::new(),
    };
    if !sweep.is_empty() {
        parts.push(format!("{}{}", sweep, if tb::is_band(r) { "  +/− level" } else { "" }));
    }
    parts.join("  ·  ")
}

pub(crate) fn kbd_recipe(r: &Dict) -> String {
    let id = s(r, "id");
    match crate::variety::KEY_ONLY.iter().find(|k| k.0 == id) {
        Some((_, _, keys)) => format!("top row: {keys}"),
        None => key_recipe(r),
    }
}

fn fake_rows(c: &Ctx) -> Vec<(String, &'static str, &'static str, bool)> {
    if !c.sim.m.ttb_fakes_on() {
        return vec![];
    }
    c.sim.m.ttb_fakes.iter().map(|(id, made)| {
        let f = crate::variety::FAKES.iter().find(|f| f.0 == id.as_str());
        (id.clone(), f.map_or("?", |f| f.1), f.map_or("", |f| f.4), *made)
    }).collect()
}

fn col_x(c: usize) -> f32 {
    14.0 + BAR + NAME + c as f32 * CW + COLS[c].1 as f32 * GAP
}

fn width(keys: bool, kb: bool) -> f32 {
    if kb { 14.0 + BAR + NAME + KB_KEYS + 14.0 } else { col_x(COLS.len() - 1) + CW + if keys { 10.0 + KEYS } else { 0.0 } + 14.0 }
}

fn cell(r: &Dict, c: usize) -> &'static str {
    if !tb::made_with(r, "pad") {
        return "";
    }
    let axis = s(r, "axis");
    match c {
        0..=3 => if dpad_of(&s(r, "button")) == c as i64 { "hold" } else { "" },
        4 => if b(r, "lb") { "hold" } else { "" },
        5 => if b(r, "rb") { "hold" } else { "" },
        6 => if axis == "lt" || axis == "both" { "sweep" } else { "" },
        7 => if axis == "rt" || axis == "both" { "sweep" } else { "" },
        8 => if b(r, "x") { "hold" } else { "" },
        _ => if b(r, "y") { "hold" } else if axis == "both" { "alt" } else { "" },
    }
}

fn held(c: &Ctx, i: usize) -> f32 {
    let p = &c.h.pad;
    match i {
        0..=3 => if dpad_of(&p.ttb_held) == i as i64 { 1.0 } else { 0.0 },
        4 => p.lb_down as i32 as f32,
        5 => p.rb_down as i32 as f32,
        6 => p.lt as f32,
        7 => p.rt as f32,
        8 => p.x_down as i32 as f32,
        _ => p.y_down as i32 as f32,
    }
}

fn kb_held(c: &Ctx) -> String {
    let p = &c.h.pad;
    let mut out: Vec<String> = vec![];
    if !p.ttb_held.is_empty() { out.push(arrow_of(&p.ttb_held).to_string()); }
    if p.lb_down { out.push("4".into()); }
    if p.rb_down { out.push("6".into()); }
    if p.x_down { out.push("2".into()); }
    if p.y_down { out.push("8".into()); }
    let lvl = |v: f64| vu_sim::key_throw::LEVELS.iter().position(|x| (*x - (v * 20.0).round() / 20.0).abs() < 1e-9);
    if p.lt > 0.0 { out.push(lvl(p.lt).map_or("7".to_string(), |i| format!("7 at {i}"))); }
    if p.rt > 0.0 { out.push(lvl(p.rt).map_or("9".to_string(), |i| format!("9 at {i}"))); }
    out.join("  ·  ")
}

fn draw_cell(cv: &mut Canvas, x: f32, y: f32, kind: &str, col: Color, live: bool) {
    let mut col = col.to_srgba();
    if !live {
        col = bevy::prelude::Srgba::new(col.red * 0.45, col.green * 0.45, col.blue * 0.45, col.alpha);
    }
    let col: Color = col.into();
    let (bx, by, bw, bh) = (x + 3.0, y - 15.0, CW - 6.0, 15.0);
    match kind {
        "hold" => cv.rect(bx, by, bw, bh, col),
        "sweep" => {
            let c = col.to_srgba();
            cv.rect(bx, by, bw, bh, Color::srgba(c.red, c.green, c.blue, 0.18));
            cv.polygon(&[Vec2::new(bx, by + bh), Vec2::new(bx + bw, by + bh), Vec2::new(bx + bw, by)], col);
        }
        "alt" => cv.frame(bx, by, bw, bh, col, 1.5),
        _ => cv.rect(bx, by, bw, bh, Color::srgba(1.0, 1.0, 1.0, 0.04)),
    }
}

pub fn draw(c: &mut Ctx, cv: &mut Canvas) {
    if c.sim.m.ttb_rows.is_empty() {
        return;
    }
    let rows = tb::rows();
    let ttb_adv = c.sim.m.ttb_advanced;
    let device = c.sim.m.ttb_device.clone();
    let keys = device == "keys";
    let shown: Vec<usize> = (0..rows.len()).filter(|&i| {
        let r = rows.at(i as i64).dict();
        (ttb_adv || vu_sim::match_::consts::TTB_BASIC.contains(&s(&r, "id").as_str())) && (keys || tb::made_with(&r, &device))
    }).collect();
    let fakes = fake_rows(c);
    let more = if ttb_adv { 0.0 } else { 18.0 };
    let h = HEAD_H + (shown.len() + fakes.len()) as f32 * ROW_H + FOOT_H + more;
    let kbk = c.h.hint_kind().has_keyboard();
    let kb = kbk && (device == "pad" || device == "kbd");
    let w = width(keys, kb);
    let k = 1.0f32.min(((cv.size.y - 24.0) / h).min(cv.size.x * 0.5 / w));
    cv.set_transform(Vec2::new(cv.size.x - w * k - 12.0, 12.0), k);
    cv.rect(0.0, 0.0, w, h, Color::srgba(0.03, 0.06, 0.12, 0.86));
    cv.frame(0.0, 0.0, w, h, Color::srgba(0.35, 0.6, 1.0, 0.7), 2.0);
    let cn = c.sim.m.ttb_count();
    let mut head = format!("THE THROW BUNDLE   {} of {} made", cn.at(0).i(), cn.at(1).i());
    if !c.sim.m.ttb_todo.is_empty() {
        head = format!("THE THROW BUNDLE   working out the throws… {} left", c.sim.m.ttb_todo.len());
    } else if c.sim.m.ttb_next_in > 0.0 {
        head = "EVERY THROW MADE!   a new basket next".into();
    }
    cv.fit(14.0, 26.0, &head, Align::Left, w - 28.0, 18.0, HEAD);
    let dev = match device.as_str() {
        "kbd" => "the keyboard (the arrows, the number pad, the top row's numbers)",
        "pad" if kbk => "the keyboard (the arrows and the number pad)",
        "pad" => "the gamepad",
        _ => "the keyboard",
    };
    let dist = c.sim.m.holder.map_or(0.0, |hh| {
        let (b, p) = (c.sim.m.basket, c.sim.m.pl[hh].pos);
        ((b.x - p.x).powi(2) + (b.z - p.z).powi(2)).sqrt()
    });
    cv.fit(14.0, 46.0, &format!("Goals: the throws {} makes  ·  {:.0} m to the basket ({} locks on)  ·  rounds cleared {}", dev, dist, if kbk { "right click" } else { "right stick" }, c.sim.m.ttb_rounds), Align::Left, w - 28.0, 13.0, DIM);
    if kb {
        cv.fit(14.0 + BAR, 86.0, "Throw   (✗ out of reach)", Align::Left, NAME, 15.0, INK);
        let how = if device == "kbd" { "Keys: hold the arrow, tap the number pad's keys, let the arrow go; a top-row number throws at once" } else { "Keys: hold the arrow, tap the number pad's keys, let the arrow go" };
        cv.fit(14.0 + BAR + NAME, 86.0, how, Align::Left, KB_KEYS, 13.0, INK);
        let hn = kb_held(c);
        cv.fit(14.0 + BAR + NAME, 66.0, &if hn.is_empty() { "On now:  nothing".to_string() } else { format!("On now:  {hn}") }, Align::Left, KB_KEYS, 13.0, if hn.is_empty() { DIM } else { LIT });
    } else {
        for g in 0..GROUPS.len() {
            let first = COLS.iter().position(|c| c.1 == g).unwrap();
            let last = COLS.iter().rposition(|c| c.1 == g).unwrap();
            let (x0, x1) = (col_x(first), col_x(last) + CW);
            let names = if kbk { ["arrows", "4 · 6", "7 · 9", "2 · 8"] } else { GROUPS };
            cv.fit(x0, 64.0, names[g], Align::Center, x1 - x0, 11.0, DIM);
            cv.line(Vec2::new(x0 + 2.0, 68.0), Vec2::new(x1 - 2.0, 68.0), Color::srgba(0.55, 0.58, 0.62, 0.6), 1.0);
        }
        cv.fit(14.0 + BAR, 86.0, "Throw   (✗ out of reach)", Align::Left, NAME, 15.0, INK);
        for i in 0..COLS.len() {
            let x = col_x(i);
            let v = held(c, i);
            if v > 0.0 {
                let l = LIT.to_srgba();
                let col = Color::srgba(l.red, l.green, l.blue, 0.75);
                if i == 6 || i == 7 {
                    cv.rect(x + 1.0, 72.0 + 19.0 * (1.0 - v), CW - 2.0, 19.0 * v, col);
                } else {
                    cv.rect(x + 1.0, 72.0, CW - 2.0, 19.0, col);
                }
            }
            cv.fit(x, 87.0, if kbk { KEY_HEADS[i] } else { COLS[i].0 }, Align::Center, CW, 14.0, if v >= 0.5 { Color::BLACK } else { INK });
        }
    }
    let kx = col_x(COLS.len() - 1) + CW + 10.0;
    if keys {
        cv.fit(kx, 86.0, "Keys", Align::Left, KEYS, 15.0, INK);
    }
    let now = c.h.pad.ttb_now();
    cv.line(Vec2::new(10.0, HEAD_H), Vec2::new(w - 10.0, HEAD_H), Color::srgba(0.35, 0.6, 1.0, 0.5), 1.0);
    let ready = c.sim.m.ttb_ready();
    let last_id = c.sim.m.ttb_last.clone();
    for (n_row, &i) in shown.iter().enumerate() {
        let r = rows.at(i as i64).dict();
        let y = HEAD_H + (n_row + 1) as f32 * ROW_H;
        let goal = c.sim.m.ttb_goal(i as i64);
        let clear = goal && c.sim.m.ttb_row_clear(i as i64);
        if s(&r, "id") == last_id {
            cv.rect(6.0, y - ROW_H + 3.0, w - 12.0, ROW_H, Color::srgba(0.3, 0.55, 1.0, 0.3));
        } else if n_row % 2 == 1 {
            cv.rect(6.0, y - ROW_H + 3.0, w - 12.0, ROW_H, Color::srgba(1.0, 1.0, 1.0, 0.03));
        }
        let live = c.sim.m.ttb_live(i as i64);
        let n = live.len().max(1);
        let bw = (BAR - 12.0) / n as f32;
        let done = match c.sim.m.ttb_rows.at(i as i64) {
            Var::Dict(d) => d.at("done").arr(),
            _ => vu_sim::var::Arr::new(),
        };
        for sl in 0..live.len() {
            let mut col = Color::srgb(0.25, 0.27, 0.3);
            if goal && live.at(sl as i64).b() {
                col = if done.at(sl as i64).b() { DONE } else { BLUE };
            }
            cv.rect(12.0 + sl as f32 * bw, y - 14.0, bw - 2.0, 11.0, col);
        }
        if s(&r, "id") == now.0 {
            let ks = tb::slice_of(&r, now.1) as f32;
            cv.frame(12.0 + ks * bw - 1.5, y - 15.5, bw + 1.0, 14.0, Color::WHITE, 2.0);
        }
        let ink = if goal && !clear { INK } else if clear { DONE } else { DIM };
        let mut name = s(&r, "name");
        if !tb::made_with(&r, &device) {
            name += "  (the other controller's)";
        } else if ready && !goal {
            name = format!("✗ {name}");
        }
        cv.fit(14.0 + BAR, y - 3.0, &name, Align::Left, NAME - 6.0, 13.0, ink);
        if kb {
            cv.fit(14.0 + BAR + NAME, y - 3.0, &kbd_recipe(&r), Align::Left, KB_KEYS - 6.0, 12.0, if goal { ink } else { DIM });
        } else {
            for j in 0..COLS.len() {
                let cc = COLS[j].2;
                draw_cell(cv, col_x(j), y, cell(&r, j), Color::srgb(cc[0], cc[1], cc[2]), goal || !tb::made_with(&r, "pad"));
            }
        }
        if keys {
            let kt = s(&r, "keys");
            cv.fit(kx, y - 3.0, &kt, Align::Left, KEYS, 12.0, if kt.is_empty() { DIM } else { ink });
        }
    }
    for (n, (id, name, recipe, made)) in fakes.iter().enumerate() {
        let y = HEAD_H + (shown.len() + n + 1) as f32 * ROW_H;
        if *id == last_id {
            cv.rect(6.0, y - ROW_H + 3.0, w - 12.0, ROW_H, Color::srgba(0.3, 0.55, 1.0, 0.3));
        } else if (shown.len() + n) % 2 == 1 {
            cv.rect(6.0, y - ROW_H + 3.0, w - 12.0, ROW_H, Color::srgba(1.0, 1.0, 1.0, 0.03));
        }
        cv.rect(12.0, y - 14.0, BAR - 14.0, 11.0, if *made { DONE } else { BLUE });
        let ink = if *made { DONE } else { INK };
        cv.fit(14.0 + BAR, y - 3.0, name, Align::Left, NAME - 6.0, 13.0, ink);
        cv.fit(14.0 + BAR + NAME, y - 3.0, recipe, Align::Left, KB_KEYS - 6.0, 12.0, ink);
    }
    let fh = h - more;
    let ly = fh - FOOT_H + 20.0;
    let mut lx = 14.0;
    if kb {
        cv.fit(14.0, ly - 3.0, "Number pad: 4 inside-out  6 outside-in  7 bounce  9 more  2 low  8 high  5 fake  0 clears.  Tap once on, again off; 7 and 9 come on at full,", Align::Left, w - 28.0, 12.0, INK);
    } else {
        for (kind, txt) in [("hold", "held as it throws"), ("sweep", "swept from none to full"), ("alt", "or instead")] {
            draw_cell(cv, lx, ly, kind, INK, true);
            cv.text(lx + CW + 2.0, ly - 3.0, -1.0, txt, 12.0, INK, Align::Left);
            lx += CW + 12.0 + super::canvas::measure(txt, 12.0);
        }
    }
    cv.fit(14.0, fh - 43.0, if kbk { "+ and − step the last one a quarter: one of the row's four boxes. Each row says what its keys do." } else { "Hold the buttons, press the D-pad last; still holding it, move the trigger through its travel." }, Align::Left, w - 28.0, 12.0, DIM);
    if !c.h.pad.ttb_read.is_empty() {
        cv.fit(14.0, fh - 26.0, &format!("Last read: {}", c.h.pad.ttb_read), Align::Left, w - 28.0, 12.0, INK);
    }
    cv.fit(14.0, fh - 9.0, &format!("Every other command: {}, then Help.", if kbk { "Esc" } else { "Start" }), Align::Left, w - 28.0, 13.0, HEAD);
    if more > 0.0 {
        cv.fit(14.0, h - 9.0, &format!("Every other throw: {}, Practice, \"Advanced\", \"The throw bundle, advanced\".", if kbk { "Esc" } else { "Start" }), Align::Left, w - 28.0, 13.0, HEAD);
    }
    cv.set_transform(Vec2::ZERO, 1.0);
}
