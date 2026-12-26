// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_sgwplay::discovery::parse_address;
use iq_sgwplay::screens::Monitor;
use iq_sgwplay::seats::{KEYBOARD, Plan, Seat, plan_from_env};
use iq_sgwplay::windows_here::{Tile, tiles_for};
use std::path::{Path, PathBuf};

pub const GAME: &str = "bob";
pub const TITLE: &str = "Combat Flight Sim 1940";
pub const BOB_PORT: i64 = 47624;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MpGame {
    Quick(u32),
    Campaign(u8),
}

impl MpGame {
    pub fn env_value(&self) -> String {
        match self {
            MpGame::Quick(i) => format!("quick:{i}"),
            MpGame::Campaign(p) => format!("campaign:{}", p.min(&3)),
        }
    }

    pub fn parse(v: &str) -> Option<MpGame> {
        let (k, n) = v.split_once(':').unwrap_or((v, "0"));
        let n: u32 = n.trim().parse().ok()?;
        match k.trim() {
            "quick" => MP_QUICK.iter().any(|q| q.0 == n).then_some(MpGame::Quick(n)),
            "campaign" => (n <= 3).then_some(MpGame::Campaign(n as u8)),
            _ => None,
        }
    }
}

pub fn mp_game_env(game: MpGame, side: u8) -> Vec<(String, String)> {
    vec![kv("BOB_MP_GAME", game.env_value()), kv("BOB_MP_SIDE", if side == 1 { "luftwaffe" } else { "raf" })]
}

pub const MP_MAX_PLAYERS: usize = 8;

pub const MP_QUICK: [(u32, u32, u32); 34] = [
    (32, 12, 13),
    (12, 1, 1),
    (28, 12, 3), (24, 16, 7), (23, 4, 3), (25, 8, 12), (26, 12, 6), (27, 16, 6), (29, 16, 6), (30, 8, 6), (31, 12, 3),
    (33, 16, 6),
    (19, 4, 0), (20, 24, 24), (21, 24, 24), (22, 24, 24),
    (16, 12, 24), (17, 12, 24), (18, 6, 8),
    (11, 4, 4), (13, 12, 12), (14, 12, 8), (15, 9, 12),
    (0, 4, 4), (1, 4, 4), (2, 4, 4), (3, 12, 12), (4, 12, 12), (5, 4, 4), (6, 12, 12), (7, 4, 4), (8, 4, 4), (9, 4, 4), (10, 4, 4),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MpSideRule {
    Any,
    Opposite,
    Same,
}

pub fn mp_side_rule(i: u32) -> MpSideRule {
    match i {
        12 => MpSideRule::Opposite,
        0..=11 => MpSideRule::Same,
        _ => MpSideRule::Any,
    }
}

pub fn mp_side_rule_of_game(g: MpGame) -> Option<MpSideRule> {
    match g {
        MpGame::Quick(i) => Some(mp_side_rule(i)),
        MpGame::Campaign(_) => None,
    }
}

pub fn mp_places(i: u32) -> Option<usize> {
    match mp_side_rule(i) {
        MpSideRule::Opposite => Some(2),
        MpSideRule::Same if !matches!(i, 3 | 4 | 6) => Some(4),
        MpSideRule::Same | MpSideRule::Any => None,
    }
}

pub fn mp_quick_places(i: u32) -> usize {
    let seats = MP_QUICK.iter().find(|m| m.0 == i).map_or(0, |m| (m.1 + m.2) as usize);
    match mp_side_rule(i) {
        MpSideRule::Opposite => 2,
        MpSideRule::Same => mp_places(i).unwrap_or(12),
        MpSideRule::Any => seats,
    }
    .min(MP_MAX_PLAYERS)
}

pub const MP_QUICK_AIRCRAFT: [(u32, &str, &str); 34] = [
    (0, "Spitfire", "Bf 109"), (1, "Spitfire", "Bf 109"), (2, "Spitfire", "Bf 109"), (3, "Spitfire", "Bf 109"),
    (4, "Spitfire", "Bf 109"), (5, "Spitfire", "Bf 109"), (6, "Spitfire", "Bf 109"), (7, "Spitfire", "Bf 109"),
    (8, "Spitfire", "Bf 109"), (9, "Spitfire", "Bf 109"), (10, "Spitfire", "Bf 109"), (11, "Spitfire", "Bf 109"),
    (12, "Spitfire", "Bf 109"), (13, "Spitfire", "Bf 109"), (14, "Spitfire", "Bf 109"), (15, "Spitfire", "Bf 109"),
    (16, "Spitfire", "Bf 109, Ju 87"), (17, "Spitfire", "Bf 109, Ju 87"), (18, "Spitfire", "Bf 110"), (19, "Spitfire", ""),
    (20, "Spitfire, Hurricane", "Bf 109"), (21, "Spitfire, Hurricane", "Bf 109"), (22, "Spitfire, Hurricane", "Bf 109"),
    (23, "Hurricane", "Bf 109"), (24, "Spitfire, Hurricane", "Bf 110, Ju 87"), (25, "Spitfire, Hurricane", "Bf 109, Ju 87"),
    (26, "Spitfire, Hurricane", "Bf 109"), (27, "Spitfire, Hurricane", "Bf 109, Bf 110"), (28, "Spitfire, Hurricane", "Bf 109"),
    (29, "Spitfire, Hurricane", "Bf 109, Bf 110"), (30, "Spitfire, Hurricane", "Bf 110"), (31, "Spitfire, Hurricane", "Bf 110"),
    (32, "Spitfire, Hurricane", "Bf 109, Ju 87"), (33, "Spitfire, Hurricane", "Bf 110"),
];

pub fn mp_quick_aircraft(i: u32) -> Option<(&'static str, &'static str)> {
    MP_QUICK_AIRCRAFT.iter().find(|m| m.0 == i).map(|m| (m.1, m.2))
}

pub fn mp_rule_side(i: u32, host_side: u8, n: usize, wanted: u8) -> Option<u8> {
    match mp_side_rule(i) {
        MpSideRule::Any => Some(wanted),
        MpSideRule::Same => mp_places(i).is_none_or(|p| n < p).then_some(host_side),
        MpSideRule::Opposite => match n {
            0 => Some(host_side),
            1 => Some(1 - host_side.min(1)),
            _ => None,
        },
    }
}

pub const MP_QUICK_DEFAULT: u32 = 32;

pub const CAMPAIGN_PHASES: [&str; 4] = ["Convoys", "Eagle Attack", "Critical Period", "Blitz"];

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Guest {
    pub env: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Setup {
    pub env: Vec<(String, String)>,
    pub guests: Vec<Guest>,
    pub notes: Vec<String>,
}

pub const MAX_COPIES: usize = 4;
const NAME_LEN: usize = 20;

fn pilot_name(seat: Option<&Seat>, fallback: &str, n: usize) -> String {
    let seat_name = seat.map(|s| s.name.trim().to_string()).filter(|s| !s.is_empty());
    let fb = fallback.trim();
    let name = seat_name.unwrap_or_else(|| if n == 0 && !fb.is_empty() { fb.to_string() } else { format!("Pilot {}", n + 1) });
    name.chars().take(NAME_LEN).collect()
}

fn kv(k: &str, v: impl Into<String>) -> (String, String) {
    (k.to_string(), v.into())
}

pub fn engine_env(cmd: &mut std::process::Command) {
    if !cmd.get_envs().any(|(k, _)| k == "BOB_WINTITLE") {
        cmd.env("BOB_WINTITLE", TITLE);
    }
    if let Some(o) = lab_owner() {
        cmd.env(LAB_OWNER, o);
    }
    cmd.env("SGW_BUILD", iq_common::release::version());
    if screens_required(&|k| std::env::var(k).ok(), cmd) {
        cmd.env("BOB_SCREENS_REQUIRED", "1");
    }
}

pub const LAB_OWNER: &str = "SGW_LAB_OWNER";

pub fn lab_owner() -> Option<String> {
    let pid = std::process::id();
    proc_start(pid).map(|st| format!("{pid} {st}"))
}

pub fn proc_start(pid: u32) -> Option<u64> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, STILL_ACTIVE};
        use windows_sys::Win32::System::Threading::{GetExitCodeProcess, GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
        unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return None;
            }
            let z = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
            let (mut c, mut e, mut k, mut u, mut code) = (z, z, z, z, 0u32);
            let ok = GetProcessTimes(h, &mut c, &mut e, &mut k, &mut u) != 0 && GetExitCodeProcess(h, &mut code) != 0 && code == STILL_ACTIVE as u32;
            CloseHandle(h);
            ok.then(|| ((c.dwHighDateTime as u64) << 32) | c.dwLowDateTime as u64).filter(|v| *v != 0)
        }
    }
    #[cfg(target_vendor = "apple")]
    {
        iq_common::procs::start_time(pid)
    }
    #[cfg(not(any(windows, target_vendor = "apple")))]
    {
        let s = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
        let rest = &s[s.rfind(')')? + 1..];
        rest.split_whitespace().nth(22 - 3)?.parse().ok()
    }
}

