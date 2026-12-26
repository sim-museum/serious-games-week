// SPDX-License-Identifier: MPL-2.0

use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub enum V {
    Nil,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Arr(Vec<V>),
    Dict(Vec<(V, V)>),
    Ctor(String, Vec<V>),
}

impl V {
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            V::Bool(b) => Some(*b),
            V::Int(i) => Some(*i != 0),
            V::Float(f) => Some(*f != 0.0),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            V::Float(f) => Some(*f),
            V::Int(i) => Some(*i as f64),
            V::Bool(b) => Some(*b as i64 as f64),
            _ => None,
        }
    }
    pub fn as_i64(&self) -> Option<i64> {
        self.as_f64().map(|f| f as i64)
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            V::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn dict_get(&self, key: &str) -> Option<&V> {
        match self {
            V::Dict(d) => d.iter().find(|(k, _)| k.as_str() == Some(key)).map(|(_, v)| v),
            _ => None,
        }
    }
}

pub fn write_variant(v: &V) -> String {
    match v {
        V::Nil => "null".into(),
        V::Bool(b) => b.to_string(),
        V::Int(i) => i.to_string(),
        V::Float(f) => write_float(*f),
        V::Str(s) => write_string(s),
        V::Arr(a) => {
            let items: Vec<String> = a.iter().map(write_variant).collect();
            format!("[{}]", items.join(", "))
        }
        V::Dict(d) => {
            if d.is_empty() {
                return "{}".into();
            }
            let mut out = String::from("{\n");
            for (i, (k, val)) in d.iter().enumerate() {
                out.push_str(&write_variant(k));
                out.push_str(": ");
                out.push_str(&write_variant(val));
                out.push_str(if i + 1 < d.len() { ",\n" } else { "\n" });
            }
            out.push('}');
            out
        }
        V::Ctor(name, args) => {
            let items: Vec<String> = args.iter().map(write_variant).collect();
            format!("{name}({})", items.join(", "))
        }
    }
}

fn write_float(f: f64) -> String {
    if f.is_nan() {
        return "nan".into();
    }
    if f.is_infinite() {
        return if f > 0.0 { "inf" } else { "inf_neg" }.into();
    }
    let s = format!("{f}");
    if s.contains('.') || s.contains('e') {
        s
    } else {
        format!("{s}.0")
    }
}

fn write_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

