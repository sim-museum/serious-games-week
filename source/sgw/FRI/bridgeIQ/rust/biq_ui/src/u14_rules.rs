// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::forms::{blank, boxes, button, line, switch, title, Act, Layout};
use crate::{paths, Ctl, PrefRow, State};
use biq_core::bid_descriptions::Desc;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub struct BidForm {
    pub bid: String,
    pub name: String,
    pub artificial: bool,
    pub forcing: bool,
    pub hp: [String; 2],
    pub lp: [String; 2],
    pub tp: [String; 2],
    pub tp_trump: String,
    pub aces: String,
    pub kings: String,
    pub suits: [[String; 4]; 4],
    pub deps: String,
}

impl Default for BidForm {
    fn default() -> Self {
        let suit = || ["0".to_string(), "13".to_string(), "--".to_string(), "--".to_string()];
        BidForm {
            bid: String::new(),
            name: String::new(),
            artificial: false,
            forcing: false,
            hp: [String::new(), String::new()],
            lp: [String::new(), String::new()],
            tp: [String::new(), String::new()],
            tp_trump: "NT".into(),
            aces: String::new(),
            kings: String::new(),
            suits: [suit(), suit(), suit(), suit()],
            deps: String::new(),
        }
    }
}

const SUIT_KEYS: [&str; 4] = ["S", "H", "D", "C"];
const SUIT_SYM: [&str; 4] = ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}"];