pub const NO_SCREENS: i32 = 76;

pub fn screens_required(get: &dyn Fn(&str) -> Option<String>, cmd: &std::process::Command) -> bool {
    let off_here = cmd.get_envs().any(|(k, v)| k == "BOB_SCREENS" && v.is_some_and(|v| v == "0"));
    !(off_here || get("BOB_SCREENS").as_deref() == Some("0"))
}

pub fn seat_title(name: &str) -> String {
    format!("{name} - {TITLE}")
}

pub fn seat_rect(monitors: &[Monitor], screen: i64, tile: Tile) -> Option<String> {
    let m = monitors.get(usize::try_from(screen).ok()?)?;
    let (x, y, w, h) = tile.rect((m.x as i32, m.y as i32, m.w.max(0) as u32, m.h.max(0) as u32));
    Some(format!("{x},{y},{w},{h}"))
}

pub fn other_pilots_here(plan: &Plan) -> Vec<String> {
    let main = plan.main_seat();
    let mut seats: Vec<&Seat> = main.into_iter().collect();
    seats.extend(plan.here().into_iter().filter(|x| main.map_or(true, |m| !std::ptr::eq(*x, m))));
    seats.extend(plan.extra.iter());
    seats.truncate(MAX_COPIES);
    seats.iter().enumerate().skip(1).map(|(i, s)| pilot_name(Some(s), &plan.name, i)).collect()
}

pub fn other_pilots_monitors(plan: &Plan) -> Vec<i64> {
    let main = plan.main_seat();
    let mut seats: Vec<&Seat> = main.into_iter().collect();
    seats.extend(plan.here().into_iter().filter(|x| main.map_or(true, |m| !std::ptr::eq(*x, m))));
    seats.extend(plan.extra.iter());
    seats.truncate(MAX_COPIES);
    seats.iter().skip(1).map(|s| s.screen).collect()
}

pub fn copy_side(extra: &[(String, String)], copy: usize) -> Option<(String, String)> {
    let own = format!("BOB_MP_SIDE_{copy}");
    extra.iter().find(|(k, _)| *k == own).or_else(|| extra.iter().find(|(k, _)| k == "BOB_MP_SIDE")).map(|(_, v)| ("BOB_MP_SIDE".to_string(), v.clone()))
}

fn is_copy_screens_key(k: &str) -> bool {
    ["BOB_SCREENS_SOCK_", "BOB_SCREENS_SCREEN_"].iter().any(|p| k.strip_prefix(p).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())))
}

pub fn copy_screens(extra: &[(String, String)], copy: usize) -> Vec<(String, String)> {
    let mut v = vec![];
    for key in ["BOB_SCREENS_SOCK", "BOB_SCREENS_SCREEN"] {
        let own = format!("{key}_{copy}");
        if let Some((_, val)) = extra.iter().find(|(k, _)| *k == own) {
            v.push((key.to_string(), val.clone()));
        }
    }
    v
}

pub fn setup_for(plan: &Plan) -> Result<Setup, String> {
    setup_for_on(plan, &[])
}

pub fn setup_for_on(plan: &Plan, monitors: &[Monitor]) -> Result<Setup, String> {
    if !plan.game.is_empty() && plan.game != GAME {
        return Err(format!("the plan is for {:?}, not {GAME}", plan.game));
    }
    let mut s = Setup::default();
    let mode = if plan.mode.is_empty() { "local" } else { plan.mode.as_str() };
    let main = plan.main_seat();
    let mut seats: Vec<&Seat> = main.into_iter().collect();
    seats.extend(plan.here().into_iter().filter(|x| main.map_or(true, |m| !std::ptr::eq(*x, m))));
    seats.extend(plan.extra.iter());
    if seats.len() > MAX_COPIES {
        s.notes.push(format!("{TITLE}: {} seats here, only {MAX_COPIES} copies start", seats.len()));
        seats.truncate(MAX_COPIES);
    }
    let copies = seats.len().max(1);
    let multi = copies >= 2;
    if multi {
        let mut screens: Vec<i64> = seats.iter().map(|x| x.screen).collect();
        screens.sort();
        screens.dedup();
        if screens.len() < seats.len() {
            s.notes.push(format!("{TITLE}: two seats share a monitor; their windows are placed side by side (a window covered by another runs slowly)"));
        }
    }
    let places: Vec<(Option<i64>, Tile)> = if multi {
        let copies: Vec<(i64, i64)> = seats.iter().enumerate().skip(1).map(|(i, x)| (i as i64, x.screen)).collect();
        tiles_for(seats[0].screen, &copies)
    } else {
        vec![]
    };
    let port = if plan.port > 0 { plan.port } else { BOB_PORT };
    let (jhost, jport) = if mode == "join" {
        let (host, p) = parse_address(&plan.address, BOB_PORT);
        let host = host.ok_or_else(|| format!("join: no host in the address {:?}", plan.address))?;
        let p = p.ok_or_else(|| format!("join: the port in {:?} is not a number", plan.address))?;
        (host, p)
    } else {
        ("127.0.0.1".to_string(), port)
    };
    let common = |env: &mut Vec<(String, String)>, role: &str, i: usize, seat: Option<&Seat>, p: i64| {
        env.push(kv("BOB_MP_ROLE", role));
        env.push(kv("BOB_MP_NAME", pilot_name(seat, &plan.name, i)));
        let pw = iq_sgwplay::joinauth::clean(&plan.password);
        if !pw.is_empty() {
            env.push(kv("BOB_NET_PASSWORD", pw));
        }
        if p != BOB_PORT {
            env.push(kv("BOB_DPLAY_PORT", p.to_string()));
        }
        if let Some(d) = seat.map(|x| x.device.as_str()) {
            if d == KEYBOARD {
                if multi {
                    env.push(kv("BOB_JOY", "none"));
                }
            } else if !d.is_empty() {
                let real = if d.starts_with("/dev/input/by-id/") { std::fs::canonicalize(d).ok().map(|p| p.display().to_string()) } else { None };
                env.push(kv("BOB_JOY", real.as_deref().unwrap_or(d)));
            }
        }
        if multi {
            let screen = seat.map_or(i as i64, |x| x.screen);
            env.push(kv("BOB_WINDOW_DISPLAY", screen.to_string()));
            let want = if i == 0 { None } else { Some(i as i64) };
            if let Some((_, t)) = places.iter().find(|(w, _)| *w == want) {
                let (k, v) = t.to_env();
                env.push((k, v));
                if let Some(r) = seat_rect(monitors, screen, *t) {
                    env.push(kv("BOB_WINRECT", r));
                }
            }
            env.push(kv("BOB_WINTITLE", seat_title(&pilot_name(seat, &plan.name, i))));
            if i == 0 {
                let mut other: Vec<String> = seats.iter().skip(1).map(|x| x.screen.to_string()).collect();
                other.dedup();
                env.push(kv("BOB_LIVELAB_AVOID", other.join(",")));
            } else {
                env.push(kv("BOB_LIVE_REPLAYLAB", "0"));
            }
        }
    };
    match mode {
        "local" if !multi => {}
        "local" | "host" => {
            let mut env = vec![];
            common(&mut env, "host", 0, seats.first().copied(), port);
            if multi {
                env.push(kv("BOB_MP_SEATS", copies.to_string()));
                let names: Vec<String> = seats.iter().enumerate().skip(1).map(|(i, x)| pilot_name(Some(x), &plan.name, i).replace(',', " ")).collect();
                env.push(kv("BOB_MP_EXPECT", names.join(",")));
            }
            s.env = env;
            for (i, seat) in seats.iter().enumerate().skip(1) {
                let mut g = vec![kv("BOB_DPLAY_HOST", jhost.clone())];
                common(&mut g, "join", i, Some(seat), jport);
                s.guests.push(Guest { env: g });
            }
        }
        "join" => {
            let mut env = vec![kv("BOB_DPLAY_HOST", jhost.clone())];
            common(&mut env, "join", 0, seats.first().copied(), jport);
            s.env = env;
            for (i, seat) in seats.iter().enumerate().skip(1) {
                let mut g = vec![kv("BOB_DPLAY_HOST", jhost.clone())];
                common(&mut g, "join", i, Some(seat), jport);
                s.guests.push(Guest { env: g });
            }
        }
        other => return Err(format!("unknown mode {other:?}")),
    }
    Ok(s)
}

