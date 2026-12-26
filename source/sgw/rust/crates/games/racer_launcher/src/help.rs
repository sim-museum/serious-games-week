// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_help::{Binding, Book, Device, Help, Outcome};
use iq_pad::buttons::DEFAULT;
use iq_ui::help::{pad_id, suite_pad};
use slint::ComponentHandle;

use crate::calib::{JoyMap, PAD_BUTTONS_XPAD};
use crate::evdev::DevClass;
use crate::padlayer::{Ctx, PAGES};
#[allow(unused_imports)]
use crate::ui::{CalState, DashWindow, DriveState, HelpCallout, HelpData, HelpLegendRow, HelpPart, HelpTreeRow, Launcher, State};

pub const CONTEXTS: &[&str] = &[
    "drive", "drive.names", "drive.running", "garage", "replays", "analyse", "dash", "engine", "calibrate", "calibrate.assign", "settings",
    "about", "room", "room.add", "room.display", "room.password", "menu", "letters", "grid", "telemetry", "race", "finish", "replay",
];

pub const DRIVE_CONTEXTS: &[&str] = &["race", "finish", "replay"];

pub type KeyTable = &'static [(&'static [&'static str], &'static str, &'static str)];

pub const CALIBRATE_KEYS: KeyTable = &[
    (&["Esc"], "escape", "assign screen: stop the capture or the calibration"),
    (&["S"], "skip", "wizard: skip this step (when it may be skipped)"),
    (&["R"], "restart", "wizard finished: restart the calibration"),
];

pub const DASH_KEYS: KeyTable = &[
    (&["Shift+Tab"], "left", "the next left panel"),
    (&["Ctrl+Tab"], "tech", "the next technical panel"),
    (&["Ctrl+A"], "avg", "average or current values"),
    (&["Ctrl+T"], "mode", "the next recording mode"),
    (&["Ctrl+P"], "page", "the next dash page"),
    (&["Ctrl+R"], "reset", "start the session's figures again"),
    (&["Ctrl+L"], "log", "logging on and off"),
    (&["Ctrl+N"], "next", "trainer: the next start point"),
    (&["Enter"], "again", "trainer: the car to the start point again"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriveAct {
    Throttle,
    Brake,
    SteerLeft,
    SteerRight,
    Clutch,
    ShiftUp,
    ShiftDown,
    LookLeft,
    LookRight,
    LookBack,
    View,
    AutoGearbox,
    Band,
    MapZoom,
    AiDriver,
    Pause,
    Restart,
    Recover,
    EndPractice,
    StartLights,
    Leave,
    FullScreen,
    FrameRate,
    CloseWarning,
    Recentre,
    InstantReplay,
    PlayPause,
    Slower,
    Faster,
    WindBack,
    WindOn,
    NextCar,
    EndReplay,
}

use DriveAct::*;

pub type DriveTable = &'static [(&'static [&'static str], DriveAct, &'static str)];

pub const DRIVE_KEYS: DriveTable = &[
    (&["W", "Up"], Throttle, "throttle (Up: with no controller plugged in)"),
    (&["S", "Down"], Brake, "brake (Down: with no controller plugged in)"),
    (&["A"], SteerLeft, "steer left, full lock at once"),
    (&["D"], SteerRight, "steer right, full lock at once"),
    (&["Left"], SteerLeft, "steer left gently (with no controller plugged in)"),
    (&["Right"], SteerRight, "steer right gently (with no controller plugged in)"),
    (&["C"], Clutch, "clutch (held)"),
    (&["E"], ShiftUp, "shift up"),
    (&["Q"], ShiftDown, "shift down"),
    (&["G"], AutoGearbox, "automatic gearbox on / off (an aid)"),
    (&["V"], View, "change the view"),
    (&[","], LookLeft, "look left (held)"),
    (&["."], LookRight, "look right (held)"),
    (&[",+."], LookBack, "look back (both held)"),
    (&["B"], Band, "control band on / off"),
    (&["Z"], MapZoom, "map zoom: whole track, medium, close up"),
    (&["P"], AiDriver, "the AI driver takes the car, and gives it back (an aid)"),
    (&["Pause"], Pause, "pause and go on"),
    (&["R"], Restart, "start the session again"),
    (&["Shift+R"], Recover, "put the car back on the road (an aid)"),
    (&["T", "Enter"], EndPractice, "qualifying: end the practice, on to the race"),
    (&["Space"], StartLights, "on the grid: start the lights (any key does)"),
    (&["Esc"], Leave, "end the session (practice: the finish screen first)"),
    (&["F11"], FullScreen, "full screen and back"),
    (&["F"], FrameRate, "frame rate on and off"),
    (&["X"], CloseWarning, "close the graphics warning"),
    (&["H"], Recentre, "head tracker: this position is the centre"),
];

pub const DRIVE_HOT_KEYS: KeyTable = &[
    (&["Shift+Tab"], "shifttab", "telemetry window: the next left panel"),
    (&["Ctrl+Tab"], "ctrltab", "telemetry window: the next technical panel"),
    (&["Ctrl+N"], "ctrln", "telemetry window: the trainer's next start point"),
    (&["Ctrl+A"], "ctrla", "telemetry window: average or current values"),
    (&["Ctrl+L"], "ctrll", "telemetry window: logging on and off"),
];

pub const FINISH_KEYS: DriveTable = &[
    (&["I", "Left"], InstantReplay, "the instant replay of the race you just drove"),
    (&["Esc"], Leave, "leave the race window"),
];

pub const REPLAY_KEYS: DriveTable = &[
    (&["Enter"], PlayPause, "play / pause"),
    (&[","], Slower, "slower"),
    (&["."], Faster, "faster"),
    (&["Left"], WindBack, "wind back (held)"),
    (&["Right"], WindOn, "wind forward (held)"),
    (&["C"], NextCar, "follow the next car (and back to yours)"),
    (&["Q"], EndReplay, "end the replay"),
];

pub const REPLAY_WINDOW_KEYS: DriveTable = &[
    (&["V"], View, "change the view"),
    (&["Esc"], Leave, "end it (the instant replay: back to the finish screen)"),
    (&["F11"], FullScreen, "full screen and back"),
];

pub fn drive_lookup(table: DriveTable, chord: &str) -> Option<DriveAct> {
    let norm = |c: &str| iq_help::bind::split_chord(c).iter().map(|p| iq_help::bind::canonical(Device::Keyboard, p).unwrap_or_default()).collect::<Vec<_>>();
    let want = norm(chord);
    if let Some(e) = table.iter().find(|(ks, _, _)| ks.iter().any(|k| norm(k) == want)) {
        return Some(e.1);
    }
    if want.len() == 2 && want[0] == "Shift" {
        let base = vec![want[1].clone()];
        return table.iter().find(|(ks, _, _)| ks.iter().any(|k| norm(k) == base)).map(|e| e.1);
    }
    None
}

pub fn calibrate_lookup(chord: &str) -> Option<&'static str> {
    let mut c = chord.strip_prefix("Shift+").unwrap_or(chord);
    if let Some(k) = c.strip_prefix("Ctrl+") {
        if !(k.len() == 1 && k.chars().all(|x| x.is_ascii_alphabetic())) {
            c = k;
        }
    }
    lookup(CALIBRATE_KEYS, c)
}

pub fn lookup(table: KeyTable, chord: &str) -> Option<&'static str> {
    let norm = |c: &str| iq_help::bind::split_chord(c).iter().map(|p| iq_help::bind::canonical(Device::Keyboard, p).unwrap_or_default()).collect::<Vec<_>>();
    let want = norm(chord);
    if let Some(e) = table.iter().find(|(ks, _, _)| ks.iter().any(|k| norm(k) == want)) {
        return Some(e.1);
    }
    let last = want.last().cloned().unwrap_or_default();
    let letter = last.len() == 1 && last.chars().all(|c| c.is_ascii_alphabetic());
    if want.len() == 2 && want[0] == "Shift" && !letter {
        let base = vec![last];
        return table.iter().find(|(ks, _, _)| ks.iter().any(|k| norm(k) == base)).map(|e| e.1);
    }
    None
}