fn num_text(v: Option<&Value>) -> String {
    match v {
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn num_val(t: &str) -> Value {
    t.trim().parse::<i64>().map(Value::from).unwrap_or(Value::Null)
}

impl BidForm {
    pub fn from_json(key: &str, v: &Value) -> BidForm {
        let mut f = BidForm::default();
        let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        f.bid = key.to_string();
        f.name = s("name");
        f.artificial = v.get("is_artificial").and_then(|x| x.as_bool()).unwrap_or(false);
        f.forcing = v.get("is_forcing").and_then(|x| x.as_bool()).unwrap_or(false);
        f.hp = [num_text(v.get("hp_min")), num_text(v.get("hp_max"))];
        f.lp = [num_text(v.get("lp_min")), num_text(v.get("lp_max"))];
        f.tp = [num_text(v.get("tp_min")), num_text(v.get("tp_max"))];
        f.tp_trump = { let t = s("tp_trump"); if t.is_empty() { "NT".into() } else { t } };
        f.aces = s("aces_expr");
        f.kings = s("kings_expr");
        for (i, k) in SUIT_KEYS.iter().enumerate() {
            if let Some(o) = v.get(format!("suit_{k}")) {
                let g = |n: &str| o.get(n).map(|x| x.as_str().map(|t| t.to_string()).unwrap_or_else(|| x.to_string())).unwrap_or_default();
                f.suits[i] = [g("min"), g("max"), g("control"), g("stopper")];
                if f.suits[i][0].is_empty() {
                    f.suits[i][0] = "0".into();
                }
                if f.suits[i][1].is_empty() {
                    f.suits[i][1] = "13".into();
                }
                if f.suits[i][2].is_empty() {
                    f.suits[i][2] = "--".into();
                }
                if f.suits[i][3].is_empty() {
                    f.suits[i][3] = "--".into();
                }
            }
        }
        f.deps = s("dependencies");
        f
    }

    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        let call = match self.bid.split_once(" response ") {
            Some((_, resp)) => resp.trim(),
            None => self.bid.split(" over ").next().unwrap_or("").trim(),
        };
        m.insert("bid".into(), json!(call));
        m.insert("name".into(), json!(self.name));
        m.insert("is_artificial".into(), json!(self.artificial));
        m.insert("is_forcing".into(), json!(self.forcing));
        m.insert("hp_min".into(), num_val(&self.hp[0]));
        m.insert("hp_max".into(), num_val(&self.hp[1]));
        m.insert("lp_min".into(), num_val(&self.lp[0]));
        m.insert("lp_max".into(), num_val(&self.lp[1]));
        m.insert("tp_min".into(), num_val(&self.tp[0]));
        m.insert("tp_max".into(), num_val(&self.tp[1]));
        m.insert("tp_trump".into(), json!(self.tp_trump));
        m.insert("aces_expr".into(), json!(self.aces));
        m.insert("kings_expr".into(), json!(self.kings));
        for (i, k) in SUIT_KEYS.iter().enumerate() {
            let s = &self.suits[i];
            m.insert(format!("suit_{k}"), json!({"min": s[0].trim().parse::<i64>().unwrap_or(0), "max": s[1].trim().parse::<i64>().unwrap_or(13), "control": s[2], "stopper": s[3]}));
        }
        m.insert("dependencies".into(), json!(self.deps));
        Value::Object(m)
    }

    pub fn deps_text(&self) -> String {
        self.deps.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ; ")
    }

    pub fn desc(&self) -> Desc {
        let range = |t: &[String; 2], none_lo: i64, none_hi: i64| -> String {
            let lo = t[0].trim().parse::<i64>().ok().filter(|v| *v != none_lo);
            let hi = t[1].trim().parse::<i64>().ok().filter(|v| *v != none_hi);
            match (lo, hi) {
                (Some(a), Some(b)) => format!("{a}-{b}"),
                (Some(a), None) => format!("{a}+"),
                (None, Some(b)) => format!("up to {b}"),
                (None, None) => String::new(),
            }
        };
        let hp = range(&self.hp, 0, 40);
        let lp = range(&self.lp, 0, 40);
        let tp = range(&self.tp, 0, 40);
        let mut points = hp.clone();
        let extra = [(!lp.is_empty()).then(|| format!("LP {lp}")), (!tp.is_empty()).then(|| format!("TP{} {tp}", if self.tp_trump == "NT" || self.tp_trump.is_empty() { String::new() } else { format!("({})", self.tp_trump) }))];
        for e in extra.into_iter().flatten() {
            if points.is_empty() {
                points = e;
            } else {
                points = format!("{points}, {e}");
            }
        }
        if !points.is_empty() && !hp.is_empty() && points != hp {
            points = format!("HP {points}");
        }
        let mut lens = vec![];
        let mut ctl = vec![];
        for i in 0..4 {
            let s = &self.suits[i];
            let (lo, hi) = (s[0].trim().parse::<i64>().unwrap_or(0), s[1].trim().parse::<i64>().unwrap_or(13));
            if lo > 0 || hi < 13 {
                lens.push(match (lo > 0, hi < 13) {
                    (true, true) if lo == hi => format!("{}{}", lo, SUIT_SYM[i]),
                    (true, true) => format!("{lo}-{hi}{}", SUIT_SYM[i]),
                    (true, false) => format!("{lo}+{}", SUIT_SYM[i]),
                    _ => format!("up to {hi}{}", SUIT_SYM[i]),
                });
            }
            match s[2].as_str() {
                "1." => ctl.push(format!("first-round control in {}", SUIT_SYM[i])),
                "2." => ctl.push(format!("second-round control in {}", SUIT_SYM[i])),
                _ => {}
            }
            match s[3].as_str() {
                "70% +" => ctl.push(format!("likely stopper in {}", SUIT_SYM[i])),
                "70% -" => ctl.push(format!("no stopper in {}", SUIT_SYM[i])),
                _ => {}
            }
        }
        let mut help = self.name.trim().to_string();
        if self.forcing {
            help = if help.is_empty() { "forcing".into() } else { format!("{help} (forcing)") };
        }
        for c in ctl {
            help = if help.is_empty() { c } else { format!("{help}; {c}") };
        }
        if !self.aces.trim().is_empty() {
            help = format!("{help}; aces: {}", self.aces.trim());
        }
        if !self.kings.trim().is_empty() {
            help = format!("{help}; kings: {}", self.kings.trim());
        }
        Desc { points, length: lens.join(" "), help: help.trim_start_matches("; ").to_string(), artificial: self.artificial }
    }
}

pub type Rules = BTreeMap<String, BTreeMap<String, BidForm>>;

pub fn player_dir() -> PathBuf {
    paths::player_dir().join("BIDRULE")
}

fn shipped_dir(s: &State) -> Option<PathBuf> {
    let data = s.env.as_ref().ok().map(|e| e.data_dir.clone());
    paths::find_config_dir(data.as_deref()).map(|d| d.join("BIDRULE")).filter(|d| d.is_dir())
}

pub fn read_catalogue(file: &std::path::Path) -> BTreeMap<String, BidForm> {
    let mut out = BTreeMap::new();
    if let Some(Value::Object(m)) = std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
        for (k, v) in m {
            out.insert(k.clone(), BidForm::from_json(&k, &v));
        }
    }
    out
}

