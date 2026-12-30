// SPDX-License-Identifier: MPL-2.0
#![allow(clippy::needless_return)]

use super::*;

pub fn ix(i: i64, len: usize) -> usize {
    let n = len as i64;
    let k = if i < 0 { i + n } else { i };
    assert!(k >= 0 && k < n, "index {i} out of range for size {len}");
    k as usize
}

fn is_str(v: &Var, s: &str) -> bool {
    matches!(v, Var::Str(x) if &**x == s)
}

pub fn gd_float(s: &str) -> f64 {
    let t = s.trim_start();
    let b = t.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let d0 = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    if i == d0 {
        return 0.0;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        let e0 = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j > e0 {
            i = j;
        }
    }
    t[..i].parse::<f64>().unwrap_or(0.0)
}

pub fn parse_tune_json(s: &str) -> Option<Vec<(String, f64)>> {
    let b: Vec<char> = s.chars().collect();
    let mut i = 0;
    let ws = |i: &mut usize| {
        while *i < b.len() && b[*i].is_whitespace() {
            *i += 1;
        }
    };
    ws(&mut i);
    if i >= b.len() || b[i] != '{' {
        return None;
    }
    i += 1;
    let mut out = Vec::new();
    loop {
        ws(&mut i);
        if i < b.len() && b[i] == '}' {
            i += 1;
            break;
        }
        if i >= b.len() || b[i] != '"' {
            return None;
        }
        i += 1;
        let mut k = String::new();
        while i < b.len() && b[i] != '"' {
            k.push(b[i]);
            i += 1;
        }
        i += 1;
        ws(&mut i);
        if i >= b.len() || b[i] != ':' {
            return None;
        }
        i += 1;
        ws(&mut i);
        let st = i;
        while i < b.len() && b[i] != ',' && b[i] != '}' {
            i += 1;
        }
        let v: String = b[st..i].iter().collect();
        let v = v.trim();
        let f = match v {
            "true" => 1.0,
            "false" => 0.0,
            _ => v.parse::<f64>().ok()?,
        };
        out.push((k, f));
        ws(&mut i);
        if i < b.len() && b[i] == ',' {
            i += 1;
        }
    }
    ws(&mut i);
    if i != b.len() {
        return None;
    }
    Some(out)
}

fn env(k: &str) -> String {
    std::env::var(k).unwrap_or_default()
}

impl Match {
    pub(super) fn init_body(&mut self, seed_value: i64, human_side: i64) {
        field::clear_pitch();
        self.rng.set_seed_i(seed_value);
        self.body_rng.set_seed_i(seed_value.wrapping_mul(7).wrapping_add(3));
        self.pull_rng.set_seed_i(seed_value.wrapping_mul(13).wrapping_add(5));
        self.pose_rng.set_seed_i(seed_value.wrapping_mul(17).wrapping_add(3));
        self.poach_rng.set_seed_i(seed_value.wrapping_mul(19).wrapping_add(7));
        self.box_rng.set_seed_i(seed_value.wrapping_mul(23).wrapping_add(11));
        self.deflect_rng.set_seed_i(seed_value.wrapping_mul(29).wrapping_add(7));
        self.cont_rng.set_seed_i(seed_value.wrapping_mul(31).wrapping_add(13));
        self.pk_rng.set_seed_i(seed_value.wrapping_mul(37).wrapping_add(17));
        self.human_team = human_side;
        let e = env("ULT_TUNE");
        if e != "" {
            if let Some(extra) = parse_tune_json(&e) {
                for (k, v) in extra {
                    self.tune.set(k.as_str(), v);
                }
            }
        }
        let env_w = env("ULT_WIND");
        if env_w != "" {
            let wp: Vec<&str> = env_w.split(',').collect();
            self.set_wind(gd_float(wp[0]), if wp.len() > 1 { gd_float(wp[1]) } else { 0.0 });
        }
        let env_d = env("ULT_DEFENCE");
        if env_d != "" {
            let parts: Vec<&str> = env_d.split(',').collect();
            for t in 0..mini(2, parts.len() as i64) as usize {
                self.defence[t] = parts[t].trim().to_string();
            }
        }
        let numbers: [[i64; 7]; 2] = [[4, 7, 10, 12, 21, 23, 88], [2, 5, 9, 14, 17, 31, 44]];
        for t in 0..2usize {
            for i in 0..PLAYERS as usize {
                let mut p = PlayerState::new(t as i64, i as i64, numbers[t][i]);
                p.speed = crate::player_state::SPRINT * self.rng.randf_range(0.93, 1.0);
                p.set_kind(KINDS[t][i]);
                p.inner = Some(crate::var::shared(crate::inner::Inner::new(&mut self.rng)));
                p.height = MATCH_HEIGHTS[t][i];
                self.pl.push(p);
                let id = self.pl.len() - 1;
                self.teams[t].push(id);
            }
        }
        if env("ULT_STAKES") != "" {
            self.stakes = gd_float(&env("ULT_STAKES"));
        }
    }

