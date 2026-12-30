// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::ai_constants::AI_STRATEGIES_RECOMMENDED_ORDER;
use go::i18n;
use go::learn::{LESSONS, PROBLEM_SETS};
use go::report::game_report;
use go::sgf::Colour;
use serde_json::{json, Value};
use slint::Color;

use crate::net::DEFAULT_PORT;
use crate::play::{rank_label, strategies};
use crate::App;
use go::game::{Game, Rules};

#[path = "dialogs.rs"]
mod dialogs;
pub use dialogs::strip_markup;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormId {
    Players,
    Ai,
    Clock,
    Teacher,
    Settings,
    Network,
    Learn,
    Report,
    AidsUsed,
    TreeMenu,
    NewGame,
    SaveAs,
    ReAnalyze,
    Tsumego,
    Recovery,
}

#[derive(Clone, Debug)]
pub struct FRow {
    pub kind: i32,
    pub key: String,
    pub label: String,
    pub text: String,
    pub text2: String,
    pub checked: bool,
    pub fa: f32,
    pub fb: f32,
    pub col: Color,
    pub col2: Color,
    pub h: i32,
    pub secret: bool,
    pub opts: Vec<String>,
    pub vals: Vec<String>,
    pub sel: usize,
    pub orig: Option<Value>,
}

impl FRow {
    fn base(kind: i32, key: &str, label: &str) -> FRow {
        FRow { kind, key: key.into(), label: label.into(), text: String::new(), text2: String::new(), checked: false, fa: 0.0, fb: 0.0, col: Color::from_rgb_u8(0x2e, 0x41, 0x58), col2: Color::from_rgb_u8(0x2e, 0x41, 0x58), h: 0, secret: false, opts: vec![], vals: vec![], sel: 0, orig: None }
    }
    pub fn head(label: &str) -> FRow {
        FRow::base(0, "", label)
    }
    pub fn note(text: &str, h: i32) -> FRow {
        let mut r = FRow::base(1, "", text);
        r.h = h;
        r
    }
    pub fn field(key: &str, label: &str, text: &str) -> FRow {
        let mut r = FRow::base(2, key, label);
        r.text = text.into();
        r
    }
    pub fn secret(key: &str, label: &str) -> FRow {
        let mut r = FRow::field(key, label, "");
        r.secret = true;
        r
    }
    pub fn choice(key: &str, label: &str, opts: Vec<String>, vals: Vec<String>, sel: usize) -> FRow {
        let mut r = FRow::base(3, key, label);
        r.sel = sel.min(opts.len().saturating_sub(1));
        r.text = opts.get(r.sel).cloned().unwrap_or_default();
        r.opts = opts;
        r.vals = vals;
        r
    }
    pub fn tick(key: &str, label: &str, on: bool) -> FRow {
        let mut r = FRow::base(4, key, label);
        r.checked = on;
        r
    }
    pub fn value(key: &str, label: &str, text: &str) -> FRow {
        let mut r = FRow::base(7, key, label);
        r.text = text.into();
        r
    }
    pub fn button(key: &str, label: &str) -> FRow {
        FRow::base(8, key, label)
    }
    pub fn buttons2(key: &str, a: &str, b: &str) -> FRow {
        let mut r = FRow::base(9, key, a);
        r.opts = vec![a.to_string(), b.to_string()];
        r
    }
    pub fn buttons(key: &str, labels: &[&str]) -> FRow {
        let mut r = FRow::base(9, key, "");
        r.opts = labels.iter().map(|s| s.to_string()).collect();
        r
    }
    pub fn head_c(label: &str) -> FRow {
        let mut r = FRow::base(0, "", label);
        r.checked = true;
        r.h = 40;
        r
    }
    fn val(&self) -> String {
        self.vals.get(self.sel).cloned().unwrap_or_default()
    }
}

#[derive(Clone, Debug)]
pub struct Form {
    pub id: FormId,
    pub title: String,
    pub rows: Vec<FRow>,
    pub buttons: Vec<String>,
    pub w: i32,
}

impl Form {
    pub fn row(&self, key: &str) -> Option<&FRow> {
        self.rows.iter().find(|r| r.key == key)
    }
    pub fn row_mut(&mut self, key: &str) -> Option<&mut FRow> {
        self.rows.iter_mut().find(|r| r.key == key)
    }
    pub fn text(&self, key: &str) -> String {
        self.row(key).map(|r| r.text.clone()).unwrap_or_default()
    }
    pub fn val(&self, key: &str) -> String {
        self.row(key).map(|r| r.val()).unwrap_or_default()
    }
    pub fn checked(&self, key: &str) -> bool {
        self.row(key).is_some_and(|r| r.checked)
    }
    pub fn height(&self) -> i32 {
        self.rows.iter().map(|r| if r.h > 0 { r.h } else { 36 } + 2).sum::<i32>() + 110
    }
}

const TOP_MOVE_OPTIONS: [&str; 6] = ["top_move_score", "top_move_delta_score", "top_move_winrate", "top_move_delta_winrate", "top_move_visits", "top_move_nothing"];

fn num_text(v: &Value) -> String {
    match v {
        Value::Number(n) if n.is_f64() => {
            let f = n.as_f64().unwrap_or(0.0);
            if f == f.trunc() && f.abs() < 1e15 { format!("{f:.1}") } else { format!("{f}") }
        }
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        v => v.to_string(),
    }
}

