// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::classic;
use crate::val::{Val, fmt_g, py_eq, py_repr, rnd};

pub type Knobs = BTreeMap<String, Val>;

pub const KNOB_FIELDS: [&str; 22] = [
    "perch", "spring", "packer", "camber", "pressure", "bump", "rebound", "toe_front", "toe_rear", "farb_dia", "farb_arm", "rarb_dia",
    "rarb_arm", "fuel", "brake_bias", "steering_ratio", "final_drive", "gears", "diff_plates", "diff_preload", "diff_drive", "diff_coast",
];
pub const SESSION_KEYS: [&str; 2] = ["default", "ww103"];
pub const ARB_REF: [(f64, i64); 2] = [(0.375, 2), (0.6875, 5)];
const NAME_CARS: [(&str, &[&str]); 7] = [
    ("lotus", &["lotus", "lot"]),
    ("honda", &["honda"]),
    ("brm", &["brm"]),
    ("ferrari", &["ferrari", "ferr"]),
    ("eagle", &["eagle"]),
    ("brabham", &["brabham", "brab"]),
    ("cooper", &["cooper"]),
];
const NAME_TRACKS: [(&str, &[&str]); 6] = [
    ("monza", &["monza", "mza"]),
    ("zandvoort", &["zandvoort", "zandvort", "zand"]),
    ("nurburgring", &["nurburg", "ring"]),
    ("watglen", &["watglen", "glen"]),
    ("spa", &["spa"]),
    ("skidpad", &["skidpad"]),
];
pub fn track_title(t: &str) -> String {
    match t {
        "zandvoort" => "Zandvoort",
        "skidpad" => "Skidpad",
        "nurburgring" => "N\u{fc}rburgring",
        "watglen" => "Watkins Glen",
        "monza" => "Monza",
        "spa" => "Spa",
        "rouen" => "Rouen",
        o => o,
    }
    .to_string()
}

pub struct Solved {
    pub rh: [f64; 4],
    pub camber: [f64; 4],
    pub toe_front: f64,
}

pub trait GarageMath {
    fn solve(&self, k: &Knobs) -> Solved;
    fn solve_rh(&self, k: &Knobs) -> [f64; 4];
    fn arb_rate(&self, axle: usize, dia: f64, arm: &str) -> f64;
    fn gear_speeds_kmh(&self, k: &Knobs) -> Vec<f64>;
}

#[derive(Clone, Debug)]
pub struct GarageData {
    pub params: BTreeMap<String, Val>,
    pub specs: Vec<BTreeMap<String, Val>>,
    pub arb_median: Option<(f64, f64)>,
    pub sessions: BTreeMap<String, Session>,
}
#[derive(Clone, Debug)]
pub struct Session {
    pub knobs: Knobs,
    pub derived: BTreeMap<String, Val>,
    pub source: String,
}

fn load_toml(p: &Path) -> Result<toml::Table, String> {
    let t = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    t.parse::<toml::Table>().map_err(|e| format!("{}: {e}", p.display()))
}

impl GarageData {
    pub fn load(mtk_src: &Path) -> Result<GarageData, String> {
        let cfg = load_toml(&mtk_src.join("garage_lotus49.toml"))?;
        let params = match Val::from_toml(&cfg["params"]) {
            Val::T(t) => t,
            _ => return Err("garage_lotus49.toml: no [params]".into()),
        };
        let specs = cfg["knob"].as_array().ok_or("no [[knob]]")?.iter().map(|k| match Val::from_toml(k) {
            Val::T(t) => t,
            _ => BTreeMap::new(),
        }).collect();
        let arb_median = cfg.get("classic").and_then(|c| c.get("arb_median")).and_then(|a| a.as_array()).map(|a| {
            let f = |v: &toml::Value| v.as_float().or(v.as_integer().map(|i| i as f64)).unwrap_or(0.0);
            (f(&a[0]), f(&a[1]))
        });
        let ss = load_toml(&mtk_src.join("garage_sessions.toml"))?;
        let mut sessions = BTreeMap::new();
        for key in SESSION_KEYS {
            let s = ss.get(key).and_then(|s| s.as_table()).ok_or(format!("garage_sessions.toml: no [{key}]"))?;
            let knobs = match Val::from_toml(&s["knobs"]) {
                Val::T(t) => t,
                _ => return Err("bad knobs".into()),
            };
            let derived = match s.get("derived").map(Val::from_toml) {
                Some(Val::T(t)) => t,
                _ => BTreeMap::new(),
            };
            sessions.insert(key.to_string(), Session { knobs, derived, source: s.get("source").and_then(|x| x.as_str()).unwrap_or("").to_string() });
        }
        Ok(GarageData { params, specs, arb_median, sessions })
    }
    pub fn spec(&self, key: &str) -> &BTreeMap<String, Val> {
        self.specs.iter().find(|k| matches!(k.get("key"), Some(Val::S(s)) if s == key)).unwrap_or_else(|| panic!("no knob {key}"))
    }
    pub fn sf(&self, key: &str, field: &str) -> f64 {
        self.spec(key)[field].f()
    }
    pub fn param(&self, key: &str) -> &Val {
        &self.params[key]
    }
}