    pub fn set_qualities(&mut self, on: bool) {
        self.qualities = on;
        for p in 0..self.pl.len() {
            let k = self.pl[p].kind.clone();
            let s = self.pl[p].speed;
            let salt = self.pl[p].q_salt;
            if on {
                self.rate_(p, salt);
            } else {
                self.pl[p].set_kind(&k);
                self.pl[p].speed = s;
                self.pl[p].quick = crate::qualities::AVERAGE;
                self.pl[p].endurance = crate::qualities::AVERAGE;
            }
        }
    }

    pub fn set_real_pace(&mut self, on: bool) {
        self.real_pace = on;
        for p in 0..self.pl.len() {
            self.pl[p].fv = on;
            self.pl[p].pace = 0.0;
        }
        let q = self.qualities;
        self.set_qualities(q);
    }

    pub fn rate_(&mut self, p: PId, salt: i64) {
        if !self.qualities {
            return;
        }
        let q = &mut self.pl[p];
        q.q_salt = salt;
        let (qk, en) = crate::qualities::rate(q.team, q.number, &q.kind, salt);
        q.set_qualities(qk, en);
    }

    pub fn entry_qualities(&self, t: i64, number: i64, kind: &str) -> (f64, f64) {
        if !self.qualities {
            return (crate::qualities::AVERAGE, crate::qualities::AVERAGE);
        }
        crate::qualities::rate(t, number, kind, 0)
    }

    pub fn set_human_bid(&mut self, v: bool) {
        self.human_bid = v;
        if let Some(h) = self.human {
            self.pl[h].hbid = v;
        }
    }

    pub fn tp_turns(&self) -> bool {
        (self.practice == "throw" || self.practice == "swings") && self.practice_two
    }

    pub fn tp_of(&self, who: i64) -> Dict {
        if !self.tp_turns() || who == self.tp_turn || self.tp_scores.len() < 2 {
            let d = self.tp_stats.duplicate(false);
            d.set("in", self.pr_score.at("hits"));
            return d;
        }
        let e = self.tp_scores.at(who).dict();
        let d2 = e.at("stats").dict().duplicate(false);
        d2.set("in", e.at("score").dict().at("hits"));
        d2
    }

    pub fn tp_hits_total(&self) -> i64 {
        let mut h = self.tp_stats.at("hits").i();
        if self.tp_turns() && self.tp_scores.len() == 2 {
            h += self.tp_scores.at(1 - self.tp_turn).dict().at("stats").dict().at("hits").i();
        }
        h
    }

    pub fn tp_next_turn_(&mut self) {
        self.tp_scores.set(self.tp_turn, dict! {"stats" => self.tp_stats.clone(), "score" => self.pr_score.clone()});
        self.tp_turn = 1 - self.tp_turn;
        self.tp_stats = self.tp_scores.at(self.tp_turn).dict().at("stats").dict();
        self.pr_score = self.tp_scores.at(self.tp_turn).dict().at("score").dict();
        self.say("Next throw: the other player's");
    }

    pub fn is_human(&self, t: i64) -> bool {
        t >= 0 && (t == self.human_team || t == self.human_team2)
    }

    pub fn ai_holds(&mut self) -> bool {
        if self.cs_throwing || self.holder.is_none() {
            return false;
        }
        let holder = self.holder.unwrap();
        if self.multi() {
            return !self._hum.has(holder_key(holder));
        }
        if self.cutter_seat.is_some() {
            return self.holder != self.cutter_seat;
        }
        let pk = self.pick_of(self.pl[holder].team);
        if pk.is_some() {
            return self.holder != pk;
        }
        if self.own_on() && self.is_human(self.pl[holder].team) {
            let mine = self.own_of(self.pl[holder].team);
            return mine.is_none() || self.holder != mine;
        }
        false
    }

    pub fn own_on(&self) -> bool {
        self.own_want && self.practice == "" && self.human_team >= 0 && (!self.thrower_ctrl || self.one_player)
    }

    pub fn own_plays(&self, t: i64) -> bool {
        self.one_player || self.own_line == "both" || (self.own_line == "o") == (self.point_pull != t)
    }

    pub fn own_of(&mut self, t: i64) -> Option<PId> {
        if self.multi() {
            return if self.cur_seat >= 0 && self.seats.at(self.cur_seat).dict().at("team").i() == t {
                self.seat_player(self.cur_seat)
            } else {
                None
            };
        }
        if t >= 0 && self.own_on() && self.is_human(t) && self.own_plays(t) {
            Some(self.teams[t as usize][ix(self.own_slot, 7)])
        } else {
            None
        }
    }

