// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Bool,
    Choice(&'static [(&'static str, &'static str)]),
}

#[derive(Clone, Copy, Debug)]
pub struct Def {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: Kind,
    pub default: &'static str,
    pub difficulty: bool,
}

const DETAIL: &[(&str, &str)] = &[("0", "Lowest"), ("1", "Low"), ("2", "Medium"), ("3", "High"), ("4", "Highest")];
const VOLUME: &[(&str, &str)] = &[("0", "off (silent)"), ("10", "10 %"), ("20", "20 %"), ("30", "30 %"), ("40", "40 %"), ("50", "50 %"), ("60", "60 %"), ("70", "70 %"), ("80", "80 %"), ("90", "90 %"), ("100", "100 %")];
const ON_OFF: &[(&str, &str)] = &[("on", "On"), ("off", "Off")];
const MAP_SCALE: &[(&str, &str)] = &[("0", "Off (as made: small on a large screen)"), ("1", "On (drawn larger, filling the screen)"), ("2", "Auto (larger on screens taller than 1200 pixels)")];
pub const MAP_SCALE_KEY: &str = "gfx_map_scale";
pub const MAP_WIDTH: &str = "gfx_map_width";
const OFF_ON_AUTO: &[(&str, &str)] = &[("off", "Off"), ("on", "On"), ("auto", "Auto (on when there is a second monitor)")];
const GAME_SIZES: &[(&str, &str)] = &[
    ("desktop", "Desktop size (full screen)"),
    ("1280x720", "1280 x 720"),
    ("1366x768", "1366 x 768"),
    ("1600x900", "1600 x 900"),
    ("1920x1080", "1920 x 1080"),
    ("2560x1440", "2560 x 1440"),
    ("3840x2160", "3840 x 2160"),
];
pub const GAME_SIZE: &str = "gfx_resolution";

pub fn game_size_offered(v: &str) -> bool {
    GAME_SIZES.iter().any(|(k, _)| *k == v)
}

pub fn game_size_fits(v: &str, desk: Option<(u32, u32)>) -> bool {
    let Some((dw, dh)) = desk else { return true };
    match v.split_once('x').and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?))) {
        Some((w, h)) => w <= dw && h <= dh,
        None => true,
    }
}

pub const ENV_ONLY: &[&str] = &["gfx_fullscreen", LIVE_REPLAYLAB, DEBRIEF_ANALYSE, RECORD_FLIGHTS];

pub const LIVE_REPLAYLAB: &str = "replaylab_window";
pub const RECORD_FLIGHTS: &str = "record_flights";
pub const GAME_CHOICES: &str = "recording.cfg";
pub const DEBRIEF_ANALYSE: &str = "debrief_analyse";
pub const PADLOCK_CLOUD: &str = "gfx.padlockcloud";
pub const PADLOCK_DIAMOND: &str = "gfx.padlockdiamond";
pub const FF_STRENGTH: &str = "ff.strength";
const FF_LEVELS: &[(&str, &str)] = &[("0", "off"), ("1", "light"), ("2", "normal"), ("3", "strong")];

