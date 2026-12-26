// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use iq_sgwplay::seats::Plan;

pub fn enabled(get: &dyn Fn(&str) -> Option<String>) -> bool {
    get("BOB_SCREENS").as_deref() != Some("0")
}

pub fn aid_strip_path(sock: &Path) -> PathBuf {
    PathBuf::from(format!("{}.aidstrip", sock.display()))
}

pub fn read_aid_strip(path: &Path) -> (Vec<(String, [u8; 3], String, bool)>, Vec<String>) {
    let Ok(t) = std::fs::read_to_string(path) else { return (vec![], vec![]) };
    let mut rows = vec![];
    let mut report = vec![];
    for l in t.lines() {
        let f: Vec<&str> = l.split('\t').collect();
        if f.first() == Some(&"report") {
            report.push(f.get(1).unwrap_or(&"").to_string());
        } else if f.len() >= 4 {
            let c: Vec<u8> = f[1].split(',').filter_map(|x| x.parse().ok()).collect();
            rows.push((f[0].to_string(), [c.first().copied().unwrap_or(200), c.get(1).copied().unwrap_or(200), c.get(2).copied().unwrap_or(200)], f[2].to_string(), f[3] == "1"));
        }
    }
    (rows, report)
}

pub fn socket_path(get: &dyn Fn(&str) -> Option<String>, pid: u32, tmp: &Path) -> PathBuf {
    let name = format!("sgw-bob-screens-{pid}.sock");
    if let Some(d) = get("XDG_RUNTIME_DIR").filter(|d| !d.is_empty()) {
        let p = Path::new(&d).join(&name);
        if p.as_os_str().len() < 100 {
            return p;
        }
    }
    tmp.join(name)
}

pub fn copy_socket_path(get: &dyn Fn(&str) -> Option<String>, pid: u32, copy: usize, tmp: &Path) -> PathBuf {
    let p = socket_path(get, pid, tmp);
    p.with_file_name(format!("sgw-bob-screens-{pid}-{copy}.sock"))
}

pub fn command(exe: &Path, sock: &Path, screen: Option<i64>) -> Option<(PathBuf, Vec<String>)> {
    let mut args: Vec<String> = vec![];
    let prog = if matches!(exe.file_stem().and_then(|s| s.to_str()), Some("sgw") | Some("sgw-rs")) {
        args.push("bob-screens".into());
        exe.to_path_buf()
    } else {
        let sib = exe.parent()?.join(format!("bob_screens{}", std::env::consts::EXE_SUFFIX));
        if !sib.is_file() {
            return None;
        }
        sib
    };
    args.extend(["--sock".to_string(), sock.display().to_string(), "--once".to_string()]);
    if let Some(s) = screen {
        args.extend(["--screen".to_string(), s.to_string()]);
    }
    Some((prog, args))
}

pub fn game_env(sock: &Path, screen: Option<i64>) -> Vec<(String, String)> {
    let mut v = vec![("BOB_SCREENS_SOCK".to_string(), sock.display().to_string())];
    if let Some(s) = screen {
        v.push(("BOB_SCREENS_SCREEN".to_string(), s.to_string()));
    }
    v
}

pub fn plan_screen(plan: Option<&Plan>) -> Option<i64> {
    plan.and_then(|p| p.main_seat()).map(|s| s.screen)
}

pub fn menu_screen(plan: Option<&Plan>, monitors: usize) -> Option<i64> {
    if monitors < 2 || !plan.is_none_or(|p| p.here().len() <= 1) {
        return None;
    }
    let seat = plan_screen(plan).unwrap_or(0);
    Some(if seat == 0 { 1 } else { 0 })
}

pub fn rect_args(rect: Option<&str>) -> Vec<String> {
    rect.filter(|r| !r.is_empty()).map_or(vec![], |r| vec!["--rect".to_string(), r.to_string()])
}

pub fn pad_args(pad: Option<&str>) -> Vec<String> {
    pad.filter(|p| !p.is_empty()).map_or(vec![], |p| vec!["--pad".to_string(), p.to_string()])
}

pub fn menu_args(menu: Option<i64>) -> Vec<String> {
    menu.map_or(vec![], |m| vec!["--menu-screen".to_string(), m.to_string()])
}

pub fn single_player(plan: Option<&Plan>) -> bool {
    plan.is_none_or(|p| p.mode == "local" && p.here().len() <= 1)
}

pub fn back_to_launcher(code: i32, screens_ran: bool, plan: Option<&Plan>) -> bool {
    code == 0 && screens_ran && single_player(plan)
}

pub struct Screens {
    pub child: Child,
    pub sock: PathBuf,
}

