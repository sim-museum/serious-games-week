// SPDX-License-Identifier: MPL-2.0

use crate::canvas::{Align, Canvas};
use bevy::prelude::*;
use vu_sim::throw_bundle;

const ROW_H: f32 = 18.0;
const NAME: f32 = 240.0;
const CW: f32 = 25.0;
const GAP: f32 = 6.0;
const KEYS: f32 = 108.0;
const HEAD_H: f32 = 64.0;
const SEC_H: f32 = 22.0;
const FOOT_H: f32 = 46.0;
const PANEL_GAP: f32 = 18.0;

fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::srgb(r, g, b)
}
fn ink() -> Color {
    rgb(0.92, 0.94, 0.98)
}
fn dim() -> Color {
    rgb(0.6, 0.63, 0.67)
}
fn head() -> Color {
    rgb(1.0, 0.9, 0.5)
}
fn sec_c() -> Color {
    rgb(0.55, 0.9, 0.6)
}

fn cols() -> Vec<(&'static str, &'static str, usize, Color)> {
    let dpad = rgb(0.95, 0.6, 0.25);
    let bump = rgb(0.7, 0.5, 1.0);
    let trig = rgb(0.3, 0.85, 0.95);
    let stick = rgb(0.55, 0.85, 0.45);
    let mid = rgb(0.8, 0.8, 0.85);
    vec![
        ("L", "◀", 0, dpad),
        ("R", "▶", 0, dpad),
        ("U", "▲", 0, dpad),
        ("D", "▼", 0, dpad),
        ("LB", "LB", 1, bump),
        ("RB", "RB", 1, bump),
        ("LT", "LT", 1, trig),
        ("RT", "RT", 1, trig),
        ("A", "A", 2, rgb(0.35, 0.85, 0.35)),
        ("B", "B", 2, rgb(0.95, 0.35, 0.3)),
        ("X", "X", 2, rgb(0.35, 0.55, 1.0)),
        ("Y", "Y", 2, rgb(1.0, 0.85, 0.25)),
        ("LS", "LS", 3, stick),
        ("RS", "RS", 3, stick),
        ("L3", "L3", 3, stick),
        ("R3", "R3", 3, stick),
        ("Back", "Bk", 4, mid),
        ("Start", "St", 4, mid),
        ("Guide", "Gd", 4, mid),
    ]
}

const GROUPS: [&str; 5] = ["D-pad", "shoulders", "face buttons", "sticks (3: click)", "centre"];
const KBD_GROUPS: [&str; 5] = ["arrows", "number pad", "number pad", "mouse · right button · . · V", "F1 · Esc · C"];
const KBD_HEADS: &[(&str, &str)] = &[
    ("L", "←"), ("R", "→"), ("U", "↑"), ("D", "↓"), ("LB", "4"), ("RB", "6"), ("LT", "7"), ("RT", "9"), ("A", "5"), ("B", "3"),
    ("X", "2"), ("Y", "8"), ("LS", "ms"), ("RS", "RMB"), ("L3", "."), ("R3", "V"), ("Back", "F1"), ("Start", "Esc"), ("Guide", "C"),
];

type Cells = Vec<(&'static str, &'static str)>;

#[derive(Clone)]
pub enum Row {
    Sec(String),
    Cmd(String, Cells, String),
    Throws,
}

fn sec(t: &str) -> Row {
    Row::Sec(t.to_string())
}
fn cmd(n: &str, cells: &[(&'static str, &'static str)], keys: &str) -> Row {
    Row::Cmd(n.to_string(), cells.to_vec(), keys.to_string())
}

const CAMERA_BUTTON: &str = crate::pad::pad_words(crate::pad::CAMERA);
const EYES_ROW: &str = if crate::pad::CAMERA_ON_L3 {
    "Your own eyes: look round (Home or R3 held a second: recentre the head tracker)"
} else {
    "Your own eyes: look round (Home or both sticks in: recentre the head tracker)"
};
const SWITCH_ROW: &str = if crate::pad::CAMERA_ON_L3 {
    "Your own eyes, offence: L3 held switches the left stick (your head or the aim)"
} else {
    "Your own eyes, offence: L3 switches the left stick (your head or the aim)"
};
const KBD_EYES_ROW: &str = "Your own eyes: look round (Home: recentre the head tracker)";
const KBD_SWITCH_ROW: &str = "Your own eyes, offence: . switches the mouse (your head or the aim)";

