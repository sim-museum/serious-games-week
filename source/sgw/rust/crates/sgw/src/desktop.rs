// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};

use iq_common::about::APP_ID;

pub const ICONS: [(u32, &[u8]); 8] = [
    (16, include_bytes!("../ui/art/icon/sgw-16.png")),
    (24, include_bytes!("../ui/art/icon/sgw-24.png")),
    (32, include_bytes!("../ui/art/icon/sgw-32.png")),
    (48, include_bytes!("../ui/art/icon/sgw-48.png")),
    (64, include_bytes!("../ui/art/icon/sgw-64.png")),
    (128, include_bytes!("../ui/art/icon/sgw-128.png")),
    (256, include_bytes!("../ui/art/icon/sgw-256.png")),
    (512, include_bytes!("../ui/art/icon/sgw-512.png")),
];

pub const SWITCH_TEXT: &str = "Add Serious Games Week to the applications menu";
const ICON_CACHE: &str = "icon-theme.cache";
const MIME_CACHE: &str = "mimeinfo.cache";

#[derive(Clone, Debug)]
pub struct Env {
    pub data: PathBuf,
    pub state: PathBuf,
    pub appimage: Option<PathBuf>,
    pub release: String,
    pub tools: bool,
}

fn var(k: &str) -> Option<PathBuf> {
    std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from)
}

impl Env {
    pub fn from_env() -> Option<Env> {
        if !cfg!(target_os = "linux") {
            return None;
        }
        let home = var("SGW_USER_HOME").or_else(|| var("HOME"))?;
        let data = var("SGW_USER_DATA").or_else(|| var("XDG_DATA_HOME")).unwrap_or_else(|| home.join(".local/share"));
        let appimage = var("APPIMAGE").map(|p| if p.is_absolute() { p } else { std::fs::canonicalize(&p).unwrap_or(p) });
        let release = std::env::var("SGW_BUILD").ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(iq_common::release::version);
        Some(Env { data, state: home.join("SeriousGamesWeek").join("launcher.txt"), appimage, release, tools: true })
    }

    pub fn desktop_file(&self) -> PathBuf {
        self.data.join("applications").join(format!("{APP_ID}.desktop"))
    }

    pub fn icon_file(&self, n: u32) -> PathBuf {
        self.icon_dir(n).join(format!("{APP_ID}.png"))
    }

    fn icon_dir(&self, n: u32) -> PathBuf {
        self.hicolor().join(format!("{n}x{n}")).join("apps")
    }

    fn hicolor(&self) -> PathBuf {
        self.data.join("icons").join("hicolor")
    }

    fn apps(&self) -> PathBuf {
        self.data.join("applications")
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub enabled: Option<bool>,
    pub appimage: Option<String>,
    pub release: Option<String>,
    pub error: Option<String>,
    pub made: Vec<String>,
    pub made_dirs: Vec<String>,
    pub made_caches: Vec<String>,
}

impl State {
    pub fn load(path: &Path) -> State {
        let mut s = State::default();
        let Ok(text) = std::fs::read_to_string(path) else { return s };
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let v = v.to_string();
            match k.trim() {
                "enabled" => s.enabled = Some(v.trim() == "1"),
                "appimage" => s.appimage = Some(v),
                "release" => s.release = Some(v),
                "error" => s.error = Some(v),
                "made" => s.made.push(v),
                "made_dir" => s.made_dirs.push(v),
                "made_cache" => s.made_caches.push(v),
                _ => {}
            }
        }
        s
    }

    pub fn text(&self) -> String {
        let mut t = String::from(
            "# Serious Games Week: its entry in the applications menu (the AppImage keeps this file).\n\
             # enabled=0: the player turned it off; it is not added again until turned on in Global settings or with\n\
             # --install-launcher. The made lines are the files the AppImage wrote, and only those are removed.\n",
        );
        if let Some(e) = self.enabled {
            t += &format!("enabled={}\n", if e { 1 } else { 0 });
        }
        for (k, v) in [("appimage", &self.appimage), ("release", &self.release), ("error", &self.error)] {
            if let Some(v) = v {
                t += &format!("{k}={}\n", one_line(v));
            }
        }
        for (k, l) in [("made", &self.made), ("made_dir", &self.made_dirs), ("made_cache", &self.made_caches)] {
            for v in l {
                t += &format!("{k}={v}\n");
            }
        }
        t
    }

