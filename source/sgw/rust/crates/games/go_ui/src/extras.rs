// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::katago::KataGoEngineExt;
use go::extra::{plan_extra, ExtraMode, Fixes};
use go::query::QueryOptions;
use go::sgf::NodeId;
use iq_audio::Mode;

use crate::clock::TimerEvent;
use crate::App;

pub const STONE_SOUNDS: [(&str, &[u8]); 5] = [
    ("stone1.wav", include_bytes!("../ui/sounds/stone1.wav")),
    ("stone2.wav", include_bytes!("../ui/sounds/stone2.wav")),
    ("stone3.wav", include_bytes!("../ui/sounds/stone3.wav")),
    ("stone4.wav", include_bytes!("../ui/sounds/stone4.wav")),
    ("stone5.wav", include_bytes!("../ui/sounds/stone5.wav")),
];
pub const CAPTURING: (&str, &[u8]) = ("capturing.wav", include_bytes!("../ui/sounds/capturing.wav"));
pub const COUNTDOWN: (&str, &[u8]) = ("countdownbeep.wav", include_bytes!("../ui/sounds/countdownbeep.wav"));
pub const MINIMUM_TIME_PASSED: (&str, &[u8]) = ("boing.wav", include_bytes!("../ui/sounds/boing.wav"));
pub const MISTAKE_SOUNDS: &[(&str, &[u8])] = &[];

const WHEEL_NOTCH: i32 = 60;

const PRIORITY_EXTRA_ANALYSIS: i64 = 100;

impl App {
    pub fn audio_mode_for_run(silent: bool) -> Mode {
        match std::env::var("SGW_SOUND").ok().as_deref() {
            Some("0") | Some("off") => Mode::Off,
            Some("record") => Mode::Record,
            _ if silent => Mode::Off,
            _ => Mode::Device,
        }
    }

    pub fn set_audio_mode(&mut self, mode: Mode) {
        self.audio = iq_audio::Audio::new(mode);
    }

    fn sound_on(&self) -> bool {
        self.cfg.b("timer/sound", true)
    }

    pub fn play_stone_sound(&mut self) {
        if !self.sound_on() {
            return;
        }
        let i = (self.rng.random() * STONE_SOUNDS.len() as f64) as usize % STONE_SOUNDS.len();
        let (n, b) = STONE_SOUNDS[i];
        self.audio.play(n, b, 1.0);
    }

    pub fn sound_after_move(&mut self, prisoners_before: usize) {
        let (b, w) = self.game.prisoner_count();
        if b + w > prisoners_before {
            if self.sound_on() {
                self.audio.play(CAPTURING.0, CAPTURING.1, 1.0);
            }
        } else if !self.game.tree.is_pass(self.game.current).unwrap_or(false) {
            self.play_stone_sound();
        }
    }

    pub fn prisoners_now(&self) -> usize {
        let (b, w) = self.game.prisoner_count();
        b + w
    }

    pub fn play_mistake_sound(&mut self, node: NodeId) {
        if self.sound_on() && !MISTAKE_SOUNDS.is_empty() {
            let (n, b) = MISTAKE_SOUNDS[0];
            let _ = node;
            self.audio.play(n, b, 1.0);
        }
    }

    pub fn play_timer_events(&mut self) {
        let events = std::mem::take(&mut self.timer.events);
        for e in events {
            match e {
                TimerEvent::CountdownStart { volume } => self.audio.play(COUNTDOWN.0, COUNTDOWN.1, volume),
                TimerEvent::CountdownStop => self.audio.stop(COUNTDOWN.0),
                TimerEvent::MinimumTimePassed => {
                    if self.sound_on() {
                        self.audio.play(MINIMUM_TIME_PASSED.0, MINIMUM_TIME_PASSED.1, 0.1)
                    }
                }
            }
        }
    }

    pub fn rotate(&mut self) {
        self.rotation = (self.rotation + 1) % 4;
    }

    pub fn toggle_ponder(&mut self) {
        self.toggle_ponder_quiet(false);
    }

    pub fn toggle_ponder_quiet(&mut self, quiet: bool) {
        self.pondering = !self.pondering;
        if self.pondering {
            if !quiet {
                self.aids.top = true;
            }
            self.say("", false);
        }
        self.ponder_now();
    }

    pub fn ponder_now(&mut self) {
        if !self.pondering {
            if let Some(an) = &self.analyzer {
                an.engine.stop_pondering();
            }
            return;
        }
        if self.ai_job.is_some() || (self.analyzer.is_none() && !self.start_engine()) {
            return;
        }
        let cur = self.game.current;
        let region = self.query_region().0;
        if let Some(an) = &self.analyzer {
            let o = QueryOptions { ponder: true, priority: PRIORITY_EXTRA_ANALYSIS, region_of_interest: region, time_limit: false, ..Default::default() };
            let _ = an.engine.request_analysis(&mut self.game.tree, cur, &o);
        }
    }
}

