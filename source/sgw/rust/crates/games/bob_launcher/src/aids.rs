// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_common::aids::{self, AidBoard, AidDef};
use serde_json::{json, Value};
use std::net::{SocketAddr, UdpSocket};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const MAGIC: &str = "SGWBOBAIDS1 ";
pub const AUTOPADLOCK: &str = "autopadlock";
pub const PADLOCK: &str = "padlock";
pub const PADLOCK_CLOUD: &str = "padlock_cloud";
pub const PADLOCK_DIAMOND: &str = "padlock_diamond";
pub const PADLOCK_GRID: &str = "padlock_grid";
pub const PADLOCK_VIEW: &str = "padlock_view";
pub const LIVE_LAB: &str = "replaylab_live";
pub const DEFS: &[AidDef] = &[
    AidDef { id: PADLOCK, label: "padlock" },
    AidDef { id: AUTOPADLOCK, label: "auto padlock" },
    AidDef { id: PADLOCK_CLOUD, label: "padlock kept in cloud" },
    AidDef { id: PADLOCK_DIAMOND, label: "padlock diamond" },
    AidDef { id: PADLOCK_GRID, label: "quick padlock from the grid" },
    AidDef { id: PADLOCK_VIEW, label: "bogie view (Ctrl+F6)" },
    AidDef { id: LIVE_LAB, label: "live Replay Lab window" },
];
pub const RULE_LINE: &str = "Aids: off for everyone (the host's rule): no padlock aids, no live Replay Lab window";
pub const ALLOWED_LINE: &str = "Aids: allowed (who used which is in the report after the flight)";
pub fn aids_file(sock: &Path) -> PathBuf {
    PathBuf::from(format!("{}.aids", sock.display()))
}

pub fn strip_file(sock: &Path) -> PathBuf {
    bob_screens::launch::aid_strip_path(sock)
}

const GONE: Duration = Duration::from_secs(6);
const EVERY: Duration = Duration::from_millis(900);

pub fn rule_in(lines: &[String]) -> Option<bool> {
    lines.iter().find_map(|l| if l.starts_with("Aids: off") { Some(true) } else if l.starts_with("Aids: allowed") { Some(false) } else { None })
}

pub fn words(ids: Option<&str>) -> String {
    let Some(ids) = ids else { return aids::NOT_TOLD_TEXT.into() };
    let set = aids::decode(ids);
    let v: Vec<&str> = DEFS.iter().filter(|d| set.contains(d.id)).map(|d| d.label).collect();
    if v.is_empty() { "none".into() } else { v.join(", ") }
}

pub fn start_ids(padlock_cloud_on: bool, live_lab_on: bool, rule_off: bool) -> String {
    if rule_off {
        return String::new();
    }
    let mut v: Vec<String> = vec![];
    if !padlock_cloud_on {
        v.push(PADLOCK_CLOUD.into());
    }
    if live_lab_on {
        v.push(LIVE_LAB.into());
    }
    aids::encode(&v)
}

pub fn moment(secs: u64) -> String {
    format!("{}:{:02} into the game", secs / 60, secs % 60)
}

struct Peer {
    addr: SocketAddr,
    name: String,
    colour: String,
    ids: Option<String>,
    seen: Instant,
}

pub struct AidsNet {
    sock: UdpSocket,
    pub host: bool,
    target: Option<SocketAddr>,
    pub name: String,
    pub colour: String,
    pub file: PathBuf,
    pub strip: PathBuf,
    pub board: AidBoard,
    pub rule_off: bool,
    pub own: String,
    pub silent: bool,
    peers: Vec<Peer>,
    expected: Vec<(String, String)>,
    table: Vec<(String, String, Option<String>)>,
    heard: bool,
    mine: Option<String>,
    last_send: Instant,
    t0: Instant,
    written: String,
}

fn rgb(key: &str) -> [u8; 3] {
    iq_sgwplay::seats::colour_rgb(key).map_or([200, 200, 200], |c| [c.0, c.1, c.2])
}

impl AidsNet {
    pub fn open(host: bool, target: Option<SocketAddr>, port: u16, name: &str, colour: &str, file: PathBuf, strip: PathBuf, rule_off: bool) -> std::io::Result<AidsNet> {
        let sock = if host { UdpSocket::bind(("0.0.0.0", port))? } else { UdpSocket::bind(("0.0.0.0", 0))? };
        sock.set_nonblocking(true)?;
        let mut board = AidBoard::new(DEFS);
        board.restart(0);
        let _ = std::fs::remove_file(&file);
        Ok(AidsNet {
            sock,
            host,
            target,
            name: name.to_string(),
            colour: colour.to_string(),
            file,
            strip,
            board,
            rule_off,
            own: String::new(),
            silent: std::env::var("AIDS_TEST_SILENT").is_ok_and(|v| v == "1"),
            peers: vec![],
            expected: vec![],
            table: vec![],
            heard: false,
            mine: None,
            last_send: Instant::now() - EVERY * 2,
            t0: Instant::now(),
            written: String::new(),
        })
    }