fn parse_like(orig: &Value, text: &str) -> Result<Value, String> {
    let t = text.trim();
    match orig {
        Value::Number(n) if n.is_i64() || n.is_u64() => t.parse::<i64>().map(|v| json!(v)).or_else(|_| t.parse::<f64>().map(|f| json!(f))).map_err(|_| format!("\"{t}\" is not a number")),
        Value::Number(_) => t.parse::<f64>().map(|v| json!(v)).map_err(|_| format!("\"{t}\" is not a number")),
        Value::Bool(_) => Ok(json!(t == "true" || t == "1")),
        _ => Ok(json!(t)),
    }
}

fn list_text(v: &[f64]) -> String {
    v.iter().map(|x| if *x == x.trunc() { format!("{}", *x as i64) } else { format!("{x}") }).collect::<Vec<_>>().join(", ")
}

fn parse_list(text: &str, n: usize, what: &str) -> Result<Vec<f64>, String> {
    let v: Result<Vec<f64>, _> = text.split(',').map(|s| s.trim().parse::<f64>()).collect();
    match v {
        Ok(v) if v.len() == n => Ok(v),
        _ => Err(format!("{what}: {n} numbers separated by commas")),
    }
}

fn bool_list_text(v: &[bool]) -> String {
    v.iter().map(|b| if *b { "yes" } else { "no" }).collect::<Vec<_>>().join(", ")
}

fn parse_bool_list(text: &str, n: usize, what: &str) -> Result<Vec<bool>, String> {
    let v: Vec<bool> = text.split(',').map(|s| matches!(s.trim().to_lowercase().as_str(), "yes" | "y" | "true" | "1" | "on")).collect();
    if v.len() == n { Ok(v) } else { Err(format!("{what}: {n} yes/no values separated by commas")) }
}

impl App {
    pub fn form_open(&mut self) -> Option<FormId> {
        self.form.as_ref().map(|f| f.id)
    }

    pub fn close_form(&mut self) {
        self.form = None;
        self.cfg_draft = None;
        if self.dialog == 6 {
            self.dialog = 0;
        }
        self.dialog_error.clear();
    }

    pub fn open_form(&mut self, id: FormId) {
        self.dialog_error.clear();
        let f = match id {
            FormId::Players => self.build_players(),
            FormId::Ai => self.build_ai(None),
            FormId::Clock => self.build_clock(),
            FormId::Teacher => self.build_teacher(),
            FormId::Settings => {
                self.open_config();
                return;
            }
            FormId::NewGame => self.build_new_game(None),
            FormId::SaveAs => self.build_save_as(),
            FormId::ReAnalyze => self.build_reanalyze(),
            FormId::Tsumego => self.build_tsumego(),
            FormId::Recovery => self.build_recovery(),
            FormId::Network => self.build_network(),
            FormId::Learn => self.build_learn(),
            FormId::Report => self.build_report(None),
            FormId::AidsUsed => self.build_aids_used(),
            FormId::TreeMenu => self.build_tree_menu(),
        };
        self.form = Some(f);
        self.form_sel = 0;
        self.form_sub = 0;
        self.dialog = 6;
        self.cancel_ai_if_dialog();
    }

    fn cancel_ai_if_dialog(&mut self) {
    }

    pub fn open_tree_menu(&mut self, node: usize) {
        if node == go::sgf::Tree::ROOT || node >= self.game.tree.nodes.len() {
            return;
        }
        self.tree_ctx = Some(node);
        self.open_form(FormId::TreeMenu);
    }

    fn build_tree_menu(&self) -> Form {
        let n = self.tree_ctx.unwrap_or(0);
        let t = &self.game.tree;
        let what = match t.single_move(n) {
            Ok(Some(m)) => format!("Move {}: {}", t.depth(n).unwrap_or(0), if m.is_pass() { "pass".to_string() } else { m.gtp() }),
            _ => format!("Node {n}"),
        };
        let rows = vec![FRow::head(&what), FRow::button("main", "Make Main Branch"), FRow::button("delete", "Delete Node"), FRow::button("prune", "Prune Branch")];
        Form { id: FormId::TreeMenu, title: "Branch".into(), rows, buttons: vec!["Close".into()], w: 420 }
    }

    fn build_players(&self) -> Form {
        let mut rows = vec![];
        let strat: Vec<String> = strategies().iter().map(|s| i18n::tr(s)).collect();
        let strat_ids: Vec<String> = strategies().iter().map(|s| s.to_string()).collect();
        for (c, name) in [(Colour::B, "Black"), (Colour::W, "White")] {
            let p = self.player(c);
            let k = if c == Colour::B { "b" } else { "w" };
            rows.push(FRow::head(name));
            rows.push(FRow::choice(&format!("{k}_type"), "Player type", vec![i18n::tr("player:human"), i18n::tr("player:ai")], vec!["human".into(), "ai".into()], usize::from(p.ai)));
            if p.ai {
                rows.push(FRow::choice(&format!("{k}_sub"), "AI strategy", strat.clone(), strat_ids.clone(), strat_ids.iter().position(|s| *s == p.strategy).unwrap_or(0)));
                rows.push(FRow::value("", "Estimated strength", &rank_label(self.ai_rank(c))));
            } else {
                rows.push(FRow::choice(&format!("{k}_sub"), "Game type", vec![i18n::tr("game:normal"), i18n::tr("game:teach")], vec!["normal".into(), "teach".into()], usize::from(p.teaching)));
            }
        }
        Form { id: FormId::Players, title: i18n::tr("menu:playersetup"), rows, buttons: vec![i18n::tr("menu:aisettings"), "Swap".into(), "Close".into()], w: 640 }
    }

