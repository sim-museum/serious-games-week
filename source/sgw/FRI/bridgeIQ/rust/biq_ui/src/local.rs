// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::together::Role;
use crate::{pad, Ctl, State};
use biq_core::models::{seat_from_char, Seat};
use iq_sgwplay::local::ChildRole;
use iq_sgwplay::screens::{parse_listmonitors, Monitor};
use iq_sgwplay::seats::{Seat as PSeat, KEYBOARD};
use std::path::PathBuf;
use std::process::{Child, Command};

pub fn copy_base(seat: i64) -> PathBuf {
    let tag = if (0..4).contains(&seat) { seat.to_string() } else { "any".to_string() };
    let home = std::env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"));
    home.join(".cache/sgw/copies").join(format!("bridgeiq_seat{tag}"))
}

pub fn isolate_child(role: &ChildRole) {
    let base = copy_base(role.seat);
    unsafe {
        if std::env::var_os("BIQ_COPY_DIR").is_none_or(|v| v.is_empty()) {
            std::env::set_var("BIQ_COPY_DIR", &base);
        }
        if std::env::var_os("BIQ_LOG_DIR").is_none() {
            std::env::set_var("BIQ_LOG_DIR", crate::paths::player_dir());
        }
    }
}

pub fn spawn_added(env: &[(String, String)], k: usize) -> std::io::Result<Child> {
    let exe = match std::env::var_os("BIQ_CHILD_EXE").filter(|v| !v.is_empty()) {
        Some(e) => PathBuf::from(e),
        None => std::env::current_exe()?,
    };
    let base = copy_base(-1).with_file_name(format!("bridgeiq_added{k}"));
    let mut cmd = Command::new(exe);
    if let Some(log) = cache_sgw().map(|c| c.join(format!("bridgeiq_added{k}.log"))) {
        if let Ok(f) = std::fs::OpenOptions::new().create(true).append(true).open(&log) {
            use std::io::Write;
            let mut f2 = f;
            let _ = writeln!(f2, "--- copy for an added player started at {} (seconds since 1970)", now_secs());
            if let Ok(g) = f2.try_clone() {
                cmd.stdout(std::process::Stdio::from(g));
            }
            cmd.stderr(std::process::Stdio::from(f2));
        }
    }
    for key in ["SGW_PAD", "SGW_COLOUR", "SGW_PLAN", "SGW_LOBBY"] {
        cmd.env_remove(key);
    }
    cmd.envs(env.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    cmd.env("BIQ_COPY_DIR", &base).env("BIQ_LOG_DIR", base.join("Bridge"));
    cmd.spawn()
}

pub fn spawn_copy(seat: &PSeat, host: &str, port: i64, token: &str, tile: Option<iq_sgwplay::windows_here::Tile>) -> std::io::Result<Child> {
    let exe = match std::env::var_os("BIQ_CHILD_EXE").filter(|v| !v.is_empty()) {
        Some(e) => PathBuf::from(e),
        None => std::env::current_exe()?,
    };
    let base = copy_base(seat.index);
    let mut cmd = Command::new(exe);
    if let Some(log) = seat_log(seat.index) {
        if let Ok(f) = std::fs::OpenOptions::new().create(true).append(true).open(&log) {
            use std::io::Write;
            let mut f2 = f;
            let _ = writeln!(f2, "--- copy for seat {} started at {} (seconds since 1970)", seat.index, now_secs());
            if let Ok(g) = f2.try_clone() {
                cmd.stdout(std::process::Stdio::from(g));
            }
            cmd.stderr(std::process::Stdio::from(f2));
        }
    }
    cmd.env("SGW_CHILD", "1")
        .env("SGW_JOIN", format!("{host}:{port}"))
        .env("SGW_SEAT", seat.index.to_string())
        .env("SGW_SCREEN", seat.screen.to_string())
        .env("SGW_NAME", &seat.name)
        .env("SGW_COLOUR", &seat.colour)
        .env("SGW_PASSWORD", token)
        .env("BIQ_COPY_DIR", &base)
        .env("BIQ_LOG_DIR", base.join("Bridge"))
        .env_remove("SGW_PLAN")
        .env_remove("SGW_LOBBY");
    match tile {
        Some(t) => {
            let (k, v) = t.to_env();
            cmd.env(k, v);
        }
        None => {
            cmd.env_remove(iq_sgwplay::windows_here::ENV);
        }
    }
    if seat.device != KEYBOARD && !seat.device.is_empty() {
        cmd.env("SGW_PAD", &seat.device);
    } else {
        cmd.env_remove("SGW_PAD");
    }
    cmd.spawn()
}

fn cache_sgw() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from)?;
    let d = home.join(".cache/sgw");
    std::fs::create_dir_all(&d).ok()?;
    Some(d)
}

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub fn seat_log(seat: i64) -> Option<PathBuf> {
    let tag = if (0..4).contains(&seat) { seat.to_string() } else { "any".to_string() };
    Some(cache_sgw()?.join(format!("bridgeiq_seat{tag}.log")))
}