    pub fn multi(&self) -> bool {
        !self.seats.is_empty() && self.human_team >= 0
    }

    pub fn seat_plays(&self, i: i64) -> bool {
        if i < 0 || i >= self.seats.len() as i64 {
            return false;
        }
        let e = self.seats.at(i).dict();
        is_str(&e.at("line"), "both") || is_str(&e.at("line"), "o") == (self.point_pull != e.at("team").i())
    }

    pub fn seat_player(&self, i: i64) -> Option<PId> {
        if self.seat_plays(i) {
            let e = self.seats.at(i).dict();
            Some(self.teams[ix(e.at("team").i(), 2)][ix(e.at("slot").i(), 7)])
        } else {
            None
        }
    }

    pub fn is_h_(&self, p: Option<PId>) -> bool {
        let Some(p) = p else { return false };
        if self.multi() { self._hum.has(holder_key(p)) } else { Some(p) == self.human }
    }

    pub fn seat_of(&self, p: Option<PId>) -> i64 {
        match p {
            Some(p) => self._hum.get(holder_key(p), -1).i(),
            None => -1,
        }
    }

    pub fn seat_in(&mut self, i: i64) {
        self.cur_seat = i;
        self.acting = self.seats.at(i).dict().at("team").i();
        let me = self.seat_player(i);
        self.human = match me {
            Some(m) if self.offence != self.pl[m].team => Some(m),
            _ => None,
        };
    }

    pub fn seat_out(&mut self) {
        self.cur_seat = -1;
        self.acting = -1;
        self.human = self.step_human_();
    }

    pub fn step_human_(&mut self) -> Option<PId> {
        let m = self.marker_();
        match m {
            Some(x) if self._hum.has(holder_key(x)) => Some(x),
            _ => None,
        }
    }

    pub fn seat_switch(&mut self, i: i64, step: i64) -> Option<PId> {
        if i < 0 || i >= self.seats.len() as i64 {
            return None;
        }
        let me = self.seat_player(i)?;
        let t = self.pl[me].team;
        let at = Vec3::new(self.disc.pos.x as f64, 0.0, self.disc.pos.z as f64);
        let mut free: Vec<PId> = self.teams[ix(t, 2)]
            .iter()
            .copied()
            .filter(|&q| !self.pl[q].benched && (q == me || !self._hum.has(holder_key(q))))
            .collect();
        if free.len() < 2 {
            return None;
        }
        {
            let pl = &self.pl;
            sort::sort_custom(&mut free, |&a, &b| pl[a].pos.distance_to(at) < pl[b].pos.distance_to(at));
        }
        let fi = free.iter().position(|&q| q == me).map_or(-1, |k| k as i64);
        let nxt = free[posmod(fi + step, free.len() as i64) as usize];
        self.pl[me].steer = Vec3::ZERO;
        let slot = self.teams[ix(t, 2)].iter().position(|&q| q == nxt).map_or(-1, |k| k as i64);
        self.seats.at(i).dict().set("slot", slot);
        self.refresh_seats();
        if self.cur_seat == i {
            self.seat_in(i);
        }
        self.say(&format!("{}: #{}", self.names[ix(t, 2)], self.pl[nxt].number));
        Some(nxt)
    }

    pub fn refresh_seats(&mut self) {
        self._hum.clear();
        if !self.multi() {
            return;
        }
        for t in 0..2i64 {
            let mut has_od = false;
            for e in self.seats.items() {
                let e = e.dict();
                if e.at("team").i() == t && !is_str(&e.at("line"), "both") {
                    has_od = true;
                }
            }
            if has_od {
                self.put_line(t, if self.point_pull != t { 0 } else { 1 });
            }
        }
        for i in 0..self.seats.len() as i64 {
            let e = self.seats.at(i).dict();
            if self.seat_plays(i) {
                let t = e.at("team").i();
                let p = self.teams[ix(t, 2)][ix(e.at("slot").i(), 7)];
                self._hum.set(holder_key(p), i);
                if is_str(&e.at("line"), "both") && !self.lines.at(t).arr().is_empty() {
                    let le = self.lines.at(t).arr().at(0).arr().at(e.at("slot").i()).dict();
                    if self.pl[p].number != le.at("number").i() {
                        self.pl[p].number = le.at("number").i();
                        self.pl[p].speed = le.at("speed").f();
                        let kind = le.at("kind").s();
                        self.pl[p].set_kind(&kind);
                        self.rate_(p, 0);
                        self.pl[p].inner = le.at("inner").inner();
                    }
                }
            }
        }
    }

    pub fn human_holds(&mut self) -> bool {
        if self.multi() {
            self.holder.is_some() && self.is_h_(self.holder)
        } else {
            self.holder.is_some() && !self.ai_holds()
        }
    }

    pub fn acting_holds(&self) -> bool {
        !self.multi() || (self.holder.is_some() && self.cur_seat >= 0 && self.holder == self.seat_player(self.cur_seat))
    }