impl App {
    pub fn analyze_extra(&mut self) {
        if self.analyzer.is_none() && !self.start_engine() {
            return;
        }
        let cur = self.game.current;
        let max_visits = self.cfg.f("engine/max_visits", self.visits as f64) as i64;
        let (o, msg) = go::extra::plan_more(&self.game, max_visits, self.query_region().0);
        if let Some(an) = &self.analyzer {
            let _ = an.engine.request_analysis(&mut self.game.tree, cur, &o);
        }
        self.say(msg, false);
    }

    pub fn analyze_mode(&mut self, mode: ExtraMode) -> usize {
        if self.analyzer.is_none() && !self.start_engine() {
            return 0;
        }
        let cur = self.game.current;
        let fast = self.analyzer.as_ref().and_then(|a| a.engine.config.fast_visits).unwrap_or(25);
        match plan_extra(&self.game, mode, fast, &Fixes::ALL) {
            Ok(plan) => {
                let n = plan.queries.len();
                if let Some(an) = &self.analyzer {
                    for o in &plan.queries {
                        let _ = an.engine.request_analysis(&mut self.game.tree, cur, o);
                    }
                }
                if let Some(s) = plan.status {
                    self.say(s, false);
                }
                n
            }
            Err(e) => {
                self.say(format!("{}: {}", go::i18n::tr("analysis:extra"), e.python_name()), true);
                0
            }
        }
    }

    pub fn query_region(&self) -> (Option<[i32; 4]>, bool) {
        match (self.roi, self.learn_region()) {
            (Some(r), _) => (Some(r), false),
            (None, l) => (l, true),
        }
    }

    pub fn wheel(&mut self, delta_y: f32) {
        self.wheel_acc += delta_y as i32;
        while self.wheel_acc.abs() >= WHEEL_NOTCH {
            let away = self.wheel_acc > 0;
            self.wheel_acc -= if away { WHEEL_NOTCH } else { -WHEEL_NOTCH };
            if self.pv.is_some() {
                self.pv_wheel(if away { -1.0 } else { 1.0 });
            } else {
                self.nav(if away { -1 } else { 1 });
            }
        }
    }

    pub fn select_box(&mut self) {
        self.selecting_roi = true;
        self.roi_sel = None;
        self.say(go::i18n::tr("analysis:region:start"), false);
    }

    pub fn roi_pointer(&mut self, phase: i32, col: i32, row: i32) {
        if !self.selecting_roi {
            return;
        }
        let (bx, by) = self.game.board_size().unwrap_or((19, 19));
        let rot = self.rotation % 4;
        let (cols, rows) = if rot % 2 == 1 { (by, bx) } else { (bx, by) };
        let (x, y) = crate::view::from_display(rot, (bx, by), col.clamp(0, cols - 1), row.clamp(0, rows - 1));
        match phase {
            0 => self.roi_sel = Some([x, x, y, y]),
            1 => match self.roi_sel.as_mut() {
                Some(r) => {
                    r[1] = x;
                    r[3] = y;
                }
                None => self.roi_sel = Some([x, x, y, y]),
            },
            _ => {
                if let Some(r) = self.roi_sel.take() {
                    self.set_roi(r);
                    self.selecting_roi = false;
                }
            }
        }
    }

    pub fn set_roi(&mut self, r: [i32; 4]) {
        let size = self.game.board_size().unwrap_or((19, 19));
        self.roi = go::extra::normalize_region(r, size);
        self.status.clear();
    }

    pub fn analyze_game(&mut self, visits: i64, move_range: Option<(i64, i64)>, mistakes_only: bool) {
        if self.analyzer.is_none() && !self.start_engine() {
            return;
        }
        let thr = self.cfg.trainer_thresholds();
        let threshold = thr.len().checked_sub(4).and_then(|i| thr.get(i)).copied().unwrap_or(3.0);
        let region = self.learn_region();
        let mut stack = vec![go::sgf::Tree::ROOT];
        let mut nodes = vec![];
        while let Some(n) = stack.pop() {
            nodes.push(n);
            stack.extend(self.game.tree.node(n).children.iter().rev().copied());
        }
        let mut sent = 0;
        for n in nodes {
            let t = &self.game.tree;
            let max_loss = std::iter::once(n).chain(t.node(n).children.iter().copied()).map(|x| t.points_lost(x).ok().flatten().unwrap_or(0.0)).fold(f64::MIN, f64::max);
            if mistakes_only && max_loss <= threshold {
                continue;
            }
            if let Some((a, b)) = move_range {
                let d = t.depth(n).unwrap_or(0) as i64 - 1;
                if d < a || d > b {
                    continue;
                }
            }
            if let Some(an) = &self.analyzer {
                let o = QueryOptions { visits: Some(visits), priority: -1_000_000, region_of_interest: region, time_limit: false, report_every: None, ..Default::default() };
                let _ = an.engine.request_analysis(&mut self.game.tree, n, &o);
                sent += 1;
            }
        }
        let msg = match move_range {
            None => go::i18n::trf("game re-analysis", &[("visits", go::i18n::Arg::I(visits))]),
            Some((a, b)) => go::i18n::trf("move range analysis", &[("start_move", go::i18n::Arg::I(a)), ("end_move", go::i18n::Arg::I(b)), ("visits", go::i18n::Arg::I(visits))]),
        };
        self.say(format!("{msg} ({sent} positions)"), false);
    }
}
