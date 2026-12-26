// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_view::live::WorldSource;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }

fn racer(data: &Path, tmp: &Path, seat: usize, args: &[&str], hold: &str, linger: &str) -> std::process::Child { racer_env(data, tmp, seat, args, hold, linger, &[]) }

fn racer_env(data: &Path, tmp: &Path, seat: usize, args: &[&str], hold: &str, linger: &str, env: &[(&str, &str)]) -> std::process::Child {
    Command::new(env!("CARGO_BIN_EXE_racer"))
        .args(["--smoke", "--drive", "auto", "--seat-names", "Ann,Bob"]).args(args).arg("--data").arg(data).arg("--seat-dir").arg(tmp.join(format!("seat{seat}")))
        .env_clear().env("PATH", std::env::var("PATH").unwrap_or_default()).env("SGW_OFF", "1").env("RACER_NET_SMOKE_HOLD", hold).env("RACER_NET_SMOKE_LINGER", linger)
        .env("RACER_GAME_DIR", tmp.join("game")).env("RACER_CAL_DIR", tmp.join("cal")).env("JM_NET_PASSWORD", "netrace-test")
        .envs(env.iter().copied()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("racer")
}

fn line<'a>(so: &'a str, pre: &str) -> &'a str { so.lines().find(|l| l.starts_with(pre)).unwrap_or("") }