fn kbd_name(name: &str) -> String {
    match name {
        "Huck past 32 m (LB hyzer, RT angle)" => "Huck past 32 m (4 hyzer, 9 angle)",
        "Fake that throw (A held + D-pad)" => "Fake that throw (5 held + an arrow)",
        "Pivot fake (A alone)" => "Pivot fake (5 alone)",
        "Play calls: B, then Y / B / A / X" => "Play calls: 3, then 8 / 3 / 5 / 2",
        "Set plays: Back held, ▲▼, B runs" => "Set plays",
        "Huddle: Y zone / ho · B person / vert" => "Huddle: 8 zone / ho · 3 person / vert",
        "A call: A no contest · B contest" => "A call: Y no contest · N contest",
        "Practice dialog: ▲▼ line, ◀▶ switch, A" => "Practice dialog: ▲▼ line, ◀▶ switch, Enter",
        "Throw practice: L3 ribbon, again throws it" => "Throw practice: G ribbon, again throws it",
        "Instant replay (a game: R3, no call to make)" => "Instant replay (a game: R, no call to make)",
        "Pick a team-mate, RB: switch to her" => "Pick a team-mate, Tab: switch to her",
        "Lay out (the left stick: which way)" => "Lay out (the arrows: which way)",
        "Calls menu: Back held, ▲▼, B calls" => "Calls menu",
        n if n == EYES_ROW => KBD_EYES_ROW,
        n if n == SWITCH_ROW => KBD_SWITCH_ROW,
        n => n,
    }
    .to_string()
}

fn kbd_row(name: &str) -> Option<(Cells, &'static str)> {
    let r = |cells: &[(&'static str, &'static str)], keys: &'static str| Some((cells.to_vec(), keys));
    match name {
        "Pick a team-mate (she cuts, aim locks)" => r(&[("RS", "h")], "num Enter: next"),
        "Move your defender (only you move her; Settings: Computer runs my defender)" => r(&[], "WASD"),
        "Pick a team-mate, Tab: switch to her" => r(&[], "Tab"),
        "Lay out (the arrows: which way)" => r(&[("LT", "h")], "WASD: which way"),
        "Set plays" => r(&[], "P (the play)"),
        "Calls menu" => r(&[], "F force · Z zone"),
        "Throw practice: G ribbon, again throws it" => r(&[("L3", "h")], "G too"),
        "End a goal's replay" => r(&[], "R · Esc"),
        "Instant replay (a game: R, no call to make)" => r(&[("R3", "h")], "R"),
        "Huddle: a slow breath (held)" => r(&[("X", "h")], "2 held, B held"),
        "Huck past 32 m (4 hyzer, 9 angle)" => r(&[("LS", "h"), ("L", "o"), ("R", "o"), ("LB", "h"), ("RT", "s")], ""),
        "Pull: distance or rolling" => r(&[("L", "o"), ("R", "o"), ("U", "o"), ("D", "o"), ("LB", "o"), ("RB", "o")], "arrows"),
        "Camera (tap; the last view: your own eyes)" => r(&[(CAMERA_BUTTON, "h")], "C"),
        "Floater to cloud" => r(&[], "↓+9 cloud, +8 high"),
        "Dump: to the target when it is behind you, else to the dump" => r(&[("D", "h")], "(only back)"),
        n if n == KBD_SWITCH_ROW => r(&[("L3", "h")], "."),
        _ => None,
    }
}

fn kbd_defence() -> Vec<Row> {
    let k = |n: &str, keys: &str| cmd(n, &[], keys);
    vec![
        sec("DEFENCE (keys, each at once)"),
        k("Tight view at 25%, on / off (O or D)", "Space"),
        k("Move your defender (only you move her; Settings: Computer runs my defender)", "arrows / WASD"),
        k("You: the defender the mouse points at", "mouse + 5"),
        k("You: the next defender (each Tab another)", "Tab"),
        k("Back on the thrower's mark", "."),
        k("On the mark: tight and low (again: off)", "8"),
        k("On the mark: strike, the force side", "2"),
        k("On the mark: deny high", "3"),
        k("Force backhand · force forehand", "4 · 6"),
        k("Straight up · trap", "/ · +"),
        k("Zone · man", "* · −"),
        k("Up! (team-mates turn to the disc)", "0"),
        k("Switch!", "1"),
        k("Lay out (the arrows: which way)", "7"),
        k("Jump", "9"),
        k("A call when lit", "V"),
    ]
}