pub fn write_catalogue(file: &std::path::Path, cat: &BTreeMap<String, BidForm>) -> std::io::Result<()> {
    if let Some(d) = file.parent() {
        std::fs::create_dir_all(d)?;
    }
    let mut m = Map::new();
    for (k, f) in cat {
        m.insert(k.clone(), f.to_json());
    }
    std::fs::write(file, serde_json::to_string_pretty(&Value::Object(m)).unwrap_or_default())
}

pub fn load_player() -> Rules {
    let mut r = Rules::new();
    if let Ok(rd) = std::fs::read_dir(player_dir()) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) == Some("json") {
                if let Some(stem) = p.file_stem().and_then(|x| x.to_str()) {
                    let c = read_catalogue(&p);
                    if !c.is_empty() {
                        r.insert(stem.to_string(), c);
                    }
                }
            }
        }
    }
    r
}

pub fn install(r: &Rules) {
    let m: BTreeMap<String, BTreeMap<String, Desc>> = r.iter().map(|(sys, c)| (sys.clone(), c.iter().map(|(k, f)| (k.clone(), f.desc())).collect())).collect();
    biq_core::bid_descriptions::set_overrides(m);
}

#[derive(Clone, Debug)]
pub struct Edit {
    pub systems: Vec<String>,
    pub system: usize,
    pub keys: Vec<String>,
    pub key: usize,
    pub form: BidForm,
    pub origin: &'static str,
}

fn wide(label: &str, text: &str, a: Act) -> (PrefRow, Act) {
    (PrefRow { kind: 9, label: label.into(), text: text.into(), ..blank() }, a)
}

fn combo(label: &str, options: Vec<String>, index: usize, a: Act) -> (PrefRow, Act) {
    let o: Vec<slint::SharedString> = options.into_iter().map(Into::into).collect();
    (PrefRow { kind: 2, label: label.into(), options: slint::ModelRc::new(slint::VecModel::from(o)), index: index as i32, ..blank() }, a)
}

pub fn deps_status(text: &str) -> String {
    if text.trim().is_empty() {
        return String::new();
    }
    let t = text.split(';').map(|x| x.trim()).collect::<Vec<_>>().join("\n");
    match biq_core::bid_dependency::parse_dependencies(&t) {
        Ok(d) => format!("Parsed OK: {} clause{}.", d.len(), if d.len() != 1 { "s" } else { "" }),
        Err(e) => format!("Parse error: {e}"),
    }
}

