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