fn offence() -> Vec<Row> {
    vec![
        sec("OFFENCE: aim and pick"),
        cmd("Aim anywhere: the target moves freely (push further: faster)", &[("LS", "h")], "mouse"),
        cmd("Its flight as a blue ribbon: Settings, Show throw path (off at first)", &[], ""),
        cmd("Pick a team-mate (she cuts, aim locks)", &[("RS", "h")], ""),
        cmd("Aim back to 12 m upfield", &[("L3", "h")], ""),
        cmd("No disc: run your player (match)", &[("LS", "h")], "arrows"),
        sec("OFFENCE: the throws and the fakes (the throw list)"),
        Row::Throws,
        cmd("Huck past 32 m (LB hyzer, RT angle)", &[("LS", "h"), ("L", "o"), ("R", "o"), ("LB", "h"), ("RT", "s")], "Space + click"),
        cmd("Dump: to the target when it is behind you, else to the dump", &[("D", "h")], ""),
        sec("OFFENCE: calls"),
        cmd("Play calls: B, then Y / B / A / X", &[("B", "h"), ("A", "o"), ("X", "o"), ("Y", "o")], "P (the play)"),
        cmd("Set plays: Back held, ▲▼, B runs", &[("Back", "h"), ("U", "o"), ("D", "o"), ("LS", "o"), ("B", "h")], ""),
        cmd("A call when lit (a foul, a pick…); else the replay", &[("R3", "h")], "V · R replay"),
        sec("OFFENCE: keys only"),
        cmd("Run one of your own (each Tab the next)", &[], "Tab"),
        cmd("High release toggle (shoulder)", &[], "H"),
        cmd("Bent back (inside-out break)", &[], "Shift + click"),
        cmd("Blade · upside-down forehand (scoober) · push pass", &[], "4 · 5 · 6, click"),
        cmd("Lefty forehand (off hand)", &[], "8, click"),
    ]
}

fn defence() -> Vec<Row> {
    vec![
        sec("DEFENCE"),
        cmd("Move your defender (only you move her; Settings: Computer runs my defender)", &[("LS", "h")], "WASD / arrows"),
        cmd("Next defender nearer the disc", &[("LB", "h")], "Tab"),
        cmd("Next defender further from the disc", &[("RB", "h")], "Tab"),
        cmd("Pick a team-mate, RB: switch to her", &[("RS", "h"), ("RB", "h")], ""),
        cmd("Back on the thrower's mark", &[("L3", "h")], ""),
        cmd("Read: ◀bh ▶fh ▲hammer ▼dump", &[("L", "o"), ("R", "o"), ("U", "o"), ("D", "o")], ""),
        cmd("On the mark: tight and low (again: off)", &[("Y", "h")], ""),
        cmd("On the mark: strike, the force side", &[("X", "h")], ""),
        cmd("On the mark: deny high", &[("B", "h")], ""),
        cmd("Off the mark: Poach!", &[("Y", "h")], ""),
        cmd("Off the mark: I've got deep!", &[("X", "h")], ""),
        cmd("Off the mark: Switch!", &[("B", "h")], ""),
        cmd("Up! (team-mates turn to the disc)", &[("A", "h")], ""),
        cmd("Lay out (the left stick: which way)", &[("LT", "h"), ("LS", "o")], ""),
        cmd("Jump", &[("RT", "h")], ""),
        cmd("Calls menu: Back held, ▲▼, B calls", &[("Back", "h"), ("U", "o"), ("D", "o"), ("LS", "o"), ("B", "h")], "F force · Z zone"),
        cmd("A call when lit; else the replay", &[("R3", "h")], "V · R replay"),
        sec("BETWEEN POINTS"),
        cmd("Huddle: the line", &[("LB", "o"), ("RB", "o")], "[ ]"),
        cmd("Huddle: Y zone / ho · B person / vert", &[("Y", "o"), ("B", "o")], "Z · P"),
        cmd("Huddle force: ◀fh ▶bh ▲up ▼trap", &[("L", "o"), ("R", "o"), ("U", "o"), ("D", "o")], "F"),
        cmd("Huddle: a slow breath (held)", &[("X", "h")], "B held"),
        cmd("Huddle: ready", &[("A", "h")], "Space, num Enter"),
        cmd("Pull: distance or rolling", &[("L", "o"), ("R", "o"), ("U", "o"), ("D", "o"), ("LB", "o"), ("RB", "o"), ("LS", "o")], "arrows"),
        cmd("Pull: pull it", &[("A", "h")], "Space, num Enter, click"),
        cmd("A call: A no contest · B contest", &[("A", "o"), ("B", "o")], "Y · N · Backspace"),
        sec("ANY TIME"),
        cmd("Camera (tap; the last view: your own eyes)", &[(CAMERA_BUTTON, "h")], "C"),
        cmd(EYES_ROW, &[("RS", "h")], "the mouse"),
        cmd(SWITCH_ROW, &[("L3", "h")], "."),
        cmd("Controls card, show or hide (tap)", &[("Back", "h")], "F1"),
        cmd("Chat (a network game): type, Enter sends", &[], "Enter"),
        cmd("Menu and pause", &[("Start", "h")], "Esc"),
        cmd("Pick anything on a menu: both sticks in (a joystick: Back, then A)", &[("L3", "o"), ("R3", "o")], ""),
        cmd("Practice dialog: ▲▼ line, ◀▶ switch, A", &[("U", "o"), ("D", "o"), ("L", "o"), ("R", "o"), ("A", "h")], "arrows, Enter · R"),
        cmd("Throw practice: L3 ribbon, again throws it", &[("L3", "o"), ("R3", "o")], ""),
        cmd("End a goal's replay", &[("A", "o"), ("B", "o")], ""),
        cmd("Instant replay (a game: R3, no call to make)", &[("R3", "o")], ""),
        cmd("Spirit circle: another game", &[("A", "h")], "Space, num Enter"),
        cmd("Inner world · light · speed · autoplay", &[], "I · L · - · F1"),
        cmd("This help", &[], "?"),
    ]
}

