// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use vu_gd::Vec3;
use vu_sim::match_::consts::DT;
use vu_sim::match_::{Match, Phase};

const EARLY: usize = 8;

#[derive(Default, Debug, Clone, Copy)]
struct Tally {
    early: usize,
    early_ok: usize,
    late: usize,
    late_ok: usize,
    drops: usize,
    blocks: usize,
    hand_blocks: usize,
    ground: usize,
    out: usize,
    other: usize,
    goals_for: i64,
    goals_against: i64,
    secs: f64,
    sep: [usize; 3],
    notes: [usize; 3],
    reads: [f64; 3],
    matches: usize,
}

impl Tally {
    fn add(&mut self, o: Tally) {
        self.early += o.early;
        self.early_ok += o.early_ok;
        self.late += o.late;
        self.late_ok += o.late_ok;
        self.drops += o.drops;
        self.blocks += o.blocks;
        self.hand_blocks += o.hand_blocks;
        self.ground += o.ground;
        self.out += o.out;
        self.other += o.other;
        self.goals_for += o.goals_for;
        self.goals_against += o.goals_against;
        self.secs += o.secs;
        for i in 0..3 {
            self.sep[i] += o.sep[i];
            self.notes[i] += o.notes[i];
            self.reads[i] += o.reads[i];
        }
        self.matches += o.matches;
    }
    fn pct(a: usize, n: usize) -> f64 {
        100.0 * a as f64 / n.max(1) as f64
    }
    fn late_rate(&self) -> f64 {
        Self::pct(self.late_ok, self.late)
    }
    fn all_rate(&self) -> f64 {
        Self::pct(self.early_ok + self.late_ok, self.early + self.late)
    }
    fn line(&self) -> String {
        format!(
            "throws {:4} | first {EARLY}/match {:5.1}% ({}) | after {:5.1}% ({}) | all {:5.1}% | turnovers: drop {} block {} hand/mark {} ground {} out {} other {} | goals {}-{} | caught with D <2m {} 2-4m {} >4m {} | notes adjust {} switch {} zone {} | peak reads ham {:.2} side {:.2}",
            self.early + self.late,
            Self::pct(self.early_ok, self.early),
            self.early,
            self.late_rate(),
            self.late,
            self.all_rate(),
            self.drops,
            self.blocks,
            self.hand_blocks,
            self.ground,
            self.out,
            self.other,
            self.goals_for,
            self.goals_against,
            self.sep[0],
            self.sep[1],
            self.sep[2],
            self.notes[0],
            self.notes[1],
            self.notes[2],
            self.reads[0] / self.matches.max(1) as f64,
            self.reads[1] / self.matches.max(1) as f64
        )
    }
}

fn hs(a: i64, b: i64) -> u64 {
    let mut x = (a as u64).wrapping_mul(0x9E3779B97F4A7C15) ^ (b as u64).wrapping_mul(0xC2B2AE3D27D4EB4F);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58476D1CE4E5B9);
    x ^ (x >> 29)
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x as f64, 0.0, v.z as f64)
}

fn open_mates(m: &Match, h: usize) -> Vec<(usize, f64)> {
    let t = m.pl[h].team as usize;
    let hp = flat(m.pl[h].pos);
    let mut v: Vec<(usize, f64)> = Vec::new();
    for &r in &m.teams[t] {
        if r == h || m.pl[r].benched {
            continue;
        }
        let rp = flat(m.pl[r].pos);
        let d = rp.distance_to(hp);
        if !(7.0..=38.0).contains(&d) {
            continue;
        }
        let sep = m.teams[1 - t].iter().filter(|&&q| !m.pl[q].benched).map(|&q| flat(m.pl[q].pos).distance_to(rp)).fold(1e9, f64::min);
        let gain = (rp.x as f64 - hp.x as f64) * m.dir[t] as f64;
        v.push((r, sep.min(8.0) + 0.05 * gain.clamp(-10.0, 30.0)));
    }
    v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    v
}

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Hammer,
    Fav,
    Varied,
    HammerTo,
    Forehand,
}