    pub fn pull_mine(&self) -> bool {
        !self.multi()
            || (self.cur_seat >= 0
                && self.seat_player(self.cur_seat).is_some()
                && self.seat_player(self.cur_seat) == Some(self.teams[ix(self.pulling_team(), 2)][3]))
    }

    pub fn own_slot_ident_(&mut self, t: i64) {
        if !self.own_on() || !self.is_human(t) || self.multi() {
            return;
        }
        if self.lines.at(t).arr().is_empty() {
            self.make_lines_();
        }
        let k = self.line_on.at(t).i();
        let e = if self.own_plays(t) {
            self.lines.at(t).arr().at(0).arr().at(self.own_slot).dict()
        } else {
            self.lines.at(t).arr().at(if k == 0 { 1 } else { k }).arr().at(self.own_slot).dict()
        };
        let p = self.teams[ix(t, 2)][ix(self.own_slot, 7)];
        if self.pl[p].number == e.at("number").i() {
            return;
        }
        self.pl[p].number = e.at("number").i();
        self.pl[p].speed = e.at("speed").f();
        let kind = e.at("kind").s();
        self.pl[p].set_kind(&kind);
        self.rate_(p, 0);
        self.pl[p].inner = e.at("inner").inner();
    }

    pub fn pick_of(&mut self, t: i64) -> Option<PId> {
        if t < 0 || self.own_on() || self.multi() || self.cutter_seat.is_some() || !self.is_human(t) {
            return None;
        }
        let p = self.chosen.at(t).p();
        match p {
            Some(x) if !self.pl[x].benched => Some(x),
            _ => None,
        }
    }

    pub fn cycle_chosen(&mut self, t: i64) -> String {
        if t < 0 || self.own_on() || self.cutter_seat.is_some() {
            return String::new();
        }
        let mates: Vec<PId> = self.teams[ix(t, 2)].iter().copied().filter(|&q| !self.pl[q].benched).collect();
        let i = match self.chosen.at(t).p() {
            Some(c) => mates.iter().position(|&q| q == c).map_or(-1, |k| k as i64),
            None => -1,
        };
        let nv: Var = if i + 1 < mates.len() as i64 { Var::P(mates[(i + 1) as usize]) } else { Var::Nil };
        self.chosen.set(t, nv);
        match self.chosen.at(t).p() {
            None => self.say("You: whoever has the disc (again: a player of your own)"),
            Some(c) => {
                let s = format!(
                    "You: #{}{}, yours to run (again: the next)",
                    self.pl[c].number,
                    if Some(c) == self.holder { " (she has the disc)" } else { "" }
                );
                self.say(&s);
            }
        }
        "you".to_string()
    }

    pub fn seat_for(&mut self, t: i64) -> Option<PId> {
        if self.multi() {
            let me = self.own_of(t);
            return if me.is_some() && t == self.offence && me != self.holder { me } else { None };
        }
        if let Some(cs) = self.cutter_seat {
            if self.pl[cs].team == t {
                return Some(cs);
            }
        }
        let pk = self.pick_of(t);
        if pk.is_some() {
            return if t == self.offence && pk != self.holder { pk } else { None };
        }
        let mine = self.own_of(t);
        if mine.is_some() && t == self.offence && mine != self.holder { mine } else { None }
    }

    pub fn is_seat_(&mut self, p: Option<PId>) -> bool {
        let pp = p.unwrap();
        if self.multi() {
            return self.pl[pp].team == self.offence && p != self.holder && self._hum.has(holder_key(pp));
        }
        if p == self.cutter_seat {
            return true;
        }
        let team = self.pl[pp].team;
        self.pl[pp].team == self.offence
            && p != self.holder
            && (p == self.own_of(team) || p == self.pick_of(team))
    }

    pub fn two_players(&self) -> bool {
        self.human_team >= 0 && self.human_team2 >= 0
    }

    pub fn acting_team(&self) -> i64 {
        if self.acting >= 0 { self.acting } else { self.human_team }
    }

    pub fn d_human(&self) -> i64 {
        if self.is_human(1 - self.offence) { 1 - self.offence } else { -1 }
    }

    pub fn moment_pressure(&mut self) -> f64 {
        let played = (self.score[0] + self.score[1]) as f64;
        let opening = OPENING * maxf(0.0, 1.0 - played / OPENING_POINTS);
        let hi = maxi(self.score[0], self.score[1]);
        let to = self.game_to();
        let mut late = 0.0;
        if self.score[0] == to - 1 && self.score[1] == to - 1 {
            late = UNIVERSE;
        } else if hi == to - 1 {
            late = GAME_POINT;
        } else if hi >= self.late_from() && absi(self.score[0] - self.score[1]) <= 1 {
            late = CLOSE_LATE;
        }
        clampf(self.stakes * (PRESSURE_BASE + maxf(opening, late)), 0.0, 1.0)
    }

