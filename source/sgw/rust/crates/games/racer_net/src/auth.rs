// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::codec::*;
use std::net::{SocketAddr, UdpSocket};

pub const CHALLENGE_MAGIC: u32 = 0x4A4D_5243;
pub const ANSWER_MAGIC: u32 = 0x4A4D_5241;
pub const TOKEN_MAGIC: u32 = 0x4A4D_5254;
pub const REF_PWWAIT: u8 = 10;
pub const GAME: &str = "racer";

pub fn encode_text(magic: u32, text: &str) -> Vec<u8> {
    let t = text.as_bytes();
    let n = t.len().min(1000);
    let mut b = magic.to_le_bytes().to_vec();
    b.extend_from_slice(&(n as u16).to_le_bytes());
    b.extend_from_slice(&t[..n]);
    b
}

pub fn decode_text(magic: u32, buf: &[u8]) -> Option<String> {
    if buf.len() < 6 || u32le(buf, 0) != magic {
        return None;
    }
    let n = u16::from_le_bytes([buf[4], buf[5]]) as usize;
    (buf.len() == 6 + n).then(|| String::from_utf8_lossy(&buf[6..]).into_owned())
}

static TOKEN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn remember_token(t: u32) {
    TOKEN.store(t, std::sync::atomic::Ordering::SeqCst);
}

pub fn remembered_token() -> u32 {
    TOKEN.load(std::sync::atomic::Ordering::SeqCst)
}

pub fn new_token() -> u32 {
    loop {
        let mut b = [0u8; 4];
        if getrandom_u32(&mut b) {
            let t = u32::from_le_bytes(b);
            if t != 0 {
                return t;
            }
        }
    }
}

fn getrandom_u32(b: &mut [u8; 4]) -> bool {
    *b = iq_joinauth::random_bytes::<4>();
    true
}

pub struct Desk {
    pub gate: iq_joinauth::Gate,
    pub token: u32,
    pub refused: Vec<String>,
}

impl Desk {
    pub fn new(password: &str, token: u32) -> Desk {
        let gate = iq_joinauth::Gate::new(GAME, password);
        let token = if !gate.locked() {
            0
        } else if token != 0 {
            token
        } else if remembered_token() != 0 {
            remembered_token()
        } else {
            let t = new_token();
            remember_token(t);
            t
        };
        Desk { gate, token, refused: vec![] }
    }

    pub fn locked(&self) -> bool {
        self.gate.locked()
    }

    pub fn tag_ok(&self, tag: u32) -> bool {
        self.token == 0 || tag == self.token
    }

    pub fn challenge(&mut self, sock: &UdpSocket, from: SocketAddr, _bname: &str) {
        let _ = sock.send_to(&self.challenge_packet(from), from);
    }

    pub fn challenge_packet(&mut self, from: SocketAddr) -> Vec<u8> {
        match self.gate.hello(from, &from.to_string()) {
            Ok(ch) => encode_text(CHALLENGE_MAGIC, &ch),
            Err(w) => encode_refusal(REF_PWWAIT, &w),
        }
    }

    pub fn on_packet(&mut self, sock: &UdpSocket, buf: &[u8], from: SocketAddr, bname: &str) -> bool {
        let Some(answer) = decode_text(ANSWER_MAGIC, buf) else { return false };
        match self.gate.check_sealed(from, &from.to_string(), &answer, &self.token.to_le_bytes()) {
            Ok(sealed) => {
                let _ = sock.send_to(&encode_text(TOKEN_MAGIC, &sealed), from);
            }
            Err(w) => {
                let code = if w == iq_joinauth::WRONG { REF_BADPW } else if w == iq_joinauth::NEEDS { REF_NEEDPW } else { REF_PWWAIT };
                let _ = sock.send_to(&encode_refusal(code, if code == REF_PWWAIT { &w } else { bname }), from);
                let why = format!("A racer at {} could not join: {}", from.ip(), if code == REF_BADPW { "wrong password." } else { "no password." });
                if code != REF_PWWAIT && !self.refused.contains(&why) {
                    self.refused.push(why);
                }
            }
        }
        true
    }
}

