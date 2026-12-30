// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

use crate::qsettings::Store;

pub const TRACK_KEYS: [&str; 7] = ["zandvoort", "skidpad", "nurburgring", "watglen", "monza", "spa", "rouen"];
pub const TRACK_NAMES: [&str; 7] = ["Zandvoort", "Skidpad (test area)", "N\u{fc}rburgring", "Watkins Glen", "Monza", "Spa", "Rouen (Sim Racing only)"];
pub const TRACK_MAX: usize = 6;
pub const DEFAULT_TRACK: usize = 3;
pub const PLAYER_CARS: [(&str, &str); 7] = [
    ("Lotus 49", "lotus"),
    ("Eagle T1G", "eagle"),
    ("Ferrari 312", "ferrari"),
    ("Brabham BT24", "brabham"),
    ("Cooper T86", "cooper"),
    ("Honda RA300", "honda"),
    ("BRM P115", "brm"),
];
pub const PLAYER_CARS_ORIGINAL: [&str; 7] = [
    "Lotus 49 (Clarkin)", "Eagle T1G (Gurnley)", "Ferrari 312 (Amond)", "Brabham BT24 (Brabbin)", "Cooper T86 (Bonnevik)", "Honda RA300 (Surtell)", "BRM P115 (Stewell)",
];
pub fn is_period_tyre(t: &str) -> bool {
    matches!(t.trim().to_ascii_lowercase().as_str(), "crossply" | "cross-ply" | "period" | "period accurate" | "period-accurate")
}
pub fn tyre_words(period: bool) -> &'static str { if period { "period-accurate tyres" } else { "modern tyres" } }

pub fn player_cars() -> Vec<(String, String)> {
    let show = racer_data::names::show_names();
    PLAYER_CARS.iter().enumerate().map(|(i, (a, b))| ((if show { PLAYER_CARS_ORIGINAL[i] } else { *a }).to_string(), b.to_string())).collect()
}
pub const NET_PORT_DEFAULT: i64 = 47700;
pub const HUD_FLAGS: [(&str, &str); 3] = [("hud/delta", "JM_HUD_DELTA"), ("hud/timing", "JM_HUD_TIMING"), ("hud/trackmap", "JM_HUD_MAP")];
pub const MSAA_VALUES: [&str; 4] = ["8", "4", "2", "0"];
pub const GFX_PRESETS: [&str; 2] = ["low", "custom"];
pub const LOW_RES: (u32, u32) = (1280, 720);
pub const LOW_MSAA: usize = 3;
pub const LOW_MIRROR: usize = 1;
pub const MIRROR_DETAIL: [&str; 3] = ["full", "low", "auto"];
pub const FIXED_RES: [(u32, u32); 8] = [(3840, 2160), (2560, 1440), (1920, 1080), (1600, 900), (1440, 810), (1366, 768), (1280, 720), (1024, 768)];

#[derive(Clone, Debug, serde::Deserialize)]
pub struct SavedSetup {
    pub name: String,
    pub path: String,
    pub base: String,
    #[serde(default)]
    pub car: Option<String>,
}
#[derive(Clone, Debug, serde::Deserialize)]
pub struct ClassicSetup {
    pub path: String,
    #[serde(default)]
    pub car: Option<String>,
}

#[derive(Clone, Debug, serde::Deserialize)]
pub struct World {
    #[serde(default = "yes")]
    pub radial: bool,
    #[serde(default = "yes")]
    pub crossply: bool,
    #[serde(default)]
    pub has55: bool,
    #[serde(default)]
    pub cars55: Vec<(String, String)>,
    #[serde(default)]
    pub saved: Vec<SavedSetup>,
    #[serde(default)]
    pub classic: Vec<ClassicSetup>,
    #[serde(default)]
    pub crossply_setup: BTreeMap<String, String>,
    #[serde(default)]
    pub classic_import: BTreeMap<String, String>,
    #[serde(default)]
    pub garage_file: Option<String>,
    #[serde(default)]
    pub native_res: Option<(u32, u32)>,
    #[serde(default = "sixty")]
    pub ai_pct_preset: i64,
    #[serde(default)]
    pub gfx_julia: bool,
    #[serde(skip)]
    pub real: Option<crate::search::RealClassic>,
    #[serde(skip)]
    pub classic_cache: std::cell::RefCell<BTreeMap<String, Vec<String>>>,
}
fn yes() -> bool {
    true
}
fn sixty() -> i64 {
    60
}
impl Default for World {
    fn default() -> Self {
        World {
            radial: true,
            crossply: true,
            has55: false,
            cars55: vec![],
            saved: vec![],
            classic: vec![],
            crossply_setup: BTreeMap::new(),
            classic_import: BTreeMap::new(),
            garage_file: None,
            native_res: None,
            ai_pct_preset: 60,
            gfx_julia: false,
            real: None,
            classic_cache: Default::default(),
        }
    }
}