fn simple_offence() -> Vec<Row> {
    vec![
        sec("OFFENCE (Simple)"),
        cmd("Aim anywhere: the target moves freely", &[("LS", "h")], "mouse"),
        cmd("Pick a team-mate (she cuts, the target snaps to her)", &[("RS", "h")], "right click"),
        cmd("Throw to the target", &[("A", "h")], "click"),
        cmd("Or choose the throw: ▲ hammer ◀ backhand ▶ forehand ▼ dump", &[("U", "o"), ("L", "o"), ("R", "o"), ("D", "o")], ""),
        cmd("Dump (to the target when it is behind you)", &[("B", "h")], ""),
        cmd("Fake that throw: X held + D-pad (LB too: low)", &[("X", "h"), ("LB", "o"), ("L", "o"), ("R", "o"), ("U", "o"), ("D", "o")], "Shift + arrow"),
        cmd("Pivot fake: X alone (LB held: low)", &[("X", "h"), ("LB", "o")], "num 5"),
        cmd("Huck to the deepest cutter", &[("Y", "h")], "Space + click"),
        cmd("A call when lit", &[("Y", "o"), ("R3", "o")], "V"),
        sec("DEFENCE (Simple)"),
        cmd("Move your defender (Settings: Computer runs my defender)", &[("LS", "h")], "WASD / arrows"),
        cmd("Play the disc (jump, dive, block)", &[("A", "h")], ""),
        cmd("The defender nearest the disc", &[("B", "h")], "Tab"),
        cmd("Switch!", &[("X", "h")], ""),
        cmd("A call when lit", &[("Y", "o"), ("R3", "o")], "V"),
    ]
}

fn simple_other() -> Vec<Row> {
    vec![
        sec("ANY TIME (Simple)"),
        cmd("Camera (the last view: your own eyes)", &[(CAMERA_BUTTON, "h")], "C"),
        cmd("Your own eyes: look round", &[("RS", "h")], "the mouse"),
        cmd("Controls card, show or hide", &[("Back", "h")], "F1"),
        cmd("Menu and pause", &[("Start", "h")], "Esc"),
        cmd("Pick anything on a menu: both sticks in (a joystick: Back, then A)", &[("L3", "o"), ("R3", "o")], ""),
        cmd("Huddle: ready", &[("A", "h")], "Space, num Enter"),
        cmd("Pull: distance or rolling, A pulls", &[("L", "o"), ("R", "o"), ("A", "h")], "arrows, Space"),
        cmd("Practice dialog: ▲▼ line, ◀▶ switch, A", &[("U", "o"), ("D", "o"), ("L", "o"), ("R", "o"), ("A", "h")], "arrows, Enter"),
        cmd("This help", &[], "?"),
    ]
}

