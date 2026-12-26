// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use std::collections::BTreeMap;
use vu_gd::Vec3;
use vu_sim::match_::bundle::BUNDLE_27;
use vu_sim::match_::consts::*;
use vu_sim::match_::{Match, Phase};
use vu_sim::throw_bundle as tb;
use vu_sim::var::Dict;

fn env_i(k: &str, d: i64) -> i64 {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Human {
    None,
    Both,
}

pub fn view_match(seed: i64, pickup: bool, human: Human) -> Match {
    let mut m = Match::new(seed, if human == Human::None { -1 } else { 0 });
    m.async_ai = false;
    m.natural_wind = true;
    m.adapt_d = true;
    m.def_model = true;
    m.cont_cuts = true;
    m.pk_mix = true;
    m.def_by_stick = true;
    m.own_want = true;
    m.auto_def = [true, false];
    m.set_qualities(true);
    m.set_real_pace(true);
    m.realism_1217 = !std::env::var("RS_ORIG").is_ok_and(|v| v == "1");
    m.zonebeat = m.realism_1217;
    m.ez_rules = !std::env::var("RS_EZ").is_ok_and(|v| v == "0");
    m.zonec = m.zonebeat && !std::env::var("RS_ZC").is_ok_and(|v| v == "0");
    m.jv = !std::env::var("RS_JV").is_ok_and(|v| v == "0");
    m.tv_rule = !std::env::var("RS_TV").is_ok_and(|v| v == "0");
    m.apply_wind_setting();
    if pickup {
        m.start_pickup(false);
        m.apply_wind_setting();
    }
    m
}

#[derive(Clone, Debug, Default)]
pub struct Aerial {
    pub near: usize,
    pub reach: usize,
    pub jumped_d: usize,
    pub recv_jumped: bool,
    pub won: &'static str,
    pub how: String,
    pub human_d: bool,
    pub y_end: f64,
    pub r_end: f64,
    pub d_end: f64,
    pub d_air_end: bool,
    pub sim_contest: bool,
    pub jb: &'static str,
    pub jb_d: f64,
    pub kind: String,
    pub by_human: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Out {
    pub games: i64,
    pub points: i64,
    pub throws: i64,
    pub catches: i64,
    pub turnovers: i64,
    pub zone_poss: i64,
    pub poss: i64,
    pub aerials: Vec<Aerial>,
    pub why_not: BTreeMap<String, i64>,
    pub seq: [Vec<(String, bool)>; 2],
    pub rows: BTreeMap<String, i64>,
    pub repeats: i64,
    pub gaps: BTreeMap<usize, i64>,
    pub cands: BTreeMap<usize, i64>,
    pub topups: i64,
    pub draws: i64,
    pub lru: i64,
    pub read_fallback: i64,
    pub contested: i64,
    pub contest_recv: i64,
    pub contest_block: i64,
    pub contest_int: i64,
    pub human_jumps: i64,
    pub jb_low: i64,
    pub d_how: BTreeMap<String, i64>,
    pub causes: BTreeMap<String, i64>,
    pub jb_out: BTreeMap<String, i64>,
    pub jb_over: BTreeMap<String, i64>,
    pub jb_alone: i64,
    pub jb_went: i64,
    pub jb_sky: i64,
    pub look: BTreeMap<String, [i64; 5]>,
}

impl Out {
    pub fn add(&mut self, o: &Out) {
        self.games += o.games;
        self.points += o.points;
        self.throws += o.throws;
        self.catches += o.catches;
        self.turnovers += o.turnovers;
        self.zone_poss += o.zone_poss;
        self.poss += o.poss;
        self.aerials.extend(o.aerials.iter().cloned());
        for (k, v) in &o.why_not {
            *self.why_not.entry(k.clone()).or_default() += v;
        }
        for (k, v) in &o.rows {
            *self.rows.entry(k.clone()).or_default() += v;
        }
        for (k, v) in &o.look {
            let e = self.look.entry(k.clone()).or_default();
            for i in 0..5 {
                e[i] += v[i];
            }
        }
        self.repeats += o.repeats;
        for (k, v) in &o.gaps {
            *self.gaps.entry(*k).or_default() += v;
        }
        for (k, v) in &o.cands {
            *self.cands.entry(*k).or_default() += v;
        }
        self.topups += o.topups;
        self.draws += o.draws;
        self.lru += o.lru;
        self.read_fallback += o.read_fallback;
        self.contested += o.contested;
        self.contest_recv += o.contest_recv;
        self.contest_block += o.contest_block;
        self.contest_int += o.contest_int;
        self.human_jumps += o.human_jumps;
        self.jb_low += o.jb_low;
        for (k, v) in &o.d_how {
            *self.d_how.entry(k.clone()).or_default() += v;
        }
        for (k, v) in &o.causes {
            *self.causes.entry(k.clone()).or_default() += v;
        }
        for (k, v) in &o.jb_out {
            *self.jb_out.entry(k.clone()).or_default() += v;
        }
        for (k, v) in &o.jb_over {
            *self.jb_over.entry(k.clone()).or_default() += v;
        }
        self.jb_alone += o.jb_alone;
        self.jb_went += o.jb_went;
        self.jb_sky += o.jb_sky;
    }

    pub fn jb_table(&self, name: &str) -> String {
        let a = &self.aerials;
        let n = a.len().max(1) as f64;
        let jumped = a.iter().filter(|x| x.jumped_d > 0).count() as f64;
        let in_reach: Vec<&Aerial> = a.iter().filter(|x| x.reach > 0).collect();
        let jr = in_reach.iter().filter(|x| x.jumped_d > 0).count() as f64 / in_reach.len().max(1) as f64;
        let mut s = format!(
            "{name}: {} games, {} points, completion {:.1} %, turnovers per point {:.2}, zone possessions {:.1} %\n  contested aerials {} ({:.1} a game): a defender jumped {:.1} % (of those with a defender within reach, {}: {:.1} %); the receiver jumped {:.1} %\n",
            self.games,
            self.points,
            100.0 * self.catches as f64 / self.throws.max(1) as f64,
            self.turnovers as f64 / self.points.max(1) as f64,
            100.0 * self.zone_poss as f64 / self.poss.max(1) as f64,
            a.len(),
            a.len() as f64 / self.games.max(1) as f64,
            100.0 * jumped / n,
            in_reach.len(),
            100.0 * jr,
            100.0 * a.iter().filter(|x| x.recv_jumped).count() as f64 / n
        );
        for (lab, lo, hi) in [("1 near", 1, 1), ("2 near", 2, 2), ("3+ near", 3, 99)] {
            let v: Vec<&Aerial> = a.iter().filter(|x| x.near >= lo && x.near <= hi).collect();
            let m = v.len().max(1) as f64;
            let c = |w: &str| v.iter().filter(|x| x.won == w).count() as f64 / m * 100.0;
            s += &format!(
                "  {lab}: {} - receiver {:.1} %, defence {:.1} % (knock-away {:.1}, interception {:.1}), other offence {:.1} %, ground {:.1} %; a defender jumped {:.1} %\n",
                v.len(),
                c("recv"),
                c("block") + c("int"),
                c("block"),
                c("int"),
                c("mate"),
                c("ground"),
                v.iter().filter(|x| x.jumped_d > 0).count() as f64 / m * 100.0
            );
        }
        s += &format!("  overheads (hammer, scoober, blade): the defenders within {} m of where it comes down: {:?}\n", vu_sim::match_::jumpball::JB_ATTACK_HANG, self.jb_over);
        let mut kinds: BTreeMap<(String, bool), Vec<&Aerial>> = BTreeMap::new();
        for x in a {
            kinds.entry((x.kind.clone(), x.by_human)).or_default().push(x);
        }
        for ((k, hu), v) in &kinds {
            let m = v.len().max(1) as f64;
            let jbs: BTreeMap<&str, usize> = v.iter().fold(BTreeMap::new(), |mut acc, x| {
                *acc.entry(x.jb).or_default() += 1;
                acc
            });
            s += &format!(
                "  {k} by {}: {} - a defender jumped {:.1} %, receiver {:.1} %, defence {:.1} %; jump ball {jbs:?}\n",
                if *hu { "the human" } else { "the computer" },
                v.len(),
                v.iter().filter(|x| x.jumped_d > 0).count() as f64 / m * 100.0,
                v.iter().filter(|x| x.won == "recv").count() as f64 / m * 100.0,
                v.iter().filter(|x| x.won == "block" || x.won == "int").count() as f64 / m * 100.0,
            );
        }
        let d = a.iter().filter(|x| x.won == "block" || x.won == "int").count().max(1) as f64;
        s += &format!(
            "  the defence's wins: knock-away {:.1} %, interception {:.1} %\n",
            100.0 * a.iter().filter(|x| x.won == "block").count() as f64 / d,
            100.0 * a.iter().filter(|x| x.won == "int").count() as f64 / d
        );
        let mut hows: BTreeMap<String, i64> = BTreeMap::new();
        for x in a {
            *hows.entry(format!("{}:{}", x.won, x.how)).or_default() += 1;
        }
        s += &format!("  decided by: {hows:?}\n");
        let rw: Vec<&Aerial> = a.iter().filter(|x| x.won == "recv").collect();
        let mean = |v: &Vec<&Aerial>, f: &dyn Fn(&Aerial) -> f64| v.iter().map(|x| f(x)).sum::<f64>() / v.len().max(1) as f64;
        s += &format!(
            "  receiver's wins: disc height at the catch {:.2} m, receiver {:.2} m / nearest defender {:.2} m from it, a defender in the air then {:.1} %, the sim's jump ball {:.1} %; all: the sim's jump ball {:.1} %\n",
            mean(&rw, &|x| x.y_end),
            mean(&rw, &|x| x.r_end),
            mean(&rw, &|x| x.d_end.min(9.0)),
            100.0 * rw.iter().filter(|x| x.d_air_end).count() as f64 / rw.len().max(1) as f64,
            100.0 * rw.iter().filter(|x| x.sim_contest).count() as f64 / rw.len().max(1) as f64,
            100.0 * a.iter().filter(|x| x.sim_contest).count() as f64 / a.len().max(1) as f64
        );
        for j in ["low", "alone", "decided", "none"] {
            let v: Vec<&Aerial> = a.iter().filter(|x| x.jb == j).collect();
            s += &format!(
                "  jumpball.rs {j}: {} (receiver {:.1} %), nearest defender then {:.2} m, at the end {:.2} m\n",
                v.len(),
                100.0 * v.iter().filter(|x| x.won == "recv").count() as f64 / v.len().max(1) as f64,
                mean(&v, &|x| x.jb_d.min(9.0)),
                mean(&v, &|x| x.d_end.min(9.0))
            );
        }
        let mut hb = [[0i64; 2]; 4];
        for x in a.iter().filter(|x| x.won != "ground") {
            let b = [0.6, 1.0, 1.5].iter().position(|&e| x.d_end < e).unwrap_or(3);
            hb[b][0] += 1;
            hb[b][1] += (x.won == "recv" || x.won == "mate") as i64;
        }
        s += &format!(
            "  by the nearest defender's distance at the end (<0.6, 0.6-1.0, 1.0-1.5, >1.5 m): {}\n",
            hb.iter().map(|b| format!("{} ({:.0} % offence)", b[0], 100.0 * b[1] as f64 / b[0].max(1) as f64)).collect::<Vec<_>>().join(", ")
        );
        s += &format!("  near defenders who did not jump, why: {:?}\n", self.why_not);
        let nc = self.contested.max(1) as f64;
        s += &format!(
            "  the sim's jump balls (realism.rs): {} - receiver {:.1} %, knock-away {:.1} %, interception {:.1} %\n",
            self.contested,
            100.0 * self.contest_recv as f64 / nc,
            100.0 * self.contest_block as f64 / nc,
            100.0 * self.contest_int as f64 / nc
        );
        s += &format!(
            "  jumpball.rs: arced passes judged low (under JB_LOW) {}, with no defender in it {}; defenders who went for it {}, their timed jumps {}\n",
            self.jb_low, self.jb_alone, self.jb_went, self.jb_sky
        );
        let pp = self.points.max(1) as f64;
        s += &format!(
            "  per point: the defence's stops {}; turnovers {}\n",
            self.d_how.iter().map(|(k, v)| format!("{k} {:.3}", *v as f64 / pp)).collect::<Vec<_>>().join(", "),
            self.causes.iter().map(|(k, v)| format!("{k} {:.3}", *v as f64 / pp)).collect::<Vec<_>>().join(", ")
        );
        s += &format!("  jumpball.rs: defenders within reach of a jump ball but not in it: {:?}\n", self.jb_out);
        if self.human_jumps > 0 {
            let h: Vec<&Aerial> = a.iter().filter(|x| x.human_d).collect();
            s += &format!(
                "  the human's RT jumps {}; aerials with the human defender up: {} (defence won {:.1} %)\n",
                self.human_jumps,
                h.len(),
                100.0 * h.iter().filter(|x| x.won == "block" || x.won == "int").count() as f64 / h.len().max(1) as f64
            );
        }
        s
    }

    pub fn rows_table(&self) -> String {
        let all: Vec<&str> = BUNDLE_27.iter().copied().chain(["udbh"]).collect();
        let n: i64 = all.iter().map(|r| *self.rows.get(*r).unwrap_or(&0)).sum();
        let mut s = format!(
            "pickup rows: {} computer throws of the {} rows; again within 19 of the team's throws {} ({:.2} %; the sim's own count {}), the read's own throw {}\n",
            n,
            all.len(),
            self.repeats,
            100.0 * self.repeats as f64 / n.max(1) as f64,
            self.lru,
            self.read_fallback
        );
        let d = self.draws.max(1) as f64;
        s += &format!(
            "  the holds' draws {}: candidates {}; topped up from the window {} ({:.1} %)\n",
            self.draws,
            self.cands.iter().map(|(k, v)| format!("{k}: {:.1} %", 100.0 * *v as f64 / d)).collect::<Vec<_>>().join(", "),
            self.topups,
            100.0 * self.topups as f64 / d
        );
        let g: i64 = self.gaps.values().sum();
        s += &format!(
            "  a row's next use, the team's throws between: {}\n",
            self.gaps.iter().map(|(k, v)| format!("{k}{}: {:.1} %", if *k == 30 { "+" } else { "" }, 100.0 * *v as f64 / g.max(1) as f64)).collect::<Vec<_>>().join(", ")
        );
        for r in all {
            let c = *self.rows.get(r).unwrap_or(&0);
            let l = self.look.get(r).copied().unwrap_or_default();
            let k = l[3].max(1) as f64;
            s += &format!(
                "  {r:<18} {c:>6} {:>6.2} %   looks: air bounce {:>5.1} %, banked > 20 deg {:>5.1} %, apex > 4 m {:>5.1} %; flights under 0.45 s {}\n",
                100.0 * c as f64 / n.max(1) as f64,
                100.0 * l[0] as f64 / k,
                100.0 * l[1] as f64 / k,
                100.0 * l[2] as f64 / k,
                l[4]
            );
        }
        for (k, v) in &self.rows {
            if !BUNDLE_27.contains(&k.as_str()) && k != "udbh" {
                s += &format!("  (not a row) {k}: {v}\n");
            }
        }
        s
    }
}

fn human_throw(m: &mut Match, k: u64) -> bool {
    let Some(h) = m.holder else { return false };
    let mates: Vec<usize> = m.teams[m.offence as usize].iter().copied().filter(|&q| q != h && !m.pl[q].benched).collect();
    if mates.is_empty() {
        return false;
    }
    let to = mates[(k as usize) % mates.len()];
    let row = BUNDLE_27[(k as usize / 7) % 27];
    let s = [0.0, 0.25, 0.5, 1.0][(k as usize / 3) % 4];
    let hp = m.pl[h].pos;
    let tp = m.pl[to].pos;
    let side = if (tp.z as f64 - hp.z as f64) * m.dir[m.offence as usize] as f64 > 0.0 { "forehand" } else { "backhand" };
    let ko = tb::opts_for(&tb::row(row), s, side, hp.distance_to(tp));
    let opts: Dict = ko.at(1).dict().duplicate(false);
    opts.set("to", Some(to));
    m.user_throw_opts(tp, &ko.at(0).s(), opts)
}

pub fn run(seed: i64, pickup: bool, human: Human, cap: f64) -> Out {
    let mut m = view_match(seed, pickup, human);
    let mut o = Out { games: 1, ..Default::default() };
    let mut was = m.phase;
    let score0 = m.score[0] + m.score[1];
    let n = m.pl.len();
    let mut near = vec![f64::INFINITY; n];
    let mut at_near: Vec<(f64, bool, bool, bool)> = vec![(0.0, false, false, false); n];
    let mut jumped = vec![false; n];
    let mut apex = 0.0f64;
    let mut off0 = 0i64;
    let mut recv0: Option<usize> = None;
    let mut path_y: Vec<f64> = Vec::new();
    let mut k: u64 = seed as u64 * 7919;
    let mut human_up = false;
    let mut held_since: Option<f64> = None;
    let mut poss_on = false;
    let mut contested0 = 0i64;
    let mut jb0 = (0i64, 0i64, 0i64);
    let mut kind0 = String::new();
    let mut by_human0 = false;
    for _ in 0..(cap / DT) as usize {
        if m.phase == Phase::OVER {
            break;
        }
        if human != Human::None && m.phase == Phase::HOLD && m.holder.is_some() && m.is_human(m.offence) && !m.ai_holds() {
            let t = *held_since.get_or_insert(m.clock);
            if m.clock - t > 1.2 {
                k = k.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                if human_throw(&mut m, k >> 33) {
                    held_since = None;
                }
            }
        } else {
            held_since = None;
        }
        if let (Some(p), Phase::FLIGHT) = (m.human, m.phase) {
            if m.pl[p].team != m.offence && m.pl[p].air <= 0.0 && m.disc.vel.y < 0.0 {
                let d = ((m.pl[p].pos.x - m.disc.pos.x).powi(2) + (m.pl[p].pos.z - m.disc.pos.z).powi(2)).sqrt() as f64;
                let y = m.disc.pos.y as f64;
                if d < 1.4 && (2.0..3.4).contains(&y) && m.human_jump() {
                    o.human_jumps += 1;
                    human_up = true;
                }
            }
        }
        let turns0 = m.stats.get("turnovers", 0).i();
        if was != Phase::FLIGHT {
            contested0 = m.rs.contested;
            jb0 = (m.jb.low, m.jb.alone, m.jb.by_n.iter().map(|b| b[0]).sum::<i64>());
        }
        let dh0 = m.rs.d_how.clone();
        let holder0 = m.holder;
        let ru0 = m.tv.lru_used;
        let rf0 = m.bs.fallback;
        m.step(DT);
        let ph = m.phase;
        if ph == Phase::HOLD && !m.is_pull && !poss_on {
            poss_on = true;
            o.poss += 1;
            if m.defence[(1 - m.offence) as usize] == "zone" {
                o.zone_poss += 1;
            }
        }
        if m.stats.get("turnovers", 0).i() > turns0 || m.score[0] + m.score[1] != score0 + o.points {
            poss_on = false;
        }
        o.lru += m.tv.lru_used - ru0;
        o.read_fallback += m.bs.fallback - rf0;
        if was == Phase::HOLD && ph == Phase::FLIGHT && !m.is_pull {
            o.throws += 1;
            near.iter_mut().for_each(|x| *x = f64::INFINITY);
            jumped.iter_mut().for_each(|x| *x = false);
            human_up = false;
            off0 = m.offence;
            recv0 = m.receiver;
            kind0 = m.release.as_ref().map_or(String::new(), |r| r.borrow().kind.clone());
            by_human0 = holder0.is_some_and(|h| !m.ai_holds_for(h));
            let (ap, ys) = m.release.as_ref().map_or((0.0, vec![]), |r| {
                let b = r.borrow();
                (b.path.iter().map(|e| e.1.y as f64).fold(0.0, f64::max), b.path.iter().map(|e| e.1.y as f64).collect())
            });
            apex = ap;
            path_y = ys;
            let brow = m.bs.last.as_ref().filter(|(w, _)| *w == m.windups).map(|(_, r)| r.clone());
            let comp = brow.is_some() || holder0.is_some_and(|h| m.ai_holds_for(h));
            let row = brow.unwrap_or_else(|| if comp { String::new() } else { m.tv.last_row(off0).unwrap_or_default() });
            if comp && m.bundle_on() {
                *o.rows.entry(row.clone()).or_default() += 1;
                if let Some(r) = m.release.as_ref() {
                    let b = r.borrow();
                    let mut lo = f64::INFINITY;
                    let mut bounce = false;
                    for &y in &path_y {
                        lo = lo.min(y);
                        if y > lo + 0.3 && lo < path_y[0] {
                            bounce = true;
                        }
                    }
                    let st = b.state.clone();
                    let bank = st.map_or(0.0, |s| (s.borrow().normal.y as f64).clamp(-1.0, 1.0).acos().to_degrees()) > 20.0;
                    let e = o.look.entry(row.clone()).or_default();
                    e[0] += bounce as i64;
                    e[1] += bank as i64;
                    e[2] += (apex > 4.0) as i64;
                    e[3] += 1;
                    e[4] += (b.flight_time < 0.45) as i64;
                }
            }
            o.seq[off0 as usize].push((row, comp));
        }
        if ph == Phase::FLIGHT && !m.is_pull && m.disc.time >= DEF_FROM {
            let y = m.disc.pos.y as f64;
            if m.disc.vel.y < 0.0 && (1.5..3.6).contains(&y) {
                for q in m.teams[(1 - off0) as usize].clone() {
                    if m.pl[q].benched {
                        continue;
                    }
                    let d = ((m.pl[q].pos.x - m.disc.pos.x).powi(2) + (m.pl[q].pos.z - m.disc.pos.z).powi(2)).sqrt() as f64;
                    if d < near[q] {
                        near[q] = d;
                        let ku = m.knows_up(Some(q));
                        at_near[q] = (y, ku, d <= JUMP_REACH, m.is_h_(Some(q)));
                    }
                }
            }
            for q in 0..n {
                if m.pl[q].air > 0.0 {
                    jumped[q] = true;
                }
            }
        }
        if was == Phase::FLIGHT && ph != Phase::FLIGHT && !m.is_pull {
            let turned = m.stats.get("turnovers", 0).i() > turns0;
            if !turned && m.holder.is_some_and(|h| m.pl[h].team == off0) {
                o.catches += 1;
            }
            let arced = apex >= 3.0;
            let dteam = m.teams[(1 - off0) as usize].clone();
            let nearq: Vec<usize> = dteam.iter().copied().filter(|&q| near[q] <= 2.0).collect();
            if arced && !nearq.is_empty() {
                let mut how = String::new();
                for (kk, v) in &m.rs.d_how {
                    if *v > *dh0.get(kk).unwrap_or(&0) {
                        how = kk.clone();
                    }
                }
                let won: &'static str = if turned {
                    if how.is_empty() {
                        "ground"
                    } else if how.ends_with(" int") {
                        "int"
                    } else {
                        "block"
                    }
                } else if m.holder.is_some() && m.holder == recv0 {
                    "recv"
                } else if m.holder.is_some_and(|h| m.pl[h].team == off0) {
                    "mate"
                } else {
                    "ground"
                };
                let jd = nearq.iter().filter(|&&q| jumped[q]).count();
                for &q in &nearq {
                    if jumped[q] {
                        continue;
                    }
                    let (y, ku, inr, hu) = at_near[q];
                    let why = if hu {
                        "the human's (RT)"
                    } else if !ku {
                        "does not know it is up"
                    } else if !inr {
                        "never within 1.3 m of it (JUMP_REACH) while it came down"
                    } else if y < JUMP_FROM {
                        "within reach only once it was under 2.0 m (JUMP_FROM)"
                    } else {
                        "in reach, in the band: other"
                    };
                    *o.why_not.entry(why.to_string()).or_default() += 1;
                }
                let fl = |m: &Match, q: usize| ((m.pl[q].pos.x - m.disc.pos.x).powi(2) + (m.pl[q].pos.z - m.disc.pos.z).powi(2)).sqrt() as f64;
                let d_end = nearq.iter().map(|&q| fl(&m, q)).fold(f64::INFINITY, f64::min);
                let r_end = recv0.map_or(f64::INFINITY, |r| fl(&m, r));
                let d_air_end = nearq.iter().any(|&q| m.pl[q].air > 0.0);
                o.aerials.push(Aerial {
                    y_end: m.disc.pos.y as f64,
                    r_end,
                    d_end,
                    d_air_end,
                    sim_contest: m.rs.contested > contested0,
                    jb: if m.jb.low > jb0.0 {
                        "low"
                    } else if m.jb.alone > jb0.1 {
                        "alone"
                    } else if m.jb.by_n.iter().map(|b| b[0]).sum::<i64>() > jb0.2 {
                        "decided"
                    } else {
                        "none"
                    },
                    jb_d: m.jb.last.0,
                    near: nearq.len(),
                    reach: nearq.iter().filter(|&&q| near[q] <= 1.3).count(),
                    jumped_d: jd,
                    recv_jumped: recv0.is_some_and(|r| jumped[r]),
                    won,
                    how,
                    human_d: human_up,
                    kind: kind0.clone(),
                    by_human: by_human0,
                });
            }
        }
        was = ph;
    }
    o.points = m.score[0] + m.score[1] - score0;
    o.turnovers = m.stats.get("turnovers", 0).i();
    o.contested = m.rs.contested;
    o.jb_low = m.jb.low;
    o.d_how = m.rs.d_how.clone();
    for (k, v) in m.stats.items() {
        if let vu_sim::var::Key::S(k) = k {
            if let Some(c) = k.strip_prefix("t_") {
                if !c.starts_with("team") {
                    o.causes.insert(c.to_string(), v.i());
                }
            }
        }
    }
    for (k, v) in &m.jb.out {
        *o.jb_out.entry(k.to_string()).or_default() += v;
    }
    for (k, v) in &m.jb.over {
        *o.jb_over.entry(k.to_string()).or_default() += v;
    }
    o.jb_alone = m.jb.alone;
    o.jb_went = m.jb.went;
    o.jb_sky = m.jb.sky_jumps;
    o.contest_recv = m.rs.contest_recv;
    o.contest_block = m.rs.contest_block;
    o.contest_int = m.rs.contest_int;
    for t in 0..2 {
        let s = &o.seq[t];
        for i in 0..s.len() {
            if !s[i].1 || s[i].0.is_empty() || !m.bundle_on() {
                continue;
            }
            let lo = i.saturating_sub(vu_sim::match_::team_variety::WINDOW);
            if s[lo..i].iter().any(|x| x.0 == s[i].0) {
                o.repeats += 1;
            }
            if let Some(j) = s[..i].iter().rposition(|x| x.0 == s[i].0) {
                *o.gaps.entry((i - j - 1).min(30)).or_default() += 1;
            }
        }
    }
    o.cands = m.tv.cands.clone();
    o.topups = m.tv.topups;
    o.draws = m.tv.draws;
    o
}

pub fn runs(pickup: bool, human: Human, seeds: i64, s0: i64, cap: f64) -> Out {
    let threads = env_i("RS_THREADS", 8);
    let next = std::sync::atomic::AtomicI64::new(s0);
    let out = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let s = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                if s >= s0 + seeds {
                    break;
                }
                let r = run(s, pickup, human, cap);
                out.lock().unwrap().push((s, r));
            });
        }
    });
    let mut v = out.into_inner().unwrap();
    v.sort_by_key(|x| x.0);
    let mut t = Out::default();
    for (_, r) in &v {
        t.add(r);
    }
    t
}

