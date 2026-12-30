// SPDX-License-Identifier: MPL-2.0
#![allow(unused_variables, unused_mut, non_snake_case, clippy::too_many_arguments)]

use super::core::ix;
use super::*;
use crate::var::Key;

fn str_arr(v: &[String]) -> Arr {
    Arr::from_vec(v.iter().map(|s| Var::from(s.as_str())).collect())
}

fn assign_strs(dst: &mut Vec<String>, src: &Arr) {
    let items = src.items();
    dst.clear();
    for v in items {
        dst.push(v.s().to_string());
    }
}

fn key_str(k: &Key) -> String {
    match k {
        Key::S(s) => s.to_string(),
        other => panic!("String key expected, got {other:?}"),
    }
}

pub fn home_sign(force: &str) -> f64 {
    if force == "home" { 1.0 } else { -1.0 }
}

impl Match {

    pub fn mark_off(&mut self) -> bool {
        if !(self.bite_left > 0.0 && self.bite_by.is_some()) {
            return false;
        }
        let m = self.marker_();
        self.bite_by == m
    }
    pub fn fake_sells(&mut self, m: Option<PId>) -> f64 {
        let m = m.unwrap();
        let mut s = SELL_IMAGINED;
        if self.fake_to.is_some() {
            let ft = self.fake_to;
            let cutting = self.is_cutting(ft);
            let fa = self.fake_at;
            let open = self.open_at_(fa);
            s = SELL_CUTTER + (if cutting { SELL_CUTTING } else { 0.0 }) + (if open { SELL_OPEN } else { 0.0 });
        }
        let off = ix(self.offence, 2);
        if self.fake_kind == "dump" {
            s += if self.stall >= DUMP_FAKE_AT { SELL_DUMP } else { 0.0 };
        } else if self.defence[ix(1 - self.offence, 2)] == "zone" {
            s += if self.fake_kind == "over" { SELL_PLAY } else { 0.0 };
        } else if self.play[off] == "horizontal" || {
            let hp = self.pl[self.holder.unwrap()].pos;
            let fa = self.fake_at;
            !self.is_break(hp, fa)
        } {
            s += SELL_PLAY;
        }
        if self.fake_low {
            s += SELL_LOW;
        }
        s -= SELL_SEEN * maxf((self.hold_fakes - 1) as f64, 0.0);
        if let Some(inn) = self.pl[m].inner.as_ref() {
            let inn = inn.borrow();
            s += SELL_FIRE * (inn.firefighter - inn.manager);
        }
        clampf(s, 0.0, 1.0)
    }
    pub fn bite_check_(&mut self) {
        let m = self.marker_();
        self.fake_sell = 0.0;
        let inf = Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        if self.holder.is_none() || m.is_none() || self.is_h_(m) || self.fake_kind == "huck" || self.mark_off() {
            return;
        }
        let mm = m.unwrap();
        let h = self.holder.unwrap();
        if self.pl[mm].pos.distance_to(self.pl[h].pos) > COUNT_RANGE || self.pl[mm].air > 0.0 || m == self.dive_by {
            return;
        }
        self.fake_sell = self.fake_sells(m);
        let s = self.fake_sell + self.body_rng.randf_range(-SELL_NOISE, SELL_NOISE);
        if s < BITE {
            return;
        }
        let rel = if self.fake_release != inf { self.fake_release } else { self.pl[h].pos + self.fake_heading };
        self.bite_by = m;
        self.bites += 1;
        self.look_again = 0.0;
        let off = self.dir[ix(self.offence, 2)];
        let mteam = ix(self.pl[mm].team, 2);
        let mnum = self.pl[mm].number;
        if self.fake_low && s >= BITE_LAYOUT && self.dive_by.is_none() {
            let spot = Vec3::new(rel.x as f64, 0.0, rel.z as f64)
                + self.fake_heading * 1.0
                + Vec3::new(off as f64 * 0.5, 0.0, 0.0);
            let mp = self.pl[mm].pos;
            let mut d = spot - Vec3::new(mp.x as f64, 0.0, mp.z as f64);
            if d.length() < 0.3 {
                d = self.fake_heading;
            }
            self.dive_dir = d.normalized();
            self.dive_by = m;
            self.dive_len = clampf(d.length(), 1.0, DIVE_DIST);
            self.dive_left = self.dive_len / (DIVE_DIST / DIVE_TIME);
            self.reach_left = DIVE_TIME;
            self.down_left = DIVE_DOWN;
            self.layouts += 1;
            self.layout_by = m;
            self.layout_aim = Vec3::new(mp.x as f64, 0.0, mp.z as f64) + self.dive_dir * self.dive_len;
            self.layout_aim_n = self.layouts;
            self.bitten = "layout".to_string();
            self.bite_left = self.dive_left + DIVE_DOWN + BITE_UP;
            self.bite_shift = Vec3::ZERO;
            let n = self.stats.get("bite_layouts", 0).i() + 1;
            self.stats.set("bite_layouts", n);
            let nm = self.names[mteam].clone();
            self.say(&format!("{} #{} lays out on the fake", nm, mnum));
            return;
        }
        let hpos = self.pl[h].pos;
        let hp = Vec3::new(hpos.x as f64, 0.0, hpos.z as f64);
        let ms = self.mark_side();
        let stand = hp + ms * MARK_DIST;
        let mut spot = Vec3::new(rel.x as f64, 0.0, rel.z as f64) + Vec3::new(off as f64 * 0.7, 0.0, 0.0);
        if (spot - stand).length() > BITE_LUNGE {
            spot = stand + (spot - stand).normalized() * BITE_LUNGE;
        }
        if (spot - hp).length() < BITE_CLEAR {
            let away = if (spot - hp).length() > 0.05 { spot - hp } else { Vec3::new(off as f64, 0.0, 0.0) };
            spot = hp + away.normalized() * BITE_CLEAR;
        }
        self.bite_shift = spot - stand;
        self.bitten = "lunge".to_string();
        self.bite_left = maxf(BITE_OFF, FAKE_TIME);
        let n = self.stats.get("bites", 0).i() + 1;
        self.stats.set("bites", n);
        let nm = self.names[mteam].clone();
        self.say(&format!("{} #{} bites on the fake", nm, mnum));
    }
    pub fn bite_tick_(&mut self, dt: f64) {
        if self.bite_left > 0.0 {
            self.bite_left -= dt;
            if self.bite_left <= 0.0 {
                self.bitten = String::new();
                self.bite_by = None;
            }
        }
    }
    pub fn auto_fake_(&mut self, dt: f64) {
        let m = self.marker_();
        let h = self.holder.unwrap();
        let late = self.stall >= DUMP_FAKE_AT && !self.dump_faked;
        let range = if self.huck_fake { HUCK_FAKE_FROM } else { COUNT_RANGE };
        if m.is_none()
            || self.pl[m.unwrap()].pos.distance_to(self.pl[h].pos) > range
            || self.stall >= FAKE_LATEST
            || (self.auto_fakes >= AUTO_FAKES && !late)
            || !self.fake_then.is_empty()
        {
            return;
        }
        let m = m.unwrap();
        let prompted = self.fake_prompted_(dt);
        self.auto_fake_in -= dt;
        if self.auto_fake_in > 0.0 && !prompted {
            return;
        }
        let rf = self.rng.randf();
        self.auto_fake_in = self.fake_gap(rf);
        let offi = self.dir[ix(self.offence, 2)];
        if prompted && !self.huck_fake && !late {
            let pt = self.prompt_to.unwrap();
            let cs = signf(
                (self.pl[pt].pos - self.pl[h].pos).dot(Vec3::new(offi as f64, 0.0, 0.0).cross(Vec3::UP)),
            );
            self.auto_fakes += 1;
            let low = self.body_rng.randf() < FAKE_LOW;
            self.fake_("pivot", if cs != 0.0 { cs } else { 1.0 }, low);
            self.prompt_to = None;
            return;
        }
        let d = offi;
        let right = Vec3::new(d as f64, 0.0, 0.0).cross(Vec3::UP);
        let mut looking = 0.0;
        if self.human_aiming {
            looking = signf((self.human_aim - self.pl[h].pos).dot(right));
        }
        let mut mark_on_it =
            looking != 0.0 && signf((self.pl[m].pos - self.pl[h].pos).dot(right)) == looking;
        let to_move = !mark_on_it
            && self.pl[m].pos.distance_to(self.pl[h].pos) < COUNT_RANGE
            && self.body_rng.randf() < 0.5;
        if to_move {
            looking = if absf((self.pl[m].pos - self.pl[h].pos).dot(right)) > 0.1 {
                -signf((self.pl[m].pos - self.pl[h].pos).dot(right))
            } else {
                1.0
            };
            mark_on_it = true;
        }
        if !(self.huck_fake || late || self.defence[ix(1 - self.offence, 2)] == "zone" || mark_on_it) {
            return;
        }
        self.auto_fakes += 1;
        if self.huck_fake {
            self.huck_fake = false;
            self.fake_("huck", 0.0, false);
            let n = self.pl[h].number;
            self.say(&format!("#{} fakes the huck", n));
        } else if late {
            self.dump_faked = true;
            let hp = self.pl[h].pos;
            let dump = self.dump_spot_(hp, d);
            let hp = self.pl[h].pos;
            self.fake_("dump", signf((dump - hp).dot(right)), false);
        } else if self.defence[ix(1 - self.offence, 2)] == "zone" && self.rng.randf() < 0.5 {
            self.fake_("over", 0.0, false);
        } else if mark_on_it {
            let low = self.body_rng.randf() < FAKE_LOW;
            self.fake_("pivot", -looking, low);
        } else {
            self.auto_fakes -= 1;
        }
    }
    pub fn run_set_play(&mut self, t: i64, what: &str) {
        if DEF_CALLS.contains(&what) || what == "zone" || what == "person" {
            match what {
                "force_forehand" => self.call_force(t, "forehand"),
                "force_backhand" => self.call_force(t, "backhand"),
                "force_middle" => self.call_force(t, "middle"),
                "straight_up" => self.call_force(t, "straight"),
                "trap" => self.call_force(t, "trap"),
                "strike" => self.call_strike(t),
                "no_break" => self.call_no_break(t),
                "switch" => self.call_switch(t),
                "poach" => self.call_poach(t),
                "no_deep" => self.call_no_deep(t),
                "deep" => self.call_deep(t),
                "pick" => {
                    self.call_pick(t);
                }
                "zone" | "person" => self.call_defence(t, what),
                _ => {}
            }
            return;
        }
        if !(SET_PLAYS.contains(&what) || what == "clear" || what == "reset") || self.offence != t {
            return;
        }
        if what == "iso" {
            self.call_play(t, "iso");
            return;
        }
        self.set_play = what.to_string();
        self.set_left = SET_HOLD;
        self.set_by = self.holder;
        let others = self.others_();
        if others.is_empty() || self.holder.is_none() {
            return;
        }
        let h = self.holder.unwrap();
        let d = self.dir[ix(t, 2)];
        let open = if absf(self.mark_side().z as f64) > 0.1 { -signf(self.mark_side().z as f64) } else { 1.0 };
        match what {
            "give_and_go" => {
                let dish = others.at(0).p().unwrap();
                self.pl[dish].role = "set_dish".to_string();
                self.pl[dish].goal = self.pl[h].pos + Vec3::new(-d as f64 * 1.0, 0.0, open * DISH);
            }
            "deep_shot" => {
                let mut deep = others.at(-1).p().unwrap();
                for qv in others.items() {
                    let q = qv.p().unwrap();
                    if (self.pl[q].pos.x as f64 - self.pl[h].pos.x as f64) * d as f64
                        > (self.pl[deep].pos.x as f64 - self.pl[h].pos.x as f64) * d as f64
                    {
                        deep = q;
                    }
                }
                self.pl[deep].role = "set_deep".to_string();
                self.pl[deep].timer = 0.8;
                self.pl[deep].goal =
                    self.pl[deep].pos - Vec3::new(d as f64 * 4.0, 0.0, 0.0) + Vec3::new(0.0, 0.0, open * 2.0);
            }
            "clear" => {
                self.clear_out_(t);
                return;
            }
            "reset" => {
                let mut dump = others.at(0).p().unwrap();
                for qv in others.items() {
                    let q = qv.p().unwrap();
                    let hp = self.pl[h].pos;
                    let s1 = self.dump_spot_(hp, d);
                    let a = self.pl[q].pos.distance_to(s1);
                    let hp = self.pl[h].pos;
                    let s2 = self.dump_spot_(hp, d);
                    let b = self.pl[dump].pos.distance_to(s2);
                    if a < b {
                        dump = q;
                    }
                }
                self.pl[dump].role = "set_dump".to_string();
                let hp = self.pl[h].pos;
                self.pl[dump].goal = self.dump_spot_(hp, d);
                let n = self.names[ix(t, 2)].clone();
                self.say(&format!("{}: Dump! Reset!", n));
                return;
            }
            "dump_swing" => {
                let dump = others.at(0).p().unwrap();
                self.pl[dump].role = "set_dump".to_string();
                let hp = self.pl[h].pos;
                self.pl[dump].goal = self.dump_spot_(hp, d);
                if others.len() > 1 {
                    let swing = others.at(1).p().unwrap();
                    self.pl[swing].role = "set_swing".to_string();
                    let g = self.pl[dump].goal;
                    let sz = clampf(
                        g.z as f64 + signf(g.z as f64 - self.pl[h].pos.z as f64) * SWING_ACROSS,
                        -field::pitch_w() + 2.0,
                        field::pitch_w() - 2.0,
                    );
                    self.pl[swing].goal = Vec3::new(g.x as f64, 0.0, sz);
                }
            }
            _ => {}
        }
        let n = self.names[ix(t, 2)].clone();
        self.say(&format!("{} set play: {}", n, get(SET_NAMES, what).unwrap()));
    }
    pub fn clear_out_(&mut self, t: i64) {
        let d = self.dir[ix(t, 2)];
        let h = self.holder.unwrap();
        let hpos = self.pl[h].pos;
        let hp = Vec3::new(hpos.x as f64, 0.0, hpos.z as f64);
        let aim = if self.human_aiming && self.is_human(t) {
            Vec3::new(self.human_aim.x as f64, 0.0, self.human_aim.z as f64)
        } else {
            hp + Vec3::new(d as f64 * 15.0, 0.0, 0.0)
        };
        let short = aim.distance_to(hp) < CLEAR_SHORT;
        let away = if absf(aim.z as f64 - hp.z as f64) > 1.0 {
            -signf(aim.z as f64 - hp.z as f64)
        } else if absf(hp.z as f64) > 1.0 {
            -signf(hp.z as f64)
        } else {
            1.0
        };
        let seg = aim - hp;
        let mut n: i64 = 0;
        let others = self.others_();
        let first = others.at(0).p();
        for qv in others.items() {
            let q = qv.p().unwrap();
            if Some(q) == first || self.pl[q].benched {
                continue;
            }
            let qp = self.pl[q].pos;
            let a = Vec3::new(qp.x as f64, 0.0, qp.z as f64);
            let f = clampf((a - hp).dot(seg) / maxf(seg.length_squared(), 0.01), 0.0, 1.0);
            if a.distance_to(hp + seg * f) > CLEAR_LANE && a.distance_to(hp) > 10.0 {
                continue;
            }
            self.pl[q].role = "set_clear".to_string();
            if short {
                let g = Vec3::new(
                    maxf(a.x as f64 * d as f64, aim.x as f64 * d as f64 + 14.0) * d as f64,
                    0.0,
                    a.z as f64,
                );
                self.pl[q].goal = self.in_field_(g);
            } else {
                let g = Vec3::new(a.x as f64, 0.0, away * (field::pitch_w() - SIDE_IN));
                self.pl[q].goal = self.in_field_(g);
            }
            self.pl[q].sprint = true;
            n += 1;
        }
        let nm = self.names[ix(t, 2)].clone();
        self.say(&format!("{}: {} ({} clearing)", nm, if short { "Clear deep!" } else { "Clear side!" }, n));
    }
    pub fn start_practice(&mut self, kind: &str, level: i64) {
        if kind == "game4" {
            self.start_pickup(true);
            return;
        }
        if kind != "" && self.pickup && self.small_game {
            self.end_pickup();
        }
        let was = self.practice.clone();
        self.practice = kind.to_string();
        for q in self.pl.iter_mut() {
            q.pace_cap = 0.0;
        }
        self.ttb_stop();
        self.ttb = false;
        self.ttb_rows = Arr::new();
        self.ttb_todo = Arr::new();
        self.tp_preview = false;
        self.preview_path = Vec::new();
        self.previews += 1;
        self.practice_stats = dict! {"completions" => 0, "turnovers" => 0, "goals" => 0};
        self.pr_score = dict! {"hits" => 0, "misses" => 0};
        self.session_time = 0.0;
        self.level_next = false;
        self._pr_base = Dict::new();
        if self.human_team < 0 {
            self.human_team = 0;
        }
        self.human_team2 = if self.practice_two && TWO_PRACTICES.contains(&kind) { 1 - self.human_team } else { -1 };
        if kind != "" {
            self.huddle_open = false;
        }
        self.set_play = String::new();
        self.set_left = 0.0;
        self.calls_over_();
        if (["throw", "defence_drill", "mark_drill", "leg_cut", "breakaway"].contains(&was.as_str())
            || CUT_DRILLS.contains(&was.as_str())
            || SMALL_DRILLS.contains(&was.as_str()))
            && kind != was
        {
            self.tp_leave_();
        }
        self.cutter_seat = None;
        self.cut_only = Arr::new();
        self.zone_no_shut = false;
        self.pr_plays = 0;
        self.pr_windy = false;
        self.pr_points = Arr::new();
        self.pr_wait_start = self.pr_hold && kind != "" && kind != "game4";
        self.pr_intro = String::new();
        self._intro_pending = kind != "";
        if kind == "" {
            self.game_skills = Dict::new();
            self.end_practice_run();
        }
        field::clear_pitch();
        if kind != "" {
            self.cast_practice();
        }
        if kind == "throw" {
            self.tp_start_(level);
        } else if kind == "defence_drill" {
            self.dd_start_();
        } else if kind == "mark_drill" {
            self.md_start_();
        } else if kind == "leg_cut" {
            self.lc_start_();
        } else if kind == "breakaway" {
            self.bk_start_();
        } else if CUT_DRILLS.contains(&kind) {
            self.cs_start_();
        } else if SMALL_DRILLS.contains(&kind) {
            self.sd_start_();
        } else if kind != "" {
            self.practice_reset();
        }
        if kind == "" && was != "" {
            self.apply_wind_setting();
        }
        self.set_rep_speed_();
    }
    pub fn cast_practice(&mut self) {
        for t in 0..2i64 {
            let picks = crate::rosters::draw(crate::rosters::of(t), PLAYERS, &mut self.rng);
            for i in 0..PLAYERS {
                let p = self.teams[ix(t, 2)][ix(i, 7)];
                self.pl[p].number = picks[ix(i, picks.len())].0;
                self.pl[p].ethnicity = picks[ix(i, picks.len())].1.to_string();
                self.rate_(p, 0);
            }
        }
        self.casts += 1;
    }
    pub fn practice_spot(&mut self, t: i64) -> Vec3 {
        let d = self.dir[ix(t, 2)];
        let x = if self.rng.randf() < 0.5 { 0.0 } else { d as f64 * (field::pitch_goal() - SPOT_EZ) };
        let mut z = 0.0;
        if self.rng.randf() < 0.5 {
            z = (field::pitch_w() - SPOT_SIDE) * (if self.rng.randf() < 0.5 { 1.0 } else { -1.0 });
        }
        self.spot_kind = format!(
            "{}{}",
            if x == 0.0 { "midfield" } else { "outside the end zone" },
            if z == 0.0 { ", in the middle" } else { ", by the sideline" }
        );
        Vec3::new(x, 0.0, z)
    }
    pub fn practice_reset(&mut self) {
        self.pr_result = String::new();
        self.pr_go = false;
        self.human_kept = false;
        if self.human_team < 0 {
            self.human_team = 0;
        }
        self.dive_end_();
        if self.level_up_() {
            return;
        }
        self.pr_fresh_();
        self.set_rep_speed_();
        self.pr_plays += 1;
        if self.pr_wind && !self.ttb && self.practice != "" {
            self.pr_wind_roll_();
        }
        if self.practice == "throw" {
            self.tp_reset_(false);
            return;
        }
        let t = if self.human_attacks_() { self.human_team } else { 1 - self.human_team };
        self.offence = t;
        self.holder = None;
        self.receiver = None;
        self.thrower = None;
        self.is_pull = false;
        self.rolling = false;
        self.windup_by = None;
        self.pending = None;
        self.windup_left = 0.0;
        self.release = None;
        let d = self.dir[ix(t, 2)];
        let base = self.practice_spot(t);
        self.calls_over_();
        let pr = self.practice.clone();
        if pr == "defence_drill" {
            self.dd_reset_(base);
            return;
        }
        if pr == "mark_drill" {
            self.md_reset_(base);
            return;
        }
        if pr == "leg_cut" {
            self.lc_reset_(base);
            return;
        }
        if pr == "breakaway" {
            self.bk_reset_(base);
            return;
        }
        if CUT_DRILLS.contains(&pr.as_str()) {
            self.cs_reset_(base);
            return;
        }
        if SMALL_DRILLS.contains(&pr.as_str()) {
            self.sd_reset_(base);
            return;
        }
        let room = (field::pitch_l() - 2.0) - base.x as f64 * d as f64;
        let gap = clampf((room - 6.0) / 6.0, 1.5, 3.0);
        let in_z = if absf(base.z as f64) > ZONE_MIDDLE { -signf(base.z as f64) * 5.0 } else { 5.0 };
        let tt = ix(t, 2);
        for i in 0..PLAYERS {
            let p = self.teams[tt][ix(i, 7)];
            self.pl[p].vel = Vec3::ZERO;
            self.pl[p].steer = Vec3::ZERO;
            self.pl[p].pos = if i == 0 {
                base
            } else {
                Vec3::new(
                    base.x as f64 + d as f64 * (4.0 + gap * i as f64),
                    0.0,
                    if i > 1 { base.z as f64 * 0.5 } else { base.z as f64 + in_z },
                )
            };
            self.pl[p].goal = self.pl[p].pos;
            let o = self.teams[1 - tt][ix(i, 7)];
            self.pl[p].mark = Some(o);
            self.pl[o].mark = Some(p);
        }
        for i in 0..PLAYERS {
            let q = self.teams[1 - tt][ix(i, 7)];
            self.pl[q].vel = Vec3::ZERO;
            self.pl[q].steer = Vec3::ZERO;
            self.pl[q].zone_role = ZONE_ROLES[ix(i, 7)].to_string();
            let mk = self.pl[q].mark.unwrap();
            self.pl[q].pos = self.pl[mk].pos + Vec3::new(d as f64 * 1.5, 0.0, -1.0);
            self.pl[q].goal = self.pl[q].pos;
        }
        self.disc.pos = base + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.disc.time = 0.0;
        let t0 = self.teams[tt][0];
        self.take_(Some(t0));
        if self.defence[1 - tt] == "zone" {
            for q in self.teams[1 - tt].clone() {
                let sp = self.zone_spot(Some(q), base, d);
                self.pl[q].pos = sp;
                self.pl[q].goal = self.pl[q].pos;
            }
            let mk = self.marker_();
            if let Some(mk) = mk {
                let ms = self.mark_side();
                self.pl[mk].pos = base + ms * MARK_DIST;
            }
        } else {
            let mk = self.marker_();
            if let Some(mk) = mk {
                let ms = self.mark_side();
                self.pl[mk].pos = base + ms * MARK_DIST;
            }
        }
        self.pick_human_();
        let tn = self.names[tt].clone();
        let zone = self.defence[1 - tt] == "zone";
        if pr == "defence" {
            let pl = self.play[tt].clone();
            let sk = self.spot_kind.clone();
            self.say(&format!(
                "Practice defence: {}'s disc, {}; {} offence, you're in {}",
                tn,
                sk,
                pl,
                if zone { "a cup" } else { "person to person" }
            ));
        } else {
            let extra = if pr == "offence" {
                if zone { "; against a cup".to_string() } else { format!("; person to person, {} stack", self.play[tt]) }
            } else {
                String::new()
            };
            let sk = self.spot_kind.clone();
            self.say(&format!("Practice {}: {}'s disc, {}{}", pr, tn, sk, extra));
        }
    }
    pub fn pr_fresh_(&mut self) {
        if self._pr_base.is_empty() {
            self._pr_base = dict! {
                "defence" => str_arr(&self.defence).duplicate(false),
                "force" => str_arr(&self.force).duplicate(false),
                "play" => str_arr(&self.play).duplicate(false)
            };
        } else {
            let a = self._pr_base.at("defence").arr();
            assign_strs(&mut self.defence, &a);
            let a = self._pr_base.at("force").arr();
            assign_strs(&mut self.force, &a);
            let a = self._pr_base.at("play").arr();
            assign_strs(&mut self.play, &a);
        }
        if self.practice == "defence" {
            let k = self.rng.randi_range(0, PLAYS.len() as i64 - 1);
            self.play[ix(1 - self.human_team, 2)] = PLAYS[ix(k, PLAYS.len())].to_string();
            let z = self.rng.randf() < PR_CUP;
            self.defence[ix(self.human_team, 2)] = (if z { "zone" } else { "person" }).to_string();
        }
        if self.practice == "offence" {
            let z = self.rng.randf() < PR_CUP;
            self.defence[ix(1 - self.human_team, 2)] = (if z { "zone" } else { "person" }).to_string();
            if self.defence[ix(1 - self.human_team, 2)] == "person" {
                self.play[ix(self.human_team, 2)] =
                    (if self.pr_stack_n % 2 == 0 { "vertical" } else { "horizontal" }).to_string();
                self.pr_stack_n += 1;
            }
        }
        self.defence_call = vec![String::new(), String::new()];
        self.set_play = String::new();
        self.set_left = 0.0;
        self.set_by = None;
        self.dishing = false;
        self.mark_guess = String::new();
        self.guess_lock = 0.0;
        self.calls_over_();
    }
    pub fn pr_choosing(&mut self) -> bool {
        self.pr_hold && self.practice != "" && self.phase == Phase::GOAL && self.phase_time >= PR_CHOICE_FROM
    }
    pub fn pr_dialog_on(&mut self) -> bool {
        if self.ttb {
            return self.ttb_done;
        }
        self.pr_wait_start || self.pr_choosing()
    }
    pub fn pr_next(&mut self) {
        if self.ttb && self.ttb_done {
            self.ttb_done = false;
            self.ttb_tries = 0;
            self.ttb_next_in = 0.05;
            return;
        }
        if self.pr_wait_start {
            self.pr_wait_start = false;
        } else if self.pr_choosing() {
            self.pr_go = true;
        }
    }
    pub fn pr_advance(&mut self) {
        if self.ttb && self.ttb_done {
            self.ttb_done = false;
            self.go_session(0);
            return;
        }
        if self.session_index() >= 0 && self.session_index() < SESSIONS.len() as i64 - 1 {
            self.level_next = true;
        }
        if self.pr_wait_start && self.level_next {
            self.pr_wait_start = false;
            self.level_go = true;
            let i = self.session_index() + 1;
            self.go_session(i);
            return;
        }
        if self.pr_choosing() && self.level_next {
            self.level_go = true;
            self.pr_go = true;
        }
    }
    pub fn practice_result_(&mut self, text: &str) {
        self.pr_result = text.to_string();
        self.say(text);
        self.holder = None;
        self.receiver = None;
        self.pending = None;
        self.disc.vel = Vec3::ZERO;
        self.disc.pos = Vec3::new(self.disc.pos.x as f64, maxf(0.05, minf(self.disc.pos.y as f64, 0.05)), self.disc.pos.z as f64);
        for t in 0..2usize {
            for q in self.teams[t].clone() {
                self.pl[q].role = "hold".to_string();
                self.pl[q].legs = Arr::new();
                self.pl[q].steer = Vec3::ZERO;
            }
        }
        self.set_phase(Phase::GOAL);
    }
    pub fn pr_count_(&mut self, hit: bool) {
        let kk = if hit { "hits" } else { "misses" };
        let n = self.pr_score.at(kk).i() + 1;
        self.pr_score.set(kk, n);
        let pt = if hit { 100.0 * self.pr_difficulty() } else { 0.0 };
        self.pr_points.push(pt);
        self.help_used = Dict::new();
        let sc = self.session_score();
        let bk = self.book_key_();
        let book = self.score_book.get(bk.as_str(), dict! {"best" => 0, "last" => 0, "plays" => 0}).dict();
        book.set("last", sc);
        let nb = if self.pr_points.len() as i64 >= SCORE_MIN_PLAYS {
            maxi(book.get("best", 0).i(), sc)
        } else {
            book.get("best", 0).i()
        };
        book.set("best", nb);
        let np = book.get("plays", 0).i() + 1;
        book.set("plays", np);
        self.score_book.set(bk.as_str(), book);
        self.pr_run.set(bk.as_str(), sc);
        let sk = get(PR_SKILL, self.practice.as_str()).unwrap_or("practice");
        self.skill_(sk, hit, true, -1);
        if hit && self.has_motion_() {
            let pr = self.practice.clone();
            let n = self.ramp.get(pr.as_str(), 0).i() + 1;
            self.ramp.set(pr.as_str(), n);
        }
        if hit
            && self.pr_score.at("hits").i() >= LEVEL_UP
            && self.session_index() >= 0
            && self.session_index() < SESSIONS.len() as i64 - 1
        {
            self.level_next = true;
        }
    }
    pub fn pr_difficulty(&mut self) -> f64 {
        let mut sp = 1.0;
        for (k, v) in SPEED_K.iter() {
            if absf(self.speed_now() - *k) < 0.01 {
                sp = *v;
            }
        }
        let wk: String;
        if self.practice != "" {
            wk = if self.pr_wind {
                self.pr_wind_kind.clone()
            } else if self.wind_base.length() < 0.1 {
                "none".to_string()
            } else {
                "strong".to_string()
            };
        } else {
            let wm = self.wind_mode_now();
            wk = if wm == "none" {
                "none".to_string()
            } else if wm == "gusting" {
                "gusting".to_string()
            } else {
                "strong".to_string()
            };
        }
        let wmax = if self.practice != "" || wk == "none" {
            1.0
        } else {
            lerpf(0.92, 1.0, clampf((self.wind_max_now() - 2.0) / (WIND_MAX_FULL - 2.0), 0.0, 1.0))
        };
        let mut help = 1.0;
        let used = self.help_used.duplicate(false);
        for (k, v) in self.help_on.items() {
            if v.truthy() {
                used.set(k, true);
            }
        }
        if self.practice != "" && self.rep_speed < 1.0 {
            used.set("slow", true);
        }
        for (k, v) in used.items() {
            if v.truthy() {
                help *= get(HELP_K, key_str(&k).as_str()).unwrap_or(1.0);
            }
        }
        sp * get(WIND_K, wk.as_str()).unwrap_or(0.85) * wmax * help
    }
    pub fn note_help(&mut self, on: Dict) {
        self.help_on = on.clone();
        for (k, v) in on.items() {
            if v.truthy() {
                self.help_used.set(k, true);
            }
        }
    }
    pub fn pr_pair(&mut self) -> String {
        get(PR_PAIRS, self.practice.as_str()).unwrap_or("").to_string()
    }
    pub fn pr_side(&mut self) -> String {
        if self.practice == "throw" {
            return "offence".to_string();
        }
        (if self.human_attacks_() { "offence" } else { "defence" }).to_string()
    }
    pub fn throw_skills_(&mut self, r: Shared<Release>, to: Option<PId>) -> Arr {
        let k = r.borrow().kind.clone();
        let out = Arr::new();
        if ["hammer", "blade", "scoober", "upside_down_backhand"].contains(&k.as_str()) {
            out.push("overheads");
        } else if k == "cloud" || k.contains("float") {
            out.push("floaters");
        } else if k.contains("forehand") || k == "push" {
            out.push("forehand");
        } else if k.contains("backhand") {
            out.push("backhand");
        }
        if self.holder.is_some() && to.is_some() {
            let hp = self.pl[self.holder.unwrap()].pos;
            let tp = self.pl[to.unwrap()].pos;
            if self.is_break(hp, tp) {
                out.push("breaking the mark");
            }
        }
        if r.borrow().huck {
            out.push("hucks");
        }
        out
    }
    pub fn sk_resolve_(&mut self, ok: bool) {
        for kv in self.sk_pending.items() {
            let k = kv.s();
            let off = self.offence;
            self.skill_(&k, ok, false, off);
        }
        self.sk_pending = Arr::new();
    }
    pub fn human_body_(&mut self, p: Option<PId>) -> bool {
        if self.multi() {
            return match p {
                Some(p) => self._hum.has(Key::P(p)),
                None => false,
            };
        }
        match p {
            None => false,
            Some(pp) => {
                let team = self.pl[pp].team;
                p == self.cutter_seat || (self.own_on() && self.own_of(team) == p) || p == self.pick_of(team)
            }
        }
    }
    pub fn session_score(&mut self) -> i64 {
        if self.pr_points.is_empty() {
            return 0;
        }
        let mut t = 0.0;
        for v in self.pr_points.items() {
            t += v.f();
        }
        (t / self.pr_points.len() as f64).round() as i64
    }
    pub fn book_key_(&mut self) -> String {
        if self.ttb {
            return "ttb".to_string();
        }
        if self.practice == "throw" { format!("throw {}", self.tp_level) } else { self.practice.clone() }
    }
    pub fn skill_(&mut self, k: &str, ok: bool, practice_only: bool, team: i64) {
        if practice_only && self.practice == "" {
            return;
        }
        let mut book: Dict = self.pr_skills.clone();
        if self.practice == "" {
            if team < 0 || !self.is_human(team) {
                return;
            }
            if !self.game_skills.has(team) {
                self.game_skills.set(team, Dict::new());
            }
            book = self.game_skills.at(team).dict();
        }
        let e = book.get(k, arr![0, 0]).arr();
        let a = e.at(0).i() + 1;
        let b = e.at(1).i() + (if ok { 1 } else { 0 });
        book.set(k, arr![a, b]);
    }
    pub fn end_practice_run(&mut self) {
        self.pr_run = Dict::new();
        self.pr_skills = Dict::new();
    }
    pub fn diagnosis(book: Dict) -> Arr {
        let rows = Arr::new();
        for (k, ev) in book.items() {
            let e = ev.arr();
            if e.at(0).i() >= SKILL_MIN {
                rows.push(arr![e.at(1).f() / e.at(0).f(), key_str(&k), e.at(1).i(), e.at(0).i()]);
            }
        }
        rows.sort_custom(|a, b| a.arr().at(0).f() < b.arr().at(0).f());
        let out = Arr::new();
        for i in 0..mini(SCORE_SHOWN, rows.len() as i64) {
            let r = rows.at(i).arr();
            if r.at(0).f() >= 0.8 {
                break;
            }
            let name = r.at(1).s().to_string();
            let adv = get(ADVICE, name.as_str()).unwrap_or(name.as_str());
            out.push(format!("Work on {} ({} of {})", adv, r.at(2).i(), r.at(3).i()));
        }
        if !rows.is_empty() && rows.at(-1).arr().at(0).f() >= 0.6 {
            let b = rows.at(-1).arr();
            out.push(format!("Strongest: {} ({} of {})", b.at(1).s(), b.at(2).i(), b.at(3).i()));
        }
        if out.is_empty() {
            out.push("Not enough plays yet to say what to work on");
        }
        out
    }
    pub fn practice_report(&mut self) -> Arr {
        if self.pr_run.is_empty() {
            return Arr::new();
        }
        let lines = Arr::new();
        let mut tot: i64 = 0;
        for (k, v) in self.pr_run.items() {
            let title = self.session_title_(&key_str(&k));
            lines.push(format!("{}: {}", title, v.i()));
            tot += v.i();
        }
        let n = self.pr_run.len();
        lines.push(format!(
            "TOTAL {} over {} session{} (average {} of 100)",
            tot,
            n,
            if n == 1 { "" } else { "s" },
            (tot as f64 / n as f64).round() as i64
        ));
        for v in Match::diagnosis(self.pr_skills.clone()).items() {
            lines.push(v);
        }
        lines
    }
    pub fn session_title_(&mut self, k: &str) -> String {
        if k == "ttb" {
            return "The throw bundle".to_string();
        }
        if k.starts_with("throw ") {
            return format!("Throws {}", k.split(' ').nth(1).unwrap_or(""));
        }
        for i in 0..SESSIONS.len() {
            if SESSIONS[i].0 == k {
                let was = self.practice.clone();
                self.practice = k.to_string();
                let n = self.session_name();
                self.practice = was;
                return n.split(':').next().unwrap_or("").to_string();
            }
        }
        k.to_string()
    }
    pub fn game_score(&mut self, t: i64) -> i64 {
        let mut parts: Vec<(f64, f64)> = Vec::new();
        let mine_sk = self.game_skills.get(t, Dict::new()).dict();
        let mut thr = [0i64, 0i64];
        for k in ["forehand", "backhand", "overheads", "floaters"] {
            let e = mine_sk.get(k, arr![0, 0]).arr();
            thr[0] += e.at(0).i();
            thr[1] += e.at(1).i();
        }
        if thr[0] > 0 {
            parts.push((35.0, thr[1] as f64 / thr[0] as f64));
        }
        for (name, w) in [("catching", 15.0), ("defence", 30.0)] {
            let e2 = mine_sk.get(name, arr![0, 0]).arr();
            if e2.at(0).i() > 0 {
                parts.push((w, e2.at(1).f() / e2.at(0).i() as f64));
            }
        }
        if t >= 0 {
            let mine = self.score[ix(t, 2)];
            let theirs = self.score[ix(1 - t, 2)];
            let gt = self.game_to();
            parts.push((
                20.0,
                if mine > theirs {
                    1.0
                } else {
                    clampf(0.5 + 0.5 * (mine - theirs) as f64 / maxf(gt as f64, 1.0), 0.0, 0.9)
                },
            ));
        }
        let mut wsum = 0.0;
        let mut v = 0.0;
        for p in parts.iter() {
            wsum += p.0;
            v += p.0 * p.1;
        }
        if wsum > 0.0 {
            let d = self.pr_difficulty();
            (100.0 * v / wsum * d).round() as i64
        } else {
            0
        }
    }
    pub fn game_report(&mut self, t: i64) -> Arr {
        let nm = self.names[ix(t, 2)].clone();
        let sc = self.game_score(t);
        let lines = arr![format!("{}: YOUR SCORE {} of 100", nm, sc)];
        let gs = self.game_skills.get(t, Dict::new()).dict();
        for v in Match::diagnosis(gs).items() {
            lines.push(v);
        }
        lines
    }
    pub fn has_motion_(&mut self) -> bool {
        if self.practice == "throw" {
            let lv = TP_LEVELS[clampi(self.tp_level - 1, 0, TP_LEVELS.len() as i64 - 1) as usize];
            return lv.2 || lv.3;
        }
        self.practice != ""
    }
    pub fn set_rep_speed_(&mut self) {
        self.rep_speed = 1.0;
    }
    pub fn session_index(&mut self) -> i64 {
        if self.ttb {
            return -1;
        }
        if self.pickup && self.small_game {
            for i in 0..SESSIONS.len() {
                if SESSIONS[i].0 == "game4" {
                    return i as i64;
                }
            }
        }
        for i in 0..SESSIONS.len() {
            if SESSIONS[i].0 == self.practice && (self.practice != "throw" || SESSIONS[i].1 == self.tp_level) {
                return i as i64;
            }
        }
        -1
    }
    pub fn go_session(&mut self, i: i64) {
        let s = SESSIONS[clampi(i, 0, SESSIONS.len() as i64 - 1) as usize];
        self.start_practice(s.0, s.1);
    }
    pub fn step_session(&mut self, step: i64) -> bool {
        let i = self.session_index();
        let n = SESSIONS.len() as i64;
        let j = if i < 0 {
            if step > 0 { 0 } else { n - 1 }
        } else {
            clampi(i + step, 0, n - 1)
        };
        if j == i {
            return false;
        }
        self.go_session(j);
        true
    }
    pub fn level_up_(&mut self) -> bool {
        if !(self.level_next && self.level_go) {
            return false;
        }
        self.level_next = false;
        self.level_go = false;
        self.level_ups += 1;
        let i = self.session_index() + 1;
        self.go_session(i);
        let n = self.session_name();
        self.say(&format!("Next: {}", n));
        true
    }
    pub fn session_name(&mut self) -> String {
        if self.ttb {
            return "The throw bundle: make every throw".to_string();
        }
        if self.pickup && self.small_game {
            return "Beginners' game: four a side, a small pitch".to_string();
        }
        let s: &str = match self.practice.as_str() {
            "throw" => {
                let n = self.tp_name();
                return format!("Throws {}: {}", self.tp_level, n);
            }
            "offence" => "Offence: two whole teams",
            "defence_drill" => "Defence 1: a thrower and a receiver",
            "mark_drill" => "Mark: keep the thrower to the open side",
            "leg_cut" => "Cuts: throw the leg that is open",
            "breakaway" => "Breakaway: three on three, throw on the catch",
            "you_cut" => "You cut: deep, under, across; get open",
            "deep_time" => "You cut: time the deep cut to her catch",
            "moving_recv" => "You receive: walk to where the mark is not",
            "swings" => "Swings: forehands out, backhands back",
            "cup_pop" => "Against the cup: get it to the popper",
            "cup_def" => "In the cup: keep it from the popper",
            "wall" => "The wall: how far apart, and still stop it",
            "wall_throw" => "Through the wall: find the gap",
            "trap" => "Sideline trap: hold it on the line",
            "trap_o" => "Out of the trap: off the line and across",
            "lanes" => "In the lanes: keep the disc behind you",
            "lanes_o" => "Up the line: gain ground past the lanes",
            "pepper" => "Peppermill: back under, or away",
            "triangle" => "Triangle cuts: three cutters, hit the open one",
            "gates" => "Gates: two against three, hold till the third",
            "gates_o" => "Through the gates: beat the two before the third",
            "box3" => "Three boxes: held to your box, slow them as one",
            "box3_o" => "Past the boxes: a defender in each box",
            "game4" => "Beginners' game: four a side, a small pitch",
            "cupmove" => "Cup movement: across with it, trap it again",
            "cupmove_o" => "Out of the trap: off the line, keep it moving",
            "wzone" => "Whole zone game: seven a side, wait for the zone",
            "deep_def" => "Deep defence: play off her, still make the play",
            "walk_def" => "Walking, defence: see the thrower and your receiver",
            "deep_cut" => "Deep cut: beat the defender playing off you",
            "defence" => "Defence 2: two whole teams",
            _ => "",
        };
        s.to_string()
    }
    pub fn mark_side(&mut self) -> Vec3 {
        let v = self.mark_side_flat();
        if crate::fixes::thrower_pivot() && self.pivot_ang != 0.0 && self.holder.is_some() {
            let d = self.dir[ix(self.offence, 2)] as f64;
            let fwd = Vec3::new(d, 0.0, 0.0);
            let right = fwd.cross(Vec3::UP);
            let (a, b) = (v.dot(fwd), v.dot(right));
            let (c, s) = (self.pivot_ang.cos(), self.pivot_ang.sin());
            return (fwd * (a * c - b * s) + right * (a * s + b * c)).normalized();
        }
        v
    }
    fn mark_side_flat(&mut self) -> Vec3 {
        let off = ix(self.offence, 2);
        let nof = ix(1 - self.offence, 2);
        let d = self.dir[off];
        let right = Vec3::new(d as f64, 0.0, 0.0).cross(Vec3::UP);
        let f: String = if self.defence[nof] == "zone" { "middle".to_string() } else { self.force_now(1 - self.offence) };
        let hz: f64 = match self.holder {
            Some(h) => self.pl[h].pos.z as f64,
            None => self.disc.pos.z as f64,
        };
        let mut lateral = Vec3::ZERO;
        let strike = self.strike_left.at(1 - self.offence).f() > 0.0 || {
            self.mark_pose_now() == "strike" && self.defence[nof] != "zone"
        };
        if strike && f != "straight" {
            let forced = self.mark_side_force(&f, right, hz);
            return (Vec3::new(d as f64, 0.0, 0.0) - forced * 0.6).normalized();
        }
        match f.as_str() {
            "forehand" => lateral = -right,
            "backhand" => lateral = right,
            "middle" => {
                lateral = if absf(hz) > ZONE_MIDDLE { Vec3::new(0.0, 0.0, signf(hz)) } else { self.middle_mark_(right) };
            }
            "straight" => return Vec3::new(d as f64, 0.0, 0.0),
            "home" | "away" if crate::fixes::force_home_away() => lateral = Vec3::new(0.0, 0.0, home_sign(&f)),
            "trap" => {
                lateral = if hz != 0.0 { Vec3::new(0.0, 0.0, -signf(hz)) } else { -right };
            }
            _ => {}
        }
        (Vec3::new(d as f64 * 0.6, 0.0, 0.0) + lateral * 1.4).normalized()
    }
    pub fn mark_side_force(&mut self, f: &str, right: Vec3, hz: f64) -> Vec3 {
        match f {
            "forehand" => return -right,
            "backhand" => return right,
            "middle" => {
                return if absf(hz) > ZONE_MIDDLE { Vec3::new(0.0, 0.0, signf(hz)) } else { self.middle_mark_(right) };
            }
            "trap" => {
                return if hz != 0.0 { Vec3::new(0.0, 0.0, -signf(hz)) } else { -right };
            }
            "home" | "away" if crate::fixes::force_home_away() => return Vec3::new(0.0, 0.0, home_sign(f)),
            _ => {}
        }
        Vec3::ZERO
    }
    pub fn middle_mark_(&mut self, right: Vec3) -> Vec3 {
        if self.defence[ix(1 - self.offence, 2)] == "zone" || self.holder.is_none() {
            return -right;
        }
        let h = self.holder.unwrap();
        if self._mid_holder == self.holder {
            return self._mid_lat;
        }
        self._mid_holder = self.holder;
        self._mid_lat = -right;
        let d = self.dir[ix(self.offence, 2)];
        let mut best: Option<PId> = None;
        for q in self.teams[ix(self.offence, 2)].clone() {
            if q == h
                || self.pl[q].benched
                || (self.pl[q].pos.x as f64 - self.pl[h].pos.x as f64) * d as f64 > 3.0
                || self.pl[q].pos.distance_to(self.pl[h].pos) > MID_HANDLER
            {
                continue;
            }
            if best.is_none() || self.pl[q].pos.distance_to(self.pl[h].pos) < self.pl[best.unwrap()].pos.distance_to(self.pl[h].pos) {
                best = Some(q);
            }
        }
        if let Some(b) = best {
            if absf(self.pl[b].pos.z as f64 - self.pl[h].pos.z as f64) > 1.0 {
                self._mid_lat = Vec3::new(0.0, 0.0, -signf(self.pl[b].pos.z as f64 - self.pl[h].pos.z as f64));
            }
        }
        self._mid_lat
    }
    pub fn is_break(&mut self, from: Vec3, to: Vec3) -> bool {
        let m = self.marker_();
        if m.is_none() || self.pl[m.unwrap()].pos.distance_to(from) > COUNT_RANGE || self.mark_off() {
            return false;
        }
        let v = Vec3::new(to.x as f64 - from.x as f64, 0.0, to.z as f64 - from.z as f64);
        let side = Vec3::new(0.0, 0.0, signf(self.mark_side().z as f64));
        v.length() > 0.1 && v.normalized().dot(side) > 0.45
    }
    pub fn mark_straight(&mut self) -> bool {
        absf(self.mark_side().z as f64) < 0.1
    }
    pub fn mark_can_block(&mut self, r: Shared<Release>) -> bool {
        let h = match self.holder {
            None => return false,
            Some(h) => h,
        };
        let ms = self.mark_side();
        if absf(ms.z as f64) < 0.1 {
            return true;
        }
        let kind = r.borrow().kind.clone();
        let side = match crate::throw_solver::kinds(&kind) {
            Some(k) => k[4] * self.pl[h].hand(),
            None => 0.0,
        };
        let right = Vec3::new(self.dir[ix(self.offence, 2)] as f64, 0.0, 0.0).cross(Vec3::UP);
        (right * signf(side)).z as f64 * ms.z as f64 > 0.0
    }
    pub fn mark_pose_now(&mut self) -> String {
        match self.marker_() {
            None => String::new(),
            Some(m) => self.mark_pose.at(self.pl[m].team).s().to_string(),
        }
    }
    pub fn mark_pose_seen(&mut self) -> String {
        self.mark_pose_now()
    }
    pub fn mark_dist(&mut self) -> f64 {
        let p = self.mark_pose_now();
        if crate::fixes::mark_level() && (p.is_empty() || p == "strike") {
            return MARK_DIST_LEVEL;
        }
        get(POSE_DIST, p.as_str()).unwrap_or(MARK_DIST)
    }
    pub fn mark_level_side(ms: Vec3, df: f64, dl: f64) -> Vec3 {
        let lat = ms.z as f64;
        if absf(lat) < 0.05 {
            return ms;
        }
        let f = Vec3::new(df, 0.0, 0.0);
        let l = Vec3::new(0.0, 0.0, signf(lat));
        let mut ang = absf(lat).atan2(ms.x as f64 * df);
        let lv = deg_to_rad(MARK_LEVEL_DEG);
        if dl > 0.0 && ang < lv {
            ang += (lv - ang) * minf(dl, 1.0);
        }
        ang = minf(ang, lv);
        (f * ang.cos() + l * ang.sin()).normalized()
    }
    pub fn mark_class(r: Shared<Release>) -> String {
        let r = r.borrow();
        if r.kind.starts_with("high_")
            || ["hammer", "blade", "scoober", "upside_down_backhand"].contains(&r.kind.as_str())
            || r.high > 0.3
        {
            return "high".to_string();
        }
        if r.kind == "cloud" || r.floaty > 0.0 || r.touch {
            return "float".to_string();
        }
        if r.kind.starts_with("low_") || r.bounce > 0.0 {
            return "low".to_string();
        }
        "flat".to_string()
    }
    pub fn set_mark_pose(&mut self, t: i64, pose: &str) -> String {
        if t < 0 || self.offence == t {
            return String::new();
        }
        let cur = self.mark_pose.at(t).s().to_string();
        self.mark_pose.set(t, if cur == pose { "" } else { pose });
        let num = match self.human {
            Some(h) => self.pl[h].number,
            None => 0,
        };
        let now = self.mark_pose.at(t).s().to_string();
        self.say(&format!("#{}: {}", num, get(POSE_NAMES, now.as_str()).unwrap()));
        self.mark_pose.at(t).s().to_string()
    }
    pub fn help_calls_(&mut self, dt: f64) {
        self._help_t -= dt;
        if self._help_t > 0.0 {
            return;
        }
        self._help_t = HELP_EVERY;
        let m = self.marker_();
        if m.is_none() || self.holder.is_none() {
            return;
        }
        let m = m.unwrap();
        let h = self.holder.unwrap();
        let mteam = ix(self.pl[m].team, 2);
        if self.defence[mteam] == "zone" || self.pl[m].pos.distance_to(self.pl[h].pos) > COUNT_RANGE {
            return;
        }
        if !self.help_call.is_empty() && self.clock - self.help_call.at("t").f() < HELP_GAP {
            return;
        }
        let d = self.dir[ix(self.offence, 2)];
        let ms = self.mark_side();
        let brk = signf(ms.z as f64);
        let face = Vec3::new(
            self.pl[h].pos.x as f64 - self.pl[m].pos.x as f64,
            0.0,
            self.pl[h].pos.z as f64 - self.pl[m].pos.z as f64,
        );
        if face.length() < 0.1 {
            return;
        }
        let m_right = face.normalized().cross(Vec3::UP);
        let mut best: Option<PId> = None;
        let mut best_free = HELP_OPEN;
        for q in self.teams[ix(self.offence, 2)].clone() {
            if q == h
                || self.pl[q].benched
                || self.pl[q].pos.distance_to(self.pl[h].pos) > HELP_RANGE
                || (self.pl[q].pos.x as f64 - self.pl[h].pos.x as f64) * (d as f64) < -2.0
            {
                continue;
            }
            let mut free = 1e9;
            for o in self.teams[mteam].clone() {
                if !self.pl[o].benched {
                    free = minf(free, self.pl[o].pos.distance_to(self.pl[q].pos));
                }
            }
            if free > best_free {
                best_free = free;
                best = Some(q);
            }
        }
        if best.is_none() {
            return;
        }
        let best = best.unwrap();
        let mut text = String::new();
        let mut side: i64 = 0;
        let lat = (self.pl[best].pos.z as f64 - self.pl[h].pos.z as f64) * brk;
        let to_thrower = Vec3::new(
            self.pl[h].pos.x as f64 - self.pl[best].pos.x as f64,
            0.0,
            self.pl[h].pos.z as f64 - self.pl[best].pos.z as f64,
        );
        let coming = to_thrower.length() > 0.1 && self.pl[best].vel.dot(to_thrower.normalized()) >= HELP_COMING;
        if brk != 0.0 && lat >= INSIDE_W && self.mark_around() < 0.6 {
            text = "No around!".to_string();
        } else if coming {
            side = if (self.pl[best].pos - self.pl[m].pos).dot(m_right) > 0.0 { 1 } else { -1 };
            text = format!("Coming up on your {}!", if side > 0 { "right" } else { "left" });
        }
        if text == "" || self.clock - self._help_said.get(text.as_str(), -1e9).f() < HELP_AGAIN {
            return;
        }
        let mut by: Option<PId> = None;
        for o in self.teams[mteam].clone() {
            if o != m
                && !self.pl[o].benched
                && (by.is_none() || self.pl[o].pos.distance_to(self.pl[best].pos) < self.pl[by.unwrap()].pos.distance_to(self.pl[best].pos))
            {
                by = Some(o);
            }
        }
        if by.is_none() {
            return;
        }
        let by = by.unwrap();
        self._help_said.set(text.as_str(), self.clock);
        self.help_call = dict! {"text" => text.as_str(), "side" => side, "by" => Var::P(by), "t" => self.clock};
        let bn = self.pl[by].number;
        self.say(&format!("#{}: {}", bn, text));
        if !self.is_h_(Some(m)) || !self.is_human(self.pl[m].team) {
            let mut want = 1.0;
            if side != 0 {
                let on_break = (self.pl[best].pos.z as f64 - self.pl[h].pos.z as f64) * brk > 1.0;
                if !on_break {
                    return;
                }
                want = if lat >= INSIDE_W { 1.0 } else { -1.0 };
            }
            self.mark_lean.set(self.pl[m].team, want);
            self._lean_t = HELP_HOLD;
        }
    }
    pub fn help_call_shown(&mut self) -> Dict {
        if self.help_call.is_empty()
            || self.clock - self.help_call.at("t").f() > HELP_SHOW
            || self.human.is_none()
            || { let m = self.marker_(); self.human != m }
        {
            return Dict::new();
        }
        self.help_call.clone()
    }
    pub fn ai_mark_pose_(&mut self, dt: f64) {
        let m = self.marker_();
        if m.is_none() || self.phase != Phase::HOLD {
            return;
        }
        let m = m.unwrap();
        let mteam = self.pl[m].team;
        if self.is_h_(Some(m)) && self.is_human(mteam) {
            return;
        }
        self._pose_t -= dt;
        if self._pose_t > 0.0 {
            return;
        }
        self._pose_t = POSE_EVERY;
        let mut u = self.pose_rng.randf();
        let mut pose = String::new();
        let mut shares: Vec<(&str, f64)> = POSE_SHARE.to_vec();
        let over = self.leaning(mteam, "overhead");
        if over > 0.0 {
            let more = LEARN_POSE * over;
            for s in shares.iter_mut() {
                if s.0 == "deny_high" {
                    s.1 = s.1 + more;
                }
            }
            for s in shares.iter_mut() {
                if s.0 == "tight" {
                    s.1 = maxf(0.0, s.1 - more * 0.5);
                }
            }
        }
        let dh = self.adapt_deny_high();
        if dh > 0.0 {
            for s in shares.iter_mut() {
                if s.0 == "deny_high" {
                    s.1 += dh;
                } else if s.0 == "tight" {
                    s.1 = maxf(0.0, s.1 - dh * 0.5);
                }
            }
        }
        for (k, v) in shares.iter() {
            u -= *v;
            if u < 0.0 {
                pose = k.to_string();
                break;
            }
        }
        if pose == "deny_high" && self.defence[ix(mteam, 2)] == "zone" {
            pose = String::new();
        }
        self.mark_pose.set(mteam, pose.as_str());
    }
    pub fn mark_around(&mut self) -> f64 {
        let m = self.marker_();
        if m.is_none() || self.holder.is_none() {
            return 0.5;
        }
        let m = m.unwrap();
        let h = self.holder.unwrap();
        let ms = self.mark_side();
        if absf(ms.z as f64) < 0.1 {
            return 0.5;
        }
        let off = Vec3::new(
            self.pl[m].pos.x as f64 - self.pl[h].pos.x as f64,
            0.0,
            self.pl[m].pos.z as f64 - self.pl[h].pos.z as f64,
        );
        if off.length() < 0.3 {
            return 0.5;
        }
        let ang = rad_to_deg((off.z as f64 * signf(ms.z as f64)).atan2(off.x as f64 * self.dir[ix(self.offence, 2)] as f64));
        clampf((ang - AROUND_DEG[0]) / (AROUND_DEG[1] - AROUND_DEG[0]), 0.0, 1.0)
    }
    pub fn cover_k(&mut self, inside: bool) -> f64 {
        let a = self.mark_around();
        lerpf(COVER_K[0], COVER_K[1], if inside { 1.0 - a } else { a })
    }
    pub fn mark_leaned_(&mut self, p: Option<PId>, dt: f64) -> Vec3 {
        let p = p.unwrap();
        let ms = self.mark_side();
        let pteam = self.pl[p].team;
        if absf(ms.z as f64) < 0.1 || self.is_h_(Some(p)) || self.holder.is_none() || self.defence[ix(pteam, 2)] == "zone" {
            return ms;
        }
        let h = self.holder.unwrap();
        self._lean_t -= dt;
        if self._lean_t <= 0.0 {
            self._lean_t = LEAN_EVERY;
            let d = self.dir[ix(self.offence, 2)];
            let brk = signf(ms.z as f64);
            let mut inside = 0.0;
            let mut around = 0.0;
            for q in self.teams[ix(self.offence, 2)].clone() {
                if q == h || self.pl[q].benched || self.pl[q].pos.distance_to(self.pl[h].pos) > THREAT_RANGE {
                    continue;
                }
                let lat = (self.pl[q].pos.z as f64 - self.pl[h].pos.z as f64) * brk;
                if lat < 1.0 || (self.pl[q].pos.x as f64 - self.pl[h].pos.x as f64) * (d as f64) < -2.0 {
                    continue;
                }
                let mut free = 8.0;
                for o in self.teams[ix(pteam, 2)].clone() {
                    if o != p && !self.pl[o].benched {
                        free = minf(free, self.pl[o].pos.distance_to(self.pl[q].pos));
                    }
                }
                if lat < INSIDE_W {
                    inside += free;
                } else {
                    around += free;
                }
            }
            let want = if inside + around < 0.5 { 0.0 } else { (around - inside) / (around + inside) };
            self.mark_lean.set(pteam, want);
        }
        let lean = deg_to_rad(MARK_LEAN * self.mark_lean.at(pteam).f());
        let f = Vec3::new(self.dir[ix(self.offence, 2)] as f64, 0.0, 0.0);
        let l = Vec3::new(0.0, 0.0, signf(ms.z as f64));
        let ang = ms.dot(l).atan2(ms.dot(f)) + lean;
        (f * ang.cos() + l * ang.sin()).normalized()
    }
    pub fn throw_(&mut self, r: Shared<Release>, to: Option<PId>) {
        let mut to = to;
        self.pop_on_swing_(r.clone(), to);
        let mut pressure = 1.0;
        let marker = self.marker_();
        let human_marked = self.human_marking_();
        let h = self.holder.unwrap();
        let hpos = self.pl[h].pos;
        let o_class = self.o_throw_of(r.clone(), hpos, to);
        let arrival0 = r.borrow().arrival;
        let breaking = self.is_break(hpos, arrival0);
        let blockable = self.mark_can_block(r.clone());
        let straight = self.mark_straight();
        let off = self.offence;
        let noff = 1 - self.offence;
        let marked = marker.is_some()
            && self.pl[marker.unwrap()].pos.distance_to(self.pl[h].pos) < COUNT_RANGE
            && !self.mark_off();
        self.last_break = breaking;
        self.last_gain = (arrival0.x as f64 - self.pl[h].pos.x as f64) * self.dir[ix(off, 2)] as f64;
        self.zb_open_(to, &r);
        self.zc_released_(to, &r);
        if marked {
            pressure = if breaking { 2.2 } else { 1.6 };
            if self.zb_on() {
                pressure *= zonebeat::ZB_ZONE_MARK;
            }
        }
        if r.borrow().kind == "lefty_forehand" {
            pressure *= LEFTY_ERROR;
        }
        pressure *= self.pl[h].inner.as_ref().unwrap().borrow().shake();
        pressure /= self.skill_k[ix(off, 2)];
        let aim_len = arrival0.distance_to(self.pl[h].pos);
        let mut long_k =
            1.0 + maxf(aim_len - HUCK_ERR_FROM, 0.0) / 10.0 * HUCK_ERR_PER * (1.0 + self.wind.length() / HUCK_ERR_WIND);
        if r.borrow().power {
            long_k *= POWER_ERR;
        }
        let mut yaw_err = self.rng.randfn(0.0, deg_to_rad(1.0) * pressure * long_k);
        let mut speed_err = 1.0 + self.rng.randfn(0.0, 0.015 * pressure * long_k);
        if self.practice == "throw" && self.tp_basket() && self.basket_locked {
            yaw_err = 0.0;
            speed_err = 1.0;
        }
        if self.scripted {
            yaw_err = 0.0;
            speed_err = 1.0;
        }
        self.basket_locked = false;
        let aimed = arrival0.distance_to(self.pl[h].pos);
        let aimed_at = Vec3::new(arrival0.x as f64, 0.0, arrival0.z as f64);
        let st = r.borrow().state.clone().unwrap();
        let s0 = st.borrow().copy();
        st.borrow_mut().turn(yaw_err);
        {
            let mut sm = st.borrow_mut();
            sm.vel = sm.vel * speed_err;
        }
        let wind = self.wind;
        let path = crate::disc_flight::simulate(&st.borrow(), crate::throw_solver::SOLVE_DT, 0.0, 12.0, wind);
        r.borrow_mut().path = path;
        let hp2 = self.pl[h].pos;
        let flat_to = Vec3::new(aimed_at.x as f64 - hp2.x as f64, 0.0, aimed_at.z as f64 - hp2.z as f64);
        if flat_to.length() > 0.1
            && crate::throw_solver::dips(&r.borrow().path, hp2, flat_to.normalized(), aimed - 0.5)
        {
            let mut s0m = s0;
            s0m.turn(yaw_err);
            let path = crate::disc_flight::simulate(&s0m, crate::throw_solver::SOLVE_DT, 0.0, 12.0, wind);
            r.borrow_mut().path = path;
        }
        {
            let mut rm = r.borrow_mut();
            let last = rm.path[rm.path.len() - 1].1;
            rm.arrival = last;
        }
        let who = self.holder;
        self.release = Some(r.clone());
        self.release_(who, r.clone(), to);
        self.aim_spot = aimed_at;
        if let Some(tp) = to {
            self.last_aim = dict! {
                "recv_d" => self.pl[tp].pos.distance_to(aimed_at),
                "recv_v" => self.pl[tp].vel.length(),
                "flight" => r.borrow().flight_time
            };
        }
        let n = self.stats.at("throws").i() + 1;
        self.stats.set("throws", n);
        self.pstat_(who, "throws");
        let kind = r.borrow().kind.clone();
        let key = format!("throws{}", off);
        let n = self.stats.get(key.as_str(), 0).i() + 1;
        self.stats.set(key.as_str(), n);
        let key = format!("k{}_{}", off, kind);
        let n = self.stats.get(key.as_str(), 0).i() + 1;
        self.stats.set(key.as_str(), n);
        let mut fl: Vec<&str> = Vec::new();
        if r.borrow().touch {
            fl.push("touch");
        }
        if r.borrow().inside_out {
            fl.push("io");
        }
        for f in fl {
            let key = format!("k{}_{}", off, f);
            let n = self.stats.get(key.as_str(), 0).i() + 1;
            self.stats.set(key.as_str(), n);
        }
        let band = format!(
            "len{}_{}",
            off,
            if aimed < 15.0 { "short" } else if aimed < 30.0 { "medium" } else { "long" }
        );
        let n = self.stats.get(band.as_str(), 0).i() + 1;
        self.stats.set(band.as_str(), n);
        self.last_band = band;
        let key = format!("hold{}", off);
        let n = self.stats.get(key.as_str(), 0.0).f() + self.hold_time;
        self.stats.set(key.as_str(), n);
        if !self.scripted && self.guess_blocks_(r.clone(), who, &o_class, human_marked, blockable, straight) {
            return;
        }
        if self.defence[ix(noff, 2)] == "zone" {
            let wp = self.pl[who.unwrap()].pos;
            let pth = {
                let rb = r.borrow();
                let a = Arr::new();
                for e in rb.path.iter() {
                    a.push(arr![e.0, e.1]);
                }
                a
            };
            let cup = self.cup_blocker(wp, pth);
            let cup_k = if kind.starts_with("low_") || r.borrow().inside_out { THROUGH_BLOCK_K } else { 1.0 };
            if cup.is_some() && !self.scripted && self.rng.randf() < self.tune.at("cup_block").f() * cup_k * self.zb.open_k {
                let c = cup.unwrap();
                if self.zb_on() {
                    let k = format!("cup_blocked_{}", self.zb.plan);
                    self.zb_count(&k);
                }
                let n = self.stats.at("blocks").i() + 1;
                self.stats.set("blocks", n);
                let nm = self.names[ix(noff, 2)].clone();
                let cn = self.pl[c].number;
                self.say(&format!("{} #{} blocks it in the cup", nm, cn));
                self.pstat_(Some(c), "blocks");
                self.blocked_(who);
                let cp = self.pl[c].pos;
                self.turnover_(Vec3::new(cp.x as f64, 0.0, cp.z as f64), "cup block", None);
                return;
            }
        }
        let zone = self.defence[ix(noff, 2)] == "zone";
        let mut hand = self.tune.at("hand_block").f() * (if zone { self.tune.at("zone_hand").f() } else { 1.0 });
        let pose = if marked { self.mark_pose_now() } else { String::new() };
        let cls = Match::mark_class(r.clone());
        hand *= pose_hand(pose.as_str(), cls.as_str());
        if cls == "high" && zone {
            hand *= 1.0 + LEARN_JUMP * self.leaning(noff, "overhead");
        }
        let inside_out = r.borrow().inside_out;
        if inside_out {
            hand *= if straight { 0.0 } else { IO_HAND * self.cover_k(true) };
        } else if kind == "lefty_forehand" {
            hand *= LEFTY_HAND;
        }
        if !inside_out && !straight {
            hand *= self.cover_k(false);
        }
        if self.no_break_on() {
            hand *= NO_BREAK_HAND;
        }
        if !self.is_human(noff) {
            let fv = self.fav(noff, who);
            let wp = self.pl[who.unwrap()].pos;
            let arr_ = r.borrow().arrival;
            let fl = Vec2::new(arr_.x as f64 - wp.x as f64, arr_.z as f64 - wp.z as f64).length();
            let (oi, outside_in) = (inside_out, r.borrow().outside_in);
            if !fv.is_empty() && {
                let k = Match::fav_key(&kind, oi, outside_in && kind != "hammer", fl >= FAV_HUCK);
                &*fv.at("key").s() == k.as_str()
            } {
                hand *= 1.0 + FAV_HAND * fv.at("lean").f();
            }
        }
        if cls == "high" {
            hand *= self.adapt_hand_k(marker);
        }
        hand *= self.adapt_side_k(marker, &kind);
        let inside_brk = breaking && inside_out && !straight && !blockable;
        let striking = false;
        if marked && !self.scripted && (blockable || inside_brk) && self.rng.randf() < hand {
            let n = self.stats.at("blocks").i() + 1;
            self.stats.set("blocks", n);
            let nm = self.names[ix(noff, 2)].clone();
            let mk = marker.unwrap();
            let mn = self.pl[mk].number;
            self.say(&format!(
                "{} #{} gets a hand to the {}",
                nm,
                mn,
                if striking { "throw to the force side" } else { "break throw" }
            ));
            self.highlight_("Hand block", marker, HL_HAND);
            self.pstat_(marker, "blocks");
            self.blocked_(who);
            let wp = self.pl[who.unwrap()].pos;
            let ms = self.mark_side();
            self.turnover_(Vec3::new(wp.x as f64, 0.0, wp.z as f64) + ms, "hand block", None);
            return;
        }
        let dished = self.dishing;
        self.dishing = false;
        self.set_phase(Phase::FLIGHT);
        if let Some(tp) = to {
            self.pl[tp].role = "receive".to_string();
            let g = self.catch_spot_(Some(tp), r.clone());
            self.pl[tp].goal = g;
        }
        let w = who.unwrap();
        if !dished
            && to.is_some()
            && !self.is_human(off)
            && self.handler_slot_(w)
            && self.o_style(off) == "handler"
            && self.defence[ix(noff, 2)] != "zone"
            && self.set_play == ""
            && aimed < GIVE_GO_LEN
            && !self.is_pull
        {
            let open2 = if absf(self.mark_side().z as f64) > 0.1 { -signf(self.mark_side().z as f64) } else { 1.0 };
            self.pl[w].role = "cut".to_string();
            let wpos = self.pl[w].pos;
            let dd = self.dir[ix(off, 2)] as f64;
            let to_v = self.in_field_(Vec3::new(wpos.x as f64 + dd * GO_AHEAD * 0.75, 0.0, wpos.z as f64 + open2 * 3.0));
            self.pl[w].legs = arr![dict! {"to" => to_v, "t" => LEG_MAX}];
            self.pl[w].goal = self.pl[w].legs.at(0).dict().at("to").v3();
            self.pl[w].timer = self.rng.randf_range(OPEN_AFTER[0], OPEN_AFTER[1]);
            let n = self.stats.get("give_go", 0).i() + 1;
            self.stats.set("give_go", n);
        } else if self.cont_cuts && !dished && to.is_some() && self.set_play == "" && Some(w) != self.cont_by {
            self.cont_give_go_(w, aimed);
        }
        if dished {
            let open = if absf(self.mark_side().z as f64) > 0.1 { -signf(self.mark_side().z as f64) } else { 1.0 };
            self.pl[w].role = "set_go".to_string();
            self.pl[w].timer = 3.0;
            let wpos = self.pl[w].pos;
            let dd = self.dir[ix(off, 2)] as f64;
            self.pl[w].goal = Vec3::new(
                clampf(wpos.x as f64 + dd * GO_AHEAD, -field::pitch_l() + 2.0, field::pitch_l() - 2.0),
                0.0,
                clampf(wpos.z as f64 + open * 3.0, -field::pitch_w() + 2.0, field::pitch_w() - 2.0),
            );
            self.set_left = 3.0;
        }
        self.zb_release_(w, to, arrival0);
        let nm = self.names[ix(off, 2)].clone();
        let wn = self.pl[w].number;
        let speed = r.borrow().speed;
        let kd = if speed < crate::throw_solver::HUCK_OVER { kind.clone() } else { format!("{} huck", kind) };
        let tn = match to {
            Some(tp) => self.pl[tp].number,
            None => 0,
        };
        self.say(&format!("{} #{} {} to #{}", nm, wn, kd, tn));
    }
    pub fn cup_blocker(&mut self, from: Vec3, path: Arr) -> Option<PId> {
        for q in self.teams[ix(1 - self.offence, 2)].clone() {
            if self.pl[q].role == "mark" || self.pl[q].pos.distance_to(from) > CUP_RANGE {
                continue;
            }
            let qp = self.pl[q].pos;
            if Match::through_cup_at_(qp, from, path.clone(), CUP_REACH) {
                return Some(q);
            }
        }
        None
    }
    pub fn through_cup_at_(at_q: Vec3, from: Vec3, path: Arr, reach: f64) -> bool {
        for e in path.items() {
            let at = e.arr().at(1).v3();
            let flat = Vec3::new(at.x as f64, 0.0, at.z as f64);
            if flat.distance_to(Vec3::new(from.x as f64, 0.0, from.z as f64)) > CUP_RANGE + CUP_REACH {
                break;
            }
            if (at.y as f64) < 2.4 && flat.distance_to(Vec3::new(at_q.x as f64, 0.0, at_q.z as f64)) < reach {
                return true;
            }
        }
        false
    }
    pub fn cup_snapshot_(&mut self) -> Arr {
        let out = Arr::new();
        if self.defence[ix(1 - self.offence, 2)] != "zone" || self.holder.is_none() {
            return out;
        }
        let h = self.holder.unwrap();
        for q in self.teams[ix(1 - self.offence, 2)].clone() {
            if !self.pl[q].benched
                && self.pl[q].role != "mark"
                && self.pl[q].pos.distance_to(self.pl[h].pos) <= CUP_RANGE + 1.0
            {
                let p = self.pl[q].pos;
                let v = self.pl[q].vel;
                out.push(Vec3::new(p.x as f64 + v.x as f64 * 0.35, 0.0, p.z as f64 + v.z as f64 * 0.35));
            }
        }
        out
    }
    pub fn ttb_weigh_one_(&mut self, plan: Dict, path: Arr, w: f64, mark_k: f64, kind: &str) -> Dict {
        let extra = plan.get("extra", 0.0).f();
        let rw = plan.get("react_wind", -1.0).f();
        let res = crate::throw_bundle::weigh(
            &path,
            w + extra,
            &plan.at("defs").arr(),
            &plan.at("recv").dict(),
            plan.at("react").f(),
            if rw >= 0.0 { rw + extra } else { rw },
            mark_k,
        );
        if res.at("ok").truthy() && (kind == "hammer" || kind == "scoober") {
            let rv = plan.at("recv").dict();
            let second = if !rv.has("acc") { rv.get("pace", 0.0).f() } else { 0.0 };
            let run = clampf(maxf(rv.get("v0", 0.0).f(), second) / DROP_STRIDE_V, 0.0, 1.0);
            res.set(
                "score",
                res.at("score").f()
                    - 2.0 * crate::throw_bundle::NEAR_D_W * (if kind == "hammer" { DROP_HAMMER } else { DROP_SCOOBER }) * run,
            );
        }
        if res.at("ok").truthy() {
            let from = plan.at("from").v3();
            for c in plan.get("cup", Arr::new()).arr().items() {
                if Self::through_cup_at_(c.v3(), from, path.clone(), CUP_REACH + CUP_READ) {
                    res.set("ok", false);
                    res.set("why", "through the cup");
                    break;
                }
            }
        }
        res
    }
    pub fn cloud_dump(&mut self, aim: Vec3, picked: Option<PId>) -> Arr {
        if self.holder.is_none() || self.defence[ix(1 - self.offence, 2)] != "zone" {
            return Arr::new();
        }
        let h = self.holder.unwrap();
        let hp = self.pl[h].pos;
        if self.behind_(aim) && self.through_cup(hp, aim) {
            let mut to = picked;
            if to.is_none() {
                let off = self.offence;
                let near = self.nearest_(off, aim, self.holder);
                if let Some(n) = near {
                    let np = self.pl[n].pos;
                    if Vec3::new(np.x as f64, 0.0, np.z as f64).distance_to(Vec3::new(aim.x as f64, 0.0, aim.z as f64)) < AIM_AT {
                        to = near;
                    }
                }
            }
            return arr![aim, Var::from(to)];
        }
        let dump = self.dump_target();
        if let Some(dp) = dump {
            let hp = self.pl[h].pos;
            let dpos = self.pl[dp].pos;
            if self.through_cup(hp, dpos) {
                return arr![dpos, Var::P(dp)];
            }
        }
        Arr::new()
    }
    pub fn through_cup(&mut self, from: Vec3, spot: Vec3) -> bool {
        let a = Vec3::new(from.x as f64, 0.0, from.z as f64);
        let v = Vec3::new(spot.x as f64, 0.0, spot.z as f64) - a;
        let n = v.length();
        if n < 0.1 {
            return false;
        }
        for q in self.teams[ix(1 - self.offence, 2)].clone() {
            if self.pl[q].role == "mark" || self.pl[q].pos.distance_to(a) > CUP_RANGE {
                continue;
            }
            let along = clampf((self.pl[q].pos - a).dot(v / n), 0.0, minf(n, CUP_RANGE));
            if (a + v / n * along).distance_to(self.pl[q].pos) < CUP_REACH + 0.3 {
                return true;
            }
        }
        false
    }
    pub fn ring_through_(&mut self, spot: Vec3) -> bool {
        if self.holder.is_none() {
            return false;
        }
        let h = self.holder.unwrap();
        if (spot.x as f64 - self.pl[h].pos.x as f64) * (self.dir[ix(self.offence, 2)] as f64) < 3.0
            || spot.distance_to(self.pl[h].pos) > THROUGH_RANGE
        {
            return false;
        }
        let hp = self.pl[h].pos;
        let g = self.cup_gap(hp, spot);
        g >= THROUGH_GAP && g < THROUGH_RING
    }
    pub fn over_family_(&mut self, f: Var) -> bool {
        let Var::Arr(f) = f else { return false };
        let id = f.at(0).s();
        let k = crate::throw_bundle::opts_for(&crate::throw_bundle::row(&id), f.at(1).f(), "backhand", 10.0).at(0).s();
        ["hammer", "scoober", "blade", "cloud", "upside_down_backhand"].contains(&&*k)
            || k.starts_with("high_")
            || &*id == "floater"
    }
    pub fn through_family_(&mut self, f: Var) -> bool {
        let Var::Arr(f) = f else { return false };
        let ko = crate::throw_bundle::opts_for(&crate::throw_bundle::row(&f.at(0).s()), f.at(1).f(), "backhand", 10.0);
        let o = ko.at(1).dict();
        ko.at(0).s().starts_with("low_") || o.get("io", false).truthy() || o.get("bounce", 0.0).f() > 0.0
    }
    pub fn cup_gap(&mut self, from: Vec3, spot: Vec3) -> f64 {
        let a = Vec3::new(from.x as f64, 0.0, from.z as f64);
        let v = Vec3::new(spot.x as f64, 0.0, spot.z as f64) - a;
        let n = v.length();
        let mut gap = 99.0;
        if n < 0.1 {
            return gap;
        }
        for q in self.teams[ix(1 - self.offence, 2)].clone() {
            if self.pl[q].role == "mark" || self.pl[q].benched || self.pl[q].pos.distance_to(a) > CUP_RANGE {
                continue;
            }
            let along = clampf((self.pl[q].pos - a).dot(v / n), 0.0, minf(n, CUP_RANGE));
            let qp = self.pl[q].pos;
            gap = minf(gap, (a + v / n * along).distance_to(Vec3::new(qp.x as f64, 0.0, qp.z as f64)));
        }
        gap
    }
    pub fn catch_spot_(&mut self, p: Option<PId>, r: Shared<Release>) -> Vec3 {
        let s = self.catch_spot_read_(p, r);
        self.box_spot_(p, s)
    }
    pub fn box_spot_(&mut self, p: Option<PId>, spot: Vec3) -> Vec3 {
        let mut spot = spot;
        let p = p.unwrap();
        self.box_holding.erase(Key::P(p));
        if self.est_err.is_empty() || self.is_pull || !self.est_err.has(Key::P(p)) {
            return spot;
        }
        let inf = Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let left = if self.release.is_some() && self.phase == Phase::FLIGHT {
            self.release.as_ref().unwrap().borrow().flight_time - self.disc.time
        } else {
            EST_FADE
        };
        let pp = self.pl[p].pos;
        let to_box = if self.box_at != inf {
            Vec2::new(pp.x as f64 - self.box_at.x as f64, pp.z as f64 - self.box_at.z as f64).length()
        } else {
            f64::INFINITY
        };
        if !((to_box / self.pl[p].speed < left - 0.3 || to_box < BOX_HOLD) && self.box_contested_(Some(p))) {
            return spot;
        }
        spot = self.box_at + self.est_err.at(Key::P(p)).v3() * clampf(left / EST_FADE, EST_LAST, 1.0);
        self.box_holding.set(Key::P(p), true);
        let pp = self.pl[p].pos;
        if self.box_first.is_empty()
            && Vec2::new(pp.x as f64 - spot.x as f64, pp.z as f64 - spot.z as f64).length() < BOX_THERE
        {
            self.box_first = arr![Var::P(p)];
        }
        if !self.box_first.is_empty() {
            let q = self.box_first.at(0).p().unwrap();
            if q != p && self.pl[q].team != self.pl[p].team {
                let qp = self.pl[q].pos;
                let off = Vec3::new(spot.x as f64 - qp.x as f64, 0.0, spot.z as f64 - qp.z as f64);
                if off.length() < BOX_R {
                    let pp = self.pl[p].pos;
                    let mut mine = Vec3::new(pp.x as f64 - qp.x as f64, 0.0, pp.z as f64 - qp.z as f64);
                    mine = if mine.length() > 0.1 { mine.normalized() } else { Vec3::new(1.0, 0.0, 0.0) };
                    let mut way = mine;
                    let path: Vec<(f64, Vec3)> = match self.release.as_ref() {
                        Some(r) => r.borrow().path.clone(),
                        None => Vec::new(),
                    };
                    if self.release.is_some() && path.len() > 2 {
                        let a = path[path.len() - 2].1;
                        let b = path[path.len() - 1].1;
                        if Vec2::new(b.x as f64 - a.x as f64, b.z as f64 - a.z as f64).length() > 0.01 {
                            way = Vec3::new(b.x as f64 - a.x as f64, 0.0, b.z as f64 - a.z as f64).normalized();
                        }
                    }
                    let side = mine - way * mine.dot(way);
                    let dirv = if side.length() > 0.05 { way + side.normalized() * 0.35 } else { way };
                    spot = qp + dirv.normalized() * BOX_R;
                }
            }
        }
        spot
    }
    pub fn box_contested_(&mut self, p: Option<PId>) -> bool {
        let p = p.unwrap();
        let ba = self.box_at;
        let rc = self.receiver;
        if rc.is_none() {
            return false;
        }
        let rc = rc.unwrap();
        if !self.settled_(Some(rc))
            || Vec2::new(self.pl[rc].pos.x as f64 - ba.x as f64, self.pl[rc].pos.z as f64 - ba.z as f64).length() > BOX_NEAR
        {
            return false;
        }
        for q in self.teams[ix(1 - self.pl[p].team, 2)].clone() {
            if !self.pl[q].benched
                && Vec2::new(self.pl[q].pos.x as f64 - ba.x as f64, self.pl[q].pos.z as f64 - ba.z as f64).length() < BOX_NEAR
            {
                return true;
            }
        }
        false
    }
    pub fn draw_estimates_(&mut self, r: Shared<Release>) {
        let inf = Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        self.est_err.clear();
        self.box_first = Arr::new();
        self.box_holding.clear();
        self.box_at = inf;
        if self.is_pull || r.borrow().flight_time < SET_HANG || self.practice == "throw" || !self.est_on {
            return;
        }
        let path: Vec<(f64, Vec3)> = r.borrow().path.clone();
        let arrival = r.borrow().arrival;
        self.box_at = Vec3::new(arrival.x as f64, 0.0, arrival.z as f64);
        for i in 1..path.len() {
            let a = path[i - 1].1;
            let b = path[i].1;
            if a.y as f64 > BOX_Y && b.y as f64 <= BOX_Y {
                self.box_at = Vec3::new(b.x as f64, 0.0, b.z as f64);
                break;
            }
        }
        let sigma = EST_SURE + EST_WIND * self.wind_base.length() * (1.0 + EST_GUST * self.gust);
        for t in 0..2usize {
            for q in self.teams[t].clone() {
                if !self.pl[q].benched {
                    let a = self.box_rng.randf() * TAU;
                    let e = absf(self.box_rng.randfn(0.0, sigma));
                    self.est_err.set(Key::P(q), Vec3::new(a.cos(), 0.0, a.sin()) * e);
                }
            }
        }
    }
    pub fn turn_cost_(&mut self, p: Option<PId>, at: Vec3) -> f64 {
        let p = p.unwrap();
        const IN_STRIDE: f64 = 4.0;
        let pv = self.pl[p].vel;
        let pp = self.pl[p].pos;
        let v = Vec3::new(pv.x as f64, 0.0, pv.z as f64);
        let to = Vec3::new(at.x as f64 - pp.x as f64, 0.0, at.z as f64 - pp.z as f64);
        if v.length() < IN_STRIDE || to.length() < 0.3 {
            return 0.0;
        }
        let dir = to.normalized();
        let along = v.dot(dir);
        ((v - dir * along).length() + maxf(0.0, -along)) / self.pl[p].decel
    }
    pub fn catch_spot_read_(&mut self, p: Option<PId>, r: Shared<Release>) -> Vec3 {
        let p = p.unwrap();
        let now = if self.phase == Phase::FLIGHT || self.phase == Phase::PULL { self.disc.time } else { 0.0 };
        let start_lag = 0.3 * (1.0 - clampf(self.pl[p].vel.length() / self.pl[p].speed, 0.0, 1.0));
        let arrival = r.borrow().arrival;
        if !self.is_pull && self.last_band.ends_with("long") {
            return Vec3::new(arrival.x as f64, 0.0, arrival.z as f64);
        }
        let mut best = Vec3::new(arrival.x as f64, 0.0, arrival.z as f64);
        let mut best_late = 1e9;
        self.catch_spare = 0.0;
        self.catch_dir = Vec3::ZERO;
        let inf = Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut prev_q = inf;
        let top = if self.is_pull { self.pl[p].height * PULL_CHEST + 0.1 } else { CATCH_TOP - 0.2 };
        let path: Vec<(f64, Vec3)> = r.borrow().path.clone();
        for e in path.iter() {
            let t = e.0 - now;
            let q = e.1;
            let was = prev_q;
            prev_q = q;
            if t < 0.05 || q.y as f64 > top || (q.y as f64) < 0.3 {
                continue;
            }
            let flat = Vec3::new(q.x as f64, 0.0, q.z as f64);
            let tc = self.turn_cost_(Some(p), flat);
            let late = (self.pl[p].pos.distance_to(flat) - REACH * 0.6) / self.pl[p].speed + start_lag + tc - t;
            if late <= 0.0 {
                self.catch_spare = -late;
                if was != inf {
                    self.catch_dir = Vec3::new(q.x as f64 - was.x as f64, 0.0, q.z as f64 - was.z as f64).normalized();
                }
                return flat;
            }
            if late < best_late {
                best_late = late;
                best = flat;
            }
        }
        best
    }
}

fn pose_hand(pose: &str, cls: &str) -> f64 {
    for (k, row) in POSE_HAND.iter() {
        if *k == pose {
            return get(row, cls).unwrap();
        }
    }
    panic!("POSE_HAND has no row {pose:?}");
}