fn ttb_cell(r: &vu_sim::var::Dict, c: usize) -> &'static str {
    let axis = r.get("axis", "").s();
    let button = r.get("button", "").s();
    let flag = |k: &str| r.get(k, false).b();
    match c {
        0..=3 => {
            let d = match &*button {
                "backhand" => 0,
                "forehand" => 1,
                "hammer" => 2,
                "floater" | "dump" => 3,
                _ => -1,
            };
            if d == c as i32 { "hold" } else { "" }
        }
        4 => if flag("lb") { "hold" } else { "" },
        5 => if flag("rb") { "hold" } else { "" },
        6 => if &*axis == "lt" || &*axis == "both" { "sweep" } else { "" },
        7 => if &*axis == "rt" || &*axis == "both" { "sweep" } else { "" },
        8 => if flag("x") { "hold" } else { "" },
        9 => {
            if flag("y") {
                "hold"
            } else if &*axis == "both" {
                "alt"
            } else {
                ""
            }
        }
        _ => "",
    }
}

fn throw_rows() -> Vec<Row> {
    let ids = ["L", "R", "U", "D", "LB", "RB", "LT", "RT", "X", "Y"];
    let mut out = vec![];
    for r in throw_bundle::rows().items() {
        let r = r.dict();
        if !throw_bundle::made_with(&r, "pad") {
            continue;
        }
        let mut cells: Cells = vec![];
        for (c, id) in ids.iter().enumerate() {
            let k = ttb_cell(&r, c);
            if !k.is_empty() {
                cells.push((id, match k { "hold" => "h", "sweep" => "s", _ => "o" }));
            }
        }
        out.push(Row::Cmd(r.at("name").s().to_string(), cells, r.at("keys").s().to_string()));
    }
    out
}

fn fake_rows(kbd: bool) -> Vec<Row> {
    let dir = |id: &str| match id {
        "fake_bh" | "lowfake_bh" => Some("L"),
        "fake_fh" | "lowfake_fh" => Some("R"),
        "fake_hammer" => Some("U"),
        "fake_dump" => Some("D"),
        _ => None,
    };
    crate::variety::FAKES
        .iter()
        .map(|(id, name, _, _, keys)| {
            let low = id.starts_with("low");
            let mut cells: Cells = vec![];
            if low {
                cells.push(("X", "h"));
            }
            match dir(id) {
                Some(d) if !kbd => {
                    cells.push(("A", "h"));
                    cells.push((d, "h"));
                }
                Some(_) => {}
                None => cells.push(("A", "h")),
            }
            Row::Cmd(name.to_string(), cells, keys.to_string())
        })
        .collect()
}

fn expand(rows: Vec<Row>, keys: bool, kbd: bool) -> Vec<Row> {
    let mut all: Vec<Row> = vec![];
    let mut skipping = false;
    for r in rows {
        if let Row::Sec(t) = &r {
            skipping = kbd && (t.ends_with("keys only") || t == "DEFENCE");
            if kbd && t == "DEFENCE" {
                all.extend(kbd_defence());
            }
        }
        if skipping {
            continue;
        }
        if kbd && matches!(&r, Row::Cmd(n, _, _) if n.starts_with("Pick anything on a menu")) {
            continue;
        }
        let r = match r {
            Row::Cmd(n, cells, k) if kbd => {
                let n = kbd_name(&n);
                if let Some((c2, k2)) = kbd_row(&n) {
                    Row::Cmd(n, c2, k2.to_string())
                } else if k == "WASD / arrows" {
                    Row::Cmd(n, cells, "WASD".into())
                } else {
                    Row::Cmd(n, cells, k)
                }
            }
            r => r,
        };
        match r {
            Row::Throws => {
                let mut tr = throw_rows();
                if kbd {
                    for t in tr.iter_mut() {
                        if let Row::Cmd(n, _, k) = t {
                            *k = kbd_row(n).map(|(_, kk)| kk.to_string()).unwrap_or_default();
                        }
                    }
                }
                all.extend(tr);
                if kbd {
                    for (_, name, keys) in crate::variety::KEY_ONLY {
                        all.push(Row::Cmd(name.to_string(), vec![], keys.to_string()));
                    }
                    all.push(Row::Cmd("Any throw at the target: the top row".into(), vec![], "1-8".into()));
                }
                all.extend(fake_rows(kbd));
            }
            Row::Cmd(n, cells, k) => {
                if keys || !cells.is_empty() {
                    all.push(Row::Cmd(n, cells, k));
                }
            }
            s @ Row::Sec(_) => all.push(s),
        }
    }
    let mut out = vec![];
    for j in 0..all.len() {
        if matches!(all[j], Row::Sec(_)) && (j + 1 >= all.len() || matches!(all[j + 1], Row::Sec(_))) {
            continue;
        }
        out.push(all[j].clone());
    }
    out
}