#[test]
#[ignore]
fn jb_table() {
    let seeds = env_i("RS_SEEDS", 100);
    let mode = std::env::var("RS_MODE").unwrap_or_default();
    for (pickup, name) in [(false, "game"), (true, "pickup")] {
        if !mode.is_empty() && mode != name {
            continue;
        }
        for human in [Human::None, Human::Both] {
            if std::env::var("RS_HUMAN").is_ok_and(|v| v == "0") && human != Human::None {
                continue;
            }
            if std::env::var("RS_HUMAN").is_ok_and(|v| v == "1") && human == Human::None {
                continue;
            }
            let n = if human == Human::None { seeds } else { env_i("RS_HSEEDS", seeds) };
            let t = runs(pickup, human, n, 1, 4000.0);
            eprintln!("{}", t.jb_table(&format!("{name}, human {human:?}")));
            if pickup && human == Human::None {
                eprintln!("{}", t.rows_table());
            }
        }
    }
}

#[test]
#[ignore]
fn pickup_rows_table() {
    let seeds = env_i("RS_SEEDS", 200);
    let t = runs(true, Human::None, seeds, 1, 4000.0);
    eprintln!("{}", t.rows_table());
    eprintln!("{}", t.jb_table("pickup"));
}

#[test]
fn pickup_window_and_candidates() {
    use vu_sim::match_::team_variety::TV_MIN;
    vu_sim::fixes::enable_from_env();
    for human in [Human::None, Human::Both] {
        let o = run(3, true, human, 1500.0);
        let comp: usize = o.seq.iter().map(|s| s.iter().filter(|x| x.1 && !x.0.is_empty()).count()).sum();
        assert!(comp > if human == Human::None { 60 } else { 30 }, "{human:?}: only {comp} computer throws");
        let few: i64 = o.cands.iter().filter(|(k, _)| **k < TV_MIN).map(|(_, v)| *v).sum();
        assert!(few as f64 <= 0.05 * o.draws as f64, "{human:?}: draws with fewer than {TV_MIN} candidates {few} of {}:\n{}", o.draws, o.rows_table());
        assert!(o.repeats <= o.topups, "{human:?}: {} rows again within 19, {} top-ups:\n{}", o.repeats, o.topups, o.rows_table());
        let soon: i64 = o.gaps.iter().filter(|(k, _)| **k < 8).map(|(_, v)| *v).sum();
        assert!(soon as f64 <= 0.01 * comp as f64, "{human:?}: {soon} rows again within 8 throws:\n{}", o.rows_table());
        assert!(o.rows.len() >= 26, "{human:?}: rows thrown {}:\n{}", o.rows.len(), o.rows_table());
        if human == Human::Both {
            let hum: usize = o.seq[0].iter().filter(|x| !x.1).count();
            assert!(hum > 0, "the scripted human threw nothing");
        }
    }
}

