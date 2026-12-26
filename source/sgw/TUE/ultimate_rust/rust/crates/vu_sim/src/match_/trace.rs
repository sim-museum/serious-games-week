// SPDX-License-Identifier: MPL-2.0

use super::*;
use crate::throw_bundle as tb;
use std::io::Write;

fn v(o: &mut Vec<u8>, x: Vec3) {
    o.extend_from_slice(&x.x.to_le_bytes());
    o.extend_from_slice(&x.y.to_le_bytes());
    o.extend_from_slice(&x.z.to_le_bytes());
}
fn s(o: &mut Vec<u8>, x: &str) {
    o.extend_from_slice(&(x.len() as u16).to_le_bytes());
    o.extend_from_slice(x.as_bytes());
}
fn pid(m: &Match, p: Option<PId>) -> i64 {
    match p {
        None => -1,
        Some(p) => m.pl[p].team * 7 + m.pl[p].idx,
    }
}

impl Match {
    pub fn trace_record_v1(&self, tick: i32, o: &mut Vec<u8>) {
        self.trace_record_base(tick, o);
    }

    pub fn trace_record(&self, tick: i32, o: &mut Vec<u8>) {
        self.trace_record_base(tick, o);
        self.trace_record_v2_extra(o);
    }

    fn trace_record_base(&self, tick: i32, o: &mut Vec<u8>) {
        o.extend_from_slice(&tick.to_le_bytes());
        o.extend_from_slice(&self.clock.to_le_bytes());
        o.extend_from_slice(&self.phase.to_le_bytes());
        o.extend_from_slice(&self.phase_time.to_le_bytes());
        o.extend_from_slice(&self.offence.to_le_bytes());
        o.extend_from_slice(&self.score[0].to_le_bytes());
        o.extend_from_slice(&self.score[1].to_le_bytes());
        o.extend_from_slice(&pid(self, self.holder).to_le_bytes());
        o.extend_from_slice(&pid(self, self.thrower).to_le_bytes());
        v(o, self.disc.pos);
        v(o, self.disc.vel);
        v(o, self.disc.normal);
        v(o, self.disc.ang);
        o.extend_from_slice(&self.disc.time.to_le_bytes());
        let kind = match self.call.get("kind", "") {
            Var::Str(k) => k.to_string(),
            Var::Nil => "<null>".to_string(),
            other => format!("{other:?}"),
        };
        s(o, &kind);
        o.extend_from_slice(&self.calls_made.to_le_bytes());
        for r in [&self.rng, &self.body_rng, &self.pull_rng, &self.pose_rng, &self.poach_rng, &self.box_rng, &self.deflect_rng] {
            o.extend_from_slice(&r.get_state().to_le_bytes());
        }
        for t in 0..2 {
            for &p in &self.teams[t] {
                let q = &self.pl[p];
                v(o, q.pos);
                v(o, q.vel);
                v(o, q.goal);
                s(o, &q.role);
                o.extend_from_slice(&q.timer.to_le_bytes());
                o.extend_from_slice(&q.energy.to_le_bytes());
                o.extend_from_slice(&q.air.to_le_bytes());
            }
        }
    }

