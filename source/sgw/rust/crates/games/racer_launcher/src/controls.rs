// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::calib::{Ctrl, JoyMap};
pub use iq_pad::bind::Binds;
use iq_pad::bind::{Cal, Cmd, Half, Kind, Live, Src};
use iq_pad::evdev::DevClass;
use std::path::{Path, PathBuf};

pub const CMDS: &[Cmd] = &[
    Cmd { id: "steer", label: "Steering", kind: Kind::Axis, prompt: "turn the wheel (or move the stick) to the right" },
    Cmd { id: "throttle", label: "Throttle", kind: Kind::Pedal, prompt: "press the throttle pedal down (or push its control)" },
    Cmd { id: "brake", label: "Brake", kind: Kind::Pedal, prompt: "press the brake pedal down (or pull its control)" },
    Cmd { id: "clutch", label: "Clutch", kind: Kind::Pedal, prompt: "press the clutch pedal down (or its button)" },
    Cmd { id: "shift_up", label: "Shift up", kind: Kind::Button, prompt: "press the shift-up paddle or button" },
    Cmd { id: "shift_down", label: "Shift down", kind: Kind::Button, prompt: "press the shift-down paddle or button" },
    Cmd { id: "autoshift", label: "Automatic gearbox on / off", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "view", label: "Change view", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "pause", label: "Pause", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "replay", label: "Instant replay (after the race)", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "map", label: "Map zoom", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "band", label: "Control band on / off", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "ai", label: "AI driver on / off", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "recover", label: "Recover the car (as Shift+R)", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "look_left", label: "Look left (held, as the , key)", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "look_right", label: "Look right (held, as the . key)", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "look_back", label: "Look back (held; or both looks at once)", kind: Kind::Button, prompt: "press its button" },
];

pub fn conf_path(cal_dir: &Path) -> PathBuf { cal_dir.join("controls.conf") }
pub const TITLE: &str = "Sim Racing";
pub const TEST_ENVS: &[&str] = &["RACER_TEST_PADS"];

pub const AX_STEER: i64 = 1;
pub const AX_THROTTLE: i64 = 2;
pub const AX_BRAKE: i64 = 3;
pub const AX_CLUTCH: i64 = 4;
pub const BUTTONS: [&str; 9] = ["shift_up", "shift_down", "autoshift", "band", "map", "ai", "pause", "view", "replay"];
pub const BTN_RECOVER: i64 = 10;
pub const LOOKS: [&str; 3] = ["look_left", "look_right", "look_back"];

fn cmd(id: &str) -> &'static Cmd { CMDS.iter().find(|c| c.id == id).expect("a racing command") }
fn btn_index(id: &str) -> i64 { BUTTONS.iter().position(|b| *b == id).map_or(0, |i| i as i64 + 1) }