pub struct RacerMath {
    pub params: racer_data::garage::GarageParams,
}
impl RacerMath {
    pub fn shipped() -> RacerMath {
        RacerMath { params: racer_data::garage::GarageParams::shipped() }
    }
    fn to_racer(k: &Knobs) -> racer_data::garage::Knobs {
        let arr = |key: &str| -> [f64; 4] {
            let v = k[key].flist();
            [v[0], v[1], v[2], v[3]]
        };
        let ints = |key: &str| -> [i64; 4] {
            let v = k[key].flist();
            [v[0] as i64, v[1] as i64, v[2] as i64, v[3] as i64]
        };
        racer_data::garage::Knobs {
            perch: arr("perch"), spring: arr("spring"), packer: arr("packer"), camber: arr("camber"), pressure: arr("pressure"),
            bump: ints("bump"), rebound: ints("rebound"), toe_front: k["toe_front"].f(), toe_rear: k["toe_rear"].f(),
            farb_dia: k["farb_dia"].f(), farb_arm: k["farb_arm"].text(), rarb_dia: k["rarb_dia"].f(), rarb_arm: k["rarb_arm"].text(),
            fuel: k["fuel"].f(), brake_bias: k["brake_bias"].f(), steering_ratio: k["steering_ratio"].f(), final_drive: k["final_drive"].f(),
            gears: k["gears"].flist(), diff_plates: k["diff_plates"].f() as i64, diff_preload: k["diff_preload"].f(),
            diff_drive: k["diff_drive"].f(), diff_coast: k["diff_coast"].f(),
        }
    }
}
impl GarageMath for RacerMath {
    fn solve(&self, k: &Knobs) -> Solved {
        match racer_data::garage::solve_static(&Self::to_racer(k), &self.params, 0.0) {
            Ok(d) => Solved { rh: d.rh, camber: d.camber, toe_front: d.toe_front },
            Err(_) => Solved { rh: [f64::NAN; 4], camber: [f64::NAN; 4], toe_front: f64::NAN },
        }
    }
    fn solve_rh(&self, k: &Knobs) -> [f64; 4] {
        racer_data::garage::solve_static(&Self::to_racer(k), &self.params, 0.0).map(|d| d.rh).unwrap_or([f64::NAN; 4])
    }
    fn arb_rate(&self, axle: usize, dia: f64, arm: &str) -> f64 {
        racer_data::garage::arb_rate(&self.params, axle, dia, arm).unwrap_or(0.0)
    }
    fn gear_speeds_kmh(&self, k: &Knobs) -> Vec<f64> {
        racer_data::garage::gear_speeds_kmh(&Self::to_racer(k), &self.params)
    }
}

fn val_text(v: &Val) -> String {
    match v {
        Val::S(s) => format!("\"{}\"", s.replace('"', "\\\"")),
        Val::B(b) => if *b { "true".into() } else { "false".into() },
        Val::L(l) => format!("[{}]", l.iter().map(val_text).collect::<Vec<_>>().join(", ")),
        Val::I(i) => i.to_string(),
        Val::F(f) => py_repr(*f),
        Val::T(_) => String::new(),
    }
}