fn table_bindings(table: KeyTable, group: &str) -> Vec<Binding> {
    table.iter().map(|(ks, _, what)| Binding::keys(ks, what).group(group)).collect()
}

fn drive_bindings(table: DriveTable, group: &str) -> Vec<Binding> {
    table.iter().map(|(ks, _, what)| Binding::keys(ks, what).group(group)).collect()
}

pub fn screen_letters() -> Vec<(String, &'static str, &'static str)> {
    let c = Ctx::new(false, false);
    c.bar()
        .iter()
        .zip(PAGES.iter())
        .filter_map(|(n, (p, t))| {
            let (_, mn, _) = iq_common::palette::mnemonic_parts(&n.text);
            let l = mn.chars().next()?.to_ascii_uppercase();
            Some((format!("Alt+{l}"), *p, *t))
        })
        .collect()
}

fn launcher_keys() -> Vec<Binding> {
    let g = "In every screen";
    let mut v = vec![
        Binding::key("F1", "help (this page)").group(g),
        Binding::key("F11", "full screen and back").group(g),
        Binding::keys(&["Ctrl+=", "Ctrl+-", "Ctrl+0"], "text larger / smaller / normal").shown("Ctrl + / - / 0").group(g),
        Binding::keys(&["Tab", "Shift+Tab"], "next / previous control").group(g),
        Binding::key("Space", "press or tick the control in focus").group(g),
        Binding::keys(&["Up", "Down"], "change a list or a number").group(g),
    ];
    let s = "Screens (then a control's letter)";
    for (chord, _, title) in screen_letters() {
        v.push(Binding::key(&chord, &format!("the {title} screen")).group(s));
    }
    v
}

