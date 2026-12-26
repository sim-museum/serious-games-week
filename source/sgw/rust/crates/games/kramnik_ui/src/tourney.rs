// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;
use std::sync::atomic::Ordering;

use kramnik::personalities::Personality;
use kramnik::pyrandom::PyRandom;
use kramnik::tournament::{Format, Tournament};
use serde_json::{Map, Value, json};

use crate::play::{self, player_name};
use crate::App;

pub const SERIES: [(&str, &str, &str, i64, i64, i32, i32, usize); 5] = [
    ("club", "Club Swiss", "swiss", 7, 5, 1000, 1500, 1),
    ("county", "County Championship", "rr", 5, 5, 1300, 1800, 1),
    ("regional", "Regional Open", "swiss", 9, 7, 1600, 2100, 1),
    ("national", "National Masters", "rr", 7, 5, 1900, 2400, 3),
    ("elite", "Elite Invitational", "rr2", 5, 5, 2200, 3000, 3),
];

pub const KINDS: [(&str, &str); 3] = [("Round robin", "rr"), ("Double round robin", "rr2"), ("Swiss", "swiss")];

pub fn series_open(passed: &[String]) -> Vec<&'static str> {
    SERIES
        .iter()
        .enumerate()
        .filter(|(i, _)| *i == 0 || passed.iter().any(|p| p == SERIES[*i - 1].0))
        .map(|(_, e)| e.0)
        .collect()
}

#[derive(Clone, Debug)]
pub struct NewTourney {
    pub event: usize,
    pub kind: usize,
    pub size: i32,
    pub rounds: i32,
    pub lo: i32,
    pub hi: i32,
    pub tc: usize,
    pub rated: bool,
    pub kansas: bool,
}

impl NewTourney {
    pub fn new(my_rating: i32) -> NewTourney {
        NewTourney { event: 0, kind: 0, size: 5, rounds: 5, lo: (my_rating - 200).max(0), hi: my_rating + 200, tc: 1, rated: false, kansas: false }
    }

    pub fn fill(&mut self) {
        if self.event == 0 {
            return;
        }
        let e = SERIES[self.event - 1];
        self.kind = KINDS.iter().position(|k| k.1 == e.2).unwrap_or(0);
        self.size = e.3 as i32;
        self.rounds = e.4 as i32;
        self.lo = e.5;
        self.hi = e.6;
        self.tc = e.7;
        self.rated = true;
        self.kansas = false;
    }
}

pub struct Tourney {
    pub t: Tournament,
    pub extra: Map<String, Value>,
    pub quick_running: bool,
}

pub fn pick_field(people: &[Personality], n: usize, mut lo: i32, mut hi: i32, seed: Option<u128>) -> Vec<Personality> {
    let pool_of = |lo: i32, hi: i32| -> Vec<Personality> { people.iter().filter(|p| (lo..=hi).contains(&p.rating)).cloned().collect() };
    let mut pool = pool_of(lo, hi);
    while pool.len() < n && (lo > 0 || hi < 3300) {
        lo = (lo - 100).max(0);
        hi += 100;
        pool = pool_of(lo, hi);
    }
    let mut rnd = PyRandom::new(seed.unwrap_or_else(|| {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(1)
    }));
    let mut v = rnd.sample(&pool, n.min(pool.len()));
    v.sort_by_key(|p| -p.rating);
    v
}

fn score_text(s: f64) -> &'static str {
    if s == 1.0 { "1–0" } else if s == 0.5 { "½–½" } else { "0–1" }
}

impl App {
    fn data_dir(&self) -> PathBuf {
        self.profile_path.parent().map(|p| p.to_path_buf()).unwrap_or_default()
    }

    pub fn tournament_path(&self) -> PathBuf {
        self.data_dir().join("tournament.json")
    }

    pub fn series_path(&self) -> PathBuf {
        self.data_dir().join("series.json")
    }

    pub fn series_passed(&self) -> Vec<String> {
        std::fs::read_to_string(self.series_path())
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .and_then(|v| v["passed"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()))
            .unwrap_or_default()
    }