pub fn synth(b: &Binds, slots: &[Option<usize>], lives: &[Live]) -> (Vec<f64>, Vec<i64>) {
    let axes = ["steer", "throttle", "brake", "clutch"].iter().map(|id| b.read(cmd(id), slots, lives)).collect();
    let mut buttons: Vec<i64> = BUTTONS.iter().map(|id| (b.read(cmd(id), slots, lives) > 0.5) as i64).collect();
    buttons.push((b.read(cmd("recover"), slots, lives) > 0.5) as i64);
    buttons.extend(LOOKS.iter().map(|id| (b.read(cmd(id), slots, lives) > 0.5) as i64));
    (axes, buttons)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Extra { pub view_btn: i64, pub replay_btn: i64, pub recover_btn: i64 }

pub fn synth_map(b: &Binds) -> (JoyMap, Extra) {
    let has = |id: &str| b.map.contains_key(id);
    let bi = |id: &str| if has(id) { btn_index(id) } else { 0 };
    let look_bi = |id: &str| if has(id) { BTN_RECOVER + 1 + LOOKS.iter().position(|l| *l == id).unwrap_or(0) as i64 } else { 0 };
    let m = JoyMap {
        steer: Ctrl::new(AX_STEER, -1.0, 1.0),
        throttle: Ctrl::new(if has("throttle") { AX_THROTTLE } else { 0 }, 0.0, 1.0),
        brake: Ctrl::new(if has("brake") { AX_BRAKE } else { 0 }, 0.0, 1.0),
        clutch: Ctrl::new(if has("clutch") { AX_CLUTCH } else { 0 }, 0.0, 1.0),
        up_btn: bi("shift_up"), dn_btn: bi("shift_down"), clutch_btn: 0,
        autoshift_btn: bi("autoshift"), fullscreen_btn: bi("band"), map_btn: bi("map"), aidrive_btn: bi("ai"), pause_btn: bi("pause"),
        look_left_btn: look_bi("look_left"), look_right_btn: look_bi("look_right"), look_back_btn: look_bi("look_back"),
        deadzone: 0.0, wheel_half_deg: 0.0,
    };
    let x = Extra { view_btn: bi("view"), replay_btn: bi("replay"), recover_btn: if has("recover") { BTN_RECOVER } else { 0 } };
    (m, x)
}

fn map_axes(l: &Live) -> Vec<u16> { l.axes.iter().map(|a| a.code).filter(|c| !(0x10..=0x17).contains(c)).collect() }

pub fn from_joymap(m: &JoyMap, live: &Live) -> Binds {
    let mut b = Binds::default();
    let axes = map_axes(live);
    let code = |ax: i64| (ax >= 1).then(|| axes.get(ax as usize - 1).copied()).flatten();
    let btn = |i: i64| (i >= 1).then(|| live.buttons.get(i as usize - 1).copied()).flatten();
    let pair = [m.throttle, m.brake];
    for (id, c) in [("steer", m.steer), ("throttle", m.throttle), ("brake", m.brake), ("clutch", m.clutch)] {
        let Some(code) = code(c.axis) else { continue };
        let shared = id != "steer" && id != "clutch" && pair.iter().filter(|x| x.axis == c.axis).count() == 2 && (m.throttle.a - m.brake.a).abs() < 1e-6;
        if shared {
            let half = if c.b > c.a { Half::Pos } else { Half::Neg };
            b.assign(id, live, Src::Axis { dev: 0, code, half }, None);
            let d = b.dev_index(&live.id, &live.name);
            b.cal.insert((d, code), Cal { min: -1.0, centre: c.a, max: 1.0, invert: false, dead: m.deadzone });
            continue;
        }
        let (lo, hi) = (c.a.min(c.b), c.a.max(c.b));
        let inv = if id == "steer" { c.b > c.a } else { c.a > c.b };
        b.assign(id, live, Src::Axis { dev: 0, code, half: Half::Full }, None);
        let d = b.dev_index(&live.id, &live.name);
        b.cal.insert((d, code), Cal { min: lo, centre: (lo + hi) / 2.0, max: hi, invert: if id == "steer" { !inv } else { inv }, dead: if id == "steer" { 0.0 } else { m.deadzone } });
    }
    for (id, i) in [("shift_up", m.up_btn), ("shift_down", m.dn_btn), ("autoshift", m.autoshift_btn), ("band", m.fullscreen_btn), ("map", m.map_btn), ("ai", m.aidrive_btn), ("pause", m.pause_btn),
                    ("look_left", m.look_left_btn), ("look_right", m.look_right_btn), ("look_back", m.look_back_btn)] {
        if let Some(c) = btn(i) { b.assign(id, live, Src::Button { dev: 0, code: c }, None); }
    }
    if m.clutch.axis < 1 { if let Some(c) = btn(m.clutch_btn) { b.assign("clutch", live, Src::Button { dev: 0, code: c }, None); } }
    b
}

pub fn defaults(lives: &[Live], preferred: &str) -> Binds {
    let rank = |l: &Live| match l.class { DevClass::Wheel => Some(0), DevClass::Stick => Some(1), DevClass::Pad => Some(2), DevClass::Unknown => None };
    let pick = (!preferred.is_empty()).then(|| lives.iter().position(|l| l.name == preferred)).flatten()
        .or_else(|| (0..lives.len()).filter(|i| rank(&lives[*i]).is_some()).min_by_key(|i| rank(&lives[*i])));
    let Some(i) = pick else { return Binds::default() };
    let l = &lives[i];
    let axes = map_axes(l);
    let m = if l.class == DevClass::Pad {
        JoyMap::pad_default(&axes, &l.buttons)
    } else {
        let rest: Vec<f64> = axes.iter().map(|c| l.rest.get(c).copied().unwrap_or(0.0)).collect();
        JoyMap::class_default_rest(l.class, &rest).unwrap_or_default()
    };
    let mut b = from_joymap(&m, l);
    if l.class == DevClass::Pad {
        if let Some(a) = pad_view_button(&l.buttons) {
            if let Some(c) = l.buttons.get(a as usize - 1) { b.assign("view", l, Src::Button { dev: 0, code: *c }, None); }
        }
    }
    b
}

pub fn pad_view_button(btn_codes: &[u16]) -> Option<i64> { Some(btn_codes.iter().position(|b| *b == 0x130)? as i64 + 1) }

pub struct Screen(pub iq_pad::bind::Session, pub Profiles);

impl std::ops::Deref for Screen { type Target = iq_pad::bind::Session; fn deref(&self) -> &Self::Target { &self.0 } }
impl std::ops::DerefMut for Screen { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 } }