fn col_x(c: usize) -> f32 {
    NAME + c as f32 * CW + cols()[c].2 as f32 * GAP
}

fn panel_w(keys: bool) -> f32 {
    col_x(cols().len() - 1) + CW + if keys { 8.0 + KEYS } else { 0.0 }
}

fn rows_h(rows: &[Row]) -> f32 {
    rows.iter().map(|r| if matches!(r, Row::Sec(_)) { SEC_H } else { ROW_H }).sum()
}

fn draw_cell(cv: &mut Canvas, at: Vec2, kind: &str, col: Color) {
    let bpos = at + Vec2::new(2.5, -13.0);
    let bsz = Vec2::new(CW - 5.0, 13.0);
    match kind {
        "h" => cv.rect(bpos, bsz, col),
        "s" => {
            cv.rect(bpos, bsz, col.with_alpha(0.18));
            cv.polygon(&[bpos + Vec2::new(0.0, bsz.y), bpos + bsz, bpos + Vec2::new(bsz.x, 0.0)], col);
        }
        "o" => cv.rect_outline(bpos, bsz, col, 1.5),
        _ => cv.rect(bpos, bsz, Color::srgba(1.0, 1.0, 1.0, 0.045)),
    }
}

fn draw_heads(cv: &mut Canvas, o: Vec2, keys: bool, keyboard: bool) {
    let cols = cols();
    for g in 0..GROUPS.len() {
        let mut x0 = f32::INFINITY;
        let mut x1 = f32::NEG_INFINITY;
        for i in 0..cols.len() {
            if cols[i].2 == g {
                x0 = x0.min(col_x(i));
                x1 = x1.max(col_x(i) + CW);
            }
        }
        let name = if keyboard { KBD_GROUPS[g] } else { GROUPS[g] };
        cv.fit(o + Vec2::new(x0 - 10.0, 0.0), name, Align::Center, x1 - x0 + 20.0, 10, dim());
        cv.line(o + Vec2::new(x0 + 2.0, 4.0), o + Vec2::new(x1 - 2.0, 4.0), dim().with_alpha(0.6), 1.0);
    }
    for i in 0..cols.len() {
        let t = if keyboard { KBD_HEADS.iter().find(|(k, _)| *k == cols[i].0).map(|(_, v)| *v).unwrap_or("") } else { cols[i].1 };
        cv.fit(o + Vec2::new(col_x(i) - 4.0, 20.0), t, Align::Center, CW + 8.0, 12, if keyboard { head() } else { ink() });
    }
    cv.fit(o + Vec2::new(0.0, 20.0), "Command", Align::Left, NAME, 14, ink());
    if keys {
        cv.fit(o + Vec2::new(col_x(cols.len() - 1) + CW + 8.0, 20.0), "Keys", Align::Left, KEYS, 14, ink());
    }
}