    fn trace_record_v2_extra(&self, o: &mut Vec<u8>) {
        let fl = (self.huddle_open as i64)
            | ((self.pull_aiming as i64) << 1)
            | ((self.human_aiming as i64) << 2)
            | ((self.pickup as i64) << 3)
            | ((self.two_players() as i64) << 4);
        o.extend_from_slice(&pid(self, self.human).to_le_bytes());
        o.extend_from_slice(&fl.to_le_bytes());
        for k in ["completions", "turnovers", "goals"] {
            o.extend_from_slice(&self.practice_stats.get(k, 0).i().to_le_bytes());
        }
        for k in ["hits", "misses"] {
            o.extend_from_slice(&self.pr_score.get(k, 0).i().to_le_bytes());
        }
        o.extend_from_slice(&self.session_time.to_le_bytes());
        s(o, &self.practice);
        v(o, self.wind);
        o.extend_from_slice(&self.gust.to_le_bytes());
        o.extend_from_slice(&self.tp_turn.to_le_bytes());
        o.extend_from_slice(&(self.tp_scores.len() as i64).to_le_bytes());
        let bits = (self.ttb as i64) | ((self.ttb_done as i64) << 1) | ((self.level_next as i64) << 2) | ((self.ttb_advanced as i64) << 3);
        for x in [bits, self.ttb_tries, self.ttb_rounds, self.ttb_changes, self.ttb_todo.len() as i64] {
            o.extend_from_slice(&x.to_le_bytes());
        }
        o.extend_from_slice(&self.ttb_next_in.to_le_bytes());
        let (mut n_done, mut n_live) = (0i64, 0i64);
        for e in self.ttb_rows.items() {
            let e = e.dict();
            for d in e.at("done").arr().items() {
                if d.b() {
                    n_done += 1;
                }
            }
            for pth in e.at("paths").arr().items() {
                if let Var::PV3(pv) = pth {
                    if !pv.is_empty() {
                        n_live += 1;
                    }
                }
            }
        }
        o.extend_from_slice(&n_done.to_le_bytes());
        o.extend_from_slice(&n_live.to_le_bytes());
        o.extend_from_slice(&(self.pr_points.len() as i64).to_le_bytes());
        let mut sum_pts = 0.0f64;
        for q in self.pr_points.items() {
            sum_pts += q.f();
        }
        o.extend_from_slice(&sum_pts.to_le_bytes());
        o.extend_from_slice(&self.tp_hits_total().to_le_bytes());
        s(o, &self.ttb_last);
    }
}

fn hs(a: i64, b: i64) -> i64 {
    let x = a.wrapping_mul(48271).wrapping_add(b.wrapping_mul(69621)).wrapping_add(12345) % 2147483647;
    (x.wrapping_mul(48271) + 7) % 2147483647
}

fn ground(k: i64, n: i64) -> Vec3 {
    let ang = deg_to_rad((k % 360) as f64);
    let mag = minf(1.0, 0.4 + (n % 7) as f64 / 10.0);
    Vec3::new(ang.cos() * mag, 0.0, ang.sin() * mag)
}

fn inf3() -> Vec3 {
    Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY)
}

impl Match {
    pub fn drive(&mut self, s0: i64, t: i64) {
        if self.human_team < 0 {
            return;
        }
        if self.multi() {
            for i in 0..self.seats.len() as i64 {
                if self.seat_plays(i) || self.huddle_open {
                    self.seat_in(i);
                    let team = self.seats.at(i).dict().at("team").i();
                    self.drive_one(s0 + i * 100003, t, team);
                    self.seat_out();
                }
            }
        } else if self.two_players() {
            for tm in [self.human_team, self.human_team2] {
                self.acting = tm;
                self.drive_one(s0 + tm * 100003, t, tm);
            }
            self.acting = -1;
        } else {
            self.drive_one(s0, t, self.human_team);
        }
    }