fn launcher_pad() -> Vec<Binding> {
    let b = DEFAULT;
    let mut v = vec![
        Binding::pad("Dpad", "move over the controls (left / right change a list or a number)"),
        Binding::pad(pad_id(b.use_), "use the control"),
        Binding::pad(pad_id(b.back), "back to the Drive screen"),
        Binding::new(Device::Pad, &[pad_id(b.prev), pad_id(b.next)], "previous / next control"),
    ];
    v.extend(suite_pad(&b, true));
    v
}

fn nav_words(pad: &str) -> Option<&'static str> {
    Some(match pad {
        "a" => "use the control",
        "b" => "back to the Drive screen",
        "y" => "the next screen",
        "start" => "the menu",
        "back" => "help (this page)",
        _ => return None,
    })
}

fn joy_pad_name(i: i64) -> Option<&'static str> {
    iq_pad::dev::JOY_BUTTONS.get(usize::try_from(i - 1).ok()?).map(|(_, n)| *n)
}

fn launcher_joy() -> Vec<Binding> {
    let mut v = vec![Binding::wheel("Steer", "left / right: change a list or a number, or move along a row")];
    if let Some(m) = JoyMap::class_default(DevClass::Wheel, 4) {
        for (i, id) in [(m.dn_btn, "PaddleLeft"), (m.up_btn, "PaddleRight")] {
            if let Some(w) = joy_pad_name(i).and_then(nav_words) {
                v.push(Binding::wheel(id, w));
            }
        }
    }
    v.push(Binding::stick("Stick", "move over the controls"));
    v.push(Binding::stick("Hat", "move over the controls"));
    for i in 1..=4 {
        if let Some(w) = joy_pad_name(i).and_then(nav_words) {
            v.push(Binding::stick(&stick_button(i), w));
        }
    }
    v
}

fn stick_button(i: i64) -> String {
    if i == 1 { "Trigger".into() } else { format!("Button{i}") }
}

fn launcher_mouse() -> Vec<Binding> {
    vec![Binding::mouse("Left", "use a button, a list, a tick box or a screen's tab"), Binding::mouse("Wheel", "scroll the screen")]
}