pub fn layout(e: &Edit, note_ok: bool) -> Layout {
    let mut rows: Vec<(PrefRow, Act)> = vec![];
    let f = &e.form;
    rows.push(line("What you change here is what the program tells you a call means: the auction tips, the panel, the bid list."));
    rows.push(line("The computer's own bids are not changed: it bids by its system as before."));
    rows.push(combo("System", e.systems.iter().map(|n| biq_core::bidding_systems::display_name(n)).collect(), e.system, Act::U14(20, 0)));
    rows.push(combo("Meaning of", e.keys.clone(), e.key, Act::U14(21, 0)));
    rows.push(line(&format!("Source of the text below: {}.", match e.origin { "yours" => "your own edit", "shipped" => "the shipped catalogue (read only; Save keeps your copy)", _ => "a new call" })));
    rows.push(wide("Call (1NT, X, 2C over 1NT ...)", &f.bid, Act::U14(22, 0)));
    rows.push(wide("Name", &f.name, Act::U14(23, 0)));
    rows.push(switch("artificial", f.artificial, Act::U14(24, 0)));
    rows.push(switch("forcing", f.forcing, Act::U14(24, 1)));
    rows.push(boxes("HP min / max (0-40)", f.hp.to_vec(), Act::U14(25, 0)));
    rows.push(boxes("LP min / max", f.lp.to_vec(), Act::U14(26, 0)));
    rows.push(boxes("TP min / max / trump (NT S H D C)", vec![f.tp[0].clone(), f.tp[1].clone(), f.tp_trump.clone()], Act::U14(27, 0)));
    rows.push(wide("# aces expression", &f.aces, Act::U14(28, 0)));
    rows.push(wide("# kings expression", &f.kings, Act::U14(29, 0)));
    for i in 0..4 {
        rows.push(boxes(&format!("{} min / max / control / stopper", SUIT_SYM[i]), f.suits[i].to_vec(), Act::U14(30, i)));
    }
    rows.push(wide("Rules (separate with ;)", &f.deps_text(), Act::U14(31, 0)));
    rows.push(line(&deps_status(&f.deps_text())));
    rows.push(button("Save my meaning", true, true, Act::U14(32, 0)));
    rows.push(button("Remove my edit of this call", false, e.origin == "yours", Act::U14(32, 1)));
    let _ = (title, note_ok);
    Layout { title: format!("Bid meanings: {}", biq_core::bidding_systems::display_name(&e.systems.get(e.system).cloned().unwrap_or_default())), intro: "Edit the meaning of a call in a bidding system. Your edits are kept in your Bridge folder (BIDRULE); the shipped catalogue is not touched.".into(), btn0: "".into(), btn1: "".into(), btn2: "Close".into(), rows }
}

impl State {
    pub fn rules_systems(&self) -> Vec<String> {
        let mut v: Vec<String> = vec![];
        let (ns, ew) = self.settings.side_names();
        for n in [ns, ew] {
            if !v.contains(&n) {
                v.push(n);
            }
        }
        let mut names: Vec<String> = vec![];
        for d in [shipped_dir(self), Some(player_dir())].into_iter().flatten() {
            if let Ok(rd) = std::fs::read_dir(d) {
                for e in rd.flatten() {
                    let p = e.path();
                    if p.extension().and_then(|x| x.to_str()) == Some("json") {
                        if let Some(stem) = p.file_stem().and_then(|x| x.to_str()) {
                            names.push(stem.to_string());
                        }
                    }
                }
            }
        }
        names.sort();
        for n in names {
            if !v.contains(&n) {
                v.push(n);
            }
        }
        v
    }

    pub fn rules_keys(&self, system: &str) -> Vec<String> {
        let mut k: Vec<String> = vec![];
        if let Some(d) = shipped_dir(self) {
            k.extend(read_catalogue(&d.join(format!("{system}.json"))).into_keys());
        }
        if let Some(c) = self.fm.u14.rules.get(system) {
            for key in c.keys() {
                if !k.contains(key) {
                    k.push(key.clone());
                }
            }
        }
        k.push("(a new call)".into());
        k
    }

    pub fn rules_form(&self, system: &str, key: &str) -> (BidForm, &'static str) {
        if let Some(f) = self.fm.u14.rules.get(system).and_then(|c| c.get(key)) {
            return (f.clone(), "yours");
        }
        if let Some(d) = shipped_dir(self) {
            if let Some(f) = read_catalogue(&d.join(format!("{system}.json"))).remove(key) {
                return (f, "shipped");
            }
        }
        (BidForm { bid: if key == "(a new call)" { String::new() } else { key.to_string() }, ..Default::default() }, "new")
    }
}

