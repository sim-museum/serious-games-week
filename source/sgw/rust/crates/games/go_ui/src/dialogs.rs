// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use super::*;
use go::config::Config;
use go::i18n::{Arg, LANGUAGES};

const RULESETS: [&str; 7] = ["japanese", "chinese", "korean", "aga", "tromp-taylor", "new zealand", "stone_scoring"];
const PAGES: [&str; 4] = ["Engine files", "General", "Engine settings", "Files and new games"];

pub fn strip_markup(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('[') {
        out.push_str(&rest[..i]);
        match rest[i..].find(']') {
            Some(j) => {
                let tag = &rest[i + 1..i + j];
                let known = tag.starts_with("color=") || tag.starts_with("ref=") || matches!(tag, "/color" | "/ref" | "u" | "/u" | "b" | "/b");
                if !known {
                    out.push_str(&rest[i..=i + j]);
                }
                rest = &rest[i + j + 1..];
            }
            None => {
                out.push_str(&rest[i..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

fn ng_single(f: &Form) -> bool {
    (f.val("b_type") == "ai") != (f.val("w_type") == "ai")
}

fn home_dir_opt() -> Option<std::path::PathBuf> {
    iq_common::files::home_dir()
}

fn expand(p: &str) -> String {
    match p.strip_prefix("~/") {
        Some(r) => std::env::var("HOME").map(|h| format!("{h}/{r}")).unwrap_or_else(|_| p.to_string()),
        None => p.to_string(),
    }
}

fn stamp() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (h, m, s) = ((secs % 86400) / 3600, (secs % 3600) / 60, secs % 60);
    format!("{} {h:02} {m:02} {s:02}", crate::today())
}

impl App {
    fn ng_players(&self, old: Option<&Form>) -> Vec<FRow> {
        let strat: Vec<String> = strategies().iter().map(|s| i18n::tr(s)).collect();
        let strat_ids: Vec<String> = strategies().iter().map(|s| s.to_string()).collect();
        let mut rows = vec![];
        for (c, name) in [(Colour::B, "Black"), (Colour::W, "White")] {
            let k = if c == Colour::B { "b" } else { "w" };
            let p = self.player(c).clone();
            let ai = old.map_or(p.ai, |f| f.val(&format!("{k}_type")) == "ai");
            rows.push(FRow::head(name));
            rows.push(FRow::choice(&format!("{k}_type"), "Player type", vec![i18n::tr("player:human"), i18n::tr("player:ai")], vec!["human".into(), "ai".into()], usize::from(ai)));
            if ai {
                let want = old.and_then(|f| f.row(&format!("{k}_sub")).filter(|_| f.val(&format!("{k}_type")) == "ai").map(|r| r.val())).unwrap_or(p.strategy.clone());
                rows.push(FRow::choice(&format!("{k}_sub"), "AI strategy", strat.clone(), strat_ids.clone(), strat_ids.iter().position(|s| *s == want).unwrap_or(0)));
            } else {
                let teach = old.and_then(|f| f.row(&format!("{k}_sub")).filter(|_| f.val(&format!("{k}_type")) == "human").map(|r| r.val() == "teach")).unwrap_or(p.teaching);
                rows.push(FRow::choice(&format!("{k}_sub"), "Game type", vec![i18n::tr("game:normal"), i18n::tr("game:teach")], vec!["normal".into(), "teach".into()], usize::from(teach)));
            }
        }
        rows
    }

    pub(crate) fn build_new_game(&self, old: Option<&Form>) -> Form {
        if self.net_guest() {
            let (w, h) = self.game.board_size().unwrap_or((19, 19));
            let size = if w == h { w.to_string() } else { format!("{w}:{h}") };
            let ha = match self.game.tree.handicap() {
                0 => self.game.tree.node(0).get_list("AB").len() as i64,
                h => h,
            };
            let rows = vec![
                FRow::note("Set by the host.", 30),
                FRow::value("size", &i18n::tr("board size"), &size),
                FRow::value("komi", &i18n::tr("komi"), &num_text(&json!(self.game.komi()))),
                FRow::value("rules", &i18n::tr("ruleset"), &self.game.tree.ruleset()),
                FRow::value("ha", &i18n::tr("handicap"), &ha.to_string()),
            ];
            return Form { id: FormId::NewGame, title: i18n::tr("New Game title"), rows, buttons: vec!["Close".into()], w: 820 };
        }
        let c = &self.cfg;
        let mode = old.map_or("new".to_string(), |f| f.val("mode"));
        let (edit, setup) = (mode == "edit", mode == "setup");
        let single = old.map_or(self.is_single(), ng_single);
        let net = self.net.is_some();
        let sec = if net { "net" } else { crate::single::board_section(single) };
        let small = single || net;
        let ck = |k: &str| format!("{sec}/{k}");
        let old_board = old.and_then(|f| f.row("size")).and_then(|r| r.orig.as_ref()).and_then(|v| v.as_bool());
        let stale = old_board.is_some_and(|was| was != single);
        let old = if stale {
            old.map(|f| {
                let mut f = f.clone();
                f.rows.retain(|r| !matches!(r.key.as_str(), "size" | "komi" | "ha"));
                f
            })
        } else {
            old.cloned()
        };
        let old = old.as_ref();
        let root = self.game.tree.node(0);
        let name = |k: &str| root.get(k).filter(|n| !n.contains(go::sgf::SGF_INTERNAL_COMMENTS_MARKER)).unwrap_or("").to_string();
        let mut rows = vec![FRow::choice("mode", "", vec![i18n::tr("newgame"), i18n::tr("editgame"), i18n::tr("setupposition")], vec!["new".into(), "edit".into(), "setup".into()], usize::from(edit) + 2 * usize::from(setup))];
        rows.extend(self.ng_players(old));
        let keep = |key: &str, d: String| old.and_then(|f| f.row(key).map(|r| r.text.clone())).unwrap_or(d);
        rows.push(FRow::field("name_b", &format!("{} - {}", i18n::tr("player names"), i18n::tr("black player name hint")), &keep("name_b", if edit { name("PB") } else { String::new() })));
        rows.push(FRow::field("name_w", &format!("{} - {}", i18n::tr("player names"), i18n::tr("white player name hint")), &keep("name_w", if edit { name("PW") } else { String::new() })));
        let rules = old.map(|f| f.val("rules")).unwrap_or_else(|| match self.game.rules() {
            Rules::Name(n) => n,
            _ => c.s(&ck("rules"), "japanese"),
        });
        rows.push(FRow::choice("rules", &i18n::tr("ruleset"), RULESETS.iter().map(|s| s.to_string()).collect(), RULESETS.iter().map(|s| s.to_string()).collect(), RULESETS.iter().position(|s| *s == rules).unwrap_or(0)));
        let komi_default = if (old.is_some() && !stale) || edit { num_text(&json!(self.game.komi())) } else { num_text(&json!(c.f(&ck("komi"), if small { 7.5 } else { 6.5 }))) };
        rows.push(FRow::field("komi", &i18n::tr("komi"), &keep("komi", komi_default)));
        rows.push(FRow::buttons("kq", &["0.5", "6.5", "7.5"]));
        if !edit {
            let mut size_row = FRow::field("size", &format!("{} ({})", i18n::tr("board size"), i18n::tr("non square board hint")), &keep("size", c.s(&ck("size"), if small { "7" } else { "19" })));
            size_row.orig = Some(json!(single));
            rows.push(size_row);
            rows.push(FRow::buttons("sq", &["7", "9", "13", "19"]));
            rows.push(FRow::field("ha", &i18n::tr("handicap"), &keep("ha", format!("{}", c.f(&ck("handicap"), 0.0) as i64))));
            rows.push(FRow::buttons("hq", &["0", "2", "9"]));
            if !setup {
                let mut t = FRow::tick("clear", &i18n::tr("clear cache"), old.map_or(false, |f| f.checked("clear")));
                t.h = 36;
                rows.push(t);
            }
        }
        if setup {
            rows.push(FRow::note(&i18n::tr("setup position explanation"), 60));
            rows.push(FRow::field("setup_advantage", &format!("{} (-150 .. 150)", i18n::tr("setup position black score")), &keep("setup_advantage", format!("{}", c.f("game/setup_advantage", 20.0) as i64))));
            rows.push(FRow::field("setup_move", &format!("{} (50 .. 250)", i18n::tr("setup position move number")), &keep("setup_move", format!("{}", c.f("game/setup_move", 100.0) as i64))));
        }
        let go_label = i18n::tr(if edit { "editgame" } else if setup { "setupposition" } else { "newgame" });
        Form { id: FormId::NewGame, title: i18n::tr("New Game title"), rows, buttons: vec![go_label, "Cancel".into()], w: 820 }
    }

    pub(crate) fn ng_choice(&mut self, key: &str) {
        if matches!(key, "mode" | "b_type" | "w_type") {
            let old = self.form.clone();
            self.form = Some(self.build_new_game(old.as_ref()));
        }
    }

    pub(crate) fn ng_action(&mut self, key: &str, which: usize) {
        let Some(f) = self.form.as_mut() else { return };
        let set = |f: &mut Form, k: &str, v: &str| {
            if let Some(r) = f.row_mut(k) {
                r.text = v.to_string();
            }
        };
        match key {
            "kq" => set(f, "komi", ["0.5", "6.5", "7.5"][which.min(2)]),
            "sq" => {
                let v = ["7", "9", "13", "19"][which.min(3)];
                set(f, "size", v);
                if f.text("ha").trim() == "0" || f.text("ha").trim().is_empty() {
                    let k = f.text("komi").trim().to_string();
                    if v == "7" && k == "6.5" {
                        set(f, "komi", "7.5");
                    } else if v != "7" && k == "7.5" {
                        set(f, "komi", "6.5");
                    }
                }
            }
            "hq" => {
                let v = ["0", "2", "9"][which.min(2)];
                set(f, "ha", v);
                let even = if f.text("size").trim() == "7" { "7.5" } else { "6.5" };
                set(f, "komi", if v == "0" { even } else { "0.5" });
            }
            _ => {}
        }
    }

    pub(crate) fn ng_apply(&mut self, f: &Form) {
        if self.net_guest() {
            self.close_form();
            return;
        }
        let edit = f.val("mode") == "edit";
        let setup = f.val("mode") == "setup";
        let komi: f64 = match f.text("komi").trim().parse() {
            Ok(k) => k,
            Err(_) => {
                self.dialog_error = format!("Komi must be a number, not \"{}\"", f.text("komi"));
                return;
            }
        };
        let rules = f.val("rules");
        let (size, ha) = if edit {
            (String::new(), 0)
        } else {
            let ha: i64 = match f.text("ha").trim().parse() {
                Ok(h) if (0..=9).contains(&h) => h,
                _ => {
                    self.dialog_error = "The handicap is a whole number from 0 to 9".into();
                    return;
                }
            };
            let size = f.text("size").trim().to_string();
            let ok = size.split(':').all(|p| p.parse::<i32>().is_ok_and(|v| (2..=19).contains(&v))) && size.split(':').count() <= 2;
            if !ok {
                self.dialog_error = "Board size: 2 to 19, or x:y for a non-square board".into();
                return;
            }
            (size, ha)
        };
        let mut setup_vals = (0i64, 0i64);
        if setup {
            let adv = f.text("setup_advantage").trim().parse::<i64>().ok().filter(|v| (-150..=150).contains(v));
            let mv = f.text("setup_move").trim().parse::<i64>().ok().filter(|v| (50..=250).contains(v));
            match (adv, mv) {
                (Some(a), Some(m)) => setup_vals = (a, m),
                _ => {
                    self.dialog_error = "Target score: a whole number from -150 to 150; move number: 50 to 250".into();
                    return;
                }
            }
        }
        if self.net.is_some() && !edit {
            match self.net_new_game_settings(&size, komi, ha, &rules) {
                Ok(()) => self.close_form(),
                Err(e) => self.dialog_error = e,
            }
            return;
        }
        for c in [Colour::B, Colour::W] {
            let k = if c == Colour::B { "b" } else { "w" };
            let ai = f.val(&format!("{k}_type")) == "ai";
            let sub = f.val(&format!("{k}_sub"));
            if ai {
                self.set_player(c, true, false, Some(&sub));
            } else {
                self.set_player(c, false, sub == "teach", None);
            }
        }
        self.remember_single_sides();
        if !edit {
            let sec = crate::single::board_section(self.is_single());
            self.cfg.set(&format!("{sec}/size"), json!(size));
            self.cfg.set(&format!("{sec}/komi"), json!(komi));
            self.cfg.set(&format!("{sec}/handicap"), json!(ha));
            self.cfg.set(&format!("{sec}/rules"), json!(rules));
            let _ = self.cfg.save();
            if !setup && f.checked("clear") {
                self.restart_engine();
            }
            let km = format!("{komi}");
            let props = [("SZ", size.as_str()), ("KM", km.as_str()), ("RU", rules.as_str())];
            match Game::new_game(&props, ha) {
                Ok(g) => {
                    self.multiplayer_aids_back();
                    self.replace_game(g)
                }
                Err(e) => {
                    self.dialog_error = e.to_string();
                    return;
                }
            }
            if setup {
                self.cfg.set("game/setup_advantage", json!(setup_vals.0));
                self.cfg.set("game/setup_move", json!(setup_vals.1));
                let _ = self.cfg.save();
                self.selfplay_setup(setup_vals.1 as i32, setup_vals.0 as f64);
            }
        } else {
            let root_ru = match self.game.rules() {
                Rules::Name(n) => n,
                _ => String::new(),
            };
            let mut changed = false;
            if root_ru != rules {
                self.game.tree.set_property(0, "RU", vec![rules.clone()]);
                changed = true;
            }
            if (self.game.komi() - komi).abs() > 1e-9 {
                self.game.tree.set_property(0, "KM", vec![format!("{komi}")]);
                changed = true;
            }
            if changed {
                for id in 0..self.game.tree.nodes.len() {
                    self.game.tree.clear_analysis(id);
                }
                if let Some(an) = &self.analyzer {
                    an.new_game();
                }
                self.request_analysis();
            }
        }
        for (k, prop) in [("name_b", "PB"), ("name_w", "PW")] {
            let n = f.text(k).trim().to_string();
            if n.is_empty() {
                self.game.tree.nodes[0].properties.shift_remove(prop);
            } else {
                self.game.tree.set_property(0, prop, vec![n]);
            }
        }
        if edit {
            self.net_send_info();
        }
        self.close_form();
    }

    pub(crate) fn earlier_sgf_dirs(&self) -> Vec<std::path::PathBuf> {
        let mut v: Vec<std::path::PathBuf> = home_dir_opt().into_iter().collect();
        v.push("./sgfout".into());
        for k in ["general/sgf_save", "general/sgf_load"] {
            let f = self.cfg.s(k, "");
            if !f.is_empty() {
                v.push(expand(&f).into());
            }
        }
        v
    }

    pub(crate) fn open_save_browser(&mut self, save_as: bool) {
        use iq_common::files::{FileBrowser, Mode, home_dir, places_with_earlier};
        let start = if save_as {
            let folder = self.save_folder();
            let file = self.suggested_filename();
            std::path::PathBuf::from(expand(&folder)).join(file)
        } else {
            std::path::PathBuf::from(self.last_saved.clone().unwrap_or_else(|| format!("{}/katrain_{}.sgf", self.sgf_folder(), crate::today())))
        };
        let game_dir = std::path::PathBuf::from(self.sgf_folder());
        let pl = places_with_earlier(home_dir().as_deref(), Some(("SGF folder", &game_dir)), &self.earlier_sgf_dirs(), &self.recent_dirs);
        self.fb = Some(FileBrowser::new(Mode::Save, if save_as { "Save SGF as" } else { "Save SGF" }, &start, &["sgf"], pl));
        self.fb_save_as = save_as;
        self.fb_dirty = true;
        self.dialog = 1;
        self.dialog_error.clear();
    }

    pub(crate) fn open_load_browser(&mut self) {
        use iq_common::files::{FileBrowser, Mode, home_dir, places_with_earlier};
        let game_dir = std::path::PathBuf::from(self.sgf_folder());
        let pl = places_with_earlier(home_dir().as_deref(), Some(("SGF folder", &game_dir)), &self.earlier_sgf_dirs(), &self.recent_dirs);
        self.fb = Some(FileBrowser::new(Mode::Open, "Load SGF", &game_dir, &["sgf"], pl));
        self.fb_save_as = false;
        self.fb_dirty = true;
        self.dialog = 2;
        self.dialog_error.clear();
    }

    pub(crate) fn fb_handle(&mut self, ev: iq_common::files::Event) -> Option<std::path::PathBuf> {
        let b = self.fb.as_mut()?;
        self.fb_dirty = true;
        match b.handle(ev) {
            iq_common::files::Outcome::Chosen(p) => Some(p),
            _ => None,
        }
    }

    pub(crate) fn fb_close(&mut self) {
        self.fb = None;
        self.fb_dirty = true;
        if self.dialog == 1 || self.dialog == 2 {
            self.dialog = 0;
        }
        self.dialog_error.clear();
    }

    pub fn suggested_filename(&mut self) -> String {
        self.update_root_properties();
        let clean = |s: &str| s.chars().filter(|c| !"\u{200b}\u{3164}'<>:\"/\\|?*".contains(*c)).collect::<String>();
        let name = |k: &str, d: &str| clean(self.game.tree.node(0).get(k).filter(|n| !n.is_empty()).unwrap_or(d));
        format!("{}_{} vs {} {}.sgf", go::sgf::FILE_PREFIX, name("PB", "B"), name("PW", "W"), stamp())
    }

    pub(crate) fn build_save_as(&mut self) -> Form {
        let folder = self.save_folder();
        let file = self.suggested_filename();
        let rows = vec![FRow::field("folder", "Folder", &folder), FRow::field("file", "File name", &file), FRow::note("The folder is remembered (general/sgf_save). \".sgf\" is added when missing.", 30)];
        Form { id: FormId::SaveAs, title: i18n::tr("save sgf title"), rows, buttons: vec!["Save".into(), "Cancel".into()], w: 760 }
    }

    pub(crate) fn save_as_apply(&mut self, f: &Form) {
        let (folder, mut file) = (f.text("folder").trim().to_string(), f.text("file").trim().to_string());
        if file.is_empty() {
            self.dialog_error = "Give the file a name".into();
            return;
        }
        if !file.to_lowercase().ends_with(".sgf") {
            file += ".sgf";
        }
        let dir = std::path::PathBuf::from(expand(if folder.is_empty() { "." } else { &folder }));
        let path = dir.join(&file);
        let text = match self.save_sgf_text() {
            Ok(t) => t,
            Err(e) => {
                self.dialog_error = e;
                return;
            }
        };
        if let Err(e) = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&path, text)) {
            self.dialog_error = format!("{}: {e}", path.display());
            return;
        }
        self.cfg.set("general/sgf_save", json!(folder));
        let _ = self.cfg.save();
        self.last_saved = Some(path.display().to_string());
        self.say(format!("Saved {}", path.display()), false);
        self.close_form();
    }

    pub(crate) fn build_reanalyze(&self) -> Form {
        let depth = self.game.tree.depth(self.game.current).unwrap_or(0);
        let rows = vec![
            FRow::field("visits", &i18n::tr("reanalyze max visits"), "2500"),
            FRow::tick("range", &i18n::tr("limit to moves"), false),
            FRow::field("from", &i18n::tr("from move"), &depth.to_string()),
            FRow::field("to", &i18n::tr("to move"), "999"),
            FRow::tick("mistakes", &i18n::tr("reanalyze mistakes only"), false),
        ];
        Form { id: FormId::ReAnalyze, title: i18n::tr("analysis:game"), rows, buttons: vec![i18n::tr("analysis:game"), "Cancel".into()], w: 640 }
    }

    pub(crate) fn reanalyze_apply(&mut self, f: &Form) {
        let visits = f.text("visits").trim().parse::<i64>();
        let (a, b) = (f.text("from").trim().parse::<i64>(), f.text("to").trim().parse::<i64>());
        match (visits, a, b) {
            (Ok(v), Ok(a), Ok(b)) if v >= 1 => {
                let range = f.checked("range").then_some((a.min(b), a.max(b)));
                self.analyze_game(v, range, f.checked("mistakes"));
                self.close_form();
            }
            _ => self.dialog_error = "Visits and the moves must be whole numbers".into(),
        }
    }

    pub(crate) fn build_tsumego(&self) -> Form {
        let rows = vec![FRow::field("margin", &i18n::tr("tsumego:walldistance"), "4"), FRow::tick("ko", &i18n::tr("tsumego:ko"), false)];
        Form { id: FormId::Tsumego, title: i18n::tr("analysis:tsumegoframe"), rows, buttons: vec![i18n::tr("analysis:tsumegoframe"), "Cancel".into()], w: 640 }
    }

    pub(crate) fn tsumego_apply(&mut self, f: &Form) {
        match f.text("margin").trim().parse::<i32>() {
            Ok(m) if (1..=18).contains(&m) => {
                self.tsumego_frame_here(f.checked("ko"), m);
                self.close_form();
            }
            _ => self.dialog_error = "The wall distance is a whole number from 1 to 18".into(),
        }
    }

    pub fn tsumego_frame_here(&mut self, ko: bool, margin: i32) {
        if self.game.stones().is_empty() {
            return;
        }
        let komi = self.game.komi();
        let black = self.next_player() == Colour::B;
        let (node, region) = go::tsumego::tsumego_frame_from_game(&mut self.game, komi, black, ko, margin);
        let _ = self.game.set_current_node(node);
        self.set_play_mode(1);
        if let Some(((x1, x2), (y1, y2))) = region {
            self.learn.region = Some([x1.min(x2), x1.max(x2), y1.min(y2), y1.max(y2)]);
        }
        self.after_position_change();
    }

    pub fn recovery_code(&self) -> &str {
        &self.recovery_code
    }

    pub(crate) fn build_recovery(&self) -> Form {
        let msg = self.recovery_message.clone().unwrap_or_default();
        let link = i18n::tr("menu:settings");
        let opening = i18n::trf("engine died popup opening message", &[("code", Arg::S(self.recovery_code.clone())), ("error_message", Arg::S(msg))]);
        let text = format!("{}\n\n{}", strip_markup(&opening), strip_markup(&i18n::trf("change engine suggestion", &[("link", Arg::S(link))])));
        let rows = vec![FRow::note(&text, 250)];
        Form { id: FormId::Recovery, title: i18n::tr("engine recovery"), rows, buttons: vec![i18n::tr("engine recovery: retry"), i18n::tr("menu:settings"), "Close".into()], w: 700 }
    }

    pub fn engine_recovery_check(&mut self) -> bool {
        #[cfg(windows)]
        if self.gpu_fallback() {
            return true;
        }
        if self.recovery_shown || self.form.is_some() || self.dialog != 0 {
            return false;
        }
        let died = self.analyzer.as_ref().is_some_and(|a| !a.engine.check_alive());
        if !died {
            return false;
        }
        let tail = self.analyzer.as_ref().map(|a| a.engine.stderr_tail()).unwrap_or_default();
        self.recovery_message = Some(tail.iter().rev().find(|l| !l.trim().is_empty()).cloned().unwrap_or_else(|| "the engine process ended".into()));
        self.recovery_code = self.analyzer.as_ref().and_then(|a| a.engine.exit_code()).map_or_else(|| "unknown".to_string(), |c| c.to_string());
        self.recovery_shown = true;
        self.engine_error = Some(self.recovery_message.clone().unwrap_or_default());
        self.open_form(FormId::Recovery);
        true
    }

    pub fn restart_engine(&mut self) {
        self.cancel_ai();
        if let Some(a) = self.analyzer.take() {
            a.stop();
        }
        self.engine_error = None;
        self.recovery_shown = false;
        self.say("KataGo engine restarting...", false);
        self.request_analysis();
    }

    fn scan_files(dirs: &[String], keep: &dyn Fn(&str) -> bool) -> Vec<String> {
        let mut seen = std::collections::BTreeSet::new();
        let mut out = vec![];
        for d in dirs {
            let d = expand(d);
            let p = std::path::Path::new(&d);
            let dir = if p.is_dir() { p.to_path_buf() } else { p.parent().map(|x| x.to_path_buf()).unwrap_or_default() };
            let Ok(rd) = std::fs::read_dir(&dir) else { continue };
            let mut names: Vec<_> = rd.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
            names.sort();
            for f in names {
                let n = f.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
                if keep(&n) && seen.insert(f.clone()) {
                    out.push(f.display().to_string());
                }
            }
        }
        out
    }

    fn found_row(key: &str, label: &str, found: &[String], msgid: &str) -> FRow {
        let mut opts = vec![i18n::trf(msgid, &[("num", Arg::I(found.len() as i64))])];
        let mut vals = vec![String::new()];
        for f in found {
            opts.push(f.rsplit('/').next().unwrap_or(f).to_string());
            vals.push(f.clone());
        }
        FRow::choice(key, label, opts, vals, 0)
    }

    pub(crate) fn config_draft_or_new(&mut self) -> Config {
        self.cfg_draft.clone().unwrap_or_else(|| self.cfg.clone())
    }

    fn engine_dirs(c: &Config) -> Vec<String> {
        let mut dirs = vec![c.s("engine/katago", ""), c.s("engine/model", ""), c.s("engine/humanlike_model", ""), "~/.katrain".to_string()];
        if let Some(r) = crate::engine::sgw_root() {
            dirs.push(r.join("THU/katago").display().to_string());
            dirs.push(r.join("THU/katago-cpu").display().to_string());
        }
        dirs
    }

    pub(crate) fn build_config(&self, page: usize, c: &Config) -> Form {
        let mut rows = vec![FRow::choice("page", "Settings", PAGES.iter().map(|s| s.to_string()).collect(), PAGES.iter().map(|s| s.to_string()).collect(), page)];
        let num = |k: &str, d: f64| num_text(&json!(c.f(k, d)));
        let int = |k: &str, d: f64| format!("{}", c.f(k, d) as i64);
        match page {
            0 => {
                let backend = match c.s("engine/backend", "").as_str() {
                    "remote" => "remote",
                    "custom" => "custom",
                    _ => "local",
                };
                let tabs = ["local", "remote", "custom"];
                let tab_names: Vec<String> = tabs.iter().map(|t| i18n::tr(&format!("engine:tab:{t}"))).collect();
                rows.push(FRow::note(&i18n::tr("engine:backend:note"), 54));
                rows.push(FRow::choice("backend", &i18n::tr("katago settings"), tab_names, tabs.iter().map(|s| s.to_string()).collect(), tabs.iter().position(|t| *t == backend).unwrap_or(0)));
                match backend {
                    "local" => {
                        let dirs = Self::engine_dirs(c);
                        let kata = Self::scan_files(&dirs, &|n| n.starts_with("katago") && !n.ends_with(".zip") && !n.ends_with(".cfg") && !n.ends_with(".gz") && !n.contains('.'));
                        let models = Self::scan_files(&dirs, &|n| n.ends_with(".bin.gz") || n.ends_with(".txt.gz"));
                        let human: Vec<String> = models.iter().filter(|m| m.contains("human")).cloned().collect();
                        rows.push(FRow::field("katago", &i18n::tr("engine:katago"), &c.s("engine/katago", "")));
                        rows.push(Self::found_row("katago_found", "", &kata, "katago binaries available"));
                        rows.push(FRow::field("model", &i18n::tr("engine:model"), &c.s("engine/model", "")));
                        rows.push(Self::found_row("model_found", "", &models, "models available"));
                        rows.push(FRow::field("humanlike", &i18n::tr("engine:humanlike_model"), &c.s("engine/humanlike_model", "")));
                        rows.push(Self::found_row("human_found", "", &human, "models available"));
                        rows.push(FRow::field("econfig", &i18n::tr("engine:config"), &c.s("engine/config", "")));
                        #[cfg(windows)]
                        {
                            let ids = ["auto", "opencl", "cpu"];
                            let names = ["Automatic: the graphics card when its test shows it works and is faster", "Graphics card (OpenCL)", "Processor only"];
                            let at = ids.iter().position(|i| *i == c.s("engine/gpu", "auto")).unwrap_or(0);
                            rows.push(FRow::choice("gpu", "Graphics card", names.iter().map(|s| s.to_string()).collect(), ids.iter().map(|s| s.to_string()).collect(), at));
                            let now = match &self.analyzer {
                                Some(a) => format!("Now: {}", a.paths.why),
                                None => "Now: the engine is not running".to_string(),
                            };
                            rows.push(FRow::note(&now, 30));
                        }
                    }
                    "remote" => rows.push(FRow::field("remote_url", &i18n::tr("engine:remote_url"), &c.s("engine/remote_url", ""))),
                    _ => rows.push(FRow::field("altcommand", &i18n::tr("engine:altcommand"), &c.s("engine/altcommand", ""))),
                }
                rows.push(FRow::note("An empty path means the suite's own KataGo (CPU build), model and analysis config.", 30));
            }
            1 => {
                let langs: Vec<String> = LANGUAGES.iter().map(|l| l.1.to_string()).collect();
                let ids: Vec<String> = LANGUAGES.iter().map(|l| l.0.to_string()).collect();
                rows.push(FRow::head(&i18n::tr("general settings")));
                rows.push(FRow::tick("sound", &i18n::tr("count down sound"), c.b("timer/sound", true)));
                rows.push(FRow::field("anim_t", &i18n::tr("general:anim_pv_time"), &num("general/anim_pv_time", 0.5)));
                rows.push(FRow::field("anim_m", &i18n::tr("general:anim_pv_moves"), &int("general/anim_pv_moves", 100.0)));
                rows.push(FRow::tick("restore", "Restore window size on startup", c.b("ui_state/restoresize", true)));
                rows.push(FRow::field("debug", &i18n::tr("general:debug_level"), &int("general/debug_level", 0.0)));
                rows.push(FRow::choice("lang", &i18n::tr("menu:lang"), langs, ids.clone(), ids.iter().position(|l| *l == c.s("general/lang", "en")).unwrap_or(0)));
            }
            2 => {
                rows.push(FRow::head(&i18n::tr("engine settings")));
                rows.push(FRow::field("max_visits", &i18n::tr("engine:max_visits"), &int("engine/max_visits", self.build_visits as f64)));
                rows.push(FRow::field("fast_visits", &i18n::tr("engine:fast_visits"), &int("engine/fast_visits", 25.0)));
                rows.push(FRow::field("max_time", &i18n::tr("engine:max_time"), &num("engine/max_time", 8.0)));
                rows.push(FRow::field("noise", &i18n::tr("engine:wide_root_noise"), &num("engine/wide_root_noise", 0.04)));
            }
            _ => {
                let sizes = ["9", "13", "19"];
                rows.push(FRow::head("New games"));
                rows.push(FRow::choice("size", "Board size", sizes.iter().map(|s| s.to_string()).collect(), sizes.iter().map(|s| s.to_string()).collect(), sizes.iter().position(|s| *s == c.s("game/size", "19")).unwrap_or(2)));
                rows.push(FRow::field("komi", "Komi", &num("game/komi", 6.5)));
                rows.push(FRow::field("ha", "Handicap", &int("game/handicap", 0.0)));
                rows.push(FRow::choice("rules", "Rules", RULESETS.iter().map(|s| s.to_string()).collect(), RULESETS.iter().map(|s| s.to_string()).collect(), RULESETS.iter().position(|s| *s == c.s("game/rules", "japanese")).unwrap_or(0)));
                rows.push(FRow::head("Folders"));
                rows.push(FRow::field("load", "SGF folder to load from", &c.s("general/sgf_load", "~/Downloads")));
                rows.push(FRow::field("save", "SGF folder to save to", &c.s("general/sgf_save", &crate::sgf_dir_default())));
                rows.push(FRow::value("", "Settings file", &crate::settings::config_path().display().to_string()));
            }
        }
        for r in &mut rows {
            if r.h == 0 {
                r.h = 34;
            }
        }
        Form { id: FormId::Settings, title: format!("{}: {}", i18n::tr("general settings title"), crate::settings::config_path().display()), rows, buttons: vec![i18n::tr("update settings"), "Cancel".into()], w: 900 }
    }

    pub(crate) fn open_config(&mut self) {
        self.cfg_draft = Some(self.cfg.clone());
        let d = self.cfg.clone();
        self.form = Some(self.build_config(0, &d));
        self.dialog = 6;
        self.dialog_error.clear();
    }

    fn config_collect(&mut self, f: &Form) -> Result<(), String> {
        let mut c = self.config_draft_or_new();
        let page = PAGES.iter().position(|p| *p == f.val("page")).unwrap_or(0);
        let fl = |k: &str, what: &str| f.text(k).trim().parse::<f64>().map_err(|_| format!("{what} must be a number"));
        let int = |k: &str, what: &str| f.text(k).trim().parse::<i64>().map_err(|_| format!("{what} must be a whole number"));
        match page {
            0 => {
                c.set("engine/backend", json!(f.val("backend")));
                match f.val("backend").as_str() {
                    "local" => {
                        c.set("engine/katago", json!(f.text("katago").trim()));
                        c.set("engine/model", json!(f.text("model").trim()));
                        c.set("engine/humanlike_model", json!(f.text("humanlike").trim()));
                        c.set("engine/config", json!(f.text("econfig").trim()));
                        #[cfg(windows)]
                        c.set("engine/gpu", json!(f.val("gpu")));
                    }
                    "remote" => c.set("engine/remote_url", json!(f.text("remote_url").trim())),
                    _ => c.set("engine/altcommand", json!(f.text("altcommand").trim())),
                }
            }
            1 => {
                c.set("timer/sound", json!(f.checked("sound")));
                c.set("general/anim_pv_time", json!(fl("anim_t", "The animation time")?));
                c.set("general/anim_pv_moves", json!(int("anim_m", "The number of animated moves")?));
                c.set("ui_state/restoresize", json!(f.checked("restore")));
                c.set("general/debug_level", json!(int("debug", "The debug level")?));
                c.set("general/lang", json!(f.val("lang")));
            }
            2 => {
                c.set("engine/max_visits", json!(int("max_visits", "Max visits")?.max(1)));
                c.set("engine/fast_visits", json!(int("fast_visits", "Fast visits")?.max(1)));
                c.set("engine/max_time", json!(fl("max_time", "Max time")?));
                c.set("engine/wide_root_noise", json!(fl("noise", "Wide root noise")?));
            }
            _ => {
                let ha = int("ha", "The handicap")?;
                if !(0..=9).contains(&ha) {
                    return Err("The handicap is from 0 to 9".into());
                }
                c.set("game/size", json!(f.val("size")));
                c.set("game/komi", json!(fl("komi", "Komi")?));
                c.set("game/handicap", json!(ha));
                c.set("game/rules", json!(f.val("rules")));
                c.set("general/sgf_load", json!(f.text("load")));
                c.set("general/sgf_save", json!(f.text("save")));
            }
        }
        self.cfg_draft = Some(c);
        Ok(())
    }

    pub(crate) fn config_choice(&mut self, key: &str, was_page: usize) {
        let Some(f) = self.form.clone() else { return };
        match key {
            "page" | "backend" => {
                let mut old = f.clone();
                if key == "page" {
                    if let Some(r) = old.row_mut("page") {
                        r.sel = was_page;
                    }
                }
                if let Err(e) = self.config_collect(&old) {
                    self.dialog_error = e;
                    if let Some(r) = self.form.as_mut().and_then(|f| f.row_mut("page")) {
                        r.sel = was_page;
                        r.text = PAGES[was_page].to_string();
                    }
                    return;
                }
                self.dialog_error.clear();
                let page = PAGES.iter().position(|p| *p == f.val("page")).unwrap_or(0);
                let d = self.config_draft_or_new();
                self.form = Some(self.build_config(page, &d));
            }
            "katago_found" | "model_found" | "human_found" => {
                let (target, v) = match key {
                    "katago_found" => ("katago", f.val(key)),
                    "model_found" => ("model", f.val(key)),
                    _ => ("humanlike", f.val(key)),
                };
                if !v.is_empty() {
                    if let Some(r) = self.form.as_mut().and_then(|f| f.row_mut(target)) {
                        r.text = v;
                    }
                }
            }
            _ => {}
        }
    }

    pub(crate) fn config_apply(&mut self, f: &Form) {
        if let Err(e) = self.config_collect(f) {
            self.dialog_error = e;
            return;
        }
        let new = self.config_draft_or_new();
        let engine_changed = ["backend", "katago", "model", "humanlike_model", "config", "altcommand", "remote_url", "max_visits", "fast_visits", "max_time", "wide_root_noise", "gpu"]
            .iter()
            .any(|k| self.cfg.get(&format!("engine/{k}")) != new.get(&format!("engine/{k}")));
        #[cfg(windows)]
        if self.cfg.get("engine/gpu") != new.get("engine/gpu") && new.s("engine/gpu", "auto") == "auto" {
            crate::gpu::forget(&crate::gpu::cache_path());
        }
        let path = self.cfg.path.clone();
        self.cfg = new;
        self.cfg.path = path;
        self.cfg_draft = None;
        let _ = self.cfg.save();
        go::i18n::set_lang(&self.cfg.s("general/lang", "en"));
        if std::env::var_os("GO_VISITS").is_none() {
            self.visits = self.cfg.f("engine/max_visits", self.build_visits as f64) as i64;
        }
        self.close_form();
        if engine_changed && (self.analyzer.is_some() || self.engine_error.is_some()) {
            self.restart_engine();
        }
    }

    pub fn set_language(&mut self, code: &str) {
        if go::i18n::set_lang(code) {
            self.cfg.set("general/lang", json!(code));
            let _ = self.cfg.save();
            let name = LANGUAGES.iter().find(|l| l.0 == code).map_or(code, |l| l.1);
            self.say(format!("Language: {name}"), false);
        }
    }
}
