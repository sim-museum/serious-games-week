// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use argon2::{Algorithm, Argon2, Params, Version};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub const MEMORY_KIB: u32 = 19 * 1024;
pub const PASSES: u32 = 2;
pub const LANES: u32 = 1;
pub const TAG: &str = "sgw-auth1";

pub const NEEDS: &str = "This game has a password: type the password the host gave you and join again.";
pub const WRONG: &str = "Wrong password: ask the host for it and try again.";
pub const MAX_LEN: usize = 64;

pub fn wait_text(secs: u64) -> String {
    format!("Too many wrong passwords from this computer: try again in {secs} second{}.", if secs == 1 { "" } else { "s" })
}

pub fn is_password_refusal(text: &str) -> bool {
    text == NEEDS || text == WRONG || text.starts_with("Too many wrong passwords")
}

pub fn clean(password: &str) -> String {
    password.trim().chars().take(MAX_LEN).collect()
}

type HmacSha256 = Hmac<Sha256>;

fn random<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::getrandom(&mut b).expect("the operating system's random numbers");
    b
}

pub fn random_bytes<const N: usize>() -> [u8; N] {
    random::<N>()
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok()).collect()
}

fn derive(password: &str, salt: &[u8], m: u32, t: u32, p: u32) -> Result<[u8; 32], String> {
    let params = Params::new(m, t, p, Some(32)).map_err(|e| format!("password work: {e}"))?;
    let mut key = [0u8; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params).hash_password_into(clean(password).as_bytes(), salt, &mut key).map_err(|e| format!("password work: {e}"))?;
    Ok(key)
}

fn proof(key: &[u8; 32], game: &str, nonce: &[u8]) -> HmacSha256 {
    let mut mac = <HmacSha256 as Mac>::new_from_slice(key).expect("HMAC takes any key length");
    mac.update(b"sgw-join-v1\0");
    mac.update(game.as_bytes());
    mac.update(b"\0");
    mac.update(nonce);
    mac
}

#[derive(Clone)]
pub struct HostLock {
    salt: [u8; 16],
    key: Option<[u8; 32]>,
    game: String,
}

impl std::fmt::Debug for HostLock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HostLock({}, {})", self.game, if self.key.is_some() { "locked" } else { "open" })
    }
}

impl HostLock {
    pub fn new(game: &str, password: &str) -> HostLock {
        let salt = random::<16>();
        let pw = clean(password);
        let key = if pw.is_empty() { None } else { Some(derive(&pw, &salt, MEMORY_KIB, PASSES, LANES).expect("the fixed Argon2 parameters are valid")) };
        HostLock { salt, key, game: game.to_string() }
    }

    pub fn locked(&self) -> bool {
        self.key.is_some()
    }

    fn challenge(&self) -> (String, Option<[u8; 16]>) {
        if self.key.is_none() {
            return (String::new(), None);
        }
        let nonce = random::<16>();
        (format!("{TAG} {} {} {MEMORY_KIB} {PASSES} {LANES}", hex(&self.salt), hex(&nonce)), Some(nonce))
    }

    fn verify(&self, nonce: &[u8; 16], answer: &str) -> bool {
        let (Some(key), Some(got)) = (self.key.as_ref(), unhex(answer.trim())) else { return false };
        proof(key, &self.game, nonce).verify_slice(&got).is_ok()
    }
}

pub fn answer(game: &str, password: &str, challenge: &str) -> Result<String, String> {
    let challenge = challenge.trim();
    if challenge.is_empty() || clean(password).is_empty() {
        return Ok(String::new());
    }
    let w: Vec<&str> = challenge.split_whitespace().collect();
    if w.len() != 6 || w[0] != TAG {
        return Err("The host asked for the password in a way this release does not know.".into());
    }
    let (salt, nonce) = (unhex(w[1]).ok_or("bad salt")?, unhex(w[2]).ok_or("bad nonce")?);
    let num = |s: &str| s.parse::<u32>().map_err(|_| "bad number".to_string());
    let (m, t, p) = (num(w[3])?, num(w[4])?, num(w[5])?);
    if !(8 * 1024..=64 * 1024).contains(&m) || !(1..=4).contains(&t) || !(1..=4).contains(&p) || !(8..=64).contains(&salt.len()) || nonce.len() != 16 {
        return Err("The host asked for the password in a way this release does not accept.".into());
    }
    let key = derive(password, &salt, m, t, p)?;
    Ok(hex(&proof(&key, game, &nonce).finalize().into_bytes()))
}