impl Ctl {
    pub fn rules_open(&self) {
        let e = {
            let s = self.shared.lock().unwrap();
            let systems = s.rules_systems();
            let (ns, _) = s.settings.side_names();
            let system = systems.iter().position(|x| *x == ns).unwrap_or(0);
            let name = systems.get(system).cloned().unwrap_or_default();
            let keys = s.rules_keys(&name);
            let (form, origin) = s.rules_form(&name, &keys[0]);
            Edit { systems, system, keys, key: 0, form, origin }
        };
        self.u14_open(crate::u14::Page::Rules(e));
    }

    pub fn rules_pick(&self, k: usize, v: usize) {
        {
            let mut guard = self.shared.lock().unwrap();
            let s = &mut *guard;
            let Some(crate::forms::Form::U14(crate::u14::Page::Rules(e))) = s.fm.active.as_mut() else { return };
            match k {
                20 => {
                    e.system = v.min(e.systems.len().saturating_sub(1));
                    e.key = 0;
                }
                21 => e.key = v.min(e.keys.len().saturating_sub(1)),
                _ => return,
            }
            let mut e2 = e.clone();
            let sys = e2.systems.get(e2.system).cloned().unwrap_or_default();
            if k == 20 {
                e2.keys = s.rules_keys(&sys);
            }
            let (form, origin) = s.rules_form(&sys, &e2.keys[e2.key]);
            e2.form = form;
            e2.origin = origin;
            s.fm.note.clear();
            s.fm.active = Some(crate::forms::Form::U14(crate::u14::Page::Rules(e2)));
        }
        self.show();
    }

    pub fn rules_click(&self, k: usize, j: usize) {
        match k {
            24 => {
                {
                    let mut s = self.shared.lock().unwrap();
                    if let Some(crate::forms::Form::U14(crate::u14::Page::Rules(e))) = s.fm.active.as_mut() {
                        if j == 0 {
                            e.form.artificial = !e.form.artificial;
                        } else {
                            e.form.forcing = !e.form.forcing;
                        }
                    }
                }
                self.show();
            }
            32 => {
                if j == 0 {
                    self.rules_save();
                } else {
                    self.rules_remove();
                }
            }
            _ => {}
        }
    }

    pub fn rules_edited(&self, k: usize, j: usize, bx: usize, t: &str) {
        let mut s = self.shared.lock().unwrap();
        let Some(crate::forms::Form::U14(crate::u14::Page::Rules(e))) = s.fm.active.as_mut() else { return };
        let f = &mut e.form;
        let t = t.to_string();
        match k {
            22 => f.bid = t,
            23 => f.name = t,
            25 if bx < 2 => f.hp[bx] = t,
            26 if bx < 2 => f.lp[bx] = t,
            27 => match bx {
                0 | 1 => f.tp[bx] = t,
                _ => f.tp_trump = t.trim().to_uppercase(),
            },
            28 => f.aces = t,
            29 => f.kings = t,
            30 if j < 4 && bx < 4 => f.suits[j][bx] = t,
            31 => f.deps = t.split(';').map(|x| x.trim()).collect::<Vec<_>>().join("\n"),
            _ => {}
        }
    }