impl Screens {
    pub fn start(prog: &Path, args: &[String], sock: &Path, wait: Duration) -> Option<Screens> {
        let _ = std::fs::remove_file(sock);
        let mut child = Command::new(prog).args(args).spawn().ok()?;
        let t0 = Instant::now();
        while t0.elapsed() < wait {
            if sock.exists() {
                return Some(Screens { child, sock: sock.to_path_buf() });
            }
            if matches!(child.try_wait(), Ok(Some(_))) {
                return None;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        let _ = child.kill();
        let _ = child.wait();
        None
    }

    pub fn stop(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_file(&self.sock);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iq_sgwplay::seats::Seat;

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |k| pairs.iter().find(|(a, _)| *a == k).map(|(_, v)| v.to_string())
    }

    #[test]
    fn the_socket_lives_in_the_runtime_dir_else_the_temp_folder() {
        let tmp = Path::new("/tmp");
        assert_eq!(socket_path(&env(&[("XDG_RUNTIME_DIR", "/run/user/1000")]), 42, tmp), PathBuf::from("/run/user/1000/sgw-bob-screens-42.sock"));
        assert_eq!(socket_path(&env(&[]), 42, tmp), PathBuf::from("/tmp/sgw-bob-screens-42.sock"));
        assert_eq!(socket_path(&env(&[("XDG_RUNTIME_DIR", "")]), 7, tmp), PathBuf::from("/tmp/sgw-bob-screens-7.sock"));
        let long = "/very/long/".to_string() + &"d".repeat(120);
        let g = move |k: &str| (k == "XDG_RUNTIME_DIR").then(|| long.clone());
        assert_eq!(socket_path(&g, 1, tmp), PathBuf::from("/tmp/sgw-bob-screens-1.sock"), "a path too long for a Unix socket falls back");
    }

    #[test]
    fn inside_sgw_the_screens_are_a_subcommand() {
        let (p, a) = command(Path::new("/opt/sgw/bin/sgw"), Path::new("/run/s.sock"), Some(1)).unwrap();
        assert_eq!(p, PathBuf::from("/opt/sgw/bin/sgw"));
        assert_eq!(a, ["bob-screens", "--sock", "/run/s.sock", "--once", "--screen", "1"]);
        let (_, a) = command(Path::new("/opt/sgw/bin/sgw"), Path::new("/run/s.sock"), None).unwrap();
        assert_eq!(a, ["bob-screens", "--sock", "/run/s.sock", "--once"]);
    }

    #[test]
    fn a_stand_alone_launcher_uses_the_sibling_binary_if_it_is_there() {
        let d = std::env::temp_dir().join(format!("bobs_launch_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let exe = d.join("bob_launcher");
        assert!(command(&exe, Path::new("/s"), None).is_none(), "no sibling: no screens");
        std::fs::write(d.join("bob_screens"), "").unwrap();
        let (p, a) = command(&exe, Path::new("/s"), None).unwrap();
        assert_eq!(p, d.join("bob_screens"));
        assert_eq!(a, ["--sock", "/s", "--once"]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_game_gets_the_socket_and_the_seats_monitor() {
        assert_eq!(game_env(Path::new("/run/s.sock"), None), [("BOB_SCREENS_SOCK".to_string(), "/run/s.sock".to_string())]);
        let e = game_env(Path::new("/run/s.sock"), Some(2));
        assert_eq!(e[1], ("BOB_SCREENS_SCREEN".to_string(), "2".to_string()));
        assert!(enabled(&env(&[])));
        assert!(!enabled(&env(&[("BOB_SCREENS", "0")])));
    }

    #[test]
    fn the_launcher_comes_back_after_a_single_players_normal_exit() {
        assert!(back_to_launcher(0, true, None));
        assert!(!back_to_launcher(0, false, None), "no screens, as before");
        assert!(!back_to_launcher(3, true, None), "a failed run ends the launcher");
        let one = Plan::new("bob", "local", vec![Seat::with(0, "here", "", 1)]);
        assert!(back_to_launcher(0, true, Some(&one)));
        assert_eq!(plan_screen(Some(&one)), Some(1));
        let host = Plan::new("bob", "host", vec![Seat::with(0, "here", "", 0)]);
        assert!(!back_to_launcher(0, true, Some(&host)));
        let two = Plan::new("bob", "local", vec![Seat::with(0, "here", "", 0), Seat::with(1, "here", "", 1)]);
        assert!(!back_to_launcher(0, true, Some(&two)));
        assert_eq!(plan_screen(None), None);
    }

    #[test]
    fn the_map_menu_goes_to_a_second_monitor_of_a_single_player() {
        assert_eq!(menu_screen(None, 1), None, "one monitor: beside the map");
        assert_eq!(menu_screen(None, 2), Some(1));
        let on1 = Plan::new("bob", "local", vec![Seat::with(0, "here", "", 1)]);
        assert_eq!(menu_screen(Some(&on1), 3), Some(0), "the seat plays on monitor 2: the menu takes monitor 1");
        let host = Plan::new("bob", "host", vec![Seat::with(0, "here", "", 0)]);
        assert_eq!(menu_screen(Some(&host), 2), Some(1), "a network game with one player here");
        let two = Plan::new("bob", "local", vec![Seat::with(0, "here", "", 0), Seat::with(1, "here", "", 1)]);
        assert_eq!(menu_screen(Some(&two), 2), None, "two players here: each monitor is a seat's");
        assert_eq!(menu_args(Some(1)), ["--menu-screen", "1"]);
        assert!(menu_args(None).is_empty());
    }

    #[test]
    fn the_appimage_binary_name_runs_the_screens_through_itself() {
        let sock = std::path::Path::new("/tmp/s.sock");
        for name in ["sgw", "sgw-rs"] {
            let exe = std::path::Path::new("/opt/x/bin").join(name);
            let (prog, args) = command(&exe, sock, None).expect(name);
            assert_eq!(prog, exe);
            assert_eq!(args[0], "bob-screens", "{name}");
        }
    }
}
