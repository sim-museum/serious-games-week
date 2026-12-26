// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cmp::Ordering;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Open,
    Save,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub is_dir: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub label: String,
    pub path: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Nothing,
    Chosen(PathBuf),
    NeedOverwrite(PathBuf),
}

pub fn name_cmp(a: &str, b: &str) -> Ordering {
    let (ac, bc): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let (mut i, mut j) = (0, 0);
    while i < ac.len() && j < bc.len() {
        if ac[i].is_ascii_digit() && bc[j].is_ascii_digit() {
            let si = i;
            while i < ac.len() && ac[i].is_ascii_digit() {
                i += 1;
            }
            let sj = j;
            while j < bc.len() && bc[j].is_ascii_digit() {
                j += 1;
            }
            let na: String = ac[si..i].iter().collect::<String>().trim_start_matches('0').to_string();
            let nb: String = bc[sj..j].iter().collect::<String>().trim_start_matches('0').to_string();
            let o = na.len().cmp(&nb.len()).then_with(|| na.cmp(&nb));
            if o != Ordering::Equal {
                return o;
            }
        } else {
            let (x, y) = (ac[i].to_lowercase().next().unwrap_or(ac[i]), bc[j].to_lowercase().next().unwrap_or(bc[j]));
            if x != y {
                return x.cmp(&y);
            }
            i += 1;
            j += 1;
        }
    }
    (ac.len() - i).cmp(&(bc.len() - j)).then_with(|| a.cmp(b))
}

fn ext_matches(name: &str, exts: &[String]) -> bool {
    if exts.is_empty() {
        return true;
    }
    match name.rsplit_once('.') {
        Some((stem, e)) if !stem.is_empty() => exts.iter().any(|x| x.eq_ignore_ascii_case(e)),
        _ => false,
    }
}

pub fn list_dir(dir: &Path, exts: &[String]) -> Result<Vec<Entry>, String> {
    let rd = std::fs::read_dir(dir).map_err(|e| format!("Cannot open the folder {}: {e}", dir.display()))?;
    let mut v = Vec::new();
    for ent in rd.flatten() {
        let name = ent.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let Ok(md) = std::fs::metadata(ent.path()) else { continue };
        if md.is_dir() {
            v.push(Entry { name, is_dir: true });
        } else if md.is_file() && ext_matches(&name, exts) {
            v.push(Entry { name, is_dir: false });
        }
    }
    v.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| name_cmp(&a.name, &b.name)));
    Ok(v)
}

pub fn save_name(typed: &str, exts: &[String]) -> Result<String, String> {
    let t = typed.trim();
    if t.is_empty() || t == "." || t == ".." {
        return Err("Type a file name.".into());
    }
    if t.contains('/') || t.contains('\\') || t.contains('\0') {
        return Err("A file name cannot contain a slash. Pick the folder in the list instead.".into());
    }
    match exts.first() {
        Some(def) if !ext_matches(t, exts) => Ok(format!("{t}.{def}")),
        _ => Ok(t.to_string()),
    }
}

pub fn places(home: Option<&Path>, game_dir: Option<(&str, &Path)>, recent: &[PathBuf]) -> Vec<Place> {
    let mut v: Vec<Place> = Vec::new();
    let mut add = |label: String, p: &Path| {
        if p.is_dir() && !v.iter().any(|x| x.path == p) {
            v.push(Place { label, path: p.to_path_buf() });
        }
    };
    if let Some(h) = home {
        add("Home".into(), h);
    }
    if let Some((label, p)) = game_dir {
        add(label.into(), p);
    }
    for r in recent {
        let label = r.file_name().map_or_else(|| r.display().to_string(), |n| n.to_string_lossy().into_owned());
        add(label, r);
    }
    v
}