    pub fn stage(&mut self) -> String {
        let to = self.game_to();
        if self.score[0] == to - 1 && self.score[1] == to - 1 {
            return "universe point".to_string();
        }
        if maxi(self.score[0], self.score[1]) == to - 1 {
            return "game point".to_string();
        }
        if ((self.score[0] + self.score[1]) as f64) < OPENING_POINTS && self.stakes > 0.7 {
            return "opening".to_string();
        }
        String::new()
    }

    pub fn set_wind(&mut self, speed: f64, deg: f64) {
        self.wind_still = false;
        self.wind_base = Vec3::new(deg_to_rad(deg).cos(), 0.0, deg_to_rad(deg).sin()) * speed;
        self.wind = self.wind_base;
        let w = self.wind_base;
        crate::throw_solver::set(|s| s.wind = w);
    }

    pub fn say(&mut self, text: &str) {
        self.events.push(dict! {"t" => self.clock, "text" => text});
        if self._intro_pending && self.practice != "" {
            self.pr_intro = text.to_string();
            self._intro_pending = false;
        }
        if self.events.len() > 60 {
            self.events.pop_front();
        }
    }

    pub fn call_play(&mut self, t: i64, kind: &str) {
        if PLAYS.contains(&kind) {
            self.play[ix(t, 2)] = kind.to_string();
            let n = self.names[ix(t, 2)].clone();
            self.say(&if kind != "iso" { format!("{} call: {} stack", n, kind) } else { format!("{} call: iso", n) });
        }
    }

    pub fn call_force(&mut self, t: i64, kind: &str) {
        if FORCES.contains(&kind) || kind == "trap" || (crate::fixes::force_home_away() && (kind == "home" || kind == "away")) {
            self.force[ix(t, 2)] = kind.to_string();
            self.force_hold[ix(t, 2)] = String::new();
            let n = self.names[ix(t, 2)].clone();
            self.say(&if kind == "home" || kind == "away" { format!("{} force {} side", n, kind) } else if kind != "straight" { format!("{} force {}", n, kind) } else { format!("{} straight up", n) });
        }
    }

    pub fn force_now(&mut self, t: i64) -> String {
        let f: String =
            if self.force_hold[ix(t, 2)] != "" { self.force_hold[ix(t, 2)].clone() } else { self.force[ix(t, 2)].clone() };
        if (f == "forehand" || f == "backhand")
            && t != self.offence
            && self.holder.is_some()
            && self.defence[ix(t, 2)] != "zone"
            && !self.is_human(t)
        {
            let fv = self.fav(t, self.holder);
            let side = self.fav_side(fv);
            if side == f {
                return (if f == "forehand" { "backhand" } else { "forehand" }).to_string();
            }
        }
        if let Some(f2) = self.adapt_force_(t, &f) {
            return f2;
        }
        f
    }

    pub fn trap_check_(&mut self, t: i64) {
        self.force_hold[ix(t, 2)] = String::new();
        if let Some(h) = self.holder {
            if absf(self.pl[h].pos.z as f64) > field::pitch_w() - TRAP_FROM && self.force[ix(t, 2)] != "straight" {
                self.force_hold[ix(t, 2)] = "trap".to_string();
            }
        }
    }

    pub fn call_defence(&mut self, t: i64, kind: &str) {
        self.defence_call[ix(t, 2)] = kind.to_string();
        let n = self.names[ix(t, 2)].clone();
        self.say(&format!(
            "{} will play {} defence from the next pull",
            n,
            if kind == "zone" { "zone" } else { "person-to-person" }
        ));
    }

    pub fn in_red_zone(&self) -> bool {
        let x: f64 = match self.holder {
            Some(h) => self.pl[h].pos.x as f64,
            None => self.disc.pos.x as f64,
        };
        field::pitch_goal() - x * (self.dir[ix(self.offence, 2)] as f64) < RED_ZONE
    }

    pub fn call_offence(&mut self, t: i64, button: &str) -> String {
        let ez = self.in_red_zone();
        let what: &str = get(if ez { EZ_CALLS } else { CALLS }, button).unwrap_or("");
        match what {
            "clear" | "reset" => self.run_set_play(t, what),
            "" => return String::new(),
            _ => {
                self.play[ix(t, 2)] = what.to_string();
                let n = self.names[ix(t, 2)].clone();
                let c = get(if ez { EZ_NAMES } else { CALL_NAMES }, what).unwrap();
                self.say(&format!("{} call: {}", n, c));
            }
        }
        what.to_string()
    }

