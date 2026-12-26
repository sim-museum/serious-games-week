// SPDX-License-Identifier: MPL-2.0

use bevy::prelude::Vec2;
use vu_sim::match_::Match;
use vu_sim::moment;
use vu_sim::var::{Dict, Var};

#[derive(Clone, Debug, Default)]
pub struct Opt {
    pub number: i64,
    pub kind: String,
    pub gain: i64,
    pub sep: f64,
    pub brk: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Mv {
    pub number: i64,
    pub text: String,
    pub value: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Pl {
    pub team: i64,
    pub number: i64,
    pub x: f32,
    pub z: f32,
    pub holder: bool,
    pub role: String,
    pub gaze: Vec2,
    pub sees: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Info {
    pub team: i64,
    pub on_offence: bool,
    pub score: [i64; 2],
    pub names: [String; 2],
    pub stall: i64,
    pub defence: String,
    pub force: String,
    pub play: String,
    pub dir: f32,
    pub players: Vec<Pl>,
    pub options: Vec<Opt>,
    pub holder_team: i64,
    pub holder_at: Option<Vec2>,
    pub to_goal: Option<f64>,
    pub sideline: f64,
    pub wind: String,
    pub moves: Vec<Mv>,
    pub ideas: Vec<(String, String)>,
    pub drills: Vec<(String, String)>,
}

#[derive(Default)]
pub struct Analysis {
    pub info: Info,
    pub selected: usize,
    pub pick: usize,
    pub ai: Option<super::ai::Panel>,
}

const GOOD: f64 = 0.6;

fn s(d: &Dict, k: &str) -> String {
    match d.get(k, "") {
        Var::Str(x) => x.to_string(),
        _ => String::new(),
    }
}

pub fn read(m: &mut Match, t: i64) -> Info {
    let d = moment::read(m, t);
    let sc = d.at("score").arr();
    let nm = d.at("names").arr();
    let mut i = Info {
        team: t,
        on_offence: d.at("on_offence").b(),
        score: [sc.at(0).i(), sc.at(1).i()],
        names: [nm.at(0).s().to_string(), nm.at(1).s().to_string()],
        stall: d.at("stall").i(),
        defence: s(&d, "defence"),
        force: s(&d, "force"),
        play: s(&d, "play"),
        dir: d.at("dir").f() as f32,
        holder_team: d.get("holder_team", -1i64).i(),
        wind: s(&d, "wind"),
        sideline: d.get("sideline", 0.0f64).f(),
        ..Default::default()
    };
    if d.has("to_goal") {
        i.to_goal = Some(d.at("to_goal").f());
    }
    if let Var::V2(v) = d.get("holder_at", Var::Nil) {
        i.holder_at = Some(Vec2::new(v.x as f32, v.y as f32));
    }
    for p in d.at("players").arr().items_v() {
        let a = p.arr();
        i.players.push(Pl {
            team: a.at(0).i(), number: a.at(1).i(), x: a.at(2).f() as f32, z: a.at(3).f() as f32, holder: a.at(4).b(),
            role: a.at(5).s().to_string(), gaze: Vec2::new(a.at(6).f() as f32, a.at(7).f() as f32), sees: a.at(8).b(),
        });
    }
    for o in d.at("options").arr().items_v() {
        let o = o.dict();
        i.options.push(Opt { number: o.at("number").i(), kind: s(&o, "kind"), gain: o.at("gain").f() as i64, sep: o.at("sep").f(), brk: o.at("brk").b() });
    }
    for o in d.at("moves").arr().items_v() {
        let o = o.dict();
        i.moves.push(Mv { number: o.at("number").i(), text: s(&o, "text"), value: o.at("value").f() });
    }
    for o in d.at("ideas").arr().items_v() {
        let a = o.arr();
        i.ideas.push((a.at(0).s().to_string(), a.at(1).s().to_string()));
    }
    for o in d.at("drills").arr().items_v() {
        let a = o.arr();
        i.drills.push((a.at(0).s().to_string(), a.at(1).s().to_string()));
    }
    i
}

trait ItemsV {
    fn items_v(&self) -> Vec<Var>;
}
impl ItemsV for vu_sim::var::Arr {
    fn items_v(&self) -> Vec<Var> {
        self.0.borrow().clone()
    }
}

impl Analysis {
    pub fn open(m: &mut Match, t: i64) -> Analysis {
        Analysis { info: read(m, t), selected: 0, pick: 0, ai: None }
    }

    pub fn refresh(&mut self, m: &mut Match) {
        let num = self.picked_number();
        self.info = read(m, self.info.team);
        self.pick = self.info.moves.iter().position(|mv| mv.number == num).unwrap_or(0);
    }

    pub fn good(&self) -> Vec<&Mv> {
        let Some(top) = self.info.moves.first() else { return vec![] };
        self.info.moves.iter().enumerate().filter(|(i, m)| *i == 0 || m.value >= top.value * GOOD).map(|(_, m)| m).collect()
    }

    pub fn cycle(&mut self, step: i64) {
        let n = self.good().len() as i64;
        if n > 0 {
            self.pick = (self.pick as i64 + step + n).rem_euclid(n) as usize;
        }
    }

    pub fn picked_number(&self) -> i64 {
        self.good().get(self.pick).map_or(-1, |m| m.number)
    }

    pub fn mv(&mut self, step: i64) {
        let n = self.info.drills.len() as i64;
        if n > 0 {
            self.selected = (self.selected as i64 + step + n).rem_euclid(n) as usize;
        }
    }

    pub fn chosen(&self) -> String {
        self.info.drills.get(self.selected).map(|d| d.0.clone()).unwrap_or_default()
    }
}