pub fn places_with_earlier(home: Option<&Path>, game_dir: Option<(&str, &Path)>, earlier: &[PathBuf], recent: &[PathBuf]) -> Vec<Place> {
    let mut v: Vec<Place> = Vec::new();
    if let Some((label, p)) = game_dir {
        if p.is_dir() {
            v.push(Place { label: label.into(), path: p.to_path_buf() });
        }
    }
    if let Some(h) = home {
        if h.is_dir() && !v.iter().any(|x| x.path == h) {
            v.push(Place { label: "Home".into(), path: h.to_path_buf() });
        }
    }
    for e in earlier {
        let same_as_game = game_dir.is_some_and(|(_, g)| g == e.as_path());
        if e.is_dir() && !same_as_game && !v.iter().any(|x| x.label.starts_with("Earlier games") && x.path == *e) {
            v.push(Place { label: format!("Earlier games ({})", e.display()), path: e.clone() });
        }
    }
    for r in recent {
        let label = r.file_name().map_or_else(|| r.display().to_string(), |n| n.to_string_lossy().into_owned());
        if r.is_dir() && !v.iter().any(|x| x.path == *r) {
            v.push(Place { label, path: r.clone() });
        }
    }
    v
}

pub fn player_dir(game: &str) -> PathBuf {
    player_dir_in(std::env::var_os("SGW_PLAYER_DIR").filter(|d| !d.is_empty()).map(PathBuf::from), home_dir(), game)
}

pub fn player_dir_in(parent_override: Option<PathBuf>, home: Option<PathBuf>, game: &str) -> PathBuf {
    parent_override.unwrap_or_else(|| home.unwrap_or_else(|| PathBuf::from(".")).join("sgw")).join(game)
}

pub fn ensure_player_dir(game: &str) -> PathBuf {
    let d = player_dir(game);
    let _ = std::fs::create_dir_all(&d);
    d
}

pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from)
}

pub fn remember_recent(recent: &mut Vec<PathBuf>, dir: &Path, max: usize) {
    recent.retain(|r| r != dir);
    recent.insert(0, dir.to_path_buf());
    recent.truncate(max);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Select(usize),
    Open(usize),
    Up,
    Place(usize),
    Navigate(i32),
    Activate,
    Accept,
    NameEdited(String),
    ConfirmYes,
    ConfirmNo,
}

#[derive(Clone, Debug)]
pub struct FileBrowser {
    pub mode: Mode,
    pub title: String,
    dir: PathBuf,
    exts: Vec<String>,
    entries: Vec<Entry>,
    selected: Option<usize>,
    name: String,
    places: Vec<Place>,
    error: String,
    confirm: Option<PathBuf>,
}