impl<'a> Parser<'a> {
    pub fn new(text: &'a str) -> Parser<'a> {
        Parser { s: text.as_bytes(), i: 0 }
    }
    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }
    fn ws(&mut self) {
        while let Some(c) = self.peek() {
            if c == b' ' || c == b'\t' || c == b'\n' || c == b'\r' {
                self.i += 1;
            } else if c == b';' {
                while let Some(c) = self.peek() {
                    if c == b'\n' {
                        break;
                    }
                    self.i += 1;
                }
            } else {
                break;
            }
        }
    }
    fn expect(&mut self, c: u8) -> Result<(), String> {
        self.ws();
        if self.peek() == Some(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("expected '{}' at byte {}", c as char, self.i))
        }
    }

    pub fn value(&mut self) -> Result<V, String> {
        self.ws();
        let c = self.peek().ok_or("unexpected end")?;
        match c {
            b'"' => Ok(V::Str(self.string()?)),
            b'&' | b'^' => {
                self.i += 1;
                Ok(V::Str(self.string()?))
            }
            b'[' => {
                self.i += 1;
                Ok(V::Arr(self.items(b']')?))
            }
            b'{' => {
                self.i += 1;
                let mut d = Vec::new();
                loop {
                    self.ws();
                    if self.peek() == Some(b'}') {
                        self.i += 1;
                        break;
                    }
                    let k = self.value()?;
                    self.expect(b':')?;
                    let v = self.value()?;
                    d.push((k, v));
                    self.ws();
                    match self.peek() {
                        Some(b',') => self.i += 1,
                        Some(b'}') => {}
                        _ => return Err(format!("expected ',' or '}}' at byte {}", self.i)),
                    }
                }
                Ok(V::Dict(d))
            }
            b'-' | b'+' | b'.' | b'0'..=b'9' => self.number(),
            c if c.is_ascii_alphabetic() || c == b'_' => self.ident_value(),
            c => Err(format!("unexpected '{}' at byte {}", c as char, self.i)),
        }
    }

    fn items(&mut self, close: u8) -> Result<Vec<V>, String> {
        let mut out = Vec::new();
        loop {
            self.ws();
            if self.peek() == Some(close) {
                self.i += 1;
                return Ok(out);
            }
            out.push(self.value()?);
            self.ws();
            match self.peek() {
                Some(b',') => self.i += 1,
                Some(c) if c == close => {}
                _ => return Err(format!("expected ',' or '{}' at byte {}", close as char, self.i)),
            }
        }
    }

    fn ident_value(&mut self) -> Result<V, String> {
        let st = self.i;
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || c == b'_' {
                self.i += 1;
            } else {
                break;
            }
        }
        let name = std::str::from_utf8(&self.s[st..self.i]).unwrap().to_string();
        match name.as_str() {
            "null" => return Ok(V::Nil),
            "true" => return Ok(V::Bool(true)),
            "false" => return Ok(V::Bool(false)),
            "nan" => return Ok(V::Float(f64::NAN)),
            "inf" => return Ok(V::Float(f64::INFINITY)),
            "inf_neg" => return Ok(V::Float(f64::NEG_INFINITY)),
            _ => {}
        }
        self.ws();
        if self.peek() == Some(b'[') && (name == "Array" || name == "Dictionary") {
            while let Some(c) = self.peek() {
                self.i += 1;
                if c == b']' {
                    break;
                }
            }
            self.ws();
        }
        if self.peek() != Some(b'(') {
            return Err(format!("unknown identifier '{name}' at byte {st}"));
        }
        self.i += 1;
        let args = self.items(b')')?;
        if (name == "Array" || name == "Dictionary") && args.len() == 1 {
            return Ok(args.into_iter().next().unwrap());
        }
        Ok(V::Ctor(name, args))
    }

    fn number(&mut self) -> Result<V, String> {
        let st = self.i;
        if matches!(self.peek(), Some(b'-') | Some(b'+')) {
            self.i += 1;
        }
        if self.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
            let v = self.ident_value()?;
            if let V::Float(f) = v {
                return Ok(V::Float(if self.s[st] == b'-' { -f } else { f }));
            }
            return Err(format!("bad number at byte {st}"));
        }
        let mut is_float = false;
        while let Some(c) = self.peek() {
            match c {
                b'0'..=b'9' => self.i += 1,
                b'.' | b'e' | b'E' => {
                    is_float = true;
                    self.i += 1;
                    if (c == b'e' || c == b'E') && matches!(self.peek(), Some(b'-') | Some(b'+')) {
                        self.i += 1;
                    }
                }
                _ => break,
            }
        }
        let t = std::str::from_utf8(&self.s[st..self.i]).unwrap();
        if is_float {
            t.parse::<f64>().map(V::Float).map_err(|e| format!("{t}: {e}"))
        } else {
            match t.parse::<i64>() {
                Ok(i) => Ok(V::Int(i)),
                Err(_) => t.parse::<f64>().map(V::Float).map_err(|e| format!("{t}: {e}")),
            }
        }
    }

    fn string(&mut self) -> Result<String, String> {
        if self.peek() != Some(b'"') {
            return Err(format!("expected a string at byte {}", self.i));
        }
        self.i += 1;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let c = self.peek().ok_or("unterminated string")?;
            self.i += 1;
            match c {
                b'"' => break,
                b'\\' => {
                    let e = self.peek().ok_or("unterminated escape")?;
                    self.i += 1;
                    match e {
                        b'n' => out.push(b'\n'),
                        b't' => out.push(b'\t'),
                        b'r' => out.push(b'\r'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'a' => out.push(7),
                        b'v' => out.push(11),
                        b'u' | b'U' => {
                            let n = if e == b'u' { 4 } else { 6 };
                            let hex = std::str::from_utf8(self.s.get(self.i..self.i + n).ok_or("short \\u")?)
                                .map_err(|e| e.to_string())?;
                            let cp = u32::from_str_radix(hex, 16).map_err(|e| e.to_string())?;
                            self.i += n;
                            let ch = char::from_u32(cp).unwrap_or('\u{FFFD}');
                            let mut b = [0u8; 4];
                            out.extend_from_slice(ch.encode_utf8(&mut b).as_bytes());
                        }
                        other => out.push(other),
                    }
                }
                c => out.push(c),
            }
        }
        String::from_utf8(out).map_err(|e| e.to_string())
    }
}

pub fn parse_variant(text: &str) -> Result<V, String> {
    let mut p = Parser::new(text);
    let v = p.value()?;
    p.ws();
    if p.i != p.s.len() {
        return Err(format!("trailing text at byte {}", p.i));
    }
    Ok(v)
}

#[derive(Clone, Debug, Default)]
pub struct ConfigFile {
    pub sections: Vec<(String, Vec<(String, V)>)>,
}