    fn players_apply(&mut self, key: &str) {
        let Some(f) = self.form.clone() else { return };
        let c = if key.starts_with('b') { Colour::B } else { Colour::W };
        let v = f.val(key);
        if key.ends_with("_type") {
            let ai = v == "ai";
            let t = self.player(c).teaching;
            self.set_player(c, ai, !ai && t, None);
        } else if self.player(c).ai {
            self.set_player(c, true, false, Some(&v));
        } else {
            self.set_player(c, false, v == "teach", None);
        }
        self.remember_single_sides();
        let nf = self.build_players();
        self.form = Some(nf);
    }

    fn build_ai(&self, pick: Option<&str>) -> Form {
        let ids: Vec<String> = AI_STRATEGIES_RECOMMENDED_ORDER.iter().map(|s| s.to_string()).collect();
        let opts: Vec<String> = ids.iter().map(|s| i18n::tr(s)).collect();
        let current = pick.map(str::to_string).unwrap_or_else(|| {
            let mut s = self.players.iter().filter(|p| p.ai).map(|p| p.strategy.clone()).find(|s| s != "ai:default");
            s.get_or_insert_with(|| go::ai_constants::AI_CONFIG_DEFAULT.to_string()).clone()
        });
        let settings = self.ai_settings(&current);
        let sel = ids.iter().position(|s| *s == current).unwrap_or(0);
        let mut rows = vec![FRow::choice("strategy", "Select AI", opts, ids, sel)];
        let rank = go::ai::ai_rank_estimation(&current, &settings).ok();
        rows.push(FRow::value("rank", "Estimated strength", &rank_label(rank)));
        rows.push(FRow::note(&i18n::tr(&current.replace("ai:", "aihelp:")), 70));
        let key_props = ["kyu_rank", "strength", "weaken_fac", "pick_frac", "pick_n", "automatic", "max_points_lost", "min_visits"];
        let mut keys: Vec<&String> = settings.keys().collect();
        keys.sort_by_key(|k| (!key_props.contains(&k.as_str()), (*k).clone()));
        for k in keys {
            let v = &settings[k];
            if let Value::Bool(b) = v {
                let mut r = FRow::tick(&format!("s:{k}"), k, *b);
                r.orig = Some(v.clone());
                rows.push(r);
            } else {
                let mut r = FRow::field(&format!("s:{k}"), k, &num_text(v));
                r.orig = Some(v.clone());
                rows.push(r);
            }
        }
        Form { id: FormId::Ai, title: i18n::tr("ai settings"), rows, buttons: vec![i18n::tr("update ai settings"), "Cancel".into()], w: 780 }
    }

    fn ai_collect(&self, f: &Form) -> Result<go::ai::Settings, String> {
        let mut s = go::ai::Settings::new();
        for r in f.rows.iter().filter(|r| r.key.starts_with("s:")) {
            let k = &r.key[2..];
            let v = if r.kind == 4 { json!(r.checked) } else { parse_like(r.orig.as_ref().unwrap_or(&json!(0.0)), &r.text).map_err(|e| format!("{k}: {e}"))? };
            s.insert(k.to_string(), v);
        }
        Ok(s)
    }

    fn ai_refresh_rank(&mut self) {
        let Some(f) = self.form.clone() else { return };
        let strat = f.val("strategy");
        let text = match self.ai_collect(&f).ok().and_then(|s| go::ai::ai_rank_estimation(&strat, &s).ok()) {
            Some(r) => rank_label(Some(r)),
            None => "??".into(),
        };
        if let Some(f) = self.form.as_mut() {
            if let Some(r) = f.row_mut("rank") {
                r.text = text;
            }
        }
    }

    fn build_clock(&self) -> Form {
        self.build_clock_keep(None)
    }