#[test]
fn the_joiner_races_the_hosts_race_with_the_hosts_field_and_each_sees_the_other_as_its_own_car() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    if !data.exists() { eprintln!("network race proof SKIPPED: no game data root (RACER_DATA)"); return; }
    let tmp = std::env::temp_dir().join(format!("racer_netrace_{}_a", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let port = { let s = std::net::UdpSocket::bind("127.0.0.1:0").unwrap(); s.local_addr().unwrap().port() }.saturating_sub(16).max(20000);
    let ps = port.to_string();
    let ja = format!("127.0.0.1:{port}");
    let rec = [("RACER_SMOKE_REPLAY", "1")];
    let host = racer_env(&data, &tmp, 0, &["--host", &ps, "--name", "Ann", "--track", "zandvort", "--set", "55", "--car", "55s0", "--laps", "3", "--ai", "7", "--ai-pct", "60"], "6", "4", &rec);
    let join = racer_env(&data, &tmp, 1, &["--join", &ja, "--name", "Bob", "--track", "watglen", "--set", "55", "--car", "55s5", "--laps", "1", "--ai", "2", "--wet", "4"], "3", "7", &rec);
    let (h, j) = (host.wait_with_output().unwrap(), join.wait_with_output().unwrap());
    let (hs, js) = (String::from_utf8_lossy(&h.stdout).into_owned(), String::from_utf8_lossy(&j.stdout).into_owned());
    let (he, je) = (String::from_utf8_lossy(&h.stderr).into_owned(), String::from_utf8_lossy(&j.stderr).into_owned());
    let all = format!("HOST\n{hs}\n{}\nJOINER\n{js}\n{}", he.lines().rev().take(12).collect::<Vec<_>>().join("\n"), je.lines().rev().take(12).collect::<Vec<_>>().join("\n"));
    assert!(h.status.success() && hs.contains("smoke ok") && j.status.success() && js.contains("smoke ok"), "{all}");
    let hr = line(&js, "net host race:");
    for want in ["--track zandvort", "--laps 3", "--ai 7", "--set 55", "--field-car 55s0", "--field-skip 55s5", "--ai-pct 60", "--host-name Ann", "--humans 2", "--your-car 55s5"] { assert!(hr.contains(want), "{want} in {hr}\n{all}"); }
    assert!(!hr.contains("--wet"), "{all}");
    assert!(je.contains("racer: session for zandvort: 7 AI cars") && je.contains("3 laps race"), "{all}");
    let (hf, jf) = (line(&hs, "net race:"), line(&js, "net race:"));
    assert_eq!(line(&hs, "net joiners' cars:"), "net joiners' cars: 55s5", "{all}");
    assert_eq!(line(&js, "net your car:"), "net your car: 55s5", "{all}");
    assert!(!line(&js, "hud note:").contains("Your car was taken"), "{all}");
    assert!(hf.starts_with("net race: laps 3 ai 7 field 1,2,3,4,6,7,8"), "{all}");
    assert_eq!(hf, jf, "{all}");
    assert_eq!(line(&hs, "net field names:"), line(&js, "net field names:"), "{all}");
    assert_eq!(line(&js, "net host field cars heard"), "net host field cars heard 7", "{all}");
    let hd = line(&hs, "net drawn car 2 ");
    assert!(hd.starts_with("net drawn car 2 type 5 ") && hd.contains("shown [5]") && hd.ends_with("name Bob"), "{all}");
    let jd = line(&js, "net drawn car 1 ");
    assert!(jd.starts_with("net drawn car 1 type 0 ") && jd.contains("shown [0]") && jd.ends_with("name Ann"), "{all}");
    let replay = |seat: usize| -> (racer_game::replay::Jrt, String) {
        let dir = tmp.join(format!("seat{seat}"));
        let f = walk(&dir).into_iter().find(|p| p.extension().is_some_and(|e| e == "jrt")).unwrap_or_else(|| panic!("no replay in {}\n{all}", dir.display()));
        let raw = std::fs::read(&f).unwrap();
        let head = String::from_utf8_lossy(&raw[..raw.iter().position(|b| *b == b'\n').unwrap()]).into_owned();
        (racer_game::replay::Jrt::read(&f).unwrap(), head)
    };
    let _turn = racer_data::names::test_switch();
    racer_data::names::force_mode(Some(racer_data::names::Names::Fictional));
    let ((hj, hh), (jj, jh)) = (replay(0), replay(1));
    racer_data::names::force_mode(Some(racer_data::names::Names::Off));
    let (off, _) = replay(0);
    racer_data::names::force_mode(None);
    assert_eq!(off.names[8], "Driver 8", "{:?}", off.names);
    assert!(off.names[1..8].iter().all(|n| n.starts_with("Driver ")), "{:?}", off.names);
    assert!(hh.contains("\"Bob\"]") && jh.contains("\"Ann\"]") && hh.contains("\"names_fictional\":true"), "{hh}\n{jh}");
    for (j, me, other, name) in [(&hj, "55s0", "55s5", "Bob"), (&jj, "55s5", "55s0", "Ann")] {
        assert_eq!(j.ncar, 9, "{:?}\n{all}", j.names);
        assert_eq!(j.cars.len(), 9, "{:?}", j.cars);
        assert_eq!((j.cars[0].as_str(), j.cars[8].as_str()), (me, other), "{:?}", j.cars);
        assert_eq!(j.cars[1..8], ["55s1", "55s2", "55s3", "55s4", "55s6", "55s7", "55s8"], "{:?}", j.cars);
        assert_eq!(j.names[8], name, "{:?}", j.names);
        assert!((0..j.nframes()).any(|f| j.pose[f * j.ncar + 8][1] > -1000.0), "the other human is on the track in some frame");
        let (my, their) = if me == "55s0" { (1u8, 2u8) } else { (2, 1) };
        let n = j.net.as_ref().unwrap_or_else(|| panic!("no \"net\" in the header"));
        assert_eq!((n.me, n.ids.as_slice(), n.humans, n.set, n.nai), (my, &[their][..], 2, 9, 7), "{n:?}");
        let l = j.net_layout().expect("a layout");
        assert_eq!(l.others, [(their, racer_view::netcars::set_index(other, true))]);
        assert!((0..j.nframes()).all(|f| j.pose[f * j.ncar + 8][1] > -1000.0), "the other human stands on the track in every frame");
        let mut src = racer_game::replay::JrtSource::new(j.clone()).with_layout(l.clone());
        let body = racer_session::session::net_variant_pose(7, 9, their, racer_view::netcars::set_index(other, true).unwrap());
        for f in [0, j.nframes() / 2, j.nframes() - 1] {
            src.t = j.t[f];
            let p = src.step(&racer_view::input::PlayerInput::default()).poses[body].clone();
            let r = j.pose_at(src.t, 8);
            assert!((p.x - r[0]).abs() < 1e-6 && (p.z - r[2]).abs() < 1e-6 && p.y > -1000.0, "frame {f}: drawn {p:?} recorded {r:?}");
        }
    }
    assert_eq!(hj.names[1..8], jj.names[1..8]);
    let _ = std::fs::remove_dir_all(&tmp);
}

fn walk(d: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(d).into_iter().flatten().flatten() { let p = e.path(); if p.is_dir() { out.extend(walk(&p)); } else { out.push(p); } }
    out
}

#[test]
fn a_joiner_waits_for_a_late_host_and_never_races_its_own_settings() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    if !data.exists() { eprintln!("network race proof SKIPPED: no game data root (RACER_DATA)"); return; }
    let tmp = std::env::temp_dir().join(format!("racer_netrace_{}_b", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let port = { let s = std::net::UdpSocket::bind("127.0.0.1:0").unwrap(); s.local_addr().unwrap().port() }.saturating_sub(40).max(20000);
    let ps = port.to_string();
    let ja = format!("127.0.0.1:{port}");
    let join = racer_env(&data, &tmp, 1, &["--join", &ja, "--name", "Bob", "--track", "watglen", "--set", "55", "--car", "55s0", "--laps", "1", "--ai", "2"], "3", "7", &[("RACER_NET_SETTINGS_WAIT", "3")]);
    std::thread::sleep(std::time::Duration::from_secs(8));
    let host = racer(&data, &tmp, 0, &["--host", &ps, "--name", "Ann", "--track", "zandvort", "--set", "55", "--car", "55s0", "--laps", "2", "--ai", "7"], "6", "4");
    let (h, j) = (host.wait_with_output().unwrap(), join.wait_with_output().unwrap());
    let (hs, js) = (String::from_utf8_lossy(&h.stdout).into_owned(), String::from_utf8_lossy(&j.stdout).into_owned());
    let (he, je) = (String::from_utf8_lossy(&h.stderr).into_owned(), String::from_utf8_lossy(&j.stderr).into_owned());
    let all = format!("HOST\n{hs}\n{}\nJOINER\n{js}\n{}", he.lines().rev().take(12).collect::<Vec<_>>().join("\n"), je.lines().rev().take(12).collect::<Vec<_>>().join("\n"));
    assert!(h.status.success() && hs.contains("smoke ok") && j.status.success() && js.contains("smoke ok"), "{all}");
    assert!(je.contains("has not answered in 3 s: still waiting"), "{all}");
    assert!(!je.contains("own race settings are used"), "{all}");
    let hr = line(&js, "net host race:");
    for want in ["--track zandvort", "--laps 2", "--ai 7", "--field-skip 55s1", "--your-car 55s1"] { assert!(hr.contains(want), "{want} in {hr}\n{all}"); }
    assert!(je.contains("racer: session for zandvort: 7 AI cars") && je.contains("2 laps race"), "{all}");
    assert!(je.contains("another driver of this race has the 55s0: you drive the 55s1"), "{all}");
    let name = racer_launcher::carset55::cars55(&data).and_then(|c| c.into_iter().find(|(_, k)| k == "55s1").map(|c| c.0)).unwrap_or_else(|| "Gordini T16".into());
    assert_eq!(line(&js, "hud note:"), format!("hud note: Your car was taken: you drive the {name} in this race."), "{all}");
    let (hf, jf) = (line(&hs, "net race:"), line(&js, "net race:"));
    assert!(hf.starts_with("net race: laps 2 ai 7 field 2,3,4,5,6,7,8"), "{all}");
    assert_eq!(hf, jf, "{all}");
    assert_eq!(line(&hs, "net field names:"), line(&js, "net field names:"), "{all}");
    let hd = line(&hs, "net drawn car 2 ");
    assert!(hd.starts_with("net drawn car 2 type 1 ") && hd.ends_with("name Bob"), "{all}");
    let _ = std::fs::remove_dir_all(&tmp);
}