impl ConfigFile {
    pub fn parse(text: &str) -> Result<ConfigFile, String> {
        let mut cf = ConfigFile::default();
        let mut p = Parser::new(text);
        let mut section: Option<usize> = None;
        loop {
            p.ws();
            let Some(c) = p.peek() else { break };
            if c == b'[' {
                p.i += 1;
                let st = p.i;
                while p.peek().is_some_and(|c| c != b']') {
                    p.i += 1;
                }
                let name = String::from_utf8_lossy(&p.s[st..p.i]).trim().to_string();
                p.i += 1;
                cf.sections.push((name, Vec::new()));
                section = Some(cf.sections.len() - 1);
            } else {
                let key = if c == b'"' {
                    p.string()?
                } else {
                    let st = p.i;
                    while p.peek().is_some_and(|c| c != b'=' && c != b'\n') {
                        p.i += 1;
                    }
                    String::from_utf8_lossy(&p.s[st..p.i]).trim().to_string()
                };
                p.ws();
                if p.peek() != Some(b'=') {
                    return Err(format!("expected '=' after key '{key}' at byte {}", p.i));
                }
                p.i += 1;
                let v = p.value()?;
                let s = section.ok_or_else(|| format!("key '{key}' before any section"))?;
                cf.sections[s].1.push((key, v));
            }
        }
        Ok(cf)
    }

    pub fn get(&self, section: &str, key: &str) -> Option<&V> {
        self.sections.iter().find(|(s, _)| s == section)?.1.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub fn has(&self, section: &str, key: &str) -> bool {
        self.get(section, key).is_some()
    }

    pub fn set(&mut self, section: &str, key: &str, v: V) {
        let si = match self.sections.iter().position(|(s, _)| s == section) {
            Some(i) => i,
            None => {
                self.sections.push((section.to_string(), Vec::new()));
                self.sections.len() - 1
            }
        };
        let keys = &mut self.sections[si].1;
        match keys.iter_mut().find(|(k, _)| k == key) {
            Some(e) => e.1 = v,
            None => keys.push((key.to_string(), v)),
        }
    }

    pub fn to_text(&self) -> String {
        let mut out = String::new();
        for (i, (name, keys)) in self.sections.iter().enumerate() {
            if i > 0 {
                out.push('\n');
            }
            out.push_str(&format!("[{name}]\n\n"));
            for (k, v) in keys {
                let k = if k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.') {
                    k.clone()
                } else {
                    write_string(k)
                };
                out.push_str(&format!("{k}={}\n", write_variant(v)));
            }
        }
        out
    }
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub scheme: String,
    pub show_path: bool,
    pub numbers: bool,
    pub speed: f64,
    pub speed_d: f64,
    pub wind: String,
    pub wind_max: f64,
    pub wind_dir: String,
    pub no_hammers_game: bool,
    pub no_hammers_pickup: bool,
    pub two_pads: bool,
    pub pr_wind: String,
    pub monitors: i64,
    pub two_view: String,
    pub realism: f64,
    pub keyboard: bool,
    pub device: String,
    pub pause_throw: bool,
    pub throw_on_press: bool,
    pub throw_variety: bool,
    pub throw_variety2: bool,
    pub intro_at_start: bool,
    pub own_slot: i64,
    pub own_line: String,
    pub cs_time: f64,
    pub goal_chalk: bool,
    pub auto_replays: bool,
    pub thrower_ctrl: bool,
    pub pull_self: bool,
    pub auto_def: bool,
    pub auto_def2: bool,
    pub udbh: bool,
    pub key_chart: bool,
    pub cam_fixed: bool,
    pub head_tracker: bool,
    pub headset: bool,
    pub headset_look: String,
    pub head_gain: f32,
    pub headset_fov: String,
    pub head_source: String,
    pub head_smooth: i64,
    pub head_dead: f64,
    pub head_invert: String,
    pub head_lean: bool,
    pub fkeys: bool,
    pub local_groups: i64,
    pub keys_advanced: bool,
    pub labels_done: String,
    pub calibrated: String,
    pub bindings: String,
    pub bindings2: String,
    pub net_address: String,
    pub net_name: String,
    pub net_game: String,
    pub start_mode: String,
    pub callsigns: V,
    pub callsign_pool: V,
    pub signed_in: V,
    pub save_games: bool,
    pub save_dir: String,
    pub save_asked: bool,
    pub fullscreen: bool,
    pub text_scale: f64,
    pub raw: ConfigFile,
}

impl Default for Settings {
    fn default() -> Self {
        Settings::from_config(&ConfigFile::default(), false)
    }
}

const SPEEDS: [f64; 4] = [1.0, 0.75, 0.5, 0.25];
const WIND_MODES: [&str; 3] = ["none", "steady", "gusting"];
const WIND_MAXES: [f64; 6] = [2.0, 4.0, 6.0, 8.0, 10.0, 12.0];
const PR_WINDS: [&str; 4] = ["none", "weak", "strong", "gusting"];
const REALISMS: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
const CS_TIMES: [f64; 2] = [10.0, 15.0];