fn drive_pad() -> Vec<Binding> {
    let Some(m) = JoyMap::class_default(DevClass::Pad, 6) else { return vec![] };
    let axis = |i: i64| -> Option<&'static str> {
        Some(match i - 1 {
            0 | 1 => "LS",
            2 => "LT",
            3 | 4 => "RS",
            5 => "RT",
            _ => return None,
        })
    };
    let btn = |i: i64| JoyMap::pad_button_name(&PAD_BUTTONS_XPAD, i);
    let mut v = vec![];
    for (ax, what) in [(m.steer.axis, "steer"), (m.throttle.axis, "throttle"), (m.brake.axis, "brake"), (m.clutch.axis, "clutch")] {
        if let Some(a) = axis(ax) {
            v.push(Binding::pad(a, what));
        }
    }
    let view = crate::controls::pad_view_button(&PAD_BUTTONS_XPAD).unwrap_or(0);
    let buttons = [
        (if m.clutch.axis < 1 { m.clutch_btn } else { 0 }, "clutch (held)"),
        (m.up_btn, "shift up"),
        (m.dn_btn, "shift down"),
        (m.autoshift_btn, "automatic gearbox on / off (an aid)"),
        (m.aidrive_btn, "the AI driver (an aid)"),
        (m.map_btn, "map zoom"),
        (m.pause_btn, "pause and go on"),
        (m.fullscreen_btn, "control band on / off"),
        (view, "change the view"),
        (m.look_left_btn, "look left (held)"),
        (m.look_right_btn, "look right (held)"),
        (m.look_back_btn, "look back (held)"),
    ];
    for (i, what) in buttons {
        if let Some(b) = btn(i) {
            v.push(Binding::pad(b, what));
        }
    }
    if let (Some(l), Some(r)) = (btn(m.look_left_btn), btn(m.look_right_btn)) {
        if m.look_back_btn < 1 {
            v.push(Binding::new(Device::Pad, &[&format!("{l}+{r}")], "look back (both held)"));
        }
    }
    v
}

fn drive_wheel() -> Vec<Binding> {
    let Some(m) = JoyMap::class_default(DevClass::Wheel, 4) else { return vec![] };
    let mut v = vec![];
    for (ax, id, what) in [(m.steer.axis, "Steer", "steer"), (m.throttle.axis, "Throttle", "throttle"), (m.brake.axis, "Brake", "brake"), (m.clutch.axis, "Clutch", "clutch")] {
        if ax >= 1 {
            v.push(Binding::wheel(id, what));
        }
    }
    if m.up_btn >= 1 {
        v.push(Binding::wheel("PaddleRight", "shift up"));
    }
    if m.dn_btn >= 1 {
        v.push(Binding::wheel("PaddleLeft", "shift down"));
    }
    v
}

fn drive_stick() -> Vec<Binding> {
    let Some(m) = JoyMap::class_default(DevClass::Stick, 4) else { return vec![] };
    let mut v = vec![];
    if m.steer.axis == 1 {
        v.push(Binding::stick("StickX", "steer (left and right)"));
    }
    if m.throttle.axis >= 1 && m.throttle.axis == m.brake.axis {
        v.push(Binding::stick("StickY", "push: throttle, pull: brake"));
    }
    if m.clutch.axis >= 1 {
        v.push(Binding::stick("ThrottleLever", "clutch (the slider)"));
    } else if m.clutch_btn >= 1 {
        v.push(Binding::stick(&stick_button(m.clutch_btn), "clutch (held)"));
    }
    for (i, what) in [(m.up_btn, "shift up"), (m.dn_btn, "shift down")] {
        if i >= 1 {
            v.push(Binding::stick(&stick_button(i), what));
        }
    }
    v
}

pub fn bindings(ctx: &str) -> Vec<Binding> {
    bindings_live(ctx, None)
}