impl World {
    pub fn refresh_saved(&mut self) {
        self.saved = crate::garage::named_setups(None, None)
            .into_iter()
            .map(|(name, path, base)| {
                let (car, _) = crate::garage::setup_tags(&path, &name);
                SavedSetup { name, path: path.to_string_lossy().into_owned(), base, car: Some(car) }
            })
            .collect();
    }
    pub fn res_values(&self) -> Vec<String> {
        let mut v = vec![];
        if self.native_res.is_some() {
            v.push("native".to_string());
        }
        for (w, h) in FIXED_RES {
            if Some((w, h)) != self.native_res {
                v.push(format!("{w}x{h}"));
            }
        }
        v
    }
    pub fn low_res_index(&self) -> usize {
        let key = if self.native_res == Some(LOW_RES) { "native".to_string() } else { format!("{}x{}", LOW_RES.0, LOW_RES.1) };
        self.res_values().iter().position(|v| *v == key).unwrap_or(0)
    }
    pub fn res_labels(&self) -> Vec<String> {
        let mut v = vec![];
        if let Some((w, h)) = self.native_res {
            v.push(format!("Native ({w} x {h})"));
        }
        for (w, h) in FIXED_RES {
            if Some((w, h)) != self.native_res {
                v.push(format!("{w} x {h}{}", if (w, h) == (1440, 810) { "  (old default)" } else { "" }));
            }
        }
        v
    }
    pub fn crossply_setup_for(&self, car: &str, track: &str) -> Option<String> {
        match &self.real {
            Some(r) => crate::search::crossply_setup(&r.roots, car, track).map(|(p, _)| p.to_string_lossy().into_owned()),
            None => self.crossply_setup.get(&format!("{car}|{track}")).cloned(),
        }
    }
    pub fn import_garage(&self, path: &str, crossply: bool) -> Option<String> {
        match &self.real {
            Some(r) => crate::search::classic_import(&r.data, &*r.math, std::path::Path::new(path), true, crossply).map(|(p, _, _)| p.to_string_lossy().into_owned()),
            None => self.classic_import.get(path).cloned(),
        }
    }
    pub fn classic_for(&self, car: &str) -> Vec<String> {
        match &self.real {
            Some(r) => self.classic_cache.borrow_mut().entry(car.to_string()).or_insert_with(|| {
                crate::search::find_classic_setups_all(&r.roots.setups, car, None).into_iter().map(|(_, p, _, _)| p.to_string_lossy().into_owned()).collect()
            }).clone(),
            None => self.classic.iter().filter(|c| c.car.as_deref().map_or(true, |x| x == car)).map(|c| c.path.clone()).collect(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub name: Option<String>,
    pub seat_names: Vec<String>,
    pub local: Vec<LocalSeat>,
    pub seat_colours: Vec<String>,
    pub you_name: String,
    pub you_colour: String,
    pub problems: Vec<String>,
    pub raw: String,
    pub ask: bool,
    pub letters_for: usize,
    pub letter_board: Option<iq_pad::letters::LetterBoard>,
    pub colour_notes: Vec<String>,
    pub kept: std::collections::BTreeSet<usize>,
    pub picked: std::collections::BTreeSet<usize>,
}

pub fn letter_key_id(i: usize) -> String {
    match i {
        iq_pad::letters::SHIFT => "shift".into(),
        iq_pad::letters::SPACE => "space".into(),
        iq_pad::letters::RUB_OUT => "rubout".into(),
        _ => iq_pad::letters::CHARS.get(i).map_or(String::new(), |c| c.to_string()),
    }
}

pub const SEAT_NAMES: [&str; 4] = ["Car 1", "Car 2", "Car 3", "Car 4"];

fn name_rules() -> iq_sgwplay::seats::Rules {
    iq_sgwplay::seats::require_names(iq_sgwplay::seats::Rules::new("racer", "Sim Racing", &SEAT_NAMES, 0))
}

impl Plan {
    pub fn players(&self) -> Vec<(String, String, String)> {
        iq_sgwplay::seats::Plan::from_json(&self.raw).map(|p| iq_sgwplay::seats::players_here(&p, &name_rules())).unwrap_or_default()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LocalSeat {
    pub index: i64,
    pub name: String,
    pub monitor: i64,
    pub device: String,
    pub sound: String,
    pub colour: String,
}

#[derive(Clone, Debug)]
pub struct Drive {
    pub store: Store,
    pub track: usize,
    pub mode: usize,
    pub laps: i64,
    pub ai: i64,
    pub ai_max: i64,
    pub ai_pct: i64,
    pub qual: bool,
    pub wet: usize,
    pub ai_style: String,
    pub aggr: f64,
    pub inclim: i64,
    pub incmax: i64,
    pub pit_repairs: usize,
    pub carset: String,
    pub player: String,
    pub setup_key: Option<String>,
    pub gearbox: usize,
    pub fuel: usize,
    pub tyre: String,
    pub telemetry: bool,
    pub mute: bool,
    pub noffb: bool,
    pub drivelog: bool,
    pub replay: bool,
    pub d2: bool,
    pub res: usize,
    pub full: bool,
    pub msaa: usize,
    pub gfx_preset: usize,
    pub segnames: bool,
    pub show_fps: bool,
    pub mirror_detail: usize,
    pub head_tracker: bool,
    pub head_sens: i32,
    pub hud: [bool; 3],
    pub spect: bool,
    pub net_mode: usize,
    pub net_watch: bool,
    pub watchers_ok: bool,
    pub net_host: String,
    pub net_port: i64,
    pub net_pw: String,
    pub net_slot_want: u8,
    pub display: Option<iq_lobby::Display>,
    pub net_slot: u8,
    pub aids_off: bool,
    pub plan: Option<Plan>,
    pub seat_cars: Vec<String>,
    pub stalls: i64,
    pub locked: bool,
    pub info: String,
    pub host_race: Option<racer_net::settings::Settings>,
    pub joiners: Vec<racer_net::LobbyJoiner>,
    pub host_refusal: Option<String>,
    ai_counts: BTreeMap<String, i64>,
    ai_set: Option<String>,
    xp_auto_key: Option<String>,
    setup_shown: Option<String>,
    ai55_own: bool,
}

fn clamp(v: i64, lo: i64, hi: i64) -> i64 {
    v.max(lo).min(hi)
}

impl Drive {
    pub fn gfx_low(&mut self, w: &World) {
        self.res = w.low_res_index();
        self.msaa = LOW_MSAA;
        self.mirror_detail = LOW_MIRROR;
    }
    pub fn gfx_is_low(&self, w: &World) -> bool { self.res == w.low_res_index() && self.msaa == LOW_MSAA && self.mirror_detail == LOW_MIRROR }
    pub fn set_gfx_preset(&mut self, w: &World, idx: usize) {
        self.gfx_preset = idx.min(GFX_PRESETS.len() - 1);
        if self.gfx_preset == 0 { self.gfx_low(w); }
        self.gfx_save(w);
    }
    pub fn set_gfx(&mut self, w: &World, name: &str, idx: usize) {
        match name {
            "res" => self.res = idx.min(w.res_values().len().saturating_sub(1)),
            "msaa" => self.msaa = idx.min(MSAA_VALUES.len() - 1),
            "mirror-detail" => self.mirror_detail = idx.min(MIRROR_DETAIL.len() - 1),
            _ => return,
        }
        self.gfx_preset = 1;
        self.gfx_save(w);
    }
    pub fn gfx_save(&mut self, w: &World) {
        let res = w.res_values().get(self.res).cloned().unwrap_or_default();
        self.store.set("gfx/res", &res);
        self.store.set("gfx/msaa", MSAA_VALUES[self.msaa.min(MSAA_VALUES.len() - 1)]);
        if w.gfx_julia {
            if self.mirror_detail == 0 { self.store.remove("hud/mirrordetail"); } else { self.store.set("hud/mirrordetail", MIRROR_DETAIL[self.mirror_detail.min(2)]); }
        } else {
            self.store.set("gfx/preset", GFX_PRESETS[self.gfx_preset.min(GFX_PRESETS.len() - 1)]);
            self.store.set("hud/mirrordetail", MIRROR_DETAIL[self.mirror_detail.min(2)]);
        }
    }
    pub fn car_set(&self, w: &World) -> String {
        if w.has55 && self.carset == "55" { "55".into() } else { "67".into() }
    }
    fn player_key(&self, w: &World) -> String {
        if self.car_set(w) == "67" { "car/player".into() } else { format!("car/player{}", self.car_set(w)) }
    }
    pub fn cars(&self, w: &World) -> Vec<(String, String)> {
        if self.car_set(w) == "67" {
            player_cars()
        } else {
            w.cars55.clone()
        }
    }
    fn fill_player(&mut self, w: &World) {
        let cars = self.cars(w);
        let dflt = cars.first().map_or("lotus".to_string(), |c| c.1.clone());
        let saved = self.store.str_or(&self.player_key(w), &dflt);
        self.player = if cars.iter().any(|c| c.1 == saved) { saved } else { cars.first().map_or(String::new(), |c| c.1.clone()) };
    }
    fn player_or_lotus(&self) -> String {
        if self.player.is_empty() { "lotus".into() } else { self.player.clone() }
    }
    fn crossply_on_at(&self, w: &World, init: bool) -> bool {
        if w.crossply && !w.radial {
            return true;
        }
        if self.car_set(w) == "55" {
            return !w.radial || init || self.tyre != "radial";
        }
        !init && w.crossply && self.tyre == "crossply"
    }
    pub fn crossply_on(&self, w: &World) -> bool {
        self.crossply_on_at(w, false)
    }
    pub fn track_key(&self) -> &'static str {
        TRACK_KEYS[self.track.min(TRACK_MAX)]
    }

    pub fn load(store: Store, w: &World) -> Drive {
        let mut st = store;
        let mut d = Drive {
            track: clamp(st.int_or("session/track", DEFAULT_TRACK as i64), 0, 5) as usize,
            mode: clamp(st.int_or("session/mode", 1), 0, 1) as usize,
            laps: clamp(st.int_or("session/laps", 3), 1, 99),
            ai: 0,
            ai_max: 6,
            ai_pct: 60,
            qual: st.flag("session/qual", false),
            wet: 0,
            ai_style: String::new(),
            aggr: 0.0,
            inclim: clamp(st.int_or("session/inc_limit", 15), 0, 99),
            incmax: clamp(st.int_or("session/inc_max", 35), 0, 199),
            pit_repairs: if st.get("session/pit_repairs") == Some("quick") { 1 } else { 0 },
            carset: String::new(),
            player: String::new(),
            setup_key: None,
            gearbox: clamp(st.int_or("car/gearbox", 0), 0, 1) as usize,
            fuel: clamp(st.int_or("car/fuel", 0), 0, 1) as usize,
            tyre: String::new(),
            telemetry: false,
            mute: false,
            noffb: false,
            drivelog: true,
            replay: true,
            d2: false,
            res: 0,
            full: true,
            msaa: 0,
            gfx_preset: 1,
            segnames: true,
            show_fps: false,
            mirror_detail: 0,
            head_tracker: false,
            head_sens: 100,
            hud: [true; 3],
            spect: false,
            net_mode: 0,
            net_watch: false,
            watchers_ok: true,
            net_host: String::new(),
            net_port: NET_PORT_DEFAULT,
            net_pw: String::new(),
            net_slot_want: 0,
            display: None,
            aids_off: false,
            net_slot: 0,
            plan: None,
            seat_cars: vec![],
            stalls: 0,
            locked: false,
            info: String::new(),
            host_race: None,
            joiners: Vec::new(),
            host_refusal: None,
            ai_counts: BTreeMap::new(),
            ai_set: None,
            xp_auto_key: None,
            setup_shown: None,
            ai55_own: std::env::var("JM_AI55_OWN").map_or(true, |v| v != "0"),
            store: Store::default(),
        };
        let mut ai = st.int_or("session/ai", 6);
        if st.str_or("session/ai_v", "1") != "2" {
            if ai == 5 {
                ai = 6;
            }
            st.set("session/ai", ai);
            st.set("session/ai_v", "2");
        }
        d.ai = clamp(ai, 0, 6);
        d.wet = if st.str_or("session/wetness", "1") == "1" { 0 } else { 1 };
        st.set("session/wetness", if d.wet == 0 { "1" } else { "4" });
        let style = st.str_or("session/ai_style", if w.gfx_julia { "line" } else { "racecraft" });
        d.ai_style = if style == "line" { style } else { "racecraft".into() };
        d.aggr = (st.float_or("session/ai_aggression", 0.5).clamp(0.0, 1.0) * 100.0).round() / 100.0;
        st.set("session/ai_style", &d.ai_style);
        let cs = st.str_or("car/set", "67");
        d.carset = if w.has55 && cs == "55" { "55".into() } else { "67".into() };
        d.store = st;
        d.fill_player(w);
        let saved_key = d.store.get("car/setup_choice").map(|s| s.to_string());
        let fallback = d.store.int_or("car/setup", 0);
        d.reload_setups(w, saved_key.as_deref(), fallback, true);
        d.tyre = {
            let t = d.store.str_or("car/tyre", "radial");
            if is_period_tyre(&t) { "crossply".into() } else { "radial".into() }
        };
        d.telemetry = d.store.flag("pref/telemetry", false);
        d.mute = d.store.flag("pref/mute", false);
        d.noffb = d.store.flag("pref/noffb", false);
        d.drivelog = d.store.flag("pref/drivelog", true);
        d.replay = d.store.flag("pref/replay", true);
        d.d2 = d.store.flag("pref/d2", false);
        let julia = w.gfx_julia;
        let vals = w.res_values();
        let res_default = if julia { vals.first().cloned().unwrap_or_default() } else { vals.get(w.low_res_index()).cloned().unwrap_or_default() };
        let saved = d.store.str_or("gfx/res", &res_default);
        d.res = vals.iter().position(|v| *v == saved).unwrap_or(0);
        d.full = d.store.flag("gfx/full", true);
        let sm = d.store.str_or("gfx/msaa", if julia { "8" } else { MSAA_VALUES[LOW_MSAA] });
        d.msaa = MSAA_VALUES.iter().position(|v| *v == sm).unwrap_or(0);
        d.segnames = d.store.flag("hud/segnames", true);
        d.show_fps = d.store.flag("hud/showfps", false);
        d.head_tracker = d.store.flag("hud/headtracker", false);
        d.head_sens = (d.store.int_or("hud/headsens", 100) as i32).clamp(50, 200);
        let old_file = d.store.get("gfx/preset").is_none() && d.store.get("gfx/res").is_some();
        let md = d.store.str_or("hud/mirrordetail", if julia || old_file { "full" } else { MIRROR_DETAIL[LOW_MIRROR] });
        d.mirror_detail = MIRROR_DETAIL.iter().position(|v| *v == md).unwrap_or(0);
        d.gfx_preset = match d.store.get("gfx/preset") {
            Some("low") => { d.gfx_low(w); 0 }
            Some(_) => 1,
            None => if !julia && d.gfx_is_low(w) { 0 } else { 1 },
        };
        for (i, (k, _)) in HUD_FLAGS.iter().enumerate() {
            d.hud[i] = d.store.flag(k, true);
        }
        d.spect = d.store.flag("scene/spectators", false);
        d.net_host = d.store.str_or("net/host", "");
        d.net_port = clamp(d.store.int_or("net/port", NET_PORT_DEFAULT), 1024, 65534);
        d.net_mode = clamp(d.store.int_or("net/mode", 0), 0, 2) as usize;
        d.carset_apply(w);
        d.mode_changed(w, true);
        d.xp_follow(w);
        d.ai_pct = w.ai_pct_preset.clamp(30, 200);
        d
    }

    fn carset_apply(&mut self, w: &World) {
        let cs = self.car_set(w);
        let n = if cs == "55" { 8 } else { 6 };
        let prev = self.ai_set.clone();
        match &prev {
            None => {
                self.ai_counts.insert("67".into(), self.ai);
            }
            Some(p) if *p != cs => {
                self.ai_counts.insert(p.clone(), self.ai);
            }
            _ => {}
        }
        self.ai_max = n;
        self.ai = self.ai.min(n);
        if prev.as_deref() != Some(cs.as_str()) {
            let v = if cs == "55" {
                match if self.ai55_own { self.ai_counts.get("55").copied() } else { None } {
                    Some(v) => v,
                    None => {
                        if self.ai55_own { self.store.int_or("session/ai55", 8) } else { 8 }
                    }
                }
            } else {
                self.ai_counts.get("67").copied().unwrap_or(self.ai)
            };
            self.ai = clamp(v, 0, n);
        }
        self.ai_set = Some(cs);
    }

    pub fn set_car_set(&mut self, w: &World, cs: &str) {
        let cs = if w.has55 && cs == "55" { "55" } else { "67" };
        if cs == self.carset {
            return;
        }
        self.carset = cs.into();
        self.store.set("car/set", self.car_set(w));
        self.fill_player(w);
        self.carset_apply(w);
        self.player_changed(w);
    }

    pub fn couch_seats(&self) -> usize {
        self.plan.as_ref().map_or(0, |p| if p.local.len() >= 2 { p.local.len() } else { 0 })
    }
    pub fn seat_name(&self, k: usize) -> String {
        self.plan.as_ref().and_then(|p| p.local.get(k)).map(|s| s.name.trim().to_string()).unwrap_or_default()
    }
    pub fn set_player_name(&mut self, k: usize, text: &str) {
        let text: String = text.chars().filter(|c| !c.is_control()).take(40).collect();
        self.edit_player(k, |name, _| *name = text.clone());
    }

    pub fn set_player_colour(&mut self, k: usize, c: usize) {
        let Some(key) = iq_sgwplay::seats::PLAYER_COLOURS.get(c).map(|x| x.0) else { return };
        if let Some(p) = self.plan.as_mut() {
            p.kept.insert(k);
        }
        self.edit_player(k, |_, colour| *colour = key.to_string());
    }

    pub fn pick_player_colour(&mut self, k: usize, c: usize) {
        let Some(key) = iq_sgwplay::seats::PLAYER_COLOURS.get(c).map(|x| x.0) else { return };
        let players = self.plan.as_ref().map(|p| p.players()).unwrap_or_default();
        if k >= players.len() || players.iter().enumerate().any(|(i, p)| i != k && p.2 == key) {
            return;
        }
        if let Some(p) = self.plan.as_mut() {
            p.kept.insert(k);
            p.picked.insert(k);
        }
        self.edit_player(k, |_, colour| *colour = key.to_string());
    }

    pub fn remember_colours(&self) {
        let Some(p) = self.plan.as_ref() else { return };
        let players = p.players();
        for k in &p.picked {
            if let Some((_, name, colour)) = players.get(*k).filter(|x| !x.1.trim().is_empty()) {
                iq_sgwplay::me::remember_colour(name, colour);
            }
        }
    }

    pub fn colour_rows(&self) -> Vec<(String, String, Option<usize>)> {
        let key = |n: &str| n.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
        let players = self.plan.as_ref().map(|p| p.players()).unwrap_or_default();
        let mut rows: Vec<(String, String, Option<usize>)> = players.iter().enumerate().filter(|(_, p)| !p.1.trim().is_empty())
            .map(|(k, p)| (p.1.trim().to_string(), p.2.clone(), Some(k))).collect();
        for (n, c) in iq_sgwplay::me::colours() {
            if !rows.iter().any(|r| key(&r.0) == key(&n)) {
                rows.push((n, c, None));
            }
        }
        rows
    }

    pub fn colour_row_states(&self, row: usize) -> Vec<i32> {
        self.colour_rows().get(row).map_or(vec![], |r| self.states_of_row(r))
    }

    pub fn states_of_row(&self, row: &(String, String, Option<usize>)) -> Vec<i32> {
        match row {
            (_, _, Some(k)) => self.player_colour_states(*k),
            (_, c, None) => iq_sgwplay::seats::PLAYER_COLOURS.iter().map(|p| (p.0 == c) as i32).collect(),
        }
    }

    pub fn set_row_colour(&mut self, row: usize, c: usize) {
        let Some((name, _, here)) = self.colour_rows().get(row).cloned() else { return };
        let Some(key) = iq_sgwplay::seats::PLAYER_COLOURS.get(c).map(|x| x.0) else { return };
        if let Some(k) = here {
            if self.player_colour_states(k).get(c) == Some(&2) {
                return;
            }
            self.pick_player_colour(k, c);
        }
        iq_sgwplay::me::remember_colour(&name, key);
    }

    pub fn forget_row_colour(&mut self, row: usize) {
        if let Some((name, _, here)) = self.colour_rows().get(row).cloned() {
            iq_sgwplay::me::forget_colour(&name);
            if let (Some(k), Some(p)) = (here, self.plan.as_mut()) {
                p.picked.remove(&k);
            }
        }
    }

    pub fn player_colour_states(&self, k: usize) -> Vec<i32> {
        let players = self.plan.as_ref().map(|p| p.players()).unwrap_or_default();
        iq_sgwplay::seats::PLAYER_COLOURS.iter().map(|c| {
            if players.get(k).is_some_and(|p| p.2 == c.0) { 1 } else if players.iter().any(|p| p.2 == c.0) { 2 } else { 0 }
        }).collect()
    }

    pub fn letter_key(&mut self, key: &str) {
        use iq_pad::letters::{CHARS, RUB_OUT, SHIFT, SPACE};
        let Some(p) = self.plan.as_ref() else { return };
        let k = p.letters_for;
        let Some(cur) = p.players().get(k).map(|x| x.1.clone()) else { return };
        let i = match key {
            "rub out" | "rubout" => RUB_OUT,
            "space" => SPACE,
            "shift" => SHIFT,
            l => match l.chars().next().and_then(|c| CHARS.iter().position(|k| *k == c.to_ascii_uppercase())) {
                Some(i) => i,
                None => return,
            },
        };
        let mut b = p.letter_board.clone().filter(|b| b.text() == cur).unwrap_or_else(|| iq_pad::letters::LetterBoard::new(&cur));
        b.click(i);
        let next = b.text();
        self.set_player_name(k, &next);
        if let Some(p) = self.plan.as_mut() {
            p.letter_board = Some(b);
        }
    }

    pub fn letter_rows(&self) -> Vec<Vec<(String, String)>> {
        let cur = self.plan.as_ref().and_then(|p| p.players().get(p.letters_for).map(|x| x.1.clone())).unwrap_or_default();
        let b = self.plan.as_ref().and_then(|p| p.letter_board.clone()).filter(|b| b.text() == cur).unwrap_or_else(|| iq_pad::letters::LetterBoard::new(&cur));
        use iq_pad::letters::{RUB_OUT, SHIFT, SPACE};
        let key = |i: usize| (letter_key_id(i), b.label(i));
        vec![
            (0..13).map(key).collect(),
            (13..26).chain([SPACE, RUB_OUT]).map(key).collect(),
            (30..40).chain(26..30).chain([SHIFT]).map(key).collect(),
        ]
    }

    pub fn set_letters_for(&mut self, k: usize) {
        if let Some(p) = self.plan.as_mut() {
            p.letters_for = k;
        }
    }

    fn edit_player(&mut self, k: usize, f: impl FnOnce(&mut String, &mut String)) {
        let Some(raw) = self.plan.as_ref().map(|p| p.raw.clone()) else { return };
        let Ok(mut plan) = iq_sgwplay::seats::Plan::from_json(&raw) else { return };
        if plan.mode == "join" {
            if k == 0 {
                f(&mut plan.name, &mut plan.colour);
            } else if let Some(e) = plan.extra.get_mut(k - 1) {
                f(&mut e.name, &mut e.colour);
            } else {
                return;
            }
        } else {
            let Some(idx) = plan.here().get(k).map(|s| s.index) else { return };
            let Some(s) = plan.seats.iter_mut().find(|s| s.index == idx && s.kind == "here") else { return };
            f(&mut s.name, &mut s.colour);
        }
        let (net_pw, net_host) = (self.net_pw.clone(), self.net_host.clone());
        self.apply_plan(&plan.to_json());
        self.net_pw = net_pw;
        self.net_host = net_host;
    }

    pub fn player_blocker(&self) -> Option<String> {
        let p = self.plan.as_ref()?;
        if p.problems.is_empty() { None } else { Some(p.problems.join(" ")) }
    }
    pub fn seat_car(&self, w: &World, k: usize) -> String {
        if k == 0 { return self.player.clone(); }
        let cars = self.cars(w);
        self.seat_cars.get(k - 1).filter(|c| cars.iter().any(|x| &x.1 == *c)).cloned().unwrap_or_else(|| self.player.clone())
    }
    pub fn set_seat_car(&mut self, w: &World, k: usize, key: &str) {
        if k == 0 { return self.set_player(w, key); }
        if !self.cars(w).iter().any(|c| c.1 == key) { return; }
        if self.seat_cars.len() < k { self.seat_cars.resize(k, String::new()); }
        self.seat_cars[k - 1] = key.into();
    }

    pub fn set_player(&mut self, w: &World, key: &str) {
        if self.player == key || !self.cars(w).iter().any(|c| c.1 == key) {
            return;
        }
        self.player = key.into();
        self.player_changed(w);
    }
    pub fn take_room_car(&mut self, w: &World, key: &str) {
        if self.player == key || !self.cars(w).iter().any(|c| c.1 == key) {
            return;
        }
        self.player = key.into();
        self.reload_setups(w, None, 0, false);
        self.xp_follow(w);
    }
    fn player_changed(&mut self, w: &World) {
        let k = self.player_key(w);
        let p = self.player.clone();
        self.store.set(&k, p);
        self.reload_setups(w, None, 0, false);
        self.xp_follow(w);
    }

    pub fn set_track(&mut self, w: &World, i: usize) {
        let i = i.min(TRACK_MAX);
        if i == self.track {
            return;
        }
        self.track = i;
        self.ai_pct = w.ai_pct_preset.clamp(30, 200);
        self.reload_setups(w, None, 0, false);
        self.xp_follow(w);
    }

    fn mode_changed(&mut self, w: &World, init: bool) {
        if self.mode == 1 {
            if self.track == 1 {
                if init { self.track = 0 } else { self.set_track(w, 0) }
            }
            if self.ai == 0 {
                self.ai = self.ai_max;
            }
        }
    }
    pub fn set_mode(&mut self, w: &World, i: usize) {
        let i = i.min(1);
        if i != self.mode {
            self.mode = i;
            self.mode_changed(w, false);
        }
    }

    pub fn set_tyre(&mut self, w: &World, t: &str) {
        let t = if is_period_tyre(t) { "crossply" } else { "radial" };
        if t == self.tyre {
            return;
        }
        self.tyre = t.into();
        self.store.set("car/tyre", t);
        let cur = self.setup_key.clone().unwrap_or_else(|| "default".into());
        if self.crossply_on(w) {
            self.reload_setups(w, None, 0, false);
            if cur == "default" {
                if let Some(k) = self.xp_key(w) {
                    self.reload_setups(w, Some(&k), 0, false);
                }
            }
        } else if cur == "default" || Some(&cur) == self.xp_auto_key.as_ref() {
            self.reload_setups(w, Some("default"), 0, false);
        }
        self.xp_auto_key = if self.crossply_on(w) && cur == "default" { self.setup_key.clone() } else { None };
    }

    pub fn setup_keys(&self, w: &World) -> Vec<String> {
        let mut v = self.setup_list(w);
        if let Some(k) = &self.setup_key {
            if !v.contains(k) {
                v.push(k.clone());
            }
        }
        v
    }
    fn setup_list(&self, w: &World) -> Vec<String> {
        let car = self.player_or_lotus();
        let mut v = vec!["default".to_string()];
        if car == "lotus" {
            v.push("ww103".into());
        }
        let mut saved: Vec<&SavedSetup> = w.saved.iter().filter(|s| s.car.as_deref().map_or(true, |c| c == car)).collect();
        let tk = self.track_key();
        saved.sort_by_key(|s| s.name.to_lowercase());
        let _ = tk;
        for s in saved {
            v.push(format!("saved:{}", s.name));
        }
        for p in w.classic_for(&car) {
            v.push(format!("classic:{p}"));
        }
        v
    }
    fn xp_key(&self, w: &World) -> Option<String> {
        w.crossply_setup_for(&self.player_or_lotus(), self.track_key()).map(|p| format!("classic:{p}"))
    }
    fn reload_setups(&mut self, w: &World, select: Option<&str>, fallback: i64, init: bool) {
        let mut cur = select.map(|s| s.to_string()).or_else(|| self.setup_key.clone());
        let was_classic = cur.as_deref().is_some_and(|c| c.starts_with("classic:"));
        if let Some(c) = &cur {
            if c != "default" && c != "ww103" && !c.starts_with("saved:") && !c.starts_with("classic:") {
                cur = Some(format!("saved:{c}"));
            }
        }
        let list = self.setup_list(w);
        let mut pick = cur.clone().filter(|c| list.contains(c));
        if pick.is_none() && self.crossply_on_at(w, init) {
            if let Some(xk) = self.xp_key(w) {
                pick = Some(xk);
            }
        }
        let key = pick.unwrap_or_else(|| if fallback == 1 && list.iter().any(|k| k == "ww103") { "ww103".into() } else { "default".into() });
        self.setup_key = Some(key.clone());
        if (select.is_some() || was_classic) && Some(&key) != self.setup_shown.as_ref() {
            self.remember_setup(w);
        }
        self.setup_shown = Some(key);
    }
    fn xp_follow(&mut self, w: &World) {
        if !self.crossply_on(w) {
            return;
        }
        let cur = self.setup_key.clone().unwrap_or_else(|| "default".into());
        if cur != "default" && Some(&cur) != self.xp_auto_key.as_ref() {
            return;
        }
        if let Some(k) = self.xp_key(w) {
            self.reload_setups(w, Some(&k), 0, false);
            self.xp_auto_key = Some(k);
        }
    }
    fn remember_setup(&mut self, w: &World) {
        let key = self.setup_key.clone().unwrap_or_default();
        self.store.set("car/setup_choice", &key);
        let base = self.setup_choice(w).0;
        self.store.set("car/setup", if base == "ww103" { 1 } else { 0 });
    }
    pub fn select_setup(&mut self, w: &World, key: &str) {
        self.reload_setups(w, Some(key), 0, false);
    }
    pub fn set_setup(&mut self, w: &World, key: &str) {
        if !self.setup_list(w).iter().any(|k| k == key) || self.setup_key.as_deref() == Some(key) {
            return;
        }
        self.setup_key = Some(key.into());
        self.remember_setup(w);
        self.setup_shown = Some(key.into());
    }
    pub fn setup_choice(&self, w: &World) -> (String, Option<String>) {
        let key = self.setup_key.clone().unwrap_or_else(|| "default".into());
        if let Some(p) = key.strip_prefix("classic:") {
            return ("default".into(), w.import_garage(p, self.crossply_on(w)));
        }
        if let Some(n) = key.strip_prefix("saved:") {
            return match w.saved.iter().find(|s| s.name == n) {
                Some(s) => (s.base.clone(), Some(s.path.clone())),
                None => ("default".into(), None),
            };
        }
        (key, None)
    }

    pub fn set_wet(&mut self, i: usize) {
        self.wet = i.min(1);
        self.store.set("session/wetness", if self.wet == 0 { "1" } else { "4" });
    }
    pub fn set_ai_style(&mut self, s: &str) {
        let s = if s == "line" || s == "simple" { "line" } else { "racecraft" };
        if s != self.ai_style {
            self.ai_style = s.into();
            self.store.set("session/ai_style", s);
        }
    }
    pub fn set_aggr(&mut self, v: f64) {
        let v = (v.clamp(0.0, 1.0) * 100.0).round() / 100.0;
        if v != self.aggr {
            self.aggr = v;
            self.store.set("session/ai_aggression", v);
        }
    }
    pub fn set_inclim(&mut self, v: i64) {
        let v = clamp(v, 0, 99);
        if v != self.inclim {
            self.inclim = v;
            self.store.set("session/inc_limit", v);
        }
    }
    pub fn set_pit_repairs(&mut self, i: usize) {
        self.pit_repairs = i.min(1);
        self.store.set("session/pit_repairs", self.pit_repairs_word());
    }
    pub fn pit_repairs_word(&self) -> &'static str { if self.pit_repairs == 1 { "quick" } else { "realistic" } }
    pub fn set_incmax(&mut self, v: i64) {
        let v = clamp(v, 0, 199);
        if v != self.incmax {
            self.incmax = v;
            self.store.set("session/inc_max", v);
        }
    }
    pub fn set_fuel(&mut self, i: usize) {
        let i = i.min(1);
        if i != self.fuel {
            self.fuel = i;
            self.store.set("car/fuel", i);
        }
    }
    pub fn set_pref(&mut self, key: &str, on: bool) {
        match key {
            "telemetry" => self.telemetry = on,
            "mute" => self.mute = on,
            "noffb" => self.noffb = on,
            "drivelog" => self.drivelog = on,
            "replay" => self.replay = on,
            "d2" => self.d2 = on,
            _ => return,
        }
        self.store.set_flag(&format!("pref/{key}"), on);
    }
    pub fn set_ai(&mut self, v: i64) {
        self.ai = clamp(v, 0, self.ai_max);
    }
    pub fn set_laps(&mut self, v: i64) {
        self.laps = clamp(v, 1, 99);
    }
    pub fn set_ai_pct(&mut self, v: i64) {
        self.ai_pct = clamp(v, 30, 200);
    }
    pub fn set_net_mode(&mut self, i: usize) {
        self.net_mode = i.min(2);
    }
    pub fn set_net_port(&mut self, v: i64) {
        self.net_port = clamp(v, 1024, 65534);
    }

    pub fn apply_host_race(&mut self, w: &World, text: &str) {
        use racer_net::settings as rs;
        let st = rs::parse(text);
        if st.is_empty() { return; }
        if let Some(cs) = rs::get(&st, "--set") { self.set_car_set(w, cs); }
        if let Some(i) = rs::get(&st, "--track").and_then(|t| crate::launch::RUST_TRACKS.iter().position(|x| *x == Some(t))) { self.set_track(w, i); }
        self.mode = if rs::get(&st, "--mode") == Some("practice") { 0 } else { 1 };
        let num = |k: &str| rs::get(&st, k).and_then(|v| v.trim().parse::<f64>().ok());
        if let Some(v) = num("--laps") { self.laps = clamp(v as i64, 1, 99); }
        if let Some(v) = num("--ai") { self.ai = v.max(0.0) as i64; self.ai_max = self.ai_max.max(self.ai); }
        if let Some(v) = num("--ai-pct") { self.ai_pct = clamp(v as i64, 30, 200); }
        self.qual = rs::has(&st, "--qual");
        self.wet = if rs::has(&st, "--wet") { 1 } else { 0 };
        self.ai_style = if matches!(rs::get(&st, "--ai-style"), Some("line") | Some("simple")) { "line" } else { "racecraft" }.into();
        if let Some(v) = num("--ai-aggr") { self.aggr = v.clamp(0.0, 1.0); }
        if let Some(v) = num("--inc-limit") { self.inclim = clamp(v as i64, 0, 99); }
        if let Some(v) = num("--inc-max") { self.incmax = clamp(v as i64, 0, 199); }
        self.pit_repairs = if rs::get(&st, "--pit-repairs") == Some("quick") { 1 } else { 0 };
        if rs::get(&st, "--set") == Some("55") { self.set_tyre(w, if rs::get(&st, "--tyre").map_or(true, |t| !is_period_tyre(t)) { "radial" } else { "crossply" }); }
        self.host_race = Some(st);
    }

    pub fn computer_cars(&self, w: &World) -> i64 {
        if crate::launch::RUST_TRACKS.get(self.track).copied().flatten() == Some("skidpad") { 0 } else { self.ai.clamp(0, if self.car_set(w) == "55" { 8 } else { 6 }) }
    }

    pub fn net_summary(&self, w: &World) -> String {
        let names: Vec<String> = self.plan.as_ref().map(|p| p.seat_names.clone()).unwrap_or_default();
        let and = |v: &[String]| -> String { match v.len() { 0 => String::new(), 1 => v[0].clone(), n => format!("{} and {}", v[..n - 1].join(", "), v[n - 1]) } };
        match self.net_mode {
            1 => {
                let humans = (names.len() as i64).max(self.stalls).max(2);
                let mut others: Vec<String> = names.iter().skip(1).filter(|n| !n.trim().is_empty()).cloned().collect();
                if (others.len() as i64) < humans - 1 { let k = humans - 1 - others.len() as i64; others.push(if k == 1 { "one more".into() } else { format!("{k} more") }); }
                let mut who = vec!["you".to_string()]; who.extend(others);
                format!("Network race hosted by you: {humans} human drivers ({}) + {} computer cars. Your track and race settings go to every driver who joins. {}", and(&who), self.computer_cars(w), self.waiting_room_text())
            }
            2 => match &self.host_race {
                Some(st) => {
                    use racer_net::settings as rs;
                    let host = rs::get(st, "--host-name").filter(|n| !n.trim().is_empty()).unwrap_or("the host").to_string();
                    let humans = rs::get(st, "--humans").and_then(|v| v.parse::<i64>().ok()).unwrap_or(2).max(2);
                    let ai = rs::get(st, "--ai").and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
                    let mut who = vec!["you".to_string(), host.clone()];
                    if humans > 2 { who.push(if humans == 3 { "one more".into() } else { format!("{} more", humans - 2) }); }
                    format!("Network race hosted by {host}: {humans} human drivers ({}) + {ai} computer cars. The host sets the track and the race (shown greyed); your car, setup and gearbox are your own.", and(&who))
                }
                None => match &self.host_refusal {
                    Some(why) => format!("Network race hosted at {}. The host refused this computer: {why}", self.net_host.trim()),
                    None => format!("Network race hosted at {}. Waiting for the host's track and race settings: they show here as soon as the host's Sim Racing is open, and Start works then. Your car, setup and gearbox are your own.", self.net_host.trim()),
                },
            },
            _ => self.info.clone(),
        }
    }

    pub fn remote_drivers(&self) -> usize {
        let here = self.plan.as_ref().map_or(1, |p| p.local.len().max(1)) as i64;
        (self.stalls.max(2) - here).max(1) as usize
    }

    pub fn remote_places(&self) -> usize {
        let here = self.plan.as_ref().map_or(1, |p| p.local.len().max(1));
        self.remote_drivers().min(racer_net::AI_ID0 as usize - 1 - here.min(racer_net::AI_ID0 as usize - 2))
    }

    pub fn joiners_ready(&self) -> (Vec<String>, Vec<String>) {
        let nm = |j: &racer_net::LobbyJoiner| if j.name.trim().is_empty() { format!("a driver at {}", j.ip) } else { j.name.trim().to_string() };
        (self.joiners.iter().filter(|j| j.ready).map(nm).collect(), self.joiners.iter().filter(|j| !j.ready).map(nm).collect())
    }

    pub fn waiting_room_text(&self) -> String {
        let (ready, idle) = self.joiners_ready();
        let want = self.remote_drivers();
        let mut t = String::new();
        if ready.is_empty() && idle.is_empty() { t += "Nobody has joined yet."; }
        if !ready.is_empty() { t += &format!("Ready to race: {}.", ready.join(", ")); }
        if !idle.is_empty() { if !t.is_empty() { t += " "; } t += &format!("Joined, not started yet: {}.", idle.join(", ")); }
        let n = ready.len() + idle.len();
        if n < want { t += &format!(" Waiting for {} more driver{} to join.", want - n, if want - n == 1 { "" } else { "s" }); }
        t
    }

    pub fn race_settings(&self, w: &World) -> racer_net::settings::Settings {
        use racer_net::settings as rs;
        let mut st = rs::Settings::new();
        let Some(track) = crate::launch::RUST_TRACKS.get(self.track.min(TRACK_MAX)).copied().flatten() else { return st };
        let skidpad = track == "skidpad";
        let set55 = self.car_set(w) == "55";
        rs::set(&mut st, "--track", Some(track));
        rs::set(&mut st, "--laps", Some(&self.laps.max(1).to_string()));
        rs::set(&mut st, "--ai", Some(&if skidpad { 0 } else { self.ai.clamp(0, if set55 { 8 } else { 6 }) }.to_string()));
        if set55 { rs::set(&mut st, "--set", Some("55")); rs::set(&mut st, "--tyre", Some(if self.crossply_on(w) { "crossply" } else { "radial" })); }
        let race = self.mode == 1 && !skidpad;
        rs::set(&mut st, "--mode", Some(if race { "race" } else { "practice" }));
        if race && self.qual { rs::set(&mut st, "--qual", None); }
        rs::set(&mut st, "--ai-pct", Some(&self.ai_pct.to_string()));
        if self.wet != 0 && w.radial && !skidpad { rs::set(&mut st, "--wet", Some("4")); }
        rs::set(&mut st, "--ai-style", Some(if self.ai_style == "racecraft" { "full" } else { "simple" }));
        if self.ai_style == "racecraft" { rs::set(&mut st, "--ai-aggr", Some(&format!("{:.2}", self.aggr))); }
        rs::set(&mut st, "--inc-limit", Some(&self.inclim.to_string()));
        rs::set(&mut st, "--inc-max", Some(&self.incmax.to_string()));
        rs::set(&mut st, "--pit-repairs", Some(self.pit_repairs_word()));
        if let Some(n) = self.plan.as_ref().and_then(|p| p.name.clone()).filter(|n| !n.trim().is_empty()) { rs::set(&mut st, "--host-name", Some(&n)); }
        rs::set(&mut st, "--humans", Some(&self.stalls.max(2).to_string()));
        st
    }

    pub fn apply_plan(&mut self, raw: &str) {
        if raw.is_empty() {
            return;
        }
        let Ok(plan) = serde_json::from_str::<serde_json::Value>(raw) else { return };
        let Some(obj) = plan.as_object() else { return };
        let kept = self.plan.as_ref().map(|p| p.kept.clone()).unwrap_or_default();
        let (own, mut colour_notes) = own_colours(raw, &kept, &iq_sgwplay::me::colour_of).unwrap_or_default();
        let raw = if own.is_empty() { raw } else { own.as_str() };
        if !matches!(obj.get("game").and_then(|g| g.as_str()).unwrap_or("juliaracer"), "juliaracer" | "racer") {
            return;
        }
        let name = obj.get("name").and_then(|n| n.as_str()).filter(|n| !n.is_empty()).map(|n| n.to_string());
        let seat_names: Vec<String> = {
            let mut v: Vec<(i64, String)> = obj.get("seats").and_then(|s| s.as_array()).map(|a| a.iter().enumerate().filter(|(_, x)| matches!(x.get("kind").and_then(|k| k.as_str()), Some("here") | Some("net")))
                .map(|(i, x)| (x.get("index").and_then(|n| n.as_i64()).unwrap_or(i as i64), x.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string())).collect()).unwrap_or_default();
            v.sort_by_key(|e| e.0);
            v.into_iter().map(|e| e.1).collect()
        };
        let parsed = iq_sgwplay::seats::Plan::from_json(raw).ok();
        let rules = name_rules();
        let problems = parsed.as_ref().map(|p| colour_words_for_start(p, &rules)).unwrap_or_default();
        let (you_name, you_colour) = parsed.as_ref().map(|p| if p.mode == "join" { (p.name.clone(), p.colour.clone()) } else {
            p.main_seat().map(|s| (s.name.clone(), s.colour.clone())).unwrap_or_default() }).unwrap_or_default();
        let seat_colours: Vec<String> = {
            let mut v: Vec<(i64, String)> = parsed.as_ref().map(|p| p.seats.iter().enumerate().filter(|(_, s)| s.kind == "here" || s.kind == "net").map(|(i, s)| (if s.index >= 0 { s.index } else { i as i64 }, s.colour.clone())).collect()).unwrap_or_default();
            v.sort_by_key(|e| e.0);
            v.into_iter().map(|e| e.1).collect()
        };
        let local: Vec<LocalSeat> = parsed.map(|p| {
            if p.share_screen { return vec![]; }
            let mut v: Vec<LocalSeat> = p.here().into_iter().chain(if p.mode == "join" { p.extra.iter().collect() } else { vec![] })
                .map(|s| LocalSeat { index: s.index, name: s.name.clone(), monitor: s.screen, device: s.device.clone(), sound: s.sound.clone(), colour: s.colour.clone() }).collect();
            v.sort_by_key(|s| s.index);
            v
        }).unwrap_or_default();
        let name = name.or_else(|| Some(you_name.clone()).filter(|n| !n.trim().is_empty()));
        let ask = !problems.is_empty() || self.plan.as_ref().is_some_and(|p| p.ask);
        let letters_for = self.plan.as_ref().map_or(0, |p| p.letters_for);
        let letter_board = self.plan.as_ref().and_then(|p| p.letter_board.clone());
        let picked = self.plan.as_ref().map(|p| p.picked.clone()).unwrap_or_default();
        if let Some(old) = self.plan.as_ref() {
            let (before, now) = (old.players(), iq_sgwplay::seats::Plan::from_json(raw).map(|p| iq_sgwplay::seats::players_here(&p, &rules)).unwrap_or_default());
            for (k, n) in colour_notes.iter_mut().enumerate() {
                if n.is_empty() && !kept.contains(&k) && before.get(k).zip(now.get(k)).is_some_and(|(b, c)| b.2 == c.2 && b.1 == c.1) {
                    *n = old.colour_notes.get(k).cloned().unwrap_or_default();
                }
            }
        }
        self.plan = Some(Plan { name, seat_names, local, seat_colours, you_name, you_colour, problems, raw: raw.to_string(), ask, letters_for, letter_board, colour_notes, kept, picked });
        let mode = obj.get("mode").and_then(|m| m.as_str()).unwrap_or("local");
        let port_of = |v: Option<&serde_json::Value>| -> i64 {
            match v {
                Some(serde_json::Value::Number(n)) => n.as_i64().filter(|p| *p != 0).unwrap_or(NET_PORT_DEFAULT),
                Some(serde_json::Value::String(s)) => s.trim().parse().ok().filter(|p: &i64| *p != 0).unwrap_or(NET_PORT_DEFAULT),
                _ => NET_PORT_DEFAULT,
            }
        };
        let humans = obj
            .get("seats")
            .and_then(|s| s.as_array())
            .map_or(0, |a| a.iter().filter(|x| matches!(x.get("kind").and_then(|k| k.as_str()), Some("here") | Some("net"))).count() as i64);
        let what;
        if mode == "host" {
            self.net_mode = 1;
            self.net_port = clamp(port_of(obj.get("port")), 1024, 65534);
            self.stalls = humans.max(2);
            what = format!("You host this race for {} drivers. Choose the track and race settings, then start.", self.stalls);
        } else if mode == "join" {
            let addr = obj.get("address").map(|a| a.as_str().map_or(a.to_string(), |s| s.to_string())).unwrap_or_default();
            let addr = addr.trim();
            let (host, port) = match addr.rsplit_once(':') {
                Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => (h.to_string(), p.parse::<i64>().unwrap_or(NET_PORT_DEFAULT)),
                _ => (addr.to_string(), port_of(obj.get("port"))),
            };
            self.net_mode = 2;
            self.net_watch = obj.get("watch_only").and_then(|w| w.as_bool()).unwrap_or(false);
            what = if self.net_watch { format!("You watch the race hosted at {host}.") } else { format!("You join the race hosted at {host}.") };
            self.net_host = host;
            self.net_port = clamp(port, 1024, 65534);
        } else {
            self.net_mode = 0;
            let here: Vec<String> = self.plan.as_ref().map(|p| p.seat_names.iter().filter(|n| !n.trim().is_empty()).cloned().collect()).unwrap_or_default();
            what = if here.len() >= 2 {
                format!("{} players at this computer ({}), each with a window and a controller.", here.len(), here.join(" and "))
            } else { "Just us, here: a race on this computer.".into() };
        }
        if mode == "host" || mode == "join" {
            self.net_pw = obj.get("password").map(|p| p.as_str().map_or(p.to_string(), |s| s.to_string())).unwrap_or_default();
        }
        self.locked = true;
        self.info = format!("Set by the Serious Games Week lobby. {what}");
    }
}

impl Drive {
    pub fn ai55_own_on(&self) -> bool {
        self.ai55_own
    }
    pub fn ai_count_67(&self) -> i64 {
        self.ai_counts.get("67").copied().unwrap_or(6)
    }
}

fn colour_words_for_start(plan: &iq_sgwplay::seats::Plan, rules: &iq_sgwplay::seats::Rules) -> Vec<String> {
    let theirs = iq_sgwplay::seats::colour_problems(plan, rules, &[]);
    let mut out: Vec<String> = iq_sgwplay::seats::name_problems(plan, rules).into_iter().filter(|p| !theirs.contains(p)).collect();
    let none: Vec<String> = iq_sgwplay::seats::players_here(plan, rules).into_iter().filter(|p| iq_sgwplay::seats::colour_rgb(&p.2).is_none())
        .map(|p| if p.1.trim().is_empty() { p.0 } else { p.1.trim().to_string() }).collect();
    if !none.is_empty() {
        out.push(format!("Choose a colour for {}: a round swatch beside the name (remembered for next time).", none.join(", ")));
    }
    out
}

pub fn own_colours(raw: &str, kept: &std::collections::BTreeSet<usize>, chosen: &dyn Fn(&str) -> String) -> Option<(String, Vec<String>)> {
    use iq_sgwplay::seats::{colour_rgb, colour_words, current_colour, PLAYER_COLOURS};
    let mut plan = iq_sgwplay::seats::Plan::from_json(raw).ok()?;
    let players = iq_sgwplay::seats::players_here(&plan, &name_rules());
    let valid = |c: &str| { let c = current_colour(c.trim()); if colour_rgb(c).is_some() { c.to_string() } else { String::new() } };
    let wants: Vec<String> = players.iter().enumerate().map(|(k, p)| {
        let mine = if kept.contains(&k) { String::new() } else { valid(&chosen(p.1.trim())) };
        if mine.is_empty() { valid(&p.2) } else { mine }
    }).collect();
    let palette: Vec<String> = PLAYER_COLOURS.iter().map(|c| c.0.to_string()).collect();
    let mut got: Vec<Option<String>> = vec![None; players.len()];
    let mut notes = vec![String::new(); players.len()];
    let holds = |got: &Vec<Option<String>>, c: &str| got.iter().position(|g| g.as_deref() == Some(c));
    for k in (0..players.len()).filter(|k| kept.contains(k)) {
        if !wants[k].is_empty() && holds(&got, &wants[k]).is_none() {
            got[k] = Some(wants[k].clone());
        }
    }
    let who = |k: usize| { let n = players[k].1.trim(); if n.is_empty() { players[k].0.clone() } else { n.to_string() } };
    for k in 0..players.len() {
        if got[k].is_some() {
            continue;
        }
        let w = &wants[k];
        if w.is_empty() {
            got[k] = Some(String::new());
            continue;
        }
        match holds(&got, w) {
            None => got[k] = Some(w.clone()),
            Some(j) => {
                let taken: Vec<String> = got.iter().flatten().filter(|c| !c.is_empty()).cloned().collect();
                let free = racer_net::codec::nearest_free_colour(w, &taken, &palette).unwrap_or_default();
                notes[k] = format!("{} is already {}'s, so {} has {}, the nearest free colour. Choose another colour to change it.",
                    colour_words(w), who(j), who(k), if free.is_empty() { "none" } else { colour_words(&free) });
                got[k] = Some(free);
            }
        }
    }
    let mut give = got.into_iter().map(|g| g.unwrap_or_default());
    if plan.mode == "join" {
        plan.colour = give.next().unwrap_or_default();
        for e in plan.extra.iter_mut() {
            e.colour = give.next().unwrap_or_default();
        }
    } else {
        for s in plan.seats.iter_mut().filter(|s| s.kind == "here") {
            s.colour = give.next().unwrap_or_default();
        }
    }
    Some((plan.to_json(), notes))
}
