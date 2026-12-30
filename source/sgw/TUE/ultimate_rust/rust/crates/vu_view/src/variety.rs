// SPDX-License-Identifier: MPL-2.0

use crate::canvas::{Align, Canvas};
use bevy::prelude::*;
use vu_sim::match_::{Match, Phase};
use vu_sim::throw_bundle as tb;
use vu_sim::var::Dict;

pub const NAME: &str = "Variety throw challenge";
pub const TITLE: &str = "VARIETY THROW CHALLENGE";
pub const ROUND: usize = 20;
pub const HYST: f64 = 0.03;
pub const SAY_USED: &str = "Already used: choose another throw";
pub const SAY_ROUND: &str = "Round complete: all throws are available again";
pub const SAY_NONE: &str = "No unused throw reaches that target";
pub const HELP_LINE: &str = "Variety throw challenge: use a different throw each time; the list resets after 20 different throws. Many players only know one throw: this trains the others";
const SAY_TIME: f32 = 2.5;
const FLOAT_Y: f64 = 0.6;

pub const FAKES: [(&str, &str, &str, &str, &str); 8] = [
    ("fake_bh", "Fake: backhand", "A held + D-pad ◀", "X held + D-pad ◀", "Shift + ←"),
    ("fake_fh", "Fake: forehand", "A held + D-pad ▶", "X held + D-pad ▶", "Shift + →"),
    ("fake_hammer", "Fake: hammer", "A held + D-pad ▲", "X held + D-pad ▲", "Shift + ↑"),
    ("fake_dump", "Fake: dump", "A held + D-pad ▼", "X held + D-pad ▼", "Shift + ↓"),
    ("lowfake_bh", "Low fake: backhand", "A + X held + D-pad ◀", "X + LB held + D-pad ◀", "2, then Shift + ←"),
    ("lowfake_fh", "Low fake: forehand", "A + X held + D-pad ▶", "X + LB held + D-pad ▶", "2, then Shift + →"),
    ("fake_pivot", "Pivot fake", "A alone (a tap)", "X alone (a tap)", "number pad 5"),
    ("lowfake_pivot", "Low pivot fake", "X held, A tapped", "LB held, X tapped", "2, then 5"),
];

pub const KEY_ONLY: [(&str, &str, &str); 8] = [
    ("k_high_bh", "High backhand, shoulder", "H on, then 1"),
    ("k_high_fh", "High forehand, shoulder", "H on, then 2"),
    ("k_io_bh", "Backhand bent back", "Shift + 1"),
    ("k_io_fh", "Forehand bent back", "Shift + 2"),
    ("k_blade", "Blade", "4"),
    ("k_scoober", "Scoober", "5"),
    ("k_push", "Push pass", "6"),
    ("k_lefty", "Lefty forehand", "8"),
];

fn short(id: &str) -> Option<&'static str> {
    Some(match id {
        "bh" => "Backhand",
        "bh_more" => "Backhand, fast",
        "bh_lt" => "Backhand, touch",
        "bh_high" => "Backhand, high release",
        "bh_low" => "Backhand, low release",
        "bh_hyzer" => "Backhand inside-out",
        "bh_anhyzer" => "Backhand outside-in",
        "bh_hyzer_hook" => "Backhand inside-out, hook",
        "bh_anhyzer_hook" => "Backhand outside-in, hook",
        "bh_hyzer_bounce" => "Backhand inside-out, bounce",
        "bh_anhyzer_bounce" => "Backhand outside-in, bounce",
        "fh" => "Forehand",
        "fh_more" => "Forehand, fast",
        "fh_lt" => "Forehand, touch",
        "fh_high" => "Forehand, high release",
        "fh_low" => "Forehand, low release",
        "fh_hyzer" => "Forehand inside-out",
        "fh_anhyzer" => "Forehand outside-in",
        "fh_hyzer_hook" => "Forehand inside-out, hook",
        "fh_anhyzer_hook" => "Forehand outside-in, hook",
        "fh_hyzer_bounce" => "Forehand inside-out, bounce",
        "fh_anhyzer_bounce" => "Forehand outside-in, bounce",
        "hammer" => "Hammer",
        "hammer_lt" => "Hammer, arced",
        "hammer_lb" => "Hammer short of vertical",
        "hammer_rb" => "Hammer past vertical",
        "udbh" => "Upside-down backhand",
        "floater" => "Floater",
        _ => return None,
    })
}

