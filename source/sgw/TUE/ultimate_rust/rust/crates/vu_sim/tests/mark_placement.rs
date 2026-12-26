// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use vu_sim::match_::consts::DT;
use vu_sim::match_::{Match, Phase};

pub fn view_match(seed: i64, pickup: bool) -> Match {
    let mut m = Match::new(seed, -1);
    m.async_ai = false;
    m.natural_wind = true;
    m.adapt_d = true;
    m.def_model = true;
    m.cont_cuts = true;
    m.set_qualities(true);
    m.set_real_pace(true);
    m.realism_1217 = true;
    m.zonebeat = true;
    m.ez_rules = true;
    m.zonec = true;
    m.apply_wind_setting();
    if pickup {
        m.start_pickup(false);
        m.apply_wind_setting();
    }
    m
}

#[derive(Default, Debug, Clone)]
pub struct Mp {
    pub n: i64,
    pub behind: i64,
    pub behind6: i64,
    pub goal_behind: i64,
    pub why: std::collections::BTreeMap<String, i64>,
    pub dist_sum: f64,
    pub dist_out: i64,
    pub runs: i64,
    pub run_secs: f64,
    pub run_max: f64,
    pub zone_n: i64,
    pub zone_behind: i64,
    pub holds: i64,
    pub plain_dist: f64,
    pub plain_n: i64,
    pub by_hold: [i64; 3],
    pub moving: i64,
    pub force: [i64; 3],
    pub brk: [i64; 3],
    pub faked_force: [i64; 3],
    pub faked_brk: [i64; 3],
    pub rel_open: [i64; 3],
    pub rel_mark: [i64; 3],
}

impl Mp {
    fn add(&mut self, o: &Mp) {
        self.n += o.n;
        self.behind += o.behind;
        self.behind6 += o.behind6;
        self.goal_behind += o.goal_behind;
        for (k, v) in &o.why {
            *self.why.entry(k.clone()).or_default() += v;
        }
        self.dist_sum += o.dist_sum;
        self.dist_out += o.dist_out;
        self.runs += o.runs;
        self.run_secs += o.run_secs;
        self.run_max = self.run_max.max(o.run_max);
        self.zone_n += o.zone_n;
        self.zone_behind += o.zone_behind;
        self.holds += o.holds;
        self.plain_dist += o.plain_dist;
        self.plain_n += o.plain_n;
        for i in 0..3 {
            self.by_hold[i] += o.by_hold[i];
        }
        self.moving += o.moving;
        for i in 0..3 {
            self.force[i] += o.force[i];
            self.brk[i] += o.brk[i];
            self.faked_force[i] += o.faked_force[i];
            self.faked_brk[i] += o.faked_brk[i];
            self.rel_open[i] += o.rel_open[i];
            self.rel_mark[i] += o.rel_mark[i];
        }
    }
    pub fn throws_line(&self) -> String {
        let f = |a: &[i64; 3]| format!("{} thrown, {:.1}% caught, {:.1}% hand blocked", a[0], 100.0 * a[1] as f64 / a[0].max(1) as f64, 100.0 * a[2] as f64 / a[0].max(1) as f64);
        format!("  marked throws: force side {}; break side {} (break share {:.1}%); after a fake: force {}, break {}",
            f(&self.force), f(&self.brk), 100.0 * self.brk[0] as f64 / (self.brk[0] + self.force[0]).max(1) as f64, f(&self.faked_force), f(&self.faked_brk))
            + &format!("; by the release side: open (the force) {}, on the mark's side {}", f(&self.rel_open), f(&self.rel_mark))
    }
    pub fn share(&self) -> f64 {
        self.behind as f64 / (self.n.max(1)) as f64
    }
    pub fn line(&self, name: &str) -> String {
        let pc = |a: i64| 100.0 * a as f64 / self.n.max(1) as f64;
        format!(
            "{name}: {} held ticks in {} holds; behind > 0.15 m {:.1}% (>= 0.6 m {:.1}%), goal behind {:.1}%; mean dist {:.2} m, outside 0.4-1.6 m {:.1}%; behind stretches {} (mean {:.2} s, longest {:.2} s); zone point {} ticks, behind {:.1}%; plain stance {:.2} m; behind by hold 1-2/2-3/3+ s {:?}, moving {}; why {:?}",
            self.n,
            self.holds,
            pc(self.behind),
            pc(self.behind6),
            pc(self.goal_behind),
            self.dist_sum / self.n.max(1) as f64,
            pc(self.dist_out),
            self.runs,
            self.run_secs / self.runs.max(1) as f64,
            self.run_max,
            self.zone_n,
            100.0 * self.zone_behind as f64 / self.zone_n.max(1) as f64,
            self.plain_dist / self.plain_n.max(1) as f64,
            self.by_hold,
            self.moving,
            self.why
        )
    }
}

