// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::net::{IpAddr, SocketAddr, ToSocketAddrs, UdpSocket};

pub const DEV: &str = "dev";
pub const TEST_RELEASE_ENV: &str = "SGW_TEST_RELEASE";
pub const TEST_REMOTE_ENV: &str = "SGW_TEST_REMOTE";

pub fn built() -> &'static str {
    match option_env!("SGW_RELEASE").map(str::trim) {
        Some(s) if !s.is_empty() => s,
        _ => DEV,
    }
}

pub fn version() -> String {
    match std::env::var(TEST_RELEASE_ENV) {
        Ok(v) if !v.trim().is_empty() => v.trim().chars().take(64).collect(),
        _ => built().to_string(),
    }
}

pub fn is_dev(v: &str) -> bool {
    v.trim().is_empty() || v.trim() == DEV
}

pub fn line_for(v: &str) -> String {
    if is_dev(v) { "Developer build (no release date)".to_string() } else { format!("Release {}", v.trim()) }
}

pub fn line() -> String {
    line_for(&version())
}

fn shown(v: &str) -> String {
    let v = v.trim();
    if v.is_empty() {
        "no release (an older copy that does not say)".to_string()
    } else if v == DEV {
        "a developer build (dev)".to_string()
    } else {
        format!("release {v}")
    }
}

pub fn mismatch(ours: &str, theirs: &str) -> String {
    format!(
        "Different Serious Games Week releases: this computer has {}, the other computer has {}. All players need the same release.",
        shown(ours),
        shown(theirs)
    )
}

fn test_remote() -> bool {
    std::env::var(TEST_REMOTE_ENV).is_ok_and(|v| !v.trim().is_empty() && v.trim() != "0")
}

pub fn same_pc(ip: IpAddr) -> bool {
    if test_remote() {
        return false;
    }
    let ip = ip.to_canonical();
    ip.is_loopback() || ip.is_unspecified() || UdpSocket::bind(SocketAddr::new(ip, 0)).is_ok()
}

pub fn same_pc_host(host: &str) -> bool {
    let h = host.trim().trim_start_matches('[');
    let h = h.split(']').next().unwrap_or(h);
    if let Ok(ip) = h.parse::<IpAddr>() {
        return same_pc(ip);
    }
    let name = match h.rsplit_once(':') {
        Some((n, p)) if p.chars().all(|c| c.is_ascii_digit()) => n,
        _ => h,
    };
    match (name, 0u16).to_socket_addrs() {
        Ok(it) => {
            let v: Vec<SocketAddr> = it.collect();
            !v.is_empty() && v.iter().all(|a| same_pc(a.ip()))
        }
        Err(_) => false,
    }
}

pub fn check(ours: &str, theirs: Option<&str>, peer: Option<IpAddr>) -> Result<(), String> {
    if peer.is_some_and(same_pc) {
        return Ok(());
    }
    let (o, t) = (ours.trim(), theirs.unwrap_or("").trim());
    if !t.is_empty() && o == t {
        Ok(())
    } else {
        Err(mismatch(o, t))
    }
}

pub fn check_host(ours: &str, theirs: Option<&str>, host: &str) -> Result<(), String> {
    if same_pc_host(host) {
        return Ok(());
    }
    check(ours, theirs, None)
}

pub fn is_mismatch(text: &str) -> bool {
    text.contains("Different Serious Games Week releases")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[test]
    fn releases_match_only_themselves() {
        let far = Some(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 7)));
        assert!(check("261214-1530", Some("261214-1530"), far).is_ok());
        assert!(check("dev", Some("dev"), far).is_ok(), "two developer builds play together");
        let e = check("dev", Some("261214-1530"), far).unwrap_err();
        assert_eq!(e, "Different Serious Games Week releases: this computer has a developer build (dev), the other computer has release 261214-1530. All players need the same release.");
        let e = check("261214-1530", None, far).unwrap_err();
        assert!(e.contains("release 261214-1530") && e.contains("no release (an older copy"), "{e}");
        assert!(check("261214-1530", Some(""), far).is_err(), "an empty release is none");
        assert!(check("261214-1530", Some("261214-1531"), far).is_err());
        assert!(is_mismatch(&e));
    }

    #[test]
    fn one_computer_is_not_checked() {
        if test_remote() {
            return;
        }
        assert!(same_pc(IpAddr::V4(Ipv4Addr::LOCALHOST)));
        assert!(same_pc("::ffff:127.0.0.1".parse().unwrap()));
        assert!(!same_pc(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 7))), "a documentation address is never this computer");
        assert!(check("dev", Some("261214-1530"), Some(IpAddr::V4(Ipv4Addr::LOCALHOST))).is_ok());
        assert!(same_pc_host("127.0.0.1:47810") && same_pc_host("localhost") && same_pc_host("[::1]:5"));
        assert!(!same_pc_host("192.0.2.7"));
        assert!(check_host("dev", None, "127.0.0.1").is_ok() && check_host("dev", None, "192.0.2.7:9").is_err());
    }

    #[test]
    fn lines() {
        assert_eq!(line_for("261214-1530"), "Release 261214-1530");
        assert_eq!(line_for("dev"), "Developer build (no release date)");
        assert!(!built().is_empty());
    }
}
