// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }

fn racer(data: &Path, tmp: &Path, seat: usize, args: &[&str], hold: &str, linger: &str) -> std::process::Child {
    Command::new(env!("CARGO_BIN_EXE_racer"))
        .args(["--smoke", "--drive", "auto", "--seat-names", "Ann,Bob"]).args(args).arg("--data").arg(data).arg("--seat-dir").arg(tmp.join(format!("seat{seat}")))
        .env_clear().env("PATH", std::env::var("PATH").unwrap_or_default()).env("SGW_OFF", "1").env("RACER_NET_SMOKE_HOLD", hold).env("RACER_NET_SMOKE_LINGER", linger)
        .env("RACER_GAME_DIR", tmp.join("game")).env("RACER_CAL_DIR", tmp.join("cal")).env("JM_NET_PASSWORD", "replaynet-test").env("RACER_SMOKE_REPLAY", "1")
        .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("racer")
}

fn walk(d: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(d).into_iter().flatten().flatten() { let p = e.path(); if p.is_dir() { out.extend(walk(&p)); } else { out.push(p); } }
    out
}

fn focus_log(err: &str) -> Vec<(usize, usize, f64, f64, f64, f64)> {
    err.lines().filter_map(|l| {
        let l = l.strip_prefix("rv_focus: ")?;
        let num = |k: &str| -> Option<&str> { Some(l.split(k).nth(1)?.split_whitespace().next()?) };
        let pair = |k: &str| -> Option<(f64, f64)> { let s = l.split(k).nth(1)?; let s = s.trim_start().strip_prefix('(')?; let (a, b) = s.split_once(')')?.0.split_once(',')?; Some((a.trim().parse().ok()?, b.trim().parse().ok()?)) };
        let (c, r) = (pair(" cam ")?, pair(" root ")?);
        Some((num(" focus ")?.parse().ok()?, num(" slot ")?.parse().ok()?, c.0, c.1, r.0, r.1))
    }).collect()
}

