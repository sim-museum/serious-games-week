// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::pystats::float_repr;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const BOT_PREFS_SCHEMA_VERSION: i64 = 4;

pub const BOT_STYLES: [&str; 8] = ["optimal", "tight", "loose", "aggressive", "tom", "shark", "exploit", "icm"];

pub const BOT_TYPE_OPTIONS: [(&str, &str, bool); 9] = [
    ("Default (Original)", "default", false),
    ("Optimal", "optimal", false),
    ("Tight", "tight", false),
    ("Loose", "loose", false),
    ("Aggressive", "aggressive", false),
    ("Theory of Mind", "tom", false),
    ("Shark (GTO-leaning)", "shark", false),
    ("Exploit (adaptive)", "exploit", false),
    ("ICM (tournament push/fold)", "icm", false),
];

pub fn bot_type_options(engine: bool) -> Vec<(&'static str, &'static str, bool)> {
    let mut v: Vec<(&'static str, &'static str, bool)> = BOT_TYPE_OPTIONS.to_vec();
    if engine {
        v.push(("Basic Equity Bot", "piq_basic_equity", true));
        v.push(("Improved Equity Bot", "piq_improved_equity", true));
        v.push(("External Engine Bot", "piq_external_engine", true));
    }
    v
}

pub fn bot_cute_name(id: &str) -> Option<&'static str> {
    Some(match id {
        "optimal" => "Optimal Olivia",
        "tight" => "Tight Tim",
        "loose" => "Loose Bruce",
        "aggressive" => "Aggro Angela",
        "tom" => "Fluid Fiona",
        "shark" => "Sharkey Steve",
        "exploit" => "Exploit Eli",
        "icm" => "ICM Ian",
        "piq_basic_equity" => "Equity Eddie",
        "piq_improved_equity" => "Savvy Sarah",
        "piq_external_engine" => "Engine Emma",
        _ => return None,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct PokerSettings {
    pub use_visible_cards_only: bool,
    pub legacy_colors: bool,
    pub randomize_bots_enabled: bool,
    pub beat_defaults_unlocked: bool,
    pub shared_screen: bool,
    pub auto_match_pdf: bool,
    pub table_seats: u32,
    pub bot_preference_schema_version: i64,
    pub bot_preference_seats: BTreeMap<u32, String>,
    pub hands: i64,
    pub profit: f64,
    pub sumsq: f64,
    pub opponent_stats: String,
    pub bankroll: i64,
    pub lifetime_bankroll: i64,
}

impl Default for PokerSettings {
    fn default() -> Self {
        PokerSettings {
            use_visible_cards_only: true,
            legacy_colors: false,
            randomize_bots_enabled: true,
            beat_defaults_unlocked: false,
            shared_screen: false,
            auto_match_pdf: true,
            table_seats: 6,
            bot_preference_schema_version: 0,
            bot_preference_seats: BTreeMap::new(),
            hands: 0,
            profit: 0.0,
            sumsq: 0.0,
            opponent_stats: String::new(),
            bankroll: 2000,
            lifetime_bankroll: 2000,
        }
    }
}

pub fn parse_qt_ini(text: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let mut group = String::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let name = qt_unescape_key(&line[1..line.len() - 1]);
            group = if name == "General" { String::new() } else { name.replace('\\', "/") };
            continue;
        }
        let Some(eq) = line.find('=') else { continue };
        let key = qt_unescape_key(line[..eq].trim());
        let val = line[eq + 1..].trim();
        if val.starts_with('@') {
            continue;
        }
        let full = if group.is_empty() { key.replace('\\', "/") } else { format!("{group}/{}", key.replace('\\', "/")) };
        map.insert(full, qt_unquote(val));
    }
    map
}