pub fn host_answers(host: &str, port: i64, wait: std::time::Duration) -> bool {
    use std::net::{ToSocketAddrs, UdpSocket};
    use std::time::Instant;
    let Ok(port) = u16::try_from(port) else { return false };
    let Some(to) = (host, port).to_socket_addrs().ok().and_then(|mut a| a.find(|a| a.is_ipv4())) else { return false };
    let Ok(sock) = UdpSocket::bind(("0.0.0.0", 0)) else { return false };
    let mut probe = [0u8; 16];
    probe[..4].copy_from_slice(&0x424f_4250u32.to_le_bytes());
    probe[4..8].copy_from_slice(&1u32.to_le_bytes());
    let end = Instant::now() + wait;
    let mut next_send = Instant::now();
    let mut buf = [0u8; 2048];
    while Instant::now() < end {
        if Instant::now() >= next_send {
            let _ = sock.send_to(&probe, to);
            next_send = Instant::now() + std::time::Duration::from_millis(300);
        }
        let left = end.saturating_duration_since(Instant::now()).min(std::time::Duration::from_millis(100));
        if left.is_zero() || sock.set_read_timeout(Some(left)).is_err() {
            break;
        }
        if let Ok((n, _)) = sock.recv_from(&mut buf) {
            let word = |k: usize| u32::from_le_bytes([buf[k], buf[k + 1], buf[k + 2], buf[k + 3]]);
            if n >= 16 && matches!(word(0), 0x424f_4250 | 0x4342_4f42) && word(4) == 2 {
                return true;
            }
        }
    }
    false
}

pub fn join_check(plan: &Plan, wait: std::time::Duration) -> Option<String> {
    if plan.mode != "join" || wait.is_zero() {
        return None;
    }
    let (host, port) = parse_address(&plan.address, BOB_PORT);
    let (Some(host), Some(port)) = (host, port) else { return None };
    if host_answers(&host, port, wait) {
        return None;
    }
    Some(format!("No game is hosted at {host}:{port} yet. Is the host's game open?"))
}

pub fn drive_c_for(get: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let get = |k: &str| get(k).filter(|v| !v.is_empty());
    if let Some(d) = get("BOB_DRIVE_C") {
        return Some(PathBuf::from(d));
    }
    let home = get("HOME").map(PathBuf::from);
    let dest = get("BOB_HOME").map(PathBuf::from).or_else(|| get("SGW_HOME").map(|h| Path::new(&h).join("bob"))).or_else(|| {
        get("XDG_DATA_HOME").map(PathBuf::from).or_else(|| home.as_ref().map(|h| h.join(".local/share"))).map(|d| d.join("sgw/bob"))
    });
    if let Some(d) = dest.filter(|d| d.join(".installed").exists()) {
        return Some(d.join("drive_c"));
    }
    home.map(|h| h.join("sgl/TUE/BattleOfBritain/WP/drive_c")).filter(|d| d.is_dir())
}

pub fn seat_player_dir(get: &dyn Fn(&str) -> Option<String>, n: usize) -> Option<PathBuf> {
    let base = get("BOB_PLAYER_DIR").filter(|v| !v.is_empty()).map(PathBuf::from)
        .or_else(|| get("HOME").filter(|v| !v.is_empty()).map(|h| Path::new(&h).join("sgw/Flight Sim/Battle of Britain")))?;
    Some(base.join(format!("seat{n}")))
}

const GAME_REL: [&str; 3] = ["Program Files", "Rowan Software", "Battle Of Britain"];

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let t = to.join(e.file_name());
        if e.path().is_dir() {
            copy_dir(&e.path(), &t)?;
        } else {
            std::fs::copy(e.path(), &t)?;
        }
    }
    Ok(())
}

pub fn make_farm(real_c: &Path, farm_c: &Path) -> std::io::Result<()> {
    let mut real = real_c.to_path_buf();
    let mut farm = farm_c.to_path_buf();
    for level in 0..=GAME_REL.len() {
        std::fs::create_dir_all(&farm)?;
        let next = GAME_REL.get(level).copied();
        for e in std::fs::read_dir(&real)? {
            let e = e?;
            let name = e.file_name();
            let n = name.to_string_lossy().to_string();
            let dst = farm.join(&name);
            if level < GAME_REL.len() {
                if Some(n.as_str()) == next {
                    continue;
                }
            } else {
                if n == "acmi_current.txt" {
                    continue;
                }
                if n.eq_ignore_ascii_case("SAVEGAME") || n.eq_ignore_ascii_case("VIDEOS") {
                    if e.path().is_dir() {
                        copy_dir(&e.path(), &dst)?;
                    }
                    continue;
                }
            }
            #[cfg(unix)]
            std::os::unix::fs::symlink(e.path(), &dst)?;
            #[cfg(not(unix))]
            return Err(std::io::Error::new(std::io::ErrorKind::Unsupported, format!("{}: the flight sim is not in this version", dst.display())));
        }
        if let Some(n) = next {
            real = real.join(n);
            farm = farm.join(n);
        }
    }
    Ok(())
}

pub fn launcher_in(root: &Path) -> Option<PathBuf> {
    LAUNCHERS.iter().map(|r| root.join(r)).find(|p| p.is_file())
}

