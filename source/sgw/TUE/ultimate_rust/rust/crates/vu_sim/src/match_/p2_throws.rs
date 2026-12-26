// SPDX-License-Identifier: MPL-2.0
#![allow(unused_variables, unused_mut, non_snake_case, clippy::too_many_arguments)]

use super::*;
use crate::var::{shared, Key};
use crate::{disc_flight, throw_solver};

const V3_INF: Vec3 = Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY);
const TOUCH_KINDS_: [&str; 2] = ["backhand", "forehand"];

fn is_pull_kind(k: &str) -> bool {
    k == "pull" || k == "pull_forehand"
}
fn is_arc_kind(k: &str) -> bool {
    ["hammer", "scoober", "blade", "upside_down_backhand"].contains(&k)
}
fn opt_rel_var(r: Option<Shared<Release>>) -> Var {
    match r {
        Some(r) => Var::Rel(r),
        None => Var::Nil,
    }
}

impl Match {
    pub fn throw_pull_(&mut self) {
        let puller = self.teams[self.pulling_team() as usize][3];
        self.pl[puller].pos = self.pull_from();
        if self.pull_job.has("r") {
            self.release = self.pull_job.at("r").rel();
        } else {
            let from = self.pl[puller].pos;
            let tgt = self.pull_target_now_();
            let kind = self.pull_kind.clone();
            let opts = self.pull_opts.clone();
            self.release = self.pull_release_(from, tgt, &kind, opts);
        }
        self.pull_job = Dict::new();
        let rel = self.release.clone().unwrap();
        {
            let st = rel.borrow().state.clone().unwrap();
            let path = disc_flight::simulate(&st.borrow(), throw_solver::SOLVE_DT, 0.0, 12.0, self.wind);
            let mut rb = rel.borrow_mut();
            rb.path = path;
            rb.arrival = rb.path[rb.path.len() - 1].1;
        }
        self.release_(Some(puller), rel.clone(), None);
        self.is_pull = true;
        self.from_pull = true;
        self.stats.set("pulls", self.stats.at("pulls").i() + 1);
        let key = format!(
            "pull_{}{}",
            if is_pull_kind(&self.pull_kind) { self.pull_style.as_str() } else { "other" },
            self.pulling_team()
        );
        let n = self.stats.get(key.as_str(), 0).i() + 1;
        self.stats.set(key.as_str(), n);
        self.set_phase(Phase::PULL);
        for p in self.teams[self.pulling_team() as usize].clone() {
            self.pl[p].role = "cover".to_string();
        }
        let mut line = 0.0;
        let mut n_line: i64 = 0;
        for p in self.teams[self.offence as usize].clone() {
            self.pl[p].role = "wait".to_string();
            if !self.pl[p].benched {
                line += self.pl[p].pos.x as f64;
                n_line += 1;
            }
        }
        self.pull_line0 = line / maxf(n_line as f64, 1.0);
        self.receiver_for_pull_();
    }
    pub fn d_set_(&mut self) -> bool {
        let d = self.dir[self.offence as usize];
        for e in self.teams[(1 - self.offence) as usize].clone() {
            if self.pl[e].benched {
                continue;
            }
            let at: Vec3;
            let holder_pos = self.holder.map(|h| self.pl[h].pos);
            if self.pl[e].role == "mark" || (self.pl[e].mark == self.holder && self.pl[e].role != "zone") {
                at = holder_pos.unwrap();
            } else if self.pl[e].role == "zone" {
                at = self.zone_spot(Some(e), holder_pos.unwrap(), d);
            } else if let Some(m) = self.pl[e].mark {
                at = self.pl[m].pos;
            } else {
                continue;
            }
            let ep = self.pl[e].pos;
            if Vec2::new(ep.x as f64 - at.x as f64, ep.z as f64 - at.z as f64).length()
                > PULL_SET_NEAR + (if at == holder_pos.unwrap() { DISC_SPACE } else { 0.0 })
            {
                return false;
            }
        }
        true
    }
    pub fn pull_target_(&mut self) -> Vec3 {
        let d = self.dir[self.pulling_team() as usize];
        let from = self.pull_from();
        let yaw = deg_to_rad(self.rng.randf_range(-PULL_YAW, PULL_YAW));
        let dist: f64;
        if field::small_pitch() {
            self.pull_opts.erase("roll");
            dist = PULL_BEHIND + field::pitch_goal() + self.rng.randf_range(0.0, field::pitch_goal() - 2.0);
        } else if self.pull_opts.get("roll", false).truthy() {
            dist = self.rng.randf_range(ROLL_LAND[0], ROLL_LAND[1]);
            let l = self.rng.randf_range(-PULL_ROLL_LIFT, PULL_ROLL_LIFT);
            self.pull_opts.set("lift", l);
        } else {
            let near = field::pitch_goal() - (if disc_flight::rigid() { 24.0 } else { 24.0 });
            let far = field::pitch_goal() - (if disc_flight::rigid() { 14.0 } else { 6.0 });
            dist = self.rng.randf_range(near, far) + field::pitch_goal() + PULL_BEHIND;
            if is_pull_kind(&self.pull_kind) {
                let l = self.rng.randf_range(-PULL_LIFT, PULL_LIFT);
                self.pull_opts.set("lift", l);
            }
        }
        let mut to = from + Vec3::new(d as f64 * yaw.cos(), 0.0, yaw.sin()) * dist;
        to.z = clampf(to.z as f64, -field::pitch_w() + 4.0, field::pitch_w() - 4.0) as f32;
        Vec3::new(to.x as f64, 0.0, to.z as f64)
    }
    pub fn pull_solve_(&mut self, job: Dict) {
        let from = job.at("from").v3();
        let target = job.at("target").v3();
        let kind = job.get("kind", "pull").s();
        let opts = job.get("opts", Dict::new()).dict();
        let r = self.pull_release_(from, target, &kind, opts);
        job.set("r", opt_rel_var(r));
    }
    pub fn choose_pull_(&mut self) {
        self.pull_kind = "pull".to_string();
        self.pull_opts = Dict::new();
        self.pull_style = "distance".to_string();
        let odd = self.pull_rng.randf();
        let fh = self.pull_rng.randf();
        let op = odd_pulls();
        let pick = self.pull_rng.randi_range(0, op.len() as i64 - 1);
        let head = -self.wind_base.dot(Vec3::new(self.dir[self.pulling_team() as usize] as f64, 0.0, 0.0));
        let roll_k = if head >= PULL_HEADWIND { PULL_ROLL_HEAD } else { PULL_ROLL_SHARE };
        if self.pickup && odd < PICKUP_ODD_PULL {
            let e = op.at(pick).arr();
            self.pull_kind = e.at(0).s().to_string();
            self.pull_opts = e.at(1).dict().duplicate(false);
        } else if self.pull_rng.randf() < roll_k {
            self.set_pull_("roll");
        } else if fh < (if self.pickup { PICKUP_FOREHAND } else { PULL_FOREHAND }) {
            self.pull_kind = "pull_forehand".to_string();
        } else if self.pull_rng.randf() < PULL_OI_SHARE {
            self.pull_opts = dict! {"io" => true};
        }
    }
    pub fn set_pull_(&mut self, style: &str) {
        self.pull_style = style.to_string();
        self.pull_kind = "pull".to_string();
        self.pull_opts = Dict::new();
        if style == "roll" {
            self.pull_kind = self.roll_kind_();
            self.pull_opts = dict! {"roll" => true};
        }
        if self.phase == Phase::LINE_UP {
            let pp = self.teams[self.pulling_team() as usize][3];
            let d0 = self.dir[self.pulling_team() as usize];
            self.pl[pp].pos = if self.pull_stands() {
                self.pull_from()
            } else {
                Vec3::new(-(field::pitch_goal() + PULL_BEHIND + self.runup_()) * d0 as f64, 0.0, self.pl[pp].pos.z as f64)
            };
            self.pl[pp].goal = self.pl[pp].pos;
        }
    }
    pub fn roll_kind_(&mut self) -> String {
        let t = self.pulling_team() as usize;
        let right = Vec3::new(self.dir[t] as f64, 0.0, 0.0).cross(Vec3::UP);
        let hand: f64 = self.pl[self.teams[t][3]].hand();
        (if self.wind_base.dot(right) * hand >= ROLL_FH_WIND { "pull_forehand" } else { "pull" }).to_string()
    }
    pub fn show_pull_preview_(&mut self, job: Dict) {
        let r = job.at("r").rel().unwrap();
        self.preview_path = Vec::new();
        let st = r.borrow().state.clone().unwrap();
        for e in disc_flight::simulate(&st.borrow(), DT, 0.0, 12.0, self.wind) {
            self.preview_path.push(e.1);
        }
        self.previews += 1;
    }
    pub fn pull_preview_step_(&mut self) {
        if self.pull_preview_task < 0 {
            return;
        }
        self.pull_preview_task = -1;
        if self.pull_aiming {
            self.show_pull_preview_(self.pull_preview_job.clone());
        }
        self.pull_preview_job = Dict::new();
        if !self.pull_preview_next.is_empty() && self.pull_aiming {
            self.pull_preview_job = self.pull_preview_next.clone();
            self.pull_preview_next = Dict::new();
            self.pull_solve_(self.pull_preview_job.clone());
            self.pull_preview_task = 0;
        }
    }
    pub fn pull_preview_drop_(&mut self) {
        if self.pull_preview_task >= 0 {
            self.pull_preview_task = -1;
        }
        self.pull_preview_job = Dict::new();
        self.pull_preview_next = Dict::new();
    }
    pub fn finish_tasks(&mut self) {
        self.ttb_stop();
        self.pull_preview_drop_();
        if self.pull_task >= 0 {
            self.pull_task = -1;
        }
        if self.ai_task >= 0 {
            self.ai_task = -1;
        }
    }
    pub fn pull_release_(&mut self, from: Vec3, target: Vec3, kind: &str, opts: Dict) -> Option<Shared<Release>> {
        if is_pull_kind(kind) {
            let r = throw_solver::solve_pull(
                from,
                target,
                if kind == "pull" { "backhand" } else { "forehand" },
                opts.get("io", false).truthy(),
                opts.get("more", 0.0).f(),
                opts.get("roll", false).truthy(),
                opts.get("lift", 0.0).f(),
            );
            r.borrow_mut().kind = kind.to_string();
            return Some(r);
        }
        let o = opts.duplicate(false);
        o.set("no_force", true);
        self.user_release_(from, target, kind, o, false)
    }
    pub fn pull_windup(&mut self) -> f64 {
        if is_pull_kind(&self.pull_kind) {
            return get(WINDUP, "pull").unwrap();
        }
        let w = get(WINDUP, self.pull_kind.as_str()).unwrap_or(0.4);
        if self.pull_kind == "backhand" || self.pull_kind == "forehand" { w * HUCK_WINDUP } else { w }
    }
    pub fn pull_from(&mut self) -> Vec3 {
        let t = self.pulling_team() as usize;
        Vec3::new(-(field::pitch_goal() + PULL_BEHIND) * self.dir[t] as f64, 0.0, self.pl[self.teams[t][3]].pos.z as f64)
    }
    pub fn pull_runup_(&mut self, _dt: f64) {
        let t = self.pulling_team() as usize;
        let d = self.dir[t];
        let line = -field::pitch_goal() * d as f64;
        if self.pull_aiming {
            return;
        }
        let p = self.teams[t][3];
        if self.pull_stands() {
            self.pl[p].pos = self.pull_from();
            self.pl[p].vel = Vec3::ZERO;
            self.pl[p].goal = self.pl[p].pos;
            return;
        }
        let dur = PULL_RUN_T + self.pull_windup();
        let t0 = PULL_AT - dur;
        let start = Vec3::new(-(field::pitch_goal() + PULL_BEHIND + self.runup_()) * d as f64, 0.0, self.pl[p].pos.z as f64);
        let end = self.pull_from();
        let u = clampf((self.phase_time - t0) / dur, 0.0, 1.0);
        self.pl[p].pos = start.lerp(end, u * u * (3.0 - 2.0 * u));
        self.pl[p].vel = (end - start) * (6.0 * u * (1.0 - u) / dur);
        self.pl[p].goal = end;
    }
    pub fn pull_lineup_goal_(&mut self, q: Option<PId>) {
        if q == Some(self.teams[self.pulling_team() as usize][3]) || self.pull_aiming || self.phase_time < PULL_AT - TEAM_RUN_T {
            return;
        }
        let q = q.unwrap();
        let d = self.dir[self.pl[q].team as usize];
        self.pl[q].goal = Vec3::new((-field::pitch_goal() + 6.0) * d as f64, 0.0, self.pl[q].pos.z as f64);
        self.pl[q].sprint = true;
    }
    pub fn pull_stands(&mut self) -> bool {
        PULL_STANDS.contains(&self.pull_kind.as_str())
    }
    pub fn runup_(&mut self) -> f64 {
        minf(PULL_RUNUP, field::pitch_l() - field::pitch_goal() - PULL_BEHIND - 0.5)
    }
    pub fn pull_running(&mut self) -> bool {
        self.phase == Phase::LINE_UP && !self.pull_aiming && self.phase_time >= PULL_AT - PULL_RUN_T - self.pull_windup()
    }
    pub fn pull_heading(&mut self) -> Vec3 {
        let from = self.pull_from();
        let to: Vec3 = if self.pull_job.has("target") {
            self.pull_job.at("target").v3()
        } else if self.pull_spot != V3_INF {
            self.pull_spot
        } else {
            V3_INF
        };
        if to == V3_INF || Vec2::new(to.x as f64 - from.x as f64, to.z as f64 - from.z as f64).length() < 1.0 {
            return Vec3::new(self.dir[self.pulling_team() as usize] as f64, 0.0, 0.0);
        }
        Vec3::new(to.x as f64 - from.x as f64, 0.0, to.z as f64 - from.z as f64).normalized()
    }
    pub fn pull_choose(&mut self, step: i64, style: &str) -> bool {
        if !self.pull_aiming || self.phase != Phase::LINE_UP {
            return false;
        }
        if style != "" {
            self.pull_style = style.to_string();
        } else {
            let f = PULL_STYLES.iter().position(|s| *s == self.pull_style.as_str()).map(|i| i as i64).unwrap_or(-1);
            self.pull_style = PULL_STYLES[posmod(f + step, PULL_STYLES.len() as i64) as usize].to_string();
        }
        if self.pull_self && self.pull_spot != V3_INF {
            self.ask_pull_preview_();
        }
        true
    }
    pub fn open_pull_menu_(&mut self) {
        self.pull_aiming = true;
        self.pull_spot = V3_INF;
        self.pull_style = self.pull_pref.clone();
        let who = if self.two_players() { format!("{}'s pull", self.names[self.pulling_team() as usize]) } else { "Your pull".to_string() };
        if self.pull_self {
            let d = self.dir[self.pulling_team() as usize];
            let pf = self.pull_from();
            let aim = pf + Vec3::new(d as f64 * PULL_SELF_AT, 0.0, -(pf.z as f64) * 0.5);
            self.pull_spot = self.pull_clamp(aim);
            self.ask_pull_preview_();
            self.say(&format!("{}: aim it, choose distance or rolling, then pull", who));
            return;
        }
        self.say(&format!("{}: distance or rolling?", who));
    }
    pub fn aim_pull(&mut self, move_: Vec3) {
        if !self.pull_self || !self.pull_aiming || self.pull_spot == V3_INF {
            return;
        }
        self.pull_spot = self.pull_clamp(self.pull_spot + move_);
        if self._pull_preview_at == V3_INF || self.pull_spot.distance_to(self._pull_preview_at) > 0.75 {
            self.ask_pull_preview_();
        }
    }
    pub fn pull_target_now_(&mut self) -> Vec3 {
        if self.pull_aimed != V3_INF { self.pull_aimed } else { self.pull_target_() }
    }
    pub fn ask_pull_preview_(&mut self) {
        self._pull_preview_at = self.pull_spot;
        let kind = if self.pull_style == "roll" { self.roll_kind_() } else { "pull".to_string() };
        let job = dict! {"from" => self.pull_from(), "target" => self.pull_spot, "kind" => kind, "opts" => (if self.pull_style == "roll" { dict! {"roll" => true} } else { dict! {} })};
        if self.pull_preview_task < 0 {
            self.pull_preview_job = job.clone();
            self.pull_solve_(job);
            self.pull_preview_task = 0;
        } else {
            self.pull_preview_next = job;
        }
    }
    pub fn receiver_for_pull_(&mut self) {
        let arr = self.release.clone().unwrap().borrow().arrival;
        let land = Vec3::new(arr.x as f64, 0.0, arr.z as f64);
        let mut best = 1e9;
        for p in self.teams[self.offence as usize].clone() {
            if self.multi()
                && self._hum.has(Key::P(p))
                && self.teams[self.offence as usize].iter().any(|&q| !self.pl[q].benched && !self._hum.has(Key::P(q)))
            {
                continue;
            }
            let dd = self.pl[p].pos.distance_to(land);
            if dd < best {
                best = dd;
                self.receiver = Some(p);
            }
        }
        let r = self.receiver.unwrap();
        self.pl[r].role = "receive".to_string();
        self.pl[r].goal = field::restart_point(land);
    }
    pub fn play_tags_(&mut self, kind: &str, from: Vec3, to: Vec3, d: i64, long: bool, brk: bool) -> Arr {
        let tags = Arr::new();
        let gain = (to.x as f64 - from.x as f64) * d as f64;
        let across = absf(to.z as f64 - from.z as f64);
        if ["hammer", "scoober", "blade", "upside_down_backhand"].contains(&kind) {
            tags.push("overhead");
        }
        if long {
            tags.push("huck");
        } else if gain < -1.0 {
            tags.push("dump");
        } else if gain < 4.0 && across > 6.0 {
            tags.push("swing");
        } else {
            tags.push("forward");
        }
        if brk {
            tags.push("break");
        }
        tags
    }
    pub fn learn_(&mut self, p: Option<PId>, r: Shared<Release>, to: Option<PId>) {
        if self.is_pull || (self.practice != "" && self.practice != "offence" && self.practice != "defence") {
            return;
        }
        let p = p.unwrap();
        let mem = self.learned.at(1 - self.offence).arr();
        let (r_arrival, r_kind) = {
            let rb = r.borrow();
            (rb.arrival, rb.kind.clone())
        };
        let pp = self.pl[p].pos;
        let flat_len = Vec2::new(r_arrival.x as f64 - pp.x as f64, r_arrival.z as f64 - pp.z as f64).length();
        let long = if self.huck_tag_now { flat_len >= HUCK_BAND } else { self.last_band.ends_with("long") };
        let tags = self.play_tags_(&r_kind, pp, r_arrival, self.dir[self.offence as usize], long, self.last_break);
        self.fav_learn_(Some(p), r.clone(), flat_len);
        if let Some(to) = to {
            if self.play[self.offence as usize] == "vertical" && self.others_().find(&Var::P(to)) == 1 {
                let o = self.dir[self.offence as usize] as f64;
                let run = self.pl[to].vel.x as f64 * o;
                let past = (r_arrival.x as f64 - self.pl[to].pos.x as f64) * o;
                let deep_one = run > 1.0 || (run >= -1.0 && past > FRONT_DEEP_PAST);
                tags.push(if deep_one { "front_deep" } else { "front_under" });
            }
        }
        mem.push(tags);
        while mem.len() as i64 > LEARN_N {
            mem.pop_front();
        }
        let who = self.learned_to.at(1 - self.offence).arr();
        who.push(to);
        while who.len() as i64 > LEARN_N {
            who.pop_front();
        }
    }
    pub fn learned_count(&mut self, t: i64, k: &str) -> i64 {
        let mut n = 0;
        for tags in self.learned.at(t).arr().items() {
            if tags.arr().has(&Var::from(k)) {
                n += 1;
            }
        }
        n
    }
    pub fn hot(&mut self, a: Option<PId>) -> f64 {
        let a = match a {
            None => return 0.0,
            Some(a) => a,
        };
        let mut n = 0;
        let who = self.learned_to.at(1 - self.pl[a].team).arr();
        for q in who.items() {
            if q.p() == Some(a) {
                n += 1;
            }
        }
        minf(n as f64 / LEARN_N as f64 * LEARN_FULL, 1.0)
    }
    pub fn front_k(&mut self, t: i64) -> f64 {
        let k = minf(self.learned_count(t, "front_under") as f64 / FRONT_AFTER, 1.0);
        maxf(0.0, k - self.leaning(t, "front_deep"))
    }
    pub fn learned_share(&mut self, t: i64, k: &str) -> f64 {
        let mut n = 0;
        for tags in self.learned.at(t).arr().items() {
            if tags.arr().has(&Var::from(k)) {
                n += 1;
            }
        }
        n as f64 / LEARN_N as f64
    }
    pub fn leaning(&mut self, t: i64, k: &str) -> f64 {
        minf(self.learned_share(t, k) * LEARN_FULL, 1.0)
    }
    pub fn fav_key(kind: &str, oi_bend: bool, io_bend: bool, long: bool) -> String {
        let k = kind.strip_prefix("low_").unwrap_or(kind);
        let k = k.strip_prefix("high_").unwrap_or(k);
        let mut k = k.replace('_', " ");
        if k == "pull forehand" {
            k = "forehand".to_string();
        }
        format!(
            "{}{}{}",
            if oi_bend { "outside-in " } else if io_bend { "inside-out " } else { "" },
            k,
            if long { " huck" } else { "" }
        )
    }
    pub fn fav_learn_(&mut self, p: Option<PId>, r: Shared<Release>, flat_len: f64) {
        let p = p.unwrap();
        let t = 1 - self.offence;
        let d = self.dir[self.offence as usize];
        let fh = (Vec3::new(d as f64, 0.0, 0.0).cross(Vec3::UP) * self.pl[p].hand()).z as f64;
        let (r_arrival, r_kind, r_io, r_oi) = {
            let rb = r.borrow();
            (rb.arrival, rb.kind.clone(), rb.inside_out, rb.outside_in)
        };
        let key = Match::fav_key(&r_kind, r_io, r_oi && r_kind != "hammer", flat_len >= FAV_HUCK);
        let who = self.fav_who_(Some(p)).as_key();
        let mem = self.fav_mem.at(t).dict().get(who.clone(), Arr::new()).arr();
        let pp = self.pl[p].pos;
        mem.push(arr![
            key.as_str(),
            Vec2::new((r_arrival.x as f64 - pp.x as f64) * d as f64, (r_arrival.z as f64 - pp.z as f64) * fh)
        ]);
        while mem.len() as i64 > FAV_N {
            mem.pop_front();
        }
        self.fav_mem.at(t).dict().set(who, mem);
        self.fav_n += 1;
        let fv = self.fav(t, Some(p));
        if !fv.is_empty()
            && fv.at("lean").f() >= FAV_FORCE_AT
            && !self.fav_told.at(t).dict().get(Key::P(p), "").eq_gd(&fv.at("key"))
            && !self.is_human(t)
        {
            self.fav_told.at(t).dict().set(Key::P(p), fv.at("key"));
            let side = self.fav_side(fv.clone());
            let extra = if side != "" && self.defence[t as usize] != "zone" && self.force[t as usize] == side {
                format!(": forcing her {}", if side == "forehand" { "backhand" } else { "forehand" })
            } else {
                String::new()
            };
            let msg = format!("{} have read #{}'s {}{}", self.names[t as usize], self.pl[p].number, fv.at("key").s(), extra);
            self.say(&msg);
        }
    }
    pub fn fav_who_(&mut self, p: Option<PId>) -> Var {
        let p = p.unwrap();
        if self.is_human(self.pl[p].team) && !self.pickup && self.practice == "" { Var::Int(self.pl[p].team) } else { Var::P(p) }
    }
    pub fn fav(&mut self, t: i64, p: Option<PId>) -> Dict {
        let p = match p {
            None => return Dict::new(),
            Some(p) => p,
        };
        if !self.fav_on || !self.fav_mem.at(t).dict().has(self.fav_who_(Some(p)).as_key()) {
            return Dict::new();
        }
        let main = true;
        if main && self._fav_cache_n != self.fav_n {
            self._fav_cache = arr![Dict::new(), Dict::new()];
            self._fav_cache_n = self.fav_n;
        }
        if main && self._fav_cache.at(t).dict().has(Key::P(p)) {
            return self._fav_cache.at(t).dict().at(Key::P(p)).dict();
        }
        let mem = self.fav_mem.at(t).dict().at(self.fav_who_(Some(p)).as_key()).arr();
        let n = Dict::new();
        let mut best = String::new();
        for e in mem.items() {
            let e = e.arr();
            let e0 = e.at(0).s();
            let c = n.get(&*e0, 0).i() + 1;
            n.set(&*e0, c);
            if best == "" || n.at(&*e0).i() > n.at(best.as_str()).i() {
                best = e0.to_string();
            }
        }
        let mut out = Dict::new();
        if best != "" && n.at(best.as_str()).i() >= FAV_MIN {
            let mut sum = Vec2::ZERO;
            for e in mem.items() {
                let e = e.arr();
                if &*e.at(0).s() == best.as_str() {
                    sum += e.at(1).v2();
                }
            }
            sum /= n.at(best.as_str()).f();
            out = dict! {"key" => best.as_str(), "lean" => minf(n.at(best.as_str()).f() / FAV_FULL, 1.0), "fwd" => sum.x as f64, "across" => sum.y as f64};
        }
        if main {
            self._fav_cache.at(t).dict().set(Key::P(p), out.clone());
        }
        out
    }
    pub fn fav_side(&mut self, fv: Dict) -> String {
        if fv.is_empty() || fv.at("lean").f() < FAV_FORCE_AT {
            return String::new();
        }
        let k = fv.at("key").s();
        if k.contains("lefty") || k.contains("upside down") {
            return "backhand".to_string();
        }
        if k.contains("forehand") {
            return "forehand".to_string();
        }
        if k.contains("backhand") {
            return "backhand".to_string();
        }
        String::new()
    }
    pub fn fav_thrower_(&mut self) -> Option<PId> {
        if self.phase == Phase::HOLD && self.holder.is_some() {
            return self.holder;
        }
        if self.phase == Phase::FLIGHT && !self.is_pull && self.receiver.is_some() && self.pl[self.receiver.unwrap()].team == self.offence && self.release.is_some() {
            let rb = self.release.as_ref().unwrap().borrow();
            let sp = rb.state.as_ref().unwrap().borrow().pos;
            if Vec2::new(rb.arrival.x as f64 - sp.x as f64, rb.arrival.z as f64 - sp.z as f64).length() < FAV_HUCK {
                return self.receiver;
            }
        }
        None
    }
    pub fn fav_spot(&mut self, t: i64) -> Vec3 {
        let th = self.fav_thrower_();
        if th.is_none() || self.is_human(t) || t == self.offence {
            return V3_INF;
        }
        let th = th.unwrap();
        let fv = self.fav(t, Some(th));
        if fv.is_empty() {
            return V3_INF;
        }
        let base = if Some(th) == self.holder {
            self.pl[th].pos
        } else {
            let a = self.release.as_ref().unwrap().borrow().arrival;
            Vec3::new(a.x as f64, 0.0, a.z as f64)
        };
        let o = self.dir[self.offence as usize] as f64;
        let fh = (Vec3::new(o, 0.0, 0.0).cross(Vec3::UP) * self.pl[th].hand()).z as f64;
        Vec3::new(
            clampf(base.x as f64 + o * fv.at("fwd").f(), -field::pitch_l(), field::pitch_l()),
            0.0,
            clampf(base.z as f64 + fh * fv.at("across").f(), -field::pitch_w(), field::pitch_w()),
        )
    }
    pub fn fav_lean_(&mut self, p: Option<PId>, spot: Vec3, near: Vec3) -> Vec3 {
        let p = p.unwrap();
        let pteam = self.pl[p].team;
        let at = self.fav_spot(pteam);
        if at == V3_INF {
            return spot;
        }
        let th = self.fav_thrower_();
        let fv = self.fav(pteam, th);
        let to = Vec3::new(at.x as f64 - spot.x as f64, 0.0, at.z as f64 - spot.z as f64);
        let poss = format!(
            "{}|{}|{}|{}",
            self.offence,
            self.score[0] + self.score[1],
            self.stats.at("turnovers").i(),
            self.stats.at("pulls").i()
        );
        let cur = self.fav_help.at(pteam).p();
        if !self.fav_help_for.at(pteam).eq_gd(&Var::from(poss.as_str()))
            || cur.is_none()
            || self.pl[cur.unwrap()].role == "mark"
            || self.pl[cur.unwrap()].benched
        {
            let mut help: Option<PId> = None;
            let d = self.dir[self.offence as usize] as f64;
            for q in self.teams[pteam as usize].clone() {
                if self.pl[q].benched || self.pl[q].role == "mark" || self.is_h_(Some(q)) {
                    continue;
                }
                if help.is_none() || self.pl[q].pos.x as f64 * d > self.pl[help.unwrap()].pos.x as f64 * d {
                    help = Some(q);
                }
            }
            self.fav_help.set(pteam, help);
            self.fav_help_for.set(pteam, poss.as_str());
        }
        if self.fav_help.at(pteam).p() == Some(p) {
            self.pl[p].sprint = self.pl[p].sprint || to.length() > 3.0;
            return spot + to * minf(FAV_HELP * fv.at("lean").f(), 1.0);
        }
        let dn = Vec2::new(near.x as f64 - at.x as f64, near.z as f64 - at.z as f64).length();
        if dn > FAV_AREA {
            return spot;
        }
        let mv = minf(FAV_SHIFT * fv.at("lean").f() * (1.0 - dn / FAV_AREA), to.length() * 0.5);
        spot + (if to.length() > 0.01 { to.normalized() * mv } else { Vec3::ZERO })
    }
    pub fn release_(&mut self, p: Option<PId>, r: Shared<Release>, to: Option<PId>) {
        self.deflect_clear_();
        self.learn_(p, r.clone(), to);
        if self.adapt_d {
            if let Some(pp) = p {
                let k = r.borrow().kind.clone();
                self.scout_throw_(pp, &k, to);
            }
        }
        if self.cont_cuts {
            if let Some(pp) = p {
                let a = r.borrow().arrival;
                self.cont_plan_(pp, to, a);
            }
        }
        if self.stack_dbg_on && to.is_some() && !self.is_pull && self.pl[to.unwrap()].team == self.offence {
            let to = to.unwrap();
            let oth = self.others_();
            let cf = self._cut_from.get(Key::P(to), arr![-1, false, -99.0, ""]).arr();
            let arrival = r.borrow().arrival;
            let gain = (arrival.x as f64 - self.pl[p.unwrap()].pos.x as f64) * self.dir[self.offence as usize] as f64;
            let k_now = oth.find(&Var::P(to));
            let fronted = self.fronted_(oth.clone());
            let d = dict! {"at" => "release", "play" => self.play[self.offence as usize].as_str(), "defence" => self.defence[(1 - self.offence) as usize].as_str(), "k_now" => k_now,
                "role" => self.pl[to].role.as_str(), "k_cut" => cf.at(0), "deep" => cf.at(1), "since" => self.clock - cf.at(2).f(),
                "gain" => gain, "n" => oth.len() as i64, "front_fronted" => fronted,
                "three" => self.three_cut.has(Key::P(to)), "legs_left" => self.pl[to].legs.len() as i64};
            self.stack_dbg.push(d);
        }
        if !self.hlog_open.is_empty() && self.hlog_open.get("by", Var::Nil).eq_gd(&Var::from(p)) {
            self.hlog_open.set("released", true);
            self.hlog_open.set("clock", self.clock);
        }
        self._layouts_at_release = self.layouts;
        self.up_by = if self.holder.is_some() { self.marker_() } else { None };
        for t in 0..2usize {
            self.up_called.set(t as i64, false);
            for q in self.teams[t].clone() {
                self.pl[q].knew_at = -1.0;
            }
        }
        if self.d_human() >= 0 && self.clock - self.up_pressed < UP_EARLY {
            let dh = self.d_human();
            self.up_called.set(dh, true);
        }
        self.disc = r.borrow().state.clone().unwrap().borrow().copy();
        self.disc.time = 0.0;
        self.thrower = p;
        self.receiver = to;
        self.holder = None;
        self.jumped = Arr::new();
        self.attacking = Arr::new();
        self.last_in = Vec3::new(self.disc.pos.x as f64, 0.0, self.disc.pos.z as f64);
        self.recv_closest = 1e9;
        self.d_judged.clear();
        self.recv_closest_at = arr![0.0, 0.0, 0.0, 0.0];
        self.set_judged = false;
        self.draw_estimates_(r.clone());
        let a = r.borrow().arrival;
        self.aim_spot = Vec3::new(a.x as f64, 0.0, a.z as f64);
        self.stall = 0.0;
        self.stall_called = 0;
        self._count_by = None;
        self._infraction = String::new();
    }
    pub fn lane_open(&mut self, from: Vec3, to: Vec3, w: f64, cup_only: bool) -> bool {
        let mut v = Vec3::new(to.x as f64 - from.x as f64, 0.0, to.z as f64 - from.z as f64);
        let n = v.length();
        if n < 0.1 {
            return true;
        }
        v /= n;
        let zone = self.defence[(1 - self.offence) as usize] == "zone";
        for q in self.teams[(1 - self.offence) as usize].clone() {
            if self.pl[q].role == "mark" || (cup_only && (self.pl[q].zone_role != "cup" || self.pl[q].benched)) {
                continue;
            }
            let mut s = if zone { ZONE_LANE_FROM } else { LANE_FROM };
            let late = self.tune.at("react").f() + self.blind_late(Some(q), from);
            while s <= minf(LANE_TO, n - (if cup_only { 2.0 } else { 5.0 })) {
                let t = w + s / LANE_SPEED;
                let reach = self.pl[q].speed * maxf(t - late, 0.0) + self.tune.at("def_reach").f();
                if self.pl[q].pos.distance_to(from + v * s) <= reach {
                    return false;
                }
                s += 1.0;
            }
        }
        true
    }
    pub fn path_open(&mut self, from: Vec3, r: Shared<Release>, w: f64) -> bool {
        let (arrival, path) = {
            let rb = r.borrow();
            (rb.arrival, rb.path.clone())
        };
        let target = Vec3::new(arrival.x as f64, 0.0, arrival.z as f64).distance_to(Vec3::new(from.x as f64, 0.0, from.z as f64));
        for e in path {
            let q = e.1;
            let out = Vec3::new(q.x as f64 - from.x as f64, 0.0, q.z as f64 - from.z as f64).length();
            if out < LANE_FROM || q.y as f64 > CATCH_TOP {
                continue;
            }
            if out > target - 3.0 {
                break;
            }
            let t: f64 = w + e.0;
            for d in self.teams[(1 - self.offence) as usize].clone() {
                if self.pl[d].role == "mark" {
                    continue;
                }
                let reach = self.pl[d].speed * maxf(t - self.tune.at("react").f() - self.blind_late(Some(d), from), 0.0)
                    + self.tune.at("def_reach").f();
                let dp = self.pl[d].pos;
                if Vec3::new(dp.x as f64 - q.x as f64, 0.0, dp.z as f64 - q.z as f64).length() <= reach {
                    return false;
                }
            }
        }
        true
    }
    pub fn user_throw(&mut self, target: Vec3, kind: &str, inside_out: bool, huck: bool, touch: bool) -> bool {
        self.user_throw_opts(target, kind, dict! {"io" => inside_out, "huck" => huck, "touch" => touch})
    }
    pub fn user_throw_opts(&mut self, target: Vec3, kind: &str, opts: Dict) -> bool {
        let mut target = target;
        let mut kind = kind.to_string();
        if self.pr_dialog_on() && !self.cs_throwing {
            return false;
        }
        if self.pull_aiming && self.acting_team() >= 0 && self.pulling_team() == self.acting_team() {
            return false;
        }
        if self.phase != Phase::HOLD || self.offence != self.acting_team() || self.holder.is_none() || self.windup_left > 0.0
            || self.pick_left > 0.0 || self.ai_holds()
        {
            return false;
        }
        let look_only: bool = opts.get("preview", false).truthy()
            || (self.practice == "throw" && self.tp_basket() && (self.tp_preview || self.ttb));
        let asked = arr![target, kind.as_str(), opts.duplicate(false)];
        if self.ttb && look_only && !self.ttb_ready() {
            return true;
        }
        let mut opts = opts;
        let by_hand = opts.get("by_hand", false).truthy();
        if self.free_lead
            && by_hand
            && opts.get("to", Var::Nil).p().is_none()
            && !opts.get("space", false).truthy()
            && !opts.get("basket", false).truthy()
            && !(self.practice == "throw" && self.tp_basket())
        {
            if let Some((q, off)) = self.free_on_mate_(target) {
                opts = opts.duplicate(false);
                opts.set("to", Var::P(q));
                opts.set("aim_off", Var::V3(off));
            }
        }
        let holder = self.holder.unwrap();
        let off = self.dir[self.offence as usize] as f64;
        if opts.get("low", false).truthy() && (kind == "backhand" || kind == "forehand") {
            let rt = Vec3::new(off, 0.0, 0.0).cross(Vec3::UP);
            if !look_only {
                self.pivot = (rt * (if kind == "forehand" { 1.0 } else { -1.0 }) * self.pl[holder].hand() + Vec3::new(off * 0.3, 0.0, 0.0)).normalized();
            }
            kind = format!("low_{}", kind);
        }
        if opts.get("fake_first", false).truthy() && !look_only {
            let later = opts.duplicate(false);
            later.erase("fake_first");
            self.fake_then = arr![target, kind.as_str(), later];
            let side = match throw_solver::kinds(&kind) {
                Some(k) => k[4] * self.pl[holder].hand(),
                None => 0.0,
            };
            self.fake_("the other way", if side != 0.0 { -signf(side) } else { 1.0 }, false);
            return true;
        }
        self.faking = 0.0;
        self.fake_bite_pending = false;
        self.fake_then = Arr::new();
        let mut to: Option<PId> = opts.get("to", Var::Nil).p();
        let mut mate = to.is_some() && self.pl[to.unwrap()].team == self.offence && to != self.holder;
        let space: bool = opts.get("space", false).b();
        let stick_at = target;
        let aim_off: Vec3 = if opts.has("aim_off") { opts.at("aim_off").v3() } else { Vec3::ZERO };
        if mate && !space {
            target = self.lead_for(to, &kind, opts.clone()) + aim_off;
        }
        if by_hand {
            target = self.clamp_to_reach(target, &kind, &opts).0;
        }
        let hp = self.pl[holder].pos;
        let mut r = self.user_release_(hp, target, &kind, opts.clone(), false).unwrap();
        let mut lead_cut = false;
        if mate && !space && !look_only && self.other_throw_(r.clone(), opts.clone()) {
            for f in LEAD_CUTS {
                let t2: Vec3 = self.pl[to.unwrap()].pos.lerp(target, f);
                let r2 = self.user_release_(hp, t2, &kind, opts.clone(), false).unwrap();
                if !self.other_throw_(r2.clone(), opts.clone()) {
                    r = r2;
                    target = t2;
                    lead_cut = true;
                    break;
                }
            }
        }
        if mate && !space && !lead_cut {
            let wu = self.windup_of(&kind);
            if !self.meet_(r.clone(), to, wu) {
                let wu = self.windup_of(&kind);
                let ft = r.borrow().flight_time;
                let again = self.lead_at_(to, wu + ft) + aim_off;
                let again = if by_hand { self.clamp_to_reach(again, &kind, &opts).0 } else { again };
                let a = r.borrow().arrival;
                if again.distance_to(Vec3::new(a.x as f64, 0.0, a.z as f64)) > 0.5 {
                    r = self.user_release_(hp, again, &kind, opts.clone(), false).unwrap();
                    target = again;
                    let wu = self.windup_of(&kind);
                    self.meet_(r.clone(), to, wu);
                }
            }
        }
        if look_only {
            if opts.get("basket", false).truthy() && self.practice == "throw" && self.tp_basket() {
                self.into_basket_(r.clone());
            }
            self.preview_path = Vec::new();
            let st = r.borrow().state.clone().unwrap();
            for e in disc_flight::simulate(&st.borrow(), DT, 0.0, 12.0, self.wind) {
                self.preview_path.push(e.1);
                if self.practice == "throw" && self.tp_in_basket_(e.1) {
                    break;
                }
            }
            self.previews += 1;
            self.last_preview = asked;
            return true;
        }
        if self.practice == "throw" && self.tp_basket() {
            self.basket_locked = opts.get("basket", false).b();
            if self.basket_locked {
                self.into_basket_(r.clone());
            }
            self.start_throw_(r.clone(), None);
            return true;
        }
        self.human_threw = true;
        self.free_throw = !mate;
        self.aimed_at = None;
        self.hlog_start_(asked, target, r.clone(), stick_at, lead_cut);
        if !mate {
            let at = self.nearest_(self.offence, target, self.holder);
            if let Some(at) = at {
                let ap = self.pl[at].pos;
                if Vec3::new(ap.x as f64 - target.x as f64, 0.0, ap.z as f64 - target.z as f64).length() < AIM_AT {
                    self.aimed_at = Some(at);
                    to = Some(at);
                    mate = true;
                }
            }
        }
        let who = if mate { to } else { self.best_receiver_(r.clone(), self.holder) };
        let mut row = super::team_variety::row_of_throw(&kind, &opts);
        if self.no_hammers_now() && (kind == "blade" || kind == "scoober") {
            row = format!("k_{kind}");
        }
        self.tv_note_(self.offence, &row, false);
        self.start_throw_(r.clone(), who);
        true
    }
    pub fn other_throw_(&mut self, r: Shared<Release>, opts: Dict) -> bool {
        let rb = r.borrow();
        (rb.huck && !opts.get("huck", false).truthy()) || rb.power || !rb.reachable
    }
    pub fn hlog_start_(&mut self, asked: Arr, target: Vec3, r: Shared<Release>, stick_at: Vec3, lead_cut: bool) {
        if !self.hlog_open.is_empty() {
            self.hlog_close_("not released");
        }
        let rb = r.borrow().clone();
        let o = asked.at(2).dict();
        let notes = Arr::new();
        let ak = asked.at(1).s().to_string();
        let want_k = if o.get("low", false).truthy() && (ak == "backhand" || ak == "forehand") { format!("low_{}", ak) } else { ak.clone() };
        if rb.kind != want_k {
            notes.push(format!("kind {} -> {}", want_k, rb.kind));
        }
        for f in ["bounce", "floaty", "high"] {
            let a = o.get(f, 0.0).f();
            let got = match f {
                "bounce" => rb.bounce,
                "floaty" => rb.floaty,
                _ => rb.high,
            };
            if a > 0.05 && got < a - 0.05 {
                notes.push(format!("{} {:.2} -> {:.2}", f, a, got));
            }
        }
        if o.get("io", false).truthy() && !rb.inside_out {
            notes.push("outside-in lost");
        }
        if o.get("oi", false).truthy() && !rb.outside_in && rb.kind != "hammer" {
            notes.push("inside-out lost");
        }
        if o.get("touch", false).truthy() && !rb.touch {
            notes.push("touch lost");
        }
        if rb.huck && !o.get("huck", false).truthy() {
            notes.push("made a huck");
        }
        if rb.power {
            notes.push("power grip");
        }
        if !rb.reachable {
            notes.push("out of reach: falls short");
        }
        let flat_t = Vec3::new(target.x as f64, 0.0, target.z as f64);
        let off = Vec3::new(rb.arrival.x as f64, 0.0, rb.arrival.z as f64).distance_to(flat_t);
        if off > 1.5 {
            notes.push(format!("lands {:.1} m from its target", off));
        }
        if lead_cut {
            notes.push("lead cut back to where this throw reaches");
        }
        let holder = self.holder.unwrap();
        let hp = self.pl[holder].pos;
        let aim_d = if stick_at != V3_INF {
            Vec3::new(stick_at.x as f64 - hp.x as f64, 0.0, stick_at.z as f64 - hp.z as f64).length()
        } else {
            -1.0
        };
        let led_d = Vec3::new(target.x as f64 - hp.x as f64, 0.0, target.z as f64 - hp.z as f64).length();
        let mut shape: Vec<String> = Vec::new();
        for f in ["bounce", "floaty", "high", "more", "hook", "arc", "roll"] {
            if o.get(f, 0.0).f() > 0.0 {
                shape.push(format!("{} {:.2}", f, o.at(f).f()));
            }
        }
        for f in ["io", "oi", "touch", "low", "huck", "fake_first"] {
            if o.get(f, false).truthy() {
                shape.push(f.to_string());
            }
        }
        let to: Option<PId> = o.get("to", Var::Nil).p();
        let who = format!(
            "{} #{}{} arm {:.2}",
            self.names[self.offence as usize],
            self.pl[holder].number,
            if self.pl[holder].hand() < 0.0 { " lefty" } else { "" },
            throw_solver::st().speed_k
        );
        let asked_s = format!("{}{}", ak, if !shape.is_empty() { format!(" ({})", shape.join(", ")) } else { String::new() });
        let thrown = format!(
            "{}{}{}{}{}{}{}{}",
            rb.kind,
            if rb.huck { " huck" } else { "" },
            if rb.touch { " touch" } else { "" },
            if rb.inside_out { " io" } else { "" },
            if rb.outside_in { " oi" } else { "" },
            if rb.bounce > 0.0 { format!(" bounce {:.2}", rb.bounce) } else { String::new() },
            if rb.floaty > 0.0 { format!(" float {:.2}", rb.floaty) } else { String::new() },
            if rb.high > 0.0 { format!(" high {:.2}", rb.high) } else { String::new() }
        );
        let to_s = match to {
            Some(t) => format!("#{} (picked)", self.pl[t].number),
            None => "a spot".to_string(),
        };
        let dist = Vec3::new(rb.arrival.x as f64 - hp.x as f64, 0.0, rb.arrival.z as f64 - hp.z as f64).length();
        self.hlog_open = dict! {"t" => self.clock, "team" => self.offence, "who" => who, "by" => Var::P(holder), "asked" => asked_s,
            "thrown" => thrown, "to" => to_s, "dist" => dist, "aim_d" => aim_d, "led_d" => led_d, "notes" => notes, "released" => false};
    }
    pub fn hlog_close_(&mut self, outcome: &str) {
        if self.hlog_open.is_empty() {
            return;
        }
        self.hlog_open.set("outcome", outcome);
        let after = if self.hlog_open.get("released", false).truthy() {
            self.clock - self.hlog_open.get("clock", self.clock).f()
        } else {
            -1.0
        };
        self.hlog_open.set("after", after);
        self.hlog_open.erase("by");
        self.human_log.push(self.hlog_open.clone());
        self.hlog_n += 1;
        if self.human_log.len() as i64 > HLOG_MAX {
            self.human_log.pop_front();
        }
        self.hlog_open = Dict::new();
    }
    pub fn hlog_line(e: Dict) -> String {
        let who = if e.has("who") { format!("{}  ", e.at("who").s()) } else { String::new() };
        let after = if e.get("after", -1.0).f() >= 0.0 { format!(" {:.2} s after the release", e.at("after").f()) } else { String::new() };
        let defender = e.get("defender", "").s();
        let near = if &*defender != "" { format!("  near: {}", defender) } else { String::new() };
        let notes = e.at("notes").arr();
        let changed = if !notes.is_empty() {
            let v: Vec<String> = notes.items().iter().map(|x| x.s().to_string()).collect();
            format!("  CHANGED: {}", v.join("; "))
        } else {
            String::new()
        };
        format!(
            "{}{:7.1} s  asked: {}  ->  thrown: {}  to {} (aimed {:.0} m, led to {:.0} m, lands {:.0} m)  |  {}{}{}{}",
            who,
            e.at("t").f(),
            e.at("asked").s(),
            e.at("thrown").s(),
            e.at("to").s(),
            e.get("aim_d", -1.0).f(),
            e.get("led_d", -1.0).f(),
            e.at("dist").f(),
            e.at("outcome").s(),
            after,
            near,
            changed
        )
    }
    pub fn best_receiver_(&mut self, r: Shared<Release>, skip: Option<PId>) -> Option<PId> {
        let mut best: Option<PId> = None;
        let mut best_late = 1e9;
        for q in self.teams[self.offence as usize].clone() {
            if Some(q) == skip || self.pl[q].benched {
                continue;
            }
            let late = self.late_to_(Some(q), r.clone());
            if late < best_late {
                best_late = late;
                best = Some(q);
            }
        }
        best
    }
    pub fn late_to_(&mut self, p: Option<PId>, r: Shared<Release>) -> f64 {
        let p = p.unwrap();
        let (kind, path) = {
            let rb = r.borrow();
            (rb.kind.clone(), rb.path.clone())
        };
        let now = if self.phase == Phase::FLIGHT || self.phase == Phase::PULL {
            self.disc.time
        } else {
            -get(WINDUP, kind.as_str()).unwrap_or(0.35)
        };
        let start_lag = 0.3 * (1.0 - clampf(self.pl[p].vel.length() / self.pl[p].speed, 0.0, 1.0));
        let mut best = 1e9;
        for e in path {
            let t: f64 = e.0 - now;
            let q = e.1;
            if t < 0.05 || q.y as f64 > CATCH_TOP - 0.2 || (q.y as f64) < 0.3 {
                continue;
            }
            let late = (self.pl[p].pos.distance_to(Vec3::new(q.x as f64, 0.0, q.z as f64)) - REACH * 0.6) / self.pl[p].speed + start_lag - t;
            best = minf(best, late);
        }
        best
    }
    pub fn call_up(&mut self, t: i64) -> bool {
        if self.offence == t {
            return false;
        }
        if self.phase == Phase::FLIGHT && !self.is_pull {
            if !self.up_called.at(t).b() {
                self.up_called.set(t, true);
                let m = format!("{}: Up!", self.names[t as usize]);
                self.say(&m);
            }
            return true;
        }
        self.up_pressed = self.clock;
        self.phase == Phase::HOLD && self.pending.is_some()
    }
    pub fn knows_up(&mut self, q: Option<PId>) -> bool {
        let q = q.unwrap();
        self.pl[q].team == self.offence || self.is_pull || self.phase != Phase::FLIGHT || self.pl[q].knew_at >= 0.0
    }
    pub fn reacting_(&mut self, q: Option<PId>) -> bool {
        let q = q.unwrap();
        let rk = self.release.as_ref().map(|r| r.borrow().kind.clone());
        let k = if rk.as_deref().map_or(false, |k| ["hammer", "scoober", "blade", "upside_down_backhand"].contains(&k)) {
            1.0 - LEARN_REACT * self.leaning(self.pl[q].team, "overhead")
        } else {
            1.0
        };
        self.phase == Phase::FLIGHT
            && self.release.is_some()
            && self.pl[q].knew_at >= 0.0
            && self.disc.time - self.pl[q].knew_at > self.tune.at("react").f() * PR_REACT * k
    }
    pub fn awareness_(&mut self) {
        if self.is_pull || self.phase != Phase::FLIGHT {
            return;
        }
        let d = 1 - self.offence;
        if self.practice == "throw" || self.practice == "defence_drill" {
            self.up_called.set(d, true);
        }
        if !self.up_called.at(d).b() {
            let marker_calls = self.up_by.is_some() && !(self.is_human(d) && self.is_h_(self.up_by));
            if (marker_calls && self.disc.time >= UP_DELAY) || self.disc.time >= UP_LATE {
                self.up_called.set(d, true);
                let m = format!("{}: Up!", self.names[d as usize]);
                self.say(&m);
            }
        }
        for q in self.teams[d as usize].clone() {
            if self.pl[q].benched || self.pl[q].knew_at >= 0.0 {
                continue;
            }
            let qp = self.pl[q].pos;
            let dp = self.disc.pos;
            let to_d = Vec3::new(dp.x as f64 - qp.x as f64, 0.0, dp.z as f64 - qp.z as f64);
            let sees = to_d.length() < UP_NEAR || self.in_view(Some(q), dp);
            if sees || self.up_called.at(d).b() {
                self.pl[q].knew_at = self.disc.time;
            }
        }
    }
    pub fn in_view(&mut self, p: Option<PId>, at: Vec3) -> bool {
        let p = p.unwrap();
        let pp = self.pl[p].pos;
        let to = Vec3::new(at.x as f64 - pp.x as f64, 0.0, at.z as f64 - pp.z as f64);
        if to.length() < NEAR_SEE {
            return true;
        }
        let half = if self.pl[p].view_half > 0.0 { self.pl[p].view_half } else { VIEW_HALF };
        self.pl[p].gaze.dot(to.normalized()) >= half.cos()
    }
    pub fn look_(&mut self, dt: f64) {
        for t in 0..2usize {
            for p in self.teams[t].clone() {
                if self.pl[p].benched {
                    continue;
                }
                let defending = t as i64 != self.offence && !self.is_pull;
                if !self.pl[p].gaze_held {
                    let at = self.gaze_at_(Some(p), defending, dt);
                    let pp = self.pl[p].pos;
                    let mut want = Vec3::new(at.x as f64 - pp.x as f64, 0.0, at.z as f64 - pp.z as f64);
                    let pv = self.pl[p].vel;
                    let v = Vec3::new(pv.x as f64, 0.0, pv.z as f64);
                    if want.length() > 0.05 {
                        want = want.normalized();
                        if v.length() >= 1.5 {
                            let head = v.normalized();
                            let ang = head.signed_angle_to(want, Vec3::UP);
                            want = head.rotated(Vec3::UP, clampf(ang, -HEAD_TWIST, HEAD_TWIST));
                        }
                        let turn = self.pl[p].gaze.signed_angle_to(want, Vec3::UP);
                        self.pl[p].gaze = self.pl[p].gaze.rotated(Vec3::UP, clampf(turn, -GAZE_RATE * dt, GAZE_RATE * dt)).normalized();
                    }
                }
                if self.def_model && defending {
                    self.dm_saw_(p);
                }
                let mk = self.pl[p].mark;
                if defending && mk.is_some() && !self.pl[mk.unwrap()].benched {
                    let mp = self.pl[mk.unwrap()].pos;
                    self.pl[p].mark_unseen = if self.in_view(Some(p), mp) { 0.0 } else { self.pl[p].mark_unseen + dt };
                } else {
                    self.pl[p].mark_unseen = 0.0;
                }
            }
        }
    }
    pub fn gaze_at_(&mut self, p: Option<PId>, defending: bool, dt: f64) -> Vec3 {
        let p = p.unwrap();
        let d = Vec3::new(self.disc.pos.x as f64, 0.0, self.disc.pos.z as f64);
        if Some(p) == self.holder {
            return self.pl[p].pos + Vec3::new(self.dir[self.pl[p].team as usize] as f64 * 10.0, 0.0, 0.0);
        }
        if self.def_model && defending && !(self.phase == Phase::FLIGHT && self.pl[p].knew_at >= 0.0) {
            if let Some(at) = self.dm_gaze_at(p, dt) {
                return at;
            }
        }
        let mk = self.pl[p].mark;
        if !defending || mk.is_none() || self.pl[mk.unwrap()].benched || self.defence[self.pl[p].team as usize] == "zone" || self.pl[p].role == "mark" {
            return d;
        }
        if self.phase == Phase::FLIGHT && self.pl[p].knew_at >= 0.0 {
            self.pl[p].glance_left = 0.0;
            return d;
        }
        self.pl[p].glance_left = maxf(0.0, self.pl[p].glance_left - dt);
        if self.pl[p].glance_left <= 0.0 && self.pl[p].mark_unseen >= GLANCE_AFTER {
            self.pl[p].glance_left = GLANCE_FOR;
        }
        if self.pl[p].glance_left > 0.0 { self.pl[mk.unwrap()].pos } else { d }
    }
    pub fn blind_late(&mut self, q: Option<PId>, from: Vec3) -> f64 {
        let q = q.unwrap();
        if self.pl[q].benched || self.in_view(Some(q), from) {
            return 0.0;
        }
        let up = if self.marker_().is_some() { UP_DELAY } else { UP_LATE };
        if !self.pl[q].gaze_held && self.pl[q].glance_left > 0.0 { minf(self.pl[q].glance_left, up) } else { up }
    }
    pub fn defender_of(&mut self, p: Option<PId>) -> Option<PId> {
        let p = p.unwrap();
        for q in self.teams[(1 - self.pl[p].team) as usize].clone() {
            if self.pl[q].mark == Some(p) && !self.pl[q].benched && self.pl[q].role != "mark" {
                return Some(q);
            }
        }
        None
    }
    pub fn blind_cut_(&mut self, p: Option<PId>, base: Vec3, d: i64) -> bool {
        if self.defence[(1 - self.offence) as usize] == "zone" || self.phase != Phase::HOLD || self.holder.is_none() {
            return false;
        }
        let q = self.defender_of(p);
        if q.is_none() || self.pl[q.unwrap()].mark_unseen < BLIND_GO {
            return false;
        }
        let q = q.unwrap();
        let back = -self.pl[q].gaze;
        let deep = back.x as f64 * d as f64 > 0.5;
        let side = if absf(back.z as f64) > 0.3 {
            signf(back.z as f64)
        } else if absf(self.mark_side().z as f64) > 0.1 {
            -signf(self.mark_side().z as f64)
        } else {
            1.0
        };
        let pp = p.unwrap();
        self.pl[pp].chain = 0;
        self.pepper.erase(Key::P(pp));
        self.plan_cut_(p, base, d, deep, side, f64::NAN);
        true
    }
    pub fn free_chase_(&mut self, dt: f64) {
        if !self.free_throw || self.is_pull || self.release.is_none() || self.phase != Phase::FLIGHT {
            return;
        }
        self.chase_in -= dt;
        if self.chase_in > 0.0 {
            return;
        }
        self.chase_in = CHASE_EVERY;
        let mut lates: Vec<(PId, f64)> = Vec::new();
        let rel = self.release.clone().unwrap();
        for q in self.teams[self.offence as usize].clone() {
            if Some(q) != self.thrower && !self.pl[q].benched {
                let l = self.late_to_(Some(q), rel.clone());
                lates.push((q, l));
            }
        }
        let get_late = |lates: &Vec<(PId, f64)>, who: PId| -> Option<f64> { lates.iter().find(|(k, _)| *k == who).map(|(_, v)| *v) };
        let mut best: Option<PId> = self.receiver;
        for &(q, lq) in lates.iter() {
            let bl = match best {
                Some(b) => get_late(&lates, b).unwrap_or(1e9),
                None => 1e9,
            };
            if best.is_none() || lq < bl - CHASE_SWITCH {
                best = Some(q);
            }
        }
        if let Some(a) = self.aimed_at {
            if self.pl[a].role != "receive" {
                self.pl[a].role = "receive".to_string();
                self.pl[a].legs = Arr::new();
            }
        }
        if best != self.receiver && best.is_some() {
            if let Some(r) = self.receiver {
                if self.pl[r].role == "receive" {
                    self.pl[r].role = "stack".to_string();
                }
            }
            self.receiver = best;
        }
        if let Some(r) = self.receiver {
            self.pl[r].role = "receive".to_string();
            self.pl[r].legs = Arr::new();
            for &(q, lq) in lates.iter() {
                if q != r && lq < get_late(&lates, r).unwrap() + CHASE_TOO && self.pl[q].role != "receive" {
                    self.pl[q].role = "receive".to_string();
                    self.pl[q].legs = Arr::new();
                }
            }
        }
    }
    pub fn user_release_(&mut self, from: Vec3, target: Vec3, kind: &str, opts: Dict, ai: bool) -> Option<Shared<Release>> {
        let mut target = target;
        let arc = if is_arc_kind(kind) { clampf(opts.get("arc", 0.0).f(), 0.0, 1.0) } else { 0.0 };
        throw_solver::set(|s| s.arc = arc);
        let ro = if kind == throw_solver::UDBH { clampf(opts.get("roll", 0.0).f(), 0.0, 1.0) } else { 0.0 };
        throw_solver::set(|s| s.roll_over = ro);
        let saved = throw_solver::st().wind;
        if !ai && (self.practice == "throw" || self.wind_on()) && !(opts.has("to") && !self.no_lock()) {
            throw_solver::set(|s| s.wind = Vec3::ZERO);
            if self.tp_basket() {
                throw_solver::set(|s| s.aim_height = BASKET_AIM);
            }
        }
        let mut r: Option<Shared<Release>> = None;
        let io: bool = opts.get("io", false).b();
        let oi: bool = opts.get("oi", false).truthy() && !io;
        let bounce: f64 = opts.get("bounce", 0.0).f();
        let floaty: f64 = opts.get("floaty", 0.0).f();
        let high: f64 = opts.get("high", 0.0).f();
        let more: f64 = opts.get("more", 0.0).f();
        let hook: f64 = if io || oi { opts.get("hook", 0.0).f() } else { 0.0 };
        let mut dist = Vec2::new(target.x as f64 - from.x as f64, target.z as f64 - from.z as f64).length();
        let pk: String = if kind.starts_with("low_") {
            throw_solver::flat_like(kind).unwrap_or(kind).to_string()
        } else {
            kind.to_string()
        };
        let simple_huck: bool = opts.get("huck", false).b();
        let no_force: bool = opts.get("no_force", false).b();
        if TOUCH_KINDS_.contains(&pk.as_str())
            && disc_flight::rigid()
            && (dist > throw_solver::HALF_FIELD
                || (dist >= HUCK_LEN && (simple_huck || (oi && bounce <= 0.0 && floaty <= 0.0 && high <= 0.0 && hook <= 0.0))))
        {
            let rr = throw_solver::solve_power(
                from,
                target,
                &pk,
                more,
                oi || simple_huck || no_force,
                if io { throw_solver::IO_BANK + throw_solver::MORE_BANK_IO * more } else { 0.0 },
                io,
            );
            if !ai {
                throw_solver::set(|s| s.wind = saved);
                throw_solver::set(|s| s.aim_height = throw_solver::CATCH_HEIGHT);
            }
            return Some(rr);
        }
        if dist > throw_solver::HALF_FIELD {
            target = from
                + Vec3::new(target.x as f64 - from.x as f64, 0.0, target.z as f64 - from.z as f64).normalized() * throw_solver::HALF_FIELD
                + Vec3::new(0.0, target.y as f64, 0.0);
            dist = throw_solver::HALF_FIELD;
        }
        let forced: bool = !ai && dist > HUCK_LEN && TOUCH_KINDS_.contains(&kind) && !opts.get("no_force", false).truthy();
        if forced && !io && !oi && bounce <= 0.0 && floaty <= 0.0 && high <= 0.0 {
            r = Some(throw_solver::solve_flat_long(from, target, kind));
        } else if forced {
            let fr = throw_solver::force_roll_for(dist);
            throw_solver::set(|s| s.force_roll = fr);
        }
        if r.is_none() && kind == "hammer" && (io || oi || more > 0.0) {
            r = Some(throw_solver::solve_hammer(from, target, io, oi, more));
        }
        if r.is_none() && opts.get("touch", false).truthy() && !opts.get("huck", false).truthy() && !io && !oi {
            let rr = throw_solver::solve_touch(from, target, kind);
            let reach = rr.borrow().reachable;
            r = if !reach { None } else { Some(rr) };
        }
        if r.is_none() && oi && TOUCH_KINDS_.contains(&kind) && bounce <= 0.0 && floaty <= 0.0 && high <= 0.0 && hook <= 0.0 && self.needs_huck_(from, target, kind) {
            r = Some(throw_solver::solve_power(from, target, kind, more, true, 0.0, false));
        }
        if r.is_none() && kind == "cloud" {
            throw_solver::set(|s| s.cloud_high = high > 0.0);
            r = Some(throw_solver::solve(from, target, kind, false, false));
            throw_solver::set(|s| s.cloud_high = false);
        }
        if r.is_none() && (oi || bounce > 0.0 || floaty > 0.0 || high > 0.0 || more > 0.0 || (io && TOUCH_KINDS_.contains(&kind))) {
            r = Some(throw_solver::solve_shaped(from, target, kind, io, oi, bounce, floaty, high, more, hook));
        }
        if r.is_none() {
            r = Some(if opts.get("huck", false).truthy() {
                throw_solver::solve(from, target, kind, true, io)
            } else {
                throw_solver::solve_auto(from, target, kind, io)
            });
        }
        if !ai {
            throw_solver::set(|s| s.wind = saved);
            throw_solver::set(|s| s.aim_height = throw_solver::CATCH_HEIGHT);
            throw_solver::set(|s| s.force_roll = 0.0);
        }
        throw_solver::set(|s| s.arc = 0.0);
        throw_solver::set(|s| s.roll_over = 0.0);
        r
    }
    pub fn dump_target(&mut self) -> Option<PId> {
        if self.holder.is_none() || self.practice == "throw" {
            return None;
        }
        let holder = self.holder.unwrap();
        let hp = self.pl[holder].pos;
        let spot = self.dump_spot_(hp, self.dir[self.offence as usize]);
        let mut best: Option<PId> = None;
        for q in self.teams[self.offence as usize].clone() {
            let qp = self.pl[q].pos;
            if Some(q) == self.holder || self.pl[q].benched || !self.behind_(qp) {
                continue;
            }
            if best.is_none() || qp.distance_to(spot) < self.pl[best.unwrap()].pos.distance_to(spot) {
                best = Some(q);
            }
        }
        if best.is_some() && self.pl[best.unwrap()].pos.distance_to(hp) < DUMP_REACH { best } else { None }
    }
    pub fn dump_throw(&mut self) -> Arr {
        let dump = self.dump_target();
        if dump.is_none() {
            return Arr::new();
        }
        let dump = dump.unwrap();
        let dpos = self.pl[dump].pos;
        let mut m: Option<PId> = None;
        for q in self.teams[(1 - self.offence) as usize].clone() {
            if !self.pl[q].benched && self.pl[q].mark == Some(dump) && self.pl[q].role != "mark" {
                m = Some(q);
            }
        }
        let near = self.nearest_(1 - self.offence, dpos, None);
        if m.is_none() {
            m = near;
        }
        let open = near.is_none() || self.pl[near.unwrap()].pos.distance_to(dpos) > DUMP_OPEN;
        let dv = self.pl[dump].vel;
        let run = Vec2::new(dv.x as f64, dv.z as f64).length();
        if open && run >= DUMP_CUTTING {
            let st = self.side_throw(dpos);
            let lead = self.lead_for(Some(dump), &st, dict! {"io" => true});
            if self.behind_(lead) {
                let s2 = self.side_throw(lead);
                return arr![lead, s2, dict! {"io" => true, "to" => Var::P(dump)}];
            }
        }
        let mut spot = dpos;
        let holder = self.holder.unwrap();
        let hp = self.pl[holder].pos;
        if let Some(m) = m {
            let mp = self.pl[m].pos;
            let away = Vec3::new(dpos.x as f64 - mp.x as f64, 0.0, dpos.z as f64 - mp.z as f64);
            let dd: Vec3;
            if away.length() >= DUMP_SEP {
                dd = away.normalized();
            } else {
                let far = Vec3::new(mp.x as f64 - hp.x as f64, 0.0, mp.z as f64 - hp.z as f64).normalized();
                let mut side = away - far * away.dot(far);
                if side.length() < 0.2 {
                    side = Vec3::new(0.0, 0.0, if absf(dpos.z as f64) > 0.5 { -signf(dpos.z as f64) } else { 1.0 });
                }
                dd = (far + side.normalized()).normalized();
            }
            spot = dpos + dd * DUMP_LEAD;
        }
        let d = self.dir[self.offence as usize];
        if !self.behind_(spot) {
            spot.x = (hp.x as f64 - d as f64 * DUMP_BEHIND) as f32;
        }
        spot = Vec3::new(
            clampf(spot.x as f64, -field::pitch_l() + 1.0, field::pitch_l() - 1.0),
            0.0,
            clampf(spot.z as f64, -field::pitch_w() + 1.0, field::pitch_w() - 1.0),
        );
        let st = self.side_throw(spot);
        arr![spot, st, dict! {"floaty" => DUMP_FLOAT, "to" => Var::P(dump), "space" => true}]
    }
    pub fn behind_(&mut self, spot: Vec3) -> bool {
        match self.holder {
            Some(h) => (spot.x as f64 - self.pl[h].pos.x as f64) * self.dir[self.offence as usize] as f64 <= -DUMP_BEHIND,
            None => false,
        }
    }
    pub fn side_throw(&mut self, spot: Vec3) -> String {
        let mut who = self.holder;
        let mut d = self.dir[self.offence as usize];
        if who.is_none() && self.pull_aiming && self.phase == Phase::LINE_UP {
            who = Some(self.teams[self.pulling_team() as usize][3]);
            d = self.dir[self.pulling_team() as usize];
        }
        let right = Vec3::new(d as f64, 0.0, 0.0).cross(Vec3::UP);
        let go = match who {
            Some(w) => (spot - self.pl[w].pos).dot(right) * self.pl[w].hand() > 0.0,
            None => false,
        };
        (if go { "forehand" } else { "backhand" }).to_string()
    }
    pub fn lead_for(&mut self, p: Option<PId>, kind: &str, opts: Dict) -> Vec3 {
        let pi = p.unwrap();
        let holder = match self.holder {
            None => return self.pl[pi].pos,
            Some(h) => h,
        };
        let wind_up = self.windup_of(kind);
        let mut t = wind_up + 0.15 + self.pl[pi].pos.distance_to(self.pl[holder].pos) / 15.0;
        let mut spot = self.pl[pi].pos;
        for _i in 0..3 {
            spot = self.lead_at_(p, t);
            let hp = self.pl[holder].pos;
            let dist = Vec2::new(spot.x as f64 - hp.x as f64, spot.z as f64 - hp.z as f64).length();
            t = wind_up + self.flight_time(kind, opts.clone(), dist);
        }
        spot = self.lead_at_(p, t);
        self._lead_out.set(Key::P(pi), !field::in_bounds(spot));
        spot
    }
    pub fn lead_at_(&mut self, p: Option<PId>, t: f64) -> Vec3 {
        let pi = p.unwrap();
        let (pp, pv) = (self.pl[pi].pos, self.pl[pi].vel);
        let mut spot = pp + Vec3::new(pv.x as f64, 0.0, pv.z as f64) * t;
        if self.pl[pi].team == self.offence && Some(pi) != self.holder && self.pl[pi].legs.len() > 0 {
            spot = self.run_ahead_(p, t);
        }
        Vec3::new(
            clampf(spot.x as f64, -field::pitch_l() - LEAD_OUT, field::pitch_l() + LEAD_OUT),
            0.0,
            clampf(spot.z as f64, -field::pitch_w() - LEAD_OUT, field::pitch_w() + LEAD_OUT),
        )
    }
    pub fn lead_out(&mut self, p: Option<PId>) -> bool {
        match p {
            None => false,
            Some(p) => self._lead_out.get(Key::P(p), false).truthy(),
        }
    }
    pub fn run_ahead_(&mut self, p: Option<PId>, t: f64) -> Vec3 {
        let pi = p.unwrap();
        let mut got = self._ahead.get(Key::P(pi), Arr::new()).arr();
        if got.is_empty() || got.at(0).f() != self.clock {
            let path = self.run_ahead_path_(p);
            got = arr![self.clock, path];
            self._ahead.set(Key::P(pi), got.clone());
        }
        let pts = got.at(1).arr();
        let n = pts.len() as i64;
        let f = clampf(t / AHEAD_DT, 0.0, n as f64 - 1.0);
        let i = mini(f as i64, n - 2);
        let past: f64 = t - (n - 1) as f64 * AHEAD_DT;
        if past > 0.0 {
            let a = pts.at(-2).v3();
            let b = pts.at(-1).v3();
            return b + (b - a) / AHEAD_DT * past;
        }
        pts.at(i).v3().lerp(pts.at(i + 1).v3(), f - i as f64)
    }
    pub fn run_ahead_path_(&mut self, p: Option<PId>) -> Arr {
        let pi = p.unwrap();
        let src = self.pl[pi].clone();
        let mut q = PlayerState::new(src.team, -1, 0);
        q.pos = src.pos;
        q.vel = src.vel;
        q.speed = src.speed;
        q.accel = src.accel;
        q.decel = src.decel;
        q.energy = src.energy;
        q.stamina = src.stamina;
        q.recover = src.recover;
        q.fv = src.fv;
        q.pace = src.pace;
        let legs = src.legs.duplicate(true);
        let pts = Arr::new();
        pts.push(q.pos);
        let steps = (AHEAD_MAX / AHEAD_DT) as i64;
        for _k in 0..steps {
            q.steer = Vec3::ZERO;
            while !legs.is_empty() && {
                let l0 = legs.at(0).dict();
                !l0.has("to") && !l0.get("plant", false).truthy() && l0.get("hold", 0.0).f() <= 0.0
            } {
                legs.pop_front();
            }
            if legs.is_empty() {
                q.goal = if src.pos.distance_to(src.goal) > 1.0 && pts.len() == 1 {
                    src.goal
                } else {
                    q.pos + Vec3::new(q.vel.x as f64, 0.0, q.vel.z as f64) * 0.15
                };
            } else {
                let leg = legs.at(0).dict();
                if leg.get("plant", false).truthy() {
                    q.goal = q.pos;
                    q.planting = true;
                    if Vec3::new(q.vel.x as f64, 0.0, q.vel.z as f64).length() <= PLANT_SPEED {
                        legs.pop_front();
                    }
                } else if leg.get("hold", 0.0).f() > 0.0 {
                    q.goal = q.pos;
                    let h = leg.at("hold").f() - AHEAD_DT;
                    leg.set("hold", h);
                } else {
                    let to = leg.at("to").v3();
                    q.goal = to;
                    q.sprint = legs.len() > 1 || q.pos.distance_to(to) > CUT_SLOW;
                    if q.pos.distance_to(to) < (if legs.len() > 1 { 1.0 } else { 0.3 }) {
                        legs.pop_front();
                    }
                }
            }
            q.move_(AHEAD_DT);
            pts.push(q.pos);
        }
        pts
    }
    pub fn flight_time(&mut self, kind: &str, opts: Dict, dist: f64) -> f64 {
        let row = throw_solver::profile(if throw_solver::kinds(kind).is_some() { kind } else { "backhand" }, false, dist);
        let v = match row {
            None => 18.0,
            Some(r) => r[0],
        };
        let mut pace = 0.8;
        if opts.get("touch", false).truthy() {
            pace = 0.6;
        }
        let soft: f64 = maxf(opts.get("floaty", 0.0).f(), maxf(opts.get("bounce", 0.0).f(), opts.get("high", 0.0).f()));
        if soft > 0.0 {
            pace = lerpf(0.65, 0.4, soft);
        }
        if opts.get("huck", false).truthy() {
            pace = 0.75;
        }
        if opts.get("io", false).truthy() || opts.get("oi", false).truthy() {
            pace = minf(pace, lerpf(0.68, 0.40, clampf(opts.get("hook", 0.0).f(), 0.0, 1.0)));
        }
        dist / maxf(v * pace, 4.0)
    }
    pub fn meet_(&mut self, r: Shared<Release>, p: Option<PId>, wind_up: f64) -> bool {
        for k in MEET_PACE {
            let mut s0 = r.borrow().state.clone().unwrap().borrow().copy();
            s0.vel *= k;
            s0.ang *= k;
            if self.meet_with_(r.clone(), &s0, p, wind_up) {
                r.borrow_mut().speed *= k;
                return true;
            }
        }
        false
    }
    pub fn into_basket_(&mut self, r: Shared<Release>) {
        let rs = r.borrow().state.clone().unwrap();
        let c = Vec3::new(rs.borrow().pos.x as f64, 0.0, rs.borrow().pos.z as f64);
        let to = Vec3::new(self.basket.x as f64, 0.0, self.basket.z as f64);
        let reach = c.distance_to(to);
        let mut lo: f64 = BASKET_PACE[0];
        let mut hi: f64 = BASKET_PACE[1];
        let mut k = 1.0;
        for _i in 0..BASKET_TRIES {
            let mut st = r.borrow().state.clone().unwrap().borrow().copy();
            st.vel *= k;
            st.ang *= k;
            let path = disc_flight::simulate(&st, DT, 0.0, 12.0, Vec3::ZERO);
            let mut cross = V3_INF;
            for j in 1..path.len() {
                let b = path[j].1;
                if Vec3::new(b.x as f64, 0.0, b.z as f64).distance_to(c) >= reach {
                    let a = path[j - 1].1;
                    let da = Vec3::new(a.x as f64, 0.0, a.z as f64).distance_to(c);
                    let db = Vec3::new(b.x as f64, 0.0, b.z as f64).distance_to(c);
                    cross = a.lerp(b, clampf((reach - da) / maxf(db - da, 1e-6), 0.0, 1.0));
                    break;
                }
            }
            if cross == V3_INF {
                lo = k;
            } else {
                st.turn(if reach > 0.1 {
                    (Vec3::new(cross.x as f64, 0.0, cross.z as f64) - c).signed_angle_to(to - c, Vec3::UP)
                } else {
                    0.0
                });
                let turned = disc_flight::simulate(&st, DT, 0.0, 12.0, Vec3::ZERO);
                for e in turned.iter() {
                    if self.tp_in_basket_(e.1) {
                        let mut rb = r.borrow_mut();
                        rb.state = Some(shared(st.clone()));
                        rb.speed *= k;
                        rb.arrival = turned[turned.len() - 1].1;
                        rb.path = turned.clone();
                        return;
                    }
                }
                if cross.y as f64 > BASKET_AIM {
                    hi = k;
                } else {
                    lo = k;
                }
            }
            k = (lo + hi) * 0.5;
        }
    }
    pub fn meet_with_(&mut self, r: Shared<Release>, st: &State, p: Option<PId>, wind_up: f64) -> bool {
        let c = Vec3::new(st.pos.x as f64, 0.0, st.pos.z as f64);
        let wnd = if self.practice == "throw" { Vec3::ZERO } else { throw_solver::st().wind };
        let full = disc_flight::simulate(st, throw_solver::SOLVE_DT, 0.0, 12.0, wnd);
        for e in full.iter() {
            let tau: f64 = e.0;
            let q = e.1;
            if tau < CATCH_FROM || (q.y as f64) < 0.5 || q.y as f64 > CATCH_TOP - 0.2 {
                continue;
            }
            let her = self.lead_at_(p, wind_up + tau);
            let flat = Vec3::new(q.x as f64, 0.0, q.z as f64);
            let gap = flat.distance_to(c) - her.distance_to(c);
            if gap < 0.0 {
                continue;
            }
            if gap > 1.0 || her.distance_to(c) < 1.0 {
                return false;
            }
            let a = (flat - c).signed_angle_to(her - c, Vec3::UP);
            let mut st2 = st.clone();
            st2.turn(a);
            r.borrow_mut().state = Some(shared(st2));
            let mut path: Vec<(f64, Vec3)> = Vec::new();
            for f in full.iter() {
                if f.0 > tau {
                    break;
                }
                let at = f.1;
                let turned = c + (Vec3::new(at.x as f64, 0.0, at.z as f64) - c).rotated(Vec3::UP, a);
                path.push((f.0, Vec3::f32(turned.x, at.y, turned.z)));
            }
            let mut rb = r.borrow_mut();
            rb.arrival = path[path.len() - 1].1;
            rb.path = path;
            rb.flight_time = tau;
            return true;
        }
        false
    }
    pub fn snap_targets(&mut self) -> Arr {
        let out = Arr::new();
        if self.practice == "throw" && self.tp_basket() {
            out.push(arr![self.basket, Var::Nil]);
            return out;
        }
        let drill = self.practice == "throw" || self.practice == "defence_drill";
        for q in self.teams[self.offence as usize].clone() {
            if Some(q) != self.holder && !self.pl[q].benched && (self.lockable(Some(q)) || !drill) {
                let arrow = self.open_cut_dest(Some(q));
                let a = if !arrow.is_nil() { self.lead_for(Some(q), "backhand", Dict::new()) } else { self.pl[q].pos };
                out.push(arr![a, Var::P(q), !arrow.is_nil()]);
            }
        }
        out
    }
    pub fn open_cut_dest(&mut self, p: Option<PId>) -> Var {
        let pi = match p {
            None => return Var::Nil,
            Some(p) => p,
        };
        if self.holder.is_none() || self.pl[pi].team != self.offence || Some(pi) == self.holder || self.pl[pi].benched || !self.is_cutting(p) {
            return Var::Nil;
        }
        let mut dest = self.pl[pi].goal;
        if self.practice == "throw" || self.practice == "defence_drill" {
            if self.tp_cut.is_empty() || &*self.tp_cut.at("stage").s() != "cut" {
                return Var::Nil;
            }
            dest = self.tp_cut.at("to").v3();
        } else if self.pl[pi].legs.len() > 0 {
            if self.pl[pi].legs.len() > 1 {
                return Var::Nil;
            }
            dest = self.pl[pi].legs.at(0).dict().at("to").v3();
        }
        dest = Vec3::new(dest.x as f64, 0.0, dest.z as f64);
        let pp = self.pl[pi].pos;
        if dest.distance_to(Vec3::new(pp.x as f64, 0.0, pp.z as f64)) < 2.0 {
            return Var::Nil;
        }
        for q in self.teams[(1 - self.offence) as usize].clone() {
            if !self.pl[q].benched && self.pl[q].pos.distance_to(pp) < ARROW_COVER {
                return Var::Nil;
            }
        }
        Var::V3(dest)
    }
    pub fn lockable(&mut self, p: Option<PId>) -> bool {
        if self.is_cutting(p) {
            return true;
        }
        let pi = match p {
            None => return false,
            Some(p) => p,
        };
        if self.pl[pi].benched || self.pl[pi].team != self.offence || Some(pi) == self.holder {
            return false;
        }
        let mk = self.marker_();
        let (pp, pv) = (self.pl[pi].pos, self.pl[pi].vel);
        let soon = pp + Vec3::new(pv.x as f64, 0.0, pv.z as f64) * LOCK_SOON;
        let mut now_open = true;
        let mut soon_open = true;
        for q in self.teams[(1 - self.offence) as usize].clone() {
            if self.pl[q].benched || Some(q) == mk {
                continue;
            }
            let (qp, qv) = (self.pl[q].pos, self.pl[q].vel);
            if qp.distance_to(pp) < LOCK_OPEN {
                now_open = false;
            }
            if (qp + Vec3::new(qv.x as f64, 0.0, qv.z as f64) * LOCK_SOON).distance_to(soon) < LOCK_OPEN {
                soon_open = false;
            }
        }
        now_open || soon_open
    }
    pub fn is_cutting(&mut self, p: Option<PId>) -> bool {
        let pi = match p {
            None => return false,
            Some(p) => p,
        };
        if self.pl[pi].benched || self.pl[pi].team != self.offence || Some(pi) == self.holder {
            return false;
        }
        if self.practice == "throw" || self.practice == "defence_drill" {
            return self.holder.is_some()
                && !self.tp_cut.is_empty()
                && ["stand", "read", "sell", "plant", "jab", "cut", "open"].contains(&&*self.tp_cut.at("stage").s());
        }
        CUT_ROLES.contains(&self.pl[pi].role.as_str())
    }
    pub fn switch_to(&mut self, p: Option<PId>) {
        if self.own_on() || self.multi() {
            return;
        }
        let pi = match p {
            None => return,
            Some(p) => p,
        };
        if self.pl[pi].team != self.acting_team() || self.offence == self.acting_team() || self.pl[pi].benched {
            return;
        }
        if let Some(h) = self.human {
            self.pl[h].steer = Vec3::ZERO;
        }
        self.human = p;
        self.human_kept = self.pl[pi].role != "mark";
        let m = format!("You: #{}{}", self.pl[pi].number, if self.human_kept { "" } else { " (the mark)" });
        self.say(&m);
    }
    pub fn user_fake(&mut self) -> bool {
        if self.phase != Phase::HOLD || self.offence != self.acting_team() || self.holder.is_none() || self.windup_left > 0.0
            || self.faking > 0.0 || self.ai_holds()
        {
            return false;
        }
        let s = if self.fakes % 2 == 1 { 1.0 } else { -1.0 };
        self.fake_("pivot", s, false);
        true
    }
    pub fn fake_(&mut self, what: &str, side: f64, low: bool) {
        self.guess_bites_();
        self.fakes += 1;
        self.hold_fakes += 1;
        self.faking = FAKE_TIME;
        self.fake_kind = what.to_string();
        self.fake_side = side;
        self.fake_low = low && ["pivot", "the other way", "dump"].contains(&what);
        let d = self.dir[self.offence as usize] as f64;
        let right = Vec3::new(d, 0.0, 0.0).cross(Vec3::UP);
        match what {
            "huck" => self.fake_shift = Vec3::new(d * HUCK_FAKE_RUN, 0.0, 0.0),
            "dump" => self.fake_shift = Vec3::new(-d * FAKE_SHIFT, 0.0, 0.0) + right * side * FAKE_SHIFT,
            "over" => self.fake_shift = Vec3::new(-d * FAKE_SHIFT, 0.0, 0.0),
            _ => self.fake_shift = right * side * FAKE_SHIFT,
        }
        self.fake_pick_(what, side);
        if crate::fixes::fake_no_tells() {
            self.faking = self.fake_windup_(what);
            self.fake_bite_pending = true;
            return;
        }
        self.bite_check_();
    }
    pub fn fake_windup_(&mut self, what: &str) -> f64 {
        let kind = self.fake_throw_kind.clone();
        let base = WINDUP.iter().find(|(k, _)| *k == kind).map_or(0.35, |x| x.1);
        let w = match what {
            "huck" if kind == "forehand" => FOREHAND_HUCK,
            "huck" => base * HUCK_WINDUP,
            _ => base,
        };
        maxf(w, DT)
    }
    pub fn fake_end_(&mut self) {
        if self.fake_bite_pending && self.faking <= 0.0 {
            self.fake_bite_pending = false;
            self.bite_check_();
        }
    }
}