impl Screen {
    pub fn open(dir: &Path, cal_dir: &Path, preferred: &str, default_match: &str) -> Screen {
        let (p1, p2, cd, dm) = (preferred.to_string(), preferred.to_string(), cal_dir.to_path_buf(), default_match.to_string());
        let auto = profiles::auto_load(cal_dir);
        let mut sc = Screen(iq_pad::bind::Session::open(dir, &conf_path(cal_dir), TEST_ENVS, TITLE, CMDS, move |l| now_used(l, &cd, &p1, &dm), Box::new(move |l| defaults(l, &p2))),
                            Profiles { dir: cal_dir.to_path_buf(), ..Default::default() });
        if let Some(n) = auto { sc.1.note = format!("The last profile used, \"{n}\", was loaded."); }
        sc
    }

    pub fn ask_save_name(&mut self, today: &str) {
        let labels = iq_pad::bind::device_labels(&self.0.lives);
        let i = self.0.lives.iter().position(|l| l.class != DevClass::Unknown).unwrap_or(0);
        let dev = labels.get(i).cloned().unwrap_or_else(|| "Controls".into());
        self.1.dialog = Dialog::SaveAs(format!("{} {today}", dev.trim()));
    }
    pub fn set_dialog_name(&mut self, name: &str) {
        match &mut self.1.dialog { Dialog::SaveAs(n) | Dialog::Rename(_, n) => *n = name.to_string(), _ => {} }
    }
    pub fn dialog_ok(&mut self) -> bool {
        match std::mem::take(&mut self.1.dialog) {
            Dialog::None => true,
            Dialog::SaveAs(n) => {
                let Some(name) = profiles::clean_name(&n) else { self.1.note = "Give the profile a name.".into(); self.1.dialog = Dialog::SaveAs(n); return false };
                if self.0.save_changes() == Some(false) { self.1.dialog = Dialog::SaveAs(n); return false; }
                if self.0.panel.busy() || self.0.panel.wizard.is_some() { self.1.note = "Finish or stop the capture first (Esc).".into(); self.1.dialog = Dialog::SaveAs(n); return false; }
                if !self.0.conf.exists() { let _ = self.0.panel.work.save(&self.0.conf, TITLE); }
                match profiles::save(&self.1.dir, &name, &self.0.panel.work) {
                    Ok(()) => { self.1.note = format!("Saved as \"{name}\": the game uses these controls."); self.0.panel.msg = self.1.note.clone(); true }
                    Err(e) => { self.1.note = format!("Not saved: {e}"); false }
                }
            }
            Dialog::Rename(from, n) => {
                let Some(name) = profiles::clean_name(&n) else { self.1.note = "Give the profile a name.".into(); self.1.dialog = Dialog::Rename(from, n); return false };
                match profiles::rename(&self.1.dir, &from, &name) {
                    Ok(()) => { self.1.note = format!("\"{from}\" is now \"{name}\"."); true }
                    Err(e) => { self.1.note = format!("Not renamed: {e}"); self.1.dialog = Dialog::Rename(from, n); false }
                }
            }
            Dialog::Delete(n) => {
                match profiles::delete(&self.1.dir, &n) { Ok(()) => { self.1.note = format!("\"{n}\" deleted."); true } Err(e) => { self.1.note = format!("Not deleted: {e}"); false } }
            }
        }
    }
    pub fn dialog_cancel(&mut self) -> bool { let open = self.1.dialog != Dialog::None; self.1.dialog = Dialog::None; open }
    pub fn load_profile(&mut self, name: &str) -> bool {
        if self.0.panel.busy() || self.0.panel.wizard.is_some() { self.1.note = "Finish or stop the capture first (Esc).".into(); return false; }
        let Some(b) = profiles::load(&self.1.dir, name) else { self.1.note = format!("\"{name}\" could not be read."); return false };
        let (b, warn) = profiles::fit_to(b, &self.0.lives);
        self.0.panel.work = b;
        match self.0.panel.work.save(&self.0.conf, TITLE) {
            Ok(()) => { self.0.panel.saved_now(); }
            Err(e) => { self.1.note = format!("Not loaded: {e}"); return false; }
        }
        profiles::set_last(&self.1.dir, name);
        self.1.note = match warn { Some(w) => format!("Loaded \"{name}\": the game uses it. {w}"), None => format!("Loaded \"{name}\": the game uses it.") };
        self.0.panel.msg = self.1.note.clone();
        true
    }
    pub fn capture_left_s(&self) -> Option<u32> { self.0.panel.capture_left_s() }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Dialog {
    #[default]
    None,
    SaveAs(String),
    Rename(String, String),
    Delete(String),
}

#[derive(Clone, Debug, Default)]
pub struct Profiles { pub dir: PathBuf, pub dialog: Dialog, pub note: String }

pub mod profiles {
    use super::*;
    use std::time::SystemTime;

