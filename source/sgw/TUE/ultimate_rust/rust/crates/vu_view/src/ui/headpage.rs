// SPDX-License-Identifier: MPL-2.0

use super::menu::GameMenu;
use super::{Ctx, Ui};
use crate::pano::Fov;
use crate::tracker::{self, Source};

pub const PAGE: &str = "head";
pub const ROW: &str = "headtrack";
pub const ROW_LABEL: &str = "First-person view: head tracking and two monitors";

pub const ROWS: &[(&str, &str)] = &[
    ("hd_source", "Head tracking"),
    ("hd_status", "Head tracker now"),
    ("hd_screens", "Screens"),
    ("hd_wide", "Field of view"),
    ("hd_gain", "Turn (sensitivity)"),
    ("hd_smooth", "Smoothing"),
    ("hd_dead", "Dead zone"),
    ("hd_invert", "Invert"),
    ("hd_lean", "Lean and tilt with your head"),
    ("hd_centre", "Recentre now"),
    ("headset", "First-person view (C)"),
    ("back", "Back"),
];

pub const NO_STEP: [&str; 2] = ["hd_centre", "back"];

pub fn show(menu: &mut GameMenu) {
    tracker::refresh_global();
    menu.show_rows(PAGE, ROWS);
}

pub fn fov_parts(f: Fov) -> (bool, bool) {
    (matches!(f, Fov::Two | Fov::PanoTwo), matches!(f, Fov::Panorama | Fov::PanoTwo))
}

pub fn fov_of(two: bool, pano: bool) -> Fov {
    match (two, pano) {
        (false, false) => Fov::Normal,
        (false, true) => Fov::Panorama,
        (true, false) => Fov::Two,
        (true, true) => Fov::PanoTwo,
    }
}

pub fn next_source(key: &str) -> &'static str {
    let keys = tracker::SOURCE_KEYS;
    let i = keys.iter().position(|k| *k == key).unwrap_or(0);
    keys[(i + 1) % keys.len()]
}

pub fn source_words(key: &str, global: Option<iq_sgwplay::headtracker::Kind>, kind: iq_pad::InputKind) -> String {
    if key == "auto" {
        let now = tracker::source_of("auto", false, global);
        return format!("as in Global settings (now: {})", now.label());
    }
    let s = Source::from_key(key).unwrap_or(Source::Off);
    if s == Source::Off { iq_pad::hints::pick(kind, "OFF: the mouse turns your head", "OFF: the right stick turns your head").into() } else { s.label().to_string() }
}

pub fn status_words(src: Source, receiving: bool, busy: bool, kind: iq_pad::InputKind) -> String {
    let use_key = iq_pad::hints::pick(kind, "Enter", "A");
    if src == Source::Off {
        return "nothing is read (no network port opened)".into();
    }
    if busy {
        return format!("port {} is in use by another program: head poses cannot be read", tracker::TRACK_PORT);
    }
    if receiving {
        return format!("receiving head poses: your head turns the first-person view ({use_key}: start the tracker program again)");
    }
    let found = crate::headsrc::program_dir().is_some();
    let hint = crate::headsrc::quiet_hint(src, cfg!(windows), found, &crate::headsrc::note(), kind);
    if cfg!(windows) && src != Source::IrTracker && src != Source::Program { format!("{use_key}: start the tracker program. {hint}") } else { hint }
}

fn screens_words(two: bool) -> String {
    let n = crate::pano::screens();
    match (two, n >= 2, crate::pano::second_busy()) {
        (false, _, _) => "ONE MONITOR".into(),
        (true, true, false) => "TWO MONITORS: the view runs on across the second monitor (a window of its own there)".into(),
        (true, true, true) => "TWO MONITORS (the second shows the other player now: one for now)".into(),
        (true, false, _) => "TWO MONITORS (only one is connected: one for now)".into(),
    }
}