impl Settings {
    pub fn from_config(cf: &ConfigFile, have_file: bool) -> Settings {
        let ok = have_file;
        let b = |s: &str, k: &str, d: bool| -> bool {
            if !ok { d } else { cf.get(s, k).and_then(V::as_bool).unwrap_or(d) }
        };
        let f = |s: &str, k: &str, d: f64| -> f64 {
            if !ok { d } else { cf.get(s, k).and_then(V::as_f64).unwrap_or(d) }
        };
        let i = |s: &str, k: &str, d: i64| -> i64 {
            if !ok { d } else { cf.get(s, k).and_then(V::as_i64).unwrap_or(d) }
        };
        let st = |s: &str, k: &str, d: &str| -> String {
            if !ok { d.into() } else { cf.get(s, k).and_then(V::as_str).unwrap_or(d).to_string() }
        };
        let pick_f = |v: f64, set: &[f64], d: f64| if set.contains(&v) { v } else { d };
        let scheme = st("controls", "scheme", "simple");
        let wind = st("play", "wind", "none");
        let pr_wind = st("play", "pr_wind", "none");
        let own_line = st("play", "own_line", "both");
        let two_view = st("play", "two_view", "each");
        Settings {
            scheme: if scheme == "simple" || scheme == "full" { scheme } else { "simple".into() },
            show_path: b("play", "show_path", false),
            numbers: b("play", "numbers", false),
            speed: pick_f(f("play", "speed", 1.0), &SPEEDS, 1.0),
            speed_d: pick_f(f("play", "speed_d", 1.0), &SPEEDS, 1.0),
            wind: if WIND_MODES.contains(&wind.as_str()) { wind } else { "none".into() },
            wind_max: pick_f(f("play", "wind_max", 6.0), &WIND_MAXES, 6.0),
            wind_dir: {
                let d = st("play", "wind_dir", "any");
                if vu_sim::field::parse_bearing(&d).is_some() { d } else { "any".into() }
            },
            no_hammers_game: b("play", "no_hammers_game", true),
            no_hammers_pickup: b("play", "no_hammers_pickup", false),
            two_pads: b("play", "two_pads", false),
            pr_wind: if PR_WINDS.contains(&pr_wind.as_str()) { pr_wind } else { "none".into() },
            monitors: if i("play", "monitors", 1) == 2 { 2 } else { 1 },
            two_view: if two_view == "shared" || two_view == "each" { two_view } else { "each".into() },
            realism: pick_f(f("play", "realism", 0.0), &REALISMS, 0.0),
            keyboard: b("controls", "keyboard", false),
            device: st("controls", "device", ""),
            pause_throw: b("play", "pause_throw", false),
            throw_on_press: b("play", "throw_on_press", true),
            throw_variety: b("play", "throw_variety", false),
            throw_variety2: b("play", "throw_variety2", false),
            intro_at_start: b("play", "intro_at_start", false),
            own_slot: if i("play", "own_slot", 0) == 3 { 3 } else { 0 },
            own_line: if ["both", "o", "d"].contains(&own_line.as_str()) { own_line } else { "both".into() },
            cs_time: pick_f(f("play", "cs_time", 10.0), &CS_TIMES, 10.0),
            goal_chalk: b("play", "goal_chalk", false),
            auto_replays: b("play", "auto_replays", false),
            thrower_ctrl: b("play", "thrower_ctrl", false),
            pull_self: b("play", "pull_self", false),
            auto_def: b("play", "auto_def", false),
            auto_def2: b("play", "auto_def2", false),
            udbh: b("play", "udbh", false),
            key_chart: b("controls", "key_chart", true),
            cam_fixed: b("play", "cam_fixed", true),
            head_tracker: b("play", "head_tracker", false),
            headset: b("play", "headset_view", false),
            headset_look: if st("play", "headset_look", "stick") == "tracker" { "tracker".into() } else { "stick".into() },
            head_gain: {
                let g = f("play", "head_tracker_turn", crate::headset::GAIN as f64) as f32;
                if crate::headset::GAINS.iter().any(|x| (x - g).abs() < 1e-3) { g } else { crate::headset::GAIN }
            },
            headset_fov: crate::pano::Fov::from_key(&st("play", "headset_fov", "normal")).key().into(),
            head_source: {
                let k = st("play", "head_source", "auto");
                if crate::tracker::SOURCE_KEYS.contains(&k.as_str()) { k } else { "auto".into() }
            },
            head_smooth: i("play", "head_smooth", 1).clamp(0, 3),
            head_dead: pick_f(f("play", "head_dead", crate::tracker::DEAD), &crate::tracker::DEADS, crate::tracker::DEAD),
            head_invert: {
                let k = st("play", "head_invert", "none");
                if crate::tracker::INVERTS.contains(&k.as_str()) { k } else { "none".into() }
            },
            head_lean: b("play", "head_lean", true),
            fkeys: b("controls", "fkeys", false),
            local_groups: i("controls", "local_groups", 0).clamp(0, 4),
            keys_advanced: b("controls", "keys_advanced", false),
            labels_done: st("controls", "labels_done", ""),
            calibrated: st("controls", "calibrated", ""),
            bindings: if ok { st("controls", "bindings", "") } else { String::new() },
            bindings2: if ok { st("controls", "bindings2", "") } else { String::new() },
            net_address: st("net", "address", ""),
            net_name: st("net", "name", ""),
            net_game: crate::settings::net_game_or_default(&st("net", "game", NET_GAME_DEFAULT)),
            start_mode: start_mode_or_default(&st("play", "start_mode", START_MODE_DEFAULT)),
            callsigns: if ok { cf.get("net", "callsigns").cloned().unwrap_or(V::Dict(vec![])) } else { V::Dict(vec![]) },
            callsign_pool: if ok { cf.get("net", "callsign_pool").cloned().unwrap_or(V::Arr(vec![])) } else { V::Arr(vec![]) },
            signed_in: if ok { cf.get("net", "signed_in").cloned().unwrap_or(V::Arr(vec![])) } else { V::Arr(vec![]) },
            save_games: b("games", "save", true),
            save_dir: st("games", "dir", ""),
            save_asked: b("games", "asked", false),
            fullscreen: b("display", "fullscreen", false),
            text_scale: (f("display", "text_scale", 1.0) * 10.0).round().clamp(7.0, 20.0) / 10.0,
            raw: cf.clone(),
        }
    }