#[cfg(windows)]
const LAUNCHERS: &[&str] = &["SUN/bob.exe"];
#[cfg(target_os = "macos")]
const LAUNCHERS: &[&str] = &["SUN/bob"];
#[cfg(not(any(windows, target_os = "macos")))]
const LAUNCHERS: &[&str] = &["SUN/bob.AppDir/AppRun", "SUN/bob-run.sh"];

pub fn install_dir(get: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let get = |k: &str| get(k).filter(|v| !v.is_empty());
    get("BOB_HOME").map(PathBuf::from).or_else(|| get("SGW_HOME").map(|h| Path::new(&h).join("bob"))).or_else(|| {
        get("XDG_DATA_HOME").map(PathBuf::from).or_else(|| get("HOME").map(|h| Path::new(&h).join(".local/share"))).map(|d| d.join("sgw").join("bob"))
    })
}

pub fn copy_tree(from: &Path, to: &Path) -> std::io::Result<u64> {
    std::fs::create_dir_all(to)?;
    let mut n = 0;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let (src, dst) = (e.path(), to.join(e.file_name()));
        if e.file_type()?.is_dir() {
            n += copy_tree(&src, &dst)?;
        } else {
            n += std::fs::copy(&src, &dst)?;
        }
    }
    Ok(n)
}

pub fn slashed(p: &Path) -> String {
    p.display().to_string().replace('\\', "/")
}

pub fn windows_engine(cmd: &mut std::process::Command, exe: &Path, get: &dyn Fn(&str) -> Option<String>) -> Result<(), String> {
    let sun = exe.parent().unwrap_or(Path::new("."));
    let set_here: Vec<String> = cmd.get_envs().filter(|(_, v)| v.is_some()).map(|(n, _)| n.to_string_lossy().into_owned()).collect();
    let has = |k: &str| get(k).is_some_and(|v| !v.is_empty()) || set_here.iter().any(|n| n == k);
    let drive_c = match get("BOB_DRIVE_C").filter(|v| !v.is_empty()) {
        Some(d) => PathBuf::from(d),
        None => {
            let dest = install_dir(get).ok_or("no folder to install the game data into (LOCALAPPDATA or HOME is not set)")?;
            if !dest.join(".installed").exists() {
                eprintln!("{TITLE}, first run: installing the game data into {} (about 0.8 GB, once)...", dest.display());
                copy_tree(&sun.join("drive_c"), &dest.join("drive_c")).map_err(|e| format!("cannot install the game data into {}: {e}", dest.display()))?;
                std::fs::write(dest.join(".installed"), "").map_err(|e| e.to_string())?;
            }
            dest.join("drive_c")
        }
    };
    let game = drive_c.join("Program Files").join("Rowan Software").join("Battle Of Britain");
    if !game.is_dir() {
        return Err(format!("the game folder is missing: {}", game.display()));
    }
    cmd.current_dir(&game).env("BOB_DRIVE_C", slashed(&drive_c));
    for (k, v) in [("BOB_RC_DIR", slashed(&sun.join("SRC"))), ("BOB_PERIOD_GROUND_FILE", slashed(&sun.join("terrain").join("bobluc1.bin")))] {
        if !has(k) {
            cmd.env(k, v);
        }
    }
    let sf = sun.join("soundfonts").join("TimGM6mb.sf2");
    if !has("BOB_SOUNDFONT") && sf.is_file() {
        cmd.env("BOB_SOUNDFONT", slashed(&sf));
    }
    for k in ["BOB_RUN_INIT", "BOB_FRONTEND", "BOB_OLE_DRAW"] {
        if !has(k) {
            cmd.env(k, "1");
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    Ok(())
}

pub fn is_engine_exe(launcher: &Path) -> bool {
    launcher.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) || (cfg!(target_os = "macos") && launcher.file_name().is_some_and(|n| n == "bob"))
}

pub fn find_launcher(sgw_bob_run: Option<&str>, sgw_root: Option<&str>, exe: Option<&Path>) -> Option<PathBuf> {
    if let Some(p) = sgw_bob_run.filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(p));
    }
    if let Some(r) = sgw_root.filter(|r| !r.is_empty()).and_then(|r| launcher_in(Path::new(r))) {
        return Some(r);
    }
    exe?.ancestors().skip(1).find_map(launcher_in)
}

fn env(k: &str) -> Option<String> {
    std::env::var(k).ok()
}

pub fn run(args: &[String]) -> i32 {
    let exe = std::env::current_exe().ok();
    let launcher = find_launcher(env("SGW_BOB_RUN").as_deref(), env("SGW_ROOT").as_deref(), exe.as_deref());
    run_with(launcher, args)
}

pub fn run_with(launcher: Option<PathBuf>, args: &[String]) -> i32 {
    run_with_env(launcher, args, &[], plan_from_env())
}

pub fn merge_env(base: &[(String, String)], extra: &[(String, String)]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = base.to_vec();
    for (k, v) in extra {
        match out.iter_mut().find(|(a, _)| a == k) {
            Some(slot) => slot.1 = v.clone(),
            None => out.push((k.clone(), v.clone())),
        }
    }
    out
}

pub fn run_with_env(launcher: Option<PathBuf>, args: &[String], extra: &[(String, String)], plan: Option<Plan>) -> i32 {
    run_with_env_watch(launcher, args, extra, plan, &Watch::default())
}

#[derive(Default)]
pub struct Watch {
    pids: std::sync::Mutex<Vec<u32>>,
    stop: std::sync::atomic::AtomicBool,
    refusal: std::sync::Arc<std::sync::Mutex<Option<String>>>,
}

pub fn password_refusal_line(line: &str) -> Option<String> {
    let at = line.find("[dplay] ")?;
    let why = line[at + 8..].trim();
    iq_sgwplay::joinauth::is_password_refusal(why).then(|| why.to_string())
}

impl Watch {
    pub fn stop(&self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
        let pids = self.pids.lock().unwrap_or_else(|e| e.into_inner());
        for p in pids.iter() {
            terminate(*p);
        }
    }

    pub fn stopped(&self) -> bool {
        self.stop.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn password_refusal(&self) -> Option<String> {
        self.refusal.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn pids(&self) -> Vec<u32> {
        self.pids.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn started(&self, pid: u32) {
        let mut pids = self.pids.lock().unwrap_or_else(|e| e.into_inner());
        pids.push(pid);
        if self.stopped() {
            terminate(pid);
        }
    }

    fn ended(&self, pid: u32) {
        self.pids.lock().unwrap_or_else(|e| e.into_inner()).retain(|p| *p != pid);
    }
}

fn terminate(pid: u32) {
    #[cfg(unix)]
    {
        let _ = std::process::Command::new("kill").arg("-TERM").arg(pid.to_string()).status();
    }
    #[cfg(not(unix))]
    {
        let _ = std::process::Command::new("taskkill").args(["/PID", &pid.to_string()]).status();
    }
}

fn die_with_this_program(cmd: &mut std::process::Command) {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::process::CommandExt;
        unsafe extern "C" {
            fn prctl(option: i32, ...) -> i32;
        }
        const PR_SET_PDEATHSIG: i32 = 1;
        const SIGTERM: u64 = 15;
        unsafe {
            cmd.pre_exec(|| {
                prctl(PR_SET_PDEATHSIG, SIGTERM);
                Ok(())
            });
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = cmd;
}

fn in_this_programs_job(child: &std::process::Child) {
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use std::sync::OnceLock;
        use windows_sys::Win32::System::JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        };
        static JOB: OnceLock<usize> = OnceLock::new();
        let job = *JOB.get_or_init(|| unsafe {
            let j = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if j.is_null() {
                return 0;
            }
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(j, JobObjectExtendedLimitInformation, &info as *const _ as *const _, std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32);
            j as usize
        });
        if job != 0 {
            let ok = unsafe { AssignProcessToJobObject(job as _, child.as_raw_handle() as _) };
            if ok == 0 {
                eprintln!("sgw bob: the game is not in this program's job (it may outlive the launcher)");
            }
        }
    }
    #[cfg(not(windows))]
    let _ = child;
}

fn signal_of(s: &std::process::ExitStatus) -> i32 {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        s.signal().unwrap_or(0)
    }
    #[cfg(not(unix))]
    {
        let _ = s;
        0
    }
}

pub fn signal_name(sig: i32) -> &'static str {
    match sig {
        4 => " (SIGILL, a crash)",
        6 => " (SIGABRT, an abort)",
        7 => " (SIGBUS, a crash)",
        8 => " (SIGFPE, a crash)",
        9 => " (SIGKILL, killed: out of memory or stopped)",
        11 => " (SIGSEGV, a crash)",
        13 => " (SIGPIPE, a closed pipe)",
        15 => " (SIGTERM, stopped)",
        _ => "",
    }
}