    pub fn call_defence_now(&mut self, t: i64, kind: &str) {
        let was = self.defence[ix(t, 2)].clone();
        self.defence[ix(t, 2)] = kind.to_string();
        self.defence_call[ix(t, 2)] = String::new();
        let n = self.names[ix(t, 2)].clone();
        self.say(&format!("{}: {}!", n, if kind == "zone" { "Zone" } else { "Man" }));
        if was != kind {
            self.defence_roles_(t);
        }
    }

    pub fn defence_roles_(&mut self, t: i64) {
        let ph = self.phase;
        if t == self.offence || !(ph == Phase::HOLD || ph == Phase::PICKUP || ph == Phase::FLIGHT) {
            return;
        }
        let team = self.teams[ix(t, 2)].clone();
        if self.defence[ix(t, 2)] == "zone" {
            let mut nearest: Option<PId> = None;
            for &q in &team {
                self.pl[q].role = "zone".to_string();
                if let Some(h) = self.holder {
                    if self.pl[q].zone_role == "cup"
                        && !self.pl[q].benched
                        && (nearest.is_none()
                            || self.pl[q].pos.distance_to(self.pl[h].pos)
                                < self.pl[nearest.unwrap()].pos.distance_to(self.pl[h].pos))
                    {
                        nearest = Some(q);
                    }
                }
            }
            if let Some(n) = nearest {
                if self.phase == Phase::HOLD {
                    self.pl[n].role = "mark".to_string();
                }
            }
        } else {
            for &q in &team {
                self.pl[q].role = if self.holder.is_some() && self.phase == Phase::HOLD && self.pl[q].mark == self.holder {
                    "mark".to_string()
                } else {
                    "guard".to_string()
                };
            }
        }
        if self.is_human(t) && self.phase == Phase::HOLD {
            self.pick_human_();
        }
    }

    pub fn guess_throw(&mut self, kind: &str) -> bool {
        if self.d_human() < 0
            || self.acting_team() != self.d_human()
            || self.human.is_none()
            || self.guess_lock > 0.0
            || !GUESSES.contains(&kind)
        {
            return false;
        }
        self.mark_guess = kind.to_string();
        let n = self.pl[self.human.unwrap()].number;
        self.say(&format!("#{} reads the {}", n, kind));
        true
    }

    pub fn o_throw_of(&mut self, r: Shared<Release>, from: Vec3, to: Option<PId>) -> String {
        let r = r.borrow();
        let at = r.arrival;
        if (at.x as f64 - from.x as f64) * (self.dir[ix(self.offence, 2)] as f64) < 0.0
            && Vec3::new(at.x as f64 - from.x as f64, 0.0, at.z as f64 - from.z as f64).length() < 15.0
        {
            return "dump".to_string();
        }
        if r.floaty >= 0.3 {
            return "floater".to_string();
        }
        if ["hammer", "blade", "scoober", "upside_down_backhand"].contains(&r.kind.as_str()) {
            return "hammer".to_string();
        }
        if r.kind.contains("forehand") {
            return "forehand".to_string();
        }
        if r.kind.contains("backhand") {
            return "backhand".to_string();
        }
        let side = match crate::throw_solver::kinds(&r.kind) {
            Some(k) => k[4],
            None => 0.0,
        };
        (if side > 0.0 { "forehand" } else { "backhand" }).to_string()
    }

    pub fn human_marking_(&mut self) -> bool {
        let m = self.marker_();
        match (m, self.holder) {
            (Some(mm), Some(h)) => Some(mm) == self.human && self.pl[mm].pos.distance_to(self.pl[h].pos) < COUNT_RANGE,
            _ => false,
        }
    }

    pub fn guess_bites_(&mut self) {
        if self.mark_guess == "" || self.d_human() < 0 || !self.human_marking_() {
            return;
        }
        self.mark_guess = String::new();
        self.guess_lock = GUESS_LOCK;
        self.guess_last = "clawing".to_string();
        let n = self.pl[self.human.unwrap()].number;
        self.say(&format!("#{} bites on the fake, clawing the air", n));
    }