pub fn bindings_live(ctx: &str, live: Option<&Ctx>) -> Vec<Binding> {
    let b = DEFAULT;
    let mut v = Vec::new();
    match ctx {
        "race" => {
            v.extend(drive_bindings(DRIVE_KEYS, "Driving"));
            v.extend(table_bindings(DRIVE_HOT_KEYS, "The telemetry window"));
            v.push(Binding::mouse("Move", "steer, with no controller plugged in (once the mouse moves)"));
            v.extend(drive_pad());
            v.extend(drive_wheel());
            v.extend(drive_stick());
        }
        "finish" => {
            v.extend(drive_bindings(FINISH_KEYS, "Finish screen"));
            v.push(Binding::key("F11", "full screen and back").group("Finish screen"));
        }
        "replay" => {
            v.extend(drive_bindings(REPLAY_KEYS, "Replay"));
            v.extend(drive_bindings(REPLAY_WINDOW_KEYS, "Replay"));
            if let Some(i) = crate::controls::pad_view_button(&PAD_BUTTONS_XPAD).and_then(|i| JoyMap::pad_button_name(&PAD_BUTTONS_XPAD, i)) {
                v.push(Binding::pad(i, "change the view"));
            }
        }
        "telemetry" => {
            v.extend(table_bindings(DASH_KEYS, "Telemetry display"));
            v.push(Binding::key("F1", "help (this page)").group("In this window"));
            v.push(Binding::key("F11", "full screen and back").group("In this window"));
            v.push(Binding::keys(&["Ctrl+=", "Ctrl+-", "Ctrl+0"], "text larger / smaller / normal").shown("Ctrl + / - / 0").group("In this window"));
            v.push(Binding::mouse("Left", "a panel: show the next one"));
            v.push(Binding::pad("Dpad", "move over the panels"));
            v.push(Binding::pad("A", "use the panel"));
            v.push(Binding::pad("X", "the next recording mode"));
            v.push(Binding::pad("LT", "average or current values"));
            v.push(Binding::pad("RT", "trainer: the next start point"));
            v.push(Binding::pad("LB", "the next left panel"));
            v.push(Binding::pad("RB", "the next technical panel"));
            v.push(Binding::pad("Y", "the next dash page"));
            v.push(Binding::pad(pad_id(b.menu), "the menu"));
            v.push(Binding::pad(pad_id(b.card), "help (this page)"));
        }
        "menu" => {
            v.push(Binding::key("Esc", "close the menu").group("The pad's menu"));
            v.push(Binding::key("F1", "help (this page)").group("The pad's menu"));
            v.push(Binding::mouse("Left", "use a row; outside the menu: close it"));
            v.push(Binding::new(Device::Pad, &["DpadUp", "DpadDown"], "choose a row"));
            v.push(Binding::new(Device::Pad, &[pad_id(b.use_), pad_id(b.menu)], "use the row"));
            v.push(Binding::pad(pad_id(b.back), "close the menu"));
        }
        "letters" => {
            let g = "The screen's letters";
            v.push(Binding::key("Esc", "close the letters").group(g));
            v.push(Binding::key("F1", "help (this page)").group(g));
            let letters: Vec<(char, String)> = live.map(|c| c.item_letters().into_iter().map(|(l, _, label)| (l, label)).collect()).unwrap_or_default();
            if letters.is_empty() {
                let all: Vec<String> = ('A'..='Z').map(|c| c.to_string()).collect();
                let all: Vec<&str> = all.iter().map(|s| s.as_str()).collect();
                v.push(Binding::keys(&all, "use the control with that letter (underlined)").shown("its letter").group(g));
            } else {
                for (l, label) in letters {
                    v.push(Binding::key(&l.to_ascii_uppercase().to_string(), &label).group(g));
                }
            }
            v.push(Binding::mouse("Left", "use a control"));
        }
        "grid" => {
            v.push(Binding::key("F1", "help (this page)").group("Pick mode"));
            v.push(Binding::mouse("Left", "click as always"));
            v.push(Binding::pad("Dpad", "choose a square (round at the edges); after A: choose a point in it"));
            v.push(Binding::pad(pad_id(b.use_), "the points of the square; on a point: click it"));
            v.push(Binding::pad(pad_id(b.sub), "a finer grid inside the square (one level)"));
            v.push(Binding::pad(pad_id(b.back), "back one level (on the first grid: end pick mode)"));
            v.push(Binding::pad(pad_id(b.open), "end pick mode"));
        }
        "drive.running" => {
            v.extend(launcher_keys());
            v.push(Binding::mouse("Left", "Stop: end the race at once"));
        }
        _ => {
            v.extend(launcher_keys());
            v.extend(launcher_mouse());
            v.extend(launcher_pad());
            v.extend(launcher_joy());
            match ctx {
                "calibrate" | "calibrate.assign" => {
                    v.extend(table_bindings(CALIBRATE_KEYS, "Calibrate"));
                    let w = if ctx == "calibrate" { "when the wizard asks: " } else { "when its row asks: " };
                    for (id, what) in [("Steer", "turn the wheel lock to lock"), ("Throttle", "press the pedal fully"), ("Brake", "press the pedal fully"), ("Clutch", "press the pedal fully")] {
                        v.push(Binding::wheel(id, &format!("{w}{what}")));
                    }
                    v.push(Binding::stick("ThrottleLever", &format!("{w}run the slider end to end")));
                }
                "analyse" => {
                    v.push(Binding::mouse("Move", "over a graph: mark that point on the map"));
                    v.push(Binding::mouse("Drag", "move along a zoomed graph or map"));
                    v.push(Binding::mouse("DoubleClick", "the whole graph or map again"));
                    v.retain(|x| !(x.device == Device::Mouse && x.keys[0] == "Wheel"));
                    v.push(Binding::mouse("Wheel", "zoom the graph or the map at the pointer"));
                }
                "dash" => {
                    v.extend(table_bindings(DASH_KEYS, "Telemetry display"));
                    v.push(Binding::pad("X", "the next recording mode"));
                    v.push(Binding::pad("LT", "average or current values"));
                    v.push(Binding::pad("RT", "trainer: the next start point"));
                }
                _ => {}
            }
        }
    }
    v
}

