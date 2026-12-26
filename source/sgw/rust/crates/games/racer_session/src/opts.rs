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

#[cfg(test)]
mod tests {
    use super::*;
    fn rc() -> RaceCfg {
        RaceCfg { is_race: true, laps_r: 3, countdown: 0.0, hold_start: true, start_arm: false, arm_after: 0.0, arm_key: 0.0, practice_sec: 900.0, smoke_hold: 0.0, head_start: 0.0,
            inc_on: true, inc_limit: 15, inc_every: 7, inc_max: 35, bf_laps: 3, dt_kmh: 80.0, seq_s: 2.0, ail_total: 5000.0, cl_total: 5000.0, do_qual: false, s0_t: 0.0, s0_laps: 0, s0_s: 0.0, nai: 6 }
    }
    #[test]
    fn practice_is_a_free_session() {
        let mut r = rc();
        SessionOpts { practice: true, ..Default::default() }.apply_to_race(&mut r);
        assert!(!r.is_race && !r.hold_start && !r.do_qual && !r.inc_on && r.laps_r == PRACTICE_LAPS);
    }
    #[test]
    fn qualifying_is_a_race_with_a_practice_phase() {
        let mut r = rc();
        SessionOpts { qual: true, practice_sec: Some(60.0), inc_limit: Some(20), inc_max: Some(50), ..Default::default() }.apply_to_race(&mut r);
        assert!(r.is_race && r.do_qual && r.hold_start && r.practice_sec == 60.0 && r.inc_limit == 20 && r.inc_max == 50 && r.laps_r == 3);
        let mut solo = rc(); solo.nai = 0;
        SessionOpts { qual: true, ..Default::default() }.apply_to_race(&mut solo);
        assert!(!solo.do_qual);
    }
    #[test]
    fn defaults_change_nothing() {
        let (mut r, r0) = (rc(), rc());
        SessionOpts::default().apply_to_race(&mut r);
        assert_eq!(format!("{r:?}"), format!("{r0:?}"));
    }
    #[test]
    fn modern_tyres_are_the_default_and_period_is_still_there() {
        assert!(SessionOpts::default().radial55);
        assert_eq!(radial55_from_tyre(None), Ok(true));
        for t in ["modern", "radial", "Modern"] { assert_eq!(radial55_from_tyre(Some(t)), Ok(true), "{t}"); }
        for t in ["period", "crossply", "cross-ply", "Period"] { assert_eq!(radial55_from_tyre(Some(t)), Ok(false), "{t}"); }
        assert!(radial55_from_tyre(Some("slick")).is_err());
    }
    #[test]
    fn aggression_moves_every_driver_by_the_knob_and_keeps_their_offsets() {
        let mut c = Cfg { m: Default::default() };
        c.m.insert("RAI_AGGR".into(), json!(0.5)); c.m.insert("RAI_AGGR_CAR".into(), json!([0.7, 0.35, 0.3]));
        SessionOpts { aggression: Some(0.9), ..Default::default() }.apply_to_cfg(&mut c).unwrap();
        let v = c.vf("RAI_AGGR_CAR");
        assert_eq!(c.f("RAI_AGGR"), 0.9);
        assert!((v[0] - 1.0).abs() < 1e-12 && (v[1] - 0.75).abs() < 1e-12 && (v[2] - 0.7).abs() < 1e-12, "{v:?}");
    }
    #[test]
    fn the_simple_style_turns_the_passing_moves_off_and_keeps_the_following() {
        let pack = || { let mut c = Cfg { m: Default::default() }; c.m.insert("RAI_PASS".into(), json!(true)); c.m.insert("RAI_FOLLOW".into(), json!(true)); c };
        let mut c = pack();
        SessionOpts { simple_ai: true, ..Default::default() }.apply_to_cfg(&mut c).unwrap();
        assert!(!c.b("RAI_PASS") && c.b("RAI_FOLLOW") && c.b("RAI_SIMPLE"));
        let mut c = pack();
        SessionOpts::default().apply_to_cfg(&mut c).unwrap();
        assert!(c.b("RAI_PASS") && c.b("RAI_FOLLOW"), "full: the pack's Racecraft field");
    }
}

#[cfg(test)]
mod fit_tests {
    use super::*;
    #[test]
    fn the_fit_without_the_packs_profile_constants_gives_the_packs_engine_scale() {
        let dir = std::env::var("RACER_START_DIR").unwrap_or_else(|_| format!("{}/sgw/out/r3-loop/start", std::env::var("HOME").unwrap_or_default()));
        let mut n = 0;
        for (t, tol) in [("monza", 1e-9), ("watglen", 2e-3), ("zandvort", 2e-3), ("nurburg", 2e-3), ("spa67", 2e-3)] {
            let p = std::path::Path::new(&dir).join(format!("{t}.cfg.json"));
            if !p.exists() { eprintln!("{t}: no pack, skipped"); continue; }
            let c = Cfg::load(&p).unwrap(); let want = c.f("RAI_ENGK");
            let (k60, lap60) = fit_engk(&c, 60.0);
            let (k100, lap100) = fit_engk(&c, 100.0);
            let (k80, lap80) = fit_engk(&c, 80.0);
            eprintln!("{t}: pack {want:.9}, fit {k60:.9} (lap {lap60:.2} s); 80 %: {k80:.4} ({lap80:.2} s); 100 %: {k100:.4} ({lap100:.2} s)");
            assert!((k60 - want).abs() <= tol * want, "{t}: {k60} against the pack's {want}");
            assert!(k100 == 1.0 && k60 < k80 && k80 < k100 && lap100 < lap80 && lap80 < lap60, "{t}: a stronger field is faster");
            n += 1;
        }
        assert!(n > 0);
    }

    #[test]
    fn the_fit_matches_julias_dumps_at_other_strengths() {
        let dir = std::env::var("RACER_PACE_DUMPS").unwrap_or_else(|_| format!("{}/sgw/out/r3-glue", std::env::var("HOME").unwrap_or_default()));
        let mut n = 0;
        for stem in ["d5_nurburgring", "d5_zandvoort", "d5_spa", "g2"] {
            let p = std::path::Path::new(&dir).join(format!("{stem}.cfg.json"));
            if !p.exists() { eprintln!("{stem}: no dump, skipped"); continue; }
            let c = Cfg::load(&p).unwrap();
            let (k, lap) = fit_engk(&c, c.f("AI_PCT"));
            eprintln!("{stem}: {} %: Julia {:.12}, Rust {k:.12} (field lap {lap:.2} s)", c.f("AI_PCT"), c.f("RAI_ENGK"));
            assert_eq!(k.to_bits(), c.f("RAI_ENGK").to_bits(), "{stem}");
            n += 1;
        }
        assert!(n > 0, "no Julia dump found (RACER_PACE_DUMPS)");
    }
}