fn run(seed: i64, style: Style, secs: f64, adapt: bool, own: bool, pickup: bool, wind: bool) -> Tally {
    let mut m = Match::new(seed, 0);
    m.async_ai = false;
    m.own_want = true;
    m.thrower_ctrl = !own;
    m.natural_wind = wind;
    m.adapt_d = adapt;
    if pickup {
        m.start_pickup(false);
    }
    if std::env::var("AD_PERSON").is_ok() {
        m.defence[1] = "person".to_string();
    }
    if let Ok(r) = std::env::var("AD_REALISM") {
        m.realism = r.parse().unwrap_or(0.0);
    }
    m.apply_wind_setting();
    let mut t = Tally::default();
    let mut n_throws = 0usize;
    let fav_slot = 4usize;
    let seats = std::env::var("AD_SEATS").is_ok();
    if seats {
        let s = vu_sim::var::Arr::new();
        for sl in [0i64, fav_slot as i64] {
            s.push(vu_sim::var::Var::Dict(vu_sim::dict! {"team" => 0i64, "slot" => sl, "line" => "both"}));
        }
        m.thrower_ctrl = false;
        m.seats = s;
        m.refresh_seats();
        m.switch_human();
    }

    let mut open: Option<(i64, usize)> = None;
    let mut wait = 1.0;
    let mut last_ev: (f64, String) = (-1.0, String::new());
    for i in 0..(secs / DT) as usize {
        if m.phase == Phase::OVER {
            break;
        }
        if m.phase == Phase::HOLD && m.offence == 0 && open.is_none() {
            if let Some(h) = m.holder {
                if !m.ai_holds() && (!seats || m.seat_of(Some(h)) >= 0) && m.windup_left <= 0.0 && m.hold_time >= wait {
                    let mates = open_mates(&m, h);
                    let k = hs(seed, i as i64);
                    let pick: Option<(usize, &str)> = match style {
                        Style::Hammer => mates.first().map(|e| (e.0, "hammer")),
                        Style::Forehand => mates.first().map(|e| (e.0, "forehand")),
                        Style::HammerTo => {
                            let f = m.teams[0][fav_slot];
                            if f != h && mates.iter().any(|e| e.0 == f) {
                                Some((f, "hammer"))
                            } else {
                                mates.first().map(|e| (e.0, "hammer"))
                            }
                        }
                        Style::Fav => {
                            let f = m.teams[0][fav_slot];
                            if f != h && mates.iter().any(|e| e.0 == f) {
                                Some((f, if k % 2 == 0 { "backhand" } else { "forehand" }))
                            } else {
                                mates.first().map(|e| (e.0, if k % 2 == 0 { "backhand" } else { "forehand" }))
                            }
                        }
                        Style::Varied => {
                            let n = mates.len().min(3);
                            if n == 0 {
                                None
                            } else {
                                let kinds = ["backhand", "forehand", "hammer", "backhand", "forehand"];
                                Some((mates[(k as usize / 7) % n].0, kinds[(k as usize / 31) % kinds.len()]))
                            }
                        }
                    };
                    let pick = match (seats, style, pick) {
                        (true, Style::HammerTo, _) => {
                            let f = if h == m.teams[0][fav_slot] { m.teams[0][0] } else { m.teams[0][fav_slot] };
                            if mates.iter().any(|e| e.0 == f) { Some((f, "hammer")) } else { mates.first().map(|e| (e.0, "hammer")) }
                        }
                        (_, _, p) => p,
                    };
                    let si = m.seat_of(Some(h));
                    if seats && si >= 0 {
                        m.seat_in(si);
                    }
                    let thrown = if let Some((r, kind)) = pick {
                        let at = m.pl[r].pos;
                        m.user_throw_opts(at, kind, vu_sim::dict! {"to" => vu_sim::var::Var::P(r)})
                    } else {
                        false
                    };
                    if seats && si >= 0 {
                        m.seat_out();
                    }
                    if thrown {
                        {
                            open = Some((0, h));
                            n_throws += 1;
                            wait = 0.8 + (hs(seed, i as i64 + 7) % 100) as f64 / 100.0;
                        }
                    } else if m.hold_time > 6.0 {
                        if let Some(&r) = m.teams[0].iter().filter(|&&r| r != h && !m.pl[r].benched).min_by(|a, b| {
                            flat(m.pl[**a].pos).distance_to(flat(m.pl[h].pos)).partial_cmp(&flat(m.pl[**b].pos).distance_to(flat(m.pl[h].pos))).unwrap()
                        }) {
                            let at = m.pl[r].pos;
                            if seats && si >= 0 {
                                m.seat_in(si);
                            }
                            let ok = m.user_throw_opts(at, "backhand", vu_sim::dict! {"to" => vu_sim::var::Var::P(r)});
                            if seats && si >= 0 {
                                m.seat_out();
                            }
                            if ok {
                                open = Some((0, h));
                                n_throws += 1;
                            }
                        }
                    }
                }
            }
        }
        let ev0 = m.events.len();
        let score0 = m.score.clone();
        m.step(DT);
        t.secs += DT;
        let n_ev = m.events.len();
        let key_of = |j: usize| {
            let e = m.events.at(j as i64).dict();
            (e.get("t", -1.0).f(), e.get("text", "").s().to_string())
        };
        let from = (0..n_ev).rev().find(|&j| key_of(j) == last_ev).map_or(0, |j| j + 1);
        if n_ev > 0 {
            last_ev = key_of(n_ev - 1);
        }
        for j in from..n_ev {
            let e = m.events.at(j as i64).dict();
            {
                let s = e.get("text", "").s().to_string();
                if s.contains(" adjust") {
                    t.notes[0] += 1;
                } else if s.contains(" switch: ") {
                    t.notes[1] += 1;
                } else if s.contains("Man! Out of the zone") {
                    t.notes[2] += 1;
                }
                if std::env::var("AD_NOTES").is_ok() && (s.contains(" adjust") || s.contains(" switch: ") || s.contains("zone")) {
                    eprintln!("NOTE seed {seed} t={:.0}: {s}", m.clock);
                }
            }
        }
        for h in m.scout.habits.values() {
            t.reads[0] = t.reads[0].max(h.hammer);
            t.reads[1] = t.reads[1].max(h.side.abs());
        }
        if let Some((team, th)) = open {
            let mut done: Option<bool> = None;
            if m.offence != team {
                done = Some(false);
                let txt: Vec<String> = (ev0.saturating_sub(2)..m.events.len()).map(|j| m.events.at(j as i64).dict().get("text", "").s().to_string()).collect();
                let s = txt.join(" | ").to_lowercase();
                if s.contains("hand block") || s.contains("cup block") || s.contains("read the") {
                    t.hand_blocks += 1;
                } else if s.contains("drop") {
                    t.drops += 1;
                } else if s.contains("block") || s.contains("d!") || s.contains("intercept") || s.contains("layout d") || s.contains("bat") {
                    t.blocks += 1;
                } else if s.contains("out of bounds") || s.contains(" out") {
                    t.out += 1;
                } else if s.contains("ground") {
                    t.ground += 1;
                } else {
                    t.other += 1;
                    if std::env::var("AD_DIAG").is_ok() {
                        eprintln!("OTHER: {s}");
                    }
                }
            } else if m.score[team as usize] > score0[team as usize] {
                done = Some(true);
            } else if m.phase == Phase::HOLD && m.holder.is_some() && m.holder != Some(th) && m.pl[m.holder.unwrap()].team == team {
                done = Some(true);
            } else if m.phase == Phase::LINE_UP || m.phase == Phase::GOAL {
                done = Some(m.score[team as usize] > score0[team as usize]);
            }
            if done == Some(true) {
                let c = m.holder.unwrap_or(th);
                let cp = flat(m.pl[c].pos);
                let near = m.teams[1 - team as usize].iter().filter(|&&q| !m.pl[q].benched).map(|&q| flat(m.pl[q].pos).distance_to(cp)).fold(1e9, f64::min);
                t.sep[if near < 2.0 { 0 } else if near < 4.0 { 1 } else { 2 }] += 1;
            }
            if let Some(ok) = done {
                if n_throws <= EARLY {
                    t.early += 1;
                    t.early_ok += ok as usize;
                } else {
                    t.late += 1;
                    t.late_ok += ok as usize;
                }
                open = None;
            }
        }
    }
    if std::env::var("AD_DIAG").is_ok() {
        for (k, h) in m.scout.habits.iter() {
            eprintln!("seed {seed} key {k}: n {} hammer {:.2} side {:.2} | switches {} helps {}", h.throws.len(), h.hammer, h.side, m.scout.n_switch, m.scout.n_help);
        }
        for (p, c) in m.scout.catches.iter() {
            eprintln!("seed {seed} catcher #{}: n {} hammer catches read {:.2} | switched {:?}", m.pl[*p].number, c.recent.len(), c.lvl, m.scout.switched);
        }
        let notes: Vec<String> = (0..m.events.len()).map(|j| m.events.at(j as i64).dict().get("text", "").s().to_string()).filter(|s| s.contains("adjust") || s.contains("switch")).collect();
        eprintln!("notes: {notes:?}");
    }
    t.matches = 1;
    t.goals_for = m.score[0];
    t.goals_against = m.score[1];
    t
}