pub fn install_crash_report(who: &str) {
    let who = who.to_string();
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if std::thread::current().name() == Some("main") {
            if let Some(d) = cache_sgw() {
                let text = format!("Bridge ({who}) stopped at {} (seconds since 1970)\n{info}\n\n{}\n\n", now_secs(), std::backtrace::Backtrace::force_capture());
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(d.join(format!("bridgeiq_crash_{who}.log"))) {
                    use std::io::Write;
                    let _ = f.write_all(text.as_bytes());
                }
            }
        }
        prev(info);
    }));
}

static QUIT_REASON: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
static LAST_KEY: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

pub fn note_quit(reason: &str) {
    if let Ok(mut r) = QUIT_REASON.lock() {
        *r = reason.to_string();
    }
}

pub fn note_key(text: &str, ctrl: bool, alt: bool) {
    if let Ok(mut k) = LAST_KEY.lock() {
        let shown: String = text.chars().map(|c| if c.is_control() { format!("\\u{{{:x}}}", c as u32) } else { c.to_string() }).collect();
        *k = format!("{}{}{}", if ctrl { "Ctrl+" } else { "" }, if alt { "Alt+" } else { "" }, shown);
    }
}

pub fn log_exit(who: &str, table: &str) {
    let reason = QUIT_REASON.lock().map(|r| r.clone()).unwrap_or_default();
    let reason = if reason.is_empty() { "the window was closed (close button, desktop or suite)".to_string() } else { reason };
    let key = LAST_KEY.lock().map(|k| k.clone()).unwrap_or_default();
    if let Some(d) = cache_sgw() {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(d.join("bridgeiq_exit.log")) {
            use std::io::Write;
            let _ = writeln!(f, "{} Bridge ({who}) ended: {reason}; last key {key:?}; {table}", now_secs());
        }
    }
}

pub fn monitors() -> Vec<Monitor> {
    let text = Command::new("xrandr").arg("--listmonitors").output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    let mut m = parse_listmonitors(&text);
    if let Some(p) = m.iter().position(|s| s.primary) {
        let first = m.remove(p);
        m.insert(0, first);
    }
    if m.len() > 1 {
        m[1..].sort_by_key(|s| (s.x, s.y));
    }
    m
}

pub fn window_places(main_screen: i64, copies: &[i64]) -> Vec<iq_sgwplay::windows_here::Tile> {
    let list: Vec<(i64, i64)> = copies.iter().enumerate().map(|(k, s)| (k as i64, *s)).collect();
    iq_sgwplay::windows_here::tiles_for(main_screen, &list).into_iter().map(|(_, t)| t).collect()
}

pub fn token() -> String {
    let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let mix = (n as u64) ^ ((std::process::id() as u64) << 32) ^ (&n as *const u128 as u64).rotate_left(17);
    format!("{mix:016x}")
}

impl Ctl {
    pub fn place_seat_window(&self, screen: i64) {
        if std::env::var_os("SGW_SCREENS").is_some() || screen < 0 {
            return;
        }
        let (c, weak) = (self.clone(), self.win.clone());
        slint::Timer::single_shot(std::time::Duration::from_millis(400), move || {
            if let Some(w) = weak.upgrade() {
                use slint::ComponentHandle;
                let mut wm = c.shared.lock().unwrap().wm.clone();
                wm.lobby(screen, w.window());
                c.shared.lock().unwrap().wm = wm;
            }
        });
    }

