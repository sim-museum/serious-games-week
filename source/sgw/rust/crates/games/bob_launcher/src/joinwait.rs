// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub const BACKOFF: [Duration; 4] = [Duration::from_secs(1), Duration::from_secs(2), Duration::from_secs(5), Duration::from_secs(10)];
pub const LIMIT: Duration = Duration::from_secs(600);

#[derive(Debug)]
pub struct Shared {
    pub started: Instant,
    pub heard: AtomicBool,
}

impl Shared {
    pub fn new(now: Instant) -> Shared {
        Shared { started: now, heard: AtomicBool::new(false) }
    }
    pub fn host_heard(&self) {
        self.heard.store(true, Ordering::Relaxed);
    }
}

#[derive(Debug)]
pub struct JoinWait {
    since: Instant,
    limit: Duration,
    tries: usize,
    said: Option<String>,
}

impl JoinWait {
    pub fn new(now: Instant, limit: Duration) -> JoinWait {
        JoinWait { since: now, limit, tries: 0, said: None }
    }
    pub fn next_pause(&mut self) -> Duration {
        let d = BACKOFF[self.tries.min(BACKOFF.len() - 1)];
        self.tries += 1;
        d
    }
    pub fn heard(&mut self, now: Instant) {
        self.since = now;
    }
    pub fn expired(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.since) >= self.limit
    }
    pub fn line(&mut self, state: &str) -> Option<String> {
        if self.said.as_deref() == Some(state) {
            return None;
        }
        self.said = Some(state.to_string());
        Some(format!("{state} Asking again (1 s, 2 s, 5 s, then every 10 s) until the host's Ready Room opens; at most {}.", minutes(self.limit)))
    }
}

pub fn minutes(d: Duration) -> String {
    let s = d.as_secs();
    if s >= 60 {
        let m = (s + 30) / 60;
        format!("{m} minute{}", if m == 1 { "" } else { "s" })
    } else {
        format!("{s} second{}", if s == 1 { "" } else { "s" })
    }
}

pub fn waiting_text(addr: &str, waited: Duration) -> String {
    let s = waited.as_secs();
    format!("Waiting for the host to open the Ready Room at {addr}\u{2026} {}:{:02}. Cancel stops waiting.", s / 60, s % 60)
}

pub fn failure(host: &str, port: i64, waited: Duration) -> String {
    let why = iq_lobby::unreachable(host, "");
    let check = format!("{} {host}", iq_lobby::addhere::NETCHECK_HINT);
    let why = if why.contains(&check) { why } else { format!("{why} {check}") };
    format!("No game opened at {host}:{port} in {}. {why}", minutes(waited))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_line_per_state_and_the_pauses_grow() {
        let t0 = Instant::now();
        let mut w = JoinWait::new(t0, LIMIT);
        let msg = "No game is hosted at 192.168.1.207:47624 yet. Is the host's game open?";
        let mut lines = vec![];
        let mut pauses = vec![];
        for _ in 0..300 {
            lines.extend(w.line(msg));
            pauses.push(w.next_pause().as_secs());
        }
        assert_eq!(lines.len(), 1, "one line for 300 tries of the same state: {lines:?}");
        assert!(lines[0].starts_with(msg) && lines[0].contains("at most 10 minutes"), "{}", lines[0]);
        assert_eq!(&pauses[..6], &[1, 2, 5, 10, 10, 10]);
        assert!(w.line("The host refused the join.").is_some());
        assert!(w.line("The host refused the join.").is_none());
        assert!(w.line(msg).is_some());
    }

    #[test]
    fn the_limit_counts_from_the_last_sign_of_the_host() {
        let t0 = Instant::now();
        let mut w = JoinWait::new(t0, Duration::from_secs(600));
        assert!(!w.expired(t0 + Duration::from_secs(599)));
        w.heard(t0 + Duration::from_secs(500));
        assert!(!w.expired(t0 + Duration::from_secs(1000)), "heard at 500 s: 600 s more");
        assert!(w.expired(t0 + Duration::from_secs(1100)));
    }

    #[test]
    fn words_on_screen_and_at_the_end() {
        assert_eq!(waiting_text("192.168.1.207:47624", Duration::from_secs(62)), "Waiting for the host to open the Ready Room at 192.168.1.207:47624\u{2026} 1:02. Cancel stops waiting.");
        let lan = failure("192.168.1.207", 47624, LIMIT);
        assert!(lan.starts_with("No game opened at 192.168.1.207:47624 in 10 minutes.") && lan.contains("on the local network") && lan.contains("sgw netcheck 192.168.1.207"), "{lan}");
        let ts = failure("100.101.102.103", 47624, LIMIT);
        assert!(ts.contains("over Tailscale") && ts.contains("sgw netcheck 100.101.102.103"), "{ts}");
        let here = failure("127.0.0.1", 47624, Duration::from_secs(45));
        assert!(here.contains("in 45 seconds") && here.contains("sgw netcheck 127.0.0.1"), "{here}");
    }
}