#[derive(Debug, Default)]
pub struct Limiter {
    peers: HashMap<String, (u32, Instant)>,
    recent: Vec<Instant>,
}

impl Limiter {
    pub const MAX_WAIT: Duration = Duration::from_secs(60);
    pub const GLOBAL: usize = 20;

    fn wait_for(fails: u32) -> Duration {
        Duration::from_secs(1u64 << fails.saturating_sub(1).min(6)).min(Self::MAX_WAIT)
    }

    pub fn may_try(&mut self, peer: &str, now: Instant) -> Result<(), String> {
        self.recent.retain(|t| now.saturating_duration_since(*t) < Duration::from_secs(60));
        let mut until = None;
        if let Some((fails, at)) = self.peers.get(peer) {
            let free = *at + Self::wait_for(*fails);
            if now < free {
                until = Some(free);
            }
        }
        if self.recent.len() >= Self::GLOBAL {
            let free = self.recent[0] + Duration::from_secs(60);
            until = Some(until.map_or(free, |u: Instant| u.max(free)));
        }
        match until {
            Some(u) => Err(wait_text(u.saturating_duration_since(now).as_secs_f64().ceil().max(1.0) as u64)),
            None => Ok(()),
        }
    }

    pub fn failed(&mut self, peer: &str, now: Instant) {
        let e = self.peers.entry(peer.to_string()).or_insert((0, now));
        e.0 = e.0.saturating_add(1);
        e.1 = now;
        self.recent.push(now);
        if self.peers.len() > 256 {
            self.peers.retain(|_, (_, at)| now.saturating_duration_since(*at) < Self::MAX_WAIT);
        }
    }

    pub fn succeeded(&mut self, peer: &str) {
        self.peers.remove(peer);
    }
}

#[derive(Debug)]
pub struct Gate {
    lock: HostLock,
    open: HashMap<String, [u8; 16]>,
    pub limiter: Limiter,
}

pub fn peer_ip(addr: &str) -> String {
    let a = addr.trim();
    if let Some(r) = a.strip_prefix('[') {
        return r.split(']').next().unwrap_or(r).to_string();
    }
    match a.rsplit_once(':') {
        Some((h, p)) if !h.contains(':') && p.chars().all(|c| c.is_ascii_digit()) => h.to_string(),
        _ => a.to_string(),
    }
    .trim_start_matches("::ffff:")
    .to_string()
}

impl Gate {
    pub fn new(game: &str, password: &str) -> Gate {
        Gate { lock: HostLock::new(game, password), open: HashMap::new(), limiter: Limiter::default() }
    }

    pub fn locked(&self) -> bool {
        self.lock.locked()
    }

    pub fn hello(&mut self, conn: impl ToString, peer: &str) -> Result<String, String> {
        if !self.locked() {
            return Ok(String::new());
        }
        self.limiter.may_try(&peer_ip(peer), Instant::now())?;
        if let Some(n) = self.open.get(&conn.to_string()) {
            return Ok(format!("{TAG} {} {} {MEMORY_KIB} {PASSES} {LANES}", hex(&self.lock.salt), hex(n)));
        }
        let (text, nonce) = self.lock.challenge();
        if let Some(n) = nonce {
            if self.open.len() > 1024 {
                self.open.clear();
            }
            self.open.insert(conn.to_string(), n);
        }
        Ok(text)
    }

    pub fn check(&mut self, conn: impl ToString, peer: &str, answer: &str) -> Result<(), String> {
        if !self.locked() {
            return Ok(());
        }
        let ip = peer_ip(peer);
        let now = Instant::now();
        let Some(nonce) = self.open.remove(&conn.to_string()) else {
            return Err(NEEDS.to_string());
        };
        if answer.trim().is_empty() {
            return Err(NEEDS.to_string());
        }
        self.limiter.may_try(&ip, now)?;
        if self.lock.verify(&nonce, answer) {
            self.limiter.succeeded(&ip);
            Ok(())
        } else {
            self.limiter.failed(&ip, now);
            Err(WRONG.to_string())
        }
    }

    pub fn check_sealed(&mut self, conn: impl ToString, peer: &str, answer: &str, secret: &[u8]) -> Result<String, String> {
        let conn = conn.to_string();
        let nonce = self.open.get(&conn).copied();
        self.check(conn.as_str(), peer, answer)?;
        match (self.lock.key.as_ref(), nonce) {
            (Some(k), Some(n)) => Ok(hex(&xor_pad(k, &self.lock.game, &n, secret))),
            _ => Ok(hex(secret)),
        }
    }