    fn drive_one(&mut self, s: i64, t: i64, ht: i64) {
        if std::env::var("VU_TRACE_NO_NUDGE").is_err() && self.phase == Phase::PICKUP && self.phase_time >= 5.0 && self.receiver.is_some() && t % 30 == 0 {
            let r = self.receiver.unwrap();
            self.pl[r].goal = Vec3::new(self.disc.pos.x as f64, 0.0, self.disc.pos.z as f64);
        }
        if self.huddle_open {
            let u = t % 300;
            if (10..110).contains(&u) {
                self.breathe(DT);
            }
            if u == 20 {
                self.huddle_line(if hs(s, t) % 2 == 0 { 1 } else { -1 });
            }
            if u == 40 {
                self.huddle_choose(if hs(s, t + 1) % 2 == 0 { "Y" } else { "B" });
            }
            if u == 150 {
                self.huddle_ready();
            }
            return;
        }
        let on_o = self.offence == ht;
        let k1 = hs(s, t / 90 + 1000);
        let stick = if k1 % 5 == 0 { Vec3::ZERO } else { ground(k1, k1 / 7) };
        if let (Some(h), false) = (self.human, on_o) {
            self.pl[h].steer = stick;
            self.set_human_bid(k1 % 3 == 0);
            if t % 150 == 70 {
                let _ = self.human_dive(Vec3::ZERO, true) || self.human_dive(stick, false);
            }
            if t % 150 == 110 {
                self.human_jump();
            }
        } else {
            self.set_human_bid(false);
        }
        if on_o {
            if let Some(seat) = self.seat_for(ht) {
                self.pl[seat].steer = stick;
            }
        }
        if self.phase == Phase::LINE_UP && self.pull_aiming && self.pulling_team() == ht && self.pull_mine() {
            if t % 20 == 0 {
                self.pull_choose(if hs(s, t / 20) % 2 == 0 { 1 } else { -1 }, "");
            }
            if self.pull_self {
                self.aim_pull(ground(k1, 3) * 0.05);
            }
            if t % 97 == 0 {
                let k2 = hs(s, t);
                let spot = if k2 % 2 == 0 { inf3() } else { Vec3::new(30.0 * ((k2 % 3) - 1) as f64, 0.0, 10.0 * ((k2 % 5) - 2) as f64) };
                self.user_pull(spot);
            }
        }
        let holding = self.phase == Phase::HOLD && on_o && self.holder.is_some() && !self.ai_holds() && self.acting_holds();
        if on_o && self.holder.is_some() && t % 75 == 37 {
            let holder = self.holder;
            let cands: Vec<PId> = self.teams[self.offence as usize].iter().copied().filter(|&q| !self.pl[q].benched && Some(q) != holder).collect();
            if !cands.is_empty() {
                self.call_cut(Some(cands[(hs(s, t) % cands.len() as i64) as usize]));
            }
        }
        if !holding {
            self.human_aiming = false;
        } else {
            let holder = self.holder.unwrap();
            let team: Vec<PId> = self.teams[self.offence as usize].clone();
            let mut near: Option<PId> = None;
            let mut nd = 1.0e30;
            for q in team {
                if !self.pl[q].benched && q != holder && self.lockable(Some(q)) {
                    let d = self.pl[q].pos.distance_to(self.pl[holder].pos);
                    if d < nd {
                        nd = d;
                        near = Some(q);
                    }
                }
            }
            let kv = hs(s, t);
            let mut aim = Vec3::ZERO;
            let o = Dict::new();
            let mut kind = String::new();
            if self.practice == "throw" && self.tp_basket() {
                aim = self.basket;
                kind = ["backhand", "forehand", "hammer", "blade"][(kv % 4) as usize].to_string();
                o.set("low", kv % 7 == 0);
            } else if let Some(nr) = near {
                let npos = self.pl[nr].pos;
                let sk = self.side_throw(npos);
                aim = self.lead_for(Some(nr), &sk, Dict::new());
                let hp = self.pl[holder].pos;
                let from = Vec3::new(hp.x as f64, 0.0, hp.z as f64);
                if aim.distance_to(from) > 60.0 {
                    aim = from + (aim - from).normalized() * 60.0;
                }
                aim.x = clampf(aim.x as f64, -field::pitch_l() - LEAD_OUT, field::pitch_l() + LEAD_OUT) as f32;
                aim.z = clampf(aim.z as f64, -field::pitch_w() - LEAD_OUT, field::pitch_w() + LEAD_OUT) as f32;
                kind = self.side_throw(aim);
                let w = (kv / 24) % 12;
                o.set("to", Var::P(nr));
                match w {
                    1 => o.set("floaty", 0.7),
                    2 => o.set("high", 1.0),
                    3 => o.set("low", true),
                    4 => kind = "cloud".to_string(),
                    5 => kind = "hammer".to_string(),
                    6 => o.set("fake_first", true),
                    7 => o.set("huck", true),
                    8 => {
                        let dt = self.dump_throw();
                        if dt.len() > 0 {
                            aim = dt.at(0).v3();
                            kind = dt.at(1).s().to_string();
                            let d2 = dt.at(2).dict();
                            o.clear();
                            for (k, v) in d2.items() {
                                o.set(k, v);
                            }
                        }
                    }
                    9 => {
                        let over = self.cloud_dump(aim, Some(nr));
                        if over.len() > 0 {
                            aim = over.at(0).v3();
                            kind = "cloud".to_string();
                            o.clear();
                            o.set("fake_first", false);
                            if !matches!(over.at(1), Var::Nil) {
                                o.set("to", over.at(1));
                            }
                        }
                    }
                    10 => kind = "scoober".to_string(),
                    11 => {
                        self.user_fake_throw(["backhand", "forehand", "hammer"][(kv % 3) as usize], kv % 2 == 0);
                    }
                    _ => {}
                }
            }
            if !kind.is_empty() {
                self.human_aim = aim;
                self.human_aiming = true;
                if self.phase_time >= 0.5 && (kv % 24 == 0 || self.phase_time >= 5.0) {
                    if kv % 9 == 0 && self.phase_time < 5.0 {
                        self.user_fake_away(false);
                    } else {
                        self.user_throw_opts(aim, &kind, o);
                    }
                }
            }
        }
        let kc = hs(s, t + 77);
        if !on_o {
            if t % 173 == 11 {
                self.set_mark_pose(ht, ["strike", "tight", "deny_high"][(kc % 3) as usize]);
            }
            if t % 401 == 13 {
                self.call_deep(ht);
            }
            if t % 409 == 17 {
                self.call_poach(ht);
            }
            if t % 419 == 19 {
                self.call_switch(ht);
            }
            if t % 197 == 3 {
                self.call_up(ht);
            }
            if t % 503 == 5 {
                self.back_on_mark();
            }
            if t % 331 == 7 {
                self.call_force(ht, FORCES[(kc % 4) as usize]);
            }
            if t % 757 == 9 {
                self.call_defence_now(ht, if kc % 2 == 0 { "zone" } else { "person" });
            }
            if t % 241 == 21 {
                self.force_now(ht);
            }
            if t % 263 == 23 {
                self.human_to_nearest();
            }
            if t % 457 == 25 {
                self.cycle_human(if kc % 2 == 0 { 1 } else { -1 });
            }
            if t % 521 == 27 && self.human.is_some() {
                let atts: Vec<PId> = self.teams[(1 - ht) as usize].iter().copied().filter(|&q| !self.pl[q].benched).collect();
                if !atts.is_empty() {
                    self.choose_mark(Some(atts[(kc % atts.len() as i64) as usize]));
                }
            }
            if t % 613 == 29 {
                self.run_set_play(ht, DEF_CALLS[(kc % DEF_CALLS.len() as i64) as usize]);
            }
        } else {
            if t % 311 == 5 {
                self.call_offence(ht, ["Y", "B", "A", "X"][(kc % 4) as usize]);
            }
            if t % 1021 == 3 {
                self.retract_call();
            }
            if t % 701 == 31 {
                self.run_set_play(ht, SET_PLAYS[(kc % 4) as usize]);
            }
            if t % 907 == 33 {
                self.call_play(ht, PLAYS[(kc % 4) as usize]);
            }
            if t % 997 == 35 {
                self.call_defence(1 - ht, if kc % 2 == 0 { "zone" } else { "person" });
            }
        }
        if t % 400 == 200 {
            self.human_call();
        }
        if self.human_answers() && t % 13 == 0 {
            self.answer_call(hs(s, t / 13) % 3 != 0);
        }
        if t % 1500 == 700 {
            self.switch_human();
        }
    }
}