    pub fn dir(cal_dir: &Path) -> PathBuf { cal_dir.join("control_profiles") }
    fn file(cal_dir: &Path, name: &str) -> PathBuf { dir(cal_dir).join(format!("{name}.conf")) }

    pub fn clean_name(s: &str) -> Option<String> {
        let t: String = s.chars().map(|c| if c == '/' || c == '\\' || c == ':' || c.is_control() { '-' } else { c }).collect();
        let t = t.trim().trim_start_matches('.').trim().chars().take(60).collect::<String>();
        (!t.is_empty()).then_some(t)
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct Info { pub name: String, pub saved: Option<SystemTime>, pub devices: usize }

    pub fn list(cal_dir: &Path) -> Vec<Info> {
        let mut v: Vec<Info> = std::fs::read_dir(dir(cal_dir)).into_iter().flatten().flatten().filter_map(|e| {
            let p = e.path();
            let name = p.file_name()?.to_str()?.strip_suffix(".conf")?.to_string();
            let b = Binds::load(&p)?;
            Some(Info { name, saved: e.metadata().ok().and_then(|m| m.modified().ok()), devices: b.devs.len() })
        }).collect();
        v.sort_by(|a, b| b.saved.cmp(&a.saved).then(a.name.cmp(&b.name)));
        v
    }
    pub fn when(t: Option<SystemTime>) -> String {
        let Some(secs) = t.and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64) else { return String::new() };
        let z = secs.div_euclid(86400) + 719468;
        let (era, doe) = (z.div_euclid(146097), z.rem_euclid(146097));
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let y = yoe + era * 400 + (m <= 2) as i64;
        let s = secs.rem_euclid(86400);
        format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", s / 3600, s % 3600 / 60)
    }
    pub fn load(cal_dir: &Path, name: &str) -> Option<Binds> { Binds::load(&file(cal_dir, name)).filter(|b| !b.is_empty()) }
    pub fn save(cal_dir: &Path, name: &str, b: &Binds) -> std::io::Result<()> {
        std::fs::create_dir_all(dir(cal_dir))?;
        b.save(&file(cal_dir, name), TITLE)?;
        set_last(cal_dir, name);
        Ok(())
    }
    pub fn delete(cal_dir: &Path, name: &str) -> std::io::Result<()> {
        std::fs::remove_file(file(cal_dir, name))?;
        if last(cal_dir).as_deref() == Some(name) { let _ = std::fs::remove_file(dir(cal_dir).join("last")); }
        Ok(())
    }
    pub fn rename(cal_dir: &Path, from: &str, to: &str) -> std::io::Result<()> {
        if from == to { return Ok(()); }
        if file(cal_dir, to).exists() { return Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, format!("there is a profile \"{to}\" already"))); }
        std::fs::rename(file(cal_dir, from), file(cal_dir, to))?;
        if last(cal_dir).as_deref() == Some(from) { set_last(cal_dir, to); }
        Ok(())
    }
    pub fn last(cal_dir: &Path) -> Option<String> {
        std::fs::read_to_string(dir(cal_dir).join("last")).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty() && file(cal_dir, s).exists())
    }
    pub fn clear_last(cal_dir: &Path) { let _ = std::fs::remove_file(dir(cal_dir).join("last")); }
    pub fn set_last(cal_dir: &Path, name: &str) { let _ = std::fs::create_dir_all(dir(cal_dir)); let _ = std::fs::write(dir(cal_dir).join("last"), name); }
    pub fn auto_load(cal_dir: &Path) -> Option<String> {
        if conf_path(cal_dir).exists() { return None; }
        let n = last(cal_dir)?;
        let b = load(cal_dir, &n)?;
        b.save(&conf_path(cal_dir), TITLE).ok()?;
        Some(n)
    }
    pub fn fit_to(mut b: Binds, lives: &[Live]) -> (Binds, Option<String>) {
        let mut taken: Vec<bool> = lives.iter().map(|l| b.devs.iter().any(|d| d.id == l.id)).collect();
        let labels = iq_pad::bind::device_labels(lives);
        let mut swaps = Vec::new();
        for d in b.devs.iter_mut() {
            if lives.iter().any(|l| l.id == d.id) { continue; }
            let pick = (0..lives.len()).find(|i| !taken[*i] && lives[*i].name == d.name)
                .or_else(|| { let free: Vec<usize> = (0..lives.len()).filter(|i| !taken[*i] && lives[*i].class != DevClass::Unknown).collect(); (free.len() == 1).then(|| free[0]) });
            if let Some(i) = pick {
                taken[i] = true;
                if lives[i].name != d.name { swaps.push(format!("it was made for another controller and is used with the {}", labels[i].to_lowercase())); }
                *d = iq_pad::bind::DevRef { id: lives[i].id.clone(), name: lives[i].name.clone() };
            } else {
                swaps.push("a controller it uses is not plugged in".to_string());
            }
        }
        let w = (!swaps.is_empty()).then(|| format!("Note: {}; check the controls below.", swaps.join("; ")));
        (b, w)
    }
}