    pub fn to_config(&self) -> ConfigFile {
        let mut cf = self.raw.clone();
        let s = |x: &str| V::Str(x.to_string());
        cf.set("controls", "scheme", s(&self.scheme));
        cf.set("controls", "bindings", s(&self.bindings));
        cf.set("controls", "labels_done", s(&self.labels_done));
        cf.set("controls", "bindings2", s(&self.bindings2));
        cf.set("controls", "calibrated", s(&self.calibrated));
        cf.set("play", "show_path", V::Bool(self.show_path));
        cf.set("play", "numbers", V::Bool(self.numbers));
        cf.set("play", "speed", V::Float(self.speed));
        cf.set("play", "speed_d", V::Float(self.speed_d));
        cf.set("play", "wind", s(&self.wind));
        cf.set("play", "wind_max", V::Float(self.wind_max));
        cf.set("play", "wind_dir", s(&self.wind_dir));
        cf.set("play", "no_hammers_game", V::Bool(self.no_hammers_game));
        cf.set("play", "no_hammers_pickup", V::Bool(self.no_hammers_pickup));
        cf.set("play", "realism", V::Float(self.realism));
        cf.set("play", "two_pads", V::Bool(self.two_pads));
        cf.set("play", "pr_wind", s(&self.pr_wind));
        cf.set("play", "two_view", s(&self.two_view));
        cf.set("play", "monitors", V::Int(self.monitors));
        cf.set("controls", "keyboard", V::Bool(self.keyboard));
        cf.set("controls", "device", s(&self.device));
        cf.set("play", "pause_throw", V::Bool(self.pause_throw));
        cf.set("play", "throw_on_press", V::Bool(self.throw_on_press));
        cf.set("play", "throw_variety", V::Bool(self.throw_variety));
        cf.set("play", "throw_variety2", V::Bool(self.throw_variety2));
        cf.set("play", "intro_at_start", V::Bool(self.intro_at_start));
        cf.set("play", "own_slot", V::Int(self.own_slot));
        cf.set("play", "own_line", s(&self.own_line));
        cf.set("play", "cs_time", V::Float(self.cs_time));
        cf.set("play", "goal_chalk", V::Bool(self.goal_chalk));
        cf.set("play", "auto_replays", V::Bool(self.auto_replays));
        cf.set("play", "thrower_ctrl", V::Bool(self.thrower_ctrl));
        cf.set("play", "pull_self", V::Bool(self.pull_self));
        cf.set("play", "auto_def", V::Bool(self.auto_def));
        cf.set("play", "auto_def2", V::Bool(self.auto_def2));
        cf.set("play", "udbh", V::Bool(self.udbh));
        cf.set("controls", "key_chart", V::Bool(self.key_chart));
        cf.set("play", "cam_fixed", V::Bool(self.cam_fixed));
        cf.set("play", "head_tracker", V::Bool(self.head_tracker));
        cf.set("play", "headset_view", V::Bool(self.headset));
        cf.set("play", "headset_look", s(&self.headset_look));
        cf.set("play", "head_tracker_turn", V::Float(self.head_gain as f64));
        cf.set("play", "headset_fov", s(&self.headset_fov));
        cf.set("play", "head_source", s(&self.head_source));
        cf.set("play", "head_smooth", V::Int(self.head_smooth));
        cf.set("play", "head_dead", V::Float(self.head_dead));
        cf.set("play", "head_invert", s(&self.head_invert));
        cf.set("play", "head_lean", V::Bool(self.head_lean));
        cf.set("controls", "fkeys", V::Bool(self.fkeys));
        cf.set("controls", "local_groups", V::Int(self.local_groups));
        cf.set("net", "address", s(&self.net_address));
        cf.set("net", "name", s(&self.net_name));
        cf.set("net", "game", s(&self.net_game));
        cf.set("play", "start_mode", s(&self.start_mode));
        cf.set("net", "callsigns", self.callsigns.clone());
        cf.set("net", "callsign_pool", self.callsign_pool.clone());
        cf.set("net", "signed_in", self.signed_in.clone());
        cf.set("controls", "keys_advanced", V::Bool(self.keys_advanced));
        cf.set("games", "save", V::Bool(self.save_games));
        cf.set("games", "dir", s(&self.save_dir));
        cf.set("games", "asked", V::Bool(self.save_asked));
        cf.set("display", "fullscreen", V::Bool(self.fullscreen));
        cf.set("display", "text_scale", V::Float(self.text_scale));
        cf
    }
}

