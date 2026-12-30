// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_ai::cfg::Cfg;
use racer_race::input::Cfg as RaceCfg;
use serde_json::json;

pub const PRACTICE_LAPS: i64 = 1_000_000;

#[derive(Clone, Debug, PartialEq)]
pub struct SessionOpts {
    pub practice: bool,
    pub qual: bool,
    pub practice_sec: Option<f64>,
    pub ai_pct: Option<f64>,
    pub aggression: Option<f64>,
    pub simple_ai: bool,
    pub inc_limit: Option<i64>,
    pub inc_max: Option<i64>,
    pub compat: Option<racer_race::Compat>,
    pub no_stall_start: bool,
    pub wet: u8,
    pub radial55: bool,
    pub field_car: Option<String>,
    pub field_skip: Vec<String>,
    pub pit_repairs: racer_race::pit::PitRepairs,
}
impl Default for SessionOpts {
    fn default() -> SessionOpts { SessionOpts { practice: false, qual: false, practice_sec: None, ai_pct: None, aggression: None, simple_ai: false, inc_limit: None, inc_max: None, compat: None, no_stall_start: false, wet: 1, radial55: true, field_car: None, field_skip: Vec::new(), pit_repairs: Default::default() } }
}

pub fn fit_engk(c: &Cfg, pct: f64) -> (f64, f64) {
    let mut fc = Cfg { m: c.m.clone() }; fc.add_profile_defaults();
    let rc = racer_ai::racecraft::Rc::new(&fc);
    let pr = racer_ai::profile::Prof::from_cfg(&fc);
    let fit = racer_ai::pace::Fit { ai_pct: pct, power: c.f("RAI_POWER"), amax_plan: c.f("RAI_AMAX_PLAN"), brake_plan: c.f("RAI_BRAKE_PLAN"),
        set_grip: c.f("RAI_SET_GRIP"), plan_max: c.f("RAI_PLAN_MAX"), gamma: 1.31 };
    (racer_ai::pace::engfit(&pr, &rc.line, &fit), racer_ai::pace::target_lap(&pr, &rc.line, &fit))
}

pub fn radial55_from_tyre(t: Option<&str>) -> Result<bool, String> {
    match t.map(|t| t.trim().to_ascii_lowercase()).as_deref() {
        None | Some("modern") | Some("radial") => Ok(true),
        Some("period") | Some("crossply") | Some("cross-ply") => Ok(false),
        Some(t) => Err(format!("--tyre {t}: modern (radial, the default) or period (crossply)")),
    }
}

impl SessionOpts {
    pub fn clamped_pct(p: f64) -> f64 { p.clamp(30.0, 200.0) }

    pub fn apply_to_cfg(&self, c: &mut Cfg) -> Result<f64, String> {
        if let Some(a) = self.aggression {
            let a = a.clamp(0.0, 1.0);
            let (old, car) = (c.f("RAI_AGGR"), c.vf("RAI_AGGR_CAR"));
            let new: Vec<f64> = car.iter().map(|x| (a + (x - old)).clamp(0.0, 1.0)).collect();
            c.m.insert("RAI_AGGR".into(), json!(a));
            c.m.insert("RAI_AGGR_CAR".into(), json!(new));
        }
        if self.simple_ai {
            c.m.insert("RAI_PASS".into(), json!(false));
            c.m.insert("RAI_FOLLOW".into(), json!(true));
            c.m.insert("RAI_SIMPLE".into(), json!(true));
        }
        let mut lap = f64::NAN;
        let want_lap = self.qual || self.ai_pct.is_some();
        if want_lap {
            let pack = c.f("AI_PCT");
            let pct = self.ai_pct.map(Self::clamped_pct).unwrap_or(pack);
            let (k, tgt) = fit_engk(c, pct);
            lap = tgt / if c.has("WETNESS") { crate::wet::wet_pace(c.f("WETNESS") as u8) } else { 1.0 };
            if self.ai_pct.is_some() && pct != pack {
                let ap = racer_ai::pace::amax_paced(pct, c.f("RAI_SET_GRIP"), c.f("RAI_PLAN_MAX"));
                c.m.insert("AI_PCT".into(), json!(pct));
                c.m.insert("RAI_AMAX_PACED".into(), json!(ap));
                c.m.insert("RAI_BRAKE_PACED".into(), json!(racer_ai::pace::brake_paced(ap)));
                c.m.insert("RAI_ENGK".into(), json!(k));
            }
        }
        Ok(lap)
    }

    pub fn apply_to_race(&self, r: &mut RaceCfg) {
        if let Some(l) = self.inc_limit { r.inc_limit = l; }
        if let Some(m) = self.inc_max { r.inc_max = m; }
        if self.practice {
            r.is_race = false; r.do_qual = false; r.hold_start = false; r.laps_r = PRACTICE_LAPS; r.inc_on = false;
        } else if self.qual && r.nai > 0 {
            r.do_qual = true; r.hold_start = true;
            if let Some(s) = self.practice_sec { r.practice_sec = s; }
        } else { r.do_qual = false; }
    }
}