#[derive(Clone, Debug, Default)]
pub struct Pass {
    pub password: String,
    challenge: String,
    pub token: u32,
}

impl Pass {
    pub fn new(password: &str, token: u32) -> Pass {
        Pass { password: iq_joinauth::clean(password), challenge: String::new(), token }
    }

    pub fn tag(&self) -> u32 {
        self.token
    }

    pub fn on_packet(&mut self, sock: &UdpSocket, to: SocketAddr, buf: &[u8]) -> Option<Result<bool, String>> {
        if let Some(ch) = decode_text(CHALLENGE_MAGIC, buf) {
            if self.password.is_empty() {
                return Some(Err(refusal_text(REF_NEEDPW, "", "")));
            }
            return Some(match iq_joinauth::answer(GAME, &self.password, &ch) {
                Ok(a) => {
                    self.challenge = ch;
                    let _ = sock.send_to(&encode_text(ANSWER_MAGIC, &a), to);
                    Ok(false)
                }
                Err(e) => Err(e),
            });
        }
        if let Some(sealed) = decode_text(TOKEN_MAGIC, buf) {
            return Some(match iq_joinauth::unseal(GAME, &self.password, &self.challenge, &sealed) {
                Ok(b) if b.len() == 4 => {
                    self.token = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
                    remember_token(self.token);
                    Ok(true)
                }
                _ => Err("The host's answer to the password could not be read.".into()),
            });
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_joiner_proves_the_password_and_gets_the_token() {
        let host = UdpSocket::bind("127.0.0.1:0").unwrap();
        let guest = UdpSocket::bind("127.0.0.1:0").unwrap();
        let (ha, ga) = (host.local_addr().unwrap(), guest.local_addr().unwrap());
        let mut desk = Desk::new("pit", 0);
        assert!(desk.token != 0 && !desk.tag_ok(0));
        desk.challenge(&host, ga, "b");
        let mut buf = [0u8; 2048];
        let mut pass = Pass::new("pit", 0);
        let (n, _) = guest.recv_from(&mut buf).unwrap();
        assert_eq!(pass.on_packet(&guest, ha, &buf[..n]), Some(Ok(false)));
        let (n, from) = host.recv_from(&mut buf).unwrap();
        assert!(desk.on_packet(&host, &buf[..n], from, "b"));
        let (n, _) = guest.recv_from(&mut buf).unwrap();
        assert!(!buf[..n].windows(4).any(|w| w == desk.token.to_le_bytes()), "the token is sealed");
        assert_eq!(pass.on_packet(&guest, ha, &buf[..n]), Some(Ok(true)));
        assert_eq!(pass.tag(), desk.token);
        let mut bad = Pass::new("pot", 0);
        desk.challenge(&host, ga, "b");
        let (n, _) = guest.recv_from(&mut buf).unwrap();
        bad.on_packet(&guest, ha, &buf[..n]);
        let (n, from) = host.recv_from(&mut buf).unwrap();
        desk.on_packet(&host, &buf[..n], from, "b");
        let (n, _) = guest.recv_from(&mut buf).unwrap();
        assert_eq!(decode_refusal(&buf[..n]).map(|r| r.0), Some(REF_BADPW));
        assert_eq!(desk.refused.len(), 1);
        let mut none = Pass::new("", 0);
        std::thread::sleep(std::time::Duration::from_millis(1100));
        desk.challenge(&host, ga, "b");
        let (n, _) = guest.recv_from(&mut buf).unwrap();
        assert!(matches!(none.on_packet(&guest, ha, &buf[..n]), Some(Err(w)) if w.contains("needs a password")));
        assert_eq!(Desk::new("", 0).token, 0);
    }
}