pub fn own_path() -> PathBuf {
    if let Ok(p) = std::env::var("VU_SETTINGS") {
        return PathBuf::from(p);
    }
    config_base().join("vancouver-ultimate").join("settings.cfg")
}

pub fn godot_path() -> PathBuf {
    if let Ok(p) = std::env::var("VU_GODOT_SETTINGS") {
        return PathBuf::from(p);
    }
    godot_base().join("app_userdata/Vancouver Ultimate/settings.cfg")
}

#[cfg(not(windows))]
fn config_base() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(windows)]
fn config_base() -> PathBuf {
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(not(windows))]
fn godot_base() -> PathBuf {
    let b = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    b.join("godot")
}

#[cfg(windows)]
fn godot_base() -> PathBuf {
    config_base().join("Godot")
}

fn read_cfg(path: &Path) -> Option<ConfigFile> {
    let text = std::fs::read_to_string(path).ok()?;
    match ConfigFile::parse(&text) {
        Ok(cf) => Some(cf),
        Err(e) => {
            eprintln!("settings: {}: {e}", path.display());
            None
        }
    }
}

pub fn load(own: &Path, godot: &Path) -> (Settings, &'static str) {
    if let Some(cf) = read_cfg(own) {
        return (Settings::from_config(&cf, true), "own file");
    }
    if let Some(cf) = read_cfg(godot) {
        let s = Settings::from_config(&cf, true);
        if let Err(e) = save(&s, own) {
            eprintln!("settings: cannot write {}: {e}", own.display());
        }
        return (s, "imported from the Godot game's settings.cfg");
    }
    (Settings::default(), "defaults")
}

pub fn save(s: &Settings, path: &Path) -> std::io::Result<()> {
    if path.components().any(|c| c.as_os_str() == "godot") {
        return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "refusing to write under a godot dir"));
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, s.to_config().to_text())
}

pub const NET_GAMES: [(&str, &str); 4] = [("p_breakaway", "the breakaway practice (three on three)"), ("match", "a full match"), ("pickup", "a pickup game in the park"), ("p_offence", "the offence drill")];
pub const NET_GAME_DEFAULT: &str = "p_breakaway";

pub fn net_game_or_default(v: &str) -> String {
    if NET_GAMES.iter().any(|g| g.0 == v) { v.to_string() } else { NET_GAME_DEFAULT.to_string() }
}

pub fn net_game_words(v: &str) -> &'static str {
    NET_GAMES.iter().find(|g| g.0 == v).map_or(NET_GAMES[0].1, |g| g.1)
}

pub const START_MODES: [&str; 3] = ["pickup", "match", "practice"];
pub const START_MODE_DEFAULT: &str = "pickup";

pub fn start_mode_or_default(v: &str) -> String {
    if START_MODES.contains(&v) { v.to_string() } else { START_MODE_DEFAULT.to_string() }
}