fn many(style: Style, adapt: bool, own: bool, pickup: bool, wind: bool, seeds: i64, secs: f64) -> Tally {
    let s0: i64 = std::env::var("AD_SEED0").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    let mut all = Tally::default();
    for s in s0..s0 + seeds {
        all.add(run(s, style, secs, adapt, own, pickup, wind));
    }
    all
}

fn env_i(k: &str, d: i64) -> i64 {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

#[test]
#[ignore]
fn defence_adapts_to_a_predictable_player() {
    let seeds = env_i("AD_SEEDS", 12);
    let secs = env_i("AD_SECS", 600) as f64;
    let styles: Vec<(Style, &str)> = match std::env::var("AD_STYLE").as_deref() {
        Ok("hammer") => vec![(Style::Hammer, "hammer")],
        Ok("fav") => vec![(Style::Fav, "fav receiver")],
        Ok("varied") => vec![(Style::Varied, "varied")],
        Ok("hammer_to") => vec![(Style::HammerTo, "hammer to one")],
        Ok("forehand") => vec![(Style::Forehand, "forehand")],
        _ => vec![(Style::Hammer, "hammer"), (Style::HammerTo, "hammer to one"), (Style::Forehand, "forehand"), (Style::Fav, "fav receiver"), (Style::Varied, "varied")],
    };
    let own = std::env::var("AD_OWN").is_ok();
    let pickup = std::env::var("AD_PICKUP").is_ok();
    let wind = std::env::var("AD_NO_WIND").is_err();
    let mut res = Vec::new();
    for (st, name) in styles {
        let only = std::env::var("AD_ONLY").unwrap_or_default();
        let a = if only == "adapt" { Tally::default() } else { many(st, false, own, pickup, wind, seeds, secs) };
        eprintln!("{name:13} original: {}", a.line());
        let b = if only == "orig" { Tally::default() } else { many(st, true, own, pickup, wind, seeds, secs) };
        eprintln!("{name:13} adapting: {}", b.line());
        res.push((st, a, b));
    }
    if std::env::var("AD_NO_ASSERT").is_ok() {
        return;
    }
    for (st, a, b) in res {
        match st {
            Style::Hammer | Style::HammerTo => {
                assert!(b.late_rate() <= a.late_rate() - 5.0, "the defence adapts: {:.1}% vs {:.1}%", b.late_rate(), a.late_rate());
                assert!(b.late_rate() >= 25.0, "room to beat it: {:.1}%", b.late_rate());
            }
            Style::Forehand => {
                assert!(b.late_rate() <= a.late_rate() + 2.0, "a forehand-only thrower: {:.1}% vs {:.1}%", b.late_rate(), a.late_rate());
            }
            Style::Varied | Style::Fav => {
                assert!(b.all_rate() >= a.all_rate() - 3.0, "a varied player is not penalised: {:.1}% vs {:.1}%", b.all_rate(), a.all_rate());
            }
        }
    }
}

#[test]
fn a_hammer_habit_brings_the_tall_leaper_and_eases_off() {
    use std::rc::Rc;
    let mut m = Match::new(3, 0);
    m.async_ai = false;
    m.own_want = true;
    m.own_slot = 2;
    m.adapt_d = true;
    m.defence[1] = "person".to_string();
    let me = m.teams[0][2];
    assert!(m.own_human(me));
    let tall = *m.teams[1].iter().max_by(|a, b| m.leap_of(**a).partial_cmp(&m.leap_of(**b)).unwrap()).unwrap();
    let marked_by = |m: &Match| m.teams[1].iter().copied().find(|&q| m.pl[q].mark == Some(me));
    let catch = |m: &mut Match, kind: &str| {
        m.release = Some(Rc::new(std::cell::RefCell::new(vu_sim::release::Release { kind: kind.to_string(), ..Default::default() })));
        m.scout_catch_(me);
    };
    for _ in 0..3 {
        catch(&mut m, "hammer");
    }
    m.adapt_matchups_(1);
    assert_ne!(marked_by(&m), Some(tall), "three catches: no switch yet");
    for _ in 0..5 {
        catch(&mut m, "hammer");
    }
    let lvl = m.scout.catches[&me].lvl;
    assert!(lvl >= vu_sim::match_::adapt::SWITCH_AT && lvl < 1.0, "built over the catches: {lvl:.2}");
    m.adapt_matchups_(1);
    assert_eq!(marked_by(&m), Some(tall), "the tallest leaper picks them up");
    assert_eq!(m.pl[me].mark, Some(tall));
    m.human_threw = true;
    let mate = m.teams[0][5];
    let mut last = 0.0;
    for i in 0..12 {
        m.scout_throw_(me, "hammer", Some(mate));
        let h = m.scout.habits[&(me as i64)].hammer;
        assert!(h - last <= vu_sim::match_::adapt::SCOUT_STEP + 1e-9, "throw {i}: {last:.2} -> {h:.2}");
        if i < vu_sim::match_::adapt::SCOUT_MIN - 1 {
            assert_eq!(h, 0.0, "no read before SCOUT_MIN throws");
        }
        last = h;
    }
    assert!(last > 0.6, "a dozen hammers: a strong read ({last:.2})");
    for i in 0..12 {
        m.scout_throw_(me, if i % 2 == 0 { "backhand" } else { "forehand" }, Some(mate));
        catch(&mut m, "backhand");
    }
    assert!(m.scout.habits[&(me as i64)].hammer < 0.05 && m.scout.catches[&me].lvl < 0.05, "eased off");
    m.start_point(1);
    assert_ne!(marked_by(&m), Some(tall), "back to the usual matchups once the habit has gone");
}