    pub fn expect(&mut self, pilots: &[(String, String)]) {
        self.expected = pilots.iter().filter(|p| p.0 != self.name).cloned().collect();
    }

    fn others(&self) -> Vec<(String, String, Option<String>)> {
        let mut v: Vec<(String, String, Option<String>)> = self.peers.iter().map(|p| (p.name.clone(), p.colour.clone(), p.ids.clone())).collect();
        for e in &self.expected {
            if !v.iter().any(|p| p.0 == e.0) {
                v.push((e.0.clone(), e.1.clone(), None));
            }
        }
        v
    }

    pub fn local_port(&self) -> u16 {
        self.sock.local_addr().map_or(0, |a| a.port())
    }

    fn send(&self, to: SocketAddr, v: &Value) {
        let _ = self.sock.send_to(format!("{MAGIC}{v}").as_bytes(), to);
    }

    fn table_msg(&self) -> Value {
        let mut rows = vec![json!({"name": self.name, "colour": self.colour, "ids": self.mine})];
        rows.extend(self.others().into_iter().map(|p| json!({"name": p.0, "colour": p.1, "ids": p.2})));
        json!({"t": "table", "off": self.rule_off, "rows": rows})
    }

    pub fn tick(&mut self) {
        let now = Instant::now();
        let mine = std::fs::read_to_string(&self.file).ok().map(|t| aids::encode(&aids::decode(&format!("{},{}", t.trim(), self.own))));
        let mine = if self.silent { None } else { Some(mine.unwrap_or_default()) };
        let changed = mine != self.mine;
        self.mine = mine;
        let mut buf = [0u8; 8192];
        while let Ok((n, from)) = self.sock.recv_from(&mut buf) {
            let Some(t) = std::str::from_utf8(&buf[..n]).ok().and_then(|t| t.strip_prefix(MAGIC)) else { continue };
            let Ok(v) = serde_json::from_str::<Value>(t) else { continue };
            let clean = |s: &str| s.chars().filter(|c| !c.is_control()).take(24).collect::<String>();
            if self.host && v["t"] == "aids" {
                let name = clean(v["name"].as_str().unwrap_or(""));
                let colour = clean(v["colour"].as_str().unwrap_or(""));
                let ids = v["ids"].as_str().map(|s| aids::encode(&aids::decode(s)));
                match self.peers.iter_mut().find(|p| p.addr == from) {
                    Some(p) => {
                        p.name = name;
                        p.colour = colour;
                        p.ids = ids;
                        p.seen = now;
                    }
                    None => self.peers.push(Peer { addr: from, name, colour, ids, seen: now }),
                }
                let m = self.table_msg();
                self.send(from, &m);
            } else if !self.host && v["t"] == "table" && Some(from.ip()) == self.target.map(|t| t.ip()) && !self.silent {
                self.heard = true;
                self.rule_off = v["off"].as_bool().unwrap_or(self.rule_off);
                self.table = v["rows"].as_array().map(|a| a.iter().map(|r| (clean(r["name"].as_str().unwrap_or("")), clean(r["colour"].as_str().unwrap_or("")), r["ids"].as_str().map(|s| aids::encode(&aids::decode(s))))).collect()).unwrap_or_default();
            }
        }
        self.peers.retain(|p| now.duration_since(p.seen) < GONE);
        if changed || now.duration_since(self.last_send) >= EVERY {
            self.last_send = now;
            if self.host {
                let m = self.table_msg();
                for p in &self.peers {
                    self.send(p.addr, &m);
                }
            } else if let (Some(t), false) = (self.target, self.silent) {
                self.send(t, &json!({"t": "aids", "name": self.name, "colour": self.colour, "ids": self.mine}));
            }
        }
        self.update(now);
    }

    fn update(&mut self, now: Instant) {
        let secs = now.duration_since(self.t0).as_secs();
        self.board.set_moment(secs, &moment(secs));
        self.board.set_host_off(self.rule_off);
        let mut people: Vec<(String, String, Option<String>)> = vec![(self.name.clone(), self.colour.clone(), self.mine.clone())];
        if self.host {
            people.extend(self.others());
        } else if self.heard {
            people.extend(self.table.iter().filter(|r| r.0 != self.name).cloned());
        }
        let keys: Vec<String> = people.iter().map(|p| p.0.clone()).collect();
        for (name, colour, ids) in &people {
            self.board.set_seat(name, name, rgb(colour));
            self.board.tell(name, ids.as_deref().map(aids::decode));
        }
        let k: Vec<&str> = keys.iter().map(String::as_str).collect();
        self.board.keep_seats(&k);
        self.write_strip();
    }

    pub fn strip_lines(&self) -> Vec<String> {
        self.board.strip(&self.name).into_iter().map(|r| format!("{}: {}", r.name, r.text)).collect()
    }

