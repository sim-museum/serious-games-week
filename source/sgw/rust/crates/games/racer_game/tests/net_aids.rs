// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }

fn racer(data: &Path, tmp: &Path, seat: usize, args: &[&str], hold: &str, linger: &str, env: &[(&str, &str)]) -> std::process::Child {
    Command::new(env!("CARGO_BIN_EXE_racer"))
        .args(["--smoke", "--drive", "auto", "--seat-names", "Ann,Bob"]).args(args).arg("--data").arg(data).arg("--seat-dir").arg(tmp.join(format!("seat{seat}")))
        .env_clear().env("PATH", std::env::var("PATH").unwrap_or_default()).env("HOME", tmp.join(format!("home{seat}"))).env("SGW_OFF", "1").env("SGW_LLM", "none")
        .env("RACER_NET_SMOKE_HOLD", hold).env("RACER_NET_SMOKE_LINGER", linger)
        .env("RACER_GAME_DIR", tmp.join("game")).env("RACER_CAL_DIR", tmp.join("cal")).env("JM_NET_PASSWORD", "aids-test")
        .envs(env.iter().copied()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("racer")
}

fn line<'a>(so: &'a str, pre: &str) -> &'a str { so.lines().find(|l| l.starts_with(pre)).unwrap_or("") }

fn pair(tag: &str, host_args: &[&str], host_env: &[(&str, &str)], join_env: &[(&str, &str)]) -> Option<(String, String, String)> {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    if !data.exists() { eprintln!("network aids proof SKIPPED: no game data root (RACER_DATA)"); return None; }
    let tmp = std::env::temp_dir().join(format!("racer_netaids_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let port = { let s = std::net::UdpSocket::bind("127.0.0.1:0").unwrap(); s.local_addr().unwrap().port() }.saturating_sub(24).max(20000);
    let ps = port.to_string();
    let ja = format!("127.0.0.1:{port}");
    let mut ha = vec!["--host", &ps, "--name", "Ann", "--track", "zandvort", "--set", "55", "--car", "55s0", "--laps", "3", "--ai", "1"];
    ha.extend_from_slice(host_args);
    let host = racer(&data, &tmp, 0, &ha, "6", "4", host_env);
    let join = racer(&data, &tmp, 1, &["--join", &ja, "--name", "Bob", "--set", "55", "--car", "55s5"], "3", "7", join_env);
    let (h, j) = (host.wait_with_output().unwrap(), join.wait_with_output().unwrap());
    let (hs, js) = (String::from_utf8_lossy(&h.stdout).into_owned(), String::from_utf8_lossy(&j.stdout).into_owned());
    let (he, je) = (String::from_utf8_lossy(&h.stderr).into_owned(), String::from_utf8_lossy(&j.stderr).into_owned());
    let all = format!("HOST\n{hs}\n{}\nJOINER\n{js}\n{}", he.lines().rev().take(10).collect::<Vec<_>>().join("\n"), je.lines().rev().take(10).collect::<Vec<_>>().join("\n"));
    assert!(h.status.success() && hs.contains("smoke ok") && j.status.success() && js.contains("smoke ok"), "{all}");
    let _ = std::fs::remove_dir_all(&tmp);
    Some((hs, js, all))
}

#[test]
fn each_sees_the_others_aids_and_the_report_says_who_used_which_and_when() {
    let Some((hs, js, all)) = pair("on", &[], &[("RACER_RECOVER_AT", "1.5")], &[("RACER_GEARS_TOGGLE_AT", "2")]) else { return };
    let hn = line(&hs, "net aids now:");
    assert!(hn.contains("Bob: AI driver") && !hn.contains("Bob: automatic gears"), "{hn}\n{all}");
    assert!(hs.lines().any(|l| l.starts_with("net aids: ") && l.contains("Bob: automatic gears, AI driver")), "the gears were on before: {all}");
    let jn = line(&js, "net aids now:");
    assert!(jn.contains("Ann: automatic gears, AI driver"), "{jn}\n{all}");
    assert!(!hn.contains("not told") && !jn.contains("not told"), "{all}");
    assert!(hs.lines().any(|l| l.starts_with("net aids report: net_aids\tBob: automatic gears in ") && l.contains("seconds")), "{all}");
    assert!(hs.lines().any(|l| l.starts_with("net aids report: net_aids_when\tBob had automatic gears on from ") && l.contains(", 0:0") && !l.ends_with("to the end")), "{all}");
    assert!(!js.contains("Ann: not told"), "no \"not told\" while the host's first aids are on their way: {all}");
    assert!(js.lines().any(|l| l.starts_with("net aids report: net_aids_when\tAnn had put back on the road (Shift+R) on from ")), "{all}");
    assert!(!hs.contains("net_aids_rule"), "{all}");
}

#[test]
fn the_hosts_rule_turns_the_joiners_aids_off_and_an_aid_kept_is_against_it() {
    let Some((hs, js, all)) = pair("rule", &["--aids-off"], &[], &[]) else { return };
    assert!(js.contains("the host's aids rule: aids off for everyone"), "{all}");
    let jn = line(&js, "net aids now:");
    assert!(jn.starts_with("net aids now: Host: aids off for everyone"), "{jn}\n{all}");
    let hn = line(&hs, "net aids now:");
    assert_eq!(hn, "net aids now: Host: aids off for everyone | Bob: against the host's rule: AI driver", "{all}");
    assert!(hs.contains("net aids report: net_aids_rule\taids off for everyone (the host's rule)"), "{all}");
    assert!(hs.contains("The host turned aids off for everyone at "), "{all}");
}

#[test]
fn an_older_copy_that_tells_nothing_is_not_told_and_breaks_the_rule() {
    let Some((hs, js, all)) = pair("old", &["--aids-off"], &[], &[("RACER_AIDS_SILENT", "1")]) else { return };
    let hn = line(&hs, "net aids now:");
    assert_eq!(hn, "net aids now: Host: aids off for everyone | Bob: against the host's rule: not told (an older version)", "{all}");
    assert!(!js.contains("the host's aids rule"), "an older copy reads no aids: {all}");
    assert!(hs.contains("Bob's computer did not tell its aids from "), "{all}");
}