    fn build_clock_keep(&self, keep: Option<&Form>) -> Form {
        if self.net_guest() {
            let mut rows = vec![FRow::note("Set by the host.", 30)];
            match self.net.as_ref().and_then(|n| n.clock_cfg.as_ref()) {
                Some(c) => {
                    rows.push(FRow::value("main", "Main time (minutes)", &num_text(&json!(c.f("timer/main_time", 0.0)))));
                    if crate::clock::canadian(c) {
                        rows.push(FRow::value("kind", "Overtime", "Canadian"));
                        rows.push(FRow::value("cstones", "Canadian stones per period", &format!("{}", c.f("timer/canadian_stones", 10.0) as i64)));
                        rows.push(FRow::value("cmin", "Canadian period (minutes)", &num_text(&json!(c.f("timer/canadian_minutes", 5.0)))));
                    } else {
                        rows.push(FRow::value("kind", "Overtime", "Byo-yomi"));
                        rows.push(FRow::value("len", "Byo-yomi length (seconds)", &format!("{}", c.f("timer/byo_length", 30.0) as i64)));
                        rows.push(FRow::value("periods", "Byo-yomi periods", &format!("{}", c.f("timer/byo_periods", 5.0) as i64)));
                    }
                    let l = go::timelimit::TimeLimit::both(c);
                    if go::timelimit::differ(&l) {
                        rows.push(FRow::value("hcap", "Time handicap", "Different time for each side"));
                        rows.push(FRow::value("hblack", "Black's time", &l[0].text()));
                        rows.push(FRow::value("hwhite", "White's time", &l[1].text()));
                    }
                }
                None => rows.push(FRow::note("The host's clock arrives when the game starts.", 30)),
            }
            return Form { id: FormId::Clock, title: i18n::tr("timer settings"), rows, buttons: vec!["Close".into()], w: 620 };
        }
        let c = &self.cfg;
        let mut rows = vec![
            FRow::field("main", "Main time (minutes)", &num_text(&json!(c.f("timer/main_time", 0.0)))),
            FRow::field("len", "Byo-yomi length (seconds)", &format!("{}", c.f("timer/byo_length", 30.0) as i64)),
            FRow::field("periods", "Byo-yomi periods", &format!("{}", c.f("timer/byo_periods", 5.0) as i64)),
            FRow::field("min", "Minimal time use (seconds)", &format!("{}", c.f("timer/minimal_use", 0.0) as i64)),
            FRow::choice("kind", "Overtime", vec!["Byo-yomi".into(), "Canadian".into()], vec!["byoyomi".into(), "canadian".into()], usize::from(crate::clock::canadian(c))),
            FRow::field("cstones", "Canadian stones per period", &format!("{}", c.f("timer/canadian_stones", 10.0) as i64)),
            FRow::field("cmin", "Canadian period (minutes)", &num_text(&json!(c.f("timer/canadian_minutes", 5.0)))),
        ];
        let hsel = match keep.map(|f| f.val("hcap")) {
            Some(v) => ["none", "B", "W"].iter().position(|x| *x == v).unwrap_or(0),
            None => go::timelimit::handicap_colour(c).map_or(0, |h| h + 1),
        };
        rows.push(FRow::choice(
            "hcap",
            "Time handicap",
            vec!["None".into(), "Different time for Black".into(), "Different time for White".into()],
            vec!["none".into(), "B".into(), "W".into()],
            hsel,
        ));
        if hsel > 0 {
            let (who, other) = if hsel == 1 { ("Black", "White") } else { ("White", "Black") };
            let h = |key: &str, default: f64| c.f(&format!("timer/handicap_{key}"), c.f(&format!("timer/{key}"), default));
            rows.push(FRow::note(&format!("{who} plays on the time below, {other} on the time above."), 30));
            rows.push(FRow::field("hmain", &format!("{who}: main time (minutes)"), &num_text(&json!(h("main_time", 0.0)))));
            rows.push(FRow::field("hlen", &format!("{who}: byo-yomi length (seconds)"), &format!("{}", h("byo_length", 30.0) as i64)));
            rows.push(FRow::field("hperiods", &format!("{who}: byo-yomi periods"), &format!("{}", h("byo_periods", 5.0) as i64)));
            rows.push(FRow::field("hcstones", &format!("{who}: Canadian stones per period"), &format!("{}", h("canadian_stones", 10.0) as i64)));
            rows.push(FRow::field("hcmin", &format!("{who}: Canadian period (minutes)"), &num_text(&json!(h("canadian_minutes", 5.0)))));
        }
        if let Some(k) = keep {
            for r in rows.iter_mut() {
                match (r.kind, k.row(&r.key)) {
                    (2, Some(old)) if !r.key.is_empty() => r.text = old.text.clone(),
                    (_, Some(old)) if r.key == "kind" && !old.opts.is_empty() => {
                        r.sel = old.sel.min(r.opts.len().saturating_sub(1));
                        r.text = r.opts.get(r.sel).cloned().unwrap_or_default();
                    }
                    _ => {}
                }
            }
        }
        if self.net_in_game() {
            rows.push(FRow::note("A change takes effect from the next network game.", 30));
        }
        Form { id: FormId::Clock, title: i18n::tr("timer settings"), rows, buttons: vec![i18n::tr("update timer"), "Cancel".into()], w: 620 }
    }

    fn build_teacher(&self) -> Form {
        let c = &self.cfg;
        let tm: Vec<String> = TOP_MOVE_OPTIONS.iter().map(|s| i18n::tr(s)).collect();
        let tv: Vec<String> = TOP_MOVE_OPTIONS.iter().map(|s| s.to_string()).collect();
        let pos = |key: &str, d: &str| tv.iter().position(|v| *v == c.s(key, d)).unwrap_or(0);
        let rows = vec![
            FRow::choice("theme", "Theme", vec![i18n::tr("theme:normal"), i18n::tr("theme:red-green-colourblind")], vec!["theme:normal".into(), "theme:red-green-colourblind".into()], usize::from(c.s("trainer/theme", "theme:normal") == "theme:red-green-colourblind")),
            FRow::choice("top1", "Stats on top move", tm.clone(), tv.clone(), pos("trainer/top_moves_show", "top_move_delta_score")),
            FRow::choice("top2", "...and second line", tm, tv.clone(), pos("trainer/top_moves_show_secondary", "top_move_visits")),
            FRow::field("low", "Show stats if visits at least", &format!("{}", c.f("trainer/low_visits", 25.0) as i64)),
            FRow::field("last", "Show last n dots", &format!("{}", c.f("trainer/eval_on_show_last", 3.0) as i64)),
            FRow::tick("nums", "Show move numbers", c.b("trainer/show_move_numbers", false)),
            FRow::tick("ai", "Show AI dots", c.b("trainer/eval_show_ai", true)),
            FRow::tick("prec", "Two digits for point loss near zero", c.b("trainer/extra_precision", false)),
            FRow::tick("cache", "Cache analysis to SGF", c.b("trainer/save_analysis", false)),
            FRow::head("Point-loss classes (worst first)"),
            FRow::field("thr", "Point loss thresholds", &list_text(&c.trainer_thresholds())),
            FRow::field("undo", "Number of undos", &list_text(&c.list_f("trainer/num_undo_prompts"))),
            FRow::field("dots", "Show dots", &bool_list_text(&c.list_b("trainer/show_dots"))),
            FRow::field("save", "Save feedback in the SGF", &bool_list_text(&c.list_b("trainer/save_feedback"))),
        ];
        Form { id: FormId::Teacher, title: i18n::tr("teacher settings"), rows, buttons: vec![i18n::tr("update teacher"), "Cancel".into()], w: 780 }
    }