pub const TABLE: &[Def] = &[
    Def { key: "gfx_fullscreen", label: "Graphics: full screen", kind: Kind::Bool, default: "1", difficulty: false },
    Def { key: GAME_SIZE, label: "Game window size (the flight)", kind: Kind::Choice(GAME_SIZES), default: "desktop", difficulty: false },
    Def { key: "gfx_detail", label: "Graphics: texture detail", kind: Kind::Choice(DETAIL), default: "4", difficulty: false },
    Def { key: "gfx_clouds", label: "Graphics: clouds and weather", kind: Kind::Choice(ON_OFF), default: "on", difficulty: false },
    Def { key: "gfx_reflections", label: "Graphics: reflections", kind: Kind::Choice(ON_OFF), default: "off", difficulty: false },
    Def { key: MAP_SCALE_KEY, label: "Graphics: campaign map drawn larger", kind: Kind::Choice(MAP_SCALE), default: "2", difficulty: false },
    Def { key: "sound_volume", label: "Sound: volume", kind: Kind::Choice(VOLUME), default: "100", difficulty: false },
    Def { key: "diff_vulnerable", label: "Difficulty: my aircraft can be hit", kind: Kind::Choice(ON_OFF), default: "on", difficulty: true },
    Def { key: "diff_collisions", label: "Difficulty: collisions with aircraft", kind: Kind::Choice(ON_OFF), default: "on", difficulty: true },
    Def { key: "diff_ground_collisions", label: "Difficulty: collisions with the ground", kind: Kind::Choice(ON_OFF), default: "on", difficulty: true },
    Def { key: "diff_padlock_visible", label: "Difficulty: padlock only when visible", kind: Kind::Choice(ON_OFF), default: "on", difficulty: true },
    Def { key: PADLOCK_CLOUD, label: "Difficulty: padlock lost in cloud", kind: Kind::Choice(ON_OFF), default: "on", difficulty: true },
    Def { key: PADLOCK_DIAMOND, label: "Padlock: red diamond around the padlocked bogie", kind: Kind::Choice(ON_OFF), default: "on", difficulty: false },
    Def { key: FF_STRENGTH, label: "Stick forces (a force-feedback stick)", kind: Kind::Choice(FF_LEVELS), default: "2", difficulty: false },
    Def { key: "diff_tactical_range", label: "Difficulty: tactical range", kind: Kind::Choice(ON_OFF), default: "off", difficulty: true },
    Def { key: SPINS, label: "Realism: spins", kind: Kind::Choice(ON_OFF), default: "on", difficulty: false },
    Def { key: ENGINE_MANAGEMENT, label: "Realism: engine management (prop pitch by hand; cold engine, Ctrl+S starts it)", kind: Kind::Choice(ON_OFF), default: "off", difficulty: false },
    Def { key: LIVE_REPLAYLAB, label: "Replay Lab window during the flight", kind: Kind::Choice(OFF_ON_AUTO), default: "on", difficulty: false },
    Def { key: DEBRIEF_ANALYSE, label: "Debrief: Analyse this fight (Replay Lab)", kind: Kind::Choice(ON_OFF), default: "on", difficulty: false },
    Def { key: RECORD_FLIGHTS, label: "Recording: keep every flight", kind: Kind::Choice(ON_OFF), default: "on", difficulty: false },
];

pub const SPINS: &str = "flight.spins";
pub const ENGINE_MANAGEMENT: &str = "flight.enginemanagement";
pub const PROP_PITCH: &str = "flight.proppitch";

pub fn def(key: &str) -> Option<&'static Def> {
    TABLE.iter().find(|d| d.key == key)
}

