// SPDX-License-Identifier: MPL-2.0

use vu_net::proto::TurnWire;
use vu_sim::match_::consts::TWO_PRACTICES;
use vu_sim::match_::Match;

pub const PASS: iq_pad::hints::Ctl = iq_pad::hints::Ctl::new("P", "Y");

pub fn src_kind(src: &str) -> Option<iq_pad::InputKind> {
    if src == "keys" {
        Some(iq_pad::InputKind::KeyboardMouse)
    } else if src.starts_with("pad") {
        Some(iq_pad::InputKind::Pad)
    } else {
        None
    }
}

pub const BETWEEN_S: f64 = 4.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TurnPlayer {
    pub src: String,
    pub name: String,
    pub colour: String,
    pub tries: u32,
    pub made: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Turns {
    pub players: Vec<TurnPlayer>,
    pub cur: usize,
    pub between: f64,
    pub practice: String,
    seen: Option<(i64, i64)>,
    pub remote: bool,
}

pub const ONE_PLAYER_PRACTICES: [&str; 2] = ["throw", "walk_def"];

pub fn human_slots(m: &Match) -> usize {
    let you = m.human_team.clamp(0, 1) as usize;
    let n = |t: usize| m.teams[t].iter().filter(|&&q| !m.pl[q].benched).count();
    n(you) + if TWO_PRACTICES.contains(&m.practice.as_str()) { n(1 - you) } else { 0 }
}

pub fn one_player_practice(m: &Match) -> bool {
    !m.practice.is_empty() && !m.practice_two && ONE_PLAYER_PRACTICES.contains(&m.practice.as_str())
}

impl Turns {
    pub fn active(&self) -> bool {
        self.players.len() >= 2
    }

    pub fn current(&self) -> Option<&TurnPlayer> {
        self.active().then(|| self.players.get(self.cur)).flatten()
    }

    pub fn next(&self) -> Option<&TurnPlayer> {
        self.active().then(|| self.players.get((self.cur + 1) % self.players.len())).flatten()
    }

    pub fn current_src(&self) -> Option<&str> {
        self.current().map(|p| p.src.as_str())
    }

    pub fn holding(&self) -> bool {
        self.active() && self.between > 0.0
    }

    pub fn clear(&mut self) {
        *self = Turns { remote: self.remote, ..Default::default() };
    }

    pub fn sync(&mut self, practice: &str, roster: &[(String, String, String)]) {
        if practice != self.practice {
            self.clear();
            self.practice = practice.to_string();
        }
        let cur_src = self.players.get(self.cur).map(|p| p.src.clone());
        let old = std::mem::take(&mut self.players);
        self.players = roster
            .iter()
            .map(|(src, name, colour)| {
                let kept = old.iter().find(|p| &p.src == src);
                TurnPlayer {
                    src: src.clone(),
                    name: name.clone(),
                    colour: colour.clone(),
                    tries: kept.map_or(0, |p| p.tries),
                    made: kept.map_or(0, |p| p.made),
                }
            })
            .collect();
        self.cur = 0;
        if let Some(cs) = cur_src {
            if let Some(i) = self.players.iter().position(|p| p.src == cs) {
                self.cur = i;
            } else if let Some(k) = old.iter().position(|p| p.src == cs) {
                let after = (1..old.len()).map(|d| &old[(k + d) % old.len()].src);
                for s in after {
                    if let Some(i) = self.players.iter().position(|p| &p.src == s) {
                        self.cur = i;
                        break;
                    }
                }
            }
        }
        if !self.active() {
            self.between = 0.0;
        }
    }

    pub fn observe(&mut self, made: i64, missed: i64) -> Option<bool> {
        let Some((m0, x0)) = self.seen.replace((made, missed)) else { return None };
        if !self.active() || made + missed <= m0 + x0 || made < m0 || missed < x0 {
            return None;
        }
        let hit = made > m0;
        if let Some(p) = self.players.get_mut(self.cur) {
            p.tries += 1;
            p.made += hit as u32;
        }
        self.cur = (self.cur + 1) % self.players.len();
        self.between = BETWEEN_S;
        Some(hit)
    }

    pub fn pass(&mut self, src: &str) -> bool {
        if self.current_src() != Some(src) {
            return false;
        }
        self.cur = (self.cur + 1) % self.players.len();
        self.between = BETWEEN_S;
        true
    }

    pub fn tick(&mut self, dt: f64) {
        self.between = (self.between - dt).max(0.0);
    }

    pub fn banner(&self) -> String {
        match (self.current(), self.next()) {
            (Some(c), Some(n)) => format!("{} is playing. Next: {}", c.name, n.name),
            _ => String::new(),
        }
    }

    pub fn pass_hint(&self, here: iq_pad::InputKind) -> String {
        match self.current() {
            Some(c) if self.holding() || self.remote && self.between > 0.0 => {
                let kind = src_kind(&c.src).unwrap_or(here);
                format!("{}, your turn. To pass it: {}", c.name, iq_pad::hints::hint(&PASS, kind))
            }
            _ => String::new(),
        }
    }

    pub fn board(&self) -> Vec<(String, String)> {
        if !self.active() {
            return vec![];
        }
        self.players
            .iter()
            .map(|p| {
                let tries = if p.tries == 1 { "1 try".to_string() } else { format!("{} tries", p.tries) };
                (format!("{}:  {} made of {}", p.name, p.made, tries), p.colour.clone())
            })
            .collect()
    }

    pub fn wire(&self) -> (u8, bool, Vec<TurnWire>) {
        if !self.active() {
            return (0, false, vec![]);
        }
        let ps = self
            .players
            .iter()
            .map(|p| TurnWire { src: p.src.clone(), name: p.name.clone(), colour: p.colour.clone(), tries: p.tries.min(u16::MAX as u32) as u16, made: p.made.min(u16::MAX as u32) as u16 })
            .collect();
        (self.cur as u8, self.between > 0.0, ps)
    }

    pub fn from_wire(&mut self, cur: u8, between: bool, players: Vec<TurnWire>) {
        self.remote = true;
        self.players = players.into_iter().map(|p| TurnPlayer { src: p.src, name: p.name, colour: p.colour, tries: p.tries as u32, made: p.made as u32 }).collect();
        self.cur = (cur as usize).min(self.players.len().saturating_sub(1));
        self.between = if between { BETWEEN_S } else { 0.0 };
    }
}