    pub fn stop_children(&self) {
        let kids: Vec<Child> = std::mem::take(&mut self.shared.lock().unwrap().children);
        for mut c in kids {
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    pub fn start_copies(&self, seats: &[PSeat], host: &str, port: i64, token: &str) {
        let mut failed = vec![];
        let main_screen = self.shared.lock().unwrap().wm.seat.unwrap_or(0).max(0);
        let places = window_places(main_screen, &seats.iter().map(|s| s.screen).collect::<Vec<_>>());
        for (k, s) in seats.iter().enumerate() {
            let mut s = s.clone();
            if s.name.is_empty() {
                s.name = "Pad player".into();
            }
            self.shared.lock().unwrap().pad.owners.give(&s.device);
            self.shared.lock().unwrap().pad.owners.give(&crate::pad::local_pad_id(&s.device));
            s.device = crate::pad::stable_pad_id(&crate::pad::local_pad_id(&s.device));
            match spawn_copy(&s, host, port, token, places.get(k + 1).copied()) {
                Ok(c) => self.shared.lock().unwrap().children.push(c),
                Err(e) => failed.push(format!("{e}")),
            }
        }
        if !failed.is_empty() {
            self.say(&format!("A second player's window did not start: {}", failed.join("; ")));
        }
    }

    pub fn local_ready_check(&self) {
        let ready = {
            let s = self.shared.lock().unwrap();
            match (&s.local_wait, s.net.as_ref().map(|n| &n.role)) {
                (Some(want), Some(Role::Host(h))) => {
                    let map = h.table.server.seat_map();
                    want.iter().all(|seat| map.iter().any(|(c, n)| seat_from_char(*c) == Some(*seat) && n.is_some()))
                }
                _ => false,
            }
        };
        if ready {
            self.shared.lock().unwrap().local_wait = None;
            self.room_start();
        }
    }

    pub fn start_child(&self, role: Option<ChildRole>) -> bool {
        self.start_added(role, iq_sgwplay::local::added_in_room())
    }

    pub fn start_added(&self, role: Option<ChildRole>, room: bool) -> bool {
        let Some(role) = role else { return false };
        if room {
            self.seat_placed(role.screen);
            self.shared.lock().unwrap().wm.tile = Some(iq_sgwplay::windows_here::Tile::from_env().unwrap_or_else(|| iq_sgwplay::windows_here::Tile::pair(1)));
            self.place_seat_window(role.screen);
            {
                let mut s = self.shared.lock().unwrap();
                s.me_name = role.name.clone();
                s.me_colour = role.colour.clone();
                s.added_here = true;
            }
            self.net_join_seat(&role.name, &role.host, role.port as u16, &role.password, None);
            self.shared.lock().unwrap().pad.owners = iq_pad::seat::PadOwners::copy(&role.pad);
            if !role.pad.is_empty() {
                self.pad_attach(&role.pad);
            }
            self.show();
            return true;
        }
        self.seat_placed(role.screen);
        self.shared.lock().unwrap().wm.tile = Some(iq_sgwplay::windows_here::Tile::from_env().unwrap_or_else(|| iq_sgwplay::windows_here::Tile::pair(1)));
        self.place_seat_window(role.screen);
        let name = role.name.clone();
        {
            let mut s = self.shared.lock().unwrap();
            s.me_name = role.name.clone();
            s.me_colour = role.colour.clone();
        }
        let want: Option<Seat> = if (0..4).contains(&role.seat) { Some(role.seat as Seat) } else { None };
        self.shared.lock().unwrap().child = Some(role.clone());
        self.net_join_seat(&name, &role.host, role.port as u16, &role.password, want);
        self.shared.lock().unwrap().pad.owners = iq_pad::seat::PadOwners::copy(&role.pad);
        if !role.pad.is_empty() {
            self.pad_attach(&role.pad);
        }
        self.show();
        true
    }

    pub fn child_follow_host(&self) {
        if self.shared.lock().unwrap().child.is_none() {
            return;
        }
        self.shared.lock().unwrap().note.hint = "The host's window has gone. Your scores are kept here.".into();
        self.show();
        let weak = self.win.clone();
        let t = slint::Timer::default();
        t.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(500), move || {
            if weak.upgrade().is_some_and(|w| !w.get_overlay_open()) {
                let _ = slint::quit_event_loop();
            }
        });
        std::mem::forget(t);
    }
}

pub fn is_copy(s: &State) -> bool {
    s.child.is_some()
}

#[allow(dead_code)]
fn keep(_: &dyn Fn(&str)) {
    let _ = pad::STRAINS;
}

#[cfg(test)]
mod window_place_tests {
    use super::window_places;
    use iq_sgwplay::windows_here::{start, Start, Tile};

    #[test]
    fn several_players_here_get_ordinary_windows() {
        assert!(window_places(0, &[]).is_empty());
        assert_eq!(start(window_places(0, &[]).first().copied()), Start::GameDefault);
        let two = window_places(0, &[1]);
        assert_eq!(two, vec![Tile { windows: 2, slot: 0, on_monitor: 1 }; 2], "a monitor each");
        assert!(matches!(start(two.first().copied()), Start::Window(_)));
        assert_eq!(window_places(0, &[0]), vec![Tile::pair(0), Tile::pair(1)]);
        let four = window_places(0, &[0, 1, 1]);
        assert_eq!(four.iter().map(|t| (t.windows, t.slot, t.on_monitor)).collect::<Vec<_>>(), vec![(4, 0, 2), (4, 1, 2), (4, 0, 2), (4, 1, 2)]);
    }
}