pub fn net_game_next(v: &str) -> String {
    let i = NET_GAMES.iter().position(|g| g.0 == v).unwrap_or(0);
    NET_GAMES[(i + 1) % NET_GAMES.len()].0.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variant_text_forms() {
        assert_eq!(parse_variant("true").unwrap(), V::Bool(true));
        assert_eq!(parse_variant("-12").unwrap(), V::Int(-12));
        assert_eq!(parse_variant("0.75").unwrap(), V::Float(0.75));
        assert_eq!(parse_variant("1e-05").unwrap(), V::Float(1e-5));
        assert_eq!(parse_variant("null").unwrap(), V::Nil);
        assert_eq!(parse_variant("\"a\\\"b\\\\c\\nd\"").unwrap(), V::Str("a\"b\\c\nd".into()));
        assert_eq!(parse_variant("[\"x\", 1, 2.5]").unwrap(), V::Arr(vec![V::Str("x".into()), V::Int(1), V::Float(2.5)]));
        assert_eq!(
            parse_variant("{\n\"keys\": \"P1\",\n\"n\": 3\n}").unwrap(),
            V::Dict(vec![(V::Str("keys".into()), V::Str("P1".into())), (V::Str("n".into()), V::Int(3))])
        );
        assert_eq!(parse_variant("Vector2(1, 2.5)").unwrap(), V::Ctor("Vector2".into(), vec![V::Int(1), V::Float(2.5)]));
        assert_eq!(parse_variant("Array[String]([\"a\"])").unwrap(), V::Arr(vec![V::Str("a".into())]));
        assert_eq!(parse_variant("inf").unwrap(), V::Float(f64::INFINITY));
        assert!(parse_variant("[1, 2").is_err());
    }

    #[test]
    fn variant_round_trip() {
        for v in [
            V::Bool(false),
            V::Int(7),
            V::Float(1.0),
            V::Float(0.25),
            V::Str("line\none \"q\" back\\slash".into()),
            V::Arr(vec![V::Int(1), V::Str("a".into())]),
            V::Dict(vec![(V::Str("k".into()), V::Float(2.0))]),
            V::Ctor("Vector3".into(), vec![V::Int(1), V::Int(2), V::Int(3)]),
        ] {
            assert_eq!(parse_variant(&write_variant(&v)).unwrap(), v);
        }
        assert_eq!(write_variant(&V::Float(1.0)), "1.0");
    }

    #[test]
    fn show_throw_path_is_off_by_default_and_round_trips() {
        assert!(!Settings::default().show_path);
        let mut cf = ConfigFile::default();
        cf.set("play", "speed", V::Float(1.0));
        assert!(!Settings::from_config(&cf, true).show_path, "a file without the key: off");
        for on in [true, false] {
            let mut st = Settings::default();
            st.show_path = on;
            let text = st.to_config().to_text();
            let back = Settings::from_config(&ConfigFile::parse(&text).unwrap(), true);
            assert_eq!(back.show_path, on, "{text}");
        }
    }

    fn real() -> Option<String> {
        std::fs::read_to_string(godot_path()).ok()
    }

    #[test]
    fn the_pos_real_settings_parse_and_round_trip() {
        let Some(text) = real() else { return };
        let cf = ConfigFile::parse(&text).expect("the real settings.cfg parses");
        let s = Settings::from_config(&cf, true);
        assert!(["full", "simple"].contains(&s.scheme.as_str()));
        assert!(SPEEDS.contains(&s.speed));
        assert!(cf.has("controls", "bindings"));
        let cf2 = ConfigFile::parse(&cf.to_text()).unwrap();
        assert_eq!(cf.sections, cf2.sections);
        let mut b = crate::bindings::Bindings::new();
        assert!(b.from_json(&s.bindings));
        let s2 = Settings::from_config(&ConfigFile::parse(&s.to_config().to_text()).unwrap(), true);
        assert_eq!(s.scheme, s2.scheme);
        assert_eq!(s.cam_fixed, s2.cam_fixed);
        assert_eq!(s.two_pads, s2.two_pads);
        assert_eq!(s.bindings, s2.bindings);
        assert_eq!(s.callsigns, s2.callsigns);
        assert_eq!(s.realism, s2.realism);
        eprintln!("real settings: scheme={} cam_fixed={} two_pads={} keyboard={}", s.scheme, s.cam_fixed, s.two_pads, s.keyboard);
    }

    #[test]
    fn auto_def_round_trip_and_default_off() {
        let d = Settings::default();
        assert!(!d.auto_def && !d.auto_def2, "off by default");
        let old = Settings::from_config(&ConfigFile::parse("[play]\nthrower_ctrl=true\n").unwrap(), true);
        assert!(!old.auto_def && !old.auto_def2, "an older file: off");
        for (a, b) in [(true, false), (false, true), (true, true)] {
            let mut s = Settings::default();
            s.auto_def = a;
            s.auto_def2 = b;
            let back = Settings::from_config(&ConfigFile::parse(&s.to_config().to_text()).unwrap(), true);
            assert_eq!((back.auto_def, back.auto_def2), (a, b));
        }
    }

    #[test]
    fn wind_dir_and_no_hammers_round_trip_with_per_mode_defaults() {
        let d = Settings::default();
        assert_eq!((d.wind_dir.as_str(), d.no_hammers_game, d.no_hammers_pickup), ("any", true, false));
        let old = Settings::from_config(&ConfigFile::parse("[play]\nwind=\"steady\"\n").unwrap(), true);
        assert_eq!((old.wind_dir.as_str(), old.no_hammers_game, old.no_hammers_pickup), ("any", true, false), "an older file");
        for (dir, g, p) in [("N", false, true), ("SW", true, true), ("200", false, false)] {
            let mut s = Settings::default();
            s.wind_dir = dir.into();
            s.no_hammers_game = g;
            s.no_hammers_pickup = p;
            let back = Settings::from_config(&ConfigFile::parse(&s.to_config().to_text()).unwrap(), true);
            assert_eq!((back.wind_dir.as_str(), back.no_hammers_game, back.no_hammers_pickup), (dir, g, p));
        }
        let bad = Settings::from_config(&ConfigFile::parse("[play]\nwind_dir=\"sideways\"\n").unwrap(), true);
        assert_eq!(bad.wind_dir, "any");
    }

    #[test]
    fn headset_settings_round_trip_and_old_files_stay_compatible() {
        let d = Settings::default();
        assert!(!d.headset, "off by default");
        assert_eq!(d.headset_look, "stick");
        let old = ConfigFile::parse("[play]\nhead_tracker=true\nnumbers=true\n").unwrap();
        let s = Settings::from_config(&old, true);
        assert!(!s.headset && s.headset_look == "stick" && s.head_tracker && s.numbers);
        let mut s2 = s.clone();
        s2.headset = true;
        s2.headset_look = "tracker".into();
        let back = Settings::from_config(&ConfigFile::parse(&s2.to_config().to_text()).unwrap(), true);
        assert!(back.headset && back.headset_look == "tracker" && back.head_tracker && back.numbers);
        let odd = ConfigFile::parse("[play]\nheadset_view=true\nheadset_look=\"eyes\"\n").unwrap();
        assert_eq!(Settings::from_config(&odd, true).headset_look, "stick", "an unknown look falls back to the stick");
        assert_eq!(d.head_gain, 2.5);
        assert_eq!(s.head_gain, 2.5);
        s2.head_gain = 3.5;
        let back = Settings::from_config(&ConfigFile::parse(&s2.to_config().to_text()).unwrap(), true);
        assert_eq!(back.head_gain, 3.5);
        let odd = ConfigFile::parse("[play]\nhead_tracker_turn=7.0\n").unwrap();
        assert_eq!(Settings::from_config(&odd, true).head_gain, 2.5);
        assert_eq!(d.headset_fov, "normal", "the field of view: normal by default");
        assert_eq!(s.headset_fov, "normal", "an older file: normal");
        s2.headset_fov = "pano_two".into();
        assert_eq!(Settings::from_config(&ConfigFile::parse(&s2.to_config().to_text()).unwrap(), true).headset_fov, "pano_two");
        assert_eq!((d.head_source.as_str(), d.head_smooth, d.head_dead, d.head_invert.as_str(), d.head_lean), ("auto", 1, 0.5, "none", true));
        assert_eq!(s.head_source, "auto", "an older file: auto (its head_tracker=true still reads, see tracker::source_of)");
        let mut s3 = d.clone();
        (s3.head_source, s3.head_smooth, s3.head_dead, s3.head_invert, s3.head_lean) = ("webcam".into(), 3, 2.0, "both".into(), false);
        let back3 = Settings::from_config(&ConfigFile::parse(&s3.to_config().to_text()).unwrap(), true);
        assert_eq!((back3.head_source.as_str(), back3.head_smooth, back3.head_dead, back3.head_invert.as_str(), back3.head_lean), ("webcam", 3, 2.0, "both", false));
        let odd3 = ConfigFile::parse("[play]\nhead_source=\"eyes\"\nhead_smooth=9\nhead_dead=3.0\nhead_invert=\"x\"\n").unwrap();
        let o3 = Settings::from_config(&odd3, true);
        assert_eq!((o3.head_source.as_str(), o3.head_smooth, o3.head_dead, o3.head_invert.as_str()), ("auto", 3, 0.5, "none"));
        let odd2 = ConfigFile::parse("[play]\nheadset_fov=\"fisheye\"\n").unwrap();
        assert_eq!(Settings::from_config(&odd2, true).headset_fov, "normal", "an unknown one: normal");
    }

    #[test]
    fn import_writes_only_our_file() {
        let dir = std::env::temp_dir().join(format!("vu_settings_test_{}", std::process::id()));
        let own = dir.join("settings.cfg");
        let (_, src) = load(&own, &godot_path());
        if real().is_some() {
            assert!(src.starts_with("imported"));
            assert!(own.exists());
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert!(save(&Settings::default(), &std::path::PathBuf::from("/x/godot/app_userdata/s.cfg")).is_err());
    }
}