fn apply_flags(m: &mut Match, fl: &str) {
    m.pull_self = fl.contains('p');
    m.thrower_ctrl = fl.contains('t');
    m.own_want = fl.contains('o');
    m.own_slot = if fl.contains('O') { 3 } else { 0 };
    m.realism = if fl.contains('r') { 0.5 } else if fl.contains('R') { 1.0 } else { 0.0 };
    m.game_speed = if fl.contains('f') { 0.5 } else { 1.0 };
    if fl.contains('N') {
        m.ttb_ai = false;
    }
    if fl.contains('G') {
        m.ttb_gate = false;
    }
    if fl.contains('w') || fl.contains('g') {
        m.wind_mode = if fl.contains('g') { "gusting" } else { "steady" }.to_string();
        m.wind_max = if fl.contains('l') { 2.0 } else if fl.contains('H') { 12.0 } else { 8.0 };
        m.apply_wind_setting();
    }
    m.huddles = fl.contains('h');
    m.huddle_open = m.huddles && m.phase == Phase::LINE_UP;
    if fl.contains('2') {
        m.human_team2 = 1 - m.human_team.max(0);
        m.switch_human();
    }
}

impl Match {
    pub fn drive_ttb(&mut self, s: i64, t: i64) {
        if !self.ttb || t % 15 != 3 {
            return;
        }
        let kv = hs(s, t / 15 + 4000);
        let mode = kv % 6;
        if self.ttb_done {
            if (kv / 6) % 4 == 0 {
                self.pr_next();
            } else if (kv / 6) % 4 == 1 && (kv / 24) % 3 == 0 {
                self.pr_advance();
            }
            return;
        }
        if mode <= 2 && self.ttb_ready() {
            let mut pool: Vec<i64> = Vec::new();
            for i in 0..self.ttb_rows.len() as i64 {
                if self.ttb_goal(i) && !self.ttb_row_clear(i) {
                    pool.push(i);
                }
            }
            if !pool.is_empty() {
                let i = pool[((kv / 6) % pool.len() as i64) as usize];
                let r = tb::rows().at(i).dict();
                let live = self.ttb_live(i);
                let done = self.ttb_rows.at(i).dict().at("done").arr();
                let mut ks: Vec<i64> = Vec::new();
                for k in 0..live.len() as i64 {
                    if live.at(k).b() && !done.at(k).b() {
                        ks.push(k);
                    }
                }
                let kk = ks[((kv / 77) % ks.len() as i64) as usize];
                self.ttb_tries += 1;
                let id = r.at("id").s().to_string();
                if mode == 2 && tb::is_band(&r) {
                    self.ttb_credit_range(&id, kk as f64 / 4.0, (kk + 1) as f64 / 4.0);
                } else {
                    self.ttb_credit(&id, if tb::is_band(&r) { (kk as f64 + 0.5) / 4.0 } else { 0.0 });
                }
                return;
            }
        }
        if mode == 3 {
            let btn = ["backhand", "forehand", "hammer", "floater", "dump"][((kv / 6) % 5) as usize];
            let b = kv / 30;
            let lt = ((b / 7) % 5) as f64 * 0.25;
            let rt = ((b / 11) % 5) as f64 * 0.25;
            let c = tb::classify(btn, b % 4 == 0, b % 4 == 1, (b / 4) % 3 == 0, (b / 12) % 7 == 0, lt, rt);
            self.ttb_tries += 1;
            let id = c.at(0).s().to_string();
            self.ttb_credit(&id, c.at(1).f());
            if !id.is_empty() && b % 3 == 0 {
                self.ttb_credit_range(&id, ((b / 13) % 5) as f64 * 0.25, c.at(1).f());
            }
        } else if mode == 4 {
            let kinds = ["backhand", "forehand", "hammer", "cloud", "blade", "scoober", "upside_down_backhand", "push", "lefty_forehand"];
            let ck = tb::classify_keys(kinds[((kv / 6) % kinds.len() as i64) as usize], (kv / 60) % 3 == 0, (kv / 180) % 3 == 0);
            self.ttb_tries += 1;
            let id = ck.at(0).s().to_string();
            self.ttb_credit(&id, ck.at(1).f());
        } else if self.holder.is_some() && self.phase == Phase::HOLD {
            let o = dict! {"low" => (kv / 18) % 2 == 0};
            let basket = self.basket;
            self.user_throw_opts(basket, ["backhand", "forehand", "hammer"][((kv / 6) % 3) as usize], o);
        }
    }
}