    pub fn report_lines(&self) -> Vec<String> {
        let mut v = vec![];
        if self.board.host_off() {
            v.push("Aids: off for everyone (the host's rule)".into());
        }
        v.extend(self.board.report_lines(self.board.now(), "seconds").into_iter().map(|l| format!("Aids: {l}")));
        v.extend(self.board.timeline().into_iter().map(|l| format!("Aids: {}", l.text)));
        v
    }

    fn write_strip(&mut self) {
        let mut t = String::new();
        for r in self.board.strip(&self.name) {
            let c = if r.key == aids::RULE_KEY { [150, 150, 150] } else { r.colour };
            t += &format!("{}\t{},{},{}\t\t0\n", r.name, c[0], c[1], c[2]);
        }
        for l in self.board.report_lines(self.board.now(), "seconds") {
            t += &format!("report\t{l}\n");
        }
        if t != self.written {
            let tmp = self.strip.with_extension("tmp");
            if std::fs::write(&tmp, &t).is_ok() {
                let _ = std::fs::rename(&tmp, &self.strip);
            }
            self.written = t;
        }
    }
}

pub fn read_strip(path: &Path) -> (Vec<(String, [u8; 3], String, bool)>, Vec<String>) {
    bob_screens::launch::read_aid_strip(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bob_aids_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn run(nets: &mut [&mut AidsNet], ms: u64) {
        let t = Instant::now();
        while t.elapsed() < Duration::from_millis(ms) {
            for n in nets.iter_mut() {
                n.tick();
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn the_launchers_tell_each_other_the_pilots_aids_and_the_hosts_rule() {
        let d = scratch("pair");
        let port = UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let mut h = AidsNet::open(true, None, port, "Ann", "orange", d.join("h.aids"), d.join("h.strip"), false).unwrap();
        let to: SocketAddr = format!("127.0.0.1:{port}").parse().unwrap();
        let mut j = AidsNet::open(false, Some(to), 0, "Bob", "sky", d.join("j.aids"), d.join("j.strip"), false).unwrap();
        let mut old = AidsNet::open(false, Some(to), 0, "Cy", "violet", d.join("o.aids"), d.join("o.strip"), false).unwrap();
        (h.silent, j.silent, old.silent) = (false, false, true);
        h.expect(&[("Ann".into(), "orange".into()), ("Bob".into(), "sky".into()), ("Cy".into(), "violet".into())]);
        std::fs::write(&h.file, "autopadlock\n").unwrap();
        std::fs::write(&j.file, "padlock\n").unwrap();
        run(&mut [&mut h, &mut j, &mut old], 1500);
        assert_eq!(h.strip_lines(), ["Bob: padlock", "Cy: not told (an older version)"]);
        assert_eq!(j.strip_lines(), ["Ann: auto padlock", "Cy: not told (an older version)"]);
        std::fs::write(&j.file, "\n").unwrap();
        run(&mut [&mut h, &mut j, &mut old], 600);
        assert_eq!(h.strip_lines()[0], "Bob: none");
        h.rule_off = true;
        std::fs::write(&h.file, "\n").unwrap();
        std::fs::write(&j.file, "padlock_cloud\n").unwrap();
        run(&mut [&mut h, &mut j, &mut old], 1500);
        assert!(j.rule_off, "the joiner hears the rule");
        assert_eq!(j.strip_lines()[0], "Host: aids off for everyone");
        assert_eq!(h.strip_lines(), ["Host: aids off for everyone", "Bob: against the host's rule: padlock kept in cloud", "Cy: against the host's rule: not told (an older version)"]);
        let (rows, report) = read_strip(&h.strip);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[1].1, rgb("sky"));
        assert!(rows.iter().all(|r| r.2.is_empty() && !r.3), "PO 12-20: no live aids in the screens' file: {rows:?}");
        assert!(report.iter().any(|l| l.starts_with("Bob: padlock")), "{report:?}");
        let r = h.report_lines().join("\n");
        assert!(r.contains("Bob had padlock on from 0:0") && r.contains("into the game"), "{r}");
        assert!(r.contains("The host turned aids off for everyone at "), "{r}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_rule_in_the_hosts_lines_and_the_words() {
        assert_eq!(rule_in(&[RULE_LINE.to_string()]), Some(true));
        assert_eq!(rule_in(&[ALLOWED_LINE.to_string()]), Some(false));
        assert_eq!(rule_in(&["Game: x".to_string()]), None);
        assert_eq!(words(Some("padlock,autopadlock")), "padlock, auto padlock");
        assert_eq!(start_ids(false, false, false), "padlock_cloud");
        assert_eq!(start_ids(false, true, false), "padlock_cloud,replaylab_live");
        assert_eq!(start_ids(true, true, false), "replaylab_live");
        assert_eq!(start_ids(false, true, true), "");
        assert_eq!(words(Some("replaylab_live")), "live Replay Lab window");
        assert_eq!(moment(725), "12:05 into the game");
    }
}