    pub fn forget(&mut self, conn: impl ToString) {
        self.open.remove(&conn.to_string());
    }

    pub fn engine_key(&self) -> String {
        self.lock.key.map(|k| hex(&k)).unwrap_or_default()
    }
}

fn xor_pad(key: &[u8; 32], game: &str, nonce: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = <HmacSha256 as Mac>::new_from_slice(key).expect("HMAC takes any key length");
    mac.update(b"sgw-seal-v1\0");
    mac.update(game.as_bytes());
    mac.update(b"\0");
    mac.update(nonce);
    let pad = mac.finalize().into_bytes();
    data.iter().take(32).enumerate().map(|(i, b)| b ^ pad[i]).collect()
}

pub fn unseal(game: &str, password: &str, challenge: &str, sealed_hex: &str) -> Result<Vec<u8>, String> {
    let data = unhex(sealed_hex.trim()).ok_or("bad sealed text")?;
    if challenge.trim().is_empty() {
        return Ok(data);
    }
    let key: [u8; 32] = unhex(&joiner_key(password, challenge)?).ok_or("bad key")?.try_into().map_err(|_| "bad key")?;
    let nonce = unhex(challenge.split_whitespace().nth(2).ok_or("bad challenge")?).ok_or("bad nonce")?;
    Ok(xor_pad(&key, game, &nonce, &data))
}

pub fn joiner_key(password: &str, challenge: &str) -> Result<String, String> {
    let w: Vec<&str> = challenge.split_whitespace().collect();
    if w.len() != 6 || w[0] != TAG {
        return Err("The host asked for the password in a way this release does not know.".into());
    }
    let salt = unhex(w[1]).ok_or("bad salt")?;
    let num = |s: &str| s.parse::<u32>().map_err(|_| "bad number".to_string());
    let (m, t, p) = (num(w[3])?, num(w[4])?, num(w[5])?);
    if !(8 * 1024..=64 * 1024).contains(&m) || !(1..=4).contains(&t) || !(1..=4).contains(&p) || !(8..=64).contains(&salt.len()) {
        return Err("The host asked for the password in a way this release does not accept.".into());
    }
    Ok(hex(&derive(password, &salt, m, t, p)?))
}