    pub fn guess_blocks_(
        &mut self,
        r: Shared<Release>,
        who: Option<PId>,
        o_class: &str,
        marking: bool,
        blockable: bool,
        straight: bool,
    ) -> bool {
        if self.mark_guess == "" || self.d_human() < 0 {
            return false;
        }
        let g = self.mark_guess.clone();
        self.mark_guess = String::new();
        let hn = self.pl[self.human.unwrap()].number;
        if !marking {
            self.guess_last = String::new();
            return false;
        }
        if g != o_class {
            self.guess_last = "wrong".to_string();
            self.say(&format!("#{} read the {}: wrong", hn, g));
            return false;
        }
        if !blockable {
            self.guess_last = "with the force".to_string();
            self.say(&format!("#{} read the {}, but it goes with the force", hn, g));
            return false;
        }
        if straight && r.borrow().inside_out && self.rng.randf() < STRAIGHT_OI_PAST {
            self.guess_last = "past".to_string();
            self.say(&format!("#{} read the {}, but it bends round her", hn, g));
            return false;
        }
        let shaped = {
            let rb = r.borrow();
            rb.bounce > 0.0 || rb.high > 0.0 || rb.touch || rb.kind.starts_with("high_") || rb.kind.starts_with("low_")
        };
        if shaped && self.rng.randf() < GUESS_PAST {
            self.guess_last = "past".to_string();
            self.say(&format!("#{} read the {}, but it gets past", hn, g));
            return false;
        }
        let pose = self.mark_pose_now();
        let cls = Match::mark_class(r.clone());
        let reach = minf(1.0, get(get(POSE_HAND, pose.as_str()).unwrap(), cls.as_str()).unwrap());
        if self.rng.randf() >= reach {
            self.guess_last = "past".to_string();
            self.say(&format!(
                "#{} read the {}, but {}",
                hn,
                g,
                if reach <= 0.0 { "it goes over her shoulder" } else { "it gets by her" }
            ));
            return false;
        }
        let foot = {
            let rb = r.borrow();
            rb.kind.starts_with("low_") || rb.bounce > 0.0
        };
        self.guess_last = (if foot { "foot" } else { "hand" }).to_string();
        let blocks = self.stats.at("blocks").i() + 1;
        self.stats.set("blocks", blocks);
        let off_name = self.names[ix(1 - self.offence, 2)].clone();
        self.say(&format!("{} #{} read the {}: a {} block", off_name, hn, g, self.guess_last));
        let human = self.human;
        self.highlight_(&format!("Read it: a {} block", self.guess_last), human, HL_HAND);
        self.pstat_(human, "blocks");
        self.blocked_(who);
        let w = who.unwrap();
        let spot = Vec3::new(self.pl[w].pos.x as f64, 0.0, self.pl[w].pos.z as f64) + self.mark_side();
        let why = format!("{} block", self.guess_last);
        self.turnover_(spot, &why, None);
        true
    }

    pub fn blocked_(&mut self, who: Option<PId>) {
        if let Some(w) = who {
            if let Some(i) = &self.pl[w].inner {
                i.borrow_mut().blocked();
            }
        }
    }

    pub fn choose_mark(&mut self, a: Option<PId>) {
        let me = self.human;
        let (Some(m), Some(aa)) = (me, a) else { return };
        if self.pl[aa].team == self.pl[m].team || a == self.pl[m].mark {
            return;
        }
        let old = self.pl[m].mark;
        let team = self.teams[ix(self.pl[m].team, 2)].clone();
        for q in team {
            if q != m && !self.pl[q].benched && self.pl[q].mark == a {
                self.pl[q].mark = old;
                self.def_role_(Some(q));
            }
        }
        self.pl[m].mark = a;
        self.def_role_(Some(m));
        self.say(&format!("#{} marks #{}", self.pl[m].number, self.pl[aa].number));
    }

    pub fn def_role_(&mut self, q: Option<PId>) {
        let q = q.unwrap();
        if self.phase != Phase::HOLD || self.pl[q].team == self.offence {
            return;
        }
        if crate::fixes::guard_no_mark() && self.pl[q].mark.is_none() && self.defence[ix(self.pl[q].team, 2)] == "zone" {
            return;
        }
        if self.is_h_(Some(q)) || self.defence[ix(self.pl[q].team, 2)] != "zone" {
            self.pl[q].role = (if self.pl[q].mark == self.holder { "mark" } else { "guard" }).to_string();
        }
        if self.pl[q].role == "mark" && self.pl[q].mark != self.holder {
            self.pl[q].role = "guard".to_string();
        }
    }

    pub fn call_switch(&mut self, t: i64) {
        let Some(me) = self.human else { return };
        if self.pl[me].team != t {
            return;
        }
        let mut mate: Option<PId> = None;
        let team = self.teams[ix(t, 2)].clone();
        for &q in &team {
            if q != me
                && !self.pl[q].benched
                && self.pl[q].mark.is_some()
                && (mate.is_none()
                    || self.pl[q].pos.distance_to(self.pl[me].pos)
                        < self.pl[mate.unwrap()].pos.distance_to(self.pl[me].pos))
            {
                mate = Some(q);
            }
        }
        if let Some(mt) = mate {
            let m = self.pl[me].mark;
            self.pl[me].mark = self.pl[mt].mark;
            self.pl[mt].mark = m;
            self.def_role_(Some(me));
            self.def_role_(Some(mt));
            let n = match self.pl[me].mark {
                Some(k) => self.pl[k].number,
                None => 0,
            };
            self.say(&format!("Switch! #{} takes #{}", self.pl[me].number, n));
            return;
        }
        let others = self.teams[ix(1 - t, 2)].clone();
        for a in others {
            if !self.pl[a].benched && Some(a) != self.pl[me].mark {
                self.choose_mark(Some(a));
                self.say("Switch!");
                return;
            }
        }
    }