pub fn run_with_env_watch(launcher: Option<PathBuf>, args: &[String], extra: &[(String, String)], plan: Option<Plan>, watch: &Watch) -> i32 {
    let monitors = if plan.as_ref().is_some_and(|p| p.here().len() + p.extra.len() >= 2) { iq_sgwplay::screens::monitors() } else { vec![] };
    let mut setup = match plan.as_ref().map(|p| setup_for_on(p, &monitors)).transpose() {
        Ok(s) => s.unwrap_or_default(),
        Err(e) => {
            eprintln!("sgw bob: {e}");
            return 2;
        }
    };
    let Some(launcher) = launcher else {
        eprintln!("sgw bob: {TITLE} is not installed here (no SUN/bob.AppDir/AppRun or SUN/bob-run.sh; set SGW_ROOT or SGW_BOB_RUN)");
        return 1;
    };
    let own: Vec<(String, String)> = extra.iter().filter(|(k, _)| !k.starts_with("BOB_MP_SIDE_") && !is_copy_screens_key(k)).cloned().collect();
    setup.env = merge_env(&setup.env, &own);
    for (i, g) in setup.guests.iter_mut().enumerate() {
        if let Some(side) = copy_side(extra, i + 2) {
            g.env = merge_env(&g.env, std::slice::from_ref(&side));
        }
        g.env = merge_env(&g.env, &copy_screens(extra, i + 2));
    }
    for n in &setup.notes {
        eprintln!("sgw bob: {n}");
    }
    if env("SGW_BOB_DRYRUN").is_some_and(|v| v == "1") {
        println!("launcher {}", launcher.display());
        for (k, v) in &setup.env {
            println!("env {k}={v}");
        }
        for (i, g) in setup.guests.iter().enumerate() {
            println!("copy {}", i + 2);
            for (k, v) in &g.env {
                println!("env {k}={v}");
            }
        }
        return 0;
    }
    let mut cmd = std::process::Command::new(&launcher);
    cmd.args(args).envs(setup.env.iter().map(|(k, v)| (k, v)));
    engine_env(&mut cmd);
    if is_engine_exe(&launcher) {
        if let Err(e) = windows_engine(&mut cmd, &launcher, &env) {
            eprintln!("sgw bob: {e}");
            return 1;
        }
    }
    cmd.stderr(std::process::Stdio::piped());
    if watch.stopped() {
        return 1;
    }
    die_with_this_program(&mut cmd);
    let mut first = match cmd.spawn() {
        Ok(c) => {
            watch.started(c.id());
            in_this_programs_job(&c);
            c
        }
        Err(e) => {
            eprintln!("sgw bob: cannot start {}: {e}", launcher.display());
            return 1;
        }
    };
    if let Some(err) = first.stderr.take() {
        let (slot, pid) = (watch.refusal.clone(), first.id());
        std::thread::spawn(move || {
            use std::io::{BufRead, Write};
            let mut r = std::io::BufReader::new(err);
            let mut buf = Vec::new();
            while r.read_until(b'\n', &mut buf).is_ok_and(|n| n > 0) {
                let _ = std::io::stderr().write_all(&buf);
                if let Some(why) = password_refusal_line(&String::from_utf8_lossy(&buf)) {
                    let first = slot.lock().unwrap_or_else(|e| e.into_inner()).replace(why).is_none();
                    if first {
                        terminate(pid);
                    }
                }
                buf.clear();
            }
        });
    }
    let mut guests: Vec<std::process::Child> = vec![];
    let farm_root = std::env::temp_dir().join(format!("sgw_bob_{}", std::process::id()));
    if !setup.guests.is_empty() {
        let stagger: u64 = env("SGW_BOB_STAGGER_S").and_then(|v| v.parse().ok()).unwrap_or(20);
        for (i, g) in setup.guests.iter().enumerate() {
            let until = std::time::Instant::now() + std::time::Duration::from_secs(stagger);
            while std::time::Instant::now() < until && !watch.stopped() {
                std::thread::sleep(std::time::Duration::from_millis(250).min(until.saturating_duration_since(std::time::Instant::now())));
            }
            if watch.stopped() {
                break;
            }
            if let Ok(Some(st)) = first.try_wait() {
                eprintln!("sgw bob: the first copy ended ({st}); the other seats are not started");
                break;
            }
            let mut real_c = drive_c_for(&env);
            let mut waited = 0;
            while real_c.is_none() && waited < 600 && !watch.stopped() && matches!(first.try_wait(), Ok(None)) {
                std::thread::sleep(std::time::Duration::from_secs(5));
                waited += 5;
                real_c = drive_c_for(&env);
            }
            let mut c = std::process::Command::new(&launcher);
            c.args(args).envs(g.env.iter().map(|(k, v)| (k, v)));
            engine_env(&mut c);
            if is_engine_exe(&launcher) {
                let _ = windows_engine(&mut c, &launcher, &env);
            }
            let seat_dir = farm_root.join(format!("seat{}", i + 2));
            match real_c.as_deref().map(|r| make_farm(r, &seat_dir.join("drive_c"))) {
                Some(Ok(())) => {
                    c.env("BOB_DRIVE_C", seat_dir.join("drive_c"));
                    if let Some(p) = seat_player_dir(&env, i + 2) {
                        c.env("BOB_PLAYER_DIR", p);
                    }
                }
                other => eprintln!("sgw bob: copy {} shares the first copy's game folder ({})", i + 2, match other {
                    Some(Err(e)) => e.to_string(),
                    _ => "no game data folder found".to_string(),
                }),
            }
            die_with_this_program(&mut c);
            match c.spawn() {
                Ok(ch) => {
                    watch.started(ch.id());
                    in_this_programs_job(&ch);
                    guests.push(ch)
                }
                Err(e) => eprintln!("sgw bob: cannot start copy {}: {e}", i + 2),
            }
        }
    }
    let code = match first.wait() {
        Ok(s) => s.code().unwrap_or_else(|| {
            let sig = signal_of(&s);
            eprintln!("sgw bob: the game was ended by signal {sig}{}", signal_name(sig));
            if sig > 0 { 128 + sig } else { 1 }
        }),
        Err(e) => {
            eprintln!("sgw bob: {e}");
            1
        }
    };
    watch.ended(first.id());
    if watch.password_refusal().is_some() {
        watch.stop();
    }
    for mut g in guests {
        let _ = g.wait();
        watch.ended(g.id());
    }
    let _ = std::fs::remove_dir_all(&farm_root);
    code
}

#[cfg(test)]
mod tests {

