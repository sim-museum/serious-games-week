// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};

pub fn player_dir(get: &dyn Fn(&str) -> Option<String>) -> String {
    if let Some(p) = get("BOB_PLAYER_DIR").filter(|v| !v.is_empty()) {
        return p;
    }
    let home = get("HOME").filter(|v| !v.is_empty()).unwrap_or_else(|| ".".into());
    format!("{home}/sgw/Flight Sim/Battle of Britain")
}

fn fnv1a64(s: &str) -> u64 {
    let mut h: u64 = 14695981039346656037;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(1099511628211);
    }
    h
}

pub fn record_path(get: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    let h = fnv1a64(&player_dir(get));
    let rt = get("XDG_RUNTIME_DIR").filter(|v| !v.is_empty());
    #[cfg(windows)]
    let rt = rt.or_else(|| get("TEMP").filter(|v| !v.is_empty())).or_else(|| get("TMP").filter(|v| !v.is_empty()));
    match rt {
        Some(rt) => PathBuf::from(format!("{rt}/sgw-bob-replaylab-{h:016x}.pid")),
        None => PathBuf::from(format!("/tmp/sgw-bob-replaylab-{}-{h:016x}.pid", uid())),
    }
}

fn uid() -> u32 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata("/proc/self").map(|m| m.uid()).unwrap_or(0)
    }
    #[cfg(not(unix))]
    {
        0
    }
}

pub fn start_time(pid: u32) -> Option<u64> {
    bob::proc_start(pid)
}

pub fn record(get: &dyn Fn(&str) -> Option<String>, pid: u32) {
    let Some(st) = start_time(pid) else { return };
    let _ = std::fs::write(record_path(get), format!("{pid} {st}\n"));
}

pub fn close_previous(get: &dyn Fn(&str) -> Option<String>) -> Option<u32> {
    let path = record_path(get);
    let text = std::fs::read_to_string(&path).ok()?;
    let _ = std::fs::remove_file(&path);
    let mut it = text.split_whitespace();
    let pid: u32 = it.next()?.parse().ok()?;
    let st: u64 = it.next()?.parse().ok()?;
    if pid <= 1 || pid == std::process::id() || start_time(pid) != Some(st) {
        return None;
    }
    #[cfg(unix)]
    {
        let _ = std::process::Command::new("kill").arg("-TERM").arg(pid.to_string()).status();
    }
    #[cfg(windows)]
    {
        let mut c = std::process::Command::new("taskkill");
        c.args(["/PID", &pid.to_string()]).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        iq_common::platform::hide_console(&mut c);
        let _ = c.status();
    }
    eprintln!("bob_launcher: ONE-WINDOW-1: the earlier Replay Lab window (pid {pid}) is closed");
    Some(pid)
}

pub fn spawn(get: &dyn Fn(&str) -> Option<String>, program: &Path, args: &[String], env: &[(String, String)]) -> std::io::Result<u32> {
    if !program.is_file() {
        return Err(std::io::Error::new(std::io::ErrorKind::NotFound, "no such program"));
    }
    close_previous(get);
    let (out, err) = iq_common::logs::detached_output("replaylab");
    let mut cmd = std::process::Command::new(program);
    cmd.args(args).envs(env.iter().cloned()).stdout(out).stderr(err);
    if let Some(o) = bob::lab_owner() {
        cmd.env(bob::LAB_OWNER, o);
    }
    iq_common::platform::hide_console(&mut cmd);
    let mut child = cmd.spawn()?;
    let pid = child.id();
    record(get, pid);
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(pid)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn gone(pid: u32) -> bool {
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_secs(5) {
            if start_time(pid).is_none() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        false
    }

    #[test]
    fn a_new_window_closes_the_last_one_of_the_same_player_only() {
        let rt = std::env::temp_dir().join(format!("bobl_labwin_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&rt);
        std::fs::create_dir_all(&rt).unwrap();
        let r = rt.to_string_lossy().to_string();
        let one = { let r = r.clone(); move |k: &str| match k { "XDG_RUNTIME_DIR" => Some(r.clone()), "BOB_PLAYER_DIR" => Some("/p/one".into()), _ => None } };
        let two = { let r = r.clone(); move |k: &str| match k { "XDG_RUNTIME_DIR" => Some(r.clone()), "BOB_PLAYER_DIR" => Some("/p/one/seat2".into()), _ => None } };
        assert_ne!(record_path(&one), record_path(&two), "one record per player folder");
        assert_eq!(player_dir(&|k| (k == "HOME").then(|| "/h".to_string())), "/h/sgw/Flight Sim/Battle of Britain");
        assert_eq!(fnv1a64(""), 0xcbf29ce484222325);
        assert_eq!(fnv1a64("a"), 0xaf63dc4c8601ec8c);
        let sleep = Path::new("/bin/sleep");
        let a = spawn(&one, sleep, &["30".into()], &[]).unwrap();
        let b = spawn(&two, sleep, &["30".into()], &[]).unwrap();
        let c = spawn(&one, sleep, &["30".into()], &[]).unwrap();
        assert!(gone(a), "the first player's earlier window closed");
        assert!(start_time(b).is_some(), "the other player's window stays");
        assert!(start_time(c).is_some());
        std::fs::write(record_path(&two), format!("{b} 1\n")).unwrap();
        assert_eq!(close_previous(&two), None);
        assert!(start_time(b).is_some());
        assert!(spawn(&one, Path::new("/nonexistent/replaylab-live"), &[], &[]).is_err());
        assert!(start_time(c).is_some());
        for p in [b, c] {
            let _ = std::process::Command::new("kill").arg(p.to_string()).status();
        }
        let _ = std::fs::remove_dir_all(&rt);
    }
}
