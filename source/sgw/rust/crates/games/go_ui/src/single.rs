// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::ai_constants::{AI_HUMAN, AI_RANK, AI_STRATEGIES};
use go::sgf::Colour;
use serde_json::json;

use crate::play::idx;
use crate::settings::Config;
use crate::App;

pub fn board_section(single: bool) -> &'static str {
    if single { "single" } else { "game" }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SingleSpec {
    pub size: String,
    pub komi: f64,
    pub handicap: i64,
    pub rules: String,
    pub teaching: bool,
    pub ai: String,
}

impl SingleSpec {
    pub fn from_cfg(cfg: &Config) -> SingleSpec {
        let size = cfg.s("single/size", "7");
        let ok = size.split(':').count() <= 2 && size.split(':').all(|p| p.trim().parse::<i32>().is_ok_and(|v| (2..=19).contains(&v)));
        let ai = cfg.s("single/ai", AI_HUMAN);
        SingleSpec {
            size: if ok { size } else { "7".into() },
            komi: cfg.f("single/komi", 7.5),
            handicap: (cfg.f("single/handicap", 0.0) as i64).clamp(0, 9),
            rules: cfg.s("single/rules", "japanese"),
            teaching: cfg.b("single/teaching", true),
            ai: if AI_STRATEGIES.contains(&ai.as_str()) { ai } else { AI_HUMAN.into() },
        }
    }
}

impl App {
    pub fn is_single(&self) -> bool {
        self.players[0].ai != self.players[1].ai
    }

    pub(crate) fn single_strategy(&mut self, wanted: &str) -> String {
        if wanted != AI_HUMAN || !self.engine_allowed {
            return wanted.to_string();
        }
        let engine_cfg = self.cfg.data.get("engine").and_then(|v| v.as_object()).cloned();
        match crate::engine::discover_with(self.use_py_config, engine_cfg.as_ref()) {
            Ok(p) if p.human_model.as_deref().is_none_or(|h| !std::path::Path::new(h).is_file()) => {
                self.say("The human-like opponent needs KataGo's human model file, which is missing: the rank-calibrated opponent plays instead.", true);
                AI_RANK.to_string()
            }
            _ => wanted.to_string(),
        }
    }

    pub fn start_single(&mut self, human: Colour) -> Result<(), String> {
        let spec = SingleSpec::from_cfg(&self.cfg);
        let strategy = self.single_strategy(&spec.ai);
        {
            let me = &mut self.players[idx(human)];
            me.ai = false;
            me.teaching = spec.teaching;
            let it = &mut self.players[idx(human.opponent())];
            it.ai = true;
            it.teaching = false;
            it.strategy = strategy;
        }
        self.start_game_sz(&spec.size, &format!("{}", spec.komi), spec.handicap, &spec.rules, false)?;
        self.after_player_change();
        Ok(())
    }

    pub fn remember_single_sides(&mut self) {
        if !self.is_single() {
            return;
        }
        let human = self.players.iter().find(|p| !p.ai).map(|p| p.teaching).unwrap_or(true);
        let ai = self.players.iter().find(|p| p.ai).map(|p| p.strategy.clone()).unwrap_or_else(|| AI_HUMAN.into());
        self.cfg.set("single/teaching", json!(human));
        self.cfg.set("single/ai", json!(ai));
        let _ = self.cfg.save();
    }
}