    fn rules_save(&self) {
        let msg = {
            let mut guard = self.shared.lock().unwrap();
            let s = &mut *guard;
            let Some(crate::forms::Form::U14(crate::u14::Page::Rules(e))) = s.fm.active.as_ref() else { return };
            let e = e.clone();
            let mut f = e.form.clone();
            f.bid = f.bid.trim().to_string();
            let sys = e.systems.get(e.system).cloned().unwrap_or_default();
            if f.bid.is_empty() {
                Err("Enter the call first (for example 1NT, X, 2C over 1NT).".to_string())
            } else if let Err(x) = biq_core::bid_dependency::parse_dependencies(&f.deps) {
                Err(format!("The rules have a syntax error: {x}"))
            } else {
                s.fm.u14.rules.entry(sys.clone()).or_default().insert(f.bid.clone(), f.clone());
                let file = player_dir().join(format!("{sys}.json"));
                let cat = s.fm.u14.rules.get(&sys).cloned().unwrap_or_default();
                match write_catalogue(&file, &cat) {
                    Ok(()) => {
                        install(&s.fm.u14.rules);
                        let keys = s.rules_keys(&sys);
                        if let Some(crate::forms::Form::U14(crate::u14::Page::Rules(e))) = s.fm.active.as_mut() {
                            e.key = keys.iter().position(|k| *k == f.bid).unwrap_or(0);
                            e.keys = keys;
                            e.origin = "yours";
                            e.form = f.clone();
                        }
                        Ok(format!("{} saved for {sys}: it is now explained this way.", f.bid))
                    }
                    Err(x) => Err(format!("Could not save {}: {x}", file.display())),
                }
            }
        };
        let note = match msg {
            Ok(m) => m,
            Err(m) => m,
        };
        self.shared.lock().unwrap().fm.note = note;
        self.show();
    }

    fn rules_remove(&self) {
        {
            let mut guard = self.shared.lock().unwrap();
            let s = &mut *guard;
            let Some(crate::forms::Form::U14(crate::u14::Page::Rules(e))) = s.fm.active.as_ref() else { return };
            let e = e.clone();
            let sys = e.systems.get(e.system).cloned().unwrap_or_default();
            let key = e.keys.get(e.key).cloned().unwrap_or_default();
            if let Some(c) = s.fm.u14.rules.get_mut(&sys) {
                c.remove(&key);
                let cat = c.clone();
                let file = player_dir().join(format!("{sys}.json"));
                if cat.is_empty() {
                    let _ = std::fs::remove_file(&file);
                } else {
                    let _ = write_catalogue(&file, &cat);
                }
            }
            install(&s.fm.u14.rules);
            let keys = s.rules_keys(&sys);
            let k = keys.iter().position(|k| *k == key).unwrap_or(0);
            let (form, origin) = s.rules_form(&sys, &keys[k]);
            if let Some(crate::forms::Form::U14(crate::u14::Page::Rules(e))) = s.fm.active.as_mut() {
                e.keys = keys;
                e.key = k;
                e.form = form;
                e.origin = origin;
            }
            s.fm.note = format!("{key}: your edit is removed.");
        }
        self.show();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn form_round_trips_the_pyqt_json() {
        let v: Value = serde_json::from_str(r#"{"bid":"1C","name":"natural minor","is_artificial":false,"is_forcing":false,"hp_min":12,"hp_max":21,"lp_min":null,"lp_max":null,"tp_min":null,"tp_max":null,"tp_trump":"NT","aces_expr":"","kings_expr":"","suit_S":{"min":0,"max":4,"control":"--","stopper":"--"},"suit_H":{"min":0,"max":4,"control":"--","stopper":"--"},"suit_D":{"min":0,"max":13,"control":"--","stopper":"--"},"suit_C":{"min":3,"max":13,"control":"--","stopper":"--"},"dependencies":"HP >= 12 & C >= 3"}"#).unwrap();
        let f = BidForm::from_json("1C", &v);
        assert_eq!(f.hp, ["12".to_string(), "21".to_string()]);
        let d = f.desc();
        assert_eq!(d.points, "12-21");
        assert_eq!(d.length, "up to 4\u{2660} up to 4\u{2665} 3+\u{2663}");
        assert_eq!(d.help, "natural minor");
        assert_eq!(BidForm::from_json("1C", &f.to_json()), f);
    }

    #[test]
    fn dependencies_status() {
        assert_eq!(deps_status(""), "");
        assert_eq!(deps_status("HP >= 12 ; S = 4 -> mS >= 4.2"), "Parsed OK: 2 clauses.");
        assert!(deps_status("HP >=").starts_with("Parse error: line 1: missing numeric value"));
    }
}