pub fn book() -> Book {
    let mut b = Book::parse(include_str!("../help/racer.md")).expect("help/racer.md");
    let steps: Vec<&str> = crate::calib::STEP_TEXT.iter().copied().filter(|s| !s.is_empty()).collect();
    b.add(Some("settings.calibrate"), "settings.calibrate.steps", "The wizard's steps", &steps.join("\n\n"));
    b.add(
        Some("howto.replay"),
        "howto.replay.old",
        "The older racer's replay keys",
        &format!("With the older racer (not the game's own), the Replays screen's line said:\n\n{}", OLD_REPLAY_LINE),
    );
    let ctx: Vec<(&str, Vec<Binding>)> = CONTEXTS.iter().map(|c| (*c, bindings(c))).collect();
    iq_help::add_command_topics(&mut b, &ctx);
    b.add(Some("commands"), "commands.card", "All keys in one list", crate::padlayer::GAME_LINES);
    b.add(Some("commands"), "commands.card_window", "The telemetry window's keys in one list", crate::padlayer::WINDOW_LINES);
    b
}

pub fn new_help() -> Help {
    Help::new(book())
}

pub struct HelpHolder {
    pub help: Help,
    pub opener: Option<Device>,
    pub dirty: bool,
}

impl Default for HelpHolder {
    fn default() -> Self {
        HelpHolder { help: new_help(), opener: None, dirty: false }
    }
}

impl HelpHolder {
    pub fn open_on(&mut self, ctx: &str, b: Vec<Binding>, joystick: bool) {
        let dev = self.opener.take().unwrap_or(if joystick { Device::Wheel } else { Device::Pad });
        let mut devs: Vec<Device> = Device::ALL.iter().copied().filter(|d| b.iter().any(|x| x.device == *d)).collect();
        if let Some(i) = devs.iter().position(|d| *d == dev) {
            let d = devs.remove(i);
            devs.insert(0, d);
        }
        let kind = match dev {
            Device::Pad => iq_pad::InputKind::Pad,
            Device::Wheel => iq_pad::InputKind::Wheel,
            Device::Stick => iq_pad::InputKind::Joystick,
            Device::Keyboard | Device::Mouse => iq_pad::InputKind::KeyboardMouse,
        };
        self.help.open_for(ctx, b, &devs, kind);
        if devs.contains(&dev) {
            self.help.set_device(dev);
        }
        self.dirty = true;
    }