    fn build_network(&self) -> Form {
        let name = std::env::var("SGW_NAME").or_else(|_| std::env::var("USER")).unwrap_or_else(|_| "Player".into());
        let name: String = name.chars().take(24).collect();
        let keep = |key: &str, d: &str| self.form.as_ref().filter(|f| f.id == FormId::Network).map(|f| f.text(key)).filter(|t| !t.is_empty()).unwrap_or_else(|| d.to_string());
        let rows = vec![
            FRow::head(&self.net_state_text()),
            FRow::note("Board size, komi, rules and handicap come from the host's New Game settings. Over the local network or Tailscale the guest types the host's address.", 44),
            FRow::field("name", "Your name", &keep("name", &name)),
            FRow::secret("pw", "Game password (blank = open game)"),
            FRow::field("hport", "Host: TCP port", &keep("hport", &DEFAULT_PORT.to_string())),
            FRow::choice("hcol", "Host: your colour", vec!["Black".into(), "White".into(), "Random".into()], vec!["B".into(), "W".into(), "R".into()], 0),
            FRow::button("host", "Host a game"),
            FRow::field("jhost", "Join: address", &keep("jhost", "127.0.0.1")),
            FRow::field("jport", "Join: TCP port", &keep("jport", &DEFAULT_PORT.to_string())),
            FRow::button("join", "Join the game"),
            FRow::field("chat", "Chat (Enter sends)", ""),
            FRow::button("chatsend", "Send (Enter)"),
        ];
        Form { id: FormId::Network, title: "Network game".into(), rows, buttons: vec!["Leave the network game".into(), "Close".into()], w: 700 }
    }

    fn build_learn(&self) -> Form {
        let mut rows = vec![FRow::head("Lessons (q5Go's tutorial: each step is explained in the comments)")];
        for (i, pair) in LESSONS.chunks(2).enumerate() {
            let a = format!("{}. {}", i * 2 + 1, pair[0].0);
            let b = pair.get(1).map(|p| format!("{}. {}", i * 2 + 2, p.0)).unwrap_or_default();
            rows.push(FRow::buttons2(&format!("lesson{i}"), &a, &b));
        }
        rows.push(FRow::head("Problems (KaTrain reads each one as a local fight; its solution and the book's are hidden until you ask)"));
        let set = if self.learn.set.is_empty() { "easy".to_string() } else { self.learn.set.clone() };
        let ids: Vec<String> = PROBLEM_SETS.iter().map(|p| p.0.to_string()).collect();
        let n = self.learn_problem_count(&set);
        rows.push(FRow::choice("set", "Problem set", PROBLEM_SETS.iter().map(|p| p.1.to_string()).collect(), ids.clone(), ids.iter().position(|s| *s == set).unwrap_or(0)));
        rows.push(FRow::field("number", &format!("Problem number (of {n})"), &(self.learn.index + 1).to_string()));
        rows.push(FRow::buttons2("p1", "Open", "KaTrain's solution"));
        rows.push(FRow::buttons2("p2", "Previous", "Next"));
        rows.push(FRow::button("book", "Book solution"));
        rows.push(FRow::note("Problems: Go Game Guru's Weekly Go Problems (CC BY-NC-SA 4.0) and the Xuanxuan Qijing (1349) from MyGoGrinder. Lessons: q5Go by Bernd Schmidt (GPL-2).", 44));
        Form { id: FormId::Learn, title: "Learn: lessons and problems".into(), rows, buttons: vec!["Close".into()], w: 780 }
    }

    fn build_aids_used(&self) -> Form {
        let mut rows = vec![FRow::head("Who had which aid on, and when")];
        for l in self.aids_used_rows() {
            let h = 30 + 24 * (l.chars().count() as i32 / 80);
            rows.push(FRow::note(&l, h));
        }
        Form { id: FormId::AidsUsed, title: "Aids used".into(), rows, buttons: vec!["Close".into()], w: 780 }
    }