    pub fn series_place(t: &Tournament) -> (usize, bool) {
        let me = t.human.clone().unwrap_or_default();
        let place = t.standings().iter().position(|(p, _, _)| *p == me).map_or(t.players.len(), |i| i + 1);
        (place, place <= t.players.len() / 2)
    }

    pub fn series_record(&self, t: &Tournament, key: &str) -> (usize, bool, Option<&'static str>) {
        let (place, ok) = App::series_place(t);
        let mut passed = self.series_passed();
        let mut opened = None;
        if ok && !passed.iter().any(|p| p == key) {
            passed.push(key.into());
            let i = SERIES.iter().position(|e| e.0 == key).unwrap_or(0);
            opened = SERIES.get(i + 1).map(|e| e.1);
            passed.sort_by_key(|p| SERIES.iter().position(|e| e.0 == p).unwrap_or(0));
            let _ = std::fs::create_dir_all(self.data_dir());
            let _ = std::fs::write(self.series_path(), json!({"passed": passed}).to_string());
        }
        (place, ok, opened)
    }

    pub fn my_rating(&self) -> i32 {
        self.profile.as_ref().map_or(1400, |p| p.rating as i32)
    }

    pub fn open_new_tournament(&mut self) {
        if self.people.is_empty() {
            return;
        }
        self.ntour = NewTourney::new(self.my_rating());
        self.dialog = 7;
    }

    pub fn start_tournament(&mut self, n: &NewTourney, seed: Option<u128>) {
        let me = player_name();
        let people: Vec<Personality> = if n.kansas && crate::play::show_kinds() {
            self.field_people.iter().filter(|p| p.kansas > 0).cloned().collect()
        } else {
            self.field_people.clone()
        };
        let field = pick_field(&people, (n.size as usize).min(people.len()), n.lo, n.hi, seed);
        let mut players = vec![(me.clone(), self.my_rating() as i64)];
        players.extend(field.iter().map(|p| (p.name.clone(), p.rating as i64)));
        let key = KINDS[n.kind].1;
        let mut t = Tournament::new(
            &players,
            if key == "swiss" { Format::Swiss } else { Format::Rr },
            Some(n.rounds as usize),
            key == "rr2",
            n.rated,
            seed,
            Some(me),
        );
        t.pair_next();
        let mut extra = Map::new();
        extra.insert("tc".into(), json!(n.tc));
        if n.event > 0 {
            extra.insert("event".into(), json!(SERIES[n.event - 1].0));
        }
        self.tourney = Some(Tourney { t, extra, quick_running: false });
        self.dialog = 0;
        self.tourney_open = true;
        self.tourney_save();
    }

    pub fn tourney_save(&self) {
        let Some(t) = &self.tourney else { return };
        let _ = std::fs::create_dir_all(self.data_dir());
        let p = self.tournament_path();
        let tmp = p.with_extension("json.tmp");
        if std::fs::write(&tmp, t.t.to_dict(Some(Value::Object(t.extra.clone()))).to_string()).is_ok() {
            let _ = std::fs::rename(&tmp, &p);
        }
    }