    pub fn key(&mut self, text: &str, ctrl: bool, shift: bool, closed: &mut bool) -> bool {
        if !iq_ui::help::help_takes(text, ctrl) {
            return false;
        }
        if let Some(k) = iq_ui::help::key_of(text, shift) {
            let o = self.help.key(k);
            self.outcome(o, closed);
        }
        true
    }

    pub fn pad(&mut self, name: &str, closed: &mut bool) {
        if let Some(k) = iq_help::pad_key(name) {
            let o = self.help.key(k);
            self.outcome(o, closed);
        }
    }

    pub fn click(&mut self, c: iq_help::Click, closed: &mut bool) {
        let o = self.help.click(c);
        self.outcome(o, closed);
    }

    fn outcome(&mut self, o: Outcome, closed: &mut bool) {
        self.dirty = true;
        if o == Outcome::Close {
            self.help.close();
            *closed = true;
        }
    }
}

pub fn context(s: &State, win: &Launcher) -> String {
    let c = &s.pad.c;
    if c.menu.is_some() {
        return "menu".into();
    }
    if s.pad.d.grid_open() {
        return "grid".into();
    }
    if c.armed {
        return "letters".into();
    }
    let page = win.get_page().to_string();
    match page.as_str() {
        "room" => {
            if win.get_room_ask_password() {
                "room.password".into()
            } else if win.get_room_add_open() {
                "room.add".into()
            } else if win.get_room_display_open() {
                "room.display".into()
            } else {
                "room".into()
            }
        }
        "drive" => {
            let d = win.global::<DriveState>();
            if s.running || d.get_running() {
                "drive.running".into()
            } else if d.get_ask_names() {
                "drive.names".into()
            } else {
                "drive".into()
            }
        }
        "calibrate" => {
            if win.global::<CalState>().get_panel_open() { "calibrate.assign".into() } else { "calibrate".into() }
        }
        p if CONTEXTS.contains(&p) => p.into(),
        _ => "drive".into(),
    }
}

pub fn sync(s: &mut State, win: &Launcher) {
    let open = s.pad.c.card_open;
    if open && !s.help.help.open {
        let ctx = context(s, win);
        let b = bindings_live(&ctx, Some(&s.pad.c));
        let joy = s.pad.d.joystick;
        s.help.open_on(&ctx, b, joy);
    } else if !open && s.help.help.open {
        s.help.help.close();
    }
    if s.help.help.open && s.help.dirty {
        s.help.dirty = false;
        help_push(win, &s.help.help.view());
    }
}

pub fn sync_window(s: &mut State, w: &DashWindow) {
    let open = s.pad.wc.card_open;
    if open && !s.help_win.help.open {
        let joy = s.pad.wd.joystick;
        s.help_win.open_on("telemetry", bindings("telemetry"), joy);
    } else if !open && s.help_win.help.open {
        s.help_win.help.close();
    }
    if s.help_win.help.open && s.help_win.dirty {
        s.help_win.dirty = false;
        window::help_push(w, &s.help_win.help.view());
    }
}

pub fn launcher_key(s: &mut State, text: &str, ctrl: bool, shift: bool) -> bool {
    if s.pad.c.card_open {
        let mut closed = false;
        let used = s.help.key(text, ctrl, shift, &mut closed);
        if closed {
            s.pad.c.card_open = false;
        }
        return used;
    }
    if text == String::from(char::from(slint::platform::Key::F1)) {
        s.help.opener = Some(Device::Keyboard);
        s.pad.c.card_open = true;
        return true;
    }
    false
}