    #[cfg(target_os = "linux")]
    #[test]
    fn the_engine_is_told_this_program_owns_its_replay_lab_windows() {
        let me = std::process::id();
        let st = proc_start(me).expect("this process has a start time");
        assert_eq!(lab_owner(), Some(format!("{me} {st}")));
        let mut c = std::process::Command::new("true");
        engine_env(&mut c);
        let got = c.get_envs().find(|(k, _)| *k == LAB_OWNER).and_then(|(_, v)| v).map(|v| v.to_string_lossy().to_string());
        assert_eq!(got, lab_owner());
        assert_eq!(proc_start(u32::MAX - 7), None, "no such process: no start time");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_engine_dies_with_this_program() {
        use std::os::unix::fs::PermissionsExt;
        let d = std::env::temp_dir().join(format!("bob_pdeath_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let (script, out) = (d.join("game.sh"), d.join("sig.txt"));
        std::fs::write(&script, format!("#!/bin/sh\nexec python3 -c 'import ctypes; v = ctypes.c_int(); ctypes.CDLL(None).prctl(2, ctypes.byref(v)); open(\"{}\", \"w\").write(str(v.value))'\n", out.display())).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let code = super::run_with_env_watch(Some(script), &[], &[], None, &super::Watch::default());
        assert_eq!(code, 0);
        assert_eq!(std::fs::read_to_string(&out).unwrap(), "15", "the engine gets SIGTERM when its parent ends");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(unix)]
    #[test]
    fn a_watched_game_lists_its_copy_and_stops() {
        use std::os::unix::fs::PermissionsExt;
        use std::sync::Arc;
        let d = std::env::temp_dir().join(format!("bob_watch_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let script = d.join("game.sh");
        std::fs::write(&script, "#!/bin/sh\nexec sleep 30\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let watch = Arc::new(super::Watch::default());
        let w = watch.clone();
        let t0 = std::time::Instant::now();
        let t = std::thread::spawn(move || super::run_with_env_watch(Some(script), &[], &[], None, &w));
        while watch.pids().is_empty() && t0.elapsed().as_secs() < 5 {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(watch.pids().len(), 1, "the started copy is listed");
        watch.stop();
        let code = t.join().unwrap();
        assert_eq!(code, 128 + 15, "a copy ended by a signal reports 128 + the signal (SUNSTAB-1221; it was 1)");
        assert!(t0.elapsed().as_secs() < 10, "the stop ended it, not its own 30 s");
        assert!(watch.pids().is_empty(), "an ended copy leaves the list");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_joiner_hears_when_no_game_is_hosted() {
        use std::net::UdpSocket;
        use std::time::Duration;
        let host = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = host.local_addr().unwrap().port() as i64;
        let t = std::thread::spawn(move || {
            let mut b = [0u8; 64];
            let (n, from) = host.recv_from(&mut b).unwrap();
            assert_eq!((n, &b[..8]), (16, &[0x50, 0x42, 0x4f, 0x42, 1, 0, 0, 0][..]), "the engine's PROBE");
            let mut offer = [0u8; 16 + 32];
            offer[..4].copy_from_slice(&0x424f_4250u32.to_le_bytes());
            offer[4..8].copy_from_slice(&2u32.to_le_bytes());
            host.send_to(&offer, from).unwrap();
        });
        let p = plan("join", &format!("127.0.0.1:{port}"), 0);
        assert_eq!(join_check(&p, Duration::from_secs(2)), None);
        t.join().unwrap();
        let quiet = UdpSocket::bind("127.0.0.1:0").unwrap();
        let qport = quiet.local_addr().unwrap().port();
        let p = plan("join", &format!("127.0.0.1:{qport}"), 0);
        assert_eq!(join_check(&p, Duration::from_millis(400)).as_deref(), Some(&*format!("No game is hosted at 127.0.0.1:{qport} yet. Is the host's game open?")));
        assert_eq!(join_check(&plan("host", "", 0), Duration::from_millis(400)), None, "only a join asks");
        assert_eq!(join_check(&p, Duration::ZERO), None, "0 skips the check");
    }
    use super::*;

    fn plan(mode: &str, address: &str, port: i64) -> Plan {
        Plan::from_json(&format!(
            r#"{{"game":"bob","mode":"{mode}","seats":[],"address":"{address}","port":{port},"password":"","name":"Ann","extra":[]}}"#
        ))
        .unwrap()
    }

    fn seats_plan(mode: &str, address: &str, port: i64, password: &str, seats: &[(&str, &str)]) -> Plan {
        let ss: Vec<String> = seats
            .iter()
            .enumerate()
            .map(|(i, (dev, name))| format!(r#"{{"index":{i},"kind":"here","device":"{dev}","screen":{i},"name":"{name}"}}"#))
            .collect();
        Plan::from_json(&format!(
            r#"{{"game":"bob","mode":"{mode}","seats":[{}],"address":"{address}","port":{port},"password":"{password}","name":"Ann","extra":[]}}"#,
            ss.join(",")
        ))
        .unwrap()
    }

    fn get<'a>(env: &'a [(String, String)], k: &str) -> Option<&'a str> {
        env.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str())
    }

    #[test]
    fn a_multiplayer_game_choice_is_the_engines_bob_mp_game_both_ways() {
        for g in [MpGame::Quick(24), MpGame::Campaign(3)] {
            assert_eq!(MpGame::parse(&g.env_value()), Some(g));
        }
        assert_eq!(MpGame::Campaign(2).env_value(), "campaign:2");
        assert_eq!(MpGame::parse("campaign:4"), None);
        assert_eq!(MpGame::parse("deathmatch"), None);
        assert_eq!(MpGame::parse("teamplay:3"), None);
        assert_eq!(mp_game_env(MpGame::Quick(28), 1), [kv("BOB_MP_GAME", "quick:28"), kv("BOB_MP_SIDE", "luftwaffe")]);
        for i in 0..34 {
            assert_eq!(MpGame::parse(&format!("quick:{i}")), Some(MpGame::Quick(i)), "{i}");
        }
        assert_eq!((MP_QUICK[0].0, MP_QUICK[1].0, MP_QUICK_DEFAULT), (32, 12, 32));
        assert!(MP_QUICK[0].1 >= 8 && MP_QUICK[0].2 >= 8 && mp_side_rule(MP_QUICK_DEFAULT) == MpSideRule::Any, "41b: eight seats or more a side");
        assert_eq!(mp_quick_places(MP_QUICK_DEFAULT), MP_MAX_PLAYERS);
        assert_eq!((mp_quick_places(12), mp_quick_places(0), mp_quick_places(3), mp_quick_places(28)), (2, 4, 8, 8));
        assert!(MP_QUICK[2..12].iter().all(|q| (23..=33).contains(&q.0)), "the historic battles next");
        for q in MP_QUICK {
            match mp_side_rule(q.0) {
                MpSideRule::Any => assert!(q.1 + q.2 >= 2, "{q:?}"),
                MpSideRule::Opposite => assert_eq!((q.1, q.2), (1, 1)),
                MpSideRule::Same => assert!(q.1 >= 4, "{q:?}: a flight of four on the host's side"),
            }
        }
    }

    #[test]
    fn one_on_one_puts_the_pilots_on_different_sides_and_the_rest_take_any_seat() {
        assert_eq!(mp_side_rule(12), MpSideRule::Opposite);
        assert_eq!(mp_places(12), Some(2));
        assert_eq!((mp_rule_side(12, 0, 0, 0), mp_rule_side(12, 0, 1, 0), mp_rule_side(12, 0, 2, 0)), (Some(0), Some(1), None));
        assert_eq!((mp_rule_side(12, 1, 0, 1), mp_rule_side(12, 1, 1, 1)), (Some(1), Some(0)));
        for i in [0, 1, 7, 11] {
            assert_eq!((mp_side_rule(i), mp_places(i)), (MpSideRule::Same, Some(4)));
            assert_eq!((mp_rule_side(i, 1, 1, 0), mp_rule_side(i, 1, 3, 0), mp_rule_side(i, 1, 4, 0)), (Some(1), Some(1), None));
        }
        assert_eq!((mp_side_rule(3), mp_places(3), mp_rule_side(3, 0, 6, 1)), (MpSideRule::Same, None, Some(0)));
        for i in [13, 28] {
            assert_eq!((mp_side_rule(i), mp_places(i), mp_rule_side(i, 0, 5, 1)), (MpSideRule::Any, None, Some(1)));
        }
    }

    #[test]
    fn extra_settings_win_over_the_plans_and_keep_order() {
        let kv = |a: &[(&str, &str)]| a.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<Vec<_>>();
        let m = merge_env(&kv(&[("A", "1"), ("B", "2")]), &kv(&[("B", "9"), ("C", "3")]));
        assert_eq!(m, kv(&[("A", "1"), ("B", "9"), ("C", "3")]));
        assert_eq!(merge_env(&[], &[]), vec![]);
    }

    #[test]
    fn join_names_the_host_the_role_and_a_non_default_port() {
        let s = setup_for(&plan("join", "192.168.1.5", 0)).unwrap();
        assert_eq!(get(&s.env, "BOB_DPLAY_HOST"), Some("192.168.1.5"));
        assert_eq!(get(&s.env, "BOB_MP_ROLE"), Some("join"));
        assert_eq!(get(&s.env, "BOB_MP_NAME"), Some("Ann"));
        assert_eq!(get(&s.env, "BOB_DPLAY_PORT"), None);
        let s = setup_for(&plan("join", "100.101.102.103:47700", 0)).unwrap();
        assert_eq!(get(&s.env, "BOB_DPLAY_HOST"), Some("100.101.102.103"));
        assert_eq!(get(&s.env, "BOB_DPLAY_PORT"), Some("47700"));
        assert!(setup_for(&plan("join", "", 0)).is_err());
        assert!(setup_for(&plan("join", "h:x", 0)).is_err());
    }

    #[test]
    fn host_creates_the_game_with_the_lobby_name_password_and_port() {
        let s = setup_for(&seats_plan("host", "", 47700, "secret", &[("keyboard", "Bea")])).unwrap();
        assert_eq!(get(&s.env, "BOB_MP_ROLE"), Some("host"));
        assert_eq!(get(&s.env, "BOB_MP_NAME"), Some("Bea"));
        assert_eq!(get(&s.env, "BOB_NET_PASSWORD"), Some("secret"));
        assert_eq!(get(&s.env, "BOB_MP_PASSWORD"), None, "PO 12-14: the game's own clear password is not used");
        assert_eq!(get(&s.env, "BOB_DPLAY_PORT"), Some("47700"));
        assert_eq!(get(&s.env, "BOB_MP_SEATS"), None);
        assert!(s.guests.is_empty());
        let s = setup_for(&plan("host", "", 0)).unwrap();
        assert_eq!(get(&s.env, "BOB_DPLAY_PORT"), None);
        assert_eq!(get(&s.env, "BOB_MP_NAME"), Some("Ann"));
    }

    #[test]
    fn the_engine_is_asked_for_plain_screens_only_unless_they_are_off() {
        let none = |_: &str| None::<String>;
        let off = |k: &str| (k == "BOB_SCREENS").then(|| "0".to_string());
        let c = std::process::Command::new("x");
        assert!(super::screens_required(&none, &c));
        assert!(!super::screens_required(&off, &c), "BOB_SCREENS=0 here");
        let mut c2 = std::process::Command::new("x");
        c2.env("BOB_SCREENS", "0");
        assert!(!super::screens_required(&none, &c2), "BOB_SCREENS=0 on the command");
        assert_eq!(super::NO_SCREENS, 76, "SRC/compat/bob_screens.cpp kExitNoScreens");
    }

    #[test]
    fn each_copy_gets_its_own_plain_screens() {
        let extra = vec![("BOB_SCREENS_SOCK".to_string(), "/r/s.sock".to_string()), ("BOB_SCREENS_SOCK_2".to_string(), "/r/s-2.sock".to_string()), ("BOB_SCREENS_SCREEN_2".to_string(), "1".to_string())];
        assert_eq!(copy_screens(&extra, 2), vec![("BOB_SCREENS_SOCK".to_string(), "/r/s-2.sock".to_string()), ("BOB_SCREENS_SCREEN".to_string(), "1".to_string())]);
        assert!(copy_screens(&extra, 3).is_empty(), "copy 3 has none: never the first copy's");
        assert!(is_copy_screens_key("BOB_SCREENS_SOCK_2") && !is_copy_screens_key("BOB_SCREENS_SOCK") && !is_copy_screens_key("BOB_SCREENS_SOCK_X"));
    }

    #[test]
    fn local_with_one_seat_is_single_player_and_with_several_starts_a_copy_each() {
        assert_eq!(setup_for(&seats_plan("local", "", 0, "", &[("keyboard", "Bea")])).unwrap(), Setup::default());
        let s = setup_for(&seats_plan("local", "", 47701, "", &[("keyboard", "Bea"), ("/dev/input/js1", "Cy"), ("/dev/input/js2", "")])).unwrap();
        assert_eq!(get(&s.env, "BOB_MP_ROLE"), Some("host"));
        assert_eq!(get(&s.env, "BOB_MP_SEATS"), Some("3"));
        let expect = get(&s.env, "BOB_MP_EXPECT").unwrap();
        assert!(expect.starts_with("Cy,") && expect.split(',').count() == 2, "{expect}");
        assert_eq!(get(&s.env, "BOB_JOY"), Some("none"));
        assert_eq!(get(&s.env, "BOB_WINDOW_DISPLAY"), Some("0"));
        assert_eq!(s.guests.len(), 2);
        let g = &s.guests[0].env;
        assert_eq!(get(g, "BOB_MP_ROLE"), Some("join"));
        assert_eq!(get(g, "BOB_DPLAY_HOST"), Some("127.0.0.1"));
        assert_eq!(get(g, "BOB_DPLAY_PORT"), Some("47701"));
        assert_eq!(get(g, "BOB_MP_NAME"), Some("Cy"));
        assert_eq!(get(g, "BOB_JOY"), Some("/dev/input/js1"));
        assert_eq!(get(g, "BOB_WINDOW_DISPLAY"), Some("1"));
        assert_eq!(get(&s.guests[1].env, "BOB_MP_NAME"), Some("Pilot 3"));
        assert_eq!(get(&s.guests[1].env, "BOB_WINDOW_DISPLAY"), Some("2"));
        assert_eq!(get(&s.env, "BOB_LIVE_REPLAYLAB"), None, "the launcher's row decides for the main copy");
        assert_eq!(get(&s.env, "BOB_LIVELAB_AVOID"), Some("1,2"));
        assert!(s.guests.iter().all(|g| get(&g.env, "BOB_LIVE_REPLAYLAB") == Some("0") && get(&g.env, "BOB_LIVELAB_AVOID").is_none()));
        assert_eq!(get(&s.env, "SGW_WINDOW_TILE"), Some("3,0,1"));
        assert_eq!(get(g, "SGW_WINDOW_TILE"), Some("3,0,1"));
        assert_eq!(get(&s.env, "BOB_WINTITLE"), Some("Bea - Combat Flight Sim 1940"));
        assert_eq!(get(g, "BOB_WINTITLE"), Some("Cy - Combat Flight Sim 1940"));
        assert_eq!(get(&s.guests[1].env, "BOB_WINTITLE"), Some("Pilot 3 - Combat Flight Sim 1940"));
        assert!(get(&s.env, "BOB_WINRECT").is_none() && get(g, "BOB_WINRECT").is_none());
    }

    #[test]
    fn two_seats_on_one_monitor_get_framed_windows_side_by_side_with_their_names() {
        let mut p = seats_plan("local", "", 0, "", &[("keyboard", "Ann"), ("/dev/input/js0", "Bob")]);
        for s in p.seats.iter_mut() {
            s.screen = 0;
        }
        let mons = vec![
            Monitor { name: "HDMI-1".into(), w: 1920, h: 1080, x: 0, y: 0, primary: true },
            Monitor { name: "DP-1".into(), w: 2560, h: 1440, x: 1920, y: 0, primary: false },
        ];
        let s = setup_for_on(&p, &mons).unwrap();
        let g = &s.guests[0].env;
        assert_eq!((get(&s.env, "SGW_WINDOW_TILE"), get(g, "SGW_WINDOW_TILE")), (Some("2,0,2"), Some("2,1,2")));
        assert_eq!((get(&s.env, "BOB_WINRECT"), get(g, "BOB_WINRECT")), (Some("0,108,1056,864"), Some("864,108,1056,864")));
        assert_eq!((get(&s.env, "BOB_WINTITLE"), get(g, "BOB_WINTITLE")), (Some("Ann - Combat Flight Sim 1940"), Some("Bob - Combat Flight Sim 1940")));
        p.seats[1].screen = 1;
        let s = setup_for_on(&p, &mons).unwrap();
        assert_eq!((get(&s.env, "BOB_WINRECT"), get(&s.guests[0].env, "BOB_WINRECT")), (Some("432,108,1056,864"), Some("2496,144,1408,1152")));
        let one = setup_for_on(&seats_plan("local", "", 0, "", &[("keyboard", "Ann")]), &mons).unwrap();
        assert!(get(&one.env, "BOB_WINRECT").is_none() && get(&one.env, "SGW_WINDOW_TILE").is_none() && get(&one.env, "BOB_WINTITLE").is_none());
        assert_eq!(seat_rect(&mons, 5, Tile::pair(0)), None);
    }

    #[test]
    fn at_most_four_copies_and_other_games_and_modes_are_refused() {
        let five = [("keyboard", "a"), ("/dev/input/js0", "b"), ("/dev/input/js1", "c"), ("/dev/input/js2", "d"), ("/dev/input/js3", "e")];
        let s = setup_for(&seats_plan("local", "", 0, "", &five)).unwrap();
        assert_eq!(s.guests.len(), 3);
        assert_eq!(s.notes.len(), 1);
        let mut p = plan("host", "", 0);
        p.game = "poker".into();
        assert!(setup_for(&p).is_err());
        assert!(setup_for(&plan("watch", "", 0)).is_err());
    }

    #[test]
    fn drive_c_is_found_as_the_launchers_find_it() {
        let t = std::env::temp_dir().join(format!("bob_drive_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        let home = t.join("home");
        let vars = |pairs: Vec<(&'static str, String)>| move |k: &str| pairs.iter().find(|(a, _)| *a == k).map(|(_, v)| v.clone());
        let h = home.to_string_lossy().to_string();
        assert_eq!(drive_c_for(&vars(vec![("BOB_DRIVE_C", "/x/drive_c".into()), ("HOME", h.clone())])), Some(PathBuf::from("/x/drive_c")));
        assert_eq!(drive_c_for(&vars(vec![("HOME", h.clone())])), None);
        std::fs::create_dir_all(home.join("sgl/TUE/BattleOfBritain/WP/drive_c")).unwrap();
        assert_eq!(drive_c_for(&vars(vec![("HOME", h.clone())])), Some(home.join("sgl/TUE/BattleOfBritain/WP/drive_c")));
        let inst = home.join(".local/share/sgw/bob");
        std::fs::create_dir_all(inst.join("drive_c")).unwrap();
        assert_eq!(drive_c_for(&vars(vec![("HOME", h.clone())])), Some(home.join("sgl/TUE/BattleOfBritain/WP/drive_c")));
        std::fs::write(inst.join(".installed"), "").unwrap();
        assert_eq!(drive_c_for(&vars(vec![("HOME", h.clone())])), Some(inst.join("drive_c")));
        let sg = t.join("sgwhome");
        std::fs::create_dir_all(sg.join("bob")).unwrap();
        std::fs::write(sg.join("bob/.installed"), "").unwrap();
        assert_eq!(drive_c_for(&vars(vec![("HOME", h.clone()), ("SGW_HOME", sg.to_string_lossy().into())])), Some(sg.join("bob/drive_c")));
        assert_eq!(seat_player_dir(&vars(vec![("HOME", h.clone())]), 2), Some(home.join("sgw/Flight Sim/Battle of Britain/seat2")));
        assert_eq!(seat_player_dir(&vars(vec![("BOB_PLAYER_DIR", "/p".into()), ("HOME", h)]), 3), Some(PathBuf::from("/p/seat3")));
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn farm_links_game_files_and_copies_what_the_game_writes() {
        let t = std::env::temp_dir().join(format!("bob_farm_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        let game = t.join("real/Program Files/Rowan Software/Battle Of Britain");
        std::fs::create_dir_all(game.join("SAVEGAME")).unwrap();
        std::fs::write(game.join("SAVEGAME/a.sav"), "x").unwrap();
        std::fs::write(game.join("data.bin"), "d").unwrap();
        std::fs::write(game.join("acmi_current.txt"), "t").unwrap();
        std::fs::create_dir_all(t.join("real/windows")).unwrap();
        make_farm(&t.join("real"), &t.join("farm")).unwrap();
        let fg = t.join("farm/Program Files/Rowan Software/Battle Of Britain");
        assert!(std::fs::symlink_metadata(fg.join("data.bin")).unwrap().file_type().is_symlink());
        assert!(!std::fs::symlink_metadata(fg.join("SAVEGAME")).unwrap().file_type().is_symlink());
        assert_eq!(std::fs::read_to_string(fg.join("SAVEGAME/a.sav")).unwrap(), "x");
        assert!(!fg.join("acmi_current.txt").exists());
        assert!(std::fs::symlink_metadata(t.join("farm/windows")).unwrap().file_type().is_symlink());
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn launcher_search_order() {
        let t = std::env::temp_dir().join(format!("bob_launch_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(t.join("SUN/bob.AppDir")).unwrap();
        std::fs::create_dir_all(t.join("rust/target/release")).unwrap();
        std::fs::write(t.join("SUN/bob-run.sh"), "").unwrap();
        let exe = t.join("rust/target/release/sgw");
        assert_eq!(find_launcher(None, None, Some(&exe)), Some(t.join("SUN/bob-run.sh")));
        std::fs::write(t.join("SUN/bob.AppDir/AppRun"), "").unwrap();
        assert_eq!(find_launcher(None, None, Some(&exe)), Some(t.join("SUN/bob.AppDir/AppRun")));
        assert_eq!(find_launcher(None, Some(t.to_str().unwrap()), None), Some(t.join("SUN/bob.AppDir/AppRun")));
        assert_eq!(find_launcher(Some("/x/run"), Some(t.to_str().unwrap()), Some(&exe)), Some(PathBuf::from("/x/run")));
        assert_eq!(find_launcher(None, Some("/nonexistent"), None), None);
        let _ = std::fs::remove_dir_all(&t);
    }
}