fn qt_unescape_key(k: &str) -> String {
    let b = k.as_bytes();
    let mut out: Vec<u8> = vec![];
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 3 <= b.len() {
            if let Some(v) = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn qt_unquote(v: &str) -> String {
    if v.len() >= 2 && v.starts_with('"') && v.ends_with('"') {
        let inner: Vec<char> = v[1..v.len() - 1].chars().collect();
        let mut out = String::new();
        let mut i = 0;
        while i < inner.len() {
            let c = inner[i];
            if c == '\\' && i + 1 < inner.len() {
                i += 1;
                match inner[i] {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'r' => out.push('\r'),
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    'x' => {
                        let hex: String = inner[i + 1..].iter().take_while(|c| c.is_ascii_hexdigit()).take(4).collect();
                        if let Ok(n) = u32::from_str_radix(&hex, 16) {
                            if let Some(ch) = char::from_u32(n) {
                                out.push(ch);
                            }
                            i += hex.len();
                        }
                    }
                    o => out.push(o),
                }
            } else {
                out.push(c);
            }
            i += 1;
        }
        out
    } else {
        v.to_string()
    }
}

fn qt_bool(map: &BTreeMap<String, String>, key: &str, default: bool) -> bool {
    match map.get(key) {
        Some(s) => {
            let l = s.trim().to_lowercase();
            !(l.is_empty() || l == "0" || l == "false")
        }
        None => default,
    }
}
fn qt_int(map: &BTreeMap<String, String>, key: &str, default: i64) -> i64 {
    map.get(key)
        .and_then(|s| s.trim().parse::<i64>().ok().or_else(|| s.trim().parse::<f64>().ok().map(|f| f as i64)))
        .unwrap_or(default)
}
fn qt_float(map: &BTreeMap<String, String>, key: &str, default: f64) -> f64 {
    map.get(key).and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(default)
}

fn toml_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => o.push_str(&format!("\\u{:04X}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn toml_float(f: f64) -> String {
    if f.is_nan() {
        "nan".into()
    } else if f.is_infinite() {
        if f > 0.0 { "inf".into() } else { "-inf".into() }
    } else {
        let r = float_repr(f);
        if r.contains('.') || r.contains('e') || r.contains('E') {
            r
        } else {
            format!("{r}.0")
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum TVal {
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
}

fn parse_toml(text: &str) -> BTreeMap<String, BTreeMap<String, TVal>> {
    let mut tables: BTreeMap<String, BTreeMap<String, TVal>> = BTreeMap::new();
    let mut cur = String::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            cur = line[1..line.len() - 1].trim().to_string();
            tables.entry(cur.clone()).or_default();
            continue;
        }
        let Some(eq) = line.find('=') else { continue };
        let key = line[..eq].trim().trim_matches('"').to_string();
        let val = line[eq + 1..].trim();
        if let Some(v) = parse_tval(val) {
            tables.entry(cur.clone()).or_default().insert(key, v);
        }
    }
    tables
}

fn parse_tval(v: &str) -> Option<TVal> {
    if v == "true" {
        return Some(TVal::Bool(true));
    }
    if v == "false" {
        return Some(TVal::Bool(false));
    }
    if v.starts_with('"') {
        let chars: Vec<char> = v.chars().collect();
        let mut out = String::new();
        let mut i = 1;
        while i < chars.len() {
            match chars[i] {
                '"' => return Some(TVal::Str(out)),
                '\\' if i + 1 < chars.len() => {
                    i += 1;
                    match chars[i] {
                        'n' => out.push('\n'),
                        't' => out.push('\t'),
                        'r' => out.push('\r'),
                        'b' => out.push('\u{8}'),
                        'f' => out.push('\u{c}'),
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        'u' | 'U' => {
                            let n = if chars[i] == 'u' { 4 } else { 8 };
                            let hex: String = chars[i + 1..].iter().take(n).collect();
                            if let Some(ch) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                                out.push(ch);
                            }
                            i += n;
                        }
                        o => out.push(o),
                    }
                }
                c => out.push(c),
            }
            i += 1;
        }
        return None;
    }
    if v.starts_with('\'') {
        let rest = &v[1..];
        return rest.find('\'').map(|e| TVal::Str(rest[..e].to_string()));
    }
    let tok = v.split('#').next().unwrap().trim().replace('_', "");
    if let Ok(i) = tok.parse::<i64>() {
        return Some(TVal::Int(i));
    }
    match tok.as_str() {
        "inf" | "+inf" => return Some(TVal::Float(f64::INFINITY)),
        "-inf" => return Some(TVal::Float(f64::NEG_INFINITY)),
        "nan" | "+nan" | "-nan" => return Some(TVal::Float(f64::NAN)),
        _ => {}
    }
    tok.parse::<f64>().ok().map(TVal::Float)
}

type Tables = BTreeMap<String, BTreeMap<String, TVal>>;

fn t_bool(t: &Tables, table: &str, key: &str, d: bool) -> bool {
    match t.get(table).and_then(|m| m.get(key)) {
        Some(TVal::Bool(b)) => *b,
        _ => d,
    }
}
fn t_int(t: &Tables, table: &str, key: &str, d: i64) -> i64 {
    match t.get(table).and_then(|m| m.get(key)) {
        Some(TVal::Int(i)) => *i,
        _ => d,
    }
}
fn t_float(t: &Tables, table: &str, key: &str, d: f64) -> f64 {
    match t.get(table).and_then(|m| m.get(key)) {
        Some(TVal::Float(f)) => *f,
        Some(TVal::Int(i)) => *i as f64,
        _ => d,
    }
}
fn t_str(t: &Tables, table: &str, key: &str, d: &str) -> String {
    match t.get(table).and_then(|m| m.get(key)) {
        Some(TVal::Str(s)) => s.clone(),
        _ => d.to_string(),
    }
}

impl PokerSettings {
    pub fn to_toml(&self) -> String {
        let mut s = String::new();
        s.push_str("# pokerIQ settings (the QSettings keys of the Python version)\n");
        s.push_str(&format!("use_visible_cards_only = {}\n", self.use_visible_cards_only));
        s.push_str(&format!("legacy_colors = {}\n", self.legacy_colors));
        s.push_str(&format!("randomize_bots_enabled = {}\n", self.randomize_bots_enabled));
        s.push_str(&format!("beat_defaults_unlocked = {}\n", self.beat_defaults_unlocked));
        s.push_str(&format!("shared_screen = {}\n", self.shared_screen));
        s.push_str(&format!("auto_match_pdf = {}\n", self.auto_match_pdf));
        if self.table_seats != 6 {
            s.push_str(&format!("table_seats = {}\n", self.table_seats));
        }
        s.push_str("\n[bot_preference]\n");
        s.push_str(&format!("schema_version = {}\n", self.bot_preference_schema_version));
        for (seat, v) in &self.bot_preference_seats {
            s.push_str(&format!("seat_{seat} = {}\n", toml_str(v)));
        }
        s.push_str("\n[learning]\n");
        s.push_str(&format!("hands = {}\n", self.hands));
        s.push_str(&format!("profit = {}\n", toml_float(self.profit)));
        s.push_str(&format!("sumsq = {}\n", toml_float(self.sumsq)));
        s.push_str(&format!("opponent_stats = {}\n", toml_str(&self.opponent_stats)));
        s.push_str(&format!("bankroll = {}\n", self.bankroll));
        s.push_str("\n[lifetime]\n");
        s.push_str(&format!("bankroll = {}\n", self.lifetime_bankroll));
        s
    }

    pub fn from_toml(text: &str) -> PokerSettings {
        let t = parse_toml(text);
        let d = PokerSettings::default();
        let mut seats = BTreeMap::new();
        if let Some(bp) = t.get("bot_preference") {
            for (k, v) in bp {
                if let (Some(n), TVal::Str(s)) = (k.strip_prefix("seat_").and_then(|n| n.parse::<u32>().ok()), v) {
                    seats.insert(n, s.clone());
                }
            }
        }
        PokerSettings {
            use_visible_cards_only: t_bool(&t, "", "use_visible_cards_only", d.use_visible_cards_only),
            legacy_colors: t_bool(&t, "", "legacy_colors", d.legacy_colors),
            randomize_bots_enabled: t_bool(&t, "", "randomize_bots_enabled", d.randomize_bots_enabled),
            beat_defaults_unlocked: t_bool(&t, "", "beat_defaults_unlocked", d.beat_defaults_unlocked),
            shared_screen: t_bool(&t, "", "shared_screen", d.shared_screen),
            auto_match_pdf: t_bool(&t, "", "auto_match_pdf", d.auto_match_pdf),
            table_seats: t_int(&t, "", "table_seats", 6).clamp(2, 6) as u32,
            bot_preference_schema_version: t_int(&t, "bot_preference", "schema_version", 0),
            bot_preference_seats: seats,
            hands: t_int(&t, "learning", "hands", 0),
            profit: t_float(&t, "learning", "profit", 0.0),
            sumsq: t_float(&t, "learning", "sumsq", 0.0),
            opponent_stats: t_str(&t, "learning", "opponent_stats", ""),
            bankroll: t_int(&t, "learning", "bankroll", 2000),
            lifetime_bankroll: t_int(&t, "lifetime", "bankroll", 2000),
        }
    }

    pub fn from_qsettings(main: Option<&str>, learning: Option<&str>, lifetime: Option<&str>) -> PokerSettings {
        let mut s = PokerSettings::default();
        if let Some(text) = main {
            let m = parse_qt_ini(text);
            s.use_visible_cards_only = qt_bool(&m, "use_visible_cards_only", true);
            s.legacy_colors = qt_bool(&m, "legacy_colors", false);
            s.randomize_bots_enabled = qt_bool(&m, "randomize_bots_enabled", true);
            s.beat_defaults_unlocked = qt_bool(&m, "beat_defaults_unlocked", false);
            s.bot_preference_schema_version = qt_int(&m, "bot_preference/schema_version", 0);
            for (k, v) in &m {
                if let Some(n) = k.strip_prefix("bot_preference/seat_").and_then(|n| n.parse::<u32>().ok()) {
                    s.bot_preference_seats.insert(n, v.clone());
                }
            }
        }
        if let Some(text) = learning {
            let m = parse_qt_ini(text);
            s.hands = qt_int(&m, "hands", 0);
            s.profit = qt_float(&m, "profit", 0.0);
            s.sumsq = qt_float(&m, "sumsq", 0.0);
            s.opponent_stats = m.get("opponent_stats").cloned().unwrap_or_default();
            s.bankroll = qt_int(&m, "bankroll", 2000);
        }
        if let Some(text) = lifetime {
            let m = parse_qt_ini(text);
            s.lifetime_bankroll = qt_int(&m, "bankroll", 2000);
        }
        s
    }

    pub fn load_bot_preferences(&mut self, n_players: usize) -> Vec<String> {
        if self.bot_preference_schema_version < BOT_PREFS_SCHEMA_VERSION {
            self.bot_preference_seats.clear();
            self.bot_preference_schema_version = BOT_PREFS_SCHEMA_VERSION;
            return vec!["default".to_string(); n_players];
        }
        (0..n_players as u32).map(|s| self.bot_preference_seats.get(&s).cloned().unwrap_or_else(|| "default".into())).collect()
    }

    pub fn save_bot_preferences(&mut self, prefs: &BTreeMap<u32, String>) {
        for (seat, id) in prefs {
            self.bot_preference_seats.insert(*seat, id.clone());
        }
    }

    pub fn clear_bot_preferences_group(&mut self) {}
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub path: PathBuf,
    pub data: PokerSettings,
    pub imported: bool,
}

pub fn default_config_home() -> Option<PathBuf> {
    match std::env::var_os("XDG_CONFIG_HOME") {
        Some(x) if !x.is_empty() => Some(PathBuf::from(x)),
        _ => std::env::var_os("HOME").filter(|h| !h.is_empty()).map(|h| PathBuf::from(h).join(".config")),
    }
}

fn read_opt(p: &Path) -> Option<String> {
    std::fs::read(p).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
}

impl Settings {
    pub fn open(config_home: &Path, qt_config_home: &Path) -> std::io::Result<Settings> {
        let path = config_home.join("sgw").join("poker.toml");
        if let Some(text) = read_opt(&path) {
            return Ok(Settings { path, data: PokerSettings::from_toml(&text), imported: false });
        }
        let main = read_opt(&qt_config_home.join("PokerIQ").join("PokerIQ.conf"));
        let learning = read_opt(&qt_config_home.join("PokerIQ").join("PokerIQ-Learning.conf"));
        let lifetime = read_opt(&qt_config_home.join("sgl").join("pokerIQ_lifetime.conf"));
        let data = PokerSettings::from_qsettings(main.as_deref(), learning.as_deref(), lifetime.as_deref());
        let s = Settings { path, data, imported: true };
        s.save()?;
        Ok(s)
    }

    pub fn open_default() -> std::io::Result<Settings> {
        let home = default_config_home().ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no HOME"))?;
        Settings::open(&home, &home)
    }

    pub fn save(&self) -> std::io::Result<()> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("toml.tmp");
        std::fs::write(&tmp, self.data.to_toml())?;
        std::fs::rename(&tmp, &self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("poker_settings_test_{}_{}", std::process::id(), name));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    const MAIN: &str = "[bot_preference]\nschema_version=4\nseat_2=tom\nseat_3=\"my bot, 1\"\n\n[General]\nlegacy_colors=true\nuse_visible_cards_only=false\n";
    const LEARN: &str = "[General]\nhands=17\nopponent_stats=\"{\\\"Tight Tim\\\": {\\\"hands\\\": 3}}\"\nprofit=-200.5\nsumsq=40000\nbankroll=3500\n";

    #[test]
    fn defaults_match_python() {
        let d = PokerSettings::default();
        assert!(d.use_visible_cards_only && !d.legacy_colors && d.randomize_bots_enabled && !d.beat_defaults_unlocked);
        assert_eq!((d.bot_preference_schema_version, d.hands, d.bankroll, d.lifetime_bankroll), (0, 0, 2000, 2000));
        assert_eq!((d.profit, d.sumsq, d.opponent_stats.as_str()), (0.0, 0.0, ""));
    }

    #[test]
    fn imports_qsettings_without_touching_them() {
        let qt = tmp("import_qt");
        let cfg = tmp("import_cfg");
        std::fs::create_dir_all(qt.join("PokerIQ")).unwrap();
        std::fs::create_dir_all(qt.join("sgl")).unwrap();
        std::fs::write(qt.join("PokerIQ/PokerIQ.conf"), MAIN).unwrap();
        std::fs::write(qt.join("PokerIQ/PokerIQ-Learning.conf"), LEARN).unwrap();
        std::fs::write(qt.join("sgl/pokerIQ_lifetime.conf"), "[General]\nbankroll=777\n").unwrap();
        let before: Vec<_> = ["PokerIQ/PokerIQ.conf", "PokerIQ/PokerIQ-Learning.conf", "sgl/pokerIQ_lifetime.conf"]
            .iter()
            .map(|f| (std::fs::read(qt.join(f)).unwrap(), std::fs::metadata(qt.join(f)).unwrap().modified().unwrap()))
            .collect();
        let s = Settings::open(&cfg, &qt).unwrap();
        assert!(s.imported);
        assert!(s.path.ends_with("sgw/poker.toml") && s.path.is_file());
        let d = &s.data;
        assert!(!d.use_visible_cards_only && d.legacy_colors && d.randomize_bots_enabled && !d.beat_defaults_unlocked);
        assert_eq!(d.bot_preference_schema_version, 4);
        assert_eq!(d.bot_preference_seats.get(&2).map(|s| s.as_str()), Some("tom"));
        assert_eq!(d.bot_preference_seats.get(&3).map(|s| s.as_str()), Some("my bot, 1"));
        assert_eq!((d.hands, d.profit, d.sumsq, d.bankroll, d.lifetime_bankroll), (17, -200.5, 40000.0, 3500, 777));
        assert_eq!(d.opponent_stats, "{\"Tight Tim\": {\"hands\": 3}}");
        let after: Vec<_> = ["PokerIQ/PokerIQ.conf", "PokerIQ/PokerIQ-Learning.conf", "sgl/pokerIQ_lifetime.conf"]
            .iter()
            .map(|f| (std::fs::read(qt.join(f)).unwrap(), std::fs::metadata(qt.join(f)).unwrap().modified().unwrap()))
            .collect();
        assert_eq!(before, after, "the QSettings files must stay untouched");
        let mut s2 = Settings::open(&cfg, &qt).unwrap();
        assert!(!s2.imported);
        assert_eq!(s2.data, s.data);
        s2.data.beat_defaults_unlocked = true;
        s2.data.profit = -0.1;
        s2.save().unwrap();
        let s3 = Settings::open(&cfg, &qt).unwrap();
        assert!(s3.data.beat_defaults_unlocked);
        assert_eq!(s3.data.profit, -0.1);
        let _ = std::fs::remove_dir_all(&qt);
        let _ = std::fs::remove_dir_all(&cfg);
    }

    #[test]
    fn first_run_without_any_qsettings_gives_defaults() {
        let qt = tmp("none_qt");
        let cfg = tmp("none_cfg");
        let s = Settings::open(&cfg, &qt).unwrap();
        assert!(s.imported);
        assert_eq!(s.data, PokerSettings::default());
        assert!(!qt.join("PokerIQ").exists());
        let _ = std::fs::remove_dir_all(&qt);
        let _ = std::fs::remove_dir_all(&cfg);
    }

    #[test]
    fn toml_roundtrip_with_awkward_values() {
        let mut d = PokerSettings::default();
        d.opponent_stats = "line\n\"quoted\" \\ tab\t é €".into();
        d.profit = 1e22;
        d.sumsq = -0.0;
        d.hands = -5;
        d.bot_preference_seats.insert(0, "default".into());
        d.bot_preference_seats.insert(11, "a\"b".into());
        let back = PokerSettings::from_toml(&d.to_toml());
        assert_eq!(back.opponent_stats, d.opponent_stats);
        assert_eq!(back.profit.to_bits(), d.profit.to_bits());
        assert_eq!(back.sumsq.to_bits(), d.sumsq.to_bits());
        assert_eq!(back.bot_preference_seats, d.bot_preference_seats);
        assert_eq!(back.hands, -5);
    }

    #[test]
    fn bot_preference_schema_rules() {
        let mut d = PokerSettings::default();
        d.bot_preference_seats.insert(1, "tom".into());
        assert_eq!(d.load_bot_preferences(3), vec!["default"; 3]);
        assert_eq!(d.bot_preference_schema_version, 4);
        assert!(d.bot_preference_seats.is_empty());
        let mut m = BTreeMap::new();
        m.insert(1u32, "tom".to_string());
        d.save_bot_preferences(&m);
        assert_eq!(d.load_bot_preferences(3), vec!["default", "tom", "default"]);
    }

    #[test]
    fn qt_values_and_wrong_types() {
        let m = parse_qt_ini("[General]\na=true\nb=@Variant(\\0\\0)\nc=\"x\\ny\"\n[g]\nk%2Fz=1\n");
        assert_eq!(m.get("a").map(|s| s.as_str()), Some("true"));
        assert!(!m.contains_key("b"));
        assert_eq!(m.get("c").map(|s| s.as_str()), Some("x\ny"));
        let s = PokerSettings::from_toml("legacy_colors = \"yes\"\n[learning]\nhands = \"many\"\nbankroll = 1.5\n");
        assert!(!s.legacy_colors);
        assert_eq!((s.hands, s.bankroll), (0, 2000));
    }
}
