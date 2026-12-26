// SPDX-License-Identifier: MPL-2.0
use crate::input::Human;
use iq_common::aids::{self, AidBoard, AidDef};
use std::collections::BTreeSet;
use std::sync::Mutex;
use vu_sim::match_::Match;

pub const PATH: &str = "path";
pub const CAM_FIXED: &str = "cam_fixed";
pub const PAUSE_THROW: &str = "pause_throw";

pub const DEFS: &[AidDef] = &[
    AidDef { id: CAM_FIXED, label: "camera up and down the field" },
    AidDef { id: PAUSE_THROW, label: "pause while throwing" },
];

pub const RULE_NOTE: &str = "The host has turned aids off";

pub fn tag(id: &str) -> &'static str {
    match id {
        CAM_FIXED => "cam",
        PAUSE_THROW => "pause",
        aids::NOT_TOLD => "?",
        _ => "aid",
    }
}

pub fn moment(m: &Match) -> (u64, String) {
    let (a, b) = (m.score.first().copied().unwrap_or(0), m.score.get(1).copied().unwrap_or(0));
    let t = m.clock.max(0.0);
    let s = t.floor() as i64;
    (s as u64, format!("point {} ({a}-{b}), {}:{:02}", a + b + 1, s / 60, s % 60))
}