pub fn proof_with_key(key_hex: &str, game: &str, nonce_hex: &str) -> Option<String> {
    let k: [u8; 32] = unhex(key_hex)?.try_into().ok()?;
    Some(hex(&proof(&k, game, &unhex(nonce_hex)?).finalize().into_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn right_wrong_and_no_password() {
        let mut g = Gate::new("go", " moon ");
        assert!(g.locked());
        let ch = g.hello(1, "10.0.0.2:5000").unwrap();
        assert!(ch.starts_with("sgw-auth1 ") && !ch.contains("moon"), "the challenge carries no password: {ch}");
        let a = answer("go", "moon", &ch).unwrap();
        assert!(!a.contains("moon") && a.len() == 64);
        assert_eq!(g.check(1, "10.0.0.2:5000", &a), Ok(()), "spaces around the password are ignored");
        assert_eq!(g.check(1, "10.0.0.2:5000", &a), Err(NEEDS.to_string()));
        let ch = g.hello(2, "10.0.0.3").unwrap();
        assert_eq!(g.check(2, "10.0.0.3", &answer("poker", "moon", &ch).unwrap()), Err(WRONG.to_string()));
        std::thread::sleep(Duration::from_millis(1100));
        let ch = g.hello(3, "10.0.0.3").unwrap();
        assert_eq!(answer("go", "", &ch).unwrap(), "");
        assert_eq!(g.check(3, "10.0.0.3", ""), Err(NEEDS.to_string()));
    }

    #[test]
    fn asking_again_before_answering_gets_the_same_challenge() {
        let mut g = Gate::new("racer", "pit");
        let a = g.hello("x", "10.0.0.9:1").unwrap();
        assert_eq!(g.hello("x", "10.0.0.9:1").unwrap(), a);
        assert_eq!(g.check("x", "10.0.0.9:1", &answer("racer", "pit", &a).unwrap()), Ok(()));
        assert_ne!(g.hello("x", "10.0.0.9:1").unwrap(), a, "answered: a fresh one next time");
    }

    #[test]
    fn an_open_lobby_asks_nothing() {
        let mut g = Gate::new("go", "   ");
        assert!(!g.locked());
        assert_eq!(g.hello(1, "x").unwrap(), "");
        assert_eq!(answer("go", "anything", "").unwrap(), "");
        assert_eq!(g.check(1, "x", ""), Ok(()));
        assert_eq!(g.engine_key(), "");
    }

    #[test]
    fn wrong_passwords_wait_longer_each_time() {
        let mut l = Limiter::default();
        let t0 = Instant::now();
        assert!(l.may_try("a", t0).is_ok());
        l.failed("a", t0);
        assert_eq!(l.may_try("a", t0), Err(wait_text(1)));
        assert!(l.may_try("b", t0).is_ok(), "per computer");
        assert!(l.may_try("a", t0 + Duration::from_secs(1)).is_ok());
        l.failed("a", t0 + Duration::from_secs(1));
        assert_eq!(l.may_try("a", t0 + Duration::from_secs(1)), Err(wait_text(2)));
        for k in 0..10 {
            l.failed("a", t0 + Duration::from_secs(2 + k));
        }
        assert_eq!(l.may_try("a", t0 + Duration::from_secs(11)), Err(wait_text(60)), "at most a minute");
        l.succeeded("a");
        assert!(l.may_try("a", t0 + Duration::from_secs(12)).is_ok());
        let mut l = Limiter::default();
        for k in 0..Limiter::GLOBAL {
            l.failed(&format!("p{k}"), t0);
        }
        assert!(l.may_try("fresh", t0 + Duration::from_secs(5)).unwrap_err().starts_with("Too many wrong passwords"));
        assert!(l.may_try("fresh", t0 + Duration::from_secs(61)).is_ok());
    }

    #[test]
    fn the_gate_refuses_while_waiting_even_with_the_right_password() {
        let mut g = Gate::new("racer", "pit");
        let ch = g.hello(1, "10.1.1.1").unwrap();
        assert_eq!(g.check(1, "10.1.1.1:1", &answer("racer", "box", &ch).unwrap()), Err(WRONG.to_string()));
        assert!(g.hello(2, "10.1.1.1:2").unwrap_err().starts_with("Too many wrong passwords"));
        assert!(is_password_refusal(&wait_text(3)) && is_password_refusal(WRONG) && is_password_refusal(NEEDS));
    }

    #[test]
    fn engine_keys_give_the_same_proof() {
        let mut g = Gate::new("bob", "spit");
        let ch = g.hello(9, "h").unwrap();
        let nonce = ch.split_whitespace().nth(2).unwrap().to_string();
        let k = joiner_key("spit", &ch).unwrap();
        assert_eq!(k, g.engine_key());
        assert_eq!(proof_with_key(&k, "bob", &nonce).unwrap(), answer("bob", "spit", &ch).unwrap());
    }

    #[test]
    fn a_sealed_token_opens_only_with_the_password() {
        let mut g = Gate::new("racer", "pit");
        let ch = g.hello("a", "10.0.0.5:1").unwrap();
        let sealed = g.check_sealed("a", "10.0.0.5:1", &answer("racer", "pit", &ch).unwrap(), &[1, 2, 3, 4]).unwrap();
        assert_ne!(sealed, "01020304", "not in clear");
        assert_eq!(unseal("racer", "pit", &ch, &sealed).unwrap(), vec![1, 2, 3, 4]);
        assert_ne!(unseal("racer", "pot", &ch, &sealed).unwrap(), vec![1, 2, 3, 4]);
        let mut open = Gate::new("racer", "");
        assert_eq!(open.check_sealed("b", "x", "", &[9]).unwrap(), "09");
        assert_eq!(unseal("racer", "", "", "09").unwrap(), vec![9]);
    }

    #[test]
    fn a_host_cannot_ask_for_unbounded_work() {
        let ch = format!("{TAG} {} {} 4000000 2 1", hex(&[1u8; 16]), hex(&[2u8; 16]));
        assert!(answer("go", "x", &ch).is_err());
        assert!(answer("go", "x", "md5 aa bb").is_err());
    }

    #[test]
    fn peer_ips() {
        assert_eq!(peer_ip("10.0.0.2:47"), "10.0.0.2");
        assert_eq!(peer_ip("[fe80::1]:47"), "fe80::1");
        assert_eq!(peer_ip("::ffff:10.0.0.2"), "::ffff:10.0.0.2".trim_start_matches("::ffff:"));
        assert_eq!(peer_ip("10.0.0.2"), "10.0.0.2");
    }
}
