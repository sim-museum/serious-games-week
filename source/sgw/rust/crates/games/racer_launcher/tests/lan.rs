// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_sgwplay::seats::{Plan, Seat};
use racer_launcher::launch::LaunchSpec;
use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn home() -> PathBuf { iq_common::test_support::home_before_scratch() }

fn own_lan_address() -> Option<String> {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?;
    let a = s.local_addr().ok()?.ip();
    (!a.is_loopback() && !a.is_unspecified()).then(|| a.to_string())
}

struct Bed { data: PathBuf, racer: PathBuf, tmp: PathBuf }

fn bed(tag: &str) -> Option<Bed> {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    let racer = std::env::current_exe().ok()?.ancestors().map(|a| a.join("racer")).find(|p| p.is_file()).unwrap_or_default();
    if !data.exists() || !racer.exists() { eprintln!("LAN proof SKIPPED: no game data root or no built racer ({})", racer.display()); return None; }
    let tmp = std::env::temp_dir().join(format!("racer_lan_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    Some(Bed { data, racer, tmp })
}

fn build_data() -> PathBuf { std::env::var("RACER_BUILD_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/racer")) }

fn free_port() -> u16 { let s = std::net::UdpSocket::bind("127.0.0.1:0").unwrap(); s.local_addr().unwrap().port().saturating_sub(16).max(20000) }

fn plan_json(mode: &str, here: &[&str], net: &[&str], address: &str, port: i64, password: &str) -> String {
    let mut seats = vec![];
    for (i, n) in here.iter().enumerate() { let mut s = Seat::with(i as i64, "here", "keyboard", i as i64); s.name = n.to_string(); s.colour = iq_sgwplay::seats::PLAYER_COLOURS[i].0.into(); seats.push(s); }
    for (i, n) in net.iter().enumerate() { let mut s = Seat::with((here.len() + i) as i64, "net", "", 0); s.name = n.to_string(); seats.push(s); }
    let mut p = Plan::new("racer", mode, seats);
    p.address = address.into(); p.port = port; p.password = password.into(); p.name = here.first().unwrap_or(&"").to_string(); p.colour = "orange".into();
    p.to_json()
}

fn specs(b: &Bed, who: &str, raw: &str) -> Vec<LaunchSpec> {
    let dir = b.tmp.join(who);
    let env: BTreeMap<String, String> = [("SGW_ROOT", "/nonexistent-sgw-root".to_string()), ("RACER_DATA", b.data.display().to_string()),
        ("SGW_RACER_BIN", b.racer.display().to_string()), ("RACER_GAME_DIR", dir.join("game").display().to_string()),
        ("SIM_RACING_DIR", dir.join("files").display().to_string()), ("RACER_BUILD_DATA", build_data().display().to_string()),
        ("HOME", dir.display().to_string()), ("PATH", std::env::var("PATH").unwrap_or_default())].into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.laps = 1; d.ai = 1; d.mode = 0; d.telemetry = false;
    d.apply_plan(raw);
    d.launch_engine_seats(&w, &env, Path::new("."), None).unwrap()
}

fn run(b: &Bed, s: &LaunchSpec, k: usize) -> std::process::Child {
    let mut c = Command::new(&s.program);
    c.args(&s.args).args(["--smoke", "--drive", "auto"]).env_clear().env("PATH", std::env::var("PATH").unwrap_or_default()).env("SGW_OFF", "1")
        .env("RACER_CAL_DIR", b.tmp.join(format!("cal{k}")));
    for (key, v) in &s.env { if key != "PATH" && key != "HOME" { c.env(key, v); } }
    c.current_dir(&b.tmp).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("racer")
}

fn outputs_within(kids: Vec<std::process::Child>) -> Vec<std::process::Output> {
    let limit = std::env::var("RACER_LAN_TIMEOUT_S").ok().and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(60.0);
    let since = std::time::Instant::now();
    fn drain<R: std::io::Read + Send + 'static>(p: Option<R>) -> std::thread::JoinHandle<Vec<u8>> {
        std::thread::spawn(move || { let mut b = Vec::new(); if let Some(mut p) = p { let _ = p.read_to_end(&mut b); } b })
    }
    let mut kids: Vec<(std::process::Child, std::thread::JoinHandle<Vec<u8>>, std::thread::JoinHandle<Vec<u8>>)> =
        kids.into_iter().map(|mut k| { let (o, e) = (drain(k.stdout.take()), drain(k.stderr.take())); (k, o, e) }).collect();
    let mut status: Vec<Option<std::process::ExitStatus>> = vec![None; kids.len()];
    while status.iter().any(Option::is_none) && since.elapsed().as_secs_f64() <= limit {
        for (i, k) in kids.iter_mut().enumerate() { if status[i].is_none() { status[i] = k.0.try_wait().expect("the game's state"); } }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let late: Vec<usize> = (0..kids.len()).filter(|i| status[*i].is_none()).collect();
    for k in kids.iter_mut() { let _ = k.0.kill(); }
    let outs: Vec<(Option<std::process::ExitStatus>, Vec<u8>, Vec<u8>)> = kids.into_iter().zip(status).map(|((mut k, o, e), st)| { let st = st.or_else(|| k.wait().ok()); (st, o.join().unwrap_or_default(), e.join().unwrap_or_default()) }).collect();
    if !late.is_empty() {
        let words: Vec<String> = outs.iter().enumerate().map(|(i, o)| format!("game {i} ({}): {}", if late.contains(&i) { "killed".to_string() } else { format!("ended, {:?}", o.0.and_then(|s| s.code())) },
            String::from_utf8_lossy(&o.2).lines().rev().take(6).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n"))).collect();
        panic!("game(s) {late:?} did not end within {limit:.0} s (no display? a network that never connected? RACER_LAN_TIMEOUT_S for a slow machine); the games' last words:\n{}", words.join("\n---\n"));
    }
    outs.into_iter().map(|(st, stdout, stderr)| std::process::Output { status: st.unwrap(), stdout, stderr }).collect()
}

fn check(kids: Vec<(&str, std::process::Child)>, need_peers: usize) {
    if let Err(e) = try_check(kids, need_peers) { panic!("{e}") }
}

fn try_check(kids: Vec<(&str, std::process::Child)>, need_peers: usize) -> Result<(), String> {
    let mut bad = vec![];
    let who: Vec<&str> = kids.iter().map(|k| k.0).collect();
    let outs = outputs_within(kids.into_iter().map(|k| k.1).collect());
    for (who, o) in who.into_iter().zip(outs) {
        let (so, se) = (String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        let peers: usize = so.lines().find_map(|l| l.strip_prefix("net peers ")).and_then(|n| n.trim().parse().ok()).unwrap_or(0);
        if !(o.status.success() && so.contains("smoke ok")) || peers < need_peers {
            bad.push(format!("{who}: peers {peers}\n{}\n{}", so.lines().filter(|l| l.contains("net") || l.contains("smoke")).collect::<Vec<_>>().join("\n"), se.lines().rev().take(6).collect::<Vec<_>>().join("\n")));
        }
    }
    if bad.is_empty() { Ok(()) } else { Err(bad.join("\n---\n")) }
}

fn opt<'a>(a: &'a [String], k: &str) -> Option<&'a str> { a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).map(|s| s.as_str()) }

#[test]
fn a_lobby_host_and_a_lobby_joiner_connect_by_every_local_address() {
    unsafe { iq_common::test_support::scratch_home_once("racer_lan") };
    let mut addrs = vec!["127.0.0.1".to_string()];
    addrs.extend(own_lan_address());
    for addr in addrs {
        let Some(b) = bed("ab") else { return };
        let port = free_port();
        let host = specs(&b, "host", &plan_json("host", &["Ann"], &["Bob"], "", port as i64, "tulip"));
        let join = specs(&b, "join", &plan_json("join", &["Bob"], &[], &format!("{addr}:{port}"), 0, "tulip"));
        assert_eq!((host.len(), join.len()), (1, 1));
        assert_eq!(opt(&host[0].args, "--host"), Some(port.to_string().as_str()), "{:?}", host[0].args);
        assert_eq!(opt(&join[0].args, "--join"), Some(format!("{addr}:{port}").as_str()), "{:?}", join[0].args);
        assert_eq!(opt(&host[0].args, "--seat-names"), Some("Ann,Bob"));
        assert!(!host[0].args.iter().chain(&join[0].args).any(|a| a.contains("tulip")), "the password stays off the command line");
        assert_eq!(join[0].env.get("JM_NET_PASSWORD").map(|s| s.as_str()), Some("tulip"));
        let h = run(&b, &host[0], 0);
        let j = run(&b, &join[0], 1);
        check(vec![("host", h), ("joiner", j)], 1);
        let _ = std::fs::remove_dir_all(&b.tmp);
    }
}

#[test]
fn two_local_seats_join_a_remote_host() {
    unsafe { iq_common::test_support::scratch_home_once("racer_lan") };
    let Some(b) = bed("c") else { return };
    let addr = own_lan_address().unwrap_or("127.0.0.1".into());
    let port = free_port();
    let host = specs(&b, "host", &plan_json("host", &["Ann"], &["Bob", "Cy"], "", port as i64, "tulip"));
    let mut p = Plan::from_json(&plan_json("join", &["Bob"], &[], &format!("{addr}:{port}"), 0, "tulip")).unwrap();
    let mut e = Seat::with(1, "here", "keyboard", 1); e.name = "Cy".into(); e.colour = "sky".into();
    p.extra.push(e);
    let join = specs(&b, "join", &p.to_json());
    assert_eq!(join.len(), 2, "{join:?}");
    for s in &join { assert_eq!(opt(&s.args, "--join"), Some(format!("{addr}:{port}").as_str()), "{:?}", s.args); }
    let kids = vec![("host", run(&b, &host[0], 0)), ("seat0", run(&b, &join[0], 1)), ("seat1", run(&b, &join[1], 2))];
    check(kids, 1);
    let _ = std::fs::remove_dir_all(&b.tmp);
}

fn specs_saved(b: &Bed, who: &str, raw: &str, track: usize, laps: i64, race: bool) -> Vec<LaunchSpec> {
    let dir = b.tmp.join(who);
    let env: BTreeMap<String, String> = [("SGW_ROOT", "/nonexistent-sgw-root".to_string()), ("RACER_DATA", b.data.display().to_string()),
        ("SGW_RACER_BIN", b.racer.display().to_string()), ("RACER_GAME_DIR", dir.join("game").display().to_string()),
        ("SIM_RACING_DIR", dir.join("files").display().to_string()), ("RACER_BUILD_DATA", build_data().display().to_string()),
        ("HOME", dir.display().to_string()), ("PATH", std::env::var("PATH").unwrap_or_default())].into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    let w = World::default();
    let mut st = Store::default();
    st.set("session/track", track);
    st.set("session/laps", laps);
    st.set("session/mode", if race { 1 } else { 0 });
    let mut d = Drive::load(st, &w);
    d.ai = 1; d.telemetry = false;
    d.apply_plan(raw);
    d.launch_engine_seats(&w, &env, Path::new("."), None).unwrap()
}

fn session_of(o: &std::process::Output) -> (String, String) {
    let (so, se) = (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned());
    let line = se.lines().find(|l| l.starts_with("racer: session for ")).unwrap_or("").to_string();
    (line.split(" , built").next().unwrap_or("").to_string(), format!("{so}\n{se}"))
}

#[test]
fn the_joiner_races_the_hosts_track_whatever_it_saved() {
    unsafe { iq_common::test_support::scratch_home_once("racer_lan") };
    let Some(b) = bed("auth") else { return };
    let port = free_port();
    let host = specs_saved(&b, "host", &plan_json("host", &["Ann"], &["Bob", "Cy"], "", port as i64, "tulip"), 3, 2, true);
    let mut p = Plan::from_json(&plan_json("join", &["Bob"], &[], &format!("127.0.0.1:{port}"), 0, "tulip")).unwrap();
    let mut e = Seat::with(1, "here", "keyboard", 1); e.name = "Cy".into(); e.colour = "sky".into();
    p.extra.push(e);
    let join = specs_saved(&b, "join", &p.to_json(), 2, 5, false);
    assert_eq!(opt(&host[0].args, "--track"), Some("watglen"));
    assert_eq!(opt(&join[0].args, "--track"), Some("nurburg"), "the joiner's own command line still names its saved track: the game must take the host's");
    let h = run(&b, &host[0], 0);
    let j0 = run(&b, &join[0], 1);
    let j1 = run(&b, &join[1], 2);
    let outs = outputs_within(vec![h, j0, j1]);
    let (hs, ho) = session_of(&outs[0]);
    assert!(hs.starts_with("racer: session for watglen:") && hs.contains("2 laps race"), "host: {hs}\n{ho}");
    for (who, o) in [("joiner", &outs[1]), ("joiner's second player", &outs[2])] {
        let (js, jo) = session_of(o);
        assert!(jo.contains("net host race: --track watglen"), "{who} did not get the host's race\n{jo}");
        assert_eq!(js.split(" AI cars").skip(1).collect::<String>(), hs.split(" AI cars").skip(1).collect::<String>(), "{who}: {js}\nhost: {hs}\n{jo}");
        assert!(js.starts_with("racer: session for watglen:"), "{who}: {js}");
    }
    let _ = std::fs::remove_dir_all(&b.tmp);
}

#[test]
fn every_computer_draws_each_human_in_the_colour_the_host_gave() {
    unsafe { iq_common::test_support::scratch_home_once("racer_lan") };
    let Some(b) = bed("colour") else { return };
    let port = free_port();
    let host = specs(&b, "host", &plan_json("host", &["Ann"], &["Bob", "Cy"], "", port as i64, "tulip"));
    let mut p = Plan::from_json(&plan_json("join", &["Bob"], &[], &format!("127.0.0.1:{port}"), 0, "tulip")).unwrap();
    let mut e = Seat::with(1, "here", "keyboard", 1); e.name = "Cy".into(); e.colour = "violet".into();
    p.extra.push(e);
    let join = specs(&b, "join", &p.to_json());
    assert_eq!(opt(&host[0].args, "--colour"), Some("orange"));
    assert_eq!(opt(&join[0].args, "--colour"), Some("orange"), "Bob chose the host's colour");
    assert_eq!(opt(&join[1].args, "--colour"), Some("violet"));
    let run_l = |s: &LaunchSpec, k: usize| { let mut s = s.clone(); s.env.insert("RACER_NET_SMOKE_LINGER".into(), "3".into()); run(&b, &s, k) };
    let kids = vec![("host", run_l(&host[0], 0)), ("Bob", run_l(&join[0], 1)), ("Cy", run_l(&join[1], 2))];
    let mut people = vec![];
    let who: Vec<&str> = kids.iter().map(|k| k.0).collect();
    let outs = outputs_within(kids.into_iter().map(|k| k.1).collect());
    for (who, o) in who.into_iter().zip(outs) {
        let so = String::from_utf8_lossy(&o.stdout).into_owned();
        let line = so.lines().find_map(|l| l.strip_prefix("net people: ")).unwrap_or("").to_string();
        let mut got: Vec<String> = line.split(' ').filter_map(|e| e.split_once('=').map(|x| x.1.to_string())).collect();
        got.sort();
        assert_eq!(got, ["Ann/orange", "Bob/red", "Cy/violet"], "{who}: {line}\n{}", so.lines().filter(|l| l.contains("net")).collect::<Vec<_>>().join("\n"));
        people.push((who, line));
    }
    assert!(people.iter().all(|p| p.1 == people[0].1), "every computer the same car ids, names and colours: {people:?}");
    let _ = std::fs::remove_dir_all(&b.tmp);
}

#[test]
fn tailscale_addresses_and_names_reach_the_racer_unchanged() {
    unsafe { iq_common::test_support::scratch_home_once("racer_lan") };
    let Some(b) = bed("ts") else { return };
    for (typed, want) in [("100.101.102.103", "100.101.102.103:47700"), ("100.101.102.103:47711", "100.101.102.103:47711"), ("pc-name.tail1234.ts.net", "pc-name.tail1234.ts.net:47700"), ("pc-name.tail1234.ts.net:47711", "pc-name.tail1234.ts.net:47711"), ("  192.168.1.5:47700 ", "192.168.1.5:47700")] {
        let s = specs(&b, "ts", &plan_json("join", &["Bob"], &[], typed, 0, ""));
        assert_eq!(opt(&s[0].args, "--join"), Some(want), "{typed}: {:?}", s[0].args);
    }
    let _ = std::fs::remove_dir_all(&b.tmp);
}