fn draw_panel(cv: &mut Canvas, o: Vec2, rows: &[Row], keys: bool) {
    let cols = cols();
    let w = panel_w(keys);
    let mut y = o.y;
    let mut stripe = 0;
    for r in rows {
        match r {
            Row::Sec(t) => {
                y += SEC_H;
                cv.fit(Vec2::new(o.x, y - 4.0), t, Align::Left, w, 12, sec_c());
                cv.line(Vec2::new(o.x, y - 1.0), Vec2::new(o.x + w, y - 1.0), sec_c().with_alpha(0.35), 1.0);
                stripe = 0;
            }
            Row::Cmd(name, cells, k) => {
                y += ROW_H;
                if stripe % 2 == 1 {
                    cv.rect(Vec2::new(o.x - 4.0, y - ROW_H + 2.0), Vec2::new(w + 8.0, ROW_H), Color::srgba(1.0, 1.0, 1.0, 0.035));
                }
                stripe += 1;
                cv.fit(Vec2::new(o.x, y - 3.0), name, Align::Left, NAME - 6.0, 12, if !cells.is_empty() { ink() } else { dim() });
                for (i, col) in cols.iter().enumerate() {
                    let kind = cells.iter().find(|(id, _)| *id == col.0).map(|(_, k)| *k).unwrap_or("");
                    draw_cell(cv, Vec2::new(o.x + col_x(i), y), kind, col.3);
                }
                if keys {
                    cv.fit(Vec2::new(o.x + col_x(cols.len() - 1) + CW + 8.0, y - 3.0), k, Align::Left, KEYS, 11, if !k.is_empty() { ink() } else { dim() });
                }
            }
            Row::Throws => {}
        }
    }
}

#[derive(Resource)]
pub struct SheetState {
    pub visible: bool,
    pub simple: bool,
    pub keyboard: bool,
    pub joypads: bool,
}

impl Default for SheetState {
    fn default() -> SheetState {
        let mut s = SheetState { visible: false, simple: false, keyboard: false, joypads: false };
        match std::env::var("VU_SHEET").ok().as_deref() {
            Some("simple") => (s.visible, s.simple) = (true, true),
            Some("keys") => (s.visible, s.keyboard) = (true, true),
            Some(_) => s.visible = true,
            None => {}
        }
        s
    }
}

pub fn sheet_input(mut st: ResMut<SheetState>, keys: Res<ButtonInput<KeyCode>>) {
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if keys.just_pressed(KeyCode::Slash) && shift {
        st.visible = !st.visible;
    } else if st.visible && keys.get_just_pressed().next().is_some() {
        st.visible = false;
    }
}

pub fn draw_sheet(mut cv: ResMut<Canvas>, st: Res<SheetState>) {
    if !st.visible {
        return;
    }
    let cv = &mut *cv;
    let size = cv.size;
    let keyboard = st.keyboard;
    let simple = st.simple && !keyboard;
    let keyc = !st.joypads || keyboard;
    let left = expand(if simple { simple_offence() } else { offence() }, keyc, keyboard);
    let right = expand(if simple { simple_other() } else { defence() }, keyc, keyboard);
    let pw = panel_w(keyc);
    let w = 24.0 + pw * 2.0 + PANEL_GAP + 24.0;
    let h = HEAD_H + rows_h(&left).max(rows_h(&right)) + FOOT_H;
    let k = 1.0f32.min(((size.x - 24.0) / w).min((size.y - 24.0) / h));
    let at = Vec2::new((size.x - w * k) * 0.5, (size.y - h * k) * 0.5);
    cv.set_transform(at, k);
    cv.rect(Vec2::ZERO, Vec2::new(w, h), Color::srgba(0.03, 0.06, 0.1, 0.985));
    cv.rect_outline(Vec2::ZERO, Vec2::new(w, h), Color::srgba(0.4, 1.0, 0.5, 0.8), 2.0);
    let title = sheet_title(keyboard, simple, keyc);
    cv.fit(Vec2::new(24.0, 26.0), &title, Align::Left, w - 48.0, 17, head());
    for p in 0..2 {
        draw_heads(cv, Vec2::new(24.0 + p as f32 * (pw + PANEL_GAP), 42.0), keyc, keyboard);
    }
    draw_panel(cv, Vec2::new(24.0, HEAD_H), &left, keyc);
    draw_panel(cv, Vec2::new(24.0 + pw + PANEL_GAP, HEAD_H), &right, keyc);
    let ly = h - FOOT_H + 20.0;
    let mut lx = 24.0;
    for e in [("h", "pressed (held, for a throw's modifiers)"), ("s", "swept from none to full"), ("o", "any one of these, or instead")] {
        draw_cell(cv, Vec2::new(lx, ly), e.0, ink());
        cv.fit(Vec2::new(lx + CW + 2.0, ly - 2.0), e.1, Align::Left, -1.0, 12, ink());
        lx += CW + 16.0 + cv.text_width(e.1, 12.0);
    }
    let foot = throw_foot(keyboard, crate::input::press_throws());
    cv.fit(Vec2::new(lx + 8.0, ly - 2.0), foot, Align::Left, -1.0, 12, dim());
    let close = if keyboard { "Any key: close." } else { "Two pads: pad 1 White, pad 2 the other team, each its own side's commands.   In the menus R3 opens a grid to point at anything.   Any button or key: close." };
    cv.fit(Vec2::new(24.0, h - 10.0), close, Align::Left, w - 48.0, 12, dim());
    cv.set_transform(Vec2::ZERO, 1.0);
}