pub fn write_garage_file(path: &Path, k: &Knobs, base: &str, car: Option<&str>, track: Option<&str>, src: Option<&str>) -> std::io::Result<()> {
    if let Some(dir) = path.parent() { std::fs::create_dir_all(dir)?; }
    let mut lines = vec![format!("base = {}", val_text(&Val::S(base.into())))];
    for (key, v) in [("car", car), ("track", track), ("src", src)] {
        if let Some(v) = v.filter(|v| !v.is_empty()) {
            lines.push(format!("{key} = {}", val_text(&Val::S(v.into()))));
        }
    }
    lines.push(String::new());
    lines.push("[knobs]".into());
    for f in KNOB_FIELDS {
        lines.push(format!("{f} = {}", val_text(k.get(f).ok_or_else(|| std::io::Error::other(format!("KeyError: {f}")))?)));
    }
    if let Some(Val::T(g)) = k.get("classic") {
        if !g.is_empty() {
            lines.push(String::new());
            lines.push("[classic]".into());
            for key in ["car", "arb", "rate", "bump", "rebound", "camber", "toe", "raw"] {
                if let Some(v) = g.get(key) {
                    lines.push(format!("{key} = {}", val_text(v)));
                }
            }
        }
    }
    std::fs::write(path, lines.join("\n") + "\n")
}

pub fn read_garage_file(path: &Path, base_knobs: Option<&Knobs>) -> Result<(String, Knobs), String> {
    let t = load_toml(path)?;
    let mut k = base_knobs.cloned().unwrap_or_default();
    if let Some(kn) = t.get("knobs").and_then(|x| x.as_table()) {
        for (key, v) in kn {
            k.insert(key.clone(), Val::from_toml(v));
        }
    }
    if let Some(c) = t.get("classic").filter(|c| c.is_table()) {
        k.insert("classic".into(), Val::from_toml(c));
    }
    Ok((t.get("base").and_then(|b| b.as_str()).unwrap_or("default").to_string(), k))
}

pub fn same_knobs(a: &Knobs, b: &Knobs) -> bool {
    for f in KNOB_FIELDS {
        let (x, y) = (&a[f], &b[f]);
        if let (Val::L(l), Val::L(m)) = (x, y) {
            if l.len() != m.len() || l.iter().zip(m).any(|(p, q)| (p.f() - q.f()).abs() > 1e-6) {
                return false;
            }
        } else if x.is_str() || y.is_str() {
            if x.text() != y.text() {
                return false;
            }
        } else if (x.f() - y.f()).abs() > 1e-6 {
            return false;
        }
    }
    let (ga, gb) = (classic::classic_table(a), classic::classic_table(b));
    if ga.is_some() != gb.is_some() {
        return false;
    }
    if let (Some(ga), Some(gb)) = (ga, gb) {
        for k in ["arb", "rate", "bump", "rebound", "camber", "toe"] {
            if ga.contains_key(k) != gb.contains_key(k) {
                return false;
            }
            if let (Some(p), Some(q)) = (ga.get(k), gb.get(k)) {
                let (p, q) = (p.list(), q.list());
                if p.len() != q.len() || p.iter().zip(q).any(|(x, y)| (x.f() - y.f()).abs() > 1e-6) {
                    return false;
                }
            }
        }
    }
    true
}

pub fn safe_name(name: &str) -> String {
    name.trim().chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '_' }).collect()
}
fn tokens(text: &str) -> Vec<String> {
    text.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect::<String>().split_whitespace().map(|s| s.to_string()).collect()
}
fn hit(toks: &[String], keys: &[&str]) -> bool {
    toks.iter().any(|t| keys.iter().any(|k| t == k || t.starts_with(k)))
}
pub fn track_in_name(text: &str) -> Option<&'static str> {
    let toks = tokens(text);
    NAME_TRACKS.iter().find(|(_, ks)| hit(&toks, ks)).map(|(t, _)| *t)
}
pub fn setup_tags(path: &Path, name: &str) -> (String, Option<String>) {
    let d = load_toml(path).unwrap_or_default();
    let toks = tokens(name);
    let nz = |k: &str| d.get(k).and_then(|v| v.as_str()).filter(|s| !s.is_empty()).map(|s| s.to_string());
    let car = nz("car").unwrap_or_else(|| NAME_CARS.iter().find(|(_, ks)| hit(&toks, ks)).map_or("lotus", |(c, _)| *c).to_string());
    let track = nz("track").or_else(|| NAME_TRACKS.iter().find(|(_, ks)| hit(&toks, ks)).map(|(t, _)| t.to_string()));
    (car, track)
}

pub fn garage_dir() -> PathBuf {
    crate::paths::sim_racing_dir_proc().join("garage")
}

pub fn old_garage_dir() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()).map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    base.join("juliaRacer").join("garage")
}