pub fn run(seed: i64, pickup: bool, cap: f64) -> Mp {
    let mut m = view_match(seed, pickup);
    let mut r = Mp::default();
    let mut run_t = 0.0;
    let mut last_holder = None;
    let mut pend: Option<(usize, bool, i64)> = None;
    let mut rel: Option<bool> = None;
    for _ in 0..(cap / DT) as usize {
        if m.phase == Phase::OVER {
            break;
        }
        let throws0 = m.stats.get("throws", 0).i();
        let blocks0 = m.stats.get("blocks", 0).i();
        let off0 = m.offence;
        let fakes0 = m.hold_fakes;
        let marked0 = m.phase == Phase::HOLD && m.defence[(1 - m.offence) as usize] == "person" && m.holder.is_some() && {
            let h = m.holder.unwrap();
            match m.marker_() {
                Some(k) => m.pl[k].pos.distance_to(m.pl[h].pos) < 3.0 && !m.mark_off(),
                None => false,
            }
        };
        let was = m.phase;
        let ms_z = if marked0 { m.mark_side().z as f64 } else { 0.0 };
        let right_z = (vu_gd::Vec3::new(m.dir[m.offence as usize] as f64, 0.0, 0.0).cross(vu_gd::Vec3::UP)).z as f64;
        let hand0 = m.holder.map_or(1.0, |h| m.pl[h].hand());
        m.step(DT);
        if m.stats.get("throws", 0).i() > throws0 && marked0 && !m.is_pull {
            let blocked = m.stats.get("blocks", 0).i() > blocks0 && m.phase != Phase::FLIGHT;
            let side = if m.last_break { 1 } else { 0 };
            pend = Some((side, fakes0 > 0, off0));
            let kind = m.release.as_ref().map(|r| r.borrow().kind.clone()).unwrap_or_default();
            let ks = vu_sim::throw_solver::kinds(&kind).map_or(0.0, |k| k[4] * hand0);
            let on_mark = ms_z.abs() < 0.1 || right_z * ks.signum() * ms_z > 0.0;
            rel = Some(on_mark);
            let ra = if on_mark { &mut r.rel_mark } else { &mut r.rel_open };
            ra[0] += 1;
            if m.stats.get("blocks", 0).i() > blocks0 && m.phase != Phase::FLIGHT {
                ra[2] += 1;
                rel = None;
            }
            let mut bump = |r: &mut Mp, i: usize| {
                let a = match (side, fakes0 > 0) {
                    (0, _) => &mut r.force,
                    _ => &mut r.brk,
                };
                a[i] += 1;
                if fakes0 > 0 {
                    let b = if side == 0 { &mut r.faked_force } else { &mut r.faked_brk };
                    b[i] += 1;
                }
            };
            bump(&mut r, 0);
            if blocked {
                bump(&mut r, 2);
                pend = None;
            }
        }
        if was == Phase::FLIGHT && m.phase != Phase::FLIGHT {
            if let Some((side, faked, off)) = pend.take() {
                if m.holder.is_some_and(|h| m.pl[h].team == off) && m.offence == off {
                    let a = if side == 0 { &mut r.force } else { &mut r.brk };
                    a[1] += 1;
                    if let Some(on_mark) = rel.take() {
                        let ra = if on_mark { &mut r.rel_mark } else { &mut r.rel_open };
                        ra[1] += 1;
                    }
                    if faked {
                        let b = if side == 0 { &mut r.faked_force } else { &mut r.faked_brk };
                        b[1] += 1;
                    }
                }
            }
        }
        let held = m.phase == Phase::HOLD && m.holder.is_some();
        if !held || m.holder != last_holder {
            if run_t > 0.0 {
                r.runs += 1;
                r.run_secs += run_t;
                r.run_max = r.run_max.max(run_t);
                run_t = 0.0;
            }
            if held {
                r.holds += 1;
            }
            last_holder = if held { m.holder } else { None };
        }
        if !held || m.hold_time <= 1.0 {
            continue;
        }
        let h = m.holder.unwrap();
        let Some(k) = m.marker_() else { continue };
        let hp = m.pl[h].pos;
        let kp = m.pl[k].pos;
        let dist = ((kp.x as f64 - hp.x as f64).powi(2) + (kp.z as f64 - hp.z as f64).powi(2)).sqrt();
        if dist > 3.0 {
            continue;
        }
        let d = m.dir[m.offence as usize] as f64;
        let ahead = (kp.x as f64 - hp.x as f64) * d;
        let zone = m.defence[(1 - m.offence) as usize] == "zone";
        if zone {
            r.zone_n += 1;
            if ahead < -0.15 {
                r.zone_behind += 1;
                if std::env::var_os("MP_ZDUMP").is_some() && ((m.clock / DT).round() as i64 % 60) == 0 {
                    let g = m.pl[k].goal;
                    eprintln!("zone seed {seed} t {:.1} hold {:.1} role {} zrole {} ahead {:+.2} dist {:.2} goal_ahead {:+.2} v {:.2} hz {:.1}",
                        m.clock, m.hold_time, m.pl[k].role, m.pl[k].zone_role, ahead, dist, (g.x as f64 - hp.x as f64) * d, m.pl[k].vel.length(), hp.z);
                }
            }
            continue;
        }
        r.n += 1;
        r.dist_sum += dist;
        if !(0.4..=1.6).contains(&dist) {
            r.dist_out += 1;
        }
        let gahead = (m.pl[k].goal.x as f64 - hp.x as f64) * d;
        if gahead < -0.15 {
            r.goal_behind += 1;
        }
        if m.mark_pose_now().is_empty() {
            r.plain_dist += dist;
            r.plain_n += 1;
        }
        if ahead < -0.15 {
            r.behind += 1;
            run_t += DT;
            if std::env::var_os("MP_DUMP").is_some() && m.hold_time > 2.0 && ((m.clock / DT).round() as i64 % 30) == 0 {
                let g = m.pl[k].goal;
                let pose = m.mark_pose_now();
                eprintln!("seed {seed} t {:.1} hold {:.1} ahead {:+.2} dist {:.2} goal_ahead {:+.2} goal_far {:.2} v {:.2} sprint {} bitten '{}' pose '{}' faking {:.2} pivot ({:.2},{:.2}) ang {:.2} hvel {:.2}",
                    m.clock, m.hold_time, ahead, dist, gahead, g.distance_to(kp), m.pl[k].vel.length(), m.pl[k].sprint, m.bitten, pose, m.faking, m.pivot.x, m.pivot.z, m.pivot_ang, m.pl[h].vel.length());
            }
            r.by_hold[if m.hold_time < 2.0 { 0 } else if m.hold_time < 3.0 { 1 } else { 2 }] += 1;
            if m.pl[k].vel.length() > 1.0 {
                r.moving += 1;
            }
            if ahead <= -0.6 {
                r.behind6 += 1;
            }
            let mt = m.pl[k].team;
            let dl = m.leaning(mt, "dump");
            let mut why = Vec::new();
            if dl > 0.0 {
                why.push(format!("dump{:.1}", dl));
            }
            if m.bitten == "lunge" {
                why.push("lunge".into());
            }
            let pose = m.mark_pose_now();
            if !pose.is_empty() {
                why.push(pose);
            }
            if gahead >= -0.15 {
                why.push("lag".into());
            }
            if m.pivot_ang != 0.0 {
                why.push("pivot".into());
            }
            if m.pl[h].pos.x.abs() as f64 > vu_sim::field::pitch_goal() {
                why.push("endzone".into());
            }
            let key = if why.is_empty() { "other".to_string() } else { why.join("+") };
            *r.why.entry(key).or_default() += 1;
        } else if run_t > 0.0 {
            r.runs += 1;
            r.run_secs += run_t;
            r.run_max = r.run_max.max(run_t);
            run_t = 0.0;
        }
    }
    r
}

pub fn runs(pickup: bool, seeds: i64, s0: i64, cap: f64) -> Mp {
    let n = std::env::var("MP_THREADS").ok().and_then(|v| v.parse().ok()).unwrap_or(3usize);
    let next = std::sync::atomic::AtomicI64::new(s0);
    let out = std::sync::Mutex::new(Mp::default());
    std::thread::scope(|sc| {
        for _ in 0..n {
            sc.spawn(|| loop {
                let s = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                if s >= s0 + seeds {
                    break;
                }
                let r = run(s, pickup, cap);
                out.lock().unwrap().add(&r);
            });
        }
    });
    out.into_inner().unwrap()
}

fn env_i(k: &str, d: i64) -> i64 {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

#[test]
#[ignore]
fn mark_place_table() {
    vu_sim::fixes::enable_from_env();
    let seeds = env_i("MP_SEEDS", 40);
    let cap = env_i("MP_SECS", 600) as f64;
    for (pickup, name) in [(true, "pickup"), (false, "match")] {
        let t = runs(pickup, seeds, 1, cap);
        eprintln!("{}", t.line(name));
        eprintln!("{}", t.throws_line());
    }
}