pub fn mine(h: &Human) -> BTreeSet<String> {
    let mut s = BTreeSet::new();
    if h.pad.show_path || h.pad2.show_path {
        s.insert(PATH.to_string());
    }
    if h.s.cam_fixed {
        s.insert(CAM_FIXED.to_string());
    }
    if h.pause_throw {
        s.insert(PAUSE_THROW.to_string());
    }
    s
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Kept {
    cam_fixed: bool,
    pause_throw: bool,
}

pub struct AidState {
    pub board: AidBoard,
    pub me: u8,
    pub host: bool,
    pub rule_off: bool,
    pub silent: bool,
    kept: Option<Kept>,
    printed: String,
}

pub fn shown(told: &BTreeSet<String>) -> BTreeSet<String> {
    told.iter().filter(|x| x.as_str() != PATH).cloned().collect()
}

impl AidState {
    pub fn new(host: bool, me: u8) -> AidState {
        let mut board = AidBoard::new(DEFS);
        board.restart(0);
        AidState { board, me, host, rule_off: false, silent: std::env::var("VU_AIDS_SILENT").is_ok_and(|v| v == "1"), kept: None, printed: String::new() }
    }

    pub fn enforce(&mut self, h: &mut Human) {
        if self.rule_off {
            let now = Kept { cam_fixed: h.s.cam_fixed, pause_throw: h.pause_throw };
            if now.cam_fixed || now.pause_throw {
                let k = self.kept.get_or_insert_with(Kept::default);
                k.cam_fixed |= now.cam_fixed;
                k.pause_throw |= now.pause_throw;
                h.s.cam_fixed = false;
                h.out.cam_fixed = false;
                h.pause_throw = false;
            }
        } else if let Some(k) = self.kept.take() {
            if k.cam_fixed {
                h.s.cam_fixed = true;
                h.out.cam_fixed = true;
            }
            if k.pause_throw {
                h.pause_throw = true;
            }
        }
    }

    pub fn update(&mut self, m: &Match, mine: &BTreeSet<String>, people: &[(u8, String, String, Option<BTreeSet<String>>)]) {
        let (t, words) = moment(m);
        if t < self.board.now() {
            self.board.restart(t);
        }
        self.board.set_moment(t, &words);
        self.board.set_host_off(self.rule_off);
        let rgb = |k: &str| iq_sgwplay::seats::colour_rgb(k).map_or([200, 200, 200], |c| [c.0, c.1, c.2]);
        let keys: Vec<String> = people.iter().map(|p| p.0.to_string()).collect();
        for (n, name, colour, told) in people {
            let key = n.to_string();
            self.board.set_seat(&key, name, rgb(colour));
            if *n == self.me {
                self.board.tell(&key, Some(shown(mine)));
            } else {
                self.board.tell(&key, if self.silent { None } else { told.as_ref().map(shown) });
            }
        }
        let k: Vec<&str> = keys.iter().map(String::as_str).collect();
        self.board.keep_seats(&k);
        let lines = self.strip_lines().join(" | ");
        if lines != self.printed {
            if crate::netplay::debug_log() || std::env::var("VU_AIDS_LOG").is_ok() {
                eprintln!("[aids] {lines}");
            }
            self.printed = lines;
        }
    }

    pub fn strip_lines(&self) -> Vec<String> {
        self.board.strip(&self.me.to_string()).into_iter().map(|r| format!("{}: {}", r.name, r.text)).collect()
    }

    pub fn strip_rows(&self) -> Vec<(String, Option<[u8; 3]>)> {
        self.board.strip(&self.me.to_string()).into_iter().map(|r| (format!("{}: {}", r.name, r.text), (r.key != aids::RULE_KEY).then_some(r.colour))).collect()
    }

    pub fn tags(&self) -> Vec<(u8, Vec<String>, [u8; 3])> {
        let mut v: Vec<(u8, Vec<String>, [u8; 3])> = vec![];
        for b in self.board.badges(&self.me.to_string()) {
            let Ok(n) = b.key.parse::<u8>() else { continue };
            match v.iter_mut().find(|e| e.0 == n) {
                Some(e) => e.1.push(tag(&b.aid).into()),
                None => v.push((n, vec![tag(&b.aid).into()], b.colour)),
            }
        }
        v
    }

    pub fn report_lines(&self) -> Vec<String> {
        let mut v = vec![];
        if self.board.host_off() {
            v.push("Aids: off for everyone (the host's rule)".to_string());
        }
        v.extend(self.board.report_lines(self.board.now(), "seconds").into_iter().map(|l| format!("Aids: {l}")));
        v.extend(self.board.timeline().into_iter().map(|l| format!("Aids: {}", l.text)));
        v
    }
}

pub static STATE: Mutex<Option<AidState>> = Mutex::new(None);

pub static HOST_RULE_OFF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn ruled_off() -> bool {
    STATE.lock().ok().and_then(|s| s.as_ref().map(|a| a.rule_off)).unwrap_or(false)
}

pub fn is_aid_row(what: &str) -> bool {
    matches!(what, "cam_fixed" | "pause_throw")
}

pub fn set_host_rule(off: bool) {
    HOST_RULE_OFF.store(off, std::sync::atomic::Ordering::Relaxed);
    if let Ok(mut s) = STATE.lock() {
        if let Some(a) = s.as_mut().filter(|a| a.host) {
            a.rule_off = off;
        }
    }
}

pub fn host_rule() -> bool {
    HOST_RULE_OFF.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn room_lines() -> Vec<String> {
    let Ok(s) = STATE.lock() else { return vec![] };
    let Some(a) = s.as_ref() else {
        return vec![if host_rule() { "Aids: off for everyone (the host's rule)".into() } else { ALLOWED.into() }];
    };
    let mut v = vec![if a.rule_off {
        format!("Aids: off for everyone (the host's rule{})", if a.host { "; A allows them again" } else { "" })
    } else {
        format!("{ALLOWED}{}", if a.host { " (A turns them off for everyone)" } else { "" })
    }];
    v.truncate(1);
    v
}

pub const ALLOWED: &str = "Aids: allowed (who used which is in the report after the game)";

pub fn report_lines() -> Vec<String> {
    STATE.lock().ok().and_then(|s| s.as_ref().map(|a| a.report_lines())).unwrap_or_default()
}

pub fn hud() -> (Vec<(u8, Vec<String>, [u8; 3])>, Vec<(String, Option<[u8; 3]>)>) {
    STATE.lock().ok().and_then(|s| s.as_ref().map(|a| (a.tags(), a.strip_rows()))).unwrap_or_default()
}

pub fn host_frame(host: &mut crate::netplay::HostSession, h: &mut Human, m: &Match) {
    let Ok(mut s) = STATE.lock() else { return };
    let a = s.get_or_insert_with(|| AidState::new(true, 0));
    if !a.host {
        *a = AidState::new(true, 0);
    }
    host_frame_with(a, host_rule(), host, h, m);
}

pub fn host_frame_with(a: &mut AidState, rule_off: bool, host: &mut crate::netplay::HostSession, h: &mut Human, m: &Match) {
    a.rule_off = rule_off;
    a.enforce(h);
    let mine = mine(h);
    host.my_aids = if a.silent { None } else { Some(aids::encode(mine.iter())) };
    host.aid_rule_off = a.rule_off;
    let people: Vec<(u8, String, String, Option<BTreeSet<String>>)> = host.aid_people().into_iter().map(|(n, name, c, t)| (n, name, c, t.map(|t| aids::decode(&t)))).collect();
    told_paths(h, &people);
    a.update(m, &mine, &people);
}

pub fn told_paths(h: &mut Human, people: &[(u8, String, String, Option<BTreeSet<String>>)]) {
    for (n, _, _, told) in people {
        let Some(t) = told else { continue };
        let on = t.contains(PATH);
        for i in 0..h.pick.humans.len() {
            if crate::pick::net_seat_of(h.pick.humans[i].src) != Some(*n as i8) {
                continue;
            }
            if let Some(g) = h.pick.gp_index(i) {
                let gp = h.gp_mut(g);
                if gp.show_path != on {
                    gp.show_path = on;
                    gp.path_throw.clear();
                }
            }
        }
    }
}

pub fn join_frame(j: &mut crate::netplay::JoinSession, h: &mut Human, m: &Match, players: &[crate::netplay::PlayerRow]) {
    let Ok(mut s) = STATE.lock() else { return };
    let me = players.iter().find(|p| p.you).map_or(1, |p| p.n);
    let a = s.get_or_insert_with(|| AidState::new(false, me));
    if a.host {
        *a = AidState::new(false, me);
    }
    join_frame_with(a, j, h, m, players);
}

pub fn join_frame_with(a: &mut AidState, j: &mut crate::netplay::JoinSession, h: &mut Human, m: &Match, players: &[crate::netplay::PlayerRow]) {
    a.me = players.iter().find(|p| p.you).map_or(a.me, |p| p.n);
    if let Some((off, _)) = j.aid_table.as_ref().filter(|_| !a.silent) {
        a.rule_off = *off;
    }
    a.enforce(h);
    let mine = mine(h);
    j.my_aids = if a.silent { None } else { Some(aids::encode(mine.iter())) };
    let table = j.aid_table.as_ref().map(|t| t.1.clone()).unwrap_or_default();
    let heard = j.aid_table.is_some();
    let people: Vec<(u8, String, String, Option<BTreeSet<String>>)> = players
        .iter()
        .filter(|p| p.you || heard || a.silent)
        .map(|p| {
            let n = if p.host { 0 } else { p.n };
            let told = table.iter().find(|r| r.0 == n).and_then(|r| r.1.clone()).map(|t| aids::decode(&t));
            (n, p.name.clone(), p.colour.clone(), told)
        })
        .collect();
    a.update(m, &mine, &people);
}

pub fn leave(h: Option<&mut Human>) {
    if let Ok(mut s) = STATE.lock() {
        if let (Some(a), Some(h)) = (s.as_mut(), h) {
            a.rule_off = false;
            a.enforce(h);
        }
        *s = None;
    }
}

pub fn demo(kind: &str, net: &crate::netplay::NetStatus, m: &Match) {
    let me = net.players.iter().find(|p| p.you).map_or(0, |p| if p.host { 0 } else { p.n });
    let mut a = AidState::new(me == 0, me);
    a.silent = false;
    a.rule_off = kind == "off";
    let mine = BTreeSet::new();
    let host: BTreeSet<String> = if a.rule_off { [PAUSE_THROW.to_string()].into_iter().collect() } else { [PAUSE_THROW.to_string(), CAM_FIXED.to_string()].into_iter().collect() };
    let mut people: Vec<(u8, String, String, Option<BTreeSet<String>>)> = net
        .players
        .iter()
        .map(|p| {
            let n = if p.host { 0 } else { p.n };
            (n, p.name.clone(), p.colour.clone(), Some(if n == 0 { host.clone() } else { [CAM_FIXED.to_string()].into_iter().collect() }))
        })
        .collect();
    people.push((7, "Cy".into(), "sky".into(), None));
    a.update(m, &mine, &people);
    if let Ok(mut s) = STATE.lock() {
        *s = Some(a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_moment_is_the_point_the_score_and_the_clock() {
        let mut m = Match::new(7, 0);
        m.score = vec![2, 1];
        m.clock = 185.7;
        assert_eq!(moment(&m), (185, "point 4 (2-1), 3:05".to_string()));
    }

    #[test]
    fn a_joined_computers_throw_path_is_its_own() {
        let cfg = crate::args::init(true);
        let mut h = Human::new(cfg);
        for src in ["pad1", "net2", "net2:p1", "net3"] {
            h.pick.humans.push(crate::pick::PickHuman { src, lead: src, ..Default::default() });
        }
        h.pad.show_path = false;
        h.gp_mut(3).show_path = true;
        let path: BTreeSet<String> = [PATH.to_string()].into_iter().collect();
        let people = vec![(2u8, "Bob".to_string(), "orange".to_string(), Some(path.clone())), (3u8, "Cy".to_string(), "green".to_string(), None)];
        told_paths(&mut h, &people);
        assert!(h.pad_ref(2).show_path && h.pad_ref(10).show_path, "Bob's two pads: his throw path on");
        assert!(!h.pad.show_path, "the host's own pad: the host's setting");
        assert!(h.pad_ref(3).show_path, "Cy told nothing: kept");
        let none = vec![(2u8, "Bob".to_string(), "orange".to_string(), Some(BTreeSet::new()))];
        told_paths(&mut h, &none);
        assert!(!h.pad_ref(2).show_path, "Bob turned it off");
    }

    #[test]
    fn the_board_shows_the_others_and_the_rule() {
        let mut m = Match::new(7, 0);
        m.clock = 10.0;
        let mut a = AidState::new(true, 0);
        a.silent = false;
        let none = BTreeSet::new();
        let bob: BTreeSet<String> = [CAM_FIXED.to_string(), PATH.to_string()].into_iter().collect();
        a.update(&m, &none, &[(0, "Ann".into(), "sky".into(), None), (1, "Bob".into(), "orange".into(), Some(bob)), (2, "Cy".into(), "green".into(), None)]);
        assert_eq!(a.strip_lines(), vec!["Bob: camera up and down the field".to_string(), "Cy: not told (an older version)".to_string()]);
        let tags = a.tags();
        assert_eq!(tags[0].0, 1);
        assert_eq!(tags[0].1, vec!["cam".to_string()]);
        a.rule_off = true;
        m.clock = 20.0;
        a.update(&m, &none, &[(0, "Ann".into(), "sky".into(), None), (1, "Bob".into(), "orange".into(), Some(BTreeSet::new())), (2, "Cy".into(), "green".into(), None)]);
        assert_eq!(a.strip_lines()[0], "Host: aids off for everyone");
        assert_eq!(a.strip_lines()[2], "Cy: against the host's rule: not told (an older version)");
        let r = a.report_lines().join("\n");
        assert!(r.contains("Bob had camera up and down the field on from point 1 (0-0), 0:10 to point 1 (0-0), 0:20"), "{r}");
    }

    #[test]
    fn no_badge_for_throw_path() {
        let mut m = Match::new(7, 0);
        m.clock = 10.0;
        let mut a = AidState::new(true, 0);
        a.silent = false;
        let path: BTreeSet<String> = [PATH.to_string()].into_iter().collect();
        for clock in [10.0, 20.0] {
            m.clock = clock;
            a.update(&m, &path, &[(0, "Ann".into(), "sky".into(), None), (1, "Bob".into(), "orange".into(), Some(path.clone()))]);
        }
        assert_eq!(a.strip_lines(), vec!["Bob: none".to_string()], "Bob's throw path is not an aid");
        assert!(a.tags().iter().all(|t| t.1.is_empty() || !t.1.iter().any(|w| w == "path")), "{:?}", a.tags());
        let r = a.report_lines().join("\n");
        assert!(!r.contains("path"), "{r}");
        assert!(!is_aid_row("path"), "Settings: not refused under the host's rule");
        let cfg = crate::args::init(true);
        let mut h = Human::new(cfg);
        h.pad.show_path = true;
        h.pad2.show_path = true;
        h.s.cam_fixed = true;
        a.rule_off = true;
        a.enforce(&mut h);
        assert!(h.pad.show_path && h.pad2.show_path, "the host's rule leaves Show throw path on");
        assert!(!h.s.cam_fixed, "and turns the aids off");
    }
}