pub fn named_setups(car: Option<&str>, track: Option<&str>) -> Vec<(String, PathBuf, String)> {
    let mut files: Vec<PathBuf> = vec![];
    for d in [garage_dir(), old_garage_dir()] {
        if let Ok(r) = std::fs::read_dir(&d) {
            for p in r.filter_map(|e| e.ok()).map(|e| e.path()) {
                if !files.iter().any(|q| q.file_name() == p.file_name()) {
                    files.push(p);
                }
            }
        }
    }
    files.retain(|p| p.extension().is_some_and(|e| e == "toml"));
    files.sort_by_key(|p| p.file_name().unwrap().to_string_lossy().to_lowercase());
    let mut out = vec![];
    for fn_ in files {
        let name = fn_.file_stem().unwrap().to_string_lossy().to_string();
        if name.starts_with("current_") {
            continue;
        }
        let Ok((base, _)) = read_garage_file(&fn_, None) else { continue };
        if SESSION_KEYS.contains(&base.as_str()) {
            if car.is_some() || track.is_some() {
                let (c, t) = setup_tags(&fn_, &name);
                if car.is_some_and(|x| c != x) || (track.is_some() && t.as_deref().is_some_and(|t| Some(t) != track)) {
                    continue;
                }
            }
            out.push((name, fn_, base));
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct Choice {
    pub base: String,
    pub named: Option<String>,
    pub name: Option<String>,
}

pub struct Garage {
    pub data: Rc<GarageData>,
    pub math: Rc<dyn GarageMath>,
    pub choice: Choice,
    pub k: Knobs,
    pub use_garage: bool,
    pub car_key: String,
    pub track: Option<String>,
    pub crossply: bool,
    pub status: String,
    classic_src: Option<(String, Option<classic::Decoded>)>,
}

impl Garage {
    pub fn new(data: Rc<GarageData>, math: Rc<dyn GarageMath>, choice: Choice) -> Garage {
        let mut g = Garage { data, math, choice, k: Knobs::new(), use_garage: true, car_key: "lotus".into(), track: None, crossply: false, status: String::new(), classic_src: None };
        g.load_session(true);
        g
    }
    pub fn session(&self) -> &Session {
        &self.data.sessions[&self.choice.base]
    }
    pub fn current_path(&self) -> PathBuf {
        let c = &self.choice;
        garage_dir().join(match &c.name {
            None => format!("current_{}.toml", c.base),
            Some(n) => format!("current_{}@{}.toml", c.base, safe_name(n)),
        })
    }
    pub fn is_modified(&self) -> bool {
        !same_knobs(&self.k, &self.session().knobs)
    }
    pub fn classic_units(&self) -> bool {
        self.crossply && classic::xply_classicunits() && classic::classic_table(&self.k).is_some()
    }
    fn classic_align(&self) -> bool {
        self.classic_units() && classic::classic_table(&self.k).is_some_and(|g| g.contains_key("camber") && g.contains_key("toe"))
    }

    pub fn load_session(&mut self, keep_saved: bool) {
        self.k = self.session().knobs.clone();
        if let Some(named) = &self.choice.named {
            if let Ok((_, k)) = read_garage_file(Path::new(named), Some(&self.k)) {
                self.k = k;
            }
        }
        let p = self.current_path();
        if keep_saved && p.exists() {
            let _ = self.resume(&p);
        }
    }

    fn resume(&mut self, p: &Path) -> Result<(), String> {
        let (base, kw) = read_garage_file(p, Some(&self.k))?;
        let wc = load_toml(p)?;
        let src = wc.get("src").and_then(|s| s.as_str()).filter(|s| !s.is_empty()).map(|s| s.to_string());
        let k_new = self.k.clone();
        if base != self.choice.base {
            return Ok(());
        }
        let named = self.choice.named.clone();
        if std::env::var("JM_GARAGESRC").map_or(false, |v| v == "0") || named.is_none() {
            self.k = kw.clone();
        } else if src.as_ref().is_some_and(|s| Some(s) != named.as_ref() && Path::new(s).exists()) {
            let (_, k_old) = read_garage_file(Path::new(src.as_ref().unwrap()), Some(&self.session().knobs.clone()))?;
            let mut nk = Knobs::new();
            for (k, v) in &self.k {
                let differs = !match (kw.get(k), k_old.get(k)) {
                    (Some(a), Some(b)) => py_eq(a, b),
                    (None, None) => true,
                    _ => false,
                };
                nk.insert(k.clone(), if differs { kw.get(k).cloned().ok_or("KeyError")? } else { v.clone() });
            }
            self.k = nk;
            let (gn, gw, go) = (classic::classic_table(&k_new), classic::classic_table(&kw), classic::classic_table(&k_old));
            if let Some(gn) = gn {
                let mut t = BTreeMap::new();
                for (k, v) in gn {
                    let take = match (gw, go) {
                        (Some(gw), Some(go)) => k != "raw" && gw.contains_key(k) && !opt_eq(gw.get(k), go.get(k)),
                        _ => false,
                    };
                    t.insert(k.clone(), if take { gw.unwrap()[k].clone() } else { v.clone() });
                }
                self.k.insert("classic".into(), Val::T(t));
            }
        } else if src.is_some() || !named.as_deref().unwrap_or("").contains("julia55_") {
            self.k = kw.clone();
        }
        if !wc.contains_key("classic") && classic::classic_table(&self.k).is_some() {
            classic::sync_classic(&self.data, &*self.math, &mut self.k, &k_new);
        }
        Ok(())
    }

    pub fn save_current(&self) -> std::io::Result<()> {
        write_garage_file(&self.current_path(), &self.k, &self.choice.base, None, None, self.choice.named.as_deref())
    }
    pub fn garage_file_for_launch(&self) -> Option<PathBuf> {
        if !self.use_garage || !self.is_modified() {
            return None;
        }
        self.save_current().ok()?;
        Some(self.current_path())
    }

    fn edit(&mut self, sync: bool, f: impl FnOnce(&mut Garage)) {
        let before = if sync && classic::classic_table(&self.k).is_some() { Some(self.k.clone()) } else { None };
        f(self);
        if let Some(b) = before {
            classic::sync_classic(&self.data, &*self.math, &mut self.k, &b);
        }
        let _ = self.save_current();
    }
    fn set_classic(&mut self, key: &str, i: usize, v: f64) {
        let mut v = Val::F(v);
        if let Some(raw) = classic::classic_table(&self.k).and_then(|g| g.get("raw")).map(|r| r.text()) {
            if self.classic_src.as_ref().map(|c| &c.0) != Some(&raw) {
                self.classic_src = Some((raw.clone(), classic::decode_hex(&raw)));
            }
            if let Some(src) = self.classic_src.as_ref().and_then(|c| c.1.as_ref()) {
                if let Some(sv) = src.field(key).and_then(|f| f.get(i).cloned()) {
                    if (v.f() - sv.f()).abs() < 1e-6 {
                        v = sv;
                    }
                }
            }
        }
        self.edit(false, |g| classic::set_classic(&g.data, &*g.math, &mut g.k, key, i, &v));
    }
    pub fn set_corner(&mut self, key: &str, i: usize, v: f64) {
        if self.classic_units() && ["spring", "bump", "rebound"].contains(&key) {
            return self.set_classic(if key == "spring" { "rate" } else { key }, i, v);
        }
        let key = key.to_string();
        self.edit(true, |g| {
            let mut vals = g.k[&key].list().to_vec();
            let is_int = key == "bump" || key == "rebound";
            let mut v2 = if is_int { Val::I(rnd(v) as i64) } else { Val::F(v) };
            let sv = &g.session().knobs[&key].list()[i];
            if !is_int && (v2.f() - sv.f()).abs() < 0.03 {
                v2 = Val::F(sv.f());
            }
            vals[i] = v2;
            g.k.insert(key.clone(), Val::L(vals));
        });
    }
    pub fn set_scalar(&mut self, key: &str, v: f64) {
        if key == "toe_rear" && self.classic_align() {
            return self.set_classic("toe", 1, v);
        }
        let key = key.to_string();
        self.edit(true, |g| {
            g.k.insert(key.clone(), if key == "diff_plates" { Val::I(rnd(v) as i64) } else { Val::F(v) });
        });
    }
    pub fn set_option(&mut self, key: &str, idx: usize) {
        let s = self.data.spec(key).clone();
        if let Some(vals) = s.get("values") {
            if idx >= vals.list().len() {
                return;
            }
        }
        let key = key.to_string();
        self.edit(true, |g| {
            let nv = match s.get("values") {
                Some(v) => Val::F(v.list()[idx].f()),
                None => s["options"].list()[idx].clone(),
            };
            g.k.insert(key.clone(), nv);
        });
    }
    pub fn set_gear(&mut self, n: usize, idx: usize) {
        let vals = self.data.spec(&format!("gear{n}"))["values"].flist();
        if idx >= vals.len() {
            return;
        }
        self.edit(true, |g| {
            let mut gears = g.k["gears"].list().to_vec();
            gears[n - 1] = Val::F(vals[idx]);
            g.k.insert("gears".into(), Val::L(gears));
        });
    }
    pub fn set_display(&mut self, key: &str, i: usize, v: f64, shown: f64) {
        if self.classic_align() {
            return if key == "camber" { self.set_classic("camber", i, v) } else { self.set_classic("toe", 0, v) };
        }
        let key = key.to_string();
        self.edit(true, |g| {
            let dv = v - shown;
            if key == "camber" {
                let mut vals = g.k["camber"].list().to_vec();
                vals[i] = Val::F(vals[i].f() + dv);
                g.k.insert("camber".into(), Val::L(vals));
            } else {
                let t = g.k["toe_front"].f() + dv;
                g.k.insert("toe_front".into(), Val::F(t));
            }
        });
    }
    pub fn reset(&mut self) {
        self.k = self.session().knobs.clone();
        if let Some(named) = self.choice.named.clone() {
            if let Ok((_, k)) = read_garage_file(Path::new(&named), Some(&self.k)) {
                self.k = k;
            }
        }
        let _ = self.save_current();
    }

    pub fn save_named(&mut self, name: &str, unique: bool, car: Option<&str>, track: Option<&str>) -> String {
        let car = car.map(|c| c.to_string()).unwrap_or_else(|| self.car_key.clone());
        let track = track.map(|t| t.to_string()).or_else(|| self.track.clone());
        let mut name = name.to_string();
        if let Some(t) = track.as_deref().filter(|t| !t.is_empty()) {
            if track_in_name(&name).is_none() {
                name = format!("{} - {}", name.trim(), track_title(t));
            }
        }
        let mut stem = safe_name(&name);
        if stem.is_empty() {
            stem = "setup".into();
        }
        let dir = garage_dir();
        let mut fn_ = dir.join(format!("{stem}.toml"));
        if unique {
            let mut n = 2;
            while fn_.exists() {
                if let Ok((b, k)) = read_garage_file(&fn_, None) {
                    let mut merged = self.session().knobs.clone();
                    merged.extend(k);
                    if b == self.choice.base && same_knobs(&merged, &self.k) {
                        break;
                    }
                }
                fn_ = dir.join(format!("{stem} {n}.toml"));
                n += 1;
            }
        }
        let _ = write_garage_file(&fn_, &self.k, &self.choice.base, Some(&car), track.as_deref(), None);
        let name = fn_.file_stem().unwrap().to_string_lossy().to_string();
        let wc = dir.join(format!("current_{}@{}.toml", self.choice.base, safe_name(&name)));
        let _ = std::fs::remove_file(wc);
        self.status = format!("saved {}", fn_.file_name().unwrap().to_string_lossy());
        name
    }

    pub fn export_classic_file(&mut self, fn_: &Path) -> Result<Vec<String>, String> {
        let (g, notes) = classic::export(&self.data, &*self.math, &self.k, self.session(), self.crossply);
        std::fs::write(fn_, classic::encode_kj1(&g)).map_err(|e| e.to_string())?;
        self.status = format!("exported {}", fn_.file_name().unwrap().to_string_lossy());
        Ok(notes)
    }

    pub fn import_classic_file(&mut self, fn_: &Path) -> Result<Vec<String>, String> {
        let raw = std::fs::read(fn_).map_err(|e| e.to_string())?;
        let g = classic::decode_kj1(&raw)?;
        let car = classic::car_of_file(&fn_.to_string_lossy());
        let xp = self.crossply;
        let (k, notes) = classic::translate(&self.data, &*self.math, &g, &self.session().knobs.clone(), xp, if xp { car } else { None }, Some(&raw));
        self.k = k;
        let stem = fn_.file_stem().unwrap().to_string_lossy().to_string();
        let dirname = fn_.parent().and_then(|p| p.file_name()).map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let name = self.save_named(&stem, true, car, track_in_name(&dirname));
        self.status = format!("imported {} as '{}'", fn_.file_name().unwrap().to_string_lossy(), name);
        Ok(notes)
    }
}

fn opt_eq(a: Option<&Val>, b: Option<&Val>) -> bool {
    match (a, b) {
        (Some(x), Some(y)) => py_eq(x, y),
        (None, None) => true,
        _ => false,
    }
}

pub fn g(v: f64) -> String {
    fmt_g(v)
}