    pub fn call_strike(&mut self, t: i64) {
        self.strike_left.set(t, STRIKE_TIME);
        let n = self.names[ix(t, 2)].clone();
        self.say(&format!("{}: Strike!", n));
    }

    pub fn call_no_break(&mut self, t: i64) {
        let v = !self.no_break.at(t).b();
        self.no_break.set(t, v);
        let n = self.names[ix(t, 2)].clone();
        self.say(&if v { format!("{}: No break!", n) } else { format!("{}: the break is back on", n) });
    }

    pub fn call_pick(&mut self, t: i64) -> bool {
        let Some(me) = self.human else { return false };
        if self.pl[me].team != t || self.offence == t {
            return false;
        }
        let mut blocker = false;
        for tt in 0..2usize {
            for &q in &self.teams[tt] {
                if q != me
                    && Some(q) != self.pl[me].mark
                    && !self.pl[q].benched
                    && self.pl[q].pos.distance_to(self.pl[me].pos) < PICK_NEAR
                {
                    blocker = true;
                }
            }
        }
        if !blocker {
            self.say(&format!("No pick: nobody in #{}'s way", self.pl[me].number));
            return false;
        }
        if self.phase == Phase::HOLD {
            self.pick_left = PICK_STOP;
            self.say(&format!("Pick! Play stops; #{} catches up", self.pl[me].number));
            self.pick_stop_(me, false);
        } else {
            self.pick_pending = true;
            self.say("Pick! Play stops at the catch");
            self.pick_stop_(me, true);
        }
        true
    }

    pub fn call_deep(&mut self, t: i64) {
        let Some(h) = self.human else { return };
        if self.pl[h].team != t {
            return;
        }
        let nv: Var = if self.deep_by.at(t).eq_gd(&Var::from(self.human)) { Var::Nil } else { Var::from(self.human) };
        self.deep_by.set(t, nv);
        let n = self.pl[h].number;
        let set = !self.deep_by.at(t).is_nil();
        self.say(&if set { format!("#{}: I've got deep!", n) } else { format!("#{} back on her mark", n) });
        if set {
            self.shout_(self.human, "I've got deep!");
        }
    }

    pub fn shout_(&mut self, by: Option<PId>, text: &str) {
        self.shout = dict! {"text" => text, "by" => by, "t" => self.clock};
        self.say(&format!("#{}: {}", self.pl[by.unwrap()].number, text));
    }

    pub fn shout_once_(&mut self, by: Option<PId>, text: &str, team: bool) {
        let b = by.unwrap();
        let k = format!("{}#{}", text, if team { format!("t{}", self.pl[b].team) } else { b.to_string() });
        if self.shouted.has(k.as_str()) {
            return;
        }
        self.shouted.set(k.as_str(), true);
        self.shout_(by, text);
    }

    pub fn shout_shown(&self) -> Dict {
        if self.shout.is_empty() || self.clock - self.shout.at("t").f() > SHOUT_SHOW {
            return Dict::new();
        }
        self.shout.clone()
    }

    pub fn call_poach(&mut self, t: i64) {
        let v = !self.poach.at(t).b();
        self.poach.set(t, v);
        let n = self.names[ix(t, 2)].clone();
        self.say(&if v { format!("{}: Poach!", n) } else { format!("{}: back on your marks", n) });
    }

    pub fn ai_poach_(&mut self) {
        for t in 0..2i64 {
            if t == self.human_team || t == self.human_team2 || self.defence[t as usize] != "person" {
                continue;
            }
            let v = if self.pickup && self.practice == "" {
                is_str(&self.pickup_d.at(t), "poach")
            } else {
                self.poach_rng.randf() < POACH_AI_SHARE
            };
            self.poach.set(t, v);
        }
    }

    pub fn call_no_deep(&mut self, t: i64) {
        let v = !self.no_deep.at(t).b();
        self.no_deep.set(t, v);
        let n = self.names[ix(t, 2)].clone();
        self.say(&if v { format!("{}: No deep!", n) } else { format!("{}: the deep is back on", n) });
    }

    pub fn calls_over_(&mut self) {
        self.shouted = Dict::new();
        self.poach = arr![false, false];
        self.no_deep = arr![false, false];
        self.no_break = arr![false, false];
        self.deep_by = arr![Var::Nil, Var::Nil];
        self.strike_left = arr![0.0, 0.0];
        self.ai_poach_();
        self.pick_left = 0.0;
        self.pick_pending = false;
        self.mark_pose = arr!["", ""];
        self.help_call = Dict::new();
    }

    pub fn pulling_team(&self) -> i64 {
        1 - self.offence
    }
}

fn holder_key(p: PId) -> crate::var::Key {
    crate::var::Key::P(p)
}