pub fn labels(c: &Ctx, busy: bool) -> Vec<(&'static str, String)> {
    let s = &c.h.s;
    let src = tracker::source(s);
    let (two, pano) = fov_parts(Fov::from_key(&s.headset_fov));
    let smooth = tracker::SMOOTH_NAMES[s.head_smooth.clamp(0, 3) as usize];
    let invert = match s.head_invert.as_str() {
        "yaw" => "left and right",
        "pitch" => "up and down",
        "both" => "left-right and up-down",
        _ => "none",
    };
    let kind = c.h.hint_kind();
    let mut status = status_words(src, tracker::receiving(), busy, kind);
    if !s.headset {
        let cam = iq_pad::hints::hint(&crate::pad::camera_ctl(c.h.pad.camera_on_l3), kind);
        status = format!("{status}  (the first-person view is OFF: {cam}, or the last row but one)");
    }
    vec![
        ("hd_source", source_words(&s.head_source, tracker::global(), kind)),
        ("hd_status", status),
        ("hd_screens", screens_words(two)),
        ("hd_wide", if pano { "PANORAMA: about 180 degrees, the sides compressed like the edge of your eye".into() } else { "NORMAL".into() }),
        ("hd_gain", crate::headset::gain_text(s.head_gain)),
        ("hd_smooth", smooth.to_uppercase()),
        ("hd_dead", if s.head_dead == 0.0 { "NONE".into() } else { format!("{} degrees", s.head_dead) }),
        ("hd_invert", invert.to_uppercase()),
        ("hd_lean", if s.head_lean { "ON: lean in, aside and tilt your head and the eye follows".into() } else { "OFF: turns only".into() }),
        ("hd_centre", format!("or {}", iq_pad::hints::hint(&crate::pad::recentre_ctl(c.h.pad.camera_on_l3), kind))),
    ]
}

pub fn summary(c: &Ctx) -> String {
    let s = &c.h.s;
    let src = tracker::source(s);
    let (two, pano) = fov_parts(Fov::from_key(&s.headset_fov));
    let mut parts = vec![if src == Source::Off { "no head tracker".to_string() } else { src.label().to_string() }];
    if two {
        parts.push("two monitors".into());
    }
    if pano {
        parts.push("panorama".into());
    }
    format!("{}  ({}: open)", parts.join(", "), iq_pad::hints::pick(c.h.hint_kind(), "Enter", "A"))
}

pub fn choose(ui: &mut Ui, c: &mut Ctx, what: &str) -> bool {
    let s = &mut c.h.s;
    match what {
        ROW => {
            show(&mut ui.menu);
            return true;
        }
        "hd_source" => {
            s.head_source = next_source(&s.head_source).into();
            s.head_tracker = false;
            s.headset_look = "stick".into();
        }
        "hd_status" => {
            let src = tracker::source(s);
            ui.menu.note = crate::headsrc::start_program(src);
            return true;
        }
        "hd_screens" | "hd_wide" => {
            let (two, pano) = fov_parts(Fov::from_key(&s.headset_fov));
            let (two, pano) = if what == "hd_screens" { (!two, pano) } else { (two, !pano) };
            s.headset_fov = fov_of(two, pano).key().into();
        }
        "hd_gain" => s.head_gain = crate::headset::next_gain(s.head_gain),
        "hd_smooth" => s.head_smooth = (s.head_smooth + 1) % 4,
        "hd_dead" => {
            let d = &tracker::DEADS;
            let i = d.iter().position(|x| *x == s.head_dead).unwrap_or(1);
            s.head_dead = d[(i + 1) % d.len()];
        }
        "hd_invert" => {
            let k = &tracker::INVERTS;
            let i = k.iter().position(|x| *x == s.head_invert).unwrap_or(0);
            s.head_invert = k[(i + 1) % k.len()].into();
        }
        "hd_lean" => s.head_lean = !s.head_lean,
        "hd_centre" => {
            tracker::request_recentre();
            ui.menu.note = if tracker::receiving() { "Recentred: the head as it is now looks straight ahead".into() } else { "No head poses arrive: nothing to recentre".into() };
            return true;
        }
        _ => return false,
    }
    ui.save_settings(c);
    true
}

