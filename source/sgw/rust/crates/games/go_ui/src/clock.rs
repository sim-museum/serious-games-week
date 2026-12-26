// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::Instant;

use go::sgf::NodeId;

use crate::settings::Config;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TimerEvent {
    CountdownStart { volume: f32 },
    CountdownStop,
    MinimumTimePassed,
}

const BEEP_START: f64 = 5.2;
const INTERVAL: f64 = 0.15;

pub fn canadian(cfg: &Config) -> bool {
    cfg.s("timer/kind", "byoyomi") == "canadian"
}

pub fn canadian_period(cfg: &Config) -> (u32, f64) {
    (cfg.f("timer/canadian_stones", 10.0).max(1.0) as u32, cfg.f("timer/canadian_minutes", 5.0).max(0.1) * 60.0)
}

pub fn limits(cfg: &Config, colour: usize) -> go::timelimit::TimeLimit {
    go::timelimit::TimeLimit::from_cfg(cfg, colour)
}

pub fn limit_line(cfg: &Config, colour: usize) -> Option<String> {
    let l = go::timelimit::TimeLimit::both(cfg);
    go::timelimit::differ(&l).then(|| l[colour.min(1)].text())
}

fn lim(cfg: &Config, colour: usize) -> (f64, f64, u32, bool, u32, f64) {
    let l = limits(cfg, colour);
    let (stones, secs) = l.canadian.unwrap_or_else(|| canadian_period(cfg));
    (l.main_secs, l.byo_secs, l.periods, l.canadian.is_some(), stones, secs)
}