pub fn bin_of(v: f64) -> usize {
    ((v * tb::SLICES as f64) as i64).clamp(0, tb::SLICES - 1) as usize
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bin {
    pub b: usize,
    pub v: f64,
}

impl Bin {
    pub fn feel(&mut self, v: f64) {
        let raw = bin_of(v);
        if raw != self.b {
            let lo = self.b as f64 / tb::SLICES as f64;
            let hi = lo + 1.0 / tb::SLICES as f64;
            if v >= hi + HYST || v < lo - HYST {
                self.b = raw;
            }
        }
        self.v = v;
    }
}

pub fn entry_id(row: &str, bin: Option<usize>) -> String {
    match bin {
        Some(b) => format!("{row}@{b}"),
        None => row.to_string(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub row: String,
    pub bin: Option<usize>,
    pub name: String,
    pub pad: String,
    pub simple: String,
    pub keys: String,
    pub fake: bool,
}

impl Entry {
    pub fn command(&self, keyboard: bool, simple: bool) -> &str {
        if keyboard {
            &self.keys
        } else if simple {
            &self.simple
        } else {
            &self.pad
        }
    }
}

fn simple_row(r: &Dict) -> bool {
    !["lb", "rb", "x", "y"].iter().any(|k| r.get(*k, false).truthy()) || &*r.at("id").s() == "floater"
}

fn simple_cmd(r: &Dict) -> String {
    if &*r.at("id").s() == "floater" {
        return "B: a dump to a target behind you (RT: more float)".into();
    }
    let arrow = match &*r.at("button").s() {
        "backhand" => "◀",
        "forehand" => "▶",
        "hammer" => "▲",
        _ => "▼",
    };
    match &*r.get("axis", "").s() {
        "lt" => format!("LT (sweep) + D-pad {arrow}"),
        "rt" => format!("RT (sweep) + D-pad {arrow}"),
        "both" => format!("LT + RT + D-pad {arrow}"),
        _ => format!("D-pad {arrow}"),
    }
}

pub fn entries_for(keyboard: bool) -> Vec<Entry> {
    let mut out = vec![];
    for r in tb::rows().items() {
        let r = r.dict();
        let id = r.at("id").s().to_string();
        if !tb::made_with(&r, "pad") || (id == "udbh" && !tb::udbh_on()) {
            continue;
        }
        let bins: Vec<Option<usize>> = if tb::is_band(&r) && !keyboard { (0..tb::SLICES as usize).map(Some).collect() } else { vec![None] };
        for bin in bins {
            out.push(Entry {
                id: entry_id(&id, bin),
                row: id.clone(),
                bin,
                name: short(&id).unwrap_or("?").to_string(),
                pad: r.at("pad").s().to_string(),
                simple: if simple_row(&r) { simple_cmd(&r) } else { String::new() },
                keys: crate::ui::ttb::key_recipe(&r),
                fake: false,
            });
        }
    }
    if keyboard {
        for (id, name, keys) in KEY_ONLY {
            out.push(Entry { id: id.into(), row: id.into(), bin: None, name: name.into(), pad: String::new(), simple: String::new(), keys: keys.into(), fake: false });
        }
    }
    for (id, name, pad, simple, keys) in FAKES {
        out.push(Entry { id: id.into(), row: id.into(), bin: None, name: name.into(), pad: pad.into(), simple: simple.into(), keys: keys.into(), fake: true });
    }
    out
}

pub fn entries() -> Vec<Entry> {
    entries_for(false)
}

pub fn makeable(simple_pad: bool) -> Vec<Entry> {
    entries().into_iter().filter(|e| !simple_pad || !e.simple.is_empty()).collect()
}

pub fn list_for(keyboard: bool, simple_pad: bool) -> Vec<Entry> {
    if keyboard { entries_for(true) } else { makeable(simple_pad) }
}

pub fn round_size(simple_pad: bool) -> usize {
    ROUND.min(makeable(simple_pad).len())
}

pub fn row_of_throw(kind: &str, o: &Dict) -> Option<String> {
    let on = |k: &str| o.get(k, false).truthy();
    let has = |k: &str| o.has(k) && o.get(k, 0.0).f() > 0.0;
    let k = match kind {
        "cloud" => return Some("floater".into()),
        "upside_down_backhand" => return Some("udbh".into()),
        "blade" => return Some("hammer_lb".into()),
        "scoober" => return Some("hammer_rb".into()),
        "high_backhand" => return Some("bh_high".into()),
        "high_forehand" => return Some("fh_high".into()),
        "low_backhand" => return Some("bh_low".into()),
        "low_forehand" => return Some("fh_low".into()),
        "hammer" => {
            return Some(if on("oi") {
                "hammer_lb"
            } else if on("io") {
                "hammer_rb"
            } else if has("arc") {
                "hammer_lt"
            } else {
                "hammer"
            }
            .into());
        }
        "backhand" => "bh",
        "forehand" => "fh",
        _ => return None,
    };
    if has("floaty") {
        return Some("floater".into());
    }
    let bent = on("oi") || on("io");
    let side = if on("oi") { "_hyzer" } else { "_anhyzer" };
    Some(if bent && has("bounce") {
        format!("{k}{side}_bounce")
    } else if on("low") {
        format!("{k}_low")
    } else if bent && has("hook") {
        format!("{k}{side}_hook")
    } else if bent {
        format!("{k}{side}")
    } else if has("high") {
        format!("{k}_high")
    } else if has("bounce") || on("touch") {
        format!("{k}_lt")
    } else if has("more") {
        format!("{k}_more")
    } else {
        k.to_string()
    })
}

pub fn s_of_throw(row: &str, kind: &str, o: &Dict) -> Option<f64> {
    let f = |k: &str| o.get(k, 0.0).f();
    let r = tb::row(row);
    if !tb::is_band(&r) {
        return Some(0.0);
    }
    let s = if row == "floater" {
        if kind == "cloud" { 1.0 } else { (f("floaty") - FLOAT_Y) / (1.0 - FLOAT_Y) }
    } else if row == "udbh" {
        f("roll")
    } else if row == "hammer_lt" {
        f("arc")
    } else if row.ends_with("_high") {
        f("high")
    } else if row.ends_with("_bounce") {
        0.12 + (f("bounce") - 0.3) / 0.7 * 0.88
    } else if row.ends_with("_hook") {
        f("hook")
    } else if row.ends_with("_lt") {
        if !o.has("bounce") {
            return None;
        }
        0.4 + (f("bounce") - 0.3) / 0.7 * 0.6
    } else {
        f("more")
    };
    Some(s.clamp(0.0, 1.0))
}

pub fn entry_of_fake(kind: Option<&str>, low: bool) -> String {
    match kind {
        Some("backhand") => if low { "lowfake_bh" } else { "fake_bh" },
        Some("forehand") => if low { "lowfake_fh" } else { "fake_fh" },
        Some("hammer") => "fake_hammer",
        Some(_) => "fake_dump",
        None => if low { "lowfake_pivot" } else { "fake_pivot" },
    }
    .into()
}

pub fn can_throw(m: &mut Match) -> bool {
    m.phase == Phase::HOLD && m.holder.is_some() && m.windup_left <= 0.0 && m.faking <= 0.0 && !m.ai_holds()
}

pub fn other_reaches(m: &mut Match, at: vu_gd::Vec3, v: &Variety, _simple_pad: bool) -> bool {
    let Some(h) = m.holder else { return false };
    let hp = m.pl[h].pos;
    let dist = vu_gd::Vec2::new(at.x as f64 - hp.x as f64, at.z as f64 - hp.z as f64).length();
    let side = m.side_throw(at);
    let saved = (vu_sim::throw_solver::st().rounds, vu_sim::throw_solver::st().iters);
    vu_sim::throw_solver::set(|s| {
        s.rounds = vu_sim::match_::consts::AI_TTB_ROUNDS[0];
        s.iters = vu_sim::match_::consts::AI_TTB_ROUNDS[1];
    });
    let mut asked: Vec<String> = vec![];
    let mut found = false;
    for e in v.list() {
        if e.fake || v.is_used(&e.id) || asked.contains(&e.row) {
            continue;
        }
        asked.push(e.row.clone());
        let r = tb::row(&e.row);
        let s = e.bin.map_or(0.0, |b| (b as f64 + 0.5) / tb::SLICES as f64);
        let ko = tb::opts_for(&r, s, &side, dist);
        if m.bundle_release(at, &ko.at(0).s(), ko.at(1).dict(), false).is_some_and(|rel| rel.borrow().reachable) {
            found = true;
            break;
        }
    }
    vu_sim::throw_solver::set(|s| {
        s.rounds = saved.0;
        s.iters = saved.1;
    });
    found
}

#[derive(Clone, Debug, Default)]
pub struct Variety {
    pub on: bool,
    pub used: Vec<String>,
    pub simple_pad: bool,
    pub keyboard: bool,
    pub bins: [Bin; 2],
    pub rounds: u32,
    pub refusals: u32,
    pub fallbacks: u32,
    pub refused: bool,
    pub say: String,
    pub say_left: f32,
    pub said: u32,
    session: Option<(String, bool, bool)>,
    clock: f64,
    goals: i64,
}

impl Variety {
    pub fn is_used(&self, id: &str) -> bool {
        self.used.iter().any(|u| u == id)
    }

    pub fn list(&self) -> Vec<Entry> {
        list_for(self.keyboard, self.simple_pad)
    }

    pub fn round(&self) -> usize {
        ROUND.min(self.list().len())
    }

    pub fn made_count(&self) -> usize {
        let list = self.list();
        self.used.iter().filter(|u| list.iter().any(|e| e.id == **u)).count()
    }

    fn tell(&mut self, s: &str) {
        self.say = s.into();
        self.say_left = SAY_TIME;
        self.said += 1;
    }

    pub fn feel(&mut self, lt: f64, rt: f64) {
        self.bins[0].feel(lt);
        self.bins[1].feel(rt);
    }

    pub fn entry_for(&self, row: &str, s: Option<f64>, lt: f64, rt: f64) -> String {
        let r = tb::row(row);
        if !tb::is_band(&r) || self.keyboard {
            return row.to_string();
        }
        let (trig, shown) = match &*r.get("axis", "").s() {
            "rt" => (rt, self.bins[1].b),
            "lt" => (lt, self.bins[0].b),
            _ => (lt.min(rt), self.bins[0].b.min(self.bins[1].b)),
        };
        let bin = match s {
            None => shown,
            Some(s) if (s - trig).abs() < 0.02 => shown,
            Some(s) => bin_of(s),
        };
        entry_id(row, Some(bin))
    }

    pub fn made(&mut self, id: &str) {
        if !self.is_used(id) {
            self.used.push(id.to_string());
        }
        if self.made_count() >= self.round() {
            self.used.clear();
            self.rounds += 1;
            self.tell(SAY_ROUND);
        }
    }

    pub fn refuse(&mut self) {
        self.refusals += 1;
        self.refused = true;
        self.tell(SAY_USED);
    }

    pub fn fallback(&mut self) {
        self.fallbacks += 1;
        self.tell(SAY_NONE);
    }

    pub fn sync(&mut self, m: &Match, dt: f32, keyboard: bool, simple_pad: bool, lt: f64, rt: f64) {
        self.keyboard = keyboard;
        self.simple_pad = simple_pad;
        self.feel(lt, rt);
        self.say_left = (self.say_left - dt).max(0.0);
        let key = (m.practice.clone(), m.pickup, m.ttb);
        let goals: i64 = m.score.iter().sum();
        if self.session.as_ref() != Some(&key) || m.clock + 1e-9 < self.clock || goals < self.goals {
            if self.session.is_some() {
                self.used.clear();
            }
            self.session = Some(key);
        }
        self.clock = m.clock;
        self.goals = goals;
    }

    pub fn prefill(&mut self, n: usize) {
        let list = self.list();
        let step = (list.len() / n.max(1)).max(1);
        for e in list.iter().step_by(step).take(n) {
            self.made(&e.id);
        }
    }
}

pub enum Gate {
    Go(Option<String>),
    Refused,
}

#[allow(clippy::too_many_arguments)]
pub fn gate_throw(v: &mut Variety, m: &mut Match, at: vu_gd::Vec3, kind: &str, opts: &Dict, look: bool, lt: f64, rt: f64, row: Option<&str>) -> Gate {
    v.refused = false;
    if !v.on || look || m.ttb {
        return Gate::Go(None);
    }
    let Some(row) = row.map(str::to_string).or_else(|| row_of_throw(kind, opts)) else { return Gate::Go(None) };
    v.feel(lt, rt);
    let id = v.entry_for(&row, s_of_throw(&row, kind, opts), lt, rt);
    if v.is_used(&id) && can_throw(m) {
        if other_reaches(m, at, v, v.simple_pad) {
            v.refuse();
            return Gate::Refused;
        }
        v.fallback();
    }
    Gate::Go(Some(id))
}

pub fn gate_fake(v: &mut Variety, m: &mut Match, kind: Option<&str>, low: bool) -> Gate {
    v.refused = false;
    if !v.on || m.ttb {
        return Gate::Go(None);
    }
    let id = entry_of_fake(kind, low);
    if v.is_used(&id) && can_throw(m) {
        v.refuse();
        return Gate::Refused;
    }
    Gate::Go(Some(id))
}

pub fn next_entries(g: &crate::pad::Gamepad, shift: bool, arrow_held: Option<&str>) -> Vec<String> {
    let simple = g.scheme == "simple";
    let faking = shift || (!simple && g.a_down) || (simple && g.fake_x.is_some());
    let low = if simple { g.fake_low } else { g.x_down };
    let held = if g.held_btn >= 0 { crate::pad::throws(g.held_btn) } else { None };
    let dirs: Vec<&str> = match held.or(arrow_held) {
        Some(d) => vec![d],
        None => vec!["backhand", "forehand", "hammer", "dump"],
    };
    let mut out = vec![];
    for d in dirs {
        let id = if faking {
            entry_of_fake(Some(d), low)
        } else {
            let (lb, rb, x, y) = if simple { (false, false, false, false) } else { (g.lb_down, g.rb_down, g.x_down, g.y_down) };
            let a = tb::classify(d, lb, rb, x, y, g.lt, g.rt);
            let row = a.at(0).s().to_string();
            if row.is_empty() {
                continue;
            }
            g.variety.entry_for(&row, Some(a.at(1).f()), g.lt, g.rt)
        };
        if !out.contains(&id) {
            out.push(id);
        }
    }
    if faking && held.or(arrow_held).is_none() {
        out.push(entry_of_fake(None, low));
    }
    out
}

const ROW: f32 = 14.0;
const COL_W: f32 = 214.0;
const BOX: f32 = 8.0;
const BOX_GAP: f32 = 2.0;
const NAME_X: f32 = 4.0 * (BOX + BOX_GAP) + 4.0;
const PAD: f32 = 8.0;
const HEAD: f32 = 50.0;
const FOOT: f32 = 20.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub row: String,
    pub name: String,
    pub ids: Vec<String>,
    pub fake: bool,
}

pub fn lines(list: &[Entry]) -> Vec<Line> {
    let mut out: Vec<Line> = vec![];
    for e in list {
        match out.last_mut() {
            Some(l) if l.row == e.row => l.ids.push(e.id.clone()),
            _ => out.push(Line { row: e.row.clone(), name: e.name.clone(), ids: vec![e.id.clone()], fake: e.fake }),
        }
    }
    out
}

pub fn columns(list: &[Entry]) -> Vec<Vec<Line>> {
    let three = list.iter().any(|e| e.row.starts_with("k_"));
    let mut c: Vec<Vec<Line>> = vec![vec![], vec![], vec![]];
    for line in lines(list) {
        let k = if three && (line.fake || line.row.starts_with("k_")) {
            2
        } else if line.fake || line.row.starts_with("fh") {
            1
        } else {
            0
        };
        c[k].push(line);
    }
    if !three {
        c.pop();
    }
    c
}

fn col_geo(list: &[Entry]) -> (f32, f32) {
    if list.iter().any(|e| e.bin.is_some()) { (COL_W, NAME_X) } else { (COL_W - NAME_X + BOX + 6.0, BOX + 6.0) }
}

pub fn panel_size(list: &[Entry]) -> Vec2 {
    let c = columns(list);
    let rows = c.iter().map(|c| c.len()).max().unwrap_or(0) as f32;
    let (w, _) = col_geo(list);
    Vec2::new(PAD * 2.0 + (w + 6.0) * c.len() as f32 - 6.0, HEAD + rows * ROW + FOOT + PAD)
}

fn gauge_text(name: &str, b: &Bin) -> String {
    let cells: String = (0..tb::SLICES as usize).map(|k| if k == b.b { '#' } else { '.' }).collect();
    format!("{name} {cells}")
}

pub fn panel_text(v: &Variety, next: &[String], keyboard: bool, simple: bool) -> Vec<String> {
    let list = v.list();
    let mut out = vec![format!("{TITLE}   made {} of {}", v.made_count(), v.round())];
    if !v.keyboard {
        out.push(format!("{}   {}", gauge_text("LT", &v.bins[0]), gauge_text("RT", &v.bins[1])));
    }
    if v.say_left > 0.0 {
        out.push(v.say.clone());
    }
    for col in columns(&list) {
        for l in col {
            let marks: String = l.ids.iter().map(|id| if v.is_used(id) { 'x' } else if next.contains(id) { '>' } else { '.' }).collect();
            out.push(format!("[{marks}] {}", l.name));
        }
    }
    out.push(foot(&list, v, next, keyboard, simple));
    out
}

fn foot(list: &[Entry], v: &Variety, next: &[String], keyboard: bool, simple: bool) -> String {
    let lit: Vec<&Entry> = list.iter().filter(|e| next.contains(&e.id)).collect();
    if lit.len() != 1 {
        return if keyboard { "Lit: what your keys held would make. Crossed out: made this round." } else { "Lit: what your buttons and triggers held would make. Crossed out: made this round." }.into();
    }
    let e = lit[0];
    let bx = e.bin.map(|b| format!("  ·  trigger box {} of 4", b + 1)).unwrap_or_default();
    if v.is_used(&e.id) {
        let free = list.iter().filter(|o| o.row == e.row && !v.is_used(&o.id)).filter_map(|o| o.bin.map(|b| (b + 1).to_string())).collect::<Vec<_>>();
        if e.bin.is_some() && !free.is_empty() {
            return format!("{}{bx}: made already; boxes {} still to make", e.name, free.join(", "));
        }
        return format!("{}{bx}: made already this round", e.name);
    }
    format!("{}{bx}: {}", e.name, e.command(keyboard, simple))
}

fn draw_gauge(cv: &mut Canvas, at: Vec2, name: &str, b: &Bin, ink: Color, gold: Color) {
    cv.fit(at + Vec2::new(0.0, 10.0), name, Align::Left, 22.0, 12, ink);
    let x0 = at.x + 22.0;
    let w = 14.0;
    for k in 0..tb::SLICES as usize {
        let p = Vec2::new(x0 + k as f32 * (w + 2.0), at.y);
        if k == b.b {
            cv.rect(p, Vec2::new(w, 11.0), gold);
        } else {
            cv.rect_outline(p, Vec2::new(w, 11.0), ink.with_alpha(0.6), 1.0);
        }
    }
    let tx = x0 + (b.v.clamp(0.0, 1.0) as f32) * (4.0 * (w + 2.0) - 2.0);
    cv.rect(Vec2::new(tx - 1.0, at.y + 12.0), Vec2::new(2.0, 3.0), ink);
}

pub fn draw_panel(cv: &mut Canvas, at: Vec2, v: &Variety, next: &[String], title: &str, keyboard: bool, simple: bool) {
    let list = v.list();
    let size = panel_size(&list);
    let ink = Color::srgb(0.95, 0.96, 1.0);
    let dim = Color::srgba(0.62, 0.64, 0.68, 0.9);
    let gold = Color::srgb(1.0, 0.86, 0.35);
    let blue = Color::srgb(0.7, 0.87, 1.0);
    cv.rect(at, size, Color::srgba(0.02, 0.04, 0.08, 0.72));
    cv.rect_outline(at, size, Color::srgba(1.0, 0.86, 0.35, 0.55), 1.5);
    let head = format!("{title}{TITLE}   made {} of {}", v.made_count(), v.round());
    cv.fit(at + Vec2::new(PAD, 17.0), &head, Align::Left, 250.0, 15, gold);
    let bw = size.x - 2.0 * PAD;
    cv.rect(at + Vec2::new(PAD, 22.0), Vec2::new(bw, 3.0), Color::srgba(1.0, 1.0, 1.0, 0.15));
    cv.rect(at + Vec2::new(PAD, 22.0), Vec2::new(bw * v.made_count() as f32 / v.round().max(1) as f32, 3.0), gold);
    if !v.keyboard {
        draw_gauge(cv, at + Vec2::new(size.x - PAD - 2.0 * 90.0, 6.0), "LT", &v.bins[0], ink, gold);
        draw_gauge(cv, at + Vec2::new(size.x - PAD - 90.0, 6.0), "RT", &v.bins[1], ink, gold);
    }
    if v.say_left > 0.0 {
        let a = (v.say_left / 0.4).clamp(0.0, 1.0);
        let col = if v.say == SAY_ROUND { Color::srgba(0.55, 1.0, 0.6, a) } else { Color::srgba(1.0, 0.55, 0.35, a) };
        cv.fit(at + Vec2::new(PAD, 40.0), &v.say, Align::Left, size.x - 2.0 * PAD, 13, col);
    }
    let (col_w, name_x) = col_geo(&list);
    for (ci, col) in columns(&list).iter().enumerate() {
        let x = at.x + PAD + ci as f32 * (col_w + 6.0);
        for (ri, l) in col.iter().enumerate() {
            let y = at.y + HEAD + (ri + 1) as f32 * ROW;
            let all_used = l.ids.iter().all(|id| v.is_used(id));
            let lit = l.ids.iter().any(|id| next.contains(id));
            if lit {
                cv.rect(Vec2::new(x - 2.0, y - ROW + 2.0), Vec2::new(col_w, ROW), Color::srgba(1.0, 0.86, 0.35, 0.2));
            }
            for (k, id) in l.ids.iter().enumerate() {
                let b = Vec2::new(x + k as f32 * (BOX + BOX_GAP), y - 10.0);
                let used = v.is_used(id);
                let here = next.contains(id);
                if used {
                    cv.rect(b, Vec2::new(BOX, BOX), dim.with_alpha(0.45));
                    let c = if here { Color::srgb(1.0, 0.35, 0.25) } else { Color::srgb(0.1, 0.1, 0.1) };
                    cv.line(b, b + Vec2::new(BOX, BOX), c, 1.5);
                    cv.line(b + Vec2::new(0.0, BOX), b + Vec2::new(BOX, 0.0), c, 1.5);
                } else if here {
                    cv.rect(b, Vec2::new(BOX, BOX), gold);
                } else {
                    cv.rect_outline(b, Vec2::new(BOX, BOX), if l.fake { blue } else { ink }, 1.2);
                }
            }
            let tcol = if all_used { dim.with_alpha(0.55) } else if lit { gold } else if l.fake { blue } else { ink };
            cv.fit(Vec2::new(x + name_x, y - 2.0), &l.name, Align::Left, col_w - name_x - 4.0, 12, tcol);
            if all_used {
                let tw = cv.text_width(&l.name, 12.0).min(col_w - name_x - 4.0);
                cv.line(Vec2::new(x + name_x - 1.0, y - 6.0), Vec2::new(x + name_x + 1.0 + tw, y - 6.0), dim.with_alpha(0.7), 1.0);
            }
        }
    }
    let f = foot(&list, v, next, keyboard, simple);
    cv.fit(at + Vec2::new(PAD, size.y - 7.0), &f, Align::Left, size.x - 2.0 * PAD, 12, dim);
}

pub fn draw(
    mut cv: ResMut<Canvas>,
    mut hud: ResMut<crate::play_hud::PlayHud>,
    sim: NonSend<crate::sim::Sim>,
    human: Option<Res<crate::input::Human>>,
    sheet: Res<crate::command_sheet::SheetState>,
    mut seen: Local<[u32; 2]>,
) {
    let Some(h) = human.as_deref() else { return };
    if !crate::netplay::not_joiner() || sheet.visible || hud.ui_full || hud.ui_menu || hud.ui_replay || !hud.intro_text.is_empty() {
        return;
    }
    let m = &sim.m;
    if m.human_team < 0 || m.phase == Phase::OVER || m.ttb {
        return;
    }
    let two = m.two_players();
    for gi in 0..(if two { 2 } else { 1 }) {
        let g = if gi == 0 { &h.pad } else { &h.pad2 };
        if !g.variety.on {
            continue;
        }
        if g.variety.said != seen[gi] {
            seen[gi] = g.variety.said;
            if g.variety.say_left > 0.0 {
                hud.toast = if two { format!("{}: {}", if gi == 0 { "Player 1" } else { "Player 2" }, g.variety.say) } else { g.variety.say.clone() };
                hud.toast_left = 2.0;
            }
        }
        let t = g.team_of(m);
        if t < 0 || m.offence != t {
            continue;
        }
        let keyboard = gi == 0 && g.variety.keyboard;
        let simple = g.scheme == "simple" && !keyboard;
        let arrow = if gi == 0 && keyboard { h.keys_arrow_throw() } else { None };
        let next = next_entries(g, gi == 0 && keyboard && h.shift_held(), arrow);
        let list = g.variety.list();
        let size = panel_size(&list);
        let want = if gi == 0 { Vec2::new(16.0, 58.0) } else { Vec2::new(cv.size.x - size.x - 16.0, 58.0) };
        let Some(at) = cv.place(want, size) else { continue };
        let title = if two { if gi == 0 { "PLAYER 1  ·  " } else { "PLAYER 2  ·  " } } else { "" };
        draw_panel(&mut cv, at, &g.variety, &next, title, keyboard, simple);
    }
}