pub fn run_trace(seed: i64, ticks: i32, mode: &str, out: &mut dyn Write) -> std::io::Result<()> {
    if std::env::var("VU_TRACE_FIXES").is_ok() {
        crate::fixes::enable_from_env();
    }
    out.write_all(b"VUT3")?;
    let mp: Vec<&str> = mode.split(':').collect();
    let mut side = -1;
    let mut scripted = false;
    if mp[0] == "human" {
        side = mp[1].parse().unwrap();
        scripted = true;
    } else if mp[0] == "hpickup" || mp[0] == "hpickup_small" {
        side = mp[1].parse().unwrap();
        scripted = true;
    } else if mp[0] == "seats" || mp[0] == "practices" || mp[0] == "practices2" || mp[0] == "practice2" {
        side = 0;
        scripted = true;
    } else if mp[0] == "ttb" {
        side = mp[1].parse().unwrap();
        scripted = true;
    } else if mp[0] == "practice" {
        side = 0;
        if mp.len() > 3 && mp[3] != "ai" {
            side = mp[3].parse().unwrap();
        }
        scripted = !(mp.len() > 3 && mp[3] == "ai");
    }
    let mut m = Match::new(seed, side);
    m.async_ai = false;
    if mp[0] == "human" && mp.len() > 2 {
        apply_flags(&mut m, mp[2]);
    } else if mp[0] == "wmatch" {
        apply_flags(&mut m, mp[1]);
    } else if (mp[0] == "hpickup" || mp[0] == "hpickup_small") && mp.len() > 2 {
        apply_flags(&mut m, mp[2]);
    } else if mp[0] == "ttb" && mp.len() > 2 {
        m.ttb_device = if mp[2].contains('k') { "keys" } else { "pad" }.to_string();
        apply_flags(&mut m, &mp[2].replace('A', "").replace('k', ""));
    }
    if mp[0] == "practice2" || mp[0] == "practices2" {
        m.practice_two = true;
    }
    match mode {
        "pickup" => m.start_pickup(false),
        "pickup_small" => m.start_pickup(true),
        _ if mp[0] == "hpickup" || mp[0] == "hpickup_small" => m.start_pickup(mp[0] == "hpickup_small"),
        _ if mp[0] == "seats" => {
            let lay: Vec<(i64, i64, &str)> = match mp[1] {
                "a" => vec![(0, 0, "both"), (1, 3, "both")],
                "b" => vec![(0, 1, "o"), (0, 3, "d"), (1, 1, "o"), (1, 3, "d")],
                _ => vec![(0, 0, "both"), (0, 2, "both"), (0, 3, "both"), (1, 1, "both"), (1, 4, "both"), (1, 6, "both")],
            };
            let seats = Arr::new();
            for (t, sl, ln) in lay {
                seats.push(Var::Dict(dict! {"team" => t, "slot" => sl, "line" => ln}));
            }
            m.huddles = mp.len() > 2 && mp[2].contains('h');
            m.huddle_open = m.huddles && m.phase == Phase::LINE_UP;
            m.human_team = 0;
            m.human_team2 = 1;
            m.own_want = true;
            m.seats = seats;
            m.refresh_seats();
            m.switch_human();
        }
        _ if mp[0] == "practice" || mp[0] == "practice2" => m.start_practice(mp[1], mp[2].parse().unwrap()),
        _ if mp[0] == "ttb" => m.start_ttb(mp.len() > 2 && mp[2].contains('A')),
        _ => {}
    }
    let multi = mp[0] == "practices" || mp[0] == "practices2";
    let kinds: Vec<&str> = if multi { mp[3].split(',').collect() } else { Vec::new() };
    let every: i64 = if multi { mp[2].parse().unwrap() } else { 1 };
    let mut buf = Vec::with_capacity(1 << 16);
    for t in 0..ticks {
        if multi && (t as i64) % every == 0 {
            let kl: Vec<&str> = kinds[((t as i64 / every) as usize) % kinds.len()].split('@').collect();
            m.start_practice(kl[0], if kl.len() > 1 { kl[1].parse().unwrap() } else { mp[1].parse().unwrap() });
        }
        if mp[0] == "ttb" {
            m.ttb_work(DT, false);
        }
        if scripted {
            m.drive(seed, t as i64);
        }
        if mp[0] == "ttb" {
            m.drive_ttb(seed, t as i64);
        }
        m.step(DT);
        m.trace_record(t, &mut buf);
        if t % 120 == 119 {
            out.write_all(&buf)?;
            out.flush()?;
            buf.clear();
        }
    }
    out.write_all(&buf)?;
    out.flush()
}