    fn save(&self, path: &Path) -> Result<(), String> {
        write_if_changed(path, self.text().as_bytes(), &mut Vec::new()).map(|_| ())
    }

    pub fn wanted(&self) -> bool {
        self.enabled != Some(false)
    }
}

fn one_line(s: &str) -> String {
    s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect()
}

pub fn exec_value(p: &Path) -> Option<String> {
    let s = p.to_str()?;
    if s.chars().any(char::is_control) {
        return None;
    }
    let mut q = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '`' | '$' | '\\' => {
                q.push('\\');
                q.push(c);
            }
            '%' => q.push_str("%%"),
            c => q.push(c),
        }
    }
    q.push('"');
    Some(q.replace('\\', "\\\\"))
}

pub fn entry(appimage: &Path) -> Option<String> {
    let exec = exec_value(appimage)?;
    let try_exec = appimage.to_str()?.replace('\\', "\\\\");
    Some(format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Serious Games Week\n\
         GenericName=Seven games for the week\n\
         Comment=Seven games, one for each day of the week: poker, ultimate, chess, go, bridge, motor racing and a flight sim\n\
         Keywords=poker;ultimate;chess;go;bridge;racing;flight;games;week;\n\
         Exec={exec}\n\
         TryExec={try_exec}\n\
         Icon={APP_ID}\n\
         Terminal=false\n\
         Categories=Game;\n\
         StartupWMClass={APP_ID}\n"
    ))
}

fn write_if_changed(path: &Path, bytes: &[u8], dirs: &mut Vec<String>) -> Result<bool, String> {
    if std::fs::read(path).is_ok_and(|b| b == bytes) {
        return Ok(false);
    }
    let parent = path.parent().ok_or("no folder")?;
    let mut missing = Vec::new();
    let mut d = parent;
    while !d.exists() {
        missing.push(d.to_path_buf());
        match d.parent() {
            Some(p) => d = p,
            None => break,
        }
    }
    std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    dirs.extend(missing.iter().rev().map(|p| p.display().to_string()));
    let tmp = parent.join(format!(".{}.{}.tmp", path.file_name().and_then(|n| n.to_str()).unwrap_or("f"), std::process::id()));
    std::fs::write(&tmp, bytes).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("{}: {e}", path.display())
    })?;
    Ok(true)
}