#[test]
fn a_network_race_replay_draws_the_other_human_on_every_camera_before_and_after_it_left() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    if !data.exists() { eprintln!("network replay proof SKIPPED: no game data root (RACER_DATA)"); return; }
    let tmp = std::env::temp_dir().join(format!("racer_replaynet_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let port = { let s = std::net::UdpSocket::bind("127.0.0.1:0").unwrap(); s.local_addr().unwrap().port() }.saturating_sub(16).max(20000);
    let (ps, ja) = (port.to_string(), format!("127.0.0.1:{port}"));
    let host = racer(&data, &tmp, 0, &["--host", &ps, "--name", "Ann", "--track", "watglen", "--set", "55", "--car", "55s0", "--laps", "3", "--ai", "7"], "4", "12");
    let join = racer(&data, &tmp, 1, &["--join", &ja, "--name", "Bob", "--track", "watglen", "--set", "55", "--car", "55s5", "--laps", "3", "--ai", "7"], "2", "0");
    let (h, j) = (host.wait_with_output().unwrap(), join.wait_with_output().unwrap());
    let hs = String::from_utf8_lossy(&h.stdout).into_owned();
    let all = format!("HOST\n{hs}\n{}\nJOINER\n{}", String::from_utf8_lossy(&h.stderr).lines().rev().take(12).collect::<Vec<_>>().join("\n"), String::from_utf8_lossy(&j.stdout));
    assert!(h.status.success() && hs.contains("smoke ok") && j.status.success(), "{all}");
    let path = walk(&tmp.join("seat0")).into_iter().find(|p| p.extension().is_some_and(|e| e == "jrt")).unwrap_or_else(|| panic!("no host replay\n{all}"));
    let jrt = racer_game::replay::Jrt::read(&path).unwrap();
    let bob = jrt.ncar - 1;
    assert_eq!((jrt.ncar, jrt.cars[bob].as_str()), (9, "55s5"), "{:?}", jrt.cars);
    let l = jrt.net_layout().expect("the header's \"net\"");
    assert_eq!(l.others, [(2, Some(5))]);
    let raw = std::fs::read(&path).unwrap();
    let nl = raw.iter().position(|b| *b == b'\n').unwrap();
    let h: serde_json::Value = serde_json::from_slice(&raw[..nl]).unwrap();
    let nt = h["tele_player"].as_array().unwrap().len() + h["tele_ai"].as_array().unwrap().len() * (jrt.ncar - 1);
    let per = 1 + 4 * jrt.ncar + nt;
    let y_of = |f: usize| f32::from_le_bytes(raw[nl + 1 + 4 * (f * per + 1 + 4 * bob + 1)..][..4].try_into().unwrap());
    let present: Vec<bool> = (0..jrt.nframes()).map(|f| y_of(f) > -1000.0).collect();
    let (first, last) = (present.iter().position(|p| *p).expect("Bob on the track"), present.iter().rposition(|p| *p).unwrap());
    assert!(last + 10 < jrt.nframes(), "Bob is away for 10 frames or more at the end of the host's recording: last seen frame {last} of {}", jrt.nframes());
    let t_on = jrt.t[(first + last) / 2];
    let t_gone = jrt.t[last + (jrt.nframes() - 1 - last) / 2];
    let t_end = jrt.t[jrt.nframes() - 2];
    let on_xz = { let p = jrt.pose_at(t_on, bob); (p[0], p[2]) };
    let gone_xz = { let p = jrt.pose[last * jrt.ncar + bob]; (p[0], p[2]) };
    let keep = std::env::var("SATREPLAY_SHOTS").ok().map(PathBuf::from);
    let bin = std::env::var("RACER_BIN").unwrap_or_else(|_| env!("CARGO_BIN_EXE_racer").to_string());
    let shots = |tag: &str, env: &[(&str, &str)]| -> String {
        let out = tmp.join(format!("shots_{tag}"));
        let list: String = [("on", t_on), ("gone", t_gone), ("end", t_end)].iter()
            .flat_map(|(n, t)| [format!("{t}:1:{tag}_{n}_chase"), format!("{t}:0:{tag}_{n}_cockpit"), format!("{t}:tv:{tag}_{n}_tv")]).collect::<Vec<_>>().join(";");
        let r = Command::new(&bin).args(["--data", data.to_str().unwrap(), "--replay", path.to_str().unwrap(), "--size", "1280x720", "--shots", &list, "--out", out.to_str().unwrap()])
            .env("SIM_RACING_DIR", tmp.join("none")).env("RACER_REPLAY_FOCUS", bob.to_string()).env("RV_FOCUS_LOG", "1").envs(env.iter().copied()).output().expect("run racer");
        let err = String::from_utf8_lossy(&r.stderr).into_owned();
        assert!(r.status.success(), "racer --replay ({tag}): {:?}\n{}", r.status.code(), err.lines().filter(|l| !l.starts_with("rv_focus")).rev().take(15).collect::<Vec<_>>().join("\n"));
        for n in ["on", "gone", "end"] { for v in ["chase", "cockpit", "tv"] { let p = out.join(format!("{tag}_{n}_{v}.png")); assert!(p.is_file(), "{}", p.display());
            if let Some(k) = &keep { let _ = std::fs::create_dir_all(k); std::fs::copy(&p, k.join(p.file_name().unwrap())).unwrap(); } } }
        err
    };
    for (tag, env) in [("instant", vec![("RACER_REPLAY_NETVIEW", "1")]), ("viewer", vec![])] {
        let log = focus_log(&shots(tag, &env));
        let on: Vec<_> = log.iter().filter(|e| e.0 >= 1).collect();
        assert!(on.len() > 30, "{tag}: the view followed Bob ({} log lines)", log.len());
        for e in &on {
            assert!(e.1 >= 1, "{tag}: the followed car has a body of its own (slot {}), not yours: {e:?}", e.1);
            assert!((e.2 - e.4).hypot(e.3 - e.5) < 0.5, "{tag}: Bob's body stands where the camera looks: {e:?}");
        }
        let at = |xz: (f64, f64)| on.iter().any(|e| (e.4 - xz.0).hypot(e.5 - xz.1) < 1.0);
        assert!(at(on_xz) && at(gone_xz), "{tag}: Bob drawn where he raced {on_xz:?} and where he was last seen {gone_xz:?}");
    }
    let log = focus_log(&shots("before", &[("RACER_REPLAY_NETVIEW", "bug"), ("RACER_REPLAY_NOFILL", "1")]));
    assert!(log.iter().filter(|e| e.0 >= 1).all(|e| e.1 == 0), "before the fix the followed car had no body");
    let _ = std::fs::remove_dir_all(&tmp);
}
