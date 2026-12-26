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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screens_and_width_map_onto_the_field_of_view_setting() {
        for f in Fov::ALL {
            let (two, pano) = fov_parts(f);
            assert_eq!(fov_of(two, pano), f);
        }
        assert_eq!(fov_parts(Fov::Two), (true, false), "two monitors is its own choice, apart from the panorama");
    }

    #[test]
    fn the_head_tracker_choices_go_round_and_say_what_they_are() {
        let mut k = "auto";
        let mut seen = vec![];
        for _ in 0..tracker::SOURCE_KEYS.len() {
            seen.push(k);
            k = next_source(k);
        }
        assert_eq!(k, "auto");
        assert_eq!(seen, tracker::SOURCE_KEYS);
        use iq_sgwplay::headtracker::Kind;
        assert_eq!(source_words("auto", None, iq_pad::InputKind::Pad), "as in Global settings (now: off)");
        assert_eq!(source_words("auto", Some(Kind::Webcam), iq_pad::InputKind::Pad), "as in Global settings (now: webcam (reads where your face is))");
        assert_eq!(source_words("ir-tracker", None, iq_pad::InputKind::Pad), "head tracker (infrared)");
        assert!(source_words("off", None, iq_pad::InputKind::Pad).starts_with("OFF"));
        for key in tracker::SOURCE_KEYS {
            let low = source_words(key, Some(Kind::IrTracker), iq_pad::InputKind::Pad).to_lowercase();
            assert!(!low.contains("trackir") && !low.contains("opentrack"), "no product names: {low}");
        }
        assert_eq!(status_words(Source::Off, false, false, iq_pad::InputKind::Pad), "nothing is read (no network port opened)");
        assert!(status_words(Source::Webcam, true, false, iq_pad::InputKind::Pad).starts_with("receiving head poses"));
        assert!(status_words(Source::Program, false, true, iq_pad::InputKind::Pad).contains("in use"));
        assert!(status_words(Source::Program, false, false, iq_pad::InputKind::Pad).contains("4242"));
    }

    #[test]
    fn the_page_opens_from_settings_steps_its_choices_and_goes_back() {
        use super::super::menu;
        assert!(menu::SETTINGS.iter().any(|r| r.0 == ROW) && menu::GUEST_SETTINGS.iter().any(|r| r.0 == ROW));
        let dir = std::env::temp_dir().join(format!("vu_headpage_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut ui = Ui::new(dir);
        let mut h = crate::input::Human::new(crate::args::init(true));
        h.persist = false;
        let mut sim = crate::sim::build_sim(1);
        let mut cam = crate::camera::CameraRig::default();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        assert_eq!(tracker::source(&c.h.s), Source::Off, "the defaults (and Global settings off): no tracker, no port");
        ui.menu.show_settings_at(ROW);
        menu::labels(&mut ui, &mut c);
        assert_eq!(ui.menu.labels[ROW], "no head tracker  (A: open)");
        menu::choose(&mut ui, &mut c, ROW);
        assert_eq!(ui.menu.page, PAGE);
        assert_eq!(ui.menu.items.iter().map(|i| i.0.as_str()).collect::<Vec<_>>(), ROWS.iter().map(|r| r.0).collect::<Vec<_>>());
        menu::labels(&mut ui, &mut c);
        for (id, _) in ROWS.iter().filter(|r| r.0 != "back" && r.0 != "headset") {
            assert!(!ui.menu.labels[*id].is_empty(), "{id} has a value");
        }
        assert_eq!(ui.menu.labels["hd_source"], "as in Global settings (now: off)");
        menu::choose(&mut ui, &mut c, "hd_source");
        assert_eq!(c.h.s.head_source, "off");
        menu::choose(&mut ui, &mut c, "hd_source");
        assert_eq!((c.h.s.head_source.as_str(), tracker::source(&c.h.s)), ("webcam", Source::Webcam));
        assert_eq!(ui.menu.page, PAGE, "the page stays open");
        menu::choose(&mut ui, &mut c, "hd_screens");
        assert_eq!(c.h.s.headset_fov, "two", "two monitors");
        menu::choose(&mut ui, &mut c, "hd_wide");
        assert_eq!(c.h.s.headset_fov, "pano_two", "and the panorama across both");
        menu::choose(&mut ui, &mut c, "hd_screens");
        assert_eq!(c.h.s.headset_fov, "panorama");
        menu::choose(&mut ui, &mut c, "hd_smooth");
        menu::choose(&mut ui, &mut c, "hd_dead");
        menu::choose(&mut ui, &mut c, "hd_invert");
        menu::choose(&mut ui, &mut c, "hd_lean");
        assert_eq!((c.h.s.head_smooth, c.h.s.head_dead, c.h.s.head_invert.as_str(), c.h.s.head_lean), (2, 1.0, "yaw", false));
        menu::choose(&mut ui, &mut c, "hd_centre");
        assert!(ui.menu.note.contains("nothing to recentre"), "{}", ui.menu.note);
        menu::labels(&mut ui, &mut c);
        assert!(ui.menu.labels["hd_status"].contains("no head poses"), "{}", ui.menu.labels["hd_status"]);
        menu::back(&mut ui, &mut c);
        assert_eq!((ui.menu.page.as_str(), ui.menu.chosen()), ("settings", ROW.to_string()));
        assert_eq!(ui.menu.labels[ROW], "webcam (reads where your face is), panorama  (A: open)");
    }
}