    pub fn tournament_resume(&mut self) -> bool {
        let Some(v) = std::fs::read_to_string(self.tournament_path()).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()) else {
            self.note = "No saved tournament.".into();
            return false;
        };
        if v["players"].as_array().is_none() || v["rounds"].as_array().is_none() || v["results"].as_array().is_none() {
            self.note = "No saved tournament.".into();
            return false;
        }
        let (t, extra) = Tournament::from_dict(&v);
        self.tourney = Some(Tourney { t, extra: extra.as_object().cloned().unwrap_or_default(), quick_running: false });
        self.tourney_open = true;
        self.after_result();
        true
    }

    pub fn my_game(&self) -> Option<(String, String)> {
        let t = &self.tourney.as_ref()?.t;
        let me = t.human.clone()?;
        t.pending(None).into_iter().find(|(w, b)| *w == me || b.as_deref() == Some(me.as_str())).map(|(w, b)| (w, b.unwrap_or_default()))
    }

    pub fn tourney_play_mine(&mut self) {
        if self.net.is_some() {
            self.note = "Leave the network game (Players menu) before playing a tournament game.".into();
            return;
        }
        let Some((w, b)) = self.my_game() else { return };
        let Some(tr) = &self.tourney else { return };
        let me = tr.t.human.clone().unwrap_or_default();
        let opp = if w == me { b.clone() } else { w.clone() };
        let tc = tr.extra.get("tc").and_then(Value::as_u64).unwrap_or(1) as usize;
        let rated = tr.t.rated;
        if !self.set_opponent(&opp) {
            if let Some(p) = self.field_people.iter().find(|p| p.name == opp).cloned() {
                self.people.push(p);
                self.people.sort_by_key(|p| p.rating);
                self.set_opponent(&opp);
            }
        }
        self.mode_sel = 0;
        self.side_sel = if w == me { 0 } else { 1 };
        self.preset = tc.min(crate::clock::HANDICAP);
        self.rated_box = rated;
        self.new_game();
        self.tourney_game = Some((w, b));
    }

    pub fn tourney_game_over(&mut self, g: (String, String), score_for_white: f64) {
        let pending = self.tourney.as_ref().is_some_and(|t| t.t.pending(None).iter().any(|(w, b)| *w == g.0 && b.as_deref() == Some(g.1.as_str())));
        if pending {
            self.tourney_record(&g.0, &g.1, score_for_white);
        }
    }

    pub fn tourney_record(&mut self, w: &str, b: &str, score: f64) {
        if let Some(t) = self.tourney.as_mut() {
            let r = t.t.rounds.len().saturating_sub(1);
            t.t.record(r, w, Some(b), score);
        }
        self.tourney_save();
        self.after_result();
    }

    pub fn tourney_quick(&mut self) {
        let Some(tr) = &self.tourney else { return };
        if tr.quick_running {
            return;
        }
        let me = tr.t.human.clone().unwrap_or_default();
        let find = |n: &str| self.field_people.iter().chain(self.people.iter()).find(|p| p.name == n).cloned();
        let games: Vec<(Personality, Personality)> = tr
            .t
            .pending(None)
            .into_iter()
            .filter(|(w, b)| *w != me && b.as_deref() != Some(me.as_str()))
            .filter_map(|(w, b)| Some((find(&w)?, find(&b?)?)))
            .collect();
        if games.is_empty() {
            return;
        }
        if let Some(t) = self.tourney.as_mut() {
            t.quick_running = true;
        }
        let token = self.token.load(Ordering::SeqCst);
        play::spawn_quick(games, self.env.clone(), self.tx.clone(), self.wake.clone(), self.token.clone(), token);
    }

    pub fn quick_result(&mut self, w: &str, b: &str, score: f64) {
        self.tourney_record(w, b, score);
    }

    pub fn quick_done(&mut self) {
        if let Some(t) = self.tourney.as_mut() {
            t.quick_running = false;
        }
    }

    pub fn tourney_next_round(&mut self) {
        let Some(tr) = self.tourney.as_mut() else { return };
        if tr.t.pending(None).is_empty() && tr.t.rounds.len() < tr.t.n_rounds {
            tr.t.pair_next();
            self.tourney_save();
        }
    }

    pub fn tourney_title(&self) -> (String, String) {
        let Some(tr) = &self.tourney else { return (String::new(), String::new()) };
        let t = &tr.t;
        let r = t.rounds.len();
        let mut kind = match (t.kind, t.double) {
            (Format::Rr, true) => "Double round robin".to_string(),
            (Format::Rr, false) => "Round robin".to_string(),
            (Format::Swiss, _) => "Swiss".to_string(),
        };
        let mut state = if t.finished() { "finished".to_string() } else { format!("round {r} of {}", t.n_rounds) };
        let event = tr.extra.get("event").and_then(Value::as_str).map(String::from);
        let finished = t.finished();
        if let Some(ev) = &event {
            let name = SERIES.iter().find(|e| e.0 == ev).map_or("", |e| e.1);
            kind = format!("{name}, {}", kind.to_lowercase());
            if finished {
                state += &self.series_result();
            }
        }
        let t = &self.tourney.as_ref().unwrap().t;
        (kind, format!(", {} players{} — {state}", t.players.len(), if t.rated { ", rated" } else { "" }))
    }

    fn after_result(&mut self) {
        let Some(tr) = &self.tourney else { return };
        let Some(ev) = tr.extra.get("event").and_then(Value::as_str).map(String::from) else { return };
        if !tr.t.finished() || tr.extra.contains_key("series") {
            return;
        }
        let (place, ok, opened) = self.series_record(&tr.t, &ev);
        if let Some(tr) = self.tourney.as_mut() {
            tr.extra.insert("series".into(), json!([place, ok, opened]));
        }
        self.tourney_save();
    }

    fn series_result(&self) -> String {
        let tr = self.tourney.as_ref().unwrap();
        let Some(s) = tr.extra.get("series") else { return String::new() };
        let (place, ok, opened) = (s[0].as_u64().unwrap_or(0), s[1].as_bool().unwrap_or(false), s[2].as_str().map(String::from));
        let n = tr.t.players.len();
        let txt = format!(", you placed {place} of {n}");
        match opened {
            Some(o) => format!("{txt}. The {o} is now open."),
            None => txt + &if ok { " (top half).".to_string() } else { format!(". Finish in the top {} to go on.", n / 2) },
        }
    }

    pub fn tourney_games(&self) -> Vec<[String; 3]> {
        let Some(tr) = &self.tourney else { return vec![] };
        let t = &tr.t;
        let Some(pairs) = t.rounds.last() else { return vec![] };
        let r = t.rounds.len() - 1;
        pairs
            .iter()
            .map(|(w, b)| {
                let res = t.results.get(&(r, w.clone(), b.clone()));
                let txt = if b.is_none() { "bye".to_string() } else { res.map_or("—".to_string(), |s| score_text(*s).to_string()) };
                [w.clone(), b.clone().unwrap_or_default(), txt]
            })
            .collect()
    }

    pub fn tourney_standings(&self) -> (Vec<String>, Vec<(Vec<String>, bool)>) {
        let Some(tr) = &self.tourney else { return (vec![], vec![]) };
        let t = &tr.t;
        let st = t.standings();
        let names: Vec<String> = st.iter().map(|s| s.0.clone()).collect();
        let cross = t.crosstable();
        let mut cols: Vec<String> = ["Player", "Rating", "Points", "Tie-break"].iter().map(|s| s.to_string()).collect();
        cols.extend((1..=names.len()).map(|i| i.to_string()));
        let g = |x: f64| if x.fract() == 0.0 { format!("{}", x as i64) } else { format!("{x}") };
        let rows = st
            .iter()
            .enumerate()
            .map(|(i, (p, pts, tb))| {
                let mut cells = vec![format!("{}. {p}", i + 1), t.rating[p].to_string(), g(*pts), g(*tb)];
                for o in &names {
                    cells.push(if o == p {
                        "×".into()
                    } else {
                        match cross[p].get(o) {
                            None => String::new(),
                            Some(v) => v.iter().map(|x| if *x == 1.0 { "1" } else if *x == 0.5 { "½" } else { "0" }).collect::<Vec<_>>().join(" "),
                        }
                    });
                }
                (cells, t.human.as_deref() == Some(p.as_str()))
            })
            .collect();
        (cols, rows)
    }

    pub fn tourney_buttons(&self) -> (bool, bool, bool, String) {
        let Some(tr) = &self.tourney else { return (false, false, false, String::new()) };
        let t = &tr.t;
        let me = t.human.clone().unwrap_or_default();
        let others = t.pending(None).iter().filter(|(w, b)| *w != me && b.as_deref() != Some(me.as_str())).count();
        (
            self.my_game().is_some(),
            others > 0 && !tr.quick_running,
            t.pending(None).is_empty() && t.rounds.len() < t.n_rounds,
            if tr.quick_running { format!("Playing {others} game{}…", if others > 1 { "s" } else { "" }) } else { "Quick results".into() },
        )
    }
}