pub fn window_key(s: &mut State, text: &str, ctrl: bool, shift: bool) -> bool {
    if s.pad.wc.card_open {
        let mut closed = false;
        let used = s.help_win.key(text, ctrl, shift, &mut closed);
        if closed {
            s.pad.wc.card_open = false;
        }
        return used;
    }
    if text == String::from(char::from(slint::platform::Key::F1)) {
        s.help_win.opener = Some(Device::Keyboard);
        s.pad.wc.card_open = true;
        return true;
    }
    false
}

pub fn launcher_pad_press(s: &mut State, name: &str, repeat: bool) {
    if repeat && !matches!(name, "up" | "down" | "left" | "right") {
        return;
    }
    let mut closed = false;
    s.help.pad(name, &mut closed);
    if closed {
        s.pad.c.card_open = false;
    }
}

pub fn window_pad_press(s: &mut State, name: &str, repeat: bool) {
    if repeat && !matches!(name, "up" | "down" | "left" | "right") {
        return;
    }
    let mut closed = false;
    s.help_win.pad(name, &mut closed);
    if closed {
        s.pad.wc.card_open = false;
    }
}

pub fn wire(st: &std::rc::Rc<std::cell::RefCell<State>>, win: &Launcher) {
    let (s2, wk) = (st.clone(), win.as_weak());
    win.on_help_key(move |text, ctrl, shift| {
        let Some(w) = wk.upgrade() else { return false };
        let Ok(mut s) = s2.try_borrow_mut() else { return false };
        let used = launcher_key(&mut s, text.as_str(), ctrl, shift);
        if used {
            crate::padlayer::draw(&mut s, &w);
        }
        used
    });
    let (s2, wk) = (st.clone(), win.as_weak());
    win.on_help_open(move || {
        let Some(w) = wk.upgrade() else { return };
        let Ok(mut s) = s2.try_borrow_mut() else { return };
        s.help.opener = Some(Device::Mouse);
        s.pad.c.card_open = true;
        s.pad.c.menu = None;
        crate::padlayer::draw(&mut s, &w);
    });
    let (s2, wk) = (st.clone(), win.as_weak());
    help_clicks(win, move |c| {
        let Some(w) = wk.upgrade() else { return };
        let Ok(mut s) = s2.try_borrow_mut() else { return };
        let mut closed = false;
        s.help.click(c, &mut closed);
        if closed {
            s.pad.c.card_open = false;
        }
        crate::padlayer::draw(&mut s, &w);
    });
}

pub fn wire_window(st: &std::rc::Rc<std::cell::RefCell<State>>, w: &DashWindow) {
    let (s2, wk) = (st.clone(), w.as_weak());
    w.on_help_key(move |text, ctrl, shift| {
        let Some(dw) = wk.upgrade() else { return false };
        let Ok(mut s) = s2.try_borrow_mut() else { return false };
        let used = window_key(&mut s, text.as_str(), ctrl, shift);
        if used {
            crate::padlayer::draw_window(&mut s, &dw);
        }
        used
    });
    let (s2, wk) = (st.clone(), w.as_weak());
    window::help_clicks(w, move |c| {
        let Some(dw) = wk.upgrade() else { return };
        let Ok(mut s) = s2.try_borrow_mut() else { return };
        let mut closed = false;
        s.help_win.click(c, &mut closed);
        if closed {
            s.pad.wc.card_open = false;
        }
        crate::padlayer::draw_window(&mut s, &dw);
    });
}

pub mod window {
    #[allow(unused_imports)]
    use crate::ui::{DashWindow, HelpCallout, HelpData, HelpLegendRow, HelpPart, HelpTreeRow};
    iq_ui::help_bridge!(DashWindow);
}

iq_ui::help_bridge!(Launcher);

pub fn f1() -> String {
    String::from(char::from(slint::platform::Key::F1))
}

pub const OLD_REPLAY_LINE: &str = "In the replay:  SPACE play/pause \u{b7} B or Home: start \u{b7} J fast backward \u{b7} K play x1 \u{b7} L fast forward (J / L again: faster) \u{b7} PgUp/PgDn +-10 s \u{b7} H keys on screen \u{b7} Esc quit";