#[test]
fn pickup_same_seed_same_game_and_game_untouched() {
    vu_sim::fixes::enable_from_env();
    let a = run(5, true, Human::None, 400.0);
    let b = run(5, true, Human::None, 400.0);
    assert_eq!((a.throws, a.catches, a.turnovers, &a.seq), (b.throws, b.catches, b.turnovers, &b.seq), "the same seed, the same pickup game");
    let g = view_match(5, false, Human::None);
    assert!(!g.tv_on(), "a full game: no window");
    let mut g = g;
    for _ in 0..(300.0 / DT) as usize {
        g.step(DT);
    }
    assert_eq!(g.tv.n, [0, 0], "a full game counted throws into the window");
}

#[test]
fn row_of_throw_reads_every_row() {
    use vu_sim::match_::team_variety::row_of_throw;
    for (row, s) in tb::AI_FAMILIES.iter().copied().filter(|f| BUNDLE_27.contains(&f.0)) {
        {
            let ko = tb::opts_for(&tb::row(row), s, "backhand", 15.0);
            let mut kind = ko.at(0).s().to_string();
            let opts = ko.at(1).dict();
            if opts.get("low", false).truthy() && (kind == "backhand" || kind == "forehand") {
                kind = format!("low_{kind}");
            }
            let got = row_of_throw(&kind, &opts);
            assert_eq!(got, row, "{row} at {s}: {kind} {opts:?}");
        }
    }
    assert_eq!(row_of_throw("push", &Dict::new()), "");
}

#[test]
fn defenders_sky_in_pickup() {
    vu_sim::fixes::enable_from_env();
    let o = run(4, true, Human::None, 300.0);
    assert!(o.jb_went > 0 && o.jb_sky > 0, "nobody went up: went {} jumps {}", o.jb_went, o.jb_sky);
    let a = &o.aerials;
    assert!(!a.is_empty(), "no contested aerial in 5 minutes");
    assert!(a.iter().any(|x| x.jumped_d > 0), "no defender jumped:\n{}", o.jb_table("pickup"));
    assert!(o.contested > 0 && o.contest_recv < o.contested, "the jump balls all the receiver's:\n{}", o.jb_table("pickup"));
}
