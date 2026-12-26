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

#[cfg(test)]
mod tests {
    use super::*;

    fn r(list: &[(&str, &str)]) -> Vec<(String, String, String)> {
        list.iter().map(|(s, n)| (s.to_string(), n.to_string(), String::new())).collect()
    }

    fn turns(list: &[(&str, &str)]) -> Turns {
        let mut t = Turns::default();
        t.sync("throw", &r(list));
        t.observe(0, 0);
        t
    }

    #[test]
    fn two_humans_alternate_and_each_has_her_score() {
        let mut t = turns(&[("pad1", "Ann"), ("net1", "Bo")]);
        assert_eq!(t.banner(), "Ann is playing. Next: Bo");
        assert_eq!(t.current_src(), Some("pad1"));
        assert_eq!(t.observe(0, 0), None, "nothing ended");
        assert_eq!(t.observe(1, 0), Some(true), "Ann made it");
        assert_eq!(t.banner(), "Bo is playing. Next: Ann");
        assert!(t.holding(), "the scoreboard between turns");
        assert!(t.pass_hint(iq_pad::InputKind::Pad).starts_with("Bo, your turn"), "{}", t.pass_hint(iq_pad::InputKind::Pad));
        t.tick(BETWEEN_S + 0.1);
        assert!(!t.holding());
        assert_eq!(t.observe(1, 1), Some(false), "Bo missed");
        assert_eq!(t.current_src(), Some("pad1"), "round again: Ann");
        t.observe(1, 2);
        assert_eq!(t.board(), vec![("Ann:  1 made of 2 tries".to_string(), String::new()), ("Bo:  0 made of 1 try".to_string(), String::new())]);
    }

    #[test]
    fn three_humans_go_in_seat_order() {
        let mut t = turns(&[("pad1", "Ann"), ("keys", "Bo"), ("net2", "Cy")]);
        let mut order = vec![];
        for k in 1..=6 {
            order.push(t.current().unwrap().name.clone());
            t.observe(0, k);
        }
        assert_eq!(order, ["Ann", "Bo", "Cy", "Ann", "Bo", "Cy"]);
        assert_eq!(t.banner(), "Ann is playing. Next: Bo");
    }

    #[test]
    fn passing_gives_the_next_one_the_turn_without_a_try() {
        let mut t = turns(&[("pad1", "Ann"), ("pad2", "Bo"), ("net1", "Cy")]);
        assert!(!t.pass("pad2"), "Bo is not playing: she cannot pass Ann's turn");
        assert!(t.pass("pad1"));
        assert_eq!(t.current_src(), Some("pad2"));
        assert!(t.holding());
        assert!(t.players.iter().all(|p| p.tries == 0), "a pass is no try");
    }

    #[test]
    fn one_leaves_and_the_turns_go_on_without_her() {
        let mut t = turns(&[("pad1", "Ann"), ("net1", "Bo"), ("net2", "Cy")]);
        t.observe(1, 0);
        t.sync("throw", &r(&[("pad1", "Ann"), ("net2", "Cy")]));
        assert_eq!(t.current().unwrap().name, "Cy", "Bo left while playing: Cy plays");
        assert_eq!(t.players[0].made, 1, "Ann keeps her score");
        t.sync("throw", &r(&[("pad1", "Ann")]));
        assert!(!t.active(), "one human left: no turns, she plays as before");
        assert_eq!(t.banner(), "");
        assert_eq!(t.current_src(), None);
        t.sync("throw", &r(&[("pad1", "Ann"), ("net1", "Bo")]));
        assert_eq!(t.current().unwrap().name, "Ann");
    }

    #[test]
    fn a_single_human_just_repeats() {
        let mut t = turns(&[("local", "Ann")]);
        assert!(!t.active());
        assert_eq!(t.observe(1, 0), None);
        assert!(!t.holding());
        assert!(t.board().is_empty());
    }

    #[test]
    fn a_new_practice_starts_the_scores_again() {
        let mut t = turns(&[("pad1", "Ann"), ("net1", "Bo")]);
        t.observe(1, 0);
        t.sync("swings", &r(&[("pad1", "Ann"), ("net1", "Bo")]));
        assert_eq!(t.current_src(), Some("pad1"));
        assert!(t.players.iter().all(|p| p.tries == 0));
        t.observe(3, 2);
        assert_eq!(t.observe(0, 0), None, "the counts started again: no go ended");
        assert_eq!(t.current_src(), Some("pad1"));
    }

    #[test]
    fn only_a_practice_with_one_player_for_the_humans_is_taken_in_turns() {
        use vu_sim::match_::consts::SESSIONS;
        let mut table = vec![];
        for (k, _) in SESSIONS.iter() {
            let mut m = Match::new(3, 0);
            m.async_ai = false;
            m.start_practice(k, 1);
            if m.practice.is_empty() {
                continue;
            }
            let n = human_slots(&m);
            let turns = one_player_practice(&m);
            table.push(format!("{k}: {n} -> {}", if turns { "turns" } else { "all at once" }));
            assert_eq!(turns, n == 1, "{k}: {n} players for the humans, turns {turns}");
        }
        eprintln!("{}", table.join("\n"));
        let row = |k: &str| table.iter().find(|r| r.starts_with(&format!("{k}:"))).cloned().unwrap();
        assert_eq!(row("breakaway"), "breakaway: 6 -> all at once");
        assert_eq!(row("swings"), "swings: 4 -> all at once");
        assert_eq!(row("throw"), "throw: 1 -> turns");
        assert_eq!(row("walk_def"), "walk_def: 1 -> turns");
    }

    #[test]
    fn a_joiner_shows_the_hosts_turns() {
        let mut t = turns(&[("pad1", "Ann"), ("net1", "Bo")]);
        t.observe(0, 1);
        let (cur, between, ps) = t.wire();
        let mut j = Turns::default();
        j.from_wire(cur, between, ps);
        assert!(j.remote);
        assert_eq!(j.banner(), "Bo is playing. Next: Ann");
        assert_eq!(j.board(), t.board());
        assert!(!j.pass_hint(iq_pad::InputKind::KeyboardMouse).is_empty(), "the scoreboard is up there too");
        j.from_wire(0, false, vec![]);
        assert!(!j.active() && j.banner().is_empty(), "no turns any more");
    }
}