pub fn card_texts(keyboard: bool, simple: bool, joypads: bool) -> Vec<String> {
    let simple = simple && !keyboard;
    let keyc = !joypads || keyboard;
    let left = expand(if simple { simple_offence() } else { offence() }, keyc, keyboard);
    let right = expand(if simple { simple_other() } else { defence() }, keyc, keyboard);
    let mut out = vec![];
    for r in left.into_iter().chain(right) {
        match r {
            Row::Sec(t) => out.push(t),
            Row::Cmd(n, _, k) => {
                out.push(n);
                if keyc {
                    out.push(k);
                }
            }
            _ => {}
        }
    }
    out
}

pub fn sheet_title(keyboard: bool, simple: bool, keyc: bool) -> String {
    if keyboard {
        "EVERY COMMAND, KEYBOARD MODE   (each column a key: the arrows, the number pad, the mouse; Settings to change)".to_string()
    } else if keyc {
        format!("EVERY COMMAND: THE GAMEPAD AND THE KEYBOARD COMPARED   ({} controls: Start or Esc, Controls to change)", if simple { "Simple" } else { "Full" })
    } else {
        format!("EVERY COMMAND   ({} controls: Start, Controls to change)", if simple { "Simple" } else { "Full" })
    }
}

pub fn throw_foot(keyboard: bool, press: bool) -> &'static str {
    match (keyboard, press) {
        (true, true) => "A throw: the number pad's options on first (once on, again off; 7 and 9 at 3, + and - the level 0-3), then a press of the arrow throws.  (Settings: Throw on press)",
        (true, false) => "A throw: hold the arrow, the number pad's options on (once on, again off; 7 and 9 at 3, + and - the level 0-3), let the arrow go.  (Settings: Throw on press)",
        (false, true) => "A throw: hold its modifiers, then a press of the D-pad throws (the triggers as it goes).  (Settings: Throw on press)",
        (false, false) => "A throw: hold its modifiers, then hold the D-pad (its path shows) and let it go to throw.  (Settings: Throw on press)",
    }
}

pub fn draw_controls(cv: &mut Canvas, at: Vec2, max: Vec2, keyboard: bool, simple: bool, joypads: bool) -> Vec2 {
    let simple = simple && !keyboard;
    let keyc = !joypads || keyboard;
    let left = expand(if simple { simple_offence() } else { offence() }, keyc, keyboard);
    let right = expand(if simple { simple_other() } else { defence() }, keyc, keyboard);
    let pw = panel_w(keyc);
    let top = 38.0;
    let (w, h) = (pw * 2.0 + PANEL_GAP, HEAD_H + rows_h(&left).max(rows_h(&right)) - top);
    let k = 1.0f32.min((max.x / w).min(max.y / h));
    cv.set_transform(at - Vec2::new(0.0, top * k), k);
    for p in 0..2 {
        draw_heads(cv, Vec2::new(p as f32 * (pw + PANEL_GAP), 42.0), keyc, keyboard);
    }
    draw_panel(cv, Vec2::new(0.0, HEAD_H), &left, keyc);
    draw_panel(cv, Vec2::new(pw + PANEL_GAP, HEAD_H), &right, keyc);
    cv.set_transform(Vec2::ZERO, 1.0);
    Vec2::new(w * k, h * k)
}

pub fn controls_size(max: Vec2, keyboard: bool, simple: bool, joypads: bool) -> Vec2 {
    let simple = simple && !keyboard;
    let keyc = !joypads || keyboard;
    let left = expand(if simple { simple_offence() } else { offence() }, keyc, keyboard);
    let right = expand(if simple { simple_other() } else { defence() }, keyc, keyboard);
    let pw = panel_w(keyc);
    let (w, h) = (pw * 2.0 + PANEL_GAP, HEAD_H + rows_h(&left).max(rows_h(&right)) - 38.0);
    let k = 1.0f32.min((max.x / w).min(max.y / h));
    Vec2::new(w * k, h * k)
}