fn clock_text(secs: f64) -> String {
    let t = (secs.max(0.0) + 0.99) as i64;
    format!("{:2}:{:02}", t / 60, t % 60).trim_start().to_string()
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SideClock {
    pub big: String,
    pub frac: f32,
    pub main_frac: f32,
    pub caption: String,
    pub left: u32,
    pub total: u32,
    pub level: i32,
}

#[derive(Debug)]
pub struct Timer {
    pub events: Vec<TimerEvent>,
    beeping: bool,
    pub paused: bool,
    running: bool,
    pub main_used: [f64; 2],
    pub periods_used: [u32; 2],
    pub canadian_used: [f64; 2],
    pub canadian_stones: [u32; 2],
    pub flagged: Option<usize>,
    pub flag_noted: bool,
    node_time: f64,
    last_node: Option<NodeId>,
    last: Option<Instant>,
    seen: Option<(NodeId, usize)>,
    main_left: f64,
    byo_left: f64,
    periods_left: Option<u32>,
    shown: String,
}

impl Timer {
    pub fn new() -> Timer {
        Timer { events: vec![], beeping: false, paused: false, running: false, main_used: [0.0; 2], periods_used: [0, 0], canadian_used: [0.0; 2], canadian_stones: [0, 0], flagged: None, flag_noted: false, node_time: 0.0, last_node: None, last: None, seen: None, main_left: 0.0, byo_left: 30.0, periods_left: Some(5), shown: String::new() }
    }

    pub fn reset(&mut self) {
        self.main_used = [0.0; 2];
        self.periods_used = [0, 0];
        self.canadian_used = [0.0; 2];
        self.canadian_stones = [0, 0];
        self.flagged = None;
        self.flag_noted = false;
        self.node_time = 0.0;
        self.last_node = None;
        self.last = None;
        self.seen = None;
        self.beeping = false;
        self.running = false;
    }

    pub fn running(&self) -> bool {
        self.running
    }

    pub fn new_move(&mut self) {
        self.node_time = 0.0;
        self.last_node = None;
        self.last = None;
    }

    pub fn text(&self) -> String {
        clock_text(if self.periods_left.is_none() { self.main_left } else { self.byo_left })
    }

    pub fn periods_text(&self) -> String {
        self.periods_left.map(|p| p.to_string()).unwrap_or_default()
    }

    pub fn timed_out(&self) -> bool {
        self.flagged.is_some() || self.periods_left == Some(0)
    }

    pub fn side_text(&self, cfg: &Config, colour: usize, mover: usize) -> String {
        if self.flagged == Some(colour) {
            return "out of time".into();
        }
        let (main_time, byo_len, byo_num, canadian, stones, secs) = lim(cfg, colour);
        let main_left = main_time - self.main_used[colour];
        if main_left > 0.0 {
            return clock_text(main_left);
        }
        if canadian {
            let left = stones.saturating_sub(self.canadian_stones[colour]);
            return format!("{} for {left} stone{}", clock_text(secs - self.canadian_used[colour]), if left == 1 { "" } else { "s" });
        }
        let periods = byo_num.saturating_sub(self.periods_used[colour]);
        let t = if colour == mover { byo_len - self.node_time } else { byo_len };
        format!("{} x{periods}", clock_text(t))
    }

    pub fn side_clock(&self, cfg: &Config, colour: usize, mover: usize) -> SideClock {
        let (main_total, byo_len, byo_num, canadian, stones, can_secs) = lim(cfg, colour);
        let main_left = (main_total - self.main_used[colour]).max(0.0);
        let main_frac = if main_total > 0.0 { (main_left / main_total) as f32 } else { 0.0 };
        let moving = colour == mover;
        if self.flagged == Some(colour) {
            let total = if canadian { stones } else { byo_num };
            return SideClock { big: "0:00".into(), frac: 0.0, main_frac, caption: "Out of time".into(), left: 0, total, level: 2 };
        }
        if main_left > 0.0 {
            let then = if canadian { format!("then {stones} stones in {}", clock_text(can_secs)) } else { format!("then {byo_num} x {}", clock_text(byo_len)) };
            let total = if canadian { stones } else { byo_num };
            let level = i32::from(moving && main_left <= 10.0);
            return SideClock { big: clock_text(main_left), frac: main_frac, main_frac, caption: format!("Main time, {then}"), left: total, total, level };
        }
        if canadian {
            let left_s = (can_secs - self.canadian_used[colour]).max(0.0);
            let left = stones.saturating_sub(self.canadian_stones[colour]);
            let level = if left_s <= 10.0 { 2 } else { i32::from(left_s < 60.0) };
            let caption = format!("Overtime: {left} stone{} to play", if left == 1 { "" } else { "s" });
            return SideClock { big: clock_text(left_s), frac: (left_s / can_secs) as f32, main_frac, caption, left, total: stones, level };
        }
        let left = byo_num.saturating_sub(self.periods_used[colour]);
        let t = if moving { (byo_len - self.node_time).max(0.0) } else { byo_len };
        let level = if moving && t <= 5.0 { 2 } else { i32::from(left <= 1 || (moving && t <= 10.0)) };
        let caption = match left {
            0 | 1 => "Byo-yomi: the last period".to_string(),
            n => format!("Byo-yomi: {n} periods left"),
        };
        SideClock { big: clock_text(t), frac: (t / byo_len) as f32, main_frac, caption, left, total: byo_num, level }
    }

    pub fn short_of_time(&self, cfg: &Config, colour: usize) -> bool {
        let (main_time, _, byo_num, canadian, _, can_secs) = lim(cfg, colour);
        if self.paused || main_time - self.main_used[colour] > 0.0 {
            return false;
        }
        if canadian {
            return can_secs - self.canadian_used[colour] < 60.0;
        }
        let n = byo_num as i64;
        n - self.periods_used[colour] as i64 <= 1
    }

    pub fn tick(&mut self, cfg: &Config, cur: NodeId, leaf: bool, next: usize, play: bool) -> bool {
        self.tick_at(Instant::now(), cfg, cur, leaf, next, play)
    }

    pub fn tick_at(&mut self, now: Instant, cfg: &Config, cur: NodeId, leaf: bool, next: usize, play: bool) -> bool {
        let (main_time, byo_len, byo_num, canadian, can_stones, can_secs) = lim(cfg, next);
        if let Some((node, mover)) = self.seen {
            let (m_main, _, _, m_canadian, m_stones, _) = lim(cfg, mover.min(1));
            if m_canadian && cur > node && mover != next && m_main - self.main_used[mover] <= 0.0 {
                self.canadian_stones[mover] += 1;
                if self.canadian_stones[mover] >= m_stones {
                    self.canadian_stones[mover] = 0;
                    self.canadian_used[mover] = 0.0;
                }
            }
        }
        self.seen = Some((cur, next));
        let main_left = main_time - self.main_used[next];
        let mut new_beeping = self.beeping;
        let mut used_period = false;
        let sounds_on = cfg.b("timer/sound", true);
        let min_use = cfg.f("timer/minimal_use", 0.0);
        self.running = !self.paused && play && self.flagged.is_none() && leaf;
        if !self.paused && play && self.flagged.is_none() {
            let dt = self.last.map_or(0.0, |l| now.duration_since(l).as_secs_f64());
            if self.last_node == Some(cur) && leaf {
                if main_left > 0.0 {
                    self.main_used[next] += dt;
                } else if canadian {
                    self.canadian_used[next] += dt;
                } else {
                    self.node_time += dt;
                }
            } else {
                self.node_time = 0.0;
                new_beeping = false;
            }
            let in_overtime = main_time - self.main_used[next] <= 0.0;
            if canadian {
                let left = can_secs - self.canadian_used[next];
                if in_overtime && left <= 0.0 {
                    self.flagged = Some(next);
                    new_beeping = false;
                } else if in_overtime && BEEP_START - 2.0 * INTERVAL < left && left < BEEP_START {
                    new_beeping = true;
                } else if left > BEEP_START {
                    new_beeping = false;
                }
            } else {
                let mut left = byo_len - self.node_time;
                while left < 0.0 && self.periods_used[next] < byo_num {
                    self.node_time -= byo_len;
                    left += byo_len;
                    self.periods_used[next] += 1;
                    used_period = true;
                }
                let in_byo = self.periods_used[next] < byo_num;
                if !in_byo {
                    self.flagged = Some(next);
                    new_beeping = false;
                } else if BEEP_START - 2.0 * INTERVAL < left && left < BEEP_START {
                    new_beeping = true;
                } else if left > BEEP_START {
                    new_beeping = false;
                }
                let boing_at = byo_len - min_use;
                if min_use > 0.0 && !new_beeping && boing_at - INTERVAL < left && left <= boing_at && in_byo && main_left <= 0.0 {
                    self.events.push(TimerEvent::MinimumTimePassed);
                }
            }
        } else {
            new_beeping = false;
        }
        if sounds_on {
            if self.beeping && !new_beeping && !used_period {
                self.events.push(TimerEvent::CountdownStop);
            } else if !self.beeping && new_beeping {
                let rem = if canadian { 1 } else { byo_num.saturating_sub(self.periods_used[next]) };
                self.events.push(TimerEvent::CountdownStart { volume: if rem > 1 { 0.5 } else { 1.0 } });
            }
        }
        self.beeping = new_beeping;
        self.last_node = Some(cur);
        self.last = Some(now);
        let main_left = main_time - self.main_used[next];
        if main_left > 0.0 {
            self.main_left = main_left;
            self.periods_left = None;
        } else if canadian {
            self.byo_left = (can_secs - self.canadian_used[next]).max(0.0);
            self.periods_left = Some(if self.flagged == Some(next) { 0 } else { can_stones.saturating_sub(self.canadian_stones[next]) });
        } else {
            let periods_rem = byo_num.saturating_sub(self.periods_used[next]);
            let byo_left = if self.periods_used[next] >= byo_num { 0.0 } else { byo_len - self.node_time };
            self.byo_left = byo_left.max(0.0);
            self.periods_left = Some(periods_rem);
        }
        let s = format!("{}|{}|{:?}", self.text(), self.periods_text(), self.flagged);
        let changed = s != self.shown;
        self.shown = s;
        changed
    }

    pub fn side_state(&self, colour: usize) -> [f64; 4] {
        [self.main_used[colour], self.periods_used[colour] as f64, self.canadian_used[colour], self.canadian_stones[colour] as f64]
    }

    pub fn set_side_state(&mut self, colour: usize, s: &[f64]) {
        if s.len() >= 4 {
            self.main_used[colour] = s[0].max(0.0);
            self.periods_used[colour] = s[1].max(0.0) as u32;
            self.canadian_used[colour] = s[2].max(0.0);
            self.canadian_stones[colour] = s[3].max(0.0) as u32;
            if self.flagged == Some(colour) {
                self.flagged = None;
                self.flag_noted = false;
            }
        }
    }
}

impl Default for Timer {
    fn default() -> Self {
        Timer::new()
    }
}