    fn build_report(&self, filter: Option<[f64; 2]>) -> Form {
        let thresholds = self.cfg.trainer_thresholds();
        let rep = game_report(&self.game, &thresholds, filter);
        let mut rows = vec![FRow::buttons("f", &["Entire Game", "Opening", "Midgame", "Endgame"])];
        rows.push(FRow::button("llm", "Language-model commentary on this game"));
        if self.aids_used_ready() {
            rows.push(FRow::button("aids", crate::AIDS_USED_MENU));
        }
        rows.push(FRow::note(&crate::commentary_ui::help(self.commentary_backend()), 40));
        let Ok(rep) = rep else {
            rows.push(FRow::note("The game has no analysis yet: tick an aid or use Analyze the whole line.", 40));
            if let Some([b, w]) = go::timelimit::side_limits_from_tree(&self.game.tree) {
                rows.push(FRow::note(&format!("Time handicap: {}.", go::timelimit::sides_text(&b, &w)), 30));
            }
            return Form { id: FormId::Report, title: i18n::tr("analysis:report"), rows, buttons: vec!["Close".into()], w: 780 };
        };
        let name = |c: Colour| {
            let p = self.player(c);
            let n = self.game.tree.node(0).get(if c == Colour::B { "PB" } else { "PW" }).unwrap_or("").to_string();
            let nm = if !p.ai && !n.is_empty() { n } else { i18n::tr(if p.ai { &p.strategy } else { "game:normal" }) };
            let rank = if p.ai { Some(rank_label(self.ai_rank(c))) } else { self.game.tree.node(0).get(if c == Colour::B { "BR" } else { "WR" }).map(|s| s.to_string()) };
            format!("{}  {}{}", if c == Colour::B { "B" } else { "W" }, nm, rank.filter(|r| !r.is_empty()).map(|r| format!(" ({r})")).unwrap_or_default())
        };
        let mut r = FRow::base(10, "", &name(Colour::B));
        r.text = name(Colour::W);
        r.h = 36;
        rows.push(r);
        if let Some([b, w]) = go::timelimit::side_limits_from_tree(&self.game.tree) {
            rows.push(FRow::note(&format!("Time handicap: {}.", go::timelimit::sides_text(&b, &w)), 30));
        }
        let better = Color::from_rgb_f32(0.2, 0.5, 0.1);
        let worse = Color::from_rgb_f32(0.8, 0.4, 0.2);
        rows.push(FRow::head_c(&i18n::tr("header:keystats")));
        let stat = |label: &str, fmt: &dyn Fn(f64) -> String, get: &dyn Fn(&go::report::SideStats) -> f64, scale: f64, more_is_better: bool| {
            let (b, w) = (rep.stats[0].as_ref().map(get), rep.stats[1].as_ref().map(get));
            let b_better = match (b, w) {
                (Some(b), Some(w)) => (b < w) ^ more_is_better,
                _ => false,
            };
            let mut r = FRow::base(5, "", label);
            r.h = 54;
            r.secret = true;
            r.text = b.map(fmt).unwrap_or_default();
            r.text2 = w.map(fmt).unwrap_or_default();
            r.fa = (b.unwrap_or(0.0) / scale).clamp(0.0, 1.0) as f32;
            r.fb = (w.unwrap_or(0.0) / scale).clamp(0.0, 1.0) as f32;
            r.col = if b_better { better } else { worse };
            r.col2 = if b_better { worse } else { better };
            r
        };
        rows.push(stat(&i18n::tr("stat:accuracy"), &|v| format!("{v:.1}"), &|s| s.accuracy, 100.0, true));
        rows.push(stat(&i18n::tr("stat:meanpointloss"), &|v| format!("{v:.2}"), &|s| s.mean_ptloss, 5.0, false));
        rows.push(stat(&i18n::tr("stat:aitopmove"), &|v| format!("{:.1}%", v * 100.0), &|s| s.ai_top_move, 1.0, true));
        rows.push(stat(&i18n::tr("stat:aitop5"), &|v| format!("{:.1}%", v * 100.0), &|s| s.ai_top5_move, 1.0, true));
        let mut hd = FRow::base(5, "", &i18n::tr("stats:pointslost"));
        hd.text = i18n::tr("header:num moves");
        hd.text2 = i18n::tr("header:num moves");
        hd.checked = true;
        hd.secret = true;
        hd.h = 40;
        hd.col = Color::from_argb_u8(0, 0, 0, 0);
        rows.push(hd);
        let colors = crate::view::eval_colors();
        let labels: Vec<String> = thresholds.iter().map(|pt| if *pt > 0.0 { format!("≥ {pt}") } else { format!("< {}", thresholds[thresholds.len().saturating_sub(2)]) }).collect();
        let nb = rep.player_ptloss[0].len() as f64 + 1e-6;
        let nw = rep.player_ptloss[1].len() as f64 + 1e-6;
        for (i, h) in rep.histogram.iter().enumerate() {
            let k = thresholds.len() - 1 - i;
            let c = colors[k.min(colors.len() - 1)];
            let mut r = FRow::base(5, "", &labels[k]);
            r.text = h[0].to_string();
            r.text2 = h[1].to_string();
            r.fa = (h[0] as f64 / nb) as f32;
            r.fb = (h[1] as f64 / nw) as f32;
            r.col = Color::from_rgb_f32(c[0] * 0.75, c[1] * 0.75, c[2] * 0.75);
            r.col2 = r.col;
            r.h = 54;
            rows.push(r);
        }
        Form { id: FormId::Report, title: i18n::tr("analysis:report"), rows, buttons: vec!["Close".into()], w: 780 }
    }

    pub fn form_edit(&mut self, row: usize, text: &str) {
        if let Some(r) = self.form.as_mut().and_then(|f| f.rows.get_mut(row)) {
            r.text = text.to_string();
        }
    }

    pub fn form_choice(&mut self, row: usize, delta: i32) {
        let Some(f) = self.form.as_mut() else { return };
        let Some(r) = f.rows.get_mut(row) else { return };
        if r.opts.is_empty() {
            return;
        }
        let n = r.opts.len() as i32;
        let was = r.sel;
        r.sel = (r.sel as i32 + delta).rem_euclid(n) as usize;
        r.text = r.opts[r.sel].clone();
        let (id, key) = (f.id, r.key.clone());
        match (id, key.as_str()) {
            (FormId::Players, k) => self.players_apply(k),
            (FormId::NewGame, k) => self.ng_choice(k),
            (FormId::Clock, "hcap") => {
                let old = self.form.clone();
                self.form = Some(self.build_clock_keep(old.as_ref()));
            }
            (FormId::Settings, k) => self.config_choice(k, was),
            (FormId::Ai, "strategy") => {
                let s = self.form.as_ref().map(|f| f.val("strategy")).unwrap_or_default();
                self.form = Some(self.build_ai(Some(&s)));
            }
            (FormId::Learn, "set") => {
                let set = self.form.as_ref().map(|f| f.val("set")).unwrap_or_default();
                self.learn.set = set.clone();
                self.learn.index = 0;
                let nf = self.build_learn();
                self.form = Some(nf);
            }
            _ => {}
        }
    }