impl FileBrowser {
    pub fn new(mode: Mode, title: &str, start: &Path, exts: &[&str], places: Vec<Place>) -> FileBrowser {
        let mut dir = start.to_path_buf();
        let mut name = String::new();
        if !dir.is_dir() {
            if let Some(n) = dir.file_name() {
                name = n.to_string_lossy().into_owned();
            }
            dir.pop();
        }
        while !dir.is_dir() {
            if !dir.pop() {
                dir = home_dir().filter(|h| h.is_dir()).unwrap_or_else(|| PathBuf::from("."));
                break;
            }
        }
        if dir.as_os_str().is_empty() {
            dir = PathBuf::from(".");
        }
        let mut b = FileBrowser {
            mode,
            title: title.to_string(),
            dir,
            exts: exts.iter().map(|e| e.trim_start_matches('.').to_string()).collect(),
            entries: Vec::new(),
            selected: None,
            name: if mode == Mode::Save { name } else { String::new() },
            places,
            error: String::new(),
            confirm: None,
        };
        b.refresh();
        b
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn error(&self) -> &str {
        &self.error
    }
    pub fn places(&self) -> &[Place] {
        &self.places
    }
    pub fn extensions(&self) -> &[String] {
        &self.exts
    }
    pub fn confirm_text(&self) -> Option<String> {
        self.confirm.as_ref().map(|p| format!("{} already exists. Replace it?", p.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned())))
    }
    pub fn ok_text(&self) -> &'static str {
        if self.mode == Mode::Save { "Save" } else { "Open" }
    }

    pub fn refresh(&mut self) {
        let keep = self.selected.and_then(|i| self.entries.get(i)).map(|e| e.name.clone());
        match list_dir(&self.dir, &self.exts) {
            Ok(v) => {
                self.entries = v;
                if self.error.starts_with("Cannot open the folder") {
                    self.error.clear();
                }
            }
            Err(e) => {
                self.entries.clear();
                self.error = e;
            }
        }
        self.selected = keep.and_then(|k| self.entries.iter().position(|e| e.name == k));
    }

    fn set_dir(&mut self, d: PathBuf) -> bool {
        match list_dir(&d, &self.exts) {
            Ok(v) => {
                self.dir = d;
                self.entries = v;
                self.selected = None;
                self.error.clear();
                self.confirm = None;
                true
            }
            Err(e) => {
                self.error = e;
                false
            }
        }
    }

    pub fn up(&mut self) {
        if self.dir.parent().is_none_or(|p| p.as_os_str().is_empty()) {
            if let Ok(abs) = self.dir.canonicalize() {
                if abs.parent().is_some() {
                    self.dir = abs;
                } else {
                    return;
                }
            } else {
                return;
            }
        }
        let from = self.dir.file_name().map(|n| n.to_string_lossy().into_owned());
        if let Some(p) = self.dir.parent().map(Path::to_path_buf) {
            if self.set_dir(p) {
                self.selected = from.and_then(|f| self.entries.iter().position(|e| e.is_dir && e.name == f));
            }
        }
    }

    pub fn go_into(&mut self, i: usize) {
        if let Some(e) = self.entries.get(i).filter(|e| e.is_dir) {
            let d = self.dir.join(&e.name);
            self.set_dir(d);
        }
    }

    pub fn go_place(&mut self, i: usize) {
        if let Some(p) = self.places.get(i) {
            let d = p.path.clone();
            self.set_dir(d);
        }
    }

    pub fn go_to(&mut self, p: &Path) {
        let d = self.dir.join(p);
        self.set_dir(d);
    }

    pub fn select(&mut self, i: usize) {
        if let Some(e) = self.entries.get(i) {
            self.selected = Some(i);
            self.confirm = None;
            self.error.clear();
            if self.mode == Mode::Save && !e.is_dir {
                self.name = e.name.clone();
            }
        }
    }

    pub fn move_selection(&mut self, delta: i32) {
        if self.entries.is_empty() {
            return;
        }
        let last = self.entries.len() as i32 - 1;
        let to = match self.selected {
            None if delta >= 0 => 0,
            None => last,
            Some(i) => (i as i32 + delta).clamp(0, last),
        };
        self.select(to as usize);
    }

    pub fn set_name(&mut self, n: &str) {
        self.name = n.to_string();
        self.error.clear();
        self.confirm = None;
    }

    pub fn activate(&mut self) -> Outcome {
        let Some(i) = self.selected else {
            self.error = if self.mode == Mode::Save { "Type a file name, or pick a folder.".into() } else { "Pick a file in the list.".into() };
            return Outcome::Nothing;
        };
        if self.entries[i].is_dir {
            self.go_into(i);
            return Outcome::Nothing;
        }
        match self.mode {
            Mode::Open => Outcome::Chosen(self.dir.join(&self.entries[i].name)),
            Mode::Save => {
                self.name = self.entries[i].name.clone();
                self.save_typed()
            }
        }
    }

    pub fn accept(&mut self) -> Outcome {
        if self.mode == Mode::Save && !self.name.trim().is_empty() {
            return self.save_typed();
        }
        self.activate()
    }

    fn save_typed(&mut self) -> Outcome {
        match save_name(&self.name, &self.exts) {
            Err(e) => {
                self.error = e;
                Outcome::Nothing
            }
            Ok(n) => {
                let p = self.dir.join(&n);
                if p.is_dir() {
                    self.error = format!("{n} is a folder.");
                    Outcome::Nothing
                } else if p.exists() {
                    self.error.clear();
                    self.confirm = Some(p.clone());
                    Outcome::NeedOverwrite(p)
                } else {
                    Outcome::Chosen(p)
                }
            }
        }
    }

    pub fn confirm_overwrite(&mut self) -> Outcome {
        match self.confirm.take() {
            Some(p) => Outcome::Chosen(p),
            None => Outcome::Nothing,
        }
    }

    pub fn cancel_overwrite(&mut self) {
        self.confirm = None;
    }

    pub fn handle(&mut self, ev: Event) -> Outcome {
        match ev {
            Event::Select(i) => self.select(i),
            Event::Open(i) => {
                self.select(i);
                return self.activate();
            }
            Event::Up => self.up(),
            Event::Place(i) => self.go_place(i),
            Event::Navigate(d) => self.move_selection(d),
            Event::Activate => return self.activate(),
            Event::Accept => return self.accept(),
            Event::NameEdited(n) => self.set_name(&n),
            Event::ConfirmYes => return self.confirm_overwrite(),
            Event::ConfirmNo => self.cancel_overwrite(),
        }
        Outcome::Nothing
    }

    pub fn is_here(&self, i: usize) -> bool {
        self.places.get(i).is_some_and(|p| p.path == self.dir)
    }

    pub fn fail(&mut self, msg: &str) {
        self.error = msg.to_string();
        self.confirm = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let base = std::env::var_os("TEST_SCRATCH")
            .or_else(|| std::env::var_os("CARGO_TARGET_TMPDIR"))
            .map(PathBuf::from)
            .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/test-scratch"));
        let d = base.join(format!("iq_files_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn touch(d: &Path, n: &str) {
        std::fs::write(d.join(n), b"x").unwrap();
    }

    fn names(b: &FileBrowser) -> Vec<String> {
        b.entries().iter().map(|e| format!("{}{}", e.name, if e.is_dir { "/" } else { "" })).collect()
    }

    #[test]
    fn natural_and_case_insensitive_order() {
        let mut v = vec!["b.pgn", "File10.pgn", "file2.pgn", "A.pgn", "file01.pgn", "Zed.pgn"];
        v.sort_by(|a, b| name_cmp(a, b));
        assert_eq!(v, ["A.pgn", "b.pgn", "file01.pgn", "file2.pgn", "File10.pgn", "Zed.pgn"]);
        assert!(!name_cmp("a", "A").is_eq(), "ties are broken so the order is total");
    }

    #[test]
    fn listing_folders_first_filtered_hidden_off() {
        let d = scratch("list");
        std::fs::create_dir(d.join("zeta")).unwrap();
        std::fs::create_dir(d.join("Alpha")).unwrap();
        std::fs::create_dir(d.join(".secret")).unwrap();
        touch(&d, "b.PGN");
        touch(&d, "a.pgn");
        touch(&d, "notes.txt");
        touch(&d, ".hidden.pgn");
        touch(&d, "pgn");
        let b = FileBrowser::new(Mode::Open, "Load", &d, &["pgn"], vec![]);
        assert_eq!(names(&b), ["Alpha/", "zeta/", "a.pgn", "b.PGN"]);
        let all = FileBrowser::new(Mode::Open, "Load", &d, &[], vec![]);
        assert_eq!(names(&all), ["Alpha/", "zeta/", "a.pgn", "b.PGN", "notes.txt", "pgn"]);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn up_into_and_selection() {
        let d = scratch("nav");
        std::fs::create_dir_all(d.join("one/two")).unwrap();
        touch(&d.join("one"), "g.sgf");
        let mut b = FileBrowser::new(Mode::Open, "Load", &d, &["sgf"], vec![]);
        assert_eq!(names(&b), ["one/"]);
        b.move_selection(1);
        assert_eq!(b.selected(), Some(0));
        assert_eq!(b.activate(), Outcome::Nothing, "Enter on a folder goes in");
        assert_eq!(b.dir(), d.join("one"));
        assert_eq!(names(&b), ["two/", "g.sgf"]);
        b.move_selection(1);
        b.move_selection(5);
        assert_eq!(b.selected(), Some(1), "clamped at the end");
        assert_eq!(b.activate(), Outcome::Chosen(d.join("one/g.sgf")));
        b.up();
        assert_eq!(b.dir(), d);
        assert_eq!(b.selected(), Some(0), "the folder we left is selected");
        b.go_into(0);
        b.go_into(0);
        assert_eq!(b.dir(), d.join("one/two"));
        let mut c = FileBrowser::new(Mode::Open, "Load", &d, &["sgf"], vec![]);
        assert_eq!(c.activate(), Outcome::Nothing);
        assert!(!c.error().is_empty(), "no selection says so");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn save_name_rules() {
        let e = vec!["pgn".to_string(), "txt".to_string()];
        assert_eq!(save_name("game", &e).unwrap(), "game.pgn");
        assert_eq!(save_name("  game.PGN ", &e).unwrap(), "game.PGN");
        assert_eq!(save_name("x.txt", &e).unwrap(), "x.txt");
        assert_eq!(save_name("x.sgf", &e).unwrap(), "x.sgf.pgn");
        assert!(save_name("", &e).is_err());
        assert!(save_name("   ", &e).is_err());
        assert!(save_name("a/b", &e).is_err());
        assert!(save_name("/etc/x", &e).is_err());
        assert!(save_name("..", &e).is_err());
        assert_eq!(save_name("any", &[]).unwrap(), "any");
    }

    #[test]
    fn save_asks_before_replacing() {
        let d = scratch("save");
        touch(&d, "old.pgn");
        let mut b = FileBrowser::new(Mode::Save, "Save", &d.join("fresh.pgn"), &["pgn"], vec![]);
        assert_eq!(b.name(), "fresh.pgn", "a start path that is not there gives its name");
        assert_eq!(b.accept(), Outcome::Chosen(d.join("fresh.pgn")));
        b.set_name("old");
        assert_eq!(b.accept(), Outcome::NeedOverwrite(d.join("old.pgn")));
        assert_eq!(b.confirm_text().unwrap(), "old.pgn already exists. Replace it?");
        b.cancel_overwrite();
        assert!(b.confirm_text().is_none());
        assert_eq!(b.confirm_overwrite(), Outcome::Nothing, "no question up");
        assert_eq!(b.accept(), Outcome::NeedOverwrite(d.join("old.pgn")));
        assert_eq!(b.confirm_overwrite(), Outcome::Chosen(d.join("old.pgn")));
        b.set_name("");
        assert_eq!(b.accept(), Outcome::Nothing);
        assert_eq!(b.error(), "Type a file name, or pick a folder.");
        b.set_name("a/b");
        assert_eq!(b.accept(), Outcome::Nothing);
        assert!(b.error().contains("slash"));
        std::fs::create_dir(d.join("sub.pgn")).unwrap();
        b.refresh();
        b.set_name("sub");
        assert_eq!(b.accept(), Outcome::Nothing, "a folder cannot be overwritten");
        assert!(b.error().contains("folder"));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn save_click_fills_the_name_and_folder_enter_goes_in() {
        let d = scratch("click");
        std::fs::create_dir(d.join("sub")).unwrap();
        touch(&d, "keep.pgn");
        let mut b = FileBrowser::new(Mode::Save, "Save", &d, &["pgn"], vec![]);
        b.select(1);
        assert_eq!(b.name(), "keep.pgn");
        b.select(0);
        assert_eq!(b.name(), "keep.pgn", "a folder does not touch the name");
        b.set_name("");
        assert_eq!(b.accept(), Outcome::Nothing, "empty name + folder selected: go in");
        assert_eq!(b.dir(), d.join("sub"));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn events_drive_a_whole_session() {
        let d = scratch("events");
        std::fs::create_dir(d.join("sub")).unwrap();
        touch(&d.join("sub"), "g.pgn");
        let mut b = FileBrowser::new(Mode::Open, "Load", &d, &["pgn"], vec![]);
        assert_eq!(b.handle(Event::Open(0)), Outcome::Nothing);
        assert_eq!(b.dir(), d.join("sub"));
        assert_eq!(b.handle(Event::Navigate(1)), Outcome::Nothing);
        assert_eq!(b.handle(Event::Activate), Outcome::Chosen(d.join("sub/g.pgn")));
        assert_eq!(b.handle(Event::Up), Outcome::Nothing);
        assert_eq!(b.dir(), d);
        assert_eq!(b.handle(Event::Select(0)), Outcome::Nothing);
        assert_eq!(b.handle(Event::Accept), Outcome::Nothing, "Open on a folder goes in");
        assert_eq!(b.handle(Event::Open(0)), Outcome::Chosen(d.join("sub/g.pgn")));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn places_and_recent() {
        let d = scratch("places");
        std::fs::create_dir_all(d.join("home")).unwrap();
        std::fs::create_dir_all(d.join("games")).unwrap();
        std::fs::create_dir_all(d.join("r1")).unwrap();
        let mut recent = Vec::new();
        remember_recent(&mut recent, &d.join("r1"), 3);
        remember_recent(&mut recent, &d.join("gone"), 3);
        remember_recent(&mut recent, &d.join("games"), 3);
        remember_recent(&mut recent, &d.join("r1"), 3);
        assert_eq!(recent, [d.join("r1"), d.join("games"), d.join("gone")]);
        let p = places(Some(&d.join("home")), Some(("Games", &d.join("games"))), &recent);
        let labels: Vec<_> = p.iter().map(|x| x.label.as_str()).collect();
        assert_eq!(labels, ["Home", "Games", "r1"], "missing and repeated folders are left out");
        let mut b = FileBrowser::new(Mode::Open, "Load", &d.join("home"), &["pgn"], p);
        b.go_place(2);
        assert_eq!(b.dir(), d.join("r1"));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn player_dir_names_and_creation() {
        let d = scratch("player");
        assert_eq!(player_dir_in(None, Some(d.clone()), "Kramnik Chess"), d.join("sgw/Kramnik Chess"));
        assert_eq!(player_dir_in(Some(d.join("x")), Some(d.clone()), "Poker"), d.join("x/Poker"), "the override names the parent");
        let made = d.join("sgw/Go");
        assert!(!made.exists());
        std::fs::create_dir_all(player_dir_in(None, Some(d.clone()), "Go")).unwrap();
        assert!(made.is_dir());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn places_with_earlier_folders() {
        let d = scratch("earlier");
        for n in ["home", "player", "old", "r1"] {
            std::fs::create_dir_all(d.join(n)).unwrap();
        }
        let p = places_with_earlier(Some(&d.join("home")), Some(("Poker games", &d.join("player"))), &[d.join("home"), d.join("old"), d.join("gone")], &[d.join("r1")]);
        let labels: Vec<_> = p.iter().map(|x| x.label.clone()).collect();
        let (h, o) = (d.join("home").display().to_string(), d.join("old").display().to_string());
        assert_eq!(labels, ["Poker games".to_string(), "Home".into(), format!("Earlier games ({h})"), format!("Earlier games ({o})"), "r1".into()]);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn missing_start_falls_back_and_errors_show() {
        let d = scratch("gone");
        let mut b = FileBrowser::new(Mode::Open, "Load", &d.join("a/b/c"), &["pgn"], vec![]);
        assert_eq!(b.dir(), d, "nearest existing folder above");
        b.go_to(Path::new("nope"));
        assert!(b.error().starts_with("Cannot open the folder"));
        assert_eq!(b.dir(), d, "stays where it was");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