fn tool(env: &Env, prog: &str, args: &[&std::ffi::OsStr]) {
    if !env.tools {
        return;
    }
    let _ = std::process::Command::new(prog)
        .args(args)
        .env_remove("LD_LIBRARY_PATH")
        .env_remove("LD_PRELOAD")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

fn refresh_icons(env: &Env) {
    let h = env.hicolor();
    tool(env, "gtk-update-icon-cache", &["-f".as_ref(), "-t".as_ref(), "-q".as_ref(), h.as_os_str()]);
}

fn refresh_apps(env: &Env) {
    let a = env.apps();
    tool(env, "update-desktop-database", &["-q".as_ref(), a.as_os_str()]);
}

fn push_unique(v: &mut Vec<String>, s: String) {
    if !v.contains(&s) {
        v.push(s);
    }
}

pub fn install(env: &Env) -> Result<bool, String> {
    let mut st = State::load(&env.state);
    let r = install_files(env, &mut st);
    st.enabled = Some(true);
    match &r {
        Ok(_) => {
            st.error = None;
            st.appimage = env.appimage.as_ref().map(|p| p.display().to_string());
            st.release = Some(env.release.clone());
        }
        Err(e) => st.error = Some(e.clone()),
    }
    st.save(&env.state)?;
    r
}

fn install_files(env: &Env, st: &mut State) -> Result<bool, String> {
    let app = env.appimage.as_ref().ok_or("only the AppImage can add itself to the applications menu")?;
    let text = entry(app).ok_or_else(|| format!("the AppImage's path cannot go in a desktop entry: {}", app.display()))?;
    let icon_cache = env.hicolor().join(ICON_CACHE);
    let mime_cache = env.apps().join(MIME_CACHE);
    let (had_icon_cache, had_mime_cache) = (icon_cache.exists(), mime_cache.exists());
    let mut dirs = Vec::new();
    let mut icons_changed = false;
    for (n, png) in ICONS {
        let f = env.icon_file(n);
        icons_changed |= write_if_changed(&f, png, &mut dirs)?;
        push_unique(&mut st.made, f.display().to_string());
    }
    let d = env.desktop_file();
    let entry_changed = write_if_changed(&d, text.as_bytes(), &mut dirs)?;
    push_unique(&mut st.made, d.display().to_string());
    for x in dirs {
        push_unique(&mut st.made_dirs, x);
    }
    if icons_changed {
        refresh_icons(env);
        if !had_icon_cache && icon_cache.exists() {
            push_unique(&mut st.made_caches, icon_cache.display().to_string());
        }
    }
    if entry_changed {
        refresh_apps(env);
        if !had_mime_cache && mime_cache.exists() {
            push_unique(&mut st.made_caches, mime_cache.display().to_string());
        }
    }
    Ok(icons_changed || entry_changed)
}

fn only_holds(dir: &Path, keep: &str) -> bool {
    let Ok(rd) = std::fs::read_dir(dir) else { return true };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() && !p.is_symlink() {
            if !only_holds(&p, keep) {
                return false;
            }
        } else if e.file_name() != keep {
            return false;
        }
    }
    true
}

pub fn remove(env: &Env) -> Result<(), String> {
    let mut st = State::load(&env.state);
    remove_files(env, &mut st);
    st.enabled = Some(false);
    st.error = None;
    st.save(&env.state)
}