    pub fn form_pick_strategy(&mut self, strategy: &str) {
        if self.form.as_ref().is_some_and(|f| f.id == FormId::Ai) {
            self.form = Some(self.build_ai(Some(strategy)));
        }
    }

    pub fn form_toggle(&mut self, row: usize) {
        let Some(f) = self.form.as_mut() else { return };
        let Some(r) = f.rows.get_mut(row) else { return };
        r.checked = !r.checked;
        if f.id == FormId::Ai {
            self.ai_refresh_rank();
        }
    }

    pub fn form_action(&mut self, a: usize) {
        let (row, which) = (a / 8, a % 8);
        let Some(f) = self.form.clone() else { return };
        let Some(r) = f.rows.get(row) else { return };
        let key = r.key.clone();
        match f.id {
            FormId::Network => match key.as_str() {
                "host" => {
                    let port: u16 = f.text("hport").trim().parse().unwrap_or(DEFAULT_PORT);
                    match self.net_host(f.text("name").trim(), port, &f.val("hcol"), f.text("pw").trim(), "0.0.0.0") {
                        Ok(_) => self.close_form(),
                        Err(e) => self.dialog_error = e,
                    }
                }
                "chatsend" => self.form_chat_send(),
                "join" => {
                    let port: u16 = f.text("jport").trim().parse().unwrap_or(DEFAULT_PORT);
                    match self.net_join(f.text("name").trim(), f.text("jhost").trim(), port, f.text("pw").trim()) {
                        Ok(_) => self.close_form(),
                        Err(e) => self.dialog_error = e,
                    }
                }
                _ => {}
            },
            FormId::Learn => {
                let set = f.val("set");
                let number: i64 = f.text("number").trim().parse::<i64>().unwrap_or(1) - 1;
                let res = if let Some(i) = key.strip_prefix("lesson").and_then(|k| k.parse::<usize>().ok()) {
                    self.learn_open_lesson(i * 2 + which)
                } else {
                    match (key.as_str(), which) {
                        ("p1", 0) => self.learn_open_problem(&set, number, false),
                        ("p1", _) => {
                            self.close_form();
                            self.learn_show_solution();
                            Ok(())
                        }
                        ("p2", 0) => self.learn_open_problem(&set, number - 1, false),
                        ("p2", _) => self.learn_open_problem(&set, number + 1, false),
                        ("book", _) => self.learn_open_problem(&set, number, true),
                        _ => Ok(()),
                    }
                };
                match res {
                    Ok(()) => self.close_form(),
                    Err(e) => self.dialog_error = e,
                }
            }
            FormId::NewGame => self.ng_action(&key, which),
            FormId::TreeMenu => {
                if let Some(n) = self.tree_ctx.take() {
                    self.tree_branch_action(&key, n);
                }
                self.close_form();
            }
            FormId::Report if key == "aids" => self.open_form(FormId::AidsUsed),
            FormId::Report if key == "llm" => {
                self.ask_commentary();
            }
            FormId::Report => {
                let flt = match which {
                    0 => None,
                    1 => Some([0.0, 0.14]),
                    2 => Some([0.14, 0.4]),
                    _ => Some([0.4, 10.0]),
                };
                self.form = Some(self.build_report(flt));
            }
            _ => {}
        }
    }

    pub fn form_accepted(&mut self, row: usize) {
        let Some(f) = self.form.clone() else { return };
        if f.id == FormId::Network && f.rows.get(row).is_some_and(|r| r.key == "chat") {
            self.form_chat_send();
        }
    }

    pub fn form_chat_send(&mut self) {
        let Some(f) = self.form.clone().filter(|f| f.id == FormId::Network) else { return };
        let t = f.text("chat");
        if !t.trim().is_empty() {
            self.net_chat(t.trim());
        }
        if let Some(r) = self.form.as_mut().and_then(|f| f.row_mut("chat")) {
            r.text.clear();
        }
    }

    pub fn form_button(&mut self, i: usize) {
        let Some(f) = self.form.clone() else { return };
        self.dialog_error.clear();
        match (f.id, i) {
            (FormId::Players, 0) => self.open_form(FormId::Ai),
            (FormId::Players, 1) => {
                let (b, w) = (self.players[0].clone(), self.players[1].clone());
                self.players = [w, b];
                self.after_player_change();
                let nf = self.build_players();
                self.form = Some(nf);
            }
            (FormId::Ai, 0) => self.ai_apply(&f),
            (FormId::Clock, 0) => self.clock_apply(&f),
            (FormId::Teacher, 0) => self.teacher_apply(&f),
            (FormId::Settings, 0) => self.config_apply(&f),
            (FormId::NewGame, 0) => self.ng_apply(&f),
            (FormId::SaveAs, 0) => self.save_as_apply(&f),
            (FormId::ReAnalyze, 0) => self.reanalyze_apply(&f),
            (FormId::Tsumego, 0) => self.tsumego_apply(&f),
            (FormId::Recovery, 0) => {
                self.close_form();
                self.restart_engine();
            }
            (FormId::Recovery, 1) => {
                self.close_form();
                self.open_form(FormId::Settings);
            }
            (FormId::Network, 0) => {
                self.net_leave();
                self.pad_owners.reset();
                self.keys_off = self.pad_owners.keys_elsewhere();
                self.seat_title.clear();
                self.net_status("Left the network game", false);
                self.close_form();
            }
            _ => self.close_form(),
        }
    }

    fn ai_apply(&mut self, f: &Form) {
        match self.ai_collect(f) {
            Ok(s) => {
                let strat = f.val("strategy");
                self.cfg.set_ai(&strat, s);
                let _ = self.cfg.save();
                self.close_form();
            }
            Err(e) => self.dialog_error = e,
        }
    }