pub fn own_dir(get: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    let get = |k: &str| get(k).filter(|v| !v.is_empty());
    let base = get("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(get("HOME").unwrap_or_default()).join(".config"));
    base.join("sgw").join("bob_launcher")
}

pub fn shown(d: &Def, v: &str) -> String {
    match d.kind {
        Kind::Bool => if v == "1" { "On" } else { "Off" }.to_string(),
        Kind::Choice(c) => c.iter().find(|(s, _)| *s == v).map_or(v.to_string(), |(_, t)| t.to_string()),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Prefs(pub BTreeMap<String, String>);

impl Default for Prefs {
    fn default() -> Self {
        Prefs(TABLE.iter().map(|d| (d.key.to_string(), d.default.to_string())).collect())
    }
}

impl Prefs {
    pub fn get(&self, key: &str) -> &str {
        self.0.get(key).map(String::as_str).unwrap_or_else(|| def(key).map_or("", |d| d.default))
    }

    pub fn parse(text: &str) -> Prefs {
        let mut p = Prefs::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            if k == "sound_on" && v == "0" {
                p.0.insert("sound_volume".into(), "0".into());
                continue;
            }
            let Some(d) = def(k) else { continue };
            let ok = match d.kind {
                Kind::Bool => v == "0" || v == "1",
                Kind::Choice(c) => c.iter().any(|(s, _)| *s == v),
            };
            if ok {
                p.0.insert(k.to_string(), v.to_string());
            }
        }
        p
    }

    pub fn text(&self) -> String {
        let mut s = String::from("# Battle of Britain settings (BOB_PREFS), written by the suite's launcher\n");
        for d in TABLE.iter().filter(|d| !ENV_ONLY.contains(&d.key)) {
            s.push_str(&format!("{}={}\n", d.key, self.get(d.key)));
        }
        s.push_str(&format!("{}={}\n", PROP_PITCH, if self.manual_prop() { "on" } else { "off" }));
        s.push_str(&format!("{MAP_WIDTH}=0\n"));
        s
    }

    pub fn manual_prop(&self) -> bool {
        self.get(SPINS) == "on" && self.get(ENGINE_MANAGEMENT) == "on"
    }

    pub fn shown(&self, d: &Def) -> String {
        let v = shown(d, self.get(d.key));
        if d.key == ENGINE_MANAGEMENT && self.get(SPINS) != "on" {
            return format!("{v} (needs Realism: spins)");
        }
        v
    }

    pub fn step(&mut self, key: &str, d: i32) {
        self.step_on(key, d, None);
    }

    pub fn step_on(&mut self, key: &str, d: i32, desk: Option<(u32, u32)>) {
        let Some(def) = def(key) else { return };
        let cur = self.get(key).to_string();
        let vals: Vec<&str> = match def.kind {
            Kind::Bool => vec!["0", "1"],
            Kind::Choice(c) => c.iter().map(|(s, _)| *s).filter(|v| key != GAME_SIZE || *v == cur || game_size_fits(v, desk)).collect(),
        };
        let i = vals.iter().position(|v| *v == cur).unwrap_or(0) as i32;
        let n = vals.len() as i32;
        self.0.insert(key.to_string(), vals[(i + d.signum()).rem_euclid(n) as usize].to_string());
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Conf {
    pub joystick: String,
    pub pilot_name: String,
    pub mp_game: String,
    pub mp_side: String,
    pub mp_sides: String,
    pub camp_role: String,
}

impl Conf {
    pub fn parse(text: &str) -> Conf {
        let mut c = Conf::default();
        for line in text.lines() {
            match line.split_once('=') {
                Some(("joystick", v)) => c.joystick = v.trim().to_string(),
                Some(("pilot_name", v)) => c.pilot_name = v.trim().to_string(),
                Some(("mp_game", v)) => c.mp_game = v.trim().to_string(),
                Some(("mp_side", v)) => c.mp_side = v.trim().to_string(),
                Some(("mp_sides", v)) => c.mp_sides = v.trim().to_string(),
                Some(("camp_role", v)) => c.camp_role = v.trim().to_string(),
                _ => {}
            }
        }
        c
    }
    pub fn text(&self) -> String {
        let mut t = format!("joystick={}\npilot_name={}\n", self.joystick, self.pilot_name);
        if !self.mp_game.is_empty() {
            t.push_str(&format!("mp_game={}\n", self.mp_game));
        }
        if !self.mp_side.is_empty() {
            t.push_str(&format!("mp_side={}\n", self.mp_side));
        }
        if !self.mp_sides.is_empty() {
            t.push_str(&format!("mp_sides={}\n", self.mp_sides));
        }
        if !self.camp_role.is_empty() {
            t.push_str(&format!("camp_role={}\n", self.camp_role));
        }
        t
    }
}

#[derive(Clone, Debug)]
pub struct Store {
    pub dir: PathBuf,
    pub prefs: Prefs,
    pub conf: Conf,
}

impl Store {
    pub fn prefs_path(dir: &Path) -> PathBuf {
        dir.join("bob_prefs.ini")
    }
    pub fn load(dir: &Path) -> Store {
        let rd = |n: &str| std::fs::read_to_string(dir.join(n)).unwrap_or_default();
        let conf = rd("launcher.conf");
        Store { dir: dir.to_path_buf(), prefs: Prefs::parse(&format!("{}\n{conf}", rd("bob_prefs.ini"))), conf: Conf::parse(&conf) }
    }
    pub fn conf_text(&self) -> String {
        let mut s = self.conf.text();
        for k in ENV_ONLY {
            s.push_str(&format!("{k}={}\n", self.prefs.get(k)));
        }
        s
    }
    pub fn adopt_game_choices(&mut self, player_dir: &Path) -> bool {
        let f = player_dir.join(GAME_CHOICES);
        let mt = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
        let Some(game) = mt(&f) else { return false };
        if mt(&self.dir.join("launcher.conf")).is_some_and(|own| own >= game) {
            return false;
        }
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        let mut changed = false;
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            if k != LIVE_REPLAYLAB && k != RECORD_FLIGHTS {
                continue;
            }
            let ok = def(k).is_some_and(|d| matches!(d.kind, Kind::Choice(c) if c.iter().any(|(s, _)| *s == v)));
            if ok && self.prefs.get(k) != v {
                self.prefs.0.insert(k.to_string(), v.to_string());
                changed = true;
            }
        }
        self.save();
        changed
    }
    pub fn save(&self) -> bool {
        std::fs::create_dir_all(&self.dir).is_ok()
            && std::fs::write(Self::prefs_path(&self.dir), self.prefs.text()).is_ok()
            && std::fs::write(self.dir.join("launcher.conf"), self.conf_text()).is_ok()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Joy {
    pub path: String,
    pub name: String,
}

pub fn joysticks(dev: &Path, sys: &Path) -> Vec<Joy> {
    #[cfg(any(windows, target_os = "macos"))]
    if dev == Path::new("/dev/input") {
        let _ = sys;
        return iq_pad::sdl::hub().map(|h| h.devices().into_iter().filter(|d| !iq_pad::kind::aux_only(&d.desc())).map(|d| Joy { path: d.id(), name: format!("{} ({})", d.name, d.role()) }).collect()).unwrap_or_default();
    }
    let mut v: Vec<(u32, Joy)> = vec![];
    if let Ok(rd) = std::fs::read_dir(dev) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            let Some(num) = n.strip_prefix("js").and_then(|x| x.parse::<u32>().ok()) else { continue };
            let name = std::fs::read_to_string(sys.join("class/input").join(&n).join("device/name")).map(|s| iq_pad::dev::clean_name(s.trim())).unwrap_or_else(|_| format!("Joystick {num}"));
            v.push((num, Joy { path: format!("/dev/input/{n}"), name }));
        }
    }
    v.sort_by_key(|(n, _)| *n);
    v.into_iter().map(|(_, j)| j).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bobl_settings_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn settings_are_written_to_the_launchers_folder_and_read_back() {
        let x = scratch("rw");
        let xs = x.to_string_lossy().to_string();
        let get = move |k: &str| (k == "XDG_CONFIG_HOME").then(|| xs.clone());
        let dir = own_dir(&get);
        assert_eq!(dir, x.join("sgw/bob_launcher"));
        let mut s = Store::load(&dir);
        assert_eq!(s.prefs, Prefs::default());
        s.prefs.step("gfx_detail", -1);
        s.prefs.step("diff_tactical_range", 1);
        s.prefs.step("sound_volume", 1);
        s.conf.joystick = "/dev/input/js1".into();
        s.conf.pilot_name = "Ann".into();
        assert!(s.save());
        let t = std::fs::read_to_string(Store::prefs_path(&dir)).unwrap();
        assert!(t.contains("gfx_detail=3\n") && t.contains("diff_tactical_range=on\n") && t.contains("sound_volume=0\n"), "{t}");
        assert!(!t.contains("gfx_fullscreen"), "full screen is not a BoB preference: {t}");
        let back = Store::load(&dir);
        assert_eq!(back.prefs, s.prefs);
        assert_eq!(back.conf, s.conf);
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn the_more_menus_switches_are_taken_over_when_newer_and_recording_is_on_by_default() {
        let x = scratch("adopt");
        let dir = x.join("cfg");
        let player = x.join("player");
        std::fs::create_dir_all(&player).unwrap();
        let mut s = Store::load(&dir);
        assert_eq!((s.prefs.get(RECORD_FLIGHTS), s.prefs.get(LIVE_REPLAYLAB)), ("on", "on"), "both on by default");
        assert!(!s.prefs.text().contains(RECORD_FLIGHTS), "not a BoB preference: BOB_RECORD_FLIGHTS carries it");
        assert!(!s.adopt_game_choices(&player), "no file: nothing to take over");
        assert!(s.save());
        std::thread::sleep(std::time::Duration::from_millis(1100));
        std::fs::write(player.join(GAME_CHOICES), "# x\nreplaylab_window=off\nrecord_flights=off\nnope=1\n").unwrap();
        assert!(s.adopt_game_choices(&player), "the More menu's newer choice wins");
        assert_eq!((s.prefs.get(RECORD_FLIGHTS), s.prefs.get(LIVE_REPLAYLAB)), ("off", "off"));
        let back = Store::load(&dir);
        assert_eq!(back.prefs.get(RECORD_FLIGHTS), "off", "saved in launcher.conf");
        s.prefs.step(RECORD_FLIGHTS, 1);
        assert!(s.save());
        assert!(!s.adopt_game_choices(&player));
        assert_eq!(s.prefs.get(RECORD_FLIGHTS), "on");
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn unknown_keys_and_values_the_table_does_not_offer_are_ignored() {
        let p = Prefs::parse("gfx_detail=ultra\nnope=1\nsound_on=0\ngfx_clouds=2\n");
        assert_eq!(p.get("gfx_detail"), "4");
        assert_eq!(p.get("sound_volume"), "0", "an older file's sound off is the volume's off");
        assert_eq!(p.get("gfx_clouds"), "on");
        assert_eq!(p.0.len(), TABLE.len());
    }

    #[test]
    fn the_realism_rows_keep_the_games_defaults_and_set_the_prop_pitch_by_its_rule() {
        let mut p = Prefs::default();
        assert_eq!((p.get(SPINS), p.get(ENGINE_MANAGEMENT)), ("on", "off"), "the game's InitPreferences: spins on, engine management off");
        let t = p.text();
        assert!(t.contains("flight.spins=on\n") && t.contains("flight.enginemanagement=off\n") && t.contains("flight.proppitch=off\n"), "{t}");
        p.step(ENGINE_MANAGEMENT, 1);
        assert!(p.manual_prop());
        assert!(p.text().contains("flight.proppitch=on\n"));
        p.step(SPINS, 1);
        assert!(!p.manual_prop(), "no spins: the game clears engine management on the first cycle");
        assert!(p.text().contains("flight.enginemanagement=on\n") && p.text().contains("flight.proppitch=off\n"));
        assert_eq!(p.shown(def(ENGINE_MANAGEMENT).unwrap()), "On (needs Realism: spins)");
        assert_eq!(Prefs::parse(&p.text()), p, "the derived key is not a row: the file reads back the same");
    }

    #[test]
    fn the_campaign_map_scale_is_a_bob_setting_auto_by_default() {
        let d = def(MAP_SCALE_KEY).unwrap();
        assert_eq!(d.default, "2");
        assert!(!ENV_ONLY.contains(&MAP_SCALE_KEY));
        assert!(Prefs::default().text().contains("gfx_map_scale=2"), "{}", Prefs::default().text());
        assert!(Prefs::default().text().contains("gfx_map_width=0"), "the map at the desktop's size");
    }

    #[test]
    fn the_replay_lab_row_is_off_on_auto_defaults_to_on_and_survives_a_restart() {
        let d = def(LIVE_REPLAYLAB).unwrap();
        assert_eq!(d.label, "Replay Lab window during the flight");
        assert_eq!(d.kind, Kind::Choice(OFF_ON_AUTO));
        let mut p = Prefs::default();
        assert_eq!(p.get(LIVE_REPLAYLAB), "on");
        assert_eq!(p.shown(d), "On");
        p.step(LIVE_REPLAYLAB, 1);
        assert_eq!(p.get(LIVE_REPLAYLAB), "auto");
        assert_eq!(p.shown(d), "Auto (on when there is a second monitor)");
        assert!(!p.text().contains(LIVE_REPLAYLAB), "not a BoB preference: BOB_LIVE_REPLAYLAB carries it");
        p.step(LIVE_REPLAYLAB, 1);
        assert_eq!(p.get(LIVE_REPLAYLAB), "off", "wraps after auto");
        p.step(LIVE_REPLAYLAB, 1);
        assert_eq!(p.get(LIVE_REPLAYLAB), "on");
        let x = scratch("envonly");
        let dir = x.join("sgw/bob_launcher");
        let mut s = Store::load(&dir);
        s.prefs.step(LIVE_REPLAYLAB, 1);
        s.prefs.step("gfx_fullscreen", 1);
        s.conf.pilot_name = "Ann".into();
        assert!(s.save());
        let c = std::fs::read_to_string(dir.join("launcher.conf")).unwrap();
        assert!(c.contains("replaylab_window=auto\n") && c.contains("gfx_fullscreen=0\n") && c.contains("pilot_name=Ann\n"), "{c}");
        let back = Store::load(&dir);
        assert_eq!((back.prefs.get(LIVE_REPLAYLAB), back.prefs.get("gfx_fullscreen")), ("auto", "0"));
        assert_eq!(back.prefs, s.prefs);
        assert_eq!(back.conf, s.conf);
        std::fs::write(dir.join("launcher.conf"), "joystick=\npilot_name=Ann\ngfx_fullscreen=1\nlive_replaylab=auto\ndebrief_analyse=on\n").unwrap();
        assert_eq!(Store::load(&dir).prefs.get(LIVE_REPLAYLAB), "on");
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn the_padlock_cloud_row_is_bobs_own_key_default_on_and_shown_with_the_difficulty() {
        let d = def(PADLOCK_CLOUD).unwrap();
        assert_eq!((d.key, d.label, d.default, d.difficulty), ("gfx.padlockcloud", "Difficulty: padlock lost in cloud", "on", true));
        let mut p = Prefs::default();
        assert!(p.text().contains("gfx.padlockcloud=on\n"), "{}", p.text());
        p.step(PADLOCK_CLOUD, 1);
        assert!(p.text().contains("gfx.padlockcloud=off\n"));
        assert_eq!(Prefs::parse(&p.text()).get(PADLOCK_CLOUD), "off");
        let i = TABLE.iter().position(|d| d.key == "diff_padlock_visible").unwrap();
        assert_eq!(TABLE[i + 1].key, PADLOCK_CLOUD);
    }

    #[test]
    fn the_game_window_size_is_bobs_gfx_resolution_desktop_by_default_and_skips_sizes_larger_than_the_display() {
        let d = def(GAME_SIZE).unwrap();
        assert_eq!((d.key, d.default), ("gfx_resolution", "desktop"));
        assert!(!ENV_ONLY.contains(&GAME_SIZE));
        let mut p = Prefs::default();
        assert!(p.text().contains("gfx_resolution=desktop\n"), "{}", p.text());
        assert_eq!(p.shown(d), "Desktop size (full screen)");
        for (v, _) in GAME_SIZES {
            assert!(*v == "desktop" || v.split_once('x').is_some_and(|(w, h)| w.parse::<u32>().is_ok() && h.parse::<u32>().is_ok()), "{v}");
        }
        let mut all = vec![];
        for _ in 0..GAME_SIZES.len() {
            p.step(GAME_SIZE, 1);
            all.push(p.get(GAME_SIZE).to_string());
        }
        assert_eq!(all.len(), 7);
        assert_eq!(all.last().unwrap(), "desktop", "wraps");
        p.step_on(GAME_SIZE, -1, Some((1600, 900)));
        assert_eq!(p.get(GAME_SIZE), "1600x900");
        p.step_on(GAME_SIZE, 1, Some((1600, 900)));
        assert_eq!(p.get(GAME_SIZE), "desktop");
        assert!(game_size_fits("desktop", Some((800, 600))) && !game_size_fits("1366x768", Some((1280, 1024))) && game_size_fits("3840x2160", None));
        p.0.insert(GAME_SIZE.into(), "1280x720".into());
        assert_eq!(Prefs::parse(&p.text()).get(GAME_SIZE), "1280x720");
        assert_eq!(Prefs::parse("gfx_resolution=1234x567\n").get(GAME_SIZE), "desktop", "a size not offered: the default");
    }

    #[test]
    fn stepping_wraps() {
        let mut p = Prefs::default();
        p.step("gfx_detail", 1);
        assert_eq!(p.get("gfx_detail"), "0");
        p.step("gfx_detail", -1);
        assert_eq!(p.get("gfx_detail"), "4");
        p.step("sound_volume", 1);
        assert_eq!(p.get("sound_volume"), "0", "100 % wraps to off");
    }

    #[test]
    fn joysticks_are_listed_by_number_with_their_names() {
        let x = scratch("joy");
        std::fs::create_dir_all(x.join("dev")).unwrap();
        for n in ["js1", "js0", "event3", "js10"] {
            std::fs::write(x.join("dev").join(n), "").unwrap();
        }
        std::fs::create_dir_all(x.join("sys/class/input/js1/device")).unwrap();
        std::fs::write(x.join("sys/class/input/js1/device/name"), "Skyline Skyline Flight Stick\n").unwrap();
        let j = joysticks(&x.join("dev"), &x.join("sys"));
        assert_eq!(j.iter().map(|j| j.path.as_str()).collect::<Vec<_>>(), ["/dev/input/js0", "/dev/input/js1", "/dev/input/js10"]);
        assert_eq!(j[1].name, "Skyline Flight Stick");
        assert_eq!(j[0].name, "Joystick 0");
        let _ = std::fs::remove_dir_all(&x);
    }
}