fn remove_files(env: &Env, st: &mut State) {
    let mut files: Vec<PathBuf> = st.made.iter().map(PathBuf::from).collect();
    files.push(env.desktop_file());
    files.extend(ICONS.iter().map(|(n, _)| env.icon_file(*n)));
    let mut any = false;
    for f in &files {
        any |= std::fs::remove_file(f).is_ok();
    }
    let ours: Vec<PathBuf> = st.made_caches.iter().map(PathBuf::from).collect();
    for (dir, cache, refresh) in [(env.hicolor(), ICON_CACHE, refresh_icons as fn(&Env)), (env.apps(), MIME_CACHE, refresh_apps)] {
        let c = dir.join(cache);
        if !c.exists() {
            continue;
        }
        if ours.contains(&c) && only_holds(&dir, cache) {
            let _ = std::fs::remove_file(&c);
        } else if any {
            refresh(env);
        }
    }
    let mut dirs: Vec<PathBuf> = st.made_dirs.iter().map(PathBuf::from).collect();
    dirs.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
    for d in dirs {
        let _ = std::fs::remove_dir(d);
    }
    st.made.clear();
    st.made_dirs.clear();
    st.made_caches.clear();
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Auto {
    NotHere,
    Off,
    Current,
    RemovedByHand,
    Installed,
    Failed,
}

pub fn auto_with(env: &Env) -> Auto {
    let Some(app) = env.appimage.as_ref() else { return Auto::NotHere };
    let mut st = State::load(&env.state);
    if !st.wanted() {
        return Auto::Off;
    }
    let d = env.desktop_file();
    let d_s = d.display().to_string();
    if st.enabled == Some(true) && st.made.contains(&d_s) && !d.exists() {
        remove_files(env, &mut st);
        st.enabled = Some(false);
        let _ = st.save(&env.state);
        return Auto::RemovedByHand;
    }
    let current = st.enabled == Some(true)
        && st.error.is_none()
        && st.appimage.as_deref() == Some(&app.display().to_string())
        && st.release.as_deref() == Some(env.release.as_str())
        && d.exists()
        && ICONS.iter().all(|(n, _)| env.icon_file(*n).exists());
    if current {
        return Auto::Current;
    }
    match install(env) {
        Ok(_) => Auto::Installed,
        Err(_) => Auto::Failed,
    }
}

pub fn auto() -> Auto {
    match Env::from_env() {
        Some(env) => auto_with(&env),
        None => Auto::NotHere,
    }
}

pub fn shown() -> bool {
    Env::from_env().is_some_and(|e| e.appimage.is_some())
}

pub fn enabled() -> bool {
    Env::from_env().is_some_and(|e| State::load(&e.state).wanted())
}

pub fn status_line_with(env: &Env) -> String {
    let st = State::load(&env.state);
    if !st.wanted() {
        return "Launcher: not in the applications menu".into();
    }
    if let Some(e) = &st.error {
        return format!("Launcher: could not be added to the applications menu ({e})");
    }
    if env.desktop_file().exists() {
        "Launcher: installed in the applications menu".into()
    } else {
        "Launcher: not in the applications menu".into()
    }
}

pub fn status_line() -> Option<String> {
    Env::from_env().filter(|e| e.appimage.is_some()).map(|e| status_line_with(&e))
}

pub fn set(on: bool) -> Result<(), String> {
    let env = Env::from_env().ok_or("no home folder")?;
    if on { install(&env).map(|_| ()) } else { remove(&env) }
}

pub fn cli(install_it: bool) -> i32 {
    let Some(env) = Env::from_env() else {
        eprintln!("Serious Games Week: the applications menu entry is for Linux");
        return 1;
    };
    if install_it {
        match install(&env) {
            Ok(_) => {
                println!("Serious Games Week: added to the applications menu ({})", env.desktop_file().display());
                0
            }
            Err(e) => {
                eprintln!("Serious Games Week: not added to the applications menu: {e}");
                1
            }
        }
    } else {
        match remove(&env) {
            Ok(()) => {
                println!("Serious Games Week: removed from the applications menu; it is not added again until you turn it on (Global settings or --install-launcher)");
                0
            }
            Err(e) => {
                eprintln!("Serious Games Week: could not keep the choice: {e}");
                1
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sgw-desktop-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn env_in(home: &Path, app: &str, rel: &str) -> Env {
        Env {
            data: home.join(".local/share"),
            state: home.join("SeriousGamesWeek/launcher.txt"),
            appimage: Some(PathBuf::from(app)),
            release: rel.into(),
            tools: false,
        }
    }

    fn files_under(d: &Path) -> Vec<String> {
        let mut v = Vec::new();
        fn walk(d: &Path, base: &Path, v: &mut Vec<String>) {
            if let Ok(rd) = std::fs::read_dir(d) {
                for e in rd.flatten() {
                    let p = e.path();
                    v.push(p.strip_prefix(base).unwrap().display().to_string());
                    if p.is_dir() {
                        walk(&p, base, v);
                    }
                }
            }
        }
        walk(d, d, &mut v);
        v.sort();
        v
    }

    #[test]
    fn exec_quotes_the_path() {
        assert_eq!(exec_value(Path::new("/home/a/SGW.AppImage")).unwrap(), "\"/home/a/SGW.AppImage\"");
        assert_eq!(exec_value(Path::new("/home/a b/x$y%z.AppImage")).unwrap(), "\"/home/a b/x\\\\$y%%z.AppImage\"");
        assert_eq!(exec_value(Path::new("/a\\b\"c")).unwrap(), "\"/a\\\\\\\\b\\\\\"c\"");
        assert!(exec_value(Path::new("/a\nb")).is_none());
    }

    #[test]
    fn entry_names_the_icon_and_window_class() {
        let e = entry(Path::new("/opt/SGW.AppImage")).unwrap();
        for l in ["Name=Serious Games Week", "Exec=\"/opt/SGW.AppImage\"", "Icon=seriousgamesweek", "Terminal=false", "Categories=Game;", "StartupWMClass=seriousgamesweek", "TryExec=/opt/SGW.AppImage"] {
            assert!(e.lines().any(|x| x == l), "{l} in\n{e}");
        }
    }

    #[test]
    fn install_refresh_remove_and_stay_off() {
        let home = scratch("cycle");
        let e1 = env_in(&home, "/x/SGW-1.AppImage", "261218-2009");
        assert_eq!(auto_with(&e1), Auto::Installed);
        let d = e1.desktop_file();
        assert!(std::fs::read_to_string(&d).unwrap().contains("Exec=\"/x/SGW-1.AppImage\""));
        for (n, png) in ICONS {
            assert_eq!(std::fs::read(e1.icon_file(n)).unwrap(), png);
        }
        assert_eq!(status_line_with(&e1), "Launcher: installed in the applications menu");
        let before = std::fs::metadata(&d).unwrap().modified().unwrap();
        assert_eq!(auto_with(&e1), Auto::Current);
        assert_eq!(std::fs::metadata(&d).unwrap().modified().unwrap(), before);
        let e2 = env_in(&home, "/y/SGW-2.AppImage", "261218-2009");
        assert_eq!(auto_with(&e2), Auto::Installed);
        assert!(std::fs::read_to_string(&d).unwrap().contains("Exec=\"/y/SGW-2.AppImage\""));
        let e3 = env_in(&home, "/y/SGW-2.AppImage", "261219-0900");
        assert_eq!(auto_with(&e3), Auto::Installed);
        assert_eq!(auto_with(&e3), Auto::Current);
        assert_eq!(files_under(&home.join(".local/share/applications")), vec!["seriousgamesweek.desktop"]);
        remove(&e3).unwrap();
        assert_eq!(files_under(&home.join(".local")), Vec::<String>::new(), "all made files and folders removed");
        assert!(!home.join(".local").exists() || files_under(&home.join(".local")).is_empty());
        assert_eq!(auto_with(&e3), Auto::Off);
        assert_eq!(auto_with(&env_in(&home, "/z/new.AppImage", "261220-0000")), Auto::Off);
        assert_eq!(status_line_with(&e3), "Launcher: not in the applications menu");
        assert_eq!(files_under(&home), vec!["SeriousGamesWeek", "SeriousGamesWeek/launcher.txt"]);
        install(&e3).unwrap();
        assert!(d.exists());
        assert_eq!(auto_with(&e3), Auto::Current);
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn an_entry_deleted_by_hand_is_not_added_again() {
        let home = scratch("byhand");
        let e = env_in(&home, "/x/SGW.AppImage", "r1");
        assert_eq!(auto_with(&e), Auto::Installed);
        std::fs::remove_file(e.desktop_file()).unwrap();
        assert_eq!(auto_with(&e), Auto::RemovedByHand);
        assert!(!e.icon_file(48).exists());
        assert_eq!(auto_with(&env_in(&home, "/x/other.AppImage", "r2")), Auto::Off);
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn a_missing_icon_is_put_back_and_others_files_are_kept() {
        let home = scratch("repair");
        let e = env_in(&home, "/x/SGW.AppImage", "r1");
        let other = home.join(".local/share/applications/other.desktop");
        std::fs::create_dir_all(other.parent().unwrap()).unwrap();
        std::fs::write(&other, "[Desktop Entry]\n").unwrap();
        assert_eq!(auto_with(&e), Auto::Installed);
        std::fs::remove_file(e.icon_file(32)).unwrap();
        assert_eq!(auto_with(&e), Auto::Installed);
        assert!(e.icon_file(32).exists());
        remove(&e).unwrap();
        assert!(other.exists(), "another program's entry stays");
        assert!(!e.desktop_file().exists() && !e.icon_file(256).exists());
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn outside_the_appimage_nothing_happens() {
        let home = scratch("noapp");
        let mut e = env_in(&home, "/x", "r");
        e.appimage = None;
        assert_eq!(auto_with(&e), Auto::NotHere);
        assert!(files_under(&home).is_empty());
        assert!(install(&e).is_err());
        let _ = std::fs::remove_dir_all(&home);
    }
}