    fn clock_apply(&mut self, f: &Form) {
        if self.net_guest() {
            self.close_form();
            return;
        }
        let main: Result<f64, _> = f.text("main").trim().parse();
        let (len, per, min) = (f.text("len").trim().parse::<i64>(), f.text("periods").trim().parse::<i64>(), f.text("min").trim().parse::<i64>());
        let (cst, cmin) = (f.text("cstones").trim().parse::<i64>(), f.text("cmin").trim().parse::<f64>());
        let (Ok(cst), Ok(cmin)) = (cst, cmin) else {
            self.dialog_error = "The clock settings must be numbers".into();
            return;
        };
        if cst < 1 || cmin <= 0.0 {
            self.dialog_error = "A Canadian period needs at least one stone and some minutes".into();
            return;
        }
        let hcol = f.val("hcap");
        let hcol = if hcol == "B" || hcol == "W" { Some(hcol) } else { None };
        let mut hvals = None;
        if hcol.is_some() {
            let hm = f.text("hmain").trim().parse::<f64>();
            let (hl, hp, hcs) = (f.text("hlen").trim().parse::<i64>(), f.text("hperiods").trim().parse::<i64>(), f.text("hcstones").trim().parse::<i64>());
            let hcm = f.text("hcmin").trim().parse::<f64>();
            let (Ok(hm), Ok(hl), Ok(hp), Ok(hcs), Ok(hcm)) = (hm, hl, hp, hcs, hcm) else {
                self.dialog_error = "The clock settings must be numbers".into();
                return;
            };
            if hm < 0.0 || hl < 1 || hp < 1 {
                self.dialog_error = "The other time needs a main time of 0 or more and at least one byo-yomi period of 1 second or more".into();
                return;
            }
            if hcs < 1 || hcm <= 0.0 {
                self.dialog_error = "A Canadian period needs at least one stone and some minutes".into();
                return;
            }
            hvals = Some((hm, hl, hp, hcs, hcm));
        }
        match (main, len, per, min) {
            (Ok(m), Ok(l), Ok(p), Ok(u)) => {
                self.cfg.set("timer/handicap_on", json!(hcol.is_some()));
                if let (Some(c), Some((hm, hl, hp, hcs, hcm))) = (&hcol, hvals) {
                    self.cfg.set("timer/handicap_colour", json!(c));
                    self.cfg.set("timer/handicap_main_time", json!(hm));
                    self.cfg.set("timer/handicap_byo_length", json!(hl));
                    self.cfg.set("timer/handicap_byo_periods", json!(hp));
                    self.cfg.set("timer/handicap_canadian_stones", json!(hcs));
                    self.cfg.set("timer/handicap_canadian_minutes", json!(hcm));
                }
                self.cfg.set("timer/kind", json!(f.val("kind")));
                self.cfg.set("timer/canadian_stones", json!(cst));
                self.cfg.set("timer/canadian_minutes", json!(cmin));
                self.cfg.set("timer/main_time", json!(m));
                self.cfg.set("timer/byo_length", json!(l));
                self.cfg.set("timer/byo_periods", json!(p));
                self.cfg.set("timer/minimal_use", json!(u));
                let _ = self.cfg.save();
                self.close_form();
                if self.net_in_game() {
                    self.net_status("The new clock takes effect from the next network game.", false);
                    return;
                }
                self.timer.reset();
                if self.play_mode == 0 {
                    self.stamp_clock();
                }
                if self.net.as_ref().is_some_and(|n| n.link.is_host) {
                    self.room_settings_changed();
                }
            }
            _ => self.dialog_error = "The clock settings must be numbers".into(),
        }
    }

    fn teacher_apply(&mut self, f: &Form) {
        let thr = parse_list(&f.text("thr"), 6, "Point loss thresholds");
        let und = parse_list(&f.text("undo"), 6, "Number of undos");
        let dots = parse_bool_list(&f.text("dots"), 6, "Show dots");
        let save = parse_bool_list(&f.text("save"), 6, "Save feedback");
        let (low, last) = (f.text("low").trim().parse::<i64>(), f.text("last").trim().parse::<i64>());
        match (thr, und, dots, save, low, last) {
            (Ok(t), Ok(u), Ok(d), Ok(s), Ok(l), Ok(n)) => {
                let c = &mut self.cfg;
                c.set("trainer/eval_thresholds", json!(t));
                c.set("trainer/num_undo_prompts", json!(u));
                c.set("trainer/show_dots", json!(d));
                c.set("trainer/save_feedback", json!(s));
                c.set("trainer/low_visits", json!(l));
                c.set("trainer/eval_on_show_last", json!(n));
                c.set("trainer/theme", json!(f.val("theme")));
                c.set("trainer/top_moves_show", json!(f.val("top1")));
                c.set("trainer/top_moves_show_secondary", json!(f.val("top2")));
                c.set("trainer/show_move_numbers", json!(f.checked("nums")));
                c.set("trainer/eval_show_ai", json!(f.checked("ai")));
                c.set("trainer/extra_precision", json!(f.checked("prec")));
                c.set("trainer/save_analysis", json!(f.checked("cache")));
                self.aids.nums = f.checked("nums");
                let _ = self.cfg.save();
                self.close_form();
            }
            (Err(e), ..) | (_, Err(e), ..) | (_, _, Err(e), ..) | (_, _, _, Err(e), ..) => self.dialog_error = e,
            _ => self.dialog_error = "Visits and the number of dots must be whole numbers".into(),
        }
    }
}