fn now_used(lives: &[Live], cal_dir: &Path, preferred: &str, default_match: &str) -> Option<Binds> {
    let rank = |l: &Live| match l.class { DevClass::Wheel => Some(0), DevClass::Stick => Some(1), DevClass::Pad => Some(2), DevClass::Unknown => None };
    let i = (!preferred.is_empty()).then(|| lives.iter().position(|l| l.name == preferred)).flatten()
        .or_else(|| (0..lives.len()).filter(|i| rank(&lives[*i]).is_some()).min_by_key(|i| rank(&lives[*i])))?;
    let l = &lives[i];
    let paths = crate::calib::CalPaths { conf: cal_dir.join("joystick.conf"), profile_dir: cal_dir.join("joystick_profiles"), builtin_dir: cal_dir.join("controller_profiles") };
    let rest: Vec<f64> = map_axes(l).iter().map(|c| l.rest.get(c).copied().unwrap_or(0.0)).collect();
    let (m, src) = paths.resolve_rest(&l.name, default_match, l.class, &rest);
    (!src.starts_with("built-in") && !src.starts_with("default joystick profile")).then(|| from_joymap(&m, l))
}

pub fn using_text(cal_dir: &Path) -> Option<String> {
    let s = iq_pad::bind::summary(&conf_path(cal_dir))?;
    Some(format!("the assigned controls ({s}; Calibrate axes and assign controls). The wizard's Save goes back to the wizard's map."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use iq_pad::evdev::{AbsAxis, Caps, Evdev, BTN_JOYSTICK};

    fn live(kind: &str) -> Live {
        let ax = |code: u16, min: i32, max: i32, value: i32| AbsAxis { code, min, max, value };
        let caps = match kind {
            "pad" => Caps { name: "Pad".into(), abs: vec![ax(0, -32768, 32767, 0), ax(1, -32768, 32767, 0), ax(2, 0, 255, 0), ax(3, -32768, 32767, 0), ax(4, -32768, 32767, 0), ax(5, 0, 255, 0), ax(16, -1, 1, 0), ax(17, -1, 1, 0)],
                            keys: crate::calib::PAD_BUTTONS_XPAD.to_vec(), ff: true },
            "wheel" => Caps { name: "Wheel".into(), abs: vec![ax(0, 0, 1023, 512), ax(1, 0, 255, 255), ax(2, 0, 255, 255), ax(5, 0, 255, 255)], keys: (0..12).map(|k| BTN_JOYSTICK + k).collect(), ff: true },
            _ => Caps { name: "Stick".into(), abs: vec![ax(0, 0, 1023, 512), ax(1, 0, 1023, 512), ax(16, -1, 1, 0)], keys: (0..12).map(|k| BTN_JOYSTICK + k).collect(), ff: false },
        };
        Live::new(format!("evdev:/by-id/{kind}"), Evdev::from_reader_any(Path::new("x"), caps, Box::new(std::io::empty())).unwrap())
    }
    fn read_like_the_game(b: &Binds, lives: &[Live]) -> (f64, f64, f64, f64, bool, bool) {
        let (axes, buttons) = synth(b, &b.slots(lives), lives);
        let (m, _) = synth_map(b);
        let s = 1.0 - 2.0 * m.steer.norm(&axes);
        let (_, t, br, c, u, d) = m.apply(&axes, &buttons);
        (s, t, br, c, u, d)
    }

    #[test]
    fn a_wizard_map_reads_the_same_as_assignments() {
        let mut lives = vec![live("stick")];
        let m = JoyMap::class_default_rest(DevClass::Stick, &[0.0, 0.0]).unwrap();
        let b = from_joymap(&m, &lives[0]);
        for (x, y, btn) in [(-1.0, 0.0, 0usize), (0.6, -0.8, 1), (0.0, 0.9, 2)] {
            lives[0].set_axis(0, x);
            lives[0].set_axis(1, y);
            for k in 0..12 { lives[0].set_button(BTN_JOYSTICK + k, k as usize + 1 == btn); }
            let mut bt = vec![0i64; 12];
            if btn >= 1 { bt[btn - 1] = 1; }
            let want = m.apply(&[x, y], &bt);
            let want_s = 1.0 - 2.0 * m.steer.norm(&[x, y]);
            let got = read_like_the_game(&b, &lives);
            assert!((got.0 - want_s).abs() < 0.05, "steer {x} {y}: {} vs {want_s}", got.0);
            assert!((got.1 - want.1).abs() < 0.08 && (got.2 - want.2).abs() < 0.08, "pedals at {y}: {got:?} vs {want:?}");
            assert_eq!((got.4, got.5), (want.4, want.5), "buttons");
        }
    }

    #[test]
    fn wheel_pedals_rest_released() {
        let mut lives = vec![live("wheel")];
        let rest = [0.0, 1.0, 1.0, 1.0];
        let m = JoyMap::class_default_rest(DevClass::Wheel, &rest).unwrap();
        let b = from_joymap(&m, &lives[0]);
        let (_, t, br, c, _, _) = read_like_the_game(&b, &lives);
        assert!(t < 0.01 && br < 0.01 && c < 0.01, "released: {t} {br} {c}");
        lives[0].set_axis(1, -1.0);
        lives[0].set_axis(5, 0.29814);
        let (_, t, br, _, _, _) = read_like_the_game(&b, &lives);
        assert!(t > 0.99 && br > 0.99, "pressed: {t} {br}");
    }

    #[test]
    fn a_pad_has_a_view_button() {
        let lives = vec![live("stick"), live("pad")];
        let b = defaults(&lives, "Pad");
        assert_eq!(b.map.get("view"), Some(&Src::Button { dev: 0, code: 0x130 }));
        let (_, x) = synth_map(&b);
        assert_eq!(x.view_btn, 8);
        assert_eq!(defaults(&lives, "").devs[0].name, "Stick");
    }

    #[test]
    fn the_looks_are_assignable_and_a_pad_looks_with_its_stick_clicks() {
        let mut lives = vec![live("pad")];
        let mut b = defaults(&lives, "Pad");
        assert_eq!(b.map.get("look_left"), Some(&Src::Button { dev: 0, code: 0x13d }));
        assert_eq!(b.map.get("look_right"), Some(&Src::Button { dev: 0, code: 0x13e }));
        assert!(b.map.get("look_back").is_none(), "look back: both stick clicks at once, or a button assigned to it");
        b.assign("look_back", &lives[0], Src::Button { dev: 0, code: 0x13c }, None);
        let (m, _) = synth_map(&b);
        assert_eq!((m.look_left_btn, m.look_right_btn, m.look_back_btn), (11, 12, 13));
        for (code, want) in [(0x13d, 11usize), (0x13e, 12), (0x13c, 13)] {
            lives[0].set_button(code, true);
            let (_, buttons) = synth(&b, &b.slots(&lives), &lives);
            assert_eq!(buttons.iter().enumerate().filter(|(_, v)| **v != 0).map(|(i, _)| i + 1).collect::<Vec<_>>(), vec![want], "{code:#x}");
            lives[0].set_button(code, false);
        }
        let w = from_joymap(&JoyMap { look_left_btn: 1, look_right_btn: 2, ..JoyMap::default() }, &lives[0]);
        assert_eq!((w.map.get("look_left"), w.map.get("look_right")), (Some(&Src::Button { dev: 0, code: 0x130 }), Some(&Src::Button { dev: 0, code: 0x131 })));
    }
}
